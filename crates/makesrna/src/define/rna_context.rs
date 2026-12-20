// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_context.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_context_mode_items: &[EnumPropertyItem] = &[
    item(CTX_MODE_EDIT_MESH, "EDIT_MESH", 0, "Mesh Edit", ""),
    item(CTX_MODE_EDIT_CURVE, "EDIT_CURVE", 0, "Curve Edit", ""),
    item(CTX_MODE_EDIT_CURVES, "EDIT_CURVES", 0, "Curves Edit", ""),
    item(CTX_MODE_EDIT_SURFACE, "EDIT_SURFACE", 0, "Surface Edit", ""),
    item(CTX_MODE_EDIT_TEXT, "EDIT_TEXT", 0, "Text Edit", ""),
    item(CTX_MODE_EDIT_ARMATURE, "EDIT_ARMATURE", 0, "Armature Edit", ""),
    item(CTX_MODE_EDIT_METABALL, "EDIT_METABALL", 0, "Metaball Edit", ""),
    item(CTX_MODE_EDIT_LATTICE, "EDIT_LATTICE", 0, "Lattice Edit", ""),
    item(CTX_MODE_EDIT_GREASE_PENCIL, "EDIT_GREASE_PENCIL", 0, "Grease Pencil Edit", ""),
    item(CTX_MODE_EDIT_POINTCLOUD, "EDIT_POINTCLOUD", 0, "Point Cloud Edit", ""),
    item(CTX_MODE_POSE, "POSE", 0, "Pose", ""),
    item(CTX_MODE_SCULPT, "SCULPT", 0, "Sculpt", ""),
    item(CTX_MODE_PAINT_WEIGHT, "PAINT_WEIGHT", 0, "Weight Paint", ""),
    item(CTX_MODE_PAINT_VERTEX, "PAINT_VERTEX", 0, "Vertex Paint", ""),
    item(CTX_MODE_PAINT_TEXTURE, "PAINT_TEXTURE", 0, "Texture Paint", ""),
    item(CTX_MODE_PARTICLE, "PARTICLE", 0, "Particle", ""),
    item(CTX_MODE_OBJECT, "OBJECT", 0, "Object", ""),
    item(CTX_MODE_PAINT_GPENCIL_LEGACY, "PAINT_GPENCIL", 0, "Grease Pencil Paint", ""),
    item(CTX_MODE_EDIT_GPENCIL_LEGACY, "EDIT_GPENCIL", 0, "Grease Pencil Edit", ""),
    item(CTX_MODE_SCULPT_GPENCIL_LEGACY, "SCULPT_GPENCIL", 0, "Grease Pencil Sculpt", ""),
    item(CTX_MODE_WEIGHT_GPENCIL_LEGACY, "WEIGHT_GPENCIL", 0, "Grease Pencil Weight Paint", ""),
    item(CTX_MODE_VERTEX_GPENCIL_LEGACY, "VERTEX_GPENCIL", 0, "Grease Pencil Vertex Paint", ""),
    item(CTX_MODE_SCULPT_CURVES, "SCULPT_CURVES", 0, "Curves Sculpt", ""),
    item(CTX_MODE_PAINT_GREASE_PENCIL, "PAINT_GREASE_PENCIL", 0, "Grease Pencil Paint", ""),
    item(CTX_MODE_SCULPT_GREASE_PENCIL, "SCULPT_GREASE_PENCIL", 0, "Grease Pencil Sculpt", ""),
    item(CTX_MODE_WEIGHT_GREASE_PENCIL, "WEIGHT_GREASE_PENCIL", 0, "Grease Pencil Weight Paint", ""),
    item(CTX_MODE_VERTEX_GREASE_PENCIL, "VERTEX_GREASE_PENCIL", 0, "Grease Pencil Vertex Paint", ""),
];

