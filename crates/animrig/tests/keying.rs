// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Keys put into F-Curves against the original: `tests/data/v503_fcurves.blend` has curves before
//! ("Base") and after ("Keyed") the steps `v503_fcurves.json` lists, done by Blender 5.3.1
//! (`tools/anim_reference.py`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use animrig::fcurve::{BakeCurveRemove, KeyframeSettings, KeyingPreferences, bake_fcurve, insert_vert_fcurve};
use blenkernel::action::Actions;
use blenkernel::anim_enums::*;
use blenkernel::fcurve::{FCurve, fcurve_deduplicate_keys, fcurve_delete_key, fcurve_handles_recalc, sort_time_fcurve};
use blenloader::BlendFile;
use serde_json::Value;
use std::path::PathBuf;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/data")
}

fn curves(actions: &Actions, name: &str) -> Vec<FCurve> {
    let action = actions.0.values().find(|a| a.id_name == format!("AC{name}")).unwrap();
    action.strip_keyframe_data[0].channelbags[0].fcurves.clone()
}

fn close(a: f32, b: f32) -> bool {
    a.to_bits() == b.to_bits() || (a - b).abs() <= 1e-5 * b.abs().max(1e-3)
}

fn step(fcu: &mut FCurve, s: &Value) {
    let number = |i: usize| s[i].as_f64().unwrap() as f32;
    let int = |i: usize| s[i].as_i64().unwrap() as i32;
    match s[0].as_str().unwrap() {
        "insert" => {
            let mut flag = INSERTKEY_NO_USERPREF;
            for o in s[3].as_array().unwrap() {
                flag |= match o.as_str().unwrap() {
                    "REPLACE" => INSERTKEY_REPLACE,
                    "NEEDED" => INSERTKEY_NEEDED,
                    "FAST" => INSERTKEY_FAST,
                    o => panic!("option {o}"),
                };
            }
            let keyframe_type = match s[4].as_str().unwrap() {
                "KEYFRAME" => BEZT_KEYTYPE_KEYFRAME,
                "EXTREME" => BEZT_KEYTYPE_EXTREME,
                "BREAKDOWN" => BEZT_KEYTYPE_BREAKDOWN,
                "JITTER" => BEZT_KEYTYPE_JITTER,
                "MOVING_HOLD" => BEZT_KEYTYPE_MOVEHOLD,
                "GENERATED" => BEZT_KEYTYPE_GENERATED,
                t => panic!("type {t}"),
            };
            let settings = KeyframeSettings { keyframe_type, ..KeyframeSettings::new(None) };
            insert_vert_fcurve(fcu, [number(1), number(2)], &settings, flag);
        }
        "remove" => {
            fcurve_delete_key(fcu, int(1) as usize);
            if !s[2].as_bool().unwrap() {
                fcurve_handles_recalc(fcu);
            }
        }
        "bake" => {
            let remove = match s[4].as_str().unwrap() {
                "NONE" => BakeCurveRemove::None,
                "IN_RANGE" => BakeCurveRemove::InRange,
                "OUT_RANGE" => BakeCurveRemove::OutRange,
                _ => BakeCurveRemove::All,
            };
            bake_fcurve(fcu, [int(1), int(2)], number(3), remove, &KeyingPreferences::default());
        }
        "dedup" => fcurve_deduplicate_keys(fcu),
        "handles" => fcurve_handles_recalc(fcu),
        "sort" => sort_time_fcurve(fcu),
        k => panic!("step {k}"),
    }
}

#[test]
fn keys_go_in_as_the_original_puts_them() {
    let file = BlendFile::open(data_dir().join("v503_fcurves.blend")).unwrap();
    let json: Value =
        serde_json::from_str(&std::fs::read_to_string(data_dir().join("v503_fcurves.json")).unwrap()).unwrap();
    let actions = Actions::read(&file);
    let (base, keyed) = (curves(&actions, "Base"), curves(&actions, "Keyed"));
    assert_eq!(base.len(), keyed.len());
    let (mut steps, mut differ, mut numbers, mut bits) = (0, 0, 0, 0);
    for (base, want) in base.iter().zip(&keyed) {
        let mut got = base.clone();
        let log = json["steps"][&base.rna_path].as_array().unwrap();
        for s in log {
            step(&mut got, s);
            steps += 1;
        }
        if got.bezt.len() != want.bezt.len() {
            println!("{}: {} keys instead of {} after {log:?}", base.rna_path, got.bezt.len(), want.bezt.len());
            differ += want.bezt.len().max(1) * 12;
            continue;
        }
        let mut ok = true;
        for (g, w) in got.bezt.iter().zip(&want.bezt) {
            let key = |b: &dna::BezTriple| {
                let mut v: Vec<f32> = b.vec.iter().flat_map(|p| [p[0], p[1]]).collect();
                v.extend([b.ipo, b.h1 as i8, b.h2 as i8, b.f2 as i8, b.hide, b.auto_handle_type].map(f32::from));
                v
            };
            for (a, b) in key(g).into_iter().zip(key(w)) {
                numbers += 1;
                bits += usize::from(a.to_bits() != b.to_bits());
                if !close(a, b) {
                    differ += 1;
                    ok = false;
                }
            }
        }
        if !ok {
            println!("{} differs after {log:?}", base.rna_path);
        }
    }
    println!("keying: {steps} steps, {differ} of {numbers} numbers of the keys differ ({bits} not bit for bit)");
    assert!(steps > 400);
    assert_eq!(differ, 0);
}
