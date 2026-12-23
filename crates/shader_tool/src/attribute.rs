// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/attribute.cc (v5.3.1).

//! Attributes.
//!
//! NOT PORTED: the steps of the legacy compiler (lower_noop_attributes, lint_attributes, lower_attribute_sequences).

use crate::ast::{Attr, AttrList, NodeType};
use crate::processor::{Parser, SourceProcessor};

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

impl SourceProcessor {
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
