// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The material of each slot of an evaluated object (`BKE_object_material_get_eval`): its own where it
//! overrides a slot with a material, else its evaluated data's. Legacy curves, surfaces, metaballs and
//! volumes keep their materials in their data as meshes do, and a Boolean in Transfer mode brings its
//! operand's materials. The file and the names are from `tools/depsgraph_picture_reference.py` (what Blender's
//! `Object.material_slots` of the evaluated objects say).

#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use blenloader::BlendFile;
use depsgraph::EvalMode;
use depsgraph::display::EvaluatedScene;
use std::path::PathBuf;
use std::sync::Arc;

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/data").join(name)
}

#[test]
fn slots_hold_the_materials_blender_gives_them() {
    let expected: serde_json::Value =
        serde_json::from_slice(&std::fs::read(data("v503_graph_slots.json")).unwrap()).unwrap();
    let file = Arc::new(BlendFile::open(data("v503_graph_slots.blend")).unwrap());
    let evaluated = EvaluatedScene::new(&file, EvalMode::Viewport).unwrap().unwrap();
    let scene = evaluated.display_scene(&file);
    let raw = blenkernel::DisplayScene::read(&file);
    let names = |blocks: &[Option<u32>]| -> Vec<Option<String>> {
        blocks.iter().map(|b| b.and_then(|b| file.block(b)).map(|b| b.id_name().to_string())).collect()
    };
    let (mut checked, mut off, mut file_only_off) = (0, Vec::new(), 0);
    for (name, want) in expected.as_object().unwrap() {
        let want: Vec<Option<String>> =
            want.as_array().unwrap().iter().map(|m| m.as_str().map(str::to_owned)).collect();
        let got = scene.objects.iter().find(|o| &o.name == name).map(|o| names(&o.material_blocks));
        // An object with no slots is drawn with the one empty slot every object has.
        let want_slots = if want.is_empty() { vec![None] } else { want.clone() };
        checked += 1;
        if got.as_ref() != Some(&want_slots) {
            off.push(format!("{name}: {got:?}, Blender {want:?}"));
        }
        // What the file alone says (no modifiers): the same for every object but a Boolean that transfers.
        let file_only = raw.objects.iter().find(|o| &o.name == name).map(|o| names(&o.material_blocks));
        if file_only.as_ref() != Some(&want_slots) {
            file_only_off += 1;
            eprintln!("  {name}: the file alone says {file_only:?}");
        }
    }
    eprintln!("slots: {} of {checked} objects differ from Blender's; the file alone: {file_only_off}", off.len());
    assert!(off.is_empty(), "slots that differ from Blender's:\n{}", off.join("\n"));
    // The objects of the three data types that had no slots here before are in the file.
    for name in ["CurveTwo", "Surface", "Meta", "Volume"] {
        let o = scene.objects.iter().find(|o| o.name == name).unwrap();
        assert!(o.material_blocks.iter().any(Option::is_some), "{name} has a material");
    }
    // Only two need the evaluated data: the Boolean's transferred materials, and an object's override that
    // holds no material (the data's shows through).
    assert_eq!(file_only_off, 2, "what the evaluated data decides");
}
