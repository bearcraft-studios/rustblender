// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! The 3D view's navigation by dragging: rotate, move, zoom and dolly. Each is a modal operator
//! that follows the pointer until the button that started it is let go (or its modal key map
//! confirms, cancels or switches to another of them).
//!
//! Ported from editors/space_view3d/view3d_navigate.cc (`viewops_flag_from_prefs`,
//! `ViewOpsData::init_navigation`, `state_backup`, `state_restore`, `end_navigation`,
//! `view3d_navigate_event`, `view3d_navigate_modal_fn`, `calctrackballvec`,
//! `viewrotate_apply_dyn_ofs`, `viewmove_apply`, the polls), view3d_navigate_view_rotate.cc,
//! view3d_navigate_view_move.cc, view3d_navigate_view_zoom.cc and view3d_navigate_view_dolly.cc
//! (invoke and modal), view3d_utils.cc (`ED_view3d_persp_ensure`) and view3d_project.cc
//! (`ED_view3d_calc_zfac`, `ED_view3d_win_to_delta`) (v5.3.1).
//!
//! The matrices these read (`persmat`, `winmat`, `viewinv`) are the ones the last drawing left,
//! as in Blender: the window calls [`super::view3d_navigate::update_viewmat`] before each frame.
//!
//! Waiting for other parts, each logged "not ported: <name>" through the context:
//! - depth navigation (`USER_DEPTH_NAVIGATE`, needs the depth buffer), zoom and dolly to the
//!   mouse position, orbiting about the last centre when nothing is selected;
//! - camera views (the camera frame's pan and zoom, camera lock, `RV3D_FLIP_X`), quad view sync,
//!   the offset lock (`ofs_lock`);
//! - auto-keying of a locked camera (`ED_view3d_camera_lock_autokey`).

use super::view3d_navigate::{
    RV3D_BOXVIEW, RV3D_CAMOB, RV3D_LOCK_LOCATION, RV3D_LOCK_ROTATION, RV3D_LOCK_ZOOM_AND_DOLLY, RV3D_NAVIGATING,
    RV3D_PERSP, RV3D_VIEW_USER, USER_AUTOPERSP, USER_ORBIT_SELECTION, USER_TRACKBALL, USER_ZOOM_TO_MOUSEPOS,
    View3dContext, dist_soft_min, lock_flags, orbit_apply_dyn_ofs, orbit_center, quat_from_axis_view,
    quat_to_axis_view, view_is_axis,
};
use super::view3d_navigate_smoothview::smooth_view_force_finish;
use blenlib::Float3;
use blenlib::eigen_inverse::invert_m4;
use blenlib::math_rotation::{
    Quat, angle_wrap_rad, axis_angle_to_quat, conjugate_qt, mul_qt, mul_qt_v3, normalize_qt,
    rotation_between_vecs_to_quat, vec_to_quat,
};
use blenlib::math_vector::{angle_normalized_v3v3, angle_v3v3};
use dna::RegionView3D;
use windowmanager::event::Event;
use windowmanager::event_types::{
    EVT_ESCKEY, EVT_MODAL_MAP, EventType, KM_PRESS, KM_RELEASE, MOUSEMOVE, MOUSEPAN, MOUSEROTATE, MOUSEZOOM, TIMER,
};
use windowmanager::operator::status;
use windowmanager::timer::TimerId;

/// The modal key maps' values (`VIEW_MODAL_*`, `VIEWROT_MODAL_*`).
pub const VIEW_MODAL_CANCEL: i16 = 0;
pub const VIEW_MODAL_CONFIRM: i16 = 1;
pub const VIEWROT_MODAL_AXIS_SNAP_ENABLE: i16 = 2;
pub const VIEWROT_MODAL_AXIS_SNAP_DISABLE: i16 = 3;
pub const VIEWROT_MODAL_SWITCH_ZOOM: i16 = 4;
pub const VIEWROT_MODAL_SWITCH_MOVE: i16 = 5;
pub const VIEWROT_MODAL_SWITCH_ROTATE: i16 = 6;

/// `UserDef.uiflag`.
const USER_DEPTH_NAVIGATE: u32 = 1 << 15;
const USER_ZOOM_INVERT: u32 = 1 << 25;
const USER_ZOOM_HORIZ: u32 = 1 << 26;
/// `eViewZoom_Style` (`UserDef.viewzoom`).
const USER_ZOOM_CONTINUE: u8 = 0;
const USER_ZOOM_SCALE: u8 = 1;
/// `V3D_OP_TRACKBALLSIZE`.
const V3D_OP_TRACKBALLSIZE: f32 = 1.1;
/// `OB_POSY`, `OB_NEGZ` (`vec_to_quat`'s axes).
const OB_POSY: i16 = 1;
const OB_NEGZ: i16 = 5;

/// `eViewOpsFlag`.
pub mod viewops_flag {
    pub const ORBIT_SELECT: u8 = 1 << 0;
    pub const DEPTH_NAVIGATE: u8 = 1 << 1;
    pub const ZOOM_TO_MOUSE: u8 = 1 << 2;
    pub const PERSP_ENSURE: u8 = 1 << 3;
    pub const INIT_ZFAC: u8 = 1 << 4;
}
use viewops_flag::{DEPTH_NAVIGATE, INIT_ZFAC, ORBIT_SELECT, PERSP_ENSURE, ZOOM_TO_MOUSE};

/// `ViewOpsType`: which of the dragging navigations runs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NavType {
    Rotate,
    Move,
    Zoom,
    Dolly,
}

