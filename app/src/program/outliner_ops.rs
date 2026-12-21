// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! The Outliner's operators as the program registers them (`outliner_operatortypes`): clicking
//! selects and activates (`outliner.item_activate`), the arrows open and close lines, also by
//! dragging over them (`outliner.item_openclose`), and the line under the pointer lights up
//! (`outliner.highlight_update`). Their work is in `editors::outliner::select`.
//!
//! The selection reaches the 3D view by `sync_display_selection`, until the depsgraph takes
//! `ID_RECALC_SELECT` from the file's data: the drawn objects take their marks by name, so
//! instances of the active object are drawn active too.

use super::{Content, Program, RegionKey, Shown};
use editors::outliner::Pick;
use editors::outliner::select::{self, Activate, Places, Select};
use editors::outliner::tree::store_flag;
use rna::RnaData;
use std::collections::HashMap;
use windowmanager::event::Event;
use windowmanager::event_types::{KM_RELEASE, LEFTMOUSE, MOUSEMOVE};
use windowmanager::handlers::HandlerContext;
use windowmanager::operator::{Operator, OperatorType, OperatorTypes, PropDef, PropDefault, otype_flag, status};
use windowmanager::screen::region_type as rgn;
use windowmanager::space::space_type as st;

/// `ED_operator_outliner_active`.
fn outliner_active(p: &Program) -> bool {
    p.ctx.area.and_then(|a| p.ctx.area(p.win, a)).is_some_and(|a| a.spacetype == st::OUTLINER)
}

/// `ED_operator_region_outliner_active`.
fn region_outliner_active(p: &Program) -> bool {
    let (Some(a), Some(r)) = (p.ctx.area, p.ctx.region) else { return false };
    outliner_active(p) && p.ctx.region(p.win, a, r).is_some_and(|r| r.regiontype == rgn::WINDOW)
}

impl Program {
    /// The Outliner in context and a place of the window in its view (`view2d_region_to_view`).
    fn outliner_view(&self, xy: [i32; 2]) -> Option<(RegionKey, [f32; 2])> {
        let key = (self.ctx.area?, self.ctx.region?);
        let Some(Shown { content: Content::Tree(_), offset, .. }) = self.shown.get(&key) else { return None };
        let r = self.ctx.region(self.win, key.0, key.1)?;
        Some((key, [(xy[0] - r.winrct.xmin) as f32 - offset[0], (xy[1] - r.winrct.ymin) as f32 - offset[1]]))
    }

    fn outliner_pick(&self, key: RegionKey, at: [f32; 2]) -> Option<Pick> {
        let unit = windowmanager::userdef::unit(&self.ctx.user);
        let Some(Shown { content: Content::Tree(t), .. }) = self.shown.get(&key) else { return None };
        t.pick(at, unit)
    }

    /// The 3D view draws the view layer's selection and active object as they are now.
    fn sync_display_selection(&mut self, layer: rna::DataPtr) {
        let data = self.data.borrow();
        let main: &dyn RnaData = &*data;
        let name = |ob: rna::DataPtr| {
            main.dna::<dna::ID>(ob).map(|id| dna::str_of(id.name.get(2..).unwrap_or_default()).into_owned())
        };
        let Ok(vl) = main.dna::<dna::ViewLayer>(layer) else { return };
        let basact = main.find(layer, vl.basact).filter(|_| !vl.basact.is_null());
        let ob = basact.and_then(|b| main.dna::<dna::Base>(b).ok().map(|d| (b, d.object)));
        let active = ob.and_then(|(b, o)| main.find(b, o).filter(|_| !o.is_null()));
        let mut selected = HashMap::new();
        for base in editors::context::list_items(main, layer, &vl.object_bases) {
            let Ok(b) = main.dna::<dna::Base>(base) else { continue };
            let Some(ob) = main.find(base, b.object).filter(|_| !b.object.is_null()) else { continue };
            if let Ok(n) = name(ob) {
                selected.insert(n, b.flag & 1 != 0);
            }
        }
        let active = active.and_then(|a| name(a).ok());
        for o in &mut self.display.objects {
            if let Some(s) = selected.get(&o.name) {
                o.selected = *s;
            }
            o.active = active.as_deref() == Some(o.name.as_str());
        }
        drop(data);
        self.display_changed = true;
    }

