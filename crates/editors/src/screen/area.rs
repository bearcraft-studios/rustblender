// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/screen/area.cc (v5.3.1).

//! An area and its regions: how the area's rectangle is divided between header, tool bar, side
//! bar, the main region and so on, which of them show, and the zones that react to the pointer.

use crate::asset_shelf;
use crate::interface::theme::{self, ThemeColor};
use crate::interface::view2d::{self, scroll};
use crate::interface::{
    PANEL_CATEGORY_MIN_SNAP_WIDTH, PANEL_MIN_DRAW_WIDTH, TOOLBAR_WIDTH, azone_spot_height, azone_spot_width_left,
    azone_spot_width_right, panel_category_min_width,
};
use dna::bTheme;
use windowmanager::context::PollContext;
use windowmanager::rct::{self, rcti};
use windowmanager::screen::{
    AREAMINX, ARegion, AZone, AreaMap, AzEdge, AzoneKind, HEADER_PADDING_Y, HEADERY, QuadviewIndex, RegionData,
    RegionId, RegionList, ScrArea, ScreenState, align, area_flag, region_flag, region_type as rgn,
};
use windowmanager::space::{RegionType, SpaceTypes, space_type};
use windowmanager::userdef::{UserDef, app_flag, uiflag2, unit};

/// `ED_area_headersize`.
#[must_use]
pub fn header_size(u: &UserDef) -> i32 {
    unit(u) + (u.scale_factor * HEADER_PADDING_Y as f32) as i32
}

/// `ED_area_footersize`.
#[must_use]
pub fn footer_size(u: &UserDef) -> i32 {
    header_size(u)
}

/// What laying out an area needs to know of its screen.
#[derive(Clone, Copy)]
pub struct ScreenInfo {
    pub state: ScreenState,
    pub temp: bool,
    /// The screen has one area only.
    pub single: bool,
    /// The window without its bars.
    pub window_rect: rcti,
}

/// The settings and registered editors an area is laid out with.
pub struct AreaEnv<'a> {
    pub user: &'a UserDef,
    pub theme: &'a bTheme,
    pub types: &'a mut SpaceTypes,
    pub poll: PollContext<'a>,
    pub screen: ScreenInfo,
}

/// `ED_region_is_overlap`: the region is drawn over the main one.
#[must_use]
pub fn region_is_overlap(u: &UserDef, theme: &bTheme, spacetype: i8, regiontype: i16) -> bool {
    if regiontype == rgn::HUD {
        return true;
    }
    if u.uiflag2 & uiflag2::REGION_OVERLAP == 0 {
        return false;
    }
    match spacetype {
        space_type::NODE => matches!(regiontype, rgn::TOOLS | rgn::UI | rgn::ASSET_SHELF | rgn::ASSET_SHELF_HEADER),
        // A header only when the theme makes it see-through.
        space_type::VIEW3D if regiontype == rgn::HEADER => theme.space_view3d.header[3] != 255,
        space_type::VIEW3D | space_type::IMAGE => matches!(
            regiontype,
            rgn::TOOLS
                | rgn::UI
                | rgn::TOOL_PROPS
                | rgn::FOOTER
                | rgn::TOOL_HEADER
                | rgn::ASSET_SHELF
                | rgn::ASSET_SHELF_HEADER
        ),
        _ => false,
    }
}

/// A region with its neighbours in the list: the one before it and all after it.
struct Neighbours<'a> {
    prev: Option<&'a mut ARegion>,
    region: &'a mut ARegion,
    after: &'a mut [(u32, ARegion)],
}

fn neighbours(list: &mut RegionList, n: usize) -> Option<Neighbours<'_>> {
    let (before, from) = list.split_at_mut(n);
    let ((_, region), after) = from.split_first_mut()?;
    Some(Neighbours { prev: before.last_mut().map(|(_, r)| r), region, after })
}

/// `region_is_hidden`.
fn is_hidden(prev: Option<&ARegion>, region: &ARegion) -> bool {
    region.is(region_flag::HIDDEN)
        || (region.alignment & align::HIDE_WITH_PREV != 0 && prev.is_some_and(|p| p.is(region_flag::HIDDEN)))
}

/// `rct_fits`: what is left of a rectangle's width after taking `size`.
fn fits_x(r: &rcti, size: i32) -> i32 {
    rct::size_x(r) + 1 - size
}

/// `rct_fits`, for the height.
fn fits_y(r: &rcti, size: i32) -> i32 {
    rct::size_y(r) + 1 - size
}

