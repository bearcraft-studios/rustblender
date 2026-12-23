// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Ported from `source/blender/editors/interface/interface_handlers.cc` (the button under the
//! pointer and its states: highlighted, a number dragged, a value typed) and the handler order
//! of `wm_event_do_handlers` (open menus first, then the region under the pointer). The
//! program is the context the event system and the operators run in: key map items call
//! operators through `windowmanager::handlers`, and the buttons are the regions' UI handler.
//! What isn't ported answers "not ported: <name>" in the log, once a run.

use super::drag_toggle::Home;
use super::{ButtonAt, Content, Program};
use editors::interface::button::{Button, ButtonType, Extra, Scale};
use editors::interface::property::PropertyUi;
use std::rc::Rc;
use windowmanager::event::{Event, action};
use windowmanager::event_types::*;
use windowmanager::handlers::{self as wmh, HandlerContext, KeymapPoll, Target};
use windowmanager::keymap::{KeyConfig, KeyMap};
use windowmanager::operator::{Operator, OperatorType, OperatorTypes, PropDef, PropDefault, status};
use windowmanager::timer::Fired;

/// `HandleButtonState`, for the states that exist so far.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    NumEditing,
    TextEditing,
}

/// `HandleButtonData`: the button that has the pointer or the keyboard, and its edit.
#[derive(Clone, Debug)]
pub struct Active {
    pub at: ButtonAt,
    pub state: State,
    pub startvalue: f64,
    pub value: f64,
    pub dragstartx: i32,
    pub draglock: bool,
    pub dragchange: bool,
    /// What is being typed (`HandleButtonData::text_edit`).
    pub text: String,
    /// All of it is selected, as when typing begins: the first key replaces it.
    pub select_all: bool,
    /// The field of a property that is text; none while a number is typed.
    pub field: Option<Box<super::list_ops::TextEdit>>,
}

/// `UI_PRECISION_FLOAT_SCALE`.
const PRECISION_FLOAT_SCALE: f64 = 0.01;

/// `button_is_float` and the number button's step and scale (`ButtonNumber`).
fn number_of(b: &Button) -> (f32, Scale) {
    match &b.extra {
        Extra::Slider { step_size, scale, .. } => (*step_size, *scale),
        _ => (1.0, Scale::Linear),
    }
}

impl Program {
    /// An event from the system (`wm_event_add_ghostevent`), handled at once with the clicks and
    /// drags it makes. `time_ms` is when it came, for double clicks.
    pub fn event(&mut self, kind: EventType, val: i16, xy: [i32; 2], utf8: &str, time_ms: u64) -> u8 {
        let user = self.ctx.user;
        let mut events = std::mem::take(&mut self.events);
        let mut e = events.add(&user, kind, val, xy, utf8, time_ms);
        self.eventstate_modifier = e.modifier;
        // Menus take every event while they are open (`wm_handler_ui_call` of a menu's block among
        // the window's modal handlers), and so does a button that is held, dragged or typed into,
        // wherever the pointer goes (`handler_region_menu`).
        let popups = !self.popups.is_empty();
        let held = self.list_drag.is_some() || self.view_hold.is_some();
        let modal = popups || self.active.is_some() || self.toggling.is_some() || held;
        self.pointer = e.xy;
        if self.item_press_event(&e) {
            self.events = events;
            self.do_notifiers();
            return action::BREAK;
        }
        let mut done = action::CONTINUE;
        if modal {
            done = events.handlers_do(&user, &mut e, |e| self.handle(e));
        }
        if !popups && done & action::BREAK == 0 {
            done |= self.do_handlers(&mut events, &mut e);
        }
        self.events = events;
        self.do_notifiers();
        done
    }

