// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/math_base_inline.cc, math_base.cc,
// math_base_safe_inline.cc and BLI_math_base.hh (v5.3.1).

//! Scalar math. The order of the operations is the original's, so results are the same bits
//! wherever only `+ - * /` and square roots are involved.

use std::f32::consts::PI;

/// `sqrt3f`: the cube root, through `exp` and `log` in double precision.
pub fn sqrt3f(f: f32) -> f32 {
    if f == 0.0 {
        0.0
    } else if f < 0.0 {
        -((f64::from(-f).ln() / 3.0).exp() as f32)
    } else {
        (f64::from(f).ln() / 3.0).exp() as f32
    }
}

/// `sqrtf_signed`.
pub fn sqrtf_signed(f: f32) -> f32 {
    if f >= 0.0 { f.sqrt() } else { -(-f).sqrt() }
}

/// `interpf`: note the original's argument order, target first.
#[inline]
pub fn interpf(target: f32, origin: f32, fac: f32) -> f32 {
    (fac * target) + (1.0 - fac) * origin
}

/// `interpd`.
#[inline]
pub fn interpd(target: f64, origin: f64, fac: f64) -> f64 {
    (fac * target) + (1.0 - fac) * origin
}

/// `ratiof`: where `pos` lies between `min` and `max`.
pub fn ratiof(min: f32, max: f32, pos: f32) -> f32 {
    let range = max - min;
    if range == 0.0 { 0.0 } else { (pos - min) / range }
}

/// `is_power_of_2_i`.
pub fn is_power_of_2_i(n: i32) -> bool {
    n & n.wrapping_sub(1) == 0
}

/// `power_of_2_max_i`.
pub fn power_of_2_max_i(mut n: i32) -> i32 {
    if is_power_of_2_i(n) {
        return n;
    }
    while !is_power_of_2_i(n) {
        n &= n.wrapping_sub(1);
    }
    n.wrapping_mul(2)
}

/// `power_of_2_min_i`.
pub fn power_of_2_min_i(mut n: i32) -> i32 {
    while !is_power_of_2_i(n) {
        n &= n.wrapping_sub(1);
    }
    n
}

/// `power_of_2_max_u`.
pub fn power_of_2_max_u(x: u32) -> u32 {
    let mut x = x.wrapping_sub(1);
    for s in [1, 2, 4, 8, 16] {
        x |= x >> s;
    }
    x.wrapping_add(1)
}

/// `log2_floor_u` (0 for 0).
pub fn log2_floor_u(x: u32) -> u32 {
    x.checked_ilog2().unwrap_or(0)
}

/// `log2_ceil_u`.
pub fn log2_ceil_u(x: u32) -> u32 {
    if x & x.wrapping_sub(1) == 0 { log2_floor_u(x) } else { log2_floor_u(x) + 1 }
}

/// `round_fl_to_int`: half rounds up (towards +infinity), not away from zero.
#[inline]
pub fn round_fl_to_int(a: f32) -> i32 {
    (a + 0.5).floor() as i32
}

/// `round_fl_to_uchar_clamp`.
#[inline]
pub fn round_fl_to_uchar_clamp(a: f32) -> u8 {
    (a + 0.5).floor() as u8
}

/// `round_db_to_int_clamp`.
#[inline]
pub fn round_db_to_int_clamp(a: f64) -> i32 {
    (a + 0.5).floor() as i32
}

/// `round_to_even`: to the nearest even number.
pub fn round_to_even(f: f32) -> f32 {
    (f * 0.5).round() * 2.0
}

/// `divide_round_i` (0 for a zero divisor).
pub fn divide_round_i(a: i32, b: i32) -> i32 {
    (2 * a + b).checked_div(2 * b).unwrap_or(0)
}

/// `divide_floor_i`: rounds towards negative infinity (0 for a zero divisor).
pub fn divide_floor_i(a: i32, b: i32) -> i32 {
    let (Some(d), Some(r)) = (a.checked_div(b), a.checked_rem(b)) else { return 0 };
    if r != 0 { d - i32::from((a < 0) != (b < 0)) } else { d }
}

/// `divide_ceil_u` (0 for a zero divisor).
pub fn divide_ceil_u(a: u32, b: u32) -> u32 {
    (a + b).saturating_sub(1).checked_div(b).unwrap_or(0)
}

/// `ceil_to_multiple_u`.
pub fn ceil_to_multiple_u(a: u32, b: u32) -> u32 {
    divide_ceil_u(a, b) * b
}

