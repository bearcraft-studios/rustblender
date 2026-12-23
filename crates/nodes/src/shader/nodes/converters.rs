// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/nodes/shader/nodes/node_shader_*.cc (v5.3.1): what changes colors, vectors
// and numbers, with node_fn_{boolean_math,integer_math,get_vector_component}.cc and
// node_geo_repeat.cc.

//! The nodes that work on values.

use super::names_generated as n;
use super::{GpuFn, plain};
use crate::shader::colormanagement;
use crate::shader::node_shader_util::{
    KERNEL_GLOBALS, SHADING_DATA, ShaderNode, constant, default_from_shading, dna_name, link_of, link_or_uniform,
    stack_link, uniform,
};
use blenkernel::colorband::{CM_TABLE, colorband_evaluate_table_rgba};
use blenkernel::colortools::CurveTables;
use blenkernel::node::{SOCK_FLOAT, SOCK_RGBA, SOCK_ROTATION, SOCK_VECTOR};
use gpu::material::gpu_material::*;
use gpu::material::gpu_material_library::GPUType;
use gpu::material::gpu_node_graph::{GPUAttributeDomain, GPUNodeLink, GPUNodeStack};

pub(super) fn gpu_fn(idname: &str) -> Option<GpuFn> {
    Some(match idname {
        "ShaderNodeBlackbody" => blackbody,
        "ShaderNodeBrightContrast" => plain!("brightness_contrast", [], 0, None),
        "ShaderNodeBump" => bump,
        "ShaderNodeClamp" => |mat, node, ins, outs| {
            let is_minmax = i32::from(node.node.custom1) == n::NODE_CLAMP_MINMAX;
            stack_link(mat, node, if is_minmax { "clamp_minmax" } else { "clamp_range" }, ins, outs, Vec::new())
        },
        "ShaderNodeValToRGB" => color_ramp,
        "ShaderNodeVectorCurve" => |mat, node, ins, outs| curve(mat, node, ins, outs, "curves_vector_mixed"),
        "ShaderNodeRGBCurve" => curve_rgb,
        "ShaderNodeFloatCurve" => |mat, node, ins, outs| curve(mat, node, ins, outs, "curves_float_mixed"),
        "ShaderNodeDisplacement" => displacement,
        "ShaderNodeGamma" => plain!("node_gamma", [], 0, None),
        "ShaderNodeHueSaturation" => plain!("hue_sat", [], 0, None),
        "ShaderNodeInvert" => plain!("invert", [], 0, None),
        "ShaderNodeMapRange" => map_range,
        "ShaderNodeMapping" => |mat, node, ins, outs| named(mat, node, ins, outs, n::mapping),
        "ShaderNodeMath" => math,
        "ShaderNodeMix" => mix,
        "ShaderNodeMixRGB" => mix_rgb,
        "ShaderNodeNormal" => |mat, node, ins, outs| {
            let vec = outs.first().map(GPUNodeStack::uniform).into_iter().collect();
            stack_link(mat, node, "normal_new_shading", ins, outs, vec)
        },
        "ShaderNodeNormalMap" => normal_map,
        "ShaderNodeRadialTiling" => radial_tiling,
        "ShaderNodeRGBToBW" => |mat, node, ins, outs| {
            let coefficients = constant(&colormanagement::LUMINANCE_COEFFICIENTS);
            stack_link(mat, node, "rgbtobw", ins, outs, vec![coefficients])
        },
        "ShaderNodeSeparateColor" => |mat, node, ins, outs| {
            let mode = i32::from(node.storage::<dna::NodeCombSepColor>().mode);
            n::separate_color(mode).is_some_and(|name| stack_link(mat, node, name, ins, outs, Vec::new()))
        },
        "ShaderNodeCombineColor" => |mat, node, ins, outs| {
            let mode = i32::from(node.storage::<dna::NodeCombSepColor>().mode);
            n::combine_color(mode).is_some_and(|name| stack_link(mat, node, name, ins, outs, Vec::new()))
        },
        "ShaderNodeSeparateXYZ" => plain!("separate_xyz", [], 0, None),
        "ShaderNodeCombineXYZ" => plain!("combine_xyz", [], 0, None),
        "ShaderNodeSqueeze" => plain!("squeeze", [], 0, None),
        "ShaderNodeVectorDisplacement" => vector_displacement,
        "ShaderNodeVectorMath" => vector_math,
        "ShaderNodeVectorRotate" => |mat, node, ins, outs| {
            let invert = constant(&[if node.node.custom2 != 0 { -1.0 } else { 1.0 }]);
            let name = n::vector_rotate(i32::from(node.node.custom1));
            name.is_some_and(|name| stack_link(mat, node, name, ins, outs, vec![invert]))
        },
        "ShaderNodeVectorTransform" => vector_transform,
        "ShaderNodeWavelength" => |mat, node, ins, outs| {
            let (ramp, layer) = mat.color_band(&colormanagement::wavelength_to_rgb_table(CM_TABLE + 1));
            stack_link(mat, node, "node_wavelength", ins, outs, vec![ramp, constant(&[layer])])
        },
        "FunctionNodeBooleanMath" => |mat, node, ins, outs| named(mat, node, ins, outs, n::boolean_math),
        "FunctionNodeIntegerMath" => |mat, node, ins, outs| named(mat, node, ins, outs, n::integer_math),
        "FunctionNodeGetVectorComponent" => plain!("node_get_vector_component", [], 0, None),
        "GeometryNodeRepeatInput" => |mat, node, ins, outs| {
            let zone = node.storage::<dna::NodeGeometryRepeatInput>().output_node_id;
            mat.graph.stack_link_zone(Some(node), "REPEAT_BEGIN", ins, outs, zone, false, 1, 1);
            true
        },
        "GeometryNodeRepeatOutput" => |mat, node, ins, outs| {
            mat.graph.stack_link_zone(Some(node), "REPEAT_END", ins, outs, node.node.identifier, true, 0, 0);
            true
        },
        _ => return None,
    })
}

