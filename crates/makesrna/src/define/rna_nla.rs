// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_nla.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_nla_mode_blend_items: &[EnumPropertyItem] = &[
    item(NLASTRIP_MODE_REPLACE, "REPLACE", 0, "Replace", "The strip values replace the accumulated results by amount specified by influence"),
    item(NLASTRIP_MODE_COMBINE, "COMBINE", 0, "Combine", "The strip values are combined with accumulated results by appropriately using addition, multiplication, or quaternion math, based on channel type"),
    item_opt(0, "", 0, None, None),
    item(NLASTRIP_MODE_ADD, "ADD", 0, "Add", "Weighted result of strip is added to the accumulated results"),
    item(NLASTRIP_MODE_SUBTRACT, "SUBTRACT", 0, "Subtract", "Weighted result of strip is removed from the accumulated results"),
    item(NLASTRIP_MODE_MULTIPLY, "MULTIPLY", 0, "Multiply", "Weighted result of strip is multiplied with the accumulated results"),
];

pub static rna_enum_nla_mode_extend_items: &[EnumPropertyItem] = &[
    item(NLASTRIP_EXTEND_NOTHING, "NOTHING", 0, "Nothing", "Strip has no influence past its extents"),
    item(NLASTRIP_EXTEND_HOLD, "HOLD", 0, "Hold", "Hold the first frame if no previous strips in track, and always hold last frame"),
    item(NLASTRIP_EXTEND_HOLD_FORWARD, "HOLD_FORWARD", 0, "Hold Forward", "Only hold last frame"),
];

fn rna_def_strip_fcurves(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "NlaStripFCurves");
    srna = brna.def_struct("NlaStripFCurves", None);
    brna.def_struct_sdna(srna, "NlaStrip");
    brna.def_struct_ui_text(srna, "NLA-Strip F-Curves", "Collection of NLA strip F-Curves");
    func = brna.def_function(srna, "find", Some("rna_NlaStrip_fcurve_find"));
    brna.def_function_ui_description(func, "Find an F-Curve. Note that this function performs a linear scan of all F-Curves in the NLA strip.");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_string(func, "data_path", None, 0, "Data Path", "F-Curve data path");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_int(func, "index", 0, 0, INT_MAX, "Index", "Array index", 0, INT_MAX);
    parm = brna.def_pointer(func, "fcurve", "FCurve", "", "The found F-Curve, or None if it doesn't exist");
    brna.def_function_return(func, parm);
}

