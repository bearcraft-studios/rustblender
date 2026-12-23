// SPDX-FileCopyrightText: 2001-2002 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/colortools.cc (v5.3.1).

//! The curves of a `CurveMapping` made into tables, and read.

use crate::colorband::CM_TABLE;
use crate::fcurve::fcurve_correct_bezpart;
use dna::{CurveMapPoint, CurveMapping};

const CM_RESOL: usize = 32;
const CM_TABLEDIV: f32 = 1.0 / 256.0;

const CUMA_HANDLE_VECTOR: i32 = 1 << 1;
const CUMA_HANDLE_AUTO_ANIM: i32 = 1 << 2;

const CUMA_DO_CLIP: i32 = 1 << 0;
const CUMA_EXTEND_EXTRAPOLATE: i32 = 1 << 4;
const CUMA_USE_WRAPPING: i32 = 1 << 5;

/// The handle types the curves use.
#[derive(Clone, Copy, PartialEq)]
enum Handle {
    Auto,
    AutoAnim,
    Vector,
}

/// A `BezTriple` with both handles of one type.
#[derive(Clone, Copy)]
struct Bezt {
    h1: [f32; 2],
    at: [f32; 2],
    h2: [f32; 2],
    handle: Handle,
}

/// A curve with its table (`CurveMap` once `BKE_curvemapping_init` ran).
#[derive(Clone, Debug, Default)]
pub struct CurveTable {
    pub mintable: f32,
    pub maxtable: f32,
    range: f32,
    pub ext_in: [f32; 2],
    pub ext_out: [f32; 2],
    /// x and y at each place; empty for a curve without points.
    pub table: Vec<[f32; 2]>,
}

/// A `CurveMapping` ready to be read.
#[derive(Clone)]
pub struct CurveTables {
    flag: i32,
    clip_y: [f32; 2],
    pub curves: [CurveTable; 4],
    points: [Vec<CurveMapPoint>; 4],
}

fn sub([ax, ay]: [f32; 2], [bx, by]: [f32; 2]) -> [f32; 2] {
    [ax - bx, ay - by]
}

/// `a + b * f`.
fn madd([ax, ay]: [f32; 2], [bx, by]: [f32; 2], f: f32) -> [f32; 2] {
    [ax + bx * f, ay + by * f]
}

fn len([x, y]: [f32; 2]) -> f32 {
    (x * x + y * y).sqrt()
}

/// `calchandle_curvemap`.
fn calc_handles(bezt: &mut Bezt, prev: Option<&Bezt>, next: Option<&Bezt>) {
    let p2 = bezt.at;
    let mirrored = |p: [f32; 2]| [2.0 * p2[0] - p[0], 2.0 * p2[1] - p[1]];
    let (p1, p3) = match (prev, next) {
        (Some(prev), Some(next)) => (prev.at, next.at),
        (None, Some(next)) => (mirrored(next.at), next.at),
        (Some(prev), None) => (prev.at, mirrored(prev.at)),
        (None, None) => return,
    };
    let (dvec_a, dvec_b) = (sub(p2, p1), sub(p3, p2));
    let or_one = |l: f32| if l == 0.0 { 1.0 } else { l };
    let (len_a, len_b) = (or_one(len(dvec_a)), or_one(len(dvec_b)));
    if bezt.handle == Handle::Vector {
        bezt.h1 = madd(p2, dvec_a, -1.0 / 3.0);
        bezt.h2 = madd(p2, dvec_b, 1.0 / 3.0);
        return;
    }
    let tvec = [dvec_b[0] / len_b + dvec_a[0] / len_a, dvec_b[1] / len_b + dvec_a[1] / len_a];
    let length = len(tvec) * 2.5614;
    if length == 0.0 {
        return;
    }
    bezt.h1 = madd(p2, tvec, -(len_a / length));
    bezt.h2 = madd(p2, tvec, len_b / length);
    if let (Handle::AutoAnim, Some(prev), Some(next)) = (bezt.handle, prev, next) {
        let (ydiff1, ydiff2) = (prev.at[1] - p2[1], next.at[1] - p2[1]);
        if (ydiff1 <= 0.0 && ydiff2 <= 0.0) || (ydiff1 >= 0.0 && ydiff2 >= 0.0) {
            // Level at a high or low point.
            bezt.h1[1] = p2[1];
            bezt.h2[1] = p2[1];
        } else if ydiff1 <= 0.0 {
            // Not past the neighbors.
            bezt.h1[1] = prev.at[1].max(bezt.h1[1]);
            bezt.h2[1] = next.at[1].min(bezt.h2[1]);
        } else {
            bezt.h1[1] = prev.at[1].min(bezt.h1[1]);
            bezt.h2[1] = next.at[1].max(bezt.h2[1]);
        }
    }
}

