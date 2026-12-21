// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Ported from `source/blender/windowmanager/intern/wm_event_system.cc`: the handler lists of
//! windows, areas and regions (`WM_event_add_keymap_handler` and its kin), how a list handles an
//! event (`wm_handlers_do_intern`, `wm_handlers_do_keymap_with_keymap_handler`), how a key map
//! item calls its operator (`wm_handler_operator_call`, `wm_operator_invoke`, `WM_operator_poll`),
//! modal operators with their modal key maps (`WM_event_add_modal_handler`,
//! `wm_event_modalkeymap_begin`), and the order of the lists for one event
//! (`wm_event_do_handlers`: the window's modal handlers, the region under the pointer, its area,
//! the window).
//!
//! What isn't here yet answers "not ported: <name>" through [`HandlerContext::not_ported`]:
//! drop boxes, gizmo maps, the tool system's key maps, grabbing the cursor while a blocking
//! operator runs, and operator types nobody registered.

use crate::context::Context;
use crate::event::{Event, EventState, action};
use crate::event_types::*;
use crate::keymap::{KeyConfig, KeyMap, eventmatch};
use crate::operator::{Operator, OperatorTypes, op_flag, status};
use crate::screen::{AreaRef, RegionId};
use dna::UserDef;
use std::rc::Rc;

/// `wmEventHandler_KeymapPoll`, the polls a key map handler can be given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeymapPoll {
    /// `WM_event_handler_region_v2d_mask_poll`: the pointer is inside the region's view, not
    /// on its scroll bars.
    V2dMask,
    /// `WM_event_handler_region_v2d_mask_no_marker_poll`: that, and not over the markers' row.
    V2dMaskNoMarker,
    /// `WM_event_handler_region_marker_poll`: over the markers' row.
    Marker,
    /// `ED_time_scrub_event_in_region_poll`: over the time scrubbing bar.
    TimeScrub,
}

/// `wmEventHandler` and its kinds.
pub enum EventHandler {
    /// `wmEventHandler_Keymap`: the items of one key map, by name.
    Keymap { keymap: String, poll: Option<KeymapPoll> },
    /// `WM_event_add_keymap_handler_dynamic`: the active tool's key map; `gizmos` for
    /// `WM_event_get_keymap_from_toolsystem_with_gizmos`.
    Tool { gizmos: bool },
    /// `wmEventHandler_UI`: the interface's buttons and menus.
    Ui,
    /// `wmEventHandler_Dropbox`: what can be dropped here, by drop box map name.
    Dropbox(String),
    /// `wmEventHandler_Gizmo`: the region's gizmo map.
    Gizmo,
    /// `wmEventHandler_Op`: a running modal operator, with the area and region it runs in.
    Op { op: Box<Operator>, area: Option<AreaRef>, region: Option<RegionId> },
}

impl std::fmt::Debug for EventHandler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EventHandler::Keymap { keymap, poll } => write!(f, "Keymap({keymap:?}, {poll:?})"),
            EventHandler::Tool { gizmos } => write!(f, "Tool(gizmos: {gizmos})"),
            EventHandler::Ui => write!(f, "Ui"),
            EventHandler::Dropbox(n) => write!(f, "Dropbox({n:?})"),
            EventHandler::Gizmo => write!(f, "Gizmo"),
            EventHandler::Op { op, .. } => write!(f, "Op({})", op.idname),
        }
    }
}

/// A list of handlers (`ListBase` of `wmEventHandler`), with the ways Blender adds to one.
pub type Handlers = Vec<EventHandler>;

/// `WM_event_add_keymap_handler`: at the end, unless the key map is in the list already.
pub fn add_keymap_handler(handlers: &mut Handlers, keymap: &str) {
    add_keymap_handler_poll(handlers, keymap, None);
}

