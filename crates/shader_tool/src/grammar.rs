// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/grammar.cc (v5.3.1).

//! Grammar parsing of shader sources into the tree of scopes that the legacy compiler walks.
//! This need to be flexible enough to take as input MSL, GLSL, BSL and our intermediate macro heavy
//! language.
//!
//! `parse` is called from `ParserBase::build_scope_tree` (`token_stream.rs`).

use std::cell::Cell;

use crate::enums::ScopeType;
use crate::lexit::TokenType;
use crate::token::{Token, to_str};
use crate::token_stream::{ParserBase, ScopeLinks};
use crate::utils::{ErrorHandler, IndexRange};

/// `EXPRESSION_TOKENS`: what may stand in an expression beside words, literals and brackets.
fn is_expression_token(type_: TokenType) -> bool {
    matches!(
        type_,
        TokenType::Ampersand
            | TokenType::BitwiseNot
            | TokenType::Colon
            | TokenType::Decrement
            | TokenType::Divide
            | TokenType::Dot
            | TokenType::Equal
            | TokenType::GEqual
            | TokenType::GThan
            | TokenType::Increment
            | TokenType::LEqual
            | TokenType::LogicalAnd
            | TokenType::LogicalOr
            | TokenType::LThan
            | TokenType::Minus
            | TokenType::Modulo
            | TokenType::Multiply
            | TokenType::Not
            | TokenType::NotEqual
            | TokenType::Or
            | TokenType::Plus
            | TokenType::Question
            | TokenType::RShift
            | TokenType::LShift
            | TokenType::AssignAdd
            | TokenType::AssignSub
            | TokenType::AssignMul
            | TokenType::AssignDiv
            | TokenType::AssignLShift
            | TokenType::AssignRShift
            | TokenType::Xor
    )
}

/// The scopes of a file, as `ParserBase` keeps them: one entry per scope in each, in the order they open.
#[derive(Default)]
pub struct ScopeTree {
    pub types: Vec<Cell<ScopeType>>,
    pub ranges: Vec<IndexRange>,
    pub links: Vec<ScopeLinks>,
}

/// The scopes of the whole file. The template tokens must be identified before.
pub fn parse(parser: &ParserBase, error_handler: &ErrorHandler) -> ScopeTree {
    let predicted_scope_count = parser.size() as usize / 2;
    let mut p = ScopeParser::new(parser, parser.get(0), error_handler);
    p.tree.types.reserve(predicted_scope_count);
    p.tree.ranges.reserve(predicted_scope_count);
    p.tree.links.reserve(predicted_scope_count);
    p.translation_unit();
    p.tree
}

/// Simple Recursive Descent Parser that creates AST nodes.
/// For now, the AST nodes are just ranges of token (called Scopes) with a specific semantic
/// attached.
///
/// Since shader code transformations are happening on code still contains macros and preprocessor
/// directives, this parser need to be much less pedantic regarding the target syntax.
///
/// After an error the current token is the end-of-file one, so every rule ends by itself. The scopes open at that
/// moment stay open: they, and the global one, keep a range of one token.
struct ScopeParser<'a> {
    curr: Token<'a>,

    parser: &'a ParserBase,

    tree: ScopeTree,
    /// Index of the scope that is open, -1 for none.
    curr_node: i32,

    error_handler: &'a ErrorHandler,
}

impl<'a> ScopeParser<'a> {
    fn new(parser: &'a ParserBase, tok: Token<'a>, error_handler: &'a ErrorHandler) -> Self {
        ScopeParser { curr: tok, parser, tree: ScopeTree::default(), curr_node: -1, error_handler }
    }

    fn translation_unit(&mut self) {
        self.open_scope(self.curr, ScopeType::Global);
        // Skip first whitespace token if it exists.
        if self.peek() == TokenType::NewLine || self.peek() == TokenType::Space {
            self.next();
        }
        self.external_declaration();
        self.close_scope(self.parser.back(), ScopeType::Global);
        self.match_(TokenType::EndOfFile);
    }

