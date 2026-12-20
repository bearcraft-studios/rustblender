// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_shader_fx.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_object_shaderfx_type_items: &[EnumPropertyItem] = &[
    item(eShaderFxType_Blur, "FX_BLUR", ICON_SHADERFX, "Blur", "Apply Gaussian Blur to object"),
    item(eShaderFxType_Colorize, "FX_COLORIZE", ICON_SHADERFX, "Colorize", "Apply different tint effects"),
    item(eShaderFxType_Flip, "FX_FLIP", ICON_SHADERFX, "Flip", "Flip image"),
    item(eShaderFxType_Glow, "FX_GLOW", ICON_SHADERFX, "Glow", "Create a glow effect"),
    item(eShaderFxType_Pixel, "FX_PIXEL", ICON_SHADERFX, "Pixelate", "Pixelate image"),
    item(eShaderFxType_Rim, "FX_RIM", ICON_SHADERFX, "Rim", "Add a rim to the image"),
    item(eShaderFxType_Shadow, "FX_SHADOW", ICON_SHADERFX, "Shadow", "Create a shadow effect"),
    item(eShaderFxType_Swirl, "FX_SWIRL", ICON_SHADERFX, "Swirl", "Create a rotation distortion"),
    item(eShaderFxType_Wave, "FX_WAVE", ICON_SHADERFX, "Wave Distortion", "Apply sinusoidal deformation"),
];

pub(crate) static rna_enum_shaderfx_rim_modes_items: &[EnumPropertyItem] = &[
    item(eShaderFxRimMode_Normal, "NORMAL", 0, "Regular", ""),
    item(eShaderFxRimMode_Overlay, "OVERLAY", 0, "Overlay", ""),
    item(eShaderFxRimMode_Add, "ADD", 0, "Add", ""),
    item(eShaderFxRimMode_Subtract, "SUBTRACT", 0, "Subtract", ""),
    item(eShaderFxRimMode_Multiply, "MULTIPLY", 0, "Multiply", ""),
    item(eShaderFxRimMode_Divide, "DIVIDE", 0, "Divide", ""),
];

pub(crate) static rna_enum_shaderfx_glow_modes_items: &[EnumPropertyItem] = &[
    item(eShaderFxGlowMode_Luminance, "LUMINANCE", 0, "Luminance", ""),
    item(eShaderFxGlowMode_Color, "COLOR", 0, "Color", ""),
];

pub(crate) static rna_enum_shaderfx_colorize_modes_items: &[EnumPropertyItem] = &[
    item(eShaderFxColorizeMode_GrayScale, "GRAYSCALE", 0, "Gray Scale", ""),
    item(eShaderFxColorizeMode_Sepia, "SEPIA", 0, "Sepia", ""),
    item(eShaderFxColorizeMode_Duotone, "DUOTONE", 0, "Duotone", ""),
    item(eShaderFxColorizeMode_Transparent, "TRANSPARENT", 0, "Transparent", ""),
    item(eShaderFxColorizeMode_Custom, "CUSTOM", 0, "Custom", ""),
];

pub(crate) static rna_enum_glow_blend_modes_items: &[EnumPropertyItem] = &[
    item(eGplBlendMode_Regular, "REGULAR", 0, "Regular", ""),
    item(eGplBlendMode_Add, "ADD", 0, "Add", ""),
    item(eGplBlendMode_Subtract, "SUBTRACT", 0, "Subtract", ""),
    item(eGplBlendMode_Multiply, "MULTIPLY", 0, "Multiply", ""),
    item(eGplBlendMode_Divide, "DIVIDE", 0, "Divide", ""),
];

