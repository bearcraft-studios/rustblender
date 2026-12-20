// SPDX-FileCopyrightText: 2009 Blender Authors, Joshua Leung. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/anim_sys.cc (v5.3.1): the evaluation of the NLA
// (`animsys_calculate_nla` and what it uses) and the remapping of values for keys on a strip
// (`BKE_animsys_nla_remap_keyframe_values`).

//! The NLA evaluated: every track's strip at this time, blended on top of the tracks below.
//!
//! The values at one point of the stack are a [`Snapshot`]: plain arrays over all elements of all
//! animated properties (the original has an allocation per property), so that blending a track is
//! a loop over numbers. Which properties there are is found once ([`NlaChannels`]) and kept.

use crate::action::{Actions, SlotHandle};
use crate::anim_data::AnimData;
use crate::anim_enums::*;
use crate::anim_sys::{AnimatedData, MixMode, PropId, evaluate_curves, write_to_prop};
use crate::fcurve::{FCurve, evaluate_fcurve, fcurve_is_empty};
use crate::fmodifier::{FModifier, StackStorage, evaluate_time_fmodifiers, evaluate_value_fmodifiers};
use crate::nla::{NlaStrip, TimeConvert, clip_length_ensure_nonzero, is_eqf, nlatrack_is_enabled, strip_at};
use blenlib::math_rotation::{Quat, conjugate_qt, mul_qt, normalize_qt, pow_qt};
use dna::Ptr;
use rustc_hash::FxHashMap;
use std::borrow::Cow;
use std::ops::Range;

/// `NlaEvalChannel`: an animated property, and where its elements are in the arrays.
#[derive(Debug, Clone, Copy)]
struct Channel {
    prop: PropId,
    start: usize,
    length: usize,
    mix_mode: MixMode,
}

impl Channel {
    fn range(self) -> Range<usize> {
        self.start..self.start + self.length
    }
}

/// An F-Curve that has a channel, and its element in the arrays.
#[derive(Debug, Clone, Copy)]
struct BoundCurve {
    fcurve: u32,
    channel: u32,
    element: u32,
}

/// `NlaEvalData`, the part that stays the same from frame to frame.
#[derive(Default)]
pub struct NlaChannels {
    list: Vec<Channel>,
    by_prop: FxHashMap<PropId, usize>,
    /// The elements' defaults (`base_snapshot`).
    defaults: Vec<f32>,
    bound: FxHashMap<(Ptr, SlotHandle), Vec<BoundCurve>>,
    /// The elements something animates, on any frame (`domain`). What isn't animated right now gets
    /// its default.
    domain: Option<Vec<bool>>,
}

/// `is_fcurve_evaluatable` of anim_sys.cc.
fn is_fcurve_evaluatable(f: &FCurve, group_muted: bool) -> bool {
    f.flag & (FCURVE_MUTED | FCURVE_DISABLED) == 0 && !group_muted && !fcurve_is_empty(f)
}

impl NlaChannels {
    /// `nlaevalchan_verify_key`: the channel of a property, a new one at its first use.
    fn channel_for(&mut self, data: &(impl AnimatedData + ?Sized), prop: PropId) -> usize {
        if let Some(&i) = self.by_prop.get(&prop) {
            return i;
        }
        let info = data.info(prop);
        let length = info.array_length.max(1);
        let start = self.defaults.len();
        // `nlaevalchan_get_default_values`. Multiplying starts from 1 where the default is 0.
        self.defaults.extend((0..length).map(|i| match info.mix_mode {
            MixMode::Quaternion if i == 0 => 1.0,
            MixMode::Quaternion | MixMode::AxisAngle => 0.0,
            MixMode::Multiply => {
                let v = data.default_value(prop, i);
                if v == 0.0 { 1.0 } else { v }
            }
            MixMode::Add => data.default_value(prop, i),
        }));
        self.list.push(Channel { prop, start, length, mix_mode: info.mix_mode });
        self.by_prop.insert(prop, self.list.len() - 1);
        self.list.len() - 1
    }

    /// Finds the channels of an Action's F-Curves for a slot.
    fn bind(&mut self, data: &mut (impl AnimatedData + ?Sized), actions: &Actions, act: Ptr, slot: SlotHandle) {
        if self.bound.contains_key(&(act, slot)) {
            return;
        }
        let mut bound = Vec::new();
        if let Some(bag) = actions.get(act).and_then(|a| a.channelbag_for_slot(slot)) {
            for (i, f) in bag.fcurves.iter().enumerate() {
                let group = f.grp.and_then(|g| bag.groups.get(g));
                if !is_fcurve_evaluatable(f, group.is_some_and(|g| g.flag & AGRP_MUTED != 0)) {
                    continue;
                }
                let Some(prop) = data.resolve(&f.rna_path) else { continue };
                let channel = self.channel_for(data, prop);
                let Some(c) = self.list.get(channel) else { continue };
                // `nlaevalchan_validate_index`.
                let index = if data.info(prop).array_length == 0 { 0 } else { f.array_index };
                let Some(index) = usize::try_from(index).ok().filter(|&i| i < c.length) else { continue };
                bound.push(BoundCurve { fcurve: i as u32, channel: channel as u32, element: (c.start + index) as u32 });
            }
        }
        self.bound.insert((act, slot), bound);
    }

