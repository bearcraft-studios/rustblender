// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/interface/interface_handlers.cc (v5.3.1): "Button Drag Toggle"
// (drag_toggle_set and what it calls, handler_region_drag_toggle, do_but_ANY_drag_toggle) and the
// part of but_drag_init that begins it.

//! A press on a button that is on or off, held and dragged over others: each one passed becomes
//! like the first. Works for every switch, check box, choice in a row and tab, in regions and in
//! pop-overs.
//!
//! Not ported: the dots that set keyframes (`ButtonDecorator`; a press on them does nothing yet),
//! the undo step and automatic keyframes at the end (`apply_but_undo`, `apply_but_autokey`).

use super::{Content, Program, RegionKey};
use editors::interface::button::{Block, Button, ButtonType, flag};
use editors::interface::drag_toggle::DragToggle;
use editors::interface::property::{button_is_bool, button_is_pushed, button_value_get};
use editors::interface::{panel, view2d};
use windowmanager::event::{Event, action};
use windowmanager::event_types::*;
use windowmanager::handlers::{HandlerContext, event_always_pass};
use windowmanager::rct;
use windowmanager::screen::region_type;

/// The region the button is in (`HandleButtonData::region`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Home {
    Region(RegionKey),
    /// A pop-over, by its place among the open popups.
    Popup(usize),
}

/// Between the press on such a button and the release.
#[derive(Clone)]
pub(super) enum Toggling {
    /// `BUTTON_STATE_WAIT_DRAG`: pressed at a place, not dragged yet.
    Wait { home: Home, but: Box<Button>, start: [i32; 2] },
    /// `handler_region_drag_toggle` runs.
    Drag { home: Home, drag: DragToggle },
}

/// A tab of the top bar: its button has no property here, only the workspace's name.
pub(super) fn is_workspace_tab(b: &Button) -> bool {
    b.kind == ButtonType::Tab && b.link.is_none() && b.operation.is_none() && !b.str.is_empty()
}

/// A place in a region's pixels in a block's units (`window_to_block_fl`), for a block whose origin
/// is at `offset`. `eps`: how far the view is moved for pixels not to be on the edges.
pub(super) fn to_block(block: &Block, offset: [f32; 2], eps: [f32; 2], at: [f32; 2]) -> [f32; 2] {
    [at[0] * block.aspect - offset[0] - eps[0], at[1] * block.aspect - offset[1] - eps[1]]
}

/// `GLA_PIXEL_OFS`: popups are drawn through the window's own matrix (`wmGetProjectionMatrix`).
pub(super) const POPUP_EPS: [f32; 2] = [0.375; 2];

impl Program {
    /// The blocks of a region with where they are in it, and what [`to_block`] needs.
    pub(super) fn blocks(&self, home: Home) -> (Vec<(&Block, [f32; 2])>, [f32; 2]) {
        match home {
            Home::Region(key) => {
                let Some(shown) = self.shown.get(&key) else { return Default::default() };
                let o = shown.offset;
                let all = match &shown.content {
                    Content::Header(b) => vec![(b, o)],
                    Content::Tree(t) => vec![(&t.block, o)],
                    Content::Panels(all, _) => panel::flat(all)
                        .into_iter()
                        .map(|p| (&p.block, [o[0] + p.at[0] as f32, o[1] + p.at[1] as f32]))
                        .collect(),
                };
                (all, shown.eps)
            }
            Home::Popup(n) => (self.popups.get(n).map(|o| (&o.popup.block, [0.0; 2])).into_iter().collect(), POPUP_EPS),
        }
    }

    /// A place of the window in the region's pixels.
    pub(super) fn in_home(&self, home: Home, xy: [i32; 2]) -> Option<[f32; 2]> {
        let r = match home {
            Home::Region((area, region)) => self.ctx.region(self.win, area, region)?.winrct,
            Home::Popup(n) => self.popups.get(n)?.popup.region,
        };
        Some([(xy[0] - r.xmin) as f32, (xy[1] - r.ymin) as f32])
    }

