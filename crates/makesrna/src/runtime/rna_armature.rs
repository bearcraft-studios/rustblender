// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_armature.cc, rna_pose.cc, rna_constraint.cc,
// rna_animation.cc and rna_key.cc, and what they use of source/blender/blenkernel/intern/action.cc,
// anim_data.cc and key.cc and source/blender/animrig/intern/action.cc and
// bone_collections.cc (v5.3.1).

//! Armatures and their poses, constraints, animation data, keying sets and shape keys.

use super::items as tables;
use super::{chars, of_name, pointed, pointed_id, rna_screen::links};
use crate::consts::*;
use dna::{
    AnimData, Bone, BoneCollection, BoneCollectionReference, KS_Path, Key, KeyBlock, KeyingSet, Lattice, Mesh, Object,
    Scene, bAction, bArmature, bConstraint, bPose, bPoseChannel,
};
use rna::{
    CollectionPropertyIterator, Data, DataPtr, EnumPropertyItem, Func, PROP_EDITABLE, PointerRna, PropId, Registry,
    Res, Rna, RnaError,
};
use std::borrow::Cow;
use std::mem::offset_of;

/// The bones of a list and of those in them, a bone before its children (`rna_Armature_bones_next`).
fn bones(r: &Rna, list: DataPtr, out: &mut Vec<DataPtr>) -> Res<()> {
    for bone in links(r, list)? {
        out.push(bone);
        bones(r, bone.offset(offset_of!(Bone, childbase)), out)?;
    }
    Ok(())
}

/// The next bone: the first child, else the next of the bone or of those above it.
fn next_bone(r: &Rna, iter: &mut CollectionPropertyIterator) -> Res<()> {
    let main = r.main()?;
    let mut bone = r.iterator_get(iter, false)?.ok_or(RnaError::NoData)?;
    let mut next = main.follow(bone.offset(offset_of!(Bone, childbase)))?;
    while next.is_none() {
        next = main.follow(bone.offset(offset_of!(Bone, next)))?;
        match main.follow(bone.offset(offset_of!(Bone, parent)))? {
            Some(parent) if next.is_none() => bone = parent,
            _ => break,
        }
    }
    iter.internal = rna::IterState::ListBase { link: next, flag: 0, skip: None };
    iter.valid = next.is_some();
    Ok(())
}

/// `BKE_armature_find_bone_name`.
fn bone_named(r: &Rna, p: &PointerRna, name: &str) -> Res<Option<PointerRna>> {
    let mut all = Vec::new();
    bones(r, p.owner_id.ok_or(RnaError::NoData)?.offset(offset_of!(bArmature, bonebase)), &mut all)?;
    for bone in all {
        if chars(&r.main()?.dna::<Bone>(bone)?.name) == name.as_bytes() {
            return r.pointer_create_with_parent(p, of_name(r, "Bone")?, Data::Dna(bone)).map(Some);
        }
    }
    Ok(None)
}

/// Bone collection number `index` of an armature.
fn collection_at(r: &Rna, arm: DataPtr, index: i32) -> Res<Option<DataPtr>> {
    let array = r.main()?.follow(arm.offset(offset_of!(bArmature, collection_array)))?;
    match (array, usize::try_from(index)) {
        (Some(array), Ok(i)) if index < r.main()?.dna::<bArmature>(arm)?.collection_array_num => {
            r.main()?.follow(array.offset(i * 8))
        }
        _ => Ok(None),
    }
}

/// The number of a bone collection in its armature, and that of the one it is in, both -1 for none
/// (`armature_bonecoll_find_index`, `armature_bonecoll_find_parent_index`).
fn collection_index(r: &Rna, p: &PointerRna) -> Res<[i32; 2]> {
    let (id, at) = (p.owner_id.ok_or(RnaError::NoData)?, p.dna()?);
    let arm: &bArmature = r.main()?.dna(id)?;
    let mut index = -1;
    for i in 0..arm.collection_array_num {
        if collection_at(r, id, i)? == Some(at) {
            index = i;
            break;
        }
    }
    // Roots need no search.
    if index >= arm.collection_root_count {
        for i in 0..arm.collection_array_num {
            let Some(c) = collection_at(r, id, i)? else { continue };
            let c: &BoneCollection = r.main()?.dna(c)?;
            if c.child_index <= index && index < c.child_index + c.child_count {
                return Ok([index, i]);
            }
        }
    }
    Ok([index, -1])
}

