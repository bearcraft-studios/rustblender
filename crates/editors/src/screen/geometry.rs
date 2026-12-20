// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/screen/screen_geometry.cc and the sizes of
// source/blender/editors/screen/screen_intern.hh and area.cc (v5.3.1).

//! The vertices and edges a screen is laid out with: fitting them to the window, finding and
//! selecting edges, where an area may be split.

use super::area::header_size;
use dna::UserDef;
use windowmanager::context::{Window, global_size_y, round_fl_to_int};
use windowmanager::rct::{self, rcti};
use windowmanager::screen::{AREAMINX, AreaMap, EdgeId, GlobalAlign, HEADERY, ScrArea, Screen, VertId};
use windowmanager::space::space_type;
use windowmanager::userdef::app_flag;

/// `eScreenAxis`: the direction of an edge.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Axis {
    Horizontal,
    Vertical,
}

/// An edge of a window's bars or of its screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EdgeRef {
    Global(EdgeId),
    Screen(EdgeId),
}

/// `AREAJOINTOLERANCEX`.
#[must_use]
pub fn join_tolerance_x(u: &UserDef) -> f32 {
    AREAMINX as f32 * u.scale_factor
}

/// `AREAJOINTOLERANCEY`.
#[must_use]
pub fn join_tolerance_y(u: &UserDef) -> f32 {
    HEADERY as f32 * u.scale_factor
}

/// `EDGE_ALIGN_TOLERANCE`.
fn edge_align_tolerance(u: &UserDef) -> f32 {
    7.0 * u.scale_factor
}

/// `BORDERPADDING`: how far from an edge the pointer still grabs it.
#[must_use]
pub fn border_padding(u: &UserDef) -> f32 {
    f32::from(u.border_width) * u.scale_factor + 3.0 * u.scale_factor
}

/// `BORDERPADDING_GLOBAL`.
fn border_padding_global(u: &UserDef) -> f32 {
    3.0 * u.scale_factor
}

/// The border between areas in pixels, as the layout counts it.
fn border_width(u: &UserDef) -> i32 {
    (f32::from(u.border_width) * u.scale_factor).ceil() as i32
}

/// `screen_geom_area_height`.
#[must_use]
pub fn area_height(map: &AreaMap, area: &ScrArea) -> i32 {
    map.vec(area.v2)[1] - map.vec(area.v1)[1] + 1
}

/// `screen_geom_area_width`.
#[must_use]
pub fn area_width(map: &AreaMap, area: &ScrArea) -> i32 {
    map.vec(area.v4)[0] - map.vec(area.v1)[0] + 1
}

fn map_of<'a>(win: &'a Window, screen: &'a Screen, edge: EdgeRef) -> (&'a AreaMap, EdgeId) {
    match edge {
        EdgeRef::Global(e) => (&win.global_areas, e),
        EdgeRef::Screen(e) => (&screen.map, e),
    }
}

/// The ends of an edge.
#[must_use]
pub fn edge_vecs(win: &Window, screen: &Screen, edge: EdgeRef) -> Option<([i32; 2], [i32; 2])> {
    let (map, e) = map_of(win, screen, edge);
    map.edge_vecs(e)
}

/// The direction of an edge (`screen_geom_edge_is_horizontal`).
#[must_use]
pub fn edge_axis(win: &Window, screen: &Screen, edge: EdgeRef) -> Option<Axis> {
    let (a, b) = edge_vecs(win, screen, edge)?;
    Some(if a[1] == b[1] { Axis::Horizontal } else { Axis::Vertical })
}

/// The direction as the functions that select edges find it: an edge of no length is vertical.
fn select_axis(a: [i32; 2], b: [i32; 2]) -> Axis {
    if a[0] == b[0] { Axis::Vertical } else { Axis::Horizontal }
}

/// `screen_geom_area_map_find_active_scredge`: the edge under the pointer, not counting the ones
/// along `bounds`.
#[must_use]
pub fn area_map_find_active_edge(map: &AreaMap, bounds: &rcti, xy: [i32; 2], safety: i32) -> Option<EdgeId> {
    let safety = safety.max(2);
    let hit = |a: [i32; 2], b: [i32; 2]| {
        let [x, y] = xy;
        if a[1] == b[1] {
            a[1] > bounds.ymin
                && a[1] < bounds.ymax - 1
                && (y - a[1]).abs() <= safety
                && (a[0].min(b[0])..=a[0].max(b[0])).contains(&x)
        } else {
            a[0] > bounds.xmin
                && a[0] < bounds.xmax - 1
                && (x - a[0]).abs() <= safety
                && (a[1].min(b[1])..=a[1].max(b[1])).contains(&y)
        }
    };
    map.edges.iter_ids().find(|(_, e)| hit(map.vec(e.v1), map.vec(e.v2))).map(|(id, _)| id)
}

