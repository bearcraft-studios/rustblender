// SPDX-FileCopyrightText: 2025 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/intermediate.hh and intermediate.cc (v5.3.1).

//! Very simple parsing of our shader files, that are a subset of C++. It allows to traverse the semantic using tokens
//! and scopes instead of trying to match string patterns throughout the whole input string.
//!
//! The goal of this representation is to output code that doesn't modify the style of the input string and keep the
//! same line numbers (to match compilation error with input source).
//!
//! `MutableString` holds the text and the changes asked for (`Mutation`). It is usually faster to record all of them
//! and apply them all at once after scanning through the whole semantic representation. In the rare case where
//! mutations need to overlap (recursive processing), it is better to do them in passes until there is no mutation to
//! do.
//!
//! `Token` and `Scope` are read only views of the parser inside `IntermediateForm`. Queuing a change only needs
//! `&self`, so a step can hold tokens and scopes meanwhile; what replaces the text or the tokens needs `&mut self`,
//! so no view outlives its text.
//!
//! The parsing phase doesn't apply any preprocessor. All preprocessor directives are parsed as `Preprocessor` scope
//! but they are not expanded.
//!
//! The rest of `intermediate.cc` is with what it belongs to: the lexer's and the parser's functions in
//! `token_stream`, the places in the source and the error reports in `utils`, `Token::scope` in `scope`.

use std::cell::RefCell;
use std::ops::{Deref, DerefMut};

use crate::ast;
use crate::enums::Language;
use crate::scope::Scope;
use crate::token::Token;
use crate::token_stream::{LexerBase, LexerFn, Parser, ParserFn};
use crate::utils::{self, ErrorHandler, IndexRange};

/// A place in the text: a token or the index of a byte.
pub trait Place {
    /// The place's first byte.
    fn place_start(&self) -> usize;
    /// The place's last byte (trailing whitespace of a token included).
    fn place_last(&self) -> usize;
}

impl Place for usize {
    fn place_start(&self) -> usize {
        *self
    }
    fn place_last(&self) -> usize {
        *self
    }
}

impl Place for Token<'_> {
    fn place_start(&self) -> usize {
        self.str_index_start()
    }
    fn place_last(&self) -> usize {
        self.str_index_last()
    }
}

/// What `replace` and `erase` take, for the original's overloads: a token, a scope, a node (`*typed` for a typed one),
/// `(from, to)` in tokens or in bytes, both inclusive.
pub trait Span {
    /// Whether an end is an invalid token: there is nothing to erase.
    fn span_is_invalid(&self) -> bool;
    fn span_start(&self) -> usize;
    fn span_last(&self) -> usize;
    fn span_last_no_whitespace(&self) -> usize;
}

impl Span for (usize, usize) {
    fn span_is_invalid(&self) -> bool {
        false
    }
    fn span_start(&self) -> usize {
        self.0
    }
    fn span_last(&self) -> usize {
        self.1
    }
    /// The original has no such overload: bytes are taken as given.
    fn span_last_no_whitespace(&self) -> usize {
        self.1
    }
}

impl Span for (Token<'_>, Token<'_>) {
    fn span_is_invalid(&self) -> bool {
        self.0.is_invalid() || self.1.is_invalid()
    }
    fn span_start(&self) -> usize {
        self.0.str_index_start()
    }
    fn span_last(&self) -> usize {
        self.1.str_index_last()
    }
    fn span_last_no_whitespace(&self) -> usize {
        self.1.str_index_last_no_whitespace()
    }
}

/// The span of something with a first and a last token.
macro_rules! token_span {
    ($type:ty, $self:ident => $ends:expr) => {
        impl Span for $type {
            fn span_is_invalid(&$self) -> bool {
                $ends.span_is_invalid()
            }
            fn span_start(&$self) -> usize {
                $ends.span_start()
            }
            fn span_last(&$self) -> usize {
                $ends.span_last()
            }
            fn span_last_no_whitespace(&$self) -> usize {
                $ends.span_last_no_whitespace()
            }
        }
    };
}