    /// The same for all strips of a list, also those in meta strips.
    fn bind_strips(&mut self, data: &mut (impl AnimatedData + ?Sized), actions: &Actions, strips: &[NlaStrip]) {
        for s in strips {
            if !s.act.is_null() {
                self.bind(data, actions, s.act, s.action_slot_handle);
            }
            self.bind_strips(data, actions, &s.strips);
        }
    }

    /// `nla_eval_domain_action`.
    fn add_to_domain(&self, domain: &mut [bool], act: Ptr, slot: SlotHandle) {
        for b in self.bound.get(&(act, slot)).into_iter().flatten() {
            let Some(c) = self.list.get(b.channel as usize) else { continue };
            // All or nothing for quaternions.
            let elements =
                if c.mix_mode == MixMode::Quaternion { c.range() } else { b.element as usize..b.element as usize + 1 };
            for d in domain.get_mut(elements).into_iter().flatten() {
                *d = true;
            }
        }
    }

    /// `animsys_evaluate_nla_domain`.
    fn find_domain(&mut self, adt: &AnimData) {
        fn strips(channels: &NlaChannels, domain: &mut [bool], list: &[NlaStrip]) {
            for s in list {
                channels.add_to_domain(domain, s.act, s.action_slot_handle);
                strips(channels, domain, &s.strips);
            }
        }
        let mut domain = vec![false; self.defaults.len()];
        // The Action track. While tweaking, the Action is the one of the strip; the one that was
        // there before counts when it is evaluated.
        if adt.flag & ADT_NLA_EDIT_ON == 0 {
            self.add_to_domain(&mut domain, adt.action, adt.slot_handle);
        } else if adt.flag & ADT_NLA_EVAL_UPPER_TRACKS != 0 {
            self.add_to_domain(&mut domain, adt.tmpact, adt.tmp_slot_handle);
        }
        for track in adt.nla.tracks.iter().filter(|t| nlatrack_is_enabled(adt.flag, t)) {
            strips(self, &mut domain, &track.strips);
        }
        self.domain = Some(domain);
    }
}

/// `NlaEvalSnapshot`: values of the channels at one point of the stack. Channels that are not in
/// it are as in the snapshot it was made from, else at their defaults.
#[derive(Clone)]
struct Snapshot<'b> {
    base: Option<&'b Snapshot<'b>>,
    /// By channel.
    present: Vec<bool>,
    /// By element.
    values: Vec<f32>,
    /// The elements a strip has a value for.
    blend_domain: Vec<bool>,
    /// The elements whose value could be turned into one for the strip below.
    remap_domain: Vec<bool>,
}

