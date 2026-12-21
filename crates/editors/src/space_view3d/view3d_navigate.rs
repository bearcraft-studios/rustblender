// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! The 3D view's navigation operators that run at once (no dragging): preset axis views, orbit
//! and roll steps, perspective/orthographic, zoom and dolly steps, centring on the cursor, on
//! everything and on the selection.
//!
//! Ported from editors/space_view3d/view3d_navigate.cc (`ViewOpsData::init_navigation` for the
//! steps' use, `axis_set_view`, `view3d_orbit_apply_dyn_ofs`), view3d_navigate_view_axis.cc,
//! view3d_navigate_view_orbit.cc, view3d_navigate_view_roll.cc (exec),
//! view3d_navigate_view_zoom.cc (exec), view3d_navigate_view_dolly.cc (exec),
//! view3d_navigate_view_all.cc, view3d_navigate_view_center_cursor.cc, view3d_edit.cc
//! (`viewpersportho_exec`) and view3d_utils.cc (axis quaternions, distances) (v5.3.1). The views
//! change through smooth view ([`super::view3d_navigate_smoothview`]).
//!
//! Waiting for other parts, each logged "not ported: <name>" through the context:
//! - camera views (`RV3D_CAMOB` with a camera, camera lock), quad view sync (`RV3D_BOXVIEW`);
//! - "Align Active" takes the active object's rotation from the context
//!   ([`View3dContext::active_rotation`]) until transform orientations are ported;
//! - the bounds of objects (`BKE_object_minmax`) come from the context.

use super::view3d_navigate_smoothview::{SmoothParams, SmoothView3DStore, smooth_view_ex, smooth_view_force_finish};
use blenlib::Float3;
use blenlib::math_rotation::{
    Quat, angle_signed_qtqt, axis_angle_normalized_to_quat, axis_angle_to_quat, conjugate_qt, focallength_to_fov,
    mul_qt, mul_qt_v3, normalize_qt,
};
use dna::{RegionView3D, UserDef};
use windowmanager::event_types::EventType;
use windowmanager::timer::TimerId;

pub const RV3D_ORTHO: u8 = 0;
pub const RV3D_PERSP: u8 = 1;
pub const RV3D_CAMOB: u8 = 2;

pub const RV3D_VIEW_USER: u8 = 0;
pub const RV3D_VIEW_FRONT: u8 = 1;
pub const RV3D_VIEW_BACK: u8 = 2;
pub const RV3D_VIEW_LEFT: u8 = 3;
pub const RV3D_VIEW_RIGHT: u8 = 4;
pub const RV3D_VIEW_TOP: u8 = 5;
pub const RV3D_VIEW_BOTTOM: u8 = 6;

pub const RV3D_LOCK_ROTATION: u8 = 1 << 0;
pub const RV3D_BOXVIEW: u8 = 1 << 1;
pub const RV3D_LOCK_LOCATION: u8 = 1 << 3;
pub const RV3D_LOCK_ZOOM_AND_DOLLY: u8 = 1 << 4;
pub const RV3D_LOCK_ANY_TRANSFORM: u8 = RV3D_LOCK_LOCATION | RV3D_LOCK_ROTATION | RV3D_LOCK_ZOOM_AND_DOLLY;
/// `RegionView3D.rflag`.
pub const RV3D_NAVIGATING: i16 = 1 << 3;
pub const RV3D_WAS_CAMOB: i16 = 1 << 7;

/// `UserDef.uiflag`.
pub const USER_AUTOPERSP: u32 = 1 << 11;
pub const USER_ORBIT_SELECTION: u32 = 1 << 14;
pub const USER_ZOOM_TO_MOUSEPOS: u32 = 1 << 20;
/// `UserDef.flag`.
pub const USER_TRACKBALL: i32 = 1 << 5;

/// `VIEW3D_MARGIN`.
const VIEW3D_MARGIN: f32 = 1.4;
const DEFAULT_SENSOR_WIDTH: f32 = 36.0;
const CAMERA_PARAM_ZOOM_INIT_PERSP: f32 = 2.0;

/// `V3D_VIEW_STEPLEFT` etc. (view_orbit's and view_roll's "type").
pub const V3D_VIEW_STEPLEFT: i32 = 1;
pub const V3D_VIEW_STEPRIGHT: i32 = 2;
pub const V3D_VIEW_STEPDOWN: i32 = 3;
pub const V3D_VIEW_STEPUP: i32 = 4;

const S: f32 = std::f32::consts::FRAC_1_SQRT_2;

/// `view3d_quat_axis`: by axis view (front to bottom), then roll (0, 90, 180, 270).
const VIEW3D_QUAT_AXIS: [[Quat; 4]; 6] = [
    [[S, -S, 0.0, 0.0], [0.5, -0.5, -0.5, 0.5], [0.0, 0.0, -S, S], [-0.5, 0.5, -0.5, 0.5]],
    [[0.0, 0.0, -S, -S], [0.5, 0.5, -0.5, -0.5], [S, S, 0.0, 0.0], [0.5, 0.5, 0.5, 0.5]],
    [[0.5, -0.5, 0.5, 0.5], [0.0, -S, 0.0, S], [-0.5, -0.5, -0.5, 0.5], [-S, 0.0, -S, 0.0]],
    [[0.5, -0.5, -0.5, -0.5], [S, 0.0, -S, 0.0], [0.5, 0.5, -0.5, 0.5], [0.0, S, 0.0, S]],
    [[1.0, 0.0, 0.0, 0.0], [S, 0.0, 0.0, S], [0.0, 0.0, 0.0, 1.0], [-S, 0.0, 0.0, S]],
    [[0.0, -1.0, 0.0, 0.0], [0.0, -S, -S, 0.0], [0.0, 0.0, -1.0, 0.0], [0.0, S, -S, 0.0]],
];