/// `region_overlap_fix`: regions that overlap the main one and sit on the same side are put side
/// by side; one that would run into a region of the other side does not fit.
fn region_overlap_fix(u: &UserDef, area_winx: i32, list: &mut RegionList, n: usize) {
    let counts = |prev: Option<&ARegion>, r: &ARegion| {
        !is_hidden(prev, r)
            && !r.is(region_flag::POLL_FAILED)
            && r.overlap
            && r.alignment & align::SPLIT_PREV == 0
            && r.side() != align::FLOAT
    };
    // The regions before this one that count, the nearest first: (side, rectangle, width).
    let before: Vec<(i16, rcti, i32)> = (0..n)
        .rev()
        .filter_map(|i| {
            let r = list.at(i)?;
            let prev = i.checked_sub(1).and_then(|p| list.at(p));
            counts(prev, r).then(|| (r.side(), r.winrct, i32::from(r.winx)))
        })
        .collect();
    let Some(region) = list.at_mut(n) else { return };
    let side = region.side();
    if let Some(&(other, _, width)) = before.iter().find(|(_, r, _)| rct::isect(r, &region.winrct).is_some()) {
        if other != side {
            region.flag |= region_flag::TOO_SMALL;
            return;
        }
        if side == align::LEFT {
            if region.winrct.xmax + width > area_winx - unit(u) {
                region.flag |= region_flag::TOO_SMALL;
                return;
            }
            rct::translate(&mut region.winrct, width, 0);
        } else if side == align::RIGHT {
            if region.winrct.xmin - width < unit(u) {
                region.flag |= region_flag::TOO_SMALL;
                return;
            }
            rct::translate(&mut region.winrct, -width, 0);
        }
    }
    // In its final place: still clear of the other sides?
    if before.iter().any(|(other, r, _)| *other != side && rct::isect(r, &region.winrct).is_some()) {
        region.flag |= region_flag::TOO_SMALL;
    }
}

/// The preferred size of a region in pixels.
fn preferred_size(u: &UserDef, global: bool, region: &ARegion, art: &RegionType) -> (i32, i32) {
    // Half a pixel more, so scaling down and up again gives the same.
    let own = |size: i16, pref: i32| {
        let size = if size > 1 { f32::from(size) + 0.5 } else { pref as f32 };
        (u.scale_factor * size) as i32
    };
    let x = own(region.sizex, art.prefsizex);
    let y = match region.regiontype {
        rgn::HEADER | rgn::TOOL_HEADER => header_size(u),
        rgn::FOOTER => footer_size(u),
        rgn::SCRUBBING => (0.9 * footer_size(u) as f32) as i32,
        rgn::ASSET_SHELF if region.sizey <= 1 => asset_shelf::region_prefsizey(u),
        rgn::ASSET_SHELF_HEADER => asset_shelf::header_region_size(u),
        rgn::ASSET_SHELF => own(region.sizey, 0),
        _ if global => header_size(u),
        _ => own(region.sizey, art.prefsizey),
    };
    (x, y)
}

/// Cuts the part of a region at the top or bottom off `from`.
fn cut_height(u: &UserDef, region: &mut ARegion, from: &mut rcti, top: bool, mut size: i32) {
    if size == 0 || (fits_y(from, size) as f32) < u.pixelsize * -2.0 {
        region.flag |= region_flag::TOO_SMALL;
        return;
    }
    size += fits_y(from, size).min(0);
    region.winrct = *from;
    if top {
        region.winrct.ymin = region.winrct.ymax - size + 1;
        from.ymax = region.winrct.ymin - 1;
    } else {
        region.winrct.ymax = region.winrct.ymin + size - 1;
        from.ymin = region.winrct.ymax + 1;
    }
    rct::sanitize(from);
}

/// Cuts the part of a region on the left or right off `from`. A region with category tabs can
/// shrink to its tabs.
fn cut_width(u: &UserDef, has_tabs: bool, region: &mut ARegion, from: &mut rcti, right: bool, mut size: i32) {
    let scale = u.scale_factor;
    let aspect = view2d::aspect_y_if_init(&region.v2d);
    let tabs = panel_category_min_width(u);
    let width = rct::size_x(from) + 1;
    if size == 0 {
        region.flag |= region_flag::TOO_SMALL;
        return;
    }
    if width < size {
        let min = if has_tabs { PANEL_CATEGORY_MIN_SNAP_WIDTH } else { TOOLBAR_WIDTH };
        if width > (scale * min / aspect) as i32 {
            // Narrower than asked for. Nothing is taken off: the original leaves it so.
            region.winrct = *from;
        } else if has_tabs {
            let tabs = (tabs * scale / aspect) as i32;
            region.winrct = *from;
            if right {
                region.winrct.xmin = region.winrct.xmax - tabs + 1;
            } else {
                region.winrct.xmax = region.winrct.xmin + tabs - 1;
            }
        } else {
            region.flag |= region_flag::TOO_SMALL;
            return;
        }
        rct::sanitize(from);
        return;
    }
    if has_tabs && size < ((tabs + PANEL_MIN_DRAW_WIDTH) * scale / aspect) as i32 {
        // Only the tabs, as wide as the preferences have them now.
        size = (tabs * scale / aspect) as i32;
    }
    size += fits_x(from, size).min(0);
    region.winrct = *from;
    if right {
        region.winrct.xmin = region.winrct.xmax - size + 1;
        from.xmax = region.winrct.xmin - 1;
    } else {
        region.winrct.xmax = region.winrct.xmin + size - 1;
        from.xmin = region.winrct.xmax + 1;
    }
    rct::sanitize(from);
}