impl NavType {
    /// `ViewOpsType::flag`.
    #[must_use]
    pub fn flag(self) -> u8 {
        match self {
            NavType::Rotate => DEPTH_NAVIGATE | PERSP_ENSURE | ORBIT_SELECT,
            NavType::Move => DEPTH_NAVIGATE | INIT_ZFAC,
            NavType::Zoom | NavType::Dolly => DEPTH_NAVIGATE | ZOOM_TO_MOUSE,
        }
    }

    /// `ViewOpsType::idname`, in Python's spelling.
    #[must_use]
    pub fn idname(self) -> &'static str {
        match self {
            NavType::Rotate => "view3d.rotate",
            NavType::Move => "view3d.move",
            NavType::Zoom => "view3d.zoom",
            NavType::Dolly => "view3d.dolly",
        }
    }
}

/// `eV3D_OpEvent`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OpEvent {
    Pass,
    Apply,
    Confirm,
    Cancel,
}

/// `ViewOpsData::init`: the view as it was when the navigation began.
#[derive(Clone, Copy, Debug, Default)]
struct Init {
    ofs: Float3,
    ofs_lock: [f32; 2],
    camdx: f32,
    camdy: f32,
    camzoom: f32,
    camroll: f32,
    dist: f32,
    quat: Quat,
    persp: u8,
    view: u8,
    view_axis_roll: u8,
    zfac: f32,
    persp_with_auto_persp_applied: u8,
    event_type: EventType,
    event_xy: [i32; 2],
    event_xy_offset: [i32; 2],
    mousevec: Float3,
    trackvec: Float3,
}

/// `ViewOpsData`: what a running navigation keeps between events (the operator's customdata).
#[derive(Clone, Debug)]
pub struct ViewOpsData {
    pub nav_type: NavType,
    init: Init,
    prev_xy: [i32; 2],
    curr_viewquat: Quat,
    reverse: f32,
    pub axis_snap: bool,
    use_dyn_ofs: bool,
    dyn_ofs: Float3,
    pub viewops_flag: u8,
    /// The operator's "use_cursor_init", kept when it switches to another navigation.
    use_cursor_init: bool,
    /// The "Continue" zoom's timer (`ViewOpsData::timer`) and when it last applied
    /// (`prev.time`).
    timer: Option<TimerId>,
    prev_time: f64,
}

/// `viewops_flag_from_prefs`.
#[must_use]
pub fn viewops_flag_from_prefs(uiflag: u32) -> u8 {
    let mut flag = INIT_ZFAC | PERSP_ENSURE;
    if uiflag & USER_ORBIT_SELECTION != 0 {
        flag |= ORBIT_SELECT;
    }
    if uiflag & USER_DEPTH_NAVIGATE != 0 {
        flag |= DEPTH_NAVIGATE;
    }
    if uiflag & USER_ZOOM_TO_MOUSEPOS != 0 {
        flag |= ZOOM_TO_MOUSE;
    }
    flag
}

/// `rcti` as `[xmin, xmax, ymin, ymax]`: `BLI_rcti_cent_x`, `BLI_rcti_cent_y`.
fn rct_cent(r: [i32; 4]) -> [i32; 2] {
    [(r[0] + r[1]) / 2, (r[2] + r[3]) / 2]
}

/// `calctrackballvec`: a point of the region on a virtual ball under it.
#[must_use]
pub fn calctrackballvec(winrct: [i32; 4], xy: [i32; 2]) -> Float3 {
    let radius = V3D_OP_TRACKBALLSIZE;
    let t = radius / std::f32::consts::SQRT_2;
    let size = [(winrct[1] - winrct[0]) as f32, (winrct[3] - winrct[2]) as f32];
    let size_min = size[0].min(size[1]);
    let aspect = [size_min / size[0], size_min / size[1]];
    let cent = rct_cent(winrct);
    let x = (f64::from(xy[0] - cent[0]) / (f64::from(size[0] * aspect[0]) / 2.0)) as f32;
    let y = (f64::from(xy[1] - cent[1]) / (f64::from(size[1] * aspect[1]) / 2.0)) as f32;
    let d = (x * x + y * y).sqrt();
    let z = if d < t { (radius * radius - d * d).sqrt() } else { t * t / d };
    [x, y, z]
}

/// `ED_view3d_calc_zfac`: the depth factor of a point, for turning pixels into distances.
#[must_use]
pub fn calc_zfac(persmat: &[[f32; 4]; 4], co: Float3) -> f32 {
    let mut zfac = persmat[0][3] * co[0] + persmat[1][3] * co[1] + persmat[2][3] * co[2] + persmat[3][3];
    if zfac < 1.0e-6 && zfac > -1.0e-6 {
        zfac = 1.0;
    }
    if zfac < 0.0 { -zfac } else { zfac }
}

/// `ED_view3d_win_to_delta`: a move of the pointer in pixels as a move in the world at `zfac`.
#[must_use]
pub fn win_to_delta(rv3d: &RegionView3D, winx: i32, winy: i32, xy_delta: [f32; 2], zfac: f32, precise: bool) -> Float3 {
    let dx = 2.0 * xy_delta[0] * zfac / winx as f32;
    let dy = 2.0 * xy_delta[1] * zfac / winy as f32;
    if precise {
        // Fix for operators that need more precision (Blender's #103499).
        let Some(wininv) = invert_m4(&rv3d.winmat) else { return [0.0; 3] };
        let r = [
            wininv[0][0] * dx + wininv[1][0] * dy,
            wininv[0][1] * dx + wininv[1][1] * dy,
            wininv[0][2] * dx + wininv[1][2] * dy,
        ];
        let m = &rv3d.viewinv;
        [0, 1, 2].map(|j| {
            let c = |i: usize| m.get(i).and_then(|col| col.get(j)).copied().unwrap_or(0.0);
            c(0) * r[0] + c(1) * r[1] + c(2) * r[2]
        })
    } else {
        let p = &rv3d.persinv;
        [p[0][0] * dx + p[1][0] * dy, p[0][1] * dx + p[1][1] * dy, p[0][2] * dx + p[1][2] * dy]
    }
}