pub fn def_context(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    srna = brna.def_struct("Context", None);
    brna.def_struct_ui_text(srna, "Context", "Current windowmanager and data context");
    brna.def_struct_sdna(srna, "bContext");
    prop = brna.def_property(srna, "window_manager", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "WindowManager");
    brna.def_property_pointer_funcs(prop, Some("rna_Context_manager_get"), None, None, None);
    prop = brna.def_property(srna, "window", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "Window");
    brna.def_property_pointer_funcs(prop, Some("rna_Context_window_get"), None, None, None);
    prop = brna.def_property(srna, "workspace", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "WorkSpace");
    brna.def_property_pointer_funcs(prop, Some("rna_Context_workspace_get"), None, None, None);
    prop = brna.def_property(srna, "screen", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "Screen");
    brna.def_property_pointer_funcs(prop, Some("rna_Context_screen_get"), None, None, None);
    prop = brna.def_property(srna, "area", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "Area");
    brna.def_property_pointer_funcs(prop, Some("rna_Context_area_get"), None, None, None);
    prop = brna.def_property(srna, "space_data", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "Space");
    brna.def_property_pointer_funcs(prop, Some("rna_Context_space_data_get"), None, None, None);
    brna.def_property_ui_text(prop, "", "The current space, may be None in background-mode, when the cursor is outside the window or when using menu-search");
    prop = brna.def_property(srna, "region", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "Region");
    brna.def_property_pointer_funcs(prop, Some("rna_Context_region_get"), None, None, None);
    prop = brna.def_property(srna, "region_popup", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "Region");
    brna.def_property_pointer_funcs(prop, Some("rna_Context_region_popup_get"), None, None, None);
    brna.def_property_ui_text(prop, "Popup Region", "The temporary region for pop-ups (including menus and pop-overs)");
    prop = brna.def_property(srna, "region_data", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "RegionView3D");
    brna.def_property_pointer_funcs(prop, Some("rna_Context_region_data_get"), None, None, None);
    prop = brna.def_property(srna, "gizmo_group", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "GizmoGroup");
    brna.def_property_pointer_funcs(prop, Some("rna_Context_gizmo_group_get"), None, None, None);
    prop = brna.def_property(srna, "asset", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "AssetRepresentation");
    brna.def_property_pointer_funcs(prop, Some("rna_Context_asset_get"), None, None, None);
    prop = brna.def_property(srna, "blend_data", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "BlendData");
    brna.def_property_pointer_funcs(prop, Some("rna_Context_main_get"), None, None, None);
    prop = brna.def_property(srna, "scene", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "Scene");
    brna.def_property_pointer_funcs(prop, Some("rna_Context_scene_get"), None, None, None);
    prop = brna.def_property(srna, "view_layer", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "ViewLayer");
    brna.def_property_pointer_funcs(prop, Some("rna_Context_view_layer_get"), None, None, None);
    prop = brna.def_property(srna, "engine", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_Context_engine_get"), Some("rna_Context_engine_length"), None);
    prop = brna.def_property(srna, "collection", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "Collection");
    brna.def_property_pointer_funcs(prop, Some("rna_Context_collection_get"), None, None, None);
    prop = brna.def_property(srna, "layer_collection", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "LayerCollection");
    brna.def_property_pointer_funcs(prop, Some("rna_Context_layer_collection_get"), None, None, None);
    prop = brna.def_property(srna, "tool_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "ToolSettings");
    brna.def_property_pointer_funcs(prop, Some("rna_Context_tool_settings_get"), None, None, None);
    prop = brna.def_property(srna, "preferences", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "Preferences");
    brna.def_property_pointer_funcs(prop, Some("rna_Context_preferences_get"), None, None, None);
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_context_mode_items);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_funcs(prop, Some("rna_Context_mode_get"), None, None);
    func = brna.def_function(srna, "evaluated_depsgraph_get", Some("rna_Context_evaluated_depsgraph_get"));
    brna.def_function_ui_description(func, "Get the dependency graph for the current scene and view layer, to access to data-blocks with animation and modifiers applied. If any data-blocks have been edited, the dependency graph will be updated. This invalidates all references to evaluated data-blocks from the dependency graph.");
    parm = brna.def_pointer(func, "depsgraph", "Depsgraph", "", "Evaluated dependency graph");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
}
