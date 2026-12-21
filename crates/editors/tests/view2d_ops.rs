// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The View2D operators against Blender's own: `tools/view2d_ops_reference.py` has Blender 5.3.1
//! lay out assets/startup.blend at 1920x1080 and call view2d.* operators (their exec) on the
//! Properties editor, its tabs, the Outliner, the timeline and the 3D view's header; here the
//! same calls run on our side and every answer, total and shown rectangle and flag of the area's
//! regions (and the timelines') is compared.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use blenloader::BlendFile;
use editors::interface::view2d;
use editors::interface::view2d_ops::{self as ops, ScrollDir, Target, ZOOMFAC_DEFAULT};
use serde_json::Value;
use std::path::{Path, PathBuf};
use windowmanager::operator::status;
use windowmanager::screen::region_type as rgn;
use windowmanager::space::space_type as st;
use windowmanager::{AreaRef, Context, RegionId, WindowId, read, userdef};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// assets/startup.blend laid out at 1920x1080, scale 1.
fn open() -> (Context, WindowId) {
    let file = BlendFile::open(root().join("assets/startup.blend")).unwrap();
    let (file, _) = read::open_ui_file(file).unwrap();
    let mut ctx = editors::new_context();
    assert!(ctx.read_ui(&file), "no interface");
    let win = ctx.window.unwrap();
    let w = ctx.windows.get_mut(win).unwrap();
    (w.sizex, w.sizey) = (1920, 1080);
    ctx.user.ui_scale = 1.0;
    userdef::set_dpi(&mut ctx.user, 96.0, 1.0);
    editors::screen::edit::screen_refresh(&mut ctx, win);
    (ctx, win)
}

fn space(name: &str) -> u8 {
    match name {
        "PROPERTIES" => st::PROPERTIES,
        "OUTLINER" => st::OUTLINER,
        "DOPESHEET_EDITOR" => st::ACTION,
        "VIEW_3D" => st::VIEW3D,
        _ => panic!("area type {name}"),
    }
}

fn region_kind(name: &str) -> i16 {
    match name {
        "WINDOW" => rgn::WINDOW,
        "HEADER" => rgn::HEADER,
        "NAVIGATION_BAR" => rgn::NAV_BAR,
        "UI" => rgn::UI,
        _ => panic!("region type {name}"),
    }
}

/// The first area of a kind in the screen, and its regions in order.
fn area_of(ctx: &Context, win: WindowId, spacetype: u8) -> (AreaRef, Vec<RegionId>) {
    let area = ctx
        .area_refs(win)
        .into_iter()
        .find(|&a| matches!(a, AreaRef::Screen(_)) && ctx.area(win, a).unwrap().spacetype == spacetype)
        .unwrap();
    (area, ctx.area(win, area).unwrap().regionbase.ids())
}

fn view(ctx: &Context, win: WindowId, (a, r): (AreaRef, RegionId)) -> Vec<f64> {
    let v = &ctx.region(win, a, r).unwrap().v2d;
    let mut out: Vec<f64> =
        [v.tot, v.cur].iter().flat_map(|b| [b.xmin, b.xmax, b.ymin, b.ymax]).map(f64::from).collect();
    out.push(f64::from(v.flag));
    out
}

fn want_view(v: &Value) -> Vec<f64> {
    let mut out: Vec<f64> = (0..2).flat_map(|i| v[i].as_array().unwrap().iter().map(|x| x.as_f64().unwrap())).collect();
    out.push(v[2].as_f64().unwrap());
    out
}

fn prop_int(props: &Value, name: &str) -> i32 {
    props.get(name).and_then(Value::as_i64).unwrap_or(0) as i32
}

fn prop_float(props: &Value, name: &str) -> Option<f32> {
    props.get(name).and_then(Value::as_f64).map(|f| f as f32)
}

