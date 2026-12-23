// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/nodes/shader/nodes/node_shader_*.cc (v5.3.1): what a point is and what is around it,
// with node_fn_input_*.cc and node_geo_input_scene_time.cc.

//! The nodes without inputs of their own, and those that ask about the scene.

use super::names_generated as n;
use super::{GpuFn, plain};
use crate::shader::node_shader_util::{
    KERNEL_GLOBALS, SHADING_DATA, ShaderNode, constant, default_from_shading, dna_name, link_of, link_or_uniform,
    node_shader_gpu_bump_tex_coord, stack_link, uniform,
};
use blenkernel::node::SocketValue;
use gpu::material::gpu_material::*;
use gpu::material::gpu_node_graph::{GPUAttributeDomain, GPUConstantData, GPUNodeLink, GPUNodeStack};

pub(super) fn gpu_fn(idname: &str) -> Option<GpuFn> {
    Some(match idname {
        "ShaderNodeAmbientOcclusion" => ambient_occlusion,
        "ShaderNodeAttribute" => attribute,
        "ShaderNodeBevel" => plain!("node_bevel", [1], 0, None),
        "ShaderNodeCameraData" => plain!("camera", [], 0, GlobalsAndShading),
        "ShaderNodeFresnel" => plain!("node_fresnel", [1], 0, GlobalsAndShading),
        "ShaderNodeNewGeometry" => geometry,
        "ShaderNodeHairInfo" => hair_info,
        "ShaderNodeLayerWeight" => plain!("node_layer_weight", [1], 0, GlobalsAndShading),
        "ShaderNodeLightAccumulation" => light_accumulation,
        "ShaderNodeLightEvaluation" => light_evaluation,
        "ShaderNodeLightFalloff" => plain!("node_light_falloff", [], 0, None),
        "ShaderNodeLightInfo" => light_info,
        "ShaderNodeLightIterInternalInput" => |mat, node, ins, outs| {
            // The zone's number is in the bits of `custom3`.
            let zone = node.node.custom3.to_bits().cast_signed();
            mat.graph.stack_link_zone(Some(node), "LIGHT_ITER_BEGIN", ins, outs, zone, false, 0, 1);
            true
        },
        "ShaderNodeLightIterInternalOutput" => |mat, node, ins, outs| {
            mat.graph.stack_link_zone(Some(node), "LIGHT_ITER_END", ins, outs, node.node.identifier, true, 0, 0);
            true
        },
        "ShaderNodeLightPath" => light_path,
        "ShaderNodeObjectInfo" => object_info,
        "ShaderNodeParticleInfo" => plain!("particle_info", [], GPU_MATFLAG_OBJECT_INFO, None),
        "ShaderNodePointInfo" => plain!("node_point_info", [], 0, Shading),
        "ShaderNodeRaycast" => raycast,
        "ShaderNodeRGB" => rgb,
        "ShaderNodeShadowRaycast" => shadow_raycast,
        "ShaderNodeTangent" => tangent,
        "ShaderNodeUVMap" => uvmap,
        "ShaderNodeValue" => value,
        "ShaderNodeVertexColor" => vertex_color,
        "ShaderNodeVolumeInfo" => volume_info,
        "ShaderNodeWireframe" => wireframe,
        "FunctionNodeInputBool" => |mat, node, _, outs| {
            let value = node.storage::<dna::NodeInputBool>().boolean != 0;
            set_first(mat, outs, "set_bool", GPUNodeLink::Uniform(GPUConstantData::Bool(value)))
        },
        "FunctionNodeInputInt" => |mat, node, _, outs| {
            let value = node.storage::<dna::NodeInputInt>().integer;
            set_first(mat, outs, "set_int", GPUNodeLink::Uniform(GPUConstantData::Int(vec![value])))
        },
        "FunctionNodeInputVector" => |mat, node, _, outs| {
            let value = node.storage::<dna::NodeInputVector>().vector;
            set_first(mat, outs, "set_rgb", uniform(&value))
        },
        "GeometryNodeInputSceneTime" => plain!("node_scene_time", [], GPU_MATFLAG_SCENE_TIME, Globals),
        _ => return None,
    })
}

