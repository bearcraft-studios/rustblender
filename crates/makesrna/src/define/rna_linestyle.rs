// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_linestyle.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_linestyle_color_modifier_type_items: &[EnumPropertyItem] = &[
    item(LS_MODIFIER_ALONG_STROKE, "ALONG_STROKE", ICON_MODIFIER, "Along Stroke", ""),
    item(LS_MODIFIER_CREASE_ANGLE, "CREASE_ANGLE", ICON_MODIFIER, "Crease Angle", ""),
    item(LS_MODIFIER_CURVATURE_3D, "CURVATURE_3D", ICON_MODIFIER, "Curvature 3D", ""),
    item(LS_MODIFIER_DISTANCE_FROM_CAMERA, "DISTANCE_FROM_CAMERA", ICON_MODIFIER, "Distance from Camera", ""),
    item(LS_MODIFIER_DISTANCE_FROM_OBJECT, "DISTANCE_FROM_OBJECT", ICON_MODIFIER, "Distance from Object", ""),
    item(LS_MODIFIER_MATERIAL, "MATERIAL", ICON_MODIFIER, "Material", ""),
    item(LS_MODIFIER_NOISE, "NOISE", ICON_MODIFIER, "Noise", ""),
    item(LS_MODIFIER_TANGENT, "TANGENT", ICON_MODIFIER, "Tangent", ""),
];

pub static rna_enum_linestyle_alpha_modifier_type_items: &[EnumPropertyItem] = &[
    item(LS_MODIFIER_ALONG_STROKE, "ALONG_STROKE", ICON_MODIFIER, "Along Stroke", ""),
    item(LS_MODIFIER_CREASE_ANGLE, "CREASE_ANGLE", ICON_MODIFIER, "Crease Angle", ""),
    item(LS_MODIFIER_CURVATURE_3D, "CURVATURE_3D", ICON_MODIFIER, "Curvature 3D", ""),
    item(LS_MODIFIER_DISTANCE_FROM_CAMERA, "DISTANCE_FROM_CAMERA", ICON_MODIFIER, "Distance from Camera", ""),
    item(LS_MODIFIER_DISTANCE_FROM_OBJECT, "DISTANCE_FROM_OBJECT", ICON_MODIFIER, "Distance from Object", ""),
    item(LS_MODIFIER_MATERIAL, "MATERIAL", ICON_MODIFIER, "Material", ""),
    item(LS_MODIFIER_NOISE, "NOISE", ICON_MODIFIER, "Noise", ""),
    item(LS_MODIFIER_TANGENT, "TANGENT", ICON_MODIFIER, "Tangent", ""),
];

pub static rna_enum_linestyle_thickness_modifier_type_items: &[EnumPropertyItem] = &[
    item(LS_MODIFIER_ALONG_STROKE, "ALONG_STROKE", ICON_MODIFIER, "Along Stroke", ""),
    item(LS_MODIFIER_CALLIGRAPHY, "CALLIGRAPHY", ICON_MODIFIER, "Calligraphy", ""),
    item(LS_MODIFIER_CREASE_ANGLE, "CREASE_ANGLE", ICON_MODIFIER, "Crease Angle", ""),
    item(LS_MODIFIER_CURVATURE_3D, "CURVATURE_3D", ICON_MODIFIER, "Curvature 3D", ""),
    item(LS_MODIFIER_DISTANCE_FROM_CAMERA, "DISTANCE_FROM_CAMERA", ICON_MODIFIER, "Distance from Camera", ""),
    item(LS_MODIFIER_DISTANCE_FROM_OBJECT, "DISTANCE_FROM_OBJECT", ICON_MODIFIER, "Distance from Object", ""),
    item(LS_MODIFIER_MATERIAL, "MATERIAL", ICON_MODIFIER, "Material", ""),
    item(LS_MODIFIER_NOISE, "NOISE", ICON_MODIFIER, "Noise", ""),
    item(LS_MODIFIER_TANGENT, "TANGENT", ICON_MODIFIER, "Tangent", ""),
];

pub static rna_enum_linestyle_geometry_modifier_type_items: &[EnumPropertyItem] = &[
    item(LS_MODIFIER_2D_OFFSET, "2D_OFFSET", ICON_MODIFIER, "2D Offset", ""),
    item(LS_MODIFIER_2D_TRANSFORM, "2D_TRANSFORM", ICON_MODIFIER, "2D Transform", ""),
    item(LS_MODIFIER_BACKBONE_STRETCHER, "BACKBONE_STRETCHER", ICON_MODIFIER, "Backbone Stretcher", ""),
    item(LS_MODIFIER_BEZIER_CURVE, "BEZIER_CURVE", ICON_MODIFIER, "Bézier Curve", ""),
    item(LS_MODIFIER_BLUEPRINT, "BLUEPRINT", ICON_MODIFIER, "Blueprint", ""),
    item(LS_MODIFIER_GUIDING_LINES, "GUIDING_LINES", ICON_MODIFIER, "Guiding Lines", ""),
    item(LS_MODIFIER_PERLIN_NOISE_1D, "PERLIN_NOISE_1D", ICON_MODIFIER, "Perlin Noise 1D", ""),
    item(LS_MODIFIER_PERLIN_NOISE_2D, "PERLIN_NOISE_2D", ICON_MODIFIER, "Perlin Noise 2D", ""),
    item(LS_MODIFIER_POLYGONIZATION, "POLYGONIZATION", ICON_MODIFIER, "Polygonization", ""),
    item(LS_MODIFIER_SAMPLING, "SAMPLING", ICON_MODIFIER, "Sampling", ""),
    item(LS_MODIFIER_SIMPLIFICATION, "SIMPLIFICATION", ICON_MODIFIER, "Simplification", ""),
    item(LS_MODIFIER_SINUS_DISPLACEMENT, "SINUS_DISPLACEMENT", ICON_MODIFIER, "Sinus Displacement", ""),
    item(LS_MODIFIER_SPATIAL_NOISE, "SPATIAL_NOISE", ICON_MODIFIER, "Spatial Noise", ""),
    item(LS_MODIFIER_TIP_REMOVER, "TIP_REMOVER", ICON_MODIFIER, "Tip Remover", ""),
];

