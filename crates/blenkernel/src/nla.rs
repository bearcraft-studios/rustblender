// SPDX-FileCopyrightText: 2009 Blender Authors, Joshua Leung. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/nla.cc (v5.3.1), with the frame setters of
// source/blender/makesrna/intern/rna_nla.cc it uses.

//! The non-linear animation: tracks of strips that play Actions (or other strips), one track on
//! top of the other.
//!
//! The strips of a track are in the order of their times and don't overlap. Where the original
//! points at a strip, a [`StripPath`] says which one it is.

use crate::action::{ActionUse, SlotAssignment, generic_assign_action, generic_assign_action_slot};
use crate::action::{Actions, AnimatedId, MAXFRAMEF, MINAFRAMEF, SLOT_UNASSIGNED, SlotHandle};
use crate::anim_enums::*;
use crate::fcurve::{FCurve, fcurve_find, fcurves_read};
use crate::fmodifier::{FModifier, fmodifiers_read};
use crate::id_read::IdReader;
use blenlib::string_utils::uniquename;
use dna::{BezTriple, ListBase, Ptr, str_of};

/// `NLASTRIP_MIN_LEN_THRESH`: the least a transition gets.
const MIN_LEN_THRESH: f32 = 0.1;

/// `IS_EQF`.
#[allow(clippy::neg_cmp_op_on_partial_ord)]
pub(crate) fn is_eqf(a: f32, b: f32) -> bool {
    !((a - b).abs() >= f32::EPSILON)
}

/// `NlaStrip`.
#[derive(Clone, Default)]
pub struct NlaStrip {
    /// What a meta strip contains.
    pub strips: Vec<NlaStrip>,
    pub act: Ptr,
    pub action_slot_handle: SlotHandle,
    pub last_slot_identifier: String,
    /// The strip's own animation: of its influence and its time.
    pub fcurves: Vec<FCurve>,
    pub modifiers: Vec<FModifier>,
    pub name: String,
    pub influence: f32,
    /// The time in the Action, when set by hand.
    pub strip_time: f32,
    /// The frames it is on.
    pub start: f32,
    pub end: f32,
    /// The frames of the Action it plays.
    pub actstart: f32,
    pub actend: f32,
    pub repeat: f32,
    pub scale: f32,
    /// How long it takes to blend in and out.
    pub blendin: f32,
    pub blendout: f32,
    /// `eNlaStrip_Blend_Mode`.
    pub blendmode: i16,
    /// `eNlaStrip_Extrapolate_Mode`.
    pub extendmode: i16,
    /// `eNlaStrip_Type`.
    pub kind: i16,
    pub flag: u32,
}

/// `NlaTrack`.
#[derive(Clone, Default)]
pub struct NlaTrack {
    pub strips: Vec<NlaStrip>,
    pub flag: i32,
    /// Its place in the stack when it was added.
    pub index: i32,
    pub name: String,
}

/// Which strip: its track, then its place in it, then in the meta strips on the way to it.
pub type StripPath = Vec<usize>;

/// The strip a path leads to.
#[must_use]
pub fn strip_at<'a>(tracks: &'a [NlaTrack], path: &[usize]) -> Option<&'a NlaStrip> {
    let (track, rest) = path.split_first()?;
    let (first, rest) = rest.split_first()?;
    rest.iter().try_fold(tracks.get(*track)?.strips.get(*first)?, |s, &i| s.strips.get(i))
}

pub fn strip_at_mut<'a>(tracks: &'a mut [NlaTrack], path: &[usize]) -> Option<&'a mut NlaStrip> {
    let (track, rest) = path.split_first()?;
    let (first, rest) = rest.split_first()?;
    rest.iter().try_fold(tracks.get_mut(*track)?.strips.get_mut(*first)?, |s, &i| s.strips.get_mut(i))
}

/// `eNlaTime_ConvertModes`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeConvert {
    /// Convert from global time to strip time, for evaluation.
    Eval,
    /// Convert from strip time to global time.
    Map,
    /// Convert from global time to strip time, without the limits of the strip.
    Unmap,
}

impl NlaStrip {
    fn has(&self, flag: u32) -> bool {
        self.flag & flag != 0
    }

    /// `BKE_nla_clip_length_get_nonzero`.
    #[must_use]
    pub fn clip_length(&self) -> f32 {
        if self.actend <= self.actstart { 1.0 } else { self.actend - self.actstart }
    }

    /// `nlastrip_get_frame`: converts between scene time and the time inside the strip.
    #[must_use]
    pub fn get_frame(&self, cframe: f32, mode: TimeConvert) -> f32 {
        match self.kind {
            NLASTRIP_TYPE_META | NLASTRIP_TYPE_TRANSITION => self.frame_transition(cframe, mode),
            _ => self.frame_actionclip(cframe, mode),
        }
    }

    /// `nlastrip_get_frame_actionclip`: strips that play an Action, repeated and scaled.
    fn frame_actionclip(&self, cframe: f32, mode: TimeConvert) -> f32 {
        // Zero means one.
        let repeat = if is_eqf(self.repeat, 0.0) { 1.0 } else { self.repeat };
        let scale = if is_eqf(self.scale, 0.0) { 1.0 } else { self.scale.abs() };
        let actlength = self.clip_length();
        // At the very end of a whole number of repeats, the last frame and not the first again.
        let at_end = is_eqf(cframe, self.end) && is_eqf(repeat, repeat.floor());

        if self.has(NLASTRIP_FLAG_REVERSE) {
            return match mode {
                TimeConvert::Map => self.end - scale * (cframe - self.actstart),
                TimeConvert::Unmap => (self.end + (self.actstart * scale - cframe)) / scale,
                TimeConvert::Eval if at_end => self.actstart,
                TimeConvert::Eval => self.actend - ((cframe - self.start) % (actlength * scale)) / scale,
            };
        }
        match mode {
            TimeConvert::Map => self.start + scale * (cframe - self.actstart),
            TimeConvert::Unmap => self.actstart + (cframe - self.start) / scale,
            TimeConvert::Eval if at_end => self.actend,
            TimeConvert::Eval => self.actstart + ((cframe - self.start) % (actlength * scale)) / scale,
        }
    }