/// `mod_i`: never negative (0 for a zero divisor).
pub fn mod_i(i: i32, n: i32) -> i32 {
    i.checked_rem(n).and_then(|r| (r + n).checked_rem(n)).unwrap_or(0)
}

/// `floored_fmod`, `math::floored_mod`.
pub fn floored_fmod(f: f32, n: f32) -> f32 {
    f - n * (f / n).floor()
}

/// `fractf`.
#[inline]
pub fn fractf(a: f32) -> f32 {
    a - a.floor()
}

/// `wrapf`.
pub fn wrapf(value: f32, max: f32, min: f32) -> f32 {
    let range = max - min;
    if range != 0.0 { value - (range * ((value - min) / range).floor()) } else { min }
}

/// `pingpongf`.
pub fn pingpongf(value: f32, scale: f32) -> f32 {
    if scale == 0.0 {
        return 0.0;
    }
    (fractf((value - scale) / (scale * 2.0)) * scale * 2.0 - scale).abs()
}

/// `min_ff`: the second argument when either is not a number (`f32::min` takes the other one).
#[inline]
pub fn min_ff(a: f32, b: f32) -> f32 {
    if a < b { a } else { b }
}

/// `max_ff`: as [`min_ff`] for numbers that are not.
#[inline]
pub fn max_ff(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

/// `std::min` as the C++ side uses it: the first argument when either is not a number.
#[inline]
pub fn std_min(a: f32, b: f32) -> f32 {
    if b < a { b } else { a }
}

/// `std::max`: the first argument when either is not a number.
#[inline]
pub fn std_max(a: f32, b: f32) -> f32 {
    if a < b { b } else { a }
}

/// `smoothminf`.
pub fn smoothminf(a: f32, b: f32, c: f32) -> f32 {
    if c != 0.0 {
        let h = max_ff(c - (a - b).abs(), 0.0) / c;
        return min_ff(a, b) - h * h * h * c * (1.0 / 6.0);
    }
    min_ff(a, b)
}

/// `smoothstep`.
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    if x < edge0 {
        0.0
    } else if x >= edge1 {
        1.0
    } else {
        let t = (x - edge0) / (edge1 - edge0);
        (3.0 - 2.0 * t) * (t * t)
    }
}

/// `clamp_f`, `CLAMP`: a value that is not a number stays so.
#[inline]
pub fn clamp_f(value: f32, min: f32, max: f32) -> f32 {
    if value > max {
        max
    } else if value < min {
        min
    } else {
        value
    }
}

/// `clamp_i`.
#[inline]
pub fn clamp_i(value: i32, min: i32, max: i32) -> i32 {
    value.max(min).min(max)
}

/// `compare_ff`.
#[inline]
pub fn compare_ff(a: f32, b: f32, max_diff: f32) -> bool {
    (a - b).abs() <= max_diff
}

/// `ulp_diff_ff`: how many floats lie between two floats; `u32::MAX` when one is not a number.
pub fn ulp_diff_ff(a: f32, b: f32) -> u32 {
    const SIGN: u32 = 0x8000_0000;
    const INFINITY: u32 = 0x7F80_0000;
    let (a, b) = (a.to_bits(), b.to_bits());
    let (a_abs, b_abs) = (a & !SIGN, b & !SIGN);
    if a_abs > INFINITY || b_abs > INFINITY {
        return u32::MAX;
    }
    if a & SIGN == b & SIGN { a_abs.abs_diff(b_abs) } else { a_abs + b_abs }
}

/// `compare_ff_relative`: within `max_diff`, or within `max_ulps` floats of each other.
pub fn compare_ff_relative(a: f32, b: f32, max_diff: f32, max_ulps: u32) -> bool {
    (a - b).abs() <= max_diff || ulp_diff_ff(a, b) <= max_ulps
}

/// `compare_threshold_relative`: whether the values differ by *more* than the threshold.
pub fn compare_threshold_relative(value1: f32, value2: f32, thresh: f32) -> bool {
    let abs_diff = (value1 - value2).abs();
    if value2.abs() < 1.0 { abs_diff > thresh } else { abs_diff > thresh * value2.abs() }
}

/// `increment_ulp`: the next float up; infinities and values that are not numbers stay.
pub fn increment_ulp(value: f32) -> f32 {
    if value.is_finite() { value.next_up() } else { value }
}

/// `decrement_ulp`: the next float down; infinities and values that are not numbers stay.
pub fn decrement_ulp(value: f32) -> f32 {
    if value.is_finite() { value.next_down() } else { value }
}

