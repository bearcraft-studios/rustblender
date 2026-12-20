// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/armature/armature_utils.cc, `EditBone` of
// source/blender/blenkernel/BKE_armature.hh and ANIM_armature.hh (v5.3.1).

//! Edit bones: an armature opened for editing and closed again.
//!
//! Edit bones are in the armature's space and know their parents only. An [`EditBoneId`] names one
//! for as long as it lives; `arm[id]` of one that is gone is an empty bone.
//!
//! A bone's custom properties go along as the links they are in the file; they aren't copied until
//! there are ID properties of our own.

use animrig::bone_collections::{BoneCollections, CollectionId};
use blenkernel::armature::{Armature, Bone, mat3_to_vec_roll, vec_roll_to_mat3_normalized};
use blenkernel::rig_enums::*;
use blenlib::math_vector::{len_squared_v3v3, len_v3v3, normalize_v3, normalize_v3_length};
use blenlib::string_utils::flip_side_name;
use blenlib::{Float3, Float3x3, Float4x4, add_v3, sub_v3};
use bytemuck::Zeroable;
use std::ops::{Deref, DerefMut, Index, IndexMut};

/// The three parts of a bone that are selected.
pub const BONE_SELECT_ALL: i32 = BONE_SELECTED | BONE_ROOTSEL | BONE_TIPSEL;

/// `EditBone *`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EditBoneId(u32);

/// `EditBone`. What isn't named here (envelope, bendy bone, colour) is as in the file's bone.
#[derive(Clone)]
pub struct EditBone {
    pub name: String,
    pub parent: Option<EditBoneId>,
    pub bbone_prev: Option<EditBoneId>,
    pub bbone_next: Option<EditBoneId>,
    pub head: Float3,
    pub tail: Float3,
    pub roll: f32,
    /// `eBone_Flag`.
    pub flag: i32,
    pub collections: Vec<CollectionId>,
    data: Box<dna::Bone>,
}

impl Deref for EditBone {
    type Target = dna::Bone;

    fn deref(&self) -> &dna::Bone {
        &self.data
    }
}

impl DerefMut for EditBone {
    fn deref_mut(&mut self) -> &mut dna::Bone {
        &mut self.data
    }
}

impl Default for EditBone {
    /// As `MEM_new<EditBone>`: all zero.
    fn default() -> Self {
        EditBone {
            name: String::new(),
            parent: None,
            bbone_prev: None,
            bbone_next: None,
            head: [0.0; 3],
            tail: [0.0; 3],
            roll: 0.0,
            flag: 0,
            collections: Vec::new(),
            data: Box::new(Zeroable::zeroed()),
        }
    }
}

impl EditBone {
    /// `EBONE_EDITABLE`.
    #[must_use]
    pub fn is_editable(&self) -> bool {
        self.flag & BONE_SELECTED != 0 && self.flag & BONE_EDITMODE_LOCKED == 0
    }

    /// Whether it hangs at its parent's tail.
    #[must_use]
    pub fn is_connected(&self) -> bool {
        self.parent.is_some() && self.flag & BONE_CONNECTED != 0
    }

    /// `ED_armature_ebone_from_mat3`: turned, its length kept.
    pub fn from_mat3(&mut self, mat: &Float3x3) {
        let len = len_v3v3(self.head, self.tail);
        let (vec, roll) = mat3_to_vec_roll(mat);
        self.tail = [0, 1, 2].map(|i| at(self.head, i) + at(vec, i) * len);
        self.roll = roll;
    }

    /// `ED_armature_ebone_from_mat4`.
    pub fn from_mat4(&mut self, mat: &Float4x4) {
        self.tail = add_v3(sub_v3(self.tail, self.head), mat.location());
        self.head = mat.location();
        self.from_mat3(&mat.to_3x3());
    }
}

fn at(v: Float3, i: usize) -> f32 {
    v.get(i).copied().unwrap_or(0.0)
}

/// A `bArmature` in edit mode (`edbo`, `act_edbone`).
#[derive(Clone, Default)]
pub struct EditArmature {
    pub name: String,
    /// `eArmature_Flag`.
    pub flag: i32,
    pub act_edbone: Option<EditBoneId>,
    pub collections: BoneCollections,
    bones: Vec<Option<EditBone>>,
    /// The list's order.
    order: Vec<EditBoneId>,
    none: EditBone,
}

impl Index<EditBoneId> for EditArmature {
    type Output = EditBone;

