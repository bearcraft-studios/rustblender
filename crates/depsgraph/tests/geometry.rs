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
use dna::Ptr;
use modifiers::dna_modifier_types::eModifierType_CorrectiveSmooth;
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
                assert!(mesh.not_ported.is_empty(), "{name}: {:?}", mesh.not_ported);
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

/// The points a modifier has in the original object: a bound Corrective Smooth's or Laplacian Deform's.
fn stored_bind(main: &Main, object: &str) -> (Ptr, Vec<[f32; 3]>) {
    let ob = &main.id(main.find_name(object).unwrap()).unwrap().data;
    let (at, md) = ob.list::<dna::ModifierData>(ob.own::<dna::Object>().unwrap().modifiers).nth(1).unwrap();
    let (ptr, num) = if md.r#type == eModifierType_CorrectiveSmooth {
        let md = ob.one::<dna::CorrectiveSmoothModifierData>(at).unwrap();
        (md.bind_coords, md.bind_coords_num.cast_signed())
    } else {
        let md = ob.one::<dna::LaplacianDeformModifierData>(at).unwrap();
        (md.vertexco, md.verts_num)
    };
    (at, ob.array::<[f32; 3]>(ptr, num).to_vec())
}

fn assert_near(ours: &[[f32; 3]], theirs: &[[f32; 3]]) {
    assert_eq!(ours.len(), theirs.len());
    for (a, b) in ours.as_flattened().iter().zip(theirs.as_flattened()) {
        assert!((a - b).abs() < 1e-6, "{a} instead of {b}");
    }
}

/// Without what the file has bound, a bind at its first frame makes the points Blender's operators left there. Corrective
/// Smooth's go to the original modifier, once, and only from the active graph.
#[test]
fn a_fresh_bind_is_blenders() {
    let mut main = open();
    let scene = main.curscene.unwrap();
    let (smooth, blenders) = stored_bind(&main, "OBBoundSmooth");
    assert_eq!(blenders.len(), 18);
    let (laplacian, blenders_laplacian) = stored_bind(&main, "OBBoundLaplacian");
    assert_eq!(blenders_laplacian.len(), 18);
    let id = main.find_name("OBBoundSmooth").unwrap();
    main.edit(id, |data| {
        data.modify::<dna::CorrectiveSmoothModifierData>(smooth, |md| {
            md.bind_coords = Ptr::NULL;
            md.bind_coords_num = u32::MAX;
        })
    });
    main.edit(main.find_name("OBBoundLaplacian").unwrap(), |data| {
        data.modify::<dna::LaplacianDeformModifierData>(laplacian, |md| {
            md.vertexco = Ptr::NULL;
            md.verts_num = 0;
        })
    });
    let evaluated = |graph: &Depsgraph, main: &Main, name: &str| {
        let e = graph.evaluated(main.find_name(name).unwrap()).unwrap();
        Arc::clone(e.object.data_eval.as_ref().unwrap())
    };

    main.scene_frame_set(scene, 1.0);
    let mut inactive = graph_of(&main);
    inactive.is_active = false;
    inactive.update_for_newframe(&mut main);
    let mesh = evaluated(&inactive, &main, "OBBoundSmooth");
    let mesh = EvaluatedMesh::of(Some(&mesh)).unwrap();
    assert_eq!(mesh.errors.first().map(|e| &*e.1), Some("Bind data required"));
    assert!(mesh.bound.is_empty() && stored_bind(&main, "OBBoundSmooth").1.is_empty());

    let mut graph = graph_of(&main);
    graph.update_for_newframe(&mut main);
    assert_near(&stored_bind(&main, "OBBoundSmooth").1, &blenders);
    let mesh = evaluated(&graph, &main, "OBBoundLaplacian");
    let bound = &EvaluatedMesh::of(Some(&mesh)).unwrap().bound;
    assert_near(&bound.first().unwrap().1, &blenders_laplacian);
    // The next frame keeps to it.
    main.scene_frame_set(scene, 7.0);
    graph.update_for_newframe(&mut main);
    for name in ["OBBoundSmooth", "OBBoundLaplacian"] {
        let mesh = evaluated(&graph, &main, name);
        let mesh = EvaluatedMesh::of(Some(&mesh)).unwrap();
        assert!(mesh.bound.is_empty() && mesh.errors.is_empty(), "{name}: {:?}", mesh.errors);
    }
    assert_near(&stored_bind(&main, "OBBoundSmooth").1, &blenders);
}
