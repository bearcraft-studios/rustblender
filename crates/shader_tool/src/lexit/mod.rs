// SPDX-FileCopyrightText: 2026 Clement Foucault
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: MIT
//
// Ported from source/blender/gpu/shader_tool/lexit/lexit.hh (v5.3.1).

//! The lexer: a text cut into tokens kept as parallel arrays (type, offsets, length, atom), and `Token`, a view of
//! one of them. The original's `TokenMut` is `TokenBuffer::set_type` and `set_atom` here, and its aligned arrays
//! are plain vectors. The buffer owns its text (the original points into its caller's).

pub mod identifier;
#[allow(clippy::module_inception)]
mod lexit;
pub mod tables;
pub mod types;

pub use types::{CharClass, TokenAtom, TokenType};

/// `lexit::Token`: one token of a buffer. Out of range it is the end-of-file token, which is the invalid one.
#[derive(Clone, Copy, Debug)]
pub struct Token<'a> {
    pub buf: &'a TokenBuffer,
    pub index: i32,
    /// General purpose flag.
    pub flag: i32,
}

impl<'a> Token<'a> {
    pub fn new(buf: &'a TokenBuffer, index: i32) -> Self {
        // Set to Invalid / EndOfFile token if out of range.
        let size = buf.size as i32;
        Token { buf, index: if index < 0 || index > size { size } else { index }, flag: 0 }
    }

    /// Invalid token that can still be compared with other tokens.
    pub fn invalid(buf: &'a TokenBuffer) -> Self {
        Token::new(buf, buf.size as i32)
    }

    pub fn is_valid(&self) -> bool {
        self.type_() != TokenType::EndOfFile
    }

    pub fn is_invalid(&self) -> bool {
        self.type_() == TokenType::EndOfFile
    }

    /// `Token::type`.
    pub fn type_(&self) -> TokenType {
        self.buf.types.get(self.index as usize).copied().unwrap_or(TokenType::EndOfFile)
    }

    pub fn atom(&self) -> TokenAtom {
        self.buf.atoms.get(self.index as usize).copied().unwrap_or(0)
    }

    pub fn str(&self) -> &'a str {
        let i = self.index as usize;
        self.buf.slice(self.buf.offset(i), self.buf.offset_end(i))
    }

    pub fn str_with_whitespace(&self) -> &'a str {
        let i = self.index as usize;
        self.buf.slice(self.buf.offset(i), self.buf.offset(i + 1))
    }

    pub fn followed_by_whitespace(&self) -> bool {
        debug_assert!(self.is_valid());
        let i = self.index as usize;
        self.buf.offset_end(i) != self.buf.offset(i + 1)
    }

    pub fn next(&self, i: i32) -> Self {
        Token::new(self.buf, self.index + i)
    }

    pub fn prev(&self, i: i32) -> Self {
        if self.is_valid() { Token::new(self.buf, self.index - i) } else { Token::new(self.buf, -1) }
    }
}

impl PartialEq for Token<'_> {
    fn eq(&self, other: &Self) -> bool {
        debug_assert!(std::ptr::eq(self.buf, other.buf));
        self.index == other.index
    }
}

impl PartialEq<TokenType> for Token<'_> {
    fn eq(&self, other: &TokenType) -> bool {
        self.type_() == *other
    }
}

impl std::fmt::Display for Token<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Token(type='{}', atom={}, str=\"{}\", str_with_whitespace=\"{}\")",
            self.type_().0 as char,
            self.atom(),
            self.str(),
            self.str_with_whitespace()
        )
    }
}

