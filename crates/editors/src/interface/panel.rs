// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Panels: their contents one below the other, headers, panels in panels, and how they look.
//!
//! Ported from editors/interface/interface_panel.cc, and `ed_panel_draw` and
//! `ED_region_panels_layout_ex` of editors/screen/area.cc (v5.3.1). Moving panels with the pointer,
//! their animation and panels made from lists wait for events.

use super::align::align_buttons;
use super::button::{Block, Emboss};
use super::items::Items;
use super::layout::{Builder, LayoutId, LayoutType};
use super::style::{Align, Ui, float_color, style_scaled};
use super::theme::Rgba8;
use super::widgets::{draw_block, draw_icon};
use crate::regions::{Place, flexible_spacing};
use blenfont::Icon;
use dna::{rctf, rcti};
use interface::list::{DrawList, corner};

/// `UI_PANEL_WIDTH`.
const PANEL_WIDTH: i32 = 340;

/// Puts items into a layout.
pub type Fill<'f> = Box<dyn FnOnce(&mut Items<'_, '_>, LayoutId) + 'f>;

/// How a panel is (`PanelType`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PanelKind {
    pub idname: String,
    pub label: String,
    /// `HIDE_HEADER`: always open, without a back.
    pub no_header: bool,
    /// `HEADER_LAYOUT_EXPAND`: what is in the header takes all its width.
    pub wide_header: bool,
    /// Only icons below each other, without margins (`PANEL_TYPE_LAYOUT_VERT_BAR`).
    pub vertical_bar: bool,
}

/// What a panel shows.
pub struct Contents<'f> {
    pub kind: PanelKind,
    pub open: bool,
    /// Beside its name.
    pub header: Option<Fill<'f>>,
    /// At the right end of its header.
    pub preset: Option<Fill<'f>>,
    /// None when it is closed.
    pub body: Option<Fill<'f>>,
    pub children: Vec<Contents<'f>>,
}

/// A panel laid out (`Panel`).
pub struct Panel {
    pub kind: PanelKind,
    pub open: bool,
    /// Its buttons, from its lower left corner.
    pub block: Block,
    /// Where its lower left corner is in the region's view.
    pub at: [i32; 2],
    pub size: [i32; 2],
    /// Without the panels in it.
    block_size: [i32; 2],
    /// How far its header's items reach, before its name.
    label_offset: i32,
    /// The panels inside its layout: from and to, down from its top.
    bodies: Vec<[f32; 2]>,
    pub children: Vec<Panel>,
}

/// What a region's panels are drawn on.
#[derive(Clone, Copy, Debug)]
pub struct Surroundings {
    /// Lies over another region.
    pub overlap: bool,
    /// A region that floats, as the one for the last operator.
    pub floating: bool,
    /// The tool bar.
    pub tools: bool,
    /// Room at the left for tabs.
    pub tabs: i32,
}

impl PanelKind {
    /// `panel_should_show_background`.
    fn has_back(&self, s: &Surroundings) -> bool {
        match (s.floating, self.no_header) {
            (true, _) => false,
            // Never around tools; without a header only over another region.
            (_, true) => !s.tools && s.overlap,
            _ => true,
        }
    }
}

/// `PNL_HEADER`.
fn header_height(ui: &Ui<'_>) -> i32 {
    (f64::from(ui.unit()) * 1.25) as i32
}

