// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/screen/area_query.cc, the action zone part of
// source/blender/editors/screen/screen_ops.cc, `ED_screen_set_active_region` of screen_edit.cc
// and the event routing of source/blender/windowmanager/intern/wm_event_system.cc (v5.3.1).

//! What is under the pointer: the area and region an event goes to, action zones, scroll bars and
//! the edges between areas.

use super::area::region_is_overlap;
use super::geometry::{self, Axis, EdgeRef, border_padding};
use crate::interface::view2d::{self, Scroller, keeptot, scroll};
use crate::interface::{
    azone_spot_width_right, panel_category_margin_width, panel_category_tabs_is_visible, region_overlap_margin,
};
use windowmanager::context::{Context, WindowId, round_fl_to_int};
use windowmanager::rct::{self, rcti};
use windowmanager::screen::{
    AREAMINX, ARegion, AZone, AreaRef, AzEdge, AzoneKind, HEADERY, RegionId, ScrArea, align, area_flag, region_flag,
    region_type as rgn,
};
use windowmanager::space::SpaceTypes;
use windowmanager::userdef::{UserDef, unit};

/// `ED_region_panel_category_gutter_calc_rect`: the strip with the category tabs.
#[must_use]
pub fn panel_category_gutter(u: &UserDef, types: &SpaceTypes, spacetype: u8, region: &ARegion) -> Option<rcti> {
    let art = types.region(spacetype, region.regiontype)?;
    if !panel_category_tabs_is_visible(art, region) {
        return None;
    }
    let width = round_fl_to_int(view2d::scale_x(&region.v2d) * panel_category_margin_width(u));
    let mut r = region.winrct;
    match region.side() {
        align::LEFT => r.xmax = r.xmin + width,
        align::RIGHT => r.xmin = r.xmax - width,
        _ => {}
    }
    Some(r)
}

/// `ED_region_overlap_isect_x_with_margin`: the region has contents at `x`, give or take.
fn contents_at_x(region: &ARegion, x: i32, margin: i32) -> bool {
    let v = &region.v2d;
    if v.mask.xmin == v.mask.xmax || x < region.winrct.xmin || x > region.winrct.xmax {
        return false;
    }
    let x = x - region.winrct.xmin;
    v.tot.xmin <= view2d::region_to_view_x(v, (x + margin) as f32)
        && v.tot.xmax >= view2d::region_to_view_x(v, (x - margin) as f32)
}

/// `ED_region_overlap_isect_y_with_margin`.
fn contents_at_y(region: &ARegion, y: i32, margin: i32) -> bool {
    let v = &region.v2d;
    if v.mask.ymin == v.mask.ymax || y < region.winrct.ymin || y > region.winrct.ymax {
        return false;
    }
    let y = y - region.winrct.ymin;
    v.tot.ymin <= view2d::region_to_view_y(v, (y + margin) as f32)
        && v.tot.ymax >= view2d::region_to_view_y(v, (y - margin) as f32)
}

/// `ED_region_contains_xy`: the pointer is on the region. One that overlaps others only counts
/// where it has contents; its empty parts let the region below have the event.
#[must_use]
pub fn region_contains_xy(u: &UserDef, types: &SpaceTypes, spacetype: u8, region: &ARegion, xy: [i32; 2]) -> bool {
    if !rct::isect_pt(&region.winrct, xy) {
        return false;
    }
    if !region.overlap {
        return true;
    }
    let margin = region_overlap_margin(u);
    if region.v2d.keeptot == keeptot::STRICT {
        // A header over the main region: only its buttons count, give or take.
        let [x, y] = [xy[0] - region.winrct.xmin, xy[1] - region.winrct.ymin];
        return region.runtime.buttons.iter().any(|r| {
            // Their left and lower edges are just past the pixel (`view2d_view_ortho`).
            x + margin > r.xmin && x - margin <= r.xmax && y + margin > r.ymin && y - margin <= r.ymax
        });
    }
    match region.side() {
        align::TOP | align::BOTTOM => contents_at_x(region, xy[0], margin),
        align::LEFT | align::RIGHT => {
            panel_category_gutter(u, types, spacetype, region).is_some_and(|r| rct::isect_pt(&r, xy))
                || contents_at_y(region, xy[1], margin)
        }
        _ => contents_at_x(region, xy[0], margin) && contents_at_y(region, xy[1], margin),
    }
}

