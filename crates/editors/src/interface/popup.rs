// SPDX-FileCopyrightText: 2008 Blender Authors. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! What opens from a button: menus, the items of a property, and pop-overs.
//!
//! Ported from editors/interface/regions/interface_region_popup.cc, interface_region_menu_popup.cc and
//! interface_region_popover.cc, and `block_bounds_calc_text` and `def_but_rna__menu` of
//! editors/interface/interface.cc (v5.3.1). Menus at the pointer, pie menus, scrolling in a menu
//! longer than the window and the keys of items wait for events.

use super::button::{Block, Button, ButtonType, Emboss, block_flag, direction, flag};
use super::items::{Items, Link, Separator};
use super::layout::{Builder, LayoutId, LayoutType};
use super::property::{PropertyUi, rect_at};
use super::style::{Ui, style_scaled};
use super::widgets::{draw_block, draw_menu_back, draw_popover_back};
use crate::regions::Place;
use blenfont::Icon;
use dna::{rctf, rcti};
use interface::list::DrawList;

/// `UI_SCREEN_MARGIN`.
const SCREEN_MARGIN: f32 = 10.0;
/// `UI_POPOVER_WIDTH_UNITS`.
pub const POPOVER_WIDTH: f32 = 10.0;

/// The button something opens from.
#[derive(Clone)]
pub struct Opener {
    pub kind: ButtonType,
    /// Where it is in the window's pixels.
    pub rect: rctf,
    pub has_text: bool,
    /// It is an item of a menu, so that the next opens beside it.
    pub in_menu: bool,
    /// Its region is a header at the bottom of an area, or has panels: then up is better.
    pub upwards: bool,
}

/// An open menu or pop-over.
#[derive(Clone)]
pub struct Popup {
    /// Its buttons, in the pixels of its own region.
    pub block: Block,
    /// Its region in the window, with room for the shadow.
    pub region: rcti,
    /// The back, in its region.
    back: rcti,
    /// Where the arrow of a pop-over points, in its region.
    arrow: f32,
    /// What could not be shown, with how often.
    pub problems: Vec<(String, usize)>,
}

/// `UI_MENU_PADDING`.
fn menu_padding(ui: &Ui<'_>) -> i32 {
    (0.2 * ui.unit() as f32) as i32
}

/// `UI_POPUP_MENU_TOP`.
fn menu_top(ui: &Ui<'_>) -> f32 {
    (10.0 * ui.scale()).trunc()
}

/// Opens a menu `fill` puts the items into (`block_func_POPUP`). `window` is the window's size.
pub fn menu(
    p: &Place<'_, '_>,
    name: &str,
    from: &Opener,
    window: [i32; 2],
    fill: impl FnOnce(&mut Items<'_, '_>, LayoutId),
) -> Popup {
    let ui = &p.ui;
    let unit = ui.unit();
    let mut b = Builder::new(p.ui, name, Emboss::Pulldown);
    b.block.flag |= block_flag::POPUP_MEMORY | block_flag::LOOP;
    let root = b.begin(LayoutType::Menu, false, 0, 0, 200, 0, menu_padding(ui));
    let mut i = Items::new(b, p.rna, p.unit, root);
    i.area.clone_from(&p.area);
    fill(&mut i, root);
    i.finish();
    i.b.resolve();
    let problems = i.problems.take();
    let mut block = i.b.block;
    block.flag |= block_flag::MOVEMOUSE_QUIT | block_flag::NUMSELECT;
    block.popup_theme = true;
    // As wide as its button, or wide enough for menus of icons.
    let least = if from.has_text { from.rect.xmax - from.rect.xmin } else { (unit * 9) as f32 };
    text_bounds(ui, &mut block, 3.0 * unit as f32, least);
    let wanted = match (from.in_menu, from.upwards) {
        (true, _) => direction::RIGHT,
        (_, true) => direction::UP,
        _ => direction::DOWN,
    };
    let submenu = if block.contains_submenu { 6.0 * ui.scale() } else { 0.0 };
    for b in &mut block.buttons {
        b.rect.xmax += submenu;
    }
    if block.buttons.is_empty() {
        block.rect = rctf { xmin: 0.0, xmax: 20.0, ymin: 0.0, ymax: 20.0 };
    } else {
        block.calculate_bounds(0.0);
    }
    place(ui, block, from, wanted, false, window, problems)
}

