// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/math_rotation_c.cc (v5.3.1): quaternions, euler
// angles in the six rotation orders, axis-angle, dual quaternions and track axes.

//! Rotations. Quaternions are `[w, x, y, z]`, euler angles radians, euler orders the original's
//! `eEulerRotationOrders` (1 = XYZ, 2 = XZY, 3 = YXZ, 4 = YZX, 5 = ZXY, 6 = ZYX).

use crate::math_base::safe_acosf;
use crate::math_vector::{
    angle_normalized_v3v3, cross_v3, dot_v3, dot_v4, len_squared_v3, len_squared_v4v4, len_v3, mul_v4_fl, normalize_v3,
    normalize_v3_length, ortho_v3, zip2,
};
use crate::{Float2x2, Float3, Float3x3, Float4x4};
use std::f32::consts::{FRAC_1_SQRT_2, PI};

/// A quaternion, `[w, x, y, z]`.
pub type Quat = [f32; 4];

/// `unit_qt`.
pub const UNIT_QT: Quat = [1.0, 0.0, 0.0, 0.0];

/// `mul_qt_qtqt`.
#[must_use]
pub fn mul_qt(a: Quat, b: Quat) -> Quat {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] + a[2] * b[0] + a[3] * b[1] - a[1] * b[3],
        a[0] * b[3] + a[3] * b[0] + a[1] * b[2] - a[2] * b[1],
    ]
}

/// `mul_qt_v3`: rotates `r` by the quaternion.
#[must_use]
pub fn mul_qt_v3(q: Quat, r: Float3) -> Float3 {
    let t0 = -q[1] * r[0] - q[2] * r[1] - q[3] * r[2];
    let r = [
        q[0] * r[0] + q[2] * r[2] - q[3] * r[1],
        q[0] * r[1] + q[3] * r[0] - q[1] * r[2],
        q[0] * r[2] + q[1] * r[1] - q[2] * r[0],
    ];
    [
        t0 * -q[1] + r[0] * q[0] - r[1] * q[3] + r[2] * q[2],
        t0 * -q[2] + r[1] * q[0] - r[2] * q[1] + r[0] * q[3],
        t0 * -q[3] + r[2] * q[0] - r[0] * q[2] + r[1] * q[1],
    ]
}

/// `conjugate_qt_qt`, `invert_qt_qt_normalized`.
#[must_use]
pub fn conjugate_qt(q: Quat) -> Quat {
    [q[0], -q[1], -q[2], -q[3]]
}

/// `invert_qt_qt` (a zero quaternion stays).
#[must_use]
pub fn invert_qt(q: Quat) -> Quat {
    let f = dot_v4(q, q);
    if f == 0.0 { q } else { mul_v4_fl(conjugate_qt(q), 1.0 / f) }
}

/// `sub_qt_qtqt`: the rotation from `b` to `a`.
#[must_use]
pub fn sub_qt(a: Quat, b: Quat) -> Quat {
    mul_qt(a, [-b[0], b[1], b[2], b[3]])
}

/// `pow_qt_fl_normalized`: the rotation scaled by `fac`.
#[must_use]
pub fn pow_qt(q: Quat, fac: f32) -> Quat {
    let angle = fac * safe_acosf(q[0]);
    let ([x, y, z], _) = normalize_v3_length([q[1], q[2], q[3]], angle.sin());
    [angle.cos(), x, y, z]
}

/// `normalize_qt_qt`: `[w, x, y, z]` scaled to unit length, and the length it had. A zero
/// quaternion becomes `[0, 1, 0, 0]`, exactly as the original does.
#[must_use]
pub fn normalize_qt_len(q: Quat) -> (Quat, f32) {
    let len = dot_v4(q, q).sqrt();
    if len != 0.0 { (mul_v4_fl(q, 1.0 / len), len) } else { ([0.0, 1.0, 0.0, 0.0], len) }
}

/// [`normalize_qt_len`] without the length.
#[must_use]
pub fn normalize_qt(q: Quat) -> Quat {
    normalize_qt_len(q).0
}

/// `quat_to_compatible_quat`: the same rotation as `a`, on `old`'s side and with its length.
#[must_use]
pub fn quat_to_compatible_quat(a: Quat, old: Quat) -> Quat {
    let (old_unit, len) = normalize_qt_len(old);
    if len <= 1e-4 {
        return a;
    }
    let q = mul_qt(old, rotation_between_quats(old_unit, a));
    let q_negate = q.map(|x| -x);
    if len_squared_v4v4(q_negate, old) < len_squared_v4v4(q, old) { q_negate } else { q }
}

/// `quat_to_mat3`, computed in double precision as the original.
#[must_use]
pub fn quat_to_mat3(q: Quat) -> Float3x3 {
    let [q0, q1, q2, q3] = q.map(|x| std::f64::consts::SQRT_2 * f64::from(x));
    let qda = q0 * q1;
    let qdb = q0 * q2;
    let qdc = q0 * q3;
    let qaa = q1 * q1;
    let qab = q1 * q2;
    let qac = q1 * q3;
    let qbb = q2 * q2;
    let qbc = q2 * q3;
    let qcc = q3 * q3;
    Float3x3([
        [(1.0 - qbb - qcc) as f32, (qdc + qab) as f32, (-qdb + qac) as f32],
        [(-qdc + qab) as f32, (1.0 - qaa - qcc) as f32, (qda + qbc) as f32],
        [(qdb + qac) as f32, (-qda + qbc) as f32, (1.0 - qaa - qbb) as f32],
    ])
}

/// `mat3_normalized_to_quat_fast`: from a rotation matrix (unit axes, not mirrored).
#[must_use]
pub fn mat3_normalized_to_quat_fast(m: &Float3x3) -> Quat {
    let q = quat_of_matrix(m);
    // A matrix that isn't quite a rotation gives a quaternion that isn't quite unit length.
    if f64::from((dot_v4(q, q) - 1.0).abs()) >= f64::from(0.0002f32 * 3.0) { normalize_qt(q) } else { q }
}

