// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Python's values.

use crate::ast::{Expr, Function, Params, Text};
use crate::interp::{Interp, Res};
use rustc_hash::FxHashMap;
use std::any::Any;
use std::cell::RefCell;
use std::rc::{Rc, Weak};

pub type Kwargs<'a> = &'a [(Text, Value)];
type NativeFn = dyn Fn(&mut Interp, &[Value], Kwargs<'_>) -> Res<Value>;

#[derive(Clone)]
pub enum Value {
    None,
    Ellipsis,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(Text),
    Bytes(Rc<[u8]>),
    Tuple(Rc<Vec<Value>>),
    List(Rc<RefCell<Vec<Value>>>),
    Dict(Rc<RefCell<Dict>>),
    Set(Rc<RefCell<Dict>>),
    /// From, to, step.
    Range(i64, i64, i64),
    /// What is left to go through, the next one last.
    Iter(Rc<RefCell<Vec<Value>>>),
    Slice(Rc<[Option<i64>; 3]>),
    Function(Rc<Func>),
    Native(Rc<Native>),
    /// A function with its first argument.
    Bound(Rc<(Value, Value)>),
    StaticMethod(Rc<Value>),
    ClassMethod(Rc<Value>),
    Property(Rc<Value>),
    Class(Rc<Class>),
    Instance(Rc<Instance>),
    Module(Rc<Module>),
    /// `super()`: the class after which to look, and the object or class it is for.
    Super(Rc<(Rc<Class>, Value)>),
    Object(Rc<dyn Object>),
}

/// Something of the program the scripts work with.
pub trait Object {
    /// The name of its type.
    fn type_name(&self) -> Text;

    /// An attribute; none if there is no such one.
    fn get(&self, py: &mut Interp, name: &Text) -> Res<Option<Value>>;

    fn set(&self, py: &mut Interp, name: &Text, _value: Value) -> Res<()> {
        py.error("AttributeError", format!("'{}' object attribute '{name}' is read-only", self.type_name()))
    }

    fn call(&self, py: &mut Interp, _args: &[Value], _kwargs: Kwargs<'_>) -> Res<Value> {
        py.error("TypeError", format!("'{}' object is not callable", self.type_name()))
    }

    fn item(&self, py: &mut Interp, _key: &Value) -> Res<Value> {
        py.error("TypeError", format!("'{}' object is not subscriptable", self.type_name()))
    }

    fn set_item(&self, py: &mut Interp, _key: &Value, _value: Value) -> Res<()> {
        py.error("TypeError", format!("'{}' object does not support item assignment", self.type_name()))
    }

    fn contains(&self, py: &mut Interp, value: &Value) -> Res<bool> {
        let items = self.items(py)?.unwrap_or_default();
        Ok(items.iter().any(|v| v.equals(value)))
    }

    /// Everything in it, for a collection.
    fn items(&self, _py: &mut Interp) -> Res<Option<Vec<Value>>> {
        Ok(None)
    }

    fn truth(&self, _py: &mut Interp) -> Res<bool> {
        Ok(true)
    }

    /// Whether it is one of a class, for `isinstance`.
    fn is_a(&self, class: &Class) -> bool {
        *class.name == *self.type_name()
    }

    /// The class `type()` gives.
    fn class(&self, _py: &mut Interp) -> Option<Value> {
        None
    }

    /// Stands for the same thing.
    fn same(&self, other: &dyn Object) -> bool {
        std::ptr::addr_eq(std::ptr::from_ref(self).cast::<()>(), std::ptr::from_ref(other).cast::<()>())
    }

    fn repr(&self) -> String {
        format!("<{}>", self.type_name())
    }

    fn as_any(&self) -> &dyn Any;
}

pub struct Native {
    pub name: Text,
    pub call: Box<NativeFn>,
    /// Whether it is a method, which gets the object it is called on, as CPython tells built-in
    /// methods from functions.
    pub method: bool,
}

/// Variables of a function, with the ones around it.
pub struct Scope {
    pub vars: RefCell<Vec<(Text, Value)>>,
    pub parent: Option<Rc<Scope>>,
    /// Names that mean the module's or an outer function's.
    pub elsewhere: RefCell<Vec<(Text, bool)>>,
    /// A comprehension's: `:=` goes to the function around it.
    pub inner: bool,
}

impl Scope {
    #[must_use]
    pub fn new(parent: Option<Rc<Scope>>, inner: bool) -> Rc<Scope> {
        Rc::new(Scope { vars: RefCell::new(Vec::new()), parent, elsewhere: RefCell::new(Vec::new()), inner })
    }

    pub fn get(&self, name: &str) -> Option<Value> {
        self.vars.borrow().iter().find(|v| *v.0 == *name).map(|v| v.1.clone())
    }

    pub fn set(&self, name: &Text, value: Value) {
        let mut vars = self.vars.borrow_mut();
        match vars.iter_mut().find(|v| v.0 == *name) {
            Some(v) => v.1 = value,
            None => vars.push((name.clone(), value)),
        }
    }

    pub fn remove(&self, name: &str) -> bool {
        let mut vars = self.vars.borrow_mut();
        let at = vars.iter().position(|v| *v.0 == *name);
        at.inspect(|i| {
            vars.swap_remove(*i);
        })
        .is_some()
    }
}

/// What a function does.
pub enum Body {
    Def(Rc<Function>),
    Lambda(Rc<Params>, Rc<Expr>),
}

pub struct Func {
    pub name: Text,
    pub body: Body,
    /// Defaults of the parameters in their order, those given by name only at the end.
    pub defaults: Vec<Option<Value>>,
    pub globals: Rc<Module>,
    pub scope: Option<Rc<Scope>>,
    /// The class it was defined in, for `super()`.
    pub class: RefCell<Option<std::rc::Weak<Class>>>,
    pub attributes: RefCell<FxHashMap<Text, Value>>,
}

pub struct Class {
    pub name: Text,
    pub module: Text,
    pub bases: Vec<Rc<Class>>,
    /// Itself, then its bases in the order they are asked; without itself here, which would keep
    /// it alive.
    pub order: Vec<Rc<Class>>,
    pub attributes: RefCell<FxHashMap<Text, Value>>,
    /// The names in the order they were set.
    pub names: RefCell<Vec<Text>>,
    /// The classes that name this one as a base, those that are still there (`__subclasses__`).
    pub made_from: RefCell<Vec<Weak<Class>>>,
}

impl Class {
    /// A class its bases know of.
    #[must_use]
    pub fn new(class: Class) -> Rc<Class> {
        let class = Rc::new(class);
        for base in &class.bases {
            let mut all = base.made_from.borrow_mut();
            all.retain(|c| c.strong_count() != 0);
            all.push(Rc::downgrade(&class));
        }
        class
    }

    /// An attribute of its own or of a base.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<Value> {
        let own = self.attributes.borrow().get(name).cloned();
        own.or_else(|| self.order.iter().find_map(|c| c.attributes.borrow().get(name).cloned()))
    }

    pub fn set(&self, name: &Text, value: Value) {
        if self.attributes.borrow_mut().insert(name.clone(), value).is_none() {
            self.names.borrow_mut().push(name.clone());
        }
    }

    #[must_use]
    pub fn is_subclass(&self, other: &Class) -> bool {
        std::ptr::eq(self, other) || self.order.iter().any(|c| std::ptr::eq(&**c, other))
    }

    #[must_use]
    pub fn derives_from(&self, name: &str) -> bool {
        *self.name == *name || self.order.iter().any(|c| *c.name == *name)
    }
}

