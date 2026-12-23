// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/nodes/shader/nodes/node_shader_*.cc (v5.3.1): the closures and volumes.

//! The nodes that give closures.

use super::names_generated as n;
use super::{GpuFn, plain};
use crate::shader::node_shader_util::{
    KERNEL_GLOBALS, SHADING_DATA, ShaderNode, constant, default_from_shading, stack_link,
};
use blenkernel::colorband::CM_TABLE;
use blenkernel::node::{SOCK_STRING, SocketValue};
use gpu::material::gpu_material::*;
use gpu::material::gpu_node_graph::{GPUAttributeDomain, GPUNodeLink, GPUNodeStack};
use std::f32::consts::PI;

pub(super) fn gpu_fn(idname: &str) -> Option<GpuFn> {
    Some(match idname {
        "ShaderNodeAddShader" => plain!("node_add_shader", [], 0, None),
        "ShaderNodeBackground" => plain!("node_background", [], 0, GlobalsAndShading),
        "ShaderNodeBsdfDiffuse" => plain!("node_bsdf_diffuse", [2], GPU_MATFLAG_DIFFUSE, GlobalsAndShading),
        "ShaderNodeBsdfGlass" => glass,
        "ShaderNodeBsdfAnisotropic" => glossy,
        "ShaderNodeBsdfHair" => plain!("node_bsdf_hair", [], GPU_MATFLAG_DIFFUSE, GlobalsAndShading),
        "ShaderNodeBsdfHairPrincipled" => {
            plain!("node_bsdf_hair_principled", [], GPU_MATFLAG_DIFFUSE, GlobalsAndShading)
        }
        "ShaderNodeBsdfMetallic" => metallic,
        "ShaderNodeBsdfPrincipled" => principled,
        "ShaderNodeBsdfRayPortal" => ray_portal,
        "ShaderNodeBsdfRefraction" => refraction,
        "ShaderNodeBsdfSheen" => plain!("node_bsdf_sheen", [2], GPU_MATFLAG_DIFFUSE, GlobalsAndShading),
        "ShaderNodeBsdfToon" => plain!("node_bsdf_toon", [3], GPU_MATFLAG_DIFFUSE, GlobalsAndShading),
        "ShaderNodeBsdfTranslucent" => {
            plain!("node_bsdf_translucent", [1], GPU_MATFLAG_TRANSLUCENT, GlobalsAndShading)
        }
        "ShaderNodeBsdfTransparent" => transparent,
        "ShaderNodeEeveeSpecular" => eevee_specular,
        "ShaderNodeEmission" => plain!("node_emission", [], GPU_MATFLAG_EMISSION, GlobalsAndShading),
        "ShaderNodeHoldout" => plain!("node_holdout", [], GPU_MATFLAG_HOLDOUT, GlobalsAndShading),
        "ShaderNodeMixShader" => plain!("node_mix_shader", [], 0, None),
        "ShaderNodeShaderToRGB" => plain!("node_shader_to_rgba", [], GPU_MATFLAG_SHADER_TO_RGBA, GlobalsAndShading),
        "ShaderNodeSubsurfaceScattering" => subsurface_scattering,
        "ShaderNodeVolumeAbsorption" => volume_absorption,
        "ShaderNodeVolumeCoefficients" => volume_coefficients,
        "ShaderNodeVolumePrincipled" => volume_principled,
        "ShaderNodeVolumeScatter" => volume_scatter,
        _ => return None,
    })
}

type Stacks = [GPUNodeStack];

/// A test of an input, false where there is no such input.
fn test(ins: &Stacks, index: usize, of: fn(&GPUNodeStack) -> bool) -> bool {
    ins.get(index).is_some_and(of)
}

fn multi_scatter(node: &ShaderNode<'_>) -> GPUNodeLink {
    constant(&[f32::from(u8::from(i32::from(node.node.custom1) == n::SHD_GLOSSY_MULTI_GGX))])
}

