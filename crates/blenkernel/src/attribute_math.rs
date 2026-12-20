// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/BKE_attribute_math.hh and intern/attribute_math.cc (v5.3.1).

//! How values of each attribute type are mixed. The types are told apart by a marker ([`Kind`]), as
//! several keep the same four floats and mix them differently.

use blenlib::Float4x4;
use blenlib::math_quaternion as quaternion;
use blenlib::math_vector_types::{interpolate, length};

/// One attribute type.
pub trait Kind {
    type Value: Copy + Default + Send + Sync + 'static;
    /// What values are added up in.
    type Sum: Copy;
    const ZERO: Self::Sum;
    /// What nothing mixed gives.
    const DEFAULT: Self::Value;

    /// `sum + value * weight`, as the mixers add.
    fn add(sum: Self::Sum, value: Self::Value, weight: f32) -> Self::Sum;
    /// The sum times `factor`, as a value.
    fn finish(sum: Self::Sum, factor: f32) -> Self::Value;
    /// `mix2`.
    fn mix2(factor: f32, a: Self::Value, b: Self::Value) -> Self::Value;
    /// `mix4`.
    fn mix4(weights: [f32; 4], values: [Self::Value; 4]) -> Self::Value;
    /// Half of that, for Catmull-Rom curves.
    fn half_mix4(weights: [f32; 4], values: [Self::Value; 4]) -> Self::Value {
        Self::mix4(weights.map(|w| w * 0.5), values)
    }
}

fn combine<const N: usize>([a, b, c, d]: [f32; 4], [v0, v1, v2, v3]: [[f32; N]; 4]) -> [f32; N] {
    let mut out = v0;
    for ((((o, x), y), z), w) in out.iter_mut().zip(v0).zip(v1).zip(v2).zip(v3) {
        *o = a * x + b * y + c * z + d * w;
    }
    out
}

