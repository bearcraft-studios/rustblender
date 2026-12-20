// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/screen/screen_ops.cc (v5.3.1).

//! What a drag on the window's frame does: moving the edge between areas, the edge of a region
//! and the middle of a quad view. Each starts from where the pointer went down and is told where
//! it is now; the same steps run an operator called with numbers.

use super::area::{area_max_regionsize, footer_size, header_size};
use super::edit::{global_areas_sync, region_toggle_hidden};
use super::geometry::{self, Axis};
use super::query::{actionzone_find_xy, edge_from_cursor};
use crate::interface::panel_category_min_width;
use crate::interface::view2d;
use windowmanager::context::{Context, WindowId, global_size_y, round_fl_to_int};
use windowmanager::rct::{self, rcti};
use windowmanager::screen::{
    AREAMINX, AreaMap, AreaRef, AzEdge, ScrArea, VertId, align, region_flag, region_type as rgn,
};
use windowmanager::space::{SpaceData, space_type};
use windowmanager::userdef::unit;

/// `AreaMoveSnapType`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveSnap {
    None,
    /// Whole pixels, with a slight pull to an area's smallest size.
    AreaGrid,
    /// Fractions of the screen and edges in line (with Ctrl).
    FractionAndAdjacent,
    /// All or nothing, for the window's bars.
    BiggerSmallerOnly,
}

/// `sAreaMoveData`: an edge between areas being moved.
pub struct AreaMove {
    win: WindowId,
    pub axis: Axis,
    /// Where the edge was.
    pub origval: i32,
    /// How far it can go each way.
    pub bigger: i32,
    pub smaller: i32,
    pub snap: MoveSnap,
    /// Edges in line could move along.
    pub can_extend: bool,
    /// The areas above and below the edge, or right and left of it.
    area1: Option<AreaRef>,
    area2: Option<AreaRef>,
}

/// The vertices an operator moves (`editflag`) are those the selection functions flagged.
fn flags_to_editflags(ctx: &mut Context, win: WindowId) {
    ctx.each_vert(win, |v| v.editflag = v.flag);
}

/// The corners of an area that move.
fn moving(map: &AreaMap, a: &ScrArea) -> [bool; 4] {
    [a.v1, a.v2, a.v3, a.v4].map(|v: VertId| map.verts.get(v).is_some_and(|v| v.editflag != 0))
}

/// `area_move_set_limits`: how far the edge can go each way, and whether it is a bar's, which is
/// either open or collapsed.
fn move_limits(ctx: &Context, win: WindowId, axis: Axis) -> Option<(i32, i32, bool)> {
    let u = &ctx.user;
    let (w, screen) = (ctx.windows.get(win)?, ctx.active_screen(win)?);
    for a in w.global_areas.areas.iter() {
        let g = a.global?;
        let size_min = (global_size_y(u, g.size_min) - 1).max(0);
        let size_max = global_size_y(u, g.size_max) - 1;
        let map = &w.global_areas;
        let [m1, m2, m3, m4] = moving(map, a);
        let (v1, v2, v4) = (map.vec(a.v1), map.vec(a.v2), map.vec(a.v4));
        let limits = if m1 && m2 {
            (v4[0] - size_min, v4[0] - size_max)
        } else if m2 && m3 {
            (v1[1] + size_max, v1[1] + size_min)
        } else if m3 && m4 {
            (v1[0] + size_max, v1[0] + size_min)
        } else if m4 && m1 {
            (v2[1] - size_min, v2[1] - size_max)
        } else {
            continue;
        };
        return Some((limits.0, limits.1, true));
    }
    let (mut bigger, mut smaller) = (100_000, 100_000);
    for a in screen.map.areas.iter() {
        let [m1, m2, m3, m4] = moving(&screen.map, a);
        match axis {
            Axis::Horizontal => {
                let room = i32::from(a.winy) - header_size(u);
                if m1 && m4 {
                    bigger = bigger.min(room);
                } else if m2 && m3 {
                    smaller = smaller.min(room);
                }
            }
            Axis::Vertical => {
                let room = i32::from(a.winx) - (AREAMINX as f32 * u.scale_factor) as i32 - 1;
                if m1 && m2 {
                    bigger = bigger.min(room);
                } else if m3 && m4 {
                    smaller = smaller.min(room);
                }
            }
        }
    }
    Some((bigger, smaller, false))
}

