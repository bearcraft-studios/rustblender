// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/bsl/symbol_scope.hh, symbol_scope.cc (v5.3.1).

//! `SymbolScope`: the symbols visible inside a namespace, class, function or block, and name lookup.
//!
//! See `symbol_table` for the ids. The lookups are methods of `ScopeId`; a `ClsId` or `FunId` gives its own with
//! `.scope()`.

use std::collections::{BTreeMap, HashMap};

use crate::ast::{self, FuncArg, FuncArgList, FuncDecl, FuncForwardDecl, FuncParamList, Id, IdQualified};
use crate::ast::{NodeType, TemplateParamList};
use crate::token::Token;

use super::diagnostic::{AstNodeException, Diag, NodeResult};
use super::source_location::SourceLocation;
use super::symbol_function::SymbolFunction;
use super::symbol_table::{ClsId, FunId, ScopeId, SymbolTable, VarId};
use super::symbol_variable::Symbol;

/// Identifier to symbol map: under each identifier a symbol and the place from which on the name is visible.
///
/// `iter` walks it in the order of insertion. The original walks its hash map: where its text follows that order,
/// `iter_hash_order` gives the order of the C++ library its release build for Windows was made with, the reference's.
#[derive(Clone, Debug)]
pub struct SymbolMap<'a, SymbolT> {
    entries: Vec<(String, SourceLocation<'a>, SymbolT)>,
    /// Index in `entries`.
    index: HashMap<String, usize>,
}

impl<SymbolT> Default for SymbolMap<'_, SymbolT> {
    fn default() -> Self {
        SymbolMap { entries: Vec::new(), index: HashMap::new() }
    }
}

impl<'a, SymbolT: Copy> SymbolMap<'a, SymbolT> {
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// `emplace(id, sym, loc)`: the symbol now under `id`, and whether it is the new one (one already there stays).
    /// The forms that take the identifier or the location from the symbol are `ScopeId::emplace` and `emplace_as`.
    pub fn emplace(&mut self, id: &str, sym: SymbolT, loc: SourceLocation<'a>) -> (SymbolT, bool) {
        if let Some((_, present)) = self.find(id) {
            return (present, false);
        }
        self.index.insert(id.to_string(), self.entries.len());
        self.entries.push((id.to_string(), loc, sym));
        (sym, true)
    }

    /// The location and the symbol.
    pub fn find(&self, id: &str) -> Option<(SourceLocation<'a>, SymbolT)> {
        self.index.get(id).and_then(|i| self.entries.get(*i)).map(|(_, loc, sym)| (*loc, *sym))
    }

    /// `operator[]`; None where the original would read past the end.
    pub fn symbol(&self, id: &str) -> Option<SymbolT> {
        self.find(id).map(|(_, sym)| sym)
    }