type Stacks = [GPUNodeStack];

fn has_output(outs: &Stacks, index: usize) -> bool {
    outs.get(index).is_some_and(|s| s.hasoutput)
}

/// The first output from a value.
fn set_first(mat: &mut GPUMaterial, outs: &mut Stacks, name: &str, from: GPUNodeLink) -> bool {
    let link = mat.link1(name, vec![from]);
    outs.first_mut().is_some_and(|out| {
        out.link = link;
        out.link.is_some()
    })
}

fn attribute_from_name(mat: &mut GPUMaterial, name: &str) -> GPUNodeLink {
    mat.attribute(GPUAttributeDomain::AutoFromName, name)
}

fn ambient_occlusion(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    default_from_shading(mat, ins, 2, "world_normals_get");
    mat.flag_set(GPU_MATFLAG_AO);
    let inverted = f32::from(u8::from(i32::from(node.node.custom2) & n::SHD_AO_INSIDE != 0));
    let samples = i32::from(node.node.custom1).cast_unsigned().wrapping_add(3) / 4;
    let extra = vec![constant(&[inverted]), constant(&[samples as f32]), KERNEL_GLOBALS, SHADING_DATA];
    stack_link(mat, node, "node_ambient_occlusion", ins, outs, extra)
}

fn attribute(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let attr: dna::NodeShaderAttribute = node.storage();
    let name = dna_name(&attr.name);
    let link = match attr.r#type {
        n::SHD_ATTRIBUTE_LIGHT => {
            let Some(light) = link_of(ins, 0) else { return false };
            let known = match name.as_str() {
                "is_sun" => Some("node_attribute_light_is_sun"),
                "is_point" => Some("node_attribute_light_is_point"),
                "is_spot" => Some("node_attribute_light_is_spot"),
                "is_area" => Some("node_attribute_light_is_area"),
                "cutoff_distance" => Some("node_attribute_light_cutoff_distance"),
                _ => None,
            };
            if let Some(function) = known {
                mat.link1(function, vec![light, KERNEL_GLOBALS])
            } else {
                mat.flag_set(GPU_MATFLAG_LIGHT_ATTRIBUTE);
                let hash = blenlib::hash::strhash(name.as_bytes()) << 1 | 1;
                mat.link1("node_attribute_light", vec![light, uniform(&[f32::from_bits(hash)]), KERNEL_GLOBALS])
            }
        }
        n::SHD_ATTRIBUTE_GEOMETRY => {
            let link = attribute_from_name(mat, &name);
            match name.as_str() {
                "color" => mat.link1("node_attribute_color", vec![KERNEL_GLOBALS, link]),
                "temperature" => mat.link1("node_attribute_temperature", vec![KERNEL_GLOBALS, link]),
                _ => Some(link),
            }
        }
        n::SHD_ATTRIBUTE_VIEW_LAYER => Some(mat.graph.layer_attribute(&name)),
        n::SHD_ATTRIBUTE_OBJECT | n::SHD_ATTRIBUTE_INSTANCER => {
            let (link, hash) = mat.graph.uniform_attribute(&name, attr.r#type == n::SHD_ATTRIBUTE_INSTANCER);
            let hash = constant(&[f32::from_bits(hash)]);
            mat.link1("node_attribute_uniform", vec![link, hash, KERNEL_GLOBALS, SHADING_DATA])
        }
        _ => None,
    };
    let Some(link) = link else { return false };
    let links = mat.link("node_attribute", vec![link]);
    for (out, link) in outs.iter_mut().zip(links) {
        out.link = Some(link);
    }
    if attr.r#type == n::SHD_ATTRIBUTE_GEOMETRY {
        for out in outs.iter_mut() {
            node_shader_gpu_bump_tex_coord(mat, &mut out.link);
        }
    }
    true
}

/// A vector output made of length one again, as the differences for a bump map change it.
pub(super) fn normalize_output(mat: &mut GPUMaterial, out: &mut GPUNodeStack) {
    if let Some(link) = out.link.take() {
        out.link = mat.link1("vector_math_normalize", vec![link; 4]);
    }
}

