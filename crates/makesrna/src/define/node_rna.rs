// SPDX-FileCopyrightText: 2005-2026 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the node_rna functions of these files of source/blender/nodes (v5.3.1) by
// tools/convert_node_rna.py; run it again rather than change this:
// composite/nodes/node_composite_relative_to_pixel.cc
// function/nodes/node_fn_align_euler_to_vector.cc
// function/nodes/node_fn_align_rotation_to_vector.cc
// function/nodes/node_fn_axes_to_rotation.cc
// function/nodes/node_fn_bit_math.cc
// function/nodes/node_fn_boolean_math.cc
// function/nodes/node_fn_combine_color.cc
// function/nodes/node_fn_compare.cc
// function/nodes/node_fn_hash_value.cc
// function/nodes/node_fn_integer_math.cc
// function/nodes/node_fn_rotate_rotation.cc
// function/nodes/node_fn_separate_color.cc
// function/nodes/node_fn_string_to_value.cc
// function/nodes/node_fn_value_to_string.cc
// geometry/nodes/node_geo_accumulate_field.cc
// geometry/nodes/node_geo_attribute_domain_size.cc
// geometry/nodes/node_geo_attribute_statistic.cc
// geometry/nodes/node_geo_blur_attribute.cc
// geometry/nodes/node_geo_bone_info.cc
// geometry/nodes/node_geo_boolean.cc
// geometry/nodes/node_geo_collection_info.cc
// geometry/nodes/node_geo_combine_list.cc
// geometry/nodes/node_geo_curve_primitive_arc.cc
// geometry/nodes/node_geo_curve_primitive_bezier_segment.cc
// geometry/nodes/node_geo_curve_primitive_circle.cc
// geometry/nodes/node_geo_curve_primitive_line.cc
// geometry/nodes/node_geo_curve_primitive_quadrilateral.cc
// geometry/nodes/node_geo_curve_resample.cc
// geometry/nodes/node_geo_curve_spline_type.cc
// geometry/nodes/node_geo_curve_to_points.cc
// geometry/nodes/node_geo_curve_trim.cc
// geometry/nodes/node_geo_delete_geometry.cc
// geometry/nodes/node_geo_distribute_points_in_grid.cc
// geometry/nodes/node_geo_duplicate_elements.cc
// geometry/nodes/node_geo_enable_output.cc
// geometry/nodes/node_geo_evaluate_at_index.cc
// geometry/nodes/node_geo_evaluate_on_domain.cc
// geometry/nodes/node_geo_extrude_mesh.cc
// geometry/nodes/node_geo_field_average.cc
// geometry/nodes/node_geo_field_min_and_max.cc
// geometry/nodes/node_geo_field_variance.cc
// geometry/nodes/node_geo_filter_list.cc
// geometry/nodes/node_geo_get_bundle_item.cc
// geometry/nodes/node_geo_get_named_grid.cc
// geometry/nodes/node_geo_gizmo_dial.cc
// geometry/nodes/node_geo_gizmo_linear.cc
// geometry/nodes/node_geo_grid_advect.cc
// geometry/nodes/node_geo_grid_clip.cc
// geometry/nodes/node_geo_grid_deactivate_voxels.cc
// geometry/nodes/node_geo_grid_dilate_erode.cc
// geometry/nodes/node_geo_grid_info.cc
// geometry/nodes/node_geo_grid_mean.cc
// geometry/nodes/node_geo_grid_median.cc
// geometry/nodes/node_geo_grid_prune.cc
// geometry/nodes/node_geo_grid_to_points.cc
// geometry/nodes/node_geo_grid_topology_boolean.cc
// geometry/nodes/node_geo_grid_voxelize.cc
// geometry/nodes/node_geo_index_switch.cc
// geometry/nodes/node_geo_input_named_attribute.cc
// geometry/nodes/node_geo_list_get_item.cc
// geometry/nodes/node_geo_list_length.cc
// geometry/nodes/node_geo_menu_switch.cc
// geometry/nodes/node_geo_mesh_primitive_circle.cc
// geometry/nodes/node_geo_mesh_primitive_cone.cc
// geometry/nodes/node_geo_mesh_primitive_cylinder.cc
// geometry/nodes/node_geo_mesh_primitive_line.cc
// geometry/nodes/node_geo_mesh_to_curve.cc
// geometry/nodes/node_geo_mesh_to_points.cc
// geometry/nodes/node_geo_object_info.cc
// geometry/nodes/node_geo_proximity.cc
// geometry/nodes/node_geo_raycast.cc
// geometry/nodes/node_geo_realize_instances.cc
// geometry/nodes/node_geo_sample_grid.cc
// geometry/nodes/node_geo_sample_grid_index.cc
// geometry/nodes/node_geo_sample_nearest.cc
// geometry/nodes/node_geo_sample_nearest_surface.cc
// geometry/nodes/node_geo_sample_uv_surface.cc
// geometry/nodes/node_geo_scale_elements.cc
// geometry/nodes/node_geo_sdf_grid_boolean.cc
// geometry/nodes/node_geo_separate_geometry.cc
// geometry/nodes/node_geo_set_curve_handles.cc
// geometry/nodes/node_geo_set_grid_background.cc
// geometry/nodes/node_geo_set_grid_transform.cc
// geometry/nodes/node_geo_set_mesh_normal.cc
// geometry/nodes/node_geo_set_shade_smooth.cc
// geometry/nodes/node_geo_sort_list.cc
// geometry/nodes/node_geo_split_to_instances.cc
// geometry/nodes/node_geo_store_bundle_item.cc
// geometry/nodes/node_geo_store_named_attribute.cc
// geometry/nodes/node_geo_store_named_grid.cc
// geometry/nodes/node_geo_switch.cc
// geometry/nodes/node_geo_tool_active_element.cc
// geometry/nodes/node_geo_tool_set_selection.cc
// geometry/nodes/node_geo_warning.cc

//! The properties node types define for themselves when they are registered.

#[allow(clippy::wildcard_imports)]
use super::node_define::*;

fn CompositorNodeRelativeToPixel(brna: &mut BlenderRna, srna: StructId) {
    static data_type_items: &[EnumPropertyItem] = &[
        item(CMP_NODE_RELATIVE_TO_PIXEL_DATA_TYPE_FLOAT, "FLOAT", ICON_NONE, "Float", "Float value"),
        item(CMP_NODE_RELATIVE_TO_PIXEL_DATA_TYPE_VECTOR, "VECTOR", ICON_NONE, "Vector", "Vector value"),
    ];
    def_node_enum(brna, srna, "data_type", "Data Type", "The type of data", data_type_items, NodeMember::Inline("custom1"), Some(CMP_NODE_RELATIVE_TO_PIXEL_DATA_TYPE_FLOAT), None, true);
    static reference_dimension_items: &[EnumPropertyItem] = &[
        item(CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_PER_DIMENSION, "PER_DIMENSION", ICON_NONE, "Per Dimension", "The value is relative to each of the dimensions of the image independently"),
        item(CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_X, "X", ICON_NONE, "X", "The value is relative to the X dimension of the image"),
        item(CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_Y, "Y", ICON_NONE, "Y", "The value is relative to the Y dimension of the image"),
        item(CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_GREATER, "Greater", ICON_NONE, "Greater", "The value is relative to the greater dimension of the image"),
        item(CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_SMALLER, "Smaller", ICON_NONE, "Smaller", "The value is relative to the smaller dimension of the image"),
        item(CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_DIAGONAL, "Diagonal", ICON_NONE, "Diagonal", "The value is relative to the diagonal of the image"),
    ];
    def_node_enum(brna, srna, "reference_dimension", "Reference Dimension", "Defines the dimension of the image that the relative value is in reference to", reference_dimension_items, NodeMember::Inline("custom2"), Some(CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_X), None, true);
}

fn FunctionNodeAlignEulerToVector(brna: &mut BlenderRna, srna: StructId) {
    static axis_items: &[EnumPropertyItem] = &[
        item(FN_NODE_ALIGN_EULER_TO_VECTOR_AXIS_X, "X", ICON_NONE, "X", "Align the X axis with the vector"),
        item(FN_NODE_ALIGN_EULER_TO_VECTOR_AXIS_Y, "Y", ICON_NONE, "Y", "Align the Y axis with the vector"),
        item(FN_NODE_ALIGN_EULER_TO_VECTOR_AXIS_Z, "Z", ICON_NONE, "Z", "Align the Z axis with the vector"),
    ];
    def_node_enum(brna, srna, "axis", "Axis", "Axis to align to the vector", axis_items, NodeMember::Inline("custom1"), None, None, true);
    static pivot_axis_items: &[EnumPropertyItem] = &[
        item(FN_NODE_ALIGN_EULER_TO_VECTOR_PIVOT_AXIS_AUTO, "AUTO", ICON_NONE, "Auto", "Automatically detect the best rotation axis to rotate towards the vector"),
        item(FN_NODE_ALIGN_EULER_TO_VECTOR_PIVOT_AXIS_X, "X", ICON_NONE, "X", "Rotate around the local X axis"),
        item(FN_NODE_ALIGN_EULER_TO_VECTOR_PIVOT_AXIS_Y, "Y", ICON_NONE, "Y", "Rotate around the local Y axis"),
        item(FN_NODE_ALIGN_EULER_TO_VECTOR_PIVOT_AXIS_Z, "Z", ICON_NONE, "Z", "Rotate around the local Z axis"),
    ];
    def_node_enum(brna, srna, "pivot_axis", "Pivot Axis", "Axis to rotate around", pivot_axis_items, NodeMember::Inline("custom2"), None, None, true);
}

