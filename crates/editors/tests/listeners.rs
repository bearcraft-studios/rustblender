// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! What the listeners do with every notifier, compared with Blender's own (tools/listeners_reference.py).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use bytemuck::Zeroable;
use dna::Ptr;
use editors::outliner::space_outliner;
use editors::screen::listen::{Lookup, area_do_listen, area_listen, region_generic_listen};
use editors::space_view3d::listen as view3d;
use editors::{asset_shelf, space_buttons};
use serde_json::Value;
use windowmanager::notifier::{NC_SPACE, ND_SPACE_OUTLINER, Notifier};
use windowmanager::screen::{ARegion, RegionData, ScrArea, VertId, region_type as rgn};
use windowmanager::space::{SpaceData, SpaceLink, space_type as st};

const SCENE: Ptr = Ptr(100);
const CAMERA: Ptr = Ptr(200);
const CAMERA_DATA: Ptr = Ptr(201);
const LOCAL: Ptr = Ptr(300);

struct Data {
    maybe_empty: bool,
    scene_camera: Ptr,
}

impl Lookup for Data {
    fn scene_camera(&self, scene: Ptr) -> Ptr {
        assert_eq!(scene, SCENE);
        self.scene_camera
    }
    fn object_data(&self, object: Ptr) -> Ptr {
        if object == CAMERA { CAMERA_DATA } else { Ptr::NULL }
    }
    fn local_view_maybe_empty(&self, localvd: Ptr) -> bool {
        assert_eq!(localvd, LOCAL);
        self.maybe_empty
    }
}

/// An area with a window region and a header.
fn area(ctx: &windowmanager::Context, kind: u8, data: SpaceData) -> ScrArea {
    // Any area of the start-up file, with another editor in it.
    let win = ctx.window.unwrap();
    let from = ctx.area_refs(win).into_iter().find_map(|a| ctx.area(win, a)).unwrap();
    let vert: VertId = from.v1;
    let mut a = ScrArea::new(vert, vert, vert, vert, kind);
    let mut space: SpaceLink = from.spacedata.first().unwrap().clone();
    space.data = data;
    a.spacedata.push(space);
    for t in [rgn::WINDOW, rgn::HEADER] {
        let mut r: ARegion = from.regionbase.first().unwrap().copy();
        r.regiontype = t;
        r.data = RegionData::None;
        a.regionbase.push(r);
    }
    a
}

fn clean(a: &mut ScrArea) {
    a.do_refresh = false;
    for r in a.regionbase.iter_mut() {
        (r.runtime.do_draw, r.runtime.do_draw_paintcursor) = (0, 0);
        if let RegionData::View3D(rv3d) = &mut r.data {
            rv3d.rflag &= !16;
        }
    }
    if let Some(SpaceData::Properties(s)) = a.spacedata.first_mut().map(|s| &mut s.data) {
        s.preview = 0;
    }
}

/// The number the reference has for what is tagged.
fn code(a: &ScrArea, of_area: bool) -> i64 {
    let of = |n: usize| i64::from(a.regionbase.at(n).unwrap().runtime.do_draw);
    let window = a.regionbase.at(0).unwrap();
    let mut out = of(0) + i64::from(a.do_refresh) * 64;
    if of_area {
        out += of(1) * 1024;
    } else {
        out += i64::from(window.runtime.do_draw_paintcursor) * 128;
    }
    if let Some(SpaceData::Properties(s)) = a.spacedata.first().map(|s| &s.data) {
        out += i64::from(s.preview) * 512;
    }
    if let RegionData::View3D(rv3d) = &window.data {
        out += i64::from(rv3d.rflag & 16 != 0) * 256;
    }
    out
}

