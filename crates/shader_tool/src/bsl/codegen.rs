// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/bsl/codegen.cc (v5.3.1).

//! The last step of the newer compiler: it walks the tree beside the symbol table and writes the lowered text, and
//! fills the metadata of the resources on its way.
//!
//! `CodegenContext` is in two files as the original is long: everything about classes, enums and unions, the
//! resolving of identifiers and the parsing of the metadata is in `codegen_class.rs`.
//!
//! The original's overloads have names of their own here: `condition(const SymbolScope *)` is `condition_scope`,
//! `condition(const SymbolFunction *)` is `condition_function`, `func_forward_decl(FuncDecl, ...)` is
//! `func_forward_decl_of_decl`. Default arguments are written out by the caller.

use std::convert::Infallible;

use crate::ast::{
    self, ArrayDecl, AssignStmt, Attr, AttrList, ClassDecl, Condition, Constructor, Declarator, DesignatedInitializer,
    DoWhileLoop, Expr, ExprSub, ForLoop, FuncArg, FuncArgList, FuncCall, FuncDecl, FuncForwardDecl, Id, IdQualified,
    IdType, InitializerList, LocalScope, LocalStmt, LocalVar, Node, NodeType, PipelineDecl, ReturnStmt,
    StructuredBinding, Subscript, SwitchCase, SwitchStmt, TemplateInst, TemplateSpec, VarDecl, WhileLoop,
};
use crate::intermediate::ParserException;
use crate::lexit::TokenType;
use crate::metadata;
use crate::pratt_parser::{BindingPower, ErrorType, PrattParser};
use crate::processor::{Parser, SourceProcessor};
use crate::token::{self, Token};
use crate::token_stream::ParserBase;
use crate::utils::ErrorHandler;

use super::constexpr::{ConstexprValue, contains_zero};
use super::diagnostic::{Diag, DiagPlace, NodeErrorHandler};
use super::operator::{
    binary_operator_return_type, unary_prefix_operator_return_type, unary_suffix_operator_return_type,
};
use super::resource::{ResourceTableType, ResourceType, resource_type_from_attributes};
use super::source_location::SourceLocation;
use super::symbol_function::{EntryPointType, FunctionType, SymbolFunction};
use super::symbol_scope::SymbolScopeType;
use super::symbol_table::{ClsId, FunId, ScopeId, SymbolTable, VarId};

/// The operator inside of a compound assignment, `Invalid` for any other token.
fn strip_assignment(tok: TokenType) -> TokenType {
    match tok {
        TokenType::AssignAdd => TokenType::Plus,
        TokenType::AssignSub => TokenType::Minus,
        TokenType::AssignMul => TokenType::Multiply,
        TokenType::AssignDiv => TokenType::Divide,
        TokenType::AssignLShift => TokenType::LShift,
        TokenType::AssignRShift => TokenType::RShift,
        _ => TokenType::Invalid,
    }
}

fn to_token_string(tok: TokenType) -> &'static str {
    match tok {
        TokenType::Increment => "+1",
        TokenType::Decrement => "-1",
        TokenType::Plus => "+",
        TokenType::Minus => "-",
        TokenType::Multiply => "*",
        TokenType::Divide => "/",
        // Add spaces to avoid parsing it as template.
        TokenType::LShift => " << ",
        // Add spaces to avoid parsing it as template.
        TokenType::RShift => " >> ",
        _ => "",
    }
}

/// `CodegenContext::CodegenResult`: the text of an expression and its type.
#[derive(Clone, Debug)]
pub(super) struct CodegenResult {
    pub(super) str: String,
    /// The error class where the original has a null pointer.
    pub(super) type_: ClsId,
    /// Array dimension of the current temporary.
    pub(super) array_dim: i8,
    pub(super) is_bitfield: bool,
}

impl CodegenResult {
    /// `CodegenResult(string, SymbolClass *)`.
    pub(super) fn new(str: impl Into<String>, type_: ClsId) -> Self {
        CodegenResult { str: str.into(), type_, array_dim: 0, is_bitfield: false }
    }

    /// `CodegenResult(SymbolVariable *, trivia)`.
    pub(super) fn from_variable(table: &SymbolTable<'_>, var: VarId, trivia: &str) -> Self {
        let var = table.var(var);
        let str = if var.is_constexpr { var.value_str() } else { var.identifier.clone() };
        CodegenResult {
            str: str + trivia,
            type_: var.type_,
            array_dim: var.array_dimensions,
            is_bitfield: var.is_bitfield,
        }
    }
}

/// `CodegenContext::StringBuilder`: the text written so far and the token of the source it stands at.
///
/// Writing to `ss` leaves the token where it is; the `push` functions, the original's `<<` on the builder itself, move
/// it on.
#[derive(Clone, Debug)]
pub(super) struct StringBuilder<'a> {
    pub(super) curr: Token<'a>,
    pub(super) ss: String,
}

impl<'a> StringBuilder<'a> {
    /// `builder << Token`.
    pub(super) fn push_token(&mut self, tok: Token<'a>) {
        self.ss += tok.str_with_whitespace();
        self.curr = self.curr.next();
    }

    /// `builder << string`: the text stands for the current token.
    pub(super) fn push_str(&mut self, str: &str) {
        self.ss += str;
        self.curr = self.curr.next();
    }

    /// `builder << Node`.
    pub(super) fn push_node(&mut self, node: impl Into<Node<'a>>) {
        let node = node.into();
        self.ss += node.str_full();
        self.curr = node.back().next();
    }
}

/// What `match_if` and `skip_if` take: a character, a token type, or an array of types any of which will do.
pub(super) trait ExpectedTokens {
    fn is_met_by(&self, tok: Token<'_>) -> bool;
}

impl ExpectedTokens for TokenType {
    fn is_met_by(&self, tok: Token<'_>) -> bool {
        tok == *self
    }
}

impl ExpectedTokens for char {
    fn is_met_by(&self, tok: Token<'_>) -> bool {
        tok == *self
    }
}

impl<const N: usize> ExpectedTokens for [TokenType; N] {
    fn is_met_by(&self, tok: Token<'_>) -> bool {
        self.iter().any(|expected| tok == *expected)
    }
}

/// What `trivia` takes: a token, a node or a typed node.
pub(super) trait TriviaPlace<'a> {
    fn trivia_token(&self) -> Token<'a>;
}

impl<'a> TriviaPlace<'a> for Token<'a> {
    fn trivia_token(&self) -> Token<'a> {
        *self
    }
}

impl<'a> TriviaPlace<'a> for Node<'a> {
    fn trivia_token(&self) -> Token<'a> {
        self.back()
    }
}

impl<'a, T: ast::TypedNode<'a>> TriviaPlace<'a> for T {
    fn trivia_token(&self) -> Token<'a> {
        let node: Node<'a> = (*self).into();
        node.back()
    }
}

/// The white space after a token, or after the last token of a node.
pub(super) fn trivia<'a>(place: impl TriviaPlace<'a>) -> &'a str {
    let tok = place.trivia_token();
    tok.str_with_whitespace().get(tok.str().len()..).unwrap_or("")
}

/// White space that takes the room of `str`: as many lines, and as many characters on the last one.
pub(super) fn as_whitespace(str: &str) -> String {
    let lines = str.bytes().filter(|c| *c == b'\n').count();
    let spaces = str.rfind('\n').map_or(str.len(), |last| str.len() - (last + 1));
    "\n".repeat(lines) + &" ".repeat(spaces)
}

/// `CodegenContext`. The original inherits `NodeErrorHandler`: here it is the field `errors`.
pub(super) struct CodegenContext<'t, 'a> {
    pub(super) errors: NodeErrorHandler<'a>,
    pub(super) table: &'t mut SymbolTable<'a>,
    pub(super) metadata: &'t mut metadata::Source,
    pub(super) builder: StringBuilder<'a>,
    pub(super) inlining_stack: Vec<FunId>,
    pub(super) static_condition_stack: StaticConditionStack<'a>,
}

impl<'t, 'a> CodegenContext<'t, 'a> {
    pub(super) fn new(
        parser: &'a ParserBase,
        symbols: &'t mut SymbolTable<'a>,
        metadata: &'t mut metadata::Source,
        error_handler: &'a ErrorHandler,
    ) -> Self {
        CodegenContext {
            errors: NodeErrorHandler::new(error_handler),
            table: symbols,
            metadata,
            builder: StringBuilder { curr: Token::invalid(parser), ss: String::new() },
            inlining_stack: Vec::new(),
            static_condition_stack: StaticConditionStack::default(),
        }
    }

    /// The text of the whole scope.
    pub(super) fn process(mut self, symbol: ScopeId, node: LocalScope<'a>) -> String {
        self.local_scope(node, symbol);
        self.builder.ss
    }

    pub(super) fn skip_node(&mut self, node: impl Into<Node<'a>>) {
        let node = node.into();
        if node.is_valid() {
            self.builder.ss += &as_whitespace(node.str_full());
            self.builder.curr = node.back().next();
        }
    }

    /// Only go to next token if matching an optional token.
    pub(super) fn skip_if(&mut self, expected: impl ExpectedTokens) -> bool {
        if expected.is_met_by(self.builder.curr) {
            let spaces = as_whitespace(self.builder.curr.str_with_whitespace());
            self.builder.push_str(&spaces);
            return true;
        }
        false
    }

    /// `line(Token)` and `line(Node)`.
    pub(super) fn line(&mut self, place: impl DiagPlace<'a>) {
        self.builder.ss += &format!("\n#line {}\n", place.diag_token().line_number());
    }

    pub(super) fn jump_to(&mut self, tok: Token<'a>) {
        self.line(tok);
        self.builder.ss += &" ".repeat(tok.char_number());
        self.builder.curr = tok;
    }

    /// Only go to next token if matching an optional token.
    pub(super) fn match_if(&mut self, expected: impl ExpectedTokens) -> bool {
        if expected.is_met_by(self.builder.curr) {
            self.builder.push_token(self.builder.curr);
            return true;
        }
        false
    }

    /// The next anonymous scope below `symbol`. The original takes it for granted that there is one.
    fn next_child_scope(&self, node: Node<'a>, symbol: ScopeId, local_scope_id: &mut i32) -> ScopeId {
        let child = symbol.child_scope(self.table, *local_scope_id);
        *local_scope_id += 1;
        child.unwrap_or_else(|| {
            self.errors.error(node, Diag::CompilerErrorChildScopeNotFound, &[]);
            symbol
        })
    }

