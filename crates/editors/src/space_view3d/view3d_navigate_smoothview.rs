// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Smooth view: a view change (an axis view, an orbit step, framing everything) animated over
//! the preference's `smooth_viewtx` milliseconds, on a TIMER1 timer whose events run
//! `view3d.smoothview` (the 3D view's key map has it).
//!
//! Ported from editors/space_view3d/view3d_navigate_smoothview.cc (`SmoothView3DState`,
//! `SmoothView3DStore`, `view3d_smooth_view_state_backup`/`_restore`, `ED_view3d_smooth_view_ex`,
//! `ED_view3d_smooth_view`, `view3d_smoothview_apply_with_interp`,
//! `view3d_smoothview_apply_and_finish`, `view3d_smoothview_apply_from_timer`,
//! `view3d_smoothview_invoke`, `ED_view3d_smooth_view_force_finish`) (v5.3.1).
//!
//! Waiting for other parts, each logged "not ported: <name>" through the context: views to and
//! from cameras (`V3D_SmoothParams::camera`, `camera_old`: no caller passes one yet), the camera
//! lock (`ED_view3d_camera_lock_init`, `_sync`, `_autokey` and its undo steps,
//! `ED_view3d_smooth_view_undo_begin`/`_end`), quad view sync (`view3d_boxview_copy`). External
//! render engines' viewport drawing (`view_render`) doesn't exist, so animation is never skipped
//! for it.

use super::view3d_navigate::{
    RV3D_BOXVIEW, RV3D_CAMOB, RV3D_LOCK_ROTATION, RV3D_NAVIGATING, RV3D_VIEW_USER, View3dContext, View3dRefs,
    lock_flags, orbit_apply_dyn_ofs,
};
use blenlib::Float3;
use blenlib::math_base::interpf;
use blenlib::math_rotation::{Quat, angle_signed_qtqt, interp_qt};
use windowmanager::event::Event;
use windowmanager::event_types::TIMER1;
use windowmanager::operator::status;

/// `SmoothView3DState`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SmoothView3DState {
    pub dist: f32,
    pub lens: f32,
    pub quat: Quat,
    pub ofs: Float3,
}

/// `SmoothView3DStore` (`RegionView3D::sms`): where the animation goes from and to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SmoothView3DStore {
    pub src: SmoothView3DState,
    pub dst: SmoothView3DState,
    /// The view before the first of several smooth views that ran one after the other.
    pub org: SmoothView3DState,
    pub to_camera: bool,
    pub use_dyn_ofs: bool,
    pub dyn_ofs: Float3,
    /// `RegionView3D::view` and `view_axis_roll`, given back when the motion ends.
    pub org_view: u8,
    pub org_view_axis_roll: u8,
    /// Seconds.
    pub time_allowed: f64,
}

/// `V3D_SmoothParams` (without the camera fields, see the module's notes).
#[derive(Clone, Copy, Debug, Default)]
pub struct SmoothParams {
    pub ofs: Option<Float3>,
    pub quat: Option<Quat>,
    pub dist: Option<f32>,
    pub lens: Option<f32>,
    /// Orbit about this point (with `quat`, not `ofs`).
    pub dyn_ofs: Option<Float3>,
}

/// `view3d_smooth_view_state_backup`.
fn state_backup(v: &View3dRefs<'_>) -> SmoothView3DState {
    SmoothView3DState { ofs: v.rv3d.ofs, quat: v.rv3d.viewquat, dist: v.rv3d.dist, lens: *v.lens }
}

/// `view3d_smooth_view_state_restore`.
fn state_restore(s: &SmoothView3DState, v: &mut View3dRefs<'_>) {
    v.rv3d.ofs = s.ofs;
    v.rv3d.viewquat = s.quat;
    v.rv3d.dist = s.dist;
    *v.lens = s.lens;
}

/// `ED_view3d_camera_lock_check`: the view is a camera's that moves with the view.
fn camera_lock_check(v: &View3dRefs<'_>) -> bool {
    v.has_camera && v.lock_camera && v.rv3d.persp == RV3D_CAMOB
}

