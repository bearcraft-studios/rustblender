// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Runs the Python scripts that describe headers, menus and panels.
//!
//! In Blender the interface is written in Python (`scripts/startup/bl_ui`) and run by CPython on
//! every redraw. Add-ons need CPython too, some day. The interface's own scripts use only a
//! small part of the language, so this crate reads them as they are and runs them itself: no C
//! code, nothing to unpack, and the same on every system.
//!
//! - [`parse`] makes the same trees CPython's `ast` module makes.
//! - [`Interp`] runs them. What scripts work with besides Python's own values are [`Object`]s of
//!   the program.

pub mod ast;
mod builtins;
mod interp;
mod lexer;
mod parser;
mod value;

pub use builtins::{parameter_names, to_str};
pub use interp::{Interp, Loader, PyError, Res, Source, object};
pub use lexer::SyntaxError;
pub use parser::parse;
pub use value::{
    Body, Class, Dict, Func, Instance, Key, Kwargs, Missing, Module, Native, Object, Scope, Value, float_repr,
};