token_span!(Token<'_>, self => (*self, *self));
token_span!(Scope<'_>, self => (self.front(), self.back()));
token_span!(ast::Node<'_>, self => (self.front(), self.back()));

/// `MutableString::Mutation`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Mutation {
    /// Range of the original string to replace.
    pub src_range: IndexRange,
    /// The replacement string.
    pub replacement: String,
}

impl Mutation {
    pub fn new(src_range: IndexRange, replacement: &str) -> Self {
        debug_assert!(src_range.size >= 0);
        debug_assert!(src_range.start >= 0);
        Mutation { src_range, replacement: replacement.to_string() }
    }
}

/// The bytes `from` to `to` (inclusive).
fn inclusive_range(from: usize, to: usize) -> IndexRange {
    IndexRange::new(from as i64, to.wrapping_add(1).wrapping_sub(from) as i64)
}

/// A text and the changes queued for it. Until they are applied, everything reads the text as it was.
#[derive(Debug, Default)]
pub struct MutableString {
    pub str_: String,
    pub mutations_: RefCell<Vec<Mutation>>,
    pub last_substitution_failure: RefCell<String>,
}

impl MutableString {
    pub fn new(input: &str) -> Self {
        MutableString { str_: input.to_string(), ..Default::default() }
    }

    /// `str_.substr(range.start, range.size)`.
    fn bytes(&self, range: IndexRange) -> &[u8] {
        let start = range.start as usize;
        let end = start.saturating_add(range.size as usize).min(self.str_.len());
        self.str_.as_bytes().get(start..end).unwrap_or(&[])
    }

    /// Access internal string without applying pending mutations.
    pub fn substr_range_inclusive(&self, start: impl Place, end: impl Place) -> String {
        self.substr_range_inclusive_view(start, end).to_string()
    }

    /// Access internal string without applying pending mutations.
    pub fn substr_range_inclusive_view(&self, start: impl Place, end: impl Place) -> &str {
        let start = start.place_start();
        // As in the original, an end far before the start wraps around and gives the rest of the text.
        let size = end.place_last().wrapping_sub(start).wrapping_add(1);
        self.str_.get(start..start.saturating_add(size).min(self.str_.len())).unwrap_or("")
    }

    fn report_failure(&self) -> bool {
        eprintln!("{}", self.last_substitution_failure.borrow());
        false
    }

    fn replace_range_try(&self, range: IndexRange, replacement: &str) -> bool {
        let mut mutations = self.mutations_.borrow_mut();
        if let Some(mutation) = mutations.iter().find(|mutation| mutation.src_range.overlaps(range)) {
            if cfg!(debug_assertions) {
                self.last_substitution_failure.replace(format!(
                    "Trying to substitute \n\"{}\"\nwith \n\"{replacement}\"\nbut it overlaps with substituting \
                     \n\"{}\"\nwith \n\"{}\"",
                    String::from_utf8_lossy(self.bytes(range)),
                    String::from_utf8_lossy(self.bytes(mutation.src_range)),
                    mutation.replacement
                ));
            }
            return false;
        }
        mutations.push(Mutation::new(range, replacement));
        true
    }

    fn replace_range(&self, range: IndexRange, replacement: &str) {
        if cfg!(debug_assertions) {
            let success = self.replace_range_try(range, replacement);
            debug_assert!(success || self.report_failure());
        } else {
            // No check in release.
            self.mutations_.borrow_mut().push(Mutation::new(range, replacement));
        }
    }

    /// Replace the whole span, trailing whitespace included. Return true on success, false if it overlaps with a
    /// change already queued.
    pub fn replace_try(&self, span: impl Span, replacement: &str) -> bool {
        self.replace_range_try(inclusive_range(span.span_start(), span.span_last()), replacement)
    }

    /// `replace_try` with `keep_trailing_whitespaces`.
    pub fn replace_try_keep_whitespace(&self, span: impl Span, replacement: &str) -> bool {
        self.replace_range_try(inclusive_range(span.span_start(), span.span_last_no_whitespace()), replacement)
    }

    /// Replace the whole span, trailing whitespace included. It must not overlap with a change already queued.
    pub fn replace(&self, span: impl Span, replacement: &str) {
        self.replace_range(inclusive_range(span.span_start(), span.span_last()), replacement);
    }

    /// `replace` with `keep_trailing_whitespaces`.
    pub fn replace_keep_whitespace(&self, span: impl Span, replacement: &str) {
        self.replace_range(inclusive_range(span.span_start(), span.span_last_no_whitespace()), replacement);
    }

    /// Replace the span by whitespaces without changing line count and keep the remaining indentation spaces.
    /// Does nothing (and succeeds) for an invalid token, scope or node.
    pub fn erase_try(&self, span: impl Span) -> bool {
        if span.span_is_invalid() {
            return true;
        }
        let range = inclusive_range(span.span_start(), span.span_last());
        let content = self.bytes(range);
        let lines = content.iter().filter(|c| **c == b'\n').count();
        let spaces = content.iter().rev().take_while(|c| **c != b'\n').count();
        self.replace_range_try(range, &("\n".repeat(lines) + &" ".repeat(spaces)))
    }

    /// `erase_try`, for what must not overlap with a change already queued. Where it does all the same, a release
    /// build leaves the text as it is, like the original.
    pub fn erase(&self, span: impl Span) {
        let result = self.erase_try(span);
        debug_assert!(result || self.report_failure());
    }

    pub fn insert_before(&self, at: impl Place, content: &str) {
        let range = IndexRange::new(at.place_start() as i64, 0);
        self.mutations_.borrow_mut().push(Mutation::new(range, content));
    }

    /// `insert_before` with `prepend`: the new content goes to the start of the list of modifications.
    /// With this, in case of overlapping mutation, the last one added will be first.
    pub fn insert_before_prepend(&self, at: impl Place, content: &str) {
        let range = IndexRange::new(at.place_start() as i64, 0);
        self.mutations_.borrow_mut().insert(0, Mutation::new(range, content));
    }

    /// Insert after the place, and for a token after its trailing whitespace. The byte before the text
    /// (`usize::MAX`, from `start - 1`) is a place too.
    pub fn insert_after(&self, at: impl Place, content: &str) {
        let range = IndexRange::new(at.place_last().wrapping_add(1) as i64, 0);
        self.mutations_.borrow_mut().push(Mutation::new(range, content));
    }

    /// Insert a `#line` directive after the place. No file name is written for an empty one.
    pub fn insert_line_number(&self, at: impl Place, line: usize, filename: &str) {
        // An `int` in the original.
        let line = line as i32;
        let file = if filename.is_empty() { String::new() } else { format!(" \"{filename}\"") };
        self.insert_after(at, &format!("\n#line {line}{file}\n"));
    }

    /// Insert a preprocessor directive after the given token.
    /// This also inserts a line directive to keep correct error reporting.
    pub fn insert_directive(&self, at: Token<'_>, directive: &str) {
        self.insert_after(at, &format!("\n{directive}\n"));
        self.insert_line_number(at, at.line_number_at_end(), "");
        let last = at.str_index_last();
        // Without a line break the original counts from the byte before the text.
        let line_break = utils::rfind_from(&self.str_, b'\n', last.wrapping_add(1)).unwrap_or(usize::MAX);
        let spaces = last.wrapping_sub(line_break);
        debug_assert!(spaces <= self.str_.len());
        self.insert_after(at, &" ".repeat(spaces.min(self.str_.len())));
    }

    /// Return true if any mutation was applied. The lexer gets the new text, but keeps its old tokens until the next
    /// parse. `all_mutation_ordered`: they were queued in the order of their places, so they need no sorting.
    pub fn apply_mutations(&mut self, lexer: &mut LexerBase, all_mutation_ordered: bool) -> bool {
        let mut mutations = self.mutations_.take();
        if mutations.is_empty() {
            return false;
        }

        if all_mutation_ordered {
            debug_assert!(mutations.is_sorted_by_key(|mutation| mutation.src_range.start));
        } else {
            // Order mutations so that they can be applied in one pass.
            mutations.sort_by_key(|mutation| mutation.src_range.start);
        }

        // Make sure to pad the input string in case of insertion after the last char.
        let added_trailing_new_line = !self.str_.ends_with('\n');
        if added_trailing_new_line {
            self.str_.push('\n');
        }

        let input = self.str_.as_bytes();
        // Bytes, as a change may start or end inside of a character: the lexer cuts those that aren't ASCII.
        let mut result: Vec<u8> = Vec::with_capacity(input.len());

        let mut offset = 0;
        for mutation in &mutations {
            let start = mutation.src_range.start as usize;
            // Copy unchanged text.
            let unchanged = input.get(offset..start);
            debug_assert!(unchanged.is_some(), "overlapping mutations");
            result.extend_from_slice(unchanged.unwrap_or(&[]));
            // Append replacement.
            result.extend_from_slice(mutation.replacement.as_bytes());
            offset = start.saturating_add(mutation.src_range.size as usize);
        }
        result.extend_from_slice(input.get(offset..).unwrap_or(&[]));

        if added_trailing_new_line {
            result.pop();
        }
        self.str_ =
            String::from_utf8(result).unwrap_or_else(|err| String::from_utf8_lossy(err.as_bytes()).into_owned());
        // String has changed. Update the lexer's copy.
        lexer.buf.str_.clone_from(&self.str_);
        true
    }

    /// Get internal string. Does not apply pending mutation.
    pub fn str(&self) -> &str {
        &self.str_
    }

    /// For testing.
    pub fn serialize_mutations(&self) -> String {
        let mut out = String::new();
        for mutation in self.mutations_.borrow().iter() {
            let range = mutation.src_range;
            let text = String::from_utf8_lossy(self.bytes(range));
            out += &format!("Replace {} - {} \"{text}\" by \"{}\"\n", range.start, range.size, mutation.replacement);
        }
        out
    }
}

/// `operator<<` of a `std::vector<int>`, for `debug_print`.
fn vector_to_string(values: &[i32]) -> String {
    if values.is_empty() {
        return String::new();
    }
    let values: String = values.iter().map(|value| format!("{value},")).collect();
    format!("[{values}\u{8}]")
}

/// Parsing stopped at an error; which one is in the `ErrorHandler`. An exception in the original: here the steps
/// return it and `?` passes it on, up to the processor's `convert`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ParserException;

impl std::fmt::Display for ParserException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the shader source has an error")
    }
}

