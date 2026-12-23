// SPDX-FileCopyrightText: 2025 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/token_stream.hh (v5.3.1).

//! The token stream and the arrays built from it: `LexerBase` (tokens), `ParserBase` (tokens, scopes and the
//! tree), and `Parser`, which knows which lexer and which parser fill them.
//!
//! The original's chain of base classes is a chain of fields here, each with `Deref` to the one inside:
//! `Parser` -> `ParserBase` -> `LexerBase` -> `lexit::TokenBuffer`. So `parser.size()` or `parser.str()` work on
//! any of them, and a `&Parser` passes where a `&ParserBase` is asked for. The template arguments of the original's
//! `Parser<LexerFn, ParserFn>` are two values given at construction, so no later function has type parameters.
//!
//! The member functions the original defines in `intermediate.cc` stand here too.

use std::cell::Cell;
use std::ops::{Deref, DerefMut};

use crate::ast;
use crate::enums::ScopeType;
use crate::lexit::tables::CHAR_CLASS_TABLE;
use crate::lexit::{CharClass, TokenBuffer, TokenType};
use crate::token::Token;
use crate::utils::{ErrorHandler, IndexRange};

/// `LexerBase::default_char_class_table`.
pub static DEFAULT_CHAR_CLASS_TABLE: [CharClass; 128] = CHAR_CLASS_TABLE;

/// `LexerBase::bsl_char_class_table`: as the default table, but line breaks are white space.
// Evaluated by the compiler: an index out of bounds would not build.
#[allow(clippy::indexing_slicing)]
pub static BSL_CHAR_CLASS_TABLE: [CharClass; 128] = {
    let mut table = CHAR_CLASS_TABLE;
    table[b'\n' as usize] = CharClass::WhiteSpace;
    // Make < and > separators in order to support template.
    // That means >= and <= need to be manually handled.
    table[b'<' as usize] = CharClass::Separator;
    table[b'>' as usize] = CharClass::Separator;
    table
};

/// Turns string into token.
#[derive(Clone, Debug, Default)]
pub struct LexerBase {
    pub buf: TokenBuffer,
}

impl Deref for LexerBase {
    type Target = TokenBuffer;
    fn deref(&self) -> &TokenBuffer {
        &self.buf
    }
}

impl DerefMut for LexerBase {
    fn deref_mut(&mut self) -> &mut TokenBuffer {
        &mut self.buf
    }
}

fn multi_tok_lookup(input: TokenType, s: &str) -> TokenType {
    match s {
        "==" => TokenType::Equal,
        "!=" => TokenType::NotEqual,
        "||" => TokenType::LogicalOr,
        "&&" => TokenType::LogicalAnd,
        "<<" => TokenType::LShift,
        "<=" => TokenType::LEqual,
        ">>" => TokenType::RShift,
        ">=" => TokenType::GEqual,
        "++" => TokenType::Increment,
        "+=" => TokenType::AssignAdd,
        "--" => TokenType::Decrement,
        "-=" => TokenType::AssignSub,
        "*=" => TokenType::AssignMul,
        "/=" => TokenType::AssignDiv,
        "##" => TokenType::DoubleHash,
        "<<=" => TokenType::AssignLShift,
        ">>=" => TokenType::AssignRShift,
        _ => input,
    }
}

/// The original finds the keyword through a perfect hash and then compares the text: the same answer.
fn type_lookup(s: &str) -> TokenType {
    match s {
        "do" => TokenType::Do,
        "if" => TokenType::If,
        "for" => TokenType::For,
        "case" => TokenType::Case,
        "else" => TokenType::Else,
        "enum" => TokenType::Enum,
        "this" => TokenType::This,
        "break" => TokenType::Break,
        "class" => TokenType::Class,
        "const" => TokenType::Const,
        "union" => TokenType::Union,
        "using" => TokenType::Using,
        "while" => TokenType::While,
        "inline" => TokenType::Inline,
        "public" => TokenType::Public,
        "return" => TokenType::Return,
        "static" => TokenType::Static,
        "struct" => TokenType::Struct,
        "switch" => TokenType::Switch,
        "default" => TokenType::Default,
        "private" => TokenType::Private,
        "continue" => TokenType::Continue,
        "template" => TokenType::Template,
        "typename" => TokenType::Typename,
        "constexpr" => TokenType::Constexpr,
        "namespace" => TokenType::Namespace,
        _ => TokenType::Word,
    }
}

impl LexerBase {
    /// The type of every token (without the terminating one).
    pub fn token_types(&self) -> &[TokenType] {
        self.buf.types.get(..self.buf.size as usize).unwrap_or(&[])
    }

