// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/curve.cc (v5.3.1): the Bézier handles
// (`calchandleNurb_intern`, `BKE_nurb_handle_smooth_fcurve`, `BKE_nurb_bezt_handle_test`) and
// `BKE_curve_forward_diff_bezier`. What legacy curves are made into for paths is in
// blenkernel's `curve_bevlist.rs`. Moved here from blenkernel to be below blenloader, which
// recalculates the handles of F-curves it scales; blenkernel re-exports it as `curve`.

//! Handles of Bézier points: automatic, vector and aligned ones from the points beside them, and
//! the smooth automatic handles of F-Curves.

use crate::consts::{
    BEZT_FLAG_SELECT, FCURVE_SMOOTH_NONE, HD_ALIGN, HD_ALIGN_DOUBLESIDE, HD_AUTO, HD_AUTO_ANIM,
    HD_AUTOTYPE_LOCKED_FINAL, HD_AUTOTYPE_NORMAL, HD_FREE, HD_VECT,
};
use blenlib::math_base::{max_ff, min_ff};
use blenlib::math_solvers::tridiagonal_solve_cyclic;
use blenlib::math_vector::{len_v3v3, madd_v3_fl};
use blenlib::{Float3, add_v3, len_v3, sub_v3};
use dna::BezTriple;

/// An automatic handle (`HD_AUTO`, `HD_AUTO_ANIM`).
fn is_auto(h: u8) -> bool {
    matches!(h, HD_AUTO | HD_AUTO_ANIM)
}

fn is_align(h: u8) -> bool {
    matches!(h, HD_ALIGN | HD_ALIGN_DOUBLESIDE)
}

/// `BEZT_IS_AUTOH`: both handles are automatic.
#[must_use]
pub fn bezt_is_autoh(bezt: &BezTriple) -> bool {
    is_auto(bezt.h1) && is_auto(bezt.h2)
}

/// `BEZT_ISSEL_ANY`.
#[must_use]
pub fn bezt_issel_any(bezt: &BezTriple) -> bool {
    (bezt.f1 | bezt.f2 | bezt.f3) & BEZT_FLAG_SELECT != 0
}

/// `BEZT_DESEL_ALL`.
pub fn bezt_desel_all(bezt: &mut BezTriple) {
    bezt.f1 &= !BEZT_FLAG_SELECT;
    bezt.f2 &= !BEZT_FLAG_SELECT;
    bezt.f3 &= !BEZT_FLAG_SELECT;
}

/// `BEZT_SEL_ALL`.
pub fn bezt_sel_all(bezt: &mut BezTriple) {
    bezt.f1 |= BEZT_FLAG_SELECT;
    bezt.f2 |= BEZT_FLAG_SELECT;
    bezt.f3 |= BEZT_FLAG_SELECT;
}

/// `BKE_curve_forward_diff_bezier`: `it + 1` points of a Bézier curve, each from the one before.
#[must_use]
pub fn forward_diff_bezier(control: &[Float3; 4], it: usize) -> Vec<Float3> {
    let n = it as f32;
    let mut axes = [0, 1, 2].map(|i| {
        let [q0, q1, q2, q3] = control.map(|p| p.get(i).copied().unwrap_or(0.0));
        let mut f = n;
        let rt1 = 3.0 * (q1 - q0) / f;
        f *= f;
        let rt2 = 3.0 * (q0 - 2.0 * q1 + q2) / f;
        f *= n;
        let rt3 = (q3 - q0 + 3.0 * (q1 - q2)) / f;
        [q0, rt1 + rt2 + rt3, 2.0 * rt2 + 6.0 * rt3, 6.0 * rt3]
    });
    (0..=it)
        .map(|_| {
            let point = axes.map(|q| q[0]);
            for q in &mut axes {
                q[0] += q[1];
                q[1] += q[2];
                q[2] += q[3];
            }
            point
        })
        .collect()
}

