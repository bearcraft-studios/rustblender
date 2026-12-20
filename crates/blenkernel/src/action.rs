// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/animrig/intern/action.cc, action_legacy.cc and the conversion in
// versioning.cc (v5.3.1), and the reading of Actions in source/blender/blenkernel/intern/action.cc.

//! Actions: the animation of one or more data-blocks.
//!
//! An Action has slots, one for each thing it animates, and layers of strips. A strip refers to
//! keyframe data, which has a channelbag per slot: the F-Curves for that slot, with their groups.
//! (The interface still allows a single layer with a single endless strip, as the original does.)
//!
//! Here, in the data kernel and not in `animrig`, because the animation system evaluates Actions
//! and `animrig` is built on both. What changes Actions through properties (inserting keys) is
//! there.

use crate::anim_enums::*;
use crate::fcurve::{FCurve, fcurve_calc_range, fcurve_read};
use crate::fmodifier::FModifierData;
use crate::id_read::IdReader;
use blenlib::math_base::{compare_ff, max_ff, min_ff};
use blenlib::string_utils::uniquename;
use blenloader::BlockRef;
use dna::{Ptr, ThemeWireColor, str_of};
use rustc_hash::FxHashMap;

/// `MINAFRAMEF`.
pub const MINAFRAMEF: f32 = -1_048_574.0;
/// `MAXFRAMEF`.
pub const MAXFRAMEF: f32 = 1_048_574.0;

/// `slot_handle_t`: what says which slot of an Action is meant.
pub type SlotHandle = i32;

/// `Slot::unassigned`.
pub const SLOT_UNASSIGNED: SlotHandle = 0;

/// `slot_untyped_prefix`: what the identifier of a slot for any type of ID starts with.
const SLOT_UNTYPED_PREFIX: &str = "XX";
/// The longest a slot's identifier can be in a file, its NUL included (`MAX_ID_NAME`).
const IDENTIFIER_MAX: usize = 258;

/// `ActionSlot`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActionSlot {
    /// The two letters of the type of ID it is for, then its name.
    pub identifier: String,
    /// The type of ID it is for as a number (the two letters), 0 for any.
    pub idtype: i16,
    pub handle: SlotHandle,
    /// `Slot::Flags`.
    pub slot_flags: i8,
}

/// `Slot::Flags`.
pub const SLOT_EXPANDED: i8 = 1 << 0;
pub const SLOT_SELECTED: i8 = 1 << 1;
pub const SLOT_ACTIVE: i8 = 1 << 2;

/// The number an ID type's two letters are in files (`OB`, `KE`...).
#[must_use]
pub fn idtype_number(code: [u8; 2]) -> i16 {
    i16::from_le_bytes(code)
}

/// An ID about to be animated: its type, its name with the type in front (`OBCube`).
#[derive(Debug, Clone, PartialEq)]
pub struct AnimatedId {
    pub idtype: i16,
    pub name: String,
}

impl AnimatedId {
    #[must_use]
    pub fn new(name: &str) -> AnimatedId {
        let code = match name.as_bytes() {
            [a, b, ..] => [*a, *b],
            _ => [0, 0],
        };
        AnimatedId { idtype: idtype_number(code), name: name.to_owned() }
    }

    fn prefix(&self) -> &str {
        self.name.get(..2).unwrap_or("")
    }
}

impl ActionSlot {
    /// `Slot::has_idtype`.
    #[must_use]
    pub fn has_idtype(&self) -> bool {
        self.idtype != 0
    }

    /// `Slot::is_suitable_for`.
    #[must_use]
    pub fn is_suitable_for(&self, id: &AnimatedId) -> bool {
        !self.has_idtype() || self.idtype == id.idtype
    }

    /// `Slot::idtype_string`.
    #[must_use]
    pub fn idtype_string(&self) -> String {
        if !self.has_idtype() {
            return SLOT_UNTYPED_PREFIX.to_owned();
        }
        self.idtype.to_le_bytes().iter().take_while(|&&b| b != 0).map(|&b| char::from(b)).collect()
    }

    /// `Slot::identifier_without_prefix`: the name to show.
    #[must_use]
    pub fn display_name(&self) -> &str {
        self.identifier.get(2..).unwrap_or("")
    }

    /// `Slot::identifier_ensure_prefix`.
    pub fn identifier_ensure_prefix(&mut self) {
        self.identifier = self.idtype_string() + self.display_name();
    }

    fn set_flag(&mut self, flag: i8, on: bool) {
        if on {
            self.slot_flags |= flag;
        } else {
            self.slot_flags &= !flag;
        }
    }

    #[must_use]
    pub fn is_active(&self) -> bool {
        self.slot_flags & SLOT_ACTIVE != 0
    }
}

/// `BLI_strncpy_utf8` into a `char` array of `max` bytes: no character is cut in half.
fn truncated(s: &str, max: usize) -> &str {
    let mut n = s.len().min(max.saturating_sub(1));
    while !s.is_char_boundary(n) {
        n -= 1;
    }
    s.get(..n).unwrap_or(s)
}

/// `bActionGroup`: F-Curves that belong together, such as those of a bone.
#[derive(Clone)]
pub struct ActionGroup {
    pub name: String,
    /// Its F-Curves in the channelbag: the first, and how many.
    pub fcurve_range_start: usize,
    pub fcurve_range_length: usize,
    pub flag: u32,
    pub custom_col: i32,
    pub cs: ThemeWireColor,
}

impl ActionGroup {
    #[must_use]
    pub fn range(&self) -> std::ops::Range<usize> {
        self.fcurve_range_start..self.fcurve_range_start + self.fcurve_range_length
    }

    fn read(g: &dna::bActionGroup) -> ActionGroup {
        ActionGroup {
            name: str_of(&g.name).into_owned(),
            fcurve_range_start: usize::try_from(g.fcurve_range_start).unwrap_or(0),
            fcurve_range_length: usize::try_from(g.fcurve_range_length).unwrap_or(0),
            flag: g.flag,
            custom_col: g.customCol,
            cs: g.cs,
        }
    }
}

/// `ActionChannelbag`: a slot's F-Curves. Those in groups come first, in the order of the groups.
#[derive(Clone, Default)]
pub struct Channelbag {
    pub slot_handle: SlotHandle,
    pub groups: Vec<ActionGroup>,
    pub fcurves: Vec<FCurve>,
}

/// `array_shift_range`: moves the elements of a range so that the first one is at `to`.
fn shift_range<T>(array: &mut [T], range: std::ops::Range<usize>, to: usize) {
    if range.is_empty() || range.start == to {
        return;
    }
    let len = range.len();
    if to < range.start {
        if let Some(part) = array.get_mut(to..range.end) {
            part.rotate_right(len);
        }
    } else if let Some(part) = array.get_mut(range.start..to + len) {
        part.rotate_left(len);
    }
}