    /// Compact visualization of token_types. `token_types` gives the same without a copy.
    pub fn token_types_str(&self) -> String {
        self.token_types().iter().map(|type_| char::from(type_.0)).collect()
    }

    /// Change words into keyword (ex: `if`, `struct`, `template`).
    pub fn identify_keywords(&mut self) {
        for i in 0..self.buf.size as i32 {
            let tok = self.buf.get(i);
            let type_ = match tok.type_() {
                TokenType::Word => type_lookup(tok.str()),
                TokenType::Number => continue,
                type_ => multi_tok_lookup(type_, tok.str()),
            };
            self.buf.set_type(i, type_);
        }
    }

    /// Change angle bracket tokens into template tokens if they match template condition.
    pub fn identify_template_tokens(&mut self) {
        for i in 1..self.buf.size as i32 {
            let type_ = self.buf.get(i).type_();
            if type_ != TokenType::AngleOpen && type_ != TokenType::AngleClose {
                continue;
            }
            let prev = self.buf.get(i - 1);
            let preceded_by_space = prev.followed_by_whitespace();
            // Rely on the fact that template are formatted without spaces but comparison isn't.
            if type_ == TokenType::AngleOpen {
                if (!preceded_by_space && prev != TokenType::AngleOpen) || prev == TokenType::Template {
                    self.buf.set_type(i, TokenType::TemplateOpen);
                }
            } else if !preceded_by_space && prev != TokenType::AngleClose && prev != TokenType::Minus {
                self.buf.set_type(i, TokenType::TemplateClose);
            }
        }
    }

    /// Undo the changes from identify_template_tokens.
    pub fn reset_template_tokens(&mut self) {
        for i in 1..self.buf.size as i32 {
            match self.buf.get(i).type_() {
                TokenType::TemplateOpen => self.buf.set_type(i, TokenType::AngleOpen),
                TokenType::TemplateClose => self.buf.set_type(i, TokenType::AngleClose),
                _ => {}
            }
        }
    }
}

/// `LexerFn`: which lexer fills the token stream.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LexerFn {
    /// Only support rough tokenization.
    SimpleLexer,
    /// Identify BSL keywords, and correctly identify float literals.
    FullLexer,
    /// From `expression.hh`. Same as FullLexer but considers angle brackets as multitokens, allowing
    /// identification of operators using them.
    ExpressionLexer,
}

impl LexerFn {
    pub fn lexical_analysis(self, lex: &mut LexerBase, input: &str) {
        match self {
            LexerFn::SimpleLexer => lex.process(input, &BSL_CHAR_CLASS_TABLE),
            LexerFn::FullLexer => {
                lex.process(input, &BSL_CHAR_CLASS_TABLE);
                lex.merge_complex_literals(true);
                lex.identify_keywords();
            }
            LexerFn::ExpressionLexer => {
                lex.process(input, &DEFAULT_CHAR_CLASS_TABLE);
                lex.merge_complex_literals(false);
                lex.identify_keywords();
            }
        }
    }
}

/// All in scope indices, -1 for none.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ScopeLinks {
    pub parent: i32,
    pub prev: i32,
    pub next: i32,
    pub child_first: i32,
    pub child_last: i32,
}

impl Default for ScopeLinks {
    fn default() -> Self {
        ScopeLinks { parent: -1, prev: -1, next: -1, child_first: -1, child_last: -1 }
    }
}

/// Create semantic scopes from token stream.
/// Also creates mapping table from token to scope to have bi-directional mapping.
#[derive(Clone, Debug, Default)]
pub struct ParserBase {
    pub lex: LexerBase,

    /// A monotonically increasing ID for each file included inside the compilation unit.
    /// A file is only assigned an ID before parsing symbols (after parsing includes).
    /// Used to order tokens from different included file.
    pub include_id: i32,

    // --- Structure of Array style data for scopes. ---
    /// Type of each scope. In a `Cell` because `Scope::set_type` tags scopes through a shared view.
    pub scope_types: Vec<Cell<ScopeType>>,
    /// Range of token per scope.
    pub scope_ranges: Vec<IndexRange>,
    /// Index of adjacent scopes.
    pub scope_links: Vec<ScopeLinks>,
    /// Index of bottom most scope per token.
    pub token_scope: Vec<i32>,

    // --- Abstract Syntax Tree. ---
    /// Flat array of nodes (nodes pointers are indices to this array).
    ///
    /// Nodes are stored in source order (not in logical execution order).
    /// This allow to have range based iterators follow the source order.
    /// Expressions need to use a parser to use logical execution order with operator precedence.
    pub ast_nodes: ast::Nodes,
}

impl Deref for ParserBase {
    type Target = LexerBase;
    fn deref(&self) -> &LexerBase {
        &self.lex
    }
}

