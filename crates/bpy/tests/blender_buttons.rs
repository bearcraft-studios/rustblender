// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The buttons of the start-up file's regions, as Blender's own scripts ask for them, against the
//! buttons Blender itself has there: kind, text, icon, state and place.
//!
//! `tests/data/buttons.json` is made by `tools/draw_ui.py OUT --buttons` with Blender 5.3.1.
//! `BC_BUTTONS=file.json` compares another, and prints all buttons that differ.

#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use blenfont::Fonts;
use bpy::layout::replay;
use bpy::{PanelsOf, Scripts, Shared};
use editors::context::{after_reading, contexts};
use editors::interface::button::{Button, flag};
use editors::interface::panel::{Surroundings, flat, lay_out_all};
use editors::interface::style::{Ui, style_default};
use editors::interface::theme_default::theme_default;
use editors::outliner::lay_out;
use editors::outliner::tree::Store;
use editors::regions::{Lie, Place, header};
use rna::{FileData, Rna};
use serde_json::Value;
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use windowmanager::userdef;

fn root(path: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(path)
}

type Row = (i64, String, i64, i64, [f32; 4]);

/// What can be compared of a button: its state without what only drawing sets.
fn row(b: &Button) -> Row {
    let state = flag::SELECT | flag::DISABLED | flag::INACTIVE | flag::REDALERT | flag::SELECT_DRAW | flag::HAS_ICON;
    // Tools' icons have numbers of ours.
    let icon = if b.icon.is_geometry() {
        9999
    } else if b.has(flag::HAS_ICON) {
        i64::from(b.icon.0)
    } else {
        0
    };
    let r = b.rect;
    (b.kind as i64 + 1, b.drawstr.clone(), icon, b.flag & state, [r.xmin, r.xmax, r.ymin, r.ymax])
}

fn theirs(b: &Value) -> Row {
    let state = flag::SELECT | flag::DISABLED | flag::INACTIVE | flag::REDALERT | flag::SELECT_DRAW | flag::HAS_ICON;
    let at = |i: usize| b[i].as_f64().unwrap() as f32;
    let int = |i: usize| b[i].as_i64().unwrap();
    let icon = if int(2) > 1100 { 9999 } else { int(2) };
    (int(0), b[1].as_str().unwrap().to_owned(), icon, int(3) & state, [at(5), at(6), at(7), at(8)])
}

/// Blender's buttons were read after they were drawn, which cuts a number that is too long for its field; ours
/// are cut in `widgets::clip_number`, which isn't run here.
fn is_same(ours: &Row, theirs: &Row) -> bool {
    const NUM: i64 = 7;
    let is_cut = theirs.0 == NUM && !theirs.1.is_empty() && ours.1.starts_with(&theirs.1);
    let state = |r: &Row| (r.0, r.2, r.3, r.4);
    ours == theirs || (is_cut && state(ours) == state(theirs))
}

/// Blocks with their names and buttons, and what went wrong with how often.
type Laid = (Vec<(String, Vec<Row>)>, Vec<(String, usize)>);

/// The Properties editor's Object tab, its tabs themselves, or the 3D view's tools, in the region's
/// own coordinates.
fn panels_of(p: &Place<'_, '_>, panels: Vec<bpy::PanelSteps>, kind: i64, width: i32) -> Laid {
    let around = Surroundings { overlap: kind == 5, floating: false, tools: kind == 5, tabs: 0 };
    let contents = panels.into_iter().map(bpy::PanelSteps::contents).collect();
    let mut problems = Vec::new();
    let (panels, _) = lay_out_all(p, &around, contents, width, kind == 9, &mut problems);
    let one =
        |p: &&editors::interface::panel::Panel| (p.kind.idname.clone(), p.block.buttons.iter().map(row).collect());
    (flat(&panels).iter().map(one).collect(), problems)
}

/// What the scripts ask for in those panels.
fn asked(scripts: &mut Scripts, data: &Shared, place: editors::context::Context, kind: i64) -> Vec<bpy::PanelSteps> {
    let saved = {
        let data = data.borrow();
        let r = Rna::new(scripts.s.brna, &*data);
        place.region.map_or_else(Vec::new, |region| bpy::session::saved_panels(&r, region))
    };
    let find = |name: &str| saved.iter().find(|s| s.0 == name).map(|s| (s.1, s.2));
    let (space, region) = match kind {
        5 => ("VIEW_3D", "TOOLS"),
        9 => ("PROPERTIES", "NAVIGATION_BAR"),
        _ => ("PROPERTIES", "WINDOW"),
    };
    scripts.panels(place, PanelsOf { space, region, category: None }, &find)
}