    pub fn erase(&mut self, id: &str) {
        if let Some(removed) = self.index.remove(id) {
            self.entries.remove(removed);
            for i in self.index.values_mut().filter(|i| **i > removed) {
                *i -= 1;
            }
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.index.clear();
    }

    /// Identifier, location, symbol.
    pub fn iter(&self) -> impl Iterator<Item = (&str, SourceLocation<'a>, SymbolT)> + '_ {
        self.entries.iter().map(|(id, loc, sym)| (id.as_str(), *loc, *sym))
    }

    /// `iter` in the order of Microsoft's `std::unordered_map`.
    pub fn iter_hash_order(&self) -> impl Iterator<Item = (&str, SourceLocation<'a>, SymbolT)> + '_ {
        let ids: Vec<&str> = self.entries.iter().map(|(id, _, _)| id.as_str()).collect();
        let order = msvc_hash_order(&ids);
        order.into_iter().filter_map(|i| self.entries.get(i)).map(|(id, loc, sym)| (id.as_str(), *loc, *sym))
    }
}

/// The order in which Microsoft's `std::unordered_map<string, T>` holds `ids` after they were inserted one by one, as
/// indices. It is a list: a new entry goes before the first one of its bucket, or to the end if the bucket is empty.
/// There are 8 buckets, 8 times as many when they are full (twice from 512 on); the entries are then put in anew in the
/// order they had.
pub(crate) fn msvc_hash_order(ids: &[&str]) -> Vec<usize> {
    /// `std::hash<string>`: FNV-1a.
    fn hash(id: &str) -> u64 {
        id.bytes().fold(0xcbf2_9ce4_8422_2325, |h, byte| (h ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3))
    }
    fn insert(list: &mut Vec<(u64, usize)>, buckets: u64, entry: (u64, usize)) {
        let bucket = entry.0 % buckets;
        let at = list.iter().position(|(h, _)| h % buckets == bucket).unwrap_or(list.len());
        list.insert(at, entry);
    }

    let mut buckets: u64 = 8;
    let mut list: Vec<(u64, usize)> = Vec::with_capacity(ids.len());
    for (i, id) in ids.iter().enumerate() {
        if i as u64 >= buckets {
            buckets *= if buckets < 512 { 8 } else { 2 };
            for entry in std::mem::take(&mut list) {
                insert(&mut list, buckets, entry);
            }
        }
        insert(&mut list, buckets, (hash(id), i));
    }
    list.into_iter().map(|(_, i)| i).collect()
}

/// `SymbolScope::Type`. Function scope act as anonymous scopes but still have identifier.
#[allow(clippy::upper_case_acronyms)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum SymbolScopeType {
    FUNCTION,
    CLASS,
    NAMESPACE,
    LOCAL,
    #[default]
    ROOT,
}

/// Container for symbol visible inside a namespace scope.
/// - Scope can be anonymous (automatic identifier).
/// - Symbols can be referenced by multiple scopes (e.g. `enum`, `using`).
#[derive(Clone, Debug)]
pub struct SymbolScope<'a> {
    pub symbol: Symbol<'a>,

    /// Namespaces or nested blocks.
    pub scopes: BTreeMap<String, ScopeId>,

    pub variables: SymbolMap<'a, VarId>,
    pub functions: SymbolMap<'a, FunId>,
    pub classes: SymbolMap<'a, ClsId>,

    pub function_prototypes: Vec<(FuncForwardDecl<'a>, FunId)>,

    /// Point of instantiation if this is a template instantiation.
    ///
    /// The point of instantiation allows to correctly resolve symbols external to the templated
    /// symbol itself.
    ///
    /// For this to work, we need to substitute the symbol location with the POI when doing name
    /// lookup outside of the symbol's scope.
    ///
    /// This will effectively teleport the symbol location when trying to match symbol outside of this
    /// scope.
    ///
    /// The tricky part is that member access to outsider classes also need to have their location
    /// substituted.
    pub poi: Option<SourceLocation<'a>>,

    pub type_: SymbolScopeType,

    /// The next `unique_id`.
    id: i32,
}

impl<'a> std::ops::Deref for SymbolScope<'a> {
    type Target = Symbol<'a>;
    fn deref(&self) -> &Symbol<'a> {
        &self.symbol
    }
}

impl<'a> std::ops::DerefMut for SymbolScope<'a> {
    fn deref_mut(&mut self) -> &mut Symbol<'a> {
        &mut self.symbol
    }
}

impl<'a> SymbolScope<'a> {
    pub(super) fn from_symbol(symbol: Symbol<'a>, type_: SymbolScopeType) -> Self {
        SymbolScope {
            symbol,
            scopes: BTreeMap::new(),
            variables: SymbolMap::default(),
            functions: SymbolMap::default(),
            classes: SymbolMap::default(),
            function_prototypes: Vec::new(),
            poi: None,
            type_,
            id: 0,
        }
    }

    /// Root constructor.
    pub fn new_root(decl: ast::LocalScope<'a>) -> Self {
        Self::from_symbol(Symbol::new("", "", decl.back(), None), SymbolScopeType::ROOT)
    }

    /// `SymbolScope(parent, tok, id, type)`.
    pub fn new(parent: ScopeId, tok: Token<'a>, id: &str, type_: SymbolScopeType) -> Self {
        Self::from_symbol(Symbol::new(id, id, tok, Some(parent)), type_)
    }

