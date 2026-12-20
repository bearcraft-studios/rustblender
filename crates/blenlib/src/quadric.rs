// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/quadric.cc (v5.3.1).

//! How far a point is from a number of planes, added up and squared: what decimating a mesh goes by.

use std::ops::{Add, AddAssign};

/// `Quadric`: a symmetric 4x4 matrix, the sum over planes `[a, b, c, d]` of their products.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Quadric {
    pub a2: f64,
    pub ab: f64,
    pub ac: f64,
    pub ad: f64,
    pub b2: f64,
    pub bc: f64,
    pub bd: f64,
    pub c2: f64,
    pub cd: f64,
    pub d2: f64,
}

/// `BLI_quadric_add_qu_ququ`.
impl Add for Quadric {
    type Output = Self;

    fn add(self, o: Self) -> Self {
        Quadric {
            a2: self.a2 + o.a2,
            ab: self.ab + o.ab,
            ac: self.ac + o.ac,
            ad: self.ad + o.ad,
            b2: self.b2 + o.b2,
            bc: self.bc + o.bc,
            bd: self.bd + o.bd,
            c2: self.c2 + o.c2,
            cd: self.cd + o.cd,
            d2: self.d2 + o.d2,
        }
    }
}

/// `BLI_quadric_add_qu_qu`.
impl AddAssign for Quadric {
    fn add_assign(&mut self, o: Self) {
        *self = *self + o;
    }
}

impl Quadric {
    /// `BLI_quadric_from_plane`: `x*a + y*b + z*c + d = 0`.
    #[must_use]
    pub fn from_plane([a, b, c, d]: [f64; 4]) -> Self {
        Quadric {
            a2: a * a,
            ab: a * b,
            ac: a * c,
            ad: a * d,
            b2: b * b,
            bc: b * c,
            bd: b * d,
            c2: c * c,
            cd: c * d,
            d2: d * d,
        }
    }

    /// `BLI_quadric_mul`.
    #[must_use]
    pub fn scaled(self, by: f64) -> Self {
        Quadric {
            a2: self.a2 * by,
            ab: self.ab * by,
            ac: self.ac * by,
            ad: self.ad * by,
            b2: self.b2 * by,
            bc: self.bc * by,
            bd: self.bd * by,
            c2: self.c2 * by,
            cd: self.cd * by,
            d2: self.d2 * by,
        }
    }

    /// `quadric_to_tensor_m3_inverse`, by column.
    fn tensor_inverse(&self, epsilon: f64) -> Option<[[f64; 3]; 3]> {
        let &Quadric { a2, ab, ac, b2, bc, c2, .. } = self;
        let det = a2 * (b2 * c2 - bc * bc) - ab * (ab * c2 - ac * bc) + ac * (ab * bc - ac * b2);
        if !(det.abs() > epsilon) {
            return None;
        }
        let inv = 1.0 / det;
        Some([
            [(b2 * c2 - bc * bc) * inv, (ac * bc - ab * c2) * inv, (ab * bc - ac * b2) * inv],
            [(bc * ac - ab * c2) * inv, (a2 * c2 - ac * ac) * inv, (ac * ab - a2 * bc) * inv],
            [(ab * bc - b2 * ac) * inv, (ab * ac - a2 * bc) * inv, (a2 * b2 - ab * ab) * inv],
        ])
    }

    /// `BLI_quadric_to_vector_v3`.
    #[must_use]
    pub fn to_vector(&self) -> [f64; 3] {
        [self.ad, self.bd, self.cd]
    }

    /// `BLI_quadric_evaluate`: the sum of the squared distances of a point from the planes.
    #[must_use]
    pub fn evaluate(&self, [x, y, z]: [f64; 3]) -> f64 {
        (self.a2 * (x * x))
            + (self.ab * 2.0 * (x * y))
            + (self.ac * 2.0 * (x * z))
            + (self.ad * 2.0 * x)
            + (self.b2 * (y * y))
            + (self.bc * 2.0 * (y * z))
            + (self.bd * 2.0 * y)
            + (self.c2 * (z * z))
            + (self.cd * 2.0 * z)
            + self.d2
    }

    /// `BLI_quadric_optimize`: the point nearest to all planes, unless they have a direction in common
    /// (within `epsilon`).
    #[must_use]
    pub fn optimize(&self, epsilon: f64) -> Option<[f64; 3]> {
        let rows = self.tensor_inverse(epsilon)?;
        let [x, y, z] = self.to_vector();
        // `mul_m3_v3_db`.
        Some(rows.map(|[a, b, c]| -(a * x + b * y + c * z)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_planes_meet_in_a_point() {
        // x = 1, y = 2, z = -3, and one askew through the same point.
        let planes = [[1.0, 0.0, 0.0, -1.0], [0.0, 1.0, 0.0, -2.0], [0.0, 0.0, 1.0, 3.0], [0.6, 0.0, 0.8, 1.8]];
        let q = planes.map(Quadric::from_plane).into_iter().fold(Quadric::default(), Add::add);
        let at = q.optimize(1e-8).unwrap();
        assert!(at.iter().zip([1.0, 2.0, -3.0]).all(|(a, b)| (a - b).abs() < 1e-12), "{at:?}");
        assert!(q.evaluate(at).abs() < 1e-12);
        let off = q.evaluate([2.0, 2.0, -3.0]);
        assert!((off - 1.36).abs() < 1e-12, "{off}");
        assert!((q.scaled(0.5).evaluate([2.0, 2.0, -3.0]) - 0.68).abs() < 1e-12);
        assert_eq!(Quadric::from_plane([0.0, 0.0, 1.0, 0.0]).optimize(1e-8), None);
    }
}
