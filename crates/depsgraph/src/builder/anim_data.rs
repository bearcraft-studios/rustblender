// SPDX-FileCopyrightText: 2009 Blender Authors, Joshua Leung. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/anim_data.cc (`BKE_animdata_from_id`,
// `BKE_fcurves_id_cb`), nla.cc (`BKE_nlatrack_is_enabled`), fcurve_driver.cc
// (`BKE_driver_expression_depends_on_time`) and source/blender/animrig/intern/action.cc
// (`fcurves_for_action_slot`) (v5.3.1).

//! The animation of IDs as the builders look at it: which properties have curves and drivers.

use blenkernel::bmain::{IdData, IdRef, Main};
use blenkernel::dna_enums::*;
use blenlib::expr_pylike_eval::Expression;
use dna::{AnimData, ChannelDriver, DriverVar, FCurve, ListBase, NlaStrip, NlaTrack, str_of};

/// `BKE_animdata_from_id`: the animation of an ID, of a type that can have one.
#[must_use]
pub(crate) fn anim_data(main: &Main, id: IdRef) -> Option<(&IdData, &AnimData)> {
    let data = &main.id(id)?.data;
    // `IDTYPE_FLAGS_NO_ANIMDATA`.
    if matches!(
        &data.code,
        b"AC" | b"BR" | b"GR" | b"IM" | b"LI" | b"PL" | b"PC" | b"SR" | b"SO" | b"TX" | b"VF" | b"WM" | b"WS"
    ) {
        return None;
    }
    // The first member after the ID.
    let at = data.bytes_at(data.addr)?.get(size_of::<dna::ID>()..)?.get(..8)?;
    let adt = data.one::<AnimData>(dna::Ptr(bytemuck::pod_read_unaligned(at)))?;
    Some((data, adt))
}

/// `BKE_nlatrack_is_enabled`.
pub(crate) fn nlatrack_is_enabled(adt: &AnimData, track: &NlaTrack) -> bool {
    if adt.flag & ADT_NLA_SOLO_TRACK != 0 {
        return track.flag & NLATRACK_SOLO != 0;
    }
    track.flag & NLATRACK_MUTED == 0
}

/// The curves of an Action for a slot, over all layers and strips (`fcurves_for_action_slot`).
pub(crate) fn fcurves_for_slot(action: &IdData, slot_handle: i32) -> Vec<&FCurve> {
    let mut out = Vec::new();
    let Some(a) = action.own::<dna::bAction>() else { return out };
    let slots = action.array::<dna::Ptr>(a.slot_array, a.slot_array_num);
    // `Slot::unassigned`, or a slot that is gone.
    let has = |s: &dna::Ptr| action.one::<dna::ActionSlot>(*s).is_some_and(|s| s.handle == slot_handle);
    if slot_handle == 0 || !slots.iter().any(has) {
        return out;
    }
    let datas = action.array::<dna::Ptr>(a.strip_keyframe_data_array, a.strip_keyframe_data_array_num);
    for layer in action.array::<dna::Ptr>(a.layer_array, a.layer_array_num) {
        let Some(layer) = action.one::<dna::ActionLayer>(*layer) else { continue };
        for strip in action.array::<dna::Ptr>(layer.strip_array, layer.strip_array_num) {
            let Some(strip) = action.one::<dna::ActionStrip>(*strip) else { continue };
            // `Strip::Type::Keyframe`.
            if strip.strip_type != 0 {
                continue;
            }
            let Some(data) = usize::try_from(strip.data_index)
                .ok()
                .and_then(|i| datas.get(i))
                .and_then(|d| action.one::<dna::ActionStripKeyframeData>(*d))
            else {
                continue;
            };
            let bags = action.array::<dna::Ptr>(data.channelbag_array, data.channelbag_array_num);
            let Some(bag) = bags
                .iter()
                .filter_map(|b| action.one::<dna::ActionChannelbag>(*b))
                .find(|b| b.slot_handle == slot_handle)
            else {
                continue;
            };
            let curves = action.array::<dna::Ptr>(bag.fcurve_array, bag.fcurve_array_num);
            out.extend(curves.iter().filter_map(|c| action.one::<FCurve>(*c)));
        }
    }
    out
}