    /// The names of the selected objects, the active one and the active collection, for the log.
    fn selection_text(&self) -> String {
        let names: Vec<_> = self.display.objects.iter().filter(|o| o.selected).map(|o| o.name.as_str()).collect();
        let active = self.display.objects.iter().find(|o| o.active).map_or("-", |o| o.name.as_str());
        format!("selected {names:?}, active {active}")
    }
}

fn activate_invoke(p: &mut Program, op: &mut Operator, e: &Event) -> i32 {
    let how = Activate {
        extend: op.boolean("extend"),
        extend_range: op.boolean("extend_range"),
        deselect_all: op.boolean("deselect_all"),
        recurse: op.boolean("recurse"),
    };
    // `WM_event_drag_start_mval`: a click is where it was pressed.
    let Some((key, at)) = p.outliner_view(e.xy) else { return status::CANCELLED };
    let pick = p.outliner_pick(key, at);
    let space = p.place(key).space;
    let unit = windowmanager::userdef::unit(&p.ctx.user);
    let Program { shown, trees, data, .. } = &mut *p;
    let (Some(Shown { content: Content::Tree(t), .. }), Some(store), Some(space)) =
        (shown.get(&key), trees.get_mut(&key), space)
    else {
        return status::CANCELLED;
    };
    let places = Places { in_columns: t.in_columns(at[0]), in_mode_column: t.in_mode_column(at[0], unit) };
    let mut data = data.borrow_mut();
    let main: &mut dyn RnaData = &mut *data;
    let sync = main.dna::<dna::SpaceOutliner>(space).is_ok_and(|s| s.flag & select::SYNC_SELECT != 0);
    let layer = t.tree.active.view_layer;
    let mut s = Select::new(main, &t.tree, store, sync);
    let ret = s.activate_from_cursor(pick, places, how);
    let (missing, objects, rest) =
        (std::mem::take(&mut s.missing), s.selection_changed, s.collection_changed || s.camera_changed);
    drop(data);
    for m in missing {
        p.not_ported(m);
    }
    if ret & status::FINISHED != 0 {
        p.redraw_region(key, true);
    }
    if objects && let Some(layer) = layer {
        p.sync_display_selection(layer);
        log::info!("outliner.item_activate: {}", p.selection_text());
    }
    if objects || rest {
        // `NC_SCENE | ND_OB_SELECT` and `ND_LAYER`: the Properties editor shows the active object.
        p.tag_all_regions();
    }
    ret
}

/// `OpenCloseData`.
struct OpenClose {
    prev: Option<usize>,
    open: bool,
    x: i32,
}

fn openclose_invoke(p: &mut Program, op: &mut Operator, e: &Event) -> i32 {
    let all = op.boolean("all");
    let xy = if e.val == windowmanager::event_types::KM_PRESS_DRAG { e.prev_press_xy } else { e.xy };
    let Some((key, at)) = p.outliner_view(xy) else { return status::CANCELLED };
    let pick = p.outliner_pick(key, at);
    let Program { shown, trees, .. } = &mut *p;
    let (Some(Shown { content: Content::Tree(t), .. }), Some(store)) = (shown.get(&key), trees.get_mut(&key)) else {
        return status::CANCELLED;
    };
    let Some(pick) = pick.filter(|p| p.in_toggle) else { return status::CANCELLED | status::PASS_THROUGH };
    let Some(e_store) = t.tree.elements.get(pick.row).map(|e| e.store) else { return status::CANCELLED };
    let open = store.flag(e_store) & store_flag::CLOSED != 0
        || (all && select::any_inside(&t.tree, store, pick.row, store_flag::CLOSED));
    select::item_openclose(&t.tree, store, pick.row, open, all);
    let x = t.line_x(pick.row).unwrap_or_default();
    p.redraw_region(key, true);
    if e.kind == LEFTMOUSE && e.val != windowmanager::event_types::KM_PRESS_DRAG {
        return status::FINISHED;
    }
    op.customdata = Some(Box::new(OpenClose { prev: Some(e_store), open, x }));
    status::RUNNING_MODAL
}

