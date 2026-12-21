// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! The 3D view's navigation operators as the program registers them (`view3d_operatortypes`
//! for the view3d.* navigation): the program is their context, the 3D view of the region the
//! event system set. Ported from the `VIEW3D_OT_*` definitions of
//! editors/space_view3d/view3d_navigate_*.cc and view3d_edit.cc (v5.3.1).
//!
//! Waiting for other parts, logged "not ported: <name>": the scene's 3D cursor (the cursor is
//! kept here, at the origin when a file opens) and the active object's rotation.

use super::Program;
use blenlib::Float3;
use editors::space_view3d::view3d_navigate::{self as nav, NavState, View3dContext, View3dRefs, lock_flags};
use editors::space_view3d::view3d_navigate_modal::{NavType, ViewOpsData, navigate_invoke, navigate_modal, poll_lock};
use editors::space_view3d::view3d_navigate_smoothview::smoothview_invoke;
use editors::space_view3d::view3d_navigate_view_all as view_all;
use windowmanager::event::Event;
use windowmanager::event_types::EventType;
use windowmanager::handlers::{self as wmh, HandlerContext};
use windowmanager::operator::{
    Operator, OperatorType, OperatorTypes, PropDef, PropDefault, op_flag, otype_flag, status,
};
use windowmanager::screen::RegionData;
use windowmanager::space::SpaceData;
use windowmanager::timer::TimerId;

/// `USER_REDUCE_MOTION` of `UserDef.uiflag`.
const USER_REDUCE_MOTION: u32 = 1 << 1;

/// `V3D_LOCK_CAMERA` of `View3D.flag2`.
const V3D_LOCK_CAMERA: i64 = 1 << 5;

impl View3dContext for Program {
    fn view3d(&mut self) -> Option<View3dRefs<'_>> {
        let (area, region) = (self.ctx.area?, self.ctx.region?);
        let a = self.ctx.area_mut(self.win, area)?;
        let Some(SpaceData::View3D(v3d)) = a.spacedata.first_mut().map(|s| &mut s.data) else { return None };
        let r = a.regionbase.get_mut(region)?;
        let (winx, winy, rc) = (i32::from(r.winx), i32::from(r.winy), r.winrct);
        let RegionData::View3D(rv3d) = &mut r.data else { return None };
        let smooth = self.smooth.entry((area, region)).or_default();
        Some(View3dRefs {
            rv3d,
            sms: &mut smooth.0,
            smooth_timer: &mut smooth.1,
            lens: &mut v3d.lens,
            clip_start: v3d.clip_start,
            clip_end: v3d.clip_end,
            grid: v3d.grid,
            has_camera: !v3d.camera.is_null(),
            lock_camera: i64::from(v3d.flag2) & V3D_LOCK_CAMERA != 0,
            winx,
            winy,
            winrct: [rc.xmin, rc.xmax, rc.ymin, rc.ymax],
        })
    }

    fn userdef(&self) -> &dna::UserDef {
        &self.ctx.user
    }

    fn cursor_location(&self) -> Float3 {
        self.cursor
    }

    fn cursor_reset(&mut self) {
        self.cursor = [0.0; 3];
    }

    fn minmax_visible(&mut self) -> Option<(Float3, Float3)> {
        self.view_bounds(|s, missing| view_all::calc_minmax_visible(s, false, true, missing))
    }

    fn minmax_selected(&mut self) -> Option<(Float3, Float3)> {
        self.view_bounds(|s, missing| view_all::calc_minmax_selected(s, false, true, missing).map(|(b, _)| b))
    }

    fn active_rotation(&mut self) -> Option<[[f32; 3]; 3]> {
        HandlerContext::not_ported(self, "the active object's rotation (ED_getTransformOrientationMatrix)");
        None
    }

    fn nav_state(&mut self) -> &mut NavState {
        &mut self.nav
    }

    fn tag_redraw(&mut self) {
        if let (Some(area), Some(region)) = (self.ctx.area, self.ctx.region) {
            self.tag((area, region));
        }
    }

    fn not_ported(&mut self, what: &str) {
        HandlerContext::not_ported(self, what);
    }

    fn timer_add(&mut self, event_type: EventType, time_step: f64) -> Option<TimerId> {
        let now = self.time_now();
        Some(self.ctx.timers.add(Some(self.win), event_type, time_step, now))
    }

    fn timer_remove(&mut self, timer: TimerId) {
        self.ctx.timers.remove(timer);
    }

    fn timer_duration(&self, timer: TimerId) -> Option<f64> {
        self.ctx.timers.get(timer).map(|t| t.time_duration)
    }

    fn time_now(&self) -> f64 {
        self.clock.elapsed().as_secs_f64()
    }
}

