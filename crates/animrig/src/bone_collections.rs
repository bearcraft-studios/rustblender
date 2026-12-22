// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/animrig/intern/bone_collections.cc and bone_collections_internal.hh
// (v5.3.1).

//! Bone collections: named groups of bones in a tree, that show and hide them.
//!
//! The collections of an armature stand in one array: first the roots, then each collection's
//! children side by side (`child_index`, `child_count`). A [`CollectionId`] stays the same while
//! the array is put in another order; an index into the array does not.
//!
//! Which bones a collection has is kept twice, as in the original: the collection's members, and
//! the collections of each bone (`Bone.runtime.collections`, here [`BoneCollections::of_bone`]).
//! While an armature is edited, only the edit bones know; `reconstruct` makes both from them.
//!
//! Not here: overrides of libraries, and the paths of animation that follow a new name
//! (`BKE_animdata_fix_paths`).

use blenlib::string_utils::{fit, uniquename_fit};
use std::cmp::Ordering;

/// `MAXBONENAME` and the length of a bone collection's name, with the ending zero.
pub const MAX_NAME: usize = 64;

/// `eBoneCollection_Flag`.
pub const BONE_COLLECTION_VISIBLE: u8 = 1 << 0;
/// Never shown to the user yet, as in the original.
pub const BONE_COLLECTION_SELECTABLE: u8 = 1 << 1;
/// Added by an override of a library.
pub const BONE_COLLECTION_OVERRIDE_LIBRARY_LOCAL: u8 = 1 << 2;
/// All collections above it are visible. Kept up to date here, so that nobody has to walk up.
pub const BONE_COLLECTION_ANCESTORS_VISIBLE: u8 = 1 << 3;
pub const BONE_COLLECTION_SOLO: u8 = 1 << 4;
pub const BONE_COLLECTION_EXPANDED: u8 = 1 << 5;

const DEFAULT_FLAGS: u8 = BONE_COLLECTION_VISIBLE | BONE_COLLECTION_SELECTABLE | BONE_COLLECTION_ANCESTORS_VISIBLE;
const DEFAULT_NAME: &str = "Bones";

/// `BoneCollection *`: names one collection of an armature for as long as it lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CollectionId(u32);

/// `BoneCollection`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoneCollection {
    pub name: String,
    /// `eBoneCollection_Flag`.
    pub flags: u8,
    /// Where its children begin in the array; 0 when it has none.
    pub child_index: usize,
    pub child_count: usize,
    /// The bones in it, by their place in the armature.
    pub bones: Vec<usize>,
}

impl BoneCollection {
    #[must_use]
    pub fn is_visible(&self) -> bool {
        self.flags & BONE_COLLECTION_VISIBLE != 0
    }

    #[must_use]
    pub fn is_visible_with_ancestors(&self) -> bool {
        self.is_visible() && self.flags & BONE_COLLECTION_ANCESTORS_VISIBLE != 0
    }

    #[must_use]
    pub fn is_solo(&self) -> bool {
        self.flags & BONE_COLLECTION_SOLO != 0
    }

    #[must_use]
    pub fn is_expanded(&self) -> bool {
        self.flags & BONE_COLLECTION_EXPANDED != 0
    }

    /// `ANIM_armature_bonecoll_is_expanded_set`.
    pub fn set_expanded(&mut self, is_expanded: bool) {
        set(&mut self.flags, BONE_COLLECTION_EXPANDED, is_expanded);
    }
}

fn set(flags: &mut u8, flag: u8, on: bool) {
    if on { *flags |= flag } else { *flags &= !flag }
}

/// `MoveLocation`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveLocation {
    Before,
    After,
}

