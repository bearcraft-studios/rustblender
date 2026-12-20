// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/math_color.cc (v5.3.1): the sRGB transfer curves with
// the original's fast powers, and the HSV, HSL, YUV, YCbCr and hexadecimal forms of a colour. Not
// ported yet: white points and chromatic adaptation, blend modes (`math_color_blend_inline.cc`).

//! Colour conversions. The original converts whole colours with a fast approximation of the
//! power function, not with `powf`; its results are kept in files, so ours must be the same bits.

use crate::math_base::{clamp_f, max_ff, min_ff, std_max, std_min};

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

/// `_bli_math_fastpow512`: `x^(5/12)`. The original takes its reciprocal square roots from the
/// processor's own approximation (other digits on other processors); here they are exact, so the
/// result differs from the original's in the last two or three bits.
fn fastpow512(arg: f32) -> f32 {
    let rsqrt = |x: f32| 1.0 / x.sqrt();
    let xf = fastpow(0x3F2A_AAAB, 0x5EB5_04F3, arg);
    let xover = arg * xf;
    let xunder = (arg * arg) * rsqrt(xf);
    let mut xavg = (1.0 / (3.0 * 0.629_960_5) * 0.999_852) * (xover + xunder);
    xavg *= rsqrt(xavg);
    xavg * rsqrt(xavg)
}

/// `linearrgb_to_srgb_v3_v3`: up to 0.02 % off the exact curve, as the original.
#[must_use]
pub fn linearrgb_to_srgb_v3(linear: [f32; 3]) -> [f32; 3] {
    linear.map(|c| if c < 0.003_130_8 { (c * 12.92).max(0.0) } else { 1.055 * fastpow512(c) + -0.055 })
}

/// `srgb_to_linearrgb`: one number, with the exact power.
#[must_use]
pub fn srgb_to_linearrgb(c: f32) -> f32 {
    if c < 0.04045 { if c < 0.0 { 0.0 } else { c * (1.0 / 12.92) } } else { ((c + 0.055) * (1.0 / 1.055)).powf(2.4) }
}

/// `linearrgb_to_srgb`: one number, with the exact power.
#[must_use]
pub fn linearrgb_to_srgb(c: f32) -> f32 {
    if c < 0.003_130_8 { if c < 0.0 { 0.0 } else { c * 12.92 } } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}

/// The pure hue, as both `hsv_to_rgb` and `hsl_to_rgb` start.
fn hue_to_rgb(h: f32) -> [f32; 3] {
    let r = (h * 6.0 - 3.0).abs() - 1.0;
    let g = 2.0 - (h * 6.0 - 2.0).abs();
    let b = 2.0 - (h * 6.0 - 4.0).abs();
    [r, g, b].map(|c| clamp_f(c, 0.0, 1.0))
}

/// `hsv_to_rgb_v`.
#[must_use]
pub fn hsv_to_rgb([h, s, v]: [f32; 3]) -> [f32; 3] {
    hue_to_rgb(h).map(|c| ((c - 1.0) * s + 1.0) * v)
}

/// `hsl_to_rgb_v`.
#[must_use]
pub fn hsl_to_rgb([h, s, l]: [f32; 3]) -> [f32; 3] {
    let chroma = (1.0 - (2.0 * l - 1.0).abs()) * s;
    hue_to_rgb(h).map(|c| (c - 0.5) * chroma + l)
}

/// `rgb_to_hsv_v`.
#[must_use]
pub fn rgb_to_hsv([mut r, mut g, mut b]: [f32; 3]) -> [f32; 3] {
    let mut k = 0.0;
    if g < b {
        (g, b) = (b, g);
        k = -1.0;
    }
    let mut min_gb = b;
    if r < g {
        (r, g) = (g, r);
        k = -2.0 / 6.0 - k;
        min_gb = min_ff(g, b);
    }
    let chroma = r - min_gb;
    [(k + (g - b) / (6.0 * chroma + 1e-20)).abs(), chroma / (r + 1e-20), r]
}