/// `WM_event_add_keymap_handler_poll` and `WM_event_add_keymap_handler_v2d_mask`: as
/// [`add_keymap_handler`], then the handler (new or found) is given the poll.
pub fn add_keymap_handler_poll(handlers: &mut Handlers, keymap: &str, poll: Option<KeymapPoll>) {
    let found = handlers.iter_mut().find_map(|h| match h {
        EventHandler::Keymap { keymap: k, poll } if k == keymap => Some(poll),
        _ => None,
    });
    match found {
        Some(p) => {
            if poll.is_some() {
                *p = poll;
            }
        }
        None => handlers.push(EventHandler::Keymap { keymap: keymap.to_owned(), poll }),
    }
}

/// `WM_event_add_ui_handler`: at the front.
pub fn add_ui_handler(handlers: &mut Handlers) {
    handlers.insert(0, EventHandler::Ui);
}

/// `WM_event_add_dropbox_handler`: at the front, once.
pub fn add_dropbox_handler(handlers: &mut Handlers, name: &str) {
    if !handlers.iter().any(|h| matches!(h, EventHandler::Dropbox(n) if n == name)) {
        handlers.insert(0, EventHandler::Dropbox(name.to_owned()));
    }
}

/// The window's handlers as `wm_window_ghostwindow_ensure`'s caller sets them up: its own list
/// ("Window", "Screen" and the window's drop boxes) and the start of its modal list ("Screen
/// Editing", a key map among the modal handlers).
#[must_use]
pub fn window_handlers() -> (Handlers, Handlers) {
    let mut handlers = Handlers::new();
    add_keymap_handler(&mut handlers, "Window");
    add_keymap_handler(&mut handlers, "Screen");
    add_dropbox_handler(&mut handlers, "Window");
    let mut modal = Handlers::new();
    add_keymap_handler(&mut modal, "Screen Editing");
    (handlers, modal)
}

/// What the event system needs of the program it runs in (`bContext` and the window manager).
pub trait HandlerContext: Sized {
    /// The key configuration and the registered operator types.
    fn tables(&self) -> (Rc<KeyConfig>, Rc<OperatorTypes<Self>>);
    fn wm(&self) -> &Context;
    fn wm_mut(&mut self) -> &mut Context;
    /// The window's modal handlers (`wmWindow::modalhandlers`).
    fn modal_handlers(&mut self) -> &mut Handlers;
    /// `wm_handler_ui_call`.
    fn ui_handler(&mut self, e: &Event) -> u8;
    /// `WM_keymap_poll`: the key map's own poll (`wmKeyMap::poll`), such as the mode a map is for.
    fn keymap_poll(&self, km: &KeyMap) -> bool;
    /// A key map handler's poll, with the context's area and region.
    fn handler_poll(&self, poll: KeymapPoll, e: &Event) -> bool;
    /// Something an event reached that isn't ported: said once a run.
    fn not_ported(&mut self, what: &str);
}

/// `wm_event_always_pass`: timers and leaving the window go to every handler.
#[must_use]
pub fn event_always_pass(e: &Event) -> bool {
    is_timer(e.kind) || e.kind == WINDEACTIVATE
}

/// `WM_operator_poll`.
pub fn operator_poll<C: HandlerContext>(c: &C, idname: &str) -> bool {
    let (_, ots) = c.tables();
    ots.find(idname).is_some_and(|ot| ot.poll.is_none_or(|p| p(c)))
}

/// `WM_event_add_modal_handler`: the operator goes to the front of the window's modal handlers,
/// with the context's area and region.
pub fn add_modal_handler<C: HandlerContext>(c: &mut C, op: Operator) {
    let (area, region) = (c.wm().area, c.wm().region);
    c.modal_handlers().insert(0, EventHandler::Op { op: Box::new(op), area, region });
}