impl std::error::Error for ParserException {}

/// Structure holding an intermediate form of the source code.
/// It is made for fast traversal and mutation of source code.
///
/// It derefs to its `Parser`, so it passes where a `&ParserBase` is asked for; the functions of its `MutableString`
/// are its own too.
#[derive(Debug)]
pub struct IntermediateForm<'e> {
    pub mutable: MutableString,
    pub parser: Parser,
    pub report_error: &'e ErrorHandler,
    /// Set it before `set_str` or `parse`: only `Language::BSL` builds the tree of nodes.
    pub language: Language,
}

impl Deref for IntermediateForm<'_> {
    type Target = Parser;
    fn deref(&self) -> &Parser {
        &self.parser
    }
}

impl DerefMut for IntermediateForm<'_> {
    fn deref_mut(&mut self) -> &mut Parser {
        &mut self.parser
    }
}

/// The functions `IntermediateForm` has from `MutableString`.
macro_rules! from_mutable_string {
    ($($name:ident($($arg:ident: $type:ty),*) $(-> $result:ty)?;)*) => {
        $(
            #[doc = concat!("See `MutableString::", stringify!($name), "`.")]
            pub fn $name(&self, $($arg: $type),*) $(-> $result)? {
                self.mutable.$name($($arg),*)
            }
        )*
    };
}