/// `ED_area_find_region_xy_visual`: the region of an area under the pointer, the ones drawn over
/// others first.
#[must_use]
pub fn area_find_region_xy(u: &UserDef, types: &SpaceTypes, area: &ScrArea, xy: [i32; 2]) -> Option<RegionId> {
    let find = |overlap: bool| {
        area.regionbase
            .iter_ids()
            .find(|(_, r)| r.overlap == overlap && region_contains_xy(u, types, area.spacetype, r, xy))
            .map(|(id, _)| id)
    };
    find(true).or_else(|| find(false))
}

/// `ED_region_overlap_isect_any_xy`: something drawn over the main region is there.
#[must_use]
pub fn overlap_at(ctx: &Context, area: &ScrArea, xy: [i32; 2]) -> bool {
    area.regionbase.iter().any(|r| {
        r.runtime.visible
            && region_is_overlap(&ctx.user, &ctx.theme, area.spacetype, r.regiontype)
            && contents_at_x(r, xy[0], 0)
            && contents_at_y(r, xy[1], 0)
    })
}

/// Where an event goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventTarget {
    pub area: AreaRef,
    pub region: Option<RegionId>,
    /// The pointer in the region's own pixels (`wmEvent.mval`).
    pub mval: [i32; 2],
}

/// The area and region an event at `xy` (window pixels, y up) is for: the first area around the
/// pointer, the window's bars first, and its region (`wm_event_do_handlers`,
/// `wm_event_do_handlers_area_regions`, `wm_region_mouse_co`).
#[must_use]
pub fn event_target(ctx: &Context, win: WindowId, xy: [i32; 2]) -> Option<EventTarget> {
    for aref in ctx.area_refs(win) {
        let Some(area) = ctx.area(win, aref) else { continue };
        if !rct::isect_pt(&area.totrct, xy) {
            continue;
        }
        let region = area_find_region_xy(&ctx.user, &ctx.types, area, xy);
        let mval = region
            .and_then(|id| area.regionbase.get(id))
            .map_or([-1, -1], |r| [xy[0] - r.winrct.xmin, xy[1] - r.winrct.ymin]);
        return Some(EventTarget { area: aref, region, mval });
    }
    None
}

/// `azone_clipped_rect_calc`: the zone along a region that overlaps only reaches as far as its
/// contents.
fn azone_rect(u: &UserDef, area: &ScrArea, az: &AZone) -> rcti {
    let mut r = az.rect;
    match az.kind {
        AzoneKind::Region(id, edge) => {
            let Some(region) = area.regionbase.get(id) else { return r };
            if !region.overlap || region.v2d.keeptot == keeptot::STRICT || !region.runtime.visible {
                return r;
            }
            let (v, margin) = (&region.v2d, region_overlap_margin(u) as f32);
            if edge.is_side() {
                let at = |y: f32| region.winrct.ymin as f32 + view2d::view_to_region_y(v, y);
                r.ymin = r.ymin.max((at(v.tot.ymin) - margin) as i32);
                r.ymax = r.ymax.min((at(v.tot.ymax) + margin) as i32);
            } else {
                let at = |x: f32| region.winrct.xmin as f32 + view2d::view_to_region_x(v, x);
                r.xmin = r.xmin.max((at(v.tot.xmin) - margin) as i32);
                r.xmax = r.xmax.min((at(v.tot.xmax) + margin) as i32);
            }
        }
        // `area_actionzone_get_rect`: around the scroll bar.
        AzoneKind::Scroll { region, horizontal } => {
            let Some(region) = area.regionbase.get(region) else { return r };
            let s = region.v2d.scroll;
            let mut bar = if horizontal { region.v2d.hor } else { region.v2d.vert };
            rct::translate(&mut bar, region.winrct.xmin, region.winrct.ymin);
            let pad = (-3.0 * u.scale_factor) as i32 as f32;
            let hide_height = HEADERY as f32 * u.scale_factor;
            let hide_width = AREAMINX as f32 * u.scale_factor;
            let on = |axis: bool, bit: i16, wide: f32| if axis && s & bit != 0 { wide } else { pad };
            r.xmin = (bar.xmin as f32 - on(!horizontal, scroll::RIGHT, hide_height)) as i32;
            r.ymin = (bar.ymin as f32 - on(horizontal, scroll::TOP, hide_width)) as i32;
            r.xmax = (bar.xmax as f32 + on(!horizontal, scroll::LEFT, hide_height)) as i32;
            r.ymax = (bar.ymax as f32 + on(horizontal, scroll::BOTTOM, hide_width)) as i32;
        }
        _ => {}
    }
    r
}