/// One call as bpy makes it (the exec), and its answer in bpy's words.
fn call(ctx: &mut Context, t: Target, op: &str, props: &Value, missing: &mut Vec<&'static str>) -> String {
    let poll = match op {
        "reset" => ops::view2d_poll(ctx, t),
        "zoom" | "zoom_in" | "zoom_out" => ops::zoom_poll(ctx, t),
        _ => ops::view_pan_poll(ctx, t),
    };
    if !poll {
        return "poll".into();
    }
    let page = props.get("page").and_then(Value::as_bool).unwrap_or(false);
    let given = [prop_float(props, "zoomfacx"), prop_float(props, "zoomfacy")];
    let ret = match op {
        "scroll_up" => ops::scroll_exec(ctx, t, ScrollDir::Up, page, [0, 0], missing),
        "scroll_down" => ops::scroll_exec(ctx, t, ScrollDir::Down, page, [0, 0], missing),
        "scroll_left" => ops::scroll_exec(ctx, t, ScrollDir::Left, page, [0, 0], missing),
        "scroll_right" => ops::scroll_exec(ctx, t, ScrollDir::Right, page, [0, 0], missing),
        "pan" => ops::pan_exec(ctx, t, prop_int(props, "deltax"), prop_int(props, "deltay"), missing),
        "zoom_in" => {
            let fac = ops::zoomstep_factors(ctx, t, given, ZOOMFAC_DEFAULT);
            ops::zoomstep_exec(ctx, t, None, fac, missing)
        }
        "zoom_out" => {
            let fac = ops::zoomstep_factors(ctx, t, given, -ZOOMFAC_DEFAULT);
            ops::zoomstep_exec(ctx, t, None, fac, missing)
        }
        "zoom" => {
            let delta = [prop_float(props, "deltax").unwrap_or(0.0), prop_float(props, "deltay").unwrap_or(0.0)];
            ops::zoomdrag_exec(ctx, t, delta, true, missing)
        }
        "reset" => ops::reset_exec(ctx, t, 1.0, missing),
        _ => panic!("operator {op}"),
    };
    match ret {
        status::FINISHED => "FINISHED",
        status::PASS_THROUGH => "PASS_THROUGH",
        status::CANCELLED => "CANCELLED",
        _ => "other",
    }
    .into()
}

#[test]
fn view2d_operators_match_blender() {
    let path = root().join("crates/editors/tests/data/view2d_ops.json");
    let data: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let (mut ctx, win) = open();
    let (mut checks, mut differ) = (0, Vec::new());
    let mut missing = Vec::new();
    for case in data["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let (area, ids) = area_of(&ctx, win, space(case["area"].as_str().unwrap()));
        let kind = region_kind(case["region"].as_str().unwrap());
        let region = *ids.iter().find(|&&r| ctx.region(win, area, r).unwrap().regiontype == kind).unwrap();
        let mut watched: Vec<(AreaRef, RegionId)> = ids.iter().map(|&r| (area, r)).collect();
        for a in ctx.area_refs(win) {
            if a != area && matches!(a, AreaRef::Screen(_)) && ctx.area(win, a).unwrap().spacetype == st::ACTION {
                watched.extend(ctx.area(win, a).unwrap().regionbase.ids().into_iter().map(|r| (a, r)));
            }
        }
        assert_eq!(watched.len(), case["regions"].as_array().unwrap().len(), "{name}: regions");
        let saved: Vec<_> = watched.iter().map(|&(a, r)| ctx.region(win, a, r).unwrap().v2d).collect();
        if let Some(tot) = case["tot"].as_array() {
            let user = ctx.user;
            let r = ctx.region_mut(win, area, region).unwrap();
            view2d::tot_rect_set(&user, &mut r.v2d, tot[0].as_i64().unwrap() as i32, tot[1].as_i64().unwrap() as i32);
        }
        let t = Target { win, area, region };
        for (k, step) in case["steps"].as_array().unwrap().iter().enumerate() {
            let what = match step.get("op") {
                Some(op) => {
                    let got = call(&mut ctx, t, op.as_str().unwrap(), &step["props"], &mut missing);
                    let want = step["ret"][0].as_str().unwrap();
                    checks += 1;
                    if got != want {
                        differ.push(format!("{name} step {k} {op}: answered {got}, Blender {want}"));
                    }
                    format!("{op} {}", step["props"])
                }
                None => "as laid out".into(),
            };
            for (n, (&w, want)) in watched.iter().zip(step["views"].as_array().unwrap()).enumerate() {
                let (got, want) = (view(&ctx, win, w), want_view(want));
                checks += 1;
                if got.iter().zip(&want).any(|(g, w)| (g - w).abs() > 2e-3) {
                    differ.push(format!("{name} step {k} ({what}) region {n}: {got:?}, Blender {want:?}"));
                }
            }
        }
        for (&(a, r), v) in watched.iter().zip(saved) {
            ctx.region_mut(win, a, r).unwrap().v2d = v;
        }
    }
    missing.sort_unstable();
    missing.dedup();
    println!("view2d operators: {checks} checks, {} differ; left out: {missing:?}", differ.len());
    for d in differ.iter().take(12) {
        println!("  {d}");
    }
    assert!(differ.is_empty(), "{} of {checks} differ", differ.len());
}
