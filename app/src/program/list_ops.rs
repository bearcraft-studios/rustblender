// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/interface/interface_handlers.cc (v5.3.1): `handle_uilist_event`,
// `do_but_SCROLL`, `do_but_GRIP`, `do_but_LISTROW` and, for text, `do_but_textedit`.

//! What the wheel, the arrow keys, the scroll bar and the grip do to lists, and typing into text fields.
//!
//! Not ported: panning with two fingers over a list (`pan_to_scroll`), undo steps. Of typing: the drawn
//! cursor and selection, selecting by dragging and with a double click, the cross that empties a field, jumps
//! over words, the clipboard, completion, going
//! on to the next field with Tab, and search menus.

use super::drag_toggle::Home;
use super::handlers::{Active, State};
use super::tree_ops::ViewAt;
use super::{ButtonAt, Program};
use editors::interface::button::{Button, ButtonType, Emboss, Extra, flag};
use editors::interface::items::Link;
use editors::interface::{panel, ui_list};
use rna::{DataPtr, PropRef};
use windowmanager::event::{Event, action};
use windowmanager::event_types::*;
use windowmanager::rct;

/// A scroll bar or a grip that is held (`BUTTON_STATE_NUM_EDITING`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ListDrag {
    home: Home,
    list: DataPtr,
    /// Where it was pressed, in the window.
    start: i32,
    aspect: f32,
    what: Dragged,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Dragged {
    Scroll { from: i32, value: i32, size: f32, max: f32, visual: f32 },
    Grip { from: i32 },
}

impl Program {
    /// Has a region or a popup laid out again (`ED_region_tag_redraw`, `ED_region_tag_refresh_ui`).
    pub(super) fn redraw_home(&mut self, home: Home) {
        match home {
            Home::Region(key) => self.redraw_region(key, true),
            Home::Popup(n) => {
                self.refresh(n);
                self.popups_changed = true;
            }
        }
    }

    /// The popup at a place or, when none is open, the region.
    fn home_at(&self, xy: [i32; 2]) -> Option<Home> {
        if self.popups.is_empty() {
            return self.region_at(xy).map(|(key, _)| Home::Region(key));
        }
        self.popups.iter().rposition(|o| rct::isect_pt(&o.popup.region, xy)).map(Home::Popup)
    }

    /// `listbox_find_mouse_over`: the list there and the property of its active item.
    fn listbox_at(&self, home: Home, xy: [i32; 2]) -> Option<(DataPtr, Link)> {
        let at = self.in_home(home, xy)?;
        let (blocks, eps) = self.blocks(home);
        blocks.into_iter().find_map(|(block, offset)| {
            let at = super::to_block(block, offset, eps, at);
            let hit = |b: &&Button| b.kind == ButtonType::ListBox && rct::isect_ptf(&b.rect, at);
            let b = block.buttons.iter().rev().find(hit)?;
            Some((b.list?, b.link.as_deref()?.clone()))
        })
    }

