// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/bsl/symbol.cc (v5.3.1).

//! `SymbolTable::parse`: walks the tree of a file and fills the table with what it declares.

use crate::ast::{
    self, AssignStmt, ClassDecl, Declarator, EnumValue, Expr, ForLoop, FuncArg, FuncArgList, FuncDecl, FuncForwardDecl,
    Id, IdQualified, Initializer, InitializerList, LocalScope, LocalVar, Node, NodeType, PipelineDecl, Preprocessor,
    StructuredBinding, SwitchCase, TemplateArg, TemplateDecl, TemplateInst, TemplateParamList, TemplateSpec, UsingStmt,
    VarDecl,
};
use crate::intermediate::ParserException;
use crate::lexit::TokenType;
use crate::processor::SourceProcessor;
use crate::utils::ErrorHandler;

use super::constexpr::ConstexprValue;
use super::diagnostic::{Diag, DiagPlace, NodeErrorHandler};
use super::resource::{ResourceTableType, ResourceType, resource_type_from_attributes};
use super::source_location::SourceLocation;
use super::symbol_class::SymbolClass;
use super::symbol_function::{EntryPointType, FunctionType, SymbolFunction};
use super::symbol_scope::{SymbolScope, SymbolScopeType};
use super::symbol_table::{ClsId, ClsTmpId, FunId, NOT_PORTED, ScopeId, SymbolTable, VarId};
use super::symbol_template::{SymbolClassTemplate, SymbolFunctionTemplate};
use super::symbol_variable::SymbolVariable;
use super::type_checker::ExpressionResult;

const NS_SEP: &str = SourceProcessor::NAMESPACE_SEPARATOR;

/// `str.substr(0, str.size() - n)`: all of it if it is shorter than that, as `size_t` wraps around.
fn without_last(str: &str, n: usize) -> &str {
    str.len().checked_sub(n).and_then(|len| str.get(..len)).unwrap_or(str)
}

/// The name of a template instance as people read it. `str_debug` starts with ", ".
fn instance_name(id: &str, str_debug: &str) -> String {
    format!("{id}<{}>", str_debug.get(2..).unwrap_or_default())
}

struct AnonScopePrefix {
    prefix: String,
    non_anonymous_parent: Option<ClsId>,
}

/// The original inherits `NodeErrorHandler`; here it is `errors`.
struct SymbolParser<'t, 'a> {
    errors: NodeErrorHandler<'a>,
    table: &'t mut SymbolTable<'a>,
}

