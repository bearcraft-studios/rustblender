// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/nodes/shader/nodes/node_shader_tex_*.cc (v5.3.1).

//! The textures.

use super::GpuFn;
use super::inputs::normalize_output;
use super::names_generated as n;
use crate::shader::colormanagement::XYZ_TO_RGB;
use crate::shader::gpu_material::ImageInfo;
use crate::shader::node_shader_util::{
    KERNEL_GLOBALS, SHADING_DATA, ShaderNode, constant, default_from_shading, link_of, node_shader_gpu_bump_tex_coord,
    node_shader_gpu_default_tex_coord, node_shader_gpu_tex_mapping, stack_link, uniform,
};
use gpu::material::gpu_material::*;
use gpu::material::gpu_node_graph::{GPUAttributeDomain, GPUNodeLink, GPUNodeStack};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub(super) fn gpu_fn(idname: &str) -> Option<GpuFn> {
    Some(match idname {
        "ShaderNodeTexBrick" => |mat, node, ins, outs| {
            let tex: dna::NodeTexBrick = node.storage();
            let extra = vec![
                uniform(&[tex.offset]),
                constant(&[tex.offset_freq as f32]),
                uniform(&[tex.squash]),
                constant(&[tex.squash_freq as f32]),
            ];
            texture(mat, node, &tex.base, "node_tex_brick", ins, outs, extra)
        },
        "ShaderNodeTexChecker" => |mat, node, ins, outs| {
            let tex: dna::NodeTexChecker = node.storage();
            texture(mat, node, &tex.base, "node_tex_checker", ins, outs, Vec::new())
        },
        "ShaderNodeTexCoord" => tex_coord,
        "ShaderNodeTexEnvironment" => tex_environment,
        "ShaderNodeTexGabor" => |mat, node, ins, outs| {
            let tex: dna::NodeTexGabor = node.storage();
            let extra = vec![constant(&[f32::from(tex.r#type)])];
            texture(mat, node, &tex.base, "node_tex_gabor", ins, outs, extra)
        },
        "ShaderNodeTexGradient" => |mat, node, ins, outs| {
            let tex: dna::NodeTexGradient = node.storage();
            let extra = vec![constant(&[tex.gradient_type as f32])];
            texture(mat, node, &tex.base, "node_tex_gradient", ins, outs, extra)
        },
        "ShaderNodeTexImage" => tex_image,
        "ShaderNodeTexMagic" => |mat, node, ins, outs| {
            let tex: dna::NodeTexMagic = node.storage();
            texture(mat, node, &tex.base, "node_tex_magic", ins, outs, vec![constant(&[tex.depth as f32])])
        },
        "ShaderNodeTexNoise" => |mat, node, ins, outs| {
            let tex: dna::NodeTexNoise = node.storage();
            let compute_color = outs.get(1).is_some_and(|s| s.hasoutput);
            let extra = vec![constant(&[f32::from(tex.normalize)]), constant(&[f32::from(u8::from(compute_color))])];
            let name = n::tex_noise(i32::from(tex.r#type) * 8 + tex.dimensions);
            name.is_some_and(|name| texture(mat, node, &tex.base, name, ins, outs, extra))
        },
        "ShaderNodeTexSky" => tex_sky,
        "ShaderNodeTexVoronoi" => |mat, node, ins, outs| {
            let tex: dna::NodeTexVoronoi = node.storage();
            let extra = vec![constant(&[tex.distance as f32]), constant(&[tex.normalize as f32])];
            let name = n::tex_voronoi(tex.feature * 8 + tex.dimensions);
            name.is_some_and(|name| texture(mat, node, &tex.base, name, ins, outs, extra))
        },
        "ShaderNodeTexWave" => |mat, node, ins, outs| {
            let tex: dna::NodeTexWave = node.storage();
            let settings = [tex.wave_type, tex.bands_direction, tex.rings_direction, tex.wave_profile];
            let extra = settings.iter().map(|v| constant(&[*v as f32])).collect();
            texture(mat, node, &tex.base, "node_tex_wave", ins, outs, extra)
        },
        "ShaderNodeTexWhiteNoise" => |mat, node, ins, outs| {
            let name = match node.node.custom1 {
                1 => "node_white_noise_1d",
                2 => "node_white_noise_2d",
                3 => "node_white_noise_3d",
                4 => "node_white_noise_4d",
                _ => return false,
            };
            stack_link(mat, node, name, ins, outs, Vec::new())
        },
        _ => return None,
    })
}

type Stacks = [GPUNodeStack];

/// The place a texture is read at when none is linked, and the mapping of its settings.
fn default_coord_and_mapping(mat: &mut GPUMaterial, base: &dna::NodeTexBase, ins: &mut Stacks) {
    if let Some(coord) = ins.first_mut() {
        node_shader_gpu_default_tex_coord(mat, &mut coord.link);
        node_shader_gpu_tex_mapping(mat, base, coord);
    }
}

fn texture(
    mat: &mut GPUMaterial,
    node: &ShaderNode<'_>,
    base: &dna::NodeTexBase,
    name: &str,
    ins: &mut Stacks,
    outs: &mut Stacks,
    extra: Vec<GPUNodeLink>,
) -> bool {
    default_coord_and_mapping(mat, base, ins);
    stack_link(mat, node, name, ins, outs, extra)
}

fn tex_coord(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    // Only the last number of the matrix is read when there is no object.
    let object = node.node.id;
    let matrix = if object.is_null() { None } else { node.sources.world_to_object(object) };
    if !object.is_null() && matrix.is_none() {
        mat.not_ported.push("Texture Coordinate: the object".to_owned());
    }
    let matrix = uniform(matrix.unwrap_or_default().as_flattened());
    let orco = if outs.first().is_some_and(|s| s.hasoutput) {
        mat.attribute(GPUAttributeDomain::Orco, "")
    } else {
        constant(&[0.0; 4])
    };
    let mtface = mat.attribute(GPUAttributeDomain::AutoFromName, "");
    let extra = vec![matrix, orco, mtface, KERNEL_GLOBALS, SHADING_DATA];
    stack_link(mat, node, "node_tex_coord", ins, outs, extra);
    for (i, out) in outs.iter_mut().enumerate() {
        node_shader_gpu_bump_tex_coord(mat, &mut out.link);
        // The normal and the reflection.
        if matches!(i, 1 | 6) {
            normalize_output(mat, out);
        }
    }
    true
}

const FILTER_LINEAR: u32 = 1;
const FILTER_MIPMAP: u32 = 1 << 1;
/// `GPU_SAMPLER_FILTERING_ANISOTROPIC_ENABLE`, all the bits of the amounts.
const FILTER_ANISOTROPIC: u32 = (2 | 3 | 4 | 5) << 2;
const EXTEND: u32 = 0;
const REPEAT: u32 = 1;
const MIRRORED_REPEAT: u32 = 2;
const CLAMP_TO_BORDER: u32 = 3;

/// `GPUSamplerState::as_uint`.
fn sampler(filtering: u32, extend_x: u32, extend_yz: u32) -> u32 {
    ((((filtering << 4) | extend_x) << 4) | extend_yz) << 16
}

/// What `BKE_image_user_match` compares of an `ImageUser`.
fn image_user(iuser: &dna::ImageUser) -> [i32; 9] {
    [
        iuser.frames,
        iuser.offset,
        iuser.sfra,
        i32::from(iuser.cycl),
        i32::from(iuser.multi_index),
        i32::from(iuser.view),
        i32::from(iuser.layer),
        i32::from(iuser.pass),
        iuser.tile,
    ]
}

/// The alpha of a color read from an image: `has_alpha_output` tells whether the alpha is used too,
/// which makes the color one without alpha multiplied in.
fn fix_alpha(mat: &mut GPUMaterial, image: &ImageInfo, out: &mut GPUNodeStack, has_alpha_output: Option<bool>) {
    let Some(link) = out.link.clone().filter(|_| out.hasoutput) else { return };
    let ignores = matches!(image.alpha_mode, n::IMA_ALPHA_IGNORE | n::IMA_ALPHA_CHANNEL_PACKED) || image.is_data;
    let is_premultiplied = image.alpha_mode == n::IMA_ALPHA_PREMUL;
    let name = match (is_premultiplied, has_alpha_output) {
        _ if ignores => "color_alpha_clear",
        (true, Some(true)) => "color_alpha_unpremultiply",
        (true, _) | (false, Some(true)) => "color_alpha_clear",
        (false, _) => "color_alpha_premultiply",
    };
    out.link = mat.link1(name, vec![link]);
}

/// The image of a node: None without one, for which there is a function that gives a warning color.
fn image_of(mat: &mut GPUMaterial, node: &ShaderNode<'_>) -> Option<ImageInfo> {
    if node.node.id.is_null() {
        return None;
    }
    node.sources.image(node.node.id).or_else(|| {
        mat.not_ported.push(format!("{}: the image was not given", node.node.name));
        None
    })
}

fn tex_environment(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let tex: dna::NodeTexEnvironment = node.storage();
    let Some(image) = image_of(mat, node) else {
        return stack_link(mat, node, "node_tex_environment_empty", ins, outs, Vec::new());
    };
    if link_of(ins, 0).is_none() {
        default_from_shading(mat, ins, 0, "node_tex_coord_position");
        if let Some(coord) = ins.first_mut() {
            node_shader_gpu_bump_tex_coord(mat, &mut coord.link);
        }
    }
    let Some(coord) = ins.first_mut() else { return false };
    node_shader_gpu_tex_mapping(mat, &tex.base, coord);
    let is_equirectangular = tex.projection == n::SHD_PROJ_EQUIRECTANGULAR;
    let (name, mut filtering, extend_x) = if is_equirectangular {
        ("node_tex_environment_equirectangular", FILTER_LINEAR, REPEAT)
    } else {
        ("node_tex_environment_mirror_ball", FILTER_LINEAR | FILTER_ANISOTROPIC | FILTER_MIPMAP, EXTEND)
    };
    coord.link = mat.link1(name, coord.link.take().into_iter().collect());
    let function = match tex.interpolation {
        n::SHD_INTERP_LINEAR => "node_tex_image_linear",
        n::SHD_INTERP_CLOSEST => {
            filtering &= !(FILTER_LINEAR | FILTER_MIPMAP);
            "node_tex_image_linear"
        }
        _ => "node_tex_image_cubic",
    };
    let link = mat.graph.image(image.id, Some(image_user(&tex.iuser)), sampler(filtering, extend_x, EXTEND));
    let inputs = coord.link.clone().into_iter().chain([link, KERNEL_GLOBALS]).collect();
    let color = mat.link1(function, inputs);
    if let Some(out) = outs.first_mut() {
        out.link = color;
        fix_alpha(mat, &image, out, None);
    }
    true
}

fn tex_image(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let tex: dna::NodeTexImage = node.storage();
    let Some(image) = image_of(mat, node) else {
        return stack_link(mat, node, "node_tex_image_empty", ins, outs, Vec::new());
    };
    let Some(coord) = ins.first_mut() else { return false };
    if coord.link.is_none() {
        coord.link = Some(mat.attribute(GPUAttributeDomain::AutoFromName, ""));
        node_shader_gpu_bump_tex_coord(mat, &mut coord.link);
    }
    node_shader_gpu_tex_mapping(mat, &tex.base, coord);
    let extend = match tex.extension {
        n::SHD_IMAGE_EXTENSION_REPEAT => REPEAT,
        n::SHD_IMAGE_EXTENSION_CLIP => CLAMP_TO_BORDER,
        n::SHD_IMAGE_EXTENSION_MIRROR => MIRRORED_REPEAT,
        _ => EXTEND,
    };
    let filtering =
        if tex.interpolation == n::SHD_INTERP_CLOSEST { 0 } else { FILTER_ANISOTROPIC | FILTER_LINEAR | FILTER_MIPMAP };
    let state = sampler(filtering, extend, extend);
    let iuser = Some(image_user(&tex.iuser));
    let use_cubic = matches!(tex.interpolation, n::SHD_INTERP_CUBIC | n::SHD_INTERP_SMART);
    let plain_name = if use_cubic { "node_tex_image_cubic" } else { "node_tex_image_linear" };
    match tex.projection {
        n::SHD_PROJ_FLAT if image.is_tiled => {
            let name = if use_cubic { "node_tex_tile_cubic" } else { "node_tex_tile_linear" };
            let (tiles, mapping) = mat.graph.image_tiled(image.id, iuser, state);
            stack_link(mat, node, name, ins, outs, vec![tiles, mapping]);
        }
        n::SHD_PROJ_FLAT => {
            let link = mat.graph.image(image.id, iuser, state);
            stack_link(mat, node, plain_name, ins, outs, vec![link, KERNEL_GLOBALS]);
        }
        n::SHD_PROJ_BOX => {
            let name = if use_cubic { "tex_box_sample_cubic" } else { "tex_box_sample_linear" };
            let coord = coord.link.clone();
            let link = mat.graph.image(image.id, iuser, state);
            let normal = mat.link1("world_normals_get", vec![SHADING_DATA]);
            let to_object = normal.into_iter().chain([KERNEL_GLOBALS, SHADING_DATA]).collect();
            let normal = mat.link1("normal_transform_world_to_object", to_object);
            let inputs = coord.into_iter().chain(normal.clone()).chain([link, KERNEL_GLOBALS]).collect();
            let colors = mat.link(name, inputs);
            let blend = uniform(&[tex.projection_blend]);
            let inputs = normal.into_iter().chain(colors).chain([blend]).collect();
            for (out, link) in outs.iter_mut().zip(mat.link("tex_box_blend", inputs)) {
                out.link = Some(link);
            }
        }
        n::SHD_PROJ_SPHERE | n::SHD_PROJ_TUBE => {
            let link = mat.graph.image(image.id, iuser, sampler(filtering & !FILTER_MIPMAP, extend, extend));
            let is_sphere = tex.projection == n::SHD_PROJ_SPHERE;
            let name = if is_sphere { "point_map_to_sphere" } else { "point_map_to_tube" };
            coord.link = mat.link1("point_texco_remap_square", coord.link.take().into_iter().collect());
            coord.link = mat.link1(name, coord.link.take().into_iter().collect());
            stack_link(mat, node, plain_name, ins, outs, vec![link, KERNEL_GLOBALS]);
        }
        _ => {}
    }
    let has_alpha_output = outs.get(1).is_some_and(|s| s.hasoutput);
    if let Some(out) = outs.first_mut() {
        fix_alpha(mat, &image, out, Some(has_alpha_output));
    }
    true
}

/// `sky_perez_function`.
fn perez([l0, l1, l2, l3, l4]: [f32; 5], theta: f32, gamma: f32) -> f32 {
    let (ctheta, cgamma) = (theta.cos(), gamma.cos());
    let first = 1.0 + f64::from(l0 * (l1 / ctheta).exp());
    let second = 1.0 + f64::from(l2 * (l3 * gamma).exp()) + f64::from(l4 * cgamma * cgamma);
    (first * second) as f32
}

/// `sky_precompute_old`: the radiance, and the settings of Y, x and y.
fn precompute_preetham(theta: f32, turbidity: f32) -> ([f32; 3], [[f32; 5]; 3]) {
    let theta2 = theta * theta;
    let theta3 = theta2 * theta;
    let t = turbidity;
    let t2 = t * t;
    let chi = (f64::from(4.0f32 / 9.0 - t / 120.0) * (std::f64::consts::PI - f64::from(2.0 * theta))) as f32;
    let radiance = [
        ((4.0453 * t - 4.9710) * chi.tan() - 0.2155 * t + 2.4192) * 0.06,
        (0.00166 * theta3 - 0.00375 * theta2 + 0.00209 * theta) * t2
            + (-0.02903 * theta3 + 0.06377 * theta2 - 0.03202 * theta + 0.00394) * t
            + (0.11693 * theta3 - 0.21196 * theta2 + 0.06052 * theta + 0.25886),
        (0.00275 * theta3 - 0.00610 * theta2 + 0.00317 * theta) * t2
            + (-0.04214 * theta3 + 0.08970 * theta2 - 0.04153 * theta + 0.00516) * t
            + (0.15346 * theta3 - 0.26756 * theta2 + 0.06670 * theta + 0.26688),
    ];
    let config = [
        [0.1787 * t - 1.4630, -0.3554 * t + 0.4275, -0.0227 * t + 5.3251, 0.1206 * t - 2.5771, -0.0670 * t + 0.3703],
        [-0.0193 * t - 0.2592, -0.0665 * t + 0.0008, -0.0004 * t + 0.2125, -0.0641 * t - 0.8989, -0.0033 * t + 0.0452],
        [-0.0167 * t - 0.2608, -0.0950 * t + 0.0092, -0.0079 * t + 0.2102, -0.0441 * t - 1.6537, -0.0109 * t + 0.0529],
    ];
    let mut out = radiance;
    for (value, config) in out.iter_mut().zip(config) {
        *value /= perez(config, 0.0, theta);
        // Twice, as the original does.
        *value /= perez(config, 0.0, theta);
    }
    (out, config)
}

/// `sky_simplify_elevation_rotation`.
fn simplify_elevation_rotation(elevation: f32, rotation: f32) -> (f32, f32) {
    let mut elevation = elevation % TAU;
    let mut rotation = rotation;
    if elevation.abs() >= PI {
        elevation -= 2f32.copysign(elevation) * PI;
    }
    if !(-FRAC_PI_2 < elevation && elevation < FRAC_PI_2) {
        elevation = PI.copysign(elevation) - elevation;
        rotation += PI;
    }
    rotation %= TAU;
    if rotation < 0.0 {
        rotation += TAU;
    }
    (elevation, TAU - rotation)
}

fn tex_sky(mat: &mut GPUMaterial, node: &ShaderNode<'_>, ins: &mut Stacks, outs: &mut Stacks) -> bool {
    let tex: dna::NodeTexSky = node.storage();
    default_coord_and_mapping(mat, &tex.base, ins);
    let [x, y, z] = tex.sun_direction;
    let sun_angles = [z.acos(), x.atan2(y)];
    let xyz_to_rgb = XYZ_TO_RGB.map(|row| uniform(&row));
    if tex.sky_model == n::SHD_SKY_PREETHAM {
        let (radiance, config) = precompute_preetham(sun_angles[0], tex.turbidity);
        let mut extra = Vec::new();
        for [a, b, c, d, e] in config {
            extra.extend([uniform(&[a, b, c, d]), uniform(&[e])]);
        }
        extra.extend([uniform(&sun_angles), uniform(&radiance)]);
        extra.extend(xyz_to_rgb);
        return stack_link(mat, node, "node_tex_sky_preetham", ins, outs, extra);
    }
    if tex.sky_model == n::SHD_SKY_HOSEK {
        // intern/sky/source/sky_hosek.cpp: the function is right, its numbers are missing.
        mat.not_ported.push("Sky Texture: the settings of the Hosek / Wilkie model".to_owned());
        let sun_angles = [sun_angles[0].min(FRAC_PI_2), sun_angles[1]];
        let mut extra = vec![uniform(&[0.0; 4]); 6];
        extra.extend([uniform(&[0.0; 3]), uniform(&sun_angles), uniform(&[0.0; 3])]);
        extra.extend(xyz_to_rgb);
        return stack_link(mat, node, "node_tex_sky_hosekwilkie", ins, outs, extra);
    }
    // intern/sky/source/sky_{single,multiple}_scattering.cpp: the picture and the sun's colors.
    mat.not_ported.push("Sky Texture: the sky's picture and the sun of the scattering models".to_owned());
    let (elevation, rotation) = simplify_elevation_rotation(tex.sun_elevation, tex.sun_rotation);
    let sky_type = if tex.sky_model == n::SHD_SKY_SINGLE_SCATTERING { 0.0 } else { 1.0 };
    let sun_size = if tex.sun_disc != 0 { tex.sun_size.max(0.0005) } else { -1.0 };
    let (sky, layer) = mat.image_sky(&[], sampler(FILTER_LINEAR, REPEAT, EXTEND));
    let mut extra = vec![constant(&[sky_type]), uniform(&[rotation])];
    extra.extend(xyz_to_rgb);
    extra.extend([
        uniform(&[0.0; 3]),
        uniform(&[0.0; 3]),
        uniform(&[elevation, sun_size, tex.sun_intensity, -earth_intersection_angle(tex.altitude)]),
        sky,
        constant(&[layer]),
    ]);
    stack_link(mat, node, "node_tex_sky_nishita", ins, outs, extra)
}

/// `SKY_earth_intersection_angle`: between the horizon and a view that just touches the ground.
fn earth_intersection_angle(altitude: f32) -> f32 {
    const EARTH_RADIUS: f32 = 6371.0;
    FRAC_PI_2 - (EARTH_RADIUS / (EARTH_RADIUS + altitude / 1000.0)).asin()
}