/// `wm_operator_invoke`: the operator's poll, then `invoke` (with an event) or `exec`. A modal
/// operator puts itself among the modal handlers.
pub fn operator_invoke<C: HandlerContext>(
    c: &mut C,
    idname: &str,
    e: Option<&Event>,
    properties: &[(String, crate::keymap::KmiValue)],
) -> i32 {
    let (_, ots) = c.tables();
    let Some(ot) = ots.find(idname) else {
        c.not_ported(idname);
        return status::PASS_THROUGH;
    };
    if !ot.poll.is_none_or(|p| p(c)) {
        return status::PASS_THROUGH;
    }
    let mut op = Operator::new(ot, properties);
    if e.is_some() {
        op.flag |= op_flag::IS_INVOKE;
    }
    let retval = match (ot.invoke, e, ot.exec) {
        (Some(invoke), Some(e), _) => invoke(c, &mut op, e),
        (_, _, Some(exec)) => exec(c, &mut op),
        _ => status::PASS_THROUGH,
    };
    if retval & status::HANDLED == 0 && retval & status::FINISHED == 0 && retval & status::RUNNING_MODAL != 0 {
        if ot.flag & crate::operator::otype_flag::BLOCKING != 0 {
            c.not_ported("WM_cursor_grab_enable");
        }
        add_modal_handler(c, op);
    }
    retval
}

/// `WM_operator_name_call` from a script or a test: `exec` only, no event.
pub fn operator_call<C: HandlerContext>(
    c: &mut C,
    idname: &str,
    properties: &[(String, crate::keymap::KmiValue)],
) -> i32 {
    operator_invoke(c, idname, None, properties)
}

/// The last lines of `wm_handler_operator_call`: what an operator's result means to the list.
fn handler_action(retval: i32) -> u8 {
    if retval == status::FINISHED | status::PASS_THROUGH {
        action::HANDLED
    } else if retval == status::PASS_THROUGH | status::RUNNING_MODAL {
        action::BREAK | action::MODAL
    } else if retval & status::PASS_THROUGH != 0 {
        action::CONTINUE
    } else {
        action::BREAK
    }
}

/// `wm_event_modalkeymap_begin`: an event its modal key map knows becomes `EVT_MODAL_MAP` with
/// the item's value; what it was moves to `prev_type` and `prev_val`.
fn modalkeymap_event(kc: &KeyConfig, modalkeymap: Option<&str>, e: &Event) -> Event {
    let mut out = e.clone();
    let Some(km) = modalkeymap.and_then(|n| kc.find_modal(n)) else { return out };
    if let Some(kmi) = km.modal_match(e) {
        out.prev_type = e.kind;
        out.prev_val = e.val;
        out.kind = EVT_MODAL_MAP;
        out.val = kmi.propvalue as i16;
    }
    out
}

/// `wm_handler_operator_call` for a running modal operator: its modal callback with the event
/// (through its modal key map), in the area and region it runs in. `None` when it ended.
fn modal_operator_call<C: HandlerContext>(
    c: &mut C,
    mut op: Box<Operator>,
    area: Option<AreaRef>,
    region: Option<RegionId>,
    e: &Event,
) -> (u8, Option<EventHandler>) {
    let (kc, ots) = c.tables();
    let Some(ot) = ots.find(op.idname) else {
        return (action::CONTINUE, Some(EventHandler::Op { op, area, region }));
    };
    let Some(modal) = ot.modal else {
        return (action::CONTINUE, Some(EventHandler::Op { op, area, region }));
    };
    let (area_was, region_was) = (c.wm().area, c.wm().region);
    // `wm_handler_op_context`.
    (c.wm_mut().area, c.wm_mut().region) = (area, region);
    let mapped = modalkeymap_event(&kc, ot.modalkeymap, e);
    let retval = modal(c, &mut op, &mapped);
    if retval & status::PASS_THROUGH != 0 || event_always_pass(e) {
        (c.wm_mut().area, c.wm_mut().region) = (area_was, region_was);
    } else {
        (c.wm_mut().area, c.wm_mut().region) = (None, None);
    }
    let kept = if retval & (status::CANCELLED | status::FINISHED) != 0 {
        None
    } else {
        Some(EventHandler::Op { op, area, region })
    };
    (handler_action(retval), kept)
}

/// `wm_handlers_do_keymap_with_keymap_handler`: the first item the event matches whose operator
/// takes it.
fn keymap_handler_do<C: HandlerContext>(c: &mut C, km: &KeyMap, e: &Event) -> u8 {
    let mut a = action::CONTINUE;
    if !c.keymap_poll(km) {
        return a;
    }
    for kmi in &km.items {
        if eventmatch(e, kmi) {
            let retval = operator_invoke(c, &kmi.idname, Some(e), &kmi.properties);
            a |= handler_action(retval);
            if a & action::BREAK != 0 {
                break;
            }
        }
    }
    a
}