    /// `handle_uilist_event`.
    pub(super) fn handle_uilist_event(&mut self, e: &Event) -> u8 {
        let wheel = matches!(e.kind, WHEELUPMOUSE | WHEELDOWNMOUSE);
        let arrow = matches!(e.kind, EVT_UPARROWKEY | EVT_DOWNARROWKEY | EVT_LEFTARROWKEY | EVT_RIGHTARROWKEY);
        if e.val != KM_PRESS || !(wheel || arrow && e.modifier == 0) {
            return action::CONTINUE;
        }
        let Some(home) = self.home_at(e.xy) else { return action::CONTINUE };
        let Some((list, active)) = self.listbox_at(home, e.xy) else { return action::CONTINUE };
        let up = matches!(e.kind, EVT_UPARROWKEY | EVT_LEFTARROWKEY | WHEELUPMOUSE);
        let s = self.scripts.s.clone();
        let redraw = if arrow || e.modifier == KM_CTRL {
            let PropRef::Rna(prop) = active.prop else { return action::BREAK };
            let found = s.read(|r| Ok((r.int_get(&active.ptr, prop)?, ui_list::active_range(r, &active.ptr, prop)?)));
            let stepped = found.and_then(|(from, range)| {
                s.with_list(list, |l, d| {
                    let to = d.step(l, from, up, range);
                    if to != from {
                        l.flag |= ui_list::SCROLL_TO_ACTIVE_ITEM;
                    }
                    (to, to != from)
                })
            });
            let done = stepped.and_then(|(to, changed)| {
                if changed {
                    s.write(|r| {
                        r.int_set(&active.ptr, prop, to)?;
                        r.property_update(&active.ptr, prop)
                    })?;
                }
                Ok(changed)
            });
            match done {
                Ok(changed) => {
                    if changed {
                        self.pull_spaces();
                        self.do_notifiers();
                    }
                    changed
                }
                Err(e) => {
                    self.note([(e.to_string(), 1)]);
                    false
                }
            }
        } else if e.modifier & KM_SHIFT != 0 {
            s.with_list(list, |l, d| d.step_height(l, up)).is_ok()
        } else {
            let scrolled = s.with_list(list, |l, d| {
                let more = d.height > d.visual_height;
                l.list_scroll += if !more { 0 } else { if up { -1 } else { 1 } };
                more
            });
            if !scrolled.unwrap_or(false) {
                return action::CONTINUE;
            }
            true
        };
        if redraw {
            self.redraw_home(home);
        }
        action::BREAK
    }

    /// A press on a list's scroll bar or grip.
    pub(super) fn list_drag_begin(&mut self, home: Home, b: &Button, e: &Event) -> bool {
        let Some(list) = b.list else { return false };
        let unit = windowmanager::userdef::unit(&self.ctx.user);
        let what = match (b.kind, &b.extra) {
            (ButtonType::Scroll, Extra::Scroll { visual_height }) => {
                let (from, size) = (b.value as i32, b.rect.ymax - b.rect.ymin);
                Some(Dragged::Scroll { from, value: from, size, max: b.softmax, visual: *visual_height })
            }
            (ButtonType::Grip, _) => {
                let from = self.scripts.s.with_list(list, |l, d| d.resize(l, unit));
                from.ok().map(|from| Dragged::Grip { from })
            }
            _ => None,
        };
        let Some(what) = what else { return false };
        let aspect = self.blocks(home).0.first().map_or(1.0, |b| b.0.aspect);
        self.list_drag = Some(ListDrag { home, list, start: e.xy[1], aspect, what });
        self.redraw_home(home);
        true
    }

    /// The events until it is let go.
    pub(super) fn list_drag_event(&mut self, mut drag: ListDrag, e: &Event) -> u8 {
        let cancel = e.kind == EVT_ESCKEY && e.val == KM_PRESS;
        if cancel || (e.kind == LEFTMOUSE && e.val == KM_RELEASE) {
            self.list_drag = None;
            self.redraw_home(drag.home);
        }
        if cancel || e.kind == MOUSEMOVE {
            let unit = windowmanager::userdef::unit(&self.ctx.user);
            let moved = if cancel { 0 } else { ((e.xy[1] - drag.start) as f32 * drag.aspect).round() as i32 };
            let s = self.scripts.s.clone();
            let done = match &mut drag.what {
                Dragged::Scroll { from, value, size, max, visual } => {
                    *value = ui_list::scrolled(0, moved, f64::from(*from), *size, *max, *visual);
                    s.with_list(drag.list, |l, _| std::mem::replace(&mut l.list_scroll, *value) != *value)
                }
                Dragged::Grip { from } => s.with_list(drag.list, |l, d| {
                    let before = l.list_grip;
                    d.resize_update(l, *from - moved, unit);
                    l.list_grip != before
                }),
            };
            if !cancel {
                self.list_drag = Some(drag);
            }
            if done.unwrap_or(false) {
                self.redraw_home(drag.home);
            }
        }
        action::BREAK
    }