impl Channelbag {
    /// `fcurve_find`: the index of the F-Curve for a property.
    #[must_use]
    pub fn fcurve_find(&self, rna_path: &str, array_index: i32) -> Option<usize> {
        self.fcurves.iter().position(|f| f.array_index == array_index && f.rna_path == rna_path)
    }

    /// `Channelbag::fcurve_create` (with `fcurve_create_unique`'s check left to the caller): puts a
    /// new F-Curve at the end, or at the end of its group; its index.
    pub fn fcurve_insert(&mut self, mut fcurve: FCurve, group: Option<&str>) -> usize {
        if self.fcurves.is_empty() {
            // The first curve is added as the active one.
            fcurve.flag |= FCURVE_ACTIVE;
        }
        let group = group.map(|name| self.channel_group_ensure(name));
        let at = group
            .and_then(|g| self.groups.get(g))
            .map_or(self.fcurves.len(), |g| g.range().end.min(self.fcurves.len()));
        self.fcurves.insert(at, fcurve);
        if let Some(g) = group.and_then(|g| self.groups.get_mut(g)) {
            g.fcurve_range_length += 1;
            self.restore_channel_group_invariants();
        }
        at
    }

    /// `Channelbag::fcurve_append`: puts an existing F-Curve at the end, in no group.
    pub fn fcurve_append(&mut self, mut fcurve: FCurve) {
        fcurve.grp = None;
        self.fcurves.push(fcurve);
    }

    /// `Channelbag::fcurve_clone`: a copy of an F-Curve for another property, in a group. A curve
    /// that property has already gets the keys.
    pub fn fcurve_clone(&mut self, old: &FCurve, new_path: &str, new_index: i32, group: &str) -> usize {
        let at = match self.fcurve_find(new_path, new_index) {
            Some(i) => {
                if let Some(f) = self.fcurves.get_mut(i) {
                    f.bezt.clone_from(&old.bezt);
                    f.fpt.clone_from(&old.fpt);
                }
                i
            }
            None => {
                self.fcurve_append(FCurve { rna_path: new_path.to_owned(), array_index: new_index, ..old.clone() });
                self.fcurves.len() - 1
            }
        };
        let group = self.channel_group_ensure(group);
        self.fcurve_assign_to_channel_group(at, group).unwrap_or(at)
    }

    /// `Channelbag::fcurve_detach_by_index`: takes an F-Curve out, and its group when it was the
    /// last one in it.
    pub fn fcurve_detach(&mut self, index: usize) -> Option<FCurve> {
        if index >= self.fcurves.len() {
            return None;
        }
        if let Some(g) = self.channel_group_containing_index(index) {
            self.group_shrink(g);
        }
        let fcurve = self.fcurves.remove(index);
        self.restore_channel_group_invariants();
        Some(fcurve)
    }

    /// One F-Curve less in a group; an empty group goes.
    fn group_shrink(&mut self, group: usize) {
        let empty = self.groups.get_mut(group).is_some_and(|g| {
            g.fcurve_range_length = g.fcurve_range_length.saturating_sub(1);
            g.fcurve_range_length == 0
        });
        if empty {
            self.groups.remove(group);
        }
    }

    /// `Channelbag::fcurve_move_to_index`.
    pub fn fcurve_move_to_index(&mut self, index: usize, to: usize) {
        if index < self.fcurves.len() && to < self.fcurves.len() {
            shift_range(&mut self.fcurves, index..index + 1, to);
            self.restore_channel_group_invariants();
        }
    }

    /// `Channelbag::fcurves_clear`.
    pub fn fcurves_clear(&mut self) {
        self.fcurves.clear();
        for g in &mut self.groups {
            (g.fcurve_range_start, g.fcurve_range_length) = (0, 0);
        }
    }

    /// `Channelbag::channel_group_find`: the index of a group.
    #[must_use]
    pub fn channel_group_find(&self, name: &str) -> Option<usize> {
        self.groups.iter().position(|g| g.name == name)
    }

    /// `Channelbag::channel_group_containing_index`.
    #[must_use]
    pub fn channel_group_containing_index(&self, fcurve: usize) -> Option<usize> {
        self.groups.iter().position(|g| g.range().contains(&fcurve))
    }

    /// `Channelbag::channel_group_create`: a new empty group with a name of its own; its index.
    pub fn channel_group_create(&mut self, name: &str) -> usize {
        let name = if name.is_empty() { "Group" } else { name };
        let name = uniquename(name, '.', |n| self.channel_group_find(n).is_some());
        self.groups.push(ActionGroup {
            name: truncated(&name, 64).to_owned(),
            fcurve_range_start: self.groups.last().map_or(0, |g| g.range().end),
            fcurve_range_length: 0,
            flag: AGRP_SELECTED,
            custom_col: 0,
            cs: bytemuck::Zeroable::zeroed(),
        });
        self.groups.len() - 1
    }

    /// `Channelbag::channel_group_ensure`.
    pub fn channel_group_ensure(&mut self, name: &str) -> usize {
        self.channel_group_find(name).unwrap_or_else(|| self.channel_group_create(name))
    }

    /// `Channelbag::channel_group_remove`: the group goes, its F-Curves stay, behind all groups.
    pub fn channel_group_remove(&mut self, group: usize) -> bool {
        let Some(range) = self.groups.get(group).map(ActionGroup::range) else { return false };
        let end = self.groups.last().map_or(0, |g| g.range().end);
        shift_range(&mut self.fcurves, range.clone(), end - range.len());
        self.groups.remove(group);
        self.restore_channel_group_invariants();
        true
    }

    /// `Channelbag::channel_group_move_to_index`.
    pub fn channel_group_move_to_index(&mut self, group: usize, to: usize) {
        let Some(range) = self.groups.get(group).map(ActionGroup::range) else { return };
        if to >= self.groups.len() {
            return;
        }
        shift_range(&mut self.groups, group..group + 1, to);
        self.restore_channel_group_invariants();
        let start = self.groups.get(to).map_or(0, |g| g.fcurve_range_start);
        shift_range(&mut self.fcurves, range, start);
        self.restore_channel_group_invariants();
    }

    /// `Channelbag::fcurve_assign_to_channel_group`: puts an F-Curve at the end of a group; its new
    /// index.
    pub fn fcurve_assign_to_channel_group(&mut self, index: usize, to_group: usize) -> Option<usize> {
        let from = self.fcurves.get(index)?.grp;
        if to_group >= self.groups.len() {
            return None;
        }
        if from == Some(to_group) {
            return Some(index);
        }
        // Take it out of its group. An empty one goes, and the groups after it are one earlier.
        let mut to_group = to_group;
        if let Some(g) = from {
            let before = self.groups.len();
            self.group_shrink(g);
            if self.groups.len() < before && g < to_group {
                to_group -= 1;
            }
            self.restore_channel_group_invariants();
        }
        // Groups start one earlier once the curve in front of them is gone, but the original looks
        // before it is: the curve goes to just after the group, which is its last place once the
        // group is one longer.
        let to = self.groups.get(to_group)?.range().end;
        let to = to.min(self.fcurves.len() - 1);
        shift_range(&mut self.fcurves, index..index + 1, to);
        self.groups.get_mut(to_group)?.fcurve_range_length += 1;
        self.restore_channel_group_invariants();
        Some(to)
    }

