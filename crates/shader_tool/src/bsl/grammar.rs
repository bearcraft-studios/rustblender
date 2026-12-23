// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/bsl/grammar.cc (v5.3.1).

//! Grammar parsing and AST building of shader sources.
//! This need to be flexible enough to take as input MSL, GLSL, BSL and our intermediate macro heavy
//! language.
//!
//! `parse` is called from `ParserBase::parse_bsl` (`token_stream.rs`), where `ParserBase::root` and `print_ast`
//! stand too.

use crate::ast::{NodeData, NodeID, NodeType, Nodes};
use crate::lexit::TokenType;
use crate::token::{Token, to_str};
use crate::token_stream::ParserBase;
use crate::utils::ErrorHandler;

/// The nodes of the whole file, without the trailing invalid one. The template tokens must be identified before.
pub fn parse(parser: &ParserBase, error_handler: &ErrorHandler) -> Nodes {
    let mut p = BSLParser::new(parser, parser.get(0), error_handler);
    p.translation_unit();
    p.nodes
}

/// What a failed try at a declaration goes back to.
struct ParserState<'a> {
    curr: Token<'a>,
    curr_node: NodeID,
    node_count: usize,
    node: Option<NodeData>,
}

/// Simple Recursive Descent Parser that creates AST nodes.
///
/// Follows the Blender Shading Language Specification.
///
/// After an error the current token is the end-of-file one, so every rule ends by itself.
pub struct BSLParser<'a> {
    curr: Token<'a>,

    parser: &'a ParserBase,

    pub nodes: Nodes,
    curr_node: NodeID,

    error_handler: &'a ErrorHandler,

    /// Reporting error is super costly (has to find the source filename and line).
    /// Disable it when doing backtracing.
    no_error: bool,
}

impl<'a> BSLParser<'a> {
    pub fn new(parser: &'a ParserBase, tok: Token<'a>, error_handler: &'a ErrorHandler) -> Self {
        BSLParser { curr: tok, parser, nodes: Nodes::new(), curr_node: -1, error_handler, no_error: false }
    }

    /// `NODE(type)`: what `body` parses becomes a new node, the last child of the current one. In the original the
    /// node lasts to the end of the block; here the rest of the block is `body`, and its `return` leaves only it.
    fn node<R>(&mut self, type_: NodeType, body: impl FnOnce(&mut Self) -> R) -> R {
        self.push_node(type_);
        let result = body(self);
        self.pop_node();
        result
    }

    fn push_node(&mut self, type_: NodeType) {
        let id = self.nodes.len() as NodeID;
        let node = NodeData::new(&mut self.nodes, id, self.curr_node, self.curr, type_);
        self.nodes.push(node);
        self.curr_node = id;
    }

    fn pop_node(&mut self) {
        debug_assert!(self.curr_node != -1);
        let back = self.curr.index - 1;
        if let Some(node) = self.curr_node_mut() {
            node.back = back;
            self.curr_node = node.parent;
        }
    }

    /// `nodes[curr_node]`.
    fn curr_node_mut(&mut self) -> Option<&mut NodeData> {
        usize::try_from(self.curr_node).ok().and_then(|id| self.nodes.get_mut(id))
    }

    /// `nodes[curr_node].type = ...`.
    fn set_curr_node_type(&mut self, type_: NodeType) {
        if let Some(node) = self.curr_node_mut() {
            node.type_ = type_;
        }
    }

    pub fn translation_unit(&mut self) {
        self.node(NodeType::LocalScope, |p| {
            // Skip first whitespace token if it exists.
            if p.peek() == TokenType::NewLine || p.peek() == TokenType::Space {
                p.next();
            }
            p.external_decl();
            p.match_(TokenType::EndOfFile);
        });
    }

    fn external_decl(&mut self) {
        loop {
            match self.peek() {
                TokenType::Hash => self.preprocessor_directive(),
                TokenType::Namespace => self.namespace_decl(),
                TokenType::Using => self.using_statement(),
                TokenType::Union | TokenType::Class | TokenType::Struct => self.struct_decl_or_var_decl(false),
                TokenType::Enum => self.enum_decl(),
                TokenType::Template => self.template_decl_or_spec_or_inst(),
                // The square bracket is for attributes.
                TokenType::SquareOpen
                | TokenType::Const
                | TokenType::Constexpr
                | TokenType::Static
                | TokenType::Inline
                | TokenType::Word => self.pipeline_or_func_or_var_decl(),
                // The closing bracket is for namespaces.
                TokenType::EndOfFile | TokenType::BracketClose => return,
                type_ => {
                    self.error(&format!("Unexpected token \"{}\", expected declaration", to_str(type_)));
                    return;
                }
            }
        }
    }