    fn external_declaration(&mut self) {
        loop {
            match self.peek() {
                TokenType::Hash => self.preprocessor(),
                TokenType::SquareOpen => self.attribute_or_subscript(),
                TokenType::Namespace => self.namespace_declaration(),
                TokenType::Class | TokenType::Struct | TokenType::Union => self.struct_declaration(),
                TokenType::Enum => self.enum_declaration(),
                TokenType::ParOpen => self.function_definition(),
                TokenType::TemplateOpen => self.template_argument_list(),
                TokenType::Template => self.template_definition(),
                TokenType::Using => {
                    self.next();
                    self.match_if(TokenType::Namespace);
                    self.qualified_id();
                }
                TokenType::Assign => self.assignment(),
                // For C++/HLSL compatibility.
                TokenType::BracketOpen => self.local_scope(ScopeType::Local),
                // `static` is for C++ compatibility, `!=` and `-` for MSL matrix operators, `typename` for MSL / C++.
                TokenType::Const
                | TokenType::Colon
                | TokenType::Constexpr
                | TokenType::SemiColon
                | TokenType::Inline
                | TokenType::Static
                | TokenType::NotEqual
                | TokenType::Minus
                | TokenType::Typename
                | TokenType::Word => self.next(),
                TokenType::EndOfFile | TokenType::BracketClose => return,
                type_ => {
                    self.error(&format!("Unexpected token \"{}\": Expecting declaration", to_str(type_)));
                }
            }
        }
    }

    /// Example: `struct [[a]] A {}`.
    fn struct_declaration(&mut self) {
        self.match_any(&[TokenType::Struct, TokenType::Class, TokenType::Union]);
        // Optional attributes.
        if self.peek() == TokenType::SquareOpen {
            self.attribute();
        }

        if self.peek() == TokenType::BracketOpen {
            // Nameless struct
        } else {
            // Note we allow `struct A::B` syntax because it is used during namespace lowering.
            self.qualified_id();
            if self.peek() == TokenType::SemiColon {
                // Forward declaration.
                // Allowed because of shared C++ files which have C++ code not yet rejected.
                return;
            }
            if self.peek() == TokenType::Word {
                // Struct keyword usage in variable declaration.
                // Supported because of explicit host shared struct members and C++ shared code.
                self.next();
                return;
            }
        }
        // For specialization.
        if self.peek() == TokenType::TemplateOpen {
            self.template_argument_list();
            if self.peek() == TokenType::SemiColon {
                // Template explicit instantiation.
                return;
            }
        }
        self.open_scope(self.curr, ScopeType::Struct);
        self.match_(TokenType::BracketOpen);
        self.members_decl();
        self.close_scope(self.curr, ScopeType::Struct);
        self.match_(TokenType::BracketClose);
        // Support C-style anonymous struct for C compatibility.
        self.match_if(TokenType::Word);
        self.match_(TokenType::SemiColon);
    }

    fn members_decl(&mut self) {
        loop {
            match self.peek() {
                TokenType::Hash => self.preprocessor(),
                TokenType::SquareOpen => self.attribute_or_subscript(),
                TokenType::Private | TokenType::Public => {
                    self.next();
                    self.match_(TokenType::Colon);
                }
                // Nested class declaration.
                // Supported because of explicit host shared struct members and C++ shared code.
                TokenType::Class | TokenType::Struct => self.struct_declaration(),
                // Nested enum declaration.
                // Supported because of explicit host shared struct members.
                TokenType::Enum => {
                    if self.curr.next_n(2) == TokenType::Word {
                        self.next();
                    } else {
                        self.enum_declaration();
                    }
                }
                TokenType::Union => self.union_declaration(),
                TokenType::ParOpen => self.function_definition(),
                TokenType::TemplateOpen => self.template_argument_list(),
                TokenType::Template => self.template_definition(),
                TokenType::BracketClose => return,
                TokenType::Assign => self.assignment(),
                TokenType::Using => {
                    self.next();
                    self.match_if(TokenType::Namespace);
                }
                TokenType::Const
                | TokenType::Constexpr
                | TokenType::Static
                | TokenType::SemiColon
                | TokenType::Colon
                // For references.
                | TokenType::Ampersand
                // For MSL / C++.
                | TokenType::Inline
                | TokenType::Typename
                // For C++ bit-flags.
                | TokenType::Number
                // For C++ pointers.
                | TokenType::Star
                // For C++ constructor.
                | TokenType::Default
                | TokenType::Comma
                // For C++ operator.
                | TokenType::Equal
                | TokenType::Minus
                | TokenType::Plus
                | TokenType::Divide
                | TokenType::Word => self.next(),
                type_ => return self.unexpected_token(type_),
            }
        }
    }

