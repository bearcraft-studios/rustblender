// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Random walks over the functions of bone collections, against the original's tree after each
//! step (`tools/armature_reference.py`, mode `collections`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use animrig::bone_collections::{BoneCollections, CollectionId};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::Read;

/// The same as the script's `dump_colls`.
fn dump(c: &BoneCollections) -> Value {
    let all: Vec<_> = c
        .array()
        .iter()
        .enumerate()
        .map(|(i, &id)| {
            let one = c.find(id).unwrap();
            json!([
                one.name,
                c.find_parent_index(i).map_or(-1, |p| i64::try_from(p).unwrap()),
                i32::from(one.is_visible()),
                i32::from(one.is_solo()),
                i32::from(one.is_expanded()),
                i32::from(one.flags & animrig::bone_collections::BONE_COLLECTION_ANCESTORS_VISIBLE != 0),
                i32::from(c.is_visible_effectively(id)),
                c.child_number_find(id),
            ])
        })
        .collect();
    let active = c.active_index().map_or(-1, |i| i64::try_from(i).unwrap());
    json!({"all": all, "roots": c.roots().len(), "active": [active, c.active_name()], "solo": i32::from(c.solo_active)})
}

#[test]
fn walks() {
    let mut text = String::new();
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/data/v503_armature_collections.json.gz");
    flate2::read::GzDecoder::new(std::fs::read(path).unwrap().as_slice()).read_to_string(&mut text).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    let mut counts: BTreeMap<&str, [usize; 2]> = BTreeMap::new();
    let mut first = Vec::new();
    for (w, walk) in file["walks"].as_array().unwrap().iter().enumerate() {
        let bones: Vec<_> = walk["bones"].as_array().unwrap().iter().map(|b| b.as_str().unwrap()).collect();
        let mut c = BoneCollections::default();
        for (s, step) in walk["steps"].as_array().unwrap().iter().enumerate() {
            let what = step["do"].as_str().unwrap();
            let a = &step["args"];
            let index = |n: usize| a[n].as_i64().and_then(|i| usize::try_from(i).ok());
            let id = |c: &BoneCollections, n: usize| -> Option<CollectionId> { c.at(index(n)?) };
            let on = a[1].as_i64() == Some(1);
            let mut returned = true;
            if what == "new" {
                c.add(a[0].as_str().unwrap(), index(1));
            } else if what == "active" {
                c.set_active_index(index(0));
            } else {
                let one = id(&c, 0).unwrap();
                match what {
                    "remove" => returned = c.remove(one),
                    "move" => _ = c.move_to_index(index(0).unwrap(), index(1).unwrap()),
                    "number" => _ = c.child_number_set(one, index(1)),
                    "parent" => {
                        let (from, to) = (index(0).unwrap(), index(1));
                        // `rna_BoneCollection_parent_set`.
                        if !to.is_some_and(|t| t == from || c.is_descendant_of(from, t)) {
                            c.move_to_parent(from, None, c.find_parent_index(from), to);
                        }
                    }
                    "name" => drop(c.set_name(one, a[1].as_str().unwrap())),
                    "visible" => c.set_visible(one, on),
                    "solo" => c.set_solo(one, on),
                    "expanded" => c.find_mut(one).unwrap().set_expanded(on),
                    "assign" => returned = c.assign(one, index(1).unwrap()) == (a[2] == 1),
                    "unassign" => returned = c.unassign(one, index(1).unwrap()) == (a[2] == 1),
                    _ => panic!("{what}"),
                }
            }
            let members: Vec<Vec<_>> = c.iter().map(|(_, one)| one.bones.iter().map(|&b| bones[b]).collect()).collect();
            let names =
                |ids: &[CollectionId]| -> Vec<_> { ids.iter().map(|&i| c.find(i).unwrap().name.clone()).collect() };
            let of: Vec<_> = (0..bones.len()).map(|b| names(c.of_bone(b))).collect();
            let n = counts.entry(what).or_default();
            for (part, ours, theirs) in [
                ("returned", json!(returned), &json!(true)),
                ("tree", dump(&c), &step["colls"]),
                ("members", json!(members), &step["members"]),
                ("collections of bones", json!(of), &step["of"]),
            ] {
                n[1] += 1;
                if ours != *theirs {
                    n[0] += 1;
                    if first.len() < 4 {
                        first.push(format!("walk {w} step {s} {what} {a} {part}:\n ours {ours}\n theirs {theirs}"));
                    }
                }
            }
        }
    }
    first.iter().for_each(|f| println!("{f}"));
    for (what, [bad, all]) in &counts {
        println!("bone collections {what}: {bad} of {all} differ");
    }
    assert_eq!(counts.len(), 12);
    assert_eq!(counts.values().map(|n| n[0]).sum::<usize>(), 0);
}