    fn index(&self, id: EditBoneId) -> &EditBone {
        self.bones.get(id.0 as usize).and_then(Option::as_ref).unwrap_or(&self.none)
    }
}

impl IndexMut<EditBoneId> for EditArmature {
    fn index_mut(&mut self, id: EditBoneId) -> &mut EditBone {
        match self.bones.get_mut(id.0 as usize) {
            Some(Some(b)) => b,
            _ => {
                // Whatever is written into it is forgotten.
                self.none = EditBone::default();
                &mut self.none
            }
        }
    }
}

impl EditArmature {
    /// `ED_armature_to_edit`.
    #[must_use]
    pub fn to_edit(arm: &Armature, act_bone: Option<usize>, collections: BoneCollections) -> EditArmature {
        let mut e = EditArmature { name: arm.name.clone(), flag: arm.flag, collections, ..Self::default() };
        // `make_boneList`: the armature's bones are in the order it visits them.
        let id = |i: usize| EditBoneId(u32::try_from(i).unwrap_or(u32::MAX));
        for (i, b) in arm.bones.iter().enumerate() {
            let mut flag = b.flag;
            let parent = b.parent.map(id);
            let connected_to = parent.filter(|_| flag & BONE_CONNECTED != 0);
            // Only whether the whole bone is selected is kept outside edit mode.
            if flag & BONE_SELECTED != 0 {
                flag |= BONE_TIPSEL | BONE_ROOTSEL;
                if let Some(p) = connected_to {
                    e[p].flag |= BONE_TIPSEL;
                }
            } else if connected_to.is_some() {
                flag &= !BONE_ROOTSEL;
            }
            e.push(EditBone {
                name: b.name.clone(),
                parent,
                bbone_prev: b.bbone_prev.map(id),
                bbone_next: b.bbone_next.map(id),
                head: b.arm_head,
                tail: b.arm_tail,
                roll: b.arm_roll,
                flag,
                collections: e.collections.of_bone(i).to_vec(),
                data: Box::new(**b),
            });
        }
        e.act_edbone = act_bone.filter(|&i| i < arm.bones.len()).map(id);
        e
    }

    /// `ED_armature_from_edit`: the armature's bones made anew, with the active one and the bone
    /// collections. Poses must be rebuilt for them (`BKE_pose_rebuild`).
    ///
    /// Changes the edit bones too: ones of (almost) no length are made longer, as they couldn't be kept.
    pub fn from_edit(&mut self) -> (Armature, Option<usize>, BoneCollections) {
        self.lengthen_zero_bones();
        let ids = self.ids();

        // The order of the bones is that of a walk through the tree.
        let mut walk = Vec::with_capacity(ids.len());
        let mut stack: Vec<_> = ids.iter().rev().copied().filter(|&i| self[i].parent.is_none()).collect();
        let mut children = vec![Vec::new(); self.bones.len()];
        for &i in &ids {
            if let Some(c) = self[i].parent.and_then(|p| children.get_mut(p.0 as usize)) {
                c.push(i);
            }
        }
        while let Some(i) = stack.pop() {
            walk.push(i);
            stack.extend(children.get(i.0 as usize).into_iter().flatten().rev().copied());
        }
        let mut place = vec![None; self.bones.len()];
        for (n, i) in walk.iter().enumerate() {
            if let Some(p) = place.get_mut(i.0 as usize) {
                *p = Some(n);
            }
        }
        let place = |i: Option<EditBoneId>| *place.get(i?.0 as usize)?;

        let mut bones = Vec::with_capacity(walk.len());
        for &i in &walk {
            let e = &self[i];
            let mut data = dna::Bone { flag: e.flag, roll: 0.0, ..*e.data };
            dna::set_str(&mut data.name, &e.name);
            let mut b = Bone::new(data, place(e.parent));
            (b.arm_head, b.arm_tail, b.arm_roll) = (e.head, e.tail, e.roll);
            (b.bbone_prev, b.bbone_next) = (place(e.bbone_prev), place(e.bbone_next));
            bones.push(b);
        }
        let mut arm = Armature::from_bones(&self.name, bones, self.flag);

        // `armature_finalize_restpose`.
        for (n, &i) in walk.iter().enumerate() {
            let Some(mut b) = arm.bones.get(n).cloned() else { continue };
            (b.head, b.tail) = match b.parent.map(|p| arm.bone(p)) {
                Some(p) => {
                    // The bone in the space of its parent's tail.
                    let inv = p.arm_mat.inverted().unwrap_or(Float4x4([[0.0; 4]; 4]));
                    let local = |v| inv.transform_direction(sub_v3(v, p.arm_tail));
                    (local(b.arm_head), local(b.arm_tail))
                }
                None => (b.arm_head, b.arm_tail),
            };
            arm.set_bone(n, b.clone());
            arm.where_is_bone(n);
            // The roll that gives the matrix the edit bone has.
            let pre = self.to_mat3(i);
            let post = arm.bone(n).arm_mat.to_3x3();
            let dif = pre.inverted().unwrap_or(Float3x3([[0.0; 3]; 3])).mul(&post);
            let [_, _, [x, _, z]] = dif.0;
            b.roll = -x.atan2(z);
            arm.set_bone(n, b);
            arm.where_is_bone(n);
        }
        self.collections.reconstruct(walk.iter().map(|&i| self[i].collections.clone()).collect());
        (arm, place(self.act_edbone), self.collections.clone())
    }