    /// `SymbolScope(parent, LocalScope)`: takes a unique identifier from the parent.
    pub fn from_local_scope(table: &mut SymbolTable<'a>, parent: ScopeId, decl: ast::LocalScope<'a>) -> Self {
        let id = table.scope_mut(parent).unique_id();
        Self::new(parent, decl.front(), &id, SymbolScopeType::LOCAL)
    }

    /// `SymbolScope(parent, Id, type)`.
    pub fn from_id(parent: ScopeId, id: Id<'a>, type_: SymbolScopeType) -> Self {
        Self::new(parent, id.front(), id.str(), type_)
    }

    /// `lookup_variable(string)`: in this scope only, wherever it was declared.
    pub fn lookup_variable_str(&self, id: &str) -> Option<VarId> {
        self.variables.symbol(id)
    }

    /// `lookup_function(string)`: in this scope only.
    pub fn lookup_function_str(&self, id: &str) -> Option<FunId> {
        self.functions.symbol(id)
    }

    /// `lookup_class(string)`: in this scope only.
    pub fn lookup_class_str(&self, id: &str) -> Option<ClsId> {
        self.classes.symbol(id)
    }

    /// The prototype that declares the same function as `decl`, None if there is none.
    pub fn lookup_function_forward_decl(&self, decl: FuncDecl<'a>) -> Option<(FuncForwardDecl<'a>, FunId)> {
        // Note: while this linear search might seem very slow, it is only concerning a handful of
        // functions.
        self.function_prototypes.iter().copied().find(|(fwd, _)| {
            // Check identifier.
            if fwd.identifier().str() != decl.identifier().str() {
                return false;
            }
            // Check return type.
            if fwd.return_type().str() != decl.return_type().str() {
                return false;
            }
            // Check arg type.
            let mut fwd_arg = FuncArg::from(fwd.arguments().child_first());
            let mut decl_par = FuncArg::from(decl.arguments().child_first());
            while fwd_arg.is_valid()
                // Check type.
                && fwd_arg.type_().str() == decl_par.type_().str()
                // Check reference.
                && fwd_arg.declarator().is_reference() == decl_par.declarator().is_reference()
                // Check array.
                && fwd_arg.declarator().is_array() == decl_par.declarator().is_array()
            {
                fwd_arg = FuncArg::from(fwd_arg.next());
                decl_par = FuncArg::from(decl_par.next());
            }
            // Else the arg count or value doesn't match.
            decl_par.is_valid() == fwd_arg.is_valid()
        })
    }

    /// Create a unique, non-reachable key.
    /// Identifiers cannot start with digits.
    /// This makes a scope impenetrable (can only leave the scope) during traversal.
    pub fn unique_id(&mut self) -> String {
        let id = self.id;
        self.id += 1;
        id.to_string()
    }
}

