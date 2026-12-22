// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Python's built-in functions, exceptions, and the methods of strings, lists, dictionaries and
//! sets.

use crate::ast::Text;
use crate::interp::{Interp, Res};
use crate::value::{Class, Dict, Func, Key, Kwargs, Module, Value, float_repr};
use std::cell::RefCell;
use std::rc::Rc;

/// Exceptions with the one each is a kind of.
const EXCEPTIONS: &[(&str, &str)] = &[
    ("BaseException", ""),
    ("Exception", "BaseException"),
    ("ArithmeticError", "Exception"),
    ("OverflowError", "ArithmeticError"),
    ("ZeroDivisionError", "ArithmeticError"),
    ("AssertionError", "Exception"),
    ("AttributeError", "Exception"),
    ("ImportError", "Exception"),
    ("ModuleNotFoundError", "ImportError"),
    ("LookupError", "Exception"),
    ("IndexError", "LookupError"),
    ("KeyError", "LookupError"),
    ("NameError", "Exception"),
    ("OSError", "Exception"),
    ("FileNotFoundError", "OSError"),
    ("PermissionError", "OSError"),
    ("ReferenceError", "Exception"),
    ("RuntimeError", "Exception"),
    ("NotImplementedError", "RuntimeError"),
    ("RecursionError", "RuntimeError"),
    ("StopIteration", "Exception"),
    ("SyntaxError", "Exception"),
    ("TypeError", "Exception"),
    ("ValueError", "Exception"),
    ("UnicodeDecodeError", "ValueError"),
];

fn first<'a>(py: &Interp, args: &'a [Value]) -> Res<&'a Value> {
    match args.first() {
        Some(v) => Ok(v),
        None => py.error("TypeError", "expected at least 1 argument"),
    }
}

fn keyword<'a>(kwargs: Kwargs<'a>, name: &str) -> Option<&'a Value> {
    kwargs.iter().find(|k| &*k.0 == name).map(|k| &k.1)
}

fn text(py: &Interp, v: Option<&Value>) -> Res<Text> {
    match v {
        Some(Value::Str(s)) => Ok(s.clone()),
        Some(v) => py.error("TypeError", format!("must be str, not {}", v.type_name())),
        None => py.error("TypeError", "expected a string"),
    }
}

fn empty_class(name: &str) -> Rc<Class> {
    Rc::new(Class {
        name: name.into(),
        module: "builtins".into(),
        bases: Vec::new(),
        order: Vec::new(),
        attributes: RefCell::default(),
        names: RefCell::default(),
        made_from: RefCell::default(),
    })
}

