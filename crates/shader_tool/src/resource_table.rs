// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/resource_table.cc (v5.3.1).

//! Shader resource tables, and `using`.

use crate::ast::{ClassDecl, Declarator, Preprocessor, VarDecl};
use crate::enums::{Language, ScopeType};
use crate::function::condition_text;
use crate::intermediate::ParserException;
use crate::lexit::TokenType;
use crate::metadata::{
    FragmentInputs, FragmentOutputs, ParsedAttribute, ParsedFragInput, ParsedFragOuput, ParsedResource,
    ParsedVertInput, ResourceTable, StageInterface, VertexInputs,
};
use crate::processor::{Parser, SourceProcessor};
use crate::scope::Scope;
use crate::token::Token;

/// What the members of a structure are, by their first attribute.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SrtType {
    None,
    ResourceTable,
    VertexInput,
    VertexOutput,
    FragmentOutput,
    FragmentInput,
}

impl SrtType {
    /// None for an attribute that says nothing about it.
    fn from_attribute(attr: &str) -> Option<SrtType> {
        Some(match attr {
            "sampler"
            | "image"
            | "uniform"
            | "storage"
            | "acceleration_structure"
            | "shared"
            | "push_constant"
            | "compilation_constant"
            | "specialization_constant"
            | "legacy_info"
            | "legacy_iface"
            | "resource_table" => SrtType::ResourceTable,
            "attribute" => SrtType::VertexInput,
            "flat" | "smooth" | "no_perspective" => SrtType::VertexOutput,
            "frag_color" | "frag_depth" | "frag_stencil_ref" => SrtType::FragmentOutput,
            "subpass_input" => SrtType::FragmentInput,
            _ => return None,
        })
    }

    /// The words for a structure of them and for one member, in messages.
    fn names(self) -> (&'static str, &'static str) {
        match self {
            SrtType::None => ("plain data", "plain data"),
            SrtType::ResourceTable => ("resources", "resource"),
            SrtType::VertexInput => ("vertex inputs", "vertex input"),
            SrtType::VertexOutput => ("vertex outputs", "vertex output"),
            SrtType::FragmentOutput => ("fragment outputs", "fragment output"),
            SrtType::FragmentInput => ("fragment inputs", "fragment input"),
        }
    }
}

/// The matrices a stage interface may not hold.
fn is_matrix(type_: &str) -> bool {
    ["float3x3", "float2x2", "float4x4", "float3x4"].contains(&type_)
}

/// The tokens of a member's declaration.
#[derive(Clone, Copy)]
struct SrtMember<'a> {
    attributes: Scope<'a>,
    type_: Token<'a>,
    name: Token<'a>,
    array: Scope<'a>,
}

/// The accessors of the legacy create infos: a scope that uses one is left out where the info isn't there.
const RESOURCE_ACCESSORS: &[&str] = &[
    "specialization_constant_get",
    "shared_variable_get",
    "push_constant_get",
    "interface_get",
    "resource_table_get",
    "attribute_get",
    "buffer_get",
    "sampler_get",
    "image_get",
];