fn FunctionNodeAlignRotationToVector(brna: &mut BlenderRna, srna: StructId) {
    static axis_items: &[EnumPropertyItem] = &[
        item(math::Axis::X, "X", ICON_NONE, "X", "Align the X axis with the vector"),
        item(math::Axis::Y, "Y", ICON_NONE, "Y", "Align the Y axis with the vector"),
        item(math::Axis::Z, "Z", ICON_NONE, "Z", "Align the Z axis with the vector"),
    ];
    def_node_enum(brna, srna, "axis", "Axis", "Axis to align to the vector", axis_items, NodeMember::Inline("custom1"), Some(math::Axis::Z), None, false);
    static pivot_axis_items: &[EnumPropertyItem] = &[
        item(FN_NODE_ALIGN_EULER_TO_VECTOR_PIVOT_AXIS_AUTO, "AUTO", ICON_NONE, "Auto", "Automatically detect the best rotation axis to rotate towards the vector"),
        item(FN_NODE_ALIGN_EULER_TO_VECTOR_PIVOT_AXIS_X, "X", ICON_NONE, "X", "Rotate around the local X axis"),
        item(FN_NODE_ALIGN_EULER_TO_VECTOR_PIVOT_AXIS_Y, "Y", ICON_NONE, "Y", "Rotate around the local Y axis"),
        item(FN_NODE_ALIGN_EULER_TO_VECTOR_PIVOT_AXIS_Z, "Z", ICON_NONE, "Z", "Rotate around the local Z axis"),
    ];
    def_node_enum(brna, srna, "pivot_axis", "Pivot Axis", "Axis to rotate around", pivot_axis_items, NodeMember::Inline("custom2"), None, None, false);
}

fn FunctionNodeAxesToRotation(brna: &mut BlenderRna, srna: StructId) {
    static axis_items: &[EnumPropertyItem] = &[
        item(math::Axis::X, "X", ICON_NONE, "X", ""),
        item(math::Axis::Y, "Y", ICON_NONE, "Y", ""),
        item(math::Axis::Z, "Z", ICON_NONE, "Z", ""),
    ];
    def_node_enum(brna, srna, "primary_axis", "Primary Axis", "Axis that is aligned exactly to the provided primary direction", axis_items, NodeMember::Inline("custom1"), Some(math::Axis::Z), None, false);
    def_node_enum(brna, srna, "secondary_axis", "Secondary Axis", "Axis that is aligned as well as possible given the alignment of the primary axis", axis_items, NodeMember::Inline("custom2"), None, None, false);
}

fn FunctionNodeBitMath(brna: &mut BlenderRna, srna: StructId) {
    static bit_math_operation_items: &[EnumPropertyItem] = &[
        item(nodes::node_fn_bit_math_cc::BitMathOperation::And, "AND", 0, "And", "Returns a value where the bits of A and B are both set"),
        item(nodes::node_fn_bit_math_cc::BitMathOperation::Or, "OR", 0, "Or", "Returns a value where the bits of either A or B are set"),
        item(nodes::node_fn_bit_math_cc::BitMathOperation::Xor, "XOR", 0, "Exclusive Or", "Returns a value where only one bit from A and B is set"),
        item(nodes::node_fn_bit_math_cc::BitMathOperation::Not, "NOT", 0, "Not", "Returns the opposite bit value of A, in decimal it is equivalent of A = -A - 1"),
        item(nodes::node_fn_bit_math_cc::BitMathOperation::Shift, "SHIFT", 0, "Shift", "Shifts the bit values of A by the specified Shift amount. Positive values shift left, negative values shift right."),
        item(nodes::node_fn_bit_math_cc::BitMathOperation::Rotate, "ROTATE", 0, "Rotate", "Rotates the bit values of A by the specified Shift amount. Positive values rotate left, negative values rotate right."),
    ];
    let prop = def_node_enum(brna, srna, "operation", "Operation", "", bit_math_operation_items, NodeMember::Inline("custom1"), Some(nodes::node_fn_bit_math_cc::BitMathOperation::And), None, false);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
}

fn FunctionNodeBooleanMath(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "operation", "Operation", "", rna_enum_node_boolean_math_items, NodeMember::Inline("custom1"), None, None, false);
}

fn FunctionNodeCombineColor(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "mode", "Mode", "Mode of color processing", rna_enum_node_combsep_color_items, NodeMember::Storage("NodeCombSepColor", "mode"), None, None, false);
}

fn FunctionNodeCompare(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "operation", "Operation", "", rna_enum_node_compare_operation_items, NodeMember::Storage("NodeFunctionCompare", "operation"), Some(NODE_COMPARE_GREATER_THAN), Some("FunctionNodeCompare.operation.items"), false);
    let prop = def_node_enum(brna, srna, "data_type", "Input Type", "", rna_enum_node_socket_data_type_items, NodeMember::Storage("NodeFunctionCompare", "data_type"), None, Some("FunctionNodeCompare.data_type.items"), false);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("data_type_update"));
    static mode_items: &[EnumPropertyItem] = &[
        item(NODE_COMPARE_MODE_ELEMENT, "ELEMENT", 0, "Element-Wise", "Compare each element of the input vectors"),
        item(NODE_COMPARE_MODE_LENGTH, "LENGTH", 0, "Length", "Compare the length of the input vectors"),
        item(NODE_COMPARE_MODE_AVERAGE, "AVERAGE", 0, "Average", "Compare the average of the input vectors elements"),
        item(NODE_COMPARE_MODE_DOT_PRODUCT, "DOT_PRODUCT", 0, "Dot Product", "Compare the dot products of the input vectors"),
        item(NODE_COMPARE_MODE_DIRECTION, "DIRECTION", 0, "Direction", "Compare the direction of the input vectors"),
    ];
    def_node_enum(brna, srna, "mode", "Mode", "", mode_items, NodeMember::Storage("NodeFunctionCompare", "mode"), Some(NODE_COMPARE_MODE_ELEMENT), None, false);
}

fn FunctionNodeHashValue(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "", rna_enum_node_socket_data_type_items, NodeMember::Inline("custom1"), Some(SOCK_INT), Some("FunctionNodeHashValue.data_type.items"), false);
}

