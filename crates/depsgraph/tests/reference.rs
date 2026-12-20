// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Our graphs against Blender's own (`tools/depsgraph_reference.py`): every operation and relation by
//! name, evaluated objects over frames and after edits, what is said to have changed, and the list of
//! objects to draw.
//!
//! `BLENDERCRAFT_GRAPHS=DIR` compares the graphs that `depsgraph_reference.py graphs DIR` wrote there;
//! these aren't in the repository.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use blenkernel::bmain::{IdRef, Main};
use blenkernel::dna_enums::*;
use blenkernel::object_runtime::{OB_VISIBLE_PARTICLES, OB_VISIBLE_SELF};
use depsgraph::parts::Parts;
use depsgraph::{Depsgraph, EvalMode, ObjectIterSettings, Update, UpdateSource};
use dna::{IDProperty, Object, str_of};
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/data")
}

fn json(path: &Path) -> Value {
    let mut bytes = std::fs::read(path).unwrap();
    if path.extension().is_some_and(|e| e == "gz") {
        let mut text = Vec::new();
        flate2::read::GzDecoder::new(&bytes[..]).read_to_end(&mut text).unwrap();
        bytes = text;
    }
    serde_json::from_slice(&bytes).unwrap()
}

/// The differing checks, counted, with the first of each kind to look at.
#[derive(Default)]
struct Differences {
    counts: BTreeMap<String, (usize, usize)>,
    shown: BTreeMap<String, usize>,
    /// What differs, each one.
    all_wrong: Vec<String>,
}

impl Differences {
    fn check(&mut self, kind: &str, is_same: bool, what: impl FnOnce() -> String) {
        let (wrong, all) = self.counts.entry(kind.to_owned()).or_default();
        *all += 1;
        if !is_same {
            *wrong += 1;
            let what = format!("{kind}: {}", what());
            let shown = self.shown.entry(kind.to_owned()).or_default();
            *shown += 1;
            let most = std::env::var("BLENDERCRAFT_SHOW").ok().and_then(|n| n.parse().ok()).unwrap_or(30);
            if *shown <= most {
                println!("  {what}");
            }
            self.all_wrong.push(what);
        }
    }

    fn wrong(&self) -> usize {
        self.counts.values().map(|(wrong, _)| wrong).sum()
    }

    fn print(&self, title: &str) {
        for (kind, (wrong, all)) in &self.counts {
            println!("{title}: {kind}: {wrong} of {all} differ");
        }
    }
}

/// Compares two sorted lists of lines, where the same line can be there many times.
fn compare_lines(d: &mut Differences, kind: &str, ours: &[String], blenders: &Value) {
    let mut count: BTreeMap<&str, i64> = BTreeMap::new();
    let theirs: Vec<&str> = blenders.as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect();
    for l in &theirs {
        *count.entry(l).or_default() += 1;
    }
    for l in ours {
        *count.entry(l).or_default() -= 1;
    }
    for (line, n) in count {
        for _ in 0..n.unsigned_abs() {
            d.check(kind, false, || format!("{} {line}", if n > 0 { "missing" } else { "too many" }));
        }
    }
    for _ in theirs {
        d.check(kind, true, String::new);
    }
}

fn layer_by_name(main: &Main, scene: IdRef, name: &str) -> Option<dna::Ptr> {
    let mut layers = blenkernel::layer::view_layers(main, scene);
    layers.find(|(_, l)| str_of(&l.name) == name).map(|(p, _)| p)
}

fn graph_for(main: &mut Main, name: &str) -> Option<Depsgraph> {
    let scene = main.curscene.unwrap();
    let (mode, name) = match name.strip_prefix("render ") {
        Some(name) => (EvalMode::Render, name),
        None => (EvalMode::Viewport, name),
    };
    let layer = layer_by_name(main, scene, name)?;
    let mut graph = Depsgraph::new(main, scene, layer, mode, Parts::default());
    graph.is_active = mode == EvalMode::Viewport;
    Some(graph)
}

fn compare_graphs(d: &mut Differences, blend: &Path, expected: &Value) {
    let mut main = Main::open(blend).unwrap();
    for (name, theirs) in expected.as_object().unwrap() {
        let graph = graph_for(&mut main, name);
        d.check("view layers", graph.is_some(), || {
            let scene = main.curscene.unwrap();
            let ours = blenkernel::layer::view_layers(&main, scene).map(|(_, l)| str_of(&l.name).into_owned());
            format!("no {name} in {}: {:?}", name_of(&main, scene), ours.collect::<Vec<_>>())
        });
        let Some(mut graph) = graph else { continue };
        // What is shown is known once it was evaluated.
        graph.tag_on_visible_update(true);
        graph.update_tagged(&mut main);
        let (operations, relations) = graph.describe(&main);
        compare_lines(d, "operations", &operations, &theirs["operations"]);
        compare_lines(d, "relations", &relations, &theirs["relations"]);
    }
}