impl<'b> Snapshot<'b> {
    fn new(channels: &NlaChannels, base: Option<&'b Snapshot<'b>>) -> Snapshot<'b> {
        let n = channels.defaults.len();
        Snapshot {
            base,
            present: vec![false; channels.list.len()],
            values: vec![0.0; n],
            blend_domain: vec![false; n],
            remap_domain: vec![false; n],
        }
    }

    fn has(&self, channel: usize) -> bool {
        self.present.get(channel).copied().unwrap_or(false)
    }

    /// `nlaeval_snapshot_find_channel`.
    fn find<'a>(&'a self, channels: &'a NlaChannels, channel: usize) -> &'a [f32] {
        let range = channels.list.get(channel).map_or(0..0, |c| c.range());
        let mut snapshot = Some(self);
        while let Some(s) = snapshot {
            if s.has(channel) {
                return s.values.get(range).unwrap_or(&[]);
            }
            snapshot = s.base;
        }
        channels.defaults.get(range).unwrap_or(&[])
    }

    /// `nlaeval_snapshot_ensure_channel`.
    fn ensure(&mut self, channels: &NlaChannels, channel: usize) {
        if self.has(channel) {
            return;
        }
        let Some(c) = channels.list.get(channel) else { return };
        let from = match self.base {
            Some(base) => base.find(channels, channel),
            None => channels.defaults.get(c.range()).unwrap_or(&[]),
        };
        if let Some(to) = self.values.get_mut(c.range()).filter(|to| to.len() == from.len()) {
            to.copy_from_slice(from);
        }
        if let Some(p) = self.present.get_mut(channel) {
            *p = true;
        }
    }

    /// `nlasnapshot_blend` with this one as the lower and the result.
    fn blend(&mut self, channels: &NlaChannels, upper: &Snapshot<'_>, blendmode: i16, influence: f32) {
        for (i, c) in channels.list.iter().enumerate() {
            if !upper.has(i) && !self.has(i) {
                continue;
            }
            self.ensure(channels, i);
            // Nothing on top: as it was below.
            if !upper.has(i) || is_eqf(influence, 0.0) {
                continue;
            }
            let r = c.range();
            let (Some(values), Some(strip), Some(domain), Some(base)) = (
                self.values.get_mut(r.clone()),
                upper.values.get(r.clone()),
                upper.blend_domain.get(r.clone()),
                channels.defaults.get(r),
            ) else {
                continue;
            };
            if blendmode == NLASTRIP_MODE_COMBINE && c.mix_mode == MixMode::Quaternion {
                if domain.first() == Some(&true)
                    && let (Some(lower), Some(strip)) = (values.first_chunk_mut::<4>(), strip.first_chunk::<4>())
                {
                    *lower = combine_quaternion(*lower, *strip, influence);
                }
                continue;
            }
            let elements = values.iter_mut().zip(strip).zip(base).zip(domain);
            for (((v, strip), base), _) in elements.filter(|(_, on)| **on) {
                *v = if blendmode == NLASTRIP_MODE_COMBINE {
                    combine_value(c.mix_mode, *base, *v, *strip, influence)
                } else {
                    blend_value(blendmode, *v, *strip, influence)
                };
            }
        }
    }

    /// `nlasnapshot_blend_get_inverted_lower_snapshot` with this one as the blended one and the
    /// result: what has to be below for the strip on top to give these values.
    fn blend_inverted_lower(&mut self, channels: &NlaChannels, upper: &Snapshot<'_>, blendmode: i16, influence: f32) {
        self.invert(channels, |i, c, values, remap| {
            let quaternion = blendmode == NLASTRIP_MODE_COMBINE && c.mix_mode == MixMode::Quaternion;
            if quaternion && !remap.iter().all(|r| *r) {
                remap.fill(false);
                return;
            }
            if !upper.has(i) || is_eqf(influence, 0.0) {
                // Nothing on top: the same below.
                return;
            }
            let r = c.range();
            let (Some(strip), Some(domain), Some(base)) =
                (upper.values.get(r.clone()), upper.blend_domain.get(r.clone()), channels.defaults.get(r))
            else {
                return;
            };
            if quaternion {
                if domain.first() == Some(&true)
                    && let (Some(v), Some(strip)) = (values.first_chunk_mut::<4>(), strip.first_chunk::<4>())
                {
                    *v = inverted_lower_quaternion(*strip, *v, influence);
                }
                return;
            }
            let elements = values.iter_mut().zip(remap).zip(strip.iter().zip(base).zip(domain));
            for ((v, ok), ((strip, base), on)) in elements {
                if *ok && *on {
                    let lower = if blendmode == NLASTRIP_MODE_COMBINE {
                        combine_inverted_lower(c.mix_mode, *base, *strip, *v, influence)
                    } else {
                        blend_inverted_lower(blendmode, *strip, *v, influence)
                    };
                    *ok = lower.is_some();
                    *v = lower.unwrap_or(*v);
                }
            }
        });
    }

    /// `nlasnapshot_blend_get_inverted_upper_snapshot` with this one as the blended one and the
    /// result: what the strip on top of `lower` has to give for these values.
    fn blend_inverted_upper(&mut self, channels: &NlaChannels, lower: &Snapshot<'_>, blendmode: i16, influence: f32) {
        self.invert(channels, |i, c, values, remap| {
            if is_eqf(influence, 0.0) {
                remap.fill(false);
                return;
            }
            let lower = lower.find(channels, i);
            if blendmode == NLASTRIP_MODE_COMBINE && c.mix_mode == MixMode::Quaternion {
                if !remap.iter().all(|r| *r) {
                    remap.fill(false);
                } else if let (Some(v), Some(lower)) = (values.first_chunk_mut::<4>(), lower.first_chunk::<4>()) {
                    *v = inverted_strip_quaternion(*lower, *v, influence);
                }
                return;
            }
            let base = channels.defaults.get(c.range()).unwrap_or(&[]);
            for ((v, ok), (lower, base)) in values.iter_mut().zip(remap).zip(lower.iter().zip(base)) {
                if *ok {
                    let strip = if blendmode == NLASTRIP_MODE_COMBINE {
                        combine_inverted_strip(c.mix_mode, *base, *lower, *v, influence)
                    } else {
                        blend_inverted_strip(blendmode, *lower, *v, influence)
                    };
                    *ok = strip.is_some();
                    *v = strip.unwrap_or(*v);
                }
            }
        });
    }

    /// Changes the values of every channel that is here, and which of them are valid.
    fn invert(&mut self, channels: &NlaChannels, mut f: impl FnMut(usize, &Channel, &mut [f32], &mut [bool])) {
        for (i, c) in channels.list.iter().enumerate() {
            if self.has(i)
                && let (Some(v), Some(r)) = (self.values.get_mut(c.range()), self.remap_domain.get_mut(c.range()))
            {
                f(i, c, v, r);
            }
        }
    }
}

// The formulas. `strip` is the value of the strip, `lower` what is below it, `base` the default.

/// `nla_blend_value`.
fn blend_value(blendmode: i16, lower: f32, strip: f32, influence: f32) -> f32 {
    match blendmode {
        NLASTRIP_MODE_ADD => lower + (strip * influence),
        NLASTRIP_MODE_SUBTRACT => lower - (strip * influence),
        NLASTRIP_MODE_MULTIPLY => influence * (lower * strip) + (1.0 - influence) * lower,
        _ => lower * (1.0 - influence) + (strip * influence),
    }
}

fn nonzero(v: f32) -> f32 {
    if is_eqf(v, 0.0) { 1.0 } else { v }
}

/// `nla_combine_value`.
fn combine_value(mix_mode: MixMode, base: f32, lower: f32, strip: f32, influence: f32) -> f32 {
    match mix_mode {
        MixMode::Multiply => lower * (strip / nonzero(base)).powf(influence),
        _ => lower + (strip - base) * influence,
    }
}

/// `nla_combine_quaternion`.
fn combine_quaternion(lower: Quat, strip: Quat, influence: f32) -> Quat {
    mul_qt(normalize_qt(lower), pow_qt(normalize_qt(strip), influence))
}