impl Panel {
    /// `panel_is_closed`.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        !self.open && !self.kind.no_header
    }

    /// `get_panel_real_size_y`.
    fn real_height(&self, ui: &Ui<'_>) -> i32 {
        let own = if self.is_closed() { 0 } else { self.size[1] };
        if self.kind.no_header { own } else { header_height(ui) + own }
    }

    /// `panel_calculate_size_recursive`.
    fn measure(&mut self, ui: &Ui<'_>) {
        let [mut w, mut h] = self.block_size;
        for c in &mut self.children {
            c.measure(ui);
            w = w.max(c.size[0]);
            h += c.real_height(ui);
        }
        self.size = [w, h];
        // `offset_panel_block`: from the corner up, all the way to the top.
        let space = f32::from(style_scaled(ui.style, ui.user).panelspace);
        let up = h as f32 - space;
        for b in &mut self.block.buttons {
            b.rect.ymin += up;
            b.rect.ymax += up;
        }
        for b in &mut self.bodies {
            b[0] -= space;
            b[1] -= space;
        }
        self.block.rect = rctf { xmin: 0.0, xmax: w as f32, ymin: 0.0, ymax: h as f32 };
    }

    /// `align_sub_panels`.
    fn place_children(&mut self, ui: &Ui<'_>) {
        let mut y = self.at[1] + self.size[1] - self.block_size[1];
        for c in &mut self.children {
            let full = if c.kind.no_header { c.size[1] } else { header_height(ui) + c.size[1] };
            c.at = [self.at[0], y - full];
            y -= c.real_height(ui);
            c.place_children(ui);
        }
    }
}

/// `ed_panel_draw`: lays out a panel and those in it, `w` wide and `x` from the region's edge.
fn lay_out(
    p: &Place<'_, '_>,
    c: Contents<'_>,
    [x, w]: [i32; 2],
    em: i32,
    sub: bool,
    problems: &mut Vec<(String, usize)>,
) -> Panel {
    let ui = &p.ui;
    let unit = ui.unit();
    let style = style_scaled(ui.style, ui.user);
    let space = i32::from(style.panelspace);
    let open = c.open || c.kind.no_header;
    let mut b = Builder::new(*ui, &c.kind.idname, Emboss::Emboss);
    let end = w - unit;
    let mut label_offset = 0;
    let mut height = 0;
    let mut run = |b: Builder<'_>, root: LayoutId, fill: Fill<'_>| -> (Block, [i32; 2], Vec<[f32; 2]>, bool) {
        let mut i = Items::new(b, p.rna, p.unit, root);
        i.area.clone_from(&p.area);
        i.tab_side = p.lie.tabs;
        i.old_views = p.views.clone();
        fill(&mut i, root);
        i.finish();
        let ends_with_header = i.b.ends_with_panel_header(root);
        let at = i.b.resolve();
        problems.extend(i.problems.take());
        (i.b.block, at, i.b.panel_bodies, ends_with_header)
    };
    if let Some(fill) = c.preset.filter(|_| !c.kind.no_header) {
        let y = (unit as f32 * 1.1) as i32 + space;
        let root = b.begin(LayoutType::Header, true, 0, y, unit, 1, 0);
        let (mut block, at, ..) = run(b, root, fill);
        for but in &mut block.buttons {
            but.rect.xmin += (end - at[0]) as f32;
            but.rect.xmax += (end - at[0]) as f32;
        }
        b = Builder::new(*ui, &c.kind.idname, Emboss::Emboss);
        b.block = block;
    }
    if let Some(fill) = c.header.filter(|_| !c.kind.no_header) {
        // `panel_label_offset`.
        let x = unit as f32 + if sub { 0.7 * unit as f32 } else { 0.0 };
        let (x, y) = (x as i32, (unit as f32 * 1.5) as i32);
        let root = if c.kind.wide_header {
            let all = b.begin(LayoutType::Panel, false, x, y, end - 2 * space, 1, 0);
            b.row(all, false)
        } else {
            b.begin(LayoutType::Header, true, x, y, unit, 1, 0)
        };
        let (block, at, ..) = run(b, root, fill);
        label_offset = at[0] - x;
        b = Builder::new(*ui, &c.kind.idname, Emboss::Emboss);
        b.block = block;
    }
    let mut bodies = Vec::new();
    let mut block = None;
    if let Some(fill) = c.body.filter(|_| open) {
        let (kind, x, width) = if c.kind.vertical_bar {
            (LayoutType::VerticalBar, 0, 0)
        } else if ui.regiontype == windowmanager::screen::region_type::TOOLS {
            (LayoutType::Toolbar, space, w - 2 * space)
        } else {
            (LayoutType::Panel, space, w - 2 * space)
        };
        let root = b.begin(kind, false, x, 0, width, em, 0);
        let (made, at, inside, ends_with_header) = run(b, root, fill);
        if at[1] != 0 {
            height = -at[1] + space + if ends_with_header { 0 } else { space };
        }
        bodies = inside;
        block = Some(made);
    } else {
        block = block.or(Some(b.block));
    }
    let mut block = block.unwrap_or_else(|| Block::new(&c.kind.idname, Emboss::Emboss));
    align_buttons(&mut block.buttons, p.size, ui.pixel(), ui.scale(), unit);
    flexible_spacing(&mut block, p.size[0], ui.scale(), p.lie.shift[0] + x as f32);
    let children = if open {
        c.children.into_iter().map(|c| lay_out(p, c, [x, w], em, true, problems)).collect()
    } else {
        Vec::new()
    };
    Panel {
        kind: c.kind,
        open,
        block,
        at: [0; 2],
        size: [0; 2],
        block_size: [w, height],
        label_offset,
        bodies,
        children,
    }
}

