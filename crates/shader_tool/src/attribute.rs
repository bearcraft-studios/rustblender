// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/attribute.cc (v5.3.1).

//! Attributes.

use crate::ast::{Attr, AttrList, NodeType};
use crate::enums::ScopeType;
use crate::intermediate::ParserException;
use crate::lexit::TokenType;
use crate::processor::{Parser, SourceProcessor};
use crate::scope::Scope;
use crate::token::Token;

/// How many arguments an attribute takes: the first number and how many follow it.
fn attribute_arg_count(attr: &str) -> Option<(i32, i32)> {
    Some(match attr {
        // No argument.
        "base_instance"
        | "clip_control"
        | "clip_distance"
        | "compilation_constant"
        | "compute"
        | "early_fragment_tests"
        | "fallthrough"
        | "flat"
        | "frag_coord"
        | "frag_stencil_ref"
        | "fragment"
        | "front_facing"
        | "bary_coord"
        | "global_invocation_id"
        | "host_shared"
        | "in"
        | "instance_id"
        | "instance_index"
        | "layer"
        | "legacy_info"
        | "legacy_iface"
        | "local_invocation_id"
        | "local_invocation_index"
        | "maybe_unused"
        | "no_perspective"
        | "node"
        | "nodiscard"
        | "num_work_groups"
        | "out"
        | "point_coord"
        | "point_size"
        | "position"
        | "push_constant"
        | "resource_table"
        | "shared"
        | "smooth"
        | "static_branch"
        | "subpass_in"
        | "texture_atomic"
        | "unroll"
        | "vertex"
        | "vertex_id"
        | "viewport_index"
        | "work_group_id" => (0, 0),
        // 1 argument.
        "attribute"
        | "condition"
        | "frag_color"
        | "frag_depth"
        | "frequency"
        | "unroll_n"
        | "index"
        | "metal_max_total_threads_per_threadgroup"
        | "raster_order_group"
        | "sampler"
        | "specialization_constant"
        | "uniform"
        | "acceleration_structure" => (1, 1),
        // 2 arguments.
        "storage" | "subpass_input" => (2, 1),
        // 3 arguments.
        "image" => (3, 1),
        // 1-3 arguments.
        "local_size" => (1, 3),
        _ => return None,
    })
}

/// How many arguments the legacy compiler asks of an attribute: 0 for none at all, else the number its message names;
/// it only checks that there are some. None for an attribute it does not know, or whose place alone counts.
fn legacy_attribute_arg_count(attr: &str) -> Option<i32> {
    Some(match attr {
        "base_instance"
        | "clip_distance"
        | "force_inline"
        | "compilation_constant"
        | "compute"
        | "shared"
        | "early_fragment_tests"
        | "flat"
        | "frag_coord"
        | "frag_stencil_ref"
        | "fragment"
        | "front_facing"
        | "bary_coord"
        | "global_invocation_id"
        | "in"
        | "instance_id"
        | "instance_index"
        | "layer"
        | "local_invocation_id"
        | "local_invocation_index"
        | "no_perspective"
        | "num_work_groups"
        | "out"
        | "subpass_in"
        | "point_coord"
        | "point_size"
        | "position"
        | "push_constant"
        | "resource_table"
        | "smooth"
        | "vertex_id"
        | "legacy_info"
        | "legacy_iface"
        | "vertex"
        | "viewport_index"
        | "work_group_id"
        | "maybe_unused"
        | "fallthrough"
        | "nodiscard"
        | "node"
        | "clip_control"
        | "texture_atomic" => 0,
        "acceleration_structure"
        | "attribute"
        | "index"
        | "frag_color"
        | "frag_depth"
        | "uniform"
        | "condition"
        | "raster_order_group"
        | "frequency"
        | "sampler"
        | "specialization_constant" => 1,
        "storage" | "subpass_input" => 2,
        "image" => 3,
        _ => return None,
    })
}

