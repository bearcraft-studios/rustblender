// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_pose.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_color_sets_items: &[EnumPropertyItem] = &[
    item(0, "DEFAULT", 0, "Default Colors", ""),
    item(1, "THEME01", ICON_COLORSET_01_VEC, "01 - Theme Color Set", ""),
    item(2, "THEME02", ICON_COLORSET_02_VEC, "02 - Theme Color Set", ""),
    item(3, "THEME03", ICON_COLORSET_03_VEC, "03 - Theme Color Set", ""),
    item(4, "THEME04", ICON_COLORSET_04_VEC, "04 - Theme Color Set", ""),
    item(5, "THEME05", ICON_COLORSET_05_VEC, "05 - Theme Color Set", ""),
    item(6, "THEME06", ICON_COLORSET_06_VEC, "06 - Theme Color Set", ""),
    item(7, "THEME07", ICON_COLORSET_07_VEC, "07 - Theme Color Set", ""),
    item(8, "THEME08", ICON_COLORSET_08_VEC, "08 - Theme Color Set", ""),
    item(9, "THEME09", ICON_COLORSET_09_VEC, "09 - Theme Color Set", ""),
    item(10, "THEME10", ICON_COLORSET_10_VEC, "10 - Theme Color Set", ""),
    item(11, "THEME11", ICON_COLORSET_11_VEC, "11 - Theme Color Set", ""),
    item(12, "THEME12", ICON_COLORSET_12_VEC, "12 - Theme Color Set", ""),
    item(13, "THEME13", ICON_COLORSET_13_VEC, "13 - Theme Color Set", ""),
    item(14, "THEME14", ICON_COLORSET_14_VEC, "14 - Theme Color Set", ""),
    item(15, "THEME15", ICON_COLORSET_15_VEC, "15 - Theme Color Set", ""),
    item(16, "THEME16", ICON_COLORSET_16_VEC, "16 - Theme Color Set", ""),
    item(17, "THEME17", ICON_COLORSET_17_VEC, "17 - Theme Color Set", ""),
    item(18, "THEME18", ICON_COLORSET_18_VEC, "18 - Theme Color Set", ""),
    item(19, "THEME19", ICON_COLORSET_19_VEC, "19 - Theme Color Set", ""),
    item(20, "THEME20", ICON_COLORSET_20_VEC, "20 - Theme Color Set", ""),
    item(-1, "CUSTOM", 0, "Custom Color Set", ""),
];