/// `signf`: 1 for zero, also for minus zero.
#[inline]
pub fn signf(f: f32) -> f32 {
    if f < 0.0 { -1.0 } else { 1.0 }
}

/// `compatible_signf`, `math::sign`: 0 for zero.
pub fn compatible_signf(f: f32) -> f32 {
    if f > 0.0 {
        1.0
    } else if f < 0.0 {
        -1.0
    } else {
        0.0
    }
}

/// `signum_i_ex`.
pub fn signum_i_ex(a: f32, eps: f32) -> i32 {
    if a > eps {
        1
    } else if a < -eps {
        -1
    } else {
        0
    }
}

/// `signum_i`.
pub fn signum_i(a: f32) -> i32 {
    signum_i_ex(a, 0.0)
}

/// `integer_digits_f`.
pub fn integer_digits_f(f: f32) -> i32 {
    integer_digits_d(f64::from(f))
}

/// `integer_digits_d`.
pub fn integer_digits_d(d: f64) -> i32 {
    if d == 0.0 { 0 } else { d.abs().log10().floor() as i32 + 1 }
}

/// `unit_float_to_uchar_clamp`.
#[inline]
pub fn unit_float_to_uchar_clamp(val: f32) -> u8 {
    if val <= 0.0 {
        0
    } else if val > (1.0 - 0.5 / 255.0) {
        255
    } else {
        ((255.0 * val) + 0.5) as u8
    }
}

/// `unit_float_to_ushort_clamp`.
pub fn unit_float_to_ushort_clamp(val: f32) -> u16 {
    if val >= 1.0 - 0.5 / 65535.0 {
        65535
    } else if val <= 0.0 {
        0
    } else {
        (val * 65535.0 + 0.5) as u16
    }
}

/// `unit_ushort_to_uchar`.
pub fn unit_ushort_to_uchar(val: u16) -> u8 {
    if val >= 65535 - 128 { 255 } else { ((val + 128) >> 8) as u8 }
}

/// `pow_i`: integer power by squaring; overflow wraps, as the original's does in practice.
pub fn pow_i(mut base: i32, mut exp: i32) -> i32 {
    let mut result = 1i32;
    while exp > 0 {
        if exp & 1 != 0 {
            result = result.wrapping_mul(base);
        }
        exp >>= 1;
        base = base.wrapping_mul(base);
    }
    result
}

/// `double_round`: round half to even at `ndigits` decimals (Python's `round`).
pub fn double_round(x: f64, ndigits: i32) -> f64 {
    let pow1 = 10f64.powf(f64::from(ndigits.unsigned_abs()));
    let y = if ndigits >= 0 { x * pow1 } else { x / pow1 };
    if ndigits >= 0 && !y.is_finite() {
        return x;
    }
    let mut z = y.round();
    if (y - z).abs() == 0.5 {
        z = 2.0 * (y / 2.0).round();
    }
    if ndigits >= 0 { z / pow1 } else { z * pow1 }
}

/// `floor_power_of_10`.
pub fn floor_power_of_10(f: f32) -> f32 {
    if f != 0.0 { 1.0 / 10f32.powf((1.0 / f).log10().ceil()) } else { 0.0 }
}

/// `ceil_power_of_10`.
pub fn ceil_power_of_10(f: f32) -> f32 {
    if f != 0.0 { 1.0 / 10f32.powf((1.0 / f).log10().floor()) } else { 0.0 }
}

/// `safe_divide`: 0 for a zero divisor.
#[inline]
pub fn safe_divide(a: f32, b: f32) -> f32 {
    if b != 0.0 { a / b } else { 0.0 }
}

/// `safe_modf`, `math::safe_mod`: `fmod`, 0 for a zero divisor.
pub fn safe_modf(a: f32, b: f32) -> f32 {
    if b != 0.0 { a % b } else { 0.0 }
}

/// `safe_floored_modf`.
pub fn safe_floored_modf(a: f32, b: f32) -> f32 {
    if b != 0.0 { floored_fmod(a, b) } else { 0.0 }
}

/// `safe_logf`: 0 outside the function's domain.
pub fn safe_logf(a: f32, base: f32) -> f32 {
    if a > 0.0 && base > 0.0 { safe_divide(a.ln(), base.ln()) } else { 0.0 }
}

/// `safe_sqrtf`.
#[inline]
pub fn safe_sqrtf(a: f32) -> f32 {
    max_ff(a, 0.0).sqrt()
}