/// The button of full screen (`fullscreen_click_rcti_init`).
fn fullscreen_button(u: &UserDef, az: &AZone) -> rcti {
    let (x2, y2) = (i32::from(az.x2), i32::from(az.y2));
    rct::init(x2 - unit(u), x2, y2 - unit(u), y2)
}

/// `ED_area_actionzone_find_xy`: the action zone under the pointer that a press would use.
#[must_use]
pub fn actionzone_find_xy<'a>(u: &UserDef, area: &'a ScrArea, xy: [i32; 2]) -> Option<&'a AZone> {
    for az in &area.actionzones {
        if !rct::isect_pt(&azone_rect(u, area, az), xy) {
            continue;
        }
        match az.kind {
            AzoneKind::Area | AzoneKind::RegionQuad(_) => return Some(az),
            AzoneKind::Region(id, _) => {
                // A region that respects button sections can only be pulled at one, and there
                // are none before buttons are laid out.
                let blocked = area.regionbase.get(id).is_some_and(|r| {
                    r.runtime.visible && r.overlap && r.is(region_flag::RESIZE_RESPECT_BUTTON_SECTIONS)
                });
                return if blocked { None } else { Some(az) };
            }
            AzoneKind::Fullscreen(_) => {
                if rct::isect_pt(&fullscreen_button(u, az), xy) {
                    return Some(az);
                }
            }
            AzoneKind::Scroll { region, horizontal } => {
                let Some(r) = area.regionbase.get(region).filter(|r| r.runtime.visible) else { continue };
                let bars = if horizontal { scroll::HORIZONTAL } else { scroll::VERTICAL };
                if view2d::scroll_mapped(r.v2d.scroll) & bars != 0 && view2d::mouse_in_scrollers(r, xy).is_some() {
                    return Some(az);
                }
            }
        }
    }
    None
}

/// How much a scroll bar shows `distance` pixels from the pointer, in 0..255.
fn scroll_alpha(distance: i32, reach: f32) -> u8 {
    let fac = (distance as f32 / reach).clamp(0.0, 1.0);
    ((1.0 - fac) * 255.0) as u8
}