/// The part of a quad view's `quad`-th region (1 to 4).
fn cut_quad(region: &mut ARegion, space: &mut rcti, quad: i32, ratio: [f32; 2]) {
    let [rx, ry] = ratio.map(|r| if r != 0.0 { r } else { 0.5 });
    let x = space.xmin + ((space.xmax - space.xmin) as f32 * rx) as i32;
    let y = space.ymin + ((space.ymax - space.ymin) as f32 * ry) as i32;
    let w = &mut region.winrct;
    region.runtime.quadview_index = match quad {
        1 => {
            w.xmax = x;
            w.ymax = y;
            QuadviewIndex::BottomLeft
        }
        2 => {
            w.xmax = x;
            w.ymin = y + 1;
            QuadviewIndex::TopLeft
        }
        3 => {
            w.xmin = x + 1;
            w.ymax = y;
            QuadviewIndex::BottomRight
        }
        _ => {
            w.xmin = x + 1;
            w.ymin = y + 1;
            *space = rct::ZERO;
            QuadviewIndex::TopRight
        }
    };
    rct::sanitize(w);
}

/// The rectangle of a floating region (the last operation's settings), at the lower left.
fn float_rect(u: &UserDef, region: &mut ARegion, overlap_remainder: &rcti, prefsizex: i32, prefsizey: i32) {
    let unit = unit(u);
    let mut margin = *overlap_remainder;
    let (w, h) = (rct::size_x(&margin) - unit / 2, rct::size_y(&margin) - unit / 2);
    rct::resize(&mut margin, w.max(0), h.max(0));
    let (x, y) = (margin.xmin + region.runtime.offset_x, margin.ymin + region.runtime.offset_y);
    let y = if region.runtime.hud_padding { y + unit } else { y };
    let want = rcti { xmin: x, xmax: x + prefsizex - 1, ymin: y, ymax: y + prefsizey - 1 };
    region.winrct = rct::isect(&want, &margin).unwrap_or(rct::ZERO);
    if rct::size_x(&region.winrct) != prefsizex - 1 {
        region.flag |= region_flag::SIZE_CLAMP_X;
    }
    if rct::size_y(&region.winrct) != prefsizey - 1 {
        region.flag |= region_flag::SIZE_CLAMP_Y;
    }
    // Room for one widget at least.
    let (x, y) = (region.winrct.xmin, region.winrct.ymin);
    let widget = rcti { xmin: x, xmax: x + unit, ymin: y, ymax: y + unit };
    let room = rct::isect(&widget, &margin).unwrap_or(rct::ZERO);
    if rct::size_x(&room) < unit || rct::size_y(&room) < unit {
        region.flag |= region_flag::TOO_SMALL;
    }
}

