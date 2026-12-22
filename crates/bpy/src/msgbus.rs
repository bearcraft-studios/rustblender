// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/python/intern/bpy_msgbus.cc (v5.3.1).

//! `bpy.msgbus`: scripts that are told when a property changes.
//!
//! The bus itself is the program's ([`UpdateEvent`]s ask it to subscribe, to publish and to clear, in
//! their order among the changes); what a subscriber wants called stays here, found by its number.
//! `PERSISTENT` is for IDs that move, which none do here: a file is read into a program of its own, whose
//! scripts subscribe again as `bpy.app.handlers.load_post` runs ([`crate::Scripts::file_was_read`]).

use crate::object::{Array, Property, Struct};
use crate::session::{Scripts, Session};
use python::{Interp, Kwargs, Module, Res, Value};
use rna::{Data, PointerRna, PropId, PropRef, UpdateEvent};
use std::rc::Rc;

/// The subscribers from scripts.
#[derive(Default)]
pub struct Subscribers {
    /// Owners, told apart by identity.
    owners: Vec<Value>,
    /// The owner's number, the arguments and the function; `None` once cleared.
    all: Vec<Option<(u32, Value, Value)>>,
}

/// `py_msgbus_rna_key_from_py`.
fn key(py: &mut Interp, s: &Session, sub: &Value, prefix: &str) -> Res<(PointerRna, Option<PropId>)> {
    let typed = |py: &mut Interp, class: &Value| -> Res<PointerRna> {
        let of = match class {
            Value::Class(c) => c.find("bl_rna"),
            _ => None,
        };
        match of.as_ref().and_then(Value::downcast::<Struct>).map(|s| &s.ptr.data) {
            Some(Data::Struct(t)) => Ok(PointerRna { type_: Some(*t), ..PointerRna::default() }),
            _ => {
                let name = class.type_name();
                let message =
                    format!("{prefix}, missing bl_rna attribute from '{name}' instance (may not be registered)");
                py.error("TypeError", message)
            }
        }
    };
    let found = |prop: PropRef, ptr: &PointerRna| match prop {
        PropRef::Rna(p) => (ptr.clone(), Some(p)),
        // Custom properties: whatever changes of the data.
        _ => (ptr.clone(), None),
    };
    if let Some(array) = sub.downcast::<Array>() {
        return match array.owner() {
            Some((ptr, prop)) => Ok(found(prop, ptr)),
            None => py.error("TypeError", format!("{prefix}: math argument has no owner")),
        };
    }
    if let Some(p) = sub.downcast::<Property>() {
        return Ok(found(p.prop, &p.ptr));
    }
    if let Some(d) = sub.downcast::<Struct>() {
        return Ok((d.ptr.clone(), None));
    }
    match sub {
        Value::Class(_) => Ok((typed(py, sub)?, None)),
        Value::Tuple(pair) => {
            let [class, name] = pair.as_slice() else {
                return py.error("ValueError", format!("{prefix}: Expected a pair (type, property_id)"));
            };
            let ptr = typed(py, class)?;
            let Some(name) = name.as_str() else {
                return py.error("TypeError", format!("{prefix}: expected property to be a string"));
            };
            match ptr.type_.and_then(|t| s.brna.struct_find_property(t, name)) {
                Some(p) => Ok((ptr, Some(p))),
                None => {
                    let of = s.type_name(&ptr);
                    py.error("TypeError", format!("{prefix}: struct {of} does not contain property {name}"))
                }
            }
        }
        // As the original, which lets anything else be a key nobody publishes.
        _ => Ok((PointerRna::default(), None)),
    }
}

fn data_of(ptr: &PointerRna) -> Option<rna::DataPtr> {
    match ptr.data {
        Data::Dna(at) => Some(at),
        _ => None,
    }
}

/// An argument that has to be named; `position` counts from 1.
fn argument(py: &Interp, kwargs: Kwargs<'_>, of: &str, name: &str, position: usize) -> Res<Value> {
    kwargs
        .iter()
        .find(|k| &*k.0 == name)
        .map(|k| k.1.clone())
        .ok_or_else(|| py.exception("TypeError", format!("{of}() missing required argument '{name}' (pos {position})")))
}

