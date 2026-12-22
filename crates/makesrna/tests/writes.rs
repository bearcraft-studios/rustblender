// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every property written through RNA, and what that changes in its data, against what the
//! original's Python writes and then reads (`crates/makesrna/tools/write_values.py`, Blender 5.3.1).

#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

mod common;

use common::{DEPTH, ITEMS, MOST, context, esc, load, value};
use rna::*;
use std::collections::{BTreeMap, HashMap, HashSet};

/// Writes that end differently, and writes behind callbacks that aren't ported. They only go down.
const KNOWN: (usize, usize) = (18, 1067);

/// How many update callbacks the writes ask for that aren't ported: what they would change is
/// missing from the writes that differ, or no one notices. It only goes down.
const UPDATES: usize = 144;

/// Where every struct of an ID is, by the paths of the script.
fn places(rna: &Rna) -> HashMap<String, PointerRna> {
    struct Go<'r, 'a> {
        rna: &'r Rna<'a>,
        out: HashMap<String, PointerRna>,
        seen: HashSet<(String, Option<StructId>)>,
    }
    impl Go<'_, '_> {
        fn is_id(&self, p: &PointerRna) -> bool {
            p.type_.is_some_and(|t| self.rna.brna.struct_is_id(t))
        }

        fn go(&mut self, data: &PointerRna, path: String, depth: usize) {
            let Some(t) = data.type_ else { return };
            if !self.seen.insert((format!("{:?}", data.data), data.type_)) {
                return;
            }
            for id in self.rna.brna.struct_properties(t) {
                let p = self.rna.brna.prop(id);
                let here = format!("{path}.{}", p.identifier);
                if p.identifier == "rna_type" || p.flag_internal & PROP_INTERN_BUILTIN != 0 {
                    continue;
                }
                if p.type_ == PROP_POINTER {
                    let Ok(v) = self.rna.pointer_get(data, id) else { continue };
                    // Another ID is gone into from its own list.
                    let embedded = || {
                        let id = v.dna().and_then(|d| self.rna.main()?.dna::<dna::ID>(d));
                        id.is_ok_and(|i| i32::from(i.flag) & makesrna::consts::ID_FLAG_EMBEDDED_DATA != 0)
                    };
                    let inner = !self.is_id(&v) && depth < DEPTH && v.owner_id == data.owner_id;
                    if !v.is_null() && (inner || self.is_id(&v) && embedded()) {
                        self.go(&v, here, depth + 1);
                    }
                } else if p.type_ == PROP_COLLECTION {
                    let Ok(mut iter) = self.rna.collection_begin(data, id) else { continue };
                    let mut types = HashSet::new();
                    for i in 0..MOST {
                        if !iter.valid {
                            break;
                        }
                        let x = std::mem::take(&mut iter.ptr);
                        let new = types.insert(x.type_);
                        if !x.is_null() && (i < ITEMS || new) && !self.is_id(&x) && depth < DEPTH {
                            self.go(&x, format!("{here}[{i}]"), depth + 1);
                        }
                        if self.rna.collection_next(&mut iter).is_err() {
                            break;
                        }
                    }
                }
            }
            self.out.insert(path, data.clone());
        }
    }
    let mut g = Go { rna, out: HashMap::new(), seen: HashSet::new() };
    for &(code, plural) in ID_PLURALS {
        for at in rna.main().unwrap().ids(*code) {
            let ptr = rna.id_pointer_create(at).unwrap();
            let name = dna::str_of(&rna.id::<dna::ID>(&ptr).unwrap().name[2..]).into_owned();
            g.seen.clear();
            g.go(&ptr, format!("{plural}[\"{}\"]", esc(&name)), 0);
        }
    }
    g.out
}

/// The values of the data's own properties that are numbers, texts and choices.
fn snapshot(rna: &Rna, data: &PointerRna) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for id in rna.brna.struct_properties(data.type_.unwrap()) {
        let p = rna.brna.prop(id);
        let skip = matches!(&*p.identifier, "rna_type" | "session_uid") || p.flag_internal & PROP_INTERN_BUILTIN != 0;
        if !skip && !matches!(p.type_, PROP_POINTER | PROP_COLLECTION) {
            // One that can't be read changes nothing here; `values.rs` counts those.
            out.insert(p.identifier.to_string(), value(rna, data, id).unwrap_or_else(|_| "?".into()));
        }
    }
    out
}

fn unesc(s: &str) -> String {
    let (mut out, mut chars) = (String::new(), s.chars());
    while let Some(c) = chars.next() {
        out.push(match c {
            '\\' => match chars.next() {
                Some('t') => '\t',
                Some('n') => '\n',
                Some(c) => c,
                None => '\\',
            },
            c => c,
        });
    }
    out
}

/// Writes a value as the script wrote it down, and asks for the update the script's assignment
/// asks for; one that isn't ported is noted in `missing`.
fn write(rna: &mut Rna, data: &PointerRna, id: PropId, text: &str, missing: &mut BTreeMap<String, usize>) -> Res<()> {
    write_value(rna, data, id, text)?;
    if let Err(e) = rna.property_update(data, id) {
        *missing.entry(e.to_string()).or_default() += 1;
    }
    Ok(())
}