    /// `Channelbag::fcurve_ungroup`: takes an F-Curve out of its group and puts it last.
    pub fn fcurve_ungroup(&mut self, index: usize) -> bool {
        let Some(f) = self.fcurves.get(index) else { return false };
        let Some(group) = f.grp else { return true };
        let last = self.fcurves.len() - 1;
        shift_range(&mut self.fcurves, index..index + 1, last);
        self.group_shrink(group);
        self.restore_channel_group_invariants();
        true
    }

    /// `Channelbag::restore_channel_group_invariants`: after any change to the lengths or the order
    /// of the groups: where each starts, and which group each F-Curve is in.
    pub fn restore_channel_group_invariants(&mut self) {
        let mut start = 0;
        for g in &mut self.groups {
            g.fcurve_range_start = start;
            start += g.fcurve_range_length;
        }
        for f in &mut self.fcurves {
            f.grp = None;
        }
        for (i, g) in self.groups.iter().enumerate() {
            for f in self.fcurves.iter_mut().skip(g.fcurve_range_start).take(g.fcurve_range_length) {
                f.grp = Some(i);
            }
        }
    }

    fn read(r: &IdReader<'_>, ptr: Ptr) -> Option<Channelbag> {
        let bag = r.one::<dna::ActionChannelbag>(ptr)?;
        let group_ptrs = r.pointers(bag.group_array, bag.group_array_num);
        let fcurve = |p: Ptr| {
            let f = r.one::<dna::FCurve>(p)?;
            Some(fcurve_read(r, &f, |g| group_ptrs.iter().position(|&p| p == g)))
        };
        let groups =
            group_ptrs.iter().filter_map(|&p| r.one::<dna::bActionGroup>(p)).map(|g| ActionGroup::read(&g)).collect();
        let fcurves = r.pointers(bag.fcurve_array, bag.fcurve_array_num).into_iter().filter_map(fcurve).collect();
        Some(Channelbag { slot_handle: bag.slot_handle, groups, fcurves })
    }
}

/// `ActionStripKeyframeData`: the keys of a strip, by slot.
#[derive(Clone, Default)]
pub struct StripKeyframeData {
    pub channelbags: Vec<Channelbag>,
}

impl StripKeyframeData {
    /// `StripKeyframeData::channelbag_for_slot`.
    #[must_use]
    pub fn channelbag_for_slot(&self, slot: SlotHandle) -> Option<&Channelbag> {
        self.channelbags.iter().find(|b| b.slot_handle == slot)
    }

    pub fn channelbag_for_slot_mut(&mut self, slot: SlotHandle) -> Option<&mut Channelbag> {
        self.channelbags.iter_mut().find(|b| b.slot_handle == slot)
    }

    /// `StripKeyframeData::channelbag_for_slot_ensure`: makes sure there is one; its index.
    pub fn channelbag_for_slot_ensure(&mut self, slot: SlotHandle) -> usize {
        self.channelbags.iter().position(|b| b.slot_handle == slot).unwrap_or_else(|| {
            self.channelbags.push(Channelbag { slot_handle: slot, ..Channelbag::default() });
            self.channelbags.len() - 1
        })
    }

    /// `StripKeyframeData::slot_data_remove`.
    fn slot_data_remove(&mut self, slot: SlotHandle) {
        if let Some(i) = self.channelbags.iter().position(|b| b.slot_handle == slot) {
            self.channelbags.remove(i);
        }
    }

    /// `StripKeyframeData::slot_data_duplicate`.
    fn slot_data_duplicate(&mut self, source: SlotHandle, target: SlotHandle) {
        if let Some(bag) = self.channelbag_for_slot(source) {
            let copy = Channelbag { slot_handle: target, ..bag.clone() };
            self.channelbags.push(copy);
        }
    }
}

/// `Strip::Type`.
pub const STRIP_TYPE_KEYFRAME: i8 = 0;

/// `ActionStrip`.
#[derive(Debug, Clone, PartialEq)]
pub struct ActionStrip {
    pub strip_type: i8,
    /// Which of the Action's data it plays.
    pub data_index: usize,
    /// The frames it is on, both included; endless by default.
    pub frame_start: f32,
    pub frame_end: f32,
    /// How much earlier its data is read.
    pub frame_offset: f32,
}

impl ActionStrip {
    /// `Strip::is_infinite`.
    #[must_use]
    pub fn is_infinite(&self) -> bool {
        self.frame_start == f32::NEG_INFINITY && self.frame_end == f32::INFINITY
    }

    /// `Strip::contains_frame`.
    #[must_use]
    pub fn contains_frame(&self, frame: f32) -> bool {
        self.frame_start <= frame && frame <= self.frame_end
    }

    /// `Strip::is_last_frame`.
    #[must_use]
    pub fn is_last_frame(&self, frame: f32) -> bool {
        self.frame_end == frame
    }
}

/// `Layer::MixMode`: how a layer goes on top of those below it.
pub const MIX_MODE_REPLACE: i8 = 0;
pub const MIX_MODE_OFFSET: i8 = 1;
pub const MIX_MODE_ADD: i8 = 2;
pub const MIX_MODE_SUBTRACT: i8 = 3;
pub const MIX_MODE_MULTIPLY: i8 = 4;

/// `ActionLayer`.
#[derive(Debug, Clone, PartialEq)]
pub struct ActionLayer {
    pub name: String,
    pub influence: f32,
    /// `Layer::Flags`.
    pub layer_flags: u8,
    /// `Layer::MixMode`.
    pub layer_mix_mode: i8,
    pub strips: Vec<ActionStrip>,
}

/// `TimeMarker` on an Action (pose markers).
#[derive(Debug, Clone, PartialEq)]
pub struct TimeMarker {
    pub frame: i32,
    pub name: String,
    pub flag: i32,
}

/// `bAction`.
#[derive(Clone)]
pub struct Action {
    /// Its name with the `AC` in front, as IDs have them.
    pub id_name: String,
    /// The address it had in the file, which other data refers to it by.
    pub id: Ptr,
    pub layers: Vec<ActionLayer>,
    pub layer_active_index: i32,
    pub slots: Vec<ActionSlot>,
    pub last_slot_handle: SlotHandle,
    pub strip_keyframe_data: Vec<StripKeyframeData>,
    pub markers: Vec<TimeMarker>,
    /// `eAction_Flags`.
    pub flag: i32,
    pub active_marker: i32,
    /// The range to play when it is set by hand (`ACT_FRAME_RANGE`).
    pub frame_start: f32,
    pub frame_end: f32,
}