/// `ED_region_panels_layout_ex`: a region's panels, and how wide and how far down they reach.
/// `width` is the view's; `narrow` for regions that have a width of their own.
pub fn lay_out_all(
    p: &Place<'_, '_>,
    s: &Surroundings,
    contents: Vec<Contents<'_>>,
    width: i32,
    narrow: bool,
    problems: &mut Vec<(String, usize)>,
) -> (Vec<Panel>, [i32; 2]) {
    let ui = &p.ui;
    let unit = ui.unit() as f32;
    // `UI_PANEL_MARGIN_X`, `UI_PANEL_MARGIN_Y`.
    let (margin_x, margin_y) = (unit * 0.4, unit * 0.1);
    let em = if narrow { 10 } else { 20 };
    let mut panels = Vec::new();
    for c in contents {
        let inner = width - s.tabs;
        let (x, w) =
            if c.kind.has_back(s) { (margin_x as i32, inner - (margin_x * 2.0).round() as i32) } else { (0, inner) };
        panels.push(lay_out(p, c, [s.tabs + x, w], em, false, problems));
    }
    for panel in &mut panels {
        panel.measure(ui);
    }
    // `uiAlignPanelStep`.
    let mut y = 0;
    let (mut reach, mut lowest, mut back) = (0, 0, false);
    for panel in &mut panels {
        let shown = panel.kind.has_back(s);
        y -= panel.real_height(ui);
        if shown {
            y = (y as f32 - margin_y) as i32;
        }
        // A closed one keeps its size below its header.
        let below = if panel.is_closed() { panel.size[1] } else { 0 };
        panel.at = [s.tabs + if shown { margin_x as i32 } else { 0 }, y - below];
        panel.place_children(ui);
        reach = reach.max(panel.at[0] + panel.size[0]);
        lowest = lowest.min(y);
        back |= shown;
    }
    // `panels_size`.
    let reach = if reach == 0 { PANEL_WIDTH } else { reach };
    let lowest = if lowest == 0 { -PANEL_WIDTH } else { lowest };
    let lowest = if back { (lowest as f32 - margin_y) as i32 } else { lowest };
    (panels, [reach, lowest])
}

fn boxed(list: &mut DrawList, corners: u32, r: [f32; 4], filled: bool, radius: f32, color: Rgba8, pixel: f32) {
    if color[3] != 0 {
        list.plain_round_box(corners, r, filled, radius, float_color(color), pixel);
    }
}