impl DerefMut for ParserBase {
    fn deref_mut(&mut self) -> &mut LexerBase {
        &mut self.lex
    }
}

impl ParserBase {
    /// `operator[]`: return the i'th token.
    pub fn get(&self, i: i32) -> Token<'_> {
        Token::new(self, i64::from(i))
    }

    /// `begin()` to `end()`: every token but the terminating one.
    pub fn tokens(&self) -> impl Iterator<Item = Token<'_>> {
        (0..self.size() as i32).map(move |i| self.get(i))
    }

    pub fn front(&self) -> Token<'_> {
        self.get(0)
    }

    pub fn back(&self) -> Token<'_> {
        self.get(self.size() as i32 - 1)
    }

    /// The text from `start` to `end` (included).
    pub fn substr(&self, start: Token<'_>, end: Token<'_>, with_trailing_whitespaces: bool) -> &str {
        self.lex.buf.substr(start.lexit(), end.lexit(), with_trailing_whitespaces)
    }

    /// Compact visualization of scope_types.
    pub fn scope_types_str(&self) -> String {
        self.scope_types.iter().map(|type_| type_.get().as_char()).collect()
    }

    /// Fills `scope_types`, `scope_ranges` and `scope_links`.
    pub fn build_scope_tree(&mut self, err_handler: &ErrorHandler) {
        self.identify_template_tokens();

        let tree = crate::grammar::parse(self, err_handler);
        self.scope_types = tree.types;
        self.scope_ranges = tree.ranges;
        self.scope_links = tree.links;

        self.reset_template_tokens();

        debug_assert!(!self.scope_types.is_empty());
    }

    pub fn build_token_to_scope_map(&mut self) {
        self.token_scope.clear();
        self.token_scope.resize(self.lex.buf.size as usize + 1, 0);

        for (scope_id, range) in (0..).zip(&self.scope_ranges) {
            let first = range.start as usize;
            let tokens = self.token_scope.get_mut(first..first.saturating_add(range.size as usize));
            debug_assert!(tokens.is_some(), "scope outside of the tokens");
            if let Some(tokens) = tokens {
                tokens.fill(scope_id);
            }
        }

        debug_assert!(!self.scope_types.is_empty());
    }

    /// Fills `ast_nodes`.
    pub fn parse_bsl(&mut self, err_handler: &ErrorHandler) {
        self.identify_template_tokens();

        self.ast_nodes = crate::bsl::grammar::parse(self, err_handler);
        // Add a trailing Node to ease iterator implementations.
        self.ast_nodes.push(ast::NodeData::default());

        self.reset_template_tokens();
    }

    /// The node of the whole file (a `LocalScope`); invalid before `parse_bsl`. Defined in `bsl/grammar.cc`.
    pub fn root(&self) -> ast::LocalScope<'_> {
        ast::LocalScope::from(ast::Node::new(self, 0))
    }

    /// Defined in `bsl/grammar.cc`.
    pub fn print_ast(&self) {
        ast::Node::new(self, 0).print_ast();
    }
}

/// `ParserFn`: what is built from the token stream.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ParserFn {
    /// Don't do anything. No access to scopes is allowed.
    NullParser,
    /// Do not parse. Creates a single global scope containing all tokens.
    DummyParser,
    FullParser,
}

impl ParserFn {
    pub fn semantic_analysis(self, parser: &mut ParserBase, err_handler: &ErrorHandler) {
        match self {
            ParserFn::NullParser => {
                parser.scope_types.clear();
                parser.scope_ranges.clear();
            }
            ParserFn::DummyParser => {
                parser.scope_types = vec![Cell::new(ScopeType::Global)];
                parser.scope_ranges = vec![IndexRange::new(0, i64::from(parser.size()))];
                parser.build_token_to_scope_map();
            }
            ParserFn::FullParser => {
                parser.build_scope_tree(err_handler);
                parser.build_token_to_scope_map();
            }
        }
    }
}

/// `Parser<LexerFn, ParserFn>`.
#[derive(Clone, Debug)]
pub struct Parser {
    pub base: ParserBase,
    pub lexer_fn: LexerFn,
    pub parser_fn: ParserFn,
}

impl Deref for Parser {
    type Target = ParserBase;
    fn deref(&self) -> &ParserBase {
        &self.base
    }
}

impl DerefMut for Parser {
    fn deref_mut(&mut self) -> &mut ParserBase {
        &mut self.base
    }
}

impl Parser {
    pub fn new(lexer_fn: LexerFn, parser_fn: ParserFn) -> Self {
        Parser { base: ParserBase::default(), lexer_fn, parser_fn }
    }

