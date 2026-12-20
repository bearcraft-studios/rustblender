// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/armature/armature_edit.cc and `screen_ctx_selected_bones_` of
// source/blender/editors/screen/screen_context.cc (v5.3.1).

//! Operators on the bones of one armature in edit mode. Each returns whether it changed anything, where
//! the original says so.
//!
//! Deleting and dissolving return the names of the bones that went: their pose channels go too
//! (`BKE_pose_channels_remove`).
//!
//! Not here yet: Fill Between Joints, and moving an armature's origin.

use super::armature_utils::{BONE_SELECT_ALL, EditArmature, EditBone, EditBoneId, set_flag};
use blenkernel::armature::vec_roll_to_mat3_normalized;
use blenkernel::rig_enums::*;
use blenlib::math_vector::{angle_v3v3, dot_v3, mul_v3_fl, negate_v3, normalize_v3, project_v3_normalized};
use blenlib::{Float3, Float3x3, Float4x4, add_v3, cross_v3, len_v3, sub_v3};
use std::collections::BTreeMap;
use std::f32::consts::FRAC_PI_2;

/// `ED_armature_ebone_roll_to_vector`: the roll that turns a bone's Z axis to `align_axis`, or with
/// `axis_only` the nearer of both its ends.
#[must_use]
pub fn roll_to_vector(bone: &EditBone, align_axis: Float3, axis_only: bool) -> f32 {
    let (nor, len) = normalize_v3(sub_v3(bone.tail, bone.head));
    if len <= f32::EPSILON || dot_v3(align_axis, nor).abs() >= 1.0 - f32::EPSILON {
        return 0.0;
    }
    let [_, _, z] = vec_roll_to_mat3_normalized(nor, 0.0).0;
    // The axis seen along the bone.
    let mut proj = sub_v3(align_axis, project_v3_normalized(align_axis, nor));
    if axis_only && angle_v3v3(proj, z) > FRAC_PI_2 {
        proj = negate_v3(proj);
    }
    let roll = angle_v3v3(proj, z);
    if dot_v3(cross_v3(z, proj), nor) < 0.0 { -roll } else { roll }
}

/// `eCalcRollTypes`: where the Z axes of the bones are to point. The vectors are in world space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CalcRoll {
    /// Local X or Z tangent: between the bone and its parent, or across both.
    TangentX {
        negative: bool,
    },
    TangentZ {
        negative: bool,
    },
    /// Global X, Y or Z (0 to 2).
    Global {
        axis: usize,
        negative: bool,
    },
    /// The active bone's Z axis.
    Active {
        axis_flip: bool,
    },
    /// The third axis of the view (`viewinv`).
    View {
        axis: Float3,
        axis_flip: bool,
    },
    /// Away from the bone's head to the cursor.
    Cursor {
        location: Float3,
        axis_flip: bool,
    },
}

impl EditArmature {
    fn is_visible_editable(&self, id: EditBoneId) -> bool {
        self.is_visible(id) && self[id].is_editable()
    }

    /// The context's `selected_bones`, or with `editable` its `selected_editable_bones`: with mirrored
    /// editing, also those on the other side.
    #[must_use]
    pub fn selected_bones(&self, editable: bool) -> Vec<EditBoneId> {
        let mut out = Vec::new();
        for i in self.ids() {
            if self.is_selected(i) && (!editable || self[i].is_editable()) {
                out.push(i);
                if self.flag & ARM_MIRROR_EDIT != 0 {
                    out.extend(self.mirrored(i).filter(|&m| self[m].flag & BONE_SELECTED == 0));
                }
            }
        }
        out
    }