/// A class whose objects are made by a function.
fn kind(py: &mut Interp, name: &str, new: impl Fn(&mut Interp, &[Value], Kwargs<'_>) -> Res<Value> + 'static) {
    let class = empty_class(name);
    // The class itself comes first.
    let new = Value::native(name, move |py, args, kwargs| new(py, args.get(1..).unwrap_or_default(), kwargs));
    class.set(&"__new__".into(), new);
    py.builtins.set(name, Value::Class(class));
}

pub(crate) fn install(py: &mut Interp) {
    for (name, base) in EXCEPTIONS {
        let bases = match py.builtins.vars.borrow().get(*base) {
            Some(Value::Class(c)) => vec![c.clone()],
            _ => Vec::new(),
        };
        if let Ok(c) = py.make_class((*name).into(), "builtins".into(), bases) {
            py.builtins.set(name, Value::Class(c));
        }
    }
    // Made as any class's are, each one a thing of its own.
    py.builtins.set("object", Value::Class(empty_class("object")));
    kind(py, "type", |py, args, kwargs| match args {
        [name, bases, Value::Dict(names)] => new_type(py, name, bases, names, kwargs),
        _ => type_of(py, first(py, args)?),
    });
    kind(py, "bool", |py, args, _| match args.first() {
        Some(v) => py.truth(v).map(Value::Bool),
        None => Ok(Value::Bool(false)),
    });
    kind(py, "int", |py, args, _| match args.first() {
        None => Ok(Value::Int(0)),
        Some(Value::Float(f)) => Ok(Value::Int(*f as i64)),
        Some(Value::Str(s)) => {
            let radix = args.get(1).and_then(Value::as_int).unwrap_or(10).clamp(2, 36) as u32;
            match i64::from_str_radix(s.trim(), radix) {
                Ok(v) => Ok(Value::Int(v)),
                Err(_) => py.error("ValueError", format!("invalid literal for int() with base {radix}: '{s}'")),
            }
        }
        Some(v) => match v.as_int() {
            Some(v) => Ok(Value::Int(v)),
            None => py.error(
                "TypeError",
                format!("int() argument must be a string or a real number, not '{}'", v.type_name()),
            ),
        },
    });
    kind(py, "float", |py, args, _| match args.first() {
        None => Ok(Value::Float(0.0)),
        Some(Value::Str(s)) => match s.trim().parse() {
            Ok(v) => Ok(Value::Float(v)),
            Err(_) => py.error("ValueError", format!("could not convert string to float: '{s}'")),
        },
        Some(v) => match v.as_float() {
            Some(v) => Ok(Value::Float(v)),
            None => py.error(
                "TypeError",
                format!("float() argument must be a string or a real number, not '{}'", v.type_name()),
            ),
        },
    });
    kind(py, "str", |py, args, _| match args.first() {
        None => Ok(Value::str("")),
        Some(v) => to_str(py, v).map(Value::Str),
    });
    kind(py, "bytes", |_, _, _| Ok(Value::Bytes(Rc::from([].as_slice()))));
    kind(py, "list", |py, args, _| match args.first() {
        Some(v) => py.iterate(v).map(Value::list),
        None => Ok(Value::list(Vec::new())),
    });
    kind(py, "tuple", |py, args, _| match args.first() {
        Some(v) => py.iterate(v).map(Value::tuple),
        None => Ok(Value::tuple(Vec::new())),
    });
    for name in ["set", "frozenset"] {
        kind(py, name, |py, args, _| {
            let items = match args.first() {
                Some(v) => py.iterate(v)?,
                None => Vec::new(),
            };
            py.set_from(items)
        });
    }
    kind(py, "dict", |py, args, kwargs| {
        let d = Value::Dict(Rc::default());
        update(py, &d, args, kwargs)?;
        Ok(d)
    });
    kind(py, "range", |py, args, _| {
        let numbers: Vec<i64> = args.iter().filter_map(Value::as_int).collect();
        match *numbers.as_slice() {
            [to] => Ok(Value::Range(0, to, 1)),
            [from, to] => Ok(Value::Range(from, to, 1)),
            [from, to, step] if step != 0 => Ok(Value::Range(from, to, step)),
            _ => py.error("TypeError", "range() needs one to three whole numbers"),
        }
    });
    kind(py, "enumerate", |py, args, kwargs| {
        let from = keyword(kwargs, "start").or(args.get(1)).and_then(Value::as_int).unwrap_or(0);
        let items = py.iterate(first(py, args)?)?;
        Ok(Value::iter((from..).zip(items).map(|(i, v)| Value::tuple(vec![Value::Int(i), v])).collect()))
    });
    kind(py, "zip", |py, args, _| {
        let lists = args.iter().map(|a| py.iterate(a)).collect::<Res<Vec<_>>>()?;
        let shortest = lists.iter().map(Vec::len).min().unwrap_or(0);
        let row = |i: usize| Value::tuple(lists.iter().filter_map(|l| l.get(i).cloned()).collect());
        Ok(Value::iter((0..shortest).map(row).collect()))
    });
    kind(py, "reversed", |py, args, _| {
        let mut items = py.iterate(first(py, args)?)?;
        items.reverse();
        Ok(Value::iter(items))
    });
    kind(py, "map", |py, args, _| {
        let (Some(f), Some(list)) = (args.first(), args.get(1)) else {
            return py.error("TypeError", "map() needs two arguments");
        };
        let items = py.iterate(list)?;
        items.into_iter().map(|v| py.call(f, &[v], &[])).collect::<Res<Vec<_>>>().map(Value::iter)
    });
    kind(py, "filter", |py, args, _| {
        let (Some(f), Some(list)) = (args.first(), args.get(1)) else {
            return py.error("TypeError", "filter() needs two arguments");
        };
        let mut out = Vec::new();
        for v in py.iterate(list)? {
            let keep = if matches!(f, Value::None) { v.clone() } else { py.call(f, std::slice::from_ref(&v), &[])? };
            if py.truth(&keep)? {
                out.push(v);
            }
        }
        Ok(Value::iter(out))
    });
    kind(py, "property", |py, args, _| Ok(Value::Property(Rc::new(first(py, args)?.clone()))));
    kind(py, "classmethod", |py, args, _| Ok(Value::ClassMethod(Rc::new(first(py, args)?.clone()))));
    kind(py, "staticmethod", |py, args, _| Ok(Value::StaticMethod(Rc::new(first(py, args)?.clone()))));
    functions(&py.builtins.clone());
}

fn functions(b: &Rc<Module>) {
    b.function("len", |py, args, _| length(py, first(py, args)?).map(|n| Value::Int(n as i64)));
    b.function("print", |py, args, _| {
        let parts = args.iter().map(|a| to_str(py, a)).collect::<Res<Vec<_>>>()?;
        match &mut py.printed {
            Some(p) => p.push(parts.join(" ")),
            None => log::info!("{}", parts.join(" ")),
        }
        Ok(Value::None)
    });
    b.function("repr", |py, args, _| Ok(Value::str(&first(py, args)?.repr())));
    b.function("id", |py, args, _| Ok(Value::Int(std::ptr::from_ref(first(py, args)?) as usize as i64)));
    b.function("hash", |py, args, _| {
        use std::hash::{Hash, Hasher};
        let mut h = rustc_hash::FxHasher::default();
        first(py, args)?.key().hash(&mut h);
        Ok(Value::Int(h.finish() as i64))
    });
    b.function("callable", |py, args, _| {
        Ok(Value::Bool(match first(py, args)? {
            Value::Function(_) | Value::Native(_) | Value::Bound(_) | Value::Class(_) => true,
            Value::Instance(i) => i.class.find("__call__").is_some(),
            _ => false,
        }))
    });
    b.function("getattr", |py, args, _| {
        let (Some(o), name) = (args.first(), text(py, args.get(1))?) else {
            return py.error("TypeError", "getattr() needs an object");
        };
        match (py.find_attribute(o, &name)?, args.get(2)) {
            (Some(v), _) => Ok(v),
            (None, Some(v)) => Ok(v.clone()),
            (None, None) => py.attribute(o, &name),
        }
    });
    b.function("hasattr", |py, args, _| {
        let name = text(py, args.get(1))?;
        Ok(Value::Bool(py.find_attribute(first(py, args)?, &name)?.is_some()))
    });
    b.function("setattr", |py, args, _| {
        let name = text(py, args.get(1))?;
        let value = args.get(2).cloned().unwrap_or(Value::None);
        py.set_attribute(first(py, args)?, &name, value)?;
        Ok(Value::None)
    });
    b.function("isinstance", |py, args, _| {
        let kind = args.get(1).cloned().unwrap_or(Value::None);
        py.is_instance(first(py, args)?, &kind).map(Value::Bool)
    });
    b.function("issubclass", |py, args, _| match (args.first(), args.get(1)) {
        (Some(Value::Class(a)), Some(Value::Class(b))) => Ok(Value::Bool(a.is_subclass(b))),
        (Some(Value::Class(a)), Some(Value::Tuple(all))) => {
            Ok(Value::Bool(all.iter().any(|b| matches!(b, Value::Class(b) if a.is_subclass(b)))))
        }
        _ => py.error("TypeError", "issubclass() needs classes"),
    });
    b.function("iter", |py, args, _| match first(py, args)? {
        v if matches!(v, Value::Iter(_)) || *v.type_name() == *"generator" => Ok(v.clone()),
        v => py.iterate(v).map(Value::iter),
    });
    b.function("next", |py, args, _| {
        let Some(next) = py.advance(first(py, args)?)? else {
            return py.error("TypeError", "object is not an iterator");
        };
        match (next, args.get(1)) {
            (Some(v), _) => Ok(v),
            (None, Some(v)) => Ok(v.clone()),
            (None, None) => py.error("StopIteration", ""),
        }
    });
    b.function("any", |py, args, _| {
        for v in py.iterate(first(py, args)?)? {
            if py.truth(&v)? {
                return Ok(Value::Bool(true));
            }
        }
        Ok(Value::Bool(false))
    });
    b.function("all", |py, args, _| {
        for v in py.iterate(first(py, args)?)? {
            if !py.truth(&v)? {
                return Ok(Value::Bool(false));
            }
        }
        Ok(Value::Bool(true))
    });
    b.function("sum", |py, args, _| {
        let mut total = args.get(1).cloned().unwrap_or(Value::Int(0));
        for v in py.iterate(first(py, args)?)? {
            total = py.binary(&total, crate::ast::BinOp::Add, &v)?;
        }
        Ok(total)
    });
    for (name, wanted) in [("min", std::cmp::Ordering::Less), ("max", std::cmp::Ordering::Greater)] {
        b.function(name, move |py, args, kwargs| {
            let items = if args.len() > 1 { args.to_vec() } else { py.iterate(first(py, args)?)? };
            let keyed = with_keys(py, items, keyword(kwargs, "key"))?;
            let mut best: Option<(Value, Value)> = None;
            for (k, v) in keyed {
                let better = match &best {
                    Some(b) => py.order(&k, &b.0)? == Some(wanted),
                    None => true,
                };
                if better {
                    best = Some((k, v));
                }
            }
            match (best, keyword(kwargs, "default")) {
                (Some(b), _) => Ok(b.1),
                (None, Some(d)) => Ok(d.clone()),
                (None, None) => py.error("ValueError", "empty sequence"),
            }
        });
    }
    b.function("sorted", |py, args, kwargs| {
        let items = py.iterate(first(py, args)?)?;
        sort(py, items, kwargs).map(Value::list)
    });
    b.function("abs", |py, args, _| match first(py, args)? {
        Value::Float(f) => Ok(Value::Float(f.abs())),
        v => match v.as_int() {
            Some(v) => Ok(Value::Int(v.wrapping_abs())),
            None => py.error("TypeError", "bad operand type for abs()"),
        },
    });
    b.function("round", |py, args, _| {
        let Some(v) = first(py, args)?.as_float() else { return py.error("TypeError", "a number is needed") };
        match args.get(1).and_then(Value::as_int) {
            Some(digits) if first(py, args)?.as_int().is_some() => {
                let by = 10f64.powi((-digits).clamp(0, 18) as i32);
                Ok(Value::Int(((v / by).round_ties_even() * by) as i64))
            }
            // Correctly rounded, as printing it with so many digits is.
            Some(digits) if digits >= 0 => {
                Ok(Value::Float(format!("{v:.*}", digits.min(300) as usize).parse().unwrap_or(v)))
            }
            Some(digits) => {
                let by = 10f64.powi(-digits as i32);
                Ok(Value::Float((v / by).round_ties_even() * by))
            }
            None => Ok(Value::Int(v.round_ties_even() as i64)),
        }
    });
    b.function("pow", |py, args, _| match args {
        [a, b, ..] => py.binary(a, crate::ast::BinOp::Pow, b),
        _ => py.error("TypeError", "pow() needs two arguments"),
    });
    b.function("divmod", |py, args, _| match args {
        [a, b, ..] => {
            let q = py.binary(a, crate::ast::BinOp::FloorDiv, b)?;
            Ok(Value::tuple(vec![q, py.binary(a, crate::ast::BinOp::Mod, b)?]))
        }
        _ => py.error("TypeError", "divmod() needs two arguments"),
    });
    b.function("chr", |py, args, _| match first(py, args)?.as_int().and_then(|v| char::from_u32(v as u32)) {
        Some(c) => Ok(Value::str(&c.to_string())),
        None => py.error("ValueError", "chr() arg not in range"),
    });
    b.function("ord", |py, args, _| {
        Ok(Value::Int(text(py, args.first())?.chars().next().map_or(0, |c| i64::from(u32::from(c)))))
    });
    b.function("dir", |py, args, _| {
        let mut names: Vec<Text> = match first(py, args)? {
            Value::Class(c) => std::iter::once(c).chain(&c.order).flat_map(|c| c.names.borrow().clone()).collect(),
            Value::Module(m) => m.vars.borrow().keys().cloned().collect(),
            Value::Instance(i) => i.attributes.borrow().keys().cloned().collect(),
            _ => Vec::new(),
        };
        names.sort();
        names.dedup();
        Ok(Value::list(names.into_iter().map(Value::Str).collect()))
    });
    b.function("vars", |py, args, _| py.attribute(first(py, args)?, &"__dict__".into()));
    b.function("__import__", |py, args, kwargs| {
        let name = text(py, args.first().or_else(|| keyword(kwargs, "name")))?;
        let full = py.import(&name)?;
        let wanted = match args.get(3).or_else(|| keyword(kwargs, "fromlist")) {
            Some(v) if !matches!(v, Value::None) => py.iterate(v)?,
            _ => Vec::new(),
        };
        if !wanted.is_empty() {
            // `_handle_fromlist`: the module itself, with those of its inner modules loaded.
            for inner in &wanted {
                let inner = text(py, Some(inner))?;
                if py.find_attribute(&full, &inner)?.is_none() {
                    match py.import(&format!("{name}.{inner}")) {
                        Err(e) if !e.is("ModuleNotFoundError") => return Err(e),
                        _ => {}
                    }
                }
            }
            return Ok(full);
        }
        match name.split_once('.') {
            Some((package, _)) => py.import(package),
            None => Ok(full),
        }
    });
    b.set("NotImplemented", Value::Ellipsis);
    b.set("__debug__", Value::Bool(false));
}

/// `type(name, bases, names)`: a class made without a `class` statement.
fn new_type(py: &mut Interp, name: &Value, bases: &Value, names: &Rc<RefCell<Dict>>, kwargs: Kwargs<'_>) -> Res<Value> {
    let name = text(py, Some(name))?;
    let mut classes = Vec::new();
    for b in py.iterate(bases)? {
        match b {
            Value::Class(c) => classes.push(c),
            v => return py.error("TypeError", format!("'{}' object can't be a base class", v.type_name())),
        }
    }
    let names: Vec<_> = names.borrow().iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    // CPython has the caller's module here, which is not known: the first base's is close.
    let module = classes.first().map_or_else(|| "builtins".into(), |c| c.module.clone());
    let class = py.make_class(name, module, classes)?;
    for (k, v) in names {
        let k = text(py, Some(&k))?;
        class.set(&k, v);
    }
    Interp::own_methods(&class);
    if let Some(hook) = Interp::subclass_hook(&class) {
        py.call(&hook, &[Value::Class(class.clone())], kwargs)?;
    }
    Ok(Value::Class(class))
}

/// `type(v)`.
fn type_of(py: &mut Interp, v: &Value) -> Res<Value> {
    match v {
        Value::Instance(i) => Ok(Value::Class(i.class.clone())),
        Value::Object(o) => {
            let o = o.clone();
            match o.class(py) {
                Some(c) => Ok(c),
                None => py.error("TypeError", format!("the type of '{}' is not available", o.type_name())),
            }
        }
        v => {
            let name = v.type_name();
            if let Some(c) = py.builtins.vars.borrow().get(&name) {
                return Ok(c.clone());
            }
            py.make_class(name, "builtins".into(), Vec::new()).map(Value::Class)
        }
    }
}

/// `str(v)`.
pub fn to_str(py: &mut Interp, v: &Value) -> Res<Text> {
    match py.special(v, "__str__")? {
        Some(f) => Ok(py.call(&f, &[], &[])?.display()),
        None => Ok(v.display()),
    }
}

pub(crate) fn length(py: &mut Interp, v: &Value) -> Res<usize> {
    Ok(match v {
        Value::Str(s) => s.chars().count(),
        Value::Bytes(b) => b.len(),
        Value::Tuple(t) => t.len(),
        Value::List(l) => l.borrow().len(),
        Value::Dict(d) | Value::Set(d) => d.borrow().len(),
        Value::Range(..) => py.iterate(v)?.len(),
        Value::Object(o) => {
            let o = o.clone();
            match o.items(py)? {
                Some(items) => items.len(),
                None => return py.error("TypeError", format!("object of type '{}' has no len()", v.type_name())),
            }
        }
        _ => match py.special(v, "__len__")? {
            Some(f) => py.call(&f, &[], &[])?.as_int().unwrap_or(0).max(0) as usize,
            None => return py.error("TypeError", format!("object of type '{}' has no len()", v.type_name())),
        },
    })
}

fn with_keys(py: &mut Interp, items: Vec<Value>, key: Option<&Value>) -> Res<Vec<(Value, Value)>> {
    let key = key.filter(|k| !matches!(k, Value::None));
    items
        .into_iter()
        .map(|v| {
            let k = match key {
                Some(f) => py.call(f, std::slice::from_ref(&v), &[])?,
                None => v.clone(),
            };
            Ok((k, v))
        })
        .collect()
}

/// Sorts and keeps the order of equal ones.
fn sort(py: &mut Interp, items: Vec<Value>, kwargs: Kwargs<'_>) -> Res<Vec<Value>> {
    let reverse = match keyword(kwargs, "reverse") {
        Some(v) => py.truth(&v.clone())?,
        None => false,
    };
    let mut keyed = with_keys(py, items, keyword(kwargs, "key"))?;
    let mut failed = None;
    keyed.sort_by(|a, b| {
        let (a, b) = if reverse { (b, a) } else { (a, b) };
        match py.order(&a.0, &b.0) {
            Ok(o) => o.unwrap_or(std::cmp::Ordering::Equal),
            Err(e) => {
                failed.get_or_insert(e);
                std::cmp::Ordering::Equal
            }
        }
    });
    match failed {
        Some(e) => Err(e),
        None => Ok(keyed.into_iter().map(|k| k.1).collect()),
    }
}

fn update(py: &mut Interp, d: &Value, args: &[Value], kwargs: Kwargs<'_>) -> Res<()> {
    match args.first() {
        Some(Value::Dict(more)) => {
            let more = more.borrow().clone();
            for (k, v) in more.iter() {
                py.set_item(d, k, v.clone())?;
            }
        }
        Some(pairs) => {
            for pair in py.iterate(pairs)? {
                if let [k, v] = py.iterate(&pair)?.as_slice() {
                    py.set_item(d, k, v.clone())?;
                }
            }
        }
        None => {}
    }
    for (k, v) in kwargs {
        py.set_item(d, &Value::Str(k.clone()), v.clone())?;
    }
    Ok(())
}

/// A method of a built-in kind of value, with the value as its first argument.
pub(crate) fn method(py: &mut Interp, object: &Value, name: &Text) -> Res<Option<Value>> {
    if &**name == "__class__" {
        return type_of(py, object).map(Some);
    }
    let known = match object {
        Value::Str(_) => STR.contains(&&**name),
        Value::List(_) => LIST.contains(&&**name),
        Value::Tuple(_) => matches!(&**name, "index" | "count"),
        Value::Dict(_) => DICT.contains(&&**name),
        Value::Set(_) => SET.contains(&&**name),
        Value::Float(_) => &**name == "is_integer",
        Value::Bytes(_) => &**name == "decode",
        _ => false,
    };
    if !known {
        return Ok(None);
    }
    let (object, name) = (object.clone(), name.clone());
    Ok(Some(Value::native(&name.clone(), move |py, args, kwargs| match &object {
        Value::Str(s) => str_method(py, s, &name, args, kwargs),
        Value::List(l) => list_method(py, l, &name, args, kwargs),
        Value::Dict(d) => dict_method(py, &object, d, &name, args, kwargs),
        Value::Set(d) => set_method(py, d, &name, args),
        Value::Tuple(t) => list_method(py, &RefCell::new(t.to_vec()), &name, args, kwargs),
        Value::Float(f) => Ok(Value::Bool(f.fract() == 0.0)),
        Value::Bytes(b) => Ok(Value::str(&String::from_utf8_lossy(b))),
        _ => Ok(Value::None),
    })))
}

const LIST: &[&str] =
    &["append", "extend", "insert", "pop", "remove", "clear", "index", "count", "sort", "reverse", "copy"];

fn list_method(py: &mut Interp, l: &RefCell<Vec<Value>>, name: &str, args: &[Value], kwargs: Kwargs<'_>) -> Res<Value> {
    let find = |py: &mut Interp, v: &Value| -> Res<Option<usize>> {
        let items = l.borrow().clone();
        for (i, item) in items.iter().enumerate() {
            if py.equal(item, v)? {
                return Ok(Some(i));
            }
        }
        Ok(None)
    };
    match name {
        "append" => l.borrow_mut().push(first(py, args)?.clone()),
        "extend" => {
            let more = py.iterate(first(py, args)?)?;
            l.borrow_mut().extend(more);
        }
        "insert" => {
            let len = l.borrow().len() as i64;
            let at = first(py, args)?.as_int().unwrap_or(0);
            let at = (if at < 0 { at + len } else { at }).clamp(0, len) as usize;
            l.borrow_mut().insert(at, args.get(1).cloned().unwrap_or(Value::None));
        }
        "pop" => {
            let at = args.first().and_then(Value::as_int).unwrap_or(-1);
            let at = crate::interp::index(at, l.borrow().len());
            return match at {
                Some(i) => Ok(l.borrow_mut().remove(i)),
                None => py.error("IndexError", "pop index out of range"),
            };
        }
        "remove" => match find(py, first(py, args)?)? {
            Some(i) => {
                l.borrow_mut().remove(i);
            }
            None => return py.error("ValueError", "list.remove(x): x not in list"),
        },
        "clear" => l.borrow_mut().clear(),
        "index" => {
            return match find(py, first(py, args)?)? {
                Some(i) => Ok(Value::Int(i as i64)),
                None => py.error("ValueError", "value is not in the list"),
            };
        }
        "count" => {
            let v = first(py, args)?;
            return Ok(Value::Int(l.borrow().iter().filter(|i| i.equals(v)).count() as i64));
        }
        "sort" => {
            let items = std::mem::take(&mut *l.borrow_mut());
            let sorted = sort(py, items, kwargs)?;
            *l.borrow_mut() = sorted;
        }
        "reverse" => l.borrow_mut().reverse(),
        _ => return Ok(Value::list(l.borrow().clone())),
    }
    Ok(Value::None)
}

const DICT: &[&str] = &["get", "items", "keys", "values", "pop", "setdefault", "update", "copy", "clear"];

fn dict_method(
    py: &mut Interp,
    object: &Value,
    d: &RefCell<Dict>,
    name: &str,
    args: &[Value],
    kwargs: Kwargs<'_>,
) -> Res<Value> {
    let other = || args.get(1).cloned().unwrap_or(Value::None);
    Ok(match name {
        "get" => first(py, args)?.key().and_then(|k| d.borrow().get(&k).cloned()).unwrap_or_else(other),
        "items" => Value::list(d.borrow().iter().map(|(k, v)| Value::tuple(vec![k.clone(), v.clone()])).collect()),
        "keys" => Value::list(d.borrow().iter().map(|e| e.0.clone()).collect()),
        "values" => Value::list(d.borrow().iter().map(|e| e.1.clone()).collect()),
        "pop" => match (first(py, args)?.key().and_then(|k| d.borrow_mut().remove(&k)), args.get(1)) {
            (Some(v), _) => v,
            (None, Some(v)) => v.clone(),
            (None, None) => return py.error("KeyError", first(py, args)?.repr()),
        },
        "setdefault" => {
            let k = first(py, args)?;
            let found = k.key().and_then(|k| d.borrow().get(&k).cloned());
            match found {
                Some(v) => v,
                None => {
                    py.set_item(object, k, other())?;
                    other()
                }
            }
        }
        "update" => {
            update(py, object, args, kwargs)?;
            Value::None
        }
        "copy" => Value::Dict(Rc::new(RefCell::new(d.borrow().clone()))),
        _ => {
            *d.borrow_mut() = Dict::default();
            Value::None
        }
    })
}

const SET: &[&str] = &[
    "add",
    "discard",
    "remove",
    "update",
    "copy",
    "clear",
    "union",
    "intersection",
    "difference",
    "issubset",
    "issuperset",
    "pop",
];

fn set_method(py: &mut Interp, d: &Rc<RefCell<Dict>>, name: &str, args: &[Value]) -> Res<Value> {
    let others = |py: &mut Interp| -> Res<Vec<Value>> {
        let mut all = Vec::new();
        for a in args {
            all.extend(py.iterate(a)?);
        }
        Ok(all)
    };
    match name {
        "add" | "discard" | "remove" => {
            let v = first(py, args)?;
            let Some(key) = v.key() else {
                return py.error("TypeError", format!("unhashable type: '{}'", v.type_name()));
            };
            if name == "add" {
                d.borrow_mut().insert(key, v.clone(), Value::None);
            } else if d.borrow_mut().remove(&key).is_none() && name == "remove" {
                return py.error("KeyError", v.repr());
            }
        }
        "update" => {
            for v in others(py)? {
                if let Some(k) = v.key() {
                    d.borrow_mut().insert(k, v, Value::None);
                }
            }
        }
        "clear" => *d.borrow_mut() = Dict::default(),
        "copy" => return Ok(Value::Set(Rc::new(RefCell::new(d.borrow().clone())))),
        "pop" => {
            let last = d.borrow().iter().last().map(|e| e.0.clone());
            return match last {
                Some(v) => {
                    if let Some(k) = v.key() {
                        d.borrow_mut().remove(&k);
                    }
                    Ok(v)
                }
                None => py.error("KeyError", "pop from an empty set"),
            };
        }
        _ => {
            let more = others(py)?;
            let more = py.set_from(more)?;
            let this = Value::Set(d.clone());
            use crate::ast::{BinOp, CmpOp};
            return match name {
                "union" => py.binary(&this, BinOp::BitOr, &more),
                "intersection" => py.binary(&this, BinOp::BitAnd, &more),
                "difference" => py.binary(&this, BinOp::Sub, &more),
                "issubset" => py.compare(&this, CmpOp::LtE, &more).map(Value::Bool),
                _ => py.compare(&this, CmpOp::GtE, &more).map(Value::Bool),
            };
        }
    }
    Ok(Value::None)
}

const STR: &[&str] = &[
    "format",
    "join",
    "split",
    "rsplit",
    "splitlines",
    "replace",
    "startswith",
    "endswith",
    "strip",
    "lstrip",
    "rstrip",
    "lower",
    "upper",
    "title",
    "capitalize",
    "find",
    "rfind",
    "index",
    "count",
    "partition",
    "rpartition",
    "isdigit",
    "isalpha",
    "isalnum",
    "isspace",
    "isupper",
    "islower",
    "isidentifier",
    "zfill",
    "ljust",
    "rjust",
    "center",
    "removeprefix",
    "removesuffix",
    "encode",
    "casefold",
    "translate",
    "expandtabs",
];

fn str_method(py: &mut Interp, s: &Text, name: &str, args: &[Value], kwargs: Kwargs<'_>) -> Res<Value> {
    let strings = |items: Vec<&str>| Value::list(items.into_iter().map(Value::str).collect());
    // Where bytes are in characters.
    let place = |at: Option<usize>| Value::Int(at.map_or(-1, |i| s.get(..i).map_or(0, |t| t.chars().count()) as i64));
    Ok(match name {
        "format" => return format(py, s, args, kwargs),
        "join" => {
            let mut parts: Vec<Text> = Vec::new();
            for v in py.iterate(first(py, args)?)? {
                parts.push(text(py, Some(&v))?);
            }
            Value::str(&parts.join(s))
        }
        "split" | "rsplit" => {
            let most = keyword(kwargs, "maxsplit").or(args.get(1)).and_then(Value::as_int).filter(|n| *n >= 0);
            let sep = keyword(kwargs, "sep").or(args.first()).filter(|v| !matches!(v, Value::None));
            match (sep, most) {
                (None, None) => strings(s.split_whitespace().collect()),
                (None, Some(n)) => {
                    let (mut out, mut rest) = (Vec::new(), s.trim_start());
                    while out.len() < n as usize && !rest.is_empty() {
                        let (a, b) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
                        out.push(a);
                        rest = b.trim_start();
                    }
                    if !rest.is_empty() {
                        out.push(rest);
                    }
                    strings(out)
                }
                (sep, most) => {
                    let sep = text(py, sep)?;
                    if sep.is_empty() {
                        return py.error("ValueError", "empty separator");
                    }
                    match most {
                        None => strings(s.split(&*sep).collect()),
                        Some(n) if name == "split" => strings(s.splitn(n as usize + 1, &*sep).collect()),
                        Some(n) => {
                            let mut parts: Vec<&str> = s.rsplitn(n as usize + 1, &*sep).collect();
                            parts.reverse();
                            strings(parts)
                        }
                    }
                }
            }
        }
        "splitlines" => strings(s.lines().collect()),
        "replace" => {
            let (from, to) = (text(py, args.first())?, text(py, args.get(1))?);
            match args.get(2).and_then(Value::as_int).filter(|n| *n >= 0) {
                Some(n) => Value::str(&s.replacen(&*from, &to, n as usize)),
                None => Value::str(&s.replace(&*from, &to)),
            }
        }
        "startswith" | "endswith" => {
            let any = match first(py, args)? {
                Value::Tuple(t) => t.to_vec(),
                v => vec![v.clone()],
            };
            let test = |p: &str| if name == "startswith" { s.starts_with(p) } else { s.ends_with(p) };
            Value::Bool(any.iter().filter_map(Value::as_str).any(test))
        }
        "strip" | "lstrip" | "rstrip" => {
            let chars: Vec<char> = match args.first() {
                Some(Value::Str(c)) => c.chars().collect(),
                _ => Vec::new(),
            };
            let out = |c: char| if chars.is_empty() { c.is_whitespace() } else { chars.contains(&c) };
            Value::str(match name {
                "strip" => s.trim_matches(out),
                "lstrip" => s.trim_start_matches(out),
                _ => s.trim_end_matches(out),
            })
        }
        "lower" | "casefold" => Value::str(&s.to_lowercase()),
        "upper" => Value::str(&s.to_uppercase()),
        "title" | "capitalize" => {
            let mut start = true;
            let mut out = String::with_capacity(s.len());
            for c in s.chars() {
                if start && c.is_alphabetic() {
                    out.extend(c.to_uppercase());
                } else {
                    out.extend(c.to_lowercase());
                }
                start = name == "title" && !c.is_alphabetic();
            }
            Value::str(&out)
        }
        "find" => place(s.find(&*text(py, args.first())?)),
        "rfind" => place(s.rfind(&*text(py, args.first())?)),
        "index" => match s.find(&*text(py, args.first())?) {
            Some(i) => place(Some(i)),
            None => return py.error("ValueError", "substring not found"),
        },
        "count" => Value::Int(s.matches(&*text(py, args.first())?).count() as i64),
        "partition" | "rpartition" => {
            let sep = text(py, args.first())?;
            let found = if name == "partition" { s.split_once(&*sep) } else { s.rsplit_once(&*sep) };
            let parts = match found {
                Some((a, b)) => [a, &*sep, b],
                None if name == "partition" => [&**s, "", ""],
                None => ["", "", &**s],
            };
            Value::tuple(parts.into_iter().map(Value::str).collect())
        }
        "isdigit" => Value::Bool(!s.is_empty() && s.chars().all(|c| c.is_ascii_digit())),
        "isalpha" => Value::Bool(!s.is_empty() && s.chars().all(char::is_alphabetic)),
        "isalnum" => Value::Bool(!s.is_empty() && s.chars().all(char::is_alphanumeric)),
        "isspace" => Value::Bool(!s.is_empty() && s.chars().all(char::is_whitespace)),
        "isupper" => Value::Bool(s.chars().any(char::is_uppercase) && !s.chars().any(char::is_lowercase)),
        "islower" => Value::Bool(s.chars().any(char::is_lowercase) && !s.chars().any(char::is_uppercase)),
        "isidentifier" => {
            let first = s.chars().next().is_some_and(|c| c == '_' || c.is_alphabetic());
            Value::Bool(first && s.chars().all(|c| c == '_' || c.is_alphanumeric()))
        }
        "zfill" | "ljust" | "rjust" | "center" => {
            let width = first(py, args)?.as_int().unwrap_or(0);
            let fill = args.get(1).and_then(Value::as_str).and_then(|c| c.chars().next());
            let align = match name {
                "ljust" => '<',
                "center" => '^',
                _ => '>',
            };
            let width = usize::try_from(width).unwrap_or(0).min(1 << 16);
            if name == "zfill" {
                let (sign, digits) = if s.starts_with(['-', '+']) { s.split_at(1) } else { ("", &**s) };
                Value::str(&format!("{sign}{}", pad(digits, width.saturating_sub(sign.len()), '>', '0')))
            } else {
                Value::str(&pad(s, width, align, fill.unwrap_or(' ')))
            }
        }
        "removeprefix" => Value::str(s.strip_prefix(&*text(py, args.first())?).unwrap_or(s)),
        "removesuffix" => Value::str(s.strip_suffix(&*text(py, args.first())?).unwrap_or(s)),
        "encode" => Value::Bytes(s.as_bytes().into()),
        "expandtabs" => Value::str(&s.replace('\t', "        ")),
        _ => {
            // `translate`: characters' numbers to what they become.
            let table = first(py, args)?.clone();
            let mut out = String::new();
            for c in s.chars() {
                let found = match &table {
                    Value::Dict(d) => d.borrow().get(&Key::Int(i64::from(u32::from(c)))).cloned(),
                    _ => None,
                };
                match found {
                    Some(Value::None) => {}
                    Some(Value::Str(t)) => out.push_str(&t),
                    Some(v) => out.extend(v.as_int().and_then(|v| char::from_u32(v as u32))),
                    None => out.push(c),
                }
            }
            Value::str(&out)
        }
    })
}

fn pad(s: &str, width: usize, align: char, fill: char) -> String {
    let room = width.saturating_sub(s.chars().count());
    let left = match align {
        '<' => 0,
        '^' => room / 2,
        _ => room,
    };
    let fill = |n: usize| std::iter::repeat_n(fill, n).collect::<String>();
    format!("{}{s}{}", fill(left), fill(room - left))
}

/// Writes a value as a format says: `[[fill]align][sign][#][0][width][,][.precision][kind]`.
pub(crate) fn format_value(py: &mut Interp, v: &Value, spec: &str) -> Res<String> {
    if spec.is_empty() {
        return Ok(to_str(py, v)?.to_string());
    }
    let chars: Vec<char> = spec.chars().collect();
    let at = |i: usize| chars.get(i).copied().unwrap_or('\0');
    let is_align = |c: char| matches!(c, '<' | '>' | '^' | '=');
    let (mut i, mut fill, mut align) = (0, ' ', None);
    if is_align(at(1)) {
        (fill, align, i) = (at(0), Some(at(1)), 2);
    } else if is_align(at(0)) {
        (align, i) = (Some(at(0)), 1);
    }
    let sign = matches!(at(i), '+' | '-' | ' ').then(|| at(i));
    i += usize::from(sign.is_some());
    let alternate = at(i) == '#';
    i += usize::from(alternate);
    if at(i) == '0' && align.is_none() {
        (fill, align) = ('0', Some('='));
        i += 1;
    }
    let number = |i: &mut usize| {
        let start = *i;
        while at(*i).is_ascii_digit() {
            *i += 1;
        }
        chars
            .get(start..*i)
            .map(|d| d.iter().collect::<String>())
            .and_then(|d| d.parse::<usize>().ok())
            .map(|n| n.min(1 << 12))
    };
    let width = number(&mut i).unwrap_or(0);
    let group = matches!(at(i), ',' | '_').then(|| at(i));
    i += usize::from(group.is_some());
    let mut precision = None;
    if at(i) == '.' {
        i += 1;
        precision = number(&mut i);
    }
    let kind = at(i);
    let numeric = !matches!(v, Value::Str(_)) && v.as_float().is_some();
    if !numeric || kind == 's' {
        let mut s = to_str(py, v)?.to_string();
        if let Some(p) = precision {
            s = s.chars().take(p).collect();
        }
        return Ok(pad(&s, width, align.unwrap_or('<'), fill));
    }
    let value = v.as_float().unwrap_or(0.0);
    let whole = v.as_int();
    let mut digits = match (kind, whole) {
        ('d' | 'n' | '\0', Some(n)) => n.unsigned_abs().to_string(),
        ('x', Some(n)) => format!("{}{:x}", if alternate { "0x" } else { "" }, n.unsigned_abs()),
        ('X', Some(n)) => format!("{:X}", n.unsigned_abs()),
        ('o', Some(n)) => format!("{:o}", n.unsigned_abs()),
        ('b', Some(n)) => format!("{:b}", n.unsigned_abs()),
        ('c', Some(n)) => char::from_u32(n as u32).map(String::from).unwrap_or_default(),
        ('f' | 'F', _) => format!("{:.*}", precision.unwrap_or(6), value.abs()),
        ('%', _) => format!("{:.*}%", precision.unwrap_or(6), value.abs() * 100.0),
        ('e' | 'E', _) => scientific(value.abs(), precision.unwrap_or(6)),
        ('g' | 'G' | '\0', _) => match precision {
            None if kind == '\0' => float_repr(value.abs()),
            p => general(value.abs(), p.unwrap_or(6).max(1)),
        },
        _ => {
            return py
                .error("ValueError", format!("Unknown format code '{kind}' for object of type '{}'", v.type_name()));
        }
    };
    if let Some(g) = group {
        let (int, rest) = digits.split_at(digits.find(|c: char| !c.is_ascii_digit()).unwrap_or(digits.len()));
        let mut out = String::new();
        for (n, c) in int.chars().enumerate() {
            if n > 0 && (int.len() - n) % 3 == 0 {
                out.push(g);
            }
            out.push(c);
        }
        digits = out + rest;
    }
    let negative = whole.map_or(value.is_sign_negative(), |n| n < 0);
    let sign = if negative {
        "-"
    } else {
        match sign {
            Some('+') => "+",
            Some(' ') => " ",
            _ => "",
        }
    };
    Ok(match align {
        Some('=') => format!("{sign}{}", pad(&digits, width.saturating_sub(sign.len()), '>', fill)),
        a => pad(&format!("{sign}{digits}"), width, a.unwrap_or('>'), fill),
    })
}

fn scientific(v: f64, precision: usize) -> String {
    let text = format!("{v:.precision$e}");
    let (digits, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let e: i32 = exponent.parse().unwrap_or(0);
    format!("{digits}e{}{:02}", if e < 0 { '-' } else { '+' }, e.abs())
}

/// `%g`.
fn general(v: f64, precision: usize) -> String {
    let e = if v == 0.0 {
        0
    } else {
        scientific(v, precision - 1).split_once('e').and_then(|s| s.1.parse().ok()).unwrap_or(0)
    };
    let cut = |s: String| if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_owned() } else { s };
    if e < -4 || e >= precision as i32 {
        let s = scientific(v, precision - 1);
        let (digits, exponent) = s.split_once('e').unwrap_or((&s, "+00"));
        return format!("{}e{exponent}", cut(digits.to_owned()));
    }
    cut(format!("{v:.*}", (precision as i32 - 1 - e).max(0) as usize))
}

/// `str.format`.
fn format(py: &mut Interp, s: &str, args: &[Value], kwargs: Kwargs<'_>) -> Res<Value> {
    let mut out = String::with_capacity(s.len() + 16);
    let (mut rest, mut next) = (s, 0usize);
    while let Some(at) = rest.find(['{', '}']) {
        let (before, from) = rest.split_at(at);
        out.push_str(before);
        if from.starts_with("{{") || from.starts_with("}}") {
            out.push_str(from.get(..1).unwrap_or_default());
            rest = from.get(2..).unwrap_or_default();
            continue;
        }
        let Some((field, after)) = from.get(1..).and_then(|f| f.split_once('}')).filter(|_| from.starts_with('{'))
        else {
            return py.error("ValueError", "Single brace encountered in format string");
        };
        rest = after;
        let (field, spec) = field.split_once(':').unwrap_or((field, ""));
        let (field, conversion) = field.split_once('!').unwrap_or((field, ""));
        let end = field.find(['.', '[']).unwrap_or(field.len());
        let (name, mut path) = field.split_at(end);
        let found = if name.is_empty() {
            next += 1;
            args.get(next - 1)
        } else if let Ok(i) = name.parse::<usize>() {
            args.get(i)
        } else {
            keyword(kwargs, name)
        };
        let Some(mut v) = found.cloned() else { return py.error("IndexError", "Replacement index out of range") };
        while !path.is_empty() {
            let inner = path.get(1..).unwrap_or_default();
            if path.starts_with('[') {
                let (key, more) = inner.split_once(']').unwrap_or((inner, ""));
                let key = key.parse().map_or_else(|_| Value::str(key), Value::Int);
                v = py.item(&v, &key)?;
                path = more;
            } else {
                let (n, more) = inner.split_at(inner.find(['.', '[']).unwrap_or(inner.len()));
                v = py.attribute(&v, &n.into())?;
                path = more;
            }
        }
        if conversion == "r" {
            v = Value::str(&v.repr());
        }
        out.push_str(&format_value(py, &v, spec)?);
    }
    out.push_str(rest);
    Ok(Value::str(&out))
}

/// `"..." % values`.
pub(crate) fn percent_format(py: &mut Interp, s: &str, values: &Value) -> Res<Value> {
    let mut left = match values {
        Value::Tuple(t) => t.to_vec(),
        v => vec![v.clone()],
    }
    .into_iter();
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let mut spec = String::new();
        let mut name = None;
        if chars.peek() == Some(&'(') {
            chars.next();
            name = Some(chars.by_ref().take_while(|c| *c != ')').collect::<String>());
        }
        while let Some(c) = chars.peek().copied().filter(|c| "-+ #0123456789.".contains(*c)) {
            spec.push(if c == '-' { '<' } else { c });
            chars.next();
        }
        let Some(kind) = chars.next() else { return py.error("ValueError", "incomplete format") };
        if kind == '%' {
            out.push('%');
            continue;
        }
        let v = match name {
            Some(n) => Some(py.item(values, &Value::str(&n))?),
            None => left.next(),
        };
        let Some(mut v) = v else { return py.error("TypeError", "not enough arguments for format string") };
        let kind = match kind {
            'r' => {
                v = Value::str(&v.repr());
                's'
            }
            'i' | 'u' => 'd',
            k => k,
        };
        if kind == 'd'
            && let Value::Float(f) = v
        {
            v = Value::Int(f as i64);
        }
        if kind == 's' {
            v = Value::Str(to_str(py, &v)?);
            // To the right unless told otherwise.
            if !spec.is_empty() && !spec.starts_with(['<', '.']) {
                spec.insert(0, '>');
            }
        }
        spec.push(kind);
        out.push_str(&format_value(py, &v, &spec)?);
    }
    Ok(Value::str(&out))
}

/// Reads a script's function for what it takes: the names of its parameters.
#[must_use]
pub fn parameter_names(f: &Func) -> Vec<Text> {
    match &f.body {
        crate::value::Body::Def(d) => d.params.positional.iter().map(|p| p.name.clone()).collect(),
        crate::value::Body::Lambda(p, _) => p.positional.iter().map(|p| p.name.clone()).collect(),
    }
}
