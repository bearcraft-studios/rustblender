// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/math_color.cc (v5.3.1): `srgb_to_linearrgb_v3_v3`
// with `_bli_math_fastpow24`, its fast `pow(x, 2.4)`, one component at a time.

//! Colour conversions. The original converts whole colours with a fast approximation of the
//! power function, not with `powf`; its results are kept in files, so ours must be the same bits.

/// `_bli_math_fastpow`: a first guess at `arg^exp` from the bits of the float.
fn fastpow(exp: u32, e2coeff: u32, arg: f32) -> f32 {
    let r = arg * f32::from_bits(e2coeff);
    // `_mm_cvtepi32_ps` and `_mm_cvtps_epi32`: the bits as a number, scaled, and back (to the
    // nearest, ties to even).
    let r = r.to_bits().cast_signed() as f32 * f32::from_bits(exp);
    f32::from_bits((r.round_ties_even() as i32).cast_unsigned())
}

/// `_bli_math_improve_5throot_solution`: one Newton-Raphson step towards `x^(1/5)`.
fn improve_5throot(old: f32, x: f32) -> f32 {
    let old2 = old * old;
    let t = x / (old2 * old2);
    (4.0 * old + t) * (1.0 / 5.0)
}

/// `_bli_math_fastpow24`: `x^2.4`, for `1e-10 < x < 1e+10`.
fn fastpow24(arg: f32) -> f32 {
    // `x^(4/5)`, then refined as the fifth root of `x^4`.
    let mut x = fastpow(0x3F4C_CCCD, 0x4F55_A7FB, arg);
    let arg2 = arg * arg;
    let arg4 = arg2 * arg2;
    for _ in 0..3 {
        x = improve_5throot(x, arg4);
    }
    x * (x * x)
}

/// `srgb_to_linearrgb_v3_v3`.
#[must_use]
pub fn srgb_to_linearrgb_v3(srgb: [f32; 3]) -> [f32; 3] {
    srgb.map(|c| if c < 0.04045 { (c * (1.0 / 12.92)).max(0.0) } else { fastpow24((c + 0.055) * (1.0 / 1.055)) })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Greys of the default palette (sRGB) and what Blender 5.3.1 reads them as (linear), as
    /// bits. `powf` gets the last bit of most of them wrong.
    #[test]
    fn same_bits_as_the_original() {
        for (srgb, linear) in [
            (0x3F80_0000, 0x3F80_0000),
            (0x3F72_F2F4, 0x3F63_4EF0),
            (0x3F3F_BFC0, 0x3F05_5FF8),
            (0x3F0C_8C8D, 0x3E86_45BA),
        ] {
            let got = srgb_to_linearrgb_v3([f32::from_bits(srgb); 3]);
            assert_eq!(got.map(f32::to_bits), [linear; 3], "sRGB {}", f32::from_bits(srgb));
        }
        assert_eq!(srgb_to_linearrgb_v3([0.0, -1.0, 0.0]), [0.0; 3]);
    }
}