pub fn rna_def_actionbone_group_common(brna: &mut BlenderRna, srna: StructId, update_flag: i32, update_cb: Option<&'static str>) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "color_set", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("customCol"));
    brna.def_property_enum_items(prop, rna_enum_color_sets_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_ActionGroup_colorset_set"), None);
    brna.def_property_ui_text(prop, "Color Set", "Custom color set to use");
    brna.def_property_update(prop, update_flag, update_cb);
    prop = brna.def_property(srna, "is_custom_color_set", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_ActionGroup_is_custom_colorset_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Custom Color Set", "Color set is user-defined instead of a fixed theme color set");
    prop = brna.def_property(srna, "colors", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "ThemeBoneColorSet");
    brna.def_property_pointer_sdna(prop, None, Some("cs"));
    brna.def_property_ui_text(prop, "Colors", "Copy of the colors associated with the group's color set");
    brna.def_property_update(prop, update_flag, update_cb);
}

pub(crate) static prop_iksolver_items: &[EnumPropertyItem] = &[
    item(IKSOLVER_STANDARD, "LEGACY", 0, "Standard", "Original IK solver"),
    item(IKSOLVER_ITASC, "ITASC", 0, "iTaSC", "Multi constraint, stateful IK solver"),
];

pub(crate) static prop_solver_items: &[EnumPropertyItem] = &[
    item(ITASC_SOLVER_SDLS, "SDLS", 0, "SDLS", "Selective Damped Least Square"),
    item(ITASC_SOLVER_DLS, "DLS", 0, "DLS", "Damped Least Square with Numerical Filtering"),
];

fn rna_def_pose_channel_constraints(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "PoseBoneConstraints");
    srna = brna.def_struct("PoseBoneConstraints", None);
    brna.def_struct_sdna(srna, "bPoseChannel");
    brna.def_struct_ui_text(srna, "PoseBone Constraints", "Collection of pose bone constraints");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Constraint");
    brna.def_property_pointer_funcs(prop, Some("rna_PoseChannel_active_constraint_get"), Some("rna_PoseChannel_active_constraint_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Active Constraint", "Active PoseChannel constraint");
    func = brna.def_function(srna, "new", Some("rna_PoseChannel_constraints_new"));
    brna.def_function_ui_description(func, "Add a constraint to this object");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_SELF_ID);
    parm = brna.def_pointer(func, "constraint", "Constraint", "", "New constraint");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    parm = brna.def_enum(func, "type", rna_enum_constraint_type_items, 1, "", "Constraint type to add");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_string(func, "name", None, 0, "", "Name of the new constraint. If empty, the name of the constraint type is used");
    func = brna.def_function(srna, "remove", Some("rna_PoseChannel_constraints_remove"));
    brna.def_function_ui_description(func, "Remove a constraint from this object");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "constraint", "Constraint", "", "Removed constraint");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "move", Some("rna_PoseChannel_constraints_move"));
    brna.def_function_ui_description(func, "Move a constraint to a different position");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_int(func, "from_index", -1, INT_MIN, INT_MAX, "From Index", "Index to move", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "to_index", -1, INT_MIN, INT_MAX, "To Index", "Target index", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "copy", Some("rna_PoseChannel_constraints_copy"));
    brna.def_function_ui_description(func, "Add a new constraint that is a copy of the given one");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_SELF_ID);
    parm = brna.def_pointer(func, "constraint", "Constraint", "", "Constraint to copy - may belong to a different object");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    parm = brna.def_pointer(func, "new_constraint", "Constraint", "", "New constraint");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
}