impl<'e> IntermediateForm<'e> {
    /// `IntermediateForm<LexerFn, ParserFn>(input, report_error)`. An error if the text has one, or if one was already
    /// reported before.
    pub fn new(
        lexer_fn: LexerFn,
        parser_fn: ParserFn,
        input: &str,
        report_error: &'e ErrorHandler,
    ) -> Result<Self, ParserException> {
        let mut form = IntermediateForm {
            mutable: MutableString::new(input),
            parser: Parser::new(lexer_fn, parser_fn),
            report_error,
            language: Language::BLENDER_GLSL,
        };
        form.parse()?;
        Ok(form)
    }

    /// `IntermediateForm<LexerFn, ParserFn>(report_error)`: without a text, for `set_str`.
    pub fn new_empty(
        lexer_fn: LexerFn,
        parser_fn: ParserFn,
        report_error: &'e ErrorHandler,
    ) -> Result<Self, ParserException> {
        Self::new(lexer_fn, parser_fn, "", report_error)
    }

    from_mutable_string! {
        substr_range_inclusive(start: impl Place, end: impl Place) -> String;
        substr_range_inclusive_view(start: impl Place, end: impl Place) -> &str;
        replace_try(span: impl Span, replacement: &str) -> bool;
        replace_try_keep_whitespace(span: impl Span, replacement: &str) -> bool;
        replace(span: impl Span, replacement: &str);
        replace_keep_whitespace(span: impl Span, replacement: &str);
        erase_try(span: impl Span) -> bool;
        erase(span: impl Span);
        insert_before(at: impl Place, content: &str);
        insert_before_prepend(at: impl Place, content: &str);
        insert_after(at: impl Place, content: &str);
        insert_line_number(at: impl Place, line: usize, filename: &str);
        insert_directive(at: Token<'_>, directive: &str);
        str() -> &str;
        serialize_mutations() -> String;
    }

    /// Replace the text and parse it. Changes still queued stay queued, as in the original.
    /// After an error the form is still there to be read (`result_get`).
    pub fn set_str(&mut self, input: &str) -> Result<(), ParserException> {
        self.mutable.str_ = input.to_string();
        self.parse()
    }

    /// `operator()`, the main access operator. Returns the root scope (aka global scope).
    /// (`root()`, from `ParserBase`, is the root of the tree of nodes.)
    pub fn global_scope(&self) -> Scope<'_> {
        if self.parser.scope_types.is_empty() {
            return Scope::invalid(&self.parser);
        }
        Scope::new(&self.parser, 0)
    }

