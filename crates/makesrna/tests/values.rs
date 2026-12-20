// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every value read through RNA from a test file, against what the original's Python reads from
//! the same file (`tools/dump_values.py`, Blender 5.3.1).

#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use rna::*;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::mem::offset_of;
use std::time::Instant;

/// A path from an ID to its data leads back to the same data.
#[test]
fn paths_lead_back() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/data/v503_scene.blend");
    let file = blenloader::BlendFile::open(std::path::Path::new(root)).unwrap();
    let (blocks, _) = blenloader::upgrade::upgraded_blocks(&file).unwrap();
    let data = FileData::new(&blocks);
    let rna = Rna::new(makesrna::blender_rna(), &data);
    let scene = rna.id_pointer_create(rna.main().unwrap().ids(*b"SC")[0]).unwrap();
    let engine = rna.path_resolve_property(&scene, "render.fps").unwrap().unwrap();
    assert_eq!(rna.int_get(&engine.ptr, engine.prop.unwrap()).unwrap(), 24);
    let path = rna.path_from_id_to_property(&engine.ptr, engine.prop.unwrap(), None).unwrap().unwrap();
    assert_eq!(path, "render.fps");
    for at in rna.main().unwrap().ids(*b"OB") {
        let ob = rna.id_pointer_create(at).unwrap();
        let x = rna.path_resolve_property(&ob, "location[2]").unwrap().unwrap();
        assert_eq!(x.index, Some(2));
        let back = rna.path_from_id_to_property(&x.ptr, x.prop.unwrap(), x.index).unwrap();
        assert_eq!(back.as_deref(), Some("location[2]"));
        // By letter, past the end, and by another name.
        assert_eq!(rna.path_resolve_property(&ob, "location.z").unwrap().unwrap().index, Some(2));
        assert!(rna.path_resolve_property(&ob, "location[3]").unwrap().is_none());
        assert!(rna.path_resolve_property(&ob, "locations").unwrap().is_none());
    }
}