fn glass(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    default_from_shading(mat, ins, 5, "world_normals_get");
    mat.flag_set(GPU_MATFLAG_GLOSSY | GPU_MATFLAG_REFRACT);
    if test(ins, 0, GPUNodeStack::might_be_tinted) {
        mat.flag_set(GPU_MATFLAG_REFLECTION_MAYBE_COLORED | GPU_MATFLAG_REFRACTION_MAYBE_COLORED);
    }
    let extra = vec![multi_scatter(node), KERNEL_GLOBALS, SHADING_DATA];
    stack_link(mat, node, "node_bsdf_glass", ins, outs, extra)
}

fn glossy(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    default_from_shading(mat, ins, 4, "world_normals_get");
    mat.flag_set(GPU_MATFLAG_GLOSSY);
    if test(ins, 0, GPUNodeStack::might_be_tinted) {
        mat.flag_set(GPU_MATFLAG_REFLECTION_MAYBE_COLORED);
    }
    let extra = vec![multi_scatter(node), KERNEL_GLOBALS, SHADING_DATA];
    stack_link(mat, node, "node_bsdf_glossy", ins, outs, extra)
}

fn metallic(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let use_complex_ior = i32::from(node.node.custom2) == n::SHD_PHYSICAL_CONDUCTOR;
    default_from_shading(mat, ins, 7, "world_normals_get");
    mat.flag_set(GPU_MATFLAG_GLOSSY);
    let colors = if use_complex_ior { [2, 3] } else { [0, 1] };
    if colors.iter().any(|i| test(ins, *i, GPUNodeStack::might_be_tinted)) {
        mat.flag_set(GPU_MATFLAG_REFLECTION_MAYBE_COLORED);
    }
    let complex = constant(&[f32::from(u8::from(use_complex_ior))]);
    let extra = vec![multi_scatter(node), complex, KERNEL_GLOBALS, SHADING_DATA];
    stack_link(mat, node, "node_bsdf_metallic", ins, outs, extra)
}

/// The scale of the radius for a random walk (`random_walk_scale`).
fn random_walk_scale(method: i16) -> GPUNodeLink {
    constant(&[if i32::from(method) == n::SHD_SUBSURFACE_RANDOM_WALK { 4.0 * PI } else { 1.0 }])
}

fn principled(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    const BASE_COLOR: usize = 0;
    const METALLIC: usize = 1;
    const ALPHA: usize = 4;
    const THIN_WALL: usize = 5;
    const NORMAL: usize = 6;
    const SUBSURFACE_WEIGHT: usize = 9;
    const SPECULAR_TINT: usize = 15;
    const TRANSMISSION_WEIGHT: usize = 19;
    const COAT_WEIGHT: usize = 22;
    const COAT_TINT: usize = 25;
    const COAT_NORMAL: usize = 26;
    const SHEEN_WEIGHT: usize = 27;

    default_from_shading(mat, ins, NORMAL, "world_normals_get");
    default_from_shading(mat, ins, COAT_NORMAL, "world_normals_get");
    let not_zero = |i| test(ins, i, GPUNodeStack::socket_not_zero);
    let not_one = |i| test(ins, i, GPUNodeStack::socket_not_one);
    let tinted = |i| test(ins, i, GPUNodeStack::might_be_tinted);

    let use_diffuse = not_zero(SHEEN_WEIGHT) || (not_one(METALLIC) && not_one(TRANSMISSION_WEIGHT));
    let use_subsurf = not_zero(SUBSURFACE_WEIGHT) && use_diffuse;
    let use_refract = not_one(METALLIC) && not_zero(TRANSMISSION_WEIGHT);
    let use_coat = not_zero(COAT_WEIGHT);
    let use_translucent = use_subsurf && not_zero(THIN_WALL);

    let coat_tinted = use_coat && tinted(COAT_TINT);
    let refraction_tinted = use_refract && (tinted(BASE_COLOR) || coat_tinted);
    // `might_have_tinted_specular`.
    let mut specular_tinted = (not_zero(METALLIC) && tinted(BASE_COLOR)) || tinted(SPECULAR_TINT);
    specular_tinted |= coat_tinted;
    specular_tinted |= refraction_tinted && i32::from(node.node.custom1) == n::SHD_GLOSSY_MULTI_GGX;

    let flags = [
        (true, GPU_MATFLAG_GLOSSY),
        (use_diffuse, GPU_MATFLAG_DIFFUSE),
        (use_refract, GPU_MATFLAG_REFRACT),
        (use_subsurf && not_one(THIN_WALL), GPU_MATFLAG_SUBSURFACE),
        (not_one(ALPHA), GPU_MATFLAG_TRANSPARENT),
        (use_coat, GPU_MATFLAG_COAT),
        (use_translucent, GPU_MATFLAG_TRANSLUCENT),
        (specular_tinted, GPU_MATFLAG_REFLECTION_MAYBE_COLORED),
        (refraction_tinted, GPU_MATFLAG_REFRACTION_MAYBE_COLORED),
    ];
    mat.flag_set(flags.iter().filter(|(is_on, _)| *is_on).fold(0, |all, (_, flag)| all | flag));

    // Constants, so that the shader's compiler leaves the unused parts out.
    for (is_used, index) in
        [(use_coat, COAT_WEIGHT), (use_subsurf, SUBSURFACE_WEIGHT), (use_refract, TRANSMISSION_WEIGHT)]
    {
        if let Some(socket) = ins.get_mut(index).filter(|s| !is_used && s.link.is_none()) {
            socket.link = Some(constant(&[0.0]));
        }
    }
    let extra = vec![multi_scatter(node), random_walk_scale(node.node.custom2), KERNEL_GLOBALS, SHADING_DATA];
    stack_link(mat, node, "node_bsdf_principled", ins, outs, extra)
}