/// Opens a pop-over, `width` units wide (`block_func_POPOVER`).
pub fn popover(
    p: &Place<'_, '_>,
    name: &str,
    from: &Opener,
    window: [i32; 2],
    width: f32,
    fill: impl FnOnce(&mut Items<'_, '_>, LayoutId),
) -> Popup {
    let ui = &p.ui;
    let unit = ui.unit();
    let mut b = Builder::new(p.ui, name, Emboss::Emboss);
    b.block.flag |= block_flag::KEEP_OPEN | block_flag::POPOVER | block_flag::LOOP;
    let width = if width == 0.0 { POPOVER_WIDTH } else { width };
    let root = b.begin(LayoutType::Panel, false, 0, 0, (width * unit as f32) as i32, 0, 0);
    let mut i = Items::new(b, p.rna, p.unit, root);
    i.area.clone_from(&p.area);
    fill(&mut i, root);
    let size = [window[0], window[1]];
    let (mut block, _, problems) = crate::regions::finish(i, size, ui.scale(), 0.0);
    block.popup_theme = true;
    // `block_bounds_calc` with a margin around.
    block.calculate_bounds((unit / 2) as f32);
    let least = from.rect.xmax - from.rect.xmin;
    block.rect.xmax = block.rect.xmax.max(block.rect.xmin + least);
    let wanted = match (from.in_menu, from.upwards) {
        (true, _) => direction::RIGHT,
        (_, true) => direction::UP,
        _ => direction::DOWN,
    };
    place(ui, block, from, wanted, !from.in_menu, window, problems)
}

/// `block_bounds_calc_text`: every column as wide as its longest text.
fn text_bounds(ui: &Ui<'_>, block: &mut Block, extra: f32, least: f32) {
    let fs = ui.style.widget;
    let row =
        |a: &Button, b: &Button| a.align_group != 0 && a.align_group == b.align_group && a.rect.xmin != b.rect.xmin;
    let n = block.buttons.len();
    let (mut first, mut left, mut widest, mut i) = (0, 0f32, 0f32, 0);
    let set = |block: &mut Block, from: usize, to: usize, x0: f32, x1: f32, last: bool| {
        let mut k = from;
        while k < to {
            let here = block.buttons.get(k).zip(block.buttons.get(k + 1)).is_some_and(|(a, b)| row(a, b));
            if last && here {
                // Items side by side stay as they are.
                let group = block.buttons.get(k).map_or(0, |b| b.align_group);
                while block.buttons.get(k).is_some_and(|b| b.align_group == group) {
                    k += 1;
                }
                continue;
            }
            if let Some(b) = block.buttons.get_mut(k) {
                (b.rect.xmin, b.rect.xmax) = (x0, x1);
            }
            k += 1;
        }
    };
    while i < n {
        let Some(b) = block.buttons.get(i) else { break };
        if !matches!(b.kind, ButtonType::Sepr | ButtonType::SeprLine | ButtonType::SeprSpacer) {
            widest = widest.max(ui.string_width(&fs, &b.drawstr, 1.0) as f32);
        }
        if block.buttons.get(i + 1).is_some_and(|next| row(b, next)) {
            let group = b.align_group;
            let mut width = 0.0;
            while let Some(b) = block.buttons.get_mut(i).filter(|b| b.align_group == group) {
                width += b.rect.xmax - b.rect.xmin;
                b.rect.xmin += left;
                b.rect.xmax += left;
                i += 1;
            }
            widest = widest.max(width);
            i -= 1;
        }
        let ends = block.buttons.get(i).zip(block.buttons.get(i + 1)).is_some_and(|(a, b)| a.rect.xmin < b.rect.xmin);
        if ends {
            set(block, first, i + 1, left, left + widest + extra, false);
            left += widest + extra;
            (widest, first) = (0.0, i + 1);
        }
        i += 1;
    }
    set(block, first, n, left, (left + widest + extra).max(least), true);
}

