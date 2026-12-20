// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_armature_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub fn api_armature_edit_bone(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "align_roll", Some("rna_EditBone_align_roll"));
    brna.def_function_ui_description(func, "Align the bone to a local-space roll so the Z axis points in the direction of the vector given");
    parm = brna.def_float_vector(func, "vector", 3, NO_FLOATS, -f32::MAX, f32::MAX, "Vector", "", -f32::MAX, f32::MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn api_bone(brna: &mut BlenderRna, srna: StructId) {
    let mut parm: PropId;
    let mut func: FuncId;
    func = brna.def_function(srna, "evaluate_envelope", Some("rna_Bone_do_envelope"));
    brna.def_function_ui_description(func, "Calculate bone envelope at given point");
    parm = brna.def_float_vector_xyz(func, "point", 3, NO_FLOATS, -f32::MAX, f32::MAX, "Point", "Position in 3d space to evaluate", -f32::MAX, f32::MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float(func, "factor", 0.0, -f32::MAX, f32::MAX, "Factor", "Envelope factor", -f32::MAX, f32::MAX);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "convert_local_to_pose", Some("rna_Bone_convert_local_to_pose"));
    brna.def_function_ui_description(func, "Transform a matrix from Local to Pose space (or back), taking into account options like Inherit Scale and Local Location. Unlike Object.convert_space, this uses custom rest and pose matrices provided by the caller. If the parent matrices are omitted, the bone is assumed to have no parent.");
    parm = brna.def_property(func, "matrix_return", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_multi_array(parm, 2, rna_matrix_dimsize_4x4);
    brna.def_property_ui_text(parm, "", "The transformed matrix");
    brna.def_function_output(func, parm);
    parm = brna.def_property(func, "matrix", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_multi_array(parm, 2, rna_matrix_dimsize_4x4);
    brna.def_property_ui_text(parm, "", "The matrix to transform");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_property(func, "matrix_local", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_multi_array(parm, 2, rna_matrix_dimsize_4x4);
    brna.def_property_ui_text(parm, "", "The custom rest matrix of this bone (Bone.matrix_local)");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_property(func, "parent_matrix", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_multi_array(parm, 2, rna_matrix_dimsize_4x4);
    brna.def_property_ui_text(parm, "", "The custom pose matrix of the parent bone (PoseBone.matrix)");
    parm = brna.def_property(func, "parent_matrix_local", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_multi_array(parm, 2, rna_matrix_dimsize_4x4);
    brna.def_property_ui_text(parm, "", "The custom rest matrix of the parent bone (Bone.matrix_local)");
    brna.def_boolean(func, "invert", false, "", "Convert from Pose to Local space");
    func = brna.def_function(srna, "MatrixFromAxisRoll", Some("rna_Bone_MatrixFromAxisRoll"));
    brna.def_function_ui_description(func, "Convert the axis + roll representation to a matrix");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_property(func, "axis", PROP_FLOAT, PROP_XYZ);
    brna.def_property_array(parm, 3);
    brna.def_property_ui_text(parm, "", "The main axis of the bone (tail - head)");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_property(func, "roll", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(parm, "", "The roll of the bone");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_property(func, "result_matrix", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_multi_array(parm, 2, rna_matrix_dimsize_3x3);
    brna.def_property_ui_text(parm, "", "The resulting orientation matrix");
    brna.def_function_output(func, parm);
    func = brna.def_function(srna, "AxisRollFromMatrix", Some("rna_Bone_AxisRollFromMatrix"));
    brna.def_function_ui_description(func, "Convert a rotational matrix to the axis + roll representation. Note that the resulting value of the roll may not be as expected if the matrix has shear or negative determinant.");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_property(func, "matrix", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_multi_array(parm, 2, rna_matrix_dimsize_3x3);
    brna.def_property_ui_text(parm, "", "The orientation matrix of the bone");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_property(func, "axis", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_array(parm, 3);
    brna.def_property_ui_text(parm, "", "The optional override for the axis (finds closest approximation for the matrix)");
    parm = brna.def_property(func, "result_axis", PROP_FLOAT, PROP_XYZ);
    brna.def_property_array(parm, 3);
    brna.def_property_ui_text(parm, "", "The main axis of the bone");
    brna.def_function_output(func, parm);
    parm = brna.def_property(func, "result_roll", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(parm, "", "The roll of the bone");
    brna.def_function_output(func, parm);
}

pub fn api_bonecollection(brna: &mut BlenderRna, srna: StructId) {
    let mut parm: PropId;
    let mut func: FuncId;
    func = brna.def_function(srna, "assign", Some("rna_BoneCollection_assign"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Assign the given bone to this collection");
    parm = brna.def_pointer(func, "bone", "AnyType", "", "Bone, PoseBone, or EditBone to assign to this collection");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_boolean(func, "assigned", false, "Assigned", "Whether the bone was actually assigned; will be false if the bone was already member of the collection");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "unassign", Some("rna_BoneCollection_unassign"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove the given bone from this collection");
    parm = brna.def_pointer(func, "bone", "AnyType", "", "Bone, PoseBone, or EditBone to remove from this collection");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_boolean(func, "assigned", false, "Unassigned", "Whether the bone was actually removed; will be false if the bone was not a member of the collection to begin with");
    brna.def_function_return(func, parm);
}
