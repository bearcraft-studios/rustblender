// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The interface's scripts as they are in the program: those of `assets/scripts`, unchanged.

use python::Source;

/// Every script: its module's name, whether it is a package, and its text (written by `build.rs`).
static SCRIPTS: &[(&str, bool, &str)] = include!(concat!(env!("OUT_DIR"), "/scripts.rs"));

/// A script by the name it is imported with.
#[must_use]
pub fn find(module: &str) -> Option<Source> {
    let i = SCRIPTS.binary_search_by(|s| s.0.cmp(module)).ok()?;
    SCRIPTS.get(i).map(|s| Source { text: s.2.to_owned(), is_package: s.1 })
}
