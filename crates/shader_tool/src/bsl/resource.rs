// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/bsl/resource.hh, resource.cc (v5.3.1).

//! What the attributes of a declaration (`[[uniform(0)]]`, `[[position]]`) make of it.

use crate::ast::{Attr, AttrList, Expr};

use super::diagnostic::{AstNodeException, Diag, NodeResult};

macro_rules! resource_enum {
    ($(#[$doc:meta])* $name:ident { $($(#[$attr:meta])* $variant:ident,)* }) => {
        $(#[$doc])*
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
        pub enum $name {
            $($(#[$attr])* $variant,)*
        }

        impl $name {
            /// `to_str(type)`: the name as it is written here.
            pub fn to_str(self) -> &'static str {
                match self {
                    $($name::$variant => stringify!($variant),)*
                }
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.to_str())
            }
        }
    };
}

resource_enum! {
    /// The kind of resource, or the property of one, an attribute declares.
    ResourceType {
        #[default]
        NONE,

        LEGACY_INFO,
        LEGACY_IFACE,
        COMPILATION_CONST,
        SPECIALIZATION_CONST,
        PUSH_CONST,
        SAMPLER,
        IMAGE,
        UNIFORM_BUF,
        STORAGE_BUF,
        ACCELERATION_STRUCTURE,
        RESOURCE_TABLE,
        SHARED,

        VERT_ATTR_IN,
        VERT_ATTR_OUT,
        FRAG_IN,
        FRAG_OUT,

        BASE_INSTANCE,
        CLIP_CONTROL,
        CLIP_DISTANCES,
        FRONT_FACING,
        GLOBAL_INVOCATION_ID,
        IN,
        INSTANCE_ID,
        INSTANCE_INDEX,
        LAYER,
        LOCAL_INVOCATION_ID,
        LOCAL_INVOCATION_INDEX,
        OUT,
        POINT_COORD,
        POINT_SIZE,
        POSITION,
        SUBPASS_IN,
        VERTEX_ID,
        VIEWPORT_INDEX,
        WORK_GROUP_ID,
        NUM_WORK_GROUP,
        FRAG_DEPTH,
        FRAG_COORD,
        BARY_COORD,
        STENCIL_REF,

        CONDITION,
        FREQUENCY,
        DUAL_SOURCE_INDEX,
        RASTER_ORDER_GROUP,
        CAPACITY,
    }
}

resource_enum! {
    /// Where a class with such attributes can be used.
    ResourceTableType {
        #[default]
        NONE,

        VERTEX_IN,
        VERTEX_OUT,
        FRAGMENT_OUT,
        FRAGMENT_IN,
        RESOURCE_TABLE,

        ENTRY_POINT,
    }
}

/// What `resource_type_from_attributes` finds. The nodes are invalid where there is none.
#[derive(Clone, Copy, Debug, Default)]
pub struct ParsedAttribute<'a> {
    pub res_type: ResourceType,
    pub srt_type: ResourceTableType,
    pub param1: Expr<'a>,
    pub param2: Expr<'a>,
    pub param3: Expr<'a>,
    pub attr: Attr<'a>,
    pub condition: Expr<'a>,
    pub frequency: Expr<'a>,
    pub capacity: Expr<'a>,
    pub dual_source_index: Expr<'a>,
    pub raster_order_group: Expr<'a>,
}

/// `AttributeDescriptor` of an attribute: `(srt_type, res_type, args)`. None for an unknown one.
///
/// `args` is the number of arguments to expect.
/// Positive values mean exactly 'args' attributes are expected.
/// Negative values means between 1 and 'abs(args)' attributes are expected.
#[rustfmt::skip]
fn attribute_descriptor(attr: &str) -> Option<(ResourceTableType, ResourceType, i32)> {
    Some(match attr {
        // Noop, to remove.
        "host_shared" => (ResourceTableType::NONE, ResourceType::NONE, 0),
        // Vertex inputs.
        "attribute" => (ResourceTableType::VERTEX_IN, ResourceType::VERT_ATTR_IN, 1),
        // Vertex outputs.
        "flat" => (ResourceTableType::VERTEX_OUT, ResourceType::VERT_ATTR_OUT, 0),
        "no_perspective" => (ResourceTableType::VERTEX_OUT, ResourceType::VERT_ATTR_OUT, 0),
        "smooth" => (ResourceTableType::VERTEX_OUT, ResourceType::VERT_ATTR_OUT, 0),
        // Fragment outputs.
        "frag_color" => (ResourceTableType::FRAGMENT_OUT, ResourceType::FRAG_OUT, 1),
        // Fragment inputs.
        "subpass_input" => (ResourceTableType::FRAGMENT_IN, ResourceType::FRAG_IN, 2),
        // Entry point type.
        "vertex" => (ResourceTableType::NONE, ResourceType::NONE, 0),
        "fragment" => (ResourceTableType::NONE, ResourceType::NONE, 0),
        "compute" => (ResourceTableType::NONE, ResourceType::NONE, 0),
        // Entry point attrib.
        "early_fragment_tests" => (ResourceTableType::NONE, ResourceType::NONE, 0),
        "texture_atomic" => (ResourceTableType::NONE, ResourceType::NONE, 0),
        "metal_max_total_threads_per_threadgroup" => (ResourceTableType::NONE, ResourceType::NONE, 1),
        "local_size" => (ResourceTableType::NONE, ResourceType::NONE, -3),
        // Resource table.
        "compilation_constant" => (ResourceTableType::RESOURCE_TABLE, ResourceType::COMPILATION_CONST, 0),
        "legacy_info" => (ResourceTableType::RESOURCE_TABLE, ResourceType::LEGACY_INFO, 0),
        "legacy_iface" => (ResourceTableType::RESOURCE_TABLE, ResourceType::LEGACY_IFACE, 0),
        "push_constant" => (ResourceTableType::RESOURCE_TABLE, ResourceType::PUSH_CONST, 0),
        "resource_table" => (ResourceTableType::RESOURCE_TABLE, ResourceType::RESOURCE_TABLE, 0),
        "shared" => (ResourceTableType::RESOURCE_TABLE, ResourceType::SHARED, 0),
        "sampler" => (ResourceTableType::RESOURCE_TABLE, ResourceType::SAMPLER, 1),
        "specialization_constant" => (ResourceTableType::RESOURCE_TABLE, ResourceType::SPECIALIZATION_CONST, 1),
        "uniform" => (ResourceTableType::RESOURCE_TABLE, ResourceType::UNIFORM_BUF, 1),
        "storage" => (ResourceTableType::RESOURCE_TABLE, ResourceType::STORAGE_BUF, 2),
        "image" => (ResourceTableType::RESOURCE_TABLE, ResourceType::IMAGE, 3),
        "acceleration_structure" => (ResourceTableType::RESOURCE_TABLE, ResourceType::ACCELERATION_STRUCTURE, 1),
        // Entry point argument.
        "base_instance" => (ResourceTableType::ENTRY_POINT, ResourceType::BASE_INSTANCE, 0),
        "clip_control" => (ResourceTableType::ENTRY_POINT, ResourceType::CLIP_CONTROL, 0),
        "clip_distance" => (ResourceTableType::ENTRY_POINT, ResourceType::CLIP_DISTANCES, 0),
        "front_facing" => (ResourceTableType::ENTRY_POINT, ResourceType::FRONT_FACING, 0),
        "bary_coord" => (ResourceTableType::ENTRY_POINT, ResourceType::BARY_COORD, 0),
        "global_invocation_id" => (ResourceTableType::ENTRY_POINT, ResourceType::GLOBAL_INVOCATION_ID, 0),
        "in" => (ResourceTableType::ENTRY_POINT, ResourceType::IN, 0),
        "instance_id" => (ResourceTableType::ENTRY_POINT, ResourceType::INSTANCE_ID, 0),
        "instance_index" => (ResourceTableType::ENTRY_POINT, ResourceType::INSTANCE_INDEX, 0),
        "layer" => (ResourceTableType::ENTRY_POINT, ResourceType::LAYER, 0),
        "local_invocation_id" => (ResourceTableType::ENTRY_POINT, ResourceType::LOCAL_INVOCATION_ID, 0),
        "local_invocation_index" => (ResourceTableType::ENTRY_POINT, ResourceType::LOCAL_INVOCATION_INDEX, 0),
        "out" => (ResourceTableType::ENTRY_POINT, ResourceType::OUT, 0),
        "point_coord" => (ResourceTableType::ENTRY_POINT, ResourceType::POINT_COORD, 0),
        "point_size" => (ResourceTableType::ENTRY_POINT, ResourceType::POINT_SIZE, 0),
        "position" => (ResourceTableType::ENTRY_POINT, ResourceType::POSITION, 0),
        "subpass_in" => (ResourceTableType::ENTRY_POINT, ResourceType::SUBPASS_IN, 0),
        "vertex_id" => (ResourceTableType::ENTRY_POINT, ResourceType::VERTEX_ID, 0),
        "viewport_index" => (ResourceTableType::ENTRY_POINT, ResourceType::VIEWPORT_INDEX, 0),
        "work_group_id" => (ResourceTableType::ENTRY_POINT, ResourceType::WORK_GROUP_ID, 0),
        "num_work_groups" => (ResourceTableType::ENTRY_POINT, ResourceType::NUM_WORK_GROUP, 0),
        "frag_depth" => (ResourceTableType::ENTRY_POINT, ResourceType::FRAG_DEPTH, 1),
        "frag_coord" => (ResourceTableType::ENTRY_POINT, ResourceType::FRAG_COORD, 0),
        "frag_stencil_ref" => (ResourceTableType::ENTRY_POINT, ResourceType::STENCIL_REF, 0),
        // Misc.
        "fallthrough" => (ResourceTableType::NONE, ResourceType::NONE, 0),
        "maybe_unused" => (ResourceTableType::NONE, ResourceType::NONE, 0),
        "nodiscard" => (ResourceTableType::NONE, ResourceType::NONE, 0),
        "node" => (ResourceTableType::NONE, ResourceType::NONE, 0),
        "static_branch" => (ResourceTableType::NONE, ResourceType::NONE, 0),
        "unroll" => (ResourceTableType::NONE, ResourceType::NONE, 0),
        "condition" => (ResourceTableType::NONE, ResourceType::CONDITION, 1),
        "frequency" => (ResourceTableType::NONE, ResourceType::FREQUENCY, 1),
        "index" => (ResourceTableType::NONE, ResourceType::DUAL_SOURCE_INDEX, 1),
        "raster_order_group" => (ResourceTableType::NONE, ResourceType::RASTER_ORDER_GROUP, 1),
        "capacity" => (ResourceTableType::NONE, ResourceType::CAPACITY, 1),
        _ => return None,
    })
}

/// Of several errors the last one is kept.
pub fn resource_type_from_attributes<'a>(list: AttrList<'a>) -> NodeResult<'a, ParsedAttribute<'a>> {
    let mut result: NodeResult<'a, ParsedAttribute<'a>> = ParsedAttribute::default().into();
    for attr in list.children_of_type::<Attr>() {
        let attr_str = attr.identifier().str();
        let Some((srt_type, res_type, expected_param_count)) = attribute_descriptor(attr_str) else {
            result.err = Some(AstNodeException::new(attr, Diag::UnknownAttribute, &[attr_str]));
            continue;
        };

        let params = attr.parameters();
        let param_count = params.child_count();
        if expected_param_count >= 0 {
            if param_count != expected_param_count {
                let expected = expected_param_count.to_string();
                result.err =
                    Some(AstNodeException::new(params, Diag::ExpectedNParametersForAttribute, &[&expected, attr_str]));
                continue;
            }
        } else {
            // Negative value denote a range of parameter count.
            let max_param_count = expected_param_count.abs();
            if param_count < 1 || param_count > max_param_count {
                let expected = max_param_count.to_string();
                result.err = Some(AstNodeException::new(
                    params,
                    Diag::ExpectedRangeParametersForAttribute,
                    &[&expected, attr_str],
                ));
                continue;
            }
        }

        let param1 = Expr::from(params.child_first());
        let value = &mut result.value;
        match res_type {
            ResourceType::CONDITION => value.condition = param1,
            ResourceType::CAPACITY => value.capacity = param1,
            ResourceType::FREQUENCY => value.frequency = param1,
            ResourceType::DUAL_SOURCE_INDEX => value.dual_source_index = param1,
            ResourceType::RASTER_ORDER_GROUP => value.raster_order_group = param1,
            ResourceType::NONE => {}
            _ if value.res_type == ResourceType::NONE => {
                value.res_type = res_type;
                value.srt_type = srt_type;
                value.attr = attr;
                value.param1 = param1;
                value.param2 = Expr::from(param1.next());
                value.param3 = Expr::from(value.param2.next());
            }
            _ => {
                let present = value.res_type.to_str();
                result.err = Some(AstNodeException::new(attr, Diag::ResourceTableDeclarationAlreadyOfType, &[present]));
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptors_and_names() {
        let image = Some((ResourceTableType::RESOURCE_TABLE, ResourceType::IMAGE, 3));
        assert_eq!(attribute_descriptor("image"), image);
        assert_eq!(attribute_descriptor("local_size").map(|(_, _, args)| args), Some(-3));
        assert_eq!(attribute_descriptor("nothing"), None);
        assert_eq!(ResourceType::NUM_WORK_GROUP.to_str(), "NUM_WORK_GROUP");
        assert_eq!(ResourceTableType::default().to_string(), "NONE");
    }
}