fn graphs(name: &str) -> Differences {
    let expected = json(&data_dir().join(format!("{name}.json.gz")));
    let mut d = Differences::default();
    compare_graphs(&mut d, &data_dir().join(format!("{name}.blend")), &expected["graphs"]);
    d.print(name);
    d
}

#[test]
fn graph_of_objects_is_blenders() {
    assert_eq!(graphs("v503_depsgraph").wrong(), 0);
}

/// Relations that can't be made yet: their paths lead through callbacks of RNA that aren't ported, with
/// how often each is missing. Whoever ports one takes its line out: the test fails until then.
const WAIT_FOR_RNA: [(&str, usize); 2] = [
    // `rna_Armature_bones_next`.
    (
        "relations: missing ARArmature|Parameters Component||DRIVER(bones[\"Bone.2\"].bbone_easein) -> \
         OBRig|Bone Component|Bone.2|BONE_SEGMENTS(): Arm Bone -> Driver -> Bone",
        4,
    ),
    // `rna_SequenceEditor_strips_all_begin`.
    (
        "relations: missing SCScene|Parameters Component||DRIVER(sequence_editor.strips_all[\"Color\"].blend_alpha) -> \
         SCScene|Sequencer Component||SEQUENCES_EVAL(): Driver -> Driven Property",
        2,
    ),
];

#[test]
fn graph_of_relations_is_blenders() {
    let mut wrong = graphs("v503_relations").all_wrong;
    for (line, times) in WAIT_FOR_RNA {
        assert_eq!(wrong.iter().filter(|w| *w == line).count(), times, "{line}");
        wrong.retain(|w| w != line);
    }
    assert_eq!(wrong, Vec::<String>::new());
}

#[test]
fn graphs_of_local_files() {
    let Some(dir) = std::env::var_os("BLENDERCRAFT_GRAPHS") else { return };
    let mut total = Differences::default();
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    files.retain(|p| p.extension().is_some_and(|e| e == "gz"));
    files.sort();
    let (mut same, mut refused) = (0, 0);
    for f in &files {
        let expected = json(f);
        let mut d = Differences::default();
        let blend = PathBuf::from(expected["file"].as_str().unwrap());
        if Main::open(&blend).is_err() {
            refused += 1;
            continue;
        }
        compare_graphs(&mut d, &blend, &expected["graphs"]);
        if d.wrong() == 0 {
            same += 1;
        } else {
            d.print(&f.file_stem().unwrap().to_string_lossy());
        }
        for (kind, (wrong, all)) in d.counts {
            let t = total.counts.entry(kind).or_default();
            *t = (t.0 + wrong, t.1 + all);
        }
    }
    total.print("all");
    println!("{same} of {} files the same, {refused} not opened", files.len());
}

