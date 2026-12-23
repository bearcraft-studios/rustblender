// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! The newer compiler of BSL: a port of `source/blender/gpu/shader_tool/bsl` (v5.3.1), one module per file.

pub mod constexpr;
pub mod diagnostic;
pub mod grammar;
pub mod source_location;