/// `safe_inverse_sqrtf`.
pub fn safe_inverse_sqrtf(a: f32) -> f32 {
    if a > 0.0 { 1.0 / a.sqrt() } else { 0.0 }
}

/// `safe_asinf`: clamped to the function's domain.
pub fn safe_asinf(a: f32) -> f32 {
    if a <= -1.0 {
        -std::f32::consts::FRAC_PI_2
    } else if a >= 1.0 {
        std::f32::consts::FRAC_PI_2
    } else {
        a.asin()
    }
}

/// `safe_acosf`, `math::safe_acos`: clamped to the function's domain.
pub fn safe_acosf(a: f32) -> f32 {
    if a <= -1.0 {
        PI
    } else if a >= 1.0 {
        0.0
    } else {
        a.acos()
    }
}

/// `safe_powf`: 0 where the power is not a real number.
pub fn safe_powf(base: f32, exponent: f32) -> f32 {
    if base < 0.0 && exponent != exponent.trunc() { 0.0 } else { base.powf(exponent) }
}

/// `math::interpolate`: note the order, `a` at 0.
#[inline]
pub fn interpolate(a: f32, b: f32, t: f32) -> f32 {
    a * (1.0 - t) + b * t
}

/// `math::midpoint` for integers: halfway from `a` to `b` without overflow, rounded towards `a`.
pub fn midpoint_i(a: i32, b: i32) -> i32 {
    let half = (a.abs_diff(b) / 2).cast_signed();
    if a > b { a.wrapping_sub(half) } else { a.wrapping_add(half) }
}

#[cfg(test)]
mod tests {
    // Ported from source/blender/blenlib/tests/BLI_math_base_test.cc and
    // BLI_math_base_safe_test.cc (v5.3.1), SPDX-FileCopyrightText: 2023 Blender Authors,
    // SPDX-License-Identifier: Apache-2.0.
    use super::*;

    /// The original's tests compare with `EXPECT_FLOAT_EQ`: within 4 floats.
    fn float_eq(a: f32, b: f32) {
        assert!(ulp_diff_ff(a, b) <= 4, "{a} {b}");
    }

    #[test]
    fn compare_ff_relative_normal() {
        let (f1, f2, f3, f4) = (1.999_999_9_f32, 2.0_f32, 2.000_000_5_f32, 2.1_f32);
        let max_diff = f32::EPSILON * 0.1;
        for (a, b, diff, ulps, want) in [
            (f1, f2, max_diff, 1, true),
            (f3, f2, max_diff, 2, true),
            (f3, f2, max_diff, 1, false),
            (f3, f2, -1.0, 1, false),
            (f3, f2, -1.0, 2, true),
            (f4, f2, max_diff, 64, false),
            (f1, f3, max_diff, 64, true),
        ] {
            assert_eq!(compare_ff_relative(a, b, diff, ulps), want, "{a} {b} {ulps}");
            assert_eq!(compare_ff_relative(b, a, diff, ulps), want, "{b} {a} {ulps}");
        }
    }

    #[test]
    fn compare_ff_relative_zero() {
        let (f0, f1, fn0, fn1) = (0.0f32, f32::from_bits(3), -0.0f32, -f32::from_bits(2));
        let max_diff = f32::EPSILON * 0.1;
        for (a, b, diff, ulps, want) in [
            (f0, f1, -1.0, 3, true),
            (f0, f1, -1.0, 2, false),
            (f0, f1, max_diff, 2, true),
            (fn0, f1, -1.0, 3, true),
            (fn0, f1, -1.0, 2, false),
            (fn0, f1, max_diff, 2, true),
            (fn0, fn1, -1.0, 2, true),
            (fn0, fn1, -1.0, 1, false),
            (fn0, fn1, max_diff, 1, true),
            (f0, fn1, -1.0, 2, true),
            (f0, fn1, -1.0, 1, false),
            (f0, fn1, max_diff, 1, true),
            (fn0, f0, -1.0, 0, true),
        ] {
            assert_eq!(compare_ff_relative(a, b, diff, ulps), want, "{a:e} {b:e} {ulps}");
            assert_eq!(compare_ff_relative(b, a, diff, ulps), want, "{b:e} {a:e} {ulps}");
        }
    }

