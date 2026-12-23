// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from `BKE_keyblock_move` and `BKE_keyblock_convert_to_mesh` of
// source/blender/blenkernel/intern/key.cc, `BKE_object_shapekey_remove` of object.cc and
// `BKE_animdata_drivers_remove_for_rna_struct` of anim_data.cc (v5.3.1).

//! The order of an object's shape keys, and taking one of them away.

use super::anim_paths::{animdata, infix, text};
use super::rna_attribute::mesh_positions;
use super::{rna_armature, rna_screen::links};
use dna::*;
use rna::{DataPtr, Res, Rna};
use std::mem::offset_of;

/// `KEYBLOCK_SEL`.
const SELECTED: i16 = 1 << 1;

/// The key of an object with its blocks.
pub fn blocks(r: &Rna, object: DataPtr) -> Res<Option<(DataPtr, Vec<DataPtr>)>> {
    let Some(key) = rna_armature::key_of(r, object)? else { return Ok(None) };
    Ok(Some((key, links(r, key.offset(offset_of!(Key, block)))?)))
}

/// `ShapeKeyItem::set_selected`.
pub fn set_selected(r: &mut Rna, block: DataPtr, on: bool) -> Res<()> {
    let kb: &mut KeyBlock = r.main_mut()?.dna_mut(block)?;
    kb.flag = if on { kb.flag | SELECTED } else { kb.flag & !SELECTED };
    Ok(())
}

pub fn is_selected(r: &Rna, block: DataPtr) -> Res<bool> {
    Ok(r.main()?.dna::<KeyBlock>(block)?.flag & SELECTED != 0)
}

/// Links the blocks in this order, the first being the reference (`Key.refkey`).
fn relink(r: &mut Rna, key: DataPtr, all: &[DataPtr]) -> Res<()> {
    let addr = |i: Option<usize>| i.and_then(|i| all.get(i)).map_or(Ptr::NULL, |a| a.addr);
    let main = r.main_mut()?;
    for (i, at) in all.iter().enumerate() {
        let kb: &mut KeyBlock = main.dna_mut(*at)?;
        (kb.prev, kb.next) = (addr(i.checked_sub(1)), addr(i.checked_add(1)));
    }
    let k: &mut Key = main.dna_mut(key)?;
    k.block.first_ = addr(Some(0));
    k.block.last_ = addr(all.len().checked_sub(1));
    k.refkey = addr(Some(0));
    Ok(())
}

/// `BKE_keyblock_move`: whether anything moved.
pub fn keyblock_move(r: &mut Rna, object: DataPtr, from: usize, to: usize) -> Res<bool> {
    let Some((key, mut all)) = blocks(r, object)? else { return Ok(false) };
    let Some(last) = all.len().checked_sub(1) else { return Ok(false) };
    let (from, to) = (from.min(last), to.min(last));
    if from == to {
        return Ok(false);
    }
    // The places on the time line stay where they are.
    let mut places = Vec::with_capacity(all.len());
    for at in &all {
        places.push(r.main()?.dna::<KeyBlock>(*at)?.pos);
    }
    let moved = all.remove(from);
    all.insert(to, moved);
    // Where the key with a number is now.
    let now = |i: i32| {
        let (from, to) = (from as i32, to as i32);
        match i {
            _ if i == from => to,
            _ if i < from && i >= to => i + 1,
            _ if i > from && i <= to => i - 1,
            _ => i,
        }
    };
    for (at, pos) in all.iter().zip(places) {
        let kb: &mut KeyBlock = r.main_mut()?.dna_mut(*at)?;
        kb.pos = pos;
        kb.relative = now(i32::from(kb.relative)) as i16;
    }
    relink(r, key, &all)?;
    let ob: &mut Object = r.main_mut()?.dna_mut(object)?;
    ob.shapenr = (now(i32::from(ob.shapenr) - 1) + 1) as i16;
    Ok(true)
}