type Stacks = [GPUNodeStack];

/// A node whose `custom1` is its mode, and nothing else matters.
fn named(
    mat: &mut GPUMaterial,
    node: &ShaderNode<'_>,
    ins: &mut Stacks,
    outs: &mut Stacks,
    name: fn(i32) -> Option<&'static str>,
) -> bool {
    name(i32::from(node.node.custom1)).is_some_and(|name| stack_link(mat, node, name, ins, outs, Vec::new()))
}

/// Puts what a function makes of an output, and constants after it, in that output.
fn after(mat: &mut GPUMaterial, outs: &mut Stacks, index: usize, name: &str, rest: Vec<GPUNodeLink>) {
    if let Some(out) = outs.get_mut(index)
        && let Some(link) = out.link.take()
    {
        out.link = mat.link1(name, [vec![link], rest].concat());
    }
}

fn blackbody(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let data = colormanagement::blackbody_temperature_to_rgb_table(CM_TABLE + 1, 800.0, 12000.0);
    let (ramp, layer) = mat.color_band(&data);
    stack_link(mat, node, "node_blackbody", ins, outs, vec![ramp, constant(&[layer])])
}

fn bump(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    const FILTER_WIDTH: usize = 2;
    const HEIGHT: usize = 3;
    const NORMAL: usize = 4;
    // Without a height, the normal as it is.
    if link_of(ins, HEIGHT).is_none() {
        let link = match link_of(ins, NORMAL) {
            None => mat.link1("world_normals_get", vec![SHADING_DATA]),
            Some(normal) => mat.link1("vector_copy", vec![normal]),
        };
        let success = link.is_some();
        if let Some(out) = outs.first_mut() {
            out.link = link;
        }
        return success;
    }
    default_from_shading(mat, ins, NORMAL, "world_normals_get");
    let filter_width = ins.get(FILTER_WIDTH).map_or(0.0, |s| s.vec()[0]);
    let Some(height) = ins.get_mut(HEIGHT) else { return false };
    let Some(function_name) = mat.split_sub_function(GPUType::Float, &mut height.link) else { return false };
    let dheight = GPUNodeLink::DifferentiateFloatFn { function_name, filter_width };
    let invert = constant(&[if node.node.custom1 != 0 { -1.0 } else { 1.0 }]);
    stack_link(mat, node, "node_bump", ins, outs, vec![dheight, invert, KERNEL_GLOBALS, SHADING_DATA])
}