/// The quaternion of a rotation matrix, as long as it comes out.
pub(crate) fn quat_of_matrix(m: &Float3x3) -> Quat {
    let m = &m.0;
    // Method after "Converting a Rotation Matrix to a Quaternion" (Mike Day): the largest of the
    // four numbers is computed first, so nothing is divided by a small one.
    let signed = |trace: f32, flip: bool| {
        let s = 2.0 * trace.sqrt();
        if flip { -s } else { s }
    };
    if m[2][2] < 0.0 {
        if m[0][0] > m[1][1] {
            let trace = 1.0 + m[0][0] - m[1][1] - m[2][2];
            let s = signed(trace, m[1][2] < m[2][1]);
            let x = 0.25 * s;
            let s = 1.0 / s;
            let q = [(m[1][2] - m[2][1]) * s, x, (m[0][1] + m[1][0]) * s, (m[2][0] + m[0][2]) * s];
            // Avoids a degenerate result for a matrix that only turns around one axis.
            if trace == 1.0 && q[0] == 0.0 && q[2] == 0.0 && q[3] == 0.0 { [q[0], 1.0, q[2], q[3]] } else { q }
        } else {
            let trace = 1.0 - m[0][0] + m[1][1] - m[2][2];
            let s = signed(trace, m[2][0] < m[0][2]);
            let y = 0.25 * s;
            let s = 1.0 / s;
            let q = [(m[2][0] - m[0][2]) * s, (m[0][1] + m[1][0]) * s, y, (m[1][2] + m[2][1]) * s];
            if trace == 1.0 && q[0] == 0.0 && q[1] == 0.0 && q[3] == 0.0 { [q[0], q[1], 1.0, q[3]] } else { q }
        }
    } else if m[0][0] < -m[1][1] {
        let trace = 1.0 - m[0][0] - m[1][1] + m[2][2];
        let s = signed(trace, m[0][1] < m[1][0]);
        let z = 0.25 * s;
        let s = 1.0 / s;
        let q = [(m[0][1] - m[1][0]) * s, (m[2][0] + m[0][2]) * s, (m[1][2] + m[2][1]) * s, z];
        if trace == 1.0 && q[0] == 0.0 && q[1] == 0.0 && q[2] == 0.0 { [q[0], q[1], q[2], 1.0] } else { q }
    } else {
        // Also the branch a zero matrix takes: it gives a unit quaternion.
        let trace = 1.0 + m[0][0] + m[1][1] + m[2][2];
        let s = signed(trace, false);
        let w = 0.25 * s;
        let s = 1.0 / s;
        let q = [w, (m[1][2] - m[2][1]) * s, (m[2][0] - m[0][2]) * s, (m[0][1] - m[1][0]) * s];
        if trace == 1.0 && q[1] == 0.0 && q[2] == 0.0 && q[3] == 0.0 { [1.0, q[1], q[2], q[3]] } else { q }
    }
}

/// `mat3_normalized_to_quat`: as the fast form, with mirrored and broken matrices handled.
#[must_use]
pub fn mat3_normalized_to_quat(m: &Float3x3) -> Quat {
    let det = m.determinant();
    if !det.is_finite() {
        mat3_normalized_to_quat_fast(&Float3x3::IDENTITY)
    } else if det < 0.0 {
        mat3_normalized_to_quat_fast(&m.negated())
    } else {
        mat3_normalized_to_quat_fast(m)
    }
}

/// `mat3_to_quat`.
#[must_use]
pub fn mat3_to_quat(m: &Float3x3) -> Quat {
    mat3_normalized_to_quat(&m.normalized())
}

/// `mat4_to_quat`.
#[must_use]
pub fn mat4_to_quat(m: &Float4x4) -> Quat {
    mat3_to_quat(&m.to_3x3())
}

/// `rotation_between_vecs_to_mat3` (unit vectors).
#[must_use]
pub fn rotation_between_vecs_to_mat3(v1: Float3, v2: Float3) -> Float3x3 {
    let (axis, angle_sin) = normalize_v3(cross_v3(v1, v2));
    let angle_cos = dot_v3(v1, v2);
    if angle_sin > f32::EPSILON {
        axis_angle_normalized_to_mat3(axis, angle_sin, angle_cos)
    } else if angle_cos > 0.0 {
        Float3x3::IDENTITY
    } else {
        // Opposite: half a turn around any perpendicular axis.
        axis_angle_normalized_to_mat3(normalize_v3(ortho_v3(v1)).0, 0.0, -1.0)
    }
}

/// `rotation_between_vecs_to_quat` (unit vectors).
#[must_use]
pub fn rotation_between_vecs_to_quat(v1: Float3, v2: Float3) -> Quat {
    let (axis, len) = normalize_v3(cross_v3(v1, v2));
    if len > f32::EPSILON {
        axis_angle_normalized_to_quat(axis, angle_normalized_v3v3(v1, v2))
    } else if dot_v3(v1, v2) > 0.0 {
        UNIT_QT
    } else {
        axis_angle_to_quat(ortho_v3(v1), PI)
    }
}

/// `rotation_between_quats_to_quat`.
#[must_use]
pub fn rotation_between_quats(q1: Quat, q2: Quat) -> Quat {
    let t = conjugate_qt(q1);
    mul_qt(mul_v4_fl(t, 1.0 / dot_v4(t, t)), q2)
}

/// The quaternion turning around one main axis (0, 1 or 2), given its half angle's sine, cosine.
fn axis_quat(axis: usize, sin: f32, cos: f32) -> Quat {
    match axis {
        0 => [cos, sin, 0.0, 0.0],
        1 => [cos, 0.0, sin, 0.0],
        _ => [cos, 0.0, 0.0, sin],
    }
}

/// `quat_split_swing_and_twist`: `q = swing * twist`, the twist around `axis` (0, 1 or 2); returns
/// the twist angle, the swing and the twist.
#[must_use]
pub fn quat_split_swing_and_twist(q_in: Quat, axis: usize) -> (f32, Quat, Quat) {
    let q = if q_in[0] < 0.0 { q_in.map(|x| -x) } else { q_in };
    let part = match axis {
        0 => q[1],
        1 => q[2],
        _ => q[3],
    };
    let t = part.atan2(q[0]);
    let (sin, cos) = (t.sin(), t.cos());
    (2.0 * t, mul_qt(q, axis_quat(axis, -sin, cos)), axis_quat(axis, sin, cos))
}