/// `RV3D_VIEW_IS_AXIS`.
#[must_use]
pub fn view_is_axis(view: u8) -> bool {
    (RV3D_VIEW_FRONT..=RV3D_VIEW_BOTTOM).contains(&view)
}

/// `RV3D_LOCK_FLAGS`.
#[must_use]
pub fn lock_flags(rv3d: &RegionView3D) -> u8 {
    rv3d.viewlock | rv3d.runtime_viewlock
}

/// `ED_view3d_quat_from_axis_view`.
#[must_use]
pub fn quat_from_axis_view(view: u8, view_axis_roll: u8) -> Option<Quat> {
    if !view_is_axis(view) {
        return None;
    }
    VIEW3D_QUAT_AXIS.get(usize::from(view - RV3D_VIEW_FRONT))?.get(usize::from(view_axis_roll)).copied()
}

/// `ED_view3d_quat_to_axis_view` for an epsilon under a quarter turn: the axis view and roll the
/// rotation is within `epsilon` of.
#[must_use]
pub fn quat_to_axis_view(quat: Quat, epsilon: f32) -> Option<(u8, u8)> {
    for view in RV3D_VIEW_FRONT..=RV3D_VIEW_BOTTOM {
        for roll in 0..4u8 {
            let q = quat_from_axis_view(view, roll)?;
            if angle_signed_qtqt(quat, q).abs() < epsilon {
                return Some((view, roll));
            }
        }
    }
    None
}

/// `ED_view3d_axis_view_opposite`.
#[must_use]
pub fn axis_view_opposite(view: u8) -> u8 {
    match view {
        RV3D_VIEW_FRONT => RV3D_VIEW_BACK,
        RV3D_VIEW_BACK => RV3D_VIEW_FRONT,
        RV3D_VIEW_LEFT => RV3D_VIEW_RIGHT,
        RV3D_VIEW_RIGHT => RV3D_VIEW_LEFT,
        RV3D_VIEW_TOP => RV3D_VIEW_BOTTOM,
        RV3D_VIEW_BOTTOM => RV3D_VIEW_TOP,
        _ => RV3D_VIEW_USER,
    }
}

/// An axis of `RegionView3D.viewinv` (`viewinv[axis]`): the view's X, Y or Z in world space as
/// the last drawing left it (Blender reads the matrix, not the rotation, so a view changed
/// since it was drawn turns about the drawn axes).
#[must_use]
pub fn viewinv_axis(rv3d: &RegionView3D, axis: usize) -> Float3 {
    rv3d.viewinv.get(axis).map_or([0.0; 3], |c| [c[0], c[1], c[2]])
}

/// `ED_view3d_update_viewmat`'s matrices outside camera views (`view3d_viewmatrix_set`):
/// `viewmat` from the rotation, distance and offset, `viewinv` its inverse, `persmat` and
/// `persinv` with the `winmat` the caller set (`view3d_winmatrix_set`). The drawing calls it
/// before each frame.
pub fn update_viewmat(rv3d: &mut RegionView3D) {
    let q = rv3d.viewquat;
    let axes = [0usize, 1, 2].map(|k| {
        let mut e = [0.0f32; 3];
        if let Some(c) = e.get_mut(k) {
            *c = 1.0;
        }
        mul_qt_v3(conjugate_qt(q), e)
    });
    // viewmat = T(0, 0, -dist) * R * T(ofs); viewinv = T(-ofs) * R^T * T(0, 0, dist).
    let mut viewmat = [[0.0f32; 4]; 4];
    let mut viewinv = [[0.0f32; 4]; 4];
    for (k, axis) in axes.iter().enumerate() {
        if let Some(inv) = viewinv.get_mut(k) {
            *inv = [axis[0], axis[1], axis[2], 0.0];
        }
        for (j, col) in viewmat.iter_mut().take(3).enumerate() {
            if let (Some(c), Some(a)) = (col.get_mut(k), axis.get(j)) {
                *c = *a;
            }
        }
    }
    // Only a perspective view stands back from its centre.
    let dist = if rv3d.persp == RV3D_PERSP { rv3d.dist } else { 0.0 };
    let r_ofs = mul_qt_v3(q, rv3d.ofs);
    viewmat[3] = [r_ofs[0], r_ofs[1], r_ofs[2] - dist, 1.0];
    let z = axes[2];
    viewinv[3] = [-rv3d.ofs[0] + z[0] * dist, -rv3d.ofs[1] + z[1] * dist, -rv3d.ofs[2] + z[2] * dist, 1.0];
    (rv3d.viewmat, rv3d.viewinv) = (viewmat, viewinv);
    // `mul_m4_m4m4(persmat, winmat, viewmat)`, `invert_m4_m4(persinv, persmat)`.
    let w = rv3d.winmat;
    rv3d.persmat = viewmat.map(|col| {
        [0usize, 1, 2, 3].map(|j| w.iter().zip(col).map(|(wk, c)| wk.get(j).copied().unwrap_or(0.0) * c).sum::<f32>())
    });
    if let Some(inv) = blenlib::eigen_inverse::invert_m4(&rv3d.persmat) {
        rv3d.persinv = inv;
    }
    rv3d.is_persp = u8::from(rv3d.persp != RV3D_ORTHO);
}

/// `axis_angle_to_quat_single(q, 'Z', angle)`.
fn quat_z(angle: f32) -> Quat {
    let (s, c) = (angle * 0.5).sin_cos();
    [c, 0.0, 0.0, s]
}

fn normalize_v3(v: Float3) -> Float3 {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 0.0 { v.map(|x| x / len) } else { v }
}