fn write_value(rna: &mut Rna, data: &PointerRna, id: PropId, text: &str) -> Res<()> {
    let p = rna.brna.prop(id);
    let parts = || text.split(',').filter(|t| !t.is_empty());
    match p.type_ {
        PROP_BOOLEAN => rna.boolean_set_array(data, id, &parts().map(|t| t == "1").collect::<Vec<_>>()),
        PROP_INT => rna.int_set_array(data, id, &parts().map(|t| t.parse().unwrap()).collect::<Vec<_>>()),
        PROP_FLOAT => {
            let bits = |t: &str| f32::from_bits(u32::from_str_radix(t, 16).unwrap());
            rna.float_set_array(data, id, &parts().map(bits).collect::<Vec<_>>())
        }
        PROP_STRING => rna.string_set(data, id, unesc(text).as_bytes()),
        _ => {
            let items = rna.enum_items(data, id)?.into_owned();
            let find = |t: &str| enum_from_identifier(&items, t).map(|i| items[i].value);
            let new = if p.flag & PROP_ENUM_FLAG != 0 {
                parts().filter_map(find).fold(0, |a, b| a | b)
            } else {
                find(text).ok_or(RnaError::WrongType)?
            };
            rna.enum_set(data, id, new)
        }
    }
}

#[test]
fn writes_are_the_originals() {
    let mut data = load("v503_everything");
    let brna = makesrna::blender_rna();
    let mut reading = Rna::new(brna, &data);
    let active = context(&reading);
    reading.context = Some(active);
    let places = places(&reading);
    let mut rna = Rna::new_mut(brna, &mut data);
    rna.context = Some(active);

    let fixture =
        std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/writes_v503_everything.txt.zst")).unwrap();
    let lines = String::from_utf8(zstd::decode_all(fixture.as_slice()).unwrap()).unwrap();
    let (mut equal, mut different, mut seams, mut lost) = (0, Vec::new(), BTreeMap::new(), 0);
    // What the property had before, put back after its last write as the script does.
    let mut before: Option<(&str, &str, PointerRna, PropId, Res<String>)> = None;
    let mut updates = BTreeMap::new();
    for line in lines.lines() {
        let [path, name, new, changed] = line.splitn(4, '\t').collect::<Vec<_>>()[..] else { panic!("{line}") };
        if before.as_ref().is_none_or(|b| (b.0, b.1) != (path, name)) {
            if let Some((_, _, ptr, id, Ok(old))) = before.take() {
                let _ = write(&mut rna, &ptr, id, &old, &mut updates);
            }
            let Some(ptr) = places.get(path) else {
                lost += 1;
                continue;
            };
            let id = brna.struct_find_property(ptr.type_.unwrap(), name).unwrap();
            before = Some((path, name, ptr.clone(), id, value(&rna, ptr, id)));
        }
        let Some((_, _, ptr, id, _)) = &before else { continue };
        let then = snapshot(&rna, ptr);
        if let Err(e) = write(&mut rna, ptr, *id, new, &mut updates) {
            *seams.entry(e.to_string()).or_insert(0usize) += 1;
            continue;
        }
        let now = snapshot(&rna, ptr);
        // Only what can be read on both sides; files don't say how many use an ID.
        let ours: BTreeMap<&str, &str> = now
            .iter()
            .filter(|(k, v)| *k != "users" && then.get(*k) != Some(*v) && *v != "?")
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        let theirs: BTreeMap<&str, &str> = changed
            .split('\u{1f}')
            .filter_map(|c| c.split_once('='))
            .filter(|(k, _)| *k != "users" && now.get(*k).is_some_and(|v| v != "?"))
            .collect();
        if ours == theirs {
            equal += 1;
        } else {
            different.push(format!("{path}.{name} = {new:.60}: {theirs:.100?}, ours {ours:.100?}"));
        }
    }
    let not_ported: usize = seams.values().sum::<usize>() + lost;
    println!(
        "{equal} writes equal, {} different, {not_ported} not possible ({lost} on data not reached)",
        different.len()
    );
    let mut seams: Vec<_> = seams.into_iter().map(|(n, c)| (c, n)).collect();
    seams.sort_unstable_by(|a, b| b.cmp(a));
    for (c, n) in seams.iter().take(400) {
        println!("  {c} {n}");
    }
    for d in &different {
        println!("DIFF {d}");
    }
    for (name, n) in &updates {
        println!("UPDATE {n} {name}");
    }
    println!("WRITES {} {not_ported} {}", different.len(), updates.len());
    assert!(updates.len() <= UPDATES, "{} updates aren't ported: {:?}", updates.len(), updates.keys());
    assert!(
        different.len() <= KNOWN.0 && not_ported <= KNOWN.1,
        "({}, {not_ported}):\n{}",
        different.len(),
        different.join("\n")
    );
}
