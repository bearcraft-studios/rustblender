// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from intern/iksolver/intern/IK_Math.h (v5.3.1).

//! Vectors and rotations in double precision, and the ways joints are turned and limited.

use std::f64::consts::PI;

pub type Vector3 = [f64; 3];

pub const EPSILON: f64 = 1e-20;

/// A 3x3 matrix, by rows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matrix3(pub [[f64; 3]; 3]);

/// `Eigen::Affine3d`: a rotation (with whatever scale) and a location.
#[derive(Clone, Copy, Debug)]
pub struct Affine3 {
    pub linear: Matrix3,
    pub translation: Vector3,
}

impl Affine3 {
    pub const IDENTITY: Self = Affine3 { linear: Matrix3::IDENTITY, translation: [0.0; 3] };
}

pub fn add(a: Vector3, b: Vector3) -> Vector3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: Vector3, b: Vector3) -> Vector3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn scaled(a: Vector3, f: f64) -> Vector3 {
    a.map(|x| x * f)
}

pub fn dot(a: Vector3, b: Vector3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn norm(a: Vector3) -> f64 {
    dot(a, a).sqrt()
}

pub fn cross(a: Vector3, b: Vector3) -> Vector3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// `normalize`: zero for a vector without a length.
pub fn normalize(v: Vector3) -> Vector3 {
    let len = norm(v);
    if fuzzy_zero(len) { [0.0; 3] } else { v.map(|x| x / len) }
}

impl Matrix3 {
    pub const IDENTITY: Self = Matrix3([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);

    pub fn mul(&self, b: &Self) -> Self {
        let col = [b.col(0), b.col(1), b.col(2)];
        Matrix3(self.0.map(|row| [dot(row, col[0]), dot(row, col[1]), dot(row, col[2])]))
    }

    pub fn mul_v3(&self, v: Vector3) -> Vector3 {
        self.0.map(|row| dot(row, v))
    }

    pub fn transposed(&self) -> Self {
        Matrix3([self.col(0), self.col(1), self.col(2)])
    }

    pub fn col(&self, i: usize) -> Vector3 {
        self.0.map(|row| row.get(i).copied().unwrap_or(0.0))
    }

    /// The inverse, by cofactors.
    pub fn inverse(&self) -> Self {
        let [a, b, c] = self.transposed().0;
        let (x, y, z) = (cross(b, c), cross(c, a), cross(a, b));
        let invdet = 1.0 / dot(x, a);
        Matrix3([scaled(x, invdet), scaled(y, invdet), scaled(z, invdet)])
    }
}

pub fn fuzzy_zero(x: f64) -> bool {
    x.abs() < EPSILON
}

/// `RotationMatrix`: around one axis.
pub fn rotation_sin_cos(sine: f64, cosine: f64, axis: usize) -> Matrix3 {
    let (s, c) = (sine, cosine);
    Matrix3(match axis {
        0 => [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]],
        1 => [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]],
        _ => [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]],
    })
}

pub fn rotation(angle: f64, axis: usize) -> Matrix3 {
    rotation_sin_cos(angle.sin(), angle.cos(), axis)
}

/// A rotation by a vector of angles, as small turns add up.
pub fn rotation_from_vector(dq: Vector3) -> Option<Matrix3> {
    let theta = norm(dq);
    if fuzzy_zero(theta) {
        return None;
    }
    let [x, y, z] = scaled(dq, 1.0 / theta);
    let (sine, cosine) = (theta.sin(), theta.cos());
    let cosine_inv = 1.0 - cosine;
    let (xs, ys, zs) = (x * sine, y * sine, z * sine);
    let (xx, xy, xz) = (x * x * cosine_inv, x * y * cosine_inv, x * z * cosine_inv);
    let (yy, yz, zz) = (y * y * cosine_inv, y * z * cosine_inv, z * z * cosine_inv);
    Some(Matrix3([
        [cosine + xx, -zs + xy, ys + xz],
        [zs + xy, cosine + yy, -xs + yz],
        [-ys + xz, xs + yz, cosine + zz],
    ]))
}

/// `EulerAngleFromMatrix`.
pub fn euler_angle(r: &Matrix3, axis: usize) -> f64 {
    let m = &r.0;
    let t = (m[0][0] * m[0][0] + m[0][1] * m[0][1]).sqrt();
    if axis == 1 {
        return (-m[0][2]).atan2(t);
    }
    if t > 16.0 * EPSILON {
        return if axis == 0 { -m[1][2].atan2(m[2][2]) } else { -m[0][1].atan2(m[0][0]) };
    }
    if axis == 0 { -(-m[2][1]).atan2(m[1][1]) } else { 0.0 }
}

/// `safe_acos`.
pub fn safe_acos(f: f64) -> f64 {
    if f <= -1.0 {
        PI
    } else if f >= 1.0 {
        0.0
    } else {
        f.acos()
    }
}

/// `ComputeTwist`: the turn around Y.
pub fn twist(r: &Matrix3) -> f64 {
    let m = &r.0;
    let qy = m[0][2] - m[2][0];
    let qw = m[0][0] + m[1][1] + m[2][2] + 1.0;
    2.0 * qy.atan2(qw)
}

