// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/bsl/type_checker.hh (v5.3.1).

//! What the analysis of an expression answers: its type and, for a constant expression, its value.

use std::ops::BitOr;

use super::constexpr::ConstexprValue;
use super::diagnostic::NodeResult;
use super::symbol_table::{ClsId, ScopeId, SymbolTable};
use super::symbol_variable::SymbolVariable;
use crate::ast;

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

impl<'a> SymbolTable<'a> {
    /// `SymbolTable::expr_type_analysis`. `is_reference` is false by default.
    // NOT PORTED: type_checker.cc. `SymbolTable::parse` reports it before anything gets here (`NOT_PORTED` in
    // symbol_table.rs): take it out of that list with this body.
    pub fn expr_type_analysis(
        &self,
        _scope: ScopeId,
        _start_node: ast::Node<'a>,
        _is_reference: bool,
    ) -> NodeResult<'a, ExpressionResult> {
        ExpressionResult::from(self.err_cls).into()
    }
}
