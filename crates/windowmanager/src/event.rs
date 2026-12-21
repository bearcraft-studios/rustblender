// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Ported from `source/blender/windowmanager/intern/wm_event_system.cc` (adding events to a
//! window's queue, and the clicks, double clicks and drags made of presses and releases while
//! they are handled) and `wm_event_query.cc` (drag thresholds). The handlers themselves are
//! the caller's: `handlers_do` runs them with the event as it is and again as the click or drag
//! it also is, as `wm_handlers_do` does.

use crate::event_types::*;
use dna::UserDef;

/// `eHandlerActionFlag`.
pub mod action {
    pub const CONTINUE: u8 = 0;
    pub const BREAK: u8 = 1 << 0;
    pub const HANDLED: u8 = 1 << 1;
    /// `WM_HANDLER_MODAL`: a modal handler took it; doesn't stop others.
    pub const MODAL: u8 = 1 << 2;
}

/// `wm_action_not_handled`.
#[must_use]
pub fn not_handled(a: u8) -> bool {
    a == action::CONTINUE || a == (action::BREAK | action::MODAL)
}

/// `eWM_EventFlag`.
pub mod event_flag {
    pub const IS_REPEAT: u8 = 1 << 0;
    pub const FORCE_DRAG_THRESHOLD: u8 = 1 << 2;
}

/// `wmEvent`: what happened, where, with which keys held, and what came before.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Event {
    pub kind: EventType,
    pub val: i16,
    /// In window pixels from the lower left corner.
    pub xy: [i32; 2],
    /// Typed text (`utf8_buf`).
    pub utf8: String,
    pub modifier: u8,
    pub direction: i8,
    pub keymodifier: EventType,
    pub flag: u8,
    pub is_tablet: bool,
    pub prev_type: EventType,
    pub prev_val: i16,
    pub prev_xy: [i32; 2],
    pub prev_press_type: EventType,
    pub prev_press_xy: [i32; 2],
    pub prev_press_modifier: u8,
    pub prev_press_keymodifier: EventType,
    /// The timer a TIMER event comes from (`custom == EVT_DATA_TIMER`, `customdata`).
    pub timer: Option<crate::timer::TimerId>,
}

/// What a window keeps between events (`wmWindow::eventstate` and the queue's flags).
#[derive(Clone, Debug, Default)]
pub struct EventState {
    pub state: Event,
    pub prev_press_time_ms: u64,
    pub check_click: bool,
    pub check_drag: bool,
    pub check_drag_handled: bool,
}

/// `WM_event_drag_threshold`.
#[must_use]
pub fn drag_threshold(u: &UserDef, e: &Event) -> i32 {
    let t = if is_mouse_button(e.prev_press_type) {
        if e.is_tablet { u.drag_threshold_tablet } else { u.drag_threshold_mouse }
    } else {
        u.drag_threshold
    };
    (f32::from(t) * u.scale_factor) as i32
}

/// `WM_event_drag_test`.
#[must_use]
pub fn drag_test(u: &UserDef, e: &Event, from: [i32; 2]) -> bool {
    let t = drag_threshold(u, e);
    (e.xy[0] - from[0]).abs() > t || (e.xy[1] - from[1]).abs() > t
}

/// `WM_event_drag_direction`: one of eight directions, `KM_DIRECTION_N` first, going round.
#[must_use]
pub fn drag_direction(e: &Event) -> i8 {
    let d = [(e.xy[0] - e.prev_press_xy[0]) as f32, (e.xy[1] - e.prev_press_xy[1]) as f32];
    let angle = d[1].atan2(d[0]);
    let mut val = KM_DIRECTION_E;
    let pi = std::f32::consts::PI;
    for (n, dir) in [KM_DIRECTION_NE, KM_DIRECTION_N, KM_DIRECTION_NW, KM_DIRECTION_W].into_iter().enumerate() {
        if angle > pi * (0.125 + 0.25 * n as f32) {
            val = dir;
        }
    }
    for (n, dir) in [KM_DIRECTION_SE, KM_DIRECTION_S, KM_DIRECTION_SW, KM_DIRECTION_W].into_iter().enumerate() {
        if angle < -pi * (0.125 + 0.25 * n as f32) {
            val = dir;
        }
    }
    val
}

