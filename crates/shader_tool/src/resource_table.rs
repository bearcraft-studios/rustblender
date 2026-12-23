// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/resource_table.cc (v5.3.1).

//! Shader resource tables.
//!
//! NOT PORTED: the steps of the legacy compiler (lower_srt_accessor_templates, lower_srt_member_access,
//! lower_srt_arguments, lower_resource_access_functions, lower_using, lower_resource_table).

use crate::ast::{ClassDecl, Declarator, Preprocessor, VarDecl};
use crate::intermediate::ParserException;
use crate::processor::{Parser, SourceProcessor};

impl SourceProcessor {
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