/// `calchandleNurb_intern`: sets the handles of `bezt` that follow from its type and the points
/// (not the handles) before and after it.
pub fn nurb_handle_calc_ex(
    bezt: &mut BezTriple,
    prev: Option<Float3>,
    next: Option<Float3>,
    handle_sel_flag: u8,
    is_fcurve: bool,
    skip_align: bool,
    fcurve_smoothing: u8,
) {
    const EPS: f32 = 1e-5;

    // Assume a normal handle until we check.
    bezt.auto_handle_type = HD_AUTOTYPE_NORMAL;

    if bezt.h1 == HD_FREE && bezt.h2 == HD_FREE {
        return;
    }

    let p2 = bezt.vec[1];
    // Beside an end point, the mirrored point on the other side.
    let mirror = |p: Float3| [2.0 * p2[0] - p[0], 2.0 * p2[1] - p[1], 2.0 * p2[2] - p[2]];
    let (p1, p3) = match (prev, next) {
        // Single point, no need to calculate handles.
        (None, None) => return,
        (None, Some(n)) => (mirror(n), n),
        (Some(p), None) => (p, mirror(p)),
        (Some(p), Some(n)) => (p, n),
    };

    let dvec_a = sub_v3(p2, p1);
    let dvec_b = sub_v3(p3, p2);

    let nonzero = |v: f32| if v == 0.0 { 1.0 } else { v };
    let (mut len_a, mut len_b) = if is_fcurve {
        (nonzero(dvec_a[0]), nonzero(dvec_b[0]))
    } else {
        (nonzero(len_v3(dvec_a)), nonzero(len_v3(dvec_b)))
    };

    if is_auto(bezt.h1) || is_auto(bezt.h2) {
        let tvec = [
            dvec_b[0] / len_b + dvec_a[0] / len_a,
            dvec_b[1] / len_b + dvec_a[1] / len_a,
            dvec_b[2] / len_b + dvec_a[2] / len_a,
        ];
        let mut len = if !is_fcurve {
            len_v3(tvec)
        } else if fcurve_smoothing != FCURVE_SMOOTH_NONE {
            // Force the horizontal handle size to be 1/3 of the key interval so that
            // the X component of the parametric Bézier curve is a linear spline.
            6.0 / 2.5614
        } else {
            tvec[0]
        };
        len *= 2.5614;

        if len != 0.0 {
            // Only for F-Curves.
            let (mut leftviolate, mut rightviolate) = (false, false);

            if !is_fcurve || fcurve_smoothing == FCURVE_SMOOTH_NONE {
                len_a = if 5.0 * len_b < len_a { 5.0 * len_b } else { len_a };
                len_b = if 5.0 * len_a < len_b { 5.0 * len_a } else { len_b };
            }

            // Heights of the points beside, relative to this one, when both exist.
            let ydiff = prev.zip(next).map(|(p, n)| (p[1] - p2[1], n[1] - p2[1], p[1], n[1]));

            if is_auto(bezt.h1) {
                len_a /= len;
                bezt.vec[0] = madd_v3_fl(p2, tvec, -len_a);

                if bezt.h1 == HD_AUTO_ANIM
                    && let Some((ydiff1, ydiff2, prev_y, _)) = ydiff
                {
                    // Keep horizontal if extrema.
                    if (ydiff1 <= 0.0 && ydiff2 <= 0.0) || (ydiff1 >= 0.0 && ydiff2 >= 0.0) {
                        bezt.vec[0][1] = p2[1];
                        bezt.auto_handle_type = HD_AUTOTYPE_LOCKED_FINAL;
                    } else {
                        // Handles should not be beyond the height of the points beside.
                        let y = bezt.vec[0][1];
                        let beyond = if ydiff1 <= 0.0 { prev_y > y } else { prev_y < y };
                        if beyond {
                            bezt.vec[0][1] = prev_y;
                            leftviolate = true;
                        }
                    }
                }
            }
            if is_auto(bezt.h2) {
                len_b /= len;
                bezt.vec[2] = madd_v3_fl(p2, tvec, len_b);

                if bezt.h2 == HD_AUTO_ANIM
                    && let Some((ydiff1, ydiff2, _, next_y)) = ydiff
                {
                    if (ydiff1 <= 0.0 && ydiff2 <= 0.0) || (ydiff1 >= 0.0 && ydiff2 >= 0.0) {
                        bezt.vec[2][1] = p2[1];
                        bezt.auto_handle_type = HD_AUTOTYPE_LOCKED_FINAL;
                    } else {
                        let y = bezt.vec[2][1];
                        let beyond = if ydiff1 <= 0.0 { next_y < y } else { next_y > y };
                        if beyond {
                            bezt.vec[2][1] = next_y;
                            rightviolate = true;
                        }
                    }
                }
            }
            if leftviolate || rightviolate {
                // Align the other handle, in two dimensions.
                let h1_x = bezt.vec[0][0] - p2[0];
                let h2_x = p2[0] - bezt.vec[2][0];
                if leftviolate {
                    bezt.vec[2][1] = p2[1] + ((p2[1] - bezt.vec[0][1]) / h1_x) * h2_x;
                } else {
                    bezt.vec[0][1] = p2[1] + ((p2[1] - bezt.vec[2][1]) / h2_x) * h1_x;
                }
            }
        }
    }

    if bezt.h1 == HD_VECT {
        bezt.vec[0] = madd_v3_fl(p2, dvec_a, -1.0 / 3.0);
    }
    if bezt.h2 == HD_VECT {
        bezt.vec[2] = madd_v3_fl(p2, dvec_b, 1.0 / 3.0);
    }

    if skip_align
        // When one handle is free, aligning makes no sense, see: #35952
        || bezt.h1 == HD_FREE
        || bezt.h2 == HD_FREE
        // Also when no handles are aligned, skip this step.
        || (!is_align(bezt.h1) && !is_align(bezt.h2))
    {
        // Handles need to be updated during animation and applying stuff like hooks,
        // but in such situations it's quite difficult to distinguish in which order
        // align handles should be aligned so skip them for now.
        return;
    }

    let len_a = nonzero(len_v3v3(p2, bezt.vec[0]));
    let len_b = nonzero(len_v3v3(p2, bezt.vec[2]));
    let len_ratio = len_a / len_b;
    let opposite = |h: Float3, len: f32| {
        [p2[0] + len * (p2[0] - h[0]), p2[1] + len * (p2[1] - h[1]), p2[2] + len * (p2[2] - h[2])]
    };
    let align_h2 = |bezt: &mut BezTriple| {
        if is_align(bezt.h2) && len_a > EPS {
            bezt.vec[2] = opposite(bezt.vec[0], 1.0 / len_ratio);
        }
    };
    let align_h1 = |bezt: &mut BezTriple| {
        if is_align(bezt.h1) && len_b > EPS {
            bezt.vec[0] = opposite(bezt.vec[2], len_ratio);
        }
    };
    // The selected handle leads.
    if bezt.f1 & handle_sel_flag != 0 {
        align_h2(bezt);
        align_h1(bezt);
    } else {
        align_h1(bezt);
        align_h2(bezt);
    }
}

