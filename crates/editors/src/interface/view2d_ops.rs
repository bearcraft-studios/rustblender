// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/interface/view2d/view2d_ops.cc, and view2d_curRect_changed,
// view2d_sync of view2d.cc and ED_region_snap_size_test/apply of editors/screen/area.cc (v5.3.1).

//! The View2D operators' work on a region's view: scrolling by steps and pages, panning by a delta
//! or by dragging, zooming by steps or by a delta, and going back to a zoom of 1. The program
//! registers the `VIEW2D_OT_*` types and calls these with the region the event system chose.
//!
//! What waits for other parts is pushed to `missing` (the program logs "not ported: <name>"):
//! `WM_event_add_mousemove` after a pan, `view2d_zoom_cache_reset` (the font cache), the
//! sequencer's `on_view2d_changed`, `NC_SCREEN | NA_EDITED` when a zoom snaps a region's size, and
//! the modal cursor. Not here yet: zoom by dragging (its modal and continuous zoom), box zoom,
//! NDOF, smooth view, the scroll bars' drag (`scroller_activate`) and edge panning.

use super::view2d::{self, align, flag, keepofs, keepzoom};
use crate::screen::query::panel_category_gutter;
use dna::View2D;
use windowmanager::Context;
use windowmanager::context::WindowId;
use windowmanager::event_types::{EVT_ESCKEY, EventType, KM_RELEASE, MOUSEMOVE, MOUSEPAN};
use windowmanager::operator::status;
use windowmanager::rct;
use windowmanager::screen::{ARegion, AreaRef, RegionData, RegionId, region_type as rgn};
use windowmanager::space::space_type as st;

/// `V2D_LOCK_SET`: the region takes the others' view.
pub const LOCK_SET: i32 = 0;
/// `V2D_LOCK_COPY`: the others take the region's view.
pub const LOCK_COPY: i32 = 1;

/// `view_zoomfac_default`: a step of `zoom_in` and `zoom_out`.
pub const ZOOMFAC_DEFAULT: f32 = 0.0375;

/// The region an operator works in (`CTX_wm_window`, `CTX_wm_area`, `CTX_wm_region`).
#[derive(Clone, Copy, Debug)]
pub struct Target {
    pub win: WindowId,
    pub area: AreaRef,
    pub region: RegionId,
}

fn region(ctx: &Context, t: Target) -> Option<&ARegion> {
    ctx.region(t.win, t.area, t.region)
}

fn region_mut(ctx: &mut Context, t: Target) -> Option<&mut ARegion> {
    ctx.region_mut(t.win, t.area, t.region)
}

fn spacetype(ctx: &Context, t: Target) -> u8 {
    ctx.area(t.win, t.area).map_or(0, |a| a.spacetype)
}

/// `view2d_poll`: a region whose view is set up.
#[must_use]
pub fn view2d_poll(ctx: &Context, t: Target) -> bool {
    region(ctx, t).is_some_and(|r| r.v2d.flag & flag::IS_INIT != 0)
}

/// `view_pan_poll`: a region whose view may move on at least one axis.
#[must_use]
pub fn view_pan_poll(ctx: &Context, t: Target) -> bool {
    region(ctx, t).is_some_and(|r| {
        let k = r.v2d.keepofs;
        !(k & keepofs::LOCKOFS_X != 0 && k & keepofs::LOCKOFS_Y != 0)
    })
}

/// `view2d_scroll_delta_y_snap_page_size`: the nearest whole number of pages, 0 under half a page.
fn scroll_delta_y_snap_page_size(v2d: &View2D, delta_y: f32) -> f32 {
    let page_size = view2d::page_size_y(v2d);
    let delta_pages = (delta_y / (page_size * 0.5)) as i32;
    if delta_pages.abs() < 1 {
        return 0.0;
    }
    delta_pages as f32 * page_size
}

