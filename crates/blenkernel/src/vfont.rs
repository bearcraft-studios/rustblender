// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenfont/intern/blf_glyph_curves.cc, the metrics of
// source/blender/blenfont/intern/blf.cc (`BLF_get_vfont_metrics`) and
// source/blender/blenkernel/intern/vfontdata_freetype.cc (v5.3.1).

//! The letters of text objects: outlines of a font made into Bezier splines. What reads the font is left to
//! whoever has one ([`Font`]).

use crate::anim_enums::{HD_ALIGN, HD_FREE, HD_VECT};
use blenlib::math_geom::dist_squared_to_line_v2;
use dna::BezTriple;

type Float2 = [f32; 2];

/// `VFontData_Metrics`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    /// From the font's units to those of the text.
    pub scale: f32,
    pub em_ratio: f32,
    /// How much of an em is above the line letters stand on.
    pub ascend_ratio: f32,
}

impl Default for Metrics {
    /// `BKE_vfontdata_metrics_get_defaults`.
    fn default() -> Self {
        Metrics { scale: (1.0_f64 / 1000.0) as f32, em_ratio: 1.0, ascend_ratio: 0.8 }
    }
}

impl Metrics {
    /// `BLF_get_vfont_metrics`, from what FreeType calls `ascender`, `descender` and the lowest and highest of
    /// `bbox`, all in the font's units.
    #[must_use]
    pub fn from_face(ascender: i32, descender: i32, y_min: i32, y_max: i32) -> Self {
        let mut metrics = Self::default();
        // Blender's own font says neither.
        let complete = ascender != 0 && descender != 0 && ascender != descender;
        let height = y_max - y_min;
        if complete {
            metrics.ascend_ratio = ascender as f32 / (ascender - descender) as f32;
        }
        if height != 0 {
            metrics.scale = (1.0 / f64::from(height)) as f32;
            if complete {
                metrics.em_ratio = (ascender - descender) as f32 / height as f32;
            }
        }
        metrics
    }

    /// `vfont_metrics_ascent`.
    #[must_use]
    pub fn ascent(&self) -> f32 {
        self.ascend_ratio * self.em_ratio
    }

    /// `vfont_metrics_descent`.
    #[must_use]
    pub fn descent(&self) -> f32 {
        self.em_ratio - self.ascent()
    }
}

/// What a point of an outline is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tag {
    /// On the outline.
    On,
    /// Pulls at it, as in TrueType: between two such points is one on the outline.
    Conic,
    /// Pulls at it together with another one, as in PostScript.
    Cubic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutlinePoint {
    pub x: i32,
    pub y: i32,
    pub tag: Tag,
}

/// A letter as a font has it, in the font's units.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outline {
    /// Closed ones, without the first point again at the end.
    pub contours: Vec<Vec<OutlinePoint>>,
    pub advance: i32,
    /// The least x and y, and the greatest.
    pub bounds: [i32; 4],
}

/// A font that text can be written with.
pub trait Font {
    fn metrics(&self) -> Metrics;
    /// The letter for a character, with [`Outline::contours`] empty for blank ones; `None` when the font has none.
    fn outline(&self, charcode: u32) -> Option<Outline>;
}

/// `VChar`.
#[derive(Clone, Default)]
pub struct VChar {
    pub splines: Vec<Vec<BezTriple>>,
    pub width: f32,
    /// The least x and y, and the greatest.
    pub bounds: [f32; 4],
}

fn len_squared([ax, ay]: Float2, [bx, by]: Float2) -> f32 {
    let (x, y) = (ax - bx, ay - by);
    x * x + y * y
}

/// A point with handles, flat.
pub(crate) fn bezt(left: Float2, at: Float2, right: Float2, [h1, h2]: [u8; 2]) -> BezTriple {
    let vec = [left, at, right].map(|[x, y]| [x, y, 0.0]);
    BezTriple { vec, h1, h2, radius: 1.0, ..bytemuck::Zeroable::zeroed() }
}

/// `blf_character_to_curves`.
#[must_use]
pub fn char_from_outline(outline: &Outline, scale: f32) -> VChar {
    let [x_min, y_min, x_max, y_max] = outline.bounds.map(|v| v as f32 * scale);
    VChar {
        splines: outline.contours.iter().map(|contour| spline(contour, scale)).collect(),
        width: outline.advance as f32 * scale,
        bounds: [x_min, y_min, x_max, y_max],
    }
}

