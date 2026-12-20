// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Runs programs.
//!
//! What it does differently from CPython: generator expressions are worked out at once; a `yield`
//! has to be a statement's whole value; a local variable read before it is set is looked for further
//! out; whole numbers have 64 bits. None of the interface's scripts depends on these.

use crate::ast::{
    BinOp, Case, Class as ClassDef, CmpOp, CompKind, Comprehension, Const, Expr, ExprKind, Handler, Params, Pattern,
    Stmt, StmtKind, Text, UnaryOp,
};
use crate::builtins;
use crate::value::{Body, Class, Dict, Func, Instance, Key, Kwargs, Module, Object, Scope, Value};
use rustc_hash::FxHashMap;
use std::cell::RefCell;
use std::rc::{Rc, Weak};

mod generator;

use generator::{Generator, Values};

/// An exception on its way out.
pub struct PyError {
    pub value: Value,
    /// Where it passed, the innermost first: function, module and line.
    pub trace: Vec<(Text, Text, u32)>,
}

impl PyError {
    /// `ValueError` and so on.
    #[must_use]
    pub fn kind(&self) -> Text {
        self.value.type_name()
    }

    #[must_use]
    pub fn message(&self) -> Text {
        self.value.display()
    }

    pub(crate) fn is(&self, name: &str) -> bool {
        matches!(&self.value, Value::Instance(i) if i.class.derives_from(name))
    }
}

impl std::fmt::Display for PyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.kind(), self.message())?;
        for (function, module, line) in &self.trace {
            write!(f, "\n  in {function}, {module} line {line}")?;
        }
        Ok(())
    }
}

impl std::fmt::Debug for PyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}

pub type Res<T> = Result<T, Box<PyError>>;

/// A module's source, and whether it is a package.
pub struct Source {
    pub text: String,
    pub is_package: bool,
}

/// Finds a module by its full name.
pub type Loader = dyn Fn(&str) -> Option<Source>;

pub struct Interp {
    pub modules: FxHashMap<String, Value>,
    loader: Box<Loader>,
    pub builtins: Rc<Module>,
    /// What scripts print, when it is to be kept; else it goes to the log.
    pub printed: Option<Vec<String>>,
    depth: u32,
}

/// What a statement leads to.
enum Flow {
    Next,
    Break,
    Continue,
    Return(Value),
}

/// Where code runs.
struct Frame {
    globals: Rc<Module>,
    /// None at the top of a module.
    scope: Option<Rc<Scope>>,
    /// The body of a class sets the class's attributes.
    class: Option<Rc<Class>>,
    name: Text,
    line: u32,
    /// For `super()` without arguments.
    owner: Option<(Rc<Class>, Value)>,
}

const MOST_DEPTH: u32 = 300;

impl Interp {
    #[must_use]
    pub fn new(loader: Box<Loader>) -> Interp {
        let mut py = Interp {
            modules: FxHashMap::default(),
            loader,
            builtins: Module::new("builtins", false),
            printed: None,
            depth: 0,
        };
        builtins::install(&mut py);
        py
    }

    /// Adds a module the program provides.
    pub fn add_module(&mut self, module: &Rc<Module>) {
        self.modules.insert(module.name.to_string(), Value::Module(module.clone()));
    }

    /// Makes an exception of a built-in kind.
    pub fn exception(&self, kind: &str, message: impl Into<String>) -> Box<PyError> {
        let message: String = message.into();
        let class = match self.builtins.vars.borrow().get(kind) {
            Some(Value::Class(c)) => c.clone(),
            _ => Rc::new(Class {
                name: kind.into(),
                module: "builtins".into(),
                bases: Vec::new(),
                order: Vec::new(),
                attributes: RefCell::default(),
                names: RefCell::default(),
                made_from: RefCell::default(),
            }),
        };
        let mut attributes = FxHashMap::default();
        attributes.insert("args".into(), Value::tuple(vec![Value::str(&message)]));
        let value = Value::Instance(Rc::new(Instance { class, attributes: RefCell::new(attributes) }));
        Box::new(PyError { value, trace: Vec::new() })
    }

    pub fn error<T>(&self, kind: &str, message: impl Into<String>) -> Res<T> {
        Err(self.exception(kind, message))
    }

    // Modules.

    /// Runs a program as a module.
    pub fn run(&mut self, name: &str, source: &str, is_package: bool) -> Res<Rc<Module>> {
        let body = match crate::parse(source) {
            Ok(body) => body,
            Err(e) => return self.error("SyntaxError", format!("{name}, {e}")),
        };
        let module = Module::new(name, is_package);
        module.set("__name__", Value::str(name));
        module.set("__file__", Value::str(name));
        self.modules.insert(name.to_owned(), Value::Module(module.clone()));
        let mut frame =
            Frame { globals: module.clone(), scope: None, class: None, name: "<module>".into(), line: 0, owner: None };
        match self.exec_block(&mut frame, &body) {
            Ok(_) => Ok(module),
            Err(mut e) => {
                e.trace.push((frame.name.clone(), name.into(), frame.line));
                self.modules.remove(name);
                Err(e)
            }
        }
    }

    /// `import name`: the module itself, not the first package of its name.
    pub fn import(&mut self, name: &str) -> Res<Value> {
        if let Some(m) = self.modules.get(name) {
            return Ok(m.clone());
        }
        if let Some((parent, last)) = name.rsplit_once('.') {
            let parent = self.import(parent)?;
            // Modules of the program have their inner modules as attributes.
            if let Some(m) = self.modules.get(name) {
                return Ok(m.clone());
            }
            if let Value::Module(p) = &parent
                && let Some(v) = p.vars.borrow().get(last).filter(|v| matches!(v, Value::Module(_)))
            {
                return Ok(v.clone());
            }
        }
        let Some(source) = (self.loader)(name) else {
            return self.error("ModuleNotFoundError", format!("No module named '{name}'"));
        };
        let module = self.run(name, &source.text, source.is_package)?;
        if let Some((parent, last)) = name.rsplit_once('.')
            && let Some(Value::Module(p)) = self.modules.get(parent)
        {
            p.set(last, Value::Module(module.clone()));
        }
        Ok(Value::Module(module))
    }

    fn import_from(
        &mut self,
        frame: &mut Frame,
        module: Option<&Text>,
        names: &[(Text, Option<Text>)],
        level: u32,
    ) -> Res<()> {
        let mut full = String::new();
        if level > 0 {
            let mut package: Vec<&str> = frame.globals.name.split('.').collect();
            let up = level as usize - usize::from(frame.globals.is_package);
            package.truncate(package.len().saturating_sub(up));
            full = package.join(".");
        }
        if let Some(m) = module {
            if !full.is_empty() {
                full.push('.');
            }
            full.push_str(m);
        }
        let source = self.import(&full)?;
        for (name, other) in names {
            if &**name == "*" {
                let Value::Module(m) = &source else { continue };
                let all: Vec<_> = m
                    .vars
                    .borrow()
                    .iter()
                    .filter(|v| !v.0.starts_with('_'))
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect();
                for (k, v) in all {
                    self.store(frame, &k, v);
                }
                continue;
            }
            let value = match self.find_attribute(&source, name)? {
                Some(v) => v,
                None => match self.import(&format!("{full}.{name}")) {
                    Ok(v) => v,
                    Err(e) if e.is("ModuleNotFoundError") => {
                        return self.error("ImportError", format!("cannot import name '{name}' from '{full}'"));
                    }
                    Err(e) => return Err(e),
                },
            };
            self.store(frame, other.as_ref().unwrap_or(name), value);
        }
        Ok(())
    }

    // Names.

    fn store(&mut self, frame: &Frame, name: &Text, value: Value) {
        if let Some(c) = &frame.class {
            c.set(name, value);
            return;
        }
        let Some(scope) = &frame.scope else {
            frame.globals.vars.borrow_mut().insert(name.clone(), value);
            return;
        };
        let elsewhere = scope.elsewhere.borrow().iter().find(|e| e.0 == *name).map(|e| e.1);
        match elsewhere {
            Some(true) => {
                frame.globals.vars.borrow_mut().insert(name.clone(), value);
            }
            Some(false) => {
                let mut around = scope.parent.clone();
                while let Some(s) = around {
                    if s.get(name).is_some() {
                        return s.set(name, value);
                    }
                    around = s.parent.clone();
                }
            }
            None => scope.set(name, value),
        }
    }