    /// `nlastrip_get_frame_transition`: from 0 to 1 over the strip.
    fn frame_transition(&self, cframe: f32, mode: TimeConvert) -> f32 {
        let length = self.end - self.start;
        match (self.has(NLASTRIP_FLAG_REVERSE), mode) {
            (true, TimeConvert::Map) => self.end - (length * cframe),
            (true, _) => (self.end - cframe) / length,
            (false, TimeConvert::Map) => (length * cframe) + self.start,
            (false, _) => (cframe - self.start) / length,
        }
    }

    /// `nlastrip_new`: a strip for an Action, with the slot that fits the ID.
    fn new_for_action(actions: &mut Actions, act: Ptr, id: &AnimatedId) -> Option<NlaStrip> {
        let action = actions.get(act)?;
        let mut flag = NLASTRIP_FLAG_SELECT | NLASTRIP_FLAG_SYNC_LENGTH;
        // An Action with a range set by hand doesn't change with its keys.
        if action.flag & ACT_FRAME_RANGE != 0 {
            flag &= !NLASTRIP_FLAG_SYNC_LENGTH;
        }
        if action.is_cyclic() {
            flag |= NLASTRIP_FLAG_USR_TIME_CYCLIC;
        }
        let mut strip = NlaStrip { flag, scale: 1.0, repeat: 1.0, ..NlaStrip::default() };
        strip.assign_action(actions, act, id);
        Some(strip)
    }

    /// `nlastrip_set_initial_length`.
    fn set_initial_length(&mut self, actions: &Actions) {
        self.set_action_range(actions);
        (self.start, self.end) = (self.actstart, self.actend);
    }

    /// The range of the Action for its slot, at least a frame long.
    fn set_action_range(&mut self, actions: &Actions) {
        let Some(action) = actions.get(self.act) else { return };
        [self.actstart, self.actend] = action.get_frame_range_of_slot(self.action_slot_handle);
        clip_length_ensure_nonzero(self.actstart, &mut self.actend);
    }

    /// `BKE_nlastrip_new`.
    #[must_use]
    pub fn new(actions: &mut Actions, act: Ptr, id: &AnimatedId) -> Option<NlaStrip> {
        let mut strip = NlaStrip::new_for_action(actions, act, id)?;
        strip.set_initial_length(actions);
        Some(strip)
    }

    /// `BKE_nlastrip_new_for_slot`.
    #[must_use]
    pub fn new_for_slot(actions: &mut Actions, act: Ptr, slot: SlotHandle, id: &AnimatedId) -> Option<NlaStrip> {
        let mut strip = NlaStrip::new(actions, act, id)?;
        let used = strip.assign_action_slot(actions, slot, id);
        if used != SlotAssignment::Ok {
            return None;
        }
        strip.set_initial_length(actions);
        Some(strip)
    }

    pub(crate) fn action_use(&mut self) -> ActionUse<'_> {
        ActionUse {
            action: &mut self.act,
            slot_handle: &mut self.action_slot_handle,
            last_slot_identifier: &mut self.last_slot_identifier,
        }
    }

    /// `animrig::nla::assign_action`: an Action with a single slot that fits gets that one, even
    /// when nothing else says so.
    pub fn assign_action(&mut self, actions: &mut Actions, act: Ptr, id: &AnimatedId) -> bool {
        if !generic_assign_action(actions, id, act, self.action_use()) {
            return false;
        }
        if self.action_slot_handle == SLOT_UNASSIGNED
            && let Some([slot]) = actions.get(act).map(|a| a.slots.as_slice())
            && slot.is_suitable_for(id)
        {
            let handle = slot.handle;
            self.assign_action_slot(actions, handle, id);
        }
        true
    }

    /// `animrig::nla::assign_action_slot_handle`.
    pub fn assign_action_slot(&mut self, actions: &mut Actions, slot: SlotHandle, id: &AnimatedId) -> SlotAssignment {
        // A handle that isn't in the Action means no slot.
        let known = actions.get(self.act).is_some_and(|a| a.slot_for_handle(slot).is_some());
        generic_assign_action_slot(actions, id, if known { slot } else { SLOT_UNASSIGNED }, &mut self.action_use())
    }

    /// `BKE_nlastrip_recalculate_bounds_sync_action`, without moving the strips beside it
    /// (`nlastrip_recalculate_bounds` in [`recalculate_bounds`] does).
    pub(crate) fn sync_action_range(&mut self, actions: &Actions) {
        if self.kind != NLASTRIP_TYPE_CLIP {
            return;
        }
        let prev_actstart = self.actstart;
        self.set_action_range(actions);
        self.start += (self.actstart - prev_actstart) * self.scale;
        self.recalculate_end();
    }

    /// The end that follows from the start, the Action's length, the scale and the repeats.
    fn recalculate_end(&mut self) {
        let mapping = self.scale * self.repeat;
        if !is_eqf(mapping, 0.0) {
            self.end = (self.clip_length() * mapping) + self.start;
        }
    }

    /// `BKE_nlastrip_recalculate_blend`: the blending in and out fit the strip.
    pub fn recalculate_blend(&mut self) {
        if self.blendin == 0.0 && self.blendout == 0.0 {
            return;
        }
        let strip_len = f64::from(self.end - self.start);
        let (mut blend_in, mut blend_out) = (f64::from(self.blendin), f64::from(self.blendout));
        // The maximum blend-in is the length that is left beside the blend-out.
        let blend_in_max = (strip_len - blend_out).max(0.0);
        let clamp = |v: f64, max: f64| {
            if v < 0.0 {
                0.0
            } else if v > max {
                max
            } else {
                v
            }
        };
        blend_in = clamp(blend_in, blend_in_max);
        blend_out = clamp(blend_out, strip_len - blend_in);
        (self.blendin, self.blendout) = (blend_in as f32, blend_out as f32);
    }

    /// `BKE_nlastrip_validate_fcurves`: F-Curves for what is animated on the strip itself.
    pub fn validate_fcurves(&mut self, auto_smoothing: i8, handle: u8, ipo: i8) {
        let new = |path: &str| FCurve {
            flag: FCURVE_VISIBLE | FCURVE_SELECTED,
            auto_smoothing,
            rna_path: path.to_owned(),
            ..FCurve::new()
        };
        if self.has(NLASTRIP_FLAG_USR_INFLUENCE) && fcurve_find(&self.fcurves, "influence", 0).is_none() {
            // With a key of the current influence.
            let mut key: BezTriple = bytemuck::Zeroable::zeroed();
            key.vec[1] = [self.start, self.influence, 0.0];
            (key.h1, key.h2, key.ipo) = (handle, handle, ipo);
            self.fcurves.push(FCurve { bezt: vec![key], ..new("influence") });
        }
        if self.has(NLASTRIP_FLAG_USR_TIME) && fcurve_find(&self.fcurves, "strip_time", 0).is_none() {
            self.fcurves.push(new("strip_time"));
        }
    }

    /// `BKE_nlastrip_controlcurve_remove`.
    pub fn controlcurve_remove(&mut self, index: usize) -> bool {
        let flag = match self.fcurves.get(index).map(|f| f.rna_path.as_str()) {
            Some("strip_time") => NLASTRIP_FLAG_USR_TIME,
            Some("influence") => NLASTRIP_FLAG_USR_INFLUENCE,
            _ => return false,
        };
        self.flag &= !flag;
        self.fcurves.remove(index);
        true
    }

    /// `BKE_nlastrip_distance_to_frame`.
    #[must_use]
    pub fn distance_to_frame(&self, frame: f32) -> f32 {
        if frame < self.start {
            self.start - frame
        } else if self.end < frame {
            frame - self.end
        } else {
            0.0
        }
    }

    /// `BKE_nlastrip_within_bounds`.
    #[must_use]
    pub fn within_bounds(&self, min: f32, max: f32) -> bool {
        let strip_len = self.end - self.start;
        let bounds_len = (max - min).abs();
        if is_eqf(strip_len, 0.0) || is_eqf(bounds_len, 0.0) {
            return false;
        }
        // `IN_RANGE`: between, in either order.
        let within = |x: f32, a: f32, b: f32| if a < b { a < x && x < b } else { b < x && x < a };
        if strip_len < bounds_len && !(within(self.start, min, max) || within(self.end, min, max)) {
            return false;
        }
        if strip_len > bounds_len && !(within(min, self.start, self.end) || within(max, self.start, self.end)) {
            return false;
        }
        true
    }
}