/// `angle_normalized_qt`.
#[must_use]
pub fn angle_normalized_qt(q: Quat) -> f32 {
    2.0 * safe_acosf(q[0])
}

/// `angle_qt`.
#[must_use]
pub fn angle_qt(q: Quat) -> f32 {
    angle_normalized_qt(normalize_qt(q))
}

/// `angle_normalized_qtqt`.
#[must_use]
pub fn angle_normalized_qtqt(q1: Quat, q2: Quat) -> f32 {
    angle_normalized_qt(rotation_between_quats(q1, q2))
}

/// `angle_qtqt`.
#[must_use]
pub fn angle_qtqt(q1: Quat, q2: Quat) -> f32 {
    angle_normalized_qtqt(normalize_qt(q1), normalize_qt(q2))
}

/// `angle_signed_normalized_qt`.
#[must_use]
pub fn angle_signed_normalized_qt(q: Quat) -> f32 {
    if q[0] >= 0.0 { 2.0 * safe_acosf(q[0]) } else { -2.0 * safe_acosf(-q[0]) }
}

/// `angle_signed_qtqt`.
#[must_use]
pub fn angle_signed_qtqt(q1: Quat, q2: Quat) -> f32 {
    if dot_v4(q1, q2) >= 0.0 { angle_qtqt(q1, q2) } else { -angle_qtqt(q1, q2.map(|x| -x)) }
}

/// `vec_to_quat`: a rotation that points `axis` (0..2 for X, Y, Z; 3..5 for -X, -Y, -Z) along
/// `vec`, with `upflag` (0..2) kept up.
#[must_use]
pub fn vec_to_quat(vec: Float3, axis: i16, upflag: i16) -> Quat {
    const EPS: f32 = 1e-4;
    let len = len_v3(vec);
    if len == 0.0 {
        return UNIT_QT;
    }
    let (t, axis) = if axis > 2 { (vec, axis - 3) } else { (vec.map(|x| -x), axis) };
    // The axis the tracking axis turns around to get to the vector.
    let (nor, co) = match axis {
        0 => ([0.0, if t[1].abs() + t[2].abs() < EPS { 1.0 } else { -t[2] }, t[1]], t[0]),
        1 => ([t[2], 0.0, if t[0].abs() + t[2].abs() < EPS { 1.0 } else { -t[0] }], t[1]),
        _ => ([if t[0].abs() + t[1].abs() < EPS { 1.0 } else { -t[1] }, t[0], 0.0], t[2]),
    };
    let q = axis_angle_normalized_to_quat(normalize_v3(nor).0, safe_acosf(co / len));
    if axis == upflag {
        return q;
    }
    let fp = quat_to_mat3(q).0[2];
    let angle = match (axis, upflag) {
        (0, 1) => 0.5 * fp[2].atan2(fp[1]),
        (0, _) => -0.5 * fp[1].atan2(fp[2]),
        (1, 0) => -0.5 * fp[2].atan2(fp[0]),
        (1, _) => 0.5 * fp[0].atan2(fp[2]),
        (_, 0) => 0.5 * (-fp[1]).atan2(-fp[0]),
        _ => -0.5 * (-fp[0]).atan2(-fp[1]),
    };
    let si = angle.sin() / len;
    mul_qt([angle.cos(), t[0] * si, t[1] * si, t[2] * si], q)
}

/// `interp_dot_slerp`: the two weights of a spherical interpolation, from the cosine between the
/// ends.
#[must_use]
pub fn interp_dot_slerp(t: f32, cosom: f32) -> [f32; 2] {
    if cosom.abs() < 1.0 - 1e-4 {
        let omega = cosom.acos();
        let sinom = omega.sin();
        [((1.0 - t) * omega).sin() / sinom, (t * omega).sin() / sinom]
    } else {
        [1.0 - t, t]
    }
}

/// `interp_qt_qtqt`: spherical interpolation the short way around.
#[must_use]
pub fn interp_qt(a: Quat, b: Quat, t: f32) -> Quat {
    let cosom = dot_v4(a, b);
    let (quat, cosom) = if cosom < 0.0 { (a.map(|x| -x), -cosom) } else { (a, cosom) };
    let w = interp_dot_slerp(t, cosom);
    zip2(quat, b, |x: f32, y: f32| w[0] * x + w[1] * y)
}

/// `add_qt_qtqt`: `a + b * t`.
#[must_use]
pub fn add_qt(a: Quat, b: Quat, t: f32) -> Quat {
    zip2(a, b, |x: f32, y: f32| x + t * y)
}

/// `tri_to_quat_ex`: the rotation of a triangle with normal `no_orig` whose first edge is `v2 - v1`.
#[must_use]
pub fn tri_to_quat_ex(v1: Float3, v2: Float3, no_orig: Float3) -> Quat {
    // The rotation that moves the normal to Z.
    let (mut n, _) = normalize_v3([no_orig[1], -no_orig[0], 0.0]);
    if n[0] == 0.0 && n[1] == 0.0 {
        n[0] = 1.0;
    }
    let angle = -0.5 * safe_acosf(no_orig[2]);
    let (co, si) = (angle.cos(), angle.sin());
    let q1 = [co, n[0] * si, n[1] * si, 0.0];
    // Then the one that brings the first edge to X.
    let imat = quat_to_mat3(q1).inverted().unwrap_or_default();
    let vec = imat.mul_v3([v2[0] - v1[0], v2[1] - v1[1], v2[2] - v1[2]]);
    let (vec, _) = normalize_v3([vec[0], vec[1], 0.0]);
    let angle = 0.5 * vec[1].atan2(vec[0]);
    mul_qt(q1, [angle.cos(), 0.0, 0.0, angle.sin()])
}

/// `tri_to_quat`: the rotation of a triangle.
#[must_use]
pub fn tri_to_quat(a: Float3, b: Float3, c: Float3) -> Quat {
    tri_to_quat_ex(a, b, crate::math_geom::normal_tri_v3(a, b, c))
}