/// The locks `view3d_navigation_poll_impl` checks for `view3d_rotation_poll`, `view3d_location_poll`, `view3d_zoom_or_dolly_poll`,
/// `view3d_zoom_or_dolly_or_rotation_poll`.
#[must_use]
pub fn poll_lock(nav_type: NavType) -> u8 {
    match nav_type {
        NavType::Rotate => RV3D_LOCK_ROTATION,
        NavType::Move => RV3D_LOCK_LOCATION,
        NavType::Zoom => RV3D_LOCK_ZOOM_AND_DOLLY,
        NavType::Dolly => RV3D_LOCK_ZOOM_AND_DOLLY | RV3D_LOCK_ROTATION,
    }
}

impl ViewOpsData {
    /// `viewops_data_create` (`ViewOpsData::init_navigation`): the view saved, perspective
    /// ensured, the pivot, depth factor and trackball point of the event. `None` without a 3D view.
    pub fn init_navigation<C: View3dContext>(
        ctx: &mut C,
        e: Option<&Event>,
        nav_type: NavType,
        use_cursor_init: bool,
    ) -> Option<ViewOpsData> {
        let uiflag = ctx.userdef().uiflag;
        let autopersp = uiflag & USER_AUTOPERSP != 0;
        let mut flag = nav_type.flag() & viewops_flag_from_prefs(uiflag);
        if !use_cursor_init {
            flag &= !(DEPTH_NAVIGATE | ZOOM_TO_MOUSE);
        }
        // `navigate_pivot_get`.
        let mut pivot = None;
        if flag & (DEPTH_NAVIGATE | ORBIT_SELECT) != 0 {
            if flag & ORBIT_SELECT != 0 {
                pivot = orbit_center(ctx);
            }
            if pivot.is_none() {
                ctx.not_ported(if flag & DEPTH_NAVIGATE != 0 {
                    "depth navigation (ED_view3d_autodist)"
                } else {
                    "orbit about the last centre (V3D_RUNTIME_OFS_LAST_CENTER_IS_VALID)"
                });
            }
            flag &= !(DEPTH_NAVIGATE | ORBIT_SELECT);
            if pivot.is_some() {
                flag |= ORBIT_SELECT;
            }
        }
        let mut missing = Vec::new();
        let v = ctx.view3d()?;
        let camera_lock = v.has_camera && v.lock_camera && v.rv3d.persp == RV3D_CAMOB;
        let (winrct, rv3d) = (v.winrct, v.rv3d);
        if camera_lock {
            missing.push("camera lock (ED_view3d_camera_lock_init)");
        }
        // `state_backup`.
        let mut init = Init {
            ofs: rv3d.ofs,
            ofs_lock: rv3d.ofs_lock,
            camdx: rv3d.camdx,
            camdy: rv3d.camdy,
            camzoom: rv3d.camzoom,
            camroll: rv3d.camroll,
            dist: rv3d.dist,
            quat: rv3d.viewquat,
            persp: rv3d.persp,
            view: rv3d.view,
            view_axis_roll: rv3d.view_axis_roll,
            ..Init::default()
        };
        // `ED_view3d_persp_ensure`.
        let mut redraw = false;
        if flag & PERSP_ENSURE != 0 && !camera_lock && rv3d.persp != RV3D_PERSP {
            if rv3d.persp == RV3D_CAMOB {
                missing.push("leaving the camera view (ED_view3d_persp_switch_from_camera)");
            } else if autopersp && view_is_axis(rv3d.view) {
                rv3d.persp = RV3D_PERSP;
                redraw = true;
            }
        }
        let mut vod = ViewOpsData {
            nav_type,
            init,
            prev_xy: [0; 2],
            curr_viewquat: rv3d.viewquat,
            reverse: 1.0,
            axis_snap: false,
            use_dyn_ofs: false,
            dyn_ofs: [0.0; 3],
            viewops_flag: flag,
            use_cursor_init,
            timer: None,
            prev_time: 0.0,
        };
        if let Some(p) = pivot {
            vod.dyn_ofs = p.map(|x| -x);
            vod.use_dyn_ofs = true;
            init.dist = rv3d.dist;
            init.ofs = rv3d.ofs;
        }
        if flag & INIT_ZFAC != 0 {
            init.zfac = calc_zfac(&rv3d.persmat, rv3d.ofs.map(|x| -x));
        }
        init.persp_with_auto_persp_applied = rv3d.persp;
        if let Some(e) = e {
            init.event_type = e.kind;
            init.event_xy = e.xy;
            vod.prev_xy = e.xy;
            if !use_cursor_init {
                let cent = rct_cent(winrct);
                init.event_xy_offset = [cent[0] - e.xy[0], cent[1] - e.xy[1]];
            }
            // `ED_view3d_win_to_vector` is only read by dolly to the mouse position.
            let xy = [e.xy[0] + init.event_xy_offset[0], e.xy[1] + init.event_xy_offset[1]];
            init.trackvec = calctrackballvec(winrct, xy);
        }
        if rv3d.persmat[2][1] < 0.0 {
            vod.reverse = -1.0;
        }
        rv3d.rflag |= RV3D_NAVIGATING;
        vod.init = init;
        for m in missing {
            ctx.not_ported(m);
        }
        if redraw {
            ctx.tag_redraw();
        }
        Some(vod)
    }

