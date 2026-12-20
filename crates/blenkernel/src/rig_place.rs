// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Who has a copy of which struct of the data: objects, bones, constraints, curves and shape keys,
//! so that they can take over what animation wrote there. Only the bytes that were written are taken:
//! some structs also keep what was measured during evaluation, as the original's do.

use crate::constraint::{Constraint, ConstraintData};
use crate::id_read::IdReader;
use crate::object_eval::EvalObjects;
use crate::rig_enums::{CONSTRAINT_IK_AUTO, CONSTRAINT_OFF, CONSTRAINT_TYPE_ARMATURE};
use blenloader::BlendFile;
use bytemuck::{Pod, bytes_of_mut};
use dna::{ListBase, Ptr, str_of};
use rna::{DataPtr, FileData, RnaData};
use rustc_hash::FxHashMap;
use std::ops::Range;

/// Something evaluated that was read from a struct of the data.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Owner {
    Object(Ptr),
    /// A bone of an object's pose.
    Bone(Ptr, usize),
    Constraint(ConstraintAt),
    /// The settings of its type.
    ConstraintData(ConstraintAt),
    /// One of the targets of an Armature constraint.
    ConstraintTarget(ConstraintAt, usize),
    /// A legacy curve, by its own address, for all objects that show it.
    Curve(Ptr),
    Key(Ptr),
    KeyBlock(Ptr, usize),
}

/// A constraint of an object or of a bone in its pose, by its place in the stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ConstraintAt {
    pub object: Ptr,
    pub bone: Option<usize>,
    pub index: usize,
}

/// The owners by the block that a struct is in.
#[derive(Default)]
pub struct Places(FxHashMap<u32, (Owner, DataPtr)>);

impl Places {
    /// The structs that `objects` were read from.
    #[must_use]
    pub fn new(file: &BlendFile, data: &FileData, objects: &EvalObjects<'_>) -> Places {
        let mut places = Places::default();
        for (i, b) in file.blocks().iter().enumerate().filter(|(_, b)| b.is_id()) {
            let Some(block) = u32::try_from(i).ok().and_then(|i| file.block(i)) else { continue };
            let (at, r) = (Ptr(b.old), IdReader::new(block));
            let Some(id) = data.ids([b.code[0], b.code[1]]).into_iter().find(|d| d.addr == at) else { continue };
            let mut add = |p: Ptr, owner| {
                if let Some(d) = data.find(id, p) {
                    places.0.insert(d.block, (owner, d));
                }
            };
            match b.code_str().as_str() {
                "OB" => {
                    let (Some(ob), Some(d)) = (objects.get(at), block.typed_first::<dna::Object>()) else { continue };
                    add(at, Owner::Object(at));
                    Self::constraints(&r, d.constraints, at, None, &mut add);
                    let pose = r.one::<dna::bPose>(d.pose);
                    let Some((arm, pose)) = ob.armature.as_ref().zip(pose) else { continue };
                    for (p, c) in r.list::<dna::bPoseChannel>(pose.chanbase) {
                        if let Some(bone) = arm.find(&str_of(&c.name)) {
                            add(p, Owner::Bone(at, bone));
                            Self::constraints(&r, c.constraints, at, Some(bone), &mut add);
                        }
                    }
                }
                "CU" => add(at, Owner::Curve(at)),
                "KE" => {
                    add(at, Owner::Key(at));
                    let Some(key) = block.typed_first::<dna::Key>() else { continue };
                    for (k, (p, _)) in r.list::<dna::KeyBlock>(key.block).iter().enumerate() {
                        add(*p, Owner::KeyBlock(at, k));
                    }
                }
                _ => {}
            }
        }
        places
    }

    fn constraints(
        r: &IdReader<'_>,
        list: ListBase,
        object: Ptr,
        bone: Option<usize>,
        add: &mut impl FnMut(Ptr, Owner),
    ) {
        for (index, (p, con)) in r.list::<dna::bConstraint>(list).iter().enumerate() {
            let at = ConstraintAt { object, bone, index };
            add(*p, Owner::Constraint(at));
            add(con.data, Owner::ConstraintData(at));
            if con.r#type == CONSTRAINT_TYPE_ARMATURE
                && let Some(d) = r.one::<dna::bArmatureConstraint>(con.data)
            {
                for (k, (p, _)) in r.list::<dna::bConstraintTarget>(d.targets).iter().enumerate() {
                    add(*p, Owner::ConstraintTarget(at, k));
                }
            }
        }
    }

    /// Who has a copy of some bytes, with the struct they are in and their place there.
    #[must_use]
    pub fn of(&self, (at, len): (DataPtr, usize)) -> Option<(Owner, DataPtr, Range<usize>)> {
        let (owner, base) = self.0.get(&at.block)?;
        let start = usize::try_from(at.addr.0.checked_sub(base.addr.0)?).ok()?;
        Some((*owner, *base, start..start.saturating_add(len)))
    }
}

/// Copies a part of a struct. The part may say more than there is.
fn patch<T: Pod>(to: &mut T, from: &[u8], bytes: &Range<usize>) {
    let to = bytes_of_mut(to);
    let range = bytes.start..bytes.end.min(to.len());
    if let (Some(to), Some(from)) = (to.get_mut(range.clone()), from.get(range)) {
        to.copy_from_slice(from);
    }
}

