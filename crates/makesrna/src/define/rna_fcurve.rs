// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_fcurve.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_fmodifier_type_items: &[EnumPropertyItem] = &[
    item(FMODIFIER_TYPE_NULL, "NULL", 0, "Invalid", ""),
    item(FMODIFIER_TYPE_GENERATOR, "GENERATOR", 0, "Generator", "Generate a curve using a factorized or expanded polynomial"),
    item(FMODIFIER_TYPE_FN_GENERATOR, "FNGENERATOR", 0, "Built-In Function", "Generate a curve using standard math functions such as sin and cos"),
    item(FMODIFIER_TYPE_ENVELOPE, "ENVELOPE", 0, "Envelope", "Reshape F-Curve values, e.g. change amplitude of movements"),
    item(FMODIFIER_TYPE_CYCLES, "CYCLES", 0, "Cycles", "Cyclic extend/repeat keyframe sequence"),
    item(FMODIFIER_TYPE_NOISE, "NOISE", 0, "Noise", "Add pseudo-random noise on top of F-Curves"),
    item(FMODIFIER_TYPE_LIMITS, "LIMITS", 0, "Limits", "Restrict maximum and minimum values of F-Curve"),
    item(FMODIFIER_TYPE_STEPPED, "STEPPED", 0, "Stepped Interpolation", "Snap values to nearest grid step, e.g. for a stop-motion look"),
    item(FMODIFIER_TYPE_SMOOTH, "SMOOTH", 0, "Smooth (Gaussian)", "Smooth curve using Gaussian smoothing"),
];

pub static rna_enum_fcurve_auto_smoothing_items: &[EnumPropertyItem] = &[
    item(FCURVE_SMOOTH_NONE, "NONE", 0, "None", "Automatic handles only take immediately adjacent keys into account"),
    item(FCURVE_SMOOTH_CONT_ACCEL, "CONT_ACCEL", 0, "Continuous Acceleration", "Automatic handles are adjusted to avoid jumps in acceleration, resulting in smoother curves. However, key changes may affect interpolation over a larger stretch of the curve."),
];

pub static rna_enum_beztriple_keyframe_type_items: &[EnumPropertyItem] = &[
    item(BEZT_KEYTYPE_KEYFRAME, "KEYFRAME", ICON_KEYTYPE_KEYFRAME_VEC, "Keyframe", "Normal keyframe, e.g. for key poses"),
    item(BEZT_KEYTYPE_BREAKDOWN, "BREAKDOWN", ICON_KEYTYPE_BREAKDOWN_VEC, "Breakdown", "A breakdown pose, e.g. for transitions between key poses"),
    item(BEZT_KEYTYPE_MOVEHOLD, "MOVING_HOLD", ICON_KEYTYPE_MOVING_HOLD_VEC, "Moving Hold", "A keyframe that is part of a moving hold"),
    item(BEZT_KEYTYPE_EXTREME, "EXTREME", ICON_KEYTYPE_EXTREME_VEC, "Extreme", "An \"extreme\" pose, or some other purpose as needed"),
    item(BEZT_KEYTYPE_JITTER, "JITTER", ICON_KEYTYPE_JITTER_VEC, "Jitter", "A filler or baked keyframe for keying on ones, or some other purpose as needed"),
    item(BEZT_KEYTYPE_GENERATED, "GENERATED", ICON_KEYTYPE_GENERATED_VEC, "Generated", "A key generated automatically by a tool, not manually created"),
];

pub static rna_enum_beztriple_interpolation_easing_items: &[EnumPropertyItem] = &[
    item(BEZT_IPO_EASE_AUTO, "AUTO", ICON_IPO_EASE_IN_OUT, "Automatic Easing", "Easing type is chosen automatically based on what the type of interpolation used (e.g. Ease In for transitional types, and Ease Out for dynamic effects)"),
    item(BEZT_IPO_EASE_IN, "EASE_IN", ICON_IPO_EASE_IN, "Ease In", "Only on the end closest to the next keyframe"),
    item(BEZT_IPO_EASE_OUT, "EASE_OUT", ICON_IPO_EASE_OUT, "Ease Out", "Only on the end closest to the first keyframe"),
    item(BEZT_IPO_EASE_IN_OUT, "EASE_IN_OUT", ICON_IPO_EASE_IN_OUT, "Ease In and Out", "Segment between both keyframes"),
];

pub static rna_enum_driver_target_rotation_mode_items: &[EnumPropertyItem] = &[
    item(DTAR_ROTMODE_AUTO, "AUTO", 0, "Auto Euler", "Euler using the rotation order of the target"),
    item(DTAR_ROTMODE_EULER_XYZ, "XYZ", 0, "XYZ Euler", "Euler using the XYZ rotation order"),
    item(DTAR_ROTMODE_EULER_XZY, "XZY", 0, "XZY Euler", "Euler using the XZY rotation order"),
    item(DTAR_ROTMODE_EULER_YXZ, "YXZ", 0, "YXZ Euler", "Euler using the YXZ rotation order"),
    item(DTAR_ROTMODE_EULER_YZX, "YZX", 0, "YZX Euler", "Euler using the YZX rotation order"),
    item(DTAR_ROTMODE_EULER_ZXY, "ZXY", 0, "ZXY Euler", "Euler using the ZXY rotation order"),
    item(DTAR_ROTMODE_EULER_ZYX, "ZYX", 0, "ZYX Euler", "Euler using the ZYX rotation order"),
    item(DTAR_ROTMODE_QUATERNION, "QUATERNION", 0, "Quaternion", "Quaternion rotation"),
    item(DTAR_ROTMODE_SWING_TWIST_X, "SWING_TWIST_X", 0, "Swing and X Twist", "Decompose into a swing rotation to aim the X axis, followed by twist around it"),
    item(DTAR_ROTMODE_SWING_TWIST_Y, "SWING_TWIST_Y", 0, "Swing and Y Twist", "Decompose into a swing rotation to aim the Y axis, followed by twist around it"),
    item(DTAR_ROTMODE_SWING_TWIST_Z, "SWING_TWIST_Z", 0, "Swing and Z Twist", "Decompose into a swing rotation to aim the Z axis, followed by twist around it"),
];

pub(crate) static rna_enum_driver_target_context_property_items: &[EnumPropertyItem] = &[
    item(DTAR_CONTEXT_PROPERTY_ACTIVE_SCENE, "ACTIVE_SCENE", ICON_NONE, "Active Scene", "Currently evaluating scene"),
    item(DTAR_CONTEXT_PROPERTY_ACTIVE_VIEW_LAYER, "ACTIVE_VIEW_LAYER", ICON_NONE, "Active View Layer", "Currently evaluating view layer"),
];