fn floats(hex: &Value) -> Vec<f32> {
    let hex = hex.as_str().unwrap().as_bytes();
    let byte = |p: &[u8]| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap();
    let bytes: Vec<u8> = hex.chunks(2).map(byte).collect();
    bytes.chunks(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect()
}

/// Checks numbers: to the bit, and whether they are as good as the same.
fn compare_floats(d: &mut Differences, kind: &str, ours: &[f32], theirs: &[f32], what: impl Fn() -> String) {
    assert_eq!(ours.len(), theirs.len());
    let near = ours.iter().zip(theirs).all(|(a, b)| (a - b).abs() <= 1e-5 * (1.0 + a.abs().max(b.abs())));
    d.check(kind, near, || format!("{}\n    ours   {ours:?}\n    theirs {theirs:?}", what()));
    let same = ours.iter().zip(theirs).all(|(a, b)| a == b);
    let (wrong, all) = d.counts.entry(format!("{kind}, to the bit")).or_default();
    *all += 1;
    *wrong += usize::from(!same);
}

fn name_of(main: &Main, id: IdRef) -> String {
    main.id(id).unwrap().name.clone()
}

fn object(main: &Main, id: &Value) -> IdRef {
    let id = id.as_str().unwrap();
    main.find_name(id).unwrap_or_else(|| panic!("no {id}"))
}

fn flat(m: &blenlib::Float4x4) -> Vec<f32> {
    m.0.iter().flatten().copied().collect()
}

fn compare_updates(d: &mut Differences, main: &Main, ours: &[Update], theirs: &Value, what: &dyn Fn() -> String) {
    let theirs = theirs.as_array().unwrap();
    // Handlers run once, or not when nothing was tagged.
    let theirs = theirs.first().map_or(&[][..], |l| l.as_array().unwrap());
    let line = |u: &Update| {
        let name = name_of(main, u.id);
        format!("{name} {} {} {}", u.is_updated_transform, u.is_updated_geometry, u.is_updated_shading)
    };
    let mut ours: Vec<String> = ours.iter().map(line).collect();
    let mut theirs: Vec<String> =
        theirs.iter().map(|u| format!("{} {} {} {}", u[0].as_str().unwrap(), u[1], u[2], u[3])).collect();
    let same_order = ours == theirs;
    ours.sort();
    theirs.sort();
    let is_same = ours == theirs;
    d.check("updates", is_same, || {
        let extra: Vec<&String> = ours.iter().filter(|o| !theirs.contains(o)).collect();
        let missing: Vec<&String> = theirs.iter().filter(|o| !ours.contains(o)).collect();
        format!("{}\n    too many {extra:?}\n    missing  {missing:?}", what())
    });
    d.check("order of updates", same_order || !is_same, what);
}

/// The state a step leaves: evaluated objects, originals and what is to be drawn.
#[derive(Default)]
struct State {
    objects: BTreeMap<String, Value>,
    originals: BTreeMap<String, Value>,
    instances: Value,
}

impl State {
    /// Steps have only what changed.
    fn take(&mut self, step: &Value) {
        for (part, list) in [(&mut self.objects, "objects"), (&mut self.originals, "originals")] {
            for (name, v) in step[list].as_object().into_iter().flatten() {
                part.insert(name.clone(), v.clone());
            }
            for name in step[format!("{list}_gone")].as_array().into_iter().flatten() {
                part.remove(name.as_str().unwrap());
            }
        }
        if let Some(i) = step.get("instances") {
            self.instances = i.clone();
        }
    }

    fn compare(&self, d: &mut Differences, main: &Main, graph: &Depsgraph, what: &dyn Fn() -> String) {
        let shown: Vec<IdRef> = graph.visible_ids().filter(|id| main.id(*id).unwrap().data.code == *b"OB").collect();
        d.check("objects in the graph", shown.len() == self.objects.len(), || {
            format!("{}: {} and {}", what(), shown.len(), self.objects.len())
        });
        for (name, theirs) in &self.objects {
            let at = || format!("{} {name}", what());
            let Some(e) = main.find_name(&format!("OB{name}")).and_then(|id| graph.evaluated(id)) else {
                d.check("objects in the graph", false, at);
                continue;
            };
            let ob = e.data.own::<Object>().unwrap();
            compare_floats(d, "world matrices", &flat(&e.object.object_to_world), &floats(&theirs["world"]), at);
            let ours = [&ob.loc[..], &ob.rot, &ob.quat, &ob.scale].concat();
            let values: Vec<f32> = ["loc", "rot", "quat", "scale"].iter().flat_map(|k| floats(&theirs[*k])).collect();
            compare_floats(d, "evaluated values", &ours, &values, at);
            let hide = [ob.visibility_flag & OB_HIDE_VIEWPORT != 0, ob.visibility_flag & OB_HIDE_RENDER != 0];
            let theirs_hide = [theirs["hide"][0].as_bool().unwrap(), theirs["hide"][1].as_bool().unwrap()];
            d.check("hidden", hide == theirs_hide, at);
            for (key, value) in theirs["custom"].as_object().unwrap() {
                let group = e.data.one::<IDProperty>(ob.id.properties).unwrap();
                let (_, p) =
                    e.data.list::<IDProperty>(group.data.group).find(|(_, p)| str_of(&p.name) == *key).unwrap();
                let bits = u64::from(p.data.val as u32) | u64::from(p.data.val2 as u32) << 32;
                let ours = if p.r#type == 1 { f64::from(p.data.val) } else { f64::from_bits(bits) };
                let theirs = value.as_f64().unwrap();
                d.check("custom properties", (ours - theirs).abs() < 1e-5, || {
                    format!("{} {key}: {ours} {theirs}", at())
                });
            }
        }
        for (name, theirs) in &self.originals {
            let ob = main.own::<Object>(main.find_name(&format!("OB{name}")).unwrap()).unwrap();
            let ours = [&ob.loc[..], &ob.rot, &ob.scale].concat();
            compare_floats(d, "written back", &ours, &floats(theirs), || format!("{} {name}", what()));
        }
        let ours: Vec<_> = graph.object_iter(main, ObjectIterSettings::RENDER_ENGINE).collect();
        let theirs = self.instances.as_array().unwrap();
        let plain = |id: IdRef| name_of(main, id)[2..].to_owned();
        let lists = [
            ours.iter().map(|o| (plain(o.ob), o.dupli.as_ref().map(|d| plain(d.0)))).collect::<Vec<_>>(),
            theirs.iter().map(|t| (t[0].as_str().unwrap().to_owned(), t[1].as_str().map(str::to_owned))).collect(),
        ];
        let is_same = lists[0] == lists[1];
        d.check("draw lists", is_same, || {
            let first = lists[0].iter().zip(&lists[1]).position(|(a, b)| a != b);
            let at = first.map(|i| (i, &lists[0][i], &lists[1][i]));
            format!("{}: {} and {}, first {at:?}", what(), lists[0].len(), lists[1].len())
        });
        if !is_same {
            return;
        }
        for (o, t) in ours.iter().zip(theirs) {
            let at = || format!("{} {} of {}", what(), t[0], t[1]);
            compare_floats(d, "drawn matrices", &flat(&o.object_to_world), &floats(&t[2]), at);
            let shown = [o.visibility & OB_VISIBLE_SELF != 0, o.visibility & OB_VISIBLE_PARTICLES != 0];
            d.check("drawn parts", shown == [t[6].as_bool().unwrap(), t[7].as_bool().unwrap()], at);
            if let Some((_, dupli)) = &o.dupli {
                d.check("random ids", u64::from(dupli.random_id) == t[3].as_u64().unwrap(), at);
                let ids: Vec<i64> = t[4].as_array().unwrap().iter().map(|i| i.as_i64().unwrap()).collect();
                d.check("persistent ids", dupli.persistent_id.map(i64::from)[..] == ids[..], || {
                    format!("{}: {:?} and {ids:?}", at(), dupli.persistent_id)
                });
                let place = [&dupli.orco[..], &dupli.uv].concat();
                compare_floats(d, "places on instancers", &place, &floats(&t[5]), at);
            }
        }
    }
}

fn values(name: &str) -> usize {
    let expected = json(&data_dir().join(format!("{name}.json.gz")));
    let mut main = Main::open(&data_dir().join(format!("{name}.blend"))).unwrap();
    let scene = main.curscene.unwrap();
    let first = blenkernel::layer::view_layers(&main, scene).next().unwrap().0;
    let mut graph = Depsgraph::new(&main, scene, first, EvalMode::Viewport, Parts::default());
    graph.is_active = true;
    // As after opening a file.
    graph.tag_on_visible_update(true);
    graph.update_tagged(&mut main);
    let mut d = Differences::default();
    let mut state = State::default();
    for (n, step) in expected["values"].as_array().unwrap().iter().enumerate() {
        let what = || format!("step {n} {} {} {}", step["do"], step["id"], step["frame"]);
        let tag = |main: &mut Main, graph: &mut Depsgraph, id: IdRef, flags: u32| {
            graph.id_tag_update(main, id, flags, UpdateSource::UserEdit);
            graph.update_tagged(main)
        };
        let updates = match step["do"].as_str().unwrap() {
            "start" => None,
            "frame" => {
                main.scene_frame_set(scene, step["frame"].as_f64().unwrap() as f32);
                Some(graph.update_for_newframe(&mut main))
            }
            "tag" => {
                let id = object(&main, &step["id"]);
                let flags = match step["refresh"].as_str().unwrap() {
                    "OBJECT" => ID_RECALC_TRANSFORM,
                    "DATA" => ID_RECALC_GEOMETRY,
                    "TIME" => ID_RECALC_ANIMATION,
                    _ => 0,
                };
                Some(tag(&mut main, &mut graph, id, flags))
            }
            "location" => {
                let id = object(&main, &step["id"]);
                let loc = floats(&step["value"]);
                main.modify::<Object>(id, |ob| ob.loc.copy_from_slice(&loc));
                Some(tag(&mut main, &mut graph, id, ID_RECALC_TRANSFORM))
            }
            "hide_viewport" => {
                let id = object(&main, &step["id"]);
                let hide = step["value"].as_bool().unwrap();
                main.modify::<Object>(id, |ob| {
                    ob.visibility_flag &= !OB_HIDE_VIEWPORT;
                    ob.visibility_flag |= if hide { OB_HIDE_VIEWPORT } else { 0 };
                });
                // `rna_Object_hide_update`.
                depsgraph::collection_sync_remap(&mut main, &mut [&mut graph]);
                graph.id_tag_update(&mut main, id, ID_RECALC_SYNC_TO_EVAL, UpdateSource::UserEdit);
                graph.tag_relations_update(&mut main);
                Some(graph.update_tagged(&mut main))
            }
            other => panic!("{other}"),
        };
        if let Some(updates) = updates {
            compare_updates(&mut d, &main, &updates, &step["updates"], &what);
        }
        if step.get("objects").is_some() {
            state.take(step);
            state.compare(&mut d, &main, &graph, &what);
        }
    }
    d.print(name);
    d.counts.iter().filter(|(k, _)| !k.ends_with("to the bit")).map(|(_, (wrong, _))| wrong).sum()
}

#[test]
fn values_over_frames_and_edits_are_blenders() {
    assert_eq!(values("v503_depsgraph"), 0);
}