    /// Example: `enum [[a]] A : a {}`.
    fn enum_declaration(&mut self) {
        self.match_(TokenType::Enum);
        // Optional class qualifier.
        self.match_if(TokenType::Class);
        // Optional attributes.
        if self.peek() == TokenType::SquareOpen {
            self.attribute();
        }
        self.match_if(TokenType::Word);
        if self.match_if(TokenType::Colon) {
            // Underlying type.
            self.match_(TokenType::Word);
        }

        self.open_scope(self.curr, ScopeType::Local);
        self.match_(TokenType::BracketOpen);
        self.enum_values();
        self.close_scope(self.curr, ScopeType::Local);
        self.match_(TokenType::BracketClose);
    }

    fn enum_values(&mut self) {
        loop {
            match self.peek() {
                TokenType::Hash => self.preprocessor(),
                TokenType::ParOpen => self.local_parenthesis(),
                TokenType::BracketClose => return,
                TokenType::Assign => self.assignment(),
                TokenType::Comma | TokenType::Word | TokenType::Number => self.next(),
                type_ => return self.unexpected_token(type_),
            }
        }
    }

    /// Example: `union {}`.
    fn union_declaration(&mut self) {
        self.match_(TokenType::Union);
        self.open_scope(self.curr, ScopeType::Local);
        self.match_(TokenType::BracketOpen);
        self.members_decl();
        self.close_scope(self.curr, ScopeType::Local);
        self.match_(TokenType::BracketClose);
    }

    fn template_definition(&mut self) {
        self.match_(TokenType::Template);

        if self.peek() == TokenType::Word || self.peek() == TokenType::Struct {
            // Template instantiation.
            return;
        }
        self.template_argument_list();
    }

    fn template_explicit_call(&mut self) {
        // As in the original: only an error if neither the `>` nor the `-` of `->` is there.
        if self.curr.prev() != TokenType::Dot
            && (self.curr.prev_n(1) != TokenType::AngleClose && self.curr.prev_n(2) != TokenType::Minus)
        {
            // Expected a method call.
            self.error("Expected explicit template method call");
        } else {
            self.match_(TokenType::Template);
        }
    }

    fn template_argument_list(&mut self) {
        self.open_scope(self.curr, ScopeType::Template);
        self.match_(TokenType::TemplateOpen);

        let mut in_argument = false;
        loop {
            match self.peek() {
                TokenType::Hash => self.preprocessor(),
                TokenType::TemplateOpen => self.template_argument_list(),
                TokenType::TemplateClose => {
                    self.end_argument(&mut in_argument, ScopeType::TemplateArg);
                    self.close_scope(self.curr, ScopeType::Template);
                    self.match_(TokenType::TemplateClose);
                    return;
                }
                TokenType::Comma => {
                    self.end_argument(&mut in_argument, ScopeType::TemplateArg);
                    self.next();
                }
                TokenType::Assign => {
                    if !in_argument {
                        // Expecting at least a type before an assignment.
                        self.match_(TokenType::Word);
                    }
                    // For MSL/C++ compatibility.
                    self.assignment();
                }
                // For C++ shared headers.
                TokenType::Star
                // Used during union processing.
                | TokenType::Class
                | TokenType::Struct
                // Could be removed if using qualified_id().
                | TokenType::Colon
                | TokenType::LThan
                | TokenType::Plus
                | TokenType::Minus
                | TokenType::Divide
                | TokenType::Modulo
                | TokenType::GThan
                | TokenType::LEqual
                | TokenType::GEqual
                | TokenType::Equal
                | TokenType::Const
                | TokenType::Word
                | TokenType::Number
                | TokenType::Enum
                | TokenType::Typename => {
                    self.begin_argument(&mut in_argument, ScopeType::TemplateArg);
                    self.next();
                }
                type_ => return self.unexpected_token(type_),
            }
        }
    }

    /// Example: `A::T<t> A::B<T>(){}`.
    fn function_definition(&mut self) {
        self.function_argument_list();
        self.match_if(TokenType::Const);
        if self.match_if(TokenType::SemiColon) {
            // Template instantiation or forward declaration.
            return;
        }
        if self.peek() == TokenType::BracketOpen {
            self.local_scope(ScopeType::Function);
        }
        // Else a function call.
        // Could eventually become an error but is currently used by create info macros.
    }