/// The 3D view an operator works in: the editor's settings it reads and its main region.
pub struct View3dRefs<'a> {
    pub rv3d: &'a mut RegionView3D,
    /// `RegionView3D::sms` and `smooth_timer`: a smooth view that runs.
    pub sms: &'a mut Option<Box<SmoothView3DStore>>,
    pub smooth_timer: &'a mut Option<TimerId>,
    /// `View3D.lens` (smooth view animates it), `clip_start`, `clip_end`, `grid`.
    pub lens: &'a mut f32,
    pub clip_start: f32,
    pub clip_end: f32,
    pub grid: f32,
    /// `View3D.camera` is set; `V3D_LOCK_CAMERA` of `View3D.flag2`.
    pub has_camera: bool,
    pub lock_camera: bool,
    /// `ARegion.winx`, `winy`.
    pub winx: i32,
    pub winy: i32,
    /// `ARegion.winrct` in window pixels: `[xmin, xmax, ymin, ymax]`.
    pub winrct: [i32; 4],
}

/// What the program keeps for these operators between calls.
#[derive(Clone, Copy, Debug)]
pub struct NavState {
    /// `view_axis_exec`'s `static perspo`: the projection the last axis view switch left.
    pub view_axis_perspo: u8,
}

impl Default for NavState {
    fn default() -> Self {
        NavState { view_axis_perspo: RV3D_PERSP }
    }
}

/// The context the navigation operators run in (`bContext` for the 3D view).
pub trait View3dContext {
    /// The 3D view of the context's region (`CTX_wm_view3d`, `CTX_wm_region_view3d`).
    fn view3d(&mut self) -> Option<View3dRefs<'_>>;
    fn userdef(&self) -> &UserDef;
    /// `Scene.cursor.location`, and setting it (`View3DCursor::set_matrix` with an identity).
    fn cursor_location(&self) -> Float3;
    fn cursor_reset(&mut self);
    /// `view3d_calc_minmax_visible` / `view3d_calc_minmax_selected` (object mode): the bounds of
    /// the visible or selected objects.
    fn minmax_visible(&mut self) -> Option<(Float3, Float3)>;
    fn minmax_selected(&mut self) -> Option<(Float3, Float3)>;
    /// The active object's world rotation, normalized (`ED_getTransformOrientationMatrix`).
    fn active_rotation(&mut self) -> Option<[[f32; 3]; 3]>;
    fn nav_state(&mut self) -> &mut NavState;
    fn tag_redraw(&mut self);
    fn not_ported(&mut self, what: &str);
    /// `WM_event_timer_add` for the context's window (`None` without a window),
    /// `WM_event_timer_remove`, and a running timer's `time_duration`.
    fn timer_add(&mut self, event_type: EventType, time_step: f64) -> Option<TimerId>;
    fn timer_remove(&mut self, timer: TimerId);
    fn timer_duration(&self, timer: TimerId) -> Option<f64>;
    /// `BLI_time_now_seconds`, on the timers' clock.
    fn time_now(&self) -> f64;
}

/// `view3d_orbit_apply_dyn_ofs`: the offset that keeps `dyn_ofs` in place as the view turns.
#[must_use]
pub fn orbit_apply_dyn_ofs(ofs_old: Float3, viewquat_old: Quat, viewquat_new: Quat, dyn_ofs: Float3) -> Float3 {
    let q = conjugate_qt(mul_qt(conjugate_qt(viewquat_old), viewquat_new));
    let d = [ofs_old[0] - dyn_ofs[0], ofs_old[1] - dyn_ofs[1], ofs_old[2] - dyn_ofs[2]];
    let r = mul_qt_v3(q, d);
    [r[0] + dyn_ofs[0], r[1] + dyn_ofs[1], r[2] + dyn_ofs[2]]
}

