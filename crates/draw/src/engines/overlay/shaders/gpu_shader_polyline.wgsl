// SPDX-FileCopyrightText: 2020-2022 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shaders/gpu_shader_polyline.bsl.hh (v5.3.1): wide, smooth lines,
// each a quad. With a colour for each line, that of its second end.
#include "gpu_shader_compat.wgsl"

const SMOOTH_WIDTH = 1.0;

struct VertexWithColor {
    pos: vec4<f32>,
    color: vec4<f32>,
}

struct VertOut {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat, either) final_color: vec4<f32>,
    @location(1) @interpolate(linear) smoothline: f32,
}

// Cuts a line at the near plane before the division by w.
fn clip_line_point(p: vec4<f32>, q: vec4<f32>) -> vec4<f32> {
    if (p.z < -p.w) {
        let denom = q.z - p.z + q.w - p.w;
        if (denom == 0.0) {
            return p;
        }
        return p + (q - p) * ((-p.z - p.w) / denom);
    }
    return p;
}

@vertex
fn vert_main(@builtin(vertex_index) vert_id: u32) -> VertOut {
    let line = vert_id / 6u;
    let a = shape_verts[line * 2u];
    let b = shape_verts[line * 2u + 1u];
    let ga = push.ModelViewProjectionMatrix * vec4<f32>(a.pos.xyz, 1.0);
    let gb = push.ModelViewProjectionMatrix * vec4<f32>(b.pos.xyz, 1.0);
    let p0 = clip_line_point(ga, gb);
    let p1 = clip_line_point(gb, ga);
    let e = normalize((p1.xy / p1.w - p0.xy / p0.w) * push.viewportSize);
    let width = push.lineWidth + SMOOTH_WIDTH;
    let ofs = vec2<f32>(-e.y, e.x) / push.viewportSize * width;

    // The strip's corner: which end, and which side of it.
    let triangle = (vert_id / 3u) % 2u;
    let corner = vert_id % 3u;
    let strip = select(corner, 2u - corner, triangle == 1u) + triangle;
    var p = select(p0, p1, strip >= 2u);
    let side = select(-1.0, 1.0, (strip & 1u) == 0u);
    p = vec4<f32>(p.xy + ofs * p.w * side, p.zw);
    var v_out: VertOut;
    v_out.position = clip_position(p);
    v_out.final_color = b.color;
    v_out.smoothline = width * 0.5 * side;
    return v_out;
}

@fragment
fn frag_main(v_in: VertOut) -> @location(0) vec4<f32> {
    var color = v_in.final_color;
    color.a *= clamp((push.lineWidth + SMOOTH_WIDTH) * 0.5 - abs(v_in.smoothline), 0.0, 1.0);
    // Colours are display values; the target makes them so again.
    let c = max(color.rgb, vec3<f32>(0.0));
    let linear = select(pow((c + 0.055) / 1.055, vec3<f32>(2.4)), c / 12.92, c < vec3<f32>(0.04045));
    return vec4<f32>(linear, color.a);
}