/// `region_rect_recursive`: gives every region its part of `rect`, in the order of the list. A
/// region that overlaps takes its part of what the overlapping regions before it left, the
/// others of what is really free.
fn region_rects(env: &mut AreaEnv<'_>, area: &mut ScrArea, rect: rcti) {
    let u = env.user;
    let scale = u.scale_factor;
    let mut remainder = rect;
    let mut overlap_remainder = rect;
    let mut quad = 0;
    let global = area.is_global();
    let sizes: Vec<(i16, i16)> = area.regionbase.iter().map(|r| (r.winx, r.winy)).collect();

    for n in 0..sizes.len() {
        let Some(Neighbours { prev, region, after }) = neighbours(&mut area.regionbase, n) else { break };
        let Some(art) = env.types.region_mut(area.spacetype, region.regiontype) else { continue };
        region.winrct = rct::ZERO;

        // The space to divide: what is left, or the region before this one for a split.
        let split = region.alignment & align::SPLIT_PREV != 0;
        let mut space = match &prev {
            Some(p) if split => p.winrct,
            _ => remainder,
        };
        let mut alignment = region.side();
        let hidden = is_hidden(prev.as_deref(), region);
        region.overlap = region_is_overlap(u, env.theme, area.spacetype, region.regiontype);
        region.flag &= !(region_flag::TOO_SMALL | region_flag::SIZE_CLAMP_X | region_flag::SIZE_CLAMP_Y);
        if after.is_empty() && !matches!(alignment, align::QSPLIT | align::FLOAT) {
            alignment = align::NONE;
        }
        // A region that sizes itself but has no layout step gets a size to start with.
        if region.is(region_flag::DYNAMIC_SIZE) && !art.has_layout {
            if region.sizex == 0 && art.prefsizex == 0 {
                art.prefsizex = AREAMINX;
            }
            if region.sizey == 0 && art.prefsizey == 0 {
                art.prefsizey = HEADERY;
            }
        }
        let (prefsizex, prefsizey) = preferred_size(u, global, region, art);

        if hidden || region.is(region_flag::POLL_FAILED) {
            // Takes no space.
        } else if alignment == align::FLOAT {
            float_rect(u, region, &overlap_remainder, prefsizex, prefsizey);
        } else if fits_y(&space, 1) < 0 || fits_x(&space, 1) < 0 {
            region.flag |= region_flag::TOO_SMALL;
        } else {
            let overlaps = region.overlap;
            match alignment {
                align::NONE => {
                    region.winrct = space;
                    space = rct::ZERO;
                }
                align::TOP | align::BOTTOM => {
                    let from = if overlaps { &mut overlap_remainder } else { &mut space };
                    cut_height(u, region, from, alignment == align::TOP, prefsizey);
                }
                align::LEFT | align::RIGHT => {
                    let from = if overlaps { &mut overlap_remainder } else { &mut space };
                    cut_width(u, art.uses_category_tabs(), region, from, alignment == align::RIGHT, prefsizex);
                }
                align::HSPLIT => {
                    region.winrct = space;
                    if fits_x(&space, prefsizex) > 4 {
                        region.winrct.xmax = rct::cent_x(&space);
                        space.xmin = region.winrct.xmax + 1;
                    } else {
                        space = rct::ZERO;
                    }
                }
                align::VSPLIT => {
                    region.winrct = space;
                    if fits_y(&space, prefsizey) > 4 {
                        region.winrct.ymax = rct::cent_y(&space);
                        space.ymin = region.winrct.ymax + 1;
                    } else {
                        space = rct::ZERO;
                    }
                }
                align::QSPLIT => {
                    region.winrct = space;
                    if quad == 0 {
                        // Four regions from here on, or it is no quad view.
                        for (_, r) in after.iter_mut() {
                            r.alignment = align::QSPLIT;
                        }
                        if after.len() == 3 {
                            quad = 1;
                        } else {
                            log::debug!("a quad view of {} regions", after.len() + 1);
                            space = rct::ZERO;
                        }
                    }
                    if quad > 0 {
                        cut_quad(region, &mut space, quad, area.quadview_ratio);
                        quad += 1;
                    }
                }
                _ => {}
            }
        }

        region.winx = (rct::size_x(&region.winrct) + 1) as i16;
        region.winy = (rct::size_y(&region.winrct) + 1) as i16;
        if region.winy <= i16::from(u.border_width) && !hidden {
            region.flag |= region_flag::TOO_SMALL;
        }
        // Kept for when the region is hidden and shown again.
        if region.winx > 1 {
            region.sizex = ((f32::from(region.winx) + 0.5) / scale) as i16;
        }
        if region.winy > 1 {
            region.sizey = ((f32::from(region.winy) + 0.5) / scale) as i16;
        }
        let overlap = region.overlap;
        // What was divided goes back where it came from.
        match prev {
            Some(p) if split => p.winrct = space,
            _ => remainder = space,
        }
        if overlap && alignment != align::FLOAT {
            region_overlap_fix(u, i32::from(area.winx), &mut area.regionbase, n);
        }

        let Some(Neighbours { prev, region, .. }) = neighbours(&mut area.regionbase, n) else { break };
        // A region that does not show keeps a rectangle of no size, for its action zone.
        if hidden || region.is(region_flag::TOO_SMALL) {
            region.winrct = if region.overlap { overlap_remainder } else { space };
            let w = &mut region.winrct;
            match alignment {
                align::TOP => w.ymin = w.ymax,
                align::BOTTOM => w.ymax = w.ymin,
                align::RIGHT => w.xmin = w.xmax,
                _ => w.xmax = w.xmin,
            }
            rct::sanitize(w);
        }
        if split && let Some(p) = prev {
            p.winx = (rct::size_x(&p.winrct) + 1) as i16;
            p.winy = (rct::size_y(&p.winrct) + 1) as i16;
        }
        // After a region that does not overlap, the overlapping ones start anew.
        if !overlap {
            overlap_remainder = remainder;
        }
    }

    let is_view3d = area.spacetype == space_type::VIEW3D;
    for (region, old) in area.regionbase.iter_mut().zip(sizes) {
        if (region.winx, region.winy) != old {
            if is_view3d {
                region.tag_redraw();
            } else {
                region.tag_redraw_no_rebuild();
            }
        }
        region.runtime.visible_rect = rct::ZERO;
    }
}