/// `ANIM_armature_bonecoll_is_visible_effectively`.
fn collection_is_shown(r: &Rna, p: &PointerRna) -> Res<bool> {
    let flags = i32::from(r.dna::<BoneCollection>(p)?.flags);
    if r.id::<bArmature>(p)?.flag & ARM_BCOLL_SOLO_ACTIVE != 0 {
        return Ok(flags & BONE_COLLECTION_SOLO != 0);
    }
    Ok(flags & BONE_COLLECTION_VISIBLE != 0 && flags & BONE_COLLECTION_ANCESTORS_VISIBLE != 0)
}

/// `arm->runtime->active_collection`, found by the name kept in files.
fn active_collection(r: &Rna, p: &PointerRna) -> Res<PointerRna> {
    let main = r.main()?;
    let at = p.dna()?;
    let arm: &bArmature = main.dna(at)?;
    let name = chars(&arm.active_collection_name);
    if let (false, Some(array)) = (name.is_empty(), main.follow(at.offset(offset_of!(bArmature, collection_array)))?) {
        for i in 0..arm.collection_array_num.max(0) as usize {
            if let Some(c) = main.follow(array.offset(i * 8))?
                && chars_of(r, c, offset_of!(BoneCollection, name))? == name
            {
                return r.pointer_create_with_parent(p, of_name(r, "BoneCollection")?, Data::Dna(c));
            }
        }
    }
    Ok(PointerRna::default())
}

fn chars_of(r: &Rna, at: DataPtr, offset: usize) -> Res<Vec<u8>> {
    Ok(r.main()?.c_str(at.offset(offset))?.to_vec())
}