/// `wm_handlers_do_intern`: each handler of a list in turn until one breaks.
pub fn handlers_do_intern<C: HandlerContext>(c: &mut C, handlers: &mut Handlers, e: &Event) -> u8 {
    let always_pass = event_always_pass(e);
    let mut a = action::CONTINUE;
    let mut i = 0;
    while let Some(slot) = handlers.get_mut(i) {
        let mut removed = false;
        // A modal operator is taken out while it runs: it may add handlers of its own.
        let taken = match slot {
            EventHandler::Op { .. } => Some(std::mem::replace(slot, EventHandler::Gizmo)),
            _ => None,
        };
        if let Some(EventHandler::Op { op, area, region }) = taken {
            let (got, kept) = modal_operator_call(c, op, area, region, e);
            a |= got;
            match (kept, handlers.get_mut(i)) {
                (Some(h), Some(slot)) => *slot = h,
                _ => {
                    handlers.remove(i);
                    removed = true;
                }
            }
        } else {
            match handlers.get(i) {
                Some(EventHandler::Keymap { keymap, poll }) => {
                    if poll.is_none_or(|p| c.handler_poll(p, e)) {
                        let (kc, _) = c.tables();
                        match kc.named(keymap) {
                            Some(km) => a |= keymap_handler_do(c, km, e),
                            None => {
                                let what = format!("key map {keymap}");
                                c.not_ported(&what);
                            }
                        }
                    }
                }
                Some(EventHandler::Ui) => a |= c.ui_handler(e),
                Some(EventHandler::Tool { .. }) if e.kind != MOUSEMOVE => {
                    c.not_ported("WM_event_get_keymap_from_toolsystem");
                }
                _ => {}
            }
        }
        if a & action::BREAK != 0 {
            if always_pass {
                a &= !action::BREAK;
            } else {
                break;
            }
        }
        if !removed {
            i += 1;
        }
    }
    a
}

/// `wm_handlers_do`: a list given the event, then the click it ends or the drag it begins.
pub fn handlers_do<C: HandlerContext>(
    c: &mut C,
    events: &mut EventState,
    u: &UserDef,
    e: &mut Event,
    handlers: &mut Handlers,
) -> u8 {
    events.handlers_do(u, e, |e| handlers_do_intern(c, handlers, e))
}

/// Where an event goes besides the window: an area and its handlers, and the regions of it the
/// event is for with theirs.
pub struct Target {
    pub area: AreaRef,
    pub area_handlers: Handlers,
    pub regions: Vec<(RegionId, Handlers)>,
}

/// `area_event_inside`: the first area of the context's window (its bars, then the screen's) the
/// point is inside.
fn area_event_inside(ctx: &Context, xy: [i32; 2]) -> Option<AreaRef> {
    let win = ctx.window?;
    ctx.area_refs(win)
        .into_iter()
        .find(|&a| ctx.area(win, a).is_some_and(|area| crate::rct::isect_pt(&area.totrct, xy)))
}

/// `region_event_inside`: the first region of the area the point is inside, hidden or not.
fn region_event_inside(ctx: &Context, area: AreaRef, xy: [i32; 2]) -> Option<RegionId> {
    let area = ctx.area(ctx.window?, area)?;
    area.regionbase.iter_ids().find(|(_, r)| crate::rct::isect_pt(&r.winrct, xy)).map(|(id, _)| id)
}