fn color_ramp(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let coba: dna::ColorBand = node.storage();
    let [first, second, ..] = coba.data;
    let color = |stop: &dna::CBData| uniform(&[stop.r, stop.g, stop.b, stop.a]);
    if coba.tot == 1 {
        let link = mat.link1("set_rgba", vec![color(&first)]);
        let success = link.is_some();
        if let Some(out) = outs.first_mut() {
            out.link = link;
        }
        return success;
    }
    let ipotype = i32::from(coba.ipotype);
    if coba.tot == 2 && i32::from(coba.color_mode) == n::COLBAND_BLEND_RGB {
        // Two stops need no texture.
        let scale = 1.0 / (second.pos - first.pos);
        let mul_bias = [scale, -scale * first.pos];
        let known = match ipotype {
            n::COLBAND_INTERP_LINEAR => Some(("valtorgb_opti_linear", uniform(&mul_bias))),
            n::COLBAND_INTERP_CONSTANT => Some(("valtorgb_opti_constant", uniform(&[first.pos.max(second.pos)]))),
            n::COLBAND_INTERP_EASE => Some(("valtorgb_opti_ease", uniform(&mul_bias))),
            _ => None,
        };
        if let Some((name, place)) = known {
            return stack_link(mat, node, name, ins, outs, vec![place, color(&first), color(&second)]);
        }
    }
    let (ramp, layer) = mat.color_band(&colorband_evaluate_table_rgba(&coba));
    let name = if ipotype == n::COLBAND_INTERP_CONSTANT { "valtorgb_nearest" } else { "valtorgb" };
    stack_link(mat, node, name, ins, outs, vec![ramp, constant(&[layer])])
}

/// The tables of a curve node.
pub(super) fn curve_tables(node: &blenkernel::node::Node) -> Option<CurveTables> {
    let points = node.storage.as_ref()?.curves.clone()?;
    Some(CurveTables::new(&node.storage(), &points))
}

/// The four uniforms of `gpu_shader_curve_*`: minimums, dividers, and slopes at both ends.
fn curve_uniforms(tables: &CurveTables) -> [[f32; 4]; 4] {
    let [start, end] = tables.slopes();
    [tables.range_minimums(), tables.range_dividers(), start, end]
}

fn curve(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks, name: &str) -> bool {
    let Some(tables) = curve_tables(node.node) else { return false };
    let (band, layer) = mat.color_band(&tables.table_rgba());
    let mut extra = vec![band, constant(&[layer])];
    extra.extend(curve_uniforms(&tables).iter().map(|v| uniform(v)));
    stack_link(mat, node, name, ins, outs, extra)
}

fn curve_rgb(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let Some(tables) = curve_tables(node.node) else { return false };
    let (band, layer) = mat.color_band(&tables.table_rgba());
    // The black level and the white level.
    let mut extra = vec![constant(&[0.0, 0.0, 0.0, 1.0]), constant(&[1.0; 4]), band, constant(&[layer])];
    let values = curve_uniforms(&tables);
    // With only the combined curve in use, the others are not read.
    if (0..3).all(|i| tables.is_map_identity(i)) {
        extra.extend(values.iter().map(|v| uniform(v.get(3..).unwrap_or_default())));
        return stack_link(mat, node, "curves_combined_only", ins, outs, extra);
    }
    extra.extend(values.iter().map(|v| uniform(v)));
    stack_link(mat, node, "curves_combined_rgb", ins, outs, extra)
}

fn displacement(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    default_from_shading(mat, ins, 3, "world_normals_get");
    if i32::from(node.node.custom1) == n::SHD_SPACE_OBJECT {
        return stack_link(mat, node, "node_displacement_object", ins, outs, vec![KERNEL_GLOBALS, SHADING_DATA]);
    }
    stack_link(mat, node, "node_displacement_world", ins, outs, Vec::new())
}

fn map_range(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let storage: dna::NodeMapRange = node.storage();
    let use_vector = i32::from(storage.data_type) == n::CD_PROP_FLOAT3;
    let mode = i32::from(storage.interpolation_type);
    let name = if use_vector { n::map_range_vector(mode) } else { n::map_range(mode) };
    let clamp = constant(&[f32::from(u8::from(storage.clamp != 0))]);
    let success = stack_link(mat, node, name.unwrap_or("map_range_linear"), ins, outs, vec![clamp]);
    let is_smooth = matches!(mode, n::NODE_MAP_RANGE_SMOOTHSTEP | n::NODE_MAP_RANGE_SMOOTHERSTEP);
    if success && storage.clamp != 0 && !use_vector && !is_smooth {
        // `GPU_stack_link` linked the inputs: they have links from then on.
        let limits = [3, 4].iter().filter_map(|i| ins.get(*i)).map(|s| link_or_uniform(Some(s))).collect();
        after(mat, outs, 0, "clamp_range", limits);
    }
    success
}

fn math(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let success = named(mat, node, ins, outs, n::math);
    if success && i32::from(node.node.custom2) & n::SHD_MATH_CLAMP != 0 {
        after(mat, outs, 0, "clamp_value", vec![constant(&[0.0; 3]), constant(&[1.0; 3])]);
    }
    success
}

