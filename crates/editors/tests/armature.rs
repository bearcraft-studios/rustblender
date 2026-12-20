// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Armatures changed by each operator of edit mode, against what the original made of them
//! (`tools/armature_reference.py`, mode `edit`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use animrig::bone_collections::BoneCollections;
use blenkernel::rig_enums::*;
use blenlib::Float4x4;
use editors::armature::armature_edit::CalcRoll;
use editors::armature::armature_utils::{EditArmature, EditBone, EditBoneId};
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::Read;

fn floats(v: &Value) -> Vec<f32> {
    let s = v.as_str().unwrap().as_bytes();
    let byte = |c: &[u8]| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap();
    s.chunks(8).map(|c| f32::from_le_bytes([byte(&c[0..2]), byte(&c[2..4]), byte(&c[4..6]), byte(&c[6..8])])).collect()
}

fn v3(v: &[f32]) -> [f32; 3] {
    [v[0], v[1], v[2]]
}

/// The flags by their place in the script's `BITS`, and whether the property is the flag's opposite.
const BITS: [(i32, bool); 13] = [
    (BONE_SELECTED, false),
    (BONE_ROOTSEL, false),
    (BONE_TIPSEL, false),
    (BONE_HIDDEN_A, false),
    (BONE_UNSELECTABLE, false),
    (BONE_EDITMODE_LOCKED, false),
    (BONE_CONNECTED, false),
    (BONE_NO_DEFORM, true),
    (BONE_HINGE, true),
    (BONE_NO_LOCAL_LOCATION, true),
    (BONE_RELATIVE_PARENTING, false),
    (BONE_NO_CYCLICOFFSET, true),
    (BONE_MULT_VG_ENV, false),
];

fn collections(v: &Value) -> BoneCollections {
    let mut c = BoneCollections::default();
    let all = v["all"].as_array().unwrap();
    for one in all {
        c.add(one[0].as_str().unwrap(), usize::try_from(one[1].as_i64().unwrap()).ok());
    }
    for (i, one) in all.iter().enumerate() {
        let on = |n: usize| one[n].as_i64() == Some(1);
        let id = c.at(i).unwrap();
        assert_eq!(c.find(id).unwrap().name, one[0].as_str().unwrap(), "the order of the collections");
        c.set_visible(id, on(2));
        c.set_solo(id, on(3));
        c.find_mut(id).unwrap().set_expanded(on(4));
    }
    c
}

fn edit_armature(case: &Value) -> EditArmature {
    let mut arm = EditArmature::default();
    arm.collections = collections(&case["colls"]);
    arm.flag = if case["mirror"].as_i64() == Some(1) { ARM_MIRROR_EDIT } else { 0 };
    let bones = case["before"]["bones"].as_array().unwrap();
    for b in bones {
        let co = floats(&b["co"]);
        let f = floats(&b["f"]);
        let mut e = EditBone::default();
        e.name = b["name"].as_str().unwrap().to_owned();
        (e.head, e.tail, e.roll) = (v3(&co), v3(&co[3..]), co[6]);
        [e.dist, e.weight, e.xwidth, e.zwidth, e.rad_head, e.rad_tail, e.roll1, e.roll2] = f[..8].try_into().unwrap();
        [e.curve_in_x, e.curve_in_z, e.curve_out_x, e.curve_out_z, e.ease1, e.ease2] = f[8..14].try_into().unwrap();
        (e.scale_in, e.scale_out) = (v3(&f[14..]), v3(&f[17..]));
        e.segments = i16::try_from(b["seg"].as_i64().unwrap()).unwrap();
        let bits = b["bits"].as_i64().unwrap();
        for (i, (flag, inverted)) in BITS.into_iter().enumerate() {
            if (bits >> i & 1 == 1) != inverted {
                e.flag |= flag;
            }
        }
        for c in b["colls"].as_array().unwrap() {
            e.collections.push(arm.collections.find_by_name(c.as_str().unwrap()).unwrap());
        }
        arm.push(e);
    }
    for (i, b) in arm.ids().into_iter().zip(bones) {
        let find = |k: &str| arm.find_name(b[k].as_str().unwrap());
        let (parent, prev, next) = (find("parent"), find("prev"), find("next"));
        (arm[i].parent, arm[i].bbone_prev, arm[i].bbone_next) = (parent, prev, next);
    }
    arm.act_edbone = arm.find_name(case["before"]["active"].as_str().unwrap());
    arm
}