/// `rgb_to_hsl_v`.
#[must_use]
pub fn rgb_to_hsl([r, g, b]: [f32; 3]) -> [f32; 3] {
    let cmax = std_max(std_max(r, g), b);
    let cmin = std_min(std_min(r, g), b);
    let l = min_ff(1.0, (cmax + cmin) / 2.0);
    if cmax == cmin {
        return [0.0, 0.0, l];
    }
    let d = cmax - cmin;
    let s = if l > 0.5 { d / (2.0 - cmax - cmin) } else { d / (cmax + cmin) };
    let h = if cmax == r {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if cmax == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    [h / 6.0, s, l]
}

/// What both `_compat` forms do: a hue or saturation the colour doesn't have keeps its old value,
/// and the two ends of the hue circle aren't swapped.
fn keep_old(new: [f32; 3], old: [f32; 3], grey_keeps_saturation: bool) -> [f32; 3] {
    const THRESHOLD: f32 = 1e-5;
    let [mut h, mut s, v] = new;
    if v <= THRESHOLD {
        (h, s) = (old[0], old[1]);
    } else if s <= THRESHOLD {
        h = old[0];
        if grey_keeps_saturation {
            s = old[1];
        }
    }
    if h.abs() <= THRESHOLD && (old[0] - 1.0).abs() <= THRESHOLD {
        h = 1.0;
    } else if (h - 1.0).abs() <= THRESHOLD && old[0].abs() <= THRESHOLD {
        h = 0.0;
    }
    [h, s, v]
}

/// `rgb_to_hsv_compat_v`.
#[must_use]
pub fn rgb_to_hsv_compat(rgb: [f32; 3], old: [f32; 3]) -> [f32; 3] {
    keep_old(rgb_to_hsv(rgb), old, false)
}

/// `rgb_to_hsl_compat_v`.
#[must_use]
pub fn rgb_to_hsl_compat(rgb: [f32; 3], old: [f32; 3]) -> [f32; 3] {
    keep_old(rgb_to_hsl(rgb), old, true)
}

/// `hsv_clamp_v`.
#[must_use]
pub fn hsv_clamp([h, s, v]: [f32; 3], v_max: f32) -> [f32; 3] {
    let h = if (0.0..=1.0).contains(&h) { h } else { h - h.floor() };
    [h, clamp_f(s, 0.0, 1.0), clamp_f(v, 0.0, v_max)]
}

/// The two standards for video colours (`BLI_YUV_ITU_*`, `BLI_YCC_ITU_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VideoColor {
    Bt601,
    Bt709,
}

/// `rgb_to_yuv`.
#[must_use]
pub fn rgb_to_yuv([r, g, b]: [f32; 3], space: VideoColor) -> [f32; 3] {
    match space {
        VideoColor::Bt601 => {
            [0.299 * r + 0.587 * g + 0.114 * b, -0.147 * r - 0.289 * g + 0.436 * b, 0.615 * r - 0.515 * g - 0.100 * b]
        }
        VideoColor::Bt709 => [
            0.2126 * r + 0.7152 * g + 0.0722 * b,
            -0.09991 * r - 0.33609 * g + 0.436 * b,
            0.615 * r - 0.55861 * g - 0.05639 * b,
        ],
    }
}

/// `yuv_to_rgb`.
#[must_use]
pub fn yuv_to_rgb([y, u, v]: [f32; 3], space: VideoColor) -> [f32; 3] {
    match space {
        VideoColor::Bt601 => [y + 1.140 * v, y - 0.394 * u - 0.581 * v, y + 2.032 * u],
        VideoColor::Bt709 => [y + 1.28033 * v, y - 0.21482 * u - 0.38059 * v, y + 2.12798 * u],
    }
}

/// `rgb_to_ycc`: 0 to 255; `None` is the full-range form of JPEG (`BLI_YCC_JFIF_0_255`).
#[must_use]
pub fn rgb_to_ycc(rgb: [f32; 3], space: Option<VideoColor>) -> [f32; 3] {
    let [r, g, b] = rgb.map(|c| 255.0 * c);
    match space {
        Some(VideoColor::Bt601) => [
            (0.257 * r) + (0.504 * g) + (0.098 * b) + 16.0,
            (-0.148 * r) - (0.291 * g) + (0.439 * b) + 128.0,
            (0.439 * r) - (0.368 * g) - (0.071 * b) + 128.0,
        ],
        Some(VideoColor::Bt709) => [
            (0.183 * r) + (0.614 * g) + (0.062 * b) + 16.0,
            (-0.101 * r) - (0.338 * g) + (0.439 * b) + 128.0,
            (0.439 * r) - (0.399 * g) - (0.040 * b) + 128.0,
        ],
        None => [
            (0.299 * r) + (0.587 * g) + (0.114 * b),
            (-0.16874 * r) - (0.33126 * g) + (0.5 * b) + 128.0,
            (0.5 * r) - (0.41869 * g) - (0.08131 * b) + 128.0,
        ],
    }
}

/// `ycc_to_rgb`: see [`rgb_to_ycc`].
#[must_use]
pub fn ycc_to_rgb([y, cb, cr]: [f32; 3], space: Option<VideoColor>) -> [f32; 3] {
    let (y16, cb128, cr128) = (1.164 * (y - 16.0), cb - 128.0, cr - 128.0);
    let rgb = match space {
        Some(VideoColor::Bt601) => [y16 + 1.596 * cr128, y16 - 0.813 * cr128 - 0.392 * cb128, y16 + 2.017 * cb128],
        Some(VideoColor::Bt709) => [y16 + 1.793 * cr128, y16 - 0.534 * cr128 - 0.213 * cb128, y16 + 2.115 * cb128],
        None => [y + 1.402 * cr - 179.456, y - 0.34414 * cb - 0.71414 * cr + 135.45984, y + 1.772 * cb - 226.816],
    };
    rgb.map(|c| c / 255.0)
}