/// `BKE_curve_forward_diff_bezier` for the `CM_RESOL` points of a part.
fn forward_diff(q0: f32, q1: f32, q2: f32, q3: f32) -> [f32; CM_RESOL] {
    let it = (CM_RESOL - 1) as f32;
    let mut f = it;
    let rt1 = 3.0 * (q1 - q0) / f;
    f *= f;
    let rt2 = 3.0 * (q0 - 2.0 * q1 + q2) / f;
    f *= it;
    let rt3 = (q3 - q0 + 3.0 * (q1 - q2)) / f;
    let (mut value, mut d1, mut d2, d3) = (q0, rt1 + rt2 + rt3, 2.0 * rt2 + 6.0 * rt3, 6.0 * rt3);
    [0.0; CM_RESOL].map(|_| {
        let point = value;
        value += d1;
        d1 += d2;
        d2 += d3;
        point
    })
}

/// `curve_eval_bezier_point`, which also shortens handles that cross.
fn eval_part(start: &mut Bezt, end: &mut Bezt, out: &mut Vec<[f32; 2]>) {
    fcurve_correct_bezpart(start.at, &mut start.h2, &mut end.h1, end.at);
    let axis = |i: fn([f32; 2]) -> f32| forward_diff(i(start.at), i(start.h2), i(end.h1), i(end.at));
    out.extend(axis(|p| p[0]).into_iter().zip(axis(|p| p[1])).map(|(x, y)| [x, y]));
}

/// One end's handle turned to the neighbor's closest handle, with its own length.
fn correct_end(at: [f32; 2], handle: [f32; 2], mut towards: [f32; 2], is_first: bool) -> Option<([f32; 2], [f32; 2])> {
    let hlen = len(sub(at, handle));
    towards[0] = if is_first { towards[0].max(at[0]) } else { towards[0].min(at[0]) };
    let vec = sub(towards, at);
    let nlen = len(vec);
    if nlen <= f32::EPSILON {
        return None;
    }
    let vec = [vec[0] * (hlen / nlen), vec[1] * (hlen / nlen)];
    Some(([vec[0] + at[0], vec[1] + at[1]], sub(at, vec)))
}

impl CurveTable {
    /// `curvemap_calc_extend`.
    fn extend(&self, flag: i32, x: f32, first: [f32; 2], last: [f32; 2]) -> f32 {
        let is_level = flag & CUMA_EXTEND_EXTRAPOLATE == 0;
        if x <= first[0] {
            return match self.ext_in {
                _ if is_level => first[1],
                [0.0, dy] => first[1] + dy * 10000.0,
                [dx, dy] => first[1] + dy * (x - first[0]) / dx,
            };
        }
        if x >= last[0] {
            return match self.ext_out {
                _ if is_level => last[1],
                [0.0, dy] => last[1] - dy * 10000.0,
                [dx, dy] => last[1] + dy * (x - last[0]) / dx,
            };
        }
        0.0
    }

