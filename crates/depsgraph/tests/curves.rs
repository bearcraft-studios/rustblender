// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The meshes the graph makes of legacy curves and surfaces (`BKE_displist_make_curveTypes`) and of metaball families
//! (`BKE_mball_polygonize`), against Blender 5.3.1's (`tests/data/v503_graph_{curves,metaballs}.json.gz`, from
//! `tools/depsgraph_curves_reference.py` on the pictures' files): elements in order, positions, every attribute, each
//! corner's normal (as the drawing code works them out for curves, as the tessellation summed them for metaballs),
//! and the matrices. `CURVES_SHOW=n` prints the first `n` differences of each object.

// `clippy.toml` lets tests unwrap and index; these are their helpers.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

#[path = "../../bmesh/tests/common/mod.rs"]
mod common;

use blenkernel::dna_enums::OB_HIDE_RENDER;
use blenkernel::mesh_data::{Geometry, mesh_of_geometry};
use blenloader::BlendFile;
use common::{Diff, Report, compare_mesh, fixture, floats, normal_eps};
use depsgraph::EvalMode;
use depsgraph::display::EvaluatedScene;
use depsgraph::mball::EvalMballData;
use depsgraph::rig::EvalCurveData;
use std::path::PathBuf;
use std::sync::Arc;

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/data").join(name)
}

/// Compares every object of `blend` with what Blender's graph made of it; returns how many checks differ.
fn compare(blend: &str, mode: EvalMode) -> usize {
    let doc = fixture("CURVES_REFERENCE", &format!("{blend}.json.gz"));
    let file = Arc::new(BlendFile::open(data(&format!("{blend}.blend"))).unwrap());
    let evaluated = EvaluatedScene::new(&file, mode).unwrap().unwrap();
    let (main, graph) = (&evaluated.main, &evaluated.graph);
    let mut report = Report::new("CURVES_SHOW");
    for (name, row) in doc["objects"].as_object().unwrap() {
        let e = graph.evaluated(main.find_name(&format!("OB{name}")).unwrap()).unwrap();
        let mut d = Diff::default();
        let want: Vec<f32> = row["world"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect();
        // An object hidden from rendering that only lends its curve to another isn't placed by a render's graph
        // (nothing seen depends on its transform); the original's numbers are those of the viewport's graph.
        let hidden = e.data.own::<dna::Object>().is_some_and(|o| o.visibility_flag & OB_HIDE_RENDER != 0);
        if mode == EvalMode::Viewport || !hidden {
            d.floats("world", &e.object.object_to_world.0.concat(), &want);
        }
        let theirs = &row["mesh"];
        // A curve of lines alone is drawn by the overlays only: Blender's wire mesh has no faces.
        let faces = !theirs.is_null() && theirs["fs"].as_array().is_some_and(|f| !f.is_empty());
        let data = e.object.data_eval.as_ref().map(|d| d.as_any());
        let curve = data.and_then(|d| d.downcast_ref::<EvalCurveData>());
        let ball = data.and_then(|d| d.downcast_ref::<EvalMballData>());
        let ours = curve.and_then(|c| c.mesh.as_deref()).or_else(|| ball.and_then(|b| b.mesh.as_deref()));
        let not_ported = curve.map(|c| &c.not_ported).or(ball.map(|b| &b.not_ported));
        assert!(not_ported.is_none_or(Vec::is_empty), "{name}: {not_ported:?}");
        match (ours, faces) {
            (Some(m), true) => {
                let as_bmesh = bmesh::MeshData {
                    positions: m.positions.clone(),
                    edges: m.edges.clone(),
                    face_offsets: m.face_offsets.clone(),
                    corner_verts: m.corner_verts.clone(),
                    corner_edges: m.corner_edges.clone(),
                    attributes: m.attributes.clone(),
                    ..Default::default()
                };
                compare_mesh(&mut d, &as_bmesh, theirs);
                let g = Geometry {
                    positions: &m.positions,
                    edges: &m.edges,
                    face_offsets: &m.face_offsets,
                    corner_verts: &m.corner_verts,
                    corner_edges: &m.corner_edges,
                    attributes: &m.attributes,
                };
                let mesh = mesh_of_geometry(name.clone(), 0, g);
                let normals = match ball {
                    // The original assigns the summed normals to the mesh (`mesh_vert_normals_assign`).
                    Some(b) => m.corner_verts.iter().flat_map(|&v| b.vert_normals[v as usize]).collect(),
                    None => mesh.corner_normals().concat(),
                };
                let (_, vert_eps) = normal_eps(&as_bmesh);
                let eps: Vec<f32> = m.corner_verts.iter().map(|&v| vert_eps[v as usize]).collect();
                d.normals("corner normals", &normals, &floats(&row["n"]), &eps);
            }
            (None, false) => {}
            (ours, _) => {
                d.checks += 1;
                d.wrong.push(format!("a mesh with faces: ours {}, Blender {faces}", ours.is_some()));
            }
        }
        report.add(name, row["type"].as_str().unwrap(), &serde_json::Value::Null, Ok(Some(d)));
    }
    report.finish()
}

#[test]
fn curves_and_surfaces_are_blenders_meshes() {
    assert_eq!(compare("v503_graph_curves", EvalMode::Viewport), 0);
    // Nothing of these has a resolution of its own for rendering: the same meshes.
    assert_eq!(compare("v503_graph_curves", EvalMode::Render), 0);
}

#[test]
fn metaball_families_are_blenders_meshes() {
    assert_eq!(compare("v503_graph_metaballs", EvalMode::Viewport), 0);
}