impl Action {
    /// An empty Action. `name` without the `AC`.
    #[must_use]
    pub fn new(name: &str) -> Action {
        Action {
            id_name: format!("AC{name}"),
            id: Ptr::NULL,
            layers: Vec::new(),
            layer_active_index: 0,
            slots: Vec::new(),
            last_slot_handle: DNA_DEFAULT_ACTION_LAST_SLOT_HANDLE,
            strip_keyframe_data: Vec::new(),
            markers: Vec::new(),
            flag: 0,
            active_marker: 0,
            frame_start: 0.0,
            frame_end: 0.0,
        }
    }

    // Layers and strips.

    /// `Action::layer_add`: its index.
    pub fn layer_add(&mut self, name: Option<&str>) -> usize {
        self.layers.push(ActionLayer {
            name: truncated(name.unwrap_or("Layer"), 64).to_owned(),
            influence: 1.0,
            layer_flags: 0,
            layer_mix_mode: MIX_MODE_REPLACE,
            strips: Vec::new(),
        });
        let index = self.layers.len() - 1;
        self.layer_active_index = i32::try_from(index).unwrap_or(0);
        index
    }

    /// `Action::layer_remove`.
    pub fn layer_remove(&mut self, index: usize) -> bool {
        if index >= self.layers.len() {
            return false;
        }
        // Its strips' data goes with it only through `strip_remove`, as in the original.
        self.layers.remove(index);
        // `dna::array::remove_index`: the active index only changes when it was the last one.
        let left = i32::try_from(self.layers.len()).unwrap_or(0);
        if self.layer_active_index == left {
            self.layer_active_index -= 1;
        }
        self.layer_active_index = self.layer_active_index.max(0);
        true
    }

    /// `Layer::strip_add`: an endless keyframe strip with data of its own; its index.
    pub fn strip_add(&mut self, layer: usize) -> Option<usize> {
        let data_index = self.strip_keyframe_data.len();
        let strips = &mut self.layers.get_mut(layer)?.strips;
        strips.push(ActionStrip {
            strip_type: STRIP_TYPE_KEYFRAME,
            data_index,
            frame_start: f32::NEG_INFINITY,
            frame_end: f32::INFINITY,
            frame_offset: 0.0,
        });
        let index = strips.len() - 1;
        self.strip_keyframe_data.push(StripKeyframeData::default());
        Some(index)
    }

    /// `Layer::strip_remove`: with its data, when no other strip plays it.
    pub fn strip_remove(&mut self, layer: usize, strip: usize) -> bool {
        let Some(l) = self.layers.get_mut(layer).filter(|l| strip < l.strips.len()) else { return false };
        let gone = l.strips.remove(strip);
        if gone.strip_type != STRIP_TYPE_KEYFRAME || gone.data_index >= self.strip_keyframe_data.len() {
            return true;
        }
        // `strip_keyframe_data_remove_if_unused`.
        let uses = |s: &ActionStrip, i: usize| s.strip_type == STRIP_TYPE_KEYFRAME && s.data_index == i;
        if self.layers.iter().flat_map(|l| &l.strips).any(|s| uses(s, gone.data_index)) {
            return true;
        }
        self.strip_keyframe_data.swap_remove(gone.data_index);
        // The last data is now where the removed one was.
        let moved = self.strip_keyframe_data.len();
        for s in self.layers.iter_mut().flat_map(|l| &mut l.strips).filter(|s| uses(s, moved)) {
            s.data_index = gone.data_index;
        }
        true
    }

    /// `Action::layer_keystrip_ensure`: at least one layer with a keyframe strip.
    pub fn layer_keystrip_ensure(&mut self) {
        if self.layers.is_empty() {
            self.layer_add(None);
        }
        if self.layers.first().is_some_and(|l| l.strips.is_empty()) {
            self.strip_add(0);
        }
    }

    /// The data a strip plays.
    #[must_use]
    pub fn strip_data(&self, strip: &ActionStrip) -> Option<&StripKeyframeData> {
        if strip.strip_type != STRIP_TYPE_KEYFRAME {
            return None;
        }
        self.strip_keyframe_data.get(strip.data_index)
    }

    /// The data of the first strip of the first layer, which is what keys are inserted into.
    pub fn first_strip_data_mut(&mut self) -> Option<&mut StripKeyframeData> {
        let index = self.layers.first()?.strips.first()?.data_index;
        self.strip_keyframe_data.get_mut(index)
    }

    // Slots.

    /// `Action::slot_for_handle`.
    #[must_use]
    pub fn slot_for_handle(&self, handle: SlotHandle) -> Option<&ActionSlot> {
        if handle == SLOT_UNASSIGNED {
            return None;
        }
        self.slots.iter().find(|s| s.handle == handle)
    }

    pub fn slot_for_handle_mut(&mut self, handle: SlotHandle) -> Option<&mut ActionSlot> {
        if handle == SLOT_UNASSIGNED {
            return None;
        }
        self.slots.iter_mut().find(|s| s.handle == handle)
    }

    /// `Action::slot_find_by_identifier`.
    #[must_use]
    pub fn slot_find_by_identifier(&self, identifier: &str) -> Option<&ActionSlot> {
        self.slots.iter().find(|s| s.identifier == identifier)
    }

    /// `slot_identifier_ensure_unique`, and cut to the size it has in files.
    fn slot_identifier_ensure_unique(&mut self, handle: SlotHandle) {
        let Some(slot) = self.slot_for_handle(handle) else { return };
        let name = truncated(&slot.identifier, IDENTIFIER_MAX).to_owned();
        let name = uniquename(&name, '.', |n| self.slots.iter().any(|s| s.handle != handle && s.identifier == n));
        if let Some(slot) = self.slot_for_handle_mut(handle) {
            slot.identifier = name;
        }
    }

    /// `Action::slot_display_name_define`.
    pub fn slot_display_name_define(&mut self, handle: SlotHandle, name: &str) {
        if let Some(slot) = self.slot_for_handle_mut(handle) {
            let prefix = slot.identifier.get(..2).unwrap_or(SLOT_UNTYPED_PREFIX).to_owned();
            slot.identifier = prefix + name;
        }
        self.slot_identifier_ensure_unique(handle);
    }

    /// `Action::slot_idtype_define`.
    pub fn slot_idtype_define(&mut self, handle: SlotHandle, idtype: i16) {
        if let Some(slot) = self.slot_for_handle_mut(handle) {
            slot.idtype = idtype;
            slot.identifier_ensure_prefix();
        }
        self.slot_identifier_ensure_unique(handle);
    }

    /// `Action::slot_identifier_define`. Telling the users of the slot
    /// (`slot_identifier_propagate`) is up to the caller, who knows them.
    pub fn slot_identifier_define(&mut self, handle: SlotHandle, identifier: &str) {
        if let Some(slot) = self.slot_for_handle_mut(handle) {
            identifier.clone_into(&mut slot.identifier);
        }
        self.slot_identifier_ensure_unique(handle);
    }