/// What a `bArmature` has of bone collections.
#[derive(Clone, Debug, Default)]
pub struct BoneCollections {
    /// By id; a removed collection leaves `None`.
    all: Vec<Option<BoneCollection>>,
    /// `collection_array`.
    array: Vec<CollectionId>,
    root_count: usize,
    active: Option<CollectionId>,
    active_index: Option<usize>,
    /// `active_collection_name`, what a file says of the active collection.
    active_name: String,
    /// `ARM_BCOLL_SOLO_ACTIVE` of the armature's flag.
    pub solo_active: bool,
    /// `Bone.runtime.collections` of each bone.
    refs: Vec<Vec<CollectionId>>,
}

impl BoneCollections {
    /// Takes the collections of a file, in the order of its array, and makes what isn't kept in
    /// files.
    #[must_use]
    pub fn from_array(array: Vec<BoneCollection>, root_count: usize, active_name: &str, solo_active: bool) -> Self {
        let ids = (0..).map(CollectionId).take(array.len()).collect();
        let all = array.into_iter().map(Some).collect();
        let active_name = active_name.to_owned();
        let mut c = BoneCollections { all, array: ids, root_count, active_name, solo_active, ..Self::default() };
        c.runtime_refresh();
        c
    }

    /// `ANIM_armature_runtime_refresh`.
    pub fn runtime_refresh(&mut self) {
        self.refs.clear();
        // `ANIM_armature_bonecoll_active_runtime_refresh`.
        let active = if self.active_name.is_empty() { None } else { self.find_by_name(&self.active_name) };
        self.set_active(active);
        for root in self.roots().to_vec() {
            self.ancestors_visible_update(None, root);
        }
        for id in self.array.clone() {
            for bone in self.find(id).map(|c| c.bones.clone()).unwrap_or_default() {
                self.add_reference(bone, id);
            }
        }
    }

    /// `collections_span`: all of them, in the order of the array.
    #[must_use]
    pub fn array(&self) -> &[CollectionId] {
        &self.array
    }

    /// `collections_roots`.
    #[must_use]
    pub fn roots(&self) -> &[CollectionId] {
        self.array.get(..self.root_count).unwrap_or(&self.array)
    }

    /// `collection_children`.
    #[must_use]
    pub fn children(&self, id: CollectionId) -> &[CollectionId] {
        let Some(c) = self.find(id) else { return &[] };
        self.array.get(c.child_index..c.child_index + c.child_count).unwrap_or(&[])
    }

    #[must_use]
    pub fn find(&self, id: CollectionId) -> Option<&BoneCollection> {
        self.all.get(id.0 as usize)?.as_ref()
    }

    pub fn find_mut(&mut self, id: CollectionId) -> Option<&mut BoneCollection> {
        self.all.get_mut(id.0 as usize)?.as_mut()
    }

    /// The collections in the order of the array.
    pub fn iter(&self) -> impl Iterator<Item = (CollectionId, &BoneCollection)> {
        self.array.iter().filter_map(|&id| Some((id, self.find(id)?)))
    }

    /// The collection with an index into the array.
    #[must_use]
    pub fn at(&self, index: usize) -> Option<CollectionId> {
        self.array.get(index).copied()
    }

    fn at_index(&self, index: usize) -> Option<&BoneCollection> {
        self.find(self.at(index)?)
    }

    /// `armature_bonecoll_find_index`.
    #[must_use]
    pub fn find_index(&self, id: CollectionId) -> Option<usize> {
        self.array.iter().position(|&i| i == id)
    }

    /// `ANIM_armature_bonecoll_get_by_name`.
    #[must_use]
    pub fn find_by_name(&self, name: &str) -> Option<CollectionId> {
        self.iter().find(|(_, c)| c.name == name).map(|(id, _)| id)
    }

    /// `armature_bonecoll_find_parent_index`: `None` for a root.
    #[must_use]
    pub fn find_parent_index(&self, index: usize) -> Option<usize> {
        if index < self.root_count {
            return None;
        }
        self.array.iter().position(|&id| {
            self.find(id).is_some_and(|c| c.child_index <= index && index < c.child_index + c.child_count)
        })
    }

