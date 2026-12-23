// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/struct.cc (v5.3.1).

//! Classes: `this`, constructors and methods.
//!
//! NOT PORTED: the steps of the legacy compiler (lower_classes, lint_constructors, lint_forward_declared_structs,
//! lower_default_constructors, lower_implicit_member, lower_method_definitions, lower_structured_bindings).

use crate::ast::{ClassDecl, FuncCall, FuncForwardDecl, Preprocessor};
use crate::enums::ScopeType;
use crate::intermediate::ParserException;
use crate::lexit::TokenType;
use crate::processor::{Parser, SourceProcessor};

impl SourceProcessor {
    /// `lower_this_keyword`.
    pub(crate) fn lower_this_keyword(&self, parser: &Parser<'_>) {
        // NOTE: We need to avoid the case of `a * this->b` being replaced as 2 dereferences.

        // `(*this)` -> `(this_)`
        parser.global_scope().foreach_match("*T)", |t| parser.replace((t[0], t[1]), "this_"));
        // `return *this;` -> `return this_;`
        parser.global_scope().foreach_match("*T;", |t| parser.replace((t[0], t[1]), "this_"));
        // `this->` -> `this_.`
        parser.global_scope().foreach_match("T->", |t| parser.replace((t[0], t[2]), "this_."));
    }

    /// `lower_constructors`.
    pub(crate) fn lower_constructors(&self, parser: &Parser<'_>) -> Result<(), ParserException> {
        for call in parser.root().descendants_of_type::<FuncCall>() {
            if call.identifier().str() != "_ctor" {
                continue;
            }
            let comma = call.parameters().child_first().back().next();
            if comma != ',' {
                self.report_error(comma, "Compiler error: expecting comma");
            }
            parser.replace(comma, ")");
            parser.replace(call.back(), " _rotc()");
        }
        self.stop_on_error()
    }

    /// `lower_method_calls`: transform `a.fn(b)` into `fn(a, b)`.
    pub(crate) fn lower_method_calls(&self, parser: &mut Parser<'_>, with_prefix: bool) -> Result<(), ParserException> {
        loop {
            parser.global_scope().foreach_scope(ScopeType::Function, |scope| {
                scope.foreach_match(".A(", |tokens| {
                    let (dot, func, par_open) = (tokens[0], tokens[1], tokens[2]);
                    let end_of_this = dot.prev();
                    let mut start_of_this = end_of_this;
                    loop {
                        if start_of_this == ')' {
                            // Function call. Take argument scope and function name. No recursion.
                            start_of_this = start_of_this.scope().front().prev();
                            break;
                        }
                        if start_of_this == ']' {
                            // Array subscript. Take scope and continue.
                            start_of_this = start_of_this.scope().front().prev();
                            continue;
                        }
                        if start_of_this == TokenType::Word {
                            // Member.
                            if start_of_this.prev() == '.' {
                                start_of_this = start_of_this.prev().prev();
                                // Continue until we find root member.
                                continue;
                            }
                            // End of chain.
                            break;
                        }
                        self.report_error_at(
                            start_of_this.line_number(),
                            start_of_this.char_number(),
                            &start_of_this.line_str(),
                            "lower_method_call parsing error",
                        );
                        break;
                    }
                    let this_str = parser.substr_range_inclusive(start_of_this, end_of_this);
                    let prefix = if with_prefix { Self::METHOD_CALL_PREFIX } else { "" };
                    let separator = if par_open.next() == ')' { "" } else { ", " };
                    // `a.fn(b)` -> `_fn(a, b)`
                    parser.replace_try(
                        (start_of_this, par_open),
                        &format!("{prefix}{}({this_str}{separator}", func.str()),
                    );
                });
            });
            if !parser.apply_mutations()? {
                return Ok(());
            }
        }
    }

    /// `lower_method_forward_declaration`.
    pub(crate) fn lower_method_forward_declaration(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        for directive in parser.root().children_of_type::<Preprocessor>() {
            if !directive.str().starts_with("#pragma member_forward_decl") {
                continue;
            }
            let cls_name = directive.back().str();
            let fwd_decl = FuncForwardDecl::from(directive.next());
            if !fwd_decl.is_valid() {
                self.report_error(
                    directive.front(),
                    "Compiler error: expecting forward declaration after 'pragma member_forward_decl'",
                );
            }
            // Search for declaration.
            let cls_decl =
                parser.root().children_of_type::<ClassDecl>().find(|decl| decl.identifier().str() == cls_name);
            let Some(cls_decl) = cls_decl else {
                self.report_error(
                    fwd_decl.front(),
                    &format!("Compiler error: can't locate class instantiation of '{cls_name}'"),
                );
                continue;
            };
            // Move the forward declaration.
            parser.insert_after(cls_decl.back(), &format!("#ifndef GPU_METAL\n{}\n#endif\n", fwd_decl.str()));
            parser.replace((directive.front(), fwd_decl.back()), "");
        }
        self.stop_on_error()?;
        parser.apply_mutations()?;
        Ok(())
    }
}
