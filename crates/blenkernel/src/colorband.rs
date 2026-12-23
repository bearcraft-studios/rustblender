// SPDX-FileCopyrightText: 2001-2002 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/colorband.cc (v5.3.1).

//! Color ramps read at a place.

use crate::key::curve_position_weights;
use crate::rig_enums::{KEY_BSPLINE, KEY_CARDINAL};
use blenlib::math_color::{hsl_to_rgb, hsv_to_rgb, rgb_to_hsl, rgb_to_hsv};
use dna::{CBData, ColorBand};

/// The places in a table of a ramp or a curve, less one.
pub const CM_TABLE: usize = 256;

const COLBAND_BLEND_RGB: u8 = 0;
const COLBAND_BLEND_HSV: u8 = 1;
const COLBAND_BLEND_HSL: u8 = 2;
const COLBAND_INTERP_LINEAR: u8 = 0;
const COLBAND_INTERP_EASE: u8 = 1;
const COLBAND_INTERP_B_SPLINE: u8 = 2;
const COLBAND_INTERP_CARDINAL: u8 = 3;
const COLBAND_INTERP_CONSTANT: u8 = 4;
const COLBAND_HUE_NEAR: u8 = 0;
const COLBAND_HUE_FAR: u8 = 1;
const COLBAND_HUE_CW: u8 = 2;
const COLBAND_HUE_CCW: u8 = 3;

/// `colorband_hue_interp`.
fn hue_interp(ipotype_hue: u8, mfac: f32, fac: f32, h1: f32, h2: f32) -> f32 {
    let wrap = |h: f32| if h < 1.0 { h } else { h - 1.0 };
    let (h1, h2) = (wrap(h1), wrap(h2));
    let up = h1 < h2;
    let down = h1 > h2;
    let (add1, add2) = match ipotype_hue {
        COLBAND_HUE_NEAR => (up && h2 - h1 > 0.5, down && h2 - h1 < -0.5),
        COLBAND_HUE_FAR => (h1 == h2 || (up && h2 - h1 < 0.5), down && h2 - h1 > -0.5),
        COLBAND_HUE_CCW => (false, down),
        COLBAND_HUE_CW => (up, false),
        _ => (false, false),
    };
    let h = mfac * (if add1 { h1 + 1.0 } else { h1 }) + fac * (if add2 { h2 + 1.0 } else { h2 });
    if add1 || add2 { wrap(h) } else { h }
}

fn color(stop: &CBData) -> [f32; 4] {
    [stop.r, stop.g, stop.b, stop.a]
}

/// `BKE_colorband_evaluate`; None for a ramp without stops.
#[must_use]
pub fn colorband_evaluate(coba: &ColorBand, at: f32) -> Option<[f32; 4]> {
    let stops = coba.data.get(..usize::try_from(coba.tot).ok()?)?;
    let first = stops.first()?;
    // The smooth ones start before the first stop and end after the last.
    let ipotype = if coba.color_mode == COLBAND_BLEND_RGB { coba.ipotype } else { COLBAND_INTERP_LINEAR };
    let is_flat_outside = matches!(ipotype, COLBAND_INTERP_LINEAR | COLBAND_INTERP_EASE | COLBAND_INTERP_CONSTANT);
    if stops.len() == 1 || (at <= first.pos && is_flat_outside) {
        return Some(color(first));
    }
    let a = stops.iter().position(|s| s.pos > at).unwrap_or(stops.len());
    let is_after = a == stops.len();
    // `cbd1` is the stop to the right, `cbd2` the one to the left.
    let last = stops.last()?;
    let cbd1 = stops.get(a).copied().unwrap_or(CBData { pos: 1.0, ..*last });
    let cbd2 = a.checked_sub(1).and_then(|i| stops.get(i)).copied().unwrap_or(CBData { pos: 0.0, ..cbd1 });
    if (is_after && is_flat_outside) || ipotype == COLBAND_INTERP_CONSTANT {
        return Some(color(&cbd2));
    }
    let mut fac =
        if cbd2.pos != cbd1.pos { (at - cbd1.pos) / (cbd2.pos - cbd1.pos) } else { f32::from(u8::from(is_after)) };
    if matches!(ipotype, COLBAND_INTERP_B_SPLINE | COLBAND_INTERP_CARDINAL) {
        let cbd0 = stops.get(a + 1).copied().unwrap_or(cbd1);
        let cbd3 = a.checked_sub(2).and_then(|i| stops.get(i)).copied().unwrap_or(cbd2);
        let kind = if ipotype == COLBAND_INTERP_CARDINAL { KEY_CARDINAL } else { KEY_BSPLINE };
        let weights = curve_position_weights(fac.clamp(0.0, 1.0), kind);
        let mut out = [0.0; 4];
        for (stop, weight) in [cbd3, cbd2, cbd1, cbd0].iter().zip(weights.iter().rev()) {
            out.iter_mut().zip(color(stop)).for_each(|(o, c)| *o += weight * c);
        }
        return Some(out.map(|c| c.clamp(0.0, 1.0)));
    }
    if ipotype == COLBAND_INTERP_EASE {
        let fac2 = fac * fac;
        fac = 3.0 * fac2 - 2.0 * fac2 * fac;
    }
    let mfac = 1.0 - fac;
    let mix = |a: f32, b: f32| mfac * a + fac * b;
    let alpha = mix(cbd1.a, cbd2.a);
    let in_space = |to: fn([f32; 3]) -> [f32; 3], from: fn([f32; 3]) -> [f32; 3]| {
        let [h1, s1, v1] = to([cbd1.r, cbd1.g, cbd1.b]);
        let [h2, s2, v2] = to([cbd2.r, cbd2.g, cbd2.b]);
        let [r, g, b] = from([hue_interp(coba.ipotype_hue, mfac, fac, h1, h2), mix(s1, s2), mix(v1, v2)]);
        [r, g, b, alpha]
    };
    Some(match coba.color_mode {
        COLBAND_BLEND_HSV => in_space(rgb_to_hsv, hsv_to_rgb),
        COLBAND_BLEND_HSL => in_space(rgb_to_hsl, hsl_to_rgb),
        _ => [mix(cbd1.r, cbd2.r), mix(cbd1.g, cbd2.g), mix(cbd1.b, cbd2.b), alpha],
    })
}

/// `BKE_colorband_evaluate_table_rgba`.
#[must_use]
pub fn colorband_evaluate_table_rgba(coba: &ColorBand) -> Vec<[f32; 4]> {
    let at = |a: usize| colorband_evaluate(coba, a as f32 / CM_TABLE as f32).unwrap_or_default();
    (0..=CM_TABLE).map(at).collect()
}