    /// `curvemap_make_table`.
    fn new(cumap: &CurveMapping, points: &[CurveMapPoint]) -> Self {
        let use_wrapping = cumap.flag & CUMA_USE_WRAPPING != 0;
        if points.is_empty() {
            return Self::default();
        }
        let mut out = Self { mintable: cumap.clipr.xmin, maxtable: cumap.clipr.xmax, ..Self::default() };
        let new = |at, handle| Bezt { h1: [0.0; 2], at, h2: [0.0; 2], handle };
        let mut bezt: Vec<Bezt> = if points.len() >= 2 {
            let handle = |flag: i32| match flag {
                f if f & CUMA_HANDLE_VECTOR != 0 => Handle::Vector,
                f if f & CUMA_HANDLE_AUTO_ANIM != 0 => Handle::AutoAnim,
                _ => Handle::Auto,
            };
            points.iter().map(|p| new([p.x, p.y], handle(i32::from(p.flag)))).collect()
        } else {
            (out.mintable, out.maxtable) = (0.0, 0.0);
            vec![new([0.0; 2], Handle::Auto); 2]
        };
        if points.len() >= 2 {
            out.mintable = points.iter().fold(out.mintable, |m, p| m.min(p.x));
            out.maxtable = points.iter().fold(out.maxtable, |m, p| m.max(p.x));
        }
        let table_range = out.maxtable - out.mintable;
        let (Some(&first), Some(&last)) = (bezt.first(), bezt.last()) else { return out };
        let shifted = |mut b: Bezt, by: f32| {
            b.h1[0] += by;
            b.at[0] += by;
            b.h2[0] += by;
            b
        };
        // Wrapping adds the last point before the first and the first after the last.
        let (pre, post) = (shifted(last, -table_range), shifted(first, table_range));
        let mut prev = use_wrapping.then_some(pre);
        for a in 0..bezt.len() {
            let next = bezt.get(a + 1).copied().or(use_wrapping.then_some(post));
            if let Some(b) = bezt.get_mut(a) {
                calc_handles(b, prev.as_ref(), next.as_ref());
                prev = Some(*b);
            }
        }
        let (Some(&first), Some(&last)) = (bezt.first(), bezt.last()) else { return out };
        let (mut pre, mut post) = (shifted(last, -table_range), shifted(first, table_range));
        if bezt.len() > 2 && !use_wrapping {
            let count = bezt.len();
            // The first's changes are not read for the last: they are neighbors of others.
            let towards_first = bezt.get(1).map(|b| b.h1);
            if let (Some(towards), Some(b)) = (towards_first, bezt.first_mut())
                && b.handle == Handle::Auto
                && let Some((to, away)) = correct_end(b.at, b.h2, towards, true)
            {
                (b.h2, b.h1) = (to, away);
            }
            let towards_last = bezt.get(count - 2).map(|b| b.h2);
            if let (Some(towards), Some(b)) = (towards_last, bezt.last_mut())
                && b.handle == Handle::Auto
                && let Some((to, away)) = correct_end(b.at, b.h1, towards, false)
            {
                (b.h1, b.h2) = (to, away);
            }
        }
        let mut all = Vec::new();
        if use_wrapping && let Some(first) = bezt.first_mut() {
            eval_part(&mut pre, first, &mut all);
        }
        for a in 1..bezt.len() {
            if let Some([start, end]) = bezt.get_mut(a - 1..=a).and_then(|s| <&mut [Bezt; 2]>::try_from(s).ok()) {
                eval_part(start, end, &mut all);
            }
        }
        if use_wrapping && let Some(last) = bezt.last_mut() {
            eval_part(last, &mut post, &mut all);
        }
        let unit = |v: [f32; 2]| [v[0] / len(v), v[1] / len(v)];
        if let (Some(first), Some(last)) = (bezt.first(), bezt.last()) {
            out.ext_in = unit(sub(first.h1, first.at));
            out.ext_out = unit(sub(last.at, last.h2));
        }
        let range = CM_TABLEDIV * table_range;
        out.range = 1.0 / range;
        let (Some(&first), Some(&last)) = (all.first(), all.last()) else { return out };
        let lastpoint = all.len() - 1;
        let mut at = 0;
        let mut table = Vec::with_capacity(CM_TABLE + 1);
        for a in 0..=CM_TABLE {
            let x = out.mintable + range * a as f32;
            while at != lastpoint && all.get(at).is_some_and(|p| x >= p[0]) {
                at += 1;
            }
            let point = all.get(at).copied().unwrap_or(last);
            let y = if (at == 0 || (at == lastpoint && x >= point[0])) && !use_wrapping {
                if (x - point[0]).abs() <= 1e-6 { point[1] } else { out.extend(cumap.flag, x, first, last) }
            } else {
                let before = at.checked_sub(1).and_then(|i| all.get(i)).copied().unwrap_or(point);
                let width = point[0] - before[0];
                let fac = if width > f32::EPSILON { (point[0] - x) / width } else { 0.0 };
                fac * before[1] + (1.0 - fac) * point[1]
            };
            table.push([x, y]);
        }
        out.table = table;
        out
    }