/// `nla_blend_get_inverted_lower_value`. Nothing when no value below would do.
fn blend_inverted_lower(blendmode: i16, strip: f32, blended: f32, influence: f32) -> Option<f32> {
    match blendmode {
        NLASTRIP_MODE_ADD => Some(blended - (strip * influence)),
        NLASTRIP_MODE_SUBTRACT => Some(blended + (strip * influence)),
        NLASTRIP_MODE_MULTIPLY => {
            // `blended = influence * lower * strip + (1 - influence) * lower`.
            let denominator = influence * strip + (1.0 - influence);
            if is_eqf(denominator, 0.0) {
                // Anything below gives 0.
                return is_eqf(blended, 0.0).then_some(1.0);
            }
            Some(blended / denominator)
        }
        // Full influence hides what is below.
        _ if is_eqf(influence, 1.0) => None,
        _ => Some((blended - (strip * influence)) / (1.0 - influence)),
    }
}

/// `nla_combine_get_inverted_lower_value`.
fn combine_inverted_lower(mix_mode: MixMode, base: f32, strip: f32, blended: f32, influence: f32) -> Option<f32> {
    match mix_mode {
        MixMode::Multiply => {
            if is_eqf(strip, 0.0) {
                return is_eqf(blended, 0.0).then_some(1.0);
            }
            Some(blended / (strip / nonzero(base)).powf(influence))
        }
        _ => Some(blended - (strip - base) * influence),
    }
}

/// `nla_combine_quaternion_get_inverted_lower_values`.
fn inverted_lower_quaternion(strip: Quat, blended: Quat, influence: f32) -> Quat {
    mul_qt(normalize_qt(blended), conjugate_qt(pow_qt(normalize_qt(strip), influence)))
}

/// `nla_blend_get_inverted_strip_value`.
fn blend_inverted_strip(blendmode: i16, lower: f32, blended: f32, influence: f32) -> Option<f32> {
    match blendmode {
        NLASTRIP_MODE_ADD => Some((blended - lower) / influence),
        NLASTRIP_MODE_SUBTRACT => Some((lower - blended) / influence),
        NLASTRIP_MODE_MULTIPLY => {
            if is_eqf(lower, 0.0) {
                // Anything on 0 gives 0.
                return is_eqf(blended, 0.0).then_some(1.0);
            }
            Some(((blended - lower) / (influence * lower)) + 1.0)
        }
        _ => Some((blended - lower * (1.0 - influence)) / influence),
    }
}

/// `nla_combine_get_inverted_strip_value`.
fn combine_inverted_strip(mix_mode: MixMode, base: f32, lower: f32, blended: f32, influence: f32) -> Option<f32> {
    match mix_mode {
        MixMode::Multiply => {
            let base = nonzero(base);
            if is_eqf(lower, 0.0) {
                return is_eqf(blended, 0.0).then_some(base);
            }
            Some(base * (blended / lower).powf(1.0 / influence))
        }
        _ => Some(base + (blended - lower) / influence),
    }
}

/// `nla_combine_quaternion_get_inverted_strip_values`.
fn inverted_strip_quaternion(lower: Quat, blended: Quat, influence: f32) -> Quat {
    pow_qt(mul_qt(conjugate_qt(normalize_qt(lower)), normalize_qt(blended)), 1.0 / influence)
}

// Strips at a time.

/// `NlaEvalStrip`: a strip that is evaluated, with its influence and the time inside it.
#[derive(Clone)]
struct EvalStrip<'a> {
    strips: Cow<'a, [NlaStrip]>,
    index: usize,
    influence: f32,
    strip_time: f32,
}

/// `nlastrip_get_influence`: from blending in and out.
fn nlastrip_get_influence(strip: &NlaStrip, cframe: f32) -> f32 {
    let (blendin, blendout) = (strip.blendin.abs(), strip.blendout.abs());
    if !is_eqf(blendin, 0.0) && cframe <= strip.start + blendin {
        return (cframe - strip.start).abs() / blendin;
    }
    if !is_eqf(blendout, 0.0) && cframe >= strip.end - blendout {
        return (strip.end - cframe).abs() / blendout;
    }
    1.0
}

/// `nlastrip_evaluate_controls`: a strip's influence and the time inside it, from its own F-Curves
/// where it has them.
fn nlastrip_evaluate_controls(strip: &NlaStrip, ctime: f32) -> (f32, f32) {
    let (mut influence, mut strip_time) = (strip.influence, strip.strip_time);
    for f in strip.fcurves.iter().filter(|f| is_fcurve_evaluatable(f, false)) {
        match f.rna_path.as_str() {
            "influence" => influence = evaluate_fcurve(f, ctime).clamp(0.0, 1.0),
            "strip_time" => strip_time = evaluate_fcurve(f, ctime),
            _ => {}
        }
    }
    if strip.flag & NLASTRIP_FLAG_USR_INFLUENCE == 0 {
        influence = nlastrip_get_influence(strip, ctime);
    }
    if strip.flag & NLASTRIP_FLAG_NO_TIME_MAP != 0 {
        return (influence, ctime);
    }
    if strip.flag & NLASTRIP_FLAG_USR_TIME == 0 {
        strip_time = strip.get_frame(ctime, TimeConvert::Eval);
    } else if strip.flag & NLASTRIP_FLAG_USR_TIME_CYCLIC != 0 {
        strip_time = (strip_time - strip.actstart) % (strip.actend - strip.actstart);
    }
    (influence, strip_time)
}

