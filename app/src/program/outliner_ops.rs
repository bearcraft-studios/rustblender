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
