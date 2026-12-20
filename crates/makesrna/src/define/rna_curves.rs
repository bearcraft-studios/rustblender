// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_curves.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_curves_type_items: &[EnumPropertyItem] = &[
    item(CURVE_TYPE_CATMULL_ROM, "CATMULL_ROM", 0, "Catmull Rom", ""),
    item(CURVE_TYPE_POLY, "POLY", 0, "Poly", ""),
    item(CURVE_TYPE_BEZIER, "BEZIER", 0, "Bézier", ""),
    item(CURVE_TYPE_NURBS, "NURBS", 0, "NURBS", ""),
];

pub static rna_enum_curves_handle_type_items: &[EnumPropertyItem] = &[
    item(BEZIER_HANDLE_FREE, "FREE", 0, "Free", "The handle can be moved anywhere, and does not influence the point's other handle"),
    item(BEZIER_HANDLE_AUTO, "AUTO", 0, "Auto", "The location is automatically calculated to be smooth"),
    item(BEZIER_HANDLE_VECTOR, "VECTOR", 0, "Vector", "The location is calculated to point to the next/previous control point"),
    item(BEZIER_HANDLE_ALIGN, "ALIGN", 0, "Align", "The location is constrained to point in the opposite direction as the other handle"),
];

pub static rna_enum_curve_normal_mode_items: &[EnumPropertyItem] = &[
    item(NORMAL_MODE_MINIMUM_TWIST, "MINIMUM_TWIST", ICON_NONE, "Minimum Twist", "Calculate normals with the smallest twist around the curve tangent across the whole curve"),
    item(NORMAL_MODE_Z_UP, "Z_UP", ICON_NONE, "Z Up", "Calculate normals perpendicular to the Z axis and the curve tangent. If a series of points is vertical, the X axis is used."),
    item(NORMAL_MODE_FREE, "FREE", ICON_NONE, "Free", "Use the stored custom normal attribute as the final normals"),
];

fn rna_def_curves_point(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("CurvePoint", None);
    brna.def_struct_ui_text(srna, "Curve Point", "Curve control point");
    brna.def_struct_path_func(srna, Some("rna_CurvePoint_path"));
    prop = brna.def_property(srna, "position", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_float_funcs(prop, Some("rna_CurvePoint_location_get"), Some("rna_CurvePoint_location_set"), None);
    brna.def_property_ui_text(prop, "Position", "");
    brna.def_property_update(prop, 0, Some("rna_Curves_update_data"));
    prop = brna.def_property(srna, "radius", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_funcs(prop, Some("rna_CurvePoint_radius_get"), Some("rna_CurvePoint_radius_set"), None);
    brna.def_property_ui_text(prop, "Radius", "");
    brna.def_property_update(prop, 0, Some("rna_Curves_update_data"));
    prop = brna.def_property(srna, "index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_CurvePoint_index_get"), None, None);
    brna.def_property_ui_text(prop, "Index", "Index of this point");
}

fn rna_def_read_only_float_vector(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("FloatVectorValueReadOnly", None);
    brna.def_struct_sdna(srna, "vec3f");
    brna.def_struct_ui_text(srna, "Read-Only Vector", "");
    let mut prop: PropId = brna.def_property(srna, "vector", PROP_FLOAT, PROP_DIRECTION);
    brna.def_property_ui_text(prop, "Vector", "3D vector");
    brna.def_property_float_sdna(prop, None, Some("x"));
    brna.def_property_array(prop, 3);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
}

fn rna_def_curves_curve(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("CurveSlice", None);
    brna.def_struct_ui_text(srna, "Curve Slice", "A single curve from a curves data-block");
    brna.def_struct_path_func(srna, Some("rna_CurveSlice_path"));
    prop = brna.def_property(srna, "points", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "CurvePoint");
    brna.def_property_ui_text(prop, "Points", "Control points of the curve");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_CurveSlice_points_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_CurveSlice_points_length_get"), None, None, None);
    prop = brna.def_property(srna, "first_point_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_CurveSlice_first_point_index_get"), None, None);
    brna.def_property_ui_text(prop, "First Point Index", "The index of this curve's first control point");
    prop = brna.def_property(srna, "points_length", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_CurveSlice_points_length_get"), None, None);
    brna.def_property_ui_text(prop, "Number of Points", "Number of control points in the curve");
    prop = brna.def_property(srna, "index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_CurveSlice_index_get"), None, None);
    brna.def_property_ui_text(prop, "Index", "Index of this curve");
}