    /// `armature_bonecoll_is_root`.
    #[must_use]
    pub fn is_root(&self, index: usize) -> bool {
        index < self.root_count
    }

    /// `armature_bonecoll_is_child_of`; a root is a child of `None`.
    #[must_use]
    pub fn is_child_of(&self, parent: Option<usize>, child: usize) -> bool {
        if self.is_root(child) {
            return parent.is_none();
        }
        let Some(p) = parent.and_then(|p| self.at_index(p)) else { return false };
        p.child_index <= child && child < p.child_index + p.child_count
    }

    /// `armature_bonecoll_is_descendant_of`.
    #[must_use]
    pub fn is_descendant_of(&self, parent: usize, descendant: usize) -> bool {
        if self.is_child_of(Some(parent), descendant) {
            return true;
        }
        let Some(p) = self.at_index(parent) else { return false };
        (p.child_index..p.child_index + p.child_count).any(|i| self.is_descendant_of(i, descendant))
    }

    /// `bonecoll_child_number`.
    fn child_number(&self, parent: Option<usize>, index: usize) -> usize {
        let first = parent.and_then(|p| self.at_index(p)).map_or(0, |p| p.child_index);
        index.saturating_sub(first)
    }

    /// `armature_bonecoll_child_number_find`.
    #[must_use]
    pub fn child_number_find(&self, id: CollectionId) -> Option<usize> {
        let index = self.find_index(id)?;
        Some(self.child_number(self.find_parent_index(index), index))
    }

    /// Where the children of a collection begin and how many there are; the armature itself stands for
    /// the parent of the roots.
    fn range(&self, parent: Option<CollectionId>) -> (usize, usize) {
        parent.map_or((0, self.root_count), |p| self.find(p).map_or((0, 0), |p| (p.child_index, p.child_count)))
    }

    /// `armature_bonecoll_child_number_set`: moves a collection among its parent's children; `None`
    /// is the last place. Returns its new index, or `None` when there is no such place.
    pub fn child_number_set(&mut self, id: CollectionId, new: Option<usize>) -> Option<usize> {
        let index = self.find_index(id)?;
        let parent = self.find_parent_index(index).and_then(|p| self.at(p));
        let (first, count) = self.range(parent);
        let new = new.unwrap_or(count.saturating_sub(1));
        if new >= count {
            return None;
        }
        let to = first + new;
        self.move_block(index, to);
        // Moving the first child, or to its place, moves the parent's range with it.
        if let Some(p) = parent.and_then(|p| self.find_mut(p)) {
            p.child_index = first;
        }
        if self.active_index == Some(index) {
            self.set_active_index(Some(to));
        }
        Some(to)
    }

    // The active collection.

    #[must_use]
    pub fn active(&self) -> Option<CollectionId> {
        self.active
    }

    #[must_use]
    pub fn active_index(&self) -> Option<usize> {
        self.active_index
    }

    #[must_use]
    pub fn active_name(&self) -> &str {
        &self.active_name
    }

    /// `ANIM_armature_bonecoll_active_set`.
    pub fn set_active(&mut self, id: Option<CollectionId>) {
        self.set_active_index(id.and_then(|id| self.find_index(id)));
    }

    /// `ANIM_armature_bonecoll_active_index_set`.
    pub fn set_active_index(&mut self, index: Option<usize>) {
        let id = index.and_then(|i| self.at(i));
        self.active = id;
        self.active_index = id.and(index);
        self.active_name = id.and_then(|id| self.find(id)).map(|c| c.name.clone()).unwrap_or_default();
    }

    // Adding, moving, naming and removing.

    fn unique_name(&self, id: Option<CollectionId>, name: &str) -> String {
        uniquename_fit(name, DEFAULT_NAME, '.', MAX_NAME, |n| self.iter().any(|(i, c)| Some(i) != id && c.name == n))
    }

