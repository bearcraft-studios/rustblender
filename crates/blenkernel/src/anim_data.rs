// SPDX-FileCopyrightText: 2009 Blender Authors, Joshua Leung. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/anim_data.cc (v5.3.1), with the parts of nla.cc and
// source/blender/animrig/intern/action.cc that change an ID's `AnimData`.

//! The animation an ID has: its Action and slot, its NLA tracks, its drivers.
//!
//! What goes over all IDs of a file (finding the users of a slot, drivers that point at an ID)
//! takes those IDs' `AnimData` from the caller; there is no list of all data yet.

use crate::action::{
    ActionUse, Actions, AnimatedId, SLOT_UNASSIGNED, SlotAssignment, SlotHandle, generic_assign_action,
    generic_assign_action_slot,
};
use crate::anim_enums::*;
use crate::fcurve::{FCurve, fcurves_read};
use crate::id_read::IdReader;
use crate::nla::{
    Nla, NlaStrip, nlatrack_add_strip, nlatrack_new_at, nlatrack_new_tail, nlatrack_set_active, strip_at,
};
use crate::nla::{STASH_TRACK_NAME, TimeConvert, strip_at_mut};
use blenlib::string_utils::uniquename;
use blenloader::BlockRef;
use dna::{Ptr, str_of};

/// `AnimOverride`: a value that goes over the animation.
#[derive(Debug, Clone, Default)]
pub struct AnimOverride {
    pub rna_path: String,
    pub array_index: i32,
    pub value: f32,
}

/// `AnimData`.
#[derive(Clone, Default)]
pub struct AnimData {
    pub action: Ptr,
    pub slot_handle: SlotHandle,
    pub last_slot_identifier: String,
    /// The Action from before an NLA strip was tweaked.
    pub tmpact: Ptr,
    pub tmp_slot_handle: SlotHandle,
    pub tmp_last_slot_identifier: String,
    pub nla: Nla,
    pub drivers: Vec<FCurve>,
    pub overrides: Vec<AnimOverride>,
    /// `eAnimData_Flag`.
    pub flag: i32,
    /// How the Action goes on top of the NLA: as a strip has it.
    pub act_blendmode: i16,
    pub act_extendmode: i16,
    pub act_influence: f32,
}

impl AnimData {
    /// `BKE_animdata_ensure_id`: what a new one is like.
    #[must_use]
    pub fn new() -> AnimData {
        AnimData { act_influence: 1.0, ..AnimData::default() }
    }

    /// `BKE_animdata_blend_read_data`: the `AnimData` of an ID block, when it has one.
    #[must_use]
    pub fn read(block: BlockRef<'_>) -> Option<AnimData> {
        // `IdAdtTemplate`: every ID that can be animated has the pointer right after its `ID`.
        let ptr = block.first()?.ptr("adt")?;
        AnimData::read_dna(&IdReader::new(block), Ptr(ptr))
    }

    /// The `AnimData` at an address of an ID's data.
    #[must_use]
    pub fn read_dna(r: &IdReader<'_>, at: Ptr) -> Option<AnimData> {
        let adt = r.one::<dna::AnimData>(at)?;
        let overrides = r.list::<dna::AnimOverride>(adt.overrides);
        Some(AnimData {
            action: adt.action,
            slot_handle: adt.slot_handle,
            last_slot_identifier: str_of(&adt.last_slot_identifier).into_owned(),
            tmpact: adt.tmpact,
            tmp_slot_handle: adt.tmp_slot_handle,
            tmp_last_slot_identifier: str_of(&adt.tmp_last_slot_identifier).into_owned(),
            nla: Nla::read(r, &adt),
            drivers: fcurves_read(r, adt.drivers),
            overrides: overrides
                .iter()
                .map(|(_, o)| AnimOverride {
                    rna_path: r.string(o.rna_path),
                    array_index: o.array_index,
                    value: o.value,
                })
                .collect(),
            flag: adt.flag,
            act_blendmode: adt.act_blendmode,
            act_extendmode: adt.act_extendmode,
            act_influence: adt.act_influence,
        })
    }

    fn has(&self, flag: i32) -> bool {
        self.flag & flag != 0
    }