/// `area_calc_totrct`: an area's rectangle between its vertices, with a gap to its neighbours.
fn area_calc_totrct(u: &UserDef, screen: &ScreenInfo, area: &mut ScrArea, corners: rcti) {
    let border = f32::from(u.border_width) * u.scale_factor;
    let px = border.max(u.scale_factor) as i32;
    let px_edge = border.min(u.scale_factor * 2.0) as i32;
    let win = &screen.window_rect;
    let mut r = corners;
    if !area.is_global() && screen.state != ScreenState::Full && !screen.temp && !screen.single {
        r.xmin += if r.xmin > win.xmin { px } else { px_edge };
        r.xmax -= if r.xmax < win.xmax - 1 { px } else { px_edge };
        r.ymin += if r.ymin > win.ymin { px } else { px_edge };
        // A small gap below the top bar.
        r.ymax = if r.ymax < win.ymax - 1 { r.ymax - px } else { (r.ymax as f32 - u.pixelsize) as i32 };
    }
    area.totrct = r;
    area.winx = (rct::size_x(&r) + 1) as i16;
    area.winy = (rct::size_y(&r) + 1) as i16;
}

/// The rectangle between an area's vertices.
#[must_use]
pub fn area_corners(map: &AreaMap, area: &ScrArea) -> rcti {
    let (v1, v2, v4) = (map.vec(area.v1), map.vec(area.v2), map.vec(area.v4));
    rcti { xmin: v1[0], xmax: v4[0], ymin: v1[1], ymax: v2[1] }
}

/// `region_evaluate_visibility`.
fn region_is_visible(prev: Option<&ARegion>, region: &ARegion) -> bool {
    use region_flag::{HIDDEN, POLL_FAILED, TOO_SMALL};
    !region.is(POLL_FAILED | HIDDEN | TOO_SMALL)
        && !(region.alignment & (align::SPLIT_PREV | align::HIDE_WITH_PREV) != 0
            && prev.is_some_and(|p| p.is(HIDDEN | TOO_SMALL)))
}

fn push_azone(area: &mut ScrArea, kind: AzoneKind, [x1, y1, x2, y2]: [f32; 4]) {
    let [x1, y1, x2, y2] = [x1 as i16, y1 as i16, x2 as i16, y2 as i16];
    let rect = rct::init(i32::from(x1), i32::from(x2), i32::from(y1), i32::from(y2));
    area.actionzones.push(AZone { kind, x1, y1, x2, y2, rect, alpha: 0.0 });
}

/// `area_azone_init`: the corners.
fn area_azone_init(u: &UserDef, screen: &ScreenInfo, area: &mut ScrArea) {
    area.actionzones.clear();
    if screen.state != ScreenState::Normal
        || u.app_flag & app_flag::LOCK_CORNER_SPLIT != 0
        || area.is_global()
        || screen.temp
    {
        return;
    }
    // Higher on the left, as high as the header; low on the right, clear of scroll bars.
    let r = area.totrct;
    let (xmin, xmax, ymin, ymax) = (r.xmin as f32, r.xmax as f32, r.ymin as f32, r.ymax as f32);
    let (left, right, spot) = (azone_spot_width_left(u), azone_spot_width_right(u), azone_spot_height(u));
    let (px, header) = (u.pixelsize, header_size(u) as f32);
    for coords in [
        [xmin - px, ymin - px, xmin + left, ymin + header],
        [xmax - right, ymin - px, xmax + px, ymin + spot],
        [xmin - px, ymax - header, xmin + left, ymax + px],
        [xmax - right, ymax - spot, xmax + px, ymax + px],
    ] {
        push_azone(area, AzoneKind::Area, coords);
    }
}

