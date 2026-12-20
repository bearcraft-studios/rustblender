// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/math_color_blend_inline.cc (v5.3.1).

//! How a colour is laid over another: the blend modes of brushes and video strips.
//!
//! `src1` is what is there and `src2` what comes on top, whose alpha is the strength. The bytes
//! are straight alpha; the floats are premultiplied. Where the original leaves the result's alpha
//! alone, these give `src1`'s: its callers have both in one place.

use crate::math_base::{divide_round_i, max_ff, min_ff, round_fl_to_uchar_clamp};
use crate::math_color::{hsv_to_rgb, rgb_to_hsv};

/// Below this a colour has no saturation to change.
const EPS_SATURATION: f32 = 0.0005;
const EPS_ALPHA: f32 = 0.0005;

/// Four bytes: red, green, blue, alpha.
pub type Byte4 = [u8; 4];
/// Four floats, likewise.
pub type Float4 = [f32; 4];

/// Each of red, green and blue through `f(there, on top)`, keeping the alpha of what is there.
fn bytes(src1: Byte4, src2: Byte4, f: impl Fn(i32, i32) -> i32) -> Byte4 {
    let ([r1, g1, b1, a1], [r2, g2, b2, a2]) = (src1, src2);
    if a2 == 0 {
        return src1;
    }
    let f = |x: u8, y: u8| f(i32::from(x), i32::from(y)) as u8;
    [f(r1, r2), f(g1, g2), f(b1, b2), a1]
}

/// `f(there, on top)` mixed in by the strength, rounded down.
fn bytes_mixed(src1: Byte4, src2: Byte4, f: impl Fn(i32, i32) -> i32) -> Byte4 {
    let fac = i32::from(src2[3]);
    bytes(src1, src2, |x, y| (f(x, y) * fac + x * (255 - fac)) / 255)
}

/// Hue, saturation and value of both through `f`, mixed in by the strength.
fn bytes_hsv(src1: Byte4, src2: Byte4, f: impl Fn([f32; 3], [f32; 3]) -> [f32; 3]) -> Byte4 {
    let ([r1, g1, b1, a1], [r2, g2, b2, a2]) = (src1, src2);
    if a2 == 0 {
        return src1;
    }
    let hsv = |r: u8, g: u8, b: u8| rgb_to_hsv([r, g, b].map(|x| f32::from(x) / 255.0));
    let [r, g, b] = hsv_to_rgb(f(hsv(r1, g1, b1), hsv(r2, g2, b2)));
    let fac = i32::from(a2);
    let mix = |to: f32, x: u8| (((to * 255.0) as i32 * fac + i32::from(x) * (255 - fac)) / 255) as u8;
    [mix(r, r1), mix(g, g1), mix(b, b1), a1]
}

/// `blend_color_mix_byte`.
pub fn blend_color_mix_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    let ([r1, g1, b1, a1], [r2, g2, b2, a2]) = (src1.map(i32::from), src2.map(i32::from));
    if a2 == 0 {
        return src1;
    }
    let mt = 255 - a2;
    let a = mt * a1 + a2 * 255;
    let mix = |x: i32, y: i32| divide_round_i(mt * a1 * x + a2 * 255 * y, a) as u8;
    [mix(r1, r2), mix(g1, g2), mix(b1, b2), divide_round_i(a, 255) as u8]
}

/// `blend_color_add_byte`.
pub fn blend_color_add_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    let t = i32::from(src2[3]);
    bytes(src1, src2, |x, y| divide_round_i(x * 255 + y * t, 255).min(255))
}

/// `blend_color_sub_byte`.
pub fn blend_color_sub_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    let t = i32::from(src2[3]);
    bytes(src1, src2, |x, y| divide_round_i(x * 255 - y * t, 255).max(0))
}

/// `blend_color_mul_byte`.
pub fn blend_color_mul_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    let t = i32::from(src2[3]);
    bytes(src1, src2, |x, y| divide_round_i((255 - t) * x * 255 + t * x * y, 255 * 255))
}