impl SourceProcessor {
    /// `lower_noop_attributes`.
    pub(crate) fn lower_noop_attributes(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_token(TokenType::SquareOpen, |par_open| {
            if par_open.next() != '[' {
                return;
            }
            let attributes = par_open.next().scope();
            attributes.foreach_attribute(|attr, _| {
                if attr.str() == "maybe_unused" || attr.str() == "fallthrough" {
                    if attr.next() == ',' {
                        parser.erase((attr, attr.next()));
                    } else if attr.prev() == ',' {
                        parser.erase((attr.prev(), attr));
                    } else if attr.next() == ']' {
                        parser.erase(attributes.scope());
                    }
                }
            });
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// What is wrong with one attribute of a list, for `lint_attributes`.
    fn lint_attribute(attributes: Scope<'_>, attr: Token<'_>, attr_scope: Scope<'_>) -> Option<String> {
        let prev_tok = attributes.front().prev().prev();
        match attr.str() {
            "local_size" | "metal_max_total_threads_per_threadgroup" => {
                if attr_scope.is_invalid() {
                    return Some("This attribute requires at least 1 argument".to_owned());
                }
            }
            "host_shared" => {
                return (prev_tok != TokenType::Struct && prev_tok != TokenType::Enum)
                    .then(|| "host_shared attributes must be placed after a struct or an enum definition".to_owned());
            }
            "unroll" | "unroll_n" => {
                return (prev_tok.scope().front().prev() != TokenType::For)
                    .then(|| "[[unroll]] attribute must be declared after a 'for' statement".to_owned());
            }
            "static_branch" => {
                return (prev_tok.scope().front().prev() != TokenType::If)
                    .then(|| "[[static_branch]] attribute must be declared after a 'if' condition".to_owned());
            }
            attr_str => match legacy_attribute_arg_count(attr_str) {
                None => return Some("Unrecognized attribute".to_owned()),
                Some(0) if attr_scope.is_valid() => {
                    return Some("This attribute requires no argument".to_owned());
                }
                Some(count) if count != 0 && attr_scope.is_invalid() => {
                    let plural = if count == 1 { "" } else { "s" };
                    return Some(format!("This attribute requires {count} argument{plural}"));
                }
                Some(_) => {}
            },
        }

        if attr.str() == "fallthrough" {
            // Placement is too complicated to check. C++ compilation should already have checked.
            return None;
        }

        // Placement is maybe correct. Could refine a bit more.
        let is_placed = prev_tok.is_invalid()
            || ['(', '{', ';', ',', '}', ')', '\n', ' ', '>'].iter().any(|c| prev_tok == *c)
            || prev_tok.scope().type_() == ScopeType::Preprocessor;
        (!is_placed).then(|| "attribute must be declared at a start of a declaration".to_owned())
    }

    /// `lint_attributes`.
    pub(crate) fn lint_attributes(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_token(TokenType::SquareOpen, |par_open| {
            if par_open.next() != '[' {
                return;
            }
            let attributes = par_open.next().scope();
            let mut invalid = false;
            attributes.foreach_attribute(|attr, attr_scope| {
                if let Some(message) = Self::lint_attribute(attributes, attr, attr_scope) {
                    self.report_error(attr, &message);
                    invalid = true;
                }
            });
            if invalid {
                // Erase invalid attributes to avoid spawning more errors.
                parser.erase(attributes.scope());
            }
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lint_attributes_ast`. As in the original it looks at the root's own attributes only, and the last check asks
    /// for two parents at once.
    pub(crate) fn lint_attributes_ast(&self, parser: &Parser<'_>) {
        for attr in parser.root().children_of_type::<Attr>() {
            let param = attr.parameters();
            let attr_str = attr.identifier().str();
            let Some((start, size)) = attribute_arg_count(attr_str) else {
                self.report_error(attr.front(), "Unrecognized attribute");
                return;
            };
            let last = start + size - 1;

            if size == 0 && param.is_valid() {
                self.report_error(param.front(), "This attribute requires no argument");
                return;
            }

            let arg_count = param.child_count();
            if size == 1 && arg_count != start {
                self.report_error(param.front(), &format!("This attribute requires {start} argument(s)"));
                return;
            }
            // Never true: kept as the original has it.
            if size != 1 && arg_count < start && arg_count > last {
                self.report_error(
                    param.front(),
                    &format!("This attribute requires between {start} and {last} argument(s)"),
                );
                return;
            }

            let parent_type = attr.parent().type_();
            if attr_str == "host_shared" && parent_type != NodeType::ClassDecl {
                self.report_error(attr.front(), "host_shared attribute must be inside a struct or an enum definition");
                return;
            }

            let parent_parent_type = attr.parent().parent().type_();
            if (attr_str == "unroll" || attr_str == "unroll_n")
                && (parent_type != NodeType::Condition || parent_parent_type != NodeType::ForLoop)
            {
                self.report_error(attr.front(), "unroll attribute must be declared after a for loop statement");
                return;
            }

            // The original's condition asks for `IfStmt` and `ElseIfStmt` at once, so it always holds.
            if attr_str == "static_branch" {
                self.report_error(attr.front(), "static_branch attribute must be declared after a condition");
                return;
            }
        }
    }

    /// `lower_attribute_sequences`: merge attribute scopes, as `lower_attribute_sequences_ast` does on the tree.
    pub(crate) fn lower_attribute_sequences(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        loop {
            parser.global_scope().foreach_match("[[..]][[..]]", |toks| {
                parser.insert_before(toks[4], ",");
                parser.erase((toks[4], toks[7]));
            });
            if !parser.apply_mutations()? {
                return Ok(());
            }
        }
    }

    /// `lower_attribute_sequences_ast`: merge attribute scopes. They are equivalent in the C++ standard.
    /// This allow to simplify parsing later on.
    /// `[[a]] [[b]]` > `[[a, b]]`
    pub(crate) fn lower_attribute_sequences_ast(&self, parser: &Parser<'_>) {
        for list in parser.root().descendants_of_type::<AttrList>() {
            if list.parent().type_() == NodeType::AttrList {
                let front = list.front().prev_n(2);
                parser.replace(front, ",");
                parser.erase((front.next_n(1), front.next_n(3)));
            }
        }
    }
}