/// `ED_view3d_smooth_view_ex` (and `ED_view3d_smooth_view`, whose undo steps are only for the
/// camera lock): the view goes to `sview` over `smooth_viewtx` milliseconds on a timer, or at
/// once when that is 0.
pub fn smooth_view_ex<C: View3dContext>(ctx: &mut C, smooth_viewtx: i32, sview: &SmoothParams) {
    let mut missing = Vec::new();
    let Some(mut v) = ctx.view3d() else { return };
    let mut sms = SmoothView3DStore { dst: state_backup(&v), src: state_backup(&v), ..SmoothView3DStore::default() };
    // If smooth view runs several times, the first one's original is kept.
    sms.org = match v.sms.as_deref() {
        Some(running) => running.org,
        None => state_backup(&v),
    };
    sms.org_view = v.rv3d.view;
    sms.org_view_axis_roll = v.rv3d.view_axis_roll;
    if camera_lock_check(&v) {
        missing.push("the camera lock (ED_view3d_camera_lock_init, _sync and their undo steps)");
    }
    if let Some(ofs) = sview.ofs {
        sms.dst.ofs = ofs;
    }
    if let Some(quat) = sview.quat {
        sms.dst.quat = quat;
    }
    if let Some(dist) = sview.dist {
        sms.dst.dist = dist;
    }
    if let Some(lens) = sview.lens {
        sms.dst.lens = lens;
    }
    if let Some(dyn_ofs) = sview.dyn_ofs {
        sms.dyn_ofs = dyn_ofs;
        sms.use_dyn_ofs = true;
        // The final offset.
        sms.dst.ofs = orbit_apply_dyn_ofs(sms.src.ofs, sms.src.quat, sms.dst.quat, dyn_ofs);
    }
    let (rv3d, lens) = (&*v.rv3d, *v.lens);
    if sms.dst.dist == rv3d.dist && sms.dst.lens == lens && sms.dst.ofs == rv3d.ofs && sms.dst.quat == rv3d.viewquat {
        // Nothing changed.
        for m in missing {
            ctx.not_ported(m);
        }
        return;
    }
    let mut timer_old = None;
    if smooth_viewtx != 0 {
        // The grid is drawn as a floor. An existing user view stays, so several smooth views in a
        // row don't lose the original `view`.
        if lock_flags(v.rv3d) & RV3D_LOCK_ROTATION == 0 {
            v.rv3d.view = RV3D_VIEW_USER;
        }
        sms.time_allowed = f64::from(smooth_viewtx) / 1000.0;
        // A turn alone takes less time the smaller it is (180 degrees take it all).
        if sview.quat.is_some() && sview.ofs.is_none() && sview.dist.is_none() {
            sms.time_allowed *= f64::from(angle_signed_qtqt(sms.dst.quat, sms.src.quat).abs()) / std::f64::consts::PI;
        }
        v.rv3d.rflag |= RV3D_NAVIGATING;
        // The caller may redraw first: show the source, not the original user view.
        let src = sms.src;
        state_restore(&src, &mut v);
        *v.sms = Some(Box::new(sms));
        timer_old = v.smooth_timer.take();
    } else {
        // No animation: applied at once.
        if !sms.to_camera {
            let dst = sms.dst;
            state_restore(&dst, &mut v);
        }
        if lock_flags(v.rv3d) & RV3D_BOXVIEW != 0 {
            missing.push("quad view sync (view3d_boxview_copy)");
        }
    }
    if smooth_viewtx != 0 {
        if let Some(t) = timer_old {
            ctx.timer_remove(t);
        }
        // TIMER1 is the one the key map has.
        let timer = ctx.timer_add(TIMER1, 1.0 / 100.0);
        if let Some(v) = ctx.view3d() {
            *v.smooth_timer = timer;
        }
    }
    for m in missing {
        ctx.not_ported(m);
    }
    // `ED_region_tag_redraw` and `WM_event_add_mousemove` (the redraw shows what's under the
    // pointer anew).
    ctx.tag_redraw();
}

/// `ED_view3d_smooth_view` with the preference's time.
pub fn smooth_view<C: View3dContext>(ctx: &mut C, sview: &SmoothParams) {
    let smooth_viewtx = ctx.userdef().smooth_viewtx;
    smooth_view_ex(ctx, i32::from(smooth_viewtx), sview);
}