/// Differing and compared values.
#[derive(Default)]
struct Count {
    bad: usize,
    all: usize,
    first: Vec<String>,
}

impl Count {
    fn check(&mut self, ok: bool, what: impl Fn() -> String) {
        self.all += 1;
        if !ok {
            self.bad += 1;
            if self.first.len() < 4 {
                self.first.push(what());
            }
        }
    }

    /// Different by more than 1e-5 of its size, or of 1.
    fn floats(&mut self, ours: &[f32], theirs: &[f32], what: &str) {
        self.check(ours.len() == theirs.len(), || format!("{what}: {} and {} numbers", ours.len(), theirs.len()));
        for (i, (a, b)) in ours.iter().zip(theirs).enumerate() {
            let near = (a - b).abs() <= 1e-5 * b.abs().max(1.0);
            self.check(near, || format!("{what}[{i}]: ours {a}, theirs {b}"));
        }
    }
}

fn compare_edit(arm: &EditArmature, v: &Value, n: &mut Count, what: &str) {
    let bones = v["bones"].as_array().unwrap();
    let names: Vec<_> = arm.iter().map(|(_, b)| b.name.as_str()).collect();
    let theirs: Vec<_> = bones.iter().map(|b| b["name"].as_str().unwrap()).collect();
    n.check(names == theirs, || format!("{what}: bones {names:?}, theirs {theirs:?}"));
    let name = |i: Option<EditBoneId>| if let Some(i) = i { arm[i].name.as_str() } else { "" };
    n.check(v["active"] == name(arm.act_edbone), || format!("{what}: active {}", name(arm.act_edbone)));
    for b in bones {
        let Some(i) = arm.find_name(b["name"].as_str().unwrap()) else { continue };
        let e = &arm[i];
        let what = format!("{what} {}", e.name);
        for (k, link) in [("parent", e.parent), ("prev", e.bbone_prev), ("next", e.bbone_next)] {
            n.check(b[k] == name(link), || format!("{what} {k}: ours {}, theirs {}", name(link), b[k]));
        }
        n.floats(&[&e.head[..], &e.tail[..], &[e.roll]].concat(), &floats(&b["co"]), &format!("{what} co"));
        let f = [
            e.dist,
            e.weight,
            e.xwidth,
            e.zwidth,
            e.rad_head,
            e.rad_tail,
            e.roll1,
            e.roll2,
            e.curve_in_x,
            e.curve_in_z,
            e.curve_out_x,
            e.curve_out_z,
            e.ease1,
            e.ease2,
        ];
        n.floats(&[&f[..], &e.scale_in[..], &e.scale_out[..]].concat(), &floats(&b["f"]), &format!("{what} f"));
        let theirs = b["bits"].as_i64().unwrap();
        for (i, (flag, inverted)) in BITS.into_iter().enumerate() {
            let (a, b) = ((e.flag & flag != 0) != inverted, theirs >> i & 1 == 1);
            n.check(a == b, || format!("{what} bit {i}: ours {a}"));
        }
        let colls: Vec<_> = e.collections.iter().map(|&c| arm.collections.find(c).unwrap().name.as_str()).collect();
        n.check(b["colls"].as_array().unwrap().iter().eq(colls.iter()), || format!("{what}: in {colls:?}"));
    }
}

