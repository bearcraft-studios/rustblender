// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/function.cc (v5.3.1).

//! Entry points, of the legacy compiler: their arguments become global resources and create infos.

use std::cell::RefCell;

use crate::enums::ScopeType;
use crate::intermediate::ParserException;
use crate::lexit::TokenType;
use crate::metadata::{Builtin, hash};
use crate::processor::{Parser, SourceProcessor};
use crate::scope::Scope;
use crate::token::Token;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Vertex,
    Fragment,
    Compute,
}

impl Stage {
    fn name(self) -> &'static str {
        match self {
            Stage::Vertex => "vertex",
            Stage::Fragment => "fragment",
            Stage::Compute => "compute",
        }
    }
}

/// An argument attribute that stands for a variable the graphics API gives.
struct BuiltinArgument {
    attribute: &'static str,
    stage: Stage,
    is_const: bool,
    type_: &'static str,
    /// The global variable the argument becomes.
    variable: &'static str,
    /// The create info's flag; empty for none.
    builtin_bit: &'static str,
    /// Whether the file's metadata names the variable.
    in_metadata: bool,
}

/// The attributes with one place, one type and one effect each.
#[rustfmt::skip]
const BUILTIN_ARGUMENTS: &[BuiltinArgument] = {
    const fn arg(
        attribute: &'static str, stage: Stage, is_const: bool, type_: &'static str, variable: &'static str,
        builtin_bit: &'static str, in_metadata: bool,
    ) -> BuiltinArgument {
        BuiltinArgument { attribute, stage, is_const, type_, variable, builtin_bit, in_metadata }
    }
    use Stage::{Compute, Fragment, Vertex};
    &[
        arg("vertex_id", Vertex, true, "int", "gl_VertexID", "VERTEX_ID", true),
        arg("instance_id", Vertex, true, "int", "gl_InstanceID", "INSTANCE_ID", true),
        arg("instance_index", Vertex, true, "int", "gpu_InstanceIndex", "INSTANCE_ID", true),
        arg("base_instance", Vertex, true, "int", "gpu_BaseInstance", "INSTANCE_ID", true),
        arg("point_size", Vertex, false, "float", "gl_PointSize", "POINT_SIZE", false),
        arg("position", Vertex, false, "float4", "gl_Position", "", false),
        arg("frag_coord", Fragment, true, "float4", "gl_FragCoord", "FRAG_COORD", false),
        arg("point_coord", Fragment, true, "float2", "gl_PointCoord", "POINT_COORD", false),
        arg("front_facing", Fragment, true, "bool", "gl_FrontFacing", "FRONT_FACING", false),
        arg("global_invocation_id", Compute, true, "uint3", "gl_GlobalInvocationID", "GLOBAL_INVOCATION_ID", false),
        arg("local_invocation_id", Compute, true, "uint3", "gl_LocalInvocationID", "LOCAL_INVOCATION_ID", false),
        arg("local_invocation_index", Compute, true, "uint", "gl_LocalInvocationIndex", "LOCAL_INVOCATION_INDEX", false),
        arg("work_group_id", Compute, true, "uint3", "gl_WorkGroupID", "WORK_GROUP_ID", false),
        arg("num_work_groups", Compute, true, "uint3", "gl_NumWorkGroups", "NUM_WORK_GROUP", false),
    ]
};

/// The text of a condition attribute's parameters: each constant looked up, then the condition itself.
pub(crate) fn condition_text(condition: Scope<'_>) -> String {
    let mut text = String::new();
    condition.foreach_token(TokenType::Word, |tok| {
        let name = tok.str();
        text += &format!("int {name} = ShaderCreateInfo::find_constant(constants, \"{name}\"); ");
    });
    text + "return " + condition.str() + ";"
}

/// One function as `lower_entry_points` reads it.
struct EntryPoint<'p> {
    parser: &'p Parser<'p>,
    /// None for a function that is no entry point.
    stage: Option<Stage>,
    fn_body: Scope<'p>,
    /// For now, just emit good old create info macros.
    create_info_decl: RefCell<String>,
}

impl EntryPoint<'_> {
    fn add_info(&self, text: &str) {
        *self.create_info_decl.borrow_mut() += text;
    }

    fn replace_word(&self, replaced: &str, replacement: &str) {
        self.fn_body.foreach_token(TokenType::Word, |tok| {
            if tok.str() == replaced {
                self.parser.replace_keep_whitespace(tok, replacement);
            }
        });
    }

    fn replace_word_and_accessor(&self, replaced: &str, replacement: &str) {
        self.fn_body.foreach_token(TokenType::Word, |tok| {
            if tok.next() == TokenType::Dot && tok.str() == replaced {
                self.parser.replace((tok, tok.next()), replacement);
            }
        });
    }
}

