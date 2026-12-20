// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/math_geom.cc, math_geom_inline.cc and math_vector.cc
// (v5.3.1).

//! Small math the mesh tools need that the base library doesn't have yet. To move to `blenlib`.

use blenlib::math_geom::{cross_tri_v3, plane_point_side_v3};
use blenlib::math_matrix::Float3x3;
use blenlib::math_vector::{
    add_v3, angle_signed_on_axis_v3v3_v3, cross_v3, dot_v3, len_squared_v3, line_point_side_v2, mul_v3_fl, negate_v3,
    normalize_v3, sub_v3,
};

pub type Float2 = [f32; 2];
pub type Float3 = [f32; 3];

const SMALL_NUMBER: f32 = 1e-8;

/// `shell_angle_to_dist`.
#[must_use]
pub fn shell_angle_to_dist(angle: f32) -> f32 {
    if angle < SMALL_NUMBER { 1.0 } else { (1.0 / angle.cos()).abs() }
}

/// `shell_v3v3_normalized_to_dist`: how far to move along one unit vector to get one unit along the
/// other.
#[must_use]
pub fn shell_v3v3_normalized_to_dist(a: Float3, b: Float3) -> f32 {
    let angle_cos = dot_v3(a, b).abs();
    if angle_cos < SMALL_NUMBER { 1.0 } else { 1.0 / angle_cos }
}

/// `shell_v3v3_mid_normalized_to_dist`.
#[must_use]
pub fn shell_v3v3_mid_normalized_to_dist(a: Float3, b: Float3) -> f32 {
    let (ab, len) = normalize_v3(add_v3(a, b));
    let angle_cos = if len == 0.0 { 0.0 } else { dot_v3(a, ab).abs() };
    if angle_cos < SMALL_NUMBER { 1.0 } else { 1.0 / angle_cos }
}

/// `dist_signed_squared_to_plane_v3`.
#[must_use]
pub fn dist_signed_squared_to_plane_v3(p: Float3, plane: [f32; 4]) -> f32 {
    let len_sq = len_squared_v3([plane[0], plane[1], plane[2]]);
    let side = plane_point_side_v3(plane, p);
    let fac = side / len_sq;
    (len_sq * (fac * fac)).copysign(side)
}

fn dist_signed_squared_to_plane3_v3(p: Float3, plane: Float3) -> f32 {
    let len_sq = len_squared_v3(plane);
    let side = dot_v3(plane, p);
    let fac = side / len_sq;
    (len_sq * (fac * fac)).copysign(side)
}

/// `dist_signed_squared_to_corner_v3v3v3`: negative inside the corner `v1`, `v2`, `v3`.
#[must_use]
pub fn dist_signed_squared_to_corner_v3v3v3(p: Float3, v1: Float3, v2: Float3, v3: Float3, axis_ref: Float3) -> f32 {
    let (dir_a, dir_b) = (sub_v3(v1, v2), sub_v3(v3, v2));
    let mut axis = cross_v3(dir_a, dir_b);
    let mut flip = false;
    if len_squared_v3(axis) < f32::EPSILON {
        axis = axis_ref;
    } else if dot_v3(axis, axis_ref) < 0.0 {
        flip = true;
        axis = negate_v3(axis);
    }
    let s_p_v2 = sub_v3(p, v2);
    let dist_a = dist_signed_squared_to_plane3_v3(s_p_v2, cross_v3(dir_a, axis));
    let dist_b = dist_signed_squared_to_plane3_v3(s_p_v2, cross_v3(axis, dir_b));
    if flip {
        if dist_a < dist_b { dist_a } else { dist_b }
    } else if dist_a > dist_b {
        dist_a
    } else {
        dist_b
    }
}

/// `area_squared_tri_v3`.
#[must_use]
pub fn area_squared_tri_v3(v1: Float3, v2: Float3, v3: Float3) -> f32 {
    len_squared_v3(mul_v3_fl(cross_tri_v3(v1, v2, v3), 0.5))
}

/// `angle_signed_on_axis_v3v3v3_v3`.
#[must_use]
pub fn angle_signed_on_axis_v3v3v3_v3(v1: Float3, v2: Float3, v3: Float3, axis: Float3) -> f32 {
    angle_signed_on_axis_v3v3_v3(sub_v3(v1, v2), sub_v3(v3, v2), axis)
}

/// `mul_v2_m3v3`: the first two parts of a transformed vector.
#[inline]
#[must_use]
pub fn mul_v2_m3v3(m: &Float3x3, v: Float3) -> Float2 {
    let r = m.mul_v3(v);
    [r[0], r[1]]
}

/// `isect_point_tri_v2_cw`: the point is in a triangle that goes round clockwise, or on its border.
#[must_use]
pub fn isect_point_tri_v2_cw(pt: Float2, v1: Float2, v2: Float2, v3: Float2) -> bool {
    line_point_side_v2(v1, v2, pt) >= 0.0
        && line_point_side_v2(v2, v3, pt) >= 0.0
        && line_point_side_v2(v3, v1, pt) >= 0.0
}

/// `add_newell_cross_v3_v3v3`: adds the part of one edge to a polygon's normal.
#[must_use]
pub fn add_newell_cross_v3(n: Float3, v_prev: Float3, v_curr: Float3) -> Float3 {
    [
        n[0] + (v_prev[1] - v_curr[1]) * (v_prev[2] + v_curr[2]),
        n[1] + (v_prev[2] - v_curr[2]) * (v_prev[0] + v_curr[0]),
        n[2] + (v_prev[0] - v_curr[0]) * (v_prev[1] + v_curr[1]),
    ]
}

/// `interp_bilinear_quad_v3`: between four places, `u` along the first edge and `v` along the last.
#[must_use]
pub fn interp_bilinear_quad_v3(data: [Float3; 4], u: f32, v: f32) -> Float3 {
    let w = [(1.0 - u) * (1.0 - v), u * (1.0 - v), u * v, (1.0 - u) * v];
    let [a, b, c, d] = data;
    let sum = add_v3(mul_v3_fl(a, w[0]), mul_v3_fl(b, w[1]));
    add_v3(add_v3(sum, mul_v3_fl(c, w[2])), mul_v3_fl(d, w[3]))
}
