// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/screen/screen_edit.cc, workspace_edit.cc and
// workspace_layout_edit.cc, and the space switching part of area.cc (v5.3.1).

//! Changing a screen's layout: splitting, joining and closing areas, swapping their editors,
//! showing one area alone, changing workspaces, and working everything out again afterwards
//! ([`screen_refresh`]).

use super::area::{self, AreaEnv, ScreenInfo, area_corners, header_size};
use super::geometry::{self, Axis, find_area_split_point, join_tolerance_x, join_tolerance_y, vertices_scale};
use windowmanager::context::{Context, LayoutId, Window, WindowId, WorkSpaceLayout, WorkspaceId};
use windowmanager::rct::rcti;
use windowmanager::screen::{
    ARegion, AreaId, AreaRef, GlobalAlign, GlobalArea, RegionData, RegionId, ScrArea, ScrEdge, ScrVert, Screen,
    ScreenId, ScreenState, VertId, align, area_flag, region_flag, region_type as rgn, screen_flag,
};
use windowmanager::space::{SpaceData, SpaceLink, link_flag, space_type};
use windowmanager::userdef::UserDef;

/// `eScreenDir`: where an area lies from another.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dir {
    West,
    North,
    East,
    South,
}

impl Dir {
    /// `SCREEN_DIR_IS_VERTICAL`.
    fn is_vertical(self) -> bool {
        matches!(self, Dir::North | Dir::South)
    }
}

fn vert(screen: &mut Screen, x: i32, y: i32) -> VertId {
    screen.map.verts.push(ScrVert { x: x as i16, y: y as i16, flag: 0, editflag: 0 })
}

fn edge(screen: &mut Screen, v1: VertId, v2: VertId) {
    screen.map.edges.push(ScrEdge { v1, v2 });
}

// Splitting and joining.

/// `area_split`: cuts an area in two at `fac` along `axis`. The new area, with the same editor,
/// is the right or upper one when `fac` is over a half, else the left or lower one.
pub fn area_split(u: &UserDef, win: &Window, screen: &mut Screen, id: AreaId, axis: Axis, fac: f32) -> Option<AreaId> {
    let area = screen.map.areas.get(id)?;
    let split = find_area_split_point(u, &screen.map, area, &win.rect(), axis, fac)?;
    let (v1, v2, v3, v4, spacetype) = (area.v1, area.v2, area.v3, area.v4, area.spacetype);
    let after = fac > 0.5;
    let new = match axis {
        Axis::Horizontal => {
            let (left, right) = (screen.map.vec(v1)[0], screen.map.vec(v4)[0]);
            let (sv1, sv2) = (vert(screen, left, split), vert(screen, right, split));
            for (a, b) in [(v1, sv1), (sv1, v2), (v3, sv2), (sv2, v4), (sv1, sv2)] {
                edge(screen, a, b);
            }
            let old = screen.map.areas.get_mut(id)?;
            if after {
                (old.v2, old.v3) = (sv1, sv2);
                ScrArea::new(sv1, v2, v3, sv2, spacetype)
            } else {
                (old.v1, old.v4) = (sv1, sv2);
                ScrArea::new(v1, sv1, sv2, v4, spacetype)
            }
        }
        Axis::Vertical => {
            let (bottom, top) = (screen.map.vec(v1)[1], screen.map.vec(v2)[1]);
            let (sv1, sv2) = (vert(screen, split, bottom), vert(screen, split, top));
            for (a, b) in [(v1, sv1), (sv1, v4), (v2, sv2), (sv2, v3), (sv1, sv2)] {
                edge(screen, a, b);
            }
            let old = screen.map.areas.get_mut(id)?;
            if after {
                (old.v3, old.v4) = (sv2, sv1);
                ScrArea::new(sv1, sv2, v3, v4, spacetype)
            } else {
                (old.v1, old.v2) = (sv1, sv2);
                ScrArea::new(v1, v2, sv2, sv1, spacetype)
            }
        }
    };
    let mut new = new;
    new.copy_from(screen.map.areas.get(id)?);
    let new = screen.map.areas.push(new);
    screen.map.remove_double_edges();
    screen.map.remove_unused_edges();
    Some(new)
}

/// An area's sides: left, right, bottom, top.
fn sides(screen: &Screen, id: AreaId) -> Option<[i32; 4]> {
    let a = screen.map.areas.get(id)?;
    let (v1, v3) = (screen.map.vec(a.v1), screen.map.vec(a.v3));
    Some([v1[0], v3[0], v1[1], v3[1]])
}

/// `area_getorientation`: where `b` lies from `a`, when they share enough of an edge.
#[must_use]
pub fn area_orientation(u: &UserDef, screen: &Screen, a: AreaId, b: AreaId) -> Option<Dir> {
    if a == b {
        return None;
    }
    let [left_a, right_a, bottom_a, top_a] = sides(screen, a)?;
    let [left_b, right_b, bottom_b, top_b] = sides(screen, b)?;
    let overlapx = right_a.min(right_b) - left_a.max(left_b);
    let overlapy = top_a.min(top_b) - bottom_a.max(bottom_b);
    let minx = (join_tolerance_x(u) as i32).min(right_a - left_a).min(right_b - left_b);
    let miny = (join_tolerance_y(u) as i32).min(top_a - bottom_a).min(top_b - bottom_b);
    if top_a == bottom_b && overlapx >= minx {
        Some(Dir::North)
    } else if bottom_a == top_b && overlapx >= minx {
        Some(Dir::South)
    } else if left_a == right_b && overlapy >= miny {
        Some(Dir::West)
    } else if right_a == left_b && overlapy >= miny {
        Some(Dir::East)
    } else {
        None
    }
}

/// `area_getoffsets`: how much the two areas' ends are off along the edge they share.
fn area_offsets(screen: &Screen, a: AreaId, b: AreaId, dir: Dir) -> Option<(i32, i32)> {
    let [left_a, right_a, bottom_a, top_a] = sides(screen, a)?;
    let [left_b, right_b, bottom_b, top_b] = sides(screen, b)?;
    Some(match dir {
        Dir::West | Dir::East => (top_b - top_a, bottom_b - bottom_a),
        Dir::North | Dir::South => (left_a - left_b, right_a - right_b),
    })
}