impl SourceProcessor {
    /// `lower_srt_accessor_templates`.
    ///
    /// For safety reason, nested resource tables need to be declared with the srt_t template.
    /// This avoid chained member access which isn't well defined with the preprocessing we are doing.
    ///
    /// This linting phase make sure that `[[resource_table]]` members uses it and that no incorrect
    /// usage is made. We also remove this template because it has no real meaning.
    ///
    /// Need to run before lower_resource_table.
    pub(crate) fn lower_srt_accessor_templates(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_token(TokenType::Struct, |tok| {
            let body = tok.find_next(TokenType::BracketOpen).scope();
            body.foreach_declaration(|attributes, _, type_, template_scope, name, array, _| {
                if attributes.get(1).str() != "resource_table" {
                    if type_.str() == "srt_t" {
                        self.report_error(
                            name,
                            "The srt_t<T> template is only to be used with members declared with the \
                             [[resource_table]] attribute.",
                        );
                    }
                    return;
                }

                if type_.str() != "srt_t" {
                    self.report_error(
                        type_,
                        "Members declared with the [[resource_table]] attribute must wrap their type with the \
                         srt_t<T> template.",
                    );
                }
                if array.is_valid() {
                    self.report_error(name, "[[resource_table]] members cannot be arrays.");
                }
                if name.prev() == '&' {
                    self.report_error(name.prev(), "[[resource_table]] members cannot be references.");
                }

                // Remove the template but not the wrapped type.
                parser.erase(type_);
                if template_scope.is_valid() {
                    parser.erase(template_scope.front());
                    parser.erase(template_scope.back());
                }
            });
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_srt_member_access`: add `srt_access` around all member access of SRT variables.
    /// Need to run before local reference mutations.
    pub(crate) fn lower_srt_member_access(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        const SRT_ATTRIBUTE: &str = "resource_table";

        let member_access_mutation = |attribute: Scope<'_>, type_: Token<'_>, var: Token<'_>, body_scope: Scope<'_>| {
            if attribute.get(2).str() != SRT_ATTRIBUTE {
                return;
            }

            let is_func_prototype_decl = body_scope.is_invalid();
            let container = attribute.scope().type_();
            let is_local_reference = container != ScopeType::FunctionArgs && container != ScopeType::FunctionArg;

            if is_local_reference || is_func_prototype_decl {
                parser.replace(attribute, "");
            }

            // Change references to copies to allow placeholder "*_new_()" function result to be passed
            // as argument. Once these placeholder function are removed, we can pass the value as
            // reference.
            if !is_local_reference && var.prev() == '&' {
                parser.erase(var.prev());
            }

            body_scope.foreach_match("A.A", |toks| {
                if toks[0].str() != var.str() || toks[0].prev() == '.' {
                    return;
                }
                parser.replace_keep_whitespace(
                    (toks[0], toks[2]),
                    &format!("srt_access({}, {})", type_.str(), toks[2].str()),
                );
            });
        };

        parser.global_scope().foreach_scope(ScopeType::FunctionArgs, |fn_args| {
            // Parse both function and prototypes.
            let next = fn_args.next();
            let fn_body = if next.type_() == ScopeType::Function { next } else { Scope::invalid(fn_args.parser) };
            // Function arguments.
            fn_args.foreach_match("[[..]]c?A&A", |toks| {
                member_access_mutation(toks[0].scope(), toks[8], toks[10], fn_body);
            });
            fn_args.foreach_match("[[..]]c?AA", |toks| {
                if toks[1].next().str() == SRT_ATTRIBUTE {
                    parser.erase(toks[0].scope());
                    self.report_error(toks[9], "Shader Resource Table arguments must be references.");
                }
            });
        });

        parser.global_scope().foreach_scope(ScopeType::Function, |fn_body| {
            // Local references.
            fn_body.foreach_match("[[..]]c?A&A", |toks| {
                member_access_mutation(toks[0].scope(), toks[8], toks[10], toks[10].scope());
            });
            // Local variables.
            fn_body.foreach_match("[[..]]c?AA", |toks| {
                member_access_mutation(toks[0].scope(), toks[8], toks[9], toks[9].scope());
            });
        });

        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_srt_arguments`: add #ifdef directive around functions using SRT arguments.
    /// Need to run after `lower_entry_points_signature`.
    pub(crate) fn lower_srt_arguments(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_function(|_, fn_type, _, fn_args, _, fn_body| {
            let mut conditions: Vec<String> = Vec::new();
            fn_args.foreach_match("[[..]]c?A", |tokens| {
                if tokens[1].next().str() != "resource_table" {
                    return;
                }
                let mut srt_cond = None;
                tokens[1].scope().foreach_attribute(|attribute_name, attribute_parameters| {
                    if attribute_name.str() == "condition" {
                        srt_cond = Some(attribute_parameters.str_exclusive());
                    }
                });

                let defined = format!("defined(CREATE_INFO_{})", tokens[8].str());
                conditions.push(match srt_cond {
                    // If condition exists, ensure the function will be available if the condition is false
                    Some(srt_cond) => format!("(!(SRT_CONSTANT_{srt_cond}) ||{defined})"),
                    None => defined,
                });
                parser.replace(tokens[0].scope(), "");
            });

            if !conditions.is_empty() {
                // Take attribute into account.
                let first_tok = if fn_type.prev() == ']' { fn_type.prev().scope().front() } else { fn_type };
                parser.insert_directive(first_tok.prev(), &format!("#if {}", conditions.join(" && ")));
                parser.insert_directive(fn_body.back(), "#endif");
            }
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_resource_access_functions`: add ifdefs guards around scopes using resource accessors.
    pub(crate) fn lower_resource_access_functions(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        // Legacy access macros.
        parser.global_scope().foreach_function(|_, fn_type, _, _, _, fn_body| {
            fn_body.foreach_match("A(", |tokens| {
                if !RESOURCE_ACCESSORS.contains(&tokens[0].str()) {
                    return;
                }
                let info_name = tokens[1].next();
                if info_name != TokenType::Word {
                    self.report_error(info_name, "Expecting symbol name");
                    return;
                }

                // We can be in expression scope. Take parent scope until we find a local scope.
                let mut scope = tokens[0].scope();
                while scope.is_valid() && scope.type_() != ScopeType::Function && scope.type_() != ScopeType::Local {
                    scope = scope.scope();
                }

                let condition = format!("defined(CREATE_INFO_{})", info_name.str());
                let fn_type = if scope.type_() == ScopeType::Function { fn_type } else { Token::invalid(parser) };
                self.guarded_scope_mutation(parser, scope, &condition, fn_type);
            });
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_using`.
    ///
    /// Needs to run before namespace mutation so that `using` have more precedence.
    /// Otherwise the following would fail.
    /// ```text
    /// namespace B {
    /// int test(int a) {}
    /// }
    ///
    /// namespace A {
    /// int test(int a) {}
    /// int func(int a) {
    ///   using B::test;
    ///   return test(a); // Should reference B::test and not A::test
    /// }
    /// ```
    pub(crate) fn lower_using(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_match("un", |tokens| {
            self.report_error(
                tokens[0],
                "Unsupported `using namespace`. Add individual `using` directives for each needed symbol.",
            );
        });

        parser.global_scope().foreach_match("uA::A", |tokens| {
            let end = tokens.back().find_next(TokenType::SemiColon);
            self.lower_one_using(parser, tokens[0], end.prev(), tokens[1], end);
        });
        parser.global_scope().foreach_match("uA=A::A", |tokens| {
            let end = tokens.back().find_next(TokenType::SemiColon);
            self.lower_one_using(parser, tokens[0], tokens[1], tokens[3], end);
        });
        parser.apply_mutations()?;

        // Verify all using were processed.
        parser.global_scope().foreach_token(TokenType::Using, |token| {
            self.report_error(token, "Unsupported `using` keyword usage.");
        });
        Ok(())
    }

    /// `process_using`: `from` stands for what is written from `to_start` to the end, `end_tok`.
    fn lower_one_using(
        &self,
        parser: &Parser<'_>,
        using_tok: Token<'_>,
        from: Token<'_>,
        to_start: Token<'_>,
        end_tok: Token<'_>,
    ) {
        let to_end = end_tok.prev();
        let to = parser.substr_range_inclusive(to_start, to_end);
        let namespace_prefix = parser.substr_range_inclusive(to_start, to_end.prev().prev().prev());
        let scope = from.scope();

        // Using the keyword in global or at namespace scope.
        if scope.type_() == ScopeType::Global {
            self.report_error(using_tok, "The `using` keyword is not allowed in global scope.");
            return;
        }
        if scope.type_() == ScopeType::Namespace {
            // Ensure we are bringing symbols from the same namespace.
            // Otherwise we can have different shadowing outcome between shader and C++.
            let namespace_name = scope.front().prev().full_symbol_name();
            if namespace_name != namespace_prefix {
                self.report_error(
                    using_tok,
                    "The `using` keyword is only allowed in namespace scope to make visible symbols from the same \
                     namespace declared in another scope, potentially from another file.",
                );
                return;
            }
        }

        // Assignments do not allow to alias functions symbols.
        // IMPORTANT: If `replace_fn` is true, this can replace any symbol type if there are functions
        // and types with the same name. We could support being more explicit about the type of
        // symbol to replace using an optional attribute [[gpu::using_function]].
        let replace_fn = from.str() == to_end.str();

        // Replace all occurrences of the non-namespace specified symbol.
        scope.foreach_token(TokenType::Word, |token| {
            // Do not replace symbols before the using statement.
            if token.index <= to_end.index {
                return;
            }
            // Reject symbols that contain the target symbol name.
            if token.prev() == ':' {
                return;
            }
            if !replace_fn && token.next() == '(' {
                return;
            }
            if token.str() == from.str() {
                parser.replace_keep_whitespace(token, &to);
            }
        });

        parser.erase((using_tok, end_tok));
    }

    /// `parse_resource`.
    fn parse_srt_resource(&self, parser: &Parser<'_>, member: SrtMember<'_>) -> ParsedResource {
        // FIXME(fclem): This is a hotfix to support multi dimensional array.
        // Ideally, array should already contain all dimensions
        let mut array_end = member.array;
        while array_end.next().type_() == ScopeType::Subscript {
            array_end = array_end.next();
        }
        let var_array = if member.array.is_valid() {
            parser.substr(member.array.front(), array_end.back(), true).to_owned()
        } else {
            String::new()
        };

        let mut resource = ParsedResource {
            line: member.type_.line_number(),
            var_type: member.type_.str().to_owned(),
            var_name: member.name.str().to_owned(),
            var_array,
            ..Default::default()
        };
        member.attributes.foreach_scope(ScopeType::Attribute, |attribute| {
            let type_ = attribute.get(0).str();
            let text = |i: i32| attribute.get(i).str().to_owned();
            match type_ {
                "sampler" | "uniform" => resource.res_slot = text(2),
                "image" => {
                    resource.res_slot = text(2);
                    resource.res_qualifier = text(4);
                    resource.res_format = text(6);
                }
                "storage" | "acceleration_structure" => {
                    resource.res_slot = text(2);
                    resource.res_qualifier = text(4);
                }
                "specialization_constant" => {
                    resource.res_value = attribute.get(1).scope().str_exclusive().to_owned();
                }
                "shared"
                | "push_constant"
                | "compilation_constant"
                | "resource_table"
                | "legacy_info"
                | "legacy_iface" => {}
                "condition" => {
                    resource.res_condition += &condition_text(attribute.get(1).scope());
                    return;
                }
                "frequency" => {
                    resource.res_frequency = text(2);
                    return;
                }
                _ => {
                    self.report_error(attribute.get(0), "Invalid attribute in resource table");
                    return;
                }
            }
            resource.res_type = type_.to_owned();
        });
        resource
    }

    /// `parse_vertex_input`.
    fn parse_srt_vertex_input(&self, member: SrtMember<'_>) -> ParsedVertInput {
        if member.array.is_valid() {
            self.report_error(member.array.get(0), "Array are not supported as vertex attributes");
        }
        let mut vert_in = ParsedVertInput {
            line: member.type_.line_number(),
            var_type: member.type_.str().to_owned(),
            var_name: member.name.str().to_owned(),
            ..Default::default()
        };
        if is_matrix(&vert_in.var_type) {
            self.report_error(member.name, "Matrices are not supported as vertex attributes");
        }
        member.attributes.foreach_scope(ScopeType::Attribute, |attribute| match attribute.get(0).str() {
            "attribute" => vert_in.slot = attribute.get(2).str().to_owned(),
            "condition" => vert_in.res_condition += &condition_text(attribute.get(1).scope()),
            _ => self.report_error(attribute.get(0), "Invalid attribute in vertex input interface"),
        });
        vert_in
    }

    /// `parse_vertex_output`. `var_name` is the structure's and the member's name joined.
    fn parse_srt_vertex_output(&self, var_name: String, member: SrtMember<'_>) -> ParsedAttribute {
        if member.array.is_valid() {
            self.report_error(member.array.get(0), "Array are not supported in stage interface");
        }
        let attr = ParsedAttribute {
            line: member.type_.line_number(),
            var_type: member.type_.str().to_owned(),
            var_name,
            interpolation_mode: member.attributes.get(1).str().to_owned(),
        };
        if is_matrix(&attr.var_type) {
            self.report_error(member.name, "Matrices are not supported in stage interface");
        }
        if !["smooth", "flat", "no_perspective"].contains(&attr.interpolation_mode.as_str()) {
            self.report_error(member.attributes.get(0), "Invalid attribute in shader stage interface");
        }
        attr
    }

    /// `parse_fragment_output`.
    fn parse_srt_fragment_output(&self, var_name: String, member: SrtMember<'_>) -> ParsedFragOuput {
        let mut frag_out = ParsedFragOuput {
            line: member.type_.line_number(),
            var_type: member.type_.str().to_owned(),
            var_name,
            ..Default::default()
        };
        member.attributes.foreach_scope(ScopeType::Attribute, |attribute| {
            let value = attribute.get(2).str().to_owned();
            match attribute.get(0).str() {
                "frag_color" => frag_out.slot = value,
                "raster_order_group" => frag_out.raster_order_group = value,
                "index" => frag_out.dual_source = value,
                _ => self.report_error(member.attributes.get(0), "Invalid attribute in fragment output interface"),
            }
        });
        frag_out
    }

    /// `parse_fragment_input`.
    fn parse_srt_fragment_input(&self, var_name: String, member: SrtMember<'_>) -> ParsedFragInput {
        let mut frag_in = ParsedFragInput {
            line: member.type_.line_number(),
            var_type: member.type_.str().to_owned(),
            var_name,
            ..Default::default()
        };
        member.attributes.foreach_scope(ScopeType::Attribute, |attribute| {
            let value = attribute.get(2).str().to_owned();
            match attribute.get(0).str() {
                "subpass_input" => {
                    frag_in.slot = value;
                    frag_in.image_type = attribute.get(4).str().to_owned();
                }
                "raster_order_group" => frag_in.raster_order_group = value,
                // The original's words, for an input too.
                _ => self.report_error(member.attributes.get(0), "Invalid attribute in fragment output interface"),
            }
        });
        frag_in
    }

    /// `lower_resource_table`: parse SRT and interfaces, remove their attributes and create init function for SRT
    /// structs.
    pub(crate) fn lower_resource_table(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_struct(|struct_tok, _, struct_name, body| {
            self.lower_struct_resources(parser, struct_tok, struct_name, body);
        });
        // The changes stay queued: they are applied with those of the next step, which reads the text as it was.
        parser.parse()
    }

    /// `lower_resource_table`, for one structure.
    fn lower_struct_resources(
        &self,
        parser: &Parser<'_>,
        struct_tok: Token<'_>,
        struct_name: Token<'_>,
        body: Scope<'_>,
    ) {
        let mut srt_type: Option<SrtType> = None;
        let mut has_srt_members = false;

        let name = struct_name.str().to_owned();
        let mut srt = ResourceTable { name: name.clone(), ..Default::default() };
        let mut vertex_in = VertexInputs { name: name.clone(), ..Default::default() };
        let mut vertex_out = StageInterface { name: name.clone(), ..Default::default() };
        let mut fragment_out = FragmentOutputs { name: name.clone(), ..Default::default() };
        let mut fragment_in = FragmentInputs { name: name.clone(), ..Default::default() };

        body.foreach_declaration(|attributes, const_tok, type_, _, name_tok, array, decl_end| {
            let decl_type = if attributes.is_invalid() {
                SrtType::None
            } else if let Some(decl_type) = SrtType::from_attribute(attributes.get(1).str()) {
                decl_type
            } else {
                return;
            };

            let expected = *srt_type.get_or_insert(decl_type);
            if expected != decl_type {
                // Only the first of the original's two messages is ever kept.
                self.report_error(struct_name, &format!("Structure expected to contain {}...", expected.names().0));
                let place = if decl_type == SrtType::None { name_tok } else { attributes.get(1) };
                self.report_error(place, &format!("...but member declared as {}.", decl_type.names().1));
            }

            let member = SrtMember { attributes, type_, name: name_tok, array };
            let var_name = format!("{name}_{}", name_tok.str());
            match decl_type {
                SrtType::ResourceTable => {
                    srt.push(self.parse_srt_resource(parser, member));
                    if attributes.get(1).str() == "resource_table" {
                        has_srt_members = true;
                        parser.erase(attributes.scope());
                        parser.erase(const_tok);
                    } else {
                        parser.erase((attributes.front().line_start(), decl_end.line_end()));
                    }
                    return;
                }
                SrtType::VertexInput => vertex_in.push(self.parse_srt_vertex_input(member)),
                SrtType::VertexOutput => vertex_out.push(self.parse_srt_vertex_output(var_name, member)),
                SrtType::FragmentOutput => fragment_out.push(self.parse_srt_fragment_output(var_name, member)),
                SrtType::FragmentInput => fragment_in.push(self.parse_srt_fragment_input(var_name, member)),
                SrtType::None => return,
            }
            parser.erase(attributes.scope());
        });

        if srt_type == Some(SrtType::ResourceTable) {
            self.write_resource_table(parser, struct_tok, body.back().prev(), &srt, has_srt_members);
        }

        let mut metadata_ = self.metadata_.borrow_mut();
        match srt_type {
            Some(SrtType::ResourceTable) => metadata_.resource_tables.push(srt),
            Some(SrtType::VertexInput) => metadata_.vertex_inputs.push(vertex_in),
            Some(SrtType::VertexOutput) => metadata_.stage_interfaces.push(vertex_out),
            Some(SrtType::FragmentOutput) => metadata_.fragment_outputs.push(fragment_out),
            Some(SrtType::FragmentInput) => metadata_.fragment_inputs.push(fragment_in),
            Some(SrtType::None) | None => {}
        }
    }

    /// The constructor, the access macros and the placeholders of a resource table.
    fn write_resource_table(
        &self,
        parser: &Parser<'_>,
        struct_tok: Token<'_>,
        end_of_srt: Token<'_>,
        srt: &ResourceTable,
        has_srt_members: bool,
    ) {
        let name = &srt.name;

        // Add static constructor.
        // These are only to avoid warnings on certain backend compilers.
        let mut ctor = format!("\nstatic {name} new_()\n{{\n  {name} result;\n");
        if !has_srt_members {
            ctor += "  result._pad = 0;\n";
        }
        let mut access_macros = String::new();
        for ParsedResource { res_type, var_type, var_name, .. } in srt.iter() {
            if res_type == "resource_table" {
                ctor += &format!("  result.{var_name} = {var_type}::new_();\n");
                access_macros += &format!("#define access_{name}_{var_name}() {var_type}_ctor_()\n");
            } else {
                access_macros += &format!("#define access_{name}_{var_name}() {var_name}\n");
            }
        }
        // Avoid messing up the line count and keep empty struct empty.
        ctor += &format!("  return result;\n#line {}\n}}\n", end_of_srt.line_number());
        parser.insert_after(end_of_srt, &ctor);

        parser.insert_before(struct_tok, &access_macros);
        parser.insert_before(struct_tok, &Self::get_create_info_placeholder(name));
        parser.insert_before(struct_tok, "\n");
        parser.insert_line_number(struct_tok.str_index_start().wrapping_sub(1), struct_tok.line_number(), "");

        // Insert attribute so that method mutations know that this struct is an SRT.
        if parser.language == Language::BSL {
            parser.insert_after(struct_tok, "[[resource_table]] ");
        } else {
            parser.insert_before(struct_tok, "[[resource_table]] ");
        }
    }

    /// `lower_srt_accessor_templates_ast`.
    pub(crate) fn lower_srt_accessor_templates_ast(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        for decl in parser.root().descendants_of_type::<ClassDecl>() {
            for var in decl.body().children_of_type::<VarDecl>() {
                let type_ = var.type_();
                if type_.identifier().name().str() != "srt_t" {
                    continue;
                }

                if !var.attributes().contains_attr("resource_table") {
                    self.report_error(
                        var.front(),
                        "The srt_t<T> template is only to be used with members declared with the [[resource_table]] \
                         attribute.",
                    );
                    continue;
                }

                for decl in var.children_of_type::<Declarator>() {
                    if decl.is_array() {
                        self.report_error(decl.front(), "[[resource_table]] members cannot be arrays.");
                    }
                    if decl.is_reference() {
                        self.report_error(decl.front(), "[[resource_table]] members cannot be references.");
                    }
                }

                // Remove the template but not the wrapped type.
                parser.erase(*type_.identifier().name());
                let list = type_.identifier().template_params();
                if list.is_valid() {
                    parser.erase(list.front());
                    parser.erase(list.back());
                }
            }
        }
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_resource_macro_placeholder_ast`.
    pub(crate) fn lower_resource_macro_placeholder_ast(&self, parser: &Parser<'_>) {
        for directive in parser.root().descendants_of_type::<Preprocessor>() {
            let dir_str = directive.str();
            if dir_str.starts_with("#pragma resource_access ") {
                // Split by spaces, then into pairs. The first pair is the directive itself.
                let mut first_of_pair = "";
                for word in dir_str.split(' ') {
                    if first_of_pair.is_empty() {
                        first_of_pair = word;
                        continue;
                    }
                    if first_of_pair != "#pragma" {
                        parser.insert_before(directive.front(), &format!("#define {first_of_pair} {word}\n"));
                    }
                    first_of_pair = "";
                }
                parser.erase(*directive);
            } else if dir_str.starts_with("#pragma resource_defines ") {
                parser.replace(*directive, &Self::get_create_info_placeholder(directive.back().str()));
            }
        }
    }
}
