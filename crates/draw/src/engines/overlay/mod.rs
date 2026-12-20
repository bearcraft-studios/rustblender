// SPDX-FileCopyrightText: 2019-2025 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay (v5.3.1), one file here for each there, and from
// the part of source/blender/gpu/intern/gpu_viewport.cc that merges the pictures.

//! What is drawn over the engines' picture: the floor, outlines, wires, and all that shows objects
//! without a surface. `overlay_instance` says what is still missing.

pub mod overlay_antialiasing;
pub mod overlay_armature;
pub mod overlay_axes;
pub mod overlay_background;
pub mod overlay_base;
pub mod overlay_bone;
pub mod overlay_bounds;
pub mod overlay_camera;
pub mod overlay_cursor;
pub mod overlay_empty;
pub mod overlay_facing;
pub mod overlay_fade;
pub mod overlay_force_field;
pub mod overlay_grid;
pub mod overlay_instance;
pub mod overlay_lattice;
pub mod overlay_light;
pub mod overlay_lightprobe;
pub mod overlay_mesh;
pub mod overlay_mode_transfer;
pub mod overlay_name;
pub mod overlay_object;
pub mod overlay_origin;
pub mod overlay_outline;
pub mod overlay_pointcloud;
pub mod overlay_private;
pub mod overlay_relation;
pub mod overlay_shader;
pub mod overlay_shader_shared;
pub mod overlay_shape;
pub mod overlay_speaker;
pub mod overlay_wireframe;
pub mod overlay_xray_fade;

pub use overlay_camera::CameraScene;
pub use overlay_instance::{Instance, OverlayInput};
pub use overlay_private::OverlaySettings;
pub use overlay_shader_shared::OverlayPreferences;

use crate::engines::workbench::ViewportTextures;
use crate::intern::draw_state::DrawState;
use gpu::{Context, FrameBuffer, PrimType, SamplerState, Texture};

pub const SOURCES: &[(&str, &str)] = &[
    ("gpu_shader_polyline.wgsl", include_str!("shaders/gpu_shader_polyline.wgsl")),
    ("overlay_armature.wgsl", include_str!("shaders/overlay_armature.wgsl")),
    ("overlay_common.wgsl", include_str!("shaders/overlay_common.wgsl")),
    ("overlay_edit_mesh.wgsl", include_str!("shaders/overlay_edit_mesh.wgsl")),
    ("overlay_edit_object.wgsl", include_str!("shaders/overlay_edit_object.wgsl")),
    ("overlay_extra.wgsl", include_str!("shaders/overlay_extra.wgsl")),
    ("overlay_grid.wgsl", include_str!("shaders/overlay_grid.wgsl")),
    ("overlay_image.wgsl", include_str!("shaders/overlay_image.wgsl")),
    ("overlay_mesh.wgsl", include_str!("shaders/overlay_mesh.wgsl")),
    ("overlay_outline.wgsl", include_str!("shaders/overlay_outline.wgsl")),
    ("overlay_paint.wgsl", include_str!("shaders/overlay_paint.wgsl")),
    ("overlay_screen.wgsl", include_str!("shaders/overlay_screen.wgsl")),
    ("overlay_shader_shared.wgsl", include_str!("shaders/overlay_shader_shared.wgsl")),
    ("overlay_viewport_merge.wgsl", include_str!("shaders/overlay_viewport_merge.wgsl")),
    ("overlay_wireframe.wgsl", include_str!("shaders/overlay_wireframe.wgsl")),
];

/// `GPU_viewport_draw_to_screen`: the finished picture with the overlays over it, as display
/// values (the "Standard" view transform), the top row first. An sRGB format gets what it turns
/// into those.
pub fn draw_output(
    ctx: &mut Context,
    vt: &ViewportTextures,
    color_overlay: Option<&Texture>,
    output_view: &wgpu::TextureView,
    format: wgpu::TextureFormat,
) {
    let Some(shader) = ctx.shaders.get("viewport_merge", overlay_shader::viewport_merge) else { return };
    ctx.bind_texture(0, &vt.color.sampled, SamplerState::DEFAULT);
    ctx.bind_texture(1, &color_overlay.unwrap_or(&vt.color).sampled, SamplerState::DEFAULT);
    let fb = FrameBuffer::new("Output", vt.size).color_view(output_view, format).clear_color(0, [0.0, 0.0, 0.0, 1.0]);
    ctx.render_pass(&fb, |p| {
        p.set_shader(&shader);
        p.set_state(DrawState::WRITE_COLOR.to_gpu());
        p.push_constant("overlay", bytemuck::bytes_of(&i32::from(color_overlay.is_some())));
        p.push_constant("to_linear", bytemuck::bytes_of(&i32::from(format.is_srgb())));
        p.draw_procedural(PrimType::Tris, 0..3, 0..1);
    });
    ctx.unbind_all();
}