/// The modules of the interface's scripts, as the package lists them.
fn modules() -> Vec<String> {
    let text = bpy::bundled::find("bl_ui").unwrap().text;
    let list = text.split_once("_modules = [").unwrap().1.split_once(']').unwrap().0;
    list.split('"').skip(1).step_by(2).map(Into::into).collect()
}

/// Each module and each class for itself, so that one mistake doesn't hide the others.
#[test]
fn every_script_loads_by_itself() {
    let file = blenloader::BlendFile::open(root("assets/startup.blend")).unwrap();
    let (blocks, _) = blenloader::upgrade::upgraded_blocks(&file).unwrap();
    let data: Shared = Rc::new(RefCell::new(FileData::new(&blocks)));
    let find = |name: &str| match name {
        "bl_ui" => Some(python::Source { text: String::new(), is_package: true }),
        _ => bpy::bundled::find(name),
    };
    let mut scripts = Scripts::new(makesrna::blender_rna(), data, find).unwrap_or_else(|e| panic!("{e}"));
    let py = &mut scripts.py;
    let utils = py.import("bpy.utils").map_err(|e| e.to_string()).unwrap();
    let (mut wrong, mut registered) = (Vec::new(), 0);
    let all = modules();
    for name in &all {
        let module = match py.import(&format!("bl_ui.{name}")) {
            Ok(m) => m,
            Err(e) => {
                wrong.push(format!("{name}: {e}"));
                continue;
            }
        };
        let classes = py.attribute(&module, &"classes".into()).and_then(|c| py.iterate(&c));
        for class in classes.map_err(|e| wrong.push(format!("{name}: {e}"))).unwrap_or_default() {
            match py.call_method(&utils, "register_class", &[class]) {
                Ok(_) => registered += 1,
                Err(e) => wrong.push(format!("{name}, registering: {e}")),
            }
        }
    }
    println!("{} modules, {registered} classes", all.len());
    assert_eq!(all.len(), 78);
    assert!(wrong.is_empty(), "{} are wrong:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn headers_are_blenders() {
    let local = std::env::var("BC_BUTTONS").ok();
    let path = local.map_or_else(|| root("crates/bpy/tests/data/buttons.json"), Into::into);
    compare("assets/startup.blend", &path, |_| true);
}

/// The tree of shape keys: fewer than it has rows, and more. tools/make_shape_key_files.py made the files, and
/// shape_keys_*.json has the Properties editor's blocks of `draw_ui.py --buttons`.
#[test]
fn shape_keys_are_blenders() {
    for name in ["few", "many"] {
        let json = root(&format!("crates/bpy/tests/data/shape_keys_{name}.json"));
        compare(&format!("tests/data/v503_shape_keys_{name}.blend"), &json, |block| block == "DATA_PT_shape_keys");
    }
}

/// The buttons in the regions of a file against `path`'s, of the blocks that are wanted.
fn compare(file: &str, path: &Path, is_wanted: fn(&str) -> bool) {
    let file = blenloader::BlendFile::open(root(file)).unwrap();
    let (blocks, _) = blenloader::upgrade::upgraded_blocks(&file).unwrap();
    let user = userdef::factory();
    let mut read = FileData::new(&blocks);
    let preferences = after_reading(&mut read, &user);
    let data: Shared = Rc::new(RefCell::new(read));
    let brna = makesrna::blender_rna();
    let mut scripts = Scripts::new(brna, data.clone(), bpy::bundled::find).unwrap_or_else(|e| panic!("{e}"));
    scripts.s.preferences.set(preferences);
    let start = std::time::Instant::now();
    scripts.load_interface().unwrap_or_else(|e| panic!("{e}"));
    println!("{} classes registered in {:?}", scripts.s.all("Panel").len(), start.elapsed());

    let reference: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();

    let (theme, style, fonts) = (theme_default(), style_default(), Fonts::bundled());
    let places = contexts(&*data.borrow()).unwrap();
    let (mut compared, mut same) = (0, 0);
    for region in &reference {
        let (editor, kind) = (region["editor"].as_i64().unwrap(), region["kind"].as_i64().unwrap());
        // Headers and tool headers, the Properties editor's panels and the Outliner's tree.
        let panels = matches!((editor, kind), (4, 0 | 9) | (1, 5));
        let tree = (editor, kind) == (3, 0);
        if !(panels || tree || matches!(kind, 1 | 12)) || region["blocks"].as_array().unwrap().is_empty() {
            continue;
        }
        let size = [region["size"][0].as_i64().unwrap() as i32, region["size"][1].as_i64().unwrap() as i32];
        // The first of an editor with the kind, or the second bar of the window.
        let nth = region["region"].as_i64().unwrap();
        let of = places.iter().filter(|p| i64::from(p.1) == editor && i64::from(p.2) == kind);
        let Some((place, ..)) = of.clone().nth(if editor == 21 { nth as usize } else { 0 }) else {
            println!("no region for {editor} {kind}");
            continue;
        };
        let name = region["blocks"][0][0].as_str().unwrap();
        *scripts.s.place.borrow_mut() = *place;
        let start = std::time::Instant::now();
        let steps = if panels || tree {
            Vec::new()
        } else {
            let class = scripts.s.class("Header", name).unwrap_or_else(|| panic!("{name} isn't registered"));
            scripts.s.clone().steps(&mut scripts.py, &class, "draw", &[])
        };
        let filled = if panels { asked(&mut scripts, &data, *place, kind) } else { Vec::new() };
        let script = start.elapsed();

        let shared = data.borrow();
        let mut r = Rna::new(brna, &*shared);
        let here = scripts.s.here();
        r.context = Some(editors::context::Reader { c: &here, rna: &r }.pointers());
        let reader = editors::context::Reader { c: place, rna: &r };
        let scene = reader.scene().unwrap();
        let unit = r.main().unwrap().dna::<dna::Scene>(scene).unwrap().unit;
        let area = match reader.member("area").unwrap() {
            Some(editors::context::Member::Pointer(p)) => Some(p),
            _ => None,
        };
        let ui = Ui {
            user: &user,
            theme: &theme,
            style: &style,
            fonts: &fonts,
            spacetype: editor as u8,
            regiontype: kind as i16,
        };
        let start = std::time::Instant::now();
        let lie = Lie::of(r.main().unwrap(), place.region.unwrap());
        let p = Place { ui, rna: &r, unit, area, size, lie, views: Default::default() };
        let view: Vec<f32> = region["view"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect();
        let (blocks, problems) = if panels {
            panels_of(&p, filled, kind, (view[1] - view[0]).round() as i32)
        } else if tree {
            let mut v2d: dna::View2D = bytemuck::Zeroable::zeroed();
            v2d.cur = dna::rctf { xmin: view[0], xmax: view[1], ymin: view[2], ymax: view[3] };
            let mut store = Store::read(r.main().unwrap(), place.space.unwrap());
            let t = lay_out(&p, place, &mut store, &v2d).unwrap();
            (vec![(name.to_owned(), t.block.buttons.iter().map(row).collect())], t.problems)
        } else {
            let laid = header(&p, name, matches!(editor, 21 | 22), |i, at| replay(i, at, &steps));
            (vec![(name.to_owned(), laid.block.buttons.iter().map(row).collect())], laid.problems)
        };
        println!("== {name}: script {script:?}, layout {:?}", start.elapsed());
        for (p, n) in scripts.s.problems.take().iter().chain(&problems) {
            println!("   {n}x {p}");
        }
        let names: Vec<_> = blocks.iter().map(|b| b.0.as_str()).collect();
        let wanted = region["blocks"].as_array().unwrap();
        let wanted_names: Vec<_> = wanted.iter().map(|b| b[0].as_str().unwrap()).collect();
        if names != wanted_names {
            println!("   blocks {names:?}\n  for {wanted_names:?}");
        }
        for block in wanted.iter().filter(|b| is_wanted(b[0].as_str().unwrap())) {
            let want: Vec<_> = block[1].as_array().unwrap().iter().map(theirs).collect();
            let none = Vec::new();
            let ours = blocks.iter().find(|b| Some(b.0.as_str()) == block[0].as_str()).map_or(&none, |b| &b.1);
            compared += want.len().max(ours.len());
            for n in 0..want.len().max(ours.len()) {
                if ours.get(n).zip(want.get(n)).is_some_and(|(a, b)| is_same(a, b)) {
                    same += 1;
                } else {
                    println!("   {n}: {:?}\n  for {:?}", ours.get(n), want.get(n));
                }
            }
        }
    }
    println!("{same} of {compared} buttons are the same");
    assert!(compared > 0);
    assert_eq!(same, compared);
}