/// The rows of the tridiagonal system `a[i] h[i-1] + b[i] h[i] + c[i] h[i+1] = d[i]`.
#[derive(Clone, Default)]
struct Equations {
    a: Vec<f32>,
    b: Vec<f32>,
    c: Vec<f32>,
    d: Vec<f32>,
}

fn at(v: &[f32], i: usize) -> f32 {
    v.get(i).copied().unwrap_or(0.0)
}

impl Equations {
    fn new(n: usize) -> Equations {
        Equations { a: vec![0.0; n], b: vec![0.0; n], c: vec![0.0; n], d: vec![0.0; n] }
    }

    fn row(&self, i: usize) -> [f32; 4] {
        [at(&self.a, i), at(&self.b, i), at(&self.c, i), at(&self.d, i)]
    }

    fn set(&mut self, i: usize, [a, b, c, d]: [f32; 4]) {
        for (v, x) in [(&mut self.a, a), (&mut self.b, b), (&mut self.c, c), (&mut self.d, d)] {
            if let Some(v) = v.get_mut(i) {
                *v = x;
            }
        }
    }

    /// `bezier_lock_unknown`.
    fn lock(&mut self, i: usize, value: f32) {
        self.set(i, [0.0, 1.0, 0.0, value]);
    }

    /// `bezier_relax_direction`: in which direction to change `h[i]` to satisfy its equation
    /// better. Only the sign is meaningful.
    fn relax_direction(&self, h: &[f32], i: usize, count: usize) -> f32 {
        let [a, b, c, d] = self.row(i);
        let state = a * at(h, (i + count - 1) % count) + b * at(h, i) + c * at(h, (i + 1) % count) - d;
        -state * b
    }
}

