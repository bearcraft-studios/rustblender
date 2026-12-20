// SPDX-FileCopyrightText: 2009 Blender Authors, Joshua Leung. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/animrig/intern/keyframing.cc, and the parts of action.cc
// (`StripKeyframeData::keyframe_insert`) and animdata.cc (`id_action_ensure`) it uses (v5.3.1).

//! Keys for properties of an ID: into the Action it has (a new one when it has none), into the slot
//! that is its own, at the frame and the values that give the same result through the NLA.

use crate::fcurve::{
    FCurveDescriptor, KeyframeSettings, KeyingPreferences, SingleKeyingResult, create_fcurve_for_channel,
    fcurve_delete_keyframe_at_time, fcurve_flags_for_property_type, insert_vert_fcurve,
};
use blenkernel::action::{Action, Actions, AnimatedId, Channelbag, SlotHandle, StripKeyframeData};
use blenkernel::anim_data::AnimData;
use blenkernel::anim_enums::*;
use blenkernel::anim_sys::AnimatedData;
use blenkernel::anim_sys_nla::NlaKeyframing;
use blenkernel::fcurve::{FCurve, fcurve_is_empty, fcurve_is_keyframable};
use blenkernel::fmodifier::fcurve_add_modifier;
use blenkernel::nla::TimeConvert;
use dna::Ptr;
use std::borrow::Cow;

/// `RNAPath`: a property, and one of its elements or all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RnaPath<'a> {
    pub path: &'a str,
    pub index: Option<usize>,
}

/// `CombinedKeyingResult`: how many keys went in, and how many didn't for which reason.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CombinedKeyingResult(Vec<(SingleKeyingResult, usize)>);

impl CombinedKeyingResult {
    fn add(&mut self, result: SingleKeyingResult, count: usize) {
        match self.0.iter_mut().find(|(r, _)| *r == result) {
            Some((_, n)) => *n += count,
            None => self.0.push((result, count)),
        }
    }

    /// `get_count`.
    #[must_use]
    pub fn count(&self, result: SingleKeyingResult) -> usize {
        self.0.iter().find(|(r, _)| *r == result).map_or(0, |(_, n)| *n)
    }

    /// The keys that went in.
    #[must_use]
    pub fn success(&self) -> usize {
        self.count(SingleKeyingResult::Success)
    }

    /// `generate_reports`: what to tell the user about those that didn't.
    #[must_use]
    pub fn messages(&self) -> Vec<String> {
        let message = |(result, n): &(SingleKeyingResult, usize)| {
            let skipped = |why: &str| format!("Inserting keys on {n} data-block(s) has been skipped because {why}.");
            Some(match result {
                SingleKeyingResult::Success => return None,
                SingleKeyingResult::UnknownFailure => format!("There were {n} keying failures for unknown reasons."),
                SingleKeyingResult::CannotCreateFCurve => format!(
                    "Could not create {n} F-Curve(s). This can happen when only inserting to available F-Curves."
                ),
                SingleKeyingResult::FCurveNotKeyframeable => {
                    format!("{n} F-Curve(s) are not keyframeable. They might be locked or sampled.")
                }
                SingleKeyingResult::NoKeyNeeded => {
                    format!("Due to the setting 'Only Insert Needed', {n} keyframe(s) have not been inserted.")
                }
                SingleKeyingResult::UnableToInsertToNlaStack => {
                    format!("Due to the NLA stack setup, {n} keyframe(s) have not been inserted.")
                }
                SingleKeyingResult::IdNotEditable => skipped("they are not editable"),
                SingleKeyingResult::IdNotAnimatable => skipped("they cannot be animated"),
                SingleKeyingResult::CannotResolvePath => skipped("the RNA path wasn't valid for them"),
                SingleKeyingResult::NoValidLayer => skipped("there were no layers that could accept the keys"),
                SingleKeyingResult::NoValidStrip => skipped("there were no strips that could accept the keys"),
                SingleKeyingResult::NoValidSlot => skipped("of missing action slots"),
            })
        };
        self.0.iter().filter_map(message).collect()
    }
}

/// `key_insertion_may_create_fcurve`.
#[must_use]
pub fn key_insertion_may_create_fcurve(flag: i16) -> bool {
    flag & (INSERTKEY_REPLACE | INSERTKEY_AVAILABLE) == 0
}

