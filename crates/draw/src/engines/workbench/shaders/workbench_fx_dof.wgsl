// SPDX-FileCopyrightText: 2019-2022 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/workbench/shaders/workbench_fx_dof.bsl.hh (v5.3.1).
//
// Separable Hexagonal Bokeh Blur by Colin Barre-Brisebois
// https://colinbarrebrisebois.com/2017/04/18/hexagonal-bokeh-blur-revisited-part-1-basic-3-pass-version/
// Converted and adapted from HLSL to GLSL by Clement Foucault. Each step is made of this file with
// its name defined.
#include "gpu_shader_fullscreen.wgsl"
#include "draw_shader_shared.wgsl"

const MAX_COC_SIZE: f32 = 100.0;

fn dof_encode_coc(near: f32, far: f32) -> vec2<f32> {
    return vec2<f32>(near, far) / MAX_COC_SIZE;
}

fn dof_decode_coc(cocs: vec2<f32>) -> f32 {
    return max(cocs.x, cocs.y) * MAX_COC_SIZE;
}

fn dof_decode_signed_coc(cocs: vec2<f32>) -> f32 {
    return select(-cocs.y, cocs.x, cocs.x > cocs.y) * MAX_COC_SIZE;
}

fn reduce_max(v: vec4<f32>) -> f32 {
    return max(max(v.x, v.y), max(v.z, v.w));
}

fn sum_weighted(v0: vec4<f32>, v1: vec4<f32>, v2: vec4<f32>, v3: vec4<f32>, w: vec4<f32>) -> vec4<f32> {
    let sum = w.x + w.y + w.z + w.w;
    let rcp = select(1.0 / sum, 0.0, sum == 0.0);
    return (v0 * w.x + v1 * w.y + v2 * w.z + v3 * w.w) * rcp;
}

// The near and far fields premultiplied by the circle of confusion, weighted by how close each is
// to the biggest one so that nothing bleeds. Far pixels have priority.
fn coc_weights(cocs_near: vec4<f32>, cocs_far: vec4<f32>, coc_near: f32, coc_far: f32) -> vec4<f32> {
    let zero = vec4<f32>(0.0);
    let one = vec4<f32>(1.0);
    let near_weights = step(zero, cocs_near) * clamp(1.0 - abs(coc_near - cocs_near), zero, one);
    let far_weights = step(zero, cocs_far) * clamp(1.0 - abs(coc_far - cocs_far), zero, one);
    return select(near_weights, far_weights, any(far_weights != zero));
}

#ifdef DOF_PARAMS
fn calculate_coc(z_depth: f32) -> f32 {
    let aperture_size = push.dof_params.x;
    let dist = push.dof_params.y;
    let invsensor_size = push.dof_params.z;
    return aperture_size * (dist / z_depth - 1.0) * invsensor_size;
}
#endif

struct ColorAndCoc {
    @location(0) color: vec4<f32>,
    @location(1) cocs: vec2<f32>,
};

#ifdef DOF_PREPARE
// Step 0: half resolution.
@fragment
fn dof_prepare(@builtin(position) frag_co: vec4<f32>) -> ColorAndCoc {
    let texel = vec4<i32>(frag_co.xyxy) * 2 + vec4<i32>(0, 0, 1, 1);
    let color1 = textureLoad(scene_color_tx, texel.xy, 0);
    let color2 = textureLoad(scene_color_tx, texel.zw, 0);
    let color3 = textureLoad(scene_color_tx, texel.zy, 0);
    let color4 = textureLoad(scene_color_tx, texel.xw, 0);
    let view = view_buf[0];
    let cocs_near = vec4<f32>(
        calculate_coc(view_depth_screen_to_view(view, textureLoad(scene_depth_tx, texel.xy, 0).r)),
        calculate_coc(view_depth_screen_to_view(view, textureLoad(scene_depth_tx, texel.zw, 0).r)),
        calculate_coc(view_depth_screen_to_view(view, textureLoad(scene_depth_tx, texel.zy, 0).r)),
        calculate_coc(view_depth_screen_to_view(view, textureLoad(scene_depth_tx, texel.xw, 0).r)));
    let cocs_far = -cocs_near;
    let coc_near = max(reduce_max(cocs_near), 0.0);
    let coc_far = max(reduce_max(cocs_far), 0.0);
    let w = coc_weights(cocs_near, cocs_far, coc_near, coc_far);
    var out: ColorAndCoc;
    out.color = clamp(sum_weighted(color1, color2, color3, color4, w), vec4<f32>(0.0), vec4<f32>(3.0));
    out.cocs = dof_encode_coc(coc_near, coc_far);
    return out;
}
#endif