/// `blend_color_lighten_byte`.
pub fn blend_color_lighten_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    let t = i32::from(src2[3]);
    bytes(src1, src2, |x, y| divide_round_i((255 - t) * x + t * x.max(y), 255))
}

/// `blend_color_darken_byte`.
pub fn blend_color_darken_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    let t = i32::from(src2[3]);
    bytes(src1, src2, |x, y| divide_round_i((255 - t) * x + t * x.min(y), 255))
}

/// `blend_color_erase_alpha_byte`.
pub fn blend_color_erase_alpha_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    let ([r, g, b, a], t) = (src1, i32::from(src2[3]));
    [r, g, b, (i32::from(a) - divide_round_i(t * t, 255)).max(0) as u8]
}

/// `blend_color_add_alpha_byte`.
pub fn blend_color_add_alpha_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    let ([r, g, b, a], t) = (src1, i32::from(src2[3]));
    [r, g, b, (i32::from(a) + divide_round_i(t * t, 255)).min(255) as u8]
}

/// Overlay of `over` by `under`: which of the two is which tells overlay from hard light.
fn overlay_byte(under: i32, over: i32) -> i32 {
    if under > 127 { 255 - ((255 - 2 * (under - 127)) * (255 - over) / 255) } else { (2 * under * over) >> 8 }
}

/// `blend_color_overlay_byte`.
pub fn blend_color_overlay_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    let fac = i32::from(src2[3]);
    bytes(src1, src2, |x, y| ((overlay_byte(x, y) * fac + x * (255 - fac)) / 255).min(255))
}

/// `blend_color_hardlight_byte`.
pub fn blend_color_hardlight_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    let fac = i32::from(src2[3]);
    bytes(src1, src2, |x, y| ((overlay_byte(y, x) * fac + x * (255 - fac)) / 255).min(255))
}

/// `blend_color_burn_byte`.
pub fn blend_color_burn_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    bytes_mixed(src1, src2, |x, y| ((255 - x) * 255).checked_div(y).map_or(0, |d| (255 - d).max(0)))
}

/// `blend_color_linearburn_byte`.
pub fn blend_color_linearburn_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    bytes_mixed(src1, src2, |x, y| (x + y - 255).max(0))
}

/// `blend_color_dodge_byte`.
pub fn blend_color_dodge_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    bytes_mixed(src1, src2, |x, y| (x * 255).checked_div(255 - y).map_or(255, |d| d.min(255)))
}

/// `blend_color_screen_byte`.
pub fn blend_color_screen_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    bytes_mixed(src1, src2, |x, y| (255 - ((255 - x) * (255 - y)) / 255).max(0))
}

/// `blend_color_softlight_byte`.
pub fn blend_color_softlight_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    let fac = f32::from(src2[3]) / 255.0;
    bytes(src1, src2, |x, y| {
        let (x, y) = (x as f32 / 255.0, y as f32 / 255.0);
        i32::from(round_fl_to_uchar_clamp((x * (1.0 - fac) + soft_light(x, y) * fac) * 255.0))
    })
}

fn soft_light(x: f32, y: f32) -> f32 {
    let screen = 1.0 - (1.0 - x) * (1.0 - y);
    ((1.0 - x) * y + screen) * x
}

/// `blend_color_pinlight_byte`.
pub fn blend_color_pinlight_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    bytes_mixed(src1, src2, |x, y| if y > 127 { (2 * (y - 127)).max(x) } else { (2 * y).min(x) }.min(255))
}

/// `blend_color_linearlight_byte`.
pub fn blend_color_linearlight_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    bytes_mixed(src1, src2, |x, y| if y > 127 { (x + 2 * (y - 127)).min(255) } else { (x + 2 * y - 255).max(0) })
}

/// `blend_color_vividlight_byte`.
pub fn blend_color_vividlight_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    bytes_mixed(src1, src2, |x, y| match y {
        255 if x == 0 => 127,
        255 => 255,
        0 if x == 255 => 127,
        0 => 0,
        128.. => (x * 255 / (2 * (255 - y))).min(255),
        _ => (255 - (255 - x) * 255 / (2 * y)).max(0),
    })
}

