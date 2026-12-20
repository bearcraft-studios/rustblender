// SPDX-FileCopyrightText: 2022 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/BLI_math_vector_types.hh and BLI_math_vector.hh (v5.3.1).

//! `VecBase` and the `blender::math` functions on vectors, for code ported from the original's C++
//! side. The functions work on plain arrays, so they serve both that and the C side's types.
//!
//! Beware of the near twins: [`normalize`] divides by the length, where the C side's
//! [`crate::normalize_v3`] multiplies by one over it. The results can differ in the last bit, and
//! each ported function must use the one its original uses.

use crate::math_vector::{NORMALIZE_LIMIT, cross_v3, sub_v3, zip2};
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// `VecBase<T, N>`: numbers with componentwise operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct VecBase<T, const N: usize>(pub [T; N]);

pub type Float2 = VecBase<f32, 2>;
pub type Float4 = VecBase<f32, 4>;
pub type Double2 = VecBase<f64, 2>;
pub type Double3 = VecBase<f64, 3>;
pub type Int2 = VecBase<i32, 2>;
pub type Int3 = VecBase<i32, 3>;
pub type Int4 = VecBase<i32, 4>;

impl<T: Copy + Default, const N: usize> Default for VecBase<T, N> {
    fn default() -> Self {
        Self([T::default(); N])
    }
}

impl<T, const N: usize> From<[T; N]> for VecBase<T, N> {
    fn from(v: [T; N]) -> Self {
        Self(v)
    }
}

impl<T, const N: usize> From<VecBase<T, N>> for [T; N] {
    fn from(v: VecBase<T, N>) -> Self {
        v.0
    }
}

impl<T: Copy, const N: usize> VecBase<T, N> {
    /// Every component the same.
    pub fn splat(v: T) -> Self {
        Self([v; N])
    }

    pub fn map<U>(self, f: impl FnMut(T) -> U) -> VecBase<U, N> {
        VecBase(self.0.map(f))
    }

    /// Component `i`, or `None` past the last one.
    pub fn get(&self, i: usize) -> Option<T> {
        self.0.get(i).copied()
    }
}

/// An operator between two vectors, and between a vector and a number.
///
/// The original also multiplies a vector of floats by a double (`v * std::numbers::pi`), which it rounds
/// once, after the product: write that as `v.map(|x| (f64::from(x) * PI) as f32)`.
macro_rules! vec_op {
    ($op:ident $f:ident, $assign:ident $g:ident) => {
        impl<T: Copy + Default + $op<Output = T>, const N: usize> $op for VecBase<T, N> {
            type Output = Self;
            #[inline]
            fn $f(self, b: Self) -> Self {
                Self(zip2(self.0, b.0, T::$f))
            }
        }
        impl<T: Copy + Default + $op<Output = T>, const N: usize> $op<T> for VecBase<T, N> {
            type Output = Self;
            #[inline]
            fn $f(self, b: T) -> Self {
                Self(self.0.map(|a| T::$f(a, b)))
            }
        }
        impl<T: Copy + Default + $op<Output = T>, const N: usize> $assign for VecBase<T, N> {
            #[inline]
            fn $g(&mut self, b: Self) {
                *self = $op::$f(*self, b);
            }
        }
        impl<T: Copy + Default + $op<Output = T>, const N: usize> $assign<T> for VecBase<T, N> {
            #[inline]
            fn $g(&mut self, b: T) {
                *self = $op::$f(*self, b);
            }
        }
    };
}

vec_op!(Add add, AddAssign add_assign);
vec_op!(Sub sub, SubAssign sub_assign);
vec_op!(Mul mul, MulAssign mul_assign);
vec_op!(Div div, DivAssign div_assign);

impl<T: Copy + Neg<Output = T>, const N: usize> Neg for VecBase<T, N> {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self(self.0.map(T::neg))
    }
}

/// `math::dot`: the products added from the first on.
#[inline]
pub fn dot<const N: usize>(a: [f32; N], b: [f32; N]) -> f32 {
    let mut products = a.iter().zip(&b).map(|(x, y)| x * y);
    let first = products.next().unwrap_or(0.0);
    products.fold(first, |s, p| s + p)
}

/// `math::length_squared`.
#[inline]
pub fn length_squared<const N: usize>(a: [f32; N]) -> f32 {
    dot(a, a)
}

/// `math::length`.
#[inline]
pub fn length<const N: usize>(a: [f32; N]) -> f32 {
    length_squared(a).sqrt()
}