fn FunctionNodeIntegerMath(brna: &mut BlenderRna, srna: StructId) {
    let prop = def_node_enum(brna, srna, "operation", "Operation", "", rna_enum_node_integer_math_items, NodeMember::Inline("custom1"), Some(NODE_INTEGER_MATH_ADD), None, false);
    brna.def_property_translation_context(prop, Some("NodeTree"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
}

fn FunctionNodeRotateRotation(brna: &mut BlenderRna, srna: StructId) {
    static space_items: &[EnumPropertyItem] = &[
        item(nodes::node_fn_rotate_rotation_cc::RotationSpace::Global, "GLOBAL", ICON_NONE, "Global", "Rotate the input rotation in global space"),
        item(nodes::node_fn_rotate_rotation_cc::RotationSpace::Local, "LOCAL", ICON_NONE, "Local", "Rotate the input rotation in its local space"),
    ];
    def_node_enum(brna, srna, "rotation_space", "Space", "Base orientation for the rotation", space_items, NodeMember::Inline("custom1"), None, None, false);
}

fn FunctionNodeSeparateColor(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "mode", "Mode", "Mode of color processing", rna_enum_node_combsep_color_items, NodeMember::Storage("NodeCombSepColor", "mode"), None, None, false);
}

fn FunctionNodeStringToValue(brna: &mut BlenderRna, srna: StructId) {
    static data_types: &[EnumPropertyItem] = &[
        item(SOCK_FLOAT, "FLOAT", ICON_NODE_SOCKET_FLOAT, "Float", "Floating-point value"),
        item(SOCK_INT, "INT", ICON_NODE_SOCKET_INT, "Integer", "32-bit integer"),
    ];
    def_node_enum(brna, srna, "data_type", "Data Type", "", data_types, NodeMember::Inline("custom1"), Some(SOCK_FLOAT), None, false);
}

fn FunctionNodeValueToString(brna: &mut BlenderRna, srna: StructId) {
    static data_types: &[EnumPropertyItem] = &[
        item(SOCK_FLOAT, "FLOAT", ICON_NODE_SOCKET_FLOAT, "Float", "Floating-point value"),
        item(SOCK_INT, "INT", ICON_NODE_SOCKET_INT, "Integer", "32-bit integer"),
    ];
    def_node_enum(brna, srna, "data_type", "Data Type", "", data_types, NodeMember::Inline("custom1"), Some(SOCK_FLOAT), None, false);
}

fn GeometryNodeAccumulateField(brna: &mut BlenderRna, srna: StructId) {
    static items: &[EnumPropertyItem] = &[
        item(CD_PROP_FLOAT, "FLOAT", ICON_NODE_SOCKET_FLOAT, "Float", "Add floating point values"),
        item(CD_PROP_INT32, "INT", ICON_NODE_SOCKET_INT, "Integer", "Add integer values"),
        item(CD_PROP_FLOAT3, "FLOAT_VECTOR", ICON_NODE_SOCKET_VECTOR, "Vector", "Add 3D vector values"),
        item(CD_PROP_FLOAT4X4, "TRANSFORM", ICON_NODE_SOCKET_MATRIX, "Transform", "Multiply transformation matrices"),
    ];
    def_node_enum(brna, srna, "data_type", "Data Type", "Type of data that is accumulated", items, NodeMember::Storage("NodeAccumulateField", "data_type"), Some(CD_PROP_FLOAT), None, false);
    def_node_enum(brna, srna, "domain", "Domain", "", rna_enum_attribute_domain_items, NodeMember::Storage("NodeAccumulateField", "domain"), Some(bke::AttrDomain::Point), None, true);
}

fn GeometryNodeAttributeDomainSize(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "component", "Component", "", rna_enum_geometry_component_type_items, NodeMember::Inline("custom1"), Some(bke::GeometryComponent::Type::Mesh), Some("GeometryNodeAttributeDomainSize.component.items"), false);
}

fn GeometryNodeAttributeStatistic(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "The data type the attribute is converted to before calculating the results", rna_enum_attribute_type_items, NodeMember::Inline("custom1"), Some(CD_PROP_FLOAT), Some("GeometryNodeAttributeStatistic.data_type.items"), false);
    def_node_enum(brna, srna, "domain", "Domain", "Which domain to read the data from", rna_enum_attribute_domain_items, NodeMember::Inline("custom2"), Some(bke::AttrDomain::Point), None, true);
}

fn GeometryNodeBlurAttribute(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "", rna_enum_attribute_type_items, NodeMember::Inline("custom1"), Some(CD_PROP_FLOAT), Some("GeometryNodeBlurAttribute.data_type.items"), false);
}

fn GeometryNodeBoneInfo(brna: &mut BlenderRna, srna: StructId) {
    static rna_node_geometry_object_info_transform_space_items: &[EnumPropertyItem] = &[
        item(GEO_NODE_TRANSFORM_SPACE_ORIGINAL, "ORIGINAL", 0, "Original", "Output the bone pose relative to the armature object transform"),
        item(GEO_NODE_TRANSFORM_SPACE_RELATIVE, "RELATIVE", 0, "Relative", "Bring the bone pose into the modified object"),
    ];
    let prop = def_node_enum(brna, srna, "transform_space", "Transform Space", "The transformation of the vector and geometry outputs", rna_node_geometry_object_info_transform_space_items, NodeMember::Inline("custom1"), Some(GEO_NODE_TRANSFORM_SPACE_ORIGINAL), None, false);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update_relations"));
}

fn GeometryNodeMeshBoolean(brna: &mut BlenderRna, srna: StructId) {
    static rna_node_geometry_boolean_method_items: &[EnumPropertyItem] = &[
        item(geometry::boolean::Operation::Intersect, "INTERSECT", 0, "Intersect", "Keep the part of the mesh that is common between all operands"),
        item(geometry::boolean::Operation::Union, "UNION", 0, "Union", "Combine meshes in an additive way"),
        item(geometry::boolean::Operation::Difference, "DIFFERENCE", 0, "Difference", "Combine meshes in a subtractive way"),
    ];
    def_node_enum(brna, srna, "operation", "Operation", "", rna_node_geometry_boolean_method_items, NodeMember::Inline("custom1"), Some(geometry::boolean::Operation::Difference), None, false);
    static rna_geometry_boolean_solver_items: &[EnumPropertyItem] = &[
        item(geometry::boolean::Solver::MeshArr, "EXACT", 0, "Exact", "Slower solver with the best results for coplanar faces"),
        item(geometry::boolean::Solver::Float, "FLOAT", 0, "Float", "Simple solver with good performance, without support for overlapping geometry"),
        item(geometry::boolean::Solver::Manifold, "MANIFOLD", 0, "Manifold", "Fastest solver that works only on manifold meshes but gives better results"),
    ];
    def_node_enum(brna, srna, "solver", "Solver", "", rna_geometry_boolean_solver_items, NodeMember::Inline("custom2"), Some(geometry::boolean::Solver::Float), None, false);
}

fn GeometryNodeCollectionInfo(brna: &mut BlenderRna, srna: StructId) {
    static rna_node_geometry_collection_info_transform_space_items: &[EnumPropertyItem] = &[
        item(GEO_NODE_TRANSFORM_SPACE_ORIGINAL, "ORIGINAL", 0, "Original", "Output the geometry relative to the collection offset"),
        item(GEO_NODE_TRANSFORM_SPACE_RELATIVE, "RELATIVE", 0, "Relative", "Bring the input collection geometry into the modified object, maintaining the relative position between the objects in the scene"),
    ];
    let prop = def_node_enum(brna, srna, "transform_space", "Transform Space", "The transformation of the instances output. Does not affect the internal geometry", rna_node_geometry_collection_info_transform_space_items, NodeMember::Storage("NodeGeometryCollectionInfo", "transform_space"), Some(GEO_NODE_TRANSFORM_SPACE_ORIGINAL), None, false);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update_relations"));
}

fn GeometryNodeCombineList(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "", rna_enum_node_socket_data_type_items, NodeMember::Storage("NodeCombineList", "data_type"), Some(SOCK_FLOAT), Some("GeometryNodeCombineList.data_type.items"), false);
}

fn GeometryNodeCurveArc(brna: &mut BlenderRna, srna: StructId) {
    static mode_items: &[EnumPropertyItem] = &[
        item(GEO_NODE_CURVE_PRIMITIVE_ARC_TYPE_POINTS, "POINTS", ICON_NONE, "Points", "Define arc by 3 points on circle. Arc is calculated between start and end points"),
        item(GEO_NODE_CURVE_PRIMITIVE_ARC_TYPE_RADIUS, "RADIUS", ICON_NONE, "Radius", "Define radius with a float"),
    ];
    def_node_enum(brna, srna, "mode", "Mode", "Method used to determine radius and placement", mode_items, NodeMember::Storage("NodeGeometryCurvePrimitiveArc", "mode"), Some(GEO_NODE_CURVE_PRIMITIVE_ARC_TYPE_RADIUS), None, false);
}

fn GeometryNodeCurvePrimitiveBezierSegment(brna: &mut BlenderRna, srna: StructId) {
    static mode_items: &[EnumPropertyItem] = &[
        item(GEO_NODE_CURVE_PRIMITIVE_BEZIER_SEGMENT_POSITION, "POSITION", ICON_NONE, "Position", "The start and end handles are fixed positions"),
        item(GEO_NODE_CURVE_PRIMITIVE_BEZIER_SEGMENT_OFFSET, "OFFSET", ICON_NONE, "Offset", "The start and end handles are offsets from the spline's control points"),
    ];
    def_node_enum(brna, srna, "mode", "Mode", "Method used to determine control handles", mode_items, NodeMember::Storage("NodeGeometryCurvePrimitiveBezierSegment", "mode"), Some(GEO_NODE_CURVE_PRIMITIVE_BEZIER_SEGMENT_POSITION), None, false);
}

fn GeometryNodeCurvePrimitiveCircle(brna: &mut BlenderRna, srna: StructId) {
    static mode_items: &[EnumPropertyItem] = &[
        item(GEO_NODE_CURVE_PRIMITIVE_CIRCLE_TYPE_POINTS, "POINTS", ICON_NONE, "Points", "Define the radius and location with three points"),
        item(GEO_NODE_CURVE_PRIMITIVE_CIRCLE_TYPE_RADIUS, "RADIUS", ICON_NONE, "Radius", "Define the radius with a float"),
    ];
    def_node_enum(brna, srna, "mode", "Mode", "Method used to determine radius and placement", mode_items, NodeMember::Storage("NodeGeometryCurvePrimitiveCircle", "mode"), Some(GEO_NODE_CURVE_PRIMITIVE_CIRCLE_TYPE_RADIUS), None, false);
}

