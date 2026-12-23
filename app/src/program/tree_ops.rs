// SPDX-FileCopyrightText: 2008-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/interface/interface_ops.cc (the `UI_OT_view_*` operators),
// interface_handlers.cc (`do_but_VIEW_ITEM`, `handle_view_item_event`, `handle_viewlist_items_hover`),
// interface_drop.cc, views/interface_view.cc and, for shape keys,
// editors/object/interface_template_shape_key_tree.cc (v5.3.1).

//! What presses, keys and the wheel do to tree views, and dragging their items.
//!
//! Not ported: the menu of an item, the line and the text that show where a dragged item will go, panning with
//! two fingers, drags over the switches beside the search, undo steps.

use super::drag_toggle::Home;
use super::{Content, Program, RegionKey};
use blenkernel::dna_enums::ID_RECALC_GEOMETRY;
use editors::interface::button::{Block, Button, ButtonType, Extra, flag};
use editors::interface::tree_view::{self, Page, Rename, ViewPart, ViewState};
use editors::interface::{panel, style, ui_list};
use makesrna::runtime::shape_keys;
use rna::{Data, DataPtr, PointerRna, Res, RnaData};
use windowmanager::event::{Event, action, drag_threshold};
use windowmanager::event_types::*;
use windowmanager::handlers::HandlerContext;
use windowmanager::notifier::{NC_OBJECT, ND_DRAW};
use windowmanager::operator::{Operator, OperatorType, OperatorTypes, PropDef, PropDefault, otype_flag, status};
use windowmanager::timer::TimerId;

/// `TREE_VIEW_DRAG_SCROLL_SPEED`.
const DRAG_SCROLL_SPEED: f64 = 0.1;

/// A view: its region, its block's place among the panels, and its place in the block.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct ViewAt {
    pub key: RegionKey,
    pub panel: usize,
    pub view: usize,
}

/// A view's scroll bar or grip that is held.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ViewHold {
    at: ViewAt,
    start: i32,
    aspect: f32,
    /// The value when it was pressed.
    from: i32,
    /// Of the scroll bar: its height, and how far it goes with how many rows.
    bar: Option<[f32; 3]>,
}

/// A press on an item.
#[derive(Clone, Debug)]
pub(super) enum ItemPress {
    /// `BUTTON_STATE_WAIT_DRAG`
    Wait { at: ViewAt, start: [i32; 2] },
    /// The keys that are dragged (`ShapeKeyDragController`), and what scrolls the view meanwhile.
    Drag { keys: Vec<DataPtr>, timer: Option<TimerId> },
}

impl Program {
    fn view(&self, at: ViewAt) -> Option<&ViewState> {
        let Content::Panels(all, _) = &self.shown.get(&at.key)?.content else { return None };
        panel::flat(all).get(at.panel)?.block.views.get(at.view)
    }

    pub(super) fn view_mut(&mut self, at: ViewAt) -> Option<&mut ViewState> {
        let Content::Panels(all, _) = &mut self.shown.get_mut(&at.key)?.content else { return None };
        panel::flat_mut(all, at.panel)?.views.get_mut(at.view)
    }

    /// The height of a view's rows.
    fn row_height(&self) -> i32 {
        let space = style::style_scaled(&self.style, &self.ctx.user).buttonspacey;
        tree_view::item_height(windowmanager::userdef::unit(&self.ctx.user), i32::from(space))
    }

    /// The views of a region as they were when it was laid out last, and for those that weren't there, as its
    /// file has them.
    pub(super) fn views_before(&self, key: RegionKey, region: Option<DataPtr>) -> std::rc::Rc<[ViewState]> {
        let mut all: Vec<ViewState> = match self.shown.get(&key).map(|s| &s.content) {
            Some(Content::Panels(p, _)) => panel::flat(p).iter().flat_map(|p| p.block.views.clone()).collect(),
            _ => Vec::new(),
        };
        if let Some(region) = region {
            let scale = self.ui(0, 0).scale();
            let kept = tree_view::views_of_region(&*self.data.borrow(), region, scale, self.row_height());
            all.extend(kept.into_iter().filter(|k| !all.iter().any(|v| v.idname == k.idname)).collect::<Vec<_>>());
        }
        all.into()
    }

    /// After a region was laid out: keeps its views with it (`block_views_end`), and begins typing into a name's
    /// field that has come (`button_active_only`).
    pub(super) fn views_laid_out(&mut self, key: RegionKey) {
        let region = self.place(key).region;
        let Some(Content::Panels(all, _)) = self.shown.get(&key).map(|s| &s.content) else { return };
        let blocks: Vec<_> = panel::flat(all).into_iter().map(|p| &p.block).enumerate().collect();
        let mut field = None;
        for (n, block) in blocks.into_iter().filter(|b| !b.1.views.is_empty()) {
            if let Some(region) = region {
                for v in &block.views {
                    let kept =
                        tree_view::view_to_region(&mut *self.data.borrow_mut(), region, v, self.ui(0, 0).scale());
                    if let Err(e) = kept {
                        log::warn!("{}: {e}", v.idname);
                    }
                }
            }
            let is_field = |b: &Button| matches!(b.view, Some((_, ViewPart::Rename)));
            field = field.or(block.buttons.iter().position(is_field).map(|i| (n, i, block.buttons.get(i).cloned())));
        }
        if let Some((n, i, Some(b))) = field
            && !self.active.as_ref().is_some_and(|a| a.types_into(&b))
        {
            self.text_begin((key, n, i), &b);
        }
        // What is held stays pressed.
        if let Some(hold) = self.view_hold.filter(|h| h.at.key == key) {
            let kind = if hold.bar.is_some() { ButtonType::Scroll } else { ButtonType::Grip };
            let block = self.block_mut((key, hold.at.panel, 0));
            let held = block.and_then(|b| b.buttons.iter_mut().find(|b| b.view.is_some() && b.kind == kind));
            if let Some(b) = held {
                b.flag |= flag::SELECT;
            }
        }
        self.light_rows(key, self.pointer);
    }