/// `math::distance`.
pub fn distance<const N: usize>(a: [f32; N], b: [f32; N]) -> f32 {
    length(zip2(a, b, |x: f32, y: f32| x - y))
}

/// `math::normalize_and_get_length`: a zero vector stays zero.
#[inline]
pub fn normalize_and_get_length<const N: usize>(a: [f32; N]) -> ([f32; N], f32) {
    let len_sq = length_squared(a);
    if len_sq > NORMALIZE_LIMIT {
        let len = len_sq.sqrt();
        (a.map(|x| x / len), len)
    } else {
        ([0.0; N], 0.0)
    }
}

/// `math::normalize`.
#[inline]
pub fn normalize<const N: usize>(a: [f32; N]) -> [f32; N] {
    normalize_and_get_length(a).0
}

/// `math::cross_high_precision`: the products in double precision.
pub fn cross_high_precision(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    let (a, b) = (a.map(f64::from), b.map(f64::from));
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]].map(|x| x as f32)
}

/// `math::normal_tri`: divides where [`crate::math_geom::normal_tri_v3`] multiplies.
pub fn normal_tri(v1: [f32; 3], v2: [f32; 3], v3: [f32; 3]) -> [f32; 3] {
    normalize(cross_v3(sub_v3(v1, v2), sub_v3(v2, v3)))
}

/// `math::reflect`.
pub fn reflect<const N: usize>(incident: [f32; N], normal: [f32; N]) -> [f32; N] {
    let f = (2.0 * f64::from(dot(normal, incident))) as f32;
    zip2(incident, normal, |i: f32, n: f32| i - f * n)
}

/// `math::refract`.
pub fn refract<const N: usize>(incident: [f32; N], normal: [f32; N], eta: f32) -> [f32; N] {
    let dot_ni = dot(normal, incident);
    let k = 1.0 - eta * eta * (1.0 - dot_ni * dot_ni);
    if k < 0.0 {
        return [0.0; N];
    }
    let f = eta * dot_ni + k.sqrt();
    zip2(incident, normal, |i: f32, n: f32| eta * i - f * n)
}

/// `math::project`.
pub fn project<const N: usize>(p: [f32; N], v_proj: [f32; N]) -> [f32; N] {
    if v_proj.iter().all(|&x| x == 0.0) {
        return [0.0; N];
    }
    let f = dot(p, v_proj) / dot(v_proj, v_proj);
    v_proj.map(|x| x * f)
}

/// `math::interpolate`: `a * (1 - t) + b * t`.
#[inline]
pub fn interpolate<const N: usize>(a: [f32; N], b: [f32; N], t: f32) -> [f32; N] {
    zip2(a, b, |x: f32, y: f32| x * (1.0 - t) + y * t)
}

/// `math::midpoint`.
pub fn midpoint<const N: usize>(a: [f32; N], b: [f32; N]) -> [f32; N] {
    zip2(a, b, |x: f32, y: f32| (x + y) * 0.5)
}

/// `math::faceforward`.
pub fn faceforward<const N: usize>(vector: [f32; N], incident: [f32; N], reference: [f32; N]) -> [f32; N] {
    if dot(reference, incident) < 0.0 { vector } else { vector.map(|x| -x) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operators_work_on_components() {
        let (a, b) = (Int3::from([1, 2, 3]), Int3::splat(4));
        assert_eq!(
            (a + b, a * b - a, -a, b / 2),
            ([5, 6, 7].into(), [3, 6, 9].into(), [-1, -2, -3].into(), Int3::splat(2))
        );
        let mut c = VecBase([1.0f32, 2.0]);
        c += VecBase([0.5, 0.5]);
        c *= 2.0;
        assert_eq!(c, VecBase([3.0, 5.0]));
    }

    #[test]
    fn light_bends_and_bounces() {
        let (down, up) = ([0.6f32, 0.0, -0.8], [0.0, 0.0, 1.0]);
        assert!(distance(reflect(down, up), [0.6, 0.0, 0.8]) < 1e-6);
        assert!(distance(refract(down, up, 1.0), down) < 1e-6);
        assert_eq!(refract([0.8, 0.0, -0.6], up, 2.0), [0.0; 3]);
        assert_eq!(project(down, up), [0.0, 0.0, -0.8]);
        assert_eq!(normalize([0.0f32; 3]), [0.0; 3]);
        assert_eq!(faceforward(up, down, up), up);
    }
}