    /// `but_list_row_text_activate`: the name over a list's row, for ctrl and a press or a double click.
    pub(super) fn list_row_text(&mut self, home: Home, e: &Event) -> bool {
        let found = self.button_find_mouse_over(home, e.xy);
        let Some(b) = found.filter(|b| b.kind == ButtonType::Text && !b.has(flag::DISABLED)).cloned() else {
            return false;
        };
        let Home::Region(key) = home else { return false };
        self.text_begin((key, 0, 0), &b)
    }

    /// `textedit_begin`: all of the text is selected.
    pub(super) fn text_begin(&mut self, at: ButtonAt, b: &Button) -> bool {
        let text = match (&b.view, b.link.as_deref()) {
            (Some((view, part)), _) => self.view_text(ViewAt { key: at.0, panel: at.1, view: *view }, *part),
            (None, Some(l)) => self.scripts.s.read(|r| r.string_get(&l.ptr, l.prop)).ok(),
            _ => None,
        };
        let Some(text) = text else { return false };
        self.active = Some(Active {
            at,
            state: State::TextEditing,
            startvalue: 0.0,
            value: 0.0,
            dragstartx: 0,
            draglock: false,
            dragchange: false,
            select_all: false,
            field: Some(Box::new(TextEdit { but: b.clone(), pos: text.len(), anchor: 0, original: text.clone() })),
            text,
        });
        self.redraw_region(at.0, false);
        true
    }

    /// `do_but_textedit` for a property that is text.
    pub(super) fn text_field_event(&mut self, mut a: Active, mut t: Box<TextEdit>, e: &Event) -> u8 {
        let key = a.at.0;
        let mut end = false;
        let before = a.text.clone();
        match (e.kind, e.val) {
            (EVT_ESCKEY | RIGHTMOUSE, KM_PRESS) => {
                self.active = None;
                if t.is_interactive() && a.text != t.original {
                    self.text_apply(a.at, &t.but, &t.original);
                }
                if let Some((view, _)) = t.but.view {
                    self.view_text_left(ViewAt { key, panel: a.at.1, view });
                }
                self.redraw_region(key, true);
                return action::BREAK;
            }
            (EVT_RETKEY | EVT_PADENTER, KM_PRESS) => end = true,
            (LEFTMOUSE, KM_PRESS | KM_DBL_CLICK) => {
                let on = self.button_find_mouse_over(Home::Region(key), e.xy);
                end = !on.is_some_and(|b| t.is_of(b));
                if !end && let Some(pos) = self.text_cursor_at(Home::Region(key), &t.but, &a.text, e.xy) {
                    (t.pos, t.anchor) = (pos, pos);
                }
            }
            (_, KM_PRESS) => t.key(&mut a.text, e),
            _ => {}
        }
        if end || (t.is_interactive() && a.text != before) {
            self.text_apply(a.at, &t.but, &a.text);
        }
        a.field = Some(t);
        self.active = (!end).then_some(a);
        self.redraw_region(key, true);
        action::BREAK
    }

    /// `textedit_set_cursor_pos`, for a field whose text isn't scrolled.
    fn text_cursor_at(&self, home: Home, but: &Button, text: &str, xy: [i32; 2]) -> Option<usize> {
        /// `UI_TEXT_MARGIN_X`.
        const MARGIN: f32 = 0.4;
        let at = self.in_home(home, xy)?;
        let (blocks, _) = self.blocks(home);
        let (block, offset, b) = blocks.into_iter().find_map(|(block, offset)| {
            let same = |b: &&Button| b.kind == but.kind && b.link == but.link && b.view == but.view;
            let b = block.buttons.iter().find(same)?;
            Some((block, offset, b))
        })?;
        let ui = self.ui(0, 0);
        let icon = if b.has(flag::HAS_ICON) { 16.0 * ui.scale() } else { 0.0 };
        let start = (b.rect.xmin + icon + MARGIN * ui.unit() as f32 + offset[0]) / block.aspect;
        // Left of the text nothing is hidden, so the cursor stays at its start.
        let x = (at[0] - start) as i32;
        Some(if at[0] < start { 0 } else { ui.string_offset_at(&self.style.widget, text, block.aspect, x) })
    }

