// SPDX-FileCopyrightText: 2025 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/enums.hh (v5.3.1).

//! The languages the tool reads and writes, and the kinds of scope of the token stream.

/// `shader::Language`.
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Language {
    #[default]
    UNKNOWN = 0,
    /// Shared header.
    CPP,
    /// Metal Shading Language.
    MSL,
    /// OpenGL Shading Language.
    GLSL,
    /// Blender Shading Language.
    BSL,
    /// Legacy Create Info files.
    INFO,
    /// Same as GLSL but enable partial C++ feature support like template, references, include system, etc ...
    BLENDER_GLSL,
    /// Output Intermediate Language.
    IL,
}

/// `parser::ScopeType`. Its value is an ASCII letter, so scopes can be read and tested as a string.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, PartialOrd, Ord)]
#[repr(u8)]
pub enum ScopeType {
    #[default]
    Invalid = 0,
    Global = b'G',
    Namespace = b'N',
    Struct = b'S',
    Function = b'F',
    LoopArgs = b'l',
    LoopBody = b'p',
    SwitchArg = b'w',
    SwitchBody = b'W',
    FunctionArgs = b'f',
    FunctionCall = b'c',
    Template = b'T',
    TemplateArg = b't',
    Subscript = b'A',
    Preprocessor = b'P',
    Assignment = b'a',
    Attributes = b'B',
    Attribute = b'b',
    /// Added scope inside function body.
    Local = b'L',
    /// Added scope inside FunctionArgs.
    FunctionArg = b'g',
    /// Added scope inside FunctionCall.
    FunctionParam = b'm',
    /// Added scope inside LoopArgs.
    LoopArg = b'r',

    Statement = b's',
    Separator = b'o',
}

/// Undetermined.
#[allow(non_upper_case_globals)]
impl ScopeType {
    pub const Angle: ScopeType = ScopeType::Template;
    pub const Bracket: ScopeType = ScopeType::Local;
    pub const Parenthesis: ScopeType = ScopeType::FunctionArgs;
    pub const Square: ScopeType = ScopeType::Subscript;
}

impl ScopeType {
    /// The letter the scope stands as in `ParserBase::scope_types_str`.
    pub fn as_char(self) -> char {
        self as u8 as char
    }
}
