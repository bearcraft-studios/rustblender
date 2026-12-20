// SPDX-FileCopyrightText: 2020-2026 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/shaders/overlay_common.bsl.hh,
// overlay_common_lib.glsl and overlay_line_packing.bsl.hh (v5.3.1).
#include "gpu_shader_compat.wgsl"
#include "draw_shader_shared.wgsl"
#include "draw_line_lib.wgsl"
#include "overlay_shader_shared.wgsl"

const FLT_MAX = 3.402823466e38;

// The line a pixel belongs to, for smoothing it afterwards: its direction and how far it is from
// the pixel's centre.
fn pack_line_data(frag_co: vec2<f32>, edge_start: vec2<f32>, edge_pos: vec2<f32>) -> vec4<f32> {
    var edge = edge_start - edge_pos;
    let len = length(edge);
    if (len > 0.0) {
        edge /= len;
        var perp = vec2<f32>(-edge.y, edge.x);
        // The direction is stored as a sine, so it has to point up.
        if (perp.y < 0.0) {
            perp = -perp;
        }
        let dist = dot(perp, frag_co - edge_start);
        return vec4<f32>(perp.x * 0.5 + 0.5, dist * 0.4 + 0.5, 0.0, 1.0);
    }
    // A vertical line through the centre.
    return vec4<f32>(0.0, 0.5, 0.0, 1.0);
}

// For pixels that are not to be smoothed.
fn pack_line_data_no_aa() -> vec4<f32> {
    return vec4<f32>(0.0, 1.0, 0.0, 1.0);
}

// Moves a surface towards the viewer by `vs_offset` in view space.
fn get_homogenous_z_offset(winmat: mat4x4<f32>, vs_z: f32, hs_w: f32, vs_offset_in: f32) -> f32 {
    if (vs_offset_in == 0.0) {
        return 0.0;
    }
    if (winmat[3][3] == 0.0) {
        // Not past the near plane.
        let vs_offset = min(vs_offset_in, vs_z * -0.5);
        return winmat[3][2] * (vs_offset / (vs_z * (vs_z + vs_offset))) * hs_w;
    }
    return winmat[2][2] * vs_offset_in * hs_w;
}

#ifdef USE_GLOBALS
// Where a point is in the window, in pixels.
fn screen_position(p: vec4<f32>) -> vec2<f32> {
    return ((p.xy / p.w) * 0.5 + 0.5) * uniform_buf.size_viewport;
}

// The size of a pixel at `co`, in world space.
fn mul_project_m4_v3_zfac(view: ViewMatrices, pixel_fac: f32, co: vec3<f32>) -> f32 {
    let vP = (view.viewmat * vec4<f32>(co, 1.0)).xyz;
    let m = view.winmat;
    return pixel_fac * (m[0][3] * vP.x + m[1][3] * vP.y + m[2][3] * vP.z + m[3][3]);
}

// As in draw_line_lib.wgsl, in this view.
fn line_corner_get(pa: vec4<f32>, pb: vec4<f32>, corner: u32) -> LineCorner {
    return line_quad_corner(pa, pb, corner, uniform_buf.size_viewport, false);
}

fn point_corner(center: vec4<f32>, size: f32, corner: u32, coord: ptr<function, vec2<f32>>) -> vec4<f32> {
    return point_quad_corner(center, size, corner, uniform_buf.size_viewport, coord);
}
#endif