fn mix(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let storage: dna::NodeShaderMix = node.storage();
    let is_non_uniform = i32::from(storage.factor_mode) == n::NODE_MIX_MODE_NON_UNIFORM;
    let is_vector = storage.data_type == SOCK_VECTOR;
    let vector_factor = is_vector && is_non_uniform;
    let (name, suffix) = match storage.data_type {
        SOCK_FLOAT => (Some("node_mix_float"), "Float"),
        SOCK_VECTOR if is_non_uniform => (Some("node_mix_vector_non_uniform"), "Vector"),
        SOCK_VECTOR => (Some("node_mix_vector"), "Vector"),
        SOCK_RGBA => (n::mix_color(i32::from(storage.blend_type)), "Color"),
        SOCK_ROTATION => (Some("node_mix_rotation"), "Rotation"),
        _ => (None, ""),
    };
    let Some(name) = name else { return false };
    if storage.clamp_factor != 0 {
        let (index, function, size) =
            if vector_factor { (1, "node_mix_clamp_vector", 3) } else { (0, "node_mix_clamp_value", 1) };
        let limit = |v: f32| constant(&vec![v; size]);
        let factor = link_or_uniform(ins.get(index));
        let link = mat.link1(function, vec![factor, limit(0.0), limit(1.0)]);
        if let Some(socket) = ins.get_mut(index) {
            socket.link = link;
        }
    }
    let input = |name: &str| link_or_uniform(node.input_index(name).and_then(|i| ins.get(i)));
    let factor = input(if vector_factor { "Factor_Vector" } else { "Factor_Float" });
    let inputs = vec![factor, input(&format!("A_{suffix}")), input(&format!("B_{suffix}"))];
    let link = mat.link1(name, inputs);
    let Some(result) = node.output_index(&format!("Result_{suffix}")) else { return false };
    let success = link.is_some();
    if let Some(out) = outs.get_mut(result) {
        out.link = link;
    }
    if success && storage.data_type == SOCK_RGBA && storage.clamp_result != 0 {
        after(mat, outs, result, "node_mix_clamp_color", vec![constant(&[0.0; 4]), constant(&[1.0; 4])]);
    }
    success
}

fn mix_rgb(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let Some(name) = n::mix_rgb(i32::from(node.node.custom1)) else { return false };
    let factor = link_or_uniform(ins.first());
    let link = mat.link1("clamp_value", vec![factor, constant(&[0.0]), constant(&[1.0])]);
    if let Some(socket) = ins.first_mut() {
        socket.link = link;
    }
    let success = stack_link(mat, node, name, ins, outs, Vec::new());
    if success && i32::from(node.node.custom2) & n::SHD_MIXRGB_CLAMP != 0 {
        after(mat, outs, 0, "clamp_color", vec![constant(&[0.0; 3]), constant(&[1.0; 3])]);
    }
    success
}

fn normal_map(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let nm: dna::NodeShaderNormalMap = node.storage();
    let strength = link_or_uniform(ins.first());
    let mut normal = Some(link_or_uniform(ins.get(1)));
    // Blender's own kind has two channels turned.
    let is_blender = matches!(nm.space, n::SHD_SPACE_BLENDER_OBJECT | n::SHD_SPACE_BLENDER_WORLD);
    let name = if is_blender { "color_to_blender_normal_new_shading" } else { "color_to_normal_new_shading" };
    normal = mat.link1(name, normal.into_iter().collect());
    if i32::from(nm.convention) == n::SHD_NORMAL_MAP_CONVENTION_DIRECTX {
        normal = mat.link1("color_invert_green_channel", normal.into_iter().collect());
    }
    let is_displaced = i32::from(nm.base) == n::SHD_NORMAL_MAP_BASE_DISPLACED;
    let input_name = if is_displaced { "input_normal_displaced" } else { "input_normal_original" };
    let input_normal = mat.link1(input_name, vec![SHADING_DATA]);
    let (Some(mut normal), Some(input_normal)) = (normal, input_normal) else { return false };
    let link = if nm.space == n::SHD_SPACE_TANGENT {
        mat.flag_set(GPU_MATFLAG_OBJECT_INFO);
        let tangent = mat.attribute(GPUAttributeDomain::Tangent, &dna_name(&nm.uv_map));
        let inputs = vec![tangent, strength, normal, input_normal, KERNEL_GLOBALS, SHADING_DATA];
        mat.link1("node_normal_map", inputs)
    } else {
        if matches!(nm.space, n::SHD_SPACE_OBJECT | n::SHD_SPACE_BLENDER_OBJECT) {
            let inputs = vec![normal.clone(), KERNEL_GLOBALS, SHADING_DATA];
            normal = mat.link1("normal_transform_object_to_world", inputs).unwrap_or(normal);
        }
        mat.link1("node_normal_map_mix", vec![strength, normal, SHADING_DATA])
    };
    if let Some(out) = outs.first_mut() {
        out.link = link;
    }
    true
}