impl Constraint {
    /// Takes over a part of the settings of its type.
    fn patch_data(&mut self, from: &[u8], bytes: &Range<usize>) {
        use ConstraintData as C;
        match &mut self.data {
            C::ChildOf(d) => patch(&mut **d, from, bytes),
            C::TrackTo(d) => patch(&mut **d, from, bytes),
            C::Kinematic(d) => {
                patch(&mut **d, from, bytes);
                d.flag &= !CONSTRAINT_IK_AUTO;
            }
            C::FollowPath(d) => patch(d, from, bytes),
            C::RotLimit(d) => patch(d, from, bytes),
            C::LocLimit(d) => patch(d, from, bytes),
            C::SizeLimit(d) => patch(d, from, bytes),
            C::RotLike(d) => patch(&mut **d, from, bytes),
            C::LocLike(d) => patch(&mut **d, from, bytes),
            C::SizeLike(d) => patch(&mut **d, from, bytes),
            C::Action(d) => patch(&mut **d, from, bytes),
            C::LockTrack(d) => patch(&mut **d, from, bytes),
            C::DistLimit(d) => patch(&mut **d, from, bytes),
            C::StretchTo(d) => patch(&mut **d, from, bytes),
            C::MinMax(d) => patch(&mut **d, from, bytes),
            C::ClampTo(d) => patch(d, from, bytes),
            C::Transform(d) => patch(&mut **d, from, bytes),
            C::Shrinkwrap(d) => patch(d, from, bytes),
            C::DampTrack(d) => patch(&mut **d, from, bytes),
            C::SplineIk(d) => {
                patch(&mut d.dna, from, bytes);
                d.dna.chainlen = d.dna.chainlen.clamp(0, 255);
            }
            C::TransLike(d) => patch(&mut **d, from, bytes),
            C::SameVolume(d) => patch(d, from, bytes),
            C::Pivot(d) => patch(&mut **d, from, bytes),
            C::Armature(d) => {
                if let Some(c) = from.get(..size_of::<dna::bArmatureConstraint>()) {
                    d.flag = bytemuck::pod_read_unaligned::<dna::bArmatureConstraint>(c).flag;
                }
            }
            C::GeometryAttribute(d) => patch(&mut d.dna, from, bytes),
            C::Other(_) => {}
        }
    }

    /// Takes over what every constraint has. Other bits of its flag are set while it is solved.
    fn take_common(&mut self, c: &dna::bConstraint) {
        self.flag = (self.flag & !CONSTRAINT_OFF) | (c.flag & CONSTRAINT_OFF);
        (self.enforce, self.headtail) = (c.enforce, c.headtail);
        (self.ownspace, self.tarspace) = (c.ownspace, c.tarspace);
    }
}

impl EvalObjects<'_> {
    fn constraint_mut(&mut self, at: ConstraintAt) -> Option<&mut Constraint> {
        let ob = self.get_mut(at.object)?;
        match at.bone {
            Some(b) => ob.pose.as_mut()?.at_mut(b).constraints.get_mut(at.index),
            None => ob.constraints.get_mut(at.index),
        }
    }

    /// Takes over the bytes of a struct that were changed.
    pub(crate) fn take_over(&mut self, owner: &Owner, data: &dyn RnaData, base: DataPtr, bytes: &Range<usize>) {
        let Some(from) = data.bytes(base) else { return };
        match *owner {
            Owner::Object(p) => {
                if let (Some(ob), Ok(d)) = (self.get_mut(p), data.dna::<dna::Object>(base)) {
                    ob.ob.take_transform(d);
                }
            }
            Owner::Bone(p, i) => {
                let Some(pose) = self.get_mut(p).and_then(|ob| ob.pose.as_mut()) else { return };
                let c: &mut dna::bPoseChannel = pose.at_mut(i);
                // These say what is done to the bone while it is evaluated.
                let (flag, constflag) = (c.flag, c.constflag);
                patch(c, from, bytes);
                (c.flag, c.constflag) = (flag, constflag);
            }
            Owner::Constraint(at) => {
                if let (Some(con), Ok(d)) = (self.constraint_mut(at), data.dna::<dna::bConstraint>(base)) {
                    con.take_common(d);
                }
            }
            Owner::ConstraintData(at) => {
                if let Some(con) = self.constraint_mut(at) {
                    con.patch_data(from, bytes);
                }
            }
            Owner::ConstraintTarget(at, k) => {
                if let Some(ConstraintData::Armature(d)) = self.constraint_mut(at).map(|c| &mut c.data)
                    && let Some(t) = d.targets.get_mut(k)
                {
                    patch(t, from, bytes);
                }
            }
            Owner::Curve(id) => {
                let Ok(d) = data.dna::<dna::Curve>(base) else { return };
                for c in self.map.values_mut().filter(|o| o.data == id).filter_map(|o| o.curve.as_mut()) {
                    (c.curve.ctime, c.curve.pathlen) = (d.ctime, d.pathlen);
                }
            }
            Owner::Key(id) => {
                if let (Some(key), Ok(d)) = (self.keys.get_mut(&id), data.dna::<dna::Key>(base)) {
                    key.ctime = d.ctime;
                }
            }
            Owner::KeyBlock(id, k) => {
                let Some(kb) = self.keys.get_mut(&id).and_then(|key| key.blocks.get_mut(k)) else { return };
                if let Ok(d) = data.dna::<dna::KeyBlock>(base) {
                    (kb.curval, kb.flag) = (d.curval, d.flag);
                    (kb.slidermin, kb.slidermax) = (d.slidermin, d.slidermax);
                }
            }
        }
    }
}