/// `update_autoflags_fcurve_direct`: the flags that say which values a property can have.
pub fn update_autoflags_fcurve_direct(fcu: &mut FCurve, prop_type: crate::fcurve::PropertyType) {
    fcu.flag &= !(FCURVE_INT_VALUES | FCURVE_DISCRETE_VALUES);
    fcu.flag |= fcurve_flags_for_property_type(prop_type);
}

/// `default_channel_group_for_path`: the bone's name, or one group for the transforms of an object.
#[must_use]
pub fn default_channel_group_for_path<'p>(idtype: i16, rna_path: &'p str) -> Option<Cow<'p, str>> {
    if idtype != i16::from_le_bytes(*b"OB") {
        return None;
    }
    if let Some(rest) = rna_path.strip_prefix("pose.bones[\"") {
        // The name as it is, without what makes it fit in a path. Only properties of the bone
        // itself, not of what it has (constraints).
        let end = rest.match_indices("\"]").find(|(i, _)| !rest.get(..*i).is_some_and(ends_escaped)).map(|(i, _)| i)?;
        let after = rest.get(end + 2..)?;
        if after.get(1..).is_some_and(|a| a.contains('.')) {
            return None;
        }
        return Some(Cow::Owned(rest.get(..end)?.replace("\\\"", "\"").replace("\\\\", "\\")));
    }
    let transforms = ["location", "rotation", "scale"].iter().any(|t| rna_path.contains(t));
    transforms.then_some(Cow::Borrowed("Object Transforms"))
}

/// Whether a piece of a path ends in the middle of an escaped character.
fn ends_escaped(s: &str) -> bool {
    s.chars().rev().take_while(|c| *c == '\\').count() % 2 == 1
}

/// `id_action_ensure`: the Action of an ID, a new one when it has none. (The original first looks
/// for one among the data that belongs to the ID, such as its mesh; the caller can assign that.)
pub fn id_action_ensure(actions: &mut Actions, adt: &mut AnimData, id: &AnimatedId) -> Ptr {
    if adt.action.is_null() {
        let name = format!("{}Action", id.name.get(2..).unwrap_or(""));
        let taken = |n: &str| actions.0.values().any(|a| a.id_name.get(2..) == Some(n));
        let name = blenlib::string_utils::uniquename(&name, '.', taken);
        let action = actions.add(Action::new(&name));
        adt.assign_action(actions, id, action);
    }
    adt.action
}

/// `cyclic_keying_ensure_modifier`: in a cyclic Action, F-Curves get a modifier that repeats them
/// when they have none.
fn cyclic_keying_ensure_modifier(fcu: &mut FCurve) {
    if fcu.modifiers.is_empty() {
        fcurve_add_modifier(fcu, FMODIFIER_TYPE_CYCLES);
    }
}

/// `cyclic_keying_ensure_cycle_range_exists`: a curve with a single key gets the same one a cycle
/// later, so that it has the length of the cycle.
fn cyclic_keying_ensure_cycle_range_exists(fcu: &mut FCurve, cycle_range: [f32; 2]) {
    let [key] = fcu.bezt.as_mut_slice() else { return };
    let period = cycle_range[1] - cycle_range[0];
    if period < 0.1 {
        return;
    }
    // Move the one there is into the range.
    let frame_offset = key.vec[1][0] - cycle_range[0];
    let fix = (frame_offset / period).floor() * period;
    key.vec.iter_mut().for_each(|v| v[0] -= fix);
    let mut copy = *key;
    copy.vec.iter_mut().for_each(|v| v[0] += period);
    fcu.bezt.push(copy);
}

/// Whether the group of an F-Curve is locked.
fn group_protected(bag: &Channelbag, fcurve: usize) -> bool {
    let group = bag.fcurves.get(fcurve).and_then(|f| f.grp).and_then(|g| bag.groups.get(g));
    group.is_some_and(|g| g.flag & AGRP_PROTECTED != 0)
}