/// `screen_geom_find_active_scredge`: an edge of the screen, else of the window's bars.
#[must_use]
pub fn find_active_edge(u: &UserDef, win: &Window, screen: &Screen, xy: [i32; 2]) -> Option<EdgeRef> {
    if u.app_flag & app_flag::LOCK_EDGE_RESIZE != 0 {
        return None;
    }
    let rect = win.screen_rect(u);
    area_map_find_active_edge(&screen.map, &rect, xy, border_padding(u) as i32).map(EdgeRef::Screen).or_else(|| {
        let rect = win.rect();
        area_map_find_active_edge(&win.global_areas, &rect, xy, border_padding_global(u) as i32).map(EdgeRef::Global)
    })
}

/// `round_fl_to_short`.
fn round_to_short(a: f32) -> i32 {
    i32::from((a + 0.5).floor() as i16)
}

/// Moves a screen's selected vertices except `keep` to the height `y`; says whether any were.
fn move_selected_y(map: &mut AreaMap, keep: [VertId; 2], y: i32) -> bool {
    let mut any = false;
    for (id, v) in map.verts.iter_ids_mut() {
        if v.flag != 0 && !keep.contains(&id) {
            v.y = y as i16;
            any = true;
        }
    }
    any
}

/// `screen_geom_vertices_scale_pass`: one pass of fitting a screen into `rect`. `true` when an
/// area was made bigger and another pass has to see that everything still fits.
fn vertices_scale_pass(u: &UserDef, win: &mut Window, screen: &mut Screen, rect: &rcti) -> bool {
    let (size_x, size_y) = (rct::size_x(rect), rct::size_y(rect));
    let mut min = [20000.0f32, 20000.0];
    let mut max = [0.0f32, 0.0];
    for v in screen.map.verts.iter() {
        let f = [f32::from(v.x), f32::from(v.y)];
        min = [min[0].min(f[0]), min[1].min(f[1])];
        max = [max[0].max(f[0]), max[1].max(f[1])];
    }
    let prev_x = (max[0] - min[0]) as i32 + 1;
    let prev_y = (max[1] - min[1]) as i32 + 1;
    if prev_x == size_x && prev_y == size_y {
        return false;
    }
    let facx = (size_x as f32 - 1.0) / (prev_x as f32 - 1.0);
    let facy = (size_y as f32 - 1.0) / (prev_y as f32 - 1.0);
    for v in screen.map.verts.iter_mut() {
        let x = (rect.xmin + round_to_short((f32::from(v.x) - min[0]) * facx)) as i16;
        v.x = clamp(i32::from(x), rect.xmin, rect.xmax - 1) as i16;
        let y = (rect.ymin + round_to_short((f32::from(v.y) - min[1]) * facy)) as i16;
        v.y = clamp(i32::from(y), rect.ymin, rect.ymax - 1) as i16;
    }

    let mut again = false;
    let border = border_width(u);
    if facy > 1.0 {
        // A timeline at the bottom stays as small as it was.
        for id in screen.map.areas.ids() {
            let Some((v1, v2, v3, v4, spacetype)) =
                screen.map.areas.get(id).map(|a| (a.v1, a.v2, a.v3, a.v4, a.spacetype))
            else {
                continue;
            };
            let bottom = screen.map.vec(v1)[1];
            let mut min = header_size(u) + border;
            if bottom > rect.ymin {
                min += border;
            }
            let height = screen.map.vec(v2)[1] - bottom + 1;
            if spacetype == space_type::ACTION
                && bottom == rect.ymin
                && height <= (min as f32 * 1.5) as i32
                && let Some(edge) = screen.map.find_edge(v2, v3)
            {
                select_connected_edge(win, screen, EdgeRef::Screen(edge));
                again |= move_selected_y(&mut screen.map, [v1, v4], bottom + min - 1);
            }
        }
    }

    // Every area is at least as high as a header, also when the window grows: files are read
    // through here too.
    for id in screen.map.areas.ids() {
        let Some((v1, v2, v3, v4)) = screen.map.areas.get(id).map(|a| (a.v1, a.v2, a.v3, a.v4)) else { continue };
        let mut min = (header_size(u) + border + border) as f32 - u.pixelsize;
        if screen.map.vec(v3)[1] >= rect.ymax - 1 {
            min = (header_size(u) + border) as f32;
        } else if screen.map.vec(v4)[1] <= rect.ymin + 1 {
            min = (header_size(u) + border + 1) as f32;
        }
        let min = min as i32;
        let height = screen.map.vec(v2)[1] - screen.map.vec(v1)[1] + 1;
        if height < min
            && v1 != v2
            && let Some(edge) = screen.map.find_edge(v4, v1)
        {
            let y = screen.map.vec(v2)[1] - min;
            select_connected_edge(win, screen, EdgeRef::Screen(edge));
            again |= move_selected_y(&mut screen.map, [v2, v3], y);
        }
    }
    again
}