impl AreaMove {
    /// `area_move_init`: takes hold of the edge at `xy`. `None` when there is none, or a scroll
    /// bar or corner of the area under the pointer has priority.
    pub fn start(ctx: &mut Context, win: WindowId, xy: [i32; 2], extend: bool, snap: bool) -> Option<AreaMove> {
        let user = ctx.user;
        let edge = geometry::find_active_edge(&user, ctx.windows.get(win)?, ctx.active_screen(win)?, xy);
        if let Some(area) = ctx.area.and_then(|a| ctx.area(win, a))
            && actionzone_find_xy(&user, area, xy).is_some()
        {
            return None;
        }
        let edge = edge?;
        let (area1, area2) = edge_from_cursor(ctx, win, xy).map_or((None, None), |(_, a, b)| (a, b));
        let (w, screen) = ctx.window_and_screen(win)?;
        let axis = geometry::edge_axis(w, screen, edge)?;
        let (a, _) = geometry::edge_vecs(w, screen, edge)?;
        let origval = if axis == Axis::Horizontal { a[1] } else { a[0] };
        let can_extend = geometry::edge_can_extend(&user, w, screen, edge);
        if can_extend && extend {
            geometry::select_extended_edge(&user, w, screen, edge);
        } else {
            geometry::select_connected_edge(w, screen, edge);
        }
        flags_to_editflags(ctx, win);
        let (bigger, smaller, bar) = move_limits(ctx, win, axis)?;
        let snap = match (snap, bar) {
            (true, _) => MoveSnap::FractionAndAdjacent,
            (false, true) => MoveSnap::BiggerSmallerOnly,
            (false, false) => MoveSnap::AreaGrid,
        };
        Some(AreaMove { win, axis, origval, bigger, smaller, snap, can_extend, area1, area2 })
    }

    /// `area_snap_calc_location`.
    fn snapped(&self, ctx: &Context, delta: i32) -> i32 {
        let u = &ctx.user;
        let cursor = self.origval + delta;
        let min = self.origval - self.smaller;
        let max = self.origval + self.bigger;
        match self.snap {
            MoveSnap::None => cursor,
            MoveSnap::BiggerSmallerOnly => {
                if cursor >= self.bigger {
                    self.bigger
                } else {
                    self.smaller
                }
            }
            MoveSnap::AreaGrid => {
                // The grid is one pixel.
                let at = if delta == self.bigger || delta == -self.smaller { cursor } else { clamp(cursor, min, max) };
                let threshold = (header_size(u) as f32 * 0.6) as i32;
                self.size_snaps(ctx, min, max).into_iter().find(|s| (at - s).abs() < threshold).unwrap_or(at)
            }
            MoveSnap::FractionAndAdjacent => self.fraction_snap(ctx, cursor, min, max).unwrap_or(cursor),
        }
    }

    /// The places an edge is drawn to: the smallest sizes of the areas on both sides, and those
    /// that keep their time ruler, playback bar or one line of a console in sight.
    fn size_snaps(&self, ctx: &Context, min: i32, max: i32) -> Vec<i32> {
        let u = &ctx.user;
        let mut snaps = vec![min];
        if self.axis == Axis::Horizontal {
            let area = |a: Option<AreaRef>| a.and_then(|a| ctx.area(self.win, a));
            let (above, below) = (area(self.area1), area(self.area2));
            let scrub = (23.0 * u.scale_factor) as i32;
            let mut pos = min;
            if below.is_some_and(has_scrubbing) {
                pos += scrub;
                snaps.push(pos);
            }
            if below.is_some_and(has_playback_bars) {
                pos += footer_size(u);
                snaps.push(pos);
            }
            pos = max;
            if above.is_some_and(has_playback_bars) {
                pos -= footer_size(u);
                snaps.push(pos);
            }
            if above.is_some_and(has_scrubbing) {
                pos -= scrub;
                snaps.push(pos);
            }
            let line = |a: &ScrArea| match a.spacedata.first().map(|s| &s.data) {
                Some(SpaceData::Console(c)) if a.spacetype == space_type::CONSOLE => {
                    Some((c.line_height as f32 * u.scale_factor * 1.5) as i32)
                }
                _ => None,
            };
            snaps.extend(below.and_then(line).map(|h| min + h));
            snaps.extend(above.and_then(line).map(|h| max - h));
        }
        snaps.push(max);
        snaps
    }