fn view(s: &Value) -> (dna::View3D, dna::RegionView3D) {
    let n = |k: &str, d: i64| s.get(k).map_or(d, |v| v.as_i64().unwrap());
    let (mut v, mut r) = (dna::View3D::zeroed(), dna::RegionView3D::zeroed());
    (v.flag, v.flag2, r.persp) = (n("flag", 0) as i16, n("flag2", 0) as i32, n("persp", 1) as u8);
    let sh = &mut v.shading;
    (sh.r#type, sh.flag) = (n("shading_type", 3) as u8, n("shading_flag", 0) as i16);
    (sh.background_type, sh.use_compositor) =
        (n("shading_background_type", 0) as u8, n("shading_use_compositor", 0) as u8);
    v.localvd = if n("local", 0) != 0 { LOCAL } else { Ptr::NULL };
    (v, r)
}

fn note(category: u64, data: u64, subtype: u64, action: u64, reference: Ptr) -> Notifier {
    Notifier::new((category << 24 | data << 16 | subtype << 8 | action) as u32, reference)
}

#[test]
fn listeners_match_blender() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/startup.blend");
    let mut ctx = editors::new_context();
    assert!(ctx.read_ui(&blenloader::BlendFile::open(path).unwrap()));
    let text = include_str!("data/listeners.json");
    let want: Value = serde_json::from_str(text).unwrap();
    let list = |v: &Value| -> Vec<i64> { v.as_array().unwrap().iter().map(|n| n.as_i64().unwrap()).collect() };
    let data = list(&want["data"]);
    let rows: Vec<Vec<i64>> = want["rows"].as_array().unwrap().iter().map(list).collect();
    let (mut checks, mut tagged, mut wrong) = (0u64, 0u64, Vec::new());
    for c in want["configs"].as_array().unwrap() {
        let (name, s) = (c["listener"].as_str().unwrap(), &c["settings"]);
        let n = |k: &str| s.get(k).map_or(0, |v| v.as_i64().unwrap());
        let (kind, space) = if name.starts_with("outliner") {
            let mut o = dna::SpaceOutliner::zeroed();
            (o.outlinevis, o.lib_override_view_mode) = (n("outlinevis") as i16, n("lib_override_view_mode") as i16);
            o.filter_state = n("filter_state") as u8;
            (st::OUTLINER, SpaceData::Outliner(Box::new(o)))
        } else if name.starts_with("buttons") {
            let mut b = dna::SpaceProperties::zeroed();
            b.mainb = n("mainb") as i16;
            (st::PROPERTIES, SpaceData::Properties(Box::new(b)))
        } else {
            (st::VIEW3D, SpaceData::View3D(Box::new(view(s).0)))
        };
        let mut a = area(&ctx, kind, space);
        if kind == st::VIEW3D {
            a.regionbase.at_mut(0).unwrap().data = RegionData::View3D(Box::new(view(s).1));
        }
        let first = a.regionbase.first_id().unwrap();
        let lookup = Data { maybe_empty: n("local") == 2, scene_camera: Ptr::NULL };
        let of_area = name.ends_with("_area");
        for category in 1..=30u64 {
            let subtypes: &[u64] = match category {
                5 => &[0, 24],
                16 => &[0, 16, 17],
                _ => &[0],
            };
            for subtype in subtypes {
                let hers = c["notes"].get(format!("{category}.{subtype}")).map(list);
                for (i, d) in data.iter().enumerate() {
                    for action in 0..12u64 {
                        let wmn = note(category, *d as u64, *subtype, action, Ptr::NULL);
                        clean(&mut a);
                        let outliner = match &a.spacedata.first().unwrap().data {
                            SpaceData::Outliner(o) => Some(**o),
                            _ => None,
                        };
                        let r = a.regionbase.at_mut(0).unwrap();
                        match name {
                            "outliner_main" => space_outliner::main_region_listener(&outliner.unwrap(), r, &wmn),
                            "outliner_header" => space_outliner::header_region_listener(r, &wmn),
                            "region" => region_generic_listen(r, &wmn),
                            "view3d_main" => view3d::main_region_listener(&mut a, first, &wmn, SCENE, &lookup),
                            "view3d_header" => view3d::header_region_listener(r, &wmn),
                            "view3d_buttons" => view3d::buttons_region_listener(r, &wmn),
                            "asset_shelf_region_listen" => asset_shelf::region_listen(r, &wmn),
                            "asset_shelf_header_region_listen" => asset_shelf::header_region_listen(r, &wmn),
                            "buttons_main" => space_buttons::main_region_listener(r, &wmn),
                            "view3d_area" | "buttons_area" => area_do_listen(&mut a, &wmn),
                            _ => panic!("{name}"),
                        }
                        let hers = hers.as_ref().map_or(0, |h| rows[h[i] as usize][action as usize]);
                        let ours = code(&a, of_area);
                        checks += 1;
                        tagged += u64::from(hers != 0);
                        if ours != hers {
                            wrong.push(format!(
                                "{name} {s} {category}.{d}.{subtype}.{action}: ours {ours}, hers {hers}"
                            ));
                        }
                    }
                }
            }
        }
    }
    for c in want["special"].as_array().unwrap() {
        let n = |i: usize| c[i].as_i64().unwrap();
        let of = |m: dna::View3D, r: dna::RegionView3D| {
            let mut a = area(&ctx, st::VIEW3D, SpaceData::View3D(Box::new(m)));
            a.regionbase.at_mut(0).unwrap().data = RegionData::View3D(Box::new(r));
            clean(&mut a);
            a
        };
        let (mut v, mut r) = view(&Value::Null);
        r.persp = n(1) as u8;
        checks += 1;
        if c[0] == "sync" {
            (v.scenelock, v.localvd) = (n(2) as i16, if n(3) != 0 { LOCAL } else { Ptr::NULL });
            v.camera = if n(4) != 0 { Ptr::NULL } else { CAMERA };
            let mut a = of(v, r);
            let first = a.regionbase.first_id().unwrap();
            let lookup = Data { maybe_empty: false, scene_camera: if n(4) != 0 { CAMERA } else { Ptr::NULL } };
            view3d::main_region_listener(&mut a, first, &note(5, 16, 0, 0, SCENE), SCENE, &lookup);
            let SpaceData::View3D(v) = &a.spacedata.first().unwrap().data else { panic!() };
            let RegionData::View3D(rv3d) = &a.regionbase.at(0).unwrap().data else { panic!() };
            let ours = (code(&a, false), i64::from(!v.camera.is_null()), i64::from(rv3d.persp));
            if ours != (n(5), n(6), n(7)) {
                wrong.push(format!("{c}: {ours:?}"));
            }
            continue;
        }
        v.camera = if n(2) != 0 { CAMERA } else { Ptr::NULL };
        let reference = match c[4].as_str().unwrap() {
            "scene" => SCENE,
            "camera" => CAMERA_DATA,
            _ => Ptr(999),
        };
        let mut a = of(v, r);
        let first = a.regionbase.first_id().unwrap();
        let lookup = Data { maybe_empty: false, scene_camera: Ptr::NULL };
        view3d::main_region_listener(&mut a, first, &note(n(3) as u64, 31, 0, 0, reference), SCENE, &lookup);
        if code(&a, false) != n(5) {
            wrong.push(format!("{c}: {}", code(&a, false)));
        }
    }
    println!("listeners: {checks} checks, {tagged} that tag something, {} differ", wrong.len());
    assert!(checks > 2_000_000 && tagged > 100_000);
    assert!(wrong.is_empty(), "{} differ:\n{}", wrong.len(), wrong[..wrong.len().min(20)].join("\n"));
}

/// Notifiers about one editor reach only that one, or all when they name the screen, as RNA's do.
#[test]
fn a_notifier_about_an_editor_is_for_it_alone() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/startup.blend");
    let mut ctx = editors::new_context();
    assert!(ctx.read_ui(&blenloader::BlendFile::open(path).unwrap()));
    let mut a = area(&ctx, st::OUTLINER, SpaceData::Outliner(Box::new(dna::SpaceOutliner::zeroed())));
    a.spacedata.first_mut().unwrap().address = Ptr(7);
    let lookup = Data { maybe_empty: false, scene_camera: Ptr::NULL };
    for (about, drawn) in [(Ptr(7), true), (Ptr(8), false), (Ptr(50), true), (SCENE, true), (Ptr::NULL, true)] {
        clean(&mut a);
        area_listen(&mut a, &Notifier::new(NC_SPACE | ND_SPACE_OUTLINER, about), Ptr(50), SCENE, &lookup);
        assert_eq!(a.regionbase.iter().any(|r| r.runtime.do_draw != 0), drawn, "{about:?}");
    }
}