    /// `BKE_curvemap_evaluateF`.
    fn evaluate(&self, flag: i32, value: f32) -> f32 {
        let (Some(&first), Some(&last)) = (self.table.first(), self.table.last()) else { return 0.0 };
        let fi = (value - self.mintable) * self.range;
        if !(0.0..=CM_TABLE as f32).contains(&fi) {
            return self.extend(flag, value, first, last);
        }
        let i = fi as usize;
        match (self.table.get(i), self.table.get(i + 1)) {
            (Some(a), Some(b)) => {
                let fi = fi - i as f32;
                (1.0 - fi) * a[1] + fi * b[1]
            }
            _ => last[1],
        }
    }
}

impl CurveTables {
    /// `BKE_curvemapping_init`.
    #[must_use]
    pub fn new(cumap: &CurveMapping, points: &[Vec<CurveMapPoint>; 4]) -> Self {
        Self {
            flag: cumap.flag,
            clip_y: [cumap.clipr.ymin, cumap.clipr.ymax],
            curves: points.each_ref().map(|p| CurveTable::new(cumap, p)),
            points: points.clone(),
        }
    }

    /// `BKE_curvemapping_table_RGBA`.
    #[must_use]
    pub fn table_rgba(&self) -> Vec<[f32; 4]> {
        let y = |a: usize| self.curves.each_ref().map(|c| c.table.get(a).map_or(0.0, |p| p[1]));
        (0..=CM_TABLE).map(y).collect()
    }

    /// `BKE_curvemapping_get_range_minimums`.
    #[must_use]
    pub fn range_minimums(&self) -> [f32; 4] {
        self.curves.each_ref().map(|c| c.mintable)
    }

    /// `BKE_curvemapping_compute_range_dividers`.
    #[must_use]
    pub fn range_dividers(&self) -> [f32; 4] {
        self.curves.each_ref().map(|c| 1.0 / (c.maxtable - c.mintable).max(1e-8))
    }

    /// `BKE_curvemapping_compute_slopes`: at the starts, and at the ends.
    #[must_use]
    pub fn slopes(&self) -> [[f32; 4]; 2] {
        let slope = |c: &CurveTable, [dx, dy]: [f32; 2]| {
            if self.flag & CUMA_EXTEND_EXTRAPOLATE == 0 {
                0.0
            } else if dx != 0.0 {
                dy / (dx * (1.0 / (c.maxtable - c.mintable).max(1e-8)))
            } else {
                1e8
            }
        };
        [self.curves.each_ref().map(|c| slope(c, c.ext_in)), self.curves.each_ref().map(|c| slope(c, c.ext_out))]
    }

    /// `BKE_curvemapping_is_map_identity`, which in the original only holds for two points that are
    /// both at zero.
    #[must_use]
    pub fn is_map_identity(&self, index: usize) -> bool {
        let (Some(curve), Some(points)) = (self.curves.get(index), self.points.get(index)) else { return false };
        self.flag & CUMA_EXTEND_EXTRAPOLATE != 0
            && curve.maxtable - curve.mintable == 1.0
            && curve.ext_in[0] == curve.ext_in[1]
            && curve.ext_out[0] == curve.ext_out[1]
            && points.len() == 2
            && points.iter().all(|p| p.x == 0.0 && p.y == 0.0)
    }

    fn one(&self, index: usize, value: f32) -> f32 {
        self.curves.get(index).map_or(0.0, |c| c.evaluate(self.flag, value))
    }

    /// `BKE_curvemapping_evaluateF` of the first curve.
    #[must_use]
    pub fn evaluate_f(&self, value: f32) -> f32 {
        let value = self.one(0, value);
        let [min, max] = self.clip_y;
        if self.flag & CUMA_DO_CLIP == 0 {
            value
        } else if value < min {
            min
        } else if value > max {
            max
        } else {
            value
        }
    }

    /// `BKE_curvemapping_evaluate3F`.
    #[must_use]
    pub fn evaluate_3f(&self, [x, y, z]: [f32; 3]) -> [f32; 3] {
        [self.one(0, x), self.one(1, y), self.one(2, z)]
    }

    /// `BKE_curvemapping_evaluateRGBF`.
    #[must_use]
    pub fn evaluate_rgbf(&self, rgb: [f32; 3]) -> [f32; 3] {
        self.evaluate_3f(rgb.map(|v| self.one(3, v)))
    }
}
