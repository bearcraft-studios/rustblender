// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/screen/screen_draw.cc, the clearing and the pseudo-minimized
// areas of area.cc, and the order of `wm_draw_window_onscreen` in
// source/blender/windowmanager/intern/wm_draw.cc (v5.3.1).

//! What a window's frame looks like: each region's background, the gaps between areas with their
//! rounded corners, and the areas' outlines, as shapes in window pixels.

use crate::interface::theme::{self, Rgba8, ThemeColor, region_background};
use windowmanager::context::{Context, WindowId};
use windowmanager::rct::{self, rcti};
use windowmanager::screen::{AreaRef, RegionId, ScrArea, ScreenState, region_draw};
use windowmanager::userdef::UserDef;

/// A region to put on the window, in drawing order.
#[derive(Clone, Copy)]
pub struct RegionPaint {
    pub area: AreaRef,
    pub region: RegionId,
    pub spacetype: i8,
    pub regiontype: i16,
    /// In window pixels, y up, both ends inside.
    pub rect: rcti,
    /// What the region is cleared with, in display values.
    pub background: Rgba8,
    /// Blended over what is there, rather than in its place.
    pub overlap: bool,
    /// [`region_draw`] flags: what of it has to be drawn again (0: its picture is still right).
    pub do_draw: i16,
}

/// The border around one area: the gap to its neighbours, which also rounds its corners.
#[derive(Clone, Copy)]
pub struct AreaBorder {
    /// The area's rectangle with the gap around it: xmin, xmax, ymin, ymax.
    pub rect: [f32; 4],
    pub color: Rgba8,
    /// How far the border reaches in from the rectangle, the corners' radius included.
    pub scale: f32,
    /// The part of `scale` that is border on the straight sides.
    pub width: f32,
}

/// The outline of an area.
#[derive(Clone, Copy)]
pub struct AreaOutline {
    pub rect: [f32; 4],
    pub color: Rgba8,
    pub line_width: f32,
    pub radius: f32,
}

/// A window's frame.
#[derive(Clone, Default)]
pub struct WindowPaint {
    /// The regions that cover others completely, then the ones that are blended over them.
    pub regions: Vec<RegionPaint>,
    pub borders: Vec<AreaBorder>,
    pub outlines: Vec<AreaOutline>,
}

/// `EDITORRADIUS`.
fn editor_radius(u: &UserDef) -> f32 {
    6.0 * u.scale_factor
}

/// `area_is_pseudo_minimized`: collapsed to a few pixels, like the status bar can be.
fn is_pseudo_minimized(area: &ScrArea) -> bool {
    area.winx < 3 || area.winy < 3
}

fn pad(r: &rcti, by: f32) -> [f32; 4] {
    [r.xmin as f32 - by, r.xmax as f32 + by, r.ymin as f32 - by, r.ymax as f32 + by]
}

/// The frame of a window as it is laid out now (`wm_draw_window_onscreen`, `ED_screen_draw_edges`).
#[must_use]
pub fn window_paint(ctx: &Context, win: WindowId) -> WindowPaint {
    let mut out = WindowPaint::default();
    let Some(screen) = ctx.active_screen(win) else { return out };
    let u = &ctx.user;
    let color = |spacetype, regiontype, id| theme::color(u, &ctx.theme, spacetype, regiontype, id);
    let areas: Vec<(AreaRef, &ScrArea)> =
        ctx.area_refs(win).into_iter().filter_map(|r| Some((r, ctx.area(win, r)?))).collect();
    for overlap in [false, true] {
        for &(aref, area) in &areas {
            let minimized = is_pseudo_minimized(area);
            for (id, r) in area.regionbase.iter_ids() {
                if !r.runtime.visible || r.overlap != overlap {
                    continue;
                }
                let background = if minimized { ThemeColor::EditorBorder } else { region_background(r.regiontype) };
                out.regions.push(RegionPaint {
                    area: aref,
                    region: id,
                    spacetype: area.spacetype,
                    regiontype: r.regiontype,
                    rect: r.winrct,
                    background: color(area.spacetype, r.regiontype, background),
                    overlap,
                    do_draw: r.runtime.do_draw,
                });
            }
        }
    }

    // Edges, only between several areas.
    let Some(w) = ctx.windows.get(win) else { return out };
    if screen.state != ScreenState::Normal || (screen.map.areas.is_single() && w.global_areas.areas.is_empty()) {
        return out;
    }
    let active = screen.active_region.and_then(|(aref, id)| {
        let r = ctx.region(win, aref, id)?.winrct;
        screen.map.find_area_xy(None, [rct::cent_x(&r), rct::cent_y(&r)])
    });
    let thickness = f32::from(u.border_width) * u.scale_factor;
    // How much of the border's reach its straight sides take, by the border's width.
    let coverage = [0.144, 0.25, 0.334, 0.40, 0.455, 0.5, 0.538, 0.571, 0.6, 0.625];
    let width = usize::try_from(u.border_width).ok().and_then(|n| coverage.get(n.checked_sub(1)?)).copied();
    for (id, area) in screen.map.areas.iter_ids() {
        out.borders.push(AreaBorder {
            rect: pad(&area.totrct, thickness),
            color: color(0, 0, ThemeColor::EditorBorder),
            scale: thickness + editor_radius(u),
            width: width.unwrap_or(0.25),
        });
        let outline = if active == Some(id) { ThemeColor::EditorOutlineActive } else { ThemeColor::EditorOutline };
        out.outlines.push(AreaOutline {
            // Half a pixel out, whatever the scale.
            rect: pad(&area.totrct, 0.5),
            color: color(0, 0, outline),
            line_width: u.pixelsize,
            radius: editor_radius(u),
        });
    }
    out
}

/// Says every region of a window was drawn; its picture is kept until it is tagged again.
pub fn window_drawn(ctx: &mut Context, win: WindowId) {
    for aref in ctx.area_refs(win) {
        if let Some(area) = ctx.area_mut(win, aref) {
            for r in area.regionbase.iter_mut().filter(|r| r.runtime.visible) {
                r.take_draw_tags();
            }
        }
    }
    if let Some(s) = ctx.active_screen_mut(win) {
        s.do_draw = false;
    }
}

/// Something in the window has to be drawn again.
#[must_use]
pub fn needs_draw(ctx: &Context, win: WindowId) -> bool {
    ctx.active_screen(win).is_some_and(|s| s.do_draw)
        || ctx
            .area_refs(win)
            .into_iter()
            .filter_map(|a| ctx.area(win, a))
            .any(|a| a.regionbase.iter().any(|r| r.runtime.visible && r.runtime.do_draw & !region_draw::DRAWING != 0))
}
