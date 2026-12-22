// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_action.cc (the iterators of layered actions) and
// rna_fcurve.cc (rna_FCurve_RnaPath_*), v5.3.1.

//! What is in an action: its layers, their strips, the channels for each slot, and the curves' paths.

use super::anim_paths::pointers;
use dna::{ActionChannelbag, ActionLayer, ActionStrip, ActionStripKeyframeData, FCurve, Ptr, bAction, bActionGroup};
use rna::{CollectionPropertyIterator, DataPtr, Func, PointerRna, Registry, Res, Rna, RnaError};
use std::mem::offset_of;

/// An array of pointers: where it is and how many there are.
type Pointers = (Option<DataPtr>, i32);

fn layers(r: &Rna, p: &PointerRna) -> Res<Pointers> {
    let array = r.main()?.follow(p.dna()?.offset(offset_of!(bAction, layer_array)))?;
    Ok((array, r.dna::<bAction>(p)?.layer_array_num))
}

fn strips(r: &Rna, p: &PointerRna) -> Res<Pointers> {
    let array = r.main()?.follow(p.dna()?.offset(offset_of!(ActionLayer, strip_array)))?;
    Ok((array, r.dna::<ActionLayer>(p)?.strip_array_num))
}

/// The channels are in the action, by the strip's number (`Strip::data`).
fn channelbags(r: &Rna, p: &PointerRna) -> Res<Pointers> {
    let main = r.main()?;
    let action = p.owner_id.ok_or(RnaError::NoData)?;
    let index = usize::try_from(r.dna::<ActionStrip>(p)?.data_index).map_err(|_| RnaError::NoData)?;
    let all = main.follow(action.offset(offset_of!(bAction, strip_keyframe_data_array)))?.ok_or(RnaError::NoData)?;
    let data = main.follow(all.offset(index * size_of::<Ptr>()))?.ok_or(RnaError::NoData)?;
    let array = main.follow(data.offset(offset_of!(ActionStripKeyframeData, channelbag_array)))?;
    Ok((array, main.dna::<ActionStripKeyframeData>(data)?.channelbag_array_num))
}

fn fcurves(r: &Rna, p: &PointerRna) -> Res<Pointers> {
    let array = r.main()?.follow(p.dna()?.offset(offset_of!(ActionChannelbag, fcurve_array)))?;
    Ok((array, r.dna::<ActionChannelbag>(p)?.fcurve_array_num))
}

fn groups(r: &Rna, p: &PointerRna) -> Res<Pointers> {
    let array = r.main()?.follow(p.dna()?.offset(offset_of!(ActionChannelbag, group_array)))?;
    Ok((array, r.dna::<ActionChannelbag>(p)?.group_array_num))
}

fn begin(r: &Rna, iter: &mut CollectionPropertyIterator, (array, len): Pointers) -> Res<()> {
    r.iterator_array_begin(iter, array, len, size_of::<Ptr>() as u32, None)
}

/// `rna_ActionGroup_channels_begin`: a group's curves are a range of those of the channels it is in. The
/// original keeps `bActionGroup::channelbag` as it reads.
fn group_channels(r: &Rna, iter: &mut CollectionPropertyIterator, p: &PointerRna) -> Res<()> {
    let (group, main) = (p.dna()?, r.main()?);
    let g = r.dna::<bActionGroup>(p)?;
    let action = p.owner_id.ok_or(RnaError::NoData)?;
    let data = main.dna::<bAction>(action)?.strip_keyframe_data_array_num;
    let mut found = Vec::new();
    for strip in pointers(r, action, offset_of!(bAction, strip_keyframe_data_array), data)? {
        let n = main.dna::<ActionStripKeyframeData>(strip)?.channelbag_array_num;
        for bag in pointers(r, strip, offset_of!(ActionStripKeyframeData, channelbag_array), n)? {
            let b = main.dna::<ActionChannelbag>(bag)?;
            if pointers(r, bag, offset_of!(ActionChannelbag, group_array), b.group_array_num)?.contains(&group) {
                let size = |n: i32| usize::try_from(n).unwrap_or(0);
                found = pointers(r, bag, offset_of!(ActionChannelbag, fcurve_array), b.fcurve_array_num)?;
                found = found.split_off(size(g.fcurve_range_start).min(found.len()));
                found.truncate(size(g.fcurve_range_length));
            }
        }
    }
    let type_ = super::of_name(r, "FCurve")?;
    let items: Res<Vec<_>> =
        found.into_iter().map(|f| r.pointer_create_with_parent(p, type_, rna::Data::Dna(f))).collect();
    super::gathered(iter, items?);
    Ok(())
}

/// The text an F-curve's path is.
fn fcurve_path(r: &Rna, p: &PointerRna) -> Res<Vec<u8>> {
    super::pointed_text(r, p.dna()?.offset(offset_of!(FCurve, rna_path_ptr)))
}

/// `rna_FCurve_RnaPath_set`.
fn fcurve_path_set(r: &mut Rna, p: &PointerRna, value: &[u8]) -> Res<()> {
    const FCURVE_DISABLED: i16 = 1 << 10;
    let at = p.dna()?;
    super::anim_paths::set_text(r, at.offset(offset_of!(FCurve, rna_path_ptr)), &String::from_utf8_lossy(value))?;
    if !value.is_empty() {
        r.main_mut()?.dna_mut::<FCurve>(at)?.flag &= !FCURVE_DISABLED;
    }
    Ok(())
}

static FUNCS: &[(&str, Func)] = &[
    ("rna_iterator_action_layers_begin", Func::CollectionBegin(|r, i, p| begin(r, i, layers(r, p)?))),
    ("rna_iterator_action_layers_length", Func::CollectionLength(|r, p| Ok(layers(r, p)?.1))),
    ("rna_iterator_ActionLayer_strips_begin", Func::CollectionBegin(|r, i, p| begin(r, i, strips(r, p)?))),
    ("rna_iterator_ActionLayer_strips_length", Func::CollectionLength(|r, p| Ok(strips(r, p)?.1))),
    ("rna_iterator_keyframestrip_channelbags_begin", Func::CollectionBegin(|r, i, p| begin(r, i, channelbags(r, p)?))),
    ("rna_iterator_keyframestrip_channelbags_length", Func::CollectionLength(|r, p| Ok(channelbags(r, p)?.1))),
    ("rna_iterator_Channelbag_fcurves_begin", Func::CollectionBegin(|r, i, p| begin(r, i, fcurves(r, p)?))),
    ("rna_iterator_Channelbag_fcurves_length", Func::CollectionLength(|r, p| Ok(fcurves(r, p)?.1))),
    ("rna_iterator_Channelbag_groups_begin", Func::CollectionBegin(|r, i, p| begin(r, i, groups(r, p)?))),
    ("rna_iterator_Channelbag_groups_length", Func::CollectionLength(|r, p| Ok(groups(r, p)?.1))),
    ("rna_ActionGroup_channels_begin", Func::CollectionBegin(group_channels)),
    ("rna_ActionGroup_channels_next", Func::CollectionNext(super::items_next)),
    ("rna_ActionGroup_channels_end", Func::CollectionEnd(|_, _| Ok(()))),
    ("rna_ActionGroup_channels_get", Func::CollectionGet(super::items_get)),
    ("rna_FCurve_RnaPath_get", Func::StringGet(fcurve_path)),
    ("rna_FCurve_RnaPath_length", Func::StringLength(|r, p| Ok(fcurve_path(r, p)?.len()))),
    ("rna_FCurve_RnaPath_set", Func::StringSet(fcurve_path_set)),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
