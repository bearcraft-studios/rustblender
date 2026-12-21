// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! The Bezier handle calculation of curves and F-curves, below blenloader so that the loader's
//! upgrades can use it (parts of blenkernel's `curve.cc` and `fcurve.cc`).

pub mod consts;
pub mod curve;
pub mod fcurve_handles;
