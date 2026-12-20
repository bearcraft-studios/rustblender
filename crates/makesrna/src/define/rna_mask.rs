// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_mask.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

fn rna_def_maskParent(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static mask_id_type_items: &[EnumPropertyItem] = &[
        item(ID_MC, "MOVIECLIP", ICON_SEQUENCE, "Movie Clip", ""),
    ];
    static parent_type_items: &[EnumPropertyItem] = &[
        item(MASK_PARENT_POINT_TRACK, "POINT_TRACK", 0, "Point Track", ""),
        item(MASK_PARENT_PLANE_TRACK, "PLANE_TRACK", 0, "Plane Track", ""),
    ];
    srna = brna.def_struct("MaskParent", None);
    brna.def_struct_ui_text(srna, "Mask Parent", "Parenting settings for masking element");
    prop = brna.def_property(srna, "id", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ID");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_clear_flag(prop, PROP_ID_REFCOUNT);
    brna.def_property_pointer_funcs(prop, None, None, Some("rna_MaskParent_id_typef"), None);
    brna.def_property_ui_text(prop, "ID", "ID-block to which masking element would be parented to or to its property");
    brna.def_property_update(prop, 0, Some("rna_Mask_update_parent"));
    prop = brna.def_property(srna, "id_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("id_type"));
    brna.def_property_enum_items(prop, mask_id_type_items);
    brna.def_property_enum_default(prop, ID_MC);
    brna.def_property_enum_funcs(prop, None, Some("rna_MaskParent_id_type_set"), None);
    brna.def_property_ui_text(prop, "ID Type", "Type of ID-block that can be used");
    brna.def_property_update(prop, 0, Some("rna_Mask_update_parent"));
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, parent_type_items);
    brna.def_property_ui_text(prop, "Parent Type", "Parent Type");
    brna.def_property_update(prop, 0, Some("rna_Mask_update_parent"));
    prop = brna.def_property(srna, "parent", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Parent", "Name of parent object in specified data-block to which parenting happens");
    brna.def_property_string_maxlength(prop, MAX_ID_NAME - 2);
    brna.def_property_update(prop, 0, Some("rna_Mask_update_parent"));
    prop = brna.def_property(srna, "sub_parent", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Sub Parent", "Name of parent sub-object in specified data-block to which parenting happens");
    brna.def_property_string_maxlength(prop, MAX_ID_NAME - 2);
    brna.def_property_update(prop, 0, Some("rna_Mask_update_parent"));
}

fn rna_def_maskSplinePointUW(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MaskSplinePointUW", None);
    brna.def_struct_ui_text(srna, "Mask Spline UW Point", "Single point in spline segment defining feather");
    prop = brna.def_property(srna, "u", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("u"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "U", "U coordinate of point along spline segment");
    brna.def_property_update(prop, 0, Some("rna_Mask_update_data"));
    prop = brna.def_property(srna, "weight", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("w"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Weight", "Weight of feather point");
    brna.def_property_update(prop, 0, Some("rna_Mask_update_data"));
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SELECT as i64);
    brna.def_property_ui_text(prop, "Select", "Selection status");
    brna.def_property_update(prop, 0, Some("rna_Mask_update_data"));
}

fn rna_def_maskSplinePoint(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static handle_type_items: &[EnumPropertyItem] = &[
        item(HD_AUTO, "AUTO", 0, "Auto", ""),
        item(HD_VECT, "VECTOR", 0, "Vector", ""),
        item(HD_ALIGN, "ALIGNED", 0, "Aligned Single", ""),
        item(HD_ALIGN_DOUBLESIDE, "ALIGNED_DOUBLESIDE", 0, "Aligned", ""),
        item(HD_FREE, "FREE", 0, "Free", ""),
    ];
    rna_def_maskSplinePointUW(brna);
    srna = brna.def_struct("MaskSplinePoint", None);
    brna.def_struct_ui_text(srna, "Mask Spline Point", "Single point in spline used for defining mask");
    prop = brna.def_property(srna, "handle_left", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 2);
    brna.def_property_float_funcs(prop, Some("rna_MaskSplinePoint_handle1_get"), Some("rna_MaskSplinePoint_handle1_set"), None);
    brna.def_property_ui_text(prop, "Handle 1", "Coordinates of the first handle");
    brna.def_property_update(prop, 0, Some("rna_Mask_update_data"));
    prop = brna.def_property(srna, "co", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 2);
    brna.def_property_float_funcs(prop, Some("rna_MaskSplinePoint_ctrlpoint_get"), Some("rna_MaskSplinePoint_ctrlpoint_set"), None);
    brna.def_property_ui_text(prop, "Control Point", "Coordinates of the control point");
    brna.def_property_update(prop, 0, Some("rna_Mask_update_data"));
    prop = brna.def_property(srna, "handle_right", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 2);
    brna.def_property_float_funcs(prop, Some("rna_MaskSplinePoint_handle2_get"), Some("rna_MaskSplinePoint_handle2_set"), None);
    brna.def_property_ui_text(prop, "Handle 2", "Coordinates of the second handle");
    brna.def_property_update(prop, 0, Some("rna_Mask_update_data"));
    prop = brna.def_property(srna, "handle_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_funcs(prop, Some("rna_MaskSplinePoint_handle_type_get"), Some("rna_MaskSplinePoint_handle_type_set"), None);
    brna.def_property_enum_items(prop, handle_type_items);
    brna.def_property_ui_text(prop, "Handle Type", "Handle type");
    brna.def_property_update(prop, 0, Some("rna_Mask_update_data"));
    prop = brna.def_property(srna, "handle_left_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_funcs(prop, Some("rna_MaskSplinePoint_handle_left_type_get"), Some("rna_MaskSplinePoint_handle_left_type_set"), None);
    brna.def_property_enum_items(prop, handle_type_items);
    brna.def_property_ui_text(prop, "Handle 1 Type", "Handle type");
    brna.def_property_update(prop, 0, Some("rna_Mask_update_data"));
    prop = brna.def_property(srna, "handle_right_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_funcs(prop, Some("rna_MaskSplinePoint_handle_right_type_get"), Some("rna_MaskSplinePoint_handle_right_type_set"), None);
    brna.def_property_enum_items(prop, handle_type_items);
    brna.def_property_ui_text(prop, "Handle 2 Type", "Handle type");
    brna.def_property_update(prop, 0, Some("rna_Mask_update_data"));
    prop = brna.def_property(srna, "weight", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("bezt.weight"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Weight", "Weight of the point");
    brna.def_property_update(prop, 0, Some("rna_Mask_update_data"));
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("bezt.f2"), SELECT as i64);
    brna.def_property_ui_text(prop, "Select", "Selection status of the control point. (Deprecated: use Select Control Point instead)");
    brna.def_property_update(prop, 0, Some("rna_Mask_update_data"));
    prop = brna.def_property(srna, "select_left_handle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("bezt.f1"), SELECT as i64);
    brna.def_property_ui_text(prop, "Select Left Handle", "Selection status of the left handle");
    brna.def_property_update(prop, 0, Some("rna_Mask_update_data"));
    prop = brna.def_property(srna, "select_control_point", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("bezt.f2"), SELECT as i64);
    brna.def_property_ui_text(prop, "Select Control Point", "Selection status of the control point");
    brna.def_property_update(prop, 0, Some("rna_Mask_update_data"));
    prop = brna.def_property(srna, "select_right_handle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("bezt.f3"), SELECT as i64);
    brna.def_property_ui_text(prop, "Select Right Handle", "Selection status of the right handle");
    brna.def_property_update(prop, 0, Some("rna_Mask_update_data"));
    prop = brna.def_property(srna, "select_single_handle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_MaskSplinePoint_handle_single_select_get"), Some("rna_MaskSplinePoint_handle_single_select_set"));
    brna.def_property_ui_text(prop, "Select Aligned Single Handle", "Selection status of the Aligned Single handle");
    brna.def_property_update(prop, 0, Some("rna_Mask_update_data"));
    prop = brna.def_property(srna, "parent", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MaskParent");
    prop = brna.def_property(srna, "feather_points", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "MaskSplinePointUW");
    brna.def_property_collection_sdna(prop, None, Some("uw"), Some("tot_uw"));
    brna.def_property_ui_text(prop, "Feather Points", "Points defining feather");
}

fn rna_def_mask_splines(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut prop: PropId;
    let mut parm: PropId;
    srna = brna.def_struct("MaskSplines", None);
    brna.def_struct_sdna(srna, "MaskLayer");
    brna.def_struct_ui_text(srna, "Mask Splines", "Collection of masking splines");
    func = brna.def_function(srna, "new", Some("rna_MaskLayer_spline_new"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Add a new spline to the layer");
    parm = brna.def_pointer(func, "spline", "MaskSpline", "", "The newly created spline");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_MaskLayer_spline_remove"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Remove a spline from a layer");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "spline", "MaskSpline", "", "The spline to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MaskSpline");
    brna.def_property_pointer_funcs(prop, Some("rna_MaskLayer_active_spline_get"), Some("rna_MaskLayer_active_spline_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_UNLINK);
    brna.def_property_ui_text(prop, "Active Spline", "Active spline of masking layer");
    prop = brna.def_property(srna, "active_point", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MaskSplinePoint");
    brna.def_property_pointer_funcs(prop, Some("rna_MaskLayer_active_spline_point_get"), Some("rna_MaskLayer_active_spline_point_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_UNLINK);
    brna.def_property_ui_text(prop, "Active Point", "Active point of masking layer");
}

fn rna_def_maskSplinePoints(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    srna = brna.def_struct("MaskSplinePoints", None);
    brna.def_struct_sdna(srna, "MaskSpline");
    brna.def_struct_ui_text(srna, "Mask Spline Points", "Collection of masking spline points");
    func = brna.def_function(srna, "add", Some("rna_MaskSpline_points_add"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Add a number of point to this spline");
    parm = brna.def_int(func, "count", 1, 0, INT_MAX, "Number", "Number of points to add to the spline", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "remove", Some("rna_MaskSpline_point_remove"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Remove a point from a spline");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "point", "MaskSplinePoint", "", "The point to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_maskSpline(brna: &mut BlenderRna) {
    static spline_interpolation_items: &[EnumPropertyItem] = &[
        item(MASK_SPLINE_INTERP_LINEAR, "LINEAR", 0, "Linear", ""),
        item(MASK_SPLINE_INTERP_EASE, "EASE", 0, "Ease", ""),
    ];
    static spline_offset_mode_items: &[EnumPropertyItem] = &[
        item(MASK_SPLINE_OFFSET_EVEN, "EVEN", 0, "Even", "Calculate even feather offset"),
        item(MASK_SPLINE_OFFSET_SMOOTH, "SMOOTH", 0, "Smooth", "Calculate feather offset as a second curve"),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    rna_def_maskSplinePoint(brna);
    srna = brna.def_struct("MaskSpline", None);
    brna.def_struct_ui_text(srna, "Mask spline", "Single spline used for defining mask shape");
    prop = brna.def_property(srna, "offset_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("offset_mode"));
    brna.def_property_enum_items(prop, spline_offset_mode_items);
    brna.def_property_ui_text(prop, "Feather Offset", "The method used for calculating the feather offset");
    brna.def_property_translation_context(prop, Some("Mask"));
    brna.def_property_update(prop, 0, Some("rna_Mask_update_data"));
    prop = brna.def_property(srna, "weight_interpolation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("weight_interp"));
    brna.def_property_enum_items(prop, spline_interpolation_items);
    brna.def_property_ui_text(prop, "Weight Interpolation", "The type of weight interpolation for spline");
    brna.def_property_update(prop, 0, Some("rna_Mask_update_data"));
    prop = brna.def_property(srna, "use_cyclic", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MASK_SPLINE_CYCLIC as i64);
    brna.def_property_ui_text(prop, "Cyclic", "Make this spline a closed loop");
    brna.def_property_update(prop, NC_MASK | NA_EDITED, Some("rna_Mask_update_data"));
    prop = brna.def_property(srna, "use_fill", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), MASK_SPLINE_NOFILL as i64);
    brna.def_property_ui_text(prop, "Fill", "Make this spline filled");
    brna.def_property_translation_context(prop, Some("Mask"));
    brna.def_property_update(prop, NC_MASK | NA_EDITED, Some("rna_Mask_update_data"));
    prop = brna.def_property(srna, "use_self_intersection_check", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MASK_SPLINE_NOINTERSECT as i64);
    brna.def_property_ui_text(prop, "Self Intersection Check", "Prevent feather from self-intersections");
    brna.def_property_update(prop, NC_MASK | NA_EDITED, Some("rna_Mask_update_data"));
    prop = brna.def_property(srna, "points", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "MaskSplinePoint");
    brna.def_property_collection_sdna(prop, None, Some("points"), Some("tot_point"));
    brna.def_property_ui_text(prop, "Points", "Collection of points");
    brna.def_property_srna(prop, "MaskSplinePoints");
}

fn rna_def_mask_layer(brna: &mut BlenderRna) {
    static masklay_blend_mode_items: &[EnumPropertyItem] = &[
        item(MASK_BLEND_MERGE_ADD, "MERGE_ADD", 0, "Merge Add", ""),
        item(MASK_BLEND_MERGE_SUBTRACT, "MERGE_SUBTRACT", 0, "Merge Subtract", ""),
        item(MASK_BLEND_ADD, "ADD", 0, "Add", ""),
        item(MASK_BLEND_SUBTRACT, "SUBTRACT", 0, "Subtract", ""),
        item(MASK_BLEND_LIGHTEN, "LIGHTEN", 0, "Lighten", ""),
        item(MASK_BLEND_DARKEN, "DARKEN", 0, "Darken", ""),
        item(MASK_BLEND_MUL, "MUL", 0, "Multiply", ""),
        item(MASK_BLEND_REPLACE, "REPLACE", 0, "Replace", ""),
        item(MASK_BLEND_DIFFERENCE, "DIFFERENCE", 0, "Difference", ""),
    ];
    static fill_solver_items: &[EnumPropertyItem] = &[
        item(MASK_FILL_SOLVER_SWEEP_LINE, "SWEEP_LINE", 0, "Sweep Line", "Fast without support for self-intersection"),
        item(MASK_FILL_SOLVER_CDT, "CDT", 0, "Delaunay", "Constrained Delaunay Triangulation (CDT), robust with support for self-intersections"),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    rna_def_maskSpline(brna);
    rna_def_mask_splines(brna);
    rna_def_maskSplinePoints(brna);
    srna = brna.def_struct("MaskLayer", None);
    brna.def_struct_ui_text(srna, "Mask Layer", "Single layer used for masking pixels");
    brna.def_struct_path_func(srna, Some("rna_MaskLayer_path"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "Unique name of layer");
    brna.def_property_string_funcs(prop, None, None, Some("rna_MaskLayer_name_set"));
    brna.def_property_string_maxlength(prop, MAX_ID_NAME - 2);
    brna.def_property_update(prop, 0, Some("rna_Mask_update_data"));
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "splines", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_MaskLayer_splines_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.def_property_struct_type(prop, "MaskSpline");
    brna.def_property_ui_text(prop, "Splines", "Collection of splines which defines this layer");
    brna.def_property_srna(prop, "MaskSplines");
    prop = brna.def_property(srna, "hide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("visibility_flag"), MASK_HIDE_VIEW as i64);
    brna.def_property_ui_text(prop, "Restrict View", "Restrict visibility in the viewport");
    brna.def_property_ui_icon(prop, ICON_RESTRICT_VIEW_OFF, -1);
    brna.def_property_update(prop, NC_MASK | ND_DRAW, None);
    prop = brna.def_property(srna, "hide_select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("visibility_flag"), MASK_HIDE_SELECT as i64);
    brna.def_property_ui_text(prop, "Restrict Select", "Restrict selection in the viewport");
    brna.def_property_ui_icon(prop, ICON_RESTRICT_SELECT_OFF, -1);
    brna.def_property_update(prop, NC_MASK | ND_DRAW, None);
    prop = brna.def_property(srna, "hide_render", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("visibility_flag"), MASK_HIDE_RENDER as i64);
    brna.def_property_ui_text(prop, "Restrict Render", "Restrict renderability");
    brna.def_property_ui_icon(prop, ICON_RESTRICT_RENDER_OFF, -1);
    brna.def_property_update(prop, NC_MASK | NA_EDITED, None);
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MASK_LAYERFLAG_SELECT as i64);
    brna.def_property_ui_text(prop, "Select", "Layer is selected for editing in the Dope Sheet");
    prop = brna.def_property(srna, "alpha", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("alpha"));
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Opacity", "Render Opacity");
    brna.def_property_update(prop, NC_MASK | NA_EDITED, None);
    prop = brna.def_property(srna, "blend", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("blend"));
    brna.def_property_enum_items(prop, masklay_blend_mode_items);
    brna.def_property_ui_text(prop, "Blend", "Method of blending mask layers");
    brna.def_property_update(prop, 0, Some("rna_Mask_update_data"));
    brna.def_property_update(prop, NC_MASK | NA_EDITED, None);
    prop = brna.def_property(srna, "invert", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("blend_flag"), MASK_BLENDFLAG_INVERT as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert the mask black/white");
    brna.def_property_update(prop, NC_MASK | NA_EDITED, None);
    prop = brna.def_property(srna, "falloff", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("falloff"));
    brna.def_property_enum_items(prop, rna_enum_proportional_falloff_curve_only_items);
    brna.def_property_ui_text(prop, "Falloff", "Falloff type of the feather");
    brna.def_property_translation_context(prop, Some("Curve"));
    brna.def_property_update(prop, NC_MASK | NA_EDITED, None);
    prop = brna.def_property(srna, "fill_solver", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("fill_solver"));
    brna.def_property_enum_items(prop, fill_solver_items);
    brna.def_property_ui_text(prop, "Fill Solver", "Triangulation solver for filling 2D curves");
    brna.def_property_update(prop, NC_MASK | ND_DRAW, None);
    prop = brna.def_property(srna, "use_fill_holes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), MASK_LAYERFLAG_FILL_DISCRETE as i64);
    brna.def_property_ui_text(prop, "Calculate Holes", "Calculate holes when filling overlapping curves");
    brna.def_property_update(prop, NC_MASK | NA_EDITED, None);
    prop = brna.def_property(srna, "use_fill_overlap", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), -128);
    brna.def_property_ui_text(prop, "Calculate Overlap", "Calculate self intersections and overlap before filling (only for the sweep-line solver)");
    brna.def_property_update(prop, NC_MASK | NA_EDITED, None);
}

fn rna_def_masklayers(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "MaskLayers");
    srna = brna.def_struct("MaskLayers", None);
    brna.def_struct_sdna(srna, "Mask");
    brna.def_struct_ui_text(srna, "Mask Layers", "Collection of layers used by mask");
    func = brna.def_function(srna, "new", Some("rna_Mask_layers_new"));
    brna.def_function_ui_description(func, "Add layer to this mask");
    brna.def_string(func, "name", None, 0, "Name", "Name of new layer");
    parm = brna.def_pointer(func, "layer", "MaskLayer", "", "New mask layer");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Mask_layers_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove layer from this mask");
    parm = brna.def_pointer(func, "layer", "MaskLayer", "", "Shape to be removed");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "clear", Some("rna_Mask_layers_clear"));
    brna.def_function_ui_description(func, "Remove all mask layers");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MaskLayer");
    brna.def_property_pointer_funcs(prop, Some("rna_Mask_layer_active_get"), Some("rna_Mask_layer_active_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_UNLINK);
    brna.def_property_ui_text(prop, "Active Shape", "Active layer in this mask");
}

fn rna_def_mask(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    rna_def_mask_layer(brna);
    srna = brna.def_struct("Mask", Some("ID"));
    brna.def_struct_ui_text(srna, "Mask", "Mask data-block defining mask for compositing");
    brna.def_struct_ui_icon(srna, ICON_MOD_MASK);
    prop = brna.def_property(srna, "layers", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_Mask_layers_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.def_property_struct_type(prop, "MaskLayer");
    brna.def_property_ui_text(prop, "Layers", "Collection of layers which defines this mask");
    rna_def_masklayers(brna, prop);
    prop = brna.def_property(srna, "active_layer_index", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("masklay_act"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, Some("rna_Mask_layer_active_index_get"), Some("rna_Mask_layer_active_index_set"), Some("rna_Mask_layer_active_index_range"));
    brna.def_property_ui_text(prop, "Active Shape Index", "Index of active layer in list of all mask's layers");
    brna.def_property_update(prop, NC_MASK | ND_DRAW, None);
    prop = brna.def_property(srna, "frame_start", PROP_INT, PROP_TIME);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_sdna(prop, None, Some("sfra"));
    brna.def_property_int_funcs(prop, None, Some("rna_Mask_start_frame_set"), None);
    brna.def_property_range(prop, MINFRAME as f64, MAXFRAME as f64);
    brna.def_property_ui_text(prop, "Start Frame", "First frame of the mask (used for sequencer)");
    brna.def_property_update(prop, NC_MASK | ND_DRAW, None);
    prop = brna.def_property(srna, "frame_end", PROP_INT, PROP_TIME);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_sdna(prop, None, Some("efra"));
    brna.def_property_int_funcs(prop, None, Some("rna_Mask_end_frame_set"), None);
    brna.def_property_range(prop, MINFRAME as f64, MAXFRAME as f64);
    brna.def_property_ui_text(prop, "End Frame", "Final frame of the mask (used for sequencer)");
    brna.def_property_update(prop, NC_MASK | ND_DRAW, None);
    rna_def_animdata_common(brna, srna);
}

pub fn def_mask(brna: &mut BlenderRna) {
    rna_def_maskParent(brna);
    rna_def_mask(brna);
}