/// `sin_cos_from_fraction`: of `numerator / denominator` of a full turn, exactly symmetrical in
/// the eight octants.
#[must_use]
pub fn sin_cos_from_fraction(numerator: i32, denominator: i32) -> (f32, f32) {
    if denominator <= 0 {
        return (0.0, 1.0);
    }
    let mut numerator = numerator.saturating_mul(8);
    let octant = numerator / denominator;
    let denominator = denominator.saturating_mul(8);
    let (mut cos_sign, mut swap) = (1.0, false);
    match octant {
        1 | 2 => {
            numerator = (denominator / 4) - numerator;
            swap = true;
        }
        3 | 4 => {
            numerator = (denominator / 2) - numerator;
            cos_sign = -1.0;
        }
        5 | 6 => {
            numerator -= denominator * 3 / 4;
            swap = true;
            cos_sign = -1.0;
        }
        7 => numerator -= denominator,
        _ => {}
    }
    let angle = (2.0 * std::f64::consts::PI) as f32 * (numerator as f32 / denominator as f32);
    let (sin, cos) = (angle.sin(), angle.cos() * cos_sign);
    if swap { (cos, sin) } else { (sin, cos) }
}

/// `axis_angle_normalized_to_quat`.
#[must_use]
pub fn axis_angle_normalized_to_quat(axis: Float3, angle: f32) -> Quat {
    let phi = 0.5 * angle;
    let si = phi.sin();
    [phi.cos(), axis[0] * si, axis[1] * si, axis[2] * si]
}

/// `axis_angle_to_quat`: no rotation for a zero axis.
#[must_use]
pub fn axis_angle_to_quat(axis: Float3, angle: f32) -> Quat {
    let (nor, len) = normalize_v3(axis);
    if len != 0.0 { axis_angle_normalized_to_quat(nor, angle) } else { UNIT_QT }
}

/// `quat_to_axis_angle` (a unit quaternion): the angle is 0..2π.
#[must_use]
pub fn quat_to_axis_angle(q: Quat) -> (Float3, f32) {
    let ha = q[0].acos();
    let si = ha.sin();
    let si = if si.abs() < 0.0005 { 1.0 } else { si };
    let mut axis = [q[1] / si, q[2] / si, q[3] / si];
    if axis == [0.0; 3] {
        axis[1] = 1.0;
    }
    (axis, ha * 2.0)
}

/// `axis_angle_to_eulO`.
#[must_use]
pub fn axis_angle_to_eulo(order: i32, axis: Float3, angle: f32) -> Float3 {
    quat_to_eulo(order, axis_angle_to_quat(axis, angle))
}

/// `eulO_to_axis_angle`.
#[must_use]
pub fn eulo_to_axis_angle(eul: Float3, order: i32) -> (Float3, f32) {
    quat_to_axis_angle(eulo_to_quat(eul, order))
}

/// `axis_angle_to_mat3`: a zero axis gives the identity.
#[must_use]
pub fn axis_angle_to_mat3(axis: Float3, angle: f32) -> Float3x3 {
    let (nor, len) = normalize_v3(axis);
    if len == 0.0 {
        return Float3x3::IDENTITY;
    }
    axis_angle_normalized_to_mat3(nor, angle.sin(), angle.cos())
}

/// `axis_angle_normalized_to_mat3_ex`.
#[must_use]
pub fn axis_angle_normalized_to_mat3(axis: Float3, angle_sin: f32, angle_cos: f32) -> Float3x3 {
    let ico = 1.0 - angle_cos;
    let nsi = [axis[0] * angle_sin, axis[1] * angle_sin, axis[2] * angle_sin];
    let n_00 = (axis[0] * axis[0]) * ico;
    let n_01 = (axis[0] * axis[1]) * ico;
    let n_11 = (axis[1] * axis[1]) * ico;
    let n_02 = (axis[0] * axis[2]) * ico;
    let n_12 = (axis[1] * axis[2]) * ico;
    let n_22 = (axis[2] * axis[2]) * ico;
    Float3x3([
        [n_00 + angle_cos, n_01 + nsi[2], n_02 - nsi[1]],
        [n_01 - nsi[2], n_11 + angle_cos, n_12 + nsi[0]],
        [n_02 + nsi[1], n_12 - nsi[0], n_22 + angle_cos],
    ])
}

/// `mat3_to_axis_angle`.
#[must_use]
pub fn mat3_to_axis_angle(m: &Float3x3) -> (Float3, f32) {
    quat_to_axis_angle(mat3_to_quat(m))
}

/// `axis_angle_to_mat4_single` for one of `'X'`, `'Y'`, `'Z'`.
#[must_use]
pub fn axis_angle_single_to_mat3(axis: char, angle: f32) -> Float3x3 {
    let (s, c) = (angle.sin(), angle.cos());
    match axis {
        'X' => Float3x3([[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]]),
        'Y' => Float3x3([[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]]),
        _ => Float3x3([[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]]),
    }
}

/// `angle_to_mat2`.
#[must_use]
pub fn angle_to_mat2(angle: f32) -> Float2x2 {
    let (s, c) = (angle.sin(), angle.cos());
    [[c, s], [-s, c]]
}

/// `quat_to_expmap`: the rotation axis scaled by the angle.
#[must_use]
pub fn quat_to_expmap(q: Quat) -> Float3 {
    let (axis, angle) = quat_to_axis_angle(normalize_qt(q));
    axis.map(|x| x * angle)
}

/// `expmap_to_quat`.
#[must_use]
pub fn expmap_to_quat(expmap: Float3) -> Quat {
    let (axis, angle) = normalize_v3(expmap);
    if angle != 0.0 { axis_angle_normalized_to_quat(axis, angle_wrap_rad(angle)) } else { UNIT_QT }
}

/// `RotOrderInfo`: the axes in order, and whether the order is an odd permutation.
#[derive(Clone, Copy)]
struct RotOrder {
    axis: [usize; 3],
    parity: bool,
}

