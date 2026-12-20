// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_curve.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub(crate) static beztriple_handle_type_items: &[EnumPropertyItem] = &[
    item(HD_FREE, "FREE", 0, "Free", ""),
    item(HD_VECT, "VECTOR", 0, "Vector", ""),
    item(HD_ALIGN, "ALIGNED", 0, "Aligned", ""),
    item(HD_AUTO, "AUTO", 0, "Auto", ""),
];

pub static rna_enum_keyframe_handle_type_items: &[EnumPropertyItem] = &[
    item(HD_FREE, "FREE", ICON_HANDLE_FREE, "Free", "Completely independent manually set handle"),
    item(HD_ALIGN, "ALIGNED", ICON_HANDLE_ALIGNED, "Aligned", "Manually set handle with rotation locked together with its pair"),
    item(HD_VECT, "VECTOR", ICON_HANDLE_VECTOR, "Vector", "Automatic handles that create straight lines"),
    item(HD_AUTO, "AUTO", ICON_HANDLE_AUTO, "Automatic", "Automatic handles that create smooth curves"),
    item(HD_AUTO_ANIM, "AUTO_CLAMPED", ICON_HANDLE_AUTOCLAMPED, "Auto Clamped", "Automatic handles that create smooth curves which only change direction at keyframes"),
];

pub static rna_enum_beztriple_interpolation_mode_items: &[EnumPropertyItem] = &[
    item(0, "", 0, "Interpolation", "Standard transitions between keyframes"),
    item(BEZT_IPO_CONST, "CONSTANT", ICON_IPO_CONSTANT, "Constant", "No interpolation, value of A gets held until B is encountered"),
    item(BEZT_IPO_LIN, "LINEAR", ICON_IPO_LINEAR, "Linear", "Straight-line interpolation between A and B (i.e. no ease in/out)"),
    item(BEZT_IPO_BEZ, "BEZIER", ICON_IPO_BEZIER, "Bézier", "Smooth interpolation between A and B, with some control over curve shape"),
    item(0, "", 0, "Easing (by strength)", "Predefined inertial transitions, useful for motion graphics (from least to most \"dramatic\")"),
    item(BEZT_IPO_SINE, "SINE", ICON_IPO_SINE, "Sinusoidal", "Sinusoidal easing (weakest, almost linear but with a slight curvature)"),
    item(BEZT_IPO_QUAD, "QUAD", ICON_IPO_QUAD, "Quadratic", "Quadratic easing"),
    item(BEZT_IPO_CUBIC, "CUBIC", ICON_IPO_CUBIC, "Cubic", "Cubic easing"),
    item(BEZT_IPO_QUART, "QUART", ICON_IPO_QUART, "Quartic", "Quartic easing"),
    item(BEZT_IPO_QUINT, "QUINT", ICON_IPO_QUINT, "Quintic", "Quintic easing"),
    item(BEZT_IPO_EXPO, "EXPO", ICON_IPO_EXPO, "Exponential", "Exponential easing (dramatic)"),
    item(BEZT_IPO_CIRC, "CIRC", ICON_IPO_CIRC, "Circular", "Circular easing (strongest and most dynamic)"),
    item(0, "", 0, "Dynamic Effects", "Simple physics-inspired easing effects"),
    item(BEZT_IPO_BACK, "BACK", ICON_IPO_BACK, "Back", "Cubic easing with overshoot and settle"),
    item(BEZT_IPO_BOUNCE, "BOUNCE", ICON_IPO_BOUNCE, "Bounce", "Exponentially decaying parabolic bounce, like when objects collide"),
    item(BEZT_IPO_ELASTIC, "ELASTIC", ICON_IPO_ELASTIC, "Elastic", "Exponentially decaying sine wave, like an elastic band"),
];

pub(crate) static curve_type_items: &[EnumPropertyItem] = &[
    item(CU_POLY, "POLY", 0, "Poly", ""),
    item(CU_BEZIER, "BEZIER", 0, "Bézier", ""),
    item(CU_NURBS, "NURBS", 0, "Ease", ""),
];

pub(crate) static curve3d_fill_mode_items: &[EnumPropertyItem] = &[
    item(0, "FULL", 0, "Full", ""),
    item(CU_BACK, "BACK", 0, "Back", ""),
    item(CU_FRONT, "FRONT", 0, "Front", ""),
    item(CU_FRONT | CU_BACK, "HALF", 0, "Half", ""),
];

pub(crate) static fill_solver_items: &[EnumPropertyItem] = &[
    item(CU_FILL_SOLVER_SWEEP_LINE, "SWEEP_LINE", 0, "Sweep Line", "Fast without support for self-intersection"),
    item(CU_FILL_SOLVER_CDT, "CDT", 0, "Delaunay", "Constrained Delaunay Triangulation (CDT), robust with support for self-intersections"),
];

pub(crate) static fill_rule_items: &[EnumPropertyItem] = &[
    item(CU_FILL_RULE_EVEN_ODD, "EVEN_ODD", 0, "Even-Odd", "Alternate inside/outside based on crossing count"),
    item(CU_FILL_RULE_NONZERO, "NONZERO", 0, "Non-Zero", "Overlapping curves with the same winding direction are filled as a union"),
];