/// `tridiagonal_solve_with_limits`.
fn solve_with_limits(mut eq: Equations, hmin: &[f32], hmax: &[f32], n: usize) -> Option<Vec<f32>> {
    for v in [&mut eq.a, &mut eq.b, &mut eq.c, &mut eq.d] {
        v.truncate(n);
    }
    let original = eq.clone();
    let mut is_locked = vec![false; n];
    let mut num_unlocks = vec![0u8; n];

    loop {
        let h = tridiagonal_solve_cyclic(&eq.a, &eq.b, &eq.c, &eq.d)?;

        // First check if any handles overshoot the limits, and lock them. Only handles that go in
        // the right direction are locked when there are such.
        let overshoots: Vec<(usize, f32)> = h
            .iter()
            .zip(hmin.iter().zip(hmax))
            .enumerate()
            .filter(|&(_, (h, (&min, &max)))| !(min..=max).contains(h))
            .map(|(i, (&h, (&min, &max)))| (i, if h > max { max } else { min }))
            .collect();
        let mut locked = false;
        for all in [false, true] {
            for &(i, target) in overshoots.iter().filter(|(_, target)| *target != 0.0 || all) {
                if let Some(l) = is_locked.get_mut(i) {
                    *l = true;
                }
                eq.lock(i, target);
                locked = true;
            }
            if locked {
                break;
            }
        }

        // If no handles overshot and were locked, see if it may be a good idea to unlock some.
        let mut unlocked = false;
        if !locked {
            for (i, (l, tries)) in is_locked.iter_mut().zip(&mut num_unlocks).enumerate() {
                // To definitely avoid infinite loops limit this to 2 times.
                if !*l || *tries >= 2 {
                    continue;
                }
                // If the handle wants to move in an allowable direction, release it.
                let relax = original.relax_direction(&h, i, n);
                if (relax > 0.0 && at(&h, i) < at(hmax, i)) || (relax < 0.0 && at(&h, i) > at(hmin, i)) {
                    eq.set(i, original.row(i));
                    *l = false;
                    *tries += 1;
                    unlocked = true;
                }
            }
        }
        if overshoots.is_empty() && !unlocked {
            return Some(h);
        }
    }
}

/// `bezier_clamp`: auto clamp prevents its own point going the wrong way, and adjacent handles
/// overshooting. `limits` are the lowest and highest handle.
fn bezier_clamp(limits: Option<(&mut f32, &mut f32)>, dy: f32, clamp: bool) {
    let Some((hmin, hmax)) = limits.filter(|_| clamp) else { return };
    if dy > 0.0 {
        *hmax = min_ff(*hmax, dy);
        *hmin = 0.0;
    } else if dy < 0.0 {
        *hmax = 0.0;
        *hmin = max_ff(*hmin, dy);
    } else {
        *hmax = 0.0;
        *hmin = 0.0;
    }
}

/// `bezier_output_handle`: writes a solved handle, `dy` from its point. Only automatic and vector
/// handles are assigned.
fn bezier_output_handle(bezt: Option<&mut BezTriple>, right: bool, dy: f32, endpoint: bool) {
    let Some(bezt) = bezt else { return };
    let (h1, h2) = (bezt.h1, bezt.h2);
    let [left_co, point, right_co] = &mut bezt.vec;
    let (own, other, hr, hm) = if right { (right_co, left_co, h2, h1) } else { (left_co, right_co, h1, h2) };
    if !(is_auto(hr) || hr == HD_VECT) {
        return;
    }
    own[1] = point[1] + dy;

    if is_align(hm) {
        // Fix up the aligned handle, if any.
        let hlen = len_v3v3(*point, *other);
        let h2len = len_v3v3(*point, *own);
        *other = madd_v3_fl(*point, sub_v3(*point, *own), hlen / h2len);
    } else if endpoint && (is_auto(hm) || hm == HD_VECT) {
        // At end points of the curve, mirror the handle to the other side.
        *other = add_v3(*point, sub_v3(*point, *own));
    }
}

/// `bezier_check_solve_end_handle`.
fn check_solve_end_handle(bezt: &BezTriple, htype: u8, end: bool) -> bool {
    htype == HD_VECT || (end && is_auto(htype) && bezt.auto_handle_type == HD_AUTOTYPE_NORMAL)
}