/// `StripKeyframeData::keyframe_insert`: inserts a key at a frame with a value, into the F-Curve for
/// a property, which is made when the flags allow it.
pub fn strip_keyframe_insert(
    data: &mut StripKeyframeData,
    slot: SlotHandle,
    descriptor: &FCurveDescriptor<'_>,
    time_value: [f32; 2],
    settings: &KeyframeSettings,
    flag: i16,
    cycle_range: Option<[f32; 2]>,
    preferences: &KeyingPreferences,
) -> SingleKeyingResult {
    let find = |bag: &Channelbag| bag.fcurve_find(descriptor.rna_path, descriptor.array_index);
    let may_create = key_insertion_may_create_fcurve(flag);
    if may_create {
        data.channelbag_for_slot_ensure(slot);
    }
    let Some(bag) = data.channelbag_for_slot_mut(slot) else { return SingleKeyingResult::CannotCreateFCurve };
    let fcurve = match find(bag) {
        Some(f) => f,
        None if may_create => {
            bag.fcurve_insert(create_fcurve_for_channel(descriptor, preferences), descriptor.channel_group)
        }
        None => return SingleKeyingResult::CannotCreateFCurve,
    };
    let protected = group_protected(bag, fcurve);
    let Some(fcu) = bag.fcurves.get_mut(fcurve) else { return SingleKeyingResult::CannotCreateFCurve };
    if !fcurve_is_keyframable(fcu, protected) {
        return SingleKeyingResult::FCurveNotKeyframeable;
    }
    if let Some(range) = cycle_range.filter(|[start, end]| start < end) {
        cyclic_keying_ensure_modifier(fcu);
        cyclic_keying_ensure_cycle_range_exists(fcu, range);
    }
    let result = insert_vert_fcurve(fcu, time_value, settings, flag);
    if result == SingleKeyingResult::Success
        && let Some(prop_type) = descriptor.prop_type
    {
        update_autoflags_fcurve_direct(fcu, prop_type);
    }
    result
}