    /// Example: `#define A\n`.
    fn preprocessor_directive(&mut self) {
        self.node(NodeType::Preprocessor, |p| {
            let mut tok_id = p.curr.index;
            loop {
                let tok = p.parser.get(tok_id);
                if tok.type_() == TokenType::EndOfFile {
                    tok_id -= 1;
                    break;
                }
                if has_unescaped_new_line(tok.str_with_whitespace()) {
                    break;
                }
                tok_id += 1;
            }
            p.curr = p.parser.get(tok_id + 1);
        });
    }

    /// Example: `namespace A::B {}`.
    fn namespace_decl(&mut self) {
        self.node(NodeType::Namespace, |p| {
            p.match_(TokenType::Namespace);
            p.qualified_id(false);
            p.node(NodeType::LocalScope, |p| {
                p.match_(TokenType::BracketOpen);
                p.external_decl();
                p.match_(TokenType::BracketClose);
            });
        });
    }

    /// Example : `struct [[a]] A {}`.
    fn struct_decl(&mut self, expect_template_params: bool, expect_body: bool) -> bool {
        self.node(NodeType::ClassDecl, |p| {
            p.match_any(&[TokenType::Union, TokenType::Struct, TokenType::Class]);
            // Optional attributes.
            p.attribute_optional();

            if p.peek() == TokenType::BracketOpen && !expect_template_params && expect_body {
                // Nameless struct
            } else {
                p.qualified_id(expect_template_params);
                if !expect_body {
                    // Template explicit instantiation.
                    p.match_(TokenType::SemiColon);
                    return p.curr.is_valid();
                }
                let at_semi_colon = p.curr;
                if p.match_if(&[TokenType::SemiColon]) {
                    p.curr = at_semi_colon; // For correct error token.
                    p.error("Forward declaration of classes is not supported");
                    p.curr = at_semi_colon.next();
                    return false;
                }
                if p.peek() == TokenType::Word {
                    // Struct keyword usage in variable declaration.
                    // Supported because of explicit host shared struct members and C++ shared code.
                    return p.next().is_valid();
                }
            }
            p.node(NodeType::LocalScope, |p| {
                p.match_(TokenType::BracketOpen);
                p.members_decl();
                p.match_(TokenType::BracketClose);
            });
            p.match_(TokenType::SemiColon).is_valid()
        })
    }

    fn members_decl(&mut self) {
        loop {
            match self.peek() {
                TokenType::Hash => self.preprocessor_directive(),
                TokenType::Private | TokenType::Public => {
                    self.node(NodeType::AccessSpecifier, |p| {
                        p.next();
                        p.match_(TokenType::Colon);
                    });
                }
                TokenType::Template => self.template_declaration(),
                TokenType::Union | TokenType::Class | TokenType::Struct | TokenType::Enum => {
                    self.struct_decl_or_var_decl(true);
                }
                TokenType::SquareOpen
                | TokenType::Const
                | TokenType::Static
                | TokenType::Constexpr
                | TokenType::Word => self.func_or_var_decl(true),
                TokenType::BracketClose => return,
                type_ => {
                    self.error(&format!("Unexpected token \"{}\", expected member declaration", to_str(type_)));
                    return;
                }
            }
        }
    }

    fn pipeline_or_func_or_var_decl(&mut self) {
        if self.attempt(Self::pipeline_decl) {
            return;
        }
        self.func_or_var_decl(false);
    }

    fn pipeline_decl(&mut self) -> bool {
        // TODO(fclem): Maybe introduce a pipeline keyword.
        if !matches!(self.curr.str(), "PipelineGraphic" | "PipelineCompute") {
            return false;
        }

        self.node(NodeType::PipelineDecl, |p| {
            // PipelineGraphic / PipelineCompute.
            p.qualified_id(false);
            // Name.
            p.qualified_id(false);
            p.function_parameter_list();
            p.match_(TokenType::SemiColon);
            true
        })
    }

    fn struct_decl_or_var_decl(&mut self, is_member: bool) {
        // C++ explicit member type. Needed for legacy code-style.
        if self.attempt(|p| p.var_decl(is_member, true)) {
            return;
        }
        if self.peek() == TokenType::Enum {
            self.enum_decl();
            return;
        }
        self.struct_decl(false, true);
    }

    fn func_or_var_decl(&mut self, is_member: bool) {
        if self.attempt(|p| p.var_decl(is_member, true)) {
            return;
        }
        self.func_decl(false, true);
    }

