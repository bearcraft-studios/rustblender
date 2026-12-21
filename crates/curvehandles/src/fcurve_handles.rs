// SPDX-FileCopyrightText: 2009 Blender Authors, Joshua Leung. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/fcurve.cc (v5.3.1): the body of
// `BKE_fcurve_handles_recalc_ex`, on the keys alone so that blenloader can use it.

//! The handles of an F-curve's keys, recalculated after any change to them.

use crate::consts::{FCURVE_EXTRAPOLATE_CONSTANT, FCURVE_SMOOTH_NONE, HD_AUTOTYPE_LOCKED_FINAL, HD_AUTOTYPE_NORMAL};
use crate::curve::{bezt_is_autoh, cycle_offset_point, nurb_handle_calc_ex, nurb_handle_smooth_fcurve};
use blenlib::math_base::{decrement_ulp, increment_ulp};
use dna::BezTriple;
use rayon::prelude::*;

/// The keys from which the handles of a curve are calculated in parallel.
const PARALLEL_HANDLES: usize = 4096;

/// The body of `BKE_fcurve_handles_recalc_ex` on the keys of a curve: `extend` is its
/// extrapolation, `auto_smoothing` its smoothing mode and `is_cyclic` whether its first modifier
/// repeats it (`BKE_fcurve_is_cyclic`).
pub fn handles_recalc(bezt: &mut [BezTriple], extend: i16, auto_smoothing: u8, is_cyclic: bool, handle_sel_flag: u8) {
    let n = bezt.len();
    // At least two points.
    let (Some(&first), Some(&last), Some(_)) = (bezt.first(), bezt.last(), bezt.get(1)) else { return };

    // If the first modifier is Cycles, smooth the curve through the cycle.
    let cycle = is_cyclic && bezt_is_autoh(&first) && bezt_is_autoh(&last);

    // The neighbours across the ends of a cycle: the second key moved one cycle on, and the one
    // before the last moved one back.
    let across = |i: usize, from: &BezTriple, to: &BezTriple| {
        bezt.get(i).filter(|_| cycle).map(|b| cycle_offset_point(b.vec[1], from.vec[1], to.vec[1]))
    };
    let before_first = across(n - 2, &last, &first);
    let after_last = across(1, &first, &last);

    let constant = extend == FCURVE_EXTRAPOLATE_CONSTANT;
    let calc = |i: usize, b: &mut BezTriple, prev: Option<[f32; 3]>, next: Option<[f32; 3]>| {
        // Clamp the handles to either side of the key. The threshold with the next number ensures
        // that the handle length doesn't reach 0, at which point there would be no way to ensure
        // that handles stay aligned. This adds an issue where if a handle is scaled to 0, the
        // other side is set to be horizontal. See #141029 for more info.
        const THRESHOLD: f32 = 0.001;
        let (left, right) = (decrement_ulp(b.vec[1][0] - THRESHOLD), increment_ulp(b.vec[1][0] + THRESHOLD));
        if b.vec[0][0] > left {
            b.vec[0][0] = left;
        }
        if b.vec[2][0] < right {
            b.vec[2][0] = right;
        }

        nurb_handle_calc_ex(b, prev, next, handle_sel_flag, true, false, auto_smoothing);

        // Automatic ease in and out: the ends level with their keys. These are special, they
        // don't need to be adjusted.
        if bezt_is_autoh(b) && !cycle && (i == 0 || i == n - 1) && constant {
            b.vec[0][1] = b.vec[1][1];
            b.vec[2][1] = b.vec[1][1];
            b.auto_handle_type = HD_AUTOTYPE_LOCKED_FINAL;
        }
    };

    if n < PARALLEL_HANDLES {
        let mut prev = before_first;
        let mut rest = bezt.iter_mut().enumerate().peekable();
        while let Some((i, b)) = rest.next() {
            let next = rest.peek().map(|(_, b)| b.vec[1]).or(after_last);
            calc(i, b, prev, next);
            prev = Some(b.vec[1]);
        }
    } else {
        let points: Vec<[f32; 3]> = bezt.iter().map(|b| b.vec[1]).collect();
        bezt.par_iter_mut().with_min_len(256).enumerate().for_each(|(i, b)| {
            let prev = i.checked_sub(1).and_then(|i| points.get(i)).copied().or(before_first);
            let next = points.get(i + 1).copied().or(after_last);
            calc(i, b, prev, next);
        });
    }

    // Avoid total smoothing failure on duplicate keyframes (can happen during grab).
    if let (Some(p), Some(b)) = (before_first, bezt.first_mut())
        && p[0] >= b.vec[1][0]
    {
        b.auto_handle_type = HD_AUTOTYPE_LOCKED_FINAL;
    }
    for i in 1..n {
        if let Some([a, b]) = bezt.get_mut(i - 1..=i)
            && a.vec[1][0] >= b.vec[1][0]
        {
            a.auto_handle_type = HD_AUTOTYPE_LOCKED_FINAL;
            b.auto_handle_type = HD_AUTOTYPE_LOCKED_FINAL;
        }
    }

    // If cyclic extrapolation and Auto Clamp has triggered, ensure it is symmetric.
    let locked = |b: Option<&BezTriple>| b.is_some_and(|b| b.auto_handle_type != HD_AUTOTYPE_NORMAL);
    if cycle && (locked(bezt.first()) || locked(bezt.last())) {
        for i in [0, n - 1] {
            if let Some(b) = bezt.get_mut(i) {
                b.vec[0][1] = b.vec[1][1];
                b.vec[2][1] = b.vec[1][1];
                b.auto_handle_type = HD_AUTOTYPE_LOCKED_FINAL;
            }
        }
    }

    // Do a second pass for auto handle: compute the handle to have 0 acceleration step.
    if auto_smoothing != FCURVE_SMOOTH_NONE {
        nurb_handle_smooth_fcurve(bezt, cycle);
    }
}
