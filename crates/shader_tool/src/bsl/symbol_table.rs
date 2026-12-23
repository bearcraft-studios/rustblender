// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/bsl/symbol_table.hh and symbol_table.cc (v5.3.1).

//! `SymbolTable`: owns every symbol, knows the builtin ones, and answers what needs all of them.
//!
//! The original's symbols point at each other. Here the table owns them in arenas and a pointer is a small `Copy`
//! id: `VarId`, `FunId`, `ClsId`, `ScpId` (a plain scope), `ScopeId` (a `SymbolScope *`: a plain scope, a function
//! or a class), `FunTmpId`, `ClsTmpId`. A pointer that may be null is an `Option` of the id.
//! - Read with `table.var(id)`, `fun`, `cls`, `scope` (the `SymbolScope` part of any of the three), `tmp_fun`,
//!   `tmp_cls`; change with the same names and `_mut`; `alloc` them with `alloc_var` and so on.
//! - Structs hold their base (`SymbolClass { scope: SymbolScope { symbol: Symbol, .. }, .. }`) and dereference to it.
//! - A method of the original that only looks at its own fields is a method of the struct; one that follows pointers
//!   is a method of the id with the table as first argument: `scope.lookup_class(table, id, None)`.

use std::collections::BTreeMap;

use super::constexpr::ConstexprValue;
use super::diagnostic::{AstNodeException, Diag, NodeResult};
use super::symbol_class::{SymbolClass, builtin};
use super::symbol_function::{FunctionType, MatchRank, SymbolFunction};
use super::symbol_scope::SymbolScope;
use super::symbol_template::{SymbolClassTemplate, SymbolFunctionTemplate};
use super::symbol_variable::SymbolVariable;
use crate::ast::{
    AssignStmt, Declarator, Expr, ExprSub, Initializer, InitializerList, LocalScope, LocalVar, Node, NodeType,
    TemplateArg, TemplateArgList, TemplateDecl, TemplateParamList,
};
use crate::lexit::TokenType;
use crate::token::Token;
use crate::token_stream::ParserBase;

/// The files of the original this table needs that are not ported yet. `parse` reports them.
/// Take a name out when its functions stand.
pub(super) const NOT_PORTED: &[&str] = &["constructor.cc", "operator.cc", "type_checker.cc"];

macro_rules! ids {
    ($($(#[$doc:meta])* $name:ident),* $(,)?) => {
        $(
            $(#[$doc])*
            #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
            pub struct $name(u32);

            impl From<usize> for $name {
                fn from(index: usize) -> Self {
                    $name(index as u32)
                }
            }

            impl From<$name> for usize {
                fn from(id: $name) -> usize {
                    id.0 as usize
                }
            }
        )*
    };
}

ids! {
    /// `SymbolVariable *`.
    VarId,
    /// `SymbolFunction *`.
    FunId,
    /// `SymbolClass *`.
    ClsId,
    /// A `SymbolScope` that is neither a function nor a class. `ScpId(0)` is the root.
    ScpId,
    /// `SymbolFunctionTemplate *`.
    FunTmpId,
    /// `SymbolClassTemplate *`.
    ClsTmpId,
}

/// `SymbolScope *`: the scope of any kind.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum ScopeId {
    Scope(ScpId),
    Function(FunId),
    Class(ClsId),
}

impl From<ScpId> for ScopeId {
    fn from(id: ScpId) -> Self {
        ScopeId::Scope(id)
    }
}

impl From<FunId> for ScopeId {
    fn from(id: FunId) -> Self {
        ScopeId::Function(id)
    }
}

impl From<ClsId> for ScopeId {
    fn from(id: ClsId) -> Self {
        ScopeId::Class(id)
    }
}

impl FunId {
    pub fn scope(self) -> ScopeId {
        ScopeId::Function(self)
    }
}

impl ClsId {
    pub fn scope(self) -> ScopeId {
        ScopeId::Class(self)
    }
}

impl ScopeId {
    /// `SymbolScope::as_class`: none if this is not a class.
    pub fn as_class(self) -> Option<ClsId> {
        match self {
            ScopeId::Class(id) => Some(id),
            _ => None,
        }
    }

    /// `SymbolScope::as_function`: none if this is not a function.
    pub fn as_function(self) -> Option<FunId> {
        match self {
            ScopeId::Function(id) => Some(id),
            _ => None,
        }
    }
}

/// `SymbolTable::Allocator`. Ids come from `alloc` only, so `get` always finds them; `fallback` stands for an id of
/// another table.
struct Arena<T> {
    items: Vec<T>,
    fallback: T,
}

impl<T> Arena<T> {
    fn new(fallback: T) -> Self {
        Arena { items: Vec::new(), fallback }
    }

    fn alloc<Id: From<usize>>(&mut self, item: T) -> Id {
        self.items.push(item);
        Id::from(self.items.len() - 1)
    }

    fn get(&self, id: impl Into<usize>) -> &T {
        let item = self.items.get(id.into());
        debug_assert!(item.is_some());
        item.unwrap_or(&self.fallback)
    }

    fn get_mut(&mut self, id: impl Into<usize>) -> &mut T {
        let item = self.items.get_mut(id.into());
        debug_assert!(item.is_some());
        item.unwrap_or(&mut self.fallback)
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct StringPair {
    pub str: String,
    pub str_debug: String,
}

/// `SymbolTable::BuiltinType`.
// Until operator.cc makes them and constructor.cc reads them.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub(super) struct BuiltinType {
    /// "int", "int2", ...
    pub type_: ClsId,
    /// "int", "uint", "float", "bool", ...
    pub base: ClsId,
}

/// `SymbolTable::BuiltinFunc`.
#[derive(Clone, Debug)]
pub(super) struct BuiltinFunc {
    pub return_type: ClsId,
    pub id: String,
    pub arg_types: Vec<ClsId>,
}

macro_rules! symbol_table {
    ($($cls:ident),* $(,)?) => {
        /// See the module's description.
        pub struct SymbolTable<'a> {
            var_arena: Arena<SymbolVariable<'a>>,
            fun_arena: Arena<SymbolFunction<'a>>,
            cls_arena: Arena<SymbolClass<'a>>,
            scp_arena: Arena<SymbolScope<'a>>,
            tmp_cls_arena: Arena<SymbolClassTemplate<'a>>,
            tmp_fun_arena: Arena<SymbolFunctionTemplate<'a>>,

            pub err_var: VarId,
            pub err_func: FunId,

            $(pub $cls: ClsId,)*

            pub image_formats: BTreeMap<i32, String>,

            pub root: ScopeId,
        }

        impl<'a> SymbolTable<'a> {
            /// The table with the root scope and nothing in it.
            fn empty(node: LocalScope<'a>) -> Self {
                let tok = node.back();
                let root = ScopeId::Scope(ScpId::default());
                let err_cls = ClsId::default();
                let mut table = SymbolTable {
                    var_arena: Arena::new(SymbolVariable::new(root, err_cls, tok, Self::ERR_SYMBOL)),
                    fun_arena: Arena::new(SymbolFunction::new(
                        root,
                        tok,
                        err_cls,
                        Self::ERR_SYMBOL,
                        FunctionType::GLOBAL,
                    )),
                    cls_arena: Arena::new(SymbolClass::new(
                        root,
                        tok,
                        Self::ERR_SYMBOL,
                        1,
                        1,
                        builtin::ClassId::INVALID,
                    )),
                    scp_arena: Arena::new(SymbolScope::new_root(node)),
                    tmp_cls_arena: Arena::new(SymbolClassTemplate::new(TemplateDecl::default())),
                    tmp_fun_arena: Arena::new(SymbolFunctionTemplate::new(TemplateDecl::default())),
                    err_var: VarId::default(),
                    err_func: FunId::default(),
                    $($cls: ClsId::default(),)*
                    image_formats: BTreeMap::new(),
                    root,
                };
                table.root = table.alloc_scope(SymbolScope::new_root(node));
                table
            }
        }
    };
}

symbol_table! {
    err_cls, char_cls, short_cls, int_cls, uchar_cls, ushort_cls, uint_cls, half_cls, float_cls, void_cls, str_cls,
    char2_cls, short2_cls, int2_cls, uchar2_cls, ushort2_cls, uint2_cls, half2_cls,
    char3_cls, short3_cls, int3_cls, uchar3_cls, ushort3_cls, uint3_cls, half3_cls,
    char4_cls, short4_cls, int4_cls, uchar4_cls, ushort4_cls, uint4_cls, half4_cls,
    float2_cls, float3_cls, float4_cls, packed_float2_cls, packed_float3_cls, packed_float4_cls,
    bool_cls, bool2_cls, bool3_cls, bool4_cls,
    float2x2_cls, float3x3_cls, float4x4_cls, float2x3_cls, float2x4_cls, float3x2_cls, float3x4_cls, float4x2_cls,
    float4x3_cls, bool32_t_cls,
}

/// The accessors of the arenas.
impl<'a> SymbolTable<'a> {
    pub fn var(&self, id: VarId) -> &SymbolVariable<'a> {
        self.var_arena.get(id)
    }
    pub fn var_mut(&mut self, id: VarId) -> &mut SymbolVariable<'a> {
        self.var_arena.get_mut(id)
    }
    pub fn alloc_var(&mut self, sym: SymbolVariable<'a>) -> VarId {
        self.var_arena.alloc(sym)
    }

    pub fn fun(&self, id: FunId) -> &SymbolFunction<'a> {
        self.fun_arena.get(id)
    }
    pub fn fun_mut(&mut self, id: FunId) -> &mut SymbolFunction<'a> {
        self.fun_arena.get_mut(id)
    }
    pub fn alloc_fun(&mut self, sym: SymbolFunction<'a>) -> FunId {
        self.fun_arena.alloc(sym)
    }

    pub fn cls(&self, id: ClsId) -> &SymbolClass<'a> {
        self.cls_arena.get(id)
    }
    pub fn cls_mut(&mut self, id: ClsId) -> &mut SymbolClass<'a> {
        self.cls_arena.get_mut(id)
    }
    pub fn alloc_cls(&mut self, sym: SymbolClass<'a>) -> ClsId {
        self.cls_arena.alloc(sym)
    }

    /// The `SymbolScope` part of a scope, a function or a class.
    pub fn scope(&self, id: ScopeId) -> &SymbolScope<'a> {
        match id {
            ScopeId::Scope(id) => self.scp_arena.get(id),
            ScopeId::Function(id) => &self.fun(id).scope,
            ScopeId::Class(id) => &self.cls(id).scope,
        }
    }
    pub fn scope_mut(&mut self, id: ScopeId) -> &mut SymbolScope<'a> {
        match id {
            ScopeId::Scope(id) => self.scp_arena.get_mut(id),
            ScopeId::Function(id) => &mut self.fun_mut(id).scope,
            ScopeId::Class(id) => &mut self.cls_mut(id).scope,
        }
    }
    pub fn alloc_scope(&mut self, sym: SymbolScope<'a>) -> ScopeId {
        ScopeId::Scope(self.scp_arena.alloc(sym))
    }

    pub fn tmp_fun(&self, id: FunTmpId) -> &SymbolFunctionTemplate<'a> {
        self.tmp_fun_arena.get(id)
    }
    pub fn tmp_fun_mut(&mut self, id: FunTmpId) -> &mut SymbolFunctionTemplate<'a> {
        self.tmp_fun_arena.get_mut(id)
    }
    pub fn alloc_tmp_fun(&mut self, sym: SymbolFunctionTemplate<'a>) -> FunTmpId {
        self.tmp_fun_arena.alloc(sym)
    }

    pub fn tmp_cls(&self, id: ClsTmpId) -> &SymbolClassTemplate<'a> {
        self.tmp_cls_arena.get(id)
    }
    pub fn tmp_cls_mut(&mut self, id: ClsTmpId) -> &mut SymbolClassTemplate<'a> {
        self.tmp_cls_arena.get_mut(id)
    }
    pub fn alloc_tmp_cls(&mut self, sym: SymbolClassTemplate<'a>) -> ClsTmpId {
        self.tmp_cls_arena.alloc(sym)
    }
}

