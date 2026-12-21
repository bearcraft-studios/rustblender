// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! The View2D operators as the program registers them (`ED_operatortypes_view2d`): the program is
//! their context, the region the event system set. Ported from the `VIEW2D_OT_*` definitions of
//! editors/interface/view2d/view2d_ops.cc (v5.3.1); their work is in
//! `editors::interface::view2d_ops`.
//!
//! Not registered yet, so the key maps' items answer "not ported: <name>": view2d.scroller_activate,
//! view2d.zoom_border, view2d.ndof, view2d.smoothview, view2d.edge_pan. view2d.zoom's drag
//! (its invoke and modal) answers "not ported: view2d.zoom (drag)" and passes the event on.

use super::Program;
use editors::interface::style::style_default;
use editors::interface::view2d_ops::{self as ops, PanData, ScrollDir, Target, ZOOMFAC_DEFAULT};
use windowmanager::event::Event;
use windowmanager::handlers::HandlerContext;
use windowmanager::keymap::KmiValue;
use windowmanager::operator::{Operator, OperatorType, OperatorTypes, PropDef, PropDefault, otype_flag, status};

fn target(p: &Program) -> Option<Target> {
    Some(Target { win: p.win, area: p.ctx.area?, region: p.ctx.region? })
}

/// Runs `f` on the region in context and logs what it left out.
fn with<R>(
    p: &mut Program,
    none: R,
    f: impl FnOnce(&mut windowmanager::Context, Target, &mut Vec<&'static str>) -> R,
) -> R {
    let Some(t) = target(p) else { return none };
    let mut missing = Vec::new();
    let r = f(&mut p.ctx, t, &mut missing);
    for m in missing {
        p.not_ported(m);
    }
    r
}

fn pan_poll(p: &Program) -> bool {
    target(p).is_some_and(|t| ops::view_pan_poll(&p.ctx, t))
}

fn zoom_poll(p: &Program) -> bool {
    target(p).is_some_and(|t| ops::zoom_poll(&p.ctx, t))
}

fn view2d_poll(p: &Program) -> bool {
    target(p).is_some_and(|t| ops::view2d_poll(&p.ctx, t))
}

fn scroll(p: &mut Program, op: &Operator, dir: ScrollDir) -> i32 {
    let page = op.is_set("page") && op.boolean("page");
    let pointer = p.events.state.xy;
    with(p, status::CANCELLED, |c, t, m| ops::scroll_exec(c, t, dir, page, pointer, m))
}

fn pan_invoke(p: &mut Program, op: &mut Operator, e: &Event) -> i32 {
    let (ret, vpd) = with(p, (status::CANCELLED, None), |c, t, m| ops::pan_invoke(c, t, e.kind, e.xy, e.prev_xy, m));
    if let Some(vpd) = vpd {
        op.set("deltax", KmiValue::Int(0));
        op.set("deltay", KmiValue::Int(0));
        op.customdata = Some(Box::new(vpd));
    }
    ret
}

fn pan_modal(p: &mut Program, op: &mut Operator, e: &Event) -> i32 {
    let Some(mut vpd) = op.customdata.take().and_then(|c| c.downcast::<PanData>().ok()) else {
        return status::CANCELLED;
    };
    let ret = with(p, status::CANCELLED, |c, t, m| ops::pan_modal(c, t, &mut vpd, e.kind, e.val, e.xy, m));
    if ret & status::RUNNING_MODAL != 0 {
        op.customdata = Some(vpd);
    } else {
        op.set("deltax", KmiValue::Int(i64::from(vpd.startx - vpd.lastx)));
        op.set("deltay", KmiValue::Int(i64::from(vpd.starty - vpd.lasty)));
    }
    ret
}

fn zoom_factors(p: &Program, op: &Operator, default: f32) -> [f32; 2] {
    let given = |n: &str| op.is_set(n).then(|| op.float(n) as f32);
    let given = [given("zoomfacx"), given("zoomfacy")];
    target(p).map_or([0.0; 2], |t| ops::zoomstep_factors(&p.ctx, t, given, default))
}

fn zoomstep_exec(p: &mut Program, op: &mut Operator, default: f32) -> i32 {
    let fac = zoom_factors(p, op, default);
    with(p, status::CANCELLED, |c, t, m| ops::zoomstep_exec(c, t, None, fac, m))
}

fn zoomstep_invoke(p: &mut Program, op: &mut Operator, e: &Event, default: f32) -> i32 {
    let fac = zoom_factors(p, op, default);
    with(p, status::CANCELLED, |c, t, m| {
        let rect = c.region(t.win, t.area, t.region).map(|r| r.winrct).unwrap_or(windowmanager::rct::ZERO);
        ops::zoomstep_invoke(c, t, [e.xy[0] - rect.xmin, e.xy[1] - rect.ymin], fac, m)
    })
}

const PAN_PROPS: &[PropDef] =
    &[PropDef::new("deltax", PropDefault::Int(0)), PropDef::new("deltay", PropDefault::Int(0))];

const SCROLL_PROPS: &[PropDef] = &[
    PropDef::new("deltax", PropDefault::Int(0)),
    PropDef::new("deltay", PropDefault::Int(0)),
    PropDef::new("page", PropDefault::Bool(false)),
];

const ZOOM_IN_PROPS: &[PropDef] = &[
    PropDef::new("zoomfacx", PropDefault::Float(ZOOMFAC_DEFAULT as f64)),
    PropDef::new("zoomfacy", PropDefault::Float(ZOOMFAC_DEFAULT as f64)),
];

const ZOOM_OUT_PROPS: &[PropDef] = &[
    PropDef::new("zoomfacx", PropDefault::Float(-ZOOMFAC_DEFAULT as f64)),
    PropDef::new("zoomfacy", PropDefault::Float(-ZOOMFAC_DEFAULT as f64)),
];

const ZOOM_PROPS: &[PropDef] = &[
    PropDef::new("deltax", PropDefault::Float(0.0)),
    PropDef::new("deltay", PropDefault::Float(0.0)),
    PropDef::new("use_cursor_init", PropDefault::Bool(true)),
];

/// `ED_operatortypes_view2d`, as far as it is ported.
pub fn register(ots: &mut OperatorTypes<Program>) {
    let mut ot = OperatorType::new("view2d.pan", "Pan View");
    ot.poll = Some(pan_poll);
    ot.exec = Some(|p: &mut Program, op: &mut Operator| {
        let (dx, dy) = (op.int("deltax") as i32, op.int("deltay") as i32);
        with(p, status::CANCELLED, |c, t, m| ops::pan_exec(c, t, dx, dy, m))
    });
    ot.invoke = Some(pan_invoke);
    ot.modal = Some(pan_modal);
    ot.cancel = Some(|p: &mut Program, op: &mut Operator| {
        op.customdata = None;
        with(p, (), |c, t, _| ops::pan_cancel(c, t));
    });
    ot.flag = otype_flag::BLOCKING | otype_flag::GRAB_CURSOR_XY;
    ot.props = PAN_PROPS;
    ots.append(ot);
    let scrolls: [(&'static str, &'static str, ScrollDir, &'static [PropDef]); 4] = [
        ("view2d.scroll_right", "Scroll Right", ScrollDir::Right, PAN_PROPS),
        ("view2d.scroll_left", "Scroll Left", ScrollDir::Left, PAN_PROPS),
        ("view2d.scroll_down", "Scroll Down", ScrollDir::Down, SCROLL_PROPS),
        ("view2d.scroll_up", "Scroll Up", ScrollDir::Up, SCROLL_PROPS),
    ];
    for (idname, name, dir, props) in scrolls {
        let mut ot = OperatorType::new(idname, name);
        ot.poll = Some(pan_poll);
        ot.exec = Some(match dir {
            ScrollDir::Right => |p: &mut Program, op: &mut Operator| scroll(p, op, ScrollDir::Right),
            ScrollDir::Left => |p: &mut Program, op: &mut Operator| scroll(p, op, ScrollDir::Left),
            ScrollDir::Down => |p: &mut Program, op: &mut Operator| scroll(p, op, ScrollDir::Down),
            ScrollDir::Up => |p: &mut Program, op: &mut Operator| scroll(p, op, ScrollDir::Up),
        });
        ot.props = props;
        ots.append(ot);
    }
    let mut ot = OperatorType::new("view2d.zoom_in", "Zoom In");
    ot.poll = Some(zoom_poll);
    ot.exec = Some(|p: &mut Program, op: &mut Operator| zoomstep_exec(p, op, ZOOMFAC_DEFAULT));
    ot.invoke = Some(|p: &mut Program, op: &mut Operator, e: &Event| zoomstep_invoke(p, op, e, ZOOMFAC_DEFAULT));
    ot.props = ZOOM_IN_PROPS;
    ots.append(ot);
    let mut ot = OperatorType::new("view2d.zoom_out", "Zoom Out");
    ot.poll = Some(zoom_poll);
    ot.exec = Some(|p: &mut Program, op: &mut Operator| zoomstep_exec(p, op, -ZOOMFAC_DEFAULT));
    ot.invoke = Some(|p: &mut Program, op: &mut Operator, e: &Event| zoomstep_invoke(p, op, e, -ZOOMFAC_DEFAULT));
    ot.props = ZOOM_OUT_PROPS;
    ots.append(ot);
    let mut ot = OperatorType::new("view2d.zoom", "Zoom 2D View");
    ot.poll = Some(zoom_poll);
    ot.exec = Some(|p: &mut Program, op: &mut Operator| {
        let delta = [op.float("deltax") as f32, op.float("deltay") as f32];
        let use_cursor_init = op.boolean("use_cursor_init");
        with(p, status::CANCELLED, |c, t, m| ops::zoomdrag_exec(c, t, delta, use_cursor_init, m))
    });
    ot.invoke = Some(|p: &mut Program, _: &mut Operator, _: &Event| {
        p.not_ported("view2d.zoom (drag)");
        status::PASS_THROUGH
    });
    ot.flag = otype_flag::BLOCKING | otype_flag::GRAB_CURSOR_XY;
    ot.props = ZOOM_PROPS;
    ots.append(ot);
    let mut ot = OperatorType::new("view2d.reset", "Reset View");
    ot.poll = Some(view2d_poll);
    ot.exec = Some(|p: &mut Program, _: &mut Operator| {
        let panelzoom = style_default().panelzoom;
        with(p, status::CANCELLED, |c, t, m| ops::reset_exec(c, t, panelzoom, m))
    });
    ots.append(ot);
}