    /// `ViewOpsData::end_navigation` (`viewops_data_free`).
    pub fn end_navigation<C: View3dContext>(&self, ctx: &mut C) {
        if let Some(v) = ctx.view3d() {
            v.rv3d.rflag &= !RV3D_NAVIGATING;
        }
        if let Some(t) = self.timer {
            ctx.timer_remove(t);
        }
        ctx.tag_redraw();
    }

    /// `ViewOpsData::state_restore`: the view as it was when the navigation began.
    pub fn state_restore<C: View3dContext>(&self, ctx: &mut C) {
        let Some(v) = ctx.view3d() else { return };
        let (i, rv3d) = (&self.init, v.rv3d);
        rv3d.ofs = i.ofs;
        rv3d.camdx = i.camdx;
        rv3d.camdy = i.camdy;
        rv3d.ofs_lock = i.ofs_lock;
        rv3d.camzoom = i.camzoom;
        rv3d.dist = i.dist;
        rv3d.viewquat = i.quat;
        rv3d.camroll = i.camroll;
        rv3d.persp = i.persp;
        rv3d.view = i.view;
        rv3d.view_axis_roll = i.view_axis_roll;
        let boxview = lock_flags(rv3d) & RV3D_BOXVIEW != 0;
        if boxview {
            ctx.not_ported("quad view sync (view3d_boxview_sync)");
        }
    }

    /// `viewrotate_apply_dyn_ofs`.
    fn apply_dyn_ofs(&self, rv3d: &mut RegionView3D, viewquat_new: Quat) {
        if self.use_dyn_ofs {
            rv3d.ofs = orbit_apply_dyn_ofs(self.init.ofs, self.init.quat, viewquat_new, self.dyn_ofs);
        }
    }
}

/// `view3d_navigate_event`.
pub fn navigate_event(vod: &mut ViewOpsData, rv3d: &mut RegionView3D, e: &Event) -> OpEvent {
    if e.kind == EVT_MODAL_MAP {
        match e.val {
            VIEW_MODAL_CANCEL => return OpEvent::Cancel,
            VIEW_MODAL_CONFIRM => return OpEvent::Confirm,
            VIEWROT_MODAL_AXIS_SNAP_ENABLE => {
                vod.axis_snap = true;
                return OpEvent::Apply;
            }
            VIEWROT_MODAL_AXIS_SNAP_DISABLE => {
                rv3d.persp = vod.init.persp_with_auto_persp_applied;
                vod.axis_snap = false;
                return OpEvent::Apply;
            }
            VIEWROT_MODAL_SWITCH_ZOOM | VIEWROT_MODAL_SWITCH_MOVE | VIEWROT_MODAL_SWITCH_ROTATE => {
                let new = match e.val {
                    VIEWROT_MODAL_SWITCH_ZOOM => NavType::Zoom,
                    VIEWROT_MODAL_SWITCH_MOVE => NavType::Move,
                    _ => NavType::Rotate,
                };
                if new != vod.nav_type {
                    vod.nav_type = new;
                    return OpEvent::Apply;
                }
            }
            _ => {}
        }
    } else {
        // The "Continue" zoom's timer.
        if e.kind == TIMER && e.timer.is_some() && e.timer == vod.timer {
            return OpEvent::Apply;
        }
        if e.kind == MOUSEMOVE {
            return OpEvent::Apply;
        }
        if e.kind == vod.init.event_type && e.val == KM_RELEASE {
            return OpEvent::Confirm;
        }
        if e.kind == EVT_ESCKEY && e.val == KM_PRESS {
            return OpEvent::Cancel;
        }
    }
    OpEvent::Pass
}

/// `viewrotate_apply_snap`: the view turned to the nearest axis view, within 15 degrees.
fn viewrotate_apply_snap(vod: &ViewOpsData, rv3d: &mut RegionView3D, autopersp: bool) {
    let axis_limit = (45.0f32 / 3.0).to_radians();
    let zaxis = normalize_v3(mul_qt_v3(conjugate_qt(vod.curr_viewquat), [0.0, 0.0, 1.0]));
    let mut zaxis_best = None;
    for x in -1i8..2 {
        for y in -1i8..2 {
            for z in -1i8..2 {
                if x != 0 || y != 0 || z != 0 {
                    let test = normalize_v3([f32::from(x), f32::from(y), f32::from(z)]);
                    if angle_normalized_v3v3(test, zaxis) < axis_limit {
                        zaxis_best = Some(test);
                    }
                }
            }
        }
    }
    let Some(zaxis_best) = zaxis_best else {
        if autopersp {
            rv3d.persp = vod.init.persp_with_auto_persp_applied;
        }
        return;
    };
    let align = normalize_qt(rotation_between_vecs_to_quat(zaxis_best, zaxis));
    let viewquat_align = normalize_qt(mul_qt(vod.curr_viewquat, align));
    let viewquat_align_inv = conjugate_qt(viewquat_align);
    let quat_snap = conjugate_qt(normalize_qt(vec_to_quat(zaxis_best, OB_NEGZ, OB_POSY)));
    let mut best_angle = axis_limit;
    let mut quat_best = None;
    for j in 0..8u8 {
        let roll = normalize_qt(axis_angle_to_quat(zaxis_best, f32::from(j) * 45.0f32.to_radians()));
        let quat_final = normalize_qt(mul_qt(quat_snap, roll));
        let xaxis1 = mul_qt_v3(viewquat_align_inv, [1.0, 0.0, 0.0]);
        let xaxis2 = mul_qt_v3(conjugate_qt(quat_final), [1.0, 0.0, 0.0]);
        let angle = angle_v3v3(xaxis1, xaxis2);
        if angle <= best_angle {
            best_angle = angle;
            quat_best = Some(quat_final);
        }
    }
    let quat = match quat_best {
        // `ED_view3d_quat_to_axis_view_and_reset_quat`.
        Some(q) => match quat_to_axis_view(q, 0.01) {
            Some((view, roll)) => {
                (rv3d.view, rv3d.view_axis_roll) = (view, roll);
                quat_from_axis_view(view, roll).unwrap_or(q)
            }
            None => {
                (rv3d.view, rv3d.view_axis_roll) = (RV3D_VIEW_USER, 0);
                q
            }
        },
        None => viewquat_align,
    };
    rv3d.viewquat = quat;
    vod.apply_dyn_ofs(rv3d, quat);
    if autopersp && view_is_axis(rv3d.view) && rv3d.persp == RV3D_PERSP {
        rv3d.persp = super::view3d_navigate::RV3D_ORTHO;
    }
}

