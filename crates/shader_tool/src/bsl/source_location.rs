// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/bsl/source_location.hh (v5.3.1).

//! `SourceLocation`: a specific position within a source file or included sub-file.

use std::cmp::Ordering;

use crate::token::Token;

/// Wraps a `Token` to write its place (`file.hh:12:5`, with `Display`), and to compare the places of tokens of
/// different parsers: by the order of the included files first, then by the order in the file.
#[derive(Clone, Copy, Debug)]
pub struct SourceLocation<'a> {
    pub tok: Token<'a>,
}

impl<'a> SourceLocation<'a> {
    pub fn new(tok: Token<'a>) -> Self {
        SourceLocation { tok }
    }

    fn include_id(&self) -> i32 {
        self.tok.buf.include_id
    }
}

impl<'a> From<Token<'a>> for SourceLocation<'a> {
    fn from(tok: Token<'a>) -> Self {
        SourceLocation::new(tok)
    }
}

/// `operator string()`.
impl std::fmt::Display for SourceLocation<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}:{}", self.tok.filename(), self.tok.line_number(), self.tok.char_number() + 1)
    }
}

impl PartialEq for SourceLocation<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for SourceLocation<'_> {}

impl PartialOrd for SourceLocation<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for SourceLocation<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.include_id().cmp(&other.include_id()).then(self.tok.index.cmp(&other.tok.index))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token_stream::tests::parser_from;

    #[test]
    fn order_and_text() {
        let mut first = parser_from("int a;\n  int b;");
        let mut second = parser_from("int c;");
        first.include_id = 1;
        second.include_id = 2;
        let place = |parser, index| SourceLocation::new(Token::new(parser, index));
        assert!(place(&first, 0) < place(&first, 4));
        assert!(place(&first, 4) <= place(&first, 4));
        assert!(place(&first, 4) < place(&second, 0));
        assert_eq!(place(&first, 3).to_string(), ":2:3");
    }
}