fn GeometryNodeCurvePrimitiveLine(brna: &mut BlenderRna, srna: StructId) {
    static mode_items: &[EnumPropertyItem] = &[
        item(GEO_NODE_CURVE_PRIMITIVE_LINE_MODE_POINTS, "POINTS", ICON_NONE, "Points", "Define the start and end points of the line"),
        item(GEO_NODE_CURVE_PRIMITIVE_LINE_MODE_DIRECTION, "DIRECTION", ICON_NONE, "Direction", "Define a line with a start point, direction and length"),
    ];
    def_node_enum(brna, srna, "mode", "Mode", "Method used to determine radius and placement", mode_items, NodeMember::Storage("NodeGeometryCurvePrimitiveLine", "mode"), Some(GEO_NODE_CURVE_PRIMITIVE_LINE_MODE_POINTS), None, false);
}

fn GeometryNodeCurvePrimitiveQuadrilateral(brna: &mut BlenderRna, srna: StructId) {
    static mode_items: &[EnumPropertyItem] = &[
        item(GEO_NODE_CURVE_PRIMITIVE_QUAD_MODE_RECTANGLE, "RECTANGLE", 0, "Rectangle", "Create a rectangle"),
        item(GEO_NODE_CURVE_PRIMITIVE_QUAD_MODE_PARALLELOGRAM, "PARALLELOGRAM", 0, "Parallelogram", "Create a parallelogram"),
        item(GEO_NODE_CURVE_PRIMITIVE_QUAD_MODE_TRAPEZOID, "TRAPEZOID", 0, "Trapezoid", "Create a trapezoid"),
        item(GEO_NODE_CURVE_PRIMITIVE_QUAD_MODE_KITE, "KITE", 0, "Kite", "Create a Kite / Dart"),
        item(GEO_NODE_CURVE_PRIMITIVE_QUAD_MODE_POINTS, "POINTS", 0, "Points", "Create a quadrilateral from four points"),
    ];
    def_node_enum(brna, srna, "mode", "Mode", "", mode_items, NodeMember::Storage("NodeGeometryCurvePrimitiveQuad", "mode"), Some(GEO_NODE_CURVE_PRIMITIVE_QUAD_MODE_RECTANGLE), None, false);
}

fn GeometryNodeResampleCurve(brna: &mut BlenderRna, srna: StructId) {
    def_node_boolean(brna, srna, "keep_last_segment", "Keep Last Segment", "Do not collapse curves to single points if they are shorter than the given length. The collapsing behavior exists for compatibility reasons.", NodeMember::Storage("NodeGeometryCurveResample", "keep_last_segment"), 1, true, false);
}

fn GeometryNodeCurveSplineType(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "spline_type", "Type", "The curve type to change the selected curves to", rna_enum_curves_type_items, NodeMember::Storage("NodeGeometryCurveSplineType", "spline_type"), Some(CURVE_TYPE_POLY), None, true);
}

fn GeometryNodeCurveToPoints(brna: &mut BlenderRna, srna: StructId) {
    static mode_items: &[EnumPropertyItem] = &[
        item(GEO_NODE_CURVE_RESAMPLE_EVALUATED, "EVALUATED", 0, "Evaluated", "Create points from the curve's evaluated points, based on the resolution attribute for NURBS and Bézier splines"),
        item(GEO_NODE_CURVE_RESAMPLE_COUNT, "COUNT", 0, "Count", "Sample each spline by evenly distributing the specified number of points"),
        item(GEO_NODE_CURVE_RESAMPLE_LENGTH, "LENGTH", 0, "Length", "Sample each spline by splitting it into segments with the specified length"),
    ];
    def_node_enum(brna, srna, "mode", "Mode", "How to generate points from the input curve", mode_items, NodeMember::Storage("NodeGeometryCurveToPoints", "mode"), Some(GEO_NODE_CURVE_RESAMPLE_COUNT), None, false);
}

fn GeometryNodeTrimCurve(brna: &mut BlenderRna, srna: StructId) {
    static mode_items: &[EnumPropertyItem] = &[
        item(GEO_NODE_CURVE_SAMPLE_FACTOR, "FACTOR", 0, "Factor", "Find the endpoint positions using a factor of each spline's length"),
        item(GEO_NODE_CURVE_RESAMPLE_LENGTH, "LENGTH", 0, "Length", "Find the endpoint positions using a length from the start of each spline"),
    ];
    def_node_enum(brna, srna, "mode", "Mode", "How to find endpoint positions for the trimmed spline", mode_items, NodeMember::Storage("NodeGeometryCurveTrim", "mode"), None, None, false);
}

fn GeometryNodeDeleteGeometry(brna: &mut BlenderRna, srna: StructId) {
    static mode_items: &[EnumPropertyItem] = &[
        item(GEO_NODE_DELETE_GEOMETRY_MODE_ALL, "ALL", 0, "All", ""),
        item(GEO_NODE_DELETE_GEOMETRY_MODE_EDGE_FACE, "EDGE_FACE", 0, "Only Edges & Faces", ""),
        item(GEO_NODE_DELETE_GEOMETRY_MODE_ONLY_FACE, "ONLY_FACE", 0, "Only Faces", ""),
    ];
    def_node_enum(brna, srna, "mode", "Mode", "Which parts of the mesh component to delete", mode_items, NodeMember::Storage("NodeGeometryDeleteGeometry", "mode"), Some(GEO_NODE_DELETE_GEOMETRY_MODE_ALL), None, false);
    def_node_enum(brna, srna, "domain", "Domain", "Which domain to delete in", rna_enum_attribute_domain_without_corner_items, NodeMember::Storage("NodeGeometryDeleteGeometry", "domain"), Some(bke::AttrDomain::Point), None, false);
}

fn GeometryNodeDistributePointsInGrid(brna: &mut BlenderRna, srna: StructId) {
    static mode_items: &[EnumPropertyItem] = &[
        item(nodes::node_geo_distribute_points_in_grid_cc::DistributeMode::Random, "DENSITY_RANDOM", 0, "Random", "Distribute points randomly inside of the volume"),
        item(nodes::node_geo_distribute_points_in_grid_cc::DistributeMode::Grid, "DENSITY_GRID", 0, "Grid", "Distribute the points in a grid pattern inside of the volume"),
    ];
    def_node_enum(brna, srna, "mode", "Distribution Method", "Method to use for scattering points", mode_items, NodeMember::Inline("custom1"), Some(nodes::node_geo_distribute_points_in_grid_cc::DistributeMode::Random), None, false);
}

fn GeometryNodeDuplicateElements(brna: &mut BlenderRna, srna: StructId) {
    static domain_items: &[EnumPropertyItem] = &[
        item(bke::AttrDomain::Point, "POINT", 0, "Point", ""),
        item(bke::AttrDomain::Edge, "EDGE", 0, "Edge", ""),
        item(bke::AttrDomain::Face, "FACE", 0, "Face", ""),
        item(bke::AttrDomain::Curve, "SPLINE", 0, "Spline", ""),
        item(bke::AttrDomain::Layer, "LAYER", 0, "Layer", ""),
        item(bke::AttrDomain::Instance, "INSTANCE", 0, "Instance", ""),
    ];
    def_node_enum(brna, srna, "domain", "Domain", "Which domain to duplicate", domain_items, NodeMember::Storage("NodeGeometryDuplicateElements", "domain"), Some(bke::AttrDomain::Point), None, true);
}

fn NodeEnableOutput(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "", rna_enum_node_socket_data_type_items, NodeMember::Inline("custom1"), Some(SOCK_FLOAT), Some("NodeEnableOutput.data_type.items"), false);
}

fn GeometryNodeFieldAtIndex(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "domain", "Domain", "Domain the field is evaluated in", rna_enum_attribute_domain_items, NodeMember::Inline("custom1"), Some(bke::AttrDomain::Point), None, false);
    def_node_enum(brna, srna, "data_type", "Data Type", "", rna_enum_attribute_type_items, NodeMember::Inline("custom2"), Some(CD_PROP_FLOAT), Some("GeometryNodeFieldAtIndex.data_type.items"), false);
}

fn GeometryNodeFieldOnDomain(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "domain", "Domain", "Domain the field is evaluated in", rna_enum_attribute_domain_items, NodeMember::Inline("custom1"), Some(bke::AttrDomain::Point), None, false);
    def_node_enum(brna, srna, "data_type", "Data Type", "", rna_enum_attribute_type_items, NodeMember::Inline("custom2"), Some(CD_PROP_FLOAT), Some("GeometryNodeFieldOnDomain.data_type.items"), false);
}

