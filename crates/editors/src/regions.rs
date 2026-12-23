// SPDX-FileCopyrightText: 2008 Blender Authors. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Laying out a region's buttons: headers.
//!
//! Ported from `ED_region_header_layout` of editors/screen/area.cc, `block_end_ex` and
//! `update_flexible_spacing` of editors/interface/interface.cc, and interface_button_sections.cc
//! (v5.3.1); the rounded corners between two parts are left out.

use crate::interface::align::align_buttons;
use crate::interface::button::{Block, ButtonType, Emboss};
use crate::interface::items::{Items, Separator};
use crate::interface::layout::{Builder, LayoutId, LayoutType};
use crate::interface::style::{Ui, float_color, style_scaled};
use crate::interface::theme::ThemeColor;
use crate::interface::tree_view::ViewState;
use dna::{UnitSettings, rcti};
use interface::list::{DrawList, corner};
use rna::{PointerRna, Rna};
use std::rc::Rc;
use windowmanager::userdef::uiflag;

/// How a region lies in its area.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lie {
    /// Pixels everything is moved by: regions with `V2D_PIXELOFS_X` and `V2D_PIXELOFS_Y` round their
    /// view down after a tiny offset, which is a whole pixel (`view2d_view_ortho`).
    pub shift: [f32; 2],
    /// The edge its tabs open to (`button_align_opposite_to_area_align_get`).
    pub tabs: i32,
}

impl Lie {
    #[must_use]
    pub fn of(main: &dyn rna::RnaData, region: rna::DataPtr) -> Lie {
        use super::interface::button::draw;
        use windowmanager::screen::align;
        const PIXELOFS: [i16; 2] = [1 << 2, 1 << 3];
        let Ok(r) = main.dna::<dna::ARegion>(region) else { return Lie::default() };
        let mut alignment = r.alignment;
        if alignment & align::SPLIT_PREV != 0
            && let Some(p) = crate::context::follow(main, region, r.prev)
        {
            alignment = main.dna::<dna::ARegion>(p).map_or(alignment, |p| p.alignment);
        }
        Lie {
            shift: PIXELOFS.map(|f| if r.v2d.flag & f != 0 { 1.0 } else { 0.0 }),
            tabs: match align::side(alignment) {
                align::TOP => draw::ALIGN_DOWN,
                align::BOTTOM => draw::ALIGN_TOP,
                align::LEFT => draw::ALIGN_RIGHT,
                align::RIGHT => draw::ALIGN_LEFT,
                _ => 0,
            },
        }
    }
}

/// What a region is laid out with.
#[derive(Clone)]
pub struct Place<'a, 'r> {
    pub ui: Ui<'a>,
    pub rna: &'r Rna<'r>,
    /// The scene's units.
    pub unit: UnitSettings,
    pub area: Option<PointerRna>,
    /// The region's size in pixels.
    pub size: [i32; 2],
    pub lie: Lie,
    /// Its tree views as they were ([`Items::old_views`]).
    pub views: Rc<[ViewState]>,
}

/// A region's buttons.
pub struct Laid {
    pub block: Block,
    /// How far they reach, for scrolling.
    pub width: i32,
    /// What could not be shown, with how often.
    pub problems: Vec<(String, usize)>,
}

/// `ED_region_header_layout`: `fill` puts the header's items into the layout. `global` is the top bar
/// or the status bar.
pub fn header(p: &Place<'_, '_>, name: &str, global: bool, fill: impl FnOnce(&mut Items<'_, '_>, LayoutId)) -> Laid {
    let (unit, scale) = (p.ui.unit(), p.ui.scale());
    // `UI_HEADER_OFFSET`: room for the handle in an area's corner, if it is shown.
    let handle = p.ui.user.uiflag & uiflag::AREA_CORNER_HANDLE != 0;
    let offset = (if global {
        4.0
    } else if handle {
        16.0
    } else {
        8.0
    } * scale) as i32;
    let height = unit.min((p.size[1] as f32 - 2.0 * scale) as i32);
    let y = height + (p.size[1] - height) / 2;
    let mut b = Builder::new(p.ui, name, Emboss::Emboss);
    let root = b.begin(LayoutType::Header, true, offset, y, height, 1, 0);
    if height != unit {
        b.set_scale(root, [b.scale(root)[0], height as f32 / unit as f32]);
    }
    let mut i = Items::new(b, p.rna, p.unit, root);
    i.area.clone_from(&p.area);
    i.tab_side = p.lie.tabs;
    fill(&mut i, root);
    let (block, end, problems) = finish(i, p.size, scale, p.lie.shift[0]);
    Laid { block, width: end[0].max(offset) + offset, problems }
}

