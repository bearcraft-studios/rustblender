// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! The window manager's timers: operators ask for a TIMER event every so often (smooth view,
//! continuous zoom, playback, jobs), and the event loop wakes for the nearest one.
//!
//! Ported from `source/blender/windowmanager/intern/wm_window.cc` (`WM_event_timer_add`,
//! `WM_event_timer_add_notifier`, `WM_event_timer_remove`, `WM_event_timer_remove_notifier`,
//! `WM_event_timer_sleep`, `wm_window_timers_delete_removed`, `wm_window_timers_process`) (v5.3.1).
//!
//! Times are seconds on the caller's clock (`BLI_time_now_seconds`): the app gives the time it
//! runs at, tests give their own. Events here are handled as they come (there is no queue), so
//! `WM_event_timer_remove` has no queued events to clear of the timer.

use crate::context::WindowId;
use crate::event_types::{EventType, TIMERAUTOSAVE, TIMERJOBS, TIMERNOTIFIER, is_timer};

/// `wmTimerFlags`.
pub mod timer_flag {
    pub const NO_FREE_CUSTOM_DATA: u32 = 1 << 0;
    pub const TAGGED_FOR_REMOVAL: u32 = 1 << 16;
}

/// Names a timer (the `wmTimer *` events and operators compare).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TimerId(u32);

/// `wmTimer`.
#[derive(Clone, Debug, Default)]
pub struct Timer {
    /// The window it is attached to (optional).
    pub win: Option<WindowId>,
    /// Set by the timer's user.
    pub time_step: f64,
    /// Set by the timer's user, goes to the event system.
    pub event_type: EventType,
    pub flags: u32,
    /// `customdata` as `WM_event_timer_add_notifier` uses it: the notifier to send.
    pub notifier: u32,
    /// Total running time in seconds.
    pub time_duration: f64,
    /// Time since the previous step in seconds.
    pub time_delta: f64,
    /// When it last ran, when it runs next, when it began.
    pub time_last: f64,
    pub time_next: f64,
    pub time_start: f64,
    /// Asleep timers don't run.
    pub sleep: bool,
}

/// What a timer that came due asks for (`wm_window_timers_process`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fired {
    /// A TIMER event for the window, with the timer as its custom data.
    Event { win: WindowId, event_type: EventType, timer: TimerId },
    /// `wm_jobs_timer`.
    Jobs(TimerId),
    /// `wm_autosave_timer`.
    Autosave(TimerId),
    /// `WM_main_add_notifier` with the timer's notifier.
    Notifier(u32),
}

/// `wmWindowManagerRuntime::timers`.
#[derive(Clone, Debug, Default)]
pub struct Timers {
    list: Vec<(TimerId, Timer)>,
    next: u32,
}

impl Timers {
    fn push(&mut self, wt: Timer) -> TimerId {
        self.next = self.next.wrapping_add(1);
        let id = TimerId(self.next);
        self.list.push((id, wt));
        id
    }

    /// `WM_event_timer_add`: a TIMER-kind event for `win` each `time_step` seconds from `now`.
    pub fn add(&mut self, win: Option<WindowId>, event_type: EventType, time_step: f64, now: f64) -> TimerId {
        debug_assert!(is_timer(event_type) && time_step >= 0.0);
        self.push(Timer {
            event_type,
            time_last: now,
            time_next: now + time_step,
            time_start: now,
            time_step,
            win,
            ..Timer::default()
        })
    }

    /// `WM_event_timer_add_notifier`: a notifier sent each `time_step` seconds.
    pub fn add_notifier(&mut self, win: Option<WindowId>, notifier: u32, time_step: f64, now: f64) -> TimerId {
        debug_assert!(time_step >= 0.0);
        self.push(Timer {
            event_type: TIMERNOTIFIER,
            time_last: now,
            time_next: now + time_step,
            time_start: now,
            time_step,
            win,
            notifier,
            ..Timer::default()
        })
    }

    /// `WM_event_timer_remove` (and `_notifier`): tagged, then gone at the next processing.
    pub fn remove(&mut self, timer: TimerId) {
        if let Some((_, wt)) = self.list.iter_mut().find(|(id, _)| *id == timer) {
            wt.flags |= timer_flag::TAGGED_FOR_REMOVAL;
            wt.notifier = 0;
        }
    }

    /// `WM_event_timer_sleep`.
    pub fn sleep(&mut self, timer: TimerId, do_sleep: bool) {
        if let Some((_, wt)) = self.list.iter_mut().find(|(id, _)| *id == timer)
            && wt.flags & timer_flag::TAGGED_FOR_REMOVAL == 0
        {
            wt.sleep = do_sleep;
        }
    }

    /// A timer that hasn't been removed.
    #[must_use]
    pub fn get(&self, timer: TimerId) -> Option<&Timer> {
        self.list
            .iter()
            .find(|(id, wt)| *id == timer && wt.flags & timer_flag::TAGGED_FOR_REMOVAL == 0)
            .map(|(_, wt)| wt)
    }

    /// `wm_window_timers_delete_removed`.
    pub fn delete_removed(&mut self) {
        self.list.retain(|(_, wt)| wt.flags & timer_flag::TAGGED_FOR_REMOVAL == 0);
    }