fn openclose_modal(p: &mut Program, op: &mut Operator, e: &Event) -> i32 {
    let Some(mut data) = op.customdata.take().and_then(|c| c.downcast::<OpenClose>().ok()) else {
        return status::CANCELLED;
    };
    if e.kind == MOUSEMOVE {
        let Some((key, at)) = p.outliner_view(e.xy) else { return status::CANCELLED };
        let unit = windowmanager::userdef::unit(&p.ctx.user);
        let Program { shown, trees, .. } = &mut *p;
        let mut changed = false;
        if let (Some(Shown { content: Content::Tree(t), .. }), Some(store)) = (shown.get(&key), trees.get_mut(&key)) {
            let row = t.pick(at, unit).map(|p| p.row);
            let here = row.and_then(|r| t.tree.elements.get(r).map(|e| (r, e.store)));
            if let Some((r, s)) = here
                && Some(s) != data.prev
                && t.line_x(r) == Some(data.x)
            {
                select::item_openclose(&t.tree, store, r, data.open, false);
                changed = true;
            }
            data.prev = here.map(|h| h.1);
        }
        if changed {
            p.redraw_region(key, true);
        }
    } else if e.val == KM_RELEASE {
        return status::FINISHED;
    }
    op.customdata = Some(data);
    status::RUNNING_MODAL
}

fn highlight_invoke(p: &mut Program, _: &mut Operator, e: &Event) -> i32 {
    // `ED_screen_area_active` holds: the event system chose this area. Drags of the window
    // manager (`wm->drags`) aren't ported, so there are none.
    let Some((key, at)) = p.outliner_view(e.xy) else { return status::PASS_THROUGH };
    let pick = p.outliner_pick(key, at);
    let Program { shown, trees, .. } = &mut *p;
    let (Some(Shown { content: Content::Tree(t), .. }), Some(store)) = (shown.get_mut(&key), trees.get_mut(&key))
    else {
        return status::PASS_THROUGH;
    };
    let mut changed = select::highlight_update(&t.tree, store, pick);
    // Drawing reads the mark from the line laid out last (`ED_region_tag_redraw_no_rebuild`).
    changed |= t.set_hover(pick.map(|p| p.row));
    if changed {
        p.redraw_region(key, false);
    }
    status::PASS_THROUGH
}

const ACTIVATE_PROPS: &[PropDef] = &[
    PropDef::new("extend", PropDefault::Bool(false)),
    PropDef::new("extend_range", PropDefault::Bool(false)),
    PropDef::new("deselect_all", PropDefault::Bool(false)),
    PropDef::new("recurse", PropDefault::Bool(false)),
];
const OPENCLOSE_PROPS: &[PropDef] = &[PropDef::new("all", PropDefault::Bool(false))];

pub fn register(ots: &mut OperatorTypes<Program>) {
    let mut ot = OperatorType::new("outliner.item_activate", "Select");
    ot.invoke = Some(activate_invoke);
    ot.poll = Some(region_outliner_active);
    ot.flag = otype_flag::REGISTER | otype_flag::UNDO;
    ot.props = ACTIVATE_PROPS;
    ots.append(ot);

    let mut ot = OperatorType::new("outliner.item_openclose", "Open/Close");
    ot.invoke = Some(openclose_invoke);
    ot.modal = Some(openclose_modal);
    ot.poll = Some(region_outliner_active);
    ot.props = OPENCLOSE_PROPS;
    ots.append(ot);

    let mut ot = OperatorType::new("outliner.highlight_update", "Update Highlight");
    ot.invoke = Some(highlight_invoke);
    ot.poll = Some(outliner_active);
    ots.append(ot);
}