/// `get_rotation_order_info`.
fn rot_order(order: i32) -> RotOrder {
    let (axis, parity) = match order {
        i32::MIN..=1 => ([0, 1, 2], false), // XYZ
        2 => ([0, 2, 1], true),             // XZY
        3 => ([1, 0, 2], true),             // YXZ
        4 => ([1, 2, 0], false),            // YZX
        5 => ([2, 0, 1], false),            // ZXY
        _ => ([2, 1, 0], true),             // ZYX
    };
    RotOrder { axis, parity }
}

impl RotOrder {
    /// The components of `v` in this order's `i, j, k`.
    fn pick<T: Copy + Default>(&self, v: [T; 3]) -> [T; 3] {
        self.axis.map(|a| v.get(a).copied().unwrap_or_default())
    }

    /// Puts components in order `i, j, k` back to `x, y, z`.
    fn put<T: Copy + Default>(&self, v: [T; 3]) -> [T; 3] {
        let mut r = [T::default(); 3];
        for (a, x) in self.axis.into_iter().zip(v) {
            if let Some(r) = r.get_mut(a) {
                *r = x;
            }
        }
        r
    }

    /// The matrix with rows and columns in order `i, j, k`.
    fn pick_mat(&self, m: &Float3x3) -> [[f32; 3]; 3] {
        self.pick(m.0.map(|c| self.pick(c)))
    }
}

/// `eulO_to_quat`.
#[must_use]
pub fn eulo_to_quat(e: Float3, order: i32) -> Quat {
    let r = rot_order(order);
    let [ei, ej, ek] = r.pick(e).map(f64::from);
    let (ti, tj, th) = (ei * 0.5, ej * if r.parity { -0.5 } else { 0.5 }, ek * 0.5);
    let (ci, cj, ch) = (ti.cos(), tj.cos(), th.cos());
    let (si, sj, sh) = (ti.sin(), tj.sin(), th.sin());
    let (cc, cs, sc, ss) = (ci * ch, ci * sh, si * ch, si * sh);
    let a = [cj * sc - sj * cs, cj * ss + sj * cc, cj * cs - sj * sc].map(|x| x as f32);
    let [x, y, z] = r.put(if r.parity { [a[0], -a[1], a[2]] } else { a });
    [(cj * cc + sj * ss) as f32, x, y, z]
}

/// `quat_to_eulO`.
#[must_use]
pub fn quat_to_eulo(order: i32, q: Quat) -> Float3 {
    mat3_normalized_to_eulo(order, &quat_to_mat3(q))
}

/// `eulO_to_mat3`: euler angles in the given order (1..=6; anything else is read as the nearest of
/// them, like the original).
#[must_use]
pub fn eulo_to_mat3(e: Float3, order: i32) -> Float3x3 {
    let r = rot_order(order);
    let [ti, tj, th] = r.pick(e).map(|x| f64::from(if r.parity { -x } else { x }));
    let (ci, cj, ch) = (ti.cos(), tj.cos(), th.cos());
    let (si, sj, sh) = (ti.sin(), tj.sin(), th.sin());
    let (cc, cs, sc, ss) = (ci * ch, ci * sh, si * ch, si * sh);
    let m = [[cj * ch, cj * sh, -sj], [sj * sc - cs, sj * ss + cc, cj * si], [sj * cc + ss, sj * cs - sc, cj * ci]];
    Float3x3(r.put(m.map(|c| r.put(c.map(|x| x as f32)))))
}

/// `EULER_HYPOT_EPSILON`: closer to the poles than this, the first angle is taken as zero.
const EULER_HYPOT_EPSILON: f32 = 0.000_037_5;

/// `mat3_normalized_to_eulo2`: the two sets of angles of a rotation.
fn mat3_normalized_to_eulo2(m: &Float3x3, order: i32) -> (Float3, Float3) {
    let r = rot_order(order);
    let m = r.pick_mat(m);
    let cy = m[0][0].hypot(m[0][1]);
    let (eul1, eul2) = if cy > EULER_HYPOT_EPSILON {
        (
            [m[1][2].atan2(m[2][2]), (-m[0][2]).atan2(cy), m[0][1].atan2(m[0][0])],
            [(-m[1][2]).atan2(-m[2][2]), (-m[0][2]).atan2(-cy), (-m[0][1]).atan2(-m[0][0])],
        )
    } else {
        let e = [(-m[2][1]).atan2(m[1][1]), (-m[0][2]).atan2(cy), 0.0];
        (e, e)
    };
    let done = |e: Float3| r.put(if r.parity { e.map(|x| -x) } else { e });
    (done(eul1), done(eul2))
}

/// The set of angles with the smaller sum of magnitudes; the first when they are equal.
fn smaller(eul1: Float3, eul2: Float3, from: Float3) -> Float3 {
    let d = |e: Float3| (e[0] - from[0]).abs() + (e[1] - from[1]).abs() + (e[2] - from[2]).abs();
    if d(eul1) > d(eul2) { eul2 } else { eul1 }
}

/// `mat3_normalized_to_eulO`.
#[must_use]
pub fn mat3_normalized_to_eulo(order: i32, m: &Float3x3) -> Float3 {
    let (a, b) = mat3_normalized_to_eulo2(m, order);
    smaller(a, b, [0.0; 3])
}

/// `mat3_to_eulO`.
#[must_use]
pub fn mat3_to_eulo(order: i32, m: &Float3x3) -> Float3 {
    mat3_normalized_to_eulo(order, &m.normalized())
}

/// `mat4_to_eulO`.
#[must_use]
pub fn mat4_to_eulo(order: i32, m: &Float4x4) -> Float3 {
    mat3_to_eulo(order, &m.to_3x3())
}

/// `eul_to_quat`: XYZ, in single precision (unlike [`eulo_to_quat`]).
#[must_use]
pub fn eul_to_quat(eul: Float3) -> Quat {
    let [ti, tj, th] = eul.map(|x| x * 0.5);
    let (ci, cj, ch) = (ti.cos(), tj.cos(), th.cos());
    let (si, sj, sh) = (ti.sin(), tj.sin(), th.sin());
    let (cc, cs, sc, ss) = (ci * ch, ci * sh, si * ch, si * sh);
    [cj * cc + sj * ss, cj * sc - sj * cs, cj * ss + sj * cc, cj * cs - sj * sc]
}