    /// `Action::slot_add`: a slot for any type of ID; its handle.
    pub fn slot_add(&mut self) -> SlotHandle {
        self.last_slot_handle += 1;
        let handle = self.last_slot_handle;
        self.slots.push(ActionSlot {
            identifier: format!("{SLOT_UNTYPED_PREFIX}Slot"),
            idtype: 0,
            handle,
            // Expanded, so that its F-Curves are visible immediately.
            slot_flags: SLOT_EXPANDED,
        });
        self.slot_identifier_ensure_unique(handle);
        handle
    }

    /// `Action::slot_add_for_id_type`.
    pub fn slot_add_for_id_type(&mut self, idtype: i16) -> SlotHandle {
        let handle = self.slot_add();
        if let Some(slot) = self.slot_for_handle_mut(handle) {
            slot.idtype = idtype;
            slot.identifier = slot.idtype_string() + "Slot";
        }
        self.slot_identifier_ensure_unique(handle);
        handle
    }

    /// `Action::slot_add_for_id`: named after the slot the ID used last, else after the ID.
    pub fn slot_add_for_id(&mut self, id: &AnimatedId, last_slot_identifier: &str) -> SlotHandle {
        let handle = self.slot_add();
        if let Some(slot) = self.slot_for_handle_mut(handle) {
            slot.idtype = id.idtype;
        }
        let identifier = if last_slot_identifier.is_empty() { &id.name } else { last_slot_identifier };
        self.slot_identifier_define(handle, identifier);
        // The last identifier might have been one for any type.
        if let Some(slot) = self.slot_for_handle_mut(handle) {
            slot.identifier_ensure_prefix();
        }
        handle
    }

    /// `Action::slot_remove`: with all its animation.
    pub fn slot_remove(&mut self, handle: SlotHandle) -> bool {
        let Some(index) = self.slots.iter().position(|s| s.handle == handle) else { return false };
        for data in &mut self.strip_keyframe_data {
            data.slot_data_remove(handle);
        }
        self.slots.remove(index);
        true
    }

    /// `Action::slot_move_to_index`.
    pub fn slot_move_to_index(&mut self, handle: SlotHandle, to: usize) {
        if let Some(from) = self.slots.iter().position(|s| s.handle == handle).filter(|_| to < self.slots.len()) {
            shift_range(&mut self.slots, from..from + 1, to);
        }
    }

    /// `Action::slot_active_set`.
    pub fn slot_active_set(&mut self, handle: SlotHandle) {
        for slot in &mut self.slots {
            let active = slot.handle == handle;
            slot.set_flag(SLOT_ACTIVE, active);
        }
    }

    /// `Action::slot_active_get`.
    #[must_use]
    pub fn slot_active_get(&self) -> Option<&ActionSlot> {
        self.slots.iter().find(|s| s.is_active())
    }

    /// `duplicate_slot`: a copy of a slot with its animation; its handle.
    pub fn duplicate_slot(&mut self, handle: SlotHandle) -> Option<SlotHandle> {
        let source = self.slot_for_handle(handle)?.clone();
        let copy = self.slot_add();
        if let Some(slot) = self.slot_for_handle_mut(copy) {
            *slot = ActionSlot { handle: copy, ..source };
        }
        self.slot_identifier_ensure_unique(copy);
        for data in &mut self.strip_keyframe_data {
            data.slot_data_duplicate(handle, copy);
        }
        Some(copy)
    }

    /// `Action::slot_setup_for_id`: a slot for any type becomes one for the type of this ID.
    fn slot_setup_for_id(&mut self, handle: SlotHandle, id: &AnimatedId) {
        if self.slot_for_handle(handle).is_some_and(|s| !s.has_idtype()) {
            self.slot_idtype_define(handle, id.idtype);
        }
    }

    /// `generic_slot_for_autoassign`: the slot to give an ID when this Action is assigned to it.
    #[must_use]
    pub fn slot_for_autoassign(&self, id: &AnimatedId, last_slot_identifier: &str) -> Option<SlotHandle> {
        let find = |identifier: &str| self.slot_find_by_identifier(identifier).filter(|s| s.is_suitable_for(id));
        // The slot the ID used last. A slot for any type might have got a type since then, or the
        // other way round.
        if let Some(name) = last_slot_identifier.get(2..) {
            let was_typed = !last_slot_identifier.starts_with(SLOT_UNTYPED_PREFIX);
            if !was_typed && let Some(slot) = find(&format!("{}{name}", id.prefix())) {
                return Some(slot.handle);
            }
            if let Some(slot) = find(last_slot_identifier) {
                return Some(slot.handle);
            }
            if was_typed && let Some(slot) = find(&format!("{SLOT_UNTYPED_PREFIX}{name}")) {
                return Some(slot.handle);
            }
        }
        // One named after the ID.
        if let Some(slot) = find(&id.name) {
            return Some(slot.handle);
        }
        // The only one there is, when it is for any type.
        match self.slots.as_slice() {
            [slot] if !slot.has_idtype() => Some(slot.handle),
            _ => None,
        }
    }

    // F-Curves.

    /// `channelbag_for_action_slot`: the first one, as there is only one layer with one strip.
    #[must_use]
    pub fn channelbag_for_slot(&self, slot: SlotHandle) -> Option<&Channelbag> {
        if slot == SLOT_UNASSIGNED {
            return None;
        }
        self.layers.iter().flat_map(|l| &l.strips).find_map(|s| self.strip_data(s)?.channelbag_for_slot(slot))
    }

    pub fn channelbag_for_slot_mut(&mut self, slot: SlotHandle) -> Option<&mut Channelbag> {
        if slot == SLOT_UNASSIGNED {
            return None;
        }
        let data = self
            .layers
            .iter()
            .flat_map(|l| &l.strips)
            .map(|s| s.data_index)
            .find(|&i| self.strip_keyframe_data.get(i).is_some_and(|d| d.channelbag_for_slot(slot).is_some()))?;
        self.strip_keyframe_data.get_mut(data)?.channelbag_for_slot_mut(slot)
    }

    /// `fcurves_for_action_slot`.
    #[must_use]
    pub fn fcurves_for_slot(&self, slot: SlotHandle) -> &[FCurve] {
        self.channelbag_for_slot(slot).map_or(&[], |b| &b.fcurves)
    }

    /// `legacy::fcurves_all`: of all layers, strips and slots.
    pub fn fcurves_all(&self) -> impl Iterator<Item = &FCurve> {
        self.layers
            .iter()
            .flat_map(|l| &l.strips)
            .filter_map(|s| self.strip_data(s))
            .flat_map(|d| &d.channelbags)
            .flat_map(|b| &b.fcurves)
    }

    /// `Action::is_slot_animated`.
    #[must_use]
    pub fn is_slot_animated(&self, slot: SlotHandle) -> bool {
        !self.fcurves_for_slot(slot).is_empty()
    }

