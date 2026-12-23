// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/bsl/symbol_function.hh, symbol_function.cc (v5.3.1).

//! `SymbolFunction`: a function, the scope of its arguments, and the choice between its overloads.

use crate::ast::{
    Attr, AttrList, Expr, FuncArg, FuncArgList, FuncDecl, FuncForwardDecl, FuncParamList, IdQualified, Node, NodeType,
};
use crate::token::Token;

use super::diagnostic::{AstNodeException, Diag, NodeResult};
use super::source_location::SourceLocation;
use super::symbol_scope::{SymbolScope, SymbolScopeType};
use super::symbol_table::{ClsId, FunId, FunTmpId, ScopeId, SymbolTable};

/// How well a parameter fits an argument, from worst to best.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub enum MatchRank {
    #[default]
    None = 0,
    Conversion = 1,
    Promotion = 2,
    Exact = 3,
}

/// `SymbolFunction::Type`.
#[allow(clippy::upper_case_acronyms)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FunctionType {
    STATIC,
    MEMBER,
    GLOBAL,
}

/// `SymbolFunction::EntryPointType`.
#[allow(clippy::upper_case_acronyms)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EntryPointType {
    FRAG,
    VERT,
    COMP,
    NONE,
}

/// Container for a function symbol.
///
/// All overloads of this function are contained inside the first declaration.
#[derive(Clone, Debug)]
pub struct SymbolFunction<'a> {
    pub scope: SymbolScope<'a>,

    /// Single linked list of overloads.
    pub overload_next: Option<FunId>,

    pub template_data: Option<FunTmpId>,
    pub return_type: ClsId,

    /// Invalid for a builtin or a function that is only declared.
    pub decl: FuncDecl<'a>,

    pub arg_const: Vec<bool>,
    pub arg_types: Vec<ClsId>,
    pub arg_defaults: Vec<Expr<'a>>,

    pub is_error: bool,
    /// False if this is a template root and is not a symbol to match on.
    pub is_complete: bool,
    /// If true, will allow vector type casting.
    pub allow_vector_promotion: bool,
    /// If true, is part of language builtin functions.
    pub is_builtin: bool,
    /// If true, this builtin function is implemented as constexpr.
    pub is_constexpr: bool,
    /// True for template specialization and instantiation.
    pub is_specialization: bool,
    /// True for force-inlined functions.
    pub is_inline: bool,
    /// False if this function was only forward declared.
    pub is_defined: bool,

    pub fn_type: FunctionType,
    pub entry_point_type: EntryPointType,
}

impl<'a> std::ops::Deref for SymbolFunction<'a> {
    type Target = SymbolScope<'a>;
    fn deref(&self) -> &SymbolScope<'a> {
        &self.scope
    }
}

impl<'a> std::ops::DerefMut for SymbolFunction<'a> {
    fn deref_mut(&mut self) -> &mut SymbolScope<'a> {
        &mut self.scope
    }
}

impl<'a> SymbolFunction<'a> {
    /// Identifier of the temporary return variable.
    /// The real identifier is then specialized per instantiation.
    pub const INLINE_FN_RET_ID: &'static str = "_r";

    /// `SymbolFunction(parent, return_type, FuncDecl, suffix)`.
    pub fn from_decl(parent: ScopeId, return_type: ClsId, decl: FuncDecl<'a>, suffix: &str) -> Self {
        let identifier = format!("{}{suffix}", decl.identifier().name().str());
        let mut fun = Self::from_node(
            parent,
            return_type,
            *decl,
            &identifier,
            decl.attributes(),
            decl.is_method(),
            decl.is_static(),
        );
        fun.decl = decl;
        fun
    }

    /// `SymbolFunction(parent, return_type, FuncForwardDecl)`.
    pub fn from_forward_decl(parent: ScopeId, return_type: ClsId, decl: FuncForwardDecl<'a>) -> Self {
        Self::from_node(
            parent,
            return_type,
            *decl,
            decl.identifier().name().str(),
            decl.attributes(),
            decl.is_method(),
            decl.is_static(),
        )
    }