/// `screen_areas_can_align`: the two areas' ends are near enough to be put in line, and no
/// narrow area is in the way.
fn areas_can_align(u: &UserDef, screen: &Screen, a: AreaId, b: AreaId, dir: Dir) -> bool {
    let Some((offset1, offset2)) = area_offsets(screen, a, b, dir) else { return false };
    let tolerance = (if dir.is_vertical() { join_tolerance_x(u) } else { join_tolerance_y(u) }) as i32;
    if offset1.abs() >= tolerance || offset2.abs() >= tolerance {
        return false;
    }
    let (Some(sa), Some(sb)) = (sides(screen, a), sides(screen, b)) else { return false };
    // The ends along the shared edge: sideways for areas above each other, else up and down.
    let ends = |[left, right, bottom, top]: [i32; 4]| if dir.is_vertical() { (left, right) } else { (bottom, top) };
    let ((a_lo, a_hi), (b_lo, b_hi)) = (ends(sa), ends(sb));
    let (lo, hi) = (a_lo.min(b_lo), a_hi.max(b_hi));
    !screen.map.areas.iter_ids().any(|(id, _)| {
        id != a
            && id != b
            && sides(screen, id).map(ends).is_some_and(|(l, h)| h - l < tolerance && (l == lo || h == hi))
    })
}

/// `screen_areas_align`: moves the edges of two areas so they line up.
fn areas_align(u: &UserDef, win: &mut Window, screen: &mut Screen, a: AreaId, b: AreaId, dir: Dir) -> bool {
    if !areas_can_align(u, screen, a, b, dir) {
        return false;
    }
    let vertical = dir.is_vertical();
    // `screen_verts_halign` and `screen_verts_valign`.
    let mut shift = |screen: &mut Screen, from: i32, to: i32| {
        for v in win.global_areas.verts.iter_mut().chain(screen.map.verts.iter_mut()) {
            let c = if vertical { &mut v.x } else { &mut v.y };
            if i32::from(*c) == from {
                *c = to as i16;
            }
        }
    };
    // The sides of an area that move: left and right, or top and bottom.
    let pair = |screen: &Screen, id: AreaId| {
        sides(screen, id).map_or((0, 0), |[l, r, bottom, top]| if vertical { (l, r) } else { (top, bottom) })
    };
    let ((a1, a2), (b1, b2)) = (pair(screen, a), pair(screen, b));
    let (to1, to2) = ((a1 + b1) / 2, (a2 + b2) / 2);
    // Read again before each move, as the one before may have moved the vertex.
    for id in [a, b] {
        let from = pair(screen, id).0;
        shift(screen, from, to1);
        let from = pair(screen, id).1;
        shift(screen, from, to2);
    }
    true
}

/// `screen_area_join_aligned`: `a` takes the place of `b` too, when their ends can be lined up.
fn join_aligned(u: &UserDef, win: &mut Window, screen: &mut Screen, a: AreaId, b: AreaId) -> bool {
    let Some(dir) = area_orientation(u, screen, a, b) else { return false };
    if !areas_align(u, win, screen, a, b, dir) {
        return false;
    }
    let Some([b1, b2, b3, b4]) = screen.map.areas.get(b).map(|b| [b.v1, b.v2, b.v3, b.v4]) else { return false };
    let Some(area) = screen.map.areas.get_mut(a) else { return false };
    match dir {
        Dir::West => (area.v1, area.v2) = (b1, b2),
        Dir::North => (area.v2, area.v3) = (b2, b3),
        Dir::East => (area.v3, area.v4) = (b3, b4),
        Dir::South => (area.v1, area.v4) = (b1, b4),
    }
    let (v1, v2, v3, v4) = (area.v1, area.v2, area.v3, area.v4);
    if dir.is_vertical() {
        edge(screen, v1, v2);
        edge(screen, v3, v4);
    } else {
        edge(screen, v2, v3);
        edge(screen, v1, v4);
    }
    screen_delarea(screen, b);
    screen.map.remove_double_verts();
    true
}

/// `screen_delarea`.
fn screen_delarea(screen: &mut Screen, id: AreaId) {
    if screen.active_region.is_some_and(|(a, _)| a == AreaRef::Screen(id)) {
        screen.active_region = None;
    }
    screen.map.areas.remove(id);
}

/// `screen_area_trim`: cuts `size` off one end of an area into an area of its own. `area` ends
/// up as the part that stays.
fn area_trim(
    u: &UserDef,
    win: &Window,
    screen: &mut Screen,
    area: &mut Option<AreaId>,
    size: i32,
    dir: Dir,
    reverse: bool,
) -> Option<AreaId> {
    let vertical = dir.is_vertical();
    let tolerance = if vertical { join_tolerance_x(u) } else { join_tolerance_y(u) };
    if (size.abs() as f32) < tolerance {
        return None;
    }
    let id = (*area)?;
    let [left, right, bottom, top] = sides(screen, id)?;
    let mut fac = size.abs() as f32 / (if vertical { right - left } else { top - bottom }) as f32;
    if reverse == vertical {
        fac = 1.0 - fac;
    }
    let axis = if vertical { Axis::Vertical } else { Axis::Horizontal };
    let new = area_split(u, win, screen, id, axis, fac);
    // The split makes the smaller part the new one, which may be the part to keep.
    if ((fac > 0.5) == vertical) != reverse { std::mem::replace(area, new) } else { new }
}

/// `screen_area_join_ex`: joins two neighbours. What sticks out of the shared edge is cut off;
/// the pieces of `a`, or all with `close_all_remainders`, go to their neighbours.
fn area_join_ex(
    u: &UserDef,
    win: &mut Window,
    screen: &mut Screen,
    a: AreaId,
    b: AreaId,
    close_all_remainders: bool,
) -> bool {
    let Some(dir) = area_orientation(u, screen, a, b) else { return false };
    let Some((offset1, offset2)) = area_offsets(screen, a, b, dir) else { return false };
    let (mut sa1, mut sa2) = (Some(a), Some(b));
    let side1 = area_trim(u, win, screen, if offset1 > 0 { &mut sa2 } else { &mut sa1 }, offset1, dir, false);
    let side2 = area_trim(u, win, screen, if offset2 > 0 { &mut sa1 } else { &mut sa2 }, offset2, dir, true);
    if let (Some(a), Some(b)) = (sa1, sa2) {
        join_aligned(u, win, screen, a, b);
    }
    if close_all_remainders || offset1 < 0 || offset2 > 0 {
        for side in [side1, side2].into_iter().flatten() {
            area_close_ex(u, win, screen, side, sa1);
        }
    } else {
        for side in [side1, side2].into_iter().flatten() {
            if let Some(area) = screen.map.areas.get_mut(side) {
                area.tag_redraw();
            }
        }
    }
    // The area under the pointer may be another one now.
    screen.active_region = None;
    true
}