/// `BKE_nla_clip_length_ensure_nonzero`.
pub fn clip_length_ensure_nonzero(actstart: f32, actend: &mut f32) {
    if *actend <= actstart {
        *actend = actstart + 1.0;
    }
}

// Lists of strips.

/// `BKE_nlastrips_has_space`.
#[must_use]
pub fn nlastrips_has_space(strips: &[NlaStrip], start: f32, end: f32) -> bool {
    if is_eqf(start, end) {
        return false;
    }
    let (start, end) = if start > end { (end, start) } else { (start, end) };
    for strip in strips {
        // The strip past the end: there is space before it.
        if strip.start >= end {
            return true;
        }
        if strip.end > start || strip.end > end {
            return false;
        }
    }
    true
}

/// `BKE_nlastrips_sort_strips`.
pub fn nlastrips_sort_strips(strips: &mut [NlaStrip]) {
    strips.sort_by(|a, b| a.start.total_cmp(&b.start));
}

/// `BKE_nlastrips_add_strip_unsafe`: puts a strip in its place, without looking for space; its
/// index.
pub fn nlastrips_add_strip_unsafe(strips: &mut Vec<NlaStrip>, strip: NlaStrip) -> usize {
    let at = strips.iter().position(|s| s.start >= strip.start).unwrap_or(strips.len());
    strips.insert(at, strip);
    at
}

/// `BKE_nlastrips_add_strip`: gives the strip back when there is no space for it.
pub fn nlastrips_add_strip(strips: &mut Vec<NlaStrip>, strip: NlaStrip) -> Result<usize, Box<NlaStrip>> {
    if nlastrips_has_space(strips, strip.start, strip.end) {
        Ok(nlastrips_add_strip_unsafe(strips, strip))
    } else {
        Err(Box::new(strip))
    }
}

/// `BKE_nlastrips_make_metas`: puts every run of selected strips into a meta strip.
pub fn nlastrips_make_metas(strips: &mut Vec<NlaStrip>, is_temp: bool) {
    let mut out: Vec<NlaStrip> = Vec::with_capacity(strips.len());
    let mut open = false;
    for strip in strips.drain(..) {
        if !strip.has(NLASTRIP_FLAG_SELECT) {
            open = false;
            out.push(strip);
            continue;
        }
        if !open {
            out.push(NlaStrip {
                kind: NLASTRIP_TYPE_META,
                flag: NLASTRIP_FLAG_SELECT | if is_temp { NLASTRIP_FLAG_TEMP_META } else { 0 },
                repeat: 1.0,
                scale: 1.0,
                start: strip.start,
                ..NlaStrip::default()
            });
            open = true;
        }
        if let Some(meta) = out.last_mut() {
            meta.end = strip.end;
            meta.strips.push(strip);
        }
    }
    *strips = out;
}

/// `BKE_nlastrips_clear_metas`: puts what is in meta strips back in their place.
pub fn nlastrips_clear_metas(strips: &mut Vec<NlaStrip>, only_sel: bool, only_temp: bool) {
    let mut out = Vec::with_capacity(strips.len());
    for mut strip in strips.drain(..) {
        if strip.kind == NLASTRIP_TYPE_META
            && (!only_sel || strip.has(NLASTRIP_FLAG_SELECT))
            && (!only_temp || strip.has(NLASTRIP_FLAG_TEMP_META))
        {
            out.append(&mut strip.strips);
        } else {
            out.push(strip);
        }
    }
    *strips = out;
}

/// `BKE_nlameta_add_strip`: puts a strip into the meta strip at `meta`, which grows when there is
/// space beside it. Gives the strip back when it doesn't fit.
pub fn nlameta_add_strip(strips: &mut [NlaStrip], meta: usize, strip: NlaStrip) -> Result<(), Box<NlaStrip>> {
    let prev_end = meta.checked_sub(1).and_then(|i| strips.get(i)).map(|s| s.end);
    let next_start = strips.get(meta + 1).map(|s| s.start);
    let Some(m) = strips.get_mut(meta) else { return Err(Box::new(strip)) };
    if !nlastrips_has_space(&m.strips, strip.start, strip.end) {
        return Err(Box::new(strip));
    }
    if strip.start < m.start {
        if prev_end.is_none_or(|end| end <= strip.start) {
            m.start = strip.start;
            m.strips.insert(0, strip);
            return Ok(());
        }
        return Err(Box::new(strip));
    }
    if strip.end > m.end {
        if next_start.is_none_or(|start| start >= strip.end) {
            m.end = strip.end;
            m.strips.push(strip);
            return Ok(());
        }
        return Err(Box::new(strip));
    }
    nlastrips_add_strip(&mut m.strips, strip).map(|_| ())
}