pub struct Instance {
    pub class: Rc<Class>,
    pub attributes: RefCell<FxHashMap<Text, Value>>,
}

pub struct Module {
    pub name: Text,
    /// The folder modules inside it are looked for in (a package's name).
    pub is_package: bool,
    pub vars: RefCell<FxHashMap<Text, Value>>,
    /// Gives what isn't in `vars`.
    pub missing: RefCell<Option<Rc<Missing>>>,
}

pub type Missing = dyn Fn(&mut Interp, &Text) -> Res<Option<Value>>;

impl Module {
    #[must_use]
    pub fn new(name: &str, is_package: bool) -> Rc<Module> {
        Rc::new(Module { name: name.into(), is_package, vars: RefCell::default(), missing: RefCell::new(None) })
    }

    pub fn set(&self, name: &str, value: Value) {
        self.vars.borrow_mut().insert(name.into(), value);
    }

    pub fn function(&self, name: &str, f: impl Fn(&mut Interp, &[Value], Kwargs<'_>) -> Res<Value> + 'static) {
        self.set(name, Value::native(name, f));
    }
}

/// A value as a key.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Key {
    None,
    Int(i64),
    Float(u64),
    Str(Text),
    Bytes(Rc<[u8]>),
    Tuple(Vec<Key>),
    Address(usize),
}

