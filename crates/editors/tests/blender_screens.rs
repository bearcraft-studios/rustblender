// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The window's layout against Blender's own: `tools/dump_screens.py` has Blender 5.3.1 lay out
//! files at several sizes and run random splits, joins, swaps, drags and so on; here the same
//! steps run on our side and every number is compared.
//!
//! `BC_SCREENS=a.jsonl;b.jsonl` adds bigger runs that are not committed, and `BC_SCREENS_REPORT=1`
//! prints the counts.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use blenloader::BlendFile;
use editors::screen::{edit, geometry, ops, query};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use windowmanager::screen::{AreaRef, AzEdge, AzoneKind, ScreenState};
use windowmanager::{ARegion, Context, WindowId, read, userdef};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A file with its window, as it is opened.
fn open(name: &str) -> (Context, WindowId) {
    let folder = if name == "startup.blend" { "assets" } else { "tests/data" };
    let path = root().join(folder).join(name);
    let file = BlendFile::open(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let (file, _) = read::open_ui_file(file).unwrap();
    let mut ctx = editors::new_context();
    assert!(ctx.read_ui(&file), "{name}: no interface");
    let win = ctx.window.unwrap();
    (ctx, win)
}

fn int(v: &Value) -> i64 {
    v.as_i64().unwrap_or_else(|| panic!("not a number: {v}"))
}

fn arg(s: &[Value], n: usize) -> i32 {
    int(&s[n]) as i32
}

fn area_at(ctx: &Context, win: WindowId, n: i32) -> windowmanager::screen::AreaId {
    ctx.screen_area_at(win, n as usize).expect("an area the original has")
}

/// Runs a step. `true` when it laid the window out itself, which must then not be done again: a
/// region of no size of its own gets one the first time, rounded, and scaling that up again may
/// give a pixel more. Blender lays out once too.
fn step(ctx: &mut Context, win: WindowId, s: &[Value]) -> bool {
    let kind = s[0].as_str().unwrap();
    let user = ctx.user;
    match kind {
        "size" => {
            let w = ctx.windows.get_mut(win).unwrap();
            (w.sizex, w.sizey) = (arg(s, 1), arg(s, 2));
            ctx.user.ui_scale = s[3].as_f64().unwrap() as f32;
            userdef::set_dpi(&mut ctx.user, 96.0, 1.0);
        }
        "workspace" => {
            let mut names: Vec<_> = ctx.workspaces.iter_ids().map(|(id, w)| (w.name.clone(), id)).collect();
            names.sort_by(|a, b| a.0.cmp(&b.0));
            return edit::workspace_change(ctx, win, names[arg(s, 1) as usize].1);
        }
        "split" => {
            let area = area_at(ctx, win, arg(s, 1));
            let axis = if s[2].as_str() == Some("h") { geometry::Axis::Horizontal } else { geometry::Axis::Vertical };
            let fac = s[3].as_f64().unwrap() as f32;
            let (w, screen) = ctx.window_and_screen(win).unwrap();
            edit::area_split(&user, w, screen, area, axis, fac);
        }
        "join" => {
            let (a, b) = (area_at(ctx, win, arg(s, 1)), area_at(ctx, win, arg(s, 2)));
            let (w, screen) = ctx.window_and_screen(win).unwrap();
            edit::area_join(&user, w, screen, a, b);
            edit::join_cleanup(screen);
        }
        "close" => {
            let a = area_at(ctx, win, arg(s, 1));
            let (w, screen) = ctx.window_and_screen(win).unwrap();
            edit::area_close(&user, w, screen, a);
        }
        "swap" => {
            let (a, b) = (area_at(ctx, win, arg(s, 1)), area_at(ctx, win, arg(s, 2)));
            edit::area_swapspace(ctx, win, AreaRef::Screen(a), AreaRef::Screen(b));
        }
        "type" => {
            let a = area_at(ctx, win, arg(s, 1));
            edit::area_newspace(ctx, win, AreaRef::Screen(a), arg(s, 2) as i8);
        }
        "toggle" | "flip" | "region_size" => {
            let a = AreaRef::Screen(area_at(ctx, win, arg(s, 1)));
            let r = ctx.area(win, a).unwrap().regionbase.id_at(arg(s, 2) as usize).unwrap();
            match kind {
                "toggle" => edit::region_toggle_hidden(ctx, win, a, r),
                "flip" => edit::region_flip(ctx, win, a, r),
                _ => {
                    let r = ctx.region_mut(win, a, r).unwrap();
                    (r.sizex, r.sizey) = (arg(s, 3) as i16, arg(s, 4) as i16);
                }
            }
        }
        "full" => {
            let a = area_at(ctx, win, arg(s, 1));
            let state = if arg(s, 2) == 1 { ScreenState::Maximized } else { ScreenState::Full };
            return edit::screen_state_toggle(ctx, win, a, state).is_some();
        }
        "move" => {
            if let Some(m) = ops::AreaMove::start(ctx, win, [arg(s, 1), arg(s, 2)], false, false) {
                m.apply(ctx, arg(s, 3));
                m.finish(ctx);
            }
        }
        "merge" => {
            edit::edge_merge(ctx, win, [arg(s, 1), arg(s, 2)]);
        }
        "quad" => {
            let a = AreaRef::Screen(area_at(ctx, win, arg(s, 1)));
            let r = ctx.area(win, a).unwrap().regionbase.id_at(arg(s, 2) as usize).unwrap();
            edit::region_quadview(ctx, win, a, r);
        }
        _ => panic!("unknown step {kind}"),
    }
    false
}

fn region_row(r: &ARegion) -> Vec<i64> {
    let w = &r.winrct;
    [
        i32::from(r.regiontype),
        i32::from(r.alignment),
        i32::from(r.flag),
        i32::from(r.sizex),
        i32::from(r.sizey),
        i32::from(r.overlap),
        w.xmin,
        w.xmax,
        w.ymin,
        w.ymax,
    ]
    .map(i64::from)
    .to_vec()
}

fn view_row(r: &ARegion) -> Vec<f64> {
    let v = &r.v2d;
    let mut out = vec![f64::from(v.scroll), f64::from(v.flag)];
    for b in [&v.vert, &v.hor] {
        out.extend([b.xmin, b.xmax, b.ymin, b.ymax].map(f64::from));
    }
    for b in [&v.tot, &v.cur] {
        out.extend([b.xmin, b.xmax, b.ymin, b.ymax].map(f64::from));
    }
    out
}

/// Counts of numbers compared and different, by what they say.
#[derive(Default)]
struct Score {
    counts: BTreeMap<&'static str, (usize, usize)>,
    /// The first differences, in words.
    notes: Vec<String>,
}

impl Score {
    fn check(&mut self, what: &'static str, same: bool, say: impl FnOnce() -> String) {
        let c = self.counts.entry(what).or_default();
        c.0 += 1;
        if !same {
            c.1 += 1;
            if self.notes.len() < 60 {
                self.notes.push(say());
            }
        }
    }

    fn differing(&self) -> usize {
        self.counts.values().map(|c| c.1).sum()
    }

    fn line(&self) -> String {
        self.counts.iter().map(|(k, (n, d))| format!("{k} {d}/{n}")).collect::<Vec<_>>().join(", ")
    }
}

fn ints(v: &Value) -> Vec<i64> {
    v.as_array().unwrap().iter().map(int).collect()
}

/// Compares our window with the original's after a step.
fn compare(ctx: &Context, win: WindowId, want: &Value, at: &str, score: &mut Score) {
    let screen = ctx.active_screen(win).unwrap();
    let (verts, edges) = (screen.map.verts.len() as i64, screen.map.edges.len() as i64);
    let wanted = (int(&want["verts"]), int(&want["edges"]));
    score.check("vertices and edges", wanted == (verts, edges), || {
        format!("{at}: {verts} vertices, {edges} edges; Blender has {wanted:?}")
    });
    let areas = ctx.area_refs(win);
    let want_areas = want["areas"].as_array().unwrap();
    score.check("areas", areas.len() == want_areas.len(), || {
        format!("{at}: {} areas, Blender has {}", areas.len(), want_areas.len())
    });
    for (n, (aref, want)) in areas.iter().zip(want_areas).enumerate() {
        let map = ctx.area_map(win, *aref).unwrap();
        let a = ctx.area(win, *aref).unwrap();
        let (v1, v3, t) = (map.vec(a.v1), map.vec(a.v3), &a.totrct);
        let ours = [i32::from(a.is_global()), i32::from(a.spacetype), v1[0], v1[1], v3[0], v3[1]];
        let ours: Vec<i64> = ours.into_iter().chain([t.xmin, t.xmax, t.ymin, t.ymax]).map(i64::from).collect();
        let theirs = ints(&want["a"]);
        score.check("area places", ours == theirs, || format!("{at} area {n}: {ours:?}, Blender {theirs:?}"));
        let want_regions = want["r"].as_array().unwrap();
        score.check("region lists", a.regionbase.len() == want_regions.len(), || {
            format!("{at} area {n}: {} regions, Blender {}", a.regionbase.len(), want_regions.len())
        });
        for (k, (r, want)) in a.regionbase.iter().zip(want_regions).enumerate() {
            let (ours, theirs) = (region_row(r), ints(want));
            score.check("regions", ours == theirs, || {
                format!("{at} area {n} (editor {}) region {k}: {ours:?}, Blender {theirs:?}", a.spacetype)
            });
        }
        if let Some(views) = want.get("v").and_then(Value::as_array) {
            for (k, (r, want)) in a.regionbase.iter().zip(views).enumerate() {
                let ours = view_row(r);
                let theirs: Vec<f64> = want.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
                let same = ours.iter().zip(&theirs).all(|(a, b)| (a - b).abs() <= 0.002 + b.abs() * 1e-6);
                score.check("2D views", same, || {
                    format!("{at} area {n} (editor {}) region {k} view: {ours:?}, Blender {theirs:?}", a.spacetype)
                });
            }
        }
        if let Some(zones) = want.get("z").and_then(Value::as_array) {
            let ours: Vec<Vec<i64>> = a
                .actionzones
                .iter()
                .map(|z| {
                    let region = |id| a.regionbase.position(id).map_or(-1, |p| p as i64);
                    let (kind, region, edge) = match z.kind {
                        AzoneKind::Area => (1, -1, 0),
                        AzoneKind::Region(id, e) => (
                            2,
                            region(id),
                            match e {
                                AzEdge::RightToTopleft => 0,
                                AzEdge::LeftToTopright => 1,
                                AzEdge::TopToBottomright => 2,
                                AzEdge::BottomToTopleft => 3,
                            },
                        ),
                        AzoneKind::RegionQuad(id) => (3, region(id), 0),
                        AzoneKind::Fullscreen(id) => (4, region(id), 0),
                        AzoneKind::Scroll { region: id, horizontal } => (5, region(id), i64::from(horizontal)),
                    };
                    let [x1, y1, x2, y2] = [z.x1, z.y1, z.x2, z.y2].map(i64::from);
                    vec![kind, region, edge, x1, y1, x2, y2]
                })
                .collect();
            let theirs: Vec<Vec<i64>> = zones.iter().map(ints).collect();
            score.check("action zone lists", ours.len() == theirs.len(), || {
                format!("{at} area {n} zones: {ours:?}, Blender {theirs:?}")
            });
            for (ours, theirs) in ours.iter().zip(&theirs) {
                score.check("action zones", ours == theirs, || {
                    format!("{at} area {n} (editor {}) zone {ours:?}, Blender {theirs:?}", a.spacetype)
                });
            }
        }
    }
    for p in want.get("points").and_then(Value::as_array).into_iter().flatten() {
        let p = ints(p);
        let xy = [p[0] as i32, p[1] as i32];
        let ours = under(ctx, win, xy);
        score.check("points", ours == p[2..], || {
            format!("{at} at {xy:?}: area, region, edge, zone {ours:?}, Blender {:?}", &p[2..])
        });
    }
}

/// What is at a point, in the original's numbers.
fn under(ctx: &Context, win: WindowId, xy: [i32; 2]) -> [i64; 4] {
    let target = query::event_target(ctx, win, xy);
    let areas = ctx.area_refs(win);
    let area = target.and_then(|t| areas.iter().position(|a| *a == t.area)).map_or(-1, |n| n as i64);
    let mut region = -1;
    let mut zone = -1;
    if let Some(t) = target {
        let a = ctx.area(win, t.area).unwrap();
        region = t.region.and_then(|id| a.regionbase.position(id)).map_or(-1, |n| n as i64);
        zone = query::actionzone_find_xy(&ctx.user, a, xy)
            .and_then(|z| a.actionzones.iter().position(|o| std::ptr::eq(o, z)))
            .map_or(-1, |n| n as i64);
    }
    let (w, screen) = (ctx.windows.get(win).unwrap(), ctx.active_screen(win).unwrap());
    let edge = match geometry::find_active_edge(&ctx.user, w, screen, xy) {
        Some(geometry::EdgeRef::Screen(e)) => screen.map.edges.position(e).map_or(-1, |n| n as i64),
        Some(geometry::EdgeRef::Global(e)) => w.global_areas.edges.position(e).map_or(-1, |n| 1000 + n as i64),
        None => -1,
    };
    [area, region, edge, zone]
}

/// Runs every line of a dump; one score per file name.
fn run(path: &Path) -> BTreeMap<String, Score> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut scores: BTreeMap<String, Score> = BTreeMap::new();
    for (n, line) in text.lines().enumerate() {
        let run: Value = serde_json::from_str(line).unwrap();
        let name = run["file"].as_str().unwrap().to_owned();
        let (mut ctx, win) = open(&name);
        let score = scores.entry(name.clone()).or_default();
        for (k, want) in run["steps"].as_array().unwrap().iter().enumerate() {
            let s = want["do"].as_array().unwrap();
            if !step(&mut ctx, win, s) {
                edit::screen_refresh(&mut ctx, win);
            }
            let before = score.differing();
            compare(&ctx, win, want, &format!("run {n} step {k} {}", want["do"]), score);
            if score.differing() != before && k + 1 < run["steps"].as_array().unwrap().len() {
                // What follows builds on the difference.
                break;
            }
        }
    }
    scores
}