/// `popup_block_position`, `popup_block_clip` and the region `popup_block_refresh` makes.
fn place(
    ui: &Ui<'_>,
    mut block: Block,
    from: &Opener,
    wanted: i32,
    centered: bool,
    window: [i32; 2],
    problems: Vec<(String, usize)>,
) -> Popup {
    use direction::{DOWN, LEFT, RIGHT, UP};
    let unit = ui.unit() as f32;
    let but = from.rect;
    let window = window.map(|v| v as f32);
    let width = |r: &rctf| r.xmax - r.xmin;
    // Not a little wider than the button, where its round corner would show below.
    let delta = width(&block.rect) - width(&but);
    if delta >= 0.0 && delta < 0.5 * unit {
        let right = block.rect.xmax;
        for b in block.buttons.iter_mut().filter(|b| b.rect.xmax == right) {
            b.rect.xmax -= delta;
        }
        block.rect.xmax -= delta;
    }

    let size = [(width(&block.rect) + 0.2 * unit).trunc(), (block.rect.ymax - block.rect.ymin + 0.2 * unit).trunc()];
    let middle = if centered { (size[0] / 2.0).trunc() } else { 0.0 };
    let left = but.xmin - size[0] + middle > 0.0;
    let right = but.xmax + size[0] - middle < window[0];
    let mut down = but.ymin - size[1] > 0.0;
    let mut up = but.ymax + size[1] < window[1];
    if !up && !down {
        up = but.ymin - size[1] < window[1] - but.ymax - size[1];
        down = !up;
    }
    let mut first = wanted;
    let mut second = if first & (LEFT | RIGHT) != 0 { DOWN } else { LEFT };
    if left || right {
        first = match first {
            LEFT if !left => RIGHT,
            RIGHT if !right => LEFT,
            f => f,
        };
        // Which edges are in line, not where it goes.
        second = match second {
            LEFT if !right => RIGHT,
            RIGHT if !left => LEFT,
            s => s,
        };
    }
    first = match first {
        UP if !up => DOWN,
        DOWN if !down => UP,
        f => f,
    };
    if second == DOWN && !down {
        second = UP;
    }

    // Over the button's edge, so that nothing is between them.
    let overlap = ui.pixel().max(1.0);
    let padding = menu_padding(ui) as f32;
    let r = block.rect;
    let beside = if second == UP { but.ymin - r.ymin - padding } else { but.ymax - r.ymax + padding };
    let below = if second == RIGHT { but.xmax - r.xmax + middle } else { but.xmin - r.xmin - middle };
    let mut by = match first {
        LEFT => [(but.xmin - r.xmax) + overlap, beside],
        RIGHT => [(but.xmax - r.xmin) - overlap, beside],
        UP => [below, (but.ymax - r.ymin) - overlap],
        _ => [below, (but.ymin - r.ymax) + overlap],
    };
    if centered {
        by[0] += width(&but) / if second == LEFT { 2.0 } else { -2.0 };
    }
    translate(&mut block, by);

    // Which corners are round: the sides the button is at aren't.
    if width(&block.rect) <= width(&but) + 1.0 {
        second &= !(LEFT | RIGHT);
    } else if block.rect.xmin < 0.0 || block.rect.xmax > window[0] {
        second |= LEFT | RIGHT;
    }
    let alone = matches!(from.kind, ButtonType::Popover) || first & (LEFT | RIGHT) != 0;
    block.direction = if alone { first } else { first | second };
    if centered && matches!(block.direction, UP | DOWN) {
        let by = if block.direction == DOWN { -0.5 * unit } else { 0.5 * unit };
        translate(&mut block, [0.0, by]);
    }

    // `popup_block_clip`.
    let before = block.rect.xmin;
    let mut r = block.rect;
    if r.xmax > window[0] - SCREEN_MARGIN {
        let by = window[0] - SCREEN_MARGIN - r.xmax;
        (r.xmin, r.xmax) = (r.xmin + by, r.xmax + by);
    }
    if r.xmin < SCREEN_MARGIN {
        let by = SCREEN_MARGIN - r.xmin;
        (r.xmin, r.xmax) = (r.xmin + by, r.xmax + by);
    }
    r.ymin = r.ymin.max(SCREEN_MARGIN);
    r.ymax = r.ymax.min(window[1] - menu_top(ui));
    for b in &mut block.buttons {
        b.rect.xmin += r.xmin - before;
        b.rect.xmax += r.xmin - before;
    }
    block.rect = r;

    let margin = 12.0 * ui.scale();
    let region = rcti {
        xmin: (r.xmin - margin) as i32,
        xmax: (r.xmax + margin) as i32,
        ymin: (r.ymin - margin) as i32,
        ymax: (r.ymax + menu_top(ui)) as i32,
    };
    let origin = [-region.xmin as f32, -region.ymin as f32];
    translate(&mut block, origin);
    let r = block.rect;
    let back = rcti { xmin: r.xmin as i32, xmax: r.xmax as i32, ymin: r.ymin as i32, ymax: r.ymax as i32 };
    // Buttons that don't fit aren't drawn (`popup_block_scrolltest`).
    for b in &mut block.buttons {
        if b.rect.ymin < r.ymin - 1.0 || b.rect.ymax > r.ymax + 1.0 {
            b.flag |= flag::SCROLLED;
        }
    }
    Popup { block, region, back, arrow: (but.xmin + but.xmax) / 2.0 + origin[0], problems }
}

