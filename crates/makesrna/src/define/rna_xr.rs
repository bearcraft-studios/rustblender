// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_xr.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub(crate) static rna_enum_xr_action_types: &[EnumPropertyItem] = &[
    item(XR_FLOAT_INPUT, "FLOAT", 0, "Float", "Float action, representing either a digital or analog button"),
    item(XR_VECTOR2F_INPUT, "VECTOR2D", 0, "Vector2D", "2D float vector action, representing a thumbstick or trackpad"),
    item(XR_POSE_INPUT, "POSE", 0, "Pose", "3D pose action, representing a controller's location and rotation"),
    item(XR_VIBRATION_OUTPUT, "VIBRATION", 0, "Vibration", "Haptic vibration output action, to be applied with a duration, frequency, and amplitude"),
];

pub(crate) static rna_enum_xr_op_flags: &[EnumPropertyItem] = &[
    item(XR_OP_PRESS, "PRESS", 0, "Press", "Execute operator on button press (non-modal operators only)"),
    item(XR_OP_RELEASE, "RELEASE", 0, "Release", "Execute operator on button release (non-modal operators only)"),
    item(XR_OP_MODAL, "MODAL", 0, "Modal", "Use modal execution (modal operators only)"),
];

pub(crate) static rna_enum_xr_haptic_flags: &[EnumPropertyItem] = &[
    item(XR_HAPTIC_PRESS, "PRESS", 0, "Press", "Apply haptics on button press"),
    item(XR_HAPTIC_RELEASE, "RELEASE", 0, "Release", "Apply haptics on button release"),
    item(XR_HAPTIC_PRESS | XR_HAPTIC_RELEASE, "PRESS_RELEASE", 0, "Press Release", "Apply haptics on button press and release"),
    item(XR_HAPTIC_REPEAT, "REPEAT", 0, "Repeat", "Apply haptics repeatedly for the duration of the button press"),
];

pub(crate) static rna_enum_xr_axis0_flags: &[EnumPropertyItem] = &[
    item(0, "ANY", 0, "Any", "Use any axis region for operator execution"),
    item(XR_AXIS0_POS, "POSITIVE", 0, "Positive", "Use positive axis region only for operator execution"),
    item(XR_AXIS0_NEG, "NEGATIVE", 0, "Negative", "Use negative axis region only for operator execution"),
];

pub(crate) static rna_enum_xr_axis1_flags: &[EnumPropertyItem] = &[
    item(0, "ANY", 0, "Any", "Use any axis region for operator execution"),
    item(XR_AXIS1_POS, "POSITIVE", 0, "Positive", "Use positive axis region only for operator execution"),
    item(XR_AXIS1_NEG, "NEGATIVE", 0, "Negative", "Use negative axis region only for operator execution"),
];

fn rna_def_xr_component_paths(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "XrComponentPaths");
    srna = brna.def_struct("XrComponentPaths", None);
    brna.def_struct_sdna(srna, "XrActionMapBinding");
    brna.def_struct_ui_text(srna, "XR Component Paths", "Collection of OpenXR component paths");
    func = brna.def_function(srna, "new", Some("rna_XrComponentPath_new"));
    parm = brna.def_string(func, "path", None, XR_MAX_COMPONENT_PATH_LENGTH, "Path", "OpenXR component path");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "component_path", "XrComponentPath", "Component Path", "Added component path");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_XrComponentPath_remove"));
    parm = brna.def_pointer(func, "component_path", "XrComponentPath", "Component Path", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "find", Some("rna_XrComponentPath_find"));
    parm = brna.def_string(func, "path", None, XR_MAX_COMPONENT_PATH_LENGTH, "Path", "OpenXR component path");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "component_path", "XrComponentPath", "Component Path", "The component path with the given path");
    brna.def_function_return(func, parm);
}

fn rna_def_xr_actionmap_bindings(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "XrActionMapBindings");
    srna = brna.def_struct("XrActionMapBindings", None);
    brna.def_struct_sdna(srna, "XrActionMapItem");
    brna.def_struct_ui_text(srna, "XR Action Map Bindings", "Collection of XR action map bindings");
    func = brna.def_function(srna, "new", Some("rna_XrActionMapBinding_new"));
    parm = brna.def_string(func, "name", None, MAX_NAME, "Name of the action map binding", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_boolean(func, "replace_existing", true, "Replace Existing", "Replace any existing binding with the same name");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "binding", "XrActionMapBinding", "Binding", "Added action map binding");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "new_from_binding", Some("rna_XrActionMapBinding_new_from_binding"));
    parm = brna.def_pointer(func, "binding", "XrActionMapBinding", "Binding", "Binding to use as a reference");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "result", "XrActionMapBinding", "Binding", "Added action map binding");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_XrActionMapBinding_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "binding", "XrActionMapBinding", "Binding", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "find", Some("rna_XrActionMapBinding_find"));
    parm = brna.def_string(func, "name", None, MAX_NAME, "Name", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "binding", "XrActionMapBinding", "Binding", "The action map binding with the given name");
    brna.def_function_return(func, parm);
}

fn rna_def_xr_user_paths(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "XrUserPaths");
    srna = brna.def_struct("XrUserPaths", None);
    brna.def_struct_sdna(srna, "XrActionMapItem");
    brna.def_struct_ui_text(srna, "XR User Paths", "Collection of OpenXR user paths");
    func = brna.def_function(srna, "new", Some("rna_XrUserPath_new"));
    parm = brna.def_string(func, "path", None, XR_MAX_USER_PATH_LENGTH, "Path", "OpenXR user path");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "user_path", "XrUserPath", "User Path", "Added user path");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_XrUserPath_remove"));
    parm = brna.def_pointer(func, "user_path", "XrUserPath", "User Path", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "find", Some("rna_XrUserPath_find"));
    parm = brna.def_string(func, "path", None, XR_MAX_USER_PATH_LENGTH, "Path", "OpenXR user path");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "user_path", "XrUserPath", "User Path", "The user path with the given path");
    brna.def_function_return(func, parm);
}