/// `BKE_nlameta_flush_transforms`: after a meta strip was moved or scaled, so are its strips.
pub fn nlameta_flush_transforms(meta: &mut NlaStrip) {
    if meta.kind != NLASTRIP_TYPE_META {
        return;
    }
    let (Some(old_start), Some(old_end)) = (meta.strips.first().map(|s| s.start), meta.strips.last().map(|s| s.end))
    else {
        return;
    };
    let offset = meta.start - old_start;
    let old_len = old_end - old_start;
    let new_len = meta.end - meta.start;
    let scale_changed = !is_eqf(old_len, new_len);
    if is_eqf(old_start, meta.start) && is_eqf(old_end, meta.end) && !scale_changed {
        return;
    }

    for strip in &mut meta.strips {
        if scale_changed {
            // Keep the relative places, and give the strip a scale that fills its length.
            let (p1, p2) = if old_len != 0.0 {
                ((strip.start - old_start) / old_len, (strip.end - old_start) / old_len)
            } else {
                (0.0, 1.0)
            };
            strip.start = (p1 * new_len) + meta.start;
            strip.end = (p2 * new_len) + meta.start;
            let repeated_len = f64::from(strip.actend - strip.actstart) * f64::from(strip.repeat);
            strip.scale = (f64::from(strip.end - strip.start) / repeated_len) as f32;
        } else {
            strip.start += offset;
            strip.end += offset;
        }
    }
    for i in 0..meta.strips.len() {
        if scale_changed && let Some((start, end)) = meta.strips.get(i).map(|s| (s.start, s.end)) {
            // Again through the properties, which keep the strips beside it in mind.
            strip_set_start_frame(&mut meta.strips, i, start);
            strip_set_end_frame(&mut meta.strips, i, end);
        }
        if let Some(strip) = meta.strips.get_mut(i) {
            nlameta_flush_transforms(strip);
        }
    }
}

/// `BKE_nlastrip_compute_frame_from_previous_strip`: the earliest a strip can start.
#[must_use]
pub fn frame_from_previous_strip(strips: &[NlaStrip], i: usize) -> f32 {
    match i.checked_sub(1).and_then(|i| strips.get(i)) {
        None => MINAFRAMEF,
        Some(prev) if prev.kind == NLASTRIP_TYPE_TRANSITION => prev.start + MIN_LEN_THRESH,
        Some(prev) => prev.end,
    }
}

/// `BKE_nlastrip_compute_frame_to_next_strip`: the latest a strip can end.
#[must_use]
pub fn frame_to_next_strip(strips: &[NlaStrip], i: usize) -> f32 {
    match strips.get(i + 1) {
        None => MAXFRAMEF,
        Some(next) if next.kind == NLASTRIP_TYPE_TRANSITION => next.end - MIN_LEN_THRESH,
        Some(next) => next.start,
    }
}

/// `CLAMP` as the original writes it: no complaint about limits that are the wrong way round.
fn clamp(v: f32, min: f32, max: f32) -> f32 {
    if v < min {
        min
    } else if v > max {
        max
    } else {
        v
    }
}

/// `rna_NlaStrip_start_frame_set`.
pub fn strip_set_start_frame(strips: &mut [NlaStrip], i: usize, value: f32) {
    let (limit_prev, limit_next) = (frame_from_previous_strip(strips, i), frame_to_next_strip(strips, i));
    let Some(s) = strips.get_mut(i) else { return };
    s.start = clamp(value, limit_prev, limit_next);
    // Past the end, and no room for the end behind it.
    if s.start > s.end - MIN_LEN_THRESH && s.start + MIN_LEN_THRESH > limit_next {
        s.end = limit_next;
        s.start = s.end - MIN_LEN_THRESH;
    }
    // Keep transitions glued to the strip.
    let start = s.start;
    if let Some(prev) = i.checked_sub(1).and_then(|i| strips.get_mut(i)).filter(|p| p.kind == NLASTRIP_TYPE_TRANSITION)
    {
        prev.end = start;
    }
}

/// `rna_NlaStrip_end_frame_set`.
pub fn strip_set_end_frame(strips: &mut [NlaStrip], i: usize, value: f32) {
    let (limit_prev, limit_next) = (frame_from_previous_strip(strips, i), frame_to_next_strip(strips, i));
    let Some(s) = strips.get_mut(i) else { return };
    s.end = clamp(value, limit_prev, limit_next);
    if s.end < s.start + MIN_LEN_THRESH && s.end - MIN_LEN_THRESH < limit_prev {
        s.start = limit_prev;
        s.end = s.start + MIN_LEN_THRESH;
    }
    let end = s.end;
    if let Some(next) = strips.get_mut(i + 1).filter(|n| n.kind == NLASTRIP_TYPE_TRANSITION) {
        next.start = end;
    }
}

/// `nlastrip_fix_resize_overlaps`: after a strip changed its length, makes room on both sides.
fn fix_resize_overlaps(strips: &mut [NlaStrip], i: usize) {
    let Some((start, end)) = strips.get(i).map(|s| (s.start, s.end)) else { return };
    let shift = |rest: &mut [NlaStrip], offset: f32| {
        for s in rest {
            s.start += offset;
            s.end += offset;
        }
    };
    if let Some(rest) = strips.get_mut(i + 1..)
        && let Some(next) = rest.first_mut()
    {
        if next.kind == NLASTRIP_TYPE_TRANSITION {
            // The transition takes what is left, or goes with everything behind it when nothing is.
            if end <= next.start || end < next.end {
                next.start = end;
            } else {
                next.start = next.end - 1.0;
                let offset = (end - next.start).ceil();
                shift(rest, offset);
            }
        } else if end > next.start {
            let offset = (end - next.start).ceil();
            shift(rest, offset);
        }
    }
    if let Some(rest) = strips.get_mut(..i)
        && let Some(prev) = rest.last_mut()
    {
        if prev.kind == NLASTRIP_TYPE_TRANSITION {
            if start >= prev.end || start > prev.start {
                prev.end = start;
            } else {
                prev.end = prev.start + 1.0;
                let offset = (prev.end - start).ceil();
                shift(rest, -offset);
            }
        } else if start < prev.end {
            let offset = (prev.end - start).ceil();
            shift(rest, -offset);
        }
    }
}

