// SPDX-FileCopyrightText: 2025 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/scope.hh (v5.3.1), and the functions of `Token` that give a scope from
// intermediate.cc.

//! `Scope`: a range of tokens with a meaning (a function's body, the arguments of a call...), its neighbours, and the
//! walkers that look for patterns of tokens inside of it.

use std::ops::Index;

use crate::enums::ScopeType;
use crate::lexit::TokenType;
use crate::token::Token;
use crate::token_stream::{ParserBase, ScopeLinks};
use crate::utils::IndexRange;

/// A token's type written as the character it stands as: `scope.find_token('=')`.
impl From<char> for TokenType {
    fn from(c: char) -> Self {
        TokenType(u8::try_from(c).unwrap_or(0))
    }
}

/// A scope of a parser: a view, copied freely. Every method is safe on an invalid scope.
#[derive(Clone, Copy)]
pub struct Scope<'a> {
    /// Parser in which the scope resides.
    pub parser: &'a ParserBase,
    /// Scope index.
    pub index: i64,
}

/// What `Scope::foreach_match` found: one token per character of the pattern. A control character (`..` and `?`), an
/// optional token that isn't there and an index past the pattern give an invalid token, so `toks[4]` never fails.
#[derive(Clone, Debug)]
pub struct Match<'a> {
    pub tokens: Vec<Token<'a>>,
    invalid: Token<'a>,
}

impl<'a> Match<'a> {
    fn new(parser: &'a ParserBase, size: usize) -> Self {
        let invalid = Token::invalid(parser);
        Match { tokens: vec![invalid; size], invalid }
    }

    fn set(&mut self, i: usize, tok: Token<'a>) {
        if let Some(place) = self.tokens.get_mut(i) {
            *place = tok;
        }
    }

    pub fn front(&self) -> Token<'a> {
        self.tokens.first().copied().unwrap_or(self.invalid)
    }

    pub fn back(&self) -> Token<'a> {
        self.tokens.last().copied().unwrap_or(self.invalid)
    }
}

impl<'a> Index<usize> for Match<'a> {
    type Output = Token<'a>;
    fn index(&self, i: usize) -> &Token<'a> {
        self.tokens.get(i).unwrap_or(&self.invalid)
    }
}

impl<'a> Scope<'a> {
    pub fn new(parser: &'a ParserBase, index: i64) -> Self {
        Scope { parser, index }
    }

    /// Create an invalid scope.
    pub fn invalid(parser: &'a ParserBase) -> Self {
        Scope::new(parser, -1)
    }

    pub fn is_valid(&self) -> bool {
        usize::try_from(self.index).is_ok_and(|index| index < self.parser.scope_types.len())
    }

    pub fn is_invalid(&self) -> bool {
        !self.is_valid()
    }