/// `ED_region_panel_category_gutter_isect_xy`.
fn category_gutter_isect(ctx: &Context, t: Target, xy: [i32; 2]) -> bool {
    let st = spacetype(ctx, t);
    region(ctx, t)
        .and_then(|r| panel_category_gutter(&ctx.user, &ctx.types, st, r))
        .is_some_and(|r| rct::isect_pt(&r, xy))
}

/// `view2d_curRect_changed`.
fn cur_rect_changed(ctx: &mut Context, t: Target, missing: &mut Vec<&'static str>) {
    let user = ctx.user;
    let st = spacetype(ctx, t);
    let Some(r) = region_mut(ctx, t) else { return };
    view2d::cur_rect_validate(&user, &mut r.v2d);
    // Of the region types only the sequencer's main and preview regions have `on_view2d_changed`.
    if st == st::SEQ && matches!(r.regiontype, rgn::WINDOW | rgn::PREVIEW) {
        missing.push("sequencer on_view2d_changed");
    }
    // `region->runtime->do_ime`: there is no input method editor yet.
}

/// `view2d_sync`: views locked together follow the one that moved (`LOCK_COPY`), or it follows
/// them (`LOCK_SET`): channels and their area's other regions vertically, time views of the whole
/// screen horizontally.
pub fn sync(ctx: &mut Context, t: Target, lock: i32) {
    let Some(cur) = region(ctx, t).map(|r| (r.v2d.cur, r.v2d.flag)) else { return };
    let (mut v2dcur, cur_flag) = cur;
    if cur_flag & (flag::VIEWSYNC_SCREEN_TIME | flag::VIEWSYNC_AREA_VERTICAL) == 0 {
        return;
    }
    let is_self = |area: AreaRef, id: RegionId| area == t.area && id == t.region;
    if cur_flag & flag::VIEWSYNC_AREA_VERTICAL != 0
        && let Some(area) = ctx.area_mut(t.win, t.area)
    {
        let ids: Vec<RegionId> = area.regionbase.iter_ids().map(|(id, _)| id).collect();
        for id in ids {
            let Some(r) = area.regionbase.get_mut(id) else { continue };
            if is_self(t.area, id) || r.v2d.flag & flag::VIEWSYNC_AREA_VERTICAL == 0 {
                continue;
            }
            if lock == LOCK_COPY {
                (r.v2d.cur.ymin, r.v2d.cur.ymax) = (v2dcur.ymin, v2dcur.ymax);
            } else {
                (v2dcur.ymin, v2dcur.ymax) = (r.v2d.cur.ymin, r.v2d.cur.ymax);
            }
            r.tag_redraw_no_rebuild();
        }
    }
    if cur_flag & flag::VIEWSYNC_SCREEN_TIME != 0 {
        let areas: Vec<AreaRef> =
            ctx.area_refs(t.win).into_iter().filter(|a| matches!(a, AreaRef::Screen(_))).collect();
        for a in areas {
            let Some(area) = ctx.area_mut(t.win, a) else { continue };
            // `view2d_area_supports_sync`.
            if !matches!(area.spacetype, st::ACTION | st::NLA | st::SEQ | st::CLIP | st::GRAPH) {
                continue;
            }
            let ids: Vec<RegionId> = area.regionbase.iter_ids().map(|(id, _)| id).collect();
            for id in ids {
                let Some(r) = area.regionbase.get_mut(id) else { continue };
                if is_self(a, id) || r.v2d.flag & flag::VIEWSYNC_SCREEN_TIME == 0 {
                    continue;
                }
                if lock == LOCK_COPY {
                    (r.v2d.cur.xmin, r.v2d.cur.xmax) = (v2dcur.xmin, v2dcur.xmax);
                } else {
                    (v2dcur.xmin, v2dcur.xmax) = (r.v2d.cur.xmin, r.v2d.cur.xmax);
                }
                r.tag_redraw_no_rebuild();
            }
        }
    }
    if lock == LOCK_SET
        && let Some(r) = region_mut(ctx, t)
    {
        r.v2d.cur = v2dcur;
    }
}

