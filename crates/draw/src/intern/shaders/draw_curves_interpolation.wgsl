// SPDX-FileCopyrightText: 2025 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/shaders/draw_curves_interpolation.bsl.hh and
// draw_curves_topology.bsl.hh (v5.3.1): evaluates curves from their control points, one curve per
// invocation, and tells each point of the strip they are drawn as which curve it is on.

struct CurveInfo {
    points_start: i32,
    points_len: i32,
    evaluated_start: i32,
    evaluated_len: i32,
    kind: u32,
    resolution: u32,
    cyclic: u32,
    aux_start: i32,
}

#ifdef INTERPOLATE
fn output_write(i: i32, data: vec4<f32>) {
    evaluated_buf[i] = vec4<f32>(data.xyz, max(0.0, data.w));
}

// A control point by its number in the curve, which wraps around in a closed one.
fn curve_point(curve: CurveInfo, i: i32) -> i32 {
    let n = curve.points_len;
    return curve.points_start + select(clamp(i, 0, n - 1), (i + n) % n, curve.cyclic != 0u);
}

fn catmull_rom_basis(t: f32) -> vec4<f32> {
    let s = 1.0 - t;
    return 0.5 * vec4<f32>(
        -t * s * s,
        2.0 + t * t * (3.0 * t - 5.0),
        2.0 + s * s * (3.0 * s - 5.0),
        -s * t * t);
}

fn catmull_rom_evaluate(curve: CurveInfo) {
    let resolution = i32(curve.resolution);
    for (var i = 0; i < curve.evaluated_len; i++) {
        let p = i / resolution;
        let w = catmull_rom_basis(f32(i % resolution) / f32(resolution));
        output_write(
            curve.evaluated_start + i,
            points_buf[curve_point(curve, p - 1)] * w.x + points_buf[curve_point(curve, p)] * w.y +
                points_buf[curve_point(curve, p + 1)] * w.z + points_buf[curve_point(curve, p + 2)] * w.w);
    }
}

fn close_curve(curve: CurveInfo) {
    if (curve.cyclic != 0u) {
        evaluated_buf[curve.evaluated_start + curve.evaluated_len - 1] = evaluated_buf[curve.evaluated_start];
    }
}

// A segment by forward differences.
fn bezier_evaluate_segment(i0: i32, i1: i32, start: i32, len: i32) {
    let p0 = points_buf[i0];
    let p1 = points_buf[i1];
    let h0 = extra_buf[i0 * 2 + 1].xyz;
    let h1 = extra_buf[i1 * 2].xyz;
    let inv_len = 1.0 / f32(len);
    let inv_len_squared = inv_len * inv_len;
    let inv_len_cubed = inv_len_squared * inv_len;
    let rt1 = 3.0 * (h0 - p0.xyz) * inv_len;
    let rt2 = 3.0 * (p0.xyz - 2.0 * h0 + h1) * inv_len_squared;
    let rt3 = (p1.xyz - p0.xyz + 3.0 * (h0 - h1)) * inv_len_cubed;
    var q0 = p0.xyz;
    var q1 = rt1 + rt2 + rt3;
    var q2 = 2.0 * rt2 + 6.0 * rt3;
    let q3 = 6.0 * rt3;
    for (var i = 0; i < len; i++) {
        output_write(start + i, vec4<f32>(q0, mix(p0.w, p1.w, f32(i) * inv_len)));
        q0 += q1;
        q1 += q2;
        q2 += q3;
    }
}

fn bezier_evaluate(curve: CurveInfo) {
    for (var i = 0; i < curve.points_len; i++) {
        let start = aux_buf[curve.aux_start + i];
        let end = aux_buf[curve.aux_start + i + 1];
        bezier_evaluate_segment(
            curve_point(curve, i), curve_point(curve, i + 1), curve.evaluated_start + start, end - start);
    }
    close_curve(curve);
}

fn copy_curve_data(curve: CurveInfo) {
    for (var i = 0; i < curve.points_len; i++) {
        output_write(curve.evaluated_start + i, points_buf[curve.points_start + i]);
    }
    close_curve(curve);
}

fn nurbs_evaluate(curve: CurveInfo) {
    if (curve.aux_start < 0) {
        copy_curve_data(curve);
        return;
    }
    let order = i32(curve.resolution);
    let len = curve.evaluated_len - push.use_cyclic;
    let weights_start = curve.aux_start + len;
    // The buffer has one unused value when there are no weights.
    let has_weights = arrayLength(&extra_buf) > 1u;
    for (var i = 0; i < len; i++) {
        var sum = vec4<f32>(0.0);
        var total_weight = 0.0;
        let start_index = aux_buf[curve.aux_start + i];
        for (var j = 0; j < order; j++) {
            let point = curve.points_start + (start_index + j) % curve.points_len;
            var weight = bitcast<f32>(aux_buf[weights_start + i * order + j]);
            if (has_weights) {
                weight *= extra_buf[point * 2].w;
            }
            sum += points_buf[point] * weight;
            total_weight += weight;
        }
        let scale = select(0.0, 1.0 / total_weight, total_weight != 0.0);
        output_write(curve.evaluated_start + i, sum * scale);
    }
    close_curve(curve);
}

@compute @workgroup_size(64)
fn evaluate_curve(@builtin(global_invocation_id) global_id: vec3<u32>) {
    if (global_id.x >= u32(push.curves_count)) {
        return;
    }
    let curve = curves_buf[i32(global_id.x) + push.curves_start];
    switch (curve.kind) {
        case 0u: { catmull_rom_evaluate(curve); }
        case 2u: { bezier_evaluate(curve); }
        case 3u: { nurbs_evaluate(curve); }
        default: { copy_curve_data(curve); }
    }
}
#else
#include "draw_curves_lib.wgsl"

// The first point of a curve in the strip holds the curve's number, the others how far they are
// from it, negative.
@compute @workgroup_size(64)
fn eval_topology(@builtin(global_invocation_id) global_id: vec3<u32>) {
    if (global_id.x >= u32(push.curves_count)) {
        return;
    }
    let curve_id = i32(global_id.x) + push.curves_start;
    let curve = curves_buf[curve_id];
    let is_ribbon = push.is_ribbon_topology != 0;
    let len = curve.evaluated_len + select(-1, 1, is_ribbon);
    let start = curve.evaluated_start + select(-curve_id, curve_id, is_ribbon);
    for (var i = 0; i < len; i++) {
        var value = select(-i, curve_id, i == 0);
        var is_restart = is_ribbon && i == len - 1;
        if (push.use_cyclic != 0) {
            let last_segment = len - select(1, 2, is_ribbon);
            if (i == last_segment) {
                value -= CYCLIC_ENDPOINT_PIVOT;
            }
            if (curve.cyclic == 0u) {
                is_restart = i >= last_segment;
            }
        }
        indirection_buf[start + i] = select(value, END_OF_CURVE, is_restart);
    }
}
#endif