/// Whether a color is linked or not black, by its exact numbers.
fn is_linked_or_not_zero(ins: &Stacks, index: usize) -> bool {
    ins.get(index).is_some_and(|s| s.link.is_some() || s.vec().iter().take(3).any(|c| *c != 0.0))
}

fn ray_portal(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    if is_linked_or_not_zero(ins, 0) {
        mat.flag_set(GPU_MATFLAG_TRANSPARENT);
    }
    stack_link(mat, node, "node_bsdf_ray_portal", ins, outs, vec![KERNEL_GLOBALS, SHADING_DATA])
}

fn refraction(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    default_from_shading(mat, ins, 3, "world_normals_get");
    mat.flag_set(GPU_MATFLAG_REFRACT);
    if test(ins, 0, GPUNodeStack::might_be_tinted) {
        mat.flag_set(GPU_MATFLAG_REFRACTION_MAYBE_COLORED);
    }
    stack_link(mat, node, "node_bsdf_refraction", ins, outs, vec![KERNEL_GLOBALS, SHADING_DATA])
}

fn transparent(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    if is_linked_or_not_zero(ins, 0) {
        mat.flag_set(GPU_MATFLAG_TRANSPARENT);
        if test(ins, 0, GPUNodeStack::might_be_tinted) {
            mat.flag_set(GPU_MATFLAG_TRANSPARENT_MAYBE_COLORED);
        }
    }
    stack_link(mat, node, "node_bsdf_transparent", ins, outs, vec![KERNEL_GLOBALS, SHADING_DATA])
}

fn eevee_specular(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    default_from_shading(mat, ins, 5, "world_normals_get");
    default_from_shading(mat, ins, 8, "world_normals_get");
    let use_coat = test(ins, 6, GPUNodeStack::socket_not_zero);
    let mut flag = GPU_MATFLAG_DIFFUSE | GPU_MATFLAG_GLOSSY;
    if test(ins, 1, GPUNodeStack::might_be_tinted) {
        flag |= GPU_MATFLAG_REFLECTION_MAYBE_COLORED;
    }
    if use_coat {
        flag |= GPU_MATFLAG_COAT;
    }
    if test(ins, 4, GPUNodeStack::socket_not_zero) {
        flag |= GPU_MATFLAG_TRANSPARENT;
    }
    mat.flag_set(flag);
    let extra = vec![constant(&[f32::from(u8::from(use_coat))]), KERNEL_GLOBALS, SHADING_DATA];
    stack_link(mat, node, "node_eevee_specular", ins, outs, extra)
}