fn rna_def_curves(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Curves", Some("ID"));
    brna.def_struct_ui_text(srna, "Hair Curves", "Hair data-block for hair curves");
    brna.def_struct_ui_icon(srna, ICON_CURVES_DATA);
    prop = brna.def_property(srna, "curves", PROP_COLLECTION, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Curves_curves_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Curves_curves_length"), Some("rna_Curves_curves_lookup_int"), None, None);
    brna.def_property_struct_type(prop, "CurveSlice");
    brna.def_property_ui_text(prop, "Curves", "All curves in the data-block");
    prop = brna.def_property(srna, "points", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "CurvePoint");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Curves_position_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Curves_position_data_length"), Some("rna_Curves_points_lookup_int"), None, None);
    brna.def_property_ui_text(prop, "Points", "Control points of all curves");
    prop = brna.def_property(srna, "position_data", PROP_COLLECTION, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Curves_position_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Curves_position_data_length"), Some("rna_Curves_position_data_lookup_int"), None, None);
    brna.def_property_struct_type(prop, "FloatVectorAttributeValue");
    brna.def_property_update(prop, 0, Some("rna_Curves_update_data"));
    prop = brna.def_property(srna, "curve_offset_data", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "IntAttributeValue");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Curves_curve_offset_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Curves_curve_offset_data_length"), Some("rna_Curves_curve_offset_data_lookup_int"), None, None);
    brna.def_property_update(prop, 0, Some("rna_Curves_update_data"));
    rna_def_read_only_float_vector(brna);
    prop = brna.def_property(srna, "normals", PROP_COLLECTION, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_struct_type(prop, "FloatVectorValueReadOnly");
    brna.def_property_collection_funcs(prop, Some("rna_Curves_normals_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Curves_position_data_length"), None, None, None);
    brna.def_property_ui_text(prop, "Normals", "The curve normal value at each of the curve's control points");
    prop = brna.def_property(srna, "materials", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("mat"), Some("totcol"));
    brna.def_property_struct_type(prop, "Material");
    brna.def_property_ui_text(prop, "Materials", "");
    brna.def_property_srna(prop, "IDMaterials");
    brna.def_property_collection_funcs(prop, None, None, None, None, None, None, None, Some("rna_IDMaterials_assign_int"));
    prop = brna.def_property(srna, "surface", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Mesh_object_poll"));
    brna.def_property_ui_text(prop, "Surface", "Mesh object that the curves can be attached to");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "surface_uv_map", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("surface_uv_map"));
    brna.def_property_ui_text(prop, "Surface UV Map", "The name of the attribute on the surface mesh used to define the attachment of each curve");
    brna.def_property_update(prop, 0, Some("rna_Curves_update_draw"));
    prop = brna.def_property(srna, "use_mirror_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("symmetry"), CURVES_SYMMETRY_X as i64);
    brna.def_property_ui_text(prop, "X", "Enable symmetry in the X axis");
    brna.def_property_update(prop, 0, Some("rna_Curves_update_draw"));
    prop = brna.def_property(srna, "use_mirror_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("symmetry"), CURVES_SYMMETRY_Y as i64);
    brna.def_property_ui_text(prop, "Y", "Enable symmetry in the Y axis");
    brna.def_property_update(prop, 0, Some("rna_Curves_update_draw"));
    prop = brna.def_property(srna, "use_mirror_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("symmetry"), CURVES_SYMMETRY_Z as i64);
    brna.def_property_ui_text(prop, "Z", "Enable symmetry in the Z axis");
    brna.def_property_update(prop, 0, Some("rna_Curves_update_draw"));
    prop = brna.def_property(srna, "selection_domain", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_attribute_curves_domain_items);
    brna.def_property_ui_text(prop, "Selection Domain", "");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Curves_update_data"));
    prop = brna.def_property(srna, "use_sculpt_collision", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CV_SCULPT_COLLISION_ENABLED as i64);
    brna.def_property_ui_text(prop, "Use Sculpt Collision", "Enable collision with the surface while sculpting");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Curves_update_draw"));
    prop = brna.def_property(srna, "surface_collision_distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("surface_collision_distance"));
    brna.def_property_range(prop, 1.1920929e-7, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 10.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Collision Distance", "Distance to keep the curves away from the surface");
    brna.def_property_update(prop, 0, Some("rna_Curves_update_draw"));
    rna_def_attributes_common(brna, srna, AttributeOwnerType::Curves);
    rna_def_animdata_common(brna, srna);
    api_curves(brna, srna);
}

pub fn def_curves(brna: &mut BlenderRna) {
    rna_def_curves_point(brna);
    rna_def_curves_curve(brna);
    rna_def_curves(brna);
}
