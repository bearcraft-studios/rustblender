// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/bsl/type_checker.hh and type_checker.cc (v5.3.1).

//! What the analysis of an expression answers: its type and, for a constant expression, its value.

use std::convert::Infallible;
use std::ops::{BitAnd, BitOr};

use super::constexpr::{
    self, ConstexprValue, any_greater_than_equal, any_less_than, constexpr_to_string, contains_zero,
};
use super::diagnostic::{AstNodeException, Diag, NodeResult};
use super::operator::{
    binary_operator_return_type, unary_prefix_operator_return_type, unary_suffix_operator_return_type,
};
use super::symbol_class::builtin::ClassId;
use super::symbol_function::MatchRank;
use super::symbol_table::{ClsId, ScopeId, SymbolTable};
use super::symbol_variable::SymbolVariable;
use crate::ast::{self, NodeType};
use crate::lexit::TokenType;
use crate::pratt_parser::{BindingPower, ErrorType, PrattParser};
use crate::token::to_str;
use crate::utils;

/// `ExprFlag`: a set of bits.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ExprFlag(u8);

impl ExprFlag {
    pub const IS_NONE: ExprFlag = ExprFlag(0);
    pub const IS_CONSTANT: ExprFlag = ExprFlag(1);
    pub const IS_CONSTEXPR: ExprFlag = ExprFlag(2);

    pub fn contains(self, flag: ExprFlag) -> bool {
        self.0 & flag.0 != 0
    }
}

impl BitOr for ExprFlag {
    type Output = ExprFlag;
    fn bitor(self, other: ExprFlag) -> ExprFlag {
        ExprFlag(self.0 | other.0)
    }
}

/// The flags both have.
impl BitAnd for ExprFlag {
    type Output = ExprFlag;
    fn bitand(self, other: ExprFlag) -> ExprFlag {
        ExprFlag(self.0 & other.0)
    }
}

#[derive(Clone, Debug)]
pub struct ExpressionResult {
    pub type_: ClsId,
    /// Value if constexpr.
    pub value: ConstexprValue,
    /// Array dimension of the current temporary.
    pub array_dim: u8,

    pub flags: ExprFlag,
    pub is_temporary: bool,
}

impl ExpressionResult {
    /// `ExpressionResult(SymbolClass *, ExprFlag)`: a temporary without a known value.
    pub fn new(cls: ClsId, flags: ExprFlag) -> Self {
        ExpressionResult { type_: cls, value: ConstexprValue::from(0), array_dim: 0, flags, is_temporary: true }
    }

    /// `ExpressionResult(SymbolClass *, ConstexprValue, bool is_temporary = true)`.
    pub fn with_value(cls: ClsId, value: ConstexprValue, is_temporary: bool) -> Self {
        ExpressionResult {
            type_: cls,
            value,
            array_dim: 0,
            flags: ExprFlag::IS_CONSTEXPR | ExprFlag::IS_CONSTANT,
            is_temporary,
        }
    }

    pub fn is_constexpr(&self) -> bool {
        self.flags.contains(ExprFlag::IS_CONSTEXPR)
    }

    pub fn is_constant(&self) -> bool {
        self.flags.contains(ExprFlag::IS_CONSTANT)
    }
}

/// `ExpressionResult(SymbolVariable *)`.
impl From<&SymbolVariable<'_>> for ExpressionResult {
    fn from(var: &SymbolVariable<'_>) -> Self {
        let constexpr = if var.is_constexpr { ExprFlag::IS_CONSTEXPR } else { ExprFlag::IS_NONE };
        let constant = if var.is_const { ExprFlag::IS_CONSTANT } else { ExprFlag::IS_NONE };
        ExpressionResult {
            type_: var.type_,
            value: var.value.clone(),
            array_dim: var.array_dimensions as u8,
            flags: constexpr | constant,
            is_temporary: false,
        }
    }
}

/// `ExpressionResult(SymbolClass *)`.
impl From<ClsId> for ExpressionResult {
    fn from(cls: ClsId) -> Self {
        ExpressionResult::new(cls, ExprFlag::IS_NONE)
    }
}