    fn assignment(&mut self) {
        self.open_scope(self.curr, ScopeType::Assignment);
        self.match_(TokenType::Assign);

        loop {
            match self.peek() {
                TokenType::Hash => self.preprocessor(),
                TokenType::Template => self.template_explicit_call(),
                TokenType::TemplateOpen => self.template_argument_list(),
                TokenType::ParOpen => self.function_call_or_local_parenthesis(),
                TokenType::SquareOpen => self.subscript(),
                TokenType::BracketOpen => self.local_scope(ScopeType::Local),
                TokenType::Assign => {
                    self.close_scope(self.curr.prev(), ScopeType::Assignment);
                    self.assignment();
                    return;
                }
                TokenType::ParClose
                | TokenType::BracketClose
                | TokenType::TemplateClose
                | TokenType::Comma
                | TokenType::SemiColon => {
                    self.close_scope(self.curr.prev(), ScopeType::Assignment);
                    return;
                }
                // `default` is for C++ constructors, `typename` for MSL / C++.
                TokenType::This
                | TokenType::Default
                | TokenType::Typename
                | TokenType::Word
                | TokenType::String
                | TokenType::Number => self.next(),
                type_ if is_expression_token(type_) => self.next(),
                type_ => return self.unexpected_token(type_),
            }
        }
    }

    fn local_scope(&mut self, type_: ScopeType) {
        self.open_scope(self.curr, type_);
        self.match_(TokenType::BracketOpen);

        loop {
            match self.peek() {
                TokenType::Hash => self.preprocessor(),
                TokenType::Template => self.template_explicit_call(),
                TokenType::TemplateOpen => self.template_argument_list(),
                TokenType::BracketOpen => self.local_scope(ScopeType::Local),
                TokenType::BracketClose => {
                    self.close_scope(self.curr, type_);
                    self.match_(TokenType::BracketClose);
                    return;
                }
                TokenType::ParOpen => self.function_call_or_local_parenthesis(),
                TokenType::SquareOpen => self.attribute_or_subscript(),
                TokenType::Assign => self.assignment(),
                TokenType::For => self.for_loop(),
                TokenType::While => self.while_loop(),
                TokenType::Do => self.do_while_loop(),
                TokenType::Switch => self.switch_statement(),
                TokenType::If => {
                    self.next();
                    self.condition(1, ScopeType::Local);
                }
                TokenType::Else => {
                    self.next();
                    if self.peek() != TokenType::If {
                        self.local_scope(ScopeType::Local);
                    }
                }
                TokenType::Using => {
                    self.next();
                    self.match_if(TokenType::Namespace);
                    self.qualified_id();
                }
                // `case` and `default` are for switch cases, `typename` for MSL / C++.
                TokenType::Static
                | TokenType::This
                | TokenType::Case
                | TokenType::Default
                | TokenType::Comma
                | TokenType::Break
                | TokenType::Const
                | TokenType::Constexpr
                | TokenType::Continue
                | TokenType::Return
                | TokenType::SemiColon
                | TokenType::Word
                | TokenType::String
                | TokenType::Number
                | TokenType::Typename => self.next(),
                token_type if is_expression_token(token_type) => self.next(),
                token_type => return self.unexpected_token(token_type),
            }
        }
    }

    fn switch_statement(&mut self) {
        self.match_(TokenType::Switch);
        self.condition(1, ScopeType::SwitchArg);
        self.local_scope(ScopeType::SwitchBody);
    }

    fn for_loop(&mut self) {
        self.match_(TokenType::For);
        self.condition(3, ScopeType::LoopArgs);
        self.local_scope(ScopeType::LoopBody);
    }

    fn while_loop(&mut self) {
        self.match_(TokenType::While);
        self.condition(1, ScopeType::LoopArgs);
        self.local_scope(ScopeType::LoopBody);
    }

    fn do_while_loop(&mut self) {
        self.match_(TokenType::Do);
        self.local_scope(ScopeType::LoopBody);
        self.match_(TokenType::While);
        self.condition(1, ScopeType::LoopArgs);
    }