    /// Return true if any mutation was applied. The tokens are out of date until the next `parse`.
    // The original's `all_mutation_ordered` (here, in `apply_mutations` and in `result_get`) is never given by its
    // callers, so it is only on `MutableString::apply_mutations`.
    pub fn only_apply_mutations(&mut self) -> bool {
        self.mutable.apply_mutations(&mut self.parser.base.lex, false)
    }

    /// Apply pending mutations and parse the resulting string.
    /// Return true if any mutation was applied.
    pub fn apply_mutations(&mut self) -> Result<bool, ParserException> {
        let applied = self.only_apply_mutations();
        if applied {
            self.parse()?;
        }
        Ok(applied)
    }

    /// Apply mutations if any and get resulting string.
    pub fn result_get(&mut self) -> &str {
        self.only_apply_mutations();
        &self.mutable.str_
    }

    /// Parse the text again. An error also if one was reported before, by a step for instance.
    pub fn parse(&mut self) -> Result<(), ParserException> {
        self.parser.lexical_analysis(&self.mutable.str_);
        self.parser.semantic_analysis(self.report_error);
        if self.language == Language::BSL {
            self.parser.parse_bsl(self.report_error);
        }
        if self.report_error.has_error() {
            return Err(ParserException);
        }
        Ok(())
    }

    pub fn debug_print(&self) {
        println!("Input: \n{} \nEnd of Input\n", self.mutable.str_);
        println!("Token Types: \"{}\"", self.token_types_str());
        println!("Token scopes: \"{}\"", vector_to_string(&self.token_scope));
        println!("Scope Types: \"{}\"", self.scope_types_str());
    }