    fn load(&mut self, frame: &Frame, name: &Text) -> Res<Value> {
        if let Some(v) = frame.class.as_ref().and_then(|c| c.attributes.borrow().get(name).cloned()) {
            return Ok(v);
        }
        let mut scope = frame.scope.as_ref();
        while let Some(s) = scope {
            if let Some(v) = s.get(name) {
                return Ok(v);
            }
            scope = s.parent.as_ref();
        }
        if let Some(v) = frame.globals.vars.borrow().get(name) {
            return Ok(v.clone());
        }
        if let Some(v) = self.builtins.vars.borrow().get(name) {
            return Ok(v.clone());
        }
        // `super()` needs to know where it is.
        match &**name {
            "super" => {
                let owner = frame.owner.clone();
                Ok(Value::native("super", move |py, args, _| match (args, &owner) {
                    ([Value::Class(c), v, ..], _) => Ok(Value::Super(Rc::new((c.clone(), v.clone())))),
                    (_, Some((c, v))) => Ok(Value::Super(Rc::new((c.clone(), v.clone())))),
                    _ => py.error("RuntimeError", "super(): no arguments"),
                }))
            }
            "globals" => {
                let g = frame.globals.clone();
                Ok(Value::native("globals", move |_, _, _| {
                    let mut d = Dict::default();
                    for (k, v) in g.vars.borrow().iter() {
                        d.insert(Key::Str(k.clone()), Value::Str(k.clone()), v.clone());
                    }
                    Ok(Value::Dict(Rc::new(RefCell::new(d))))
                }))
            }
            "locals" => {
                let scope = frame.scope.clone();
                Ok(Value::native("locals", move |_, _, _| {
                    let mut d = Dict::default();
                    for (k, v) in scope.iter().flat_map(|s| s.vars.borrow().clone()) {
                        d.insert(Key::Str(k.clone()), Value::Str(k), v);
                    }
                    Ok(Value::Dict(Rc::new(RefCell::new(d))))
                }))
            }
            _ => self.error("NameError", format!("name '{name}' is not defined")),
        }
    }

    // Attributes.

    /// What an attribute found in a class is for one of its objects.
    fn bind(&mut self, found: Value, object: &Value, class: &Rc<Class>) -> Res<Value> {
        Ok(match found {
            Value::Function(_) => Value::Bound(Rc::new((object.clone(), found))),
            Value::Native(ref n) if n.method => Value::Bound(Rc::new((object.clone(), found.clone()))),
            Value::StaticMethod(f) => (*f).clone(),
            Value::ClassMethod(f) => Value::Bound(Rc::new((Value::Class(class.clone()), (*f).clone()))),
            Value::Property(f) => self.call(&f, std::slice::from_ref(object), &[])?,
            v => v,
        })
    }

    fn bind_class(found: Value, class: &Rc<Class>) -> Value {
        match found {
            Value::StaticMethod(f) => (*f).clone(),
            Value::ClassMethod(f) => Value::Bound(Rc::new((Value::Class(class.clone()), (*f).clone()))),
            v => v,
        }
    }

    /// An attribute of a class as an object of it has it: functions know the object.
    pub fn class_attribute(&mut self, object: &Value, class: &Rc<Class>, name: &str) -> Res<Option<Value>> {
        class.find(name).map(|v| self.bind(v, object, class)).transpose()
    }

    /// An attribute, or none.
    pub fn find_attribute(&mut self, object: &Value, name: &Text) -> Res<Option<Value>> {
        match object {
            Value::Object(o) => {
                let o = o.clone();
                o.get(self, name)
            }
            Value::Module(m) => {
                if let Some(v) = m.vars.borrow().get(name) {
                    return Ok(Some(v.clone()));
                }
                let missing = m.missing.borrow().clone();
                match missing {
                    Some(f) => f(self, name),
                    None => Ok(None),
                }
            }
            Value::Instance(i) => {
                if let Some(v) = i.attributes.borrow().get(name) {
                    return Ok(Some(v.clone()));
                }
                if &**name == "__class__" {
                    return Ok(Some(Value::Class(i.class.clone())));
                }
                match i.class.find(name) {
                    Some(v) => self.bind(v, object, &i.class).map(Some),
                    None => Ok(None),
                }
            }
            Value::Class(c) => Ok(match c.find(name) {
                Some(v) => Some(Self::bind_class(v, c)),
                None => match &**name {
                    "__name__" | "__qualname__" => Some(Value::Str(c.name.clone())),
                    "__module__" => Some(Value::Str(c.module.clone())),
                    "__bases__" => Some(Value::tuple(c.bases.iter().cloned().map(Value::Class).collect())),
                    "__mro__" => {
                        Some(Value::tuple(std::iter::once(c).chain(&c.order).cloned().map(Value::Class).collect()))
                    }
                    "__subclasses__" => {
                        let c = c.clone();
                        Some(Value::native("__subclasses__", move |_, _, _| {
                            let all = c.made_from.borrow();
                            Ok(Value::list(all.iter().filter_map(Weak::upgrade).map(Value::Class).collect()))
                        }))
                    }
                    "__dict__" => {
                        let mut d = Dict::default();
                        for n in c.names.borrow().iter() {
                            if let Some(v) = c.attributes.borrow().get(n) {
                                d.insert(Key::Str(n.clone()), Value::Str(n.clone()), v.clone());
                            }
                        }
                        Some(Value::Dict(Rc::new(RefCell::new(d))))
                    }
                    _ => None,
                },
            }),
            Value::Super(s) => {
                let (after, of) = &**s;
                let class = match of {
                    Value::Class(c) => c.clone(),
                    Value::Instance(i) => i.class.clone(),
                    _ => return Ok(None),
                };
                let order: Vec<_> = std::iter::once(&class).chain(&class.order).collect();
                let at = order.iter().position(|c| Rc::ptr_eq(c, after)).map_or(0, |i| i + 1);
                let found = order.iter().skip(at).find_map(|c| c.attributes.borrow().get(name).cloned());
                match (found, of) {
                    (Some(v), Value::Class(_)) => Ok(Some(Self::bind_class(v, &class))),
                    (Some(v), _) => self.bind(v, of, &class).map(Some),
                    // Every class has one that does nothing.
                    (None, _) if &**name == "__init__" => {
                        Ok(Some(Value::native("__init__", |_, _, _| Ok(Value::None))))
                    }
                    (None, _) => Ok(None),
                }
            }
            Value::Function(f) => {
                if let Some(v) = f.attributes.borrow().get(name) {
                    return Ok(Some(v.clone()));
                }
                Ok(match &**name {
                    "__name__" | "__qualname__" => Some(Value::Str(f.name.clone())),
                    "__module__" => Some(Value::Str(f.globals.name.clone())),
                    "__doc__" => Some(Value::None),
                    _ => None,
                })
            }
            Value::Bound(b) => {
                if &**name == "__self__" {
                    return Ok(Some(b.0.clone()));
                }
                let f = b.1.clone();
                self.find_attribute(&f, name)
            }
            other => builtins::method(self, other, name),
        }
    }

    pub fn attribute(&mut self, object: &Value, name: &Text) -> Res<Value> {
        match self.find_attribute(object, name)? {
            Some(v) => Ok(v),
            None => {
                let what = match object {
                    Value::Module(m) => format!("module '{}'", m.name),
                    Value::Class(c) => format!("type object '{}'", c.name),
                    v => format!("'{}' object", v.type_name()),
                };
                self.error("AttributeError", format!("{what} has no attribute '{name}'"))
            }
        }
    }

    pub fn set_attribute(&mut self, object: &Value, name: &Text, value: Value) -> Res<()> {
        match object {
            Value::Object(o) => {
                let o = o.clone();
                return o.set(self, name, value);
            }
            Value::Instance(i) => {
                i.attributes.borrow_mut().insert(name.clone(), value);
            }
            Value::Class(c) => c.set(name, value),
            Value::Module(m) => {
                m.vars.borrow_mut().insert(name.clone(), value);
            }
            Value::Function(f) => {
                f.attributes.borrow_mut().insert(name.clone(), value);
            }
            v => return self.error("AttributeError", format!("'{}' object has no attribute '{name}'", v.type_name())),
        }
        Ok(())
    }

    /// A method of a script's object, if it has it.
    pub fn special(&mut self, object: &Value, name: &str) -> Res<Option<Value>> {
        match object {
            Value::Instance(i) => match i.class.find(name) {
                Some(f) => self.bind(f, object, &i.class).map(Some),
                None => Ok(None),
            },
            _ => Ok(None),
        }
    }

    // Calls.

    /// Calls a method by its name.
    pub fn call_method(&mut self, object: &Value, name: &str, args: &[Value]) -> Res<Value> {
        let f = self.attribute(object, &name.into())?;
        self.call(&f, args, &[])
    }

    pub fn call(&mut self, f: &Value, args: &[Value], kwargs: Kwargs<'_>) -> Res<Value> {
        if self.depth >= MOST_DEPTH {
            return self.error("RecursionError", "maximum recursion depth exceeded");
        }
        self.depth += 1;
        let result = self.call_inner(f, args, kwargs);
        self.depth -= 1;
        result
    }