    fn var_decl(&mut self, is_member: bool, expect_semicolon: bool) -> bool {
        self.node(NodeType::VarDecl, |p| {
            p.attribute_optional();
            let misplaced_static = p.node(NodeType::IdType, |p| {
                if p.peek() == TokenType::Word && p.curr.str() == "constant" {
                    // MSL constant keyword. Used for enum values.
                    p.next();
                }
                if p.peek() == TokenType::Static {
                    p.node(NodeType::StaticStmt, |p| {
                        p.match_if(&[TokenType::Static]);
                    });
                }
                if p.peek() == TokenType::Const || p.peek() == TokenType::Constexpr {
                    let misplaced_static = p.node(NodeType::Const, |p| {
                        p.match_if(&[TokenType::Const, TokenType::Constexpr]);

                        if p.peek() == TokenType::Static {
                            // Kept from the original: this rule only runs inside `attempt`, which keeps errors
                            // quiet, so the text is never reported and the file ends here without an error.
                            p.error("Static keyword must be placed before constexpr");
                            return true;
                        }
                        false
                    });
                    if misplaced_static {
                        return true;
                    }
                }
                if is_member {
                    // Supported because of explicit host shared struct members.
                    p.match_if(&[TokenType::Struct, TokenType::Class, TokenType::Enum]);
                }
                p.qualified_id(false);
                false
            });
            if misplaced_static {
                return true;
            }
            loop {
                p.declarator(false, is_member);
                if !p.match_if(&[TokenType::Comma]) {
                    break;
                }
            }
            // Check if current token is valid. Otherwise we could be at end of file after the last
            // semicolon.
            if expect_semicolon {
                return p.match_(TokenType::SemiColon).is_valid();
            }
            matches!(p.peek(), TokenType::SemiColon | TokenType::ParClose | TokenType::BracketClose)
        })
    }

    fn declarator(&mut self, optional_id_name: bool, optional_bitfield: bool) {
        self.node(NodeType::Declarator, |p| {
            let par = p.match_if(&[TokenType::ParOpen]);
            // NOTE: Require Ampersand after parenthesis to avoid mistaking the decl with a func call.
            if par || p.peek() == TokenType::Ampersand {
                p.node(NodeType::Reference, |p| {
                    p.match_(TokenType::Ampersand);
                });
            }
            // Note that these should be unqualified. But for simplicity of the Symbol Table API we parse
            // them as qualified.
            if optional_id_name {
                p.qualified_id_optional();
            } else {
                p.qualified_id(false);
            }

            if par {
                p.match_(TokenType::ParClose);
            }

            if optional_bitfield {
                p.bitfield_optional();
            }

            if p.peek() == TokenType::BracketOpen {
                p.initializer_list();
            } else {
                p.array_optional();
                p.assignment_optional();
            }
        });
    }

    fn bitfield_optional(&mut self) {
        if self.peek() != TokenType::Colon {
            return;
        }
        self.node(NodeType::BitField, |p| {
            p.match_if(&[TokenType::Colon]);
            // Stop at a default member initializer, it is not part of the bit width.
            p.expression(true, true);
        });
    }

    fn func_decl(&mut self, expect_template_params: bool, expect_body: bool) -> bool {
        self.node(NodeType::FuncDecl, |p| {
            p.attribute_optional();
            if p.peek() == TokenType::Static {
                p.node(NodeType::StaticStmt, |p| {
                    p.match_if(&[TokenType::Static]);
                });
            }
            p.match_if(&[TokenType::Inline]);
            p.node(NodeType::IdType, |p| p.qualified_id(false));
            p.qualified_id(expect_template_params);
            p.function_argument_list();
            if p.peek() == TokenType::Const {
                p.node(NodeType::Const, |p| {
                    p.match_(TokenType::Const);
                });
            }
            if !expect_body {
                p.set_curr_node_type(NodeType::FuncForwardDecl);
                return p.match_(TokenType::SemiColon).is_valid();
            }
            if p.match_if(&[TokenType::SemiColon]) {
                // Template instantiation or forward declaration.
                p.set_curr_node_type(NodeType::FuncForwardDecl);
                return true;
            }
            if p.peek() == TokenType::BracketOpen {
                p.local_scope(false);
                return true;
            }
            false
        })
    }

    /// Example: `enum [[a]] A : a {}`.
    fn enum_decl(&mut self) {
        self.node(NodeType::ClassDecl, |p| {
            p.match_(TokenType::Enum);
            // Optional class qualifier.
            p.match_if(&[TokenType::Class]);
            // Optional attributes.
            p.attribute_optional();
            // Optional name.
            p.qualified_id_optional();
            if p.peek() != TokenType::Colon {
                p.error("enum declaration must explicitly use an underlying type");
                return;
            }
            // Underlying type.
            p.match_(TokenType::Colon);
            p.qualified_id(false);

            p.enum_values();
            p.match_(TokenType::SemiColon);
        });
    }