/// `screen_area_join`: `a` takes the place of its neighbour `b`.
pub fn area_join(u: &UserDef, win: &mut Window, screen: &mut Screen, a: AreaId, b: AreaId) -> bool {
    area_join_ex(u, win, screen, a, b, false)
}

/// `screen_area_close`: the neighbour that shares an edge best takes the area's place.
pub fn area_close(u: &UserDef, win: &mut Window, screen: &mut Screen, id: AreaId) -> bool {
    area_close_ex(u, win, screen, id, None)
}

fn area_close_ex(u: &UserDef, win: &mut Window, screen: &mut Screen, id: AreaId, not: Option<AreaId>) -> bool {
    let Some([left, right, bottom, top]) = sides(screen, id) else { return false };
    let mut best = None;
    let mut best_alignment = 0.0;
    for other in screen.map.areas.ids() {
        if other == id || Some(other) == not {
            continue;
        }
        let Some(dir) = area_orientation(u, screen, id, other) else { continue };
        let Some([l, r, b, t]) = sides(screen, other) else { continue };
        let (own, theirs) = if dir.is_vertical() { (right - left, r - l) } else { (top - bottom, t - b) };
        let alignment = own.min(theirs) as f32 / own.max(theirs) as f32;
        if alignment > best_alignment {
            best_alignment = alignment;
            best = Some(other);
        }
    }
    best.is_some_and(|b| area_join_ex(u, win, screen, b, id, true))
}

/// The cleaning up after joining by an operator (`area_join_exit`).
pub fn join_cleanup(screen: &mut Screen) {
    screen.map.remove_double_edges();
    screen.map.remove_unused_edges();
    screen.map.remove_unused_verts();
}

// Working the layout out again.

fn screen_info(u: &UserDef, win: &Window, screen: &Screen) -> ScreenInfo {
    ScreenInfo {
        state: screen.state,
        temp: screen.temp,
        single: screen.map.areas.is_single(),
        window_rect: win.screen_rect(u),
    }
}

/// `ED_area_init` for an area of a window.
pub fn init_area(ctx: &mut Context, win: WindowId, area: AreaRef) {
    let Some(screen_id) = ctx.active_screen_id(win) else { return };
    let (object_mode, has_sequencer_scene) = {
        let poll = ctx.poll_context(win);
        (poll.object_mode, poll.has_sequencer_scene)
    };
    let Context { user, theme, types, windows, screens, .. } = ctx;
    let (Some(win), Some(screen)) = (windows.get_mut(win), screens.get_mut(screen_id)) else { return };
    let info = screen_info(user, win, screen);
    let (map, id) = match area {
        AreaRef::Global(id) => (&mut win.global_areas, id),
        AreaRef::Screen(id) => (&mut screen.map, id),
    };
    let Some(corners) = map.areas.get(id).map(|a| area_corners(map, a)) else { return };
    let Some(area) = map.areas.get_mut(id) else { return };
    let poll = windowmanager::context::PollContext { user, has_sequencer_scene, object_mode };
    let mut env = AreaEnv { user, theme, types, poll, screen: info };
    area::area_init(&mut env, area, corners);
}

/// `ED_area_and_region_types_init`: an area whose editor is not known becomes a 3D view.
fn area_types_init(ctx: &mut Context, win: WindowId, area: AreaRef) {
    let frames = ctx.windows.get(win).map(|w| w.scene.frames).unwrap_or_default();
    let known = ctx.area(win, area).is_none_or(|a| ctx.types.space(a.spacetype).is_some());
    if known {
        return;
    }
    let create = ctx.types.space(space_type::VIEW3D).map(|t| t.create);
    let user = ctx.user;
    let Some(a) = ctx.area_mut(win, area) else { return };
    a.spacetype = space_type::VIEW3D;
    let stored = a.spacedata.iter_ids().find(|(_, s)| s.spacetype == space_type::VIEW3D).map(|(id, _)| id);
    if let Some(id) = stored {
        if a.spacedata.first_id() != Some(id) {
            let regions = a.spacedata.get_mut(id).map(|s| std::mem::take(&mut s.regionbase)).unwrap_or_default();
            let old = std::mem::replace(&mut a.regionbase, regions);
            if let Some(first) = a.spacedata.first_mut() {
                first.regionbase = old;
            }
            a.spacedata.move_to_front(id);
        }
    } else if let Some(create) = create {
        let link = create(&user, a, frames);
        add_space(a, link);
    }
}

/// `screen_area_spacelink_add`: a new editor in front, its regions the area's.
fn add_space(area: &mut ScrArea, mut link: SpaceLink) {
    area.regionbase = std::mem::take(&mut link.regionbase);
    area.spacedata.push_front(link);
}