/// Clicks in the Outliner against Blender's: `tools/outliner_select_reference.py` has Blender 5.3.1
/// open three files with their interface at 1920x1080 and click in their Outliner (plain, ctrl,
/// shift, on names, icons, arrows, the columns and below the lines) through its own operators;
/// here the same clicks go through the program's events and key map. After each: the selected
/// objects, the active object and collection, the Outliner's view and which lines are marked
/// selected or active.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::super::{window_drawn, window_paint};
    use super::*;
    use blenloader::BlendFile;
    use editors::context::list_items;
    use serde_json::Value;
    use std::path::Path;
    use windowmanager::event_types::{EVT_LEFTCTRLKEY, EVT_LEFTSHIFTKEY, KM_NOTHING, KM_PRESS};
    use windowmanager::{AreaRef, read, userdef};

    fn open(path: &Path) -> Program {
        let file = BlendFile::open(path).unwrap();
        let (file, _) = read::open_ui_file(file).unwrap();
        let (mut ctx, win, own) = crate::ui::read_window(&file, true).unwrap();
        ctx.user.ui_scale = 1.0;
        userdef::set_dpi(&mut ctx.user, 96.0, 1.0);
        let w = ctx.windows.get_mut(win).unwrap();
        (w.sizex, w.sizey) = (1920, 1080);
        editors::screen::edit::screen_refresh(&mut ctx, win);
        Program::new(file, ctx, win, own).unwrap()
    }

    /// What a drawing lays out again: every region but the 3D view's (drawn by the GPU).
    fn lay_out(p: &mut Program) {
        for r in &window_paint(&p.ctx, p.win).regions {
            let fresh = !p.shown.contains_key(&(r.area, r.region));
            if !(r.spacetype == st::VIEW3D && r.regiontype == rgn::WINDOW) && (fresh || r.do_draw != 0) {
                p.region_list(r);
            }
        }
        window_drawn(&mut p.ctx, p.win);
    }

    fn outliner(p: &Program) -> RegionKey {
        let area = p
            .ctx
            .area_refs(p.win)
            .into_iter()
            .find(|&a| matches!(a, AreaRef::Screen(_)) && p.ctx.area(p.win, a).unwrap().spacetype == st::OUTLINER)
            .unwrap();
        let regions = p.ctx.area(p.win, area).unwrap().regionbase.ids();
        let region = regions.into_iter().find(|&r| p.ctx.region(p.win, area, r).unwrap().regiontype == rgn::WINDOW);
        (area, region.unwrap())
    }

    fn click(p: &mut Program, xy: [i32; 2], mods: &str, time: u64) {
        let keys: Vec<_> = [("ctrl", EVT_LEFTCTRLKEY), ("shift", EVT_LEFTSHIFTKEY)]
            .into_iter()
            .filter(|(m, _)| mods.contains(m))
            .map(|(_, k)| k)
            .collect();
        p.event(MOUSEMOVE, KM_NOTHING, xy, "", time);
        for &k in &keys {
            p.event(k, KM_PRESS, xy, "", time);
        }
        p.event(LEFTMOUSE, KM_PRESS, xy, "", time);
        p.event(LEFTMOUSE, KM_RELEASE, xy, "", time + 1);
        for &k in &keys {
            p.event(k, KM_RELEASE, xy, "", time + 1);
        }
    }

    /// The lines by their path of names, depth first, with their marks (1 selected, 2 active).
    fn lines(p: &Program, key: RegionKey) -> Vec<(String, i64)> {
        let Some(Shown { content: Content::Tree(t), .. }) = p.shown.get(&key) else { panic!("no tree") };
        let store = &p.trees[&key];
        let mut out = Vec::new();
        let mut todo: Vec<(usize, String)> = t.tree.roots.iter().rev().map(|&r| (r, String::new())).collect();
        while let Some((at, prefix)) = todo.pop() {
            let e = &t.tree.elements[at];
            let path = format!("{prefix}{}", e.name);
            let flag = store.flag(e.store);
            let mark = i64::from(flag & store_flag::SELECTED != 0) + 2 * i64::from(flag & store_flag::ACTIVE != 0);
            todo.extend(e.children.iter().rev().map(|&c| (c, format!("{path}/"))));
            out.push((path, mark));
        }
        out
    }

    /// The selected objects, the active object and the active collection of the shown view layer.
    fn selection(p: &Program, key: RegionKey) -> (Vec<String>, Option<String>, Option<String>) {
        let Some(Shown { content: Content::Tree(t), .. }) = p.shown.get(&key) else { panic!("no tree") };
        let data = p.data.borrow();
        let main: &dyn RnaData = &*data;
        let id_name = |owner: rna::DataPtr, at: dna::Ptr| {
            let ptr = main.find(owner, at).filter(|_| !at.is_null())?;
            let id = main.dna::<dna::ID>(ptr).ok()?;
            Some(dna::str_of(id.name.get(2..).unwrap_or_default()).into_owned())
        };
        let layer = t.tree.active.view_layer.unwrap();
        let vl = main.dna::<dna::ViewLayer>(layer).unwrap();
        let mut selected = Vec::new();
        for base in list_items(main, layer, &vl.object_bases) {
            let b = main.dna::<dna::Base>(base).unwrap();
            if b.flag & 1 != 0 {
                selected.extend(id_name(base, b.object));
            }
        }
        selected.sort();
        let active = main.find(layer, vl.basact).filter(|_| !vl.basact.is_null());
        let active = active.and_then(|b| id_name(b, main.dna::<dna::Base>(b).ok()?.object));
        let lc = main.find(layer, vl.active_collection).filter(|_| !vl.active_collection.is_null());
        let collection = lc.and_then(|lc| id_name(lc, main.dna::<dna::LayerCollection>(lc).ok()?.collection));
        (selected, active, collection)
    }

    #[test]
    fn outliner_clicks_match_blender() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let want: Value =
            serde_json::from_str(&std::fs::read_to_string(root.join("tests/data/outliner_select.json")).unwrap())
                .unwrap();
        let (mut checks, mut differ) = (0, Vec::new());
        let (mut lines_checked, mut lines_differ) = (0, Vec::new());
        let mut check = |what: String, ok: bool| {
            checks += 1;
            if !ok {
                differ.push(what);
            }
        };
        for f in want["files"].as_array().unwrap() {
            let name = f["file"].as_str().unwrap();
            let mut p = open(&root.join(name));
            lay_out(&mut p);
            let key = outliner(&p);
            let ours: Vec<String> = lines(&p, key).into_iter().map(|(l, _)| l).collect();
            let theirs: Vec<&str> = f["lines"].as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect();
            for n in 0..ours.len().max(theirs.len()) {
                let (o, t) = (ours.get(n).map(String::as_str), theirs.get(n).copied());
                lines_checked += 1;
                if o != t {
                    lines_differ.push(format!("{name} line {n}: ours {o:?}, Blender {t:?}"));
                }
            }
            for (n, step) in f["steps"].as_array().unwrap().iter().enumerate() {
                let what = match step.get("xy") {
                    Some(xy) => {
                        let xy = [xy[0].as_i64().unwrap() as i32, xy[1].as_i64().unwrap() as i32];
                        let mods = step["mods"].as_str().unwrap();
                        click(&mut p, xy, mods, n as u64 * 1000);
                        lay_out(&mut p);
                        format!("{name} click {n} ({} {} {mods})", step["line"], step["part"])
                    }
                    None => format!("{name} before the clicks"),
                };
                let s = &step["state"];
                let (selected, active, collection) = selection(&p, key);
                let text = |v: &Value| v.as_str().map(str::to_owned);
                let want_selected: Vec<String> =
                    s["selected"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_owned()).collect();
                check(format!("{what}: selected {selected:?}, Blender {want_selected:?}"), selected == want_selected);
                check(format!("{what}: active {active:?}, Blender {:?}", s["active"]), active == text(&s["active"]));
                check(
                    format!("{what}: collection {collection:?}, Blender {:?}", s["collection"]),
                    collection == text(&s["collection"]),
                );
                let cur = p.ctx.region(p.win, key.0, key.1).unwrap().v2d.cur;
                let cur = [cur.xmin, cur.xmax, cur.ymin, cur.ymax].map(f64::from);
                let want_cur: Vec<f64> = s["cur"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
                let same = cur.iter().zip(&want_cur).all(|(a, b)| (a - b).abs() < 1e-3);
                check(format!("{what}: view {cur:?}, Blender {want_cur:?}"), same);
                let ours: HashMap<String, i64> = lines(&p, key).into_iter().filter(|(_, m)| *m != 0).collect();
                let theirs: HashMap<String, i64> = s["marks"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|m| (m[0].as_str().unwrap().to_owned(), m[1].as_i64().unwrap()))
                    .collect();
                let mut all: Vec<&String> = ours.keys().chain(theirs.keys()).collect();
                all.sort();
                all.dedup();
                for l in all {
                    let (o, t) = (ours.get(l).copied().unwrap_or(0), theirs.get(l).copied().unwrap_or(0));
                    check(format!("{what}: {l} marked {o}, Blender {t}"), o == t);
                }
            }
        }
        println!("outliner clicks: {checks} checks, {} differ", differ.len());
        for d in &differ {
            println!("  {d}");
        }
        println!("outliner lines: {lines_checked} checks, {} differ", lines_differ.len());
        for d in &lines_differ {
            println!("  {d}");
        }
        assert!(differ.is_empty(), "{} of {checks} differ", differ.len());
        // Not ported: the lines of animation data (`TSE_ANIM_DATA`: actions, drivers and their
        // targets) and the place of an excluded collection among the others, all in
        // v503_depsgraph.blend; every line after the first difference counts.
        assert!(lines_differ.len() <= 119, "{} of {lines_checked} lines differ", lines_differ.len());
    }
}