/// Type resolution parser.
/// Will evaluate each operand type and return the type of the expression result.
///
/// An error doesn't stop it: the first one is kept and the evaluation goes on with the error class.
struct ExpressionTypeParser<'t, 'a> {
    err: Option<AstNodeException<'a>>,
    table: &'t SymbolTable<'a>,
    scope: ScopeId,
    node: ast::Node<'a>,

    /// The expression is supposed to be bound to a reference variable.
    is_reference: bool,
}

type Evaluated = Result<ExpressionResult, Infallible>;

/// `std::stof`: the decimal number at the start of `text`, what follows it is ignored. `None` if there is none, if it
/// is too large, or if it is so small that nothing is left of it.
// NOT PORTED: stof's hexadecimal floats (`0x1.8p3`), which GLSL doesn't have either.
fn float_prefix(text: &str) -> Option<f32> {
    if text.starts_with("0x") || text.starts_with("0X") {
        return None;
    }
    let digits_from = |start: usize| text.bytes().skip(start).take_while(u8::is_ascii_digit).count();

    let mut end = digits_from(0);
    if text.as_bytes().get(end) == Some(&b'.') {
        end += 1 + digits_from(end + 1);
    }
    let mantissa_end = end;
    if matches!(text.as_bytes().get(end), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(text.as_bytes().get(end + 1), Some(b'+' | b'-')));
        let digits = digits_from(end + 1 + sign);
        if digits > 0 {
            end += 1 + sign + digits;
        }
    }
    let value: f32 = text.get(..end)?.parse().ok()?;
    let is_zero = !text.get(..mantissa_end)?.bytes().any(|c| matches!(c, b'1'..=b'9'));
    (value.is_finite() && (value != 0.0 || is_zero)).then_some(value)
}

impl<'t, 'a> ExpressionTypeParser<'t, 'a> {
    fn new(table: &'t SymbolTable<'a>, scope: ScopeId, expr_first_child: ast::Node<'a>, is_reference: bool) -> Self {
        ExpressionTypeParser { err: None, table, scope, node: expr_first_child, is_reference }
    }

    fn eval(mut self) -> NodeResult<'a, ExpressionResult> {
        let Ok(value) = self.expr(BindingPower(0));

