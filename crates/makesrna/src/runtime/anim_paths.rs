// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/anim_data.cc (BKE_animdata_fix_paths and what it uses,
// v5.3.1).

//! The paths of F-curves and drivers follow what they animate when it gets another name.
//!
//! Not ported: `update_autoflags_fcurve_direct`, for a path that names a property of another type after the
//! change; actions of files before 4.4 (`fcurves_for_legacy_action`), which reading makes layered.

use super::rna_screen::links;
use crate::consts::{ID_RECALC_ANIMATION, ID_RECALC_SYNC_TO_EVAL};
use dna::{
    ActionChannelbag, ActionStripKeyframeData, AnimData, ChannelDriver, DriverTarget, DriverVar, FCurve, NlaStrip,
    NlaTrack, Ptr, bAction, bActionGroup, bPoseChannel,
};
use rna::{DataPtr, Res, Rna, str_escape, str_unescape};
use std::mem::offset_of;

/// The types of ID that have an `AnimData` after their `ID` (`id_type_can_have_animdata`).
const ANIMATED: [&[u8; 2]; 25] = [
    b"OB", b"ME", b"CU", b"AR", b"LA", b"CA", b"WO", b"KE", b"TE", b"MA", b"NT", b"PA", b"MB", b"SC", b"LT", b"LP",
    b"SK", b"LS", b"MC", b"MS", b"GD", b"GP", b"CV", b"PT", b"VO",
];

/// A change of name in paths: `prefix[old]` becomes `prefix[new]`.
pub struct Rename {
    pub prefix: String,
    pub old: String,
    pub new: String,
}

impl Rename {
    /// `RNA_path_name_to_infix` of both names.
    #[must_use]
    pub fn new(prefix: &str, old: &str, new: &str) -> Rename {
        Rename { prefix: prefix.to_owned(), old: infix(old), new: infix(new) }
    }

    /// `rna_path_rename_fix`. `is_valid` is asked when the path is to be verified.
    fn fix(&self, path: &str, is_valid: Option<&dyn Fn(&str) -> bool>) -> Option<String> {
        let (at, name) = (path.find(&self.prefix)?, path.find(&self.old)?);
        if at + self.prefix.len() != name || is_valid.is_some_and(|valid| valid(path)) {
            return None;
        }
        let fixed = format!("{}{}{}", path.get(..name)?, self.new, path.get(name + self.old.len()..)?);
        is_valid.is_none_or(|valid| valid(&fixed)).then_some(fixed)
    }
}

/// `RNA_path_name_to_infix`.
pub fn infix(name: &str) -> String {
    format!("[\"{}\"]", str_escape(name))
}

/// The pointers in an array of them.
pub fn pointers(r: &Rna, at: DataPtr, member: usize, len: i32) -> Res<Vec<DataPtr>> {
    let main = r.main()?;
    let Some(array) = main.follow(at.offset(member))? else { return Ok(Vec::new()) };
    let mut out = Vec::new();
    for i in 0..usize::try_from(len).unwrap_or(0) {
        out.extend(main.follow(array.offset(i * size_of::<Ptr>()))?);
    }
    Ok(out)
}

/// `BKE_animdata_from_id`.
pub fn animdata(r: &Rna, id: DataPtr) -> Res<Option<DataPtr>> {
    let main = r.main()?;
    let [a, b, ..] = main.dna::<dna::ID>(id)?.name;
    if ANIMATED.contains(&&[a, b]) { main.follow(id.offset(size_of::<dna::ID>())) } else { Ok(None) }
}

pub fn text(r: &Rna, at: DataPtr) -> Res<Option<String>> {
    let main = r.main()?;
    let Some(at) = main.follow(at)? else { return Ok(None) };
    Ok(Some(String::from_utf8_lossy(main.c_str(at)?).into_owned()))
}

/// Puts another text where the pointer at `at` points at one.
pub fn set_text(r: &mut Rna, at: DataPtr, new: &str) -> Res<()> {
    let main = r.main_mut()?;
    if let Some(old) = main.follow(at)? {
        main.free(old);
    }
    let mut bytes = new.as_bytes().to_vec();
    bytes.push(0);
    let new = main.alloc(at, 0, &bytes).addr;
    main.write(at, new)
}

/// `rna_path_rename_fix` with the paths checked (`check_rna_path_is_valid`).
fn fixed_path(r: &Rna, id: DataPtr, rename: &Rename, at: DataPtr) -> Res<Option<String>> {
    let Some(path) = text(r, at)?.filter(|p| !p.is_empty()) else { return Ok(None) };
    let owner = r.id_pointer_create(id)?;
    let valid = |p: &str| matches!(r.path_resolve_property(&owner, p), Ok(Some(_)));
    Ok(rename.fix(&path, Some(&valid)))
}

/// `fcurves_path_rename_fix`.
fn fix_fcurves(r: &mut Rna, id: DataPtr, rename: &Rename, curves: &[DataPtr]) -> Res<bool> {
    let mut is_changed = false;
    for &fcu in curves {
        let at = fcu.offset(offset_of!(FCurve, rna_path_ptr));
        let Some(path) = fixed_path(r, id, rename, at)? else { continue };
        set_text(r, at, &path)?;
        is_changed = true;
        // The group of a bone's curves has the bone's name, unless the user gave it another.
        let Some(group) = r.main()?.follow(fcu.offset(offset_of!(FCurve, grp)))? else { continue };
        let owner = r.id_pointer_create(id)?;
        let Some(found) = r.path_resolve_property(&owner, &path)? else { continue };
        if found.ptr.type_ != r.brna.struct_find("PoseBone") {
            continue;
        }
        let name = r.dna::<bPoseChannel>(&found.ptr)?.name;
        let group: &mut bActionGroup = r.main_mut()?.dna_mut(group)?;
        if infix(&dna::str_of(&group.name)) == rename.old {
            group.name = name;
        }
    }
    Ok(is_changed)
}

