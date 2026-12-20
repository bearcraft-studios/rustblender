// SPDX-FileCopyrightText: 2018-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/workbench/workbench_shader_shared.hh and shaders/
// workbench_common.bsl.hh (v5.3.1). `WorldData` on the Rust side is in ../workbench_shader_shared.rs.
#include "draw_shader_shared.wgsl"

struct SolidLightData {
    direction: vec4<f32>,
    specular_color: vec4<f32>,
    // rgb: diffuse colour, a: wrapped lighting factor.
    diffuse_color_wrap: vec4<f32>,
};

struct WorldData {
    viewport_size: vec2<f32>,
    viewport_size_inv: vec2<f32>,
    object_outline_color: vec4<f32>,
    shadow_direction_vs: vec4<f32>,
    shadow_focus: f32,
    shadow_shift: f32,
    shadow_mul: f32,
    shadow_add: f32,
    lights: array<SolidLightData, 4>,
    ambient_color: vec4<f32>,
    cavity_sample_start: i32,
    cavity_sample_end: i32,
    cavity_sample_count_inv: f32,
    cavity_jitter_scale: f32,
    cavity_valley_factor: f32,
    cavity_ridge_factor: f32,
    cavity_attenuation: f32,
    cavity_distance: f32,
    curvature_ridge: f32,
    curvature_valley: f32,
    ui_scale: f32,
    _pad0: f32,
    matcap_orientation: i32,
    use_specular: i32,
    xray_mode: i32,
    xray_alpha: f32,
    background_color: vec4<f32>,
};

const WORKBENCH_LIGHTING_STUDIO: i32 = 0;
const WORKBENCH_LIGHTING_MATCAP: i32 = 1;
const WORKBENCH_LIGHTING_FLAT: i32 = 2;

// From http://aras-p.info/texts/CompactNormalStorage.html, method 4: sphere-map transform.
fn normal_decode(enc: vec4<f32>) -> vec3<f32> {
    let fenc = enc.xy * 4.0 - 2.0;
    let f = dot(fenc, fenc);
    let g = sqrt(1.0 - f / 4.0);
    return vec3<f32>(fenc * g, 1.0 - f / 2.0);
}

fn normal_encode(front_face: bool, n_in: vec3<f32>) -> vec2<f32> {
    let n = normalize(select(-n_in, n_in, front_face));
    let p = sqrt(n.z * 8.0 + 8.0);
    return clamp(n.xy / p + 0.5, vec2<f32>(0.0), vec2<f32>(1.0));
}

// Two values in the alpha of a half-float target (10 bits of mantissa): roughness in 5 bits,
// metallic, which matters less, in 3.
fn float_pair_encode(v1: f32, v2: f32) -> f32 {
    let iv1 = i32(v1 * 31.0);
    let iv2 = i32(v2 * 7.0) << 5u;
    return f32(iv1 | iv2);
}

fn float_pair_decode(data: f32) -> vec2<f32> {
    let idata = i32(data);
    return vec2<f32>(f32(idata & 0x1F) * (1.0 / 31.0), f32(idata >> 5u) * (1.0 / 7.0));
}