fn rna_def_xr_actionmap_items(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "XrActionMapItems");
    srna = brna.def_struct("XrActionMapItems", None);
    brna.def_struct_sdna(srna, "XrActionMap");
    brna.def_struct_ui_text(srna, "XR Action Map Items", "Collection of XR action map items");
    func = brna.def_function(srna, "new", Some("rna_XrActionMapItem_new"));
    parm = brna.def_string(func, "name", None, MAX_NAME, "Name of the action map item", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_boolean(func, "replace_existing", true, "Replace Existing", "Replace any existing item with the same name");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "item", "XrActionMapItem", "Item", "Added action map item");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "new_from_item", Some("rna_XrActionMapItem_new_from_item"));
    parm = brna.def_pointer(func, "item", "XrActionMapItem", "Item", "Item to use as a reference");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "result", "XrActionMapItem", "Item", "Added action map item");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_XrActionMapItem_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "item", "XrActionMapItem", "Item", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "find", Some("rna_XrActionMapItem_find"));
    parm = brna.def_string(func, "name", None, MAX_NAME, "Name", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "item", "XrActionMapItem", "Item", "The action map item with the given name");
    brna.def_function_return(func, parm);
}

fn rna_def_xr_actionmaps(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "XrActionMaps");
    srna = brna.def_struct("XrActionMaps", None);
    brna.def_struct_ui_text(srna, "XR Action Maps", "Collection of XR action maps");
    func = brna.def_function(srna, "new", Some("rna_XrActionMap_new"));
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_pointer(func, "xr_session_state", "XrSessionState", "XR Session State", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_string(func, "name", None, MAX_NAME, "Name", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_boolean(func, "replace_existing", true, "Replace Existing", "Replace any existing actionmap with the same name");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "actionmap", "XrActionMap", "Action Map", "Added action map");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "new_from_actionmap", Some("rna_XrActionMap_new_from_actionmap"));
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_pointer(func, "xr_session_state", "XrSessionState", "XR Session State", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_pointer(func, "actionmap", "XrActionMap", "Action Map", "Action map to use as a reference");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "result", "XrActionMap", "Action Map", "Added action map");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_XrActionMap_remove"));
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "xr_session_state", "XrSessionState", "XR Session State", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_pointer(func, "actionmap", "XrActionMap", "Action Map", "Removed action map");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "find", Some("rna_XrActionMap_find"));
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_pointer(func, "xr_session_state", "XrSessionState", "XR Session State", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_string(func, "name", None, MAX_NAME, "Name", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "actionmap", "XrActionMap", "Action Map", "The action map with the given name");
    brna.def_function_return(func, parm);
}