    /// `apply_but_TEX`.
    fn text_apply(&mut self, at: ButtonAt, b: &Button, text: &str) {
        if let Some((view, part)) = b.view {
            self.view_text_apply(ViewAt { key: at.0, panel: at.1, view }, part, text);
            return;
        }
        let Some(l) = b.link.as_deref() else { return };
        let done = self.scripts.s.write(|r| {
            r.string_set(&l.ptr, l.prop, text.as_bytes())?;
            r.property_update(&l.ptr, l.prop)
        });
        if let Err(e) = done {
            self.note([(e.to_string(), 1)]);
        }
        self.pull_spaces();
        self.do_notifiers();
    }

    /// Draws what is held as pressed, and puts what is typed into its field, when a region was laid out again
    /// (`Button::editstr`).
    pub(super) fn show_typed(&mut self) {
        if let Some(ListDrag { home: Home::Region(key), list, what, .. }) = self.list_drag
            && let Some(super::Content::Panels(all, _)) = self.shown.get_mut(&key).map(|s| &mut s.content)
        {
            let kind = if matches!(what, Dragged::Grip { .. }) { ButtonType::Grip } else { ButtonType::Scroll };
            for n in 0..panel::flat(all).len() {
                let buttons = panel::flat_mut(all, n).into_iter().flat_map(|b| &mut b.buttons);
                for b in buttons.filter(|b| b.kind == kind && b.list == Some(list)) {
                    b.flag |= flag::SELECT;
                }
            }
        }
        let Some(a) = &self.active else { return };
        let Some(t) = &a.field else { return };
        let Some(shown) = self.shown.get_mut(&a.at.0) else { return };
        let super::Content::Panels(all, _) = &mut shown.content else { return };
        for n in 0..panel::flat(all).len() {
            let Some(block) = panel::flat_mut(all, n) else { continue };
            let same = |b: &&mut Button| t.is_of(b);
            if let Some(b) = block.buttons.iter_mut().find(same) {
                b.drawstr.clone_from(&a.text);
                b.placeholder = None;
                b.emboss = Emboss::Emboss;
                b.flag |= flag::SELECT;
                return;
            }
        }
    }
}

impl Active {
    /// Whether this is what types into a field.
    pub(super) fn types_into(&self, b: &Button) -> bool {
        self.field.as_ref().is_some_and(|t| t.is_of(b))
    }
}

/// `TextEdit`: the field that is typed into.
#[derive(Clone)]
pub struct TextEdit {
    but: Button,
    /// The cursor, and the other end of what is selected.
    pos: usize,
    anchor: usize,
    original: String,
}

impl std::fmt::Debug for TextEdit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TextEdit({}..{} of {:?})", self.anchor, self.pos, self.original)
    }
}

impl TextEdit {
    /// Whether a button is the field, also after the region was laid out again.
    fn is_of(&self, b: &Button) -> bool {
        b.kind == self.but.kind && b.link == self.but.link && b.view == self.but.view
    }

    /// `data->interactive`: every letter counts at once.
    fn is_interactive(&self) -> bool {
        self.but.has(flag::TEXTEDIT_UPDATE)
    }

    /// Replaces what is selected.
    fn insert(&mut self, text: &mut String, new: &str) {
        let (from, to) = (self.pos.min(self.anchor), self.pos.max(self.anchor));
        text.replace_range(from..to, new);
        (self.pos, self.anchor) = (from + new.len(), from + new.len());
    }

