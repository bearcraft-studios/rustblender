// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_workspace_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub fn api_workspace(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "status_text_set_internal", Some("ED_workspace_status_text"));
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Set the status bar text, typically key shortcuts for modal operators");
    parm = brna.def_string(func, "text", None, 0, "Text", "New string for the status bar, None clears the text");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_property_clear_flag(parm, PROP_NEVER_NULL);
}

pub fn api_workspace_tool(brna: &mut BlenderRna, srna: StructId) {
    let mut parm: PropId;
    let mut func: FuncId;
    static options_items: &[EnumPropertyItem] = &[
        item(TOOLREF_FLAG_FALLBACK_KEYMAP, "KEYMAP_FALLBACK", 0, "Fallback", ""),
        item(TOOLREF_FLAG_USE_BRUSHES, "USE_BRUSHES", 0, "Uses Brushes", "Allow this tool to use brushes via the asset system"),
    ];
    func = brna.def_function(srna, "setup", Some("rna_WorkSpaceTool_setup"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Set the tool settings");
    parm = brna.def_string(func, "idname", None, MAX_NAME, "Identifier", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_property(func, "cursor", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(parm, rna_enum_window_cursor_items);
    brna.def_string(func, "keymap", None, KMAP_MAX_NAME, "Key Map", "");
    brna.def_string(func, "gizmo_group", None, MAX_NAME, "Gizmo Group", "");
    parm = brna.def_property(func, "brush_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(parm, rna_enum_dummy_NULL_items);
    brna.def_property_enum_funcs(parm, None, None, Some("rna_WorkSpaceTool_brush_type_itemf"));
    brna.def_property_enum_default(parm, -1);
    brna.def_property_ui_text(parm, "Brush Type", "Limit this tool to a specific type of brush");
    brna.def_string(func, "data_block", None, MAX_NAME, "Data Block", "");
    brna.def_string(func, "operator", None, MAX_NAME, "Operator", "");
    brna.def_int(func, "index", 0, INT_MIN, INT_MAX, "Index", "", INT_MIN, INT_MAX);
    brna.def_enum_flag(func, "options", options_items, 0, "Tool Options", "");
    brna.def_string(func, "idname_fallback", None, MAX_NAME, "Fallback Identifier", "");
    brna.def_string(func, "keymap_fallback", None, KMAP_MAX_NAME, "Fallback Key Map", "");
    func = brna.def_function(srna, "operator_properties", Some("rna_WorkSpaceTool_operator_properties"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_string(func, "operator", None, 0, "", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "result", "OperatorProperties", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_RNAPTR);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "gizmo_group_properties", Some("rna_WorkSpaceTool_gizmo_group_properties"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_string(func, "group", None, 0, "", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "result", "GizmoGroupProperties", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_RNAPTR);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "refresh_from_context", Some("rna_WorkSpaceTool_refresh_from_context"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
}