    /// `Action::has_keyframes`.
    #[must_use]
    pub fn has_keyframes(&self, slot: SlotHandle) -> bool {
        self.fcurves_for_slot(slot).iter().any(|f| f.totvert() > 0)
    }

    /// `Action::has_single_frame`: all keys on one frame, as in a pose.
    #[must_use]
    pub fn has_single_frame(&self) -> bool {
        let mut found: Option<f32> = None;
        for f in self.fcurves_all() {
            let frame = match (f.bezt.as_slice(), f.fpt.as_slice()) {
                ([], []) => continue,
                ([b], _) => b.vec[1][0],
                ([], [p]) => p.vec[0],
                _ => return false,
            };
            match found {
                None => found = Some(frame),
                Some(t) if !compare_ff(t, frame, 0.001) => return false,
                Some(_) => {}
            }
        }
        found.is_some()
    }

    /// `Action::is_cyclic`.
    #[must_use]
    pub fn is_cyclic(&self) -> bool {
        self.flag & ACT_FRAME_RANGE != 0 && self.flag & ACT_CYCLIC != 0
    }

    /// `Action::get_frame_range`: the range set by hand, else that of the keys.
    #[must_use]
    pub fn get_frame_range(&self) -> [f32; 2] {
        if self.flag & ACT_FRAME_RANGE != 0 {
            return [self.frame_start, self.frame_end];
        }
        self.get_frame_range_of_keys(false)
    }

    /// `Action::get_frame_range_of_slot`.
    #[must_use]
    pub fn get_frame_range_of_slot(&self, slot: SlotHandle) -> [f32; 2] {
        if self.flag & ACT_FRAME_RANGE != 0 {
            return [self.frame_start, self.frame_end];
        }
        frame_range_of_fcurves(self.fcurves_for_slot(slot).iter(), false)
    }

    /// `Action::get_frame_range_of_keys`.
    #[must_use]
    pub fn get_frame_range_of_keys(&self, include_modifiers: bool) -> [f32; 2] {
        frame_range_of_fcurves(self.fcurves_all(), include_modifiers)
    }

    /// `legacy::action_fcurves_remove`: the F-Curves of a slot whose path starts like this.
    pub fn fcurves_remove(&mut self, slot: SlotHandle, rna_path_prefix: &str) -> bool {
        let Some(bag) = self.channelbag_for_slot_mut(slot).filter(|_| !rna_path_prefix.is_empty()) else {
            return false;
        };
        let mut any = false;
        while let Some(i) = bag.fcurves.iter().position(|f| f.rna_path.starts_with(rna_path_prefix)) {
            bag.fcurve_detach(i);
            any = true;
        }
        any
    }
}

/// `get_frame_range_of_fcurves`.
fn frame_range_of_fcurves<'a>(fcurves: impl Iterator<Item = &'a FCurve>, include_modifiers: bool) -> [f32; 2] {
    let (mut min, mut max) = (999_999_999.0f32, -999_999_999.0f32);
    let mut found = false;
    for f in fcurves {
        if let Some([first, last]) = fcurve_calc_range(f, false) {
            min = min_ff(min, first);
            max = max_ff(max, last);
            found = true;
        }
        // The last modifier decides what the curve does beyond its keys.
        if let Some(m) = f.modifiers.last().filter(|_| include_modifiers) {
            match &m.data {
                FModifierData::Limits(d) => {
                    if d.flag & FCM_LIMIT_XMIN != 0 {
                        min = min_ff(min, d.rect.xmin);
                    }
                    if d.flag & FCM_LIMIT_XMAX != 0 {
                        max = max_ff(max, d.rect.xmax);
                    }
                }
                FModifierData::Cycles(d) => {
                    if d.before_mode != FCM_EXTRAPOLATE_NONE {
                        min = MINAFRAMEF;
                    }
                    if d.after_mode != FCM_EXTRAPOLATE_NONE {
                        max = MAXFRAMEF;
                    }
                }
                _ => (min, max) = (MINAFRAMEF, MAXFRAMEF),
            }
            found = true;
        }
    }
    if found { [max_ff(min, MINAFRAMEF), min_ff(max, MAXFRAMEF)] } else { [0.0, 0.0] }
}

// Reading.

/// `convert_legacy_animato_action`: an Action of before 4.4, with F-Curves and groups of its own,
/// as one with a slot and a layer.
fn read_legacy(r: &IdReader<'_>, act: &dna::bAction, action: &mut Action) {
    action.last_slot_handle = DNA_DEFAULT_ACTION_LAST_SLOT_HANDLE;
    let handle = action.slot_add();
    if let Some(slot) = action.slot_for_handle_mut(handle) {
        // The type of ID it was for, when the file says so.
        slot.idtype = act.idroot as i16;
        slot.identifier = slot.idtype_string() + "Legacy Slot";
    }
    action.layer_add(Some("Legacy Layer"));
    action.strip_add(0);

    let group_list = r.list::<dna::bActionGroup>(act.groups);
    let groups: Vec<ActionGroup> = group_list.iter().map(|(_, g)| ActionGroup::read(g)).collect();
    let group_index = |p: Ptr| group_list.iter().position(|(q, _)| *q == p);
    let mut fcurves: Vec<FCurve> =
        r.list::<dna::FCurve>(act.curves).iter().map(|(_, f)| fcurve_read(r, f, group_index)).collect();
    // Those in groups first, in the order of the groups, else in the order they had.
    fcurves.sort_by_key(|f| f.grp.unwrap_or(usize::MAX));
    let mut bag = Channelbag { slot_handle: handle, groups, fcurves };
    for (i, g) in bag.groups.iter_mut().enumerate() {
        g.fcurve_range_length = bag.fcurves.iter().filter(|f| f.grp == Some(i)).count();
    }
    bag.restore_channel_group_invariants();
    if let Some(data) = action.first_strip_data_mut() {
        data.channelbags.push(bag);
    }
}

impl Action {
    /// Reads the Action in an ID block with code `AC` (`action_blend_read_data`). Older files'
    /// Actions get their slot and layer, as the original's versioning gives them.
    #[must_use]
    pub fn read(block: BlockRef<'_>) -> Option<Action> {
        let act = block.typed_first::<dna::bAction>()?;
        let r = IdReader::new(block);
        let mut action = Action::read_dna(&r, &act, Ptr(block.bhead().old), format!("AC{}", block.id_name()));
        // `convert_legacy_animato_actions`.
        if is_before_slots(block.file) && action.layers.is_empty() && action.slots.is_empty() {
            read_legacy(&r, &act, &mut action);
        }
        Some(action)
    }

