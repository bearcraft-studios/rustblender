// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_animation.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_keyingset_path_grouping_items: &[EnumPropertyItem] = &[
    item(KSP_GROUP_NAMED, "NAMED", 0, "Named Group", ""),
    item(KSP_GROUP_NONE, "NONE", 0, "None", ""),
    item(KSP_GROUP_KSNAME, "KEYINGSET", 0, "Keying Set Name", ""),
];

pub static rna_enum_keying_flag_items: &[EnumPropertyItem] = &[
    item(INSERTKEY_NEEDED, "INSERTKEY_NEEDED", 0, "Only Needed", "Only insert keyframes where they're needed in the relevant F-Curves"),
    item(INSERTKEY_MATRIX, "INSERTKEY_VISUAL", 0, "Visual Keying", "Insert keyframes based on 'visual transforms'"),
];

pub static rna_enum_keying_flag_api_items: &[EnumPropertyItem] = &[
    item(INSERTKEY_NEEDED, "INSERTKEY_NEEDED", 0, "Only Needed", "Only insert keyframes where they're needed in the relevant F-Curves"),
    item(INSERTKEY_MATRIX, "INSERTKEY_VISUAL", 0, "Visual Keying", "Insert keyframes based on 'visual transforms'"),
    item(INSERTKEY_REPLACE, "INSERTKEY_REPLACE", 0, "Replace Existing", "Only replace existing keyframes"),
    item(INSERTKEY_AVAILABLE, "INSERTKEY_AVAILABLE", 0, "Only Available", "Don't create F-Curves when they don't already exist"),
    item(INSERTKEY_CYCLE_AWARE, "INSERTKEY_CYCLE_AWARE", 0, "Cycle Aware Keying", "When inserting into a curve with cyclic extrapolation, remap the keyframe inside the cycle time range, and if changing an end key, also update the other one"),
];

fn rna_def_common_keying_flags(brna: &mut BlenderRna, srna: StructId, reg: i32) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "use_insertkey_override_needed", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("keyingoverride"), INSERTKEY_NEEDED as i64);
    brna.def_property_ui_text(prop, "Override Insert Keyframes Default- Only Needed", "Override default setting to only insert keyframes where they're needed in the relevant F-Curves");
    if reg != 0 {
        brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    }
    prop = brna.def_property(srna, "use_insertkey_override_visual", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("keyingoverride"), INSERTKEY_MATRIX as i64);
    brna.def_property_ui_text(prop, "Override Insert Keyframes Default - Visual", "Override default setting to insert keyframes based on 'visual transforms'");
    if reg != 0 {
        brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    }
    prop = brna.def_property(srna, "use_insertkey_needed", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("keyingflag"), INSERTKEY_NEEDED as i64);
    brna.def_property_ui_text(prop, "Insert Keyframes - Only Needed", "Only insert keyframes where they're needed in the relevant F-Curves");
    if reg != 0 {
        brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    }
    prop = brna.def_property(srna, "use_insertkey_visual", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("keyingflag"), INSERTKEY_MATRIX as i64);
    brna.def_property_ui_text(prop, "Insert Keyframes - Visual", "Insert keyframes based on 'visual transforms'");
    if reg != 0 {
        brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    }
}