impl<'a> SymbolParser<'_, 'a> {
    /// The pair of reports for a name declared twice in `scope`: the note where it stands already, the error at
    /// `place`.
    fn error_redefinition(&self, scope: ScopeId, place: impl DiagPlace<'a>, sym: VarId) {
        let identifier = &self.table.var(sym).identifier;
        let previous = self.table.scope(scope).variables.find(identifier);
        let _note = previous.map(|(loc, _)| self.errors.note(loc.tok, Diag::NotePreviousDefinition, &[identifier]));
        self.errors.error(place, Diag::Redefinition, &[identifier]);
    }

    /// `variable_emplace(var)`: under its own identifier. True if the name is taken.
    fn variable_emplace(&mut self, scope: ScopeId, var: VarId) -> bool {
        let identifier = self.table.var(var).identifier.clone();
        scope.variable_emplace(self.table, &identifier, var)
    }

    fn parse_scope(&mut self, scope: ScopeId, node: Node<'a>, prefix: &str, template_inst: TemplateInst<'a>) {
        let parent = node.parent();

        if parent.parent().type_() == NodeType::TemplateDecl {
            self.parse_template_arguments(scope, TemplateDecl::from(parent.parent()), template_inst);
        }

        if parent.type_() == NodeType::FuncDecl {
            debug_assert!(scope.as_function().is_some());
            if let Some(fun) = scope.as_function() {
                self.parse_function_return_type(fun, FuncDecl::from(parent).return_type());
                self.parse_function_arguments(fun, FuncDecl::from(parent).arguments());
            }
        }
        if parent.type_() == NodeType::ForLoop {
            self.parse_loop_arguments(scope, ForLoop::from(parent));
        }

        let mut offset = 0;
        let mut bitfield_offset = 0;
        let mut bitfield_base: Option<VarId> = None;

        // For enums, the value of the last declaration.
        let mut enum_last_val = ConstexprValue::from(-1);

        if !matches!(node.type_(), NodeType::FuncDecl | NodeType::ClassDecl | NodeType::LocalScope) {
            return;
        }
        for child in node.children_range() {
            match child.type_() {
                NodeType::Preprocessor => self.parse_preprocessor(Preprocessor::from(child)),
                NodeType::Namespace => self.parse_namespace(scope, ast::Namespace::from(child), prefix),
                NodeType::UsingStmt => self.parse_using_stmt(scope, UsingStmt::from(child)),
                NodeType::LocalScope => self.parse_local_scope(scope, LocalScope::from(child), prefix),
                NodeType::ClassDecl => {
                    self.parse_class_decl(
                        scope,
                        ClassDecl::from(child),
                        ClassDecl::from(parent),
                        &mut offset,
                        prefix,
                        "",
                        None,
                        TemplateInst::default(),
                        None,
                    );
                }
                NodeType::EnumValue => self.parse_enum_value(
                    scope,
                    EnumValue::from(child),
                    ClassDecl::from(parent),
                    &mut enum_last_val,
                    prefix,
                ),
                NodeType::FuncForwardDecl => self.parse_func_forward_decl(scope, FuncForwardDecl::from(child)),
                NodeType::FuncDecl => {
                    self.parse_func_decl(scope, FuncDecl::from(child), prefix, "", None, TemplateInst::default());
                }
                NodeType::VarDecl => self.parse_var_decl(
                    scope,
                    VarDecl::from(child),
                    &mut offset,
                    &mut bitfield_offset,
                    &mut bitfield_base,
                    prefix,
                ),
                NodeType::StructuredBinding => self.parse_structured_binding(scope, StructuredBinding::from(child)),
                NodeType::TemplateDecl => self.parse_template_decl(scope, TemplateDecl::from(child)),
                NodeType::TemplateInst => self.parse_template_inst(scope, TemplateInst::from(child), prefix),
                NodeType::TemplateSpec => self.parse_template_spec(scope, TemplateSpec::from(child), prefix),
                NodeType::SwitchStmt => {
                    // Special case for switch statements which are 3 level deep.
                    for stmt in child.children_of_type::<SwitchCase>() {
                        for local in stmt.children_of_type::<LocalScope>() {
                            self.parse_local_scope(scope, local, prefix);
                        }
                    }
                }
                NodeType::ForLoop
                | NodeType::DoWhileLoop
                | NodeType::WhileLoop
                | NodeType::IfStmt
                | NodeType::ElseIfStmt
                | NodeType::ElseStmt
                | NodeType::ReturnStmt => {
                    // Convert local scopes that are nested one level deeper (eg.  if, etc...).
                    for local in child.children_of_type::<LocalScope>() {
                        self.parse_local_scope(scope, local, prefix);
                    }
                }
                NodeType::PipelineDecl => self.parse_pipeline_decl(scope, PipelineDecl::from(child), prefix),
                _ => {}
            }
        }
    }

    fn parse_local_scope(&mut self, scope: ScopeId, local_node: LocalScope<'a>, prefix: &str) {
        let sym = SymbolScope::from_local_scope(self.table, scope, local_node);
        let identifier = sym.identifier.clone();
        let sym = self.table.alloc_scope(sym);
        self.table.scope_mut(scope).scopes.entry(identifier.clone()).or_insert(sym);

        self.parse_scope(sym, local_node.into(), &format!("{prefix}{identifier}{NS_SEP}"), TemplateInst::default());
    }

    /// Create declaration for each template argument so name lookup will work with these.
    fn parse_template_arguments(&mut self, scope: ScopeId, decl: TemplateDecl<'a>, inst: TemplateInst<'a>) {
        let params = inst.parameters();
        let mut param = Expr::from(params.child_first());

        // Search for types in the parent namespace, where the instantiation resides.
        let parent = self.table.scope(scope).parent;
        debug_assert!(parent.is_some());
        let Some(inst_scope) = parent else {
            return;
        };

        for arg in decl.arguments().children_range() {
            let arg = TemplateArg::from(arg);
            debug_assert!(arg.is_valid());
            if arg.front() == TokenType::Typename {
                let id = arg.type_().str();
                if param.child_count() != 1 || param.child_first().type_() != NodeType::LocalVar {
                    self.errors.error(param, Diag::TemplateInvalidArg, &[&id]);
                    return;
                }
                let type_id = LocalVar::from(param.child_first()).identifier();
                let resolved = inst_scope.lookup_class(self.table, type_id, None).unwrap(&self.errors);
                // IMPORTANT: Instantiate at argument declaration. Allow correct lookup.
                let scope = self.table.scope_mut(scope);
                scope.classes.emplace(id, resolved, arg.identifier().front().into());
                scope.scopes.entry(id.to_string()).or_insert(resolved.scope());
            } else {
                let type_ = arg.type_();
                let id = arg.identifier().str();
                let cls = inst_scope.lookup_class(self.table, type_, None).unwrap(&self.errors);
                let var = self.table.alloc_var(SymbolVariable::new(scope, cls, arg.identifier().front(), id));
                let val = self.table.expr_type_analysis(scope, param.child_first(), false).unwrap(&self.errors);
                if !val.is_constexpr() {
                    self.errors.error(param, Diag::TemplateParameterNotConstexpr, &[]);
                    return;
                }
                let sym = self.table.var_mut(var);
                sym.is_constexpr = true;
                sym.value = val.value;
                if scope.variable_emplace(self.table, id, var) {
                    self.errors.error(self.table.var(var).loc.tok, Diag::Redefinition, &[&id]);
                }
            }
            param = Expr::from(param.next());
        }
    }

    fn parse_function_return_type(&mut self, fun: FunId, return_type: ast::IdType<'a>) {
        let type_ = fun.scope().lookup_class(self.table, return_type.identifier(), None).unwrap(&self.errors);
        let sym = self.table.fun_mut(fun);
        sym.return_type = type_;

        if sym.is_entry_point() && type_ != self.table.void_cls {
            self.errors.error(return_type, Diag::EntryPointVoidReturn, &[]);
        }
    }

    /// Create declaration for each function argument so name lookup will work with these.
    /// Also create declaration for `this_`.
    fn parse_function_arguments(&mut self, fun: FunId, arg_list: FuncArgList<'a>) {
        let scope = fun.scope();
        let is_entry_point = self.table.fun(fun).is_entry_point();
        let entry_point_type = self.table.fun(fun).entry_point_type;

        for arg in arg_list.children_of_type::<FuncArg>() {
            let attr = resource_type_from_attributes(arg.attributes()).unwrap(&self.errors);

            let type_id = arg.type_().identifier();
            let type_ = scope.lookup_class(self.table, type_id, None).unwrap(&self.errors);
            if self.table.cls(type_).is_error {
                self.errors.error(type_id, Diag::UnknownTypeNameWithArg, &[&type_id.str()]);
            }
            let var = SymbolVariable::from_declarator(scope, type_, arg.declarator(), self.table);
            let var = self.table.alloc_var(var);
            if self.variable_emplace(scope, var) {
                let sym = self.table.var(var);
                self.errors.error(sym.loc.tok, Diag::Redefinition, &[&sym.identifier]);
            }
            // Register argument type for argument resolution.
            let default_value = arg.declarator().initial_value().expr();
            self.table.fun_mut(fun).add_argument(arg.type_().is_const(), type_, default_value);

            // The name of the builtin variable the attribute stands for.
            let builtin_id = match attr.res_type {
                ResourceType::BASE_INSTANCE => Some("gpu_BaseInstance"),
                ResourceType::FRONT_FACING => Some("gl_FrontFacing"),
                ResourceType::INSTANCE_ID => Some("gl_InstanceID"),
                ResourceType::POINT_SIZE => Some("gl_PointSize"),
                ResourceType::CLIP_DISTANCES => Some("gl_ClipDistance"),
                ResourceType::LAYER => Some("gl_Layer"),
                ResourceType::INSTANCE_INDEX => Some("gpu_InstanceIndex"),
                ResourceType::VIEWPORT_INDEX => Some("gpu_ViewportIndex"),
                ResourceType::VERTEX_ID => Some("gl_VertexID"),
                ResourceType::POSITION => Some("gl_Position"),
                ResourceType::FRAG_DEPTH => Some("gl_FragDepth"),
                ResourceType::FRAG_COORD => Some("gl_FragCoord"),
                ResourceType::BARY_COORD => Some("gpu_BaryCoord"),
                ResourceType::STENCIL_REF => Some("gl_FragStencilRefARB"),
                ResourceType::POINT_COORD => Some("gl_PointCoord"),
                ResourceType::LOCAL_INVOCATION_ID => Some("gl_LocalInvocationID"),
                ResourceType::LOCAL_INVOCATION_INDEX => Some("gl_LocalInvocationIndex"),
                ResourceType::GLOBAL_INVOCATION_ID => Some("gl_GlobalInvocationID"),
                ResourceType::WORK_GROUP_ID => Some("gl_WorkGroupID"),
                ResourceType::NUM_WORK_GROUP => Some("gl_NumWorkGroups"),
                _ => None,
            };
            if let Some(id) = builtin_id {
                self.table.var_mut(var).identifier = id.to_string();
            }

            let srt_type = self.table.cls(type_).srt_type;
            let expected = |place: Node<'a>, wanted: ResourceTableType| {
                let (wanted, found) = (wanted.to_str(), srt_type.to_str());
                self.errors.error(place, Diag::ExpectedResourceOfType, &[&wanted, &found]);
            };
            match (attr.res_type, entry_point_type) {
                (ResourceType::RESOURCE_TABLE, _) => {
                    if srt_type != ResourceTableType::RESOURCE_TABLE {
                        expected(arg.type_().into(), ResourceTableType::RESOURCE_TABLE);
                    }
                }
                (ResourceType::OUT, EntryPointType::COMP) => {
                    self.errors.error(arg.type_(), Diag::AttributeNotAllowedInComp, &[&"out"]);
                }
                (ResourceType::OUT, EntryPointType::FRAG) => {
                    if srt_type != ResourceTableType::FRAGMENT_OUT {
                        expected(type_id.into(), ResourceTableType::FRAGMENT_OUT);
                    }
                }
                (ResourceType::OUT, EntryPointType::VERT) => {
                    if srt_type != ResourceTableType::VERTEX_OUT {
                        // The original names `VERTEX_IN` here.
                        expected(type_id.into(), ResourceTableType::VERTEX_IN);
                    }
                }
                (ResourceType::OUT, EntryPointType::NONE) => {
                    self.errors.error(type_id, Diag::AttributeOnlyEntryPointsCanUseOut, &[]);
                }
                (ResourceType::IN, EntryPointType::COMP) => {
                    self.errors.error(type_id, Diag::AttributeNotAllowedInComp, &[&"in"]);
                }
                (ResourceType::IN, EntryPointType::FRAG) => {
                    if srt_type != ResourceTableType::FRAGMENT_IN && srt_type != ResourceTableType::VERTEX_OUT {
                        self.errors.error(
                            type_id,
                            Diag::ExpectedResourceOfEitherType,
                            &[
                                &ResourceTableType::FRAGMENT_IN.to_str(),
                                &ResourceTableType::VERTEX_OUT.to_str(),
                                &srt_type.to_str(),
                            ],
                        );
                    }
                }
                (ResourceType::IN, EntryPointType::VERT) => {
                    if srt_type != ResourceTableType::VERTEX_IN {
                        expected(type_id.into(), ResourceTableType::VERTEX_IN);
                    }
                }
                (ResourceType::IN, EntryPointType::NONE) => {
                    self.errors.error(type_id, Diag::AttributeOnlyEntryPointsCanUseIn, &[]);
                }
                _ => {}
            }

            if is_entry_point
                && attr.srt_type != ResourceTableType::ENTRY_POINT
                && attr.res_type != ResourceType::RESOURCE_TABLE
            {
                self.errors.error(arg, Diag::ExpectedEntryPointResourceAttribute, &[&attr.srt_type.to_str()]);
            } else if !is_entry_point
                && attr.srt_type != ResourceTableType::NONE
                && attr.res_type != ResourceType::RESOURCE_TABLE
            {
                self.errors.error(arg, Diag::ResourceAttributesOnlyOnEntryPointArgs, &[]);
            }

            if !is_entry_point && attr.condition.is_valid() {
                self.errors.error(arg, Diag::ConditionAttributeNotOnResource, &[]);
            }

            if attr.condition.is_valid() {
                self.table.var_mut(var).condition = attr.condition;
            }
        }

        if let Some(parent) = self.table.scope(scope).parent {
            // Add `this_` to the var declarations.
            let sym = self.table.scope(parent).lookup_function_str(&self.table.fun(fun).identifier);
            if let Some(sym) = sym {
                let sym = self.table.fun(sym);
                if sym.fn_type == FunctionType::MEMBER {
                    let type_ = sym.parent_class().unwrap_or(self.table.err_cls);
                    let var = SymbolVariable::new(scope, type_, arg_list.front(), "this_");
                    let var = self.table.alloc_var(var);
                    self.variable_emplace(scope, var);
                }
            }
        }
    }

    /// Parse declarators inside for loop conditions.
    fn parse_loop_arguments(&mut self, scope: ScopeId, loop_: ForLoop<'a>) {
        for var in loop_.condition().descendants_of_type::<VarDecl>() {
            let type_ = scope.lookup_class(self.table, var.type_().identifier(), None).unwrap(&self.errors);
            for decl in var.children_of_type::<Declarator>() {
                let sym = SymbolVariable::from_declarator(scope, type_, decl, self.table);
                let sym = self.table.alloc_var(sym);
                if self.variable_emplace(scope, sym) {
                    self.error_redefinition(scope, self.table.var(sym).loc.tok, sym);
                }
            }
        }
    }

    fn parse_preprocessor(&mut self, directive: Preprocessor<'a>) {
        // Keep track of all defines with value to make sure to not hit an undefined symbol error.
        let type_ = directive.front().next();
        if type_.str() != "define" {
            return;
        }
        let name = type_.next();
        if name == directive.back() {
            // Doesn't define anything.
            return;
        }
        let mut value = name.next();
        let mut is_func = false;
        if value == '(' && !name.str_with_whitespace().ends_with(' ') {
            // This is a functional macro.
            is_func = true;
            value = value.find_next(TokenType::ParClose);
            if value == directive.back() {
                // Doesn't define anything.
                return;
            }
            value = value.next();
        }

        let root = self.table.root;
        // Macro is not empty and defines something. Assume it is a int constant.
        if is_func {
            let fun = SymbolFunction::new(root, name, self.table.int_cls, name.str(), FunctionType::GLOBAL);
            let fun = self.table.alloc_fun(fun);

            root.emplace(self.table, fun);
        } else {
            let mut type_ = self.table.int_cls;
            if directive.back() == value {
                if value == TokenType::Number
                    || (value == TokenType::Word && (value.str() == "true" || value.str() == "false"))
                {
                    // Value is a single token try to guess its type.
                    type_ = self.table.get_literal_type(value.str());
                } else if value == TokenType::Word {
                    // Try to match type. Workaround for legacy type alias.
                    let cls = match value.str() {
                        "int" => Some(self.table.int_cls),
                        "uint" => Some(self.table.uint_cls),
                        "float" => Some(self.table.float_cls),
                        "bool" => Some(self.table.bool_cls),
                        _ => None,
                    };
                    if let Some(cls) = cls {
                        // TODO: Make a warning/error if this just defines a type alias.
                        root.emplace_as(self.table, name.str(), cls);
                    }
                }
            }
            let mut var = SymbolVariable::new(root, type_, name, name.str());
            var.is_macro = true;
            let var = self.table.alloc_var(var);
            self.variable_emplace(root, var);
        }
        // TODO: Make a warning/error if this just defines a constant in global space without #if directives.
    }

    fn parse_namespace(&mut self, scope: ScopeId, decl: ast::Namespace<'a>, ns_prefix: &str) {
        let ns = decl.identifier();
        let mut ns_prefix = ns_prefix.to_string();
        // Walk nested identifier.
        let mut ns_scope = scope;
        for id in ns.children_of_type::<Id>() {
            // In case the namespace doesn't exist, create it.
            let sym = self.table.alloc_scope(SymbolScope::from_id(ns_scope, id, SymbolScopeType::NAMESPACE));
            ns_scope = *self.table.scope_mut(ns_scope).scopes.entry(id.str().to_string()).or_insert(sym);
            ns_prefix += id.str();
            ns_prefix += NS_SEP;
        }
        self.parse_scope(ns_scope, decl.body().into(), &ns_prefix, TemplateInst::default());
    }

    fn parse_using_stmt(&mut self, scope: ScopeId, stmt: UsingStmt<'a>) {
        if stmt.is_namespace() {
            self.errors.error(stmt, Diag::UsingNamespaceNotSupported, &[]);
            return;
        }
        let aliased = stmt.aliased();
        let name = stmt.identifier();
        let identifier = name.name().str();
        let loc = SourceLocation::new(name.front());
        let fun = scope.lookup_function(self.table, aliased, None).unwrap(&self.errors);
        if !self.table.fun(fun).is_error {
            self.table.scope_mut(scope).functions.emplace(identifier, fun, loc);
            return;
        }
        let type_ = scope.lookup_class(self.table, aliased, None).unwrap(&self.errors);
        if self.table.cls(type_).is_error {
            self.errors.error(aliased, Diag::UnknownTypeName, &[]);
            return;
        }
        self.table.scope_mut(scope).classes.emplace(identifier, type_, loc);
    }

    fn parse_enum_value(
        &mut self,
        scope: ScopeId,
        val: EnumValue<'a>,
        cls: ClassDecl<'a>,
        enum_last_val: &mut ConstexprValue,
        prefix: &str,
    ) {
        let type_ = scope.lookup_class(self.table, cls.parent_class(), None).unwrap(&self.errors);

        let mut sym = SymbolVariable::from_enum_value(scope, type_, val);
        sym.is_static = true;
        sym.is_constexpr = true;
        let sym = self.table.alloc_var(sym);
        // Resolve its value.
        let assign = val.value();
        if assign.is_valid() {
            let result = self.initialize_assign(scope, type_, assign);
            if result.is_constexpr() {
                self.table.var_mut(sym).value = result.value;
            } else {
                self.errors.error(assign, Diag::ExprNotIntegralConstant, &[]);
            }
        } else {
            // Note: Add unsigned to not change the type of the ConstexprValue.
            self.table.var_mut(sym).value = &*enum_last_val + &ConstexprValue::from(1_u32);
        }

        let tok = self.table.var(sym).loc.tok;
        if self.variable_emplace(scope, sym) {
            self.error_redefinition(scope, tok, sym);
        }
        // Save value for the next member.
        *enum_last_val = self.table.var(sym).value.clone();
        // Alias to the parent namespace for non-anonymous, non-class enum.
        if !cls.is_enum_class() {
            let parent = self.table.scope(scope).parent;
            if parent.is_some_and(|parent| self.variable_emplace(parent, sym)) {
                self.error_redefinition(scope, tok, sym);
            }
        }
        // TODO(fclem): Not enabling this for non-class-enum to stay compatible with the older compiler.
        if cls.is_enum_class() {
            // Set resolved identifier.
            self.table.var_mut(sym).identifier.insert_str(0, prefix);
        }
    }

    /// The last four are "", None, invalid and None by default. `suffix` is what the name of a template instance
    /// ends with, `poi` the place of the instantiation, `temp` the instantiation, `cls_template` the template.
    fn parse_class_decl(
        &mut self,
        scope: ScopeId,
        decl: ClassDecl<'a>,
        parent_class: ClassDecl<'a>,
        offset: &mut i32,
        prefix: &str,
        suffix: &str,
        poi: Option<SourceLocation<'a>>,
        temp: TemplateInst<'a>,
        cls_template: Option<ClsTmpId>,
    ) -> ClsId {
        let cls = SymbolClass::from_decl(scope, decl, suffix, self.table);
        let cls = self.table.alloc_cls(cls);
        let identifier = self.table.cls(cls).identifier.clone();
        if !scope.emplace(self.table, cls).1 {
            self.errors.error(decl, Diag::Redefinition, &[&identifier]);
            return self.table.err_cls;
        }
        // Classes inherit the point of instantiation of their parent scope.
        if let Some(poi) = poi.or(self.table.scope(scope).poi) {
            self.table.cls_mut(cls).poi = Some(poi);
        }

        self.table.scope_mut(scope).scopes.entry(identifier.clone()).or_insert(cls.scope());

        let (is_enum, is_anonymous) = (self.table.cls(cls).is_enum, self.table.cls(cls).is_anonymous);
        if !is_enum && is_anonymous && self.anonymous_scope_prefix(cls).non_anonymous_parent.is_none() {
            self.errors.error(decl, Diag::AnonymousUnionNotSupportedAtNamespaceScope, &[]);
            return self.table.err_cls;
        }

        if let Some(cls_template) = cls_template {
            // Add the template definition early so it can be queried during instantiation.
            self.table.tmp_cls_mut(cls_template).instances.entry(suffix.to_string()).or_insert(cls);
            // Create an alias to the unspecified class name (no template arg): e.g. `A` -> `A<T>`.
            cls.scope().emplace_as(self.table, without_last(&identifier, suffix.len()), cls);
        }

        self.parse_scope(cls.scope(), decl.body().into(), &format!("{prefix}{identifier}{NS_SEP}"), temp);

        // Set identifier to resolved symbol.
        self.table.cls_mut(cls).identifier.insert_str(0, prefix);

        let original = self.table.cls(cls).original.clone();
        if is_enum {
            let underlying = scope.lookup_class(self.table, decl.parent_class(), None).unwrap(&self.errors);
            let underlying = self.table.cls(underlying);
            let (size, align, builtin_class) = (underlying.size, underlying.align, underlying.builtin_class);
            let sym = self.table.cls_mut(cls);
            sym.size = size;
            sym.align = align;
            sym.builtin_class = builtin_class;
            sym.is_std140_compatible = size == 4;
            sym.is_std430_compatible = size == 4;

            // Create scalar constructor.
            let mut ctor = SymbolFunction::new(scope, decl.front(), cls, &original, FunctionType::GLOBAL);
            ctor.add_argument(true, cls, Expr::default());
            ctor.allow_vector_promotion = true;
            let ctor = self.table.alloc_fun(ctor);
            scope.function_emplace(self.table, ctor, true);
            self.table.fun_mut(ctor).identifier.insert_str(0, prefix);
        } else {
            cls.ensure_size_and_align(self.table, None, false);

            if is_anonymous {
                // Instantiate into parent class as member.
                let var = SymbolVariable::new(scope, cls, decl.front(), &format!("{original}{NS_SEP}"));
                let var = self.table.alloc_var(var);
                if scope.variable_emplace(self.table, &original, var) {
                    self.errors.error(self.table.var(var).loc.tok, Diag::Redefinition, &[&original]);
                }

                var.set_offset(self.table, parent_class.is_union(), offset);
            }
        }
        cls
    }

    fn parse_func_forward_decl(&mut self, scope: ScopeId, decl: FuncForwardDecl<'a>) {
        // Treat the forward declaration as a standard function declaration to parse its signature.
        let mut sym = SymbolFunction::from_forward_decl(scope, self.table.err_cls, decl);
        // Mark as forward declared so it doesn't conflict with or replace the actual definition.
        sym.is_defined = false;

        // Functions inherit the point of instantiation of their class.
        if let Some(poi) = self.table.scope(scope).poi {
            sym.poi = Some(poi);
        }
        let is_entry_point = sym.is_entry_point();
        let fun = self.table.alloc_fun(sym);
        // Emplace the function into the scope so it becomes available during function lookups.
        let is_overload = scope.function_emplace(self.table, fun, false);
        if is_overload && is_entry_point {
            let id = decl.identifier();
            self.errors.error(id, Diag::RedefinitionOfEntryPointFunction, &[&id.str()]);
        }
        // Parse the return type and arguments to correctly populate matching criteria.
        self.parse_function_return_type(fun, decl.return_type());
        self.parse_function_arguments(fun, decl.arguments());
        // Record as function prototype.
        self.table.scope_mut(scope).function_prototypes.push((decl, fun));
    }

    /// The last three are "", None and invalid by default: see `parse_class_decl`.
    fn parse_func_decl(
        &mut self,
        scope: ScopeId,
        func: FuncDecl<'a>,
        prefix: &str,
        suffix: &str,
        poi: Option<SourceLocation<'a>>,
        temp: TemplateInst<'a>,
    ) -> FunId {
        let fun = if let Some((fdecl, fun)) = self.table.scope(scope).lookup_function_forward_decl(func) {
            let sym = self.table.fun_mut(fun);
            // Modify symbol location if it is forward declared.
            sym.loc = fdecl.front().into();
            sym.is_defined = true;
            sym.decl = func;
            // Use attributes of the definition.
            sym.is_inline = func.attributes().contains_attr("force_inline");
            // Note: We discard the argument parsed by the forward declaration.
            // They are parsed again by `parse_scope`.
            sym.variables.clear();
            sym.arg_const.clear();
            sym.arg_types.clear();
            sym.arg_defaults.clear();
            fun
        } else {
            // Set return type to error type since we need to parse it after template argument instantiation.
            let fun = SymbolFunction::from_decl(scope, self.table.err_cls, func, suffix);
            let fun = self.table.alloc_fun(fun);

            let is_overload = scope.function_emplace(self.table, fun, false);
            if is_overload && self.table.fun(fun).is_entry_point() {
                let id = func.identifier();
                self.errors.error(id, Diag::RedefinitionOfEntryPointFunction, &[&id.str()]);
            }
            fun
        };

        // Functions inherit the point of instantiation of their class.
        if let Some(poi) = poi.or(self.table.scope(scope).poi) {
            self.table.fun_mut(fun).poi = Some(poi);
        }

        let fun_prefix = format!("{prefix}{}{NS_SEP}", self.table.fun(fun).identifier);
        self.parse_scope(fun.scope(), func.body().into(), &fun_prefix, temp);

        // Set resolved identifier.
        let sym = self.table.fun_mut(fun);
        match sym.fn_type {
            FunctionType::GLOBAL | FunctionType::STATIC => sym.identifier.insert_str(0, prefix),
            // Member function use overload resolution.
            FunctionType::MEMBER => sym.identifier.insert(0, '_'),
        }

        let (is_inline, return_type, tok) = (sym.is_inline, sym.return_type, sym.decl.front());
        if is_inline && return_type != self.table.void_cls {
            // Create return variable instance. To be used during inlining.
            let id = SymbolFunction::INLINE_FN_RET_ID;
            let var = self.table.alloc_var(SymbolVariable::new(fun.scope(), return_type, tok, id));
            if fun.scope().variable_emplace(self.table, id, var) {
                self.errors.error(tok, Diag::Redefinition, &[&id]);
            }
        }

        fun
    }

    fn parse_template_decl(&mut self, scope: ScopeId, decl: TemplateDecl<'a>) {
        // Do not parse. Only keep the symbol definition. The instantiation will do the parsing.
        if decl.is_function() {
            let fn_decl = FuncDecl::from(decl.decl());
            // Set return type to error type since we need to parse it after template argument instantiation.
            let mut fun = SymbolFunction::from_decl(scope, self.table.err_cls, fn_decl, "");
            fun.is_complete = false;
            let fun = self.table.alloc_fun(fun);
            let fun = scope.emplace(self.table, fun).0;
            if self.table.fun(fun).template_data.is_some() {
                let id = fn_decl.identifier();
                self.errors.error(id, Diag::RedefinitionTemplate, &[&id.str()]);
            } else {
                let template = self.table.alloc_tmp_fun(SymbolFunctionTemplate::new(decl));
                self.table.fun_mut(fun).template_data = Some(template);
            }
        } else {
            let cls_decl = ClassDecl::from(decl.decl());
            let template = self.table.alloc_tmp_cls(SymbolClassTemplate::new(decl));
            let mut cls = SymbolClass::from_decl(scope, cls_decl, "", self.table);
            cls.template_data = Some(template);
            let cls = self.table.alloc_cls(cls);
            if !scope.emplace(self.table, cls).1 {
                let id = cls_decl.identifier();
                self.errors.error(id, Diag::Redefinition, &[&id.str()]);
            }
        }
    }

    /// `identifier`: that of the instantiation. `template`: the declaration of the symbol it names, if that is a
    /// template. The declaration comes back if the instantiation fits it.
    fn check_template_instance(
        &self,
        temp_params: TemplateParamList<'a>,
        identifier: IdQualified<'a>,
        template: Option<TemplateDecl<'a>>,
    ) -> Option<TemplateDecl<'a>> {
        let Some(temp_decl) = template else {
            self.errors.error(identifier, Diag::TemplateMissingDefinition, &[]);
            return None;
        };
        if temp_decl.arguments().child_count() != temp_params.child_count() {
            self.errors.error(temp_params, Diag::TemplateParameterCountMismatch, &[]);
            return None;
        }
        temp_decl.is_valid().then_some(temp_decl)
    }

    /// What `parse_template_inst` and `parse_template_spec` do with the function they made.
    fn add_function_instance(&mut self, fun: FunId, fn_inst: FunId, mangled: &str) {
        let template_data = self.table.fun(fun).template_data;
        let is_adl_possible = template_data.is_some_and(|template| self.table.tmp_fun(template).is_adl_possible());

        let inst = self.table.fun_mut(fn_inst);
        inst.is_specialization = true;
        inst.template_data = template_data;
        // For compatibility with previous version of BSL, do not mangle function names with arguments if ADL is
        // possible.
        if is_adl_possible {
            inst.identifier = without_last(&inst.identifier, mangled.len()).to_string();
        }
        if let Some(template) = template_data {
            self.table.tmp_fun_mut(template).instances.entry(mangled.to_string()).or_insert(fn_inst);
        }
        fun.add_overload(self.table, fn_inst);
    }

    fn function_template_decl(&self, fun: FunId) -> Option<TemplateDecl<'a>> {
        self.table.fun(fun).template_data.map(|template| self.table.tmp_fun(template).decl)
    }

    fn class_template_decl(&self, cls: ClsId) -> Option<TemplateDecl<'a>> {
        self.table.cls(cls).template_data.map(|template| self.table.tmp_cls(template).decl)
    }

    fn parse_template_inst(&mut self, scope: ScopeId, temp: TemplateInst<'a>, prefix: &str) {
        let tmp_params = temp.parameters();

        if temp.is_function() {
            let id = FuncForwardDecl::from(temp.decl()).identifier();
            let poi = SourceLocation::new(id.front());
            let fun = scope.lookup_function_base(self.table, id);

            let Some(temp_decl) = self.check_template_instance(tmp_params, id, self.function_template_decl(fun)) else {
                return;
            };
            let mangled = self.table.mangle_identifier(temp_decl.arguments(), tmp_params, scope).unwrap(&self.errors);

            let parent = if self.table.fun(fun).fn_type == FunctionType::MEMBER {
                let start = id.namespace_start();
                let last = Id::from(id.child_last_of(NodeType::Id).prev_of(NodeType::Id));
                let parent_cls = scope.lookup_class_range(self.table, start, last, None).unwrap(&self.errors);
                let Some(parent_cls) = parent_cls else {
                    self.errors.error(id, Diag::TemplateMissingParentClassInstantiation, &[&id.str()]);
                    return;
                };
                if self.table.cls(parent_cls).template_data.is_some() && !last.template_params().is_valid() {
                    self.errors.error(last, Diag::TemplateMissingParameters, &[]);
                }
                parent_cls.scope()
            } else {
                // Only the root has no parent, and it is no function.
                self.table.fun(fun).parent.unwrap_or(self.table.root)
            };

            let full_id = instance_name(id.name().str(), &mangled.str_debug);
            let _note = self.errors.note(id, Diag::NoteInstantiationFuncTemplateRequested, &[&full_id]);
            let func = FuncDecl::from(temp_decl.decl());
            let fn_inst = self.parse_func_decl(parent, func, prefix, &mangled.str, Some(poi), temp);
            self.add_function_instance(fun, fn_inst, &mangled.str);
        } else {
            let id = ClassDecl::from(temp.decl()).identifier();
            let poi = SourceLocation::new(id.front());
            let cls = scope.lookup_class_base(self.table, id);

            let Some(temp_decl) = self.check_template_instance(tmp_params, id, self.class_template_decl(cls)) else {
                return;
            };
            let mangled = self.table.mangle_identifier(temp_decl.arguments(), tmp_params, scope).unwrap(&self.errors);
            let full_id = instance_name(id.name().str(), &mangled.str_debug);
            let _note = self.errors.note(id, Diag::NoteInstantiationClassTemplateRequested, &[&full_id]);
            let mut unused_offset = 0;
            let cls_template = self.table.cls(cls).template_data;
            self.parse_class_decl(
                scope,
                ClassDecl::from(temp_decl.decl()),
                ClassDecl::default(),
                &mut unused_offset,
                prefix,
                &mangled.str,
                Some(poi),
                temp,
                cls_template,
            );
        }
    }

    fn parse_template_spec(&mut self, scope: ScopeId, temp: TemplateSpec<'a>, prefix: &str) {
        let temp_params = temp.parameters();
        // Instantiate the whole symbol into the current namespace.
        if temp.is_function() {
            let decl = FuncDecl::from(temp.decl());
            let id = decl.identifier();
            let poi = SourceLocation::new(id.front());
            let fun = scope.lookup_function_base(self.table, id);

            let Some(temp_decl) = self.check_template_instance(temp_params, id, self.function_template_decl(fun))
            else {
                return;
            };
            let mangled = self.table.mangle_identifier(temp_decl.arguments(), temp_params, scope).unwrap(&self.errors);
            let full_id = instance_name(id.str(), &mangled.str_debug);
            let _note = self.errors.note(id, Diag::NoteInstantiationFuncTemplateRequested, &[&full_id]);
            let spec = self.parse_func_decl(scope, decl, prefix, &mangled.str, Some(poi), TemplateInst::default());
            self.add_function_instance(fun, spec, &mangled.str);
        } else {
            let decl = ClassDecl::from(temp.decl());
            let id = decl.identifier();
            let poi = SourceLocation::new(id.front());
            let cls = scope.lookup_class_base(self.table, id);

            let Some(temp_decl) = self.check_template_instance(temp_params, id, self.class_template_decl(cls)) else {
                return;
            };
            let mangled = self.table.mangle_identifier(temp_decl.arguments(), temp_params, scope).unwrap(&self.errors);
            let full_id = instance_name(id.str(), &mangled.str_debug);
            let _note = self.errors.note(id, Diag::NoteInstantiationClassTemplateRequested, &[&full_id]);
            let mut unused_offset = 0;
            let spec = self.parse_class_decl(
                scope,
                decl,
                ClassDecl::default(),
                &mut unused_offset,
                prefix,
                &mangled.str,
                Some(poi),
                TemplateInst::default(),
                None,
            );
            if let Some(template) = self.table.cls(cls).template_data {
                self.table.tmp_cls_mut(template).instances.entry(mangled.str).or_insert(spec);
            }
        }
    }

    fn parse_pipeline_decl(&mut self, scope: ScopeId, decl: PipelineDecl<'a>, prefix: &str) {
        let id = decl.identifier().str();
        let mut sym = SymbolVariable::new(scope, self.table.void_cls, decl.front(), id);
        sym.is_static = true;
        let sym = self.table.alloc_var(sym);
        if self.variable_emplace(scope, sym) {
            self.error_redefinition(scope, decl, sym);
        }
        // Set resolved identifier.
        self.table.var_mut(sym).identifier.insert_str(0, prefix);
    }

    fn parse_structured_binding(&mut self, scope: ScopeId, decl: StructuredBinding<'a>) {
        let expr = decl.assign().expr();
        if !expr.is_valid() {
            self.errors.error(decl, Diag::AutoTypeCannotBeDeduced, &[]);
            return;
        }

        let cls = self.table.expr_type_analysis(scope, expr.child_first(), false).unwrap(&self.errors).type_;
        if self.table.cls(cls).is_error {
            self.errors.error(decl, Diag::AutoTypeCannotBeDeduced, &[]);
            return;
        }

        let mut id = Id::from(decl.child_first());

        // Create temp variable to write to.
        let tmp_id = decl.tmp_id();
        let tmp = self.table.alloc_var(SymbolVariable::new(scope, cls, decl.front(), &tmp_id));
        if self.variable_emplace(scope, tmp) {
            self.error_redefinition(scope, decl, tmp);
        }

        for var in cls.scope().non_static_variables_in_declaration_order(self.table) {
            if !id.is_valid() {
                self.errors.error(decl, Diag::StructuredBindingNotEnoughNames, &[]);
                return;
            }
            // Make copy of the variable in local scope.
            let mut sym = self.table.var(var).clone();
            let member = std::mem::replace(&mut sym.identifier, id.str().to_string());
            sym.parent = Some(scope);
            let sym = self.table.alloc_var(sym);
            if self.variable_emplace(scope, sym) {
                self.error_redefinition(scope, decl, sym);
            }
            // Resolve to the tmp variable member.
            self.table.var_mut(sym).identifier = format!("{tmp_id}.{member}");

            id = Id::from(id.next());
        }
        if id.is_valid() {
            self.errors.error(decl, Diag::StructuredBindingTooManyNames, &[]);
        }
    }

    fn parse_var_decl(
        &mut self,
        scope: ScopeId,
        var: VarDecl<'a>,
        offset: &mut i32,
        bitfield_offset: &mut i32,
        bitfield_base: &mut Option<VarId>,
        prefix: &str,
    ) {
        let type_id = var.type_().identifier();
        let type_id_str = type_id.str();

        // Assumes C++ compilation already checked that all declarator uses the same type.
        // Deduce type using only the first declarator.
        let first_decl = Declarator::from(var.child_first_of(NodeType::Declarator));

        let type_ = if type_id_str == "auto" {
            self.table.resolve_auto_type(scope, first_decl)
        } else {
            scope.lookup_class(self.table, type_id, None)
        }
        .unwrap(&self.errors);

        if self.table.cls(type_).is_error {
            self.errors.error(var, Diag::UnknownTypeNameWithArg, &[&type_id_str]);
            return;
        }

        let cls = scope.as_class();

        let attr = resource_type_from_attributes(var.attributes()).unwrap(&self.errors);

        let type_sym = self.table.cls(type_);
        if attr.res_type == ResourceType::UNIFORM_BUF && !type_sym.is_std140_compatible {
            let _note = self.errors.note(type_id, Diag::NoteInUniformBufferDeclaration, &[&type_sym.original]);
            type_.ensure_size_and_align(self.table, Some(&self.errors), false);
        } else if attr.res_type == ResourceType::STORAGE_BUF && !type_sym.is_std430_compatible {
            let _note = self.errors.note(type_id, Diag::NoteInStorageBufferDeclaration, &[&type_sym.original]);
            type_.ensure_size_and_align(self.table, Some(&self.errors), true);
        }

        if let Some(cls) = cls {
            let (srt_type, is_anonymous) = (self.table.cls(cls).srt_type, self.table.cls(cls).is_anonymous);
            if srt_type == ResourceTableType::NONE && attr.srt_type != ResourceTableType::NONE {
                if is_anonymous {
                    self.errors.error(var, Diag::ResourcesNotAllowedInAnonymousStruct, &[]);
                }
                if attr.srt_type != ResourceTableType::VERTEX_IN
                    && attr.srt_type != ResourceTableType::VERTEX_OUT
                    && attr.srt_type != ResourceTableType::FRAGMENT_IN
                    && attr.srt_type != ResourceTableType::FRAGMENT_OUT
                    && attr.srt_type != ResourceTableType::RESOURCE_TABLE
                {
                    self.errors.error(var, Diag::InvalidResourceTypeForResourceTableClass, &[&srt_type.to_str()]);
                }
                self.table.cls_mut(cls).srt_type = attr.srt_type;
            } else if srt_type != attr.srt_type {
                self.errors.error(
                    var,
                    Diag::ExpectedResourceDefinitionOfType,
                    &[&srt_type.to_str(), &attr.srt_type.to_str()],
                );
            }
        } else if attr.res_type == ResourceType::RESOURCE_TABLE {
            // Currently supported as noop for legacy resource table reference getter.
        } else if attr.res_type != ResourceType::NONE {
            self.errors.error(var, Diag::ResourceOutOfClassDeclaration, &[]);
        }

        if attr.condition.is_valid() {
            if attr.res_type == ResourceType::NONE {
                self.errors.error(var, Diag::ConditionAttributeNotOnResource, &[]);
            } else if attr.res_type == ResourceType::SHARED {
                self.errors.error(var, Diag::ConditionAttributeUnsupported, &[&attr.res_type.to_str()]);
            }
        }

        let is_srt_local_ref = self.table.cls(type_).is_srt() && cls.is_none();

        let mut anon_prefix = String::new();
        let mut named_parent = cls;
        let mut is_anonymous = false;
        let mut is_union = false;
        if let Some(cls) = cls {
            is_anonymous = self.table.cls(cls).is_anonymous;
            is_union = self.table.cls(cls).is_union;
            if is_anonymous {
                let prefix = self.anonymous_scope_prefix(cls);
                anon_prefix = prefix.prefix;
                named_parent = prefix.non_anonymous_parent;
            }
        }

        let is_ref = var.is_reference();
        for decl in var.children_of_type::<Declarator>() {
            if is_ref != decl.is_reference() {
                self.errors.error(decl, Diag::ReferenceMixedVarDecl, &[]);
                continue;
            }
            let bitfield = decl.bitfield();

            let mut sym = SymbolVariable::from_declarator(scope, type_, decl, self.table);
            sym.res_type = attr.res_type;
            sym.is_static |= attr.res_type != ResourceType::NONE;
            let tok = sym.loc.tok;
            let sym = self.table.alloc_var(sym);
            if self.variable_emplace(scope, sym) {
                self.error_redefinition(scope, tok, sym);
            }

            if is_srt_local_ref && !is_ref {
                self.errors.error(decl, Diag::ResourceTableMustBeReference, &[]);
            }

            // Capacity attribute.
            if attr.capacity.is_valid() {
                if self.table.var(sym).array_dimensions != 1 {
                    self.errors.error(decl, Diag::CapacityArrayDimensionMismatch, &[]);
                }
                // TODO(fclem): Check that this references a single reachable compilation constant.
                self.table.var_mut(sym).capacity_value = attr.capacity;
            }

            if attr.condition.is_valid() {
                self.table.var_mut(sym).condition = attr.condition;
            }

            // Local References.
            if is_ref && cls.is_none() {
                let stmt = decl.initial_value();
                if stmt.is_valid() && stmt.expr().is_valid() {
                    // Run analysis to check if we bind a temporary.
                    // Run const analysis to check if we bind a const expr.
                    let start = stmt.expr().child_first();
                    let result = self.table.expr_type_analysis(scope, start, true).unwrap(&self.errors);

                    if result.is_temporary && !self.table.cls(result.type_).is_srt() {
                        self.errors.error(decl, Diag::ReferenceCannotBindTemporary, &[]);
                    } else if type_ != result.type_ {
                        self.errors.error(
                            decl,
                            Diag::ReferenceTypeMismatch,
                            &[&self.table.cls(type_).identifier, &self.table.cls(result.type_).identifier],
                        );
                    }

                    let sym = self.table.var_mut(sym);
                    sym.reference_value = stmt.expr();
                    sym.array_dimensions = result.array_dim as i8;
                } else {
                    let id = decl.identifier().str();
                    self.errors.error(decl, Diag::ReferenceVariableRequiresInitializer, &[&id]);
                }
            }

            if cls.is_some() {
                if self.table.var(sym).is_bitfield {
                    let sym_type = self.table.var(sym).type_;
                    if (sym_type != self.table.int_cls && sym_type != self.table.uint_cls)
                        || self.table.var(sym).array_dimensions != 0
                    {
                        self.errors.error(decl, Diag::BitFieldNotIntegral, &[&self.table.cls(sym_type).original]);
                    }
                    let width = bitfield.expr().child_first();
                    if !width.is_valid() {
                        self.errors.error(decl, Diag::ExprNotIntegralConstant, &[]);
                        continue;
                    }
                    let result = self.table.expr_type_analysis(scope, width, false).unwrap(&self.errors);
                    if !result.is_constexpr() {
                        self.errors.error(decl, Diag::ExprNotIntegralConstant, &[]);
                    }
                    let len = result.value.comp_as::<i32>(0);
                    if len > 32 {
                        self.errors.error(decl, Diag::BitFieldSizeTooLarge, &[&len]);
                    } else if len == 0 {
                        self.errors.error(decl, Diag::BitFieldSizeNull, &[]);
                    } else if len < 0 {
                        self.errors.error(decl, Diag::BitFieldSizeNegative, &[&len]);
                    } else {
                        let sym_data = self.table.var_mut(sym);
                        sym_data.bit_length = len;
                        if bitfield_base.is_some() && *bitfield_offset + len <= 32 && !is_union {
                            // Fits in existing bitfield.
                            sym_data.bit_offset = *bitfield_offset;
                            *bitfield_offset += len;
                        } else {
                            // Doesn't fit in existing bitfield or first in bitfield. Start a new bitfield.
                            sym_data.bit_offset = 0;
                            *bitfield_offset = len;
                            *bitfield_base = Some(sym);
                        }
                    }
                } else {
                    // Terminate any in progress bitfield.
                    *bitfield_base = None;
                }

                match *bitfield_base {
                    Some(base) if self.table.var(sym).bit_offset != 0 => {
                        // Bitfield members copy their offset from the first bitfield member.
                        self.table.var_mut(sym).offset = self.table.var(base).offset;
                    }
                    _ => sym.set_offset(self.table, is_union, offset),
                }

                // Alias to the first, non-anonymous parent.
                if is_anonymous
                    && let Some(named_parent) = named_parent
                    && self.variable_emplace(named_parent.scope(), sym)
                {
                    self.errors.error(tok, Diag::Redefinition, &[&self.table.var(sym).identifier]);
                }

                if let Some(base) = *bitfield_base {
                    // Alias to the first member of the bitfield, so that it gets the same accessor decoration below.
                    self.table.var_mut(sym).identifier = self.table.var(base).original.clone();
                }

                if is_anonymous || is_union {
                    // Append accessor function.
                    let suffix = if is_union { "()" } else { "" };
                    let prefix = if is_union { "_" } else { "" };
                    // Rename to the resolved symbol.
                    let sym = self.table.var_mut(sym);
                    sym.identifier = format!("{anon_prefix}{prefix}{}{suffix}", sym.identifier);

                    if sym.is_static {
                        self.errors.error(
                            var,
                            Diag::StaticDataMemberNotAllowed,
                            &[
                                &decl.identifier().str(),
                                &(if is_anonymous { "anonymous" } else { "local" }),
                                &(if is_union { "union" } else { "struct" }),
                            ],
                        );
                    }
                }

                if bitfield_base.is_some() {
                    // Note: we mutate assignments into bitfieldInsert in a second pass.
                    let sym = self.table.var_mut(sym);
                    let accessor = format!(".bitfieldExtract({}, {})", sym.bit_offset, sym.bit_length);
                    sym.identifier += &accessor;
                }
            }

            if self.table.var(sym).is_static
                && (attr.res_type == ResourceType::VERT_ATTR_OUT || attr.res_type == ResourceType::FRAG_OUT)
            {
                self.table.var_mut(sym).identifier.insert_str(0, prefix);
            }

            if self.table.var(sym).is_constexpr {
                if self.table.var(sym).array_dimensions > 0 {
                    self.errors.error(decl.array(), Diag::ConstexprVarMustNotBeArray, &[]);
                }

                let result = self.initialize_constexpr(scope, self.table.var(sym).type_, decl);
                // For now demote constexpr if we couldn't deduce its value.
                if result.is_constexpr() {
                    self.table.var_mut(sym).value = result.value;
                }

                let sym = self.table.var(sym);
                if !sym.is_static {
                    if sym.parent_class().is_some() {
                        self.errors.error(var.type_(), Diag::ConstexprMemberNonStatic, &[]);
                    } else if sym.parent.is_some_and(|parent| parent.parent_function(self.table).is_some()) {
                        // Only case where its fine.
                    } else {
                        // Could be allowed if compiler can make them also static.
                        // This is required for MSL where we have a wrapper class.
                        self.errors.error(var.type_(), Diag::ConstexprGlobalNonStatic, &[]);
                    }
                }
            }
        }
    }

    fn eval_scalar_initializer_list(&self, scope: ScopeId, cls: ClsId, list: InitializerList<'a>) -> ExpressionResult {
        if list.is_empty() {
            return cls.into();
        }
        if list.child_count() != 1 {
            self.errors.error(list, Diag::ExpectedScalarInitializer, &[]);
            return cls.into();
        }
        let init = Initializer::from(list.child_first());
        if init.is_valid() {
            let node = init.child_first();
            if node.type_() == NodeType::InitializerList {
                return self.eval_scalar_initializer_list(scope, cls, InitializerList::from(node));
            }
            return self.table.expr_type_analysis(scope, node.child_first(), false).unwrap(&self.errors);
        }
        cls.into()
    }

    fn initialize_assign(&self, scope: ScopeId, cls: ClsId, assign: AssignStmt<'a>) -> ExpressionResult {
        let list = assign.initializer_list();
        if list.is_valid() {
            self.eval_scalar_initializer_list(scope, cls, list)
        } else {
            self.table.expr_type_analysis(scope, assign.expr().child_first(), false).unwrap(&self.errors)
        }
    }

    fn initialize_constexpr(&self, scope: ScopeId, cls: ClsId, decl: Declarator<'a>) -> ExpressionResult {
        let table = &*self.table;
        let valid_types = [
            table.int_cls,
            table.int2_cls,
            table.int3_cls,
            table.int4_cls,
            table.uint_cls,
            table.uint2_cls,
            table.uint3_cls,
            table.uint4_cls,
            table.bool_cls,
            table.bool2_cls,
            table.bool3_cls,
            table.bool4_cls,
            table.float_cls,
            table.float2_cls,
            table.float3_cls,
            table.float4_cls,
        ];
        if !valid_types.contains(&cls) {
            self.errors.error(decl, Diag::ConstexprVarMustBeValidType, &[]);
            return table.err_cls.into();
        }

        let mut result = ExpressionResult::from(cls);
        let assign = decl.initial_value();
        let list = decl.initializer_list();
        if assign.is_valid() {
            result = self.initialize_assign(scope, cls, assign);
        } else if list.is_valid() {
            result = self.eval_scalar_initializer_list(scope, cls, list);
        }

        let id = decl.identifier().str();
        if result.type_ != cls {
            self.errors.error(
                decl,
                Diag::ConstexprVarMustBeInitializedByCorrectType,
                &[&id, &table.cls(cls).original, &table.cls(result.type_).original],
            );
        } else if !result.is_constexpr() {
            self.errors.error(decl, Diag::ConstexprVarMustBeInitializedByConstantExpr, &[&id]);
        }

        result
    }

    /// The way from the first named class around `cls` to the members of `cls`, and that class.
    fn anonymous_scope_prefix(&self, cls: ClsId) -> AnonScopePrefix {
        let mut prefix = String::new();
        let mut cls = cls;
        // Support multiple nesting level.
        loop {
            // Union members need to go through the getter functions.
            let sym = self.table.cls(cls);
            let parent = sym.parent.and_then(ScopeId::as_class);
            let parent_sym = parent.map(|parent| self.table.cls(parent));
            let access = parent_sym.is_some_and(|parent| parent.is_union && parent.is_anonymous);
            let (get, call) = if access { ("_", "()") } else { ("", "") };
            prefix = format!("{get}{}_{call}.{prefix}", sym.original);
            match parent {
                Some(parent) if parent_sym.is_some_and(|parent| parent.is_anonymous) => cls = parent,
                _ => return AnonScopePrefix { prefix, non_anonymous_parent: parent },
            }
        }
    }
}

impl<'a> SymbolTable<'a> {
    /// Adds what the file of `node` (its root) declares. Fails if there is an error, even one reported before.
    pub fn parse(&mut self, node: LocalScope<'a>, err_handler: &'a ErrorHandler) -> Result<(), ParserException> {
        let root = self.root;
        let mut symbol_parser = SymbolParser { errors: NodeErrorHandler::new(err_handler), table: self };
        // Without these the answers would be guesses.
        if let Some(name) = NOT_PORTED.first() {
            symbol_parser.errors.error_msg(node, &format!("not ported: {name}"));
            return Err(ParserException);
        }
        symbol_parser.parse_scope(root, node.into(), "", TemplateInst::default());

        if err_handler.has_error() {
            return Err(ParserException);
        }
        Ok(())
    }
}
