// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/bsl/symbol_template.hh, symbol_template.cc (v5.3.1).

//! `SymbolTemplate`: the declaration of a function or class template and its instances.

use std::collections::HashMap;

use crate::ast::{self, Expr, FuncArg, FuncDecl, FuncParamList, TemplateArg, TemplateParamList};

use super::diagnostic::{AstNodeException, Diag, NodeResult, NodeResultPair};
use super::symbol_scope::ScopedSymbol;
use super::symbol_table::{ClsId, FunId, ScopeId, StringPair, SymbolTable};

/// Templated symbol additional storage.
/// Contains instances and reference to the declaration.
#[derive(Clone, Debug)]
pub struct SymbolTemplate<'a, T> {
    /// Definition.
    pub decl: ast::TemplateDecl<'a>,

    /// By their mangled arguments.
    pub instances: HashMap<String, T>,

    /// For argument dependent lookup. Maps a template argument to a function argument.
    pub temp_arg_index_in_fn_arg: Vec<usize>,
}

pub type SymbolClassTemplate<'a> = SymbolTemplate<'a, ClsId>;
pub type SymbolFunctionTemplate<'a> = SymbolTemplate<'a, FunId>;

/// `args_debug.substr(2)`: without the first ", ". Empty where the original would throw (no argument at all).
fn without_separator(args_debug: &str) -> &str {
    args_debug.get(2..).unwrap_or("")
}

impl<'a, T: ScopedSymbol> SymbolTemplate<'a, T> {
    pub fn new(temp: ast::TemplateDecl<'a>) -> Self {
        SymbolTemplate {
            decl: temp,
            instances: HashMap::new(),
            temp_arg_index_in_fn_arg: Self::map_arguments(temp).unwrap_or_default(),
        }
    }

    /// For each template argument the first function argument of that type; None if ADL is not possible.
    fn map_arguments(temp: ast::TemplateDecl<'a>) -> Option<Vec<usize>> {
        if temp.is_class() {
            return None;
        }
        let tmp_args = temp.arguments();
        let tmp_arg_count = tmp_args.child_count();
        if tmp_arg_count == 0 {
            return None;
        }

        let decl = FuncDecl::from(temp.decl());
        let indices: Vec<usize> = tmp_args
            .children_of_type::<TemplateArg>()
            .filter_map(|tmp_arg| {
                decl.arguments()
                    .children_of_type::<FuncArg>()
                    .position(|arg| tmp_arg.identifier().str() == arg.type_().identifier().str())
            })
            .collect();
        (indices.len() == tmp_arg_count as usize).then_some(indices)
    }

    pub fn is_adl_possible(&self) -> bool {
        !self.temp_arg_index_in_fn_arg.is_empty()
    }

    /// The instance for the template arguments `list` (the error symbol and an error if there is none), and its full
    /// name for messages: `name<A, B>`.
    pub fn lookup_inst(
        &self,
        list: TemplateParamList<'a>,
        scope: ScopeId,
        table: &SymbolTable<'a>,
    ) -> NodeResultPair<'a, T, String> {
        let NodeResult { value: args, mut err } = table.mangle_identifier(self.decl.arguments(), list, scope);
        let inst = self.instances.get(&args.str).copied();
        let full_id = format!("{}<{}>", self.id().str(), without_separator(&args.str_debug));

        if inst.is_none() && err.is_none() {
            err = Some(AstNodeException::new(list, Diag::TemplateMissingInstantiation, &[&full_id]));
        }
        let first = match inst {
            Some(inst) if err.is_none() => inst,
            _ => T::err_symbol(table),
        };
        NodeResultPair { first, second: full_id, err }
    }

    fn id(&self) -> ast::IdQualified<'a> {
        if self.decl.is_class() {
            return ast::ClassDecl::from(self.decl.decl()).identifier();
        }
        FuncDecl::from(self.decl.decl()).identifier()
    }
}

impl<'a> SymbolClassTemplate<'a> {
    pub fn lookup_adl(
        &self,
        symbols: &SymbolTable<'a>,
        list: FuncParamList<'a>,
        _scope: ScopeId,
    ) -> NodeResult<'a, ClsId> {
        NodeResult {
            value: symbols.err_cls,
            err: Some(AstNodeException::new(list, Diag::CompilerErrorADLOnTypesNotAllowed, &[])),
        }
    }
}

impl<'a> SymbolFunctionTemplate<'a> {
    /// The instance whose template arguments follow from the types of the call's parameters.
    pub fn lookup_adl(
        &self,
        symbols: &SymbolTable<'a>,
        list: FuncParamList<'a>,
        scope: ScopeId,
    ) -> NodeResult<'a, FunId> {
        if !self.is_adl_possible() {
            let err = AstNodeException::new(list.prev(), Diag::TemplateMissingExplicitArguments, &[]);
            return NodeResult { value: symbols.err_func, err: Some(err) };
        }
        let NodeResult { value: args, mut err } = symbols.mangle_identifier_adl(self, list, scope);
        let inst = self.instances.get(&args.str).copied();
        if inst.is_none() && err.is_none() {
            // The quote at the end is the original's.
            let full_id = format!("{}<{}>'", self.id().str(), without_separator(&args.str_debug));
            err = Some(AstNodeException::new(list, Diag::TemplateMissingInstantiation, &[&full_id]));
        }
        let value = match inst {
            Some(inst) if err.is_none() => inst,
            _ => symbols.err_func,
        };
        NodeResult { value, err }
    }
}

impl<'a> SymbolTable<'a> {
    /// `mangle_identifier(SymbolFunctionTemplate, FuncParamList, scope)`: from the types of a call's parameters.
    pub fn mangle_identifier_adl(
        &self,
        tmp: &SymbolFunctionTemplate<'a>,
        list: FuncParamList<'a>,
        scope: ScopeId,
    ) -> NodeResult<'a, StringPair> {
        let arg_cls: Vec<ClsId> = list
            .children_of_type::<Expr>()
            .map(|expr| self.expr_type_analysis(scope, expr.child_first(), false).value.type_)
            .collect();

        let mut result = StringPair::default();
        for i in &tmp.temp_arg_index_in_fn_arg {
            let identifier = match arg_cls.get(*i) {
                Some(cls) => self.cls(*cls).identifier.as_str(),
                None => SymbolTable::ERR_SYMBOL,
            };
            result.str += "T";
            result.str += identifier;
            result.str_debug += ", ";
            result.str_debug += identifier;
        }
        result.into()
    }
}