    fn call_inner(&mut self, f: &Value, args: &[Value], kwargs: Kwargs<'_>) -> Res<Value> {
        match f {
            Value::Function(f) => self.call_function(f, args, kwargs),
            Value::Native(n) => (n.call)(self, args, kwargs),
            Value::Bound(b) => {
                let mut all = Vec::with_capacity(args.len() + 1);
                all.push(b.0.clone());
                all.extend_from_slice(args);
                self.call(&b.1, &all, kwargs)
            }
            Value::StaticMethod(f) | Value::ClassMethod(f) => self.call(f, args, kwargs),
            Value::Class(c) => self.construct(c, args, kwargs),
            Value::Object(o) => {
                let o = o.clone();
                o.call(self, args, kwargs)
            }
            v => match self.special(v, "__call__")? {
                Some(f) => self.call(&f, args, kwargs),
                None => self.error("TypeError", format!("'{}' object is not callable", v.type_name())),
            },
        }
    }

    /// Makes an object of a class.
    pub fn construct(&mut self, class: &Rc<Class>, args: &[Value], kwargs: Kwargs<'_>) -> Res<Value> {
        // Built-in kinds like `dict` are classes whose `__new__` is ours.
        if let Some(new) = class.find("__new__") {
            let mut all = vec![Value::Class(class.clone())];
            all.extend_from_slice(args);
            return self.call(&new, &all, kwargs);
        }
        let instance = Value::Instance(Rc::new(Instance { class: class.clone(), attributes: RefCell::default() }));
        if class.derives_from("BaseException") {
            self.set_attribute(&instance, &"args".into(), Value::tuple(args.to_vec()))?;
        }
        if let Some(init) = class.find("__init__") {
            let init = self.bind(init, &instance, class)?;
            self.call(&init, args, kwargs)?;
        } else if !(args.is_empty() && kwargs.is_empty()) && !class.derives_from("BaseException") {
            return self.error("TypeError", format!("{}() takes no arguments", class.name));
        }
        Ok(instance)
    }

    fn call_function(&mut self, f: &Rc<Func>, args: &[Value], kwargs: Kwargs<'_>) -> Res<Value> {
        let scope = Scope::new(f.scope.clone(), false);
        let params = match &f.body {
            Body::Def(d) => &d.params,
            Body::Lambda(p, _) => p,
        };
        self.bind_params(f, params, &scope, args, kwargs)?;
        let class = f.class.borrow().as_ref().and_then(std::rc::Weak::upgrade);
        let mut frame = Frame {
            globals: f.globals.clone(),
            scope: Some(scope),
            class: None,
            name: f.name.clone(),
            line: 0,
            owner: class.zip(args.first().cloned()),
        };
        if let Body::Def(d) = &f.body
            && d.is_generator
        {
            return Ok(Generator::value(f.name.clone(), d.clone(), frame));
        }
        let result = match &f.body {
            Body::Def(d) => self.exec_block(&mut frame, &d.body).map(|flow| match flow {
                Flow::Return(v) => v,
                _ => Value::None,
            }),
            Body::Lambda(_, e) => self.eval(&mut frame, e),
        };
        match result {
            Ok(v) => Ok(v),
            Err(mut e) => {
                e.trace.push((f.name.clone(), f.globals.name.clone(), frame.line));
                Err(e)
            }
        }
    }

    fn bind_params(
        &mut self,
        f: &Func,
        params: &Params,
        scope: &Rc<Scope>,
        args: &[Value],
        kwargs: Kwargs<'_>,
    ) -> Res<()> {
        let count = params.positional.len();
        let mut values: Vec<Option<Value>> = args.iter().take(count).cloned().map(Some).collect();
        values.resize(count + params.keyword_only.len(), None);
        if args.len() > count && params.args.is_none() {
            return self.error(
                "TypeError",
                format!("{}() takes {count} positional arguments but {} were given", f.name, args.len()),
            );
        }
        let mut rest = Dict::default();
        for (name, value) in kwargs {
            let all = params.positional.iter().chain(&params.keyword_only);
            let at = all.enumerate().position(|(i, p)| i >= params.positional_only && p.name == *name);
            match at.and_then(|i| values.get_mut(i)) {
                Some(Some(_)) => {
                    return self.error("TypeError", format!("{}() got multiple values for argument '{name}'", f.name));
                }
                Some(v) => *v = Some(value.clone()),
                None if params.kwargs.is_some() => {
                    rest.insert(Key::Str(name.clone()), Value::Str(name.clone()), value.clone())
                }
                None => {
                    return self
                        .error("TypeError", format!("{}() got an unexpected keyword argument '{name}'", f.name));
                }
            }
        }
        let names = params.positional.iter().chain(&params.keyword_only);
        for (i, (param, value)) in names.zip(values).enumerate() {
            let Some(v) = value.or_else(|| f.defaults.get(i).cloned().flatten()) else {
                return self.error("TypeError", format!("{}() missing required argument: '{}'", f.name, param.name));
            };
            scope.vars.borrow_mut().push((param.name.clone(), v));
        }
        if let Some(name) = &params.args {
            scope.set(name, Value::tuple(args.get(count..).unwrap_or_default().to_vec()));
        }
        if let Some(name) = &params.kwargs {
            scope.set(name, Value::Dict(Rc::new(RefCell::new(rest))));
        }
        Ok(())
    }

    // Statements.

    fn exec_block(&mut self, frame: &mut Frame, body: &[Stmt]) -> Res<Flow> {
        for s in body {
            frame.line = s.line;
            match self.exec(frame, s)? {
                Flow::Next => {}
                flow => return Ok(flow),
            }
        }
        Ok(Flow::Next)
    }