    pub fn debug_print_tokens(&self) {
        for tok in self.parser.base.tokens() {
            let scope = tok.scope();
            println!(
                "id:{} start:{} end:{} type:{} scope:{}({}) atom:{} str:\"{}\" followed_by_whitespace:{}",
                tok.index,
                tok.str_index_start(),
                tok.str_index_last_no_whitespace().wrapping_add(1),
                char::from(tok.type_().0),
                scope.index,
                scope.type_().as_char(),
                tok.atom(),
                tok.str(),
                i32::from(tok.followed_by_whitespace())
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form<'e>(input: &str, handler: &'e ErrorHandler) -> IntermediateForm<'e> {
        IntermediateForm::new(LexerFn::FullLexer, ParserFn::DummyParser, input, handler).unwrap()
    }

    #[test]
    fn replace_and_insert() {
        let handler = ErrorHandler::default();
        let mut parser = form("int a = b;", &handler);
        let (int, a, b) = (parser.get(0), parser.get(1), parser.get(3));
        parser.replace(int, "float ");
        parser.replace_keep_whitespace((a, a), "c");
        parser.insert_before(b, "1");
        parser.insert_before_prepend(b, "2");
        // Past the end of the text.
        parser.insert_after(parser.get(4), "x");
        assert_eq!(parser.substr_range_inclusive(a, b), "a = b");
        assert_eq!(parser.substr_range_inclusive_view(0, 2), "int");
        assert_eq!(parser.str(), "int a = b;");

        assert_eq!(parser.apply_mutations(), Ok(true));
        assert_eq!(parser.str(), "float c = 21b;x");
        assert_eq!(parser.token_types_str(), "AA=1;A");
        assert_eq!(parser.apply_mutations(), Ok(false));

        // Before the first byte, as `start - 1`.
        parser.insert_after(parser.get(0).str_index_start().wrapping_sub(1), "y");
        assert_eq!(parser.result_get(), "yfloat c = 21b;x");
    }

    #[test]
    fn erase_keeps_lines_and_indentation() {
        let handler = ErrorHandler::default();
        let mut parser = form("a {\n  b;\n  } c", &handler);
        parser.erase((parser.get(1), parser.get(4)));
        // Nothing to erase.
        parser.erase(parser.get(99));
        assert_eq!(parser.serialize_mutations(), "Replace 2 - 11 \"{\n  b;\n  } \" by \"\n\n    \"\n");
        assert_eq!(parser.result_get(), "a \n\n    c");
    }

    #[test]
    fn overlap() {
        let handler = ErrorHandler::default();
        let parser = form("a b c", &handler);
        assert!(parser.replace_try((parser.get(0), parser.get(1)), "x"));
        assert!(!parser.replace_try(parser.get(1), "y"));
        assert!(!parser.erase_try(parser.get(1)));
        assert!(parser.replace_try_keep_whitespace(parser.get(2), "z"));
        assert_eq!(parser.mutable.mutations_.borrow().len(), 2);
    }

    #[test]
    fn directives() {
        let handler = ErrorHandler::default();
        let mut parser = form("a;\n  b; c;\n", &handler);
        // After `b;`, on the line of `c`.
        parser.insert_directive(parser.get(3), "#endif");
        assert_eq!(parser.result_get(), "a;\n  b; \n#endif\n\n#line 2\n     c;\n");

        parser.set_str("a").unwrap();
        parser.insert_line_number(parser.get(0), 7, "f.hh");
        parser.insert_line_number(parser.get(0), usize::MAX, "");
        assert_eq!(parser.result_get(), "a\n#line 7 \"f.hh\"\n\n#line -1\n");
    }

    #[test]
    fn a_reported_error_stops() {
        let handler = ErrorHandler::new("f");
        let mut parser = form("a b", &handler);
        handler.report(parser.get(1), "Wrong");
        // Nothing to apply, nothing parsed.
        assert_eq!(parser.apply_mutations(), Ok(false));
        parser.erase(parser.get(0));
        assert_eq!(parser.apply_mutations(), Err(ParserException));
        assert_eq!(parser.result_get(), "  b");
        assert!(IntermediateForm::new_empty(LexerFn::FullLexer, ParserFn::DummyParser, &handler).is_err());
    }
}