/// `blend_color_difference_byte`.
pub fn blend_color_difference_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    bytes_mixed(src1, src2, |x, y| (x - y).abs())
}

/// `blend_color_exclusion_byte`.
pub fn blend_color_exclusion_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    bytes_mixed(src1, src2, |x, y| 127 - (2 * (x - 127) * (y - 127) / 255).min(127))
}

/// `blend_color_color_byte`.
pub fn blend_color_color_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    bytes_hsv(src1, src2, hsv_color)
}

/// `blend_color_hue_byte`.
pub fn blend_color_hue_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    bytes_hsv(src1, src2, hsv_hue)
}

/// `blend_color_saturation_byte`.
pub fn blend_color_saturation_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    bytes_hsv(src1, src2, hsv_saturation)
}

/// `blend_color_luminosity_byte`.
pub fn blend_color_luminosity_byte(src1: Byte4, src2: Byte4) -> Byte4 {
    bytes_hsv(src1, src2, hsv_luminosity)
}

fn hsv_color([_, _, v1]: [f32; 3], [h2, s2, _]: [f32; 3]) -> [f32; 3] {
    [h2, s2, v1]
}

fn hsv_hue([_, s1, v1]: [f32; 3], [h2, _, _]: [f32; 3]) -> [f32; 3] {
    [h2, s1, v1]
}

fn hsv_saturation([h1, s1, v1]: [f32; 3], [_, s2, _]: [f32; 3]) -> [f32; 3] {
    [h1, if s1 > EPS_SATURATION { s2 } else { s1 }, v1]
}

fn hsv_luminosity([h1, s1, _]: [f32; 3], [_, _, v2]: [f32; 3]) -> [f32; 3] {
    [h1, s1, v2]
}

/// `blend_color_interpolate_byte`: from `src1` (at 0) to `src2` (at 1), weighted by their alphas.
pub fn blend_color_interpolate_byte(src1: Byte4, src2: Byte4, ft: f32) -> Byte4 {
    let ([r1, g1, b1, a1], [r2, g2, b2, a2]) = (src1.map(i32::from), src2.map(i32::from));
    let t = (255.0 * ft) as i32;
    let mt = 255 - t;
    let a = mt * a1 + t * a2;
    if a <= 0 {
        let [r, g, b, _] = src1;
        return [r, g, b, 0];
    }
    let mix = |x: i32, y: i32| divide_round_i(mt * x * a1 + t * y * a2, a) as u8;
    [mix(r1, r2), mix(g1, g2), mix(b1, b2), divide_round_i(a, 255) as u8]
}

/// Each of red, green and blue through `f(there, on top)`, keeping the alpha of what is there.
fn floats(src1: Float4, src2: Float4, f: impl Fn(f32, f32) -> f32) -> Float4 {
    let ([r1, g1, b1, a1], [r2, g2, b2, a2]) = (src1, src2);
    if a2 == 0.0 { src1 } else { [f(r1, r2), f(g1, g2), f(b1, b2), a1] }
}

/// `f(there, on top)` mixed in by the strength.
fn floats_mixed(src1: Float4, src2: Float4, f: impl Fn(f32, f32) -> f32) -> Float4 {
    let fac = src2[3];
    floats(src1, src2, |x, y| f(x, y) * fac + x * (1.0 - fac))
}

/// Hue, saturation and value of both through `f`, mixed in by the strength.
fn floats_hsv(src1: Float4, src2: Float4, f: impl Fn([f32; 3], [f32; 3]) -> [f32; 3]) -> Float4 {
    let ([r1, g1, b1, a1], [r2, g2, b2, fac]) = (src1, src2);
    if fac == 0.0 {
        return src1;
    }
    let [r, g, b] = hsv_to_rgb(f(rgb_to_hsv([r1, g1, b1]), rgb_to_hsv([r2, g2, b2])));
    let mix = |to: f32, x: f32| to * fac + x * (1.0 - fac);
    [mix(r, r1), mix(g, g1), mix(b, b1), a1]
}