    /// `armature_calc_roll_exec`. False when there is no active bone to take the axis from.
    pub fn calc_roll(&mut self, object_to_world: &Float4x4, calc: CalcRoll, axis_only: bool) -> bool {
        // Where the matrix can't be inverted, the original keeps it as it is.
        let world = object_to_world.to_3x3();
        let imat = world.inverted().unwrap_or(world);
        let flip = |v: Float3, on: bool| if on { negate_v3(v) } else { v };
        let axis = match calc {
            CalcRoll::Cursor { location, axis_flip } => {
                let inv = object_to_world.inverted().unwrap_or(Float4x4([[0.0; 4]; 4]));
                let cursor = inv.transform_point(location);
                for i in self.ids() {
                    let (rel, len) = normalize_v3(flip(sub_v3(cursor, self[i].head), axis_flip));
                    if self.is_visible_editable(i) && len != 0.0 {
                        self[i].roll = roll_to_vector(&self[i], rel, axis_only);
                    }
                }
                None
            }
            CalcRoll::TangentX { negative } => {
                self.roll_to_tangents(false, negative, axis_only);
                None
            }
            CalcRoll::TangentZ { negative } => {
                self.roll_to_tangents(true, negative, axis_only);
                None
            }
            CalcRoll::Global { axis, negative } => {
                let unit = [0, 1, 2].map(|i| if i == axis { 1.0 } else { 0.0 });
                Some(flip(normalize_v3(imat.mul_v3(unit)).0, negative))
            }
            CalcRoll::Active { axis_flip } => {
                let Some(active) = self.act_edbone else { return false };
                let Float3x3([_, _, z]) = self.to_mat3(active);
                Some(flip(z, axis_flip))
            }
            CalcRoll::View { axis, axis_flip } => Some(flip(imat.mul_v3(axis), axis_flip)),
        };
        if let Some(axis) = axis {
            for i in self.ids() {
                if self.is_visible_editable(i) {
                    self[i].roll = roll_to_vector(&self[i], axis, axis_only);
                }
            }
        }
        self.mirror_rolls();
        true
    }

    /// The tangent part of `armature_calc_roll_exec`.
    fn roll_to_tangents(&mut self, across: bool, axis_flip: bool, axis_only: bool) {
        for i in self.ids() {
            let Some(parent) = self[i].parent else { continue };
            let (is_edit, is_edit_parent) = (self.is_visible_editable(i), self.is_visible_editable(parent));
            if !is_edit && !is_edit_parent {
                continue;
            }
            let a = normalize_v3(sub_v3(self[i].tail, self[i].head)).0;
            // Bones in one line have no tangent: the next one above is taken.
            let vec = std::iter::once(parent).chain(self.ancestors(parent)).find_map(|other| {
                let b = normalize_v3(sub_v3(self[other].head, self[other].tail)).0;
                let (vec, len) = normalize_v3(if across { cross_v3(a, b) } else { add_v3(a, b) });
                // A NaN counts as a direction, as in the original.
                if len < 0.000_01 { None } else { Some(vec) }
            });
            let Some(vec) = vec else { continue };
            let vec = if axis_flip { negate_v3(vec) } else { vec };
            if is_edit {
                self[i].roll = roll_to_vector(&self[i], vec, axis_only);
            }
            // A parent that has none itself.
            if is_edit_parent && self[parent].parent.is_none() {
                self[parent].roll = roll_to_vector(&self[parent], vec, axis_only);
            }
        }
    }

    /// With mirrored editing, bones that aren't selected take the roll of the other side.
    fn mirror_rolls(&mut self) {
        if self.flag & ARM_MIRROR_EDIT == 0 {
            return;
        }
        for i in self.ids() {
            if !self.is_visible_editable(i)
                && let Some(m) = self.mirrored(i)
                && self.is_visible_editable(m)
            {
                self[i].roll = -self[m].roll;
            }
        }
    }

    /// `armature_roll_clear_exec`.
    pub fn roll_clear(&mut self, roll: f32) {
        for i in self.ids() {
            if self.is_visible_editable(i) {
                self[i].roll = roll;
            }
        }
        self.mirror_rolls();
    }

    /// `chains_find_tips`: the last bone of each chain, in the order the original finds them.
    fn chains_find_tips(&self) -> Vec<EditBoneId> {
        let mut list: Vec<EditBoneId> = Vec::new();
        for cur in self.ids() {
            // It is in a chain already, or one of its ancestors ends a chain, which now ends here.
            if list.iter().any(|&t| t == cur || self.is_child_recursive(cur, t)) {
                continue;
            }
            let end = self.ancestors(cur).find_map(|a| list.iter().position(|&t| t == a));
            match end.and_then(|e| list.get_mut(e)) {
                Some(tip) => *tip = cur,
                None => list.push(cur),
            }
        }
        list
    }