    /// A key that is pressed.
    fn key(&mut self, text: &mut String, e: &Event) {
        let shift = e.modifier & KM_SHIFT != 0;
        let selected = self.pos != self.anchor;
        let before = text.get(..self.pos).and_then(|t| t.char_indices().next_back()).map_or(0, |c| c.0);
        let after = text.get(self.pos..).and_then(|t| t.chars().next()).map_or(text.len(), |c| self.pos + c.len_utf8());
        // Without shift an arrow goes to the end of what is selected (`textedit_move`).
        let ends = [self.pos.min(self.anchor), self.pos.max(self.anchor)];
        let to = match e.kind {
            EVT_LEFTARROWKEY => Some(if selected && !shift { ends[0] } else { before }),
            EVT_RIGHTARROWKEY => Some(if selected && !shift { ends[1] } else { after }),
            EVT_HOMEKEY | EVT_UPARROWKEY => Some(0),
            EVT_ENDKEY | EVT_DOWNARROWKEY => Some(text.len()),
            _ => None,
        };
        if let Some(to) = to {
            self.pos = to;
            if !shift {
                self.anchor = to;
            }
            return;
        }
        match e.kind {
            EVT_AKEY if e.modifier == KM_CTRL => (self.anchor, self.pos) = (0, text.len()),
            EVT_BACKSPACEKEY | EVT_DELKEY => {
                if !selected {
                    self.anchor = if e.kind == EVT_DELKEY { after } else { before };
                }
                self.insert(text, "");
            }
            _ if !e.utf8.is_empty() && e.modifier & KM_CTRL == 0 => self.insert(text, &e.utf8),
            _ => {}
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::super::RegionKey;
    use super::super::outliner_ops::tests::{lay_out, open};
    use super::*;
    use editors::context::list_items;
    use editors::interface::button::ButtonType as B;
    use rna::RnaData;
    use serde_json::{Value, json};
    use std::path::Path;
    use windowmanager::AreaRef;

    /// What `record` of tools/lists_reference.py writes.
    fn state(p: &mut Program, key: RegionKey) -> Value {
        let region = p.place(key).region.unwrap();
        let mut all = Vec::new();
        let window = p.ctx.region(p.win, key.0, key.1).unwrap().winrct;
        let shown = &p.shown[&key];
        let super::super::Content::Panels(panels, _) = &shown.content else { panic!("no panels") };
        for panel in panel::flat(panels).into_iter().filter(|p| p.kind.idname == "DATA_PT_vertex_groups") {
            let offset = [shown.offset[0] + panel.at[0] as f32, shown.offset[1] + panel.at[1] as f32];
            for b in &panel.block.buttons {
                if !matches!(b.kind, B::Text | B::Toggle | B::Scroll | B::ListBox | B::ListRow | B::Grip) {
                    continue;
                }
                let r = panel.block.pixel_rect(&b.rect, offset);
                let places = [r.xmin + window.xmin, r.xmax + window.xmin, r.ymin + window.ymin, r.ymax + window.ymin];
                // Blender keeps what is typed apart from the text of the button.
                let typed = p.active.is_some() && b.has(flag::SELECT) && b.emboss == Emboss::Emboss;
                let text = if b.kind == B::Text && !typed { b.drawstr.as_str() } else { "" };
                all.push(json!([b.kind as i32 + 1, text, b.flag & flag::SELECT, places]));
            }
        }
        let data = p.data.borrow();
        let data: &dyn RnaData = &*data;
        let lists = list_items(data, region, &data.dna::<dna::ARegion>(region).unwrap().ui_lists);
        let list = lists.into_iter().map(|l| *data.dna::<dna::uiList>(l).unwrap());
        let list = list.filter(|l| dna::str_of(&l.list_id).starts_with("MESH_UL_vgroups")).last().unwrap();
        let kept = json!([
            list.list_scroll,
            list.list_grip,
            list.list_last_len,
            list.list_last_activei,
            list.filter_flag,
            list.filter_sort_flag,
            dna::str_of(&list.filter_byname)
        ]);
        let me = data.ids(*b"ME")[0];
        let mesh = data.dna::<dna::Mesh>(me).unwrap();
        let groups = list_items(data, me, &mesh.vertex_group_names);
        let names: Vec<_> = groups.iter().map(|g| data.dna::<dna::bDeformGroup>(*g).unwrap().name).collect();
        let names: Vec<_> = names.iter().map(|n| dna::str_of(n)).collect();
        json!([kept, mesh.vertex_group_active_index - 1, names, all])
    }

    /// tools/lists_reference.py: the wheel, the arrow keys, presses, drags and typing over the list of vertex
    /// groups, event by event, against what Blender's own handlers leave and draw.
    #[test]
    fn lists_do_what_blenders_do() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let want: Value =
            serde_json::from_str(&std::fs::read_to_string(root.join("tests/data/lists.json")).unwrap()).unwrap();
        let mut p = open(&root.join(want["file"].as_str().unwrap()));
        let area = p.ctx.area_refs(p.win).into_iter().find(|&a| {
            matches!(a, AreaRef::Screen(_))
                && p.ctx.area(p.win, a).unwrap().spacetype == windowmanager::space::space_type::PROPERTIES
        });
        let area = area.unwrap();
        let regions = p.ctx.area(p.win, area).unwrap().regionbase.ids();
        let main = |r: &windowmanager::RegionId| p.ctx.region(p.win, area, *r).unwrap().regiontype == 0;
        let key = (area, regions.into_iter().find(main).unwrap());
        lay_out(&mut p);
        let (mut checks, mut wrong) = (0, Vec::new());
        let mut hers = want["first"].clone();
        let mut check = |what: String, ours: Value, hers: &Value| {
            for (i, name) in ["list", "active", "names", "buttons"].into_iter().enumerate() {
                checks += 1;
                if ours[i] != hers[i] {
                    let (a, b) = (ours[i].as_array(), hers[i].as_array());
                    let first = a.zip(b).map(|(a, b)| {
                        let n = a.iter().zip(b).position(|(a, b)| a != b).unwrap_or(a.len().min(b.len()));
                        let item = |v: &Vec<Value>| v.get(n).map(Value::to_string);
                        (n, item(a), item(b), a.len(), b.len())
                    });
                    wrong.push(format!("{what} {name}: {first:?}"));
                }
            }
        };
        check("at first".into(), state(&mut p, key), &hers);
        for (n, step) in want["steps"].as_array().unwrap().iter().enumerate() {
            for (i, e) in step["events"].as_array().unwrap().iter().enumerate() {
                let number = |v: &Value| v.as_i64().unwrap();
                let (kind, val) = (number(&e[0]) as EventType, number(&e[1]) as i16);
                let at = [number(&e[2][0]) as i32, number(&e[2][1]) as i32];
                let (mods, text) = (e[3].as_str().unwrap(), e[4].as_str().unwrap());
                let held = [("ctrl", EVT_LEFTCTRLKEY), ("shift", EVT_LEFTSHIFTKEY)];
                let held = held.into_iter().find(|h| h.0 == mods).map(|h| h.1);
                let time = n as u64 * 1000;
                if let Some(k) = held {
                    p.event(k, KM_PRESS, at, "", time);
                }
                // The second press becomes the double click by itself.
                let val = if val == KM_DBL_CLICK { KM_PRESS } else { val };
                p.event(kind, val, at, text, time);
                if let Some(k) = held {
                    p.event(k, KM_RELEASE, at, "", time);
                }
                p.tag_all_regions();
                lay_out(&mut p);
                if step["after"][i].is_array() {
                    hers = step["after"][i].clone();
                }
                check(format!("step {n} ({}) event {i} {e}", step["way"]), state(&mut p, key), &hers);
            }
        }
        println!("lists: {checks} checks, {} differ", wrong.len());
        for w in wrong.iter().take(14) {
            println!("LIST {w}");
        }
        assert!(wrong.is_empty(), "{} of {checks} differ; problems: {:?}", wrong.len(), p.problems);
    }
}
