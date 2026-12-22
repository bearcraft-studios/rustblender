// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! How many users each ID of the test files has, against `ID.us` in Blender after it read them
//! (`tools/users_reference.py`).

#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use blenloader::BlendFile;
use rna::{FileData, RnaData};
use std::collections::BTreeMap;
use std::path::Path;

type Users = BTreeMap<String, BTreeMap<String, i32>>;

#[test]
fn users_are_blenders() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(here.join("tests/data/users.json")).unwrap();
    let want: BTreeMap<String, Users> = serde_json::from_str(&text).unwrap();
    let (mut checks, mut wrong) = (0, Vec::new());
    for (file, users) in &want {
        let read = BlendFile::open(here.join("../..").join(file)).unwrap();
        let (blocks, _) = blenloader::upgrade::upgraded_blocks(&read).unwrap();
        let mut data = FileData::new(&blocks);
        rna::lib_id::main_id_refcount_recompute(&mut data).unwrap();
        let data: &dyn RnaData = &data;
        for (code, all) in users {
            let code = code.as_bytes();
            let mut ours = BTreeMap::new();
            for at in data.ids([code[0], code[1]]) {
                let id = data.dna::<dna::ID>(at).unwrap();
                ours.insert(dna::str_of(&id.name[2..]).into_owned(), id.us);
            }
            for (name, n) in all {
                checks += 1;
                if ours.get(name) != Some(n) {
                    let code = String::from_utf8_lossy(code);
                    wrong.push(format!("{file} {code} {name}: {n}, ours {:?}", ours.get(name)));
                }
            }
        }
    }
    for w in &wrong {
        println!("USERS {w}");
    }
    println!("users: {checks} checks in {} files, {} differ", want.len(), wrong.len());
    assert!(wrong.is_empty(), "{} differ", wrong.len());
}