    fn action_use(&mut self) -> ActionUse<'_> {
        ActionUse {
            action: &mut self.action,
            slot_handle: &mut self.slot_handle,
            last_slot_identifier: &mut self.last_slot_identifier,
        }
    }

    /// `convert_legacy_action_assignments`: files from before 4.4 have Actions without slots; every
    /// use of one gets the slot it was given. After [`Actions::read`].
    pub fn assign_legacy_slots(&mut self, actions: &mut Actions, id: &AnimatedId) {
        fn assign(actions: &mut Actions, id: &AnimatedId, mut used: ActionUse<'_>) {
            let Some(action) = actions.get(*used.action) else { return };
            if *used.slot_handle != SLOT_UNASSIGNED || action.slots.is_empty() {
                return;
            }
            *used.last_slot_identifier = format!("{}Legacy Slot", id.name.get(..2).unwrap_or("XX"));
            if let Some(slot) = action.slot_for_autoassign(id, used.last_slot_identifier) {
                generic_assign_action_slot(actions, id, slot, &mut used);
            }
        }
        assign(actions, id, self.action_use());
        let tmp = ActionUse {
            action: &mut self.tmpact,
            slot_handle: &mut self.tmp_slot_handle,
            last_slot_identifier: &mut self.tmp_last_slot_identifier,
        };
        assign(actions, id, tmp);
        for t in &mut self.nla.tracks {
            AnimData::each_strip(&mut t.strips, &mut |s| assign(actions, id, s.action_use()));
        }
    }

    /// `foreach_strip_adt`, on a list and what is in its meta strips.
    fn each_strip(strips: &mut [NlaStrip], f: &mut impl FnMut(&mut NlaStrip)) {
        for s in strips {
            f(s);
            AnimData::each_strip(&mut s.strips, f);
        }
    }

    /// `BKE_animdata_action_editable`: not while a strip is tweaked.
    #[must_use]
    pub fn action_editable(&self) -> bool {
        !(self.has(ADT_NLA_EDIT_ON) || self.nla.actstrip.is_some() || !self.tmpact.is_null())
    }

    /// `assign_action`. `action` may be null, for none.
    pub fn assign_action(&mut self, actions: &mut Actions, id: &AnimatedId, action: Ptr) -> bool {
        self.action_editable() && generic_assign_action(actions, id, action, self.action_use())
    }

    /// `assign_action_slot`.
    pub fn assign_action_slot(&mut self, actions: &mut Actions, id: &AnimatedId, slot: SlotHandle) -> SlotAssignment {
        generic_assign_action_slot(actions, id, slot, &mut self.action_use())
    }

    /// `assign_action_ensure_slot_for_keying`: makes the ID use this Action with a slot that is for
    /// it, a new one when there is none; the slot.
    pub fn assign_action_ensure_slot_for_keying(
        &mut self,
        actions: &mut Actions,
        id: &AnimatedId,
        action: Ptr,
    ) -> Option<SlotHandle> {
        let a = actions.get_mut(action)?;
        let same = self.action == action;
        // Without a slot in the same Action, the user said so: don't look for one by its name.
        let mut slot = if same {
            a.slot_for_handle(self.slot_handle).map(|s| s.handle)
        } else {
            a.slot_for_autoassign(id, &self.last_slot_identifier)
        };
        // A single slot for any type of ID is meant to be used.
        if slot.is_none()
            && let [only] = a.slots.as_slice()
            && !only.has_idtype()
        {
            slot = Some(only.handle);
        }
        let slot = slot
            .filter(|&s| a.slot_for_handle(s).is_some_and(|s| s.is_suitable_for(id)))
            .unwrap_or_else(|| a.slot_add_for_id(id, &self.last_slot_identifier));
        if !same && !self.assign_action(actions, id, action) {
            return None;
        }
        if self.slot_handle != slot && self.assign_action_slot(actions, id, slot) != SlotAssignment::Ok {
            return None;
        }
        Some(slot)
    }

    /// `prop_is_animated`.
    #[must_use]
    pub fn prop_is_animated(&self, actions: &Actions, rna_path: &str, array_index: i32) -> bool {
        actions
            .get(self.action)
            .and_then(|a| a.channelbag_for_slot(self.slot_handle))
            .is_some_and(|b| b.fcurve_find(rna_path, array_index).is_some())
    }

    // The NLA.

    /// `BKE_nla_tweakedit_remap`: a time in the scene as one in the tweaked strip's Action, or the
    /// other way round. Without a tweaked strip they are the same.
    #[must_use]
    pub fn nla_tweakedit_remap(&self, cframe: f32, mode: TimeConvert) -> f32 {
        if !self.has(ADT_NLA_EDIT_ON) || self.has(ADT_NLA_EDIT_NOMAP) {
            return cframe;
        }
        let active = self.nla.actstrip.clone().or_else(|| {
            let track = self.nla.act_track.or_else(|| crate::nla::nlatrack_find_active(&self.nla.tracks))?;
            self.nla.find_active_strip(track)
        });
        match active.and_then(|path| strip_at(&self.nla.tracks, &path)) {
            // A strip with a time of its own can't be turned around.
            Some(strip) if strip.flag & NLASTRIP_FLAG_USR_TIME == 0 => strip.get_frame(cframe, mode),
            _ => cframe,
        }
    }

    /// `BKE_nlastack_add_strip`: a strip for the ID's Action on the last track, or on a new one
    /// above; where it is.
    pub fn nlastack_add_strip(
        &mut self,
        actions: &mut Actions,
        id: &AnimatedId,
        is_liboverride: bool,
    ) -> Option<[usize; 2]> {
        let mut strip = NlaStrip::new_for_slot(actions, self.action, self.slot_handle, id)?;
        let tracks = &mut self.nla.tracks;
        let mut at = None;
        if let Some(i) = tracks.len().checked_sub(1)
            && let Some(last) = tracks.get_mut(i)
        {
            match nlatrack_add_strip(last, strip, is_liboverride) {
                Ok(s) => {
                    self.nla.validate_strip_name(i, s, actions);
                    return Some([i, s]);
                }
                Err(back) => strip = *back,
            }
        }
        let t = nlatrack_new_tail(tracks, is_liboverride);
        nlatrack_set_active(tracks, Some(t));
        if let Some(track) = tracks.get_mut(t) {
            at = nlatrack_add_strip(track, strip, is_liboverride).ok();
            // Named after the Action.
            if let Some(name) = actions.get(self.action).and_then(|a| a.id_name.get(2..)) {
                name.clone_into(&mut track.name);
            }
        }
        let s = at?;
        self.nla.validate_strip_name(t, s, actions);
        Some([t, s])
    }

    /// `BKE_nla_action_pushdown`: the Action becomes a strip on the NLA, with the same effect.
    pub fn nla_action_pushdown(&mut self, actions: &mut Actions, id: &AnimatedId, is_liboverride: bool) -> bool {
        let Some([t, s]) = self.nlastack_add_strip(actions, id, is_liboverride) else { return false };
        self.assign_action(actions, id, Ptr::NULL);
        let (blendmode, influence, extendmode) = (self.act_blendmode, self.act_influence, self.act_extendmode);
        if let Some(strip) = strip_at_mut(&mut self.nla.tracks, &[t, s]) {
            (strip.blendmode, strip.influence, strip.extendmode) = (blendmode, influence, extendmode);
            if influence < 1.0 {
                // It would be 1 without an F-Curve of its own.
                strip.flag |= NLASTRIP_FLAG_USR_INFLUENCE;
                strip.validate_fcurves(FCURVE_SMOOTH_CONT_ACCEL, HD_AUTO_ANIM, BEZT_IPO_BEZ);
            }
        }
        self.nla.set_active_strip(&[t, s]);
        true
    }

    /// `BKE_nla_action_stash`: keeps the Action on a muted, locked track.
    pub fn nla_action_stash(&mut self, actions: &mut Actions, id: &AnimatedId, is_liboverride: bool) -> bool {
        if self.action.is_null() || self.nla.action_slot_is_stashed(self.action, self.slot_handle) {
            return false;
        }
        let Some(mut strip) = NlaStrip::new_for_slot(actions, self.action, self.slot_handle, id) else { return false };
        strip.flag &= !(NLASTRIP_FLAG_SELECT | NLASTRIP_FLAG_ACTIVE);
        strip.flag |= NLASTRIP_FLAG_SYNC_LENGTH;
        // Above the last stash, or under everything.
        let tracks = &mut self.nla.tracks;
        let prev = tracks.iter().rposition(|t| t.name.contains(STASH_TRACK_NAME));
        let t = nlatrack_new_at(tracks, prev.map_or(0, |p| p + 1), is_liboverride);
        nlatrack_set_active(tracks, Some(t));
        let name = uniquename(STASH_TRACK_NAME, '.', |n| {
            tracks.iter().enumerate().any(|(i, track)| i != t && track.name == n)
        });
        if let Some(track) = tracks.get_mut(t) {
            track.name = name;
            track.strips.push(strip);
            track.flag |= NLATRACK_MUTED | NLATRACK_PROTECTED;
        }
        self.nla.validate_strip_name(t, 0, actions);
        true
    }

    /// `BKE_nla_tweakmode_enter`: the active strip's Action becomes the ID's, to be edited, until
    /// [`AnimData::nla_tweakmode_exit`].
    pub fn nla_tweakmode_enter(&mut self, actions: &mut Actions, id: &AnimatedId) -> bool {
        if self.nla.tracks.is_empty() {
            return false;
        }
        if self.has(ADT_NLA_EDIT_ON) {
            return true;
        }
        let before = (self.action, self.slot_handle);
        let last_slot = self.last_slot_identifier.clone();
        self.nla.actstrip = None;
        let Some((act, slot)) = self.nla.enter_tweakmode(self.has(ADT_NLA_EVAL_UPPER_TRACKS)) else {
            return false;
        };
        generic_assign_action(actions, id, act, self.action_use());
        let known = actions.get(act).is_some_and(|a| a.slot_for_handle(slot).is_some());
        self.assign_action_slot(actions, id, if known { slot } else { SLOT_UNASSIGNED });
        // Put the Action and the slot the ID had aside.
        (self.tmpact, self.tmp_slot_handle) = before;
        if !before.0.is_null() {
            let name = actions.get(before.0).and_then(|a| a.slot_for_handle(before.1)).map(|s| s.identifier.clone());
            self.tmp_last_slot_identifier = name.unwrap_or(last_slot);
        }
        self.flag |= ADT_NLA_EDIT_ON;
        true
    }

    /// `BKE_nla_tweakmode_exit`.
    pub fn nla_tweakmode_exit(&mut self, actions: &mut Actions, id: &AnimatedId) {
        if !self.has(ADT_NLA_EDIT_ON) {
            return;
        }
        if !self.action.is_null() {
            // The slot may have been changed while tweaking.
            let slot = self.slot_handle;
            if let Some(strip) = self.nla.actstrip.as_ref().and_then(|path| strip_at_mut(&mut self.nla.tracks, path))
                && strip.action_slot_handle != slot
            {
                strip.assign_action_slot(actions, slot, id);
            }
            generic_assign_action(actions, id, Ptr::NULL, self.action_use());
        }
        self.nla.sync_strip_lengths(actions);

        // `nla_tweakmode_exit_nofollowptr`.
        self.nla.clear_tweakmode_flags();
        self.flag &= !ADT_NLA_EDIT_ON;
        self.action = std::mem::take(&mut self.tmpact);
        self.slot_handle = std::mem::replace(&mut self.tmp_slot_handle, SLOT_UNASSIGNED);
        self.last_slot_identifier.clone_from(&self.tmp_last_slot_identifier);
        (self.nla.act_track, self.nla.actstrip) = (None, None);
    }

    // Paths.

    /// `BKE_animdata_fix_paths`: after something was renamed, F-Curves and drivers follow it.
    /// `prefix` is the path up to the name (`pose.bones`); `verify` says whether a path leads
    /// somewhere, so that only those that don't are changed (`None` changes all).
    pub fn fix_paths(
        &mut self,
        actions: &mut Actions,
        prefix: &str,
        old_name: &str,
        new_name: &str,
        verify: Option<&dyn Fn(&str) -> bool>,
    ) {
        let (old_key, new_key) = (quoted_key(old_name), quoted_key(new_name));
        let fix = |fcurves: &mut [FCurve]| {
            for f in fcurves {
                if let Some(path) = rna_path_rename_fix(prefix, &old_key, &new_key, &f.rna_path, verify) {
                    f.rna_path = path;
                }
            }
        };
        for (act, slot) in self.used_actions() {
            if let Some(bag) = actions.get_mut(act).and_then(|a| a.channelbag_for_slot_mut(slot)) {
                fix(&mut bag.fcurves);
            }
        }
        fix(&mut self.drivers);
    }

    /// `driver_target_path_fix`: the targets of this ID's drivers that point at the ID `owner`,
    /// where something was renamed.
    pub fn fix_driver_targets(&mut self, owner: Ptr, prefix: &str, old_name: &str, new_name: &str) {
        let (old_key, new_key) = (quoted_key(old_name), quoted_key(new_name));
        let variables = self.drivers.iter_mut().filter_map(|f| f.driver.as_mut()).flat_map(|d| &mut d.variables);
        for t in variables.flat_map(|v| &mut v.targets).filter(|t| t.id == owner) {
            if let Some(path) = rna_path_rename_fix(prefix, &old_key, &new_key, &t.rna_path, None) {
                t.rna_path = path;
            }
            if prefix.contains("bones") && t.pchan_name == old_name {
                new_name.clone_into(&mut t.pchan_name);
            }
        }
    }

    /// `BKE_animdata_fix_paths_remove`: after something was removed, so is its animation. Whether
    /// there was any.
    pub fn fix_paths_remove(&mut self, actions: &mut Actions, prefix: &str) -> bool {
        let mut any = false;
        for (act, slot) in self.used_actions() {
            if let Some(action) = actions.get_mut(act) {
                any |= action.fcurves_remove(slot, prefix);
            }
        }
        let before = self.drivers.len();
        self.drivers.retain(|f| !f.rna_path.starts_with(prefix));
        any | (self.drivers.len() != before)
    }

    /// `foreach_action_slot_use`: every Action and slot this ID uses, each once.
    #[must_use]
    pub fn used_actions(&self) -> Vec<(Ptr, SlotHandle)> {
        fn strips(list: &[NlaStrip], out: &mut Vec<(Ptr, SlotHandle)>) {
            for s in list {
                out.push((s.act, s.action_slot_handle));
                strips(&s.strips, out);
            }
        }
        let mut all = vec![(self.action, self.slot_handle), (self.tmpact, self.tmp_slot_handle)];
        for t in &self.nla.tracks {
            strips(&t.strips, &mut all);
        }
        let mut out: Vec<(Ptr, SlotHandle)> = Vec::new();
        for u in all {
            if !u.0.is_null() && !out.contains(&u) {
                out.push(u);
            }
        }
        out
    }
}

