// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later
//
// Lines a pixel wide and points as quads. The original draws them as the GPU's own, with
// Bresenham's rule for which pixels a line covers and a size for points. WebGPU has neither, and
// which pixels its lines cover differs from driver to driver, so here a line is a pixel wide quad
// cut off where the rule has it end, and a point a square. Vertex shaders read their data from
// buffers for that, both ends of a line at once.

// Where a point is in the window, in pixels.
fn line_screen_position(p: vec4<f32>, size_viewport: vec2<f32>) -> vec2<f32> {
    return ((p.xy / p.w) * 0.5 + 0.5) * size_viewport;
}

// One corner of the quad a line is drawn as.
struct LineCorner {
    // In clip space as OpenGL has it, for `clip_position`.
    position: vec4<f32>,
    // How far along the line it is on the screen, for values that ignore perspective.
    t: f32,
    // The same for values that follow it.
    t_smooth: f32,
}

// Whether a point is in the diamond of its pixel: a line that starts there draws the pixel, one
// that ends there leaves it to the next line.
fn line_in_diamond(p: vec2<f32>) -> bool {
    let d = abs(fract(p) - 0.5);
    return d.x + d.y < 0.5;
}

// `pa` and `pb` are the ends of the line, `corner` is 0 to 5 for its two triangles. They face the
// view, or away from it with `is_flipped`, which mirrored objects need to be drawn at all.
fn line_quad_corner(
    pa_in: vec4<f32>, pb_in: vec4<f32>, corner: u32, size_viewport: vec2<f32>, is_flipped: bool
) -> LineCorner {
    var out: LineCorner;
    out.position = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    // Cut at the near plane.
    let da = pa_in.z + pa_in.w;
    let db = pb_in.z + pb_in.w;
    if (da <= 0.0 && db <= 0.0) {
        return out;
    }
    var ta = 0.0;
    var tb = 1.0;
    if (da < 0.0) {
        ta = da / (da - db);
    } else if (db < 0.0) {
        tb = da / (da - db);
    }
    let pa = mix(pa_in, pb_in, ta);
    let pb = mix(pa_in, pb_in, tb);
    if (pa.w <= 0.0 || pb.w <= 0.0) {
        return out;
    }
    let sa = line_screen_position(pa, size_viewport);
    let sb = line_screen_position(pb, size_viewport);
    let d = sb - sa;
    let len2 = dot(d, d);
    if (!(len2 > 0.0)) {
        return out;
    }
    // Work along the axis the line is longer on; it covers one pixel for each step on it.
    let is_steep = abs(d.y) > abs(d.x);
    let major = select(vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0), is_steep);
    let minor = major.yx;
    let d_major = dot(d, major);
    let toward = sign(d_major);
    // The pixel's edge the line comes in by.
    let edge_a = floor(dot(sa, major)) + 0.5 - 0.5 * toward;
    let edge_b = floor(dot(sb, major)) + 0.5 - 0.5 * toward;
    let at_end = corner == 1u || corner == 2u || corner == 4u;
    var along = select(dot(sa, major), dot(sb, major), at_end);
    if (!at_end && line_in_diamond(sa)) {
        along = edge_a;
    }
    if (at_end && line_in_diamond(sb)) {
        along = edge_b;
    }
    let t_major = (along - dot(sa, major)) / d_major;
    let is_turned = (toward > 0.0) == (is_steep != is_flipped);
    let side = select(-0.5, 0.5, (corner == 2u || corner == 4u || corner == 5u) != is_turned);
    let p = sa + d * t_major + minor * side;

    // Values change along the line only, not across it.
    let t = dot(p - sa, d) / len2;
    let ndc = p / size_viewport * 2.0 - 1.0;
    let w = 1.0 / mix(1.0 / pa.w, 1.0 / pb.w, t);
    out.position = vec4<f32>(ndc * w, mix(pa.z / pa.w, pb.z / pb.w, t) * w, w);
    // Back from the cut line to the whole one.
    out.t_smooth = mix(ta, tb, w * t / pb.w);
    let sa_whole = line_screen_position(pa_in, size_viewport);
    let sb_whole = line_screen_position(pb_in, size_viewport);
    let whole = sb_whole - sa_whole;
    out.t = select(t, dot(p - sa_whole, whole) / dot(whole, whole), pa_in.w > 0.0 && pb_in.w > 0.0);
    return out;
}

// One corner of the square a point is drawn as: its clip space position and, in `zw`, where in the
// square it is (0 to 1).
fn point_quad_corner(
    center: vec4<f32>, size: f32, corner: u32, size_viewport: vec2<f32>, coord: ptr<function, vec2<f32>>
) -> vec4<f32> {
    let c = vec2<f32>(
        f32(corner == 1u || corner == 2u || corner == 4u),
        f32(corner == 2u || corner == 4u || corner == 5u));
    *coord = c;
    let offset = (c - 0.5) * size / size_viewport * 2.0;
    return center + vec4<f32>(offset * center.w, 0.0, 0.0);
}
