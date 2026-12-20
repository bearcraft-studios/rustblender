// SPDX-FileCopyrightText: 2025 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_500.cc (v5.3.1):
// `version_system_idprops_generate`, `_nodes_generate`, `_children_bones_generate`.

//! Since 5.0 the properties scripts register (Cycles' settings among them) are kept apart from the
//! user's custom ones. Older files have them together: the original copies all of them, so do we.

use super::common::{bones, pose_channels};
use super::idprop;
use super::nodes::all_trees;
use super::strips::each_strip;
use crate::bmain::Main;
use core::mem::offset_of;
use dna::{Bone, BoneCollection, ID, Strip, ViewLayer, bNode, bPoseChannel};

/// `idprops_process`: the custom properties at byte `from` of a block copied to the pointer at
/// byte `to`, when there are none yet.
fn copy(main: &mut Main<'_>, block: usize, from: usize, to: usize) {
    if main.resolve(block, main.pointer_at(block, to)).is_some() {
        return;
    }
    if let Some(p) = main.resolve(block, main.pointer_at(block, from)) {
        let c = idprop::copy(main, p, block);
        let ptr = main.address(c);
        main.set_pointer(block, to, ptr);
    }
}

/// What runs before every other step.
pub(super) fn generate(main: &mut Main<'_>) {
    if !main.version_file_atleast(500, 27) {
        for id in main.all_ids() {
            copy(main, id, offset_of!(ID, properties), offset_of!(ID, system_properties));
        }
        for sc in main.ids(*b"SC") {
            let layers = main.get::<dna::Scene>(sc, 0).map(|s| main.list(sc, s.view_layers.first_));
            for l in layers.unwrap_or_default() {
                copy(main, l, offset_of!(ViewLayer, id_properties), offset_of!(ViewLayer, system_properties));
            }
        }
        each_strip(main, |main, _, s, _| {
            copy(main, s, offset_of!(Strip, prop), offset_of!(Strip, system_properties));
        });
        for ob in main.ids(*b"OB") {
            for p in pose_channels(main, ob) {
                copy(main, p, offset_of!(bPoseChannel, prop), offset_of!(bPoseChannel, system_properties));
            }
        }
        for ar in main.ids(*b"AR") {
            let collections = main.get::<dna::bArmature>(ar, 0).map(|a| main.list(ar, a.collections_legacy.first_));
            for c in collections.unwrap_or_default() {
                copy(main, c, offset_of!(BoneCollection, prop), offset_of!(BoneCollection, system_properties));
            }
        }
    }
    if !main.version_file_atleast(500, 70) {
        for tree in all_trees(main) {
            for node in tree.nodes(main) {
                copy(main, node, offset_of!(bNode, prop), offset_of!(bNode, system_properties));
            }
        }
    }
    if !main.version_file_atleast(500, 110) {
        // All bones at once: those below the root ones were missed at first (5.0.27) and done here.
        for ar in main.ids(*b"AR") {
            let roots = main.get::<dna::bArmature>(ar, 0).map(|a| main.list(ar, a.bonebase.first_)).unwrap_or_default();
            for b in bones(main, ar) {
                if !roots.contains(&b) || !main.version_file_atleast(500, 27) {
                    copy(main, b, offset_of!(Bone, prop), offset_of!(Bone, system_properties));
                }
            }
        }
    }
}