    fn from_node(
        parent: ScopeId,
        return_type: ClsId,
        decl: Node<'a>,
        identifier: &str,
        attributes: AttrList<'a>,
        is_method: bool,
        is_static: bool,
    ) -> Self {
        let fn_type = match (is_method, is_static) {
            (true, true) => FunctionType::STATIC,
            (true, false) => FunctionType::MEMBER,
            (false, _) => FunctionType::GLOBAL,
        };
        let mut fun = Self::new(parent, decl.front(), return_type, identifier, fn_type);
        fun.is_inline = attributes.contains_attr("force_inline");
        if is_method {
            // The members of a class see each other whatever their order.
            fun.loc = SourceLocation::new(decl.parent_of(NodeType::ClassDecl).front());
        }
        for attr in attributes.children_of_type::<Attr>() {
            match attr.identifier().str() {
                "vertex" => fun.entry_point_type = EntryPointType::VERT,
                "fragment" => fun.entry_point_type = EntryPointType::FRAG,
                "compute" => fun.entry_point_type = EntryPointType::COMP,
                _ => {}
            }
        }
        fun
    }

    /// `SymbolFunction(parent, tok, return_type, id, fn_type)`.
    pub fn new(parent: ScopeId, tok: Token<'a>, return_type: ClsId, id: &str, fn_type: FunctionType) -> Self {
        SymbolFunction {
            scope: SymbolScope::new(parent, tok, id, SymbolScopeType::FUNCTION),
            overload_next: None,
            template_data: None,
            return_type,
            decl: FuncDecl::default(),
            arg_const: Vec::new(),
            arg_types: Vec::new(),
            arg_defaults: Vec::new(),
            is_error: false,
            is_complete: true,
            allow_vector_promotion: false,
            is_builtin: false,
            is_constexpr: false,
            is_specialization: false,
            is_inline: false,
            is_defined: true,
            fn_type,
            entry_point_type: EntryPointType::NONE,
        }
    }

    /// None if in global space.
    pub fn parent_class(&self) -> Option<ClsId> {
        self.parent.and_then(ScopeId::as_class)
    }

    pub fn is_entry_point(&self) -> bool {
        self.entry_point_type != EntryPointType::NONE
    }

    pub fn reserve_arguments(&mut self, n: usize) {
        self.arg_const.reserve(n);
        self.arg_types.reserve(n);
        self.arg_defaults.reserve(n);
    }

    /// `default_value`: `Expr::default()` for none.
    pub fn add_argument(&mut self, is_const: bool, type_: ClsId, default_value: Expr<'a>) {
        self.arg_const.push(is_const);
        self.arg_types.push(type_);
        self.arg_defaults.push(default_value);
    }

    /// `to_arg_types(table, scope, FuncParamList)`: the types of the parameters of a call.
    pub fn param_list_to_arg_types(
        table: &SymbolTable<'a>,
        scope: ScopeId,
        list: FuncParamList<'a>,
    ) -> NodeResult<'a, Vec<ClsId>> {
        let mut err = None;
        let value = list
            .children_of_type::<Expr>()
            .map(|expr| table.expr_type_analysis(scope, expr.child_first(), false).unwrap_into(&mut err).type_)
            .collect();
        NodeResult { value, err }
    }

    /// `to_arg_types(table, scope, FuncArgList)`: the types of the arguments of a declaration.
    pub fn arg_list_to_arg_types(
        table: &SymbolTable<'a>,
        scope: ScopeId,
        list: FuncArgList<'a>,
    ) -> NodeResult<'a, Vec<ClsId>> {
        let arg_types: Vec<ClsId> = list
            .children_of_type::<FuncArg>()
            .map(|arg| scope.lookup_class(table, arg.type_().identifier(), None).value)
            .collect();
        arg_types.into()
    }

    /// Returning None indicates this is not a viable candidate.
    fn get_match_ranks(&self, table: &SymbolTable<'a>, param_types: &[ClsId]) -> Option<Vec<MatchRank>> {
        // Early out if there are more arguments than parameters.
        if param_types.len() > self.arg_types.len() {
            return None;
        }

        let mut ranks = Vec::with_capacity(param_types.len());
        for (param, arg) in param_types.iter().zip(&self.arg_types) {
            let rank = table.get_conversion_rank(*param, *arg, self.allow_vector_promotion);
            if rank == MatchRank::None {
                return None;
            }
            ranks.push(rank);
        }

        // Check if remaining parameters are optional. Defaulted parameters are not ranked, so that
        // every viable candidate returns one rank per supplied argument and stays comparable.
        if self.arg_defaults.iter().skip(param_types.len()).any(|default| !default.is_valid()) {
            // Missing required argument.
            return None;
        }

        Some(ranks)
    }
}

