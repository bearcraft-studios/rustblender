// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! F-Curves against the original's own values: `tests/data/v503_fcurves.blend` and `.json`, made by
//! `tools/anim_reference.py` in Blender 5.3.1. Prints the number of differing values by feature.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use blenkernel::action::{Action, Actions, Channelbag};
use blenkernel::anim_enums::*;
use blenkernel::fcurve::{FCurve, evaluate_fcurve, fcurve_deduplicate_keys, fcurve_handles_recalc, sort_time_fcurve};
use blenloader::BlendFile;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/data")
}

fn load() -> (Actions, Value) {
    let file = BlendFile::open(data_dir().join("v503_fcurves.blend")).unwrap();
    let json = std::fs::read_to_string(data_dir().join("v503_fcurves.json")).unwrap();
    (Actions::read(&file), serde_json::from_str(&json).unwrap())
}

fn action<'a>(actions: &'a Actions, name: &str) -> &'a Action {
    actions.0.values().find(|a| a.id_name == format!("AC{name}")).unwrap()
}

fn bag<'a>(actions: &'a Actions, name: &str) -> &'a Channelbag {
    &action(actions, name).strip_keyframe_data[0].channelbags[0]
}

/// The floats behind hexadecimal bytes.
fn floats(v: &Value) -> Vec<f32> {
    let s = v.as_str().unwrap().as_bytes();
    let nibble = |c: u8| (c as char).to_digit(16).unwrap() as u8;
    let bytes: Vec<u8> = s.chunks(2).map(|c| nibble(c[0]) << 4 | nibble(c[1])).collect();
    bytes.chunks(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect()
}

/// Within 1e-5 of the value (or of a thousandth, around zero).
fn close(a: f32, b: f32) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) || (a - b).abs() <= 1e-5 * b.abs().max(1e-3)
}

/// Differing and compared values, and how many of them are not the same bits, by feature.
#[derive(Default)]
struct Count(BTreeMap<String, [usize; 3]>);

impl Count {
    fn add(&mut self, feature: &str, ours: f32, theirs: f32) -> bool {
        let n = self.0.entry(feature.to_owned()).or_default();
        n[1] += 1;
        n[2] += usize::from(ours.to_bits() != theirs.to_bits());
        let ok = close(ours, theirs);
        n[0] += usize::from(!ok);
        ok
    }

    fn print(&self, title: &str) -> usize {
        let total = self.0.values().fold([0; 3], |t, n| [t[0] + n[0], t[1] + n[1], t[2] + n[2]]);
        println!("{title}: {} of {} differ ({} not bit for bit)", total[0], total[1], total[2]);
        for (k, n) in &self.0 {
            println!("  {k}: {} of {} differ ({} not bit for bit)", n[0], n[1], n[2]);
        }
        total[0]
    }
}

/// `mod.cycles.NONE.REPEAT` counts as `mod.cycles`, `ipo.SINE.AUTO` as `ipo.SINE`.
fn feature(path: &str) -> String {
    path.splitn(3, '.').take(2).collect::<Vec<_>>().join(".").trim_end_matches(|c: char| c.is_ascii_digit()).into()
}

fn check_values(title: &str, curves: &[FCurve], json: &Value, name: &str) -> usize {
    let frames: Vec<f32> = json["frames"].as_array().unwrap().iter().map(|f| f.as_f64().unwrap() as f32).collect();
    let values = json["values"][name].as_object().unwrap();
    assert_eq!(curves.len(), values.len());
    let distinct: std::collections::BTreeSet<u32> = values.values().flat_map(floats).map(f32::to_bits).collect();
    assert!(distinct.len() > 5000, "the values to compare with say nothing: {}", distinct.len());
    let mut count = Count::default();
    let mut shown = 0;
    for fcu in curves {
        let want = floats(&values[&fcu.rna_path]);
        for (&frame, want) in frames.iter().zip(want) {
            let got = evaluate_fcurve(fcu, frame);
            if !count.add(&feature(&fcu.rna_path), got, want) && shown < 40 {
                shown += 1;
                println!("{} at {frame}: {got} instead of {want}", fcu.rna_path);
            }
        }
    }
    count.print(title)
}

