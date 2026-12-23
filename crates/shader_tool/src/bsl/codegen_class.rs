// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/bsl/codegen.cc (v5.3.1), lines 1147-1654 and 2870-3302.

//! The part of `CodegenContext` that writes enums, classes and unions, resolves identifiers to the symbols' names, and
//! collects the metadata of the resource classes. The rest is in `codegen.rs`.
//!
//! `id_type_resolved(string, ...)` of the original is `id_type_resolved_str` here.

use super::codegen::{CodegenContext, trivia};
use super::diagnostic::Diag;
use super::resource::{ResourceTableType, ResourceType, resource_type_from_attributes};
use super::source_location::SourceLocation;
use super::symbol_class::SymbolClass;
use super::symbol_scope::ArgOrParamList;
use super::symbol_table::{ClsId, FunId, ScopeId, VarId};
use crate::ast::{
    ArrayDecl, Attr, AttrList, ClassDecl, Declarator, EnumValue, Expr, FuncDecl, IdQualified, LocalScope, LocalVar,
    NodeType, Subscript, VarDecl,
};
use crate::lexit::TokenType;
use crate::metadata;
use crate::token::Token;

fn size_to_float_vec_type_str(member_size: i32) -> &'static str {
    match member_size {
        4 => "float",
        8 => "float2",
        12 => "float3",
        16 => "float4",
        _ => "ERROR",
    }
}

/// The offset and the size of each `float4` (or less, for the last one) a union of `size` bytes is made of.
fn union_slots(size: i32) -> impl Iterator<Item = (i32, i32)> {
    (0..size).step_by(16).map(move |i| (i, (size - i).min(16)))
}

fn default_value(type_: &SymbolClass<'_>) -> String {
    match type_.identifier.as_str() {
        "float" => "0.0f".to_string(),
        "uint" | "uchar" => "0u".to_string(),
        "int" | "char" => "0".to_string(),
        "bool" => "false".to_string(),
        id if type_.is_builtin() => format!("{id}(0)"),
        id => format!("{id}_ctor_()"),
    }
}

/// Return temp variable name for a given index.
fn get_temp_name(index: usize) -> String {
    let mut name = String::new();
    // Shift to 1-based for the bijective base-26 math.
    let mut n = index + 1;
    while n > 0 {
        n -= 1;
        // Map 0-25 to 'a'-'z'.
        name.push(char::from(b'a' + (n % 26) as u8));
        n /= 26;
    }
    name
}

fn union_data_access(member_offset: i32, member_size: i32, union_size: i32) -> String {
    let swizzle = match (member_size, member_offset % 16) {
        (12, _) => ".xyz",
        (8, 0) => ".xy",
        (8, _) => ".zw",
        // Special case if last member is a scalar.
        (4, 0) if union_size - member_offset == 4 => "",
        (4, 0) => ".x",
        (4, 4) => ".y",
        (4, 8) => ".z",
        (4, 12) => ".w",
        _ => "",
    };
    format!("_{}{swizzle}", member_offset / 16)
}

fn member_from_float(member_type: &SymbolClass<'_>, access: &str) -> String {
    // Account for trivial types.
    let type_ = member_type.identifier.as_str();

    if type_.starts_with("uint") {
        return format!("floatBitsToUint({access})");
    }
    if type_.starts_with("int") {
        return format!("floatBitsToInt({access})");
    }
    if type_ == "bool32_t" {
        return format!("{access} != 0");
    }
    access.to_string()
}

fn member_to_float(member_type: &SymbolClass<'_>, access: &str) -> String {
    // Account for trivial types.
    let type_ = member_type.identifier.as_str();

    if type_.starts_with("uint") {
        return format!("uintBitsToFloat({access})");
    }
    if type_.starts_with("int") {
        return format!("intBitsToFloat({access})");
    }
    if type_ == "bool32_t" {
        return format!("intBitsToFloat(int({access}))");
    }
    access.to_string()
}

fn parse_frequency(frequency: Expr<'_>) -> String {
    if frequency.is_valid() { frequency.str().to_string() } else { "PASS".to_string() }
}

