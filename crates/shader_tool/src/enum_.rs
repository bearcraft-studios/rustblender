// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/enum.cc (v5.3.1).

//! Enumerations, of the legacy compiler.
//!
//! NOT PORTED: lower_enums_ast, which nothing calls.

use crate::enums::ScopeType;
use crate::intermediate::ParserException;
use crate::lexit::TokenType;
use crate::processor::{Parser, SourceProcessor};
use crate::scope::Scope;
use crate::token::Token;

/// Stands for the value of an enumerator that has none until the one before it is known.
const PLACEHOLDER_VALUE: &str = "=__auto__";

/// The tokens of an enum declaration; `class_tok` is invalid without `class`.
struct EnumDecl<'a> {
    enum_tok: Token<'a>,
    class_tok: Token<'a>,
    enum_name: Token<'a>,
    enum_type: Token<'a>,
    enum_scope: Scope<'a>,
    is_host_shared: bool,
}

/// An unsigned type (its name begins with `u`) has unsigned literals.
fn literal_suffix(type_: &str) -> &'static str {
    if type_.starts_with('u') { "u" } else { "" }
}

impl SourceProcessor {
    /// `lower_enums`: transform C,C++ enum declaration into GLSL compatible defines and constants:
    ///
    /// ```text
    /// enum MyEnum : uint {
    ///   ENUM_1 = 0u,
    ///   ENUM_2 = 1u,
    /// };
    /// ```
    /// becomes
    /// ```text
    /// #define MyEnum uint
    /// constant static constexpr uint ENUM_1 = 0u;
    /// constant static constexpr uint ENUM_2 = 1u;
    /// ```
    ///
    /// It is made like so to avoid messing with error lines, allowing to point at the exact
    /// location inside the source file.
    ///
    /// IMPORTANT: This has some requirements:
    /// - Enums needs to have underlying types set to uint32_t to make them usable in UBO and SSBO.
    pub(crate) fn lower_enums(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        for pattern in ["MA{", "MSA{"] {
            parser.global_scope().foreach_match(pattern, |tokens| {
                self.report_error(tokens[0], "enum declaration must explicitly use an underlying type");
            });
        }

        // The pattern of each form and the place of its `{`.
        for (pattern, body) in [("MSA:A{", 5), ("MA:A{", 4), ("MS[[A]]A:A{", 10), ("M[[A]]A:A{", 9)] {
            parser.global_scope().foreach_match(pattern, |t| {
                let enum_scope = t[body].scope();
                let start = format!(" = 0{}", literal_suffix(enum_scope.front().prev().str()));
                let insert = |name: Token<'_>, replacement: &str| {
                    if name.next() == ',' || name.next() == '}' {
                        parser.insert_after(name, replacement);
                    }
                };
                enum_scope.foreach_match("{A", |t| insert(t[1], &start));
                enum_scope.foreach_match(",A", |t| insert(t[1], PLACEHOLDER_VALUE));
            });
        }
        parser.apply_mutations()?;

        // The pattern of each form and the places of `class`, the name, the type and `{`.
        let forms = [
            ("MSA:A{", Some(1), 2, 4, 5, false),
            ("MA:A{", None, 1, 3, 4, false),
            ("MS[[A]]A:A{", Some(1), 7, 9, 10, true),
            ("M[[A]]A:A{", None, 6, 8, 9, true),
        ];
        for (pattern, class_tok, name, type_, body, is_host_shared) in forms {
            parser.global_scope().foreach_match(pattern, |tokens| {
                self.lower_enum(
                    parser,
                    &EnumDecl {
                        enum_tok: tokens[0],
                        class_tok: class_tok.map_or(Token::invalid(parser), |i: usize| tokens[i]),
                        enum_name: tokens[name],
                        enum_type: tokens[type_],
                        enum_scope: tokens[body].scope(),
                        is_host_shared,
                    },
                );
            });
        }
        parser.apply_mutations()?;

        parser.global_scope().foreach_token(TokenType::Enum, |tok| {
            self.report_error(tok, "invalid enum declaration, likely missing underlying type");
        });
        Ok(())
    }

    /// The original's `process_enum`.
    fn lower_enum(&self, parser: &Parser<'_>, decl: &EnumDecl<'_>) {
        let type_str = decl.enum_type.str();
        let enum_name = decl.enum_name.str();
        let insert_at = decl.enum_tok.prev();

        let mut previous_value = "error_invalid_first_value".to_owned();
        decl.enum_scope.foreach_scope(ScopeType::Assignment, |scope| {
            let name_tok = scope.front().prev();
            let mut name = name_tok.str().to_owned();
            let mut value = scope.str().to_owned();
            if value == PLACEHOLDER_VALUE {
                value = format!("= {previous_value} + 1{}", literal_suffix(type_str));
            }
            if decl.class_tok.is_valid() {
                name = format!("{enum_name}::{name}");
            }
            parser.insert_line_number(insert_at, name_tok.line_number(), "");
            parser.insert_after(insert_at, &format!("static constexpr {type_str} {name} {value};\n"));

            previous_value = name;
        });
        parser.insert_directive(insert_at, &format!("#define {enum_name} {type_str}\n"));
        if decl.is_host_shared {
            if type_str != "uint32_t" && type_str != "int32_t" {
                self.report_error(
                    decl.enum_type,
                    "Host shared enum declaration must use uint32_t or int32_t underlying type",
                );
                return;
            }
            parser.insert_directive(
                insert_at,
                &format!("#define {enum_name}{} {enum_name}\n", Self::LINTED_STRUCT_SUFFIX),
            );
        }
        parser.insert_directive(insert_at, &format!("{enum_name} {enum_name}_ctor_() {{ return {enum_name}(0); }}"));
        parser.erase((decl.enum_tok, decl.enum_scope.back().next()));
    }
}