/// `blend_color_mix_float`.
pub fn blend_color_mix_float(src1: Float4, src2: Float4) -> Float4 {
    let ([r1, g1, b1, a1], [r2, g2, b2, t]) = (src1, src2);
    if t == 0.0 {
        return src1;
    }
    let mt = 1.0 - t;
    [mt * r1 + r2, mt * g1 + g2, mt * b1 + b2, mt * a1 + t]
}

/// `blend_color_add_float`.
pub fn blend_color_add_float(src1: Float4, src2: Float4) -> Float4 {
    floats(src1, src2, |x, y| x + y * src1[3])
}

/// `blend_color_sub_float`.
pub fn blend_color_sub_float(src1: Float4, src2: Float4) -> Float4 {
    floats(src1, src2, |x, y| max_ff(x - y * src1[3], 0.0))
}

/// `blend_color_mul_float`.
pub fn blend_color_mul_float(src1: Float4, src2: Float4) -> Float4 {
    floats(src1, src2, |x, y| (1.0 - src2[3]) * x + x * y * src1[3])
}

/// `blend_color_lighten_float`.
pub fn blend_color_lighten_float(src1: Float4, src2: Float4) -> Float4 {
    let (t, map_alpha) = (src2[3], src1[3] / src2[3]);
    floats(src1, src2, |x, y| (1.0 - t) * x + t * max_ff(x, y * map_alpha))
}

/// `blend_color_darken_float`.
pub fn blend_color_darken_float(src1: Float4, src2: Float4) -> Float4 {
    let (t, map_alpha) = (src2[3], src1[3] / src2[3]);
    floats(src1, src2, |x, y| (1.0 - t) * x + t * min_ff(x, y * map_alpha))
}

/// `blend_color_erase_alpha_float`.
pub fn blend_color_erase_alpha_float(src1: Float4, src2: Float4) -> Float4 {
    let ([r, g, b, a1], a2) = (src1, src2[3]);
    if !(a2 != 0.0 && a1 > 0.0) {
        return src1;
    }
    let mut alpha = max_ff(a1 - a2, 0.0);
    if alpha <= EPS_ALPHA {
        alpha = 0.0;
    }
    let map_alpha = alpha / a1;
    [r * map_alpha, g * map_alpha, b * map_alpha, alpha]
}

/// `blend_color_add_alpha_float`.
pub fn blend_color_add_alpha_float(src1: Float4, src2: Float4) -> Float4 {
    let ([r, g, b, a1], a2) = (src1, src2[3]);
    if !(a2 != 0.0 && a1 < 1.0) {
        return src1;
    }
    let mut alpha = min_ff(a1 + a2, 1.0);
    if alpha >= 1.0 - EPS_ALPHA {
        alpha = 1.0;
    }
    let map_alpha = if a1 > 0.0 { alpha / a1 } else { 1.0 };
    [r * map_alpha, g * map_alpha, b * map_alpha, alpha]
}

/// [`overlay_byte`] on floats.
fn overlay_float(under: f32, over: f32) -> f32 {
    if under > 0.5 { 1.0 - (1.0 - 2.0 * (under - 0.5)) * (1.0 - over) } else { 2.0 * under * over }
}

/// `blend_color_overlay_float`.
pub fn blend_color_overlay_float(src1: Float4, src2: Float4) -> Float4 {
    let fac = src2[3];
    floats(src1, src2, |x, y| min_ff(overlay_float(x, y) * fac + x * (1.0 - fac), 1.0))
}

/// `blend_color_hardlight_float`.
pub fn blend_color_hardlight_float(src1: Float4, src2: Float4) -> Float4 {
    let fac = src2[3];
    floats(src1, src2, |x, y| min_ff(overlay_float(y, x) * fac + x * (1.0 - fac), 1.0))
}

/// `blend_color_burn_float`.
pub fn blend_color_burn_float(src1: Float4, src2: Float4) -> Float4 {
    floats_mixed(src1, src2, |x, y| if y == 0.0 { 0.0 } else { max_ff(1.0 - (1.0 - x) / y, 0.0) })
}