#ifdef DOF_DOWNSAMPLE
// Step 1: quarter and eighth resolution.
@fragment
fn dof_downsample(@builtin(position) frag_co: vec4<f32>) -> ColorAndCoc {
    var texel = frag_co.xyxy * 2.0 + vec4<f32>(0.0, 0.0, 1.0, 1.0);
    texel = (texel - 0.5) / vec4<f32>(vec2<f32>(textureDimensions(scene_color_tx)).xyxy);
    let color1 = textureSampleLevel(scene_color_tx, scene_color_tx_samp, texel.xy, 0.0);
    let color2 = textureSampleLevel(scene_color_tx, scene_color_tx_samp, texel.zw, 0.0);
    let color3 = textureSampleLevel(scene_color_tx, scene_color_tx_samp, texel.zy, 0.0);
    let color4 = textureSampleLevel(scene_color_tx, scene_color_tx_samp, texel.xw, 0.0);
    let cocs1 = textureSampleLevel(input_coc_tx, input_coc_tx_samp, texel.xy, 0.0).rg;
    let cocs2 = textureSampleLevel(input_coc_tx, input_coc_tx_samp, texel.zw, 0.0).rg;
    let cocs3 = textureSampleLevel(input_coc_tx, input_coc_tx_samp, texel.zy, 0.0).rg;
    let cocs4 = textureSampleLevel(input_coc_tx, input_coc_tx_samp, texel.xw, 0.0).rg;
    let cocs_near = vec4<f32>(cocs1.r, cocs2.r, cocs3.r, cocs4.r) * MAX_COC_SIZE;
    let cocs_far = vec4<f32>(cocs1.g, cocs2.g, cocs3.g, cocs4.g) * MAX_COC_SIZE;
    let coc_near = reduce_max(cocs_near);
    let coc_far = reduce_max(cocs_far);
    let w = coc_weights(cocs_near, cocs_far, coc_near, coc_far);
    var out: ColorAndCoc;
    out.color = sum_weighted(color1, color2, color3, color4, w);
    out.cocs = dof_encode_coc(coc_near, coc_far);
    return out;
}
#endif

#ifdef DOF_BLUR1
// Step 2: gathers samples in the shape of the aperture.
const DOF_SAMPLE_COUNT: i32 = 49;

fn get_random_vector(frag_co: vec2<f32>, offset: f32) -> vec2<f32> {
    // Interleaved gradient noise by Jorge Jimenez
    // http://www.iryoku.com/next-generation-post-processing-in-call-of-duty-advanced-warfare
    let ign = fract(offset + 52.9829189 * fract(0.06711056 * frag_co.x + 0.00583715 * frag_co.y));
    let bn = textureLoad(noise_tx, vec2<i32>(frag_co) % 64, 0).a;
    let ang = M_PI * 2.0 * fract(bn + offset);
    return vec2<f32>(cos(ang), sin(ang)) * sqrt(ign);
}

@fragment
fn dof_blur1(@builtin(position) frag_co: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = frag_co.xy * push.inverted_viewport_size * 2.0;
    let size = vec2<f32>(textureDimensions(half_res_color_tx));
    let texel = vec2<i32>(uv * size);
    var color = vec4<f32>(0.0);
    var tot = 0.0;
    var coc = dof_decode_coc(textureLoad(input_coc_tx, texel, 0).rg);
    let max_radius = coc;
    let noise = get_random_vector(frag_co.xy, push.noise_offset) * 0.2 * clamp(max_radius * 0.2 - 4.0, 0.0, 1.0);
    for (var i = 0; i < DOF_SAMPLE_COUNT; i++) {
        let tc = uv + (noise + dof_samples[i].xy) * push.inverted_viewport_size * max_radius;
        // The biggest of the two circles.
        coc = abs(dof_decode_signed_coc(textureSample(input_coc_tx, input_coc_tx_samp, tc).rg));
        let lod = log2(clamp((coc + min(coc, max_radius)) * 0.5 - 21.0, 0.0, 16.0) * 0.25);
        let samp = textureSampleLevel(half_res_color_tx, half_res_color_tx_samp, tc, lod);
        let radius = dof_samples[i].z * max_radius;
        let weight = abs(coc) * smoothstep(radius - 0.5, radius + 0.5, abs(coc));
        color += samp * weight;
        tot += weight;
    }
    if (tot > 0.0) {
        return color / tot;
    }
    return textureSampleLevel(half_res_color_tx, half_res_color_tx_samp, uv, 0.0);
}
#endif