/// `block_end_ex`: the states that come from the data, the places, what is joined, the bounds.
pub fn finish(mut i: Items<'_, '_>, size: [i32; 2], scale: f32, shift: f32) -> (Block, [i32; 2], Vec<(String, usize)>) {
    i.finish();
    let end = i.b.resolve();
    let (unit, line) = (i.b.ui.unit(), i.b.ui.pixel());
    align_buttons(&mut i.b.block.buttons, size, line, scale, unit);
    i.b.block.calculate_bounds(0.0);
    flexible_spacing(&mut i.b.block, size[0], scale, shift);
    (i.b.block, end, i.problems.into_inner())
}

/// `update_flexible_spacing`: gives what room is left in a header to its spacers, so that the parts
/// between them are as near the middle of their share as they can be. `shift` is where the block is
/// in the region.
pub(crate) fn flexible_spacing(block: &mut Block, width: i32, scale: f32, shift: f32) {
    let spacers = block.buttons.iter().filter(|b| b.kind == ButtonType::SeprSpacer).count();
    let Some(last) = block.buttons.last().filter(|_| spacers != 0) else { return };
    let right = |r| block.pixel_rect(r, [shift * block.aspect, 0.0]).xmax;
    let buttons = (right(&last.rect) as f32 + 8.0 * scale).ceil();
    let region = width as f32;
    if region <= buttons {
        return;
    }
    let at: Vec<i32> = block
        .buttons
        .iter()
        .filter(|b| b.kind == ButtonType::SeprSpacer)
        .map(|b| right(&b.rect) + (8.0 * scale) as i32)
        .collect();
    let segment = region / spacers as f32;
    let zoom = 1.0 / block.aspect;
    let (mut offset, mut left, mut n) = (0f32, region - buttons, 0);
    for b in &mut block.buttons {
        let by = (offset / zoom).floor();
        b.rect.xmin += by;
        b.rect.xmax += by;
        if b.kind != ButtonType::SeprSpacer {
            continue;
        }
        let here = at.get(n).copied().unwrap_or(0);
        // How much of what follows reaches into this segment.
        let overlap = match at.get(n + 1) {
            Some(next) => (next - here) / 2,
            None => (buttons - here as f32) as i32,
        };
        let end = (segment * (n as f32 + 1.0)) as i32 - overlap;
        let start = (here as f32 + offset) as i32;
        if end > start {
            let step = left.min((end - start) as f32);
            left -= step;
            offset += step;
        }
        n += 1;
    }
    block.calculate_bounds(0.0);
}

/// The separator between a header's parts.
pub fn gap(i: &mut Items<'_, '_>, layout: LayoutId) {
    i.separator(layout, 1.0, Separator::Auto);
}

/// Draws the backs of a header's parts, for one that lies over its region and is clear between them
/// (`region_button_sections_draw`). `top` says which edge it lies at.
pub fn draw_sections(ui: &Ui<'_>, list: &mut DrawList, block: &Block, offset: [f32; 2], size: [i32; 2], top: bool) {
    /// `HEADER_PADDING_Y`.
    const PADDING_Y: f32 = 6.0;
    let style = style_scaled(ui.style, ui.user);
    let pad = [i32::from(style.buttonspacex), (PADDING_Y * ui.scale() / 2.0).ceil() as i32];
    let mut parts: Vec<rcti> = Vec::new();
    let mut open = false;
    for b in &block.buttons {
        if b.kind == ButtonType::SeprSpacer {
            open = false;
            continue;
        }
        let r = block.pixel_rect(&b.rect, offset);
        match parts.last_mut().filter(|_| open) {
            Some(p) => {
                (p.xmin, p.xmax) = (p.xmin.min(r.xmin), p.xmax.max(r.xmax));
                (p.ymin, p.ymax) = (p.ymin.min(r.ymin), p.ymax.max(r.ymax));
            }
            None => parts.push(r),
        }
        open = true;
    }
    let color = float_color(ui.color(ThemeColor::Header));
    for p in parts {
        let (x0, x1) = ((p.xmin - pad[0]).max(0), (p.xmax + pad[0]).min(size[0]));
        let (y0, y1) = ((p.ymin - pad[1]).max(0), (p.ymax + pad[1]).min(size[1]));
        let mut corners = if top { corner::BOTTOM } else { corner::TOP };
        // Straight at the region's edges.
        if x0 == 0 {
            corners &= !(corner::TOP_LEFT | corner::BOTTOM_LEFT);
        }
        if x1 >= size[0] {
            corners &= !(corner::TOP_RIGHT | corner::BOTTOM_RIGHT);
        }
        let r = [x0 as f32, x1 as f32, y0 as f32, y1 as f32];
        list.plain_round_box(corners, r, true, 4.0 * ui.scale(), color, ui.pixel());
    }
}