fn GeometryNodeExtrudeMesh(brna: &mut BlenderRna, srna: StructId) {
    static mode_items: &[EnumPropertyItem] = &[
        item(GEO_NODE_EXTRUDE_MESH_VERTICES, "VERTICES", 0, "Vertices", ""),
        item(GEO_NODE_EXTRUDE_MESH_EDGES, "EDGES", 0, "Edges", ""),
        item(GEO_NODE_EXTRUDE_MESH_FACES, "FACES", 0, "Faces", ""),
    ];
    def_node_enum(brna, srna, "mode", "Mode", "", mode_items, NodeMember::Storage("NodeGeometryExtrudeMesh", "mode"), Some(GEO_NODE_EXTRUDE_MESH_FACES), None, false);
}

fn GeometryNodeFieldAverage(brna: &mut BlenderRna, srna: StructId) {
    static items: &[EnumPropertyItem] = &[
        item(CD_PROP_FLOAT, "FLOAT", ICON_NODE_SOCKET_FLOAT, "Float", "Floating-point value"),
        item(CD_PROP_FLOAT3, "FLOAT_VECTOR", ICON_NODE_SOCKET_VECTOR, "Vector", "3D vector with floating-point values"),
    ];
    def_node_enum(brna, srna, "data_type", "Data Type", "Type of data the outputs are calculated from", items, NodeMember::Inline("custom1"), Some(CD_PROP_FLOAT), None, false);
    def_node_enum(brna, srna, "domain", "Domain", "", rna_enum_attribute_domain_items, NodeMember::Inline("custom2"), Some(bke::AttrDomain::Point), None, true);
}

fn GeometryNodeFieldMinAndMax(brna: &mut BlenderRna, srna: StructId) {
    static items: &[EnumPropertyItem] = &[
        item(CD_PROP_FLOAT, "FLOAT", ICON_NODE_SOCKET_FLOAT, "Float", "Floating-point value"),
        item(CD_PROP_INT32, "INT", ICON_NODE_SOCKET_INT, "Integer", "32-bit integer"),
        item(CD_PROP_FLOAT3, "FLOAT_VECTOR", ICON_NODE_SOCKET_VECTOR, "Vector", "3D vector with floating-point values"),
    ];
    def_node_enum(brna, srna, "data_type", "Data Type", "Type of data the outputs are calculated from", items, NodeMember::Inline("custom1"), Some(CD_PROP_FLOAT), None, false);
    def_node_enum(brna, srna, "domain", "Domain", "", rna_enum_attribute_domain_items, NodeMember::Inline("custom2"), Some(bke::AttrDomain::Point), None, true);
}

fn GeometryNodeFieldVariance(brna: &mut BlenderRna, srna: StructId) {
    static items: &[EnumPropertyItem] = &[
        item(CD_PROP_FLOAT, "FLOAT", ICON_NODE_SOCKET_FLOAT, "Float", "Floating-point value"),
        item(CD_PROP_FLOAT3, "FLOAT_VECTOR", ICON_NODE_SOCKET_VECTOR, "Vector", "3D vector with floating-point values"),
    ];
    def_node_enum(brna, srna, "data_type", "Data Type", "Type of data the outputs are calculated from", items, NodeMember::Inline("custom1"), Some(CD_PROP_FLOAT), None, false);
    def_node_enum(brna, srna, "domain", "Domain", "", rna_enum_attribute_domain_items, NodeMember::Inline("custom2"), Some(bke::AttrDomain::Point), None, true);
}

fn GeometryNodeFilterList(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "socket_type", "Socket Type", "", rna_enum_node_socket_data_type_items, NodeMember::Inline("custom1"), Some(SOCK_FLOAT), Some("GeometryNodeFilterList.socket_type.items"), false);
}

fn NodeGetBundleItem(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "socket_type", "Socket Type", "Value may be implicitly converted if the type does not match", rna_enum_node_socket_data_type_items, NodeMember::Storage("NodeGetBundleItem", "socket_type"), Some(SOCK_FLOAT), Some("NodeGetBundleItem.socket_type.items"), false);
    def_node_enum(brna, srna, "structure_type", "Structure Type", "What kind of higher order types are expected to flow through this socket", rna_enum_node_socket_structure_type_items, NodeMember::Storage("NodeGetBundleItem", "structure_type"), None, None, false);
}

fn GeometryNodeGetNamedGrid(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "Node socket data type", rna_enum_node_socket_data_type_items, NodeMember::Inline("custom1"), Some(SOCK_FLOAT), Some("GeometryNodeGetNamedGrid.data_type.items"), false);
}

fn GeometryNodeGizmoDial(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "color_id", "Color", "", rna_enum_geometry_nodes_gizmo_color_items, NodeMember::Storage("NodeGeometryDialGizmo", "color_id"), None, None, false);
}

fn GeometryNodeGizmoLinear(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "color_id", "Color", "", rna_enum_geometry_nodes_gizmo_color_items, NodeMember::Storage("NodeGeometryLinearGizmo", "color_id"), None, None, false);
    let prop = def_node_enum(brna, srna, "draw_style", "Draw Style", "", rna_enum_geometry_nodes_linear_gizmo_draw_style_items, NodeMember::Storage("NodeGeometryLinearGizmo", "draw_style"), None, None, false);
    brna.def_property_translation_context(prop, Some("NodeTree"));
}

fn GeometryNodeGridAdvect(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "Node socket data type", rna_enum_node_socket_data_type_items, NodeMember::Inline("custom1"), Some(SOCK_FLOAT), Some("GeometryNodeGridAdvect.data_type.items"), false);
}

fn GeometryNodeGridClip(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "Node socket data type", rna_enum_node_socket_data_type_items, NodeMember::Inline("custom1"), Some(SOCK_FLOAT), Some("GeometryNodeGridClip.data_type.items"), false);
}

fn GeometryNodeGridDeactivateVoxels(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "Node socket data type", rna_enum_node_socket_data_type_items, NodeMember::Inline("custom1"), Some(SOCK_FLOAT), Some("GeometryNodeGridDeactivateVoxels.data_type.items"), false);
}

fn GeometryNodeGridDilateAndErode(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "Node socket data type", rna_enum_node_socket_data_type_items, NodeMember::Inline("custom1"), Some(SOCK_FLOAT), Some("GeometryNodeGridDilateAndErode.data_type.items"), false);
}

fn GeometryNodeGridInfo(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "Node socket data type", rna_enum_node_socket_data_type_items, NodeMember::Inline("custom1"), Some(SOCK_FLOAT), Some("GeometryNodeGridInfo.data_type.items"), false);
}

fn GeometryNodeGridMean(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "Node socket data type", rna_enum_node_socket_data_type_items, NodeMember::Inline("custom1"), Some(SOCK_FLOAT), Some("GeometryNodeGridMean.data_type.items"), false);
}

fn GeometryNodeGridMedian(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "Node socket data type", rna_enum_node_socket_data_type_items, NodeMember::Inline("custom1"), Some(SOCK_FLOAT), Some("GeometryNodeGridMedian.data_type.items"), false);
}

fn GeometryNodeGridPrune(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "Node socket data type", rna_enum_node_socket_data_type_items, NodeMember::Inline("custom1"), Some(SOCK_FLOAT), Some("GeometryNodeGridPrune.data_type.items"), false);
}

fn GeometryNodeGridToPoints(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "Node socket data type", rna_enum_node_socket_data_type_items, NodeMember::Inline("custom1"), Some(SOCK_FLOAT), Some("GeometryNodeGridToPoints.data_type.items"), false);
}

fn GeometryNodeGridTopologyBoolean(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "Node socket data type", rna_enum_node_socket_data_type_items, NodeMember::Inline("custom1"), Some(SOCK_FLOAT), Some("GeometryNodeGridTopologyBoolean.data_type.items"), false);
}

fn GeometryNodeGridVoxelize(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "Node socket data type", rna_enum_node_socket_data_type_items, NodeMember::Inline("custom1"), Some(SOCK_FLOAT), Some("GeometryNodeGridVoxelize.data_type.items"), false);
}

fn GeometryNodeIndexSwitch(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "", rna_enum_node_socket_data_type_items, NodeMember::Storage("NodeIndexSwitch", "data_type"), Some(SOCK_GEOMETRY), Some("GeometryNodeIndexSwitch.data_type.items"), false);
}

fn GeometryNodeInputNamedAttribute(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "The data type used to read the attribute values", rna_enum_attribute_type_items, NodeMember::Storage("NodeGeometryInputNamedAttribute", "data_type"), Some(CD_PROP_FLOAT), Some("GeometryNodeInputNamedAttribute.data_type.items"), false);
}

