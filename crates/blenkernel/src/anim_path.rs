// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/anim_path.cc (v5.3.1).

//! Places on a path: where something is at a part of a curve's length.

use crate::curve_bevlist::{BevList, BevPoint, Curve, bevel_lists_make};
use crate::key::{curve_position_weights, curve_tangent_weights};
use crate::rig_enums::{CU_BEZIER, CU_NURBS, CU_POLY, KEY_BSPLINE, KEY_CARDINAL, KEY_LINEAR};
use blenlib::Float3;
use blenlib::math_rotation::{Quat, interp_qt};
use blenlib::math_vector::{interp4_v3, len_v3v3, negate_v3};

/// The first spline of a curve as a path, with the length up to the end of each of its segments
/// (`CurveCache::anim_path_accum_length`).
#[derive(Clone, Debug)]
pub struct AnimPath {
    pub list: BevList,
    pub accum_length: Vec<f32>,
    /// The spline goes straight from one point to the next (`CU_POLY`, `CU_BEZIER`, `CU_NURBS`).
    straight: bool,
}

/// A place on a path.
#[derive(Clone, Copy, Debug, Default)]
pub struct PathPoint {
    pub vec: Float3,
    pub tilt: f32,
    pub dir: Float3,
    pub quat: Quat,
    pub radius: f32,
    pub weight: f32,
}

impl AnimPath {
    /// `BKE_anim_path_calc_data`.
    #[must_use]
    pub fn new(cu: &Curve) -> Option<AnimPath> {
        let list = bevel_lists_make(cu).into_iter().next()?;
        if list.points.is_empty() {
            return None;
        }
        let mut length = 0.0;
        let mut accum_length: Vec<f32> = list
            .points
            .windows(2)
            .map(|pair| {
                if let [a, b] = pair {
                    length += len_v3v3(a.vec, b.vec);
                }
                length
            })
            .collect();
        if let (true, Some(a), Some(b)) = (list.is_cyclic, list.points.first(), list.points.last()) {
            accum_length.push(length + len_v3v3(a.vec, b.vec));
        }
        let straight = cu.nurbs.first().is_some_and(|nu| matches!(nu.kind, CU_POLY | CU_BEZIER | CU_NURBS));
        Some(AnimPath { list, accum_length, straight })
    }

    /// `BKE_anim_path_get_length`.
    #[must_use]
    pub fn length(&self) -> f32 {
        self.accum_length.last().copied().unwrap_or(0.0)
    }

    /// `get_curve_points_from_idx`: the points around a segment, and whether the last two are the
    /// same one.
    fn points_around(&self, i: usize) -> ([BevPoint; 4], bool) {
        let n = self.list.points.len();
        let cyclic = self.list.is_cyclic;
        let at = |i: usize| self.list.points.get(i).copied().unwrap_or_default();
        let [p0, p1, p2, p3] = if i == 0 {
            [if cyclic { n - 1 } else { 0 }, 0, 1, if n > 2 { 2 } else { 1 }]
        } else if i + 2 == n {
            [i - 1, i, i + 1, if cyclic { 0 } else { i + 1 }]
        } else if i + 1 == n {
            [i - 1, i, 0, 1]
        } else {
            [i - 1, i, i + 1, i + 2]
        };
        ([at(p0), at(p1), at(p2), at(p3)], p2 == p3)
    }

    /// `binary_search_anim_path`: the segment a length ends in, and how far into it.
    fn search(&self, goal_len: f32) -> Option<(usize, f32)> {
        let len = |i: usize| self.accum_length.get(i).copied().unwrap_or(0.0);
        let first = || Some((0, goal_len / len(0)));
        let (mut base, mut step) = (0, self.accum_length.len().checked_sub(1)?);
        if step == 0 {
            return first();
        }
        loop {
            let i = base + step / 2;
            let (left, right) = (len(i), len(i + 1));
            if left <= goal_len && right > goal_len {
                return Some((i + 1, (goal_len - left) / (right - left)));
            }
            if i == 0 {
                // We ended up at the first segment. The point must be in here.
                return first();
            }
            if step == 0 {
                return None;
            }
            if left < goal_len {
                // Go to the right.
                base = i + 1;
                step -= 1;
            }
            step /= 2;
        }
    }

