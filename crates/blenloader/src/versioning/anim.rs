// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/anim_data.cc (`BKE_animdata_fix_paths` and the
// driver target map), source/blender/animrig/intern/versioning.cc (the conversion of legacy
// actions and of their users), the slot functions of source/blender/animrig/intern/action.cc, and
// `version_node_socket_index_animdata` of blenloader/intern/versioning_common.cc (v5.3.1).

//! Animation data in a file's blocks: the paths F-curves, drivers and driver targets animate, and
//! actions from before they had slots and layers (4.4).

use super::enums as e;
use super::nodes::{Tree, trees_of};
use crate::bmain::{ListAt, Main};
use core::mem::offset_of;
use dna::{ActionSlot, AnimData, FCurve, Ptr, bAction};
use rustc_hash::FxHashSet;

/// An ID that can be animated: its scope's owner and its block (they differ for a node tree
/// embedded in another ID).
pub(super) type IdAt = (usize, usize);

/// The codes of the IDs that can have animation data (`id_type_can_have_animdata`).
const ANIMATED: [&[u8; 2]; 25] = [
    b"OB", b"ME", b"MB", b"CU", b"KE", b"MA", b"TE", b"NT", b"LA", b"CA", b"WO", b"LS", b"SK", b"SC", b"MC", b"MS",
    b"GD", b"GP", b"CF", b"LP", b"CV", b"PT", b"VO", b"AR", b"LT",
];

/// The ID's `adt`: the first member after the `ID` in every animated type (`IdAdtTemplate`).
const ADT_OFFSET: usize = size_of::<dna::ID>();

/// Every animated ID of the file, then the node trees embedded in other IDs.
pub(super) fn animated_ids(main: &Main<'_>) -> Vec<IdAt> {
    let mut out: Vec<IdAt> = main
        .all_ids()
        .into_iter()
        .filter(|&i| main.blocks.get(i).is_some_and(|b| ANIMATED.iter().any(|c| b.code.starts_with(*c))))
        .map(|i| (i, i))
        .collect();
    out.extend(super::common::node_trees(main).into_iter().filter(|(owner, block)| owner != block));
    out
}

/// `BKE_animdata_from_id`: the block of an ID's animation data.
pub(super) fn animdata(main: &Main<'_>, id: IdAt) -> Option<usize> {
    main.resolve(id.0, main.pointer_at(id.1, ADT_OFFSET)).filter(|&b| main.get::<AnimData>(b, 0).is_some())
}

/// `BKE_animdata_ensure_id`.
pub(super) fn animdata_ensure(main: &mut Main<'_>, id: IdAt) -> usize {
    if let Some(b) = animdata(main, id) {
        return b;
    }
    let mut adt: AnimData = bytemuck::Zeroable::zeroed();
    adt.act_influence = 1.0;
    let b = main.add_struct(id.0, &adt);
    let ptr = main.address(b);
    main.set_pointer(id.1, ADT_OFFSET, ptr);
    b
}

/// Replaces the string at a pointer (same address).
pub(super) fn set_string(main: &mut Main<'_>, block: usize, s: &str) {
    let mut bytes = s.as_bytes().to_vec();
    bytes.push(0);
    main.set_raw(block, 0, bytes);
}

/// `action_is_layered`.
pub(super) fn action_is_layered(a: &bAction) -> bool {
    let layered = a.layer_array_num > 0 || a.slot_array_num > 0;
    layered || (a.curves.first_.is_null() && a.groups.first_.is_null())
}

/// The channel bags of an action (its `ActionChannelbag` blocks).
pub(super) fn channelbags(main: &Main<'_>, action: usize) -> Vec<usize> {
    let Some(a) = main.get::<bAction>(action, 0) else { return Vec::new() };
    super::common::pointer_array(main, action, a.strip_keyframe_data_array, a.strip_keyframe_data_array_num)
        .into_iter()
        .filter_map(|d| main.get::<dna::ActionStripKeyframeData>(d, 0))
        .flat_map(|d| super::common::pointer_array(main, action, d.channelbag_array, d.channelbag_array_num))
        .collect()
}