impl<'a> CodegenContext<'_, 'a> {
    pub(super) fn enum_decl(&mut self, decl: ClassDecl<'a>, scope: ScopeId) {
        // Default to parent scope for anonymous enums.
        let mut body_scope = scope;
        let id = decl.identifier();
        if id.is_valid() {
            let Some(id_scope) = self.table.scope(scope).scopes.get(id.str()).copied() else {
                self.errors.error(decl, Diag::CompilerErrorChildScopeNotFound, &[]);
                return;
            };
            body_scope = id_scope;
        }
        let enum_cls = if id.is_valid() { body_scope.as_class() } else { None };
        let body = decl.body();

        let type_ = decl.parent_class();

        if let Some(enum_cls) = enum_cls {
            // Compatibility with previous BSL version, which the original means to remove.
            let enum_id = &self.table.cls(enum_cls).identifier;
            self.builder.ss += &format!("\n#define {enum_id} {}\n", type_.str());
        }

        self.jump_to(decl.front());

        // Treat enum values as static variables.
        for val in body.children_of_type::<EnumValue<'a>>() {
            self.line(val.front());
            let type_str = format!("static constexpr {}", type_.str());
            self.builder.push_str(&type_str);
            // Pretty align.
            let spaces = val.front().char_number().saturating_sub(type_str.len()).max(1);
            self.builder.ss += &" ".repeat(spaces);

            let var = self.id_var_decl_resolved(val.identifier(), body_scope);
            let value = format!(" = {}", self.table.var(var).value_str());
            self.builder.push_str(&value);
            self.builder.push_str(";");
        }
    }

    /// `nested_id` is 0 by default. `inst_cls`: the resolved, templated class instance, null by default.
    pub(super) fn class_decl(&mut self, decl: ClassDecl<'a>, scope: ScopeId, nested_id: i32, inst_cls: Option<ClsId>) {
        if decl.is_enum() {
            self.enum_decl(decl, scope);
            return;
        }

        let cls = inst_cls.unwrap_or_else(|| {
            if decl.identifier().is_valid() {
                scope.lookup_class(self.table, decl.identifier(), None).unwrap(&self.errors)
            } else {
                let cls = self.table.scope(scope).lookup_class_str(&format!("a{nested_id}"));
                cls.unwrap_or(self.table.err_cls)
            }
        });
        if self.table.cls(cls).is_error {
            self.errors.error(decl, Diag::UnknownClassInstantiation, &[]);
            return;
        }

        let body = decl.body();

        // First emit nested classes.
        for (class_id, nested) in (0_i32..).zip(body.children_of_type::<ClassDecl<'a>>()) {
            self.class_decl(nested, cls.scope(), class_id, None);
        }

        if self.table.cls(cls).is_srt() {
            self.generate_srt_placeholder_macros(cls);
            self.lint_compilation_constant_redefinition(cls);
        }

        // Emit static variables.
        for var in body.children_of_type::<VarDecl<'a>>() {
            if var.type_().is_static() {
                self.var_decl(var, cls.scope(), true);
            }
        }

        // Rollback to front.
        self.jump_to(decl.front());

        // Then emit the class itself.
        let keyword = format!("struct{}", trivia(self.builder.curr));
        self.builder.push_str(&keyword);

        self.skip_node(decl.attributes());

        let this = self.table.cls(cls);
        let is_union = this.is_union;
        if this.is_anonymous {
            self.builder.ss += &format!("{} ", this.identifier);
        } else {
            self.builder.push_str(&format!("{}{}", this.identifier, trivia(decl.identifier())));
        }

        self.builder.curr = body.front();
        self.match_if('{');

        if is_union {
            self.union_members_decl(cls);
        } else {
            self.class_members_decl(decl, cls);
        }

        self.jump_to(body.back());
        self.match_if('}');
        self.match_if(';');

        self.line(body.front());
        let constructor = self.class_default_constructor(decl, cls);
        self.builder.ss += &constructor;
        self.builder.ss += "\n";

        if is_union {
            self.builder.ss += "\n";
            let _note = self.errors.note(decl, Diag::NoteDeclarationUnionRequested, &[&decl.identifier().str()]);

            // Emit getter and setters.
            for var in cls.scope().non_static_variables_in_declaration_order(self.table) {
                let getter = self.union_getter(cls, var);
                let setter = self.union_setter(cls, var);
                self.builder.ss += &format!("{getter}\n{setter}\n");
            }
        } else {
            // Emit function prototypes.
            if body.child_first_of(NodeType::FuncDecl).is_valid() {
                // Prototypes are not needed with MSL wrapper class.
                self.builder.ss += "\n#ifndef GPU_METAL\n";
                for func in body.children_of_type::<FuncDecl<'a>>() {
                    self.func_forward_decl_of_decl(func, cls.scope());
                }
                self.builder.ss += "#endif\n";
            }
            // Emit function members.
            for func in body.children_of_type::<FuncDecl<'a>>() {
                self.func_decl(func, cls.scope(), None);
            }
        }
    }

    fn class_members_decl(&mut self, decl: ClassDecl<'a>, cls: ClsId) {
        let body = decl.body();
        // Emit member variables.
        let mut member_count = 0;
        let mut class_id = 0;
        for node in body.children_range() {
            match node.type_() {
                NodeType::VarDecl => {
                    let decl = VarDecl::from(node);
                    if !decl.type_().is_static() {
                        member_count += i32::from(self.var_decl(decl, cls.scope(), true));
                    }
                }
                NodeType::ClassDecl => {
                    let decl = ClassDecl::from(node);
                    if decl.is_anonymous() && !decl.is_enum() {
                        // Anonymous class are instantiated as regular members.
                        self.jump_to(decl.front());
                        let id = format!("a{class_id}");
                        self.id_type_resolved_str(&id, cls.scope());
                        self.builder.ss += &format!(" {id}_;");
                        member_count += 1;
                    }
                    class_id += 1;
                }
                _ => {}
            }
        }

        if member_count == 0 {
            // Add padding member. Empty class are invalid in GLSL.
            self.builder.ss += "int _pad;";
        }

        if self.table.cls(cls).is_srt() {
            self.parse_class_metadata(cls, body);
        }
    }

    fn lint_compilation_constant_redefinition(&self, cls: ClsId) {
        self.lint_compilation_constants_of(cls, &mut Vec::new(), &mut Vec::new());
    }

    /// The lambda `check_class` of the function above. `visited_srt`: avoid infinite loops or redundant visit.
    fn lint_compilation_constants_of(
        &self,
        cls: ClsId,
        compilation_constants: &mut Vec<VarId>,
        visited_srt: &mut Vec<ClsId>,
    ) {
        if visited_srt.contains(&cls) {
            return;
        }
        visited_srt.push(cls);

        // In the order of the reference build's hash table.
        for (_, _, var) in self.table.cls(cls).variables.iter_hash_order() {
            let member = self.table.var(var);
            if member.is_compilation_const {
                // Check for duplicate O(N^2).
                for other in compilation_constants.iter() {
                    let other = self.table.var(*other);
                    if other.original == member.original {
                        let _note = self.errors.note(other.loc.tok, Diag::CompilationConstantPreviousDecl, &[&""]);
                        self.errors.error(member.loc.tok, Diag::CompilationConstantRedefinition, &[&member.original]);
                    }
                }
                compilation_constants.push(var);
            }
            if self.table.cls(member.type_).srt_type == ResourceTableType::RESOURCE_TABLE {
                // Recurse.
                self.lint_compilation_constants_of(member.type_, compilation_constants, visited_srt);
            }
        }
    }

    fn generate_srt_placeholder_macros(&mut self, cls: ClsId) {
        let cls = self.table.cls(cls);
        let cls_id = &cls.identifier;
        let mut access_macros = "#pragma resource_access ".to_string();
        // In the order of the reference build's hash table.
        for (_, _, var) in cls.variables.iter_hash_order() {
            let member = self.table.var(var);
            let type_ = self.table.cls(member.type_);
            access_macros += &format!(" access_{cls_id}_{}()", member.identifier);
            if type_.is_srt() {
                access_macros += &format!(" {}_ctor_()", type_.identifier);
            } else {
                access_macros += &format!(" {}", member.identifier);
            }
        }

        self.builder.ss += &format!("\n{access_macros}\n");
        self.builder.ss += &format!("\n#pragma resource_defines {cls_id}\n");
    }

    fn union_members_decl(&mut self, cls: ClsId) {
        for (i, member_size) in union_slots(self.table.cls(cls).size) {
            self.builder.ss += &format!("{} _{}; ", size_to_float_vec_type_str(member_size), i / 16);
        }
    }

    fn union_ctor(&self, cls: ClsId) -> String {
        let mut members = String::new();
        for (i, member_size) in union_slots(self.table.cls(cls).size) {
            let root = self.table.scope(self.table.root);
            let type_ = root.lookup_class_str(size_to_float_vec_type_str(member_size));
            let value = self.default_value(type_.unwrap_or(self.table.err_cls));
            members += &format!("r._{}={value};", i / 16);
        }
        members
    }

    pub(super) fn default_value(&self, type_: ClsId) -> String {
        default_value(self.table.cls(type_))
    }

    /// Also moves the output to each anonymous class in `decl`, as the original does.
    fn class_default_constructor(&mut self, decl: ClassDecl<'a>, cls: ClsId) -> String {
        let mut members = String::new();
        if self.table.cls(cls).is_union {
            members = self.union_ctor(cls);
        } else {
            let mut class_id = 0;
            for node in decl.body().children_range() {
                match node.type_() {
                    NodeType::VarDecl => {
                        let decl = VarDecl::from(node);
                        if !decl.type_().is_static() {
                            let type_ = self.id_type_lookup_resolved(decl.type_().identifier(), cls.scope());
                            for d in decl.children_of_type::<Declarator<'a>>() {
                                members += &self.member_default_value(d, type_, cls);
                            }
                        }
                    }
                    NodeType::ClassDecl => {
                        let decl = ClassDecl::from(node);
                        if decl.is_anonymous() && !decl.is_enum() {
                            // Anonymous class are instantiated as regular members.
                            self.jump_to(decl.front());
                            let type_id = format!("a{class_id}");
                            let type_ = self.table.cls(cls).lookup_class_str(&type_id);
                            let value = self.default_value(type_.unwrap_or(self.table.err_cls));
                            members += &format!("r.{type_id}_={value};");
                        }
                        class_id += 1;
                    }
                    _ => {}
                }
            }

            if members.is_empty() {
                // Empty struct will have a padding int.
                members += "r._pad=0;";
            }
        }

        let cls_id = &self.table.cls(cls).identifier;
        format!("{cls_id} {cls_id}_ctor_() {{{cls_id} r;{members}return r;}}")
    }

    /// The statements that give the member `d` of `cls` its default value, in a loop for each array dimension.
    /// (The body of the innermost loop of `class_default_constructor` in the original.)
    fn member_default_value(&self, d: Declarator<'a>, type_: ClsId, cls: ClsId) -> String {
        let var = self.table.var(cls.scope().lookup_variable(self.table, d.identifier()));
        if var.is_static || var.bit_offset != 0 {
            return String::new();
        }
        let mut members = String::new();
        let mut access = String::new();
        let mut close = String::new();
        let mut dim = 0;
        let mut sub = d.array().sub();
        while sub.is_valid() {
            let len = if var.capacity_value.is_valid() {
                format!("SRT_CONSTANT_{}", var.capacity_value.str())
            } else {
                sub.expr().str().to_string()
            };
            let index = get_temp_name(dim);
            dim += 1;
            members += &format!("for(int {index} =0;{index} < {len};++{index}) {{");
            close += "}";
            access += &format!("[{index}]");
            sub = Subscript::from(sub.next());
        }
        members += &format!("r.{}{access}={};", var.original, self.default_value(type_));
        members + &close
    }

    fn union_getter(&self, union_type: ClsId, member: VarId) -> String {
        let union_type = self.table.cls(union_type);
        let member = self.table.var(member);
        let member_type = self.table.cls(member.type_);
        let fn_type_id = &member_type.identifier;
        let mut fn_body = "{\n".to_string();
        if member_type.is_builtin() {
            if member.array_dimensions > 0 {
                self.errors.error(member.loc.tok, Diag::UnionArrayUnsupported, &[]);
            }
            let access = format!("this_.{}", union_data_access(member.offset, member_type.size, union_type.size));
            fn_body += &format!("  return {};\n", member_from_float(member_type, &access));
        } else {
            // Declare return variable of the same type as the accessed member.
            fn_body += &format!("  {fn_type_id} r;\n");
            for var in member.type_.get_all_members_flat(self.table).unwrap(&self.errors) {
                let type_ = self.table.cls(var.type_);
                let access = format!("this_.{}", union_data_access(var.absolute_offset, type_.size, union_type.size));
                fn_body += &format!("  r.{} = {};\n", var.path, member_from_float(type_, &access));
            }
            fn_body += "  return r;\n";
        }
        fn_body += "}";
        format!("{fn_type_id} _{}({} this_) {fn_body}", member.original, union_type.identifier)
    }

    fn union_setter(&self, union_type: ClsId, member: VarId) -> String {
        let union_type = self.table.cls(union_type);
        let member = self.table.var(member);
        let member_type = self.table.cls(member.type_);
        let mut fn_body = "{\n".to_string();
        if member_type.is_builtin() {
            if member.array_dimensions > 0 {
                self.errors.error(member.loc.tok, Diag::UnionArrayUnsupported, &[]);
            }
            let to_var = union_data_access(member.offset, member_type.size, union_type.size);
            // Kept from the original: `v` is the value itself here, and yet its "member" is read.
            let access = format!("v.{}", member.original);
            fn_body += &format!("  this_.{to_var} = {};\n", member_to_float(member_type, &access));
        } else {
            for var in member.type_.get_all_members_flat(self.table).unwrap(&self.errors) {
                let type_ = self.table.cls(var.type_);
                let to_var = union_data_access(var.absolute_offset, type_.size, union_type.size);
                let access = format!("v.{}", var.path);
                fn_body += &format!("  this_.{to_var} = {};\n", member_to_float(type_, &access));
            }
        }
        fn_body += "}";
        format!(
            "void _{}_set_({} &this_, {} v) {fn_body}",
            member.original, union_type.identifier, member_type.identifier
        )
    }

    // The original goes on with `func_forward_decl` here: codegen.rs. What follows is from its line 2870 on.

    /// The text of `tok` if it is of that type, else nothing.
    pub(super) fn opt_str(&self, tok: Token<'a>, type_: TokenType) -> &'a str {
        if tok == type_ { tok.str_with_whitespace() } else { "" }
    }

    pub(super) fn id_type_lookup_resolved(&self, id: IdQualified<'a>, scope: ScopeId) -> ClsId {
        debug_assert!(id.is_valid());
        let cls_id = scope.lookup_class(self.table, id, None).unwrap(&self.errors);
        let cls = self.table.cls(cls_id);
        if cls.template_data.is_some() && !id.template_params().is_valid() {
            self.errors.error(id, Diag::TemplateMissingExplicitArguments, &[]);
        } else if cls.is_error {
            self.errors.error(id, Diag::UnknownTypeNameWithArg, &[]);
        }
        cls_id
    }

    pub(super) fn id_type_resolved(&mut self, id: IdQualified<'a>, scope: ScopeId) -> ClsId {
        let cls_resolved = self.id_type_lookup_resolved(id, scope);
        self.builder.curr = id.back();
        self.builder.push_str(&format!("{}{}", self.table.cls(cls_resolved).identifier, trivia(id)));
        cls_resolved
    }

    /// `id_type_resolved(string, ...)`. Lookup only in the given scope.
    pub(super) fn id_type_resolved_str(&mut self, id: &str, scope: ScopeId) -> ClsId {
        let cls = self.table.scope(scope).classes.symbol(id);
        debug_assert!(cls.is_some());
        let cls = cls.unwrap_or(self.table.err_cls);
        self.builder.ss += &self.table.cls(cls).identifier;
        cls
    }

    /// The error function if there is none, never null. `loc` is null by default.
    pub(super) fn id_func_resolved_lookup(
        &self,
        id: IdQualified<'a>,
        params: impl ArgOrParamList<'a>,
        scope: ScopeId,
        param_scope: ScopeId,
        loc: Option<SourceLocation<'a>>,
    ) -> FunId {
        debug_assert!(id.is_valid());
        scope.lookup_function_overload(self.table, id, params, param_scope, loc).unwrap(&self.errors)
    }

    /// `loc` is null by default.
    pub(super) fn id_func_resolved(
        &mut self,
        id: IdQualified<'a>,
        params: impl ArgOrParamList<'a>,
        scope: ScopeId,
        param_scope: ScopeId,
        loc: Option<SourceLocation<'a>>,
    ) -> FunId {
        let func = self.id_func_resolved_lookup(id, params, scope, param_scope, loc);
        self.builder.curr = id.back();
        self.builder.push_str(&format!("{}{}", self.table.fun(func).identifier, trivia(id)));
        func
    }

    /// Resolve a variable in an expression.
    pub(super) fn id_var_resolved(&mut self, id: IdQualified<'a>, scope: ScopeId) -> VarId {
        debug_assert!(id.is_valid());
        let var_id = scope.lookup_variable(self.table, id);
        let var = self.table.var(var_id);
        if var.is_error {
            self.errors.error(id, Diag::UnknownVariable, &[&id.str()]);
            self.builder.push_node(id);
            return var_id;
        }

        if var.is_constexpr {
            self.builder.ss += &(var.value_str() + trivia(id));
            return var_id;
        }

        let type_ = self.table.cls(var.type_);
        if type_.is_srt() {
            if id.back().next() == TokenType::Dot && id.parent().next().next().type_() != NodeType::FuncCall {
                // Remove access to SRT type (makes the resource global).
                self.skip_node(id);
            } else {
                // SRT type is used in an expression (likely as function argument). Call the ctor.
                self.builder.push_str(&format!("{}_ctor_(){}", type_.identifier, trivia(id)));
            }
            return var_id;
        }

        if var.reference_value.is_valid() {
            self.builder.push_str(&format!("{}{}", var.reference_value.str(), trivia(id)));
            return var_id;
        }

        let preceded_by_dot = id.front().prev() == '.';
        if !var.is_static && !preceded_by_dot && var.parent_class().is_some() {
            self.builder.ss += "this_.";
        }

        self.builder.curr = id.back();
        self.builder.push_str(&format!("{}{}", var.identifier, trivia(id)));
        var_id
    }

    /// Resolve a variable in a declaration.
    pub(super) fn id_var_decl_resolved(&mut self, id: IdQualified<'a>, scope: ScopeId) -> VarId {
        debug_assert!(id.is_valid());
        let var_id = scope.lookup_variable(self.table, id);
        let var = self.table.var(var_id);
        if var.is_error {
            self.errors.error(id, Diag::UnknownVariable, &[&id.str()]);
            self.builder.push_node(id);
            return var_id;
        }

        // Note we only resolve static variable.
        if var.is_static {
            self.builder.curr = id.back();
            self.builder.push_str(&format!("{}{}", var.identifier, trivia(id)));
        } else {
            self.builder.push_node(id);
        }
        var_id
    }

    // --- Metadata Parsing ---

    fn parse_class_metadata(&mut self, cls: ClsId, body: LocalScope<'a>) {
        let this = self.table.cls(cls);
        let name = &this.identifier;
        let mut srt = metadata::ResourceTable { name: name.clone(), ..Default::default() };
        let mut vertex_in = metadata::VertexInputs { name: name.clone(), ..Default::default() };
        let mut vertex_out = metadata::StageInterface { name: name.clone(), ..Default::default() };
        let mut fragment_out = metadata::FragmentOutputs { name: name.clone(), ..Default::default() };
        let mut fragment_in = metadata::FragmentInputs { name: name.clone(), ..Default::default() };

        for decl in body.children_of_type::<VarDecl<'a>>() {
            let d = Declarator::from(decl.child_first_of(NodeType::Declarator));
            let var = self.table.var(cls.scope().lookup_variable(self.table, d.identifier()));
            let type_name = &self.table.cls(var.type_).identifier;
            let var_name = &var.identifier;
            let attributes = decl.attributes();
            match this.srt_type {
                ResourceTableType::RESOURCE_TABLE => {
                    srt.items.push(self.parse_resource(attributes, type_name, var_name, d.array(), cls));
                }
                ResourceTableType::VERTEX_IN => {
                    vertex_in.items.push(self.parse_vertex_input(attributes, type_name, var_name, cls));
                }
                ResourceTableType::VERTEX_OUT => {
                    vertex_out.items.push(self.parse_vertex_output(attributes, type_name, var_name));
                }
                ResourceTableType::FRAGMENT_OUT => {
                    fragment_out.items.push(self.parse_fragment_output(attributes, type_name, var_name));
                }
                ResourceTableType::FRAGMENT_IN => {
                    fragment_in.items.push(self.parse_fragment_input(attributes, type_name, var_name));
                }
                ResourceTableType::ENTRY_POINT | ResourceTableType::NONE => {}
            }
        }

        match this.srt_type {
            ResourceTableType::RESOURCE_TABLE => self.metadata.resource_tables.push(srt),
            ResourceTableType::VERTEX_IN => self.metadata.vertex_inputs.push(vertex_in),
            ResourceTableType::VERTEX_OUT => self.metadata.stage_interfaces.push(vertex_out),
            ResourceTableType::FRAGMENT_OUT => self.metadata.fragment_outputs.push(fragment_out),
            ResourceTableType::FRAGMENT_IN => self.metadata.fragment_inputs.push(fragment_in),
            ResourceTableType::ENTRY_POINT | ResourceTableType::NONE => {}
        }
    }

    fn parse_vertex_input(
        &self,
        attributes: AttrList<'a>,
        type_: &str,
        name: &str,
        cls: ClsId,
    ) -> metadata::ParsedVertInput {
        let attr = resource_type_from_attributes(attributes).unwrap(&self.errors);
        metadata::ParsedVertInput {
            line: 0,
            var_type: type_.to_string(),
            var_name: name.to_string(),
            slot: attr.param1.str().to_string(),
            res_condition: self.parse_condition(cls.scope(), attr.condition),
        }
    }

    fn parse_vertex_output(&self, attributes: AttrList<'a>, type_: &str, name: &str) -> metadata::ParsedAttribute {
        let attr = resource_type_from_attributes(attributes).unwrap(&self.errors);
        metadata::ParsedAttribute {
            line: 0,
            var_type: type_.to_string(),
            var_name: name.to_string(),
            interpolation_mode: attr.attr.str().to_string(),
        }
    }

    fn parse_fragment_output(&self, attributes: AttrList<'a>, type_: &str, name: &str) -> metadata::ParsedFragOuput {
        let attr = resource_type_from_attributes(attributes).unwrap(&self.errors);
        metadata::ParsedFragOuput {
            line: 0,
            var_type: type_.to_string(),
            var_name: name.to_string(),
            slot: attr.param1.str().to_string(),
            dual_source: attr.dual_source_index.str().to_string(),
            raster_order_group: attr.raster_order_group.str().to_string(),
        }
    }

    fn parse_fragment_input(&self, attributes: AttrList<'a>, type_: &str, name: &str) -> metadata::ParsedFragInput {
        let attr = resource_type_from_attributes(attributes).unwrap(&self.errors);
        metadata::ParsedFragInput {
            line: 0,
            var_type: type_.to_string(),
            var_name: name.to_string(),
            slot: attr.param1.str().to_string(),
            image_type: attr.param2.str().to_string(),
            raster_order_group: attr.raster_order_group.str().to_string(),
        }
    }

    fn parse_image_format(&self, cls: ClsId, expr: Expr<'a>) -> String {
        let var = LocalVar::from(expr.child_first());
        if var.is_valid() {
            let sym = self.table.var(cls.scope().lookup_variable(self.table, var.identifier()));
            if sym.is_macro {
                // This could be a macro. Don't make an error.
                return expr.str().to_string();
            }
            if sym.is_constexpr {
                let enum_val = sym.value.comp_as::<i32>(0);
                if let Some(format) = self.table.image_formats.get(&enum_val) {
                    return format.clone();
                }
            }
        }
        self.errors.error(expr, Diag::ExpectedImageFormat, &[]);
        "0".to_string()
    }

    fn array_size_to_string(&self, array: ArrayDecl<'a>, scope: ScopeId) -> String {
        if !array.is_valid() {
            return String::new();
        }

        let mut str = String::new();
        for sub in array.children_of_type::<Subscript<'a>>() {
            if !sub.expr().is_valid() {
                str += sub.str();
                continue;
            }
            // As in the original, an error of the analysis itself is not reported.
            let result = self.table.expr_type_analysis(scope, sub.expr().child_first(), false).value;
            if !result.is_constexpr() {
                self.errors.error(sub.expr(), Diag::ArraySizeNotConstantExpression, &[]);
            } else if result.type_ == self.table.int_cls || result.type_ == self.table.uint_cls {
                str += &format!("[{}]", result.value.comp_as::<i32>(0));
            } else {
                self.errors.error(sub.expr(), Diag::SubscriptNotInt, &[]);
            }
        }
        str
    }

    fn parse_resource(
        &self,
        attributes: AttrList<'a>,
        type_: &str,
        name: &str,
        array: ArrayDecl<'a>,
        cls: ClsId,
    ) -> metadata::ParsedResource {
        let attr = resource_type_from_attributes(attributes).unwrap(&self.errors);
        // What all of them have. In the original's order: the first error is the one that is shown.
        let common = || metadata::ParsedResource {
            line: 0,
            var_type: type_.to_string(),
            var_name: name.to_string(),
            var_array: self.array_size_to_string(array, cls.scope()),
            res_type: attr.attr.identifier().str().to_string(),
            res_condition: self.parse_condition(cls.scope(), attr.condition),
            ..Default::default()
        };
        match attr.res_type {
            ResourceType::LEGACY_INFO
            | ResourceType::RESOURCE_TABLE
            | ResourceType::COMPILATION_CONST
            | ResourceType::PUSH_CONST
            | ResourceType::SHARED => common(),
            ResourceType::SPECIALIZATION_CONST => {
                metadata::ParsedResource { res_value: attr.param1.str().to_string(), ..common() }
            }
            ResourceType::ACCELERATION_STRUCTURE | ResourceType::SAMPLER | ResourceType::UNIFORM_BUF => {
                metadata::ParsedResource {
                    res_slot: attr.param1.str().to_string(),
                    res_frequency: parse_frequency(attr.frequency),
                    ..common()
                }
            }
            ResourceType::STORAGE_BUF => metadata::ParsedResource {
                res_slot: attr.param1.str().to_string(),
                res_qualifier: attr.param2.str().to_string(),
                res_frequency: parse_frequency(attr.frequency),
                ..common()
            },
            ResourceType::IMAGE => {
                let mut resource = common();
                resource.res_slot = attr.param1.str().to_string();
                resource.res_qualifier = attr.param2.str().to_string();
                resource.res_format = self.parse_image_format(cls, attr.param3);
                resource.res_frequency = parse_frequency(attr.frequency);
                resource
            }
            _ => {
                debug_assert!(false, "not a resource: {}", attr.res_type);
                metadata::ParsedResource::default()
            }
        }
    }

    /// The body of the function that evaluates a resource's `condition` attribute.
    fn parse_condition(&self, scope: ScopeId, condition: Expr<'a>) -> String {
        if !condition.is_valid() {
            return String::new();
        }
        let mut str = String::new();
        for node in condition.children_of_type::<LocalVar<'a>>() {
            let id = node.str();
            let var = self.table.var(scope.lookup_variable(self.table, node.identifier()));
            if !var.is_error && var.is_constexpr {
                str += &format!("int {id} = {}; ", var.value_str());
            } else {
                // The original doesn't check that the constant is a valid one either.
                str += &format!("int {id} = ShaderCreateInfo::find_constant(constants, \"{id}\"); ");
            }
        }
        str + &format!("return {};", condition.str())
    }

    /// The `condition` attribute as a last argument to add to a call: `, [](...) { ... }`, or nothing.
    pub(super) fn parse_condition_as_lambda(&self, scope: ScopeId, attributes: AttrList<'a>) -> String {
        let mut cond = String::new();
        for attr in attributes.children_of_type::<Attr<'a>>() {
            if attr.identifier().str() == "condition" {
                if !cond.is_empty() {
                    self.errors.error(attr.identifier(), Diag::ConditionAttributeMultiple, &[]);
                    break;
                }
                cond = self.parse_condition(scope, attr.parameters().splat_1().arg1);
            }
        }
        if !cond.is_empty() {
            cond = format!(", [](blender::Span<CompilationConstant> constants) {{ {cond}}}");
        }
        cond
    }
}