    pub(super) fn local_scope(&mut self, node: LocalScope<'a>, symbol: ScopeId) {
        debug_assert!(node.is_valid());

        let has_parent = self.table.scope(symbol).parent.is_some();
        let is_namespace = self.table.scope(symbol).type_ == SymbolScopeType::NAMESPACE;

        // Check if scope started with a bracket, otherwise we could emit a contained scope last token because of the
        // last jump_to.
        let mut has_bracket = false;
        if has_parent {
            if is_namespace {
                self.skip_if('{');
            } else {
                has_bracket = self.match_if('{');
            }
        }

        // Resource guards for local SRT variables. Can be phased out once we remove the need for resource_table_get.
        let cond = if symbol.as_function().is_none() { self.condition_scope(symbol) } else { String::new() };
        if !cond.is_empty() {
            self.builder.ss += &format!("\n#if {cond}\n");
            self.jump_to(self.builder.curr);
        }

        if node.child_first().is_valid() {
            self.jump_to(node.child_first().front());
        }

        let mut local_scope_id = 0;
        for node in node.children_range() {
            match node.type_() {
                NodeType::Preprocessor => {
                    self.jump_to(node.front());
                    self.builder.push_node(node);
                }
                NodeType::Namespace => self.namespace_decl(node.into(), symbol),
                NodeType::VarDecl => {
                    self.var_decl(node.into(), symbol, true);
                }
                NodeType::ClassDecl => self.class_decl(node.into(), symbol, 0, None),
                NodeType::FuncDecl => self.func_decl(node.into(), symbol, None),
                NodeType::FuncForwardDecl => self.func_forward_decl(node.into(), symbol),
                NodeType::TemplateDecl => self.skip_node(node),
                NodeType::TemplateInst => self.template_inst(node.into(), symbol),
                NodeType::TemplateSpec => self.template_spec(node.into(), symbol),
                NodeType::UsingStmt => self.skip_node(node),
                NodeType::ForLoop => {
                    let child = self.next_child_scope(node, symbol, &mut local_scope_id);
                    self.for_loop(node.into(), child);
                }
                NodeType::WhileLoop => {
                    let child = self.next_child_scope(node, symbol, &mut local_scope_id);
                    self.while_loop(node.into(), child);
                }
                NodeType::DoWhileLoop => {
                    let child = self.next_child_scope(node, symbol, &mut local_scope_id);
                    self.do_while_loop(node.into(), child);
                }
                NodeType::SwitchStmt => self.switch_statement(node.into(), symbol, &mut local_scope_id),
                NodeType::ReturnStmt => self.return_statement(node.into(), symbol),
                NodeType::StructuredBinding => self.structured_binding(node.into(), symbol),
                NodeType::IfStmt => {
                    if Condition::from(node.child_first()).attributes().contains_attr("static_branch") {
                        self.static_if_statement(node, symbol, &mut local_scope_id, true);
                    } else {
                        self.if_statement(node, symbol, &mut local_scope_id, false, false);
                    }
                }
                // Should have been processed by the if statement.
                NodeType::ElseIfStmt | NodeType::ElseStmt => {}
                NodeType::LocalStmt => self.local_statement(node.into(), symbol),
                NodeType::LocalScope => {
                    let child = self.next_child_scope(node, symbol, &mut local_scope_id);
                    self.local_scope(node.into(), child);
                }
                NodeType::PipelineDecl => self.pipeline_decl(node.into(), symbol),
                _ => self.builder.push_node(node),
            }
        }

        if !cond.is_empty() {
            self.builder.ss += "\n#endif\n";
        }

        if has_parent {
            self.jump_to(node.back());
            if is_namespace {
                self.skip_if('}');
            } else if has_bracket {
                self.match_if('}');
            }
        }
    }

    /// `scope.lookup_function(table, LocalVar(fn).identifier()).unwrap(this)`: an entry point named in a pipeline.
    fn entry_point_lookup(&self, entry_point: Expr<'a>, scope: ScopeId) -> FunId {
        let id = LocalVar::from(entry_point.child_first()).identifier();
        scope.lookup_function(self.table, id, None).unwrap(&self.errors)
    }

    fn pipeline_decl(&mut self, stmt: PipelineDecl<'a>, scope: ScopeId) {
        let pipeline = scope.lookup_variable(self.table, stmt.identifier());

        let is_graphic = stmt.type_().str() == "PipelineGraphic";

        let params = stmt.parameters();

        self.jump_to(stmt.front());
        self.builder.push_node(stmt.type_());
        self.builder.push_str(&self.table.var(pipeline).identifier);
        self.builder.curr = params.front();
        self.match_if('(');

        let mut constants_init;

        if is_graphic {
            let vert_fn = Expr::from(params.child_first());
            if !vert_fn.is_valid() || vert_fn.child_count() != 1 {
                self.errors.error(params, Diag::ExpectedVertexShaderEntryPoint, &[]);
                return;
            }
            // Resolve vertex function.
            let fun = self.entry_point_lookup(vert_fn, scope);
            if self.table.fun(fun).entry_point_type != EntryPointType::VERT {
                self.errors.error(vert_fn, Diag::ExpectedVertexShaderEntryPoint, &[]);
                return;
            }
            self.builder.push_str(&self.table.fun(fun).identifier);
            self.builder.curr = vert_fn.back().next();
            self.match_if(',');

            let frag_fn = Expr::from(vert_fn.next());
            if !frag_fn.is_valid() || frag_fn.child_count() != 1 {
                self.errors.error(frag_fn, Diag::ExpectedFragmentShaderEntryPoint, &[]);
                return;
            }
            // Resolve fragment function.
            let fun = self.entry_point_lookup(frag_fn, scope);
            if self.table.fun(fun).entry_point_type != EntryPointType::FRAG {
                self.errors.error(frag_fn, Diag::ExpectedFragmentShaderEntryPoint, &[]);
                return;
            }
            self.builder.push_str(&self.table.fun(fun).identifier);
            self.builder.curr = frag_fn.back().next();
            self.match_if(',');

            constants_init = Expr::from(frag_fn.next());
        } else {
            let comp_fn = Expr::from(params.child_first());
            if !comp_fn.is_valid() || comp_fn.child_count() != 1 {
                self.errors.error(comp_fn, Diag::ExpectedComputeShaderEntryPoint, &[]);
                return;
            }
            // Resolve compute function.
            let fun = self.entry_point_lookup(comp_fn, scope);
            if self.table.fun(fun).entry_point_type != EntryPointType::COMP {
                self.errors.error(comp_fn, Diag::ExpectedComputeShaderEntryPoint, &[]);
                return;
            }
            self.builder.push_str(&self.table.fun(fun).identifier);
            self.builder.curr = comp_fn.back().next();
            self.match_if(',');

            constants_init = Expr::from(comp_fn.next());
        }

        while constants_init.is_valid() {
            let ctor = Constructor::from(constants_init.child_first());
            if ctor.is_valid() {
                let cls = scope.lookup_class(self.table, ctor.identifier(), None).unwrap(&self.errors);
                let list = ctor.initializer_list();
                self.builder.push_str(&self.table.cls(cls).identifier);
                self.builder.push_node(list);
                if list.back().next() == ',' {
                    self.builder.push_token(list.back().next());
                }
            } else {
                self.errors.error(constants_init, Diag::ExpectedResourceTableInitializer, &[]);
            }
            constants_init = Expr::from(constants_init.next());
        }

        self.builder.curr = params.back();
        self.match_if(')');
        self.match_if(';');
    }

    fn return_statement(&mut self, stmt: ReturnStmt<'a>, scope: ScopeId) {
        let Some(fun) = scope.parent_function(self.table) else {
            self.errors.error(stmt, Diag::ReturnOutsideFunction, &[]);
            return;
        };

        let mut ret_val = String::new();
        if let Some((r_fn, call)) = self.get_inlined_function(stmt.expression(), scope) {
            ret_val = self.inline_function(r_fn, call, scope);
            // Resume.
            self.jump_to(stmt.front());
        }

        let is_inline = self.table.fun(fun).is_inline;
        if is_inline {
            if let Some(var) = self.table.fun(fun).lookup_variable_str(SymbolFunction::INLINE_FN_RET_ID) {
                self.builder.ss += &self.table.var(var).identifier;
                self.builder.ss += " = ";
            }
        } else {
            self.match_if(TokenType::Return);
        }

        let list = InitializerList::from(stmt.expression().child_first());
        if !ret_val.is_empty() {
            self.builder.ss += &ret_val;
        } else if list.is_valid() {
            let return_type = self.table.fun(fun).return_type;
            let result = self.initializer_list(list, scope, Some(return_type), 0);
            self.builder.ss += &result.str;
        } else {
            let result = self.expr(stmt.expression(), scope);
            self.builder.ss += &result.str;
        }
        self.builder.curr = stmt.expression().back().next();

        if is_inline {
            self.builder.ss += "; break";
        }
        self.match_if(';');
    }

    fn structured_binding(&mut self, decl: StructuredBinding<'a>, scope: ScopeId) {
        let Some(tmp_var) = self.table.scope(scope).lookup_variable_str(&decl.tmp_id()) else {
            // The original takes it for granted that the symbol table made it.
            self.errors.error(decl, Diag::UnknownVariable, &[&decl.tmp_id()]);
            return;
        };

        let assign = decl.assign();

        let decl_front = decl.front();
        let assign_front = assign.front();

        let pad = assign_front.char_number().saturating_sub(decl_front.char_number());

        self.jump_to(decl_front);
        // Replace 'auto [a, b]' by the tmp variable declaration.
        let var = self.table.var(tmp_var);
        let decl_str = format!("{} {}", self.table.cls(var.type_).identifier, var.identifier);
        // Add padding until the assign statement.
        self.builder.ss += &decl_str;
        self.builder.ss += &" ".repeat(pad.saturating_sub(decl_str.len()));

        self.builder.curr = assign_front;
        self.assignment(assign, scope, tmp_var);
        self.match_if(';');
    }

    fn switch_statement(&mut self, stmt: SwitchStmt<'a>, scope: ScopeId, local_scope_id: &mut i32) {
        self.match_if(TokenType::Switch);
        self.condition(stmt.condition(), scope, false, false);
        self.match_if('{');

        for node in stmt.children_range() {
            match node.type_() {
                NodeType::Preprocessor => self.builder.push_node(node),
                NodeType::SwitchCase => {
                    let switch_case = SwitchCase::from(node);
                    self.jump_to(switch_case.front());
                    self.match_if([TokenType::Case, TokenType::Default]);
                    if !switch_case.is_default_case() {
                        let val = switch_case.value();
                        if val.type_() == NodeType::IdQualified {
                            self.id_var_resolved(val.into(), scope);
                        } else {
                            self.builder.push_node(val);
                        }
                        self.builder.curr = val.back().next();
                    }
                    self.match_if(TokenType::Colon);
                    let child = self.next_child_scope(node, scope, local_scope_id);
                    self.local_scope(switch_case.body(), child);
                }
                // Already processed.
                NodeType::Condition => {}
                _ => debug_assert!(false, "unexpected node in a switch statement"),
            }
        }
        self.jump_to(stmt.back());
        self.match_if('}');
    }