/// The F-curves animating a slot of an action (`fcurves_for_action_slot`), or all those of a
/// legacy action.
pub(super) fn fcurves(main: &Main<'_>, action: usize, slot_handle: i32) -> Vec<usize> {
    let Some(a) = main.get::<bAction>(action, 0) else { return Vec::new() };
    if !action_is_layered(&a) {
        return main.list(action, a.curves.first_);
    }
    channelbags(main, action)
        .into_iter()
        .filter_map(|b| main.get::<dna::ActionChannelbag>(b, 0))
        .filter(|b| b.slot_handle == slot_handle)
        .flat_map(|b| super::common::pointer_array(main, action, b.fcurve_array, b.fcurve_array_num))
        .collect()
}

/// Every F-curve of an action, legacy or layered.
pub(super) fn all_fcurves(main: &Main<'_>, action: usize) -> Vec<usize> {
    let Some(a) = main.get::<bAction>(action, 0) else { return Vec::new() };
    if !action_is_layered(&a) {
        return main.list(action, a.curves.first_);
    }
    channelbags(main, action)
        .into_iter()
        .filter_map(|b| main.get::<dna::ActionChannelbag>(b, 0))
        .flat_map(|b| super::common::pointer_array(main, action, b.fcurve_array, b.fcurve_array_num))
        .collect()
}

/// The strips of a track, those inside meta strips included.
fn nla_strips(main: &Main<'_>, owner: usize, first: Ptr, out: &mut Vec<usize>) {
    for s in main.list(owner, first) {
        out.push(s);
        if let Some(strip) = main.get::<dna::NlaStrip>(s, 0).filter(|_| out.len() < 100_000) {
            nla_strips(main, owner, strip.strips.first_, out);
        }
    }
}

/// The NLA tracks of an ID's animation data.
pub(super) fn all_nla_tracks(main: &Main<'_>, id: IdAt) -> Vec<usize> {
    let adt = animdata(main, id).and_then(|b| main.get::<AnimData>(b, 0));
    adt.map(|a| main.list(id.0, a.nla_tracks.first_)).unwrap_or_default()
}

/// Every NLA strip of an ID's animation data.
pub(super) fn all_nla_strips(main: &Main<'_>, id: IdAt) -> Vec<usize> {
    let mut out = Vec::new();
    for t in all_nla_tracks(main, id) {
        if let Some(track) = main.get::<dna::NlaTrack>(t, 0) {
            nla_strips(main, id.0, track.strips.first_, &mut out);
        }
    }
    out
}

/// The path of an F-curve (its string's block).
pub(super) fn path_block(main: &Main<'_>, owner: usize, fcurve: usize) -> Option<usize> {
    main.resolve(owner, main.get::<FCurve>(fcurve, 0)?.rna_path_ptr)
}

/// The strings `BKE_animdata_fix_paths` looks at for an ID: the paths of the F-curves of its
/// action, of its NLA strips' actions and of its drivers, and those of the drivers elsewhere that
/// read it.
fn paths_of(main: &Main<'_>, id: IdAt, targets: &[(Ptr, usize)]) -> Vec<usize> {
    let at = main.address(id.1);
    let mut out: Vec<usize> = targets.iter().filter(|(t, _)| *t == at).map(|&(_, s)| s).collect();
    let Some(adt) = animdata(main, id).and_then(|b| main.get::<AnimData>(b, 0)) else { return out };
    for (action, slot) in [(adt.action, adt.slot_handle), (adt.tmpact, adt.tmp_slot_handle)] {
        // An action without an assigned slot is left alone.
        if let Some(a) = main.resolve(id.0, action).filter(|_| slot != 0) {
            out.extend(fcurves(main, a, slot).into_iter().filter_map(|f| path_block(main, a, f)));
        }
    }
    for s in all_nla_strips(main, id) {
        let Some(strip) = main.get::<dna::NlaStrip>(s, 0) else { continue };
        if let Some(a) = main.resolve(id.0, strip.act) {
            out.extend(fcurves(main, a, strip.action_slot_handle).into_iter().filter_map(|f| path_block(main, a, f)));
        }
    }
    out.extend(main.list(id.0, adt.drivers.first_).into_iter().filter_map(|f| path_block(main, id.0, f)));
    out
}

/// The paths of a tree's animation: its action, its NLA strips and its drivers, and the drivers of
/// others that read it.
pub(super) fn paths_of_tree(main: &Main<'_>, tree: Tree) -> Vec<usize> {
    paths_of(main, tree_id(tree), &driver_targets(main))
}