/// What `lookup_generic<T>` and `SymbolTemplate<T>` need to know of the kind of symbol they handle.
pub trait ScopedSymbol: Copy + 'static {
    /// The kind can carry template parameters.
    const TEMPLATED: bool;

    /// The map of a scope that holds this kind.
    fn map<'t, 'a>(scope: &'t SymbolScope<'a>) -> &'t SymbolMap<'a, Self>;
    fn map_mut<'t, 'a>(scope: &'t mut SymbolScope<'a>) -> &'t mut SymbolMap<'a, Self>;

    fn symbol<'t, 'a>(self, table: &'t SymbolTable<'a>) -> &'t Symbol<'a>;
    fn is_error(self, table: &SymbolTable<'_>) -> bool;

    /// The error symbol of this kind.
    fn err_symbol(table: &SymbolTable<'_>) -> Self;
}

impl ScopedSymbol for VarId {
    const TEMPLATED: bool = false;

    fn map<'t, 'a>(scope: &'t SymbolScope<'a>) -> &'t SymbolMap<'a, Self> {
        &scope.variables
    }

    fn map_mut<'t, 'a>(scope: &'t mut SymbolScope<'a>) -> &'t mut SymbolMap<'a, Self> {
        &mut scope.variables
    }

    fn symbol<'t, 'a>(self, table: &'t SymbolTable<'a>) -> &'t Symbol<'a> {
        table.var(self)
    }

    fn is_error(self, table: &SymbolTable<'_>) -> bool {
        table.var(self).is_error
    }

    fn err_symbol(table: &SymbolTable<'_>) -> Self {
        table.err_var
    }
}

impl ScopedSymbol for FunId {
    const TEMPLATED: bool = true;

    fn map<'t, 'a>(scope: &'t SymbolScope<'a>) -> &'t SymbolMap<'a, Self> {
        &scope.functions
    }

    fn map_mut<'t, 'a>(scope: &'t mut SymbolScope<'a>) -> &'t mut SymbolMap<'a, Self> {
        &mut scope.functions
    }

    fn symbol<'t, 'a>(self, table: &'t SymbolTable<'a>) -> &'t Symbol<'a> {
        table.fun(self)
    }

    fn is_error(self, table: &SymbolTable<'_>) -> bool {
        table.fun(self).is_error
    }

    fn err_symbol(table: &SymbolTable<'_>) -> Self {
        table.err_func
    }
}

impl ScopedSymbol for ClsId {
    const TEMPLATED: bool = true;

    fn map<'t, 'a>(scope: &'t SymbolScope<'a>) -> &'t SymbolMap<'a, Self> {
        &scope.classes
    }

    fn map_mut<'t, 'a>(scope: &'t mut SymbolScope<'a>) -> &'t mut SymbolMap<'a, Self> {
        &mut scope.classes
    }

    fn symbol<'t, 'a>(self, table: &'t SymbolTable<'a>) -> &'t Symbol<'a> {
        table.cls(self)
    }

    fn is_error(self, table: &SymbolTable<'_>) -> bool {
        table.cls(self).is_error
    }

    fn err_symbol(table: &SymbolTable<'_>) -> Self {
        table.err_cls
    }
}

/// The `ArgOrParamList` of `lookup_function`: a list whose types choose the overload.
pub trait ArgOrParamList<'a>: Copy {
    fn to_arg_types(self, table: &SymbolTable<'a>, scope: ScopeId) -> NodeResult<'a, Vec<ClsId>>;
}

impl<'a> ArgOrParamList<'a> for FuncParamList<'a> {
    fn to_arg_types(self, table: &SymbolTable<'a>, scope: ScopeId) -> NodeResult<'a, Vec<ClsId>> {
        SymbolFunction::param_list_to_arg_types(table, scope, self)
    }
}

impl<'a> ArgOrParamList<'a> for FuncArgList<'a> {
    fn to_arg_types(self, table: &SymbolTable<'a>, scope: ScopeId) -> NodeResult<'a, Vec<ClsId>> {
        SymbolFunction::arg_list_to_arg_types(table, scope, self)
    }
}

/// The instance of `func` that `param` asks for, if it asks for one of a template.
fn resolve_function_instantiation<'a>(
    table: &SymbolTable<'a>,
    func: FunId,
    param: TemplateParamList<'a>,
    scope: ScopeId,
) -> NodeResult<'a, FunId> {
    if param.is_valid()
        && let Some(template_data) = table.fun(func).template_data
    {
        let inst = table.tmp_fun(template_data).lookup_inst(param, scope, table);
        return NodeResult { value: inst.first, err: inst.err };
    }
    func.into()
}

/// The instance of `cls` that `param` asks for, if it asks for one of a template.
fn resolve_class_instantiation<'a>(
    table: &SymbolTable<'a>,
    cls: ClsId,
    param: TemplateParamList<'a>,
    scope: ScopeId,
) -> NodeResult<'a, ClsId> {
    if param.is_valid()
        && let Some(template_data) = table.cls(cls).template_data
    {
        let inst = table.tmp_cls(template_data).lookup_inst(param, scope, table);
        return NodeResult { value: inst.first, err: inst.err };
    }
    cls.into()
}