/// `block_translate`.
fn translate(block: &mut Block, [x, y]: [f32; 2]) {
    for r in block.buttons.iter_mut().map(|b| &mut b.rect).chain(std::iter::once(&mut block.rect)) {
        (r.xmin, r.xmax, r.ymin, r.ymax) = (r.xmin + x, r.xmax + x, r.ymin + y, r.ymax + y);
    }
}

impl Popup {
    pub fn draw(&self, ui: &Ui<'_>, list: &mut DrawList) {
        if self.block.flag & block_flag::POPOVER != 0 {
            draw_popover_back(ui, list, &self.back, self.block.direction, self.arrow);
        } else {
            draw_menu_back(ui, list, &self.back, self.block.flag, self.block.direction, 1.0);
        }
        let size = [self.region.xmax - self.region.xmin + 1, self.region.ymax - self.region.ymin + 1];
        draw_block(ui, list, &self.block, [0.0; 2], size);
    }

    /// Whether a place of the window is on it.
    #[must_use]
    pub fn contains(&self, xy: [i32; 2]) -> bool {
        let (x, y) = (xy[0] - self.region.xmin, xy[1] - self.region.ymin);
        x >= self.back.xmin && x <= self.back.xmax && y >= self.back.ymin && y <= self.back.ymax
    }
}