/// `CLAMP` on integers, which does not mind limits in the wrong order.
fn clamp(a: i32, lo: i32, hi: i32) -> i32 {
    if a < lo {
        lo
    } else if a > hi {
        hi
    } else {
        a
    }
}

/// `screen_geom_vertices_scale`: fits a screen's areas to the window and gives the window's bars
/// their exact heights.
pub fn vertices_scale(u: &UserDef, win: &mut Window, screen: &mut Screen) {
    let window_rect = win.rect();
    let screen_rect = win.screen_rect(u);
    // The original's limit against going on for ever.
    for _ in 0..10 {
        if !vertices_scale_pass(u, win, screen, &screen_rect) {
            break;
        }
    }
    for id in win.global_areas.areas.ids() {
        let Some((area, global)) = win.global_areas.areas.get(id).and_then(|a| Some((a.clone(), a.global?))) else {
            continue;
        };
        if global.hidden {
            continue;
        }
        let mut height = (global_size_y(u, global.cur_fixed_height) - 1) as f32;
        if win.global_areas.vec(area.v1)[1] > window_rect.ymin {
            height = (height + u.pixelsize).trunc();
        }
        if win.global_areas.vec(area.v2)[1] < window_rect.ymax - 1 {
            height = (height + u.pixelsize).trunc();
        }
        let height = height as i32;
        let (mut bottom, mut top) = (window_rect.ymin, window_rect.ymax - 1);
        match global.align {
            GlobalAlign::Top => bottom = top - height,
            GlobalAlign::Bottom => top = bottom + height,
        }
        let (left, right) = (window_rect.xmin, window_rect.xmax - 1);
        for (v, x, y) in
            [(area.v1, left, bottom), (area.v2, left, top), (area.v3, right, top), (area.v4, right, bottom)]
        {
            if let Some(v) = win.global_areas.verts.get_mut(v) {
                v.x = x as i16;
                v.y = y as i16;
            }
        }
    }
}

/// `screen_geom_find_area_split_point`: where an area is cut when split at `fac` along `axis`,
/// or `None` when it is too small.
#[must_use]
pub fn find_area_split_point(
    u: &UserDef,
    map: &AreaMap,
    area: &ScrArea,
    window_rect: &rcti,
    axis: Axis,
    fac: f32,
) -> Option<i32> {
    let (width, height) = (area_width(map, area), area_height(map, area));
    let min_x = (AREAMINX as f32 * u.scale_factor) as i32;
    let min_y = header_size(u);
    let fac = fac.clamp(0.0, 1.0);
    let (v1, v2, v4) = (map.vec(area.v1), map.vec(area.v2), map.vec(area.v4));
    // The same for both directions: the area's two ends, the window's and the smallest size.
    let (size, lo, hi, win_lo, win_hi, smallest) = match axis {
        Axis::Vertical => (width, v1[0], v4[0], window_rect.xmin, window_rect.xmax, min_x),
        Axis::Horizontal => (height, v1[1], v2[1], window_rect.ymin, window_rect.ymax, min_y),
    };
    if size <= 2 * smallest {
        return None;
    }
    let mut at = lo + round_to_short(fac * size as f32);
    let mut min = smallest as f32;
    if lo > win_lo {
        min = (min + u.pixelsize).trunc();
    }
    if hi < win_hi - 1 {
        min = (min + u.pixelsize).trunc();
    }
    let min = min as i32;
    if at - lo < min {
        at = lo + min;
    } else if hi - at < min {
        at = hi - min;
    }
    // 0 is "no" to the callers of the original.
    (at != 0).then_some(at)
}

fn clear_flags(win: &mut Window, screen: &mut Screen) {
    for v in win.global_areas.verts.iter_mut().chain(screen.map.verts.iter_mut()) {
        v.flag = 0;
    }
}

/// `screen_geom_select_connected_edge`: selects the vertices of an edge and of every edge that
/// carries on from it in the same direction.
pub fn select_connected_edge(win: &mut Window, screen: &mut Screen, edge: EdgeRef) {
    let Some((a, b)) = edge_vecs(win, screen, edge) else { return };
    let axis = select_axis(a, b);
    clear_flags(win, screen);
    let ends = {
        let (map, e) = map_of(win, screen, edge);
        map.edges.get(e).map(|e| (e.v1, e.v2))
    };
    let Some((v1, v2)) = ends else { return };
    let own = match edge {
        EdgeRef::Global(_) => &mut win.global_areas,
        EdgeRef::Screen(_) => &mut screen.map,
    };
    for v in [v1, v2] {
        if let Some(v) = own.verts.get_mut(v) {
            v.flag = 1;
        }
    }
    let map = &mut screen.map;
    let mut more = true;
    while more {
        more = false;
        for (v1, v2) in map.edges.iter().map(|e| (e.v1, e.v2)).collect::<Vec<_>>() {
            let on = |v| map.verts.get(v).is_some_and(|v| v.flag != 0);
            if on(v1) == on(v2) {
                continue;
            }
            let (a, b) = (map.vec(v1), map.vec(v2));
            let same = match axis {
                Axis::Horizontal => a[1] == b[1],
                Axis::Vertical => a[0] == b[0],
            };
            if same {
                for v in [v1, v2] {
                    if let Some(v) = map.verts.get_mut(v) {
                        v.flag = 1;
                    }
                }
                more = true;
            }
        }
    }
}