fn normalize_v3(v: Float3) -> Float3 {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 0.0 { v.map(|x| x / len) } else { v }
}

fn interp_v3(a: Float3, b: Float3, t: f32) -> Float3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// `viewrotate_apply`: turntable (about the world's Z, then the view's X) or trackball.
pub fn viewrotate_apply<C: View3dContext>(ctx: &mut C, vod: &mut ViewOpsData, xy: [i32; 2]) {
    let user = ctx.userdef();
    let (uflag, autopersp) = (user.flag, user.uiflag & USER_AUTOPERSP != 0);
    let scale = if user.scale_factor > 0.0 { user.scale_factor } else { 1.0 };
    let (turntable, trackball) = (user.view_rotate_sensitivity_turntable, user.view_rotate_sensitivity_trackball);
    let Some(v) = ctx.view3d() else { return };
    let (winrct, rv3d) = (v.winrct, v.rv3d);
    rv3d.view = RV3D_VIEW_USER;
    if uflag & USER_TRACKBALL != 0 {
        let offset = [xy[0] + vod.init.event_xy_offset[0], xy[1] + vod.init.event_xy_offset[1]];
        let newvec = calctrackballvec(winrct, offset);
        let t = vod.init.trackvec;
        let dvec = [newvec[0] - t[0], newvec[1] - t[1], newvec[2] - t[2]];
        let len = (dvec[0] * dvec[0] + dvec[1] * dvec[1] + dvec[2] * dvec[2]).sqrt();
        let angle = angle_wrap_rad(len / (2.0 * V3D_OP_TRACKBALLSIZE) * std::f32::consts::PI * trackball);
        let axis = [
            t[1] * newvec[2] - t[2] * newvec[1],
            t[2] * newvec[0] - t[0] * newvec[2],
            t[0] * newvec[1] - t[1] * newvec[0],
        ];
        vod.curr_viewquat = mul_qt(axis_angle_to_quat(axis, angle), vod.init.quat);
    } else {
        let zvec_global = [0.0, 0.0, 1.0];
        let sensitivity = turntable / scale;
        // The columns of the rotation's inverse: the view's axes in the world.
        let m_inv0 = mul_qt_v3(conjugate_qt(vod.curr_viewquat), [1.0, 0.0, 0.0]);
        let m_inv2 = mul_qt_v3(conjugate_qt(vod.curr_viewquat), [0.0, 0.0, 1.0]);
        let d = [m_inv2[0], m_inv2[1], m_inv2[2] - 1.0];
        let xaxis = if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] > 0.001 {
            // Turn about the view's X axis kept level with the ground, eased towards the view's own
            // X near the poles.
            let mut xaxis = [-m_inv2[1], m_inv2[0], 0.0];
            if xaxis[0] * m_inv0[0] + xaxis[1] * m_inv0[1] + xaxis[2] * m_inv0[2] < 0.0 {
                xaxis = xaxis.map(|x| -x);
            }
            let mut fac = angle_normalized_v3v3(zvec_global, m_inv2) / std::f32::consts::PI;
            fac = (fac - 0.5).abs() * 2.0;
            interp_v3(xaxis, m_inv0, fac * fac)
        } else {
            m_inv0
        };
        let quat_local_x = axis_angle_to_quat(xaxis, sensitivity * -((xy[1] - vod.prev_xy[1]) as f32));
        let quat_local_x = mul_qt(vod.curr_viewquat, quat_local_x);
        let quat_global_z = axis_angle_z(sensitivity * vod.reverse * (xy[0] - vod.prev_xy[0]) as f32);
        vod.curr_viewquat = mul_qt(quat_local_x, quat_global_z);
        vod.apply_dyn_ofs(rv3d, vod.curr_viewquat);
    }
    if uflag & USER_TRACKBALL != 0 {
        vod.apply_dyn_ofs(rv3d, vod.curr_viewquat);
    }
    vod.curr_viewquat = normalize_qt(vod.curr_viewquat);
    rv3d.viewquat = vod.curr_viewquat;
    if vod.axis_snap {
        viewrotate_apply_snap(vod, rv3d, autopersp);
    }
    vod.prev_xy = xy;
    ctx.tag_redraw();
}

/// `axis_angle_to_quat_single(q, 'Z', angle)`.
fn axis_angle_z(angle: f32) -> Quat {
    let (s, c) = (angle * 0.5).sin_cos();
    [c, 0.0, 0.0, s]
}