    // Where things are.

    /// The button of a view's item in a block, on top at a place in the block's units.
    fn item_button(block: &Block, at: [f32; 2]) -> Option<(usize, usize)> {
        block.buttons.iter().rev().find_map(|b| match b.view {
            Some((v, ViewPart::Item(n))) if windowmanager::rct::isect_ptf(&b.rect, at) => {
                // `button_is_interactive_ex`: not the empty rows that fill a view.
                block.views.get(v)?.items.get(n)?.data.map(|_| (v, n))
            }
            _ => None,
        })
    }

    /// `region_views_find_item_at`.
    fn view_item_at(&self, xy: [i32; 2]) -> Option<(ViewAt, usize)> {
        let (key, at) = self.region_at(xy)?;
        let (blocks, eps) = self.blocks(Home::Region(key));
        blocks.into_iter().enumerate().find_map(|(panel, (block, offset))| {
            let (view, item) = Self::item_button(block, super::drag_toggle::to_block(block, offset, eps, at))?;
            Some((ViewAt { key, panel, view }, item))
        })
    }

    /// `ViewLink::views_bounds_calc`: around the items of a view.
    fn bounds_of_view(block: &Block, view: usize) -> Option<[i32; 4]> {
        let mut around: Option<[i32; 4]> = None;
        let round = |v: f32| (v + 0.5).floor() as i32;
        for b in block.buttons.iter().filter(|b| matches!(b.view, Some((v, ViewPart::Item(_))) if v == view)) {
            let r = [round(b.rect.xmin), round(b.rect.xmax), round(b.rect.ymin), round(b.rect.ymax)];
            let a = around.get_or_insert(r);
            *a = [a[0].min(r[0]), a[1].max(r[1]), a[2].min(r[2]), a[3].max(r[3])];
        }
        around
    }

    /// `region_view_find_at`, with the place in the block and the view's bounds there.
    fn view_near(&self, xy: [i32; 2], pad: i32) -> Option<(ViewAt, f32, [i32; 4])> {
        let (key, at) = self.region_at(xy)?;
        let (blocks, eps) = self.blocks(Home::Region(key));
        for (panel, (block, offset)) in blocks.into_iter().enumerate() {
            let [x, y] = super::drag_toggle::to_block(block, offset, eps, at);
            for view in 0..block.views.len() {
                let Some(r) = Self::bounds_of_view(block, view) else { continue };
                let (mx, my) = (x as i32, y as i32);
                if mx >= r[0] - pad && mx <= r[1] + pad && my >= r[2] - pad && my <= r[3] + pad {
                    return Some((ViewAt { key, panel, view }, y, r));
                }
            }
        }
        None
    }

    /// `get_view_focused`.
    fn view_focused(&self) -> Option<ViewAt> {
        self.view_near(self.pointer, 0).map(|v| v.0)
    }

    /// The lower and the upper end of an item's row in the window (`get_win_rect`), if it is shown.
    fn item_rect(&self, at: ViewAt, item: usize) -> Option<[f32; 2]> {
        let (blocks, eps) = self.blocks(Home::Region(at.key));
        let (block, offset) = *blocks.get(at.panel)?;
        let r = block.buttons.iter().find(|b| b.view == Some((at.view, ViewPart::Item(item))))?.rect;
        let bottom = self.ctx.region(self.win, at.key.0, at.key.1)?.winrct.ymin as f32;
        Some([r.ymin, r.ymax].map(|y| (y + offset[1] + eps[1]) / block.aspect + bottom))
    }

    // Items.

    /// `ShapeKeyItem::set_selected`.
    fn view_item_select(&mut self, at: ViewAt, item: usize, on: bool) -> Res<()> {
        let Some(i) = self.view_mut(at).and_then(|v| v.items.get_mut(item)) else { return Ok(()) };
        i.is_selected = on;
        let Some((block, _)) = i.data else { return Ok(()) };
        self.scripts.s.write(|r| shape_keys::set_selected(r, block, on))
    }

    /// `AbstractViewItem::activate`.
    fn view_item_activate(&mut self, at: ViewAt, item: usize) -> Res<()> {
        let Some(v) = self.view_mut(at) else { return Ok(()) };
        let changed = v.activate(item);
        let (object, data) = (v.of, v.items.get(item).and_then(|i| i.data));
        if changed
            && let (Some(ob), Some((_, index))) = (object, data)
            && let Some(type_) = self.scripts.s.brna.struct_find("Object")
        {
            let ptr = PointerRna::new(Some(ob), type_, Data::Dna(ob));
            self.scripts.s.write(|r| {
                let Some(prop) = r.struct_find_property(&ptr, "active_shape_key_index")? else { return Ok(()) };
                r.int_set(&ptr, prop, index as i32)?;
                r.property_update(&ptr, prop)
            })?;
        }
        self.view_item_select(at, item, true)
    }

    /// What follows a change that was made here.
    fn view_changed(&mut self, at: ViewAt, done: Res<()>) {
        if let Err(e) = done {
            self.note([(e.to_string(), 1)]);
        }
        self.redraw_region(at.key, true);
        self.pull_spaces();
        self.do_notifiers();
    }

