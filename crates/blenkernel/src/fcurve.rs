// SPDX-FileCopyrightText: 2009 Blender Authors, Joshua Leung. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/fcurve.cc (v5.3.1).

//! F-Curves: one animated number over time, as keyframes (Bézier points with handles) or as
//! samples on whole frames, with modifiers on top. With a driver, the driver's value stands in
//! the place of the time.

use crate::anim_enums::*;
use crate::curve::{
    HandleTest, bezt_desel_all, bezt_is_autoh, bezt_issel_any, cycle_offset_point, nurb_bezt_handle_test,
    nurb_handle_calc_ex, nurb_handle_smooth_fcurve,
};
use crate::fcurve_driver::{ChannelDriver, DriverContext, evaluate_driver};
use crate::fmodifier::{
    ActType, FModifier, FModifierData, StackStorage, evaluate_time_fmodifiers, evaluate_value_fmodifiers, find_by_time,
    fmodifiers_read, list_has_suitable_fmodifier,
};
use crate::id_read::IdReader;
use crate::until_blenlib::{is_eqt, sqrt3d};
use blenlib::easing;
use blenlib::math_base::{compare_ff_relative, decrement_ulp, increment_ulp, interpf, max_ff, min_ff};
use dna::{BezTriple, FPoint, Ptr, rctf};
use rayon::prelude::*;

/// `BEZT_BINARYSEARCH_THRESH`: keys closer than this are on the same frame.
pub const BEZT_BINARYSEARCH_THRESH: f32 = 0.01;

/// `FCurve`.
#[derive(Clone, Default)]
pub struct FCurve {
    /// The index of its group in the channelbag (or legacy Action) it is in.
    pub grp: Option<usize>,
    pub driver: Option<Box<ChannelDriver>>,
    pub modifiers: Vec<FModifier>,
    /// The keyframes, by time. A curve has either these or samples.
    pub bezt: Vec<BezTriple>,
    /// The samples, one per whole frame.
    pub fpt: Vec<FPoint>,
    pub active_keyframe_index: i32,
    pub flag: i16,
    pub extend: i16,
    pub auto_smoothing: i8,
    /// The index in the property, for array properties.
    pub array_index: i32,
    /// The property it animates, from the ID on.
    pub rna_path: String,
    pub color_mode: i32,
    pub color: [f32; 3],
    /// What the Graph Editor normalizes by.
    pub prev_norm_factor: f32,
    pub prev_offset: f32,
}

impl std::fmt::Debug for FCurve {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "FCurve({}[{}], {} points)", self.rna_path, self.array_index, self.totvert())
    }
}

impl FCurve {
    /// `BKE_fcurve_create`.
    #[must_use]
    pub fn new() -> FCurve {
        FCurve { prev_norm_factor: 1.0, ..FCurve::default() }
    }

    /// How many keys (or samples) it has.
    #[must_use]
    pub fn totvert(&self) -> usize {
        if self.bezt.is_empty() { self.fpt.len() } else { self.bezt.len() }
    }

    fn flag(&self, flag: i16) -> bool {
        self.flag & flag != 0
    }
}

/// `BKE_fcurve_find`.
#[must_use]
pub fn fcurve_find<'a>(list: &'a [FCurve], rna_path: &str, array_index: i32) -> Option<&'a FCurve> {
    // Check indices first, much cheaper than a string comparison.
    list.iter().find(|f| f.array_index == array_index && f.rna_path == rna_path)
}

// Finding keyframes.

/// `BKE_fcurve_bezt_binarysearch_index_ex`: the index to insert a key at, and whether there is one
/// within `threshold` of it already.
#[must_use]
pub fn fcurve_bezt_binarysearch_index_ex(array: &[BezTriple], frame: f32, threshold: f32) -> (usize, bool) {
    find_by_time(array, frame, threshold, |b| b.vec[1][0])
}

/// `BKE_fcurve_bezt_binarysearch_index`.
#[must_use]
pub fn fcurve_bezt_binarysearch_index(array: &[BezTriple], frame: f32) -> (usize, bool) {
    fcurve_bezt_binarysearch_index_ex(array, frame, BEZT_BINARYSEARCH_THRESH)
}

/// `get_bounding_bezt_indices`: the first and last key in a range of frames (all without one),
/// counting only selected ones when asked to.
fn bounding_bezt_indices(fcu: &FCurve, selected_only: bool, range: Option<[f32; 2]>) -> Option<(usize, usize)> {
    let last_key = fcu.bezt.len().checked_sub(1)?;
    let (mut first, mut last) = (0, last_key);
    if let Some([start, end]) = range {
        first = fcurve_bezt_binarysearch_index(&fcu.bezt, start).0;
        last = fcurve_bezt_binarysearch_index(&fcu.bezt, end).0;
        // If first and last index are the same, no keyframes were found in the range.
        if first == last {
            return None;
        }
        // The search gives where a key would be inserted, which can be past the end.
        first = first.min(last_key);
        last = last.saturating_sub(1).min(last_key);
    }
    if selected_only {
        let keys = fcu.bezt.get(first..=last)?;
        let from = keys.iter().position(bezt_issel_any)?;
        let to = keys.iter().rposition(bezt_issel_any)?;
        (first, last) = (first + from, first + to);
    }
    Some((first, last))
}

/// `calculate_bezt_bounds_x`.
fn bezt_bounds_x(keys: &[BezTriple], include_handles: bool) -> Option<[f32; 2]> {
    let mut r = [keys.first()?.vec[1][0], keys.last()?.vec[1][0]];
    if include_handles {
        // All handles, because they might extend beyond their neighbouring keys.
        for b in keys {
            r[0] = r[0].min(b.vec[0][0]).min(b.vec[1][0]);
            r[1] = r[1].max(b.vec[1][0]).max(b.vec[2][0]);
        }
    }
    Some(r)
}