/// `ED_region_snap_size_test`: which of the region's sizes sit at the size its type snaps to.
fn snap_size_test(ctx: &Context, t: Target) -> i32 {
    const SNAP_MATCH_THRESHOLD: i32 = 16;
    let (Some(r), st) = (region(ctx, t), spacetype(ctx, t)) else { return 0 };
    let Some(art) = ctx.types.region(st, r.regiontype) else { return 0 };
    let Some(snap) = art.snap_size else { return 0 };
    let x = snap(&ctx.user, art, r, i32::from(r.sizex), 0);
    let y = snap(&ctx.user, art, r, i32::from(r.sizey), 1);
    i32::from((i32::from(r.sizex) - x).abs() <= SNAP_MATCH_THRESHOLD)
        | (i32::from((i32::from(r.sizey) - y).abs() <= SNAP_MATCH_THRESHOLD) << 1)
}

/// `ED_region_snap_size_apply`: true when a size changed.
fn snap_size_apply(ctx: &mut Context, t: Target, snap_flag: i32) -> bool {
    let st = spacetype(ctx, t);
    let Some(r) = region(ctx, t) else { return false };
    let Some(art) = ctx.types.region(st, r.regiontype) else { return false };
    let Some(snap) = art.snap_size else { return false };
    let x = (snap_flag & 1 != 0).then(|| snap(&ctx.user, art, r, i32::from(r.sizex), 0) as i16);
    let y = (snap_flag & 2 != 0).then(|| snap(&ctx.user, art, r, i32::from(r.sizey), 1) as i16);
    let Some(r) = region_mut(ctx, t) else { return false };
    let mut changed = false;
    if let Some(x) = x.filter(|&x| x != r.sizex) {
        r.sizex = x;
        changed = true;
    }
    if let Some(y) = y.filter(|&y| y != r.sizey) {
        r.sizey = y;
        changed = true;
    }
    changed
}

/// After a zoom: a region whose size sat at its snap size snaps again
/// (`ED_region_snap_size_apply` with its redraw and notifier).
fn snap_after_zoom(ctx: &mut Context, t: Target, snap_test: i32, missing: &mut Vec<&'static str>) {
    if snap_size_apply(ctx, t, snap_test) {
        if let Some(a) = ctx.area_mut(t.win, t.area) {
            a.tag_redraw();
        }
        missing.push("WM_event_add_notifier(NC_SCREEN | NA_EDITED)");
    }
}

// Panning.

/// `v2dViewPanData`: a pan under way.
#[derive(Clone, Copy, Debug, Default)]
pub struct PanData {
    /// Amount the view moves per pixel.
    pub facx: f32,
    pub facy: f32,
    /// Where the pointer was when the pan began, and last time.
    pub startx: i32,
    pub starty: i32,
    pub lastx: i32,
    pub lasty: i32,
    /// The event that began it, for ending it.
    pub invoke_event: EventType,
    /// The pan moves the category tabs, not the view.
    pub do_category_scroll: bool,
}

/// `view_pan_init`; `None` without a region.
pub fn pan_init(ctx: &mut Context, t: Target) -> Option<PanData> {
    let r = region_mut(ctx, t)?;
    let winx = (rct::size_x(&r.winrct) + 1) as f32;
    let winy = (rct::size_y(&r.winrct) + 1) as f32;
    let vpd =
        PanData { facx: rct::size_xf(&r.v2d.cur) / winx, facy: rct::size_yf(&r.v2d.cur) / winy, ..PanData::default() };
    r.v2d.flag |= flag::IS_NAVIGATING;
    Some(vpd)
}

