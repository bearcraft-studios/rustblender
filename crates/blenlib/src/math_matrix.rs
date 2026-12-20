// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/math_matrix_c.cc (v5.3.1): the column-major layout
// (`m[col][row]`), multiplication order, inversion, decomposition and composition. Not ported yet:
// `svd_m4` and the pseudo-inverses built on it.

//! 3x3 and 4x4 matrices, `m[col][row]`, with the functions of the original's C side.

use crate::eigen_inverse;
use crate::math_base::compare_ff;
use crate::math_rotation::{eulo_to_mat3, interp_qt, mat3_normalized_to_quat_fast, mat3_to_quat, quat_to_mat3};
use crate::math_vector::{
    add_v3, add_v4, cross_v3, dot_v3, dot_v4, interp_v3, is_zero, len_squared_v3, len_v3, madd_v3_fl, mul_v3_fl,
    mul_v4_fl, normalize_v3, normalize_v3_length, ortho_v3, zip2,
};
use crate::{Float2x2, Float3};
use std::f32::consts::FRAC_PI_2;

/// A 3x3 matrix, `m[col][row]` as the original's `float[3][3]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Float3x3(pub [[f32; 3]; 3]);

/// A 4x4 matrix, `m[col][row]` as the original's `float[4][4]`; `m[3]` is the translation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Float4x4(pub [[f32; 4]; 4]);

impl Default for Float3x3 {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Default for Float4x4 {
    fn default() -> Self {
        Self::IDENTITY
    }
}

/// `(x, y, z, w)` from a 3D vector and a fourth component.
#[inline(always)]
fn extend(v: Float3, w: f32) -> [f32; 4] {
    [v[0], v[1], v[2], w]
}

/// The first three components.
#[inline(always)]
fn xyz(v: [f32; 4]) -> Float3 {
    [v[0], v[1], v[2]]
}

/// `M_SQRT1_3`.
const SQRT1_3: f32 = 0.577_350_3;

impl Float3x3 {
    pub const IDENTITY: Self = Self([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);

    /// `size_to_mat3`: a scale matrix.
    #[must_use]
    pub fn from_scale(s: Float3) -> Self {
        Self([[s[0], 0.0, 0.0], [0.0, s[1], 0.0], [0.0, 0.0, s[2]]])
    }

    /// `mul_m3_m3m3(r, a, b)`: `r = a * b` (apply `b` first).
    #[must_use]
    pub fn mul(&self, b: &Self) -> Self {
        Self(b.0.map(|b| self.mul_v3(b)))
    }

    /// `mul_v3_m3v3`.
    #[inline]
    #[must_use]
    pub fn mul_v3(&self, v: Float3) -> Float3 {
        let m = &self.0;
        [
            m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
            m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
            m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2],
        ]
    }

    /// `mul_transposed_m3_v3`.
    #[must_use]
    pub fn mul_transposed_v3(&self, v: Float3) -> Float3 {
        self.0.map(|c| v[0] * c[0] + v[1] * c[1] + c[2] * v[2])
    }

    /// `mul_m3_fl`.
    #[must_use]
    pub fn mul_fl(&self, f: f32) -> Self {
        Self(self.0.map(|c| mul_v3_fl(c, f)))
    }

    /// `add_m3_m3m3`.
    #[must_use]
    pub fn add(&self, b: &Self) -> Self {
        let ([a0, a1, a2], [b0, b1, b2]) = (self.0, b.0);
        Self([add_v3(a0, b0), add_v3(a1, b1), add_v3(a2, b2)])
    }

    /// `negate_m3`.
    #[must_use]
    pub fn negated(&self) -> Self {
        self.mul_fl(-1.0)
    }

    /// `copy_m4_m3`: the 3x3 part of a 4x4 identity.
    #[must_use]
    pub fn to_4x4(self) -> Float4x4 {
        let [x, y, z] = self.0;
        Float4x4([extend(x, 0.0), extend(y, 0.0), extend(z, 0.0), [0.0, 0.0, 0.0, 1.0]])
    }

    /// `transpose_m3_m3`.
    #[must_use]
    pub fn transposed(&self) -> Self {
        let m = &self.0;
        Self([[m[0][0], m[1][0], m[2][0]], [m[0][1], m[1][1], m[2][1]], [m[0][2], m[1][2], m[2][2]]])
    }

    /// `determinant_m3_array`.
    #[must_use]
    pub fn determinant(&self) -> f32 {
        let m = &self.0;
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[1][0] * (m[0][1] * m[2][2] - m[0][2] * m[2][1])
            + m[2][0] * (m[0][1] * m[1][2] - m[0][2] * m[1][1])
    }

    /// `is_negative_m3`: whether the matrix mirrors.
    #[must_use]
    pub fn is_negative(&self) -> bool {
        self.determinant() < 0.0
    }