/// `BKE_nlastrip_recalculate_bounds`: after the scale, the repeats or the Action's range of a strip
/// changed.
pub fn recalculate_bounds(strips: &mut [NlaStrip], i: usize) {
    if let Some(s) = strips.get_mut(i).filter(|s| s.kind == NLASTRIP_TYPE_CLIP) {
        s.recalculate_end();
        fix_resize_overlaps(strips, i);
    }
}

/// `BKE_nlastrip_recalculate_bounds_sync_action`: after the keys of a strip's Action changed.
pub fn recalculate_bounds_sync_action(strips: &mut [NlaStrip], i: usize, actions: &Actions) {
    if let Some(s) = strips.get_mut(i).filter(|s| s.kind == NLASTRIP_TYPE_CLIP) {
        s.sync_action_range(actions);
        fix_resize_overlaps(strips, i);
    }
}

/// `nlastrip_find_active`: the path of the active strip from this list on.
fn find_active_strip(strips: &[NlaStrip]) -> Option<StripPath> {
    strips.iter().enumerate().find_map(|(i, s)| {
        if s.has(NLASTRIP_FLAG_ACTIVE) {
            return Some(vec![i]);
        }
        let mut path = find_active_strip(&s.strips).filter(|_| s.kind == NLASTRIP_TYPE_META)?;
        path.insert(0, i);
        Some(path)
    })
}

/// `nlastrip_find_by_name`.
#[must_use]
pub fn nlastrip_find_by_name<'a>(strips: &'a [NlaStrip], name: &str) -> Option<&'a NlaStrip> {
    strips.iter().find_map(|s| {
        if s.name == name {
            return Some(s);
        }
        nlastrip_find_by_name(&s.strips, name).filter(|_| s.kind == NLASTRIP_TYPE_META)
    })
}

// Tracks.

/// `BKE_nlatrack_is_enabled`.
#[must_use]
pub fn nlatrack_is_enabled(adt_flag: i32, track: &NlaTrack) -> bool {
    if adt_flag & ADT_NLA_SOLO_TRACK != 0 {
        return track.flag & NLATRACK_SOLO != 0;
    }
    track.flag & NLATRACK_MUTED == 0
}

/// A name for the track at `i` that no other has.
fn nlatrack_unique_name(tracks: &mut [NlaTrack], i: usize, name: &str) {
    let name = uniquename(name, '.', |n| tracks.iter().enumerate().any(|(j, t)| j != i && t.name == n));
    if let Some(t) = tracks.get_mut(i) {
        t.name = name;
    }
}

/// `BKE_nlatrack_new_after` and `BKE_nlatrack_new_before`: a new track at `at`; where it went. Tracks
/// that are added to a library override (`is_liboverride`) go behind those that are not.
pub fn nlatrack_new_at(tracks: &mut Vec<NlaTrack>, at: usize, is_liboverride: bool) -> usize {
    let mut at = at.min(tracks.len());
    if is_liboverride {
        let foreign = |t: &NlaTrack| t.flag & NLATRACK_OVERRIDELIBRARY_LOCAL == 0;
        while tracks.get(at).is_some_and(foreign) {
            at += 1;
        }
    }
    let track = NlaTrack {
        flag: NLATRACK_SELECTED | NLATRACK_OVERRIDELIBRARY_LOCAL,
        index: i32::try_from(at).unwrap_or(0),
        ..NlaTrack::default()
    };
    tracks.insert(at, track);
    nlatrack_unique_name(tracks, at, "NlaTrack");
    at
}

/// `BKE_nlatrack_new_tail`.
pub fn nlatrack_new_tail(tracks: &mut Vec<NlaTrack>, is_liboverride: bool) -> usize {
    nlatrack_new_at(tracks, tracks.len(), is_liboverride)
}

/// `BKE_nlatrack_find_active`.
#[must_use]
pub fn nlatrack_find_active(tracks: &[NlaTrack]) -> Option<usize> {
    tracks.iter().position(|t| t.flag & NLATRACK_ACTIVE != 0)
}

/// `BKE_nlatrack_set_active`.
pub fn nlatrack_set_active(tracks: &mut [NlaTrack], active: Option<usize>) {
    for (i, t) in tracks.iter_mut().enumerate() {
        t.flag &= !NLATRACK_ACTIVE;
        if Some(i) == active {
            t.flag |= NLATRACK_ACTIVE;
        }
    }
}

/// `BKE_nlatrack_add_strip`: gives the strip back when the track is locked or has no space.
pub fn nlatrack_add_strip(track: &mut NlaTrack, strip: NlaStrip, is_liboverride: bool) -> Result<usize, Box<NlaStrip>> {
    if track.flag & NLATRACK_PROTECTED != 0 || (is_liboverride && track.flag & NLATRACK_OVERRIDELIBRARY_LOCAL == 0) {
        return Err(Box::new(strip));
    }
    nlastrips_add_strip(&mut track.strips, strip)
}

/// `BKE_nlatrack_has_space`.
#[must_use]
pub fn nlatrack_has_space(track: &NlaTrack, start: f32, end: f32) -> bool {
    track.flag & NLATRACK_PROTECTED == 0 && nlastrips_has_space(&track.strips, start, end)
}

/// `BKE_nlatrack_get_bounds`.
#[must_use]
pub fn nlatrack_get_bounds(track: &NlaTrack) -> Option<[f32; 2]> {
    Some([track.strips.first()?.start, track.strips.last()?.end])
}

/// `BKE_nlatracks_have_animated_strips`.
#[must_use]
pub fn nlatracks_have_animated_strips(tracks: &[NlaTrack]) -> bool {
    tracks.iter().flat_map(|t| &t.strips).any(|s| !s.fcurves.is_empty())
}