fn geometry(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    if has_output(outs, 5) {
        mat.flag_set(GPU_MATFLAG_BARYCENTRIC);
    }
    let orco = if has_output(outs, 2) { mat.attribute(GPUAttributeDomain::Orco, "") } else { constant(&[0.0; 4]) };
    let success = stack_link(mat, node, "node_geometry", ins, outs, vec![orco, KERNEL_GLOBALS, SHADING_DATA]);
    for (i, out) in outs.iter_mut().enumerate() {
        node_shader_gpu_bump_tex_coord(mat, &mut out.link);
        // The normals and the tangent.
        if matches!(i, 1 | 2 | 4) {
            normalize_output(mat, out);
        }
    }
    success
}

fn hair_info(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let zero = || constant(&[0.0]);
    let of_hair = |mat: &mut GPUMaterial, flags| mat.graph.attribute(GPUAttributeDomain::AutoFromName, "", flags);
    let length = if has_output(outs, 2) { of_hair(mat, [false, true, false]) } else { zero() };
    let intercept = if has_output(outs, 1) { of_hair(mat, [false, false, true]) } else { zero() };
    stack_link(mat, node, "node_hair_info", ins, outs, vec![intercept, length, SHADING_DATA])
}

fn light_accumulation(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    if link_of(ins, 7).is_none() {
        return false;
    }
    mat.flag_set(GPU_MATFLAG_LIGHTING);
    stack_link(mat, node, "node_light_accumulation", ins, outs, vec![KERNEL_GLOBALS, SHADING_DATA])
}

fn light_evaluation(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let Some(light) = link_of(ins, 3) else { return false };
    default_from_shading(mat, ins, 0, "world_position_get");
    default_from_shading(mat, ins, 1, "world_normals_get");
    if has_output(outs, 0) {
        let is_glossy = i32::from(node.node.custom1) == n::SHD_LIGHT_EVAL_GLOSSY;
        let name = if is_glossy { "node_light_evaluation_glossy" } else { "node_light_evaluation_diffuse" };
        stack_link(mat, node, name, ins, outs, vec![KERNEL_GLOBALS, SHADING_DATA]);
    } else if let Some(position) = link_of(ins, 0) {
        // Without the evaluation, which costs the most.
        let links = mat.link("node_light_evaluation_common", vec![light, position, KERNEL_GLOBALS]);
        for (out, link) in outs.iter_mut().skip(1).zip(links) {
            out.link = Some(link);
        }
    }
    true
}

fn light_info(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    link_of(ins, 0).is_some() && stack_link(mat, node, "node_light_info", ins, outs, vec![KERNEL_GLOBALS])
}

fn light_path(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    if [2, 3, 4, 5, 6, 10, 11, 13].iter().any(|i| has_output(outs, *i)) {
        mat.flag_set(GPU_MATFLAG_IS_DIFFUSE_OR_GLOSSY_RAY_FLAG);
    }
    stack_link(mat, node, "node_light_path", ins, outs, vec![SHADING_DATA])
}

fn object_info(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    mat.flag_set(GPU_MATFLAG_OBJECT_INFO);
    let extra = vec![constant(&[node.sources.material_index()]), KERNEL_GLOBALS, SHADING_DATA];
    stack_link(mat, node, "node_object_info", ins, outs, extra)
}

fn raycast(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    mat.flag_set(GPU_MATFLAG_RAYCAST);
    default_from_shading(mat, ins, 0, "world_position_get");
    default_from_shading(mat, ins, 1, "world_normals_get");
    let items = node.node.storage.as_ref().map(|s| s.raycast_items.clone()).unwrap_or_default();
    for &(identifier, data_type) in items.iter() {
        let color = (data_type == n::CD_PROP_COLOR).then(|| format!("Attribute_{identifier}_Alpha"));
        // Not supported by EEVEE: zeros.
        for name in [Some(format!("Attribute_{identifier}")), color].into_iter().flatten() {
            let link = mat.link1("set_value", vec![constant(&[0.0; 4])]);
            if let Some(out) = node.output_index(&name).and_then(|i| outs.get_mut(i)) {
                out.link = link;
            }
        }
    }
    let name = if node.node.custom1 != 0 { "node_raycast_only_local" } else { "node_raycast" };
    let input = |name| link_or_uniform(node.input_index(name).and_then(|i| ins.get(i)));
    let inputs = vec![input("Position"), input("Direction"), input("Length"), KERNEL_GLOBALS, SHADING_DATA];
    let links = mat.link(name, inputs);
    let success = !links.is_empty();
    for (name, link) in ["Is Hit", "Self Hit", "Hit Distance", "Hit Position", "Hit Normal"].iter().zip(links) {
        if let Some(out) = node.output_index(name).and_then(|i| outs.get_mut(i)) {
            out.link = Some(link);
        }
    }
    success
}

