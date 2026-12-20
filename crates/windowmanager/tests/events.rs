// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Clicks, double clicks and drags made of presses, releases and moves, as `wm_handlers_do`
//! makes them, with the factory preferences' thresholds (3 pixels, 350 ms).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use windowmanager::event::{EventState, action};
use windowmanager::event_types::*;

fn run(steps: &[(EventType, i16, [i32; 2], u64)]) -> Vec<(EventType, i16, i8)> {
    let u = windowmanager::userdef::factory();
    let mut s = EventState::default();
    let mut seen = Vec::new();
    for &(kind, val, xy, t) in steps {
        let mut e = s.add(&u, kind, val, xy, "", t);
        s.handlers_do(&u, &mut e, |e| {
            if !is_mouse_motion(e.kind) {
                seen.push((e.kind, e.val, e.direction));
            }
            action::CONTINUE
        });
    }
    seen
}

#[test]
fn a_press_and_release_in_place_is_a_click() {
    let seen = run(&[
        (MOUSEMOVE, 0, [10, 10], 0),
        (LEFTMOUSE, KM_PRESS, [10, 10], 0),
        (MOUSEMOVE, 0, [12, 10], 5),
        (LEFTMOUSE, KM_RELEASE, [12, 10], 9),
    ]);
    assert_eq!(seen, [(LEFTMOUSE, KM_PRESS, 0), (LEFTMOUSE, KM_RELEASE, 0), (LEFTMOUSE, KM_CLICK, 0)]);
}

#[test]
fn moving_past_the_threshold_is_a_drag_and_no_click() {
    let seen = run(&[
        (MOUSEMOVE, 0, [10, 10], 0),
        (LEFTMOUSE, KM_PRESS, [10, 10], 0),
        (MOUSEMOVE, 0, [30, 11], 5),
        (LEFTMOUSE, KM_RELEASE, [30, 11], 9),
    ]);
    assert_eq!(
        seen,
        [(LEFTMOUSE, KM_PRESS, 0), (LEFTMOUSE, KM_PRESS_DRAG, KM_DIRECTION_E), (LEFTMOUSE, KM_RELEASE, 0)]
    );
}

#[test]
fn a_second_press_soon_after_is_a_double_click() {
    let quick = run(&[
        (LEFTMOUSE, KM_PRESS, [0, 0], 0),
        (LEFTMOUSE, KM_RELEASE, [0, 0], 50),
        (LEFTMOUSE, KM_PRESS, [0, 0], 200),
    ]);
    // Unhandled as a double click, it is given again as a press.
    assert_eq!(quick[2..], [(LEFTMOUSE, KM_CLICK, 0), (LEFTMOUSE, KM_DBL_CLICK, 0), (LEFTMOUSE, KM_PRESS, 0)]);
    let slow = run(&[
        (LEFTMOUSE, KM_PRESS, [0, 0], 0),
        (LEFTMOUSE, KM_RELEASE, [0, 0], 50),
        (LEFTMOUSE, KM_PRESS, [0, 0], 400),
    ]);
    assert_eq!(slow.iter().filter(|s| s.1 == KM_PRESS).count(), 2);
}
