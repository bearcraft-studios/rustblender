// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_pose_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub fn api_pose(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "apply_pose_from_action", Some("rna_Pose_apply_pose_from_action"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_NO_SELF | FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Apply the given action to this pose by evaluating it at a specific time. Only updates the pose of selected bones, or all bones if none are selected.");
    parm = brna.def_pointer(func, "action", "Action", "Action", "The Action containing the pose");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float(func, "evaluation_time", 0.0, -f32::MAX, f32::MAX, "Evaluation Time", "Time at which the given action is evaluated to obtain the pose", -f32::MAX, f32::MAX);
    func = brna.def_function(srna, "blend_pose_from_action", Some("rna_Pose_blend_pose_from_action"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_NO_SELF | FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Blend the given action into this pose by evaluating it at a specific time. Only updates the pose of selected bones, or all bones if none are selected.");
    parm = brna.def_pointer(func, "action", "Action", "Action", "The Action containing the pose");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_float(func, "blend_factor", 1.0, 0.0, 1.0, "Blend Factor", "How much the given Action affects the final pose", 0.0, 1.0);
    brna.def_float(func, "evaluation_time", 0.0, -f32::MAX, f32::MAX, "Evaluation Time", "Time at which the given action is evaluated to obtain the pose", -f32::MAX, f32::MAX);
    func = brna.def_function(srna, "backup_create", Some("rna_Pose_backup_create"));
    brna.def_function_ui_description(func, "Create a backup of the current pose. Only those bones that are animated in the Action are backed up. The object owns the backup, and each object can have only one backup at a time. When you no longer need it, it must be freed use ``backup_clear()``.");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_NO_SELF);
    parm = brna.def_pointer(func, "action", "Action", "Action", "An Action with animation data for the bones. Only the animated bones will be included in the backup.");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "backup_restore", Some("rna_Pose_backup_restore"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_NO_SELF | FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Restore the previously made pose backup. This can be called multiple times. See ``Pose.backup_create()`` for more info.");
    parm = brna.def_boolean(func, "success", false, "", "``True`` when the backup was restored, ``False`` if there was no backup to restore");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "backup_clear", Some("rna_Pose_backup_clear"));
    brna.def_function_ui_description(func, "Free a previously made pose backup. See ``Pose.backup_create()`` for more info.");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_NO_SELF);
}

pub fn api_pose_channel(brna: &mut BlenderRna, srna: StructId) {
    let mut parm: PropId;
    let mut func: FuncId;
    func = brna.def_function(srna, "evaluate_envelope", Some("rna_PoseBone_do_envelope"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Calculate bone envelope at given point");
    parm = brna.def_float_vector_xyz(func, "point", 3, NO_FLOATS, -f32::MAX, f32::MAX, "Point", "Position in 3d space to evaluate", -f32::MAX, f32::MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float(func, "factor", 0.0, -f32::MAX, f32::MAX, "Factor", "Envelope factor", -f32::MAX, f32::MAX);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "bbone_segment_index", Some("rna_PoseBone_bbone_segment_index"));
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Retrieve the index and blend factor of the B-Bone segments based on vertex position");
    parm = brna.def_float_vector_xyz(func, "point", 3, NO_FLOATS, -f32::MAX, f32::MAX, "Point", "Vertex position in armature pose space", -f32::MAX, f32::MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_property(func, "index", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(parm, "", "The index of the first segment joint affecting the point");
    brna.def_function_output(func, parm);
    parm = brna.def_property(func, "blend_next", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(parm, "", "The blend factor between the given and the following joint");
    brna.def_function_output(func, parm);
    func = brna.def_function(srna, "bbone_segment_matrix", Some("rna_PoseBone_bbone_segment_matrix"));
    brna.def_function_ui_description(func, "Retrieve the matrix of the joint between B-Bone segments if available");
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_SELF_ID);
    parm = brna.def_property(func, "matrix_return", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_multi_array(parm, 2, rna_matrix_dimsize_4x4);
    brna.def_property_ui_text(parm, "", "The resulting matrix in bone local space");
    brna.def_function_output(func, parm);
    parm = brna.def_int(func, "index", 0, 0, INT_MAX, "", "Index of the segment endpoint", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_boolean(func, "rest", false, "", "Return the rest pose matrix");
    func = brna.def_function(srna, "compute_bbone_handles", Some("rna_PoseBone_compute_bbone_handles"));
    brna.def_function_ui_description(func, "Retrieve the vectors and rolls coming from B-Bone custom handles");
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_SELF_ID);
    parm = brna.def_property(func, "handle1", PROP_FLOAT, PROP_XYZ);
    brna.def_property_array(parm, 3);
    brna.def_property_ui_text(parm, "", "The direction vector of the start handle in bone local space");
    brna.def_function_output(func, parm);
    parm = brna.def_float(func, "roll1", 0.0, -f32::MAX, f32::MAX, "", "Roll of the start handle", -f32::MAX, f32::MAX);
    brna.def_function_output(func, parm);
    parm = brna.def_property(func, "handle2", PROP_FLOAT, PROP_XYZ);
    brna.def_property_array(parm, 3);
    brna.def_property_ui_text(parm, "", "The direction vector of the end handle in bone local space");
    brna.def_function_output(func, parm);
    parm = brna.def_float(func, "roll2", 0.0, -f32::MAX, f32::MAX, "", "Roll of the end handle", -f32::MAX, f32::MAX);
    brna.def_function_output(func, parm);
    parm = brna.def_boolean(func, "rest", false, "", "Return the rest pose state");
    parm = brna.def_boolean(func, "ease", false, "", "Apply scale from ease values");
    parm = brna.def_boolean(func, "offsets", false, "", "Apply roll and curve offsets from bone properties");
}