/// `nlastrip_get_endpoint_overlaps`: where strips of another track end and start within this one.
fn endpoint_overlaps(strip: &NlaStrip, track: &NlaTrack) -> (Option<f32>, Option<f32>) {
    let (mut start, mut end) = (None, None);
    for (i, s) in track.strips.iter().enumerate() {
        // Covered by a strip there: no overlaps that matter.
        if s.start <= strip.start && s.end >= strip.end {
            return (None, None);
        }
        if s.end < strip.start {
            continue;
        }
        if s.start > strip.end {
            break;
        }
        // Ends and starts that touch another strip are none.
        let next = track.strips.get(i + 1);
        let prev = i.checked_sub(1).and_then(|i| track.strips.get(i));
        if next.is_none_or(|n| !is_eqf(n.start, s.end)) && s.end > strip.start && s.end < strip.end {
            start = Some(s.end);
        }
        if prev.is_none_or(|p| !is_eqf(p.end, s.start)) && s.start < strip.end && s.start > strip.start {
            end = Some(s.start);
        }
    }
    (start, end)
}

/// `BKE_nla_validate_state`: after strips were moved: transitions fill the space between their
/// strips (or go), automatic blends follow the overlaps, blends fit.
pub fn validate_state(tracks: &mut [NlaTrack]) {
    for t in 0..tracks.len() {
        // `nlastrip_validate_transition_start_end`.
        let mut i = 0;
        while let Some(track) = tracks.get_mut(t)
            && i < track.strips.len()
        {
            let strips = &mut track.strips;
            let prev_end = i.checked_sub(1).and_then(|i| strips.get(i)).map(|s| s.end);
            let next_start = strips.get(i + 1).map(|s| s.start);
            let Some(s) = strips.get_mut(i) else { break };
            if s.kind == NLASTRIP_TYPE_TRANSITION {
                s.start = prev_end.unwrap_or(s.start);
                s.end = next_start.unwrap_or(s.end);
                if s.start >= s.end || prev_end.is_none() || next_start.is_none() {
                    strips.remove(i);
                    continue;
                }
            }

            // `BKE_nlastrip_validate_autoblends`.
            if s.has(NLASTRIP_FLAG_AUTO_BLENDS) && tracks.len() > 1 {
                let Some(s) = tracks.get(t).and_then(|t| t.strips.get(i)) else { break };
                let overlaps = |t: Option<usize>| {
                    t.and_then(|t| tracks.get(t)).map_or((None, None), |track| endpoint_overlaps(s, track))
                };
                let (ps, pe) = overlaps(t.checked_sub(1));
                let (ns, ne) = overlaps(Some(t + 1));
                let free_before = prev_end.is_none_or(|e| !is_eqf(e, s.start));
                let free_after = next_start.is_none_or(|n| !is_eqf(n, s.end));
                let blendin = ps.or(ns).filter(|_| free_before).map_or(0.0, |x| x - s.start);
                let blendout = pe.or(ne).filter(|_| free_after).map_or(0.0, |x| s.end - x);
                if let Some(s) = tracks.get_mut(t).and_then(|t| t.strips.get_mut(i)) {
                    (s.blendin, s.blendout) = (blendin, blendout);
                }
            }
            if let Some(s) = tracks.get_mut(t).and_then(|t| t.strips.get_mut(i)) {
                s.recalculate_blend();
            }
            i += 1;
        }
    }
}

// The whole of an ID's NLA.

/// What `AnimData` holds of the NLA.
#[derive(Clone, Default)]
pub struct Nla {
    pub tracks: Vec<NlaTrack>,
    /// The track and the strip that are tweaked.
    pub act_track: Option<usize>,
    pub actstrip: Option<StripPath>,
}

impl Nla {
    /// `BKE_nlastrip_find_active`, in a track.
    #[must_use]
    pub fn find_active_strip(&self, track: usize) -> Option<StripPath> {
        let mut path = find_active_strip(&self.tracks.get(track)?.strips)?;
        path.insert(0, track);
        Some(path)
    }

    /// `BKE_nlastrip_set_active`.
    pub fn set_active_strip(&mut self, active: &[usize]) {
        for (t, track) in self.tracks.iter_mut().enumerate() {
            for (i, strip) in track.strips.iter_mut().enumerate() {
                strip.flag &= !NLASTRIP_FLAG_ACTIVE;
                if active == [t, i] {
                    strip.flag |= NLASTRIP_FLAG_ACTIVE;
                }
            }
        }
    }

    /// `BKE_nlastrip_validate_name`: a name for a strip, which no other strip of the tracks has.
    pub fn validate_strip_name(&mut self, track: usize, strip: usize, actions: &Actions) {
        let Some(s) = self.tracks.get(track).and_then(|t| t.strips.get(strip)) else { return };
        let name = if s.name.is_empty() {
            match s.kind {
                NLASTRIP_TYPE_CLIP => {
                    let action = actions.get(s.act).and_then(|a| a.id_name.get(2..));
                    action.unwrap_or("<No Action>").to_owned()
                }
                NLASTRIP_TYPE_TRANSITION => "Transition".to_owned(),
                NLASTRIP_TYPE_META => "Meta".to_owned(),
                _ => "NLA Strip".to_owned(),
            }
        } else {
            s.name.clone()
        };
        let taken = |n: &str| {
            // The strip itself doesn't count.
            self.tracks
                .iter()
                .enumerate()
                .flat_map(|(t, track)| track.strips.iter().enumerate().map(move |(i, s)| ((t, i), s)))
                .any(|(at, s)| at != (track, strip) && s.name == n)
        };
        let name = uniquename(&name, '.', taken);
        if let Some(s) = self.tracks.get_mut(track).and_then(|t| t.strips.get_mut(strip)) {
            s.name = name;
        }
    }

    /// `nla_tweakmode_find_active`: the strip to tweak, and its track.
    fn find_active_for_tweakmode(&self) -> Option<(usize, StripPath)> {
        // The active track, else the last selected one.
        let track = nlatrack_find_active(&self.tracks)
            .or_else(|| self.tracks.iter().rposition(|t| t.flag & NLATRACK_SELECTED != 0))?;
        let path = self.find_active_strip(track).or_else(|| {
            let strips = &self.tracks.get(track)?.strips;
            let i = strips.iter().position(|s| s.has(NLASTRIP_FLAG_SELECT | NLASTRIP_FLAG_ACTIVE))?;
            Some(vec![track, i])
        })?;
        Some((track, path))
    }