    /// `wm_window_timers_process` for the window at `now` (seconds on the timers' clock): each
    /// timer that came due sends its TIMER event (`wm_event_init_from_window`: the window's last
    /// event state with the timer's kind, `KM_NOTHING`), and what isn't ported says so. Returns
    /// when the nearest timer comes due, for the loop to wake at.
    pub fn timers_process(&mut self, now: f64) -> Option<f64> {
        let fired = self.ctx.timers.process(now, &mut 0.0);
        for f in fired {
            match f {
                Fired::Event { win, event_type, timer } if win == self.win => {
                    let mut events = std::mem::take(&mut self.events);
                    let mut e = Event {
                        kind: event_type,
                        val: KM_NOTHING,
                        keymodifier: 0,
                        flag: 0,
                        utf8: String::new(),
                        timer: Some(timer),
                        ..events.state.clone()
                    };
                    self.item_press_event(&e);
                    // Timers pass through open menus to every area (`wm_event_always_pass`).
                    if !self.popups.is_empty() {
                        self.handle(&e);
                    }
                    self.do_handlers(&mut events, &mut e);
                    self.events = events;
                }
                Fired::Event { .. } => {}
                Fired::Jobs(_) => HandlerContext::not_ported(self, "wm_jobs_timer"),
                Fired::Autosave(_) => HandlerContext::not_ported(self, "wm_autosave_timer"),
                Fired::Notifier(_) => HandlerContext::not_ported(self, "notifiers from timers (WM_main_add_notifier)"),
            }
        }
        self.ctx.timers.next_due()
    }

    /// `wm_event_do_handlers` past the menus: the window's modal handlers, the area under the
    /// pointer (or every area, for events that always pass), the window's handlers.
    fn do_handlers(&mut self, events: &mut windowmanager::event::EventState, e: &mut Event) -> u8 {
        let all = wmh::event_always_pass(e);
        let areas: Vec<(windowmanager::AreaRef, Vec<windowmanager::RegionId>)> = if all {
            self.ctx
                .area_refs(self.win)
                .into_iter()
                .filter_map(|a| Some((a, self.ctx.area(self.win, a)?.regionbase.ids())))
                .collect()
        } else {
            editors::screen::query::event_target(&self.ctx, self.win, e.xy)
                .map(|t| (t.area, t.region.into_iter().collect()))
                .into_iter()
                .collect()
        };
        let targets = areas
            .into_iter()
            .map(|(area, ids)| {
                let spacetype = self.ctx.area(self.win, area).map_or(0, |a| a.spacetype);
                let regions = ids
                    .into_iter()
                    .filter_map(|r| {
                        let regiontype = self.ctx.region(self.win, area, r)?.regiontype;
                        Some((r, editors::screen::handlers::region_handlers(spacetype, regiontype)))
                    })
                    .collect();
                Target { area, area_handlers: editors::screen::handlers::area_handlers(spacetype), regions }
            })
            .collect();
        let mut window = std::mem::take(&mut self.window_handlers);
        let done = wmh::event_do_handlers(self, events, e, targets, &mut window);
        self.window_handlers = window;
        done
    }

    /// The middle of the first button made with a text, `nth` from the left of it in tenths of its
    /// width, in window pixels: for tests that press what a person would.
    pub fn find(&self, text: &str, tenths: i32) -> Option<[i32; 2]> {
        let mut keys: Vec<_> = self.shown.keys().copied().collect();
        keys.sort_by_key(|k| format!("{k:?}"));
        keys.into_iter().find_map(|key| {
            let shown = self.shown.get(&key)?;
            let win = self.ctx.region(self.win, key.0, key.1)?.winrct;
            let blocks: Vec<(&editors::interface::button::Block, [f32; 2])> = match &shown.content {
                Content::Header(b) => vec![(b, shown.offset)],
                Content::Tree(t) => vec![(&t.block, shown.offset)],
                Content::Panels(all, _) => editors::interface::panel::flat(all)
                    .into_iter()
                    .map(|p| (&p.block, [shown.offset[0] + p.at[0] as f32, shown.offset[1] + p.at[1] as f32]))
                    .collect(),
            };
            blocks.into_iter().find_map(|(block, offset)| {
                // A button of that text, else the first field after a label of that text (fields of
                // split layouts have none of their own).
                let own = block.buttons.iter().find(|b| b.str == text && b.kind != ButtonType::Label);
                let after_label = || {
                    let label = block.buttons.iter().position(|b| b.str == text && b.kind == ButtonType::Label)?;
                    block.buttons.iter().skip(label).find(|b| {
                        matches!(
                            b.kind,
                            ButtonType::Num
                                | ButtonType::NumSlider
                                | ButtonType::Menu
                                | ButtonType::Checkbox
                                | ButtonType::Text
                        )
                    })
                };
                let b = own.or_else(after_label)?;
                let r = block.pixel_rect(&b.rect, offset);
                let x = r.xmin + (r.xmax - r.xmin) * tenths / 10;
                Some([win.xmin + x, win.ymin + (r.ymin + r.ymax) / 2])
            })
        })
    }