/// `view_pan_apply_ex`: moves the view by pixels.
pub fn pan_apply(ctx: &mut Context, t: Target, vpd: &PanData, dx: f32, dy: f32, missing: &mut Vec<&'static str>) {
    let (dx, dy) = (dx * vpd.facx, dy * vpd.facy);
    let Some(r) = region_mut(ctx, t) else { return };
    if vpd.do_category_scroll {
        r.category_scroll = (r.category_scroll as f32 - dy) as i32;
    } else {
        let v2d = &mut r.v2d;
        if v2d.keepofs & keepofs::LOCKOFS_X == 0 {
            v2d.cur.xmin += dx;
            v2d.cur.xmax += dx;
        }
        if v2d.keepofs & keepofs::LOCKOFS_Y == 0 {
            v2d.cur.ymin += dy;
            v2d.cur.ymax += dy;
        }
    }
    cur_rect_changed(ctx, t, missing);
    if let Some(r) = region_mut(ctx, t) {
        r.tag_redraw_no_rebuild();
    }
    missing.push("WM_event_add_mousemove");
    sync(ctx, t, LOCK_COPY);
}

/// `view_pan_exit`.
pub fn pan_exit(ctx: &mut Context, t: Target) {
    if let Some(r) = region_mut(ctx, t) {
        r.v2d.flag &= !flag::IS_NAVIGATING;
    }
}

/// `view_pan_exec`: a pan by `deltax`, `deltay` pixels.
pub fn pan_exec(ctx: &mut Context, t: Target, deltax: i32, deltay: i32, missing: &mut Vec<&'static str>) -> i32 {
    let Some(vpd) = pan_init(ctx, t) else { return status::CANCELLED };
    pan_apply(ctx, t, &vpd, deltax as f32, deltay as f32, missing);
    pan_exit(ctx, t);
    status::FINISHED
}

/// `view_pan_invoke`: a trackpad pan moves at once; anything else starts a drag
/// ([`pan_modal`] with the returned data).
pub fn pan_invoke(
    ctx: &mut Context,
    t: Target,
    kind: EventType,
    xy: [i32; 2],
    prev_xy: [i32; 2],
    missing: &mut Vec<&'static str>,
) -> (i32, Option<PanData>) {
    let Some(mut vpd) = pan_init(ctx, t) else { return (status::CANCELLED, None) };
    (vpd.startx, vpd.lastx, vpd.starty, vpd.lasty) = (xy[0], xy[0], xy[1], xy[1]);
    vpd.invoke_event = kind;
    vpd.do_category_scroll = category_gutter_isect(ctx, t, xy);
    if kind == MOUSEPAN {
        pan_apply(ctx, t, &vpd, (prev_xy[0] - xy[0]) as f32, (prev_xy[1] - xy[1]) as f32, missing);
        pan_exit(ctx, t);
        return (status::FINISHED, None);
    }
    // `WM_cursor_modal_set` with the scroll cursor of the axes that move.
    missing.push("WM_cursor_modal_set");
    (status::RUNNING_MODAL, Some(vpd))
}

/// `view_pan_modal`: the view follows the pointer until the button that began it (or Esc) is
/// let go. On `FINISHED` the whole move is `startx - lastx`, `starty - lasty` (the redo's deltas).
pub fn pan_modal(
    ctx: &mut Context,
    t: Target,
    vpd: &mut PanData,
    kind: EventType,
    val: i16,
    xy: [i32; 2],
    missing: &mut Vec<&'static str>,
) -> i32 {
    if kind == MOUSEMOVE {
        let deltax = vpd.lastx - xy[0];
        let mut deltay = vpd.lasty - xy[1];
        if let Some(r) = region(ctx, t)
            && r.v2d.flag & flag::SNAP_TO_PAGESIZE_Y != 0
        {
            deltay = scroll_delta_y_snap_page_size(&r.v2d, deltay as f32) as i32;
        }
        if deltax != 0 {
            vpd.lastx = xy[0];
        }
        if deltay != 0 {
            vpd.lasty = xy[1];
        }
        if deltax != 0 || deltay != 0 {
            pan_apply(ctx, t, vpd, deltax as f32, deltay as f32, missing);
        }
    } else if (kind == vpd.invoke_event || kind == EVT_ESCKEY) && val == KM_RELEASE {
        pan_exit(ctx, t);
        return status::FINISHED;
    }
    status::RUNNING_MODAL
}