fn rna_def_bpoint(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SplinePoint", None);
    brna.def_struct_sdna(srna, "BPoint");
    brna.def_struct_ui_text(srna, "SplinePoint", "Spline point without handles");
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("f1"), SELECT as i64);
    brna.def_property_ui_text(prop, "Select", "Selection status");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "hide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("hide"), 0);
    brna.def_property_ui_text(prop, "Hide", "Visibility status");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "co", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_float_sdna(prop, None, Some("vec"));
    brna.def_property_ui_text(prop, "Point", "Point coordinates");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "weight", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("vec[3]"));
    brna.def_property_ui_text(prop, "Weight", "NURBS weight");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "tilt", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_range(prop, -376.99112, tilt_limit as f64);
    brna.def_property_ui_range(prop, -376.99112, tilt_limit as f64, 10.0, 3);
    brna.def_property_ui_text(prop, "Tilt", "Tilt in 3D View");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "weight_softbody", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("weight"));
    brna.def_property_range(prop, 0.01, 100.0);
    brna.def_property_ui_text(prop, "Weight", "Softbody goal weight");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "radius", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("radius"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Bevel Radius", "Radius for beveling");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    brna.def_struct_path_func(srna, Some("rna_Curve_spline_point_path"));
}

fn rna_def_beztriple(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BezierSplinePoint", None);
    brna.def_struct_sdna(srna, "BezTriple");
    brna.def_struct_ui_text(srna, "Bézier Curve Point", "Bézier curve point with two handles");
    prop = brna.def_property(srna, "select_left_handle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("f1"), SELECT as i64);
    brna.def_property_ui_text(prop, "Handle 1 selected", "Handle 1 selection status");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "select_right_handle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("f3"), SELECT as i64);
    brna.def_property_ui_text(prop, "Handle 2 selected", "Handle 2 selection status");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "select_control_point", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("f2"), SELECT as i64);
    brna.def_property_ui_text(prop, "Control Point selected", "Control point selection status");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "hide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("hide"), 0);
    brna.def_property_ui_text(prop, "Hide", "Visibility status");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "handle_left_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("h1"));
    brna.def_property_enum_items(prop, beztriple_handle_type_items);
    brna.def_property_ui_text(prop, "Handle 1 Type", "Handle types");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_points"));
    prop = brna.def_property(srna, "handle_right_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("h2"));
    brna.def_property_enum_items(prop, beztriple_handle_type_items);
    brna.def_property_ui_text(prop, "Handle 2 Type", "Handle types");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_points"));
    prop = brna.def_property(srna, "handle_left", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_float_funcs(prop, Some("rna_BezTriple_handle1_get"), Some("rna_BezTriple_handle1_set"), None);
    brna.def_property_ui_text(prop, "Handle 1", "Coordinates of the first handle");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, 0, Some("rna_Curve_update_points"));
    prop = brna.def_property(srna, "co", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_float_funcs(prop, Some("rna_BezTriple_ctrlpoint_get"), Some("rna_BezTriple_ctrlpoint_set"), None);
    brna.def_property_ui_text(prop, "Control Point", "Coordinates of the control point");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, 0, Some("rna_Curve_update_points"));
    prop = brna.def_property(srna, "handle_right", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_float_funcs(prop, Some("rna_BezTriple_handle2_get"), Some("rna_BezTriple_handle2_set"), None);
    brna.def_property_ui_text(prop, "Handle 2", "Coordinates of the second handle");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, 0, Some("rna_Curve_update_points"));
    prop = brna.def_property(srna, "tilt", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_range(prop, -376.99112, tilt_limit as f64);
    brna.def_property_ui_range(prop, -376.99112, tilt_limit as f64, 10.0, 3);
    brna.def_property_ui_text(prop, "Tilt", "Tilt in 3D View");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "weight_softbody", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("weight"));
    brna.def_property_range(prop, 0.01, 100.0);
    brna.def_property_ui_text(prop, "Weight", "Softbody goal weight");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "radius", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("radius"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Bevel Radius", "Radius for beveling");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    brna.def_struct_path_func(srna, Some("rna_Curve_spline_point_path"));
}

fn rna_def_path(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "path_duration", PROP_INT, PROP_TIME);
    brna.def_property_int_sdna(prop, None, Some("pathlen"));
    brna.def_property_range(prop, 1.0, MAXFRAME as f64);
    brna.def_property_ui_text(prop, "Path Duration", "The number of frames that are needed to traverse the path, defining the maximum value for the 'Evaluation Time' setting");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "use_path", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CU_PATH as i64);
    brna.def_property_ui_text(prop, "Path", "Enable the curve to become a translation path");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "use_path_follow", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CU_FOLLOW as i64);
    brna.def_property_ui_text(prop, "Follow", "Make curve path children rotate along the path");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "use_path_clamp", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CU_PATH_CLAMP as i64);
    brna.def_property_ui_text(prop, "Clamp", "Clamp the curve path children so they cannot travel past the start/end point of the curve");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "use_stretch", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CU_STRETCH as i64);
    brna.def_property_ui_text(prop, "Stretch", "Option for curve-deform: make deformed child stretch along entire path");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "use_deform_bounds", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), CU_DEFORM_BOUNDS_OFF as i64);
    brna.def_property_ui_text(prop, "Bounds Clamp", "Option for curve-deform: Use the mesh bounds to clamp the deformation");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "use_radius", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CU_PATH_RADIUS as i64);
    brna.def_property_ui_text(prop, "Radius", "Option for paths and curve-deform: apply the curve radius to objects following it and to deformed objects");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
}

