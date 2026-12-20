// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/math_vector_inline.cc and math_vector.cc (v5.3.1):
// the vector functions on plain arrays (`BLI_math_vector_c.hh`). The C++ types are in
// `math_vector_types`.

//! Vector functions on `[f32; 2]`, `[f32; 3]` and `[f32; 4]`, named as the original's C side with
//! the source suffixes dropped (`add_v3_v3v3` is [`add_v3`]). Results are returned instead of
//! written through a pointer. The order of the operations is the original's: the same bits come
//! out.

use crate::Float3;
use crate::math_base::{compare_ff, max_ff, safe_asinf, std_max, std_min};
use std::f32::consts::{FRAC_2_PI, PI};

/// `f` on each pair of components.
#[inline(always)]
pub(crate) fn zip2<T: Copy, U: Copy + Default, R, const N: usize>(
    a: [T; N],
    b: [U; N],
    f: impl Fn(T, U) -> R,
) -> [R; N] {
    let mut b = b.into_iter();
    a.map(|x| f(x, b.next().unwrap_or_default()))
}

/// `f` on each triple of components.
#[inline(always)]
pub(crate) fn zip3<const N: usize>(
    a: [f32; N],
    b: [f32; N],
    c: [f32; N],
    f: impl Fn(f32, f32, f32) -> f32,
) -> [f32; N] {
    let (mut b, mut c) = (b.into_iter(), c.into_iter());
    a.map(|x| f(x, b.next().unwrap_or_default(), c.next().unwrap_or_default()))
}

/// One function per vector size, from one formula on the components.
macro_rules! per_size {
    ($doc:literal, $($name:ident: $n:literal),+; |$a:ident, $b:ident| $f:expr) => { $(
        #[doc = $doc]
        #[inline]
        pub fn $name(a: [f32; $n], b: [f32; $n]) -> [f32; $n] {
            zip2(a, b, |$a: f32, $b: f32| $f)
        }
    )+ };
}

/// As [`per_size`], with one number for all components.
macro_rules! per_size_fl {
    ($doc:literal, $($name:ident: $n:literal),+; |$a:ident, $b:ident, $s:ident| $f:expr) => { $(
        #[doc = $doc]
        #[inline]
        pub fn $name(a: [f32; $n], b: [f32; $n], $s: f32) -> [f32; $n] {
            zip2(a, b, |$a: f32, $b: f32| $f)
        }
    )+ };
    ($doc:literal, $($name:ident: $n:literal),+; |$a:ident, $s:ident| $f:expr) => { $(
        #[doc = $doc]
        #[inline]
        pub fn $name(a: [f32; $n], $s: f32) -> [f32; $n] {
            a.map(|$a| $f)
        }
    )+ };
}

per_size!("`add_v2_v2v2`, `add_v3_v3v3`, `add_v4_v4v4`.", add_v2: 2, add_v3: 3, add_v4: 4; |x, y| x + y);
per_size!("`sub_v2_v2v2`, `sub_v3_v3v3`, `sub_v4_v4v4`.", sub_v2: 2, sub_v3: 3, sub_v4: 4; |x, y| x - y);
per_size!("`mul_v2_v2v2`, `mul_v3_v3v3`.", mul_v2_v2: 2, mul_v3_v3: 3, mul_v4_v4: 4; |x, y| x * y);
per_size_fl!("`mul_v2_v2fl`, `mul_v3_v3fl`, `mul_v4_v4fl`.", mul_v2_fl: 2, mul_v3_fl: 3, mul_v4_fl: 4; |x, f| x * f);
per_size_fl!(
    "`madd_v2_v2v2fl`, `madd_v3_v3v3fl`, `madd_v4_v4fl`: `a + b * f`.",
    madd_v2_fl: 2, madd_v3_fl: 3, madd_v4_fl: 4; |x, y, f| x + y * f
);

/// `madd_v3_v3v3v3`: `a + b * c`.
#[inline]
pub fn madd_v3_v3(a: Float3, b: Float3, c: Float3) -> Float3 {
    zip3(a, b, c, |x, y, z| x + y * z)
}