    /// The texts of the buttons laid out, region by region, for a test that didn't find one.
    pub fn button_names(&self) -> String {
        let mut out = Vec::new();
        for (key, shown) in &self.shown {
            let names: Vec<String> = match &shown.content {
                Content::Header(b) => b.buttons.iter().map(|b| format!("{:?}:{}", b.kind, b.str)).collect(),
                Content::Tree(_) => continue,
                Content::Panels(all, _) => editors::interface::panel::flat(all)
                    .iter()
                    .flat_map(|p| p.block.buttons.iter().map(|b| format!("{:?}:{}", b.kind, b.str)))
                    .collect(),
            };
            out.push(format!(
                "{:?} {}: {}",
                key.1,
                names.len(),
                names.into_iter().take(40).collect::<Vec<_>>().join("|")
            ));
        }
        out.join("\n")
    }

    /// What the button at a place shows, or is being typed into it.
    pub fn button_text(&self, xy: [i32; 2]) -> Option<String> {
        let at = self.button_at(xy)?;
        if let Some(a) = self.active.as_ref().filter(|a| a.at == at && a.state == State::TextEditing) {
            return Some(format!("typing {:?}", a.text));
        }
        let shown = self.shown.get(&at.0)?;
        let b = match &shown.content {
            Content::Header(b) => b.buttons.get(at.2),
            Content::Tree(t) => t.block.buttons.get(at.2),
            Content::Panels(all, _) => editors::interface::panel::flat(all).get(at.1)?.block.buttons.get(at.2),
        }?;
        Some(b.drawstr.clone())
    }

    /// `wm_event_do_handlers` for one event of the window: the menus that are open, the button
    /// being edited, the region under the pointer. The action flags say whether it was used.
    pub fn handle(&mut self, e: &Event) -> u8 {
        // `wm_handler_ui_call`: the interface always breaks, so double clicks of anything but the
        // mouse's buttons aren't given to it; they come again as presses.
        if e.val == KM_DBL_CLICK && !is_mouse_button(e.kind) {
            return action::CONTINUE;
        }
        if let Some(t) = self.toggling.clone() {
            return self.drag_toggle_event(t, e);
        }
        if let Some(d) = self.list_drag {
            return self.list_drag_event(d, e);
        }
        if let Some(h) = self.view_hold {
            return self.view_hold_event(h, e);
        }
        if self.active.is_none() {
            let done = self.handle_uilist_event(e);
            if done != action::CONTINUE {
                return done;
            }
        }
        if !self.popups.is_empty() {
            return self.handle_popups(e);
        }
        if let Some(a) = self.active.clone() {
            return match a.state {
                State::NumEditing => self.num_editing(a, e),
                State::TextEditing => self.text_editing(a, e),
            };
        }
        match (e.kind, e.val) {
            (MOUSEMOVE, _) => {
                if e.xy != e.prev_xy {
                    self.views_clear_highlight(e.xy);
                }
                self.pointer_moved(e.xy);
                action::CONTINUE
            }
            (LEFTMOUSE, KM_PRESS | KM_DBL_CLICK) => self.press_at(e),
            // `do_but_TEX`: Return over a field begins typing too.
            (EVT_RETKEY | EVT_PADENTER, KM_PRESS) => {
                let but = self.button_at(e.xy).and_then(|at| {
                    let b = self.block_mut(at)?.buttons.get(at.2)?;
                    (b.kind == ButtonType::Text).then(|| (at, b.clone()))
                });
                match but {
                    Some((at, b)) if self.text_begin(at, &b) => action::BREAK,
                    _ if self.view_return(e) => action::BREAK,
                    _ => action::CONTINUE,
                }
            }
            (WHEELUPMOUSE | WHEELDOWNMOUSE, _) if e.modifier & KM_CTRL != 0 && self.step_number(e) => action::BREAK,
            _ => action::CONTINUE,
        }
    }