    fn fraction_snap(&self, ctx: &Context, cursor: i32, min: i32, max: i32) -> Option<i32> {
        let (w, screen) = (ctx.windows.get(self.win)?, ctx.active_screen(self.win)?);
        let r = w.screen_rect(&ctx.user);
        let (size, start) = match self.axis {
            Axis::Vertical => (rct::size_x(&r), r.xmin),
            Axis::Horizontal => (rct::size_y(&r), r.ymin),
        };
        const PARTS: i32 = 24;
        let min_snap = (size as f32 / PARTS as f32 / 4.0) as i32;
        let mut best: Option<(i32, i32)> = None;
        // A later one wins a tie.
        let mut consider = |at: i32| {
            let d = (cursor - at).abs();
            if best.is_none_or(|(b, _)| b >= d) {
                best = Some((d, at));
            }
        };
        for i in 0..=PARTS {
            let at = match i {
                0 => min,
                PARTS => max,
                _ => start + round_fl_to_int((size * i / PARTS) as f32),
            };
            let near_min = at < min || (at > min && at < min + min_snap);
            let near_max = at > max || (at < max && at > max - min_snap);
            if !near_min && !near_max {
                consider(at);
            }
        }
        let (along, across) = if self.axis == Axis::Vertical { (0, 1) } else { (1, 0) };
        let vecs = |edited: bool| {
            screen
                .map
                .verts
                .iter()
                .filter(move |v| (v.editflag != 0) == edited)
                .map(|v| [i32::from(v.x), i32::from(v.y)])
        };
        let c = |v: [i32; 2], i: usize| if i == 0 { v[0] } else { v[1] };
        for v1 in vecs(true) {
            for v2 in vecs(false) {
                let at = c(v2, along);
                if c(v1, across) == c(v2, across) && min < at && at < max {
                    consider(at);
                }
            }
        }
        best.map(|(_, at)| at)
    }

    /// `area_move_apply_do`: moves the edge `delta` pixels from where it was.
    pub fn apply(&self, ctx: &mut Context, delta: i32) {
        let delta =
            if self.snap == MoveSnap::BiggerSmallerOnly { delta } else { clamp(delta, -self.smaller, self.bigger) };
        let at = self.snapped(ctx, delta) as i16;
        let axis = self.axis;
        let mut moved = false;
        let mut done = false;
        ctx.each_vert(self.win, |v| {
            if v.editflag == 0 || done {
                return;
            }
            let c = if axis == Axis::Vertical { &mut v.x } else { &mut v.y };
            // Nothing will change for the other vertices either.
            done = *c == at;
            moved |= !done;
            *c = at;
        });
        if !moved {
            return;
        }
        let scale = ctx.user.scale_factor;
        let mut bar_moved = false;
        for aref in ctx.area_refs(self.win) {
            let Some(map) = ctx.area_map(self.win, aref) else { continue };
            let Some((any, height)) =
                ctx.area(self.win, aref).map(|a| (moving(map, a).contains(&true), geometry::area_height(map, a)))
            else {
                continue;
            };
            if !any {
                continue;
            }
            if let Some(a) = ctx.area_mut(self.win, aref) {
                if let Some(g) = a.global.as_mut() {
                    let height = round_fl_to_int(height as f32 / scale);
                    let d = |size: i16| (height - i32::from(size)).abs();
                    g.cur_fixed_height = if d(g.size_min) < d(g.size_max) { g.size_min } else { g.size_max };
                    bar_moved = true;
                }
                a.tag_redraw_no_rebuild();
            }
        }
        if bar_moved {
            for aref in ctx.area_refs(self.win) {
                if let Some(a) = ctx.area_mut(self.win, aref) {
                    a.tag_redraw();
                }
            }
        }
        if let Some((w, s)) = ctx.window_and_screen(self.win) {
            global_areas_sync(w, s);
            s.do_refresh = true;
        }
    }

