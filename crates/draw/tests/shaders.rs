// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every variant of every shader parses and validates (as wgpu would at run time), so a shader
//! mistake fails the tests instead of a frame, on machines without a GPU too.

#![allow(clippy::unwrap_used, clippy::panic)]

use draw::engine::shader_source;
use draw::engines::overlay;
use draw::engines::workbench::workbench_shader_cache as workbench;
use draw::intern::{draw_command, draw_curves, draw_depth_copy, draw_manager};
use gpu::{Capabilities, ShaderCreateInfo};

fn check(info: &ShaderCreateInfo) {
    let sources =
        |name: &str| gpu::SOURCES.iter().find(|(n, _)| *n == name).map(|(_, s)| *s).or_else(|| shader_source(name));
    let src = gpu::shader::wgsl(info, &sources).unwrap_or_else(|e| panic!("{}: {e}", info.name));
    let module =
        naga::front::wgsl::parse_str(&src).unwrap_or_else(|e| panic!("{}: {}", info.name, e.emit_to_string(&src)));
    naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
        .validate(&module)
        .unwrap_or_else(|e| panic!("{}: {}", info.name, e.emit_to_string(&src)));
    for stage in [&info.vertex, &info.fragment, &info.compute].into_iter().flatten() {
        assert!(module.entry_points.iter().any(|e| e.name == stage.entry), "{}: no {}", info.name, stage.entry);
    }
}

#[test]
fn every_variant_validates() {
    let mut names = std::collections::HashSet::new();
    for optional in [true, false] {
        let caps = Capabilities {
            depth_stencil: wgpu::TextureFormat::Depth32FloatStencil8,
            clip_distances: optional,
            dual_source_blending: optional,
            indirect_first_instance: optional,
            vertex_storage: true,
            clamp_to_border: optional,
            timestamps: optional,
            depth_copies: optional,
        };
        for info in workbench::all(&caps) {
            check(&info);
            names.insert(info.name.to_string());
        }
    }
    let mut manager = vec![
        draw_command::command_generate_info(),
        draw_manager::visibility_info(),
        draw_manager::resource_finalize_info(),
        draw_curves::interpolate_info(),
        draw_curves::topology_info(),
        draw_depth_copy::depth_copy_info(),
    ];
    manager.extend(overlay::overlay_shader::all());
    for info in manager {
        check(&info);
        names.insert(info.name.to_string());
    }
    // 12 + 12 prepasses are covered by two of each kind; the rest of the list is every variant.
    assert!(names.len() >= 50, "{} shaders", names.len());
}