// The last word of each: whether `half_mix4` halves the result, not the weights.
macro_rules! floats {
    ($($(#[$doc:meta])* $kind:ident, $n:literal, $default:expr, $halve:literal;)+) => {$(
        $(#[$doc])*
        pub struct $kind;

        impl Kind for $kind {
            type Value = [f32; $n];
            type Sum = [f32; $n];
            const ZERO: Self::Sum = [0.0; $n];
            const DEFAULT: Self::Value = $default;

            fn add(mut sum: Self::Sum, value: Self::Value, weight: f32) -> Self::Sum {
                sum.iter_mut().zip(value).for_each(|(s, v)| *s += v * weight);
                sum
            }
            fn finish(sum: Self::Sum, factor: f32) -> Self::Value {
                sum.map(|s| s * factor)
            }
            fn mix2(factor: f32, a: Self::Value, b: Self::Value) -> Self::Value {
                interpolate(a, b, factor)
            }
            fn mix4(weights: [f32; 4], values: [Self::Value; 4]) -> Self::Value {
                combine(weights, values)
            }
            fn half_mix4(weights: [f32; 4], values: [Self::Value; 4]) -> Self::Value {
                if $halve { combine(weights, values).map(|x| 0.5 * x) } else { combine(weights.map(|w| w * 0.5), values) }
            }
        }
    )+};
}

floats! {
    Float2, 2, [0.0; 2], true;
    Float3, 3, [0.0; 3], true;
    Float4, 4, [0.0; 4], false;
    /// Black where nothing is mixed, not clear.
    ColorFloat, 4, [0.0, 0.0, 0.0, 1.0], false;
}

macro_rules! scalars {
    ($($(#[$doc:meta])* $kind:ident, $t:ty, $sum:ty, $halve:literal, $to:expr, $from:expr;)+) => {$(
        $(#[$doc])*
        pub struct $kind;

        impl Kind for $kind {
            type Value = $t;
            type Sum = $sum;
            const ZERO: Self::Sum = 0.0;
            const DEFAULT: Self::Value = 0 as $t;

            fn add(sum: Self::Sum, value: Self::Value, weight: f32) -> Self::Sum {
                sum + <$sum>::from(value) * <$sum>::from(weight)
            }
            fn finish(sum: Self::Sum, factor: f32) -> Self::Value {
                $from(sum * <$sum>::from(factor))
            }
            fn mix2(factor: f32, a: Self::Value, b: Self::Value) -> Self::Value {
                $to((1.0 - factor) * a as f32 + factor * b as f32)
            }
            fn mix4(weights: [f32; 4], values: [Self::Value; 4]) -> Self::Value {
                let [x] = combine(weights, values.map(|v| [v as f32]));
                $to(x)
            }
            fn half_mix4(weights: [f32; 4], values: [Self::Value; 4]) -> Self::Value {
                if $halve {
                    let [x] = combine(weights, values.map(|v| [v as f32]));
                    $to(0.5 * x)
                } else {
                    Self::mix4(weights.map(|w| w * 0.5), values)
                }
            }
        }
    )+};
}

scalars! {
    Float, f32, f32, true, |x: f32| x, |x: f32| x;
    Int32, i32, f64, false, |x: f32| x.round() as i32, |x: f64| x.round() as i32;
    Int8, i8, f32, false, |x: f32| x.round() as i8, |x: f32| x.round() as i8;
    /// True from a half on.
    Bool, u8, f32, false, |x: f32| u8::from(x >= 0.5), |x: f32| u8::from(x >= 0.5);
}

macro_rules! int_pairs {
    ($($kind:ident, $t:ty, $sum:ty;)+) => {$(
        pub struct $kind;

        impl Kind for $kind {
            type Value = [$t; 2];
            type Sum = [$sum; 2];
            const ZERO: Self::Sum = [0.0; 2];
            const DEFAULT: Self::Value = [0; 2];

            fn add([x, y]: Self::Sum, [vx, vy]: Self::Value, weight: f32) -> Self::Sum {
                let w = <$sum>::from(weight);
                [x + <$sum>::from(vx) * w, y + <$sum>::from(vy) * w]
            }
            fn finish(sum: Self::Sum, factor: f32) -> Self::Value {
                sum.map(|s| (s * <$sum>::from(factor)).round() as $t)
            }
            /// (The original cuts off both products, and doesn't round.)
            fn mix2(factor: f32, [ax, ay]: Self::Value, [bx, by]: Self::Value) -> Self::Value {
                let mix = |a: $t, b: $t| {
                    ((a as f32 * (1.0 - factor)) as $t).wrapping_add((b as f32 * factor) as $t)
                };
                [mix(ax, bx), mix(ay, by)]
            }
            fn mix4(weights: [f32; 4], values: [Self::Value; 4]) -> Self::Value {
                combine(weights, values.map(|v| v.map(|x| x as f32))).map(|x| x as $t)
            }
        }
    )+};
}

int_pairs! {
    Int32_2D, i32, f64;
    Int16_2D, i16, f32;
}

/// Four bytes; mixed as they are.
pub struct ColorByte;

impl Kind for ColorByte {
    type Value = [u8; 4];
    type Sum = [f32; 4];
    const ZERO: Self::Sum = [0.0; 4];
    const DEFAULT: Self::Value = [0, 0, 0, 255];

    fn add(sum: Self::Sum, value: Self::Value, weight: f32) -> Self::Sum {
        Float4::add(sum, value.map(f32::from), weight)
    }
    fn finish(sum: Self::Sum, factor: f32) -> Self::Value {
        sum.map(|s| (s * factor) as u8)
    }
    fn mix2(factor: f32, a: Self::Value, b: Self::Value) -> Self::Value {
        interpolate(a.map(f32::from), b.map(f32::from), factor).map(|x| x.round() as u8)
    }
    fn mix4(weights: [f32; 4], values: [Self::Value; 4]) -> Self::Value {
        combine(weights, values.map(|v| v.map(f32::from))).map(|x| x as u8)
    }
}

/// Rotations, `[w, x, y, z]`; mixed as axes whose length is the angle.
pub struct Quaternion;

impl Kind for Quaternion {
    type Value = [f32; 4];
    type Sum = [f32; 3];
    const ZERO: Self::Sum = [0.0; 3];
    /// (Not a rotation, but what the original's mixer leaves where there is nothing to mix.)
    const DEFAULT: Self::Value = [0.0; 4];

    fn add(sum: Self::Sum, value: Self::Value, weight: f32) -> Self::Sum {
        Float3::add(sum, quaternion::to_expmap(value), weight)
    }
    fn finish(sum: Self::Sum, factor: f32) -> Self::Value {
        quaternion::from_expmap(sum.map(|s| s * factor))
    }
    fn mix2(factor: f32, a: Self::Value, b: Self::Value) -> Self::Value {
        quaternion::interpolate(a, b, factor)
    }
    fn mix4(weights: [f32; 4], values: [Self::Value; 4]) -> Self::Value {
        quaternion::from_expmap(combine(weights, values.map(quaternion::to_expmap)))
    }
}

/// Matrices; location, rotation and scale are mixed apart.
pub struct Matrix;

impl Matrix {
    fn parts(m: [[f32; 4]; 4]) -> [[f32; 3]; 3] {
        let (location, rotation, scale) = quaternion::to_loc_rot_scale_safe(&Float4x4(m));
        [location, quaternion::to_expmap(rotation), scale]
    }

    fn joined([location, rotation, scale]: [[f32; 3]; 3]) -> [[f32; 4]; 4] {
        quaternion::from_loc_rot_scale(location, quaternion::from_expmap(rotation), scale).0
    }
}

impl Kind for Matrix {
    type Value = [[f32; 4]; 4];
    type Sum = [[f32; 3]; 3];
    const ZERO: Self::Sum = [[0.0; 3]; 3];
    const DEFAULT: Self::Value = Float4x4::IDENTITY.0;

    fn add(mut sum: Self::Sum, value: Self::Value, weight: f32) -> Self::Sum {
        sum.iter_mut().zip(Self::parts(value)).for_each(|(s, part)| *s = Float3::add(*s, part, weight));
        sum
    }
    fn finish(sum: Self::Sum, factor: f32) -> Self::Value {
        Self::joined(sum.map(|part| part.map(|x| x * factor)))
    }
    fn mix2(factor: f32, a: Self::Value, b: Self::Value) -> Self::Value {
        quaternion::interpolate_matrix(&Float4x4(a), &Float4x4(b), factor).0
    }
    /// (The original takes the rotations of these as they are, without taking the scale out.)
    fn mix4(weights: [f32; 4], values: [Self::Value; 4]) -> Self::Value {
        let parts = |m: Self::Value| {
            let m = Float4x4(m);
            let axes = m.to_3x3();
            [m.location(), quaternion::to_expmap(quaternion::from_matrix(&axes)), axes.0.map(length)]
        };
        let [[l0, r0, s0], [l1, r1, s1], [l2, r2, s2], [l3, r3, s3]] = values.map(parts);
        Self::joined([[l0, l1, l2, l3], [r0, r1, r2, r3], [s0, s1, s2, s3]].map(|parts| combine(weights, parts)))
    }
}

/// `DefaultMixer`: the mean of the values by their weights.
pub fn mix<K: Kind>(values: impl IntoIterator<Item = (K::Value, f32)>) -> K::Value {
    let (sum, total) = values.into_iter().fold((K::ZERO, 0.0), |(sum, total), (v, w)| (K::add(sum, v, w), total + w));
    if total > 0.0 { K::finish(sum, 1.0 / total) } else { K::DEFAULT }
}

/// Runs a piece of code for the type an attribute has: `$K` is its [`Kind`], `$v` the values, and the
/// `Vec` of new values it gives becomes [`AttrValues`](crate::attribute_storage::AttrValues) again.
macro_rules! map_attr_values {
    ($values:expr, $K:ident, $v:ident => $body:expr) => {{
        use $crate::attribute_math as kinds;
        use $crate::attribute_storage::AttrValues;
        macro_rules! run {
            ($name:ident, $kind:ident, $values_of:ident) => {{
                type $K = kinds::$kind;
                let $v = &$values_of[..];
                AttrValues::$name(::std::borrow::Cow::Owned($body))
            }};
        }
        match $values {
            AttrValues::Bool(v) => run!(Bool, Bool, v),
            AttrValues::Int8(v) => run!(Int8, Int8, v),
            AttrValues::Int16_2D(v) => run!(Int16_2D, Int16_2D, v),
            AttrValues::Int32(v) => run!(Int32, Int32, v),
            AttrValues::Int32_2D(v) => run!(Int32_2D, Int32_2D, v),
            AttrValues::Float(v) => run!(Float, Float, v),
            AttrValues::Float2(v) => run!(Float2, Float2, v),
            AttrValues::Float3(v) => run!(Float3, Float3, v),
            AttrValues::Float4x4(v) => run!(Float4x4, Matrix, v),
            AttrValues::ColorByte(v) => run!(ColorByte, ColorByte, v),
            AttrValues::ColorFloat(v) => run!(ColorFloat, ColorFloat, v),
            AttrValues::Quaternion(v) => run!(Quaternion, Quaternion, v),
            AttrValues::Float4(v) => run!(Float4, Float4, v),
        }
    }};
}
pub(crate) use map_attr_values;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_numbers_are_rounded_as_the_original_does() {
        assert_eq!(Int32::mix2(0.5, 1, 2), 2);
        assert_eq!(Int32::mix2(0.5, -1, -2), -2);
        assert_eq!(Int8::mix2(0.25, 10, 20), 13);
        // Pairs are cut off, each product by itself.
        assert_eq!(Int32_2D::mix2(0.5, [1, 5], [2, 9]), [1, 6]);
        assert_eq!(mix::<Int32_2D>([([1, 5], 1.0), ([2, 9], 1.0)]), [2, 7]);
        assert_eq!(ColorByte::mix2(0.5, [0, 1, 2, 255], [1, 2, 4, 255]), [1, 2, 3, 255]);
        assert_eq!(mix::<ColorByte>([([0, 1, 2, 255], 1.0), ([1, 2, 4, 255], 1.0)]), [0, 1, 3, 255]);
        assert_eq!((Bool::mix2(0.5, 0, 1), Bool::mix2(0.4, 0, 1)), (1, 0));
    }

    #[test]
    fn nothing_mixed_gives_the_default() {
        assert_eq!(mix::<ColorFloat>([]), [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(mix::<Float3>([([1.0; 3], 0.0)]), [0.0; 3]);
        assert_eq!(mix::<Float3>([([1.0, 2.0, 3.0], 1.0), ([3.0, 2.0, 1.0], 3.0)]), [2.5, 2.0, 1.5]);
        assert_eq!(mix::<Quaternion>([]), [0.0; 4]);
    }
}