    fn loop_unroll(&mut self, stmt: ForLoop<'a>, scope: ScopeId) {
        let init_stmt = VarDecl::from(stmt.condition().child_first());
        let cond_stmt = LocalStmt::from(init_stmt.next());
        let end_stmt = LocalStmt::from(cond_stmt.next());
        let cond_expr = cond_stmt.expr();
        let end_expr = end_stmt.expr();
        if !init_stmt.is_valid() {
            self.errors.error(stmt, Diag::UnrolledLoopMissingInit, &[]);
            return;
        }
        let decl = Declarator::from(init_stmt.child_first_of(NodeType::Declarator));
        let var = scope.lookup_variable(self.table, decl.identifier());
        if self.table.var(var).is_error {
            self.errors.error(decl.identifier(), Diag::UnknownVariable, &[&decl.identifier().str()]);
            return;
        }
        // Check if only a single var is declared.
        if decl.next_of(NodeType::Declarator).is_valid() {
            self.errors.error(init_stmt.type_(), Diag::UnrolledLoopMultipleVariables, &[]);
            return;
        }
        // Check if loop variable is of integer type.
        let cls = self.table.var(var).type_;
        if cls != self.table.int_cls && cls != self.table.uint_cls {
            self.errors.error(init_stmt.type_(), Diag::UnrolledLoopNonIntVar, &[]);
            return;
        }
        // Check if loop variable is init by constexpr.
        let init_expr = decl.initial_value().expr();
        if !init_expr.is_valid() {
            self.errors.error(decl, Diag::UnrolledLoopMissingAssignment, &[]);
            return;
        }
        let result = self.table.expr_type_analysis(scope, init_expr.child_first(), false).unwrap(&self.errors);
        if !result.is_constexpr() {
            self.errors.error(decl, Diag::UnrolledLoopNotConstexpr, &[]);
            return;
        }
        // Check if loop statement assign to and only to the loop variable.
        for node in end_expr.children_range() {
            if node.type_() == NodeType::Op && node.front() == ',' {
                self.errors.error(end_stmt, Diag::UnrolledLoopCommaOperator, &[]);
            }
        }
        if self.errors.err_handler.has_error() {
            return;
        }

        // Replace loop variable resolved value with constexpr value.
        self.table.var_mut(var).is_constexpr = true;
        self.table.var_mut(var).value = result.value;
        // Run a small virtual machine. For each iteration, check the condition, and run the loop statement.
        let mut i = 0;
        loop {
            let result = self.table.expr_type_analysis(scope, cond_expr.child_first(), false).unwrap(&self.errors);
            if !result.is_constexpr() {
                self.errors.error(cond_expr, Diag::UnrolledLoopNotConstexpr, &[]);
                break;
            }
            // Break if condition is false.
            if result.value.comp_as::<i32>(0) == 0 {
                break;
            }
            // Break if too many iterations.
            if i >= 64 {
                self.errors.error(stmt, Diag::UnrolledLoopTooManyIterations, &[]);
                break;
            }
            // Generate the loop body.
            self.jump_to(stmt.body().front());
            self.local_scope(stmt.body(), scope);

            // Evaluate the loop statement.
            let value = self.eval_constexpr_with_side_effects(var, end_expr, scope);
            self.table.var_mut(var).value = value;
            if self.errors.err_handler.has_error() {
                break;
            }
            i += 1;
        }

        // Restore.
        self.table.var_mut(var).is_constexpr = false;

        self.jump_to(stmt.back().next());
    }

    fn eval_constexpr_with_side_effects(&mut self, var: VarId, expr: Expr<'a>, scope: ScopeId) -> ConstexprValue {
        if expr.child_count() == 2 {
            // ExpressionParser will not evaluate increment and decrement operators.
            // We have to handle it ourselves.
            let mut op_type = TokenType::Invalid;
            let mut local_var = LocalVar::from(expr.child_first());
            if expr.child_last().type_() == NodeType::Op {
                op_type = expr.back().type_();
            } else if expr.child_first().type_() == NodeType::Op {
                local_var = LocalVar::from(expr.child_last());
                op_type = expr.front().type_();
            }

            if local_var.is_valid() {
                if scope.lookup_variable(self.table, local_var.identifier()) != var {
                    let name = &self.table.var(var).identifier;
                    self.errors.error(expr, Diag::UnrolledLoopMustAssignToVar, &[name]);
                    return ConstexprValue::from(0);
                }
                // Assign with the correct type cast.
                match op_type {
                    TokenType::Decrement => {
                        self.table.var_mut(var).value.pre_decrement();
                        return self.table.var(var).value.clone();
                    }
                    TokenType::Increment => {
                        self.table.var_mut(var).value.pre_increment();
                        return self.table.var(var).value.clone();
                    }
                    _ => {}
                }
            }
        } else {
            // ExpressionParser will not evaluate assignment operator (=,+=,-=, ..)s.
            // We have to handle it ourselves.
            let local_var = LocalVar::from(expr.child_first());
            if local_var.is_valid() {
                if scope.lookup_variable(self.table, local_var.identifier()) != var {
                    let name = &self.table.var(var).identifier;
                    self.errors.error(expr, Diag::UnrolledLoopMustAssignToVar, &[name]);
                    return ConstexprValue::from(0);
                }
                let op = local_var.next();
                if op.type_() == NodeType::Op {
                    let node = op.next();

                    let result = self.table.expr_type_analysis(scope, node, false).unwrap(&self.errors);
                    if !result.is_constexpr() {
                        let name = &self.table.var(var).identifier;
                        self.errors.error(expr, Diag::UnrolledLoopNotConstexpr, &[name]);
                        return ConstexprValue::from(0);
                    }

                    // Assign with the correct type cast.
                    let mut value = self.table.var(var).value.clone();
                    let is_assigned = match op.front().type_() {
                        TokenType::Assign => {
                            value = result.value;
                            true
                        }
                        TokenType::AssignAdd => {
                            value += &result.value;
                            true
                        }
                        TokenType::AssignSub => {
                            value -= &result.value;
                            true
                        }
                        TokenType::AssignMul => {
                            value *= &result.value;
                            true
                        }
                        TokenType::AssignDiv => {
                            if contains_zero(&result.value) {
                                self.errors.error(expr, Diag::ConstexprDivisionByZero, &[]);
                                return ConstexprValue::from(0);
                            }
                            value /= &result.value;
                            true
                        }
                        _ => false,
                    };
                    if is_assigned {
                        self.table.var_mut(var).value = value.clone();
                        return value;
                    }
                }
            }
        }
        let name = &self.table.var(var).identifier;
        self.errors.error(expr, Diag::UnrolledLoopInvalidExpression, &[name]);
        ConstexprValue::from(0)
    }

    fn for_loop(&mut self, stmt: ForLoop<'a>, scope: ScopeId) {
        if stmt.condition().attributes().contains_attr("unroll") {
            self.loop_unroll(stmt, scope);
            return;
        }
        self.match_if(TokenType::For);
        self.condition(stmt.condition(), scope, true, true);
        self.local_scope(stmt.body(), scope);
    }

    fn while_loop(&mut self, stmt: WhileLoop<'a>, scope: ScopeId) {
        self.match_if(TokenType::While);
        self.condition(stmt.condition(), scope, false, true);
        self.local_scope(stmt.body(), scope);
    }

    fn do_while_loop(&mut self, stmt: DoWhileLoop<'a>, scope: ScopeId) {
        self.match_if(TokenType::Do);
        self.local_scope(stmt.body(), scope);
        self.match_if(TokenType::While);
        self.condition(stmt.condition(), scope, false, true);
        self.match_if(';');
    }

    fn local_statement(&mut self, stmt: LocalStmt<'a>, scope: ScopeId) {
        self.skip_node(stmt.attributes());

        if let Some((fun, call)) = self.get_inlined_function(stmt.expr(), scope) {
            self.inline_function(fun, call, scope);
            self.jump_to(stmt.back().next());
            return;
        }

        let result = self.expr(stmt.expr(), scope);
        self.builder.ss += &result.str;
        self.builder.curr = stmt.expr().back().next();
        self.match_if(';');
    }

    fn namespace_decl(&mut self, ns: ast::Namespace<'a>, scope: ScopeId) {
        let mut sym = scope;
        for id in ns.identifier().children_of_type::<Id>() {
            let Some(child) = self.table.scope(sym).scopes.get(id.str()).copied() else {
                // The original takes it for granted that the symbol table made it.
                self.errors.error(id, Diag::CompilerErrorChildScopeNotFound, &[]);
                return;
            };
            sym = child;
        }
        self.skip_if(TokenType::Namespace);
        self.skip_node(ns.identifier());
        self.local_scope(ns.body(), sym);
    }

    // `enum_decl` to `union_setter` are in codegen_class.rs.

    /// `func_forward_decl(FuncDecl, SymbolScope &)`: the prototype of a function defined further on.
    pub(super) fn func_forward_decl_of_decl(&mut self, decl: FuncDecl<'a>, scope: ScopeId) {
        let Some(fun) = self.table.scope(scope).lookup_function_str(decl.identifier().str()) else {
            debug_assert!(false, "function without a symbol");
            return;
        };
        let body_scope = fun.scope();
        // No `jump_to` the front: adds too many directives.
        self.builder.curr = decl.front();
        self.skip_node(decl.attributes());
        self.skip_if(TokenType::Static);
        self.id_type(decl.return_type(), scope);
        self.id_func_resolved(decl.identifier(), decl.arguments(), scope, scope, None);
        self.func_arg_list(decl.arguments(), body_scope, false, true);
        self.builder.push_str(";\n");
    }

    /// `func_forward_decl(FuncForwardDecl, SymbolScope &)`.
    pub(super) fn func_forward_decl(&mut self, decl: FuncForwardDecl<'a>, scope: ScopeId) {
        // Prototypes are not needed with MSL wrapper class.
        self.builder.ss += "\n#ifndef GPU_METAL\n";
        let id = decl.identifier().str();
        if let Some(fun) = self.table.scope(scope).lookup_function_str(id) {
            let body_scope = fun.scope();
            self.jump_to(decl.front());
            self.builder.curr = decl.front();
            self.skip_node(decl.attributes());
            self.skip_if(TokenType::Static);
            self.id_type(decl.return_type(), scope);
            self.id_func_resolved(decl.identifier(), decl.arguments(), scope, scope, None);
            self.func_arg_list(decl.arguments(), body_scope, false, true);
            self.builder.push_str(";\n");
        } else {
            self.errors.error(decl, Diag::UnknownFunction, &[&id]);
        }
        self.builder.ss += "#endif\n";
    }

    /// `condition(const SymbolScope *)`: the defines the resource tables among the variables of a scope ask for.
    pub(super) fn condition_scope(&self, scope: ScopeId) -> String {
        let mut str = String::new();
        for (_, _, var) in self.table.scope(scope).variables.iter_hash_order() {
            let cls = self.table.cls(self.table.var(var).type_);
            if cls.is_srt() {
                if cls.srt_type == ResourceTableType::VERTEX_OUT {
                    str += &format!(" && defined(IFACE_INFO_{}_t)", cls.identifier);
                } else {
                    str += &format!(" && defined(CREATE_INFO_{})", cls.identifier);
                }
            }
        }
        str.get(4..).unwrap_or("").to_string()
    }

    /// `condition(const SymbolFunction *)`: the defines a function is compiled under.
    pub(super) fn condition_function(&self, fun: FunId) -> String {
        let func = self.table.fun(fun);
        let writes_to = |srt_type: ResourceTableType| {
            func.arg_types
                .iter()
                .zip(&func.arg_const)
                .any(|(arg_type, is_const)| self.table.cls(*arg_type).srt_type == srt_type && !is_const)
        };

        let mut str = String::new();
        // Make functions writing to vertex outputs limited to the vertex shader.
        if writes_to(ResourceTableType::VERTEX_OUT) {
            str += " && defined(GPU_VERTEX_SHADER)";
        }
        // Make functions writing to fragment outputs limited to the fragment shader.
        if writes_to(ResourceTableType::FRAGMENT_OUT) {
            str += " && defined(GPU_FRAGMENT_SHADER)";
        }

        if func.is_entry_point() {
            str += &format!(" && defined(ENTRY_POINT_{})", func.identifier);
            str += match func.entry_point_type {
                EntryPointType::FRAG => " && defined(GPU_FRAGMENT_SHADER)",
                EntryPointType::VERT => " && defined(GPU_VERTEX_SHADER)",
                EntryPointType::COMP => " && defined(GPU_COMPUTE_SHADER)",
                EntryPointType::NONE => "",
            };
        } else {
            let scope_str = self.condition_scope(fun.scope());
            if !scope_str.is_empty() {
                str += &format!(" && {scope_str}");
            }
        }

        str.get(4..).unwrap_or("").to_string()
    }