        if self.peek() != TokenType::Invalid && self.err.is_none() {
            let t = self.consume();
            self.report(t, Diag::ParserTrailingInput, &[]);
        }
        NodeResult { value, err: self.err }
    }

    /// Helper to allow evaluating nested AST node inside the expression.
    fn sub_expression(&mut self, node: ast::Node<'a>, expression: ast::Expr<'a>, p: BindingPower) -> ExpressionResult {
        // Enter sub-expression.
        self.node = expression.child_first();
        // Parse the whole parenthesis expression.
        let Ok(v) = self.expr(p);
        // Exit sub-expression.
        self.node = node.next();
        v
    }

    /// `error(node, diag, ...)`.
    fn report(&mut self, node: impl Into<ast::Node<'a>>, diag: Diag, params: &[&str]) {
        // Only log the first error.
        if self.err.is_none() {
            self.err = Some(AstNodeException::new(node, diag, params));
        }
    }

    /// `return table->err_cls`.
    fn err_result(&self) -> ExpressionResult {
        self.table.err_cls.into()
    }

    /// `return {table->err_cls, ConstexprError(0), false}`.
    fn err_constant(&self) -> ExpressionResult {
        ExpressionResult::with_value(self.table.err_cls, ConstexprValue::from(0_i32), false)
    }

    fn function(&mut self, call: ast::FuncCall<'a>) -> ExpressionResult {
        let table = self.table;
        let scope = self.scope;

        // Legacy BSL.
        match call.identifier().str() {
            "resource_table_get" => {
                let ast::Splat1 { arg1: param } = call.parameters().splat_1();
                let var = ast::LocalVar::from(param.child_first());
                if var.is_valid() {
                    return scope.lookup_class(table, var.identifier(), None).unwrap_into(&mut self.err).into();
                }
                self.report(call.parameters(), Diag::ExpectedOneTypename, &[]);
                return self.err_constant();
            }
            "interface_get" | "sampler_get" | "buffer_get" => {
                let ast::Splat2 { arg1, arg2 } = call.parameters().splat_2();
                let var = ast::LocalVar::from(arg1.child_first());
                let mem = ast::LocalVar::from(arg2.child_first());
                if var.is_valid() && mem.is_valid() {
                    let cls = scope.lookup_class(table, var.identifier(), None).unwrap_into(&mut self.err);
                    let v = table.var(cls.scope().lookup_variable(table, mem.identifier()));
                    if v.is_error {
                        self.report(mem, Diag::UnknownVariable, &[mem.str()]);
                    }
                    return v.into();
                }
                self.report(call.parameters(), Diag::ExpectedOneTypename, &[]);
                return self.err_constant();
            }
            _ => {}
        }

        if self.is_reference {
            self.report(call, Diag::FunctionCallNotAllowedInReferenceDefinition, &[]);
        }
        let fun = scope
            .lookup_function_overload(table, call.identifier(), call.parameters(), scope, None)
            .unwrap_into(&mut self.err);
        let fun = table.fun(fun);
        if fun.is_constexpr && !fun.is_error {
            // Implement builtin type casts.
            let ast::Splat4 { arg1, arg2, arg3, arg4 } = call.parameters().splat_4();
            let param_count = usize::try_from(call.parameters().child_count()).unwrap_or(0);
            // Not a constexpr with any other number of parameters.
            if (1..=4).contains(&param_count) {
                let args: Vec<ExpressionResult> = [arg1, arg2, arg3, arg4]
                    .into_iter()
                    .take(param_count)
                    .map(|param| self.sub_expression(*call, param, BindingPower(0)))
                    .collect();
                if args.iter().all(|arg| arg.is_constexpr() && arg.array_dim == 0)
                    && let Some(result) = self.constexpr_call(&fun.identifier, &args)
                {
                    return result;
                }
            }
        }
        fun.return_type.into()
    }

    /// The class and the type of the constants a builtin type cast makes.
    fn cast_target(&self, id: &str) -> Option<(ClsId, constexpr::Type)> {
        use constexpr::Type;
        let table = self.table;
        Some(match id {
            "float4" => (table.float4_cls, Type::FLOAT4),
            "int4" => (table.int4_cls, Type::INT4),
            "uint4" => (table.uint4_cls, Type::UINT4),
            "bool4" => (table.bool4_cls, Type::BOOL4),
            "float3" => (table.float3_cls, Type::FLOAT3),
            "int3" => (table.int3_cls, Type::INT3),
            "uint3" => (table.uint3_cls, Type::UINT3),
            "bool3" => (table.bool3_cls, Type::BOOL3),
            "float2" => (table.float2_cls, Type::FLOAT2),
            "int2" => (table.int2_cls, Type::INT2),
            "uint2" => (table.uint2_cls, Type::UINT2),
            "bool2" => (table.bool2_cls, Type::BOOL2),
            "float" => (table.float_cls, Type::FLOAT1),
            "int" => (table.int_cls, Type::INT1),
            "uint" => (table.uint_cls, Type::UINT1),
            "bool" => (table.bool_cls, Type::BOOL1),
            _ => return None,
        })
    }

    /// The value of a call of the constexpr function `id` with constant arguments. `None` if it isn't one of those
    /// that are evaluated: then only the type of the call is known.
    fn constexpr_call(&self, id: &str, args: &[ExpressionResult]) -> Option<ExpressionResult> {
        let table = self.table;
        let constant = |cls: ClsId, value: ConstexprValue| Some(ExpressionResult::with_value(cls, value, true));

        if let [res] = args {
            // The number of components of the types that can be cast.
            let comp_len = [
                (1, [table.float_cls, table.int_cls, table.bool_cls, table.uint_cls]),
                (2, [table.float2_cls, table.int2_cls, table.bool2_cls, table.uint2_cls]),
                (3, [table.float3_cls, table.int3_cls, table.bool3_cls, table.uint3_cls]),
                (4, [table.float4_cls, table.int4_cls, table.bool4_cls, table.uint4_cls]),
            ]
            .into_iter()
            .find_map(|(len, types)| types.contains(&res.type_).then_some(len))?;

            // A scalar can be cast to all of them, a vector to those of the same length.
            if let Some((cls, type_)) = self.cast_target(id) {
                if comp_len != 1 && type_.comp_len() != comp_len {
                    return None;
                }
                return constant(cls, ConstexprValue::convert(type_, &res.value));
            }
            if comp_len != 1 {
                return None;
            }
            return match id {
                "floatBitsToUint" => {
                    constant(table.uint_cls, ConstexprValue::from(res.value.comp_cast::<f32>(0).to_bits()))
                }
                "floatBitsToInt" => {
                    constant(table.int_cls, ConstexprValue::from(res.value.comp_cast::<f32>(0).to_bits() as i32))
                }
                "uintBitsToFloat" => {
                    constant(table.float_cls, ConstexprValue::from(f32::from_bits(res.value.comp_cast::<u32>(0))))
                }
                "intBitsToFloat" => constant(
                    table.float_cls,
                    ConstexprValue::from(f32::from_bits(res.value.comp_cast::<i32>(0) as u32)),
                ),
                _ => None,
            };
        }

        if let Some((cls, type_)) = self.cast_target(id)
            && type_.comp_len() == args.len()
        {
            let comps: Vec<&ConstexprValue> = args.iter().map(|arg| &arg.value).collect();
            return constant(cls, ConstexprValue::compose(type_, &comps));
        }

        if let [res1, res2] = args {
            let comp_len = table.cls(res1.type_).comp_len;
            if comp_len > 1 && comp_len == table.cls(res2.type_).comp_len {
                let (lhs, rhs) = (&res1.value, &res2.value);
                let value = match id {
                    "lessThan" => lhs.op_less(rhs),
                    "lessThanEqual" => lhs.op_less_equal(rhs),
                    "greaterThan" => lhs.op_greater(rhs),
                    "greaterThanEqual" => lhs.op_greater_equal(rhs),
                    "equal" => lhs.op_equal(rhs),
                    "notEqual" => lhs.op_not_equal(rhs),
                    _ => return None,
                };
                let cls = table.make_type(table.bool_cls, i32::from(comp_len)).unwrap_or(table.err_cls);
                return constant(cls, value);
            }
        }
        None
    }

    fn subscript_parameter(&mut self, sub: ast::Subscript<'a>) -> ExpressionResult {
        let arg = self.sub_expression(*sub, sub.expr(), BindingPower(0));

        // In the original both callers do this right after the evaluation.
        let table = self.table;
        if table.get_conversion_rank(arg.type_, table.int_cls, false) < MatchRank::Promotion
            && table.get_conversion_rank(arg.type_, table.uint_cls, false) < MatchRank::Promotion
        {
            self.report(sub, Diag::SubscriptNotInt, &[]);
        }
        arg
    }

    /// What `lhs op rhs` is for two constants. `None` for an assignment.
    fn binary_constant(
        &mut self,
        t: ast::Node<'a>,
        op_type: TokenType,
        lhs: &ConstexprValue,
        rhs: &ConstexprValue,
    ) -> Option<ConstexprValue> {
        Some(match op_type {
            TokenType::Multiply => lhs * rhs,
            TokenType::Divide => {
                if contains_zero(rhs) {
                    self.report(t, Diag::ConstexprDivisionByZero, &[]);
                    lhs * rhs
                } else {
                    lhs / rhs
                }
            }
            TokenType::Modulo => {
                if contains_zero(rhs) {
                    self.report(t, Diag::ConstexprDivisionByZero, &[&constexpr_to_string(rhs)]);
                    ConstexprValue::from(0_i32)
                } else {
                    lhs % rhs
                }
            }
            TokenType::LShift | TokenType::RShift => {
                if any_less_than(rhs, 0) {
                    self.report(t, Diag::ConstexprShiftNegative, &[&constexpr_to_string(rhs)]);
                    ConstexprValue::from(0_i32)
                } else if any_greater_than_equal(rhs, 32) {
                    self.report(t, Diag::ConstexprShiftTooLarge, &[&constexpr_to_string(rhs)]);
                    ConstexprValue::from(0_i32)
                } else if op_type == TokenType::LShift {
                    lhs << rhs
                } else {
                    lhs >> rhs
                }
            }
            TokenType::Plus => lhs + rhs,
            TokenType::Minus => lhs - rhs,
            TokenType::LThan => lhs.op_less(rhs),
            TokenType::LEqual => lhs.op_less_equal(rhs),
            TokenType::GThan => lhs.op_greater(rhs),
            TokenType::GEqual => lhs.op_greater_equal(rhs),
            TokenType::Equal => lhs.op_equal(rhs),
            TokenType::NotEqual => lhs.op_not_equal(rhs),
            TokenType::And => lhs & rhs,
            TokenType::Xor => lhs ^ rhs,
            TokenType::Or => lhs | rhs,
            TokenType::LogicalAnd => lhs.op_logical_and(rhs),
            TokenType::LogicalOr => lhs.op_logical_or(rhs),
            _ => return None,
        })
    }
}

