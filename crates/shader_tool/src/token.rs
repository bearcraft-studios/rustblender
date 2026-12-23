// SPDX-FileCopyrightText: 2025 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/token.hh (v5.3.1).

//! `Token`: one token of a parser, with its neighbours, its text and its place in the source.

use crate::lexit::{self, TokenAtom, TokenType};
use crate::token_stream::ParserBase;
use crate::utils;

/// Semantic token adding access to `ParserBase` data: a view, copied freely. Every method is safe on an invalid
/// token (the end-of-file one, which is also what an index out of range gives).
#[derive(Clone, Copy)]
pub struct Token<'a> {
    pub buf: &'a ParserBase,
    pub index: i32,
    /// General purpose flag.
    pub flag: i32,
}

impl<'a> Token<'a> {
    pub fn new(data: &'a ParserBase, index: i64) -> Self {
        let index = i32::try_from(index).unwrap_or(-1);
        Token { buf: data, index: lexit::Token::new(data, index).index, flag: 0 }
    }

    /// Invalid token that can still be compared with other tokens.
    pub fn invalid(data: &'a ParserBase) -> Self {
        Token::new(data, -1)
    }

    /// The lexer's view of the same token.
    pub fn lexit(&self) -> lexit::Token<'a> {
        lexit::Token { buf: self.buf, index: self.index, flag: self.flag }
    }

    pub fn is_valid(&self) -> bool {
        self.lexit().is_valid()
    }

    pub fn is_invalid(&self) -> bool {
        self.lexit().is_invalid()
    }

    pub fn atom(&self) -> TokenAtom {
        self.lexit().atom()
    }

    pub fn followed_by_whitespace(&self) -> bool {
        self.lexit().followed_by_whitespace()
    }

    /// `prev()`: the token before this one.
    pub fn prev(&self) -> Self {
        self.prev_n(1)
    }

    /// `next()`: the token after this one.
    pub fn next(&self) -> Self {
        self.next_n(1)
    }

    /// `prev(i)`.
    pub fn prev_n(&self, i: i32) -> Self {
        Token { buf: self.buf, index: self.lexit().prev(i).index, flag: 0 }
    }

    /// `next(i)`.
    pub fn next_n(&self, i: i32) -> Self {
        Token { buf: self.buf, index: self.lexit().next(i).index, flag: 0 }
    }

    pub fn find_next(&self, type_: TokenType) -> Self {
        let mut tok = self.next();
        while tok.is_valid() && tok != type_ {
            tok = tok.next();
        }
        tok
    }

    /// Return start of namespace identifier if the token is part of one.
    pub fn namespace_start(&self) -> Self {
        if *self != TokenType::Word {
            return *self;
        }
        // Scan back identifier that could contain namespaces.
        let mut tok = *self;
        while tok.is_valid() {
            if tok.prev() == ':' && tok.prev_n(2) == ':' {
                tok = tok.prev_n(3);
            } else {
                return tok;
            }
        }
        tok
    }

    /// For a word, return the name containing the prefix namespaces if present.
    pub fn full_symbol_name(&self) -> String {
        let start = self.namespace_start().str_index_start();
        let end = self.str_index_last_no_whitespace();
        self.buf.slice(start, end.wrapping_add(1)).to_string()
    }

    // scope.hh: `scope()`, `attribute_before()` and `attribute_after()` (defined in intermediate.cc) return a
    // `Scope`; they are in `scope.rs`.

    pub fn str_index_start(&self) -> usize {
        self.buf.offset(self.index as usize)
    }

    pub fn str_index_last(&self) -> usize {
        self.buf.offset(self.index as usize + 1).wrapping_sub(1)
    }

    pub fn str_index_last_no_whitespace(&self) -> usize {
        self.buf.offset_end(self.index as usize).wrapping_sub(1)
    }

    /// Index of the first character of the line this token is.
    pub fn line_start(&self) -> usize {
        utils::rfind_from(self.buf.str(), b'\n', self.str_index_start()).map_or(0, |pos| pos + 1)
    }

    /// Index of the last character of the line this token is, excluding `\n`.
    pub fn line_end(&self) -> usize {
        let str_ = self.buf.str();
        utils::find_from(str_, b'\n', self.str_index_start()).unwrap_or(str_.len()).wrapping_sub(1)
    }

    pub fn str_with_whitespace(&self) -> &'a str {
        if self.is_invalid() {
            return "";
        }
        self.lexit().str_with_whitespace()
    }

    pub fn str(&self) -> &'a str {
        if self.is_invalid() {
            return "";
        }
        self.lexit().str()
    }

    /// `line_number()`: the line number this token is found at. Take into account the `#line` directives.
    pub fn line_number(&self) -> usize {
        if self.is_invalid() {
            return 0;
        }
        utils::line_number(self.buf.str(), self.str_index_last_no_whitespace())
    }

    /// `line_number(true)`: the line number after this token.
    pub fn line_number_at_end(&self) -> usize {
        if self.is_invalid() {
            return 0;
        }
        let str_ = self.buf.str();
        let index = self.str_index_last();
        // Add the last char (not counted by line_number).
        utils::line_number(str_, index) + usize::from(str_.as_bytes().get(index) == Some(&b'\n'))
    }

    /// Return the offset to the start of the line.
    pub fn char_number(&self) -> usize {
        if self.is_invalid() {
            return 0;
        }
        utils::char_number(self.buf.str(), self.str_index_start())
    }

    /// Return the name of the file containing the token.
    pub fn filename(&self) -> String {
        if self.is_invalid() {
            return String::new();
        }
        utils::filename(self.buf.str(), self.str_index_start())
    }

    /// Return the line the token is at.
    pub fn line_str(&self) -> String {
        utils::line_str(self.buf.str(), self.str_index_start())
    }

    /// `Token::type`.
    pub fn type_(&self) -> TokenType {
        self.lexit().type_()
    }
}