    /// `view_item_click_select`.
    fn view_click(&mut self, at: ViewAt, item: Option<usize>, [extend, range, wait]: [bool; 3]) -> Res<i32> {
        let Some(v) = self.view(at) else { return Ok(status::CANCELLED) };
        let is_selected = item.and_then(|n| v.items.get(n)).is_some_and(|i| i.is_selected);
        if is_selected && wait && !extend && !range {
            return Ok(status::RUNNING_MODAL);
        }
        let marks: Vec<_> = v.items.iter().map(|i| (i.is_active, i.is_visible)).collect();
        if !extend {
            for n in 0..marks.len() {
                self.view_item_select(at, n, false)?;
            }
        }
        let Some(item) = item else { return Ok(status::FINISHED) };
        if !range {
            self.view_item_activate(at, item)?;
            return Ok(status::FINISHED);
        }
        // From the active one to the one that was pressed; when they are the same, neither.
        let mut is_inside = false;
        for (n, (is_active, is_visible)) in marks.into_iter().enumerate() {
            let is_end = is_active != (n == item);
            is_inside ^= is_end;
            if is_end || (is_inside && is_visible) {
                self.view_item_select(at, n, true)?;
            }
        }
        Ok(status::FINISHED)
    }

    /// `AbstractViewItem::begin_renaming`: whether it began.
    fn view_begin_rename(&mut self, at: ViewAt, item: usize) -> bool {
        let Some(v) = self.view_mut(at).filter(|v| v.rename.is_none()) else { return false };
        let Some(i) = v.items.get_mut(item).filter(|i| i.data.is_some()) else { return false };
        i.is_renaming = true;
        v.rename = Some(Rename::default());
        self.redraw_region(at.key, true);
        true
    }

    /// What was typed into a field of a view: the search, or an item's name (`rename_apply`).
    pub(super) fn view_text_apply(&mut self, at: ViewAt, part: ViewPart, text: &str) {
        let Some(v) = self.view_mut(at) else { return };
        if part == ViewPart::Search {
            text.clone_into(&mut v.search);
            return;
        }
        v.rename = None;
        let mut found = None;
        for i in v.items.iter_mut().filter(|i| i.is_renaming) {
            i.is_renaming = false;
            found = i.data;
        }
        let Some((block, _)) = found else { return };
        let owner = RnaData::owner(&*self.data.borrow(), block);
        let Some(type_) = self.scripts.s.brna.struct_find("ShapeKey") else { return };
        let ptr = PointerRna::new(owner, type_, Data::Dna(block));
        let done = self.scripts.s.write(|r| {
            let Some(prop) = r.struct_find_property(&ptr, "name")? else { return Ok(()) };
            r.string_set(&ptr, prop, text.as_bytes())?;
            r.property_update(&ptr, prop)
        });
        self.view_changed(at, done);
    }

    /// What is in a field of a view.
    pub(super) fn view_text(&self, at: ViewAt, part: ViewPart) -> Option<String> {
        let v = self.view(at)?;
        match part {
            ViewPart::Search => Some(v.search.clone()),
            ViewPart::Rename => v.items.iter().find(|i| i.is_renaming).map(|i| i.label.clone()),
            _ => None,
        }
    }

    /// The field of a name was left with Escape: it goes when the view is drawn next.
    pub(super) fn view_text_left(&mut self, at: ViewAt) {
        if let Some(r) = self.view_mut(at).and_then(|v| v.rename.as_mut()) {
            r.is_left = true;
        }
    }

    // Presses.

    /// A press on a button of a view, other than a field; none if it isn't one.
    pub(super) fn view_press(&mut self, home: (RegionKey, usize), b: &Button, e: &Event) -> Option<u8> {
        let (view, part) = b.view?;
        let at = ViewAt { key: home.0, panel: home.1, view };
        match part {
            // `do_but_VIEW_ITEM`: the key map's operator selects.
            ViewPart::Item(n) => {
                if e.val == KM_DBL_CLICK && self.view_begin_rename(at, n) {
                    return Some(action::BREAK);
                }
                let has_data = self.view(at).and_then(|v| v.items.get(n)).is_some_and(|i| i.data.is_some());
                if e.val == KM_PRESS && has_data {
                    self.item_press = Some(ItemPress::Wait { at, start: e.xy });
                }
                return Some(action::CONTINUE);
            }
            ViewPart::Scroll | ViewPart::Grip => {
                let aspect = self.blocks(Home::Region(at.key)).0.get(at.panel).map_or(1.0, |b| b.0.aspect);
                let bar = match b.extra {
                    Extra::Scroll { visual_height } => Some([b.rect.ymax - b.rect.ymin, b.softmax, visual_height]),
                    _ => None,
                };
                let v = self.view(at)?;
                let from = if bar.is_some() { v.scroll } else { v.custom_height };
                self.view_hold = Some(ViewHold { at, start: e.xy[1], aspect, from, bar });
            }
            ViewPart::Search | ViewPart::Rename => return None,
            _ => {
                let v = self.view_mut(at)?;
                match part {
                    ViewPart::Options => v.show_options ^= true,
                    ViewPart::Invert => v.invert ^= true,
                    ViewPart::SortAlpha => v.sort_alpha ^= true,
                    _ => v.order = (v.order + 1) % 3,
                }
            }
        }
        self.redraw_region(at.key, true);
        Some(action::BREAK)
    }