/// `BKE_fcurve_calc_bounds`: the box around the keys (or samples).
#[must_use]
pub fn fcurve_calc_bounds(
    fcu: &FCurve,
    selected_only: bool,
    include_handles: bool,
    range: Option<[f32; 2]>,
) -> Option<rctf> {
    if fcu.bezt.is_empty() {
        return calculate_fpt_bounds(&fcu.fpt, range);
    }
    let (first, last) = bounding_bezt_indices(fcu, selected_only, range)?;
    let keys = fcu.bezt.get(first..=last)?;
    let [xmin, xmax] = bezt_bounds_x(keys, include_handles)?;
    let y = keys.first()?.vec[1][1];
    let (mut ymin, mut ymax) = (y, y);
    for b in keys.iter().filter(|b| !selected_only || bezt_issel_any(b)) {
        ymin = min_ff(ymin, b.vec[1][1]);
        ymax = max_ff(ymax, b.vec[1][1]);
        if include_handles {
            ymin = ymin.min(b.vec[0][1]).min(b.vec[2][1]);
            ymax = ymax.max(b.vec[0][1]).max(b.vec[2][1]);
        }
    }
    Some(rctf { xmin, xmax, ymin, ymax })
}

fn calculate_fpt_bounds(fpt: &[FPoint], range: Option<[f32; 2]>) -> Option<rctf> {
    let last = fpt.len().checked_sub(1)?;
    let (mut start, mut end) = (0, last);
    if let Some([from, to]) = range {
        // The index can be calculated because there is a sample on every full frame.
        let start_f = from - fpt.first()?.vec[0];
        let end_f = start_f + to - from;
        if start_f > last as f32 || end_f < 0.0 {
            return None;
        }
        // The range might be partially covering the samples.
        start = (start_f.max(0.0) as usize).min(last);
        end = (end_f.max(0.0) as usize).min(last);
    }
    let points = fpt.get(start..=end)?;
    let ymin = points.iter().fold(f32::INFINITY, |m, p| min_ff(m, p.vec[1]));
    let ymax = points.iter().fold(f32::NEG_INFINITY, |m, p| max_ff(m, p.vec[1]));
    let r = rctf { xmin: points.first()?.vec[0], xmax: points.last()?.vec[0], ymin, ymax };
    (r.xmin <= r.xmax && r.ymin <= r.ymax).then_some(r)
}

/// `BKE_fcurve_calc_range`: the first and last frame with a key (or sample).
#[must_use]
pub fn fcurve_calc_range(fcu: &FCurve, selected_only: bool) -> Option<[f32; 2]> {
    if fcu.bezt.is_empty() {
        return Some([fcu.fpt.first()?.vec[0], fcu.fpt.last()?.vec[0]]);
    }
    let (first, last) = bounding_bezt_indices(fcu, selected_only, None)?;
    bezt_bounds_x(fcu.bezt.get(first..=last)?, false)
}

/// `BKE_fcurves_calc_keyed_frames_ex`: the frames that have keys, rounded to multiples of
/// `interval`, in order.
#[must_use]
pub fn fcurves_calc_keyed_frames_ex(fcurves: &[&FCurve], interval: f32) -> Vec<f32> {
    let interval = f64::from(max_ff(interval, 1e-3));
    let mut frames: Vec<i32> =
        fcurves.iter().flat_map(|f| &f.bezt).map(|b| (f64::from(b.vec[1][0]) / interval).round() as i32).collect();
    frames.sort_unstable();
    frames.dedup();
    frames.into_iter().map(|f| (f64::from(f) * interval) as f32).collect()
}

/// `BKE_fcurves_calc_keyed_frames`.
#[must_use]
pub fn fcurves_calc_keyed_frames(fcurves: &[&FCurve]) -> Vec<f32> {
    fcurves_calc_keyed_frames_ex(fcurves, 1.0)
}

/// `BKE_fcurve_active_keyframe_set`, by index.
pub fn fcurve_active_keyframe_set(fcu: &mut FCurve, active: Option<usize>) {
    fcu.active_keyframe_index = active
        .filter(|&i| i < fcu.bezt.len())
        .and_then(|i| i32::try_from(i).ok())
        .unwrap_or(FCURVE_ACTIVE_KEYFRAME_NONE);
}

/// `BKE_fcurve_active_keyframe_index`: only a selected key can be the active one.
#[must_use]
pub fn fcurve_active_keyframe_index(fcu: &FCurve) -> Option<usize> {
    let i = usize::try_from(fcu.active_keyframe_index).ok()?;
    fcu.bezt.get(i).is_some_and(bezt_issel_any).then_some(i)
}

/// `BKE_fcurve_keyframe_move_time_with_handles`.
pub fn keyframe_move_time_with_handles(keyframe: &mut BezTriple, new_time: f32) {
    let delta = new_time - keyframe.vec[1][0];
    keyframe.vec[0][0] += delta;
    keyframe.vec[1][0] = new_time;
    keyframe.vec[2][0] += delta;
}

/// `BKE_fcurve_keyframe_move_value_with_handles`.
pub fn keyframe_move_value_with_handles(keyframe: &mut BezTriple, new_value: f32) {
    let delta = new_value - keyframe.vec[1][1];
    keyframe.vec[0][1] += delta;
    keyframe.vec[1][1] = new_value;
    keyframe.vec[2][1] += delta;
}

// Status checks.

/// `BKE_fcurve_are_keyframes_usable`: keys are there to be changed and show in the result.
#[must_use]
pub fn fcurve_are_keyframes_usable(fcu: &FCurve) -> bool {
    // Samples are mutually exclusive of keyframes.
    if !fcu.fpt.is_empty() {
        return false;
    }
    // If it has modifiers, none of these should "drastically" alter the curve.
    fcu.modifiers.iter().filter(|m| m.flag & (FMODIFIER_FLAG_DISABLED | FMODIFIER_FLAG_MUTED) == 0).all(|m| {
        match &m.data {
            // Clearly harmless.
            FModifierData::Cycles(_) | FModifierData::Stepped(_) | FModifierData::Noise(_) => true,
            // Sometimes harmful, depending on whether they're "additive" or not.
            FModifierData::Generator(d) => d.flag & FCM_GENERATOR_ADDITIVE != 0,
            FModifierData::FnGenerator(d) => d.flag & FCM_GENERATOR_ADDITIVE != 0,
            _ => false,
        }
    })
}

