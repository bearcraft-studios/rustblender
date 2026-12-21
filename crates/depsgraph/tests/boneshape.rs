// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! A bone drawn as an object's shape that follows another bone (`custom_tx`): the shape is placed by the
//! pose the graph evaluated for that other bone, not the one saved in the file. The rig and the matrices
//! are from `tools/depsgraph_picture_reference.py`: the poses are Blender 5.3.1's, the shape's matrix is
//! `draw_bone_update_disp_matrix_custom_shape` of overlay_armature.cc written out in Python.

#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use blenloader::BlendFile;
use depsgraph::EvalMode;
use depsgraph::display::EvaluatedScene;
use draw::engines::overlay::overlay_bone::ArmatureData;
use std::path::PathBuf;
use std::sync::Arc;

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/data").join(name)
}

/// A matrix as Blender's Python lists it (rows) in the order the kernel keeps it (`m[col][row]`).
fn matrix(v: &serde_json::Value) -> [[f32; 4]; 4] {
    let mut m = [[0.0_f32; 4]; 4];
    for (row, r) in v.as_array().unwrap().iter().enumerate() {
        for (col, x) in r.as_array().unwrap().iter().enumerate() {
            m[col][row] = x.as_f64().unwrap() as f32;
        }
    }
    m
}

fn differing(a: &[[f32; 4]; 4], b: &[[f32; 4]; 4]) -> usize {
    a.iter().flatten().zip(b.iter().flatten()).filter(|(x, y)| (**x - **y).abs() > 1e-4).count()
}

#[test]
fn a_bone_shape_follows_the_evaluated_pose_of_its_transform_bone() {
    let expected: serde_json::Value =
        serde_json::from_slice(&std::fs::read(data("v503_graph_boneshape.json")).unwrap()).unwrap();
    let file = Arc::new(BlendFile::open(data("v503_graph_boneshape.blend")).unwrap());
    let mut evaluated = EvaluatedScene::new(&file, EvalMode::Viewport).unwrap().unwrap();
    let (mut checked, mut off, mut unposed_off) = (0, 0, 0);
    for frame in [1_u16, 12, 24] {
        evaluated.frame_set(f32::from(frame));
        let scene = evaluated.display_scene(&file);
        let rig = scene.objects.iter().find(|o| o.name == "Rig").unwrap();
        let ob = file.block(rig.object).unwrap().first().unwrap();
        let arm = file.block(rig.data.unwrap()).unwrap().first().unwrap();
        let want = &expected[frame.to_string()];
        let shape_of = |data: &ArmatureData| {
            let b = data.bones.iter().find(|b| b.name == "B").unwrap();
            b.pose.as_ref().unwrap().custom.as_ref().unwrap().mat.0
        };
        let posed = ArmatureData::read(&file, &ob, &arm, false, rig.pose.as_deref());
        let unposed = ArmatureData::read(&file, &ob, &arm, false, None);
        let shape = matrix(&want["shape_matrix"]);
        off += differing(&shape_of(&posed), &shape);
        unposed_off += differing(&shape_of(&unposed), &shape);
        checked += 16;
        // The poses themselves, bone by bone.
        for bone in ["A", "B", "C"] {
            let poses = rig.pose.as_ref().unwrap();
            let names: Vec<_> = poses.iter().map(|p| p.name.clone()).collect();
            let p = poses.iter().find(|p| p.name == bone).unwrap_or_else(|| panic!("no pose of {bone} in {names:?}"));
            off += differing(&p.pose_mat.0, &matrix(&want["pose_mat"][bone]));
            checked += 16;
        }
    }
    eprintln!("bone shapes and poses: {off} of {checked} numbers differ; saved pose alone: {unposed_off} of 48");
    assert_eq!(off, 0, "the shape of B and the poses of A, B and C at three frames");
    assert!(unposed_off > 0, "the saved pose would have passed too: the scene proves nothing");
}
