// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! The newer compiler of BSL: a port of `source/blender/gpu/shader_tool/bsl` (v5.3.1), one module per file.

pub mod codegen;
pub mod codegen_class;
pub mod constexpr;
pub mod constructor;
pub mod diagnostic;
pub mod grammar;
pub mod operator;
pub mod resource;
pub mod source_location;
pub mod symbol;
pub mod symbol_class;
pub mod symbol_function;
pub mod symbol_scope;
pub mod symbol_table;
pub mod symbol_template;
pub mod symbol_variable;
pub mod type_checker;
