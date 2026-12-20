// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_dynamicpaint.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_prop_dynamicpaint_type_items: &[EnumPropertyItem] = &[
    item(MOD_DYNAMICPAINT_TYPE_CANVAS, "CANVAS", 0, "Canvas", ""),
    item(MOD_DYNAMICPAINT_TYPE_BRUSH, "BRUSH", 0, "Brush", ""),
];

fn rna_def_canvas_surfaces(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    brna.def_property_srna(cprop, "DynamicPaintSurfaces");
    srna = brna.def_struct("DynamicPaintSurfaces", None);
    brna.def_struct_sdna(srna, "DynamicPaintCanvasSettings");
    brna.def_struct_ui_text(srna, "Canvas Surfaces", "Collection of Dynamic Paint Canvas surfaces");
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, Some("rna_Surface_active_point_index_get"), Some("rna_Surface_active_point_index_set"), Some("rna_Surface_active_point_range"));
    brna.def_property_ui_text(prop, "Active Point Cache Index", "");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "DynamicPaintSurface");
    brna.def_property_pointer_funcs(prop, Some("rna_PaintSurface_active_get"), None, None, None);
    brna.def_property_ui_text(prop, "Active Surface", "Active Dynamic Paint surface being displayed");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
}

fn rna_def_canvas_surface(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut parm: PropId;
    let mut func: FuncId;
    static prop_dynamicpaint_surface_format: &[EnumPropertyItem] = &[
        item(MOD_DPAINT_SURFACE_F_VERTEX, "VERTEX", ICON_OUTLINER_DATA_MESH, "Vertex", ""),
        item(MOD_DPAINT_SURFACE_F_IMAGESEQ, "IMAGE", ICON_FILE_IMAGE, "Image Sequence", ""),
    ];
    static prop_dynamicpaint_surface_type: &[EnumPropertyItem] = &[
        item(MOD_DPAINT_SURFACE_T_PAINT, "PAINT", 0, "Paint", ""),
    ];
    static prop_dynamicpaint_init_color_type: &[EnumPropertyItem] = &[
        item(MOD_DPAINT_INITIAL_NONE, "NONE", 0, "None", ""),
        item(MOD_DPAINT_INITIAL_COLOR, "COLOR", ICON_COLOR, "Color", ""),
        item(MOD_DPAINT_INITIAL_TEXTURE, "TEXTURE", ICON_TEXTURE, "UV Texture", ""),
        item(MOD_DPAINT_INITIAL_VERTEXCOLOR, "VERTEX_COLOR", ICON_GROUP_VCOL, "Vertex Color", ""),
    ];
    static prop_dynamicpaint_effecttype: &[EnumPropertyItem] = &[
        item(1, "SPREAD", 0, "Spread", ""),
        item(2, "DRIP", 0, "Drip", ""),
        item(3, "SHRINK", 0, "Shrink", ""),
    ];
    static prop_dynamicpaint_image_fileformat: &[EnumPropertyItem] = &[
        item(MOD_DPAINT_IMGFORMAT_PNG, "PNG", 0, "PNG", ""),
        item(MOD_DPAINT_IMGFORMAT_OPENEXR, "OPENEXR", 0, "OpenEXR", ""),
    ];
    static prop_dynamicpaint_displace_type: &[EnumPropertyItem] = &[
        item(MOD_DPAINT_DISP_DISPLACE, "DISPLACE", 0, "Displacement", ""),
        item(MOD_DPAINT_DISP_DEPTH, "DEPTH", 0, "Depth", ""),
    ];
    srna = brna.def_struct("DynamicPaintSurface", None);
    brna.def_struct_sdna(srna, "DynamicPaintSurface");
    brna.def_struct_ui_text(srna, "Paint Surface", "A canvas surface layer");
    brna.def_struct_path_func(srna, Some("rna_DynamicPaintSurface_path"));
    prop = brna.def_property(srna, "surface_format", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_sdna(prop, None, Some("format"));
    brna.def_property_enum_items(prop, prop_dynamicpaint_surface_format);
    brna.def_property_ui_text(prop, "Format", "Surface Format");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaintSurfaces_changeFormat"));
    prop = brna.def_property(srna, "surface_type", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, prop_dynamicpaint_surface_type);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_DynamicPaint_surface_type_itemf"));
    brna.def_property_ui_text(prop, "Surface Type", "Surface Type");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaintSurface_changeType"));
    prop = brna.def_property(srna, "is_active", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_ACTIVE as i64);
    brna.def_property_ui_text(prop, "Is Active", "Toggle whether surface is processed or ignored");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "Surface name");
    brna.def_property_update(prop, NC_OBJECT, Some("rna_DynamicPaintSurface_uniqueName"));
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "brush_collection", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Collection");
    brna.def_property_pointer_sdna(prop, None, Some("brush_group"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Brush Collection", "Only use brush objects from this collection");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaintSurface_reset_dependency"));
    prop = brna.def_property(srna, "use_dissolve", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_DISSOLVE as i64);
    brna.def_property_ui_text(prop, "Dissolve", "Enable to make surface changes disappear over time");
    brna.def_property_translation_context(prop, Some("Simulation"));
    prop = brna.def_property(srna, "dissolve_speed", PROP_INT, PROP_TIME);
    brna.def_property_int_sdna(prop, None, Some("diss_speed"));
    brna.def_property_range(prop, 1.0, 10000.0);
    brna.def_property_ui_range(prop, 1.0, 10000.0, 5.0, -1);
    brna.def_property_ui_text(prop, "Dissolve Time", "Approximately in how many frames should dissolve happen");
    prop = brna.def_property(srna, "use_drying", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_USE_DRYING as i64);
    brna.def_property_ui_text(prop, "Dry", "Enable to make surface wetness dry over time");
    prop = brna.def_property(srna, "dry_speed", PROP_INT, PROP_TIME);
    brna.def_property_range(prop, 1.0, 10000.0);
    brna.def_property_ui_range(prop, 1.0, 10000.0, 5.0, -1);
    brna.def_property_ui_text(prop, "Dry Time", "Approximately in how many frames should drying happen");
    prop = brna.def_property(srna, "image_resolution", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 16.0, 4096.0);
    brna.def_property_ui_range(prop, 16.0, 4096.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Resolution", "Output image resolution");
    prop = brna.def_property(srna, "uv_layer", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("uvlayer_name"));
    brna.def_property_ui_text(prop, "UV Map", "UV map name");
    brna.def_property_string_funcs(prop, None, None, Some("rna_DynamicPaint_uvlayer_set"));
    prop = brna.def_property(srna, "frame_start", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("start_frame"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 1.0, MAXFRAMEF as f64);
    brna.def_property_ui_range(prop, 1.0, 9999.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Start Frame", "Simulation start frame");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaintSurfaces_updateFrames"));
    prop = brna.def_property(srna, "frame_end", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("end_frame"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 1.0, MAXFRAMEF as f64);
    brna.def_property_ui_range(prop, 1.0, 9999.0, 1.0, -1);
    brna.def_property_ui_text(prop, "End Frame", "Simulation end frame");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaintSurfaces_updateFrames"));
    prop = brna.def_property(srna, "frame_substeps", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("substeps"));
    brna.def_property_range(prop, 0.0, 20.0);
    brna.def_property_ui_range(prop, 0.0, 10.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Sub-Steps", "Do extra frames between scene frames to ensure smooth motion");
    prop = brna.def_property(srna, "use_antialiasing", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_ANTIALIAS as i64);
    brna.def_property_ui_text(prop, "Anti-Aliasing", "Use 5× multisampling to smooth paint edges");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaintSurface_reset"));
    prop = brna.def_property(srna, "brush_influence_scale", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("influence_scale"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Influence Scale", "Adjust influence brush objects have on this surface");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "brush_radius_scale", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("radius_scale"));
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Radius Scale", "Adjust radius of proximity brushes or particles for this surface");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "init_color_type", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, prop_dynamicpaint_init_color_type);
    brna.def_property_ui_text(prop, "Initial Color", "");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING_DRAW | ND_MODIFIER, Some("rna_DynamicPaintSurface_initialcolortype"));
    prop = brna.def_property(srna, "init_color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Color", "Initial color of the surface");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING_DRAW | ND_MODIFIER, Some("rna_DynamicPaintSurface_reset"));
    prop = brna.def_property(srna, "init_texture", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Texture", "");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING_DRAW | ND_MODIFIER, Some("rna_DynamicPaintSurface_reset"));
    prop = brna.def_property(srna, "init_layername", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Data Layer", "");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING_DRAW | ND_MODIFIER, Some("rna_DynamicPaintSurface_reset"));
    prop = brna.def_property(srna, "effect_ui", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, prop_dynamicpaint_effecttype);
    brna.def_property_ui_text(prop, "Effect Type", "");
    prop = brna.def_property(srna, "use_dry_log", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_DRY_LOG as i64);
    brna.def_property_ui_text(prop, "Slow", "Use logarithmic drying (makes high values to dry faster than low values)");
    prop = brna.def_property(srna, "use_dissolve_log", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_DISSOLVE_LOG as i64);
    brna.def_property_ui_text(prop, "Slow", "Use logarithmic dissolve (makes high values to fade faster than low values)");
    prop = brna.def_property(srna, "use_spread", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_sdna(prop, None, Some("effect"), MOD_DPAINT_EFFECT_DO_SPREAD as i64);
    brna.def_property_ui_text(prop, "Use Spread", "Process spread effect (spread wet paint around surface)");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaintSurface_reset"));
    prop = brna.def_property(srna, "spread_speed", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("spread_speed"));
    brna.def_property_range(prop, 0.001, 10.0);
    brna.def_property_ui_range(prop, 0.01, 5.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Spread Speed", "How fast spread effect moves on the canvas surface");
    prop = brna.def_property(srna, "color_dry_threshold", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("color_dry_threshold"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Color Dry", "The wetness level when colors start to shift to the background");
    prop = brna.def_property(srna, "color_spread_speed", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("color_spread_speed"));
    brna.def_property_range(prop, 0.0, 2.0);
    brna.def_property_ui_range(prop, 0.0, 2.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Color Spread", "How fast colors get mixed within wet paint");
    prop = brna.def_property(srna, "use_drip", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_sdna(prop, None, Some("effect"), MOD_DPAINT_EFFECT_DO_DRIP as i64);
    brna.def_property_ui_text(prop, "Use Drip", "Process drip effect (drip wet paint to gravity direction)");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaintSurface_reset"));
    prop = brna.def_property(srna, "use_shrink", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_sdna(prop, None, Some("effect"), MOD_DPAINT_EFFECT_DO_SHRINK as i64);
    brna.def_property_ui_text(prop, "Use Shrink", "Process shrink effect (shrink paint areas)");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaintSurface_reset"));
    prop = brna.def_property(srna, "shrink_speed", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("shrink_speed"));
    brna.def_property_range(prop, 0.001, 10.0);
    brna.def_property_ui_range(prop, 0.01, 5.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Shrink Speed", "How fast shrink effect moves on the canvas surface");
    prop = brna.def_property(srna, "effector_weights", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "EffectorWeights");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Effector Weights", "");
    prop = brna.def_property(srna, "drip_velocity", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("drip_vel"));
    brna.def_property_range(prop, -200.0, 200.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Velocity", "How much surface velocity affects dripping");
    prop = brna.def_property(srna, "drip_acceleration", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("drip_acc"));
    brna.def_property_range(prop, -200.0, 200.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Acceleration", "How much surface acceleration affects dripping");
    prop = brna.def_property(srna, "use_premultiply", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_MULALPHA as i64);
    brna.def_property_ui_text(prop, "Premultiply Alpha", "Multiply color by alpha (recommended for Blender input)");
    prop = brna.def_property(srna, "image_output_path", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_sdna(prop, None, Some("image_output_path"));
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_ui_text(prop, "Output Path", "Directory to save the textures");
    prop = brna.def_property(srna, "output_name_a", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("output_name"));
    brna.def_property_ui_text(prop, "Output Name", "Name used to save output from this surface");
    prop = brna.def_property(srna, "use_output_a", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_OUT1 as i64);
    brna.def_property_ui_text(prop, "Use Output", "Save this output layer");
    prop = brna.def_property(srna, "output_name_b", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("output_name2"));
    brna.def_property_ui_text(prop, "Output Name", "Name used to save output from this surface");
    prop = brna.def_property(srna, "use_output_b", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_OUT2 as i64);
    brna.def_property_ui_text(prop, "Use Output", "Save this output layer");
    func = brna.def_function(srna, "output_exists", Some("rna_DynamicPaint_is_output_exists"));
    brna.def_function_ui_description(func, "Checks if surface output layer of given name exists");
    parm = brna.def_pointer(func, "object", "Object", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_int(func, "index", 0, 0, 1, "Index", "", 0, 1);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_boolean(func, "exists", false, "", "");
    brna.def_function_return(func, parm);
    prop = brna.def_property(srna, "depth_clamp", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, 50.0);
    brna.def_property_ui_range(prop, 0.0, 5.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Max Displace", "Maximum level of depth intersection in object space (use 0.0 to disable)");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "displace_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("disp_factor"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, -50.0, 50.0);
    brna.def_property_ui_range(prop, -5.0, 5.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Displace Factor", "Strength of displace when applied to the mesh");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "image_fileformat", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, prop_dynamicpaint_image_fileformat);
    brna.def_property_ui_text(prop, "File Format", "");
    prop = brna.def_property(srna, "displace_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("disp_type"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, prop_dynamicpaint_displace_type);
    brna.def_property_ui_text(prop, "Data Type", "");
    prop = brna.def_property(srna, "use_incremental_displace", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_DISP_INCREMENTAL as i64);
    brna.def_property_ui_text(prop, "Incremental", "New displace is added cumulatively on top of existing");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaintSurface_reset"));
    prop = brna.def_property(srna, "wave_damping", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.01, 1.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Damping", "Wave damping factor");
    prop = brna.def_property(srna, "wave_speed", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.01, 5.0);
    brna.def_property_ui_range(prop, 0.2, 4.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Speed", "Wave propagation speed");
    prop = brna.def_property(srna, "wave_timescale", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.01, 3.0);
    brna.def_property_ui_range(prop, 0.01, 1.5, 1.0, 2);
    brna.def_property_ui_text(prop, "Timescale", "Wave time scaling factor");
    prop = brna.def_property(srna, "wave_spring", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.01, 1.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Spring", "Spring force that pulls water level back to zero");
    prop = brna.def_property(srna, "wave_smoothness", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_range(prop, 0.1, 5.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Smoothness", "Limit maximum steepness of wave slope between simulation points (use higher values for smoother waves at expense of reduced detail)");
    prop = brna.def_property(srna, "use_wave_open_border", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_WAVE_OPEN_BORDERS as i64);
    brna.def_property_ui_text(prop, "Open Borders", "Pass waves through mesh edges");
    prop = brna.def_property(srna, "point_cache", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("pointcache"));
    brna.def_property_struct_type(prop, "PointCache");
    brna.def_property_ui_text(prop, "Point Cache", "");
    prop = brna.def_property(srna, "is_cache_user", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_DynamicPaint_is_cache_user_get"), None);
    brna.def_property_ui_text(prop, "Use Cache", "");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE | PROP_EDITABLE);
}

fn rna_def_dynamic_paint_canvas_settings(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("DynamicPaintCanvasSettings", None);
    brna.def_struct_ui_text(srna, "Canvas Settings", "Dynamic Paint canvas settings");
    brna.def_struct_sdna(srna, "DynamicPaintCanvasSettings");
    brna.def_struct_path_func(srna, Some("rna_DynamicPaintCanvasSettings_path"));
    prop = brna.def_property(srna, "canvas_surfaces", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_DynamicPaint_surfaces_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.def_property_struct_type(prop, "DynamicPaintSurface");
    brna.def_property_ui_text(prop, "Paint Surface List", "Paint surface list");
    rna_def_canvas_surfaces(brna, prop);
}

fn rna_def_dynamic_paint_brush_settings(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_dynamicpaint_collisiontype: &[EnumPropertyItem] = &[
        item(MOD_DPAINT_COL_PSYS, "PARTICLE_SYSTEM", ICON_PARTICLES, "Particle System", ""),
        item(MOD_DPAINT_COL_POINT, "POINT", ICON_EMPTY_AXIS, "Object Center", ""),
        item(MOD_DPAINT_COL_DIST, "DISTANCE", ICON_DRIVER_DISTANCE, "Proximity", ""),
        item(MOD_DPAINT_COL_VOLDIST, "VOLUME_DISTANCE", ICON_META_CUBE, "Mesh Volume + Proximity", ""),
        item(MOD_DPAINT_COL_VOLUME, "VOLUME", ICON_MESH_CUBE, "Mesh Volume", ""),
    ];
    static prop_dynamicpaint_prox_falloff: &[EnumPropertyItem] = &[
        item(MOD_DPAINT_PRFALL_SMOOTH, "SMOOTH", ICON_SPHERECURVE, "Smooth", ""),
        item(MOD_DPAINT_PRFALL_CONSTANT, "CONSTANT", ICON_NOCURVE, "Constant", ""),
        item(MOD_DPAINT_PRFALL_RAMP, "RAMP", ICON_COLOR, "Color Ramp", ""),
    ];
    static prop_dynamicpaint_brush_wave_type: &[EnumPropertyItem] = &[
        item(MOD_DPAINT_WAVEB_CHANGE, "CHANGE", 0, "Depth Change", ""),
        item(MOD_DPAINT_WAVEB_DEPTH, "DEPTH", 0, "Obstacle", ""),
        item(MOD_DPAINT_WAVEB_FORCE, "FORCE", 0, "Force", ""),
        item(MOD_DPAINT_WAVEB_REFLECT, "REFLECT", 0, "Reflect Only", ""),
    ];
    static prop_dynamicpaint_brush_ray_dir: &[EnumPropertyItem] = &[
        item(MOD_DPAINT_RAY_CANVAS, "CANVAS", 0, "Canvas Normal", ""),
        item(MOD_DPAINT_RAY_BRUSH_AVG, "BRUSH", 0, "Brush Normal", ""),
        item(MOD_DPAINT_RAY_ZPLUS, "Z_AXIS", 0, "Z-Axis", ""),
    ];
    srna = brna.def_struct("DynamicPaintBrushSettings", None);
    brna.def_struct_ui_text(srna, "Brush Settings", "Brush settings");
    brna.def_struct_sdna(srna, "DynamicPaintBrushSettings");
    brna.def_struct_path_func(srna, Some("rna_DynamicPaintBrushSettings_path"));
    prop = brna.def_property(srna, "paint_color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("r"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Paint Color", "Color of the paint");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "paint_alpha", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("alpha"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 5.0, 2);
    brna.def_property_ui_text(prop, "Paint Alpha", "Paint alpha");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "use_absolute_alpha", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_ABS_ALPHA as i64);
    brna.def_property_ui_text(prop, "Absolute Alpha", "Only increase alpha value if paint alpha is higher than existing");
    prop = brna.def_property(srna, "paint_wetness", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("wetness"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 5.0, 2);
    brna.def_property_ui_text(prop, "Paint Wetness", "Paint wetness, visible in wetmap (some effects only affect wet paint)");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "use_paint_erase", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_ERASE as i64);
    brna.def_property_ui_text(prop, "Erase Paint", "Erase / remove paint instead of adding it");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "wave_type", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, prop_dynamicpaint_brush_wave_type);
    brna.def_property_ui_text(prop, "Wave Type", "");
    brna.def_property_translation_context(prop, Some("Simulation"));
    prop = brna.def_property(srna, "wave_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, -2.0, 2.0);
    brna.def_property_ui_range(prop, -1.0, 1.0, 5.0, 2);
    brna.def_property_ui_text(prop, "Factor", "Multiplier for wave influence of this brush");
    prop = brna.def_property(srna, "wave_clamp", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 50.0);
    brna.def_property_ui_range(prop, 0.0, 5.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Clamp Waves", "Maximum level of surface intersection used to influence waves (use 0.0 to disable)");
    prop = brna.def_property(srna, "use_smudge", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_DO_SMUDGE as i64);
    brna.def_property_ui_text(prop, "Do Smudge", "Make this brush to smudge existing paint as it moves");
    prop = brna.def_property(srna, "smudge_strength", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 5.0, 2);
    brna.def_property_ui_text(prop, "Smudge Strength", "Smudge effect strength");
    prop = brna.def_property(srna, "velocity_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("max_velocity"));
    brna.def_property_range(prop, 0.0001, 10.0);
    brna.def_property_ui_range(prop, 0.1, 2.0, 5.0, 2);
    brna.def_property_ui_text(prop, "Max Velocity", "Velocity considered as maximum influence (Blender units per frame)");
    prop = brna.def_property(srna, "use_velocity_alpha", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_VELOCITY_ALPHA as i64);
    brna.def_property_ui_text(prop, "Multiply Alpha", "Multiply brush influence by velocity color ramp alpha");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "use_velocity_depth", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_VELOCITY_DEPTH as i64);
    brna.def_property_ui_text(prop, "Multiply Depth", "Multiply brush intersection depth (displace, waves) by velocity ramp alpha");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "use_velocity_color", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_VELOCITY_COLOR as i64);
    brna.def_property_ui_text(prop, "Replace Color", "Replace brush color by velocity color ramp");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "paint_source", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_sdna(prop, None, Some("collision"));
    brna.def_property_enum_items(prop, prop_dynamicpaint_collisiontype);
    brna.def_property_ui_text(prop, "Paint Source", "");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "paint_distance", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("paint_distance"));
    brna.def_property_range(prop, 0.0, 500.0);
    brna.def_property_ui_range(prop, 0.0, 500.0, 10.0, 3);
    brna.def_property_ui_text(prop, "Proximity Distance", "Maximum distance from brush to mesh surface to affect paint");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "use_proximity_ramp_alpha", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_RAMP_ALPHA as i64);
    brna.def_property_ui_text(prop, "Only Use Alpha", "Only read color ramp alpha");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "proximity_falloff", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_sdna(prop, None, Some("proximity_falloff"));
    brna.def_property_enum_items(prop, prop_dynamicpaint_prox_falloff);
    brna.def_property_ui_text(prop, "Falloff", "Proximity falloff type");
    brna.def_property_translation_context(prop, Some("Brush"));
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "use_proximity_project", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_PROX_PROJECT as i64);
    brna.def_property_ui_text(prop, "Project", "Brush is projected to canvas from defined direction within brush proximity");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "ray_direction", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("ray_dir"));
    brna.def_property_enum_items(prop, prop_dynamicpaint_brush_ray_dir);
    brna.def_property_ui_text(prop, "Ray Direction", "Ray direction to use for projection (if brush object is located in that direction it's painted)");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "invert_proximity", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_INVERSE_PROX as i64);
    brna.def_property_ui_text(prop, "Inner Proximity", "Proximity falloff is applied inside the volume");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "use_negative_volume", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_NEGATE_VOLUME as i64);
    brna.def_property_ui_text(prop, "Negate Volume", "Negate influence inside the volume");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "particle_system", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("psys"));
    brna.def_property_struct_type(prop, "ParticleSystem");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Particle Systems", "The particle system to paint with");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_reset_dependency"));
    prop = brna.def_property(srna, "use_particle_radius", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DPAINT_PART_RAD as i64);
    brna.def_property_ui_text(prop, "Use Particle Radius", "Use radius from particle settings");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "solid_radius", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("particle_radius"));
    brna.def_property_range(prop, 0.01, 10.0);
    brna.def_property_ui_range(prop, 0.01, 2.0, 5.0, 3);
    brna.def_property_ui_text(prop, "Solid Radius", "Radius that will be painted solid");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "smooth_radius", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("particle_smooth"));
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 5.0, -1);
    brna.def_property_ui_text(prop, "Smooth Radius", "Smooth falloff added after solid radius");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "paint_ramp", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("paint_ramp"));
    brna.def_property_struct_type(prop, "ColorRamp");
    brna.def_property_ui_text(prop, "Paint Color Ramp", "Color ramp used to define proximity falloff");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
    prop = brna.def_property(srna, "velocity_ramp", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("vel_ramp"));
    brna.def_property_struct_type(prop, "ColorRamp");
    brna.def_property_ui_text(prop, "Velocity Color Ramp", "Color ramp used to define brush velocity effect");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_DynamicPaint_redoModifier"));
}

pub fn def_dynamic_paint(brna: &mut BlenderRna) {
    rna_def_dynamic_paint_canvas_settings(brna);
    rna_def_dynamic_paint_brush_settings(brna);
    rna_def_canvas_surface(brna);
}
