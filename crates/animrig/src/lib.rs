// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Changing animation, after the original's `source/blender/animrig`: keys put into F-Curves with
//! all the options there are, removed and baked, on F-Curves alone and through the Action of an
//! ID.
//!
//! The Actions themselves (slots, layers, strips, channelbags) are in [`blenkernel::action`]: the
//! animation system evaluates them, and crates can't need each other both ways.

pub mod bone_collections;
pub mod fcurve;
pub mod keyframing;
pub mod names;