/// `BKE_animdata_build_driver_target_map`: every driver target as (the ID it reads, the block of
/// its path).
fn driver_targets(main: &Main<'_>) -> Vec<(Ptr, usize)> {
    let mut out = Vec::new();
    for id in animated_ids(main) {
        let Some(adt) = animdata(main, id).and_then(|b| main.get::<AnimData>(b, 0)) else { continue };
        for d in main.list(id.0, adt.drivers.first_) {
            let driver = main.get::<FCurve>(d, 0).and_then(|f| main.resolve(id.0, f.driver));
            let Some(driver) = driver.and_then(|b| main.get::<dna::ChannelDriver>(b, 0)) else { continue };
            for v in main.list(id.0, driver.variables.first_) {
                let Some(var) = main.get::<dna::DriverVar>(v, 0) else { continue };
                for t in var.targets.iter().take(usize::try_from(var.num_targets).unwrap_or(0)) {
                    if let Some(path) = main.resolve(id.0, t.rna_path) {
                        out.push((t.id, path));
                    }
                }
            }
        }
    }
    out
}

/// `rna_path_rename_fix`: `old` right after the first `prefix` replaced by `new`.
fn rename_fix(path: &str, prefix: &str, old: &str, new: &str) -> Option<String> {
    let start = path.find(prefix)?;
    let at = path.find(old)?;
    if start + prefix.len() != at {
        return None;
    }
    Some(format!("{}{prefix}{new}{}", path.get(..start)?, path.get(at + old.len()..)?))
}

/// `BKE_animdata_fix_paths` without verifying the paths: in everything that animates `id` or
/// reads it through a driver, each `(prefix, old, new)` applied in turn.
pub(super) fn fix_paths(main: &mut Main<'_>, id: IdAt, renames: &[(String, String, String)]) {
    if renames.is_empty() {
        return;
    }
    let targets = driver_targets(main);
    for block in paths_of(main, id, &targets) {
        let old = dna::str_of(main.data(block)).into_owned();
        let mut path = old.clone();
        for (prefix, from, to) in renames {
            if let Some(p) = rename_fix(&path, prefix, from, to) {
                path = p;
            }
        }
        if path != old {
            set_string(main, block, &path);
        }
    }
}

/// `BKE_animdata_fix_paths_remove`: the F-curves and drivers of an ID on paths that start with
/// `prefix` go (from legacy actions, as they are when this runs).
pub(super) fn paths_removed(main: &mut Main<'_>, id: IdAt, prefix: &str) {
    let Some(b) = animdata(main, id) else { return };
    let Some(adt) = main.get::<AnimData>(b, 0) else { return };
    let mut lists = vec![ListAt { block: b, offset: offset_of!(AnimData, drivers) }];
    let mut actions = vec![(adt.action, adt.slot_handle), (adt.tmpact, adt.tmp_slot_handle)];
    for s in all_nla_strips(main, id) {
        actions.extend(main.get::<dna::NlaStrip>(s, 0).map(|s| (s.act, s.action_slot_handle)));
    }
    // An action without an assigned slot is left alone.
    for (a, _) in actions.into_iter().filter(|(_, slot)| *slot != 0) {
        if let Some(a) = main.resolve(id.0, a) {
            lists.push(ListAt { block: a, offset: offset_of!(bAction, curves) });
        }
    }
    for at in lists {
        for f in main.list_at(at) {
            let path = path_block(main, at.block, f).map(|b| dna::str_of(main.data(b)).into_owned());
            if path.is_some_and(|p| p.starts_with(prefix)) {
                remove_fcurve(main, at, f);
            }
        }
    }
}

/// `BKE_fcurve_free` of an F-curve in the list `at`.
pub(super) fn remove_fcurve(main: &mut Main<'_>, at: ListAt, f: usize) {
    remove_from_group(main, at.block, f);
    main.remlink(at, f);
    main.modify::<FCurve>(f, 0, |f| {
        (f.next, f.prev, f.grp) = (Ptr::NULL, Ptr::NULL, Ptr::NULL);
    });
    main.remove_deep(f, &[]);
}