    fn exec(&mut self, frame: &mut Frame, s: &Stmt) -> Res<Flow> {
        match &s.kind {
            StmtKind::Expr(e) => {
                self.eval(frame, e)?;
            }
            StmtKind::Assign(targets, value) => {
                let v = self.eval(frame, value)?;
                for t in targets {
                    self.assign(frame, t, v.clone())?;
                }
            }
            StmtKind::AugAssign(target, op, value) => {
                let old = self.eval(frame, target)?;
                let v = self.eval(frame, value)?;
                // Lists and sets change in place.
                let new = match (&old, op, &v) {
                    (Value::List(l), BinOp::Add, _) => {
                        let more = self.iterate(&v)?;
                        l.borrow_mut().extend(more);
                        old
                    }
                    (Value::Set(a), BinOp::BitOr, Value::Set(b)) if !Rc::ptr_eq(a, b) => {
                        for (k, _) in b.borrow().iter() {
                            if let Some(key) = k.key() {
                                a.borrow_mut().insert(key, k.clone(), Value::None);
                            }
                        }
                        old
                    }
                    _ => self.binary(&old, *op, &v)?,
                };
                self.assign(frame, target, new)?;
            }
            StmtKind::AnnAssign(target, annotation, value) => {
                if let Some(v) = value {
                    let v = self.eval(frame, v)?;
                    self.assign(frame, target, v)?;
                } else if let (Some(c), ExprKind::Name(n)) = (&frame.class, &target.kind) {
                    // Properties of operators and the like are given this way.
                    let c = c.clone();
                    let a = self.eval(frame, annotation)?;
                    let all = c.attributes.borrow().get("__annotations__").cloned();
                    let all = all.unwrap_or_else(|| Value::Dict(Rc::default()));
                    if let Value::Dict(d) = &all {
                        d.borrow_mut().insert(Key::Str(n.clone()), Value::Str(n.clone()), a);
                    }
                    c.set(&"__annotations__".into(), all);
                }
            }
            StmtKind::Return(v) => {
                return Ok(Flow::Return(match v {
                    Some(v) => self.eval(frame, v)?,
                    None => Value::None,
                }));
            }
            StmtKind::Delete(targets) => {
                for t in targets {
                    self.delete(frame, t)?;
                }
            }
            StmtKind::Pass => {}
            StmtKind::Break => return Ok(Flow::Break),
            StmtKind::Continue => return Ok(Flow::Continue),
            StmtKind::If(test, then, other) => {
                let t = self.eval(frame, test)?;
                let body = if self.truth(&t)? { then } else { other };
                return self.exec_block(frame, body);
            }
            StmtKind::For(target, iter, body, orelse) => {
                let all = self.eval(frame, iter)?;
                let mut all = Values::of(self, &all)?;
                let mut broke = false;
                while let Some(v) = all.next(self, Value::None)? {
                    self.assign(frame, target, v)?;
                    match self.exec_block(frame, body)? {
                        Flow::Break => {
                            broke = true;
                            break;
                        }
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        _ => {}
                    }
                }
                if !broke {
                    return self.exec_block(frame, orelse);
                }
            }
            StmtKind::While(test, body, orelse) => loop {
                let t = self.eval(frame, test)?;
                if !self.truth(&t)? {
                    return self.exec_block(frame, orelse);
                }
                match self.exec_block(frame, body)? {
                    Flow::Break => break,
                    Flow::Return(v) => return Ok(Flow::Return(v)),
                    _ => {}
                }
            },
            StmtKind::With(items, body) => return self.with(frame, items, body),
            StmtKind::Try { body, handlers, orelse, finalbody } => {
                let mut result = self.exec_block(frame, body);
                if let Err(e) = &result {
                    if let Some(h) = self.handler(frame, handlers, e)?.and_then(|i| handlers.get(i)) {
                        result = self.exec_block(frame, &h.body);
                    }
                } else if let Ok(Flow::Next) = result {
                    result = self.exec_block(frame, orelse);
                }
                return self.finally(frame, result, finalbody);
            }
            StmtKind::Raise(what, _) => {
                let Some(what) = what else { return self.error("RuntimeError", "No active exception to reraise") };
                let mut v = self.eval(frame, what)?;
                if let Value::Class(c) = &v {
                    let c = c.clone();
                    v = self.construct(&c, &[], &[])?;
                }
                return Err(Box::new(PyError { value: v, trace: Vec::new() }));
            }
            StmtKind::Assert(test, message) => {
                let t = self.eval(frame, test)?;
                if !self.truth(&t)? {
                    let m = match message {
                        Some(m) => self.eval(frame, m)?.display().to_string(),
                        None => String::new(),
                    };
                    return self.error("AssertionError", m);
                }
            }
            StmtKind::Global(names) | StmtKind::Nonlocal(names) => {
                let global = matches!(s.kind, StmtKind::Global(_));
                if let Some(scope) = &frame.scope {
                    scope.elsewhere.borrow_mut().extend(names.iter().map(|n| (n.clone(), global)));
                }
            }
            StmtKind::Import(names) => {
                for (name, other) in names {
                    let module = self.import(name)?;
                    match other {
                        Some(o) => self.store(frame, o, module),
                        None => {
                            let first = name.split('.').next().unwrap_or(name);
                            let module = self.import(first)?;
                            self.store(frame, &first.into(), module);
                        }
                    }
                }
            }
            StmtKind::ImportFrom(module, names, level) => self.import_from(frame, module.as_ref(), names, *level)?,
            StmtKind::Function(def) => {
                let mut v = self.function(frame, def.name.clone(), Body::Def(def.clone()), &def.params)?;
                for d in def.decorators.iter().rev() {
                    let d = self.eval(frame, d)?;
                    v = self.call(&d, &[v], &[])?;
                }
                self.store(frame, &def.name, v);
            }
            StmtKind::Class(def) => {
                let mut v = self.class(frame, def)?;
                for d in def.decorators.iter().rev() {
                    let d = self.eval(frame, d)?;
                    v = self.call(&d, &[v], &[])?;
                }
                self.store(frame, &def.name, v);
            }
            StmtKind::Match(subject, cases) => {
                let v = self.eval(frame, subject)?;
                return self.match_cases(frame, &v, cases);
            }
        }
        Ok(Flow::Next)
    }

    /// The handler an exception goes to, which has it under its name.
    fn handler(&mut self, frame: &mut Frame, handlers: &[Handler], e: &PyError) -> Res<Option<usize>> {
        for (i, h) in handlers.iter().enumerate() {
            let matches = match &h.kind {
                None => true,
                Some(k) => {
                    let kind = self.eval(frame, k)?;
                    self.is_instance(&e.value, &kind)?
                }
            };
            if matches {
                if let Some(n) = &h.name {
                    self.store(frame, n, e.value.clone());
                }
                return Ok(Some(i));
            }
        }
        Ok(None)
    }

    /// Leaves a `with`, whose manager may keep an exception to itself.
    fn exit(&mut self, manager: &Value, result: Res<Flow>) -> Res<Flow> {
        let args = match &result {
            Ok(_) => [Value::None, Value::None, Value::None],
            Err(e) => [Value::Str(e.kind()), e.value.clone(), Value::None],
        };
        let quiet = self.call_method(manager, "__exit__", &args)?;
        if result.is_err() && self.truth(&quiet)? {
            return Ok(Flow::Next);
        }
        result
    }

    fn finally(&mut self, frame: &mut Frame, result: Res<Flow>, body: &[Stmt]) -> Res<Flow> {
        match self.exec_block(frame, body)? {
            Flow::Next => result,
            flow => Ok(flow),
        }
    }

    fn with(&mut self, frame: &mut Frame, items: &[(Expr, Option<Expr>)], body: &[Stmt]) -> Res<Flow> {
        let Some(((e, name), rest)) = items.split_first() else { return self.exec_block(frame, body) };
        let manager = self.eval(frame, e)?;
        let entered = self.call_method(&manager, "__enter__", &[])?;
        if let Some(n) = name {
            self.assign(frame, n, entered)?;
        }
        let result = self.with(frame, rest, body);
        self.exit(&manager, result)
    }

    fn match_cases(&mut self, frame: &mut Frame, v: &Value, cases: &[Case]) -> Res<Flow> {
        match self.matching_case(frame, v, cases)?.and_then(|i| cases.get(i)) {
            Some(c) => self.exec_block(frame, &c.body),
            None => Ok(Flow::Next),
        }
    }

    fn matching_case(&mut self, frame: &mut Frame, v: &Value, cases: &[Case]) -> Res<Option<usize>> {
        for (i, c) in cases.iter().enumerate() {
            if !self.matches(frame, v, &c.pattern)? {
                continue;
            }
            if let Some(g) = &c.guard {
                let g = self.eval(frame, g)?;
                if !self.truth(&g)? {
                    continue;
                }
            }
            return Ok(Some(i));
        }
        Ok(None)
    }