/// `insert_keyframes`: inserts keys with the values the properties of an ID have now.
///
/// `frame` is the time in the scene; through a tweaked NLA strip the key goes to the frame of the
/// strip's Action that is played then. `flag`: `INSERTKEY_*`. `cycle_aware` keys wrap into the range
/// of Actions that are cyclic.
pub fn insert_keyframes(
    data: &mut impl AnimatedData,
    actions: &mut Actions,
    adt: &mut AnimData,
    id: &AnimatedId,
    channel_group: Option<&str>,
    rna_paths: &[RnaPath<'_>],
    frame: f32,
    key_type: i8,
    flag: i16,
    preferences: &KeyingPreferences,
) -> CombinedKeyingResult {
    let mut combined = CombinedKeyingResult::default();
    if adt.action.is_null() && flag & INSERTKEY_AVAILABLE != 0 {
        combined.add(SingleKeyingResult::CannotCreateFCurve, rna_paths.len());
        return combined;
    }
    let action_id = id_action_ensure(actions, adt, id);

    let user = (flag & INSERTKEY_NO_USERPREF == 0).then_some(preferences);
    let settings = KeyframeSettings { keyframe_type: key_type, ..KeyframeSettings::new(user) };

    // The frame in the Action, and the values that are needed for the strip (or the Action on top of
    // the NLA) to give the ones the properties have.
    let nla_frame = adt.nla_tweakedit_remap(frame, TimeConvert::Unmap);
    let mut keys = Vec::with_capacity(rna_paths.len());
    {
        let mut nla = NlaKeyframing::new(data, adt, actions, frame);
        for path in rna_paths {
            let Some(prop) = data.resolve(path.path) else {
                combined.add(SingleKeyingResult::CannotResolvePath, 1);
                continue;
            };
            let info = data.info(prop);
            let visual = data.visual_values(prop).filter(|_| flag & INSERTKEY_MATRIX != 0);
            let mut values =
                visual.unwrap_or_else(|| (0..info.array_length.max(1)).map(|i| data.read(prop, i)).collect());
            // The original also notes here that all elements of a quaternion have to be keyed, and
            // works out flags to make that happen, which it then doesn't use.
            let mask = match &mut nla {
                Some(nla) => nla.remap_values(data, prop, &mut values, path.index).0,
                None => (0..values.len()).map(|i| path.index.is_none_or(|k| k == i)).collect(),
            };
            keys.push((path.path, info, values, mask));
        }
    }

    // `prep_action_layer_for_keying`.
    let Some(slot) = adt.assign_action_ensure_slot_for_keying(actions, id, action_id) else {
        combined.add(SingleKeyingResult::NoValidSlot, rna_paths.len());
        return combined;
    };
    let Some(action) = actions.get_mut(action_id) else { return combined };
    action.layer_keystrip_ensure();
    let cycle_range = (flag & INSERTKEY_CYCLE_AWARE != 0 && action.is_cyclic()).then(|| action.get_frame_range());
    let Some(strip_data) = action.first_strip_data_mut() else {
        combined.add(SingleKeyingResult::NoValidStrip, rna_paths.len());
        return combined;
    };

    // `insert_key_layered_action`.
    for (path, info, values, mask) in keys {
        let default_group = default_channel_group_for_path(id.idtype, path);
        let group = channel_group.or(default_group.as_deref());
        for (i, (value, on)) in values.into_iter().zip(mask).enumerate() {
            if !on {
                combined.add(SingleKeyingResult::UnableToInsertToNlaStack, 1);
                continue;
            }
            let descriptor = FCurveDescriptor {
                rna_path: path,
                array_index: i32::try_from(i).unwrap_or(0),
                prop_type: Some(info.kind),
                prop_subtype: Some(info.subtype),
                channel_group: group,
            };
            let result = strip_keyframe_insert(
                strip_data,
                slot,
                &descriptor,
                [nla_frame, value],
                &settings,
                flag,
                cycle_range,
                preferences,
            );
            combined.add(result, 1);
        }
    }
    combined
}

/// The F-Curves an ID's Action has for a property: one element or all.
fn elements(data: &mut impl AnimatedData, path: &RnaPath<'_>) -> Option<std::ops::Range<i32>> {
    let prop = data.resolve(path.path)?;
    let length = data.info(prop).array_length.max(1);
    let range = path.index.map_or(0..length, |i| i..i + 1);
    Some(i32::try_from(range.start).ok()?..i32::try_from(range.end).ok()?)
}

/// `delete_keyframe`: deletes the keys of a property on a frame; how many F-Curves had one. An
/// F-Curve without anything left goes too.
pub fn delete_keyframe(
    data: &mut impl AnimatedData,
    actions: &mut Actions,
    adt: &AnimData,
    path: &RnaPath<'_>,
    frame: f32,
) -> usize {
    let Some(range) = elements(data, path) else { return 0 };
    let frame = adt.nla_tweakedit_remap(frame, TimeConvert::Unmap);
    let Some(bag) = actions.get_mut(adt.action).and_then(|a| a.channelbag_for_slot_mut(adt.slot_handle)) else {
        return 0;
    };
    let mut modified = 0;
    for i in range {
        let Some(f) = bag.fcurve_find(path.path, i) else { continue };
        let protected = group_protected(bag, f);
        let Some(fcu) = bag.fcurves.get_mut(f) else { continue };
        if fcurve_delete_keyframe_at_time(fcu, frame, protected) {
            modified += 1;
            if fcurve_is_empty(fcu) {
                bag.fcurve_detach(f);
            }
        }
    }
    modified
}

/// `clear_keyframe`: removes a property's F-Curves; how many there were.
pub fn clear_keyframe(actions: &mut Actions, adt: &AnimData, path: &RnaPath<'_>) -> usize {
    let Some(bag) = actions.get_mut(adt.action).and_then(|a| a.channelbag_for_slot_mut(adt.slot_handle)) else {
        return 0;
    };
    let index = path.index.and_then(|i| i32::try_from(i).ok());
    let mut count = 0;
    while let Some(i) =
        bag.fcurves.iter().position(|f| f.rna_path == path.path && index.is_none_or(|k| k == f.array_index))
    {
        bag.fcurve_detach(i);
        count += 1;
    }
    count
}

/// `id_frame_has_keyframe`: whether an ID has a key on a frame of the scene.
#[must_use]
pub fn id_frame_has_keyframe(actions: &Actions, adt: &AnimData, frame: f32) -> bool {
    let frame = adt.nla_tweakedit_remap(frame, TimeConvert::Unmap);
    let Some(action) = actions.get(adt.action).filter(|a| a.flag & ACT_MUTED == 0) else { return false };
    action.fcurves_for_slot(adt.slot_handle).iter().any(|f| crate::fcurve::fcurve_frame_has_keyframe(f, frame))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_by_path() {
        let ob = i16::from_le_bytes(*b"OB");
        let group = |path| default_channel_group_for_path(ob, path).map(Cow::into_owned);
        assert_eq!(group("delta_location").as_deref(), Some("Object Transforms"));
        assert_eq!(group("hide_render"), None);
        assert_eq!(group("pose.bones[\"Arm.L\"].scale").as_deref(), Some("Arm.L"));
        assert_eq!(group("pose.bones[\"a \\\"b\\\"\"][\"prop\"]").as_deref(), Some("a \"b\""));
        assert_eq!(group("pose.bones[\"a\"].constraints[\"IK\"].influence"), None);
        assert_eq!(default_channel_group_for_path(i16::from_le_bytes(*b"CA"), "location"), None);
    }
}