/// `blend_color_linearburn_float`.
pub fn blend_color_linearburn_float(src1: Float4, src2: Float4) -> Float4 {
    floats_mixed(src1, src2, |x, y| max_ff(x + y - 1.0, 0.0))
}

/// `blend_color_dodge_float`.
pub fn blend_color_dodge_float(src1: Float4, src2: Float4) -> Float4 {
    floats_mixed(src1, src2, |x, y| if y >= 1.0 { 1.0 } else { min_ff(x / (1.0 - y), 1.0) })
}

/// `blend_color_screen_float`.
pub fn blend_color_screen_float(src1: Float4, src2: Float4) -> Float4 {
    floats_mixed(src1, src2, |x, y| max_ff(1.0 - (1.0 - x) * (1.0 - y), 0.0))
}

/// `blend_color_softlight_float`.
pub fn blend_color_softlight_float(src1: Float4, src2: Float4) -> Float4 {
    let fac = src2[3];
    floats(src1, src2, |x, y| x * (1.0 - fac) + soft_light(x, y) * fac)
}

/// `blend_color_pinlight_float`.
pub fn blend_color_pinlight_float(src1: Float4, src2: Float4) -> Float4 {
    floats_mixed(src1, src2, |x, y| if y > 0.5 { max_ff(2.0 * (y - 0.5), x) } else { min_ff(2.0 * y, x) })
}

/// `blend_color_linearlight_float`.
pub fn blend_color_linearlight_float(src1: Float4, src2: Float4) -> Float4 {
    floats_mixed(
        src1,
        src2,
        |x, y| if y > 0.5 { min_ff(x + 2.0 * (y - 0.5), 1.0) } else { max_ff(x + 2.0 * y - 1.0, 0.0) },
    )
}

/// `blend_color_vividlight_float`.
pub fn blend_color_vividlight_float(src1: Float4, src2: Float4) -> Float4 {
    floats_mixed(src1, src2, |x, y| {
        if y == 1.0 {
            if x == 0.0 { 0.5 } else { 1.0 }
        } else if y == 0.0 {
            if x == 1.0 { 0.5 } else { 0.0 }
        } else if y > 0.5 {
            min_ff(x / (2.0 * (1.0 - y)), 1.0)
        } else {
            max_ff(1.0 - (1.0 - x) / (2.0 * y), 0.0)
        }
    })
}

/// `blend_color_difference_float`.
pub fn blend_color_difference_float(src1: Float4, src2: Float4) -> Float4 {
    floats_mixed(src1, src2, |x, y| (x - y).abs())
}

/// `blend_color_exclusion_float`.
pub fn blend_color_exclusion_float(src1: Float4, src2: Float4) -> Float4 {
    floats_mixed(src1, src2, |x, y| 0.5 - 2.0 * (x - 0.5) * (y - 0.5))
}

/// `blend_color_color_float`.
pub fn blend_color_color_float(src1: Float4, src2: Float4) -> Float4 {
    floats_hsv(src1, src2, hsv_color)
}

/// `blend_color_hue_float`.
pub fn blend_color_hue_float(src1: Float4, src2: Float4) -> Float4 {
    floats_hsv(src1, src2, hsv_hue)
}

/// `blend_color_saturation_float`.
pub fn blend_color_saturation_float(src1: Float4, src2: Float4) -> Float4 {
    floats_hsv(src1, src2, hsv_saturation)
}

/// `blend_color_luminosity_float`.
pub fn blend_color_luminosity_float(src1: Float4, src2: Float4) -> Float4 {
    floats_hsv(src1, src2, hsv_luminosity)
}

/// `blend_color_interpolate_float`.
pub fn blend_color_interpolate_float(src1: Float4, src2: Float4, t: f32) -> Float4 {
    let ([r1, g1, b1, a1], [r2, g2, b2, a2]) = (src1, src2);
    let mt = 1.0 - t;
    [mt * r1 + t * r2, mt * g1 + t * g2, mt * b1 + t * b2, mt * a1 + t * a2]
}