/// `rename_paths_action`: the curves of one of the action's slots.
fn fix_action(r: &mut Rna, action: DataPtr, slot: i32, id: DataPtr, rename: &Rename) -> Res<bool> {
    let a = *r.main()?.dna::<bAction>(action)?;
    let mut curves = Vec::new();
    let data = offset_of!(bAction, strip_keyframe_data_array);
    for strip in pointers(r, action, data, a.strip_keyframe_data_array_num)? {
        let n = r.main()?.dna::<ActionStripKeyframeData>(strip)?.channelbag_array_num;
        for bag in pointers(r, strip, offset_of!(ActionStripKeyframeData, channelbag_array), n)? {
            let b = *r.main()?.dna::<ActionChannelbag>(bag)?;
            if b.slot_handle == slot {
                curves.extend(pointers(r, bag, offset_of!(ActionChannelbag, fcurve_array), b.fcurve_array_num)?);
            }
        }
    }
    let is_changed = fix_fcurves(r, id, rename, &curves)?;
    if is_changed {
        r.id_tag_update(action, ID_RECALC_ANIMATION);
    }
    Ok(is_changed)
}

/// `nlastrips_path_rename_fix`: the strips' actions, those in meta strips too.
fn fix_strips(r: &mut Rna, list: DataPtr, id: DataPtr, rename: &Rename) -> Res<bool> {
    let mut is_changed = false;
    for strip in links(r, list)? {
        let slot = r.main()?.dna::<NlaStrip>(strip)?.action_slot_handle;
        if let Some(action) = r.main()?.follow(strip.offset(offset_of!(NlaStrip, act)))? {
            is_changed |= fix_action(r, action, slot, id, rename)?;
        }
        is_changed |= fix_strips(r, strip.offset(offset_of!(NlaStrip, strips)), id, rename)?;
    }
    Ok(is_changed)
}

/// `driver_target_path_fix`: the drivers of every ID that read from this one.
fn fix_driver_targets(r: &mut Rna, id: DataPtr, rename: &Rename) -> Res<bool> {
    let is_object = r.main()?.dna::<dna::ID>(id)?.name.starts_with(b"OB");
    let mut is_changed = false;
    for code in ANIMATED {
        for owner in r.main()?.ids(*code) {
            let Some(adt) = animdata(r, owner)? else { continue };
            for fcu in links(r, adt.offset(offset_of!(AnimData, drivers)))? {
                let Some(driver) = r.main()?.follow(fcu.offset(offset_of!(FCurve, driver)))? else { continue };
                for var in links(r, driver.offset(offset_of!(ChannelDriver, variables)))? {
                    let n = usize::from(r.main()?.dna::<DriverVar>(var)?.num_targets);
                    for i in 0..n {
                        let at = var.offset(offset_of!(DriverVar, targets) + i * size_of::<DriverTarget>());
                        if r.main()?.follow(at.offset(offset_of!(DriverTarget, id)))? == Some(id) {
                            is_changed |= fix_target(r, at, rename, is_object)?;
                        }
                    }
                }
            }
        }
    }
    Ok(is_changed)
}

fn fix_target(r: &mut Rna, target: DataPtr, rename: &Rename, is_object: bool) -> Res<bool> {
    let mut is_changed = false;
    // Not checked: a driver's path may end in an index of its own.
    let path = target.offset(offset_of!(DriverTarget, rna_path));
    if let Some(fixed) = text(r, path)?.and_then(|p| rename.fix(&p, None)) {
        set_text(r, path, &fixed)?;
        is_changed = true;
    }
    // As the original has it: true for every prefix that doesn't begin with "bones".
    if is_object && !rename.prefix.starts_with("bones") {
        let t: &mut DriverTarget = r.main_mut()?.dna_mut(target)?;
        let name = dna::str_of(&t.pchan_name).into_owned();
        if !name.is_empty() && infix(&name) == rename.old {
            let new = rename.new.get(2..rename.new.len().saturating_sub(2)).unwrap_or("");
            super::strncpy(&mut t.pchan_name, str_unescape(new).as_bytes());
            is_changed = true;
        }
    }
    Ok(is_changed)
}

/// `BKE_animdata_fix_paths` with the paths verified.
pub fn animdata_fix_paths(r: &mut Rna, id: DataPtr, rename: &Rename) -> Res<()> {
    let mut is_changed = fix_driver_targets(r, id, rename)?;
    let Some(at) = animdata(r, id)? else { return Ok(()) };
    let adt = *r.main()?.dna::<AnimData>(at)?;
    for (action, slot) in
        [(offset_of!(AnimData, action), adt.slot_handle), (offset_of!(AnimData, tmpact), adt.tmp_slot_handle)]
    {
        if let Some(action) = r.main()?.follow(at.offset(action))?.filter(|_| slot != 0) {
            is_changed |= fix_action(r, action, slot, id, rename)?;
        }
    }
    for track in links(r, at.offset(offset_of!(AnimData, nla_tracks)))? {
        is_changed |= fix_strips(r, track.offset(offset_of!(NlaTrack, strips)), id, rename)?;
    }
    for fcu in links(r, at.offset(offset_of!(AnimData, drivers)))? {
        let path = fcu.offset(offset_of!(FCurve, rna_path_ptr));
        if let Some(fixed) = fixed_path(r, id, rename, path)? {
            set_text(r, path, &fixed)?;
            is_changed = true;
        }
    }
    if is_changed {
        r.id_tag_update(id, ID_RECALC_SYNC_TO_EVAL);
    }
    Ok(())
}