/// `panels_draw`: all panels, those inside others above them. `offset` is where the view's origin is
/// in the region.
pub fn draw(ui: &Ui<'_>, list: &mut DrawList, s: &Surroundings, panels: &[Panel], offset: [f32; 2], size: [i32; 2]) {
    for p in panels {
        draw_one(ui, list, s, p, offset, size, false);
        if !p.is_closed() {
            for c in &p.children {
                draw_tree(ui, list, s, c, offset, size);
            }
        }
    }
}

fn draw_tree(ui: &Ui<'_>, list: &mut DrawList, s: &Surroundings, p: &Panel, offset: [f32; 2], size: [i32; 2]) {
    draw_one(ui, list, s, p, offset, size, true);
    if !p.is_closed() {
        for c in &p.children {
            draw_tree(ui, list, s, c, offset, size);
        }
    }
}

/// `draw_aligned_panel` and the panel's buttons.
fn draw_one(
    ui: &Ui<'_>,
    list: &mut DrawList,
    s: &Surroundings,
    p: &Panel,
    offset: [f32; 2],
    size: [i32; 2],
    sub: bool,
) {
    let t = &ui.theme.tui;
    let unit = ui.unit() as f32;
    let aspect = p.block.aspect;
    let at = [offset[0] + p.at[0] as f32, offset[1] + p.at[1] as f32];
    let r = p.block.pixel_rect(&p.block.rect, at);
    let header = rcti { ymin: r.ymax, ymax: r.ymax + (unit * 1.25 / aspect + 0.001).floor() as i32, ..r };
    if header.ymax <= 0 || r.ymin.min(header.ymin) >= size[1] {
        return;
    }
    let open = !p.is_closed();
    let shown = !s.floating;
    let pixel = ui.pixel();
    let radius = t.panel_roundness * unit * 0.5 / aspect;
    let (x0, x1) = (r.xmin as f32, r.xmax as f32);
    let (top, bottom) = (header.ymax as f32, r.ymin as f32);
    let has_header = !p.kind.no_header;
    if (p.kind.has_back(s) || !has_header) && (!sub || open) {
        // `panel_draw_aligned_backdrop`.
        if !sub && has_header && s.overlap {
            let low = if open { bottom } else { header.ymin as f32 };
            let inside = [x0 + pixel, x1 - pixel, low + pixel, top - pixel];
            let width = (f32::from(t.menu_shadow_width) * ui.scale()).trunc();
            let corners = if open { corner::BOTTOM } else { corner::ALL };
            list.drop_shadow(corners, inside, radius, width, 1.0, t.menu_shadow_fac, pixel);
        }
        if open {
            let back = if !has_header {
                ui.color(super::theme::ThemeColor::Back)
            } else if sub {
                t.panel_sub_back
            } else {
                t.panel_back
            };
            let padding = if sub { unit * 0.1 / aspect } else { 0.0 };
            let area = [x0 + padding, x1 - padding, bottom + padding, r.ymax as f32];
            boxed(list, corner::BOTTOM, area, true, radius, back, pixel);
            // Panels in its layout.
            for b in &p.bodies {
                let block = &p.block.rect;
                let (high, mut low) = ((block.ymax + b[1]).min(block.ymax), block.ymax + b[0]);
                if block.ymax + b[1] <= block.ymin {
                    break;
                }
                if low >= block.ymax {
                    continue;
                }
                let last = low - block.ymin < 10.0 * ui.scale();
                if last {
                    low = block.ymin;
                }
                let r = p.block.pixel_rect(&rctf { ymin: low, ymax: high, ..*block }, at);
                let corners = if last { corner::BOTTOM } else { corner::NONE };
                let area = [r.xmin as f32, r.xmax as f32, r.ymin as f32, r.ymax as f32];
                boxed(list, corners, area, true, radius, t.panel_sub_back, pixel);
            }
        }
        if !sub && has_header {
            let corners = if open { corner::TOP } else { corner::ALL };
            boxed(list, corners, [x0, x1, header.ymin as f32, top], true, radius, t.panel_header, pixel);
        }
    }
    if has_header {
        draw_title(ui, list, p, &header, sub, shown);
        if !sub && p.kind.has_back(s) {
            let low = if open { bottom } else { header.ymin as f32 };
            boxed(list, corner::ALL, [x0, x1, low, top], false, radius, t.panel_outline, pixel);
        }
    }
    draw_block(ui, list, &p.block, at, size);
}