/// `nlastrips_ctime_get_strip`: the strip of a track that plays at a time: the one that is there,
/// else the one before it, held on its last frame (or the first one on its first).
fn nlastrips_ctime_get_strip(strips: Cow<'_, [NlaStrip]>, ctime: f32) -> Option<EvalStrip<'_>> {
    let mut found = None;
    for (i, s) in strips.iter().enumerate() {
        let (low, high) = if s.start <= s.end { (s.start, s.end) } else { (s.end, s.start) };
        let mut in_range = low <= ctime && ctime <= high;
        if s.flag & NLASTRIP_FLAG_NO_TIME_MAP != 0 {
            match s.extendmode {
                NLASTRIP_EXTEND_HOLD => in_range = true,
                NLASTRIP_EXTEND_HOLD_FORWARD => in_range = ctime >= s.start,
                _ => {}
            }
        }
        if in_range {
            found = Some((i, ctime));
            break;
        }
        if ctime < s.start {
            found = match i.checked_sub(1) {
                // Before the first one, which may hold that way too.
                None => (s.extendmode == NLASTRIP_EXTEND_HOLD).then_some((0, s.start)),
                Some(p) => strips.get(p).filter(|p| p.extendmode != NLASTRIP_EXTEND_NOTHING).map(|prev| (p, prev.end)),
            };
            break;
        }
        if ctime > s.end && i + 1 == strips.len() {
            found = (s.extendmode != NLASTRIP_EXTEND_NOTHING).then_some((i, s.end));
            break;
        }
    }
    let (index, ctime) = found?;
    let strip = strips.get(index).filter(|s| s.flag & NLASTRIP_FLAG_MUTED == 0)?;
    let (influence, strip_time) = nlastrip_evaluate_controls(strip, ctime);
    if influence <= 0.0 {
        return None;
    }
    let usable = match strip.kind {
        NLASTRIP_TYPE_CLIP => !strip.act.is_null(),
        // There must be strips to blend between.
        NLASTRIP_TYPE_TRANSITION => index > 0 && index + 1 < strips.len(),
        _ => true,
    };
    usable.then_some(EvalStrip { strips, index, influence, strip_time })
}

/// `STRIP_EVAL_*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EvalMode {
    /// On top of what is in the snapshot.
    Blend,
    /// What has to be below for what is in the snapshot.
    InvertedLower,
    /// The strip's own values, with nothing below.
    NoBlend,
}

/// One evaluation of an ID's NLA.
struct Evaluation<'a> {
    channels: &'a NlaChannels,
    actions: &'a Actions,
    /// The channels that a strip was evaluated for so far. The original makes them then.
    created: Vec<bool>,
}

/// `nlaeval_fmodifiers_join_stacks`: a strip's own modifiers, then those of what it is in.
fn join_stacks<'m>(own: &'m [FModifier], outer: &'m [FModifier]) -> Cow<'m, [FModifier]> {
    match (own, outer) {
        ([], outer) => Cow::Borrowed(outer),
        (own, []) => Cow::Borrowed(own),
        (own, outer) => Cow::Owned([own, outer].concat()),
    }
}