impl ScopeId {
    /// `lookup_variable(table, IdQualified)`: the error symbol if not found.
    pub fn lookup_variable<'a>(self, table: &SymbolTable<'a>, id: IdQualified<'a>) -> VarId {
        self.lookup_generic(table, id, id.front().into())
    }

    /// `lookup_function(table, IdQualified, loc)`: the first declared overload, or the error symbol.
    /// `loc` is the place the lookup is made from, that of `id` if None.
    pub fn lookup_function<'a>(
        self,
        table: &SymbolTable<'a>,
        id: IdQualified<'a>,
        loc: Option<SourceLocation<'a>>,
    ) -> NodeResult<'a, FunId> {
        let func = self.lookup_generic(table, id, loc.unwrap_or(id.front().into()));
        resolve_function_instantiation(table, func, id.template_params(), self)
    }

    /// `lookup_function(table, IdQualified, params, arguments_scope, loc)`: the overload for a `FuncParamList` (of a
    /// call) or a `FuncArgList` (of a declaration).
    pub fn lookup_function_overload<'a>(
        self,
        table: &SymbolTable<'a>,
        id: IdQualified<'a>,
        params: impl ArgOrParamList<'a>,
        arguments_scope: ScopeId,
        loc: Option<SourceLocation<'a>>,
    ) -> NodeResult<'a, FunId> {
        let NodeResult { value: func, mut err } = self.lookup_function(table, id, loc);
        if table.fun(func).is_error {
            // Try to resolve type constructors (only for builtins for now).
            let cls = table.cls(self.lookup_class(table, id, None).value);
            if !cls.is_error && cls.is_builtin() {
                // Some builtin types have no constructor (e.g. `bool32_t`).
                if let Some(ctor) = table.scope(table.root).lookup_function_str(&cls.identifier) {
                    return ctor.into();
                }
            }
            let err = err.or_else(|| Some(AstNodeException::new(id, Diag::UnknownFunction, &[id.str()])));
            return NodeResult { value: func, err };
        }

        if let Some(template_data) = table.fun(func).template_data {
            // The original's note: this doesn't resolve overloads of templated function.
            let template_params = id.template_params();
            if template_params.is_valid() {
                let inst = table.tmp_fun(template_data).lookup_inst(template_params, arguments_scope, table);
                let (func, _) = inst.unwrap_into(&mut err);
                return NodeResult { value: func, err };
            }
        }

        let arg_types = params.to_arg_types(table, arguments_scope).unwrap_into(&mut err);
        // Get exact match when querying for the declaration.
        let func = func.lookup_overload(id, table, &arg_types).unwrap_into(&mut err);
        NodeResult { value: func, err }
    }

    /// `lookup_class(table, IdQualified, loc)`: the error symbol if not found.
    pub fn lookup_class<'a>(
        self,
        table: &SymbolTable<'a>,
        id: IdQualified<'a>,
        loc: Option<SourceLocation<'a>>,
    ) -> NodeResult<'a, ClsId> {
        let cls = self.lookup_generic(table, id, loc.unwrap_or(id.front().into()));
        resolve_class_instantiation(table, cls, id.template_params(), self)
    }

    /// `lookup_class(table, Id, Id last, loc)`: only inside of this scope, by the part of an identifier from `id` to
    /// `last`. The value is None if not found.
    pub fn lookup_class_range<'a>(
        self,
        table: &SymbolTable<'a>,
        id: Id<'a>,
        last: Id<'a>,
        loc: Option<SourceLocation<'a>>,
    ) -> NodeResult<'a, Option<ClsId>> {
        let Some(cls) = self.lookup_generic_nested(table, id, last, loc.unwrap_or(id.front().into())) else {
            return NodeResult { value: None, err: None };
        };
        let inst = resolve_class_instantiation(table, cls, last.template_params(), self);
        NodeResult { value: Some(inst.value), err: inst.err }
    }

    /// Doesn't match last template in identifier.
    pub fn lookup_function_base<'a>(self, table: &SymbolTable<'a>, id: IdQualified<'a>) -> FunId {
        self.lookup_generic(table, id, id.front().into())
    }

    /// Doesn't match last template in identifier.
    pub fn lookup_class_base<'a>(self, table: &SymbolTable<'a>, id: IdQualified<'a>) -> ClsId {
        self.lookup_generic(table, id, id.front().into())
    }

    pub fn root_scope(self, table: &SymbolTable<'_>) -> ScopeId {
        let mut scope = self;
        while let Some(parent) = table.scope(scope).parent {
            scope = parent;
        }
        scope
    }

    /// From this scope outwards. The error symbol if nothing is found.
    fn lookup_generic<'a, T: ScopedSymbol>(
        self,
        table: &SymbolTable<'a>,
        id: IdQualified<'a>,
        loc: SourceLocation<'a>,
    ) -> T {
        debug_assert!(id.is_valid());
        let scope = table.scope(self);

        // Bubble up immediately if it's a global lookup.
        if id.is_global()
            && let Some(parent) = scope.parent
        {
            return parent.lookup_generic(table, id, scope.poi.unwrap_or(loc));
        }

        // Try to match within this scope.
        let last = Id::from(id.child_last_of(NodeType::Id));
        if let Some(v) = self.lookup_generic_nested(table, id.namespace_start(), last, loc) {
            return v;
        }

        // Try to resolve in class scope if this is a member function scope (contains 'this_').
        if let Some(this_var) = scope.variables.symbol("this_") {
            // Resolve class pointer/type from `this_` symbol.
            let v: T = table.var(this_var).type_.scope().lookup_generic(table, id, loc);
            if !v.is_error(table) {
                return v;
            }
        }

        // Delegate to parent scope if not found locally.
        if let Some(parent) = scope.parent {
            return parent.lookup_generic(table, id, scope.poi.unwrap_or(loc));
        }

        // Lookup failure at root level, try to return error symbol.
        T::map(scope).symbol(SymbolTable::ERR_SYMBOL).unwrap_or(T::err_symbol(table))
    }

    /// Only inside of this scope, by the part of an identifier from `id` to `last`.
    fn lookup_generic_nested<'a, T: ScopedSymbol>(
        self,
        table: &SymbolTable<'a>,
        id: Id<'a>,
        last: Id<'a>,
        loc: SourceLocation<'a>,
    ) -> Option<T> {
        let scope = table.scope(self);

        // Look up anonymous namespace first.
        if let Some(anonymous) = scope.scopes.get("") {
            let next_search_id = if id.id != last.id { id.next_id() } else { id };
            let ret = anonymous.lookup_generic_nested(table, next_search_id, last, loc);
            if ret.is_some() {
                return ret;
            }
        }

        // Resolve target based on whether it's a namespace or the final symbol.
        if id.id != last.id {
            // Only classes can have template specifiers.
            let list = id.template_params();
            if list.is_valid() {
                let template_data = scope.classes.symbol(id.str()).and_then(|cls| table.cls(cls).template_data)?;
                let tmp = table.tmp_cls(template_data).lookup_inst(list, self, table).first;
                if table.cls(tmp).is_error {
                    return None;
                }
                return tmp.scope().lookup_generic_nested(table, id.next_id(), last, loc);
            }

            return scope.scopes.get(id.str())?.lookup_generic_nested(table, id.next_id(), last, loc);
        }

        let (declared_at, sym) = T::map(scope).find(id.str())?;
        // Not visible if declared after the current source location.
        if declared_at > loc {
            return None;
        }
        // Variables cannot be templated.
        if !T::TEMPLATED && id.template_params().is_valid() {
            return None;
        }
        Some(sym)
    }

    /// Return the function containing this scope or the scope itself if it is a function.
    /// Return None if this scope is not inside a function.
    pub fn parent_function(self, table: &SymbolTable<'_>) -> Option<FunId> {
        let mut scope = self;
        loop {
            if let Some(fun) = scope.as_function() {
                return Some(fun);
            }
            scope = table.scope(scope).parent?;
        }
    }

    /// `variables.emplace(sym)`, `functions.emplace(sym)`, `classes.emplace(sym)`, by the kind of `sym`: the symbol now
    /// under its identifier, and whether it is `sym`.
    pub fn emplace<T: ScopedSymbol>(self, table: &mut SymbolTable<'_>, sym: T) -> (T, bool) {
        let id = sym.symbol(table).identifier.clone();
        self.emplace_as(table, &id, sym)
    }

    /// The same under another name: `variables.emplace(id, sym)` and so on. With a location of its own:
    /// `table.scope_mut(scope).classes.emplace(id, sym, loc)`.
    pub fn emplace_as<T: ScopedSymbol>(self, table: &mut SymbolTable<'_>, id: &str, sym: T) -> (T, bool) {
        let loc = sym.symbol(table).loc;
        T::map_mut(table.scope_mut(self)).emplace(id, sym, loc)
    }

    /// Returns true if the function is an overload or redefines the symbol.
    pub fn function_emplace(self, table: &mut SymbolTable<'_>, fun: FunId, builtin: bool) -> bool {
        let mut result = false;
        let (first, success) = self.emplace(table, fun);
        if !success {
            // If the function is a builtin and the new overload by not a builtin, we have to discard
            // all builtin overloads of this function. This is to emulate the GLSL and MSL overload
            // behavior.
            if table.fun(first).is_builtin && !builtin {
                let id = table.fun(fun).identifier.clone();
                table.scope_mut(self).functions.erase(&id);
                self.emplace(table, fun);
            } else {
                // The original has an identifier suffix per overload here, left out for compatibility with previous
                // BSL versions.
                first.add_overload(table, fun);
                result = true;
            }
        }
        // Builtins functions aren't parsed and don't need access to the scope.
        // Avoid bloating global namespace.
        if !builtin {
            let scope = table.scope_mut(self);
            let id = scope.unique_id();
            scope.scopes.entry(id).or_insert(fun.into());
        }
        result
    }

    /// `variable_emplace(id, var)`. Returns true if redefined symbol. Under its own identifier: `!emplace(table, var).1`.
    pub fn variable_emplace(self, table: &mut SymbolTable<'_>, id: &str, var: VarId) -> bool {
        !self.emplace_as(table, id, var).1
    }

    /// Every variable of a class (the static ones too, whatever the name says), by location.
    pub fn non_static_variables_in_declaration_order(self, table: &SymbolTable<'_>) -> Vec<VarId> {
        let scope = table.scope(self);
        debug_assert!(scope.type_ == SymbolScopeType::CLASS);
        let mut members: Vec<VarId> = scope.variables.iter().map(|(_, _, var)| var).collect();
        // Sort elements to guarantee deterministic order.
        members.sort_by(|a, b| table.var(*a).loc.cmp(&table.var(*b).loc));
        members
    }

    /// Return the N'th anonymous child scope or None if not existing.
    pub fn child_scope(self, table: &SymbolTable<'_>, n: i32) -> Option<ScopeId> {
        table.scope(self).scopes.get(&n.to_string()).copied()
    }

    /// Print a dump of the symbols to the standard output.
    pub fn print(self, table: &SymbolTable<'_>) {
        print!("{}", self.print_to_string(table));
    }

    /// The text `print` prints.
    pub fn print_to_string(self, table: &SymbolTable<'_>) -> String {
        let mut out = String::new();
        let scope = table.scope(self);
        // Print the root node.
        let identifier = if scope.identifier.is_empty() { "<root>" } else { scope.identifier.as_str() };
        print_line(&mut out, scope.loc, "Scop", identifier, None, "", &[]);
        self.print_children(table, &mut out, &mut Vec::new());
        out
    }

    /// `is_last` tells for each level above, and for the node being printed, whether it is the last of its siblings.
    fn print_children(self, table: &SymbolTable<'_>, out: &mut String, is_last: &mut Vec<bool>) {
        struct Child<'t, 'a> {
            type_: &'static str,
            sym: &'t str,
            resolved: &'t Symbol<'a>,
            cls: Option<&'t str>,
            scope: Option<ScopeId>,
        }

        let node = table.scope(self);
        let mut children: Vec<Child<'_, '_>> = Vec::new();
        for (_, _, var) in node.variables.iter() {
            let resolved = var.symbol(table);
            let cls = Some(table.cls(table.var(var).type_).identifier.as_str());
            children.push(Child { type_: "Decl", sym: &resolved.identifier, resolved, cls, scope: None });
        }
        for (_, _, func) in node.functions.iter() {
            let resolved = func.symbol(table);
            children.push(Child { type_: "Func", sym: &resolved.identifier, resolved, cls: None, scope: None });
        }
        for (name, _, cls) in node.classes.iter() {
            children.push(Child { type_: "Type", sym: name, resolved: cls.symbol(table), cls: None, scope: None });
        }
        // The original leaves `resolved` null for these and then reads through it.
        for &scope in node.scopes.values() {
            let resolved: &Symbol<'_> = table.scope(scope);
            children.push(Child { type_: "Scop", sym: &resolved.identifier, resolved, cls: None, scope: Some(scope) });
        }
        // Sort elements to guarantee deterministic output (Row -> Col).
        children.sort_by(|a, b| a.resolved.loc.cmp(&b.resolved.loc));

        // Iterate and print the sorted children.
        let count = children.len();
        for (i, child) in children.iter().enumerate() {
            is_last.push(i + 1 == count);
            print_line(out, child.resolved.loc, child.type_, child.sym, child.cls, &child.resolved.identifier, is_last);
            if let Some(scope) = child.scope {
                // Recurse deeper if the child acts as a container for other symbols.
                scope.print_children(table, out, is_last);
            }
            is_last.pop();
        }
    }
}