/// `bezier_calc_handle_adj`: the height of a fixed handle (scaled to fit when the handles meet in
/// X), and the correction for its X size not being a third of the interval.
fn handle_adj(hsize: Float3, dx: f32) -> (f32, f32) {
    let mut size = [hsize[0], hsize[1]];
    let fac = dx / (size[0] + dx / 3.0);
    if fac < 1.0 {
        size = [size[0] * fac, size[1] * fac];
    }
    (size[1], 1.0 - 3.0 * size[0] / dx)
}

/// `bezier_handle_calc_smooth_fcurve`: the handles of the points between two fixed ones, so that
/// the acceleration has no jumps: the smoothest possible way through all the points.
///
/// A handle depends on its neighbours, so this is a system of equations, one per point, that only
/// looks one point to each side. With `x`, `y` the points, `h[i]` the height of the right handle
/// above its point, `dx[i] = x[i] - x[i-1]`, `dy[i] = y[i] - y[i-1]` and handles that are a third
/// of their interval wide:
///
/// 1. `l[i] = dx[i+1] / dx[i]` relates the handles on both sides of a point (equal slopes);
/// 2. equal second derivatives give
///    `l[i]² h[i-1] + (2 l[i] + 2) h[i] + 1/l[i+1] h[i+1] = dy[i] l[i]² + dy[i+1]`;
/// 3. beside a fixed handle of another width, `R` of the interval, `(1 - 3R) l[i] h[i]` is added
///    (and `(1 - 3L) h[i]` on the other side);
/// 4. an end without acceleration leaves out the parts beyond it;
/// 5. a full cycle joins the last point and the first, with `l[0] = l[N] = dx[1] / dx[N]`.
fn smooth_sequence(bezt: &mut [BezTriple], start: usize, count: usize, cycle: bool) {
    let total = bezt.len();
    if count < 2 {
        return;
    }
    let full_cycle = start == 0 && count == total && cycle;
    let last = if start + count > total { start + count - total } else { start + count - 1 };
    let (Some(&first_bezt), Some(&last_bezt)) = (bezt.get(start), bezt.get(last)) else { return };

    let mut solve_first = check_solve_end_handle(&first_bezt, first_bezt.h2, start == 0);
    let mut solve_last = check_solve_end_handle(&last_bezt, last_bezt.h1, start + count == total);
    if count == 2 && !full_cycle && solve_first == solve_last {
        return;
    }

    // The points 1..count of the sequence; a cyclic one goes on from the last to the second, as
    // the last and the first are one point.
    let mut points = Vec::with_capacity(count - 1);
    let mut j = start + 1;
    for _ in 1..count {
        points.push(j);
        j = if cycle && j == total - 1 { 1 } else { j + 1 };
    }

    // Point locations.
    let mut dx = vec![f32::NAN; count];
    let mut dy = vec![f32::NAN; count];
    for ((dx, dy), &j) in dx.iter_mut().zip(&mut dy).skip(1).zip(&points) {
        if let (Some(b), Some(a)) = (bezt.get(j), bezt.get(j.wrapping_sub(1))) {
            *dx = b.vec[1][0] - a.vec[1][0];
            *dy = b.vec[1][1] - a.vec[1][1];
        }
    }

    // Ratios of the X intervals.
    let mut l = vec![1.0f32; count];
    for (l, w) in l.iter_mut().skip(1).zip(dx.windows(2).skip(1)) {
        if let [a, b] = w {
            *l = b / a;
        }
    }
    if full_cycle {
        let (dx_n, dy_n) = (at(&dx, count - 1), at(&dy, count - 1));
        let ratio = at(&dx, 1) / dx_n;
        for (v, x) in [(&mut dx, dx_n), (&mut dy, dy_n), (&mut l, ratio)] {
            if let Some(v) = v.first_mut() {
                *v = x;
            }
        }
        if let Some(v) = l.last_mut() {
            *v = ratio;
        }
    }

    // Handle clamp ranges.
    let mut hmax = vec![f32::MAX; count];
    let mut hmin = vec![-f32::MAX; count];
    let is_clamped = |b: Option<&BezTriple>| b.is_some_and(|b| b.h1 == HD_AUTO_ANIM || b.h2 == HD_AUTO_ANIM);
    let mut clamped_cur = is_clamped(Some(&first_bezt));
    for (i, &j) in (1..count).zip(&points) {
        let clamped_prev = clamped_cur;
        clamped_cur = is_clamped(bezt.get(j)) || (cycle && j == total - 1 && is_clamped(bezt.first()));
        let dy = at(&dy, i);
        bezier_clamp(hmin.get_mut(i - 1).zip(hmax.get_mut(i - 1)), dy, clamped_prev);
        bezier_clamp(hmin.get_mut(i).zip(hmax.get_mut(i)), dy * at(&l, i), clamped_cur);
    }

    let continuous = |i: usize| {
        let (li, dyi) = (at(&l, i), at(&dy, i));
        [li * li, 2.0 * (li + 1.0), 1.0 / at(&l, i + 1), dyi * li * li + at(&dy, i + 1)]
    };

    let mut eq = Equations::new(count);
    let mut solve_count = count;
    let (mut first_handle_adj, mut last_handle_adj) = (0.0, 0.0);
    if full_cycle {
        // A full cycle merges the first and last points into a continuous loop: one unknown less.
        solve_count = count - 1;
        let (min_n, max_n) = (at(&hmin, solve_count), at(&hmax, solve_count));
        if let Some((min, max)) = hmin.first_mut().zip(hmax.first_mut()) {
            *min = max_ff(*min, min_n);
            *max = min_ff(*max, max_n);
        }
        solve_first = true;
        solve_last = true;
        eq.set(0, continuous(0));
    } else {
        // Boundary condition: fixed handles or zero curvature.
        if solve_first {
            eq.set(0, [0.0, 2.0, 1.0 / at(&l, 1), at(&dy, 1)]);
        } else {
            let (h, adj) = handle_adj(sub_v3(first_bezt.vec[2], first_bezt.vec[1]), at(&dx, 1));
            first_handle_adj = adj;
            eq.lock(0, h);
        }
        let n = count - 1;
        if solve_last {
            let (li, dyi) = (at(&l, n), at(&dy, n));
            eq.set(n, [li * li, 2.0 * li, 0.0, dyi * li * li]);
        } else {
            let (h, adj) = handle_adj(sub_v3(last_bezt.vec[1], last_bezt.vec[0]), at(&dx, n));
            last_handle_adj = adj;
            eq.lock(n, h);
        }
    }

    // The main system of equations.
    for i in 1..count - 1 {
        eq.set(i, continuous(i));
    }

    // Correction for user-defined handles with nonstandard X positions.
    if !full_cycle {
        if (count > 2 || solve_last)
            && let Some(b) = eq.b.get_mut(1)
        {
            *b += at(&l, 1) * first_handle_adj;
        }
        if (count > 2 || solve_first)
            && let Some(b) = eq.b.get_mut(count - 2)
        {
            *b += last_handle_adj;
        }
    }

    let Some(mut h) = solve_with_limits(eq, &hmin, &hmax, solve_count) else { return };
    if full_cycle && let Some(&h0) = h.first() {
        h.push(h0);
    }

    for (i, &j) in (1..count - 1).zip(&points) {
        let end = j == total - 1;
        let h = at(&h, i);
        bezier_output_handle(bezt.get_mut(j), false, -h / at(&l, i), end);
        let j = if end { 0 } else { j };
        bezier_output_handle(bezt.get_mut(j), true, h, end);
    }
    if solve_first {
        bezier_output_handle(bezt.get_mut(start), true, at(&h, 0), start == 0);
    }
    if solve_last {
        let n = count - 1;
        bezier_output_handle(bezt.get_mut(last), false, -at(&h, n) / at(&l, n), start + count == total);
    }
}

