// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_color.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_color_space_convert_default_items: &[EnumPropertyItem] = &[
    item(0, "NONE", 0, "None", "Do not perform any color transform on load, treat colors as in scene linear space already"),
];

pub static rna_enum_color_space_interop_id_default_items: &[EnumPropertyItem] = &[
    item(-1, "NONE", 0, "None", "The color space has no interop ID"),
];

fn rna_def_curvemappoint(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_handle_type_items: &[EnumPropertyItem] = &[
        item(0, "AUTO", 0, "Auto Handle", ""),
        item(CUMA_HANDLE_AUTO_ANIM, "AUTO_CLAMPED", 0, "Auto-Clamped Handle", ""),
        item(CUMA_HANDLE_VECTOR, "VECTOR", 0, "Vector Handle", ""),
    ];
    srna = brna.def_struct("CurveMapPoint", None);
    brna.def_struct_ui_text(srna, "CurveMapPoint", "Point of a curve used for a curve mapping");
    prop = brna.def_property(srna, "location", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("x"));
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "Location", "X/Y coordinates of the curve point");
    prop = brna.def_property(srna, "handle_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, prop_handle_type_items);
    brna.def_property_ui_text(prop, "Handle Type", "Curve interpolation at this point: Bézier or vector");
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CUMA_SELECT as i64);
    brna.def_property_ui_text(prop, "Select", "Selection state of the curve point");
}