    /// `ANIM_armature_bonecoll_new`: below the collection with an index, or a root.
    pub fn add(&mut self, name: &str, parent: Option<usize>) -> CollectionId {
        let name = self.unique_name(None, fit(name, MAX_NAME));
        let id = CollectionId(u32::try_from(self.all.len()).unwrap_or(u32::MAX));
        self.all.push(Some(BoneCollection { name, flags: DEFAULT_FLAGS, ..BoneCollection::default() }));
        let parent = parent.and_then(|p| self.at(p));
        let end = self.array.len();
        // `bonecoll_insert_as_child`, `bonecoll_insert_as_root`.
        let at = match parent.and_then(|p| self.find_mut(p)) {
            None => self.root_count,
            Some(p) => {
                if p.child_index == 0 {
                    p.child_index = end;
                }
                p.child_index + p.child_count
            }
        };
        self.insert_at_index(id, at);
        match parent.and_then(|p| self.find_mut(p)) {
            None => self.root_count += 1,
            Some(p) => p.child_count += 1,
        }
        self.ancestors_visible_update(parent, id);
        // The active one may have moved.
        self.set_active(self.active);
        id
    }

    /// `bonecoll_insert_at_index`.
    fn insert_at_index(&mut self, id: CollectionId, index: usize) {
        self.array.push(id);
        self.rotate_block(index, (self.array.len() - 1).saturating_sub(index), true);
        if let Some(active) = self.active_index.filter(|&a| a >= index) {
            self.set_active_index(Some(active + 1));
        }
    }

    /// `bonecolls_rotate_block`: moves `count` collections from `start` on one place to the end (or to
    /// the start) of the array; the one that was there goes to their other side.
    fn rotate_block(&mut self, start: usize, count: usize, to_end: bool) {
        if count == 0 {
            return;
        }
        let (from, to) = if to_end { (start + count, start) } else { (start - 1, start + count - 1) };
        if let Some(block) = self.array.get_mut(from.min(to)..=from.max(to)) {
            if to_end { block.rotate_right(1) } else { block.rotate_left(1) }
        }
        let moved = |i: usize| match (start..start + count).contains(&i) {
            false => i,
            true if to_end => i + 1,
            true => i - 1,
        };
        for &id in &self.array {
            if let Some(Some(c)) = self.all.get_mut(id.0 as usize)
                && (c.child_index != 0 || c.child_count != 0)
            {
                c.child_index = moved(c.child_index);
            }
        }
        self.active_index = self.active_index.map(|a| if a == from { to } else { moved(a) });
    }

    /// `bonecolls_move_to_index`.
    fn move_block(&mut self, from: usize, to: usize) {
        match from.cmp(&to) {
            Ordering::Equal => {}
            Ordering::Less => self.rotate_block(from + 1, to - from, false),
            Ordering::Greater => self.rotate_block(to, from - to, true),
        }
    }

    /// `ANIM_armature_bonecoll_move_to_index`: only among its brothers.
    pub fn move_to_index(&mut self, from: usize, to: usize) -> bool {
        if from >= self.array.len() || to >= self.array.len() || from == to {
            return false;
        }
        let parent = self.find_parent_index(from);
        if !self.is_child_of(parent, to) {
            return false;
        }
        let parent = parent.and_then(|p| self.at(p));
        let (first, _) = self.range(parent);
        self.move_block(from, to);
        if let Some(p) = parent.and_then(|p| self.find_mut(p)) {
            p.child_index = first;
        }
        true
    }

    /// `ANIM_armature_bonecoll_move_before_after_index`: beside another, which may have another
    /// parent. Returns its new index.
    pub fn move_before_after_index(&mut self, from: usize, mut to: usize, place: MoveLocation) -> Option<usize> {
        let from_parent = self.find_parent_index(from);
        let to_parent = self.find_parent_index(to);
        if from_parent != to_parent {
            let number = self.child_number(to_parent, to) + usize::from(place == MoveLocation::After);
            return self.move_to_parent(from, Some(number), from_parent, to_parent);
        }
        match place {
            MoveLocation::Before if to > from => to -= 1,
            MoveLocation::After if to < from => to += 1,
            _ => {}
        }
        self.move_to_index(from, to).then_some(to)
    }

