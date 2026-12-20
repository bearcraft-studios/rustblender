// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/BLI_math_quaternion.hh, BLI_math_matrix.hh and
// intern/math_matrix.cc (v5.3.1).

//! Rotations as the original's C++ side computes them: geometry nodes, attributes and everything else
//! written with `math::Quaternion`. [`crate::math_rotation`] is its older C side, whose answers differ in
//! the last bits, and here and there by more.

use crate::Float3;
use crate::math_matrix::{Float3x3, Float4x4};
use crate::math_rotation::{Quat, UNIT_QT, angle_wrap_rad, eul_to_quat, mul_qt, quat_of_matrix, quat_to_mat3};
use crate::math_vector::dot_v4;
use crate::math_vector_types::{interpolate as lerp, length, normalize, normalize_and_get_length};

/// `math::conjugate`, which is `invert_normalized` as well.
#[must_use]
pub fn conjugate([w, x, y, z]: Quat) -> Quat {
    [w, -x, -y, -z]
}

/// `math::pow`: a part `y` of a rotation, or several times it.
#[must_use]
pub fn pow([w, x, y, z]: Quat, exponent: f32) -> Quat {
    // `safe_acos`.
    let half_angle = exponent * w.clamp(-1.0, 1.0).acos();
    let sin = half_angle.sin();
    let [x, y, z] = normalize([x, y, z]);
    [half_angle.cos(), sin * x, sin * y, sin * z]
}

/// `math::interpolate`: from one rotation to another, the short way.
#[must_use]
pub fn interpolate(a: Quat, b: Quat, t: f32) -> Quat {
    let inverse = conjugate(a);
    let inverse = if dot_v4(a, b) < 0.0 { inverse.map(|x| -x) } else { inverse };
    mul_qt(a, pow(mul_qt(inverse, b), t))
}

/// `Quaternion::expmap`: the axis, as long as the angle.
#[must_use]
pub fn to_expmap([w, x, y, z]: Quat) -> Float3 {
    let sin_half_angle = length([x, y, z]);
    if sin_half_angle < 0.0005 {
        // `to_axis_angle` gives some axis and no angle then.
        return [0.0; 3];
    }
    let angle = sin_half_angle.atan2(w) * 2.0;
    [x, y, z].map(|x| x / sin_half_angle * angle)
}

/// `Quaternion::expmap` of a vector: the rotation with that axis and angle.
#[must_use]
pub fn from_expmap(expmap: Float3) -> Quat {
    let (axis, angle) = normalize_and_get_length(expmap);
    if angle == 0.0 {
        return UNIT_QT;
    }
    let half_angle = angle_wrap_rad(angle) / 2.0;
    let sin = half_angle.sin();
    let [x, y, z] = axis.map(|x| x * sin);
    [half_angle.cos(), x, y, z]
}

/// `math::to_quaternion` of a matrix whose axes have a length of one.
#[must_use]
pub fn from_matrix(m: &Float3x3) -> Quat {
    let det = m.determinant();
    if !det.is_finite() {
        return UNIT_QT;
    }
    // `normalized_to_quat_fast`.
    let q = if det < 0.0 { quat_of_matrix(&m.negated()) } else { quat_of_matrix(m) };
    let [w, x, y, z] = q;
    let len_squared = x * x + y * y + z * z + w * w;
    if (len_squared - 1.0).abs() >= 0.0002 {
        let inverse = (1.0 / f64::from(len_squared.sqrt())) as f32;
        return q.map(|x| x * inverse);
    }
    q
}

/// `normalize_and_get_size`.
fn normalized_with_size(m: &Float3x3) -> (Float3x3, Float3) {
    let axes = m.0.map(normalize_and_get_length);
    (Float3x3(axes.map(|(axis, _)| axis)), axes.map(|(_, len)| len))
}

/// `math::to_euler` (XYZ) of a matrix whose axes have a length of one: of the two ways the one with the smaller
/// angles.
#[must_use]
pub fn to_euler(m: &Float3x3) -> Float3 {
    let [[m00, m01, m02], [_, m11, m12], [_, m21, m22]] = m.0;
    let cy = m00.hypot(m01);
    if !(cy > 16.0 * f32::EPSILON) {
        return [(-m21).atan2(m11), (-m02).atan2(cy), 0.0];
    }
    let one = [m12.atan2(m22), (-m02).atan2(cy), m01.atan2(m00)];
    let other = [(-m12).atan2(-m22), (-m02).atan2(-cy), (-m01).atan2(-m00)];
    // `length_manhattan`.
    let size = |[x, y, z]: Float3| x.abs() + y.abs() + z.abs();
    if size(one) > size(other) { other } else { one }
}