    /// `inst_fn`: the resolved, templated function instance; None for a function that isn't a template.
    pub(super) fn func_decl(&mut self, decl: FuncDecl<'a>, scope: ScopeId, inst_fn: Option<FunId>) {
        let body = decl.body();

        let inst_fn = inst_fn
            .unwrap_or_else(|| self.id_func_resolved_lookup(decl.identifier(), decl.arguments(), scope, scope, None));

        let func = self.table.fun(inst_fn);
        if func.is_inline {
            // Do not emit inline function.
            return;
        }

        if func.fn_type == FunctionType::MEMBER && decl.is_template() {
            if let Some(cls) = func.parent_class() {
                // Leave a breadcrumb for a mutation pass which will move the following forward declaration all the way
                // up at the class declaration. This is needed to allow other member functions to call the templated
                // function.
                self.builder.ss += &format!("#pragma member_forward_decl {}\n", self.table.cls(cls).identifier);
                self.builder.ss += &format!("{} {}", self.table.cls(func.return_type).identifier, func.identifier);
                self.builder.curr = decl.arguments().front();
                self.func_arg_list(decl.arguments(), inst_fn.scope(), false, false);
                self.builder.ss += ";\n";
            } else {
                self.errors.error(decl, Diag::CompilerErrorMemberFuncNoClass, &[]);
            }
        }

        let cond = self.condition_function(inst_fn);
        if !cond.is_empty() {
            self.builder.ss += &format!("#if {cond}\n");
        }

        self.jump_to(decl.front());
        self.skip_node(decl.attributes());
        self.skip_if(TokenType::Static);
        // Note that we match the id type from inside the function scope in order to match template argument aliases.
        self.id_type(decl.return_type(), inst_fn.scope());

        self.builder.curr = decl.identifier().back();
        let identifier = format!("{}{}", self.table.fun(inst_fn).identifier, trivia(decl.identifier()));
        self.builder.push_str(&identifier);

        let is_entry_point = self.table.fun(inst_fn).is_entry_point();
        if is_entry_point {
            self.builder.curr = decl.arguments().back();
            self.builder.push_str("()\n");
        } else {
            self.func_arg_list(decl.arguments(), inst_fn.scope(), true, false);
        }

        self.local_scope(body, inst_fn.scope());

        if !cond.is_empty() {
            self.builder.ss += "#endif\n";
        }

        if is_entry_point {
            self.entry_point_arg_list_metadata(decl, inst_fn);
        }
    }

    /// The `force_inline` function an expression is a call of, if it is nothing else.
    fn get_inlined_function(&self, expr: Expr<'a>, scope: ScopeId) -> Option<(FunId, FuncCall<'a>)> {
        let call = FuncCall::from(expr.child_first());
        if !call.is_valid() {
            return None;
        }
        if !expr.has_single_child() || expr.parent().parent().type_() == NodeType::Condition {
            return None;
        }

        let fun = self.id_func_resolved_lookup(call.identifier(), call.parameters(), scope, scope, None);
        self.table.fun(fun).is_inline.then_some((fun, call))
    }

    /// Writes the body of `fun` in place; gives the name of the variable with the returned value.
    fn inline_function(&mut self, fun: FunId, call: FuncCall<'a>, scope: ScopeId) -> String {
        let uuid = call.front().index.to_string();
        let ret_val = format!("_r{uuid}");

        if self.inlining_stack.contains(&fun) {
            self.errors.error(call, Diag::InliningRecursive, &[]);
            return String::new();
        }

        self.inlining_stack.push(fun);
        let _note = self.errors.note(call, Diag::NoteInInliningOf, &[&self.table.fun(fun).original]);

        let decl = self.table.fun(fun).decl;
        self.jump_to(decl.front());

        // Communicate the name of the return variable to the return statements.
        if let Some(var) = self.table.fun(fun).lookup_variable_str(SymbolFunction::INLINE_FN_RET_ID) {
            self.table.var_mut(var).identifier = ret_val.clone();
            // Create return variable if any.
            let return_type = self.table.fun(fun).return_type;
            self.builder.ss += &format!("{} {ret_val};\n", self.table.cls(return_type).identifier);
        }

        // IMPORTANT: We only emit the `do {} while(false)` if inlined function has a return statement otherwise it can
        // increase compile time drastically (see #166511).
        let has_return_stmt = decl.descendants_of_type::<ReturnStmt>().next().is_some();

        // Create local scope.

        if has_return_stmt {
            self.builder.ss += "do ";
        }
        self.builder.ss += "{\n";
        self.jump_to(decl.front());

        // Declare argument copies.
        let mut arg_i = 0;
        let mut param = Expr::from(call.parameters().child_first());
        let mut original_identifiers: Vec<String> = Vec::new();
        for arg in decl.arguments().children_range() {
            let arg = FuncArg::from(arg);
            let var = fun.scope().lookup_variable(self.table, arg.identifier());
            let arg_default = self.table.fun(fun).arg_defaults.get(arg_i).copied().unwrap_or_default();

            if !param.is_valid() && (arg.is_reference() || !arg_default.is_valid()) {
                self.errors.error(call, Diag::MissingParameterForCall, &[&self.table.var(var).identifier]);
                continue;
            }

            original_identifiers.push(self.table.var(var).identifier.clone());

            if arg.is_reference() || self.table.cls(self.table.var(var).type_).is_opaque {
                // Check if reference has no side effect.
                self.table.expr_type_analysis(scope, param.child_first(), true).unwrap(&self.errors);
                let value = self.expr(param, scope);
                self.table.var_mut(var).identifier = value.str;
            } else {
                // Make parameter name unique to avoid shadowing.
                let id = format!("_{}{uuid}", arg.identifier().str());
                // Change the mangled name of the argument.
                self.table.var_mut(var).identifier = id.clone();

                let init_expr = if param.is_valid() { param } else { arg_default };
                if let Some(arg_type) = self.table.fun(fun).arg_types.get(arg_i) {
                    self.builder.ss += &self.table.cls(*arg_type).identifier;
                }
                self.builder.ss += &format!(" {id}");
                let value = self.expr(init_expr, scope);
                self.builder.ss += &format!(" = {}; ", value.str);
            }
            param = Expr::from(param.next());
            arg_i += 1;
        }
        self.builder.ss += "\n";

        self.local_scope(decl.body(), fun.scope());

        // Close the local scope.
        self.builder.ss += if has_return_stmt { "} while (false);\n" } else { "}\n" };

        self.inlining_stack.pop();

        // Restore argument identifiers.
        for (arg, original) in decl.arguments().children_range().zip(original_identifiers) {
            let var = fun.scope().lookup_variable(self.table, FuncArg::from(arg).identifier());
            self.table.var_mut(var).identifier = original;
        }

        ret_val
    }

    fn entry_point_arg_list_metadata(&mut self, decl: FuncDecl<'a>, fun: FunId) {
        // For now, just emit good old create info macros.
        let mut create_info_decl = String::new();

        for attr in decl.attributes().children_of_type::<Attr>() {
            match attr.identifier().str() {
                "clip_control" => create_info_decl += "BUILTINS(BuiltinBits::CLIP_CONTROL)\n",
                "texture_atomic" => create_info_decl += "BUILTINS(BuiltinBits::TEXTURE_ATOMIC)\n",
                "early_fragment_tests" => create_info_decl += "EARLY_FRAGMENT_TEST(true)\n",
                "local_size" => {
                    create_info_decl += &format!("LOCAL_GROUP_SIZE{}\n", attr.parameters().str());
                }
                "metal_max_total_threads_per_threadgroup" => {
                    create_info_decl += &format!("MTL_MAX_TOTAL_THREADS_PER_THREADGROUP{}\n", attr.parameters().str());
                }
                _ => {}
            }
        }

        for arg in decl.arguments().children_of_type::<FuncArg>() {
            let attr = resource_type_from_attributes(arg.attributes()).unwrap(&self.errors);

            let var = fun.scope().lookup_variable(self.table, arg.identifier());
            let cls = self.table.var(var).type_;
            let resolved_type = self.table.cls(cls).identifier.clone();

            match attr.res_type {
                ResourceType::VERTEX_ID
                | ResourceType::INSTANCE_ID
                | ResourceType::POINT_SIZE
                | ResourceType::CLIP_DISTANCES
                | ResourceType::LAYER
                | ResourceType::VIEWPORT_INDEX
                | ResourceType::FRAG_COORD
                | ResourceType::POINT_COORD
                | ResourceType::FRONT_FACING
                | ResourceType::GLOBAL_INVOCATION_ID
                | ResourceType::LOCAL_INVOCATION_ID
                | ResourceType::LOCAL_INVOCATION_INDEX
                | ResourceType::WORK_GROUP_ID
                | ResourceType::BASE_INSTANCE
                | ResourceType::NUM_WORK_GROUP
                | ResourceType::INSTANCE_INDEX
                | ResourceType::STENCIL_REF => {
                    let res_condition_lambda = self.parse_condition_as_lambda(fun.scope(), arg.attributes());
                    create_info_decl +=
                        &format!(".builtins(BuiltinBits::{}{res_condition_lambda})\n", attr.res_type.to_str());
                }
                ResourceType::BARY_COORD => {
                    let res_condition_lambda = self.parse_condition_as_lambda(fun.scope(), arg.attributes());
                    create_info_decl += &format!(".builtins(BuiltinBits::BARYCENTRIC_COORD{res_condition_lambda})\n");
                }
                ResourceType::FRAG_DEPTH => {
                    for attr in arg.attributes().children_of_type::<Attr>() {
                        if attr.identifier().str() == "frag_depth" {
                            let depth_write = attr.parameters().splat_1().arg1.str().to_ascii_uppercase();
                            create_info_decl += &format!("DEPTH_WRITE(DepthWrite::{depth_write})\n");
                        }
                    }
                }
                ResourceType::RESOURCE_TABLE => {
                    let res_condition_lambda = self.parse_condition_as_lambda(fun.scope(), arg.attributes());
                    create_info_decl += &if res_condition_lambda.is_empty() {
                        format!("ADDITIONAL_INFO({resolved_type})\n")
                    } else {
                        format!(".additional_info_with_condition(\"{resolved_type}\"{res_condition_lambda})\n")
                    };
                }
                ResourceType::SUBPASS_IN | ResourceType::OUT | ResourceType::IN => {
                    if self.table.cls(cls).srt_type == ResourceTableType::VERTEX_OUT {
                        // Empty without a condition.
                        let res_condition_lambda = self.parse_condition_as_lambda(fun.scope(), arg.attributes());
                        create_info_decl += &format!(".vertex_out({resolved_type}_t{res_condition_lambda})\n");
                    } else {
                        create_info_decl += &format!("ADDITIONAL_INFO({resolved_type})\n");
                    }
                }
                ResourceType::POSITION
                | ResourceType::LEGACY_INFO
                | ResourceType::LEGACY_IFACE
                | ResourceType::COMPILATION_CONST
                | ResourceType::SPECIALIZATION_CONST
                | ResourceType::PUSH_CONST
                | ResourceType::SAMPLER
                | ResourceType::IMAGE
                | ResourceType::UNIFORM_BUF
                | ResourceType::STORAGE_BUF
                | ResourceType::ACCELERATION_STRUCTURE
                | ResourceType::SHARED
                | ResourceType::VERT_ATTR_IN
                | ResourceType::VERT_ATTR_OUT
                | ResourceType::FRAG_IN
                | ResourceType::FRAG_OUT
                | ResourceType::CLIP_CONTROL
                | ResourceType::CONDITION
                | ResourceType::CAPACITY
                | ResourceType::FREQUENCY
                | ResourceType::DUAL_SOURCE_INDEX
                | ResourceType::RASTER_ORDER_GROUP
                | ResourceType::NONE => {}
            }
        }

        if create_info_decl.is_empty() {
            create_info_decl += "DEFINE(\"EMPTY_CREATE_INFO\")\n";
        }

        self.metadata.create_infos_declarations.push(format!(
            "GPU_SHADER_CREATE_INFO({}_infos_)\n{create_info_decl}GPU_SHADER_CREATE_END()\n",
            self.table.fun(fun).identifier
        ));
    }