    /// `button_find_mouse_over_ex` with `labeledit`: also of buttons that can't be used now.
    pub(super) fn button_find_mouse_over(&self, home: Home, xy: [i32; 2]) -> Option<&Button> {
        let at = self.in_home(home, xy)?;
        // `region_contains_point_px`.
        let inside = match home {
            Home::Region((area, region)) => {
                let r = self.ctx.region(self.win, area, region)?;
                let mask = &r.v2d.mask;
                rct::isect_pt(&r.winrct, xy)
                    && (mask.xmin == mask.xmax
                        || (rct::isect_pt(mask, at.map(|v| v as i32)) && view2d::mouse_in_scrollers(r, xy).is_none()))
            }
            Home::Popup(n) => rct::isect_pt(&self.popups.get(n)?.popup.region, xy),
        };
        if !inside {
            return None;
        }
        let (blocks, eps) = self.blocks(home);
        // The last block with one wins.
        blocks.into_iter().rev().find_map(|(block, offset)| {
            let at = to_block(block, offset, eps, at);
            block.buttons.iter().rev().find(|b| b.is_interactive(true) && rct::isect_ptf(&b.rect, at))
        })
    }

    /// `drag_toggle_but_is_supported`.
    fn drag_toggle_but_is_supported(&mut self, b: &Button) -> bool {
        if b.has(flag::DISABLED) {
            return false;
        }
        if b.kind == ButtonType::Decorator {
            HandlerContext::not_ported(self, "the dots that set keyframes (button_anim_decorate_cb)");
            return false;
        }
        self.scripts.s.read(|r| button_is_bool(r, b)).unwrap_or(false)
    }

    /// `drag_toggle_but_pushed_state`, from the value as it is now.
    fn drag_toggle_but_pushed_state(&self, b: &Button) -> bool {
        if is_workspace_tab(b) {
            return self
                .ctx
                .windows
                .get(self.win)
                .and_then(|w| self.ctx.workspaces.get(w.workspace?))
                .is_some_and(|w| w.name == b.str);
        }
        let state = self.scripts.s.read(|r| {
            let value = b.link.as_deref().map_or(Ok(b.value), |l| button_value_get(r, l))?;
            button_is_pushed(r, b, value)
        });
        // Neither on nor off is -1, which counts as on.
        state.ok().flatten().unwrap_or(true)
    }

    /// `do_but_ANY_drag_toggle` for a press that has just been applied: waits for a drag.
    pub(super) fn drag_toggle_wait(&mut self, home: Home, but: Button, start: [i32; 2]) {
        // Items of menus would go away under the pointer (`but_is_drag_toggle`).
        let menu = matches!(home, Home::Popup(n) if self.popups.get(n).is_none_or(|o| o.popup.block.is_menu()));
        if !menu && self.drag_toggle_but_is_supported(&but) {
            self.toggling = Some(Toggling::Wait { home, but: Box::new(but), start });
        }
    }

    /// The events between the press and the release, which nothing else gets.
    pub(super) fn drag_toggle_event(&mut self, state: Toggling, e: &Event) -> u8 {
        if event_always_pass(e) {
            return action::CONTINUE;
        }
        let released = e.kind == LEFTMOUSE && e.val == KM_RELEASE;
        match state {
            Toggling::Wait { home, but, start } => {
                // The region may have been laid out again since. Several can show the same value (a
                // collection that is in two others): the nearest is it.
                let (blocks, _) = self.blocks(home);
                let same = |b: &&Button| {
                    (b.kind, &b.link, b.hardmax) == (but.kind, &but.link, but.hardmax) && b.str == but.str
                };
                let aspect = blocks.first().map_or(1.0, |b| b.0.aspect);
                let away = |b: &&Button| (b.rect.xmin - but.rect.xmin).abs() + (b.rect.ymin - but.rect.ymin).abs();
                let all = blocks.iter().flat_map(|(b, _)| &b.buttons).filter(same);
                let now = all.min_by(|a, b| away(a).total_cmp(&away(b))).cloned();
                let but = now.unwrap_or(*but);
                let half = windowmanager::userdef::unit(&self.ctx.user) / 2;
                let threshold = self.drag_threshold(e).min((half as f32 / aspect) as i32);
                if (start[0] - e.xy[0]).abs() + (start[1] - e.xy[1]).abs() > threshold {
                    self.drag_toggle_begin(home, &but, e.xy);
                } else if released {
                    self.toggling = None;
                }
            }
            Toggling::Drag { .. } if released => {
                self.toggling = None;
                // `WM_event_add_mousemove`.
                self.pointer_moved(e.xy);
            }
            Toggling::Drag { home, drag } if e.kind == MOUSEMOVE => self.drag_toggle_set(home, drag, e.xy),
            Toggling::Drag { .. } => {}
        }
        action::BREAK
    }