/// `view_pan_cancel`.
pub fn pan_cancel(ctx: &mut Context, t: Target) {
    pan_exit(ctx, t);
}

/// Which way `scroll_*` goes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScrollDir {
    Up,
    Down,
    Left,
    Right,
}

/// `view_scrollup_exec`, `view_scrolldown_exec`, `view_scrollleft_exec`, `view_scrollright_exec`:
/// a step of 40 pixels (a page up or down with `page`, or in views that snap to pages).
/// `pointer` is where the window's pointer is (`eventstate->xy`): over the category tabs, they
/// scroll instead. A step on an axis that can't move passes the event on; any other step is
/// done, moved or not.
pub fn scroll_exec(
    ctx: &mut Context,
    t: Target,
    dir: ScrollDir,
    page: bool,
    pointer: [i32; 2],
    missing: &mut Vec<&'static str>,
) -> i32 {
    let Some(mut vpd) = pan_init(ctx, t) else { return status::CANCELLED };
    let Some(v2d) = region(ctx, t).map(|r| r.v2d) else { return status::CANCELLED };
    let vertical = matches!(dir, ScrollDir::Up | ScrollDir::Down);
    let lock = if vertical { keepofs::LOCKOFS_Y } else { keepofs::LOCKOFS_X };
    if v2d.keepofs & lock != 0 {
        pan_exit(ctx, t);
        return status::PASS_THROUGH;
    }
    let step = |sign: f32| (sign * 40.0 * ctx.user.scale_factor) as i32;
    let (deltax, deltay) = match dir {
        ScrollDir::Right => (step(1.0), 0),
        ScrollDir::Left => (step(-1.0), 0),
        ScrollDir::Up | ScrollDir::Down => {
            vpd.do_category_scroll = category_gutter_isect(ctx, t, pointer);
            let sign = if dir == ScrollDir::Up { 1 } else { -1 };
            if v2d.flag & flag::SNAP_TO_PAGESIZE_Y != 0 || page {
                (0, sign * view2d::page_size_y(&v2d) as i32)
            } else {
                (0, step(sign as f32))
            }
        }
    };
    pan_apply(ctx, t, &vpd, deltax as f32, deltay as f32, missing);
    pan_exit(ctx, t);
    status::FINISHED
}

// Zooming.

/// `v2dViewZoomData`: a zoom under way (the parts the step and delta zooms use).
#[derive(Clone, Copy, Debug, Default)]
pub struct ZoomData {
    /// Zoom about the pointer, at `mx_2d`, `my_2d` in the view.
    pub zoom_to_mouse_pos: bool,
    pub mx_2d: f32,
    pub my_2d: f32,
}

/// `view_zoom_poll`: not the 3D view, and a view that may zoom on at least one axis.
#[must_use]
pub fn zoom_poll(ctx: &Context, t: Target) -> bool {
    let Some(r) = region(ctx, t) else { return false };
    if matches!(r.data, RegionData::View3D(_)) {
        return false;
    }
    let k = r.v2d.keepzoom;
    !(k & keepzoom::LOCKZOOM_X != 0 && k & keepzoom::LOCKZOOM_Y != 0)
}

/// `view_zoomdrag_init`.
fn zoom_init(ctx: &mut Context, t: Target) -> ZoomData {
    if let Some(r) = region_mut(ctx, t) {
        r.v2d.flag |= flag::IS_NAVIGATING;
    }
    ZoomData::default()
}