fn rna_def_nurbs(brna: &mut BlenderRna, _: StructId) {
}

fn rna_def_font(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    static prop_align_items: &[EnumPropertyItem] = &[
        item(CU_ALIGN_X_LEFT, "LEFT", ICON_ALIGN_LEFT, "Left", "Align text to the left"),
        item(CU_ALIGN_X_MIDDLE, "CENTER", ICON_ALIGN_CENTER, "Center", "Center text"),
        item(CU_ALIGN_X_RIGHT, "RIGHT", ICON_ALIGN_RIGHT, "Right", "Align text to the right"),
        item(CU_ALIGN_X_JUSTIFY, "JUSTIFY", ICON_ALIGN_JUSTIFY, "Justify", "Align to the left and the right"),
        item(CU_ALIGN_X_FLUSH, "FLUSH", ICON_ALIGN_FLUSH, "Flush", "Align to the left and the right, with equal character spacing"),
    ];
    static prop_align_y_items: &[EnumPropertyItem] = &[
        item(CU_ALIGN_Y_TOP, "TOP", ICON_ALIGN_TOP, "Top", "Align text to the top"),
        item(CU_ALIGN_Y_TOP_BASELINE, "TOP_BASELINE", ICON_ALIGN_TOP, "Top Baseline", "Align text to the top line's baseline"),
        item(CU_ALIGN_Y_CENTER, "CENTER", ICON_ALIGN_MIDDLE, "Middle", "Align text to the middle"),
        item(CU_ALIGN_Y_BOTTOM_BASELINE, "BOTTOM_BASELINE", ICON_ALIGN_BOTTOM, "Bottom Baseline", "Align text to the bottom line's baseline"),
        item(CU_ALIGN_Y_BOTTOM, "BOTTOM", ICON_ALIGN_BOTTOM, "Bottom", "Align text to the bottom"),
    ];
    static prop_overflow_items: &[EnumPropertyItem] = &[
        item(CU_OVERFLOW_NONE, "NONE", 0, "Overflow", "Let the text overflow outside the text boxes"),
        item(CU_OVERFLOW_SCALE, "SCALE", 0, "Scale to Fit", "Scale down the text to fit inside the text boxes"),
        item(CU_OVERFLOW_TRUNCATE, "TRUNCATE", 0, "Truncate", "Truncate the text that would go outside the text boxes"),
    ];
    prop = brna.def_property(srna, "align_x", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("spacemode"));
    brna.def_property_enum_items(prop, prop_align_items);
    brna.def_property_ui_text(prop, "Horizontal Alignment", "Text horizontal alignment from the object or text box center");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "align_y", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("align_y"));
    brna.def_property_enum_items(prop, prop_align_y_items);
    brna.def_property_ui_text(prop, "Vertical Alignment", "Text vertical alignment from the object center");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "overflow", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("overflow"));
    brna.def_property_enum_items(prop, prop_overflow_items);
    brna.def_property_enum_default(prop, CU_OVERFLOW_NONE);
    brna.def_property_ui_text(prop, "TextBox Overflow", "Handle the text behavior when it does not fit in the text boxes");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "size", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("fsize"));
    brna.def_property_range(prop, 0.0001, 10000.0);
    brna.def_property_ui_range(prop, 0.01, 10.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Font Size", "");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "small_caps_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("smallcaps_scale"));
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Small Caps", "Scale of small capitals");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "space_line", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("linedist"));
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_text(prop, "Distance between lines of text", "");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "space_word", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("wordspace"));
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_text(prop, "Spacing between words", "");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "space_character", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("spacing"));
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_text(prop, "Global spacing between characters", "");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "shear", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("shear"));
    brna.def_property_range(prop, -1.0, 1.0);
    brna.def_property_ui_text(prop, "Shear", "Italic angle of the characters");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "offset_x", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("xof"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -50.0, 50.0, 10.0, 3);
    brna.def_property_ui_text(prop, "X Offset", "Horizontal offset from the object origin");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "offset_y", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("yof"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -50.0, 50.0, 10.0, 3);
    brna.def_property_ui_text(prop, "Y Offset", "Vertical offset from the object origin");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "underline_position", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("ulpos"));
    brna.def_property_range(prop, -0.2, 0.8);
    brna.def_property_ui_text(prop, "Underline Position", "Vertical position of underline");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "underline_height", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("ulheight"));
    brna.def_property_range(prop, 0.0, 0.8);
    brna.def_property_ui_text(prop, "Underline Thickness", "");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "text_boxes", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("tb"), Some("totbox"));
    brna.def_property_struct_type(prop, "TextBox");
    brna.def_property_ui_text(prop, "TextBoxes", "");
    prop = brna.def_property(srna, "active_textbox", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("actbox"));
    brna.def_property_ui_text(prop, "Active Text Box", "");
    brna.def_property_int_funcs(prop, None, None, Some("rna_Curve_active_textbox_index_range"));
    prop = brna.def_property(srna, "family", PROP_STRING, PROP_NONE);
    brna.def_property_string_maxlength(prop, MAX_ID_NAME - 2);
    brna.def_property_ui_text(prop, "Object Font", "Use objects as font characters (give font objects a common name followed by the character they represent, eg. 'family-a', 'family-b', etc, set this setting to 'family-', and turn on Vertex Instancing)");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "body", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("str"));
    brna.def_property_ui_text(prop, "Body Text", "Content of this text object");
    brna.def_property_string_funcs(prop, Some("rna_Curve_body_get"), Some("rna_Curve_body_length"), Some("rna_Curve_body_set"));
    brna.def_property_string_maxlength(prop, 8192);
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "body_format", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("strinfo"), Some("len_char32"));
    brna.def_property_struct_type(prop, "TextCharacterFormat");
    brna.def_property_ui_text(prop, "Character Info", "Stores the style of each character");
    prop = brna.def_property(srna, "follow_curve", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("textoncurve"));
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Curve_otherObject_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Text on Curve", "Curve deforming text object");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_deps"));
    prop = brna.def_property(srna, "font", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("vfont"));
    brna.def_property_ui_text(prop, "Font", "");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "font_bold", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("vfontb"));
    brna.def_property_ui_text(prop, "Font Bold", "");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "font_italic", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("vfonti"));
    brna.def_property_ui_text(prop, "Font Italic", "");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "font_bold_italic", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("vfontbi"));
    brna.def_property_ui_text(prop, "Font Bold Italic", "");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "edit_format", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curinfo"));
    brna.def_property_ui_text(prop, "Edit Format", "Editing settings character formatting");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "use_fast_edit", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CU_FAST as i64);
    brna.def_property_ui_text(prop, "Fast Editing", "Don't fill polygons while editing");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "is_select_bold", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_TextCurve_is_select_bold_get"), None);
    brna.def_property_ui_text(prop, "Selected Bold", "Whether the selected text is bold");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "is_select_italic", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_TextCurve_is_select_italic_get"), None);
    brna.def_property_ui_text(prop, "Selected Italic", "Whether the selected text is italics");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "is_select_underline", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_TextCurve_is_select_underline_get"), None);
    brna.def_property_ui_text(prop, "Selected Underline", "Whether the selected text is underlined");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "is_select_smallcaps", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_TextCurve_is_select_smallcaps_get"), None);
    brna.def_property_ui_text(prop, "Selected Small Caps", "Whether the selected text is small caps");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "has_selection", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_TextCurve_has_selection_get"), None);
    brna.def_property_ui_text(prop, "Text Selected", "Whether there is any text selected");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
}