    /// `ANIM_armature_bonecoll_move`: some steps among its brothers. False when the step leaves the
    /// array.
    pub fn move_by(&mut self, id: CollectionId, step: isize) -> bool {
        let Some(index) = self.find_index(id) else { return false };
        let Some(to) = index.checked_add_signed(step).filter(|&t| t < self.array.len()) else { return false };
        self.move_to_index(index, to);
        true
    }

    /// `armature_bonecoll_move_to_parent`: `to_child` is its place among the new parent's
    /// children, `None` behind the last. Returns its new index.
    pub fn move_to_parent(
        &mut self,
        from: usize,
        to_child: Option<usize>,
        from_parent: Option<usize>,
        to_parent: Option<usize>,
    ) -> Option<usize> {
        if from_parent == to_parent {
            return Some(from);
        }
        let id = self.at(from)?;
        let from_parent = from_parent.and_then(|p| self.at(p));
        let to_parent = to_parent.and_then(|p| self.at(p));
        let (to_first, to_count) = self.range(to_parent);
        let to_child = to_child.unwrap_or(to_count);
        let to = if to_count == 0 {
            self.array.len() - 1
        } else {
            // The collection itself leaves a gap.
            let to = to_first + to_child;
            if to > from { to - 1 } else { to }
        };
        let bump = self.range(from_parent).0 == from && to <= from;
        let becomes_first = to_child == 0 || to_count == 0;
        self.move_block(from, to);

        match from_parent.and_then(|p| self.find_mut(p)) {
            None => self.root_count = self.root_count.saturating_sub(1),
            Some(p) => {
                p.child_count = p.child_count.saturating_sub(1);
                if p.child_count == 0 {
                    p.child_index = 0;
                } else if bump {
                    p.child_index += 1;
                }
            }
        }
        match to_parent.and_then(|p| self.find_mut(p)) {
            None => self.root_count += 1,
            Some(p) => {
                if becomes_first {
                    p.child_index = to;
                }
                p.child_count += 1;
            }
        }
        self.ancestors_visible_update(to_parent, id);
        Some(to)
    }

    /// `ANIM_armature_bonecoll_name_set`. Returns the old name, for the paths of animation.
    pub fn set_name(&mut self, id: CollectionId, name: &str) -> String {
        let name = self.unique_name(Some(id), fit(name, MAX_NAME));
        if self.active == Some(id) {
            self.active_name.clone_from(&name);
        }
        self.find_mut(id).map(|c| std::mem::replace(&mut c.name, name)).unwrap_or_default()
    }

    /// `ANIM_armature_bonecoll_remove`: its children go to its parent, in its place. Edit bones that
    /// are in it must drop the id themselves.
    pub fn remove(&mut self, id: CollectionId) -> bool {
        let Some(mut index) = self.find_index(id) else { return false };
        let active = self.active_index;
        let mut parent_index = self.find_parent_index(index);
        let parent = parent_index.and_then(|p| self.at(p));
        let mut to_child = self.child_number(parent_index, index);
        while let Some(first) = self.find(id).filter(|c| c.child_count > 0).map(|c| c.child_index) {
            self.move_to_parent(first, Some(to_child), Some(index), parent_index);
            // Moving may have moved these two.
            index = self.find_index(id).unwrap_or(index);
            parent_index = parent.and_then(|p| self.find_index(p));
            to_child += 1;
        }
        match parent.and_then(|p| self.find_mut(p)) {
            None => self.root_count = self.root_count.saturating_sub(1),
            Some(p) => {
                p.child_count = p.child_count.saturating_sub(1);
                if p.child_count == 0 {
                    p.child_index = 0;
                }
            }
        }
        self.move_block(index, self.array.len() - 1);
        self.array.pop();

        // The active one is found again by its place: its next brother, or the one before, or the
        // parent.
        if let Some(active) = active {
            if self.is_child_of(parent_index, active) {
                self.set_active_index(Some(active));
            } else if active > 0 && self.is_child_of(parent_index, active - 1) {
                self.set_active_index(Some(active - 1));
            } else {
                self.set_active_index(parent_index);
            }
        }
        // `bonecoll_unassign_and_free`.
        for refs in &mut self.refs {
            refs.retain(|&r| r != id);
        }
        let gone = self.all.get_mut(id.0 as usize).and_then(Option::take);
        if gone.is_some_and(|c| c.is_solo()) {
            self.refresh_solo_active();
        }
        true
    }