fn GeometryNodeListGetItem(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "socket_type", "Socket Type", "Value may be implicitly converted if the type does not match", rna_enum_node_socket_data_type_items, NodeMember::Storage("NodeGeometryListGetItem", "socket_type"), Some(SOCK_FLOAT), Some("GeometryNodeListGetItem.socket_type.items"), false);
    def_node_enum(brna, srna, "structure_type", "Structure Type", "What kind of higher order types are expected to flow through this socket", rna_enum_node_socket_structure_type_items, NodeMember::Storage("NodeGeometryListGetItem", "structure_type"), None, None, false);
}

fn GeometryNodeListLength(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "", rna_enum_node_socket_data_type_items, NodeMember::Inline("custom1"), Some(SOCK_GEOMETRY), Some("GeometryNodeListLength.data_type.items"), false);
}

fn GeometryNodeMenuSwitch(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "", rna_enum_node_socket_data_type_items, NodeMember::Storage("NodeMenuSwitch", "data_type"), Some(SOCK_GEOMETRY), Some("GeometryNodeMenuSwitch.data_type.items"), false);
}

fn GeometryNodeMeshCircle(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "fill_type", "Fill Type", "", rna_enum_node_geometry_mesh_circle_fill_type_items, NodeMember::Storage("NodeGeometryMeshCircle", "fill_type"), Some(GEO_NODE_MESH_CIRCLE_FILL_NONE), None, true);
}

fn GeometryNodeMeshCone(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "fill_type", "Fill Type", "", rna_enum_node_geometry_mesh_circle_fill_type_items, NodeMember::Storage("NodeGeometryMeshCone", "fill_type"), Some(GEO_NODE_MESH_CIRCLE_FILL_NGON), None, true);
}

fn GeometryNodeMeshCylinder(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "fill_type", "Fill Type", "", rna_enum_node_geometry_mesh_circle_fill_type_items, NodeMember::Storage("NodeGeometryMeshCylinder", "fill_type"), Some(GEO_NODE_MESH_CIRCLE_FILL_NGON), None, true);
}

fn GeometryNodeMeshLine(brna: &mut BlenderRna, srna: StructId) {
    static mode_items: &[EnumPropertyItem] = &[
        item(GEO_NODE_MESH_LINE_MODE_OFFSET, "OFFSET", 0, "Offset", "Specify the offset from one vertex to the next"),
        item(GEO_NODE_MESH_LINE_MODE_END_POINTS, "END_POINTS", 0, "End Points", "Specify the line's start and end points"),
    ];
    def_node_enum(brna, srna, "mode", "Mode", "", mode_items, NodeMember::Storage("NodeGeometryMeshLine", "mode"), Some(GEO_NODE_MESH_LINE_MODE_OFFSET), None, false);
    static count_mode_items: &[EnumPropertyItem] = &[
        item(GEO_NODE_MESH_LINE_COUNT_TOTAL, "TOTAL", 0, "Count", "Specify the total number of vertices"),
        item(GEO_NODE_MESH_LINE_COUNT_RESOLUTION, "RESOLUTION", 0, "Resolution", "Specify the distance between vertices"),
    ];
    def_node_enum(brna, srna, "count_mode", "Count Mode", "", count_mode_items, NodeMember::Storage("NodeGeometryMeshLine", "count_mode"), Some(GEO_NODE_MESH_LINE_COUNT_TOTAL), None, false);
}

fn GeometryNodeMeshToCurve(brna: &mut BlenderRna, srna: StructId) {
    static mode_items: &[EnumPropertyItem] = &[
        item(nodes::node_geo_mesh_to_curve_cc::Mode::Edges, "EDGES", 0, "Edges", "Convert mesh edges to curve segments. Attributes are propagated to curve points."),
        item(nodes::node_geo_mesh_to_curve_cc::Mode::Faces, "FACES", 0, "Faces", "Convert each mesh face to a cyclic curve. Face attributes are propagated to curves."),
    ];
    def_node_enum(brna, srna, "mode", "Mode", "", mode_items, NodeMember::Inline("custom1"), Some(nodes::node_geo_mesh_to_curve_cc::Mode::Edges), None, false);
}

fn GeometryNodeMeshToPoints(brna: &mut BlenderRna, srna: StructId) {
    static mode_items: &[EnumPropertyItem] = &[
        item(GEO_NODE_MESH_TO_POINTS_VERTICES, "VERTICES", 0, "Vertices", "Create a point in the point cloud for each selected vertex"),
        item(GEO_NODE_MESH_TO_POINTS_EDGES, "EDGES", 0, "Edges", "Create a point in the point cloud for each selected edge"),
        item(GEO_NODE_MESH_TO_POINTS_FACES, "FACES", 0, "Faces", "Create a point in the point cloud for each selected face"),
        item(GEO_NODE_MESH_TO_POINTS_CORNERS, "CORNERS", 0, "Corners", "Create a point in the point cloud for each selected face corner"),
    ];
    def_node_enum(brna, srna, "mode", "Mode", "", mode_items, NodeMember::Storage("NodeGeometryMeshToPoints", "mode"), Some(GEO_NODE_MESH_TO_POINTS_VERTICES), None, true);
}

fn GeometryNodeObjectInfo(brna: &mut BlenderRna, srna: StructId) {
    static rna_node_geometry_object_info_transform_space_items: &[EnumPropertyItem] = &[
        item(GEO_NODE_TRANSFORM_SPACE_ORIGINAL, "ORIGINAL", 0, "Original", "Output the geometry relative to the input object transform, and the location, rotation and scale relative to the world origin"),
        item(GEO_NODE_TRANSFORM_SPACE_RELATIVE, "RELATIVE", 0, "Relative", "Bring the input object geometry, location, rotation and scale into the modified object, maintaining the relative position between the two objects in the scene"),
    ];
    let prop = def_node_enum(brna, srna, "transform_space", "Transform Space", "The transformation of the vector and geometry outputs", rna_node_geometry_object_info_transform_space_items, NodeMember::Storage("NodeGeometryObjectInfo", "transform_space"), Some(GEO_NODE_TRANSFORM_SPACE_ORIGINAL), None, false);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update_relations"));
}

fn GeometryNodeProximity(brna: &mut BlenderRna, srna: StructId) {
    static target_element_items: &[EnumPropertyItem] = &[
        item(GEO_NODE_PROX_TARGET_POINTS, "POINTS", ICON_NONE, "Points", "Calculate the proximity to the target's points (faster than the other modes)"),
        item(GEO_NODE_PROX_TARGET_EDGES, "EDGES", ICON_NONE, "Edges", "Calculate the proximity to the target's edges"),
        item(GEO_NODE_PROX_TARGET_FACES, "FACES", ICON_NONE, "Faces", "Calculate the proximity to the target's faces"),
    ];
    def_node_enum(brna, srna, "target_element", "Target Geometry", "Element of the target geometry to calculate the distance from", target_element_items, NodeMember::Storage("NodeGeometryProximity", "target_element"), Some(GEO_NODE_PROX_TARGET_FACES), None, false);
}

fn GeometryNodeRaycast(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "Type of data stored in attribute", rna_enum_attribute_type_items, NodeMember::Storage("NodeGeometryRaycast", "data_type"), Some(CD_PROP_FLOAT), Some("GeometryNodeRaycast.data_type.items"), false);
}

fn GeometryNodeRealizeInstances(brna: &mut BlenderRna, srna: StructId) {
    def_node_boolean(brna, srna, "realize_to_point_domain", "Realize to Point Domain", "Propagate instance attributes to the point domain rather than the curve domain. This property exists for compatibility with 5.0 and earlier.", NodeMember::Inline("custom1"), GEO_NODE_REALIZE_TO_POINT_DOMAIN as i64, false, false);
}

fn GeometryNodeSampleGrid(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "Node socket data type", rna_enum_node_socket_data_type_items, NodeMember::Inline("custom1"), Some(SOCK_FLOAT), Some("GeometryNodeSampleGrid.data_type.items"), false);
}

fn GeometryNodeSampleGridIndex(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "Node socket data type", rna_enum_node_socket_data_type_items, NodeMember::Inline("custom1"), Some(SOCK_FLOAT), Some("GeometryNodeSampleGridIndex.data_type.items"), false);
}

fn GeometryNodeSampleNearest(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "domain", "Domain", "", rna_enum_attribute_domain_only_mesh_items, NodeMember::Inline("custom2"), Some(bke::AttrDomain::Point), None, false);
}

fn GeometryNodeSampleNearestSurface(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "", rna_enum_attribute_type_items, NodeMember::Inline("custom1"), Some(CD_PROP_FLOAT), Some("GeometryNodeSampleNearestSurface.data_type.items"), false);
}

fn GeometryNodeSampleUVSurface(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "", rna_enum_attribute_type_items, NodeMember::Inline("custom1"), Some(CD_PROP_FLOAT), Some("GeometryNodeSampleUVSurface.data_type.items"), false);
}