/// Tokens of one parser compare by index.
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

/// `tok == ':'`: the token's type is this character.
impl PartialEq<char> for Token<'_> {
    fn eq(&self, other: &char) -> bool {
        char::from(self.type_().0) == *other
    }
}

impl std::fmt::Display for Token<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.lexit().fmt(f)
    }
}

impl std::fmt::Debug for Token<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {self}", self.index)
    }
}

/// `lexit::to_str`: a token type as error messages name it.
pub fn to_str(type_: TokenType) -> String {
    let name = match type_ {
        TokenType::Word => "Word",
        TokenType::Number => "Number",
        TokenType::Default => "default",
        TokenType::TemplateOpen => "<",
        TokenType::TemplateClose => ">",
        TokenType::NewLine => "NewLine",
        TokenType::LogicalAnd => "&&",
        TokenType::Break => "break",
        TokenType::Const => "const",
        TokenType::Constexpr => "constexpr",
        TokenType::Do => "do",
        TokenType::Decrement => "decrement",
        TokenType::NotEqual => "!=",
        TokenType::Equal => "==",
        TokenType::LShift => "<<",
        TokenType::RShift => ">>",
        TokenType::For => "for",
        TokenType::While => "while",
        TokenType::LogicalOr => "||",
        TokenType::GEqual => ">=",
        TokenType::Switch => "switch",
        TokenType::Case => "case",
        TokenType::If => "if",
        TokenType::Else => "else",
        TokenType::Elif => "elif",
        TokenType::Endif => "endif",
        TokenType::Ifdef => "ifdef",
        TokenType::Ifndef => "ifndef",
        TokenType::Inline => "inline",
        TokenType::LEqual => "<=",
        TokenType::Static => "static",
        TokenType::Enum => "enum",
        TokenType::Namespace => "namespace",
        TokenType::Define => "define",
        TokenType::Union => "union",
        TokenType::Continue => "continue",
        TokenType::Line => "line",
        TokenType::Increment => "++",
        TokenType::Pragma => "pragma",
        TokenType::DoubleHash => "##",
        TokenType::Return => "return",
        TokenType::Struct => "struct",
        TokenType::Class => "class",
        TokenType::Template => "template",
        TokenType::Typename => "typename",
        TokenType::This => "this",
        TokenType::Using => "using",
        TokenType::Undef => "undef",
        TokenType::Private => "private",
        TokenType::Public => "public",
        TokenType::Invalid => "EOF",
        _ => return char::from(type_.0).to_string(),
    };
    name.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token_stream::tests::parser_from;

    #[test]
    fn navigation() {
        let parser = parser_from("int a = b;\n");
        let tok = parser.get(1);
        assert_eq!(tok.str(), "a");
        assert_eq!(tok.str_with_whitespace(), "a ");
        assert!(tok.followed_by_whitespace());
        assert_eq!(tok.next().str(), "=");
        assert_eq!(tok.next_n(3).str(), ";");
        assert_eq!(tok.prev().str(), "int");
        assert!(tok.prev_n(2).is_invalid());
        assert!(tok.next_n(4).is_invalid());
        // An invalid token stays invalid both ways.
        assert!(parser.get(5).prev().is_invalid());
        assert_eq!(parser.get(-3), Token::invalid(&parser));
        assert_eq!(parser.get(99).str(), "");
        assert_eq!(parser.get(99).type_(), TokenType::Invalid);

        assert_eq!(tok.find_next(TokenType::SemiColon).index, 4);
        assert!(tok.find_next(TokenType::Comma).is_invalid());
        assert!(tok == TokenType::Word && tok != ';' && parser.get(4) == ';');
    }

    #[test]
    fn full_name() {
        let parser = parser_from("x = a::b::c + d;");
        let c = parser.get(8);
        assert_eq!(c.str(), "c");
        assert_eq!(c.namespace_start().index, 2);
        assert_eq!(c.full_symbol_name(), "a::b::c");
        assert_eq!(parser.get(5).full_symbol_name(), "a::b");
        assert_eq!(parser.get(10).full_symbol_name(), "d");
        // Only words have a namespace.
        assert_eq!(parser.get(1).namespace_start().index, 1);
        // A global name scans past the start of the text: no name, as in the original.
        let parser = parser_from("::a");
        assert_eq!(parser.get(2).full_symbol_name(), "");
    }

    #[test]
    fn places() {
        let text = "int a;\n  foo\n\nbar;";
        let parser = parser_from(text);
        let foo = parser.get(3);
        assert_eq!(foo.str(), "foo");
        assert_eq!((foo.str_index_start(), foo.str_index_last_no_whitespace(), foo.str_index_last()), (9, 11, 13));
        assert_eq!((foo.line_start(), foo.line_end()), (7, 11));
        assert_eq!((foo.line_number(), foo.line_number_at_end()), (2, 4));
        assert_eq!(foo.char_number(), 2);
        assert_eq!(foo.line_str(), "  foo");
        let bar = parser.get(4);
        assert_eq!((bar.line_start(), bar.line_end()), (14, text.len() - 1));
        assert_eq!(bar.line_number(), 4);
        let end = Token::invalid(&parser);
        assert_eq!((end.line_number(), end.line_number_at_end(), end.char_number()), (0, 0, 0));
        assert_eq!(end.filename(), "");
    }

    #[test]
    fn type_names() {
        assert_eq!(to_str(TokenType::Word), "Word");
        assert_eq!(to_str(TokenType::EndOfFile), "EOF");
        assert_eq!(to_str(TokenType::TemplateOpen), "<");
        assert_eq!(to_str(TokenType::Decrement), "decrement");
        assert_eq!(to_str(TokenType::SemiColon), ";");
        assert_eq!(to_str(TokenType::AssignAdd), "0");
    }
}
