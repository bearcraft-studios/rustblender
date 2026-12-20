// SPDX-FileCopyrightText: 2016-2025 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from overlay_paint_weight_vert.glsl and overlay_paint_weight_frag.glsl (v5.3.1): a surface
// in the colours of its vertices' weights.
#include "overlay_common.wgsl"

struct VertOut {
    // The same depth as the engine's, to be equal to it.
    @invariant @builtin(position) position: vec4<f32>,
    // The weight, and how much there is to warn of.
    @location(0) weight_interp: vec2<f32>,
    @location(1) color_fac: f32,
}

struct FragOut {
    @location(0) color: vec4<f32>,
    @location(1) line_output: vec4<f32>,
}

@vertex
fn vert_weight(v_in: VertexIn, @builtin(instance_index) inst_id: u32) -> VertOut {
    var v_out: VertOut;
    let view = view_buf[0];
    let obj = matrix_buf[resource_id_buf[inst_id]];
    let world_pos = model_point_object_to_world(obj, v_in.pos);
    v_out.position = clip_position(view_point_world_to_homogenous(view, world_pos));
    v_out.weight_interp = max(vec2<f32>(v_in.weight, -v_in.weight), vec2<f32>(0.0));
    // A little darker where the surface turns away, to show its shape.
    v_out.color_fac = 1.0;
    if (push.fake_shading != 0) {
        let view_normal = normalize(model_normal_object_to_view(obj, view, normal_unpack_i10(v_in.nor)));
        v_out.color_fac = abs(dot(view_normal, push.light_dir.xyz)) * 0.9 + 0.1;
    }
    return v_out;
}

fn contours(value: f32, steps: f32, width_px: f32, max_rel_width: f32, gradient: f32) -> f32 {
    // Lines narrower than the first are not seen, from the second on they are whole.
    let min_width_px = 1.3;
    let fade_width_px = 2.3;
    // Thinner towards higher weights.
    let hi_bias = 2.0;
    let rel_value = value * steps;
    if (rel_value < 0.5 || rel_value > steps - 0.5) {
        return 0.0;
    }
    let rel_gradient = gradient * steps;
    let rel_min_width = min_width_px * rel_gradient;
    if (max_rel_width <= rel_min_width) {
        return 0.0;
    }
    let rel_width = width_px * rel_gradient;
    let offset = fract(rel_value + 0.5) - 0.5;
    let base_alpha = 1.0 - max(offset * hi_bias, -offset) / min(max_rel_width, rel_width);
    let rel_fade_width = fade_width_px * rel_gradient;
    let fade_alpha = (max_rel_width - rel_min_width) / (rel_fade_width - rel_min_width);
    return clamp(base_alpha, 0.0, 1.0) * clamp(fade_alpha, 0.0, 1.0);
}

fn contour_grid(weight: f32, weight_gradient: f32) -> vec4<f32> {
    let flt_eps = max(1e-8, 1e-6 * weight);
    if (weight_gradient <= flt_eps) {
        return vec4<f32>(0.0);
    }
    let grid10 = contours(weight, 10.0, 5.0, 0.3, weight_gradient);
    let grid100 = contours(weight, 100.0, 3.5, 0.35, weight_gradient) * 0.6;
    let grid1000 = contours(weight, 1000.0, 2.5, 0.4, weight_gradient) * 0.25;
    // White for tenths and hundredths, black for thousandths.
    var grid = vec4<f32>(max(grid10, grid100));
    grid.a = max(grid.a, grid1000);
    return grid * clamp((weight_gradient - flt_eps) / flt_eps, 0.0, 1.0);
}

fn apply_color_fac(color: vec4<f32>, color_fac: f32) -> vec4<f32> {
    return vec4<f32>(max(vec3<f32>(0.005), color.rgb) * color_fac, color.a);
}

@fragment
fn frag_weight(v_in: VertOut) -> FragOut {
    let weight = v_in.weight_interp.x;
    let alert = v_in.weight_interp.y;
    // Outside of any branch, as derivatives have to be.
    let weight_gradient = length(vec2<f32>(dpdx(weight), dpdy(weight)));
    let colors = uniform_buf.colors;
    if (alert > 1.1) {
        // No group at all.
        return FragOut(
            vec4<f32>(apply_color_fac(colors.vert_missing_data, v_in.color_fac).rgb, push.opacity), vec4<f32>(0.0));
    }
    let ramp = textureSampleLevel(weight_tx, weight_tx_samp, vec2<f32>(weight, 0.5), 0.0);
    var weight_color = apply_color_fac(ramp, v_in.color_fac);
    if (push.draw_contours != 0) {
        let grid = contour_grid(weight, weight_gradient);
        weight_color = grid + weight_color * (1.0 - grid.a);
    }
    let unreferenced = apply_color_fac(colors.vert_unreferenced, v_in.color_fac);
    let color = mix(weight_color, unreferenced, alert * alert);
    return FragOut(vec4<f32>(color.rgb, push.opacity), vec4<f32>(0.0));
}