/// `screen_global_area_refresh`: makes sure one of the window's bars is there and where it
/// belongs.
fn global_area_refresh(
    ctx: &mut Context,
    win: WindowId,
    spacetype: i8,
    align: GlobalAlign,
    rect: rcti,
    height: i16,
    limits: (i16, i16),
) {
    if ctx.active_screen(win).is_none_or(|s| s.state == ScreenState::Full) {
        return;
    }
    let create = ctx.types.space(spacetype).map(|t| t.create);
    let user = ctx.user;
    let Some((w, screen)) = ctx.window_and_screen(win) else { return };
    let frames = w.scene.frames;
    let map = &mut w.global_areas;
    let corners = [(rect.xmin, rect.ymin), (rect.xmin, rect.ymax), (rect.xmax, rect.ymax), (rect.xmax, rect.ymin)];
    let found = map.areas.iter_ids().find(|(_, a)| a.spacetype == spacetype).map(|(id, _)| id);
    let id = if let Some(id) = found {
        if let Some([v1, v2, v3, v4]) = map.areas.get(id).map(|a| [a.v1, a.v2, a.v3, a.v4]) {
            for (v, (x, y)) in [v1, v2, v3, v4].into_iter().zip(corners) {
                if let Some(v) = map.verts.get_mut(v) {
                    (v.x, v.y) = (x as i16, y as i16);
                }
            }
        }
        id
    } else {
        let [v1, v2, v3, v4] =
            corners.map(|(x, y)| map.verts.push(ScrVert { x: x as i16, y: y as i16, flag: 0, editflag: 0 }));
        for (v1, v2) in [(v1, v2), (v2, v3), (v3, v4), (v4, v1)] {
            map.edges.push(ScrEdge { v1, v2 });
        }
        let mut area = ScrArea::new(v1, v2, v3, v4, spacetype);
        if let Some(create) = create {
            let link = create(&user, &area, frames);
            add_space(&mut area, link);
        }
        area.global =
            Some(GlobalArea { cur_fixed_height: 0, size_min: limits.0, size_max: limits.1, align, hidden: false });
        map.areas.push(area)
    };
    if let Some(g) = map.areas.get_mut(id).and_then(|a| a.global.as_mut())
        && g.cur_fixed_height != height
    {
        g.cur_fixed_height = height;
        screen.do_refresh = true;
    }
}

/// `ED_screen_global_areas_refresh`: the top bar and the status bar of a main window.
pub fn global_areas_refresh(ctx: &mut Context, win: WindowId) {
    if !ctx.is_main_top_level(win) {
        if let Some((w, s)) = ctx.window_and_screen(win)
            && !w.global_areas.areas.is_empty()
        {
            w.global_areas = Default::default();
            s.do_refresh = true;
        }
        return;
    }
    let Some(window) = ctx.windows.get(win).map(Window::rect) else { return };
    // `screen_global_header_size`.
    let size = (header_size(&ctx.user) as f32 / ctx.user.scale_factor).ceil() as i32;
    let top = rcti { xmax: window.xmax - 1, ymin: (window.ymax - 1) - size, ymax: window.ymax - 1, ..window };
    let h = size as i16;
    global_area_refresh(ctx, win, space_type::TOPBAR, GlobalAlign::Top, top, h, (h, h));

    let max = (0.85 * size as f32) as i16;
    let collapsed = ctx.active_screen(win).is_some_and(|s| s.flag & screen_flag::COLLAPSE_STATUSBAR != 0);
    let height = if collapsed { 1 } else { max };
    let bottom = rcti { xmax: window.xmax - 1, ymax: window.ymin + i32::from(max), ..window };
    global_area_refresh(ctx, win, space_type::STATUSBAR, GlobalAlign::Bottom, bottom, height, (1, max));
}

/// `ED_screen_global_areas_sync`: remembers in the screen whether the status bar is collapsed.
pub fn global_areas_sync(win: &Window, screen: &mut Screen) {
    screen.flag &= !screen_flag::COLLAPSE_STATUSBAR;
    for a in win.global_areas.areas.iter() {
        if a.spacetype == space_type::STATUSBAR && a.global.is_some_and(|g| g.cur_fixed_height == g.size_min) {
            screen.flag |= screen_flag::COLLAPSE_STATUSBAR;
        }
    }
}

/// `ED_screen_refresh`: fits the window's screen to the window and lays out every area.
pub fn screen_refresh(ctx: &mut Context, win: WindowId) {
    for area in ctx.area_refs(win) {
        area_types_init(ctx, win, area);
    }
    global_areas_refresh(ctx, win);
    let Some(screen_id) = ctx.active_screen_id(win) else { return };
    let Context { user, windows, screens, .. } = ctx;
    if let (Some(w), Some(s)) = (windows.get_mut(win), screens.get_mut(screen_id)) {
        vertices_scale(user, w, s);
    }
    for area in ctx.area_refs(win) {
        area_types_init(ctx, win, area);
        init_area(ctx, win, area);
    }
    let winid = ctx.windows.get(win).map_or(0, |w| w.winid);
    if let Some(s) = ctx.active_screen_mut(win) {
        s.do_refresh = false;
        s.do_draw = true;
        s.winid = winid;
    }
}

/// `ED_screen_ensure_updated`: as [`screen_refresh`], when something asked for it.
pub fn screen_ensure_updated(ctx: &mut Context, win: WindowId) -> bool {
    let wanted = ctx.active_screen(win).is_some_and(|s| s.do_refresh);
    if wanted {
        screen_refresh(ctx, win);
    }
    wanted
}

/// `ED_area_update_region_sizes`: lays the regions out again after one changed its size.
pub fn area_update_region_sizes(ctx: &mut Context, win: WindowId, area: AreaRef) -> bool {
    let wanted = ctx.area(win, area).is_some_and(|a| a.flag & area_flag::REGION_SIZE_UPDATE != 0);
    if wanted {
        init_area(ctx, win, area);
    }
    wanted
}

// Changing screens and workspaces.

/// `BKE_workspace_layout_find`.
fn layout_of_screen(ctx: &Context, ws: WorkspaceId, screen: ScreenId) -> Option<LayoutId> {
    ctx.workspaces.get(ws)?.layouts.iter_ids().find(|(_, l)| l.screen == screen).map(|(id, _)| id)
}

/// `ED_workspace_screen_change_ensure_unused_layout`: a layout no other window shows, with a copy
/// of the screen `fallback` when there is none.
fn ensure_unused_layout(
    ctx: &mut Context,
    win: WindowId,
    ws: WorkspaceId,
    wanted: LayoutId,
    fallback: ScreenId,
) -> Option<LayoutId> {
    let winid = ctx.windows.get(win)?.winid;
    let mut screen = ctx.workspaces.get(ws)?.layouts.get(wanted)?.screen;
    // The screen that shows one of its areas alone stands in for it.
    let alone = ctx.screens.iter_ids().find(|(id, s)| {
        *id != screen && s.state != ScreenState::Normal && s.map.areas.first().is_some_and(|a| a.full == Some(screen))
    });
    if let Some((id, _)) = alone {
        screen = id;
    }
    let used_elsewhere = |s: ScreenId| ctx.screens.get(s).is_some_and(|s| s.winid != 0 && s.winid != winid);
    if !used_elsewhere(screen) {
        return layout_of_screen(ctx, ws, screen).or(Some(wanted));
    }
    let free = ctx.workspaces.get(ws)?.layouts.iter_ids().find(|(_, l)| {
        ctx.screens.get(l.screen).is_some_and(|s| s.winid == 0 && !s.temp && s.state == ScreenState::Normal)
    });
    if let Some((id, _)) = free {
        return Some(id);
    }
    let copy = Screen { winid: 0, active_region: None, ..ctx.screens.get(fallback)?.clone() };
    let name = copy.name.clone();
    let screen = ctx.screens.push(copy);
    Some(ctx.workspaces.get_mut(ws)?.layouts.push(WorkSpaceLayout { name, screen }))
}