fn rna_def_textbox(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("TextBox", None);
    brna.def_struct_ui_text(srna, "Text Box", "Text bounding box for layout");
    prop = brna.def_property(srna, "x", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("x"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -50.0, 50.0, 10.0, 3);
    brna.def_property_ui_text(prop, "TextBox X Offset", "");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "y", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("y"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -50.0, 50.0, 10.0, 3);
    brna.def_property_ui_text(prop, "TextBox Y Offset", "");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "width", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("w"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 50.0, 10.0, 3);
    brna.def_property_ui_text(prop, "TextBox Width", "");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "height", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("h"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 50.0, 10.0, 3);
    brna.def_property_ui_text(prop, "TextBox Height", "");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    brna.def_struct_path_func(srna, Some("rna_TextBox_path"));
}

fn rna_def_charinfo(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("TextCharacterFormat", None);
    brna.def_struct_sdna(srna, "CharInfo");
    brna.def_struct_ui_text(srna, "Text Character Format", "Text character formatting settings");
    prop = brna.def_property(srna, "use_bold", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CU_CHINFO_BOLD as i64);
    brna.def_property_ui_text(prop, "Bold", "");
    brna.def_property_ui_icon(prop, ICON_BOLD, 0);
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "use_italic", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CU_CHINFO_ITALIC as i64);
    brna.def_property_ui_text(prop, "Italic", "");
    brna.def_property_ui_icon(prop, ICON_ITALIC, 0);
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "use_underline", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CU_CHINFO_UNDERLINE as i64);
    brna.def_property_ui_text(prop, "Underline", "");
    brna.def_property_ui_icon(prop, ICON_UNDERLINE, 0);
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "use_small_caps", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CU_CHINFO_SMALLCAPS as i64);
    brna.def_property_ui_text(prop, "Small Caps", "");
    brna.def_property_ui_icon(prop, ICON_SMALL_CAPS, 0);
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "material_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_ui_text(prop, "Material Index", "Material slot index of this character");
    brna.def_property_int_funcs(prop, Some("rna_ChariInfo_material_index_get"), Some("rna_ChariInfo_material_index_set"), Some("rna_Curve_material_index_range"));
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "kerning", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("kern"));
    brna.def_property_ui_text(prop, "Kerning", "Spacing between characters");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
}

fn rna_def_surface(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("SurfaceCurve", Some("Curve"));
    brna.def_struct_sdna(srna, "Curve");
    brna.def_struct_ui_text(srna, "Surface Curve", "Curve data-block used for storing surfaces");
    brna.def_struct_ui_icon(srna, ICON_SURFACE_DATA);
    rna_def_nurbs(brna, srna);
}