    /// The events while a scroll bar or a grip is held.
    pub(super) fn view_hold_event(&mut self, hold: ViewHold, e: &Event) -> u8 {
        let cancel = e.kind == EVT_ESCKEY && e.val == KM_PRESS;
        if cancel || (e.kind == LEFTMOUSE && e.val == KM_RELEASE) {
            self.view_hold = None;
        } else if e.kind != MOUSEMOVE {
            return action::BREAK;
        }
        if cancel || e.kind == MOUSEMOVE {
            let moved = if cancel { 0 } else { ((e.xy[1] - hold.start) as f32 * hold.aspect).round() as i32 };
            if let Some(v) = self.view_mut(hold.at) {
                match hold.bar {
                    Some([size, max, rows]) => {
                        v.scroll = ui_list::scrolled(0, moved, f64::from(hold.from), size, max, rows);
                    }
                    None => v.custom_height = hold.from - moved,
                }
            }
        }
        self.redraw_region(hold.at.key, true);
        action::BREAK
    }

    /// `handle_view_item_event` for Return: the item the search found first becomes the active one.
    pub(super) fn view_return(&mut self, e: &Event) -> bool {
        let Some((key, _)) = self.region_at(e.xy) else { return false };
        let (blocks, _) = self.blocks(Home::Region(key));
        let found = blocks.into_iter().enumerate().find_map(|(panel, (block, _))| {
            block.buttons.iter().find_map(|b| match b.view {
                Some((view, ViewPart::Item(n))) if block.views.get(view)?.items.get(n)?.is_highlighted => {
                    Some((ViewAt { key, panel, view }, n))
                }
                _ => None,
            })
        });
        let Some((at, item)) = found else { return false };
        let done = self.view_item_activate(at, item);
        self.view_changed(at, done);
        true
    }

    /// `region_views_clear_search_highlight`, when the pointer moves.
    pub(super) fn views_clear_highlight(&mut self, xy: [i32; 2]) {
        let Some((key, _)) = self.region_at(xy) else { return };
        let Some(Content::Panels(all, _)) = self.shown.get_mut(&key).map(|s| &mut s.content) else { return };
        for n in 0..panel::flat(all).len() {
            let views = panel::flat_mut(all, n).into_iter().flat_map(|b| &mut b.views);
            for i in views.flat_map(|v| &mut v.items) {
                i.is_highlighted = false;
            }
        }
    }

    /// `handle_viewlist_items_hover`: the row under the pointer lights up also when another button is over it.
    /// Whether anything changed.
    pub(super) fn light_rows(&mut self, key: RegionKey, xy: [i32; 2]) -> bool {
        let here = self.region_at(xy).filter(|r| r.0 == key).map(|r| r.1);
        let (blocks, eps) = self.blocks(Home::Region(key));
        let is_row = |b: &Button| matches!(b.kind, ButtonType::ViewItem | ButtonType::ListRow);
        if !blocks.iter().any(|(block, _)| block.buttons.iter().any(is_row)) {
            return false;
        }
        let mut lit = None;
        for (panel, (block, offset)) in blocks.into_iter().enumerate() {
            let at = here.map(|at| super::drag_toggle::to_block(block, offset, eps, at));
            let over = |kind: ButtonType| {
                let hit =
                    |b: &Button| at.is_some_and(|at| b.kind == kind && windowmanager::rct::isect_ptf(&b.rect, at));
                block.buttons.iter().rposition(hit)
            };
            let highlighted = block.buttons.iter().position(|b| match b.view {
                Some((v, ViewPart::Item(n))) => {
                    block.views.get(v).and_then(|v| v.items.get(n)).is_some_and(|i| i.is_highlighted)
                }
                _ => false,
            });
            let rows = [highlighted, over(ButtonType::ViewItem), over(ButtonType::ListRow)];
            for (rank, row) in rows.into_iter().enumerate() {
                if let Some(row) = row
                    && lit.is_none_or(|(r, _, _)| rank < r)
                {
                    lit = Some((rank, panel, row));
                }
            }
        }
        let Some(Content::Panels(all, _)) = self.shown.get_mut(&key).map(|s| &mut s.content) else { return false };
        let mut changed = false;
        for n in 0..panel::flat(all).len() {
            let buttons = panel::flat_mut(all, n).into_iter().flat_map(|b| b.buttons.iter_mut().enumerate());
            for (i, b) in buttons.filter(|(_, b)| is_row(b)) {
                let on = lit.is_some_and(|(_, panel, row)| (panel, row) == (n, i));
                changed |= on != b.has(flag::HOVER);
                b.flag = if on { b.flag | flag::HOVER } else { b.flag & !flag::HOVER };
            }
        }
        if changed {
            self.redraw_region(key, false);
        }
        changed
    }

    // Dragging.

    /// The events after a press on an item: the drag begins, goes on and ends. True for those nothing else gets.
    pub(super) fn item_press_event(&mut self, e: &Event) -> bool {
        let released = e.kind == LEFTMOUSE && e.val == KM_RELEASE;
        match self.item_press.take() {
            None => false,
            Some(ItemPress::Wait { at, start }) => {
                if released {
                    return false;
                }
                let away = (start[0] - e.xy[0]).abs() + (start[1] - e.xy[1]).abs();
                let half = windowmanager::userdef::unit(&self.ctx.user) / 2;
                let is_drag = e.kind == MOUSEMOVE && away > self.drag_threshold(e).min(half);
                self.item_press = Some(if is_drag {
                    // `create_drag_data`: what is selected but the first, which stays the first.
                    let object = self.view(at).and_then(|v| v.of);
                    let keys = self.scripts.s.read(|r| {
                        let all = object.map_or(Ok(None), |ob| shape_keys::blocks(r, ob))?;
                        let mut keys = Vec::new();
                        for block in all.into_iter().flat_map(|b| b.1).skip(1) {
                            if shape_keys::is_selected(r, block)? {
                                keys.push(block);
                            }
                        }
                        Ok(keys)
                    });
                    ItemPress::Drag { keys: keys.unwrap_or_default(), timer: None }
                } else {
                    ItemPress::Wait { at, start }
                });
                false
            }
            Some(ItemPress::Drag { keys, mut timer }) => {
                let cancel = matches!(e.kind, EVT_ESCKEY | RIGHTMOUSE);
                if released || cancel {
                    if let Some(t) = timer {
                        self.ctx.timers.remove(t);
                    }
                    if released {
                        self.view_drop(&keys, e.xy);
                    }
                    return true;
                }
                if !keys.is_empty() && matches!(e.kind, MOUSEMOVE | TIMER) {
                    self.scroll_at_borders(&mut timer, e);
                }
                self.item_press = Some(ItemPress::Drag { keys, timer });
                false
            }
        }
    }