/// `ED_screen_exit`: the screen is shown by no window any more.
fn screen_exit(ctx: &mut Context, screen: ScreenId) {
    if let Some(s) = ctx.screens.get_mut(screen) {
        s.winid = 0;
        s.active_region = None;
        for r in s.map.areas.iter_mut().flat_map(|a| a.regionbase.iter_mut()) {
            r.runtime.visible = false;
        }
    }
    ctx.area = None;
    ctx.region = None;
}

/// Shows a layout of a workspace in a window (`WM_window_set_active_screen` and
/// `screen_change_update`).
fn activate_layout(ctx: &mut Context, win: WindowId, ws: WorkspaceId, layout: LayoutId) {
    if let Some(w) = ctx.workspaces.get_mut(ws) {
        w.set_layout_for(win, layout);
    }
    if let Some(w) = ctx.windows.get_mut(win) {
        w.workspace = Some(ws);
        w.layout = Some(layout);
    }
    screen_refresh(ctx, win);
    // Nothing of it was drawn while it was not shown.
    for area in ctx.area_refs(win) {
        if let Some(a) = ctx.area_mut(win, area) {
            a.tag_redraw();
        }
    }
}

/// `ED_screen_change`: shows another screen of the window's workspace.
pub fn screen_change(ctx: &mut Context, win: WindowId, screen: ScreenId) -> bool {
    let Some(ws) = ctx.windows.get(win).and_then(|w| w.workspace) else { return false };
    let Some(layout) = layout_of_screen(ctx, ws, screen) else { return false };
    let Some(new) = ensure_unused_layout(ctx, win, ws, layout, screen) else { return false };
    let old = ctx.active_screen_id(win);
    let new_screen = ctx.workspaces.get(ws).and_then(|w| w.layouts.get(new)).map(|l| l.screen);
    if new_screen == old {
        return false;
    }
    if let Some(old) = old {
        screen_exit(ctx, old);
    }
    activate_layout(ctx, win, ws, new);
    true
}

/// `ED_workspace_change`: shows another workspace in a window, with the screen it had there.
pub fn workspace_change(ctx: &mut Context, win: WindowId, ws: WorkspaceId) -> bool {
    let Some(old) = ctx.active_screen_id(win) else { return false };
    if ctx.windows.get(win).is_some_and(|w| w.workspace == Some(ws)) {
        return false;
    }
    let wanted = ctx.workspaces.get(ws).and_then(|w| w.layout_for(win).or_else(|| w.layouts.first_id()));
    let Some(layout) = wanted.and_then(|l| ensure_unused_layout(ctx, win, ws, l, old)) else { return false };
    screen_exit(ctx, old);
    activate_layout(ctx, win, ws, layout);
    true
}

// Switching editors.

/// `RegionTypeAlignInfo`: the sides the headers are on, by the kind of header, and whether they
/// are hidden. A header that does not exist counts as hidden.
#[derive(Clone, Copy)]
struct HeaderSides {
    header: Option<i16>,
    tool_header: Option<i16>,
    footer: Option<i16>,
    header_hidden: bool,
    tool_header_hidden: bool,
}

impl HeaderSides {
    /// `region_align_info_from_area`.
    fn of(area: &ScrArea) -> HeaderSides {
        let find = |t: i16| {
            area.regionbase
                .iter()
                .rev()
                .find(|r| r.regiontype == t && !r.is(region_flag::POLL_FAILED))
                .map(|r| (r.side(), r.is(region_flag::HIDDEN)))
        };
        let (header, tool_header) = (find(rgn::HEADER), find(rgn::TOOL_HEADER));
        HeaderSides {
            header: header.map(|h| h.0),
            tool_header: tool_header.map(|h| h.0),
            footer: find(rgn::FOOTER).map(|h| h.0),
            header_hidden: header.is_none_or(|h| h.1),
            tool_header_hidden: tool_header.is_none_or(|h| h.1),
        }
    }

    /// `region_alignment_from_header_and_tool_header_state`: the side of the header with the
    /// editor selector.
    fn primary(&self) -> Option<i16> {
        match self.tool_header {
            Some(side) if !self.tool_header_hidden || self.header_hidden => Some(side),
            _ => self.header,
        }
    }
}

/// `region_align_info_to_area`: puts the new editor's headers so that the editor selector stays
/// under the pointer.
fn sync_header_sides(area: &mut ScrArea, src: HeaderSides) {
    let dst = HeaderSides::of(area);
    if dst.header.is_none() && dst.tool_header.is_none() {
        return;
    }
    let Some(primary) = src.primary() else { return };
    let opposite = |side: i16| if side == align::BOTTOM { align::TOP } else { align::BOTTOM };
    let (mut header, mut tool_header) = (None, None);
    if src.header.is_some() == dst.header.is_some()
        && src.tool_header.is_some() == dst.tool_header.is_some()
        && src.tool_header_hidden == dst.tool_header_hidden
    {
        header = src.header;
        tool_header = src.tool_header;
    } else if Some(primary) != dst.primary() {
        match (dst.header, dst.tool_header) {
            (Some(h), Some(t)) => {
                tool_header = Some(primary);
                header = Some(if h == t { primary } else { opposite(primary) });
            }
            (h, t) => {
                header = h.map(|_| primary);
                tool_header = t.map(|_| primary);
            }
        }
    }
    let footer = dst.footer.map(|f| if dst.header == Some(f) { primary } else { opposite(primary) });
    for (regiontype, side) in [(rgn::HEADER, header), (rgn::TOOL_HEADER, tool_header), (rgn::FOOTER, footer)] {
        let Some(side) = side else { continue };
        if let Some(r) = area.regionbase.iter_mut().rev().find(|r| r.regiontype == regiontype) {
            r.alignment = align::side(side) | align::flags(r.alignment);
        }
    }
}