    /// `adjoint_m3_m3`.
    #[must_use]
    pub fn adjoint(&self) -> Self {
        let [[m00, m01, m02], [m10, m11, m12], [m20, m21, m22]] = self.0;
        Self([
            [m11 * m22 - m12 * m21, -m01 * m22 + m02 * m21, m01 * m12 - m02 * m11],
            [-m10 * m22 + m12 * m20, m00 * m22 - m02 * m20, -m00 * m12 + m02 * m10],
            [m10 * m21 - m11 * m20, -m00 * m21 + m01 * m20, m00 * m11 - m01 * m10],
        ])
    }

    /// `invert_m3_m3`: `None` when the determinant is zero.
    #[must_use]
    pub fn inverted(&self) -> Option<Self> {
        let det = self.determinant();
        if det == 0.0 { None } else { Some(self.adjoint().mul_fl(1.0 / det)) }
    }

    /// `invert_m3_m3_safe_ortho`: a matrix with zero axes is completed first; the identity when
    /// that doesn't help.
    #[must_use]
    pub fn inverted_safe_ortho(&self) -> Self {
        self.inverted()
            .or_else(|| self.orthogonalized_zero_axes(1.0).and_then(|m| m.inverted()))
            .unwrap_or(Self::IDENTITY)
    }

    /// `normalize_m3_m3`.
    #[must_use]
    pub fn normalized(&self) -> Self {
        Self(self.0.map(|c| normalize_v3(c).0))
    }

    /// `mat3_to_size`.
    #[must_use]
    pub fn to_size(&self) -> Float3 {
        self.0.map(len_v3)
    }

    /// `mat3_to_scale`: how much the matrix scales the (1, 1, 1) direction.
    #[must_use]
    pub fn to_scale(&self) -> f32 {
        len_v3(self.mul_v3([SQRT1_3; 3]))
    }

    /// `mat3_to_rot_size`: a rotation and a scale; a mirroring matrix gets a negative scale.
    #[must_use]
    pub fn to_rot_size(&self) -> (Self, Float3) {
        let n = self.0.map(normalize_v3);
        let (rot, size) = (Self(n.map(|(v, _)| v)), n.map(|(_, len)| len));
        if rot.is_negative() { (rot.negated(), size.map(|s| -s)) } else { (rot, size) }
    }

    /// `orthogonalize_m3`: `axis` (0, 1 or 2) is kept, the others made perpendicular; the lengths
    /// stay.
    #[must_use]
    pub fn orthogonalized(&self, axis: usize) -> Self {
        let size = self.to_size();
        let [mut x, mut y, mut z] = self.0;
        let unit = |v: Float3| normalize_v3(v).0;
        let shifted = |v: Float3| [v[1], v[2], v[0]];
        match axis {
            0 => {
                x = unit(x);
                if dot_v3(x, y) < 1.0 {
                    z = unit(cross_v3(x, y));
                    y = cross_v3(z, x);
                } else if dot_v3(x, z) < 1.0 {
                    y = unit(cross_v3(z, x));
                    z = cross_v3(x, y);
                } else {
                    z = unit(cross_v3(x, shifted(x)));
                    y = cross_v3(z, x);
                }
            }
            1 => {
                y = unit(y);
                if dot_v3(y, x) < 1.0 {
                    z = unit(cross_v3(x, y));
                    x = cross_v3(y, z);
                } else if dot_v3(x, z) < 1.0 {
                    x = unit(cross_v3(y, z));
                    z = cross_v3(x, y);
                } else {
                    x = unit(cross_v3(y, shifted(y)));
                    z = cross_v3(x, y);
                }
            }
            _ => {
                z = unit(z);
                if dot_v3(z, x) < 1.0 {
                    y = unit(cross_v3(z, x));
                    x = cross_v3(y, z);
                } else if dot_v3(z, y) < 1.0 {
                    x = unit(cross_v3(y, z));
                    y = cross_v3(z, x);
                } else {
                    x = unit(cross_v3(shifted(z), z));
                    y = cross_v3(z, x);
                }
            }
        }
        Self([mul_v3_fl(x, size[0]), mul_v3_fl(y, size[1]), mul_v3_fl(z, size[2])])
    }

    /// `orthogonalize_m4_stable` on the 3x3 part: the shear is spread over the other two axes
    /// instead of depending on their order.
    #[must_use]
    pub fn orthogonalized_stable(&self, axis: usize, normalize: bool) -> Self {
        let [x, y, z] = self.0;
        match axis {
            0 => {
                let (x, y, z) = orthogonalize_stable(x, y, z, normalize);
                Self([x, y, z])
            }
            1 => {
                let (y, x, z) = orthogonalize_stable(y, x, z, normalize);
                Self([x, y, z])
            }
            _ => {
                let (z, x, y) = orthogonalize_stable(z, x, y, normalize);
                Self([x, y, z])
            }
        }
    }

