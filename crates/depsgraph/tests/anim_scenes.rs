// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Animation, drivers and the NLA through the graph, against the values Blender 5.3.1 gave
//! (`tests/data/v503_animation.*`, from `tools/anim_reference.py`).

// `clippy.toml` lets tests unwrap and index; these are their helpers.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use blenkernel::bmain::Main;
use depsgraph::parts::Parts;
use depsgraph::{Depsgraph, EvalMode};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/data")
}

fn floats(v: &Value) -> Vec<f32> {
    let s = v.as_str().unwrap().as_bytes();
    let nibble = |c: u8| (c as char).to_digit(16).unwrap() as u8;
    let bytes: Vec<u8> = s.chunks(2).map(|c| nibble(c[0]) << 4 | nibble(c[1])).collect();
    bytes.chunks(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect()
}

/// Within 1e-5 of the value, or of a thousandth around zero.
fn close(a: f32, b: f32) -> bool {
    a.to_bits() == b.to_bits() || (a - b).abs() <= 1e-5 * b.abs().max(1e-3)
}

fn run(threads: usize) {
    let text = std::fs::read_to_string(data_dir().join("v503_animation.json")).unwrap();
    let json: Value = serde_json::from_str(&text).unwrap();
    let frames: Vec<f32> = json["frames"].as_array().unwrap().iter().map(|f| f.as_f64().unwrap() as f32).collect();
    let values: Vec<(&str, &str, Vec<f32>)> = json["values"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| {
            let (object, path) = k.split_once('|').unwrap();
            (object, path, floats(v))
        })
        .collect();
    let simple = json["simple"].as_object().unwrap();
    let mut main = Main::open(&data_dir().join("v503_animation.blend")).unwrap();
    let scene = main.curscene.unwrap();
    let layer = blenkernel::layer::view_layers(&main, scene).next().unwrap().0;
    let mut graph = Depsgraph::new(&main, scene, layer, EvalMode::Viewport, Parts::default());
    graph.is_active = true;
    graph.tag_on_visible_update(true);
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();

    // By feature: differing, compared, not the same bits.
    let mut count: BTreeMap<&str, [usize; 3]> = BTreeMap::new();
    let mut differing: BTreeMap<&str, (usize, String)> = BTreeMap::new();
    for (f, &frame) in frames.iter().enumerate() {
        main.scene_frame_set(scene, frame);
        pool.install(|| graph.update_for_newframe(&mut main));
        for (object, path, want) in &values {
            // Those need Python, which is a seam.
            if simple.get(*object).is_some_and(|s| s == &Value::Bool(false)) {
                continue;
            }
            let length = want.len() / frames.len();
            let want = &want[f * length..(f + 1) * length];
            let id = if path.starts_with("key_blocks") {
                main.ids(*b"KE")[0]
            } else {
                main.find_name(&format!("OB{object}")).unwrap()
            };
            let got = graph.value(id, path).unwrap_or_else(|| panic!("{object}: no {path}"));
            assert_eq!(got.len(), length, "{object} {path}");
            let n = count.entry(object.split('.').next().unwrap()).or_default();
            for (i, (a, b)) in got.iter().zip(want).enumerate() {
                n[1] += 1;
                n[2] += usize::from(a.to_bits() != b.to_bits());
                if !close(*a, *b) {
                    n[0] += 1;
                    let first = || (0, format!("{path}[{i}] at {frame}: {a} instead of {b}"));
                    differing.entry(object).or_insert_with(first).0 += 1;
                }
            }
        }
    }
    for (object, (n, first)) in &differing {
        println!("{object}: {n} differ, first {first}");
    }
    for (feature, n) in &count {
        println!("{feature} on {threads} threads: {} of {} values differ ({} not bit for bit)", n[0], n[1], n[2]);
    }
    let python = simple.values().filter(|s| *s == &Value::Bool(false)).count();
    println!("{python} of {} expressions need Python (not compared)", simple.len());
    assert!(graph.missing_callbacks().is_empty(), "not ported: {:?}", graph.missing_callbacks());
    assert!(count.values().map(|n| n[1]).sum::<usize>() > 30_000);
    assert_eq!(count.values().map(|n| n[0]).sum::<usize>(), 0);
}

#[test]
fn scenes_through_the_graph_are_blenders() {
    run(1);
    run(8);
}