    /// Timers that are attached to a window that closes go with it (`wm_window_free`).
    pub fn remove_window(&mut self, win: WindowId) {
        for (_, wt) in &mut self.list {
            if wt.win == Some(win) {
                wt.flags |= timer_flag::TAGGED_FOR_REMOVAL;
            }
        }
        self.delete_removed();
    }

    /// `wm_window_timers_process`: the timers due at `now` step on and say what they ask for, at
    /// most one event each a round. `sleep` (seconds the loop would sleep, 0 for none) is
    /// shortened to the nearest timer when nothing came due.
    pub fn process(&mut self, now: f64, sleep: &mut f64) -> Vec<Fired> {
        let mut fired = Vec::new();
        let mut has_event = false;
        let mut ntime_min = f64::MAX;
        for (id, wt) in &mut self.list {
            if wt.flags & timer_flag::TAGGED_FOR_REMOVAL != 0 || wt.sleep {
                continue;
            }
            if wt.time_next >= now {
                if !has_event && *sleep != 0.0 {
                    ntime_min = ntime_min.min(wt.time_next);
                }
                continue;
            }
            wt.time_delta = now - wt.time_last;
            wt.time_duration += wt.time_delta;
            wt.time_last = now;
            wt.time_next = wt.time_start;
            if wt.time_step != 0.0 {
                wt.time_next += wt.time_step * (wt.time_duration / wt.time_step).ceil();
            }
            match wt.event_type {
                TIMERJOBS => fired.push(Fired::Jobs(*id)),
                TIMERAUTOSAVE => fired.push(Fired::Autosave(*id)),
                TIMERNOTIFIER => fired.push(Fired::Notifier(wt.notifier)),
                event_type => {
                    if let Some(win) = wt.win {
                        fired.push(Fired::Event { win, event_type, timer: *id });
                        has_event = true;
                    }
                }
            }
        }
        if !has_event && *sleep != 0.0 && ntime_min != f64::MAX {
            // Blender rounds the microseconds up so the timer is surely due when the loop wakes.
            let next = ((ntime_min - now) * 1e6).ceil() / 1e6;
            if next < *sleep {
                *sleep = next;
            }
        }
        self.delete_removed();
        fired
    }

    /// When the nearest timer that runs comes due, for the event loop to wake at.
    #[must_use]
    pub fn next_due(&self) -> Option<f64> {
        self.list
            .iter()
            .filter(|(_, wt)| wt.flags & timer_flag::TAGGED_FOR_REMOVAL == 0 && !wt.sleep)
            .map(|(_, wt)| wt.time_next)
            .min_by(f64::total_cmp)
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::event_types::{TIMER, TIMER1};
    use crate::list::IdList;

    fn window() -> WindowId {
        let mut l: IdList<crate::context::Window> = IdList::new();
        l.push(crate::context::Window::default())
    }

    #[test]
    fn timer_steps_keep_to_their_start() {
        let win = window();
        let mut t = Timers::default();
        let id = t.add(Some(win), TIMER1, 0.01, 100.0);
        let mut sleep = 0.010;
        // Not due yet: the loop's sleep is shortened to it (rounded up to a microsecond).
        assert!(t.process(100.004, &mut sleep).is_empty());
        assert!((sleep - 0.006).abs() < 2e-6, "{sleep}");
        let mut sleep = 0.005;
        assert!(t.process(100.004, &mut sleep).is_empty());
        assert_eq!(sleep, 0.005);
        // Late by 25 ms: one event, the next step at the start plus three steps.
        let f = t.process(100.025, &mut 0.0);
        assert_eq!(f, vec![Fired::Event { win, event_type: TIMER1, timer: id }]);
        let wt = t.get(id).unwrap();
        assert!((wt.time_duration - 0.025).abs() < 1e-9 && (wt.time_delta - 0.025).abs() < 1e-9);
        assert!((wt.time_next - 100.03).abs() < 1e-9);
        assert_eq!(t.next_due(), Some(wt.time_next));
        // Asleep, then removed.
        t.sleep(id, true);
        assert!(t.process(100.5, &mut 0.0).is_empty());
        t.sleep(id, false);
        t.remove(id);
        assert!(t.get(id).is_none());
        assert!(t.process(101.0, &mut 0.0).is_empty());
        assert!(t.is_empty());
    }

    #[test]
    fn timer_kinds_and_steps_of_zero() {
        let win = window();
        let mut t = Timers::default();
        let n = t.add_notifier(None, 7, 0.0, 0.0);
        let jobs = t.add(Some(win), TIMERJOBS, 0.5, 0.0);
        let free = t.add(None, TIMER, 0.0, 0.0);
        let f = t.process(1.0, &mut 0.0);
        assert_eq!(f, vec![Fired::Notifier(7), Fired::Jobs(jobs)]);
        // A step of zero runs again at its start time, so every round.
        assert_eq!(t.get(n).unwrap().time_next, 0.0);
        assert_eq!(t.get(free).unwrap().time_next, 0.0);
        t.remove_window(win);
        assert!(t.get(jobs).is_none() && t.get(n).is_some());
    }
}