fn is_free_auto_point(bezt: Option<&BezTriple>) -> bool {
    bezt.is_some_and(|b| bezt_is_autoh(b) && b.auto_handle_type == HD_AUTOTYPE_NORMAL)
}

/// `BKE_nurb_handle_smooth_fcurve`: smooths every run of free automatic handles. The first pass
/// ([`nurb_handle_calc_ex`] on every point) must have been done.
pub fn nurb_handle_smooth_fcurve(bezt: &mut [BezTriple], cyclic: bool) {
    let total = bezt.len();
    if total < 2 {
        return;
    }
    // Ignore cyclic extrapolation if end points are locked.
    let cyclic = cyclic && is_free_auto_point(bezt.first()) && is_free_auto_point(bezt.last());

    // If cyclic, try to find a break in the sequence.
    let mut search_base = 0;
    if cyclic {
        match (1..total - 1).find(|&i| !is_free_auto_point(bezt.get(i))) {
            Some(i) => search_base = i,
            None => {
                // All points are freely changeable auto handles: solve as a full cycle.
                smooth_sequence(bezt, 0, total, cyclic);
                return;
            }
        }
    }

    // Find continuous sequences of free auto handles and smooth them, starting at `search_base`.
    // In cyclic mode these can span the cycle boundary.
    let (mut start, mut count) = (search_base, 1);
    let mut j = start + 1;
    for _ in 1..total {
        // In cyclic mode: jump from the last to the first point when necessary.
        if j == total - 1 && cyclic {
            j = 0;
        }
        // A handle that is not automatic closes the list.
        if is_free_auto_point(bezt.get(j)) {
            count += 1;
        } else {
            smooth_sequence(bezt, start, count + 1, cyclic);
            start = j;
            count = 1;
        }
        j += 1;
    }
    if count > 1 {
        smooth_sequence(bezt, start, count, cyclic);
    }
}