fn rgb(mat: &mut GPUMaterial, node: &ShaderNode<'_>, _ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let SocketValue::Rgba(value) = &node.output(0).value else { return false };
    set_first(mat, outs, "set_rgba", uniform(value))
}

fn shadow_raycast(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    if link_of(ins, 2).is_none() {
        return false;
    }
    if link_of(ins, 0).is_some() {
        mat.flag_set(GPU_MATFLAG_SHADOW_OFFSET);
    }
    default_from_shading(mat, ins, 0, "world_position_get");
    stack_link(mat, node, "node_shadow_raycast", ins, outs, vec![KERNEL_GLOBALS, SHADING_DATA])
}

fn tangent(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let attr: dna::NodeShaderTangent = node.storage();
    if attr.direction_type == n::SHD_TANGENT_UVMAP {
        let map = mat.attribute(GPUAttributeDomain::Tangent, &dna_name(&attr.uv_map));
        return stack_link(mat, node, "node_tangentmap", ins, outs, vec![map]);
    }
    let orco = mat.attribute(GPUAttributeDomain::Orco, "");
    let name = match attr.axis {
        n::SHD_TANGENT_AXIS_X => "tangent_orco_x",
        n::SHD_TANGENT_AXIS_Y => "tangent_orco_y",
        _ => "tangent_orco_z",
    };
    let Some(orco) = mat.link1(name, vec![orco]) else { return false };
    stack_link(mat, node, "node_tangent", ins, outs, vec![orco, KERNEL_GLOBALS, SHADING_DATA])
}

fn uvmap(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let attr: dna::NodeShaderUVMap = node.storage();
    let map = attribute_from_name(mat, &dna_name(&attr.uv_map));
    stack_link(mat, node, "node_uvmap", ins, outs, vec![map]);
    if let Some(out) = outs.first_mut() {
        node_shader_gpu_bump_tex_coord(mat, &mut out.link);
    }
    true
}

fn value(mat: &mut GPUMaterial, node: &ShaderNode<'_>, _ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let SocketValue::Float(value) = &node.output(0).value else { return false };
    set_first(mat, outs, "set_value", uniform(&[*value]))
}

fn vertex_color(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let name = dna_name(&node.storage::<dna::NodeShaderVertexColor>().layer_name);
    // No name is the active color attribute.
    let link = mat.graph.attribute(GPUAttributeDomain::AutoFromName, &name, [name.is_empty(), false, false]);
    stack_link(mat, node, "node_vertex_color", ins, outs, vec![link]);
    for out in outs.iter_mut() {
        node_shader_gpu_bump_tex_coord(mat, &mut out.link);
    }
    true
}

fn volume_info(mat: &mut GPUMaterial, _node: &ShaderNode<'_>, _ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let attributes = [("color", true), ("density", false), ("flame", false), ("temperature", true)];
    for (out, (name, needs_globals)) in outs.iter_mut().zip(attributes) {
        if out.hasoutput {
            let mut inputs = if needs_globals { vec![KERNEL_GLOBALS] } else { Vec::new() };
            inputs.push(attribute_from_name(mat, name));
            out.link = mat.link1(&format!("node_attribute_{name}"), inputs);
        }
    }
    true
}

fn wireframe(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    mat.flag_set(GPU_MATFLAG_BARYCENTRIC);
    if node.node.custom1 != 0 {
        // The size in pixels.
        return stack_link(mat, node, "node_wireframe_screenspace", ins, outs, vec![KERNEL_GLOBALS, SHADING_DATA]);
    }
    stack_link(mat, node, "node_wireframe", ins, outs, vec![SHADING_DATA])
}