/// `lexit::TokenBuffer`.
#[derive(Clone, Debug, Default)]
pub struct TokenBuffer {
    /// Input string.
    pub str_: String,
    /// Type of each token.
    pub types: Vec<TokenType>,
    /// Starting character index of each token.
    pub offsets: Vec<u32>,
    /// Original character index of each token before whitespace merging.
    pub offsets_end: Vec<u32>,
    /// Length in characters of each token. A value of 127 means the real size is over 126.
    pub lengths: Vec<u8>,
    /// Unique id for identifiers (Words). Externally set (optional).
    pub atoms: Vec<TokenAtom>,
    /// Number of tokens inside the buffer excluding the terminating EndOfFile token.
    pub size: u32,
    /// Number of tokens that can be contained.
    pub allocated_size: u32,
}

impl TokenBuffer {
    pub fn new(str_: &str, char_class_table: &[CharClass; 128]) -> Self {
        let mut buf = TokenBuffer::default();
        buf.process(str_, char_class_table);
        buf
    }

    /// Cut `str_` into tokens: a new text, the old tokens dropped.
    pub fn process(&mut self, str_: &str, char_class_table: &[CharClass; 128]) {
        debug_assert!(str_.len() < u32::MAX as usize);
        self.str_.clear();
        self.str_.push_str(str_);
        self.clear();
        self.tokenize(char_class_table);
        self.compute_lengths();
    }

    pub fn size(&self) -> u32 {
        self.size
    }

    /// The text as given to `process`.
    pub fn str(&self) -> &str {
        &self.str_
    }

    pub(crate) fn offset(&self, i: usize) -> usize {
        self.offsets.get(i).copied().unwrap_or(0) as usize
    }

    pub(crate) fn offset_end(&self, i: usize) -> usize {
        self.offsets_end.get(i).copied().unwrap_or(0) as usize
    }

    /// The text from byte `start` to byte `end`; empty where the original would read outside the text.
    pub(crate) fn slice(&self, start: usize, end: usize) -> &str {
        self.str_.get(start..end).unwrap_or("")
    }

    pub fn substr(&self, start: Token<'_>, end: Token<'_>, with_trailing_whitespaces: bool) -> &str {
        let start_char = self.offset(start.index as usize);
        let end_char = if !with_trailing_whitespaces {
            self.offset_end(end.index as usize)
        } else {
            self.offset(end.index as usize + 1)
        };
        // The original's length wraps around for an end before the start, which gives the rest of the text.
        let end_char = if end_char < start_char { self.str_.len() } else { end_char };
        self.slice(start_char, end_char)
    }

    /// Append a token at the end of the buffer.
    pub fn append(&mut self, type_: TokenType, atom: TokenAtom, str_size: i32, str_size_with_whitespaces: i32) {
        self.reserve(self.size + 1);
        let i = self.size as usize;
        let base = self.offset(i) as i64;
        if let Some(t) = self.types.get_mut(i) {
            *t = type_;
        }
        if let Some(a) = self.atoms.get_mut(i) {
            *a = atom;
        }
        if let Some(o) = self.offsets.get_mut(i + 1) {
            *o = (base + i64::from(str_size_with_whitespaces)) as u32;
        }
        if let Some(o) = self.offsets_end.get_mut(i) {
            *o = (base + i64::from(str_size)) as u32;
        }
        self.size += 1;
    }

    /// `operator[]`.
    pub fn get(&self, index: i32) -> Token<'_> {
        Token::new(self, index)
    }

    /// `TokenMut::type() = ...`.
    pub fn set_type(&mut self, index: i32, type_: TokenType) {
        if let Some(t) = self.types.get_mut(index as usize) {
            *t = type_;
        }
    }

    /// `TokenMut::atom() = ...`.
    pub fn set_atom(&mut self, index: i32, atom: TokenAtom) {
        if let Some(a) = self.atoms.get_mut(index as usize) {
            *a = atom;
        }
    }

    /// `begin()` to `end()`: every token but the terminating one.
    pub fn tokens(&self) -> impl Iterator<Item = Token<'_>> {
        (0..self.size as i32).map(move |i| Token::new(self, i))
    }

    pub fn front(&self) -> Token<'_> {
        self.get(0)
    }

    pub fn back(&self) -> Token<'_> {
        self.get(self.size as i32 - 1)
    }
}