/// `ED_area_azones_update`: as [`actionzone_find_xy`], and fades scroll bars and the full screen
/// button in and out with the pointer's distance. `true` when the pointer is on a zone.
pub fn azones_update(u: &UserDef, area: &mut ScrArea, xy: [i32; 2]) -> bool {
    let (reach_hor, reach_vert) = (AREAMINX as f32 * u.scale_factor, HEADERY as f32 * u.scale_factor);
    let mut zones = std::mem::take(&mut area.actionzones);
    let mut found = false;
    let mut redraw_area = false;
    for az in &mut zones {
        let inside = rct::isect_pt(&azone_rect(u, area, az), xy);
        match az.kind {
            AzoneKind::Area | AzoneKind::RegionQuad(_) if inside => {
                found = true;
                break;
            }
            AzoneKind::Region(id, _) if inside => {
                found = !area.regionbase.get(id).is_some_and(|r| {
                    r.runtime.visible && r.overlap && r.is(region_flag::RESIZE_RESPECT_BUTTON_SECTIONS)
                });
                break;
            }
            AzoneKind::Fullscreen(_) => {
                if inside {
                    found = rct::isect_pt(&fullscreen_button(u, az), xy);
                    az.alpha = if found { 1.0 } else { fullscreen_alpha(u, az, xy) };
                    redraw_area = true;
                    break;
                }
                if az.alpha != 0.0 {
                    az.alpha = 0.0;
                    redraw_area = true;
                }
            }
            AzoneKind::Scroll { region, horizontal } => {
                let Some(r) = area.regionbase.get_mut(region).filter(|r| r.runtime.visible) else { continue };
                let bars = if horizontal { scroll::HORIZONTAL } else { scroll::VERTICAL };
                let own = if horizontal { Scroller::Horizontal } else { Scroller::Vertical };
                let alpha = if inside {
                    if view2d::scroll_mapped(r.v2d.scroll) & bars == 0 {
                        continue;
                    }
                    match view2d::mouse_in_scrollers(r, xy) {
                        Some(s) if s == own => 255,
                        Some(_) => continue,
                        None if horizontal => scroll_alpha(rct::length_y(&r.v2d.hor, xy[1] - r.winrct.ymin), reach_hor),
                        None => scroll_alpha(rct::length_x(&r.v2d.vert, xy[0] - r.winrct.xmin), reach_vert),
                    }
                } else if az.alpha != 0.0 {
                    0
                } else {
                    continue;
                };
                az.alpha = f32::from(alpha) / 255.0;
                let target = if horizontal { &mut r.v2d.alpha_hor } else { &mut r.v2d.alpha_vert };
                *target = alpha;
                r.tag_redraw_no_rebuild();
            }
            _ => {}
        }
    }
    area.actionzones = zones;
    if redraw_area {
        area.tag_redraw();
    }
    area.flag &= !area_flag::ACTIONZONES_UPDATE;
    found
}

/// The full screen button fades in as the pointer comes near the corner.
fn fullscreen_alpha(u: &UserDef, az: &AZone, xy: [i32; 2]) -> f32 {
    let square = |v: f32| (v as i32).pow(2);
    let d = (xy[0] - i32::from(az.x2)).pow(2) + (xy[1] - i32::from(az.y2)).pow(2);
    let (fade_in, fade_out) = (square(5.0 * unit(u) as f32), square(6.5 * unit(u) as f32));
    if d < square(azone_spot_width_right(u)) || d < fade_in {
        1.0
    } else if d < fade_out {
        1.0 - (d - fade_in) as f32 / (fade_out - fade_in) as f32
    } else {
        0.0
    }
}

/// The pointer's shape over the window's frame (`screen_cursor_set`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FrameCursor {
    Default,
    /// Over an area's corner.
    Edit,
    MoveX,
    MoveY,
    MoveBoth,
}