/// `view_zoom_axis_lock_defaults`: the sequencer's strips don't zoom vertically by steps.
fn zoom_axis_lock_defaults(ctx: &Context, t: Target) -> [bool; 2] {
    let seq_main = spacetype(ctx, t) == st::SEQ && region(ctx, t).is_some_and(|r| r.regiontype == rgn::WINDOW);
    [true, !seq_main]
}

/// `view_zoomstep_props_init`: the factors a step uses: those given, where the axis zooms, else
/// the default (0 on an axis that doesn't).
#[must_use]
pub fn zoomstep_factors(ctx: &Context, t: Target, given: [Option<f32>; 2], zoomfac_default: f32) -> [f32; 2] {
    let do_zoom = zoom_axis_lock_defaults(ctx, t);
    let pick = |do_zoom: bool, given: Option<f32>| match (do_zoom, given) {
        (true, Some(f)) => f,
        (true, None) => zoomfac_default,
        (false, _) => 0.0,
    };
    let ([zx, zy], [gx, gy]) = (do_zoom, given);
    [pick(zx, gx), pick(zy, gy)]
}

/// `view_zoomstep_apply_ex`: zooms by a factor of the view's size on each axis (negative: out).
fn zoomstep_apply(ctx: &mut Context, t: Target, vzd: &ZoomData, facx: f32, facy: f32, missing: &mut Vec<&'static str>) {
    let snap_test = snap_size_test(ctx, t);
    let Some(r) = region_mut(ctx, t) else { return };
    let v2d = &mut r.v2d;
    let cur_old = v2d.cur;
    let do_keepofs = v2d.flag & flag::ZOOM_IGNORE_KEEPOFS == 0;
    let (dx, dy) = if facx >= 0.0 {
        (rct::size_xf(&v2d.cur) * facx, rct::size_yf(&v2d.cur) * facy)
    } else {
        ((rct::size_xf(&v2d.cur) / (1.0 + 2.0 * facx)) * facx, (rct::size_yf(&v2d.cur) / (1.0 + 2.0 * facy)) * facy)
    };
    // Around the pointer, when the zoom stays inside its limits.
    let in_limits = |v2d: &View2D, zoom: f32| {
        v2d.keepzoom & keepzoom::LIMITZOOM == 0 || (v2d.minzoom..=v2d.maxzoom).contains(&zoom)
    };
    if v2d.keepzoom & keepzoom::LOCKZOOM_X == 0 {
        if v2d.keepofs & keepofs::LOCKOFS_X != 0 && do_keepofs {
            v2d.cur.xmax -= 2.0 * dx;
        } else if v2d.keepofs & keepofs::KEEPOFS_X != 0 && do_keepofs {
            if v2d.align & align::NO_POS_X != 0 {
                v2d.cur.xmin += 2.0 * dx;
            } else {
                v2d.cur.xmax -= 2.0 * dx;
            }
        } else {
            v2d.cur.xmin += dx;
            v2d.cur.xmax -= dx;
            let zoomx = (rct::size_x(&v2d.mask) + 1) as f32 / rct::size_xf(&v2d.cur);
            if vzd.zoom_to_mouse_pos && in_limits(&*v2d, zoomx) {
                let mval_fac = (vzd.mx_2d - cur_old.xmin) / rct::size_xf(&cur_old);
                let ofs = mval_fac * dx - (1.0 - mval_fac) * dx;
                v2d.cur.xmin += ofs;
                v2d.cur.xmax += ofs;
            }
        }
    }
    if v2d.keepzoom & keepzoom::LOCKZOOM_Y == 0 {
        if v2d.keepofs & keepofs::LOCKOFS_Y != 0 && do_keepofs {
            v2d.cur.ymax -= 2.0 * dy;
        } else if v2d.keepofs & keepofs::KEEPOFS_Y != 0 && do_keepofs {
            if v2d.align & align::NO_POS_Y != 0 {
                v2d.cur.ymin += 2.0 * dy;
            } else {
                v2d.cur.ymax -= 2.0 * dy;
            }
        } else {
            v2d.cur.ymin += dy;
            v2d.cur.ymax -= dy;
            let zoomy = (rct::size_y(&v2d.mask) + 1) as f32 / rct::size_yf(&v2d.cur);
            if vzd.zoom_to_mouse_pos && in_limits(&*v2d, zoomy) {
                let mval_fac = (vzd.my_2d - cur_old.ymin) / rct::size_yf(&cur_old);
                let ofs = mval_fac * dy - (1.0 - mval_fac) * dy;
                v2d.cur.ymin += ofs;
                v2d.cur.ymax += ofs;
            }
        }
    }
    cur_rect_changed(ctx, t, missing);
    snap_after_zoom(ctx, t, snap_test, missing);
    if let Some(r) = region_mut(ctx, t) {
        r.tag_redraw_no_rebuild();
    }
    sync(ctx, t, LOCK_COPY);
}