/// `viewmove_apply`: the view's centre follows the pointer at the depth it started at.
pub fn viewmove_apply<C: View3dContext>(ctx: &mut C, vod: &mut ViewOpsData, xy: [i32; 2]) {
    let event_ofs = [(vod.prev_xy[0] - xy[0]) as f32, (vod.prev_xy[1] - xy[1]) as f32];
    let mut missing = None;
    if let Some(v) = ctx.view3d() {
        let (winx, winy, rv3d) = (v.winx, v.winy, v.rv3d);
        if rv3d.persp == RV3D_CAMOB && !(v.has_camera && v.lock_camera) {
            missing = Some("panning the camera frame (ED_view3d_camera_view_pan)");
        } else {
            let dvec = win_to_delta(rv3d, winx, winy, event_ofs, vod.init.zfac, true);
            for (o, d) in rv3d.ofs.iter_mut().zip(dvec) {
                *o -= d;
            }
            if lock_flags(rv3d) & RV3D_BOXVIEW != 0 {
                missing = Some("quad view sync (view3d_boxview_sync)");
            }
        }
    }
    if let Some(m) = missing {
        ctx.not_ported(m);
    }
    vod.prev_xy = xy;
    ctx.tag_redraw();
}

/// `viewzoom_scale_value` (with `viewzoom_scale_value_offset`'s offset added by the caller).
#[allow(clippy::too_many_arguments)]
fn viewzoom_scale_value(
    winrct: [i32; 4],
    viewzoom: u8,
    uiflag: u32,
    scale: f32,
    zoom_invert: bool,
    xy_curr: [i32; 2],
    xy_init: [i32; 2],
    val: f32,
    val_orig: f32,
) -> f32 {
    if viewzoom == USER_ZOOM_SCALE {
        let ctr = rct_cent(winrct);
        let len = |p: [i32; 2]| (((p[0] - ctr[0]) as f32).powi(2) + ((p[1] - ctr[1]) as f32).powi(2)).sqrt();
        let len_new = 5.0 * scale + len(xy_curr) / scale;
        let len_old = 5.0 * scale + len(xy_init) / scale;
        val_orig * (len_old / len_new.max(1.0)) / val
    } else {
        // `USER_ZOOM_DOLLY` (the "Continue" style is answered by the caller).
        let (mut len_new, mut len_old) = (5.0 * scale, 5.0 * scale);
        if uiflag & USER_ZOOM_HORIZ != 0 {
            len_new += (winrct[1] - xy_curr[0]) as f32 / scale;
            len_old += (winrct[1] - xy_init[0]) as f32 / scale;
        } else {
            len_new += (winrct[3] - xy_curr[1]) as f32 / scale;
            len_old += (winrct[3] - xy_init[1]) as f32 / scale;
        }
        if zoom_invert {
            std::mem::swap(&mut len_new, &mut len_old);
        }
        val_orig * (2.0 * ((len_new / len_old.max(1.0)) - 1.0) + 1.0) / val
    }
}

/// `viewzoom_apply` (`viewzoom_apply_3d`): the distance scaled by how far the pointer moved.
pub fn viewzoom_apply<C: View3dContext>(
    ctx: &mut C,
    vod: &mut ViewOpsData,
    xy: [i32; 2],
    viewzoom: u8,
    zoom_invert: bool,
) {
    let now = ctx.time_now();
    let user = ctx.userdef();
    let uiflag = user.uiflag;
    let scale = if user.scale_factor > 0.0 { user.scale_factor } else { 1.0 };
    let zoom_to_pos = vod.viewops_flag & ZOOM_TO_MOUSE != 0;
    let mut missing = Vec::new();
    if let Some(v) = ctx.view3d() {
        let range = (dist_soft_min(&v, false), v.clip_end * 10.0);
        let (winrct, rv3d) = (v.winrct, v.rv3d);
        if rv3d.persp == RV3D_CAMOB && !(rv3d.is_persp != 0 && v.has_camera && v.lock_camera) {
            missing.push("zooming the camera frame (viewzoom_apply_camera)");
        } else {
            let o = vod.init.event_xy_offset;
            let curr = [xy[0] + o[0], xy[1] + o[1]];
            let init = [vod.init.event_xy[0] + o[0], vod.init.event_xy[1] + o[1]];
            let mut zfac = if viewzoom == USER_ZOOM_CONTINUE {
                // Zooms on while the pointer is away from where it began, faster the farther.
                let time_step = (now - vod.prev_time) as f32;
                let mut fac =
                    if uiflag & USER_ZOOM_HORIZ != 0 { (init[0] - curr[0]) as f32 } else { (init[1] - curr[1]) as f32 };
                fac /= scale;
                if zoom_invert {
                    fac = -fac;
                }
                vod.prev_time = now;
                1.0 + (fac / 20.0) * time_step
            } else {
                viewzoom_scale_value(winrct, viewzoom, uiflag, scale, zoom_invert, curr, init, rv3d.dist, vod.init.dist)
            };
            if zfac != 1.0 {
                zfac = zfac.clamp(range.0 / rv3d.dist, range.1 / rv3d.dist);
                if zoom_to_pos {
                    missing.push("zoom to the mouse position (view_zoom_to_window_xy_3d)");
                }
                rv3d.dist *= zfac;
            }
            rv3d.dist = rv3d.dist.clamp(range.0, range.1);
            if lock_flags(rv3d) & RV3D_BOXVIEW != 0 {
                missing.push("quad view sync (view3d_boxview_sync)");
            }
        }
    }
    for m in missing {
        ctx.not_ported(m);
    }
    ctx.tag_redraw();
}