fn GeometryNodeScaleElements(brna: &mut BlenderRna, srna: StructId) {
    static domain_items: &[EnumPropertyItem] = &[
        item(bke::AttrDomain::Face, "FACE", ICON_NONE, "Face", "Scale individual faces or neighboring face islands"),
        item(bke::AttrDomain::Edge, "EDGE", ICON_NONE, "Edge", "Scale individual edges or neighboring edge islands"),
    ];
    def_node_enum(brna, srna, "domain", "Domain", "Element type to transform", domain_items, NodeMember::Inline("custom1"), Some(bke::AttrDomain::Face), None, false);
}

fn GeometryNodeSDFGridBoolean(brna: &mut BlenderRna, srna: StructId) {
    static operation_items: &[EnumPropertyItem] = &[
        item(nodes::node_geo_grid_topology_boolean::Operation::Intersect, "INTERSECT", 0, "Intersect", "Keep the part of the grids that is common between all operands"),
        item(nodes::node_geo_grid_topology_boolean::Operation::Union, "UNION", 0, "Union", "Combine grids in an additive way"),
        item(nodes::node_geo_grid_topology_boolean::Operation::Difference, "DIFFERENCE", 0, "Difference", "Combine grids in a subtractive way"),
    ];
    def_node_enum(brna, srna, "operation", "Operation", "", operation_items, NodeMember::Inline("custom1"), Some(nodes::node_geo_grid_topology_boolean::Operation::Difference), None, false);
}

fn GeometryNodeSeparateGeometry(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "domain", "Domain", "Which domain to separate on", rna_enum_attribute_domain_without_corner_items, NodeMember::Storage("NodeGeometrySeparateGeometry", "domain"), Some(bke::AttrDomain::Point), None, false);
}

fn GeometryNodeSetCurveHandlePositions(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "mode", "Mode", "Whether to update left and right handles", rna_enum_node_geometry_curve_handle_side_items, NodeMember::Storage("NodeGeometrySetCurveHandlePositions", "mode"), Some(GEO_NODE_CURVE_HANDLE_LEFT), None, false);
}

fn GeometryNodeSetGridBackground(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "Node socket data type", rna_enum_node_socket_data_type_items, NodeMember::Inline("custom1"), Some(SOCK_FLOAT), Some("GeometryNodeSetGridBackground.data_type.items"), false);
}

fn GeometryNodeSetGridTransform(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "Node socket data type", rna_enum_node_socket_data_type_items, NodeMember::Inline("custom1"), Some(SOCK_FLOAT), Some("GeometryNodeSetGridTransform.data_type.items"), false);
}

fn GeometryNodeSetMeshNormal(brna: &mut BlenderRna, srna: StructId) {
    static mode_items: &[EnumPropertyItem] = &[
        item(nodes::node_geo_set_mesh_normal_cc::Mode::Sharpness, "SHARPNESS", 0, "Sharpness", "Store the sharpness of each face or edge. Similar to the \"Shade Smooth\" and \"Shade Flat\" operators."),
        item(nodes::node_geo_set_mesh_normal_cc::Mode::Free, "FREE", 0, "Free", "Store custom normals as simple vectors in the local space of the mesh. Values are not necessarily updated automatically later on as the mesh is deformed."),
        item(nodes::node_geo_set_mesh_normal_cc::Mode::CornerFanSpace, "TANGENT_SPACE", 0, "Tangent Space", "Store normals in a deformation dependent custom transformation space. This method is slower, but can be better when subsequent operations change the mesh without handling normals specifically."),
    ];
    def_node_enum(brna, srna, "mode", "Mode", "Storage mode for custom normal data", mode_items, NodeMember::Inline("custom1"), None, None, false);
    def_node_enum(brna, srna, "domain", "Domain", "Attribute domain to store free custom normals", rna_enum_attribute_domain_only_mesh_no_edge_items, NodeMember::Inline("custom2"), None, None, false);
}

fn GeometryNodeSetShadeSmooth(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "domain", "Domain", "", rna_enum_attribute_domain_edge_face_items, NodeMember::Inline("custom1"), Some(bke::AttrDomain::Face), None, false);
}

fn GeometryNodeSortList(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "socket_type", "Socket Type", "", rna_enum_node_socket_data_type_items, NodeMember::Inline("custom1"), Some(SOCK_FLOAT), Some("GeometryNodeSortList.socket_type.items"), false);
}

fn GeometryNodeSplitToInstances(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "domain", "Domain", "Attribute domain for the Selection and Group ID inputs", rna_enum_attribute_domain_without_corner_items, NodeMember::Inline("custom1"), Some(bke::AttrDomain::Point), None, false);
}

fn NodeStoreBundleItem(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "socket_type", "Socket Type", "", rna_enum_node_socket_data_type_items, NodeMember::Storage("NodeStoreBundleItem", "socket_type"), Some(SOCK_FLOAT), Some("NodeStoreBundleItem.socket_type.items"), false);
    def_node_enum(brna, srna, "structure_type", "Structure Type", "What kind of higher order types are expected to flow through this socket", rna_enum_node_socket_structure_type_items, NodeMember::Storage("NodeStoreBundleItem", "structure_type"), None, None, false);
}

fn GeometryNodeStoreNamedAttribute(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "data_type", "Data Type", "Type of data stored in attribute", rna_enum_attribute_type_items, NodeMember::Storage("NodeGeometryStoreNamedAttribute", "data_type"), Some(CD_PROP_FLOAT), Some("GeometryNodeStoreNamedAttribute.data_type.items"), false);
    def_node_enum(brna, srna, "domain", "Domain", "Which domain to store the data in", rna_enum_attribute_domain_items, NodeMember::Storage("NodeGeometryStoreNamedAttribute", "domain"), Some(bke::AttrDomain::Point), None, false);
}

fn GeometryNodeStoreNamedGrid(brna: &mut BlenderRna, srna: StructId) {
    let prop = def_node_enum(brna, srna, "data_type", "Data Type", "Type of grid data", rna_enum_volume_grid_data_type_items, NodeMember::Inline("custom1"), Some(VOLUME_GRID_FLOAT), Some("GeometryNodeStoreNamedGrid.data_type.items"), false);
    brna.def_property_translation_context(prop, Some("Volume"));
}

fn GeometryNodeSwitch(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "input_type", "Input Type", "", rna_enum_node_socket_data_type_items, NodeMember::Storage("NodeSwitch", "input_type"), Some(SOCK_GEOMETRY), Some("GeometryNodeSwitch.input_type.items"), false);
}

fn GeometryNodeToolActiveElement(brna: &mut BlenderRna, srna: StructId) {
    static rna_domain_items: &[EnumPropertyItem] = &[
        item(bke::AttrDomain::Point, "POINT", 0, "Point", ""),
        item(bke::AttrDomain::Edge, "EDGE", 0, "Edge", ""),
        item(bke::AttrDomain::Face, "FACE", 0, "Face", ""),
        item(bke::AttrDomain::Layer, "LAYER", 0, "Layer", ""),
    ];
    def_node_enum(brna, srna, "domain", "Domain", "", rna_domain_items, NodeMember::Inline("custom1"), Some(bke::AttrDomain::Point), None, false);
}

fn GeometryNodeToolSetSelection(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "domain", "Domain", "", rna_enum_attribute_domain_point_edge_face_curve_items, NodeMember::Inline("custom1"), Some(bke::AttrDomain::Point), None, false);
    static mode_items: &[EnumPropertyItem] = &[
        item(nodes::node_geo_tool_set_selection_cc::SelectionType::Boolean, "BOOLEAN", 0, "Boolean", "Store true or false selection values in edit mode"),
        item(nodes::node_geo_tool_set_selection_cc::SelectionType::Float, "FLOAT", 0, "Float", "Store floating point selection values. For mesh geometry, stored inverted as the sculpt mode mask"),
    ];
    def_node_enum(brna, srna, "selection_type", "Selection Type", "", mode_items, NodeMember::Inline("custom2"), Some(nodes::node_geo_tool_set_selection_cc::SelectionType::Boolean), None, false);
}

fn GeometryNodeWarning(brna: &mut BlenderRna, srna: StructId) {
    def_node_enum(brna, srna, "warning_type", "Warning Type", "", rna_enum_node_warning_type_items, NodeMember::Inline("custom1"), None, None, false);
}

