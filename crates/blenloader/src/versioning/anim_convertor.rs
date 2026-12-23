// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/grease_pencil_convert_legacy.cc (v5.3.1):
// `AnimDataConvertor` and `AnimDataFCurveConvertor`; with the parts of
// source/blender/animrig/intern/action.cc it calls: `action_add`, `Action::slot_add_for_id`,
// `Action::layer_keystrip_ensure`, `StripKeyframeData::channelbag_for_slot_ensure`,
// `Channelbag::{fcurve_append, fcurve_detach, channel_group_ensure, channel_group_create,
// fcurve_assign_to_channel_group, restore_channel_group_invariants}`, `action_fcurve_detach`,
// `action_fcurve_attach`, `action_fcurve_move`, `generic_assign_action`, and what
// `action_blend_write` makes of the first slot's channel bag (the legacy lists).

//! Moving animation from one ID to another while the grease pencil conversion renames the paths
//! of the F-curves: [`AnimDataConvertor`].
//!
//! Not ported, as the original does it for the live session only: the depsgraph tags
//! (`DEG_id_tag_update`, `DEG_relations_tag_update`) and the `has_changes` flag that only decides
//! them. Where the original moves an F-curve (a heap object) from one list to another, the file's
//! blocks live in the scope of their ID, so the move is a deep copy into the new owner's scope
//! and the removal of the old blocks.

use super::anim::{
    IdAt, action_is_layered, add_pointer_array, all_fcurves, all_nla_strips, animdata, animdata_ensure, path_block,
    set_string,
};
use super::attributes::unique_name_with;
use super::common::pointer_array;
use super::main_namemap::unique_id_name;
use crate::bmain::{ListAt, Main};
use core::mem::offset_of;
use dna::{
    ActionChannelbag, ActionLayer, ActionSlot, ActionStrip, ActionStripKeyframeData, AnimData, DnaDefault, FCurve, Ptr,
    bAction, bActionGroup,
};

