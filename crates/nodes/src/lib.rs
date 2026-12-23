// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The node types and how trees of them are evaluated, laid out as the original's
//! `source/blender/nodes`: `intern` is what the kinds of tree share, `shader` the shader nodes.
//! The trees themselves are in `blenkernel::node`.

pub mod intern;
pub mod shader;
