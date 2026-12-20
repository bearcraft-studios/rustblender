// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_material.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_ramp_blend_items: &[EnumPropertyItem] = &[
    item(MA_RAMP_BLEND, "MIX", 0, "Mix", ""),
    item_opt(0, "", 0, None, None),
    item(MA_RAMP_DARK, "DARKEN", 0, "Darken", ""),
    item(MA_RAMP_MULT, "MULTIPLY", 0, "Multiply", ""),
    item(MA_RAMP_BURN, "BURN", 0, "Color Burn", ""),
    item_opt(0, "", 0, None, None),
    item(MA_RAMP_LIGHT, "LIGHTEN", 0, "Lighten", ""),
    item(MA_RAMP_SCREEN, "SCREEN", 0, "Screen", ""),
    item(MA_RAMP_DODGE, "DODGE", 0, "Color Dodge", ""),
    item(MA_RAMP_ADD, "ADD", 0, "Add", ""),
    item_opt(0, "", 0, None, None),
    item(MA_RAMP_OVERLAY, "OVERLAY", 0, "Overlay", ""),
    item(MA_RAMP_SOFT, "SOFT_LIGHT", 0, "Soft Light", ""),
    item(MA_RAMP_LINEAR, "LINEAR_LIGHT", 0, "Linear Light", ""),
    item_opt(0, "", 0, None, None),
    item(MA_RAMP_DIFF, "DIFFERENCE", 0, "Difference", ""),
    item(MA_RAMP_EXCLUSION, "EXCLUSION", 0, "Exclusion", ""),
    item(MA_RAMP_SUB, "SUBTRACT", 0, "Subtract", ""),
    item(MA_RAMP_DIV, "DIVIDE", 0, "Divide", ""),
    item_opt(0, "", 0, None, None),
    item(MA_RAMP_HUE, "HUE", 0, "Hue", ""),
    item(MA_RAMP_SAT, "SATURATION", 0, "Saturation", ""),
    item(MA_RAMP_COLOR, "COLOR", 0, "Color", ""),
    item(MA_RAMP_VAL, "VALUE", 0, "Value", ""),
];