    /// `orthogonalize_m3_zero_axes`: axes of zero length get a direction perpendicular to the
    /// others and `unit_length`. `None` when nothing is changed (no zero axis, or only those).
    #[must_use]
    pub fn orthogonalized_zero_axes(&self, unit_length: f32) -> Option<Self> {
        let [mut x, mut y, mut z] = self.0;
        let zero = self.0.map(|c| len_squared_v3(c) == 0.0);
        match zero {
            [false, false, false] | [true, true, true] => return None,
            [true, true, false] => {
                y = ortho_v3(z);
                x = cross_v3(y, z);
            }
            [true, false, false] => x = cross_v3(y, z),
            [false, true, true] => {
                z = ortho_v3(x);
                y = cross_v3(x, z);
            }
            [false, true, false] => y = cross_v3(x, z),
            [true, false, true] => {
                x = ortho_v3(y);
                z = cross_v3(x, y);
            }
            [false, false, true] => z = cross_v3(x, y),
        }
        let fix = |v: Float3, zero: bool, fallback: Float3| {
            if !zero {
                return v;
            }
            let (n, len) = normalize_v3_length(v, unit_length);
            if len == 0.0 { fallback } else { n }
        };
        Some(Self([
            fix(x, zero[0], [unit_length, 0.0, 0.0]),
            fix(y, zero[1], [0.0, unit_length, 0.0]),
            fix(z, zero[2], [0.0, 0.0, unit_length]),
        ]))
    }

    /// `is_orthogonal_m3`.
    #[must_use]
    pub fn is_orthogonal(&self) -> bool {
        let [x, y, z] = self.0;
        [(y, x), (z, x), (z, y)].iter().all(|&(a, b)| dot_v3(a, b).abs() <= 1e-5)
    }

    /// `is_orthonormal_m3`.
    #[must_use]
    pub fn is_orthonormal(&self) -> bool {
        self.is_orthogonal() && self.0.iter().all(|&c| (dot_v3(c, c) - 1.0).abs() <= 1e-5)
    }

    /// `is_uniform_scaled_m3`.
    #[must_use]
    pub fn is_uniform_scaled(&self) -> bool {
        let first = len_squared_v3(self.0[0]);
        let t = self.transposed();
        self.0.iter().chain(&t.0).all(|&c| (len_squared_v3(c) - first).abs() <= 1e-7)
    }

    /// `mat3_polar_decompose`: the rotation (or mirror) `U` and the symmetric stretch `P` with
    /// `M = U * P`. The singular values come from our own one-sided Jacobi iteration in double
    /// precision, where the original calls a library, so the last bits can differ; for a singular
    /// matrix the part of `U` that `M` leaves open can differ too.
    #[must_use]
    pub fn polar_decomposed(&self) -> (Self, Self) {
        let (w, s, v) = svd_m3(self);
        let vt = v.transposed();
        (w.mul(&vt), v.mul(&Self::from_scale(s)).mul(&vt))
    }

    /// `interp_m3_m3m3`: rotation and stretch interpolated apart.
    #[must_use]
    pub fn interp(a: &Self, b: &Self, t: f32) -> Self {
        let decompose = |m: &Self| {
            let (u, p) = m.polar_decomposed();
            if u.is_negative() { (u.negated(), p.negated()) } else { (u, p) }
        };
        let ((ua, pa), (ub, pb)) = (decompose(a), decompose(b));
        let u = quat_to_mat3(interp_qt(mat3_to_quat(&ua), mat3_to_quat(&ub), t));
        let ([a0, a1, a2], [b0, b1, b2]) = (pa.0, pb.0);
        u.mul(&Self([interp_v3(a0, b0, t), interp_v3(a1, b1, t), interp_v3(a2, b2, t)]))
    }