/// `viewdolly_apply`: the view's centre moved along the view direction.
pub fn viewdolly_apply<C: View3dContext>(ctx: &mut C, vod: &ViewOpsData, xy: [i32; 2], zoom_invert: bool) {
    let uiflag = ctx.userdef().uiflag;
    let mut boxview = false;
    if let Some(v) = ctx.view3d() {
        let (winrct, rv3d) = (v.winrct, v.rv3d);
        let (mut len1, mut len2) = if uiflag & USER_ZOOM_HORIZ != 0 {
            ((winrct[1] - xy[0]) as f32 + 5.0, (winrct[1] - vod.init.event_xy[0]) as f32 + 5.0)
        } else {
            ((winrct[3] - xy[1]) as f32 + 5.0, (winrct[3] - vod.init.event_xy[1]) as f32 + 5.0)
        };
        if zoom_invert {
            std::mem::swap(&mut len1, &mut len2);
        }
        let zfac = 1.0 + (len1 - len2) * 0.01 * rv3d.dist;
        if zfac != 1.0 {
            // `view_dolly_to_vector_3d`.
            let (o, d) = (vod.init.ofs, vod.init.mousevec);
            for ((r, o), d) in rv3d.ofs.iter_mut().zip(o).zip(d) {
                *r = o + d * -(1.0 - zfac);
            }
        }
        boxview = lock_flags(rv3d) & RV3D_BOXVIEW != 0;
    }
    if boxview {
        ctx.not_ported("quad view sync (view3d_boxview_sync)");
    }
    ctx.tag_redraw();
}

/// The `apply_fn` of the navigation that runs (`viewrotate_modal_impl`, `viewmove_modal_impl`,
/// `viewzoom_modal_impl`).
fn apply_fn<C: View3dContext>(ctx: &mut C, vod: &mut ViewOpsData, code: OpEvent, xy: [i32; 2]) -> i32 {
    match code {
        OpEvent::Apply => {
            let user = ctx.userdef();
            let (viewzoom, invert) = (user.viewzoom, user.uiflag & USER_ZOOM_INVERT != 0);
            match vod.nav_type {
                NavType::Rotate => viewrotate_apply(ctx, vod, xy),
                NavType::Move => viewmove_apply(ctx, vod, xy),
                NavType::Zoom => viewzoom_apply(ctx, vod, xy, viewzoom, invert),
                NavType::Dolly => viewdolly_apply(ctx, vod, xy, invert),
            }
            status::RUNNING_MODAL
        }
        OpEvent::Confirm => status::FINISHED,
        OpEvent::Cancel => {
            vod.state_restore(ctx);
            status::CANCELLED
        }
        OpEvent::Pass => status::RUNNING_MODAL,
    }
}

/// `view3d_navigation_invoke_generic` past `init_navigation`: the `init_fn` of the navigation
/// (`viewrotate_invoke_impl`, `viewmove_invoke_impl`, `viewzoom_invoke_impl` without a delta).
fn init_fn<C: View3dContext>(ctx: &mut C, vod: &mut ViewOpsData, e: &Event) -> i32 {
    match vod.nav_type {
        NavType::Rotate if e.kind == MOUSEROTATE || e.kind == MOUSEPAN => {
            // Trackpad events aren't made by the window yet; `WM_EVENT_SCROLL_INVERT` likewise.
            viewrotate_apply(ctx, vod, e.prev_xy);
            status::FINISHED
        }
        NavType::Move if e.kind == MOUSEPAN => {
            let xy = [2 * e.xy[0] - e.prev_xy[0], 2 * e.xy[1] - e.prev_xy[1]];
            viewmove_apply(ctx, vod, xy);
            status::FINISHED
        }
        NavType::Zoom if e.kind == MOUSEZOOM || e.kind == MOUSEPAN => {
            let user = ctx.userdef();
            let (horiz, invert) = (user.uiflag & USER_ZOOM_HORIZ != 0, user.uiflag & USER_ZOOM_INVERT != 0);
            if horiz {
                vod.init.event_xy[0] = e.xy[0];
                vod.prev_xy[0] = e.xy[0];
            } else {
                vod.init.event_xy[1] += e.xy[0] - e.prev_xy[0];
                vod.prev_xy[1] = vod.init.event_xy[1];
            }
            viewzoom_apply(ctx, vod, e.prev_xy, 2, invert);
            status::FINISHED
        }
        NavType::Zoom => {
            if ctx.userdef().viewzoom == USER_ZOOM_CONTINUE {
                // Needs a timer to go on redrawing.
                vod.timer = ctx.timer_add(TIMER, 0.01);
                vod.prev_time = ctx.time_now();
            }
            status::RUNNING_MODAL
        }
        _ => status::RUNNING_MODAL,
    }
}