    /// `BKE_where_on_path`: the place at a part of the length (0 to 1). Beyond the ends of an open
    /// path it goes on straight.
    #[must_use]
    pub fn where_is(&self, mut ctime: f32) -> Option<PathPoint> {
        if self.list.points.len() < 2 {
            return None;
        }
        if self.list.is_cyclic && !(0.0..=1.0).contains(&ctime) {
            ctime -= ctime.floor();
        }
        let len = |i: usize| self.accum_length.get(i).copied().unwrap_or(0.0);
        let goal_len = ctime * self.length();
        let (i, frac) = if ctime <= 0.0 || ctime >= 1.0 {
            let i = if ctime >= 1.0 { self.accum_length.len() - 1 } else { 0 };
            let before = if i == 0 { 0.0 } else { len(i - 1) };
            (i, if i == 0 { goal_len / len(0) } else { (goal_len - before) / (len(i) - before) })
        } else {
            self.search(goal_len)?
        };
        let ([p0, p1, p2, p3], at_end) = self.points_around(i);
        let w = curve_tangent_weights(frac, KEY_BSPLINE);
        let dir = negate_v3(interp4_v3(p0.vec, p1.vec, p2.vec, p3.vec, w));
        // The points of the splines are on the curve already.
        let w = match (self.straight, at_end) {
            (true, _) => curve_position_weights(frac, KEY_LINEAR),
            (_, true) => curve_position_weights(frac, KEY_CARDINAL),
            _ => curve_position_weights(frac, KEY_BSPLINE),
        };
        let mix = |v: [f32; 4], w: [f32; 4]| w[0] * v[0] + w[1] * v[1] + w[2] * v[2] + w[3] * v[3];
        let axis = |i: usize| mix([p0, p1, p2, p3].map(|p| p.vec.get(i).copied().unwrap_or(0.0)), w);
        let vec = [axis(0), axis(1), axis(2)];
        // The rest doesn't go on beyond the ends.
        let w = w.map(|w| w.clamp(0.0, 1.0));
        let blend = |a: Quat, b: Quat, wa: f32, wb: f32, other: Quat| {
            let total = wa + wb;
            if total > f32::EPSILON { interp_qt(a, b, wb / total) } else { other }
        };
        let q1 = blend(p0.quat, p3.quat, w[0], w[3], p1.quat);
        let q2 = blend(p1.quat, p2.quat, w[1], w[2], p3.quat);
        let total = w[0] + w[1] + w[2] + w[3];
        let quat = if total > f32::EPSILON { interp_qt(q1, q2, (w[1] + w[2]) / total) } else { q2 };
        Some(PathPoint {
            vec,
            tilt: mix([p0.tilt, p1.tilt, p2.tilt, p3.tilt], w),
            dir,
            quat,
            radius: mix([p0.radius, p1.radius, p2.radius, p3.radius], w),
            weight: mix([p0.weight, p1.weight, p2.weight, p3.weight], w),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curve_bevlist::Nurb;
    use crate::rig_enums::CU_3D;
    use bytemuck::Zeroable;

    #[test]
    fn places_on_a_line_of_three_points() {
        let point = |x: f32| dna::BPoint { vec: [x, 0.0, 0.0, 1.0], radius: 1.0, ..Zeroable::zeroed() };
        let nu = Nurb {
            kind: CU_POLY,
            pntsu: 3,
            pntsv: 1,
            resolu: 12,
            bp: vec![point(0.0), point(1.0), point(4.0)],
            ..Default::default()
        };
        let path = AnimPath::new(&Curve { flag: CU_3D, nurbs: vec![nu], ..Default::default() }).unwrap();
        assert_eq!(path.accum_length, [1.0, 4.0]);
        for t in [-0.5, 0.0, 0.1, 0.25, 0.5, 0.99, 1.0, 1.5] {
            let p = path.where_is(t).unwrap();
            assert!((p.vec[0] - t * 4.0).abs() < 1e-5, "{t}: {:?}", p.vec);
            assert!((p.radius - 1.0).abs() < 1e-6);
        }
    }
}
