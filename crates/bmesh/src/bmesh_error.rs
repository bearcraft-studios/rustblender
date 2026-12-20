// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/intern/bmesh_error.hh (v5.3.1).

//! What operators report when they can't do their work.

/// `eBMOpErrorLevel`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorLevel {
    /// Nothing was done: the input isn't enough.
    Cancel = 0,
    /// Some of it failed; the mesh can be used.
    Warn = 1,
    /// The mesh shouldn't be used.
    Fatal = 2,
}

/// `BMOpError`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BMOpError {
    /// The operator's name.
    pub op: &'static str,
    pub level: ErrorLevel,
    pub msg: String,
}