/// Takes an F-curve out of the range of its group (a group's curves are a part of the action's
/// list).
fn remove_from_group(main: &mut Main<'_>, owner: usize, fcurve: usize) {
    let Some(f) = main.get::<FCurve>(fcurve, 0) else { return };
    let at = main.address(fcurve);
    if let Some(g) = main.resolve(owner, f.grp) {
        main.modify::<dna::bActionGroup>(g, 0, |g| {
            if g.channels.first_ == g.channels.last_ {
                g.channels = dna::ListBase { first_: Ptr::NULL, last_: Ptr::NULL };
            } else if g.channels.first_ == at {
                g.channels.first_ = f.next;
            } else if g.channels.last_ == at {
                g.channels.last_ = f.prev;
            }
        });
    }
}

/// `BLI_str_escape`.
pub(super) fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\x07' => out.push_str("\\a"),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            c => out.push(c),
        }
    }
    out
}

/// `version_node_socket_index_animdata`: in all trees of a type, animation of the input sockets
/// `first..total` of the nodes `matches` picks moves `offset` sockets on, for nodes that gained
/// inputs.
pub(super) fn shift_socket_paths(
    main: &mut Main<'_>,
    tree_type: i32,
    matches: impl Fn(&dna::bNode) -> bool,
    first: usize,
    offset: usize,
    total: usize,
) {
    let targets = driver_targets(main);
    // The original goes over the indices from the last down, so every path moves once, even in an
    // action that two trees share.
    let mut moved = FxHashSet::default();
    for tree in trees_of(main, tree_type) {
        let names: Vec<String> = tree
            .nodes(main)
            .into_iter()
            .filter_map(|n| tree.node(main, n))
            .filter(&matches)
            .map(|n| format!("nodes[\"{}\"].inputs", escape(&dna::str_of(&n.name))))
            .collect();
        if names.is_empty() {
            continue;
        }
        for block in paths_of(main, (tree.owner, tree.block), &targets) {
            let path = dna::str_of(main.data(block)).into_owned();
            let shifted = names.iter().find_map(|prefix| {
                let (head, rest) = path.split_once(prefix.as_str())?;
                let (index, tail) = rest.strip_prefix('[')?.split_once(']')?;
                let index: usize = index.parse().ok()?;
                (first..total).contains(&index).then(|| format!("{head}{prefix}[{}]{tail}", index + offset))
            });
            if let Some(p) = shifted
                && moved.insert(block)
            {
                set_string(main, block, &p);
            }
        }
    }
}

/// A tree as the ID it is for animation.
pub(super) fn tree_id(t: Tree) -> IdAt {
    (t.owner, t.block)
}