    /// `armature_switch_direction_exec`.
    pub fn switch_direction(&mut self) {
        let chains = self.chains_find_tips();
        if chains.is_empty() {
            return;
        }
        self.tag_select_mirrored();
        self.clear_swap_done_flags();
        for tip in chains {
            let mut child = None;
            let mut next = Some(tip);
            while let Some(i) = next {
                let parent = self[i].parent;
                next = parent;
                if self[i].flag & BONE_TRANSFORM != 0 {
                    continue;
                }
                if self.is_visible_editable(i) {
                    let b = &mut self[i];
                    std::mem::swap(&mut b.head, &mut b.tail);
                    b.parent = child;
                    let meets = child.is_some_and(|c| self[c].tail == self[i].head);
                    set_flag(&mut self[i].flag, BONE_CONNECTED, meets);
                    child = Some(i);
                } else {
                    if parent.is_some_and(|p| self.is_visible_editable(p)) {
                        self[i].parent = None;
                        self[i].flag &= !BONE_CONNECTED;
                    }
                    child = None;
                }
                self[i].flag |= BONE_TRANSFORM;
            }
        }
        self.clear_swap_done_flags();
        self.tag_unselect();
    }

    /// `armature_clear_swap_done_flags`.
    fn clear_swap_done_flags(&mut self) {
        for i in self.ids() {
            self[i].flag &= !BONE_TRANSFORM;
        }
    }

    /// `fix_editbone_connected_children`: connected bones move to the tail they hang at.
    pub fn fix_connected_children(&mut self, id: EditBoneId) {
        for c in self.children(id) {
            if self[c].flag & BONE_CONNECTED != 0 {
                // `fix_connected_bone`.
                let (tail, head) = (self[id].tail, self[c].head);
                if tail != head {
                    let diff = sub_v3(tail, head);
                    self[c].head = add_v3(head, diff);
                    self[c].tail = add_v3(self[c].tail, diff);
                }
                self.fix_connected_children(c);
            }
        }
    }

    /// `bone_align_to_bone`.
    fn align_to_bone(&mut self, id: EditBoneId, to: EditBoneId) {
        let axis = normalize_v3(sub_v3(self[to].tail, self[to].head)).0;
        let length = len_v3(sub_v3(self[id].tail, self[id].head));
        self[id].tail = add_v3(self[id].head, mul_v3_fl(axis, length));
        self[id].roll = self[to].roll;
        self.fix_connected_children(id);
    }

    /// `armature_align_bones_exec`: the selected bones along the active one, or the active one along
    /// its parent. False without an active bone.
    pub fn align_bones(&mut self) -> bool {
        let Some(active) = self.act_edbone else { return false };
        let mirror = self.flag & ARM_MIRROR_EDIT != 0;
        let active_mirrored = if mirror { self.mirrored(active).unwrap_or(active) } else { active };
        let selected = self.selected_bones(true);
        if selected.len() <= 1 {
            if let Some(p) = self[active].parent {
                self.align_to_bone(active, p);
                if mirror && let Some(p) = self[active_mirrored].parent {
                    self.align_to_bone(active_mirrored, p);
                }
            }
            return true;
        }
        for i in selected {
            // Without mirroring the original compares with no bone there.
            if i == active || (mirror && i == active_mirrored) {
                continue;
            }
            if self[i].flag & BONE_SELECTED != 0 {
                self.align_to_bone(i, active);
            } else if mirror {
                self.align_to_bone(i, active_mirrored);
            }
        }
        true
    }

    /// `armature_split_exec`: selected bones and the others no longer hang at each other.
    pub fn split(&mut self) {
        for i in self.ids() {
            if let Some(p) = self[i].parent
                && self[i].flag & BONE_SELECTED != self[p].flag & BONE_SELECTED
            {
                self[i].parent = None;
                self[i].flag &= !BONE_CONNECTED;
            }
        }
        for i in self.ids() {
            self.select_set(i, self[i].flag & BONE_SELECTED != 0);
        }
    }

    /// `armature_delete_selected_exec`. Returns the names of the bones that went.
    pub fn delete_selected(&mut self) -> Vec<String> {
        let mut gone = Vec::new();
        if self.selected_bones(false).is_empty() {
            return gone;
        }
        self.select_mirrored(BONE_SELECTED);
        for i in self.ids() {
            if self.is_selected(i) {
                gone.push(self[i].name.clone());
                self.remove(i, true);
            }
        }
        if !gone.is_empty() {
            self.sync_selection();
        }
        gone
    }