/// What `AnimDataFCurveConvertor::convert_cb` gets: the file, the block the F-curve's pointers
/// are relative to (its action, or the ID for a driver), and the F-curve.
pub(super) type FCurveCallback = fn(&mut Main<'_>, usize, usize);

/// `AnimDataFCurveConvertor`: the path of one property before and after, relative to the
/// convertor's root paths, and what else to do to its F-curve.
#[derive(Clone, Copy)]
pub(super) struct FCurveConvertor {
    pub src: &'static str,
    pub dst: &'static str,
    pub convert_cb: Option<FCurveCallback>,
}

impl FCurveConvertor {
    pub(super) const fn new(src: &'static str, dst: &'static str) -> FCurveConvertor {
        FCurveConvertor { src, dst, convert_cb: None }
    }

    pub(super) const fn with_callback(src: &'static str, dst: &'static str, cb: FCurveCallback) -> FCurveConvertor {
        FCurveConvertor { src, dst, convert_cb: Some(cb) }
    }
}

/// `AnimDataConvertor`: converts the F-curves of an ID's animation (their paths, and what the
/// callbacks do), within that ID or moving them to another ID's animation.
pub(super) struct AnimDataConvertor {
    id_src: IdAt,
    id_dst: IdAt,
    /// `animdata_src` and `animdata_dst`: the blocks, taken when the convertor is made.
    animdata_src: Option<usize>,
    animdata_dst: Option<usize>,
    is_transfer_between_ids: bool,
    /// The NLA is skipped when moving between IDs.
    skip_nla: bool,
    /// If empty, every F-curve starting with `root_src` is rebased on `root_dst`.
    convertors: Vec<FCurveConvertor>,
    pub root_src: String,
    pub root_dst: String,
    /// The F-curves to move, of the main action, the temporary action, and the drivers.
    from_main_action: Vec<usize>,
    from_tmp_action: Vec<usize>,
    from_drivers: Vec<usize>,
}

impl AnimDataConvertor {
    /// The constructor for F-curves within one ID's animation data.
    pub(super) fn within(main: &Main<'_>, id: IdAt, convertors: Vec<FCurveConvertor>) -> AnimDataConvertor {
        let adt = animdata(main, id);
        AnimDataConvertor {
            id_src: id,
            id_dst: id,
            animdata_src: adt,
            animdata_dst: adt,
            is_transfer_between_ids: false,
            skip_nla: false,
            convertors,
            root_src: String::new(),
            root_dst: String::new(),
            from_main_action: Vec::new(),
            from_tmp_action: Vec::new(),
            from_drivers: Vec::new(),
        }
    }

    /// The constructor for moving F-curves from one ID to another.
    pub(super) fn between(
        main: &Main<'_>,
        id_dst: IdAt,
        id_src: IdAt,
        convertors: Vec<FCurveConvertor>,
    ) -> AnimDataConvertor {
        AnimDataConvertor {
            id_src,
            id_dst,
            animdata_src: animdata(main, id_src),
            animdata_dst: animdata(main, id_dst),
            is_transfer_between_ids: true,
            skip_nla: true,
            convertors,
            root_src: String::new(),
            root_dst: String::new(),
            from_main_action: Vec::new(),
            from_tmp_action: Vec::new(),
            from_drivers: Vec::new(),
        }
    }

    /// `is_valid`: the source has animation data.
    fn is_valid(&self) -> bool {
        self.animdata_src.is_some()
    }

    fn adt_src(&self, main: &Main<'_>) -> Option<AnimData> {
        self.animdata_src.and_then(|b| main.get::<AnimData>(b, 0))
    }

    /// The source's action and temporary action (`animdata_src->action`, `->tmpact`).
    fn source_actions(&self, main: &Main<'_>) -> (Option<usize>, Option<usize>) {
        let Some(adt) = self.adt_src(main) else { return (None, None) };
        (main.resolve(self.id_src.0, adt.action), main.resolve(self.id_src.0, adt.tmpact))
    }

    /// `animdata_fcurve_foreach`: the F-curves the original's iteration calls back for, each with
    /// the action it is in (none for a drivers): the action, the temporary action, the drivers,
    /// then the NLA strips' actions. (Layered actions only: `foreach_fcurve_in_action` goes over
    /// every slot's channel bag.)
    fn visited(&self, main: &Main<'_>) -> Vec<(Option<usize>, usize)> {
        let Some(adt) = self.adt_src(main) else { return Vec::new() };
        let owner = self.id_src.0;
        let mut out: Vec<(Option<usize>, usize)> = Vec::new();
        for a in [adt.action, adt.tmpact].into_iter().filter_map(|a| main.resolve(owner, a)) {
            out.extend(all_fcurves(main, a).into_iter().map(|f| (Some(a), f)));
        }
        out.extend(main.list(owner, adt.drivers.first_).into_iter().map(|f| (None, f)));
        if self.skip_nla {
            return out;
        }
        for s in all_nla_strips(main, self.id_src) {
            if let Some(a) = main.get::<dna::NlaStrip>(s, 0).and_then(|strip| main.resolve(owner, strip.act)) {
                out.extend(all_fcurves(main, a).into_iter().map(|f| (Some(a), f)));
            }
        }
        out
    }

    /// `FCurve::rna_path()`.
    fn path_of(&self, main: &Main<'_>, owner_action: Option<usize>, f: usize) -> String {
        path_block(main, owner_action.unwrap_or(self.id_src.0), f)
            .map(|p| dna::str_of(main.data(p)).into_owned())
            .unwrap_or_default()
    }

    /// `animation_fcurve_is_valid`: only drivers and the actions directly assigned (not those of
    /// the NLA) are looked at, and only the paths that start with the source root.
    fn animation_fcurve_is_valid(&self, main: &Main<'_>, owner_action: Option<usize>, path: &str) -> bool {
        if !self.is_valid() {
            return false;
        }
        let (action, tmpact) = self.source_actions(main);
        if let Some(a) = owner_action
            && Some(a) != action
            && Some(a) != tmpact
        {
            return false;
        }
        path.starts_with(&self.root_src)
    }

    /// The destination path the convertors give to a source path: the convertor that matches its
    /// whole path (the root and a `src` of the convertor's), and its destination.
    fn full_path_match(&self, path: &str) -> Option<(FCurveConvertor, String)> {
        self.convertors.iter().find(|c| path == format!("{}{}", self.root_src, c.src)).map(|c| {
            let dst = format!("{}{}", self.root_dst, c.dst);
            (*c, dst)
        })
    }

    /// `source_has_animation_to_convert`: whether the source has F-curves to convert or move.
    pub(super) fn source_has_animation_to_convert(&self, main: &Main<'_>) -> bool {
        if !self.is_valid() {
            return false;
        }
        if id_type(main, self.id_src) != id_type(main, self.id_dst) {
            return true;
        }
        self.visited(main).into_iter().any(|(owner_action, f)| {
            let path = self.path_of(main, owner_action, f);
            if !self.animation_fcurve_is_valid(main, owner_action, &path) {
                return false;
            }
            self.convertors.is_empty() || self.full_path_match(&path).is_some()
        })
    }

    /// `fcurves_convert`: gives the F-curves their new paths (and runs the callbacks). Those that
    /// are to move stay where they are until `fcurves_convert_finalize`.
    pub(super) fn fcurves_convert(&mut self, main: &mut Main<'_>) {
        if !self.is_valid() {
            return;
        }
        let (action, tmpact) = self.source_actions(main);
        for (owner_action, f) in self.visited(main) {
            let path = self.path_of(main, owner_action, f);
            let (convertor, dst) = if self.convertors.is_empty() {
                // `fcurve_root_path_convert_cb`: no check of the action it is in.
                if !path.starts_with(&self.root_src) {
                    continue;
                }
                (None, format!("{}{}", self.root_dst, path.get(self.root_src.len()..).unwrap_or_default()))
            } else {
                // `fcurve_full_path_convert_cb`.
                if !self.animation_fcurve_is_valid(main, owner_action, &path) {
                    continue;
                }
                let Some((c, dst)) = self.full_path_match(&path) else { continue };
                (Some(c), dst)
            };
            // `fcurve_convert_cb`.
            if let Some(p) = path_block(main, owner_action.unwrap_or(self.id_src.0), f) {
                set_string(main, p, &dst);
            }
            if let Some(cb) = convertor.and_then(|c| c.convert_cb) {
                cb(main, owner_action.unwrap_or(self.id_src.0), f);
            }
            if !self.is_transfer_between_ids {
                continue;
            }
            match owner_action {
                Some(a) if Some(a) == action => self.from_main_action.push(f),
                Some(a) if Some(a) == tmpact => self.from_tmp_action.push(f),
                Some(_) => {}
                None => self.from_drivers.push(f),
            }
        }
    }

    /// `fcurves_convert_finalize`: between two IDs, moves the F-curves `fcurves_convert` found
    /// to the destination's animation data (making it, with an action and a slot, if it has
    /// none). Within one ID there is nothing left to do.
    pub(super) fn fcurves_convert_finalize(&mut self, main: &mut Main<'_>) {
        if !self.is_valid() || self.id_src.1 == self.id_dst.1 {
            return;
        }
        if self.from_main_action.is_empty() && self.from_tmp_action.is_empty() && self.from_drivers.is_empty() {
            return;
        }
        let adt_dst = match self.animdata_dst {
            Some(b) => b,
            None => {
                let b = animdata_ensure(main, self.id_dst);
                self.animdata_dst = Some(b);
                b
            }
        };
        let mut touched: Vec<usize> = Vec::new();
        for tmp in [false, true] {
            let curves = if tmp {
                std::mem::take(&mut self.from_tmp_action)
            } else {
                std::mem::take(&mut self.from_main_action)
            };
            if curves.is_empty() {
                continue;
            }
            self.move_to_action(main, adt_dst, tmp, &curves, &mut touched);
        }
        if !self.from_drivers.is_empty() {
            self.move_drivers(main, adt_dst);
        }
        for a in touched {
            sync_legacy_lists(main, a);
        }
    }

    /// The `fcurves_move` lambda, and the creation of the action before it when the destination
    /// has none (`!animdata_dst->action`, or `->tmpact`).
    fn move_to_action(
        &self,
        main: &mut Main<'_>,
        adt_dst: usize,
        tmp: bool,
        curves: &[usize],
        touched: &mut Vec<usize>,
    ) {
        let Some(src_adt) = self.adt_src(main) else { return };
        let src_ptr = if tmp { src_adt.tmpact } else { src_adt.action };
        let Some(action_src) = main.resolve(self.id_src.0, src_ptr) else {
            main.miss("4.3.3 grease pencil animation moved from an action of another file");
            return;
        };
        let current = main.get::<AnimData>(adt_dst, 0).map_or(Ptr::NULL, |a| if tmp { a.tmpact } else { a.action });
        if current.is_null() {
            // A new action named like the source's, with a slot for the destination, assigned.
            let name = id_name(main, action_src);
            let action = action_add(main, &name);
            slot_add_for_id(main, action, self.id_dst);
            generic_assign_action(main, adt_dst, self.id_dst, action, tmp);
        }
        let Some(adt) = main.get::<AnimData>(adt_dst, 0) else { return };
        let (ptr, slot_handle) = if tmp { (adt.tmpact, adt.tmp_slot_handle) } else { (adt.action, adt.slot_handle) };
        let Some(action_dst) = main.resolve(self.id_dst.0, ptr) else {
            main.miss("4.3.3 grease pencil animation moved to an action of another file");
            return;
        };
        for &f in curves {
            action_fcurve_move(main, action_dst, slot_handle, action_src, f);
        }
        touched.extend([action_src, action_dst]);
    }

    /// `fcurves_move_between_listbases` for the drivers.
    fn move_drivers(&mut self, main: &mut Main<'_>, adt_dst: usize) {
        let Some(adt_src) = self.animdata_src else { return };
        let src_at = ListAt { block: adt_src, offset: offset_of!(AnimData, drivers) };
        let dst_at = ListAt { block: adt_dst, offset: offset_of!(AnimData, drivers) };
        for f in std::mem::take(&mut self.from_drivers) {
            main.remlink(src_at, f);
            main.modify::<FCurve>(f, 0, |c| (c.next, c.prev, c.grp) = (Ptr::NULL, Ptr::NULL, Ptr::NULL));
            let copy = main.copy_deep(f, self.id_dst.0);
            main.addtail(dst_at, copy);
            main.remove_deep(f, &[]);
        }
    }
}

/// `ID::id_type`: the two letters of the ID's name.
fn id_type(main: &Main<'_>, id: IdAt) -> Option<[u8; 2]> {
    let name = main.data(id.1).get(offset_of!(dna::ID, name)..)?;
    Some([*name.first()?, *name.get(1)?])
}

/// The name of an ID without the code of its type.
fn id_name(main: &Main<'_>, id: usize) -> String {
    let name = main.data(id).get(offset_of!(dna::ID, name)..).map(dna::str_of).unwrap_or_default();
    name.get(2..).unwrap_or_default().to_owned()
}

// ---- Pointer arrays ----------------------------------------------------------------------------

/// A pointer array in `owner`'s scope written anew with `items`; the block it was in is dropped.
fn rewrite_array(main: &mut Main<'_>, owner: usize, old: Ptr, items: &[usize]) -> Ptr {
    if let Some(b) = main.resolve(owner, old) {
        main.remove(b);
    }
    add_pointer_array(main, owner, items)
}

// ---- Action: ID, slots, layers --------------------------------------------------------------------

/// `animrig::action_add`: `BKE_action_add` (an ID of the name, made unique, with the action
/// defaults) and `id_us_min` for the default user, so it has none.
fn action_add(main: &mut Main<'_>, name: &str) -> usize {
    // `MAX_ID_NAME - 2` bytes.
    let mut cut = [0u8; 256];
    dna::set_str(&mut cut, if name.is_empty() { "Action" } else { name });
    let name = unique_id_name(main, *b"AC", &dna::str_of(&cut));
    let mut action = bAction::dna_default();
    dna::set_str(&mut action.id.name, &format!("AC{name}"));
    action.id.us = 0;
    main.add_id(*b"AC", &action)
}

/// `Action::slot_add_for_id`: a slot of the type of the ID, named like the ID's last used slot
/// (or like the ID), with the type's prefix, unique among the action's slots.
fn slot_add_for_id(main: &mut Main<'_>, action: usize, id: IdAt) {
    let Some(a) = main.get::<bAction>(action, 0) else { return };
    let slots = pointer_array(main, action, a.slot_array, a.slot_array_num);
    // `slot_allocate`: the next handle, and the "expanded" flag.
    let handle = a.last_slot_handle + 1;
    // The ID's code, as `ID::id_type()` makes the slot's type.
    let code = id_type(main, id).unwrap_or([0; 2]);
    let idtype = i16::from_le_bytes(code);
    // The ID's last used slot identifier, else its name (with the code).
    let last = animdata(main, id)
        .and_then(|b| main.get::<AnimData>(b, 0))
        .map(|adt| dna::str_of(&adt.last_slot_identifier).into_owned());
    let wanted = match last.filter(|l| !l.is_empty()) {
        Some(l) => l,
        None => main.data(id.1).get(offset_of!(dna::ID, name)..).map(dna::str_of).unwrap_or_default().into_owned(),
    };
    // `slot_identifier_define` (unique among the others), then `identifier_ensure_prefix`.
    let others: Vec<String> = slots
        .iter()
        .filter_map(|&s| main.get::<ActionSlot>(s, 0))
        .map(|s| dna::str_of(&s.identifier).into_owned())
        .collect();
    let mut cut = [0u8; 258];
    dna::set_str(&mut cut, &wanted);
    let mut identifier = [0u8; 258];
    dna::set_str(&mut identifier, &unique_name_with('.', &dna::str_of(&cut), |n| others.iter().any(|o| o == n)));
    if let Some(prefix) = identifier.get_mut(..2) {
        prefix.copy_from_slice(&code);
    }
    let mut slot: ActionSlot = bytemuck::Zeroable::zeroed();
    slot.identifier = identifier;
    slot.idtype = idtype;
    slot.handle = handle;
    // `Slot::Flags::Expanded`.
    slot.slot_flags = 1;
    let slot = main.add_struct(action, &slot);
    let mut all = slots;
    all.push(slot);
    let array = rewrite_array(main, action, a.slot_array, &all);
    main.modify::<bAction>(action, 0, |a| {
        a.last_slot_handle = handle;
        (a.slot_array, a.slot_array_num) = (array, all.len() as i32);
        // A layered action has no `idroot`.
        a.idroot = 0;
    });
}

/// `generic_assign_action` (through `assign_action` or `assign_tmpaction`) for an action just made,
/// in a place of the animation data that has none: the action gets a user, the slot comes from
/// `generic_slot_for_autoassign` with the last identifier of that place (`last_slot_identifier`,
/// or `tmp_last_slot_identifier`), and `generic_assign_action_slot` assigns it. When none suits
/// (the new slot was named after a last identifier of another ID type), the handle stays
/// unassigned, as in the original, and `action_fcurve_attach` then loses the F-curves.
fn generic_assign_action(main: &mut Main<'_>, adt: usize, id: IdAt, action: usize, tmp: bool) {
    let ptr = main.address(action);
    main.modify::<bAction>(action, 0, |a| a.id.us += 1);
    let Some(a) = main.get::<AnimData>(adt, 0) else { return };
    let (old_handle, last) = if tmp {
        (a.tmp_slot_handle, dna::str_of(&a.tmp_last_slot_identifier).into_owned())
    } else {
        (a.slot_handle, dna::str_of(&a.last_slot_identifier).into_owned())
    };
    let slots = action_slots(main, action);
    let chosen = generic_slot_for_autoassign(main, &slots, id, &last);
    // `generic_assign_action_slot`: a slot of the new action with the handle the animation data
    // still held has its identifier copied as the last used one first.
    let unassigned = slots.iter().find(|s| s.handle == old_handle).map(|s| s.identifier);
    main.modify::<AnimData>(adt, 0, |a| {
        let (action_ref, handle_ref, identifier_ref) = if tmp {
            (&mut a.tmpact, &mut a.tmp_slot_handle, &mut a.tmp_last_slot_identifier)
        } else {
            (&mut a.action, &mut a.slot_handle, &mut a.last_slot_identifier)
        };
        *action_ref = ptr;
        *handle_ref = 0;
        if let Some(identifier) = unassigned {
            *identifier_ref = identifier;
        }
        // `slot_setup_for_id` has nothing to do: the new action's one slot has the ID's type.
        if let Some(slot) = chosen {
            *handle_ref = slot.handle;
            *identifier_ref = slot.identifier;
        }
    });
}

/// The slots of an action, in order.
fn action_slots(main: &Main<'_>, action: usize) -> Vec<ActionSlot> {
    let Some(a) = main.get::<bAction>(action, 0) else { return Vec::new() };
    pointer_array(main, action, a.slot_array, a.slot_array_num)
        .into_iter()
        .filter_map(|s| main.get::<ActionSlot>(s, 0))
        .collect()
}

/// `generic_slot_for_autoassign`: the slot named by the last used identifier (an untyped `XX` one
/// first tried with the ID's type, a typed one last tried untyped), else the one named like the
/// ID, else the action's only slot when it has no type. `slot_find_by_identifier` takes the
/// first slot of that identifier, which must suit the ID (`Slot::is_suitable_for`).
fn generic_slot_for_autoassign(main: &Main<'_>, slots: &[ActionSlot], id: IdAt, last: &str) -> Option<ActionSlot> {
    let full_name = main.data(id.1).get(offset_of!(dna::ID, name)..).map(dna::str_of).unwrap_or_default();
    let code = full_name.get(..2).unwrap_or_default();
    let idtype = id_type(main, id).map_or(0, i16::from_le_bytes);
    let find = |identifier: &str| {
        slots
            .iter()
            .find(|s| dna::str_of(&s.identifier) == identifier)
            .filter(|s| s.idtype == 0 || s.idtype == idtype)
            .copied()
    };
    if !last.is_empty() {
        let typed = last.get(..2) != Some("XX");
        let rest = last.get(2..).unwrap_or_default();
        if !typed && let Some(s) = find(&format!("{code}{rest}")) {
            return Some(s);
        }
        if let Some(s) = find(last) {
            return Some(s);
        }
        if typed && let Some(s) = find(&format!("XX{rest}")) {
            return Some(s);
        }
    }
    if let Some(s) = find(&full_name) {
        return Some(s);
    }
    match slots {
        [only] if only.idtype == 0 => Some(*only),
        _ => None,
    }
}

/// `Action::layer_keystrip_ensure`: the first layer and its first strip (a keyframe one, with its
/// data), made if missing; returns the block of the strip's data.
fn layer_keystrip_ensure(main: &mut Main<'_>, action: usize) -> Option<usize> {
    let a = main.get::<bAction>(action, 0)?;
    let mut layers = pointer_array(main, action, a.layer_array, a.layer_array_num);
    if layers.is_empty() {
        let mut layer = ActionLayer::dna_default();
        dna::set_str(&mut layer.name, "Layer");
        let layer = main.add_struct(action, &layer);
        layers.push(layer);
        let array = rewrite_array(main, action, a.layer_array, &layers);
        main.modify::<bAction>(action, 0, |a| {
            (a.layer_array, a.layer_array_num, a.layer_active_index) = (array, 1, 0);
            a.idroot = 0;
        });
    }
    let layer_block = *layers.first()?;
    let layer = main.get::<ActionLayer>(layer_block, 0)?;
    let mut strips = pointer_array(main, action, layer.strip_array, layer.strip_array_num);
    if strips.is_empty() {
        // `Strip::create`: the strip's data is added to the action first.
        let a = main.get::<bAction>(action, 0)?;
        let mut datas = pointer_array(main, action, a.strip_keyframe_data_array, a.strip_keyframe_data_array_num);
        let data: ActionStripKeyframeData = bytemuck::Zeroable::zeroed();
        let data = main.add_struct(action, &data);
        datas.push(data);
        let array = rewrite_array(main, action, a.strip_keyframe_data_array, &datas);
        main.modify::<bAction>(action, 0, |a| {
            (a.strip_keyframe_data_array, a.strip_keyframe_data_array_num) = (array, datas.len() as i32);
        });
        let mut strip = ActionStrip::dna_default();
        strip.strip_type = 0;
        strip.data_index = datas.len() as i32 - 1;
        let strip = main.add_struct(action, &strip);
        strips.push(strip);
        let array = rewrite_array(main, action, layer.strip_array, &strips);
        main.modify::<ActionLayer>(layer_block, 0, |l| {
            (l.strip_array, l.strip_array_num) = (array, strips.len() as i32)
        });
    }
    let strip = main.get::<ActionStrip>(*strips.first()?, 0)?;
    let a = main.get::<bAction>(action, 0)?;
    pointer_array(main, action, a.strip_keyframe_data_array, a.strip_keyframe_data_array_num)
        .get(usize::try_from(strip.data_index).ok()?)
        .copied()
}

/// The channel bags of an action in the order `action_fcurve_detach` visits them: by layer, by
/// strip (keyframe ones), by the strip's data.
fn bags_in_order(main: &Main<'_>, action: usize) -> Vec<usize> {
    let Some(a) = main.get::<bAction>(action, 0) else { return Vec::new() };
    let datas = pointer_array(main, action, a.strip_keyframe_data_array, a.strip_keyframe_data_array_num);
    let mut out = Vec::new();
    for l in pointer_array(main, action, a.layer_array, a.layer_array_num) {
        let Some(layer) = main.get::<ActionLayer>(l, 0) else { continue };
        for s in pointer_array(main, action, layer.strip_array, layer.strip_array_num) {
            let Some(strip) = main.get::<ActionStrip>(s, 0).filter(|s| s.strip_type == 0) else { continue };
            let Some(data) = usize::try_from(strip.data_index).ok().and_then(|i| datas.get(i)) else { continue };
            let Some(data) = main.get::<ActionStripKeyframeData>(*data, 0) else { continue };
            out.extend(pointer_array(main, action, data.channelbag_array, data.channelbag_array_num));
        }
    }
    out
}

/// `StripKeyframeData::channelbag_for_slot_ensure`: the slot's channel bag in this strip data,
/// added at the end if there is none.
fn channelbag_for_slot_ensure(
    main: &mut Main<'_>,
    action: usize,
    data_block: usize,
    slot_handle: i32,
) -> Option<usize> {
    let data = main.get::<ActionStripKeyframeData>(data_block, 0)?;
    let mut bags = pointer_array(main, action, data.channelbag_array, data.channelbag_array_num);
    if let Some(&b) =
        bags.iter().find(|&&b| main.get::<ActionChannelbag>(b, 0).is_some_and(|b| b.slot_handle == slot_handle))
    {
        return Some(b);
    }
    let mut bag: ActionChannelbag = bytemuck::Zeroable::zeroed();
    bag.slot_handle = slot_handle;
    let bag = main.add_struct(action, &bag);
    bags.push(bag);
    let array = rewrite_array(main, action, data.channelbag_array, &bags);
    main.modify::<ActionStripKeyframeData>(data_block, 0, |d| {
        (d.channelbag_array, d.channelbag_array_num) = (array, bags.len() as i32);
    });
    Some(bag)
}

// ---- Channel bags ----------------------------------------------------------------------------------

/// A channel bag as a list of its F-curves and one of its groups, edited together and written back
/// by `store`.
struct Bag {
    action: usize,
    block: usize,
    fcurves: Vec<usize>,
    groups: Vec<usize>,
}

impl Bag {
    fn load(main: &Main<'_>, action: usize, block: usize) -> Option<Bag> {
        let b = main.get::<ActionChannelbag>(block, 0)?;
        Some(Bag {
            action,
            block,
            fcurves: pointer_array(main, action, b.fcurve_array, b.fcurve_array_num),
            groups: pointer_array(main, action, b.group_array, b.group_array_num),
        })
    }

    /// `Channelbag::restore_channel_group_invariants`: the groups' ranges follow each other from
    /// the start, and every F-curve points at its group (none for the others); then the arrays
    /// are written.
    fn store(&self, main: &mut Main<'_>) {
        let Some(b) = main.get::<ActionChannelbag>(self.block, 0) else { return };
        let mut start = 0i32;
        let mut ranges = Vec::new();
        for &g in &self.groups {
            let len = main.get::<bActionGroup>(g, 0).map_or(0, |g| g.fcurve_range_length);
            main.modify::<bActionGroup>(g, 0, |g| g.fcurve_range_start = start);
            ranges.push((g, usize::try_from(start).unwrap_or(0), usize::try_from(len).unwrap_or(0)));
            start += len;
        }
        for &f in &self.fcurves {
            main.modify::<FCurve>(f, 0, |f| f.grp = Ptr::NULL);
        }
        for (g, start, len) in ranges {
            let address = main.address(g);
            for &f in self.fcurves.iter().skip(start).take(len) {
                main.modify::<FCurve>(f, 0, |f| f.grp = address);
            }
        }
        let fcurve_array = rewrite_array(main, self.action, b.fcurve_array, &self.fcurves);
        let group_array = rewrite_array(main, self.action, b.group_array, &self.groups);
        main.modify::<ActionChannelbag>(self.block, 0, |b| {
            (b.fcurve_array, b.fcurve_array_num) = (fcurve_array, self.fcurves.len() as i32);
            (b.group_array, b.group_array_num) = (group_array, self.groups.len() as i32);
        });
    }

    /// `Channelbag::fcurve_detach`: the F-curve leaves the bag (and its group, which goes with it
    /// if it was the group's last). False if it isn't in this bag.
    fn fcurve_detach(&mut self, main: &mut Main<'_>, f: usize) -> bool {
        let Some(index) = self.fcurves.iter().position(|&c| c == f) else { return false };
        // `channel_group_containing_index`.
        let containing = self.groups.iter().position(|&g| {
            main.get::<bActionGroup>(g, 0).is_some_and(|g| {
                let start = i64::from(g.fcurve_range_start);
                (start..start + i64::from(g.fcurve_range_length)).contains(&(index as i64))
            })
        });
        if let Some(gi) = containing
            && let Some(&g) = self.groups.get(gi)
        {
            let length = main.get::<bActionGroup>(g, 0).map_or(0, |g| g.fcurve_range_length) - 1;
            main.modify::<bActionGroup>(g, 0, |g| g.fcurve_range_length = length);
            if length <= 0 {
                // `channel_group_remove_raw`.
                self.groups.remove(gi);
                main.remove(g);
            }
        }
        self.fcurves.remove(index);
        main.modify::<FCurve>(f, 0, |f| f.grp = Ptr::NULL);
        self.store(main);
        true
    }

    /// `Channelbag::fcurve_append`: at the end, in no group.
    fn fcurve_append(&mut self, main: &mut Main<'_>, f: usize) {
        main.modify::<FCurve>(f, 0, |f| f.grp = Ptr::NULL);
        self.fcurves.push(f);
        self.store(main);
    }

    /// `Channelbag::channel_group_ensure`: the group of this name, or a new one (`channel_group_create`)
    /// after the last group's range, selected, with a unique name, pointing back at this bag.
    fn channel_group_ensure(&mut self, main: &mut Main<'_>, name: &str) -> usize {
        let named: Vec<(usize, String)> = self
            .groups
            .iter()
            .filter_map(|&g| main.get::<bActionGroup>(g, 0).map(|a| (g, dna::str_of(&a.name).into_owned())))
            .collect();
        if let Some((g, _)) = named.iter().find(|(_, n)| n == name) {
            return *g;
        }
        let mut group: bActionGroup = bytemuck::Zeroable::zeroed();
        group.fcurve_range_start = self
            .groups
            .last()
            .and_then(|&l| main.get::<bActionGroup>(l, 0))
            .map_or(0, |l| l.fcurve_range_start + l.fcurve_range_length);
        group.channelbag = main.address(self.block);
        // `AGRP_SELECTED`.
        group.flag = 1;
        let unique =
            unique_name_with('.', if name.is_empty() { "Group" } else { name }, |n| named.iter().any(|(_, o)| o == n));
        dna::set_str(&mut group.name, &unique);
        let g = main.add_struct(self.action, &group);
        self.groups.push(g);
        g
    }

    /// `Channelbag::fcurve_assign_to_channel_group` for an F-curve in no group (the one
    /// `fcurve_append` just added): it moves to the end of the group's range, which grows.
    fn fcurve_assign_to_channel_group(&mut self, main: &mut Main<'_>, f: usize, group: usize) -> bool {
        let Some(index) = self.fcurves.iter().position(|&c| c == f) else { return false };
        if !self.groups.contains(&group) {
            return false;
        }
        let Some(g) = main.get::<bActionGroup>(group, 0) else { return false };
        // `array_shift_range` of the one F-curve to where the range ends.
        let to = usize::try_from(g.fcurve_range_start + g.fcurve_range_length).unwrap_or(0).min(self.fcurves.len() - 1);
        let curve = self.fcurves.remove(index);
        self.fcurves.insert(to, curve);
        main.modify::<bActionGroup>(group, 0, |g| g.fcurve_range_length += 1);
        self.store(main);
        true
    }
}

// ---- Moving an F-curve between actions -------------------------------------------------------------

/// `action_fcurve_detach`: the F-curve leaves whichever channel bag of the action holds it.
fn action_fcurve_detach(main: &mut Main<'_>, action: usize, f: usize) -> bool {
    for b in bags_in_order(main, action) {
        if let Some(mut bag) = Bag::load(main, action, b)
            && bag.fcurve_detach(main, f)
        {
            return true;
        }
    }
    false
}

/// Whether an action has a slot of that handle (`Action::slot_for_handle`).
pub(super) fn has_slot(main: &Main<'_>, action: usize, handle: i32) -> bool {
    action_slots(main, action).iter().any(|s| s.handle == handle)
}

/// `animrig::legacy::action_fcurves_remove`: a slot's F-curves on paths that start with `prefix` go.
pub(super) fn action_fcurves_remove(main: &mut Main<'_>, action: usize, slot_handle: i32, prefix: &str) {
    // `channelbag_for_action_slot`: the first one of the slot, and none without a slot.
    let of_slot = |b: &usize| main.get::<dna::ActionChannelbag>(*b, 0).is_some_and(|b| b.slot_handle == slot_handle);
    let Some(bag) = bags_in_order(main, action).into_iter().find(of_slot).filter(|_| slot_handle != 0) else { return };
    let Some(mut bag) = Bag::load(main, action, bag) else { return };
    let mut any = false;
    for f in super::anim::fcurves(main, action, slot_handle) {
        let path = super::anim::path_block(main, action, f).map(|b| dna::str_of(main.data(b)).into_owned());
        if path.is_some_and(|p| p.starts_with(prefix)) && bag.fcurve_detach(main, f) {
            main.modify::<FCurve>(f, 0, |c| (c.next, c.prev, c.grp) = (Ptr::NULL, Ptr::NULL, Ptr::NULL));
            main.remove_deep(f, &[]);
            any = true;
        }
    }
    if any {
        sync_legacy_lists(main, action);
    }
}

/// `action_fcurve_attach` for an F-curve that is not in the action (a copy made by
/// `action_fcurve_move`): at the end of the slot's channel bag, in the group of that name.
fn action_fcurve_attach(main: &mut Main<'_>, action: usize, slot_handle: i32, f: usize, group_name: Option<&str>) {
    let bag = layer_keystrip_ensure(main, action)
        .and_then(|data| channelbag_for_slot_ensure(main, action, data, slot_handle))
        .and_then(|bag| Bag::load(main, action, bag));
    let Some(mut bag) = bag else { return };
    bag.fcurve_append(main, f);
    if let Some(name) = group_name {
        let group = bag.channel_group_ensure(main, name);
        bag.fcurve_assign_to_channel_group(main, f, group);
    }
}

/// `action_fcurve_move`: the F-curve leaves its action's channel bag and goes to the slot's bag
/// of the other action, in a group of the same name. The block is in the source action's scope,
/// so what goes to the destination is a copy of it (and of what it owns), and the original goes.
fn action_fcurve_move(main: &mut Main<'_>, action_dst: usize, slot_dst: i32, action_src: usize, f: usize) {
    // The group's name is kept: the group goes if this was its last F-curve.
    let group_name = main
        .get::<FCurve>(f, 0)
        .and_then(|c| main.resolve(action_src, c.grp))
        .and_then(|g| main.get::<bActionGroup>(g, 0))
        .map(|g| dna::str_of(&g.name).into_owned());
    if !action_fcurve_detach(main, action_src, f) {
        main.miss("4.3.3 grease pencil animation of an F-curve that is in none of the action's channel bags");
        return;
    }
    // Nothing of the old action's lists goes with it, copied or removed.
    main.modify::<FCurve>(f, 0, |c| (c.next, c.prev, c.grp) = (Ptr::NULL, Ptr::NULL, Ptr::NULL));
    if !action_slots(main, action_dst).iter().any(|s| s.handle == slot_dst) {
        // `action_fcurve_attach` finds no slot of that handle (an action assigned without one):
        // the original prints an error and the F-curve, already out of its bag, is lost.
        main.remove_deep(f, &[]);
        return;
    }
    let copy = main.copy_deep(f, action_dst);
    main.remove_deep(f, &[]);
    action_fcurve_attach(main, action_dst, slot_dst, copy, group_name.as_deref());
}

/// What `action_blend_write` writes for older versions, and this file keeps in the action's lists
/// as `convert_legacy_actions` made them: the F-curves and groups of the first slot's channel bag
/// as `curves` and `groups`, each group's `channels` its F-curves, and `idroot` the first slot's
/// type. F-curves of other slots stand in no list.
fn sync_legacy_lists(main: &mut Main<'_>, action: usize) {
    let Some(a) = main.get::<bAction>(action, 0).filter(|a| action_is_layered(a) && a.slot_array_num > 0) else {
        return;
    };
    let Some(first) =
        pointer_array(main, action, a.slot_array, a.slot_array_num).first().and_then(|&s| main.get::<ActionSlot>(s, 0))
    else {
        return;
    };
    main.modify::<bAction>(action, 0, |a| a.idroot = i32::from(first.idtype));
    let mut listed: Option<Bag> = None;
    for b in bags_in_order(main, action) {
        let Some(bag) = Bag::load(main, action, b) else { continue };
        if listed.is_none() && main.get::<ActionChannelbag>(b, 0).is_some_and(|c| c.slot_handle == first.handle) {
            listed = Some(bag);
        } else {
            for f in bag.fcurves {
                main.modify::<FCurve>(f, 0, |f| (f.next, f.prev) = (Ptr::NULL, Ptr::NULL));
            }
        }
    }
    let (fcurves, groups) = listed.map(|b| (b.fcurves, b.groups)).unwrap_or_default();
    main.set_list(ListAt { block: action, offset: offset_of!(bAction, curves) }, &fcurves);
    main.set_list(ListAt { block: action, offset: offset_of!(bAction, groups) }, &groups);
    for &g in &groups {
        let Some(group) = main.get::<bActionGroup>(g, 0) else { continue };
        let start = usize::try_from(group.fcurve_range_start).unwrap_or(0);
        let len = usize::try_from(group.fcurve_range_length).unwrap_or(0);
        let range = fcurves.get(start..start + len).unwrap_or_default();
        let ends = (range.first().map(|&f| main.address(f)), range.last().map(|&f| main.address(f)));
        main.modify::<bActionGroup>(g, 0, |g| {
            g.channels = dna::ListBase { first_: ends.0.unwrap_or(Ptr::NULL), last_: ends.1.unwrap_or(Ptr::NULL) };
        });
    }
}