    /// `ui_handler_region_menu` and `ui_handle_menu_event`, as far as menus are ported: the item
    /// under the pointer lights up, a press chooses it, Escape and a press outside close them.
    fn handle_popups(&mut self, e: &Event) -> u8 {
        match (e.kind, e.val) {
            (MOUSEMOVE, _) => {
                self.pointer_moved(e.xy);
            }
            (LEFTMOUSE, KM_PRESS) => {
                let but = self.item_at(e.xy).and_then(|(level, item)| {
                    Some((level, self.popups.get(level)?.popup.block.buttons.get(item?)?.clone()))
                });
                if let Some((level, but)) = &but
                    && self.list_drag_begin(Home::Popup(*level), but, e)
                {
                    return action::BREAK;
                }
                self.click(e.xy);
                if let Some((level, but)) = but {
                    self.drag_toggle_wait(Home::Popup(level), but, e.xy);
                }
            }
            (EVT_ESCKEY | RIGHTMOUSE, KM_PRESS) => {
                self.close_popups();
            }
            _ => {}
        }
        action::BREAK
    }

    /// A press of the left button on what is under the pointer: number fields begin to drag,
    /// the rest as `click` does (panels' headers, choices, tabs, menus).
    fn press_at(&mut self, e: &Event) -> u8 {
        let Some(at) = self.button_at(e.xy) else {
            return if self.click(e.xy) { action::BREAK } else { action::CONTINUE };
        };
        let Some(b) = self.block_mut(at).and_then(|b| b.buttons.get(at.2)).cloned() else { return action::CONTINUE };
        if let Some(done) = self.view_press((at.0, at.1), &b, e) {
            return done;
        }
        if b.kind == ButtonType::NumSlider {
            log::info!("not ported: sliders (do_but_SLI)");
            return action::BREAK;
        }
        if b.kind == ButtonType::Num && b.link.is_some() {
            if e.modifier & KM_CTRL != 0 && e.val == KM_PRESS {
                log::info!("not ported: ctrl-press on number fields (multi-number drag)");
            }
            // `button_is_cursor_warp`: window pixels. Without continuous grab Blender drags
            // another way; not ported: number drags without continuous grab.
            let mx = e.xy[0];
            self.active = Some(Active {
                at,
                state: State::NumEditing,
                startvalue: b.value,
                value: b.value,
                dragstartx: mx,
                draglock: true,
                dragchange: false,
                text: String::new(),
                select_all: false,
                field: None,
            });
            return action::BREAK;
        }
        if self.list_drag_begin(Home::Region(at.0), &b, e) {
            return action::BREAK;
        }
        // `do_but_LISTROW`: the name over the row is typed into.
        if b.kind == ButtonType::ListRow
            && (e.val == KM_DBL_CLICK || e.modifier & KM_CTRL != 0)
            && self.list_row_text(Home::Region(at.0), e)
        {
            return action::BREAK;
        }
        if b.kind == ButtonType::Text && self.text_begin(at, &b) {
            return action::BREAK;
        }
        if matches!(b.kind, ButtonType::Text | ButtonType::SearchMenu) {
            log::info!("not ported: text fields ({})", b.str);
            return action::BREAK;
        }
        if self.click(e.xy) {
            // Double clicks only press.
            if e.val == KM_PRESS && self.popups.is_empty() {
                self.drag_toggle_wait(Home::Region(at.0), b, e.xy);
            }
            action::BREAK
        } else {
            action::CONTINUE
        }
    }

    /// The pointer's place across the button's block, in the block's own units.
    fn block_x(&self, (key, n, _): ButtonAt, xy: [i32; 2]) -> i32 {
        let Some((_, at)) = self.region_at(xy) else { return xy[0] };
        let Some(shown) = self.shown.get(&key) else { return xy[0] };
        let left = match &shown.content {
            Content::Panels(all, _) => editors::interface::panel::flat(all).get(n).map_or(0.0, |p| p.at[0] as f32),
            _ => 0.0,
        };
        (at[0] - shown.offset[0] - left) as i32
    }