    /// The flags of `BKE_nla_tweakmode_enter`: marks the tracks that are not evaluated meanwhile and
    /// the strips that play the same Action. Returns the strip's Action and slot.
    pub(crate) fn enter_tweakmode(&mut self, eval_upper_tracks: bool) -> Option<(Ptr, SlotHandle)> {
        let (track, path) = self.find_active_for_tweakmode()?;
        let strip = strip_at(&self.tracks, &path).filter(|s| !s.act.is_null())?;
        let (act, slot) = (strip.act, strip.action_slot_handle);
        for strip in self.tracks.iter_mut().flat_map(|t| &mut t.strips) {
            if strip.act == act {
                strip.flag |= NLASTRIP_FLAG_TWEAKUSER;
            } else {
                strip.flag &= !NLASTRIP_FLAG_TWEAKUSER;
            }
        }
        if let Some(strip) = strip_at_mut(&mut self.tracks, &path) {
            strip.flag &= !NLASTRIP_FLAG_TWEAKUSER;
        }
        // The strip's track is off (a copy of the strip is evaluated instead), and by default those
        // above it.
        let count = if eval_upper_tracks { 1 } else { usize::MAX };
        for t in self.tracks.iter_mut().skip(track).take(count) {
            t.flag |= NLATRACK_DISABLED;
        }
        (self.act_track, self.actstrip) = (Some(track), Some(path));
        Some((act, slot))
    }

    /// `BKE_nla_tweakmode_clear_flags`, without the one of the `AnimData`.
    pub(crate) fn clear_tweakmode_flags(&mut self) {
        for t in &mut self.tracks {
            t.flag &= !NLATRACK_DISABLED;
            for s in &mut t.strips {
                s.flag &= !NLASTRIP_FLAG_TWEAKUSER;
            }
        }
    }

    /// `nla_tweakmode_exit_sync_strip_lengths`: the keys of the tweaked Action may have changed.
    pub(crate) fn sync_strip_lengths(&mut self, actions: &Actions) {
        let Some(active) = self.actstrip.clone() else { return };
        let Some(act) = strip_at(&self.tracks, &active).map(|s| s.act).filter(|a| !a.is_null()) else { return };
        let sync = |strips: &mut [NlaStrip], i: usize| {
            if strips.get(i).is_some_and(|s| s.has(NLASTRIP_FLAG_SYNC_LENGTH) && s.act == act) {
                recalculate_bounds_sync_action(strips, i, actions);
            }
        };
        // First the one that was tweaked, which can be in a meta strip.
        if let Some((&i, parent)) = active.split_last() {
            match parent {
                [track] => {
                    if let Some(t) = self.tracks.get_mut(*track) {
                        sync(&mut t.strips, i);
                    }
                }
                _ => {
                    if let Some(meta) = strip_at_mut(&mut self.tracks, parent) {
                        sync(&mut meta.strips, i);
                    }
                }
            }
        }
        for t in &mut self.tracks {
            for i in 0..t.strips.len() {
                sync(&mut t.strips, i);
            }
        }
    }

    /// `BKE_nla_action_slot_is_stashed`.
    #[must_use]
    pub fn action_slot_is_stashed(&self, act: Ptr, slot: SlotHandle) -> bool {
        let stashes = self.tracks.iter().filter(|t| t.name.contains(STASH_TRACK_NAME));
        stashes.flat_map(|t| &t.strips).any(|s| s.act == act && s.action_slot_handle == slot)
    }

    /// `BKE_nla_blend_read_data`.
    #[must_use]
    pub fn read(r: &IdReader<'_>, adt: &dna::AnimData) -> Nla {
        let mut nla = Nla::default();
        for (t, (ptr, track)) in r.list::<dna::NlaTrack>(adt.nla_tracks).into_iter().enumerate() {
            if ptr == adt.act_track {
                nla.act_track = Some(t);
            }
            let mut active = None;
            let strips = read_strips(r, track.strips, adt.actstrip, &mut active);
            if let Some(mut path) = active {
                path.insert(0, t);
                nla.actstrip = Some(path);
            }
            nla.tracks.push(NlaTrack {
                strips,
                flag: track.flag,
                index: track.index,
                name: str_of(&track.name).into_owned(),
            });
        }
        nla
    }
}

/// `STASH_TRACK_NAME`.
pub const STASH_TRACK_NAME: &str = "[Action Stash]";