/// `region_azone_edge`: the zone along a region's edge, to resize it.
fn region_azone_edge(u: &UserDef, theme: &bTheme, spacetype: i8, region: &ARegion, edge: AzEdge) -> [f32; 4] {
    let narrow = rgn::is_header_any(region.regiontype);
    let transparent =
        !narrow && region.overlap && theme::color(u, theme, spacetype, region.regiontype, ThemeColor::Back)[3] < 50;
    let (outside, inside) = match (narrow, transparent) {
        (true, _) => (2.0, 1.0),
        (false, true) => (3.0, 8.0),
        (false, false) => (3.0, 4.0),
    };
    // Only the part inside the region follows its zoom.
    let pad_out = (outside * u.scale_factor).trunc();
    let pad_in = (inside * u.scale_factor / view2d::aspect_y(&region.v2d)).trunc();
    let w = &region.winrct;
    let (xmin, xmax, ymin, ymax) = (w.xmin as f32, w.xmax as f32, w.ymin as f32, w.ymax as f32);
    match edge {
        AzEdge::TopToBottomright => [xmin, ymax + pad_out, xmax, ymax - pad_in],
        AzEdge::BottomToTopleft => [xmin, ymin + pad_out, xmax, ymin - pad_in],
        AzEdge::LeftToTopright => [xmin - pad_out, ymin, xmin + pad_in, ymax],
        AzEdge::RightToTopleft => [xmax - pad_in, ymin, xmax + pad_out, ymax],
    }
}

/// `region_azone_tab_plus`: the tab that brings a hidden region back.
fn region_azone_tab(u: &UserDef, area_ymin: i32, region: &ARegion, edge: AzEdge) -> [f32; 4] {
    let (tab_x, tab_y) = (unit(u) as f32, 0.5 * unit(u) as f32);
    let w = &region.winrct;
    let (xmin, xmax, ymin, ymax) = (w.xmin as f32, w.xmax as f32, w.ymin as f32, w.ymax as f32);
    match edge {
        AzEdge::TopToBottomright => {
            let add = if w.ymax == area_ymin { 1.0 } else { 0.0 };
            [xmax - 2.0 * tab_x, ymax - u.pixelsize, xmax - tab_x, ymax - add + tab_y]
        }
        AzEdge::BottomToTopleft => [xmax - 2.0 * tab_x, ymin - tab_y, xmax - tab_x, ymin + u.pixelsize],
        AzEdge::LeftToTopright => [xmin - tab_y, ymax - 2.0 * tab_x, xmin + u.pixelsize, ymax - tab_x],
        AzEdge::RightToTopleft => [xmax - u.pixelsize, ymax - 2.0 * tab_x, xmax + tab_y, ymax - tab_x],
    }
}

/// `region_azone_edge_poll`: the region's edge can be pulled now.
fn region_azone_edge_poll(u: &UserDef, area: &ScrArea, prev: Option<&ARegion>, region: &ARegion, full: bool) -> bool {
    use region_flag::{HIDDEN, POLL_FAILED, TOO_SMALL};
    if region.is(POLL_FAILED) || i32::from(area.winy) < (header_size(u) as f32 * 1.5) as i32 {
        return false;
    }
    if region.alignment & (align::SPLIT_PREV | align::HIDE_WITH_PREV) != 0
        && prev.is_some_and(|p| p.is(HIDDEN | TOO_SMALL))
    {
        return false;
    }
    if region.is(HIDDEN | TOO_SMALL) {
        !full && u.app_flag & app_flag::HIDE_REGION_TOGGLE == 0
    } else {
        !matches!(region.regiontype, rgn::HEADER | rgn::TOOL_HEADER)
            && !(region.regiontype == rgn::NAV_BAR && area.spacetype == space_type::PROPERTIES)
            && u.app_flag & app_flag::LOCK_EDGE_RESIZE == 0
    }
}

/// `region_azones_add_edge` with `region_azone_edge_init`.
fn region_azones_add_edge(env: &AreaEnv<'_>, area: &mut ScrArea, n: usize, side: i16) {
    let edge = match side {
        align::TOP => AzEdge::BottomToTopleft,
        align::BOTTOM => AzEdge::TopToBottomright,
        align::RIGHT => AzEdge::LeftToTopright,
        align::LEFT => AzEdge::RightToTopleft,
        _ => return,
    };
    let (Some(id), Some(region)) = (area.regionbase.id_at(n), area.regionbase.at(n)) else { return };
    let prev = n.checked_sub(1).and_then(|p| area.regionbase.at(p));
    if !region_azone_edge_poll(env.user, area, prev, region, env.screen.state == ScreenState::Full) {
        return;
    }
    let coords = if region.is(region_flag::HIDDEN | region_flag::TOO_SMALL) {
        region_azone_tab(env.user, area.totrct.ymin, region, edge)
    } else {
        region_azone_edge(env.user, env.theme, area.spacetype, region, edge)
    };
    push_azone(area, AzoneKind::Region(id, edge), coords);
}