/// `BuiltinVector` of `register_builtins`: vectors, and matrices as vectors of vectors.
struct BuiltinVector {
    id: &'static str,
    base: ClsId,
    comp: i32,
    align: i32,
    cls_id: builtin::ClassId,
}

const SWIZZLE_XYZW: [char; 4] = ['x', 'y', 'z', 'w'];
const SWIZZLE_RGBA: [char; 4] = ['r', 'g', 'b', 'a'];

/// `types[i]`.
fn at(types: &[ClsId], i: usize) -> ClsId {
    debug_assert!(i < types.len());
    types.get(i).copied().unwrap_or_default()
}

/// Every text of `target_length` letters out of `letters`, in the order the original makes them.
fn generate_swizzles(current: &str, target_length: usize, letters: &[char], out: &mut Vec<String>) {
    if current.len() == target_length {
        out.push(current.to_string());
        return;
    }
    // Only allow swizzling components that actually exist on this vector type.
    for letter in letters {
        generate_swizzles(&format!("{current}{letter}"), target_length, letters, out);
    }
}

impl<'a> SymbolTable<'a> {
    pub const ERR_SYMBOL: &'static str = "ERROR_SYMBOL";
    pub const SUBSCRIPT_OPERATOR_ID: &'static str = "arr_op_";

    /// The table with the builtin symbols, all of them placed in `parser`'s text, which holds nothing else.
    pub fn new(parser: &'a ParserBase) -> Self {
        let node = parser.root();
        let mut table = Self::empty(node);
        table.register_builtins(node);
        table
    }

    pub fn resolve_auto_type(&self, scope: ScopeId, decl: Declarator<'a>) -> NodeResult<'a, ClsId> {
        let mut err: Option<AstNodeException<'a>> = None;
        let node = decl.child_last();
        let assign = AssignStmt::from(node);

        let expr = assign.expr();
        if expr.is_valid() {
            let value = self.expr_type_analysis(scope, expr.child_first(), false).unwrap_into(&mut err).type_;
            return NodeResult { value, err };
        }

        let mut list = InitializerList::from(node);
        if !list.is_valid() {
            list = assign.initializer_list();
        }

        if list.is_valid() {
            let init = Initializer::from(list.child_first());
            if init.child_first().type_() == NodeType::InitializerList {
                err = Some(AstNodeException::new(
                    init.child_first(),
                    Diag::AutoTypeNestedInitializer,
                    &[decl.identifier().str()],
                ));
            } else if init.next().is_valid() {
                err = Some(AstNodeException::new(
                    init.next(),
                    Diag::AutoTypeMultipleExpressions,
                    &[decl.identifier().str()],
                ));
            } else {
                let expr = Expr::from(init.child_first());
                let value = self.expr_type_analysis(scope, expr.child_first(), false).unwrap_into(&mut err).type_;
                return NodeResult { value, err };
            }
        }

        NodeResult { value: self.root_class(Self::ERR_SYMBOL), err }
    }

    /// The name of a template instance: what is put after the template's name, and the arguments as people read them
    /// (after a leading ", ").
    pub fn mangle_identifier(
        &self,
        args: TemplateArgList<'a>,
        list: TemplateParamList<'a>,
        scope: ScopeId,
    ) -> NodeResult<'a, StringPair> {
        let mut param = Expr::from(list.child_first());

        let mut err: Option<AstNodeException<'a>> = None;

        let mut result = StringPair::default();
        for arg in args.children_range() {
            let arg = TemplateArg::from(arg);
            debug_assert!(arg.is_valid());
            if !param.is_valid() {
                err = Some(AstNodeException::new(list, Diag::TemplateMissingArgument, &[arg.type_().str()]));
            } else if arg.front() == TokenType::Typename {
                if param.child_count() != 1 || param.child_first().type_() != NodeType::LocalVar {
                    err = Some(AstNodeException::new(param, Diag::TemplateInvalidArg, &[arg.type_().str()]));
                } else {
                    let type_id = LocalVar::from(param.child_first()).identifier();
                    let mut type_ = scope.lookup_class_base(self, type_id);
                    if let Some(template_data) = self.cls(type_).template_data {
                        let list_nested = type_id.template_params();
                        if !list_nested.is_valid() {
                            err = Some(AstNodeException::new(
                                type_id,
                                Diag::TemplateMissingParametersForType,
                                &[type_id.str()],
                            ));
                        } else {
                            // Recursive.
                            let inst = self.tmp_cls(template_data).lookup_inst(list_nested, scope, self);
                            type_ = inst.first;
                            if inst.err.is_some() {
                                err = inst.err;
                            }
                        }
                    }
                    let type_ = self.cls(type_);
                    if type_.is_error {
                        err = Some(AstNodeException::new(param, Diag::UnknownIdentifier, &[type_id.str()]));
                    } else {
                        result.str += &format!("T{}", type_.identifier);
                        result.str_debug += &format!(", {}", type_.identifier);
                    }
                }
            } else {
                let expr_result = self.expr_type_analysis(scope, param.child_first(), false).unwrap_into(&mut err);
                if !expr_result.is_constexpr() {
                    err = Some(AstNodeException::new(param, Diag::TemplateParameterNotConstexpr, &[]));
                }
                let val = expr_result.value.comp_as::<i32>(0);
                // Replace minus sign by underscore.
                if arg.type_().str() == "bool" {
                    result.str += if val != 0 { "Ttrue" } else { "Tfalse" };
                } else {
                    result.str += &format!("T{}{}", if val < 0 { "_" } else { "" }, val.wrapping_abs());
                }
                result.str_debug += &format!(", {val}");
            }
            param = Expr::from(param.next());
        }
        NodeResult { value: result, err }
    }