    fn lengthen_zero_bones(&mut self) {
        const THRESHOLD: f32 = 0.000_001;
        for i in self.ids() {
            let (head, tail) = (self[i].head, self[i].tail);
            let len_sq = len_squared_v3v3(head, tail);
            if len_sq > THRESHOLD * THRESHOLD {
                continue;
            }
            let length = 2.0 * THRESHOLD;
            let offset =
                if len_sq == 0.0 { [0.0, 0.0, length] } else { normalize_v3_length(sub_v3(tail, head), length).0 };
            self[i].tail = add_v3(head, offset);
            // Its children would move with it.
            for c in self.ids() {
                if self[c].parent == Some(i) {
                    self[c].flag &= !BONE_CONNECTED;
                }
            }
        }
    }

    /// `BLI_addtail`.
    pub fn push(&mut self, bone: EditBone) -> EditBoneId {
        let id = EditBoneId(u32::try_from(self.bones.len()).unwrap_or(u32::MAX));
        self.bones.push(Some(bone));
        self.order.push(id);
        id
    }

    /// All bones in the list's order, to walk over while they change.
    #[must_use]
    pub fn ids(&self) -> Vec<EditBoneId> {
        self.order.clone()
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (EditBoneId, &EditBone)> {
        self.order.iter().map(|&i| (i, &self[i]))
    }

    /// The bones whose parent it is.
    #[must_use]
    pub fn children(&self, id: EditBoneId) -> Vec<EditBoneId> {
        self.iter().filter(|(_, b)| b.parent == Some(id)).map(|(i, _)| i).collect()
    }

    /// `ED_armature_ebone_find_name`.
    #[must_use]
    pub fn find_name(&self, name: &str) -> Option<EditBoneId> {
        self.iter().find(|(_, b)| b.name == name).map(|(i, _)| i)
    }

    /// `ED_armature_ebone_get_mirrored`: the bone of the same name on the other side.
    #[must_use]
    pub fn mirrored(&self, id: EditBoneId) -> Option<EditBoneId> {
        let name = &self[id].name;
        let flipped = flip_side_name(name, false);
        if flipped == *name { None } else { self.find_name(&flipped) }
    }

    /// `animrig::bone_is_visible`.
    #[must_use]
    pub fn is_visible(&self, id: EditBoneId) -> bool {
        self[id].flag & BONE_HIDDEN_A == 0 && self.collections.any_visible(&self[id].collections)
    }

    /// `EBONE_SELECTABLE`.
    #[must_use]
    pub fn is_selectable(&self, id: EditBoneId) -> bool {
        self.is_visible(id) && self[id].flag & BONE_UNSELECTABLE == 0
    }

    /// `animrig::bone_is_selected`.
    #[must_use]
    pub fn is_selected(&self, id: EditBoneId) -> bool {
        self[id].flag & BONE_SELECTED != 0 && self.is_visible(id)
    }

    /// `ANIM_armature_bonecoll_remove` while the armature is edited.
    pub fn remove_collection(&mut self, id: CollectionId) -> bool {
        for b in self.bones.iter_mut().flatten() {
            b.collections.retain(|&c| c != id);
        }
        self.collections.remove(id)
    }

    /// `ED_armature_edit_sync_selection`: a connected bone's root is selected with its parent's tip, and
    /// a bone with both ends.
    pub fn sync_selection(&mut self) {
        for i in self.ids() {
            if self[i].flag & BONE_UNSELECTABLE != 0 {
                continue;
            }
            if let Some(p) = self[i].parent.filter(|_| self[i].flag & BONE_CONNECTED != 0) {
                let on = self[p].flag & BONE_TIPSEL != 0;
                set_flag(&mut self[i].flag, BONE_ROOTSEL, on);
            }
            let both = self[i].flag & BONE_TIPSEL != 0 && self[i].flag & BONE_ROOTSEL != 0;
            set_flag(&mut self[i].flag, BONE_SELECTED, both);
        }
    }

    /// `bone_free`.
    pub fn free(&mut self, id: EditBoneId) {
        if self.act_edbone == Some(id) {
            self.act_edbone = None;
        }
        for b in self.bones.iter_mut().flatten() {
            b.bbone_next = b.bbone_next.filter(|&n| n != id);
            b.bbone_prev = b.bbone_prev.filter(|&n| n != id);
        }
        self.order.retain(|&i| i != id);
        if let Some(b) = self.bones.get_mut(id.0 as usize) {
            *b = None;
        }
    }

    /// `ED_armature_ebone_remove_ex`: its children go to its parent.
    pub fn remove(&mut self, id: EditBoneId, clear_connected: bool) {
        let parent = self[id].parent;
        for c in self.children(id) {
            self[c].parent = parent;
            if clear_connected {
                self[c].flag &= !BONE_CONNECTED;
            }
        }
        self.free(id);
    }

    /// The bone's parent, its parent, and so on.
    pub fn ancestors(&self, id: EditBoneId) -> impl Iterator<Item = EditBoneId> + '_ {
        std::iter::successors(self[id].parent, |&p| self[p].parent)
    }