/// `BKE_fcurve_has_selected_control_points`.
#[must_use]
pub fn fcurve_has_selected_control_points(fcu: &FCurve) -> bool {
    fcu.bezt.iter().any(|b| b.f2 & BEZT_FLAG_SELECT != 0)
}

/// `BKE_fcurve_deselect_all_keys`.
pub fn fcurve_deselect_all_keys(fcu: &mut FCurve) {
    fcu.bezt.iter_mut().for_each(bezt_desel_all);
}

/// `BKE_fcurve_is_keyframable`. `group_protected`: its group is locked (the caller knows it).
#[must_use]
pub fn fcurve_is_keyframable(fcu: &FCurve, group_protected: bool) -> bool {
    fcurve_are_keyframes_usable(fcu) && !fcu.flag(FCURVE_PROTECTED) && !group_protected
}

// Samples.

/// `fcurve_store_samples` with `fcurve_samplingcb_evalcurve`: replaces the keys by the curve's
/// values on the frames `start` to `end`.
pub fn fcurve_store_samples(fcu: &mut FCurve, start: i32, end: i32) {
    if start > end {
        return;
    }
    let fpt = (start..=end)
        .map(|f| FPoint { vec: [f as f32, evaluate_fcurve(fcu, f as f32)], ..bytemuck::Zeroable::zeroed() })
        .collect();
    fcu.bezt = Vec::new();
    fcu.fpt = fpt;
}

/// `fcurve_samples_to_keyframes`: the samples on the frames from `start` to before `end` as keys
/// with linear interpolation. Frames without a sample get the nearest one.
pub fn fcurve_samples_to_keyframes(fcu: &mut FCurve, start: i32, end: i32) {
    if start > end || fcu.fpt.is_empty() {
        return;
    }
    let key = |x: f32, y: f32| {
        let mut b: BezTriple = bytemuck::Zeroable::zeroed();
        (b.f1, b.f2, b.f3) = (BEZT_FLAG_SELECT, BEZT_FLAG_SELECT, BEZT_FLAG_SELECT);
        // Baked points always use linear interpolation.
        b.ipo = BEZT_IPO_LIN;
        (b.h1, b.h2) = (HD_AUTO_ANIM, HD_AUTO_ANIM);
        b.vec[1] = [x, y, 0.0];
        b
    };
    let mut want = usize::try_from(end - start).unwrap_or(0);
    let mut bezt = Vec::with_capacity(want);
    let mut samples = fcu.fpt.iter().skip_while(|p| p.vec[0] < start as f32).peekable();
    let mut cur_pos = start;
    // Flat points before the first sample.
    if let Some(p) = samples.peek() {
        while want > 0 && p.vec[0] > start as f32 && bezt.len() < want {
            // The original compares with the start, not the current frame: a later first sample
            // fills the whole range.
            bezt.push(key(cur_pos as f32, p.vec[1]));
            cur_pos += 1;
        }
    }
    want -= bezt.len();
    let mut last = fcu.fpt.last().map_or(0.0, |p| p.vec[1]);
    for p in samples.take(want) {
        bezt.push(key(p.vec[0], p.vec[1]));
        last = p.vec[1];
        cur_pos += 1;
    }
    // Flat points after the last one.
    let total = usize::try_from(end - start).unwrap_or(0);
    while bezt.len() < total {
        bezt.push(key(cur_pos as f32, last));
        cur_pos += 1;
    }
    fcu.bezt = bezt;
    fcu.fpt = Vec::new();
    // Not strictly needed since we use linear interpolation, but better be consistent here.
    fcurve_handles_recalc(fcu);
}

// Handles and order.

/// `eFCU_Cycle_Type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CycleType {
    None,
    /// The cycle repeats identically.
    Perfect,
    /// The cycle repeats with offset values.
    Offset,
}

/// `BKE_fcurve_get_cycle_type`: whether a plain Cycles modifier repeats the curve for ever.
#[must_use]
pub fn fcurve_get_cycle_type(fcu: &FCurve) -> CycleType {
    let Some(fcm) = fcu.modifiers.first() else { return CycleType::None };
    let FModifierData::Cycles(data) = &fcm.data else { return CycleType::None };
    let off =
        FMODIFIER_FLAG_DISABLED | FMODIFIER_FLAG_MUTED | FMODIFIER_FLAG_RANGERESTRICT | FMODIFIER_FLAG_USEINFLUENCE;
    if fcm.flag & off != 0 || data.after_cycles != 0 || data.before_cycles != 0 {
        return CycleType::None;
    }
    match (data.before_mode, data.after_mode) {
        (FCM_EXTRAPOLATE_CYCLIC, FCM_EXTRAPOLATE_CYCLIC) => CycleType::Perfect,
        (
            FCM_EXTRAPOLATE_CYCLIC | FCM_EXTRAPOLATE_CYCLIC_OFFSET,
            FCM_EXTRAPOLATE_CYCLIC | FCM_EXTRAPOLATE_CYCLIC_OFFSET,
        ) => CycleType::Offset,
        _ => CycleType::None,
    }
}

/// `BKE_fcurve_is_cyclic`.
#[must_use]
pub fn fcurve_is_cyclic(fcu: &FCurve) -> bool {
    fcurve_get_cycle_type(fcu) != CycleType::None
}

/// The keys from which the handles of a curve are calculated in parallel.
const PARALLEL_HANDLES: usize = 4096;