/// `region_azones_add`.
fn region_azones_add(env: &AreaEnv<'_>, area: &mut ScrArea, n: usize) {
    let u = env.user;
    let (Some(id), Some(region)) = (area.regionbase.id_at(n), area.regionbase.at(n)) else { return };
    // The tab of a hidden tool header would sit on the header's.
    if region.regiontype == rgn::TOOL_HEADER {
        return;
    }
    let (alignment, side, winrct) = (region.alignment, region.side(), region.winrct);
    let (regiontype, quad, scrolls) = (region.regiontype, region.runtime.quadview_index, region.v2d.scroll);
    if alignment == align::QSPLIT && quad == QuadviewIndex::BottomLeft {
        // `quadview_azone_init`.
        let half_line = (u.pixelsize / 2.0).floor() as i32;
        let pad = (((u.scale_factor + u.pixelsize) * 2.0) as i32 + half_line) as f32;
        let (x, y) = (winrct.xmax as f32 + 1.0, winrct.ymax as f32 + 1.0);
        push_azone(area, AzoneKind::RegionQuad(id), [x - pad, y - pad, x + pad, y + pad]);
    }
    region_azones_add_edge(env, area, n, side);
    // A split region also continues the edge of the one before it.
    if alignment & align::SPLIT_PREV != 0
        && let Some(side) = n.checked_sub(1).and_then(|p| area.regionbase.at(p)).map(ARegion::side)
    {
        region_azones_add_edge(env, area, n, side);
    }
    if env.screen.state == ScreenState::Full && !area.is_global() && matches!(regiontype, rgn::WINDOW | rgn::PREVIEW) {
        // `fullscreen_azone_init`.
        let (x2, y2) = if u.uiflag2 & uiflag2::REGION_OVERLAP != 0 {
            let visible = region_visible_rect(area, id);
            (winrct.xmin + visible.xmax, winrct.ymin + visible.ymax)
        } else {
            (winrct.xmax, winrct.ymax)
        };
        // `AZONEFADEOUT`.
        let size = 6.5 * unit(u) as f32;
        let (x2, y2) = (x2 as f32, y2 as f32);
        push_azone(area, AzoneKind::Fullscreen(id), [x2 - size, y2 - size, x2, y2]);
    }
    for (bars, horizontal) in [(scroll::VERTICAL, false), (scroll::HORIZONTAL, true)] {
        if scrolls & bars != 0 {
            push_azone(area, AzoneKind::Scroll { region: id, horizontal }, [0.0; 4]);
            if let Some(region) = area.regionbase.get_mut(id) {
                if horizontal {
                    region.v2d.alpha_hor = 0;
                } else {
                    region.v2d.alpha_vert = 0;
                }
            }
        }
    }
}

/// `ED_region_visible_rect`: the part of a region other regions do not cover, relative to it.
pub fn region_visible_rect(area: &mut ScrArea, id: RegionId) -> rcti {
    let Some(region) = area.regionbase.get(id) else { return rct::ZERO };
    if !rct::is_zero(&region.runtime.visible_rect) {
        return region.runtime.visible_rect;
    }
    let mut r = region.winrct;
    for (other_id, other) in area.regionbase.iter_ids() {
        if other_id == id || !other.overlap || rct::isect(&r, &other.winrct).is_none() {
            continue;
        }
        let o = &other.winrct;
        // Within one pixel too: two regions can share a side.
        match other.side() {
            align::LEFT | align::RIGHT => {
                if (r.xmin - o.xmin).abs() < 2 {
                    r.xmin = o.xmax;
                }
                if (r.xmax - o.xmax).abs() < 2 {
                    r.xmax = o.xmin;
                }
            }
            align::TOP | align::BOTTOM => {
                if (r.ymin - o.ymin).abs() < 2 {
                    r.ymin = o.ymax;
                }
                if (r.ymax - o.ymax).abs() < 2 {
                    r.ymax = o.ymin;
                }
            }
            _ => {}
        }
    }
    rct::translate(&mut r, -region.winrct.xmin, -region.winrct.ymin);
    if let Some(region) = area.regionbase.get_mut(id) {
        region.runtime.visible_rect = r;
    }
    r
}