/// `ED_area_newspace`: shows another kind of editor in an area, the one it showed before when
/// there is one.
pub fn area_newspace(ctx: &mut Context, win: WindowId, area: AreaRef, spacetype: i8) {
    let Some(create) = ctx.types.space(spacetype).map(|t| t.create) else { return };
    let user = ctx.user;
    let frames = ctx.windows.get(win).map(|w| w.scene.frames).unwrap_or_default();
    let Some(a) = ctx.area_mut(win, area) else { return };
    if a.spacetype != spacetype {
        // Not from an editor that is only open for a moment, nor from a new area.
        let sides = a
            .spacedata
            .first()
            .is_some_and(|s| s.link_flag & link_flag::TYPE_TEMPORARY == 0)
            .then(|| HeaderSides::of(a));
        a.spacetype = spacetype;
        let old = a.spacedata.first_id();
        let mut stored = a.spacedata.iter_ids().find(|(_, s)| s.spacetype == spacetype).map(|(id, _)| id);
        if let Some(id) = stored
            && a.spacedata.get(id).is_some_and(|s| s.regionbase.is_empty())
        {
            a.spacedata.remove(id);
            stored = None;
        }
        let link = match stored {
            Some(id) => {
                a.spacedata.move_to_front(id);
                None
            }
            None => Some(create(&user, a, frames)),
        };
        if let Some(link) = link {
            a.spacedata.push_front(link);
        }
        let new = a.spacedata.first_mut().map(|s| {
            s.link_flag &= !link_flag::TYPE_WAS_ACTIVE;
            std::mem::take(&mut s.regionbase)
        });
        let regions = std::mem::replace(&mut a.regionbase, new.unwrap_or_default());
        if let Some(old) = old.and_then(|id| a.spacedata.get_mut(id)) {
            old.regionbase = regions;
        }
        if let Some(sides) = sides {
            sync_header_sides(a, sides);
        }
        init_area(ctx, win, area);
        if let Some(a) = ctx.area_mut(win, area) {
            a.do_refresh = true;
        }
    }
    if let Some(a) = ctx.area_mut(win, area) {
        a.tag_redraw();
    }
}

/// `ED_area_prevspace`: goes back to the editor before this one.
pub fn area_prevspace(ctx: &mut Context, win: WindowId, area: AreaRef) -> bool {
    let Some(a) = ctx.area(win, area) else { return false };
    // `area_get_prevspace`: one open for a moment, else the one marked as last active, else the next.
    let rest = || a.spacedata.iter_ids().skip(1);
    let marked = |flag: i8| rest().find(|(_, s)| s.link_flag & flag != 0);
    let prev =
        marked(link_flag::TYPE_TEMPORARY).or_else(|| marked(link_flag::TYPE_WAS_ACTIVE)).or_else(|| rest().next());
    let (Some(current), Some(spacetype)) = (a.spacedata.first_id(), prev.map(|(_, s)| s.spacetype)) else {
        return false;
    };
    area_newspace(ctx, win, area, spacetype);
    if let Some(a) = ctx.area_mut(win, area) {
        if let Some(s) = a.spacedata.get_mut(current) {
            s.link_flag &= !link_flag::TYPE_TEMPORARY;
        }
        a.flag &= !area_flag::STACKED_FULLSCREEN;
        a.tag_redraw();
    }
    true
}

/// `ED_area_swapspace`: two areas of a window trade their editors.
pub fn area_swapspace(ctx: &mut Context, win: WindowId, a: AreaRef, b: AreaRef) {
    let (Some(area_a), Some(area_b)) = (ctx.area(win, a).cloned(), ctx.area(win, b).cloned()) else { return };
    for (to, from) in [(a, &area_b), (b, &area_a)] {
        if let Some(area) = ctx.area_mut(win, to) {
            area.copy_from(from);
        }
    }
    for area in [a, b] {
        init_area(ctx, win, area);
    }
    for s in ctx.screens.iter_mut() {
        s.active_region = None;
    }
    for area in [a, b] {
        if let Some(area) = ctx.area_mut(win, area) {
            area.tag_redraw();
            area.do_refresh = true;
        }
    }
}

// One area alone.

/// `eScreen_Fullscreen_Flag`.
mod restore {
    pub const GIZMO_NAVIGATE: i16 = 1 << 0;
    pub const TEXT: i16 = 1 << 1;
    pub const STATS: i16 = 1 << 2;
}

/// `V3D_GIZMO_HIDE_NAVIGATE` and its like in the other editors.
const GIZMO_HIDE_NAVIGATE: i8 = 1 << 1;
/// `V3D_OVERLAY_HIDE_TEXT`.
const OVERLAY_HIDE_TEXT: i32 = 1 << 5;
/// `V3D_OVERLAY_STATS`.
const OVERLAY_STATS: i32 = 1 << 11;

/// The regions full screen hides.
fn hidden_in_full(regiontype: i16) -> bool {
    matches!(
        regiontype,
        rgn::UI
            | rgn::HEADER
            | rgn::TOOL_HEADER
            | rgn::FOOTER
            | rgn::TOOLS
            | rgn::NAV_BAR
            | rgn::EXECUTE
            | rgn::ASSET_SHELF
    )
}

/// Hides what an editor draws over its contents; says what to show again later.
fn hide_overlays(area: &mut ScrArea) -> i16 {
    let gizmo = |flag: &mut i8| {
        if *flag & GIZMO_HIDE_NAVIGATE == 0 {
            *flag |= GIZMO_HIDE_NAVIGATE;
            restore::GIZMO_NAVIGATE
        } else {
            0
        }
    };
    match area.spacedata.first_mut().map(|s| &mut s.data) {
        Some(SpaceData::View3D(v)) => {
            let mut flag = gizmo(&mut v.gizmo_flag);
            if v.overlay.flag & OVERLAY_HIDE_TEXT == 0 {
                flag |= restore::TEXT;
                v.overlay.flag |= OVERLAY_HIDE_TEXT;
            }
            if v.overlay.flag & OVERLAY_STATS != 0 {
                flag |= restore::STATS;
                v.overlay.flag &= !OVERLAY_STATS;
            }
            flag
        }
        Some(SpaceData::Clip(s)) => gizmo(&mut s.gizmo_flag),
        Some(SpaceData::Seq(s)) => gizmo(&mut s.gizmo_flag),
        Some(SpaceData::Image(s)) => gizmo(&mut s.gizmo_flag),
        _ => 0,
    }
}