    // `mangle_identifier(const SymbolFunctionTemplate &, ...)` is in symbol_template.cc.

    /// The expression as text, with the constants' values in place of their names. `node_count` counts the nodes
    /// written. `allow_compilation_constant` is false by default.
    pub fn expr_to_string(
        &self,
        scope: ScopeId,
        start: Node<'a>,
        node_count: &mut i32,
        allow_compilation_constant: bool,
    ) -> NodeResult<'a, String> {
        let expr_type = if allow_compilation_constant { "static branch condition" } else { "constant expression" };
        let fail = |node: Node<'a>, diag: Diag, params: &[&str]| NodeResult {
            value: "0".to_string(),
            err: Some(AstNodeException::new(node, diag, params)),
        };
        let mut expr_str = String::new();
        let mut child = start;
        while child.is_valid() {
            match child.type_() {
                NodeType::LocalVar => {
                    let mut var = scope.lookup_variable(self, LocalVar::from(child).identifier());
                    // Resolve member access.
                    let mut next = child.next();
                    while next.type_() == NodeType::Op && next.front() == '.' {
                        child = next.next();

                        if child.type_() == NodeType::LocalVar {
                            let type_ = self.var(var).type_.scope();
                            var = type_.lookup_variable(self, LocalVar::from(child).identifier());
                        } else if child.type_() == NodeType::FuncCall {
                            return fail(child, Diag::ExprCannotContainFunctionCalls, &[expr_type]);
                        } else {
                            return fail(child, Diag::UnsupportedSymbolInExpr, &[child.str(), expr_type]);
                        }
                        next = child.next();
                    }

                    let var = self.var(var);
                    if var.is_error {
                        return fail(child, Diag::UnknownVariable, &[child.str()]);
                    }

                    if allow_compilation_constant && var.is_compilation_const {
                        // Compilation constants are in global namespace.
                        expr_str += "SRT_CONSTANT_";
                        expr_str += &var.identifier;
                    } else if !var.is_constexpr {
                        return fail(child, Diag::NonConstVariableInExpr, &[expr_type]);
                    } else {
                        expr_str += &var.value_str();
                    }
                    *node_count += 1;
                }
                NodeType::FuncCall => return fail(child, Diag::ExprCannotContainFunctionCalls, &[expr_type]),
                NodeType::ExprSub => {
                    let sub_start = ExprSub::from(child).expr().child_first();
                    let sub = self.expr_to_string(scope, sub_start, node_count, false);
                    expr_str += "(";
                    expr_str += &sub.value;
                    expr_str += ")";
                    *node_count += 1;
                    if sub.err.is_some() {
                        return NodeResult { value: "0".to_string(), err: sub.err };
                    }
                }
                NodeType::Op | NodeType::NumConst => {
                    expr_str += child.str();
                    // WORKAROUND: The runtime shader preprocessor has a bug which mangles operators that are next to
                    // each others.
                    expr_str += " ";
                    *node_count += 1;
                }
                _ => return fail(child, Diag::UnsupportedSymbolInExpr, &[child.str(), expr_type]),
            }
            child = child.next();
        }
        NodeResult { value: expr_str, err: None }
    }

    /// `root->lookup_class(id)`; the error class where the original has a null pointer.
    fn root_class(&self, id: &str) -> ClsId {
        let cls = self.scope(self.root).lookup_class_str(id);
        debug_assert!(cls.is_some(), "no builtin class {id}");
        cls.unwrap_or_default()
    }

    fn generate_vector(&mut self, tok: Token<'a>, t: &BuiltinVector, do_swizzle: bool) {
        let root = self.root;
        let base = self.cls(t.base);
        let (base_size, base_comp_len, base_is_std140) = (base.size, base.comp_len, base.is_std140_compatible);

        let mut sym = SymbolClass::new(root, tok, t.id, t.comp * base_size, t.align, t.cls_id);
        sym.is_std140_compatible = t.align >= 8 && t.id != "float3" && base_is_std140;
        sym.is_std430_compatible = sym.is_std140_compatible;
        sym.comp_len = (t.comp * i32::from(base_comp_len)) as i8;

        let cls = self.alloc_cls(sym);
        let root = self.scope_mut(root);
        root.classes.emplace(t.id, cls, tok.into());
        root.scopes.entry(t.id.to_string()).or_insert(cls.scope());

        let sub_op = SymbolFunction::new(cls.scope(), tok, t.base, Self::SUBSCRIPT_OPERATOR_ID, FunctionType::MEMBER);
        let sub_op = self.alloc_fun(sub_op);
        let sym = self.cls_mut(cls);
        sym.operator_subscript = Some(sub_op);
        sym.functions.emplace(Self::SUBSCRIPT_OPERATOR_ID, sub_op, tok.into());

        if do_swizzle {
            for (xyzw, rgba) in SWIZZLE_XYZW.iter().zip(&SWIZZLE_RGBA).take(t.comp as usize) {
                for letter in [xyzw, rgba] {
                    let id = letter.to_string();
                    let var = self.alloc_var(SymbolVariable::new(cls.scope(), t.base, tok, &id));
                    self.cls_mut(cls).variables.emplace(&id, var, tok.into());
                }
            }
        }
    }

    fn builtin_function_decl(
        &mut self,
        tok: Token<'a>,
        func: &BuiltinFunc,
        allow_vector_promotion: bool,
        is_constexpr: bool,
    ) {
        let root = self.root;
        let mut sym = SymbolFunction::new(root, tok, func.return_type, &func.id, FunctionType::GLOBAL);
        sym.is_error = func.id == Self::ERR_SYMBOL;
        sym.allow_vector_promotion = allow_vector_promotion;
        sym.is_constexpr = is_constexpr;
        sym.is_builtin = true;
        sym.reserve_arguments(func.arg_types.len());
        for arg in &func.arg_types {
            sym.add_argument(true, *arg, Expr::default());
        }
        let sym = self.alloc_fun(sym);
        root.function_emplace(self, sym, true);
    }

    fn register_builtins(&mut self, node: LocalScope<'a>) {
        use builtin::ClassId;

        let tok = node.back();
        let root = self.root;

        let basic_types: [(&str, i32, i32, ClassId); 13] = [
            (Self::ERR_SYMBOL, 1, 1, ClassId::INVALID),
            ("char", 1, 1, ClassId::CHAR_T),
            ("short", 2, 2, ClassId::SHORT_T),
            ("int", 4, 4, ClassId::INT_T),
            ("uchar", 1, 1, ClassId::UCHAR_T),
            ("ushort", 2, 2, ClassId::USHORT_T),
            ("uint", 4, 4, ClassId::UINT_T),
            ("half", 2, 2, ClassId::HALF_T),
            ("float", 4, 4, ClassId::FLOAT_T),
            ("bool", 1, 1, ClassId::BOOL_T),
            ("bool32_t", 4, 4, ClassId::BOOL_T),
            ("string_t", 4, 4, ClassId::UINT_T),
            ("TextureWriteFormat", 4, 4, ClassId::INT_T),
        ];

        for (id, size, align, class_id) in basic_types {
            let mut sym = SymbolClass::new(root, tok, id, size, align, class_id);
            sym.is_std140_compatible = align == 4;
            sym.is_std430_compatible = align == 4;
            sym.comp_len = 1;
            sym.is_error = id == Self::ERR_SYMBOL;
            let cls = self.alloc_cls(sym);
            self.scope_mut(root).classes.emplace(id, cls, tok.into());
        }

        self.err_cls = self.root_class(Self::ERR_SYMBOL);

        self.char_cls = self.root_class("char");
        self.short_cls = self.root_class("short");
        self.int_cls = self.root_class("int");
        self.uchar_cls = self.root_class("uchar");
        self.ushort_cls = self.root_class("ushort");
        self.uint_cls = self.root_class("uint");
        self.half_cls = self.root_class("half");
        self.float_cls = self.root_class("float");
        self.bool_cls = self.root_class("bool");
        self.bool32_t_cls = self.root_class("bool32_t");

        let special_types: [(&str, i32); 62] = [
            (Self::ERR_SYMBOL, 1),
            // Only for function return type.
            ("void", 1),
            ("samplerBuffer", 0),
            ("sampler1D", 0),
            ("sampler2D", 0),
            ("sampler3D", 0),
            ("isamplerBuffer", 0),
            ("isampler1D", 0),
            ("isampler2D", 0),
            ("isampler3D", 0),
            ("usamplerBuffer", 0),
            ("usampler1D", 0),
            ("usampler2D", 0),
            ("usampler3D", 0),
            ("sampler1DArray", 0),
            ("sampler2DArray", 0),
            ("isampler1DArray", 0),
            ("isampler2DArray", 0),
            ("usampler1DArray", 0),
            ("usampler2DArray", 0),
            ("samplerCube", 0),
            ("isamplerCube", 0),
            ("usamplerCube", 0),
            ("samplerCubeArray", 0),
            ("isamplerCubeArray", 0),
            ("usamplerCubeArray", 0),
            ("usampler1DAtomic", 0),
            ("usampler2DAtomic", 0),
            ("usampler2DArrayAtomic", 0),
            ("usampler3DAtomic", 0),
            ("isampler1DAtomic", 0),
            ("isampler2DAtomic", 0),
            ("isampler2DArrayAtomic", 0),
            ("isampler3DAtomic", 0),
            ("sampler2DDepth", 0),
            ("sampler2DArrayDepth", 0),
            ("samplerCubeDepth", 0),
            ("samplerCubeArrayDepth", 0),
            ("image1D", 0),
            ("image2D", 0),
            ("image3D", 0),
            ("iimage1D", 0),
            ("iimage2D", 0),
            ("iimage3D", 0),
            ("uimage1D", 0),
            ("uimage2D", 0),
            ("uimage3D", 0),
            ("image1DArray", 0),
            ("image2DArray", 0),
            ("iimage1DArray", 0),
            ("iimage2DArray", 0),
            ("uimage1DArray", 0),
            ("uimage2DArray", 0),
            ("iimage2DAtomic", 0),
            ("iimage3DAtomic", 0),
            ("uimage2DAtomic", 0),
            ("uimage3DAtomic", 0),
            ("iimage2DArrayAtomic", 0),
            ("uimage2DArrayAtomic", 0),
            ("rayQuery", 0),
            ("accelerationStructure", 0),
            // Only for compatibility. To be removed.
            ("ShaderCreateInfo", 1),
        ];

        for (id, size) in special_types {
            let mut sym = SymbolClass::new(root, tok, id, size, 1, ClassId::INVALID);
            sym.is_error = id == Self::ERR_SYMBOL;
            sym.is_opaque = true;
            let cls = self.alloc_cls(sym);
            self.scope_mut(root).classes.emplace(id, cls, tok.into());
        }

        self.str_cls = self.root_class("string_t");
        self.void_cls = self.root_class("void");

        let vec = |id, base, comp, align, cls_id| BuiltinVector { id, base, comp, align, cls_id };

        let vectors = [
            vec("float2", self.float_cls, 2, 8, ClassId::FLOAT2_T),
            vec("float3", self.float_cls, 3, 16, ClassId::FLOAT3_T),
            vec("float4", self.float_cls, 4, 16, ClassId::FLOAT4_T),
            vec("half2", self.half_cls, 2, 4, ClassId::HALF2_T),
            vec("half3", self.half_cls, 3, 8, ClassId::HALF3_T),
            vec("half4", self.half_cls, 4, 8, ClassId::HALF4_T),
            vec("char2", self.char_cls, 2, 2, ClassId::CHAR2_T),
            vec("char3", self.char_cls, 3, 3, ClassId::CHAR3_T),
            vec("char4", self.char_cls, 4, 4, ClassId::CHAR4_T),
            vec("uchar2", self.uchar_cls, 2, 2, ClassId::UCHAR2_T),
            vec("uchar3", self.uchar_cls, 3, 3, ClassId::UCHAR3_T),
            vec("uchar4", self.uchar_cls, 4, 4, ClassId::UCHAR4_T),
            vec("short2", self.short_cls, 2, 4, ClassId::SHORT2_T),
            vec("short3", self.short_cls, 3, 6, ClassId::SHORT3_T),
            vec("short4", self.short_cls, 4, 8, ClassId::SHORT4_T),
            vec("ushort2", self.ushort_cls, 2, 4, ClassId::USHORT2_T),
            vec("ushort3", self.ushort_cls, 3, 6, ClassId::USHORT3_T),
            vec("ushort4", self.ushort_cls, 4, 8, ClassId::USHORT4_T),
            vec("int2", self.int_cls, 2, 8, ClassId::INT2_T),
            vec("int3", self.int_cls, 3, 16, ClassId::INT3_T),
            vec("int4", self.int_cls, 4, 16, ClassId::INT4_T),
            vec("uint2", self.uint_cls, 2, 8, ClassId::UINT2_T),
            vec("uint3", self.uint_cls, 3, 16, ClassId::UINT3_T),
            vec("uint4", self.uint_cls, 4, 16, ClassId::UINT4_T),
            vec("bool2", self.bool_cls, 2, 2, ClassId::BOOL2_T),
            vec("bool3", self.bool_cls, 3, 3, ClassId::BOOL3_T),
            vec("bool4", self.bool_cls, 4, 4, ClassId::BOOL4_T),
            vec("packed_float2", self.float_cls, 2, 8, ClassId::FLOAT2_T),
            vec("packed_float3", self.float_cls, 3, 16, ClassId::FLOAT3_T),
            vec("packed_float4", self.float_cls, 4, 16, ClassId::FLOAT4_T),
            vec("packed_int2", self.int_cls, 2, 8, ClassId::INT2_T),
            vec("packed_int3", self.int_cls, 3, 16, ClassId::INT3_T),
            vec("packed_int4", self.int_cls, 4, 16, ClassId::INT4_T),
        ];

        for t in &vectors {
            self.generate_vector(tok, t, true);
        }

        // Fast lookup cache.
        self.char2_cls = self.root_class("char2");
        self.short2_cls = self.root_class("short2");
        self.int2_cls = self.root_class("int2");
        self.uchar2_cls = self.root_class("uchar2");
        self.ushort2_cls = self.root_class("ushort2");
        self.uint2_cls = self.root_class("uint2");
        self.half2_cls = self.root_class("half2");
        self.char3_cls = self.root_class("char3");
        self.short3_cls = self.root_class("short3");
        self.int3_cls = self.root_class("int3");
        self.uchar3_cls = self.root_class("uchar3");
        self.ushort3_cls = self.root_class("ushort3");
        self.uint3_cls = self.root_class("uint3");
        self.half3_cls = self.root_class("half3");
        self.char4_cls = self.root_class("char4");
        self.short4_cls = self.root_class("short4");
        self.int4_cls = self.root_class("int4");
        self.uchar4_cls = self.root_class("uchar4");
        self.ushort4_cls = self.root_class("ushort4");
        self.uint4_cls = self.root_class("uint4");
        self.half4_cls = self.root_class("half4");
        self.float2_cls = self.root_class("float2");
        self.float3_cls = self.root_class("float3");
        self.float4_cls = self.root_class("float4");
        self.packed_float2_cls = self.root_class("packed_float2");
        self.packed_float3_cls = self.root_class("packed_float3");
        self.packed_float4_cls = self.root_class("packed_float4");
        self.bool2_cls = self.root_class("bool2");
        self.bool3_cls = self.root_class("bool3");
        self.bool4_cls = self.root_class("bool4");

        let matrices = [
            vec("float2x2", self.float2_cls, 2, 16, ClassId::FLOAT2X2_T),
            vec("float2x3", self.float3_cls, 2, 16, ClassId::FLOAT2X3_T),
            vec("float2x4", self.float4_cls, 2, 16, ClassId::FLOAT2X4_T),
            vec("float3x2", self.float2_cls, 3, 16, ClassId::FLOAT3X2_T),
            vec("float3x3", self.float3_cls, 3, 16, ClassId::FLOAT3X3_T),
            vec("float3x4", self.float4_cls, 3, 16, ClassId::FLOAT3X4_T),
            vec("float4x2", self.float2_cls, 4, 16, ClassId::FLOAT4X2_T),
            vec("float4x3", self.float3_cls, 4, 16, ClassId::FLOAT4X3_T),
            vec("float4x4", self.float4_cls, 4, 16, ClassId::FLOAT4X4_T),
        ];

        for t in &matrices {
            self.generate_vector(tok, t, false);
        }

        self.float2x2_cls = self.root_class("float2x2");
        self.float2x3_cls = self.root_class("float2x3");
        self.float2x4_cls = self.root_class("float2x4");
        self.float3x2_cls = self.root_class("float3x2");
        self.float3x3_cls = self.root_class("float3x3");
        self.float3x4_cls = self.root_class("float3x4");
        self.float4x2_cls = self.root_class("float4x2");
        self.float4x3_cls = self.root_class("float4x3");
        self.float4x4_cls = self.root_class("float4x4");

        // Aliases.
        let (int_cls, uint_cls) = (self.int_cls, self.uint_cls);
        self.scope_mut(root).classes.emplace("int32_t", int_cls, tok.into());
        self.scope_mut(root).classes.emplace("uint32_t", uint_cls, tok.into());

        // Swizzle Generation.
        // We do this in a separate loop because a swizzle on a float2 (like `.xxxx`) might require float4 to already
        // be registered in `classes` of the root.
        for t in &vectors {
            let type_ = self.root_class(t.id);
            // Generate combinations for vec2, vec3, and vec4 variants.
            for len in 2..=4 {
                // e.g., "float" + "3" = "float3".
                let return_type = self.root_class(&format!("{}{len}", self.cls(t.base).identifier));
                let mut swizzles = Vec::new();
                for letters in [SWIZZLE_XYZW, SWIZZLE_RGBA] {
                    let letters: Vec<char> = letters.into_iter().take(t.comp as usize).collect();
                    generate_swizzles("", len, &letters, &mut swizzles);
                }
                for id in &swizzles {
                    let var = self.alloc_var(SymbolVariable::new(type_.scope(), return_type, tok, id));
                    let fun = SymbolFunction::new(type_.scope(), tok, return_type, id, FunctionType::MEMBER);
                    let fun = self.alloc_fun(fun);
                    let type_ = self.cls_mut(type_);
                    type_.variables.emplace(id, var, tok.into());
                    type_.functions.emplace(id, fun, tok.into());
                }
            }
        }

        // Builtin functions.
        for f in &self.generate_all_builtin_functions() {
            self.builtin_function_decl(tok, f, false, false);
        }

        for f in &self.generate_all_builtin_constexpr_functions() {
            self.builtin_function_decl(tok, f, false, true);
        }

        let builtin_types = self.generate_builtin_types();

        for f in &self.generate_all_constructors(&builtin_types) {
            self.builtin_function_decl(tok, f, true, true);
        }

        self.image_formats = IMAGE_FORMATS.iter().zip(0..).map(|(name, i)| (i, name.to_string())).collect();

        for (id, type_, is_constexpr, value) in self.builtin_constants() {
            let type_ = self.root_class(type_);
            let mut sym = SymbolVariable::new(root, type_, tok, &id);
            sym.is_error = id == Self::ERR_SYMBOL;
            sym.is_static = is_constexpr;
            sym.is_constexpr = is_constexpr;
            sym.value = value;
            let sym = self.alloc_var(sym);
            self.scope_mut(root).variables.emplace(&id, sym, tok.into());
        }

        let root = self.scope(root);
        let err_var = root.lookup_variable_str(Self::ERR_SYMBOL);
        let err_func = root.lookup_function_str(Self::ERR_SYMBOL);
        debug_assert!(err_var.is_some() && err_func.is_some());
        self.err_var = err_var.unwrap_or_default();
        self.err_func = err_func.unwrap_or_default();
    }

    /// `consts` of `register_builtins`: name, type, whether it is a `constexpr`, value.
    // The digits are the original's.
    #[allow(clippy::approx_constant, clippy::excessive_precision)]
    fn builtin_constants(&self) -> Vec<(String, &'static str, bool, ConstexprValue)> {
        let constexpr_error = || ConstexprValue::from(0);
        let zero = || ConstexprValue::from(0);
        let float = |value: f32| ConstexprValue::from(value);

        let mut consts: Vec<(String, &'static str, bool, ConstexprValue)> = [
            // Error variable symbol.
            (Self::ERR_SYMBOL, Self::ERR_SYMBOL, false, constexpr_error()),
            ("true", "bool", true, ConstexprValue::from(true)),
            ("false", "bool", true, ConstexprValue::from(false)),
            // WORKAROUND: Should become an entry point argument.
            ("gl_FragStencilRefARB", "uint", false, constexpr_error()),
            ("gpu_RayFlagsNone", "uint", false, zero()),
            ("gpu_RayFlagsOpaque", "uint", false, zero()),
            ("gpu_RayFlagsNoOpaque", "uint", false, zero()),
            ("gpu_RayFlagsTerminateOnFirstHit", "uint", false, zero()),
            ("gpu_RayFlagsSkipClosestHitShader", "uint", false, zero()),
            ("gpu_RayFlagsCullBackFacingTriangles", "uint", false, zero()),
            ("gpu_RayFlagsCullFrontFacingTriangles", "uint", false, zero()),
            ("gpu_RayFlagsCullOpaque", "uint", false, zero()),
            ("gpu_RayFlagsCullNoOpaque", "uint", false, zero()),
            ("gpu_RayQueryCommittedIntersectionNone", "uint", false, zero()),
            ("gpu_RayQueryCommittedIntersectionTriangle", "uint", false, zero()),
            ("gpu_RayQueryCommittedIntersectionGenerated", "uint", false, zero()),
            ("gpu_RayQueryCandidateIntersectionTriangle", "uint", false, zero()),
            ("gpu_RayQueryCandidateIntersectionAABB", "uint", false, zero()),
            ("FLT_MAX", "float", true, float(f32::from_bits(0x7F7F_FFFF))),
            ("FLT_MIN", "float", true, float(f32::from_bits(0x0080_0000))),
            ("FLT_EPSILON", "float", true, float(1.192092896e-07)),
            ("SHRT_MAX", "int", true, ConstexprValue::from(0x0000_7FFF_i32)),
            ("INT_MAX", "int", true, ConstexprValue::from(0x7FFF_FFFF_i32)),
            ("USHRT_MAX", "uint", true, ConstexprValue::from(0x0000_FFFF_u32)),
            ("UINT_MAX", "uint", true, ConstexprValue::from(0xFFFF_FFFF_u32)),
            ("NAN_FLT", "float", true, float(f32::from_bits(0x7FC0_0000))),
            ("FLT_11_MAX", "float", false, zero()),
            ("FLT_10_MAX", "float", false, zero()),
            ("FLT_11_11_10_MAX", "float3", false, zero()),
            ("M_PI", "float", true, float(3.14159265358979323846)),
            ("M_TAU", "float", true, float(6.28318530717958647692)),
            ("M_PI_2", "float", true, float(1.57079632679489661923)),
            ("M_PI_4", "float", true, float(0.78539816339744830962)),
            ("M_SQRT2", "float", true, float(1.41421356237309504880)),
            ("M_SQRT1_2", "float", true, float(0.70710678118654752440)),
            ("M_SQRT3", "float", true, float(1.73205080756887729352)),
            ("M_SQRT1_3", "float", true, float(0.57735026918962576450)),
            ("M_1_PI", "float", true, float(0.318309886183790671538)),
            ("M_E", "float", true, float(2.7182818284590452354)),
            ("M_LOG2E", "float", true, float(1.4426950408889634074)),
            ("M_LOG10E", "float", true, float(0.43429448190325182765)),
            ("M_LN2", "float", true, float(0.69314718055994530942)),
            ("M_LN10", "float", true, float(2.30258509299404568402)),
        ]
        .into_iter()
        .map(|(id, type_, is_constexpr, value)| (id.to_string(), type_, is_constexpr, value))
        .collect();

        for (value, name) in &self.image_formats {
            consts.push((name.clone(), "int", true, ConstexprValue::from(*value)));
        }
        consts
    }

    pub fn get_literal_type(&self, lit: &str) -> ClsId {
        if lit == "true" || lit == "false" {
            return self.bool_cls;
        }

        // Convert to lowercase helper for easier suffix matching.
        let str = lit.to_ascii_lowercase();

        let is_hex = str.starts_with("0x");

        let has_decimal = str.contains('.');
        let has_exponent = !is_hex && str.contains('e');
        let has_float_suffix = !is_hex && str.ends_with('f');

        if has_decimal || has_exponent || has_float_suffix {
            return self.float_cls;
        }
        if str.ends_with('u') {
            return self.uint_cls;
        }
        self.int_cls
    }

    /// `ctor_conversion` is false by default.
    pub fn get_conversion_rank(&self, from: ClsId, to: ClsId, ctor_conversion: bool) -> MatchRank {
        if from == to {
            return MatchRank::Exact;
        }

        let (from, to) = (self.cls(from), self.cls(to));

        if !from.is_builtin() {
            return MatchRank::None;
        }

        // Casting enum or packed types of the underlying type matches.
        if from.builtin_class == to.builtin_class {
            return if from.is_enum { MatchRank::Promotion } else { MatchRank::Conversion };
        }

        let from_raw = from.builtin_class.0;
        let to_raw = to.builtin_class.0;

        // Masking with LEN_MASK leaves the component length only.
        let from_len = from_raw & builtin::LEN_MASK;
        let to_len = to_raw & builtin::LEN_MASK;
        // Check standard GLSL compatible convertible base types (int <-> uint <-> float).
        let both_numeric = (from_raw & builtin::FLAG_NUMERIC) != 0 && (to_raw & builtin::FLAG_NUMERIC) != 0;
        // Require both the family (Integer vs Float) and the signedness to match exactly.
        let promote_mask = builtin::FLAG_INTEGER | builtin::FLAG_SIGN;
        let is_promotion = (from_raw & promote_mask) == (to_raw & promote_mask);

        if from_len == to_len {
            if from_len == 1 && (both_numeric || ctor_conversion) {
                // Scalar conversion.
                return if is_promotion { MatchRank::Promotion } else { MatchRank::Conversion };
            }
            if ctor_conversion {
                // Vector conversion.
                return MatchRank::Conversion;
            }
        }

        MatchRank::None
    }

    /// Generates every single legal BSL builtin function dynamically.
    fn generate_all_builtin_functions(&self) -> Vec<BuiltinFunc> {
        let (void_cls, bool_cls, int_cls, uint_cls, float_cls) =
            (self.void_cls, self.bool_cls, self.int_cls, self.uint_cls, self.float_cls);
        let (float2_cls, float3_cls, float4_cls) = (self.float2_cls, self.float3_cls, self.float4_cls);
        let int2_cls = self.int2_cls;

        let mut f = BuiltinFuncs::default();
        // Start with the error symbol.
        f.add(self.err_cls, Self::ERR_SYMBOL, &[]);

        // Special functions.
        f.add(uint_cls, "print_data", &[uint_cls, self.str_cls]);
        f.add(uint_cls, "print_start", &[uint_cls]);
        f.add(void_cls, "static_assert", &[bool_cls]);

        // Type definition vectors for vectorized generation.
        let f_types = [float_cls, float2_cls, float3_cls, float4_cls];
        let i_types = [int_cls, int2_cls, self.int3_cls, self.int4_cls];
        let u_types = [uint_cls, self.uint2_cls, self.uint3_cls, self.uint4_cls];
        let b_types = [bool_cls, self.bool2_cls, self.bool3_cls, self.bool4_cls];

        for type_ in [f_types, i_types, u_types].into_iter().flatten() {
            f.add(bool_cls, "in_range_inclusive", &[type_, type_, type_]);
            f.add(bool_cls, "in_range_exclusive", &[type_, type_, type_]);
        }

        for sampler_t in [
            "sampler2DDepth",
            "sampler2D",
            "isampler2D",
            "usampler2D",
            // Three dimensions; also tested with an `int2`.
            "sampler2DArray",
            "isampler2DArray",
            "usampler2DArray",
            "sampler3D",
            "isampler3D",
            "usampler3D",
            "isampler3DAtomic",
            "usampler3DAtomic",
            "isampler2DArrayAtomic",
            "usampler2DArrayAtomic",
        ] {
            f.add(bool_cls, "in_texture_range", &[int2_cls, self.root_class(sampler_t)]);
        }

        for image_t in [
            "iimage1DArray",
            "uimage1DArray",
            "image2D",
            "iimage2D",
            "uimage2D",
            "iimage2DAtomic",
            "uimage2DAtomic",
            // Three dimensions; also tested with an `int2`.
            "image2DArray",
            "iimage2DArray",
            "uimage2DArray",
            "image3D",
            "iimage3D",
            "uimage3D",
            "iimage3DAtomic",
            "uimage3DAtomic",
            "iimage2DArrayAtomic",
            "uimage2DArrayAtomic",
        ] {
            f.add(bool_cls, "in_image_range", &[int2_cls, self.root_class(image_t)]);
        }

        // There are many other overloads but we don't use them currently.
        f.add(uint_cls, "simd_broadcast_first", &[uint_cls]);
        f.add(uint_cls, "simd_min", &[uint_cls]);
        f.add(uint_cls, "simd_max", &[uint_cls]);
        f.add(uint_cls, "simd_or", &[uint_cls]);

        for name in [
            "radians", "degrees", "sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "asinh",
            "acosh", "atanh", // For C++ compat. Do something about it. Doesn't belong here.
            "sinf", "cosf", "tanf", "atanf",
        ] {
            f.add_unary(name, &f_types);
        }
        // 2-argument atan(y, x).
        f.add_binary("atan", &f_types);

        for name in ["EXPECT_EQ", "EXPECT_NE", "EXPECT_LE", "EXPECT_LT", "EXPECT_GE", "EXPECT_GT"] {
            f.add_binary(name, &f_types);
            f.add_binary(name, &i_types);
            f.add_binary(name, &u_types);
            f.add_binary(name, &[self.char_cls, self.uchar_cls]);
        }
        f.add_unary("EXPECT_TRUE", &b_types);
        f.add_unary("EXPECT_FALSE", &b_types);
        f.add_ternary("EXPECT_NEAR", &f_types);
        f.add_vec_vec_scalar_ternary("EXPECT_NEAR", &f_types);

        for name in [
            "exp",
            "log",
            "exp2",
            "log2",
            "sqrt",
            "inversesqrt",
            // For C++ compat. Do something about it. Doesn't belong here.
            "expf",
            "sqrtf",
        ] {
            f.add_unary(name, &f_types);
        }
        f.add_binary("pow", &f_types);

        for name in [
            "floor",
            "trunc",
            "round",
            "roundEven",
            "ceil",
            "fract",
            "saturate",
            // For C++ compat. Do something about it. Doesn't belong here.
            "floorf",
            "ceilf",
        ] {
            f.add_unary(name, &f_types);
        }

        for (f_type, b_type) in f_types.into_iter().zip(b_types) {
            f.add(b_type, "isnan", &[f_type]);
            f.add(b_type, "isinf", &[f_type]);
        }

        f.add_unary("abs", &f_types);
        f.add_unary("abs", &i_types);

        f.add_unary("sign", &f_types);
        f.add_unary("sign", &i_types);

        f.add_binary("mod", &f_types);
        f.add_binary("modf", &f_types);
        f.add_vec_scalar_binary("mod", &f_types);

        for tlist in [&f_types, &i_types, &u_types] {
            f.add_binary("min", tlist);
            f.add_vec_scalar_binary("min", tlist);
            f.add_binary("max", tlist);
            f.add_vec_scalar_binary("max", tlist);
            f.add_ternary("clamp", tlist);
            f.add_vec_scalar_scalar_ternary("clamp", tlist);
        }

        f.add_ternary("mix", &f_types);
        f.add_vec_vec_scalar_ternary("mix", &f_types);
        for (f_type, b_type) in f_types.into_iter().zip(b_types) {
            f.add(f_type, "mix", &[f_type, f_type, b_type]);
            f.add(f_type, "select", &[f_type, f_type, b_type]);
        }

        f.add_binary("step", &f_types);
        f.add_scalar_vec_binary("step", &f_types);
        f.add_ternary("smoothstep", &f_types);
        f.add_scalar_scalar_vec_ternary("smoothstep", &f_types);

        f.add_ternary("fma", &f_types);

        // Matrix conversion functions.
        f.add(self.float2x2_cls, "to_float2x2", &[self.float3x3_cls]);
        f.add(self.float2x2_cls, "to_float2x2", &[self.float4x4_cls]);
        f.add(self.float3x3_cls, "to_float3x3", &[self.float4x4_cls]);
        f.add(self.float3x3_cls, "to_float3x3", &[self.float2x2_cls]);
        f.add(self.float4x4_cls, "to_float4x4", &[self.float2x2_cls]);
        f.add(self.float4x4_cls, "to_float4x4", &[self.float3x3_cls]);
        f.add(self.float3x3_cls, "to_float3x3", &[self.float3x4_cls]);

        f.add(uint_cls, "packUnorm2x16", &[float2_cls]);
        f.add(uint_cls, "packSnorm2x16", &[float2_cls]);
        f.add(uint_cls, "packUnorm4x8", &[float4_cls]);
        f.add(uint_cls, "packSnorm4x8", &[float4_cls]);
        f.add(uint_cls, "packHalf2x16", &[float2_cls]);

        f.add(float2_cls, "unpackUnorm2x16", &[uint_cls]);
        f.add(float2_cls, "unpackSnorm2x16", &[uint_cls]);
        f.add(float4_cls, "unpackUnorm4x8", &[uint_cls]);
        f.add(float4_cls, "unpackSnorm4x8", &[uint_cls]);
        f.add(float2_cls, "unpackHalf2x16", &[uint_cls]);

        for t in f_types.into_iter().skip(1) {
            f.add(float_cls, "length", &[t]);
            f.add(float_cls, "distance", &[t, t]);
            f.add(float_cls, "dot", &[t, t]);
            f.add(t, "normalize", &[t]);
            f.add(t, "faceforward", &[t, t, t]);
            f.add(t, "reflect", &[t, t]);
            f.add(t, "refract", &[t, t, float_cls]);
        }
        f.add(float3_cls, "cross", &[float3_cls, float3_cls]);

        let square_mats = [self.float2x2_cls, self.float3x3_cls, self.float4x4_cls];
        let other_mats = [
            self.float2x3_cls,
            self.float2x4_cls,
            self.float3x2_cls,
            self.float3x4_cls,
            self.float4x2_cls,
            self.float4x3_cls,
        ];

        for m in square_mats.into_iter().chain(other_mats) {
            f.add(m, "transpose", &[m]);
        }

        for m in square_mats {
            f.add(float_cls, "determinant", &[m]);
            f.add(m, "inverse", &[m]);
        }

        for t in b_types.into_iter().skip(1) {
            f.add(bool_cls, "any", &[t]);
            f.add(bool_cls, "all", &[t]);
            f.add(t, "not", &[t]);
        }

        f.add_unary("bitfieldReverse", &i_types);
        f.add_unary("bitfieldReverse", &u_types);

        for (i_type, u_type) in i_types.into_iter().zip(u_types) {
            for input in [u_type, i_type] {
                f.add(i_type, "bitCount", &[input]);
                f.add(i_type, "findLSB", &[input]);
                f.add(i_type, "findMSB", &[input]);
            }
        }

        for t in i_types.into_iter().chain(u_types) {
            f.add(t, "bitfieldExtract", &[t, int_cls, int_cls]);
            f.add(t, "bitfieldInsert", &[t, t, int_cls, int_cls]);
        }

        for name in ["atomicAdd", "atomicMin", "atomicMax", "atomicAnd", "atomicOr", "atomicXor", "atomicExchange"] {
            f.add(int_cls, name, &[int_cls, int_cls]);
            f.add(uint_cls, name, &[uint_cls, uint_cls]);
        }
        f.add(int_cls, "atomicCompSwap", &[int_cls, int_cls, int_cls]);
        f.add(uint_cls, "atomicCompSwap", &[uint_cls, uint_cls, uint_cls]);

        for name in ["gpu_dfdx", "gpu_dfdy", "gpu_fwidth"] {
            f.add_unary(name, &f_types);
        }

        f.add(void_cls, "gpu_discard_fragment", &[]);
        f.add(void_cls, "barrier", &[]);
        f.add(void_cls, "assert", &[bool_cls]);

        let image_types = [(self.uint4_cls, "u"), (self.int4_cls, "i"), (float4_cls, "")];

        for (type_, prefix) in image_types {
            let sampler = self.root_class(&format!("{prefix}samplerBuffer"));
            f.add(type_, "texelFetch", &[sampler, int_cls]);
        }

        for (type_, prefix) in image_types {
            // Name, coordinate dimensions, derivative dimensions.
            let mut samplers: Vec<(&str, usize, usize)> = vec![
                ("sampler1D", 1, 1),
                ("sampler2D", 2, 2),
                ("sampler3D", 3, 3),
                ("samplerCube", 3, 3),
                ("sampler1DArray", 2, 1),
                ("sampler2DArray", 3, 2),
                ("samplerCubeArray", 4, 3),
            ];

            if prefix.is_empty() {
                samplers.push(("sampler2DDepth", 2, 2));
                samplers.push(("samplerCubeDepth", 3, 3));
                samplers.push(("sampler2DArrayDepth", 3, 2));
                samplers.push(("samplerCubeArrayDepth", 4, 3));
            } else {
                samplers.push(("sampler2DAtomic", 2, 2));
                samplers.push(("sampler3DAtomic", 3, 3));
                samplers.push(("sampler2DArrayAtomic", 3, 2));
            }

            for (sampler, coord_dim, deriv_dim) in samplers {
                let sampler = self.root_class(&format!("{prefix}{sampler}"));
                let coord_type = at(&f_types, coord_dim - 1);
                let icoord_type = at(&i_types, coord_dim - 1);
                let deriv_type = at(&f_types, deriv_dim - 1);

                f.add(type_, "texture", &[sampler, coord_type]);
                f.add(type_, "texture", &[sampler, coord_type, float_cls]); // Lod bias.
                f.add(type_, "textureLod", &[sampler, coord_type, float_cls]);
                f.add(type_, "textureGather", &[sampler, coord_type]);
                f.add(type_, "textureGather", &[sampler, coord_type, int_cls]);
                f.add(type_, "textureGrad", &[sampler, coord_type, deriv_type, deriv_type]);
                f.add(icoord_type, "textureSize", &[sampler, int_cls]);
                f.add(type_, "texelFetch", &[sampler, icoord_type, int_cls]);
                f.add(type_, "texelFetchExtend", &[sampler, icoord_type, int_cls]);
            }

            let mut images: Vec<(&str, usize)> = vec![("image2D", 2), ("image2DArray", 3), ("image3D", 3)];

            if !prefix.is_empty() {
                images.push(("image2DAtomic", 2));
                images.push(("image3DAtomic", 3));
                images.push(("image2DArrayAtomic", 3));
            }

            for (image_id, coord_dim) in images {
                let image = self.root_class(&format!("{prefix}{image_id}"));
                let coord_type = at(&i_types, coord_dim - 1);
                f.add(type_, "imageLoad", &[image, coord_type]);
                f.add(type_, "imageLoadFast", &[image, coord_type]);
                f.add(void_cls, "imageStore", &[image, coord_type, type_]);
                f.add(void_cls, "imageStoreFast", &[image, coord_type, type_]);
                f.add(coord_type, "imageSize", &[image]);
                f.add(void_cls, "imageFence", &[image]);

                if image_id.ends_with("Atomic") {
                    // The original has these two the wrong way round (`uimage` takes `int`); kept.
                    let scalar = if prefix == "u" { int_cls } else { uint_cls };
                    f.add(scalar, "imageAtomicAdd", &[image, coord_type, scalar]);
                    f.add(scalar, "imageAtomicMin", &[image, coord_type, scalar]);
                    f.add(scalar, "imageAtomicMax", &[image, coord_type, scalar]);
                    f.add(scalar, "imageAtomicAnd", &[image, coord_type, scalar]);
                    f.add(scalar, "imageAtomicOr", &[image, coord_type, scalar]);
                    f.add(scalar, "imageAtomicXor", &[image, coord_type, scalar]);
                    f.add(scalar, "imageAtomicExchange", &[image, coord_type, scalar]);
                    f.add(scalar, "imageAtomicCompSwap", &[image, coord_type, scalar, scalar]);
                }
            }
        }

        // Ray queries.
        let ray_query = self.root_class("rayQuery");
        let acceleration_structure = self.root_class("accelerationStructure");
        f.add(
            void_cls,
            "rayQueryInitialize",
            &[ray_query, acceleration_structure, uint_cls, uint_cls, float3_cls, float_cls, float3_cls, float_cls],
        );
        let committed = [ray_query, bool_cls];
        f.add(bool_cls, "rayQueryProceed", &[ray_query]);
        f.add(void_cls, "rayQueryTerminate", &[ray_query]);
        f.add(void_cls, "rayQueryGenerateIntersection", &[ray_query, float_cls]);
        f.add(void_cls, "rayQueryConfirmIntersection", &[ray_query]);
        f.add(uint_cls, "rayQueryGetIntersectionType", &committed);
        f.add(float_cls, "rayQueryGetRayTMin", &[ray_query]);
        f.add(float3_cls, "rayQueryGetWorldRayOrigin", &[ray_query]);
        f.add(float3_cls, "rayQueryGetWorldRayDirection", &[ray_query]);
        f.add(float_cls, "rayQueryGetIntersectionT", &committed);
        f.add(uint_cls, "rayQueryGetIntersectionInstanceId", &committed);
        f.add(uint_cls, "rayQueryGetIntersectionInstanceCustomIndex", &committed);
        f.add(uint_cls, "rayQueryGetIntersectionGeometryIndex", &committed);
        f.add(uint_cls, "rayQueryGetIntersectionPrimitiveIndex", &committed);
        f.add(float2_cls, "rayQueryGetIntersectionBarycentrics", &committed);
        f.add(bool_cls, "rayQueryGetIntersectionFrontFace", &committed);
        f.add(bool_cls, "rayQueryGetIntersectionCandidateAABBOpaque", &[ray_query]);
        f.add(float3_cls, "rayQueryGetIntersectionObjectRayDirection", &committed);
        f.add(float3_cls, "rayQueryGetIntersectionObjectRayOrigin", &committed);
        f.add(self.float4x3_cls, "rayQueryGetIntersectionObjectToWorld", &committed);
        f.add(self.float4x3_cls, "rayQueryGetIntersectionWorldToObject", &committed);
        // Not mapped to Metal: no query-side ray-flags accessor, and MSL forbids caching the flags on the query object.
        // Gated off so a shader using it fails to compile rather than silently reading 0.
        // rayQueryGetRayFlagsEXT;
        // Not mapped to Metal: no inline equivalent. Gated off so use is a compile error.
        // rayQueryGetIntersectionInstanceShaderBindingTableRecordOffsetEXT;

        f.0
    }

    /// The builtin functions that are worked out at compile time where their arguments are constant.
    fn generate_all_builtin_constexpr_functions(&self) -> Vec<BuiltinFunc> {
        let mut f = BuiltinFuncs::default();

        // Type definition vectors for vectorized generation.
        let f_types = [self.float_cls, self.float2_cls, self.float3_cls, self.float4_cls];
        let i_types = [self.int_cls, self.int2_cls, self.int3_cls, self.int4_cls];
        let u_types = [self.uint_cls, self.uint2_cls, self.uint3_cls, self.uint4_cls];
        let b_types = [self.bool_cls, self.bool2_cls, self.bool3_cls, self.bool4_cls];

        for op in ["lessThan", "lessThanEqual", "greaterThan", "greaterThanEqual", "equal", "notEqual"] {
            for i in 1..f_types.len() {
                let (b, f_type, i_type, u_type) = (at(&b_types, i), at(&f_types, i), at(&i_types, i), at(&u_types, i));
                f.add(b, op, &[f_type, f_type]);
                f.add(b, op, &[i_type, i_type]);
                f.add(b, op, &[u_type, u_type]);
            }
        }

        // Bit-reinterpretation conversions.
        for i in 0..f_types.len() {
            let (f_type, i_type, u_type) = (at(&f_types, i), at(&i_types, i), at(&u_types, i));
            f.add(i_type, "floatBitsToInt", &[f_type]);
            f.add(u_type, "floatBitsToUint", &[f_type]);
            f.add(f_type, "intBitsToFloat", &[i_type]);
            f.add(f_type, "uintBitsToFloat", &[u_type]);
        }

        f.0
    }

    // `add_operator` is declared in symbol_table.hh but defined nowhere.

    // NOT PORTED: constructor.cc. `parse` reports it (`NOT_PORTED`); the port replaces this body.
    fn generate_all_constructors(&self, _types: &[BuiltinType]) -> Vec<BuiltinFunc> {
        Vec::new()
    }

    // NOT PORTED: operator.cc (as above). It also has `to_class` and `make_type`.
    fn generate_builtin_types(&self) -> Vec<BuiltinType> {
        Vec::new()
    }
}