    /// `do_but_NUM` in `BUTTON_STATE_NUM_EDITING`.
    fn num_editing(&mut self, mut a: Active, e: &Event) -> u8 {
        let Some(b) = self.block_mut(a.at).and_then(|b| b.buttons.get(a.at.2)).cloned() else {
            self.active = None;
            return action::CONTINUE;
        };
        match (e.kind, e.val) {
            (EVT_ESCKEY | RIGHTMOUSE, KM_PRESS) => {
                // `data->cancel`: the value it had.
                self.apply_value(&b, a.startvalue);
                self.active = None;
            }
            (LEFTMOUSE, KM_RELEASE) => {
                if a.dragchange {
                    self.active = None;
                } else {
                    self.num_click(a, &b, e);
                }
            }
            (MOUSEMOVE, _) => {
                let mx = e.xy[0];
                let fac = if e.modifier & KM_SHIFT != 0 { 0.1 } else { 1.0 };
                let float = self.is_float(&b);
                if numedit_but_num(&b, &mut a, mx, self.drag_threshold(e), fac, float) {
                    self.apply_value(&b, a.value);
                }
                self.active = Some(a);
            }
            _ => {}
        }
        action::BREAK
    }

    pub(super) fn drag_threshold(&self, e: &Event) -> i32 {
        let mut p = e.clone();
        p.prev_press_type = LEFTMOUSE;
        windowmanager::event::drag_threshold(&self.ctx.user, &p)
    }

    /// The release of a press that didn't drag: a step down or up at the arrows at either end, else
    /// typing a value (`do_but_NUM`'s `click`).
    fn num_click(&mut self, mut a: Active, b: &Button, e: &Event) {
        let mx = self.block_x(a.at, e.xy) as f32;
        let unit = windowmanager::userdef::unit(&self.ctx.user) as f32;
        let arrows = b.kind == ButtonType::Num && b.rect.xmax - b.rect.xmin > unit * 2.0;
        let left = arrows && mx < b.rect.xmin + unit * 0.75;
        let right = arrows && mx > b.rect.xmax - unit * 0.75;
        if left || right {
            let shift = e.modifier & KM_SHIFT != 0;
            self.step_value(b, a.value, left, shift);
            self.active = None;
            return;
        }
        let key = a.at.0;
        a.state = State::TextEditing;
        a.text = editable_text(b, self.is_float(b));
        a.select_all = true;
        self.active = Some(a);
        self.redraw_region(key, false);
    }

    /// One step down or up (`do_but_NUM`'s `BUT_HOVER_LEFT` and `BUT_HOVER_RIGHT`).
    fn step_value(&mut self, b: &Button, value: f64, down: bool, shift: bool) {
        let (step_size, scale) = number_of(b);
        let mut step = if self.is_float(b) {
            if matches!(scale, Scale::Logarithmic) {
                log::info!("not ported: logarithmic steps");
            }
            f64::from(step_size) * PRECISION_FLOAT_SCALE
        } else {
            1.0
        };
        if shift {
            step *= 0.1;
        }
        let test = if down {
            f64::from(b.softmin.max((value - step) as f32))
        } else {
            f64::from(b.softmax.min((value + step) as f32))
        };
        if test != value {
            self.apply_value(b, test);
        }
    }

    /// Ctrl and the wheel over a number field step it (`do_but_NUM` in `BUTTON_STATE_HIGHLIGHT`).
    fn step_number(&mut self, e: &Event) -> bool {
        let Some(at) = self.button_at(e.xy) else { return false };
        let Some(b) = self.block_mut(at).and_then(|b| b.buttons.get(at.2)).cloned() else { return false };
        if b.kind != ButtonType::Num || b.link.is_none() {
            return false;
        }
        self.step_value(&b, b.value, e.kind == WHEELDOWNMOUSE, e.modifier & KM_SHIFT != 0);
        true
    }

    /// `do_but_textedit`, for numbers: keys edit the text, Return applies it, Escape keeps the old
    /// value, a press elsewhere applies it.
    fn text_editing(&mut self, mut a: Active, e: &Event) -> u8 {
        if let Some(t) = a.field.take() {
            return self.text_field_event(a, t, e);
        }
        let b = self.block_mut(a.at).and_then(|b| b.buttons.get(a.at.2)).cloned();
        match (e.kind, e.val) {
            (EVT_ESCKEY | RIGHTMOUSE, KM_PRESS) => self.active = None,
            (EVT_RETKEY | EVT_PADENTER, KM_PRESS) | (LEFTMOUSE, KM_PRESS) => {
                self.active = None;
                if let Some(b) = b {
                    match string_eval_number(&a.text) {
                        Some(v) => {
                            let v = v.clamp(f64::from(b.hardmin), f64::from(b.hardmax));
                            self.apply_value(&b, v);
                        }
                        None => log::info!("not ported: expressions and units in number fields ({:?})", a.text),
                    }
                }
            }
            (EVT_BACKSPACEKEY, KM_PRESS) => {
                if std::mem::take(&mut a.select_all) {
                    a.text.clear()
                } else {
                    a.text.pop();
                }
                self.active = Some(a);
            }
            (_, KM_PRESS) if !e.utf8.is_empty() => {
                if std::mem::take(&mut a.select_all) {
                    a.text.clear();
                }
                a.text.push_str(&e.utf8);
                self.active = Some(a);
            }
            _ => {}
        }
        if let Some(k) = self.active.as_ref().map(|a| a.at.0) {
            self.redraw_region(k, false);
        }
        action::BREAK
    }

