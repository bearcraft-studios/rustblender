// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Whole objects animated as the original animates them: Actions with slots, NLA stacks and
//! drivers (`tests/data/v503_animation.blend` and `.json`, made by `tools/anim_reference.py` in
//! Blender 5.3.1). Prints the number of differing values by feature.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use blenkernel::anim_dna::AnimScene;
use blenloader::BlendFile;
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

#[test]
fn scenes_evaluate_as_the_original() {
    let file = BlendFile::open(data_dir().join("v503_animation.blend")).unwrap();
    let json: Value =
        serde_json::from_str(&std::fs::read_to_string(data_dir().join("v503_animation.json")).unwrap()).unwrap();
    let frames: Vec<f32> = json["frames"].as_array().unwrap().iter().map(|f| f.as_f64().unwrap() as f32).collect();
    let values: BTreeMap<(String, String), Vec<f32>> = json["values"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| {
            let (object, path) = k.split_once('|').unwrap();
            ((object.to_owned(), path.to_owned()), floats(v))
        })
        .collect();
    let simple = json["simple"].as_object().unwrap();

    let mut scene = AnimScene::read(&file, makesrna::blender_rna()).unwrap();
    // The same drivers can do without Python; those that can't are a seam.
    let mut python = 0;
    for (object, simple) in simple {
        let id = scene.id_mut(&format!("OB{object}")).unwrap();
        let driver = id.adt.drivers[0].driver.as_ref().unwrap();
        assert_eq!(driver.has_simple_expression(), simple.as_bool().unwrap(), "{object}: {}", driver.expression);
        python += usize::from(!driver.has_simple_expression());
    }

    // By feature: differing, compared, not the same bits.
    let mut count: BTreeMap<String, [usize; 3]> = BTreeMap::new();
    let mut differing: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for (f, &frame) in frames.iter().enumerate() {
        scene.evaluate(frame);
        for ((object, path), want) in &values {
            if simple.get(object).is_some_and(|s| s == &Value::Bool(false)) {
                continue;
            }
            let length = want.len() / frames.len();
            let want = &want[f * length..(f + 1) * length];
            let got = if path.starts_with("key_blocks") {
                let key = scene.ids.iter().find(|(_, i)| i.id.name.starts_with("KE")).map(|(p, _)| *p);
                scene.value(key.unwrap(), path)
            } else {
                scene.value(scene.find(&format!("OB{object}")).unwrap(), path)
            };
            let got = got.unwrap_or_else(|| panic!("{object}: no {path}"));
            assert_eq!(got.len(), length, "{object} {path}");
            let feature = object.split('.').next().unwrap();
            for (i, (a, b)) in got.iter().zip(want).enumerate() {
                let n = count.entry(feature.to_owned()).or_default();
                n[1] += 1;
                n[2] += usize::from(a.to_bits() != b.to_bits());
                if !close(*a, *b) {
                    n[0] += 1;
                    let d = differing
                        .entry(object.clone())
                        .or_insert_with(|| (0, format!("{path}[{i}] at {frame}: {a} instead of {b}")));
                    d.0 += 1;
                }
            }
        }
    }
    for (object, (n, first)) in &differing {
        println!("{object}: {n} differ, first {first}");
    }
    for (feature, n) in &count {
        println!("{feature}: {} of {} values differ ({} not bit for bit)", n[0], n[1], n[2]);
    }
    println!("callbacks RNA doesn't have yet: {:?}", scene.missing_callbacks());
    println!("{python} of {} expressions need Python (not compared)", simple.len());
    assert!(count.values().map(|n| n[1]).sum::<usize>() > 30_000);
    assert_eq!(count.values().map(|n| n[0]).sum::<usize>(), 0);
}

/// Files from before Actions had slots (2.93, 3.6, 4.2): the same slots, groups and values as the
/// original gives them when it opens them.
#[test]
fn old_actions_get_slots_as_in_the_original() {
    for tag in ["v293", "v306", "v402"] {
        let file = BlendFile::open(data_dir().join(format!("{tag}_oldanim.blend"))).unwrap();
        let json: Value =
            serde_json::from_str(&std::fs::read_to_string(data_dir().join(format!("{tag}_oldanim.json"))).unwrap())
                .unwrap();
        let mut scene = AnimScene::read(&file, makesrna::blender_rna()).unwrap();
        let actions = json["actions"].as_object().unwrap();
        assert_eq!(scene.actions.0.len(), actions.len());
        for (name, want) in actions {
            let a = scene.actions.0.values().find(|a| a.id_name == format!("AC{name}")).unwrap();
            let slots: Vec<&str> = a.slots.iter().map(|s| s.identifier.as_str()).collect();
            let layers: Vec<&str> = a.layers.iter().map(|l| l.name.as_str()).collect();
            let bag = &a.strip_keyframe_data[0].channelbags[0];
            let group = |g: Option<usize>| g.map_or("", |g| bag.groups[g].name.as_str());
            let fcurves: Vec<Value> =
                bag.fcurves.iter().map(|f| serde_json::json!([f.rna_path, f.array_index, group(f.grp)])).collect();
            assert_eq!(serde_json::json!([slots, layers]), serde_json::json!([want["slots"], want["layers"]]));
            assert_eq!(Value::Array(fcurves), want["fcurves"], "{tag} {name}");
        }
        for (name, want) in json["slots"].as_object().unwrap() {
            let id = scene.ids.values().find(|i| i.id.name == format!("OB{name}")).unwrap();
            let slot = scene.actions.get(id.adt.action).and_then(|a| a.slot_for_handle(id.adt.slot_handle));
            assert_eq!(slot.map_or("", |s| s.identifier.as_str()), want.as_str().unwrap(), "{tag} {name}");
        }

        let frames: Vec<f32> = json["frames"].as_array().unwrap().iter().map(|f| f.as_f64().unwrap() as f32).collect();
        let (mut differ, mut compared, mut bits) = (0, 0, 0);
        for (f, &frame) in frames.iter().enumerate() {
            scene.evaluate(frame);
            for (key, want) in json["values"].as_object().unwrap() {
                let (object, path) = key.split_once('|').unwrap();
                let want = floats(want);
                let length = want.len() / frames.len();
                let got = scene.value(scene.find(&format!("OB{object}")).unwrap(), path).unwrap();
                for (a, b) in got.iter().zip(&want[f * length..(f + 1) * length]) {
                    compared += 1;
                    bits += usize::from(a.to_bits() != b.to_bits());
                    if !close(*a, *b) {
                        differ += 1;
                        if differ < 5 {
                            println!("{tag} {key} at {frame}: {a} instead of {b}");
                        }
                    }
                }
            }
        }
        println!("{tag}: {differ} of {compared} values differ ({bits} not bit for bit)");
        assert_eq!(differ, 0);
    }
}

#[test]
fn the_files_carry_no_user_paths() {
    for name in ["v503_animation", "v402_oldanim", "v306_oldanim", "v293_oldanim"] {
        let file = BlendFile::open(data_dir().join(format!("{name}.blend"))).unwrap();
        let d = file.bytes();
        for at in (0..d.len()).filter(|&i| d[i..].starts_with(b"\\Users\\")) {
            assert!(d[at + 7..].starts_with(b"Public"), "{name}: a user folder at byte {at}");
        }
    }
}