fn rna_def_curvemap_points_api(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut parm: PropId;
    let mut func: FuncId;
    brna.def_property_srna(cprop, "CurveMapPoints");
    srna = brna.def_struct("CurveMapPoints", None);
    brna.def_struct_sdna(srna, "CurveMap");
    brna.def_struct_ui_text(srna, "Curve Map Point", "Collection of Curve Map Points");
    func = brna.def_function(srna, "new", Some("BKE_curvemap_insert"));
    brna.def_function_ui_description(func, "Add point to CurveMap");
    parm = brna.def_float(func, "position", 0.0, -f32::MAX, f32::MAX, "Position", "Position to add point", -f32::MAX, f32::MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float(func, "value", 0.0, -f32::MAX, f32::MAX, "Value", "Value of point", -f32::MAX, f32::MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "point", "CurveMapPoint", "", "New point");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_CurveMap_remove_point"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Delete point from CurveMap");
    parm = brna.def_pointer(func, "point", "CurveMapPoint", "", "PointElement to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_curvemap(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("CurveMap", None);
    brna.def_struct_ui_text(srna, "CurveMap", "Curve in a curve mapping");
    prop = brna.def_property(srna, "points", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("curve"), Some("totpoint"));
    brna.def_property_struct_type(prop, "CurveMapPoint");
    brna.def_property_ui_text(prop, "Points", "");
    rna_def_curvemap_points_api(brna, prop);
}

fn rna_def_curvemapping(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut parm: PropId;
    let mut func: FuncId;
    static tone_items: &[EnumPropertyItem] = &[
        item(CURVE_TONE_STANDARD, "STANDARD", 0, "Standard", "Combined curve is applied to each channel individually, which may result in a change of hue"),
        item(CURVE_TONE_FILMLIKE, "FILMLIKE", 0, "Filmlike", "Keeps the hue constant"),
    ];
    static prop_extend_items: &[EnumPropertyItem] = &[
        item(0, "HORIZONTAL", 0, "Horizontal", ""),
        item(CUMA_EXTEND_EXTRAPOLATE, "EXTRAPOLATED", 0, "Extrapolated", ""),
    ];
    srna = brna.def_struct("CurveMapping", None);
    brna.def_struct_ui_text(srna, "CurveMapping", "Curve mapping to map color, vector and scalar values to other values using a user defined curve");
    prop = brna.def_property(srna, "tone", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("tone"));
    brna.def_property_enum_items(prop, tone_items);
    brna.def_property_ui_text(prop, "Tone", "Tone of the curve");
    brna.def_property_update(prop, 0, Some("rna_CurveMapping_tone_update"));
    prop = brna.def_property(srna, "use_clip", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CUMA_DO_CLIP as i64);
    brna.def_property_ui_text(prop, "Clip", "Force the curve view to fit a defined boundary");
    brna.def_property_boolean_funcs(prop, None, Some("rna_CurveMapping_clip_set"));
    prop = brna.def_property(srna, "clip_min_x", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("clipr.xmin"));
    brna.def_property_range(prop, -100.0, 100.0);
    brna.def_property_ui_text(prop, "Clip Min X", "");
    brna.def_property_float_funcs(prop, None, None, Some("rna_CurveMapping_clipminx_range"));
    prop = brna.def_property(srna, "clip_min_y", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("clipr.ymin"));
    brna.def_property_range(prop, -100.0, 100.0);
    brna.def_property_ui_text(prop, "Clip Min Y", "");
    brna.def_property_float_funcs(prop, None, None, Some("rna_CurveMapping_clipminy_range"));
    prop = brna.def_property(srna, "clip_max_x", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("clipr.xmax"));
    brna.def_property_range(prop, -100.0, 100.0);
    brna.def_property_ui_text(prop, "Clip Max X", "");
    brna.def_property_float_funcs(prop, None, None, Some("rna_CurveMapping_clipmaxx_range"));
    prop = brna.def_property(srna, "clip_max_y", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("clipr.ymax"));
    brna.def_property_range(prop, -100.0, 100.0);
    brna.def_property_ui_text(prop, "Clip Max Y", "");
    brna.def_property_float_funcs(prop, None, None, Some("rna_CurveMapping_clipmaxy_range"));
    prop = brna.def_property(srna, "extend", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, prop_extend_items);
    brna.def_property_ui_text(prop, "Extend", "Extrapolate the curve or extend it horizontally");
    brna.def_property_translation_context(prop, Some("Curve"));
    brna.def_property_update(prop, 0, Some("rna_CurveMapping_extend_update"));
    prop = brna.def_property(srna, "curves", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_CurveMapping_curves_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_CurveMapping_curves_length"), None, None, None);
    brna.def_property_struct_type(prop, "CurveMap");
    brna.def_property_ui_text(prop, "Curves", "");
    prop = brna.def_property(srna, "black_level", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("black"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Black Level", "For RGB curves, the color that black is mapped to");
    brna.def_property_float_funcs(prop, None, Some("rna_CurveMapping_black_level_set"), None);
    prop = brna.def_property(srna, "white_level", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("white"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 1.0, 3);
    brna.def_property_ui_text(prop, "White Level", "For RGB curves, the color that white is mapped to");
    brna.def_property_float_funcs(prop, None, Some("rna_CurveMapping_white_level_set"), None);
    func = brna.def_function(srna, "update", Some("BKE_curvemapping_changed_all"));
    brna.def_function_ui_description(func, "Update curve mapping after making changes");
    func = brna.def_function(srna, "reset_view", Some("BKE_curvemapping_reset_view"));
    brna.def_function_ui_description(func, "Reset the curve mapping grid to its clipping size");
    func = brna.def_function(srna, "initialize", Some("rna_CurveMap_initialize"));
    brna.def_function_ui_description(func, "Initialize curve");
    func = brna.def_function(srna, "evaluate", Some("rna_CurveMapping_evaluateF"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Evaluate curve at given location");
    parm = brna.def_pointer(func, "curve", "CurveMap", "curve", "Curve to evaluate");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_float(func, "position", 0.0, -f32::MAX, f32::MAX, "Position", "Position to evaluate curve at", -f32::MAX, f32::MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float(func, "value", 0.0, -f32::MAX, f32::MAX, "Value", "Value of curve at given location", -f32::MAX, f32::MAX);
    brna.def_function_return(func, parm);
}

fn rna_def_color_ramp_element(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ColorRampElement", None);
    brna.def_struct_sdna(srna, "CBData");
    brna.def_struct_path_func(srna, Some("rna_ColorRampElement_path"));
    brna.def_struct_ui_text(srna, "Color Ramp Element", "Element defining a color at a position in the color ramp");
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("r"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Color", "Set color of selected color stop");
    brna.def_property_update(prop, 0, Some("rna_ColorRamp_update"));
    prop = brna.def_property(srna, "alpha", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("a"));
    brna.def_property_ui_text(prop, "Alpha", "Set alpha of selected color stop");
    brna.def_property_update(prop, 0, Some("rna_ColorRamp_update"));
    prop = brna.def_property(srna, "position", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("pos"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Position", "Set position of selected color stop");
    brna.def_property_update(prop, 0, Some("rna_ColorRamp_update"));
}

fn rna_def_color_ramp_element_api(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut parm: PropId;
    let mut func: FuncId;
    brna.def_property_srna(cprop, "ColorRampElements");
    srna = brna.def_struct("ColorRampElements", None);
    brna.def_struct_sdna(srna, "ColorBand");
    brna.def_struct_path_func(srna, Some("rna_ColorRampElement_path"));
    brna.def_struct_ui_text(srna, "Color Ramp Elements", "Collection of Color Ramp Elements");
    func = brna.def_function(srna, "new", Some("rna_ColorRampElement_new"));
    brna.def_function_ui_description(func, "Add element to Color Ramp");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_float(func, "position", 0.0, 0.0, 1.0, "Position", "Position to add element", 0.0, 1.0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "element", "ColorRampElement", "", "New element");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_ColorRampElement_remove"));
    brna.def_function_ui_description(func, "Delete element from Color Ramp");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "element", "ColorRampElement", "", "Element to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_color_ramp(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    static prop_interpolation_items: &[EnumPropertyItem] = &[
        item(COLBAND_INTERP_EASE, "EASE", 0, "Ease", ""),
        item(COLBAND_INTERP_CARDINAL, "CARDINAL", 0, "Cardinal", ""),
        item(COLBAND_INTERP_LINEAR, "LINEAR", 0, "Linear", ""),
        item(COLBAND_INTERP_B_SPLINE, "B_SPLINE", 0, "B-Spline", ""),
        item(COLBAND_INTERP_CONSTANT, "CONSTANT", 0, "Constant", ""),
    ];
    static prop_mode_items: &[EnumPropertyItem] = &[
        item(COLBAND_BLEND_RGB, "RGB", 0, "RGB", ""),
        item(COLBAND_BLEND_HSV, "HSV", 0, "HSV", ""),
        item(COLBAND_BLEND_HSL, "HSL", 0, "HSL", ""),
    ];
    static prop_hsv_items: &[EnumPropertyItem] = &[
        item(COLBAND_HUE_NEAR, "NEAR", 0, "Near", ""),
        item(COLBAND_HUE_FAR, "FAR", 0, "Far", ""),
        item(COLBAND_HUE_CW, "CW", 0, "Clockwise", ""),
        item(COLBAND_HUE_CCW, "CCW", 0, "Counter-Clockwise", ""),
    ];
    srna = brna.def_struct("ColorRamp", None);
    brna.def_struct_sdna(srna, "ColorBand");
    brna.def_struct_path_func(srna, Some("rna_ColorRamp_path"));
    brna.def_struct_ui_text(srna, "Color Ramp", "Color ramp mapping a scalar value to a color");
    prop = brna.def_property(srna, "elements", PROP_COLLECTION, PROP_COLOR);
    brna.def_property_collection_sdna(prop, None, Some("data"), Some("tot"));
    brna.def_property_struct_type(prop, "ColorRampElement");
    brna.def_property_ui_text(prop, "Elements", "");
    brna.def_property_update(prop, 0, Some("rna_ColorRamp_update"));
    rna_def_color_ramp_element_api(brna, prop);
    prop = brna.def_property(srna, "interpolation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("ipotype"));
    brna.def_property_enum_items(prop, prop_interpolation_items);
    brna.def_property_ui_text(prop, "Interpolation", "Set interpolation between color stops");
    brna.def_property_update(prop, 0, Some("rna_ColorRamp_update"));
    prop = brna.def_property(srna, "hue_interpolation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("ipotype_hue"));
    brna.def_property_enum_items(prop, prop_hsv_items);
    brna.def_property_ui_text(prop, "Color Interpolation", "Set color interpolation");
    brna.def_property_update(prop, 0, Some("rna_ColorRamp_update"));
    prop = brna.def_property(srna, "color_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("color_mode"));
    brna.def_property_enum_items(prop, prop_mode_items);
    brna.def_property_ui_text(prop, "Color Mode", "Set color mode to use for interpolation");
    brna.def_property_update(prop, 0, Some("rna_ColorRamp_update"));
    func = brna.def_function(srna, "evaluate", Some("rna_ColorRamp_eval"));
    brna.def_function_ui_description(func, "Evaluate Color Ramp");
    parm = brna.def_float(func, "position", 1.0, 0.0, 1.0, "Position", "Evaluate Color Ramp at position", 0.0, 1.0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float_color(func, "color", 4, NO_FLOATS, -f32::MAX, f32::MAX, "Color", "Color at given position", -f32::MAX, f32::MAX);
    brna.def_parameter_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_function_output(func, parm);
}

fn rna_def_histogram(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_mode_items: &[EnumPropertyItem] = &[
        item(HISTO_MODE_LUMA, "LUMA", 0, "Luma", "Luma"),
        item(HISTO_MODE_RGB, "RGB", 0, "RGB", "Red Green Blue"),
        item(HISTO_MODE_R, "R", 0, "R", "Red"),
        item(HISTO_MODE_G, "G", 0, "G", "Green"),
        item(HISTO_MODE_B, "B", 0, "B", "Blue"),
        item(HISTO_MODE_ALPHA, "A", 0, "A", "Alpha"),
    ];
    srna = brna.def_struct("Histogram", None);
    brna.def_struct_ui_text(srna, "Histogram", "Statistical view of the levels of color in an image");
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, prop_mode_items);
    brna.def_property_ui_text(prop, "Mode", "Channels to display in the histogram");
    brna.def_property_translation_context(prop, Some("Color"));
    prop = brna.def_property(srna, "show_line", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), HISTO_FLAG_LINE as i64);
    brna.def_property_ui_text(prop, "Show Line", "Display lines rather than filled shapes");
    brna.def_property_ui_icon(prop, ICON_GRAPH, 0);
}

fn rna_def_scopes(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_wavefrm_mode_items: &[EnumPropertyItem] = &[
        item(SCOPES_WAVEFRM_LUMA, "LUMA", ICON_COLOR, "Luma", ""),
        item(SCOPES_WAVEFRM_RGB_PARADE, "PARADE", ICON_COLOR, "Parade", ""),
        item(SCOPES_WAVEFRM_YCC_601, "YCBCR601", ICON_COLOR, "YCbCr (ITU 601)", ""),
        item(SCOPES_WAVEFRM_YCC_709, "YCBCR709", ICON_COLOR, "YCbCr (ITU 709)", ""),
        item(SCOPES_WAVEFRM_YCC_JPEG, "YCBCRJPG", ICON_COLOR, "YCbCr (JPEG)", ""),
        item(SCOPES_WAVEFRM_RGB, "RGB", ICON_COLOR, "Red Green Blue", ""),
    ];
    static prop_vecscope_mode_items: &[EnumPropertyItem] = &[
        item(SCOPES_VECSCOPE_LUMA, "LUMA", ICON_COLOR, "Luma", ""),
        item(SCOPES_VECSCOPE_RGB, "RGB", ICON_COLOR, "Red Green Blue", ""),
    ];
    srna = brna.def_struct("Scopes", None);
    brna.def_struct_ui_text(srna, "Scopes", "Scopes for statistical view of an image");
    prop = brna.def_property(srna, "use_full_resolution", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, Some("Scopes"), Some("sample_full"), 1);
    brna.def_property_ui_text(prop, "Full Sample", "Sample every pixel of the image");
    brna.def_property_update(prop, 0, Some("rna_Scopes_update"));
    prop = brna.def_property(srna, "accuracy", PROP_FLOAT, PROP_PERCENTAGE);
    brna.def_property_float_sdna(prop, Some("Scopes"), Some("accuracy"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_range(prop, 0.0, 100.0, 10.0, 1);
    brna.def_property_ui_text(prop, "Accuracy", "Proportion of original image source pixel lines to sample");
    brna.def_property_update(prop, 0, Some("rna_Scopes_update"));
    prop = brna.def_property(srna, "histogram", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, Some("Scopes"), Some("hist"));
    brna.def_property_struct_type(prop, "Histogram");
    brna.def_property_ui_text(prop, "Histogram", "Histogram for viewing image statistics");
    prop = brna.def_property(srna, "waveform_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, Some("Scopes"), Some("wavefrm_mode"));
    brna.def_property_enum_items(prop, prop_wavefrm_mode_items);
    brna.def_property_ui_text(prop, "Waveform Mode", "");
    brna.def_property_update(prop, 0, Some("rna_Scopes_update"));
    prop = brna.def_property(srna, "waveform_alpha", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, Some("Scopes"), Some("wavefrm_alpha"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Waveform Opacity", "Opacity of the points");
    prop = brna.def_property(srna, "vectorscope_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, Some("Scopes"), Some("vecscope_mode"));
    brna.def_property_enum_items(prop, prop_vecscope_mode_items);
    brna.def_property_ui_text(prop, "Vectorscope Mode", "");
    brna.def_property_update(prop, 0, Some("rna_Scopes_update"));
    prop = brna.def_property(srna, "vectorscope_alpha", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, Some("Scopes"), Some("vecscope_alpha"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Vectorscope Opacity", "Opacity of the points");
}

fn rna_def_colormanage(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static display_device_items: &[EnumPropertyItem] = &[
        item(0, "NONE", 0, "None", ""),
    ];
    static emulation_items: &[EnumPropertyItem] = &[
        item(COLORMANAGE_DISPLAY_EMULATION_OFF, "OFF", 0, "Off", "Directly output image as produced by OpenColorIO. This is not correct in general, but may be used when the system configuration and actual display device is known to match the chosen display"),
        item(COLORMANAGE_DISPLAY_EMULATION_AUTO, "AUTO", 0, "Automatic", "Display images consistent with most other applications, to preview images and video for export. A best effort is made to emulate the chosen display on the actual display device."),
    ];
    static look_items: &[EnumPropertyItem] = &[
        item(0, "NONE", 0, "None", "Do not modify image in an artistic manner"),
    ];
    static view_transform_items: &[EnumPropertyItem] = &[
        item(0, "NONE", 0, "None", "Do not perform any color transform on display, use old non-color managed technique for display"),
    ];
    srna = brna.def_struct("ColorManagedDisplaySettings", None);
    brna.def_struct_path_func(srna, Some("rna_ColorManagedDisplaySettings_path"));
    brna.def_struct_ui_text(srna, "ColorManagedDisplaySettings", "Color management specific to display device");
    prop = brna.def_property(srna, "display_device", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, display_device_items);
    brna.def_property_enum_funcs(prop, Some("rna_ColorManagedDisplaySettings_display_device_get"), Some("rna_ColorManagedDisplaySettings_display_device_set"), Some("rna_ColorManagedDisplaySettings_display_device_itemf"));
    brna.def_property_ui_text(prop, "Display", "Display name. For viewing, this is the display device that will be emulated by limiting the gamut and HDR colors. For image and video output, this is the display space used for writing.");
    brna.def_property_translation_context(prop, Some("Color Management"));
    brna.def_property_update(prop, NC_WINDOW, Some("rna_ColorManagedDisplaySettings_display_device_update"));
    prop = brna.def_property(srna, "emulation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, emulation_items);
    brna.def_property_ui_text(prop, "Display Emulation", "Control how images in the chosen display are mapped to the physical display");
    brna.def_property_update(prop, NC_WINDOW, Some("rna_ColorManagedDisplaySettings_display_device_update"));
    srna = brna.def_struct("ColorManagedViewSettings", None);
    brna.def_struct_path_func(srna, Some("rna_ColorManagedViewSettings_path"));
    brna.def_struct_ui_text(srna, "ColorManagedViewSettings", "Color management settings used for displaying images on the display");
    prop = brna.def_property(srna, "look", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, look_items);
    brna.def_property_enum_funcs(prop, Some("rna_ColorManagedViewSettings_look_get"), Some("rna_ColorManagedViewSettings_look_set"), Some("rna_ColorManagedViewSettings_look_itemf"));
    brna.def_property_ui_text(prop, "Look", "Additional transform applied before view transform for artistic needs");
    brna.def_property_translation_context(prop, Some("Color Management"));
    brna.def_property_update(prop, NC_WINDOW, Some("rna_ColorManagement_update"));
    prop = brna.def_property(srna, "view_transform", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, view_transform_items);
    brna.def_property_enum_funcs(prop, Some("rna_ColorManagedViewSettings_view_transform_get"), Some("rna_ColorManagedViewSettings_view_transform_set"), Some("rna_ColorManagedViewSettings_view_transform_itemf"));
    brna.def_property_ui_text(prop, "View", "View used when converting image to a display space");
    brna.def_property_translation_context(prop, Some("Color Management"));
    brna.def_property_update(prop, NC_WINDOW, Some("rna_ColorManagement_update"));
    prop = brna.def_property(srna, "exposure", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("exposure"));
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, -32.0, 32.0);
    brna.def_property_ui_range(prop, -10.0, 10.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Exposure", "Exposure (stops) applied before display transform, multiplying by 2^exposure");
    brna.def_property_update(prop, NC_WINDOW, Some("rna_ColorManagement_update"));
    brna.def_property_editable_func(prop, Some("rna_ViewSettings_only_view_look_editable"));
    prop = brna.def_property(srna, "gamma", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("gamma"));
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_range(prop, 0.0, 5.0);
    brna.def_property_ui_text(prop, "Gamma", "Additional gamma encoding after display transform, for output with custom gamma");
    brna.def_property_update(prop, NC_WINDOW, Some("rna_ColorManagement_update"));
    brna.def_property_editable_func(prop, Some("rna_ViewSettings_only_view_look_editable"));
    prop = brna.def_property(srna, "curve_mapping", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_mapping"));
    brna.def_property_ui_text(prop, "Curve", "Color curve mapping applied before display transform");
    brna.def_property_update(prop, NC_WINDOW, Some("rna_ColorManagement_update"));
    prop = brna.def_property(srna, "use_curve_mapping", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), COLORMANAGE_VIEW_USE_CURVES as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_ColorManagedViewSettings_use_curves_set"));
    brna.def_property_ui_text(prop, "Use Curves", "Use RGB curved for pre-display transformation");
    brna.def_property_update(prop, NC_WINDOW, Some("rna_ColorManagement_update"));
    brna.def_property_editable_func(prop, Some("rna_ViewSettings_only_view_look_editable"));
    prop = brna.def_property(srna, "use_white_balance", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), COLORMANAGE_VIEW_USE_WHITE_BALANCE as i64);
    brna.def_property_ui_text(prop, "Use White Balance", "Perform chromatic adaption from a different white point");
    brna.def_property_update(prop, NC_WINDOW, Some("rna_ColorManagement_update"));
    brna.def_property_editable_func(prop, Some("rna_ViewSettings_only_view_look_editable"));
    prop = brna.def_property(srna, "white_balance_temperature", PROP_FLOAT, PROP_COLOR_TEMPERATURE);
    brna.def_property_float_sdna(prop, None, Some("temperature"));
    brna.def_property_float_default(prop, 6500.0);
    brna.def_property_range(prop, 1800.0, 100000.0);
    brna.def_property_ui_range(prop, 2000.0, 11000.0, 100.0, 0);
    brna.def_property_ui_text(prop, "Temperature", "Color temperature of the scene's white point");
    brna.def_property_update(prop, NC_WINDOW, Some("rna_ColorManagement_update"));
    brna.def_property_editable_func(prop, Some("rna_ViewSettings_only_view_look_editable"));
    prop = brna.def_property(srna, "white_balance_tint", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("tint"));
    brna.def_property_float_default(prop, 10.0);
    brna.def_property_range(prop, -500.0, 500.0);
    brna.def_property_ui_range(prop, -150.0, 150.0, 1.0, 1);
    brna.def_property_ui_text(prop, "Tint", "Color tint of the scene's white point (the default of 10 matches daylight)");
    brna.def_property_update(prop, NC_WINDOW, Some("rna_ColorManagement_update"));
    brna.def_property_editable_func(prop, Some("rna_ViewSettings_only_view_look_editable"));
    prop = brna.def_property(srna, "white_balance_whitepoint", PROP_FLOAT, PROP_COLOR);
    brna.def_property_array(prop, 3);
    brna.def_property_float_funcs(prop, Some("rna_ColorManagedViewSettings_whitepoint_get"), Some("rna_ColorManagedViewSettings_whitepoint_set"), None);
    brna.def_property_ui_text(prop, "White Point", "The color which gets mapped to white (automatically converted to/from temperature and tint)");
    brna.def_property_update(prop, NC_WINDOW, Some("rna_ColorManagement_update"));
    brna.def_property_editable_func(prop, Some("rna_ViewSettings_only_view_look_editable"));
    prop = brna.def_property(srna, "is_hdr", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Is HDR", "The display and view transform supports high dynamic range colors");
    brna.def_property_boolean_funcs(prop, Some("rna_ColorManagedViewSettings_is_hdr_get"), None);
    prop = brna.def_property(srna, "support_emulation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Support Emulation", "The display and view transform supports automatic emulation for another display device, using the display color spaces mechanism in OpenColorIO v2 configurations");
    brna.def_property_boolean_funcs(prop, Some("rna_ColorManagedViewSettings_support_emulation_get"), None);
    srna = brna.def_struct("ColorManagedInputColorspaceSettings", None);
    brna.def_struct_path_func(srna, Some("rna_ColorManagedInputColorspaceSettings_path"));
    brna.def_struct_ui_text(srna, "ColorManagedInputColorspaceSettings", "Input color space settings");
    prop = brna.def_property(srna, "name", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_ENUM_NO_CONTEXT);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, rna_enum_color_space_convert_default_items);
    brna.def_property_enum_funcs(prop, Some("rna_ColorManagedColorspaceSettings_colorspace_get"), Some("rna_ColorManagedColorspaceSettings_colorspace_set"), Some("rna_ColorManagedColorspaceSettings_colorspace_itemf"));
    brna.def_property_ui_text(prop, "Input Color Space", "Color space in the image file, to convert to and from when saving and loading the image");
    brna.def_property_translation_context(prop, Some("Color Management"));
    brna.def_property_update(prop, NC_WINDOW, Some("rna_ColorManagedColorspaceSettings_reload_update"));
    prop = brna.def_property(srna, "interop_id", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_ENUM_NO_CONTEXT);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, rna_enum_color_space_interop_id_default_items);
    brna.def_property_enum_funcs(prop, Some("rna_ColorManagedColorspaceSettings_interop_id_get"), Some("rna_ColorManagedColorspaceSettings_interop_id_set"), Some("rna_ColorManagedColorspaceSettings_interop_id_itemf"));
    brna.def_property_ui_text(prop, "Interop ID", "Identifier of the color space that works across OpenColorIO configurations, as defined by the ASWF Color Interop Forum");
    brna.def_property_update(prop, NC_WINDOW, Some("rna_ColorManagedColorspaceSettings_reload_update"));
    prop = brna.def_property(srna, "is_data", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_ColorManagedColorspaceSettings_is_data_get"), Some("rna_ColorManagedColorspaceSettings_is_data_set"));
    brna.def_property_ui_text(prop, "Is Data", "Treat image as non-color data without color management, like normal or displacement maps");
    brna.def_property_update(prop, NC_WINDOW, Some("rna_ColorManagedColorspaceSettings_reload_update"));
    srna = brna.def_struct("ColorManagedSequencerColorspaceSettings", None);
    brna.def_struct_path_func(srna, Some("rna_ColorManagedSequencerColorspaceSettings_path"));
    brna.def_struct_ui_text(srna, "ColorManagedSequencerColorspaceSettings", "Input color space settings");
    prop = brna.def_property(srna, "name", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_ENUM_NO_CONTEXT);
    brna.def_property_enum_items(prop, rna_enum_color_space_convert_default_items);
    brna.def_property_enum_funcs(prop, Some("rna_ColorManagedColorspaceSettings_colorspace_get"), Some("rna_ColorManagedColorspaceSettings_colorspace_set"), Some("rna_ColorManagedColorspaceSettings_colorspace_itemf"));
    brna.def_property_ui_text(prop, "Color Space", "Color space that the sequencer operates in");
    brna.def_property_translation_context(prop, Some("Color Management"));
    brna.def_property_update(prop, NC_WINDOW, Some("rna_ColorManagedColorspaceSettings_reload_update"));
    prop = brna.def_property(srna, "interop_id", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_ENUM_NO_CONTEXT);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, rna_enum_color_space_interop_id_default_items);
    brna.def_property_enum_funcs(prop, Some("rna_ColorManagedColorspaceSettings_interop_id_get"), Some("rna_ColorManagedColorspaceSettings_interop_id_set"), Some("rna_ColorManagedColorspaceSettings_interop_id_itemf"));
    brna.def_property_ui_text(prop, "Interop ID", "Identifier of the color space that works across OpenColorIO configurations, as defined by the ASWF Color Interop Forum");
    brna.def_property_update(prop, NC_WINDOW, Some("rna_ColorManagedColorspaceSettings_reload_update"));
}

pub fn def_color(brna: &mut BlenderRna) {
    rna_def_curvemappoint(brna);
    rna_def_curvemap(brna);
    rna_def_curvemapping(brna);
    rna_def_color_ramp_element(brna);
    rna_def_color_ramp(brna);
    rna_def_histogram(brna);
    rna_def_scopes(brna);
    rna_def_colormanage(brna);
}
