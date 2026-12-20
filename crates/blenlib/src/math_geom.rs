// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/math_geom.cc, math_geom_inline.cc and
// BLI_math_base.hh (v5.3.1): face normals, areas, planes, closest points, intersections,
// barycentric weights and projection matrices. Not ported yet: the ray-to-box distances of
// selection (`dist_squared_to_projected_aabb`), sweeping spheres, `isect_planes_v3_fn`,
// `interp_sparse_array`, `resolve_quad_uv_v2`, the clipping of boxes, `map_to_tube` and
// `map_to_sphere`, and `vcloud_estimate_transform_v3`.

//! Geometry. Functions that can fail return an `Option` instead of writing through pointers.

use crate::math_base::{clamp_f, max_ff, min_ff, std_max, std_min};
use crate::math_matrix::determinant_m3;
use crate::math_vector::{
    add_v3, cross_v2, cross_v3, dot_v2, dot_v3, interp_v3, interp3, is_finite, len_squared_v2v2, len_squared_v3,
    len_squared_v3v3, len_v2, len_v3, len_v3v3, line_point_side_v2, madd_v2_fl, madd_v3_fl, mul_v3_fl, normalize_v3,
    ortho_basis_v3, project_plane_v3, project_v3, sub_v2, sub_v3,
};
use crate::{Float3, Float3x3, Float4x4};

/// Two floats, as the original's `float2`.
type Float2 = [f32; 2];
/// A plane: its normal and the negated distance along it (`a*x + b*y + c*z + d = 0`).
pub type Plane = [f32; 4];

/// The normal of a plane.
#[inline(always)]
fn plane_no(plane: Plane) -> Float3 {
    [plane[0], plane[1], plane[2]]
}

// Normals and areas.

/// `cross_tri_v3`.
#[inline]
#[must_use]
pub fn cross_tri_v3(v1: Float3, v2: Float3, v3: Float3) -> Float3 {
    cross_v3(sub_v3(v1, v2), sub_v3(v2, v3))
}

/// `normal_tri_v3`.
#[inline]
#[must_use]
pub fn normal_tri_v3(v1: Float3, v2: Float3, v3: Float3) -> Float3 {
    normalize_v3(cross_tri_v3(v1, v2, v3)).0
}

/// `normal_quad_v3`: the cross product of the diagonals.
#[inline]
#[must_use]
pub fn normal_quad_v3(v1: Float3, v2: Float3, v3: Float3, v4: Float3) -> Float3 {
    normalize_v3(cross_v3(sub_v3(v1, v3), sub_v3(v2, v4))).0
}

/// `add_newell_cross_v3_v3v3`: one step of Newell's method.
#[inline]
pub fn add_newell_cross(n: &mut Float3, v_prev: Float3, v_curr: Float3) {
    n[0] += (v_prev[1] - v_curr[1]) * (v_prev[2] + v_curr[2]);
    n[1] += (v_prev[2] - v_curr[2]) * (v_prev[0] + v_curr[0]);
    n[2] += (v_prev[0] - v_curr[0]) * (v_prev[1] + v_curr[1]);
}

/// `cross_poly_v3`: Newell's method; its length is twice the polygon's area.
#[must_use]
pub fn cross_poly_v3(verts: &[Float3]) -> Float3 {
    let mut n = [0.0; 3];
    if let Some(&last) = verts.last() {
        let mut prev = last;
        for &curr in verts {
            add_newell_cross(&mut n, prev, curr);
            prev = curr;
        }
    }
    n
}

/// `normal_poly_v3` (zero for a degenerate polygon).
#[must_use]
pub fn normal_poly_v3(verts: &[Float3]) -> Float3 {
    normalize_v3(cross_poly_v3(verts)).0
}

/// The mesh code's `normal_calc_ngon`: Newell's method over a face's corners; a degenerate face
/// gets `+Z`.
#[inline]
#[must_use]
pub fn normal_poly_newell(mut corners: impl Iterator<Item = Float3>, last: Float3) -> Float3 {
    let mut n = [0.0f32; 3];
    let mut prev = last;
    for curr in corners.by_ref() {
        add_newell_cross(&mut n, prev, curr);
        prev = curr;
    }
    let (r, len) = normalize_v3(n);
    if len == 0.0 { [0.0, 0.0, 1.0] } else { r }
}

/// `area_tri_v3`.
#[must_use]
pub fn area_tri_v3(v1: Float3, v2: Float3, v3: Float3) -> f32 {
    len_v3(cross_tri_v3(v1, v2, v3)) * 0.5
}

/// `area_tri_signed_v3`: negative when the triangle faces away from `normal`.
#[must_use]
pub fn area_tri_signed_v3(v1: Float3, v2: Float3, v3: Float3, normal: Float3) -> f32 {
    let n = cross_tri_v3(v1, v2, v3);
    let area = len_v3(n) * 0.5;
    if dot_v3(n, normal) < 0.0 { -area } else { area }
}

/// `area_quad_v3`.
#[must_use]
pub fn area_quad_v3(v1: Float3, v2: Float3, v3: Float3, v4: Float3) -> f32 {
    area_poly_v3(&[v1, v2, v3, v4])
}

/// `area_poly_v3`.
#[must_use]
pub fn area_poly_v3(verts: &[Float3]) -> f32 {
    len_v3(cross_poly_v3(verts)) * 0.5
}

/// `cross_tri_v2`.
#[inline]
#[must_use]
pub fn cross_tri_v2(v1: Float2, v2: Float2, v3: Float2) -> f32 {
    (v1[0] - v2[0]) * (v2[1] - v3[1]) + (v1[1] - v2[1]) * (v3[0] - v2[0])
}

/// `area_tri_signed_v2`.
#[inline]
#[must_use]
pub fn area_tri_signed_v2(v1: Float2, v2: Float2, v3: Float2) -> f32 {
    0.5 * cross_tri_v2(v1, v2, v3)
}

/// `area_tri_v2`.
#[must_use]
pub fn area_tri_v2(v1: Float2, v2: Float2, v3: Float2) -> f32 {
    area_tri_signed_v2(v1, v2, v3).abs()
}

/// `area_poly_v2`.
#[must_use]
pub fn area_poly_v2(verts: &[Float2]) -> f32 {
    (0.5 * crate::polyfill::cross_poly_v2(verts)).abs()
}

/// `cotangent_tri_weight_v3`.
#[must_use]
pub fn cotangent_tri_weight_v3(v1: Float3, v2: Float3, v3: Float3) -> f32 {
    let (a, b) = (sub_v3(v2, v1), sub_v3(v3, v1));
    let c_len = len_v3(cross_v3(a, b));
    if c_len > f32::EPSILON { dot_v3(a, b) / c_len } else { 0.0 }
}

/// `volume_tetrahedron_signed_v3`.
#[must_use]
pub fn volume_tetrahedron_signed_v3(v1: Float3, v2: Float3, v3: Float3, v4: Float3) -> f32 {
    Float3x3([sub_v3(v1, v2), sub_v3(v2, v3), sub_v3(v3, v4)]).determinant() / 6.0
}

/// `volume_tetrahedron_v3`.
#[must_use]
pub fn volume_tetrahedron_v3(v1: Float3, v2: Float3, v3: Float3, v4: Float3) -> f32 {
    Float3x3([sub_v3(v1, v2), sub_v3(v2, v3), sub_v3(v3, v4)]).determinant().abs() / 6.0
}

/// `volume_tri_tetrahedron_signed_v3`: of a triangle and the origin.
#[must_use]
pub fn volume_tri_tetrahedron_signed_v3(v1: Float3, v2: Float3, v3: Float3) -> f32 {
    dot_v3(cross_v3(v1, v2), v3) / 6.0
}

// Planes.

/// `plane_from_point_normal_v3`.
#[must_use]
pub fn plane_from_point_normal_v3(co: Float3, no: Float3) -> Plane {
    [no[0], no[1], no[2], -dot_v3(no, co)]
}

/// `plane_to_point_vector_v3`: a point on the plane, and its normal as it is.
#[must_use]
pub fn plane_to_point_vector_v3(plane: Plane) -> (Float3, Float3) {
    let no = plane_no(plane);
    (mul_v3_fl(no, -plane[3] / len_squared_v3(no)), no)
}

/// `plane_point_side_v3`: positive on the side the normal points to.
#[inline]
#[must_use]
pub fn plane_point_side_v3(plane: Plane, co: Float3) -> f32 {
    dot_v3(co, plane_no(plane)) + plane[3]
}

/// `closest_to_plane_v3`.
#[must_use]
pub fn closest_to_plane_v3(plane: Plane, pt: Float3) -> Float3 {
    let no = plane_no(plane);
    madd_v3_fl(pt, no, -plane_point_side_v3(plane, pt) / len_squared_v3(no))
}

/// `closest_to_plane_normalized_v3`.
#[must_use]
pub fn closest_to_plane_normalized_v3(plane: Plane, pt: Float3) -> Float3 {
    madd_v3_fl(pt, plane_no(plane), -plane_point_side_v3(plane, pt))
}

/// `dist_squared_to_plane_v3`.
#[must_use]
pub fn dist_squared_to_plane_v3(p: Float3, plane: Plane) -> f32 {
    let len_sq = len_squared_v3(plane_no(plane));
    let fac = plane_point_side_v3(plane, p) / len_sq;
    len_sq * (fac * fac)
}