/// `BKE_fcurve_handles_recalc_ex`.
pub fn fcurve_handles_recalc_ex(fcu: &mut FCurve, handle_sel_flag: u8) {
    let is_cyclic = fcurve_is_cyclic(fcu);
    let FCurve { bezt, extend, auto_smoothing, .. } = fcu;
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

    let constant = *extend == FCURVE_EXTRAPOLATE_CONSTANT;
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

        nurb_handle_calc_ex(b, prev, next, handle_sel_flag, true, false, *auto_smoothing);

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
    if *auto_smoothing != FCURVE_SMOOTH_NONE {
        nurb_handle_smooth_fcurve(bezt, cycle);
    }
}

/// `BKE_fcurve_handles_recalc`: the handles that follow from the keys, after any change to them.
pub fn fcurve_handles_recalc(fcu: &mut FCurve) {
    fcurve_handles_recalc_ex(fcu, BEZT_FLAG_SELECT);
}

/// `BKE_fcurve_update_handle_flag_from_opposite`: after one handle's type was set, gives the other
/// one a type that goes with it. Both the same always goes; vector goes with aligned and free;
/// aligned with free doesn't.
pub fn fcurve_update_handle_flag_from_opposite(key: &mut BezTriple, source_is_left: bool) {
    let (source, target) = if source_is_left { (key.h1, &mut key.h2) } else { (key.h2, &mut key.h1) };
    match source {
        HD_AUTO | HD_AUTO_ANIM | HD_ALIGN_DOUBLESIDE => *target = source,
        HD_ALIGN if *target != HD_VECT => *target = source,
        HD_VECT if !matches!(*target, HD_VECT | HD_ALIGN) => *target = HD_FREE,
        HD_FREE if *target != HD_VECT => *target = HD_FREE,
        _ => {}
    }
}

/// `testhandles_fcurve`: after a move of some keys or handles, makes the handle types fit and
/// recalculates them.
pub fn testhandles_fcurve(fcu: &mut FCurve, sel_flag: u8, use_handle: bool) {
    let mode = if use_handle { HandleTest::Each } else { HandleTest::KnotOnly };
    for b in &mut fcu.bezt {
        nurb_bezt_handle_test(b, sel_flag, mode, false);
    }
    fcurve_handles_recalc_ex(fcu, sel_flag);
}

/// `sort_time_fcurve`: puts the keys in the order of their times (equal ones stay in order) and
/// the handles on their sides.
pub fn sort_time_fcurve(fcu: &mut FCurve) {
    if test_time_fcurve(fcu) {
        // The original swaps neighbours until nothing moves, and the active key along with them.
        let active = usize::try_from(fcu.active_keyframe_index).ok().filter(|&i| i < fcu.bezt.len());
        let mut order: Vec<usize> = (0..fcu.bezt.len()).collect();
        // Plus zero: both zeros are the same time.
        let time = |i: usize| fcu.bezt.get(i).map_or(0.0, |b| b.vec[1][0] + 0.0);
        order.sort_by(|&a, &b| time(a).total_cmp(&time(b)));
        if let Some(to) = active.and_then(|a| order.iter().position(|&i| i == a)) {
            fcu.active_keyframe_index = i32::try_from(to).unwrap_or(FCURVE_ACTIVE_KEYFRAME_NONE);
        }
        fcu.bezt = order.iter().filter_map(|&i| fcu.bezt.get(i).copied()).collect();
    }
    for b in &mut fcu.bezt {
        let x = b.vec[1][0];
        if b.vec[0][0] > x && b.vec[2][0] < x {
            // Swap handles if they have switched sides for some reason.
            let ([ax, ay, _], [bx, by, _]) = (b.vec[0], b.vec[2]);
            (b.vec[0][0], b.vec[0][1]) = (bx, by);
            (b.vec[2][0], b.vec[2][1]) = (ax, ay);
        } else {
            if b.vec[0][0] > x {
                b.vec[0][0] = x;
            }
            if b.vec[2][0] < x {
                b.vec[2][0] = x;
            }
        }
    }
}

/// `test_time_fcurve`: whether any key (or sample) is after the next one.
#[must_use]
pub fn test_time_fcurve(fcu: &FCurve) -> bool {
    if fcu.bezt.is_empty() {
        fcu.fpt.windows(2).any(|w| matches!(w, [a, b] if a.vec[0] > b.vec[0]))
    } else {
        fcu.bezt.windows(2).any(|w| matches!(w, [a, b] if a.vec[1][0] > b.vec[1][0]))
    }
}

// Bézier calculations.

/// `BKE_fcurve_correct_bezpart`: shortens the handles `v2` and `v3` of the piece from `v1` to `v4`
/// that reach over the other end, so that it never goes back in time.
pub fn fcurve_correct_bezpart(v1: [f32; 2], v2: &mut [f32; 2], v3: &mut [f32; 2], v4: [f32; 2]) {
    // Handle deltas.
    let h1 = [v1[0] - v2[0], v1[1] - v2[1]];
    let h2 = [v4[0] - v3[0], v4[1] - v3[1]];
    // The time between the keys, and the lengths of the handles in time.
    let len = v4[0] - v1[0];
    let len1 = h1[0].abs();
    let len2 = h2[0].abs();
    // If the handles have no length, no need to do any corrections.
    if len1 + len2 == 0.0 {
        return;
    }
    if len1 > len {
        let fac = len / len1;
        *v2 = [v1[0] - fac * h1[0], v1[1] - fac * h1[1]];
    }
    if len2 > len {
        let fac = len / len2;
        *v3 = [v4[0] - fac * h2[0], v4[1] - fac * h2[1]];
    }
}