    pub(super) fn func_arg_list(
        &mut self,
        list: FuncArgList<'a>,
        scope: ScopeId,
        with_trivia: bool,
        no_arg_name: bool,
    ) {
        self.match_if('(');

        // Invalid, so no method, for the arguments of a prototype.
        let decl = FuncDecl::from(list.parent());
        if decl.is_method() && !decl.is_static() {
            let cls = decl.parent_class();
            if decl.is_const() {
                self.builder.ss += "const ";
            }
            let cls_resolved = self.id_type_resolved(cls.identifier(), scope);
            if self.table.cls(cls_resolved).is_srt() {
                // WORKAROUND: Do not pass SRT by reference otherwise we get a compilation error on metal we cannot
                // bind to a temporary when the caller is just calling a constructor as the parameter.
                self.builder.ss += "this_";
            } else {
                self.builder.ss += "&this_";
            }

            if !list.is_empty() {
                self.builder.ss += ", ";
            }
            self.builder.curr = list.front().next();
        }

        if self.builder.curr != ')' {
            for (i, arg) in (0..).zip(list.children_of_type::<FuncArg>()) {
                self.skip_node(arg.attributes());
                self.id_type(arg.type_(), scope);
                self.declarator(arg.declarator(), scope, true, if no_arg_name { i } else { -1 });
                self.match_if(',');
            }
        }

        if with_trivia {
            self.match_if(')');
            self.skip_if(TokenType::Const);
        } else {
            // The original then asks for the token after a `const`, without going there.
            self.builder.push_str(")");
        }
    }