    /// An Action of the running program, or of a file with slots.
    #[must_use]
    pub fn read_dna(r: &IdReader<'_>, act: &dna::bAction, id: Ptr, id_name: String) -> Action {
        let strip = |p: Ptr| {
            let s = r.one::<dna::ActionStrip>(p)?;
            Some(ActionStrip {
                strip_type: s.strip_type,
                data_index: usize::try_from(s.data_index).unwrap_or(usize::MAX),
                frame_start: s.frame_start,
                frame_end: s.frame_end,
                frame_offset: s.frame_offset,
            })
        };
        let layer = |p: Ptr| {
            let l = r.one::<dna::ActionLayer>(p)?;
            Some(ActionLayer {
                name: str_of(&l.name).into_owned(),
                influence: l.influence,
                layer_flags: l.layer_flags,
                layer_mix_mode: l.layer_mix_mode,
                strips: r.pointers(l.strip_array, l.strip_array_num).into_iter().filter_map(strip).collect(),
            })
        };
        let slot = |p: Ptr| {
            let s = r.one::<dna::ActionSlot>(p)?;
            Some(ActionSlot {
                identifier: str_of(&s.identifier).into_owned(),
                idtype: s.idtype,
                handle: s.handle,
                slot_flags: s.slot_flags,
            })
        };
        let data = |p: Ptr| {
            let d = r.one::<dna::ActionStripKeyframeData>(p);
            let bags = d.map(|d| r.pointers(d.channelbag_array, d.channelbag_array_num)).unwrap_or_default();
            StripKeyframeData { channelbags: bags.into_iter().filter_map(|p| Channelbag::read(r, p)).collect() }
        };
        let marker = |(_, m): &(Ptr, dna::TimeMarker)| TimeMarker {
            frame: m.frame,
            name: str_of(&m.name).into_owned(),
            flag: m.flag,
        };
        Action {
            id_name,
            id,
            layers: r.pointers(act.layer_array, act.layer_array_num).into_iter().filter_map(layer).collect(),
            layer_active_index: act.layer_active_index,
            slots: r.pointers(act.slot_array, act.slot_array_num).into_iter().filter_map(slot).collect(),
            last_slot_handle: act.last_slot_handle,
            strip_keyframe_data: r
                .pointers(act.strip_keyframe_data_array, act.strip_keyframe_data_array_num)
                .into_iter()
                .map(data)
                .collect(),
            markers: r.list::<dna::TimeMarker>(act.markers).iter().map(marker).collect(),
            flag: act.flag,
            active_marker: act.active_marker,
            frame_start: act.frame_start,
            frame_end: act.frame_end,
        }
    }
}

/// Whether a file is from before 4.4.2, when Actions got slots and layers.
#[must_use]
pub fn is_before_slots(file: &blenloader::BlendFile) -> bool {
    let version = file.header.version;
    version < 404 || (version == 404 && file.subversion() < 2)
}

/// The Actions of a file (or program), by the address other data refers to them by.
#[derive(Clone, Default)]
pub struct Actions(pub FxHashMap<Ptr, Action>);

impl Actions {
    /// All Actions of a file.
    #[must_use]
    pub fn read(file: &blenloader::BlendFile) -> Actions {
        Actions(file.ids(*b"AC").filter_map(Action::read).map(|a| (a.id, a)).collect())
    }

    #[must_use]
    pub fn get(&self, id: Ptr) -> Option<&Action> {
        if id.is_null() { None } else { self.0.get(&id) }
    }

    pub fn get_mut(&mut self, id: Ptr) -> Option<&mut Action> {
        if id.is_null() { None } else { self.0.get_mut(&id) }
    }

    /// Adds an Action under an address of its own, which is the result.
    pub fn add(&mut self, mut action: Action) -> Ptr {
        let id = Ptr(self.0.keys().map(|p| p.0).max().unwrap_or(0xF) + 1);
        action.id = id;
        self.0.insert(id, action);
        id
    }
}

/// A use of an Action and one of its slots: by an ID, by the Action it had before tweak mode, or
/// by an NLA strip.
pub struct ActionUse<'a> {
    pub action: &'a mut Ptr,
    pub slot_handle: &'a mut SlotHandle,
    pub last_slot_identifier: &'a mut String,
}

/// `ActionSlotAssignmentResult`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotAssignment {
    Ok,
    SlotNotFromAction,
    SlotNotSuitable,
    MissingAction,
}

/// `generic_assign_action`: replaces the Action used, and finds the slot for the ID in the new
/// one. `action` may be null, for none.
pub fn generic_assign_action(actions: &mut Actions, id: &AnimatedId, action: Ptr, mut used: ActionUse<'_>) -> bool {
    if !used.action.is_null() {
        if *used.slot_handle != SLOT_UNASSIGNED {
            // The slot goes first, so that its name is remembered.
            generic_assign_action_slot(actions, id, SLOT_UNASSIGNED, &mut used);
        }
        *used.action = Ptr::NULL;
    }
    if action.is_null() {
        return true;
    }
    *used.action = action;
    let slot = actions.get(action).and_then(|a| a.slot_for_autoassign(id, used.last_slot_identifier));
    generic_assign_action_slot(actions, id, slot.unwrap_or(SLOT_UNASSIGNED), &mut used);
    true
}