/// `view3d_smoothview_apply_with_interp`: the view `factor` of the way (0 to 1).
fn apply_with_interp(v: &mut View3dRefs<'_>, sms: &SmoothView3DStore, factor: f32) {
    v.rv3d.viewquat = interp_qt(sms.src.quat, sms.dst.quat, factor);
    if sms.use_dyn_ofs {
        v.rv3d.ofs = orbit_apply_dyn_ofs(sms.src.ofs, sms.src.quat, v.rv3d.viewquat, sms.dyn_ofs);
    } else {
        v.rv3d.ofs = std::array::from_fn(|i| {
            let (a, b) = (sms.src.ofs.get(i).copied().unwrap_or(0.0), sms.dst.ofs.get(i).copied().unwrap_or(0.0));
            (1.0 - factor) * a + factor * b
        });
    }
    v.rv3d.dist = interpf(sms.dst.dist, sms.src.dist, factor);
    *v.lens = interpf(sms.dst.lens, sms.src.lens, factor);
}

/// `view3d_smoothview_apply_and_finish_ex`: the view where it was going, the store and the
/// timer gone.
fn apply_and_finish<C: View3dContext>(ctx: &mut C) {
    let mut missing = None;
    let Some(mut v) = ctx.view3d() else { return };
    let Some(sms) = v.sms.take() else { return };
    if sms.to_camera {
        v.rv3d.persp = RV3D_CAMOB;
        state_restore(&sms.org, &mut v);
    } else {
        state_restore(&sms.dst, &mut v);
        if camera_lock_check(&v) {
            missing = Some("the camera lock (ED_view3d_camera_lock_sync, _autokey)");
        }
    }
    if lock_flags(v.rv3d) & RV3D_LOCK_ROTATION == 0 {
        v.rv3d.view = sms.org_view;
        v.rv3d.view_axis_roll = sms.org_view_axis_roll;
    }
    let timer = v.smooth_timer.take();
    v.rv3d.rflag &= !RV3D_NAVIGATING;
    if let Some(t) = timer {
        ctx.timer_remove(t);
    }
    if let Some(m) = missing {
        ctx.not_ported(m);
    }
    // `WM_event_add_mousemove` and the notifier that redraws the 3D view.
    ctx.tag_redraw();
}

/// `view3d_smoothview_apply_from_timer`: the view as far along as the time says, eased in and
/// out; at the end, finished.
fn apply_from_timer<C: View3dContext>(ctx: &mut C, duration: f64) {
    let mut missing = Vec::new();
    let Some(mut v) = ctx.view3d() else { return };
    let Some(sms) = v.sms.as_deref().copied() else { return };
    let mut factor = if sms.time_allowed != 0.0 { (duration / sms.time_allowed) as f32 } else { 1.0 };
    let boxview = lock_flags(v.rv3d) & RV3D_BOXVIEW != 0;
    if factor >= 1.0 {
        apply_and_finish(ctx);
    } else {
        // Ease in and out.
        factor = 3.0 * factor * factor - 2.0 * factor * factor * factor;
        apply_with_interp(&mut v, &sms, factor);
        if camera_lock_check(&v) {
            missing.push("the camera lock (ED_view3d_camera_lock_sync, _autokey)");
        }
    }
    if boxview {
        missing.push("quad view sync (view3d_boxview_copy)");
    }
    for m in missing {
        ctx.not_ported(m);
    }
    ctx.tag_redraw();
}

/// `view3d_smoothview_invoke` (`VIEW3D_OT_smoothview`): a step of the animation, for this
/// region's own timer only.
pub fn smoothview_invoke<C: View3dContext>(ctx: &mut C, e: &Event) -> i32 {
    let timer = match ctx.view3d() {
        Some(v) => *v.smooth_timer,
        None => return status::PASS_THROUGH,
    };
    let Some(timer) = timer.filter(|t| e.timer == Some(*t)) else { return status::PASS_THROUGH };
    let duration = ctx.timer_duration(timer).unwrap_or(0.0);
    apply_from_timer(ctx, duration);
    status::FINISHED
}

/// `ED_view3d_smooth_view_force_finish`: a running animation jumps to its end (before another
/// navigation starts, so it begins from the final view). The view matrices follow at the next
/// drawing, which the navigation's matrices are read from.
pub fn smooth_view_force_finish<C: View3dContext>(ctx: &mut C) {
    let running = ctx.view3d().is_some_and(|v| v.sms.is_some());
    if running {
        apply_and_finish(ctx);
        if let Some(v) = ctx.view3d() {
            super::view3d_navigate::update_viewmat(v.rv3d);
        }
    }
}