    /// `ED_armature_ebone_is_child_recursive`.
    #[must_use]
    pub fn is_child_recursive(&self, parent: EditBoneId, child: EditBoneId) -> bool {
        self.ancestors(child).any(|a| a == parent)
    }

    /// `ED_armature_ebone_find_shared_parent`: the nearest bone above all of these.
    #[must_use]
    pub fn find_shared_parent(&self, children: &[EditBoneId]) -> Option<EditBoneId> {
        let (&first, rest) = children.split_first()?;
        self.ancestors(first).find(|&a| rest.iter().all(|&c| self.is_child_recursive(a, c)))
    }

    /// `ED_armature_ebone_to_mat3`: a bone of no length is turned like its parent.
    #[must_use]
    pub fn to_mat3(&self, id: EditBoneId) -> Float3x3 {
        let b = &self[id];
        let (mut dir, len) = normalize_v3(sub_v3(b.tail, b.head));
        let mut roll = b.roll;
        if len == 0.0
            && let Some(p) = b.parent
        {
            (dir, roll) = (normalize_v3(sub_v3(self[p].tail, self[p].head)).0, self[p].roll);
        }
        vec_roll_to_mat3_normalized(dir, roll)
    }

    /// `ED_armature_ebone_to_mat4`.
    #[must_use]
    pub fn to_mat4(&self, id: EditBoneId) -> Float4x4 {
        self.to_mat3(id).to_4x4().with_location(self[id].head)
    }

    /// `armature_select_mirrored_ex`: with mirrored editing, what is selected on one side is on both.
    pub fn select_mirrored(&mut self, flag: i32) {
        if self.flag & ARM_MIRROR_EDIT == 0 {
            return;
        }
        for i in self.ids() {
            if self.is_visible(i)
                && self[i].flag & flag != 0
                && let Some(m) = self.mirrored(i)
            {
                self[m].flag |= self[i].flag & flag;
            }
        }
    }

    /// `armature_tag_select_mirrored`: the same for one operation; `tag_unselect` takes it back.
    pub fn tag_select_mirrored(&mut self) {
        for i in self.ids() {
            self[i].flag &= !BONE_DONE;
        }
        if self.flag & ARM_MIRROR_EDIT == 0 {
            return;
        }
        for i in self.ids() {
            if self.is_visible(i)
                && self[i].flag & BONE_SELECT_ALL != 0
                && let Some(m) = self.mirrored(i)
                && self[m].flag & BONE_SELECTED == 0
            {
                self[m].flag |= BONE_DONE;
            }
        }
        for i in self.ids() {
            if self[i].flag & BONE_DONE != 0
                && let Some(m) = self.mirrored(i)
            {
                self[i].flag |= self[m].flag & BONE_SELECT_ALL;
            }
        }
    }

