// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The parser and the interpreter against CPython: the trees of all the interface's scripts
//! (`tools/dump_ast.py`), and what a program that uses the language widely prints.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use python::{Interp, Module, Value, ast::dump, parse};
use std::path::{Path, PathBuf};

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data").join(name)
}

#[test]
fn trees_are_cpythons() {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/scripts/startup/bl_ui");
    let mut wrong = Vec::new();
    let expected = std::fs::read_to_string(data("trees.txt")).unwrap();
    for line in expected.lines() {
        let (name, crc) = line.rsplit_once(' ').unwrap();
        let source = std::fs::read_to_string(scripts.join(name)).unwrap();
        match parse(&source) {
            Ok(body) => {
                let mut c = flate2::Crc::new();
                c.update(dump(&body).as_bytes());
                if c.sum().to_string() != crc {
                    wrong.push(format!("{name}: another tree"));
                }
            }
            Err(e) => wrong.push(format!("{name}: {e}")),
        }
    }
    assert!(wrong.is_empty(), "{} of {} differ:\n{}", wrong.len(), expected.lines().count(), wrong.join("\n"));
}

fn interpreter() -> Interp {
    let mut py = Interp::new(Box::new(|_| None));
    let math = Module::new("math", false);
    math.set("pi", Value::Float(std::f64::consts::PI));
    let number = |v: &[Value]| v[0].as_float().unwrap();
    math.function("sqrt", move |_, a, _| Ok(Value::Float(number(a).sqrt())));
    math.function("floor", move |_, a, _| Ok(Value::Int(number(a).floor() as i64)));
    math.function("degrees", move |_, a, _| Ok(Value::Float(number(a).to_degrees())));
    py.add_module(&math);
    py
}

#[test]
fn the_language_is_cpythons() {
    let mut py = interpreter();
    py.printed = Some(Vec::new());
    let source = std::fs::read_to_string(data("language.py")).unwrap();
    let result = py.run("language", &source, false).map(|_| ());
    let printed = py.printed.take().unwrap().join("\n") + "\n";
    let expected = std::fs::read_to_string(data("language.txt")).unwrap();
    for (ours, theirs) in printed.lines().zip(expected.lines()) {
        assert_eq!(ours, theirs);
    }
    result.unwrap();
    assert_eq!(printed, expected);
}

#[test]
fn errors_say_where() {
    let mut py = interpreter();
    let e = py.run("m", "def f():\n    g()\n\n\ndef g():\n    return nope\n\n\nf()\n", false).map(|_| ()).unwrap_err();
    assert_eq!(
        e.to_string(),
        "NameError: name 'nope' is not defined\n  in g, m line 6\n  in f, m line 2\n  in <module>, m line 9"
    );
    let e = py.run("deep", "def f():\n    f()\n\n\nf()\n", false).map(|_| ()).unwrap_err();
    assert_eq!(&*e.kind(), "RecursionError");
}

#[test]
fn a_package_loads_the_modules_it_lists() {
    // As `bl_ui/__init__.py` does it, with keywords and while the package itself is being loaded.
    let mut py = Interp::new(Box::new(|name| {
        let (text, is_package) = match name {
            "p" => ("__import__(name=__name__, fromlist=['a', 'b'])\nd = globals()\nsum = d['a'].n + d['b'].n\n", true),
            "p.a" => ("n = 1\n", false),
            "p.b" => ("n = 2\n", false),
            _ => return None,
        };
        Some(python::Source { text: text.into(), is_package })
    }));
    py.printed = Some(Vec::new());
    let source = "import p\nprint(p.sum, __import__('p', None, None, ['a']).a.n, __import__('p.a').sum)\n";
    py.run("m", source, false).map(|_| ()).unwrap();
    assert_eq!(py.printed.take().unwrap(), ["3 1 3"]);
}

#[test]
fn native_methods_know_their_object() {
    let mut py = interpreter();
    py.printed = Some(Vec::new());
    let m = Module::new("n", false);
    m.set("method", Value::native_method("method", |py, args, _| py.attribute(&args[0], &"x".into())));
    m.set("plain", Value::native("plain", |_, args, _| Ok(Value::Int(args.len() as i64))));
    py.add_module(&m);
    let source =
        "import n\nclass A:\n    x = 5\n    m = n.method\n    p = n.plain\nprint(A().m(), A().p(), A().p(1))\n";
    py.run("m", source, false).map(|_| ()).unwrap();
    assert_eq!(py.printed.take().unwrap(), ["5 0 1"]);
}