    /// The instance `lookup_inst` finds for a class template, and its full name.
    fn class_instance(
        &self,
        decl: ClassDecl<'a>,
        list: ast::TemplateParamList<'a>,
        scope: ScopeId,
    ) -> Option<Inst<'a, ClsId>> {
        let base_cls = scope.lookup_class_base(self.table, decl.identifier());
        let Some(template_data) = self.table.cls(base_cls).template_data else {
            self.errors.error(decl.identifier(), Diag::TemplateMissingDefinition, &[]);
            return None;
        };
        let template_data = self.table.tmp_cls(template_data);
        // Instantiation should have been checked already.
        let inst = template_data.lookup_inst(list, scope, self.table);
        Some(Inst { symbol: inst.first, full_id: inst.second, decl: template_data.decl.decl() })
    }

    /// The instance `lookup_inst` finds for a function template, and its full name.
    fn function_instance(
        &self,
        id: IdQualified<'a>,
        list: ast::TemplateParamList<'a>,
        scope: ScopeId,
    ) -> Option<Inst<'a, FunId>> {
        let base_fn = scope.lookup_function_base(self.table, id);
        let Some(template_data) = self.table.fun(base_fn).template_data else {
            self.errors.error(id, Diag::TemplateMissingDefinition, &[]);
            return None;
        };
        let template_data = self.table.tmp_fun(template_data);
        // Instantiation should have been checked already.
        let inst = template_data.lookup_inst(list, scope, self.table);
        Some(Inst { symbol: inst.first, full_id: inst.second, decl: template_data.decl.decl() })
    }

    /// `func_decl(decl, *temp_fn->parent, temp_fn)`.
    fn func_instance_decl(&mut self, decl: FuncDecl<'a>, temp_fn: FunId) {
        let parent = self.table.fun(temp_fn).parent.unwrap_or(self.table.root);
        self.func_decl(decl, parent, Some(temp_fn));
    }

    fn template_inst(&mut self, temp_decl: TemplateInst<'a>, scope: ScopeId) {
        if temp_decl.is_class() {
            let decl = ClassDecl::from(temp_decl.decl());
            let Some(inst) = self.class_instance(decl, temp_decl.parameters(), scope) else { return };
            let _note =
                self.errors.note(decl.identifier(), Diag::NoteInstantiationClassTemplateRequested, &[&inst.full_id]);
            self.class_decl(inst.decl.into(), scope, 0, Some(inst.symbol));
        } else {
            let decl = FuncForwardDecl::from(temp_decl.decl());
            let Some(inst) = self.function_instance(decl.identifier(), temp_decl.parameters(), scope) else { return };
            let _note =
                self.errors.note(decl.identifier(), Diag::NoteInstantiationFuncTemplateRequested, &[&inst.full_id]);
            self.func_instance_decl(inst.decl.into(), inst.symbol);
        }
    }

    fn template_spec(&mut self, temp_spec: TemplateSpec<'a>, scope: ScopeId) {
        if temp_spec.is_class() {
            let decl = ClassDecl::from(temp_spec.decl());
            let Some(inst) = self.class_instance(decl, temp_spec.parameters(), scope) else { return };
            let _note =
                self.errors.note(decl.identifier(), Diag::NoteInstantiationClassTemplateRequested, &[&inst.full_id]);
            self.class_decl(decl, scope, 0, Some(inst.symbol));
        } else {
            let decl = FuncDecl::from(temp_spec.decl());
            let Some(inst) = self.function_instance(decl.identifier(), temp_spec.parameters(), scope) else { return };
            let _note =
                self.errors.note(decl.identifier(), Diag::NoteInstantiationFuncTemplateRequested, &[&inst.full_id]);
            self.func_instance_decl(decl, inst.symbol);
        }
    }

    /// The directives that can stand between the branches of an if statement.
    fn preprocessor_after(&mut self, body: LocalScope<'a>) {
        let mut node = body.next();
        while node.type_() == NodeType::Preprocessor {
            self.builder.push_node(node);
            node = node.next();
        }
    }

    /// Match if/else if/else statements.
    fn if_statement(
        &mut self,
        decl: Node<'a>,
        parent_scope: ScopeId,
        local_scope_id: &mut i32,
        preceded_by_true_if_constexpr: bool,
        preceded_by_regular_if: bool,
    ) {
        let scope = parent_scope.child_scope(self.table, *local_scope_id);
        *local_scope_id += 1;
        let Some(scope) = scope else {
            self.errors.error(decl, Diag::CompilerErrorChildScopeNotFound, &[]);
            return;
        };

        self.jump_to(decl.front());

        let cond = Condition::from(decl.child_first());

        let mut is_constexpr = cond.is_valid() && cond.front().prev() == TokenType::Constexpr;

        let mut constexpr_value = true;
        if cond.is_valid() {
            let stmt = LocalStmt::from(cond.child_first());
            let result = self.table.expr_type_analysis(scope, stmt.expr().child_first(), false).unwrap(&self.errors);

            if is_constexpr && !result.is_constexpr() {
                // Report error if expression couldn't be evaluated.
                self.errors.error(stmt, Diag::ConstexprIfConditionNotConstexpr, &[]);
            } else if result.is_constexpr() {
                // Expression was evaluated successfully. Treat the statement as constexpr.
                is_constexpr = true;
            }

            if result.is_constexpr() {
                constexpr_value = result.value.comp_as::<i32>(0) != 0;
            }

            if cond.attributes().contains_attr("static_branch") {
                self.errors.error(decl, Diag::StaticBranchMissingPrevious, &[]);
            }
        }

        // Generate a 'else' statement only if there is a non-constexpr if above in the chain, and if no 'if constexpr'
        // evaluated to true above in the chain, and if not a 'if constexpr' itself.
        if preceded_by_regular_if && !preceded_by_true_if_constexpr && (!is_constexpr || constexpr_value) {
            self.match_if(TokenType::Else);
        } else {
            self.skip_if(TokenType::Else);
        }

        // Generate a if statement only if this is not a 'if constexpr', and if no 'if constexpr' evaluated to true
        // above in the chain.
        if !is_constexpr && !preceded_by_true_if_constexpr {
            self.match_if(TokenType::If);
            self.skip_if(TokenType::Constexpr);
            if cond.is_valid() {
                self.condition(cond, scope, false, true);
            }
        } else {
            self.skip_if(TokenType::If);
            self.skip_if(TokenType::Constexpr);
            self.skip_node(cond);
        }

        let body = LocalScope::from(decl.child_last_of(NodeType::LocalScope));

        if !preceded_by_true_if_constexpr && (!is_constexpr || constexpr_value) {
            self.local_scope(body, scope);
        }

        // Process preprocessor directive that can be added between if statements.
        self.preprocessor_after(body);

        let next = decl.next();
        if matches!(next.type_(), NodeType::ElseIfStmt | NodeType::ElseStmt) {
            self.if_statement(
                next,
                parent_scope,
                local_scope_id,
                preceded_by_true_if_constexpr || (is_constexpr && constexpr_value),
                preceded_by_regular_if || !is_constexpr,
            );
        } else {
            self.jump_to(next.front());
        }
    }

    /// Reports the use of a resource whose `condition` attribute no static branch around it checks.
    fn check_condition(&self, id: IdQualified<'a>, expr: Expr<'a>) {
        // Split the expression to check into subexpressions to test individually.
        let expr_split = self.static_condition_stack.check_condition(expr);

        if !expr_split.is_empty() {
            let _note = self.errors.note(expr, Diag::ConditionAttributeDeclaredHere, &[&""]);
            self.errors.error(id, Diag::ConditionAttributeNotChecked, &[&id.str()]);
        }
    }

    fn static_if_statement(&mut self, decl: Node<'a>, parent_scope: ScopeId, local_scope_id: &mut i32, first: bool) {
        let scope = parent_scope.child_scope(self.table, *local_scope_id);
        *local_scope_id += 1;
        let Some(scope) = scope else {
            self.errors.error(decl, Diag::CompilerErrorChildScopeNotFound, &[]);
            return;
        };

        let cond = Condition::from(decl.child_first());

        if cond.is_valid() {
            if !cond.attributes().contains_attr("static_branch") {
                self.errors.error(decl, Diag::StaticBranchRequiredByPrevious, &[]);
            }
            if cond.front().prev() == TokenType::Constexpr {
                self.errors.error(decl, Diag::StaticBranchConstexprIfNotAllowed, &[]);
            }
            let stmt = LocalStmt::from(cond.child_first());
            let mut unused_count = 0;
            // Checks that condition is made of compilation constants or constexpr.
            let cond_str = self
                .table
                .expr_to_string(parent_scope, stmt.expr().child_first(), &mut unused_count, true)
                .unwrap(&self.errors);
            self.builder.ss += &format!("{}{cond_str}\n", if first { "#if " } else { "#elif " });

            self.static_condition_stack.push_positive_condition(cond);
        } else {
            self.builder.ss += "#else\n";
        }

        self.skip_if(TokenType::If);
        self.skip_if(TokenType::Constexpr);
        self.skip_node(cond);

        let body = LocalScope::from(decl.child_last_of(NodeType::LocalScope));
        self.jump_to(body.front());

        self.local_scope(body, scope);

        if cond.is_valid() {
            // Convert the active condition into an inactive one (negated).
            self.static_condition_stack.pop_positive_condition();
            self.static_condition_stack.push_negative_condition(cond);
        }

        // Process preprocessor directive that can be added between if statements.
        self.preprocessor_after(body);

        self.jump_to(body.back().next());

        let next = decl.next();
        if matches!(next.type_(), NodeType::ElseIfStmt | NodeType::ElseStmt) {
            self.static_if_statement(next, parent_scope, local_scope_id, false);
        } else {
            // Pretty align.
            self.builder.ss += &" ".repeat(decl.front().char_number());
            self.builder.ss += "#endif\n";
            self.jump_to(next.front());
        }

        if cond.is_valid() {
            // Remove the negated condition.
            self.static_condition_stack.pop_negative_condition();
        }
    }

    /// `condition(Condition, ...)`: what stands in the parentheses of an `if`, a `switch` or a loop.
    fn condition(&mut self, cond: Condition<'a>, scope: ScopeId, is_for_loop: bool, do_implicit_conversion: bool) {
        self.match_if('(');
        for child in cond.children_range() {
            match child.type_() {
                NodeType::VarDecl => {
                    self.var_decl(child.into(), scope, false);
                }
                NodeType::LocalStmt => {
                    let stmt = LocalStmt::from(child);
                    self.local_statement(stmt, scope);

                    // In for loops, only the center statement is a condition.
                    if do_implicit_conversion && (!is_for_loop || (child.prev().is_valid() && child.next().is_valid()))
                    {
                        let start = stmt.expr().child_first();
                        let type_ = self.table.expr_type_analysis(scope, start, false).unwrap(&self.errors).type_;
                        if type_ == self.table.int_cls {
                            self.builder.ss += "!=0";
                        } else if type_ == self.table.uint_cls {
                            self.builder.ss += "!=0u";
                        } else if type_ != self.table.bool_cls && type_ != self.table.bool32_t_cls {
                            let original = &self.table.cls(type_).original;
                            self.errors.error(child, Diag::TypeNotConvertibleToBool, &[original]);
                        }
                    }
                }
                // The original's note: structured bindings are still to do.
                _ => debug_assert!(false, "unexpected node in a condition"),
            }
            self.match_if(';');
        }
        self.match_if(')');
        self.skip_node(AttrList::from(cond.next()));
    }

    pub(super) fn expr(&mut self, node: Expr<'a>, scope: ScopeId) -> CodegenResult {
        debug_assert!(node.is_valid());
        CodegenExpressionParser::new(self, scope, node.child_first()).eval()
    }

    /// Return true if declaration was issued.
    pub(super) fn var_decl(&mut self, decl: VarDecl<'a>, scope: ScopeId, jump: bool) -> bool {
        let attr = resource_type_from_attributes(decl.attributes()).unwrap(&self.errors);

        if attr.res_type != ResourceType::NONE {
            // Resources are defined in global space at runtime.
            self.skip_node(decl);
            return false;
        }

        if scope.as_class().is_none() && decl.is_reference() {
            // Local references are simply pasted.
            self.skip_node(decl);
            return false;
        }

        if decl.has_single_declarator() {
            let d = Declarator::from(decl.child_first_of(NodeType::Declarator));
            let var = self.table.var(scope.lookup_variable(self.table, d.identifier()));
            if var.is_bitfield && var.bit_offset != 0 {
                // Only declare the first member of each field.
                self.skip_node(decl);
                return false;
            }
        }

        if jump {
            self.jump_to(decl.front());
        }

        self.skip_node(decl.attributes());

        // `VarDecl::type_` is the declared type, `Node::type_` the kind of the node.
        let id_type = decl.type_();
        if id_type.identifier().str() == "auto" {
            let d = Declarator::from(decl.child_first_of(NodeType::Declarator));
            let cls = self.table.resolve_auto_type(scope, d).unwrap(&self.errors);
            let text = format!("{}{}", self.table.cls(cls).identifier, trivia(id_type.identifier()));
            self.builder.push_str(&text);
        } else {
            self.id_type(id_type, scope);
        }
        for d in decl.children_of_type::<Declarator>() {
            self.declarator(d, scope, false, -1);
            self.match_if(',');
        }
        self.match_if(';');
        true
    }

    pub(super) fn id_type(&mut self, type_: IdType<'a>, scope: ScopeId) {
        self.match_if(TokenType::Static);
        self.match_if([TokenType::Const, TokenType::Constexpr]);
        self.skip_if([TokenType::Struct, TokenType::Class, TokenType::Enum]);
        self.id_type_resolved(type_.identifier(), scope);
    }

    fn array_decl(&mut self, var: VarId, array: ArrayDecl<'a>, decl: Declarator<'a>, scope: ScopeId) {
        if !array.is_valid() {
            return;
        }

        let capacity_value = self.table.var(var).capacity_value;
        if array.dimensions() == 1 {
            if array.sub().is_empty() {
                let list = decl.initial_value().initializer_list();
                if !list.is_valid() {
                    self.errors.error(decl, Diag::ArrayNeedsSizeOrInitializer, &[]);
                }
                let size = list.child_count();
                self.builder.push_token(self.builder.curr);
                self.builder.ss += &size.to_string();
                self.builder.push_token(self.builder.curr);
                if size == 0 {
                    self.errors.error(decl, Diag::ArraySizeMustBeGreaterThanZero, &[]);
                }
                if capacity_value.is_valid() {
                    self.errors.error(decl, Diag::CapacityArrayImplicitSize, &[]);
                }
                return;
            }
            if capacity_value.is_valid() {
                self.builder.push_token(self.builder.curr);
                self.builder.push_str(&format!("SRT_CONSTANT_{}", capacity_value.str()));
                // Replace the whole expression.
                self.builder.curr = array.sub().back();
                self.builder.push_token(array.sub().back());
                return;
            }
        }

        for sub in array.children_of_type::<Subscript>() {
            if sub.is_empty() {
                self.errors.error(decl, Diag::ArrayMultidimensionalImplicitSize, &[]);
            } else {
                let result = self.table.expr_type_analysis(scope, sub.expr().child_first(), false);
                // Note: Do not report error. The size might be defined by compilation constant.
                if result.err.is_none() && result.value.is_constexpr() && result.value.value.comp_as::<i32>(0) <= 0 {
                    self.errors.error(decl, Diag::ArraySizeMustBeGreaterThanZero, &[]);
                }
            }
            self.builder.push_node(sub);
        }
    }

    /// If `skip_name_match_index` is not -1, will not try to match the declared argument name and declare empty.
    pub(super) fn declarator(
        &mut self,
        decl: Declarator<'a>,
        scope: ScopeId,
        skip_value: bool,
        skip_name_match_index: i32,
    ) {
        let array = decl.array();
        let var = scope.lookup_variable(self.table, decl.identifier());

        if self.table.var(var).is_bitfield && self.table.var(var).bit_offset != 0 {
            // Single declarators are skipped by `var_decl`. Reaching this point means the declarator is part of a
            // sequence, where omitting it would create invalid codegen.
            self.errors.error(decl, Diag::BitFieldNotSingleDeclarator, &[]);
        }

        let par = self.match_if('(');

        // Lookup the type from the declaration as var might be ERROR_SYMBOL for forward declared functions (because of
        // name mismatch).
        let type_ = scope.lookup_class(self.table, decl.type_().identifier(), None).unwrap(&self.errors);
        if self.table.cls(type_).is_srt() {
            // WORKAROUND: Do not pass SRT by reference because it causes issue on metal when the caller is just calling
            // the constructor in place.
            self.skip_if('&');
        } else {
            self.match_if('&');
        }

        if skip_name_match_index != -1 {
            // Do not try to match the identifier for forward declarations.
            self.builder.push_str(&format!("_{skip_name_match_index}"));
        } else {
            self.id_var_decl_resolved(decl.identifier(), scope);
        }

        if par {
            self.match_if(')');
        }

        self.array_decl(var, array, decl, scope);

        self.skip_node(decl.bitfield());

        let symbol = self.table.var(var);
        if !symbol.is_error && symbol.is_constexpr {
            let value = format!("= {}", symbol.value_str());
            self.builder.curr = decl.back();
            self.builder.push_str(&value);
            return;
        }

        if skip_value {
            self.skip_node(decl.initial_value());
        } else if decl.initial_value().is_valid() {
            self.assignment(decl.initial_value(), scope, var);
        } else if decl.initializer_list().is_valid() {
            let cls = symbol.type_;
            let result = self.initializer_list(decl.initializer_list(), scope, Some(cls), array.dimensions());
            self.builder.ss += &format!("={}", result.str);
            self.builder.curr = decl.back().next();
        }
    }

    fn assignment(&mut self, stmt: AssignStmt<'a>, scope: ScopeId, var: VarId) {
        if let Some((fun, call)) = self.get_inlined_function(stmt.expr(), scope) {
            // Check if this part of a declarator sequence before inlining.
            let d = Declarator::from(stmt.parent());
            let d_next = Declarator::from(d.next());
            // A sequence could be supported, but keep it simple for now. Continuing will trigger an error.
            if !d_next.is_valid() {
                // Need to stop the declaration here.
                self.builder.ss += ";";
                let val = self.inline_function(fun, call, scope);
                // Resume.
                self.jump_to(self.table.var(var).loc.tok);
                self.builder.ss += &format!("{} = {val}", self.table.var(var).identifier);
                self.builder.curr = stmt.back().next();
                return;
            }
        }

        self.match_if('=');
        let (cls, array_dim) = (self.table.var(var).type_, self.table.var(var).array_dimensions);
        let result = self.init_expression_or_initializer_list(stmt.child_first(), scope, Some(cls), array_dim.into());
        self.builder.ss += &result.str;
        self.builder.curr = stmt.back().next();
    }

    /// `cls` is None where the type isn't known (a null pointer in the original).
    pub(super) fn init_expression_or_initializer_list(
        &mut self,
        node: Node<'a>,
        scope: ScopeId,
        cls: Option<ClsId>,
        array_dim: i32,
    ) -> CodegenResult {
        match node.type_() {
            NodeType::InitializerList => self.initializer_list(node.into(), scope, cls, array_dim),
            NodeType::Expr => self.expr(node.into(), scope),
            _ => {
                debug_assert!(false, "neither an expression nor an initializer list");
                CodegenResult::new("", cls.unwrap_or(self.table.err_cls))
            }
        }
    }

    pub(super) fn initializer_list(
        &mut self,
        list: InitializerList<'a>,
        scope: ScopeId,
        cls: Option<ClsId>,
        array_dim: i32,
    ) -> CodegenResult {
        let is_empty = list.is_empty();
        let cls_or_err = cls.unwrap_or(self.table.err_cls);
        // Array initializer is the only place where we don't need to prepend the type.
        if array_dim <= 0 && (cls.is_none() || self.table.cls(cls_or_err).is_error) {
            // The original's note: long term, we can lookup what is the expected type of the expression and pass it
            // down the initializer tree.
            self.errors.error(list, Diag::InitializerListRequiresExplicitType, &[]);
            return CodegenResult::new("", cls_or_err);
        }

        let symbol = self.table.cls(cls_or_err);
        let (mut open, mut close) = if array_dim > 0 {
            // Only use aggregate syntax for arrays.
            ("{".to_string(), "}".to_string())
        } else if symbol.is_builtin() {
            // Use constructor syntax for builtin types.
            // (The original's `(0` for an empty list of a builtin type can't be reached.)
            (format!("{}(", symbol.identifier), ")".to_string())
        } else if is_empty {
            // Call default constructor.
            (format!("{}_ctor_(", symbol.identifier), ")".to_string())
        } else {
            // NOTE: Converting to `_ctor(id) param _rotc()` messes with the core syntax and prevent using AST for the
            // next lowering passes. Instead convert to _ctor(id, params) and lower it to final macro later.
            (format!("_ctor({},", symbol.identifier), ")".to_string())
        };
        open += trivia(list.front());
        close += trivia(list.back());

        let mut content = String::new();
        let mut designated = DesignatedInitializer::from(list.child_first());
        if designated.is_valid() {
            if array_dim > 0 {
                self.errors.error(designated, Diag::ExpectedArrayMemberInitializer, &[]);
            }
            // Iterate over the list of members, zero initializing the omitted members, until we find the given
            // initializer. If member is out of order or not existing, raise an error.
            for var in cls_or_err.scope().non_static_variables_in_declaration_order(self.table) {
                let var_type = self.table.var(var).type_;
                if designated.is_valid() && self.table.var(var).identifier == designated.identifier().str() {
                    let stmt = designated.assign();
                    let result = self.init_expression_or_initializer_list(stmt.child_first(), scope, Some(var_type), 0);
                    content += &result.str;
                    let comma = self.opt_str(designated.back().next(), TokenType::Comma);
                    content += if comma.is_empty() { "," } else { comma };
                    designated = DesignatedInitializer::from(designated.next());
                } else {
                    content += &self.default_value(var_type);
                    content += ",";
                }
            }

            if let Some(last_comma) = content.rfind(',') {
                content.truncate(last_comma);
            }

            if designated.is_valid() {
                let name = designated.identifier().str();
                let symbol = self.table.cls(cls_or_err);
                if symbol.lookup_variable_str(name).is_some_and(|var| !self.table.var(var).is_error) {
                    self.errors.error(designated, Diag::FieldDesignatorOutOfOrder, &[&name]);
                } else {
                    self.errors.error(designated, Diag::FieldDesignatorNotFound, &[&name, &symbol.identifier]);
                }
            }
        } else {
            for child in list.children_range() {
                // The original's note: the type of a member is still to do.
                let child_cls = if array_dim > 0 { cls } else { None };
                let result =
                    self.init_expression_or_initializer_list(child.child_last(), scope, child_cls, array_dim - 1);
                content += &result.str;
                content += self.opt_str(child.back().next(), TokenType::Comma);
            }
        }
        CodegenResult::new(open + &content + &close, cls_or_err)
    }

    // `opt_str` to `parse_condition_as_lambda` are in codegen_class.rs.
}