/// `view3d_orbit_calc_center` when "Orbit Around Selection" is on: the selection's middle.
pub(crate) fn orbit_center<C: View3dContext>(ctx: &mut C) -> Option<Float3> {
    if ctx.userdef().uiflag & USER_ORBIT_SELECTION == 0 {
        return None;
    }
    let (min, max) = ctx.minmax_selected()?;
    Some([(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5, (min[2] + max[2]) * 0.5])
}

/// `axis_set_view`.
#[allow(clippy::too_many_arguments)]
fn axis_set_view<C: View3dContext>(
    ctx: &mut C,
    quat: Quat,
    view: u8,
    roll: u8,
    perspo: u8,
    align: Option<Quat>,
    smooth_viewtx: i32,
) {
    let autopersp = ctx.userdef().uiflag & USER_AUTOPERSP != 0;
    let Some(v) = ctx.view3d() else { return };
    let rv3d = v.rv3d;
    let orig_persp = rv3d.persp;
    let mut quat = normalize_qt(quat);
    let view = if let Some(a) = align {
        quat = mul_qt(quat, a);
        rv3d.view = RV3D_VIEW_USER;
        rv3d.view_axis_roll = 0;
        RV3D_VIEW_USER
    } else {
        rv3d.view = view;
        rv3d.view_axis_roll = roll;
        view
    };
    if lock_flags(rv3d) & RV3D_LOCK_ROTATION != 0 {
        ctx.tag_redraw();
        return;
    }
    if autopersp {
        rv3d.persp = if view_is_axis(view) { RV3D_ORTHO } else { perspo };
    } else if rv3d.persp == RV3D_CAMOB {
        rv3d.persp = perspo;
    }
    let camera = v.has_camera && (rv3d.persp == RV3D_CAMOB || orig_persp == RV3D_CAMOB);
    ctx.tag_redraw();
    if camera {
        ctx.not_ported("camera views (axis_set_view to or from a camera)");
    }
    let dyn_ofs = orbit_center(ctx).map(|c| c.map(|x| -x));
    smooth_view_ex(ctx, smooth_viewtx, &SmoothParams { quat: Some(quat), dyn_ofs, ..SmoothParams::default() });
}

/// `view_axis_exec` (VIEW3D_OT_view_axis): `view` is the "type" (`RV3D_VIEW_*`).
pub fn view_axis_exec<C: View3dContext>(
    ctx: &mut C,
    view: u8,
    align_active: bool,
    relative: bool,
    smooth_viewtx: i32,
) -> bool {
    smooth_view_force_finish(ctx);
    let align = if align_active {
        ctx.active_rotation().map(|m| conjugate_qt(blenlib::math_rotation::mat3_to_quat(&blenlib::Float3x3(m))))
    } else {
        None
    };
    let trackball = ctx.userdef().flag & USER_TRACKBALL != 0;
    let perspo = ctx.nav_state().view_axis_perspo;
    let Some(v) = ctx.view3d() else { return false };
    let rv3d = v.rv3d;
    let (mut viewnum, mut roll) = (view, 0u8);
    if relative {
        use std::f32::consts::{FRAC_PI_2, PI};
        let (x, y) = (viewinv_axis(rv3d, 0), viewinv_axis(rv3d, 1));
        let rotate = match view {
            RV3D_VIEW_LEFT => axis_angle_to_quat(y, -FRAC_PI_2),
            RV3D_VIEW_RIGHT => axis_angle_to_quat(y, FRAC_PI_2),
            RV3D_VIEW_TOP => axis_angle_to_quat(x, -FRAC_PI_2),
            RV3D_VIEW_BOTTOM => axis_angle_to_quat(x, FRAC_PI_2),
            RV3D_VIEW_BACK => axis_angle_to_quat(x, PI),
            _ => [1.0, 0.0, 0.0, 0.0],
        };
        let test = mul_qt(rv3d.viewquat, rotate);
        let (mut best, mut view_best, mut roll_best) = (f32::MAX, RV3D_VIEW_FRONT, 0u8);
        for i in RV3D_VIEW_FRONT..=RV3D_VIEW_BOTTOM {
            for j in 0..4u8 {
                let Some(mut q) = quat_from_axis_view(i, j) else { continue };
                if let Some(a) = align {
                    q = mul_qt(q, a);
                }
                let angle = angle_signed_qtqt(q, test).abs();
                if best > angle {
                    (best, view_best, roll_best) = (angle, i, j);
                }
            }
        }
        if !trackball && !matches!(view_best, RV3D_VIEW_TOP | RV3D_VIEW_BOTTOM) {
            roll_best = 0;
        }
        (viewnum, roll) = (view_best, roll_best);
    }
    let nextperspo = if rv3d.persp == RV3D_CAMOB { rv3d.lpersp } else { perspo };
    let Some(quat) = quat_from_axis_view(viewnum, roll) else { return false };
    axis_set_view(ctx, quat, viewnum, roll, nextperspo, align, smooth_viewtx);
    if let Some(v) = ctx.view3d() {
        let persp = v.rv3d.persp;
        ctx.nav_state().view_axis_perspo = persp;
    }
    true
}

/// `vieworbit_exec` (VIEW3D_OT_view_orbit): `angle` when the property is set, else the
/// preference's step.
pub fn view_orbit_exec<C: View3dContext>(ctx: &mut C, orbitdir: i32, angle: Option<f32>, smooth_viewtx: i32) -> bool {
    let mut angle = angle.unwrap_or_else(|| ctx.userdef().pad_rot_angle.to_radians());
    smooth_view_force_finish(ctx);
    let dyn_ofs = orbit_center(ctx).map(|c| c.map(|x| -x));
    let Some(v) = ctx.view3d() else { return false };
    let rv3d = v.rv3d;
    let view_opposite =
        if angle.abs() == std::f32::consts::PI { axis_view_opposite(rv3d.view) } else { RV3D_VIEW_USER };
    if lock_flags(rv3d) & RV3D_LOCK_ROTATION != 0 && view_opposite == RV3D_VIEW_USER {
        return false;
    }
    let camera_lock = v.lock_camera && rv3d.persp == RV3D_CAMOB;
    if rv3d.persp == RV3D_CAMOB && !camera_lock {
        return false;
    }
    let quat_mul = if matches!(orbitdir, V3D_VIEW_STEPLEFT | V3D_VIEW_STEPRIGHT) {
        if orbitdir == V3D_VIEW_STEPRIGHT {
            angle = -angle;
        }
        quat_z(angle)
    } else {
        if orbitdir == V3D_VIEW_STEPDOWN {
            angle = -angle;
        }
        axis_angle_to_quat(viewinv_axis(rv3d, 0), angle)
    };
    let mut quat_new = normalize_qt(mul_qt(rv3d.viewquat, quat_mul));
    if view_opposite != RV3D_VIEW_USER {
        rv3d.view = view_opposite;
        if let Some(q) = quat_from_axis_view(view_opposite, rv3d.view_axis_roll) {
            quat_new = q;
        }
    } else {
        rv3d.view = RV3D_VIEW_USER;
    }
    rv3d.rflag |= RV3D_NAVIGATING;
    smooth_view_ex(ctx, smooth_viewtx, &SmoothParams { quat: Some(quat_new), dyn_ofs, ..SmoothParams::default() });
    if let Some(v) = ctx.view3d() {
        v.rv3d.rflag &= !RV3D_NAVIGATING;
    }
    true
}

/// `viewroll_exec` (VIEW3D_OT_view_roll): `kind` 0 rolls by `angle`, else by the preference's
/// step to the left or right.
pub fn view_roll_exec<C: View3dContext>(ctx: &mut C, kind: i32, angle: f32, smooth_viewtx: i32) -> bool {
    smooth_view_force_finish(ctx);
    let mut angle = if kind == 0 { angle } else { ctx.userdef().pad_rot_angle.to_radians() };
    let dyn_ofs = orbit_center(ctx).map(|c| c.map(|x| -x));
    let Some(v) = ctx.view3d() else { return false };
    let rv3d = v.rv3d;
    if kind == V3D_VIEW_STEPLEFT {
        angle = -angle;
    }
    if rv3d.persp == RV3D_CAMOB {
        ctx.not_ported("camera views (view_roll in a camera)");
        return false;
    }
    let mousevec = normalize_v3(viewinv_axis(rv3d, 2)).map(|x| -x);
    // `view_roll_angle`.
    let mut quat = normalize_qt(mul_qt(rv3d.viewquat, axis_angle_normalized_to_quat(mousevec, angle)));
    if view_is_axis(rv3d.view) && angle.abs() == std::f32::consts::FRAC_PI_2 {
        if let Some((view, roll)) = quat_to_axis_view(quat, 0.01) {
            (rv3d.view, rv3d.view_axis_roll) = (view, roll);
            quat = quat_from_axis_view(view, roll).unwrap_or(quat);
        }
    } else {
        rv3d.view = RV3D_VIEW_USER;
    }
    smooth_view_ex(ctx, smooth_viewtx, &SmoothParams { quat: Some(quat), dyn_ofs, ..SmoothParams::default() });
    true
}

/// `viewpersportho_exec` (VIEW3D_OT_view_persportho).
pub fn view_persportho_exec<C: View3dContext>(ctx: &mut C) -> bool {
    smooth_view_force_finish(ctx);
    let Some(v) = ctx.view3d() else { return false };
    let rv3d = v.rv3d;
    if lock_flags(rv3d) & RV3D_LOCK_ANY_TRANSFORM == 0 {
        rv3d.persp = if rv3d.persp != RV3D_ORTHO { RV3D_ORTHO } else { RV3D_PERSP };
        rv3d.rflag &= !RV3D_WAS_CAMOB;
        ctx.tag_redraw();
    }
    true
}

/// `viewcenter_cursor_exec` (VIEW3D_OT_view_center_cursor).
pub fn view_center_cursor_exec<C: View3dContext>(ctx: &mut C, smooth_viewtx: i32) -> bool {
    let ofs = ctx.cursor_location().map(|x| -x);
    smooth_view_force_finish(ctx);
    smooth_view_ex(ctx, smooth_viewtx, &SmoothParams { ofs: Some(ofs), ..SmoothParams::default() });
    true
}

/// `ED_view3d_dist_soft_min_get`.
pub(crate) fn dist_soft_min(v: &View3dRefs<'_>, use_persp_range: bool) -> f32 {
    if use_persp_range { v.clip_start * 1.5 } else { v.grid * 0.001 }
}

/// `ED_view3d_radius_to_dist` outside camera views, with the region's aspect.
fn radius_to_dist(v: &View3dRefs<'_>, persp: u8, radius: f32) -> f32 {
    let mut dist = if persp == RV3D_ORTHO {
        radius / (DEFAULT_SENSOR_WIDTH / *v.lens)
    } else {
        let angle = focallength_to_fov(*v.lens, DEFAULT_SENSOR_WIDTH);
        let angle = ((angle / 2.0).tan() * CAMERA_PARAM_ZOOM_INIT_PERSP).atan() * 2.0;
        radius * (1.0 / (angle / 2.0).tan())
    };
    if v.winx != 0 && v.winy != 0 {
        let mut aspect = v.winx as f32 / v.winy as f32;
        if aspect < 1.0 {
            aspect = 1.0 / aspect;
        }
        dist *= aspect;
    }
    dist
}

/// `view3d_from_minmax`.
pub(crate) fn from_minmax<C: View3dContext>(
    ctx: &mut C,
    min: Float3,
    max: Float3,
    mut do_zoom: bool,
    smooth_viewtx: i32,
) {
    smooth_view_force_finish(ctx);
    let Some(v) = ctx.view3d() else { return };
    let size = (max[0] - min[0]).max(max[1] - min[1]).max(max[2] - min[2]);
    let mut dist_new = None;
    if v.rv3d.persp == RV3D_CAMOB {
        ctx.not_ported("camera views (view3d_from_minmax in a camera)");
        return;
    }
    let is_persp = v.rv3d.is_persp != 0 || v.rv3d.persp == RV3D_PERSP;
    if do_zoom {
        let persp = if is_persp {
            RV3D_PERSP
        } else {
            if size < 0.0001 {
                do_zoom = false;
            }
            RV3D_ORTHO
        };
        if do_zoom {
            let mut d = radius_to_dist(&v, persp, (size / 2.0) * VIEW3D_MARGIN);
            if is_persp {
                d = d.max(dist_soft_min(&v, true));
            }
            dist_new = Some(d);
        }
    }
    let ofs = [-(min[0] + max[0]) * 0.5, -(min[1] + max[1]) * 0.5, -(min[2] + max[2]) * 0.5];
    smooth_view_ex(ctx, smooth_viewtx, &SmoothParams { ofs: Some(ofs), dist: dist_new, ..SmoothParams::default() });
}

/// `view3d_all_exec` (VIEW3D_OT_view_all) for the region the operator runs in.
pub fn view_all_exec<C: View3dContext>(ctx: &mut C, center: bool, use_all_regions: bool, smooth_viewtx: i32) -> bool {
    if use_all_regions {
        ctx.not_ported("view_all use_all_regions (view3d_from_minmax_multi)");
    }
    let bounds = ctx.minmax_visible();
    if center {
        ctx.cursor_reset();
    }
    let Some((mut min, mut max)) = bounds else {
        ctx.tag_redraw();
        return true;
    };
    if center {
        min = min.map(|x| x.min(0.0));
        max = max.map(|x| x.max(0.0));
    }
    from_minmax(ctx, min, max, true, smooth_viewtx);
    true
}

/// `viewselected_exec` (VIEW3D_OT_view_selected), object mode.
pub fn view_selected_exec<C: View3dContext>(ctx: &mut C, use_all_regions: bool, smooth_viewtx: i32) -> bool {
    if use_all_regions {
        ctx.not_ported("view_selected use_all_regions (view3d_from_minmax_multi)");
    }
    if let Some((min, max)) = ctx.minmax_selected() {
        from_minmax(ctx, min, max, true, smooth_viewtx);
    }
    true
}

/// `view_zoom_apply_step` with `view_zoom_to_window_xy_3d` (VIEW3D_OT_zoom's exec), zooming to
/// the middle (zoom to the pointer needs `use_cursor_init` and the preference).
pub fn view_zoom_exec<C: View3dContext>(ctx: &mut C, delta: i32, use_cursor_init: bool) -> bool {
    if use_cursor_init && ctx.userdef().uiflag & USER_ZOOM_TO_MOUSEPOS != 0 {
        ctx.not_ported("zoom to mouse position");
    }
    let Some(v) = ctx.view3d() else { return false };
    if v.rv3d.persp == RV3D_CAMOB && !(v.rv3d.is_persp != 0 && v.lock_camera) {
        ctx.not_ported("camera views (zoom in a camera)");
        return false;
    }
    let (min, max) = (dist_soft_min(&v, false), v.clip_end * 10.0);
    let rv3d = v.rv3d;
    if delta < 0 {
        if rv3d.dist < max {
            rv3d.dist *= 1.2;
        }
    } else if rv3d.dist > min {
        rv3d.dist *= 1.0 / 1.2;
    }
    let boxview = lock_flags(rv3d) & RV3D_BOXVIEW != 0;
    if boxview {
        ctx.not_ported("quad view sync (view3d_boxview_sync)");
    }
    ctx.tag_redraw();
    true
}

/// `viewdolly_exec` (VIEW3D_OT_dolly) without a drag: along the view's direction.
pub fn view_dolly_exec<C: View3dContext>(ctx: &mut C, delta: i32, use_cursor_init: bool) -> bool {
    if use_cursor_init && ctx.userdef().uiflag & USER_ZOOM_TO_MOUSEPOS != 0 {
        ctx.not_ported("dolly to mouse position");
    }
    let Some(v) = ctx.view3d() else { return false };
    let rv3d = v.rv3d;
    let mousevec = normalize_v3(viewinv_axis(rv3d, 2)).map(|x| -x);
    let dfac: f32 = if delta < 0 { 1.8 } else { 0.2 };
    // `view_dolly_to_vector_3d`.
    for (o, d) in rv3d.ofs.iter_mut().zip(mousevec) {
        *o += d * -(1.0 - dfac);
    }
    let boxview = lock_flags(rv3d) & RV3D_BOXVIEW != 0;
    if boxview {
        ctx.not_ported("quad view sync (view3d_boxview_sync)");
    }
    ctx.tag_redraw();
    true
}

#[cfg(test)]
#[allow(clippy::panic, clippy::indexing_slicing, clippy::unwrap_used)]
pub(crate) mod tests {
    use super::*;
    use dna::DnaDefault;

    /// A 3D view as the referee gives it, with the bounds of what it shows and of what is
    /// selected where a test gave them (else those calls are counted apart).
    pub(crate) struct Ctx {
        pub(crate) rv3d: RegionView3D,
        pub(crate) user: UserDef,
        nav: NavState,
        winx: i32,
        winy: i32,
        lens: f32,
        missing: Vec<String>,
        sms: Option<Box<SmoothView3DStore>>,
        smooth_timer: Option<TimerId>,
        timers: windowmanager::timer::Timers,
        now: f64,
        visible: Option<Option<(Float3, Float3)>>,
        selected: Option<Option<(Float3, Float3)>>,
    }

    impl Ctx {
        /// A view of `winx` by `winy` with a lens, nothing animated, no bounds given.
        pub(crate) fn for_view(rv3d: RegionView3D, winx: i32, winy: i32, lens: f32) -> Ctx {
            Ctx {
                rv3d,
                user: UserDef::dna_default(),
                nav: NavState::default(),
                winx,
                winy,
                lens,
                missing: Vec::new(),
                sms: None,
                smooth_timer: None,
                timers: Default::default(),
                now: 0.0,
                visible: None,
                selected: None,
            }
        }
    }

    impl View3dContext for Ctx {
        fn view3d(&mut self) -> Option<View3dRefs<'_>> {
            Some(View3dRefs {
                rv3d: &mut self.rv3d,
                sms: &mut self.sms,
                smooth_timer: &mut self.smooth_timer,
                lens: &mut self.lens,
                clip_start: 0.01,
                clip_end: 1000.0,
                grid: 1.0,
                has_camera: true,
                lock_camera: false,
                winx: self.winx,
                winy: self.winy,
                winrct: [0, self.winx - 1, 0, self.winy - 1],
            })
        }
        fn userdef(&self) -> &UserDef {
            &self.user
        }
        fn cursor_location(&self) -> Float3 {
            [0.0; 3]
        }
        fn cursor_reset(&mut self) {}
        fn minmax_visible(&mut self) -> Option<(Float3, Float3)> {
            self.visible.unwrap_or_else(|| {
                self.missing.push("bounds of what is shown".into());
                None
            })
        }
        fn minmax_selected(&mut self) -> Option<(Float3, Float3)> {
            self.selected.unwrap_or_else(|| {
                self.missing.push("bounds of what is selected".into());
                None
            })
        }
        fn active_rotation(&mut self) -> Option<[[f32; 3]; 3]> {
            // The start-up cube isn't rotated.
            Some([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]])
        }
        fn nav_state(&mut self) -> &mut NavState {
            &mut self.nav
        }
        fn tag_redraw(&mut self) {}
        fn not_ported(&mut self, _: &str) {}
        fn timer_add(&mut self, event_type: EventType, time_step: f64) -> Option<TimerId> {
            Some(self.timers.add(None, event_type, time_step, self.now))
        }
        fn timer_remove(&mut self, timer: TimerId) {
            self.timers.remove(timer);
        }
        fn timer_duration(&self, timer: TimerId) -> Option<f64> {
            self.timers.get(timer).map(|t| t.time_duration)
        }
        fn time_now(&self) -> f64 {
            self.now
        }
    }

    fn fixture() -> serde_json::Value {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../bpy/tests/data/keymaps.json");
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    type Call = dyn Fn(&mut Ctx) -> bool;

    pub(crate) fn f3(v: &serde_json::Value) -> Vec<f32> {
        v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect()
    }

    /// Each call from the start-up view, in the order the referee made them (the axis views'
    /// remembered projection carries over from one call to the next, as in Blender).
    #[test]
    fn navigation_matches_blender() {
        let f = fixture();
        let views = &f["views"];
        let start = &views["start"];
        let (rot, loc) = (f3(&start["view_rotation"]), f3(&start["view_location"]));
        let mut rv3d: RegionView3D = bytemuck::Zeroable::zeroed();
        // RNA's view_rotation is the inverse of `viewquat`, view_location `-ofs`.
        rv3d.viewquat = conjugate_qt([rot[0], rot[1], rot[2], rot[3]]);
        rv3d.ofs = [-loc[0], -loc[1], -loc[2]];
        rv3d.dist = start["view_distance"].as_f64().unwrap() as f32;
        rv3d.persp = RV3D_PERSP;
        rv3d.is_persp = 1;
        // `viewinv` as the file stores it (the referee draws nothing): the inverse of the stored
        // `view_matrix` (rows as Python gives them), whose axes are its rows.
        let stored = &start["stored_view_matrix"];
        for k in 0..3 {
            let row = f3(&stored[k]);
            rv3d.viewinv[k] = [row[0], row[1], row[2], 0.0];
        }
        let region = f3(&views["region"]);
        let lens = views["lens"].as_f64().unwrap() as f32;
        let mut ctx = Ctx::for_view(rv3d, region[0] as i32, region[1] as i32, lens);
        // The start-up file's bounds, as View All and View Selected find them.
        let (visible, selected) = super::super::view3d_navigate_view_all::tests::startup_bounds();
        ctx.visible = Some(visible);
        ctx.selected = Some(selected);
        // The referee turns smooth view off.
        ctx.user.smooth_viewtx = 0;
        let calls: &[(&str, &Call)] = &[
            ("view_axis FRONT", &|c| view_axis_exec(c, RV3D_VIEW_FRONT, false, false, 0)),
            ("view_axis BACK", &|c| view_axis_exec(c, RV3D_VIEW_BACK, false, false, 0)),
            ("view_axis RIGHT", &|c| view_axis_exec(c, RV3D_VIEW_RIGHT, false, false, 0)),
            ("view_axis LEFT", &|c| view_axis_exec(c, RV3D_VIEW_LEFT, false, false, 0)),
            ("view_axis TOP", &|c| view_axis_exec(c, RV3D_VIEW_TOP, false, false, 0)),
            ("view_axis BOTTOM", &|c| view_axis_exec(c, RV3D_VIEW_BOTTOM, false, false, 0)),
            ("view_axis TOP align_active", &|c| view_axis_exec(c, RV3D_VIEW_TOP, true, false, 0)),
            ("view_orbit ORBITDOWN", &|c| view_orbit_exec(c, V3D_VIEW_STEPDOWN, None, 0)),
            ("view_orbit ORBITUP", &|c| view_orbit_exec(c, V3D_VIEW_STEPUP, None, 0)),
            ("view_orbit ORBITLEFT", &|c| view_orbit_exec(c, V3D_VIEW_STEPLEFT, None, 0)),
            ("view_orbit ORBITRIGHT", &|c| view_orbit_exec(c, V3D_VIEW_STEPRIGHT, None, 0)),
            ("view_orbit ORBITRIGHT 180", &|c| view_orbit_exec(c, V3D_VIEW_STEPRIGHT, Some(std::f32::consts::PI), 0)),
            ("view_roll LEFT", &|c| view_roll_exec(c, V3D_VIEW_STEPLEFT, 0.0, 0)),
            ("view_persportho", &|c| view_persportho_exec(c)),
            ("view_selected", &|c| view_selected_exec(c, false, 0)),
            ("view_all", &|c| view_all_exec(c, false, false, 0)),
            ("view_all center", &|c| view_all_exec(c, true, false, 0)),
            ("zoom in", &|c| view_zoom_exec(c, 1, false)),
            ("zoom out", &|c| view_zoom_exec(c, -1, false)),
            ("dolly in", &|c| view_dolly_exec(c, 1, false)),
        ];
        let (mut checks, mut diffs, mut not_ported) = (0, Vec::new(), Vec::new());
        let start_view = ctx.rv3d;
        for (label, call) in calls {
            ctx.rv3d = start_view;
            ctx.missing.clear();
            assert!(call(&mut ctx), "{label}");
            let want = &views[*label];
            if !ctx.missing.is_empty() {
                not_ported.push(format!("not ported: {label} ({})", ctx.missing.join(", ")));
                continue;
            }
            let r = &ctx.rv3d;
            let inv = conjugate_qt(r.viewquat);
            let persp = if r.persp == RV3D_ORTHO { "ORTHO" } else { "PERSP" };
            // `rna_RegionView3D_is_orthographic_side_view_get`.
            let side = view_is_axis(r.view);
            let have: [(&str, Vec<f32>); 3] = [
                ("view_rotation", inv.to_vec()),
                ("view_location", r.ofs.iter().map(|x| -x).collect()),
                ("view_distance", vec![r.dist]),
            ];
            for (key, have) in have {
                checks += 1;
                let want =
                    if key == "view_distance" { vec![want[key].as_f64().unwrap() as f32] } else { f3(&want[key]) };
                // Same rotation either sign; within the fixture's six decimals.
                let same = |s: f32| have.iter().zip(&want).all(|(h, w)| (h * s - w).abs() < 2e-6);
                if !(same(1.0) || (key == "view_rotation" && same(-1.0))) {
                    diffs.push(format!("{label} {key}: {have:?}, Blender {want:?}"));
                }
            }
            checks += 2;
            if want["view_perspective"].as_str() != Some(persp) {
                diffs.push(format!("{label} perspective: {persp}"));
            }
            if want["is_orthographic_side_view"].as_bool() != Some(side) {
                diffs.push(format!("{label} side view: {side}"));
            }
        }
        println!("{checks} checks, {} differ, {} not ported", diffs.len(), not_ported.len());
        for d in diffs.iter().chain(&not_ported) {
            println!("{d}");
        }
        assert!(diffs.is_empty(), "{} of {checks} checks differ", diffs.len());
    }

    /// Smooth view over its timer: the view starts where it was, follows the eased time, and
    /// ends where the step goes (Blender's own end state is the one `navigation_matches_blender`
    /// checks with the animation off).
    #[test]
    fn navigation_smooth_view_runs_on_its_timer() {
        use super::super::view3d_navigate_smoothview::smoothview_invoke;
        use windowmanager::event::Event;
        use windowmanager::event_types::TIMER1;
        use windowmanager::operator::status;
        let mut rv3d: RegionView3D = bytemuck::Zeroable::zeroed();
        rv3d.viewquat = [1.0, 0.0, 0.0, 0.0];
        rv3d.dist = 10.0;
        rv3d.persp = RV3D_PERSP;
        rv3d.is_persp = 1;
        let mut ctx = Ctx::for_view(rv3d, 400, 300, 50.0);
        ctx.user.uiflag &= !(USER_AUTOPERSP | USER_ORBIT_SELECTION);
        let start = ctx.rv3d.viewquat;
        assert!(view_axis_exec(&mut ctx, RV3D_VIEW_FRONT, false, false, 200));
        let timer = ctx.smooth_timer.unwrap();
        let sms = **ctx.sms.as_ref().unwrap();
        assert_eq!(ctx.rv3d.viewquat, start);
        assert_eq!((ctx.rv3d.view, sms.org_view), (RV3D_VIEW_USER, RV3D_VIEW_FRONT));
        assert!(ctx.rv3d.rflag & RV3D_NAVIGATING != 0);
        // A quarter turn takes half of the 200 ms.
        assert!((sms.time_allowed - 0.1).abs() < 1e-6, "{}", sms.time_allowed);
        let step = |ctx: &mut Ctx, now: f64, timer: TimerId| {
            ctx.now = now;
            ctx.timers.process(now, &mut 0.0);
            let e = Event { kind: TIMER1, timer: Some(timer), ..Event::default() };
            smoothview_invoke(ctx, &e)
        };
        // Another timer's event isn't this view's.
        let other = Event { kind: TIMER1, timer: None, ..Event::default() };
        assert_eq!(smoothview_invoke(&mut ctx, &other), status::PASS_THROUGH);
        assert_eq!(step(&mut ctx, 0.05, timer), status::FINISHED);
        let half = blenlib::math_rotation::interp_qt(sms.src.quat, sms.dst.quat, 0.5);
        assert!(ctx.rv3d.viewquat.iter().zip(half).all(|(a, b)| (a - b).abs() < 1e-6));
        assert_eq!(step(&mut ctx, 0.2, timer), status::FINISHED);
        assert_eq!(ctx.rv3d.viewquat, sms.dst.quat);
        assert_eq!(ctx.rv3d.view, RV3D_VIEW_FRONT);
        assert!(ctx.sms.is_none() && ctx.smooth_timer.is_none() && ctx.timers.get(timer).is_none());
        assert_eq!(ctx.rv3d.rflag & RV3D_NAVIGATING, 0);
        // A step while one runs finishes the first at once and animates from its end.
        assert!(view_axis_exec(&mut ctx, RV3D_VIEW_TOP, false, false, 200));
        let first = ctx.smooth_timer.unwrap();
        let top = ctx.sms.as_ref().unwrap().dst.quat;
        assert!(view_orbit_exec(&mut ctx, V3D_VIEW_STEPLEFT, None, 200));
        assert!(ctx.timers.get(first).is_none());
        assert_eq!(ctx.sms.as_ref().unwrap().src.quat, top);
        // With the animation off it applies at once and leaves no timer.
        assert!(view_axis_exec(&mut ctx, RV3D_VIEW_RIGHT, false, false, 0));
        assert!(ctx.sms.is_none() && ctx.smooth_timer.is_none());
    }
}