/// `dist_signed_to_plane_v3`.
#[must_use]
pub fn dist_signed_to_plane_v3(p: Float3, plane: Plane) -> f32 {
    let len_sq = len_squared_v3(plane_no(plane));
    len_sq.sqrt() * (plane_point_side_v3(plane, p) / len_sq)
}

/// `isect_point_planes_v3`: whether a point is on the inner side of every plane.
#[must_use]
pub fn isect_point_planes_v3(planes: &[Plane], p: Float3) -> bool {
    !planes.iter().any(|&plane| plane_point_side_v3(plane, p) > 0.0)
}

/// `isect_line_plane_v3`: `None` for a line along the plane.
#[must_use]
pub fn isect_line_plane_v3(l1: Float3, l2: Float3, plane_co: Float3, plane_no: Float3) -> Option<Float3> {
    let (u, h) = (sub_v3(l2, l1), sub_v3(l1, plane_co));
    let dot = dot_v3(plane_no, u);
    if dot.abs() > f32::EPSILON { Some(madd_v3_fl(l1, u, -dot_v3(plane_no, h) / dot)) } else { None }
}

/// `line_plane_factor_v3`: where the line meets the plane, 0 at `l1` and 1 at `l2`.
#[must_use]
pub fn line_plane_factor_v3(plane_co: Float3, plane_no: Float3, l1: Float3, l2: Float3) -> f32 {
    let (u, h) = (sub_v3(l2, l1), sub_v3(l1, plane_co));
    let dot = dot_v3(plane_no, u);
    if dot == 0.0 { 0.0 } else { -dot_v3(plane_no, h) / dot }
}

/// `isect_plane_plane_plane_v3`.
#[must_use]
pub fn isect_plane_plane_plane_v3(a: Plane, b: Plane, c: Plane) -> Option<Float3> {
    let det = determinant_m3(a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]);
    if det == 0.0 {
        return None;
    }
    let (na, nb, nc) = (plane_no(a), plane_no(b), plane_no(c));
    let co = mul_v3_fl(cross_v3(nc, nb), a[3]);
    let co = madd_v3_fl(co, cross_v3(na, nc), b[3]);
    let co = madd_v3_fl(co, cross_v3(nb, na), c[3]);
    Some(mul_v3_fl(co, 1.0 / det))
}

/// `isect_plane_plane_v3`: a point on the line two planes share, and its direction.
#[must_use]
pub fn isect_plane_plane_v3(a: Plane, b: Plane) -> Option<(Float3, Float3)> {
    let (na, nb) = (plane_no(a), plane_no(b));
    let dir = cross_v3(na, nb);
    let det = len_squared_v3(dir);
    if det == 0.0 {
        return None;
    }
    let co = mul_v3_fl(cross_v3(dir, nb), a[3]);
    let co = madd_v3_fl(co, cross_v3(na, dir), b[3]);
    Some((mul_v3_fl(co, 1.0 / det), dir))
}

/// `clip_segment_v3_plane`: the part of a segment on the positive side.
#[must_use]
pub fn clip_segment_v3_plane(p1: Float3, p2: Float3, plane: Plane) -> Option<(Float3, Float3)> {
    let dp = sub_v3(p2, p1);
    let div = dot_v3(dp, plane_no(plane));
    if div == 0.0 {
        return Some((p1, p2));
    }
    let t = -plane_point_side_v3(plane, p1);
    if div > 0.0 {
        if t >= div {
            return None;
        }
        if t > 0.0 {
            return Some((madd_v3_fl(p1, dp, t / div), p2));
        }
    } else {
        if t >= 0.0 {
            return None;
        }
        if t > div {
            return Some((p1, madd_v3_fl(p1, dp, t / div)));
        }
    }
    Some((p1, p2))
}

// Lines and segments.

/// `closest_to_ray_v3`: the closest point and its factor along the ray.
#[must_use]
pub fn closest_to_ray_v3(p: Float3, ray_orig: Float3, ray_dir: Float3) -> (Float3, f32) {
    if ray_dir == [0.0; 3] {
        return (ray_orig, 0.0);
    }
    let lambda = dot_v3(ray_dir, sub_v3(p, ray_orig)) / dot_v3(ray_dir, ray_dir);
    (madd_v3_fl(ray_orig, ray_dir, lambda), lambda)
}

/// `closest_to_line_v3`.
#[must_use]
pub fn closest_to_line_v3(p: Float3, l1: Float3, l2: Float3) -> (Float3, f32) {
    closest_to_ray_v3(p, l1, sub_v3(l2, l1))
}

/// `closest_to_line_v2`.
#[must_use]
pub fn closest_to_line_v2(p: Float2, l1: Float2, l2: Float2) -> (Float2, f32) {
    let (u, h) = (sub_v2(l2, l1), sub_v2(p, l1));
    let denom = dot_v2(u, u);
    if denom == 0.0 {
        return (l1, 0.0);
    }
    let lambda = dot_v2(u, h) / denom;
    (madd_v2_fl(l1, u, lambda), lambda)
}

/// `closest_to_line_segment_v3`.
#[must_use]
pub fn closest_to_line_segment_v3(p: Float3, l1: Float3, l2: Float3) -> (Float3, f32) {
    let (cp, lambda) = closest_to_line_v3(p, l1, l2);
    if lambda <= 0.0 {
        (l1, 0.0)
    } else if lambda >= 1.0 {
        (l2, 1.0)
    } else {
        (cp, lambda)
    }
}

/// `closest_to_line_segment_v2`.
#[must_use]
pub fn closest_to_line_segment_v2(p: Float2, l1: Float2, l2: Float2) -> (Float2, f32) {
    let (cp, lambda) = closest_to_line_v2(p, l1, l2);
    if lambda <= 0.0 {
        (l1, 0.0)
    } else if lambda >= 1.0 {
        (l2, 1.0)
    } else {
        (cp, lambda)
    }
}

/// `dist_squared_to_line_v2`.
#[must_use]
pub fn dist_squared_to_line_v2(p: Float2, l1: Float2, l2: Float2) -> f32 {
    len_squared_v2v2(closest_to_line_v2(p, l1, l2).0, p)
}

/// `dist_squared_to_line_v3`.
#[must_use]
pub fn dist_squared_to_line_v3(p: Float3, l1: Float3, l2: Float3) -> f32 {
    len_squared_v3v3(closest_to_line_v3(p, l1, l2).0, p)
}

/// `dist_squared_to_line_segment_v3`.
#[must_use]
pub fn dist_squared_to_line_segment_v3(p: Float3, l1: Float3, l2: Float3) -> f32 {
    len_squared_v3v3(closest_to_line_segment_v3(p, l1, l2).0, p)
}

/// `dist_squared_to_line_segment_v2`.
#[must_use]
pub fn dist_squared_to_line_segment_v2(p: Float2, l1: Float2, l2: Float2) -> f32 {
    len_squared_v2v2(closest_to_line_segment_v2(p, l1, l2).0, p)
}

/// `dist_to_line_segment_v2`.
#[must_use]
pub fn dist_to_line_segment_v2(p: Float2, l1: Float2, l2: Float2) -> f32 {
    dist_squared_to_line_segment_v2(p, l1, l2).sqrt()
}

/// `line_point_factor_v3`.
#[must_use]
pub fn line_point_factor_v3(p: Float3, l1: Float3, l2: Float3) -> f32 {
    let u = sub_v3(l2, l1);
    let dot = len_squared_v3(u);
    if dot > 0.0 { dot_v3(u, sub_v3(p, l1)) / dot } else { 0.0 }
}

/// `line_point_factor_v2`.
#[must_use]
pub fn line_point_factor_v2(p: Float2, l1: Float2, l2: Float2) -> f32 {
    let u = sub_v2(l2, l1);
    let dot = dot_v2(u, u);
    if dot > 0.0 { dot_v2(u, sub_v2(p, l1)) / dot } else { 0.0 }
}

/// How two lines or segments in the plane meet (`ISECT_LINE_LINE_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsectSeg {
    Colinear,
    None,
    /// At an end point.
    Exact,
    Cross,
}

/// `isect_line_line_v2_point`: where two lines cross; `None` for parallel ones.
#[must_use]
pub fn isect_line_line_v2_point(v0: Float2, v1: Float2, v2: Float2, v3: Float2) -> Option<Float2> {
    let (s10, s32) = (sub_v2(v1, v0), sub_v2(v3, v2));
    let div = cross_v2(s10, s32);
    if div == 0.0 {
        return None;
    }
    let (u, v) = (cross_v2(v1, v0), cross_v2(v3, v2));
    Some([((s32[0] * u) - (s10[0] * v)) / div, ((s32[1] * u) - (s10[1] * v)) / div])
}