    fn enum_values(&mut self) {
        self.node(NodeType::LocalScope, |p| {
            p.match_(TokenType::BracketOpen);
            loop {
                match p.peek() {
                    TokenType::Hash => p.preprocessor_directive(),
                    TokenType::Word => {
                        p.node(NodeType::EnumValue, |p| {
                            p.qualified_id(false);
                            p.assignment_optional();
                            p.match_if(&[TokenType::Comma]);
                        });
                    }
                    TokenType::BracketClose => {
                        p.match_(TokenType::BracketClose);
                        return;
                    }
                    type_ => {
                        p.error(&format!("Unexpected token \"{}\", expected enum value", to_str(type_)));
                        return;
                    }
                }
            }
        });
    }

    fn assignment_optional(&mut self) {
        if self.peek() == TokenType::Assign {
            self.assignment();
        }
    }

    fn assignment(&mut self) {
        self.node(NodeType::AssignStmt, |p| {
            p.match_(TokenType::Assign);
            p.init_expression_or_initializer_list();
        });
    }

    fn init_expression_or_initializer_list(&mut self) {
        if self.peek() == TokenType::BracketOpen {
            self.initializer_list();
        } else {
            self.expression(true, false);
        }
    }

    fn initializer_list(&mut self) {
        self.node(NodeType::InitializerList, |p| {
            p.match_(TokenType::BracketOpen);
            let designated = p.peek() == TokenType::Dot;

            loop {
                match p.peek() {
                    TokenType::BracketClose => {
                        p.match_(TokenType::BracketClose);
                        return;
                    }
                    TokenType::Dot
                    | TokenType::This
                    | TokenType::Word
                    | TokenType::Number
                    | TokenType::Minus
                    | TokenType::Plus
                    | TokenType::ParOpen
                    | TokenType::BracketOpen => {
                        if designated {
                            p.node(NodeType::DesignatedInitializer, |p| {
                                p.match_(TokenType::Dot);
                                p.unqualified_id();
                                p.assignment();
                            });
                        } else {
                            p.node(NodeType::Initializer, |p| p.init_expression_or_initializer_list());
                        }
                        p.match_if(&[TokenType::Comma]);
                    }
                    type_ => {
                        p.error(&format!("Unexpected token \"{}\", expected initializer", to_str(type_)));
                        return;
                    }
                }
            }
        });
    }

    fn function_argument_list(&mut self) {
        self.node(NodeType::FuncArgList, |p| {
            p.match_(TokenType::ParOpen);
            if p.match_if(&[TokenType::ParClose]) {
                return;
            }
            loop {
                p.node(NodeType::FuncArg, |p| {
                    p.attribute_optional();
                    p.node(NodeType::IdType, |p| {
                        if p.peek() == TokenType::Const {
                            p.node(NodeType::Const, |p| {
                                p.match_(TokenType::Const);
                            });
                        }
                        p.qualified_id(false);
                    });
                    p.declarator(true, false);
                });
                if !p.match_if(&[TokenType::Comma]) {
                    break;
                }
            }
            p.match_(TokenType::ParClose);
        });
    }

    fn function_parameter_list(&mut self) {
        self.node(NodeType::FuncParamList, |p| {
            p.match_(TokenType::ParOpen);
            if p.match_if(&[TokenType::ParClose]) {
                return;
            }
            p.comma_separated_expressions();
            p.match_(TokenType::ParClose);
        });
    }

    fn comma_separated_expressions(&mut self) {
        loop {
            self.expression(true, false);
            if !self.match_if(&[TokenType::Comma]) {
                break;
            }
        }
    }

    fn template_decl_or_spec_or_inst(&mut self) {
        if self.peek_next(1) != TokenType::TemplateOpen {
            self.template_instantiation();
        } else if self.peek_next(2) == TokenType::TemplateClose {
            self.template_specialization();
        } else {
            self.template_declaration();
        }
    }

    fn template_instantiation(&mut self) {
        self.node(NodeType::TemplateInst, |p| {
            p.match_(TokenType::Template);
            p.templated_declaration(true, false);
        });
    }

    fn template_specialization(&mut self) {
        self.node(NodeType::TemplateSpec, |p| {
            p.match_(TokenType::Template);
            p.template_argument_list(); // Should be empty.
            p.templated_declaration(true, true);
        });
    }

    fn template_declaration(&mut self) {
        self.node(NodeType::TemplateDecl, |p| {
            p.match_(TokenType::Template);
            p.template_argument_list();
            p.templated_declaration(false, true);
        });
    }

    fn templated_declaration(&mut self, expect_template_params: bool, expect_body: bool) {
        if matches!(self.peek(), TokenType::Union | TokenType::Struct | TokenType::Class) {
            self.struct_decl(expect_template_params, expect_body);
        } else {
            self.func_decl(expect_template_params, expect_body);
        }
    }