    /// `region_view_scroll_at_borders`.
    fn scroll_at_borders(&mut self, timer: &mut Option<TimerId>, e: &Event) {
        let unit = windowmanager::userdef::unit(&self.ctx.user);
        let margin = (unit / 3) as f32;
        let near = self.view_near(e.xy, unit).and_then(|(at, y, r)| {
            let up = y > r[3] as f32 - margin;
            (up || y < r[2] as f32 + margin).then_some((at, up))
        });
        match (near, *timer) {
            (None, Some(t)) => {
                self.ctx.timers.remove(t);
                *timer = None;
            }
            (Some(_), None) => {
                let now = self.clock.elapsed().as_secs_f64();
                *timer = Some(self.ctx.timers.add(Some(self.win), TIMER, DRAG_SCROLL_SPEED, now));
            }
            (Some((at, up)), Some(t)) if e.kind == TIMER && e.timer == Some(t) => {
                if let Some(v) = self.view_mut(at) {
                    v.scroll += if up { -1 } else { 1 };
                }
                self.redraw_region(at.key, true);
            }
            _ => {}
        }
    }

    /// `region_views_find_drop_target_at`.
    fn drop_target_at(&self, xy: [i32; 2]) -> Option<(ViewAt, usize)> {
        let has_data =
            |(at, n): &(ViewAt, usize)| self.view(*at).and_then(|v| v.items.get(*n)).is_some_and(|i| i.data.is_some());
        if let Some(found) = self.view_item_at(xy).filter(has_data) {
            return Some(found);
        }
        // Outside of the items: before the first or after the last that is shown.
        let (at, ..) = self.view_near(xy, windowmanager::userdef::unit(&self.ctx.user))?;
        let mut found = None;
        for n in 0..self.view(at)?.items.len() {
            let Some([bottom, top]) = self.item_rect(at, n).filter(|_| has_data(&(at, n))) else { continue };
            let y = xy[1] as f32;
            if (found.is_none() && y > top) || y < bottom {
                found = Some((at, n));
            }
        }
        found
    }

    /// `UI_OT_view_drop`: `drop_target_apply_drop` with `ShapeKeyDropTarget::on_drop`.
    fn view_drop(&mut self, keys: &[DataPtr], xy: [i32; 2]) {
        let Some((at, item)) = self.drop_target_at(xy).filter(|_| !keys.is_empty()) else { return };
        let Some([bottom, top]) = self.item_rect(at, item) else { return };
        // The upper half is before the item, the lower one after it.
        let y = xy[1] as f32;
        let mut before = y >= bottom && y - bottom > (top - bottom) / 2.0;
        let Some(v) = self.view(at) else { return };
        let is_inside = self.view_near(xy, 0).is_some_and(|n| n.0 == at);
        if is_inside && (v.order == 2 || (v.order == 1 && self.view_item_at(xy).is_some())) {
            before = !before;
        }
        let (Some(object), Some((target, _))) = (v.of, v.items.get(item).and_then(|i| i.data)) else { return };
        let moved = self.scripts.s.write(|r| {
            let place = |r: &rna::Rna<'_>, block: DataPtr| -> Res<Option<usize>> {
                Ok(shape_keys::blocks(r, object)?.and_then(|b| b.1.iter().position(|b| *b == block)))
            };
            let Some(mut to) = place(r, target)? else { return Ok(false) };
            let first = keys.first().map_or(Ok(None), |k| place(r, *k))?;
            if before {
                if to == 0 {
                    return Ok(false);
                }
                to -= usize::from(first.is_none_or(|f| f < to));
            } else {
                to += usize::from(first.is_some_and(|f| f > to));
            }
            for (n, key) in keys.iter().enumerate() {
                let Some(from) = place(r, *key)? else { continue };
                // Each goes after the one before it.
                to += usize::from(n > 0 && from > to);
                shape_keys::keyblock_move(r, object, from, to)?;
            }
            if let Some(data) = r.main()?.follow(object.offset(std::mem::offset_of!(dna::Object, data)))? {
                r.id_tag_update(data, ID_RECALC_GEOMETRY as i32);
            }
            r.add_notifier((NC_OBJECT | ND_DRAW) as i32, Some(object));
            Ok(true)
        });
        if moved.as_ref().is_ok_and(|m| !m) {
            return;
        }
        self.view_changed(at, moved.map(|_| ()));
    }
}

fn view_poll(p: &Program) -> bool {
    p.view_focused().is_some()
}

fn select_exec(p: &mut Program, op: &Operator, xy: [i32; 2], wait: bool) -> i32 {
    let Some((at, ..)) = p.view_near(xy, 0) else { return status::CANCELLED };
    let item = p.view_item_at(xy).map(|i| i.1);
    let done = p.view_click(at, item, [op.boolean("extend"), op.boolean("range_select"), wait]);
    let ret = *done.as_ref().unwrap_or(&status::CANCELLED);
    p.view_changed(at, done.map(|_| ()));
    ret
}