/// `view_zoomstep_exit`.
fn zoomstep_exit(ctx: &mut Context, t: Target, missing: &mut Vec<&'static str>) {
    if !matches!(spacetype(ctx, t), st::GRAPH | st::ACTION) {
        missing.push("view2d_zoom_cache_reset");
    }
    if let Some(r) = region_mut(ctx, t) {
        r.v2d.flag &= !flag::IS_NAVIGATING;
    }
}

/// `view_zoomin_exec` / `view_zoomout_exec` with the factors of [`zoomstep_factors`]; `vzd` is
/// what an invoke set up (zoom about the pointer).
pub fn zoomstep_exec(
    ctx: &mut Context,
    t: Target,
    vzd: Option<ZoomData>,
    fac: [f32; 2],
    missing: &mut Vec<&'static str>,
) -> i32 {
    let vzd = vzd.unwrap_or_else(|| zoom_init(ctx, t));
    zoomstep_apply(ctx, t, &vzd, fac[0], fac[1], missing);
    zoomstep_exit(ctx, t, missing);
    status::FINISHED
}

/// `view_zoomin_invoke` / `view_zoomout_invoke`: with "Zoom to Mouse Position", about the pointer
/// (`mval`, in the region).
pub fn zoomstep_invoke(
    ctx: &mut Context,
    t: Target,
    mval: [i32; 2],
    fac: [f32; 2],
    missing: &mut Vec<&'static str>,
) -> i32 {
    let mut vzd = zoom_init(ctx, t);
    if ctx.user.uiflag & crate::space_view3d::view3d_navigate::USER_ZOOM_TO_MOUSEPOS != 0
        && let Some(r) = region(ctx, t)
    {
        vzd.mx_2d = view2d::region_to_view_x(&r.v2d, mval[0] as f32);
        vzd.my_2d = view2d::region_to_view_y(&r.v2d, mval[1] as f32);
        vzd.zoom_to_mouse_pos = true;
    }
    zoomstep_exec(ctx, t, Some(vzd), fac, missing)
}

/// `view_zoomdrag_exec`: a zoom by `deltax`, `deltay` pixels (unscaled) at each side.
pub fn zoomdrag_exec(
    ctx: &mut Context,
    t: Target,
    delta: [f32; 2],
    use_cursor_init: bool,
    missing: &mut Vec<&'static str>,
) -> i32 {
    let vzd = zoom_init(ctx, t);
    zoomdrag_apply(ctx, t, &vzd, delta, use_cursor_init, missing);
    missing.push("view2d_zoom_cache_reset");
    if let Some(r) = region_mut(ctx, t) {
        r.v2d.flag &= !flag::IS_NAVIGATING;
    }
    status::FINISHED
}