    /// `armature_dissolve_selected_exec`: two bones that meet in a selected joint become one. Returns the
    /// names of the bones that went.
    pub fn dissolve_selected(&mut self) -> Vec<String> {
        let ids = self.ids();
        for &i in &ids {
            self[i].flag &= !BONE_DONE;
        }
        // What mirroring selects is unselected again afterwards.
        let mut added = BTreeMap::new();
        if self.flag & ARM_MIRROR_EDIT != 0 {
            let before: Vec<_> = ids.iter().map(|&i| self[i].flag).collect();
            self.select_mirrored(BONE_SELECT_ALL);
            added = ids.iter().zip(before).map(|(&i, f)| (i, self[i].flag & !f)).collect();
        }

        // `temp.ebone`: the only bone connected to each, if there is only one.
        let mut only: BTreeMap<EditBoneId, Option<EditBoneId>> = BTreeMap::new();
        for &i in &ids {
            if let Some(p) = self[i].parent.filter(|_| self[i].flag & BONE_CONNECTED != 0) {
                only.entry(p).and_modify(|o| *o = None).or_insert(Some(i));
            }
        }
        let mut only: BTreeMap<_, _> = only.into_iter().filter_map(|(p, c)| Some((p, c?))).collect();
        // Joints that are hidden or not selected.
        for &i in &ids {
            let flag = if self.is_visible(i) { self.selectflag(i) } else { 0 };
            if flag & (BONE_TIPSEL | BONE_SELECTED) == 0 {
                only.remove(&i);
            }
            if flag & (BONE_ROOTSEL | BONE_SELECTED) == 0
                && let Some(p) = self[i].parent.filter(|_| self[i].flag & BONE_CONNECTED != 0)
            {
                only.remove(&p);
            }
        }
        for &i in &ids {
            if self[i].parent.is_some_and(|p| only.get(&p) == Some(&i)) {
                self[i].flag |= BONE_DONE;
            }
        }

        let mut gone = Vec::new();
        for &i in &ids {
            if self[i].flag & BONE_DONE != 0
                && let Some(p) = self[i].parent
            {
                let (tail, rad_tail, flag) = (self[i].tail, self[i].rad_tail, self[i].flag);
                self[p].tail = tail;
                self[p].rad_tail = rad_tail;
                set_flag(&mut self[p].flag, BONE_TIPSEL, flag & BONE_TIPSEL != 0);
                gone.push(self[i].name.clone());
                self.remove(i, false);
            }
        }
        if gone.is_empty() {
            return gone;
        }
        for i in self.ids() {
            if let Some(p) = self[i].parent.filter(|p| self[i].flag & BONE_CONNECTED != 0 && only.contains_key(p)) {
                self[i].rad_head = self[p].rad_tail;
            }
            self[i].flag &= !added.get(&i).copied().unwrap_or(0);
        }
        self.sync_selection();
        gone
    }

    /// `armature_hide_exec`: hides the selected bones, or with `unselected` the others.
    pub fn hide(&mut self, unselected: bool) -> bool {
        if self.selected_bones(false).is_empty() {
            return false;
        }
        let mut changed = false;
        for i in self.ids() {
            if self.is_visible(i) && (self[i].flag & BONE_SELECTED != 0) != unselected {
                self[i].flag = self[i].flag & !BONE_SELECT_ALL | BONE_HIDDEN_A;
                changed = true;
            }
        }
        if changed {
            self.sync_selection();
        }
        true
    }

    /// `armature_reveal_exec`.
    pub fn reveal(&mut self, select: bool) {
        let mut changed = false;
        for i in self.ids() {
            if self[i].flag & BONE_HIDDEN_A != 0 && self.collections.any_visible(&self[i].collections) {
                if self[i].flag & BONE_UNSELECTABLE == 0 {
                    set_flag(&mut self[i].flag, BONE_SELECT_ALL, select);
                }
                self[i].flag &= !BONE_HIDDEN_A;
                changed = true;
            }
        }
        if changed {
            self.sync_selection();
        }
    }
}