/// `compatible_eul`: the same rotation, each angle within half a turn of `oldrot`'s.
#[must_use]
pub fn compatible_eul(eul: Float3, oldrot: Float3) -> Float3 {
    const PI_X2: f32 = 2.0 * PI;
    // Whole turns off.
    let eul = zip2(eul, oldrot, |e: f32, old: f32| {
        let d = e - old;
        if d > PI {
            e - ((d / PI_X2) + 0.5).floor() * PI_X2
        } else if d < -PI {
            e + ((-d / PI_X2) + 0.5).floor() * PI_X2
        } else {
            e
        }
    });
    let deul = zip2(eul, oldrot, |e: f32, old: f32| e - old);
    let big = |d: f32| f64::from(d.abs()) > std::f64::consts::PI;
    let small = |d: f32| f64::from(d.abs()) < std::f64::consts::FRAC_PI_2;
    let turn = |e: f32, d: f32, others: bool| {
        if big(d) && others { if d > 0.0 { e - PI_X2 } else { e + PI_X2 } } else { e }
    };
    // Is one axis half a turn off while the others are close? Then a full turn is taken off it.
    let [dx, dy, dz] = deul;
    [
        turn(eul[0], dx, small(dy) && small(dz)),
        turn(eul[1], dy, small(dz) && small(dx)),
        turn(eul[2], dz, small(dx) && small(dy)),
    ]
}

/// `mat3_normalized_to_compatible_eulO`: the angles closest to `oldrot`.
#[must_use]
pub fn mat3_normalized_to_compatible_eulo(oldrot: Float3, order: i32, m: &Float3x3) -> Float3 {
    let (a, b) = mat3_normalized_to_eulo2(m, order);
    smaller(compatible_eul(a, oldrot), compatible_eul(b, oldrot), oldrot)
}

/// `mat3_to_compatible_eulO`.
#[must_use]
pub fn mat3_to_compatible_eulo(oldrot: Float3, order: i32, m: &Float3x3) -> Float3 {
    mat3_normalized_to_compatible_eulo(oldrot, order, &m.normalized())
}

/// `quat_to_compatible_eulO`.
#[must_use]
pub fn quat_to_compatible_eulo(oldrot: Float3, order: i32, q: Quat) -> Float3 {
    mat3_normalized_to_compatible_eulo(oldrot, order, &quat_to_mat3(q))
}

/// `rotate_eulO`: turned around its own `axis`.
#[must_use]
pub fn rotate_eulo(beul: Float3, order: i32, axis: char, angle: f32) -> Float3 {
    let eul = match axis {
        'X' => [angle, 0.0, 0.0],
        'Y' => [0.0, angle, 0.0],
        _ => [0.0, 0.0, angle],
    };
    mat3_to_eulo(order, &eulo_to_mat3(beul, order).mul(&eulo_to_mat3(eul, order)))
}

/// `eulO_to_gimbal_axis`: the three axes each angle turns around.
#[must_use]
pub fn eulo_to_gimbal_axis(eul: Float3, order: i32) -> Float3x3 {
    let r = rot_order(order);
    let first = r.pick(eulo_to_mat3(eul, order).0)[0];
    let [_, ej, ek] = r.pick(eul);
    let second = r.pick(eulo_to_mat3(r.put([0.0, ej, ek]), order).0)[1];
    Float3x3(r.put([first, second, r.put([0.0, 0.0, 1.0])]))
}

/// `add_eul_euleul`.
#[must_use]
pub fn add_eul(a: Float3, b: Float3, order: i32) -> Float3 {
    quat_to_eulo(order, mul_qt(eulo_to_quat(b, order), eulo_to_quat(a, order)))
}

/// `sub_eul_euleul`.
#[must_use]
pub fn sub_eul(a: Float3, b: Float3, order: i32) -> Float3 {
    quat_to_eulo(order, mul_qt(conjugate_qt(eulo_to_quat(b, order)), eulo_to_quat(a, order)))
}

/// `DualQuat`: a rigid transform as two quaternions, with a scale matrix apart.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DualQuat {
    pub quat: Quat,
    pub trans: Quat,
    pub scale: [[f32; 4]; 4],
    pub scale_weight: f32,
}

/// `mat4_to_dquat`: the deformation `mat` of something at rest at `basemat`.
#[must_use]
pub fn mat4_to_dquat(basemat: &Float4x4, mat: &Float4x4) -> DualQuat {
    let mut dq = DualQuat::default();
    let base_rs = mat.mul(basemat);
    let dscale = base_rs.to_size().map(|s| s - 1.0);
    let limit = 1e-4f32 * 1e-4f32;
    let r = if !mat.to_3x3().is_orthonormal() || mat.determinant() < 0.0 || len_squared_v3(dscale) > limit {
        // Scale (and shear) in the bone's own space is split off.
        let basequat = mat4_to_quat(&base_rs.orthogonalized(1));
        let base_r = quat_to_mat3(basequat).to_4x4().with_location(base_rs.location());
        let baseinv = basemat.inverted().unwrap_or(Float4x4::ZERO);
        let r = base_r.mul(&baseinv);
        let s = base_r.inverted().unwrap_or(Float4x4::ZERO).mul(&base_rs);
        dq.scale = basemat.mul(&s).mul(&baseinv).0;
        dq.scale_weight = 1.0;
        r
    } else {
        *mat
    };
    dq.quat = mat4_to_quat(&r);
    let (t, q) = (r.location(), dq.quat);
    dq.trans = [
        -0.5 * (t[0] * q[1] + t[1] * q[2] + t[2] * q[3]),
        0.5 * (t[0] * q[0] + t[1] * q[3] - t[2] * q[2]),
        0.5 * (-t[0] * q[3] + t[1] * q[0] + t[2] * q[1]),
        0.5 * (t[0] * q[2] - t[1] * q[1] + t[2] * q[0]),
    ];
    dq
}