/// `isect_seg_seg_v2`.
#[must_use]
pub fn isect_seg_seg_v2(v1: Float2, v2: Float2, v3: Float2, v4: Float2) -> IsectSeg {
    let div = (v2[0] - v1[0]) * (v4[1] - v3[1]) - (v2[1] - v1[1]) * (v4[0] - v3[0]);
    if div == 0.0 {
        return IsectSeg::Colinear;
    }
    let lambda = ((v1[1] - v3[1]) * (v4[0] - v3[0]) - (v1[0] - v3[0]) * (v4[1] - v3[1])) / div;
    let mu = ((v1[1] - v3[1]) * (v2[0] - v1[0]) - (v1[0] - v3[0]) * (v2[1] - v1[1])) / div;
    if !((0.0..=1.0).contains(&lambda) && (0.0..=1.0).contains(&mu)) {
        IsectSeg::None
    } else if lambda == 0.0 || lambda == 1.0 || mu == 0.0 || mu == 1.0 {
        IsectSeg::Exact
    } else {
        IsectSeg::Cross
    }
}

/// `isect_seg_seg_v2_point_ex`: where two segments meet, `endpoint_bias` past their ends still
/// counting; `None` also when they overlap in more than a point.
#[must_use]
pub fn isect_seg_seg_v2_point_ex(v0: Float2, v1: Float2, v2: Float2, v3: Float2, endpoint_bias: f32) -> Option<Float2> {
    let range = -endpoint_bias..=endpoint_bias + 1.0;
    let (s10, s32, s30) = (sub_v2(v1, v0), sub_v2(v3, v2), sub_v2(v3, v0));
    let d = cross_v2(s10, s32);
    if d != 0.0 {
        let (u, v) = (cross_v2(s30, s32) / d, cross_v2(s10, s30) / d);
        if !range.contains(&u) || !range.contains(&v) {
            return None;
        }
        // Checked again from the point itself: nearly parallel segments need it.
        let vi = madd_v2_fl(v0, s10, u);
        let v = dot_v2(s32, sub_v2(vi, v2)) / dot_v2(s32, s32);
        return range.contains(&v).then_some(vi);
    }
    if cross_v2(s10, s30) != 0.0 || cross_v2(s32, s30) != 0.0 {
        return None;
    }
    // On one line. A point against a segment is turned around, so `v0, v1` is the segment.
    let (v0, v1, v2, v3) = if v0 == v1 {
        if len_squared_v2v2(v2, v3) > 1e-6f32 * 1e-6f32 {
            (v2, v3, v0, v1)
        } else {
            return (v0 == v2).then_some(v0);
        }
    } else {
        (v0, v1, v2, v3)
    };
    let (s10, s30, s20) = (sub_v2(v1, v0), sub_v2(v3, v0), sub_v2(v2, v0));
    let (a, b) = (dot_v2(s20, s10) / dot_v2(s10, s10), dot_v2(s30, s10) / dot_v2(s10, s10));
    let (a, b) = if a > b { (b, a) } else { (a, b) };
    if a > *range.end() || b < *range.start() {
        return None;
    }
    // They share only one end point.
    (max_ff(0.0, a) == min_ff(1.0, b)).then(|| madd_v2_fl(v0, s10, max_ff(0.0, a)))
}

/// `isect_seg_seg_v2_point`.
#[must_use]
pub fn isect_seg_seg_v2_point(v0: Float2, v1: Float2, v2: Float2, v3: Float2) -> Option<Float2> {
    isect_seg_seg_v2_point_ex(v0, v1, v2, v3, 1e-6)
}

/// `isect_line_line_v3`: the closest points on two lines, the same point twice when they meet;
/// `None` for parallel lines.
#[must_use]
pub fn isect_line_line_v3(v1: Float3, v2: Float3, v3: Float3, v4: Float3) -> Option<(Float3, Float3)> {
    let (c, a, b) = (sub_v3(v3, v1), sub_v3(v2, v1), sub_v3(v4, v3));
    let ab = cross_v3(a, b);
    let d = dot_v3(c, ab);
    let div = dot_v3(ab, ab);
    if div == 0.0 {
        return None;
    }
    if d.abs() <= 0.000_001 {
        let cb = cross_v3(c, b);
        let p = add_v3(v1, mul_v3_fl(a, dot_v3(cb, ab) / div));
        return Some((p, p));
    }
    // Move the second line onto the plane of the first.
    let t = project_v3(sub_v3(v1, v3), ab);
    let (v3t, v4t) = (add_v3(v3, t), add_v3(v4, t));
    let (c, b) = (sub_v3(v3t, v1), sub_v3(v4t, v3t));
    let (ab, cb) = (cross_v3(a, b), cross_v3(c, b));
    let i1 = add_v3(v1, mul_v3_fl(a, dot_v3(cb, ab) / dot_v3(ab, ab)));
    Some((i1, sub_v3(i1, t)))
}

/// `isect_line_sphere_v3`, `isect_line_sphere_v2`: the factors along the line, one when it only
/// touches.
fn isect_line_sphere(a: f32, b: f32, c: f32) -> (Option<f32>, Option<f32>) {
    let i = b * b - 4.0 * a * c;
    if i == 0.0 {
        (Some(-b / (2.0 * a)), None)
    } else if i > 0.0 {
        let i_sqrt = i.sqrt();
        (Some((-b + i_sqrt) / (2.0 * a)), Some((-b - i_sqrt) / (2.0 * a)))
    } else {
        (None, None)
    }
}

/// `isect_line_sphere_v3`.
#[must_use]
pub fn isect_line_sphere_v3(l1: Float3, l2: Float3, sp: Float3, r: f32) -> (Option<Float3>, Option<Float3>) {
    let d = sub_v3(l2, l1);
    let a = len_squared_v3(d);
    let b = 2.0 * (d[0] * (l1[0] - sp[0]) + d[1] * (l1[1] - sp[1]) + d[2] * (l1[2] - sp[2]));
    let c = len_squared_v3(sp) + len_squared_v3(l1) - (2.0 * dot_v3(sp, l1)) - (r * r);
    let (m1, m2) = isect_line_sphere(a, b, c);
    (m1.map(|m| madd_v3_fl(l1, d, m)), m2.map(|m| madd_v3_fl(l1, d, m)))
}

/// `isect_line_sphere_v2`.
#[must_use]
pub fn isect_line_sphere_v2(l1: Float2, l2: Float2, sp: Float2, r: f32) -> (Option<Float2>, Option<Float2>) {
    let d = sub_v2(l2, l1);
    let a = dot_v2(d, d);
    let b = 2.0 * (d[0] * (l1[0] - sp[0]) + d[1] * (l1[1] - sp[1]));
    let c = dot_v2(sp, sp) + dot_v2(l1, l1) - (2.0 * dot_v2(sp, l1)) - (r * r);
    let (m1, m2) = isect_line_sphere(a, b, c);
    (m1.map(|m| madd_v2_fl(l1, d, m)), m2.map(|m| madd_v2_fl(l1, d, m)))
}

// Points in shapes.

/// `isect_point_poly_v2`: inside by the even-odd rule.
#[must_use]
pub fn isect_point_poly_v2(pt: Float2, verts: &[Float2]) -> bool {
    let Some(&last) = verts.last() else { return false };
    let (mut inside, mut prev) = (false, last);
    for &v in verts {
        if (v[1] > pt[1]) != (prev[1] > pt[1]) && pt[0] < (prev[0] - v[0]) * (pt[1] - v[1]) / (prev[1] - v[1]) + v[0] {
            inside = !inside;
        }
        prev = v;
    }
    inside
}

/// `isect_point_tri_v2`: 1 inside a counter-clockwise triangle, -1 inside a clockwise one, 0
/// outside.
#[must_use]
pub fn isect_point_tri_v2(pt: Float2, v1: Float2, v2: Float2, v3: Float2) -> i32 {
    side_of_all(&[line_point_side_v2(v1, v2, pt), line_point_side_v2(v2, v3, pt), line_point_side_v2(v3, v1, pt)])
}

/// `isect_point_quad_v2`: as [`isect_point_tri_v2`].
#[must_use]
pub fn isect_point_quad_v2(p: Float2, v1: Float2, v2: Float2, v3: Float2, v4: Float2) -> i32 {
    side_of_all(&[
        line_point_side_v2(v1, v2, p),
        line_point_side_v2(v2, v3, p),
        line_point_side_v2(v3, v4, p),
        line_point_side_v2(v4, v1, p),
    ])
}

fn side_of_all(sides: &[f32]) -> i32 {
    if sides.iter().all(|&s| s >= 0.0) {
        1
    } else if sides.iter().all(|&s| s <= 0.0) {
        -1
    } else {
        0
    }
}

/// `point_in_slice`: between `v1` and the line it is opposite to.
fn point_in_slice(p: Float3, v1: Float3, l1: Float3, l2: Float3) -> bool {
    let q = sub_v3(closest_to_line_v3(v1, l1, l2).0, v1);
    let q_squared = dot_v3(q, q);
    if q_squared == 0.0 {
        return false;
    }
    (0.0..=1.0).contains(&(dot_v3(q, sub_v3(p, v1)) / q_squared))
}

/// `isect_point_tri_prism_v3`: inside the prism a triangle makes along its normal.
#[must_use]
pub fn isect_point_tri_prism_v3(p: Float3, v1: Float3, v2: Float3, v3: Float3) -> bool {
    point_in_slice(p, v1, v2, v3) && point_in_slice(p, v2, v3, v1) && point_in_slice(p, v3, v1, v2)
}