/// `pose_channel_in_IK_chain`: the bone or one below it, as far as chains reach, has an IK
/// constraint.
fn in_ik_chain(r: &Rna, pose: &[DataPtr], bone: DataPtr, level: i32) -> Res<bool> {
    let main = r.main()?;
    for con in links(r, bone.offset(offset_of!(bPoseChannel, constraints)))? {
        if i32::from(main.dna::<bConstraint>(con)?.r#type) == CONSTRAINT_TYPE_KINEMATIC {
            let Some(data) = main.follow(con.offset(offset_of!(bConstraint, data)))? else { continue };
            let ik: &dna::bKinematicConstraint = main.dna(data)?;
            let reach = i32::from(ik.rootbone);
            if (reach == 0 || reach > level) && i32::from(ik.flag) & CONSTRAINT_IK_AUTO == 0 {
                return Ok(true);
            }
        }
    }
    for &child in pose {
        if main.follow(child.offset(offset_of!(bPoseChannel, parent)))? == Some(bone)
            && in_ik_chain(r, pose, child, level + 1)?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether one of a place's, turn's or scale's numbers is locked.
fn unlocked(flags: i16, index: i32, locks: [i32; 3]) -> u32 {
    let lock = usize::try_from(index).ok().and_then(|i| locks.get(i)).copied().unwrap_or(0);
    if i32::from(flags) & lock != 0 { 0 } else { PROP_EDITABLE }
}

macro_rules! lock {
    ($type:ident, $a:ident, $b:ident, $c:ident) => {
        Func::ItemEditable(|r, p, i| Ok(unlocked(r.dna::<dna::$type>(p)?.protectflag, i, [$a, $b, $c])))
    };
}

/// `Action::slot_for_handle` and `rna_generic_action_slot_get`.
fn slot(r: &Rna, action: DataPtr, handle: i32) -> Res<PointerRna> {
    let main = r.main()?;
    let n = main.dna::<bAction>(action)?.slot_array_num.max(0) as usize;
    if let (true, Some(array)) = (handle != 0, main.follow(action.offset(offset_of!(bAction, slot_array)))?) {
        for i in 0..n {
            if let Some(s) = main.follow(array.offset(i * 8))?
                && main.dna::<dna::ActionSlot>(s)?.handle == handle
            {
                return r.pointer_create(Some(action), of_name(r, "ActionSlot")?, Data::Dna(s));
            }
        }
    }
    Ok(PointerRna::default())
}

/// `rna_iterator_generic_action_suitable_slots_begin`: the slots the data's kind of ID can use.
fn suitable_slots(r: &Rna, iter: &mut CollectionPropertyIterator, p: &PointerRna) -> Res<()> {
    let main = r.main()?;
    let id = p.owner_id.ok_or(RnaError::NoData)?;
    let code = i16::from_le_bytes([main.dna::<dna::ID>(id)?.name[0], main.dna::<dna::ID>(id)?.name[1]]);
    let mut items = Vec::new();
    if let Some(action) = main.follow(p.dna()?.offset(offset_of!(AnimData, action)))? {
        let n = main.dna::<bAction>(action)?.slot_array_num.max(0) as usize;
        if let Some(array) = main.follow(action.offset(offset_of!(bAction, slot_array)))? {
            for i in 0..n {
                let Some(s) = main.follow(array.offset(i * 8))? else { continue };
                // `Slot::is_suitable_for`: a slot without a kind yet takes any.
                let idtype = main.dna::<dna::ActionSlot>(s)?.idtype;
                if idtype == 0 || idtype == code {
                    items.push(r.pointer_create_with_parent(p, of_name(r, "ActionSlot")?, Data::Dna(s))?);
                }
            }
        }
    }
    super::gathered(iter, items);
    Ok(())
}

/// `BKE_key_from_id`, or the keys themselves.
pub(super) fn key_of(r: &Rna, id: DataPtr) -> Res<Option<DataPtr>> {
    let main = r.main()?;
    let at = match main.dna::<dna::ID>(id)?.name {
        [b'K', b'E', ..] => return Ok(Some(id)),
        [b'M', b'E', ..] => offset_of!(Mesh, key),
        [b'C', b'U', ..] if i32::from(main.dna::<dna::Curve>(id)?.ob_type) != OB_FONT => offset_of!(dna::Curve, key),
        [b'L', b'T', ..] => offset_of!(Lattice, key),
        // `BKE_key_from_object`.
        [b'O', b'B', ..] => {
            let data = main.follow(id.offset(offset_of!(Object, data)))?;
            return data.map_or(Ok(None), |d| key_of(r, d));
        }
        _ => return Ok(None),
    };
    main.follow(id.offset(at))
}

/// `rna_object_shapekey_index_get`.
pub(super) fn shape_key(r: &Rna, id: DataPtr, index: i32) -> Res<PointerRna> {
    let Some(key) = key_of(r, id)? else { return Ok(PointerRna::default()) };
    let blocks = links(r, key.offset(offset_of!(Key, block)))?;
    let block = usize::try_from(index).ok().and_then(|i| blocks.get(i));
    r.pointer_create(Some(id), of_name(r, "ShapeKey")?, block.map_or(Data::Null, |b| Data::Dna(*b)))
}

/// `armdef_get_tars`: the targets an Armature constraint has in a list of its own.
fn armature_targets(r: &Rna, data: DataPtr) -> Res<bool> {
    let main = r.main()?;
    for at in links(r, data.offset(offset_of!(dna::bArmatureConstraint, targets)))? {
        let custom = i32::from(main.dna::<dna::bConstraintTarget>(at)?.flag) & CONSTRAINT_TAR_CUSTOM_SPACE != 0;
        if let Some(ob) = main.follow(at.offset(offset_of!(dna::bConstraintTarget, tar)))?
            && !custom
            && i32::from(main.dna::<Object>(ob)?.r#type) == OB_ARMATURE
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `BKE_constraint_targets_get`, as far as whether one of them is an armature used as such.
fn targets_bone(r: &Rna, p: &PointerRna) -> Res<bool> {
    let main = r.main()?;
    let con: &bConstraint = r.dna(p)?;
    let Some(data) = main.follow(p.dna()?.offset(offset_of!(bConstraint, data)))? else { return Ok(false) };
    let is_armature = |at: usize| -> Res<bool> {
        Ok(match main.follow(data.offset(at))? {
            Some(ob) => i32::from(main.dna::<Object>(ob)?.r#type) == OB_ARMATURE,
            None => false,
        })
    };
    macro_rules! tar {
        ($($kind:ident => $type:ident),* $(,)?) => {
            match i32::from(con.r#type) {
                $($kind => is_armature(offset_of!(dna::$type, tar)),)*
                CONSTRAINT_TYPE_SHRINKWRAP => is_armature(offset_of!(dna::bShrinkwrapConstraint, target)),
                CONSTRAINT_TYPE_GEOMETRY_ATTRIBUTE => is_armature(offset_of!(dna::bGeometryAttributeConstraint, target)),
                CONSTRAINT_TYPE_KINEMATIC => Ok(is_armature(offset_of!(dna::bKinematicConstraint, tar))?
                    || is_armature(offset_of!(dna::bKinematicConstraint, poletar))?),
                CONSTRAINT_TYPE_ARMATURE => armature_targets(r, data),
                // The others have no targets.
                _ => Ok(false),
            }
        };
    }
    tar! {
        CONSTRAINT_TYPE_CHILDOF => bChildOfConstraint,
        CONSTRAINT_TYPE_TRACKTO => bTrackToConstraint,
        CONSTRAINT_TYPE_FOLLOWPATH => bFollowPathConstraint,
        CONSTRAINT_TYPE_ROTLIKE => bRotateLikeConstraint,
        CONSTRAINT_TYPE_LOCLIKE => bLocateLikeConstraint,
        CONSTRAINT_TYPE_SIZELIKE => bSizeLikeConstraint,
        CONSTRAINT_TYPE_TRANSLIKE => bTransLikeConstraint,
        CONSTRAINT_TYPE_MINMAX => bMinMaxConstraint,
        CONSTRAINT_TYPE_ACTION => bActionConstraint,
        CONSTRAINT_TYPE_LOCKTRACK => bLockTrackConstraint,
        CONSTRAINT_TYPE_DAMPTRACK => bDampTrackConstraint,
        CONSTRAINT_TYPE_DISTLIMIT => bDistLimitConstraint,
        CONSTRAINT_TYPE_STRETCHTO => bStretchToConstraint,
        CONSTRAINT_TYPE_CLAMPTO => bClampToConstraint,
        CONSTRAINT_TYPE_TRANSFORM => bTransformConstraint,
        CONSTRAINT_TYPE_PIVOT => bPivotConstraint,
        CONSTRAINT_TYPE_SPLINEIK => bSplineIKConstraint,
    }
}

fn editable(yes: bool) -> (u32, Option<&'static str>) {
    (if yes { PROP_EDITABLE } else { 0 }, None)
}

static FUNCS: &[(&str, Func)] = &[
    ("rna_Armature_bones_next", Func::CollectionNext(next_bone)),
    ("rna_Armature_bones_lookup_string", Func::CollectionLookupString(bone_named)),
    (
        "rna_iterator_bone_collections_roots_begin",
        Func::CollectionBegin(|r, iter, p| {
            let array = r.main()?.follow(p.dna()?.offset(offset_of!(bArmature, collection_array)))?;
            r.iterator_array_begin(iter, array, r.dna::<bArmature>(p)?.collection_root_count, 8, None)
        }),
    ),
    (
        "rna_iterator_bone_collections_roots_length",
        Func::CollectionLength(|r, p| Ok(r.dna::<bArmature>(p)?.collection_root_count)),
    ),
    (
        "rna_iterator_bone_collections_all_begin",
        Func::CollectionBegin(|r, iter, p| {
            let array = r.main()?.follow(p.dna()?.offset(offset_of!(bArmature, collection_array)))?;
            r.iterator_array_begin(iter, array, r.dna::<bArmature>(p)?.collection_array_num, 8, None)
        }),
    ),
    (
        "rna_iterator_bone_collections_all_length",
        Func::CollectionLength(|r, p| Ok(r.dna::<bArmature>(p)?.collection_array_num)),
    ),
    ("rna_BoneCollections_active_get", Func::PointerGet(active_collection)),
    (
        // Armatures here have no edit mode, in which the original gives none.
        "rna_BoneCollection_bones_begin",
        Func::CollectionBegin(|r, iter, p| {
            r.iterator_listbase_begin(iter, Some(p.dna()?.offset(offset_of!(BoneCollection, bones))), None)
        }),
    ),
    (
        "rna_BoneCollection_bones_get",
        Func::CollectionGet(|r, iter| {
            let member = r.iterator_get(iter, false)?.ok_or(RnaError::NoData)?;
            pointed(r, &iter.parent, member.offset(offset_of!(dna::BoneCollectionMember, bone)), "Bone")
        }),
    ),
    (
        "rna_iterator_bone_collection_children_begin",
        Func::CollectionBegin(|r, iter, p| {
            let array = p.owner_id.ok_or(RnaError::NoData)?.offset(offset_of!(bArmature, collection_array));
            let c: &BoneCollection = r.dna(p)?;
            let first = r.main()?.follow(array)?.map(|a| a.offset(c.child_index.max(0) as usize * 8));
            r.iterator_array_begin(iter, first, c.child_count, 8, None)
        }),
    ),
    (
        "rna_iterator_bone_collection_children_length",
        Func::CollectionLength(|r, p| Ok(r.dna::<BoneCollection>(p)?.child_count)),
    ),
    (
        "rna_BoneCollection_parent_get",
        Func::PointerGet(|r, p| {
            let id = p.owner_id.ok_or(RnaError::NoData)?;
            let parent = collection_at(r, id, collection_index(r, p)?[1])?;
            r.pointer_create(Some(id), of_name(r, "BoneCollection")?, parent.map_or(Data::Null, Data::Dna))
        }),
    ),
    ("rna_BoneCollection_index_get", Func::IntGet(|r, p| Ok(collection_index(r, p)?[0]))),
    (
        "rna_BoneCollection_child_number_get",
        Func::IntGet(|r, p| {
            let [index, parent] = collection_index(r, p)?;
            let Some(parent) = collection_at(r, p.owner_id.ok_or(RnaError::NoData)?, parent)? else {
                return Ok(index);
            };
            Ok(index - r.main()?.dna::<BoneCollection>(parent)?.child_index)
        }),
    ),
    ("rna_BoneCollection_is_visible_effectively_get", Func::BoolGet(collection_is_shown)),
    (
        // `bone->runtime.collections` is filled from the collections when a file is read.
        "rna_Bone_collections_begin",
        Func::CollectionBegin(|r, iter, p| {
            let main = r.main()?;
            let (id, bone) = (p.owner_id.ok_or(RnaError::NoData)?, p.dna()?);
            let arm: &bArmature = main.dna(id)?;
            let mut items = Vec::new();
            if let Some(array) = main.follow(id.offset(offset_of!(bArmature, collection_array)))? {
                for i in 0..arm.collection_array_num.max(0) as usize {
                    let Some(c) = main.follow(array.offset(i * 8))? else { continue };
                    for member in links(r, c.offset(offset_of!(BoneCollection, bones)))? {
                        if main.follow(member.offset(offset_of!(dna::BoneCollectionMember, bone)))? == Some(bone) {
                            items.push(r.pointer_create_with_parent(p, of_name(r, "BoneCollection")?, Data::Dna(c))?);
                        }
                    }
                }
            }
            super::gathered(iter, items);
            Ok(())
        }),
    ),
    (
        "rna_Bone_collections_get",
        Func::CollectionGet(|r, iter| match &iter.internal {
            rna::IterState::Items { .. } => super::items_get(r, iter),
            _ => {
                let link = r.iterator_get(iter, false)?.ok_or(RnaError::NoData)?;
                pointed(r, &iter.parent, link.offset(offset_of!(BoneCollectionReference, bcoll)), "BoneCollection")
            }
        }),
    ),
    ("rna_PoseChannel_location_editable", lock!(bPoseChannel, OB_LOCK_LOCX, OB_LOCK_LOCY, OB_LOCK_LOCZ)),
    ("rna_PoseChannel_rotation_euler_editable", lock!(bPoseChannel, OB_LOCK_ROTX, OB_LOCK_ROTY, OB_LOCK_ROTZ)),
    ("rna_PoseChannel_scale_editable", lock!(bPoseChannel, OB_LOCK_SCALEX, OB_LOCK_SCALEY, OB_LOCK_SCALEZ)),
    ("rna_Object_location_editable", lock!(Object, OB_LOCK_LOCX, OB_LOCK_LOCY, OB_LOCK_LOCZ)),
    ("rna_Object_rotation_euler_editable", lock!(Object, OB_LOCK_ROTX, OB_LOCK_ROTY, OB_LOCK_ROTZ)),
    ("rna_Object_scale_editable", lock!(Object, OB_LOCK_SCALEX, OB_LOCK_SCALEY, OB_LOCK_SCALEZ)),
    ("rna_PoseChannel_proxy_editable", Func::Editable(|_, _| Ok(editable(true)))),
    (
        "rna_PoseChannel_rotation_axis_angle_get",
        Func::FloatArrayGet(|r, p, v| {
            let c: &bPoseChannel = r.dna(p)?;
            let [x, y, z] = c.rotAxis;
            for (v, from) in v.iter_mut().zip([c.rotAngle, x, y, z]) {
                *v = from;
            }
            Ok(())
        }),
    ),
    (
        "rna_PoseChannel_rotation_axis_angle_set",
        // As in the original, the rotation mode is taken to be axis and angle.
        Func::FloatArraySet(|r, p, v| {
            let &[angle, x, y, z] = v.first_chunk::<4>().ok_or(RnaError::NoData)?;
            let to: &mut bPoseChannel = r.dna_mut(p)?;
            (to.rotAngle, to.rotAxis) = (angle, [x, y, z]);
            Ok(())
        }),
    ),
    (
        "rna_PoseChannel_has_ik_get",
        Func::BoolGet(|r, p| {
            let pose = r.main()?.follow(p.owner_id.ok_or(RnaError::NoData)?.offset(offset_of!(Object, pose)))?;
            let bones = pose.map_or(Ok(Vec::new()), |pose| links(r, pose.offset(offset_of!(bPose, chanbase))))?;
            in_ik_chain(r, &bones, p.dna()?, 0)
        }),
    ),
    (
        "rna_PoseBones_lookup_string",
        Func::CollectionLookupString(|r, p, name| {
            for bone in links(r, p.dna()?.offset(offset_of!(bPose, chanbase)))? {
                if chars(&r.main()?.dna::<bPoseChannel>(bone)?.name) == name.as_bytes() {
                    return r.pointer_create_with_parent(p, of_name(r, "PoseBone")?, Data::Dna(bone)).map(Some);
                }
            }
            Ok(None)
        }),
    ),
    (
        "rna_Pose_ikparam_typef",
        Func::PointerType(|r, p| {
            let itasc = r.dna::<bPose>(p)?.iksolver == IKSOLVER_ITASC;
            of_name(r, if itasc { "Itasc" } else { "IKParam" }).map(Some)
        }),
    ),
    (
        "rna_Constraint_owner_space_itemf",
        Func::EnumItems(|r, p, _| {
            let list = p.owner_id.ok_or(RnaError::NoData)?.offset(offset_of!(Object, constraints));
            let of_object = links(r, list)?.contains(&p.dna()?);
            let items: &[EnumPropertyItem] =
                if of_object { tables::owner_space_object_items } else { tables::owner_space_pchan_items };
            Ok(Cow::Borrowed(items))
        }),
    ),
    (
        "rna_Constraint_target_space_itemf",
        Func::EnumItems(|r: &Rna, p: &PointerRna, _: PropId| {
            let items: &[EnumPropertyItem] =
                if targets_bone(r, p)? { tables::target_space_pchan_items } else { tables::target_space_object_items };
            Ok(Cow::Borrowed(items))
        }),
    ),
    (
        // `BKE_animdata_action_editable`: not while a strip's action is being changed.
        "rna_AnimData_action_editable",
        Func::Editable(|r, p| {
            let adt: &AnimData = r.dna(p)?;
            let tweaking = adt.flag & ADT_NLA_EDIT_ON != 0 || !adt.actstrip.is_null() || !adt.tmpact.is_null();
            Ok(editable(!tweaking))
        }),
    ),
    ("rna_AnimData_action_get", Func::PointerGet(|r, p| pointed_id(r, p.dna()?.offset(offset_of!(AnimData, action))))),
    (
        "rna_AnimData_action_slot_get",
        Func::PointerGet(|r, p| {
            let action = r.main()?.follow(p.dna()?.offset(offset_of!(AnimData, action)))?;
            action.map_or(Ok(PointerRna::default()), |a| slot(r, a, r.dna::<AnimData>(p)?.slot_handle))
        }),
    ),
    ("rna_iterator_animdata_action_suitable_slots_begin", Func::CollectionBegin(suitable_slots)),
    (
        "rna_KeyingSet_active_ksPath_editable",
        Func::Editable(|r, p| Ok(editable(super::count(r, p.dna()?.offset(offset_of!(KeyingSet, paths)))? > 0))),
    ),
    ("rna_ksPath_id_editable", Func::Editable(|r, p| Ok(editable(r.dna::<KS_Path>(p)?.idtype != 0)))),
    (
        "rna_ksPath_id_typef",
        Func::PointerType(|r, p| {
            let [a, b, ..] = r.dna::<KS_Path>(p)?.idtype.to_le_bytes();
            of_name(r, rna::rna_id_type_name(&[a, b]).unwrap_or("ID")).map(Some)
        }),
    ),
    (
        // Below nothing is one of the program's own sets, which are registered by scripts.
        "rna_Scene_active_keying_set_get",
        Func::PointerGet(|r, p| match r.dna::<Scene>(p)?.active_keyingset {
            0 => Ok(PointerRna::default()),
            i @ 1.. => super::nth(r, p, p.dna()?.offset(offset_of!(Scene, keyingsets)), i - 1, "KeyingSet"),
            _ => Err(RnaError::NotPorted("builtin_keyingsets".into())),
        }),
    ),
    (
        "rna_ShapeKey_relative_key_get",
        Func::PointerGet(|r, p| {
            shape_key(r, p.owner_id.ok_or(RnaError::NoData)?, i32::from(r.dna::<KeyBlock>(p)?.relative))
        }),
    ),
    (
        "rna_KeyBlock_lookup_string",
        Func::CollectionLookupString(|r, p, name| {
            let Some(key) = key_of(r, p.owner_id.ok_or(RnaError::NoData)?)? else { return Ok(None) };
            for block in links(r, key.offset(offset_of!(Key, block)))? {
                if chars(&r.main()?.dna::<KeyBlock>(block)?.name) == name.as_bytes() {
                    return r.pointer_create_with_parent(p, of_name(r, "ShapeKey")?, Data::Dna(block)).map(Some);
                }
            }
            Ok(None)
        }),
    ),
    (
        "rna_ShapeKey_slider_min_range",
        Func::FloatRange(|r, p, v| {
            (v.min, v.max) = (-10.0, r.dna::<KeyBlock>(p)?.slidermax - SLIDER_TOL);
            Ok(())
        }),
    ),
    (
        "rna_ShapeKey_slider_max_range",
        Func::FloatRange(|r, p, v| {
            (v.min, v.max) = (r.dna::<KeyBlock>(p)?.slidermin + SLIDER_TOL, 10.0);
            Ok(())
        }),
    ),
];

/// `SHAPEKEY_SLIDER_TOL`.
const SLIDER_TOL: f32 = 0.001;

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
