// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The modules scripts import: `bpy` and its inner ones, and as much of Python's own library as
//! the interface's scripts ask for.
//!
//! A name that is asked for and isn't here gives a class nothing is an instance of and that can't
//! be made: scripts that only compare types go on, others get a `NotImplementedError` with the name.

use crate::session::{Session, plain_class};
use python::{Interp, Kwargs, Module, Object, Res, Value, object};
use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

type Text = Rc<str>;

/// A property a script defines (`bpy.props`), until types can get new ones.
pub struct Deferred {
    pub keywords: Vec<(Text, Value)>,
}

impl Object for Deferred {
    fn type_name(&self) -> Text {
        "_PropertyDeferred".into()
    }

    fn get(&self, _py: &mut Interp, name: &Text) -> Res<Option<Value>> {
        Ok(self.keywords.iter().find(|k| k.0 == *name).map(|k| k.1.clone()))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// `bpy.ops` and the operators in it.
struct Ops {
    s: Rc<Session>,
    path: String,
}

impl Object for Ops {
    fn type_name(&self) -> Text {
        "BPyOps".into()
    }

    fn get(&self, py: &mut Interp, name: &Text) -> Res<Option<Value>> {
        if !self.path.contains('.') {
            let path = if self.path.is_empty() { name.to_string() } else { format!("{}.{name}", self.path) };
            return Ok(Some(object(Ops { s: self.s.clone(), path })));
        }
        let (s, path) = (self.s.clone(), self.path.clone());
        Ok(Some(match &**name {
            "poll" => Value::native("poll", move |py, _, _| s.operator_applies(py, &path).map(Value::Bool)),
            "idname" | "idname_py" => Value::native(name, move |_, _, _| Ok(Value::str(&path))),
            _ => return py.error("NotImplementedError", format!("bpy.ops.{path}.{name}")),
        }))
    }

    fn call(&self, py: &mut Interp, _args: &[Value], _kwargs: Kwargs<'_>) -> Res<Value> {
        py.error("NotImplementedError", format!("bpy.ops.{}()", self.path))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// `bpy.app.translations.contexts`: each is its own name until texts are translated.
struct Contexts;

impl Object for Contexts {
    fn type_name(&self) -> Text {
        "bpy_app_translations_contexts".into()
    }

    fn get(&self, _py: &mut Interp, name: &Text) -> Res<Option<Value>> {
        Ok(Some(Value::Str(name.clone())))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// `bpy.app.build_options`: what this program has of Blender's optional parts.
struct Options;

impl Object for Options {
    fn type_name(&self) -> Text {
        "bpy_app_build_options".into()
    }

    fn get(&self, _py: &mut Interp, _name: &Text) -> Res<Option<Value>> {
        // The official build has them all, and its interface shows them.
        Ok(Some(Value::Bool(true)))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// `with operator_context(layout, 'EXEC_DEFAULT')` (`_bl_ui_utils/layout.py`, whose generator this
/// interpreter would run to its end at once).
struct OperatorContext {
    layout: Value,
    wanted: Value,
    before: RefCell<Value>,
}

impl Object for OperatorContext {
    fn type_name(&self) -> Text {
        "_GeneratorContextManager".into()
    }

    fn get(&self, _py: &mut Interp, name: &Text) -> Res<Option<Value>> {
        let (layout, wanted, before) = (self.layout.clone(), self.wanted.clone(), self.before.borrow().clone());
        let set = move |py: &mut Interp, v: &Value| py.set_attribute(&layout, &"operator_context".into(), v.clone());
        Ok(Some(match &**name {
            "__enter__" => Value::native("__enter__", move |py, _, _| set(py, &wanted).map(|()| Value::None)),
            "__exit__" => Value::native("__exit__", move |py, _, _| set(py, &before).map(|()| Value::Bool(false))),
            _ => return Ok(None),
        }))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// A class that can't be made, in place of something that isn't here.
fn absent(module: &str, name: &str) -> Value {
    let class = plain_class(name, module, None);
    let full = format!("{module}.{name}");
    class.set(
        &"__new__".into(),
        Value::StaticMethod(Rc::new(Value::native("__new__", move |py, _, _| {
            py.error("NotImplementedError", full.clone())
        }))),
    );
    Value::Class(class)
}

fn module(py: &mut Interp, name: &str, package: bool) -> Rc<Module> {
    let m = Module::new(name, package);
    m.set("__name__", Value::str(name));
    py.add_module(&m);
    if let Some((parent, last)) = name.rsplit_once('.')
        && let Some(Value::Module(p)) = py.modules.get(parent)
    {
        p.set(last, Value::Module(m.clone()));
    }
    let own = name.to_owned();
    *m.missing.borrow_mut() = Some(Rc::new(move |_: &mut Interp, n: &Text| -> Res<Option<Value>> {
        Ok(if n.starts_with("__") { None } else { Some(absent(&own, n)) })
    }));
    m
}

fn number(py: &Interp, args: &[Value], i: usize) -> Res<f64> {
    match args.get(i).and_then(Value::as_float) {
        Some(v) => Ok(v),
        None => py.error("TypeError", "must be real number"),
    }
}

fn word(args: &[Value], i: usize) -> String {
    args.get(i).and_then(Value::as_str).unwrap_or_default().to_owned()
}

/// Gives what it is given first.
fn same(name: &str) -> Value {
    Value::native(name, |_, args, _| Ok(args.first().cloned().unwrap_or(Value::None)))
}

/// `fnmatch.fnmatchcase`.
fn matches(pattern: &[char], text: &[char]) -> bool {
    match pattern.split_first() {
        None => text.is_empty(),
        Some((&'*', rest)) => (0..=text.len()).any(|i| matches(rest, text.get(i..).unwrap_or_default())),
        Some((&'?', rest)) => text.split_first().is_some_and(|(_, t)| matches(rest, t)),
        Some((c, rest)) => text.split_first().is_some_and(|(d, t)| c == d && matches(rest, t)),
    }
}

pub fn install(py: &mut Interp, s: &Rc<Session>) {
    standard(py);
    blender(py, s);
}

pub(crate) fn standard(py: &mut Interp) {
    for (name, package) in [
        ("contextlib", false),
        ("typing", false),
        ("types", false),
        ("dataclasses", false),
        ("functools", false),
        ("itertools", false),
        ("traceback", false),
        ("platform", false),
        ("time", false),
        ("string", false),
        ("struct", false),
        ("pathlib", false),
        ("textwrap", false),
        ("importlib", true),
        ("re", false),
        ("mathutils", true),
        ("idprop", true),
        ("idprop.types", false),
        ("gpu", true),
        ("gpu_extras", true),
        ("gpu_extras.presets", false),
        ("addon_utils", false),
    ] {
        module(py, name, package);
    }

    let m = module(py, "abc", false);
    m.set("ABCMeta", Value::Class(plain_class("ABCMeta", "abc", None)));
    m.set("abstractmethod", same("abstractmethod"));

    let m = module(py, "math", false);
    m.set("pi", Value::Float(std::f64::consts::PI));
    m.set("tau", Value::Float(std::f64::consts::TAU));
    m.set("inf", Value::Float(f64::INFINITY));
    for (name, f) in [
        ("sqrt", f64::sqrt as fn(f64) -> f64),
        ("sin", f64::sin),
        ("cos", f64::cos),
        ("tan", f64::tan),
        ("atan", f64::atan),
        ("degrees", f64::to_degrees),
        ("radians", f64::to_radians),
        ("fabs", f64::abs),
        ("log10", f64::log10),
    ] {
        m.function(name, move |py, args, _| Ok(Value::Float(f(number(py, args, 0)?))));
    }
    for (name, f) in [("floor", f64::floor as fn(f64) -> f64), ("ceil", f64::ceil), ("trunc", f64::trunc)] {
        m.function(name, move |py, args, _| Ok(Value::Int(f(number(py, args, 0)?) as i64)));
    }
    m.function("isclose", |py, args, kwargs| {
        let (a, b) = (number(py, args, 0)?, number(py, args, 1)?);
        let given = |n: &str, other| kwargs.iter().find(|k| &*k.0 == n).and_then(|k| k.1.as_float()).unwrap_or(other);
        let (relative, absolute) = (given("rel_tol", 1e-9), given("abs_tol", 0.0));
        Ok(Value::Bool(a == b || (a - b).abs() <= (relative * a.abs().max(b.abs())).max(absolute)))
    });

    let sys = module(py, "sys", false);
    sys.set(
        "platform",
        Value::str(if cfg!(windows) {
            "win32"
        } else if cfg!(target_os = "macos") {
            "darwin"
        } else {
            "linux"
        }),
    );
    sys.set("version_info", Value::tuple(vec![Value::Int(3), Value::Int(13), Value::Int(0)]));
    sys.set("modules", Value::Dict(Rc::default()));

    let os = module(py, "os", true);
    os.set("sep", Value::str("/"));
    let path = module(py, "os.path", false);
    path.function("basename", |_, args, _| {
        let p = word(args, 0);
        Ok(Value::str(p.rsplit(['/', '\\']).next().unwrap_or_default()))
    });
    path.function("dirname", |_, args, _| {
        let p = word(args, 0);
        Ok(Value::str(p.rsplit_once(['/', '\\']).map_or("", |s| s.0)))
    });
    path.function("splitext", |_, args, _| {
        let p = word(args, 0);
        let at = p.rfind('.').filter(|i| *i > p.rfind(['/', '\\']).map_or(0, |i| i + 1)).unwrap_or(p.len());
        let (a, b) = p.split_at(at);
        Ok(Value::tuple(vec![Value::str(a), Value::str(b)]))
    });
    path.function("join", |_, args, _| {
        let all: Vec<_> = args.iter().filter_map(Value::as_str).collect();
        Ok(Value::str(&all.join("/")))
    });
    for name in ["exists", "isdir", "isfile"] {
        // Scripts of the interface only ask for files the user may have; there are none yet.
        path.function(name, |_, _, _| Ok(Value::Bool(false)));
    }

    let f = module(py, "fnmatch", false);
    f.function("fnmatchcase", |_, args, _| {
        let (text, pattern): (Vec<_>, Vec<_>) = (word(args, 0).chars().collect(), word(args, 1).chars().collect());
        Ok(Value::Bool(matches(&pattern, &text)))
    });

    let c = module(py, "copy", false);
    c.function("copy", |py, args, _| {
        let v = args.first().cloned().unwrap_or(Value::None);
        match &v {
            Value::List(_) => py.iterate(&v).map(Value::list),
            Value::Dict(_) | Value::Set(_) => py.call_method(&v, "copy", &[]),
            _ => Ok(v),
        }
    });

    let c = module(py, "collections", true);
    module(py, "collections.abc", false);
    // `namedtuple("Name", ("a", "b"))`: a class whose objects have their values as attributes, in
    // order, and can be gone through.
    c.function("namedtuple", |py, args, kwargs| {
        let name = word(args, 0);
        let fields = args.get(1).cloned().unwrap_or(Value::None);
        let fields: Vec<Text> = match fields.as_str() {
            Some(s) => s.split([' ', ',']).filter(|s| !s.is_empty()).map(Into::into).collect(),
            None => py.iterate(&fields)?.iter().filter_map(|f| f.as_str().map(Into::into)).collect(),
        };
        let mut defaults = Vec::new();
        if let Some(d) = kwargs.iter().find(|k| &*k.0 == "defaults") {
            defaults = py.iterate(&d.1)?;
        }
        let class = plain_class(&name, "collections", None);
        class.set(&"_fields".into(), Value::tuple(fields.iter().map(|f| Value::Str(f.clone())).collect()));
        let (f, what) = (fields.clone(), name);
        class.set(
            &"__init__".into(),
            Value::native_method("__init__", move |py, args, kwargs| {
                let me = args.first().cloned().unwrap_or(Value::None);
                let without = f.len().saturating_sub(defaults.len());
                for (i, name) in f.iter().enumerate() {
                    let named = kwargs.iter().find(|k| k.0 == *name).map(|k| &k.1);
                    let value =
                        args.get(i + 1).or(named).or_else(|| i.checked_sub(without).and_then(|d| defaults.get(d)));
                    let Some(v) = value else {
                        return py.error("TypeError", format!("{what}() missing required argument: '{name}'"));
                    };
                    py.set_attribute(&me, name, v.clone())?;
                }
                Ok(Value::None)
            }),
        );
        let f = fields.clone();
        class.set(
            &"__iter__".into(),
            Value::native_method("__iter__", move |py, args, _| {
                let me = args.first().cloned().unwrap_or(Value::None);
                Ok(Value::iter(f.iter().map(|n| py.attribute(&me, n)).collect::<Res<_>>()?))
            }),
        );
        let f = fields.clone();
        class.set(
            &"__getitem__".into(),
            Value::native_method("__getitem__", move |py, args, _| {
                let me = args.first().cloned().unwrap_or(Value::None);
                let all = f.iter().map(|n| py.attribute(&me, n)).collect::<Res<Vec<_>>>()?;
                py.item(&Value::tuple(all), args.get(1).unwrap_or(&Value::None))
            }),
        );
        let f = fields;
        class.set(
            &"_replace".into(),
            Value::native_method("_replace", move |py, args, kwargs| {
                let me = args.first().cloned().unwrap_or(Value::None);
                let Value::Instance(i) = &me else { return Ok(Value::None) };
                let all = f.iter().map(|n| Ok((n.clone(), py.attribute(&me, n)?))).collect::<Res<Vec<_>>>()?;
                let new = all.into_iter().map(|(n, v)| {
                    let given = kwargs.iter().find(|k| k.0 == n).map(|k| k.1.clone());
                    (n, given.unwrap_or(v))
                });
                py.construct(&i.class, &[], &new.collect::<Vec<_>>())
            }),
        );
        Ok(Value::Class(class))
    });
    c.function("OrderedDict", |_, _, _| Ok(Value::Dict(Rc::default())));
}

#[allow(clippy::too_many_lines)]
fn blender(py: &mut Interp, s: &Rc<Session>) {
    let bpy = module(py, "bpy", true);
    let hidden = module(py, "_bpy", true);
    let types = module(py, "bpy.types", false);
    hidden.set("types", Value::Module(types.clone()));
    // The add-on that is being loaded, whose additions to menus are marked with its name.
    let owner = Rc::new(RefCell::new(Value::None));
    let set = owner.clone();
    hidden.function("_bl_owner_id_get", move |_, _, _| Ok(owner.borrow().clone()));
    hidden.function("_bl_owner_id_set", move |_, args, _| {
        *set.borrow_mut() = args.first().cloned().unwrap_or(Value::None);
        Ok(Value::None)
    });
    let session = s.clone();
    *types.missing.borrow_mut() = Some(Rc::new(move |_: &mut Interp, name: &Text| -> Res<Option<Value>> {
        if let Some(c) = session.registered_named(name) {
            return Ok(Some(Value::Class(c)));
        }
        match session.brna.struct_find(name) {
            Some(t) => Ok(Some(Value::Class(session.class_of(t)))),
            None => Ok(None),
        }
    }));
    types.set("bpy_struct", Value::Class(s.root_class()));
    for name in ["bpy_struct_meta_idprop", "bpy_prop_array", "bpy_prop_collection", "bpy_prop", "bpy_func"] {
        types.set(name, Value::Class(plain_class(name, "bpy_types", None)));
    }
    bpy.set("context", s.context_value());
    let data = s.read(|r| r.main_pointer_create()).unwrap_or_default();
    bpy.set("data", crate::object::pointer(s, data));
    bpy.set("ops", object(Ops { s: s.clone(), path: String::new() }));

    let props = module(py, "bpy.props", false);
    for kind in [
        "BoolProperty",
        "BoolVectorProperty",
        "IntProperty",
        "IntVectorProperty",
        "FloatProperty",
        "FloatVectorProperty",
        "StringProperty",
        "EnumProperty",
        "PointerProperty",
        "CollectionProperty",
    ] {
        props.function(kind, move |_, _, kwargs| Ok(object(Deferred { keywords: kwargs.to_vec() })));
    }

    let utils = module(py, "bpy.utils", true);
    let session = s.clone();
    utils.function("register_class", move |py, args, _| match args.first() {
        Some(Value::Class(c)) => session.register(py, c).map(|()| Value::None),
        _ => py.error("ValueError", "register_class(...): expected a class"),
    });
    let session = s.clone();
    utils.function("unregister_class", move |_, args, _| {
        if let Some(Value::Class(c)) = args.first() {
            session.unregister(c);
        }
        Ok(Value::None)
    });
    let session = s.clone();
    utils.function("register_classes_factory", move |py, args, kwargs| {
        let classes = args.first().or_else(|| kwargs.iter().find(|k| &*k.0 == "classes").map(|k| &k.1));
        let Some(classes) = classes.cloned() else {
            return py
                .error("TypeError", "register_classes_factory() missing 1 required positional argument: 'classes'");
        };
        // The classes are gone through when the functions are called, as they may be added to.
        let (all, to) = (classes.clone(), session.clone());
        let register = Value::native("register", move |py, _, _| {
            for c in py.iterate(&all)? {
                match &c {
                    Value::Class(c) => to.register(py, c)?,
                    _ => return py.error("ValueError", "register_class(...): expected a class"),
                }
            }
            Ok(Value::None)
        });
        let from = session.clone();
        let unregister = Value::native("unregister", move |py, _, _| {
            for c in py.iterate(&classes)?.iter().rev() {
                if let Value::Class(c) = c {
                    from.unregister(c);
                }
            }
            Ok(Value::None)
        });
        Ok(Value::tuple(vec![register, unregister]))
    });
    utils.function("escape_identifier", |_, args, _| Ok(Value::str(&rna::str_escape(&word(args, 0)))));
    utils.function("unescape_identifier", |_, args, _| Ok(Value::str(&word(args, 0).replace("\\\"", "\""))));
    for name in ["script_paths", "app_template_paths", "script_paths_pref", "preset_paths"] {
        utils.function(name, |_, _, _| Ok(Value::list(Vec::new())));
    }
    let session = s.clone();
    utils.function("smpte_from_frame", move |_, args, _| {
        // `bpy.utils.smpte_from_frame`, with the scene's frame rate.
        let frame = args.first().and_then(Value::as_float).unwrap_or(0.0);
        let rate = session.read(|r| {
            let Some(scene) = r.context.and_then(|c| c.scene) else { return Ok(24.0) };
            let s = r.main()?.dna::<dna::Scene>(scene)?;
            Ok(f64::from(s.r.frs_sec) / f64::from(s.r.frs_sec_base))
        });
        let rate = rate.unwrap_or(24.0);
        let seconds = frame.abs() / rate;
        let (h, m) = ((seconds / 3600.0) as i64, (seconds / 60.0) as i64 % 60);
        let sign = if frame < 0.0 { "-" } else { "" };
        Ok(Value::str(&format!("{sign}{h:02}:{m:02}:{:02}:{:02}", seconds as i64 % 60, (frame.abs() % rate) as i64)))
    });
    module(py, "bpy.utils.previews", false);
    // A name scripts make the tools' icons' files with.
    utils.function("system_resource", |_, _, kwargs| {
        Ok(kwargs.iter().find(|k| &*k.0 == "path").map_or_else(|| Value::str(""), |k| k.1.clone()))
    });
    let path = module(py, "bpy.path", false);
    path.function("basename", |_, args, _| {
        let p = word(args, 0);
        Ok(Value::str(p.rsplit(['/', '\\']).next().unwrap_or_default()))
    });
    path.function("display_name", |_, args, _| {
        // Words with capitals, without underscores and the file's ending.
        let name = word(args, 0);
        let name = name.rsplit_once('.').map_or(name.as_str(), |s| s.0).replace('_', " ");
        let up = |w: &str| {
            let mut c = w.chars();
            c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
        };
        let lower = name.chars().all(|c| !c.is_uppercase());
        Ok(Value::str(&if lower { name.split(' ').map(up).collect::<Vec<_>>().join(" ") } else { name }))
    });

    let app = module(py, "bpy.app", true);
    app.set("version", Value::tuple(vec![Value::Int(5), Value::Int(3), Value::Int(1)]));
    app.set("version_string", Value::str("5.3.1"));
    app.set("version_cycle", Value::str("release"));
    app.set("background", Value::Bool(false));
    app.set("debug", Value::Bool(false));
    app.set("debug_value", Value::Int(0));
    app.set("online_access", Value::Bool(false));
    app.set("online_access_override", Value::Bool(false));
    app.set("module", Value::Bool(false));
    app.set("factory_startup", Value::Bool(false));
    app.set("use_userpref_skip_save_on_exit", Value::Bool(false));
    app.set("build_options", object(Options));
    let icons = module(py, "bpy.app.icons", false);
    icons.function("new_triangles_from_file", |py, args, _| {
        let file = word(args, 0);
        let name = file.rsplit('/').next().unwrap_or_default();
        match blenfont::Icon::geometry(name.strip_suffix(".dat").unwrap_or(name)) {
            Some(i) => Ok(Value::Int(i64::from(i.0))),
            None => py.error("ValueError", format!("no icon {name}")),
        }
    });
    let handlers = module(py, "bpy.app.handlers", false);
    handlers.set("persistent", same("persistent"));
    for name in ["translation_update_post", "load_post", "load_factory_startup_post", "save_post"] {
        handlers.set(name, Value::list(Vec::new()));
    }
    let translations = module(py, "bpy.app.translations", false);
    translations.set("contexts", object(Contexts));
    for name in ["pgettext", "pgettext_iface", "pgettext_tip", "pgettext_rpt", "pgettext_data", "pgettext_n"] {
        translations.set(name, same(name));
    }

    module(py, "_bl_ui_utils", true);
    let layout = module(py, "_bl_ui_utils.layout", false);
    layout.function("operator_context", |py, args, _| {
        let layout = args.first().cloned().unwrap_or(Value::None);
        let before = py.attribute(&layout, &"operator_context".into())?;
        let wanted = args.get(1).cloned().unwrap_or(Value::None);
        Ok(object(OperatorContext { layout, wanted, before: RefCell::new(before) }))
    });
    // Operators written in Python come with the operators themselves.
    module(py, "bl_operators", true);
    module(py, "bl_operators.geometry_nodes", false);
    crate::msgbus::install(&module(py, "bpy.msgbus", false), s);
}
