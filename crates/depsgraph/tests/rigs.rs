// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Constraints, chains, parents, drivers and bendy bones evaluated through the dependency graph, against
//! the values of the original (`tests/data/v503_{constraints,chains,bones}`, made by
//! `tools/rig_reference.py`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use blenkernel::bmain::Main;
use blenlib::Float4x4;
use depsgraph::mesh_data_update::EvaluatedMesh;
use depsgraph::parts::Parts;
use depsgraph::rig::EvalPose;
use depsgraph::{Depsgraph, EvalMode};
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::Read;
use std::path::PathBuf;

const UNSETTLED: &str = "unsettled in the original itself";

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/data").join(name)
}

fn floats(s: &str) -> Vec<f32> {
    let nibble = |c: u8| (c as char).to_digit(16).unwrap() as u8;
    let bytes: Vec<u8> = s.as_bytes().chunks(2).map(|c| nibble(c[0]) << 4 | nibble(c[1])).collect();
    bytes.chunks(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect()
}

fn rows(m: &Float4x4) -> Vec<f32> {
    m.0.iter().flat_map(|c| [c[0], c[1], c[2]]).collect()
}

#[derive(Default)]
struct Count {
    differ: usize,
    compared: usize,
    first: String,
}

/// Numbers in threes: one differs when it is off by more than 1e-5 of the length of its three, or of 1
/// for places. The same rule as in `blenkernel/tests/rigs.rs`.
fn compare(count: &mut Count, what: &str, got: &[f32], want: &[f32]) {
    assert_eq!(got.len(), want.len(), "{what}");
    for (t, (a, b)) in got.chunks(3).zip(want.chunks(3)).enumerate() {
        let len = b.iter().map(|x| x * x).sum::<f32>().sqrt();
        let size = if t % 4 == 3 { len.max(1.0) } else { len };
        for (a, b) in a.iter().zip(b) {
            count.compared += 1;
            if a.to_bits() == b.to_bits() || a.is_nan() && b.is_nan() {
                continue;
            }
            let off = (a - b).abs() / size;
            if off.is_nan() || off > 1e-5 {
                count.differ += 1;
                if count.first.is_empty() {
                    count.first = format!("{what} [{t}]: {a} instead of {b}");
                }
            }
        }
    }
}

/// Evaluates a file at the frames of its reference; how many numbers differ, without those that the
/// original itself doesn't settle.
fn run(mode: &str, threads: usize) -> usize {
    let gz = std::fs::read(data(&format!("v503_{mode}.json.gz"))).unwrap();
    let mut text = String::new();
    flate2::read::GzDecoder::new(gz.as_slice()).read_to_string(&mut text).unwrap();
    let json: Value = serde_json::from_str(&text).unwrap();
    let frames: Vec<f32> = json["frames"].as_array().unwrap().iter().map(|f| f.as_f64().unwrap() as f32).collect();
    let values: BTreeMap<&String, Vec<f32>> =
        json["values"].as_object().unwrap().iter().map(|(k, v)| (k, floats(v.as_str().unwrap()))).collect();
    let is_unsettled = |key: &str, f: usize| {
        json["unsettled"][key].as_array().is_some_and(|at| at.iter().any(|a| a.as_u64() == Some(f as u64)))
    };

    let mut main = Main::open(&data(&format!("v503_{mode}.blend"))).unwrap();
    let scene = main.curscene.unwrap();
    let layer = blenkernel::layer::view_layers(&main, scene).next().unwrap().0;
    let mut graph = Depsgraph::new(&main, scene, layer, EvalMode::Viewport, Parts::default());
    graph.is_active = true;
    graph.tag_on_visible_update(true);
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
    let mut counts: BTreeMap<String, Count> = BTreeMap::new();
    // Meshes at a frame that aren't compared.
    let mut waiting = 0;
    for (f, &frame) in frames.iter().enumerate() {
        main.scene_frame_set(scene, frame);
        pool.install(|| graph.update_for_newframe(&mut main));
        for (key, want) in &values {
            let length = want.len() / frames.len();
            let want = &want[f * length..(f + 1) * length];
            let mut parts = key.split('|');
            let (name, bone, part) = (parts.next().unwrap(), parts.next(), parts.next());
            let id = main.find_name(&format!("OB{name}")).unwrap_or_else(|| panic!("no {name}"));
            if bone == Some("vertices") {
                let e = graph.evaluated(id).unwrap_or_else(|| panic!("{name} isn't in the graph"));
                let mesh = EvaluatedMesh::of(e.object.data_eval.as_ref()).unwrap_or_else(|| panic!("no mesh: {name}"));
                // **Waits for** the Armature modifier in the crate `modifiers`.
                if mesh.not_ported == ["Armature"] {
                    waiting += 1;
                    continue;
                }
                assert!(mesh.not_ported.is_empty(), "{name}: {:?}", mesh.not_ported);
                let got = mesh.mesh_data().positions.concat();
                compare(counts.entry("vertices".to_owned()).or_default(), &format!("{key} at {frame}"), &got, want);
                continue;
            }
            // Objects that aren't in the view layer aren't in the graph.
            let Some(e) = graph.evaluated(id) else { panic!("{name} isn't in the graph") };
            let kind = name.split(".o.").next().unwrap().to_owned();
            let kind = if is_unsettled(key, f) { UNSETTLED.to_owned() } else { kind };
            let count = counts.entry(kind).or_default();
            let what = format!("{key} at {frame}");
            let Some(bone) = bone else {
                compare(count, &what, &rows(&e.object.object_to_world), want);
                continue;
            };
            let pose = &EvalPose::of(e.object.data_eval.as_ref()).unwrap_or_else(|| panic!("no pose: {what}")).pose;
            let c = pose.at(pose.armature.find(bone).unwrap());
            if part.is_none() {
                compare(count, &what, &rows(&c.pose_mat), want);
                continue;
            }
            let cache = c.bbone.as_ref().unwrap_or_else(|| panic!("no segments: {what}"));
            let got: Vec<f32> = cache.pose_mats.iter().chain(&cache.rest_mats).flat_map(rows).collect();
            compare(count, &what, &got, want);
        }
    }
    let total = |of: fn(&Count) -> usize| counts.values().map(of).sum::<usize>();
    println!("{mode}: {waiting} meshes wait for the Armature modifier");
    println!("{mode} on {threads} threads: {} of {} numbers differ", total(|c| c.differ), total(|c| c.compared));
    for (kind, c) in counts.iter().filter(|(_, c)| c.differ > 0) {
        println!("  {kind}: {} of {}, first {}", c.differ, c.compared, c.first);
    }
    counts.iter().filter(|(k, _)| *k != UNSETTLED).map(|(_, c)| c.differ).sum()
}

#[test]
fn constraints_through_the_graph_are_blenders() {
    assert_eq!(run("constraints", 1) + run("constraints", 8), 0);
}

#[test]
fn chains_parents_and_drivers_through_the_graph_are_blenders() {
    assert_eq!(run("chains", 1) + run("chains", 8), 0);
}

#[test]
fn bones_through_the_graph_are_blenders() {
    assert_eq!(run("bones", 1) + run("bones", 8), 0);
}