    /// `blend_m3_m3m3`.
    #[must_use]
    pub fn blend(dst: &Self, src: &Self, srcweight: f32) -> Self {
        let ((drot, dscale), (srot, sscale)) = (dst.to_rot_size(), src.to_rot_size());
        let q = interp_qt(mat3_normalized_to_quat_fast(&drot), mat3_normalized_to_quat_fast(&srot), srcweight);
        quat_to_mat3(q).mul(&Self::from_scale(interp_v3(dscale, sscale, srcweight)))
    }
}

/// `orthogonalize_stable`.
fn orthogonalize_stable(mut v1: Float3, mut v2: Float3, mut v3: Float3, normalize: bool) -> (Float3, Float3, Float3) {
    // The secondary axes perpendicular to the primary one, keeping the planes they span.
    let len_sq_v1 = len_squared_v3(v1);
    if len_sq_v1 > 0.0 {
        v2 = madd_v3_fl(v2, v1, -dot_v3(v2, v1) / len_sq_v1);
        v3 = madd_v3_fl(v3, v1, -dot_v3(v3, v1) / len_sq_v1);
        if normalize {
            v1 = mul_v3_fl(v1, 1.0 / len_sq_v1.sqrt());
        }
    }
    let ((mut n2, len2), (mut n3, len3)) = (normalize_v3(v2), normalize_v3(v3));
    let cos_angle = dot_v3(n2, n3);
    let abs_cos_angle = cos_angle.abs();
    if abs_cos_angle > 1e-4 && abs_cos_angle < 1.0 - f32::EPSILON {
        // Turn `n2` so that the angle between the two is halfway to a right one.
        let angle = cos_angle.acos();
        let target_angle = angle + (FRAC_PI_2 - angle) / 2.0;
        n2 = madd_v3_fl(n2, n3, -cos_angle);
        n2 = mul_v3_fl(n2, target_angle.sin() / len_v3(n2));
        n2 = madd_v3_fl(n2, n3, target_angle.cos());
        // Then `n3` the rest of the way.
        n3 = normalize_v3(cross_v3(cross_v3(n2, n3), n2)).0;
        if !normalize {
            let scale_fac = angle.sin().sqrt();
            v2 = mul_v3_fl(n2, len2 * scale_fac);
            v3 = mul_v3_fl(n3, len3 * scale_fac);
        }
    }
    if normalize { (v1, n2, n3) } else { (v1, v2, v3) }
}

/// `BLI_svd_m3`: `M = U * diag(S) * V^T`, the singular values from the largest down. Our own
/// one-sided Jacobi iteration.
#[must_use]
pub fn svd_m3(m: &Float3x3) -> (Float3x3, Float3, Float3x3) {
    type V = [f64; 3];
    let dot = |a: V, b: V| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let cross = |a: V, b: V| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    // Each item is a column of `M * V` and the same column of `V`; rotating pairs of columns until
    // the first parts are perpendicular makes them `U * S`.
    let [a, b, c] = m.0.map(|c| c.map(f64::from));
    let mut cols = [(a, [1.0, 0.0, 0.0]), (b, [0.0, 1.0, 0.0]), (c, [0.0, 0.0, 1.0])];
    let rotate = |p: &mut (V, V), q: &mut (V, V)| -> bool {
        let (pp, qq, pq) = (dot(p.0, p.0), dot(q.0, q.0), dot(p.0, q.0));
        if pq == 0.0 || pq.abs() <= 1e-16 * (pp * qq).sqrt() {
            return false;
        }
        let zeta = (qq - pp) / (2.0 * pq);
        let t = zeta.signum() / (zeta.abs() + (1.0 + zeta * zeta).sqrt());
        let cos = 1.0 / (1.0 + t * t).sqrt();
        let sin = cos * t;
        for (x, y) in p.0.iter_mut().chain(&mut p.1).zip(q.0.iter_mut().chain(&mut q.1)) {
            (*x, *y) = (cos * *x - sin * *y, sin * *x + cos * *y);
        }
        true
    };
    for _ in 0..60 {
        let [p, q, r] = &mut cols;
        let turned = [rotate(p, q), rotate(p, r), rotate(q, r)];
        if turned == [false; 3] {
            break;
        }
    }
    cols.sort_by(|x, y| dot(y.0, y.0).total_cmp(&dot(x.0, x.0)));
    let s = cols.map(|(c, _)| dot(c, c).sqrt());
    let unit = |v: V, len: f64| v.map(|x| x / len);
    // Columns of zero singular values complete the basis.
    let limit = s[0] * 1e-14;
    let u0 = if s[0] > 0.0 { unit(cols[0].0, s[0]) } else { [1.0, 0.0, 0.0] };
    let u1 = if s[1] > limit {
        unit(cols[1].0, s[1])
    } else {
        let side = if u0[0].abs() < 0.9 { cross(u0, [1.0, 0.0, 0.0]) } else { cross(u0, [0.0, 1.0, 0.0]) };
        unit(side, dot(side, side).sqrt())
    };
    let u2 = if s[2] > limit { unit(cols[2].0, s[2]) } else { cross(u0, u1) };
    let narrow = |v: V| v.map(|x| x as f32);
    (Float3x3([narrow(u0), narrow(u1), narrow(u2)]), narrow(s), Float3x3(cols.map(|(_, v)| narrow(v))))
}

impl Float4x4 {
    pub const IDENTITY: Self =
        Self([[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]);

    /// What the original's `invert_m4_m4` leaves behind for a singular matrix.
    pub const ZERO: Self = Self([[0.0; 4]; 4]);

    #[must_use]
    pub fn from_cols(c: [[f32; 4]; 4]) -> Self {
        Self(c)
    }

    /// `size_to_mat4`.
    #[must_use]
    pub fn from_scale(s: Float3) -> Self {
        Float3x3::from_scale(s).to_4x4()
    }

    /// The translation part, `m[3]`.
    #[inline]
    #[must_use]
    pub fn location(&self) -> Float3 {
        xyz(self.0[3])
    }

    /// The same matrix with another translation.
    #[must_use]
    pub fn with_location(self, loc: Float3) -> Self {
        let [x, y, z, w] = self.0;
        Self([x, y, z, extend(loc, w[3])])
    }

    /// `copy_m3_m4`: the upper 3x3 part.
    #[inline]
    #[must_use]
    pub fn to_3x3(&self) -> Float3x3 {
        Float3x3([xyz(self.0[0]), xyz(self.0[1]), xyz(self.0[2])])
    }

    /// The same matrix with another upper 3x3 part.
    #[must_use]
    fn with_3x3(self, m: &Float3x3) -> Self {
        let ([x, y, z, w], [a, b, c]) = (self.0, m.0);
        Self([extend(a, x[3]), extend(b, y[3]), extend(c, z[3]), w])
    }

    /// `mul_m4_m4m4(r, a, b)`: `r = a * b` (apply `b` first). The four products are added in
    /// pairs, as the original's SIMD form does.
    #[inline]
    #[must_use]
    pub fn mul(&self, b: &Self) -> Self {
        let [a0, a1, a2, a3] = self.0;
        Self(b.0.map(|b| {
            add_v4(add_v4(mul_v4_fl(a0, b[0]), mul_v4_fl(a1, b[1])), add_v4(mul_v4_fl(a2, b[2]), mul_v4_fl(a3, b[3])))
        }))
    }

    /// `mul_m4_fl`.
    #[must_use]
    pub fn mul_fl(&self, f: f32) -> Self {
        Self(self.0.map(|c| mul_v4_fl(c, f)))
    }

    /// `add_m4_m4m4`.
    #[must_use]
    pub fn add(&self, b: &Self) -> Self {
        let ([a0, a1, a2, a3], [b0, b1, b2, b3]) = (self.0, b.0);
        Self([add_v4(a0, b0), add_v4(a1, b1), add_v4(a2, b2), add_v4(a3, b3)])
    }

    /// `translate_m4(m, x, y, z)`: `m = m * T(x, y, z)`.
    #[must_use]
    pub fn translated(&self, t: Float3) -> Self {
        let m = &self.0;
        let row = |r: fn(&[f32; 4]) -> f32| r(&m[3]) + (t[0] * r(&m[0]) + t[1] * r(&m[1]) + t[2] * r(&m[2]));
        self.with_location([row(|c| c[0]), row(|c| c[1]), row(|c| c[2])])
    }

    /// `rotate_m4`: `m = m * R(axis, angle)` for `'X'`, `'Y'` or `'Z'`.
    #[must_use]
    pub fn rotated(&self, axis: char, angle: f32) -> Self {
        let (cos, sin) = (angle.cos(), angle.sin());
        let mix = |a: [f32; 4], fa: f32, b: [f32; 4], fb: f32| zip2(a, b, |x: f32, y: f32| fa * x + fb * y);
        let [x, y, z, w] = self.0;
        match axis {
            'X' => Self([x, mix(y, cos, z, sin), mix(y, -sin, z, cos), w]),
            'Y' => Self([mix(x, cos, z, -sin), y, mix(x, sin, z, cos), w]),
            _ => Self([mix(x, cos, y, sin), mix(x, -sin, y, cos), z, w]),
        }
    }

    /// `rescale_m4`: `m = m * S(scale)`.
    #[must_use]
    pub fn rescaled(&self, s: Float3) -> Self {
        let [x, y, z, w] = self.0;
        let f = |c: [f32; 4], s: f32| extend(mul_v3_fl(xyz(c), s), c[3]);
        Self([f(x, s[0]), f(y, s[1]), f(z, s[2]), w])
    }

    /// `transform_pivot_set_m4`: the matrix applied around `pivot`.
    #[must_use]
    pub fn around_pivot(&self, pivot: Float3) -> Self {
        let to = Self::IDENTITY.with_location(pivot);
        let back = Self::IDENTITY.with_location(pivot.map(|x| -x));
        to.mul(self).mul(&back)
    }

    /// `mul_m4_v3`: transforms a point.
    #[inline]
    #[must_use]
    pub fn transform_point(&self, p: Float3) -> Float3 {
        let m = &self.0;
        [
            p[0] * m[0][0] + p[1] * m[1][0] + m[2][0] * p[2] + m[3][0],
            p[0] * m[0][1] + p[1] * m[1][1] + m[2][1] * p[2] + m[3][1],
            p[0] * m[0][2] + p[1] * m[1][2] + m[2][2] * p[2] + m[3][2],
        ]
    }

    /// `mul_mat3_m4_v3`: transforms a direction (no translation).
    #[inline]
    #[must_use]
    pub fn transform_direction(&self, p: Float3) -> Float3 {
        let m = &self.0;
        [
            p[0] * m[0][0] + p[1] * m[1][0] + m[2][0] * p[2],
            p[0] * m[0][1] + p[1] * m[1][1] + m[2][1] * p[2],
            p[0] * m[0][2] + p[1] * m[1][2] + m[2][2] * p[2],
        ]
    }

    /// `mul_transposed_mat3_m4_v3`.
    #[must_use]
    pub fn transform_direction_transposed(&self, p: Float3) -> Float3 {
        self.to_3x3().mul_transposed_v3(p)
    }

    /// `mul_v4_m4v4`.
    #[must_use]
    pub fn mul_v4(&self, v: [f32; 4]) -> [f32; 4] {
        let m = &self.0;
        let row = |r: fn(&[f32; 4]) -> f32| v[0] * r(&m[0]) + v[1] * r(&m[1]) + v[2] * r(&m[2]) + r(&m[3]) * v[3];
        [row(|c| c[0]), row(|c| c[1]), row(|c| c[2]), row(|c| c[3])]
    }

    /// `mul_project_m4_v3`: a point through a perspective matrix, divided by the magnitude of `w`.
    #[must_use]
    pub fn project_point(&self, p: Float3) -> Float3 {
        let w = crate::math_vector::mul_project_m4_v3_zfac(&self.0, p).abs();
        self.transform_point(p).map(|x| x / w)
    }

    #[must_use]
    pub fn transposed(&self) -> Self {
        let m = &self.0;
        Self([
            [m[0][0], m[1][0], m[2][0], m[3][0]],
            [m[0][1], m[1][1], m[2][1], m[3][1]],
            [m[0][2], m[1][2], m[2][2], m[3][2]],
            [m[0][3], m[1][3], m[2][3], m[3][3]],
        ])
    }

    /// `normalize_m4`: each of the three axes scaled to unit length.
    #[must_use]
    pub fn normalized_axes(&self) -> Self {
        let f = |c: [f32; 4]| {
            let (n, len) = normalize_v3(xyz(c));
            extend(n, if len != 0.0 { c[3] / len } else { c[3] })
        };
        let [x, y, z, w] = self.0;
        Self([f(x), f(y), f(z), w])
    }

    /// `determinant_m4`.
    #[must_use]
    pub fn determinant(&self) -> f32 {
        let [[a1, b1, c1, d1], [a2, b2, c2, d2], [a3, b3, c3, d3], [a4, b4, c4, d4]] = self.0;
        let d = determinant_m3;
        a1 * d(b2, b3, b4, c2, c3, c4, d2, d3, d4) - b1 * d(a2, a3, a4, c2, c3, c4, d2, d3, d4)
            + c1 * d(a2, a3, a4, b2, b3, b4, d2, d3, d4)
            - d1 * d(a2, a3, a4, b2, b3, b4, c2, c3, c4)
    }

    /// `mat4_to_volume_scale`, `determinant_m4_mat3_array`: of the 3x3 part.
    #[must_use]
    pub fn volume_scale(&self) -> f32 {
        self.to_3x3().determinant()
    }

    /// `is_negative_m4`.
    #[must_use]
    pub fn is_negative(&self) -> bool {
        self.volume_scale() < 0.0
    }

    /// `adjoint_m4_m4`.
    #[must_use]
    pub fn adjoint(&self) -> Self {
        let [[a1, b1, c1, d1], [a2, b2, c2, d2], [a3, b3, c3, d3], [a4, b4, c4, d4]] = self.0;
        let d = determinant_m3;
        Self([
            [
                d(b2, b3, b4, c2, c3, c4, d2, d3, d4),
                -d(b1, b3, b4, c1, c3, c4, d1, d3, d4),
                d(b1, b2, b4, c1, c2, c4, d1, d2, d4),
                -d(b1, b2, b3, c1, c2, c3, d1, d2, d3),
            ],
            [
                -d(a2, a3, a4, c2, c3, c4, d2, d3, d4),
                d(a1, a3, a4, c1, c3, c4, d1, d3, d4),
                -d(a1, a2, a4, c1, c2, c4, d1, d2, d4),
                d(a1, a2, a3, c1, c2, c3, d1, d2, d3),
            ],
            [
                d(a2, a3, a4, b2, b3, b4, d2, d3, d4),
                -d(a1, a3, a4, b1, b3, b4, d1, d3, d4),
                d(a1, a2, a4, b1, b2, b4, d1, d2, d4),
                -d(a1, a2, a3, b1, b2, b3, d1, d2, d3),
            ],
            [
                -d(a2, a3, a4, b2, b3, b4, c2, c3, c4),
                d(a1, a3, a4, b1, b3, b4, c1, c3, c4),
                -d(a1, a2, a4, b1, b2, b4, c1, c2, c4),
                d(a1, a2, a3, b1, b2, b3, c1, c2, c3),
            ],
        ])
    }

    /// `invert_m4_m4`: the inverse, or `None` when the determinant is zero.
    #[must_use]
    pub fn inverted(&self) -> Option<Self> {
        eigen_inverse::invert_m4(&self.0).map(Self)
    }

    /// `invert_m4_m4_safe`: a singular matrix is nudged first; the identity when that fails.
    #[must_use]
    pub fn inverted_safe(&self) -> Self {
        self.inverted()
            .or_else(|| {
                let mut m = *self;
                m.0[0][0] += 1e-8;
                m.0[1][1] += 1e-8;
                m.0[2][2] += 1e-8;
                m.inverted()
            })
            .unwrap_or(Self::IDENTITY)
    }

    /// `invert_m4_m4_safe_ortho`: a matrix with zero axes is completed first.
    #[must_use]
    pub fn inverted_safe_ortho(&self) -> Self {
        self.inverted()
            .or_else(|| self.to_3x3().orthogonalized_zero_axes(1.0).and_then(|m| self.with_3x3(&m).inverted()))
            .unwrap_or(Self::IDENTITY)
    }

    /// The inverse the Python `Matrix.inverted` gives (`matrix_invert_internal` of mathutils): the
    /// adjoint divided by the determinant, whose rounding differs from [`Self::inverted`]'s.
    #[must_use]
    pub fn inverted_adjoint(&self) -> Option<Self> {
        let det = self.determinant();
        if det == 0.0 { None } else { Some(Self(self.adjoint().0.map(|c| c.map(|x| x / det)))) }
    }

    /// The 3x3 normal matrix (inverse transpose of the upper 3x3), for transforming normals.
    #[must_use]
    pub fn normal_matrix(&self) -> Float3x3 {
        self.inverted().unwrap_or(Self::IDENTITY).transposed().to_3x3()
    }

    /// `compare_m4m4`.
    #[must_use]
    pub fn compare(&self, b: &Self, limit: f32) -> bool {
        self.0.iter().flatten().zip(b.0.iter().flatten()).all(|(&x, &y)| compare_ff(x, y, limit))
    }

    /// `is_identity_m4`.
    #[must_use]
    pub fn is_identity(&self) -> bool {
        *self == Self::IDENTITY
    }

    /// `is_orthogonal_m4`.
    #[must_use]
    pub fn is_orthogonal(&self) -> bool {
        let [x, y, z, w] = self.0;
        [(y, x), (z, x), (z, y), (w, x), (w, y), (w, z)].iter().all(|&(a, b)| dot_v4(a, b).abs() <= 1e-5)
    }

    /// `is_orthonormal_m4`.
    #[must_use]
    pub fn is_orthonormal(&self) -> bool {
        self.is_orthogonal() && self.0.iter().all(|&c| (dot_v4(c, c) - 1.0).abs() <= 1e-5)
    }

    /// `orthogonalize_m4`.
    #[must_use]
    pub fn orthogonalized(&self, axis: usize) -> Self {
        self.with_3x3(&self.to_3x3().orthogonalized(axis))
    }

    /// `orthogonalize_m4_stable`.
    #[must_use]
    pub fn orthogonalized_stable(&self, axis: usize, normalize: bool) -> Self {
        self.with_3x3(&self.to_3x3().orthogonalized_stable(axis, normalize))
    }

    /// `has_zero_axis_m4`.
    #[must_use]
    pub fn has_zero_axis(&self) -> bool {
        self.to_3x3().0.iter().any(|&c| len_squared_v3(c) < f32::EPSILON)
    }

    /// `mat4_to_size`.
    #[must_use]
    pub fn to_size(&self) -> Float3 {
        self.to_3x3().to_size()
    }

    /// `mat4_to_size_max_axis`.
    #[must_use]
    pub fn to_size_max_axis(&self) -> f32 {
        self.to_3x3().0.iter().fold(0.0f32, |m, &c| m.max(len_squared_v3(c))).sqrt()
    }

    /// `mat4_to_size_fix_shear`: the size of a box of the same volume as the sheared one.
    #[must_use]
    pub fn to_size_fix_shear(&self) -> Float3 {
        let size = self.to_size();
        let volume = size[0] * size[1] * size[2];
        if volume == 0.0 { size } else { mul_v3_fl(size, (self.volume_scale() / volume).abs().cbrt()) }
    }

    /// `mat4_to_scale`.
    #[must_use]
    pub fn to_scale(&self) -> f32 {
        len_v3(self.transform_direction([SQRT1_3; 3]))
    }

    /// `mat4_to_loc_rot_size`.
    #[must_use]
    pub fn to_loc_rot_size(&self) -> (Float3, Float3x3, Float3) {
        let (rot, size) = self.to_3x3().to_rot_size();
        (self.location(), rot, size)
    }

    /// `mat4_decompose`: location, rotation and scale.
    #[must_use]
    pub fn decomposed(&self) -> (Float3, [f32; 4], Float3) {
        let (loc, rot, size) = self.to_loc_rot_size();
        (loc, mat3_normalized_to_quat_fast(&rot), size)
    }

    /// `loc_rot_size_to_mat4`.
    #[must_use]
    pub fn from_loc_rot_size(loc: Float3, rot: &Float3x3, size: Float3) -> Self {
        rot.to_4x4().rescaled(size).with_location(loc)
    }

    /// `loc_eulO_size_to_mat4`.
    #[must_use]
    pub fn from_loc_eulo_size(loc: Float3, eul: Float3, size: Float3, order: i32) -> Self {
        eulo_to_mat3(eul, order).mul(&Float3x3::from_scale(size)).to_4x4().with_location(loc)
    }

    /// `loc_quat_size_to_mat4`.
    #[must_use]
    pub fn from_loc_quat_size(loc: Float3, quat: [f32; 4], size: Float3) -> Self {
        quat_to_mat3(quat).mul(&Float3x3::from_scale(size)).to_4x4().with_location(loc)
    }

    /// `blend_m4_m4m4`.
    #[must_use]
    pub fn blend(dst: &Self, src: &Self, srcweight: f32) -> Self {
        let ((dloc, dquat, dscale), (sloc, squat, sscale)) = (dst.decomposed(), src.decomposed());
        Self::from_loc_quat_size(
            interp_v3(dloc, sloc, srcweight),
            interp_qt(dquat, squat, srcweight),
            interp_v3(dscale, sscale, srcweight),
        )
    }

    /// `interp_m4_m4m4`.
    #[must_use]
    pub fn interp(a: &Self, b: &Self, t: f32) -> Self {
        let loc = interp_v3(a.location(), b.location(), t);
        Float3x3::interp(&a.to_3x3(), &b.to_3x3(), t).to_4x4().with_location(loc)
    }

    /// `is_zero_m4`.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.0.iter().all(|&c| is_zero(c))
    }
}

/// `determinant_m2`.
#[inline]
#[must_use]
pub fn determinant_m2(a: f32, b: f32, c: f32, d: f32) -> f32 {
    a * d - b * c
}

/// `determinant_m3`.
#[inline]
#[must_use]
pub fn determinant_m3(a1: f32, a2: f32, a3: f32, b1: f32, b2: f32, b3: f32, c1: f32, c2: f32, c3: f32) -> f32 {
    a1 * determinant_m2(b2, b3, c2, c3) - b1 * determinant_m2(a2, a3, c2, c3) + c1 * determinant_m2(a2, a3, b2, b3)
}

/// `invert_m2_m2`: `None` when the determinant is zero.
#[must_use]
pub fn invert_m2(m: &Float2x2) -> Option<Float2x2> {
    let det = determinant_m2(m[0][0], m[1][0], m[0][1], m[1][1]);
    if det == 0.0 { None } else { Some([[m[1][1] / det, -m[0][1] / det], [-m[1][0] / det, m[0][0] / det]]) }
}

/// `SpaceTransform`: from one object's space to another's and back.
#[derive(Clone, Copy, Debug, Default)]
pub struct SpaceTransform {
    pub local2target: Float4x4,
    pub target2local: Float4x4,
}

impl SpaceTransform {
    /// `BLI_space_transform_from_matrices`: both matrices go to the same (world) space.
    #[must_use]
    pub fn from_matrices(local: &Float4x4, target: &Float4x4) -> Self {
        let local2target = target.inverted().unwrap_or(Float4x4::ZERO).mul(local);
        Self { local2target, target2local: local2target.inverted().unwrap_or(Float4x4::ZERO) }
    }