/// `wm_event_do_handlers` for one event of a window: its modal handlers, then each area the event
/// is inside (`wm_event_do_handlers_area_regions`: the region under the pointer, or every region
/// for timers and the like, `wm_event_always_pass`; then the area's own handlers), then the
/// window's own handlers. The caller gives the areas: the one under the pointer, or all of them
/// for events that always pass.
pub fn event_do_handlers<C: HandlerContext>(
    c: &mut C,
    events: &mut EventState,
    e: &mut Event,
    targets: Vec<Target>,
    window: &mut Handlers,
) -> u8 {
    let u = c.wm().user;
    let mut modal = std::mem::take(c.modal_handlers());
    let mut a = handlers_do(c, events, &u, e, &mut modal);
    // Operators that began meanwhile are at the front already.
    c.modal_handlers().append(&mut modal);
    if a & action::BREAK != 0 {
        return a;
    }
    let (area_was, region_was) = (c.wm().area, c.wm().region);
    // Blender doesn't stop at a break here: a move must still reach the area it left.
    for mut t in targets {
        c.wm_mut().area = Some(t.area);
        for (region, handlers) in &mut t.regions {
            c.wm_mut().region = Some(*region);
            a |= handlers_do(c, events, &u, e, handlers);
        }
        c.wm_mut().region = None;
        if a & action::BREAK == 0 {
            a |= handlers_do(c, events, &u, e, &mut t.area_handlers);
        }
    }
    if a & action::BREAK == 0 {
        // Some of the window's own handlers need the area and region under the pointer.
        let area = area_event_inside(c.wm(), e.xy);
        let region = area.and_then(|area| region_event_inside(c.wm(), area, e.xy));
        (c.wm_mut().area, c.wm_mut().region) = (area, region);
        a |= handlers_do(c, events, &u, e, window);
    }
    (c.wm_mut().area, c.wm_mut().region) = (area_was, region_was);
    a
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keymap::{KeyMapItem, KeyMapItemParams};
    use crate::operator::{OperatorType, PropDef, PropDefault};

    /// A context with a key map "Test" (A calls "test.count", B "test.drag", C "test.missing"),
    /// a modal key map for "test.drag" (Escape cancels, Return confirms), and a counter.
    struct Fake {
        ctx: Context,
        kc: Rc<KeyConfig>,
        ots: Rc<OperatorTypes<Fake>>,
        modal: Handlers,
        count: i64,
        moves: i32,
        allowed: bool,
        missing: Vec<String>,
    }

    fn item(idname: &str, kind: EventType) -> KeyMapItem {
        KeyMapItem::new(idname, &KeyMapItemParams { kind, value: KM_PRESS, ..Default::default() })
    }

    fn fake() -> Fake {
        let mut km = KeyMap { idname: "Test".into(), ..Default::default() };
        let mut add = item("test.count", EVT_AKEY);
        add.properties.push(("by".into(), crate::keymap::KmiValue::Int(5)));
        km.add_item(add);
        km.add_item(item("test.count", EVT_AKEY));
        km.add_item(item("test.drag", EVT_BKEY));
        km.add_item(item("test.missing", EVT_CKEY));
        let mut modal = KeyMap { idname: "Test Modal".into(), flag: crate::keymap::KEYMAP_MODAL, ..Default::default() };
        for (kind, value) in [(EVT_ESCKEY, 1), (EVT_RETKEY, 2)] {
            let mut kmi = item("", kind);
            kmi.propvalue = value;
            modal.add_item(kmi);
        }
        let mut ots = OperatorTypes::default();
        let mut count = OperatorType::new("test.count", "Count");
        count.poll = Some(|c: &Fake| c.allowed);
        count.exec = Some(|c: &mut Fake, op: &mut Operator| {
            c.count += op.int("by");
            status::FINISHED
        });
        const BY: &[PropDef] = &[PropDef::new("by", PropDefault::Int(1))];
        count.props = BY;
        ots.append(count);
        let mut drag = OperatorType::new("test.drag", "Drag");
        drag.invoke = Some(|_: &mut Fake, _: &mut Operator, _: &Event| status::RUNNING_MODAL);
        drag.modal = Some(|c: &mut Fake, _: &mut Operator, e: &Event| match (e.kind, e.val) {
            (EVT_MODAL_MAP, 1) => status::CANCELLED,
            (EVT_MODAL_MAP, 2) => status::FINISHED,
            (MOUSEMOVE, _) => {
                c.moves += 1;
                status::RUNNING_MODAL
            }
            _ => status::RUNNING_MODAL | status::PASS_THROUGH,
        });
        drag.modalkeymap = Some("Test Modal");
        ots.append(drag);
        Fake {
            ctx: Context::new(crate::space::SpaceTypes::default(), Box::new(bytemuck::Zeroable::zeroed())),
            kc: Rc::new(KeyConfig { idname: "Blender".into(), keymaps: vec![km, modal] }),
            ots: Rc::new(ots),
            modal: Handlers::new(),
            count: 0,
            moves: 0,
            allowed: true,
            missing: Vec::new(),
        }
    }

    impl HandlerContext for Fake {
        fn tables(&self) -> (Rc<KeyConfig>, Rc<OperatorTypes<Self>>) {
            (self.kc.clone(), self.ots.clone())
        }
        fn wm(&self) -> &Context {
            &self.ctx
        }
        fn wm_mut(&mut self) -> &mut Context {
            &mut self.ctx
        }
        fn modal_handlers(&mut self) -> &mut Handlers {
            &mut self.modal
        }
        fn ui_handler(&mut self, _: &Event) -> u8 {
            action::CONTINUE
        }
        fn keymap_poll(&self, _: &KeyMap) -> bool {
            true
        }
        fn handler_poll(&self, _: KeymapPoll, _: &Event) -> bool {
            true
        }
        fn not_ported(&mut self, what: &str) {
            self.missing.push(what.to_owned());
        }
    }

    fn send(c: &mut Fake, events: &mut EventState, kind: EventType, val: i16) -> u8 {
        let u = c.ctx.user;
        let mut e = events.add(&u, kind, val, [10, 10], "", 0);
        let mut window = Handlers::new();
        add_keymap_handler(&mut window, "Test");
        event_do_handlers(c, events, &mut e, Vec::new(), &mut window)
    }

    #[test]
    fn key_map_items_call_operators_with_polls() {
        let (mut c, mut ev) = (fake(), EventState::default());
        // The first item that matches and runs breaks: its property, not the default.
        assert_eq!(send(&mut c, &mut ev, EVT_AKEY, KM_PRESS), action::BREAK);
        assert_eq!(c.count, 5);
        // A failing poll passes the event on to the next item, which fails the same way.
        c.allowed = false;
        assert_eq!(send(&mut c, &mut ev, EVT_AKEY, KM_PRESS) & action::BREAK, 0);
        assert_eq!(c.count, 5);
        assert_eq!(send(&mut c, &mut ev, EVT_CKEY, KM_PRESS) & action::BREAK, 0);
        assert_eq!(c.missing, ["test.missing"]);
    }

    #[test]
    fn modal_operators_run_until_their_modal_key_map_ends_them() {
        let (mut c, mut ev) = (fake(), EventState::default());
        assert_eq!(send(&mut c, &mut ev, EVT_BKEY, KM_PRESS), action::BREAK);
        assert_eq!(c.modal.len(), 1);
        send(&mut c, &mut ev, MOUSEMOVE, KM_NOTHING);
        // While it runs it takes events first: one it passes while still running stops there
        // ("modal unhandled, break"), so the window's key map doesn't count it.
        c.allowed = true;
        assert_eq!(send(&mut c, &mut ev, EVT_AKEY, KM_PRESS), action::BREAK | action::MODAL);
        assert_eq!((c.moves, c.count, c.modal.len()), (1, 0, 1));
        // Return is "confirm" in its modal key map.
        send(&mut c, &mut ev, EVT_RETKEY, KM_PRESS);
        assert!(c.modal.is_empty());
        send(&mut c, &mut ev, EVT_BKEY, KM_PRESS);
        send(&mut c, &mut ev, EVT_ESCKEY, KM_PRESS);
        assert!(c.modal.is_empty());
    }

    #[test]
    fn window_lists() {
        let (h, m) = window_handlers();
        let names: Vec<String> = h.iter().chain(&m).map(|h| format!("{h:?}")).collect();
        assert_eq!(
            names,
            [
                "Dropbox(\"Window\")",
                "Keymap(\"Window\", None)",
                "Keymap(\"Screen\", None)",
                "Keymap(\"Screen Editing\", None)"
            ]
        );
    }
}
