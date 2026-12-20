// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_workspace.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

fn rna_def_workspace_owner(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("wmOwnerID", None);
    brna.def_struct_sdna(srna, "wmOwnerID");
    brna.def_struct_ui_text(srna, "Work Space UI Tag", "");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "");
    brna.def_struct_name_property(srna, prop);
}

fn rna_def_workspace_owner_ids(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "wmOwnerIDs");
    srna = brna.def_struct("wmOwnerIDs", None);
    brna.def_struct_sdna(srna, "WorkSpace");
    brna.def_struct_ui_text(srna, "WorkSpace UI Tags", "");
    func = brna.def_function(srna, "new", Some("rna_WorkSpace_owner_ids_new"));
    brna.def_function_ui_description(func, "Add ui tag");
    parm = brna.def_string(func, "name", Some("Name"), 0, "", "New name for the tag");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "owner_id", "wmOwnerID", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_WorkSpace_owner_ids_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove ui tag");
    parm = brna.def_pointer(func, "owner_id", "wmOwnerID", "", "Tag to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "clear", Some("rna_WorkSpace_owner_ids_clear"));
    brna.def_function_ui_description(func, "Remove all tags");
}

fn rna_def_workspace_tool(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("WorkSpaceTool", None);
    brna.def_struct_sdna(srna, "bToolRef");
    brna.def_struct_ui_text(srna, "Work Space Tool", "");
    prop = brna.def_property(srna, "idname", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Identifier", "");
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "idname_fallback", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Identifier Fallback", "");
    prop = brna.def_property(srna, "index", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Index", "");
    brna.def_property_int_funcs(prop, Some("rna_WorkSpaceTool_index_get"), None, None);
    prop = brna.def_property(srna, "space_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("space_type"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, rna_enum_space_type_items);
    brna.def_property_ui_text(prop, "Space Type", "");
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, rna_enum_dummy_DEFAULT_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_WorkSpace_tools_mode_itemf"));
    brna.def_property_ui_text(prop, "Tool Mode", "");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "use_paint_canvas", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Index", "");
    brna.def_property_boolean_funcs(prop, Some("rna_WorkSpaceTool_use_paint_canvas_get"), None);
    brna.def_property_ui_text(prop, "Use Paint Canvas", "Does this tool use a painting canvas");
    brna.define_verify_sdna(false);
    prop = brna.def_property(srna, "has_datablock", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Has Data-Block", "");
    brna.def_property_boolean_funcs(prop, Some("rna_WorkSpaceTool_has_datablock_get"), None);
    prop = brna.def_property(srna, "use_brushes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Uses Brushes", "");
    brna.def_property_boolean_funcs(prop, Some("rna_WorkSpaceTool_use_brushes_get"), None);
    prop = brna.def_property(srna, "brush_type", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Brush Type", "If the tool uses brushes and is limited to a specific brush type, the identifier of the brush type");
    brna.def_property_enum_items(prop, rna_enum_dummy_DEFAULT_items);
    brna.def_property_enum_funcs(prop, Some("rna_WorkSpaceTool_brush_type_get"), None, Some("rna_WorkSpaceTool_brush_type_itemf"));
    brna.define_verify_sdna(true);
    prop = brna.def_property(srna, "widget", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Widget", "");
    brna.def_property_string_funcs(prop, Some("rna_WorkSpaceTool_widget_get"), Some("rna_WorkSpaceTool_widget_length"), None);
    api_workspace_tool(brna, srna);
}

fn rna_def_workspace_tools(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "wmTools");
    srna = brna.def_struct("wmTools", None);
    brna.def_struct_sdna(srna, "WorkSpace");
    brna.def_struct_ui_text(srna, "WorkSpace UI Tags", "");
    func = brna.def_function(srna, "from_space_view3d_mode", Some("rna_WorkSpace_tools_from_space_view3d_mode"));
    brna.def_function_ui_description(func, "");
    parm = brna.def_enum(func, "mode", rna_enum_context_mode_items, 0, "", "Object mode");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_boolean(func, "create", false, "Create", "");
    parm = brna.def_pointer(func, "result", "WorkSpaceTool", "", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "from_space_image_mode", Some("rna_WorkSpace_tools_from_space_image_mode"));
    brna.def_function_ui_description(func, "");
    parm = brna.def_enum(func, "mode", rna_enum_space_image_mode_all_items, 0, "", "Image space mode");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_boolean(func, "create", false, "Create", "");
    parm = brna.def_pointer(func, "result", "WorkSpaceTool", "", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "from_space_node", Some("rna_WorkSpace_tools_from_space_node"));
    brna.def_function_ui_description(func, "");
    brna.def_boolean(func, "create", false, "Create", "");
    parm = brna.def_pointer(func, "result", "WorkSpaceTool", "", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "from_space_sequencer", Some("rna_WorkSpace_tools_from_space_sequencer"));
    brna.def_function_ui_description(func, "");
    parm = brna.def_enum(func, "mode", rna_enum_space_sequencer_view_type_items, 0, "", "Sequencer view type");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_boolean(func, "create", false, "Create", "");
    parm = brna.def_pointer(func, "result", "WorkSpaceTool", "", "");
    brna.def_function_return(func, parm);
}

fn rna_def_workspace(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("WorkSpace", Some("ID"));
    brna.def_struct_sdna(srna, "WorkSpace");
    brna.def_struct_ui_text(srna, "Workspace", "Workspace data-block, defining the working environment for the user");
    brna.def_struct_ui_icon(srna, ICON_WORKSPACE);
    prop = brna.def_property(srna, "screens", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("layouts"), None);
    brna.def_property_struct_type(prop, "Screen");
    brna.def_property_collection_funcs(prop, Some("rna_workspace_screens_begin"), None, None, Some("rna_workspace_screens_item_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Screens", "Screen layouts of a workspace");
    prop = brna.def_property(srna, "owner_ids", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "wmOwnerID");
    brna.def_property_ui_text(prop, "UI Tags", "");
    rna_def_workspace_owner_ids(brna, prop);
    prop = brna.def_property(srna, "tools", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("tools"), None);
    brna.def_property_struct_type(prop, "WorkSpaceTool");
    brna.def_property_ui_text(prop, "Tools", "");
    rna_def_workspace_tools(brna, prop);
    prop = brna.def_property(srna, "object_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_workspace_object_mode_items);
    brna.def_property_ui_text(prop, "Object Mode", "Switch to this object mode when activating the workspace");
    prop = brna.def_property(srna, "use_pin_scene", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), WORKSPACE_USE_PIN_SCENE as i64);
    brna.def_property_ui_text(prop, "Pin Scene", "Remember the last used scene for the workspace and switch to it whenever this workspace is activated again");
    brna.def_property_update(prop, NC_WORKSPACE, None);
    prop = brna.def_property(srna, "use_filter_by_owner", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), WORKSPACE_USE_FILTER_BY_ORIGIN as i64);
    brna.def_property_ui_text(prop, "Use UI Tags", "Filter the UI by tags");
    brna.def_property_update(prop, 0, Some("rna_window_update_all"));
    prop = rna_def_asset_library_ui_reference_common(brna, srna, "rna_WorkSpace_asset_library_get", "rna_WorkSpace_asset_library_set");
    brna.def_property_ui_text(prop, "Asset Library", "Active asset library to show in the UI, not used by the Asset Browser (which has its own active asset library)");
    brna.def_property_update(prop, NC_ASSET | ND_ASSET_LIST_READING, None);
    prop = brna.def_property(srna, "sequencer_scene", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("sequencer_scene"));
    brna.def_property_ui_text(prop, "Sequencer Scene", "");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_PTR_NO_OWNERSHIP | PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_WINDOW, Some("rna_workspace_sync_scene_time_update"));
    prop = brna.def_property(srna, "use_scene_time_sync", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), WORKSPACE_SYNC_SCENE_TIME as i64);
    brna.def_property_ui_text(prop, "Sync Scene Time", "Set the active scene and time based on the current scene strip");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_WINDOW, Some("rna_workspace_sync_scene_time_update"));
    api_workspace(brna, srna);
}

pub fn def_workspace(brna: &mut BlenderRna) {
    rna_def_workspace_owner(brna);
    rna_def_workspace_tool(brna);
    rna_def_workspace(brna);
}