    /// `BLI_space_transform_apply`.
    #[must_use]
    pub fn apply(&self, co: Float3) -> Float3 {
        self.local2target.transform_point(co)
    }

    /// `BLI_space_transform_invert`.
    #[must_use]
    pub fn invert(&self, co: Float3) -> Float3 {
        self.target2local.transform_point(co)
    }

    /// `BLI_space_transform_apply_normal`.
    #[must_use]
    pub fn apply_normal(&self, no: Float3) -> Float3 {
        normalize_v3(self.local2target.transform_direction(no)).0
    }

    /// `BLI_space_transform_invert_normal`.
    #[must_use]
    pub fn invert_normal(&self, no: Float3) -> Float3 {
        normalize_v3(self.local2target.transform_direction_transposed(no)).0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_round_trips() {
        let m = Float4x4([[2.0, 0.0, 0.0, 0.0], [0.0, 0.0, 3.0, 0.0], [0.0, -1.0, 0.0, 0.0], [1.0, 2.0, 3.0, 1.0]]);
        for i in [m.inverted().unwrap(), m.inverted_adjoint().unwrap()] {
            assert!(m.mul(&i).compare(&Float4x4::IDENTITY, 1e-6), "{i:?}");
        }
        assert!(Float4x4([[1.0, 2.0, 3.0, 0.0]; 4]).inverted().is_none());
    }

    #[test]
    fn translate_is_post_multiplied() {
        let m = Float3x3::from_scale([2.0, 2.0, 2.0]).to_4x4().translated([1.0, 0.0, 0.0]);
        assert_eq!(m.location(), [2.0, 0.0, 0.0]);
    }

    #[test]
    fn svd_rebuilds_the_matrix() {
        let near = |a: &Float3x3, b: &Float3x3, eps: f32| {
            a.0.iter().flatten().zip(b.0.iter().flatten()).all(|(x, y)| (x - y).abs() <= eps)
        };
        for m in [
            Float3x3([[1.0, 2.0, 3.0], [-4.0, 5.0, 6.0], [7.0, -8.0, 9.5]]),
            Float3x3([[0.0, 2.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, -3.0]]),
            // Singular, and zero.
            Float3x3([[1.0, 2.0, 3.0], [2.0, 4.0, 6.0], [0.0, 0.0, 1.0]]),
            Float3x3([[0.0; 3]; 3]),
        ] {
            let (u, s, v) = svd_m3(&m);
            assert!(near(&u.mul(&Float3x3::from_scale(s)).mul(&v.transposed()), &m, 3e-6), "{m:?}");
            assert!(near(&u.mul(&u.transposed()), &Float3x3::IDENTITY, 1e-6), "{u:?}");
            assert!(near(&v.mul(&v.transposed()), &Float3x3::IDENTITY, 1e-6), "{v:?}");
            assert!(s[0] >= s[1] && s[1] >= s[2] && s[2] >= 0.0, "{s:?}");
        }
    }
}