/// `view3d_navigate_invoke_impl` for rotate, move and zoom (zoom's steps with a "delta" go to
/// `view_zoom_exec` before this), and `viewdolly_invoke` past its delta: the navigation's data
/// when it keeps running (the caller adds the modal handler), else `None` and the result.
pub fn navigate_invoke<C: View3dContext>(
    ctx: &mut C,
    nav_type: NavType,
    e: &Event,
    use_cursor_init: bool,
) -> (i32, Option<ViewOpsData>) {
    let Some(mut vod) = ViewOpsData::init_navigation(ctx, Some(e), nav_type, use_cursor_init) else {
        return (status::CANCELLED, None);
    };
    smooth_view_force_finish(ctx);
    if nav_type == NavType::Dolly {
        // `viewdolly_invoke`: dolly works in perspective.
        let uiflag = ctx.userdef().uiflag;
        let mut missing = None;
        if let Some(v) = ctx.view3d() {
            let rv3d = v.rv3d;
            if rv3d.persp == RV3D_CAMOB {
                missing = Some("leaving the camera view (ED_view3d_persp_switch_from_camera)");
            } else {
                rv3d.persp = RV3D_PERSP;
            }
            if use_cursor_init && uiflag & USER_ZOOM_TO_MOUSEPOS != 0 {
                missing = Some("dolly to the mouse position (ED_view3d_win_to_vector)");
            } else {
                vod.init.mousevec = normalize_v3([-rv3d.viewinv[2][0], -rv3d.viewinv[2][1], -rv3d.viewinv[2][2]]);
            }
        }
        if let Some(m) = missing {
            ctx.not_ported(m);
        }
        if e.kind == MOUSEZOOM {
            if uiflag & USER_ZOOM_HORIZ != 0 {
                vod.init.event_xy[0] = e.xy[0];
            } else {
                vod.init.event_xy[1] += e.xy[0] - e.prev_xy[0];
            }
            viewdolly_apply(ctx, &vod, e.prev_xy, uiflag & USER_ZOOM_INVERT == 0);
            vod.end_navigation(ctx);
            return (status::FINISHED, None);
        }
        return (status::RUNNING_MODAL, Some(vod));
    }
    let ret = init_fn(ctx, &mut vod, e);
    if ret == status::RUNNING_MODAL {
        (ret, Some(vod))
    } else {
        vod.end_navigation(ctx);
        (ret, None)
    }
}

/// `view3d_navigate_modal_fn` (and `viewdolly_modal`): one event for a running navigation.
/// A switch to another navigation starts it from here; the result tells whether it runs on.
pub fn navigate_modal<C: View3dContext>(ctx: &mut C, vod: &mut ViewOpsData, e: &Event) -> i32 {
    if vod.nav_type == NavType::Dolly {
        return viewdolly_modal(ctx, vod, e);
    }
    let prev = vod.nav_type;
    let code = match ctx.view3d() {
        Some(v) => navigate_event(vod, v.rv3d, e),
        None => OpEvent::Cancel,
    };
    if prev != vod.nav_type {
        // `WM_operator_type_set` and `view3d_navigation_invoke_generic` with the new type.
        vod.end_navigation(ctx);
        let use_cursor_init = vod.use_cursor_init;
        let Some(mut new) = ViewOpsData::init_navigation(ctx, Some(e), vod.nav_type, use_cursor_init) else {
            return status::CANCELLED;
        };
        smooth_view_force_finish(ctx);
        let ret = init_fn(ctx, &mut new, e);
        *vod = new;
        if ret != status::RUNNING_MODAL {
            vod.end_navigation(ctx);
        }
        return ret;
    }
    let ret = apply_fn(ctx, vod, code, e.xy);
    if ret & status::RUNNING_MODAL == 0 {
        vod.end_navigation(ctx);
    }
    ret
}

/// `viewdolly_modal`: dolly's own events. A switch to move or rotate finishes the dolly with
/// `nav_type` set to the other: the caller calls that operator with the event.
fn viewdolly_modal<C: View3dContext>(ctx: &mut C, vod: &mut ViewOpsData, e: &Event) -> i32 {
    let mut code = OpEvent::Pass;
    if e.kind == EVT_MODAL_MAP {
        match e.val {
            VIEW_MODAL_CONFIRM => code = OpEvent::Confirm,
            VIEWROT_MODAL_SWITCH_MOVE => {
                vod.nav_type = NavType::Move;
                code = OpEvent::Confirm;
            }
            VIEWROT_MODAL_SWITCH_ROTATE => {
                vod.nav_type = NavType::Rotate;
                code = OpEvent::Confirm;
            }
            _ => {}
        }
    } else if e.kind == MOUSEMOVE {
        code = OpEvent::Apply;
    } else if e.kind == vod.init.event_type {
        if e.val == KM_RELEASE {
            code = OpEvent::Confirm;
        }
    } else if e.kind == EVT_ESCKEY && e.val == KM_PRESS {
        code = OpEvent::Cancel;
    }
    let ret = apply_fn(ctx, vod, code, e.xy);
    if ret & status::RUNNING_MODAL == 0 {
        vod.end_navigation(ctx);
    }
    ret
}

#[cfg(test)]
#[allow(clippy::panic, clippy::indexing_slicing, clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn modal_trackball_vector_on_the_ball() {
        // The region's middle is the top of the ball; its edge lies on the hyperbola.
        let r = [0, 200, 0, 100];
        let mid = calctrackballvec(r, [100, 50]);
        assert!(mid[0].abs() < 1e-6 && mid[1].abs() < 1e-6 && (mid[2] - 1.1).abs() < 1e-6);
        let edge = calctrackballvec(r, [200, 50]);
        let t = 1.1 / std::f32::consts::SQRT_2;
        assert!((edge[0] - 2.0).abs() < 1e-6 && (edge[2] - t * t / 2.0).abs() < 1e-6);
    }

    #[test]
    fn modal_zfac_flips_and_guards() {
        let mut m = [[0.0f32; 4]; 4];
        m[3][3] = 1e-7;
        assert_eq!(calc_zfac(&m, [0.0; 3]), 1.0);
        m[3][3] = -2.0;
        assert_eq!(calc_zfac(&m, [0.0; 3]), 2.0);
    }
}