    // Showing.

    /// `ancestors_visible_descendants_update`, and `ancestors_visible_descendants_clear` when
    /// `is_visible` is false.
    fn descendants_update(&mut self, id: CollectionId, is_visible: bool) {
        let is_visible = is_visible && self.find(id).is_some_and(BoneCollection::is_visible_with_ancestors);
        for child in self.children(id).to_vec() {
            if let Some(c) = self.find_mut(child) {
                set(&mut c.flags, BONE_COLLECTION_ANCESTORS_VISIBLE, is_visible);
            }
            self.descendants_update(child, is_visible);
        }
    }

    /// `ancestors_visible_update`.
    fn ancestors_visible_update(&mut self, parent: Option<CollectionId>, id: CollectionId) {
        let on = parent.is_none_or(|p| self.find(p).is_some_and(BoneCollection::is_visible_with_ancestors));
        if let Some(c) = self.find_mut(id) {
            set(&mut c.flags, BONE_COLLECTION_ANCESTORS_VISIBLE, on);
        }
        self.descendants_update(id, true);
    }

    /// `ANIM_armature_bonecoll_is_visible_set`.
    pub fn set_visible(&mut self, id: CollectionId, is_visible: bool) {
        if let Some(c) = self.find_mut(id) {
            set(&mut c.flags, BONE_COLLECTION_VISIBLE, is_visible);
        }
        self.descendants_update(id, true);
    }

    /// `ANIM_armature_bonecoll_show_all` and `ANIM_armature_bonecoll_hide_all`.
    pub fn set_all_visible(&mut self, is_visible: bool) {
        for id in self.array.clone() {
            self.set_visible(id, is_visible);
        }
    }

    /// `ANIM_armature_bonecoll_solo_set`: while one is solo, only solo ones are shown.
    pub fn set_solo(&mut self, id: CollectionId, is_solo: bool) {
        if let Some(c) = self.find_mut(id) {
            set(&mut c.flags, BONE_COLLECTION_SOLO, is_solo);
        }
        self.refresh_solo_active();
    }

    /// `ANIM_armature_refresh_solo_active`.
    pub fn refresh_solo_active(&mut self) {
        let any = self.iter().any(|(_, c)| c.is_solo());
        self.solo_active = any;
    }

    /// `ANIM_armature_bonecoll_is_visible_effectively`.
    #[must_use]
    pub fn is_visible_effectively(&self, id: CollectionId) -> bool {
        self.find(id).is_some_and(|c| if self.solo_active { c.is_solo() } else { c.is_visible_with_ancestors() })
    }

    /// `any_bone_collection_visible`: whether a bone in these collections is shown
    /// (`ANIM_bone_in_visible_collection`, `ANIM_bonecoll_is_visible_editbone`).
    #[must_use]
    pub fn any_visible(&self, refs: &[CollectionId]) -> bool {
        // Bones in no collection are always shown, unless some are solo.
        (refs.is_empty() && !self.solo_active) || refs.iter().any(|&id| self.is_visible_effectively(id))
    }