/// `solve_cubic`: the first root of `c0 + c1 x + c2 x² + c3 x³` in the range 0 to 1 (a little more
/// is allowed). The original collects all roots and uses the first.
fn solve_cubic(c0: f64, c1: f64, c2: f64, c3: f64) -> Option<f32> {
    let in_range = |x: f64| {
        let x = x as f32;
        (x >= -1.0e-10 && x <= 1.000_001).then_some(x)
    };
    if c3 != 0.0 {
        let mut a = c2 / c3;
        let b = c1 / c3;
        let c = c0 / c3;
        a /= 3.0;
        let p = b / 3.0 - a * a;
        let q = (2.0 * a * a * a - a * b + c) / 2.0;
        let d = q * q + p * p * p;

        if d > 0.0 {
            let t = d.sqrt();
            return in_range(sqrt3d(-q + t) + sqrt3d(-q - t) - a);
        }
        if d == 0.0 {
            let t = sqrt3d(-q);
            return in_range(2.0 * t - a).or_else(|| in_range(-t - a));
        }
        let phi = (-q / (-(p * p * p)).sqrt()).acos();
        let t = (-p).sqrt();
        let p = (phi / 3.0).cos();
        let q = (3.0 - 3.0 * p * p).sqrt();
        return in_range(2.0 * t * p - a).or_else(|| in_range(-t * (p + q) - a)).or_else(|| in_range(-t * (p - q) - a));
    }
    let (a, b, c) = (c2, c1, c0);
    if a != 0.0 {
        // Discriminant.
        let p = b * b - 4.0 * a * c;
        if p > 0.0 {
            let p = p.sqrt();
            return in_range((-b - p) / (2.0 * a)).or_else(|| in_range((-b + p) / (2.0 * a)));
        }
        if p == 0.0 {
            return in_range(-b / (2.0 * a));
        }
        return None;
    }
    if b != 0.0 {
        return in_range(-c / b);
    }
    (c == 0.0).then_some(0.0)
}

/// `findzero`: where on a Bézier piece (0 to 1) it is at `x`.
fn findzero(x: f32, q0: f32, q1: f32, q2: f32, q3: f32) -> Option<f32> {
    let c0 = f64::from(q0 - x);
    let c1 = f64::from(3.0 * (q1 - q0));
    let c2 = f64::from(3.0 * (q0 - 2.0 * q1 + q2));
    let c3 = f64::from(q3 - q0 + 3.0 * (q1 - q2));
    solve_cubic(c0, c1, c2, c3)
}

/// `berekeny`: the Bézier piece at `t`.
fn berekeny(f1: f32, f2: f32, f3: f32, f4: f32, t: f32) -> f32 {
    let c0 = f1;
    let c1 = 3.0 * (f2 - f1);
    let c2 = 3.0 * (f1 - 2.0 * f2 + f3);
    let c3 = f4 - f1 + 3.0 * (f2 - f3);
    c0 + t * c1 + t * t * c2 + t * t * t * c3
}

/// `BKE_fcurve_bezt_subdivide_handles`: gives a new key between two others handles that keep the
/// shape of the curve there. The result is how far the key is from the curve, or nothing when the
/// curve can't be split there.
pub fn fcurve_bezt_subdivide_handles(bezt: &mut BezTriple, prev: &mut BezTriple, next: &mut BezTriple) -> Option<f32> {
    let xy = |p: [f32; 3]| [p[0], p[1]];
    let set = |p: &mut [f32; 3], v: [f32; 2]| (p[0], p[1]) = (v[0], v[1]);
    let (prev_co, next_co, new_co) = (xy(prev.vec[1]), xy(next.vec[1]), xy(bezt.vec[1]));
    if new_co[0] <= prev_co[0] || new_co[0] >= next_co[0] {
        return None;
    }

    // Apply evaluation-time limits and compute the effective curve.
    let (mut prev_right, mut next_left) = (xy(prev.vec[2]), xy(next.vec[0]));
    fcurve_correct_bezpart(prev_co, &mut prev_right, &mut next_left, next_co);
    set(&mut prev.vec[2], prev_right);
    set(&mut next.vec[0], next_left);
    let t = findzero(new_co[0], prev_co[0], prev_right[0], next_left[0], next_co[0])?;
    if t <= 0.0 || t >= 1.0 {
        return None;
    }

    // De Casteljau's split, in three steps.
    let mix = |a: [f32; 2], b: [f32; 2]| {
        let s = 1.0 - t;
        [s * a[0] + t * b[0], s * a[1] + t * b[1]]
    };
    let split1 = [mix(prev_co, prev_right), mix(prev_right, next_left), mix(next_left, next_co)];
    let split2 = [mix(split1[0], split1[1]), mix(split1[1], split1[2])];
    let split3 = mix(split2[0], split2[1]);

    set(&mut prev.vec[2], split1[0]);
    set(&mut next.vec[0], split1[2]);

    let diff = [new_co[0] - split3[0], new_co[1] - split3[1]];
    set(&mut bezt.vec[0], [split2[0][0] + diff[0], split2[0][1] + diff[1]]);
    set(&mut bezt.vec[2], [split2[1][0] + diff[0], split2[1][1] + diff[1]]);
    Some(diff[1])
}

// Deleting and merging keys.

/// `BKE_fcurve_delete_key`.
pub fn fcurve_delete_key(fcu: &mut FCurve, index: usize) {
    if index < fcu.bezt.len() {
        fcu.bezt.remove(index);
    }
}

/// `BKE_fcurve_delete_keys`: the keys from the first index to before the second.
pub fn fcurve_delete_keys(fcu: &mut FCurve, range: std::ops::Range<usize>) {
    let end = range.end.min(fcu.bezt.len());
    if range.start < end {
        fcu.bezt.drain(range.start..end);
    }
}

/// `BKE_fcurve_delete_keys_selected`: whether there were any.
pub fn fcurve_delete_keys_selected(fcu: &mut FCurve) -> bool {
    let n = fcu.bezt.len();
    let selected = |b: &BezTriple| b.f2 & BEZT_FLAG_SELECT != 0;
    // The original compares the active index with where each key is when its turn comes, after
    // those before it are gone.
    let mut kept = 0;
    for b in &fcu.bezt {
        if selected(b) {
            if i32::try_from(kept).is_ok_and(|k| k == fcu.active_keyframe_index) {
                fcu.active_keyframe_index = FCURVE_ACTIVE_KEYFRAME_NONE;
            }
        } else {
            kept += 1;
        }
    }
    fcu.bezt.retain(|b| !selected(b));
    fcu.bezt.len() != n
}