fn rna_def_linestyle_mtex(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static texco_items: &[EnumPropertyItem] = &[
        item(TEXCO_WINDOW, "WINDOW", 0, "Window", "Use screen coordinates as texture coordinates"),
        item(TEXCO_GLOB, "GLOBAL", 0, "Global", "Use global coordinates for the texture coordinates"),
        item(TEXCO_STROKE, "ALONG_STROKE", 0, "Along stroke", "Use stroke length for texture coordinates"),
        item(TEXCO_ORCO, "ORCO", 0, "Generated", "Use the original undeformed coordinates of the object"),
    ];
    static prop_mapping_items: &[EnumPropertyItem] = &[
        item(MTEX_FLAT, "FLAT", 0, "Flat", "Map X and Y coordinates directly"),
        item(MTEX_CUBE, "CUBE", 0, "Cube", "Map using the normal vector"),
        item(MTEX_TUBE, "TUBE", 0, "Tube", "Map with Z as central axis"),
        item(MTEX_SPHERE, "SPHERE", 0, "Sphere", "Map with Z as central axis"),
    ];
    static prop_x_mapping_items: &[EnumPropertyItem] = &[
        item(0, "NONE", 0, "None", ""),
        item(1, "X", 0, "X", ""),
        item(2, "Y", 0, "Y", ""),
        item(3, "Z", 0, "Z", ""),
    ];
    static prop_y_mapping_items: &[EnumPropertyItem] = &[
        item(0, "NONE", 0, "None", ""),
        item(1, "X", 0, "X", ""),
        item(2, "Y", 0, "Y", ""),
        item(3, "Z", 0, "Z", ""),
    ];
    static prop_z_mapping_items: &[EnumPropertyItem] = &[
        item(0, "NONE", 0, "None", ""),
        item(1, "X", 0, "X", ""),
        item(2, "Y", 0, "Y", ""),
        item(3, "Z", 0, "Z", ""),
    ];
    srna = brna.def_struct("LineStyleTextureSlot", Some("TextureSlot"));
    brna.def_struct_sdna(srna, "MTex");
    brna.def_struct_ui_text(srna, "LineStyle Texture Slot", "Texture slot for textures in a LineStyle data-block");
    prop = brna.def_property(srna, "mapping_x", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("projx"));
    brna.def_property_enum_items(prop, prop_x_mapping_items);
    brna.def_property_ui_text(prop, "X Mapping", "");
    brna.def_property_update(prop, 0, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "mapping_y", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("projy"));
    brna.def_property_enum_items(prop, prop_y_mapping_items);
    brna.def_property_ui_text(prop, "Y Mapping", "");
    brna.def_property_update(prop, 0, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "mapping_z", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("projz"));
    brna.def_property_enum_items(prop, prop_z_mapping_items);
    brna.def_property_ui_text(prop, "Z Mapping", "");
    brna.def_property_update(prop, 0, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "mapping", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_mapping_items);
    brna.def_property_ui_text(prop, "Mapping", "");
    brna.def_property_translation_context(prop, Some("Image"));
    brna.def_property_update(prop, 0, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "use_map_color_diffuse", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mapto"), MAP_COL as i64);
    brna.def_property_ui_text(prop, "Diffuse Color", "The texture affects basic color of the stroke");
    brna.def_property_update(prop, 0, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "use_map_alpha", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mapto"), MAP_ALPHA as i64);
    brna.def_property_ui_text(prop, "Alpha", "The texture affects the alpha value");
    brna.def_property_update(prop, 0, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "texture_coords", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("texco"));
    brna.def_property_enum_items(prop, texco_items);
    brna.def_property_translation_context(prop, Some("Texture"));
    brna.def_property_ui_text(prop, "Texture Coordinates", "Texture coordinates used to map the texture onto the background");
    brna.def_property_update(prop, 0, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "alpha_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("alphafac"));
    brna.def_property_ui_range(prop, -1.0, 1.0, 10.0, 3);
    brna.def_property_ui_text(prop, "Alpha Factor", "Amount texture affects alpha");
    brna.def_property_update(prop, 0, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "diffuse_color_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("colfac"));
    brna.def_property_ui_range(prop, 0.0, 1.0, 10.0, 3);
    brna.def_property_ui_text(prop, "Diffuse Color Factor", "Amount texture affects diffuse color");
    brna.def_property_update(prop, 0, Some("rna_LineStyle_update"));
}

fn rna_def_modifier_type_common(brna: &mut BlenderRna, srna: StructId, modifier_type_items: &'static [EnumPropertyItem], blend: bool, color: bool) {
    let mut prop: PropId;
    static value_blend_items: &[EnumPropertyItem] = &[
        item(LS_VALUE_BLEND, "MIX", 0, "Mix", ""),
        item(LS_VALUE_ADD, "ADD", 0, "Add", ""),
        item(LS_VALUE_SUB, "SUBTRACT", 0, "Subtract", ""),
        item(LS_VALUE_MULT, "MULTIPLY", 0, "Multiply", ""),
        item(LS_VALUE_DIV, "DIVIDE", 0, "Divide", ""),
        item(LS_VALUE_DIFF, "DIFFERENCE", 0, "Difference", ""),
        item(LS_VALUE_MIN, "MINIMUM", 0, "Minimum", ""),
        item(LS_VALUE_MAX, "MAXIMUM", 0, "Maximum", ""),
    ];
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("modifier.type"));
    brna.def_property_enum_items(prop, modifier_type_items);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Modifier Type", "Type of the modifier");
    if blend {
        prop = brna.def_property(srna, "blend", PROP_ENUM, PROP_NONE);
        brna.def_property_enum_sdna(prop, None, Some("modifier.blend"));
        brna.def_property_enum_items(prop, if color { rna_enum_ramp_blend_items } else { value_blend_items });
        brna.def_property_ui_text(prop, "Blend", "Specify how the modifier value is blended into the base value");
        brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
        prop = brna.def_property(srna, "influence", PROP_FLOAT, PROP_FACTOR);
        brna.def_property_float_sdna(prop, None, Some("modifier.influence"));
        brna.def_property_range(prop, 0.0, 1.0);
        brna.def_property_ui_text(prop, "Influence", "Influence factor by which the modifier changes the property");
        brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    }
    prop = brna.def_property(srna, "use", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("modifier.flags"), LS_MODIFIER_ENABLED as i64);
    brna.def_property_ui_text(prop, "Use", "Enable or disable this modifier during stroke rendering");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "expanded", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("modifier.flags"), LS_MODIFIER_EXPANDED as i64);
    brna.def_property_ui_text(prop, "Expanded", "True if the modifier tab is expanded");
}

fn rna_def_color_modifier(brna: &mut BlenderRna, srna: StructId) {
    rna_def_modifier_type_common(brna, srna, rna_enum_linestyle_color_modifier_type_items, true, true);
}

fn rna_def_alpha_modifier(brna: &mut BlenderRna, srna: StructId) {
    rna_def_modifier_type_common(brna, srna, rna_enum_linestyle_alpha_modifier_type_items, true, false);
}

fn rna_def_thickness_modifier(brna: &mut BlenderRna, srna: StructId) {
    rna_def_modifier_type_common(brna, srna, rna_enum_linestyle_thickness_modifier_type_items, true, false);
}

fn rna_def_geometry_modifier(brna: &mut BlenderRna, srna: StructId) {
    rna_def_modifier_type_common(brna, srna, rna_enum_linestyle_geometry_modifier_type_items, false, false);
}

fn rna_def_modifier_color_ramp_common(brna: &mut BlenderRna, srna: StructId, range: i32) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "color_ramp", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("color_ramp"));
    brna.def_property_struct_type(prop, "ColorRamp");
    brna.def_property_ui_text(prop, "Color Ramp", "Color ramp used to change line color");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    if range != 0 {
        prop = brna.def_property(srna, "range_min", PROP_FLOAT, PROP_DISTANCE);
        brna.def_property_float_sdna(prop, None, Some("range_min"));
        brna.def_property_ui_text(prop, "Range Min", "Lower bound of the input range the mapping is applied");
        brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
        prop = brna.def_property(srna, "range_max", PROP_FLOAT, PROP_DISTANCE);
        brna.def_property_float_sdna(prop, None, Some("range_max"));
        brna.def_property_ui_text(prop, "Range Max", "Upper bound of the input range the mapping is applied");
        brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    }
}

fn rna_def_modifier_curve_common(brna: &mut BlenderRna, srna: StructId, range: bool, value: bool) {
    let mut prop: PropId;
    static mapping_items: &[EnumPropertyItem] = &[
        item(0, "LINEAR", 0, "Linear", "Use linear mapping"),
        item(LS_MODIFIER_USE_CURVE, "CURVE", 0, "Curve", "Use curve mapping"),
    ];
    prop = brna.def_property(srna, "mapping", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flags"));
    brna.def_property_enum_items(prop, mapping_items);
    brna.def_property_ui_text(prop, "Mapping", "Select the mapping type");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "invert", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), LS_MODIFIER_INVERT as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert the fade-out direction of the linear mapping");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "curve", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Curve", "Curve used for the curve mapping");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    if range {
        prop = brna.def_property(srna, "range_min", PROP_FLOAT, PROP_DISTANCE);
        brna.def_property_float_sdna(prop, None, Some("range_min"));
        brna.def_property_ui_text(prop, "Range Min", "Lower bound of the input range the mapping is applied");
        brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
        prop = brna.def_property(srna, "range_max", PROP_FLOAT, PROP_DISTANCE);
        brna.def_property_float_sdna(prop, None, Some("range_max"));
        brna.def_property_ui_text(prop, "Range Max", "Upper bound of the input range the mapping is applied");
        brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    }
    if value {
        prop = brna.def_property(srna, "value_min", PROP_FLOAT, PROP_NONE);
        brna.def_property_float_sdna(prop, None, Some("value_min"));
        brna.def_property_ui_text(prop, "Value Min", "Minimum output value of the mapping");
        brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
        prop = brna.def_property(srna, "value_max", PROP_FLOAT, PROP_NONE);
        brna.def_property_float_sdna(prop, None, Some("value_max"));
        brna.def_property_ui_text(prop, "Value Max", "Maximum output value of the mapping");
        brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    }
}