    /// `ui_but_value_set` and `ui_apply_but_NUM`: the value written through RNA, its update run,
    /// the region laid out again.
    pub(super) fn apply_value(&mut self, b: &Button, value: f64) {
        let Some(l) = b.link.as_deref() else { return };
        let float = self.is_float(b);
        let done = self.scripts.s.write(|r| {
            let array = matches!(r.rna_or_id(&l.ptr, l.prop)?.array_len, Some(n) if n > 0) || l.index > 0;
            let i = l.index.max(0) as usize;
            match (float, array) {
                (true, true) => r.float_set_index(&l.ptr, l.prop, i, value as f32)?,
                (true, false) => r.float_set(&l.ptr, l.prop, value as f32)?,
                (false, true) => r.int_set_index(&l.ptr, l.prop, i, value.round() as i32)?,
                (false, false) => r.int_set(&l.ptr, l.prop, value.round() as i32)?,
            }
            r.property_update(&l.ptr, l.prop)
        });
        if let Err(e) = done {
            self.note([(e.to_string(), 1)]);
        }
        self.pull_spaces();
        if let Some(a) = self.active.as_ref().map(|a| a.at.0) {
            self.redraw_region(a, true);
        }
    }

    /// `button_is_float`: the property's values are floats.
    fn is_float(&self, b: &Button) -> bool {
        let Some(l) = b.link.as_deref() else { return false };
        self.scripts
            .s
            .read(|r| Ok(r.brna.prop(r.definition(&l.ptr, l.prop)?).type_ == rna::PROP_FLOAT))
            .unwrap_or(false)
    }

    #[cfg(test)]
    pub(super) fn tag_all_regions(&mut self) {
        let keys: Vec<_> = self.shown.keys().copied().collect();
        for k in keys {
            self.redraw_region(k, true);
        }
    }
}

/// `ui_but_string_get_ex` for editing: the value without its unit, as many places as it has.
fn editable_text(b: &Button, float: bool) -> String {
    if float {
        let prec = match &b.extra {
            Extra::Slider { precision, .. } => *precision as usize,
            _ => 3,
        };
        format!("{:.*}", prec.max(1), b.value)
    } else {
        format!("{}", b.value as i64)
    }
}

/// `ui_but_string_eval_number` for plain numbers; expressions and units go through Python in
/// Blender (`BPY_run_string_as_number`), which waits for the interpreter's arithmetic.
fn string_eval_number(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() {
        return Some(0.0);
    }
    t.parse::<f64>().ok()
}