    fn condition(&mut self, arg_needed: i32, type_: ScopeType) {
        self.match_if(TokenType::Constexpr);

        self.open_scope(self.curr, type_);
        self.match_(TokenType::ParOpen);

        let mut arg_count = 0;
        // Only the arguments of a loop get a scope.
        let mut in_argument = false;
        loop {
            match self.peek() {
                TokenType::Hash => self.preprocessor(),
                TokenType::ParOpen => {
                    if !in_argument {
                        if type_ == ScopeType::LoopArgs {
                            self.open_scope(self.curr, ScopeType::LoopArg);
                        }
                        in_argument = true;
                    }
                    self.function_call_or_local_parenthesis();
                }
                TokenType::ParClose => {
                    arg_count += 1;
                    if in_argument && type_ == ScopeType::LoopArgs {
                        self.close_scope(self.curr.prev(), ScopeType::LoopArg);
                    }
                    self.close_scope(self.curr, type_);
                    if arg_count < arg_needed {
                        // Error about missing semicolon.
                        self.error("Missing loop or conditional statement");
                        return;
                    }
                    self.match_(TokenType::ParClose);
                    // Optional attribute.
                    if self.peek() == TokenType::SquareOpen {
                        self.attribute();
                    }
                    return;
                }
                TokenType::SemiColon => {
                    arg_count += 1;
                    if arg_count == arg_needed {
                        // Error about extra semicolon.
                        self.error("Extraneous loop or conditional statement");
                        return;
                    }
                    if in_argument && type_ == ScopeType::LoopArgs {
                        in_argument = false;
                        self.close_scope(self.curr.prev(), ScopeType::LoopArg);
                    }
                    self.next();
                }
                TokenType::SquareOpen => self.subscript(),
                // `=` because LEqual and GEqual might not be parsed.
                token_type
                    if matches!(
                        token_type,
                        TokenType::Comma | TokenType::This | TokenType::Word | TokenType::Number | TokenType::Assign
                    ) || is_expression_token(token_type) =>
                {
                    if !in_argument {
                        if type_ == ScopeType::LoopArgs {
                            self.open_scope(self.curr, ScopeType::LoopArg);
                        }
                        in_argument = true;
                    }
                    self.next();
                }
                token_type => return self.unexpected_token(token_type),
            }
        }
    }

    fn function_argument_list(&mut self) {
        self.open_scope(self.curr, ScopeType::FunctionArgs);
        self.match_(TokenType::ParOpen);

        let mut in_argument = false;
        loop {
            match self.peek() {
                TokenType::Hash => self.preprocessor(),
                TokenType::ParOpen => {
                    // Expecting at least a type before a function call could be enabled once we get rid of all
                    // global level macros.
                    self.begin_argument(&mut in_argument, ScopeType::FunctionArg);
                    self.function_call_or_local_parenthesis();
                }
                TokenType::BracketOpen => {
                    if !in_argument {
                        // Expecting at least a type before a function call.
                        self.match_(TokenType::Word);
                    }
                    // For initializer list constructor of parameters.
                    self.local_scope(ScopeType::Local);
                }
                TokenType::TemplateOpen => self.template_argument_list(),
                TokenType::ParClose => {
                    self.end_argument(&mut in_argument, ScopeType::FunctionArg);
                    self.close_scope(self.curr, ScopeType::FunctionArgs);
                    self.match_(TokenType::ParClose);
                    return;
                }
                TokenType::Comma => {
                    self.end_argument(&mut in_argument, ScopeType::FunctionArg);
                    self.next();
                }
                TokenType::SquareOpen => {
                    self.begin_argument(&mut in_argument, ScopeType::FunctionArg);
                    self.attribute_or_subscript();
                }
                TokenType::Assign => {
                    if !in_argument {
                        // Expecting at least a type before an assignment.
                        self.match_(TokenType::Word);
                    }
                    self.assignment();
                }
                // Strings are needed for legacy create info, the expression tokens for some macros.
                type_
                    if matches!(
                        type_,
                        TokenType::String
                            | TokenType::Word
                            | TokenType::Number
                            | TokenType::Const
                            | TokenType::Constexpr
                    ) || is_expression_token(type_) =>
                {
                    self.begin_argument(&mut in_argument, ScopeType::FunctionArg);
                    self.next();
                }
                type_ => return self.unexpected_token(type_),
            }
        }
    }

    fn function_call_or_local_parenthesis(&mut self) {
        let prev = self.curr.prev().type_();
        if prev == TokenType::Word || prev == TokenType::TemplateClose {
            self.function_call();
        } else {
            self.local_parenthesis();
        }
    }

    fn local_parenthesis(&mut self) {
        self.open_scope(self.curr, ScopeType::Local);
        self.match_(TokenType::ParOpen);

        loop {
            match self.peek() {
                TokenType::Hash => self.preprocessor(),
                TokenType::ParOpen => self.function_call_or_local_parenthesis(),
                TokenType::ParClose => {
                    self.close_scope(self.curr, ScopeType::Local);
                    self.match_(TokenType::ParClose);
                    return;
                }
                TokenType::SquareOpen => self.subscript(),
                // `=` because LEqual and GEqual might not be parsed.
                TokenType::This
                | TokenType::Comma
                | TokenType::Number
                | TokenType::Word
                | TokenType::String
                | TokenType::Assign => self.next(),
                type_ if is_expression_token(type_) => self.next(),
                type_ => return self.unexpected_token(type_),
            }
        }
    }