/// One line of `SymbolScope::print`: formatting and tree indentation.
fn print_line(
    out: &mut String,
    src_loc: SourceLocation<'_>,
    type_: &str,
    identifier: &str,
    decl_type: Option<&str>,
    identifier_mangled: &str,
    is_last: &[bool],
) {
    let loc = src_loc.to_string();
    if loc.starts_with("builtin:") && identifier != "<root>" {
        return;
    }

    // Create indentation based on tree depth.
    *out += &loc;
    *out += &" ".repeat(55_usize.saturating_sub(loc.len()));

    if let Some((last, ancestors)) = is_last.split_last() {
        // Print the tree branch lines based on depth and ancestor sibling status.
        for ancestor_is_last in ancestors {
            // Leave space below the last sibling, else draw a vertical line.
            *out += if *ancestor_is_last { "  " } else { "│ " };
        }
        // Print the branch for the current node.
        *out += if *last { "└─" } else { "├─" };
    }

    // Print the current node type and identifier.
    *out += "o ";
    *out += type_;
    if !identifier.is_empty() {
        *out += " ";
        *out += identifier;
    }
    if let Some(decl_type) = decl_type {
        *out += " : ";
        *out += decl_type;
    }
    if !identifier_mangled.is_empty() {
        *out += " -> ";
        *out += identifier_mangled;
    }
    *out += "\n";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symbol_map() {
        let loc = SourceLocation::new(ast::Node::default().front());
        let mut map = SymbolMap::default();
        assert_eq!(map.emplace("b", 1, loc), (1, true));
        assert_eq!(map.emplace("a", 2, loc), (2, true));
        assert_eq!(map.emplace("c", 3, loc), (3, true));
        assert_eq!(map.emplace("a", 4, loc), (2, false));
        map.erase("b");
        map.erase("missing");
        assert_eq!(map.iter().map(|(id, _, sym)| (id, sym)).collect::<Vec<_>>(), [("a", 2), ("c", 3)]);
        assert_eq!((map.symbol("a"), map.symbol("b"), map.symbol("c")), (Some(2), None, Some(3)));
        assert_eq!(map.emplace("b", 5, loc), (5, true));
        assert_eq!(map.symbol("b"), Some(5));
        assert_eq!(map.len(), 3);
        map.clear();
        assert!(map.is_empty() && map.find("a").is_none());
    }

    /// `VertOut` of gpu_shader_widget_base.bsl.hh, whose members the reference build lists in this order: 9 names, so
    /// that the table grows once.
    #[test]
    fn hash_order_of_the_reference_build() {
        let declared = [
            "discard_fac",
            "line_width",
            "out_rect_size",
            "border_color",
            "emboss_color",
            "out_round_corners",
            "but_co",
            "uv_interp",
            "inner_color",
        ];
        assert_eq!(super::msvc_hash_order(&declared), [0, 1, 4, 2, 3, 5, 6, 7, 8]);
    }
}