    #[test]
    fn ulp_diff() {
        for (a, b, want) in [
            (0.0, 0.0, 0),
            (0.0, -0.0, 0),
            (-0.0, -0.0, 0),
            (1.0, 1.0, 0),
            (1.0, 2.0, 1 << 23),
            (2.0, 4.0, 1 << 23),
            (-1.0, -2.0, 1 << 23),
            (-2.0, -4.0, 1 << 23),
            (-1.0, 1.0, 0x7F00_0000),
            (0.0, 1.0, 0x3F80_0000),
            (-0.0, 1.0, 0x3F80_0000),
            (0.0, -1.0, 0x3F80_0000),
            (-0.0, -1.0, 0x3F80_0000),
            (f32::INFINITY, f32::NEG_INFINITY, 0xFF00_0000),
            (f32::NAN, f32::NAN, u32::MAX),
            (f32::NAN, 1.0, u32::MAX),
            (1.0, f32::NAN, u32::MAX),
            (-f32::NAN, 1.0, u32::MAX),
            (1.0, -f32::NAN, u32::MAX),
        ] {
            assert_eq!(ulp_diff_ff(a, b), want, "{a} {b}");
        }
    }

    #[test]
    fn logs_and_powers() {
        let floors = [0, 0, 1, 1, 2, 2, 2, 2, 3, 3];
        let ceils = [0, 0, 1, 2, 2, 3, 3, 3, 3, 4];
        for (i, (f, c)) in floors.into_iter().zip(ceils).enumerate() {
            assert_eq!((log2_floor_u(i as u32), log2_ceil_u(i as u32)), (f, c), "{i}");
        }
        assert_eq!((log2_floor_u(123_456), log2_ceil_u(123_456)), (16, 17));
        assert_eq!((ceil_power_of_10(0.0), ceil_power_of_10(1.0), ceil_power_of_10(1e-6)), (0.0, 1.0, 1e-6));
        assert!((ceil_power_of_10(100.1) - 1000.0).abs() < 1e-4 && (ceil_power_of_10(99.9) - 100.0).abs() < 1e-4);
        assert_eq!((floor_power_of_10(0.0), floor_power_of_10(1.0), floor_power_of_10(1e-6)), (0.0, 1.0, 1e-6));
        assert!((floor_power_of_10(100.1) - 100.0).abs() < 1e-4 && (floor_power_of_10(99.9) - 10.0).abs() < 1e-4);
        assert_eq!((power_of_2_max_i(5), power_of_2_min_i(5), power_of_2_max_u(5), pow_i(3, 5)), (8, 4, 8, 243));
    }

    #[test]
    fn safe_functions() {
        for (b, e, want) in [
            (4.0, 3.0, 64.0),
            (3.2, 5.6, 674.279_4),
            (4.0, -2.0, 0.0625),
            (6.0, -3.2, 0.003_235_311),
            (-4.0, 6.0, 4096.0),
            (-3.0, 5.5, 0.0),
            (-2.5, -4.0, 0.0256),
            (-3.7, -4.5, 0.0),
        ] {
            float_eq(safe_powf(b, e), want);
        }
        for (a, b, want) in [
            (3.4, 2.2, 1.2),
            (3.4, -2.2, 1.2),
            (-3.4, -2.2, -1.2),
            (-3.4, 0.0, 0.0),
            (0.0, 3.0, 0.0),
            (55.0, 10.0, 5.0),
        ] {
            float_eq(safe_modf(a, b), want);
        }
        for (a, b, want) in
            [(3.3, 2.5, 1.302_995_2), (0.0, 3.0, 0.0), (3.0, 0.0, 0.0), (-2.0, 4.3, 0.0), (2.0, -4.3, 0.0)]
        {
            float_eq(safe_logf(a, b), want);
        }
    }

    #[test]
    fn integers() {
        for (a, b, floor, modulo) in [(7, 3, 2, 1), (-7, 3, -3, 2), (6, 3, 2, 0), (-6, 3, -2, 0), (5, 0, 0, 0)] {
            assert_eq!((divide_floor_i(a, b), mod_i(a, b)), (floor, modulo), "{a} {b}");
        }
        assert_eq!((midpoint_i(-5, 2), midpoint_i(2, -5), midpoint_i(i32::MIN, i32::MAX)), (-2, -1, -1));
        // Halves go to the even neighbour, judged after scaling (so 2.675 is one, unlike in Python).
        assert_eq!(double_round(2.675, 2), 2.68);
        assert_eq!((double_round(0.5, 0), double_round(1.5, 0), double_round(125.0, -1)), (0.0, 2.0, 120.0));
    }
}