/// Setting a property changes that member only, within its limits, and asks for what follows.
#[test]
fn values_are_written() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/data/v503_scene.blend");
    let file = blenloader::BlendFile::open(std::path::Path::new(root)).unwrap();
    let (blocks, _) = blenloader::upgrade::upgraded_blocks(&file).unwrap();
    let mut data = FileData::new(&blocks);
    let mut rna = Rna::new_mut(makesrna::blender_rna(), &mut data);
    let at = rna.main().unwrap().ids(*b"CA")[0];
    let camera = rna.id_pointer_create(at).unwrap();
    let t = camera.type_.unwrap();
    let find = |n: &str| makesrna::blender_rna().struct_find_property(t, n).unwrap();
    let before = *rna.dna::<dna::Camera>(&camera).unwrap();
    rna.float_set(&camera, find("lens"), 85.0).unwrap();
    assert_eq!(rna.float_get(&camera, find("lens")).unwrap(), 85.0);
    rna.float_set(&camera, find("lens"), -3.0).unwrap();
    assert_eq!(rna.float_get(&camera, find("lens")).unwrap(), 1.0, "the hard limit");
    rna.float_set(&camera, find("lens"), before.lens).unwrap();
    // A flag, next to the other flags.
    rna.boolean_set(&camera, find("show_passepartout"), false).unwrap();
    let flags = rna.dna::<dna::Camera>(&camera).unwrap().flag;
    assert_eq!(i64::from(before.flag) ^ i64::from(flags), i64::from(makesrna::consts::CAM_SHOWPASSEPARTOUT));
    rna.boolean_set(&camera, find("show_passepartout"), true).unwrap();
    assert!(bytemuck::bytes_of(&before) == bytemuck::bytes_of(rna.dna::<dna::Camera>(&camera).unwrap()));
    // The angle is another view of the lens, 18 mm for 90 degrees on a 36 mm sensor.
    rna.float_set(&camera, find("angle"), std::f32::consts::FRAC_PI_2).unwrap();
    assert!((rna.float_get(&camera, find("lens")).unwrap() - 18.0).abs() < 1e-4);
    rna.property_update(&camera, find("lens")).unwrap();
    assert!(rna.events.iter().any(|e| matches!(e, UpdateEvent::IdTagUpdate { id, .. } if *id == at)));
    assert!(rna.events.iter().any(|e| matches!(e, UpdateEvent::Notifier { .. })));
    // A custom property, and one that doesn't exist.
    let group = rna.struct_idprops_ensure(&camera, false).unwrap();
    let main = rna.main_mut().unwrap();
    let p = idp_new(main, group, "my \"own\"", &IdValue::Float(2.5), 0).unwrap();
    idp_add_to_group(main, group, p).unwrap();
    let r = rna.path_resolve_property(&camera, r#"["my \"own\""]"#).unwrap().unwrap();
    assert_eq!(rna.float_get(&r.ptr, r.prop.unwrap()).unwrap(), 2.5);
    rna.float_set(&r.ptr, r.prop.unwrap(), 7.0).unwrap();
    assert_eq!(rna.float_get(&r.ptr, r.prop.unwrap()).unwrap(), 7.0);
    let path = rna.path_from_id_to_property(&r.ptr, r.prop.unwrap(), None).unwrap();
    assert_eq!(path.as_deref(), Some(r#"["my \"own\""]"#));
    assert!(rna.path_resolve_property(&camera, r#"["other"]"#).unwrap().is_none());
    // Reading only.
    let mut reading = Rna::new(makesrna::blender_rna(), &data);
    assert_eq!(reading.float_set(&camera, find("lens"), 1.0), Err(RnaError::ReadOnly));
}

/// For each file: values that differ, and values behind callbacks that aren't ported with those
/// inside of them. They only go down.
///
/// In the first, what differs is what the original sets while it loads a file, not what is in the
/// file: the users of IDs and whether they have an extra one (65), whether a collection of a view
/// layer shows (2), and that updates of extensions were not looked for (1).
const KNOWN: &[(&str, usize, usize)] =
    &[("v503_scene", 0, 0), ("v503_everything", 0, 0), ("v500_scene", 0, 0), ("v405_scene", 0, 0)];

/// Of the properties the interface's own scripts read (`tools/ui_reads.py`): how many answer as the
/// original does wherever the files have them. It only goes up.
const UI_ANSWERS: usize = 0;

const ITEMS: usize = 4;
const DEPTH: usize = 8;
/// How many items of a collection are looked through for types not seen among the first.
const MOST: usize = 2000;

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n")
}

struct Walk<'a> {
    rna: &'a Rna<'a>,
    out: Vec<(String, Res<String>, Option<PropId>)>,
    seen: HashSet<(String, StructId)>,
}

impl Walk<'_> {
    fn identifier(&self, p: &PointerRna) -> &str {
        p.type_.map_or("", |t| &self.rna.brna.srna(t).identifier)
    }

    fn id_text(&self, p: &PointerRna) -> Res<String> {
        let name = self.rna.main()?.dna::<dna::ID>(p.dna()?)?.name;
        Ok(format!("{}:{}", self.identifier(p), esc(&dna::str_of(&name[2..]))))
    }

    /// An ID that isn't part of another.
    fn is_own_id(&self, p: &PointerRna) -> bool {
        const ID_FLAG_EMBEDDED_DATA: i16 = 1 << 10;
        p.type_.is_some_and(|t| self.rna.brna.struct_is_id(t))
            && p.dna()
                .and_then(|d| self.rna.main()?.dna::<dna::ID>(d))
                .is_ok_and(|i| i.flag & ID_FLAG_EMBEDDED_DATA == 0)
    }

    fn value(&self, ptr: &PointerRna, id: PropId) -> Res<String> {
        let p = self.rna.brna.prop(id);
        fn all<T>(array: bool, v: Vec<T>, one: impl Fn(T) -> String) -> String {
            if array && v.len() > 64 {
                return format!("{} values", v.len());
            }
            v.into_iter().map(one).collect::<Vec<_>>().join(",")
        }
        Ok(match p.type_ {
            PROP_BOOLEAN => all(p.is_array(), self.rna.boolean_get_array(ptr, id)?, |v| i32::from(v).to_string()),
            PROP_INT => all(p.is_array(), self.rna.int_get_array(ptr, id)?, |v| v.to_string()),
            PROP_FLOAT => all(p.is_array(), self.rna.float_get_array(ptr, id)?, |v| format!("{:08x}", v.to_bits())),
            PROP_STRING => esc(&self.rna.string_get(ptr, id)?),
            _ => {
                let items = self.rna.enum_items(ptr, id)?;
                let v = self.rna.enum_get(ptr, id)?;
                if p.flag & PROP_ENUM_FLAG != 0 {
                    let mut on = enum_bitflag_identifiers(&items, v);
                    on.sort_unstable();
                    on.join(",")
                } else {
                    enum_from_value(&items, v).map_or(String::new(), |i| items[i].identifier.to_string())
                }
            }
        })
    }

    /// The items an enum has now, when they aren't those of its definition.
    fn menu(&self, ptr: &PointerRna, id: PropId, defined: &[EnumPropertyItem]) -> Res<Option<String>> {
        let now = self.rna.enum_items(ptr, id)?;
        let names = |i: &[EnumPropertyItem]| -> Vec<String> {
            i.iter().filter(|i| !i.identifier.is_empty()).map(|i| i.identifier.to_string()).collect()
        };
        if names(&now) == names(defined) {
            return Ok(None);
        }
        let text =
            |i: &EnumPropertyItem| format!("{}|{}|{}", i.identifier, esc(i.name.as_deref().unwrap_or("")), i.icon);
        Ok(Some(now.iter().filter(|i| !i.identifier.is_empty()).map(text).collect::<Vec<_>>().join(";")))
    }

    fn walk(&mut self, data: &PointerRna, path: &str, depth: usize) {
        let Some(t) = data.type_ else { return };
        if !self.seen.insert((format!("{:?}", data.data), t)) {
            return;
        }
        let found = self.rna.path_from_id_to_struct(data).map(|p| p.map_or("!".to_owned(), |p| esc(&p)));
        self.out.push((format!("{path}.@path"), found, None));
        for id in self.rna.brna.struct_properties(t) {
            let p = self.rna.brna.prop(id);
            if matches!(&*p.identifier, "rna_type" | "session_uid") || p.flag_internal & PROP_INTERN_BUILTIN != 0 {
                continue;
            }
            let here = format!("{path}.{}", p.identifier);
            if p.flag & PROP_EDITABLE != 0 {
                match self.rna.property_editable(data, id) {
                    Ok(true) => {}
                    Ok(false) => self.out.push((format!("{here}@ro"), Ok("1".into()), Some(id))),
                    Err(e) => self.out.push((format!("{here}@ro"), Err(e), Some(id))),
                }
            }
            if let (PropertyKind::Enum(k), true) = (&p.kind, p.flag & PROP_EDITABLE != 0)
                && k.item_fn.is_some()
                && let Some(menu) = self.menu(data, id, k.items()).transpose()
            {
                self.out.push((format!("{here}@menu"), menu, Some(id)));
            }
            match p.type_ {
                PROP_POINTER => match self.rna.pointer_get(data, id) {
                    Err(e) => self.out.push((here, Err(e), Some(id))),
                    Ok(v) if v.is_null() => self.out.push((here, Ok("None".into()), Some(id))),
                    Ok(v) if self.is_own_id(&v) => self.out.push((here, self.id_text(&v), Some(id))),
                    Ok(v) => {
                        self.out.push((here.clone(), Ok(format!("<{}>", self.identifier(&v))), Some(id)));
                        let is_id = v.type_.is_some_and(|t| self.rna.brna.struct_is_id(t));
                        if (depth < DEPTH && v.owner_id == data.owner_id) || is_id {
                            self.walk(&v, &here, depth + 1);
                        }
                    }
                },
                PROP_COLLECTION => {
                    let n = self.rna.collection_length(data, id);
                    self.out.push((here.clone(), n.map(|n| format!("len {n}")), Some(id)));
                    let mut iter = match self.rna.collection_begin(data, id) {
                        Ok(iter) => iter,
                        Err(e) => {
                            self.out.push((format!("{here}[0]"), Err(e), Some(id)));
                            continue;
                        }
                    };
                    let mut types = HashSet::new();
                    for i in 0..MOST {
                        if !iter.valid {
                            break;
                        }
                        let x = std::mem::take(&mut iter.ptr);
                        if !types.insert(x.type_) && i >= ITEMS {
                            if self.rna.collection_next(&mut iter).is_err() {
                                break;
                            }
                            continue;
                        }
                        let here = format!("{here}[{i}]");
                        if x.is_null() {
                            self.out.push((here, Ok("None".into()), Some(id)));
                        } else if x.type_.is_some_and(|t| self.rna.brna.struct_is_id(t)) {
                            self.out.push((here, self.id_text(&x), Some(id)));
                        } else {
                            self.out.push((here.clone(), Ok(format!("<{}>", self.identifier(&x))), Some(id)));
                            if depth < DEPTH {
                                self.walk(&x, &here, depth + 1);
                            }
                        }
                        if self.rna.collection_next(&mut iter).is_err() {
                            break;
                        }
                    }
                }
                _ => self.out.push((here, self.value(data, id), Some(id))),
            }
        }
    }
}

/// What keeps a value from being reached: the seam nearest above it.
fn hidden_by(ours: &HashMap<String, (Res<String>, Option<PropId>)>, path: &str) -> String {
    let mut at = path;
    while let Some(cut) = at.rfind(['.', '[', '@']) {
        at = &at[..cut];
        match ours.get(at).map(|o| &o.0) {
            Some(Err(e)) => return e.to_string(),
            Some(Ok(v)) => return format!("{}: {v:.60}", at.split('[').next().unwrap_or(at)),
            None => {}
        }
    }
    "nothing above".into()
}

/// What became of a property over all the files.
#[derive(Default, Clone, Copy)]
struct Tally {
    equal: usize,
    different: usize,
    seams: usize,
}

/// What is active in the first window, as in the original without a screen.
fn context(rna: &Rna) -> ContextPointers {
    let main = rna.main().unwrap();
    let mut c = ContextPointers { window_manager: main.ids(*b"WM").first().copied(), ..ContextPointers::default() };
    let at = |p: DataPtr, offset: usize| main.follow(p.offset(offset)).unwrap();
    c.window = c.window_manager.and_then(|w| at(w, offset_of!(dna::wmWindowManager, windows)));
    let Some(window) = c.window else { return c };
    c.scene = at(window, offset_of!(dna::wmWindow, scene));
    c.screen = at(window, offset_of!(dna::wmWindow, screen));
    let wanted = dna::str_of(&main.dna::<dna::wmWindow>(window).unwrap().view_layer_name).into_owned();
    let mut layer = c.scene.and_then(|s| at(s, offset_of!(dna::Scene, view_layers)));
    c.view_layer = layer;
    while let Some(l) = layer {
        if dna::str_of(&main.dna::<dna::ViewLayer>(l).unwrap().name) == wanted {
            c.view_layer = Some(l);
        }
        layer = at(l, 0);
    }
    let base = c.view_layer.and_then(|l| at(l, offset_of!(dna::ViewLayer, basact)));
    c.object = base.and_then(|b| at(b, offset_of!(dna::Base, object)));
    c
}

/// Reads everything in a file and compares it; the counts of what differs and what isn't read.
fn compare(name: &str, tally: &mut HashMap<PropId, Tally>) -> (usize, usize, Vec<String>) {
    let of_crate = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let here = of_crate.join(format!("tests/data/{name}.blend"));
    let blend = if here.exists() { here } else { of_crate.join(format!("../../tests/data/{name}.blend")) };
    let file = blenloader::BlendFile::open(&blend).unwrap();
    let (blocks, _) = blenloader::upgrade::upgraded_blocks(&file).unwrap();
    let mut main = blenloader::bmain::Main::new(file.header.version, file.subversion(), blocks);
    blenloader::versioning::read_legacy_data(&mut main);
    blenloader::versioning::do_versions(&mut main);
    let data = FileData::new(&main.into_blocks());
    let t = Instant::now();
    let mut rna = Rna::new(makesrna::blender_rna(), &data);
    rna.context = Some(context(&rna));
    if t.elapsed().as_micros() > 500 {
        println!("definitions built in {:.1} ms", t.elapsed().as_secs_f64() * 1e3);
    }

    let fixture = std::fs::read(of_crate.join(format!("tests/data/values_{name}.txt.zst"))).unwrap();
    let theirs = String::from_utf8(zstd::decode_all(fixture.as_slice()).unwrap()).unwrap();
    let theirs: Vec<(&str, &str)> = theirs.lines().map(|l| l.split_once('\t').unwrap()).collect();
    assert!(theirs.len() > 10_000, "the reference is cut short");

    let t = Instant::now();
    let mut ours: HashMap<String, (Res<String>, Option<PropId>)> = HashMap::new();
    for &(code, plural) in ID_PLURALS {
        for at in rna.main().unwrap().ids(*code) {
            let ptr = rna.id_pointer_create(at).unwrap();
            let name = dna::str_of(&rna.id::<dna::ID>(&ptr).unwrap().name[2..]).into_owned();
            let mut w = Walk { rna: &rna, out: Vec::new(), seen: HashSet::new() };
            w.walk(&ptr, &format!("{plural}[\"{}\"]", esc(&name)), 0);
            ours.extend(w.out.into_iter().map(|(path, v, prop)| (path, (v, prop))));
        }
    }
    println!("{name}: {} values read in {:.1} ms", ours.len(), t.elapsed().as_secs_f64() * 1e3);

    let (mut equal, mut different, mut seams, mut inside) = (0, Vec::new(), BTreeMap::new(), 0);
    let mut hidden: BTreeMap<String, usize> = BTreeMap::new();
    for (path, want) in &theirs {
        let found = ours.get(*path);
        let mut of = found.and_then(|f| f.1).map(|p| tally.entry(p).or_default());
        match found.map(|f| &f.0) {
            Some(Ok(have)) if have == want => {
                equal += 1;
                of.iter_mut().for_each(|t| t.equal += 1);
            }
            Some(Ok(have)) => {
                different.push(format!("{path}: {want:.160}, ours {have:.160}"));
                of.iter_mut().for_each(|t| t.different += 1);
            }
            Some(Err(e)) => {
                *seams.entry(e.to_string()).or_insert(0usize) += 1;
                of.iter_mut().for_each(|t| t.seams += 1);
            }
            None => {
                inside += 1;
                *hidden.entry(hidden_by(&ours, path)).or_default() += 1;
            }
        }
    }
    // Menus and locks only we have: the original only tells what is unlike the definition.
    let known: HashSet<&str> = theirs.iter().map(|t| t.0).collect();
    let mut extra: Vec<_> =
        ours.iter().filter(|(path, _)| path.contains('@') && !known.contains(path.as_str())).collect();
    extra.sort_unstable_by_key(|e| e.0);
    for (path, (v, prop)) in extra {
        // Only what the original was asked about.
        let Some((of, _)) = path.rsplit_once('@').filter(|(of, _)| known.contains(of)) else { continue };
        let mut t = prop.map(|p| tally.entry(p).or_default());
        match v {
            Ok(v) => {
                different.push(format!("{of}: only ours has {}: {v:.160}", &path[of.len()..]));
                t.iter_mut().for_each(|t| t.different += 1);
            }
            Err(e) => {
                *seams.entry(e.to_string()).or_insert(0usize) += 1;
                t.iter_mut().for_each(|t| t.seams += 1);
            }
        }
    }
    let not_ported: usize = seams.values().sum();
    println!(
        "{name}: {} values: {equal} equal, {} different, {not_ported} behind {} seams, {inside} not reached",
        theirs.len(),
        different.len(),
        seams.len()
    );
    let mut seams: Vec<_> = seams.into_iter().map(|(n, c)| (c, n)).collect();
    seams.sort_unstable_by(|a, b| b.cmp(a));
    for (c, n) in &seams {
        println!("  {c} {n}");
    }
    let mut hidden: Vec<_> = hidden.into_iter().map(|(n, c)| (c, n)).collect();
    hidden.sort_unstable_by(|a, b| b.cmp(a));
    for (c, n) in hidden.iter().take(60) {
        println!("  {c} inside {n}");
    }
    (different.len(), not_ported + inside, different)
}

/// Every property by the struct that defines it, as `tools/ui_reads.py` names them.
fn by_name(brna: &BlenderRna) -> HashMap<String, PropId> {
    let mut out = HashMap::new();
    for s in (0..brna.structs.len()).map(|i| StructId(i as u32)) {
        for id in brna.struct_properties(s) {
            let mut owner = s;
            while let Some(b) = brna.srna(owner).base {
                if brna.struct_find_property(b, &brna.prop(id).identifier) != Some(id) {
                    break;
                }
                owner = b;
            }
            out.insert(format!("{}.{}", brna.srna(owner).identifier, brna.prop(id).identifier), id);
        }
    }
    out
}

#[test]
fn values_are_the_originals() {
    let mut tally = HashMap::new();
    let mut worse = Vec::new();
    for &(name, different, unread) in KNOWN {
        let now = compare(name, &mut tally);
        if now.0 > different || now.1 > unread {
            worse.push(format!(
                "{name} ({}, {}):\n{}",
                now.0,
                now.1,
                now.2.into_iter().take(3000).collect::<Vec<_>>().join("\n")
            ));
        }
    }

    // What the interface reads, over all the files.
    let brna = makesrna::blender_rna();
    let names = by_name(brna);
    let fixture = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/ui_reads.txt.zst")).unwrap();
    let reads = String::from_utf8(zstd::decode_all(fixture.as_slice()).unwrap()).unwrap();
    let (mut all, mut list, mut counts) = (0, String::new(), BTreeMap::new());
    let mut places: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for line in reads.lines() {
        let (what, by) = line.split_once('\t').unwrap();
        if what.ends_with("()") {
            continue;
        }
        all += 1;
        let t = names.get(what).map(|p| tally.get(p).copied().unwrap_or_default());
        let state = match t {
            None => "defined by no one",
            Some(Tally { different: 1.., .. }) => "differs",
            Some(Tally { seams: 1.., .. }) => "not ported",
            Some(Tally { equal: 0, .. }) => "not met in the files",
            Some(_) => "answers",
        };
        *counts.entry(state).or_insert(0usize) += 1;
        list += &format!("{state}\t{line}\n");
        let mut seen = HashSet::new();
        for place in by.split(',').map(|p| p.trim_end_matches('!')) {
            if seen.insert(place) {
                let c = places.entry(place.to_owned()).or_default();
                c.0 += usize::from(state == "answers");
                c.1 += 1;
            }
        }
    }
    println!("of {all} properties the interface reads: {counts:?}");
    for (place, (answer, of)) in places {
        println!("  {place}: {answer} of {of}");
    }
    if let Ok(path) = std::env::var("RNA_UI") {
        std::fs::write(path, list).unwrap();
    }
    assert!(worse.is_empty(), "{}", worse.join("\n"));
    let answers = counts.get("answers").copied().unwrap_or(0);
    assert!(answers >= UI_ANSWERS, "{answers} of the properties the interface reads answer, {UI_ANSWERS} did");
}