    /// `area_move_exit`.
    pub fn finish(self, ctx: &mut Context) {
        if let Some(s) = ctx.active_screen_mut(self.win) {
            s.map.remove_double_edges();
        }
    }
}

/// `CLAMP`, which does not mind limits in the wrong order.
fn clamp(a: i32, lo: i32, hi: i32) -> i32 {
    if a < lo {
        lo
    } else if a > hi {
        hi
    } else {
        a
    }
}

fn region_visible(a: &ScrArea, regiontype: i16) -> bool {
    a.region_of_type(regiontype).and_then(|id| a.regionbase.get(id)).is_some_and(|r| r.runtime.visible)
}

/// `area_has_scrubbing_snap`: the editor has a time ruler on top.
fn has_scrubbing(a: &ScrArea) -> bool {
    match a.spacetype {
        space_type::ACTION | space_type::GRAPH | space_type::NLA => true,
        space_type::SEQ => region_visible(a, rgn::WINDOW),
        space_type::CLIP => region_visible(a, rgn::PREVIEW),
        _ => false,
    }
}

/// `area_has_playback_snap`: the editor has a header and a bar with playback buttons.
fn has_playback_bars(a: &ScrArea) -> bool {
    matches!(a.spacetype, space_type::ACTION | space_type::GRAPH | space_type::NLA | space_type::SEQ)
        && region_visible(a, rgn::FOOTER)
        && region_visible(a, rgn::HEADER)
}

/// `RegionMoveData`: a region's edge being pulled.
pub struct RegionScale {
    win: WindowId,
    area: AreaRef,
    region: windowmanager::RegionId,
    edge: AzEdge,
    origval: i32,
    orig_xy: [i32; 2],
    maxsize: i32,
}

/// `is_split_edge`: the edge is the one between the region and the one it was split from.
fn is_split_edge(side: i16, edge: AzEdge) -> bool {
    matches!(
        (side, edge),
        (align::BOTTOM, AzEdge::TopToBottomright)
            | (align::TOP, AzEdge::BottomToTopleft)
            | (align::LEFT, AzEdge::RightToTopleft)
            | (align::RIGHT, AzEdge::LeftToTopright)
    )
}

impl RegionScale {
    /// `region_scale_invoke`, from the zone along a region's edge.
    pub fn start(
        ctx: &mut Context,
        win: WindowId,
        area: AreaRef,
        (region, edge): (windowmanager::RegionId, AzEdge),
        xy: [i32; 2],
    ) -> Option<RegionScale> {
        let user = ctx.user;
        let a = ctx.area_mut(win, area)?;
        let r = a.regionbase.get(region)?;
        let before = a.regionbase.position(region)?.checked_sub(1).and_then(|n| a.regionbase.id_at(n));
        // Sometimes the region before is the one to resize.
        let region = match before {
            Some(prev) if r.alignment & align::SPLIT_PREV != 0 && !is_split_edge(r.side(), edge) => prev,
            Some(prev) if r.alignment & align::SPLIT_SCALE_PREV != 0 => prev,
            _ => region,
        };
        let maxsize = area_max_regionsize(&user, a, region, edge).clamp(0, 1000);
        let r = a.regionbase.get_mut(region)?;
        if r.sizex == 0 {
            r.sizex = r.winx;
        }
        if r.sizey == 0 {
            r.sizey = r.winy;
        }
        // Or a hidden one could not be pulled out a second time.
        if r.is(region_flag::HIDDEN) {
            if edge.is_side() {
                (r.winx, r.sizex) = (0, 0);
            } else {
                (r.winy, r.sizey) = (0, 0);
            }
        }
        let origval = i32::from(if edge.is_side() { r.sizex } else { r.sizey });
        Some(RegionScale { win, area, region, edge, origval, orig_xy: xy, maxsize })
    }

    /// `region_scale_validate_size`.
    fn validate_size(&self, ctx: &mut Context) {
        let max = self.maxsize - (unit(&ctx.user) as f32 / ctx.user.scale_factor) as i32;
        let side = self.edge.is_side();
        if let Some(r) = ctx.region_mut(self.win, self.area, self.region)
            && !r.is(region_flag::HIDDEN)
        {
            let size = if side { &mut r.sizex } else { &mut r.sizey };
            if max > 0 && i32::from(*size) > max {
                *size = max as i16;
            }
        }
    }