/// `negate_v2_v2`, `negate_v3_v3`, `negate_v4_v4`.
#[inline]
pub fn negate_vn<const N: usize>(a: [f32; N]) -> [f32; N] {
    a.map(|x| -x)
}

/// `negate_v3_v3`.
#[inline]
pub fn negate_v3(a: Float3) -> Float3 {
    negate_vn(a)
}

/// `invert_v3_safe`: one over each component, zeros kept.
pub fn invert_v3_safe(a: Float3) -> Float3 {
    a.map(|x| if x != 0.0 { 1.0 / x } else { x })
}

/// `dot_v2v2`.
#[inline]
pub fn dot_v2(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

/// `dot_v3v3`.
#[inline]
pub fn dot_v3(a: Float3, b: Float3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `dot_v4v4`.
#[inline]
pub fn dot_v4(a: [f32; 4], b: [f32; 4]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]
}

/// `dot_v3v3v3`: of the directions from `p` to `a` and to `b`.
pub fn dot_v3v3v3(p: Float3, a: Float3, b: Float3) -> f32 {
    let (v1, v2) = (sub_v3(a, p), sub_v3(b, p));
    if is_zero(v1) || is_zero(v2) { 0.0 } else { dot_v3(v1, v2) }
}

/// `cross_v2v2`.
#[inline]
pub fn cross_v2(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[1] - a[1] * b[0]
}

/// `cross_v3_v3v3`.
#[inline]
pub fn cross_v3(a: Float3, b: Float3) -> Float3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// `len_squared_v2`.
#[inline]
pub fn len_squared_v2(a: [f32; 2]) -> f32 {
    dot_v2(a, a)
}

/// `len_squared_v3`.
#[inline]
pub fn len_squared_v3(a: Float3) -> f32 {
    dot_v3(a, a)
}

/// `len_v2`.
#[inline]
pub fn len_v2(a: [f32; 2]) -> f32 {
    dot_v2(a, a).sqrt()
}

/// `len_v3`.
#[inline]
pub fn len_v3(a: Float3) -> f32 {
    dot_v3(a, a).sqrt()
}

/// `len_v4`.
#[inline]
pub fn len_v4(a: [f32; 4]) -> f32 {
    dot_v4(a, a).sqrt()
}

/// `len_v2v2`.
#[inline]
pub fn len_v2v2(a: [f32; 2], b: [f32; 2]) -> f32 {
    len_v2(sub_v2(a, b))
}

/// `len_v3v3`.
#[inline]
pub fn len_v3v3(a: Float3, b: Float3) -> f32 {
    len_v3(sub_v3(b, a))
}

/// `len_squared_v2v2`.
#[inline]
pub fn len_squared_v2v2(a: [f32; 2], b: [f32; 2]) -> f32 {
    len_squared_v2(sub_v2(b, a))
}

/// `len_squared_v3v3`.
#[inline]
pub fn len_squared_v3v3(a: Float3, b: Float3) -> f32 {
    len_squared_v3(sub_v3(b, a))
}

/// `len_squared_v4v4`.
#[inline]
pub fn len_squared_v4v4(a: [f32; 4], b: [f32; 4]) -> f32 {
    let d = sub_v4(b, a);
    dot_v4(d, d)
}

/// `len_manhattan_v2`.
pub fn len_manhattan_v2(a: [f32; 2]) -> f32 {
    a[0].abs() + a[1].abs()
}

/// `len_manhattan_v3`.
pub fn len_manhattan_v3(a: Float3) -> f32 {
    a[0].abs() + a[1].abs() + a[2].abs()
}

/// The squared length under which the original calls a vector zero (`normalize_v3_v3_length`).
pub(crate) const NORMALIZE_LIMIT: f32 = 1.0e-35;

/// `normalize_v2_v2_length`: scaled to `unit_length`, and the length it had. A zero vector stays
/// zero.
#[inline]
pub fn normalize_v2_length(a: [f32; 2], unit_length: f32) -> ([f32; 2], f32) {
    let d = dot_v2(a, a);
    if d > NORMALIZE_LIMIT {
        let d = d.sqrt();
        (mul_v2_fl(a, unit_length / d), d)
    } else {
        ([0.0; 2], 0.0)
    }
}

/// `normalize_v2_v2`.
#[inline]
pub fn normalize_v2(a: [f32; 2]) -> ([f32; 2], f32) {
    normalize_v2_length(a, 1.0)
}

/// `normalize_v3_v3_length`: scaled to `unit_length`, and the length it had. A zero vector stays
/// zero.
#[inline]
pub fn normalize_v3_length(a: Float3, unit_length: f32) -> (Float3, f32) {
    let d = dot_v3(a, a);
    if d > NORMALIZE_LIMIT {
        let d = d.sqrt();
        (mul_v3_fl(a, unit_length / d), d)
    } else {
        ([0.0; 3], 0.0)
    }
}

/// `normalize_v3_v3`: unit length, and the length it had; a zero vector stays zero. The C++ side's
/// `math::normalize` ([`crate::math_vector_types::normalize`]) divides instead, which can differ
/// in the last bit.
#[inline]
pub fn normalize_v3(a: Float3) -> (Float3, f32) {
    normalize_v3_length(a, 1.0)
}

/// `normalize_vn`: the length is summed in double precision, last component first.
pub fn normalize_vn(a: &mut [f32]) -> f32 {
    let d = len_squared_vn(a);
    if d > 1.0e-35 {
        let d = d.sqrt() as f32;
        let f = 1.0 / d;
        a.iter_mut().for_each(|x| *x *= f);
        d
    } else {
        a.fill(0.0);
        0.0
    }
}

/// `len_squared_vn`.
pub fn len_squared_vn(a: &[f32]) -> f64 {
    a.iter().rev().fold(0.0, |d, &x| d + f64::from(x) * f64::from(x))
}

/// `dot_vn_vn`: each product in single precision, summed in double, last first.
pub fn dot_vn_vn(a: &[f32], b: &[f32]) -> f64 {
    let n = a.len().min(b.len());
    let (a, b) = (a.iter().take(n).rev(), b.iter().take(n).rev());
    a.zip(b).fold(0.0, |d, (x, y)| d + f64::from(x * y))
}

/// `normal_short_to_float_v3`.
#[inline]
pub fn normal_short_to_float_v3(n: [i16; 3]) -> Float3 {
    n.map(|x| f32::from(x) * (1.0 / 32767.0))
}

/// `normal_float_to_short_v3`.
#[inline]
pub fn normal_float_to_short_v3(n: Float3) -> [i16; 3] {
    n.map(|x| (x * 32767.0) as i16)
}

/// `is_zero_v2`, `is_zero_v3`, `is_zero_v4`.
#[inline]
pub fn is_zero<const N: usize>(a: [f32; N]) -> bool {
    a.iter().all(|&x| x == 0.0)
}

/// `is_finite_v2`, `is_finite_v3`, `is_finite_v4`.
#[inline]
pub fn is_finite<const N: usize>(a: [f32; N]) -> bool {
    a.iter().all(|x| x.is_finite())
}

/// `compare_v2v2`, `compare_v3v3`, `compare_v4v4`: every component within `limit`.
pub fn compare<const N: usize>(a: [f32; N], b: [f32; N], limit: f32) -> bool {
    a.iter().zip(&b).all(|(&x, &y)| compare_ff(x, y, limit))
}

/// `compare_len_v3v3`: the distance within `limit`.
pub fn compare_len_v3v3(a: Float3, b: Float3, limit: f32) -> bool {
    len_squared_v3(sub_v3(a, b)) <= limit * limit
}

/// `line_point_side_v2`.
#[inline]
pub fn line_point_side_v2(l1: [f32; 2], l2: [f32; 2], pt: [f32; 2]) -> f32 {
    ((l1[0] - pt[0]) * (l2[1] - pt[1])) - ((l2[0] - pt[0]) * (l1[1] - pt[1]))
}

/// `interp_v2_v2v2`, `interp_v3_v3v3`, `interp_v4_v4v4`.
#[inline]
pub fn interp<const N: usize>(a: [f32; N], b: [f32; N], t: f32) -> [f32; N] {
    let s = 1.0 - t;
    zip2(a, b, |x, y| s * x + t * y)
}

/// `interp_v3_v3v3`.
#[inline]
pub fn interp_v3(a: Float3, b: Float3, t: f32) -> Float3 {
    interp(a, b, t)
}

/// `interp_v3_v3v3v3` (and the 2 and 4 component forms): three points with weights `w`.
#[inline]
pub fn interp3<const N: usize>(a: [f32; N], b: [f32; N], c: [f32; N], w: Float3) -> [f32; N] {
    zip3(a, b, c, |x, y, z| x * w[0] + y * w[1] + z * w[2])
}

/// `interp_v3_v3v3v3v3`: four points with weights `w`.
#[inline]
pub fn interp4_v3(v1: Float3, v2: Float3, v3: Float3, v4: Float3, w: [f32; 4]) -> Float3 {
    [
        v1[0] * w[0] + v2[0] * w[1] + v3[0] * w[2] + v4[0] * w[3],
        v1[1] * w[0] + v2[1] * w[1] + v3[1] * w[2] + v4[1] * w[3],
        v1[2] * w[0] + v2[2] * w[1] + v3[2] * w[2] + v4[2] * w[3],
    ]
}

/// `interp_v3_v3v3v3_uv`: the point at `uv` of a triangle.
pub fn interp_v3_v3v3v3_uv(v1: Float3, v2: Float3, v3: Float3, uv: [f32; 2]) -> Float3 {
    zip3(v1, v2, v3, |a, b, c| a + ((b - a) * uv[0]) + ((c - a) * uv[1]))
}

/// `interp_v2_v2v2v2v2_cubic`: a point of a cubic Bézier curve.
pub fn interp_v2_cubic(v1: [f32; 2], v2: [f32; 2], v3: [f32; 2], v4: [f32; 2], u: f32) -> [f32; 2] {
    let (q0, q1, q2) = (interp(v1, v2, u), interp(v2, v3, u), interp(v3, v4, u));
    interp(interp(q0, q1, u), interp(q1, q2, u), u)
}

/// `interp_v3_v3v3_slerp`: `None` when the unit vectors point opposite ways.
pub fn interp_v3_slerp(a: Float3, b: Float3, t: f32) -> Option<Float3> {
    let cosom = dot_v3(a, b);
    if cosom < -1.0 + f32::EPSILON {
        return None;
    }
    let w = crate::math_rotation::interp_dot_slerp(t, cosom);
    Some(zip2(a, b, |x, y| w[0] * x + w[1] * y))
}

/// `interp_v3_v3v3_slerp_safe`: opposite vectors go around through a perpendicular one.
pub fn interp_v3_slerp_safe(a: Float3, b: Float3, t: f32) -> Float3 {
    if let Some(r) = interp_v3_slerp(a, b, t) {
        return r;
    }
    let ortho = normalize_v3(ortho_v3(a)).0;
    if t < 0.5 {
        interp_v3_slerp(a, ortho, t * 2.0).unwrap_or(a)
    } else {
        interp_v3_slerp(ortho, b, (t - 0.5) * 2.0).unwrap_or(b)
    }
}

/// `mid_v2_v2v2`, `mid_v3_v3v3`.
#[inline]
pub fn mid<const N: usize>(a: [f32; N], b: [f32; N]) -> [f32; N] {
    zip2(a, b, |x, y| 0.5 * (x + y))
}

/// `mid_v2_v2v2v2`, `mid_v3_v3v3v3`.
pub fn mid3<const N: usize>(a: [f32; N], b: [f32; N], c: [f32; N]) -> [f32; N] {
    zip3(a, b, c, |x, y, z| (x + y + z) / 3.0)
}

/// `mid_v3_v3v3v3v3`.
pub fn mid_v3_v3v3v3v3(a: Float3, b: Float3, c: Float3, d: Float3) -> Float3 {
    [(a[0] + b[0] + c[0] + d[0]) / 4.0, (a[1] + b[1] + c[1] + d[1]) / 4.0, (a[2] + b[2] + c[2] + d[2]) / 4.0]
}

/// `mid_v3_v3_array`.
pub fn mid_v3_array(v: &[Float3]) -> Float3 {
    let factor = 1.0 / v.len() as f32;
    v.iter().fold([0.0; 3], |r, &p| madd_v3_fl(r, p, factor))
}

/// `mid_v3_v3v3_angle_weighted`.
pub fn mid_v3_angle_weighted(a: Float3, b: Float3) -> Float3 {
    let (r, len) = normalize_v3(add_v3(a, b));
    mul_v3_fl(r, (FRAC_2_PI * 2.0) * (len / 2.0).acos())
}

/// `angle_normalized_v3v3`, `angle_normalized_v2v2`: the angle between unit vectors, accurate for
/// small angles too.
fn angle_normalized<const N: usize>(dot: f32, a: [f32; N], b: [f32; N], len: impl Fn([f32; N]) -> f32) -> f32 {
    if dot >= 0.0 {
        2.0 * safe_asinf(len(zip2(a, b, |x, y| y - x)) / 2.0)
    } else {
        PI - 2.0 * safe_asinf(len(zip2(a, b, |x, y| -y - x)) / 2.0)
    }
}

/// `angle_normalized_v3v3`.
pub fn angle_normalized_v3v3(a: Float3, b: Float3) -> f32 {
    angle_normalized(dot_v3(a, b), a, b, len_v3)
}

/// `angle_normalized_v2v2`.
pub fn angle_normalized_v2v2(a: [f32; 2], b: [f32; 2]) -> f32 {
    angle_normalized(dot_v2(a, b), a, b, len_v2)
}

/// `angle_v3v3`.
pub fn angle_v3v3(a: Float3, b: Float3) -> f32 {
    angle_normalized_v3v3(normalize_v3(a).0, normalize_v3(b).0)
}

/// `angle_v2v2`.
pub fn angle_v2v2(a: [f32; 2], b: [f32; 2]) -> f32 {
    angle_normalized_v2v2(normalize_v2(a).0, normalize_v2(b).0)
}

/// `angle_v3v3v3`: the angle at `b`.
pub fn angle_v3v3v3(a: Float3, b: Float3, c: Float3) -> f32 {
    angle_v3v3(sub_v3(b, a), sub_v3(b, c))
}

/// `angle_v2v2v2`: the angle at `b`.
pub fn angle_v2v2v2(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    angle_v2v2(sub_v2(b, a), sub_v2(b, c))
}

/// `cos_v3v3v3`: the cosine of the angle at `p2`.
pub fn cos_v3v3v3(p1: Float3, p2: Float3, p3: Float3) -> f32 {
    dot_v3(normalize_v3(sub_v3(p2, p1)).0, normalize_v3(sub_v3(p2, p3)).0)
}

/// `cos_v2v2v2`.
pub fn cos_v2v2v2(p1: [f32; 2], p2: [f32; 2], p3: [f32; 2]) -> f32 {
    dot_v2(normalize_v2(sub_v2(p2, p1)).0, normalize_v2(sub_v2(p2, p3)).0)
}

/// `angle_signed_v2v2`: clockwise.
pub fn angle_signed_v2v2(v1: [f32; 2], v2: [f32; 2]) -> f32 {
    let perp_dot = (v1[1] * v2[0]) - (v1[0] * v2[1]);
    perp_dot.atan2(dot_v2(v1, v2))
}

/// `angle_on_axis_v3v3_v3`: the angle seen along a unit axis.
pub fn angle_on_axis_v3v3_v3(v1: Float3, v2: Float3, axis: Float3) -> f32 {
    angle_v3v3(project_plane_normalized_v3(v1, axis), project_plane_normalized_v3(v2, axis))
}

/// `angle_signed_on_axis_v3v3_v3`: in 0..2π.
pub fn angle_signed_on_axis_v3v3_v3(v1: Float3, v2: Float3, axis: Float3) -> f32 {
    let (p1, p2) = (project_plane_normalized_v3(v1, axis), project_plane_normalized_v3(v2, axis));
    let angle = angle_v3v3(p1, p2);
    if dot_v3(cross_v3(p2, p1), axis) < 0.0 { (std::f64::consts::PI * 2.0) as f32 - angle } else { angle }
}

/// `angle_tri_v3`: the three corner angles; they sum to π by construction.
pub fn angle_tri_v3(v1: Float3, v2: Float3, v3: Float3) -> Float3 {
    let ed1 = normalize_v3(sub_v3(v3, v1)).0;
    let ed2 = normalize_v3(sub_v3(v1, v2)).0;
    let ed3 = normalize_v3(sub_v3(v2, v3)).0;
    let a = PI - angle_normalized_v3v3(ed1, ed2);
    let b = PI - angle_normalized_v3v3(ed2, ed3);
    [a, b, PI - (a + b)]
}

/// `angle_quad_v3`.
pub fn angle_quad_v3(v1: Float3, v2: Float3, v3: Float3, v4: Float3) -> [f32; 4] {
    let ed1 = normalize_v3(sub_v3(v4, v1)).0;
    let ed2 = normalize_v3(sub_v3(v1, v2)).0;
    let ed3 = normalize_v3(sub_v3(v2, v3)).0;
    let ed4 = normalize_v3(sub_v3(v3, v4)).0;
    [(ed1, ed2), (ed2, ed3), (ed3, ed4), (ed4, ed1)].map(|(a, b)| PI - angle_normalized_v3v3(a, b))
}

/// `project_v2_v2v2`: `p` on the line through `v_proj` (zero for a zero line).
pub fn project_v2(p: [f32; 2], v_proj: [f32; 2]) -> [f32; 2] {
    if is_zero(v_proj) { [0.0; 2] } else { mul_v2_fl(v_proj, dot_v2(p, v_proj) / dot_v2(v_proj, v_proj)) }
}

/// `project_v3_v3v3`: `p` on the line through `v_proj` (zero for a zero line).
pub fn project_v3(p: Float3, v_proj: Float3) -> Float3 {
    if is_zero(v_proj) { [0.0; 3] } else { mul_v3_fl(v_proj, dot_v3(p, v_proj) / dot_v3(v_proj, v_proj)) }
}

/// `project_v3_v3v3_normalized`.
pub fn project_v3_normalized(p: Float3, v_proj: Float3) -> Float3 {
    mul_v3_fl(v_proj, dot_v3(p, v_proj))
}

/// `project_plane_v3_v3v3`: `p` without its part along `v_plane`.
pub fn project_plane_v3(p: Float3, v_plane: Float3) -> Float3 {
    madd_v3_fl(p, v_plane, -(dot_v3(p, v_plane) / dot_v3(v_plane, v_plane)))
}

/// `project_plane_normalized_v3_v3v3`.
pub fn project_plane_normalized_v3(p: Float3, v_plane: Float3) -> Float3 {
    madd_v3_fl(p, v_plane, -dot_v3(p, v_plane))
}

/// `project_v3_plane`: `p` moved onto the plane through `plane_co`.
pub fn project_v3_plane(p: Float3, plane_no: Float3, plane_co: Float3) -> Float3 {
    madd_v3_fl(p, plane_no, -(dot_v3(sub_v3(p, plane_co), plane_no) / len_squared_v3(plane_no)))
}

/// `bisect_v3_v3v3v3`: the mean direction of the path `a`, `b`, `c`.
pub fn bisect_v3(a: Float3, b: Float3, c: Float3) -> Float3 {
    normalize_v3(add_v3(normalize_v3(sub_v3(b, a)).0, normalize_v3(sub_v3(c, b)).0)).0
}

/// `reflect_v3_v3v3`.
pub fn reflect_v3(v: Float3, normal: Float3) -> Float3 {
    madd_v3_fl(v, normal, -(2.0 * dot_v3(v, normal)))
}

/// `ortho_basis_v3v3_v3`: two unit vectors perpendicular to the unit vector `n`.
pub fn ortho_basis_v3(n: Float3) -> (Float3, Float3) {
    let f = n[0] * n[0] + n[1] * n[1];
    if f > f32::EPSILON {
        let d = 1.0 / f.sqrt();
        let n1 = [n[1] * d, -n[0] * d, 0.0];
        (n1, [-n[2] * n1[1], n[2] * n1[0], n[0] * n1[1] - n[1] * n1[0]])
    } else {
        ([if n[2] < 0.0 { -1.0 } else { 1.0 }, 0.0, 0.0], [0.0, 1.0, 0.0])
    }
}

/// `axis_dominant_v3_single`: the component with the largest magnitude.
#[inline]
pub fn axis_dominant_v3_single(v: Float3) -> usize {
    let [x, y, z] = v.map(f32::abs);
    if x > y {
        if x > z { 0 } else { 2 }
    } else if y > z {
        1
    } else {
        2
    }
}

/// `ortho_v3_v3`: some vector perpendicular to `v` (not unit length).
pub fn ortho_v3(v: Float3) -> Float3 {
    match axis_dominant_v3_single(v) {
        0 => [-v[1] - v[2], v[0], v[0]],
        1 => [v[1], -v[0] - v[2], v[1]],
        _ => [v[2], v[2], -v[0] - v[1]],
    }
}

/// `ortho_v2_v2`.
pub fn ortho_v2(v: [f32; 2]) -> [f32; 2] {
    [-v[1], v[0]]
}

/// `rotate_v2_v2fl`.
pub fn rotate_v2(p: [f32; 2], angle: f32) -> [f32; 2] {
    let (co, si) = (angle.cos(), angle.sin());
    [co * p[0] - si * p[1], si * p[0] + co * p[1]]
}

/// `rotate_normalized_v3_v3v3fl`: around a unit axis.
pub fn rotate_normalized_v3(p: Float3, axis: Float3, angle: f32) -> Float3 {
    let (cos, sin) = (angle.cos(), angle.sin());
    let [x, y, z] = axis;
    [
        ((cos + (1.0 - cos) * x * x) * p[0])
            + (((1.0 - cos) * x * y - z * sin) * p[1])
            + (((1.0 - cos) * x * z + y * sin) * p[2]),
        (((1.0 - cos) * x * y + z * sin) * p[0])
            + ((cos + (1.0 - cos) * y * y) * p[1])
            + (((1.0 - cos) * y * z - x * sin) * p[2]),
        (((1.0 - cos) * x * z - y * sin) * p[0])
            + (((1.0 - cos) * y * z + x * sin) * p[1])
            + ((cos + (1.0 - cos) * z * z) * p[2]),
    ]
}

/// `rotate_v3_v3v3fl`.
pub fn rotate_v3(p: Float3, axis: Float3, angle: f32) -> Float3 {
    rotate_normalized_v3(p, normalize_v3(axis).0, angle)
}

/// `minmax_v2v2_v2`, `minmax_v3v3_v3`, `minmax_v4v4_v4`.
#[inline]
pub fn minmax<const N: usize>(min: &mut [f32; N], max: &mut [f32; N], v: [f32; N]) {
    *min = zip2(*min, v, std_min);
    *max = zip2(*max, v, std_max);
}

/// `dist_ensure_v3_v3fl`: `v1` moved to be exactly `dist` from `v2`.
pub fn dist_ensure_v3(v1: Float3, v2: Float3, dist: f32) -> Float3 {
    if v1 == v2 { v1 } else { madd_v3_fl(v2, normalize_v3(sub_v3(v1, v2)).0, dist) }
}

/// `axis_sort_v3`: the axes from the smallest value to the largest.
pub fn axis_sort_v3(v: Float3) -> [usize; 3] {
    let mut o = [(v[0], 0), (v[1], 1), (v[2], 2)];
    if o[0].0 < o[1].0 {
        if o[2].0 < o[0].0 {
            o.swap(0, 2);
        }
    } else if o[1].0 < o[2].0 {
        o.swap(0, 1);
    } else {
        o.swap(0, 2);
    }
    if o[2].0 < o[1].0 {
        o.swap(1, 2);
    }
    o.map(|(_, i)| i)
}

/// `mul_project_m4_v3_zfac`.
pub fn mul_project_m4_v3_zfac(m: &[[f32; 4]; 4], co: Float3) -> f32 {
    (m[0][3] * co[0]) + (m[1][3] * co[1]) + (m[2][3] * co[2]) + m[3][3]
}

/// `max_fff`.
#[inline]
pub fn max_v3(v: Float3) -> f32 {
    max_ff(max_ff(v[0], v[1]), v[2])
}