fn rna_def_nlastrip(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_type_items: &[EnumPropertyItem] = &[
        item(NLASTRIP_TYPE_CLIP, "CLIP", 0, "Action Clip", "NLA Strip references some Action"),
        item(NLASTRIP_TYPE_TRANSITION, "TRANSITION", 0, "Transition", "NLA Strip 'transitions' between adjacent strips"),
        item(NLASTRIP_TYPE_META, "META", 0, "Meta", "NLA Strip acts as a container for adjacent strips"),
        item(NLASTRIP_TYPE_SOUND, "SOUND", 0, "Sound Clip", "NLA Strip representing a sound event for speakers"),
    ];
    srna = brna.def_struct("NlaStrip", None);
    brna.def_struct_ui_text(srna, "NLA Strip", "A container referencing an existing Action");
    brna.def_struct_path_func(srna, Some("rna_NlaStrip_path"));
    brna.def_struct_ui_icon(srna, ICON_NLA);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "");
    brna.def_property_string_funcs(prop, None, None, Some("rna_NlaStrip_name_set"));
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA, None);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, prop_type_items);
    brna.def_property_translation_context(prop, Some("Action"));
    brna.def_property_ui_text(prop, "Type", "Type of NLA Strip");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_update"));
    prop = brna.def_property(srna, "extrapolation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("extendmode"));
    brna.def_property_enum_items(prop, rna_enum_nla_mode_extend_items);
    brna.def_property_ui_text(prop, "Extrapolation", "Action to take for gaps past the strip extents");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_update"));
    prop = brna.def_property(srna, "blend_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("blendmode"));
    brna.def_property_enum_items(prop, rna_enum_nla_mode_blend_items);
    brna.def_property_ui_text(prop, "Blending", "Method used for combining strip's result with accumulated result");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_update"));
    prop = brna.def_property(srna, "frame_start", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("start"));
    brna.def_property_float_funcs(prop, None, Some("rna_NlaStrip_start_frame_set"), None);
    brna.def_property_ui_text(prop, "Start Frame", "");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_transform_update"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    prop = brna.def_property(srna, "frame_end", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("end"));
    brna.def_property_float_funcs(prop, None, Some("rna_NlaStrip_end_frame_set"), None);
    brna.def_property_ui_text(prop, "End Frame", "");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_transform_update"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    prop = brna.def_property(srna, "frame_start_raw", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("start"));
    brna.def_property_ui_text(prop, "Start Frame (raw value)", "Same as frame_start, except that any value can be set, including ones that create an invalid state");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_transform_update"));
    prop = brna.def_property(srna, "frame_end_raw", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("end"));
    brna.def_property_ui_text(prop, "End Frame (raw value)", "Same as frame_end, except that any value can be set, including ones that create an invalid state");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_transform_update"));
    prop = brna.def_property(srna, "frame_start_ui", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("start"));
    brna.def_property_float_funcs(prop, None, Some("rna_NlaStrip_frame_start_ui_set"), None);
    brna.def_property_ui_text(prop, "Start Frame (manipulated from UI)", "Start frame of the NLA strip. Note: changing this value also updates the value of the strip's end frame. If only the start frame should be changed, see the \"frame_start\" property instead.");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_transform_update"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    prop = brna.def_property(srna, "frame_end_ui", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("end"));
    brna.def_property_float_funcs(prop, None, Some("rna_NlaStrip_frame_end_ui_set"), None);
    brna.def_property_ui_text(prop, "End Frame (manipulated from UI)", "End frame of the NLA strip. Note: changing this value also updates the value of the strip's repeats or its action's end frame. If only the end frame should be changed, see the \"frame_end\" property instead.");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_transform_update"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    prop = brna.def_property(srna, "blend_in", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("blendin"));
    brna.def_property_float_funcs(prop, None, Some("rna_NlaStrip_blend_in_set"), None);
    brna.def_property_ui_text(prop, "Blend In", "Number of frames at start of strip to fade in influence");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_update"));
    prop = brna.def_property(srna, "blend_out", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("blendout"));
    brna.def_property_float_funcs(prop, None, Some("rna_NlaStrip_blend_out_set"), None);
    brna.def_property_ui_text(prop, "Blend Out", "");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_update"));
    prop = brna.def_property(srna, "use_auto_blend", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NLASTRIP_FLAG_AUTO_BLENDS as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_NlaStrip_use_auto_blend_set"));
    brna.def_property_ui_text(prop, "Auto Blend In/Out", "Number of frames for Blending In/Out is automatically determined from overlapping strips");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_update"));
    prop = brna.def_property(srna, "action", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("act"));
    brna.def_property_pointer_funcs(prop, None, Some("rna_NlaStrip_action_set"), None, Some("rna_Action_id_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_editable_func(prop, Some("rna_NlaStrip_action_editable"));
    brna.def_property_ui_text(prop, "Action", "Action referenced by this strip");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_dependency_update"));
    prop = brna.def_property(srna, "action_slot_handle", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("action_slot_handle"));
    brna.def_property_int_funcs(prop, None, Some("rna_NlaStrip_action_slot_handle_set"), None);
    brna.def_property_ui_text(prop, "Action Slot Handle", "A number that identifies which sub-set of the Action is considered to be for this NLA strip");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_override_funcs(prop, Some("rna_NlaStrip_action_slot_handle_override_diff"), None, None);
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA_ACTCHANGE, Some("rna_NlaStrip_dependency_update"));
    prop = brna.def_property(srna, "last_slot_identifier", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("last_slot_identifier"));
    brna.def_property_ui_text(prop, "Last Action Slot Identifier", "The identifier of the most recently assigned action slot. The slot identifies which sub-set of the Action is considered to be for this strip, and its identifier is used to find the right slot when assigning an Action.");
    prop = brna.def_property(srna, "action_slot", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ActionSlot");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Action Slot", "The slot identifies which sub-set of the Action is considered to be for this strip, and its name is used to find the right slot when assigning another Action");
    brna.def_property_pointer_funcs(prop, Some("rna_NlaStrip_action_slot_get"), Some("rna_NlaStrip_action_slot_set"), None, None);
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA_ACTCHANGE, Some("rna_NlaStrip_dependency_update"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    prop = brna.def_property(srna, "action_suitable_slots", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "ActionSlot");
    brna.def_property_collection_funcs(prop, Some("rna_iterator_nlastrip_action_suitable_slots_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_dereference_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Action Slots", "The list of action slots suitable for this NLA strip");
    prop = brna.def_property(srna, "action_frame_start", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("actstart"));
    brna.def_property_float_funcs(prop, None, Some("rna_NlaStrip_action_start_frame_set"), None);
    brna.def_property_ui_text(prop, "Action Start Frame", "First frame from action to use");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_transform_update"));
    prop = brna.def_property(srna, "action_frame_end", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("actend"));
    brna.def_property_float_funcs(prop, None, Some("rna_NlaStrip_action_end_frame_set"), None);
    brna.def_property_ui_text(prop, "Action End Frame", "Last frame from action to use");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_transform_update"));
    prop = brna.def_property(srna, "repeat", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("repeat"));
    brna.def_property_float_funcs(prop, None, Some("rna_NlaStrip_repeat_set"), None);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_range(prop, 0.1, 1000.0);
    brna.def_property_ui_text(prop, "Repeat", "Number of times to repeat the action range");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_transform_update"));
    prop = brna.def_property(srna, "scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("scale"));
    brna.def_property_float_funcs(prop, None, Some("rna_NlaStrip_scale_set"), None);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_range(prop, 0.0001, 1000.0);
    brna.def_property_ui_text(prop, "Scale", "Scaling factor for action");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_transform_update"));
    prop = brna.def_property(srna, "fcurves", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("fcurves"), None);
    brna.def_property_struct_type(prop, "FCurve");
    brna.def_property_ui_text(prop, "F-Curves", "F-Curves for controlling the strip's influence and timing");
    rna_def_strip_fcurves(brna, prop);
    prop = brna.def_property(srna, "modifiers", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "FModifier");
    brna.def_property_ui_text(prop, "Modifiers", "Modifiers affecting all the F-Curves in the referenced Action");
    prop = brna.def_property(srna, "strips", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "NlaStrip");
    brna.def_property_ui_text(prop, "NLA Strips", "NLA Strips that this strip acts as a container for (if it is of type Meta)");
    prop = brna.def_property(srna, "influence", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Influence", "Amount the strip contributes to the current result");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, None);
    prop = brna.def_property(srna, "strip_time", PROP_FLOAT, PROP_TIME);
    brna.def_property_ui_text(prop, "Strip Time", "Frame of referenced Action to evaluate");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, None);
    prop = brna.def_property(srna, "use_animated_influence", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NLASTRIP_FLAG_USR_INFLUENCE as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_NlaStrip_animated_influence_set"));
    brna.def_property_ui_text(prop, "Animated Influence", "Influence setting is controlled by an F-Curve rather than automatically determined");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_update"));
    prop = brna.def_property(srna, "use_animated_time", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NLASTRIP_FLAG_USR_TIME as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_NlaStrip_animated_time_set"));
    brna.def_property_ui_text(prop, "Animated Strip Time", "Strip time is controlled by an F-Curve rather than automatically determined");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_update"));
    prop = brna.def_property(srna, "use_animated_time_cyclic", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NLASTRIP_FLAG_USR_TIME_CYCLIC as i64);
    brna.def_property_ui_text(prop, "Cyclic Strip Time", "Cycle the animated time within the action start and end");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_transform_update"));
    prop = brna.def_property(srna, "active", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NLASTRIP_FLAG_ACTIVE as i64);
    brna.def_property_ui_text(prop, "Active", "NLA Strip is active");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA, None);
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NLASTRIP_FLAG_SELECT as i64);
    brna.def_property_ui_text(prop, "Select", "NLA Strip is selected");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA, None);
    prop = brna.def_property(srna, "mute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NLASTRIP_FLAG_MUTED as i64);
    brna.def_property_ui_icon(prop, ICON_CHECKBOX_HLT, -1);
    brna.def_property_ui_text(prop, "Mute", "Disable NLA Strip evaluation");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_update"));
    prop = brna.def_property(srna, "use_reverse", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NLASTRIP_FLAG_REVERSE as i64);
    brna.def_property_ui_text(prop, "Reversed", "NLA Strip is played back in reverse order (only when timing is automatically determined)");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_update"));
    prop = brna.def_property(srna, "use_sync_length", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NLASTRIP_FLAG_SYNC_LENGTH as i64);
    brna.def_property_ui_text(prop, "Sync Action Length", "Update range of frames referenced from action after tweaking strip and its keyframes");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_update"));
    brna.define_lib_overridable(false);
}

fn rna_api_nlatrack_strips(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut parm: PropId;
    let mut func: FuncId;
    brna.def_property_srna(cprop, "NlaStrips");
    srna = brna.def_struct("NlaStrips", None);
    brna.def_struct_sdna(srna, "NlaTrack");
    brna.def_struct_ui_text(srna, "NLA Strips", "Collection of NLA Strips");
    func = brna.def_function(srna, "new", Some("rna_NlaStrip_new"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Add a new Action-Clip strip to the track");
    parm = brna.def_string(func, "name", Some("NlaStrip"), 0, "", "Name for the NLA Strip");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "start", 0, INT_MIN, INT_MAX, "Start Frame", "Start frame for this strip", INT_MIN, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "action", "Action", "", "Action to assign to this strip");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "strip", "NlaStrip", "", "New NLA Strip");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_NlaStrip_remove"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a NLA Strip");
    parm = brna.def_pointer(func, "strip", "NlaStrip", "", "NLA Strip to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_nlatrack(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("NlaTrack", None);
    brna.def_struct_ui_text(srna, "NLA Track", "An animation layer containing Actions referenced as NLA strips");
    brna.def_struct_path_func(srna, Some("rna_NlaTrack_path"));
    brna.def_struct_ui_icon(srna, ICON_NLA);
    prop = brna.def_property(srna, "strips", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "NlaStrip");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "NLA Strips", "NLA Strips on this NLA-track");
    rna_api_nlatrack_strips(brna, prop);
    prop = brna.def_boolean(srna, "is_override_data", false, "Override Track", "In a local override data, whether this NLA track comes from the linked reference data, or is local to the override");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), NLATRACK_OVERRIDELIBRARY_LOCAL as i64);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA, None);
    prop = brna.def_property(srna, "active", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NLATRACK_ACTIVE as i64);
    brna.def_property_ui_text(prop, "Active", "NLA Track is active");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA, None);
    prop = brna.def_property(srna, "is_solo", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NLATRACK_SOLO as i64);
    brna.def_property_ui_text(prop, "Solo", "NLA Track is evaluated itself (i.e. active Action and all other NLA Tracks in the same AnimData block are disabled)");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_update"));
    brna.def_property_boolean_funcs(prop, None, Some("rna_NlaTrack_solo_set"));
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NLATRACK_SELECTED as i64);
    brna.def_property_ui_text(prop, "Select", "NLA Track is selected");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA, None);
    prop = brna.def_property(srna, "mute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NLATRACK_MUTED as i64);
    brna.def_property_ui_text(prop, "Muted", "Disable NLA Track evaluation");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA | NA_EDITED, Some("rna_NlaStrip_update"));
    prop = brna.def_property(srna, "lock", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NLATRACK_PROTECTED as i64);
    brna.def_property_ui_text(prop, "Locked", "NLA Track is locked");
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA, None);
    brna.define_lib_overridable(false);
}

pub fn def_nla(brna: &mut BlenderRna) {
    rna_def_nlatrack(brna);
    rna_def_nlastrip(brna);
}