/// An instance of a template: its symbol, its name for messages, and the declaration below the template.
struct Inst<'a, T> {
    symbol: T,
    full_id: String,
    decl: Node<'a>,
}

/// `StaticConditionStack::SubCondition`: the nodes from `front` to `back`, a part of an expression.
#[derive(Clone, Copy, Debug)]
pub(super) struct SubCondition<'a> {
    front: Node<'a>,
    back: Node<'a>,
}

/// `CodegenContext::StaticConditionStack`: the conditions of the static branches around the current statement.
#[derive(Clone, Debug, Default)]
pub(super) struct StaticConditionStack<'a> {
    pos_conditions: Vec<Expr<'a>>,
    neg_conditions: Vec<Expr<'a>>,
}

impl<'a> StaticConditionStack<'a> {
    fn push_positive_condition(&mut self, cond: Condition<'a>) {
        // Note: Assumes If statements have only one LocalStmt.
        self.pos_conditions.push(cond.child_first().child_first().into());
    }

    fn pop_positive_condition(&mut self) {
        self.pos_conditions.pop();
    }

    fn push_negative_condition(&mut self, cond: Condition<'a>) {
        // Note: Assumes If statements have only one LocalStmt.
        self.neg_conditions.push(cond.child_first().child_first().into());
    }

    fn pop_negative_condition(&mut self) {
        self.neg_conditions.pop();
    }

