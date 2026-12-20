// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_object.cc (rna_object_vgroup_name_*) and
// source/blender/blenkernel/intern/deform.cc (BKE_id_defgroup_list_get, BKE_object_defgroup_*)
// (v5.3.1).

//! The vertex groups of the owner object's data, which settings name or number from 1.

use super::{chars, rna_screen::links};
use dna::{GreasePencil, Lattice, Mesh, Object, bDeformGroup, bGPdata};
use rna::{DataPtr, PointerRna, Res, Rna, RnaError};
use std::mem::offset_of;

/// `BKE_object_defgroup_list` of the owner; `None` when its data has none.
pub fn list(r: &Rna, p: &PointerRna) -> Res<Option<DataPtr>> {
    let main = r.main()?;
    let owner = p.owner_id.ok_or(RnaError::NoData)?;
    let Some(data) = main.follow(owner.offset(offset_of!(Object, data)))? else { return Ok(None) };
    let list = match main.dna::<dna::ID>(data)?.name {
        [b'M', b'E', ..] => offset_of!(Mesh, vertex_group_names),
        [b'L', b'T', ..] => offset_of!(Lattice, vertex_group_names),
        [b'G', b'D', ..] => offset_of!(bGPdata, vertex_group_names),
        [b'G', b'P', ..] => offset_of!(GreasePencil, vertex_group_names),
        _ => return Ok(None),
    };
    Ok(Some(data.offset(list)))
}

fn groups(r: &Rna, p: &PointerRna) -> Res<Option<Vec<DataPtr>>> {
    list(r, p)?.map(|l| links(r, l)).transpose()
}

/// The names of an object's vertex groups.
pub fn names(r: &Rna, object: DataPtr) -> Res<Vec<Vec<u8>>> {
    let groups = groups(r, &r.id_pointer_create(object)?)?.unwrap_or_default();
    groups.into_iter().map(|g| Ok(chars(&r.main()?.dna::<bDeformGroup>(g)?.name))).collect()
}

/// `rna_object_vgroup_name_index_get`: the name of group number `index`.
pub fn name_of(r: &Rna, p: &PointerRna, index: i32) -> Res<Vec<u8>> {
    let groups = groups(r, p)?.unwrap_or_default();
    let group = usize::try_from(index - 1).ok().and_then(|i| groups.get(i));
    group.map_or(Ok(Vec::new()), |&g| Ok(chars(&r.main()?.dna::<bDeformGroup>(g)?.name)))
}

/// The number `rna_object_vgroup_name_index_set` stores: 0 for a name no group has.
pub fn index_of(r: &Rna, p: &PointerRna, name: &[u8]) -> Res<i32> {
    let Some(groups) = groups(r, p)? else { return Ok(-1) };
    for (number, &group) in (1..).zip(&groups) {
        if !name.is_empty() && chars(&r.main()?.dna::<bDeformGroup>(group)?.name) == name {
            return Ok(number);
        }
    }
    Ok(0)
}

/// What `rna_object_vgroup_name_set` stores: the name when a group has it.
pub fn checked<'a>(r: &Rna, p: &PointerRna, name: &'a [u8]) -> Res<&'a [u8]> {
    Ok(if index_of(r, p, name)? > 0 { name } else { &[] })
}