    fn function_call(&mut self) {
        self.open_scope(self.curr, ScopeType::FunctionCall);
        self.match_(TokenType::ParOpen);

        let mut in_argument = false;
        loop {
            match self.peek() {
                TokenType::Hash => self.preprocessor(),
                TokenType::ParOpen => {
                    self.begin_argument(&mut in_argument, ScopeType::FunctionParam);
                    self.function_call_or_local_parenthesis();
                }
                TokenType::ParClose => {
                    self.end_argument(&mut in_argument, ScopeType::FunctionParam);
                    self.close_scope(self.curr, ScopeType::FunctionCall);
                    self.match_(TokenType::ParClose);
                    return;
                }
                TokenType::Template => self.template_explicit_call(),
                TokenType::TemplateOpen => self.template_argument_list(),
                TokenType::BracketOpen => self.local_scope(ScopeType::Local),
                TokenType::Comma => {
                    self.end_argument(&mut in_argument, ScopeType::FunctionParam);
                    self.next();
                }
                TokenType::SquareOpen => self.subscript(),
                // `=` because LEqual and GEqual might not be parsed.
                type_
                    if matches!(
                        type_,
                        TokenType::Number | TokenType::Word | TokenType::String | TokenType::This | TokenType::Assign
                    ) || is_expression_token(type_) =>
                {
                    self.begin_argument(&mut in_argument, ScopeType::FunctionParam);
                    self.next();
                }
                type_ => return self.unexpected_token(type_),
            }
        }
    }

    fn attribute_or_subscript(&mut self) {
        if self.curr.next() == TokenType::SquareOpen {
            self.attribute();
        } else {
            self.subscript();
        }
    }

    fn subscript(&mut self) {
        self.open_scope(self.curr, ScopeType::Subscript);
        self.match_(TokenType::SquareOpen);
        if self.peek() == TokenType::SquareOpen {
            self.error("Unexpected attribute specifier");
            return;
        }

        loop {
            match self.peek() {
                TokenType::Hash => self.preprocessor(),
                TokenType::ParOpen => self.function_call_or_local_parenthesis(),
                TokenType::SquareOpen => self.subscript(),
                TokenType::SquareClose => {
                    self.close_scope(self.curr, ScopeType::Subscript);
                    self.match_(TokenType::SquareClose);
                    return;
                }
                // `,` is for structure binding, `=` because LEqual and GEqual might not be parsed.
                TokenType::Comma | TokenType::Number | TokenType::Word | TokenType::This | TokenType::Assign => {
                    self.next();
                }
                type_ if is_expression_token(type_) => self.next(),
                type_ => return self.unexpected_token(type_),
            }
        }
    }

    fn attribute(&mut self) {
        self.open_scope(self.curr, ScopeType::Subscript);
        self.match_(TokenType::SquareOpen);
        self.open_scope(self.curr, ScopeType::Attributes);
        self.match_(TokenType::SquareOpen);

        let mut in_attribute = false;
        loop {
            match self.peek() {
                TokenType::SquareClose => {
                    self.end_argument(&mut in_attribute, ScopeType::Attribute);
                    self.close_scope(self.curr, ScopeType::Attributes);
                    self.match_(TokenType::SquareClose);
                    self.close_scope(self.curr, ScopeType::Subscript);
                    self.match_(TokenType::SquareClose);
                    // Attributes can be chained.
                    if self.peek() == TokenType::SquareOpen {
                        self.attribute();
                    }
                    return;
                }
                TokenType::ParOpen => self.function_call(),
                TokenType::Comma => {
                    self.end_argument(&mut in_attribute, ScopeType::Attribute);
                    self.next();
                }
                TokenType::Word => {
                    self.begin_argument(&mut in_attribute, ScopeType::Attribute);
                    self.next();
                }
                type_ => return self.unexpected_token(type_),
            }
        }
    }