    /// The part of `but_drag_init` for these buttons.
    fn drag_toggle_begin(&mut self, home: Home, but: &Button, xy: [i32; 2]) {
        let (kind, side) = match home {
            Home::Region((area, region)) => {
                self.ctx.region(self.win, area, region).map_or((0, 0), |r| (r.regiontype, r.side()))
            }
            Home::Popup(_) => (region_type::TEMPORARY, 0),
        };
        let drag = DragToggle::new(but, self.drag_toggle_but_pushed_state(but), xy, kind, side);
        // The first button is let go (`BUTTON_STATE_EXIT`), and asks for a move in place
        // (`WM_event_add_mousemove` in `button_activate_exit`), which the drag gets: what the pointer
        // is on by now is reached at once.
        self.unhover();
        self.drag_toggle_set(home, drag, xy);
    }

    /// `drag_toggle_set`.
    fn drag_toggle_set(&mut self, home: Home, mut drag: DragToggle, xy: [i32; 2]) {
        if !drag.is_xy_lock_init {
            let but = self.button_find_mouse_over(home, xy);
            drag.init_lock(but);
        }
        let way = drag.advance(xy);
        if self.drag_toggle_set_xy_xy(home, &drag, way) {
            match home {
                Home::Region(key) => self.redraw_region(key, true),
                Home::Popup(n) => {
                    // `button_update_edited`: popups aren't laid out again when they are drawn.
                    self.refresh(n);
                    self.popups_changed = true;
                }
            }
        }
        self.toggling = Some(Toggling::Drag { home, drag });
    }