    pub fn lexical_analysis(&mut self, input: &str) {
        self.lexer_fn.lexical_analysis(&mut self.base.lex, input);
    }

    pub fn semantic_analysis(&mut self, err_handler: &ErrorHandler) {
        self.parser_fn.semantic_analysis(&mut self.base, err_handler);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Tokens cut by hand (words, numbers and single characters), so these tests don't lean on the lexer.
    pub(crate) fn parser_from(text: &str) -> ParserBase {
        let mut parser = ParserBase::default();
        let is_word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
        let bytes = text.as_bytes();
        let buf = &mut parser.lex.buf;
        buf.str_ = text.to_string();
        let mut i = 0;
        while i < bytes.len() {
            buf.offsets.push(i as u32);
            let start = i;
            i += 1;
            while is_word(bytes[start]) && i < bytes.len() && is_word(bytes[i]) {
                i += 1;
            }
            buf.offsets_end.push(i as u32);
            buf.types.push(if bytes[start].is_ascii_digit() {
                TokenType::Number
            } else if is_word(bytes[start]) {
                TokenType::Word
            } else {
                TokenType(bytes[start])
            });
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
        }
        buf.size = buf.types.len() as u32;
        buf.types.push(TokenType::EndOfFile);
        buf.offsets.push(text.len() as u32);
        buf.offsets_end.push(text.len() as u32);
        buf.atoms.resize(buf.types.len(), 0);
        parser.lex.identify_keywords();
        parser
    }

    #[test]
    fn keywords() {
        let parser = parser_from("if (a) { return 1; } structs");
        assert_eq!(parser.token_types_str(), "i(A){r1;}A");
        assert_eq!(multi_tok_lookup(TokenType::AngleOpen, "<<="), TokenType::AssignLShift);
        assert_eq!(multi_tok_lookup(TokenType::Minus, "->"), TokenType::Minus);
    }

    #[test]
    fn template_tokens() {
        let mut parser = parser_from("template<A> x < y > z; vec<B<C>> v; a << b; p->q");
        let before = parser.token_types_str();
        assert_eq!(before, "t<A>A<A>A;A<A<A>>A;A<<A;A->A");
        parser.identify_template_tokens();
        // Without a space before it a bracket is a template's, but not in `<<`, `->`.
        assert_eq!(parser.token_types_str(), "tYAzA<A>A;AYAYAzzA;A<<A;A->A");
        parser.reset_template_tokens();
        assert_eq!(parser.token_types_str(), before);

        // After the keyword the space doesn't matter.
        let mut parser = parser_from("template <A>");
        parser.identify_template_tokens();
        assert_eq!(parser.token_types_str(), "tYAz");
    }

    #[test]
    fn token_to_scope_map() {
        let mut parser = parser_from("a { b c } d");
        parser.scope_types = vec![Cell::new(ScopeType::Global), Cell::new(ScopeType::Local)];
        parser.scope_ranges = vec![IndexRange::new(0, 7), IndexRange::new(1, 4)];
        parser.build_token_to_scope_map();
        assert_eq!(parser.token_scope, [0, 1, 1, 1, 1, 0, 0]);
        assert_eq!(parser.scope_types_str(), "GL");
        parser.scope_types[1].set(ScopeType::LoopBody);
        assert_eq!(parser.scope_types_str(), "Gp");
        assert_eq!(parser.substr(parser.get(1), parser.get(3), true), "{ b c ");
        assert_eq!(parser.substr(parser.get(1), parser.get(3), false), "{ b c");
    }

    #[test]
    fn dummy_and_null_parser() {
        let handler = ErrorHandler::default();
        let mut parser = parser_from("a b");
        ParserFn::DummyParser.semantic_analysis(&mut parser, &handler);
        assert_eq!(parser.scope_types_str(), "G");
        assert_eq!(parser.scope_ranges, [IndexRange::new(0, 2)]);
        assert_eq!(parser.token_scope, [0, 0, 0]);
        ParserFn::NullParser.semantic_analysis(&mut parser, &handler);
        assert_eq!(parser.scope_types_str(), "");
        assert!(!handler.has_error());
    }

    /// Needs `lexit`'s tokenizer.
    #[test]
    fn full_lexer() {
        let mut parser = Parser::new(LexerFn::FullLexer, ParserFn::DummyParser);
        parser.lexical_analysis("for (int i = 0; i != 10; i++) {\n  a += 1.5;\n}\n");
        parser.semantic_analysis(&ErrorHandler::default());
        assert_eq!(parser.token_types_str(), "f(AA=1;Ae1;AP){A01;}");
        assert_eq!(parser.get(17).str(), "1.5");
        assert_eq!(parser.scope_types_str(), "G");
    }
}