/// A dictionary (or a set, without values) that keeps the order things came in.
#[derive(Default, Clone)]
pub struct Dict {
    entries: Vec<(Key, Value, Value)>,
    /// Only for the bigger ones.
    index: FxHashMap<Key, usize>,
}

const INDEXED: usize = 12;

impl Dict {
    fn position(&self, key: &Key) -> Option<usize> {
        if self.entries.len() > INDEXED {
            self.index.get(key).copied()
        } else {
            self.entries.iter().position(|e| e.0 == *key)
        }
    }

    #[must_use]
    pub fn get(&self, key: &Key) -> Option<&Value> {
        self.position(key).and_then(|i| self.entries.get(i)).map(|e| &e.2)
    }

    #[must_use]
    pub fn contains(&self, key: &Key) -> bool {
        self.position(key).is_some()
    }

    fn reindex(&mut self) {
        self.index = if self.entries.len() > INDEXED {
            self.entries.iter().enumerate().map(|(i, e)| (e.0.clone(), i)).collect()
        } else {
            FxHashMap::default()
        };
    }

    pub fn insert(&mut self, key: Key, name: Value, value: Value) {
        if let Some(e) = self.position(&key).and_then(|i| self.entries.get_mut(i)) {
            e.2 = value;
            return;
        }
        self.entries.push((key.clone(), name, value));
        if self.entries.len() == INDEXED + 1 {
            self.reindex();
        } else if self.entries.len() > INDEXED {
            self.index.insert(key, self.entries.len() - 1);
        }
    }

    pub fn remove(&mut self, key: &Key) -> Option<Value> {
        let i = self.position(key)?;
        let old = self.entries.remove(i);
        self.reindex();
        Some(old.2)
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&Value, &Value)> {
        self.entries.iter().map(|e| (&e.1, &e.2))
    }

    pub fn keys(&self) -> impl Iterator<Item = &Key> {
        self.entries.iter().map(|e| &e.0)
    }
}

impl Value {
    #[must_use]
    pub fn str(s: &str) -> Value {
        Value::Str(s.into())
    }

    #[must_use]
    pub fn list(items: Vec<Value>) -> Value {
        Value::List(Rc::new(RefCell::new(items)))
    }

    #[must_use]
    pub fn tuple(items: Vec<Value>) -> Value {
        Value::Tuple(Rc::new(items))
    }

    #[must_use]
    pub fn iter(mut items: Vec<Value>) -> Value {
        items.reverse();
        Value::Iter(Rc::new(RefCell::new(items)))
    }