/// The node types with properties of their own.
pub static NODE_RNA: &[(&str, fn(&mut BlenderRna, StructId))] = &[
    ("CompositorNodeRelativeToPixel", CompositorNodeRelativeToPixel),
    ("FunctionNodeAlignEulerToVector", FunctionNodeAlignEulerToVector),
    ("FunctionNodeAlignRotationToVector", FunctionNodeAlignRotationToVector),
    ("FunctionNodeAxesToRotation", FunctionNodeAxesToRotation),
    ("FunctionNodeBitMath", FunctionNodeBitMath),
    ("FunctionNodeBooleanMath", FunctionNodeBooleanMath),
    ("FunctionNodeCombineColor", FunctionNodeCombineColor),
    ("FunctionNodeCompare", FunctionNodeCompare),
    ("FunctionNodeHashValue", FunctionNodeHashValue),
    ("FunctionNodeIntegerMath", FunctionNodeIntegerMath),
    ("FunctionNodeRotateRotation", FunctionNodeRotateRotation),
    ("FunctionNodeSeparateColor", FunctionNodeSeparateColor),
    ("FunctionNodeStringToValue", FunctionNodeStringToValue),
    ("FunctionNodeValueToString", FunctionNodeValueToString),
    ("GeometryNodeAccumulateField", GeometryNodeAccumulateField),
    ("GeometryNodeAttributeDomainSize", GeometryNodeAttributeDomainSize),
    ("GeometryNodeAttributeStatistic", GeometryNodeAttributeStatistic),
    ("GeometryNodeBlurAttribute", GeometryNodeBlurAttribute),
    ("GeometryNodeBoneInfo", GeometryNodeBoneInfo),
    ("GeometryNodeMeshBoolean", GeometryNodeMeshBoolean),
    ("GeometryNodeCollectionInfo", GeometryNodeCollectionInfo),
    ("GeometryNodeCombineList", GeometryNodeCombineList),
    ("GeometryNodeCurveArc", GeometryNodeCurveArc),
    ("GeometryNodeCurvePrimitiveBezierSegment", GeometryNodeCurvePrimitiveBezierSegment),
    ("GeometryNodeCurvePrimitiveCircle", GeometryNodeCurvePrimitiveCircle),
    ("GeometryNodeCurvePrimitiveLine", GeometryNodeCurvePrimitiveLine),
    ("GeometryNodeCurvePrimitiveQuadrilateral", GeometryNodeCurvePrimitiveQuadrilateral),
    ("GeometryNodeResampleCurve", GeometryNodeResampleCurve),
    ("GeometryNodeCurveSplineType", GeometryNodeCurveSplineType),
    ("GeometryNodeCurveToPoints", GeometryNodeCurveToPoints),
    ("GeometryNodeTrimCurve", GeometryNodeTrimCurve),
    ("GeometryNodeDeleteGeometry", GeometryNodeDeleteGeometry),
    ("GeometryNodeDistributePointsInGrid", GeometryNodeDistributePointsInGrid),
    ("GeometryNodeDuplicateElements", GeometryNodeDuplicateElements),
    ("NodeEnableOutput", NodeEnableOutput),
    ("GeometryNodeFieldAtIndex", GeometryNodeFieldAtIndex),
    ("GeometryNodeFieldOnDomain", GeometryNodeFieldOnDomain),
    ("GeometryNodeExtrudeMesh", GeometryNodeExtrudeMesh),
    ("GeometryNodeFieldAverage", GeometryNodeFieldAverage),
    ("GeometryNodeFieldMinAndMax", GeometryNodeFieldMinAndMax),
    ("GeometryNodeFieldVariance", GeometryNodeFieldVariance),
    ("GeometryNodeFilterList", GeometryNodeFilterList),
    ("NodeGetBundleItem", NodeGetBundleItem),
    ("GeometryNodeGetNamedGrid", GeometryNodeGetNamedGrid),
    ("GeometryNodeGizmoDial", GeometryNodeGizmoDial),
    ("GeometryNodeGizmoLinear", GeometryNodeGizmoLinear),
    ("GeometryNodeGridAdvect", GeometryNodeGridAdvect),
    ("GeometryNodeGridClip", GeometryNodeGridClip),
    ("GeometryNodeGridDeactivateVoxels", GeometryNodeGridDeactivateVoxels),
    ("GeometryNodeGridDilateAndErode", GeometryNodeGridDilateAndErode),
    ("GeometryNodeGridInfo", GeometryNodeGridInfo),
    ("GeometryNodeGridMean", GeometryNodeGridMean),
    ("GeometryNodeGridMedian", GeometryNodeGridMedian),
    ("GeometryNodeGridPrune", GeometryNodeGridPrune),
    ("GeometryNodeGridToPoints", GeometryNodeGridToPoints),
    ("GeometryNodeGridTopologyBoolean", GeometryNodeGridTopologyBoolean),
    ("GeometryNodeGridVoxelize", GeometryNodeGridVoxelize),
    ("GeometryNodeIndexSwitch", GeometryNodeIndexSwitch),
    ("GeometryNodeInputNamedAttribute", GeometryNodeInputNamedAttribute),
    ("GeometryNodeListGetItem", GeometryNodeListGetItem),
    ("GeometryNodeListLength", GeometryNodeListLength),
    ("GeometryNodeMenuSwitch", GeometryNodeMenuSwitch),
    ("GeometryNodeMeshCircle", GeometryNodeMeshCircle),
    ("GeometryNodeMeshCone", GeometryNodeMeshCone),
    ("GeometryNodeMeshCylinder", GeometryNodeMeshCylinder),
    ("GeometryNodeMeshLine", GeometryNodeMeshLine),
    ("GeometryNodeMeshToCurve", GeometryNodeMeshToCurve),
    ("GeometryNodeMeshToPoints", GeometryNodeMeshToPoints),
    ("GeometryNodeObjectInfo", GeometryNodeObjectInfo),
    ("GeometryNodeProximity", GeometryNodeProximity),
    ("GeometryNodeRaycast", GeometryNodeRaycast),
    ("GeometryNodeRealizeInstances", GeometryNodeRealizeInstances),
    ("GeometryNodeSampleGrid", GeometryNodeSampleGrid),
    ("GeometryNodeSampleGridIndex", GeometryNodeSampleGridIndex),
    ("GeometryNodeSampleNearest", GeometryNodeSampleNearest),
    ("GeometryNodeSampleNearestSurface", GeometryNodeSampleNearestSurface),
    ("GeometryNodeSampleUVSurface", GeometryNodeSampleUVSurface),
    ("GeometryNodeScaleElements", GeometryNodeScaleElements),
    ("GeometryNodeSDFGridBoolean", GeometryNodeSDFGridBoolean),
    ("GeometryNodeSeparateGeometry", GeometryNodeSeparateGeometry),
    ("GeometryNodeSetCurveHandlePositions", GeometryNodeSetCurveHandlePositions),
    ("GeometryNodeSetGridBackground", GeometryNodeSetGridBackground),
    ("GeometryNodeSetGridTransform", GeometryNodeSetGridTransform),
    ("GeometryNodeSetMeshNormal", GeometryNodeSetMeshNormal),
    ("GeometryNodeSetShadeSmooth", GeometryNodeSetShadeSmooth),
    ("GeometryNodeSortList", GeometryNodeSortList),
    ("GeometryNodeSplitToInstances", GeometryNodeSplitToInstances),
    ("NodeStoreBundleItem", NodeStoreBundleItem),
    ("GeometryNodeStoreNamedAttribute", GeometryNodeStoreNamedAttribute),
    ("GeometryNodeStoreNamedGrid", GeometryNodeStoreNamedGrid),
    ("GeometryNodeSwitch", GeometryNodeSwitch),
    ("GeometryNodeToolActiveElement", GeometryNodeToolActiveElement),
    ("GeometryNodeToolSetSelection", GeometryNodeToolSetSelection),
    ("GeometryNodeWarning", GeometryNodeWarning),
];

/// The enums some nodes have only a part of.
pub static NODE_ITEMS: &[(&str, Func)] = &[
    ("FunctionNodeHashValue.data_type.items", Func::EnumItems(|_, _, _| Ok(only(rna_enum_node_socket_data_type_items, &[SOCK_FLOAT, SOCK_INT, SOCK_MATRIX, SOCK_ROTATION, SOCK_VECTOR, SOCK_STRING, SOCK_RGBA], true)))),
    ("GeometryNodeAttributeDomainSize.component.items", Func::EnumItems(|_, _, _| Ok(only(rna_enum_geometry_component_type_items, &[bke::GeometryComponent::Type::Mesh, bke::GeometryComponent::Type::Curve, bke::GeometryComponent::Type::PointCloud, bke::GeometryComponent::Type::Instance, bke::GeometryComponent::Type::GreasePencil], true)))),
    ("GeometryNodeAttributeStatistic.data_type.items", Func::EnumItems(|_, _, _| Ok(only(rna_enum_attribute_type_items, &[CD_PROP_FLOAT, CD_PROP_FLOAT3], true)))),
    ("GeometryNodeBlurAttribute.data_type.items", Func::EnumItems(|_, _, _| Ok(only(rna_enum_attribute_type_items, &[CD_PROP_FLOAT, CD_PROP_FLOAT3, CD_PROP_COLOR, CD_PROP_INT32], true)))),
];