impl EventState {
    /// `wm_event_add_ghostevent` for the pointer, its buttons, the wheel and keys: the event with
    /// what came before it filled in. `time_ms` tells double clicks apart.
    pub fn add(&mut self, u: &UserDef, kind: EventType, val: i16, xy: [i32; 2], utf8: &str, time_ms: u64) -> Event {
        let s = &mut self.state;
        let mut e = Event { kind, val, xy, utf8: utf8.to_owned(), ..s.clone() };
        e.flag = 0;
        e.direction = 0;
        if is_mouse_motion(kind) {
            e.prev_xy = s.xy;
            s.xy = xy;
            return e;
        }
        e.xy = s.xy;
        if is_key_modifier(kind) {
            let bit = match kind {
                EVT_LEFTSHIFTKEY | EVT_RIGHTSHIFTKEY => KM_SHIFT,
                EVT_LEFTCTRLKEY | EVT_RIGHTCTRLKEY => KM_CTRL,
                EVT_LEFTALTKEY | EVT_RIGHTALTKEY => KM_ALT,
                EVT_OSKEY => KM_OSKEY,
                _ => KM_HYPER,
            };
            s.modifier = if val == KM_PRESS { s.modifier | bit } else { s.modifier & !bit };
            e.modifier = s.modifier;
        }
        if val == KM_PRESS && s.kind == kind && s.val == KM_PRESS && !is_mouse_wheel(kind) {
            e.flag |= event_flag::IS_REPEAT;
        }
        // `wm_event_prev_values_set`.
        e.prev_type = s.kind;
        e.prev_val = s.val;
        (s.kind, s.val) = (kind, val);
        if val == KM_PRESS && e.flag & event_flag::IS_REPEAT == 0 && !is_mouse_wheel(kind) {
            // `wm_event_is_double_click`, then `wm_event_prev_click_set`.
            let double = e.prev_type == kind
                && e.prev_val == KM_RELEASE
                && !(is_mouse_button(kind) && drag_test(u, &e, e.prev_press_xy))
                && time_ms.saturating_sub(self.prev_press_time_ms) < u64::from(u.dbl_click_time.max(0) as u16);
            if double {
                e.val = KM_DBL_CLICK;
            }
            self.prev_press_time_ms = time_ms;
            s.prev_press_type = kind;
            s.prev_press_xy = e.xy;
            s.prev_press_modifier = s.modifier;
            s.prev_press_keymodifier = s.keymodifier;
            e.prev_press_type = kind;
            e.prev_press_xy = e.xy;
            e.prev_press_modifier = s.modifier;
            e.prev_press_keymodifier = s.keymodifier;
        }
        e
    }

    /// `wm_handlers_do`: the handlers given the event, then, if it went unhandled, the click it
    /// ends or the drag it begins.
    pub fn handlers_do(&mut self, u: &UserDef, e: &mut Event, mut handlers: impl FnMut(&Event) -> u8) -> u8 {
        let mut a = handlers(e);
        if is_mouse_motion(e.kind) {
            if a & action::BREAK == 0 || not_handled(a) {
                if self.check_drag
                    && (e.flag & event_flag::FORCE_DRAG_THRESHOLD != 0 || drag_test(u, e, e.prev_press_xy))
                {
                    self.check_drag_handled = true;
                    let mut d = e.clone();
                    d.val = KM_PRESS_DRAG;
                    d.kind = e.prev_press_type;
                    d.modifier = e.prev_press_modifier;
                    d.keymodifier = e.prev_press_keymodifier;
                    d.direction = drag_direction(e);
                    a |= handlers(&d);
                    self.check_click = false;
                    if !(a & action::BREAK == 0 || not_handled(a)) {
                        self.check_drag = false;
                    }
                }
            } else {
                self.check_drag = false;
            }
        } else if is_keyboard_or_button(e.kind) {
            if not_handled(a) {
                if e.val == KM_PRESS && e.flag & event_flag::IS_REPEAT == 0 {
                    self.check_click = true;
                    self.check_drag = true;
                    self.check_drag_handled = false;
                } else if e.val == KM_RELEASE
                    && self.check_drag
                    && !(e.prev_press_type != e.kind && (is_key_modifier(e.kind) || e.kind == e.prev_press_keymodifier))
                {
                    self.check_drag = false;
                }
                if e.val == KM_RELEASE {
                    if e.prev_press_type == e.kind && e.prev_val == KM_PRESS && self.check_click {
                        if drag_test(u, e, e.prev_press_xy) {
                            self.check_click = false;
                            self.check_drag = false;
                        } else {
                            let mut c = e.clone();
                            c.xy = e.prev_press_xy;
                            c.val = KM_CLICK;
                            a |= handlers(&c);
                        }
                    }
                } else if e.val == KM_DBL_CLICK {
                    let mut p = e.clone();
                    p.val = KM_PRESS;
                    a |= handlers(&p);
                    if !not_handled(a) {
                        e.val = KM_PRESS;
                    }
                }
            } else {
                self.check_click = false;
                self.check_drag = false;
            }
        } else if (is_mouse_wheel(e.kind) || is_mouse_gesture(e.kind))
            && !not_handled(a)
            && is_key_modifier(e.prev_type)
        {
            self.check_click = false;
        }
        a
    }
}
