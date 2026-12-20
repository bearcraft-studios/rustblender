// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_sculpt_paint.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_particle_edit_hair_brush_items: &[EnumPropertyItem] = &[
    item(PE_BRUSH_COMB, "COMB", 0, "Comb", "Comb hairs"),
    item(PE_BRUSH_SMOOTH, "SMOOTH", 0, "Smooth", "Smooth hairs"),
    item(PE_BRUSH_ADD, "ADD", 0, "Add", "Add hairs"),
    item(PE_BRUSH_LENGTH, "LENGTH", 0, "Length", "Make hairs longer or shorter"),
    item(PE_BRUSH_PUFF, "PUFF", 0, "Puff", "Make hairs stand up"),
    item(PE_BRUSH_CUT, "CUT", 0, "Cut", "Cut hairs"),
    item(PE_BRUSH_WEIGHT, "WEIGHT", 0, "Weight", "Weight hair particles"),
];

pub(crate) static rna_enum_gpencil_lock_axis_items: &[EnumPropertyItem] = &[
    item(GP_LOCKAXIS_VIEW, "VIEW", ICON_RESTRICT_VIEW_ON, "View", "Align strokes to current view plane"),
    item(GP_LOCKAXIS_Y, "AXIS_Y", ICON_AXIS_FRONT, "Front (X-Z)", "Project strokes to plane locked to Y"),
    item(GP_LOCKAXIS_X, "AXIS_X", ICON_AXIS_SIDE, "Side (Y-Z)", "Project strokes to plane locked to X"),
    item(GP_LOCKAXIS_Z, "AXIS_Z", ICON_AXIS_TOP, "Top (X-Y)", "Project strokes to plane locked to Z"),
    item(GP_LOCKAXIS_CURSOR, "CURSOR", ICON_PIVOT_CURSOR, "Cursor", "Align strokes to current 3D cursor orientation"),
];

pub(crate) static rna_enum_gpencil_paint_mode: &[EnumPropertyItem] = &[
    item(GPPAINT_FLAG_USE_MATERIAL, "MATERIAL", 0, "Material", "Paint using the active material base color"),
    item(GPPAINT_FLAG_USE_VERTEXCOLOR, "VERTEXCOLOR", 0, "Color Attribute", "Paint the material with a color attribute"),
];

pub(crate) static rna_enum_canvas_source_items: &[EnumPropertyItem] = &[
    item(PAINT_CANVAS_SOURCE_COLOR_ATTRIBUTE, "COLOR_ATTRIBUTE", 0, "Color Attribute", ""),
    item(PAINT_CANVAS_SOURCE_MATERIAL, "MATERIAL", 0, "Material", ""),
    item(PAINT_CANVAS_SOURCE_IMAGE, "IMAGE", 0, "Image", ""),
];

pub static rna_enum_symmetrize_direction_items: &[EnumPropertyItem] = &[
    item(BMO_SYMMETRIZE_NEGATIVE_X, "NEGATIVE_X", 0, "-X to +X", ""),
    item(BMO_SYMMETRIZE_POSITIVE_X, "POSITIVE_X", 0, "+X to -X", ""),
    item(BMO_SYMMETRIZE_NEGATIVE_Y, "NEGATIVE_Y", 0, "-Y to +Y", ""),
    item(BMO_SYMMETRIZE_POSITIVE_Y, "POSITIVE_Y", 0, "+Y to -Y", ""),
    item(BMO_SYMMETRIZE_NEGATIVE_Z, "NEGATIVE_Z", 0, "-Z to +Z", ""),
    item(BMO_SYMMETRIZE_POSITIVE_Z, "POSITIVE_Z", 0, "+Z to -Z", ""),
];

fn rna_def_paint_curve(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("PaintCurve", Some("ID"));
    brna.def_struct_ui_text(srna, "Paint Curve", "");
    brna.def_struct_ui_icon(srna, ICON_CURVE_BEZCURVE);
}

fn rna_def_paint_curve_visibility_flag(brna: &mut BlenderRna, srna: StructId, prop_name: &'static str, ui_name: &'static str, flag: i64) {
    let mut prop: PropId;
    prop = brna.def_property(srna, prop_name, PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("curve_visibility_flags"), flag);
    brna.def_property_ui_text(prop, ui_name, "");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
}