/// `panel_draw_aligned_widgets`: the arrow, the name and the grip.
fn draw_title(ui: &Ui<'_>, list: &mut DrawList, p: &Panel, header: &rcti, sub: bool, shown: bool) {
    let t = &ui.theme.tui;
    let aspect = p.block.aspect;
    let style = style_scaled(ui.style, ui.user);
    let mut fs = if sub { style.widget } else { style.paneltitle };
    fs.points /= aspect;
    let scaled = (ui.unit() as f32 / aspect).round() as i32;
    let width = header.xmax - header.xmin;
    let x = header.xmin + if sub { (scaled as f32 * 0.7) as i32 } else { 0 };
    let mut color = if shown { t.panel_title } else { t.wcol_menu_back.text };
    color[3] = 255;
    let high = (header.ymax - header.ymin) as f32;
    let closed = p.is_closed();
    let zoom = aspect / ui.scale();

    let fade = |room: i32| ((width - scaled) as f32 / (scaled * (room - 1)) as f32).max(0.0);
    let alpha = 0.8 * if width < scaled * 4 { fade(4) } else { 1.0 };
    let icon = if closed { Icon::RIGHTARROW } else { Icon::DOWNARROW_HLT };
    let up = if closed { 0.17 } else { 0.14 };
    draw_icon(ui, list, [x as f32 + high * 0.2, header.ymin as f32 + high * up], icon, zoom, alpha, color, false);

    if !p.kind.label.is_empty() {
        let r = rcti {
            xmin: (x as f32 + p.label_offset as f32 / aspect + scaled as f32 * 1.1) as i32,
            xmax: header.xmax - if !sub && shown { scaled } else { 0 },
            ymin: (header.ymin as f32 - 2.0 / aspect) as i32,
            ymax: header.ymax,
        };
        ui.draw_text(list, &fs, &r, &p.kind.label, color, Align::Left, true);
    }
    if !sub && shown {
        let alpha = 0.5 * if width < scaled * 5 { fade(5) } else { 1.0 };
        let x = (f64::from(header.xmax) - f64::from(scaled) * 1.15) as f32;
        let y = header.ymin as f32 + (high - high * 0.7) * 0.5;
        draw_icon(ui, list, [x, y], Icon::GRIP, zoom, alpha, color, false);
    }
}

/// The buttons of the `n`th panel of [`flat`].
pub fn flat_mut(panels: &mut [Panel], n: usize) -> Option<&mut Block> {
    fn find<'p>(panels: &'p mut [Panel], left: &mut usize) -> Option<&'p mut Block> {
        for p in panels {
            if *left == 0 {
                return Some(&mut p.block);
            }
            *left -= 1;
            if let Some(b) = find(&mut p.children, left) {
                return Some(b);
            }
        }
        None
    }
    let mut left = flat(panels).len().checked_sub(n + 1)?;
    find(panels, &mut left)
}

/// Every panel with its buttons in the view's own coordinates, from the last to the first as the
/// original keeps its blocks.
#[must_use]
pub fn flat(panels: &[Panel]) -> Vec<&Panel> {
    let mut out = Vec::new();
    fn add<'p>(p: &'p Panel, out: &mut Vec<&'p Panel>) {
        out.push(p);
        for c in &p.children {
            add(c, out);
        }
    }
    for p in panels {
        add(p, &mut out);
    }
    out.reverse();
    out
}