/// `def_but_rna__menu`: the items of a button's property. Each is a `ButMenu` with the property and
/// its value as `hardmax`. `prior_label` says that a text before the button has its name already.
pub fn property_items(i: &mut Items<'_, '_>, root: LayoutId, link: &Link, named: bool, window: [i32; 2]) {
    let rna = i.rna;
    let Some(id) = i.ok(rna.definition(&link.ptr, link.prop)) else { return };
    let items = i.ok(rna.enum_items(&link.ptr, id)).map(|e| e.into_owned()).unwrap_or_default();
    let current = i.ok(rna.enum_get(&link.ptr, link.prop)).unwrap_or(0);
    let ui = i.b.ui;
    let (unit, scale) = (ui.unit(), ui.scale());
    let fs = style_scaled(ui.style, ui.user).widget;
    let is_title = |e: &rna::EnumPropertyItem| e.identifier.is_empty() && e.name.is_some();
    // As many rows as fit into half the window.
    let most = (((window[1] as f32 / 2.0 - unit as f32 * 3.0) / unit as f32) as i32 - 1).max(1);
    let (mut columns, mut rows, mut titles, mut in_column) = (1, 0, 0, 0);
    let (mut text_width, mut column_width) = (0f32, 0f32);
    for e in &items {
        in_column += 1;
        if in_column > 1 && (in_column > most || is_title(e)) {
            columns += 1;
            text_width += column_width;
            (column_width, in_column) = (0.0, 0);
        }
        if is_title(e) {
            titles += 1;
            in_column += 1;
        }
        if let Some(n) = e.name.as_deref().filter(|n| !n.is_empty()) {
            column_width = column_width.max(ui.string_width(&fs, n, 1.0) as f32 + 100.0 * scale);
        }
        rows = rows.max(in_column);
    }
    text_width += column_width;
    let total = items.len() as i32;
    if titles == 0 {
        columns = ((total + 20) / 20).max(1);
        if columns > 8 {
            columns = (total + 25) / 25;
        }
        if total / columns > most {
            columns = ((total + in_column) / most).max(1);
        }
        rows = (total / columns).max(1);
        while rows * columns < total {
            rows += 1;
        }
    }
    if columns > 1 && text_width > window[0] as f32 {
        (columns, rows) = (1, total);
    }
    let icons = items.iter().any(|e| e.icon != 0);
    let wide = [unit * 5, unit];
    i.set_current(root);
    let title = i.ok(rna.ui_name(&link.ptr, link.prop)).unwrap_or_default();
    if !title.is_empty() && titles == 0 && !named {
        i.add(ButtonType::Label, &title, Icon::NONE, rect_at([0; 2], wide));
        i.separator(root, 1.0, Separator::Auto);
    }
    let split = i.b.split(root, 0.0, false);
    let (mut end, mut column) = (0, split);
    for (a, e) in items.iter().enumerate() {
        let first = a == end;
        if first {
            let next = |b: usize, e: &rna::EnumPropertyItem| {
                (b - a).is_multiple_of(rows.max(1) as usize) || (columns > 1 && is_title(e))
            };
            end = items.iter().enumerate().skip(a + 1).find(|(b, e)| next(*b, e)).map_or(items.len(), |f| f.0);
            column = i.b.column(split, false);
            if titles > 0 && columns > 1 && !e.identifier.is_empty() {
                i.label(column, "", Icon::NONE);
                i.separator(column, 1.0, Separator::Auto);
            }
        }
        let name = e.name.as_deref().unwrap_or_default();
        i.set_current(column);
        if e.identifier.is_empty() {
            if e.icon != 0 {
                i.label(column, name, Icon(e.icon as u16));
            } else if e.name.is_some() {
                i.add(ButtonType::Label, name, Icon::NONE, rect_at([0; 2], wide));
            }
            i.separator(column, 1.0, Separator::Auto);
            continue;
        }
        // Room for an icon in all if one has one.
        let icon = if e.icon == 0 && icons { Icon::BLANK1 } else { Icon(e.icon as u16) };
        let b = i.add(ButtonType::ButMenu, name, icon, rect_at([0; 2], wide));
        if let Some(b) = i.b.block.buttons.get_mut(b) {
            b.tip = e.description.as_deref().filter(|t| !t.is_empty()).map(str::to_owned);
            b.flag |= if e.value == current { flag::SELECT_DRAW } else { 0 };
            b.hardmax = e.value as f32;
            b.link = Some(Box::new(link.clone()));
        }
    }
}