/// `BKE_fcurves_id_cb`: every curve and driver of an ID, each with the data it is in.
pub(crate) fn fcurves_id<'m>(main: &'m Main, id: IdRef, f: &mut impl FnMut(&'m IdData, &'m FCurve)) {
    let Some((data, adt)) = anim_data(main, id) else { return };
    let of_action = |action: dna::Ptr, slot: i32, f: &mut dyn FnMut(&'m IdData, &'m FCurve)| {
        if let Some(action) = main.find(action).and_then(|a| main.id(a)) {
            fcurves_for_slot(&action.data, slot).into_iter().for_each(|c| f(&action.data, c));
        }
    };
    of_action(adt.action, adt.slot_handle, f);
    of_action(adt.tmpact, adt.tmp_slot_handle, f);
    data.list::<FCurve>(adt.drivers).for_each(|(_, c)| f(data, c));
    for (_, track) in data.list::<NlaTrack>(adt.nla_tracks).filter(|(_, t)| nlatrack_is_enabled(adt, t)) {
        for_each_strip(data, track.strips, &mut |strip| of_action(strip.act, strip.action_slot_handle, f), 0);
    }
}

fn for_each_strip<'d>(data: &'d IdData, strips: ListBase, f: &mut impl FnMut(&'d NlaStrip), depth: usize) {
    if depth > 64 {
        return;
    }
    for (_, strip) in data.list::<NlaStrip>(strips) {
        f(strip);
        for_each_strip(data, strip.strips, f, depth + 1);
    }
}

/// `driver_depends_on_time`.
pub(crate) fn driver_depends_on_time(data: &IdData, driver: &ChannelDriver) -> bool {
    expression_depends_on_time(data, driver)
        || data.list::<DriverVar>(driver.variables).any(|(_, v)| {
            let targets = v.targets.iter().take(usize::try_from(v.num_targets).unwrap_or(0));
            targets.into_iter().any(|t| {
                let is_scene = if i32::from(v.r#type) == DVAR_TYPE_CONTEXT_PROP
                    && t.context_property == DTAR_CONTEXT_PROPERTY_ACTIVE_SCENE
                {
                    true
                } else {
                    t.idtype == i32::from(i16::from_le_bytes(*b"SC"))
                };
                is_scene && data.string(t.rna_path) == "frame_current"
            })
        })
}

/// `BKE_driver_expression_depends_on_time`.
fn expression_depends_on_time(data: &IdData, driver: &ChannelDriver) -> bool {
    /// `DRIVER_TYPE_PYTHON`.
    const DRIVER_TYPE_PYTHON: i32 = 1;
    if driver.r#type != DRIVER_TYPE_PYTHON {
        return false;
    }
    let expression = str_of(&driver.expression);
    let names: Vec<_> = data.list::<DriverVar>(driver.variables).map(|(_, v)| str_of(&v.name)).collect();
    let params: Vec<&str> = std::iter::once("frame").chain(names.iter().map(AsRef::as_ref)).collect();
    let simple = Expression::parse(&expression, &params);
    if simple.is_valid() {
        return simple.is_using_param(0);
    }
    // Function calls may depend on time, and the variable `frame` does.
    expression.contains('(') || expression.contains("frame")
}

/// `BKE_animdata_id_is_animated`.
pub(crate) fn is_animated(main: &Main, id: IdRef) -> bool {
    let Some((_, adt)) = anim_data(main, id) else { return false };
    let action = main.find(adt.action).and_then(|a| main.id(a));
    action.is_some_and(|a| !fcurves_for_slot(&a.data, adt.slot_handle).is_empty())
        || [adt.drivers, adt.nla_tracks, adt.overrides].iter().any(|l| !l.first_.is_null())
}