fn rna_def_shader_fx_blur(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ShaderFxBlur", Some("ShaderFx"));
    brna.def_struct_ui_text(srna, "Gaussian Blur Effect", "Gaussian Blur effect");
    brna.def_struct_sdna(srna, "BlurShaderFxData");
    brna.def_struct_ui_icon(srna, ICON_SHADERFX);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "size", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("radius"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Size", "Factor of Blur");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "samples", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("samples"));
    brna.def_property_range(prop, 0.0, 32.0);
    brna.def_property_ui_range(prop, 0.0, 32.0, 2.0, -1);
    brna.def_property_int_default(prop, 4);
    brna.def_property_ui_text(prop, "Samples", "Number of Blur Samples (zero, disable blur)");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "rotation", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("rotation"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_text(prop, "Rotation", "Rotation of the effect");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "use_dof_mode", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FX_BLUR_DOF_MODE as i64);
    brna.def_property_ui_text(prop, "Use as Depth Of Field", "Blur using camera depth of field");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_shader_fx_colorize(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ShaderFxColorize", Some("ShaderFx"));
    brna.def_struct_ui_text(srna, "Colorize Effect", "Colorize effect");
    brna.def_struct_sdna(srna, "ColorizeShaderFxData");
    brna.def_struct_ui_icon(srna, ICON_SHADERFX);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("factor"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Factor", "Mix factor");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "low_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_sdna(prop, None, Some("low_color"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Low Color", "First color used for effect");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "high_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_sdna(prop, None, Some("high_color"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "High Color", "Second color used for effect");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, rna_enum_shaderfx_colorize_modes_items);
    brna.def_property_ui_text(prop, "Mode", "Effect mode");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_shader_fx_wave(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_shaderfx_wave_type_items: &[EnumPropertyItem] = &[
        item(0, "HORIZONTAL", 0, "Horizontal", ""),
        item(1, "VERTICAL", 0, "Vertical", ""),
    ];
    srna = brna.def_struct("ShaderFxWave", Some("ShaderFx"));
    brna.def_struct_ui_text(srna, "Wave Deformation Effect", "Wave Deformation effect");
    brna.def_struct_sdna(srna, "WaveShaderFxData");
    brna.def_struct_ui_icon(srna, ICON_SHADERFX);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "orientation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("orientation"));
    brna.def_property_enum_items(prop, prop_shaderfx_wave_type_items);
    brna.def_property_ui_text(prop, "Orientation", "Direction of the wave");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "amplitude", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("amplitude"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Amplitude", "Amplitude of Wave");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "period", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("period"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Period", "Period of Wave");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "phase", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("phase"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_text(prop, "Phase", "Phase Shift of Wave");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_shader_fx_pixel(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ShaderFxPixel", Some("ShaderFx"));
    brna.def_struct_ui_text(srna, "Pixelate Effect", "Pixelate effect");
    brna.def_struct_sdna(srna, "PixelShaderFxData");
    brna.def_struct_ui_icon(srna, ICON_SHADERFX);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "size", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("size"));
    brna.def_property_range(prop, 1.0, SHRT_MAX as f64);
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "Size", "Pixel size");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "use_antialiasing", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), FX_PIXEL_FILTER_NEAREST as i64);
    brna.def_property_ui_text(prop, "Antialiasing", "Antialias pixels");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_shader_fx_rim(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ShaderFxRim", Some("ShaderFx"));
    brna.def_struct_ui_text(srna, "Rim Effect", "Rim effect");
    brna.def_struct_sdna(srna, "RimShaderFxData");
    brna.def_struct_ui_icon(srna, ICON_SHADERFX);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "offset", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("offset"));
    brna.def_property_range(prop, SHRT_MIN as f64, SHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Offset", "Offset of the rim");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "rim_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_sdna(prop, None, Some("rim_rgb"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Rim Color", "Color used for Rim");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "mask_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_sdna(prop, None, Some("mask_rgb"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Mask Color", "Color that must be kept");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, rna_enum_shaderfx_rim_modes_items);
    brna.def_property_ui_text(prop, "Mode", "Blend mode");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "blur", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("blur"));
    brna.def_property_range(prop, 0.0, SHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Blur", "Number of pixels for blurring rim (set to 0 to disable)");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "samples", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("samples"));
    brna.def_property_range(prop, 0.0, 32.0);
    brna.def_property_ui_range(prop, 0.0, 32.0, 2.0, -1);
    brna.def_property_int_default(prop, 4);
    brna.def_property_ui_text(prop, "Samples", "Number of Blur Samples (zero, disable blur)");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_shader_fx_shadow(brna: &mut BlenderRna) {
    static prop_shaderfx_shadow_type_items: &[EnumPropertyItem] = &[
        item(0, "HORIZONTAL", 0, "Horizontal", ""),
        item(1, "VERTICAL", 0, "Vertical", ""),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ShaderFxShadow", Some("ShaderFx"));
    brna.def_struct_ui_text(srna, "Shadow Effect", "Shadow effect");
    brna.def_struct_sdna(srna, "ShadowShaderFxData");
    brna.def_struct_ui_icon(srna, ICON_SHADERFX);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Object", "Object to determine center of rotation");
    brna.def_property_pointer_funcs(prop, None, Some("rna_ShadowShaderFx_object_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_ShaderFx_dependency_update"));
    prop = brna.def_property(srna, "offset", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("offset"));
    brna.def_property_range(prop, SHRT_MIN as f64, SHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Offset", "Offset of the shadow");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "scale", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("scale"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_text(prop, "Scale", "Scale of the shadow");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "shadow_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_sdna(prop, None, Some("shadow_rgba"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Shadow Color", "Color used for Shadow");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "orientation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("orientation"));
    brna.def_property_enum_items(prop, prop_shaderfx_shadow_type_items);
    brna.def_property_ui_text(prop, "Orientation", "Direction of the wave");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "amplitude", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("amplitude"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Amplitude", "Amplitude of Wave");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "period", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("period"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Period", "Period of Wave");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "phase", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("phase"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_text(prop, "Phase", "Phase Shift of Wave");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "rotation", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("rotation"));
    brna.def_property_range(prop, -6.283185307179586, 6.283185307179586);
    brna.def_property_ui_range(prop, -6.283185307179586, 6.283185307179586, 5.0, 2);
    brna.def_property_ui_text(prop, "Rotation", "Rotation around center or object");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "blur", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("blur"));
    brna.def_property_range(prop, 0.0, SHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Blur", "Number of pixels for blurring shadow (set to 0 to disable)");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "samples", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("samples"));
    brna.def_property_range(prop, 0.0, 32.0);
    brna.def_property_ui_range(prop, 0.0, 32.0, 2.0, -1);
    brna.def_property_int_default(prop, 4);
    brna.def_property_ui_text(prop, "Samples", "Number of Blur Samples (zero, disable blur)");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "use_object", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FX_SHADOW_USE_OBJECT as i64);
    brna.def_property_ui_text(prop, "Use Object", "Use object as center of rotation");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "use_wave", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FX_SHADOW_USE_WAVE as i64);
    brna.def_property_ui_text(prop, "Wave", "Use wave effect");
    brna.def_property_translation_context(prop, Some("GPencil"));
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_shader_fx_glow(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ShaderFxGlow", Some("ShaderFx"));
    brna.def_struct_ui_text(srna, "Glow Effect", "Glow effect");
    brna.def_struct_sdna(srna, "GlowShaderFxData");
    brna.def_struct_ui_icon(srna, ICON_SHADERFX);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "glow_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_sdna(prop, None, Some("glow_color"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Glow Color", "Color used for generated glow");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "opacity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("glow_color[3]"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Opacity", "Effect Opacity");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "select_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_sdna(prop, None, Some("select_color"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Select Color", "Color selected to apply glow");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, rna_enum_shaderfx_glow_modes_items);
    brna.def_property_ui_text(prop, "Mode", "Glow mode");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "threshold", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("threshold"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Threshold", "Limit to select color for glow effect");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "size", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("blur"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Size", "Size of the effect");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "samples", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("samples"));
    brna.def_property_range(prop, 1.0, 32.0);
    brna.def_property_ui_range(prop, 1.0, 32.0, 2.0, -1);
    brna.def_property_int_default(prop, 4);
    brna.def_property_ui_text(prop, "Samples", "Number of Blur Samples");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "use_glow_under", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FX_GLOW_USE_ALPHA as i64);
    brna.def_property_ui_text(prop, "Glow Under", "Glow only areas with alpha (not supported with Regular blend mode)");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "rotation", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("rotation"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_text(prop, "Rotation", "Rotation of the effect");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "blend_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("blend_mode"));
    brna.def_property_enum_items(prop, rna_enum_glow_blend_modes_items);
    brna.def_property_ui_text(prop, "Blend Mode", "Blend mode");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_shader_fx_swirl(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ShaderFxSwirl", Some("ShaderFx"));
    brna.def_struct_ui_text(srna, "Swirl Effect", "Swirl effect");
    brna.def_struct_sdna(srna, "SwirlShaderFxData");
    brna.def_struct_ui_icon(srna, ICON_SHADERFX);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "radius", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("radius"));
    brna.def_property_range(prop, 0.0, SHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Radius", "Radius to apply");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("angle"));
    brna.def_property_range(prop, -31.41592653589793, 31.41592653589793);
    brna.def_property_ui_range(prop, -31.41592653589793, 31.41592653589793, 5.0, 2);
    brna.def_property_ui_text(prop, "Angle", "Angle of rotation");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "use_transparent", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FX_SWIRL_MAKE_TRANSPARENT as i64);
    brna.def_property_ui_text(prop, "Transparent", "Make image transparent outside of radius");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Object", "Object to determine center location");
    brna.def_property_pointer_funcs(prop, None, Some("rna_SwirlShaderFx_object_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_ShaderFx_dependency_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_shader_fx_flip(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ShaderFxFlip", Some("ShaderFx"));
    brna.def_struct_ui_text(srna, "Flip Effect", "Flip effect");
    brna.def_struct_sdna(srna, "FlipShaderFxData");
    brna.def_struct_ui_icon(srna, ICON_SHADERFX);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "use_flip_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FX_FLIP_HORIZONTAL as i64);
    brna.def_property_ui_text(prop, "Horizontal", "Flip image horizontally");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    prop = brna.def_property(srna, "use_flip_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FX_FLIP_VERTICAL as i64);
    brna.def_property_ui_text(prop, "Vertical", "Flip image vertically");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    brna.define_lib_overridable(false);
}

pub fn def_shader_fx(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ShaderFx", None);
    brna.def_struct_ui_text(srna, "ShaderFx", "Effect affecting the Grease Pencil object");
    brna.def_struct_refine_func(srna, Some("rna_ShaderFx_refine"));
    brna.def_struct_path_func(srna, Some("rna_ShaderFx_path"));
    brna.def_struct_sdna(srna, "ShaderFxData");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, None, None, Some("rna_ShaderFx_name_set"));
    brna.def_property_ui_text(prop, "Name", "Effect name");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX | NA_RENAME, None);
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, rna_enum_object_shaderfx_type_items);
    brna.def_property_ui_text(prop, "Type", "");
    brna.def_property_translation_context(prop, Some("ID"));
    prop = brna.def_property(srna, "show_viewport", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), eShaderFxMode_Realtime as i64);
    brna.def_property_ui_text(prop, "Realtime", "Display effect in viewport");
    brna.def_property_flag(prop, PROP_LIB_EXCEPTION);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    brna.def_property_ui_icon(prop, ICON_RESTRICT_VIEW_ON, 1);
    prop = brna.def_property(srna, "show_render", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), eShaderFxMode_Render as i64);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Render", "Use effect during render");
    brna.def_property_ui_icon(prop, ICON_RESTRICT_RENDER_ON, 1);
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, None);
    prop = brna.def_property(srna, "show_in_editmode", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), eShaderFxMode_Editmode as i64);
    brna.def_property_ui_text(prop, "Edit Mode", "Display effect in Edit mode");
    brna.def_property_update(prop, NC_OBJECT | ND_SHADERFX, Some("rna_ShaderFx_update"));
    brna.def_property_ui_icon(prop, ICON_EDITMODE_HLT, 0);
    prop = brna.def_property(srna, "show_expanded", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_boolean_sdna(prop, None, Some("ui_expand_flag"), 0);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Expanded", "Set effect expansion in the user interface");
    brna.def_property_ui_icon(prop, ICON_RIGHTARROW, 1);
    rna_def_shader_fx_blur(brna);
    rna_def_shader_fx_colorize(brna);
    rna_def_shader_fx_wave(brna);
    rna_def_shader_fx_pixel(brna);
    rna_def_shader_fx_rim(brna);
    rna_def_shader_fx_shadow(brna);
    rna_def_shader_fx_glow(brna);
    rna_def_shader_fx_swirl(brna);
    rna_def_shader_fx_flip(brna);
}