/// `convert_legacy_animato_actions`: every legacy action becomes a layered one, with one slot
/// ("Legacy Slot", for the kind of ID it was made for), one layer and one strip, whose channel bag
/// holds its groups and F-curves.
pub(super) fn convert_legacy_actions(main: &mut Main<'_>) {
    for ac in main.ids(*b"AC") {
        let Some(a) = main.get::<bAction>(ac, 0) else { continue };
        let empty = a.layer_array_num == 0 && a.slot_array_num == 0;
        if !empty || !is_local(main, ac) {
            continue;
        }
        let idtype = a.idroot;
        let handle = e::DNA_DEFAULT_ACTION_LAST_SLOT_HANDLE + 1;
        let mut slot: ActionSlot = bytemuck::Zeroable::zeroed();
        // `Slot::idtype_string`: the two letters of the ID code, "XX" for none.
        let prefix = if idtype == 0 {
            String::from("XX")
        } else {
            String::from_utf8_lossy(&(idtype as i16).to_le_bytes()).into_owned()
        };
        dna::set_str(&mut slot.identifier, &format!("{prefix}Legacy Slot"));
        slot.idtype = idtype as i16;
        slot.handle = handle;
        // `Slot::Flags::Expanded`.
        slot.slot_flags = 1;
        let slot = main.add_struct(ac, &slot);
        let slot_array = add_pointer_array(main, ac, &[slot]);

        // The F-curves of the groups first, group by group, then those in no group.
        let groups = main.list(ac, a.groups.first_);
        let curves = main.list(ac, a.curves.first_);
        let mut ordered = Vec::with_capacity(curves.len());
        let mut bag: dna::ActionChannelbag = bytemuck::Zeroable::zeroed();
        bag.slot_handle = handle;
        let bag_block = main.add_struct(ac, &bag);
        let bag_ptr = main.address(bag_block);
        for &g in &groups {
            let Some(group) = main.get::<dna::bActionGroup>(g, 0) else { continue };
            let at = main.address(g);
            let start = ordered.len();
            for f in main.list(ac, group.channels.first_) {
                if main.get::<FCurve>(f, 0).is_none_or(|f| f.grp != at) {
                    break;
                }
                ordered.push(f);
            }
            main.modify::<dna::bActionGroup>(g, 0, |g| {
                g.channelbag = bag_ptr;
                g.fcurve_range_start = start as i32;
                g.fcurve_range_length = (ordered.len() - start) as i32;
            });
        }
        for &f in &curves {
            if main.get::<FCurve>(f, 0).is_some_and(|f| f.grp.is_null()) {
                ordered.push(f);
            }
        }
        bag.fcurve_array_num = ordered.len() as i32;
        bag.fcurve_array = add_pointer_array(main, ac, &ordered);
        bag.group_array_num = groups.len() as i32;
        bag.group_array = add_pointer_array(main, ac, &groups);
        main.modify::<dna::ActionChannelbag>(bag_block, 0, |b| *b = bag);

        let mut data: dna::ActionStripKeyframeData = bytemuck::Zeroable::zeroed();
        data.channelbag_array = add_pointer_array(main, ac, &[bag_block]);
        data.channelbag_array_num = 1;
        let data = main.add_struct(ac, &data);
        let data_array = add_pointer_array(main, ac, &[data]);

        let mut strip: dna::ActionStrip = bytemuck::Zeroable::zeroed();
        (strip.frame_start, strip.frame_end) = (f32::NEG_INFINITY, f32::INFINITY);
        let strip = main.add_struct(ac, &strip);
        let mut layer: dna::ActionLayer = bytemuck::Zeroable::zeroed();
        dna::set_str(&mut layer.name, "Legacy Layer");
        layer.influence = 1.0;
        layer.strip_array = add_pointer_array(main, ac, &[strip]);
        layer.strip_array_num = 1;
        let layer = main.add_struct(ac, &layer);
        let layer_array = add_pointer_array(main, ac, &[layer]);

        // The legacy lists stay, as the original writes them for older versions: they hold the
        // same F-curves and groups, and reading drops them when there are slots.
        main.modify::<bAction>(ac, 0, |a| {
            a.last_slot_handle = handle;
            (a.slot_array, a.slot_array_num) = (slot_array, 1);
            (a.layer_array, a.layer_array_num, a.layer_active_index) = (layer_array, 1, 0);
            (a.strip_keyframe_data_array, a.strip_keyframe_data_array_num) = (data_array, 1);
        });
        // In the order of the channel bag, as those lists are written.
        main.set_list(ListAt { block: ac, offset: offset_of!(bAction, curves) }, &ordered);
    }
}

/// Whether an ID is this file's own data.
pub(super) fn is_local(main: &Main<'_>, id: usize) -> bool {
    let lib = main.pointer_at(id, offset_of!(dna::ID, lib));
    main.resolve(id, lib).is_none()
}

/// `BLO_write_pointer_array`: an array of pointers to these blocks in `owner`'s scope; null for
/// none.
pub(super) fn add_pointer_array(main: &mut Main<'_>, owner: usize, items: &[usize]) -> Ptr {
    if items.is_empty() {
        return Ptr::NULL;
    }
    let bytes = items.iter().flat_map(|&i| main.address(i).0.to_le_bytes()).collect();
    main.add_raw(owner, bytes)
}

/// Where an ID uses an action and a slot of it: the block holding the three members, and their
/// offsets (action, slot handle, last slot identifier).
#[derive(Clone, Copy)]
struct SlotUse {
    block: usize,
    action: usize,
    handle: usize,
    identifier: usize,
}

