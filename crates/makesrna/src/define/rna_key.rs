// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_key.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_keyblock_type_items: &[EnumPropertyItem] = &[
    item(KEY_LINEAR, "KEY_LINEAR", 0, "Linear", ""),
    item(KEY_CARDINAL, "KEY_CARDINAL", 0, "Cardinal", ""),
    item(KEY_CATMULL_ROM, "KEY_CATMULL_ROM", 0, "Catmull-Rom", ""),
    item(KEY_BSPLINE, "KEY_BSPLINE", 0, "BSpline", ""),
];

fn rna_def_keydata(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ShapeKeyPoint", None);
    brna.def_struct_sdna(srna, "vec3f");
    brna.def_struct_ui_text(srna, "Shape Key Point", "Point in a shape key");
    brna.def_struct_path_func(srna, Some("rna_ShapeKeyPoint_path"));
    prop = brna.def_property(srna, "co", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("x"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Location", "");
    brna.def_property_update(prop, 0, Some("rna_Key_update_data"));
    srna = brna.def_struct("ShapeKeyCurvePoint", None);
    brna.def_struct_ui_text(srna, "Shape Key Curve Point", "Point in a shape key for curves");
    brna.def_struct_path_func(srna, Some("rna_ShapeKeyPoint_path"));
    prop = brna.def_property(srna, "co", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_float_funcs(prop, Some("rna_ShapeKeyPoint_co_get"), Some("rna_ShapeKeyPoint_co_set"), None);
    brna.def_property_ui_text(prop, "Location", "");
    brna.def_property_update(prop, 0, Some("rna_Key_update_data"));
    prop = brna.def_property(srna, "tilt", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_funcs(prop, Some("rna_ShapeKeyCurvePoint_tilt_get"), Some("rna_ShapeKeyCurvePoint_tilt_set"), None);
    brna.def_property_range(prop, -376.99112, tilt_limit as f64);
    brna.def_property_ui_range(prop, -376.99112, tilt_limit as f64, 10.0, 3);
    brna.def_property_ui_text(prop, "Tilt", "Tilt in 3D View");
    brna.def_property_update(prop, 0, Some("rna_Key_update_data"));
    prop = brna.def_property(srna, "radius", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_funcs(prop, Some("rna_ShapeKeyCurvePoint_radius_get"), Some("rna_ShapeKeyCurvePoint_radius_set"), None);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Radius", "Radius for beveling");
    brna.def_property_update(prop, 0, Some("rna_Key_update_data"));
    srna = brna.def_struct("ShapeKeyBezierPoint", None);
    brna.def_struct_ui_text(srna, "Shape Key Bézier Point", "Point in a shape key for Bézier curves");
    brna.def_struct_path_func(srna, Some("rna_ShapeKeyPoint_path"));
    prop = brna.def_property(srna, "co", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_float_funcs(prop, Some("rna_ShapeKeyBezierPoint_co_get"), Some("rna_ShapeKeyBezierPoint_co_set"), None);
    brna.def_property_ui_text(prop, "Location", "");
    brna.def_property_update(prop, 0, Some("rna_Key_update_data"));
    prop = brna.def_property(srna, "handle_left", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_float_funcs(prop, Some("rna_ShapeKeyBezierPoint_handle_1_co_get"), Some("rna_ShapeKeyBezierPoint_handle_1_co_set"), None);
    brna.def_property_ui_text(prop, "Handle 1 Location", "");
    brna.def_property_update(prop, 0, Some("rna_Key_update_data"));
    prop = brna.def_property(srna, "handle_right", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_float_funcs(prop, Some("rna_ShapeKeyBezierPoint_handle_2_co_get"), Some("rna_ShapeKeyBezierPoint_handle_2_co_set"), None);
    brna.def_property_ui_text(prop, "Handle 2 Location", "");
    brna.def_property_update(prop, 0, Some("rna_Key_update_data"));
    prop = brna.def_property(srna, "tilt", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_funcs(prop, Some("rna_ShapeKeyBezierPoint_tilt_get"), Some("rna_ShapeKeyBezierPoint_tilt_set"), None);
    brna.def_property_range(prop, -376.99112, tilt_limit as f64);
    brna.def_property_ui_range(prop, -376.99112, tilt_limit as f64, 10.0, 3);
    brna.def_property_ui_text(prop, "Tilt", "Tilt in 3D View");
    brna.def_property_update(prop, 0, Some("rna_Key_update_data"));
    prop = brna.def_property(srna, "radius", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_funcs(prop, Some("rna_ShapeKeyBezierPoint_radius_get"), Some("rna_ShapeKeyBezierPoint_radius_set"), None);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Radius", "Radius for beveling");
    brna.def_property_update(prop, 0, Some("rna_Key_update_data"));
}

fn rna_def_keyblock(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut parm: PropId;
    let mut func: FuncId;
    srna = brna.def_struct("ShapeKey", None);
    brna.def_struct_ui_text(srna, "Shape Key", "Shape key in a shape keys data-block");
    brna.def_struct_sdna(srna, "KeyBlock");
    brna.def_struct_path_func(srna, Some("rna_ShapeKey_path"));
    brna.def_struct_ui_icon(srna, ICON_SHAPEKEY_DATA);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "Name of Shape Key");
    brna.def_property_string_funcs(prop, None, None, Some("rna_ShapeKey_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Key_update_data"));
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), KEYBLOCK_SEL as i64);
    brna.def_property_ui_text(prop, "Select", "Shape key selection state");
    prop = brna.def_property(srna, "frame", PROP_FLOAT, PROP_TIME);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_sdna(prop, None, Some("pos"));
    brna.def_property_float_funcs(prop, Some("rna_ShapeKey_frame_get"), None, None);
    brna.def_property_ui_text(prop, "Frame", "Frame for absolute keys");
    brna.def_property_update(prop, 0, Some("rna_Key_update_data"));
    prop = brna.def_property(srna, "value", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("curval"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_float_funcs(prop, None, Some("rna_ShapeKey_value_set"), Some("rna_ShapeKey_value_range"));
    brna.def_property_ui_range(prop, -10.0, 10.0, 10.0, 3);
    brna.def_property_ui_text(prop, "Value", "Value of shape key at the current frame");
    brna.def_property_update(prop, ND_KEYS, Some("rna_Key_update_data"));
    prop = brna.def_property(srna, "interpolation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, rna_enum_keyblock_type_items);
    brna.def_property_ui_text(prop, "Interpolation", "Interpolation type for absolute shape keys");
    brna.def_property_update(prop, 0, Some("rna_Key_update_data"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("vgroup"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex weight group, to blend with basis shape");
    brna.def_property_update(prop, 0, Some("rna_Key_update_data"));
    prop = brna.def_property(srna, "relative_key", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ShapeKey");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_NULL | PROP_PTR_NO_OWNERSHIP);
    brna.def_property_pointer_funcs(prop, Some("rna_ShapeKey_relative_key_get"), Some("rna_ShapeKey_relative_key_set"), None, None);
    brna.def_property_ui_text(prop, "Relative Key", "Shape used as a relative key");
    brna.def_property_update(prop, 0, Some("rna_Key_update_data"));
    prop = brna.def_property(srna, "mute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), KEYBLOCK_MUTE as i64);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Mute", "Toggle the effect of the shape key");
    brna.def_property_ui_icon(prop, ICON_CHECKBOX_HLT, -1);
    brna.def_property_update(prop, 0, Some("rna_Key_update_data"));
    prop = brna.def_property(srna, "lock_shape", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), KEYBLOCK_LOCKED_SHAPE as i64);
    brna.def_property_ui_text(prop, "Lock Shape", "Protect the shape key from accidental sculpting and editing");
    brna.def_property_ui_icon(prop, ICON_UNLOCKED, 1);
    brna.def_property_update(prop, 0, Some("rna_Key_update_data"));
    prop = brna.def_property(srna, "slider_min", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("slidermin"));
    brna.def_property_range(prop, -10.0, 10.0);
    brna.def_property_float_funcs(prop, None, Some("rna_ShapeKey_slider_min_set"), Some("rna_ShapeKey_slider_min_range"));
    brna.def_property_ui_text(prop, "Slider Min", "Lowest value allowed by the shape key slider");
    brna.def_property_update(prop, 0, Some("rna_ShapeKey_update_minmax"));
    prop = brna.def_property(srna, "slider_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("slidermax"));
    brna.def_property_range(prop, -10.0, 10.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_float_funcs(prop, None, Some("rna_ShapeKey_slider_max_set"), Some("rna_ShapeKey_slider_max_range"));
    brna.def_property_ui_text(prop, "Slider Max", "Highest value allowed by the shape key slider");
    brna.def_property_update(prop, 0, Some("rna_ShapeKey_update_minmax"));
    prop = brna.def_property(srna, "data", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("data"), Some("totelem"));
    brna.def_property_struct_type(prop, "UnknownType");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_ui_text(prop, "Data", "");
    brna.def_property_collection_funcs(prop, Some("rna_ShapeKey_data_begin"), None, None, Some("rna_ShapeKey_data_get"), Some("rna_ShapeKey_data_length"), Some("rna_ShapeKey_data_lookup_int"), None, None);
    prop = brna.def_property(srna, "points", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("data"), None);
    brna.def_property_struct_type(prop, "ShapeKeyPoint");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_ui_text(prop, "Points", "Optimized access to shape keys point data, when using foreach_get/foreach_set accessors. Warning: Does not support legacy Curve shape keys.");
    brna.def_property_collection_funcs(prop, Some("rna_ShapeKey_points_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_ShapeKey_points_length"), Some("rna_ShapeKey_points_lookup_int"), None, None);
    func = brna.def_function(srna, "normals_vertex_get", Some("rna_KeyBlock_normals_vert_calc"));
    brna.def_function_ui_description(func, "Compute local space vertices' normals for this shape key");
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    parm = brna.def_property(func, "normals", PROP_FLOAT, PROP_NONE);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_OUTPUT);
    brna.def_property_multi_array(parm, 2, &[]);
    brna.def_property_range(parm, -1.0, 1.0);
    brna.def_property_dynamic_array_funcs(parm, Some("rna_KeyBlock_normals_vert_len"));
    func = brna.def_function(srna, "normals_polygon_get", Some("rna_KeyBlock_normals_poly_calc"));
    brna.def_function_ui_description(func, "Compute local space faces' normals for this shape key");
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    parm = brna.def_property(func, "normals", PROP_FLOAT, PROP_NONE);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_OUTPUT);
    brna.def_property_multi_array(parm, 2, &[]);
    brna.def_property_range(parm, -1.0, 1.0);
    brna.def_property_dynamic_array_funcs(parm, Some("rna_KeyBlock_normals_poly_len"));
    func = brna.def_function(srna, "normals_split_get", Some("rna_KeyBlock_normals_loop_calc"));
    brna.def_function_ui_description(func, "Compute local space face corners' normals for this shape key");
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    parm = brna.def_property(func, "normals", PROP_FLOAT, PROP_NONE);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_OUTPUT);
    brna.def_property_multi_array(parm, 2, &[]);
    brna.def_property_range(parm, -1.0, 1.0);
    brna.def_property_dynamic_array_funcs(parm, Some("rna_KeyBlock_normals_loop_len"));
}

fn rna_def_key(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Key", Some("ID"));
    brna.def_struct_ui_text(srna, "Key", "Shape keys data-block containing different shapes of geometric data-blocks");
    brna.def_struct_ui_icon(srna, ICON_SHAPEKEY_DATA);
    prop = brna.def_property(srna, "reference_key", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_pointer_sdna(prop, None, Some("refkey"));
    brna.def_property_ui_text(prop, "Reference Key", "");
    prop = brna.def_property(srna, "key_blocks", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("block"), None);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_struct_type(prop, "ShapeKey");
    brna.def_property_ui_text(prop, "Key Blocks", "Shape keys");
    brna.def_property_collection_funcs(prop, None, None, None, None, None, None, Some("rna_KeyBlock_lookup_string"), None);
    rna_def_animdata_common(brna, srna);
    prop = brna.def_property(srna, "user", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_pointer_sdna(prop, None, Some("from"));
    brna.def_property_ui_text(prop, "User", "Data-block using these shape keys");
    prop = brna.def_property(srna, "use_relative", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("type"), KEY_RELATIVE as i64);
    brna.def_property_ui_text(prop, "Relative", "Make shape keys relative, otherwise play through shapes as a sequence using the evaluation time");
    brna.def_property_update(prop, 0, Some("rna_Key_update_data"));
    prop = brna.def_property(srna, "eval_time", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("ctime"));
    brna.def_property_range(prop, MINFRAME as f64, MAXFRAME as f64);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Evaluation Time", "Evaluation time for absolute shape keys");
    brna.def_property_update(prop, 0, Some("rna_Key_update_data"));
}

pub fn def_key(brna: &mut BlenderRna) {
    rna_def_key(brna);
    rna_def_keyblock(brna);
    rna_def_keydata(brna);
}