fn subscribe_rna(s: &Rc<Session>, py: &mut Interp, args: &[Value], kwargs: Kwargs<'_>) -> Res<Value> {
    const NAME: &str = "subscribe_rna";
    if !args.is_empty() {
        return py.error("TypeError", format!("{NAME}: only keyword arguments are supported"));
    }
    let sub = argument(py, kwargs, NAME, "key", 1)?;
    let owner = argument(py, kwargs, NAME, "owner", 2)?;
    let call_args = argument(py, kwargs, NAME, "args", 3)?;
    if !matches!(call_args, Value::Tuple(_)) {
        let message = format!("{NAME}() argument 3 must be tuple, not {}", call_args.type_name());
        return py.error("TypeError", message);
    }
    let notify = argument(py, kwargs, NAME, "notify", 4)?;
    if let Some((_, options)) = kwargs.iter().find(|k| &*k.0 == "options") {
        let Value::Set(options) = options else {
            let message = format!("{NAME}() argument 5 must be set, not {}", options.type_name());
            return py.error("TypeError", message);
        };
        let unknown = options.borrow().iter().map(|o| o.0.display()).find(|o| &**o != "PERSISTENT");
        if let Some(o) = unknown {
            return py.error("TypeError", format!("{NAME}: '{o}' not found in ('PERSISTENT')"));
        }
    }
    let (ptr, prop) = key(py, s, &sub, NAME)?;
    if !matches!(notify, Value::Function(_)) {
        return py.error("TypeError", format!("notify expects a function, found {}", notify.type_name()));
    }
    let (by, subscriber) = {
        let mut all = s.subscribers.borrow_mut();
        let by = all.owners.iter().position(|o| o.is(&owner)).unwrap_or_else(|| {
            all.owners.push(owner);
            all.owners.len() - 1
        }) as u32;
        all.all.push(Some((by, call_args, notify)));
        (by, all.all.len() as u32 - 1)
    };
    let (owner, data) = (ptr.owner_id, data_of(&ptr));
    s.send(UpdateEvent::MsgSubscribeRna { owner, data, type_: ptr.type_, prop, by, subscriber });
    Ok(Value::None)
}

fn publish_rna(s: &Rc<Session>, py: &mut Interp, args: &[Value], kwargs: Kwargs<'_>) -> Res<Value> {
    const NAME: &str = "publish_rna";
    if !args.is_empty() {
        return py.error("TypeError", format!("{NAME}: only keyword arguments are supported"));
    }
    let sub = argument(py, kwargs, NAME, "key", 1)?;
    let (ptr, prop) = key(py, s, &sub, NAME)?;
    let (owner, data) = (ptr.owner_id, data_of(&ptr));
    s.send(UpdateEvent::MsgPublishRna { owner, data, type_: ptr.type_, prop });
    Ok(Value::None)
}

fn clear_by_owner(s: &Rc<Session>, owner: &Value) {
    let mut all = s.subscribers.borrow_mut();
    let Some(by) = all.owners.iter().position(|o| o.is(owner)) else { return };
    for link in &mut all.all {
        if link.as_ref().is_some_and(|l| l.0 as usize == by) {
            *link = None;
        }
    }
    drop(all);
    s.send(UpdateEvent::MsgClearByOwner { by: by as u32 });
}

/// Puts the functions in `bpy.msgbus`.
pub fn install(module: &Module, s: &Rc<Session>) {
    let session = s.clone();
    module.function("subscribe_rna", move |py, args, kwargs| subscribe_rna(&session, py, args, kwargs));
    let session = s.clone();
    module.function("publish_rna", move |py, args, kwargs| publish_rna(&session, py, args, kwargs));
    let session = s.clone();
    module.function("clear_by_owner", move |py, args, _| match args {
        [owner] => {
            clear_by_owner(&session, owner);
            Ok(Value::None)
        }
        _ => {
            py.error("TypeError", format!("msgbus.clear_by_owner() takes exactly one argument ({} given)", args.len()))
        }
    });
}

impl Scripts {
    /// `bpy_msgbus_notify`: calls what a subscriber wants called. What goes wrong is said in the log.
    pub fn msgbus_notify(&mut self, subscriber: u32) {
        let link = self.s.subscribers.borrow().all.get(subscriber as usize).cloned().flatten();
        // It may have been cleared since it was told.
        let Some((_, Value::Tuple(args), notify)) = link else { return };
        {
            let mut place = self.s.place.borrow_mut();
            (place.area, place.region, place.space) = (None, None, None);
        }
        match self.py.call(&notify, &args, &[]) {
            Ok(Value::None) => {}
            Ok(_) => log::warn!("bpy.msgbus: ValueError: the return value must be None"),
            Err(e) => log::warn!("bpy.msgbus: {e}"),
        }
    }

    /// The handlers scripts have for a file that was read (`BKE_CB_EVT_LOAD_POST`).
    pub fn file_was_read(&mut self, path: &str) {
        let Ok(handlers) = self.py.import("bpy.app.handlers") else { return };
        let Ok(Value::List(all)) = self.py.attribute(&handlers, &"load_post".into()) else { return };
        // A handler may add others, which wait for the next file.
        let all = all.borrow().clone();
        for f in all {
            if let Err(e) = self.py.call(&f, &[Value::str(path), Value::None], &[]) {
                log::warn!("bpy.app.handlers.load_post: {e}");
            }
        }
    }
}