/// The list the `generate_...` functions fill, and the lambdas of `generate_all_builtin_functions`.
/// `types` is a scalar and its vectors.
#[derive(Default)]
struct BuiltinFuncs(Vec<BuiltinFunc>);

impl BuiltinFuncs {
    fn add(&mut self, return_type: ClsId, id: &str, arg_types: &[ClsId]) {
        self.0.push(BuiltinFunc { return_type, id: id.to_string(), arg_types: arg_types.to_vec() });
    }

    /// 1-argument component-wise functions (e.g. sin, cos, abs).
    fn add_unary(&mut self, name: &str, types: &[ClsId]) {
        for &t in types {
            self.add(t, name, &[t]);
        }
    }

    /// 2-argument component-wise functions (e.g. pow, min, max).
    fn add_binary(&mut self, name: &str, types: &[ClsId]) {
        for &t in types {
            self.add(t, name, &[t, t]);
        }
    }

    /// 3-argument component-wise functions (e.g. clamp, mix, fma).
    fn add_ternary(&mut self, name: &str, types: &[ClsId]) {
        for &t in types {
            self.add(t, name, &[t, t, t]);
        }
    }

    // Functions with vector-scalar variants (e.g. min(float3, float), clamp(float3, float, float)).

    fn add_vec_scalar_binary(&mut self, name: &str, types: &[ClsId]) {
        let scalar = at(types, 0);
        for &t in types.iter().skip(1) {
            self.add(t, name, &[t, scalar]);
        }
    }