fn report(title: &str, scores: &BTreeMap<String, Score>) {
    if std::env::var_os("BC_SCREENS_REPORT").is_some() {
        for (name, s) in scores {
            println!("{title} {}: {}", name, s.line());
            for note in &s.notes {
                println!("    {note}");
            }
        }
    }
}

/// The start-up file and the file of the current version: every number the same.
#[test]
fn layouts_equal_blenders() {
    for dump in ["screens_startup.jsonl", "screens_walks.jsonl"] {
        let scores = run(&root().join("tests/data").join(dump));
        report(dump, &scores);
        for (name, s) in &scores {
            assert_eq!(s.differing(), 0, "{dump} {name}: {}\n{}", s.line(), s.notes.join("\n"));
        }
    }
}

/// Every test file. Files before 5.3 differ by the versioning steps that are not ported yet; the
/// numbers may only go down.
#[test]
fn layouts_of_every_version() {
    // Differing checks allowed per file.
    let allowed = |name: &str| match name.get(..4) {
        Some("v280") => 91,
        Some("v293") => 99,
        Some("v306") => 22,
        Some("v402") => 5,
        _ => 0,
    };
    let scores = run(&root().join("tests/data/screens_files.jsonl"));
    report("files", &scores);
    for (name, s) in &scores {
        assert!(s.differing() <= allowed(name), "{name}: {}\n{}", s.line(), s.notes.join("\n"));
    }
}

/// Bigger dumps, when there are any.
#[test]
fn layouts_of_local_dumps() {
    let Ok(list) = std::env::var("BC_SCREENS") else { return };
    let mut failed = String::new();
    for path in list.split(';').filter(|p| !p.is_empty()) {
        let scores = run(Path::new(path));
        report(path, &scores);
        for (name, s) in &scores {
            if s.differing() != 0 {
                failed += &format!("{path} {name}: {}\n{}\n", s.line(), s.notes.join("\n"));
            }
        }
    }
    assert!(failed.is_empty(), "{failed}");
}

/// Saving the start-up file put nobody's folders in it (what Blender's developers left in the
/// original, such as an old Linux home folder, is as they publish it).
#[test]
fn startup_file_carries_no_user_paths() {
    let file = BlendFile::open(root().join("assets/startup.blend")).unwrap();
    let text = String::from_utf8_lossy(file.bytes()).to_lowercase();
    for part in ["users\\", "appdata"] {
        for (at, _) in text.match_indices(part) {
            let around: String = text[at..].chars().take(60).collect();
            assert!(around.contains("public\\blendercraft-tests"), "a user's folder: {around}");
        }
    }
}