    fn template_argument_list(&mut self) {
        self.node(NodeType::TemplateArgList, |p| {
            p.match_(TokenType::TemplateOpen);
            loop {
                match p.peek() {
                    TokenType::Typename => {
                        p.node(NodeType::TemplateArg, |p| {
                            p.match_(TokenType::Typename);
                            p.qualified_id(false); // ID.
                        });
                        p.match_if(&[TokenType::Comma]);
                    }
                    TokenType::Struct | TokenType::Class | TokenType::Enum | TokenType::Word => {
                        p.node(NodeType::TemplateArg, |p| {
                            p.match_if(&[TokenType::Struct, TokenType::Class, TokenType::Enum]);
                            p.qualified_id(false); // Type.
                            p.qualified_id(false); // ID.
                        });
                        if p.peek() == TokenType::Assign {
                            p.error("Default arguments are not supported inside template declaration");
                        }
                        p.match_if(&[TokenType::Comma]);
                    }
                    TokenType::TemplateClose => {
                        p.match_(TokenType::TemplateClose);
                        return;
                    }
                    type_ => {
                        p.error(&format!("Unexpected token \"{}\", expected template argument", to_str(type_)));
                        return;
                    }
                }
            }
        });
    }

    fn template_parameter_list_optional(&mut self) -> bool {
        if self.peek() == TokenType::TemplateOpen {
            self.template_parameter_list();
            return true;
        }
        false
    }

    fn template_parameter_list(&mut self) {
        self.node(NodeType::TemplateParamList, |p| {
            p.match_(TokenType::TemplateOpen);
            if p.match_if(&[TokenType::TemplateClose]) {
                return;
            }
            p.comma_separated_expressions();
            p.match_(TokenType::TemplateClose);
        });
    }

    fn numerical_constant(&mut self) {
        self.node(NodeType::NumConst, |p| {
            p.match_if(&[TokenType::Minus]);
            p.match_(TokenType::Number);
        });
    }

    /// Operands and operators one after the other, as children of one node: no precedence yet.
    fn expression(&mut self, break_on_comma: bool, break_on_equal: bool) {
        self.node(NodeType::Expr, |p| {
            let mut is_first_statement = true;
            loop {
                match p.peek() {
                    TokenType::SquareOpen => p.subscript(),
                    TokenType::Template => {
                        p.node(NodeType::TemplateExplicit, |p| {
                            p.match_(TokenType::Template);
                            p.node(NodeType::FuncCall, |p| {
                                p.qualified_id(true);
                                p.function_parameter_list();
                            });
                        });
                    }
                    // A single colon is the end of a scope, two are the start of an identifier.
                    TokenType::Colon if p.peek_next(1) != TokenType::Colon => return,
                    TokenType::Colon | TokenType::Word => p.function_call_or_id_or_initializer(),
                    TokenType::ParOpen => {
                        p.node(NodeType::ExprSub, |p| {
                            p.match_(TokenType::ParOpen);
                            p.expression(false, false);
                            p.match_(TokenType::ParClose);
                        });
                    }
                    TokenType::String => {
                        p.node(NodeType::StringConst, |p| {
                            p.match_(TokenType::String);
                        });
                    }
                    TokenType::This => {
                        p.node(NodeType::LocalVar, |p| {
                            p.node(NodeType::IdQualified, |p| {
                                p.match_(TokenType::This);
                            });
                        });
                    }
                    TokenType::Number => {
                        p.node(NodeType::NumConst, |p| {
                            p.match_(TokenType::Number);
                        });
                    }
                    TokenType::Question => {
                        p.node(NodeType::Op, |p| {
                            p.match_(TokenType::Question);
                        });
                        p.expression(false, false);
                        p.node(NodeType::Op, |p| {
                            p.match_(TokenType::Colon);
                        });
                    }
                    TokenType::Minus => {
                        p.node(NodeType::Op, |p| {
                            p.next();
                            if p.peek() == TokenType::AngleClose {
                                p.set_curr_node_type(NodeType::OpDeref);
                                p.next();
                            }
                        });
                    }
                    TokenType::Assign if break_on_equal => return,
                    TokenType::Assign
                    | TokenType::AssignAdd
                    | TokenType::AssignSub
                    | TokenType::AssignMul
                    | TokenType::AssignDiv
                    | TokenType::AssignLShift
                    | TokenType::AssignRShift
                    | TokenType::Ampersand
                    | TokenType::BitwiseNot
                    | TokenType::Decrement
                    | TokenType::Dot
                    | TokenType::Divide
                    | TokenType::Equal
                    | TokenType::GEqual
                    | TokenType::GThan
                    | TokenType::Increment
                    | TokenType::LEqual
                    | TokenType::LogicalAnd
                    | TokenType::LogicalOr
                    | TokenType::LThan
                    | TokenType::Modulo
                    | TokenType::Multiply
                    | TokenType::Not
                    | TokenType::NotEqual
                    | TokenType::Or
                    | TokenType::Plus
                    | TokenType::LShift
                    | TokenType::RShift
                    | TokenType::Xor => {
                        p.node(NodeType::Op, |p| {
                            p.next();
                        });
                    }
                    TokenType::Comma => {
                        if break_on_comma {
                            return;
                        }
                        // Comma operator.
                        p.node(NodeType::Op, |p| {
                            p.match_(TokenType::Comma);
                        });
                    }
                    // Legacy BSL `union_t<struct A>` syntax. Support for now.
                    TokenType::Struct => {
                        p.next();
                    }
                    TokenType::BracketClose
                    | TokenType::SquareClose
                    | TokenType::TemplateClose
                    | TokenType::SemiColon
                    | TokenType::ParClose => return,
                    TokenType::BracketOpen if is_first_statement => p.initializer_list(),
                    type_ => {
                        p.error(&format!("Unexpected token \"{}\", expected expression operand", to_str(type_)));
                        return;
                    }
                }
                is_first_statement = false;
            }
        });
    }