/// `to_loc_rot_scale_safe` with negative scales: also of matrices that are sheared.
#[must_use]
pub fn to_loc_rot_scale_safe(m: &Float4x4) -> (Float3, Quat, Float3) {
    let (mut rotation, mut scale) = normalized_with_size(&m.to_3x3());
    if rotation.is_negative() {
        (rotation, scale) = (rotation.negated(), scale.map(|s| -s));
    }
    (m.location(), eul_to_quat(to_euler(&rotation)), scale)
}

/// `from_loc_rot_scale`.
#[must_use]
pub fn from_loc_rot_scale(location: Float3, rotation: Quat, scale: Float3) -> Float4x4 {
    quat_to_mat3(rotation).mul(&Float3x3::from_scale(scale)).to_4x4().with_location(location)
}

/// `math::interpolate` of matrices: their rotations and what is left of them each by itself.
#[must_use]
pub fn interpolate_matrix(a: &Float4x4, b: &Float4x4, t: f32) -> Float4x4 {
    let parts = |m: &Float4x4| {
        let (rotation, stretch) = m.to_3x3().polar_decomposed();
        // A rotation can't mirror, so the rest does.
        let (rotation, stretch) =
            if rotation.is_negative() { (rotation.negated(), stretch.negated()) } else { (rotation, stretch) };
        (from_matrix(&normalized_with_size(&rotation).0), stretch.0)
    };
    let ((rotation_a, [ax, ay, az]), (rotation_b, [bx, by, bz])) = (parts(a), parts(b));
    let stretch = Float3x3([lerp(ax, bx, t), lerp(ay, by, t), lerp(az, bz, t)]);
    let rotation = quat_to_mat3(interpolate(rotation_a, rotation_b, t));
    rotation.mul(&stretch).to_4x4().with_location(lerp(a.location(), b.location(), t))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math_rotation::axis_angle_to_quat;

    fn near(a: Quat, b: Quat) -> bool {
        dot_v4(a, b).abs() > 0.999_999
    }

    #[test]
    fn rotations_go_the_short_way() {
        let a = axis_angle_to_quat([0.0, 0.0, 1.0], 0.5);
        let b = axis_angle_to_quat([0.0, 0.0, 1.0], 1.5);
        let half = axis_angle_to_quat([0.0, 0.0, 1.0], 1.0);
        assert!(near(interpolate(a, b, 0.5), half));
        assert!(near(interpolate(a, b.map(|x| -x), 0.5), half));
        assert!(near(interpolate(a, b, 0.0), a) && near(interpolate(a, b, 1.0), b));
        assert!(near(pow(a, 3.0), b));
    }

    #[test]
    fn rotations_as_axes() {
        let q = axis_angle_to_quat([0.6, 0.0, 0.8], 2.0);
        let expmap = to_expmap(q);
        assert!((length(expmap) - 2.0).abs() < 1e-6 && (expmap[0] - 1.2).abs() < 1e-6, "{expmap:?}");
        assert!(near(from_expmap(expmap), q));
        assert_eq!((to_expmap(UNIT_QT), from_expmap([0.0; 3])), ([0.0; 3], UNIT_QT));
    }

    #[test]
    fn matrices_come_apart_and_together() {
        let q = axis_angle_to_quat([0.0, 1.0, 0.0], 0.7);
        for scale in [[1.0, 2.0, 0.5], [-1.0, -2.0, -0.5]] {
            let m = from_loc_rot_scale([1.0, 2.0, 3.0], q, scale);
            let (location, rotation, size) = to_loc_rot_scale_safe(&m);
            assert!(location == [1.0, 2.0, 3.0] && near(rotation, q), "{rotation:?}");
            assert!(size.iter().zip(scale).all(|(a, b)| (a - b).abs() < 1e-6), "{size:?}");
            let same = interpolate_matrix(&m, &m, 0.3);
            assert!(same.0.as_flattened().iter().zip(m.0.as_flattened()).all(|(a, b)| (a - b).abs() < 1e-5));
        }
    }
}