impl<'a> PrattParser for ExpressionTypeParser<'_, 'a> {
    type Output = ExpressionResult;
    type Node = ast::Node<'a>;
    type Error = Infallible;

    fn identifier(&mut self, t: ast::Node<'a>) -> Evaluated {
        let table = self.table;
        Ok(match t.type_() {
            NodeType::Constructor => {
                let ctor = ast::Constructor::from(t);
                self.scope.lookup_class(table, ctor.identifier(), None).unwrap_into(&mut self.err).into()
            }
            NodeType::FuncCall => self.function(ast::FuncCall::from(t)),
            NodeType::LocalVar => {
                // Never null, so the original's "unknown member" error after it is never shown.
                let var = ast::LocalVar::from(t);
                table.var(self.scope.lookup_variable(table, var.identifier())).into()
            }
            _ => {
                self.report(t, Diag::InvalidExprTypeChecker, &[]);
                self.err_result()
            }
        })
    }

    fn number_literal(&mut self, t: ast::Node<'a>) -> Evaluated {
        let table = self.table;
        let str_val = t.str();
        let type_ = table.get_literal_type(str_val);

        let value = if type_ == table.float_cls {
            float_prefix(str_val).map(ConstexprValue::from)
        } else if type_ == table.int_cls {
            utils::integer_prefix(str_val).and_then(|v| i32::try_from(v).ok()).map(ConstexprValue::from)
        } else if type_ == table.uint_cls {
            utils::integer_prefix(str_val).map(|v| ConstexprValue::from(v as u32))
        } else if type_ == table.bool_cls {
            Some(ConstexprValue::from(str_val == "true"))
        } else {
            None
        };
        let Some(value) = value else {
            self.report(t, Diag::InvalidNumberLiteral, &[]);
            return Ok(self.err_result());
        };
        Ok(ExpressionResult::with_value(type_, value, /* is_temporary */ false))
    }

    fn string_literal(&mut self, _t: ast::Node<'a>) -> Evaluated {
        Ok(self.table.str_cls.into())
    }

    fn parenthesis(&mut self, t: ast::Node<'a>, p: BindingPower) -> Evaluated {
        Ok(self.sub_expression(t, ast::ExprSub::from(t).expr(), p))
    }

    fn member(&mut self, left: ExpressionResult, t: ast::Node<'a>) -> Evaluated {
        let table = self.table;
        let l = left.type_.scope();
        let right = self.consume();
        Ok(match right.type_() {
            NodeType::FuncCall => {
                let call = ast::FuncCall::from(right);
                // The exception is for legacy BSL.
                if self.is_reference
                    && !matches!(
                        call.identifier().str(),
                        "resource_table_get" | "interface_get" | "sampler_get" | "buffer_get"
                    )
                {
                    self.report(t, Diag::FunctionCallNotAllowedInReferenceDefinition, &[]);
                }
                let fun = l
                    .lookup_function_overload(table, call.identifier(), call.parameters(), self.scope, None)
                    .unwrap_into(&mut self.err);
                table.fun(fun).return_type.into()
            }
            NodeType::LocalVar => {
                // Never null, as in `identifier`.
                let var = ast::LocalVar::from(right);
                table.var(l.lookup_variable(table, var.identifier())).into()
            }
            _ => {
                self.report(t, Diag::InvalidExprTypeChecker, &[]);
                self.node = ast::Node::default();
                self.err_result()
            }
        })
    }

    fn function_call(&mut self, left: ExpressionResult, t: ast::Node<'a>) -> Evaluated {
        if self.is_reference {
            self.report(t, Diag::FunctionCallNotAllowedInReferenceDefinition, &[]);
        }
        let table = self.table;
        self.report(t, Diag::OperatorCalledIsNotFunction, &[&table.cls(left.type_).identifier]);
        Ok(self.err_result())
    }

    fn subscript(&mut self, mut left: ExpressionResult, t: ast::Node<'a>) -> Evaluated {
        // Subscript operator.
        let sub = ast::Subscript::from(t);
        if sub.is_valid() {
            if left.array_dim > 0 {
                let arg = self.subscript_parameter(sub);
                if self.is_reference && !arg.is_constant() {
                    self.report(t, Diag::ReferenceCannotBindNonConstSubscript, &[]);
                }

                left.array_dim -= 1;
                return Ok(left);
            }
            // Call subscript operator.
            if let Some(operator_subscript) = self.table.cls(left.type_).operator_subscript {
                self.subscript_parameter(sub);
                return Ok(self.table.fun(operator_subscript).return_type.into());
            }
        }
        self.report(t, Diag::InvalidSubscript, &[]);
        Ok(self.err_result())
    }

    fn prefix(&mut self, t: ast::Node<'a>, p: BindingPower) -> Evaluated {
        let mut right = self.expr(p)?;
        let table = self.table;

        if right.array_dim > 0 {
            self.report(self.node, Diag::ArrayTypeOperand, &[]);
            return Ok(self.err_result());
        }

        let op_type = t.front().type_();

        let right_cls = table.cls(right.type_);
        let type_id = unary_prefix_operator_return_type(op_type, right_cls);
        if type_id == ClassId::INVALID {
            self.report(t, Diag::InvalidUnaryArgumentType, &[&to_str(op_type), &right_cls.identifier]);
            return Ok(self.err_result());
        }

        let type_ = table.to_class(type_id);

        if self.is_reference && matches!(op_type, TokenType::Increment | TokenType::Decrement) {
            self.report(t, Diag::ReferenceCannotBindSideEffect, &[]);
            return Ok(self.err_result());
        }

        if right.is_constexpr() {
            let value = match op_type {
                // Note that side effects are not propagated.
                TokenType::Increment => {
                    right.value.pre_increment();
                    right.value
                }
                TokenType::Decrement => {
                    right.value.pre_decrement();
                    right.value
                }
                TokenType::Plus => right.value,
                TokenType::Minus => -&right.value,
                TokenType::Not => {
                    // Note that '!' token is of MultiTok class and can contain many unary '!'.
                    let not = right.value.op_logical_not();
                    if t.str().len() & 1 != 0 { not } else { not.op_logical_not() }
                }
                TokenType::BitwiseNot => right.value.op_bitwise_not(),
                _ => {
                    debug_assert!(false, "no prefix operator: {op_type:?}");
                    return Ok(self.err_result());
                }
            };
            return Ok(ExpressionResult::with_value(type_, value, true));
        }
        Ok(ExpressionResult::new(type_, right.flags))
    }

    fn suffix(&mut self, mut left: ExpressionResult, t: ast::Node<'a>) -> Evaluated {
        let table = self.table;
        if left.array_dim > 0 {
            self.report(self.node, Diag::ArrayTypeOperand, &[]);
            return Ok(self.err_result());
        }

        let op_type = t.front().type_();

        let left_cls = table.cls(left.type_);
        let type_id = unary_suffix_operator_return_type(left_cls, op_type);
        if type_id == ClassId::INVALID {
            self.report(t, Diag::InvalidUnaryArgumentType, &[&to_str(op_type), &left_cls.identifier]);
            return Ok(self.err_result());
        }

        let type_ = table.to_class(type_id);

        if self.is_reference && matches!(op_type, TokenType::Increment | TokenType::Decrement) {
            self.report(t, Diag::ReferenceCannotBindSideEffect, &[]);
            return Ok(self.err_result());
        }

        if left.is_constexpr() {
            let value = match op_type {
                // Note that side effects are not propagated.
                TokenType::Increment => left.value.post_increment(),
                TokenType::Decrement => left.value.post_decrement(),
                _ => {
                    debug_assert!(false, "no suffix operator: {op_type:?}");
                    return Ok(self.err_result());
                }
            };
            return Ok(ExpressionResult::with_value(type_, value, true));
        }
        Ok(ExpressionResult::new(type_, left.flags))
    }

    fn comma(&mut self, _lhs: ExpressionResult, _t: ast::Node<'a>, p: BindingPower) -> Evaluated {
        self.expr(p)
    }

    fn binary(&mut self, lhs: ExpressionResult, t: ast::Node<'a>, p: BindingPower) -> Evaluated {
        let rhs = self.expr(p)?;
        let table = self.table;

        if lhs.array_dim > 0 || rhs.array_dim > 0 {
            self.report(self.node, Diag::ArrayTypeOperand, &[]);
            return Ok(self.err_result());
        }

        let op_type = t.front().type_();

        let (lhs_cls, rhs_cls) = (table.cls(lhs.type_), table.cls(rhs.type_));
        let type_id = binary_operator_return_type(lhs_cls, op_type, rhs_cls);
        if type_id == ClassId::INVALID {
            self.report(t, Diag::InvalidBinaryOperands, &[&lhs_cls.identifier, &to_str(op_type), &rhs_cls.identifier]);
            return Ok(self.err_result());
        }

        let type_ = table.to_class(type_id);
        let flags = lhs.flags & rhs.flags;

        if flags.contains(ExprFlag::IS_CONSTEXPR) {
            let Some(value) = self.binary_constant(t, op_type, &lhs.value, &rhs.value) else {
                debug_assert!(false, "not an operator between constants: {op_type:?}");
                return Ok(self.err_result());
            };
            return Ok(ExpressionResult::with_value(type_, value, true));
        }
        Ok(ExpressionResult::new(type_, flags))
    }

    fn ternary(
        &mut self,
        left: ExpressionResult,
        t: ast::Node<'a>,
        p_first: BindingPower,
        p_second: BindingPower,
    ) -> Evaluated {
        let table = self.table;
        let tval = self.sub_expression(self.node, ast::Expr::from(self.node), p_first);
        if self.consume().front().type_() != TokenType::Colon {
            return self.error(ErrorType::ExpectedColon, TokenType::Colon);
        }
        let fval = self.expr(p_second)?;

        if left.type_ != table.bool_cls && left.type_ != table.bool32_t_cls {
            self.report(t, Diag::TypeNotConvertibleToBool, &[&table.cls(left.type_).original]);
            return Ok(self.err_result());
        }
        if tval.type_ != fval.type_ {
            self.report(
                t,
                Diag::OperatorInvalidTernary,
                &[&table.cls(tval.type_).original, &table.cls(fval.type_).original],
            );
            return Ok(self.err_result());
        }

        if left.is_constexpr() {
            let value = if left.value.comp_as::<i32>(0) != 0 { tval.value } else { fval.value };
            return Ok(ExpressionResult::with_value(tval.type_, value, true));
        }
        // Operand types match. We can return either.
        Ok(ExpressionResult::new(tval.type_, tval.flags & fval.flags))
    }

    fn error(&mut self, err: ErrorType, type_: TokenType) -> Evaluated {
        let node = self.node;
        match err {
            ErrorType::ExpectedParenthesis => self.report(node, Diag::ExpectedParenthesis, &[]),
            ErrorType::ExpectedColon => self.report(node, Diag::ExpectedColon, &[]),
            ErrorType::InvalidOperator => self.report(node, Diag::OperatorTokenInvalid, &[&to_str(type_)]),
            ErrorType::InvalidExpression => self.report(node, Diag::InvalidExprTypeChecker, &[]),
        }
        Ok(self.err_result())
    }

    fn peek(&self) -> TokenType {
        if self.node.is_valid() { self.node.front().type_() } else { TokenType::Invalid }
    }

    fn consume(&mut self) -> ast::Node<'a> {
        let n = self.node;
        self.node = self.node.next();
        n
    }

    fn to_type(&self, t: ast::Node<'a>) -> TokenType {
        match t.type_() {
            NodeType::Invalid => TokenType::Invalid,
            NodeType::IdQualified | NodeType::FuncCall => TokenType::Word,
            _ => t.front().type_(),
        }
    }
}

impl<'a> SymbolTable<'a> {
    /// `SymbolTable::expr_type_analysis`. `is_reference` is false by default.
    pub fn expr_type_analysis(
        &self,
        scope: ScopeId,
        start_node: ast::Node<'a>,
        is_reference: bool,
    ) -> NodeResult<'a, ExpressionResult> {
        debug_assert!(start_node.is_valid());
        // Caller must not pass the Expr node but it's first child.
        debug_assert!(start_node.type_() != NodeType::Expr);
        ExpressionTypeParser::new(self, scope, start_node, is_reference).eval()
    }
}