/// Out of edit mode: the bones at rest, their matrices and who is in which collection.
fn compare_rest(arm: &mut EditArmature, case: &Value, n: &mut Count, what: &str) {
    let (rest, act, colls) = arm.from_edit();
    let bones = case["rest"]["bones"].as_array().unwrap();
    n.check(rest.bones.len() == bones.len(), || format!("{what}: {} bones", rest.bones.len()));
    for (b, v) in rest.bones.iter().zip(bones) {
        n.check(v[0] == b.name.as_str(), || format!("{what}: {} where {} is", b.name, v[0]));
        let parent = b.parent.map_or("", |p| &rest.bone(p).name);
        n.check(v[1] == parent, || format!("{what}: parent {parent}"));
        let mut ours = [b.head, b.tail, b.arm_head, b.arm_tail].concat();
        ours.push(b.length);
        ours.extend(b.bone_mat.as_flattened());
        ours.extend(b.arm_mat.0.as_flattened());
        n.floats(&ours, &floats(&v[2]), &format!("{what} {} at rest", b.name));
    }
    for ((_, c), v) in colls.iter().zip(case["rest"]["members"].as_array().unwrap()) {
        let ours: Vec<_> = c.bones.iter().map(|&b| rest.bone(b).name.as_str()).collect();
        n.check(v[1].as_array().unwrap().iter().eq(ours.iter()), || format!("{what}: {} has {ours:?}", c.name));
    }
    *arm = EditArmature::to_edit(&rest, act, colls);
}

#[test]
fn operators() {
    let mut text = String::new();
    let gz =
        std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/data/v503_armature_edit.json.gz")).unwrap();
    flate2::read::GzDecoder::new(gz.as_slice()).read_to_string(&mut text).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    let mut counts: BTreeMap<String, (usize, Count)> = BTreeMap::new();
    for (nr, case) in file["cases"].as_array().unwrap().iter().enumerate() {
        let op = case["op"].as_str().unwrap();
        let what = format!("{op} {nr}");
        let (cases, n) = counts.entry(op.to_owned()).or_default();
        *cases += 1;
        let mut arm = edit_armature(case);
        let args = &case["args"];
        let on = |k: &str| args[k].as_bool().unwrap();
        // Whether the operator says it did something.
        let done = match op {
            "mode" => {
                compare_rest(&mut arm, case, n, &what);
                true
            }
            "calculate_roll" => {
                let kind = args["type"].as_str().unwrap();
                let flip = on("axis_flip");
                let negative = kind.contains("NEG");
                let calc = match kind {
                    "POS_X" | "NEG_X" => CalcRoll::TangentX { negative },
                    "POS_Z" | "NEG_Z" => CalcRoll::TangentZ { negative },
                    "ACTIVE" => CalcRoll::Active { axis_flip: flip },
                    "CURSOR" => CalcRoll::Cursor { location: v3(&floats(&case["cursor"])), axis_flip: flip },
                    _ => {
                        let axis = usize::from(kind.as_bytes()[kind.len() - 1] - b'X');
                        CalcRoll::Global { axis, negative }
                    }
                };
                let w = floats(&case["world"]);
                let mut world = Float4x4([[0.0; 4]; 4]);
                for (i, x) in w.iter().enumerate() {
                    world.0[i / 4][i % 4] = *x;
                }
                arm.calc_roll(&world, calc, on("axis_only"))
            }
            "roll_clear" => {
                arm.roll_clear(floats(&args["roll"])[0]);
                true
            }
            "switch_direction" => {
                arm.switch_direction();
                true
            }
            "align" => arm.align_bones(),
            "split" => {
                arm.split();
                true
            }
            "delete" => !arm.delete_selected().is_empty(),
            "dissolve" => !arm.dissolve_selected().is_empty(),
            "hide" => arm.hide(on("unselected")),
            "reveal" => {
                arm.reveal(on("select"));
                true
            }
            _ => panic!("{op}"),
        };
        if op != "mode" {
            let theirs = case["result"].as_str().unwrap();
            n.check(done == (theirs == "FINISHED"), || format!("{what}: {theirs}"));
        }
        compare_edit(&arm, &case["after"], n, &what);
    }
    let mut bad = 0;
    for (op, (cases, n)) in &counts {
        println!("armature {op}: {} of {} differ, {cases} cases", n.bad, n.all);
        n.first.iter().for_each(|f| println!("    {f}"));
        bad += n.bad;
    }
    assert_eq!(counts.len(), 10);
    assert_eq!(bad, 0);
}