fn rna_def_fmodifier_generator(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static generator_mode_items: &[EnumPropertyItem] = &[
        item(FCM_GENERATOR_POLYNOMIAL, "POLYNOMIAL", 0, "Expanded Polynomial", ""),
        item(FCM_GENERATOR_POLYNOMIAL_FACTORISED, "POLYNOMIAL_FACTORISED", 0, "Factorized Polynomial", ""),
    ];
    srna = brna.def_struct("FModifierGenerator", Some("FModifier"));
    brna.def_struct_ui_text(srna, "Generator F-Modifier", "Deterministically generate values for the modified F-Curve");
    brna.def_struct_sdna_from(srna, "FMod_Generator", Some("data"));
    prop = brna.def_property(srna, "use_additive", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FCM_GENERATOR_ADDITIVE as i64);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Additive", "Values generated by this modifier are applied on top of the existing values instead of overwriting them");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, generator_mode_items);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Mode", "Type of generator to use");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_verify_data_update"));
    prop = brna.def_property(srna, "poly_order", PROP_INT, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Polynomial Order", "The highest power of 'x' for this polynomial (number of coefficients - 1)");
    brna.def_property_range(prop, 1.0, 100.0);
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_verify_data_update"));
    prop = brna.def_property(srna, "coefficients", PROP_FLOAT, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_array(prop, 32);
    brna.def_property_flag(prop, PROP_DYNAMIC);
    brna.def_property_dynamic_array_funcs(prop, Some("rna_FModifierGenerator_coefficients_get_length"));
    brna.def_property_float_funcs(prop, Some("rna_FModifierGenerator_coefficients_get"), Some("rna_FModifierGenerator_coefficients_set"), None);
    brna.def_property_ui_text(prop, "Coefficients", "Coefficients for 'x' (starting from lowest power of x^0)");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_verify_data_update"));
}

fn rna_def_fmodifier_function_generator(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_type_items: &[EnumPropertyItem] = &[
        item(0, "SIN", 0, "Sine", ""),
        item(1, "COS", 0, "Cosine", ""),
        item(2, "TAN", 0, "Tangent", ""),
        item(3, "SQRT", 0, "Square Root", ""),
        item(4, "LN", 0, "Natural Logarithm", ""),
        item(5, "SINC", 0, "Normalized Sine", "sin(x) / x"),
    ];
    srna = brna.def_struct("FModifierFunctionGenerator", Some("FModifier"));
    brna.def_struct_ui_text(srna, "Built-In Function F-Modifier", "Generate values using a built-in function");
    brna.def_struct_sdna_from(srna, "FMod_FunctionGenerator", Some("data"));
    prop = brna.def_property(srna, "amplitude", PROP_FLOAT, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Amplitude", "Scale factor determining the maximum/minimum values");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    brna.def_property_float_default(prop, 1.0);
    prop = brna.def_property(srna, "phase_multiplier", PROP_FLOAT, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Phase Multiplier", "Scale factor determining the 'speed' of the function");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    brna.def_property_float_default(prop, 1.0);
    prop = brna.def_property(srna, "phase_offset", PROP_FLOAT, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Phase Offset", "Constant factor to offset time by for function");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "value_offset", PROP_FLOAT, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Value Offset", "Constant factor to offset values by");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "use_additive", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FCM_GENERATOR_ADDITIVE as i64);
    brna.def_property_ui_text(prop, "Additive", "Values generated by this modifier are applied on top of the existing values instead of overwriting them");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "function_type", PROP_ENUM, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, prop_type_items);
    brna.def_property_ui_text(prop, "Type", "Type of built-in function to use");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
}

fn rna_def_fmodifier_envelope_ctrl(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("FModifierEnvelopeControlPoint", None);
    brna.def_struct_ui_text(srna, "Envelope Control Point", "Control point for envelope F-Modifier");
    brna.def_struct_sdna(srna, "FCM_EnvelopeData");
    prop = brna.def_property(srna, "min", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("min"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Minimum Value", "Lower bound of envelope at this control-point");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("max"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Maximum Value", "Upper bound of envelope at this control-point");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "frame", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("time"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Frame", "Frame this control-point occurs on");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
}

fn rna_def_fmodifier_envelope_control_points(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "FModifierEnvelopeControlPoints");
    srna = brna.def_struct("FModifierEnvelopeControlPoints", None);
    brna.def_struct_sdna(srna, "FModifier");
    brna.def_struct_ui_text(srna, "Control Points", "Control points defining the shape of the envelope");
    func = brna.def_function(srna, "add", Some("rna_FModifierEnvelope_points_add"));
    brna.def_function_ui_description(func, "Add a control point to a FModifierEnvelope");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_float(func, "frame", 0.0, -f32::MAX, f32::MAX, "", "Frame to add this control-point", -f32::MAX, f32::MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "point", "FModifierEnvelopeControlPoint", "", "Newly created control-point");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_FModifierEnvelope_points_remove"));
    brna.def_function_ui_description(func, "Remove a control-point from an FModifierEnvelope");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "point", "FModifierEnvelopeControlPoint", "", "Control-point to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
}

fn rna_def_fmodifier_envelope(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("FModifierEnvelope", Some("FModifier"));
    brna.def_struct_ui_text(srna, "Envelope F-Modifier", "Scale the values of the modified F-Curve");
    brna.def_struct_sdna_from(srna, "FMod_Envelope", Some("data"));
    prop = brna.def_property(srna, "control_points", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("data"), Some("totvert"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_struct_type(prop, "FModifierEnvelopeControlPoint");
    brna.def_property_ui_text(prop, "Control Points", "Control points defining the shape of the envelope");
    rna_def_fmodifier_envelope_control_points(brna, prop);
    prop = brna.def_property(srna, "reference_value", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("midval"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Reference Value", "Value that envelope's influence is centered around / based on");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "default_min", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("min"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Default Minimum", "Lower distance from Reference Value for 1:1 default influence");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    brna.def_property_float_default(prop, -1.0);
    prop = brna.def_property(srna, "default_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("max"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Default Maximum", "Upper distance from Reference Value for 1:1 default influence");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    brna.def_property_float_default(prop, 1.0);
}

fn rna_def_fmodifier_cycles(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_type_items: &[EnumPropertyItem] = &[
        item(FCM_EXTRAPOLATE_NONE, "NONE", 0, "No Cycles", "Don't do anything"),
        item(FCM_EXTRAPOLATE_CYCLIC, "REPEAT", 0, "Repeat Motion", "Repeat keyframe range as-is"),
        item(FCM_EXTRAPOLATE_CYCLIC_OFFSET, "REPEAT_OFFSET", 0, "Repeat with Offset", "Repeat keyframe range, but with offset based on gradient between start and end values"),
        item(FCM_EXTRAPOLATE_MIRROR, "MIRROR", 0, "Repeat Mirrored", "Alternate between forward and reverse playback of keyframe range"),
    ];
    srna = brna.def_struct("FModifierCycles", Some("FModifier"));
    brna.def_struct_ui_text(srna, "Cycles F-Modifier", "Repeat the values of the modified F-Curve");
    brna.def_struct_sdna_from(srna, "FMod_Cycles", Some("data"));
    prop = brna.def_property(srna, "mode_before", PROP_ENUM, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_enum_sdna(prop, None, Some("before_mode"));
    brna.def_property_enum_items(prop, prop_type_items);
    brna.def_property_ui_text(prop, "Before Mode", "Cycling mode to use before first keyframe");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "cycles_before", PROP_INT, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_int_sdna(prop, None, Some("before_cycles"));
    brna.def_property_ui_text(prop, "Before Cycles", "Maximum number of cycles to allow before first keyframe (0 = infinite)");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "mode_after", PROP_ENUM, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_enum_sdna(prop, None, Some("after_mode"));
    brna.def_property_enum_items(prop, prop_type_items);
    brna.def_property_ui_text(prop, "After Mode", "Cycling mode to use after last keyframe");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "cycles_after", PROP_INT, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_int_sdna(prop, None, Some("after_cycles"));
    brna.def_property_ui_text(prop, "After Cycles", "Maximum number of cycles to allow after last keyframe (0 = infinite)");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
}

fn rna_def_fmodifier_limits(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("FModifierLimits", Some("FModifier"));
    brna.def_struct_ui_text(srna, "Limit F-Modifier", "Limit the time/value ranges of the modified F-Curve");
    brna.def_struct_sdna_from(srna, "FMod_Limits", Some("data"));
    prop = brna.def_property(srna, "use_min_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FCM_LIMIT_XMIN as i64);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Minimum X", "Use the minimum X value");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "use_min_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FCM_LIMIT_YMIN as i64);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Minimum Y", "Use the minimum Y value");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "use_max_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FCM_LIMIT_XMAX as i64);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Maximum X", "Use the maximum X value");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "use_max_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FCM_LIMIT_YMAX as i64);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Maximum Y", "Use the maximum Y value");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "min_x", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("rect.xmin"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_float_funcs(prop, None, Some("rna_FModifierLimits_minx_set"), Some("rna_FModifierLimits_minx_range"));
    brna.def_property_ui_text(prop, "Minimum X", "Lowest X value to allow");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "min_y", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("rect.ymin"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_float_funcs(prop, None, Some("rna_FModifierLimits_miny_set"), Some("rna_FModifierLimits_miny_range"));
    brna.def_property_ui_text(prop, "Minimum Y", "Lowest Y value to allow");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "max_x", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("rect.xmax"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_float_funcs(prop, None, Some("rna_FModifierLimits_maxx_set"), Some("rna_FModifierLimits_maxx_range"));
    brna.def_property_ui_text(prop, "Maximum X", "Highest X value to allow");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "max_y", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("rect.ymax"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_float_funcs(prop, None, Some("rna_FModifierLimits_maxy_set"), Some("rna_FModifierLimits_maxy_range"));
    brna.def_property_ui_text(prop, "Maximum Y", "Highest Y value to allow");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
}

fn rna_def_fmodifier_noise(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_modification_items: &[EnumPropertyItem] = &[
        item(FCM_NOISE_MODIF_REPLACE, "REPLACE", 0, "Replace", ""),
        item(FCM_NOISE_MODIF_ADD, "ADD", 0, "Add", ""),
        item(FCM_NOISE_MODIF_SUBTRACT, "SUBTRACT", 0, "Subtract", ""),
        item(FCM_NOISE_MODIF_MULTIPLY, "MULTIPLY", 0, "Multiply", ""),
    ];
    srna = brna.def_struct("FModifierNoise", Some("FModifier"));
    brna.def_struct_ui_text(srna, "Noise F-Modifier", "Give randomness to the modified F-Curve");
    brna.def_struct_sdna_from(srna, "FMod_Noise", Some("data"));
    prop = brna.def_property(srna, "blend_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("modification"));
    brna.def_property_enum_items(prop, prop_modification_items);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Blend Type", "Method of modifying the existing F-Curve");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("size"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Scale", "Scaling (in time) of the noise");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    brna.def_property_float_default(prop, 1.0);
    prop = brna.def_property(srna, "strength", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("strength"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Strength", "Amplitude of the noise - the amount that it modifies the underlying curve");
    brna.def_property_translation_context(prop, Some("Amount"));
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    brna.def_property_float_default(prop, 1.0);
    prop = brna.def_property(srna, "phase", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("phase"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Phase", "A random seed for the noise effect");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    brna.def_property_float_default(prop, 1.0);
    prop = brna.def_property(srna, "offset", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("offset"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Offset", "Time offset for the noise effect");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    brna.def_property_float_default(prop, 0.0);
    prop = brna.def_property(srna, "lacunarity", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("lacunarity"));
    brna.def_property_float_default(prop, 2.0);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Lacunarity", "Gap between successive frequencies. Depth needs to be greater than 0 for this to have an effect");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "roughness", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("roughness"));
    brna.def_property_float_default(prop, 0.5);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Roughness", "Amount of high frequency detail. Depth needs to be greater than 0 for this to have an effect");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "depth", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("depth"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Depth", "Amount of fine level detail present in the noise");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "use_legacy_noise", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("legacy_noise"), 1);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Legacy Noise", "Use the legacy way of generating noise. Has the issue that it can produce values outside of -1/1");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
}

fn rna_def_fmodifier_stepped(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("FModifierStepped", Some("FModifier"));
    brna.def_struct_ui_text(srna, "Stepped Interpolation F-Modifier", "Hold each interpolated value from the F-Curve for several frames without changing the timing");
    brna.def_struct_sdna_from(srna, "FMod_Stepped", Some("data"));
    prop = brna.def_property(srna, "frame_step", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("step_size"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Step Size", "Number of frames to hold each value");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    brna.def_property_float_default(prop, 2.0);
    prop = brna.def_property(srna, "frame_offset", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("offset"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Offset", "Reference number of frames before frames get held (use to get hold for '1-3' vs '5-7' holding patterns)");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "use_frame_start", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FCM_STEPPED_NO_BEFORE as i64);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Use Start Frame", "Restrict modifier to only act after its 'start' frame");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "use_frame_end", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FCM_STEPPED_NO_AFTER as i64);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Use End Frame", "Restrict modifier to only act before its 'end' frame");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "frame_start", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("start_frame"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_float_funcs(prop, None, Some("rna_FModifierStepped_frame_start_set"), Some("rna_FModifierStepped_start_frame_range"));
    brna.def_property_ui_text(prop, "Start Frame", "Frame that modifier's influence starts (if applicable)");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "frame_end", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("end_frame"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_float_funcs(prop, None, Some("rna_FModifierStepped_frame_end_set"), Some("rna_FModifierStepped_end_frame_range"));
    brna.def_property_ui_text(prop, "End Frame", "Frame that modifier's influence ends (if applicable)");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
}

fn rna_def_fmodifier_smooth(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("FModifierSmooth", Some("FModifier"));
    brna.def_struct_ui_text(srna, "Smooth F-Modifier", "Smooth curve using Gaussian smoothing");
    brna.def_struct_sdna_from(srna, "FMod_Smooth", Some("data"));
    prop = brna.def_property(srna, "sigma", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("sigma"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_range(prop, 0.1, 100.0);
    brna.def_property_ui_range(prop, 0.1, 2.0, 0.05, 3);
    brna.def_property_ui_text(prop, "Sigma", "The shape of the Gaussian distribution in frames. Lower values will increase sharpness across the Filter Width.");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "filter_width", PROP_INT, PROP_TIME);
    brna.def_property_int_sdna(prop, None, Some("filter_width"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_range(prop, 1.0, 32.0);
    brna.def_property_ui_text(prop, "Filter Width", "The number of frames to average around each keyframe. Higher values allow more smoothing, but will decrease performance.");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FModifier_update"));
}

fn rna_def_fmodifier(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("FModifier", None);
    brna.def_struct_refine_func(srna, Some("rna_FModifierType_refine"));
    brna.def_struct_ui_text(srna, "F-Modifier", "Modifier for values of F-Curve");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, None, None, Some("rna_fModifier_name_set"));
    brna.def_property_ui_text(prop, "Name", "F-Curve Modifier name");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER | NA_RENAME, None);
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, rna_enum_fmodifier_type_items);
    brna.def_property_translation_context(prop, Some("Action"));
    brna.def_property_ui_text(prop, "Type", "F-Curve Modifier Type");
    prop = brna.def_property(srna, "show_expanded", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_boolean_sdna(prop, None, Some("ui_expand_flag"), 0);
    brna.def_property_boolean_funcs(prop, None, Some("rna_FModifier_show_expanded_set"));
    brna.def_property_ui_text(prop, "Expanded", "F-Curve Modifier's panel is expanded in UI");
    brna.def_property_ui_icon(prop, ICON_RIGHTARROW, 1);
    prop = brna.def_property(srna, "mute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FMODIFIER_FLAG_MUTED as i64);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Enabled", "Enable F-Curve modifier evaluation");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME_PROP, Some("rna_FModifier_update"));
    brna.def_property_ui_icon(prop, ICON_CHECKBOX_HLT, -1);
    prop = brna.def_property(srna, "is_valid", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), FMODIFIER_FLAG_DISABLED as i64);
    brna.def_property_ui_text(prop, "Disabled", "F-Curve Modifier has invalid settings and will not be evaluated");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME_PROP, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "active", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FMODIFIER_FLAG_ACTIVE as i64);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Active", "F-Curve modifier will show settings in the editor");
    brna.def_property_boolean_funcs(prop, None, Some("rna_FModifier_active_set"));
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME_PROP, Some("rna_FModifier_active_update"));
    brna.def_property_ui_icon(prop, ICON_RADIOBUT_OFF, 1);
    prop = brna.def_property(srna, "use_restricted_range", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FMODIFIER_FLAG_RANGERESTRICT as i64);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Restrict Frame Range", "F-Curve Modifier is only applied for the specified frame range to help mask off effects in order to chain them");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME_PROP, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "frame_start", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("sfra"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_float_funcs(prop, None, Some("rna_FModifier_start_frame_set"), Some("rna_FModifier_start_frame_range"));
    brna.def_property_ui_text(prop, "Start Frame", "Frame that modifier's influence starts (if Restrict Frame Range is in use)");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME_PROP, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "frame_end", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("efra"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_float_funcs(prop, None, Some("rna_FModifier_end_frame_set"), Some("rna_FModifier_end_frame_range"));
    brna.def_property_ui_text(prop, "End Frame", "Frame that modifier's influence ends (if Restrict Frame Range is in use)");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME_PROP, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "blend_in", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("blendin"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_float_funcs(prop, None, None, Some("rna_FModifier_blending_range"));
    brna.def_property_ui_text(prop, "Blend In", "Number of frames from start frame for influence to take effect");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME_PROP, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "blend_out", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("blendout"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_float_funcs(prop, None, None, Some("rna_FModifier_blending_range"));
    brna.def_property_ui_text(prop, "Blend Out", "Number of frames from end frame for influence to fade out");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME_PROP, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "use_influence", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FMODIFIER_FLAG_USEINFLUENCE as i64);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Use Influence", "F-Curve Modifier's effects will be tempered by a default factor");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME_PROP, Some("rna_FModifier_update"));
    prop = brna.def_property(srna, "influence", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("influence"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Influence", "Amount of influence F-Curve Modifier will have when not fading in/out");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME_PROP, Some("rna_FModifier_update"));
}

fn rna_def_drivertarget(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_trans_chan_items: &[EnumPropertyItem] = &[
        item(DTAR_TRANSCHAN_LOCX, "LOC_X", 0, "X Location", ""),
        item(DTAR_TRANSCHAN_LOCY, "LOC_Y", 0, "Y Location", ""),
        item(DTAR_TRANSCHAN_LOCZ, "LOC_Z", 0, "Z Location", ""),
        item_opt(0, "", 0, None, None),
        item(DTAR_TRANSCHAN_ROTX, "ROT_X", 0, "X Rotation", ""),
        item(DTAR_TRANSCHAN_ROTY, "ROT_Y", 0, "Y Rotation", ""),
        item(DTAR_TRANSCHAN_ROTZ, "ROT_Z", 0, "Z Rotation", ""),
        item(DTAR_TRANSCHAN_ROTW, "ROT_W", 0, "W Rotation", ""),
        item_opt(0, "", 0, None, None),
        item(DTAR_TRANSCHAN_SCALEX, "SCALE_X", 0, "X Scale", ""),
        item(DTAR_TRANSCHAN_SCALEY, "SCALE_Y", 0, "Y Scale", ""),
        item(DTAR_TRANSCHAN_SCALEZ, "SCALE_Z", 0, "Z Scale", ""),
        item(DTAR_TRANSCHAN_SCALE_AVG, "SCALE_AVG", 0, "Average Scale", ""),
    ];
    static prop_local_space_items: &[EnumPropertyItem] = &[
        item(0, "WORLD_SPACE", 0, "World Space", "Transforms include effects of parenting/restpose and constraints"),
        item(DTAR_FLAG_LOCALSPACE, "TRANSFORM_SPACE", 0, "Transform Space", "Transforms don't include parenting/restpose or constraints"),
        item(DTAR_FLAG_LOCALSPACE | DTAR_FLAG_LOCAL_CONSTS, "LOCAL_SPACE", 0, "Local Space", "Transforms include effects of constraints but not parenting/restpose"),
    ];
    srna = brna.def_struct("DriverTarget", None);
    brna.def_struct_ui_text(srna, "Driver Target", "Source of input values for driver variables");
    prop = brna.def_property(srna, "id", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ID");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_clear_flag(prop, PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_editable_func(prop, Some("rna_DriverTarget_id_editable"));
    brna.def_property_pointer_funcs(prop, None, Some("rna_DriverTarget_id_set"), Some("rna_DriverTarget_id_typef"), None);
    brna.def_property_ui_text(prop, "ID", "ID-block that the specific property used can be found from (id_type property must be set first)");
    brna.def_property_update(prop, 0, Some("rna_DriverTarget_update_data"));
    prop = brna.def_property(srna, "id_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("idtype"));
    brna.def_property_enum_items(prop, rna_enum_id_type_items);
    brna.def_property_enum_default(prop, ID_OB);
    brna.def_property_enum_funcs(prop, None, Some("rna_DriverTarget_id_type_set"), None);
    brna.def_property_editable_func(prop, Some("rna_DriverTarget_id_type_editable"));
    brna.def_property_ui_text(prop, "ID Type", "Type of ID-block that can be used");
    brna.def_property_translation_context(prop, Some("ID"));
    brna.def_property_update(prop, 0, Some("rna_DriverTarget_update_data"));
    prop = brna.def_property(srna, "data_path", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_DriverTarget_RnaPath_get"), Some("rna_DriverTarget_RnaPath_length"), Some("rna_DriverTarget_RnaPath_set"));
    brna.def_property_ui_text(prop, "Data Path", "RNA Path (from ID-block) to property used");
    brna.def_property_update(prop, 0, Some("rna_DriverTarget_update_data"));
    prop = brna.def_property(srna, "bone_target", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("pchan_name"));
    brna.def_property_ui_text(prop, "Bone Name", "Name of PoseBone to use as target");
    brna.def_property_update(prop, 0, Some("rna_DriverTarget_update_data"));
    prop = brna.def_property(srna, "transform_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("transChan"));
    brna.def_property_enum_items(prop, prop_trans_chan_items);
    brna.def_property_ui_text(prop, "Type", "Driver variable type");
    brna.def_property_update(prop, 0, Some("rna_DriverTarget_update_data"));
    prop = brna.def_property(srna, "rotation_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("rotation_mode"));
    brna.def_property_enum_items(prop, rna_enum_driver_target_rotation_mode_items);
    brna.def_property_ui_text(prop, "Rotation Mode", "Mode for calculating rotation channel values");
    brna.def_property_update(prop, 0, Some("rna_DriverTarget_update_data"));
    prop = brna.def_property(srna, "transform_space", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, prop_local_space_items);
    brna.def_property_ui_text(prop, "Transform Space", "Space in which transforms are used");
    brna.def_property_update(prop, 0, Some("rna_DriverTarget_update_data"));
    prop = brna.def_property(srna, "context_property", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("context_property"));
    brna.def_property_enum_items(prop, rna_enum_driver_target_context_property_items);
    brna.def_property_enum_default(prop, DTAR_CONTEXT_PROPERTY_ACTIVE_SCENE);
    brna.def_property_ui_text(prop, "Context Property", "Type of a context-dependent data-block to access property from");
    brna.def_property_update(prop, 0, Some("rna_DriverTarget_update_data"));
    prop = brna.def_property(srna, "use_fallback_value", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("options"), DTAR_OPTION_USE_FALLBACK as i64);
    brna.def_property_ui_text(prop, "Use Fallback", "Use the fallback value if the data path cannot be resolved, instead of failing to evaluate the driver");
    brna.def_property_update(prop, 0, Some("rna_DriverTarget_update_data"));
    prop = brna.def_property(srna, "fallback_value", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("fallback_value"));
    brna.def_property_ui_text(prop, "Fallback", "The value to use if the data path cannot be resolved");
    brna.def_property_update(prop, 0, Some("rna_DriverTarget_update_data"));
    prop = brna.def_property(srna, "is_fallback_used", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), DTAR_FLAG_FALLBACK_USED as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Is Fallback Used", "Indicates that the most recent variable evaluation used the fallback value");
}

fn rna_def_drivervar(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_type_items: &[EnumPropertyItem] = &[
        item(DVAR_TYPE_SINGLE_PROP, "SINGLE_PROP", ICON_RNA, "Single Property", "Use the value from some RNA property"),
        item(DVAR_TYPE_TRANSFORM_CHAN, "TRANSFORMS", ICON_DRIVER_TRANSFORM, "Transform Channel", "Final transformation value of object or bone"),
        item(DVAR_TYPE_ROT_DIFF, "ROTATION_DIFF", ICON_DRIVER_ROTATIONAL_DIFFERENCE, "Rotational Difference", "Use the angle between two bones"),
        item(DVAR_TYPE_LOC_DIFF, "LOC_DIFF", ICON_DRIVER_DISTANCE, "Distance", "Distance between two bones or objects"),
        item(DVAR_TYPE_CONTEXT_PROP, "CONTEXT_PROP", ICON_RNA, "Context Property", "Use the value from some RNA property within the current evaluation context"),
    ];
    srna = brna.def_struct("DriverVariable", None);
    brna.def_struct_sdna(srna, "DriverVar");
    brna.def_struct_ui_text(srna, "Driver Variable", "Variable from some source/target for driver relationship");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_struct_name_property(srna, prop);
    brna.def_property_string_funcs(prop, None, None, Some("rna_DriverVariable_name_set"));
    brna.def_property_ui_text(prop, "Name", "Name to use in scripted expressions/functions (no spaces or dots are allowed, and must start with a letter)");
    brna.def_property_update(prop, 0, Some("rna_DriverVariable_update_name"));
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_type_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_DriverVariable_type_set"), None);
    brna.def_property_ui_text(prop, "Type", "Driver variable type");
    brna.def_property_update(prop, 0, Some("rna_DriverVariable_update_data"));
    prop = brna.def_property(srna, "targets", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("targets"), Some("num_targets"));
    brna.def_property_struct_type(prop, "DriverTarget");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Targets", "Sources of input data for evaluating this variable");
    prop = brna.def_property(srna, "is_name_valid", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), DVAR_FLAG_INVALID_NAME as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Is Name Valid", "Is this a valid name for a driver variable");
}

fn rna_def_channeldriver_variables(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "ChannelDriverVariables");
    srna = brna.def_struct("ChannelDriverVariables", None);
    brna.def_struct_sdna(srna, "ChannelDriver");
    brna.def_struct_ui_text(srna, "ChannelDriver Variables", "Collection of channel driver Variables");
    func = brna.def_function(srna, "new", Some("rna_Driver_new_variable"));
    brna.def_function_ui_description(func, "Add a new variable for the driver");
    parm = brna.def_pointer(func, "var", "DriverVariable", "", "Newly created Driver Variable");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Driver_remove_variable"));
    brna.def_function_ui_description(func, "Remove an existing variable from the driver");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "variable", "DriverVariable", "", "Variable to remove from the driver");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_channeldriver(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_type_items: &[EnumPropertyItem] = &[
        item(DRIVER_TYPE_AVERAGE, "AVERAGE", 0, "Averaged Value", ""),
        item(DRIVER_TYPE_SUM, "SUM", 0, "Sum Values", ""),
        item(DRIVER_TYPE_PYTHON, "SCRIPTED", 0, "Scripted Expression", ""),
        item(DRIVER_TYPE_MIN, "MIN", 0, "Minimum Value", ""),
        item(DRIVER_TYPE_MAX, "MAX", 0, "Maximum Value", ""),
    ];
    srna = brna.def_struct("Driver", None);
    brna.def_struct_sdna(srna, "ChannelDriver");
    brna.def_struct_ui_text(srna, "Driver", "Driver for the value of a setting based on an external value");
    brna.def_struct_ui_icon(srna, ICON_DRIVER);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_type_items);
    brna.def_property_ui_text(prop, "Type", "Driver type");
    brna.def_property_update(prop, 0, Some("rna_ChannelDriver_update_data"));
    prop = brna.def_property(srna, "expression", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Expression", "Expression to use for Scripted Expression");
    brna.def_property_update(prop, 0, Some("rna_ChannelDriver_update_expr"));
    prop = brna.def_property(srna, "variables", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("variables"), None);
    brna.def_property_struct_type(prop, "DriverVariable");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Variables", "Properties acting as inputs for this driver");
    rna_def_channeldriver_variables(brna, prop);
    prop = brna.def_property(srna, "use_self", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), DRIVER_FLAG_USE_SELF as i64);
    brna.def_property_ui_text(prop, "Use Self", "Include a 'self' variable in the name-space, so drivers can easily reference the data being modified (object, bone, etc...)");
    prop = brna.def_property(srna, "is_valid", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), DRIVER_FLAG_INVALID as i64);
    brna.def_property_ui_text(prop, "Invalid", "Driver could not be evaluated in past, so should be skipped");
    prop = brna.def_property(srna, "is_simple_expression", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_ChannelDriver_is_simple_expression_get"), None);
    brna.def_property_ui_text(prop, "Simple Expression", "The scripted expression can be evaluated without using the full Python interpreter");
    api_drivers(brna, srna);
}

fn rna_def_fpoint(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("FCurveSample", None);
    brna.def_struct_sdna(srna, "FPoint");
    brna.def_struct_ui_text(srna, "F-Curve Sample", "Sample point for F-Curve");
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), 1);
    brna.def_property_ui_text(prop, "Select", "Selection status");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_SELECTED, None);
    prop = brna.def_property(srna, "co", PROP_FLOAT, PROP_COORDS);
    brna.def_property_float_sdna(prop, None, Some("vec"));
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "Point", "Point coordinates");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, None);
}

fn rna_def_fkeyframe(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Keyframe", None);
    brna.def_struct_sdna(srna, "BezTriple");
    brna.def_struct_ui_text(srna, "Keyframe", "Bézier curve point with two handles defining a Keyframe on an F-Curve");
    prop = brna.def_property(srna, "select_left_handle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("f1"), SELECT as i64);
    brna.def_property_ui_text(prop, "Handle 1 selected", "Left handle selection status");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_SELECTED, None);
    prop = brna.def_property(srna, "select_right_handle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("f3"), SELECT as i64);
    brna.def_property_ui_text(prop, "Handle 2 selected", "Right handle selection status");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_SELECTED, None);
    prop = brna.def_property(srna, "select_control_point", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("f2"), SELECT as i64);
    brna.def_property_ui_text(prop, "Select", "Control point selection status");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_SELECTED, None);
    prop = brna.def_property(srna, "handle_left_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("h1"));
    brna.def_property_enum_items(prop, rna_enum_keyframe_handle_type_items);
    brna.def_property_ui_text(prop, "Left Handle Type", "Handle types");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME_PROP, Some("rna_Keyframe_update"));
    prop = brna.def_property(srna, "handle_right_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("h2"));
    brna.def_property_enum_items(prop, rna_enum_keyframe_handle_type_items);
    brna.def_property_ui_text(prop, "Right Handle Type", "Handle types");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME_PROP, Some("rna_Keyframe_update"));
    prop = brna.def_property(srna, "interpolation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("ipo"));
    brna.def_property_enum_items(prop, rna_enum_beztriple_interpolation_mode_items);
    brna.def_property_ui_text(prop, "Interpolation", "Interpolation method to use for segment of the F-Curve from this Keyframe until the next Keyframe");
    brna.def_property_translation_context(prop, Some("Action"));
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME_PROP, Some("rna_Keyframe_update"));
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("hide"));
    brna.def_property_enum_items(prop, rna_enum_beztriple_keyframe_type_items);
    brna.def_property_ui_text(prop, "Type", "Type of keyframe (for visual purposes only)");
    brna.def_property_translation_context(prop, Some("Action"));
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME_PROP, Some("rna_Keyframe_update"));
    prop = brna.def_property(srna, "easing", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("easing"));
    brna.def_property_enum_items(prop, rna_enum_beztriple_interpolation_easing_items);
    brna.def_property_ui_text(prop, "Easing", "Which ends of the segment between this and the next keyframe easing interpolation is applied to");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME_PROP, Some("rna_Keyframe_update"));
    prop = brna.def_property(srna, "back", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("back"));
    brna.def_property_ui_text(prop, "Back", "Amount of overshoot for 'back' easing");
    brna.def_property_translation_context(prop, Some("Action"));
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME_PROP, Some("rna_Keyframe_update"));
    prop = brna.def_property(srna, "amplitude", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("amplitude"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Amplitude", "Amount to boost elastic bounces for 'elastic' easing");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME_PROP, Some("rna_Keyframe_update"));
    prop = brna.def_property(srna, "period", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("period"));
    brna.def_property_ui_text(prop, "Period", "Time between bounces for elastic easing");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME_PROP, Some("rna_Keyframe_update"));
    prop = brna.def_property(srna, "handle_left", PROP_FLOAT, PROP_COORDS);
    brna.def_property_array(prop, 2);
    brna.def_property_float_funcs(prop, Some("rna_FKeyframe_handle1_get"), Some("rna_FKeyframe_handle1_set"), None);
    brna.def_property_ui_text(prop, "Left Handle", "Coordinates of the left handle (before the control point)");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_Keyframe_update"));
    prop = brna.def_property(srna, "co", PROP_FLOAT, PROP_COORDS);
    brna.def_property_array(prop, 2);
    brna.def_property_float_funcs(prop, Some("rna_FKeyframe_ctrlpoint_get"), Some("rna_FKeyframe_ctrlpoint_set"), None);
    brna.def_property_ui_text(prop, "Control Point", "Coordinates of the control point");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_Keyframe_update"));
    prop = brna.def_property(srna, "co_ui", PROP_FLOAT, PROP_COORDS);
    brna.def_property_array(prop, 2);
    brna.def_property_float_funcs(prop, Some("rna_FKeyframe_ctrlpoint_get"), Some("rna_FKeyframe_ctrlpoint_ui_set"), None);
    brna.def_property_ui_text(prop, "Control Point", "Coordinates of the control point. Note: Changing this value also updates the handles similar to using the graph editor transform operator");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_Keyframe_update"));
    prop = brna.def_property(srna, "handle_right", PROP_FLOAT, PROP_COORDS);
    brna.def_property_array(prop, 2);
    brna.def_property_float_funcs(prop, Some("rna_FKeyframe_handle2_get"), Some("rna_FKeyframe_handle2_set"), None);
    brna.def_property_ui_text(prop, "Right Handle", "Coordinates of the right handle (after the control point)");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_Keyframe_update"));
}

fn rna_def_fcurve_modifiers(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "FCurveModifiers");
    srna = brna.def_struct("FCurveModifiers", None);
    brna.def_struct_sdna(srna, "FCurve");
    brna.def_struct_ui_text(srna, "F-Curve Modifiers", "Collection of F-Curve Modifiers");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "FModifier");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_pointer_funcs(prop, Some("rna_FCurve_active_modifier_get"), Some("rna_FCurve_active_modifier_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Active F-Curve Modifier", "Active F-Curve Modifier");
    func = brna.def_function(srna, "new", Some("rna_FCurve_modifiers_new"));
    brna.def_function_ui_description(func, "Add a constraint to this object");
    parm = brna.def_pointer(func, "fmodifier", "FModifier", "", "New fmodifier");
    brna.def_function_return(func, parm);
    parm = brna.def_enum(func, "type", rna_enum_fmodifier_type_items, 1, "", "Constraint type to add");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "remove", Some("rna_FCurve_modifiers_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a modifier from this F-Curve");
    parm = brna.def_pointer(func, "modifier", "FModifier", "", "Removed modifier");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_fcurve_keyframe_points(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    static keyframe_flag_items: &[EnumPropertyItem] = &[
        item(INSERTKEY_REPLACE, "REPLACE", 0, "Replace", "Don't add any new keyframes, but just replace existing ones"),
        item(INSERTKEY_NEEDED, "NEEDED", 0, "Needed", "Only adds keyframes that are needed"),
        item(INSERTKEY_FAST, "FAST", 0, "Fast", "Fast keyframe insertion to avoid recalculating the curve each time"),
    ];
    brna.def_property_srna(cprop, "FCurveKeyframePoints");
    srna = brna.def_struct("FCurveKeyframePoints", None);
    brna.def_struct_sdna(srna, "FCurve");
    brna.def_struct_ui_text(srna, "Keyframe Points", "Collection of keyframe points");
    func = brna.def_function(srna, "insert", Some("rna_FKeyframe_points_insert"));
    brna.def_function_ui_description(func, "Add a keyframe point to a F-Curve");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    parm = brna.def_float(func, "frame", 0.0, -f32::MAX, f32::MAX, "", "X Value of this keyframe point", -f32::MAX, f32::MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float(func, "value", 0.0, -f32::MAX, f32::MAX, "", "Y Value of this keyframe point", -f32::MAX, f32::MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_enum_flag(func, "options", keyframe_flag_items, 0, "", "Keyframe options");
    brna.def_enum(func, "keyframe_type", rna_enum_beztriple_keyframe_type_items, BEZT_KEYTYPE_KEYFRAME, "", "Type of keyframe to insert");
    parm = brna.def_pointer(func, "keyframe", "Keyframe", "", "Newly created keyframe");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "add", Some("rna_FKeyframe_points_add"));
    brna.def_function_ui_description(func, "Add a keyframe point to a F-Curve");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    parm = brna.def_int(func, "count", 1, 0, INT_MAX, "Number", "Number of points to add to the spline", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "remove", Some("rna_FKeyframe_points_remove"));
    brna.def_function_ui_description(func, "Remove keyframe from an F-Curve");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "keyframe", "Keyframe", "", "Keyframe to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "fast", false, "Fast", "Fast keyframe removal to avoid recalculating the curve each time");
    func = brna.def_function(srna, "clear", Some("rna_FKeyframe_points_clear"));
    brna.def_function_ui_description(func, "Remove all keyframes from an F-Curve");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    func = brna.def_function(srna, "sort", Some("rna_FKeyframe_points_sort"));
    brna.def_function_ui_description(func, "Ensure all keyframe points are chronologically sorted");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    func = brna.def_function(srna, "deduplicate", Some("rna_FKeyframe_points_deduplicate"));
    brna.def_function_ui_description(func, "Ensure there are no duplicate keys. Assumes that the points have already been sorted");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    func = brna.def_function(srna, "handles_recalc", Some("rna_FKeyframe_points_handles_recalc"));
    brna.def_function_ui_description(func, "Update handles after modifications to the keyframe points, to update things like auto-clamping");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
}

fn rna_def_fcurve(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    static prop_mode_extend_items: &[EnumPropertyItem] = &[
        item(FCURVE_EXTRAPOLATE_CONSTANT, "CONSTANT", 0, "Constant", "Hold values of endpoint keyframes"),
        item(FCURVE_EXTRAPOLATE_LINEAR, "LINEAR", 0, "Linear", "Use slope of curve leading in/out of endpoint keyframes"),
    ];
    static prop_mode_color_items: &[EnumPropertyItem] = &[
        item(FCURVE_COLOR_AUTO_RAINBOW, "AUTO_RAINBOW", 0, "Auto Rainbow", "Cycle through the rainbow, trying to give each curve a unique color"),
        item(FCURVE_COLOR_AUTO_RGB, "AUTO_RGB", 0, "Auto XYZ to RGB", "Use axis colors for transform and color properties, and auto-rainbow for the rest"),
        item(FCURVE_COLOR_AUTO_YRGB, "AUTO_YRGB", 0, "Auto WXYZ to YRGB", "Use WXYZ axis colors for quaternion/axis-angle rotations, XYZ axis colors for other transform and color properties, and auto-rainbow for the rest"),
        item(FCURVE_COLOR_CUSTOM, "CUSTOM", 0, "User Defined", "Use custom hand-picked color for F-Curve"),
    ];
    srna = brna.def_struct("FCurve", None);
    brna.def_struct_ui_text(srna, "F-Curve", "F-Curve defining values of a period of time");
    brna.def_struct_ui_icon(srna, ICON_ANIM_DATA);
    brna.def_struct_path_func(srna, Some("rna_FCurve_path"));
    prop = brna.def_property(srna, "extrapolation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("extend"));
    brna.def_property_enum_items(prop, prop_mode_extend_items);
    brna.def_property_ui_text(prop, "Extrapolation", "Method used for evaluating value of F-Curve outside first and last keyframes");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FCurve_update_data"));
    prop = brna.def_property(srna, "driver", PROP_POINTER, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Driver", "Channel Driver (only set for Driver F-Curves)");
    prop = brna.def_property(srna, "group", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("grp"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_PTR_NO_OWNERSHIP);
    brna.def_property_ui_text(prop, "Group", "Action Group that this F-Curve belongs to");
    brna.def_property_pointer_funcs(prop, None, Some("rna_FCurve_group_set"), None, None);
    brna.def_property_update(prop, NC_ANIMATION, None);
    prop = brna.def_property(srna, "data_path", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_FCurve_RnaPath_get"), Some("rna_FCurve_RnaPath_length"), Some("rna_FCurve_RnaPath_set"));
    brna.def_property_ui_text(prop, "Data Path", "RNA Path to property affected by F-Curve");
    brna.def_property_update(prop, NC_ANIMATION, Some("rna_FCurve_update_data_relations"));
    prop = brna.def_property(srna, "array_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_ui_text(prop, "RNA Array Index", "Index to the specific property affected by F-Curve if applicable");
    brna.def_property_update(prop, NC_ANIMATION, Some("rna_FCurve_update_data_relations"));
    prop = brna.def_property(srna, "color_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_mode_color_items);
    brna.def_property_ui_text(prop, "Color Mode", "Method used to determine color of F-Curve in Graph Editor");
    brna.def_property_update(prop, NC_ANIMATION, None);
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Color", "Color of the F-Curve in the Graph Editor");
    brna.def_property_update(prop, NC_ANIMATION, None);
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FCURVE_SELECTED as i64);
    brna.def_property_ui_text(prop, "Select", "F-Curve is selected for editing");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_SELECTED, None);
    prop = brna.def_property(srna, "lock", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FCURVE_PROTECTED as i64);
    brna.def_property_ui_text(prop, "Lock", "F-Curve's settings cannot be edited");
    brna.def_property_update(prop, NC_ANIMATION | ND_ANIMCHAN | NA_EDITED, None);
    prop = brna.def_property(srna, "mute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FCURVE_MUTED as i64);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Muted", "Disable F-Curve evaluation");
    brna.def_property_update(prop, NC_ANIMATION | ND_ANIMCHAN | NA_EDITED, Some("rna_FCurve_update_eval"));
    prop = brna.def_property(srna, "hide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), FCURVE_VISIBLE as i64);
    brna.def_property_ui_text(prop, "Hide", "F-Curve and its keyframes are hidden in the Graph Editor graphs");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_GRAPH, None);
    prop = brna.def_property(srna, "auto_smoothing", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_fcurve_auto_smoothing_items);
    brna.def_property_ui_text(prop, "Auto Handle Smoothing", "Algorithm used to compute automatic handles");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME | NA_EDITED, Some("rna_FCurve_update_data"));
    prop = brna.def_property(srna, "is_valid", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), FCURVE_DISABLED as i64);
    brna.def_property_ui_text(prop, "Valid", "False when F-Curve could not be evaluated in past, so should be skipped when evaluating");
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME_PROP, None);
    prop = brna.def_property(srna, "is_empty", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_FCurve_is_empty_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Empty", "True if the curve contributes no animation due to lack of keyframes or useful modifiers, and should be deleted");
    prop = brna.def_property(srna, "sampled_points", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("fpt"), Some("totvert"));
    brna.def_property_struct_type(prop, "FCurveSample");
    brna.def_property_ui_text(prop, "Sampled Points", "Sampled animation data");
    prop = brna.def_property(srna, "keyframe_points", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("bezt"), Some("totvert"));
    brna.def_property_struct_type(prop, "Keyframe");
    brna.def_property_ui_text(prop, "Keyframes", "User-editable keyframes");
    rna_def_fcurve_keyframe_points(brna, prop);
    prop = brna.def_property(srna, "modifiers", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "FModifier");
    brna.def_property_ui_text(prop, "Modifiers", "Modifiers affecting the shape of the F-Curve");
    rna_def_fcurve_modifiers(brna, prop);
    func = brna.def_function(srna, "evaluate", Some("evaluate_fcurve"));
    brna.def_function_ui_description(func, "Evaluate F-Curve");
    parm = brna.def_float(func, "frame", 1.0, -f32::MAX, f32::MAX, "Frame", "Evaluate F-Curve at given frame", -f32::MAX, f32::MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float(func, "value", 0.0, -f32::MAX, f32::MAX, "Value", "Value of F-Curve specific frame", -f32::MAX, f32::MAX);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "update", Some("rna_FCurve_update_data_ex"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Ensure keyframes are sorted in chronological order and handles are set correctly");
    func = brna.def_function(srna, "range", Some("rna_FCurve_range"));
    brna.def_function_ui_description(func, "Get the time extents for F-Curve");
    parm = brna.def_float_vector(func, "range", 2, NO_FLOATS, -f32::MAX, f32::MAX, "Range", "Min/Max values", -f32::MAX, f32::MAX);
    brna.def_parameter_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_function_output(func, parm);
    func = brna.def_function(srna, "update_autoflags", Some("update_autoflags_fcurve"));
    brna.def_function_ui_description(func, "Update FCurve flags set automatically from affected property (currently, integer/discrete flags set when the property is not a float)");
    brna.def_function_flag(func, FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "data", "AnyType", "Data", "Data containing the property controlled by given FCurve");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    api_fcurves(brna, srna);
}

pub fn def_fcurve(brna: &mut BlenderRna) {
    rna_def_fcurve(brna);
    rna_def_fkeyframe(brna);
    rna_def_fpoint(brna);
    rna_def_drivertarget(brna);
    rna_def_drivervar(brna);
    rna_def_channeldriver(brna);
    rna_def_fmodifier(brna);
    rna_def_fmodifier_generator(brna);
    rna_def_fmodifier_function_generator(brna);
    rna_def_fmodifier_envelope(brna);
    rna_def_fmodifier_envelope_ctrl(brna);
    rna_def_fmodifier_cycles(brna);
    rna_def_fmodifier_limits(brna);
    rna_def_fmodifier_noise(brna);
    rna_def_fmodifier_stepped(brna);
    rna_def_fmodifier_smooth(brna);
}