fn rna_def_modifier_material_common(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    static mat_attr_items: &[EnumPropertyItem] = &[
        item(LS_MODIFIER_MATERIAL_LINE, "LINE", 0, "Line Color", ""),
        item(LS_MODIFIER_MATERIAL_LINE_R, "LINE_R", 0, "Line Color Red", ""),
        item(LS_MODIFIER_MATERIAL_LINE_G, "LINE_G", 0, "Line Color Green", ""),
        item(LS_MODIFIER_MATERIAL_LINE_B, "LINE_B", 0, "Line Color Blue", ""),
        item(LS_MODIFIER_MATERIAL_LINE_A, "LINE_A", 0, "Line Color Alpha", ""),
        item(LS_MODIFIER_MATERIAL_DIFF, "DIFF", 0, "Diffuse Color", ""),
        item(LS_MODIFIER_MATERIAL_DIFF_R, "DIFF_R", 0, "Diffuse Color Red", ""),
        item(LS_MODIFIER_MATERIAL_DIFF_G, "DIFF_G", 0, "Diffuse Color Green", ""),
        item(LS_MODIFIER_MATERIAL_DIFF_B, "DIFF_B", 0, "Diffuse Color Blue", ""),
        item(LS_MODIFIER_MATERIAL_SPEC, "SPEC", 0, "Specular Color", ""),
        item(LS_MODIFIER_MATERIAL_SPEC_R, "SPEC_R", 0, "Specular Color Red", ""),
        item(LS_MODIFIER_MATERIAL_SPEC_G, "SPEC_G", 0, "Specular Color Green", ""),
        item(LS_MODIFIER_MATERIAL_SPEC_B, "SPEC_B", 0, "Specular Color Blue", ""),
        item(LS_MODIFIER_MATERIAL_SPEC_HARD, "SPEC_HARD", 0, "Specular Hardness", ""),
        item(LS_MODIFIER_MATERIAL_ALPHA, "ALPHA", 0, "Alpha Transparency", ""),
    ];
    prop = brna.def_property(srna, "material_attribute", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mat_attr"));
    brna.def_property_enum_items(prop, mat_attr_items);
    brna.def_property_ui_text(prop, "Material Attribute", "Specify which material attribute is used");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
}

fn rna_def_linestyle_modifiers(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static blueprint_shape_items: &[EnumPropertyItem] = &[
        item(LS_MODIFIER_BLUEPRINT_CIRCLES, "CIRCLES", 0, "Circles", "Draw a blueprint using circular contour strokes"),
        item(LS_MODIFIER_BLUEPRINT_ELLIPSES, "ELLIPSES", 0, "Ellipses", "Draw a blueprint using elliptic contour strokes"),
        item(LS_MODIFIER_BLUEPRINT_SQUARES, "SQUARES", 0, "Squares", "Draw a blueprint using square contour strokes"),
    ];
    static transform_pivot_items: &[EnumPropertyItem] = &[
        item(LS_MODIFIER_2D_TRANSFORM_PIVOT_CENTER, "CENTER", 0, "Stroke Center", ""),
        item(LS_MODIFIER_2D_TRANSFORM_PIVOT_START, "START", 0, "Stroke Start", ""),
        item(LS_MODIFIER_2D_TRANSFORM_PIVOT_END, "END", 0, "Stroke End", ""),
        item(LS_MODIFIER_2D_TRANSFORM_PIVOT_PARAM, "PARAM", 0, "Stroke Point Parameter", ""),
        item(LS_MODIFIER_2D_TRANSFORM_PIVOT_ABSOLUTE, "ABSOLUTE", 0, "Absolute 2D Point", ""),
    ];
    srna = brna.def_struct("LineStyleModifier", None);
    brna.def_struct_ui_text(srna, "Line Style Modifier", "Base type to define modifiers");
    srna = brna.def_struct("LineStyleColorModifier", Some("LineStyleModifier"));
    brna.def_struct_sdna(srna, "LineStyleModifier");
    brna.def_struct_refine_func(srna, Some("rna_LineStyle_color_modifier_refine"));
    brna.def_struct_path_func(srna, Some("rna_LineStyle_color_modifier_path"));
    brna.def_struct_ui_text(srna, "Line Style Color Modifier", "Base type to define line color modifiers");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name"));
    brna.def_property_string_funcs(prop, None, None, Some("rna_LineStyleColorModifier_name_set"));
    brna.def_property_ui_text(prop, "Modifier Name", "Name of the modifier");
    brna.def_property_update(prop, NC_LINESTYLE, None);
    brna.def_struct_name_property(srna, prop);
    srna = brna.def_struct("LineStyleColorModifier_AlongStroke", Some("LineStyleColorModifier"));
    brna.def_struct_ui_text(srna, "Along Stroke", "Change line color along stroke");
    rna_def_color_modifier(brna, srna);
    rna_def_modifier_color_ramp_common(brna, srna, 0);
    srna = brna.def_struct("LineStyleColorModifier_DistanceFromCamera", Some("LineStyleColorModifier"));
    brna.def_struct_ui_text(srna, "Distance from Camera", "Change line color based on the distance from the camera");
    rna_def_color_modifier(brna, srna);
    rna_def_modifier_color_ramp_common(brna, srna, 1);
    srna = brna.def_struct("LineStyleColorModifier_DistanceFromObject", Some("LineStyleColorModifier"));
    brna.def_struct_ui_text(srna, "Distance from Object", "Change line color based on the distance from an object");
    rna_def_color_modifier(brna, srna);
    rna_def_modifier_color_ramp_common(brna, srna, 1);
    prop = brna.def_property(srna, "target", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("target"));
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Target", "Target object from which the distance is measured");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleColorModifier_Material", Some("LineStyleColorModifier"));
    brna.def_struct_ui_text(srna, "Material", "Change line color based on a material attribute");
    rna_def_color_modifier(brna, srna);
    rna_def_modifier_material_common(brna, srna);
    rna_def_modifier_color_ramp_common(brna, srna, 0);
    prop = brna.def_property(srna, "use_ramp", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), LS_MODIFIER_USE_RAMP as i64);
    brna.def_property_ui_text(prop, "Ramp", "Use color ramp to map the BW average into an RGB color");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleColorModifier_Tangent", Some("LineStyleColorModifier"));
    brna.def_struct_ui_text(srna, "Tangent", "Change line color based on the direction of a stroke");
    rna_def_color_modifier(brna, srna);
    rna_def_modifier_color_ramp_common(brna, srna, 0);
    srna = brna.def_struct("LineStyleColorModifier_Noise", Some("LineStyleColorModifier"));
    brna.def_struct_ui_text(srna, "Noise", "Change line color based on random noise");
    rna_def_color_modifier(brna, srna);
    rna_def_modifier_color_ramp_common(brna, srna, 0);
    prop = brna.def_property(srna, "amplitude", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("amplitude"));
    brna.def_property_ui_text(prop, "Amplitude", "Amplitude of the noise");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "period", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("period"));
    brna.def_property_ui_text(prop, "Period", "Period of the noise");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "seed", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("seed"));
    brna.def_property_range(prop, 1.0, SHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Seed", "Seed for the noise generation");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleColorModifier_CreaseAngle", Some("LineStyleColorModifier"));
    brna.def_struct_ui_text(srna, "Crease Angle", "Change line color based on the underlying crease angle");
    rna_def_color_modifier(brna, srna);
    rna_def_modifier_color_ramp_common(brna, srna, 0);
    prop = brna.def_property(srna, "angle_min", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("min_angle"));
    brna.def_property_ui_text(prop, "Min Angle", "Minimum angle to modify thickness");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "angle_max", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("max_angle"));
    brna.def_property_ui_text(prop, "Max Angle", "Maximum angle to modify thickness");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleColorModifier_Curvature_3D", Some("LineStyleColorModifier"));
    brna.def_struct_ui_text(srna, "Curvature 3D", "Change line color based on the radial curvature of 3D mesh surfaces");
    rna_def_color_modifier(brna, srna);
    rna_def_modifier_color_ramp_common(brna, srna, 0);
    prop = brna.def_property(srna, "curvature_min", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("min_curvature"));
    brna.def_property_ui_text(prop, "Min Curvature", "Minimum Curvature");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "curvature_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("max_curvature"));
    brna.def_property_ui_text(prop, "Max Curvature", "Maximum Curvature");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleAlphaModifier", Some("LineStyleModifier"));
    brna.def_struct_sdna(srna, "LineStyleModifier");
    brna.def_struct_refine_func(srna, Some("rna_LineStyle_alpha_modifier_refine"));
    brna.def_struct_path_func(srna, Some("rna_LineStyle_alpha_modifier_path"));
    brna.def_struct_ui_text(srna, "Line Style Alpha Modifier", "Base type to define alpha transparency modifiers");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name"));
    brna.def_property_string_funcs(prop, None, None, Some("rna_LineStyleAlphaModifier_name_set"));
    brna.def_property_ui_text(prop, "Modifier Name", "Name of the modifier");
    brna.def_property_update(prop, NC_LINESTYLE, None);
    brna.def_struct_name_property(srna, prop);
    srna = brna.def_struct("LineStyleAlphaModifier_AlongStroke", Some("LineStyleAlphaModifier"));
    brna.def_struct_ui_text(srna, "Along Stroke", "Change alpha transparency along stroke");
    rna_def_alpha_modifier(brna, srna);
    rna_def_modifier_curve_common(brna, srna, false, false);
    srna = brna.def_struct("LineStyleAlphaModifier_DistanceFromCamera", Some("LineStyleAlphaModifier"));
    brna.def_struct_ui_text(srna, "Distance from Camera", "Change alpha transparency based on the distance from the camera");
    rna_def_alpha_modifier(brna, srna);
    rna_def_modifier_curve_common(brna, srna, true, false);
    srna = brna.def_struct("LineStyleAlphaModifier_DistanceFromObject", Some("LineStyleAlphaModifier"));
    brna.def_struct_ui_text(srna, "Distance from Object", "Change alpha transparency based on the distance from an object");
    rna_def_alpha_modifier(brna, srna);
    rna_def_modifier_curve_common(brna, srna, true, false);
    prop = brna.def_property(srna, "target", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("target"));
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Target", "Target object from which the distance is measured");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleAlphaModifier_Material", Some("LineStyleAlphaModifier"));
    brna.def_struct_ui_text(srna, "Material", "Change alpha transparency based on a material attribute");
    rna_def_alpha_modifier(brna, srna);
    rna_def_modifier_material_common(brna, srna);
    rna_def_modifier_curve_common(brna, srna, false, false);
    srna = brna.def_struct("LineStyleAlphaModifier_Tangent", Some("LineStyleAlphaModifier"));
    brna.def_struct_ui_text(srna, "Tangent", "Alpha transparency based on the direction of the stroke");
    rna_def_alpha_modifier(brna, srna);
    rna_def_modifier_curve_common(brna, srna, false, false);
    srna = brna.def_struct("LineStyleAlphaModifier_Noise", Some("LineStyleAlphaModifier"));
    brna.def_struct_ui_text(srna, "Noise", "Alpha transparency based on random noise");
    rna_def_alpha_modifier(brna, srna);
    rna_def_modifier_curve_common(brna, srna, false, false);
    prop = brna.def_property(srna, "amplitude", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("amplitude"));
    brna.def_property_ui_text(prop, "Amplitude", "Amplitude of the noise");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "period", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("period"));
    brna.def_property_ui_text(prop, "Period", "Period of the noise");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "seed", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("seed"));
    brna.def_property_range(prop, 1.0, SHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Seed", "Seed for the noise generation");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleAlphaModifier_CreaseAngle", Some("LineStyleAlphaModifier"));
    brna.def_struct_ui_text(srna, "Crease Angle", "Alpha transparency based on the angle between two adjacent faces");
    rna_def_alpha_modifier(brna, srna);
    rna_def_modifier_curve_common(brna, srna, false, false);
    prop = brna.def_property(srna, "angle_min", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("min_angle"));
    brna.def_property_ui_text(prop, "Min Angle", "Minimum angle to modify thickness");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "angle_max", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("max_angle"));
    brna.def_property_ui_text(prop, "Max Angle", "Maximum angle to modify thickness");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleAlphaModifier_Curvature_3D", Some("LineStyleAlphaModifier"));
    brna.def_struct_ui_text(srna, "Curvature 3D", "Alpha transparency based on the radial curvature of 3D mesh surfaces");
    rna_def_alpha_modifier(brna, srna);
    rna_def_modifier_curve_common(brna, srna, false, false);
    prop = brna.def_property(srna, "curvature_min", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("min_curvature"));
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_ui_text(prop, "Min Curvature", "Minimum Curvature");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "curvature_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("max_curvature"));
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_ui_text(prop, "Max Curvature", "Maximum Curvature");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleThicknessModifier", Some("LineStyleModifier"));
    brna.def_struct_sdna(srna, "LineStyleModifier");
    brna.def_struct_refine_func(srna, Some("rna_LineStyle_thickness_modifier_refine"));
    brna.def_struct_path_func(srna, Some("rna_LineStyle_thickness_modifier_path"));
    brna.def_struct_ui_text(srna, "Line Style Thickness Modifier", "Base type to define line thickness modifiers");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name"));
    brna.def_property_string_funcs(prop, None, None, Some("rna_LineStyleThicknessModifier_name_set"));
    brna.def_property_ui_text(prop, "Modifier Name", "Name of the modifier");
    brna.def_property_update(prop, NC_LINESTYLE, None);
    brna.def_struct_name_property(srna, prop);
    srna = brna.def_struct("LineStyleThicknessModifier_Tangent", Some("LineStyleThicknessModifier"));
    brna.def_struct_ui_text(srna, "Tangent", "Thickness based on the direction of the stroke");
    rna_def_thickness_modifier(brna, srna);
    rna_def_modifier_curve_common(brna, srna, false, false);
    prop = brna.def_property(srna, "thickness_min", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("min_thickness"));
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_ui_text(prop, "Min Thickness", "Minimum thickness");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "thickness_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("max_thickness"));
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_ui_text(prop, "Max Thickness", "Maximum thickness");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleThicknessModifier_AlongStroke", Some("LineStyleThicknessModifier"));
    brna.def_struct_ui_text(srna, "Along Stroke", "Change line thickness along stroke");
    rna_def_thickness_modifier(brna, srna);
    rna_def_modifier_curve_common(brna, srna, false, true);
    srna = brna.def_struct("LineStyleThicknessModifier_DistanceFromCamera", Some("LineStyleThicknessModifier"));
    brna.def_struct_ui_text(srna, "Distance from Camera", "Change line thickness based on the distance from the camera");
    rna_def_thickness_modifier(brna, srna);
    rna_def_modifier_curve_common(brna, srna, true, true);
    srna = brna.def_struct("LineStyleThicknessModifier_DistanceFromObject", Some("LineStyleThicknessModifier"));
    brna.def_struct_ui_text(srna, "Distance from Object", "Change line thickness based on the distance from an object");
    rna_def_thickness_modifier(brna, srna);
    rna_def_modifier_curve_common(brna, srna, true, true);
    prop = brna.def_property(srna, "target", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("target"));
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Target", "Target object from which the distance is measured");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleThicknessModifier_Material", Some("LineStyleThicknessModifier"));
    brna.def_struct_ui_text(srna, "Material", "Change line thickness based on a material attribute");
    rna_def_thickness_modifier(brna, srna);
    rna_def_modifier_material_common(brna, srna);
    rna_def_modifier_curve_common(brna, srna, false, true);
    srna = brna.def_struct("LineStyleThicknessModifier_Calligraphy", Some("LineStyleThicknessModifier"));
    brna.def_struct_ui_text(srna, "Calligraphy", "Change line thickness so that stroke looks like made with a calligraphic pen");
    rna_def_thickness_modifier(brna, srna);
    prop = brna.def_property(srna, "orientation", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("orientation"));
    brna.def_property_ui_text(prop, "Orientation", "Angle of the main direction");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "thickness_min", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("min_thickness"));
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_ui_text(prop, "Min Thickness", "Minimum thickness in the direction perpendicular to the main direction");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "thickness_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("max_thickness"));
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_ui_text(prop, "Max Thickness", "Maximum thickness in the main direction");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleThicknessModifier_Noise", Some("LineStyleThicknessModifier"));
    brna.def_struct_ui_text(srna, "Noise", "Line thickness based on random noise");
    rna_def_thickness_modifier(brna, srna);
    prop = brna.def_property(srna, "amplitude", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("amplitude"));
    brna.def_property_ui_text(prop, "Amplitude", "Amplitude of the noise");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "period", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("period"));
    brna.def_property_ui_text(prop, "Period", "Period of the noise");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "seed", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("seed"));
    brna.def_property_range(prop, 1.0, SHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Seed", "Seed for the noise generation");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "use_asymmetric", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), LS_THICKNESS_ASYMMETRIC as i64);
    brna.def_property_ui_text(prop, "Asymmetric", "Allow thickness to be assigned asymmetrically");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleThicknessModifier_Curvature_3D", Some("LineStyleThicknessModifier"));
    brna.def_struct_ui_text(srna, "Curvature 3D", "Line thickness based on the radial curvature of 3D mesh surfaces");
    rna_def_thickness_modifier(brna, srna);
    rna_def_modifier_curve_common(brna, srna, false, false);
    prop = brna.def_property(srna, "thickness_min", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("min_thickness"));
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_ui_text(prop, "Min Thickness", "Minimum thickness");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "thickness_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("max_thickness"));
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_ui_text(prop, "Max Thickness", "Maximum thickness");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "curvature_min", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("min_curvature"));
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_ui_text(prop, "Min Curvature", "Minimum Curvature");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "curvature_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("max_curvature"));
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_ui_text(prop, "Max Curvature", "Maximum Curvature");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleThicknessModifier_CreaseAngle", Some("LineStyleThicknessModifier"));
    brna.def_struct_ui_text(srna, "Crease Angle", "Line thickness based on the angle between two adjacent faces");
    rna_def_thickness_modifier(brna, srna);
    rna_def_modifier_curve_common(brna, srna, false, false);
    prop = brna.def_property(srna, "angle_min", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("min_angle"));
    brna.def_property_ui_text(prop, "Min Angle", "Minimum angle to modify thickness");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "angle_max", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("max_angle"));
    brna.def_property_ui_text(prop, "Max Angle", "Maximum angle to modify thickness");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "thickness_min", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("min_thickness"));
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_ui_text(prop, "Min Thickness", "Minimum thickness");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "thickness_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("max_thickness"));
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_ui_text(prop, "Max Thickness", "Maximum thickness");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleGeometryModifier", Some("LineStyleModifier"));
    brna.def_struct_sdna(srna, "LineStyleModifier");
    brna.def_struct_refine_func(srna, Some("rna_LineStyle_geometry_modifier_refine"));
    brna.def_struct_path_func(srna, Some("rna_LineStyle_geometry_modifier_path"));
    brna.def_struct_ui_text(srna, "Line Style Geometry Modifier", "Base type to define stroke geometry modifiers");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name"));
    brna.def_property_string_funcs(prop, None, None, Some("rna_LineStyleGeometryModifier_name_set"));
    brna.def_property_ui_text(prop, "Modifier Name", "Name of the modifier");
    brna.def_property_update(prop, NC_LINESTYLE, None);
    brna.def_struct_name_property(srna, prop);
    srna = brna.def_struct("LineStyleGeometryModifier_Sampling", Some("LineStyleGeometryModifier"));
    brna.def_struct_ui_text(srna, "Sampling", "Specify a new sampling value that determines the resolution of stroke polylines");
    rna_def_geometry_modifier(brna, srna);
    prop = brna.def_property(srna, "sampling", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("sampling"));
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_ui_text(prop, "Sampling", "New sampling value to be used for subsequent modifiers");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleGeometryModifier_BezierCurve", Some("LineStyleGeometryModifier"));
    brna.def_struct_ui_text(srna, "Bézier Curve", "Replace stroke backbone geometry by a Bézier curve approximation of the original backbone geometry");
    rna_def_geometry_modifier(brna, srna);
    prop = brna.def_property(srna, "error", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("error"));
    brna.def_property_ui_text(prop, "Error", "Maximum distance allowed between the new Bézier curve and the original backbone geometry");
    brna.def_property_translation_context(prop, Some("Amount"));
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleGeometryModifier_SinusDisplacement", Some("LineStyleGeometryModifier"));
    brna.def_struct_ui_text(srna, "Sinus Displacement", "Add sinus displacement to stroke backbone geometry");
    rna_def_geometry_modifier(brna, srna);
    prop = brna.def_property(srna, "wavelength", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("wavelength"));
    brna.def_property_range(prop, 0.0001, FLT_MAX);
    brna.def_property_ui_text(prop, "Wavelength", "Wavelength of the sinus displacement");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "amplitude", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("amplitude"));
    brna.def_property_ui_text(prop, "Amplitude", "Amplitude of the sinus displacement");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "phase", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("phase"));
    brna.def_property_ui_text(prop, "Phase", "Phase of the sinus displacement");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleGeometryModifier_SpatialNoise", Some("LineStyleGeometryModifier"));
    brna.def_struct_ui_text(srna, "Spatial Noise", "Add spatial noise to stroke backbone geometry");
    rna_def_geometry_modifier(brna, srna);
    prop = brna.def_property(srna, "amplitude", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("amplitude"));
    brna.def_property_ui_text(prop, "Amplitude", "Amplitude of the spatial noise");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("scale"));
    brna.def_property_ui_text(prop, "Scale", "Scale of the spatial noise");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "octaves", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("octaves"));
    brna.def_property_ui_text(prop, "Octaves", "Number of octaves (i.e., the amount of detail of the spatial noise)");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "smooth", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), LS_MODIFIER_SPATIAL_NOISE_SMOOTH as i64);
    brna.def_property_ui_text(prop, "Smooth", "If true, the spatial noise is smooth");
    brna.def_property_translation_context(prop, Some("FreestyleLineStyle"));
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "use_pure_random", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), LS_MODIFIER_SPATIAL_NOISE_PURERANDOM as i64);
    brna.def_property_ui_text(prop, "Pure Random", "If true, the spatial noise does not show any coherence");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleGeometryModifier_PerlinNoise1D", Some("LineStyleGeometryModifier"));
    brna.def_struct_ui_text(srna, "Perlin Noise 1D", "Add one-dimensional Perlin noise to stroke backbone geometry");
    rna_def_geometry_modifier(brna, srna);
    prop = brna.def_property(srna, "frequency", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("frequency"));
    brna.def_property_ui_text(prop, "Frequency", "Frequency of the Perlin noise");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "amplitude", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("amplitude"));
    brna.def_property_ui_text(prop, "Amplitude", "Amplitude of the Perlin noise");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "octaves", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("octaves"));
    brna.def_property_ui_text(prop, "Octaves", "Number of octaves (i.e., the amount of detail of the Perlin noise)");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("angle"));
    brna.def_property_ui_text(prop, "Angle", "Displacement direction");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "seed", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("seed"));
    brna.def_property_ui_text(prop, "Seed", "Seed for random number generation (if negative, time is used as a seed instead)");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleGeometryModifier_PerlinNoise2D", Some("LineStyleGeometryModifier"));
    brna.def_struct_ui_text(srna, "Perlin Noise 2D", "Add two-dimensional Perlin noise to stroke backbone geometry");
    rna_def_geometry_modifier(brna, srna);
    prop = brna.def_property(srna, "frequency", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("frequency"));
    brna.def_property_ui_text(prop, "Frequency", "Frequency of the Perlin noise");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "amplitude", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("amplitude"));
    brna.def_property_ui_text(prop, "Amplitude", "Amplitude of the Perlin noise");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "octaves", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("octaves"));
    brna.def_property_ui_text(prop, "Octaves", "Number of octaves (i.e., the amount of detail of the Perlin noise)");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("angle"));
    brna.def_property_ui_text(prop, "Angle", "Displacement direction");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "seed", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("seed"));
    brna.def_property_ui_text(prop, "Seed", "Seed for random number generation (if negative, time is used as a seed instead)");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleGeometryModifier_BackboneStretcher", Some("LineStyleGeometryModifier"));
    brna.def_struct_ui_text(srna, "Backbone Stretcher", "Stretch the beginning and the end of stroke backbone");
    rna_def_geometry_modifier(brna, srna);
    prop = brna.def_property(srna, "backbone_length", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("backbone_length"));
    brna.def_property_ui_text(prop, "Backbone Length", "Amount of backbone stretching");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleGeometryModifier_TipRemover", Some("LineStyleGeometryModifier"));
    brna.def_struct_ui_text(srna, "Tip Remover", "Remove a piece of stroke at the beginning and the end of stroke backbone");
    rna_def_geometry_modifier(brna, srna);
    prop = brna.def_property(srna, "tip_length", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("tip_length"));
    brna.def_property_ui_text(prop, "Tip Length", "Length of tips to be removed");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleGeometryModifier_Polygonalization", Some("LineStyleGeometryModifier"));
    brna.def_struct_ui_text(srna, "Polygonalization", "Modify the stroke geometry so that it looks more 'polygonal'");
    rna_def_geometry_modifier(brna, srna);
    prop = brna.def_property(srna, "error", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("error"));
    brna.def_property_ui_text(prop, "Error", "Maximum distance between the original stroke and its polygonal approximation");
    brna.def_property_translation_context(prop, Some("Amount"));
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleGeometryModifier_GuidingLines", Some("LineStyleGeometryModifier"));
    brna.def_struct_ui_text(srna, "Guiding Lines", "Modify the stroke geometry so that it corresponds to its main direction line");
    rna_def_geometry_modifier(brna, srna);
    prop = brna.def_property(srna, "offset", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("offset"));
    brna.def_property_ui_text(prop, "Offset", "Displacement that is applied to the main direction line along its normal");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleGeometryModifier_Blueprint", Some("LineStyleGeometryModifier"));
    brna.def_struct_ui_text(srna, "Blueprint", "Produce a blueprint using circular, elliptic, and square contour strokes");
    rna_def_geometry_modifier(brna, srna);
    prop = brna.def_property(srna, "shape", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flags"));
    brna.def_property_enum_items(prop, blueprint_shape_items);
    brna.def_property_ui_text(prop, "Shape", "Select the shape of blueprint contour strokes");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "rounds", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("rounds"));
    brna.def_property_range(prop, 1.0, 1000.0);
    brna.def_property_ui_text(prop, "Rounds", "Number of rounds in contour strokes");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "backbone_length", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("backbone_length"));
    brna.def_property_ui_text(prop, "Backbone Length", "Amount of backbone stretching");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "random_radius", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("random_radius"));
    brna.def_property_ui_text(prop, "Random Radius", "Randomness of the radius");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "random_center", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("random_center"));
    brna.def_property_ui_text(prop, "Random Center", "Randomness of the center");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "random_backbone", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("random_backbone"));
    brna.def_property_ui_text(prop, "Random Backbone", "Randomness of the backbone stretching");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleGeometryModifier_2DOffset", Some("LineStyleGeometryModifier"));
    brna.def_struct_ui_text(srna, "2D Offset", "Add two-dimensional offsets to stroke backbone geometry");
    rna_def_geometry_modifier(brna, srna);
    prop = brna.def_property(srna, "start", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("start"));
    brna.def_property_ui_text(prop, "Start", "Displacement that is applied from the beginning of the stroke");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "end", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("end"));
    brna.def_property_ui_text(prop, "End", "Displacement that is applied from the end of the stroke");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "x", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("x"));
    brna.def_property_ui_text(prop, "X", "Displacement that is applied to the X coordinates of stroke vertices");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "y", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("y"));
    brna.def_property_ui_text(prop, "Y", "Displacement that is applied to the Y coordinates of stroke vertices");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleGeometryModifier_2DTransform", Some("LineStyleGeometryModifier"));
    brna.def_struct_ui_text(srna, "2D Transform", "Apply two-dimensional scaling and rotation to stroke backbone geometry");
    rna_def_geometry_modifier(brna, srna);
    prop = brna.def_property(srna, "pivot", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("pivot"));
    brna.def_property_enum_items(prop, transform_pivot_items);
    brna.def_property_ui_text(prop, "Pivot", "Pivot of scaling and rotation operations");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "scale_x", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("scale_x"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_ui_text(prop, "Scale X", "Scaling factor that is applied along the X axis");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "scale_y", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("scale_y"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_ui_text(prop, "Scale Y", "Scaling factor that is applied along the Y axis");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("angle"));
    brna.def_property_ui_text(prop, "Rotation Angle", "Rotation angle");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "pivot_u", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("pivot_u"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Stroke Point Parameter", "Pivot in terms of the stroke point parameter u (0 <= u <= 1)");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "pivot_x", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("pivot_x"));
    brna.def_property_ui_text(prop, "Pivot X", "2D X coordinate of the absolute pivot");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "pivot_y", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("pivot_y"));
    brna.def_property_ui_text(prop, "Pivot Y", "2D Y coordinate of the absolute pivot");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    srna = brna.def_struct("LineStyleGeometryModifier_Simplification", Some("LineStyleGeometryModifier"));
    brna.def_struct_ui_text(srna, "Simplification", "Simplify the stroke set");
    rna_def_geometry_modifier(brna, srna);
    prop = brna.def_property(srna, "tolerance", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("tolerance"));
    brna.def_property_ui_text(prop, "Tolerance", "Distance below which segments will be merged");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
}