fn radial_tiling(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let storage: dna::NodeRadialTiling = node.storage();
    let mut extra = vec![constant(&[f32::from(storage.normalize)])];
    // What is worked out: the coordinates, the segment, its width and its rotation.
    extra.extend(outs.iter().take(4).map(|out| constant(&[f32::from(u8::from(out.hasoutput))])));
    stack_link(mat, node, "node_radial_tiling", ins, outs, extra)
}

fn vector_displacement(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let (name, extra) = match i32::from(node.node.custom1) {
        n::SHD_SPACE_TANGENT => {
            let tangent = mat.attribute(GPUAttributeDomain::Tangent, "");
            ("node_vector_displacement_tangent", vec![tangent, KERNEL_GLOBALS, SHADING_DATA])
        }
        n::SHD_SPACE_OBJECT => ("node_vector_displacement_object", vec![KERNEL_GLOBALS, SHADING_DATA]),
        _ => ("node_vector_displacement_world", Vec::new()),
    };
    stack_link(mat, node, name, ins, outs, extra)
}

fn vector_math(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let first = link_of(ins, 0);
    // A value by itself, for shaders that would lose precision with two texture reads.
    let own = match i32::from(node.node.custom1) {
        n::NODE_VECTOR_MATH_DIVIDE => Some("vector_math_divide_self"),
        n::NODE_VECTOR_MATH_SNAP => Some("vector_math_snap_self"),
        _ => None,
    };
    if first.is_some()
        && first == link_of(ins, 1)
        && let Some(name) = own
    {
        return stack_link(mat, node, name, ins, outs, Vec::new());
    }
    named(mat, node, ins, outs, n::vector_math)
}

/// `get_gpufn_name_from_to`.
fn transform_name(from: i32, to: i32, vector_type: i32) -> Option<String> {
    let space = |space| {
        Some(match space {
            n::SHD_VECT_TRANSFORM_SPACE_WORLD => "world",
            n::SHD_VECT_TRANSFORM_SPACE_OBJECT => "object",
            n::SHD_VECT_TRANSFORM_SPACE_CAMERA => "view",
            n::SHD_VECT_TRANSFORM_SPACE_LIGHT => "light",
            _ => return None,
        })
    };
    let kind = match vector_type {
        n::SHD_VECT_TRANSFORM_TYPE_NORMAL => "normal",
        n::SHD_VECT_TRANSFORM_TYPE_VECTOR => "direction",
        n::SHD_VECT_TRANSFORM_TYPE_POINT => "point",
        _ => return None,
    };
    (from != to).then_some(())?;
    Some(format!("{kind}_transform_{}_to_{}", space(from)?, space(to)?))
}

fn vector_transform(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let prop: dna::NodeShaderVectTransform = node.storage();
    let (from, to) = (prop.convert_from, prop.convert_to);
    let light = if [from, to].contains(&n::SHD_VECT_TRANSFORM_SPACE_LIGHT) {
        let Some(light) = link_of(ins, 1) else { return false };
        Some(light)
    } else {
        None
    };
    let Some(first) = ins.first() else { return false };
    let mut input = if first.hasinput { first.link.clone() } else { Some(first.uniform()) };
    let link = if let Some(name) = transform_name(from, to, prop.r#type) {
        // Cycles has Z the other way in the camera's space.
        if from == n::SHD_VECT_TRANSFORM_SPACE_CAMERA && to != from {
            input = mat.link1("invert_z", input.into_iter().collect());
        }
        let inputs = light.into_iter().chain(input).chain([KERNEL_GLOBALS, SHADING_DATA]).collect();
        let link = mat.link1(&name, inputs);
        if to == n::SHD_VECT_TRANSFORM_SPACE_CAMERA && to != from {
            mat.link1("invert_z", link.into_iter().collect())
        } else {
            link
        }
    } else {
        mat.link1("set_rgb", input.into_iter().collect())
    };
    if let Some(out) = outs.first_mut() {
        out.link = link;
    }
    if prop.r#type == n::SHD_VECT_TRANSFORM_TYPE_NORMAL {
        after(mat, outs, 0, "vector_normalize", Vec::new());
    }
    true
}