    pub fn native(name: &str, f: impl Fn(&mut Interp, &[Value], Kwargs<'_>) -> Res<Value> + 'static) -> Value {
        Value::Native(Rc::new(Native { name: name.into(), call: Box::new(f), method: false }))
    }

    /// A function for a class: its first argument is the object.
    pub fn native_method(name: &str, f: impl Fn(&mut Interp, &[Value], Kwargs<'_>) -> Res<Value> + 'static) -> Value {
        Value::Native(Rc::new(Native { name: name.into(), call: Box::new(f), method: true }))
    }

    /// A set of words, as for flags.
    pub fn set_of<'a>(words: impl IntoIterator<Item = &'a str>) -> Value {
        let mut d = Dict::default();
        for w in words {
            d.insert(Key::Str(w.into()), Value::str(w), Value::None);
        }
        Value::Set(Rc::new(RefCell::new(d)))
    }

    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_int(&self) -> Option<i64> {
        match self {
            Value::Int(v) => Some(*v),
            Value::Bool(v) => Some(i64::from(*v)),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_float(&self) -> Option<f64> {
        match self {
            Value::Float(v) => Some(*v),
            v => v.as_int().map(|v| v as f64),
        }
    }

    /// The object of a certain kind it is.
    #[must_use]
    pub fn downcast<T: 'static>(&self) -> Option<&T> {
        match self {
            Value::Object(o) => o.as_any().downcast_ref(),
            _ => None,
        }
    }

    /// `==`, without asking scripts.
    #[must_use]
    pub fn equals(&self, other: &Value) -> bool {
        use Value as V;
        match (self, other) {
            (V::None, V::None) | (V::Ellipsis, V::Ellipsis) => true,
            (V::Str(a), V::Str(b)) => a == b,
            (V::Bytes(a), V::Bytes(b)) => a == b,
            (V::Tuple(a), V::Tuple(b)) => a.len() == b.len() && a.iter().zip(b.iter()).all(|(a, b)| a.equals(b)),
            (V::List(a), V::List(b)) => {
                Rc::ptr_eq(a, b) || {
                    let (a, b) = (a.borrow(), b.borrow());
                    a.len() == b.len() && a.iter().zip(b.iter()).all(|(a, b)| a.equals(b))
                }
            }
            (V::Set(a), V::Set(b)) => {
                let (a, b) = (a.borrow(), b.borrow());
                a.len() == b.len() && a.keys().all(|k| b.contains(k))
            }
            (V::Dict(a), V::Dict(b)) => {
                let (a, b) = (a.borrow(), b.borrow());
                a.len() == b.len() && a.entries.iter().all(|e| b.get(&e.0).is_some_and(|v| v.equals(&e.2)))
            }
            (V::Range(a, b, c), V::Range(d, e, f)) => (a, b, c) == (d, e, f),
            (V::Object(a), V::Object(b)) => a.same(&**b),
            _ => match (self.as_int(), other.as_int()) {
                (Some(a), Some(b)) => a == b,
                _ => match (self.as_float(), other.as_float()) {
                    (Some(a), Some(b)) => a == b,
                    _ => self.address().is_some_and(|a| Some(a) == other.address()),
                },
            },
        }
    }

    /// `is`.
    #[must_use]
    pub fn is(&self, other: &Value) -> bool {
        match (self, other) {
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Bool(_), _) | (_, Value::Bool(_)) => false,
            (Value::List(_) | Value::Dict(_) | Value::Set(_), _) => self.address() == other.address(),
            _ => self.equals(other),
        }
    }

    fn address(&self) -> Option<usize> {
        fn of<T: ?Sized>(r: &Rc<T>) -> Option<usize> {
            Some(Rc::as_ptr(r).cast::<()>() as usize)
        }
        match self {
            Value::List(v) => of(v),
            Value::Dict(v) | Value::Set(v) => of(v),
            Value::Iter(v) => of(v),
            Value::Function(v) => of(v),
            Value::Native(v) => of(v),
            Value::Bound(v) => of(v),
            Value::Class(v) => of(v),
            Value::Instance(v) => of(v),
            Value::Module(v) => of(v),
            Value::Object(v) => of(v),
            _ => None,
        }
    }

    /// As a key, if it can be one.
    #[must_use]
    pub fn key(&self) -> Option<Key> {
        Some(match self {
            Value::None => Key::None,
            Value::Bool(v) => Key::Int(i64::from(*v)),
            Value::Int(v) => Key::Int(*v),
            Value::Float(v) if v.fract() == 0.0 && v.abs() < 1e15 => Key::Int(*v as i64),
            Value::Float(v) => Key::Float(v.to_bits()),
            Value::Str(s) => Key::Str(s.clone()),
            Value::Bytes(s) => Key::Bytes(s.clone()),
            Value::Tuple(t) => Key::Tuple(t.iter().map(Value::key).collect::<Option<_>>()?),
            Value::List(_) | Value::Dict(_) | Value::Set(_) => return None,
            other => Key::Address(other.address()?),
        })
    }

    #[must_use]
    pub fn type_name(&self) -> Text {
        match self {
            Value::None => "NoneType".into(),
            Value::Ellipsis => "ellipsis".into(),
            Value::Bool(_) => "bool".into(),
            Value::Int(_) => "int".into(),
            Value::Float(_) => "float".into(),
            Value::Str(_) => "str".into(),
            Value::Bytes(_) => "bytes".into(),
            Value::Tuple(_) => "tuple".into(),
            Value::List(_) => "list".into(),
            Value::Dict(_) => "dict".into(),
            Value::Set(_) => "set".into(),
            Value::Range(..) => "range".into(),
            Value::Iter(_) => "generator".into(),
            Value::Slice(_) => "slice".into(),
            Value::Function(_) => "function".into(),
            Value::Native(_) => "builtin_function_or_method".into(),
            Value::Bound(_) => "method".into(),
            Value::StaticMethod(_) => "staticmethod".into(),
            Value::ClassMethod(_) => "classmethod".into(),
            Value::Property(_) => "property".into(),
            Value::Class(_) => "type".into(),
            Value::Instance(i) => i.class.name.clone(),
            Value::Module(_) => "module".into(),
            Value::Super(_) => "super".into(),
            Value::Object(o) => o.type_name(),
        }
    }

    /// `repr()`, without asking scripts.
    #[must_use]
    pub fn repr(&self) -> String {
        let join = |items: &mut dyn Iterator<Item = String>| items.collect::<Vec<_>>().join(", ");
        match self {
            Value::None => "None".to_owned(),
            Value::Ellipsis => "Ellipsis".to_owned(),
            Value::Bool(v) => if *v { "True" } else { "False" }.to_owned(),
            Value::Int(v) => v.to_string(),
            Value::Float(v) => float_repr(*v),
            Value::Str(s) => {
                let quote = if s.contains('\'') && !s.contains('"') { '"' } else { '\'' };
                let mut out = String::from(quote);
                for c in s.chars() {
                    match c {
                        '\n' => out.push_str("\\n"),
                        '\t' => out.push_str("\\t"),
                        '\r' => out.push_str("\\r"),
                        '\\' => out.push_str("\\\\"),
                        c if c == quote => {
                            out.push('\\');
                            out.push(c);
                        }
                        c => out.push(c),
                    }
                }
                out.push(quote);
                out
            }
            Value::Bytes(b) => format!("b{:?}", String::from_utf8_lossy(b)),
            Value::Tuple(t) => match t.as_slice() {
                [one] => format!("({},)", one.repr()),
                all => format!("({})", join(&mut all.iter().map(Value::repr))),
            },
            Value::List(l) => format!("[{}]", join(&mut l.borrow().iter().map(Value::repr))),
            Value::Dict(d) => {
                format!("{{{}}}", join(&mut d.borrow().iter().map(|(k, v)| format!("{}: {}", k.repr(), v.repr()))))
            }
            Value::Set(d) if d.borrow().is_empty() => "set()".to_owned(),
            Value::Set(d) => format!("{{{}}}", join(&mut d.borrow().iter().map(|(k, _)| k.repr()))),
            Value::Range(a, b, 1) => format!("range({a}, {b})"),
            Value::Range(a, b, c) => format!("range({a}, {b}, {c})"),
            Value::Class(c) if &*c.module == "builtins" => format!("<class '{}'>", c.name),
            Value::Class(c) => format!("<class '{}.{}'>", c.module, c.name),
            Value::Function(f) => format!("<function {}>", f.name),
            Value::Native(f) => format!("<built-in function {}>", f.name),
            Value::Module(m) => format!("<module '{}'>", m.name),
            Value::Object(o) => o.repr(),
            other => format!("<{} object>", other.type_name()),
        }
    }

    /// `str()`, without asking scripts.
    #[must_use]
    pub fn display(&self) -> Text {
        match self {
            Value::Str(s) => s.clone(),
            Value::Instance(i) => match i.attributes.borrow().get("args") {
                Some(Value::Tuple(t)) if t.len() == 1 => t.first().map(Value::display).unwrap_or_default(),
                _ => self.repr().into(),
            },
            v => v.repr().into(),
        }
    }
}

/// The shortest text that gives the same number, as Python writes it.
#[must_use]
pub fn float_repr(v: f64) -> String {
    if v.is_nan() {
        return "nan".to_owned();
    }
    if v.is_infinite() {
        return if v > 0.0 { "inf" } else { "-inf" }.to_owned();
    }
    let size = v.abs();
    if size != 0.0 && !(1e-4..1e16).contains(&size) {
        let text = format!("{v:e}");
        let (digits, exponent) = text.split_once('e').unwrap_or((&text, "0"));
        let exponent: i32 = exponent.parse().unwrap_or(0);
        return format!("{digits}e{}{:02}", if exponent < 0 { '-' } else { '+' }, exponent.abs());
    }
    let text = v.to_string();
    if text.contains('.') { text } else { text + ".0" }
}
