// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/bsl/symbol_variable.hh, symbol_variable.cc (v5.3.1).

//! `Symbol`, the base of all named code entities, and `SymbolVariable`.
//!
//! The symbols live in the arenas of the `SymbolTable` and refer to each other by id: see `symbol_table`.

use crate::ast;
use crate::lexit::TokenType;
use crate::token::Token;
use crate::utils::pad;

use super::constexpr::ConstexprValue;
use super::resource::ResourceType;
use super::source_location::SourceLocation;
use super::symbol_table::{ClsId, ScopeId, SymbolTable, VarId};

pub use super::constexpr::constexpr_to_string;

/// Base struct for all named code entities.
#[derive(Clone, Debug)]
pub struct Symbol<'a> {
    /// Mangled identifier (eg. for 'i' in 'struct A { static int i; }' it would be 'A_i').
    pub identifier: String,
    /// Unresolved identifier.
    pub original: String,
    pub loc: SourceLocation<'a>,
    /// None for the root scope only.
    pub parent: Option<ScopeId>,
}

impl<'a> Symbol<'a> {
    pub fn new(identifier: &str, original: &str, loc: Token<'a>, parent: Option<ScopeId>) -> Self {
        Symbol {
            identifier: identifier.to_string(),
            original: original.to_string(),
            loc: SourceLocation::new(loc),
            parent,
        }
    }
}

/// Represent variable declarations, parameters, or enum values.
#[derive(Clone, Debug)]
pub struct SymbolVariable<'a> {
    pub symbol: Symbol<'a>,

    pub type_: ClsId,

    /// Valid if the variable is a local reference.
    /// The variable will be substituted to this statement.
    pub reference_value: ast::Expr<'a>,
    /// Valid if the variable has runtime array capacity.
    pub capacity_value: ast::Expr<'a>,
    /// Condition set when declaring a resource using the condition attribute.
    pub condition: ast::Expr<'a>,

    /// Value if constexpr.
    pub value: ConstexprValue,

    pub res_type: ResourceType,

    pub array_dimensions: i8,
    /// Number of array elements in the declaration.
    /// 0 if not array.
    /// -1 if not known at compile time.
    pub array_elements: i32,
    /// In bytes. From scope start, taking alignment into account.
    pub offset: i32,
    /// In bits. From start and length in a bitfield. 0 otherwise.
    pub bit_offset: i32,
    pub bit_length: i32,

    pub is_bitfield: bool,
    pub is_static: bool,
    pub is_error: bool,
    pub is_constexpr: bool,
    pub is_macro: bool,
    pub is_const: bool,
    pub is_compilation_const: bool,
}

impl<'a> std::ops::Deref for SymbolVariable<'a> {
    type Target = Symbol<'a>;
    fn deref(&self) -> &Symbol<'a> {
        &self.symbol
    }
}

impl<'a> std::ops::DerefMut for SymbolVariable<'a> {
    fn deref_mut(&mut self) -> &mut Symbol<'a> {
        &mut self.symbol
    }
}

impl<'a> SymbolVariable<'a> {
    fn from_symbol(symbol: Symbol<'a>, type_: ClsId) -> Self {
        SymbolVariable {
            symbol,
            type_,
            reference_value: ast::Expr::default(),
            capacity_value: ast::Expr::default(),
            condition: ast::Expr::default(),
            value: ConstexprValue::from(0_i32),
            res_type: ResourceType::NONE,
            array_dimensions: 0,
            array_elements: 0,
            offset: 0,
            bit_offset: 0,
            bit_length: 0,
            is_bitfield: false,
            is_static: false,
            is_error: false,
            is_constexpr: false,
            is_macro: false,
            is_const: false,
            is_compilation_const: false,
        }
    }

    /// `SymbolVariable(parent, type, Declarator, table)`.
    pub fn from_declarator(parent: ScopeId, type_: ClsId, decl: ast::Declarator<'a>, table: &SymbolTable<'a>) -> Self {
        let id = decl.identifier().str();
        let mut var = Self::from_symbol(Symbol::new(id, id, decl.front(), Some(parent)), type_);
        var.array_dimensions = decl.array().dimensions() as i8;
        var.is_bitfield = decl.bitfield().is_valid();
        var.is_static = decl.type_().is_static();
        var.is_compilation_const = ast::AttrList::from(decl.type_().prev()).contains_attr("compilation_constant");

        let constant = decl.type_().constant();
        if constant.is_valid() {
            var.is_constexpr = constant.front() == TokenType::Constexpr;
            var.is_const = true;
        }
        let array = decl.array();
        if array.is_valid() {
            let mut sub = array.sub();
            var.array_elements = 1;
            for _ in 0..var.array_dimensions {
                let node = sub.expr().child_first();
                if !node.is_valid() {
                    var.array_elements = -1;
                    break;
                }
                let result = table.expr_type_analysis(parent, node, false).value;
                if !result.is_constexpr() {
                    var.array_elements = -1;
                    break;
                }
                var.array_elements = var.array_elements.wrapping_mul(result.value.comp_as::<i32>(0));
                sub = ast::Subscript::from(sub.next());
            }
        }
        var
    }

    /// `SymbolVariable(parent, type, EnumValue)`.
    pub fn from_enum_value(parent: ScopeId, type_: ClsId, decl: ast::EnumValue<'a>) -> Self {
        let id = decl.identifier().str();
        let mut var = Self::from_symbol(Symbol::new(id, id, decl.front(), Some(parent)), type_);
        var.is_static = true;
        var
    }

    /// `SymbolVariable(parent, type, Token, str)`.
    pub fn new(parent: ScopeId, type_: ClsId, id: Token<'a>, str: &str) -> Self {
        Self::from_symbol(Symbol::new(str, str, id, Some(parent)), type_)
    }

    /// None if in global space.
    pub fn parent_class(&self) -> Option<ClsId> {
        self.parent.and_then(ScopeId::as_class)
    }

    pub fn value_str(&self) -> String {
        debug_assert!(self.is_constexpr);
        constexpr_to_string(&self.value)
    }
}

impl VarId {
    /// `SymbolVariable::set_offset`. `offset` moves on to the end of the variable (not in a union).
    pub fn set_offset(self, table: &mut SymbolTable<'_>, is_union: bool, offset: &mut i32) {
        if is_union {
            table.var_mut(self).offset = 0;
            return;
        }
        let (size, align) = {
            let type_ = table.cls(table.var(self).type_);
            (type_.size, type_.align)
        };
        let var = table.var_mut(self);
        var.offset = pad(*offset, align);
        *offset = var.offset;
        let elements = if var.array_dimensions == 0 { 1 } else { var.array_elements };
        if elements != -1 {
            *offset = offset.wrapping_add(size.wrapping_mul(elements));
        } else {
            // The original's note: maybe assert here. There is no reason to allow non-static array size.
            *offset = offset.wrapping_add(size);
        }
    }
}