impl<'a> Evaluation<'a> {
    fn new(channels: &'a NlaChannels, actions: &'a Actions) -> Evaluation<'a> {
        Evaluation { channels, actions, created: vec![false; channels.list.len()] }
    }

    /// `nlasnapshot_from_action`: the values of an Action at a time.
    fn action(
        &mut self,
        modifiers: &[FModifier],
        act: Ptr,
        slot: SlotHandle,
        evaltime: f32,
        snapshot: &mut Snapshot<'_>,
    ) {
        let Some(bag) = self.actions.get(act).and_then(|a| a.channelbag_for_slot(slot)) else { return };
        let Some(curves) = self.channels.bound.get(&(act, slot)) else { return };
        let mut storage = StackStorage::default();
        let time = evaluate_time_fmodifiers(&mut storage, modifiers, None, evaltime);
        let values = evaluate_curves(curves, |c| {
            let Some(f) = bag.fcurves.get(c.fcurve as usize) else { return 0.0 };
            let value = evaluate_fcurve(f, time);
            if modifiers.is_empty() {
                return value;
            }
            evaluate_value_fmodifiers(&storage, modifiers, f, value, evaltime)
        });
        for (c, value) in curves.iter().zip(values) {
            let Some(channel) = self.channels.list.get(c.channel as usize) else { continue };
            if let Some(created) = self.created.get_mut(c.channel as usize) {
                *created = true;
            }
            snapshot.ensure(self.channels, c.channel as usize);
            let element = c.element as usize;
            if let Some(v) = snapshot.values.get_mut(element) {
                *v = value;
            }
            let on = if channel.mix_mode == MixMode::Quaternion { channel.range() } else { element..element + 1 };
            for d in snapshot.blend_domain.get_mut(on).into_iter().flatten() {
                *d = true;
            }
        }
    }

    /// `nlastrip_evaluate`.
    fn strip(&mut self, mode: EvalMode, modifiers: &[FModifier], strip: &EvalStrip<'_>, snapshot: &mut Snapshot<'_>) {
        let Some(s) = strip.strips.get(strip.index) else { return };
        let modifiers = join_stacks(&s.modifiers, modifiers);
        match s.kind {
            // `nlastrip_evaluate_actionclip`.
            NLASTRIP_TYPE_CLIP => {
                if mode == EvalMode::NoBlend {
                    self.action(&modifiers, s.act, s.action_slot_handle, strip.strip_time, snapshot);
                    return;
                }
                let mut own = Snapshot::new(self.channels, None);
                self.action(&modifiers, s.act, s.action_slot_handle, strip.strip_time, &mut own);
                if mode == EvalMode::Blend {
                    snapshot.blend(self.channels, &own, s.blendmode, strip.influence);
                } else {
                    snapshot.blend_inverted_lower(self.channels, &own, s.blendmode, strip.influence);
                }
            }
            NLASTRIP_TYPE_TRANSITION => self.transition(mode, &modifiers, strip, s, snapshot),
            // `nlastrip_evaluate_meta`: the strip in it that plays at this time.
            NLASTRIP_TYPE_META => {
                let evaltime = (strip.strip_time * (s.end - s.start)) + s.start;
                if let Some(inner) = nlastrips_ctime_get_strip(Cow::Borrowed(&s.strips), evaltime) {
                    self.strip(mode, &modifiers, &inner, snapshot);
                }
            }
            _ => {}
        }
    }

    /// `nlastrip_evaluate_transition`: from the strip before to the strip after.
    fn transition(
        &mut self,
        mode: EvalMode,
        modifiers: &[FModifier],
        strip: &EvalStrip<'_>,
        s: &NlaStrip,
        snapshot: &mut Snapshot<'_>,
    ) {
        let neighbor = |index: usize, ctime: f32| {
            let (influence, strip_time) = strip.strips.get(index).map(|s| nlastrip_evaluate_controls(s, ctime))?;
            Some(EvalStrip { strips: Cow::Borrowed(&*strip.strips), index, influence, strip_time })
        };
        let prev = strip.index.checked_sub(1).and_then(|i| neighbor(i, s.start));
        let next = neighbor(strip.index + 1, s.end);
        let (Some(prev), Some(next)) = (prev, next) else { return };
        let (first, second) = if s.flag & NLASTRIP_FLAG_REVERSE != 0 { (next, prev) } else { (prev, next) };

        match mode {
            EvalMode::Blend => {
                // Both ends are evaluated on top of what is below, then blended.
                let (present, values) = {
                    let below: &Snapshot<'_> = snapshot;
                    let mut snapshot1 = Snapshot::new(self.channels, Some(below));
                    self.strip(EvalMode::Blend, modifiers, &first, &mut snapshot1);
                    let mut snapshot2 = Snapshot::new(self.channels, Some(below));
                    self.strip(EvalMode::Blend, modifiers, &second, &mut snapshot2);
                    // So that channels only one of them has blend with what is below.
                    for (i, _) in self.created.iter().enumerate().filter(|(_, c)| **c) {
                        snapshot2.ensure(self.channels, i);
                    }
                    snapshot2.blend_domain.fill(true);
                    snapshot1.blend(self.channels, &snapshot2, NLASTRIP_MODE_REPLACE, strip.strip_time);
                    (snapshot1.present, snapshot1.values)
                };
                for (i, c) in self.channels.list.iter().enumerate() {
                    if present.get(i) != Some(&true) {
                        continue;
                    }
                    snapshot.ensure(self.channels, i);
                    if let (Some(to), Some(from)) = (snapshot.values.get_mut(c.range()), values.get(c.range())) {
                        to.copy_from_slice(from);
                    }
                }
            }
            // Keys can't go through a transition: what either strip animates has no answer.
            EvalMode::InvertedLower => {
                for end in [&first, &second] {
                    let (present, domain) = {
                        let mut own = Snapshot::new(self.channels, Some(snapshot));
                        self.strip(EvalMode::NoBlend, modifiers, end, &mut own);
                        (own.present, own.blend_domain)
                    };
                    for i in (0..self.channels.list.len()).filter(|&i| present.get(i) == Some(&true)) {
                        snapshot.ensure(self.channels, i);
                    }
                    for (remap, _) in snapshot.remap_domain.iter_mut().zip(domain).filter(|(_, on)| *on) {
                        *remap = false;
                    }
                }
            }
            // Transitions don't refer to other transitions.
            EvalMode::NoBlend => {}
        }
    }
}

/// `animsys_create_tweak_strip`: what stands for the strip that is tweaked.
fn create_tweak_strip(adt: &AnimData, actions: &Actions, keyframing: bool) -> Option<NlaStrip> {
    let active = strip_at(&adt.nla.tracks, adt.nla.actstrip.as_deref()?)?;
    let mut strip = active.clone();
    // Its length follows the keys while they are edited.
    if strip.flag & NLASTRIP_FLAG_SYNC_LENGTH != 0 {
        strip.sync_action_range(actions);
    }
    // Without the strip's time the Action plays on scene time, and doesn't end.
    let inplace = adt.flag & ADT_NLA_EDIT_NOMAP == 0 && active.flag & NLASTRIP_FLAG_USR_TIME == 0;
    if !inplace {
        strip.extendmode = NLASTRIP_EXTEND_HOLD;
        strip.flag |= NLASTRIP_FLAG_NO_TIME_MAP;
    }
    // Keys can go beyond its ends.
    if keyframing {
        strip.extendmode = NLASTRIP_EXTEND_HOLD;
    }
    Some(strip)
}

