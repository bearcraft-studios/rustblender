// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/processor.cc (v5.3.1): the steps only the legacy compiler takes.

//! The steps of `convert_bsl_legacy` that are in processor.cc itself, in its order. The chain is in processor.rs.
//!
//! NOT PORTED: the forms for the tree of nodes nothing calls (lower_implicit_return_types_ast,
//! lower_initializer_implicit_types_ast, lower_aggregate_initializers_ast, lint_global_scope_constants_ast).

use std::cell::Cell;

use crate::enums::ScopeType;
use crate::intermediate::ParserException;
use crate::lexit::TokenType;
use crate::processor::{Parser, SourceProcessor, leading_number};
use crate::scope::{Match, Scope};
use crate::token::Token;

/// Whether a name of more than one letter reads as a swizzle.
pub(crate) fn is_swizzle(name: &str) -> bool {
    name.len() > 1 && (name.bytes().all(|c| b"xyzw".contains(&c)) || name.bytes().all(|c| b"rgba".contains(&c)))
}

/// The types `guarded_scope_mutation` returns a zero of.
const TRIVIAL_TYPES: &[&str] = &[
    "float", "float2", "float3", "float4", "int", "int2", "int3", "int4", "uint", "uint2", "uint3", "uint4",
    "float2x2", "float2x3", "float2x4", "float3x2", "float3x3", "float3x4", "float4x2", "float4x3", "float4x4", "bool",
];

/// The types an aggregate is refused for.
const AGGREGATE_BUILTIN_TYPES: &[&str] = &[
    "float2", "float3", "float4", "float2x2", "float2x3", "float2x4", "float3x2", "float3x3", "float3x4", "float4x2",
    "float4x3", "float4x4", "int2", "int3", "int4", "uint2", "uint3", "uint4", "bool2", "bool3", "bool4",
];

/// Size and alignment of the types a shared structure may hold.
fn shared_type_size(type_: &str) -> Option<(usize, usize)> {
    Some(match type_ {
        "float" | "bool32_t" | "int" | "uint" | "string_t" => (4, 4),
        "float2" | "int2" | "uint2" => (8, 8),
        "float4" | "int4" | "uint4" => (16, 16),
        "float2x4" => (16 * 2, 16),
        "float3x4" => (16 * 3, 16),
        "float4x4" => (16 * 4, 16),
        "packed_float3" | "packed_int3" | "packed_uint3" => (12, 16),
        _ => return None,
    })
}

/// Why a type may not be in a shared structure.
fn shared_type_error(type_: &str) -> Option<String> {
    if type_.contains("char") || type_.contains("short") || type_.contains("half") {
        return Some("Small types are forbidden in shader interfaces.".to_owned());
    }
    match type_ {
        "float3" | "uint3" | "int3" => Some(format!("use packed_{type_} instead of {type_} in shared structure")),
        "bool" => Some("bool is not allowed in shared structure, use bool32_t".to_owned()),
        "float4x3" | "float3x3" | "float2x3" | "float4x2" | "float3x2" | "float2x2" => {
            Some(format!("{type_} is not allowed in shared structure"))
        }
        _ => None,
    }
}

impl SourceProcessor {
    /// `lower_namesless_parameters`.
    pub(crate) fn lower_namesless_parameters(&self, parser: &Parser<'_>) {
        parser.global_scope().foreach_token(TokenType::ParOpen, |tok| {
            if tok.scope().type_() != ScopeType::FunctionArgs {
                return;
            }
            if tok.prev_n(2).str().starts_with("Pipeline") {
                return;
            }
            // Make sure we matched a function definition and not a macro call.
            if tok.prev() != '>' && tok.prev_n(2) != TokenType::Word && tok.prev_n(2) != '>' {
                return;
            }
            let mut i = 0;
            tok.scope().foreach_scope(ScopeType::FunctionArg, |arg| {
                // Skip array declarator, e.g. `float[4]`.
                let mut back = arg.back();
                while back == ']' {
                    back = back.scope().front().prev();
                }
                let is_single_token = back.str_index_start() == arg.front().str_index_start();
                if is_single_token || back.prev() == TokenType::Const || back == '&' || back == '>' {
                    // Append a name for nameless argument.
                    parser.replace(
                        (back.str_index_last_no_whitespace().wrapping_add(1), back.str_index_last()),
                        &format!(" _{i}"),
                    );
                    i += 1;
                }
            });
        });
    }