/// `BKE_bezier_array_merge`: two lists of keys in one, the first list's where both have one.
#[must_use]
pub fn bezier_array_merge(a: &[BezTriple], b: &[BezTriple]) -> Vec<BezTriple> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut ia, mut ib) = (a.iter().peekable(), b.iter().peekable());
    loop {
        match (ia.peek(), ib.peek()) {
            (Some(ka), Some(kb)) => {
                let (ta, tb) = (ka.vec[1][0], kb.vec[1][0]);
                let same = compare_ff_relative(ta, tb, BEZT_BINARYSEARCH_THRESH, 32);
                if same || ta < tb {
                    out.extend(ia.next());
                } else {
                    out.extend(ib.next());
                }
                if same {
                    ib.next();
                }
            }
            (Some(_), None) => out.extend(ia.next()),
            (None, Some(_)) => out.extend(ib.next()),
            (None, None) => return out,
        }
    }
}

/// `BKE_fcurve_merge_duplicate_keys`: after keys were moved onto others. The selected ones stay;
/// of several selected on one frame the last, with the average of their values.
pub fn fcurve_merge_duplicate_keys(fcu: &mut FCurve, sel_flag: u8, use_handle: bool) {
    /// `tRetainedKeyframe`.
    struct Retained {
        frame: f32,
        val: f32,
        tot_count: usize,
        del_count: usize,
    }
    let can_average = !fcu.flag(FCURVE_INT_VALUES | FCURVE_DISCRETE_VALUES);

    // 1) Gather the frames with selected keys, and the sums of their values.
    let mut retained: Vec<Retained> = Vec::new();
    for b in fcu.bezt.iter().filter(|b| bezt_issel_any(b)) {
        let [frame, val, _] = b.vec[1];
        let found = retained
            .iter_mut()
            .rev()
            // Stop early at keys before this one.
            .map_while(|rk| {
                let same = is_eqt(rk.frame, frame, BEZT_BINARYSEARCH_THRESH);
                (same || rk.frame >= frame).then_some((same, rk))
            })
            .find_map(|(same, rk)| same.then_some(rk));
        match found {
            Some(rk) => {
                rk.val += val;
                rk.tot_count += 1;
            }
            None => retained.push(Retained { frame, val, tot_count: 1, del_count: 0 }),
        }
    }
    if retained.is_empty() {
        return;
    }
    for rk in &mut retained {
        rk.val /= rk.tot_count as f32;
    }

    // 2) Delete all keys on these frames, but for the last selected one of each.
    let mut keep = vec![true; fcu.bezt.len()];
    for (b, keep) in fcu.bezt.iter_mut().zip(&mut keep).rev() {
        let Some(rk) = retained.iter_mut().rev().find(|rk| is_eqt(b.vec[1][0], rk.frame, BEZT_BINARYSEARCH_THRESH))
        else {
            continue;
        };
        if bezt_issel_any(b) {
            if rk.del_count + 1 == rk.tot_count {
                if can_average {
                    b.vec[1][1] = rk.val;
                }
            } else {
                *keep = false;
            }
            rk.del_count += 1;
        } else {
            *keep = false;
        }
    }
    let mut keep = keep.into_iter();
    fcu.bezt.retain(|_| keep.next().unwrap_or(true));

    // 3) Recalculate handles.
    testhandles_fcurve(fcu, sel_flag, use_handle);
}

/// `BKE_fcurve_deduplicate_keys`: one key per frame, the last one, for sorted keys. Handles are to
/// be recalculated after it.
pub fn fcurve_deduplicate_keys(fcu: &mut FCurve) {
    let mut out: Vec<BezTriple> = Vec::with_capacity(fcu.bezt.len());
    for b in &fcu.bezt {
        if let Some(prev) = out.last_mut()
            && b.vec[1][0] - prev.vec[1][0] <= BEZT_BINARYSEARCH_THRESH
        {
            let (x, prev_x) = (b.vec[1][0], prev.vec[1][0]);
            *prev = *b;
            // On a whole frame is more desirable than being ever so slightly off. Others keep the
            // old time, as anchor for the keys after them; else it would keep moving forward and
            // merge more keys than desired.
            if x.floor() != x {
                keyframe_move_time_with_handles(prev, prev_x);
            }
            continue;
        }
        out.push(*b);
    }
    fcu.bezt = out;
}

// Evaluation.

/// `fcurve_eval_keyframes_extrapolate`: the curve beyond its first or last key.
fn eval_keyframes_extrapolate(
    fcu: &FCurve,
    endpoint: &BezTriple,
    neighbor: Option<&BezTriple>,
    before: bool,
    evaltime: f32,
) -> f32 {
    let [end_x, end_y, _] = endpoint.vec[1];
    if endpoint.ipo == BEZT_IPO_CONST || fcu.extend == FCURVE_EXTRAPOLATE_CONSTANT || fcu.flag(FCURVE_DISCRETE_VALUES) {
        return end_y;
    }
    // The slope: to the next key for linear interpolation, else that of the end's own handle.
    let dx = end_x - evaltime;
    let (run, rise) = if endpoint.ipo == BEZT_IPO_LIN {
        let Some(n) = neighbor else { return end_y };
        (n.vec[1][0] - end_x, n.vec[1][1] - end_y)
    } else {
        let handle = if before { endpoint.vec[0] } else { endpoint.vec[2] };
        (end_x - handle[0], end_y - handle[1])
    };
    if run == 0.0 {
        return end_y;
    }
    end_y - (rise / run) * dx
}