/// `eNurbHandleTest_Mode`: which parts of a point have to be selected to count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandleTest {
    KnotOnly,
    /// The knot alone, or each part when the knot is not selected.
    KnotOrEach,
    Each,
}

/// `BKE_nurb_bezt_handle_test`: turns handles into types that can stay where a half selected point
/// was moved: automatic ones into aligned ones, vector ones into free ones.
pub fn nurb_bezt_handle_test(bezt: &mut BezTriple, sel_flag: u8, mode: HandleTest, use_around_local: bool) {
    let knot = bezt.f2 & sel_flag != 0;
    let (f1, mut f2, f3) = match mode {
        HandleTest::KnotOnly => (knot, knot, knot),
        HandleTest::KnotOrEach if knot => (true, true, true),
        _ => (bezt.f1 & sel_flag != 0, knot, bezt.f3 & sel_flag != 0),
    };
    if use_around_local {
        f2 = false;
    }
    // Check for partial selection.
    if f1 == f2 && f2 == f3 {
        return;
    }
    for (h, f) in [(&mut bezt.h1, f1), (&mut bezt.h2, f3)] {
        if is_auto(*h) {
            *h = HD_ALIGN;
        }
        if *h == HD_VECT && f != f2 {
            *h = HD_FREE;
        }
    }
}

/// Points moved along by `delta` with their handles (`cycle_offset_triple`, the part that is
/// used: where a neighbour across the end of a cycle is).
#[must_use]
pub fn cycle_offset_point(p: Float3, from: Float3, to: Float3) -> Float3 {
    add_v3(p, sub_v3(to, from))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(x: f32, y: f32, h: u8) -> BezTriple {
        let mut b: BezTriple = bytemuck::Zeroable::zeroed();
        b.vec = [[x - 1.0, y, 0.0], [x, y, 0.0], [x + 1.0, y, 0.0]];
        b.h1 = h;
        b.h2 = h;
        b
    }

    #[test]
    fn vector_handles_point_at_the_neighbours() {
        let mut b = key(3.0, 3.0, HD_VECT);
        nurb_handle_calc_ex(&mut b, Some([0.0; 3]), Some([6.0, 0.0, 0.0]), 1, true, false, 0);
        assert!((b.vec[0][0] - 2.0).abs() < 1e-6 && (b.vec[0][1] - 2.0).abs() < 1e-6);
        assert!((b.vec[2][0] - 4.0).abs() < 1e-6 && (b.vec[2][1] - 2.0).abs() < 1e-6);
    }

    #[test]
    fn a_half_selected_point_keeps_its_shape() {
        let mut b = key(0.0, 0.0, HD_AUTO_ANIM);
        b.f3 = 1;
        nurb_bezt_handle_test(&mut b, 1, HandleTest::Each, false);
        assert_eq!((b.h1, b.h2), (HD_ALIGN, HD_ALIGN));
        let mut b = key(0.0, 0.0, HD_VECT);
        b.f1 = 1;
        nurb_bezt_handle_test(&mut b, 1, HandleTest::Each, false);
        assert_eq!((b.h1, b.h2), (HD_FREE, HD_VECT));
        let mut b = key(0.0, 0.0, HD_VECT);
        b.f2 = 1;
        nurb_bezt_handle_test(&mut b, 1, HandleTest::KnotOnly, false);
        assert_eq!((b.h1, b.h2), (HD_VECT, HD_VECT));
    }
}