/// Puts back what [`hide_overlays`] hid.
fn show_overlays(area: &mut ScrArea, flag: i16) {
    let set = |on: bool, bits: i32, value: &mut i32| if on { *value |= bits } else { *value &= !bits };
    let gizmo = |value: &mut i8| {
        if flag & restore::GIZMO_NAVIGATE != 0 {
            *value &= !GIZMO_HIDE_NAVIGATE;
        } else {
            *value |= GIZMO_HIDE_NAVIGATE;
        }
    };
    match area.spacedata.first_mut().map(|s| &mut s.data) {
        Some(SpaceData::View3D(v)) => {
            gizmo(&mut v.gizmo_flag);
            set(flag & restore::TEXT == 0, OVERLAY_HIDE_TEXT, &mut v.overlay.flag);
            set(flag & restore::STATS != 0, OVERLAY_STATS, &mut v.overlay.flag);
        }
        Some(SpaceData::Clip(s)) => gizmo(&mut s.gizmo_flag),
        Some(SpaceData::Seq(s)) => gizmo(&mut s.gizmo_flag),
        Some(SpaceData::Image(s)) => gizmo(&mut s.gizmo_flag),
        _ => {}
    }
}

/// `screen_add`: a screen with one empty area that fills `rect`.
fn screen_add(name: String, rect: &rcti) -> Screen {
    let mut s = Screen { name, ..Default::default() };
    let corners = [
        (rect.xmin, rect.ymin),
        (rect.xmin, rect.ymax - 1),
        (rect.xmax - 1, rect.ymax - 1),
        (rect.xmax - 1, rect.ymin),
    ];
    let [v1, v2, v3, v4] = corners.map(|(x, y)| vert(&mut s, x, y));
    for (a, b) in [(v1, v2), (v2, v3), (v3, v4), (v4, v1)] {
        edge(&mut s, a, b);
    }
    s.map.areas.push(ScrArea::new(v1, v2, v3, v4, space_type::EMPTY));
    s
}

/// `ED_screen_state_toggle`: shows an area alone, or goes back from it. `state` is how: below the
/// window's bars, or without any. Returns the area that is shown now in the area's place.
pub fn screen_state_toggle(ctx: &mut Context, win: WindowId, area: AreaId, state: ScreenState) -> Option<AreaId> {
    let full = ctx.active_screen(win)?.map.areas.get(area)?.full;
    match full {
        Some(normal) => state_to_normal(ctx, win, area, normal, state),
        None => state_to_nonnormal(ctx, win, area, state),
    }
}

/// `screen_state_to_nonnormal` and the change to the new screen.
fn state_to_nonnormal(ctx: &mut Context, win: WindowId, area: AreaId, state: ScreenState) -> Option<AreaId> {
    let ws = ctx.windows.get(win)?.workspace?;
    let old_id = ctx.active_screen_id(win)?;
    let rect = ctx.windows.get(win)?.screen_rect(&ctx.user);
    let old = ctx.screens.get_mut(old_id)?;
    old.state = state;
    let mut new = screen_add(format!("{}-nonnormal", old.name), &rect);
    new.state = state;
    new.redraws_flag = old.redraws_flag;
    new.temp = old.temp;
    new.flag = old.flag;
    let toggle = old.map.areas.get_mut(area)?;
    let alone = new.map.areas.first_mut()?;
    alone.swap_data(toggle);
    alone.flag = toggle.flag;
    alone.quadview_ratio = toggle.quadview_ratio;
    alone.full = Some(old_id);
    alone.do_refresh = true;
    toggle.full = Some(old_id);
    let mut fullscreen_flag = 0;
    if state == ScreenState::Full {
        for r in alone.regionbase.iter_mut() {
            r.flagfullscreen = r.flag;
            if hidden_in_full(r.regiontype) {
                r.flag |= region_flag::HIDDEN;
            }
        }
        fullscreen_flag = hide_overlays(alone);
    }
    if state == ScreenState::Full {
        new.fullscreen_flag = fullscreen_flag;
        set_global_hidden(ctx.windows.get_mut(win)?, true);
    }
    let shown = new.map.areas.first_id();
    let name = new.name.clone();
    let screen = ctx.screens.push(new);
    ctx.workspaces.get_mut(ws)?.layouts.push(WorkSpaceLayout { name, screen });
    screen_change(ctx, win, screen);
    shown
}

fn set_global_hidden(win: &mut Window, hidden: bool) {
    for g in win.global_areas.areas.iter_mut().filter_map(|a| a.global.as_mut()) {
        g.hidden = hidden;
    }
}

/// The way back in `ED_screen_state_toggle`.
fn state_to_normal(
    ctx: &mut Context,
    win: WindowId,
    area: AreaId,
    normal: ScreenId,
    state: ScreenState,
) -> Option<AreaId> {
    let (ws, layout) = ctx.windows.get(win).and_then(|w| Some((w.workspace?, w.layout?)))?;
    let alone_id = ctx.active_screen_id(win)?;
    // Out of the list while its area goes back; put back as it is then, for the change below.
    let mut alone = std::mem::take(ctx.screens.get_mut(alone_id)?);
    let from = alone.map.areas.get_mut(area)?;
    from.full = None;
    if state == ScreenState::Full {
        set_global_hidden(ctx.windows.get_mut(win)?, false);
        for r in from.regionbase.iter_mut() {
            r.flag = r.flagfullscreen;
        }
        show_overlays(from, alone.fullscreen_flag);
    }
    let screen = ctx.screens.get_mut(normal)?;
    screen.state = ScreenState::Normal;
    screen.flag = alone.flag;
    screen.fullscreen_flag = alone.fullscreen_flag;
    let back = screen.map.areas.iter_ids().find(|(_, a)| a.full.is_some()).map(|(id, _)| id);
    for a in screen.map.areas.iter_mut() {
        a.full = None;
    }
    if let Some(to) = back.and_then(|id| screen.map.areas.get_mut(id)) {
        to.swap_data(from);
        to.do_refresh = true;
        to.quadview_ratio = from.quadview_ratio;
    }
    if let Some(s) = ctx.screens.get_mut(alone_id) {
        *s = alone;
    }
    screen_change(ctx, win, normal);
    // `BKE_workspace_layout_remove`.
    if let Some(w) = ctx.workspaces.get_mut(ws) {
        w.layouts.remove(layout);
        w.relations.retain(|(_, l)| *l != layout);
    }
    ctx.screens.remove(alone_id);
    if let Some(s) = ctx.screens.get_mut(normal) {
        s.skip_handling = true;
    }
    back
}