    /// `operator[]`: the i'th token of the scope, or any after it. Of the original's two this is the one for a scope
    /// that isn't `const`; the other gives the file's i'th token for an invalid scope.
    pub fn get(&self, i: i32) -> Token<'a> {
        if self.is_invalid() {
            return Token::invalid(self.parser);
        }
        Token::new(self.parser, self.range().start + i64::from(i))
    }

    /// Return first token of that scope.
    pub fn front(&self) -> Token<'a> {
        self.get(0)
    }

    /// Return last token of that scope.
    pub fn back(&self) -> Token<'a> {
        if self.is_invalid() {
            return Token::invalid(self.parser);
        }
        Token::new(self.parser, self.range().last())
    }

    /// The scope's tokens, as indices.
    pub fn range(&self) -> IndexRange {
        if self.is_invalid() {
            return IndexRange::new(0, 0);
        }
        self.parser.scope_ranges.get(self.index as usize).copied().unwrap_or_default()
    }

    pub fn token_count(&self) -> usize {
        self.range().size as usize
    }

    /// `Scope::type`.
    pub fn type_(&self) -> ScopeType {
        if self.is_invalid() {
            return ScopeType::Invalid;
        }
        self.parser.scope_types.get(self.index as usize).map_or(ScopeType::Invalid, |type_| type_.get())
    }

    /// WORKAROUND: Only used for semantic tagging of scopes after parsing pass.
    /// The type is only retained until the next parsing pass.
    pub fn set_type(&self, type_: ScopeType) {
        debug_assert!(self.is_valid());
        if let Some(place) = usize::try_from(self.index).ok().and_then(|index| self.parser.scope_types.get(index)) {
            place.set(type_);
        }
    }

    /// Returns the scope that contains this scope.
    pub fn scope(&self) -> Self {
        if self.is_invalid() {
            return Scope::invalid(self.parser);
        }
        let scope_start = self.front().str_index_start();
        let mut scope = self.prev();
        while scope.is_valid() {
            if scope.back().str_index_last() > scope_start {
                return scope;
            }
            scope = scope.prev();
        }
        scope
    }

    /// The scope at an index of the links, or an invalid one.
    fn linked(&self, index: Option<i32>) -> Self {
        Scope::new(self.parser, index.map_or(-1, i64::from))
    }

    fn links(&self) -> Option<&'a ScopeLinks> {
        usize::try_from(self.index).ok().and_then(|index| self.parser.scope_links.get(index))
    }

    /// Returns the parent node.
    /// Equivalent to scope(). Should ultimately replace it.
    pub fn parent(&self) -> Self {
        self.linked(self.links().map(|links| links.parent))
    }

    pub fn prev_neighbor(&self) -> Self {
        self.linked(self.links().map(|links| links.prev))
    }

    pub fn next_neighbor(&self) -> Self {
        self.linked(self.links().map(|links| links.next))
    }

    pub fn child_first(&self) -> Self {
        self.linked(self.links().map(|links| links.child_first))
    }

    /// Returns the previous scope before this scope. Can be either the container scope or the
    /// previous scope inside the same container.
    pub fn prev(&self) -> Self {
        // An invalid scope has only invalid tokens, and those are in no scope.
        self.front().prev().scope()
    }

    /// Returns the next scope after this scope. Can be either the container scope or the next scope
    /// inside the same container.
    pub fn next(&self) -> Self {
        if self.is_invalid() {
            return Scope::invalid(self.parser);
        }
        self.back().next().scope()
    }

    /// `contains(Scope)`.
    pub fn contains(&self, sub: Scope<'_>) -> bool {
        let mut parent = sub.scope();
        // The original never comes back for a scope without a container (the global one).
        while parent.is_valid() && parent.type_() != ScopeType::Global && parent != *self {
            parent = parent.scope();
        }
        parent == *self
    }

    /// `contains(string)`: returns true if scope contains the sub-string.
    pub fn contains_str(&self, str_: &str) -> bool {
        self.str().contains(str_)
    }

    pub fn str_with_whitespace(&self) -> &'a str {
        if self.is_invalid() {
            return "";
        }
        self.parser.substr(self.front(), self.back(), true)
    }

    pub fn str(&self) -> &'a str {
        if self.is_invalid() {
            return "";
        }
        self.parser.substr(self.front(), self.back(), false)
    }

    /// Return the content without the first and last token.
    pub fn str_exclusive(&self) -> &'a str {
        if self.is_invalid() || self.token_count() <= 2 {
            return "";
        }
        self.parser.substr(self.front().next(), self.back().prev(), false)
    }

    /// The types of the scope's tokens.
    fn token_types(&self) -> &'a [TokenType] {
        let types = self.parser.token_types();
        let start = self.range().start as usize;
        types.get(start..start.saturating_add(self.token_count()).min(types.len())).unwrap_or(&[])
    }

    /// Return first occurrence of token_type (a `TokenType` or its character) inside this scope.
    pub fn find_token(&self, token_type: impl Into<TokenType>) -> Token<'a> {
        let token_type = token_type.into();
        match self.token_types().iter().position(|type_| *type_ == token_type) {
            Some(pos) => Token::new(self.parser, self.range().start + pos as i64),
            None => Token::invalid(self.parser),
        }
    }

    pub fn contains_token(&self, token_type: impl Into<TokenType>) -> bool {
        self.find_token(token_type).is_valid()
    }

    /// Return the first container scope that has the given type (including itself).
    /// Returns invalid scope on failure.
    pub fn first_scope_of_type(&self, type_: ScopeType) -> Self {
        let mut scope = *self;
        // The original never comes back from an invalid scope.
        while scope.is_valid() && scope.type_() != ScopeType::Global && scope.type_() != type_ {
            scope = scope.scope();
        }
        if scope.type_() == type_ { scope } else { Scope::invalid(self.parser) }
    }

    /// Small pattern matching engine.
    /// - pattern is expected to be a sequence of `TokenType` stored as a string.
    /// - single '?' after a token will make this token optional.
    /// - double '?' will match the question mark.
    /// - double '.' will skip to the end of the current matched scope.
    /// - callback is called for each match with one token per character of the input pattern.
    /// - control tokens ('..' and '?') and unmatched optional tokens will be set to invalid in the match.
    ///
    /// IMPORTANT: 2 matches cannot overlap. The pattern matching algorithm skips the whole match
    ///            after a match, there is no readback. This could eventually be fixed.
    ///
    /// Tokens in preprocessor scopes are ignored; `foreach_match_with_preprocessor` tries to match any token.
    pub fn foreach_match(&self, pattern: &str, mut callback: impl FnMut(&Match<'a>)) {
        self.foreach_match_impl(false, pattern, &mut callback);
    }

    /// `foreach_match<true>`.
    pub fn foreach_match_with_preprocessor(&self, pattern: &str, mut callback: impl FnMut(&Match<'a>)) {
        self.foreach_match_impl(true, pattern, &mut callback);
    }

    fn foreach_match_impl(&self, include_preprocessor: bool, pattern: &str, callback: &mut dyn FnMut(&Match<'a>)) {
        debug_assert!(!pattern.is_empty());
        if self.is_invalid() {
            return;
        }

        let invalid = Token::invalid(self.parser);
        let types = self.parser.token_types();
        let scope_start = self.range().start as usize;

        // The least number of tokens the pattern needs.
        let control_token_count = (pattern.matches('?').count() + pattern.matches("..").count()) * 2;
        let pattern_token_count = pattern.len().wrapping_sub(control_token_count);
        if self.token_count() < pattern_token_count {
            return;
        }
        let searchable_range = self.token_types().len().wrapping_sub(pattern_token_count.wrapping_sub(1));

        // Kept from one position to the next, as in the original.
        let mut matched = Match::new(self.parser, pattern.len());
        let pattern = pattern.as_bytes();

        let mut pos: usize = 0;
        while pos < searchable_range {
            let mut cursor = scope_start + pos;

            let mut i = 0;
            while let Some(&curr_search_token) = pattern.get(i) {
                let next_search_token = pattern.get(i + 1).copied();
                let token_type = types.get(cursor).copied().unwrap_or(TokenType::EndOfFile);

                // Scope skipping.
                if curr_search_token == b'.' && next_search_token == Some(b'.') {
                    let before = i.checked_sub(1).map_or(invalid, |before| matched[before]);
                    cursor = before.scope().back().index as usize;
                    i += 2;
                    continue;
                }

                if TokenType(curr_search_token) == token_type {
                    // Regular token.
                    matched.set(i, Token::new(self.parser, cursor as i64));
                    cursor += 1;
                } else if curr_search_token == b'?' && next_search_token != Some(b'?') {
                    // We just matched an optional token in previous iteration. Continue scanning.
                    matched.set(i, invalid);
                } else if curr_search_token != b'?' && next_search_token == Some(b'?') {
                    // This was an optional token. Continue scanning.
                    matched.set(i, invalid);
                    i += 2;
                    continue;
                } else {
                    // Token mismatch. Test next position.
                    break;
                }

                if !include_preprocessor && matched[i].scope().type_() == ScopeType::Preprocessor {
                    // Scope mismatch. Test next position.
                    break;
                }

                if next_search_token.is_none() {
                    callback(&matched);
                    // Avoid matching the same position if start of pattern is optional tokens.
                    pos = cursor.wrapping_sub(scope_start).wrapping_sub(1);
                }
                i += 1;
            }
            pos = pos.wrapping_add(1);
        }
    }

    /// Will iterate over all the scopes that are direct children.
    pub fn foreach_scope(&self, type_: ScopeType, mut callback: impl FnMut(Scope<'a>)) {
        // Makes no sense to iterate on global scope since it is the top level.
        debug_assert!(type_ != ScopeType::Global);

        if self.is_invalid() {
            return;
        }
        let last_token = self.back().index;
        // The types are read as the walk comes to them: the callback may change them.
        for (pos, scope_type) in self.parser.scope_types.iter().enumerate().skip(self.index as usize) {
            if scope_type.get() != type_ {
                continue;
            }
            let scope = Scope::new(self.parser, pos as i64);
            if scope.front().index > last_token {
                // Found scope starts after this scope. End iteration.
                break;
            }
            // Make sure found scope is direct child of this scope.
            if scope.scope().index == self.index {
                callback(scope);
            }
        }
    }

    /// Will iterate over all the attributes if this scope is a `ScopeType::Attributes`.
    /// The callback gets the attribute's name and its parameters (an invalid scope if it has none).
    pub fn foreach_attribute(&self, mut callback: impl FnMut(Token<'a>, Scope<'a>)) {
        debug_assert!(self.type_() == ScopeType::Attributes);
        self.foreach_scope(ScopeType::Attribute, |attr| {
            let parameters = if attr.get(1) == '(' { attr.get(1).scope() } else { Scope::invalid(attr.parser) };
            callback(attr.get(0), parameters);
        });
    }

    /// Will iterate over all tokens of the scope (and its contained scopes) that have this type
    /// (a `TokenType` or its character).
    pub fn foreach_token(&self, token_type: impl Into<TokenType>, mut callback: impl FnMut(Token<'a>)) {
        let token_type = token_type.into();
        for (offset, type_) in (self.range().start..).zip(self.token_types()) {
            if *type_ == token_type {
                callback(Token::new(self.parser, offset));
            }
        }
    }

    /// Run a callback for all the functions inside this scope:
    /// `(is_static, type, name, args, is_const, body)`.
    pub fn foreach_function(&self, mut callback: impl FnMut(bool, Token<'a>, Token<'a>, Scope<'a>, bool, Scope<'a>)) {
        // The places of the name, the arguments, `const` and the body in the match.
        let patterns: [(&str, usize, usize, usize, usize); 4] = [
            ("m?AA(..)c?{..}", 3, 4, 8, 10),
            ("m?A<..>A(..)c?{..}", 7, 8, 12, 14),
            ("m?AA::A(..)c?{..}", 6, 7, 11, 13),
            ("m?AA<..>(..)c?{..}", 3, 8, 12, 14),
        ];
        for (pattern, name, args, is_const, body) in patterns {
            self.foreach_match(pattern, |matches| {
                callback(
                    matches[0] == TokenType::Static,
                    matches[2],
                    matches[name],
                    matches[args].scope(),
                    matches[is_const] == TokenType::Const,
                    matches[body].scope(),
                );
            });
        }
    }

    /// Run a callback for all the structs inside this scope: `(struct_tok, attributes, name, body)`.
    pub fn foreach_struct(&self, mut callback: impl FnMut(Token<'a>, Scope<'a>, Token<'a>, Scope<'a>)) {
        let invalid = Scope::invalid(self.parser);
        self.foreach_match("sA{..}", |matches| {
            callback(matches[0], invalid, matches[1], matches[2].scope());
        });
        self.foreach_match("sA<..>{..}", |matches| {
            callback(matches[0], invalid, matches[1], matches[6].scope());
        });
        self.foreach_match("s[[..]]A{..}", |matches| {
            callback(matches[0], matches[2].scope(), matches[7], matches[8].scope());
        });
        self.foreach_match("s[[..]]A<..>{..}", |matches| {
            callback(matches[0], matches[2].scope(), matches[7], matches[12].scope());
        });
    }

    /// Run a callback for all the variable declarations (without assignment) that are direct children:
    /// `(attributes, const_tok, type, template_scope, name, array, decl_end)`.
    pub fn foreach_declaration(
        &self,
        mut callback: impl FnMut(Scope<'a>, Token<'a>, Token<'a>, Scope<'a>, Token<'a>, Scope<'a>, Token<'a>),
    ) {
        // The places of the template's arguments, the name and the array in the match.
        let patterns: [(&str, Option<usize>, usize, Option<usize>); 12] = [
            ("m?c?AA;", None, 5, None),
            ("m?c?AA[..];", None, 5, Some(6)),
            ("m?c?AA[..][..];", None, 5, Some(6)),
            ("m?c?A<..>A;", Some(5), 9, None),
            ("m?c?A<..>A[..];", Some(5), 9, Some(10)),
            ("m?c?A<..>A[..][..];", Some(5), 9, Some(10)),
            ("m?c?A&A;", None, 6, None),
            ("m?c?A(&A)[..];", None, 7, Some(9)),
            ("m?c?A(&A)[..][..];", None, 7, Some(9)),
            ("m?c?A<..>&A;", Some(5), 10, None),
            ("m?c?A<..>(&A)[..];", Some(5), 11, Some(13)),
            ("m?c?A<..>(&A)[..][..];", Some(5), 11, Some(13)),
        ];
        let invalid = Scope::invalid(self.parser);
        for (pattern, template_scope, name, array) in patterns {
            self.foreach_match(pattern, |toks| {
                let type_ = toks[4];
                if type_.scope() != *self {
                    return;
                }
                let first = [toks[0], toks[2]].into_iter().find(Token::is_valid).unwrap_or(type_);
                let attributes = first.prev().prev().scope();
                let attributes = if attributes.type_() == ScopeType::Attributes { attributes } else { invalid };
                let scope_at = |i: Option<usize>| i.map_or(invalid, |i| toks[i].scope());
                callback(
                    attributes,
                    toks[2],
                    type_,
                    scope_at(template_scope),
                    toks[name],
                    scope_at(array),
                    toks.back(),
                );
            });
        }
    }
}

impl PartialEq for Scope<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index && std::ptr::eq(self.parser, other.parser)
    }
}

impl Eq for Scope<'_> {}

impl std::fmt::Debug for Scope<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: Scope(type={:?}, str={:?})", self.index, self.type_(), self.str())
    }
}

impl<'a> Token<'a> {
    /// Returns the scope that contains this token.
    pub fn scope(&self) -> Scope<'a> {
        if self.is_invalid() {
            return Scope::invalid(self.buf);
        }
        let scope = usize::try_from(self.index).ok().and_then(|index| self.buf.token_scope.get(index));
        Scope::new(self.buf, scope.map_or(-1, |scope| i64::from(*scope)))
    }

    /// The `[[attributes]]` that end just before this token, or an invalid scope.
    pub fn attribute_before(&self) -> Scope<'a> {
        let prev = self.prev();
        let scope = prev.prev().scope();
        if self.is_valid() && prev == ']' && scope.type_() == ScopeType::Attributes {
            return scope;
        }
        Scope::invalid(self.buf)
    }

    /// The `[[attributes]]` that start just after this token, or an invalid scope.
    pub fn attribute_after(&self) -> Scope<'a> {
        let next = self.next();
        let scope = next.next().scope();
        if self.is_valid() && next == '[' && scope.type_() == ScopeType::Attributes {
            return scope;
        }
        Scope::invalid(self.buf)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;
    use crate::token_stream::tests::parser_from;

    /// Tokens and scopes set by hand, so these tests don't lean on the grammar.
    fn parser_with(text: &str, scopes: &[(ScopeType, i64, i64)]) -> ParserBase {
        let mut parser = parser_from(text);
        parser.scope_types = scopes.iter().map(|scope| Cell::new(scope.0)).collect();
        parser.scope_ranges = scopes.iter().map(|scope| IndexRange::new(scope.1, scope.2)).collect();
        parser.scope_links = vec![ScopeLinks::default(); scopes.len()];
        parser.build_token_to_scope_map();
        parser
    }

    fn example() -> ParserBase {
        parser_with(
            "static int f(int a) { return a; } struct S { int x; };",
            &[
                (ScopeType::Global, 0, 20),
                (ScopeType::FunctionArgs, 3, 4),
                (ScopeType::Function, 7, 5),
                (ScopeType::Struct, 14, 5),
            ],
        )
    }

    #[test]
    fn navigation() {
        let parser = example();
        let (global, args) = (Scope::new(&parser, 0), Scope::new(&parser, 1));
        let (body, strct) = (Scope::new(&parser, 2), Scope::new(&parser, 3));
        assert_eq!(parser.get(9).scope(), body);
        assert_eq!(body.scope(), global);
        assert_eq!(body.prev(), args);
        assert_eq!(body.next(), global);
        assert!(global.scope().is_invalid());
        assert!(global.contains(strct) && !body.contains(strct) && !body.contains(global));
        assert_eq!(parser.get(9).scope().first_scope_of_type(ScopeType::Function), body);
        assert!(args.first_scope_of_type(ScopeType::Struct).is_invalid());

        assert_eq!((args.str(), args.str_exclusive(), args.str_with_whitespace()), ("(int a)", "int a", "(int a) "));
        assert_eq!((args.front().index, args.back().index, args.get(1).str()), (3, 6, "int"));
        assert_eq!(global.find_token('{').index, 7);
        assert!(!args.contains_token(TokenType::Comma) && args.contains_str("int a"));

        let invalid = Scope::invalid(&parser);
        assert_eq!((invalid.str(), invalid.type_(), invalid.token_count()), ("", ScopeType::Invalid, 0));
        assert!(invalid.scope().is_invalid() && invalid.parent().is_invalid() && invalid.back().is_invalid());
        assert!(invalid.first_scope_of_type(ScopeType::Struct).is_invalid());

        body.set_type(ScopeType::Local);
        assert_eq!(parser.scope_types_str(), "GfLS");
    }

    #[test]
    fn walkers() {
        let parser = example();
        let global = Scope::new(&parser, 0);
        let mut found = vec![];
        global.foreach_function(|is_static, type_, name, args, is_const, body| {
            found.push(format!("{is_static} {} {} {} {is_const} {}", type_.str(), name.str(), args.index, body.index));
        });
        global.foreach_struct(|tok, attributes, name, body| {
            found.push(format!("{} {} {} {}", tok.str(), attributes.is_valid(), name.str(), body.index));
        });
        // Only direct children count.
        global.foreach_declaration(|_, _, _, _, name, _, _| found.push(name.str().to_string()));
        Scope::new(&parser, 3).foreach_declaration(|attributes, const_tok, type_, template_scope, name, array, end| {
            assert!(attributes.is_invalid() && const_tok.is_invalid());
            assert!(template_scope.is_invalid() && array.is_invalid());
            found.push(format!("{} {}{}", type_.str(), name.str(), end.str()));
        });
        global.foreach_scope(ScopeType::Struct, |scope| found.push(scope.str().to_string()));
        assert_eq!(found, ["true int f 1 false 2", "struct false S 3", "int x;", "{ int x; }"]);

        let mut words = vec![];
        global.foreach_token('A', |tok| words.push(tok.index));
        assert_eq!(words, [1, 2, 4, 5, 9, 13, 15, 16]);
    }

    #[test]
    fn matches() {
        let find = |parser: &ParserBase, pattern: &str, with_preprocessor: bool| {
            let mut found = vec![];
            let callback =
                |m: &Match<'_>| found.push(m.tokens.iter().map(|tok| tok.str()).collect::<Vec<_>>().join("|"));
            if with_preprocessor {
                Scope::new(parser, 0).foreach_match_with_preprocessor(pattern, callback);
            } else {
                Scope::new(parser, 0).foreach_match(pattern, callback);
            }
            found
        };
        let parser =
            parser_with("#a b\nc d; const e f;", &[(ScopeType::Global, 0, 10), (ScopeType::Preprocessor, 0, 3)]);
        // An optional token takes two places: itself and its `?`.
        assert_eq!(find(&parser, "c?AA;", false), ["||c|d|;", "const||e|f|;"]);
        // No overlap: what follows a match starts after it.
        assert_eq!(find(&parser, "AA", true), ["a|b", "c|d", "e|f"]);
        assert_eq!(find(&parser, "AA", false), ["c|d", "e|f"]);
        assert_eq!(find(&parser_with("a;", &[(ScopeType::Global, 0, 2)]), "AAAA", false), Vec::<String>::new());
    }
}
