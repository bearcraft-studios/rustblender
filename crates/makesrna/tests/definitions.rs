// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every definition against the original's, as its own Python reports them
//! (`tools/dump_rna.py`, Blender 5.3.1): the count of what differs is the parity number.

#![allow(clippy::unwrap_used)]

use std::collections::{BTreeMap, HashMap};

type Lines<'a> = BTreeMap<&'a str, HashMap<&'a str, &'a str>>;

fn parse<'a>(lines: impl Iterator<Item = &'a str>) -> Lines<'a> {
    lines
        .map(|l| {
            let mut parts = l.split('\t');
            (parts.next().unwrap(), parts.map(|p| p.split_once('=').unwrap()).collect())
        })
        .collect()
}

#[test]
fn definitions_have_no_errors() {
    let brna = makesrna::build();
    assert!(brna.def.errors.is_empty(), "{:#?}", brna.def.errors);
    let (all, seams) = (brna.callbacks(), brna.seams());
    println!("{} of {} callbacks ported", all.len() - seams.len(), all.len());
    if let Ok(path) = std::env::var("RNA_SEAMS") {
        let lines: Vec<_> = seams.iter().map(|(name, uses)| format!("{name}\t{uses}\n")).collect();
        std::fs::write(path, lines.concat()).unwrap();
    }
}

#[test]
fn definitions_are_the_originals() {
    let ours = makesrna::dump::dump(makesrna::blender_rna());
    if let Ok(path) = std::env::var("RNA_DUMP") {
        std::fs::write(path, ours.join("\n") + "\n").unwrap();
    }
    let file = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/rna_v503.txt.zst")).unwrap();
    let theirs = String::from_utf8(zstd::decode_all(file.as_slice()).unwrap()).unwrap();
    let (ours, theirs) = (parse(ours.iter().map(String::as_str)), parse(theirs.lines()));
    assert!(theirs.len() > 20_000, "the reference is cut short: {}", theirs.len());

    let (mut differences, mut unknown) = (Vec::new(), 0);
    for (path, want) in &theirs {
        let Some(have) = ours.get(path) else {
            differences.push(format!("{path}: missing"));
            continue;
        };
        let keys: std::collections::BTreeSet<_> = want.keys().chain(have.keys()).collect();
        for k in keys {
            let (w, h) = (want.get(*k).copied(), have.get(*k).copied());
            unknown += usize::from(h == Some(makesrna::dump::UNKNOWN));
            if w != h && h != Some(makesrna::dump::UNKNOWN) {
                let cut = |s: Option<&str>| s.map(|s| s.chars().take(160).collect::<String>());
                differences.push(format!("{path}: {k}: {:?}, ours {:?}", cut(w), cut(h)));
            }
        }
    }
    differences.extend(ours.keys().filter(|p| !theirs.contains_key(*p)).map(|p| format!("{p}: only ours")));
    let mut by_struct: BTreeMap<&str, usize> = BTreeMap::new();
    for d in &differences {
        *by_struct.entry(d.split(['.', ':']).next().unwrap()).or_default() += 1;
    }
    println!("{} paths, {} differences in {} structs", theirs.len(), differences.len(), by_struct.len());
    println!("not compared: the menus of {unknown} enums whose items are found while the program runs");
    for (s, n) in &by_struct {
        println!("  {s}: {n}");
    }
    let list = differences.iter().take(3000).cloned().collect::<Vec<_>>().join("\n");
    assert!(differences.is_empty(), "{} differences:\n{list}", differences.len());
}