    fn add_scalar_vec_binary(&mut self, name: &str, types: &[ClsId]) {
        let scalar = at(types, 0);
        for &t in types.iter().skip(1) {
            self.add(t, name, &[scalar, t]);
        }
    }

    fn add_vec_scalar_scalar_ternary(&mut self, name: &str, types: &[ClsId]) {
        let scalar = at(types, 0);
        for &t in types.iter().skip(1) {
            self.add(t, name, &[t, scalar, scalar]);
        }
    }

    fn add_vec_vec_scalar_ternary(&mut self, name: &str, types: &[ClsId]) {
        let scalar = at(types, 0);
        for &t in types.iter().skip(1) {
            self.add(t, name, &[t, t, scalar]);
        }
    }

    /// The original's name says scalar, scalar, vector, its body vector, scalar, scalar: so
    /// `smoothstep(float, float, float3)` has no overload of its own. Kept.
    fn add_scalar_scalar_vec_ternary(&mut self, name: &str, types: &[ClsId]) {
        self.add_vec_scalar_scalar_ternary(name, types);
    }
}

/// `image_formats`: the values are the places in the list.
const IMAGE_FORMATS: [&str; 39] = [
    "SNORM_8",
    "SNORM_8_8",
    "SNORM_8_8_8_8",
    "SNORM_16",
    "SNORM_16_16",
    "SNORM_16_16_16_16",
    "UNORM_8",
    "UNORM_8_8",
    "UNORM_8_8_8_8",
    "UNORM_16",
    "UNORM_16_16",
    "UNORM_16_16_16_16",
    "SINT_8",
    "SINT_8_8",
    "SINT_8_8_8_8",
    "SINT_16",
    "SINT_16_16",
    "SINT_16_16_16_16",
    "SINT_32",
    "SINT_32_32",
    "SINT_32_32_32_32",
    "UINT_8",
    "UINT_8_8",
    "UINT_8_8_8_8",
    "UINT_16",
    "UINT_16_16",
    "UINT_16_16_16_16",
    "UINT_32",
    "UINT_32_32",
    "UINT_32_32_32_32",
    "SFLOAT_16",
    "SFLOAT_16_16",
    "SFLOAT_16_16_16_16",
    "SFLOAT_32",
    "SFLOAT_32_32",
    "SFLOAT_32_32_32_32",
    "UNORM_10_10_10_2",
    "UINT_10_10_10_2",
    "UFLOAT_11_11_10",
];