    /// `armature_tag_unselect`.
    pub fn tag_unselect(&mut self) {
        for i in self.ids() {
            if self[i].flag & BONE_DONE != 0 {
                self[i].flag &= !(BONE_SELECT_ALL | BONE_DONE);
            }
        }
    }

    /// `ED_armature_ebone_transform_mirror_update`: the bone on the other side follows this one.
    pub fn transform_mirror_update(&mut self, id: EditBoneId, check_select: bool) {
        let b = self[id].clone();
        if check_select && !(self.is_visible(id) && b.flag & (BONE_TIPSEL | BONE_ROOTSEL) != 0) {
            return;
        }
        let Some(m) = self.mirrored(id) else { return };
        let flip = |[x, y, z]: Float3| [-x, y, z];
        let part = |flag| !check_select || b.flag & flag != 0;
        self[m].roll = -b.roll;
        if part(BONE_TIPSEL) {
            let to = &mut self[m];
            to.tail = flip(b.tail);
            to.rad_tail = b.rad_tail;
            (to.curve_out_x, to.curve_out_z) = (-b.curve_out_x, b.curve_out_z);
            to.scale_out = b.scale_out;
            to.ease2 = b.ease2;
            to.roll2 = -b.roll2;
            let tail = to.tail;
            for c in self.children(m) {
                if self[c].flag & BONE_CONNECTED != 0 {
                    self[c].head = tail;
                    self[c].rad_head = b.rad_tail;
                }
            }
        }
        if part(BONE_ROOTSEL) {
            let to = &mut self[m];
            to.head = flip(b.head);
            to.rad_head = b.rad_head;
            (to.curve_in_x, to.curve_in_z) = (-b.curve_in_x, b.curve_in_z);
            to.scale_in = b.scale_in;
            to.ease1 = b.ease1;
            to.roll1 = -b.roll1;
            let head = to.head;
            if let Some(p) = self[m].parent.filter(|_| self[m].flag & BONE_CONNECTED != 0) {
                self[p].tail = head;
                self[p].rad_tail = b.rad_head;
            }
        }
        if part(BONE_SELECTED) {
            let to = &mut self[m];
            (to.dist, to.weight, to.segments) = (b.dist, b.weight, b.segments);
            (to.xwidth, to.zwidth) = (b.xwidth, b.zwidth);
        }
    }

    /// `ED_armature_edit_transform_mirror_update`.
    pub fn edit_transform_mirror_update(&mut self) {
        for i in self.ids() {
            self.transform_mirror_update(i, true);
        }
    }

    /// `ED_armature_ebone_selectflag_get`: a connected bone's root is its parent's tip.
    #[must_use]
    pub fn selectflag(&self, id: EditBoneId) -> i32 {
        let b = &self[id];
        match b.parent {
            Some(p) if b.is_connected() => {
                let root = if self[p].flag & BONE_TIPSEL != 0 { BONE_ROOTSEL } else { 0 };
                b.flag & (BONE_SELECTED | BONE_TIPSEL) | root
            }
            _ => b.flag & BONE_SELECT_ALL,
        }
    }

    /// `ED_armature_ebone_selectflag_set`.
    pub fn set_selectflag(&mut self, id: EditBoneId, flag: i32) {
        let flag = flag & BONE_SELECT_ALL;
        self[id].flag = self[id].flag & !BONE_SELECT_ALL | flag;
        if let Some(p) = self[id].parent.filter(|_| self[id].flag & BONE_CONNECTED != 0) {
            set_flag(&mut self[p].flag, BONE_TIPSEL, flag & BONE_ROOTSEL != 0);
        }
    }

    /// `ED_armature_ebone_selectflag_enable`.
    pub fn selectflag_enable(&mut self, id: EditBoneId, flag: i32) {
        self.set_selectflag(id, self[id].flag | flag);
    }

    /// `ED_armature_ebone_selectflag_disable`.
    pub fn selectflag_disable(&mut self, id: EditBoneId, flag: i32) {
        self.set_selectflag(id, self[id].flag & !flag);
    }

    /// `ED_armature_ebone_select_set`.
    pub fn select_set(&mut self, id: EditBoneId, select: bool) {
        self.set_selectflag(id, if select { BONE_SELECT_ALL } else { 0 });
    }
}

/// Turns a flag on or off.
pub(crate) fn set_flag(flags: &mut i32, flag: i32, on: bool) {
    if on { *flags |= flag } else { *flags &= !flag }
}
