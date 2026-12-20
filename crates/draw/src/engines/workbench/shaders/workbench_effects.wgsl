// SPDX-FileCopyrightText: 2020-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/workbench/shaders/workbench_transparent_resolve.bsl.hh,
// workbench_depth.bsl.hh, workbench_fx_outline.bsl.hh and workbench_fx_taa.bsl.hh (v5.3.1): the
// small full-screen passes. Each shader is made of this file with the pass it is for defined.
#include "gpu_shader_fullscreen.wgsl"
#include "workbench_common.wgsl"

#ifdef TRANSPARENT_RESOLVE
// Based on McGuire and Bavoil, Weighted Blended Order-Independent Transparency, listing 4. The
// revealage is in the alpha of the accumulated colour.
@fragment
fn transparent_resolve(@builtin(position) frag_co: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = frag_co.xy / vec2<f32>(textureDimensions(transparent_accum));
    let trans_accum = textureSampleLevel(transparent_accum, transparent_accum_samp, uv, 0.0);
    let trans_weight = textureSampleLevel(transparent_revealage, transparent_revealage_samp, uv, 0.0).r;
    return vec4<f32>(trans_accum.rgb / clamp(trans_weight, 1e-4, 5e4), 1.0 - trans_accum.a);
}
#endif

#ifdef MERGE_DEPTH
// Puts a depth texture into the current frame buffer.
@fragment
fn merge_depth(@builtin(position) frag_co: vec4<f32>) -> @builtin(frag_depth) f32 {
    let uv = frag_co.xy / vec2<f32>(textureDimensions(depth_tx));
    return textureSampleLevel(depth_tx, depth_tx_samp, uv, 0.0).r;
}
#endif

#ifdef OVERLAY_DEPTH
// Depth 0 where an "in front" object was drawn, so that overlays do not draw on top of it.
@fragment
fn overlay_depth() -> @builtin(frag_depth) f32 {
    return 0.0;
}
#endif

#ifdef OUTLINE
fn id_at(uv: vec2<f32>) -> u32 {
    return textureLoad(object_id_buffer, texel_of(uv, textureDimensions(object_id_buffer)), 0).r;
}

@fragment
fn outline(@builtin(position) frag_co: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = frag_co.xy / vec2<f32>(textureDimensions(object_id_buffer));
    let offset = vec3<f32>(world_data.viewport_size_inv, 0.0) * world_data.ui_scale;
    let center_id = id_at(uv);
    let adjacent_ids = vec4<u32>(
        id_at(uv + offset.zy), id_at(uv - offset.zy), id_at(uv + offset.xz), id_at(uv - offset.xz));
    let same = select(vec4<f32>(0.0), vec4<f32>(1.0), vec4<u32>(center_id) == adjacent_ids);
    let outline_opacity = 1.0 - dot(same, vec4<f32>(0.25));
    return world_data.object_outline_color * outline_opacity;
}
#endif

#ifdef TAA
@fragment
fn taa(@builtin(position) frag_co: vec4<f32>) -> @location(0) vec4<f32> {
    let texel_size = 1.0 / vec2<f32>(textureDimensions(color_buffer));
    let uv = frag_co.xy * texel_size;
    var sum = vec4<f32>(0.0);
    var i = 0;
    for (var x = -1; x <= 1; x++) {
        for (var y = -1; y <= 1; y++) {
            let at = uv + vec2<f32>(f32(x), f32(y)) * texel_size;
            var color = textureSampleLevel(color_buffer, color_buffer_samp, at, 0.0);
            // Infinite inputs.
            color = clamp(color, vec4<f32>(0.0), vec4<f32>(1e10));
            // In log2 space highlights do not alias as much.
            color = vec4<f32>(log2(color.rgb + 1.0), color.a);
            sum += color * push.samples_weights[i / 4][i % 4];
            i++;
        }
    }
    return sum;
}
#endif