impl SourceProcessor {
    /// `parse_condition`: the `[[condition(..)]]` of an argument as a lambda.
    fn parse_argument_condition(&self, attributes: Scope<'_>) -> String {
        let mut cond = String::new();
        attributes.foreach_attribute(|attribute_name, attribute_parameters| {
            if attribute_name.str() == "condition" {
                if !cond.is_empty() {
                    self.report_error(attribute_name, "Only one condition attribute is allowed.");
                    return;
                }
                cond = condition_text(attribute_parameters.get(1).scope());
            }
        });
        if !cond.is_empty() {
            cond = format!(", [](blender::Span<CompilationConstant> constants) {{ {cond}}}");
        }
        cond
    }

    /// `process_argument`.
    // As only the first error counts, an argument is left as it is after one; the original changes some of them too.
    fn lower_entry_point_argument(
        &self,
        fn_: &EntryPoint<'_>,
        type_: Token<'_>,
        var: Token<'_>,
        attributes: Scope<'_>,
    ) {
        let is_const = type_.prev() == TokenType::Const;
        let srt_type = type_.str();
        let srt_var = var.str();
        let attribute_tok = attributes.get(1);
        let srt_attr = attribute_tok.str();
        let is_entry_point = fn_.stage.is_some();
        let (is_vertex_func, is_fragment_func, is_compute_func) =
            (fn_.stage == Some(Stage::Vertex), fn_.stage == Some(Stage::Fragment), fn_.stage == Some(Stage::Compute));

        if is_entry_point && let Some(builtin) = BUILTIN_ARGUMENTS.iter().find(|arg| arg.attribute == srt_attr) {
            if fn_.stage != Some(builtin.stage) {
                let stage = builtin.stage.name();
                self.report_error(attribute_tok, &format!("[[{srt_attr}]] is only supported in {stage} functions."));
                return;
            }
            if is_const != builtin.is_const || srt_type != builtin.type_ {
                let message = if builtin.is_const {
                    format!("[[{srt_attr}]] must be declared as `const {}`.", builtin.type_)
                } else {
                    format!("[[{srt_attr}]] must be declared as non-const reference (aka `{} &`).", builtin.type_)
                };
                self.report_error(type_, &message);
                return;
            }
            fn_.replace_word(srt_var, builtin.variable);
            if builtin.in_metadata {
                self.metadata_.borrow_mut().builtins.push(Builtin(hash(builtin.variable)));
            }
            if !builtin.builtin_bit.is_empty() {
                fn_.add_info(&format!("BUILTINS(BuiltinBits::{})\n", builtin.builtin_bit));
            }
            return;
        }

        match srt_attr {
            "clip_distance" if is_entry_point => {
                if !is_vertex_func {
                    self.report_error(attribute_tok, "[[clip_distance]] is only supported in vertex functions.");
                } else if is_const || srt_type != "float" {
                    self.report_error(
                        type_,
                        "[[clip_distance]] must be declared as non-const reference (aka `float (&)[]`).",
                    );
                }
                fn_.replace_word(srt_var, "gl_ClipDistance");
                let condition = self.parse_argument_condition(attributes);
                fn_.add_info(&format!(".builtins(BuiltinBits::CLIP_DISTANCES{condition})\n"));
            }
            "layer" | "viewport_index" if is_entry_point => {
                if is_compute_func {
                    self.report_error(
                        attribute_tok,
                        &format!("[[{srt_attr}]] is only supported in vertex and fragment functions."),
                    );
                } else if is_vertex_func && (is_const || srt_type != "int") {
                    self.report_error(
                        type_,
                        &format!("[[{srt_attr}]] must be declared as non-const reference (aka `int &`)."),
                    );
                } else if is_fragment_func && (!is_const || srt_type != "int") {
                    self.report_error(
                        type_,
                        &format!("[[{srt_attr}]] must be declared as const reference (aka `const int &`)."),
                    );
                }
                let (variable, bit) =
                    if srt_attr == "layer" { ("gl_Layer", "LAYER") } else { ("gpu_ViewportIndex", "VIEWPORT_INDEX") };
                fn_.replace_word(srt_var, variable);
                let condition = self.parse_argument_condition(attributes);
                fn_.add_info(&format!(".builtins(BuiltinBits::{bit}{condition})\n"));
            }
            "in" => {
                if is_compute_func {
                    self.report_error(attribute_tok, "[[in]] is only supported in vertex and fragment functions.");
                } else if !is_const {
                    self.report_error(type_, "[[in]] must be declared as const reference.");
                } else if is_vertex_func {
                    fn_.replace_word_and_accessor(srt_var, "");
                    fn_.add_info(&format!("ADDITIONAL_INFO({srt_type})\n"));
                } else if is_fragment_func {
                    fn_.replace_word_and_accessor(srt_var, &format!("{srt_type}_"));
                }
            }
            "subpass_in" => {
                if is_compute_func {
                    self.report_error(attribute_tok, "[[subpass_in]] is only supported in fragment functions.");
                } else if !is_const {
                    self.report_error(type_, "[[subpass_in]] must be declared as const reference.");
                } else if is_fragment_func {
                    fn_.replace_word_and_accessor(srt_var, &format!("{srt_type}_"));
                    fn_.add_info(&format!("ADDITIONAL_INFO({srt_type})\n"));
                }
            }
            "out" => {
                if is_compute_func {
                    self.report_error(attribute_tok, "[[out]] is only supported in vertex and fragment functions.");
                } else if is_const {
                    self.report_error(type_, "[[out]] must be declared as non-const reference.");
                } else if is_vertex_func {
                    fn_.replace_word_and_accessor(srt_var, &format!("{srt_type}_"));
                    let condition = self.parse_argument_condition(attributes);
                    fn_.add_info(&format!(".vertex_out({srt_type}_t{condition})\n"));
                } else if is_fragment_func {
                    fn_.replace_word_and_accessor(srt_var, &format!("{srt_type}_"));
                    let condition = self.parse_argument_condition(attributes);
                    fn_.add_info(&format!(".additional_info_with_condition(\"{srt_type}\"{condition})\n"));
                }
            }
            "resource_table" => {
                if is_entry_point {
                    // Add dummy var at start of function body.
                    fn_.parser
                        .insert_after(fn_.fn_body.front().str_index_start(), &format!(" {srt_type} {srt_var}{{}};"));
                    let condition = self.parse_argument_condition(attributes);
                    fn_.add_info(&format!(".additional_info_with_condition(\"{srt_type}\"{condition})\n"));
                }
            }
            "frag_depth" => {
                if srt_type != "float" {
                    self.report_error(type_, "[[frag_depth]] needs to be declared as float");
                }
                let mode = attributes.get(3).str();
                if !["any", "greater", "less"].contains(&mode) {
                    self.report_error(attributes.get(3), "unrecognized mode, expecting 'any', 'greater' or 'less'");
                } else {
                    fn_.add_info(&format!("DEPTH_WRITE(DepthWrite::{})\n", mode.to_ascii_uppercase()));
                    fn_.replace_word(srt_var, "gl_FragDepth");
                }
            }
            "frag_stencil_ref" => {
                if srt_type != "int" {
                    self.report_error(type_, "[[frag_stencil_ref]] needs to be declared as int");
                } else {
                    fn_.add_info("BUILTINS(BuiltinBits::STENCIL_REF)\n");
                    fn_.replace_word(srt_var, "gl_FragStencilRefARB");
                }
            }
            _ => self.report_error(attribute_tok, "Invalid attribute."),
        }
    }