/// `animsys_create_action_track_strip`: what stands for the Action on top of the tracks.
fn create_action_track_strip(adt: &AnimData, actions: &Actions, keyframing: bool) -> NlaStrip {
    let tweaking = adt.flag & ADT_NLA_EDIT_ON != 0;
    let (act, slot) = if tweaking { (adt.tmpact, adt.tmp_slot_handle) } else { (adt.action, adt.slot_handle) };
    let action = actions.get(act);
    let [actstart, mut actend] = action.map_or([0.0, 0.0], |a| a.get_frame_range_of_keys(true));
    clip_length_ensure_nonzero(actstart, &mut actend);
    let mut strip = NlaStrip {
        act,
        action_slot_handle: slot,
        actstart,
        actend,
        start: actstart,
        end: actend,
        blendmode: adt.act_blendmode,
        extendmode: adt.act_extendmode,
        influence: adt.act_influence,
        // The influence as it is set, and scene time.
        flag: NLASTRIP_FLAG_USR_INFLUENCE | NLASTRIP_FLAG_NO_TIME_MAP,
        ..NlaStrip::default()
    };
    let soloing = adt.flag & ADT_NLA_SOLO_TRACK != 0;
    let eval_upper = !tweaking || adt.flag & ADT_NLA_EVAL_UPPER_TRACKS != 0;
    if action.is_none() || soloing || !eval_upper {
        strip.flag |= NLASTRIP_FLAG_MUTED;
    }
    if keyframing {
        strip.extendmode = NLASTRIP_EXTEND_HOLD;
    }
    strip
}

/// `is_nlatrack_evaluatable`.
fn is_track_evaluatable(adt: &AnimData, i: usize) -> bool {
    let Some(track) = adt.nla.tracks.get(i) else { return false };
    // The track of the tweaked strip is off, but evaluated with a stand-in for the strip.
    let index_of = |t: Option<usize>| t.and_then(|t| adt.nla.tracks.get(t)).map(|t| t.index);
    let tweaked = adt.flag & ADT_NLA_EDIT_ON != 0 && index_of(adt.nla.act_track) == Some(track.index);
    (track.flag & NLATRACK_DISABLED == 0 || tweaked) && nlatrack_is_enabled(adt.flag, track)
}

/// `is_action_track_evaluated_without_nla`: without strips the Action is evaluated on its own.
fn only_action(adt: &AnimData, any_strip: bool) -> bool {
    !adt.action.is_null() && !any_strip && adt.flag & (ADT_NLA_SOLO_TRACK | ADT_NLA_EDIT_ON) == 0
}

/// `nlatrack_find_tweaked`.
fn find_tweaked(adt: &AnimData) -> Option<usize> {
    adt.nla.tracks.iter().position(|t| t.flag & NLATRACK_DISABLED != 0)
}

/// `animsys_calculate_nla`: evaluates the tracks and the Action on top and writes the values.
/// `false` when the Action is to be evaluated alone.
pub(crate) fn evaluate_nla(
    data: &mut (impl AnimatedData + ?Sized),
    adt: &AnimData,
    actions: &Actions,
    channels: &mut NlaChannels,
    eval_time: f32,
) -> bool {
    // `animsys_evaluate_nla_for_flush`: the strips that play, from the bottom track to the top.
    let mut strips: Vec<EvalStrip<'_>> = Vec::new();
    let mut any_strip = false;
    let tweaked_track = find_tweaked(adt);
    for (i, track) in adt.nla.tracks.iter().enumerate() {
        if !is_track_evaluatable(adt, i) {
            continue;
        }
        any_strip |= !track.strips.is_empty();
        strips.extend(if Some(i) == tweaked_track {
            create_tweak_strip(adt, actions, false)
                .and_then(|s| nlastrips_ctime_get_strip(Cow::Owned(vec![s]), eval_time))
        } else {
            nlastrips_ctime_get_strip(Cow::Borrowed(&track.strips), eval_time)
        });
    }
    if only_action(adt, any_strip) {
        return false;
    }
    let action_strip = create_action_track_strip(adt, actions, false);
    strips.extend(nlastrips_ctime_get_strip(Cow::Owned(vec![action_strip]), eval_time));

    if channels.domain.is_none() {
        for (act, slot) in adt.used_actions() {
            channels.bind(data, actions, act, slot);
        }
        channels.find_domain(adt);
    }
    let channels: &NlaChannels = channels;
    let mut evaluation = Evaluation::new(channels, actions);
    let mut snapshot = Snapshot::new(channels, None);
    for s in &strips {
        evaluation.strip(EvalMode::Blend, &[], s, &mut snapshot);
    }

    // `nladata_flush_channels`.
    let domain = channels.domain.as_deref().unwrap_or(&[]);
    for (i, c) in channels.list.iter().enumerate() {
        let on = domain.get(c.range()).unwrap_or(&[]);
        for (index, (&value, &on)) in snapshot.find(channels, i).iter().zip(on).enumerate() {
            if on {
                write_to_prop(data, c.prop, index, value);
            }
        }
    }
    true
}

/// `NlaKeyframingContext`: what is needed to find the values of keys for the strip (or the Action)
/// that is edited, from the values that were meant.
pub struct NlaKeyframing<'a> {
    actions: &'a Actions,
    channels: NlaChannels,
    /// The edited strip: its Action is null when the values need no change.
    strip: NlaStrip,
    /// Its influence, when it plays at this time.
    influence: Option<f32>,
    /// What plays above it, and below it.
    upper: Vec<EvalStrip<'a>>,
    lower: Vec<EvalStrip<'a>>,
}