fn rna_def_material_display(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "diffuse_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("r"));
    brna.def_property_array(prop, 4);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Diffuse Color", "Diffuse color of the material");
    static diffuse_color_default: &[f32] = &[0.8, 0.8, 0.8, 1.0];
    brna.def_property_float_array_default(prop, diffuse_color_default);
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "specular_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("specr"));
    brna.def_property_array(prop, 3);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Specular Color", "Specular color of the material");
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "roughness", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("roughness"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Roughness", "Roughness of the material");
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "specular_intensity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("spec"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Specular", "How intense (bright) the specular reflection is");
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "metallic", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("metallic"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Metallic", "Amount of mirror reflection for raytrace");
    brna.def_property_update(prop, 0, Some("rna_Material_update"));
    prop = brna.def_property(srna, "line_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("line_col"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Line Color", "Line color used for Freestyle line rendering");
    brna.def_property_update(prop, 0, Some("rna_Material_update"));
    prop = brna.def_property(srna, "line_priority", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("line_priority"));
    brna.def_property_range(prop, 0.0, 32767.0);
    brna.def_property_ui_text(prop, "Line Priority", "The line color of a higher priority is used at material boundaries");
    brna.def_property_update(prop, 0, Some("rna_Material_update"));
}

fn rna_def_material_greasepencil(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static gpcolordata_mode_types_items: &[EnumPropertyItem] = &[
        item(GP_MATERIAL_MODE_LINE, "LINE", 0, "Line", "Draw strokes using a continuous line"),
        item(GP_MATERIAL_MODE_DOT, "DOTS", 0, "Dots", "Draw strokes using separated dots"),
        item(GP_MATERIAL_MODE_SQUARE, "BOX", 0, "Squares", "Draw strokes using separated squares"),
    ];
    static stroke_style_items: &[EnumPropertyItem] = &[
        item(GP_MATERIAL_STROKE_STYLE_SOLID, "SOLID", 0, "Solid", "Draw strokes with solid color"),
        item(GP_MATERIAL_STROKE_STYLE_TEXTURE, "TEXTURE", 0, "Texture", "Draw strokes using texture"),
    ];
    static fill_style_items: &[EnumPropertyItem] = &[
        item(GP_MATERIAL_FILL_STYLE_SOLID, "SOLID", 0, "Solid", "Fill area with solid color"),
        item(GP_MATERIAL_FILL_STYLE_GRADIENT, "GRADIENT", 0, "Gradient", "Fill area with gradient color"),
        item(GP_MATERIAL_FILL_STYLE_TEXTURE, "TEXTURE", 0, "Texture", "Fill area with image texture"),
    ];
    static fill_gradient_items: &[EnumPropertyItem] = &[
        item(GP_MATERIAL_GRADIENT_LINEAR, "LINEAR", 0, "Linear", "Fill area with gradient color"),
        item(GP_MATERIAL_GRADIENT_RADIAL, "RADIAL", 0, "Radial", "Fill area with radial gradient"),
    ];
    static alignment_draw_items: &[EnumPropertyItem] = &[
        item(GP_MATERIAL_FOLLOW_PATH, "PATH", 0, "Path", "Follow stroke drawing path and object rotation"),
        item(GP_MATERIAL_FOLLOW_OBJ, "OBJECT", 0, "Object", "Follow object rotation only"),
        item(GP_MATERIAL_FOLLOW_FIXED, "FIXED", 0, "Fixed", "Do not follow drawing path or object rotation and keeps aligned with viewport"),
    ];
    static placement_mode_items: &[EnumPropertyItem] = &[
        item(GP_MATERIAL_PLACEMENT_COUNT, "COUNT", 0, "Count", "Place dots evenly along each segment of the stroke"),
        item(GP_MATERIAL_PLACEMENT_RADIUS, "RADIUS", 0, "Radius", "Place dots evenly with respect to radius"),
        item(GP_MATERIAL_PLACEMENT_DENSITY, "DENSITY", 0, "Density", "Place dots evenly along the length of the stroke"),
    ];
    srna = brna.def_struct("MaterialGPencilStyle", None);
    brna.def_struct_sdna(srna, "MaterialGPencilStyle");
    brna.def_struct_ui_text(srna, "Grease Pencil Color", "");
    brna.def_struct_path_func(srna, Some("rna_GpencilColorData_path"));
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("stroke_rgba"));
    brna.def_property_array(prop, 4);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Color", "");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "fill_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("fill_rgba"));
    brna.def_property_array(prop, 4);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Fill Color", "Color for filling region bounded by each stroke");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "mix_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("mix_rgba"));
    brna.def_property_array(prop, 4);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Mix Color", "Color for mixing with primary filling color");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    brna.def_property_deprecated(prop, "Unused but kept for compatibility with older versions of Blender.", 503, 600);
    prop = brna.def_property(srna, "gradient", PROP_POINTER, PROP_NEVER_NULL as i32);
    brna.def_property_pointer_sdna(prop, None, Some("gradient"));
    brna.def_property_pointer_funcs(prop, Some("rna_grease_pencil_gradient_get"), None, None, None);
    brna.def_property_struct_type(prop, "ColorRamp");
    brna.def_property_ui_text(prop, "Gradient", "");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "mix_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("mix_factor"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Mix", "Mix Factor");
    brna.def_property_translation_context(prop, Some("GPencil"));
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "mix_stroke_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("mix_stroke_factor"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Mix", "Mix Stroke Factor");
    brna.def_property_translation_context(prop, Some("GPencil"));
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "texture_angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("texture_angle"));
    brna.def_property_ui_text(prop, "Angle", "Texture Orientation Angle");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "texture_scale", PROP_FLOAT, PROP_COORDS);
    brna.def_property_float_sdna(prop, None, Some("texture_scale"));
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "Scale", "Scale Factor for Texture");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "texture_offset", PROP_FLOAT, PROP_COORDS);
    brna.def_property_float_sdna(prop, None, Some("texture_offset"));
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "Offset", "Shift Texture in 2d Space");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "pixel_size", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("texture_pixsize"));
    brna.def_property_range(prop, 1.0, 5000.0);
    brna.def_property_ui_text(prop, "UV Factor", "Texture Pixel Size factor along the stroke");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "hide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_MATERIAL_HIDE as i64);
    brna.def_property_ui_icon(prop, ICON_HIDE_OFF, -1);
    brna.def_property_ui_text(prop, "Hide", "Set color Visibility");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "lock", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_MATERIAL_LOCKED as i64);
    brna.def_property_ui_icon(prop, ICON_UNLOCKED, 1);
    brna.def_property_ui_text(prop, "Locked", "Protect color from further editing and/or frame changes");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "ghost", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_MATERIAL_HIDE_ONIONSKIN as i64);
    brna.def_property_ui_icon(prop, ICON_GHOST_ENABLED, 0);
    brna.def_property_ui_text(prop, "Show in Ghosts", "Display strokes using this color when showing onion skins");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "texture_clamp", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_MATERIAL_TEX_CLAMP as i64);
    brna.def_property_ui_text(prop, "Clamp", "Do not repeat texture and clamp to one instance only");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "flip", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_MATERIAL_FLIP_FILL as i64);
    brna.def_property_ui_text(prop, "Flip", "Flip filling colors");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    brna.def_property_deprecated(prop, "Unused but kept for compatibility with older versions of Blender.", 503, 600);
    prop = brna.def_property(srna, "use_overlap_strokes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_MATERIAL_DISABLE_STENCIL as i64);
    brna.def_property_ui_text(prop, "Self Overlap", "Disable stencil and overlap self intersections with alpha materials");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "use_stroke_holdout", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_MATERIAL_IS_STROKE_HOLDOUT as i64);
    brna.def_property_ui_text(prop, "Holdout", "Remove the color from underneath this stroke by using it as a mask");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "use_fill_holdout", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_MATERIAL_IS_FILL_HOLDOUT as i64);
    brna.def_property_ui_text(prop, "Holdout", "Remove the color from underneath this stroke by using it as a mask");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "show_stroke", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_MATERIAL_STROKE_SHOW as i64);
    brna.def_property_ui_text(prop, "Show Stroke", "Show stroke lines of this material");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    brna.def_property_deprecated(prop, "Unused but kept for compatibility with older versions of Blender.", 501, 600);
    prop = brna.def_property(srna, "show_fill", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_MATERIAL_FILL_SHOW as i64);
    brna.def_property_ui_text(prop, "Show Fill", "Show stroke fills of this material");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    brna.def_property_deprecated(prop, "Unused but kept for compatibility with older versions of Blender.", 501, 600);
    prop = brna.def_property(srna, "alignment_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("alignment_mode"));
    brna.def_property_enum_items(prop, alignment_draw_items);
    brna.def_property_ui_text(prop, "Alignment", "Defines how align Dots and Boxes with drawing path and object rotation");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "alignment_rotation", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("alignment_rotation"));
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, -1.5707964, 1.5707964);
    brna.def_property_ui_range(prop, -1.5707964, 1.5707964, 10.0, 3);
    brna.def_property_ui_text(prop, "Rotation", "Additional rotation applied to dots and square texture of strokes");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "placement_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("placement_mode"));
    brna.def_property_enum_items(prop, placement_mode_items);
    brna.def_property_enum_default(prop, GP_MATERIAL_PLACEMENT_RADIUS);
    brna.def_property_ui_text(prop, "Placement", "Defines how Dots or Squares are placed along strokes");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "placement_count", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("placement_count"));
    brna.def_property_range(prop, 1.0, f64::from(i32::MAX));
    brna.def_property_ui_text(prop, "Count", "Number of dots placed per segment");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "placement_radius_spacing", PROP_FLOAT, PROP_PERCENTAGE);
    brna.def_property_float_sdna(prop, None, Some("placement_radius_spacing"));
    brna.def_property_float_default(prop, 100.0);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 1.0, 200.0, 10.0, 0);
    brna.def_property_ui_text(prop, "Spacing", "Spacing between dots as a percentage of the diameter");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "placement_density", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("placement_density"));
    brna.def_property_float_default(prop, 10.0);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Density", "Density of dots along the stroke");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "use_randomization", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), -32768);
    brna.def_property_ui_text(prop, "Randomization", "Use material randomization");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "random_size_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("random_size_factor"));
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Size", "Randomize the size");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "random_strength_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("random_strength_factor"));
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Strength", "Randomize strength");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "random_rotation_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("random_rotation_factor"));
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Rotation", "Randomize texture rotation");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "random_hue_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("random_hue_factor"));
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Hue", "Randomize color hue");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "random_saturation_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("random_saturation_factor"));
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Saturation", "Randomize color saturation");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "random_value_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("random_value_factor"));
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Value", "Randomize color value");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "random_noise_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("random_noise_scale"));
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 2.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Noise Scale", "Scale the noise frequency");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "pass_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("index"));
    brna.def_property_ui_text(prop, "Pass Index", "Identifier that can be used with some modifiers to restrict their influence to only certain materials");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, gpcolordata_mode_types_items);
    brna.def_property_ui_text(prop, "Line Type", "Select line type for strokes");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "stroke_style", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("stroke_style"));
    brna.def_property_enum_items(prop, stroke_style_items);
    brna.def_property_ui_text(prop, "Stroke Style", "Select style used to draw strokes");
    brna.def_property_translation_context(prop, Some("GPencil"));
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "stroke_image", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("sima"));
    brna.def_property_pointer_funcs(prop, None, Some("rna_GpencilColorData_stroke_image_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Image", "");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "fill_style", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("fill_style"));
    brna.def_property_enum_items(prop, fill_style_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_grease_pencil_fill_style_set"), None);
    brna.def_property_ui_text(prop, "Fill Style", "Select style used to fill strokes");
    brna.def_property_translation_context(prop, Some("GPencil"));
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "gradient_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("gradient_type"));
    brna.def_property_enum_items(prop, fill_gradient_items);
    brna.def_property_ui_text(prop, "Gradient Type", "Select type of gradient used to fill strokes");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "fill_image", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("ima"));
    brna.def_property_pointer_funcs(prop, None, Some("rna_GpencilColorData_fill_image_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Image", "");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialGpencil_update"));
    prop = brna.def_property(srna, "is_stroke_visible", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_GpencilColorData_is_stroke_visible_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Is Stroke Visible", "True when opacity of stroke is set high enough to be visible");
    prop = brna.def_property(srna, "is_fill_visible", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_GpencilColorData_is_fill_visible_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Is Fill Visible", "True when opacity of fill is set high enough to be visible");
}

fn rna_def_material_lineart(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MaterialLineArt", None);
    brna.def_struct_sdna(srna, "MaterialLineArt");
    brna.def_struct_ui_text(srna, "Material Line Art", "");
    brna.def_struct_path_func(srna, Some("rna_MaterialLineArt_path"));
    prop = brna.def_property(srna, "use_material_mask", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_default(prop, false);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), LRT_MATERIAL_MASK_ENABLED as i64);
    brna.def_property_ui_text(prop, "Use Material Mask", "Use material masks to filter out occluded strokes");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialLineArt_update"));
    prop = brna.def_property(srna, "use_material_mask_bits", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_default(prop, false);
    brna.def_property_boolean_bitset_array_sdna(prop, None, Some("material_mask_bits"), 1 << 0, 8);
    brna.def_property_ui_text(prop, "Mask", "");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialLineArt_update"));
    prop = brna.def_property(srna, "mat_occlusion", PROP_INT, PROP_NONE);
    brna.def_property_ui_range(prop, 0.0, 5.0, 1.0, 1);
    brna.def_property_ui_text(prop, "Effectiveness", "Faces with this material will behave as if it has set number of layers in occlusion");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialLineArt_update"));
    prop = brna.def_property(srna, "intersection_priority", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 255.0);
    brna.def_property_ui_text(prop, "Intersection Priority", "The intersection line will be included into the object with the higher intersection priority value");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialLineArt_update"));
    prop = brna.def_property(srna, "use_intersection_priority_override", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_default(prop, false);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), LRT_MATERIAL_CUSTOM_INTERSECTION_PRIORITY as i64);
    brna.def_property_ui_text(prop, "Use Intersection Priority", "Override object and collection intersection priority value");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_MaterialLineArt_update"));
}

pub fn def_material(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static preview_type_items: &[EnumPropertyItem] = &[
        item(MA_FLAT, "FLAT", ICON_MATPLANE, "Flat", "Flat XY plane"),
        item(MA_SPHERE, "SPHERE", ICON_MATSPHERE, "Sphere", "Sphere"),
        item(MA_CUBE, "CUBE", ICON_MATCUBE, "Cube", "Cube"),
        item(MA_HAIR, "HAIR", ICON_CURVES, "Hair", "Hair strands"),
        item(MA_SHADERBALL, "SHADERBALL", ICON_MATSHADERBALL, "Shader Ball", "Shader ball"),
        item(MA_CLOTH, "CLOTH", ICON_MATCLOTH, "Cloth", "Cloth"),
        item(MA_FLUID, "FLUID", ICON_MATFLUID, "Fluid", "Fluid"),
    ];
    static prop_eevee_volume_isect_method_items: &[EnumPropertyItem] = &[
        item(MA_VOLUME_ISECT_FAST, "FAST", 0, "Fast", "Each face is considered as a medium interface. Gives correct results for manifold geometry that contains no inner parts."),
        item(MA_VOLUME_ISECT_ACCURATE, "ACCURATE", 0, "Accurate", "Faces are considered as medium interface only when they have different consecutive facing. Gives correct results as long as the max ray depth is not exceeded. Have significant memory overhead compared to the fast method."),
    ];
    static prop_eevee_thickness_method_items: &[EnumPropertyItem] = &[
        item(MA_THICKNESS_SPHERE, "SPHERE", 0, "Sphere", "Approximate the object as a sphere whose diameter is equal to the thickness defined by the node tree"),
        item(MA_THICKNESS_SLAB, "SLAB", 0, "Slab", "Approximate the object as an infinite slab of thickness defined by the node tree"),
    ];
    static prop_eevee_blend_items: &[EnumPropertyItem] = &[
        item(MA_BM_SOLID, "OPAQUE", 0, "Opaque", "Render surface without transparency"),
        item(MA_BM_CLIP, "CLIP", 0, "Alpha Clip", "Use the alpha threshold to clip the visibility (binary visibility)"),
        item(MA_BM_HASHED, "HASHED", 0, "Alpha Hashed", "Use noise to dither the binary visibility (works well with multi-samples)"),
        item(MA_BM_BLEND, "BLEND", 0, "Alpha Blend", "Render polygon transparent, depending on alpha channel of the texture"),
    ];
    static prop_eevee_surface_render_method_items: &[EnumPropertyItem] = &[
        item(MA_SURFACE_METHOD_DEFERRED, "DITHERED", 0, "Dithered", "Allows for grayscale hashed transparency, and compatible with render passes and raytracing. Also known as deferred rendering."),
        item(MA_SURFACE_METHOD_FORWARD, "BLENDED", 0, "Blended", "Allows for colored transparency, but incompatible with render passes and raytracing. Also known as forward rendering."),
    ];
    static prop_displacement_method_items: &[EnumPropertyItem] = &[
        item(MA_DISPLACEMENT_BUMP, "BUMP", 0, "Bump Only", "Bump mapping to simulate the appearance of displacement"),
        item(MA_DISPLACEMENT_DISPLACE, "DISPLACEMENT", 0, "Displacement Only", "Use true displacement of surface only, requires fine subdivision"),
        item(MA_DISPLACEMENT_BOTH, "BOTH", 0, "Displacement and Bump", "Combination of true displacement and bump mapping for finer detail"),
    ];
    srna = brna.def_struct("Material", Some("ID"));
    brna.def_struct_ui_text(srna, "Material", "Material data-block to define the appearance of geometric objects for rendering");
    brna.def_struct_ui_icon(srna, ICON_MATERIAL_DATA);
    prop = brna.def_property(srna, "surface_render_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_eevee_surface_render_method_items);
    brna.def_property_ui_text(prop, "Surface Render Method", "Controls the blending and the compatibility with certain features");
    brna.def_property_enum_funcs(prop, None, Some("rna_Material_render_method_set"), None);
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "displacement_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_displacement_method_items);
    brna.def_property_ui_text(prop, "Displacement Method", "Method to use for the displacement");
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "blend_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_eevee_blend_items);
    brna.def_property_ui_text(prop, "Blend Mode", "Blend Mode for Transparent Faces (Deprecated: use 'surface_render_method')");
    brna.def_property_enum_funcs(prop, Some("rna_Material_blend_method_get"), Some("rna_Material_blend_method_set"), None);
    brna.def_property_translation_context(prop, Some("Material"));
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "alpha_threshold", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Clip Threshold", "A pixel is rendered only if its alpha value is above this threshold");
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "use_transparency_overlap", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("blend_flag"), MA_BL_HIDE_BACKFACE as i64);
    brna.def_property_ui_text(prop, "Use Transparency Overlap", "Render multiple transparent layers (may introduce transparency sorting problems)");
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "show_transparent_back", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("blend_flag"), MA_BL_HIDE_BACKFACE as i64);
    brna.def_property_ui_text(prop, "Show Backface", "Render multiple transparent layers (may introduce transparency sorting problems) (Deprecated: use 'use_tranparency_overlap')");
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "use_backface_culling", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("blend_flag"), MA_BL_CULL_BACKFACE as i64);
    brna.def_property_ui_text(prop, "Backface Culling", "Use back face culling to hide the back side of faces");
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "use_backface_culling_shadow", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("blend_flag"), MA_BL_CULL_BACKFACE_SHADOW as i64);
    brna.def_property_ui_text(prop, "Shadow Backface Culling", "Use back face culling when casting shadows");
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "use_backface_culling_lightprobe_volume", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("blend_flag"), MA_BL_LIGHTPROBE_VOLUME_DOUBLE_SIDED as i64);
    brna.def_property_ui_text(prop, "Light Probe Volume Backface Culling", "Consider material single sided for light probe volume capture. Additionally helps rejecting probes inside the object to avoid light leaks.");
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "use_transparent_shadow", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("blend_flag"), MA_BL_TRANSPARENT_SHADOW as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_Material_transparent_shadow_set"));
    brna.def_property_ui_text(prop, "Transparent Shadows", "Use transparent shadows for this material if it contains a Transparent BSDF, disabling will render faster but not give accurate shadows");
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "use_raytrace_refraction", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("blend_flag"), MA_BL_SS_REFRACTION as i64);
    brna.def_property_ui_text(prop, "Raytrace Transmission", "Use raytracing to determine transmitted color instead of using only light probes. This prevents the surface from contributing to the lighting of surfaces not using this setting.");
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "use_screen_refraction", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("blend_flag"), MA_BL_SS_REFRACTION as i64);
    brna.def_property_ui_text(prop, "Raytrace Transmission", "Use raytracing to determine transmitted color instead of using only light probes. This prevents the surface from contributing to the lighting of surfaces not using this setting. Deprecated: use 'use_raytrace_refraction'.");
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "use_sss_translucency", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("blend_flag"), MA_BL_TRANSLUCENCY as i64);
    brna.def_property_ui_text(prop, "Subsurface Translucency", "Add translucency effect to subsurface (Deprecated)");
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "refraction_depth", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("refract_depth"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Refraction Depth", "Approximate the thickness of the object to compute two refraction events (0 is disabled) (Deprecated)");
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "thickness_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_eevee_thickness_method_items);
    brna.def_property_ui_text(prop, "Thickness Mode", "Approximation used to model the light interactions inside the object");
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "use_thickness_from_shadow", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("blend_flag"), -128);
    brna.def_property_ui_text(prop, "Thickness From Shadow", "Use the shadow maps from shadow casting lights to refine the thickness defined by the material node tree");
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "volume_intersection_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_eevee_volume_isect_method_items);
    brna.def_property_ui_text(prop, "Volume Intersection Method", "Determines which inner part of the mesh will produce volumetric effect");
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "max_vertex_displacement", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("inflate_bounds"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Max Vertex Displacement", "The max distance a vertex can be displaced. Displacements over this threshold may cause visibility issues.");
    brna.def_property_update(prop, 0, Some("rna_Material_draw_update"));
    prop = brna.def_property(srna, "preview_render_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("pr_type"));
    brna.def_property_enum_items(prop, preview_type_items);
    brna.def_property_ui_text(prop, "Preview Render Type", "Type of preview render");
    brna.def_property_translation_context(prop, Some("Material"));
    brna.def_property_update(prop, 0, Some("rna_Material_update_previews"));
    prop = brna.def_property(srna, "use_preview_world", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("pr_flag"), MA_PREVIEW_WORLD as i64);
    brna.def_property_ui_text(prop, "Preview World", "Use the current world background to light the preview render");
    brna.def_property_update(prop, 0, Some("rna_Material_update_previews"));
    prop = brna.def_property(srna, "pass_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("index"));
    brna.def_property_ui_text(prop, "Pass Index", "Index number for the \"Material Index\" render pass");
    brna.def_property_update(prop, NC_OBJECT, Some("rna_Material_update"));
    prop = brna.def_property(srna, "node_tree", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("nodetree"));
    brna.def_property_clear_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Node Tree", "Node tree for node based materials");
    prop = brna.def_property(srna, "use_nodes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("use_nodes"), 1);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Use Nodes", "Use shader nodes to render the material");
    brna.def_property_boolean_funcs(prop, Some("rna_Material_use_nodes_get"), Some("rna_Material_use_nodes_set"));
    brna.def_property_deprecated(prop, "Unused but kept for compatibility reasons. Setting the property has no effect, and getting it always returns True.", 500, 600);
    rna_def_animdata_common(brna, srna);
    rna_def_texpaint_slots(brna, srna);
    rna_def_material_display(brna, srna);
    prop = brna.def_property(srna, "grease_pencil", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("gp_style"));
    brna.def_property_ui_text(prop, "Grease Pencil Settings", "Grease Pencil color settings for material");
    prop = brna.def_property(srna, "is_grease_pencil", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_is_grease_pencil_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Is Grease Pencil", "True if this material has Grease Pencil data");
    prop = brna.def_property(srna, "lineart", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("lineart"));
    brna.def_property_ui_text(prop, "Line Art Settings", "Line Art settings for material");
    rna_def_material_greasepencil(brna);
    rna_def_material_lineart(brna);
    api_material(brna, srna);
}

fn rna_def_texture_slots(brna: &mut BlenderRna, cprop: PropId, structname: &'static str, structname_slots: &'static str) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, structname_slots);
    srna = brna.def_struct(structname_slots, None);
    brna.def_struct_sdna(srna, "ID");
    brna.def_struct_ui_text(srna, "Texture Slots", "Collection of texture slots");
    func = brna.def_function(srna, "add", Some("rna_mtex_texture_slots_add"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_NO_SELF | FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "mtex", structname, "", "The newly initialized mtex");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "create", Some("rna_mtex_texture_slots_create"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_NO_SELF | FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    parm = brna.def_int(func, "index", 0, 0, INT_MAX, "Index", "Slot index to initialize", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "mtex", structname, "", "The newly initialized mtex");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "clear", Some("rna_mtex_texture_slots_clear"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_NO_SELF | FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    parm = brna.def_int(func, "index", 0, 0, INT_MAX, "Index", "Slot index to clear", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn rna_def_mtex_common(brna: &mut BlenderRna, srna: StructId, begin: &'static str, activeget: &'static str, activeset: &'static str, activeeditable: Option<&'static str>, structname: &'static str, structname_slots: &'static str, update: &'static str, update_index: Option<&'static str>) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "texture_slots", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, structname);
    brna.def_property_collection_funcs(prop, Some(begin), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_dereference_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Textures", "Texture slots defining the mapping and influence of textures");
    rna_def_texture_slots(brna, prop, structname, structname_slots);
    prop = brna.def_property(srna, "active_texture", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Texture");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    if activeeditable.is_some() {
        brna.def_property_editable_func(prop, activeeditable);
    }
    brna.def_property_pointer_funcs(prop, Some(activeget), Some(activeset), None, None);
    brna.def_property_ui_text(prop, "Active Texture", "Active texture slot being displayed");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING_LINKS, Some(update));
    prop = brna.def_property(srna, "active_texture_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("texact"));
    brna.def_property_range(prop, 0.0, 17.0);
    brna.def_property_ui_text(prop, "Active Texture Index", "Index of active texture slot");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING_LINKS, update_index);
}

fn rna_def_tex_slot(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("TexPaintSlot", None);
    brna.def_struct_ui_text(srna, "Texture Paint Slot", "Slot that contains information about texture painting");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_TexPaintSlot_name_get"), Some("rna_TexPaintSlot_name_length"), None);
    brna.def_property_ui_text(prop, "Name", "Name of the slot");
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "icon_value", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_TexPaintSlot_icon_get"), None, None);
    brna.def_property_ui_text(prop, "Icon", "Paint slot icon");
    prop = brna.def_property(srna, "uv_layer", PROP_STRING, PROP_NONE);
    brna.def_property_string_maxlength(prop, MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX);
    brna.def_property_string_sdna(prop, None, Some("uvname"));
    brna.def_property_string_funcs(prop, Some("rna_TexPaintSlot_uv_layer_get"), Some("rna_TexPaintSlot_uv_layer_length"), Some("rna_TexPaintSlot_uv_layer_set"));
    brna.def_property_ui_text(prop, "UV Map", "Name of UV map");
    brna.def_property_update(prop, NC_GEOM | ND_DATA, Some("rna_Material_update"));
    prop = brna.def_property(srna, "is_valid", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("valid"), 1);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Valid", "Slot has a valid image and UV map");
}

pub fn rna_def_texpaint_slots(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    rna_def_tex_slot(brna);
    prop = brna.def_property(srna, "texture_paint_images", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("texpaintslot"), None);
    brna.def_property_collection_funcs(prop, Some("rna_Material_texpaint_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_dereference_get"), None, None, None, None);
    brna.def_property_struct_type(prop, "Image");
    brna.def_property_ui_text(prop, "Texture Slot Images", "Texture images used for texture painting");
    prop = brna.def_property(srna, "texture_paint_slots", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_Material_texpaint_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), None, None, None, None);
    brna.def_property_struct_type(prop, "TexPaintSlot");
    brna.def_property_ui_text(prop, "Texture Slots", "Texture slots defining the mapping and influence of textures");
    prop = brna.def_property(srna, "paint_active_slot", PROP_INT, PROP_UNSIGNED);
    brna.def_property_range(prop, 0.0, SHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Active Paint Texture Index", "Index of active texture paint slot");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING_LINKS, Some("rna_Material_active_paint_texture_index_update"));
    prop = brna.def_property(srna, "paint_clone_slot", PROP_INT, PROP_UNSIGNED);
    brna.def_property_range(prop, 0.0, SHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Clone Paint Texture Index", "Index of clone texture paint slot");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING_LINKS, None);
}
