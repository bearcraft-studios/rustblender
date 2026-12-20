// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Keys inserted through objects, with every option, into new Actions, cyclic ones, and below and
//! on top of the NLA. `tests/data/v503_keying.blend` has each object before ("keyed.N.base") and
//! after ("keyed.N") the steps `v503_keying.json` lists, done by Blender 5.3.1
//! (`tools/anim_reference.py`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use animrig::fcurve::KeyingPreferences;
use animrig::keyframing::{RnaPath, delete_keyframe, insert_keyframes};
use blenkernel::action::{Actions, AnimatedId, Channelbag};
use blenkernel::anim_data::AnimData;
use blenkernel::anim_enums::*;
use blenkernel::anim_sys::AnimatedData;
use blenkernel::bmain::Main;
use blenloader::BlendFile;
use depsgraph::anim::{read_actions, read_animdata};
use depsgraph::anim_props::PropTable;
use serde_json::Value;
use std::path::PathBuf;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/data")
}

fn close(a: f32, b: f32) -> bool {
    a.to_bits() == b.to_bits() || (a - b).abs() <= 1e-5 * b.abs().max(1e-3)
}

/// A channelbag in words and numbers.
fn describe(bag: Option<&Channelbag>) -> (Vec<String>, Vec<f32>) {
    let (mut words, mut numbers) = (Vec::new(), Vec::new());
    for f in bag.into_iter().flat_map(|b| &b.fcurves) {
        let group = f.grp.and_then(|g| bag?.groups.get(g)).map(|g| g.name.as_str());
        words.push(format!(
            "{}[{}] in {group:?}, flag {}, colours {}, smoothing {}, extend {}, {} modifiers, {} keys, active {}",
            f.rna_path,
            f.array_index,
            f.flag,
            f.color_mode,
            f.auto_smoothing,
            f.extend,
            f.modifiers.len(),
            f.bezt.len(),
            f.active_keyframe_index
        ));
        for b in &f.bezt {
            numbers.extend(b.vec.iter().flat_map(|p| [p[0], p[1]]));
            numbers.extend([b.ipo, b.h1, b.h2, b.f2, b.hide, b.auto_handle_type].map(f32::from));
        }
    }
    (words, numbers)
}

#[test]
fn keys_go_in_through_objects_as_in_the_original() {
    let mut main = Main::open(&data_dir().join("v503_keying.blend")).unwrap();
    let json: Value =
        serde_json::from_str(&std::fs::read_to_string(data_dir().join("v503_keying.json")).unwrap()).unwrap();
    let mut actions: Actions = read_actions(&main);
    let bag = |actions: &Actions, adt: &AnimData| {
        describe(actions.get(adt.action).and_then(|a| a.channelbag_for_slot(adt.slot_handle)))
    };
    let adt_of = |main: &Main, name: &str| {
        read_animdata(&main.id(main.find_name(name).unwrap()).unwrap().data).unwrap_or_default()
    };
    let preferences = KeyingPreferences::default();
    let (mut steps, mut differ, mut compared, mut bits, mut answers) = (0, 0, 0, 0, 0);

    for (name, log) in json.as_object().unwrap() {
        let at = main.find_name(&format!("OB{name}.base")).unwrap();
        let want = bag(&actions, &adt_of(&main, &format!("OB{name}")));
        let mut adt = adt_of(&main, &format!("OB{name}.base"));
        let id = AnimatedId::new(&format!("OB{name}"));
        let mut props = PropTable::default();
        let mut problems: Vec<String> = Vec::new();
        for s in log.as_array().unwrap() {
            steps += 1;
            let index = |v: &Value| usize::try_from(v.as_i64().unwrap()).ok();
            if s[0] == "delete" {
                let path = RnaPath { path: s[1].as_str().unwrap(), index: index(&s[2]) };
                let frame = s[3].as_f64().unwrap() as f32;
                let n = main
                    .edit_values(at, |data| delete_keyframe(&mut props.on(data), &mut actions, &adt, &path, frame))
                    .unwrap();
                if (n > 0) != s[4].as_bool().unwrap() {
                    answers += 1;
                    problems.push(format!("{s} gave {n}"));
                }
                continue;
            }
            let path = s[0].as_str().unwrap();
            let mut flag = INSERTKEY_NO_USERPREF;
            for o in s[4].as_array().unwrap() {
                flag |= match o.as_str().unwrap() {
                    "INSERTKEY_NEEDED" => INSERTKEY_NEEDED,
                    "INSERTKEY_REPLACE" => INSERTKEY_REPLACE,
                    "INSERTKEY_AVAILABLE" => INSERTKEY_AVAILABLE,
                    "INSERTKEY_CYCLE_AWARE" => INSERTKEY_CYCLE_AWARE,
                    o => panic!("option {o}"),
                };
            }
            let key_type = if s[7] == "BREAKDOWN" { BEZT_KEYTYPE_BREAKDOWN } else { BEZT_KEYTYPE_KEYFRAME };
            let result = main
                .edit_values(at, |data| {
                    let mut data = props.on(data);
                    let prop = data.resolve(path).unwrap_or_else(|| panic!("{path}"));
                    for (i, v) in s[3].as_array().unwrap().iter().enumerate() {
                        data.write(prop, i, v.as_f64().unwrap() as f32);
                    }
                    insert_keyframes(
                        &mut data,
                        &mut actions,
                        &mut adt,
                        &id,
                        None,
                        &[RnaPath { path, index: index(&s[1]) }],
                        s[2].as_f64().unwrap() as f32,
                        key_type,
                        flag,
                        &preferences,
                    )
                })
                .unwrap();
            if (result.success() > 0) != s[5].as_bool().unwrap() {
                answers += 1;
                problems.push(format!("{s} gave {result:?}"));
            }
        }

        let got = bag(&actions, &adt);
        for i in 0..got.0.len().max(want.0.len()) {
            compared += 1;
            if got.0.get(i) != want.0.get(i) {
                differ += 1;
                problems.push(format!("curve {i}: {:?} instead of {:?}", got.0.get(i), want.0.get(i)));
            }
        }
        if got.1.len() == want.1.len() {
            for (i, (a, b)) in got.1.iter().zip(&want.1).enumerate() {
                compared += 1;
                bits += usize::from(a.to_bits() != b.to_bits());
                if !close(*a, *b) {
                    differ += 1;
                    if problems.len() < 6 {
                        problems.push(format!("number {i}: {a} instead of {b}"));
                    }
                }
            }
        } else {
            compared += want.1.len();
            differ += want.1.len();
        }
        if !problems.is_empty() {
            println!("{name}:");
            problems.iter().take(6).for_each(|p| println!("  {p}"));
        }
    }
    println!(
        "keying through objects: {steps} steps ({answers} with another answer), {differ} of {compared} differ ({bits} not bit for bit)"
    );
    assert!(steps > 400);
    assert_eq!((answers, differ), (0, 0));
}

#[test]
fn the_file_carries_no_user_paths() {
    let file = BlendFile::open(data_dir().join("v503_keying.blend")).unwrap();
    let d = file.bytes();
    for at in (0..d.len()).filter(|&i| d[i..].starts_with(b"\\Users\\")) {
        assert!(d[at + 7..].starts_with(b"Public"), "a user folder at byte {at}");
    }
}