    /// `region_scale_toggle_hidden`.
    fn toggle_hidden(&self, ctx: &mut Context) {
        let user = ctx.user;
        if let Some(r) = ctx.region_mut(self.win, self.area, self.region)
            && r.is(region_flag::HIDDEN)
        {
            // Hidden regions may have a bad view.
            view2d::cur_rect_validate(&user, &mut r.v2d);
        }
        region_toggle_hidden(ctx, self.win, self.area, self.region);
        self.validate_size(ctx);
        // The tool header comes back with the header unless the user hid it.
        let Some(a) = ctx.area(self.win, self.area) else { return };
        let shown_header =
            a.regionbase.get(self.region).is_some_and(|r| !r.is(region_flag::HIDDEN) && r.regiontype == rgn::HEADER);
        if shown_header
            && let Some(id) = a.region_of_type(rgn::TOOL_HEADER)
            && a.regionbase.get(id).is_some_and(|r| !r.is(region_flag::HIDDEN_BY_USER) && r.is(region_flag::HIDDEN))
        {
            region_toggle_hidden(ctx, self.win, self.area, id);
        }
    }

    /// A pointer move in `region_scale_modal`.
    pub fn drag(&mut self, ctx: &mut Context, xy: [i32; 2]) {
        let user = ctx.user;
        let side = self.edge.is_side();
        let Some(area) = ctx.area(self.win, self.area) else { return };
        let Some(r) = area.regionbase.get(self.region) else { return };
        let Some(art) = ctx.types.region(area.spacetype, r.regiontype) else { return };
        let aspect = if r.v2d.flag & view2d::flag::IS_INIT == 0 {
            1.0
        } else if side {
            view2d::aspect_x(&r.v2d)
        } else {
            view2d::aspect_y(&r.v2d)
        };
        let mut delta = if side { xy[0] - self.orig_xy[0] } else { xy[1] - self.orig_xy[1] };
        if matches!(self.edge, AzEdge::LeftToTopright | AzEdge::BottomToTopleft) {
            delta = -delta;
        }
        let delta = (delta as f32 / user.scale_factor) as i32;
        let wanted = self.origval + delta;
        let mut size = clamp(i32::from(wanted as i16), 0, self.maxsize);
        if let Some(snap) = art.snap_size {
            let threshold = (unit(&user) as f32 * 2.0 / aspect) as i32;
            // The snapped size depends on the region as it is now.
            let mut now = r.clone();
            if side {
                now.sizex = size as i16;
            } else {
                now.sizey = size as i16;
            }
            let to = snap(&user, art, &now, size, if side { 0 } else { 1 });
            if (size - to).abs() < threshold && to <= self.maxsize {
                size = to;
            }
        }
        // Pulled in nearly all the way, the region is hidden.
        let collapsed = if !side {
            (wanted as f32) < (unit(&user) / 4) as f32 / aspect
        } else if art.uses_category_tabs() {
            wanted < ((panel_category_min_width(&user) / aspect) * 0.75) as i32
        } else {
            wanted < (unit(&user) as f32 / aspect) as i32
        };
        let hidden = r.is(region_flag::HIDDEN);
        let set = |ctx: &mut Context, size: i32| {
            if let Some(r) = ctx.region_mut(self.win, self.area, self.region) {
                if side {
                    r.sizex = size as i16;
                } else {
                    r.sizey = size as i16;
                }
            }
        };
        set(ctx, size);
        if collapsed {
            set(ctx, self.origval);
            if !hidden {
                self.toggle_hidden(ctx);
            }
        } else if hidden {
            self.toggle_hidden(ctx);
        }
        if ctx.region(self.win, self.area, self.region).is_some_and(|r| r.is(region_flag::NO_USER_RESIZE)) {
            set(ctx, self.origval);
        }
        self.hand_over(ctx, xy, wanted, aspect);
        if let Some(a) = ctx.area_mut(self.win, self.area) {
            a.tag_redraw();
        }
        if let Some(s) = ctx.active_screen_mut(self.win) {
            s.do_refresh = true;
        }
    }

