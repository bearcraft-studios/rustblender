// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Ported from `source/blender/windowmanager/intern/wm_operator_type.cc` (the registry of
//! operator types, `WM_operatortype_find`), `wm_operators.cc` (`wm_operator_create` with the
//! key map item's properties) and `WM_types.hh` (`wmOperatorStatus`, `wmOperatorType::flag`).
//!
//! An operator type is generic over the context `C` it runs in: the editors write their
//! operators against small traits of their own, and the app, which holds everything, is the
//! context they run with. Properties are the key map items' values ([`KmiValue`]) over the
//! type's declared defaults, as `RNA_*_get` reads an operator's `IDProperty` group.

use crate::event::Event;
use crate::keymap::KmiValue;
use std::any::Any;

/// `wmOperatorStatus`.
pub mod status {
    pub const RUNNING_MODAL: i32 = 1 << 0;
    pub const CANCELLED: i32 = 1 << 1;
    pub const FINISHED: i32 = 1 << 2;
    /// Add this flag if the event should pass through.
    pub const PASS_THROUGH: i32 = 1 << 3;
    /// In case operator got executed outside WM code (like via file-select).
    pub const HANDLED: i32 = 1 << 4;
    /// Used for operators that act indirectly (eg. popup menu).
    pub const INTERFACE: i32 = 1 << 5;
}

/// `wmOperatorType::flag` (`OPTYPE_*`).
pub mod otype_flag {
    pub const REGISTER: u32 = 1 << 0;
    pub const UNDO: u32 = 1 << 1;
    pub const BLOCKING: u32 = 1 << 2;
    pub const MACRO: u32 = 1 << 3;
    pub const GRAB_CURSOR_XY: u32 = 1 << 4;
    pub const GRAB_CURSOR_X: u32 = 1 << 5;
    pub const GRAB_CURSOR_Y: u32 = 1 << 6;
    pub const PRESET: u32 = 1 << 7;
    pub const INTERNAL: u32 = 1 << 8;
    pub const LOCK_BYPASS: u32 = 1 << 9;
    pub const UNDO_GROUPED: u32 = 1 << 10;
    pub const DEPENDS_ON_CURSOR: u32 = 1 << 11;
}

/// `wmOperator::flag`.
pub mod op_flag {
    /// The operator was started from an event (`OP_IS_INVOKE`).
    pub const IS_INVOKE: u32 = 1 << 0;
    pub const IS_REPEAT: u32 = 1 << 1;
    pub const IS_REPEAT_LAST: u32 = 1 << 2;
    pub const IS_MODAL_GRAB_CURSOR: u32 = 1 << 3;
    pub const IS_MODAL_CURSOR_REGION: u32 = 1 << 4;
}

/// A property's default as the operator type declares it (`RNA_def_*`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PropDefault {
    Bool(bool),
    Int(i64),
    Float(f64),
    /// An enum's identifier.
    Enum(&'static str),
}

/// A declared property: its name and default (`RNA_def_property` of `ot->srna`).
#[derive(Clone, Copy, Debug)]
pub struct PropDef {
    pub name: &'static str,
    pub default: PropDefault,
    /// `PROP_SKIP_SAVE`: not kept as the last used value.
    pub skip_save: bool,
}

impl PropDef {
    #[must_use]
    pub const fn new(name: &'static str, default: PropDefault) -> PropDef {
        PropDef { name, default, skip_save: false }
    }

    #[must_use]
    pub const fn skip_save(mut self) -> PropDef {
        self.skip_save = true;
        self
    }
}

/// `wmOperatorType::poll`.
pub type Poll<C> = fn(&C) -> bool;
/// `wmOperatorType::exec`.
pub type Exec<C> = fn(&mut C, &mut Operator) -> i32;
/// `wmOperatorType::invoke` and `wmOperatorType::modal`.
pub type Invoke<C> = fn(&mut C, &mut Operator, &Event) -> i32;
/// `wmOperatorType::cancel`.
pub type Cancel<C> = fn(&mut C, &mut Operator);

/// `wmOperatorType`.
pub struct OperatorType<C> {
    pub idname: &'static str,
    pub name: &'static str,
    pub flag: u32,
    pub poll: Option<Poll<C>>,
    pub exec: Option<Exec<C>>,
    pub invoke: Option<Invoke<C>>,
    pub modal: Option<Invoke<C>>,
    pub cancel: Option<Cancel<C>>,
    pub props: &'static [PropDef],
    /// The name of its modal key map (`wmOperatorType::modalkeymap`, found when it runs).
    pub modalkeymap: Option<&'static str>,
}