/// `screen_geom_edge_can_extend`: there are other edges in line with this one that could move
/// with it.
pub fn edge_can_extend(u: &UserDef, win: &mut Window, screen: &mut Screen, edge: EdgeRef) -> bool {
    let Some((a, b)) = edge_vecs(win, screen, edge) else { return false };
    let axis = select_axis(a, b);
    select_connected_edge(win, screen, edge);
    let tolerance = edge_align_tolerance(u);
    let near = |p: i32, q: i32| ((p - q).abs() as f32) < tolerance;
    let map = &mut screen.map;
    let mut can = false;
    for (v1, v2) in map.edges.iter().map(|e| (e.v1, e.v2)).collect::<Vec<_>>() {
        let flag = |v| map.verts.get(v).map_or(0, |v| v.flag);
        if flag(v1) + flag(v2) != 0 {
            continue;
        }
        let (a, b) = (map.vec(v1), map.vec(v2));
        let touches = map.verts.iter().any(|v| {
            let (x, y) = (i32::from(v.x), i32::from(v.y));
            v.flag != 0
                && match axis {
                    Axis::Horizontal => x == a[0] && (near(y, a[1]) || near(y, b[1])),
                    Axis::Vertical => y == a[1] && (near(x, a[0]) || near(x, b[0])),
                }
        });
        if touches {
            for v in [v1, v2] {
                if let Some(v) = map.verts.get_mut(v) {
                    v.flag = 1;
                }
            }
            can = true;
        }
    }
    clear_flags(win, screen);
    can
}

/// `screen_geom_select_extended_edge`: selects every vertex of the screen in line with an edge.
pub fn select_extended_edge(u: &UserDef, win: &mut Window, screen: &mut Screen, edge: EdgeRef) {
    let Some((a, b)) = edge_vecs(win, screen, edge) else { return };
    let axis = select_axis(a, b);
    clear_flags(win, screen);
    let tolerance = edge_align_tolerance(u);
    for v in screen.map.verts.iter_mut() {
        let d = match axis {
            Axis::Horizontal => i32::from(v.y) - a[1],
            Axis::Vertical => i32::from(v.x) - a[0],
        };
        if (d.abs() as f32) < tolerance {
            v.flag = 1;
        }
    }
}

/// `screen_geom_edge_aligned_merge`: makes one edge of the ones nearly in line with it.
pub fn edge_aligned_merge(u: &UserDef, win: &mut Window, screen: &mut Screen, edge: EdgeRef) {
    let Some((a, b)) = edge_vecs(win, screen, edge) else { return };
    let axis = select_axis(a, b);
    select_extended_edge(u, win, screen, edge);
    let tolerance = edge_align_tolerance(u);
    let near = |p: i32, q: i32| ((p - q).abs() as f32) < tolerance;
    for v in screen.map.verts.iter_mut() {
        // As written in the original: a vertical edge lines up heights too when sides are far.
        if axis == Axis::Vertical && near(i32::from(v.x), b[0]) {
            v.x = b[0] as i16;
        } else if near(i32::from(v.y), b[1]) {
            v.y = b[1] as i16;
        }
    }
    let verts: Vec<(VertId, [i32; 2], bool)> =
        screen.map.verts.iter_ids().map(|(id, v)| (id, [i32::from(v.x), i32::from(v.y)], v.flag == 1)).collect();
    let mut merged: Vec<(VertId, VertId)> = Vec::new();
    for (i, &(keep, p, selected)) in verts.iter().enumerate() {
        if !selected || merged.iter().any(|(from, _)| *from == keep) {
            continue;
        }
        for &(v, q, _) in verts.iter().skip(i + 1) {
            if near(q[0], p[0]) && near(q[1], p[1]) && !merged.iter().any(|(from, _)| *from == v) {
                merged.push((v, keep));
            }
        }
    }
    screen.map.replace_verts(&merged);
    clear_flags(win, screen);
}

/// A height in pixels before scaling (for the window's bars).
#[must_use]
pub fn unscaled(u: &UserDef, pixels: i32) -> i32 {
    round_fl_to_int(pixels as f32 / u.scale_factor)
}