/// `isect_point_tri_v3`: the point moved onto the triangle, when it lies over it.
#[must_use]
pub fn isect_point_tri_v3(p: Float3, v1: Float3, v2: Float3, v3: Float3) -> Option<Float3> {
    isect_point_tri_prism_v3(p, v1, v2, v3)
        .then(|| closest_to_plane_v3(plane_from_point_normal_v3(v1, cross_tri_v3(v1, v2, v3)), p))
}

/// `closest_on_tri_to_point_v3`: the closest point and its barycentric weights.
#[must_use]
pub fn closest_on_tri_to_point_v3(p: Float3, v1: Float3, v2: Float3, v3: Float3) -> (Float3, Float3) {
    const V1: Float3 = [1.0, 0.0, 0.0];
    const V2: Float3 = [0.0, 1.0, 0.0];
    const V3: Float3 = [0.0, 0.0, 1.0];
    let (ab, ac, ap) = (sub_v3(v2, v1), sub_v3(v3, v1), sub_v3(p, v1));
    let (d1, d2) = (dot_v3(ab, ap), dot_v3(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return (v1, V1);
    }
    let bp = sub_v3(p, v2);
    let (d3, d4) = (dot_v3(ab, bp), dot_v3(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return (v2, V2);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let ab_squared = d1 - d3;
        if ab_squared == 0.0 {
            return (v1, V1);
        }
        let v = d1 / ab_squared;
        return (madd_v3_fl(v1, ab, v), [1.0 - v, v, 0.0]);
    }
    let cp = sub_v3(p, v3);
    let (d5, d6) = (dot_v3(ab, cp), dot_v3(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return (v3, V3);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let ac_squared = d2 - d6;
        if ac_squared == 0.0 {
            return (v1, V1);
        }
        let w = d2 / ac_squared;
        return (madd_v3_fl(v1, ac, w), [1.0 - w, 0.0, w]);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let bc_squared = (d4 - d3) + (d5 - d6);
        if bc_squared == 0.0 {
            return (v2, V2);
        }
        let w = (d4 - d3) / bc_squared;
        return (add_v3(mul_v3_fl(sub_v3(v3, v2), w), v2), [0.0, 1.0 - w, w]);
    }
    let denom = 1.0 / (va + vb + vc);
    let (v, w) = (vb * denom, vc * denom);
    (add_v3(madd_v3_fl(v1, ab, v), mul_v3_fl(ac, w)), [1.0 - v - w, v, w])
}

// Rays and triangles.

/// `isect_line_segment_tri_v3`: the factor along the segment and the hit's UV.
#[must_use]
pub fn isect_line_segment_tri_v3(p1: Float3, p2: Float3, v0: Float3, v1: Float3, v2: Float3) -> Option<(f32, Float2)> {
    let (lambda, uv) = ray_tri(p1, sub_v3(p2, p1), v0, v1, v2, 0.0, |a| a == 0.0)?;
    if (0.0..=1.0).contains(&lambda) { Some((lambda, uv)) } else { None }
}

/// The method of Möller and Trumbore the four original functions share; `flat` tells which
/// determinants count as a ray along the triangle.
#[inline]
fn ray_tri(
    orig: Float3,
    dir: Float3,
    v0: Float3,
    v1: Float3,
    v2: Float3,
    epsilon: f32,
    flat: impl Fn(f32) -> bool,
) -> Option<(f32, Float2)> {
    let (e1, e2) = (sub_v3(v1, v0), sub_v3(v2, v0));
    let p = cross_v3(dir, e2);
    let a = dot_v3(e1, p);
    if flat(a) {
        return None;
    }
    let f = 1.0 / a;
    let s = sub_v3(orig, v0);
    let u = f * dot_v3(s, p);
    if u < -epsilon || u > 1.0 + epsilon {
        return None;
    }
    let q = cross_v3(s, e1);
    let v = f * dot_v3(dir, q);
    if v < -epsilon || (u + v) > 1.0 + epsilon {
        return None;
    }
    Some((f * dot_v3(e2, q), [u, v]))
}

/// `isect_ray_tri_v3`: the distance along the ray and the hit's UV.
#[must_use]
pub fn isect_ray_tri_v3(orig: Float3, dir: Float3, v0: Float3, v1: Float3, v2: Float3) -> Option<(f32, Float2)> {
    const EPSILON: f32 = 0.000_000_01;
    ray_tri(orig, dir, v0, v1, v2, 0.0, |a| a > -EPSILON && a < EPSILON).filter(|&(lambda, _)| !(lambda < 0.0))
}

/// `isect_ray_tri_epsilon_v3`: the triangle widened by `epsilon`.
#[must_use]
pub fn isect_ray_tri_epsilon_v3(
    orig: Float3,
    dir: Float3,
    v0: Float3,
    v1: Float3,
    v2: Float3,
    epsilon: f32,
) -> Option<(f32, Float2)> {
    ray_tri(orig, dir, v0, v1, v2, epsilon, |a| a == 0.0).filter(|&(lambda, _)| !(lambda < 0.0))
}

/// `IsectRayPrecalc`: what the watertight test needs of a ray.
#[derive(Clone, Copy, Debug)]
pub struct IsectRayPrecalc {
    /// The ray's dominant axis, and whether the other two are swapped.
    kz: u8,
    swap: bool,
    sx: f32,
    sy: f32,
    sz: f32,
}

impl IsectRayPrecalc {
    /// `isect_ray_tri_watertight_v3_precalc`.
    #[must_use]
    pub fn new(dir: Float3) -> Self {
        let kz = crate::math_vector::axis_dominant_v3_single(dir) as u8;
        let mut r = Self { kz, swap: false, sx: 0.0, sy: 0.0, sz: 0.0 };
        // Keeps the winding of the triangles.
        r.swap = r.shuffle(dir)[2] < 0.0;
        let [x, y, z] = r.shuffle(dir);
        let inv_dir_z = 1.0 / z;
        r.sx = x * inv_dir_z;
        r.sy = y * inv_dir_z;
        r.sz = inv_dir_z;
        r
    }

    /// The components in the order `kx, ky, kz`.
    #[inline]
    fn shuffle(&self, v: Float3) -> Float3 {
        let [x, y, z] = match self.kz {
            0 => [v[1], v[2], v[0]],
            1 => [v[2], v[0], v[1]],
            _ => v,
        };
        if self.swap { [y, x, z] } else { [x, y, z] }
    }
}

/// `isect_ray_tri_watertight_v3`: never misses between two triangles that share an edge.
#[must_use]
pub fn isect_ray_tri_watertight_v3(
    orig: Float3,
    pre: &IsectRayPrecalc,
    v0: Float3,
    v1: Float3,
    v2: Float3,
) -> Option<(f32, Float2)> {
    let [a_kx, a_ky, a_kz] = pre.shuffle(sub_v3(v0, orig));
    let [b_kx, b_ky, b_kz] = pre.shuffle(sub_v3(v1, orig));
    let [c_kx, c_ky, c_kz] = pre.shuffle(sub_v3(v2, orig));
    let (ax, ay) = (a_kx - pre.sx * a_kz, a_ky - pre.sy * a_kz);
    let (bx, by) = (b_kx - pre.sx * b_kz, b_ky - pre.sy * b_kz);
    let (cx, cy) = (c_kx - pre.sx * c_kz, c_ky - pre.sy * c_kz);
    let u = cx * by - cy * bx;
    let v = ax * cy - ay * cx;
    let w = bx * ay - by * ax;
    if (u < 0.0 || v < 0.0 || w < 0.0) && (u > 0.0 || v > 0.0 || w > 0.0) {
        return None;
    }
    let det = u + v + w;
    if det == 0.0 || !det.is_finite() {
        return None;
    }
    let t = (u * a_kz + v * b_kz + w * c_kz) * pre.sz;
    let sign_t = if det.is_sign_negative() { -t } else { t };
    if sign_t < 0.0 {
        return None;
    }
    let inv_det = 1.0 / det;
    Some((t * inv_det, [u * inv_det, v * inv_det]))
}

/// `isect_ray_plane_v3_factor`.
#[must_use]
pub fn isect_ray_plane_v3_factor(orig: Float3, dir: Float3, plane_co: Float3, plane_no: Float3) -> Option<f32> {
    let dot = dot_v3(plane_no, dir);
    if dot == 0.0 { None } else { Some(-dot_v3(plane_no, sub_v3(orig, plane_co)) / dot) }
}

/// `isect_ray_plane_v3`: with `clip`, only in front of the ray's origin.
#[must_use]
pub fn isect_ray_plane_v3(orig: Float3, dir: Float3, plane: Plane, clip: bool) -> Option<f32> {
    let (co, no) = plane_to_point_vector_v3(plane);
    isect_ray_plane_v3_factor(orig, dir, co, no).filter(|&lambda| !(clip && lambda < 0.0))
}

/// `isect_ray_line_v3`: where on the line `v0, v1` the ray passes closest.
#[must_use]
pub fn isect_ray_line_v3(orig: Float3, dir: Float3, v0: Float3, v1: Float3) -> Option<f32> {
    let (a, t) = (sub_v3(v1, v0), sub_v3(v0, orig));
    let n = cross_v3(a, dir);
    let nlen = len_squared_v3(n);
    if nlen == 0.0 {
        return None;
    }
    Some(dot_v3(cross_v3(sub_v3(n, t), dir), n) / nlen)
}

/// `closest_ray_to_segment_v3`.
#[must_use]
pub fn closest_ray_to_segment_v3(orig: Float3, dir: Float3, v0: Float3, v1: Float3) -> (Float3, f32) {
    match isect_ray_line_v3(orig, dir, v0, v1) {
        Some(lambda) if lambda >= 1.0 => (v1, 1.0),
        Some(lambda) if lambda > 0.0 => (interp_v3(v0, v1, lambda), lambda),
        _ => (v0, 0.0),
    }
}

// Boxes.

/// `isect_aabb_aabb_v3`.
#[must_use]
pub fn isect_aabb_aabb_v3(min1: Float3, max1: Float3, min2: Float3, max2: Float3) -> bool {
    min1[0] < max2[0]
        && min1[1] < max2[1]
        && min1[2] < max2[2]
        && min2[0] < max1[0]
        && min2[1] < max1[1]
        && min2[2] < max1[2]
}

/// `IsectRayAABB_Precalc`.
#[derive(Clone, Copy, Debug)]
pub struct IsectRayAabbPrecalc {
    orig: Float3,
    inv_dir: Float3,
}

impl IsectRayAabbPrecalc {
    /// `isect_ray_aabb_v3_precalc`.
    #[must_use]
    pub fn new(orig: Float3, dir: Float3) -> Self {
        Self { orig, inv_dir: dir.map(|d| 1.0 / d) }
    }

    /// `isect_ray_aabb_v3`: the distance to the box's near side (negative from the inside).
    #[must_use]
    pub fn isect(&self, bb_min: Float3, bb_max: Float3) -> Option<f32> {
        let slab = |min: f32, max: f32, orig: f32, inv: f32| {
            let (near, far) = if inv < 0.0 { (max, min) } else { (min, max) };
            ((near - orig) * inv, (far - orig) * inv)
        };
        let (o, d) = (self.orig, self.inv_dir);
        let (tmin, tmax) = slab(bb_min[0], bb_max[0], o[0], d[0]);
        let (tymin, tymax) = slab(bb_min[1], bb_max[1], o[1], d[1]);
        if tmin > tymax || tymin > tmax {
            return None;
        }
        let (tmin, tmax) = (std_max(tymin, tmin), std_min(tymax, tmax));
        let (tzmin, tzmax) = slab(bb_min[2], bb_max[2], o[2], d[2]);
        if tmin > tzmax || tzmin > tmax {
            return None;
        }
        Some(std_max(tzmin, tmin))
    }
}

// Triangles against triangles.

/// `isect_tri_tri_v3_ex`: the segment two triangles share, and how many edges of the first end it.
/// `None` also when they lie in one plane.
#[must_use]
pub fn isect_tri_tri_v3_ex(tri_a: [Float3; 3], tri_b: [Float3; 3]) -> Option<(Float3, Float3, i32)> {
    type D3 = [f64; 3];
    let wide = |v: Float3| v.map(f64::from);
    let sub = |a: Float3, b: Float3| -> D3 {
        let (a, b) = (wide(a), wide(b));
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    };
    let cross =
        |a: D3, b: D3| -> D3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] };
    let dot = |a: D3, b: Float3| {
        let b = wide(b);
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    };
    // The plane of one triangle, and on which side of it the other's corners are.
    let plane = |t: [Float3; 3]| {
        let n = cross(sub(t[0], t[1]), sub(t[2], t[1]));
        (n, -dot(n, t[1]))
    };
    let sides = |(n, d): (D3, f64), t: [Float3; 3]| t.map(|v| (dot(n, v) + d) as f32);
    let same = |a: f32, b: f32| a != 0.0 && b != 0.0 && (a < 0.0) == (b < 0.0);
    let one_side = |s: Float3| same(s[0], s[1]) && same(s[0], s[2]);
    let plane_a = plane(tri_a);
    let side_b = sides(plane_a, tri_b);
    if side_b == [0.0; 3] || one_side(side_b) {
        return None;
    }
    let plane_b = plane(tri_b);
    let side_a = sides(plane_b, tri_a);
    if one_side(side_a) {
        return None;
    }
    let isect_dir = cross(plane_a.0, plane_b.0);
    // Where the line both planes share crosses a triangle: its range along the line and the two
    // points.
    let range = |t: [Float3; 3], s: Float3| {
        // The corner alone on its side goes in the middle.
        let ([a, b, c], [sa, sb, sc]) = if same(s[0], s[1]) {
            ([t[1], t[2], t[0]], [s[1], s[2], s[0]])
        } else if same(s[1], s[2]) {
            ([t[2], t[0], t[1]], [s[2], s[0], s[1]])
        } else {
            (t, s)
        };
        let dot_b = dot(isect_dir, b);
        if sb == 0.0 {
            return (dot_b as f32, dot_b as f32, b, b);
        }
        let (dot_a, dot_c) = (dot(isect_dir, a), dot(isect_dir, c));
        let (fac0, fac1) = (sb / (sb - sa), sb / (sb - sc));
        let (offset0, offset1) = (f64::from(fac0) * (dot_a - dot_b), f64::from(fac1) * (dot_c - dot_b));
        let (p0, p1) = (interp_v3(b, a, fac0), interp_v3(b, c, fac1));
        if offset0 > offset1 {
            ((dot_b + offset1) as f32, (dot_b + offset0) as f32, p1, p0)
        } else {
            ((dot_b + offset0) as f32, (dot_b + offset1) as f32, p0, p1)
        }
    };
    let (a_min, a_max, a0, a1) = range(tri_a, side_a);
    let (b_min, b_max, b0, b1) = range(tri_b, side_b);
    if !(a_max > b_min && a_min < b_max) {
        return None;
    }
    Some(match (a_min >= b_min, a_max <= b_max) {
        (true, true) => (a0, a1, 2),
        (true, false) => (a0, b1, 1),
        (false, true) => (a1, b0, 1),
        (false, false) => (b0, b1, 0),
    })
}

/// `isect_tri_tri_v2`: whether two triangles in the plane overlap (Guigue and Devillers).
#[must_use]
pub fn isect_tri_tri_v2(a: [Float2; 3], b: [Float2; 3]) -> bool {
    let ccw = |t: [Float2; 3]| if line_point_side_v2(t[0], t[1], t[2]) < 0.0 { [t[0], t[2], t[1]] } else { t };
    isect_tri_tri_impl_ccw_v2(ccw(a), ccw(b))
}

/// `isect_tri_tri_impl_ccw_v2`.
fn isect_tri_tri_impl_ccw_v2(a: [Float2; 3], b: [Float2; 3]) -> bool {
    let [b0, b1, b2] = b;
    let side = |p, q| line_point_side_v2(p, q, a[0]) >= 0.0;
    match (side(b0, b1), side(b1, b2), side(b2, b0)) {
        (true, true, true) => true,
        (true, true, false) => isect_tri_tri_v2_impl_edge(a, b0, b2),
        (true, false, true) => isect_tri_tri_v2_impl_edge(a, b2, b1),
        (true, false, false) => isect_tri_tri_v2_impl_vert(a, [b0, b1, b2]),
        (false, true, true) => isect_tri_tri_v2_impl_edge(a, b1, b0),
        (false, true, false) => isect_tri_tri_v2_impl_vert(a, [b1, b2, b0]),
        (false, false, _) => isect_tri_tri_v2_impl_vert(a, [b2, b0, b1]),
    }
}

/// `isect_tri_tri_v2_impl_vert`.
fn isect_tri_tri_v2_impl_vert([a0, a1, a2]: [Float2; 3], [b0, b1, b2]: [Float2; 3]) -> bool {
    let side = line_point_side_v2;
    if side(b2, b0, a1) >= 0.0 {
        if side(b2, b1, a1) <= 0.0 {
            if side(a0, b0, a1) > 0.0 {
                return side(a0, b1, a1) <= 0.0;
            }
            return side(a0, b0, a2) >= 0.0 && side(a1, a2, b0) >= 0.0;
        }
        return side(a0, b1, a1) <= 0.0 && side(b2, b1, a2) <= 0.0 && side(a1, a2, b1) >= 0.0;
    }
    if side(b2, b0, a2) >= 0.0 {
        if side(a1, a2, b2) >= 0.0 {
            return side(a0, b0, a2) >= 0.0;
        }
        return side(a1, a2, b1) >= 0.0 && side(b2, a2, b1) >= 0.0;
    }
    false
}

/// `isect_tri_tri_v2_impl_edge`; the second triangle's middle corner isn't needed.
fn isect_tri_tri_v2_impl_edge([a0, a1, a2]: [Float2; 3], b0: Float2, b2: Float2) -> bool {
    let side = line_point_side_v2;
    if side(b2, b0, a1) >= 0.0 {
        if side(a0, b0, a1) >= 0.0 {
            return side(a0, a1, b2) >= 0.0;
        }
        return side(a1, a2, b0) >= 0.0 && side(a2, a0, b0) >= 0.0;
    }
    if side(b2, b0, a2) >= 0.0 && side(a0, b0, a2) >= 0.0 {
        return side(a0, a2, b2) >= 0.0 || side(a1, a2, b2) >= 0.0;
    }
    false
}

// Barycentric weights.

/// `axis_dominant_v3`: the two axes a polygon with this normal is projected on.
#[inline]
#[must_use]
pub fn axis_dominant_v3(axis: Float3) -> fn(Float3) -> Float2 {
    let [xn, yn, zn] = axis.map(f32::abs);
    if zn >= xn && zn >= yn {
        |v| [v[0], v[1]]
    } else if yn >= xn && yn >= zn {
        |v| [v[0], v[2]]
    } else {
        |v| [v[1], v[2]]
    }
}

/// `axis_dominant_v3_to_m3`: a rotation that turns the unit `normal` to Z.
#[must_use]
pub fn axis_dominant_v3_to_m3(normal: Float3) -> Float3x3 {
    let (x, y) = ortho_basis_v3(normal);
    Float3x3([x, y, normal]).transposed()
}

/// `axis_dominant_v3_to_m3_negate`: a rotation that turns the unit `normal` to -Z.
#[must_use]
pub fn axis_dominant_v3_to_m3_negate(normal: Float3) -> Float3x3 {
    axis_dominant_v3_to_m3(normal.map(|x| -x))
}

/// Weights scaled to sum to 1; equal weights and `false` when that's impossible.
fn weights_normalized(w: Float3) -> (Float3, bool) {
    let w = mul_v3_fl(w, 1.0 / (w[0] + w[1] + w[2]));
    if is_finite(w) { (w, true) } else { ([1.0 / 3.0; 3], false) }
}

/// `barycentric_weights`.
fn barycentric_weights(v1: Float3, v2: Float3, v3: Float3, co: Float3, n: Float3) -> (Float3, bool) {
    let flat = axis_dominant_v3(n);
    let [v1, v2, v3, co] = [v1, v2, v3, co].map(flat);
    weights_normalized([area_tri_signed_v2(v2, v3, co), area_tri_signed_v2(v3, v1, co), area_tri_signed_v2(v1, v2, co)])
}

/// `interp_weights_tri_v3`.
#[must_use]
pub fn interp_weights_tri_v3(v1: Float3, v2: Float3, v3: Float3, co: Float3) -> Float3 {
    barycentric_weights(v1, v2, v3, co, normal_tri_v3(v1, v2, v3)).0
}

/// `interp_weights_quad_v3`.
#[must_use]
pub fn interp_weights_quad_v3(v1: Float3, v2: Float3, v3: Float3, v4: Float3, co: Float3) -> [f32; 4] {
    if co == v1 {
        return [1.0, 0.0, 0.0, 0.0];
    } else if co == v2 {
        return [0.0, 1.0, 0.0, 0.0];
    } else if co == v3 {
        return [0.0, 0.0, 1.0, 0.0];
    } else if co == v4 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let n = cross_v3(sub_v3(v1, v3), sub_v3(v2, v4));
    let (w, ok) = barycentric_weights(v1, v2, v4, co, n);
    if !ok || w[0] < 0.0 {
        let (w2, ok) = barycentric_weights(v2, v3, v4, co, n);
        if ok {
            return [0.0, w2[0], w2[1], w2[2]];
        }
    }
    [w[0], w[1], 0.0, w[2]]
}

/// `barycentric_coords_v2`.
#[must_use]
pub fn barycentric_coords_v2(v1: Float2, v2: Float2, v3: Float2, co: Float2) -> Option<Float3> {
    let ([x, y], [x1, y1], [x2, y2], [x3, y3]) = (co, v1, v2, v3);
    let det = (y2 - y3) * (x1 - x3) + (x3 - x2) * (y1 - y3);
    let w0 = ((y2 - y3) * (x - x3) + (x3 - x2) * (y - y3)) / det;
    let w1 = ((y3 - y1) * (x - x3) + (x1 - x3) * (y - y3)) / det;
    let w = [w0, w1, 1.0 - w0 - w1];
    is_finite(w).then_some(w)
}

/// `barycentric_weights_v2`.
#[must_use]
pub fn barycentric_weights_v2(v1: Float2, v2: Float2, v3: Float2, co: Float2) -> Float3 {
    weights_normalized([cross_tri_v2(v2, v3, co), cross_tri_v2(v3, v1, co), cross_tri_v2(v1, v2, co)]).0
}

/// `barycentric_weights_v2_clamped`.
#[must_use]
pub fn barycentric_weights_v2_clamped(v1: Float2, v2: Float2, v3: Float2, co: Float2) -> Float3 {
    let w = [cross_tri_v2(v2, v3, co), cross_tri_v2(v3, v1, co), cross_tri_v2(v1, v2, co)];
    weights_normalized(w.map(|w| max_ff(w, 0.0))).0
}

/// `barycentric_weights_v2_quad`: mean value weights.
#[must_use]
pub fn barycentric_weights_v2_quad(v1: Float2, v2: Float2, v3: Float2, v4: Float2, co: Float2) -> [f32; 4] {
    let dirs = [v1, v2, v3, v4].map(|v| sub_v2(v, co));
    let lens = dirs.map(len_v2);
    if let Some(i) = lens.iter().position(|&l| l < f32::EPSILON) {
        let mut w = [0.0; 4];
        if let Some(w) = w.get_mut(i) {
            *w = 1.0;
        }
        return w;
    }
    // Per side: cross product, dot product and product of the lengths of its two directions.
    let [d0, d1, d2, d3] = dirs;
    let [l0, l1, l2, l3] = lens;
    let sides = [(d0, d1, l0, l1), (d1, d2, l1, l2), (d2, d3, l2, l3), (d3, d0, l3, l0)]
        .map(|(a, b, la, lb)| (cross_v2(a, b), dot_v2(a, b), la * lb));
    // On a side (or a degenerate quad): the two ends share the weight.
    let on_side = |&(area, dot, lens): &(f32, f32, f32)| area.abs() < 1.0e-12 * lens && dot <= 0.0;
    match sides.iter().position(on_side) {
        Some(0) => return [l1 / (l0 + l1), l0 / (l0 + l1), 0.0, 0.0],
        Some(1) => return [0.0, l2 / (l1 + l2), l1 / (l1 + l2), 0.0],
        Some(2) => return [0.0, 0.0, l3 / (l2 + l3), l2 / (l2 + l3)],
        Some(_) => return [l3 / (l3 + l0), 0.0, 0.0, l0 / (l3 + l0)],
        None => {}
    }
    let [t0, t1, t2, t3] = sides.map(|(area, dot, lens)| if area != 0.0 { ((lens - dot) / area).abs() } else { 0.0 });
    let w = [(t3 + t0) / l0, (t0 + t1) / l1, (t1 + t2) / l2, (t2 + t3) / l3];
    let wtot = w[0] + w[1] + w[2] + w[3];
    let w = w.map(|w| w * (1.0 / wtot));
    if is_finite(w) { w } else { [0.25; 4] }
}

/// `interp_weights_poly_v3`: mean value weights of `co` in a polygon.
#[must_use]
pub fn interp_weights_poly_v3(v: &[Float3], co: Float3) -> Vec<f32> {
    struct Dir {
        dir: Float3,
        len: f32,
    }
    let dir_of = |v: Float3| {
        let dir = sub_v3(v, co);
        Dir { dir, len: len_v3(dir) }
    };
    let half_tan = |a: &Dir, b: &Dir| {
        let area = len_v3(cross_v3(a.dir, b.dir));
        let r = (a.len * b.len - dot_v3(a.dir, b.dir)) / area;
        if area != 0.0 && r.is_finite() { r } else { 0.0 }
    };
    interp_weights_poly(
        v,
        v.iter().fold(0.0, |m, p| p.iter().zip(&co).fold(m, |m, (a, b)| max_ff(m, (a - b).abs()))),
        dir_of,
        |d: &Dir| d.len,
        half_tan,
        |ht: f32, d: &Dir| ht / d.len,
        |a, b| dist_squared_to_line_segment_v3(co, a, b),
        |a, b| line_point_factor_v3(co, a, b),
    )
}

/// `interp_weights_poly_v2`: as [`interp_weights_poly_v3`], in double precision.
#[must_use]
pub fn interp_weights_poly_v2(v: &[Float2], co: Float2) -> Vec<f32> {
    struct Dir {
        dir: [f64; 2],
        len: f64,
    }
    let dir_of = |v: Float2| {
        let dir = [f64::from(v[0] - co[0]), f64::from(v[1] - co[1])];
        Dir { dir, len: (dir[0] * dir[0] + dir[1] * dir[1]).sqrt() }
    };
    let half_tan = |a: &Dir, b: &Dir| {
        let area = a.dir[0] * b.dir[1] - a.dir[1] * b.dir[0];
        let dot = a.dir[0] * b.dir[0] + a.dir[1] * b.dir[1];
        let r = (a.len * b.len - dot) / area;
        if area != 0.0 && r.is_finite() { r } else { 0.0 }
    };
    interp_weights_poly(
        v,
        v.iter().fold(0.0, |m, p| max_ff(max_ff(m, (p[0] - co[0]).abs()), (p[1] - co[1]).abs())),
        dir_of,
        |d: &Dir| d.len as f32,
        half_tan,
        |ht: f64, d: &Dir| if d.len == 0.0 { 0.0 } else { (ht / d.len) as f32 },
        |a, b| dist_squared_to_line_segment_v2(co, a, b),
        |a, b| line_point_factor_v2(co, a, b),
    )
}

/// The loop of both `interp_weights_poly` functions, over their own idea of a direction.
fn interp_weights_poly<V: Copy, D, H: Copy + std::ops::Add<Output = H>>(
    v: &[V],
    max_value: f32,
    dir_of: impl Fn(V) -> D,
    len_of: impl Fn(&D) -> f32,
    half_tan: impl Fn(&D, &D) -> H,
    weight: impl Fn(H, &D) -> f32,
    dist_sq: impl Fn(V, V) -> f32,
    factor: impl Fn(V, V) -> f32,
) -> Vec<f32> {
    let n = v.len();
    let mut w = vec![0.0f32; n];
    let (Some(&last), Some(&before)) = (v.last(), v.get(n.saturating_sub(2))) else { return w };
    let eps = 16.0 * f32::EPSILON * max_value;
    let mut set = |i: usize, x: f32| {
        if let Some(w) = w.get_mut(i) {
            *w = x;
        }
    };
    let (mut d_next, mut v_curr, mut i_curr) = (dir_of(last), last, n - 1);
    let mut ht_prev = half_tan(&dir_of(before), &d_next);
    let mut totweight = 0.0f32;
    for (i_next, &v_next) in v.iter().enumerate() {
        // On a corner, or on a side: that decides it.
        let at_corner = len_of(&d_next) < eps;
        if at_corner || dist_sq(v_curr, v_next) < eps * eps {
            let mut w = vec![0.0f32; n];
            let fac = if at_corner { 0.0 } else { clamp_f(factor(v_curr, v_next), 0.0, 1.0) };
            for (i, w) in w.iter_mut().enumerate() {
                if i == i_curr {
                    *w = 1.0 - fac;
                } else if i == i_next {
                    *w = fac;
                }
            }
            return w;
        }
        let d_curr = std::mem::replace(&mut d_next, dir_of(v_next));
        let ht = half_tan(&d_curr, &d_next);
        let wi = weight(ht_prev + ht, &d_curr);
        set(i_curr, wi);
        totweight += wi;
        (i_curr, v_curr, ht_prev) = (i_next, v_next, ht);
    }
    if totweight != 0.0 {
        w.iter_mut().for_each(|w| *w /= totweight);
    }
    w
}

/// `resolve_tri_uv_v2`.
#[must_use]
pub fn resolve_tri_uv_v2(st: Float2, st0: Float2, st1: Float2, st2: Float2) -> Float2 {
    let (a, b) = (f64::from(st0[0] - st2[0]), f64::from(st1[0] - st2[0]));
    let (c, d) = (f64::from(st0[1] - st2[1]), f64::from(st1[1] - st2[1]));
    let det = a * d - c * b;
    if is_zero_db(det) {
        return [0.0; 2];
    }
    let x = [f64::from(st[0] - st2[0]), f64::from(st[1] - st2[1])];
    [((d * x[0] - b * x[1]) / det) as f32, (((-c) * x[0] + a * x[1]) / det) as f32]
}

/// `resolve_tri_uv_v3`.
#[must_use]
pub fn resolve_tri_uv_v3(st: Float3, st0: Float3, st1: Float3, st2: Float3) -> Float2 {
    let (v0, v1, v2) = (sub_v3(st1, st0), sub_v3(st2, st0), sub_v3(st, st0));
    let d = |a, b| f64::from(dot_v3(a, b));
    let (d00, d01, d11, d20, d21) = (d(v0, v0), d(v0, v1), d(v1, v1), d(v2, v0), d(v2, v1));
    let det = d00 * d11 - d01 * d01;
    if is_zero_db(det) {
        return [0.0; 2];
    }
    let w = ((d00 * d21 - d01 * d20) / det) as f32;
    let v = ((d11 * d20 - d01 * d21) / det) as f32;
    [1.0 - v - w, v]
}

/// The original's `IS_ZERO`.
fn is_zero_db(x: f64) -> bool {
    x > -f64::EPSILON && x < f64::EPSILON
}

/// `transform_point_by_tri_v3`: a point moved along with a triangle.
#[must_use]
pub fn transform_point_by_tri_v3(pt_src: Float3, tar: [Float3; 3], src: [Float3; 3]) -> Float3 {
    let no_tar = normal_tri_v3(tar[0], tar[1], tar[2]);
    let mat_src = axis_dominant_v3_to_m3(normal_tri_v3(src[0], src[1], src[2]));
    let pt_xy = mat_src.mul_v3(pt_src);
    let tri_xy = src.map(|v| mat_src.mul_v3(v));
    let flat = |v: Float3| [v[0], v[1]];
    let [t0, t1, t2] = tri_xy.map(flat);
    let w_src = barycentric_weights_v2(t0, t1, t2, flat(pt_xy));
    let pt_tar = interp3(tar[0], tar[1], tar[2], w_src);
    let area_tar = area_tri_v3(tar[0], tar[1], tar[2]).sqrt();
    let area_src = area_tri_v2(t0, t1, t2).sqrt();
    let z_ofs_src = pt_xy[2] - tri_xy[0][2];
    madd_v3_fl(pt_tar, no_tar, (z_ofs_src / area_src) * area_tar)
}

// Projections.

/// `orthographic_m4` (the identity for an empty box).
#[must_use]
pub fn orthographic_m4(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Float4x4 {
    let (dx, dy, dz) = (right - left, top - bottom, far - near);
    if dx == 0.0 || dy == 0.0 || dz == 0.0 {
        return Float4x4::IDENTITY;
    }
    Float4x4([
        [2.0 / dx, 0.0, 0.0, 0.0],
        [0.0, 2.0 / dy, 0.0, 0.0],
        [0.0, 0.0, -2.0 / dz, 0.0],
        [-(right + left) / dx, -(top + bottom) / dy, -(far + near) / dz, 1.0],
    ])
}

/// `perspective_m4` (the identity for an empty view).
#[must_use]
pub fn perspective_m4(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Float4x4 {
    let (dx, dy, dz) = (right - left, top - bottom, far - near);
    if dx == 0.0 || dy == 0.0 || dz == 0.0 {
        return Float4x4::IDENTITY;
    }
    Float4x4([
        [near * 2.0 / dx, 0.0, 0.0, 0.0],
        [0.0, near * 2.0 / dy, 0.0, 0.0],
        [(right + left) / dx, (top + bottom) / dy, -(far + near) / dz, -1.0],
        [0.0, 0.0, (-2.0 * near * far) / dz, 0.0],
    ])
}

/// `planes_from_projmat`: left, right, bottom, top, near and far, pointing inwards.
#[must_use]
pub fn planes_from_projmat(m: &Float4x4) -> [Plane; 6] {
    let m = &m.0;
    let w = m.map(|c| c[3]);
    let (x, y, z) = (m.map(|c| c[0]), m.map(|c| c[1]), m.map(|c| c[2]));
    let add = |a: Plane| [w[0] + a[0], w[1] + a[1], w[2] + a[2], w[3] + a[3]];
    let sub = |a: Plane| [w[0] - a[0], w[1] - a[1], w[2] - a[2], w[3] - a[3]];
    [add(x), sub(x), add(y), sub(y), add(z), sub(z)]
}

// Faces.

/// `tangent_from_uv_v3`.
#[must_use]
pub fn tangent_from_uv_v3(uv: [Float2; 3], co: [Float3; 3], n: Float3) -> Float3 {
    let [uv1, uv2, uv3] = uv;
    let (s1, s2) = (uv2[0] - uv1[0], uv3[0] - uv1[0]);
    let (t1, t2) = (uv2[1] - uv1[1], uv3[1] - uv1[1]);
    let det = s1 * t2 - s2 * t1;
    if det == 0.0 {
        return [0.0; 3];
    }
    let det = 1.0 / det;
    let (e1, e2) = (sub_v3(co[0], co[1]), sub_v3(co[0], co[2]));
    let mix = |fa: f32, a: Float3, fb: f32, b: Float3| {
        [(fa * a[0] - fb * b[0]) * det, (fa * a[1] - fb * b[1]) * det, (fa * a[2] - fb * b[2]) * det]
    };
    let (tang, tangv) = (mix(t2, e1, t1, e2), mix(s1, e2, s2, e1));
    if dot_v3(cross_v3(tang, tangv), n) < 0.0 { tang.map(|x| -x) } else { tang }
}

/// `is_edge_convex_v3`: an edge between two faces with normals `f1_no` and `f2_no`.
#[must_use]
pub fn is_edge_convex_v3(v1: Float3, v2: Float3, f1_no: Float3, f2_no: Float3) -> bool {
    f1_no != f2_no && dot_v3(sub_v3(v2, v1), cross_v3(f1_no, f2_no)) > 0.0
}

/// `is_quad_convex_v3`.
#[must_use]
pub fn is_quad_convex_v3(v1: Float3, v2: Float3, v3: Float3, v4: Float3) -> bool {
    let plane = cross_v3(sub_v3(v1, v3), sub_v3(v2, v4));
    if len_squared_v3(plane) < 1e-8f32 * 1e-8f32 {
        return false;
    }
    let [p0, p1, p2, p3] = [v1, v2, v3, v4].map(|v| project_plane_v3(v, plane));
    let [d0, d1, d2, d3] = [sub_v3(p0, p3), sub_v3(p1, p0), sub_v3(p2, p1), sub_v3(p3, p2)];
    [(d0, d1), (d1, d2), (d2, d3), (d3, d0)].iter().all(|&(a, b)| dot_v3(plane, cross_v3(a, b)) > 0.0)
}

/// `is_quad_convex_v2`.
#[must_use]
pub fn is_quad_convex_v2(v1: Float2, v2: Float2, v3: Float2, v4: Float2) -> bool {
    matches!(isect_seg_seg_v2(v1, v3, v2, v4), IsectSeg::Exact | IsectSeg::Cross)
}

/// `is_poly_convex_v2`.
#[must_use]
pub fn is_poly_convex_v2(verts: &[Float2]) -> bool {
    let (Some(&last), Some(&before)) = (verts.last(), verts.get(verts.len().saturating_sub(2))) else { return true };
    let (mut prev, mut dir_prev) = (last, sub_v2(before, last));
    let (mut left, mut right) = (false, false);
    for &curr in verts {
        let dir = sub_v2(prev, curr);
        let cross = cross_v2(dir_prev, dir);
        left |= cross < 0.0;
        right |= cross > 0.0;
        if left && right {
            return false;
        }
        (dir_prev, prev) = (dir, curr);
    }
    true
}

/// `is_quad_flip_v3`: bit 0 when splitting along 1-3 folds the quad over, bit 1 along 2-4.
#[must_use]
pub fn is_quad_flip_v3(v1: Float3, v2: Float3, v3: Float3, v4: Float3) -> i32 {
    let (d_12, d_23, d_34, d_41) = (sub_v3(v1, v2), sub_v3(v2, v3), sub_v3(v3, v4), sub_v3(v4, v1));
    let folds = |a, b, c, d| dot_v3(cross_v3(a, b), cross_v3(c, d)) < 0.0;
    i32::from(folds(d_12, d_23, d_34, d_41)) | i32::from(folds(d_23, d_34, d_41, d_12)) << 1
}

/// `is_quad_flip_v3_first_third_fast`: whether splitting a quad on its 0-2 diagonal would make
/// the two triangles face opposite ways.
#[inline]
#[must_use]
pub fn is_quad_flip_first_third(v1: Float3, v2: Float3, v3: Float3, v4: Float3) -> bool {
    let d_12 = sub_v3(v2, v1);
    let d_13 = sub_v3(v3, v1);
    let d_14 = sub_v3(v4, v1);
    let cross_a = cross_v3(d_12, d_13);
    let cross_b = cross_v3(d_14, d_13);
    dot_v3(cross_a, cross_b) > 0.0
}

/// `cubic_tangent_factor_circle_v3`: how long the handles of a cubic curve must be to follow a
/// circle between two unit tangents.
#[must_use]
pub fn cubic_tangent_factor_circle_v3(tan_l: Float3, tan_r: Float3) -> f32 {
    const EPS: f32 = 1e-5;
    let tan_dot = dot_v3(tan_l, tan_r);
    if tan_dot > 1.0 - EPS {
        return (1.0 / 3.0) * 0.75;
    }
    if tan_dot < -1.0 + EPS {
        return 1.0 / 2.0;
    }
    let angle = tan_dot.acos() / 2.0;
    let (sin, cos) = (angle.sin(), angle.cos());
    ((1.0 - cos) / (sin * 2.0)) / sin
}

/// `geodesic_distance_propagate_across_triangle`: the distance at `v0` from those at `v1`, `v2`.
#[must_use]
pub fn geodesic_distance_propagate_across_triangle(v0: Float3, v1: Float3, v2: Float3, dist1: f32, dist2: f32) -> f32 {
    let (v10, v12) = (sub_v3(v0, v1), sub_v3(v2, v1));
    if dist1 != 0.0 && dist2 != 0.0 {
        // A plane with the edge on the X axis, the source somewhere below it.
        let (u, d12) = normalize_v3(v12);
        if d12 * d12 > 0.0 {
            let n = normalize_v3(cross_v3(v12, v10)).0;
            let v = cross_v3(n, u);
            let p0 = [dot_v3(v10, u), dot_v3(v10, v).abs()];
            let a = 0.5 * (1.0 + (dist1 * dist1 - dist2 * dist2) / (d12 * d12));
            let hh = dist1 * dist1 - a * a * d12 * d12;
            if hh > 0.0 {
                let h = hh.sqrt();
                let s = [a * d12, -h];
                // Only when the straight line passes through the edge.
                let x_intercept = s[0] + h * (p0[0] - s[0]) / (p0[1] + h);
                if (0.0..=d12).contains(&x_intercept) {
                    let dist0 = len_v2(sub_v2(s, p0));
                    if dist0 >= std_min(dist1, dist2) {
                        return dist0;
                    }
                }
            }
        }
    }
    min_ff(dist1 + len_v3(v10), dist2 + len_v3v3(v0, v2))
}

/// `math::safe_acos_approx`: a fast arc cosine, clamped, as the vertex normals weigh corners.
#[inline]
#[must_use]
pub fn safe_acos_approx(x: f32) -> f32 {
    let f = x.abs();
    let m = if f < 1.0 { 1.0 - (1.0 - f) } else { 1.0 };
    let a =
        (1.0 - m).sqrt() * (std::f32::consts::FRAC_PI_2 + m * (-0.213_300_99 + m * (0.077_980_48 + m * -0.021_640_95)));
    if x < 0.0 { std::f32::consts::PI - a } else { a }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normals_point_up_for_ccw_faces() {
        let a = [0.0, 0.0, 0.0];
        let b = [1.0, 0.0, 0.0];
        let c = [1.0, 1.0, 0.0];
        let d = [0.0, 1.0, 0.0];
        assert_eq!(normal_tri_v3(a, b, c), [0.0, 0.0, 1.0]);
        assert_eq!(normal_quad_v3(a, b, c, d), [0.0, 0.0, 1.0]);
        let n = normal_poly_newell([a, b, c, d].into_iter(), d);
        assert!((n[2] - 1.0).abs() < 1e-6);
        assert!(!is_quad_flip_first_third(a, b, c, d));
        assert!(is_quad_convex_v3(a, b, c, d) && !is_quad_convex_v3(a, b, [0.1, 0.1, 0.0], d));
    }

    #[test]
    fn acos_approx_is_close() {
        for i in -100..=100 {
            let x = i as f32 / 100.0;
            assert!((safe_acos_approx(x) - x.acos()).abs() < 1e-4, "{x}");
        }
    }

    /// A ray through an edge two triangles share hits at least one of them, whatever the angle, when
    /// they lie on both sides of the edge as the ray sees them.
    #[test]
    fn the_watertight_test_has_no_gaps() {
        let (a, b, c, d) = ([0.1, 0.2, 0.3], [1.3, -0.4, 0.6], [0.7, 1.1, -0.2], [-0.5, 0.9, 0.8]);
        let mut seen = 0;
        for i in 1..999 {
            // A point of the shared edge b-d, seen from all around.
            let at = interp_v3(b, d, i as f32 / 999.0);
            let f = i as f32;
            let orig = [(f * 0.37).sin() * 5.0, (f * 0.73).cos() * 5.0, (f * 0.11).sin() * 5.0];
            let dir = sub_v3(at, orig);
            let faces = |x, y, z| dot_v3(cross_tri_v3(x, y, z), dir) > 0.0;
            if faces(a, b, d) != faces(b, c, d) {
                continue;
            }
            seen += 1;
            let pre = IsectRayPrecalc::new(dir);
            let hit = |x, y, z| isect_ray_tri_watertight_v3(orig, &pre, x, y, z).is_some();
            assert!(hit(a, b, d) || hit(b, c, d), "{i}");
        }
        assert!(seen > 400, "{seen}");
    }

    #[test]
    fn polygon_weights_rebuild_the_point() {
        let poly: Vec<Float3> = (0..7)
            .map(|i| {
                let a = i as f32 * 0.9;
                [a.cos() * (1.0 + 0.1 * i as f32), a.sin(), 0.0]
            })
            .collect();
        let flat: Vec<Float2> = poly.iter().map(|v| [v[0], v[1]]).collect();
        let co = [0.2, -0.1, 0.0];
        let sum = |w: &[f32]| w.iter().zip(&poly).fold([0.0; 3], |s, (&w, &v)| madd_v3_fl(s, v, w));
        for w in [interp_weights_poly_v3(&poly, co), interp_weights_poly_v2(&flat, [co[0], co[1]])] {
            assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-6);
            assert!(len_v3v3(sum(&w), co) < 1e-6, "{w:?}");
        }
        // On a corner and on a side.
        assert_eq!(interp_weights_poly_v3(&poly, poly[3])[3], 1.0);
        let w = interp_weights_poly_v3(&poly, interp_v3(poly[2], poly[3], 0.25));
        assert!((w[2] - 0.75).abs() < 1e-5 && (w[3] - 0.25).abs() < 1e-5, "{w:?}");
    }
}
