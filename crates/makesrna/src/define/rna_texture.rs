// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_texture.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_texture_type_items: &[EnumPropertyItem] = &[
    item(0, "NONE", 0, "None", ""),
    item(TEX_BLEND, "BLEND", ICON_TEXTURE, "Blend", "Procedural - create a ramp texture"),
    item(TEX_CLOUDS, "CLOUDS", ICON_TEXTURE, "Clouds", "Procedural - create a cloud-like fractal noise texture"),
    item(TEX_DISTNOISE, "DISTORTED_NOISE", ICON_TEXTURE, "Distorted Noise", "Procedural - noise texture distorted by two noise algorithms"),
    item(TEX_IMAGE, "IMAGE", ICON_IMAGE_DATA, "Image or Movie", "Allow for images or movies to be used as textures"),
    item(TEX_MAGIC, "MAGIC", ICON_TEXTURE, "Magic", "Procedural - color texture based on trigonometric functions"),
    item(TEX_MARBLE, "MARBLE", ICON_TEXTURE, "Marble", "Procedural - marble-like noise texture with wave generated bands"),
    item(TEX_MUSGRAVE, "MUSGRAVE", ICON_TEXTURE, "Musgrave", "Procedural - highly flexible fractal noise texture"),
    item(TEX_NOISE, "NOISE", ICON_TEXTURE, "Noise", "Procedural - random noise, gives a different result every time, for every frame, for every pixel"),
    item(TEX_STUCCI, "STUCCI", ICON_TEXTURE, "Stucci", "Procedural - create a fractal noise texture"),
    item(TEX_VORONOI, "VORONOI", ICON_TEXTURE, "Voronoi", "Procedural - create cell-like patterns based on Worley noise"),
    item(TEX_WOOD, "WOOD", ICON_TEXTURE, "Wood", "Procedural - wave generated bands or rings, with optional noise"),
];

pub(crate) static blend_type_items: &[EnumPropertyItem] = &[
    item(MTEX_BLEND, "MIX", 0, "Mix", ""),
    item_opt(0, "", 0, None, None),
    item(MTEX_DARK, "DARKEN", 0, "Darken", ""),
    item(MTEX_MUL, "MULTIPLY", 0, "Multiply", ""),
    item_opt(0, "", 0, None, None),
    item(MTEX_LIGHT, "LIGHTEN", 0, "Lighten", ""),
    item(MTEX_SCREEN, "SCREEN", 0, "Screen", ""),
    item(MTEX_ADD, "ADD", 0, "Add", ""),
    item_opt(0, "", 0, None, None),
    item(MTEX_OVERLAY, "OVERLAY", 0, "Overlay", ""),
    item(MTEX_SOFT_LIGHT, "SOFT_LIGHT", 0, "Soft Light", ""),
    item(MTEX_LIN_LIGHT, "LINEAR_LIGHT", 0, "Linear Light", ""),
    item_opt(0, "", 0, None, None),
    item(MTEX_DIFF, "DIFFERENCE", 0, "Difference", ""),
    item(MTEX_SUB, "SUBTRACT", 0, "Subtract", ""),
    item(MTEX_DIV, "DIVIDE", 0, "Divide", ""),
    item_opt(0, "", 0, None, None),
    item(MTEX_BLEND_HUE, "HUE", 0, "Hue", ""),
    item(MTEX_BLEND_SAT, "SATURATION", 0, "Saturation", ""),
    item(MTEX_BLEND_COLOR, "COLOR", 0, "Color", ""),
    item(MTEX_BLEND_VAL, "VALUE", 0, "Value", ""),
];