impl Program {
    /// The bounds View All and View Selected frame in the 3D view of the event's region, from the
    /// evaluated scene; what they leave out is logged.
    fn view_bounds(
        &mut self,
        calc: impl FnOnce(&view_all::ViewScene<'_>, &mut Vec<String>) -> Option<(Float3, Float3)>,
    ) -> Option<(Float3, Float3)> {
        let (area, region) = (self.ctx.area?, self.ctx.region?);
        let mut missing = Vec::new();
        let bounds = {
            let evaluated = self.evaluated.as_ref()?;
            let a = self.ctx.area(self.win, area)?;
            let Some(SpaceData::View3D(v3d)) = a.spacedata.first().map(|s| &s.data) else { return None };
            let RegionData::View3D(rv3d) = &a.regionbase.get(region)?.data else { return None };
            let s = view_all::ViewScene { graph: &evaluated.graph, main: &evaluated.main, v3d, rv3d };
            calc(&s, &mut missing)
        };
        for what in missing {
            HandlerContext::not_ported(self, &what);
        }
        bounds
    }
}

/// `WM_operator_smooth_viewtx_get`: smooth view only for operators started from an event, and
/// not with "Reduce Motion".
fn smooth_viewtx_get(p: &Program, op: &Operator) -> i32 {
    let u = &p.ctx.user;
    if op.flag & op_flag::IS_INVOKE != 0 && u.uiflag & USER_REDUCE_MOTION == 0 { i32::from(u.smooth_viewtx) } else { 0 }
}

/// `ED_operator_region_view3d_active` and the operator's locks (`view3d_navigation_poll_impl`).
fn poll_view3d(p: &Program, viewlock: u8) -> bool {
    let (Some(area), Some(region)) = (p.ctx.area, p.ctx.region) else { return false };
    p.ctx.region(p.win, area, region).is_some_and(|r| match &r.data {
        RegionData::View3D(rv3d) => lock_flags(rv3d) & viewlock == 0,
        _ => false,
    })
}

const NAV_PROPS: &[PropDef] = &[PropDef::new("use_cursor_init", PropDefault::Bool(true)).skip_save()];
const ZOOM_PROPS: &[PropDef] = &[
    PropDef::new("mx", PropDefault::Int(0)),
    PropDef::new("my", PropDefault::Int(0)),
    PropDef::new("delta", PropDefault::Int(0)),
    PropDef::new("use_cursor_init", PropDefault::Bool(true)).skip_save(),
];
const AXIS_PROPS: &[PropDef] = &[
    PropDef::new("type", PropDefault::Enum("LEFT")),
    PropDef::new("align_active", PropDefault::Bool(false)),
    PropDef::new("relative", PropDefault::Bool(false)),
];
const ORBIT_PROPS: &[PropDef] =
    &[PropDef::new("angle", PropDefault::Float(0.0)), PropDef::new("type", PropDefault::Enum("ORBITLEFT"))];
const ROLL_PROPS: &[PropDef] =
    &[PropDef::new("angle", PropDefault::Float(0.0)), PropDef::new("type", PropDefault::Enum("ANGLE"))];
const ALL_PROPS: &[PropDef] = &[
    PropDef::new("use_all_regions", PropDefault::Bool(false)).skip_save(),
    PropDef::new("center", PropDefault::Bool(false)),
];
const SELECTED_PROPS: &[PropDef] = &[PropDef::new("use_all_regions", PropDefault::Bool(false)).skip_save()];

fn nav_type_of(idname: &str) -> NavType {
    match idname {
        "view3d.move" => NavType::Move,
        "view3d.zoom" => NavType::Zoom,
        "view3d.dolly" => NavType::Dolly,
        _ => NavType::Rotate,
    }
}

/// `viewrotate_invoke`, `viewmove_invoke`, `viewzoom_invoke`, `viewdolly_invoke`.
fn nav_invoke(p: &mut Program, op: &mut Operator, e: &Event) -> i32 {
    let nav_type = nav_type_of(op.idname);
    let use_cursor_init = op.boolean("use_cursor_init");
    if matches!(nav_type, NavType::Zoom | NavType::Dolly) && op.is_set("delta") {
        let delta = op.int("delta") as i32;
        let done = if nav_type == NavType::Zoom {
            nav::view_zoom_exec(p, delta, use_cursor_init)
        } else {
            nav::view_dolly_exec(p, delta, use_cursor_init)
        };
        return if done { status::FINISHED } else { status::CANCELLED };
    }
    let (ret, vod) = navigate_invoke(p, nav_type, e, use_cursor_init);
    if let Some(vod) = vod {
        op.customdata = Some(Box::new(vod));
    }
    ret
}

/// `view3d_navigate_modal_fn` (and `viewdolly_modal`), with `WM_operator_type_set` when the
/// navigation switches to another.
fn nav_modal(p: &mut Program, op: &mut Operator, e: &Event) -> i32 {
    let Some(mut vod) = op.customdata.take().and_then(|c| c.downcast::<ViewOpsData>().ok()) else {
        return status::CANCELLED;
    };
    let before = vod.nav_type;
    let ret = navigate_modal(p, &mut vod, e);
    if ret & status::RUNNING_MODAL != 0 {
        op.idname = vod.nav_type.idname();
        op.customdata = Some(vod);
    } else if before == NavType::Dolly && vod.nav_type != NavType::Dolly && ret & status::FINISHED != 0 {
        // Dolly calls the operator it switches to with the event.
        wmh::operator_invoke(p, vod.nav_type.idname(), Some(e), &[]);
    }
    ret
}

fn nav_cancel(p: &mut Program, op: &mut Operator) {
    if let Some(vod) = op.customdata.take().and_then(|c| c.downcast::<ViewOpsData>().ok()) {
        vod.end_navigation(p);
    }
}

/// `rna_enum_view3d_view_type` ... as `RV3D_VIEW_*`.
fn axis_view(id: &str) -> u8 {
    match id {
        "LEFT" => nav::RV3D_VIEW_LEFT,
        "RIGHT" => nav::RV3D_VIEW_RIGHT,
        "BOTTOM" => nav::RV3D_VIEW_BOTTOM,
        "TOP" => nav::RV3D_VIEW_TOP,
        "FRONT" => nav::RV3D_VIEW_FRONT,
        "BACK" => nav::RV3D_VIEW_BACK,
        _ => nav::RV3D_VIEW_USER,
    }
}

/// `V3D_VIEW_*` of view_orbit's and view_roll's "type" (`ANGLE` is 0).
fn step_dir(id: &str) -> i32 {
    match id {
        "ORBITLEFT" | "LEFT" => nav::V3D_VIEW_STEPLEFT,
        "ORBITRIGHT" | "RIGHT" => nav::V3D_VIEW_STEPRIGHT,
        "ORBITDOWN" => nav::V3D_VIEW_STEPDOWN,
        "ORBITUP" => nav::V3D_VIEW_STEPUP,
        _ => 0,
    }
}

fn finished(done: bool) -> i32 {
    if done { status::FINISHED } else { status::CANCELLED }
}

/// The 3D view's navigation operators (`VIEW3D_OT_rotate`, `_move`, `_zoom`, `_dolly`,
/// `_view_axis`, `_view_orbit`, `_view_roll`, `_view_persportho`, `_view_center_cursor`,
/// `_view_all`, `_view_selected`).
pub fn register(ots: &mut OperatorTypes<Program>) {
    let modal = [
        ("view3d.rotate", "Rotate View", "View3D Rotate Modal", NAV_PROPS),
        ("view3d.move", "Pan View", "View3D Move Modal", NAV_PROPS),
        ("view3d.zoom", "Zoom View", "View3D Zoom Modal", ZOOM_PROPS),
        ("view3d.dolly", "Dolly View", "View3D Dolly Modal", ZOOM_PROPS),
    ];
    for (idname, name, map, props) in modal {
        let mut ot = OperatorType::new(idname, name);
        let poll: fn(&Program) -> bool = match nav_type_of(idname) {
            NavType::Rotate => |p| poll_view3d(p, poll_lock(NavType::Rotate)),
            NavType::Move => |p| poll_view3d(p, poll_lock(NavType::Move)),
            NavType::Zoom => |p| poll_view3d(p, poll_lock(NavType::Zoom)),
            NavType::Dolly => |p| poll_view3d(p, poll_lock(NavType::Dolly)),
        };
        ot.poll = Some(poll);
        ot.invoke = Some(nav_invoke);
        ot.modal = Some(nav_modal);
        ot.cancel = Some(nav_cancel);
        ot.flag = otype_flag::BLOCKING | otype_flag::GRAB_CURSOR_XY;
        ot.modalkeymap = Some(map);
        ot.props = props;
        ots.append(ot);
    }
    // The steps poll `ED_operator_rv3d_user_region_poll` / `ED_operator_view3d_active` and the
    // locks their exec checks.
    let mut ot = OperatorType::new("view3d.view_axis", "View Axis");
    ot.poll = Some(|p: &Program| poll_view3d(p, 0));
    ot.exec = Some(|p: &mut Program, op: &mut Operator| {
        let view = axis_view(op.enum_id("type"));
        let tx = smooth_viewtx_get(p, op);
        finished(nav::view_axis_exec(p, view, op.boolean("align_active"), op.boolean("relative"), tx))
    });
    ot.props = AXIS_PROPS;
    ots.append(ot);
    let mut ot = OperatorType::new("view3d.view_orbit", "View Orbit");
    ot.poll = Some(|p: &Program| poll_view3d(p, nav::RV3D_LOCK_ROTATION));
    ot.exec = Some(|p: &mut Program, op: &mut Operator| {
        let angle = op.is_set("angle").then(|| op.float("angle") as f32);
        finished(nav::view_orbit_exec(p, step_dir(op.enum_id("type")), angle, smooth_viewtx_get(p, op)))
    });
    ot.props = ORBIT_PROPS;
    ots.append(ot);
    let mut ot = OperatorType::new("view3d.view_roll", "View Roll");
    ot.poll = Some(|p: &Program| poll_view3d(p, nav::RV3D_LOCK_ROTATION));
    ot.exec = Some(|p: &mut Program, op: &mut Operator| {
        let tx = smooth_viewtx_get(p, op);
        finished(nav::view_roll_exec(p, step_dir(op.enum_id("type")), op.float("angle") as f32, tx))
    });
    ot.props = ROLL_PROPS;
    ots.append(ot);
    let mut ot = OperatorType::new("view3d.view_persportho", "View Perspective/Orthographic");
    ot.poll = Some(|p: &Program| poll_view3d(p, 0));
    ot.exec = Some(|p: &mut Program, _: &mut Operator| finished(nav::view_persportho_exec(p)));
    ots.append(ot);
    let mut ot = OperatorType::new("view3d.view_center_cursor", "Center View to Cursor");
    ot.poll = Some(|p: &Program| poll_view3d(p, 0));
    ot.exec =
        Some(|p: &mut Program, op: &mut Operator| finished(nav::view_center_cursor_exec(p, smooth_viewtx_get(p, op))));
    ots.append(ot);
    let mut ot = OperatorType::new("view3d.view_all", "Frame All");
    ot.poll = Some(|p: &Program| poll_view3d(p, 0));
    ot.exec = Some(|p: &mut Program, op: &mut Operator| {
        let tx = smooth_viewtx_get(p, op);
        finished(nav::view_all_exec(p, op.boolean("center"), op.boolean("use_all_regions"), tx))
    });
    ot.props = ALL_PROPS;
    ots.append(ot);
    let mut ot = OperatorType::new("view3d.view_selected", "Frame Selected");
    ot.poll = Some(|p: &Program| poll_view3d(p, 0));
    ot.exec = Some(|p: &mut Program, op: &mut Operator| {
        let tx = smooth_viewtx_get(p, op);
        finished(nav::view_selected_exec(p, op.boolean("use_all_regions"), tx))
    });
    ot.props = SELECTED_PROPS;
    ots.append(ot);
    // `VIEW3D_OT_smoothview`: the steps of a smooth view, on its TIMER1 (the key map's).
    let mut ot = OperatorType::new("view3d.smoothview", "Smooth View");
    ot.poll = Some(|p: &Program| poll_view3d(p, 0));
    ot.invoke = Some(|p: &mut Program, _: &mut Operator, e: &Event| smoothview_invoke(p, e));
    ot.flag = otype_flag::INTERNAL;
    ots.append(ot);
}

impl Program {
    /// A navigation of a 3D view runs (the drawing then takes its faster path).
    #[must_use]
    pub fn is_navigating(&self) -> bool {
        self.modal.iter().any(|h| matches!(h, wmh::EventHandler::Op { op, .. } if op.idname.starts_with("view3d.")))
            || self.smooth.values().any(|(sms, _)| sms.is_some())
    }

    /// `ED_view3d_update_viewmat` for each 3D view region before drawing: the projection of its
    /// size, then the view matrices the navigation reads.
    pub fn update_view_matrices(&mut self) {
        let win = self.win;
        for aref in self.ctx.area_refs(win) {
            let Some(a) = self.ctx.area_mut(win, aref) else { continue };
            let Some(SpaceData::View3D(v3d)) = a.spacedata.first().map(|s| &s.data) else { continue };
            for r in a.regionbase.iter_mut() {
                let (winx, winy) = (i32::from(r.winx).max(1) as u32, i32::from(r.winy).max(1) as u32);
                if let RegionData::View3D(rv3d) = &mut r.data {
                    let setup = super::region_view(&self.file, &self.display, v3d, rv3d);
                    rv3d.winmat = setup.winmat(winx, winy).0;
                    nav::update_viewmat(rv3d);
                }
            }
        }
    }
}
