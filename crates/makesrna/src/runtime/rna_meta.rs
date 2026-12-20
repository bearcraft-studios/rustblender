// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_meta.cc and, for the settings of a group,
// source/blender/blenkernel/intern/mball.cc (v5.3.1): the updates that write data.

//! Meta-balls.

use crate::consts;
use blenlib::math_rotation::normalize_qt;
use blenlib::string_utils::split_name_number;
use dna::{MetaBall, MetaElem, Object, str_of};
use rna::{DataPtr, Func, PointerRna, Registry, Res, Rna, RnaError};
use std::mem::offset_of;

/// What `BKE_mball_properties_copy` looks at of an object.
struct Seen {
    /// The name without its number (`BLI_string_split_name_number`).
    base: String,
    first_letter: u8,
    /// `ID_IS_EDITABLE`, without the libraries whose assets are editable (a tag of the runtime).
    editable: bool,
    metaball: bool,
    data: Option<DataPtr>,
}

/// `BKE_mball_properties_copy`: the settings of one meta-ball to the others of its group, which are
/// the objects of the same name but for the number. They follow each other, as IDs are sorted by
/// name. As in the original, a meta-ball used by objects of several names isn't followed through all.
fn properties_copy(r: &mut Rna, source: DataPtr) -> Res<()> {
    let main = r.main()?;
    let mut objects = Vec::new();
    for at in main.ids(*b"OB") {
        let ob: &Object = main.dna(at)?;
        let name = str_of(&ob.id.name[2..]);
        objects.push(Seen {
            base: split_name_number(&name, '.').0.to_owned(),
            first_letter: ob.id.name[2],
            editable: ob.id.lib.is_null(),
            metaball: i32::from(ob.r#type) == consts::OB_MBALL,
            data: main.follow(at.offset(offset_of!(Object, data)))?,
        });
    }
    let mut others = Vec::new();
    let mut i = 0;
    while let Some(from) = objects.get(i).filter(|o| o.editable) {
        if from.data != Some(source) {
            i += 1;
            continue;
        }
        let first = from.base.as_bytes().first().copied().unwrap_or(0);
        // Whether to go on after an object; notes its meta-ball if it is of the group.
        let mut visit = |ob: &Seen| {
            if ob.first_letter != first {
                return false;
            }
            if !ob.metaball || ob.data == Some(source) {
                return true;
            }
            if ob.base != from.base {
                return false;
            }
            others.extend(ob.data);
            true
        };
        let _ = objects.iter().take(i).rev().all(&mut visit);
        // Where it ends is where the search goes on.
        i = (i + 1..objects.len())
            .find(|&k| objects.get(k).is_none_or(|ob| !ob.editable || !visit(ob)))
            .unwrap_or(objects.len());
    }
    let from: MetaBall = *main.dna(source)?;
    for other in others {
        // `mball_data_properties_copy`.
        let to: &mut MetaBall = r.main_mut()?.dna_mut(other)?;
        to.wiresize = from.wiresize;
        to.rendersize = from.rendersize;
        to.thresh = from.thresh;
        to.flag = from.flag;
        r.id_tag_update(other, 0);
    }
    Ok(())
}

/// `rna_MetaBall_update_data`. The original does nothing for a meta-ball without users, to spare
/// importers the time; files have no count of them, and until the loader counts, all would be such.
fn update_data(r: &mut Rna, p: &PointerRna) -> Res<()> {
    let id = p.owner_id.ok_or(RnaError::NoData)?;
    properties_copy(r, id)?;
    r.id_tag_update(id, 0);
    r.add_notifier(consts::NC_GEOM | consts::ND_DATA, p.owner_id);
    Ok(())
}

static FUNCS: &[(&str, Func)] = &[
    ("rna_MetaBall_update_data", Func::Update(|r, p, _| update_data(r, p))),
    (
        "rna_MetaBall_update_rotation",
        Func::Update(|r, p, _| {
            let ml: &mut MetaElem = r.dna_mut(p)?;
            ml.quat = normalize_qt(ml.quat);
            update_data(r, p)
        }),
    ),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