/// `generic_assign_action_slot`: changes the slot used of the same Action; `slot` may be
/// [`SLOT_UNASSIGNED`].
pub fn generic_assign_action_slot(
    actions: &mut Actions,
    id: &AnimatedId,
    slot: SlotHandle,
    used: &mut ActionUse<'_>,
) -> SlotAssignment {
    let Some(action) = actions.get_mut(*used.action) else { return SlotAssignment::MissingAction };
    if slot != SLOT_UNASSIGNED {
        let Some(slot) = action.slot_for_handle(slot) else { return SlotAssignment::SlotNotFromAction };
        if !slot.is_suitable_for(id) {
            return SlotAssignment::SlotNotSuitable;
        }
    }
    // Remember the name of the slot that was used: it may have been renamed since.
    if let Some(old) = action.slot_for_handle(*used.slot_handle) {
        used.last_slot_identifier.clone_from(&old.identifier);
    }
    *used.slot_handle = SLOT_UNASSIGNED;
    if slot == SLOT_UNASSIGNED {
        return SlotAssignment::Ok;
    }
    action.slot_setup_for_id(slot, id);
    *used.slot_handle = slot;
    if let Some(s) = action.slot_for_handle(slot) {
        used.last_slot_identifier.clone_from(&s.identifier);
    }
    SlotAssignment::Ok
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fcurve::FCurve;

    // After source/blender/animrig/intern/action_test.cc (the parts about data, without Main).

    fn fcurve(path: &str, index: i32) -> FCurve {
        FCurve { rna_path: path.to_owned(), array_index: index, ..FCurve::new() }
    }

    #[test]
    fn slots_have_names_of_their_own() {
        let mut action = Action::new("test");
        let a = action.slot_add();
        let b = action.slot_add();
        assert_eq!(action.slot_for_handle(a).unwrap().identifier, "XXSlot");
        assert_eq!(action.slot_for_handle(b).unwrap().identifier, "XXSlot.001");
        assert_eq!((a, b), (DNA_DEFAULT_ACTION_LAST_SLOT_HANDLE + 1, DNA_DEFAULT_ACTION_LAST_SLOT_HANDLE + 2));
        // A removed slot's handle is not used again.
        assert!(action.slot_remove(b));
        assert!(!action.slot_remove(b));
        assert_eq!(action.slot_add(), b + 1);

        let cube = AnimatedId::new("OBKüüübus");
        let c = action.slot_add_for_id(&cube, "");
        let slot = action.slot_for_handle(c).unwrap();
        assert_eq!((slot.identifier.as_str(), slot.idtype, slot.display_name()), ("OBKüüübus", cube.idtype, "Küüübus"));
        // Again: another name. With an identifier from before, that one.
        let d = action.slot_add_for_id(&cube, "");
        assert_eq!(action.slot_for_handle(d).unwrap().identifier, "OBKüüübus.001");
        let e = action.slot_add_for_id(&cube, "XXOld");
        assert_eq!(action.slot_for_handle(e).unwrap().identifier, "OBOld");
        action.slot_display_name_define(e, "New Name");
        assert_eq!(action.slot_for_handle(e).unwrap().identifier, "OBNew Name");
        action.slot_idtype_define(e, idtype_number(*b"CA"));
        assert_eq!(action.slot_for_handle(e).unwrap().identifier, "CANew Name");
    }

    #[test]
    fn assigning_finds_the_slot_again() {
        let cube = AnimatedId::new("OBCube");
        let camera = AnimatedId::new("CACamera");
        let mut actions = Actions::default();
        let mut first = Action::new("first");
        let slot = first.slot_add_for_id(&cube, "");
        let first = actions.add(first);
        let mut second = Action::new("second");
        let any = second.slot_add();
        let second = actions.add(second);

        let (mut action, mut handle, mut last) = (Ptr::NULL, 0, String::new());
        let mut assign = |actions: &mut Actions, id: &AnimatedId, to: Ptr| {
            let used = ActionUse { action: &mut action, slot_handle: &mut handle, last_slot_identifier: &mut last };
            assert!(generic_assign_action(actions, id, to, used));
            (action, handle, last.clone())
        };
        assert_eq!(assign(&mut actions, &cube, first), (first, slot, "OBCube".into()));
        // The only slot for any type becomes one for objects.
        assert_eq!(assign(&mut actions, &cube, second), (second, any, "OBSlot".into()));
        assert_eq!(actions.get(second).unwrap().slots[0].identifier, "OBSlot");
        // Back: found by the name of the ID.
        assert_eq!(assign(&mut actions, &cube, first), (first, slot, "OBCube".into()));
        assert_eq!(assign(&mut actions, &cube, Ptr::NULL), (Ptr::NULL, 0, "OBCube".into()));
        // A camera has no slot there.
        assert_eq!(assign(&mut actions, &camera, first), (first, 0, "OBCube".into()));
        let mut used = ActionUse { action: &mut action, slot_handle: &mut handle, last_slot_identifier: &mut last };
        assert_eq!(generic_assign_action_slot(&mut actions, &camera, slot, &mut used), SlotAssignment::SlotNotSuitable);
        assert_eq!(
            generic_assign_action_slot(&mut actions, &cube, slot + 7, &mut used),
            SlotAssignment::SlotNotFromAction
        );
    }

    #[test]
    fn strip_data_goes_with_its_last_strip() {
        let mut action = Action::new("test");
        let layer = action.layer_add(None);
        for _ in 0..3 {
            action.strip_add(layer);
        }
        // Two strips that play the same data.
        let shared = ActionStrip { data_index: 0, ..action.layers[0].strips[1].clone() };
        action.layers[0].strips.push(shared);
        for (i, d) in action.strip_keyframe_data.iter_mut().enumerate() {
            d.channelbag_for_slot_ensure(i as i32 + 1);
        }
        assert!(action.strip_remove(layer, 0));
        assert_eq!(action.strip_keyframe_data.len(), 3, "the other strip still plays it");
        assert!(action.strip_remove(layer, 2));
        assert_eq!(action.strip_keyframe_data.len(), 2);
        let handles: Vec<i32> =
            action.layers[0].strips.iter().map(|s| action.strip_data(s).unwrap().channelbags[0].slot_handle).collect();
        assert_eq!(handles, [2, 3], "the strips still play what they did");
        assert!(!action.strip_remove(layer, 9));
    }

    /// The paths of a channelbag's F-Curves, with their groups.
    fn layout(bag: &Channelbag) -> Vec<(String, Option<&str>)> {
        bag.fcurves.iter().map(|f| (f.rna_path.clone(), f.grp.map(|g| bag.groups[g].name.as_str()))).collect()
    }

    #[test]
    fn groups_keep_their_curves_together() {
        let mut bag = Channelbag::default();
        bag.fcurve_insert(fcurve("a", 0), None);
        bag.fcurve_insert(fcurve("b", 0), Some("one"));
        bag.fcurve_insert(fcurve("c", 0), Some("two"));
        bag.fcurve_insert(fcurve("d", 0), Some("one"));
        assert!(bag.fcurves[2].flag & FCURVE_ACTIVE == 0);
        let want = |v: &[(&str, Option<&'static str>)]| -> Vec<(String, Option<&'static str>)> {
            v.iter().map(|&(p, g)| (p.to_owned(), g)).collect()
        };
        assert_eq!(layout(&bag), want(&[("b", Some("one")), ("d", Some("one")), ("c", Some("two")), ("a", None)]));
        // The first one added is the active one, wherever it is now.
        assert!(bag.fcurves[3].flag & FCURVE_ACTIVE != 0);

        // Into a group before its own place, and into one behind it.
        bag.fcurve_assign_to_channel_group(3, 0);
        assert_eq!(
            layout(&bag),
            want(&[("b", Some("one")), ("d", Some("one")), ("a", Some("one")), ("c", Some("two"))])
        );
        bag.fcurve_assign_to_channel_group(0, 1);
        assert_eq!(
            layout(&bag),
            want(&[("d", Some("one")), ("a", Some("one")), ("c", Some("two")), ("b", Some("two"))])
        );
        assert!(bag.fcurve_ungroup(0));
        assert_eq!(layout(&bag), want(&[("a", Some("one")), ("c", Some("two")), ("b", Some("two")), ("d", None)]));
        bag.channel_group_move_to_index(0, 1);
        assert_eq!(layout(&bag), want(&[("c", Some("two")), ("b", Some("two")), ("a", Some("one")), ("d", None)]));
        // The last curve of a group takes the group with it.
        assert!(bag.fcurve_detach(2).is_some_and(|f| f.rna_path == "a"));
        assert_eq!(bag.groups.len(), 1);
        bag.channel_group_create("two");
        assert_eq!(bag.groups[1].name, "two.001");
        assert!(bag.channel_group_remove(0));
        assert_eq!(layout(&bag), want(&[("c", None), ("b", None), ("d", None)]));
    }
}