    /// Example: `namespace A::B {}`.
    fn namespace_declaration(&mut self) {
        self.match_(TokenType::Namespace);
        self.qualified_id();
        self.open_scope(self.curr, ScopeType::Namespace);
        self.match_(TokenType::BracketOpen);
        self.external_declaration();
        self.close_scope(self.curr, ScopeType::Namespace);
        self.match_(TokenType::BracketClose);
    }

    /// Example: `A::B`.
    fn qualified_id(&mut self) {
        self.match_(TokenType::Word);
        while self.peek() == TokenType::Colon {
            self.match_(TokenType::Colon);
            self.match_(TokenType::Colon);
            self.match_(TokenType::Word);
        }
    }

    /// Example: `#define A\n`.
    fn preprocessor(&mut self) {
        self.open_scope(self.curr, ScopeType::Preprocessor);

        let mut tok_id = self.curr.index;
        loop {
            let tok = self.parser.get(tok_id);
            if tok.type_() == TokenType::EndOfFile {
                tok_id -= 1;
                break;
            }
            if has_unescaped_new_line(tok.str_with_whitespace()) {
                break;
            }
            tok_id += 1;
        }
        self.curr = self.parser.get(tok_id);
        self.close_scope(self.curr, ScopeType::Preprocessor);
        self.next();
    }

    /// Opens the scope of an argument at the current token, unless one is open.
    fn begin_argument(&mut self, in_argument: &mut bool, type_: ScopeType) {
        if !*in_argument {
            self.open_scope(self.curr, type_);
            *in_argument = true;
        }
    }

    /// Closes the scope of the argument that is open, if any, before the current token.
    fn end_argument(&mut self, in_argument: &mut bool, type_: ScopeType) {
        if *in_argument {
            *in_argument = false;
            self.close_scope(self.curr.prev(), type_);
        }
    }

    fn open_scope(&mut self, tok: Token<'a>, type_: ScopeType) {
        let index = self.tree.types.len() as i32;
        self.tree.types.push(Cell::new(type_));
        self.tree.ranges.push(IndexRange::new(i64::from(tok.index), 1));

        let mut links = ScopeLinks { parent: self.curr_node, ..ScopeLinks::default() };
        if let Some(parent_links) = self.links_mut(links.parent) {
            if parent_links.child_first == -1 {
                parent_links.child_first = index;
            }
            links.prev = parent_links.child_last;
            parent_links.child_last = index;
        }
        if let Some(prev_links) = self.links_mut(links.prev) {
            prev_links.next = index;
        }
        self.tree.links.push(links);

        self.curr_node = index;
    }

    /// Does nothing if the scope that is open is of another type (after an error).
    fn close_scope(&mut self, tok: Token<'a>, type_: ScopeType) {
        let Ok(node) = usize::try_from(self.curr_node) else { return };
        if self.tree.types.get(node).map(Cell::get) != Some(type_) {
            return;
        }
        // On error/EOF unwind, `tok` is invalid: extend the scope to the last token.
        let end = if tok.is_valid() { i64::from(tok.index) } else { i64::from(self.parser.size()) };
        if let Some(range) = self.tree.ranges.get_mut(node) {
            range.size = end - range.start + 1;
        }
        self.curr_node = self.tree.links.get(node).map_or(-1, |links| links.parent);
    }

    /// The links of a scope, `None` for the index -1.
    fn links_mut(&mut self, index: i32) -> Option<&mut ScopeLinks> {
        usize::try_from(index).ok().and_then(|index| self.tree.links.get_mut(index))
    }

    fn peek(&self) -> TokenType {
        self.curr.type_()
    }

    fn error(&mut self, str_: &str) {
        self.error_handler.report(self.curr, str_);
        // Set token to EndOfFile/Invalid.
        self.curr = Token::invalid(self.parser);
    }

    fn unexpected_token(&mut self, type_: TokenType) {
        self.error(&format!("Unexpected token \"{}\"", to_str(type_)));
    }

    /// `match(expected)`. It goes to the next token also after an error, which stays at the end.
    fn match_(&mut self, expected: TokenType) {
        self.match_any(&[expected]);
    }

    /// `match(expected, expected2, ...)`.
    fn match_any(&mut self, expected: &[TokenType]) {
        if !expected.contains(&self.peek()) {
            let names: Vec<String> = expected.iter().map(|type_| format!("\"{}\"", to_str(*type_))).collect();
            let got = to_str(self.peek());
            self.error(&format!("Syntax Error: Expected token {} but got \"{got}\"", names.join(" or ")));
        }
        self.next();
    }