    /// `lower_swizzle_methods`: support for BLI swizzle syntax. Change C++ swizzle functions into plain swizzle.
    /// IMPORTANT: This prevent the usage of any method with a swizzle name.
    pub(crate) fn lower_swizzle_methods(&self, parser: &Parser<'_>) {
        parser.global_scope().foreach_match(".A()", |tokens| {
            let method_name = tokens[1].str();
            if method_name.len() <= 4 && is_swizzle(method_name) {
                // `.xyz()` -> `.xyz`
                // Keep character count the same. Replace parenthesis by spaces.
                parser.erase((tokens[2], tokens[3]));
            }
        });
    }

    /// `lower_empty_struct`: add padding member to empty structs.
    /// Empty structs are useful for templating.
    pub(crate) fn lower_empty_struct(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_struct(|_, _, _, body| {
            let mut decl_count = 0;
            body.foreach_declaration(|_, _, _, _, _, _, _| decl_count += 1);
            if decl_count == 0 {
                parser.insert_before(body.back(), "int _pad;");
            }
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_stage_function`.
    pub(crate) fn lower_stage_function(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_function(|is_static, fn_type, _, _, _, fn_body| {
            let attr_tok = if is_static { fn_type.prev().prev() } else { fn_type.prev() };
            if attr_tok.is_invalid() || attr_tok != ']' || attr_tok.prev() != ']' {
                return;
            }
            let attributes = attr_tok.prev().scope();
            if attributes.type_() != ScopeType::Attributes {
                return;
            }

            parser.erase(attributes.scope());

            let mut condition = String::new();
            attributes.foreach_attribute(|attr_tok, _| match attr_tok.str() {
                "vertex" => condition += "GPU_VERTEX_SHADER",
                "fragment" => condition += "GPU_FRAGMENT_SHADER",
                "compute" => condition += "GPU_COMPUTE_SHADER",
                _ => {}
            });
            if condition.is_empty() {
                return;
            }
            let condition = format!("defined({condition})");
            self.guarded_scope_mutation(parser, fn_body, &condition, Token::invalid(parser));
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `guarded_scope_mutation`. `fn_type` is invalid for a scope that isn't a function's.
    pub(crate) fn guarded_scope_mutation(
        &self,
        parser: &Parser<'_>,
        scope: Scope<'_>,
        condition: &str,
        fn_type: Token<'_>,
    ) {
        let guard_start = format!("#if {condition}");
        let mut guard_else = String::new();
        if fn_type.is_valid() && fn_type.str() != "void" {
            let type_ = fn_type.str();
            let value = if TRIVIAL_TYPES.contains(&type_) { "(0)" } else { "{}" };
            let line = scope.front().next().line_number();
            guard_else = format!("#else\n#line {line}\n  return {type_}{value};\n");
        }

        parser.insert_directive(scope.front(), &guard_start);
        parser.insert_directive(scope.back().prev(), &(guard_else + "#endif"));
    }

    /// `lower_host_shared_structures`: lint host shared structure for padding and alignment.
    /// Remove the `[[host_shared]]` attribute.
    pub(crate) fn lower_host_shared_structures(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_struct(|struct_keyword, attributes, struct_name, body| {
            if attributes.is_invalid() {
                return;
            }
            parser.erase(attributes.scope());
            let mut is_shared = false;
            attributes.foreach_attribute(|attr, _| is_shared |= attr.str() == "host_shared");
            if !is_shared {
                return;
            }

            let comma = body.find_token(',');
            if comma.is_valid() && comma.scope() == body {
                self.report_error(
                    comma,
                    "comma declaration is not supported in shared struct, expand to multiple definition",
                );
                return;
            }

            let mut offset: usize = 0;
            body.foreach_declaration(|_, _, type_, _, _, array, _| {
                let type_str = type_.str();
                if let Some(message) = shared_type_error(type_str) {
                    self.report_error(type_, &message);
                }

                let (size, alignment) = if let Some(type_info) = shared_type_size(type_str) {
                    type_info
                } else if type_.prev() == TokenType::Enum {
                    // Only 4 bytes enums are allowed.
                    parser.erase(type_.prev());
                    (4, 4)
                } else if type_.prev() == TokenType::Struct {
                    // Erase redundant struct keyword.
                    parser.erase(type_.prev());
                    (16, 16)
                } else {
                    self.report_error(type_, "Unknown type, add 'enum' or 'struct' keyword before the type name");
                    return;
                };

                let align = alignment - (offset % alignment);
                if align != alignment {
                    self.report_error(type_, &format!("Misaligned member, missing {align} padding bytes"));
                }

                // For macro or expression assume value is multiple of 4.
                let array_size = if array.is_valid() { self.static_array_size(array, 4) } else { 1 };
                offset = offset.wrapping_add(size.wrapping_mul(array_size as usize));
            });

            // Only check for std140 padding for bigger structs. Otherwise consider the struct to be for
            // storage buffers. Eventually we could add an attribute for that usage.
            let mut is_std140_compatible = true;
            if offset < 32 {
                is_std140_compatible = offset.is_multiple_of(16);
            } else if !offset.is_multiple_of(16) {
                self.report_error(
                    struct_name,
                    &format!("Alignment issue, missing {} padding bytes", 16 - (offset % 16)),
                );
            }
            // Insert an alias to the type that will get referenced for shaders that enforce usage of
            // linted types.
            let name = struct_name.str();
            let mut directive = format!("#define {name}{} {name}\n", Self::LINTED_STRUCT_SUFFIX);
            if is_std140_compatible {
                directive +=
                    &format!("#define {name}{}{} {name}\n", Self::LINTED_STRUCT_SUFFIX, Self::UNIFORM_STRUCT_SUFFIX);
            }
            parser.insert_directive(struct_keyword.prev(), &directive);
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lint_unbraced_statements`.
    pub(crate) fn lint_unbraced_statements(&self, parser: &Parser<'_>) {
        for pattern in ["i(..)", "I", "f(..)", "F(..)"] {
            parser.global_scope().foreach_match(pattern, |toks| {
                let mut end_tok = toks.back();
                if end_tok.next() == TokenType::If || end_tok.scope().type_() == ScopeType::Preprocessor {
                    return;
                }
                if end_tok.next() == '[' && end_tok.next().next() == '[' {
                    end_tok = end_tok.next().scope().back();
                }
                if end_tok.next() != '{' {
                    self.report_error(end_tok, "Missing curly braces after flow control statement.");
                }
            });
        }
    }

    /// `lower_noop_keywords`.
    pub(crate) fn lower_noop_keywords(&self, parser: &Parser<'_>) {
        // inline has no equivalent in GLSL and is making parsing more complicated.
        parser.global_scope().foreach_token(TokenType::Inline, |tok| parser.erase(tok));
        // static have no meaning for the shading language when not inside a struct.
        // Removing to make parsing easier.
        parser.global_scope().foreach_token(TokenType::Static, |tok| {
            let scope_type = tok.scope().type_();
            if scope_type != ScopeType::Struct
                && scope_type != ScopeType::Preprocessor
                && tok.next() != TokenType::Constexpr
            {
                parser.erase(tok);
            }
        });

        // Erase `public:` and `private:` keywords. Access is checked by C++ compilation.
        for type_ in [TokenType::Private, TokenType::Public] {
            parser.global_scope().foreach_token(type_, |tok| {
                if tok.next() == ':' {
                    parser.erase((tok, tok.next()));
                } else {
                    self.report_error(tok, "Expecting colon ':' after access specifier");
                }
            });
        }

        self.lower_template_dependent_names(parser);
    }

    /// `lower_trailing_comma_in_list`.
    pub(crate) fn lower_trailing_comma_in_list(&self, parser: &Parser<'_>) {
        parser.global_scope().foreach_match(",}", |t| parser.erase(t[0]));
    }

    /// `lower_comma_separated_declarations`: allow easier parsing of struct member declaration.
    /// Example: `int a, b;` > `int a; int b;`
    pub(crate) fn lower_comma_separated_declarations(&self, parser: &Parser<'_>) {
        for pattern in ["AA,", "AA[..],"] {
            parser.global_scope().foreach_match(pattern, |t| {
                if t[0].scope().type_() != ScopeType::Struct {
                    return;
                }
                let replacement = format!(";{}", t[0].str());
                let mut comma = t[2];
                while comma == ',' || comma == '[' {
                    if comma == '[' {
                        comma = comma.scope().back().next();
                        continue;
                    }
                    parser.replace_keep_whitespace(comma, &replacement);
                    comma = comma.next().next();
                }
            });
        }
    }

    /// `lower_implicit_return_types`.
    pub(crate) fn lower_implicit_return_types(&self, parser: &Parser<'_>) {
        parser.global_scope().foreach_function(|_, type_, _, _, _, fn_body| {
            let type_ = type_.str();
            fn_body.foreach_match("rA?{..};", |toks| {
                let list = toks[3].scope();
                if list.front().next() == '.' {
                    // `return {1, 2};` > `T tmp = T{1, 2}; return tmp;`
                    // This syntax allow to support designated initializer.
                    parser.insert_before(toks[0], &format!("{{{type_} _tmp = {type_}{}; ", list.str()));
                    let start = if toks[1].is_valid() { toks[1] } else { list.front() };
                    parser.replace((start, list.back()), "_tmp;}");
                } else if toks[1].is_invalid() {
                    // Regular initializer list. Keep it simple.
                    parser.insert_after(toks[0], type_);
                }
            });
        });
    }

    /// `lower_initializer_implicit_types`.
    pub(crate) fn lower_initializer_implicit_types(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        for type_ in [ScopeType::FunctionArg, ScopeType::Function] {
            parser.global_scope().foreach_scope(type_, |s| {
                // Auto insert equal.
                s.foreach_match("AA{..}", |t| parser.insert_before(t[2], &format!(" = {}", t[0].str())));
                // Auto insert type.
                s.foreach_match("AA={..}", |t| parser.insert_before(t[3], t[0].str()));
            });
        }
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_designated_initializers`.
    pub(crate) fn lower_designated_initializers(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        // Transform to compatibility macro.
        parser.global_scope().foreach_match("A{.A=", |t| {
            if t[0].prev() != '=' || t[0].prev().prev() != TokenType::Word {
                self.report_error(t[0], "Designated initializers are only supported in assignments");
                return;
            }
            // Lint for nested aggregates.
            let nested_aggregate_end = t[0].scope().find_token(TokenType::BracketClose);
            if nested_aggregate_end != t[3] {
                let nested_aggregate_start = nested_aggregate_end.scope().front();
                if nested_aggregate_start.prev() != TokenType::Word {
                    self.report_error(nested_aggregate_start, "Nested anonymous aggregate is not supported");
                    return;
                }
            }
            let assign_tok = t[0].prev();
            let var = t[0].prev().prev();
            let aggregate = t[2].scope();

            parser.insert_before(assign_tok, ";");
            parser.erase((assign_tok, t[1]));
            aggregate.foreach_match(".A=", |t| {
                if t[0].scope() != aggregate {
                    self.report_error(t[0], "Nested initializer lists are not supported");
                    return;
                }
                parser.insert_before(t[0], var.str());
                let value_end = t[2].scope().back();
                parser.insert_after(value_end, ";");
                if value_end.next() == ',' {
                    parser.erase(value_end.next());
                }
            });
            parser.erase((aggregate.back(), aggregate.back().next()));
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_aggregate_initializers`: support for **full** aggregate initialization.
    /// They are converted to default constructor for GLSL.
    pub(crate) fn lower_aggregate_initializers(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        loop {
            // Transform to compatibility macro.
            parser.global_scope().foreach_match("A{..}", |t| {
                if t[0].prev() == TokenType::Struct {
                    return;
                }
                if AGGREGATE_BUILTIN_TYPES.contains(&t[0].str()) {
                    self.report_error(
                        t[0],
                        "Aggregate is error prone for built-in vector and matrix types, use constructors instead",
                    );
                }
                if t[1].scope().token_count() == 2 {
                    // Call generated default ctor.
                    parser.insert_after(t.front(), "_ctor_");
                    parser.replace((t[1], t[4]), "()");
                    return;
                }
                // Lint for nested aggregates.
                let nested_aggregate_end = t[1].scope().find_token(TokenType::BracketClose);
                if nested_aggregate_end != t[4] {
                    let nested_aggregate_start = nested_aggregate_end.scope().front();
                    if nested_aggregate_start.prev() != TokenType::Word {
                        self.report_error(nested_aggregate_start, "Nested anonymous aggregate is not supported");
                    }
                }
                parser.insert_before(t[0], "_ctor(");
                parser.insert_before(t[1], ")");
                parser.erase(t[1]);
                if t[4].prev() == ',' {
                    parser.erase(t[4].prev());
                }
                parser.insert_before(t[4], " _rotc()");
                parser.erase(t[4]);
            });
            if !parser.apply_mutations()? {
                return Ok(());
            }
        }
    }

    /// `lower_array_initializations`.
    pub(crate) fn lower_array_initializations(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_match("AA[..]={..};", |toks| {
            let type_tok = toks[0];
            let name_tok = toks[1];
            let array_scope = toks[2].scope();
            let list_scope = toks[7].scope();

            // Auto array size.
            let array_scope_tok_len = array_scope.token_count();
            if array_scope_tok_len == 2 {
                let mut comma_count = 0;
                list_scope.foreach_token(TokenType::Comma, |t| {
                    if t.scope() == list_scope {
                        comma_count += 1;
                    }
                });
                let list_len = if comma_count > 0 { comma_count + 1 } else { 0 };
                if list_len == 0 {
                    self.report_error(name_tok, "Array size must be greater than zero.");
                }
                parser.insert_after(array_scope.get(0), &list_len.to_string());
            } else if array_scope_tok_len == 3
                && array_scope.get(1) == TokenType::Number
                && leading_number(array_scope.get(1).str()) == 0
            {
                self.report_error(name_tok, "Array size must be greater than zero.");
            }

            // Lint nested initializer list.
            list_scope.foreach_token(TokenType::BracketOpen, |tok| {
                if tok != list_scope.front() {
                    self.report_error(name_tok, "Nested initializer list is not supported.");
                }
            });

            // Mutation to compatible syntax.
            parser.insert_before(list_scope.front(), &format!("ARRAY_T({}) ARRAY_V(", type_tok.str()));
            parser.insert_after(list_scope.back(), ")");
            parser.erase(list_scope.front());
            parser.erase(list_scope.back());
            if list_scope.back().prev() == ',' {
                parser.erase(list_scope.back().prev());
            }
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `strip_whitespace`: without the spaces and line breaks at the end.
    pub(crate) fn strip_whitespace(str_: &str) -> &str {
        str_.trim_end_matches([' ', '\n'])
    }

    /// `lower_function_default_arguments`: expand functions with default arguments to function overloads.
    /// Expects formatted input and that function bodies are followed by newline.
    pub(crate) fn lower_function_default_arguments(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_function(|is_static, fn_type, fn_name, fn_args, fn_const, fn_body| {
            if !fn_args.contains_token('=') {
                return;
            }

            let is_method = fn_type.scope().type_() == ScopeType::Struct;
            let struct_name = if is_method { fn_type.scope().front().prev().str() } else { "" };
            let call_prefix = match (fn_type.str() != "void", is_method, is_static) {
                (true, true, true) => format!("return {struct_name}{}", Self::NAMESPACE_SEPARATOR),
                (false, true, true) => format!("{struct_name}{}", Self::NAMESPACE_SEPARATOR),
                (true, true, false) => "return this->".to_owned(),
                (false, true, false) => "this->".to_owned(),
                (true, false, _) => "return ".to_owned(),
                (false, false, _) => String::new(),
            };

            let mut args_decl = String::new();
            let mut args_names = String::new();
            let mut fn_overloads: Vec<String> = Vec::new();

            fn_args.foreach_scope(ScopeType::FunctionArg, |arg| {
                let equal = arg.find_token('=');
                let comma = if args_decl.is_empty() { "" } else { ", " };
                if equal.is_invalid() {
                    args_decl += comma;
                    args_decl += arg.str_with_whitespace();
                    args_names += comma;
                    args_names += arg.back().str();
                } else {
                    let arg_name = equal.prev().str();
                    let value = parser.substr_range_inclusive(equal.next(), arg.back());
                    let decl = parser.substr_range_inclusive(arg.front(), equal.prev());

                    fn_overloads.push(format!(
                        "{} {}({args_decl}){}\n{{\n#line {}\n  {call_prefix}{}({args_names}{comma}{value});\n}}\n",
                        fn_type.str(),
                        fn_name.str(),
                        if fn_const { " const" } else { "" },
                        fn_type.line_number(),
                        fn_name.str(),
                    ));

                    args_decl += comma;
                    args_decl += Self::strip_whitespace(&decl);
                    args_names += comma;
                    args_names += arg_name;
                    // Erase the value assignment and keep the declaration.
                    parser.erase(equal.scope());
                }
            });
            let end_of_fn_char = fn_body.back().line_end().wrapping_add(1);
            // Have to reverse the declaration order.
            for overload in fn_overloads.iter().rev() {
                parser.insert_line_number(end_of_fn_char, fn_type.line_number(), "");
                parser.insert_after(end_of_fn_char, overload);
            }
            parser.insert_line_number(end_of_fn_char, fn_body.back().line_number() + 1, "");
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_reference_variables`. To be run after `lower_reference_arguments()`.
    pub(crate) fn lower_reference_variables(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_function(|_, _, _, fn_args, _, fn_scope| {
            fn_scope.foreach_match("c?A&A=", |tokens| {
                self.lower_reference_variable(parser, fn_args, fn_scope, tokens);
            });
        });
        parser.apply_mutations()?;

        parser.global_scope().foreach_match("c?A&A=", |tokens| {
            self.report_error(tokens[4], "Reference is defined inside a global or unterminated scope.");
        });
        Ok(())
    }

    /// One definition of a reference: `c?A&A=`.
    fn lower_reference_variable<'p>(
        &self,
        parser: &'p Parser<'_>,
        fn_args: Scope<'p>,
        fn_scope: Scope<'p>,
        tokens: &Match<'p>,
    ) {
        const ACCESSORS: &[&str] = &[
            "specialization_constant_get",
            "push_constant_get",
            "interface_get",
            "resource_table_get",
            "attribute_get",
            "buffer_get",
            "srt_access",
            "sampler_get",
            "image_get",
        ];

        let name = tokens[4];
        let assignment = tokens[5].scope();

        let mut decl_start = if tokens[0].is_valid() { tokens[0] } else { tokens[2] };
        // Take attribute into account.
        if decl_start.prev() == ']' {
            decl_start = decl_start.prev().scope().front();
        }
        // Take ending ; into account.
        let decl_end = assignment.back().next();

        // Assert definition doesn't contain any side effect.
        for type_ in [TokenType::Increment, TokenType::Decrement] {
            assignment.foreach_token(type_, |token| {
                self.report_error(token, "Reference definitions cannot have side effects.");
            });
        }
        assignment.foreach_token(TokenType::ParOpen, |token| {
            if !ACCESSORS.contains(&token.prev().str()) {
                self.report_error(token, "Reference definitions cannot contain function calls.");
            }
        });
        assignment.foreach_scope(ScopeType::Subscript, |subscript| {
            if subscript.token_count() != 3 {
                self.report_error(
                    subscript.front(),
                    "Array subscript inside reference declaration must be a single variable or a constant, not an \
                     expression.",
                );
                return;
            }

            let index_var = subscript.get(1);
            if index_var == TokenType::Number {
                // Literals are fine.
                return;
            }

            // Search if index variable definition qualifies it as `const`: (is const, is reference).
            let found: Cell<Option<(bool, bool)>> = Cell::new(None);
            for scope in [fn_args, fn_scope] {
                scope.foreach_match("c?A&?A", |tokens| {
                    if tokens[5].str_index_start() < index_var.str_index_start() && tokens[5].str() == index_var.str() {
                        found.set(Some((tokens[0].is_valid(), tokens[3].is_valid())));
                    }
                });
            }
            let message = match found.get() {
                None => {
                    "Cannot locate array subscript variable declaration. If it is a global variable, assign it to a \
                     temporary const variable for indexing inside the reference."
                }
                Some((false, _)) => "Array subscript variable must be declared as const qualified.",
                Some((true, true)) => "Array subscript variable must not be declared as reference.",
                Some((true, false)) => return,
            };
            self.report_error(index_var, message);
        });

        let definition = parser.substr_range_inclusive(assignment.get(1), assignment.back());

        let mut error = false;
        // Replace declaration.
        parser.erase((decl_start, decl_end));
        // Replace all occurrences with definition.
        name.scope().foreach_token(TokenType::Word, |token| {
            // Do not match member access or function calls.
            if error || token.prev() == '.' || token.next() == '(' {
                return;
            }
            if token.str_index_start() > decl_end.str_index_last() && token.str() == name.str() {
                if token.prev() == '&' && token.next() == '=' {
                    self.report_error(token, "Local reference shadowing is not allowed.");
                    error = true;
                } else {
                    parser.replace(token, &definition);
                }
            }
        });
    }

    /// `lint_global_scope_constants`. Assume formatted source with our code style. Cannot be applied to python
    /// shaders. Example: `const uint global_var = 1u;`.
    pub(crate) fn lint_global_scope_constants(&self, parser: &Parser<'_>) {
        parser.global_scope().foreach_match("cAA=", |tokens| {
            if tokens[0].scope().type_() == ScopeType::Global {
                self.report_error(
                    tokens[2],
                    "Global scope constant expression found. These get allocated per-thread in MSL. Use Macro's or \
                     uniforms instead.",
                );
            }
        });
    }

    /// `static_array_size`: the size an array's brackets give as a number, or the fallback.
    pub(crate) fn static_array_size(&self, array: Scope<'_>, fallback_value: i32) -> i32 {
        if array.token_count() == 3 && array.get(1) == TokenType::Number {
            // A number begins with a digit, but for `.5`.
            let number = array.get(1).str();
            if number.starts_with(|c: char| c.is_ascii_digit()) {
                return leading_number(number) as i32;
            }
            self.report_error(array.front(), "Invalid array size, expecting integer literal");
        }
        fallback_value
    }
}