impl DualQuat {
    /// `dquat_to_mat4`.
    #[must_use]
    pub fn to_mat4(&self) -> Float4x4 {
        let len = dot_v4(self.quat, self.quat).sqrt();
        let len = if len != 0.0 { 1.0 / len } else { len };
        let q0 = mul_v4_fl(self.quat, len);
        let t = self.trans;
        let m = quat_to_mat3(q0).to_4x4().with_location([
            2.0 * (-t[0] * q0[1] + t[1] * q0[0] - t[2] * q0[3] + t[3] * q0[2]) * len,
            2.0 * (-t[0] * q0[2] + t[1] * q0[3] + t[2] * q0[0] - t[3] * q0[1]) * len,
            2.0 * (-t[0] * q0[3] - t[1] * q0[2] + t[2] * q0[1] + t[3] * q0[0]) * len,
        ]);
        if self.scale_weight != 0.0 { m.mul(&Float4x4(self.scale)) } else { m }
    }

    /// `add_weighted_dq_dq`.
    pub fn add_weighted(&mut self, dq: &Self, weight: f32) {
        // Quaternions on opposite sides would cancel out.
        let flipped = dot_v4(dq.quat, self.quat) < 0.0;
        let w = if flipped { -weight } else { weight };
        self.quat = zip2(self.quat, dq.quat, |s: f32, q: f32| s + w * q);
        self.trans = zip2(self.trans, dq.trans, |s: f32, q: f32| s + w * q);
        if dq.scale_weight != 0.0 {
            // The scale matrix is added unflipped.
            self.scale = Float4x4(self.scale).add(&Float4x4(dq.scale).mul_fl(weight)).0;
            self.scale_weight += weight;
        }
    }

    /// `add_weighted_dq_dq_pivot`: the scale applied around `pivot`.
    pub fn add_weighted_pivot(&mut self, dq: &Self, pivot: Float3, weight: f32, compute_scale_matrix: bool) {
        if dq.scale_weight == 0.0 {
            self.add_weighted(dq, weight);
            return;
        }
        let mut mdq = *dq;
        let p = Float4x4(mdq.scale).transform_point(pivot);
        let dst = [p[0] - pivot[0], p[1] - pivot[1], p[2] - pivot[2]];
        let q = mdq.quat;
        mdq.trans = [
            mdq.trans[0] - 0.5 * (q[1] * dst[0] + q[2] * dst[1] + q[3] * dst[2]),
            mdq.trans[1] + 0.5 * (q[0] * dst[0] + q[2] * dst[2] - q[3] * dst[1]),
            mdq.trans[2] + 0.5 * (q[0] * dst[1] + q[3] * dst[0] - q[1] * dst[2]),
            mdq.trans[3] + 0.5 * (q[0] * dst[2] + q[1] * dst[1] - q[2] * dst[0]),
        ];
        if compute_scale_matrix {
            let c = mdq.scale[3];
            mdq.scale[3] = [c[0] - dst[0], c[1] - dst[1], c[2] - dst[2], c[3]];
        } else {
            mdq.scale_weight = 0.0;
        }
        self.add_weighted(&mdq, weight);
    }

    /// `normalize_dq`.
    pub fn normalize(&mut self, totweight: f32) {
        let scale = 1.0 / totweight;
        self.quat = mul_v4_fl(self.quat, scale);
        self.trans = mul_v4_fl(self.trans, scale);
        if self.scale_weight != 0.0 {
            // Parts without a scale count as the identity.
            let add = totweight - self.scale_weight;
            if add != 0.0 {
                self.scale[0][0] += add;
                self.scale[1][1] += add;
                self.scale[2][2] += add;
                self.scale[3][3] += add;
            }
            self.scale = Float4x4(self.scale).mul_fl(scale).0;
            self.scale_weight = 1.0;
        }
    }

    /// `mul_v3m3_dq`: the moved point, and the 3x3 matrix of the move.
    #[must_use]
    pub fn transform_point(&self, r: Float3) -> (Float3, Float3x3) {
        let [w, x, y, z] = self.quat;
        let [t0, t1, t2, t3] = self.trans;
        let m = Float3x3([
            [w * w + x * x - y * y - z * z, 2.0 * (x * y + w * z), 2.0 * (x * z - w * y)],
            [2.0 * (x * y - w * z), w * w + y * y - x * x - z * z, 2.0 * (y * z + w * x)],
            [2.0 * (x * z + w * y), 2.0 * (y * z - w * x), w * w + z * z - x * x - y * y],
        ]);
        let len2 = dot_v4(self.quat, self.quat);
        let len2 = if len2 > 0.0 { 1.0 / len2 } else { len2 };
        let t = [
            2.0 * (-t0 * x + w * t1 - t2 * z + y * t3),
            2.0 * (-t0 * y + t1 * z - x * t3 + w * t2),
            2.0 * (-t0 * z + x * t2 + w * t3 - t1 * y),
        ];
        let scale = Float4x4(self.scale);
        let scaled = self.scale_weight != 0.0;
        let r = m.mul_v3(if scaled { scale.transform_point(r) } else { r });
        let mat = if scaled { m.mul(&scale.to_3x3()) } else { m };
        (zip2(r, t, |r: f32, t: f32| (r + t) * len2), mat.mul_fl(len2))
    }
}

/// `quat_apply_track`: turns a tracking rotation so that `axis` (0..5) points along it, with
/// `upflag` (0..2) up.
#[must_use]
pub fn quat_apply_track(quat: Quat, axis: i16, upflag: i16) -> Quat {
    const S: f32 = FRAC_1_SQRT_2;
    let track = match axis {
        0 => [S, 0.0, -S, 0.0],
        1 => [0.5, 0.5, 0.5, 0.5],
        2 => [S, 0.0, 0.0, S],
        3 => [S, 0.0, S, 0.0],
        4 => [0.5, -0.5, -0.5, 0.5],
        _ => [0.0, S, S, 0.0],
    };
    let quat = mul_qt(quat, track);
    let axis = if axis > 2 { axis - 3 } else { axis };
    if upflag == (2 - axis) >> 1 {
        return quat;
    }
    mul_qt(quat, axis_quat(usize::try_from(axis).unwrap_or(0), if axis == 1 { S } else { -S }, S))
}

