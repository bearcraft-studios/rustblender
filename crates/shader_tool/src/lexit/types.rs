// SPDX-FileCopyrightText: 2026 Clement Foucault
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: MIT
//
// Ported from source/blender/gpu/shader_tool/lexit/types.hh (v5.3.1).

//! Character classes and token types. Both are bytes in the original, and any character may stand as a token's
//! type, so they are byte newtypes with named constants here, not closed enums.
#![allow(non_upper_case_globals)]

/// `lexit::CharClass`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct CharClass(pub u8);

impl CharClass {
    /// Will decay into single char token.
    pub const None: CharClass = CharClass(0);
    /// Will decay into single char of the token.
    pub const Separator: CharClass = CharClass(1 << 1);
    /// Will decay into the first char of the token.
    pub const MultiTok: CharClass = CharClass(1 << 2);
    pub const WhiteSpace: CharClass = CharClass(1 << 3);
    /// Will decay into Word. Can start an identifier.
    pub const Alpha: CharClass = CharClass(b'A');
    /// Will decay into Number. Can continue an identifier.
    pub const Numeric: CharClass = CharClass(b'1');
    /// These classes will merge characters together.
    pub const CanMerge: CharClass = CharClass(b'A' | b'1' | (1 << 2) | (1 << 3));
    /// Classes above this value will cast to TokenType instead of using the character.
    pub const ClassToTypeThreshold: CharClass = CharClass(b'1' - 1);
}

/// `lexit::TokenType`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, PartialOrd, Ord)]
pub struct TokenType(pub u8);

macro_rules! token_types {
    ($($name:ident = $value:expr,)*) => {
        impl TokenType {
            $(pub const $name: TokenType = TokenType($value);)*
        }
    };
}

token_types! {
    Invalid = 0,
    Word = b'A',
    Number = b'1',
    NewLine = b'\n',
    Space = b' ',
    Dot = b'.',
    Hash = b'#',
    Ampersand = b'&',
    DoubleQuote = b'"',
    SingleQuote = b'\'',
    ParOpen = b'(',
    ParClose = b')',
    BracketOpen = b'{',
    BracketClose = b'}',
    SquareOpen = b'[',
    SquareClose = b']',
    AngleOpen = b'<',
    AngleClose = b'>',
    Assign = b'=',
    SemiColon = b';',
    Question = b'?',
    Not = b'!',
    Colon = b':',
    Comma = b',',
    Star = b'*',
    Plus = b'+',
    Minus = b'-',
    Divide = b'/',
    Tilde = b'~',
    Caret = b'^',
    Pipe = b'|',
    Percent = b'%',
    Backslash = b'\\',
    // Mark end of stream.
    EndOfFile = 0,
    // --- Keywords ---
    LogicalAnd = b'a',
    Break = b'b',
    Typename = b'B',
    Const = b'c',
    Constexpr = b'C',
    Do = b'd',
    Decrement = b'D',
    NotEqual = b'e',
    Equal = b'E',
    For = b'f',
    While = b'F',
    LogicalOr = b'g',
    GEqual = b'G',
    Switch = b'h',
    Case = b'H',
    If = b'i',
    Else = b'I',
    Elif = b'j',
    Endif = b'J',
    Ifdef = b'k',
    Ifndef = b'K',
    Inline = b'l',
    LEqual = b'L',
    Static = b'm',
    Enum = b'M',
    Namespace = b'n',
    Define = b'N',
    Union = b'o',
    Continue = b'O',
    Line = b'p',
    Increment = b'P',
    Pragma = b'q',
    DoubleHash = b'Q',
    Return = b'r',
    Struct = b's',
    Class = b'S',
    Template = b't',
    This = b'T',
    Using = b'u',
    Undef = b'U',
    Private = b'v',
    Public = b'V',
    LShift = b'w',
    RShift = b'W',
    Default = b'y',
    TemplateOpen = b'Y',
    TemplateClose = b'z',
    Comment = b'Z',
    AssignAdd = b'0',
    AssignSub = b'2',
    AssignMul = b'3',
    AssignDiv = b'4',
    AssignLShift = b'5',
    AssignRShift = b'6',
    // Aliases.
    Multiply = b'*',
    And = b'&',
    Or = b'|',
    Xor = b'^',
    GThan = b'>',
    LThan = b'<',
    BitwiseNot = b'~',
    Modulo = b'%',
    String = b'"',
    Slash = b'/',
}

/// Unique identifier to a word token.
pub type TokenAtom = u16;