// Single regions.

/// `region_toggle_hidden` without the sliding in and out.
pub fn region_toggle_hidden(ctx: &mut Context, win: WindowId, area: AreaRef, region: RegionId) {
    if let Some(r) = ctx.region_mut(win, area, region) {
        r.flag ^= region_flag::HIDDEN;
    }
    init_area(ctx, win, area);
    if let Some(a) = ctx.area_mut(win, area) {
        a.tag_redraw();
    }
}

/// `region_flip_exec`: to the other side of the area.
pub fn region_flip(ctx: &mut Context, win: WindowId, area: AreaRef, region: RegionId) {
    if let Some(r) = ctx.region_mut(win, area, region) {
        // Only a region without flags in its alignment flips, as in the original.
        r.alignment = match r.alignment {
            align::TOP => align::BOTTOM,
            align::BOTTOM => align::TOP,
            align::LEFT => align::RIGHT,
            align::RIGHT => align::LEFT,
            other => other,
        };
    }
    if let Some(s) = ctx.active_screen_mut(win) {
        s.do_refresh = true;
    }
}

/// `region_quadview_exec`: the last region becomes four, or the four one again.
pub fn region_quadview(ctx: &mut Context, win: WindowId, area: AreaRef, region: RegionId) -> bool {
    let Some(a) = ctx.area_mut(win, area) else { return false };
    let Some((regiontype, alignment)) = a.regionbase.get(region).map(|r| (r.regiontype, r.alignment)) else {
        return false;
    };
    let is_last = a.regionbase.position(region).is_some_and(|n| n + 1 == a.regionbase.len());
    if regiontype != rgn::WINDOW {
        return false;
    }
    if alignment == align::QSPLIT {
        quadview_exit(a, region);
        if let Some(s) = ctx.active_screen_mut(win) {
            s.active_region = None;
        }
    } else if is_last {
        quadview_enter(a, region);
    } else {
        return false;
    }
    if let Some(a) = ctx.area_mut(win, area) {
        a.tag_redraw();
    }
    if let Some(s) = ctx.active_screen_mut(win) {
        s.do_refresh = true;
    }
    true
}

/// `RV3D_VIEWLOCK_INIT`.
const VIEWLOCK_INIT: i8 = 1 << 7;
/// `RV3D_LOCK_ROTATION`.
const LOCK_ROTATION: i8 = 1 << 0;
/// `RV3D_VIEW_FRONT`, `RV3D_VIEW_TOP` and `RV3D_VIEW_RIGHT`, as `ED_view3d_lock_view_from_index`
/// hands them out, with their rotations.
const QUAD_VIEWS: [(i8, [f32; 4]); 3] = [
    (1, [std::f32::consts::FRAC_1_SQRT_2, -std::f32::consts::FRAC_1_SQRT_2, 0.0, 0.0]),
    (5, [1.0, 0.0, 0.0, 0.0]),
    (4, [0.5, -0.5, -0.5, -0.5]),
];

fn quadview_enter(area: &mut ScrArea, region: RegionId) {
    let Some(r) = area.regionbase.get_mut(region) else { return };
    r.alignment = align::QSPLIT;
    let copy = r.copy();
    for _ in 0..3 {
        area.regionbase.push(copy.copy());
    }
    let lock = match &copy.data {
        RegionData::View3D(rv3d) if rv3d.viewlock_quad & VIEWLOCK_INIT != 0 => rv3d.viewlock_quad & !VIEWLOCK_INIT,
        _ => LOCK_ROTATION,
    };
    let start = area.regionbase.position(region).unwrap_or(0);
    for (r, (view, quat)) in area.regionbase.iter_mut().skip(start).zip(QUAD_VIEWS) {
        if let RegionData::View3D(rv3d) = &mut r.data {
            rv3d.viewlock = lock;
            rv3d.view = view;
            rv3d.view_axis_roll = 0;
            // `RV3D_ORTHO`.
            rv3d.persp = 0;
            rv3d.viewquat = quat;
        }
    }
}

fn quadview_exit(area: &mut ScrArea, region: RegionId) {
    // The user's own view is the fourth one; it is what the window goes back to.
    let is_view = |r: &ARegion| matches!(&r.data, RegionData::View3D(v) if v.viewlock == 0);
    let locked = area.regionbase.get(region).is_some_and(|r| !is_view(r));
    let locks = area.regionbase.iter().fold(VIEWLOCK_INIT, |acc, r| match &r.data {
        RegionData::View3D(v) if r.regiontype == rgn::WINDOW => acc | v.viewlock,
        _ => acc,
    });
    let user = area.regionbase.iter().find(|r| r.regiontype == rgn::WINDOW && is_view(r)).map(|r| r.data.clone());
    if let Some(r) = area.regionbase.get_mut(region) {
        r.alignment = align::NONE;
        if locked && let Some(user) = user {
            r.data = user;
        }
        if let RegionData::View3D(v) = &mut r.data {
            v.viewlock_quad = locks;
            v.viewlock = 0;
        }
    }
    area.regionbase.retain(|_, r| r.alignment != align::QSPLIT);
}

/// The edge under the pointer is in line with others that could be one with it
/// (`area_edge_merge_exec`).
pub fn edge_merge(ctx: &mut Context, win: WindowId, xy: [i32; 2]) -> bool {
    let Some(screen_id) = ctx.active_screen_id(win) else { return false };
    let Context { user, windows, screens, .. } = ctx;
    let (Some(win), Some(screen)) = (windows.get_mut(win), screens.get_mut(screen_id)) else { return false };
    let Some(edge) = geometry::find_active_edge(user, win, screen, xy) else { return false };
    if !geometry::edge_can_extend(user, win, screen, edge) {
        return false;
    }
    geometry::edge_aligned_merge(user, win, screen, edge);
    screen.do_refresh = true;
    true
}