fn rna_def_keyingset_info(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    srna = brna.def_struct("KeyingSetInfo", None);
    brna.def_struct_sdna(srna, "KeyingSetInfo");
    brna.def_struct_ui_text(srna, "Keying Set Info", "Callback function defines for builtin Keying Sets");
    brna.def_struct_refine_func(srna, Some("rna_KeyingSetInfo_refine"));
    brna.def_struct_register_funcs(srna, Some("rna_KeyingSetInfo_register"), Some("rna_KeyingSetInfo_unregister"), None);
    brna.define_verify_sdna(false);
    prop = brna.def_property(srna, "bl_idname", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("idname"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "ID Name", "If this is set, the Keying Set gets a custom ID, otherwise it takes the name of the class used to define the Keying Set (for example, if the class name is \"BUILTIN_KSI_location\", and bl_idname is not set by the script, then bl_idname = \"BUILTIN_KSI_location\")");
    prop = brna.def_property(srna, "bl_label", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name"));
    brna.def_property_ui_text(prop, "UI Name", "");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_flag(prop, PROP_REGISTER);
    prop = brna.def_property(srna, "bl_description", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("description"));
    brna.def_property_string_maxlength(prop, RNA_DYN_DESCR_MAX);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Description", "A short description of the keying set");
    prop = brna.def_property(srna, "bl_options", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL | PROP_ENUM_FLAG);
    brna.def_property_enum_sdna(prop, None, Some("keyingflag"));
    brna.def_property_enum_items(prop, rna_enum_keying_flag_items);
    brna.def_property_ui_text(prop, "Options", "Keying Set options to use when inserting keyframes");
    brna.define_verify_sdna(true);
    func = brna.def_function(srna, "poll", None);
    brna.def_function_ui_description(func, "Test if Keying Set can be used or not");
    brna.def_function_flag(func, FUNC_REGISTER);
    let ret = brna.def_boolean(func, "ok", true, "", "");
    brna.def_function_return(func, ret);
    parm = brna.def_pointer(func, "context", "Context", "", "The context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "iterator", None);
    brna.def_function_ui_description(func, "Call generate() on the structs which have properties to be keyframed");
    brna.def_function_flag(func, FUNC_REGISTER);
    parm = brna.def_pointer(func, "context", "Context", "", "The context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "ks", "KeyingSet", "", "Keying set this iterator runs on");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "generate", None);
    brna.def_function_ui_description(func, "Add Paths to the Keying Set to keyframe the properties of the given data");
    brna.def_function_flag(func, FUNC_REGISTER);
    parm = brna.def_pointer(func, "context", "Context", "", "The context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "ks", "KeyingSet", "", "Keying set to add paths to");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "data", "AnyType", "", "Data to add paths from");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
}

fn rna_def_keyingset_path(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("KeyingSetPath", None);
    brna.def_struct_sdna(srna, "KS_Path");
    brna.def_struct_ui_text(srna, "Keying Set Path", "Path to a setting for use in a Keying Set");
    prop = brna.def_property(srna, "id", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ID");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_editable_func(prop, Some("rna_ksPath_id_editable"));
    brna.def_property_pointer_funcs(prop, None, None, Some("rna_ksPath_id_typef"), None);
    brna.def_property_ui_text(prop, "ID-Block", "ID-Block that keyframes for Keying Set should be added to (for Absolute Keying Sets only)");
    brna.def_property_update(prop, NC_SCENE | ND_KEYINGSET | NA_EDITED, None);
    prop = brna.def_property(srna, "id_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("idtype"));
    brna.def_property_enum_items(prop, rna_enum_id_type_items);
    brna.def_property_enum_default(prop, ID_OB);
    brna.def_property_enum_funcs(prop, None, Some("rna_ksPath_id_type_set"), None);
    brna.def_property_ui_text(prop, "ID Type", "Type of ID-block that can be used");
    brna.def_property_translation_context(prop, Some("ID"));
    brna.def_property_update(prop, NC_SCENE | ND_KEYINGSET | NA_EDITED, None);
    prop = brna.def_property(srna, "group", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Group Name", "Name of Action Group to assign setting(s) for this path to");
    brna.def_property_update(prop, NC_SCENE | ND_KEYINGSET | NA_EDITED, None);
    prop = brna.def_property(srna, "group_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("groupmode"));
    brna.def_property_enum_items(prop, rna_enum_keyingset_path_grouping_items);
    brna.def_property_ui_text(prop, "Grouping Method", "Method used to define which Group-name to use");
    brna.def_property_update(prop, NC_SCENE | ND_KEYINGSET | NA_EDITED, None);
    prop = brna.def_property(srna, "data_path", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_ksPath_RnaPath_get"), Some("rna_ksPath_RnaPath_length"), Some("rna_ksPath_RnaPath_set"));
    brna.def_property_ui_text(prop, "Data Path", "Path to property setting");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, NC_SCENE | ND_KEYINGSET | NA_EDITED, None);
    prop = brna.def_property(srna, "array_index", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "RNA Array Index", "Index to the specific setting if applicable");
    brna.def_property_update(prop, NC_SCENE | ND_KEYINGSET | NA_EDITED, None);
    prop = brna.def_property(srna, "use_entire_array", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), KSP_FLAG_WHOLE_ARRAY as i64);
    brna.def_property_ui_text(prop, "Entire Array", "When an 'array/vector' type is chosen (Location, Rotation, Color, etc.), entire array is to be used");
    brna.def_property_update(prop, NC_SCENE | ND_KEYINGSET | NA_EDITED, None);
    rna_def_common_keying_flags(brna, srna, 0);
}

fn rna_def_keyingset_paths(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    let mut prop: PropId;
    brna.def_property_srna(cprop, "KeyingSetPaths");
    srna = brna.def_struct("KeyingSetPaths", None);
    brna.def_struct_sdna(srna, "KeyingSet");
    brna.def_struct_ui_text(srna, "Keying set paths", "Collection of keying set paths");
    func = brna.def_function(srna, "add", Some("rna_KeyingSet_paths_add"));
    brna.def_function_ui_description(func, "Add a new path for the Keying Set");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "ksp", "KeyingSetPath", "New Path", "Path created and added to the Keying Set");
    brna.def_function_return(func, parm);
    parm = brna.def_pointer(func, "target_id", "ID", "Target ID", "ID data-block for the destination");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "data_path", None, 256, "Data-Path", "RNA-Path to destination property");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_int(func, "index", -1, -1, INT_MAX, "Index", "The index of the destination property (i.e. axis of Location/Rotation/etc.), or -1 for the entire array", 0, INT_MAX);
    brna.def_enum(func, "group_method", rna_enum_keyingset_path_grouping_items, KSP_GROUP_KSNAME, "Grouping Method", "Method used to define which Group-name to use");
    brna.def_string(func, "group_name", None, 64, "Group Name", "Name of Action Group to assign destination to (only if grouping mode is to use this name)");
    func = brna.def_function(srna, "remove", Some("rna_KeyingSet_paths_remove"));
    brna.def_function_ui_description(func, "Remove the given path from the Keying Set");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "path", "KeyingSetPath", "Path", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "clear", Some("rna_KeyingSet_paths_clear"));
    brna.def_function_ui_description(func, "Remove all the paths from the Keying Set");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "KeyingSetPath");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_editable_func(prop, Some("rna_KeyingSet_active_ksPath_editable"));
    brna.def_property_pointer_funcs(prop, Some("rna_KeyingSet_active_ksPath_get"), Some("rna_KeyingSet_active_ksPath_set"), None, None);
    brna.def_property_ui_text(prop, "Active Keying Set", "Active Keying Set used to insert/delete keyframes");
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("active_path"));
    brna.def_property_int_funcs(prop, Some("rna_KeyingSet_active_ksPath_index_get"), Some("rna_KeyingSet_active_ksPath_index_set"), Some("rna_KeyingSet_active_ksPath_index_range"));
    brna.def_property_ui_text(prop, "Active Path Index", "Current Keying Set index");
}

fn rna_def_keyingset(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("KeyingSet", None);
    brna.def_struct_ui_text(srna, "Keying Set", "Settings that should be keyframed together");
    prop = brna.def_property(srna, "bl_idname", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("idname"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "ID Name", "If this is set, the Keying Set gets a custom ID, otherwise it takes the name of the class used to define the Keying Set (for example, if the class name is \"BUILTIN_KSI_location\", and bl_idname is not set by the script, then bl_idname = \"BUILTIN_KSI_location\")");
    prop = brna.def_property(srna, "bl_label", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name"));
    brna.def_property_string_funcs(prop, None, None, Some("rna_KeyingSet_name_set"));
    brna.def_property_ui_text(prop, "UI Name", "");
    brna.def_struct_ui_icon(srna, ICON_KEYINGSET);
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, NC_SCENE | ND_KEYINGSET | NA_RENAME, None);
    prop = brna.def_property(srna, "bl_description", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("description"));
    brna.def_property_string_maxlength(prop, RNA_DYN_DESCR_MAX);
    brna.def_property_ui_text(prop, "Description", "A short description of the keying set");
    prop = brna.def_property(srna, "type_info", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "KeyingSetInfo");
    brna.def_property_pointer_funcs(prop, Some("rna_KeyingSet_typeinfo_get"), None, None, None);
    brna.def_property_ui_text(prop, "Type Info", "Callback function defines for built-in Keying Sets");
    prop = brna.def_property(srna, "paths", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("paths"), None);
    brna.def_property_struct_type(prop, "KeyingSetPath");
    brna.def_property_ui_text(prop, "Paths", "Keying Set Paths to define settings that get keyframed together");
    rna_def_keyingset_paths(brna, prop);
    prop = brna.def_property(srna, "is_path_absolute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), KEYINGSET_ABSOLUTE as i64);
    brna.def_property_ui_text(prop, "Absolute", "Keying Set defines specific paths/settings to be keyframed (i.e. is not reliant on context info)");
    rna_def_common_keying_flags(brna, srna, 0);
    api_keyingset(brna, srna);
}

fn rna_api_animdata_nla_tracks(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut parm: PropId;
    let mut func: FuncId;
    let mut prop: PropId;
    brna.def_property_srna(cprop, "NlaTracks");
    srna = brna.def_struct("NlaTracks", None);
    brna.def_struct_sdna(srna, "AnimData");
    brna.def_struct_ui_text(srna, "NLA Tracks", "Collection of NLA Tracks");
    func = brna.def_function(srna, "new", Some("rna_NlaTrack_new"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Add a new NLA Track");
    brna.def_pointer(func, "prev", "NlaTrack", "", "NLA Track to add the new one after");
    parm = brna.def_pointer(func, "track", "NlaTrack", "", "New NLA Track");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_NlaTrack_remove"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS | FUNC_USE_MAIN | FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Remove a NLA Track");
    parm = brna.def_pointer(func, "track", "NlaTrack", "", "NLA Track to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "NlaTrack");
    brna.def_property_pointer_funcs(prop, Some("rna_NlaTrack_active_get"), Some("rna_NlaTrack_active_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Active Track", "Active NLA Track");
    brna.def_property_translation_context(prop, Some("Action"));
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_SELECTED, None);
}

fn rna_api_animdata_drivers(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut parm: PropId;
    let mut func: FuncId;
    brna.def_property_srna(cprop, "AnimDataDrivers");
    srna = brna.def_struct("AnimDataDrivers", None);
    brna.def_struct_sdna(srna, "AnimData");
    brna.def_struct_ui_text(srna, "Drivers", "Collection of Driver F-Curves");
    func = brna.def_function(srna, "new", Some("rna_Driver_new"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS | FUNC_USE_MAIN);
    parm = brna.def_string(func, "data_path", None, 0, "Data Path", "F-Curve data path to use");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_int(func, "index", 0, 0, INT_MAX, "Index", "Array index", 0, INT_MAX);
    parm = brna.def_pointer(func, "driver", "FCurve", "", "Newly Driver F-Curve");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Driver_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_MAIN);
    parm = brna.def_pointer(func, "driver", "FCurve", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "from_existing", Some("rna_Driver_from_existing"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Add a new driver given an existing one");
    brna.def_pointer(func, "src_driver", "FCurve", "", "Existing Driver F-Curve to use as template for a new one");
    parm = brna.def_pointer(func, "driver", "FCurve", "", "New Driver F-Curve");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "find", Some("rna_Driver_find"));
    brna.def_function_ui_description(func, "Find a driver F-Curve. Note that this function performs a linear scan of all driver F-Curves.");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_string(func, "data_path", None, 0, "Data Path", "F-Curve data path");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_int(func, "index", 0, 0, INT_MAX, "Index", "Array index", 0, INT_MAX);
    parm = brna.def_pointer(func, "fcurve", "FCurve", "", "The found F-Curve, or None if it doesn't exist");
    brna.def_function_return(func, parm);
}

pub fn rna_def_animdata_common(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "animation_data", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("adt"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_override_funcs(prop, None, None, Some("rna_AnimaData_override_apply"));
    brna.def_property_ui_text(prop, "Animation Data", "Animation data for this data-block");
}

fn rna_def_animdata(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("AnimData", None);
    brna.def_struct_ui_text(srna, "Animation Data", "Animation data for data-block");
    brna.def_struct_ui_icon(srna, ICON_ANIM_DATA);
    brna.def_struct_path_func(srna, Some("rna_AnimData_path"));
    prop = brna.def_property(srna, "nla_tracks", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("nla_tracks"), None);
    brna.def_property_struct_type(prop, "NlaTrack");
    brna.def_property_ui_text(prop, "NLA Tracks", "NLA Tracks (i.e. Animation Layers)");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY | PROPOVERRIDE_LIBRARY_INSERTION | PROPOVERRIDE_NO_PROP_NAME);
    brna.def_property_override_funcs(prop, None, None, Some("rna_NLA_tracks_override_apply"));
    rna_api_animdata_nla_tracks(brna, prop);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "action", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Action");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_pointer_funcs(prop, Some("rna_AnimData_action_get"), Some("rna_AnimData_action_set"), None, Some("rna_Action_id_poll"));
    brna.def_property_editable_func(prop, Some("rna_AnimData_action_editable"));
    brna.def_property_ui_text(prop, "Action", "Active Action for this data-block");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA_ACTCHANGE, Some("rna_AnimData_dependency_update"));
    prop = brna.def_property(srna, "action_extrapolation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("act_extendmode"));
    brna.def_property_enum_items(prop, rna_enum_nla_mode_extend_items);
    brna.def_property_ui_text(prop, "Action Extrapolation", "Action to take for gaps past the Active Action's range (when evaluating with NLA)");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA, Some("rna_AnimData_update"));
    prop = brna.def_property(srna, "action_blend_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("act_blendmode"));
    brna.def_property_enum_items(prop, rna_enum_nla_mode_blend_items);
    brna.def_property_ui_text(prop, "Action Blending", "Method used for combining Active Action's result with result of NLA stack");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA, Some("rna_AnimData_update"));
    prop = brna.def_property(srna, "action_influence", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("act_influence"));
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Action Influence", "Amount the Active Action contributes to the result of the NLA stack");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA, Some("rna_AnimData_update"));
    prop = brna.def_property(srna, "action_tweak_storage", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("tmpact"));
    brna.def_property_flag(prop, PROP_HIDDEN | PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_pointer_funcs(prop, None, Some("rna_AnimData_tmpact_set"), None, Some("rna_Action_id_poll"));
    brna.def_property_ui_text(prop, "Tweak Mode Action Storage", "Storage to temporarily hold the main action while in tweak mode");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA_ACTCHANGE, Some("rna_AnimData_dependency_update"));
    prop = brna.def_property(srna, "action_slot_handle_tweak_storage", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("tmp_slot_handle"));
    brna.def_property_flag(prop, PROP_HIDDEN | PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Tweak Mode Action Slot Storage", "Storage to temporarily hold the main action slot while in tweak mode");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA_ACTCHANGE, Some("rna_AnimData_dependency_update"));
    prop = brna.def_property(srna, "drivers", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("drivers"), None);
    brna.def_property_struct_type(prop, "FCurve");
    brna.def_property_ui_text(prop, "Drivers", "The Drivers/Expressions for this data-block");
    brna.define_lib_overridable(false);
    rna_api_animdata_drivers(brna, prop);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "use_nla", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), ADT_NLA_EVAL_OFF as i64);
    brna.def_property_ui_text(prop, "NLA Evaluation Enabled", "NLA stack is evaluated when evaluating this block");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA, Some("rna_AnimData_update"));
    prop = brna.def_property(srna, "use_tweak_mode", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ADT_NLA_EDIT_ON as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_AnimData_tweakmode_set"));
    brna.def_property_ui_text(prop, "Use NLA Tweak Mode", "Whether to enable or disable tweak mode in NLA");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA, Some("rna_AnimData_update"));
    brna.def_property_override_funcs(prop, None, None, Some("rna_AnimData_tweakmode_override_apply"));
    prop = brna.def_property(srna, "use_pin", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ADT_CURVES_ALWAYS_VISIBLE as i64);
    brna.def_property_ui_text(prop, "Pin in Graph Editor", "");
    brna.def_property_update(prop, NC_ANIMATION | ND_ANIMCHAN | NA_EDITED, None);
    prop = brna.def_property(srna, "action_slot_handle", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("slot_handle"));
    brna.def_property_int_funcs(prop, None, Some("rna_AnimData_action_slot_handle_set"), None);
    brna.def_property_ui_text(prop, "Action Slot Handle", "A number that identifies which sub-set of the Action is considered to be for this data-block");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_override_funcs(prop, Some("rna_AnimData_slot_handle_override_diff"), None, None);
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA_ACTCHANGE, Some("rna_AnimData_dependency_update"));
    prop = brna.def_property(srna, "last_slot_identifier", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("last_slot_identifier"));
    brna.def_property_ui_text(prop, "Last Action Slot Identifier", "The identifier of the most recently assigned action slot. The slot identifies which sub-set of the Action is considered to be for this data-block, and its identifier is used to find the right slot when assigning an Action.");
    prop = brna.def_property(srna, "action_slot", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ActionSlot");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Action Slot", "The slot identifies which sub-set of the Action is considered to be for this data-block, and its name is used to find the right slot when assigning an Action");
    brna.def_property_pointer_funcs(prop, Some("rna_AnimData_action_slot_get"), Some("rna_AnimData_action_slot_set"), None, None);
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA_ACTCHANGE, Some("rna_AnimData_action_slot_update"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    prop = brna.def_property(srna, "action_suitable_slots", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "ActionSlot");
    brna.def_property_collection_funcs(prop, Some("rna_iterator_animdata_action_suitable_slots_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_dereference_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Slots", "The list of slots in this animation data-block");
    brna.define_lib_overridable(false);
    api_animdata(brna, srna);
}

pub fn def_animation(brna: &mut BlenderRna) {
    rna_def_animdata(brna);
    rna_def_keyingset(brna);
    rna_def_keyingset_path(brna);
    rna_def_keyingset_info(brna);
}
