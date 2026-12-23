// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/nodes/shader/nodes/node_shader_output_*.cc (v5.3.1).

//! The outputs.

use super::GpuFn;
use crate::shader::node_shader_util::{KERNEL_GLOBALS, SHADING_DATA, ShaderNode, constant, dna_name, link_of};
use gpu::material::gpu_material::*;
use gpu::material::gpu_node_graph::GPUNodeStack;

pub(super) fn gpu_fn(idname: &str) -> Option<GpuFn> {
    Some(match idname {
        "ShaderNodeOutputAOV" => aov,
        "ShaderNodeOutputLight" => |mat, _, ins, _| {
            if let Some(link) = link_of(ins, 0) {
                let link = mat.link1("node_output_material_surface", vec![link]);
                mat.output_surface(link);
            }
            true
        },
        "ShaderNodeOutputMaterial" => material,
        "ShaderNodeOutputWorld" => world,
        _ => return None,
    })
}

type Stacks = [GPUNodeStack];

fn aov(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let aov: dna::NodeShaderOutputAOV = node.storage();
    let hash = blenlib::hash::hash_string(dna_name(&aov.name).as_bytes());
    mat.flag_set(GPU_MATFLAG_AOV | GPU_MATFLAG_OBJECT_INFO);
    let extra = vec![constant(&[f32::from_bits(hash)]), KERNEL_GLOBALS, SHADING_DATA];
    let links = mat.graph.stack_link(Some(node), "node_output_aov", ins, outs, extra);
    mat.add_output_link_aov(links.and_then(|l| l.into_iter().next()), hash.cast_signed());
    true
}

fn material(mat: &mut GPUMaterial, _node: &ShaderNode<'_>, ins: &mut Stacks, _outs: &mut Stacks) -> bool {
    if let Some(link) = link_of(ins, 0) {
        let link = mat.link1("node_output_material_surface", vec![link]);
        mat.output_surface(link);
    }
    if let Some(link) = link_of(ins, 1) {
        let link = mat.link1("node_output_material_volume", vec![link]);
        mat.output_volume(link);
    }
    if let Some(link) = link_of(ins, 2) {
        let link = mat.link1("node_output_material_displacement", vec![link]);
        mat.output_displacement(link);
    }
    if let Some(link) = link_of(ins, 3) {
        let link = mat.link1("node_output_material_thickness", vec![link, KERNEL_GLOBALS, SHADING_DATA]);
        mat.output_thickness(link);
    }
    true
}

fn world(mat: &mut GPUMaterial, _node: &ShaderNode<'_>, ins: &mut Stacks, _outs: &mut Stacks) -> bool {
    if let Some(link) = link_of(ins, 0) {
        let link = mat.link1("node_output_world_surface", vec![link]);
        mat.output_surface(link);
    }
    if let Some(link) = link_of(ins, 1) {
        let link = mat.link1("node_output_world_volume", vec![link]);
        mat.output_volume(link);
    }
    true
}