/// `vec_apply_track`.
#[must_use]
pub fn vec_apply_track(v: Float3, axis: i16) -> Float3 {
    match axis {
        0 | 3 => [v[0], v[2], -v[1]],
        4 => [-v[2], v[1], v[0]],
        5 => [-v[0], -v[1], v[2]],
        _ => v,
    }
}

/// `focallength_to_fov`.
#[must_use]
pub fn focallength_to_fov(focal_length: f32, sensor: f32) -> f32 {
    2.0 * ((sensor / 2.0) / focal_length).atan()
}

/// `fov_to_focallength`.
#[must_use]
pub fn fov_to_focallength(hfov: f32, sensor: f32) -> f32 {
    (sensor / 2.0) / (hfov * 0.5).tan()
}

/// `mod_inline`.
fn mod_inline(a: f32, b: f32) -> f32 {
    a - (b * (a / b).floor())
}

/// `angle_wrap_rad`: to -π..π.
#[must_use]
pub fn angle_wrap_rad(angle: f32) -> f32 {
    mod_inline(angle + PI, PI * 2.0) - PI
}

/// `angle_wrap_deg`.
#[must_use]
pub fn angle_wrap_deg(angle: f32) -> f32 {
    mod_inline(angle + 180.0, 360.0) - 180.0
}

/// `angle_compat_rad`: the turn of `angle` closest to `angle_compat`.
#[must_use]
pub fn angle_compat_rad(angle: f32, angle_compat: f32) -> f32 {
    angle_compat + angle_wrap_rad(angle - angle_compat)
}

/// `mat3_from_axis_conversion`: from a file's forward and up axes (0..5 for X, Y, Z, -X, -Y, -Z)
/// to ours. `None` (leave things alone) when they are the same or don't make sense. The original
/// looks the matrix up in a table of the 23 possible ones; here it is computed.
#[must_use]
pub fn mat3_from_axis_conversion(src_forward: i32, src_up: i32, dst_forward: i32, dst_up: i32) -> Option<Float3x3> {
    let axis = |a: i32| -> Option<Float3> {
        let s = if (0..3).contains(&a) { 1.0 } else { -1.0 };
        match a {
            0 | 3 => Some([s, 0.0, 0.0]),
            1 | 4 => Some([0.0, s, 0.0]),
            2 | 5 => Some([0.0, 0.0, s]),
            _ => None,
        }
    };
    if src_forward == dst_forward && src_up == dst_up {
        return None;
    }
    let frame = |forward: i32, up: i32| -> Option<Float3x3> {
        let (f, u) = (axis(forward)?, axis(up)?);
        if dot_v3(f, u) != 0.0 { None } else { Some(Float3x3([f, u, cross_v3(f, u)])) }
    };
    let (src, dst) = (frame(src_forward, src_up)?, frame(dst_forward, dst_up)?);
    // Whole numbers throughout; adding zero turns minus zeros into zeros.
    Some(Float3x3(src.mul(&dst.transposed()).0.map(|c| c.map(|x| x + 0.0))))
}

/// `mat3_from_axis_conversion_single`.
#[must_use]
pub fn mat3_from_axis_conversion_single(src_axis: i32, dst_axis: i32) -> Option<Float3x3> {
    if src_axis == dst_axis {
        return None;
    }
    let src_next = (src_axis + 1) % 3;
    let dst_next = (dst_axis + 1) % 3 + if (src_axis < 3) == (dst_axis < 3) { 0 } else { 3 };
    mat3_from_axis_conversion(src_axis, src_next, dst_axis, dst_next)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Float3x3, b: Float3x3) -> bool {
        a.0.iter().flatten().zip(b.0.iter().flatten()).all(|(x, y)| (x - y).abs() < 1e-6)
    }

    #[test]
    fn identity_rotations() {
        assert!(close(quat_to_mat3([1.0, 0.0, 0.0, 0.0]), Float3x3::IDENTITY));
        for order in 1..=6 {
            assert!(close(eulo_to_mat3([0.0; 3], order), Float3x3::IDENTITY));
        }
        assert!(close(axis_angle_to_mat3([0.0; 3], 1.0), Float3x3::IDENTITY));
    }

    #[test]
    fn xyz_euler_matches_axis_products() {
        // XYZ order: R = Rz * Ry * Rx.
        let e = [0.3, 0.2, 0.1];
        let rx = axis_angle_single_to_mat3('X', e[0]);
        let ry = axis_angle_single_to_mat3('Y', e[1]);
        let rz = axis_angle_single_to_mat3('Z', e[2]);
        assert!(close(eulo_to_mat3(e, 1), rz.mul(&ry).mul(&rx)));
        // XZY order: R = Ry * Rz * Rx.
        assert!(close(eulo_to_mat3(e, 2), ry.mul(&rz).mul(&rx)));
    }

    #[test]
    fn quaternion_matches_axis_angle() {
        let angle = 0.7f32;
        let q = [(angle / 2.0).cos(), 0.0, 0.0, (angle / 2.0).sin()];
        assert!(close(quat_to_mat3(q), axis_angle_to_mat3([0.0, 0.0, 1.0], angle)));
        assert_eq!(normalize_qt([0.0; 4]), [0.0, 1.0, 0.0, 0.0]);
    }

    #[test]
    fn dual_quaternions_carry_the_transform() {
        let mat = quat_to_mat3(normalize_qt([0.8, 0.1, -0.4, 0.3])).to_4x4().with_location([1.0, -2.0, 3.0]);
        let p = [0.5, 0.25, -1.5];
        // Rigid, then scaled.
        for m in [mat, mat.rescaled([2.0, 1.0, 0.5])] {
            let dq = mat4_to_dquat(&Float4x4::IDENTITY, &m);
            assert!(dq.to_mat4().compare(&m, 2e-6), "{:?}", dq.to_mat4());
            let (got, want) = (dq.transform_point(p).0, m.transform_point(p));
            assert!(len_v3(crate::sub_v3(got, want)) < 2e-6, "{got:?} {want:?}");
            // The sum of two halves is the whole.
            let mut sum = DualQuat::default();
            sum.add_weighted(&dq, 0.5);
            sum.add_weighted(&dq, 0.5);
            sum.normalize(1.0);
            assert!(sum.to_mat4().compare(&m, 2e-6));
        }
    }
}