/// `hex_to_rgba`: 1 to 8 digits with or without `#`; no alpha when it isn't written.
#[must_use]
pub fn hex_to_rgba(hexcol: &str) -> Option<([f32; 3], Option<f32>)> {
    let hex = hexcol.strip_prefix('#').unwrap_or(hexcol);
    let digits: Vec<u32> = hex.chars().map(|c| c.to_digit(16)).collect::<Option<_>>()?;
    let twice = |d: u32| (d << 4) | d;
    let two = |a: u32, b: u32| (a << 4) | b;
    let (rgb, a) = match *digits.as_slice() {
        [r, s, g, h, b, c, a, d] => ([two(r, s), two(g, h), two(b, c)], Some(two(a, d))),
        [r, s, g, h, b, c, a] => ([two(r, s), two(g, h), two(b, c)], Some(a << 4)),
        [r, s, g, h, b, c] => ([two(r, s), two(g, h), two(b, c)], None),
        [r, g, b, a, d] => ([r, g, b].map(twice), Some(two(a, d))),
        [r, g, b, a] => ([r, g, b].map(twice), Some(twice(a))),
        [r, g, b] => ([r, g, b].map(twice), None),
        [g, h] => ([two(g, h); 3], None),
        [g] => ([twice(g); 3], None),
        _ => return None,
    };
    let unit = |c: u32| clamp_f(c as f32 * (1.0 / 255.0), 0.0, 1.0);
    Some((rgb.map(unit), a.map(unit)))
}

/// `rgb_to_cpack`: `0xBBGGRR`.
#[must_use]
pub fn rgb_to_cpack(rgb: [f32; 3]) -> u32 {
    let [r, g, b] = rgb.map(|c| ((255.0 * max_ff(c, 0.0)).floor() as u32).min(255));
    r + (g << 8) + (b << 16)
}

/// `cpack_to_rgb`.
#[must_use]
pub fn cpack_to_rgb(col: u32) -> [f32; 3] {
    [col & 0xFF, (col >> 8) & 0xFF, (col >> 16) & 0xFF].map(|c| c as f32 * (1.0 / 255.0))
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

    #[test]
    fn colours_survive_the_round_trip() {
        let near = |a: [f32; 3], b: [f32; 3], eps: f32| a.iter().zip(&b).all(|(x, y)| (x - y).abs() <= eps);
        for i in 0..1000 {
            let c = [(i % 10) as f32 / 9.0, (i / 10 % 10) as f32 / 9.0, (i / 100) as f32 / 9.0];
            assert!(near(hsv_to_rgb(rgb_to_hsv(c)), c, 2e-6), "{c:?}");
            assert!(near(hsl_to_rgb(rgb_to_hsl(c)), c, 2e-6), "{c:?}");
            assert!(near(linearrgb_to_srgb_v3(srgb_to_linearrgb_v3(c)), c, 2e-4), "{c:?}");
            assert!(near(linearrgb_to_srgb_v3(c), c.map(linearrgb_to_srgb), 2e-4), "{c:?}");
            assert!(near(srgb_to_linearrgb_v3(c), c.map(srgb_to_linearrgb), 1e-6), "{c:?}");
            for space in [VideoColor::Bt601, VideoColor::Bt709] {
                assert!(near(yuv_to_rgb(rgb_to_yuv(c, space), space), c, 2e-3), "{c:?}");
                assert!(near(ycc_to_rgb(rgb_to_ycc(c, Some(space)), Some(space)), c, 6e-3), "{c:?}");
            }
            assert!(near(ycc_to_rgb(rgb_to_ycc(c, None), None), c, 2e-3), "{c:?}");
        }
        assert_eq!(rgb_to_hsv_compat([0.0; 3], [0.3, 0.4, 1.0]), [0.3, 0.4, 0.0]);
        assert_eq!(hex_to_rgba("#ff8000"), Some(([1.0, 128.0 * (1.0 / 255.0), 0.0], None)));
        assert_eq!(hex_to_rgba("f008"), Some(([1.0, 0.0, 0.0], Some(136.0 * (1.0 / 255.0)))));
        assert!(hex_to_rgba("#12x").is_none() && hex_to_rgba("").is_none());
        assert_eq!(rgb_to_cpack(cpack_to_rgb(0x12_34_56)), 0x12_34_56);
    }
}