fn rna_def_pose_channel(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("PoseBone", None);
    brna.def_struct_sdna(srna, "bPoseChannel");
    brna.def_struct_ui_text(srna, "Pose Bone", "Channel defining pose data for a bone in a Pose");
    brna.def_struct_path_func(srna, Some("rna_PoseBone_path"));
    brna.def_struct_idprops_func(srna, Some("rna_PoseBone_idprops"));
    brna.def_struct_system_idprops_func(srna, Some("rna_PoseBone_system_idprops"));
    brna.def_struct_ui_icon(srna, ICON_BONE_DATA);
    prop = brna.def_property(srna, "constraints", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "Constraint");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY | PROPOVERRIDE_LIBRARY_INSERTION);
    brna.def_property_ui_text(prop, "Constraints", "Constraints that act on this pose channel");
    brna.def_property_override_funcs(prop, None, None, Some("rna_PoseChannel_constraints_override_apply"));
    rna_def_pose_channel_constraints(brna, prop);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, None, None, Some("rna_PoseChannel_name_set"));
    brna.def_property_ui_text(prop, "Name", "");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, 0, Some("rna_PoseChannel_name_update"));
    rna_def_motionpath_common(brna, srna);
    prop = brna.def_property(srna, "bone", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "Bone");
    brna.def_property_pointer_funcs(prop, Some("rna_PoseChannel_bone_get"), None, None, None);
    brna.def_property_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Bone", "Bone associated with this PoseBone");
    prop = brna.def_property(srna, "parent", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "PoseBone");
    brna.def_property_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Parent", "Parent of this pose bone");
    prop = brna.def_property(srna, "child", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "PoseBone");
    brna.def_property_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Child", "Child of this pose bone");
    prop = brna.def_property(srna, "location", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("loc"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_editable_array_func(prop, Some("rna_PoseChannel_location_editable"));
    brna.def_property_ui_text(prop, "Location", "");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_IK_update"));
    prop = brna.def_property(srna, "scale", PROP_FLOAT, PROP_XYZ);
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_editable_array_func(prop, Some("rna_PoseChannel_scale_editable"));
    brna.def_property_ui_text(prop, "Scale", "");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_IK_update"));
    prop = brna.def_property(srna, "rotation_quaternion", PROP_FLOAT, PROP_QUATERNION);
    brna.def_property_float_sdna(prop, None, Some("quat"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_editable_array_func(prop, Some("rna_PoseChannel_rotation_4d_editable"));
    brna.def_property_ui_text(prop, "Quaternion Rotation", "Rotation in Quaternions");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
    prop = brna.def_property(srna, "rotation_axis_angle", PROP_FLOAT, PROP_AXISANGLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_array(prop, 4);
    brna.def_property_float_funcs(prop, Some("rna_PoseChannel_rotation_axis_angle_get"), Some("rna_PoseChannel_rotation_axis_angle_set"), None);
    brna.def_property_editable_array_func(prop, Some("rna_PoseChannel_rotation_4d_editable"));
    brna.def_property_float_array_default(prop, rna_default_axis_angle);
    brna.def_property_ui_text(prop, "Axis-Angle Rotation", "Angle of Rotation for Axis-Angle rotation representation");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
    prop = brna.def_property(srna, "rotation_euler", PROP_FLOAT, PROP_EULER);
    brna.def_property_float_sdna(prop, None, Some("eul"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_editable_array_func(prop, Some("rna_PoseChannel_rotation_euler_editable"));
    brna.def_property_ui_text(prop, "Euler Rotation", "Rotation in Eulers");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 100.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
    prop = brna.def_property(srna, "rotation_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("rotmode"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_enum_items(prop, rna_enum_object_rotation_mode_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_PoseChannel_rotation_mode_set"), None);
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_ui_text(prop, "Rotation Mode", "The kind of rotation to apply, values from other rotation modes are not used");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
    let mut func: FuncId = brna.def_function(srna, "convert_rotation_mode", Some("rna_PoseChannel_convert_rotation_mode"));
    brna.def_function_ui_description(func, "Changes the rotation mode and converts all actions used by that bone to match that new mode");
    brna.def_function_flag(func, FUNC_USE_CONTEXT | FUNC_USE_SELF_ID);
    let mut parm: PropId = brna.def_enum(func, "rotation_mode", rna_enum_object_rotation_mode_items, ROT_MODE_XYZ, "Rotation Mode", "The rotation mode to change to");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_boolean(func, "bake", false, "Bake", "Insert a key on every frame to ensure interpolation is preserved");
    rna_def_bone_curved_common(brna, srna, true, false);
    prop = brna.def_property(srna, "bbone_custom_handle_start", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("bbone_prev"));
    brna.def_property_struct_type(prop, "PoseBone");
    brna.def_property_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "B-Bone Start Handle", "Bone that serves as the start handle for the B-Bone curve");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_dependency_update"));
    prop = brna.def_property(srna, "bbone_custom_handle_end", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("bbone_next"));
    brna.def_property_struct_type(prop, "PoseBone");
    brna.def_property_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "B-Bone End Handle", "Bone that serves as the end handle for the B-Bone curve");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_dependency_update"));
    prop = brna.def_property(srna, "matrix_channel", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_float_sdna(prop, None, Some("chan_mat"));
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x4);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Channel Matrix", "4×4 matrix of the bone's location/rotation/scale channels (including animation and drivers) and the effect of bone constraints");
    prop = brna.def_property(srna, "matrix_basis", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x4);
    brna.def_property_ui_text(prop, "Basis Matrix", "Alternative access to location/scale/rotation relative to the parent and own rest bone");
    brna.def_property_float_funcs(prop, Some("rna_PoseChannel_matrix_basis_get"), Some("rna_PoseChannel_matrix_basis_set"), None);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
    prop = brna.def_property(srna, "matrix", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_float_sdna(prop, None, Some("pose_mat"));
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x4);
    brna.def_property_float_funcs(prop, None, Some("rna_PoseChannel_matrix_set"), None);
    brna.def_property_ui_text(prop, "Pose Matrix", "Final 4×4 matrix after constraints and drivers are applied, in the armature object space");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
    prop = brna.def_property(srna, "head", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("pose_head"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Pose Head Position", "Location of head of the channel's bone");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    prop = brna.def_property(srna, "tail", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("pose_tail"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Pose Tail Position", "Location of tail of the channel's bone");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    prop = brna.def_property(srna, "length", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_funcs(prop, Some("rna_PoseChannel_length_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Length", "Length of the bone");
    prop = brna.def_property(srna, "is_in_ik_chain", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_PoseChannel_has_ik_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "Has IK", "Is part of an IK chain");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_IK_update"));
    prop = brna.def_property(srna, "lock_ik_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ikflag"), BONE_IK_NO_XDOF as i64);
    brna.def_property_ui_icon(prop, ICON_UNLOCKED, 1);
    brna.def_property_ui_text(prop, "IK X Lock", "Disallow movement around the X axis");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_IK_update"));
    prop = brna.def_property(srna, "lock_ik_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ikflag"), BONE_IK_NO_YDOF as i64);
    brna.def_property_ui_icon(prop, ICON_UNLOCKED, 1);
    brna.def_property_ui_text(prop, "IK Y Lock", "Disallow movement around the Y axis");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_IK_update"));
    prop = brna.def_property(srna, "lock_ik_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ikflag"), BONE_IK_NO_ZDOF as i64);
    brna.def_property_ui_icon(prop, ICON_UNLOCKED, 1);
    brna.def_property_ui_text(prop, "IK Z Lock", "Disallow movement around the Z axis");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_IK_update"));
    prop = brna.def_property(srna, "use_ik_limit_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ikflag"), BONE_IK_XLIMIT as i64);
    brna.def_property_ui_text(prop, "IK X Limit", "Limit movement around the X axis");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_IK_update"));
    prop = brna.def_property(srna, "use_ik_limit_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ikflag"), BONE_IK_YLIMIT as i64);
    brna.def_property_ui_text(prop, "IK Y Limit", "Limit movement around the Y axis");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_IK_update"));
    prop = brna.def_property(srna, "use_ik_limit_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ikflag"), BONE_IK_ZLIMIT as i64);
    brna.def_property_ui_text(prop, "IK Z Limit", "Limit movement around the Z axis");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_IK_update"));
    prop = brna.def_property(srna, "use_ik_rotation_control", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ikflag"), BONE_IK_ROTCTL as i64);
    brna.def_property_ui_text(prop, "IK Rotation Control", "Apply channel rotation as IK constraint");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_IK_update"));
    prop = brna.def_property(srna, "use_ik_linear_control", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ikflag"), BONE_IK_LINCTL as i64);
    brna.def_property_ui_text(prop, "IK Linear Control", "Apply channel size as IK constraint if stretching is enabled");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_IK_update"));
    prop = brna.def_property(srna, "ik_min_x", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("limitmin[0]"));
    brna.def_property_range(prop, -3.141592653589793, 0.0);
    brna.def_property_float_default(prop, -3.141592653589793);
    brna.def_property_ui_text(prop, "IK X Minimum", "Minimum angles for IK Limit");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_IK_update"));
    prop = brna.def_property(srna, "ik_max_x", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("limitmax[0]"));
    brna.def_property_range(prop, 0.0, M_PI);
    brna.def_property_float_default(prop, M_PI as f32);
    brna.def_property_ui_text(prop, "IK X Maximum", "Maximum angles for IK Limit");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_IK_update"));
    prop = brna.def_property(srna, "ik_min_y", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("limitmin[1]"));
    brna.def_property_range(prop, -3.141592653589793, 0.0);
    brna.def_property_float_default(prop, -3.141592653589793);
    brna.def_property_ui_text(prop, "IK Y Minimum", "Minimum angles for IK Limit");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_IK_update"));
    prop = brna.def_property(srna, "ik_max_y", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("limitmax[1]"));
    brna.def_property_range(prop, 0.0, M_PI);
    brna.def_property_float_default(prop, M_PI as f32);
    brna.def_property_ui_text(prop, "IK Y Maximum", "Maximum angles for IK Limit");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_IK_update"));
    prop = brna.def_property(srna, "ik_min_z", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("limitmin[2]"));
    brna.def_property_range(prop, -3.141592653589793, 0.0);
    brna.def_property_float_default(prop, -3.141592653589793);
    brna.def_property_ui_text(prop, "IK Z Minimum", "Minimum angles for IK Limit");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_IK_update"));
    prop = brna.def_property(srna, "ik_max_z", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("limitmax[2]"));
    brna.def_property_range(prop, 0.0, M_PI);
    brna.def_property_float_default(prop, M_PI as f32);
    brna.def_property_ui_text(prop, "IK Z Maximum", "Maximum angles for IK Limit");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_IK_update"));
    prop = brna.def_property(srna, "ik_stiffness_x", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("stiffness[0]"));
    brna.def_property_range(prop, 0.0, 0.99);
    brna.def_property_ui_text(prop, "IK X Stiffness", "IK stiffness around the X axis");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_IK_update"));
    prop = brna.def_property(srna, "ik_stiffness_y", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("stiffness[1]"));
    brna.def_property_range(prop, 0.0, 0.99);
    brna.def_property_ui_text(prop, "IK Y Stiffness", "IK stiffness around the Y axis");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_IK_update"));
    prop = brna.def_property(srna, "ik_stiffness_z", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("stiffness[2]"));
    brna.def_property_range(prop, 0.0, 0.99);
    brna.def_property_ui_text(prop, "IK Z Stiffness", "IK stiffness around the Z axis");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_IK_update"));
    prop = brna.def_property(srna, "ik_stretch", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("ikstretch"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "IK Stretch", "Allow scaling of the bone for IK");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_IK_update"));
    prop = brna.def_property(srna, "ik_rotation_weight", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("ikrotweight"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "IK Rotation Weight", "Weight of rotation constraint for IK");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
    prop = brna.def_property(srna, "ik_linear_weight", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("iklinweight"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "IK Lin Weight", "Weight of scale constraint for IK");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
    prop = brna.def_property(srna, "custom_shape", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("custom"));
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Custom Object", "Object that defines custom display shape for this bone");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_pointer_funcs(prop, None, Some("rna_Pose_custom_shape_set"), None, Some("rna_Pose_custom_shape_object_poll"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_dependency_update"));
    prop = brna.def_property(srna, "custom_shape_scale_xyz", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("custom_scale_xyz"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_ui_text(prop, "Custom Shape Scale", "Adjust the size of the custom shape");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
    prop = brna.def_property(srna, "custom_shape_translation", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("custom_translation"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_ui_text(prop, "Custom Shape Translation", "Adjust the location of the custom shape");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
    prop = brna.def_property(srna, "custom_shape_rotation_euler", PROP_FLOAT, PROP_EULER);
    brna.def_property_float_sdna(prop, None, Some("custom_rotation_euler"));
    brna.def_property_ui_text(prop, "Custom Shape Rotation", "Adjust the rotation of the custom shape");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 100.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
    prop = brna.def_property(srna, "use_transform_at_custom_shape", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), POSE_TRANSFORM_AT_CUSTOM_TX as i64);
    brna.def_property_ui_text(prop, "Affect Gizmo", "The location and orientation of the Custom Shape Transform bone will be used for transform gizmos and for other transform operators in the 3D Viewport. When disabled, the 3D Viewport will still use the actual bone transform for these, even when the custom bone shape transform is overridden.");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
    prop = brna.def_property(srna, "use_transform_around_custom_shape", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), POSE_TRANSFORM_AROUND_CUSTOM_TX as i64);
    brna.def_property_ui_text(prop, "Use As Pivot", "Transform the bone as if it was a child of the Custom Shape Transform bone. This can be useful when combining shape-key and armature deformations.");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
    prop = brna.def_property(srna, "use_custom_shape_bone_size", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("drawflag"), PCHAN_DRAW_NO_CUSTOM_BONE_SIZE as i64);
    brna.def_property_ui_text(prop, "Scale to Bone Length", "Scale the custom object by the bone length");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
    prop = brna.def_property(srna, "hide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_boolean_sdna(prop, None, Some("drawflag"), PCHAN_DRAW_HIDDEN as i64);
    brna.def_property_ui_text(prop, "Hide", "Bone is not visible except for Edit Mode");
    brna.def_property_ui_icon(prop, ICON_RESTRICT_VIEW_OFF, -1);
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_PoseBone_visibility_update"));
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), POSE_SELECTED as i64);
    brna.def_property_ui_text(prop, "Select", "Bone is selected in Pose Mode");
    brna.def_property_ui_icon(prop, ICON_RESTRICT_VIEW_OFF, -1);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Pose_select_update"));
    prop = brna.def_property(srna, "custom_shape_transform", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("custom_tx"));
    brna.def_property_struct_type(prop, "PoseBone");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_PTR_NO_OWNERSHIP);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "Custom Shape Transform", "Bone that defines the display transform of this custom shape");
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_pointer_funcs(prop, None, Some("rna_PoseChannel_custom_shape_transform_set"), None, None);
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
    prop = brna.def_property(srna, "custom_shape_wire_width", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("custom_shape_wire_width"));
    brna.def_property_ui_text(prop, "Wire Width", "Adjust the line thickness of custom shapes");
    brna.def_property_range(prop, 1.0, 16.0);
    brna.def_property_ui_range(prop, 1.0, 10.0, 1.0, 2);
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
    prop = brna.def_property(srna, "color", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "BoneColor");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_property(srna, "lock_location", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_bitset_array_sdna(prop, None, Some("protectflag"), OB_LOCK_LOCX as i64, 3);
    brna.def_property_ui_text(prop, "Lock Location", "Lock editing of location when transforming");
    brna.def_property_ui_icon(prop, ICON_UNLOCKED, 1);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
    prop = brna.def_property(srna, "lock_rotation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_bitset_array_sdna(prop, None, Some("protectflag"), OB_LOCK_ROTX as i64, 3);
    brna.def_property_ui_text(prop, "Lock Rotation", "Lock editing of rotation when transforming");
    brna.def_property_ui_icon(prop, ICON_UNLOCKED, 1);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
    prop = brna.def_property(srna, "lock_rotation_w", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("protectflag"), OB_LOCK_ROTW as i64);
    brna.def_property_ui_text(prop, "Lock Rotation (4D Angle)", "Lock editing of 'angle' component of four-component rotations when transforming");
    brna.def_property_ui_icon(prop, ICON_UNLOCKED, 1);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
    prop = brna.def_property(srna, "lock_rotations_4d", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("protectflag"), OB_LOCK_ROT4D as i64);
    brna.def_property_ui_text(prop, "Lock Rotations (4D)", "Lock editing of four component rotations by components (instead of as Eulers)");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
    prop = brna.def_property(srna, "lock_scale", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_bitset_array_sdna(prop, None, Some("protectflag"), OB_LOCK_SCALEX as i64, 3);
    brna.def_property_ui_text(prop, "Lock Scale", "Lock editing of scale when transforming");
    brna.def_property_ui_icon(prop, ICON_UNLOCKED, 1);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_editable_func(prop, Some("rna_PoseChannel_proxy_editable"));
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
    api_pose_channel(brna, srna);
}

fn rna_def_pose_itasc(brna: &mut BlenderRna) {
    static prop_itasc_mode_items: &[EnumPropertyItem] = &[
        item(0, "ANIMATION", 0, "Animation", "Stateless solver computing pose starting from current action and non-IK constraints"),
        item(ITASC_SIMULATION, "SIMULATION", 0, "Simulation", "State-full solver running in real-time context and ignoring actions and non-IK constraints"),
    ];
    static prop_itasc_reiteration_items: &[EnumPropertyItem] = &[
        item(0, "NEVER", 0, "Never", "The solver does not reiterate, not even on first frame (starts from rest pose)"),
        item(ITASC_INITIAL_REITERATION, "INITIAL", 0, "Initial", "The solver reiterates (converges) on the first frame but not on subsequent frame"),
        item(ITASC_INITIAL_REITERATION | ITASC_REITERATION, "ALWAYS", 0, "Always", "The solver reiterates (converges) on all frames"),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Itasc", Some("IKParam"));
    brna.def_struct_sdna(srna, "bItasc");
    brna.def_struct_ui_text(srna, "bItasc", "Parameters for the iTaSC IK solver");
    prop = brna.def_property(srna, "precision", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("precision"));
    brna.def_property_range(prop, 0.0, 0.1);
    brna.def_property_ui_text(prop, "Precision", "Precision of convergence in case of reiteration");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Itasc_update"));
    prop = brna.def_property(srna, "iterations", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("numiter"));
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_ui_text(prop, "Iterations", "Maximum number of iterations for convergence in case of reiteration");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Itasc_update"));
    prop = brna.def_property(srna, "step_count", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("numstep"));
    brna.def_property_range(prop, 1.0, 50.0);
    brna.def_property_ui_text(prop, "Num Steps", "Divide the frame interval into this many steps");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Itasc_update"));
    prop = brna.def_property(srna, "translate_root_bones", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ITASC_TRANSLATE_ROOT_BONES as i64);
    brna.def_property_ui_text(prop, "Translate Roots", "Translate root (i.e. parentless) bones to the armature origin");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Itasc_update"));
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, prop_itasc_mode_items);
    brna.def_property_ui_text(prop, "Mode", "");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Itasc_update_rebuild"));
    prop = brna.def_property(srna, "reiteration_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, prop_itasc_reiteration_items);
    brna.def_property_ui_text(prop, "Reiteration", "Defines if the solver is allowed to reiterate (converge until precision is met) on none, first or all frames");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Itasc_update"));
    prop = brna.def_property(srna, "use_auto_step", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ITASC_AUTO_STEP as i64);
    brna.def_property_ui_text(prop, "Auto Step", "Automatically determine the optimal number of steps for best performance/accuracy trade off");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Itasc_update"));
    prop = brna.def_property(srna, "step_min", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("minstep"));
    brna.def_property_range(prop, 0.0, 0.1);
    brna.def_property_ui_text(prop, "Min Step", "Lower bound for timestep in second in case of automatic substeps");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Itasc_update"));
    prop = brna.def_property(srna, "step_max", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("maxstep"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Max Step", "Higher bound for timestep in second in case of automatic substeps");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Itasc_update"));
    prop = brna.def_property(srna, "feedback", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("feedback"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Feedback", "Feedback coefficient for error correction, average response time is 1/feedback");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Itasc_update"));
    prop = brna.def_property(srna, "velocity_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("maxvel"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Max Velocity", "Maximum joint velocity in radians/second");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Itasc_update"));
    prop = brna.def_property(srna, "solver", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("solver"));
    brna.def_property_enum_items(prop, prop_solver_items);
    brna.def_property_ui_text(prop, "Solver", "Solving method selection: automatic damping or manual damping");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Itasc_update_rebuild"));
    prop = brna.def_property(srna, "damping_max", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("dampmax"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Damp", "Maximum damping coefficient when singular value is nearly 0 (higher values produce results with more stability, less reactivity)");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Itasc_update"));
    prop = brna.def_property(srna, "damping_epsilon", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("dampeps"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Epsilon", "Singular value under which damping is progressively applied (higher values produce results with more stability, less reactivity)");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Itasc_update"));
}

fn rna_def_pose_ikparam(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("IKParam", None);
    brna.def_struct_sdna(srna, "bIKParam");
    brna.def_struct_ui_text(srna, "IKParam", "Base type for IK solver parameters");
    brna.def_struct_refine_func(srna, Some("rna_IKParam_refine"));
    prop = brna.def_property(srna, "ik_solver", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("iksolver"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, prop_iksolver_items);
    brna.def_property_ui_text(prop, "IK Solver", "IK solver for which these parameters are defined");
}

fn rna_def_pose(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Pose", None);
    brna.def_struct_sdna(srna, "bPose");
    brna.def_struct_ui_text(srna, "Pose", "A collection of pose channels, including settings for animating bones");
    prop = brna.def_property(srna, "bones", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("chanbase"), None);
    brna.def_property_struct_type(prop, "PoseBone");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Pose Bones", "Individual pose bones for the armature");
    brna.def_property_collection_funcs(prop, None, None, None, None, None, None, Some("rna_PoseBones_lookup_string"), None);
    prop = brna.def_property(srna, "ik_solver", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("iksolver"));
    brna.def_property_enum_funcs(prop, None, Some("rna_Pose_ik_solver_set"), None);
    brna.def_property_enum_items(prop, prop_iksolver_items);
    brna.def_property_ui_text(prop, "IK Solver", "Selection of IK solver for IK chain");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_ik_solver_update"));
    prop = brna.def_property(srna, "ik_param", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "IKParam");
    brna.def_property_pointer_funcs(prop, Some("rna_Pose_ikparam_get"), None, Some("rna_Pose_ikparam_typef"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "IK Param", "Parameters for IK solver");
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "use_mirror_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), POSE_MIRROR_EDIT as i64);
    brna.def_property_ui_text(prop, "X-Axis Mirror", "Apply changes to matching bone on opposite side of X-Axis");
    brna.def_struct_path_func(srna, Some("rna_Pose_path"));
    brna.def_property_update(prop, 0, Some("rna_Pose_update"));
    brna.def_property_flag(prop, PROP_LIB_EXCEPTION);
    prop = brna.def_property(srna, "use_mirror_relative", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), POSE_MIRROR_RELATIVE as i64);
    brna.def_property_ui_text(prop, "Relative Mirror", "Apply relative transformations in X-mirror mode (not supported with Auto IK)");
    brna.def_struct_path_func(srna, Some("rna_Pose_path"));
    brna.def_property_update(prop, 0, Some("rna_Pose_update"));
    brna.def_property_flag(prop, PROP_LIB_EXCEPTION);
    prop = brna.def_property(srna, "use_auto_ik", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), POSE_AUTO_IK as i64);
    brna.def_property_ui_text(prop, "Auto IK", "Add temporary IK constraints while grabbing bones in Pose Mode");
    brna.def_struct_path_func(srna, Some("rna_Pose_path"));
    brna.def_property_update(prop, 0, Some("rna_Pose_update"));
    brna.def_property_flag(prop, PROP_LIB_EXCEPTION);
    brna.define_lib_overridable(false);
    rna_def_animviz_common(brna, srna);
    api_pose(brna, srna);
}

pub fn def_pose(brna: &mut BlenderRna) {
    rna_def_pose(brna);
    rna_def_pose_channel(brna);
    rna_def_pose_ikparam(brna);
    rna_def_pose_itasc(brna);
}