/// `view_zoomdrag_apply`, without the continuous zoom's timer (the drag isn't here yet).
fn zoomdrag_apply(
    ctx: &mut Context,
    t: Target,
    vzd: &ZoomData,
    delta: [f32; 2],
    use_cursor_init: bool,
    missing: &mut Vec<&'static str>,
) {
    let snap_test = snap_size_test(ctx, t);
    let zoom_to_pos = use_cursor_init && vzd.zoom_to_mouse_pos;
    let (dx, dy) = (delta[0] / ctx.user.scale_factor, delta[1] / ctx.user.scale_factor);
    let Some(r) = region_mut(ctx, t) else { return };
    let v2d = &mut r.v2d;
    if v2d.keepzoom & keepzoom::LOCKZOOM_X == 0 {
        if v2d.keepofs & keepofs::LOCKOFS_X != 0 {
            v2d.cur.xmax -= 2.0 * dx;
        } else if zoom_to_pos {
            let mval_fac = (vzd.mx_2d - v2d.cur.xmin) / rct::size_xf(&v2d.cur);
            let ofs = mval_fac * dx - (1.0 - mval_fac) * dx;
            v2d.cur.xmin += ofs + dx;
            v2d.cur.xmax += ofs - dx;
        } else {
            v2d.cur.xmin += dx;
            v2d.cur.xmax -= dx;
        }
    }
    if v2d.keepzoom & keepzoom::LOCKZOOM_Y == 0 {
        if v2d.keepofs & keepofs::LOCKOFS_Y != 0 {
            v2d.cur.ymax -= 2.0 * dy;
        } else if zoom_to_pos {
            let mval_fac = (vzd.my_2d - v2d.cur.ymin) / rct::size_yf(&v2d.cur);
            let ofs = mval_fac * dy - (1.0 - mval_fac) * dy;
            v2d.cur.ymin += ofs + dy;
            v2d.cur.ymax += ofs - dy;
        } else {
            v2d.cur.ymin += dy;
            v2d.cur.ymax -= dy;
        }
    }
    cur_rect_changed(ctx, t, missing);
    snap_after_zoom(ctx, t, snap_test, missing);
    if let Some(r) = region_mut(ctx, t) {
        r.tag_redraw_no_rebuild();
    }
    sync(ctx, t, LOCK_COPY);
}

/// `reset_exec`: a zoom of 1, placed by the view's alignment (`panelzoom` of the interface's
/// style), and the category tabs scrolled back.
pub fn reset_exec(ctx: &mut Context, t: Target, panelzoom: f32, missing: &mut Vec<&'static str>) -> i32 {
    let snap_test = snap_size_test(ctx, t);
    let Some(r) = region_mut(ctx, t) else { return status::CANCELLED };
    r.category_scroll = 0;
    let v2d = &mut r.v2d;
    let winx = (rct::size_x(&v2d.mask) + 1) as f32;
    let winy = (rct::size_y(&v2d.mask) + 1) as f32;
    v2d.cur.xmax = v2d.cur.xmin + winx;
    v2d.cur.ymax = v2d.cur.ymin + winy;
    let al = v2d.align;
    let on = |f: i16| al & f != 0;
    if on(align::NO_POS_X) && !on(align::NO_NEG_X) {
        (v2d.cur.xmin, v2d.cur.xmax) = (-winx * panelzoom, 0.0);
    } else if on(align::NO_NEG_X) && !on(align::NO_POS_X) {
        (v2d.cur.xmin, v2d.cur.xmax) = (0.0, winx * panelzoom);
    }
    if on(align::NO_POS_Y) && !on(align::NO_NEG_Y) {
        (v2d.cur.ymin, v2d.cur.ymax) = (-winy * panelzoom, 0.0);
    } else if on(align::NO_NEG_Y) && !on(align::NO_POS_Y) {
        (v2d.cur.ymin, v2d.cur.ymax) = (0.0, winy * panelzoom);
    }
    cur_rect_changed(ctx, t, missing);
    snap_after_zoom(ctx, t, snap_test, missing);
    if let Some(r) = region_mut(ctx, t) {
        r.tag_redraw();
    }
    sync(ctx, t, LOCK_COPY);
    missing.push("view2d_zoom_cache_reset");
    status::FINISHED
}