#ifdef DOF_BLUR2
// Step 3: 3x3 median filter, Morgan McGuire and Kyle Whitson, http://graphics.cs.williams.edu
// SPDX-License-Identifier: BSD-2-Clause
// Copyright 2006 Morgan McGuire and Williams College, All rights reserved.
var<private> v: array<vec4<f32>, 9>;

fn s2(a: i32, b: i32) {
    let temp = v[a];
    v[a] = min(temp, v[b]);
    v[b] = max(temp, v[b]);
}

fn mn3(a: i32, b: i32, c: i32) {
    s2(a, b);
    s2(a, c);
}

fn mx3(a: i32, b: i32, c: i32) {
    s2(b, c);
    s2(a, c);
}

@fragment
fn dof_blur2(@builtin(position) frag_co: vec4<f32>) -> @location(0) vec4<f32> {
    let pixel_size = 1.0 / vec2<f32>(textureDimensions(blur_tx));
    let uv = frag_co.xy * pixel_size;
    let coc = dof_decode_coc(textureSample(input_coc_tx, input_coc_tx_samp, uv).rg);
    // Only where the circle is bigger than 9: the filter is not weighted and can bleed a bit.
    let rad = clamp(coc - 9.0, 0.0, 1.0);
    for (var dX = -1; dX <= 1; dX++) {
        for (var dY = -1; dY <= 1; dY++) {
            let offset = vec2<f32>(f32(dX), f32(dY));
            v[(dX + 1) * 3 + (dY + 1)] = textureSampleLevel(blur_tx, blur_tx_samp, uv + offset * pixel_size * rad, 0.0);
        }
    }
    // Starting with six, removes the lowest and highest each time.
    s2(0, 3); s2(1, 4); s2(2, 5); mn3(0, 1, 2); mx3(3, 4, 5);
    s2(1, 2); s2(3, 4); mn3(1, 3, 6); mx3(2, 4, 6);
    s2(2, 3); s2(4, 7); s2(2, 4); s2(3, 7);
    mx3(3, 4, 8); s2(3, 4);
    return v[4];
}
#endif

#ifdef DOF_RESOLVE
// Step 4: over the picture, by how blurred each pixel is.
struct ResolveOut {
#ifdef DUAL_SOURCE
    @location(0) @blend_src(0) color_add: vec4<f32>,
    @location(0) @blend_src(1) color_mul: vec4<f32>,
#else
    // The factor in alpha: the same colours, but an alpha as if the blurred picture's was 1.
    @location(0) color_add: vec4<f32>,
#endif
};

@fragment
fn dof_resolve(@builtin(position) frag_co: vec4<f32>) -> ResolveOut {
    let pixel_size = 0.5 / vec2<f32>(textureDimensions(half_res_color_tx));
    let uv = frag_co.xy * pixel_size;
    let view = view_buf[0];
    let depth = textureLoad(scene_depth_tx, vec2<i32>(frag_co.xy), 0).r;
    let zdepth = view_depth_screen_to_view(view, depth);
    let coc = calculate_coc(zdepth);
    let blend = smoothstep(1.0, 3.0, abs(coc));
    let color = textureSample(half_res_color_tx, half_res_color_tx_samp, uv) * blend;
    var out: ResolveOut;
#ifdef DUAL_SOURCE
    out.color_add = color;
    out.color_mul = vec4<f32>(1.0 - blend);
#else
    out.color_add = vec4<f32>(color.rgb, blend);
#endif
    return out;
}
#endif