fn rna_def_xr_actionmap(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("XrActionMap", None);
    brna.def_struct_sdna(srna, "XrActionMap");
    brna.def_struct_ui_text(srna, "XR Action Map", "");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "Name of the action map");
    brna.def_property_update(prop, 0, Some("rna_XrActionMap_name_update"));
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "actionmap_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("items"), None);
    brna.def_property_struct_type(prop, "XrActionMapItem");
    brna.def_property_collection_funcs(prop, Some("rna_XrActionMap_items_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), Some("rna_XrActionMap_items_length"), None, None, None);
    brna.def_property_ui_text(prop, "Items", "Items in the action map, mapping an XR event to an operator, pose, or haptic output");
    rna_def_xr_actionmap_items(brna, prop);
    prop = brna.def_property(srna, "selected_item", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("selitem"));
    brna.def_property_ui_text(prop, "Selected Item", "");
    srna = brna.def_struct("XrUserPath", None);
    brna.def_struct_sdna(srna, "XrUserPath");
    brna.def_struct_ui_text(srna, "XR User Path", "");
    prop = brna.def_property(srna, "path", PROP_STRING, PROP_NONE);
    brna.def_property_string_maxlength(prop, XR_MAX_USER_PATH_LENGTH);
    brna.def_property_ui_text(prop, "Path", "OpenXR user path");
    srna = brna.def_struct("XrActionMapItem", None);
    brna.def_struct_sdna(srna, "XrActionMapItem");
    brna.def_struct_ui_text(srna, "XR Action Map Item", "");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "Name of the action map item");
    brna.def_property_update(prop, 0, Some("rna_XrActionMapItem_name_update"));
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_xr_action_types);
    brna.def_property_ui_text(prop, "Type", "Action type");
    brna.def_property_update(prop, 0, Some("rna_XrActionMapItem_update"));
    prop = brna.def_property(srna, "user_paths", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "XrUserPath");
    brna.def_property_collection_funcs(prop, Some("rna_XrActionMapItem_user_paths_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), Some("rna_XrActionMapItem_user_paths_length"), None, None, None);
    brna.def_property_ui_text(prop, "User Paths", "OpenXR user paths");
    rna_def_xr_user_paths(brna, prop);
    prop = brna.def_property(srna, "op", PROP_STRING, PROP_NONE);
    brna.def_property_string_maxlength(prop, OP_MAX_TYPENAME);
    brna.def_property_ui_text(prop, "Operator", "Identifier of operator to call on action event");
    brna.def_property_update(prop, 0, Some("rna_XrActionMapItem_update"));
    prop = brna.def_property(srna, "op_name", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Operator Name", "Name of operator (translated) to call on action event");
    brna.def_property_string_funcs(prop, Some("rna_XrActionMapItem_op_name_get"), Some("rna_XrActionMapItem_op_name_length"), None);
    prop = brna.def_property(srna, "op_properties", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "OperatorProperties");
    brna.def_property_pointer_funcs(prop, Some("rna_XrActionMapItem_op_properties_get"), None, None, None);
    brna.def_property_ui_text(prop, "Operator Properties", "Properties to set when the operator is called");
    brna.def_property_update(prop, 0, Some("rna_XrActionMapItem_update"));
    prop = brna.def_property(srna, "op_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("op_flag"));
    brna.def_property_enum_items(prop, rna_enum_xr_op_flags);
    brna.def_property_ui_text(prop, "Operator Mode", "Operator execution mode");
    prop = brna.def_property(srna, "bimanual", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_XrActionMapItem_bimanual_get"), Some("rna_XrActionMapItem_bimanual_set"));
    brna.def_property_ui_text(prop, "Bimanual", "The action depends on the states/poses of both user paths");
    prop = brna.def_property(srna, "pose_is_controller_grip", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_XrActionMapItem_pose_is_controller_grip_get"), Some("rna_XrActionMapItem_pose_is_controller_grip_set"));
    brna.def_property_ui_text(prop, "Is Controller Grip", "The action poses will be used for the VR controller grips");
    prop = brna.def_property(srna, "pose_is_controller_aim", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_XrActionMapItem_pose_is_controller_aim_get"), Some("rna_XrActionMapItem_pose_is_controller_aim_set"));
    brna.def_property_ui_text(prop, "Is Controller Aim", "The action poses will be used for the VR controller aims");
    prop = brna.def_property(srna, "haptic_name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Haptic Name", "Name of the haptic action to apply when executing this action");
    prop = brna.def_property(srna, "haptic_match_user_paths", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_XrActionMapItem_haptic_match_user_paths_get"), Some("rna_XrActionMapItem_haptic_match_user_paths_set"));
    brna.def_property_ui_text(prop, "Haptic Match User Paths", "Apply haptics to the same user paths for the haptic action and this action");
    prop = brna.def_property(srna, "haptic_duration", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Haptic Duration", "Haptic duration in seconds. 0.0 is the minimum supported duration.");
    prop = brna.def_property(srna, "haptic_frequency", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Haptic Frequency", "Frequency of the haptic vibration in hertz. 0.0 specifies the OpenXR runtime's default frequency.");
    prop = brna.def_property(srna, "haptic_amplitude", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Haptic Amplitude", "Intensity of the haptic vibration, ranging from 0.0 to 1.0");
    prop = brna.def_property(srna, "haptic_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_xr_haptic_flags);
    brna.def_property_enum_funcs(prop, Some("rna_XrActionMapItem_haptic_mode_get"), Some("rna_XrActionMapItem_haptic_mode_set"), None);
    brna.def_property_ui_text(prop, "Haptic mode", "Haptic application mode");
    prop = brna.def_property(srna, "bindings", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "XrActionMapBinding");
    brna.def_property_collection_funcs(prop, Some("rna_XrActionMapItem_bindings_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), Some("rna_XrActionMapItem_bindings_length"), None, None, None);
    brna.def_property_ui_text(prop, "Bindings", "Bindings for the action map item, mapping the action to an XR input");
    rna_def_xr_actionmap_bindings(brna, prop);
    prop = brna.def_property(srna, "selected_binding", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("selbinding"));
    brna.def_property_ui_text(prop, "Selected Binding", "Currently selected binding");
    srna = brna.def_struct("XrComponentPath", None);
    brna.def_struct_sdna(srna, "XrComponentPath");
    brna.def_struct_ui_text(srna, "XR Component Path", "");
    prop = brna.def_property(srna, "path", PROP_STRING, PROP_NONE);
    brna.def_property_string_maxlength(prop, XR_MAX_COMPONENT_PATH_LENGTH);
    brna.def_property_ui_text(prop, "Path", "OpenXR component path");
    srna = brna.def_struct("XrActionMapBinding", None);
    brna.def_struct_sdna(srna, "XrActionMapBinding");
    brna.def_struct_ui_text(srna, "XR Action Map Binding", "Binding in an XR action map item");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "Name of the action map binding");
    brna.def_property_update(prop, 0, Some("rna_XrActionMapBinding_name_update"));
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "profile", PROP_STRING, PROP_NONE);
    brna.def_property_string_maxlength(prop, 256);
    brna.def_property_ui_text(prop, "Profile", "OpenXR interaction profile path");
    prop = brna.def_property(srna, "component_paths", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "XrComponentPath");
    brna.def_property_collection_funcs(prop, Some("rna_XrActionMapBinding_component_paths_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), Some("rna_XrActionMapBinding_component_paths_length"), None, None, None);
    brna.def_property_ui_text(prop, "Component Paths", "OpenXR component paths");
    rna_def_xr_component_paths(brna, prop);
    prop = brna.def_property(srna, "threshold", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("float_threshold"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Threshold", "Input threshold for button/axis actions");
    prop = brna.def_property(srna, "axis0_region", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_xr_axis0_flags);
    brna.def_property_enum_funcs(prop, Some("rna_XrActionMapBinding_axis0_region_get"), Some("rna_XrActionMapBinding_axis0_region_set"), None);
    brna.def_property_ui_text(prop, "Axis 0 Region", "Action execution region for the first input axis");
    prop = brna.def_property(srna, "axis1_region", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_xr_axis1_flags);
    brna.def_property_enum_funcs(prop, Some("rna_XrActionMapBinding_axis1_region_get"), Some("rna_XrActionMapBinding_axis1_region_set"), None);
    brna.def_property_ui_text(prop, "Axis 1 Region", "Action execution region for the second input axis");
    prop = brna.def_property(srna, "pose_location", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_ui_text(prop, "Pose Location Offset", "");
    prop = brna.def_property(srna, "pose_rotation", PROP_FLOAT, PROP_EULER);
    brna.def_property_ui_text(prop, "Pose Rotation Offset", "");
}

fn rna_def_xr_session_settings(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static base_pose_types: &[EnumPropertyItem] = &[
        item(XR_BASE_POSE_SCENE_CAMERA, "SCENE_CAMERA", 0, "Scene Camera", "Follow the active scene camera to define the VR view's base pose"),
        item(XR_BASE_POSE_OBJECT, "OBJECT", 0, "Object", "Follow the transformation of an object to define the VR view's base pose"),
        item(XR_BASE_POSE_CUSTOM, "CUSTOM", 0, "Custom", "Follow a custom transformation to define the VR view's base pose"),
    ];
    static controller_draw_styles: &[EnumPropertyItem] = &[
        item(XR_CONTROLLER_DRAW_DARK, "DARK", 0, "Dark", "Draw dark controller"),
        item(XR_CONTROLLER_DRAW_LIGHT, "LIGHT", 0, "Light", "Draw light controller"),
        item(XR_CONTROLLER_DRAW_DARK_RAY, "DARK_RAY", 0, "Dark + Ray", "Draw dark controller with aiming axis ray"),
        item(XR_CONTROLLER_DRAW_LIGHT_RAY, "LIGHT_RAY", 0, "Light + Ray", "Draw light controller with aiming axis ray"),
    ];
    static viewfinder_hands: &[EnumPropertyItem] = &[
        item(XR_VIEWFINDER_HAND_LEFT, "LEFT", 0, "Left", "Place the viewfinder on the left hand controller"),
        item(XR_VIEWFINDER_HAND_RIGHT, "RIGHT", 0, "Right", "Place the viewfinder on the right hand controller"),
    ];
    srna = brna.def_struct("XrSessionSettings", None);
    brna.def_struct_ui_text(srna, "XR Session Settings", "");
    prop = brna.def_property(srna, "shading", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Shading Settings", "");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "base_pose_type", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, base_pose_types);
    brna.def_property_ui_text(prop, "Base Pose Type", "Define where the location and rotation for the VR view come from, to which translation and rotation deltas from the VR headset will be applied to");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "base_pose_object", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Base Pose Object", "Object to take the location and rotation to which translation and rotation deltas from the VR headset will be applied to");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "base_pose_location", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_ui_text(prop, "Base Pose Location", "Coordinates to apply translation deltas from the VR headset to");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "base_pose_angle", PROP_FLOAT, PROP_AXISANGLE);
    brna.def_property_ui_text(prop, "Base Pose Angle", "Rotation angle around the Z-Axis to apply the rotation deltas from the VR headset to");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "base_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Base Scale", "Uniform base pose scale to apply to VR view");
    brna.def_property_range(prop, 1e-6, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, FLT_MAX, 10.0, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "show_floor", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("draw_flags"), V3D_OFSDRAW_SHOW_GRIDFLOOR as i64);
    brna.def_property_ui_text(prop, "Display Grid Floor", "Show the ground plane grid");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "show_passthrough", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("draw_flags"), V3D_OFSDRAW_XR_SHOW_PASSTHROUGH as i64);
    brna.def_property_ui_text(prop, "Show Passthrough", "Show the passthrough view");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "show_annotation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("draw_flags"), V3D_OFSDRAW_SHOW_ANNOTATION as i64);
    brna.def_property_ui_text(prop, "Show Annotation", "Show annotations for this view");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "show_selection", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("draw_flags"), V3D_OFSDRAW_SHOW_SELECTION as i64);
    brna.def_property_ui_text(prop, "Show Selection", "Show selection outlines");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "show_controllers", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("draw_flags"), V3D_OFSDRAW_XR_SHOW_CONTROLLERS as i64);
    brna.def_property_ui_text(prop, "Show Controllers", "Show VR controllers (requires VR actions for controller poses)");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "show_custom_overlays", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("draw_flags"), V3D_OFSDRAW_XR_SHOW_CUSTOM_OVERLAYS as i64);
    brna.def_property_ui_text(prop, "Show Custom Overlays", "Show custom VR overlays");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "show_object_extras", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("draw_flags"), V3D_OFSDRAW_SHOW_OBJECT_EXTRAS as i64);
    brna.def_property_ui_text(prop, "Show Object Extras", "Show object extras, including empties, lights, and cameras");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "controller_draw_style", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, controller_draw_styles);
    brna.def_property_ui_text(prop, "Controller Draw Style", "Style to use when drawing VR controllers");
    brna.def_property_translation_context(prop, Some("Color"));
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "viewfinder_enabled", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Viewfinder Enabled", "Enable the Location Scouting Viewfinder");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "viewfinder_hand", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_default(prop, XR_VIEWFINDER_HAND_LEFT);
    brna.def_property_enum_items(prop, viewfinder_hands);
    brna.def_property_ui_text(prop, "Viewfinder Hand", "Hand on which to place the Location Scouting Viewfinder");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "viewfinder_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, -3.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, 3.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Viewfinder Scale", "Location Scouting Viewfinder size scale");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "viewfinder_crosshair_enabled", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Viewfinder Crosshair Enabled", "Enable the Viewfinder Crosshair");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "viewfinder_passepartout_overscan", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Viewfinder Passepartout Overscan", "Border size of the Viewfinder Passepartout overlay");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "viewfinder_passepartout_opacity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Viewfinder Passepartout Opacity", "Opacity of the darkened Viewfinder Passepartout overlay");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "clip_start", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 1e-6, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, FLT_MAX, 10.0, 3);
    brna.def_property_ui_text(prop, "Clip Start", "VR viewport near clipping distance");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "clip_end", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 1e-6, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, FLT_MAX, 1000.0, 3);
    brna.def_property_ui_text(prop, "Clip End", "VR viewport far clipping distance");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "fly_speed", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 1e-6, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, FLT_MAX, 50.0, 3);
    brna.def_property_ui_text(prop, "Fly Speed", "Fly speed in meters per second");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "view_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "View Scale", "Scaling factor applied to the VR view for fine adjustments. Modifying this value will keep the viewer at the same world relative position");
    brna.def_property_range(prop, 1e-6, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, 100.0, 0.1, 4);
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "use_positional_tracking", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_XrSessionSettings_use_positional_tracking_get"), Some("rna_XrSessionSettings_use_positional_tracking_set"));
    brna.def_property_ui_text(prop, "Positional Tracking", "Allow VR headsets to affect the location in virtual space, in addition to the rotation");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "use_absolute_tracking", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_XrSessionSettings_use_absolute_tracking_get"), Some("rna_XrSessionSettings_use_absolute_tracking_set"));
    brna.def_property_ui_text(prop, "Absolute Tracking", "Allow the VR tracking origin to be defined independently of the headset location");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    rna_def_object_type_visibility_flags_common(brna, srna, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "icon_from_show_object_viewport", PROP_INT, PROP_NONE);
    brna.def_property_int_funcs(prop, Some("rna_XrSessionSettings_icon_from_show_object_viewport_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Visibility Icon", "");
}

fn rna_def_xr_session_state(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    let mut prop: PropId;
    srna = brna.def_struct("XrSessionState", None);
    brna.def_struct_ui_text(srna, "Session State", "Runtime state information about the VR session");
    prop = brna.def_pointer(srna, "viewfinder", "XrViewfinderState", "Viewfinder", "Viewfinder State");
    brna.def_property_pointer_funcs(prop, Some("rna_XrSessionState_viewfinder_get"), None, None, None);
    func = brna.def_function(srna, "is_running", Some("rna_XrSessionState_is_running"));
    brna.def_function_ui_description(func, "Query if the VR session is currently running");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_boolean(func, "result", false, "Result", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "reset_to_base_pose", Some("rna_XrSessionState_reset_to_base_pose"));
    brna.def_function_ui_description(func, "Force resetting of position and rotation deltas");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "action_set_create", Some("rna_XrSessionState_action_set_create"));
    brna.def_function_ui_description(func, "Create a VR action set");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "actionmap", "XrActionMap", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_boolean(func, "result", false, "Result", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "action_create", Some("rna_XrSessionState_action_create"));
    brna.def_function_ui_description(func, "Create a VR action");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "actionmap", "XrActionMap", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "actionmap_item", "XrActionMapItem", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_boolean(func, "result", false, "Result", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "action_binding_create", Some("rna_XrSessionState_action_binding_create"));
    brna.def_function_ui_description(func, "Create a VR action binding");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "actionmap", "XrActionMap", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "actionmap_item", "XrActionMapItem", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "actionmap_binding", "XrActionMapBinding", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_boolean(func, "result", false, "Result", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "active_action_set_set", Some("rna_XrSessionState_active_action_set_set"));
    brna.def_function_ui_description(func, "Set the active VR action set");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_string(func, "action_set", None, MAX_NAME, "Action Set", "Action set name");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_boolean(func, "result", false, "Result", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "controller_pose_actions_set", Some("rna_XrSessionState_controller_pose_actions_set"));
    brna.def_function_ui_description(func, "Set the actions that determine the VR controller poses");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_string(func, "action_set", None, MAX_NAME, "Action Set", "Action set name");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_string(func, "grip_action", None, MAX_NAME, "Grip Action", "Name of the action representing the controller grips");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_string(func, "aim_action", None, MAX_NAME, "Aim Action", "Name of the action representing the controller aims");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_boolean(func, "result", false, "Result", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "action_state_get", Some("rna_XrSessionState_action_state_get"));
    brna.def_function_ui_description(func, "Get the current state of a VR action");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_string(func, "action_set_name", None, MAX_NAME, "Action Set", "Action set name");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_string(func, "action_name", None, MAX_NAME, "Action", "Action name");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_string(func, "user_path", None, XR_MAX_USER_PATH_LENGTH, "User Path", "OpenXR user path");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_float_array(func, "state", 2, NO_FLOATS, -f32::MAX, f32::MAX, "Action State", "Current state of the VR action. Second float value is only set for 2D vector type actions.", -f32::MAX, f32::MAX);
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_OUTPUT);
    func = brna.def_function(srna, "haptic_action_apply", Some("rna_XrSessionState_haptic_action_apply"));
    brna.def_function_ui_description(func, "Apply a VR haptic action");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_string(func, "action_set_name", None, MAX_NAME, "Action Set", "Action set name");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_string(func, "action_name", None, MAX_NAME, "Action", "Action name");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_string(func, "user_path", None, XR_MAX_USER_PATH_LENGTH, "User Path", "Optional OpenXR user path. If not set, the action will be applied to all paths.");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_float(func, "duration", 0.0, 0.0, f32::MAX, "Duration", "Haptic duration in seconds. 0.0 is the minimum supported duration.", 0.0, f32::MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float(func, "frequency", 0.0, 0.0, f32::MAX, "Frequency", "Frequency of the haptic vibration in hertz. 0.0 specifies the OpenXR runtime's default frequency.", 0.0, f32::MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float(func, "amplitude", 1.0, 0.0, 1.0, "Amplitude", "Haptic amplitude, ranging from 0.0 to 1.0", 0.0, 1.0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_boolean(func, "result", false, "Result", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "haptic_action_stop", Some("rna_XrSessionState_haptic_action_stop"));
    brna.def_function_ui_description(func, "Stop a VR haptic action");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_string(func, "action_set_name", None, MAX_NAME, "Action Set", "Action set name");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_string(func, "action_name", None, MAX_NAME, "Action", "Action name");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_string(func, "user_path", None, XR_MAX_USER_PATH_LENGTH, "User Path", "Optional OpenXR user path. If not set, the action will be stopped for all paths.");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "controller_grip_location_get", Some("rna_XrSessionState_controller_grip_location_get"));
    brna.def_function_ui_description(func, "Get the last known controller grip location in world space");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_int(func, "index", 0, 0, 255, "Index", "Controller index", 0, 255);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float_translation(func, "location", 3, NO_FLOATS, -f32::MAX, f32::MAX, "Location", "Controller grip location", -f32::MAX, f32::MAX);
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_OUTPUT);
    func = brna.def_function(srna, "controller_grip_rotation_get", Some("rna_XrSessionState_controller_grip_rotation_get"));
    brna.def_function_ui_description(func, "Get the last known controller grip rotation (quaternion) in world space");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_int(func, "index", 0, 0, 255, "Index", "Controller index", 0, 255);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float_vector(func, "rotation", 4, NO_FLOATS, -f32::MAX, f32::MAX, "Rotation", "Controller grip quaternion rotation", -f32::MAX, f32::MAX);
    brna.prop_mut(parm).subtype = PROP_QUATERNION;
    brna.def_property_ui_range(parm, -FLT_MAX, FLT_MAX, 1.0, 5);
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_OUTPUT);
    func = brna.def_function(srna, "controller_aim_location_get", Some("rna_XrSessionState_controller_aim_location_get"));
    brna.def_function_ui_description(func, "Get the last known controller aim location in world space");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_int(func, "index", 0, 0, 255, "Index", "Controller index", 0, 255);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float_translation(func, "location", 3, NO_FLOATS, -f32::MAX, f32::MAX, "Location", "Controller aim location", -f32::MAX, f32::MAX);
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_OUTPUT);
    func = brna.def_function(srna, "controller_aim_rotation_get", Some("rna_XrSessionState_controller_aim_rotation_get"));
    brna.def_function_ui_description(func, "Get the last known controller aim rotation (quaternion) in world space");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_int(func, "index", 0, 0, 255, "Index", "Controller index", 0, 255);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float_vector(func, "rotation", 4, NO_FLOATS, -f32::MAX, f32::MAX, "Rotation", "Controller aim quaternion rotation", -f32::MAX, f32::MAX);
    brna.prop_mut(parm).subtype = PROP_QUATERNION;
    brna.def_property_ui_range(parm, -FLT_MAX, FLT_MAX, 1.0, 5);
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_OUTPUT);
    prop = brna.def_property(srna, "viewer_pose_location", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_float_funcs(prop, Some("rna_XrSessionState_viewer_pose_location_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Viewer Pose Location", "Last known location of the viewer pose (center between the eyes) in world space");
    prop = brna.def_property(srna, "viewer_pose_rotation", PROP_FLOAT, PROP_QUATERNION);
    brna.def_property_array(prop, 4);
    brna.def_property_float_funcs(prop, Some("rna_XrSessionState_viewer_pose_rotation_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Viewer Pose Rotation", "Last known rotation of the viewer pose (center between the eyes) in world space");
    prop = brna.def_property(srna, "navigation_location", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_float_funcs(prop, Some("rna_XrSessionState_nav_location_get"), Some("rna_XrSessionState_nav_location_set"), None);
    brna.def_property_ui_text(prop, "Navigation Location", "Location offset to apply to base pose when determining viewer location");
    prop = brna.def_property(srna, "navigation_rotation", PROP_FLOAT, PROP_QUATERNION);
    brna.def_property_array(prop, 4);
    brna.def_property_float_funcs(prop, Some("rna_XrSessionState_nav_rotation_get"), Some("rna_XrSessionState_nav_rotation_set"), None);
    brna.def_property_ui_text(prop, "Navigation Rotation", "Rotation offset to apply to base pose when determining viewer rotation");
    prop = brna.def_property(srna, "navigation_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_funcs(prop, Some("rna_XrSessionState_nav_scale_get"), Some("rna_XrSessionState_nav_scale_set"), None);
    brna.def_property_ui_text(prop, "Navigation Scale", "Navigation scale multiplier applied when determining viewer scale");
    prop = brna.def_property(srna, "viewer_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_funcs(prop, Some("rna_XrSessionState_viewer_scale_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Viewer Scale", "Viewer XR scale factor, computed from the navigation scale, view scale session setting, and active scene unit scale");
    prop = brna.def_property(srna, "actionmaps", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "XrActionMap");
    brna.def_property_collection_funcs(prop, Some("rna_XrSessionState_actionmaps_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), Some("rna_XrSessionState_actionmaps_length"), None, None, None);
    brna.def_property_ui_text(prop, "XR Action Maps", "");
    rna_def_xr_actionmaps(brna, prop);
    prop = brna.def_property(srna, "active_actionmap", PROP_INT, PROP_NONE);
    brna.def_property_int_funcs(prop, Some("rna_XrSessionState_active_actionmap_get"), Some("rna_XrSessionState_active_actionmap_set"), None);
    brna.def_property_ui_text(prop, "Active Action Map", "");
    prop = brna.def_property(srna, "selected_actionmap", PROP_INT, PROP_NONE);
    brna.def_property_int_funcs(prop, Some("rna_XrSessionState_selected_actionmap_get"), Some("rna_XrSessionState_selected_actionmap_set"), None);
    brna.def_property_ui_text(prop, "Selected Action Map", "");
}

fn rna_def_xr_session_state_viewfinder(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    let mut prop: PropId;
    static viewfinder_modes: &[EnumPropertyItem] = &[
        item(XR_VIEWFINDER_MODE_LIVE, "LIVE", ICON_RESTRICT_RENDER_OFF, "Live Mode", "Capture a shot using the viewfinder"),
        item(XR_VIEWFINDER_MODE_PLAYBACK, "PLAYBACK", ICON_IMAGE_DATA, "Playback Mode", "Preview and playback captured shots in the viewfinder"),
        item(XR_VIEWFINDER_MODE_CONFIRM, "CONFIRM", ICON_CHECKMARK, "Confirmation Mode", "Confirm user action"),
    ];
    static viewfinder_live_actions: &[EnumPropertyItem] = &[
        item_opt(XR_VIEWFINDER_ACTION_LIVE_LENS, "LENS", ICON_VIEW_ZOOM, Some("Focal Length Control"), None),
        item_opt(XR_VIEWFINDER_ACTION_LIVE_DOF, "DOF", ICON_COMMUNITY, Some("Toggle Depth of Field"), None),
        item_opt(XR_VIEWFINDER_ACTION_LIVE_FOCUS, "FOCUS", ICON_PIVOT_BOUNDBOX, Some("Set Focus Point"), None),
        item_opt(XR_VIEWFINDER_ACTION_LIVE_APERTURE, "APERTURE", ICON_PROP_CON, Some("Aperture Control"), None),
    ];
    static viewfinder_playback_actions: &[EnumPropertyItem] = &[
        item_opt(XR_VIEWFINDER_ACTION_PB_BROWSE, "BROWSE", ICON_RENDERLAYERS, Some("Browse Captured Shots"), None),
        item_opt(XR_VIEWFINDER_ACTION_PB_PREVIEW, "PREVIEW", ICON_OUTLINER_OB_CAMERA, Some("Preview Active Shot in Space"), None),
        item_opt(XR_VIEWFINDER_ACTION_PB_DELETE, "DELETE", ICON_TRASH, Some("Delete Active Shot"), None),
    ];
    static viewfinder_confirm_actions: &[EnumPropertyItem] = &[
        item_opt(XR_VIEWFINDER_ACTION_CF_CANCEL, "CANCEL", ICON_X, Some("Cancel"), None),
        item_opt(XR_VIEWFINDER_ACTION_CF_CONFIRM, "CONFIRM", ICON_CHECKMARK, Some("Confirm"), None),
    ];
    srna = brna.def_struct("XrViewfinderState", None);
    brna.def_struct_ui_text(srna, "Viewfinder State", "Runtime state information about the VR Location Scouting Viewfinder");
    prop = brna.def_property(srna, "location", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_float_funcs(prop, Some("rna_XrSessionState_viewfinder_location_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Viewfinder Location", "Last known location of the viewfinder in world space");
    prop = brna.def_property(srna, "orientation", PROP_FLOAT, PROP_QUATERNION);
    brna.def_property_array(prop, 4);
    brna.def_property_float_funcs(prop, Some("rna_XrSessionState_viewfinder_orientation_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Viewfinder Rotation", "Last known orientation of the viewfinder in world space");
    func = brna.def_function(srna, "trigger_flash", Some("rna_XrSessionState_viewfinder_trigger_flash"));
    brna.def_function_ui_description(func, "Trigger the Viewfinder flash to indicate a shot was captured");
    brna.def_function_flag(func, FUNC_SELF_AS_RNA);
    func = brna.def_function(srna, "trigger_focus_indicator", Some("rna_XrSessionState_viewfinder_trigger_focus_indicator"));
    brna.def_function_ui_description(func, "Blink the Viewfinder crosshair to indicate whether a focus action hit a target");
    brna.def_function_flag(func, FUNC_SELF_AS_RNA);
    parm = brna.def_boolean(func, "hit_success", false, "Hit success", "True to blink the success color, False to blink the miss color");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "reset_view_smoothing", Some("rna_XrSessionState_viewfinder_reset_view_smoothing"));
    brna.def_function_ui_description(func, "Reset the Viewfinder continuous view smoothing");
    brna.def_function_flag(func, FUNC_SELF_AS_RNA);
    prop = brna.def_property(srna, "capture_dof_enabled", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_XrSessionState_viewfinder_capture_dof_enabled_get"), Some("rna_XrSessionState_viewfinder_capture_dof_enabled_set"));
    brna.def_property_ui_text(prop, "Viewfinder Capture Depth of Field Enabled", "Enable viewfinder capture depth of field");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "capture_lens_focal", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_float_funcs(prop, Some("rna_XrSessionState_viewfinder_capture_lens_focal_get"), Some("rna_XrSessionState_viewfinder_capture_lens_focal_set"), None);
    brna.def_property_ui_text(prop, "Viewfinder Capture Focal Length", "Viewfinder capture focal length value in millimeters");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "capture_dof_distance", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_float_funcs(prop, Some("rna_XrSessionState_viewfinder_capture_dof_distance_get"), Some("rna_XrSessionState_viewfinder_capture_dof_distance_set"), None);
    brna.def_property_ui_text(prop, "Viewfinder Capture Focus Distance", "Viewfinder capture distance to the focus point for depth of field");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "capture_dof_fstop", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_float_funcs(prop, Some("rna_XrSessionState_viewfinder_capture_dof_fstop_get"), Some("rna_XrSessionState_viewfinder_capture_dof_fstop_set"), None);
    brna.def_property_ui_text(prop, "Viewfinder Capture F-Stop", "Viewfinder capture f-stop ratio");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "playback_show_active_capture_in_space_enabled", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_XrSessionState_viewfinder_playback_show_active_capture_in_space_enabled_get"), Some("rna_XrSessionState_viewfinder_playback_show_active_capture_in_space_enabled_set"));
    brna.def_property_ui_text(prop, "Viewfinder Playback Show Active Capture in Space Enabled", "Display active capture in space when in Viewfinder Playback mode");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "active_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_funcs(prop, Some("rna_XrSessionState_viewfinder_active_mode_get"), Some("rna_XrSessionState_viewfinder_active_mode_set"), None);
    brna.def_property_enum_items(prop, viewfinder_modes);
    brna.def_property_ui_text(prop, "Viewfinder Mode", "Active viewfinder mode, live or playback");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "active_action_live", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_funcs(prop, Some("rna_XrSessionState_viewfinder_active_action_live_get"), Some("rna_XrSessionState_viewfinder_active_action_live_set"), None);
    brna.def_property_enum_items(prop, viewfinder_live_actions);
    brna.def_property_ui_text(prop, "Viewfinder Live Action", "Active viewfinder live action");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "active_action_playback", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_funcs(prop, Some("rna_XrSessionState_viewfinder_active_action_playback_get"), Some("rna_XrSessionState_viewfinder_active_action_playback_set"), None);
    brna.def_property_enum_items(prop, viewfinder_playback_actions);
    brna.def_property_ui_text(prop, "Viewfinder Playback Action", "Active viewfinder playback action");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
    prop = brna.def_property(srna, "active_action_confirm", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_funcs(prop, Some("rna_XrSessionState_viewfinder_active_action_confirm_get"), Some("rna_XrSessionState_viewfinder_active_action_confirm_set"), None);
    brna.def_property_enum_items(prop, viewfinder_confirm_actions);
    brna.def_property_ui_text(prop, "Viewfinder Confirm Action", "Active viewfinder confirm action");
    brna.def_property_update(prop, NC_WM | ND_XR_DATA_CHANGED, None);
}

fn rna_def_xr_eventdata(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("XrEventData", None);
    brna.def_struct_ui_text(srna, "XrEventData", "XR Data for Window Manager Event");
    prop = brna.def_property(srna, "action_set", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_XrEventData_action_set_get"), Some("rna_XrEventData_action_set_length"), None);
    brna.def_property_ui_text(prop, "Action Set", "XR action set name");
    prop = brna.def_property(srna, "action", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_XrEventData_action_get"), Some("rna_XrEventData_action_length"), None);
    brna.def_property_ui_text(prop, "Action", "XR action name");
    prop = brna.def_property(srna, "user_path", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_XrEventData_user_path_get"), Some("rna_XrEventData_user_path_length"), None);
    brna.def_property_ui_text(prop, "User Path", "User path of the action. E.g. \"/user/hand/left\"");
    prop = brna.def_property(srna, "user_path_other", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_XrEventData_user_path_other_get"), Some("rna_XrEventData_user_path_other_length"), None);
    brna.def_property_ui_text(prop, "User Path Other", "Other user path, for bimanual actions. E.g. \"/user/hand/right\"");
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, rna_enum_xr_action_types);
    brna.def_property_enum_funcs(prop, Some("rna_XrEventData_type_get"), None, None);
    brna.def_property_ui_text(prop, "Type", "XR action type");
    prop = brna.def_property(srna, "state", PROP_FLOAT, PROP_NONE);
    brna.def_property_array(prop, 2);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_XrEventData_state_get"), None, None);
    brna.def_property_ui_text(prop, "State", "XR action values corresponding to type");
    prop = brna.def_property(srna, "state_other", PROP_FLOAT, PROP_NONE);
    brna.def_property_array(prop, 2);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_XrEventData_state_other_get"), None, None);
    brna.def_property_ui_text(prop, "State Other", "State of the other user path for bimanual actions");
    prop = brna.def_property(srna, "float_threshold", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_XrEventData_float_threshold_get"), None, None);
    brna.def_property_ui_text(prop, "Float Threshold", "Input threshold for float/2D vector actions");
    prop = brna.def_property(srna, "controller_location", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_XrEventData_controller_location_get"), None, None);
    brna.def_property_ui_text(prop, "Controller Location", "Location of the action's corresponding controller aim in world space");
    prop = brna.def_property(srna, "controller_rotation", PROP_FLOAT, PROP_QUATERNION);
    brna.def_property_array(prop, 4);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_XrEventData_controller_rotation_get"), None, None);
    brna.def_property_ui_text(prop, "Controller Rotation", "Rotation of the action's corresponding controller aim in world space");
    prop = brna.def_property(srna, "controller_location_other", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_XrEventData_controller_location_other_get"), None, None);
    brna.def_property_ui_text(prop, "Controller Location Other", "Controller aim location of the other user path for bimanual actions");
    prop = brna.def_property(srna, "controller_rotation_other", PROP_FLOAT, PROP_QUATERNION);
    brna.def_property_array(prop, 4);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_XrEventData_controller_rotation_other_get"), None, None);
    brna.def_property_ui_text(prop, "Controller Rotation Other", "Controller aim rotation of the other user path for bimanual actions");
    prop = brna.def_property(srna, "bimanual", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_XrEventData_bimanual_get"), None);
    brna.def_property_ui_text(prop, "Bimanual", "Whether bimanual interaction is occurring");
}

pub fn def_xr(brna: &mut BlenderRna) {
    brna.define_animate_sdna(false);
    rna_def_xr_actionmap(brna);
    rna_def_xr_session_settings(brna);
    rna_def_xr_session_state(brna);
    rna_def_xr_session_state_viewfinder(brna);
    rna_def_xr_eventdata(brna);
    brna.define_animate_sdna(true);
}