/// `blf_glyph_to_curves`, of one contour.
fn spline(contour: &[OutlinePoint], scale: f32) -> Vec<BezTriple> {
    let mut out = Vec::with_capacity(contour.len());
    let float = |p: &OutlinePoint| [p.x as f32, p.y as f32];
    let each = |a: Float2, b: Float2, f: &dyn Fn(f32, f32) -> f32| {
        let ([ax, ay], [bx, by]) = (a, b);
        [f(ax, bx), f(ay, by)]
    };
    let prevs = contour.last().into_iter().chain(contour);
    let nexts = contour.iter().skip(1).chain(contour.first());
    for ((p, prev), next) in contour.iter().zip(prevs).zip(nexts) {
        if p.tag == Tag::Conic && next.tag == Tag::Conic {
            // The point between two that pull.
            let at = [(p.x + next.x) as f32 * scale / 2.0, (p.y + next.y) as f32 * scale / 2.0];
            let handle = |of: &OutlinePoint| each(at, float(of), &|d, v| (d + (2.0 * v) * scale) / 3.0);
            out.push(bezt(handle(p), at, handle(next), [HD_ALIGN; 2]));
        }
        if p.tag != Tag::On {
            continue;
        }
        let own = float(p);
        let at = own.map(|v| v * scale);
        let handle = |of: &OutlinePoint| match of.tag {
            Tag::Cubic => (float(of).map(|v| v * scale), HD_FREE),
            Tag::Conic => (each(own, float(of), &|p, v| (p + (2.0 * v)) * scale / 3.0), HD_FREE),
            Tag::On => (each(own, float(of), &|p, v| p * scale - (p - v) * scale / 3.0), HD_VECT),
        };
        let ((left, mut h1), (right, mut h2)) = (handle(prev), handle(next));
        // Handles in line stay so when the text is edited as a curve.
        const EPS_SQ: f32 = 0.0001 * 0.0001;
        let (before, after, whole) = (len_squared(left, at), len_squared(at, right), len_squared(left, right));
        if h1 != HD_VECT
            && h2 != HD_VECT
            && dist_squared_to_line_v2(left, at, right) < 0.001 * 0.001
            && before > EPS_SQ
            && after > EPS_SQ
            && whole > EPS_SQ
            && whole > before.max(after)
        {
            (h1, h2) = (HD_ALIGN, HD_ALIGN);
        }
        out.push(bezt(left, at, right, [h1, h2]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metrics_of_fonts() {
        let m = Metrics::from_face(0, 0, -250, 750);
        assert_eq!((m.scale, m.em_ratio, m.ascend_ratio), (0.001, 1.0, 0.8));
        let m = Metrics::from_face(1500, -500, -600, 1900);
        assert_eq!((m.em_ratio, m.ascend_ratio), (0.8, 0.75));
        assert!((m.ascent() + m.descent() - m.em_ratio).abs() < 1e-6);
    }

    #[test]
    fn outlines_become_splines() {
        let p = |x, y, tag| OutlinePoint { x, y, tag };
        // A square with one round corner, and a ring of points that only pull.
        let square = vec![p(0, 0, Tag::On), p(0, 30, Tag::On), p(30, 30, Tag::Conic), p(30, 0, Tag::On)];
        let ring = vec![p(0, 0, Tag::Conic), p(0, 10, Tag::Conic), p(10, 10, Tag::Conic), p(10, 0, Tag::Conic)];
        let char =
            char_from_outline(&Outline { contours: vec![square, ring], advance: 35, bounds: [0, 0, 30, 30] }, 0.1);
        assert_eq!((char.width, char.bounds), (3.5, [0.0, 0.0, 3.0, 3.0]));
        let [square, ring] = &char.splines[..] else { panic!("two contours") };
        assert_eq!((square.len(), ring.len()), (3, 4));
        assert_eq!((square[0].h1, square[0].h2), (HD_VECT, HD_VECT));
        assert_eq!((square[1].h1, square[1].h2), (HD_VECT, HD_FREE));
        assert!((square[1].vec[2][0] - 2.0).abs() < 1e-6 && (square[1].vec[2][1] - 3.0).abs() < 1e-6);
        assert!(ring.iter().all(|b| b.h1 == HD_ALIGN));
        assert_eq!(ring[0].vec[1], [0.0, 0.5, 0.0]);
    }
}