/// `RemoveTwist`.
pub fn without_twist(r: &Matrix3) -> Matrix3 {
    r.mul(&rotation(twist(r), 1).transposed())
}

/// `SphericalRangeParameters`: the swing as two numbers with the twist between them.
pub fn spherical_range_parameters(r: &Matrix3) -> Vector3 {
    let tau = twist(r);
    let num = 2.0 * (1.0 + r.0[1][1]);
    // A singularity at 180 degrees.
    if num.abs() < EPSILON {
        return [0.0, tau, 1.0];
    }
    let num = 1.0 / num.sqrt();
    [-r.0[2][1] * num, tau, r.0[0][1] * num]
}

/// `ComputeSwingMatrix`: a rotation without twist from those two numbers.
pub fn swing(ax: f64, az: f64) -> Matrix3 {
    let sine2 = ax * ax + az * az;
    let w = -(if sine2 >= 1.0 { 0.0 } else { 1.0 - sine2 }).sqrt();
    // A quaternion with Y zero.
    let (x, y, z) = (ax, 0.0, az);
    let (tx, ty, tz) = (2.0 * x, 2.0 * y, 2.0 * z);
    let (twx, twy, twz) = (tx * w, ty * w, tz * w);
    let (txx, txy, txz) = (tx * x, ty * x, tz * x);
    let (tyy, tyz, tzz) = (ty * y, tz * y, tz * z);
    Matrix3([
        [1.0 - (tyy + tzz), txy - twz, txz + twy],
        [txy + twz, 1.0 - (txx + tzz), tyz - twx],
        [txz - twy, tyz + twx, 1.0 - (txx + tyy)],
    ])
}

/// `MatrixToAxisAngle`: the vector of angles of a rotation.
pub fn matrix_to_axis_angle(r: &Matrix3) -> Vector3 {
    let m = &r.0;
    let delta = [m[2][1] - m[1][2], m[0][2] - m[2][0], m[1][0] - m[0][1]];
    let c = safe_acos((m[0][0] + m[1][1] + m[2][2] - 1.0) / 2.0);
    let l = norm(delta);
    if fuzzy_zero(l) { delta } else { scaled(delta, c / l) }
}

/// `EllipseClamp`: puts a swing back on the ellipse of its limits; nothing when it is inside.
pub fn ellipse_clamp(ax: f64, az: f64, min: [f64; 2], max: [f64; 2]) -> Option<[f64; 2]> {
    let (mut x, xlim) = if ax < 0.0 { (-ax, -min[0]) } else { (ax, max[0]) };
    let (mut z, zlim) = if az < 0.0 { (-az, -min[1]) } else { (az, max[1]) };
    if fuzzy_zero(xlim) || fuzzy_zero(zlim) {
        if x <= xlim && z <= zlim {
            return None;
        }
        (x, z) = (x.min(xlim), z.min(zlim));
    } else {
        let (invx, invz) = (1.0 / (xlim * xlim), 1.0 / (zlim * zlim));
        if x * x * invx + z * z * invz <= 1.0 {
            return None;
        }
        if fuzzy_zero(x) {
            (x, z) = (0.0, zlim);
        } else {
            let rico = z / x;
            x = (1.0 / (invx + invz * rico * rico)).sqrt();
            z = rico * x;
        }
    }
    Some([if ax < 0.0 { -x } else { x }, if az < 0.0 { -z } else { z }])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: &Matrix3, b: &Matrix3) -> bool {
        a.0.iter().flatten().zip(b.0.iter().flatten()).all(|(a, b)| (a - b).abs() < 1e-12)
    }

    #[test]
    fn rotations_come_apart_and_together() {
        let r = rotation(0.4, 0).mul(&rotation(-1.1, 2)).mul(&rotation(0.8, 1));
        assert!(near(&r.mul(&r.inverse()), &Matrix3::IDENTITY));
        assert!(near(&r.transposed(), &r.inverse()));
        let [ax, ay, az] = spherical_range_parameters(&r);
        assert!(near(&swing(ax, az).mul(&rotation(ay, 1)), &r));
        assert!(near(&rotation_from_vector(matrix_to_axis_angle(&r)).unwrap(), &r));
        assert!(twist(&without_twist(&r)).abs() < 1e-12);
        // Y is never asked for (the twist is), and has the other sign in the original.
        for axis in [0, 2] {
            assert!((euler_angle(&rotation(0.3, axis), axis) - 0.3).abs() < 1e-12);
        }
    }

    #[test]
    fn swings_outside_of_the_limits_end_on_the_ellipse() {
        let (min, max) = ([-0.3, -0.2], [0.1, 0.4]);
        assert_eq!(ellipse_clamp(0.05, 0.05, min, max), None);
        for (x, z) in [(0.5, 0.5), (-0.5, 0.3), (-0.4, -0.4), (0.2, -0.01)] {
            let [cx, cz] = ellipse_clamp(x, z, min, max).unwrap();
            let lim = |v: f64, i: usize| if v < 0.0 { min[i] } else { max[i] };
            assert!(((cx / lim(x, 0)).powi(2) + (cz / lim(z, 1)).powi(2) - 1.0).abs() < 1e-12);
            assert!((cz / cx - z / x).abs() < 1e-9);
        }
    }
}