/// `BKE_animdata_drivers_remove_for_rna_struct` for a key block: drivers whose path begins with its own go.
fn drivers_remove(r: &mut Rna, key: DataPtr, name: &str) -> Res<()> {
    let prefix = format!("key_blocks{}", infix(name));
    let Some(adt) = animdata(r, key)? else { return Ok(()) };
    let list = adt.offset(offset_of!(AnimData, drivers));
    let (mut kept, mut gone) = (Vec::new(), Vec::new());
    for fcu in links(r, list)? {
        let path = text(r, fcu.offset(offset_of!(FCurve, rna_path_ptr)))?;
        let all = if path.is_some_and(|p| p.starts_with(&prefix)) { &mut gone } else { &mut kept };
        all.push(fcu);
    }
    if gone.is_empty() {
        return Ok(());
    }
    let addr = |i: Option<usize>| i.and_then(|i| kept.get(i)).map_or(Ptr::NULL, |a: &DataPtr| a.addr);
    let main = r.main_mut()?;
    for (i, at) in kept.iter().enumerate() {
        let fcu: &mut FCurve = main.dna_mut(*at)?;
        (fcu.prev, fcu.next) = (addr(i.checked_sub(1)), addr(i.checked_add(1)));
    }
    let data: &mut AnimData = main.dna_mut(adt)?;
    data.drivers.first_ = addr(Some(0));
    data.drivers.last_ = addr(kept.len().checked_sub(1));
    for fcu in gone {
        main.free(fcu);
    }
    Ok(())
}

/// `BKE_object_shapekey_remove`. False when the shape of the new first key could not be given to the data: that
/// of curves and lattices isn't ported.
pub fn object_shapekey_remove(r: &mut Rna, object: DataPtr, block: DataPtr) -> Res<bool> {
    let Some((key, mut all)) = blocks(r, object)? else { return Ok(true) };
    let Some(index) = all.iter().position(|b| *b == block) else { return Ok(true) };
    let name = dna::str_of(&r.main()?.dna::<KeyBlock>(block)?.name).into_owned();
    drivers_remove(r, key, &name)?;
    r.relations_tag_update();
    let gone = index as i16;
    for at in &all {
        let kb: &mut KeyBlock = r.main_mut()?.dna_mut(*at)?;
        if kb.relative == gone {
            // To the "Basis".
            kb.relative = 0;
        } else if kb.relative >= gone {
            kb.relative -= 1;
        }
    }
    all.remove(index);
    let was_reference = r.main()?.dna::<Key>(key)?.refkey == block.addr;
    relink(r, key, &all)?;
    r.main_mut()?.dna_mut::<Key>(key)?.totkey -= 1;
    let mut is_shape_kept = true;
    if was_reference && let Some(first) = all.first() {
        is_shape_kept = keyblock_convert_to_mesh(r, object, *first)?;
    }
    let main = r.main_mut()?;
    if let Some(points) = main.follow(block.offset(offset_of!(KeyBlock, data)))? {
        main.free(points);
    }
    main.free(block);
    let ob: &mut Object = main.dna_mut(object)?;
    if all.is_empty() {
        ob.shapenr = 0;
        // `BKE_object_shapekey_free`: the key has one user less, and isn't written to files without one.
        if let Some(data) = main.follow(object.offset(offset_of!(Object, data)))? {
            let member = match main.dna::<ID>(data)?.name {
                [b'M', b'E', ..] => offset_of!(Mesh, key),
                [b'L', b'T', ..] => offset_of!(Lattice, key),
                _ => offset_of!(Curve, key),
            };
            main.write(data.offset(member), 0u64)?;
        }
        main.dna_mut::<ID>(key)?.us -= 1;
    } else if ob.shapenr > 1 {
        ob.shapenr -= 1;
    }
    Ok(is_shape_kept)
}

/// `BKE_keyblock_convert_to_mesh` for the object's mesh; false if it has none.
fn keyblock_convert_to_mesh(r: &mut Rna, object: DataPtr, block: DataPtr) -> Res<bool> {
    let main = r.main()?;
    let Some(mesh) = main.follow(object.offset(offset_of!(Object, data)))? else { return Ok(false) };
    if !main.dna::<ID>(mesh)?.name.starts_with(b"ME") {
        return Ok(false);
    }
    let n = usize::try_from(main.dna::<KeyBlock>(block)?.totelem).unwrap_or(0);
    let n = n.min(usize::try_from(main.dna::<Mesh>(mesh)?.verts_num).unwrap_or(0));
    let Some(from) = main.follow(block.offset(offset_of!(KeyBlock, data)))? else { return Ok(true) };
    let points = main.slice(from, n * size_of::<[f32; 3]>())?.to_vec();
    let Some(to) = mesh_positions(r, mesh)? else { return Ok(false) };
    if let Some(all) = r.main_mut()?.bytes_mut(to, points.len()) {
        all.copy_from_slice(&points);
    }
    Ok(true)
}