    /// `drag_toggle_set_xy_xy`: presses the buttons on the way whose state is another.
    fn drag_toggle_set_xy_xy(&mut self, home: Home, drag: &DragToggle, way: [[i32; 2]; 2]) -> bool {
        let [Some(from), Some(to)] = way.map(|xy| self.in_home(home, xy)) else { return false };
        let (blocks, eps) = self.blocks(home);
        let mut passed = Vec::new();
        for (block, offset) in blocks {
            let [a, b] = [from, to].map(|at| to_block(block, offset, eps, at));
            passed.extend(block.buttons.iter().filter(|but| drag.passes(but, a, b)).cloned());
        }
        // The values first, then all their updates in the same order (`apply_but_funcs_after`).
        let (mut applied, mut workspace) = (Vec::new(), None);
        for but in passed {
            if !self.drag_toggle_but_is_supported(&but) || self.drag_toggle_but_pushed_state(&but) == drag.pushed_state
            {
                continue;
            }
            if is_workspace_tab(&but) {
                // Kept aside until the updates run (`rna_Window_workspace_set`): the last one counts.
                workspace = Some(but);
                continue;
            }
            match self.value_set(&but) {
                Some(Ok(())) => applied.push(but),
                Some(Err(e)) => self.note([(e.to_string(), 1)]),
                None => {}
            }
        }
        let changed = !applied.is_empty() || workspace.is_some();
        for but in applied {
            if let Err(e) = self.funcs_after(&but) {
                self.note([(e.to_string(), 1)]);
            }
        }
        if changed {
            self.pull_spaces();
        }
        if let Some(tab) = workspace {
            self.workspace_tab(&tab);
        }
        changed
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::super::outliner_ops::tests::{lay_out, open};
    use super::super::updates::tests::state;
    use super::*;
    use editors::context::list_items;
    use rna::{Data, PointerRna, RnaData};
    use serde_json::{Map, Value};
    use std::path::Path;
    use windowmanager::AreaRef;

    fn region_of(p: &Program, space: u8, kind: i16) -> RegionKey {
        let area = p
            .ctx
            .area_refs(p.win)
            .into_iter()
            .find(|&a| matches!(a, AreaRef::Screen(_)) && p.ctx.area(p.win, a).unwrap().spacetype == space)
            .unwrap();
        let regions = p.ctx.area(p.win, area).unwrap().regionbase.ids();
        (area, regions.into_iter().find(|&r| p.ctx.region(p.win, area, r).unwrap().regiontype == kind).unwrap())
    }

    /// The buttons that are on or off in reading order: Blender's number of the kind, + or -.
    fn switches(p: &Program, key: RegionKey) -> String {
        use ButtonType as B;
        let (blocks, _) = p.blocks(Home::Region(key));
        let mut all = Vec::new();
        for (block, offset) in blocks {
            for b in &block.buttons {
                let on_off = matches!(
                    b.kind,
                    B::Row
                        | B::Toggle
                        | B::ToggleN
                        | B::IconToggle
                        | B::IconToggleN
                        | B::Checkbox
                        | B::CheckboxN
                        | B::Tab
                );
                let r = block.pixel_rect(&b.rect, offset);
                // Not those scrolled out below: lists further down aren't there yet.
                if on_off && !b.has(flag::HIDDEN | flag::SCROLLED) && r.ymin + r.ymax >= 0 {
                    all.push((-(r.ymin + r.ymax), r.xmin + r.xmax, b.kind as i32 + 1, b.has(flag::SELECT)));
                }
            }
        }
        all.sort_by_key(|s| (s.0, s.1));
        all.into_iter().map(|(_, _, kind, on)| format!("{kind}{}", if on { '+' } else { '-' })).collect()
    }

    /// The Outliner's state after a click as `restriction_clicks_match_blender` has it, as a number.
    fn number(p: &Program) -> u32 {
        let vl = {
            let data = p.data.borrow();
            let data: &dyn RnaData = &*data;
            let scene = data.ids(*b"SC")[0];
            list_items(data, scene, &data.dna::<dna::Scene>(scene).unwrap().view_layers)[0]
        };
        let all = state(p, vl);
        let keys = ["bases", "active", "runtime", "active_lc", "shown", "flags", "objects"];
        let of: Map<String, Value> = keys.map(|k| (k.to_owned(), all[k].clone())).into_iter().collect();
        let text = Value::Object(of).to_string();
        text.bytes().fold(0x811C_9DC5, |h: u32, c| (h ^ u32::from(c)).wrapping_mul(0x0100_0193))
    }

    /// How many use each collection and object, as the users' column shows them.
    fn users(p: &Program, want: &Value, name: &str) -> usize {
        let data = p.data.borrow();
        let data: &dyn RnaData = &*data;
        let all = data.ids(*b"GR").into_iter().chain(data.ids(*b"OB"));
        let ours: std::collections::HashMap<String, i64> = all
            .map(|at| data.dna::<dna::ID>(at).unwrap())
            .map(|id| (dna::str_of(&id.name[2..]).into_owned(), i64::from(id.us)))
            .collect();
        for w in want.as_array().unwrap() {
            let of = w[0].as_str().unwrap();
            assert_eq!(ours[of], w[1].as_i64().unwrap(), "users of {of} in {name}");
        }
        want.as_array().unwrap().len()
    }

    /// `tools/drag_toggle_reference.py`: drags over the switches of the Outliner, the Properties
    /// editor's tabs and its check boxes, buttons and choices, event by event, against what Blender's
    /// own handlers leave.
    #[test]
    fn drags_over_switches_match_blender() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let want: Value =
            serde_json::from_str(&std::fs::read_to_string(root.join("tests/data/drag_toggle.json")).unwrap()).unwrap();
        let (mut checks, mut wrong, mut user_checks) = (0, Vec::new(), 0);
        for set in want["sets"].as_array().unwrap() {
            let name = set["file"].as_str().unwrap();
            let mut p = open(&root.join(name));
            let (space, region) = (set["space"].as_i64().unwrap() as u8, set["region"].as_i64().unwrap() as i16);
            let key = region_of(&p, space, region);
            if let Some(context) = set["context"].as_i64() {
                let at = p.place(key).space.unwrap();
                p.scripts
                    .s
                    .write(|r| {
                        let ptr = PointerRna::new(None, r.brna.struct_find("SpaceProperties").unwrap(), Data::Dna(at));
                        let prop = r.struct_find_property(&ptr, "context")?.unwrap();
                        r.enum_set(&ptr, prop, context as i32)
                    })
                    .unwrap();
                p.pull_spaces();
                p.tag_all_regions();
            }
            lay_out(&mut p);
            let record = |p: &Program| {
                let number = (space == 3).then(|| number(p));
                (switches(p, key), number)
            };
            let read = |v: &Value| (v[0].as_str().unwrap().to_owned(), v.get(1).map(|n| n.as_u64().unwrap() as u32));
            let mut hers = read(&set["first"]);
            let mut check = |what: String, ours: (String, Option<u32>), hers: &(String, Option<u32>)| {
                checks += 1 + usize::from(hers.1.is_some());
                if ours.0 != hers.0 {
                    wrong.push(format!("{name} {} {what}:\n  ours {}\n  hers {}", set["context"], ours.0, hers.0));
                }
                if ours.1 != hers.1 {
                    wrong.push(format!("{name} {what}: the objects or collections differ"));
                }
            };
            check("at first".into(), record(&p), &hers);
            user_checks += users(&p, &set["users"][0], name);
            for (n, drag) in set["drags"].as_array().unwrap().iter().enumerate() {
                let places: Vec<[i32; 2]> = drag["places"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| [v[0].as_i64().unwrap() as i32, v[1].as_i64().unwrap() as i32])
                    .collect();
                let (first, last) = (places[0], *places.last().unwrap());
                let time = n as u64 * 1000;
                let mods = drag["mods"].as_str().unwrap();
                let keys: Vec<_> = [("ctrl", EVT_LEFTCTRLKEY), ("shift", EVT_LEFTSHIFTKEY)]
                    .into_iter()
                    .filter(|(m, _)| mods.contains(m))
                    .map(|(_, k)| k)
                    .collect();
                for &k in &keys {
                    p.event(k, KM_PRESS, first, "", time);
                }
                let mut events = vec![(MOUSEMOVE, KM_NOTHING, first), (LEFTMOUSE, KM_PRESS, first)];
                events.extend(places[1..].iter().map(|&at| (MOUSEMOVE, KM_NOTHING, at)));
                events.push((LEFTMOUSE, KM_RELEASE, last));
                for (i, (kind, val, at)) in events.into_iter().enumerate() {
                    p.event(kind, val, at, "", time);
                    lay_out(&mut p);
                    let after = &drag["after"][i];
                    if after.is_array() {
                        hers = read(after);
                    }
                    check(format!("drag {n} ({} {mods} {places:?}) event {i}", drag["way"]), record(&p), &hers);
                }
                for &k in &keys {
                    p.event(k, KM_RELEASE, last, "", time);
                }
                p.event(MOUSEMOVE, KM_NOTHING, [5, 5], "", time);
                lay_out(&mut p);
            }
            user_checks += users(&p, &set["users"][1], name);
        }
        println!("users of collections and objects: {user_checks} checks, 0 differ");
        println!("drags over switches: {checks} checks, {} differ", wrong.len());
        for w in wrong.iter().take(12) {
            println!("{w}");
        }
        assert!(wrong.is_empty(), "{} of {checks} differ", wrong.len());
    }
}