    fn matches(&mut self, frame: &mut Frame, v: &Value, p: &Pattern) -> Res<bool> {
        match p {
            Pattern::Value(e) => {
                let e = self.eval(frame, e)?;
                self.equal(v, &e)
            }
            Pattern::Singleton(c) => Ok(v.is(&constant(c))),
            Pattern::Or(list) => {
                for p in list {
                    if self.matches(frame, v, p)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            Pattern::As(inner, name) => {
                if let Some(p) = inner
                    && !self.matches(frame, v, p)?
                {
                    return Ok(false);
                }
                if let Some(n) = name {
                    self.store(frame, n, v.clone());
                }
                Ok(true)
            }
            Pattern::Star(_) => Ok(false),
            Pattern::Sequence(list) => {
                let items: Vec<Value> = match v {
                    Value::Tuple(t) => t.to_vec(),
                    Value::List(l) => l.borrow().clone(),
                    _ => return Ok(false),
                };
                let star = list.iter().position(|p| matches!(p, Pattern::Star(_)));
                let least = list.len() - usize::from(star.is_some());
                if items.len() < least || (star.is_none() && items.len() != least) {
                    return Ok(false);
                }
                let extra = items.len() - least;
                let mut rest = items.into_iter();
                for p in list {
                    if let Pattern::Star(name) = p {
                        let taken: Vec<Value> = rest.by_ref().take(extra).collect();
                        if let Some(n) = name {
                            self.store(frame, n, Value::list(taken));
                        }
                    } else if let Some(v) = rest.next()
                        && !self.matches(frame, &v, p)?
                    {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
        }
    }

    fn function(&mut self, frame: &mut Frame, name: Text, body: Body, params: &Params) -> Res<Value> {
        let mut defaults = Vec::with_capacity(params.positional.len() + params.keyword_only.len());
        for p in params.positional.iter().chain(&params.keyword_only) {
            defaults.push(match &p.default {
                Some(d) => Some(self.eval(frame, d)?),
                None => None,
            });
        }
        Ok(Value::Function(Rc::new(Func {
            name,
            body,
            defaults,
            globals: frame.globals.clone(),
            scope: frame.scope.clone(),
            class: RefCell::new(frame.class.as_ref().map(Rc::downgrade)),
            attributes: RefCell::default(),
        })))
    }

    /// A class with its bases in order, each after everything derived from it.
    pub fn make_class(&mut self, name: Text, module: Text, bases: Vec<Rc<Class>>) -> Res<Rc<Class>> {
        let mut lists: Vec<Vec<Rc<Class>>> = bases
            .iter()
            .map(|b| std::iter::once(b.clone()).chain(b.order.iter().cloned()).collect())
            .chain(std::iter::once(bases.clone()))
            .collect();
        let mut order: Vec<Rc<Class>> = Vec::new();
        loop {
            lists.retain(|l| !l.is_empty());
            if lists.is_empty() {
                break;
            }
            let free = lists.iter().filter_map(|l| l.first()).find(|c| {
                // Not if it still comes later somewhere.
                !lists.iter().any(|l| l.iter().skip(1).any(|o| Rc::ptr_eq(o, c)))
            });
            let Some(next) = free.cloned() else {
                return self
                    .error("TypeError", format!("Cannot create a consistent method resolution order for '{name}'"));
            };
            for l in &mut lists {
                if l.first().is_some_and(|c| Rc::ptr_eq(c, &next)) {
                    l.remove(0);
                }
            }
            order.push(next);
        }
        Ok(Class::new(Class {
            name,
            module,
            bases,
            order,
            attributes: RefCell::default(),
            names: RefCell::default(),
            made_from: RefCell::default(),
        }))
    }

    /// These belong to the class without saying so.
    pub(crate) fn own_methods(class: &Class) {
        for name in ["__init_subclass__", "__class_getitem__", "__new__"] {
            let own = class.attributes.borrow().get(name).cloned();
            if let Some(f @ Value::Function(_)) = own {
                let f =
                    if name == "__new__" { Value::StaticMethod(Rc::new(f)) } else { Value::ClassMethod(Rc::new(f)) };
                class.set(&name.into(), f);
            }
        }
    }

    /// What a base wants to be told of a new class.
    pub(crate) fn subclass_hook(class: &Class) -> Option<Value> {
        match class.order.iter().find_map(|c| c.attributes.borrow().get("__init_subclass__").cloned()) {
            Some(Value::ClassMethod(f)) => Some((*f).clone()),
            _ => None,
        }
    }

    fn class(&mut self, frame: &mut Frame, def: &Rc<ClassDef>) -> Res<Value> {
        let mut bases = Vec::new();
        for b in &def.bases {
            match self.eval(frame, b)? {
                Value::Class(c) => bases.push(c),
                v => return self.error("TypeError", format!("'{}' object can't be a base class", v.type_name())),
            }
        }
        let class = self.make_class(def.name.clone(), frame.globals.name.clone(), bases)?;
        let mut inner = Frame {
            globals: frame.globals.clone(),
            scope: frame.scope.clone(),
            class: Some(class.clone()),
            name: def.name.clone(),
            line: 0,
            owner: None,
        };
        if let Err(mut e) = self.exec_block(&mut inner, &def.body) {
            e.trace.push((def.name.clone(), frame.globals.name.clone(), inner.line));
            return Err(e);
        }
        Self::own_methods(&class);
        if let Some(f) = Self::subclass_hook(&class) {
            let mut kwargs = Vec::new();
            for (name, value) in &def.keywords {
                if let Some(n) = name {
                    kwargs.push((n.clone(), self.eval(frame, value)?));
                }
            }
            self.call(&f, &[Value::Class(class.clone())], &kwargs)?;
        }
        Ok(Value::Class(class))
    }

    fn assign(&mut self, frame: &mut Frame, target: &Expr, value: Value) -> Res<()> {
        match &target.kind {
            ExprKind::Name(n) => {
                self.store(frame, n, value);
                Ok(())
            }
            ExprKind::Attribute(o, n) => {
                let o = self.eval(frame, o)?;
                self.set_attribute(&o, n, value)
            }
            ExprKind::Subscript(o, i) => {
                let o = self.eval(frame, o)?;
                let i = self.eval(frame, i)?;
                self.set_item(&o, &i, value)
            }
            ExprKind::Tuple(targets) | ExprKind::List(targets) => {
                let items = self.iterate(&value)?;
                let star = targets.iter().position(|t| matches!(t.kind, ExprKind::Starred(_)));
                let least = targets.len() - usize::from(star.is_some());
                if items.len() < least || (star.is_none() && items.len() > least) {
                    let many = if items.len() < least { "not enough" } else { "too many" };
                    return self.error("ValueError", format!("{many} values to unpack (expected {least})"));
                }
                let extra = items.len() - least;
                let mut rest = items.into_iter();
                for t in targets {
                    if let ExprKind::Starred(t) = &t.kind {
                        let taken = rest.by_ref().take(extra).collect();
                        self.assign(frame, t, Value::list(taken))?;
                    } else if let Some(v) = rest.next() {
                        self.assign(frame, t, v)?;
                    }
                }
                Ok(())
            }
            _ => self.error("SyntaxError", "cannot assign to this"),
        }
    }

    fn delete(&mut self, frame: &mut Frame, target: &Expr) -> Res<()> {
        match &target.kind {
            ExprKind::Name(n) => {
                let gone = match (&frame.class, &frame.scope) {
                    (Some(c), _) => c.attributes.borrow_mut().remove(n).is_some(),
                    (_, Some(s)) => s.remove(n),
                    _ => frame.globals.vars.borrow_mut().remove(n).is_some(),
                };
                if gone { Ok(()) } else { self.error("NameError", format!("name '{n}' is not defined")) }
            }
            ExprKind::Attribute(o, n) => {
                let o = self.eval(frame, o)?;
                let gone = match &o {
                    Value::Instance(i) => i.attributes.borrow_mut().remove(n).is_some(),
                    Value::Class(c) => c.attributes.borrow_mut().remove(n).is_some(),
                    Value::Module(m) => m.vars.borrow_mut().remove(n).is_some(),
                    _ => false,
                };
                if gone { Ok(()) } else { self.error("AttributeError", n.to_string()) }
            }
            ExprKind::Subscript(o, i) => {
                let o = self.eval(frame, o)?;
                let i = self.eval(frame, i)?;
                match (&o, i.as_int()) {
                    (Value::Dict(d), _) => match i.key().and_then(|k| d.borrow_mut().remove(&k)) {
                        Some(_) => Ok(()),
                        None => self.error("KeyError", i.repr()),
                    },
                    (Value::List(l), Some(at)) => {
                        let len = l.borrow().len();
                        match index(at, len) {
                            Some(at) => {
                                l.borrow_mut().remove(at);
                                Ok(())
                            }
                            None => self.error("IndexError", "list assignment index out of range"),
                        }
                    }
                    _ => self.error("TypeError", format!("'{}' object doesn't support item deletion", o.type_name())),
                }
            }
            ExprKind::Tuple(all) => all.iter().try_for_each(|t| self.delete(frame, t)),
            _ => self.error("SyntaxError", "cannot delete this"),
        }
    }

    // Expressions.

    fn eval_all(&mut self, frame: &mut Frame, list: &[Expr]) -> Res<Vec<Value>> {
        let mut out = Vec::with_capacity(list.len());
        for e in list {
            if let ExprKind::Starred(inner) = &e.kind {
                let v = self.eval(frame, inner)?;
                out.extend(self.iterate(&v)?);
            } else {
                out.push(self.eval(frame, e)?);
            }
        }
        Ok(out)
    }

    fn eval(&mut self, frame: &mut Frame, e: &Expr) -> Res<Value> {
        match &e.kind {
            ExprKind::Name(n) => self.load(frame, n),
            ExprKind::Constant(c) => Ok(constant(c)),
            ExprKind::Attribute(o, n) => {
                let o = self.eval(frame, o)?;
                self.attribute(&o, n)
            }
            ExprKind::Subscript(o, i) => {
                let o = self.eval(frame, o)?;
                let i = self.eval(frame, i)?;
                self.item(&o, &i)
            }
            ExprKind::Slice(a, b, c) => {
                let mut part = |e: &Option<Box<Expr>>| -> Res<Option<i64>> {
                    match e {
                        Some(e) => Ok(self.eval(frame, e)?.as_int()),
                        None => Ok(None),
                    }
                };
                Ok(Value::Slice(Rc::new([part(a)?, part(b)?, part(c)?])))
            }
            ExprKind::Call { func, args, keywords } => {
                let f = self.eval(frame, func)?;
                let args = self.eval_all(frame, args)?;
                let mut kwargs = Vec::with_capacity(keywords.len());
                for (name, value) in keywords {
                    let v = self.eval(frame, value)?;
                    match (name, &v) {
                        (Some(n), _) => kwargs.push((n.clone(), v)),
                        (None, Value::Dict(d)) => {
                            for (k, v) in d.borrow().iter() {
                                if let Value::Str(k) = k {
                                    kwargs.push((k.clone(), v.clone()));
                                }
                            }
                        }
                        _ => return self.error("TypeError", "argument after ** must be a mapping"),
                    }
                }
                frame.line = e.line;
                self.call(&f, &args, &kwargs)
            }
            ExprKind::Tuple(l) => Ok(Value::tuple(self.eval_all(frame, l)?)),
            ExprKind::List(l) => Ok(Value::list(self.eval_all(frame, l)?)),
            ExprKind::Set(l) => {
                let items = self.eval_all(frame, l)?;
                self.set_from(items)
            }
            ExprKind::Dict(entries) => {
                let mut d = Dict::default();
                for (k, v) in entries {
                    let v = match k {
                        Some(k) => {
                            let k = self.eval(frame, k)?;
                            let Some(key) = k.key() else {
                                return self.error("TypeError", format!("unhashable type: '{}'", k.type_name()));
                            };
                            let v = self.eval(frame, v)?;
                            d.insert(key, k, v);
                            continue;
                        }
                        None => self.eval(frame, v)?,
                    };
                    if let Value::Dict(more) = v {
                        for (k, v) in more.borrow().iter() {
                            if let Some(key) = k.key() {
                                d.insert(key, k.clone(), v.clone());
                            }
                        }
                    }
                }
                Ok(Value::Dict(Rc::new(RefCell::new(d))))
            }
            ExprKind::Unary(op, v) => {
                let v = self.eval(frame, v)?;
                match (op, &v) {
                    (UnaryOp::Not, _) => Ok(Value::Bool(!self.truth(&v)?)),
                    (UnaryOp::USub, Value::Float(f)) => Ok(Value::Float(-f)),
                    (UnaryOp::UAdd, Value::Float(_)) => Ok(v),
                    _ => match (op, v.as_int()) {
                        (UnaryOp::USub, Some(i)) => Ok(Value::Int(i.wrapping_neg())),
                        (UnaryOp::UAdd, Some(i)) => Ok(Value::Int(i)),
                        (UnaryOp::Invert, Some(i)) => Ok(Value::Int(!i)),
                        _ => {
                            self.error("TypeError", format!("bad operand type for unary operator: '{}'", v.type_name()))
                        }
                    },
                }
            }
            ExprKind::Binary(a, op, b) => {
                let a = self.eval(frame, a)?;
                let b = self.eval(frame, b)?;
                self.binary(&a, *op, &b)
            }
            ExprKind::And(list) | ExprKind::Or(list) => {
                let until = matches!(e.kind, ExprKind::Or(_));
                let mut last = Value::None;
                for e in list {
                    last = self.eval(frame, e)?;
                    if self.truth(&last)? == until {
                        break;
                    }
                }
                Ok(last)
            }
            ExprKind::Compare(first, rest) => {
                let mut left = self.eval(frame, first)?;
                for (op, e) in rest {
                    let right = self.eval(frame, e)?;
                    if !self.compare(&left, *op, &right)? {
                        return Ok(Value::Bool(false));
                    }
                    left = right;
                }
                Ok(Value::Bool(true))
            }
            ExprKind::If(test, then, other) => {
                let t = self.eval(frame, test)?;
                let e = if self.truth(&t)? { then } else { other };
                self.eval(frame, e)
            }
            ExprKind::Lambda(params, body) => {
                self.function(frame, "<lambda>".into(), Body::Lambda(params.clone(), body.clone()), params)
            }
            ExprKind::Comp { kind, element, value, generators } => {
                self.comprehension(frame, *kind, element, value.as_deref(), generators)
            }
            ExprKind::Starred(_) => self.error("SyntaxError", "can't use starred expression here"),
            ExprKind::Named(n, v) => {
                let v = self.eval(frame, v)?;
                let own = frame.scope.clone();
                // Out of comprehensions, to the function they are in.
                while let Some(s) = frame.scope.clone().filter(|s| s.inner) {
                    frame.scope.clone_from(&s.parent);
                }
                self.store(frame, n, v.clone());
                frame.scope = own;
                Ok(v)
            }
            ExprKind::Yield(_) | ExprKind::YieldFrom(_) => {
                self.error("NotImplementedError", "a yield inside an expression isn't supported")
            }
        }
    }

    fn comprehension(
        &mut self,
        frame: &mut Frame,
        kind: CompKind,
        element: &Expr,
        value: Option<&Expr>,
        generators: &[Comprehension],
    ) -> Res<Value> {
        let Some(first) = generators.first() else { return Ok(Value::None) };
        // The first one is looked up outside.
        let start = self.eval(frame, &first.iter)?;
        let start = self.iterate(&start)?;
        let (scope, class) = (frame.scope.clone(), frame.class.take());
        frame.scope = Some(Scope::new(scope.clone(), true));
        let mut out: Vec<(Value, Value)> = Vec::new();
        let result = self.comprehend(frame, element, value, generators, Some(start), &mut out);
        (frame.scope, frame.class) = (scope, class);
        result?;
        match kind {
            CompKind::List => Ok(Value::list(out.into_iter().map(|o| o.0).collect())),
            CompKind::Generator => Ok(Value::iter(out.into_iter().map(|o| o.0).collect())),
            CompKind::Set => self.set_from(out.into_iter().map(|o| o.0).collect()),
            CompKind::Dict => {
                let mut d = Dict::default();
                for (k, v) in out {
                    if let Some(key) = k.key() {
                        d.insert(key, k, v);
                    }
                }
                Ok(Value::Dict(Rc::new(RefCell::new(d))))
            }
        }
    }

    fn comprehend(
        &mut self,
        frame: &mut Frame,
        element: &Expr,
        value: Option<&Expr>,
        generators: &[Comprehension],
        start: Option<Vec<Value>>,
        out: &mut Vec<(Value, Value)>,
    ) -> Res<()> {
        let Some((g, rest)) = generators.split_first() else {
            let k = self.eval(frame, element)?;
            let v = match value {
                Some(v) => self.eval(frame, v)?,
                None => Value::None,
            };
            out.push((k, v));
            return Ok(());
        };
        let items = match start {
            Some(items) => items,
            None => {
                let v = self.eval(frame, &g.iter)?;
                self.iterate(&v)?
            }
        };
        'items: for item in items {
            self.assign(frame, &g.target, item)?;
            for test in &g.ifs {
                let t = self.eval(frame, test)?;
                if !self.truth(&t)? {
                    continue 'items;
                }
            }
            self.comprehend(frame, element, value, rest, None, out)?;
        }
        Ok(())
    }

    pub fn set_from(&self, items: Vec<Value>) -> Res<Value> {
        let mut d = Dict::default();
        for v in items {
            let Some(key) = v.key() else {
                return self.error("TypeError", format!("unhashable type: '{}'", v.type_name()));
            };
            d.insert(key, v, Value::None);
        }
        Ok(Value::Set(Rc::new(RefCell::new(d))))
    }

    // What operators do.

    pub fn truth(&mut self, v: &Value) -> Res<bool> {
        Ok(match v {
            Value::None => false,
            Value::Bool(b) => *b,
            Value::Int(i) => *i != 0,
            Value::Float(f) => *f != 0.0,
            Value::Str(s) => !s.is_empty(),
            Value::Bytes(s) => !s.is_empty(),
            Value::Tuple(t) => !t.is_empty(),
            Value::List(l) => !l.borrow().is_empty(),
            Value::Dict(d) | Value::Set(d) => !d.borrow().is_empty(),
            Value::Range(a, b, c) => {
                if *c > 0 {
                    a < b
                } else {
                    a > b
                }
            }
            Value::Object(o) => {
                let o = o.clone();
                o.truth(self)?
            }
            Value::Instance(_) => {
                if let Some(f) = self.special(v, "__bool__")? {
                    let b = self.call(&f, &[], &[])?;
                    self.truth(&b)?
                } else if let Some(f) = self.special(v, "__len__")? {
                    self.call(&f, &[], &[])?.as_int() != Some(0)
                } else {
                    true
                }
            }
            _ => true,
        })
    }

    pub fn equal(&mut self, a: &Value, b: &Value) -> Res<bool> {
        if let Some(f) = self.special(a, "__eq__")? {
            let v = self.call(&f, std::slice::from_ref(b), &[])?;
            return self.truth(&v);
        }
        Ok(a.equals(b))
    }

    pub fn compare(&mut self, a: &Value, op: CmpOp, b: &Value) -> Res<bool> {
        Ok(match op {
            CmpOp::Eq => self.equal(a, b)?,
            CmpOp::NotEq => !self.equal(a, b)?,
            CmpOp::Is => a.is(b),
            CmpOp::IsNot => !a.is(b),
            CmpOp::In => self.contains(b, a)?,
            CmpOp::NotIn => !self.contains(b, a)?,
            _ => {
                let order = self.order(a, b)?;
                match op {
                    CmpOp::Lt => order.is_some_and(std::cmp::Ordering::is_lt),
                    CmpOp::LtE => order.is_some_and(std::cmp::Ordering::is_le),
                    CmpOp::Gt => order.is_some_and(std::cmp::Ordering::is_gt),
                    _ => order.is_some_and(std::cmp::Ordering::is_ge),
                }
            }
        })
    }

    /// Which comes first; none for what isn't a number.
    pub fn order(&mut self, a: &Value, b: &Value) -> Res<Option<std::cmp::Ordering>> {
        let lists = |a: &[Value], b: &[Value], py: &mut Self| {
            for (x, y) in a.iter().zip(b) {
                if !x.equals(y) {
                    return py.order(x, y);
                }
            }
            Ok(Some(a.len().cmp(&b.len())))
        };
        match (a, b) {
            (Value::Str(a), Value::Str(b)) => Ok(Some(a.cmp(b))),
            (Value::Tuple(a), Value::Tuple(b)) => lists(a, b, self),
            (Value::List(a), Value::List(b)) => {
                let (a, b) = (a.borrow().clone(), b.borrow().clone());
                lists(&a, &b, self)
            }
            (Value::Set(a), Value::Set(b)) => {
                // A part of the other.
                let (a, b) = (a.borrow(), b.borrow());
                let part = |a: &Dict, b: &Dict| a.keys().all(|k| b.contains(k));
                Ok(match (part(&a, &b), part(&b, &a)) {
                    (true, true) => Some(std::cmp::Ordering::Equal),
                    (true, false) => Some(std::cmp::Ordering::Less),
                    (false, true) => Some(std::cmp::Ordering::Greater),
                    _ => None,
                })
            }
            _ => match (a.as_int(), b.as_int(), a.as_float(), b.as_float()) {
                (Some(a), Some(b), ..) => Ok(Some(a.cmp(&b))),
                (_, _, Some(a), Some(b)) => Ok(a.partial_cmp(&b)),
                _ => {
                    if let Some(f) = self.special(a, "__lt__")? {
                        let less = self.call(&f, std::slice::from_ref(b), &[])?;
                        let less = self.truth(&less)?;
                        return Ok(Some(if less { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater }));
                    }
                    let (a, b) = (a.type_name(), b.type_name());
                    self.error("TypeError", format!("'<' not supported between instances of '{a}' and '{b}'"))
                }
            },
        }
    }

    pub fn contains(&mut self, all: &Value, v: &Value) -> Res<bool> {
        match (all, v) {
            (Value::Str(s), Value::Str(v)) => Ok(s.contains(&**v)),
            (Value::Dict(d) | Value::Set(d), _) => match v.key() {
                Some(k) => Ok(d.borrow().contains(&k)),
                None => self.error("TypeError", format!("unhashable type: '{}'", v.type_name())),
            },
            (Value::Range(a, b, c), _) => Ok(v
                .as_int()
                .is_some_and(|v| if *c > 0 { *a <= v && v < *b } else { *b < v && v <= *a } && (v - a) % c == 0)),
            (Value::Object(o), _) => {
                let o = o.clone();
                o.contains(self, v)
            }
            _ => {
                if let Some(f) = self.special(all, "__contains__")? {
                    let r = self.call(&f, std::slice::from_ref(v), &[])?;
                    return self.truth(&r);
                }
                for item in self.iterate(all)? {
                    if item.is(v) || self.equal(&item, v)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
        }
    }

    /// Everything in something, one after the other.
    pub fn iterate(&mut self, v: &Value) -> Res<Vec<Value>> {
        Ok(match v {
            Value::Tuple(t) => t.to_vec(),
            Value::List(l) => l.borrow().clone(),
            Value::Dict(d) | Value::Set(d) => d.borrow().iter().map(|e| e.0.clone()).collect(),
            Value::Str(s) => s.chars().map(|c| Value::str(c.encode_utf8(&mut [0; 4]))).collect(),
            Value::Bytes(b) => b.iter().map(|b| Value::Int(i64::from(*b))).collect(),
            Value::Iter(i) => {
                let mut left = std::mem::take(&mut *i.borrow_mut());
                left.reverse();
                left
            }
            Value::Range(a, b, c) => {
                let mut out = Vec::new();
                let mut at = *a;
                while (*c > 0 && at < *b) || (*c < 0 && at > *b) {
                    out.push(Value::Int(at));
                    at += c;
                }
                out
            }
            Value::Object(o) => {
                let o = o.clone();
                match o.items(self)? {
                    Some(items) => items,
                    None => return self.error("TypeError", format!("'{}' object is not iterable", v.type_name())),
                }
            }
            _ => match self.special(v, "__iter__")? {
                Some(f) => {
                    let i = self.call(&f, &[], &[])?;
                    self.iterate(&i)?
                }
                None => return self.error("TypeError", format!("'{}' object is not iterable", v.type_name())),
            },
        })
    }

    pub fn item(&mut self, object: &Value, key: &Value) -> Res<Value> {
        if let (Value::Str(_) | Value::Tuple(_) | Value::List(_), Value::Slice(s)) = (object, key) {
            return Ok(slice(object, s));
        }
        match object {
            Value::Dict(d) => {
                let found = match key.key() {
                    Some(k) => d.borrow().get(&k).cloned(),
                    None => return self.error("TypeError", format!("unhashable type: '{}'", key.type_name())),
                };
                match found {
                    Some(v) => Ok(v),
                    None => self.error("KeyError", key.repr()),
                }
            }
            Value::Object(o) => {
                let o = o.clone();
                o.item(self, key)
            }
            // Types with types in brackets are only for those who read them.
            Value::Class(_) => Ok(object.clone()),
            Value::Instance(_) => match self.special(object, "__getitem__")? {
                Some(f) => self.call(&f, std::slice::from_ref(key), &[]),
                None => self.error("TypeError", format!("'{}' object is not subscriptable", object.type_name())),
            },
            _ => {
                let Some(at) = key.as_int() else {
                    return self.error(
                        "TypeError",
                        format!("{} indices must be integers or slices, not {}", object.type_name(), key.type_name()),
                    );
                };
                let found = match object {
                    Value::Tuple(t) => index(at, t.len()).and_then(|i| t.get(i).cloned()),
                    Value::List(l) => index(at, l.borrow().len()).and_then(|i| l.borrow().get(i).cloned()),
                    Value::Str(s) => index(at, s.chars().count())
                        .and_then(|i| s.chars().nth(i))
                        .map(|c| Value::str(c.encode_utf8(&mut [0; 4]))),
                    Value::Range(a, _, c) => {
                        let n = self.iterate(object)?.len();
                        index(at, n).map(|i| Value::Int(a + i as i64 * c))
                    }
                    _ => {
                        return self
                            .error("TypeError", format!("'{}' object is not subscriptable", object.type_name()));
                    }
                };
                match found {
                    Some(v) => Ok(v),
                    None => self.error("IndexError", format!("{} index out of range", object.type_name())),
                }
            }
        }
    }

    pub fn set_item(&mut self, object: &Value, key: &Value, value: Value) -> Res<()> {
        match object {
            Value::Dict(d) => match key.key() {
                Some(k) => {
                    d.borrow_mut().insert(k, key.clone(), value);
                    Ok(())
                }
                None => self.error("TypeError", format!("unhashable type: '{}'", key.type_name())),
            },
            Value::List(l) => {
                if let Value::Slice(s) = key {
                    let [from, to, _] = **s;
                    let new = self.iterate(&value)?;
                    let mut l = l.borrow_mut();
                    let len = l.len() as i64;
                    let at = |v: Option<i64>, other: i64| {
                        v.map_or(other, |v| if v < 0 { v + len } else { v }).clamp(0, len) as usize
                    };
                    let (from, to) = (at(from, 0), at(to, len));
                    l.splice(from..to.max(from), new);
                    return Ok(());
                }
                let at = key.as_int().and_then(|i| index(i, l.borrow().len()));
                match at.and_then(|i| l.borrow_mut().get_mut(i).map(|v| *v = value)) {
                    Some(()) => Ok(()),
                    None => self.error("IndexError", "list assignment index out of range"),
                }
            }
            Value::Object(o) => {
                let o = o.clone();
                o.set_item(self, key, value)
            }
            _ => match self.special(object, "__setitem__")? {
                Some(f) => self.call(&f, &[key.clone(), value], &[]).map(|_| ()),
                None => {
                    self.error("TypeError", format!("'{}' object does not support item assignment", object.type_name()))
                }
            },
        }
    }

    pub fn binary(&mut self, a: &Value, op: BinOp, b: &Value) -> Res<Value> {
        use BinOp as O;
        use Value as V;
        match (a, op, b) {
            (V::Str(a), O::Add, V::Str(b)) => return Ok(V::str(&format!("{a}{b}"))),
            (V::Str(a), O::Mod, _) => return builtins::percent_format(self, a, b),
            (V::Tuple(a), O::Add, V::Tuple(b)) => return Ok(V::tuple(a.iter().chain(b.iter()).cloned().collect())),
            (V::List(a), O::Add, V::List(b)) => {
                return Ok(V::list(a.borrow().iter().chain(b.borrow().iter()).cloned().collect()));
            }
            (V::Str(s), O::Mult, n) | (n, O::Mult, V::Str(s)) if n.as_int().is_some() => {
                return Ok(V::str(&s.repeat(n.as_int().unwrap_or(0).clamp(0, 1 << 20) as usize)));
            }
            (V::List(_) | V::Tuple(_), O::Mult, n) if n.as_int().is_some() => {
                let items = self.iterate(a)?;
                let n = n.as_int().unwrap_or(0).clamp(0, 1 << 20) as usize;
                let out: Vec<V> = std::iter::repeat_n(items, n).flatten().collect();
                return Ok(if matches!(a, V::List(_)) { V::list(out) } else { V::tuple(out) });
            }
            (V::Set(a), _, V::Set(b)) => {
                let (a, b) = (a.borrow(), b.borrow());
                let pick = |d: &Dict, test: &dyn Fn(&Key) -> bool| -> Vec<V> {
                    d.keys().zip(d.iter()).filter(|(k, _)| test(k)).map(|(_, e)| e.0.clone()).collect()
                };
                let items = match op {
                    O::BitOr => [pick(&a, &|_| true), pick(&b, &|_| true)].concat(),
                    O::BitAnd => pick(&a, &|k| b.contains(k)),
                    O::Sub => pick(&a, &|k| !b.contains(k)),
                    O::BitXor => [pick(&a, &|k| !b.contains(k)), pick(&b, &|k| !a.contains(k))].concat(),
                    _ => return self.error("TypeError", "unsupported operand types for sets"),
                };
                return self.set_from(items);
            }
            (V::Dict(a), O::BitOr, V::Dict(b)) => {
                let mut out = a.borrow().clone();
                for (k, v) in b.borrow().iter() {
                    if let Some(key) = k.key() {
                        out.insert(key, k.clone(), v.clone());
                    }
                }
                return Ok(V::Dict(Rc::new(RefCell::new(out))));
            }
            _ => {}
        }
        if let (Some(x), Some(y)) = (a.as_int(), b.as_int()) {
            let zero = || self.exception("ZeroDivisionError", "division by zero");
            // Towards minus infinity, as Python divides.
            let floor = |x: i64, y: i64| {
                let q = x.wrapping_div(y);
                if x % y != 0 && (x < 0) != (y < 0) { q - 1 } else { q }
            };
            let whole = match op {
                O::Add => x.checked_add(y),
                O::Sub => x.checked_sub(y),
                O::Mult => x.checked_mul(y),
                O::Div if y == 0 => return Err(zero()),
                O::Div => return Ok(V::Float(x as f64 / y as f64)),
                O::FloorDiv | O::Mod if y == 0 => return Err(zero()),
                O::FloorDiv => Some(floor(x, y)),
                O::Mod => Some(x.wrapping_sub(floor(x, y).wrapping_mul(y))),
                O::Pow if y < 0 => return Ok(V::Float((x as f64).powf(y as f64))),
                O::Pow => u32::try_from(y).ok().and_then(|y| x.checked_pow(y)),
                O::BitAnd => Some(x & y),
                O::BitOr => Some(x | y),
                O::BitXor => Some(x ^ y),
                O::LShift => u32::try_from(y).ok().and_then(|y| x.checked_shl(y)),
                O::RShift => Some(x >> y.clamp(0, 63)),
                O::MatMult => None,
            };
            let logic = matches!(op, O::BitAnd | O::BitOr | O::BitXor);
            return match whole {
                Some(v) if logic && matches!((a, b), (V::Bool(_), V::Bool(_))) => Ok(V::Bool(v != 0)),
                Some(v) => Ok(V::Int(v)),
                None => self.error("OverflowError", "number too large"),
            };
        }
        if let (Some(x), Some(y)) = (a.as_float(), b.as_float()) {
            if y == 0.0 && matches!(op, O::Div | O::FloorDiv | O::Mod) {
                return self.error("ZeroDivisionError", "float division by zero");
            }
            return Ok(V::Float(match op {
                O::Add => x + y,
                O::Sub => x - y,
                O::Mult => x * y,
                O::Div => x / y,
                O::FloorDiv => (x / y).floor(),
                O::Mod => x - y * (x / y).floor(),
                O::Pow => x.powf(y),
                _ => return self.error("TypeError", "unsupported operand types for floats"),
            }));
        }
        let names = match op {
            O::Add => ["__add__", "__radd__"],
            O::Sub => ["__sub__", "__rsub__"],
            O::Mult => ["__mul__", "__rmul__"],
            O::Div => ["__truediv__", "__rtruediv__"],
            O::MatMult => ["__matmul__", "__rmatmul__"],
            O::BitOr => ["__or__", "__ror__"],
            O::BitAnd => ["__and__", "__rand__"],
            _ => ["", ""],
        };
        for (object, name, other) in [(a, names[0], b), (b, names[1], a)] {
            let f = match object {
                Value::Object(_) => self.find_attribute(object, &name.into())?,
                _ => self.special(object, name)?,
            };
            if let Some(f) = f {
                return self.call(&f, std::slice::from_ref(other), &[]);
            }
        }
        self.error(
            "TypeError",
            format!("unsupported operand type(s) for {op:?}: '{}' and '{}'", a.type_name(), b.type_name()),
        )
    }

    /// `isinstance`.
    pub fn is_instance(&mut self, v: &Value, kind: &Value) -> Res<bool> {
        match kind {
            Value::Tuple(all) => {
                for k in all.iter() {
                    if self.is_instance(v, k)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            Value::Class(c) => Ok(match v {
                Value::Instance(i) => i.class.is_subclass(c),
                Value::Object(o) => o.is_a(c),
                Value::Bool(_) => matches!(&*c.name, "bool" | "int" | "object"),
                v => *c.name == *v.type_name() || &*c.name == "object",
            }),
            _ => self.error("TypeError", "isinstance() arg 2 must be a type or a tuple of types"),
        }
    }
}

pub(crate) fn constant(c: &Const) -> Value {
    match c {
        Const::None => Value::None,
        Const::True => Value::Bool(true),
        Const::False => Value::Bool(false),
        Const::Ellipsis => Value::Ellipsis,
        Const::Int(v) => Value::Int(*v),
        Const::Float(v) => Value::Float(*v),
        Const::Str(s) => Value::Str(s.clone()),
        Const::Bytes(b) => Value::Bytes(b.clone()),
    }
}

/// A place in a list; negative ones count from its end.
pub(crate) fn index(at: i64, len: usize) -> Option<usize> {
    let at = if at < 0 { at + len as i64 } else { at };
    usize::try_from(at).ok().filter(|i| *i < len)
}

fn slice(object: &Value, s: &[Option<i64>; 3]) -> Value {
    let step = s[2].unwrap_or(1);
    let pick = |len: usize| -> Vec<usize> {
        let len = len as i64;
        let place = |v: Option<i64>, other: i64, low: i64, high: i64| {
            v.map_or(other, |v| if v < 0 { v + len } else { v }).clamp(low, high)
        };
        let mut out = Vec::new();
        if step > 0 {
            let (mut at, to) = (place(s[0], 0, 0, len), place(s[1], len, 0, len));
            while at < to {
                out.push(at as usize);
                at += step;
            }
        } else if step < 0 {
            let (mut at, to) = (place(s[0], len - 1, -1, len - 1), s[1].map_or(-1, |_| place(s[1], -1, -1, len - 1)));
            while at > to {
                out.push(at as usize);
                at += step;
            }
        }
        out
    };
    let from = |items: &[Value]| -> Vec<Value> {
        pick(items.len()).into_iter().filter_map(|i| items.get(i).cloned()).collect()
    };
    match object {
        Value::Str(s) => {
            let chars: Vec<char> = s.chars().collect();
            Value::str(&pick(chars.len()).into_iter().filter_map(|i| chars.get(i)).collect::<String>())
        }
        Value::Tuple(t) => Value::tuple(from(t)),
        Value::List(l) => Value::list(from(&l.borrow())),
        other => other.clone(),
    }
}

/// The object a value is, if it is one of the program's.
#[must_use]
pub fn object(o: impl Object + 'static) -> Value {
    Value::Object(Rc::new(o))
}

impl Interp {
    /// The next value of an iterator, if it is one: `Some(None)` at its end.
    pub fn advance(&mut self, v: &Value) -> Res<Option<Option<Value>>> {
        match v {
            Value::Iter(i) => Ok(Some(i.borrow_mut().pop())),
            Value::Object(o) => match Generator::of(o) {
                Some(g) => g.next(self, Value::None).map(Some),
                None => Ok(None),
            },
            _ => Ok(None),
        }
    }
}
