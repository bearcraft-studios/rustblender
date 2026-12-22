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
use blenkernel::object_runtime::EvalData;
use common::{Diff, Report, compare_mesh, fixture};
use depsgraph::mesh_data_update::EvaluatedMesh;
use depsgraph::parts::{EvalContext, Geometry, OriginalGeometry, Parts};
use depsgraph::{Depsgraph, EvalId, EvalMode};
use dna::Ptr;
use modifiers::dna_modifier_types::{MOD_SDEF_BIND, MOD_SDEF_MODE_NGONS, eModifierType_CorrectiveSmooth};
use modifiers::modifier::Bound;
use std::path::PathBuf;
use std::sync::Arc;

fn graph_of(main: &Main) -> Depsgraph {
    graph_with(main, Parts::default())
}

fn graph_with(main: &Main, parts: Parts) -> Depsgraph {
    let scene = main.curscene.unwrap();
    let layer = blenkernel::layer::view_layers(main, scene).next().unwrap().0;
    let mut graph = Depsgraph::new(main, scene, layer, EvalMode::Viewport, parts);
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

/// What the Surface Deform modifier of `BoundSurface` has in the original object: its address, the counts with the
/// modes and corners of the places, the matrix with the distances, influences and weights, and how many blocks the
/// object has.
fn stored_surface(main: &Main) -> (Ptr, Vec<i32>, Vec<f32>, usize) {
    let ob = &main.id(main.find_name("OBBoundSurface").unwrap()).unwrap().data;
    let (at, _) = ob.list::<dna::ModifierData>(ob.own::<dna::Object>().unwrap().modifiers).nth(1).unwrap();
    let md = ob.one::<dna::SurfaceDeformModifierData>(at).unwrap();
    let counts = [md.mesh_verts_num, md.bind_verts_num, md.target_verts_num, md.target_polys_num];
    let mut whole = counts.map(u32::cast_signed).to_vec();
    let mut numbers = md.mat.as_flattened().to_vec();
    for v in ob.structs::<dna::SDefVert>(md.verts, md.bind_verts_num.cast_signed()) {
        whole.extend([v.vertex_idx.cast_signed(), v.binds_num.cast_signed()]);
        for b in ob.structs::<dna::SDefBind>(v.binds, v.binds_num.cast_signed()) {
            let corners = b.verts_num.cast_signed();
            whole.extend([b.mode, corners]);
            whole.extend(ob.array::<i32>(b.vert_inds, corners));
            numbers.extend([b.normal_dist, b.influence]);
            numbers.extend(ob.array::<f32>(b.vert_weights, if b.mode == MOD_SDEF_MODE_NGONS { corners } else { 3 }));
        }
    }
    (at, whole, numbers, ob.blocks().len())
}

/// The bind Blender's operator left in the file goes when the bind flag does, and comes back with it: the same one,
/// in the original object. Only the active graph does either.
#[test]
fn a_surface_deform_bind_goes_to_the_original() {
    let mut main = open();
    let scene = main.curscene.unwrap();
    let id = main.find_name("OBBoundSurface").unwrap();
    let (at, whole, numbers, blocks) = stored_surface(&main);
    assert!(numbers.len() > 100, "the file has a bind");
    let set_flag = |main: &mut Main, is_on: bool| {
        main.edit(id, |data| {
            data.modify::<dna::SurfaceDeformModifierData>(at, |md| {
                md.flags = if is_on { md.flags | MOD_SDEF_BIND } else { md.flags & !MOD_SDEF_BIND };
            })
        });
    };
    let evaluate = |main: &mut Main, frame: f32, is_active: bool| {
        main.scene_frame_set(scene, frame);
        let mut graph = graph_of(main);
        graph.is_active = is_active;
        graph.update_for_newframe(main);
        let e = graph.evaluated(id).unwrap();
        let mesh = EvaluatedMesh::of(e.object.data_eval.as_ref()).unwrap();
        (mesh.bound.len(), mesh.errors.iter().map(|e| e.1.to_string()).collect::<Vec<_>>())
    };
    assert_eq!(evaluate(&mut main, 7.0, true), (0, vec![]), "it is bound already");

    set_flag(&mut main, false);
    let error = "Attempt to bind from inactive dependency graph".to_owned();
    assert_eq!(evaluate(&mut main, 1.0, false), (0, vec![error]));
    assert_eq!(stored_surface(&main).3, blocks);
    assert_eq!(evaluate(&mut main, 1.0, true), (1, vec![]));
    let (_, _, matrix, left) = stored_surface(&main);
    assert_eq!(matrix.len(), 16, "the bind is still there");
    assert!(left < blocks / 2, "{left} of {blocks} blocks are left");

    set_flag(&mut main, true);
    let error = "Attempt to unbind from inactive dependency graph".to_owned();
    assert_eq!(evaluate(&mut main, 1.0, false), (0, vec![error]));
    assert_eq!(evaluate(&mut main, 1.0, true), (1, vec![]));
    let (_, new_whole, new_numbers, new_blocks) = stored_surface(&main);
    assert_eq!((new_whole, new_blocks), (whole, blocks));
    assert_eq!(new_numbers.len(), numbers.len());
    for (a, b) in new_numbers.iter().zip(&numbers) {
        assert!((a - b).abs() < 1e-5 * b.abs().max(1.0), "{a} instead of {b}");
    }
    assert_eq!(evaluate(&mut main, 7.0, true), (0, vec![]), "it is bound again");
}

/// What the Mesh Deform modifier of an object has in the original object: whole numbers, then the others.
fn stored_cage(main: &Main, object: &str) -> (Ptr, Vec<i32>, Vec<f32>) {
    let ob = &main.id(main.find_name(object).unwrap()).unwrap().data;
    let (at, _) = ob.list::<dna::ModifierData>(ob.own::<dna::Object>().unwrap().modifiers).nth(1).unwrap();
    let md = ob.one::<dna::MeshDeformModifierData>(at).unwrap();
    let mut whole = vec![md.verts_num, md.cage_verts_num, md.influences_num, md.dyngridsize];
    let mut numbers = md.bindmat.as_flattened().to_vec();
    numbers.extend(md.dyncellmin);
    numbers.push(md.dyncellwidth);
    numbers.extend(ob.array::<f32>(md.bindcagecos, 3 * md.cage_verts_num));
    whole.extend(ob.array::<i32>(md.bindoffsets, md.verts_num + 1));
    whole.extend(ob.array::<i32>(md.dynverts, md.verts_num));
    for cell in ob.structs::<dna::MDefCell>(md.dyngrid, md.dyngridsize.pow(3)) {
        whole.extend([cell.offset, cell.influences_num]);
    }
    for all in [md.bindinfluences, md.dyninfluences] {
        for inf in ob.structs::<dna::MDefInfluence>(all, md.influences_num) {
            whole.push(inf.vertex);
            numbers.push(inf.weight);
        }
    }
    (at, whole, numbers)
}

/// Without what the file has bound, and asked to bind at its first frame, a Mesh Deform modifier gets what Blender's
/// operator left there, in the original object and once. Only the active graph does it.
#[test]
fn a_mesh_deform_bind_goes_to_the_original() {
    for object in ["OBBoundCage", "OBBoundCageGrid"] {
        let mut main = open();
        let scene = main.curscene.unwrap();
        let id = main.find_name(object).unwrap();
        let (at, whole, numbers) = stored_cage(&main, object);
        assert!(numbers.len() > 200, "the file has a bind");
        main.edit(id, |data| {
            data.modify::<dna::MeshDeformModifierData>(at, |md| {
                (md.bindcagecos, md.bindinfluences, md.bindoffsets) = (Ptr::NULL, Ptr::NULL, Ptr::NULL);
                (md.dyngrid, md.dyninfluences, md.dynverts) = (Ptr::NULL, Ptr::NULL, Ptr::NULL);
                (md.verts_num, md.cage_verts_num, md.influences_num) = (0, 0, 0);
                md.bindfunc = Ptr(1);
            })
        });
        let evaluate = |main: &mut Main, frame: f32, is_active: bool| {
            main.scene_frame_set(scene, frame);
            let mut graph = graph_of(main);
            graph.is_active = is_active;
            graph.update_for_newframe(main);
            let e = graph.evaluated(id).unwrap();
            let mesh = EvaluatedMesh::of(e.object.data_eval.as_ref()).unwrap();
            (mesh.bound.len(), mesh.errors.iter().map(|e| e.1.to_string()).collect::<Vec<_>>())
        };
        let error = "Attempt to bind from inactive dependency graph".to_owned();
        assert_eq!(evaluate(&mut main, 1.0, false), (0, vec![error]));
        assert_eq!(stored_cage(&main, object).1[..4], [0, 0, 0, whole[3]]);
        assert_eq!(evaluate(&mut main, 1.0, true), (1, vec![]));
        let (_, new_whole, new_numbers) = stored_cage(&main, object);
        assert_eq!(new_whole, whole, "{object}");
        assert_eq!(new_numbers.len(), numbers.len());
        for (a, b) in new_numbers.iter().zip(&numbers) {
            assert!((a - b).abs() < 1e-5 * b.abs().max(1.0), "{a} instead of {b}");
        }
        assert_eq!(evaluate(&mut main, 7.0, true), (0, vec![]), "it is bound again");
    }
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
    let Some((_, Bound::Points(points))) = bound.first() else { panic!("no points were bound") };
    assert_near(points, &blenders_laplacian);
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

/// Fails when `f` isn't done in two minutes.
fn in_time(f: impl FnOnce() + Send + 'static) {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        f();
        tx.send(()).unwrap();
    });
    assert!(rx.recv_timeout(std::time::Duration::from_secs(120)).is_ok(), "the evaluation hangs, or failed");
}