    fn function_call_or_id_or_initializer(&mut self) {
        self.node(NodeType::LocalVar, |p| {
            p.qualified_id(false);
            match p.peek() {
                TokenType::ParOpen => {
                    p.set_curr_node_type(NodeType::FuncCall);
                    p.function_parameter_list();
                }
                TokenType::BracketOpen => {
                    p.set_curr_node_type(NodeType::Constructor);
                    p.initializer_list();
                }
                _ => {}
            }
        });
    }

    fn local_scope(&mut self, optional_brackets: bool) {
        self.node(NodeType::LocalScope, |p| {
            let mut has_brackets = true;
            if optional_brackets {
                has_brackets = p.match_if(&[TokenType::BracketOpen]);
            } else {
                p.match_(TokenType::BracketOpen);
            }
            loop {
                match p.peek() {
                    TokenType::Hash => p.preprocessor_directive(),
                    TokenType::BracketOpen => p.local_scope(false),
                    TokenType::For => p.for_loop(),
                    TokenType::While => p.while_loop(),
                    TokenType::Do => p.do_while_loop(),
                    TokenType::Switch => p.switch_statement(),
                    TokenType::If => p.if_statement(),
                    TokenType::Continue => {
                        p.node(NodeType::ContinueStmt, |p| {
                            p.match_(TokenType::Continue);
                            p.match_(TokenType::SemiColon);
                        });
                    }
                    TokenType::Break => {
                        p.node(NodeType::BreakStmt, |p| {
                            p.match_(TokenType::Break);
                            p.match_(TokenType::SemiColon);
                        });
                    }
                    TokenType::Return => {
                        p.node(NodeType::ReturnStmt, |p| {
                            p.match_(TokenType::Return);
                            p.expression(false, false);
                            p.match_(TokenType::SemiColon);
                        });
                    }
                    TokenType::Using => p.using_statement(),
                    TokenType::Default | TokenType::Case | TokenType::BracketClose => {
                        if has_brackets {
                            p.match_(TokenType::BracketClose);
                        }
                        return;
                    }
                    TokenType::EndOfFile => {
                        let type_ = to_str(TokenType::EndOfFile);
                        p.error(&format!("Unexpected token \"{type_}\", expected local statement"));
                        return;
                    }
                    _ => p.local_statement(true),
                }
            }
        });
    }

    fn local_statement(&mut self, expect_semicolon: bool) {
        // Goes back to the state before after failing to parse a declaration.
        if self.attempt(|p| p.var_decl(false, expect_semicolon)) {
            return;
        }

        if self.curr.str() == "auto" && self.peek_next(1) == TokenType::SquareOpen {
            self.structured_bindings();
            return;
        }

        self.node(NodeType::LocalStmt, |p| {
            p.attribute_optional();
            p.expression(false, false);
            if expect_semicolon {
                p.match_(TokenType::SemiColon);
            }
        });
    }

    fn structured_bindings(&mut self) {
        self.node(NodeType::StructuredBinding, |p| {
            p.match_(TokenType::Word); // auto
            p.match_(TokenType::SquareOpen);
            loop {
                p.unqualified_id();
                if !p.match_if(&[TokenType::Comma]) {
                    break;
                }
            }
            p.match_(TokenType::SquareClose);
            p.assignment();
            p.match_(TokenType::SemiColon);
        });
    }

    fn using_statement(&mut self) {
        self.node(NodeType::UsingStmt, |p| {
            p.match_(TokenType::Using);
            p.match_if(&[TokenType::Namespace]);
            p.qualified_id(false);
            if p.match_if(&[TokenType::Assign]) {
                p.qualified_id(false);
            }
            p.match_(TokenType::SemiColon);
        });
    }

    fn array_optional(&mut self) {
        if self.peek() == TokenType::SquareOpen {
            self.node(NodeType::ArrayDecl, |p| {
                loop {
                    p.subscript();
                    if p.peek() != TokenType::SquareOpen {
                        break;
                    }
                }
            });
        }
    }