fn subsurface_scattering(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    default_from_shading(mat, ins, 6, "world_normals_get");
    mat.flag_set(GPU_MATFLAG_DIFFUSE | GPU_MATFLAG_SUBSURFACE);
    let extra = vec![random_walk_scale(node.node.custom1), KERNEL_GLOBALS, SHADING_DATA];
    stack_link(mat, node, "node_subsurface_scattering", ins, outs, extra)
}

fn volume_absorption(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    if test(ins, 1, GPUNodeStack::socket_not_zero) && test(ins, 0, GPUNodeStack::socket_not_white) {
        mat.flag_set(GPU_MATFLAG_VOLUME_ABSORPTION);
    }
    stack_link(mat, node, "node_volume_absorption", ins, outs, vec![KERNEL_GLOBALS, SHADING_DATA])
}

fn volume_coefficients(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    if test(ins, 2, GPUNodeStack::socket_not_black) {
        mat.flag_set(GPU_MATFLAG_VOLUME_SCATTER | GPU_MATFLAG_VOLUME_ABSORPTION);
    }
    if test(ins, 1, GPUNodeStack::socket_not_black) {
        mat.flag_set(GPU_MATFLAG_VOLUME_ABSORPTION);
    }
    stack_link(mat, node, "node_volume_coefficients", ins, outs, vec![KERNEL_GLOBALS, SHADING_DATA])
}

/// `attribute_post_process`: fixes the color and the temperature of a volume.
fn attribute_post_process(mat: &mut GPUMaterial, name: &str, link: GPUNodeLink) -> Option<GPUNodeLink> {
    let function = match name {
        "color" => "node_attribute_color",
        "temperature" => "node_attribute_temperature",
        _ => return Some(link),
    };
    mat.link1(function, vec![KERNEL_GLOBALS, link])
}

fn volume_principled(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let use_blackbody = test(ins, 8, GPUNodeStack::socket_not_zero);
    if test(ins, 2, GPUNodeStack::socket_not_zero) && test(ins, 0, GPUNodeStack::socket_not_black) {
        mat.flag_set(GPU_MATFLAG_VOLUME_SCATTER | GPU_MATFLAG_VOLUME_ABSORPTION);
    }
    if test(ins, 2, GPUNodeStack::socket_not_zero) && test(ins, 5, GPUNodeStack::socket_not_white) {
        mat.flag_set(GPU_MATFLAG_VOLUME_ABSORPTION);
    }
    let [mut density, mut color, mut temperature] = [const { None }; 3];
    for index in 0..node.node.inputs.len() {
        let socket = node.input(index);
        let SocketValue::String(name) = &socket.value else { continue };
        if socket.ty != SOCK_STRING || name.is_empty() {
            continue;
        }
        let (place, is_one) = match &*socket.name {
            "Density Attribute" => (&mut density, true),
            "Color Attribute" => (&mut color, true),
            "Temperature Attribute" if use_blackbody => (&mut temperature, false),
            _ => continue,
        };
        let link = mat.attribute(GPUAttributeDomain::AutoFromName, name);
        if is_one {
            mat.graph.attribute_default_one(&link);
        }
        *place = attribute_post_process(mat, name, link);
    }
    let or_white = |link: Option<GPUNodeLink>| link.unwrap_or_else(|| constant(&[1.0; 4]));
    let size = CM_TABLE + 1;
    let data = if use_blackbody {
        crate::shader::colormanagement::blackbody_temperature_to_rgb_table(size, 800.0, 12000.0)
    } else {
        vec![[0.0; 4]; size]
    };
    let (spectrum, layer) = mat.color_band(&data);
    let extra = vec![
        or_white(density),
        or_white(color),
        or_white(temperature),
        spectrum,
        constant(&[layer]),
        KERNEL_GLOBALS,
        SHADING_DATA,
    ];
    stack_link(mat, node, "node_volume_principled", ins, outs, extra)
}

fn volume_scatter(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    if test(ins, 1, GPUNodeStack::socket_not_zero) && test(ins, 0, GPUNodeStack::socket_not_black) {
        mat.flag_set(GPU_MATFLAG_VOLUME_SCATTER | GPU_MATFLAG_VOLUME_ABSORPTION);
    }
    stack_link(mat, node, "node_volume_scatter", ins, outs, vec![KERNEL_GLOBALS, SHADING_DATA])
}