fn rna_def_freestyle_color_modifiers(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "LineStyleColorModifiers");
    srna = brna.def_struct("LineStyleColorModifiers", None);
    brna.def_struct_sdna(srna, "FreestyleLineStyle");
    brna.def_struct_ui_text(srna, "Color Modifiers", "Color modifiers for changing line colors");
    func = brna.def_function(srna, "new", Some("rna_LineStyle_color_modifier_add"));
    brna.def_function_ui_description(func, "Add a color modifier to line style");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_string(func, "name", Some("ColorModifier"), 0, "", "New name for the color modifier (not unique)");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "type", rna_enum_linestyle_color_modifier_type_items, 0, "", "Color modifier type to add");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "modifier", "LineStyleColorModifier", "", "Newly added color modifier");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_LineStyle_color_modifier_remove"));
    brna.def_function_ui_description(func, "Remove a color modifier from line style");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "modifier", "LineStyleColorModifier", "", "Color modifier to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_freestyle_alpha_modifiers(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "LineStyleAlphaModifiers");
    srna = brna.def_struct("LineStyleAlphaModifiers", None);
    brna.def_struct_sdna(srna, "FreestyleLineStyle");
    brna.def_struct_ui_text(srna, "Alpha Modifiers", "Alpha modifiers for changing line alphas");
    func = brna.def_function(srna, "new", Some("rna_LineStyle_alpha_modifier_add"));
    brna.def_function_ui_description(func, "Add a alpha modifier to line style");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_string(func, "name", Some("AlphaModifier"), 0, "", "New name for the alpha modifier (not unique)");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "type", rna_enum_linestyle_alpha_modifier_type_items, 0, "", "Alpha modifier type to add");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "modifier", "LineStyleAlphaModifier", "", "Newly added alpha modifier");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_LineStyle_alpha_modifier_remove"));
    brna.def_function_ui_description(func, "Remove a alpha modifier from line style");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "modifier", "LineStyleAlphaModifier", "", "Alpha modifier to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_freestyle_thickness_modifiers(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "LineStyleThicknessModifiers");
    srna = brna.def_struct("LineStyleThicknessModifiers", None);
    brna.def_struct_sdna(srna, "FreestyleLineStyle");
    brna.def_struct_ui_text(srna, "Thickness Modifiers", "Thickness modifiers for changing line thickness");
    func = brna.def_function(srna, "new", Some("rna_LineStyle_thickness_modifier_add"));
    brna.def_function_ui_description(func, "Add a thickness modifier to line style");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_string(func, "name", Some("ThicknessModifier"), 0, "", "New name for the thickness modifier (not unique)");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "type", rna_enum_linestyle_thickness_modifier_type_items, 0, "", "Thickness modifier type to add");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "modifier", "LineStyleThicknessModifier", "", "Newly added thickness modifier");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_LineStyle_thickness_modifier_remove"));
    brna.def_function_ui_description(func, "Remove a thickness modifier from line style");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "modifier", "LineStyleThicknessModifier", "", "Thickness modifier to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_freestyle_geometry_modifiers(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "LineStyleGeometryModifiers");
    srna = brna.def_struct("LineStyleGeometryModifiers", None);
    brna.def_struct_sdna(srna, "FreestyleLineStyle");
    brna.def_struct_ui_text(srna, "Geometry Modifiers", "Geometry modifiers for changing line geometries");
    func = brna.def_function(srna, "new", Some("rna_LineStyle_geometry_modifier_add"));
    brna.def_function_ui_description(func, "Add a geometry modifier to line style");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_string(func, "name", Some("GeometryModifier"), 0, "", "New name for the geometry modifier (not unique)");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "type", rna_enum_linestyle_geometry_modifier_type_items, 0, "", "Geometry modifier type to add");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "modifier", "LineStyleGeometryModifier", "", "Newly added geometry modifier");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_LineStyle_geometry_modifier_remove"));
    brna.def_function_ui_description(func, "Remove a geometry modifier from line style");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "modifier", "LineStyleGeometryModifier", "", "Geometry modifier to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_linestyle(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static panel_items: &[EnumPropertyItem] = &[
        item(LS_PANEL_STROKES, "STROKES", 0, "Strokes", "Show the panel for stroke construction"),
        item(LS_PANEL_COLOR, "COLOR", 0, "Color", "Show the panel for line color options"),
        item(LS_PANEL_ALPHA, "ALPHA", 0, "Alpha", "Show the panel for alpha transparency options"),
        item(LS_PANEL_THICKNESS, "THICKNESS", 0, "Thickness", "Show the panel for line thickness options"),
        item(LS_PANEL_GEOMETRY, "GEOMETRY", 0, "Geometry", "Show the panel for stroke geometry options"),
        item(LS_PANEL_TEXTURE, "TEXTURE", 0, "Texture", "Show the panel for stroke texture options"),
    ];
    static chaining_items: &[EnumPropertyItem] = &[
        item(LS_CHAINING_PLAIN, "PLAIN", 0, "Plain", "Plain chaining"),
        item(LS_CHAINING_SKETCHY, "SKETCHY", 0, "Sketchy", "Sketchy chaining with a multiple touch"),
    ];
    static cap_items: &[EnumPropertyItem] = &[
        item(LS_CAPS_BUTT, "BUTT", 0, "Butt", "Butt cap (flat)"),
        item(LS_CAPS_ROUND, "ROUND", 0, "Round", "Round cap (half-circle)"),
        item(LS_CAPS_SQUARE, "SQUARE", 0, "Square", "Square cap (flat and extended)"),
    ];
    static thickness_position_items: &[EnumPropertyItem] = &[
        item(LS_THICKNESS_CENTER, "CENTER", 0, "Center", "Silhouettes and border edges are centered along stroke geometry"),
        item(LS_THICKNESS_INSIDE, "INSIDE", 0, "Inside", "Silhouettes and border edges are drawn inside of stroke geometry"),
        item(LS_THICKNESS_OUTSIDE, "OUTSIDE", 0, "Outside", "Silhouettes and border edges are drawn outside of stroke geometry"),
        item(LS_THICKNESS_RELATIVE, "RELATIVE", 0, "Relative", "Silhouettes and border edges are shifted by a user-defined ratio"),
    ];
    static sort_key_items: &[EnumPropertyItem] = &[
        item(LS_SORT_KEY_DISTANCE_FROM_CAMERA, "DISTANCE_FROM_CAMERA", 0, "Distance from Camera", "Sort by distance from camera (closer lines lie on top of further lines)"),
        item(LS_SORT_KEY_2D_LENGTH, "2D_LENGTH", 0, "2D Length", "Sort by curvilinear 2D length (longer lines lie on top of shorter lines)"),
        item(LS_SORT_KEY_PROJECTED_X, "PROJECTED_X", 0, "Projected X", "Sort by the projected X value in the image coordinate system"),
        item(LS_SORT_KEY_PROJECTED_Y, "PROJECTED_Y", 0, "Projected Y", "Sort by the projected Y value in the image coordinate system"),
    ];
    static sort_order_items: &[EnumPropertyItem] = &[
        item(0, "DEFAULT", 0, "Default", "Default order of the sort key"),
        item(LS_REVERSE_ORDER, "REVERSE", 0, "Reverse", "Reverse order"),
    ];
    static integration_type_items: &[EnumPropertyItem] = &[
        item(LS_INTEGRATION_MEAN, "MEAN", 0, "Mean", "The value computed for the chain is the mean of the values obtained for chain vertices"),
        item(LS_INTEGRATION_MIN, "MIN", 0, "Min", "The value computed for the chain is the minimum of the values obtained for chain vertices"),
        item(LS_INTEGRATION_MAX, "MAX", 0, "Max", "The value computed for the chain is the maximum of the values obtained for chain vertices"),
        item(LS_INTEGRATION_FIRST, "FIRST", 0, "First", "The value computed for the chain is the value obtained for the first chain vertex"),
        item(LS_INTEGRATION_LAST, "LAST", 0, "Last", "The value computed for the chain is the value obtained for the last chain vertex"),
    ];
    srna = brna.def_struct("FreestyleLineStyle", Some("ID"));
    brna.def_struct_ui_text(srna, "Freestyle Line Style", "Freestyle line style, reusable by multiple line sets");
    brna.def_struct_ui_icon(srna, ICON_LINE_DATA);
    rna_def_mtex_common(brna, srna, "rna_LineStyle_mtex_begin", "rna_LineStyle_active_texture_get", "rna_LineStyle_active_texture_set", None, "LineStyleTextureSlot", "LineStyleTextureSlots", "rna_LineStyle_update", Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "panel", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("panel"));
    brna.def_property_enum_items(prop, panel_items);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Panel", "Select the property panel to be shown");
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("r"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Color", "Base line color, possibly modified by line color modifiers");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "alpha", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("alpha"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Alpha Transparency", "Base alpha transparency, possibly modified by alpha transparency modifiers");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "thickness", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("thickness"));
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_ui_text(prop, "Thickness", "Base line thickness, possibly modified by line thickness modifiers");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "thickness_position", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("thickness_position"));
    brna.def_property_enum_items(prop, thickness_position_items);
    brna.def_property_ui_text(prop, "Thickness Position", "Thickness position of silhouettes and border edges (applicable when plain chaining is used with the Same Object option)");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "thickness_ratio", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("thickness_ratio"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Thickness Ratio", "A number between 0 (inside) and 1 (outside) specifying the relative position of stroke thickness");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "color_modifiers", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("color_modifiers"), None);
    brna.def_property_struct_type(prop, "LineStyleColorModifier");
    brna.def_property_ui_text(prop, "Color Modifiers", "List of line color modifiers");
    rna_def_freestyle_color_modifiers(brna, prop);
    prop = brna.def_property(srna, "alpha_modifiers", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("alpha_modifiers"), None);
    brna.def_property_struct_type(prop, "LineStyleAlphaModifier");
    brna.def_property_ui_text(prop, "Alpha Modifiers", "List of alpha transparency modifiers");
    rna_def_freestyle_alpha_modifiers(brna, prop);
    prop = brna.def_property(srna, "thickness_modifiers", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("thickness_modifiers"), None);
    brna.def_property_struct_type(prop, "LineStyleThicknessModifier");
    brna.def_property_ui_text(prop, "Thickness Modifiers", "List of line thickness modifiers");
    rna_def_freestyle_thickness_modifiers(brna, prop);
    prop = brna.def_property(srna, "geometry_modifiers", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("geometry_modifiers"), None);
    brna.def_property_struct_type(prop, "LineStyleGeometryModifier");
    brna.def_property_ui_text(prop, "Geometry Modifiers", "List of stroke geometry modifiers");
    rna_def_freestyle_geometry_modifiers(brna, prop);
    prop = brna.def_property(srna, "use_chaining", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), LS_NO_CHAINING as i64);
    brna.def_property_ui_text(prop, "Chaining", "Enable chaining of feature edges");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "chaining", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("chaining"));
    brna.def_property_enum_items(prop, chaining_items);
    brna.def_property_ui_text(prop, "Chaining Method", "Select the way how feature edges are jointed to form chains");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "rounds", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("rounds"));
    brna.def_property_range(prop, 1.0, 1000.0);
    brna.def_property_ui_text(prop, "Rounds", "Number of rounds in a sketchy multiple touch");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "use_same_object", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LS_SAME_OBJECT as i64);
    brna.def_property_ui_text(prop, "Same Object", "If true, only feature edges of the same object are joined");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "use_split_length", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LS_SPLIT_LENGTH as i64);
    brna.def_property_ui_text(prop, "Use Split Length", "Enable chain splitting by curvilinear 2D length");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "split_length", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("split_length"));
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_ui_text(prop, "Split Length", "Curvilinear 2D length for chain splitting");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "use_angle_min", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LS_MIN_2D_ANGLE as i64);
    brna.def_property_ui_text(prop, "Use Min 2D Angle", "Split chains at points with angles smaller than the minimum 2D angle");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "angle_min", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("min_angle"));
    brna.def_property_range(prop, 0.0, 3.1415927);
    brna.def_property_ui_text(prop, "Min 2D Angle", "Minimum 2D angle for splitting chains");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "use_angle_max", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LS_MAX_2D_ANGLE as i64);
    brna.def_property_ui_text(prop, "Use Max 2D Angle", "Split chains at points with angles larger than the maximum 2D angle");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "angle_max", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("max_angle"));
    brna.def_property_range(prop, 0.0, 3.1415927);
    brna.def_property_ui_text(prop, "Max 2D Angle", "Maximum 2D angle for splitting chains");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "use_length_min", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LS_MIN_2D_LENGTH as i64);
    brna.def_property_ui_text(prop, "Use Min 2D Length", "Enable the selection of chains by a minimum 2D length");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "length_min", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("min_length"));
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_ui_text(prop, "Min 2D Length", "Minimum curvilinear 2D length for the selection of chains");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "use_length_max", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LS_MAX_2D_LENGTH as i64);
    brna.def_property_ui_text(prop, "Use Max 2D Length", "Enable the selection of chains by a maximum 2D length");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "length_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("max_length"));
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_ui_text(prop, "Max 2D Length", "Maximum curvilinear 2D length for the selection of chains");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "use_chain_count", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LS_CHAIN_COUNT as i64);
    brna.def_property_ui_text(prop, "Use Chain Count", "Enable the selection of first N chains");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "chain_count", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("chain_count"));
    brna.def_property_ui_text(prop, "Chain Count", "Chain count for the selection of first N chains");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "use_split_pattern", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LS_SPLIT_PATTERN as i64);
    brna.def_property_ui_text(prop, "Use Split Pattern", "Enable chain splitting by dashed line patterns");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "split_dash1", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("split_dash1"));
    brna.def_property_range(prop, 0.0, USHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Split Dash 1", "Length of the 1st dash for splitting");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "split_gap1", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("split_gap1"));
    brna.def_property_range(prop, 0.0, USHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Split Gap 1", "Length of the 1st gap for splitting");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "split_dash2", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("split_dash2"));
    brna.def_property_range(prop, 0.0, USHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Split Dash 2", "Length of the 2nd dash for splitting");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "split_gap2", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("split_gap2"));
    brna.def_property_range(prop, 0.0, USHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Split Gap 2", "Length of the 2nd gap for splitting");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "split_dash3", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("split_dash3"));
    brna.def_property_range(prop, 0.0, USHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Split Dash 3", "Length of the 3rd dash for splitting");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "split_gap3", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("split_gap3"));
    brna.def_property_range(prop, 0.0, USHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Split Gap 3", "Length of the 3rd gap for splitting");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "material_boundary", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LS_MATERIAL_BOUNDARY as i64);
    brna.def_property_ui_text(prop, "Material Boundary", "If true, chains of feature edges are split at material boundaries");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "use_sorting", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), LS_NO_SORTING as i64);
    brna.def_property_ui_text(prop, "Sorting", "Arrange the stacking order of strokes");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "sort_key", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("sort_key"));
    brna.def_property_enum_items(prop, sort_key_items);
    brna.def_property_ui_text(prop, "Sort Key", "Select the sort key to determine the stacking order of chains");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "sort_order", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, sort_order_items);
    brna.def_property_ui_text(prop, "Sort Order", "Select the sort order");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "integration_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("integration_type"));
    brna.def_property_enum_items(prop, integration_type_items);
    brna.def_property_ui_text(prop, "Integration Type", "Select the way how the sort key is computed for each chain");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "use_dashed_line", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LS_DASHED_LINE as i64);
    brna.def_property_ui_text(prop, "Dashed Line", "Enable or disable dashed line");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "caps", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("caps"));
    brna.def_property_enum_items(prop, cap_items);
    brna.def_property_ui_text(prop, "Caps", "Select the shape of both ends of strokes");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "dash1", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("dash1"));
    brna.def_property_range(prop, 0.0, USHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Dash 1", "Length of the 1st dash for dashed lines");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "gap1", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("gap1"));
    brna.def_property_range(prop, 0.0, USHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Gap 1", "Length of the 1st gap for dashed lines");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "dash2", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("dash2"));
    brna.def_property_range(prop, 0.0, USHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Dash 2", "Length of the 2nd dash for dashed lines");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "gap2", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("gap2"));
    brna.def_property_range(prop, 0.0, USHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Gap 2", "Length of the 2nd gap for dashed lines");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "dash3", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("dash3"));
    brna.def_property_range(prop, 0.0, USHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Dash 3", "Length of the 3rd dash for dashed lines");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "gap3", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("gap3"));
    brna.def_property_range(prop, 0.0, USHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Gap 3", "Length of the 3rd gap for dashed lines");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "use_texture", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LS_TEXTURE as i64);
    brna.def_property_ui_text(prop, "Use Textures", "Enable or disable textured strokes");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    prop = brna.def_property(srna, "texture_spacing", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("texstep"));
    brna.def_property_range(prop, 0.01, 100.0);
    brna.def_property_ui_text(prop, "Texture Spacing", "Spacing for textures along stroke length");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_update"));
    rna_def_animdata_common(brna, srna);
    prop = brna.def_property(srna, "node_tree", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("nodetree"));
    brna.def_property_clear_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Node Tree", "Node tree for node-based shaders");
    prop = brna.def_property(srna, "use_nodes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("use_nodes"), 1);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_ui_text(prop, "Use Nodes", "Use shader nodes for the line style");
    brna.def_property_update(prop, NC_LINESTYLE, Some("rna_LineStyle_use_nodes_update"));
}

pub fn def_linestyle(brna: &mut BlenderRna) {
    rna_def_linestyle_modifiers(brna);
    rna_def_linestyle(brna);
    rna_def_linestyle_mtex(brna);
}