/// `WM_generic_select_invoke`: with a press on what is selected, the others stay until it is let go.
fn select_invoke(p: &mut Program, op: &mut Operator, e: &Event) -> i32 {
    op.customdata = Some(Box::new((e.kind, e.xy)));
    select_exec(p, op, e.xy, e.val == KM_PRESS) | status::PASS_THROUGH
}

/// `WM_generic_select_modal`.
fn select_modal(p: &mut Program, op: &mut Operator, e: &Event) -> i32 {
    let start = op.customdata.as_ref().and_then(|c| c.downcast_ref::<(EventType, [i32; 2])>()).copied();
    let Some((kind, xy)) = start else { return status::CANCELLED };
    if e.kind == kind && e.val == KM_RELEASE {
        return select_exec(p, op, xy, false) | status::PASS_THROUGH;
    }
    if is_mouse_motion(e.kind) {
        let threshold = drag_threshold(&p.ctx.user, e);
        if (xy[0] - e.xy[0]).abs() > threshold || (xy[1] - e.xy[1]).abs() > threshold {
            return status::FINISHED | status::PASS_THROUGH;
        }
    }
    status::RUNNING_MODAL | status::PASS_THROUGH
}

fn rename_poll(p: &Program) -> bool {
    let v = p.view_focused().and_then(|at| p.view(at)).filter(|v| v.rename.is_none());
    v.is_some_and(|v| v.active().and_then(|n| v.items.get(n)).is_some_and(|i| i.data.is_some()))
}

fn rename_exec(p: &mut Program, _: &mut Operator) -> i32 {
    let height = p.row_height();
    let Some(at) = p.view_focused() else { return status::CANCELLED };
    let Some(v) = p.view_mut(at) else { return status::CANCELLED };
    v.scroll_to_active(true, height);
    if let Some(item) = v.active() {
        p.view_begin_rename(at, item);
    }
    status::FINISHED
}

/// `view_item_delete_invoke` with `ShapeKeyItem::delete_item`.
fn delete_invoke(p: &mut Program, _: &mut Operator, _: &Event) -> i32 {
    let Some(at) = p.view_focused() else { return status::CANCELLED };
    let Some(v) = p.view(at) else { return status::CANCELLED };
    let Some(object) = v.of else { return status::FINISHED };
    let gone = v.visible().filter(|(_, i)| i.is_active || i.is_selected).filter_map(|(_, i)| Some(i.data?.0));
    let gone: Vec<_> = gone.collect();
    let mut is_shape_kept = true;
    let done = p.scripts.s.write(|r| {
        for block in gone {
            is_shape_kept &= shape_keys::object_shapekey_remove(r, object, block)?;
            r.id_tag_update(object, ID_RECALC_GEOMETRY as i32);
            r.relations_tag_update();
            r.add_notifier((NC_OBJECT | ND_DRAW) as i32, None);
        }
        Ok(())
    });
    if !is_shape_kept {
        p.not_ported("the shape of curves and lattices after their first shape key is removed");
    }
    p.view_changed(at, done);
    status::FINISHED
}

fn navigate_invoke(p: &mut Program, op: &mut Operator, _: &Event) -> i32 {
    let height = p.row_height();
    let Some(at) = p.view_focused() else { return status::CANCELLED };
    let next = p.view(at).and_then(|v| match op.enum_id("direction") {
        "UP" => v.navigate(true),
        "DOWN" => v.navigate(false),
        // In a flat list nothing opens: the active item, or the first that is shown.
        "RIGHT" => {
            let first = v.visible().next().map(|i| i.0);
            v.visible().filter(|(_, i)| i.is_active).last().map(|i| i.0).or(first)
        }
        _ => None,
    });
    if next.is_some() {
        let done = p.view_click(at, next, [false; 3]).map(|_| ());
        if let Some(v) = p.view_mut(at) {
            v.scroll_to_active(false, height);
        }
        p.view_changed(at, done);
    }
    p.redraw_region(at.key, true);
    status::FINISHED
}

fn focus_invoke(p: &mut Program, _: &mut Operator, _: &Event) -> i32 {
    let height = p.row_height();
    let Some(at) = p.view_focused() else { return status::CANCELLED };
    if let Some(v) = p.view_mut(at) {
        v.scroll_to_active(true, height);
    }
    p.redraw_region(at.key, true);
    status::FINISHED
}

fn page_invoke(p: &mut Program, op: &mut Operator, _: &Event) -> i32 {
    let height = p.row_height();
    let Some(at) = p.view_focused() else { return status::CANCELLED };
    let page = match op.enum_id("scroll_direction") {
        "DOWN" => Page::Down,
        "TOP" => Page::Top,
        "BOTTOM" => Page::Bottom,
        _ => Page::Up,
    };
    if let Some(v) = p.view_mut(at) {
        v.page(page, height);
    }
    p.redraw_region(at.key, true);
    status::FINISHED
}

fn scroll_invoke(p: &mut Program, _: &mut Operator, e: &Event) -> i32 {
    let height = p.row_height();
    let by = match e.kind {
        WHEELUPMOUSE => -1,
        WHEELDOWNMOUSE => 1,
        _ => return status::CANCELLED,
    };
    let Some(at) = p.view_focused() else { return status::CANCELLED };
    let Some(v) = p.view_mut(at) else { return status::CANCELLED };
    if v.rows(height) >= v.tot_items {
        // The region scrolls instead.
        return status::PASS_THROUGH;
    }
    v.scroll += by;
    p.redraw_region(at.key, true);
    status::FINISHED
}