/// `ED_screen_set_active_region`: finds the region the pointer is on, which keys then go to.
/// Returns the shape of the pointer when it is on none.
pub fn set_active_region(ctx: &mut Context, win: WindowId, xy: [i32; 2]) -> Option<FrameCursor> {
    let border = border_padding(&ctx.user);
    let mut target = None;
    for aref in ctx.area_refs(win) {
        let user = ctx.user;
        let Some(area) = ctx.area_mut(win, aref) else { continue };
        let r = area.totrct;
        let [x, y] = xy.map(|c| c as f32);
        let inside = x > r.xmin as f32 + border
            && x < r.xmax as f32 - border
            && y > r.ymin as f32 + border
            && y < r.ymax as f32 - border;
        if inside && !azones_update(&user, area, xy) {
            target = Some(aref);
            break;
        }
    }
    let previous = ctx.active_screen(win).and_then(|s| s.active_region);
    let active = match target {
        Some(aref) => {
            let area = ctx.area(win, aref)?;
            let hit = area
                .regionbase
                .iter_ids()
                .find(|(_, r)| region_contains_xy(&ctx.user, &ctx.types, area.spacetype, r, xy))
                .map(|(id, _)| (aref, id));
            // Between regions the one before stays active, as in the original.
            hit.or(previous)
        }
        None => None,
    };
    if let Some(s) = ctx.active_screen_mut(win) {
        s.active_region = active;
    }
    if previous != active {
        // Headers show which area is active.
        for aref in [previous, active].into_iter().flatten().map(|(a, _)| a) {
            if let Some(area) = ctx.area_mut(win, aref) {
                for r in area.regionbase.iter_mut() {
                    if matches!(r.regiontype, rgn::HEADER | rgn::TOOL_HEADER) {
                        r.tag_redraw_no_rebuild();
                    }
                }
            }
        }
        if let Some(s) = ctx.active_screen_mut(win) {
            s.do_draw = true;
        }
    }
    active.is_none().then(|| frame_cursor(ctx, win, xy))
}

fn frame_cursor(ctx: &Context, win: WindowId, xy: [i32; 2]) -> FrameCursor {
    let u = &ctx.user;
    let (Some(w), Some(screen)) = (ctx.windows.get(win), ctx.active_screen(win)) else { return FrameCursor::Default };
    if let Some(az) = screen.map.areas.iter().find_map(|a| actionzone_find_xy(u, a, xy)) {
        return match az.kind {
            AzoneKind::Area => FrameCursor::Edit,
            AzoneKind::RegionQuad(_) => FrameCursor::MoveBoth,
            AzoneKind::Region(_, AzEdge::LeftToTopright | AzEdge::RightToTopleft) => FrameCursor::MoveX,
            AzoneKind::Region(..) => FrameCursor::MoveY,
            AzoneKind::Scroll { .. } | AzoneKind::Fullscreen(_) => FrameCursor::Default,
        };
    }
    let Some(edge) = geometry::find_active_edge(u, w, screen, xy) else { return FrameCursor::Default };
    match geometry::edge_axis(w, screen, edge) {
        Some(Axis::Vertical) => FrameCursor::MoveX,
        Some(Axis::Horizontal) => {
            // The edge to the top bar does not move.
            let top = w.screen_rect(u).ymax - (2.0 * u.scale_factor) as i32;
            let y = geometry::edge_vecs(w, screen, edge).map_or(0, |(a, _)| a[1]);
            if y >= top { FrameCursor::Default } else { FrameCursor::MoveY }
        }
        None => FrameCursor::Default,
    }
}

/// `screen_area_edge_from_cursor`: the edge under the pointer with the areas on both sides (above
/// and below, or right and left).
#[must_use]
pub fn edge_from_cursor(
    ctx: &Context,
    win: WindowId,
    xy: [i32; 2],
) -> Option<(EdgeRef, Option<AreaRef>, Option<AreaRef>)> {
    let u = &ctx.user;
    let (w, screen) = (ctx.windows.get(win)?, ctx.active_screen(win)?);
    let edge = geometry::area_map_find_active_edge(&screen.map, &w.rect(), xy, border_padding(u) as i32)
        .map(EdgeRef::Screen)?;
    let d = (4.0 * u.scale_factor) as i32;
    let at = |x: i32, y: i32| screen.map.find_area_xy(None, [x, y]).map(AreaRef::Screen);
    let (one, two) = match geometry::edge_axis(w, screen, edge)? {
        Axis::Horizontal => (at(xy[0], xy[1] + d), at(xy[0], xy[1] - d)),
        Axis::Vertical => (at(xy[0] + d, xy[1]), at(xy[0] - d, xy[1])),
    };
    Some((edge, one, two))
}