fn rna_def_paint(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Paint", None);
    brna.def_struct_ui_text(srna, "Paint", "");
    prop = brna.def_property(srna, "brush", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "Brush");
    brna.def_property_pointer_funcs(prop, Some("rna_Paint_brush_get"), None, None, Some("rna_Paint_brush_poll"));
    brna.def_property_ui_text(prop, "Brush", "Active brush");
    brna.def_property_update(prop, NC_BRUSH | NA_SELECTED, None);
    prop = brna.def_property(srna, "brush_asset_reference", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Brush Asset Reference", "A weak reference to the matching brush asset, used e.g. to restore the last used brush on file load");
    prop = brna.def_property(srna, "palette", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_pointer_funcs(prop, None, None, None, None);
    brna.def_property_ui_text(prop, "Palette", "Active Palette");
    prop = brna.def_property(srna, "show_brush", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), PAINT_SHOW_BRUSH as i64);
    brna.def_property_ui_text(prop, "Show Brush", "");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "show_brush_on_surface", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), PAINT_SHOW_BRUSH_ON_SURFACE as i64);
    brna.def_property_ui_text(prop, "Show Brush On Surface", "");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "show_low_resolution", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), PAINT_FAST_NAVIGATE as i64);
    brna.def_property_ui_text(prop, "Fast Navigate", "For multires, show low resolution while navigating the view");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_sculpt_delay_updates", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), PAINT_SCULPT_DELAY_UPDATES as i64);
    brna.def_property_ui_text(prop, "Delay Viewport Updates", "Update the geometry when it enters the view, providing faster view navigation");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "show_bvh_nodes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("debug_flags"), PAINT_DEBUG_SHOW_BVH_NODES as i64);
    brna.def_property_ui_text(prop, "Show BVH Nodes", "Show the underlying BVH nodes as differently colored faces");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Paint_update"));
    prop = brna.def_property(srna, "use_symmetry_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("symmetry_flags"), PAINT_SYMM_X as i64);
    brna.def_property_ui_text(prop, "Symmetry X", "Mirror brush across the X axis");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_symmetry_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("symmetry_flags"), PAINT_SYMM_Y as i64);
    brna.def_property_ui_text(prop, "Symmetry Y", "Mirror brush across the Y axis");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_symmetry_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("symmetry_flags"), PAINT_SYMM_Z as i64);
    brna.def_property_ui_text(prop, "Symmetry Z", "Mirror brush across the Z axis");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_symmetry_feather", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("symmetry_flags"), PAINT_SYMMETRY_FEATHER as i64);
    brna.def_property_ui_text(prop, "Symmetry Feathering", "Reduce the strength of the brush where it overlaps symmetrical daubs");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "cavity_curve", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Curve", "Editable cavity curve");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_cavity", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), PAINT_USE_CAVITY_MASK as i64);
    brna.def_property_ui_text(prop, "Cavity Mask", "Mask painting according to mesh geometry cavity");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "tile_offset", PROP_FLOAT, PROP_XYZ_LENGTH);
    brna.def_property_float_sdna(prop, None, Some("tile_offset"));
    brna.def_property_array(prop, 3);
    brna.def_property_range(prop, 0.01, FLT_MAX);
    brna.def_property_ui_range(prop, 0.01, 100.0, 100.0, 2);
    brna.def_property_ui_text(prop, "Tiling offset for the X Axis", "Stride at which tiled strokes are copied");
    prop = brna.def_property(srna, "tile_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("symmetry_flags"), PAINT_TILE_X as i64);
    brna.def_property_ui_text(prop, "Tile X", "Tile along X axis");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "tile_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("symmetry_flags"), PAINT_TILE_Y as i64);
    brna.def_property_ui_text(prop, "Tile Y", "Tile along Y axis");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "tile_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("symmetry_flags"), PAINT_TILE_Z as i64);
    brna.def_property_ui_text(prop, "Tile Z", "Tile along Z axis");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    rna_def_paint_curve_visibility_flag(brna, srna, "show_strength_curve", "Show Strength Curve", PAINT_CURVE_SHOW_STRENGTH as i64);
    rna_def_paint_curve_visibility_flag(brna, srna, "show_size_curve", "Show Size Curve", PAINT_CURVE_SHOW_SIZE as i64);
    rna_def_paint_curve_visibility_flag(brna, srna, "show_jitter_curve", "Show Jitter Curve", PAINT_CURVE_SHOW_JITTER as i64);
    rna_def_paint_curve_visibility_flag(brna, srna, "show_hardness_curve", "Show Hardness Curve", PAINT_CURVE_SHOW_HARDNESS as i64);
    rna_def_paint_curve_visibility_flag(brna, srna, "show_auto_smooth_curve", "Show Auto-Smooth Curve", PAINT_CURVE_SHOW_AUTO_SMOOTH as i64);
    rna_def_paint_curve_visibility_flag(brna, srna, "show_spacing_curve", "Show Spacing Curve", PAINT_CURVE_SHOW_SPACING as i64);
    prop = brna.def_property(srna, "unified_paint_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "UnifiedPaintSettings");
    brna.def_property_ui_text(prop, "Unified Paint Settings", "");
    prop = brna.def_property(srna, "mesh_automasking_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "MeshAutomaskingSettings");
    brna.def_property_ui_text(prop, "Mesh Automasking Settings", "");
}

fn rna_def_unified_paint_settings(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static brush_size_unit_items: &[EnumPropertyItem] = &[
        item(0, "VIEW", 0, "View", "Measure brush size relative to the view"),
        item(UNIFIED_PAINT_BRUSH_LOCK_SIZE, "SCENE", 0, "Scene", "Measure brush size relative to the scene"),
    ];
    srna = brna.def_struct("UnifiedPaintSettings", None);
    brna.def_struct_path_func(srna, Some("rna_UnifiedPaintSettings_path"));
    brna.def_struct_ui_text(srna, "Unified Paint Settings", "Overrides for some of the active brush's settings");
    brna.def_struct_clear_flag(srna, STRUCT_UNDO);
    prop = brna.def_property(srna, "use_unified_size", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), UNIFIED_PAINT_SIZE_DEPRECATED as i64);
    brna.def_property_ui_text(prop, "Use Unified Size", "Instead of per-brush size, the size is shared across brushes");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    brna.def_property_deprecated(prop, "Replaced by per-brush unified settings", 503, 600);
    prop = brna.def_property(srna, "use_unified_strength", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), UNIFIED_PAINT_ALPHA_DEPRECATED as i64);
    brna.def_property_ui_text(prop, "Use Unified Strength", "Instead of per-brush strength, the strength is shared across brushes");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    brna.def_property_deprecated(prop, "Replaced by per-brush unified settings", 503, 600);
    prop = brna.def_property(srna, "use_unified_weight", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), UNIFIED_PAINT_WEIGHT_DEPRECATED as i64);
    brna.def_property_ui_text(prop, "Use Unified Weight", "Instead of per-brush weight, the weight is shared across brushes");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    brna.def_property_deprecated(prop, "Replaced by per-brush unified settings", 503, 600);
    prop = brna.def_property(srna, "use_unified_color", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), UNIFIED_PAINT_COLOR_DEPRECATED as i64);
    brna.def_property_ui_text(prop, "Use Unified Color", "Instead of per-brush color, the color is shared across brushes");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    brna.def_property_deprecated(prop, "Replaced by per-brush unified settings", 503, 600);
    prop = brna.def_property(srna, "use_unified_input_samples", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), UNIFIED_PAINT_INPUT_SAMPLES_DEPRECATED as i64);
    brna.def_property_ui_text(prop, "Use Unified Input Samples", "Instead of per-brush input samples, the value is shared across brushes");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    brna.def_property_deprecated(prop, "Replaced by per-brush unified settings", 503, 600);
    prop = brna.def_property(srna, "size", PROP_INT, PROP_PIXEL_DIAMETER);
    brna.def_property_int_funcs(prop, None, Some("rna_UnifiedPaintSettings_size_set"), None);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_range(prop, 1.0, 10000.0);
    brna.def_property_ui_range(prop, 1.0, MAX_BRUSH_PIXEL_DIAMETER as f64, 1.0, -1);
    brna.def_property_ui_text(prop, "Size", "Diameter of the brush");
    brna.def_property_update(prop, 0, Some("rna_UnifiedPaintSettings_size_update"));
    prop = brna.def_property(srna, "unprojected_size", PROP_FLOAT, PROP_DISTANCE_DIAMETER);
    brna.def_property_float_funcs(prop, None, Some("rna_UnifiedPaintSettings_unprojected_size_set"), None);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_range(prop, 0.001, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, 1.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Unprojected Size", "Diameter of brush in Blender units");
    brna.def_property_update(prop, 0, Some("rna_UnifiedPaintSettings_size_update"));
    prop = brna.def_property(srna, "strength", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("alpha"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Strength", "How powerful the effect of the brush is when applied");
    brna.def_property_update(prop, 0, Some("rna_UnifiedPaintSettings_update"));
    prop = brna.def_property(srna, "weight", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("weight"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Weight", "Weight to assign in vertex groups");
    brna.def_property_update(prop, 0, Some("rna_UnifiedPaintSettings_update"));
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_sdna(prop, None, Some("color"));
    brna.def_property_ui_text(prop, "Color", "");
    brna.def_property_update(prop, 0, Some("rna_UnifiedPaintSettings_color_update"));
    prop = brna.def_property(srna, "secondary_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_sdna(prop, None, Some("secondary_color"));
    brna.def_property_ui_text(prop, "Secondary Color", "");
    brna.def_property_update(prop, 0, Some("rna_UnifiedPaintSettings_color_update"));
    prop = brna.def_property(srna, "use_color_jitter", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), UNIFIED_PAINT_COLOR_JITTER as i64);
    brna.def_property_ui_text(prop, "Use Color Jitter", "Jitter brush color");
    brna.def_property_update(prop, 0, Some("rna_UnifiedPaintSettings_update"));
    prop = brna.def_property(srna, "hue_jitter", PROP_FLOAT, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_float_sdna(prop, None, Some("hsv_jitter[0]"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.05, 2);
    brna.def_property_ui_text(prop, "Hue Jitter", "Color jitter effect on hue");
    brna.def_property_update(prop, 0, Some("rna_UnifiedPaintSettings_update"));
    prop = brna.def_property(srna, "saturation_jitter", PROP_FLOAT, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_float_sdna(prop, None, Some("hsv_jitter[1]"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.05, 2);
    brna.def_property_ui_text(prop, "Saturation Jitter", "Color jitter effect on saturation");
    brna.def_property_update(prop, 0, Some("rna_UnifiedPaintSettings_update"));
    prop = brna.def_property(srna, "value_jitter", PROP_FLOAT, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_float_sdna(prop, None, Some("hsv_jitter[2]"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.05, 2);
    brna.def_property_ui_text(prop, "Value Jitter", "Color jitter effect on value");
    brna.def_property_update(prop, 0, Some("rna_UnifiedPaintSettings_update"));
    prop = brna.def_property(srna, "use_stroke_random_hue", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_boolean_sdna(prop, None, Some("color_jitter_flag"), BRUSH_COLOR_JITTER_USE_HUE_AT_STROKE as i64);
    brna.def_property_ui_icon(prop, ICON_GP_SELECT_STROKES, 0);
    brna.def_property_ui_text(prop, "Stroke Random", "Use randomness at stroke level");
    brna.def_property_update(prop, 0, Some("rna_UnifiedPaintSettings_update"));
    prop = brna.def_property(srna, "use_stroke_random_sat", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_boolean_sdna(prop, None, Some("color_jitter_flag"), BRUSH_COLOR_JITTER_USE_SAT_AT_STROKE as i64);
    brna.def_property_ui_icon(prop, ICON_GP_SELECT_STROKES, 0);
    brna.def_property_ui_text(prop, "Stroke Random", "Use randomness at stroke level");
    brna.def_property_update(prop, 0, Some("rna_UnifiedPaintSettings_update"));
    prop = brna.def_property(srna, "use_stroke_random_val", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_boolean_sdna(prop, None, Some("color_jitter_flag"), BRUSH_COLOR_JITTER_USE_VAL_AT_STROKE as i64);
    brna.def_property_ui_icon(prop, ICON_GP_SELECT_STROKES, 0);
    brna.def_property_ui_text(prop, "Stroke Random", "Use randomness at stroke level");
    brna.def_property_update(prop, 0, Some("rna_UnifiedPaintSettings_update"));
    prop = brna.def_property(srna, "use_random_press_hue", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_boolean_sdna(prop, None, Some("color_jitter_flag"), BRUSH_COLOR_JITTER_USE_HUE_RAND_PRESS as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Use Pressure", "Use pressure to modulate randomness");
    brna.def_property_update(prop, 0, Some("rna_UnifiedPaintSettings_update"));
    prop = brna.def_property(srna, "use_random_press_sat", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_boolean_sdna(prop, None, Some("color_jitter_flag"), BRUSH_COLOR_JITTER_USE_SAT_RAND_PRESS as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Use Pressure", "Use pressure to modulate randomness");
    brna.def_property_update(prop, 0, Some("rna_UnifiedPaintSettings_update"));
    prop = brna.def_property(srna, "use_random_press_val", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_boolean_sdna(prop, None, Some("color_jitter_flag"), BRUSH_COLOR_JITTER_USE_VAL_RAND_PRESS as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Use Pressure", "Use pressure to modulate randomness");
    brna.def_property_update(prop, 0, Some("rna_UnifiedPaintSettings_update"));
    prop = brna.def_property(srna, "input_samples", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("input_samples"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_range(prop, 1.0, PAINT_MAX_INPUT_SAMPLES as f64);
    brna.def_property_ui_range(prop, 1.0, PAINT_MAX_INPUT_SAMPLES as f64, 1.0, -1);
    brna.def_property_ui_text(prop, "Input Samples", "Number of input samples to average together to smooth the brush stroke");
    brna.def_property_update(prop, 0, Some("rna_UnifiedPaintSettings_update"));
    prop = brna.def_property(srna, "use_locked_size", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, brush_size_unit_items);
    brna.def_property_ui_text(prop, "Size Unit", "Measure brush size relative to the view or the scene");
    brna.def_property_update(prop, 0, Some("rna_UnifiedPaintSettings_update"));
}

fn rna_def_mesh_automasking_settings(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MeshAutomaskingSettings", None);
    brna.def_struct_path_func(srna, Some("rna_MeshAutomaskingSettings_path"));
    brna.def_struct_ui_text(srna, "Automasking Settings", "Automasking settings for mesh painting & sculpting.");
    brna.def_struct_clear_flag(srna, STRUCT_UNDO);
    rna_def_mesh_automasking_flags(brna, srna);
    prop = brna.def_property(srna, "boundary_edges_propagation_steps", PROP_INT, PROP_UNSIGNED);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_int_sdna(prop, None, Some("boundary_edges_propagation_steps"));
    brna.def_property_range(prop, 1.0, AUTOMASKING_BOUNDARY_EDGES_MAX_PROPAGATION_STEPS as f64);
    brna.def_property_ui_range(prop, 1.0, AUTOMASKING_BOUNDARY_EDGES_MAX_PROPAGATION_STEPS as f64, 1.0, -1);
    brna.def_property_ui_text(prop, "Propagation Steps", "Distance where boundary edge automasking is going to protect vertices from the fully masked edge");
    brna.def_property_update(prop, 0, Some("rna_MeshAutomaskingSettings_update"));
    prop = brna.def_property(srna, "cavity_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_float_sdna(prop, None, Some("cavity_factor"));
    brna.def_property_ui_text(prop, "Cavity Factor", "The contrast of the cavity mask");
    brna.def_property_range(prop, 0.0, 5.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_update(prop, 0, Some("rna_MeshAutomaskingSettings_update"));
    prop = brna.def_property(srna, "cavity_blur_steps", PROP_INT, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_int_sdna(prop, None, Some("cavity_blur_steps"));
    brna.def_property_ui_text(prop, "Blur Steps", "The number of times the cavity mask is blurred");
    brna.def_property_range(prop, 0.0, 25.0);
    brna.def_property_ui_range(prop, 0.0, 10.0, 1.0, 1);
    brna.def_property_update(prop, 0, Some("rna_MeshAutomaskingSettings_update"));
    prop = brna.def_property(srna, "cavity_curve", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_pointer_sdna(prop, None, Some("cavity_curve"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Cavity Curve", "Curve used for the sensitivity");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_MeshAutomaskingSettings_update"));
    prop = brna.def_property(srna, "cavity_curve_op", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_pointer_sdna(prop, None, Some("cavity_curve_op"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Cavity Curve", "Curve used for the sensitivity");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_MeshAutomaskingSettings_update"));
    prop = brna.def_property(srna, "start_normal_limit", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_float_sdna(prop, None, Some("start_normal_limit"));
    brna.def_property_range(prop, 0.0001, M_PI);
    brna.def_property_ui_text(prop, "Area Normal Limit", "The range of angles that will be affected");
    brna.def_property_update(prop, 0, Some("rna_MeshAutomaskingSettings_update"));
    prop = brna.def_property(srna, "start_normal_falloff", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_float_sdna(prop, None, Some("start_normal_falloff"));
    brna.def_property_range(prop, 0.0001, 1.0);
    brna.def_property_ui_text(prop, "Area Normal Falloff", "Extend the angular range with a falloff gradient");
    brna.def_property_update(prop, 0, Some("rna_MeshAutomaskingSettings_update"));
    prop = brna.def_property(srna, "view_normal_limit", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_float_sdna(prop, None, Some("view_normal_limit"));
    brna.def_property_range(prop, 0.0001, M_PI);
    brna.def_property_ui_text(prop, "View Normal Limit", "The range of angles that will be affected");
    brna.def_property_update(prop, 0, Some("rna_MeshAutomaskingSettings_update"));
    prop = brna.def_property(srna, "view_normal_falloff", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_float_sdna(prop, None, Some("view_normal_falloff"));
    brna.def_property_range(prop, 0.0001, 1.0);
    brna.def_property_ui_text(prop, "View Normal Falloff", "Extend the angular range with a falloff gradient");
    brna.def_property_update(prop, 0, Some("rna_MeshAutomaskingSettings_update"));
}

fn rna_def_sculpt(brna: &mut BlenderRna) {
    static detail_refine_items: &[EnumPropertyItem] = &[
        item(SCULPT_DYNTOPO_SUBDIVIDE, "SUBDIVIDE", 0, "Subdivide Edges", "Subdivide long edges to add mesh detail where needed"),
        item(SCULPT_DYNTOPO_COLLAPSE, "COLLAPSE", 0, "Collapse Edges", "Collapse short edges to remove mesh detail where possible"),
        item(SCULPT_DYNTOPO_SUBDIVIDE | SCULPT_DYNTOPO_COLLAPSE, "SUBDIVIDE_COLLAPSE", 0, "Subdivide Collapse", "Both subdivide long edges and collapse short edges to refine mesh detail"),
    ];
    static detail_type_items: &[EnumPropertyItem] = &[
        item(0, "RELATIVE", 0, "Relative Detail", "Mesh detail is relative to the brush size and detail size"),
        item(SCULPT_DYNTOPO_DETAIL_CONSTANT, "CONSTANT", 0, "Constant Detail", "Mesh detail is constant in world space according to detail size"),
        item(SCULPT_DYNTOPO_DETAIL_BRUSH, "BRUSH", 0, "Brush Detail", "Mesh detail is relative to brush size"),
        item(SCULPT_DYNTOPO_DETAIL_MANUAL, "MANUAL", 0, "Manual Detail", "Mesh detail does not change on each stroke, only when using Flood Fill"),
    ];
    static sculpt_transform_mode_items: &[EnumPropertyItem] = &[
        item(SCULPT_TRANSFORM_MODE_ALL_VERTICES, "ALL_VERTICES", 0, "All Vertices", "Applies the transformation to all vertices in the mesh"),
        item(SCULPT_TRANSFORM_MODE_RADIUS_ELASTIC, "RADIUS_ELASTIC", 0, "Elastic", "Applies the transformation simulating elasticity using the radius of the cursor"),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Sculpt", Some("Paint"));
    brna.def_struct_path_func(srna, Some("rna_Sculpt_path"));
    brna.def_struct_ui_text(srna, "Sculpt", "");
    brna.def_struct_clear_flag(srna, STRUCT_UNDO);
    prop = brna.def_property(srna, "lock_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), SCULPT_LOCK_X as i64);
    brna.def_property_ui_text(prop, "Lock X", "Disallow changes to the X axis of vertices");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "lock_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), SCULPT_LOCK_Y as i64);
    brna.def_property_ui_text(prop, "Lock Y", "Disallow changes to the Y axis of vertices");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "lock_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), SCULPT_LOCK_Z as i64);
    brna.def_property_ui_text(prop, "Lock Z", "Disallow changes to the Z axis of vertices");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_deform_only", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), SCULPT_ONLY_DEFORM as i64);
    brna.def_property_ui_text(prop, "Use Deform Only", "Use only deformation modifiers (temporary disable all constructive modifiers except multi-resolution)");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Sculpt_update"));
    prop = brna.def_property(srna, "detail_size", PROP_FLOAT, PROP_PIXEL);
    brna.def_property_range(prop, 0.5, 40.0);
    brna.def_property_ui_range(prop, 0.5, 40.0, 0.1, 2);
    brna.def_property_ui_scale_type(prop, PROP_SCALE_CUBIC);
    brna.def_property_ui_text(prop, "Detail Size", "Maximum edge length for dynamic topology sculpting (in pixels)");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "detail_percent", PROP_FLOAT, PROP_PERCENTAGE);
    brna.def_property_range(prop, 0.5, 100.0);
    brna.def_property_ui_range(prop, 0.5, 100.0, 10.0, 2);
    brna.def_property_ui_text(prop, "Detail Percentage", "Maximum edge length for dynamic topology sculpting (in brush percentage)");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "constant_detail_resolution", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("constant_detail"));
    brna.def_property_range(prop, 0.0001, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, 1000.0, 10.0, 2);
    brna.def_property_ui_text(prop, "Resolution", "Maximum edge length for dynamic topology sculpting (as divisor of Blender unit - higher value means smaller edge length)");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "symmetrize_direction", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_symmetrize_direction_items);
    brna.def_property_ui_text(prop, "Direction", "Source and destination for symmetrize operator");
    prop = brna.def_property(srna, "detail_refine_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flags"));
    brna.def_property_enum_items(prop, detail_refine_items);
    brna.def_property_ui_text(prop, "Detail Refine Method", "In dynamic-topology mode, how to add or remove mesh detail");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "detail_type_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flags"));
    brna.def_property_enum_items(prop, detail_type_items);
    brna.def_property_ui_text(prop, "Detail Type Method", "In dynamic-topology mode, how mesh detail size is calculated");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "gravity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("gravity_factor"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Gravity", "Amount of gravity after each dab");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "transform_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, sculpt_transform_mode_items);
    brna.def_property_ui_text(prop, "Transform Mode", "How the transformation is going to be applied to the target");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "gravity_object", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Orientation", "Object whose Z axis defines orientation of gravity");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
}

fn rna_def_uv_sculpt(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("UvSculpt", None);
    brna.def_struct_path_func(srna, Some("rna_UvSculpt_path"));
    brna.def_struct_ui_text(srna, "UV Sculpting", "");
    brna.def_struct_clear_flag(srna, STRUCT_UNDO);
    prop = brna.def_property(srna, "size", PROP_INT, PROP_PIXEL_DIAMETER);
    brna.def_property_ui_range(prop, 1.0, MAX_BRUSH_PIXEL_DIAMETER as f64, 1.0, 1);
    brna.def_property_range(prop, 1.0, 10000.0);
    brna.def_property_ui_text(prop, "Size", "");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "strength", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Strength", "");
    brna.def_property_translation_context(prop, Some("Amount"));
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "curve_distance_falloff", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_pointer_funcs(prop, None, None, None, None);
    brna.def_property_ui_text(prop, "Falloff Curve", "");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "curve_distance_falloff_preset", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_brush_curve_preset_items);
    brna.def_property_ui_text(prop, "Falloff Curve Preset", "");
    brna.def_property_translation_context(prop, Some("Curve"));
    brna.def_property_enum_funcs(prop, None, Some("rna_UvSculpt_curve_preset_set"), None);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
}

fn rna_def_gp_paint(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GpPaint", Some("Paint"));
    brna.def_struct_path_func(srna, Some("rna_GpPaint_path"));
    brna.def_struct_ui_text(srna, "Grease Pencil Paint", "");
    brna.def_struct_clear_flag(srna, STRUCT_UNDO);
    prop = brna.def_property(srna, "color_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, rna_enum_gpencil_paint_mode);
    brna.def_property_ui_text(prop, "Mode", "Paint Mode");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
}

fn rna_def_gp_vertexpaint(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("GpVertexPaint", Some("Paint"));
    brna.def_struct_path_func(srna, Some("rna_GpVertexPaint_path"));
    brna.def_struct_ui_text(srna, "Grease Pencil Vertex Paint", "");
    brna.def_struct_clear_flag(srna, STRUCT_UNDO);
}

fn rna_def_gp_sculptpaint(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("GpSculptPaint", Some("Paint"));
    brna.def_struct_path_func(srna, Some("rna_GpSculptPaint_path"));
    brna.def_struct_ui_text(srna, "Grease Pencil Sculpt Paint", "");
    brna.def_struct_clear_flag(srna, STRUCT_UNDO);
}

fn rna_def_gp_weightpaint(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("GpWeightPaint", Some("Paint"));
    brna.def_struct_path_func(srna, Some("rna_GpWeightPaint_path"));
    brna.def_struct_ui_text(srna, "Grease Pencil Weight Paint", "");
    brna.def_struct_clear_flag(srna, STRUCT_UNDO);
}

fn rna_def_vertex_paint(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("VertexPaint", Some("Paint"));
    brna.def_struct_sdna(srna, "VPaint");
    brna.def_struct_path_func(srna, Some("rna_VertexPaint_path"));
    brna.def_struct_ui_text(srna, "Vertex Paint", "Properties of vertex and weight paint mode");
    brna.def_struct_clear_flag(srna, STRUCT_UNDO);
    prop = brna.def_property(srna, "use_group_restrict", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), -128);
    brna.def_property_ui_text(prop, "Restrict", "Restrict painting to vertices in the group");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
}

fn rna_def_paint_mode(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("PaintModeSettings", None);
    brna.def_struct_sdna(srna, "PaintModeSettings");
    brna.def_struct_path_func(srna, Some("rna_PaintModeSettings_path"));
    brna.def_struct_ui_text(srna, "Paint Mode", "Properties of paint mode");
    brna.def_struct_clear_flag(srna, STRUCT_UNDO);
    prop = brna.def_property(srna, "canvas_source", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_canvas_source_items);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_ui_text(prop, "Source", "Source to select canvas from");
    brna.def_property_update(prop, 0, Some("rna_PaintModeSettings_canvas_source_update"));
    prop = brna.def_property(srna, "canvas_image", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Image_no_renderresult_or_viewer_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_CONTEXT_UPDATE);
    brna.def_property_ui_text(prop, "Texture", "Image used as painting target");
}

fn rna_def_image_paint(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    static paint_type_items: &[EnumPropertyItem] = &[
        item(IMAGEPAINT_MODE_MATERIAL, "MATERIAL", 0, "Material", "Detect image slots from the material"),
        item(IMAGEPAINT_MODE_IMAGE, "IMAGE", 0, "Single Image", "Set image for texture painting directly"),
    ];
    static paint_interp_items: &[EnumPropertyItem] = &[
        item(IMAGEPAINT_INTERP_LINEAR, "LINEAR", 0, "Linear", "Linear interpolation"),
        item(IMAGEPAINT_INTERP_CLOSEST, "CLOSEST", 0, "Closest", "No interpolation (sample closest texel)"),
    ];
    srna = brna.def_struct("ImagePaint", Some("Paint"));
    brna.def_struct_sdna(srna, "ImagePaintSettings");
    brna.def_struct_path_func(srna, Some("rna_ImagePaintSettings_path"));
    brna.def_struct_ui_text(srna, "Image Paint", "Properties of image and texture painting mode");
    brna.def_struct_clear_flag(srna, STRUCT_UNDO);
    func = brna.def_function(srna, "detect_data", Some("rna_ImaPaint_detect_data"));
    brna.def_function_ui_description(func, "Check if required texpaint data exist");
    let ret = brna.def_boolean(func, "ok", true, "", "");
    brna.def_function_return(func, ret);
    prop = brna.def_property(srna, "use_occlude", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), IMAGEPAINT_PROJECT_XRAY as i64);
    brna.def_property_ui_text(prop, "Occlude", "Only paint onto the faces directly under the brush (slower)");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_backface_culling", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), IMAGEPAINT_PROJECT_BACKFACE as i64);
    brna.def_property_ui_text(prop, "Cull", "Ignore faces pointing away from the view (faster)");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_normal_falloff", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), IMAGEPAINT_PROJECT_FLAT as i64);
    brna.def_property_ui_text(prop, "Normal", "Paint most on faces pointing towards the view");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_stencil_layer", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), IMAGEPAINT_PROJECT_LAYER_STENCIL as i64);
    brna.def_property_ui_text(prop, "Stencil Layer", "Set the mask layer from the UV map buttons");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, Some("rna_ImaPaint_viewport_update"));
    prop = brna.def_property(srna, "invert_stencil", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), IMAGEPAINT_PROJECT_LAYER_STENCIL_INV as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert the stencil layer");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, Some("rna_ImaPaint_viewport_update"));
    prop = brna.def_property(srna, "stencil_image", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("stencil"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_CONTEXT_UPDATE);
    brna.def_property_ui_text(prop, "Stencil Image", "Image used as stencil");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, Some("rna_ImaPaint_stencil_update"));
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Image_no_renderresult_or_viewer_poll"));
    prop = brna.def_property(srna, "canvas", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_CONTEXT_UPDATE);
    brna.def_property_ui_text(prop, "Canvas", "Image used as canvas");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, Some("rna_ImaPaint_canvas_update"));
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Image_no_renderresult_or_viewer_poll"));
    prop = brna.def_property(srna, "clone_image", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("clone"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Clone Image", "Image used as clone source");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Image_no_renderresult_or_viewer_poll"));
    prop = brna.def_property(srna, "stencil_color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_sdna(prop, None, Some("stencil_col"));
    brna.def_property_ui_text(prop, "Stencil Color", "Stencil color in the viewport");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, Some("rna_ImaPaint_viewport_update"));
    prop = brna.def_property(srna, "dither", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 2.0);
    brna.def_property_ui_text(prop, "Dither", "Amount of dithering when painting on byte images");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_clone_layer", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), IMAGEPAINT_PROJECT_LAYER_CLONE as i64);
    brna.def_property_ui_text(prop, "Clone Map", "Use another UV map as clone source, otherwise use the 3D cursor as the source");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, Some("rna_ImaPaint_viewport_update"));
    prop = brna.def_property(srna, "seam_bleed", PROP_INT, PROP_PIXEL);
    brna.def_property_ui_range(prop, 0.0, 8.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Bleed", "Extend paint beyond the faces' UVs to reduce seams (in pixels, slower)");
    prop = brna.def_property(srna, "normal_angle", PROP_INT, PROP_UNSIGNED);
    brna.def_property_range(prop, 0.0, 90.0);
    brna.def_property_ui_text(prop, "Angle", "Paint most on faces pointing towards the view according to this angle");
    prop = brna.def_int_array(srna, "screen_grab_size", 2, NO_INTS, 0, 0, "Screen Grab Size", "Size to capture the image for re-projecting", 0, 0);
    brna.def_property_range(prop, 512.0, 16384.0);
    brna.def_property_subtype(prop, PROP_PIXEL);
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_enum_items(prop, paint_type_items);
    brna.def_property_ui_text(prop, "Mode", "Mode of operation for projection painting");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, Some("rna_ImaPaint_mode_update"));
    prop = brna.def_property(srna, "interpolation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("interp"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_enum_items(prop, paint_interp_items);
    brna.def_property_ui_text(prop, "Interpolation", "Texture filtering type");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, Some("rna_ImaPaint_mode_update"));
    prop = brna.def_property(srna, "missing_uvs", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("missing_data"), IMAGEPAINT_MISSING_UVS as i64);
    brna.def_property_ui_text(prop, "Missing UVs", "A UV layer is missing on the mesh");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "missing_materials", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("missing_data"), IMAGEPAINT_MISSING_MATERIAL as i64);
    brna.def_property_ui_text(prop, "Missing Materials", "The mesh is missing materials");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "missing_stencil", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("missing_data"), IMAGEPAINT_MISSING_STENCIL as i64);
    brna.def_property_ui_text(prop, "Missing Stencil", "Image Painting does not have a stencil");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "missing_texture", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("missing_data"), IMAGEPAINT_MISSING_TEX as i64);
    brna.def_property_ui_text(prop, "Missing Texture", "Image Painting does not have a texture to paint on");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "clone_alpha", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("clone_alpha"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Clone Alpha", "Opacity of clone image display");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "clone_offset", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("clone_offset"));
    brna.def_property_ui_text(prop, "Clone Offset", "");
    brna.def_property_ui_range(prop, -1.0, 1.0, 10.0, 3);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
}

fn rna_def_particle_edit(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static select_mode_items: &[EnumPropertyItem] = &[
        item(SCE_SELECT_PATH, "PATH", ICON_PARTICLE_PATH, "Path", "Path edit mode"),
        item(SCE_SELECT_POINT, "POINT", ICON_PARTICLE_POINT, "Point", "Point select mode"),
        item(SCE_SELECT_END, "TIP", ICON_PARTICLE_TIP, "Tip", "Tip select mode"),
    ];
    static puff_mode: &[EnumPropertyItem] = &[
        item(0, "ADD", 0, "Add", "Make hairs more puffy"),
        item(1, "SUB", 0, "Sub", "Make hairs less puffy"),
    ];
    static length_mode: &[EnumPropertyItem] = &[
        item(0, "GROW", 0, "Grow", "Make hairs longer"),
        item(1, "SHRINK", 0, "Shrink", "Make hairs shorter"),
    ];
    static edit_type_items: &[EnumPropertyItem] = &[
        item(PE_TYPE_PARTICLES, "PARTICLES", 0, "Particles", ""),
        item(PE_TYPE_SOFTBODY, "SOFT_BODY", 0, "Soft Body", ""),
        item(PE_TYPE_CLOTH, "CLOTH", 0, "Cloth", ""),
    ];
    srna = brna.def_struct("ParticleEdit", None);
    brna.def_struct_sdna(srna, "ParticleEditSettings");
    brna.def_struct_path_func(srna, Some("rna_ParticleEdit_path"));
    brna.def_struct_ui_text(srna, "Particle Edit", "Properties of particle editing mode");
    brna.def_struct_clear_flag(srna, STRUCT_UNDO);
    prop = brna.def_property(srna, "tool", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("brushtype"));
    brna.def_property_enum_items(prop, rna_enum_particle_edit_hair_brush_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_ParticleEdit_tool_set"), Some("rna_ParticleEdit_tool_itemf"));
    brna.def_property_translation_context(prop, Some("Operator"));
    brna.def_property_ui_text(prop, "Tool", "");
    prop = brna.def_property(srna, "select_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("selectmode"));
    brna.def_property_enum_items(prop, select_mode_items);
    brna.def_property_ui_text(prop, "Selection Mode", "Particle select and display mode");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_ParticleEdit_update"));
    prop = brna.def_property(srna, "use_preserve_length", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), PE_KEEP_LENGTHS as i64);
    brna.def_property_ui_text(prop, "Keep Lengths", "Keep path lengths constant");
    prop = brna.def_property(srna, "use_preserve_root", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), PE_LOCK_FIRST as i64);
    brna.def_property_ui_text(prop, "Keep Root", "Keep root keys unmodified");
    prop = brna.def_property(srna, "use_emitter_deflect", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), PE_DEFLECT_EMITTER as i64);
    brna.def_property_ui_text(prop, "Deflect Emitter", "Keep paths from intersecting the emitter");
    prop = brna.def_property(srna, "emitter_distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("emitterdist"));
    brna.def_property_ui_range(prop, 0.0, 10.0, 10.0, 3);
    brna.def_property_ui_text(prop, "Emitter Distance", "Distance to keep particles away from the emitter");
    prop = brna.def_property(srna, "use_fade_time", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), PE_FADE_TIME as i64);
    brna.def_property_ui_text(prop, "Fade Time", "Fade paths and keys further away from current frame");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_ParticleEdit_update"));
    prop = brna.def_property(srna, "use_auto_velocity", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), PE_AUTO_VELOCITY as i64);
    brna.def_property_ui_text(prop, "Auto Velocity", "Calculate point velocities automatically");
    prop = brna.def_property(srna, "show_particles", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), PE_DRAW_PART as i64);
    brna.def_property_ui_text(prop, "Display Particles", "Display actual particles");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_ParticleEdit_redo"));
    prop = brna.def_property(srna, "use_default_interpolate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), PE_INTERPOLATE_ADDED as i64);
    brna.def_property_ui_text(prop, "Interpolate", "Interpolate new particles from the existing ones");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "default_key_count", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("totaddkey"));
    brna.def_property_range(prop, 2.0, SHRT_MAX as f64);
    brna.def_property_ui_range(prop, 2.0, 20.0, 10.0, 3);
    brna.def_property_ui_text(prop, "Keys", "How many keys to make new particles with");
    prop = brna.def_property(srna, "brush", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ParticleBrush");
    brna.def_property_pointer_funcs(prop, Some("rna_ParticleEdit_brush_get"), None, None, None);
    brna.def_property_ui_text(prop, "Brush", "");
    prop = brna.def_property(srna, "display_step", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("draw_step"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_range(prop, 1.0, 10.0);
    brna.def_property_ui_text(prop, "Steps", "How many steps to display the path with");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_ParticleEdit_redo"));
    prop = brna.def_property(srna, "fade_frames", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 1.0, 100.0);
    brna.def_property_ui_text(prop, "Frames", "How many frames to fade");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_ParticleEdit_update"));
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_enum_sdna(prop, None, Some("edittype"));
    brna.def_property_enum_items(prop, edit_type_items);
    brna.def_property_ui_text(prop, "Type", "");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_ParticleEdit_redo"));
    prop = brna.def_property(srna, "is_editable", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_ParticleEdit_editable_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Editable", "A valid edit mode exists");
    prop = brna.def_property(srna, "is_hair", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_ParticleEdit_hair_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Hair", "Editing hair");
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Object", "The edited object");
    prop = brna.def_property(srna, "shape_object", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_CONTEXT_UPDATE);
    brna.def_property_ui_text(prop, "Shape Object", "Outer shape to use for tools");
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Mesh_object_poll"));
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_ParticleEdit_redo"));
    srna = brna.def_struct("ParticleBrush", None);
    brna.def_struct_sdna(srna, "ParticleBrushData");
    brna.def_struct_path_func(srna, Some("rna_ParticleBrush_path"));
    brna.def_struct_ui_text(srna, "Particle Brush", "Particle editing brush");
    prop = brna.def_property(srna, "size", PROP_INT, PROP_PIXEL);
    brna.def_property_range(prop, 1.0, SHRT_MAX as f64);
    brna.def_property_ui_range(prop, 1.0, MAX_BRUSH_PIXEL_RADIUS as f64, 10.0, 3);
    brna.def_property_ui_text(prop, "Radius", "Radius of the brush in pixels");
    prop = brna.def_property(srna, "strength", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.001, 1.0);
    brna.def_property_ui_text(prop, "Strength", "Brush strength");
    brna.def_property_translation_context(prop, Some("Amount"));
    prop = brna.def_property(srna, "count", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 1.0, 1000.0);
    brna.def_property_ui_range(prop, 1.0, 100.0, 10.0, 3);
    brna.def_property_ui_text(prop, "Count", "Particle count");
    prop = brna.def_property(srna, "steps", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("step"));
    brna.def_property_range(prop, 1.0, SHRT_MAX as f64);
    brna.def_property_ui_range(prop, 1.0, 50.0, 10.0, 3);
    brna.def_property_ui_text(prop, "Steps", "Brush steps");
    prop = brna.def_property(srna, "puff_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("invert"));
    brna.def_property_enum_items(prop, puff_mode);
    brna.def_property_ui_text(prop, "Puff Mode", "");
    prop = brna.def_property(srna, "use_puff_volume", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), PE_BRUSH_DATA_PUFF_VOLUME as i64);
    brna.def_property_ui_text(prop, "Puff Volume", "Apply puff to unselected end-points (helps maintain hair volume when puffing root)");
    prop = brna.def_property(srna, "length_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("invert"));
    brna.def_property_enum_items(prop, length_mode);
    brna.def_property_ui_text(prop, "Length Mode", "");
    prop = brna.def_property(srna, "curve", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_pointer_funcs(prop, Some("rna_ParticleBrush_curve_get"), None, None, None);
    brna.def_property_ui_text(prop, "Curve", "");
}

fn rna_def_gpencil_guides(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GPencilSculptGuide", None);
    brna.def_struct_sdna(srna, "GP_Sculpt_Guide");
    brna.def_struct_path_func(srna, Some("rna_GPencilSculptGuide_path"));
    brna.def_struct_ui_text(srna, "Grease Pencil Sculpt Guide", "Guides for drawing");
    static prop_gpencil_guidetypes: &[EnumPropertyItem] = &[
        item(GP_GUIDE_CIRCULAR, "CIRCULAR", 0, "Circular", "Use single point to create rings"),
        item(GP_GUIDE_RADIAL, "RADIAL", 0, "Radial", "Use single point as direction"),
        item(GP_GUIDE_PARALLEL, "PARALLEL", 0, "Parallel", "Parallel lines"),
        item(GP_GUIDE_GRID, "GRID", 0, "Grid", "Grid allows horizontal and vertical lines"),
        item(GP_GUIDE_ISO, "ISO", 0, "Isometric", "Grid allows isometric and vertical lines"),
    ];
    static prop_gpencil_guide_references: &[EnumPropertyItem] = &[
        item(GP_GUIDE_REF_CURSOR, "CURSOR", 0, "Cursor", "Use cursor as reference point"),
        item(GP_GUIDE_REF_CUSTOM, "CUSTOM", 0, "Custom", "Use custom reference point"),
        item(GP_GUIDE_REF_OBJECT, "OBJECT", 0, "Object", "Use object as reference point"),
    ];
    prop = brna.def_property(srna, "use_guide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("use_guide"), 0);
    brna.def_property_boolean_default(prop, false);
    brna.def_property_ui_text(prop, "Use Guides", "Enable speed guides");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_snapping", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("use_snapping"), 0);
    brna.def_property_boolean_default(prop, false);
    brna.def_property_ui_text(prop, "Use Snapping", "Enable snapping to guides angle or spacing options");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "reference_object", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("reference_object"));
    brna.def_property_ui_text(prop, "Object", "Object used for reference point");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, Some("rna_ImaPaint_viewport_update"));
    prop = brna.def_property(srna, "reference_point", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("reference_point"));
    brna.def_property_enum_items(prop, prop_gpencil_guide_references);
    brna.def_property_ui_text(prop, "Type", "Type of speed guide");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, Some("rna_ImaPaint_viewport_update"));
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, prop_gpencil_guidetypes);
    brna.def_property_ui_text(prop, "Type", "Type of speed guide");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("angle"));
    brna.def_property_range(prop, -6.283185307179586, 6.283185307179586);
    brna.def_property_ui_text(prop, "Angle", "Direction of lines");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "angle_snap", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("angle_snap"));
    brna.def_property_range(prop, -6.283185307179586, 6.283185307179586);
    brna.def_property_ui_text(prop, "Angle Snap", "Angle snapping");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "spacing", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("spacing"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, FLT_MAX, 1.0, 3);
    brna.def_property_ui_text(prop, "Spacing", "Guide spacing");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "location", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("location"));
    brna.def_property_array(prop, 3);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Location", "Custom reference point for guides");
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, 3);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, Some("rna_ImaPaint_viewport_update"));
}

fn rna_def_gpencil_sculpt(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GPencilSculptSettings", None);
    brna.def_struct_sdna(srna, "GP_Sculpt_Settings");
    brna.def_struct_path_func(srna, Some("rna_GPencilSculptSettings_path"));
    brna.def_struct_ui_text(srna, "GPencil Sculpt Settings", "General properties for Grease Pencil stroke sculpting tools");
    brna.def_struct_clear_flag(srna, STRUCT_UNDO);
    prop = brna.def_property(srna, "guide", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "GPencilSculptGuide");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Guide", "");
    prop = brna.def_property(srna, "use_multiframe_falloff", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_SCULPT_SETT_FLAG_FRAME_FALLOFF as i64);
    brna.def_property_ui_text(prop, "Use Falloff", "Use falloff effect when edit in multiframe mode to compute brush effect by frame");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_thickness_curve", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_SCULPT_SETT_FLAG_PRIMITIVE_CURVE as i64);
    brna.def_property_ui_text(prop, "Use Curve", "Use curve to define primitive stroke thickness");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_scale_thickness", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_SCULPT_SETT_FLAG_SCALE_THICKNESS as i64);
    brna.def_property_ui_text(prop, "Scale Stroke Thickness", "Scale the stroke thickness when transforming strokes");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_automasking_stroke", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_SCULPT_SETT_FLAG_AUTOMASK_STROKE as i64);
    brna.def_property_ui_text(prop, "Auto-Masking Strokes", "Affect only strokes below the cursor");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_automasking_layer_stroke", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_SCULPT_SETT_FLAG_AUTOMASK_LAYER_STROKE as i64);
    brna.def_property_ui_text(prop, "Auto-Masking Layer", "Affect only strokes below the cursor");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_automasking_material_stroke", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_SCULPT_SETT_FLAG_AUTOMASK_MATERIAL_STROKE as i64);
    brna.def_property_ui_text(prop, "Auto-Masking Material", "Affect only strokes below the cursor");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_automasking_layer_active", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_SCULPT_SETT_FLAG_AUTOMASK_LAYER_ACTIVE as i64);
    brna.def_property_ui_text(prop, "Auto-Masking Layer", "Affect only the Active Layer");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_automasking_material_active", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_SCULPT_SETT_FLAG_AUTOMASK_MATERIAL_ACTIVE as i64);
    brna.def_property_ui_text(prop, "Auto-Masking Material", "Affect only the Active Material");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "multiframe_falloff_curve", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("cur_falloff"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Curve", "Custom curve to control falloff of brush effect by Grease Pencil frames");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "thickness_primitive_curve", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("cur_primitive"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Curve", "Custom curve to control primitive thickness");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "lock_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("lock_axis"));
    brna.def_property_enum_items(prop, rna_enum_gpencil_lock_axis_items);
    brna.def_property_ui_text(prop, "Lock Axis", "");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, None);
    prop = brna.def_property(srna, "intersection_threshold", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("isect_threshold"));
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_float_default(prop, 0.1);
    brna.def_property_ui_text(prop, "Threshold", "Threshold for stroke intersections");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
}

fn rna_def_curves_sculpt(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("CurvesSculpt", Some("Paint"));
    brna.def_struct_path_func(srna, Some("rna_CurvesSculpt_path"));
    brna.def_struct_ui_text(srna, "Curves Sculpt Paint", "");
    brna.def_struct_clear_flag(srna, STRUCT_UNDO);
}

pub fn def_sculpt_paint(brna: &mut BlenderRna) {
    brna.define_animate_sdna(false);
    rna_def_paint_curve(brna);
    rna_def_paint(brna);
    rna_def_unified_paint_settings(brna);
    rna_def_mesh_automasking_settings(brna);
    rna_def_sculpt(brna);
    rna_def_uv_sculpt(brna);
    rna_def_gp_paint(brna);
    rna_def_gp_vertexpaint(brna);
    rna_def_gp_sculptpaint(brna);
    rna_def_gp_weightpaint(brna);
    rna_def_vertex_paint(brna);
    rna_def_paint_mode(brna);
    rna_def_image_paint(brna);
    rna_def_particle_edit(brna);
    rna_def_gpencil_guides(brna);
    rna_def_gpencil_sculpt(brna);
    rna_def_curves_sculpt(brna);
    brna.define_animate_sdna(true);
}

// By hand (tools/by_hand).

/// A property for each of the shared automasking flags.
fn rna_def_mesh_automasking_flags(brna: &mut BlenderRna, srna: StructId) {
    for entry in rna_enum_shared_automasking_flag_items {
        let prop = brna.def_property(srna, entry.identifier.clone(), PROP_BOOLEAN, PROP_NONE);
        brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
        brna.def_property_boolean_sdna(prop, None, Some("flags"), i64::from(entry.value));
        brna.def_property_ui_text(
            prop,
            entry.name.clone().unwrap_or_default(),
            entry.description.clone().unwrap_or_default(),
        );
        if entry.value == BRUSH_AUTOMASKING_CAVITY_NORMAL {
            brna.def_property_boolean_funcs(prop, None, Some("rna_MeshAutomaskingSettings_cavity_set"));
        } else if entry.value == BRUSH_AUTOMASKING_CAVITY_INVERTED {
            brna.def_property_boolean_funcs(prop, None, Some("rna_MeshAutomaskingSettings_invert_cavity_set"));
        }
        brna.def_property_update(prop, 0, Some("rna_MeshAutomaskingSettings_update"));
    }
}
