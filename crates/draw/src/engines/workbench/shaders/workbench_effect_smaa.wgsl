// SPDX-FileCopyrightText: 2020-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/workbench/shaders/workbench_effect_smaa_vert.glsl and
// workbench_effect_smaa_frag.glsl (v5.3.1).
#include "gpu_shader_compat.wgsl"

const SMAA_LUMA_WEIGHT: vec4<f32> = vec4<f32>(1.0, 1.0, 1.0, 1.0);

fn SMAA_RT_METRICS() -> vec4<f32> {
    return push.viewport_metrics;
}
#include "gpu_shader_smaa_lib.wgsl"

struct SmaaVertOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uvs: vec2<f32>,
    @location(1) pixcoord: vec2<f32>,
    @location(2) offset0: vec4<f32>,
    @location(3) offset1: vec4<f32>,
    @location(4) offset2: vec4<f32>,
};

@vertex
fn smaa_vert(@builtin(vertex_index) vert_id: u32) -> SmaaVertOut {
    let v = i32(vert_id % 3u);
    let x = -1.0 + f32((v & 1) << 2u);
    let y = -1.0 + f32((v & 2) << 1u);
    var out: SmaaVertOut;
    out.position = clip_position(vec4<f32>(x, y, 1.0, 1.0));
    out.uvs = (vec2<f32>(x, y) + 1.0) * 0.5;
    var offset: SmaaOffsets;
#ifdef SMAA_STAGE_0
    offset = SMAAEdgeDetectionVS(out.uvs);
#endif
#ifdef SMAA_STAGE_1
    out.pixcoord = out.uvs * SMAA_RT_METRICS().zw;
    offset = SMAABlendingWeightCalculationVS(out.uvs);
#endif
#ifdef SMAA_STAGE_2
    offset.o0 = SMAANeighborhoodBlendingVS(out.uvs);
#endif
    out.offset0 = offset.o0;
    out.offset1 = offset.o1;
    out.offset2 = offset.o2;
    return out;
}

@fragment
fn smaa_frag(in: SmaaVertOut) -> @location(0) vec4<f32> {
    let offset = SmaaOffsets(in.offset0, in.offset1, in.offset2);
#ifdef SMAA_STAGE_0
    let edges = SMAALumaEdgeDetectionPS(in.uvs, offset);
    // The target was cleared to no edges.
    if (dot(edges, vec2<f32>(1.0)) == 0.0) {
        discard;
    }
    return vec4<f32>(edges, 0.0, 0.0);
#endif
#ifdef SMAA_STAGE_1
    return SMAABlendingWeightCalculationPS(in.uvs, in.pixcoord, offset, vec4<f32>(0.0));
#endif
#ifdef SMAA_STAGE_2
    var color = vec4<f32>(0.0);
    if (push.mix_factor > 0.0) {
        color += SMAANeighborhoodBlendingPS(in.uvs, offset.o0) * push.mix_factor;
    }
    if (push.mix_factor < 1.0) {
        color += textureSampleLevel(color_tx, color_tx_samp, in.uvs, 0.0) * (1.0 - push.mix_factor);
    }
    color /= push.taa_accumulated_weight;
    // Out of the log2 space used for anti-aliasing.
    color = vec4<f32>(exp2(color.rgb) - 1.0, color.a);
    // Avoids a float precision issue.
    if (color.a > 0.999) {
        color.a = 1.0;
    }
    return color;
#endif
}
