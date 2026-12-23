// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/union.cc (v5.3.1).

//! Unions and bit fields.
//!
//! NOT PORTED: the steps of the legacy compiler (lower_unions, lower_union_accessor_templates).

use crate::ast::{ClassDecl, VarDecl};
use crate::intermediate::ParserException;
use crate::processor::{Parser, SourceProcessor};

impl SourceProcessor {
    /// `lower_union_setters`.
    pub(crate) fn lower_union_setters(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        // Replace assignment pattern.
        // Example: `a.b() = c;` >  `a.b_set_(c);`
        // This pattern is currently only allowed for `union_t`.
        parser.global_scope().foreach_match("A()=", |t| {
            parser.insert_before(t[1], "_set_");
            parser.erase((t[2], t[3]));
            parser.insert_after(t[3].scope().back(), ")");
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_bitfield_setters`.
    pub(crate) fn lower_bitfield_setters(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        // Replace assignment pattern.
        // Example: `a.bitfieldExtract(1,2) = c;` >  `a.bitfieldInsert(c,1,2);`
        parser.global_scope().foreach_match("A(..)=", |t| {
            if t[0].str() != "bitfieldExtract" {
                return;
            }
            let assign = t[5].scope();
            let value = parser.substr(assign.front().next(), assign.back(), false);
            parser.replace(t[0], "bitfieldInsertAssign");
            parser.insert_after(t[1], &format!("{value}, "));
            parser.replace(assign, "");
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_union_accessor_templates_ast`.
    ///
    /// For safety reason, union members need to be declared with the union_t template.
    /// This avoid raw member access which we cannot emulate. Instead this forces the use of the `()`
    /// operator for accessing the members of the enum.
    ///
    /// Need to run before lower_unions.
    pub(crate) fn lower_union_accessor_templates_ast(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        for decl in parser.root().descendants_of_type::<ClassDecl>() {
            if !decl.is_union() {
                continue;
            }
            for var in decl.body().children_of_type::<VarDecl>() {
                let type_ = var.type_();
                let name = type_.identifier().name();
                if name.str() != "union_t" {
                    continue;
                }
                // Remove the template but not the wrapped type.
                parser.erase(*name);
                let param = type_.identifier().template_params();
                if param.is_valid() {
                    parser.erase(param.front());
                    parser.erase(param.back());
                }
            }
        }
        parser.apply_mutations()?;
        Ok(())
    }
}