/// `area_regions_poll`: asks every region whether it exists for what is being edited. `true`
/// when one changed.
pub fn area_regions_poll(env: &mut AreaEnv<'_>, area: &mut ScrArea, corners: rcti) -> bool {
    let mut changed = false;
    for n in 0..area.regionbase.len() {
        let Some(region) = area.regionbase.at_mut(n) else { break };
        let (old, regiontype) = (region.flag, region.regiontype);
        region.flag &= !region_flag::POLL_FAILED;
        let art = env.types.region(area.spacetype, regiontype);
        let ok = art.and_then(|t| t.poll).is_none_or(|poll| poll(&env.poll, area));
        if !ok {
            if let Some(region) = area.regionbase.at_mut(n) {
                region.flag |= region_flag::POLL_FAILED;
            }
        } else if regiontype == rgn::ASSET_SHELF
            && let Some(region) = area.regionbase.at(n)
        {
            let (data, flags) = asset_shelf::region_on_poll_success(&env.poll, area, region);
            let shown_or_hidden = flags != region.flag;
            if let Some(region) = area.regionbase.at_mut(n) {
                region.data = RegionData::AssetShelf(data);
                region.flag = flags;
            }
            if shown_or_hidden {
                // `ED_region_visibility_change_update`.
                area_init(env, area, corners);
                area.tag_redraw();
            }
        }
        if let Some(region) = area.regionbase.at_mut(n)
            && region.flag != old
        {
            changed = true;
            region.v2d.flag &= !view2d::flag::IS_INIT;
        }
    }
    changed
}

/// `ED_area_init`: lays an area out between its vertices (`corners`) and readies its regions.
pub fn area_init(env: &mut AreaEnv<'_>, area: &mut ScrArea, corners: rcti) {
    if area.is_hidden_global() {
        return;
    }
    area_calc_totrct(env.user, &env.screen, area, corners);
    area_regions_poll(env, area, corners);
    let rect = area.totrct;
    region_rects(env, area, rect);
    area.flag &= !area_flag::REGION_SIZE_UPDATE;
    area_azone_init(env.user, &env.screen, area);
    for n in 0..area.regionbase.len() {
        let init =
            area.regionbase.at(n).and_then(|r| env.types.region(area.spacetype, r.regiontype)).and_then(|art| art.init);
        let Some(Neighbours { prev, region, .. }) = neighbours(&mut area.regionbase, n) else { break };
        region.runtime.visible = region_is_visible(prev.as_deref(), region);
        if region.runtime.visible
            && let Some(init) = init
        {
            init(env.user, region);
        }
        // After the init: scroll bars are known then.
        region_azones_add(env, area, n);
    }
}

/// `ED_area_tag_region_size_update`: a region's layout changed its size.
pub fn area_tag_region_size_update(area: &mut ScrArea, changed: RegionId) {
    if area.flag & area_flag::REGION_SIZE_UPDATE != 0 {
        return;
    }
    area.flag |= area_flag::REGION_SIZE_UPDATE;
    let Some(at) = area.regionbase.position(changed) else { return };
    let Some((side, overlap)) = area.regionbase.get(changed).map(|r| (r.alignment, r.overlap)) else { return };
    if side == align::FLOAT {
        return;
    }
    for r in area.regionbase.iter_mut().skip(at + 1) {
        if r.overlap == overlap && r.alignment != align::FLOAT {
            r.tag_redraw();
        }
    }
}

/// `ED_area_max_regionsize`: how big a region may be pulled so it still fits, unscaled.
#[must_use]
pub fn area_max_regionsize(u: &UserDef, area: &ScrArea, id: RegionId, edge: AzEdge) -> i32 {
    let Some(region) = area.regionbase.get(id) else { return 0 };
    let dist = if region.alignment & align::SPLIT_PREV != 0 {
        let prev = area.regionbase.position(id).and_then(|n| n.checked_sub(1)).and_then(|n| area.regionbase.at(n));
        let (px, py) = prev.map_or((0, 0), |p| (i32::from(p.winx), i32::from(p.winy)));
        let both = if matches!(region.side(), align::TOP | align::BOTTOM) {
            py + i32::from(region.winy)
        } else {
            px + i32::from(region.winx)
        };
        (both as f32 - u.pixelsize) as i32
    } else {
        let mut dist = if edge.is_side() { rct::size_x(&area.totrct) } else { rct::size_y(&area.totrct) };
        for (other_id, r) in area.regionbase.iter_ids() {
            if other_id == id {
                continue;
            }
            let bar = matches!(r.regiontype, rgn::HEADER | rgn::TOOL_HEADER | rgn::FOOTER | rgn::ASSET_SHELF_HEADER);
            dist -= match (region.alignment, r.alignment) {
                (align::LEFT, align::RIGHT) | (align::RIGHT, align::LEFT) => i32::from(r.winx),
                (align::TOP, other) if other == align::BOTTOM || bar => i32::from(r.winy),
                (align::BOTTOM, other) if other == align::TOP || bar => i32::from(r.winy),
                _ => 0,
            };
        }
        dist
    };
    (dist as f32 / u.scale_factor) as i32
}