/// A name as it is in a path (`RNA_generate_keys_for_path_rename`): `["Bone"]`, with the characters
/// escaped that have to be (`BLI_str_escape`).
#[must_use]
pub fn quoted_key(name: &str) -> String {
    let mut s = String::with_capacity(name.len() + 4);
    s.push_str("[\"");
    for c in name.chars() {
        match c {
            '\\' | '"' => {
                s.push('\\');
                s.push(c);
            }
            '\t' => s.push_str("\\t"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\x07' => s.push_str("\\a"),
            '\x08' => s.push_str("\\b"),
            '\x0C' => s.push_str("\\f"),
            _ => s.push(c),
        }
    }
    s.push_str("\"]");
    s
}

/// `rna_path_rename_fix`: the path with the first `prefix` + `old_infix` in it replaced by
/// `prefix` + `new_infix`; nothing when they aren't there or the path needs no fixing.
fn rna_path_rename_fix(
    prefix: &str,
    old_infix: &str,
    new_infix: &str,
    old_path: &str,
    verify: Option<&dyn Fn(&str) -> bool>,
) -> Option<String> {
    let prefix_offset = old_path.find(prefix)?;
    let infix_offset = old_path.find(old_infix)?;
    // The name has to come right after the prefix.
    if prefix_offset + prefix.len() != infix_offset {
        return None;
    }
    if verify.is_some_and(|ok| ok(old_path)) {
        return None;
    }
    let rest = old_path.get(infix_offset + old_infix.len()..)?;
    let path = format!("{}{new_infix}{rest}", old_path.get(..infix_offset)?);
    if verify.is_some_and(|ok| !ok(&path)) {
        return None;
    }
    Some(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;

    fn animated(actions: &mut Actions) -> (AnimData, AnimatedId) {
        let id = AnimatedId::new("OBCube");
        let mut action = Action::new("Walk");
        let slot = action.slot_add_for_id(&id, "");
        action.layer_keystrip_ensure();
        let data = action.first_strip_data_mut().unwrap();
        let bag = data.channelbag_for_slot_ensure(slot);
        for (x, path) in [(0.0, "location"), (0.0, "pose.bones[\"A \\\"b\\\"\"].scale")] {
            let mut f = FCurve { rna_path: path.to_owned(), ..FCurve::new() };
            for x in [x + 1.0, x + 25.0] {
                let mut b: dna::BezTriple = bytemuck::Zeroable::zeroed();
                b.vec[1] = [x, x, 0.0];
                f.bezt.push(b);
            }
            data.channelbags[bag].fcurve_append(f);
        }
        let action = actions.add(action);
        let mut adt = AnimData::new();
        assert!(adt.assign_action(actions, &id, action));
        (adt, id)
    }

    #[test]
    fn pushed_down_and_tweaked() {
        let mut actions = Actions::default();
        let (mut adt, id) = animated(&mut actions);
        let (walk, slot) = (adt.action, adt.slot_handle);
        assert!(adt.nla_action_pushdown(&mut actions, &id, false));
        assert_eq!((adt.action, adt.slot_handle, adt.last_slot_identifier.as_str()), (Ptr::NULL, 0, "OBCube"));
        let strip = &adt.nla.tracks[0].strips[0];
        assert_eq!((strip.start, strip.end, strip.act, strip.action_slot_handle), (1.0, 25.0, walk, slot));
        assert_eq!((adt.nla.tracks[0].name.as_str(), strip.name.as_str()), ("Walk", "Walk"));

        // Another Action while that one is tweaked.
        let other = actions.add(Action::new("Run"));
        assert!(adt.assign_action(&mut actions, &id, other));
        assert!(adt.nla_tweakmode_enter(&mut actions, &id));
        assert_eq!((adt.action, adt.slot_handle, adt.tmpact), (walk, slot, other));
        assert!(!adt.action_editable());
        assert_eq!(adt.nla_tweakedit_remap(10.0, TimeConvert::Unmap), 10.0);
        // A key moved: the strip follows when done.
        actions.get_mut(walk).unwrap().channelbag_for_slot_mut(slot).unwrap().fcurves[0].bezt[1].vec[1][0] = 41.0;
        adt.nla_tweakmode_exit(&mut actions, &id);
        assert_eq!((adt.action, adt.slot_handle, adt.tmpact), (other, 0, Ptr::NULL));
        assert_eq!(adt.nla.tracks[0].strips[0].end, 41.0);
        assert_eq!(adt.flag & ADT_NLA_EDIT_ON, 0);
    }

    #[test]
    fn stashed_once() {
        let mut actions = Actions::default();
        let (mut adt, id) = animated(&mut actions);
        assert!(adt.nla_action_stash(&mut actions, &id, false));
        assert!(!adt.nla_action_stash(&mut actions, &id, false));
        let track = &adt.nla.tracks[0];
        assert_eq!(track.name, STASH_TRACK_NAME);
        assert_eq!(track.flag & NLATRACK_MUTED, NLATRACK_MUTED);
    }

    #[test]
    fn paths_follow_names() {
        let mut actions = Actions::default();
        let (mut adt, _) = animated(&mut actions);
        adt.fix_paths(&mut actions, "pose.bones", "A \"b\"", "C\\d", None);
        let (act, slot) = (adt.action, adt.slot_handle);
        let paths = |actions: &Actions| -> Vec<String> {
            actions.get(act).unwrap().fcurves_for_slot(slot).iter().map(|f| f.rna_path.clone()).collect()
        };
        assert_eq!(paths(&actions), ["location", "pose.bones[\"C\\\\d\"].scale"]);
        // Paths that work are left alone.
        adt.fix_paths(&mut actions, "pose.bones", "C\\d", "E", Some(&|_| true));
        assert_eq!(paths(&actions)[1], "pose.bones[\"C\\\\d\"].scale");
        assert!(adt.fix_paths_remove(&mut actions, "pose.bones[\"C\\\\d\"]"));
        assert!(!adt.fix_paths_remove(&mut actions, "pose.bones"));
        assert_eq!(paths(&actions), ["location"]);
    }
}