/// `foreach_action_slot_use_with_references`: the animation data's action and temporary action,
/// the NLA strips', and the action constraints' of an object and its bones.
fn slot_uses(main: &Main<'_>, id: IdAt) -> Vec<SlotUse> {
    let mut out = Vec::new();
    if let Some(block) = animdata(main, id) {
        out.push(SlotUse {
            block,
            action: offset_of!(AnimData, action),
            handle: offset_of!(AnimData, slot_handle),
            identifier: offset_of!(AnimData, last_slot_identifier),
        });
        out.push(SlotUse {
            block,
            action: offset_of!(AnimData, tmpact),
            handle: offset_of!(AnimData, tmp_slot_handle),
            identifier: offset_of!(AnimData, tmp_last_slot_identifier),
        });
        out.extend(all_nla_strips(main, id).into_iter().map(|block| SlotUse {
            block,
            action: offset_of!(dna::NlaStrip, act),
            handle: offset_of!(dna::NlaStrip, action_slot_handle),
            identifier: offset_of!(dna::NlaStrip, last_slot_identifier),
        }));
    }
    for con in super::common::constraints(main, id.1) {
        let Some(c) = main.get::<dna::bConstraint>(con, 0) else { continue };
        if i32::from(c.r#type) == e::CONSTRAINT_TYPE_ACTION
            && let Some(block) = main.resolve(id.0, c.data)
        {
            out.push(SlotUse {
                block,
                action: offset_of!(dna::bActionConstraint, act),
                handle: offset_of!(dna::bActionConstraint, action_slot_handle),
                identifier: offset_of!(dna::bActionConstraint, last_slot_identifier),
            });
        }
    }
    out
}

/// `convert_legacy_action_assignments`: every user of an action that has no slot assigned gets
/// the one for its kind of ID ("Legacy Slot"), and an untyped slot becomes one of that kind.
pub(super) fn convert_legacy_action_assignments(main: &mut Main<'_>) {
    for id in animated_ids(main) {
        let name = main.data(id.1).get(offset_of!(dna::ID, name)..).map(dna::str_of).unwrap_or_default().into_owned();
        let Some(code) = name.get(..2).map(str::to_owned) else { continue };
        for slot_use in slot_uses(main, id) {
            let Some(action) = main.resolve(id.0, main.pointer_at(slot_use.block, slot_use.action)) else { continue };
            let Some(a) = main.get::<bAction>(action, 0).filter(|a| a.slot_array_num > 0) else { continue };
            let word = main.data(slot_use.block).get(slot_use.handle..slot_use.handle + 4);
            let handle = word.and_then(|b| b.try_into().ok()).map_or(0, i32::from_le_bytes);
            let slots: Vec<(usize, ActionSlot)> =
                super::common::pointer_array(main, action, a.slot_array, a.slot_array_num)
                    .into_iter()
                    .filter_map(|b| main.get::<ActionSlot>(b, 0).map(|s| (b, s)))
                    .collect();
            if handle != 0 && slots.iter().any(|(_, s)| s.handle == handle) {
                continue;
            }
            let wanted = format!("{code}Legacy Slot");
            let idtype = code.as_bytes().try_into().map_or(0, i16::from_le_bytes);
            let suits = |s: &ActionSlot| s.idtype == 0 || s.idtype == idtype;
            // `generic_slot_for_autoassign`: by the last used identifier, the same untyped, the
            // ID's name, or the only slot when it is untyped.
            let by_name = |n: &str| slots.iter().find(|(_, s)| dna::str_of(&s.identifier) == n && suits(s));
            let only = || slots.first().filter(|(_, s)| slots.len() == 1 && s.idtype == 0);
            let found =
                by_name(&wanted).or_else(|| by_name("XXLegacy Slot")).or_else(|| by_name(&name)).or_else(only).copied();
            let mut identifier = [0u8; 258];
            let mut new_handle = 0;
            if let Some((block, mut slot)) = found {
                if slot.idtype == 0 && is_local(main, action) {
                    slot.idtype = idtype;
                    if let (Some(d), Some(s)) = (slot.identifier.get_mut(..2), code.as_bytes().get(..2)) {
                        d.copy_from_slice(s);
                    }
                    main.modify::<ActionSlot>(block, 0, |s| *s = slot);
                }
                new_handle = slot.handle;
                identifier = slot.identifier;
            } else {
                dna::set_str(&mut identifier, &wanted);
            }
            main.set_bytes(slot_use.block, slot_use.handle, &new_handle.to_le_bytes());
            main.set_bytes(slot_use.block, slot_use.identifier, &identifier);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_change_only_right_after_the_prefix() {
        let fix = |p: &str| rename_fix(p, "nodes[\"Mix\"].inputs", "[1]", "[6]");
        assert_eq!(
            fix("nodes[\"Mix\"].inputs[1].default_value").as_deref(),
            Some("nodes[\"Mix\"].inputs[6].default_value")
        );
        assert_eq!(fix("nodes[\"Mix\"].inputs[2].default_value"), None);
        assert_eq!(fix("nodes[\"Max\"].inputs[1].default_value"), None);
        assert_eq!(escape("a \"b\"\\"), "a \\\"b\\\"\\\\");
    }
}