impl<C> OperatorType<C> {
    /// A type with nothing but its names; the rest is filled in as `WM_operatortype_append`'s
    /// callback does.
    #[must_use]
    pub fn new(idname: &'static str, name: &'static str) -> OperatorType<C> {
        OperatorType {
            idname,
            name,
            flag: 0,
            poll: None,
            exec: None,
            invoke: None,
            modal: None,
            cancel: None,
            props: &[],
            modalkeymap: None,
        }
    }
}

/// The registered operator types (`global_ops_hash`).
pub struct OperatorTypes<C> {
    types: Vec<OperatorType<C>>,
}

impl<C> Default for OperatorTypes<C> {
    fn default() -> Self {
        OperatorTypes { types: Vec::new() }
    }
}

impl<C> OperatorTypes<C> {
    /// `WM_operatortype_append`: a type with the same name is replaced.
    pub fn append(&mut self, ot: OperatorType<C>) {
        self.types.retain(|t| t.idname != ot.idname);
        self.types.push(ot);
    }

    /// `WM_operatortype_find`.
    #[must_use]
    pub fn find(&self, idname: &str) -> Option<&OperatorType<C>> {
        self.types.iter().find(|t| t.idname == idname)
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.types.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.types.is_empty()
    }
}

/// `wmOperator`: a running or finished call of a type, with its properties.
pub struct Operator {
    pub idname: &'static str,
    /// The values given (by a key map item, or set while running), over `defaults`.
    pub properties: Vec<(String, KmiValue)>,
    pub defaults: &'static [PropDef],
    /// [`op_flag`].
    pub flag: u32,
    /// What a modal operator keeps between events (`wmOperator::customdata`).
    pub customdata: Option<Box<dyn Any>>,
}

impl std::fmt::Debug for Operator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Operator").field("idname", &self.idname).field("properties", &self.properties).finish()
    }
}

impl Operator {
    /// `wm_operator_create` with the properties of a key map item.
    #[must_use]
    pub fn new<C>(ot: &OperatorType<C>, properties: &[(String, KmiValue)]) -> Operator {
        Operator { idname: ot.idname, properties: properties.to_vec(), defaults: ot.props, flag: 0, customdata: None }
    }

    /// `RNA_struct_property_is_set`.
    #[must_use]
    pub fn is_set(&self, name: &str) -> bool {
        self.properties.iter().any(|(n, _)| n == name)
    }

    fn given(&self, name: &str) -> Option<&KmiValue> {
        self.properties.iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }

    fn default_of(&self, name: &str) -> Option<PropDefault> {
        self.defaults.iter().find(|p| p.name == name).map(|p| p.default)
    }

    /// `RNA_int_get`.
    #[must_use]
    pub fn int(&self, name: &str) -> i64 {
        match (self.given(name), self.default_of(name)) {
            (Some(KmiValue::Int(i)), _) => *i,
            (None, Some(PropDefault::Int(i))) => i,
            (Some(KmiValue::Bool(b)), _) => i64::from(*b),
            (Some(KmiValue::Float(f)), _) => *f as i64,
            _ => 0,
        }
    }

    /// `RNA_float_get`.
    #[must_use]
    pub fn float(&self, name: &str) -> f64 {
        match (self.given(name), self.default_of(name)) {
            (Some(KmiValue::Float(f)), _) => *f,
            (None, Some(PropDefault::Float(f))) => f,
            (Some(KmiValue::Int(i)), _) => *i as f64,
            _ => 0.0,
        }
    }

    /// `RNA_boolean_get`.
    #[must_use]
    pub fn boolean(&self, name: &str) -> bool {
        match (self.given(name), self.default_of(name)) {
            (Some(KmiValue::Bool(b)), _) => *b,
            (None, Some(PropDefault::Bool(b))) => b,
            (Some(KmiValue::Int(i)), _) => *i != 0,
            _ => false,
        }
    }

    /// `RNA_enum_get`, as the item's identifier.
    #[must_use]
    pub fn enum_id(&self, name: &str) -> &str {
        match (self.given(name), self.default_of(name)) {
            (Some(KmiValue::Str(s)), _) => s,
            (None, Some(PropDefault::Enum(s))) => s,
            _ => "",
        }
    }

    /// `RNA_*_set`: the property counts as set from now on.
    pub fn set(&mut self, name: &str, value: KmiValue) {
        match self.properties.iter_mut().find(|(n, _)| n == name) {
            Some((_, v)) => *v = value,
            None => self.properties.push((name.to_owned(), value)),
        }
    }
}