/// `numedit_but_NUM`, with the pointer kept in the window (`button_is_cursor_warp`): whether the
/// value changed.
fn numedit_but_num(b: &Button, a: &mut Active, mx: i32, threshold: i32, mut fac: f32, float: bool) -> bool {
    // `but_dragedit_update_mval`.
    if a.draglock {
        if (mx - a.dragstartx).abs() < threshold {
            return false;
        }
        a.draglock = false;
        a.dragstartx = mx;
    }
    let (softmin, softmax) = (b.softmin, b.softmax);
    let (step_size, scale) = number_of(b);
    if float {
        fac *= 0.01 * step_size;
        let dx = (mx - a.dragstartx) as f32;
        let mut t = match scale {
            Scale::Linear => a.startvalue as f32 + dx * fac,
            Scale::Logarithmic => {
                log::info!("not ported: logarithmic number drags");
                a.startvalue as f32 + dx * fac
            }
            Scale::Cubic => {
                let c = (a.startvalue as f32).cbrt() + dx * fac;
                c * c * c
            }
        };
        // Fake moving the click start, nicer for dragging back after passing the limit.
        if t < softmin {
            a.dragstartx -= ((softmin - t) / fac) as i32;
            t = softmin;
        } else if t > softmax {
            a.dragstartx -= ((softmax - t) / fac) as i32;
            t = softmax;
        }
        if f64::from(t) != a.value {
            a.dragchange = true;
            a.value = f64::from(t);
            return true;
        }
    } else {
        let softrange = softmax - softmin;
        let fac = if softrange > 256.0 {
            1.0
        } else if softrange > 32.0 {
            0.5
        } else {
            1.0 / 16.0
        };
        let mut t = (a.startvalue + f64::from(mx - a.dragstartx) * fac) as i64 as f64;
        if t < f64::from(softmin) {
            a.dragstartx -= ((f64::from(softmin) - t) / fac) as i32;
            t = f64::from(softmin);
        } else if t > f64::from(softmax) {
            a.dragstartx += ((t - f64::from(softmax)) / fac) as i32;
            t = f64::from(softmax);
        }
        if t != a.value {
            a.dragchange = true;
            a.value = t;
            return true;
        }
    }
    false
}

impl HandlerContext for Program {
    fn tables(&self) -> (Rc<KeyConfig>, Rc<OperatorTypes<Self>>) {
        (self.keyconf.clone(), self.ops.clone())
    }

    fn wm(&self) -> &windowmanager::Context {
        &self.ctx
    }

    fn wm_mut(&mut self) -> &mut windowmanager::Context {
        &mut self.ctx
    }

    fn modal_handlers(&mut self) -> &mut wmh::Handlers {
        &mut self.modal
    }

    fn ui_handler(&mut self, e: &Event) -> u8 {
        self.handle(e)
    }

    fn keymap_poll(&self, km: &KeyMap) -> bool {
        let scene = self.ctx.windows.get(self.win).map(|w| w.scene).unwrap_or_default();
        let mode = editors::screen::handlers::ModeState {
            object_type: scene.object_type,
            mode: scene.object_mode.unwrap_or(0),
        };
        editors::screen::handlers::keymap_poll(&km.idname, mode)
    }

    fn handler_poll(&self, poll: KeymapPoll, e: &Event) -> bool {
        match poll {
            // `WM_event_handler_region_v2d_mask_poll`: inside the view, not on its scroll bars.
            KeymapPoll::V2dMask | KeymapPoll::V2dMaskNoMarker => {
                let (Some(area), Some(region)) = (self.ctx.area, self.ctx.region) else { return false };
                self.ctx.region(self.win, area, region).is_some_and(|r| {
                    let mval = [e.xy[0] - r.winrct.xmin, e.xy[1] - r.winrct.ymin];
                    windowmanager::rct::isect_pt(&r.v2d.mask, mval)
                })
            }
            // Markers and the time scrubbing bar aren't drawn yet, so the pointer is never over them.
            KeymapPoll::Marker | KeymapPoll::TimeScrub => false,
        }
    }

    fn not_ported(&mut self, what: &str) {
        if !self.not_ported.iter().any(|n| n == what) {
            log::info!("not ported: {what}");
            self.not_ported.push(what.to_owned());
        }
    }
}

const PLAY_PROPS: &[PropDef] =
    &[PropDef::new("reverse", PropDefault::Bool(false)), PropDef::new("sync", PropDefault::Bool(false))];

/// The operator types the program registers so far (`wm_operatortypes_register` and each
/// editor's `*_operatortypes`).
pub fn operator_types() -> OperatorTypes<Program> {
    let mut ots = OperatorTypes::default();
    super::view2d_ops::register(&mut ots);
    // `SCREEN_OT_animation_play`: playing starts or stops; the window steps the frames.
    let mut play = OperatorType::new("screen.animation_play", "Play Animation");
    play.exec = Some(|p: &mut Program, _: &mut Operator| {
        p.animation_play = !p.animation_play;
        status::FINISHED
    });
    play.props = PLAY_PROPS;
    ots.append(play);
    super::navigate::register(&mut ots);
    super::outliner_ops::register(&mut ots);
    super::screen_ops::register(&mut ots);
    super::tree_ops::register(&mut ots);
    ots
}