    /// Checks if all conditions inside `expr` are already checked inside the active static conditions in the stack:
    /// gives those that aren't.
    fn check_condition(&self, expr: Expr<'a>) -> Vec<SubCondition<'a>> {
        // Note that an exact implementation would require a SAT Solver since this is a NP-complete problem (see
        // https://en.wikipedia.org/wiki/Boolean_satisfiability_problem)
        //
        // Since most of the conditions are simple we consider a series of non-nested expression ANDed together and
        // check for matching token strings for each sub expression.
        // This is enough for detecting 99% of the logic issues.

        // Split the expression to check into subexpressions to test individually.
        let mut expr_split = Self::split_expr(expr, TokenType::LogicalAnd);

        for cond in &self.pos_conditions {
            Self::remove_included_expr(&mut expr_split, &Self::split_expr(*cond, TokenType::LogicalAnd), false);
        }
        for cond in &self.neg_conditions {
            // Because of DeMorgan's law: `!(A || B) <=> !A && !B`
            // Split the condition on LogicalOr and negate each expression.
            Self::remove_included_expr(&mut expr_split, &Self::split_expr(*cond, TokenType::LogicalOr), true);
        }

        expr_split
    }

    fn split_expr(expr_split: Expr<'a>, split_token: TokenType) -> Vec<SubCondition<'a>> {
        let mut split = Vec::new();

        let mut front = expr_split.child_first();
        let mut back = front;

        while back.next().is_valid() {
            back = back.next();
            if back.front() == split_token {
                split.push(SubCondition { front, back: back.prev() });
                // Advance past the operator.
                front = back.next();
                back = front;
            }
        }
        if front.is_valid() {
            split.push(SubCondition { front, back });
        }
        split
    }

    fn remove_included_expr(
        expr_split: &mut Vec<SubCondition<'a>>,
        cond_split: &[SubCondition<'a>],
        negative_cond: bool,
    ) {
        expr_split.retain(|expr| {
            !cond_split.iter().any(|cond| Self::check_expression_inclusion(*expr, *cond, negative_cond))
        });
    }

    /// Check if `expr` is logically included inside `cond`.
    ///
    /// If `negative_cond` is true, checks if `expr` is starting with a negation and compare the rest of expression.
    /// This have the same effect as negating the condition.
    ///
    /// NOTE: This function doesn't aim to be a full inclusion check (NP-complete problem), but it should be at least
    /// conservative.
    fn check_expression_inclusion(expr: SubCondition<'a>, cond: SubCondition<'a>, negative_cond: bool) -> bool {
        // Check if both expressions are equivalent.
        let mut node_expr = expr.front;
        let mut node_cond = cond.front;
        if negative_cond {
            if node_expr.front() == '!' && node_expr.front().str().len() == 1 {
                node_expr = node_expr.next();
            } else {
                return false;
            }
        }
        let mut is_match = true;
        while is_match {
            match node_expr.type_() {
                NodeType::LocalVar | NodeType::Op | NodeType::NumConst => {
                    if node_expr.type_() == NodeType::LocalVar {
                        // Go to the last token of an accessor and check the last token.
                        // Don't do that for node_expr since it is not supposed to contain member access.
                        while node_cond.next().front() == '.' {
                            node_cond = node_cond.next().next();
                        }
                    }
                    if node_expr.type_() == NodeType::LocalVar && node_cond.type_() != NodeType::LocalVar {
                        // Invalid condition expression.
                        is_match = false;
                    } else {
                        // Textual comparison.
                        is_match &= node_expr.str() == node_cond.str();
                    }
                }
                _ => is_match = false,
            }

            let end_of_cond = node_cond.front() == cond.back.front();
            let end_of_expr = node_expr.front() == expr.back.front();

            if end_of_cond || end_of_expr {
                // Only valid match if both are terminated.
                is_match &= end_of_cond && end_of_expr;
                break;
            }

            node_expr = node_expr.next();
            node_cond = node_cond.next();

            // Kept from the original: this forgets a difference found above, so only the last node of a longer
            // expression is really compared.
            is_match = node_expr.type_() == node_cond.type_();
            if !node_expr.is_valid() {
                // Past the end, which the original takes for impossible.
                return false;
            }
        }
        is_match
    }
}

/// Every method notes its errors and goes on.
type ParserResult = Result<CodegenResult, Infallible>;

/// `CodegenContext::CodegenExpressionParser`: expression parser for code generation using Pratt parsing.
/// Evaluates operand types and emits tokens in source order.
struct CodegenExpressionParser<'c, 't, 'a> {
    ctx: &'c mut CodegenContext<'t, 'a>,
    scope: ScopeId,
    /// Point of instantiation of the containing function.
    poi: Option<SourceLocation<'a>>,
    node: Node<'a>,
}

impl<'c, 't, 'a> CodegenExpressionParser<'c, 't, 'a> {
    fn new(ctx: &'c mut CodegenContext<'t, 'a>, scope: ScopeId, start_node: Node<'a>) -> Self {
        let poi = scope.parent_function(ctx.table).and_then(|fun| ctx.table.fun(fun).poi);
        CodegenExpressionParser { ctx, scope, poi, node: start_node }
    }

    fn eval(mut self) -> CodegenResult {
        if !self.node.is_valid() {
            return self.err_result(self.node);
        }
        match PrattParser::expr(&mut self, BindingPower(0)) {
            Ok(result) => result,
            Err(never) => match never {},
        }
    }

    /// `{node, ctx.table.err_cls}`.
    fn err_result(&self, node: Node<'a>) -> CodegenResult {
        CodegenResult::new(node.str_full(), self.ctx.table.err_cls)
    }

    fn constructor(&mut self, construct: Constructor<'a>) -> CodegenResult {
        let ctx = &mut *self.ctx;
        let cls = self.scope.lookup_class(ctx.table, construct.identifier(), None).unwrap(&ctx.errors);
        if ctx.table.cls(cls).is_srt() {
            let name = &ctx.table.cls(cls).identifier;
            ctx.errors.error(construct, Diag::ResourceTableConstructorNotAllowed, &[name]);
        }

        ctx.initializer_list(construct.initializer_list(), self.scope, Some(cls), 0)
    }

    fn variable(&mut self, id: IdQualified<'a>, symbol_scope: ScopeId) -> CodegenResult {
        debug_assert!(id.is_valid());
        let whitespace = trivia(id);

        let table = &*self.ctx.table;
        let var_id = symbol_scope.lookup_variable(table, id);
        let var = table.var(var_id);
        if var.is_error {
            self.ctx.errors.error(id, Diag::UnknownVariable, &[&id.str()]);
            return CodegenResult::from_variable(table, var_id, whitespace);
        }

        if var.is_constexpr {
            return CodegenResult::from_variable(table, var_id, whitespace);
        }

        if var.condition.is_valid() {
            self.ctx.check_condition(id, var.condition);
        }

        if table.cls(var.type_).is_srt() {
            let followed_by_dot = id.back().next() == '.';
            let followed_by_member_call = id.parent().next().next().type_() == NodeType::FuncCall;
            if followed_by_dot && !followed_by_member_call {
                // Remove access to SRT type (makes the resource global).
                return CodegenResult::new(as_whitespace(id.str_full()), var.type_);
            }
            // SRT type is used in an expression (likely as function argument). Call the ctor.
            return CodegenResult::new(format!("{}_ctor_(){whitespace}", table.cls(var.type_).identifier), var.type_);
        }

        if var.reference_value.is_valid() {
            let reference_value = var.reference_value;
            return self.ctx.expr(reference_value, self.scope);
        }

        let preceded_by_dot = id.front().prev() == '.';
        if !var.is_static && !preceded_by_dot && var.parent_class().is_some() {
            return CodegenResult {
                str: format!("this_.{}{whitespace}", var.identifier),
                type_: var.type_,
                array_dim: var.array_dimensions,
                is_bitfield: false,
            };
        }
        CodegenResult::from_variable(table, var_id, whitespace)
    }

    fn function(&mut self, call: FuncCall<'a>, symbol_scope: ScopeId) -> CodegenResult {
        debug_assert!(call.is_valid());

        let id = call.identifier();

        // If accessing a function in a different class, we need to set the location at the point of instantiation.
        // Otherwise we cannot use CRTP patterns.
        let here = SourceLocation::from(id.front());
        let loc = if symbol_scope != self.scope { self.poi.unwrap_or(here) } else { here };

        let scope = self.scope;
        let ctx = &mut *self.ctx;
        let sym = ctx.id_func_resolved_lookup(id, call.parameters(), symbol_scope, scope, Some(loc));

        if ctx.table.fun(sym).is_error {
            ctx.errors.error(call, Diag::UnknownFunction, &[&id.str()]);
            return CodegenResult::new("", ctx.table.err_cls);
        }

        if ctx.table.fun(sym).is_inline {
            ctx.errors.error(call, Diag::InvalidInlinedFunctionLocation, &[]);
        }

        let list = call.parameters();
        let mut params_str = list.front().str_with_whitespace().to_string();
        if ctx.table.fun(sym).fn_type == FunctionType::MEMBER && list.parent().prev().back() != '.' {
            params_str += "this_";
            if !list.is_empty() {
                params_str += ", ";
            }
        }

        let mut param_count = 0;
        for param in list.children_of_type::<Expr>() {
            params_str += &ctx.expr(param, scope).str;
            params_str += ctx.opt_str(param.back().next(), TokenType::Comma);
            param_count += 1;
        }

        // Default arguments.
        let arg_defaults = ctx.table.fun(sym).arg_defaults.clone();
        for arg_default in arg_defaults.into_iter().skip(param_count) {
            if arg_default.is_valid() {
                if param_count != 0 {
                    params_str += ", ";
                }
                // Note: We evaluate the expression from where it was defined, in the function scope.
                params_str += &ctx.expr(arg_default, sym.scope()).str;
            } else {
                let name = &ctx.table.fun(sym).identifier;
                ctx.errors.error(list, Diag::MissingParameterForCall, &[name]);
            }
            param_count += 1;
        }

        params_str += list.back().str_with_whitespace();
        params_str += trivia(call);

        let sym = ctx.table.fun(sym);
        CodegenResult::new(format!("{}{}{params_str}", sym.identifier, trivia(id)), sym.return_type)
    }
}

impl<'a> PrattParser for CodegenExpressionParser<'_, '_, 'a> {
    type Output = CodegenResult;
    type Node = Node<'a>;
    type Error = Infallible;

    fn identifier(&mut self, t: Node<'a>) -> ParserResult {
        Ok(match t.type_() {
            NodeType::Constructor => self.constructor(t.into()),
            NodeType::FuncCall => self.function(t.into(), self.scope),
            NodeType::LocalVar => self.variable(LocalVar::from(t).identifier(), self.scope),
            _ => self.err_result(t),
        })
    }

    fn number_literal(&mut self, t: Node<'a>) -> ParserResult {
        Ok(CodegenResult::new(t.str_full(), self.ctx.table.get_literal_type(t.str())))
    }

    fn string_literal(&mut self, t: Node<'a>) -> ParserResult {
        Ok(CodegenResult::new(t.str_full(), self.ctx.table.str_cls))
    }

    fn parenthesis(&mut self, t: Node<'a>, _p: BindingPower) -> ParserResult {
        let result = self.ctx.expr(ExprSub::from(t).expr(), self.scope);
        let front = t.front().str_with_whitespace();
        let back = t.back().str_with_whitespace();
        Ok(CodegenResult::new(format!("{front}{}{back}", result.str), result.type_))
    }

    fn member(&mut self, left: CodegenResult, t: Node<'a>) -> ParserResult {
        let right = self.consume();
        Ok(match right.type_() {
            NodeType::FuncCall => {
                let rhs = self.function(right.into(), left.type_.scope());
                CodegenResult::new(left.str + t.str_full() + &rhs.str, rhs.type_)
            }
            NodeType::LocalVar => {
                let rhs = self.variable(LocalVar::from(right).identifier(), left.type_.scope());
                let str = if self.ctx.table.cls(left.type_).is_srt() {
                    // Remove access to SRT type (makes the resource global).
                    left.str + &as_whitespace(t.str_full()) + &rhs.str
                } else {
                    left.str + t.str_full() + &rhs.str
                };
                CodegenResult { str, ..rhs }
            }
            _ => self.err_result(t),
        })
    }

    fn subscript(&mut self, mut left: CodegenResult, t: Node<'a>) -> ParserResult {
        // Subscript operator.
        let sub = Subscript::from(t);
        if sub.is_valid() {
            let param = self.ctx.expr(sub.expr(), self.scope);

            let front = t.front().str_with_whitespace();
            let back = t.back().str_with_whitespace();
            let index = format!("{front}{}{back}", param.str);

            if left.array_dim > 0 {
                left.str += &index;
                left.array_dim -= 1;
                return Ok(left);
            }
            // Call subscript operator
            if let Some(operator_subscript) = self.ctx.table.cls(left.type_).operator_subscript {
                let return_type = self.ctx.table.fun(operator_subscript).return_type;
                return Ok(CodegenResult::new(left.str + &index, return_type));
            }
        }
        self.ctx.errors.error(t, Diag::InvalidSubscript, &[]);
        Ok(self.err_result(t))
    }

    fn function_call(&mut self, left: CodegenResult, t: Node<'a>) -> ParserResult {
        let name = &self.ctx.table.cls(left.type_).identifier;
        self.ctx.errors.error(t, Diag::OperatorCalledIsNotFunction, &[name]);
        Ok(self.err_result(t))
    }

    fn prefix(&mut self, t: Node<'a>, p: BindingPower) -> ParserResult {
        let op_type = t.front().type_();
        let rhs = PrattParser::expr(self, p)?;

        let type_ = unary_prefix_operator_return_type(op_type, self.ctx.table.cls(rhs.type_));

        if rhs.is_bitfield && matches!(op_type, TokenType::Increment | TokenType::Decrement) {
            self.ctx.errors.error(t, Diag::OperatorBitfieldInvalid, &[]);
        }
        Ok(CodegenResult::new(format!("{}{}", t.str_full(), rhs.str), self.ctx.table.to_class(type_)))
    }

    fn suffix(&mut self, left: CodegenResult, t: Node<'a>) -> ParserResult {
        let op_type = t.front().type_();

        let type_ = unary_suffix_operator_return_type(self.ctx.table.cls(left.type_), op_type);

        if left.is_bitfield && matches!(op_type, TokenType::Increment | TokenType::Decrement) {
            self.ctx.errors.error(t, Diag::OperatorBitfieldInvalid, &[]);
        }
        Ok(CodegenResult::new(left.str + t.str_full(), self.ctx.table.to_class(type_)))
    }

    fn comma(&mut self, left: CodegenResult, t: Node<'a>, p: BindingPower) -> ParserResult {
        let rhs = PrattParser::expr(self, p)?;
        Ok(CodegenResult::new(left.str + t.str_full() + &rhs.str, rhs.type_))
    }

    fn binary(&mut self, left: CodegenResult, t: Node<'a>, p: BindingPower) -> ParserResult {
        let op_type = t.front().type_();

        let rhs = PrattParser::expr(self, p)?;

        let table = &*self.ctx.table;
        let type_ = binary_operator_return_type(table.cls(left.type_), op_type, table.cls(rhs.type_));
        let type_ = table.to_class(type_);

        if left.is_bitfield {
            let sub_op = strip_assignment(op_type);
            if sub_op != TokenType::Invalid {
                // Bitfield need to be manually read and write.
                let str = format!("{0}={0}{1}{2}{3}", left.str, to_token_string(sub_op), trivia(t), rhs.str);
                return Ok(CodegenResult::new(str, type_));
            }
        }

        Ok(CodegenResult::new(left.str + t.str_full() + &rhs.str, type_))
    }

    fn ternary(
        &mut self,
        left: CodegenResult,
        t: Node<'a>,
        _p_first: BindingPower,
        p_second: BindingPower,
    ) -> ParserResult {
        let middle = self.consume();
        let tval = self.ctx.expr(middle.into(), self.scope);
        let colon = self.consume();
        let fval = PrattParser::expr(self, p_second)?;
        Ok(CodegenResult::new(left.str + t.str_full() + &tval.str + colon.str_full() + &fval.str, tval.type_))
    }

    fn peek(&self) -> TokenType {
        if self.node.is_valid() { self.node.front().type_() } else { TokenType::Invalid }
    }

    fn consume(&mut self) -> Node<'a> {
        let node = self.node;
        self.node = node.next();
        node
    }

    fn to_type(&self, t: Node<'a>) -> TokenType {
        match t.type_() {
            NodeType::Invalid => TokenType::Invalid,
            NodeType::IdQualified | NodeType::FuncCall => TokenType::Word,
            _ => t.front().type_(),
        }
    }

    fn error(&mut self, err: ErrorType, type_: TokenType) -> ParserResult {
        let errors = &self.ctx.errors;
        match err {
            ErrorType::ExpectedParenthesis => errors.error(self.node, Diag::ExpectedParenthesis, &[]),
            ErrorType::ExpectedColon => errors.error(self.node, Diag::ExpectedColon, &[]),
            ErrorType::InvalidOperator => {
                errors.error(self.node, Diag::OperatorTokenInvalid, &[&token::to_str(type_)]);
            }
            ErrorType::InvalidExpression => errors.error(self.node, Diag::InvalidExprTypeCodegen, &[]),
        }
        Ok(self.err_result(self.node))
    }
}

impl SourceProcessor {
    /// Lower namespaces by adding namespace prefix to all the contained structs and functions.
    ///
    /// Unlike the original it gives the text back instead of setting it on the parser: `symbols` holds views of the
    /// parser, so the caller drops it first and then does `parser.set_str(&str)?`.
    pub(crate) fn lower_bsl_to_il<'a>(
        &'a self,
        parser: &'a Parser<'_>,
        symbols: &mut SymbolTable<'a>,
    ) -> Result<String, ParserException> {
        let str = {
            let mut metadata = self.metadata_.borrow_mut();
            let root = symbols.root;
            let ctx = CodegenContext::new(parser, symbols, &mut metadata, &self.error_handler);
            ctx.process(root, parser.root())
        };

        if self.error_handler.has_error() {
            return Err(ParserException);
        }

        Ok(str)
    }
}