    /// `ANIM_armature_bonecoll_show_from_bone` and `_from_ebone`: shows the first collection of a bone
    /// that isn't shown.
    pub fn show_from(&mut self, refs: &[CollectionId]) {
        if !self.any_visible(refs)
            && let Some(c) = refs.first().and_then(|&id| self.find_mut(id))
        {
            c.flags |= BONE_COLLECTION_VISIBLE;
        }
    }

    // Bones.

    /// `Bone.runtime.collections`.
    #[must_use]
    pub fn of_bone(&self, bone: usize) -> &[CollectionId] {
        self.refs.get(bone).map_or(&[], Vec::as_slice)
    }

    /// `add_reference`.
    fn add_reference(&mut self, bone: usize, id: CollectionId) {
        if self.refs.len() <= bone {
            self.refs.resize(bone + 1, Vec::new());
        }
        if let Some(r) = self.refs.get_mut(bone) {
            r.push(id);
        }
    }

    /// `ANIM_armature_bonecoll_assign`: false when the bone was in it.
    pub fn assign(&mut self, id: CollectionId, bone: usize) -> bool {
        match self.find_mut(id) {
            Some(c) if !c.bones.contains(&bone) => c.bones.push(bone),
            _ => return false,
        }
        self.add_reference(bone, id);
        true
    }

    /// `ANIM_armature_bonecoll_assign_and_move`: into this one alone.
    pub fn assign_and_move(&mut self, id: CollectionId, bone: usize) -> bool {
        self.unassign_all(bone);
        self.assign(id, bone)
    }

    /// `ANIM_armature_bonecoll_unassign`: false when the bone wasn't in it.
    pub fn unassign(&mut self, id: CollectionId, bone: usize) -> bool {
        let found = self.find_mut(id).is_some_and(|c| remove_first(&mut c.bones, &bone));
        if let Some(r) = self.refs.get_mut(bone) {
            remove_first(r, &id);
        }
        found
    }

    /// `ANIM_armature_bonecoll_unassign_all`.
    pub fn unassign_all(&mut self, bone: usize) {
        for id in self.of_bone(bone).to_vec() {
            self.unassign(id, bone);
        }
    }

    /// `ANIM_armature_bonecoll_reconstruct`: the members of all collections from the collections of
    /// the bones, which are given in the armature's order.
    pub fn reconstruct(&mut self, of_bones: Vec<Vec<CollectionId>>) {
        for c in self.all.iter_mut().flatten() {
            c.bones.clear();
        }
        for (bone, refs) in of_bones.iter().enumerate() {
            for &id in refs {
                if let Some(c) = self.find_mut(id) {
                    c.bones.push(bone);
                }
            }
        }
        self.refs = of_bones;
    }

    /// `bonecolls_copy_expanded_flag`: which ones are open in the interface, after an undo step.
    pub fn copy_expanded_flag(&mut self, source: &BoneCollections) {
        for (i, id) in self.array.clone().into_iter().enumerate() {
            let Some(c) = self.find_mut(id) else { continue };
            let old = source.at_index(i).filter(|o| o.name == c.name);
            let old = old.or_else(|| source.find(source.find_by_name(&c.name)?));
            if let Some(old) = old {
                c.set_expanded(old.is_expanded());
            }
        }
    }
}

fn remove_first<T: PartialEq>(list: &mut Vec<T>, what: &T) -> bool {
    list.iter().position(|x| x == what).map(|i| list.remove(i)).is_some()
}

/// `ANIM_armature_bonecoll_assign_editbone`: puts a collection on an edit bone's list; false when it
/// is there.
pub fn assign_editbone(refs: &mut Vec<CollectionId>, id: CollectionId) -> bool {
    let new = !refs.contains(&id);
    if new {
        refs.push(id);
    }
    new
}

/// `ANIM_armature_bonecoll_unassign_editbone`.
pub fn unassign_editbone(refs: &mut Vec<CollectionId>, id: CollectionId) -> bool {
    remove_first(refs, &id)
}