    fn subscript(&mut self) {
        self.node(NodeType::Subscript, |p| {
            p.match_(TokenType::SquareOpen);
            if p.peek() == TokenType::SquareOpen {
                p.error("Unexpected attribute specifier");
                return;
            }
            if !p.match_if(&[TokenType::SquareClose]) {
                p.expression(true, false);
                p.match_(TokenType::SquareClose);
            }
        });
    }

    fn attribute_optional(&mut self) {
        if self.peek() == TokenType::SquareOpen {
            self.attribute();
        }
    }

    fn attribute(&mut self) {
        self.node(NodeType::AttrList, |p| {
            p.match_(TokenType::SquareOpen);
            p.match_(TokenType::SquareOpen);

            loop {
                match p.peek() {
                    TokenType::SquareClose => {
                        p.match_(TokenType::SquareClose);
                        p.match_(TokenType::SquareClose);
                        // Attrs can be chained. Nest them so we can make AST traversal easier.
                        if p.peek() == TokenType::SquareOpen {
                            p.attribute();
                        }
                        return;
                    }
                    TokenType::Word => {
                        p.node(NodeType::Attr, |p| {
                            p.unqualified_id();
                            if p.peek() == TokenType::ParOpen {
                                p.function_parameter_list();
                            }
                        });
                        p.match_if(&[TokenType::Comma]);
                    }
                    type_ => {
                        p.error(&format!("Unexpected token \"{}\", expected attribute", to_str(type_)));
                        return;
                    }
                }
            }
        });
    }

    /// Example: `union {}`. (Called from nowhere, as in the original.)
    pub fn union_decl(&mut self) {
        self.node(NodeType::ClassDecl, |p| {
            p.match_(TokenType::Union);
            p.match_(TokenType::BracketOpen);
            p.members_decl();
            p.match_(TokenType::BracketClose);
            p.match_(TokenType::SemiColon);
        });
    }

    /// The part `if` and `else if` share, from the optional `constexpr` on.
    fn if_condition_and_body(&mut self) {
        self.match_if(&[TokenType::Constexpr]);
        self.condition(1);
        self.local_scope(false);
        while self.peek() == TokenType::Hash {
            self.preprocessor_directive();
        }
    }

    /// The `else` branches become neighbors of the `if`, not children.
    fn if_statement(&mut self) {
        self.node(NodeType::IfStmt, |p| {
            p.match_(TokenType::If);
            p.if_condition_and_body();
        });
        while self.peek() == TokenType::Else {
            if self.peek_next(1) == TokenType::If {
                self.node(NodeType::ElseIfStmt, |p| {
                    p.match_(TokenType::Else);
                    p.match_(TokenType::If);
                    p.if_condition_and_body();
                });
            } else {
                self.node(NodeType::ElseStmt, |p| {
                    p.match_(TokenType::Else);
                    p.local_scope(false);
                });
                break;
            }
        }
    }

    fn switch_statement(&mut self) {
        self.node(NodeType::SwitchStmt, |p| {
            p.match_(TokenType::Switch);
            p.condition(1);
            p.match_(TokenType::BracketOpen);
            loop {
                match p.peek() {
                    TokenType::Hash => p.preprocessor_directive(),
                    TokenType::Case => {
                        p.node(NodeType::SwitchCase, |p| {
                            p.match_(TokenType::Case);
                            if p.peek() == TokenType::Number || p.peek() == TokenType::Minus {
                                p.numerical_constant();
                            } else {
                                p.qualified_id(false);
                            }
                            p.match_(TokenType::Colon);
                            p.local_scope(true);
                        });
                    }
                    TokenType::Default => {
                        p.node(NodeType::SwitchCase, |p| {
                            p.match_(TokenType::Default);
                            p.match_(TokenType::Colon);
                            p.local_scope(true);
                        });
                    }
                    TokenType::BracketClose => {
                        p.match_(TokenType::BracketClose);
                        return;
                    }
                    type_ => {
                        p.error(&format!("Unexpected token \"{}\", expected switch case", to_str(type_)));
                        return;
                    }
                }
            }
        });
    }

    fn for_loop(&mut self) {
        self.node(NodeType::ForLoop, |p| {
            p.match_(TokenType::For);
            p.condition(3);
            p.local_scope(false);
        });
    }

    fn while_loop(&mut self) {
        self.node(NodeType::WhileLoop, |p| {
            p.match_(TokenType::While);
            p.condition(1);
            p.local_scope(false);
        });
    }

    fn do_while_loop(&mut self) {
        self.node(NodeType::DoWhileLoop, |p| {
            p.match_(TokenType::Do);
            p.local_scope(false);
            p.match_(TokenType::While);
            p.condition(1);
            p.match_(TokenType::SemiColon);
        });
    }