/// `blend_data_read_nla_strips`. `active` becomes the path of the strip that was at `actstrip`.
fn read_strips(r: &IdReader<'_>, list: ListBase, actstrip: Ptr, active: &mut Option<StripPath>) -> Vec<NlaStrip> {
    let mut out = Vec::new();
    for (i, (ptr, s)) in r.list::<dna::NlaStrip>(list).into_iter().enumerate() {
        if ptr == actstrip {
            *active = Some(vec![i]);
        }
        let mut inner = None;
        let strips = read_strips(r, s.strips, actstrip, &mut inner);
        if let Some(mut path) = inner {
            path.insert(0, i);
            *active = Some(path);
        }
        out.push(NlaStrip {
            strips,
            act: s.act,
            action_slot_handle: s.action_slot_handle,
            last_slot_identifier: str_of(&s.last_slot_identifier).into_owned(),
            fcurves: fcurves_read(r, s.fcurves),
            modifiers: fmodifiers_read(r, s.modifiers),
            name: str_of(&s.name).into_owned(),
            influence: s.influence,
            strip_time: s.strip_time,
            start: s.start,
            end: s.end,
            actstart: s.actstart,
            actend: s.actend,
            repeat: s.repeat,
            scale: s.scale,
            blendin: s.blendin,
            blendout: s.blendout,
            blendmode: s.blendmode,
            extendmode: s.extendmode,
            kind: s.r#type,
            flag: s.flag,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // After source/blender/blenkernel/intern/nla_test.cc.

    fn strip(start: f32, end: f32) -> NlaStrip {
        NlaStrip { start, end, actstart: start, actend: end, scale: 1.0, repeat: 1.0, ..NlaStrip::default() }
    }

    fn bounds(strips: &[NlaStrip]) -> Vec<(f32, f32)> {
        strips.iter().map(|s| (s.start, s.end)).collect()
    }

    #[test]
    fn blends_fit_their_strip() {
        let blend = |start: f32, end: f32, blendin: f32, blendout: f32| {
            let mut s = NlaStrip { blendin, blendout, ..strip(start, end) };
            s.recalculate_blend();
            (s.blendin, s.blendout)
        };
        // Longer than the strip: the blend-out wins.
        assert_eq!(blend(0.0, 1.0, 10.0, 0.0), (1.0, 0.0));
        assert_eq!(blend(0.0, 1.0, 0.0, 10.0), (0.0, 1.0));
        assert_eq!(blend(0.0, 10.0, 8.0, 4.0), (6.0, 4.0));
        assert_eq!(blend(0.0, 10.0, 2.0, 3.0), (2.0, 3.0));
        assert_eq!(blend(0.0, 10.0, 0.0, 0.0), (0.0, 0.0));
    }

    #[test]
    fn strips_go_where_there_is_space() {
        let mut strips = vec![];
        assert!(nlastrips_add_strip(&mut strips, strip(10.0, 20.0)).is_ok());
        assert!(nlastrips_add_strip(&mut strips, strip(0.0, 10.0)).is_ok());
        assert!(nlastrips_add_strip(&mut strips, strip(30.0, 40.0)).is_ok());
        assert!(nlastrips_add_strip(&mut strips, strip(15.0, 25.0)).is_err());
        assert!(nlastrips_add_strip(&mut strips, strip(20.0, 30.0)).is_ok());
        assert!(!nlastrips_has_space(&strips, 5.0, 5.0));
        assert_eq!(bounds(&strips), [(0.0, 10.0), (10.0, 20.0), (20.0, 30.0), (30.0, 40.0)]);
    }

    #[test]
    fn metas_hold_runs_of_selected_strips() {
        let mut strips: Vec<NlaStrip> = (0..4).map(|i| strip(i as f32 * 10.0, i as f32 * 10.0 + 5.0)).collect();
        for i in [0, 1, 3] {
            strips[i].flag |= NLASTRIP_FLAG_SELECT;
        }
        nlastrips_make_metas(&mut strips, false);
        assert_eq!(bounds(&strips), [(0.0, 15.0), (20.0, 25.0), (30.0, 35.0)]);
        assert_eq!(strips[0].strips.len(), 2);
        // A strip that fits in front of the next goes into the meta, which grows.
        assert!(nlameta_add_strip(&mut strips, 0, strip(16.0, 19.0)).is_ok());
        assert!(nlameta_add_strip(&mut strips, 0, strip(19.0, 22.0)).is_err());
        assert_eq!((strips[0].end, strips[0].strips.len()), (19.0, 3));
        // Half as long: so are the strips in it.
        (strips[0].start, strips[0].end) = (100.0, 109.5);
        nlameta_flush_transforms(&mut strips[0]);
        for (got, want) in bounds(&strips[0].strips).iter().zip([(100.0f32, 102.5f32), (105.0, 107.5), (108.0, 109.5)])
        {
            assert!((got.0 - want.0).abs() < 1e-4 && (got.1 - want.1).abs() < 1e-4, "{got:?} instead of {want:?}");
        }
        assert!((strips[0].strips[0].scale - 0.5).abs() < 1e-5);
        nlastrips_clear_metas(&mut strips, false, false);
        assert_eq!(strips.len(), 5);
    }

    #[test]
    fn a_longer_strip_pushes_the_others() {
        let mut strips = vec![strip(0.0, 10.0), strip(10.0, 20.0), strip(25.0, 30.0)];
        strips[0].repeat = 1.75;
        recalculate_bounds(&mut strips, 0);
        assert_eq!(bounds(&strips), [(0.0, 17.5), (18.0, 28.0), (33.0, 38.0)]);
    }

    #[test]
    fn transitions_stay_between_their_strips() {
        let transition = NlaStrip { kind: NLASTRIP_TYPE_TRANSITION, ..strip(10.0, 15.0) };
        let mut tracks = [
            NlaTrack {
                strips: vec![strip(0.0, 8.0), transition.clone(), strip(20.0, 30.0), transition],
                ..NlaTrack::default()
            },
            NlaTrack {
                strips: vec![NlaStrip { flag: NLASTRIP_FLAG_AUTO_BLENDS, ..strip(5.0, 25.0) }],
                ..NlaTrack::default()
            },
        ];
        validate_state(&mut tracks);
        assert_eq!(
            bounds(&tracks[0].strips),
            [(0.0, 8.0), (8.0, 20.0), (20.0, 30.0)],
            "the last one had nothing to blend to"
        );
        // The overlaps: to the end of the first strip is joined by the transition, so there is none.
        assert_eq!((tracks[1].strips[0].blendin, tracks[1].strips[0].blendout), (0.0, 0.0));
        tracks[0].strips.remove(1);
        validate_state(&mut tracks);
        assert_eq!((tracks[1].strips[0].blendin, tracks[1].strips[0].blendout), (3.0, 5.0));
    }

    #[test]
    fn times_in_and_out_of_a_strip() {
        let s = NlaStrip {
            start: 10.0,
            end: 50.0,
            actstart: 1.0,
            actend: 11.0,
            scale: 2.0,
            repeat: 2.0,
            ..NlaStrip::default()
        };
        assert_eq!(s.get_frame(10.0, TimeConvert::Eval), 1.0);
        assert_eq!(s.get_frame(20.0, TimeConvert::Eval), 6.0);
        assert_eq!(s.get_frame(30.0, TimeConvert::Eval), 1.0, "the second time");
        assert_eq!(s.get_frame(50.0, TimeConvert::Eval), 11.0, "the last frame");
        assert_eq!(s.get_frame(6.0, TimeConvert::Map), 20.0);
        assert_eq!(s.get_frame(20.0, TimeConvert::Unmap), 6.0);
        let r = NlaStrip { flag: NLASTRIP_FLAG_REVERSE, ..s };
        assert_eq!(r.get_frame(10.0, TimeConvert::Eval), 11.0);
        assert_eq!(r.get_frame(50.0, TimeConvert::Eval), 1.0);
    }
}