    /// `region_scale_apply_stack`: goes on with the next region of a stack at this one's limit.
    fn hand_over(&mut self, ctx: &Context, xy: [i32; 2], wanted: i32, aspect: f32) {
        let side = self.edge.is_side();
        let Some(a) = ctx.area(self.win, self.area) else { return };
        let Some((n, r)) = a.regionbase.position(self.region).zip(a.regionbase.get(self.region)) else { return };
        let next = a.regionbase.at(n + 1);
        let stacked = |r: &windowmanager::ARegion| r.alignment & align::STACK_ON_PREV != 0;
        if !stacked(r) && next.is_some_and(|n| !stacked(n)) {
            return;
        }
        let Some(art) = ctx.types.region(a.spacetype, r.regiontype) else { return };
        let (pref, step) = if side { (art.prefsizex, unit(&ctx.user)) } else { (art.prefsizey, unit(&ctx.user) / 4) };
        let threshold = (pref as f32 + step as f32 / aspect) as i32;
        let hidden = r.is(region_flag::HIDDEN);
        let target = if wanted > threshold && !hidden && next.is_some_and(stacked) {
            a.regionbase.id_at(n + 1)
        } else if hidden && stacked(r) {
            n.checked_sub(1).and_then(|n| a.regionbase.id_at(n))
        } else {
            None
        };
        if let Some((id, r)) = target.and_then(|id| Some((id, a.regionbase.get(id)?))) {
            self.region = id;
            self.orig_xy = xy;
            self.origval = i32::from(if side { r.sizex } else { r.sizey });
        }
    }

    /// Letting go: a click without a drag (`threshold` pixels) brings a hidden region back, and a
    /// side bar's new width becomes the width of new ones.
    pub fn finish(self, ctx: &mut Context, xy: [i32; 2], threshold: i32) {
        let d = (xy[0] - self.orig_xy[0]).abs() + (xy[1] - self.orig_xy[1]).abs();
        if d <= threshold {
            let flag = ctx.region(self.win, self.area, self.region).map_or(0, |r| r.flag);
            if flag & region_flag::HIDDEN != 0 {
                self.toggle_hidden(ctx);
            } else if flag & region_flag::TOO_SMALL != 0 {
                self.validate_size(ctx);
            }
            if let Some(s) = ctx.active_screen_mut(self.win) {
                s.do_refresh = true;
            }
        }
        let user = ctx.user;
        let Some(a) = ctx.area(self.win, self.area) else { return };
        let Some(r) = a.regionbase.get(self.region) else { return };
        let aspect = if r.v2d.flag & view2d::flag::IS_INIT != 0 { view2d::aspect_x(&r.v2d) } else { 1.0 };
        let width = f32::from(r.sizex) * aspect;
        let (spacetype, regiontype) = (a.spacetype, r.regiontype);
        if width > panel_category_min_width(&user)
            && let Some(art) = ctx.types.region_mut(spacetype, regiontype)
        {
            art.prefsizex = width as i32;
        }
    }
}

/// `quadview_size_modal`: the middle of a quad view follows the pointer; with `snap` in twelfths.
pub fn quadview_resize(ctx: &mut Context, win: WindowId, area: AreaRef, xy: [i32; 2], snap: bool) {
    let Some(a) = ctx.area_mut(win, area) else { return };
    let mut bounds: Option<rcti> = None;
    for r in a.regionbase.iter().filter(|r| r.alignment == align::QSPLIT) {
        match &mut bounds {
            Some(b) => rct::union(b, &r.winrct),
            None => bounds = Some(r.winrct),
        }
    }
    let Some(b) = bounds else { return };
    let part = |at: i32, min: i32, size: i32, lo: f32, hi: f32| {
        let f = (at - min) as f32 / (size + 1) as f32;
        let f = if snap { (f * 12.0).round() / 12.0 } else { f };
        f.clamp(lo, hi)
    };
    a.quadview_ratio = [part(xy[0], b.xmin, rct::size_x(&b), 0.1, 0.9), part(xy[1], b.ymin, rct::size_y(&b), 0.2, 0.8)];
    a.tag_redraw();
    if let Some(s) = ctx.active_screen_mut(win) {
        s.do_refresh = true;
    }
}