fn rna_def_texmapping(brna: &mut BlenderRna) {
    static prop_mapping_items: &[EnumPropertyItem] = &[
        item(MTEX_FLAT, "FLAT", 0, "Flat", "Map X and Y coordinates directly"),
        item(MTEX_CUBE, "CUBE", 0, "Cube", "Map using the normal vector"),
        item(MTEX_TUBE, "TUBE", 0, "Tube", "Map with Z as central axis"),
        item(MTEX_SPHERE, "SPHERE", 0, "Sphere", "Map with Z as central axis"),
    ];
    static prop_xyz_mapping_items: &[EnumPropertyItem] = &[
        item(0, "NONE", 0, "None", ""),
        item(1, "X", 0, "X", ""),
        item(2, "Y", 0, "Y", ""),
        item(3, "Z", 0, "Z", ""),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("TexMapping", None);
    brna.def_struct_ui_text(srna, "Texture Mapping", "Texture coordinate mapping settings");
    prop = brna.def_property(srna, "vector_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, rna_enum_mapping_type_items);
    brna.def_property_ui_text(prop, "Type", "Type of vector that the mapping transforms");
    brna.def_property_update(prop, 0, Some("rna_Texture_mapping_update"));
    prop = brna.def_property(srna, "translation", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("loc"));
    brna.def_property_ui_text(prop, "Location", "");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, 0, Some("rna_Texture_mapping_update"));
    prop = brna.def_property(srna, "rotation", PROP_FLOAT, PROP_EULER);
    brna.def_property_float_sdna(prop, None, Some("rot"));
    brna.def_property_ui_text(prop, "Rotation", "");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 100.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, 0, Some("rna_Texture_mapping_update"));
    prop = brna.def_property(srna, "scale", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("size"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_ui_text(prop, "Scale", "");
    brna.def_property_update(prop, 0, Some("rna_Texture_mapping_update"));
    prop = brna.def_property(srna, "min", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("min"));
    brna.def_property_ui_text(prop, "Minimum", "Minimum value for clipping");
    brna.def_property_update(prop, 0, Some("rna_Texture_mapping_update"));
    prop = brna.def_property(srna, "max", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("max"));
    brna.def_property_ui_text(prop, "Maximum", "Maximum value for clipping");
    brna.def_property_update(prop, 0, Some("rna_Texture_mapping_update"));
    prop = brna.def_property(srna, "use_min", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TEXMAP_CLIP_MIN as i64);
    brna.def_property_ui_text(prop, "Has Minimum", "Whether to use minimum clipping value");
    brna.def_property_update(prop, 0, Some("rna_Texture_mapping_update"));
    prop = brna.def_property(srna, "use_max", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TEXMAP_CLIP_MAX as i64);
    brna.def_property_ui_text(prop, "Has Maximum", "Whether to use maximum clipping value");
    brna.def_property_update(prop, 0, Some("rna_Texture_mapping_update"));
    prop = brna.def_property(srna, "mapping_x", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("projx"));
    brna.def_property_enum_items(prop, prop_xyz_mapping_items);
    brna.def_property_ui_text(prop, "X Mapping", "");
    brna.def_property_update(prop, 0, Some("rna_Texture_mapping_update"));
    prop = brna.def_property(srna, "mapping_y", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("projy"));
    brna.def_property_enum_items(prop, prop_xyz_mapping_items);
    brna.def_property_ui_text(prop, "Y Mapping", "");
    brna.def_property_update(prop, 0, Some("rna_Texture_mapping_update"));
    prop = brna.def_property(srna, "mapping_z", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("projz"));
    brna.def_property_enum_items(prop, prop_xyz_mapping_items);
    brna.def_property_ui_text(prop, "Z Mapping", "");
    brna.def_property_update(prop, 0, Some("rna_Texture_mapping_update"));
    prop = brna.def_property(srna, "mapping", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_mapping_items);
    brna.def_property_ui_text(prop, "Mapping", "");
    brna.def_property_translation_context(prop, Some("Image"));
    brna.def_property_update(prop, 0, Some("rna_Texture_mapping_update"));
}

fn rna_def_colormapping(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ColorMapping", None);
    brna.def_struct_ui_text(srna, "Color Mapping", "Color mapping settings");
    prop = brna.def_property(srna, "use_color_ramp", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), COLORMAP_USE_RAMP as i64);
    brna.def_property_ui_text(prop, "Use Color Ramp", "Toggle color ramp operations");
    brna.def_property_update(prop, 0, Some("rna_Color_mapping_update"));
    prop = brna.def_property(srna, "color_ramp", PROP_POINTER, PROP_NEVER_NULL as i32);
    brna.def_property_pointer_sdna(prop, None, Some("coba"));
    brna.def_property_struct_type(prop, "ColorRamp");
    brna.def_property_ui_text(prop, "Color Ramp", "");
    brna.def_property_update(prop, 0, Some("rna_Color_mapping_update"));
    prop = brna.def_property(srna, "brightness", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("bright"));
    brna.def_property_range(prop, 0.0, 2.0);
    brna.def_property_ui_range(prop, 0.0, 2.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Brightness", "Adjust the brightness of the texture");
    brna.def_property_update(prop, 0, Some("rna_Color_mapping_update"));
    prop = brna.def_property(srna, "contrast", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 5.0);
    brna.def_property_ui_range(prop, 0.0, 5.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Contrast", "Adjust the contrast of the texture");
    brna.def_property_update(prop, 0, Some("rna_Color_mapping_update"));
    prop = brna.def_property(srna, "saturation", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 2.0);
    brna.def_property_ui_range(prop, 0.0, 2.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Saturation", "Adjust the saturation of colors in the texture");
    brna.def_property_update(prop, 0, Some("rna_Color_mapping_update"));
    prop = brna.def_property(srna, "blend_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, blend_type_items);
    brna.def_property_ui_text(prop, "Blend Type", "Mode used to mix with texture output color");
    brna.def_property_translation_context(prop, Some("Color"));
    brna.def_property_update(prop, 0, Some("rna_Color_mapping_update"));
    prop = brna.def_property(srna, "blend_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Color", "Blend color to mix with texture output color");
    brna.def_property_update(prop, 0, Some("rna_Color_mapping_update"));
    prop = brna.def_property(srna, "blend_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Blend Factor", "");
    brna.def_property_update(prop, 0, Some("rna_Color_mapping_update"));
}

fn rna_def_mtex(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("TextureSlot", None);
    brna.def_struct_sdna(srna, "MTex");
    brna.def_struct_ui_text(srna, "Texture Slot", "Texture slot defining the mapping and influence of a texture");
    brna.def_struct_path_func(srna, Some("rna_TextureSlot_path"));
    brna.def_struct_ui_icon(srna, ICON_TEXTURE_DATA);
    prop = brna.def_property(srna, "texture", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("tex"));
    brna.def_property_struct_type(prop, "Texture");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_CONTEXT_UPDATE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Texture", "Texture data-block used by this texture slot");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING_LINKS, Some("rna_TextureSlotTexture_update"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_TextureSlot_name_get"), Some("rna_TextureSlot_name_length"), None);
    brna.def_property_ui_text(prop, "Name", "Texture slot name");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, 0, Some("rna_TextureSlot_update"));
    prop = brna.def_property(srna, "offset", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("ofs"));
    brna.def_property_ui_range(prop, -10.0, 10.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_ui_text(prop, "Offset", "Fine tune of the texture mapping X, Y and Z locations");
    brna.def_property_update(prop, 0, Some("rna_TextureSlot_update"));
    prop = brna.def_property(srna, "scale", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("size"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL | PROP_CONTEXT_UPDATE);
    brna.def_property_ui_range(prop, -100.0, 100.0, 10.0, 2);
    brna.def_property_ui_text(prop, "Size", "Set scaling for the texture's X, Y and Z sizes");
    brna.def_property_update(prop, 0, Some("rna_TextureSlot_update"));
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("r"));
    brna.def_property_array(prop, 3);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_ui_text(prop, "Color", "Default color for textures that don't return RGB or when RGB to intensity is enabled");
    brna.def_property_update(prop, 0, Some("rna_TextureSlot_update"));
    prop = brna.def_property(srna, "blend_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("blendtype"));
    brna.def_property_enum_items(prop, blend_type_items);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_ui_text(prop, "Blend Type", "Mode used to apply the texture");
    brna.def_property_translation_context(prop, Some("Color"));
    brna.def_property_update(prop, 0, Some("rna_TextureSlot_update"));
    prop = brna.def_property(srna, "default_value", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("def_var"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_ui_range(prop, 0.0, 1.0, 10.0, 3);
    brna.def_property_ui_text(prop, "Default Value", "Value to use for Ref, Spec, Amb, Emit, Alpha, RayMir, TransLu and Hard");
    brna.def_property_update(prop, 0, Some("rna_TextureSlot_update"));
    prop = brna.def_property(srna, "output_node", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("which_output"));
    brna.def_property_enum_items(prop, rna_enum_dummy_DEFAULT_items);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_enum_funcs(prop, Some("rna_TextureSlot_output_node_get"), None, Some("rna_TextureSlot_output_node_itemf"));
    brna.def_property_ui_text(prop, "Output Node", "Which output node to use, for node-based textures");
    brna.def_property_update(prop, 0, Some("rna_TextureSlot_update"));
}

fn rna_def_filter_common(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "filter_size", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("filtersize"));
    brna.def_property_range(prop, 0.1, 50.0);
    brna.def_property_ui_range(prop, 0.1, 50.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Filter Size", "Multiply the filter size used by interpolation");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
}

pub(crate) static prop_noise_basis_items: &[EnumPropertyItem] = &[
    item(TEX_BLENDER, "BLENDER_ORIGINAL", 0, "Blender Original", "Noise algorithm - Blender original: Smooth interpolated noise"),
    item(TEX_STDPERLIN, "ORIGINAL_PERLIN", 0, "Original Perlin", "Noise algorithm - Original Perlin: Smooth interpolated noise"),
    item(TEX_NEWPERLIN, "IMPROVED_PERLIN", 0, "Improved Perlin", "Noise algorithm - Improved Perlin: Smooth interpolated noise"),
    item(TEX_VORONOI_F1, "VORONOI_F1", 0, "Voronoi F1", "Noise algorithm - Voronoi F1: Returns distance to the closest feature point"),
    item(TEX_VORONOI_F2, "VORONOI_F2", 0, "Voronoi F2", "Noise algorithm - Voronoi F2: Returns distance to the 2nd closest feature point"),
    item(TEX_VORONOI_F3, "VORONOI_F3", 0, "Voronoi F3", "Noise algorithm - Voronoi F3: Returns distance to the 3rd closest feature point"),
    item(TEX_VORONOI_F4, "VORONOI_F4", 0, "Voronoi F4", "Noise algorithm - Voronoi F4: Returns distance to the 4th closest feature point"),
    item(TEX_VORONOI_F2F1, "VORONOI_F2_F1", 0, "Voronoi F2-F1", "Noise algorithm - Voronoi F1-F2"),
    item(TEX_VORONOI_CRACKLE, "VORONOI_CRACKLE", 0, "Voronoi Crackle", "Noise algorithm - Voronoi Crackle: Voronoi tessellation with sharp edges"),
    item(TEX_CELLNOISE, "CELL_NOISE", 0, "Cell Noise", "Noise algorithm - Cell Noise: Square cell tessellation"),
];

pub(crate) static prop_noise_type: &[EnumPropertyItem] = &[
    item(TEX_NOISESOFT, "SOFT_NOISE", 0, "Soft", "Generate soft noise (smooth transitions)"),
    item(TEX_NOISEPERL, "HARD_NOISE", 0, "Hard", "Generate hard noise (sharp transitions)"),
];

fn rna_def_texture_clouds(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_clouds_stype: &[EnumPropertyItem] = &[
        item(TEX_DEFAULT, "GRAYSCALE", 0, "Grayscale", ""),
        item(TEX_COLOR, "COLOR", 0, "Color", ""),
    ];
    srna = brna.def_struct("CloudsTexture", Some("Texture"));
    brna.def_struct_ui_text(srna, "Clouds Texture", "Procedural noise texture");
    brna.def_struct_sdna(srna, "Tex");
    prop = brna.def_property(srna, "noise_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("noisesize"));
    brna.def_property_range(prop, 0.0001, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0001, 2.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Noise Size", "Scaling for noise input");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "noise_depth", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("noisedepth"));
    brna.def_property_range(prop, 0.0, 30.0);
    brna.def_property_ui_range(prop, 0.0, 24.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Noise Depth", "Depth of the cloud calculation");
    brna.def_property_update(prop, 0, Some("rna_Texture_nodes_update"));
    prop = brna.def_property(srna, "noise_basis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("noisebasis"));
    brna.def_property_enum_items(prop, prop_noise_basis_items);
    brna.def_property_ui_text(prop, "Noise Basis", "Noise basis used for turbulence");
    brna.def_property_update(prop, 0, Some("rna_Texture_nodes_update"));
    prop = brna.def_property(srna, "noise_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("noisetype"));
    brna.def_property_enum_items(prop, prop_noise_type);
    brna.def_property_ui_text(prop, "Noise Type", "");
    brna.def_property_update(prop, 0, Some("rna_Texture_nodes_update"));
    prop = brna.def_property(srna, "cloud_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("stype"));
    brna.def_property_enum_items(prop, prop_clouds_stype);
    brna.def_property_ui_text(prop, "Color", "Determine whether Noise returns grayscale or RGB values");
    brna.def_property_update(prop, 0, Some("rna_Texture_nodes_update"));
    prop = brna.def_property(srna, "nabla", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.001, 0.1);
    brna.def_property_ui_range(prop, 0.001, 0.1, 1.0, 2);
    brna.def_property_ui_text(prop, "Nabla", "Size of derivative offset used for calculating normal");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
}

fn rna_def_texture_wood(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_wood_stype: &[EnumPropertyItem] = &[
        item(TEX_BAND, "BANDS", 0, "Bands", "Use standard wood texture in bands"),
        item(TEX_RING, "RINGS", 0, "Rings", "Use wood texture in rings"),
        item(TEX_BANDNOISE, "BANDNOISE", 0, "Band Noise", "Add noise to standard wood"),
        item(TEX_RINGNOISE, "RINGNOISE", 0, "Ring Noise", "Add noise to rings"),
    ];
    static prop_wood_noisebasis2: &[EnumPropertyItem] = &[
        item(TEX_SIN, "SIN", 0, "Sine", "Use a sine wave to produce bands"),
        item(TEX_SAW, "SAW", 0, "Saw", "Use a saw wave to produce bands"),
        item(TEX_TRI, "TRI", 0, "Tri", "Use a triangle wave to produce bands"),
    ];
    srna = brna.def_struct("WoodTexture", Some("Texture"));
    brna.def_struct_ui_text(srna, "Wood Texture", "Procedural noise texture");
    brna.def_struct_sdna(srna, "Tex");
    prop = brna.def_property(srna, "noise_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("noisesize"));
    brna.def_property_range(prop, 0.0001, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0001, 2.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Noise Size", "Scaling for noise input");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "turbulence", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("turbul"));
    brna.def_property_range(prop, 0.0001, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0001, 200.0, 10.0, 2);
    brna.def_property_ui_text(prop, "Turbulence", "Turbulence of the bandnoise and ringnoise types");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "noise_basis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("noisebasis"));
    brna.def_property_enum_items(prop, prop_noise_basis_items);
    brna.def_property_ui_text(prop, "Noise Basis", "Noise basis used for turbulence");
    brna.def_property_update(prop, 0, Some("rna_Texture_nodes_update"));
    prop = brna.def_property(srna, "noise_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("noisetype"));
    brna.def_property_enum_items(prop, prop_noise_type);
    brna.def_property_ui_text(prop, "Noise Type", "");
    brna.def_property_update(prop, 0, Some("rna_Texture_nodes_update"));
    prop = brna.def_property(srna, "wood_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("stype"));
    brna.def_property_enum_items(prop, prop_wood_stype);
    brna.def_property_ui_text(prop, "Pattern", "");
    brna.def_property_translation_context(prop, Some("Texture"));
    brna.def_property_update(prop, 0, Some("rna_Texture_nodes_update"));
    prop = brna.def_property(srna, "noise_basis_2", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("noisebasis2"));
    brna.def_property_enum_items(prop, prop_wood_noisebasis2);
    brna.def_property_ui_text(prop, "Noise Basis 2", "");
    brna.def_property_update(prop, 0, Some("rna_Texture_nodes_update"));
    prop = brna.def_property(srna, "nabla", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.001, 0.1);
    brna.def_property_ui_range(prop, 0.001, 0.1, 1.0, 2);
    brna.def_property_ui_text(prop, "Nabla", "Size of derivative offset used for calculating normal");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
}

fn rna_def_texture_marble(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_marble_stype: &[EnumPropertyItem] = &[
        item(TEX_SOFT, "SOFT", 0, "Soft", "Use soft marble"),
        item(TEX_SHARP, "SHARP", 0, "Sharp", "Use more clearly defined marble"),
        item(TEX_SHARPER, "SHARPER", 0, "Sharper", "Use very clearly defined marble"),
    ];
    static prop_marble_noisebasis2: &[EnumPropertyItem] = &[
        item(TEX_SIN, "SIN", 0, "Sin", "Use a sine wave to produce bands"),
        item(TEX_SAW, "SAW", 0, "Saw", "Use a saw wave to produce bands"),
        item(TEX_TRI, "TRI", 0, "Tri", "Use a triangle wave to produce bands"),
    ];
    srna = brna.def_struct("MarbleTexture", Some("Texture"));
    brna.def_struct_ui_text(srna, "Marble Texture", "Procedural noise texture");
    brna.def_struct_sdna(srna, "Tex");
    prop = brna.def_property(srna, "noise_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("noisesize"));
    brna.def_property_range(prop, 0.0001, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0001, 2.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Noise Size", "Scaling for noise input");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "turbulence", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("turbul"));
    brna.def_property_range(prop, 0.0001, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0001, 200.0, 10.0, 2);
    brna.def_property_ui_text(prop, "Turbulence", "Turbulence of the bandnoise and ringnoise types");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "noise_depth", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("noisedepth"));
    brna.def_property_range(prop, 0.0, 30.0);
    brna.def_property_ui_range(prop, 0.0, 24.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Noise Depth", "Depth of the cloud calculation");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "noise_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("noisetype"));
    brna.def_property_enum_items(prop, prop_noise_type);
    brna.def_property_ui_text(prop, "Noise Type", "");
    brna.def_property_update(prop, 0, Some("rna_Texture_nodes_update"));
    prop = brna.def_property(srna, "marble_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("stype"));
    brna.def_property_enum_items(prop, prop_marble_stype);
    brna.def_property_ui_text(prop, "Pattern", "");
    brna.def_property_translation_context(prop, Some("Texture"));
    brna.def_property_update(prop, 0, Some("rna_Texture_nodes_update"));
    prop = brna.def_property(srna, "noise_basis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("noisebasis"));
    brna.def_property_enum_items(prop, prop_noise_basis_items);
    brna.def_property_ui_text(prop, "Noise Basis", "Noise basis used for turbulence");
    brna.def_property_update(prop, 0, Some("rna_Texture_nodes_update"));
    prop = brna.def_property(srna, "noise_basis_2", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("noisebasis2"));
    brna.def_property_enum_items(prop, prop_marble_noisebasis2);
    brna.def_property_ui_text(prop, "Noise Basis 2", "");
    brna.def_property_update(prop, 0, Some("rna_Texture_nodes_update"));
    prop = brna.def_property(srna, "nabla", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.001, 0.1);
    brna.def_property_ui_range(prop, 0.001, 0.1, 1.0, 2);
    brna.def_property_ui_text(prop, "Nabla", "Size of derivative offset used for calculating normal");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
}

fn rna_def_texture_magic(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MagicTexture", Some("Texture"));
    brna.def_struct_ui_text(srna, "Magic Texture", "Procedural noise texture");
    brna.def_struct_sdna(srna, "Tex");
    prop = brna.def_property(srna, "turbulence", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("turbul"));
    brna.def_property_range(prop, 0.0001, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0001, 200.0, 10.0, 2);
    brna.def_property_ui_text(prop, "Turbulence", "Turbulence of the noise");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "noise_depth", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("noisedepth"));
    brna.def_property_range(prop, 0.0, 30.0);
    brna.def_property_ui_range(prop, 0.0, 24.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Noise Depth", "Depth of the noise");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
}

fn rna_def_texture_blend(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_blend_progression: &[EnumPropertyItem] = &[
        item(TEX_LIN, "LINEAR", 0, "Linear", "Create a linear progression"),
        item(TEX_QUAD, "QUADRATIC", 0, "Quadratic", "Create a quadratic progression"),
        item(TEX_EASE, "EASING", 0, "Easing", "Create a progression easing from one step to the next"),
        item(TEX_DIAG, "DIAGONAL", 0, "Diagonal", "Create a diagonal progression"),
        item(TEX_SPHERE, "SPHERICAL", 0, "Spherical", "Create a spherical progression"),
        item(TEX_HALO, "QUADRATIC_SPHERE", 0, "Quadratic Sphere", "Create a quadratic progression in the shape of a sphere"),
        item(TEX_RAD, "RADIAL", 0, "Radial", "Create a radial progression"),
    ];
    static prop_flip_axis_items: &[EnumPropertyItem] = &[
        item(0, "HORIZONTAL", 0, "Horizontal", "No flipping"),
        item(TEX_FLIPBLEND, "VERTICAL", 0, "Vertical", "Flip the texture's X and Y axis"),
    ];
    srna = brna.def_struct("BlendTexture", Some("Texture"));
    brna.def_struct_ui_text(srna, "Blend Texture", "Procedural color blending texture");
    brna.def_struct_sdna(srna, "Tex");
    prop = brna.def_property(srna, "progression", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("stype"));
    brna.def_property_enum_items(prop, prop_blend_progression);
    brna.def_property_ui_text(prop, "Progression", "Style of the color blending");
    brna.def_property_update(prop, 0, Some("rna_Texture_nodes_update"));
    prop = brna.def_property(srna, "use_flip_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, prop_flip_axis_items);
    brna.def_property_ui_text(prop, "Flip Axis", "Flip the texture's X and Y axis");
    brna.def_property_update(prop, 0, Some("rna_Texture_nodes_update"));
}

fn rna_def_texture_stucci(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_stucci_stype: &[EnumPropertyItem] = &[
        item(TEX_PLASTIC, "PLASTIC", 0, "Plastic", "Use standard stucci"),
        item(TEX_WALLIN, "WALL_IN", 0, "Wall In", "Create Dimples"),
        item(TEX_WALLOUT, "WALL_OUT", 0, "Wall Out", "Create Ridges"),
    ];
    srna = brna.def_struct("StucciTexture", Some("Texture"));
    brna.def_struct_ui_text(srna, "Stucci Texture", "Procedural noise texture");
    brna.def_struct_sdna(srna, "Tex");
    prop = brna.def_property(srna, "turbulence", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("turbul"));
    brna.def_property_range(prop, 0.0001, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0001, 200.0, 10.0, 2);
    brna.def_property_ui_text(prop, "Turbulence", "Turbulence of the noise");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "noise_basis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("noisebasis"));
    brna.def_property_enum_items(prop, prop_noise_basis_items);
    brna.def_property_ui_text(prop, "Noise Basis", "Noise basis used for turbulence");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "noise_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("noisesize"));
    brna.def_property_range(prop, 0.0001, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0001, 2.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Noise Size", "Scaling for noise input");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "noise_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("noisetype"));
    brna.def_property_enum_items(prop, prop_noise_type);
    brna.def_property_ui_text(prop, "Noise Type", "");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "stucci_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("stype"));
    brna.def_property_enum_items(prop, prop_stucci_stype);
    brna.def_property_ui_text(prop, "Pattern", "");
    brna.def_property_translation_context(prop, Some("Texture"));
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
}

fn rna_def_texture_noise(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("NoiseTexture", Some("Texture"));
    brna.def_struct_ui_text(srna, "Noise Texture", "Procedural noise texture");
    brna.def_struct_sdna(srna, "Tex");
}

fn rna_def_texture_image(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_image_extension: &[EnumPropertyItem] = &[
        item(TEX_EXTEND, "EXTEND", 0, "Extend", "Extend by repeating edge pixels of the image"),
        item(TEX_CLIP, "CLIP", 0, "Clip", "Clip to image size and set exterior pixels as transparent"),
        item(TEX_CLIPCUBE, "CLIP_CUBE", 0, "Clip Cube", "Clip to cubic-shaped area around the image and set exterior pixels as transparent"),
        item(TEX_REPEAT, "REPEAT", 0, "Repeat", "Cause the image to repeat horizontally and vertically"),
        item(TEX_CHECKER, "CHECKER", 0, "Checker", "Cause the image to repeat in checker board pattern"),
    ];
    srna = brna.def_struct("ImageTexture", Some("Texture"));
    brna.def_struct_ui_text(srna, "Image Texture", "");
    brna.def_struct_sdna(srna, "Tex");
    prop = brna.def_property(srna, "use_interpolation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("imaflag"), TEX_INTERPOL as i64);
    brna.def_property_ui_text(prop, "Interpolation", "Interpolate pixels using selected filter");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "use_flip_axis", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("imaflag"), TEX_IMAROT as i64);
    brna.def_property_ui_text(prop, "Flip Axis", "Flip the texture's X and Y axis");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "use_alpha", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("imaflag"), TEX_USEALPHA as i64);
    brna.def_property_ui_text(prop, "Use Alpha", "Use the alpha channel information in the image");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "use_calculate_alpha", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("imaflag"), TEX_CALCALPHA as i64);
    brna.def_property_ui_text(prop, "Calculate Alpha", "Calculate an alpha channel based on RGB values in the image");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "invert_alpha", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TEX_NEGALPHA as i64);
    brna.def_property_ui_text(prop, "Invert Alpha", "Invert all the alpha values in the image");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    rna_def_filter_common(brna, srna);
    prop = brna.def_property(srna, "extension", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("extend"));
    brna.def_property_enum_items(prop, prop_image_extension);
    brna.def_property_ui_text(prop, "Extension", "How the image is extrapolated past its original bounds");
    brna.def_property_translation_context(prop, Some("Image"));
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "repeat_x", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("xrepeat"));
    brna.def_property_range(prop, 1.0, 512.0);
    brna.def_property_ui_text(prop, "Repeat X", "Repetition multiplier in the X direction");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "repeat_y", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("yrepeat"));
    brna.def_property_range(prop, 1.0, 512.0);
    brna.def_property_ui_text(prop, "Repeat Y", "Repetition multiplier in the Y direction");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "use_mirror_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TEX_REPEAT_XMIR as i64);
    brna.def_property_ui_text(prop, "Mirror X", "Mirror the image repetition on the X direction");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "use_mirror_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TEX_REPEAT_YMIR as i64);
    brna.def_property_ui_text(prop, "Mirror Y", "Mirror the image repetition on the Y direction");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "use_checker_odd", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TEX_CHECKER_ODD as i64);
    brna.def_property_ui_text(prop, "Checker Odd", "Odd checker tiles");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "use_checker_even", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TEX_CHECKER_EVEN as i64);
    brna.def_property_ui_text(prop, "Checker Even", "Even checker tiles");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "checker_distance", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("checkerdist"));
    brna.def_property_range(prop, 0.0, 0.99);
    brna.def_property_ui_range(prop, 0.0, 0.99, 0.1, 2);
    brna.def_property_ui_text(prop, "Checker Distance", "Distance between checker tiles");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "crop_min_x", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("cropxmin"));
    brna.def_property_range(prop, -10.0, 10.0);
    brna.def_property_ui_range(prop, -10.0, 10.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Crop Minimum X", "Minimum X value to crop the image");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "crop_min_y", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("cropymin"));
    brna.def_property_range(prop, -10.0, 10.0);
    brna.def_property_ui_range(prop, -10.0, 10.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Crop Minimum Y", "Minimum Y value to crop the image");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "crop_max_x", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("cropxmax"));
    brna.def_property_range(prop, -10.0, 10.0);
    brna.def_property_ui_range(prop, -10.0, 10.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Crop Maximum X", "Maximum X value to crop the image");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "crop_max_y", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("cropymax"));
    brna.def_property_range(prop, -10.0, 10.0);
    brna.def_property_ui_range(prop, -10.0, 10.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Crop Maximum Y", "Maximum Y value to crop the image");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "image", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("ima"));
    brna.def_property_struct_type(prop, "Image");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Image", "");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Image_no_renderresult_or_viewer_poll"));
    prop = brna.def_property(srna, "image_user", PROP_POINTER, PROP_NEVER_NULL as i32);
    brna.def_property_pointer_sdna(prop, None, Some("iuser"));
    brna.def_property_ui_text(prop, "Image User", "Parameters defining which layer, pass and frame of the image is displayed");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "use_normal_map", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("imaflag"), TEX_NORMALMAP as i64);
    brna.def_property_ui_text(prop, "Normal Map", "Use image RGB values for normal mapping");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
}

fn rna_def_texture_musgrave(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_musgrave_type: &[EnumPropertyItem] = &[
        item(TEX_MFRACTAL, "MULTIFRACTAL", 0, "Multifractal", "Use Perlin noise as a basis"),
        item(TEX_RIDGEDMF, "RIDGED_MULTIFRACTAL", 0, "Ridged Multifractal", "Use Perlin noise with inflection as a basis"),
        item(TEX_HYBRIDMF, "HYBRID_MULTIFRACTAL", 0, "Hybrid Multifractal", "Use Perlin noise as a basis, with extended controls"),
        item(TEX_FBM, "FBM", 0, "fBM", "Fractal Brownian Motion, use Brownian noise as a basis"),
        item(TEX_HTERRAIN, "HETERO_TERRAIN", 0, "Hetero Terrain", "Similar to multifractal"),
    ];
    srna = brna.def_struct("MusgraveTexture", Some("Texture"));
    brna.def_struct_ui_text(srna, "Musgrave", "Procedural musgrave texture");
    brna.def_struct_sdna(srna, "Tex");
    prop = brna.def_property(srna, "musgrave_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("stype"));
    brna.def_property_enum_items(prop, prop_musgrave_type);
    brna.def_property_ui_text(prop, "Type", "Fractal noise algorithm");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "dimension_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("mg_H"));
    brna.def_property_range(prop, 0.0001, 2.0);
    brna.def_property_ui_range(prop, 0.0001, 2.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Highest Dimension", "Highest fractal dimension");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "lacunarity", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("mg_lacunarity"));
    brna.def_property_range(prop, 0.0, 6.0);
    brna.def_property_ui_range(prop, 0.0, 6.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Lacunarity", "Gap between successive frequencies");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "octaves", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("mg_octaves"));
    brna.def_property_range(prop, 0.0, 8.0);
    brna.def_property_ui_range(prop, 0.0, 8.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Octaves", "Number of frequencies used");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "offset", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("mg_offset"));
    brna.def_property_range(prop, 0.0, 6.0);
    brna.def_property_ui_range(prop, 0.0, 6.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Offset", "The fractal offset");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "gain", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("mg_gain"));
    brna.def_property_range(prop, 0.0, 6.0);
    brna.def_property_ui_range(prop, 0.0, 6.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Gain", "The gain multiplier");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "noise_intensity", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("ns_outscale"));
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_range(prop, 0.0, 10.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Noise Intensity", "Intensity of the noise");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "noise_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("noisesize"));
    brna.def_property_range(prop, 0.0001, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0001, 2.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Noise Size", "Scaling for noise input");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "noise_basis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("noisebasis"));
    brna.def_property_enum_items(prop, prop_noise_basis_items);
    brna.def_property_ui_text(prop, "Noise Basis", "Noise basis used for turbulence");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "nabla", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.001, 0.1);
    brna.def_property_ui_range(prop, 0.001, 0.1, 1.0, 2);
    brna.def_property_ui_text(prop, "Nabla", "Size of derivative offset used for calculating normal");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
}

fn rna_def_texture_voronoi(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_distance_metric_items: &[EnumPropertyItem] = &[
        item(TEX_DISTANCE, "DISTANCE", 0, "Actual Distance", "sqrt(x*x+y*y+z*z)"),
        item(TEX_DISTANCE_SQUARED, "DISTANCE_SQUARED", 0, "Distance Squared", "(x*x+y*y+z*z)"),
        item(TEX_MANHATTAN, "MANHATTAN", 0, "Manhattan", "The length of the distance in axial directions"),
        item(TEX_CHEBYCHEV, "CHEBYCHEV", 0, "Chebychev", "The length of the longest Axial journey"),
        item(TEX_MINKOVSKY_HALF, "MINKOVSKY_HALF", 0, "Minkowski 1/2", "Set Minkowski variable to 0.5"),
        item(TEX_MINKOVSKY_FOUR, "MINKOVSKY_FOUR", 0, "Minkowski 4", "Set Minkowski variable to 4"),
        item(TEX_MINKOVSKY, "MINKOVSKY", 0, "Minkowski", "Use the Minkowski function to calculate distance (exponent value determines the shape of the boundaries)"),
    ];
    static prop_coloring_items: &[EnumPropertyItem] = &[
        item(TEX_INTENSITY, "INTENSITY", 0, "Intensity", "Only calculate intensity"),
        item(TEX_COL1, "POSITION", 0, "Position", "Color cells by position"),
        item(TEX_COL2, "POSITION_OUTLINE", 0, "Position and Outline", "Use position plus an outline based on F2-F1"),
        item(TEX_COL3, "POSITION_OUTLINE_INTENSITY", 0, "Position, Outline, and Intensity", "Multiply position and outline by intensity"),
    ];
    srna = brna.def_struct("VoronoiTexture", Some("Texture"));
    brna.def_struct_ui_text(srna, "Voronoi", "Procedural voronoi texture");
    brna.def_struct_sdna(srna, "Tex");
    prop = brna.def_property(srna, "weight_1", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("vn_w1"));
    brna.def_property_range(prop, -2.0, 2.0);
    brna.def_property_ui_text(prop, "Weight 1", "Voronoi feature weight 1");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "weight_2", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("vn_w2"));
    brna.def_property_range(prop, -2.0, 2.0);
    brna.def_property_ui_text(prop, "Weight 2", "Voronoi feature weight 2");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "weight_3", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("vn_w3"));
    brna.def_property_range(prop, -2.0, 2.0);
    brna.def_property_ui_text(prop, "Weight 3", "Voronoi feature weight 3");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "weight_4", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("vn_w4"));
    brna.def_property_range(prop, -2.0, 2.0);
    brna.def_property_ui_text(prop, "Weight 4", "Voronoi feature weight 4");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "minkovsky_exponent", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("vn_mexp"));
    brna.def_property_range(prop, 0.01, 10.0);
    brna.def_property_ui_text(prop, "Minkowski Exponent", "Minkowski exponent");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "distance_metric", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("vn_distm"));
    brna.def_property_enum_items(prop, prop_distance_metric_items);
    brna.def_property_ui_text(prop, "Distance Metric", "Algorithm used to calculate distance of sample points to feature points");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "color_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("vn_coltype"));
    brna.def_property_enum_items(prop, prop_coloring_items);
    brna.def_property_ui_text(prop, "Coloring", "");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "noise_intensity", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("ns_outscale"));
    brna.def_property_range(prop, 0.01, 10.0);
    brna.def_property_ui_text(prop, "Noise Intensity", "Scales the intensity of the noise");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "noise_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("noisesize"));
    brna.def_property_range(prop, 0.0001, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0001, 2.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Noise Size", "Scaling for noise input");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "nabla", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.001, 0.1);
    brna.def_property_ui_range(prop, 0.001, 0.1, 1.0, 2);
    brna.def_property_ui_text(prop, "Nabla", "Size of derivative offset used for calculating normal");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
}

fn rna_def_texture_distorted_noise(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("DistortedNoiseTexture", Some("Texture"));
    brna.def_struct_ui_text(srna, "Distorted Noise", "Procedural distorted noise texture");
    brna.def_struct_sdna(srna, "Tex");
    prop = brna.def_property(srna, "distortion", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("dist_amount"));
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_text(prop, "Distortion Amount", "Amount of distortion");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "noise_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("noisesize"));
    brna.def_property_range(prop, 0.0001, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0001, 2.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Noise Size", "Scaling for noise input");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "noise_basis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("noisebasis2"));
    brna.def_property_enum_items(prop, prop_noise_basis_items);
    brna.def_property_ui_text(prop, "Noise Basis", "Noise basis used for turbulence");
    brna.def_property_update(prop, 0, Some("rna_Texture_nodes_update"));
    prop = brna.def_property(srna, "noise_distortion", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("noisebasis"));
    brna.def_property_enum_items(prop, prop_noise_basis_items);
    brna.def_property_ui_text(prop, "Noise Distortion", "Noise basis for the distortion");
    brna.def_property_update(prop, 0, Some("rna_Texture_nodes_update"));
    prop = brna.def_property(srna, "nabla", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.001, 0.1);
    brna.def_property_ui_range(prop, 0.001, 0.1, 1.0, 2);
    brna.def_property_ui_text(prop, "Nabla", "Size of derivative offset used for calculating normal");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
}

fn rna_def_texture(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Texture", Some("ID"));
    brna.def_struct_sdna(srna, "Tex");
    brna.def_struct_ui_text(srna, "Texture", "Texture data-block used by materials, lights, worlds and brushes");
    brna.def_struct_ui_icon(srna, ICON_TEXTURE_DATA);
    brna.def_struct_refine_func(srna, Some("rna_Texture_refine"));
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, rna_enum_texture_type_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_Texture_type_set"), None);
    brna.def_property_ui_text(prop, "Type", "");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "use_clamp", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), TEX_NO_CLAMP as i64);
    brna.def_property_ui_text(prop, "Clamp", "Set negative texture RGB and intensity values to zero, for some uses like displacement this option can be disabled to get the full range");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "use_color_ramp", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TEX_COLORBAND as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_Texture_use_color_ramp_set"));
    brna.def_property_ui_text(prop, "Use Color Ramp", "Map the texture intensity to the color ramp. Note that the alpha value is used for image textures, enable \"Calculate Alpha\" for images without an alpha channel.");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "color_ramp", PROP_POINTER, PROP_NEVER_NULL as i32);
    brna.def_property_pointer_sdna(prop, None, Some("coba"));
    brna.def_property_struct_type(prop, "ColorRamp");
    brna.def_property_ui_text(prop, "Color Ramp", "");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "intensity", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("bright"));
    brna.def_property_range(prop, 0.0, 2.0);
    brna.def_property_ui_range(prop, 0.0, 2.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Brightness", "Adjust the brightness of the texture");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "contrast", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 5.0);
    brna.def_property_ui_range(prop, 0.0, 5.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Contrast", "Adjust the contrast of the texture");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "saturation", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 2.0);
    brna.def_property_ui_range(prop, 0.0, 2.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Saturation", "Adjust the saturation of colors in the texture");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "factor_red", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("rfac"));
    brna.def_property_range(prop, 0.0, 2.0);
    brna.def_property_ui_range(prop, 0.0, 2.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Factor Red", "");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "factor_green", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("gfac"));
    brna.def_property_range(prop, 0.0, 2.0);
    brna.def_property_ui_range(prop, 0.0, 2.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Factor Green", "");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "factor_blue", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("bfac"));
    brna.def_property_range(prop, 0.0, 2.0);
    brna.def_property_ui_range(prop, 0.0, 2.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Factor Blue", "");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "use_preview_alpha", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TEX_PRV_ALPHA as i64);
    brna.def_property_ui_text(prop, "Show Alpha", "Show Alpha in Preview Render");
    brna.def_property_update(prop, 0, Some("rna_Texture_update"));
    prop = brna.def_property(srna, "use_nodes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("use_nodes"), 1);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_ui_text(prop, "Use Nodes", "Make this a node-based texture");
    brna.def_property_update(prop, 0, Some("rna_Texture_use_nodes_update"));
    prop = brna.def_property(srna, "node_tree", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("nodetree"));
    brna.def_property_clear_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Node Tree", "Node tree for node-based textures");
    brna.def_property_update(prop, 0, Some("rna_Texture_nodes_update"));
    rna_def_animdata_common(brna, srna);
    rna_def_texture_clouds(brna);
    rna_def_texture_wood(brna);
    rna_def_texture_marble(brna);
    rna_def_texture_magic(brna);
    rna_def_texture_blend(brna);
    rna_def_texture_stucci(brna);
    rna_def_texture_noise(brna);
    rna_def_texture_image(brna);
    rna_def_texture_musgrave(brna);
    rna_def_texture_voronoi(brna);
    rna_def_texture_distorted_noise(brna);
    api_texture(brna, srna);
}

pub fn def_texture(brna: &mut BlenderRna) {
    rna_def_texture(brna);
    rna_def_mtex(brna);
    rna_def_texmapping(brna);
    rna_def_colormapping(brna);
}