    /// Only go to next token if matching an optional token.
    fn match_if(&mut self, expected: TokenType) -> bool {
        if self.peek() == expected {
            self.next();
            return true;
        }
        false
    }

    fn next(&mut self) {
        self.curr = self.curr.next();
    }
}

/// Whether a token's text (with the white space after it) ends a line, and not only with a `\` before the break.
fn has_unescaped_new_line(tok_str: &str) -> bool {
    let bytes = tok_str.as_bytes();
    bytes.iter().enumerate().any(|(i, c)| *c == b'\n' && (i == 0 || bytes.get(i - 1) != Some(&b'\\')))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token_stream::{LexerFn, Parser, ParserFn};

    fn parsed(input: &str) -> (Parser, String) {
        let handler = ErrorHandler::default();
        let mut parser = Parser::new(LexerFn::FullLexer, ParserFn::FullParser);
        parser.lexical_analysis(input);
        parser.semantic_analysis(&handler);
        (parser, handler.error().map_or(String::new(), |err| err.message))
    }

    fn ranges(parser: &Parser) -> Vec<(i64, i64)> {
        parser.scope_ranges.iter().map(|range| (range.start, range.size)).collect()
    }

    #[test]
    fn function() {
        let (parser, error) = parsed("int f(int a, int b) { return g(a); }");
        assert_eq!(error, "");
        assert_eq!(parser.scope_types_str(), "GfggFcm");
        assert_eq!(ranges(&parser), [(0, 17), (2, 7), (3, 2), (6, 2), (9, 8), (12, 3), (13, 1)]);
        assert_eq!(parser.token_scope, [0, 0, 1, 2, 2, 1, 3, 3, 1, 4, 4, 4, 5, 6, 5, 4, 4, 0]);
        let links: Vec<[i32; 5]> = parser
            .scope_links
            .iter()
            .map(|links| [links.parent, links.prev, links.next, links.child_first, links.child_last])
            .collect();
        assert_eq!(
            links,
            [
                [-1, -1, -1, 1, 4],
                [0, -1, 4, 2, 3],
                [1, -1, 3, -1, -1],
                [1, 2, -1, -1, -1],
                [0, 1, -1, 5, 5],
                [4, -1, -1, 6, 6],
                [5, -1, -1, -1, -1],
            ]
        );
    }

    #[test]
    fn loops_and_conditions() {
        // Only the arguments of a loop have scopes of their own.
        let (parser, error) =
            parsed("void f() { for (;i < 2; i++) {} if (a) {} else {} switch (a) {} do {} while (b); }");
        assert_eq!(error, "");
        assert_eq!(parser.scope_types_str(), "GfFlrrpLLLwWplr");
    }

    #[test]
    fn template_brackets() {
        let (parser, error) = parsed("template<typename T, int N> T f();");
        assert_eq!(error, "");
        assert_eq!(parser.scope_types_str(), "GTttf");
        assert_eq!(ranges(&parser), [(0, 13), (1, 7), (2, 2), (5, 2), (10, 2)]);
        // They are angle brackets again after the scopes are made.
        assert_eq!(parser.token_types_str(), "t<BA,AA>AA();");
    }

    #[test]
    fn preprocessor_ends_with_the_line() {
        let (parser, error) = parsed("#define A \\\n 1\nint b = 2;\n#endif");
        assert_eq!(error, "");
        assert_eq!(parser.scope_types_str(), "GPaP");
        assert_eq!(ranges(&parser), [(0, 12), (0, 5), (7, 2), (10, 2)]);
    }

    #[test]
    fn error_leaves_scopes_open() {
        let (parser, error) = parsed("void f() { @ }");
        assert_eq!(error, "Unexpected token \"@\"");
        assert_eq!(parser.scope_types_str(), "GfF");
        assert_eq!(ranges(&parser), [(0, 1), (2, 2), (4, 1)]);

        let (parser, error) = parsed("int a = );");
        assert_eq!(error, "Unexpected token \")\": Expecting declaration");
        assert_eq!(parser.scope_types_str(), "Ga");
        assert_eq!(ranges(&parser), [(0, 5), (2, 1)]);

        // Without its bracket the namespace ends with the terminating token.
        let (parser, error) = parsed("namespace A { int a;");
        assert_eq!(error, "Syntax Error: Expected token \"}\" but got \"EOF\"");
        assert_eq!(parser.scope_types_str(), "GN");
        assert_eq!(ranges(&parser), [(0, 6), (2, 5)]);
    }
}