/// `fcurve_eval_keyframes_interpolate`: the curve between its first and last key.
fn eval_keyframes_interpolate(fcu: &FCurve, bezts: &[BezTriple], evaltime: f32) -> f32 {
    // The threshold here has the following constraints:
    // - 0.001 is too coarse: we get artifacts with 2cm driver movements at 1BU = 1m (see #40332).
    // - 0.00001 is too fine: weird errors, like selecting the wrong keyframe range (see #39207).
    let (a, exact) = fcurve_bezt_binarysearch_index_ex(bezts, evaltime, 0.0001);
    let Some(bezt) = bezts.get(a) else { return 0.0 };
    if exact {
        return bezt.vec[1][1];
    }
    // The key the time is before; the one before that starts the piece we're in.
    let prevbezt = a.checked_sub(1).and_then(|i| bezts.get(i)).unwrap_or(bezt);

    // In rare cases this is needed, see #39207 for examples.
    if (bezt.vec[1][0] - evaltime).abs() < 1.0e-8 {
        return bezt.vec[1][1];
    }
    if evaltime < prevbezt.vec[1][0] || bezt.vec[1][0] < evaltime {
        return 0.0;
    }

    let begin = prevbezt.vec[1][1];
    let change = bezt.vec[1][1] - prevbezt.vec[1][1];
    let duration = bezt.vec[1][0] - prevbezt.vec[1][0];
    let time = evaltime - prevbezt.vec[1][0];
    if prevbezt.ipo == BEZT_IPO_CONST || fcu.flag(FCURVE_DISCRETE_VALUES) || duration == 0.0 {
        return begin;
    }

    let (amplitude, period, back) = (prevbezt.amplitude, prevbezt.period, prevbezt.back);
    /// The three curves of an easing. Which one "automatic" means depends on the type.
    type Curves = (fn(f32, f32, f32, f32) -> f32, fn(f32, f32, f32, f32) -> f32, fn(f32, f32, f32, f32) -> f32);
    let ease = |(ease_in, ease_out, ease_in_out): Curves, auto: i8| {
        let easing = match prevbezt.easing {
            e @ (BEZT_IPO_EASE_IN | BEZT_IPO_EASE_OUT | BEZT_IPO_EASE_IN_OUT) => e,
            _ => auto,
        };
        match easing {
            BEZT_IPO_EASE_IN => ease_in(time, begin, change, duration),
            BEZT_IPO_EASE_OUT => ease_out(time, begin, change, duration),
            _ => ease_in_out(time, begin, change, duration),
        }
    };

    match prevbezt.ipo {
        BEZT_IPO_BEZ => {
            let xy = |p: [f32; 3]| [p[0], p[1]];
            let (v1, v4) = (xy(prevbezt.vec[1]), xy(bezt.vec[1]));
            let (mut v2, mut v3) = (xy(prevbezt.vec[2]), xy(bezt.vec[0]));
            let same = |a: [f32; 2], b: [f32; 2]| (a[1] - b[1]).abs() < f32::EPSILON;
            if same(v1, v4) && same(v2, v3) && same(v3, v4) {
                // If all the handles are flat/at the same values, the value is simply the shared
                // value (see #40372 -> F91346).
                return v1[1];
            }
            // Adjust handles so that they don't overlap (forming a loop).
            fcurve_correct_bezpart(v1, &mut v2, &mut v3, v4);
            match findzero(evaltime, v1[0], v2[0], v3[0], v4[0]) {
                Some(t) => berekeny(v1[1], v2[1], v3[1], v4[1], t),
                None => 0.0,
            }
        }
        BEZT_IPO_LIN => easing::linear_ease(time, begin, change, duration),
        BEZT_IPO_BACK => match prevbezt.easing {
            BEZT_IPO_EASE_IN => easing::back_ease_in(time, begin, change, duration, back),
            BEZT_IPO_EASE_IN_OUT => easing::back_ease_in_out(time, begin, change, duration, back),
            _ => easing::back_ease_out(time, begin, change, duration, back),
        },
        BEZT_IPO_ELASTIC => match prevbezt.easing {
            BEZT_IPO_EASE_IN => easing::elastic_ease_in(time, begin, change, duration, amplitude, period),
            BEZT_IPO_EASE_IN_OUT => easing::elastic_ease_in_out(time, begin, change, duration, amplitude, period),
            _ => easing::elastic_ease_out(time, begin, change, duration, amplitude, period),
        },
        BEZT_IPO_BOUNCE => {
            ease((easing::bounce_ease_in, easing::bounce_ease_out, easing::bounce_ease_in_out), BEZT_IPO_EASE_OUT)
        }
        BEZT_IPO_CIRC => {
            ease((easing::circ_ease_in, easing::circ_ease_out, easing::circ_ease_in_out), BEZT_IPO_EASE_IN)
        }
        BEZT_IPO_CUBIC => {
            ease((easing::cubic_ease_in, easing::cubic_ease_out, easing::cubic_ease_in_out), BEZT_IPO_EASE_IN)
        }
        BEZT_IPO_EXPO => {
            ease((easing::expo_ease_in, easing::expo_ease_out, easing::expo_ease_in_out), BEZT_IPO_EASE_IN)
        }
        BEZT_IPO_QUAD => {
            ease((easing::quad_ease_in, easing::quad_ease_out, easing::quad_ease_in_out), BEZT_IPO_EASE_IN)
        }
        BEZT_IPO_QUART => {
            ease((easing::quart_ease_in, easing::quart_ease_out, easing::quart_ease_in_out), BEZT_IPO_EASE_IN)
        }
        BEZT_IPO_QUINT => {
            ease((easing::quint_ease_in, easing::quint_ease_out, easing::quint_ease_in_out), BEZT_IPO_EASE_IN)
        }
        BEZT_IPO_SINE => {
            ease((easing::sine_ease_in, easing::sine_ease_out, easing::sine_ease_in_out), BEZT_IPO_EASE_IN)
        }
        _ => begin,
    }
}

/// `fcurve_eval_keyframes`.
fn eval_keyframes(fcu: &FCurve, bezts: &[BezTriple], evaltime: f32) -> f32 {
    let (Some(first), Some(last)) = (bezts.first(), bezts.last()) else { return 0.0 };
    if evaltime <= first.vec[1][0] {
        return eval_keyframes_extrapolate(fcu, first, bezts.get(1), true, evaltime);
    }
    if last.vec[1][0] <= evaltime {
        let neighbor = bezts.len().checked_sub(2).and_then(|i| bezts.get(i));
        return eval_keyframes_extrapolate(fcu, last, neighbor, false, evaltime);
    }
    eval_keyframes_interpolate(fcu, bezts, evaltime)
}

