// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Meshes of objects with modifiers, evaluated by the graph, against Blender 5.3.1's
//! (`tests/data/v503_geometry.*`, from `tools/depsgraph_geometry_reference.py`): elements in order, positions,
//! every attribute, the vertex groups, and the matrices. `GEOMETRY_SHOW=n` prints the first `n` differences.

// `clippy.toml` lets tests unwrap and index; these are their helpers.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

#[path = "../../bmesh/tests/common/mod.rs"]
mod common;

use blenkernel::bmain::Main;
use common::{Diff, Report, compare_mesh, fixture};
use depsgraph::mesh_data_update::EvaluatedMesh;
use depsgraph::parts::Parts;
use depsgraph::{Depsgraph, EvalMode};
use std::path::PathBuf;
use std::sync::Arc;

fn graph_of(main: &Main) -> Depsgraph {
    let scene = main.curscene.unwrap();
    let layer = blenkernel::layer::view_layers(main, scene).next().unwrap().0;
    let mut graph = Depsgraph::new(main, scene, layer, EvalMode::Viewport, Parts::default());
    graph.is_active = true;
    graph.tag_on_visible_update(true);
    graph
}

fn open() -> Main {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/data/v503_geometry.blend");
    Main::open(&path).unwrap()
}

fn run(threads: usize) -> usize {
    let doc = fixture("GEOMETRY_REFERENCE", "v503_geometry.json.gz");
    let mut main = open();
    let mut graph = graph_of(&main);
    let scene = main.curscene.unwrap();
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
    let mut report = Report::new("GEOMETRY_SHOW");
    for (f, frame) in doc["frames"].as_array().unwrap().iter().enumerate() {
        main.scene_frame_set(scene, frame.as_f64().unwrap() as f32);
        pool.install(|| graph.update_for_newframe(&mut main));
        for (name, rows) in doc["objects"].as_object().unwrap() {
            let e = graph.evaluated(main.find_name(&format!("OB{name}")).unwrap()).unwrap();
            let row = &rows[f];
            let mut d = Diff::default();
            let want: Vec<f32> = row["world"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect();
            d.floats("world", &e.object.object_to_world.0.concat(), &want);
            if !row["mesh"].is_null() {
                let mesh = EvaluatedMesh::of(e.object.data_eval.as_ref()).unwrap();
                // **Waits for** the Armature modifier: named, and nothing else is.
                let missing: &[&str] = if name == "Skinned" { &["Armature"] } else { &[] };
                assert_eq!(mesh.not_ported, missing, "{name}");
                assert!(mesh.errors.is_empty(), "{name}: {:?}", mesh.errors);
                compare_mesh(&mut d, &mesh.mesh_data(), &row["mesh"]);
            }
            report.add(name, &format!("frame {frame}"), &serde_json::Value::Null, Ok(Some(d)));
        }
    }
    report.finish()
}

#[test]
fn modifiers_through_the_graph_are_blenders() {
    assert_eq!(run(1), 0, "differences on one thread");
    assert_eq!(run(8), 0, "differences on eight threads");
}

/// A mesh that nothing works on is the original's, not a copy; and one that did change stays as it is while
/// nothing it depends on does.
#[test]
fn unchanged_meshes_are_shared() {
    let mut main = open();
    let mut graph = graph_of(&main);
    let scene = main.curscene.unwrap();
    main.scene_frame_set(scene, 1.0);
    graph.update_for_newframe(&mut main);
    let find = |main: &Main, name: &str| main.find_name(name).unwrap();
    for name in ["Plain", "Hidden"] {
        let e = graph.evaluated(find(&main, &format!("OB{name}"))).unwrap();
        let mesh = EvaluatedMesh::of(e.object.data_eval.as_ref()).unwrap();
        assert!(mesh.changed().is_none(), "{name} was copied");
        let original = main.id(find(&main, &format!("ME{name}"))).unwrap();
        assert!(mesh.original.data.is_shared_with(&original.data), "{name} isn't the original's");
    }
    let subsurf = |main: &Main, graph: &Depsgraph| {
        let e = graph.evaluated(find(main, "OBSubsurf")).unwrap();
        Arc::clone(EvaluatedMesh::of(e.object.data_eval.as_ref()).unwrap().changed().unwrap())
    };
    let before = subsurf(&main, &graph);
    main.scene_frame_set(scene, 7.0);
    graph.update_for_newframe(&mut main);
    assert!(Arc::ptr_eq(&before, &subsurf(&main, &graph)), "a mesh that isn't animated was made again");
}
