// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The cases of `crates/modifiers/tests/cases` with an Armature modifier, against Blender 5.3.1's: the rig is
//! posed by the dependency graph, from the file saved beside the reference.

// `clippy.toml` lets tests unwrap and index; these are their helpers.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

#[path = "../../modifiers/tests/cases/mod.rs"]
mod cases;

use blenkernel::bmain::Main;
use depsgraph::parts::Parts;
use depsgraph::rig::EvalPose;
use depsgraph::{Depsgraph, EvalMode};
use modifiers::PosedArmature;
use std::path::Path;

/// The rig object of the file, as the graph evaluates it.
fn pose_rig(path: &str, name: &str) -> PosedArmature {
    let mut main = Main::open(Path::new(path)).unwrap_or_else(|e| panic!("{path}: {e:?}"));
    let scene = main.curscene.unwrap_or_else(|| panic!("no scene in {path}"));
    let layer = blenkernel::layer::view_layers(&main, scene).next().unwrap().0;
    let mut graph = Depsgraph::new(&main, scene, layer, EvalMode::Viewport, Parts::default());
    graph.is_active = true;
    graph.tag_on_visible_update(true);
    main.scene_frame_set(scene, 5.0);
    graph.update_for_newframe(&mut main);
    let id = main.find_name(&format!("OB{name}")).unwrap_or_else(|| panic!("no {name} in {path}"));
    let e = graph.evaluated(id).unwrap_or_else(|| panic!("{name} isn't in the graph"));
    let pose = EvalPose::of(e.object.data_eval.as_ref()).unwrap_or_else(|| panic!("{name} has no pose"));
    PosedArmature { armature: pose.pose.armature.clone(), pose: pose.pose.view() }
}

#[test]
fn armature_modifiers_as_blender() {
    cases::modifiers_as_blender(Some(&pose_rig));
}