/// Geometry whose thread takes up other operations while it works, as it does where a modifier is parallel.
struct Interrupted;

impl Geometry for Interrupted {
    fn object_geometry(&self, _: &EvalContext<'_>, _: &EvalId, data: Option<&EvalId>) -> Option<Arc<dyn EvalData>> {
        while rayon::yield_now() == Some(rayon::Yield::Executed) {}
        Some(Arc::new(OriginalGeometry { data: data?.data.clone() }))
    }
}

/// The transform of an object is evaluated beside its geometry: whichever thread comes to it, also the one that
/// is at the geometry.
#[test]
fn geometry_holds_no_lock_while_it_works() {
    in_time(|| {
        let mut main = open();
        for threads in [2, 4] {
            let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
            for _ in 0..200 {
                let mut graph = graph_with(&main, Parts { geometry: Arc::new(Interrupted), ..Parts::default() });
                pool.install(|| graph.update_for_newframe(&mut main));
                assert!(graph.operations.len() > 512, "it is evaluated on one thread");
            }
        }
    });
}

/// The same with the modifiers themselves, two scenes side by side.
#[test]
fn scenes_side_by_side_end() {
    in_time(|| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(16).build().unwrap();
        std::thread::scope(|s| {
            for _ in 0..2 {
                s.spawn(|| {
                    let mut main = open();
                    for _ in 0..300 {
                        let mut graph = graph_of(&main);
                        pool.install(|| graph.update_for_newframe(&mut main));
                    }
                });
            }
        });
    });
}