const SELECT_PROPS: &[PropDef] = &[
    PropDef::new("extend", PropDefault::Bool(false)).skip_save(),
    PropDef::new("range_select", PropDefault::Bool(false)).skip_save(),
];
const NAVIGATE_PROPS: &[PropDef] = &[PropDef::new("direction", PropDefault::Enum("UP"))];
const PAGE_PROPS: &[PropDef] = &[PropDef::new("scroll_direction", PropDefault::Enum("UP"))];

pub fn register(ots: &mut OperatorTypes<Program>) {
    let new = |idname, name| {
        let mut ot = OperatorType::new(idname, name);
        ot.poll = Some(view_poll as fn(&Program) -> bool);
        ot.flag = otype_flag::INTERNAL;
        ot
    };
    let mut ot = new("ui.view_scroll", "View Scroll");
    ot.invoke = Some(scroll_invoke);
    ots.append(ot);
    let mut ot = new("ui.view_item_rename", "Rename View Item");
    ot.exec = Some(rename_exec);
    ot.poll = Some(rename_poll);
    ots.append(ot);
    let mut ot = new("ui.view_item_select", "Select View Item");
    ot.invoke = Some(select_invoke);
    ot.modal = Some(select_modal);
    ot.props = SELECT_PROPS;
    ots.append(ot);
    let mut ot = new("ui.view_item_delete", "Delete");
    ot.invoke = Some(delete_invoke);
    ots.append(ot);
    let mut ot = new("ui.view_item_navigate", "View Navigate");
    ot.invoke = Some(navigate_invoke);
    ot.props = NAVIGATE_PROPS;
    ots.append(ot);
    let mut ot = new("ui.view_item_focus", "Focus Active Item");
    ot.invoke = Some(focus_invoke);
    ots.append(ot);
    let mut ot = new("ui.view_item_page_scroll", "Scroll page");
    ot.invoke = Some(page_invoke);
    ot.props = PAGE_PROPS;
    ots.append(ot);
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::super::outliner_ops::tests::{lay_out, open};
    use super::*;
    use editors::context::list_items;
    use editors::interface::button::ButtonType as B;
    use serde_json::{Value, json};
    use std::path::Path;
    use windowmanager::AreaRef;

    /// What `record` of tools/shape_key_tree_reference.py writes.
    fn state(p: &mut Program, key: RegionKey) -> Value {
        let region = p.place(key).region.unwrap();
        let mut all = Vec::new();
        let window = p.ctx.region(p.win, key.0, key.1).unwrap().winrct;
        let shown = &p.shown[&key];
        let Content::Panels(panels, _) = &shown.content else { panic!("no panels") };
        for panel in panel::flat(panels).into_iter().filter(|p| p.kind.idname == "DATA_PT_shape_keys") {
            let offset = [shown.offset[0] + panel.at[0] as f32, shown.offset[1] + panel.at[1] as f32];
            for b in &panel.block.buttons {
                let kinds = [B::Text, B::Toggle, B::IconToggleN, B::Scroll, B::Label, B::Grip, B::ViewItem];
                let text = match b.view {
                    // Blender keeps what is typed apart from the text of the button.
                    Some((v, ViewPart::Search)) => panel.block.views[v].search.as_str(),
                    Some((_, ViewPart::Rename)) => "",
                    _ if matches!(b.kind, B::Label | B::Text) => b.drawstr.as_str(),
                    _ => "",
                };
                if !kinds.contains(&b.kind) || (b.kind == B::Label && text.is_empty()) {
                    continue;
                }
                let r = panel.block.pixel_rect(&b.rect, offset);
                let places = [r.xmin + window.xmin, r.xmax + window.xmin, r.ymin + window.ymin, r.ymax + window.ymin];
                all.push(json!([b.kind as i32 + 1, text, b.flag & flag::SELECT, places]));
            }
        }
        let data = p.data.borrow();
        let data: &dyn RnaData = &*data;
        let views = list_items(data, region, &data.dna::<dna::ARegion>(region).unwrap().view_states);
        let views = views.into_iter().map(|l| *data.dna::<dna::uiViewStateLink>(l).unwrap());
        let kept: Vec<_> = views
            .map(|l| {
                let (s, name) = (l.state, dna::str_of(&l.idname).into_owned());
                let search = dna::str_of(&s.search_string).into_owned();
                json!([name, s.custom_height, s.scroll_offset, s.flag, s.invert_sort_type, search])
            })
            .collect();
        let ob = data.ids(*b"OB").into_iter().find(|o| data.dna::<dna::ID>(*o).unwrap().name.starts_with(b"OBCube\0"));
        let ob = ob.unwrap();
        let r = rna::Rna::new(p.scripts.s.brna, data);
        let blocks = shape_keys::blocks(&r, ob).unwrap().unwrap().1;
        let of = |b: &DataPtr| *data.dna::<dna::KeyBlock>(*b).unwrap();
        let names: Vec<_> = blocks.iter().map(|b| dna::str_of(&of(b).name).into_owned()).collect();
        let keys: Vec<_> = blocks
            .iter()
            .zip(&names)
            .map(|(b, name)| {
                let kb = of(b);
                // `KeyBlock.pos` is a hundredth of what is shown.
                let frame = (f64::from(kb.pos * 100.0) * 1000.0).round() / 1000.0;
                json!([name, kb.flag >> 1 & 1, names[kb.relative as usize], frame])
            })
            .collect();
        json!([kept, data.dna::<dna::Object>(ob).unwrap().shapenr - 1, keys, all])
    }

    fn kind_of(name: &str) -> EventType {
        match name {
            "MOUSEMOVE" => MOUSEMOVE,
            "LEFTMOUSE" => LEFTMOUSE,
            "WHEELUPMOUSE" => WHEELUPMOUSE,
            "WHEELDOWNMOUSE" => WHEELDOWNMOUSE,
            "BACK_SPACE" => EVT_BACKSPACEKEY,
            "RET" => EVT_RETKEY,
            "ESC" => EVT_ESCKEY,
            "LEFT_ARROW" => EVT_LEFTARROWKEY,
            "RIGHT_ARROW" => EVT_RIGHTARROWKEY,
            "UP_ARROW" => EVT_UPARROWKEY,
            "DOWN_ARROW" => EVT_DOWNARROWKEY,
            "HOME" => EVT_HOMEKEY,
            "END" => EVT_ENDKEY,
            "DEL" => EVT_DELKEY,
            "PAGE_UP" => EVT_PAGEUPKEY,
            "PAGE_DOWN" => EVT_PAGEDOWNKEY,
            "NUMPAD_PERIOD" => EVT_PADPERIOD,
            "NUMPAD_ASTERIX" => EVT_PADASTERKEY,
            "PERIOD" => EVT_PERIODKEY,
            "SPACE" => EVT_SPACEKEY,
            "ONE" => EVT_ONEKEY,
            "TWO" => EVT_TWOKEY,
            "F2" => EVT_F2KEY,
            letter => EventType::from(letter.as_bytes()[0].to_ascii_lowercase()),
        }
    }

    /// Presses, keys, the wheel, drags and typing over the tree of shape keys, event by event, against what
    /// Blender's window manager leaves and draws.
    #[test]
    fn the_shape_key_tree_does_what_blenders_does() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let read = std::fs::read_to_string(root.join("tests/data/shape_key_tree.json")).unwrap();
        let want: Value = serde_json::from_str(&read).unwrap();
        let (mut checks, mut wrong) = (0, Vec::new());
        for set in want["sets"].as_array().unwrap() {
            let mut p = open(&root.join(set["file"].as_str().unwrap()));
            let area = p.ctx.area_refs(p.win).into_iter().find(|&a| {
                matches!(a, AreaRef::Screen(_))
                    && p.ctx.area(p.win, a).unwrap().spacetype == windowmanager::space::space_type::PROPERTIES
            });
            let area = area.unwrap();
            let regions = p.ctx.area(p.win, area).unwrap().regionbase.ids();
            let main = |r: &windowmanager::RegionId| p.ctx.region(p.win, area, *r).unwrap().regiontype == 0;
            let key = (area, regions.into_iter().find(main).unwrap());
            lay_out(&mut p);
            let (mut hers, mut problems) = (set["first"].clone(), 0);
            let mut check = |what: String, ours: Value, hers: &Value| {
                for (i, name) in ["view", "active", "keys", "buttons"].into_iter().enumerate() {
                    checks += 1;
                    if ours[i] != hers[i] {
                        let first = ours[i].as_array().zip(hers[i].as_array()).map(|(a, b)| {
                            let n = a.iter().zip(b).position(|(a, b)| a != b).unwrap_or(a.len().min(b.len()));
                            let item = |v: &Vec<Value>| v.get(n).map(Value::to_string);
                            (n, item(a), item(b), a.len(), b.len())
                        });
                        wrong.push(format!("{what} {name}: {first:?}"));
                    }
                }
            };
            check(format!("{} at first", set["file"]), state(&mut p, key), &hers);
            for (n, step) in set["steps"].as_array().unwrap().iter().enumerate() {
                for (i, e) in step["events"].as_array().unwrap().iter().enumerate() {
                    let (kind, val) = (kind_of(e[0].as_str().unwrap()), e[1].as_i64().unwrap() as i16);
                    let at = [0, 1].map(|n| e[2][n].as_i64().unwrap() as i32);
                    let (mods, text) = (e[3].as_str().unwrap(), e[4].as_str().unwrap());
                    let held = [("ctrl", EVT_LEFTCTRLKEY), ("shift", EVT_LEFTSHIFTKEY)];
                    let held = held.into_iter().find(|h| h.0 == mods).map(|h| h.1);
                    let time = n as u64 * 1000;
                    if let Some(k) = held {
                        p.event(k, KM_PRESS, at, "", time);
                    }
                    // The second press becomes the double click by itself.
                    p.event(kind, if val == KM_DBL_CLICK { KM_PRESS } else { val }, at, text, time);
                    if let Some(k) = held {
                        p.event(k, KM_RELEASE, at, "", time);
                    }
                    // Drawn twice, as there: for the move in place that some events ask for.
                    for _ in 0..2 {
                        p.tag_all_regions();
                        lay_out(&mut p);
                    }
                    if step["after"][i].is_array() {
                        hers = step["after"][i].clone();
                    }
                    check(format!("step {n} ({}) event {i} {e}", step["way"]), state(&mut p, key), &hers);
                    if p.problems.len() > problems {
                        problems = p.problems.len();
                        println!("PROBLEM step {n} ({}) event {i} {e}: {:?}", step["way"], p.problems.last());
                    }
                }
            }
            println!("problems: {:?}, not ported: {:?}", p.problems, p.not_ported);
        }
        println!("tree: {checks} checks, {} differ", wrong.len());
        for w in wrong.iter().take(60) {
            println!("TREE {w}");
        }
        assert!(wrong.is_empty(), "{} of {checks} differ", wrong.len());
    }
}