impl<'a> NlaKeyframing<'a> {
    /// `BKE_animsys_get_nla_keyframing_context`. `None` when the NLA doesn't change any values.
    pub fn new(
        data: &mut (impl AnimatedData + ?Sized),
        adt: &'a AnimData,
        actions: &'a Actions,
        eval_time: f32,
    ) -> Option<NlaKeyframing<'a>> {
        if adt.action.is_null() || adt.nla.tracks.is_empty() || adt.flag & ADT_NLA_EVAL_OFF != 0 {
            return None;
        }
        // The Action replaces everything below it: no need to look at that.
        let tweaking = adt.flag & ADT_NLA_EDIT_ON != 0;
        if !tweaking
            && adt.act_blendmode == NLASTRIP_MODE_REPLACE
            && adt.act_influence == 1.0
            && adt.flag & ADT_NLA_EVAL_UPPER_TRACKS == 0
        {
            return None;
        }

        // `animsys_evaluate_nla_for_keyframing`.
        let mut context = NlaKeyframing {
            actions,
            channels: NlaChannels::default(),
            strip: NlaStrip::default(),
            influence: None,
            upper: Vec::new(),
            lower: Vec::new(),
        };
        let solo =
            |t: Option<usize>| t.and_then(|t| adt.nla.tracks.get(t)).is_some_and(|t| t.flag & NLATRACK_SOLO != 0);
        if adt.flag & ADT_NLA_SOLO_TRACK != 0 && !solo(adt.nla.act_track) {
            return Some(context);
        }
        let tweaked_track = find_tweaked(adt);
        let (mut any_strip, mut above) = (false, false);
        for (i, track) in adt.nla.tracks.iter().enumerate() {
            if !is_track_evaluatable(adt, i) {
                continue;
            }
            if Some(i) == tweaked_track {
                above = true;
                continue;
            }
            any_strip |= !track.strips.is_empty();
            let list = if above { &mut context.upper } else { &mut context.lower };
            list.extend(nlastrips_ctime_get_strip(Cow::Borrowed(&track.strips), eval_time));
        }
        if only_action(adt, any_strip) {
            context.lower.clear();
            return Some(context);
        }
        context.strip = if tweaking {
            // The Action that was there before is above the strip.
            let action_strip = create_action_track_strip(adt, actions, false);
            context.upper.extend(nlastrips_ctime_get_strip(Cow::Owned(vec![action_strip]), eval_time));
            create_tweak_strip(adt, actions, true)?
        } else {
            create_action_track_strip(adt, actions, true)
        };
        context.influence = nlastrips_ctime_get_strip(Cow::Borrowed(std::slice::from_ref(&context.strip)), eval_time)
            .map(|s| s.influence);
        // Nothing below shows through.
        let hides = |i: f32| context.strip.blendmode == NLASTRIP_MODE_REPLACE && is_eqf(i, 1.0);
        if context.influence.is_none_or(hides) {
            context.lower.clear();
        }
        for s in context.lower.iter().chain(&context.upper) {
            context.channels.bind_strips(data, actions, &s.strips);
        }
        Some(context)
    }

    /// `BKE_animsys_nla_remap_keyframe_values`: turns the values a property should have into those
    /// the keys have to have. `index`: the only element that is keyed. Gives which of the values
    /// are good, and whether all have to be keyed (quaternions).
    pub fn remap_values(
        &mut self,
        data: &(impl AnimatedData + ?Sized),
        prop: PropId,
        values: &mut [f32],
        index: Option<usize>,
    ) -> (Vec<bool>, bool) {
        let mut wanted: Vec<bool> = (0..values.len()).map(|i| index.is_none_or(|k| k == i)).collect();
        if self.strip.act.is_null() {
            return (wanted, false);
        }
        let none = vec![false; values.len()];
        let Some(influence) = self.influence else { return (none, false) };
        let blendmode = self.strip.blendmode;
        if blendmode == NLASTRIP_MODE_REPLACE && influence == 1.0 && self.upper.is_empty() {
            return (wanted, false);
        }
        if influence <= 0.0 {
            return (none, false);
        }

        let channel = self.channels.channel_for(data, prop);
        let channels = &self.channels;
        let Some(c) = channels.list.get(channel).filter(|c| c.length == values.len()) else { return (none, false) };
        // Quaternions can't be turned around one element at a time.
        let force_all =
            c.mix_mode == MixMode::Quaternion && matches!(blendmode, NLASTRIP_MODE_COMBINE | NLASTRIP_MODE_REPLACE);
        if force_all {
            wanted.fill(true);
        }
        let mut blended = Snapshot::new(channels, None);
        blended.ensure(channels, channel);
        if let (Some(v), Some(r)) = (blended.values.get_mut(c.range()), blended.remap_domain.get_mut(c.range())) {
            v.copy_from_slice(values);
            r.copy_from_slice(&wanted);
        }

        // From the top down to the strip, then to the strip itself.
        let mut evaluation = Evaluation::new(channels, self.actions);
        for s in self.upper.iter().rev() {
            evaluation.strip(EvalMode::InvertedLower, &[], s, &mut blended);
        }
        let mut lower = Snapshot::new(channels, None);
        for s in &self.lower {
            evaluation.strip(EvalMode::Blend, &[], s, &mut lower);
        }
        blended.blend_inverted_upper(channels, &lower, blendmode, influence);

        let ok = blended.remap_domain.get(c.range()).unwrap_or(&[]).to_vec();
        let new = blended.values.get(c.range()).unwrap_or(&[]);
        for ((v, new), ok) in values.iter_mut().zip(new).zip(&ok) {
            if *ok {
                *v = *new;
            }
        }
        (ok, force_all)
    }
}