fn to_str(table: &SymbolTable<'_>, types: &[ClsId]) -> String {
    let parameters: Vec<&str> = types.iter().map(|cls| table.cls(*cls).identifier.as_str()).collect();
    format!("({})", parameters.join(", "))
}

fn is_strictly_better(candidate: &[MatchRank], best: &[MatchRank]) -> bool {
    // Worse in at least one argument, so it's not strictly better overall.
    !candidate.iter().zip(best).any(|(candidate, best)| candidate < best)
        && candidate.iter().zip(best).any(|(candidate, best)| candidate > best)
}

impl FunId {
    /// This function and the overloads after it.
    pub fn overloads<'t>(self, table: &'t SymbolTable<'_>) -> impl Iterator<Item = FunId> + 't {
        std::iter::successors(Some(self), move |fun| table.fun(*fun).overload_next)
    }

    /// The overload that fits `arg_types` best. To be called on the first registered overload.
    pub fn lookup_overload<'a>(
        self,
        id: IdQualified<'a>,
        table: &SymbolTable<'a>,
        arg_types: &[ClsId],
    ) -> NodeResult<'a, FunId> {
        let mut best: Option<(FunId, Vec<MatchRank>)> = None;
        let mut is_ambiguous = false;

        for fun in self.overloads(table) {
            let current = table.fun(fun);
            if !current.is_complete {
                continue;
            }

            let Some(current_ranks) = current.get_match_ranks(table, arg_types) else {
                // Skip non-viable candidates.
                continue;
            };

            let Some((best_fn, best_ranks)) = &best else {
                best = Some((fun, current_ranks));
                continue;
            };

            if is_strictly_better(&current_ranks, best_ranks) {
                best = Some((fun, current_ranks));
                is_ambiguous = false;
            } else if !is_strictly_better(best_ranks, &current_ranks) {
                // Tie-Breaker: Neither is strictly better based on argument match ranks.

                // C++ Rule: Prefer non-template functions over template functions.
                match (current.is_specialization, table.fun(*best_fn).is_specialization) {
                    // Current is non-template, best is template. Current wins the tie.
                    (false, true) => {
                        best = Some((fun, current_ranks));
                        is_ambiguous = false;
                    }
                    // Best is non-template, current is template. Best maintains its win, but keep any
                    // ambiguity with an earlier non-template candidate.
                    (true, false) => {}
                    // Both are templates, or both are non-templates. It is truly ambiguous.
                    (true, true) | (false, false) => is_ambiguous = true,
                }
            }
        }

        if let Some((best_fn, _)) = best
            && !is_ambiguous
        {
            return best_fn.into();
        }
        // List all candidates inside the error message.
        let mut candidates = String::new();
        for fun in self.overloads(table).map(|fun| table.fun(fun)).filter(|fun| fun.is_complete) {
            candidates += "\ncandidate: ";
            candidates += &table.cls(fun.return_type).original;
            candidates += " ";
            candidates += &fun.original;
            candidates += &to_str(table, &fun.arg_types);
        }

        let error_type = if is_ambiguous { Diag::OverloadAmbiguous } else { Diag::OverloadNotFound };
        let parameters = to_str(table, arg_types);
        let err = AstNodeException::new(id, error_type, &[&table.fun(self).original, &parameters, &candidates]);
        NodeResult { value: table.err_func, err: Some(err) }
    }

    /// Puts `fun` right after this function in its list.
    pub fn add_overload(self, table: &mut SymbolTable<'_>, fun: FunId) {
        table.fun_mut(fun).overload_next = table.fun(self).overload_next;
        table.fun_mut(self).overload_next = Some(fun);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strictly_better() {
        use MatchRank::{Conversion, Exact, Promotion};
        assert!(is_strictly_better(&[Exact, Promotion], &[Exact, Conversion]));
        assert!(!is_strictly_better(&[Exact, Promotion], &[Exact, Promotion]));
        assert!(!is_strictly_better(&[Exact, Conversion], &[Conversion, Promotion]));
        assert!(!is_strictly_better(&[], &[]));
    }
}
