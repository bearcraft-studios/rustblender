// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The shader tool: it lowers BSL, the C++-like shader language EEVEE and the material nodes are written in,
//! to plain GLSL (the original's own output, kept to the letter as the check) and to WGSL for wgpu.
//!
//! A port of `source/blender/gpu/shader_tool` (v5.3.1), one module per file of the original, in its order:
//! `lexit` (the lexer), the token and scope views and the intermediate form, the grammar and the tree, the
//! lowering steps, `bsl` (symbols, types and the code writer of the newer compiler) and `processor`, which runs them.

pub mod ast;
pub mod attribute;
pub mod bsl;
pub mod enum_;
pub mod enums;
pub mod expression;
pub mod flow_control;
pub mod function;
pub mod grammar;
pub mod intermediate;
pub mod lexit;
pub mod metadata;
pub mod namespace;
pub mod pratt_parser;
pub mod processor;
pub mod processor_legacy;
pub mod resource_table;
pub mod scope;
pub mod shader_tool;
pub mod string;
pub mod struct_;
pub mod template;
pub mod token;
pub mod token_stream;
pub mod union_;
pub mod utils;