    /// `lower_entry_points`: parse entry point definitions and mutating all parameter usage to global resources.
    pub(crate) fn lower_entry_points(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        {
            let parser = &*parser;
            parser.global_scope().foreach_function(|_, type_, fn_name, args, _, fn_body| {
                self.lower_entry_point(parser, type_, fn_name, args, fn_body);
            });
        }
        parser.apply_mutations()?;
        Ok(())
    }

    fn lower_entry_point<'p>(
        &self,
        parser: &'p Parser<'p>,
        type_: Token<'p>,
        fn_name: Token<'p>,
        args: Scope<'p>,
        fn_body: Scope<'p>,
    ) {
        let mut stage = None;
        let mut use_early_frag_test = false;
        let mut use_clip_control = false;
        let mut use_texture_atomic = false;
        let mut metal_max_total_threads_per_threadgroup = "";
        let mut local_size = "";

        if type_.prev() == ']' && type_.prev().scope().type_() == ScopeType::Subscript {
            let attributes = type_.prev().prev().scope();
            attributes.foreach_attribute(|attr, attr_scope| match attr.str() {
                "vertex" => stage = Some(Stage::Vertex),
                "fragment" => stage = Some(Stage::Fragment),
                "compute" => stage = Some(Stage::Compute),
                "early_fragment_tests" => use_early_frag_test = true,
                "local_size" => local_size = attr_scope.str(),
                "metal_max_total_threads_per_threadgroup" => {
                    metal_max_total_threads_per_threadgroup = attr_scope.str();
                }
                "clip_control" => use_clip_control = true,
                "texture_atomic" => use_texture_atomic = true,
                _ => {}
            });
        }

        if stage.is_some() && type_.str() != "void" {
            self.report_error(type_, "Entry point function must return void.");
            return;
        }

        let fn_ = EntryPoint { parser, stage, fn_body, create_info_decl: RefCell::default() };

        if !local_size.is_empty() {
            if stage != Some(Stage::Compute) {
                self.report_error(type_, "Only compute entry point function can use [[local_size(x,y,z)]].");
            } else {
                fn_.add_info(&format!("LOCAL_GROUP_SIZE{local_size}\n"));
            }
        }
        if use_early_frag_test {
            if stage != Some(Stage::Fragment) {
                self.report_error(type_, "Only fragment entry point function can use [[use_early_frag_test]].");
            } else {
                fn_.add_info("EARLY_FRAGMENT_TEST(true)\n");
            }
        }
        if use_clip_control {
            if stage != Some(Stage::Vertex) {
                self.report_error(type_, "Only vertex entry point function can use [[clip_control]].");
            } else {
                fn_.add_info("BUILTINS(BuiltinBits::CLIP_CONTROL)\n");
            }
        }
        if use_texture_atomic {
            fn_.add_info("BUILTINS(BuiltinBits::TEXTURE_ATOMIC)\n");
        }
        if !metal_max_total_threads_per_threadgroup.is_empty() {
            if stage != Some(Stage::Compute) {
                self.report_error(
                    type_,
                    "Only compute entry point function can use [[metal_max_total_threads_per_threadgroup(x)]].",
                );
            } else {
                fn_.add_info(&format!(
                    "MTL_MAX_TOTAL_THREADS_PER_THREADGROUP{metal_max_total_threads_per_threadgroup}\n"
                ));
            }
        }

        // The argument's name in each form.
        for (pattern, name) in [("[[..]]c?AA", 9), ("[[..]]c?A&A", 10), ("[[..]]c?A(&A)", 11)] {
            args.foreach_match(pattern, |toks| {
                self.lower_entry_point_argument(&fn_, toks[8], toks[name], toks[1].scope());
            });
        }

        if stage.is_some() {
            let mut decl = fn_.create_info_decl.into_inner();
            if decl.is_empty() {
                // Add unused define to avoid warning about unused expression.
                decl += "DEFINE(\"EMPTY_CREATE_INFO\")\n";
            }
            let name = fn_name.str();
            self.metadata_
                .borrow_mut()
                .create_infos_declarations
                .push(format!("GPU_SHADER_CREATE_INFO({name}_infos_)\n{decl}GPU_SHADER_CREATE_END()\n"));
        }
    }

    /// `lower_entry_points_signature`: removes entry point arguments to make it compatible with the legacy code.
    /// Has to run after mutation related to function arguments.
    pub(crate) fn lower_entry_points_signature(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_function(|_, type_, name, args, _, fn_body| {
            let mut is_entry_point = false;
            if type_.prev() == ']' && type_.prev().scope().type_() == ScopeType::Subscript {
                let attributes = type_.prev().prev().scope();
                attributes.foreach_attribute(|attr, _| {
                    is_entry_point |= ["vertex", "fragment", "compute"].contains(&attr.str());
                });
            }
            if !is_entry_point {
                return;
            }

            if args.str() != "()" {
                parser.erase((args.front().next(), args.back().prev()));
            }

            // Mute entry points when not enabled.
            // Could be lifted at some point, but for now required because of stage_in/out parameters.
            // Take attributes into account.
            parser.insert_directive(
                type_.prev().scope().front().prev(),
                &format!("#if defined(ENTRY_POINT_{})", name.str()),
            );
            parser.insert_directive(fn_body.back(), "#endif");
        });
        parser.apply_mutations()?;
        Ok(())
    }
}