fn rna_def_text(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("TextCurve", Some("Curve"));
    brna.def_struct_sdna(srna, "Curve");
    brna.def_struct_ui_text(srna, "Text Curve", "Curve data-block used for storing text");
    brna.def_struct_ui_icon(srna, ICON_FONT_DATA);
    rna_def_font(brna, srna);
    rna_def_nurbs(brna, srna);
}

fn rna_def_curve_spline_points(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "SplinePoints");
    srna = brna.def_struct("SplinePoints", None);
    brna.def_struct_sdna(srna, "Nurb");
    brna.def_struct_ui_text(srna, "Spline Points", "Collection of spline points");
    func = brna.def_function(srna, "add", Some("rna_Curve_spline_points_add"));
    brna.def_function_ui_description(func, "Add a number of points to this spline");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    parm = brna.def_int(func, "count", 1, 0, INT_MAX, "Number", "Number of points to add to the spline", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_curve_spline_bezpoints(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "SplineBezierPoints");
    srna = brna.def_struct("SplineBezierPoints", None);
    brna.def_struct_sdna(srna, "Nurb");
    brna.def_struct_ui_text(srna, "Spline Bézier Points", "Collection of spline Bézier points");
    func = brna.def_function(srna, "add", Some("rna_Curve_spline_bezpoints_add"));
    brna.def_function_ui_description(func, "Add a number of points to this spline");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    parm = brna.def_int(func, "count", 1, 0, INT_MAX, "Number", "Number of points to add to the spline", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_curve_splines(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "CurveSplines");
    srna = brna.def_struct("CurveSplines", None);
    brna.def_struct_sdna(srna, "Curve");
    brna.def_struct_ui_text(srna, "Curve Splines", "Collection of curve splines");
    func = brna.def_function(srna, "new", Some("rna_Curve_spline_new"));
    brna.def_function_ui_description(func, "Add a new spline to the curve");
    parm = brna.def_enum(func, "type", curve_type_items, CU_POLY, "", "type for the new spline");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "spline", "Spline", "", "The newly created spline");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Curve_spline_remove"));
    brna.def_function_ui_description(func, "Remove a spline from a curve");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "spline", "Spline", "", "The spline to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "clear", Some("rna_Curve_spline_clear"));
    brna.def_function_ui_description(func, "Remove all splines from a curve");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Spline");
    brna.def_property_pointer_funcs(prop, Some("rna_Curve_active_spline_get"), Some("rna_Curve_active_spline_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Active Spline", "Active curve spline");
}

fn rna_def_curve(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static curve_twist_mode_items: &[EnumPropertyItem] = &[
        item(CU_TWIST_Z_UP, "Z_UP", 0, "Z-Up", "Use Z-Up axis to calculate the curve twist at each point"),
        item(CU_TWIST_MINIMUM, "MINIMUM", 0, "Minimum", "Use the least twist over the entire curve"),
        item(CU_TWIST_TANGENT, "TANGENT", 0, "Tangent", "Use the tangent to calculate twist"),
    ];
    static curve_axis_items: &[EnumPropertyItem] = &[
        item(0, "2D", 0, "2D", "Clamp the Z axis of the curve"),
        item(CU_3D, "3D", 0, "3D", "Allow editing on the Z axis of this curve, also allows tilt and curve radius to be used"),
    ];
    static bevfac_mapping_items: &[EnumPropertyItem] = &[
        item(CU_BEVFAC_MAP_RESOLU, "RESOLUTION", 0, "Resolution", "Map the geometry factor to the number of subdivisions of a spline (U resolution)"),
        item(CU_BEVFAC_MAP_SEGMENT, "SEGMENTS", 0, "Segments", "Map the geometry factor to the length of a segment and to the number of subdivisions of a segment"),
        item(CU_BEVFAC_MAP_SPLINE, "SPLINE", 0, "Spline", "Map the geometry factor to the length of a spline"),
    ];
    static bevel_mode_items: &[EnumPropertyItem] = &[
        item(CU_BEV_MODE_ROUND, "ROUND", 0, "Round", "Use circle for the section of the curve's bevel geometry"),
        item(CU_BEV_MODE_OBJECT, "OBJECT", 0, "Object", "Use an object for the section of the curve's bevel geometry segment"),
        item(CU_BEV_MODE_CURVE_PROFILE, "PROFILE", 0, "Profile", "Use a custom profile for each quarter of curve's bevel geometry"),
    ];
    static curve_taper_radius_mode_items: &[EnumPropertyItem] = &[
        item(CU_TAPER_RADIUS_OVERRIDE, "OVERRIDE", 0, "Override", "Override the radius of the spline point with the taper radius"),
        item(CU_TAPER_RADIUS_MULTIPLY, "MULTIPLY", 0, "Multiply", "Multiply the radius of the spline point by the taper radius"),
        item(CU_TAPER_RADIUS_ADD, "ADD", 0, "Add", "Add the radius of the bevel point to the taper radius"),
    ];
    srna = brna.def_struct("Curve", Some("ID"));
    brna.def_struct_ui_text(srna, "Curve", "Curve data-block storing curves, splines and NURBS");
    brna.def_struct_ui_icon(srna, ICON_CURVE_DATA);
    brna.def_struct_refine_func(srna, Some("rna_Curve_refine"));
    prop = brna.def_property(srna, "shape_keys", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("key"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_clear_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_ui_text(prop, "Shape Keys", "");
    prop = brna.def_property(srna, "splines", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_Curve_splines_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.def_property_struct_type(prop, "Spline");
    brna.def_property_ui_text(prop, "Splines", "Collection of splines in this curve data object");
    rna_def_curve_splines(brna, prop);
    rna_def_path(brna, srna);
    prop = brna.def_property(srna, "bevel_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("bevel_mode"));
    brna.def_property_enum_items(prop, bevel_mode_items);
    brna.def_property_ui_text(prop, "Bevel Mode", "Determine how to build the curve's bevel geometry");
    brna.def_property_enum_funcs(prop, None, Some("rna_Curve_bevel_mode_set"), None);
    brna.def_property_update(prop, 0, Some("rna_Curve_bevel_resolution_update"));
    prop = brna.def_property(srna, "bevel_profile", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "CurveProfile");
    brna.def_property_pointer_sdna(prop, None, Some("bevel_profile"));
    brna.def_property_ui_text(prop, "Custom Profile Path", "The path for the curve's custom profile");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "bevel_resolution", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("bevresol"));
    brna.def_property_range(prop, 0.0, 32.0);
    brna.def_property_ui_range(prop, 0.0, 32.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Bevel Resolution", "The number of segments in each quarter-circle of the bevel");
    brna.def_property_update(prop, 0, Some("rna_Curve_bevel_resolution_update"));
    prop = brna.def_property(srna, "offset", PROP_FLOAT, PROP_NONE | PROP_UNIT_LENGTH);
    brna.def_property_float_sdna(prop, None, Some("offset"));
    brna.def_property_ui_range(prop, -1.0, 1.0, 0.1, 3);
    brna.def_property_float_funcs(prop, Some("rna_Curve_offset_get"), Some("rna_Curve_offset_set"), None);
    brna.def_property_ui_text(prop, "Offset", "Distance to move the curve parallel to its normals");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "extrude", PROP_FLOAT, PROP_NONE | PROP_UNIT_LENGTH);
    brna.def_property_float_sdna(prop, None, Some("extrude"));
    brna.def_property_ui_range(prop, 0.0, 100.0, 0.1, 3);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Extrude", "Length of the depth added in the local Z direction along the curve, perpendicular to its normals");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "bevel_depth", PROP_FLOAT, PROP_NONE | PROP_UNIT_LENGTH);
    brna.def_property_float_sdna(prop, None, Some("bevel_radius"));
    brna.def_property_ui_range(prop, 0.0, 100.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Bevel Depth", "Radius of the bevel geometry, not including extrusion");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "resolution_u", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("resolu"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 1.0, 1024.0);
    brna.def_property_ui_range(prop, 1.0, 64.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Resolution U", "Number of computed points in the U direction between every pair of control points");
    brna.def_property_update(prop, 0, Some("rna_Curve_resolution_u_update_data"));
    prop = brna.def_property(srna, "resolution_v", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("resolv"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_range(prop, 1.0, 64.0, 1.0, -1);
    brna.def_property_range(prop, 1.0, 1024.0);
    brna.def_property_ui_text(prop, "Resolution V", "The number of computed points in the V direction between every pair of control points");
    brna.def_property_update(prop, 0, Some("rna_Curve_resolution_v_update_data"));
    prop = brna.def_property(srna, "render_resolution_u", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("resolu_ren"));
    brna.def_property_range(prop, 0.0, 1024.0);
    brna.def_property_ui_range(prop, 0.0, 64.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Render Resolution U", "Surface resolution in U direction used while rendering (zero uses preview resolution)");
    prop = brna.def_property(srna, "render_resolution_v", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("resolv_ren"));
    brna.def_property_ui_range(prop, 0.0, 64.0, 1.0, -1);
    brna.def_property_range(prop, 0.0, 1024.0);
    brna.def_property_ui_text(prop, "Render Resolution V", "Surface resolution in V direction used while rendering (zero uses preview resolution)");
    prop = brna.def_property(srna, "eval_time", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("ctime"));
    brna.def_property_ui_text(prop, "Evaluation Time", "Parametric position along the length of the curve that Objects 'following' it should be at (position is evaluated by dividing by the 'Path Length' value)");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "bevel_object", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_pointer_sdna(prop, None, Some("bevobj"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Bevel Object", "The name of the Curve object that defines the bevel shape");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_deps"));
    brna.def_property_pointer_funcs(prop, Some("rna_Curve_bevelObject_get"), Some("rna_Curve_bevelObject_set"), None, Some("rna_Curve_otherObject_poll"));
    prop = brna.def_property(srna, "taper_object", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_pointer_sdna(prop, None, Some("taperobj"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Taper Object", "Curve object name that defines the taper (width)");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_deps"));
    brna.def_property_pointer_funcs(prop, Some("rna_Curve_taperObject_get"), Some("rna_Curve_taperObject_set"), None, Some("rna_Curve_otherObject_poll"));
    prop = brna.def_property(srna, "dimensions", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, curve_axis_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_Curve_dimension_set"), None);
    brna.def_property_ui_text(prop, "Dimensions", "Select 2D or 3D curve type");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "fill_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, curve3d_fill_mode_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_Curve_fill_mode_itemf"));
    brna.def_property_ui_text(prop, "Fill Mode", "Mode of filling curve");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "fill_solver", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("fill_solver"));
    brna.def_property_enum_items(prop, fill_solver_items);
    brna.def_property_ui_text(prop, "Fill Solver", "Triangulation solver for filling 2D curves");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "fill_rule", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("fill_rule"));
    brna.def_property_enum_items(prop, fill_rule_items);
    brna.def_property_ui_text(prop, "Fill Rule", "Fill rule for Delaunay fill solver");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "twist_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("twist_mode"));
    brna.def_property_enum_items(prop, curve_twist_mode_items);
    brna.def_property_ui_text(prop, "Twist Method", "The type of tilt calculation for 3D Curves");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "taper_radius_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("taper_radius_mode"));
    brna.def_property_enum_items(prop, curve_taper_radius_mode_items);
    brna.def_property_ui_text(prop, "Taper Radius", "Determine how the effective radius of the spline point is computed when a taper object is specified");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "bevel_factor_mapping_start", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("bevfac1_mapping"));
    brna.def_property_enum_items(prop, bevfac_mapping_items);
    brna.def_property_ui_text(prop, "Start Mapping Type", "Determine how the geometry start factor is mapped to a spline");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "bevel_factor_mapping_end", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("bevfac2_mapping"));
    brna.def_property_enum_items(prop, bevfac_mapping_items);
    brna.def_property_ui_text(prop, "End Mapping Type", "Determine how the geometry end factor is mapped to a spline");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "twist_smooth", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("twist_smooth"));
    brna.def_property_ui_range(prop, 0.0, 100.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Twist Smooth", "Smoothing iteration for tangents");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "use_fill_caps", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CU_FILL_CAPS as i64);
    brna.def_property_ui_text(prop, "Fill Caps", "Fill caps for beveled curves");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "use_map_taper", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CU_MAP_TAPER as i64);
    brna.def_property_ui_text(prop, "Map Taper", "Map effect of the taper object to the beveled part of the curve");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "use_auto_texspace", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("texspace_flag"), CU_TEXSPACE_FLAG_AUTO as i64);
    brna.def_property_ui_text(prop, "Auto Texture Space", "Adjust active object's texture space automatically when transforming object");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Curve_texspace_set"));
    prop = brna.def_property(srna, "texspace_location", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Texture Space Location", "");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_editable_func(prop, Some("rna_Curve_texspace_editable"));
    brna.def_property_float_funcs(prop, Some("rna_Curve_texspace_location_get"), Some("rna_Curve_texspace_location_set"), None);
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "texspace_size", PROP_FLOAT, PROP_XYZ);
    brna.def_property_array(prop, 3);
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_ui_text(prop, "Texture Space Size", "");
    brna.def_property_editable_func(prop, Some("rna_Curve_texspace_editable"));
    brna.def_property_float_funcs(prop, Some("rna_Curve_texspace_size_get"), Some("rna_Curve_texspace_size_set"), None);
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "materials", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("mat"), Some("totcol"));
    brna.def_property_struct_type(prop, "Material");
    brna.def_property_ui_text(prop, "Materials", "");
    brna.def_property_srna(prop, "IDMaterials");
    brna.def_property_collection_funcs(prop, None, None, None, None, None, None, None, Some("rna_IDMaterials_assign_int"));
    prop = brna.def_property(srna, "bevel_factor_start", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("bevfac1"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Geometry Start Factor", "Define where along the spline the curve geometry starts (0 for the beginning, 1 for the end)");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "bevel_factor_end", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("bevfac2"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Geometry End Factor", "Define where along the spline the curve geometry ends (0 for the beginning, 1 for the end)");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "is_editmode", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_Curve_is_editmode_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Is Editmode", "True when used in editmode");
    rna_def_animdata_common(brna, srna);
    api_curve(brna, srna);
}

fn rna_def_curve_nurb(brna: &mut BlenderRna) {
    static spline_interpolation_items: &[EnumPropertyItem] = &[
        item(KEY_LINEAR, "LINEAR", 0, "Linear", ""),
        item(KEY_CARDINAL, "CARDINAL", 0, "Cardinal", ""),
        item(KEY_BSPLINE, "BSPLINE", 0, "BSpline", ""),
        item(KEY_CU_EASE, "EASE", 0, "Ease", ""),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Spline", None);
    brna.def_struct_sdna(srna, "Nurb");
    brna.def_struct_ui_text(srna, "Spline", "Element of a curve, either NURBS, Bézier or Polyline or a character with text objects");
    prop = brna.def_property(srna, "points", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("bp"), None);
    brna.def_property_struct_type(prop, "SplinePoint");
    brna.def_property_collection_funcs(prop, Some("rna_BPoint_array_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Nurb_length"), None, None, None);
    brna.def_property_ui_text(prop, "Points", "Collection of points that make up this poly or nurbs spline");
    rna_def_curve_spline_points(brna, prop);
    prop = brna.def_property(srna, "bezier_points", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "BezierSplinePoint");
    brna.def_property_collection_sdna(prop, None, Some("bezt"), Some("pntsu"));
    brna.def_property_ui_text(prop, "Bézier Points", "Collection of points for Bézier curves only");
    rna_def_curve_spline_bezpoints(brna, prop);
    prop = brna.def_property(srna, "tilt_interpolation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("tilt_interp"));
    brna.def_property_enum_items(prop, spline_interpolation_items);
    brna.def_property_ui_text(prop, "Tilt Interpolation", "The type of tilt interpolation for 3D, Bézier curves");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "radius_interpolation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("radius_interp"));
    brna.def_property_enum_items(prop, spline_interpolation_items);
    brna.def_property_ui_text(prop, "Radius Interpolation", "The type of radius interpolation for Bézier curves");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, curve_type_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_Nurb_type_set"), None);
    brna.def_property_ui_text(prop, "Type", "The interpolation type for this curve element");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "point_count_u", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_sdna(prop, None, Some("pntsu"));
    brna.def_property_ui_text(prop, "Points U", "Total number points for the curve or surface in the U direction");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "point_count_v", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_sdna(prop, None, Some("pntsv"));
    brna.def_property_ui_text(prop, "Points V", "Total number points for the surface on the V direction");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "order_u", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("orderu"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 2.0, 64.0);
    brna.def_property_ui_range(prop, 2.0, 6.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Order U", "NURBS order in the U direction. Higher values make each point influence a greater area, but have worse performance.");
    brna.def_property_update(prop, 0, Some("rna_Nurb_update_knot_u"));
    prop = brna.def_property(srna, "order_v", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("orderv"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 2.0, 64.0);
    brna.def_property_ui_range(prop, 2.0, 6.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Order V", "NURBS order in the V direction. Higher values make each point influence a greater area, but have worse performance.");
    brna.def_property_update(prop, 0, Some("rna_Nurb_update_knot_v"));
    prop = brna.def_property(srna, "resolution_u", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("resolu"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 1.0, 1024.0);
    brna.def_property_ui_range(prop, 1.0, 64.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Resolution U", "Curve or Surface subdivisions per segment");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "resolution_v", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("resolv"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 1.0, 1024.0);
    brna.def_property_ui_range(prop, 1.0, 64.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Resolution V", "Surface subdivisions per segment");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "use_cyclic_u", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flagu"), CU_NURB_CYCLIC as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Cyclic U", "Make this curve or surface a closed loop in the U direction");
    brna.def_property_update(prop, 0, Some("rna_Nurb_update_cyclic_u"));
    prop = brna.def_property(srna, "use_cyclic_v", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flagv"), CU_NURB_CYCLIC as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Cyclic V", "Make this surface a closed loop in the V direction");
    brna.def_property_update(prop, 0, Some("rna_Nurb_update_cyclic_v"));
    prop = brna.def_property(srna, "use_endpoint_u", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flagu"), CU_NURB_ENDPOINT as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Endpoint U", "Make this nurbs curve or surface meet the endpoints in the U direction");
    brna.def_property_update(prop, 0, Some("rna_Nurb_update_knot_u"));
    prop = brna.def_property(srna, "use_endpoint_v", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flagv"), CU_NURB_ENDPOINT as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Endpoint V", "Make this nurbs surface meet the endpoints in the V direction");
    brna.def_property_update(prop, 0, Some("rna_Nurb_update_knot_v"));
    prop = brna.def_property(srna, "use_bezier_u", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flagu"), CU_NURB_BEZIER as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Bézier U", "Make this nurbs curve or surface act like a Bézier spline in the U direction");
    brna.def_property_update(prop, 0, Some("rna_Nurb_update_knot_u"));
    prop = brna.def_property(srna, "use_bezier_v", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flagv"), CU_NURB_BEZIER as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Bézier V", "Make this nurbs surface act like a Bézier spline in the V direction");
    brna.def_property_update(prop, 0, Some("rna_Nurb_update_knot_v"));
    prop = brna.def_property(srna, "use_smooth", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CU_SMOOTH as i64);
    brna.def_property_ui_text(prop, "Smooth", "Smooth the normals of the surface or beveled curve");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "hide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("hide"), 1);
    brna.def_property_ui_text(prop, "Hide", "Hide this curve in Edit mode");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "material_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("mat_nr"));
    brna.def_property_ui_text(prop, "Material Index", "Material slot index of this curve");
    brna.def_property_int_funcs(prop, None, None, Some("rna_Curve_material_index_range"));
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    prop = brna.def_property(srna, "character_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("charidx"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Character Index", "Location of this character in the text data (only for text curves)");
    brna.def_property_update(prop, 0, Some("rna_Curve_update_data"));
    brna.def_struct_path_func(srna, Some("rna_Curve_spline_path"));
    api_curve_nurb(brna, srna);
}

pub fn def_curve(brna: &mut BlenderRna) {
    rna_def_curve(brna);
    rna_def_surface(brna);
    rna_def_text(brna);
    rna_def_textbox(brna);
    rna_def_charinfo(brna);
    rna_def_bpoint(brna);
    rna_def_beztriple(brna);
    rna_def_curve_nurb(brna);
}