#[test]
fn curves_evaluate_as_the_original() {
    let (actions, json) = load();
    assert_eq!(check_values("evaluation", &bag(&actions, "Eval").fcurves, &json, "Eval"), 0);
    assert_eq!(check_values("evaluation, other handles", &bag(&actions, "Updated").fcurves, &json, "Updated"), 0);
}

/// All that a key holds, as numbers.
fn key_numbers(b: &dna::BezTriple) -> Vec<f32> {
    let mut v: Vec<f32> = b.vec.iter().flat_map(|p| [p[0], p[1]]).collect();
    v.extend([b.ipo as f32, b.h1 as f32, b.h2 as f32, b.auto_handle_type as f32, b.hide as f32]);
    v
}

#[test]
fn handles_are_calculated_as_the_original() {
    let (actions, _) = load();
    let (raw, updated) = (bag(&actions, "Raw"), bag(&actions, "Updated"));
    assert_eq!(raw.fcurves.len(), updated.fcurves.len());
    let mut count = Count::default();
    let mut shown = 0;
    for (raw, want) in raw.fcurves.iter().zip(&updated.fcurves) {
        // What `FCurve.update()` does.
        let mut got = raw.clone();
        sort_time_fcurve(&mut got);
        fcurve_deduplicate_keys(&mut got);
        fcurve_handles_recalc(&mut got);
        assert_eq!((&raw.rna_path, got.bezt.len()), (&want.rna_path, want.bezt.len()));
        let smooth = if raw.auto_smoothing == FCURVE_SMOOTH_NONE { "adjacent" } else { "continuous" };
        let cyclic = if raw.modifiers.is_empty() { "" } else { ", cyclic" };
        for (i, (g, w)) in got.bezt.iter().zip(&want.bezt).enumerate() {
            let types = if g.h1.min(g.h2) == HD_AUTO || g.h1 == HD_AUTO_ANIM { "automatic" } else { "mixed" };
            for (j, (a, b)) in key_numbers(g).into_iter().zip(key_numbers(w)).enumerate() {
                if !count.add(&format!("{types}, {smooth}{cyclic}"), a, b) && shown < 40 {
                    shown += 1;
                    println!("{} key {i} number {j}: {a} instead of {b}", raw.rna_path);
                }
            }
        }
    }
    assert_eq!(count.print("handles"), 0);
}

/// Handles that follow from the keys alone come out the same from nothing.
#[test]
fn automatic_handles_are_found_again() {
    let (actions, _) = load();
    let mut differ = 0;
    let mut keys = 0;
    for want in &bag(&actions, "Updated").fcurves {
        let follows = |h: u8| matches!(h, HD_AUTO | HD_AUTO_ANIM | HD_VECT);
        if want.bezt.len() < 2 || !want.bezt.iter().all(|b| follows(b.h1) && follows(b.h2)) {
            continue;
        }
        let mut got = want.clone();
        for b in &mut got.bezt {
            b.vec[0] = [b.vec[1][0] - 100.0, 33.0, 0.0];
            b.vec[2] = [b.vec[1][0] + 100.0, -33.0, 0.0];
            b.auto_handle_type = 1;
        }
        fcurve_handles_recalc(&mut got);
        for (g, w) in got.bezt.iter().zip(&want.bezt) {
            keys += 1;
            if !key_numbers(g).into_iter().zip(key_numbers(w)).all(|(a, b)| close(a, b)) {
                differ += 1;
                println!("{}: {:?} instead of {:?}", want.rna_path, key_numbers(g), key_numbers(w));
            }
        }
    }
    assert!(keys > 300, "{keys}");
    assert_eq!(differ, 0, "of {keys} keys");
}

#[test]
fn the_file_carries_no_user_paths() {
    let file = BlendFile::open(data_dir().join("v503_fcurves.blend")).unwrap();
    let d = file.bytes();
    for at in (0..d.len()).filter(|&i| d[i..].starts_with(b"\\Users\\")) {
        assert!(d[at + 7..].starts_with(b"Public"), "a user folder at byte {at}");
    }
}