/// `fcurve_eval_samples`.
fn eval_samples(fpts: &[FPoint], evaltime: f32) -> f32 {
    let (Some(first), Some(last)) = (fpts.first(), fpts.last()) else { return 0.0 };
    if first.vec[0] >= evaltime {
        return first.vec[1];
    }
    if last.vec[0] <= evaltime {
        return last.vec[1];
    }
    // The one on the right frame (the samples are one frame apart).
    let t = (evaltime - evaltime.floor()).abs();
    let i = usize::try_from(evaltime as i32 - first.vec[0] as i32).unwrap_or(0);
    let at = |i: usize| fpts.get(i).map_or(last.vec[1], |p| p.vec[1]);
    if t != 0.0 && t < 1.0 { interpf(at(i), at(i + 1), 1.0 - t) } else { at(i) }
}

/// `evaluate_fcurve_ex`: `cvalue` is the value of a curve without any points.
fn evaluate_fcurve_ex(fcu: &FCurve, evaltime: f32, mut cvalue: f32) -> f32 {
    let mut storage = StackStorage::default();
    // The time the modifiers want the curve to be read at.
    let devaltime = if fcu.modifiers.is_empty() {
        evaltime
    } else {
        evaluate_time_fmodifiers(&mut storage, &fcu.modifiers, Some(fcu), evaltime)
    };

    if !fcu.bezt.is_empty() {
        cvalue = eval_keyframes(fcu, &fcu.bezt, devaltime);
    } else if !fcu.fpt.is_empty() {
        cvalue = eval_samples(&fcu.fpt, devaltime);
    }

    if !fcu.modifiers.is_empty() {
        cvalue = evaluate_value_fmodifiers(&storage, &fcu.modifiers, fcu, cvalue, devaltime);
    }

    // Whole numbers only: here, so that the curve can be sampled correctly.
    if fcu.flag(FCURVE_INT_VALUES) {
        cvalue = (cvalue + 0.5).floor();
    }
    cvalue
}

/// `evaluate_fcurve`: the curve at a time. Its driver, if any, is not looked at
/// (`evaluate_fcurve_only_curve`).
#[must_use]
pub fn evaluate_fcurve(fcu: &FCurve, evaltime: f32) -> f32 {
    evaluate_fcurve_ex(fcu, evaltime, 0.0)
}

/// `evaluate_fcurve_unmodified`: the curve without its modifiers.
#[must_use]
pub fn evaluate_fcurve_unmodified(fcu: &FCurve, evaltime: f32) -> f32 {
    if fcu.bezt.is_empty() { eval_samples(&fcu.fpt, evaltime) } else { eval_keyframes(fcu, &fcu.bezt, evaltime) }
}

/// `evaluate_fcurve_driver`: the curve at its driver's value.
pub fn evaluate_fcurve_driver(fcu: &FCurve, driver: &ChannelDriver, context: &DriverContext<'_>) -> f32 {
    let evaltime = evaluate_driver(driver, context);
    // Only do a default 1-1 mapping if it's unlikely that anything else will set a value. Modifiers
    // out of their range shouldn't contribute to the curve here, so neither should the driver
    // (#36950).
    let do_linear = fcu.totvert() == 0 && fcu.modifiers.iter().all(|m| m.applies_at(evaltime));
    evaluate_fcurve_ex(fcu, evaltime, if do_linear { evaltime } else { 0.0 })
}

/// `BKE_fcurve_is_empty`: nothing in it that could give a value.
#[must_use]
pub fn fcurve_is_empty(fcu: &FCurve) -> bool {
    fcu.totvert() == 0
        && fcu.driver.is_none()
        && !list_has_suitable_fmodifier(&fcu.modifiers, None, Some(ActType::GenerateCurve))
}

/// `calculate_fcurve`: the value for the animation system: 0 for an empty curve, else the curve at
/// this time or at its driver's value.
pub fn calculate_fcurve(fcu: &FCurve, context: &DriverContext<'_>) -> f32 {
    if fcurve_is_empty(fcu) {
        return 0.0;
    }
    match &fcu.driver {
        Some(driver) => evaluate_fcurve_driver(fcu, driver, context),
        None => evaluate_fcurve(fcu, context.eval_time),
    }
}

// Reading.

/// `BKE_fcurve_blend_read_data`: an F-Curve of the file. `group` finds the index of its group.
#[must_use]
pub fn fcurve_read(r: &IdReader<'_>, f: &dna::FCurve, group: impl FnOnce(Ptr) -> Option<usize>) -> FCurve {
    FCurve {
        grp: if f.grp.is_null() { None } else { group(f.grp) },
        driver: ChannelDriver::read(r, f.driver).map(Box::new),
        modifiers: fmodifiers_read(r, f.modifiers),
        bezt: if f.bezt.is_null() { Vec::new() } else { r.structs(f.bezt, f.totvert) },
        fpt: if f.fpt.is_null() { Vec::new() } else { r.structs(f.fpt, f.totvert) },
        active_keyframe_index: f.active_keyframe_index,
        // Curves that could not be evaluated are given another chance (#32155).
        flag: f.flag & !FCURVE_DISABLED,
        extend: f.extend,
        auto_smoothing: f.auto_smoothing,
        array_index: f.array_index,
        rna_path: r.string(f.rna_path_ptr),
        color_mode: f.color_mode,
        color: f.color,
        prev_norm_factor: f.prev_norm_factor,
        prev_offset: f.prev_offset,
    }
}

/// `BKE_fcurve_blend_read_data_listbase`.
#[must_use]
pub fn fcurves_read(r: &IdReader<'_>, list: dna::ListBase) -> Vec<FCurve> {
    r.list::<dna::FCurve>(list).iter().map(|(_, f)| fcurve_read(r, f, |_| None)).collect()
}