    fn condition(&mut self, arg_needed: i32) {
        self.node(NodeType::Condition, |p| {
            p.match_(TokenType::ParOpen);
            for i in 0..arg_needed {
                if !p.curr.is_valid() {
                    break;
                }
                p.local_statement(false);
                if i != arg_needed - 1 {
                    p.match_(TokenType::SemiColon);
                }
            }
            p.match_(TokenType::ParClose);
        });
        self.attribute_optional();
    }

    /// (Called from nowhere, as in the original.)
    pub fn unqualified_id_optional(&mut self) {
        if self.peek() == TokenType::Word {
            self.unqualified_id();
        }
    }

    /// Example: `a3234`.
    fn unqualified_id(&mut self) {
        self.node(NodeType::Id, |p| {
            p.match_(TokenType::Word);
        });
    }

    /// The current token starts a `::`.
    fn at_namespace_separator(&self) -> bool {
        self.peek() == TokenType::Colon && self.peek_next(1) == TokenType::Colon
    }

    fn namespace_separator(&mut self) {
        self.node(NodeType::NamespaceSeparator, |p| {
            p.match_(TokenType::Colon);
            p.match_(TokenType::Colon);
        });
    }

    fn qualified_id_optional(&mut self) -> bool {
        if self.peek() == TokenType::Word || self.at_namespace_separator() {
            self.qualified_id(false);
            return true;
        }
        false
    }

    /// Example: `A<1>::B<2>`.
    fn qualified_id(&mut self, must_end_with_template_arg: bool) {
        self.node(NodeType::IdQualified, |p| {
            // Global scope specifier.
            if p.peek() == TokenType::Colon {
                p.namespace_separator();
            }
            p.unqualified_id();
            let mut ends_with_template = p.template_parameter_list_optional();
            while p.at_namespace_separator() {
                p.namespace_separator();
                p.unqualified_id();
                ends_with_template = p.template_parameter_list_optional();
            }

            if must_end_with_template_arg && !ends_with_template {
                p.error("Expected template arguments");
            }
        });
    }

    fn peek(&self) -> TokenType {
        self.curr.type_()
    }

    fn peek_next(&self, i: i32) -> TokenType {
        self.curr.next_n(i).type_()
    }

    fn error(&mut self, str_: &str) {
        if !self.no_error {
            self.error_handler.report(self.curr, str_);
        }
        // Set token to EndOfFile/Invalid.
        self.curr = Token::invalid(self.parser);
    }

    /// `match(expected)`: steps over the current token and gives it back; an error if it is another one.
    fn match_(&mut self, expected: TokenType) -> Token<'a> {
        self.match_any(&[expected])
    }

    /// `match(expected, expected2, ...)`.
    fn match_any(&mut self, expected: &[TokenType]) -> Token<'a> {
        if !expected.contains(&self.peek()) {
            let names: Vec<String> = expected.iter().map(|type_| format!("\"{}\"", to_str(*type_))).collect();
            let got = to_str(self.peek());
            self.error(&format!("Syntax Error: Expected token {} but got \"{got}\"", names.join(" or ")));
        }
        let tok = self.curr;
        self.next();
        tok
    }

    /// Only go to next token if matching an optional token.
    fn match_if(&mut self, expected: &[TokenType]) -> bool {
        if expected.contains(&self.peek()) {
            self.next();
            return true;
        }
        false
    }

    fn next(&mut self) -> Token<'a> {
        self.curr = self.curr.next();
        self.curr
    }

    /// No error can be generated until `no_error` is taken back.
    fn save_state(&mut self) -> ParserState<'a> {
        self.no_error = true;
        ParserState {
            curr: self.curr,
            curr_node: self.curr_node,
            node_count: self.nodes.len(),
            node: self.curr_node_mut().copied(),
        }
    }

    fn restore_state(&mut self, state: ParserState<'a>) {
        self.curr = state.curr;
        self.curr_node = state.curr_node;
        self.nodes.truncate(state.node_count);
        if let (Some(node), Some(saved)) = (self.curr_node_mut(), state.node) {
            *node = saved;
        }
        // Kept from the original: this also drops an error reported before the state was saved.
        self.error_handler.reset();
    }

    /// Tries a rule without reporting its errors. If it gives false, everything is as before it.
    fn attempt(&mut self, rule: impl FnOnce(&mut Self) -> bool) -> bool {
        let state = self.save_state();
        let success = rule(self);
        if !success {
            self.restore_state(state);
        }
        self.no_error = false;
        success
    }
}

/// Whether a token's text (with the white space after it) ends a line, and not only with a `\` before the break.
fn has_unescaped_new_line(tok_str: &str) -> bool {
    let bytes = tok_str.as_bytes();
    bytes.iter().enumerate().any(|(i, c)| *c == b'\n' && (i == 0 || bytes.get(i - 1) != Some(&b'\\')))
}
