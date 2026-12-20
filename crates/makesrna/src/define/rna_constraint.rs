// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_constraint.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_constraint_type_items: &[EnumPropertyItem] = &[
    item_opt(0, "", 0, Some("Motion Tracking"), None),
    item(CONSTRAINT_TYPE_CAMERASOLVER, "CAMERA_SOLVER", ICON_CON_CAMERASOLVER, "Camera Solver", ""),
    item(CONSTRAINT_TYPE_FOLLOWTRACK, "FOLLOW_TRACK", ICON_CON_FOLLOWTRACK, "Follow Track", ""),
    item(CONSTRAINT_TYPE_OBJECTSOLVER, "OBJECT_SOLVER", ICON_CON_OBJECTSOLVER, "Object Solver", ""),
    item_opt(0, "", 0, Some("Transform"), None),
    item(CONSTRAINT_TYPE_LOCLIKE, "COPY_LOCATION", ICON_CON_LOCLIKE, "Copy Location", "Copy the location of a target (with an optional offset), so that they move together"),
    item(CONSTRAINT_TYPE_ROTLIKE, "COPY_ROTATION", ICON_CON_ROTLIKE, "Copy Rotation", "Copy the rotation of a target (with an optional offset), so that they rotate together"),
    item(CONSTRAINT_TYPE_SIZELIKE, "COPY_SCALE", ICON_CON_SIZELIKE, "Copy Scale", "Copy the scale factors of a target (with an optional offset), so that they are scaled by the same amount"),
    item(CONSTRAINT_TYPE_TRANSLIKE, "COPY_TRANSFORMS", ICON_CON_TRANSLIKE, "Copy Transforms", "Copy all the transformations of a target, so that they move together"),
    item(CONSTRAINT_TYPE_DISTLIMIT, "LIMIT_DISTANCE", ICON_CON_DISTLIMIT, "Limit Distance", "Restrict movements to within a certain distance of a target (at the time of constraint evaluation only)"),
    item(CONSTRAINT_TYPE_LOCLIMIT, "LIMIT_LOCATION", ICON_CON_LOCLIMIT, "Limit Location", "Restrict movement along each axis within given ranges"),
    item(CONSTRAINT_TYPE_ROTLIMIT, "LIMIT_ROTATION", ICON_CON_ROTLIMIT, "Limit Rotation", "Restrict rotation along each axis within given ranges"),
    item(CONSTRAINT_TYPE_SIZELIMIT, "LIMIT_SCALE", ICON_CON_SIZELIMIT, "Limit Scale", "Restrict scaling along each axis with given ranges"),
    item(CONSTRAINT_TYPE_SAMEVOL, "MAINTAIN_VOLUME", ICON_CON_SAMEVOL, "Maintain Volume", "Compensate for scaling one axis by applying suitable scaling to the other two axes"),
    item(CONSTRAINT_TYPE_TRANSFORM, "TRANSFORM", ICON_CON_TRANSFORM, "Transformation", "Use one transform property from target to control another (or same) property on owner"),
    item(CONSTRAINT_TYPE_TRANSFORM_CACHE, "TRANSFORM_CACHE", ICON_CON_TRANSFORM_CACHE, "Transform Cache", "Look up the transformation matrix from an external file"),
    item_opt(0, "", 0, Some("Tracking"), None),
    item(CONSTRAINT_TYPE_CLAMPTO, "CLAMP_TO", ICON_CON_CLAMPTO, "Clamp To", "Restrict movements to lie along a curve by remapping location along curve's longest axis"),
    item(CONSTRAINT_TYPE_DAMPTRACK, "DAMPED_TRACK", ICON_CON_TRACKTO, "Damped Track", "Point towards a target by performing the smallest rotation necessary"),
    item(CONSTRAINT_TYPE_KINEMATIC, "IK", ICON_CON_KINEMATIC, "Inverse Kinematics", "Control a chain of bones by specifying the endpoint target (Bones only)"),
    item(CONSTRAINT_TYPE_LOCKTRACK, "LOCKED_TRACK", ICON_CON_LOCKTRACK, "Locked Track", "Rotate around the specified ('locked') axis to point towards a target"),
    item(CONSTRAINT_TYPE_SPLINEIK, "SPLINE_IK", ICON_CON_SPLINEIK, "Spline IK", "Align chain of bones along a curve (Bones only)"),
    item(CONSTRAINT_TYPE_STRETCHTO, "STRETCH_TO", ICON_CON_STRETCHTO, "Stretch To", "Stretch along Y-Axis to point towards a target"),
    item(CONSTRAINT_TYPE_TRACKTO, "TRACK_TO", ICON_CON_TRACKTO, "Track To", "Legacy tracking constraint prone to twisting artifacts"),
    item_opt(0, "", 0, Some("Relationship"), None),
    item(CONSTRAINT_TYPE_ACTION, "ACTION", ICON_CON_ACTION, "Action", "Use transform property of target to look up pose for owner from an Action"),
    item(CONSTRAINT_TYPE_ARMATURE, "ARMATURE", ICON_CON_ARMATURE, "Armature", "Apply weight-blended transformation from multiple bones like the Armature modifier"),
    item(CONSTRAINT_TYPE_CHILDOF, "CHILD_OF", ICON_CON_CHILDOF, "Child Of", "Make target the 'detachable' parent of owner"),
    item(CONSTRAINT_TYPE_MINMAX, "FLOOR", ICON_CON_FLOOR, "Floor", "Use position (and optionally rotation) of target to define a 'wall' or 'floor' that the owner cannot cross"),
    item(CONSTRAINT_TYPE_FOLLOWPATH, "FOLLOW_PATH", ICON_CON_FOLLOWPATH, "Follow Path", "Use to animate an object/bone following a path"),
    item(CONSTRAINT_TYPE_GEOMETRY_ATTRIBUTE, "GEOMETRY_ATTRIBUTE", ICON_CON_GEOMETRYATTRIBUTE, "Geometry Attribute", "Retrieve transform from target geometry attribute data"),
    item(CONSTRAINT_TYPE_PIVOT, "PIVOT", ICON_CON_PIVOT, "Pivot", "Change pivot point for transforms (buggy)"),
    item(CONSTRAINT_TYPE_SHRINKWRAP, "SHRINKWRAP", ICON_CON_SHRINKWRAP, "Shrinkwrap", "Restrict movements to surface of target mesh"),
];

pub(crate) static target_space_pchan_items: &[EnumPropertyItem] = &[
    item(CONSTRAINT_SPACE_WORLD, "WORLD", 0, "World Space", "The transformation of the target is evaluated relative to the world coordinate system"),
    item(CONSTRAINT_SPACE_CUSTOM, "CUSTOM", 0, "Custom Space", "The transformation of the target is evaluated relative to a custom object/bone/vertex group"),
    item_opt(0, "", 0, None, None),
    item(CONSTRAINT_SPACE_POSE, "POSE", 0, "Pose Space", "The transformation of the target is only evaluated in the Pose Space, the target armature object transformation is ignored"),
    item(CONSTRAINT_SPACE_PARLOCAL, "LOCAL_WITH_PARENT", 0, "Local With Parent", "The transformation of the target bone is evaluated relative to its rest pose local coordinate system, thus including the parent-induced transformation"),
    item(CONSTRAINT_SPACE_LOCAL, "LOCAL", 0, "Local Space", "The transformation of the target is evaluated relative to its local coordinate system"),
    item(CONSTRAINT_SPACE_OWNLOCAL, "LOCAL_OWNER_ORIENT", 0, "Local Space (Owner Orientation)", "The transformation of the target bone is evaluated relative to its local coordinate system, followed by a correction for the difference in target and owner rest pose orientations. When applied as local transform to the owner produces the same global motion as the target if the parents are still in rest pose."),
];

pub(crate) static owner_space_pchan_items: &[EnumPropertyItem] = &[
    item(CONSTRAINT_SPACE_WORLD, "WORLD", 0, "World Space", "The constraint is applied relative to the world coordinate system"),
    item(CONSTRAINT_SPACE_CUSTOM, "CUSTOM", 0, "Custom Space", "The constraint is applied in local space of a custom object/bone/vertex group"),
    item_opt(0, "", 0, None, None),
    item(CONSTRAINT_SPACE_POSE, "POSE", 0, "Pose Space", "The constraint is applied in Pose Space, the object transformation is ignored"),
    item(CONSTRAINT_SPACE_PARLOCAL, "LOCAL_WITH_PARENT", 0, "Local With Parent", "The constraint is applied relative to the rest pose local coordinate system of the bone, thus including the parent-induced transformation"),
    item(CONSTRAINT_SPACE_LOCAL, "LOCAL", 0, "Local Space", "The constraint is applied relative to the local coordinate system of the object"),
];

pub(crate) static track_axis_items: &[EnumPropertyItem] = &[
    item(TRACK_X, "TRACK_X", 0, "X", ""),
    item(TRACK_Y, "TRACK_Y", 0, "Y", ""),
    item(TRACK_Z, "TRACK_Z", 0, "Z", ""),
    item(TRACK_nX, "TRACK_NEGATIVE_X", 0, "-X", ""),
    item(TRACK_nY, "TRACK_NEGATIVE_Y", 0, "-Y", ""),
    item(TRACK_nZ, "TRACK_NEGATIVE_Z", 0, "-Z", ""),
];

pub(crate) static euler_order_items: &[EnumPropertyItem] = &[
    item(CONSTRAINT_EULER_AUTO, "AUTO", 0, "Default", "Euler using the default rotation order"),
    item(CONSTRAINT_EULER_XYZ, "XYZ", 0, "XYZ Euler", "Euler using the XYZ rotation order"),
    item(CONSTRAINT_EULER_XZY, "XZY", 0, "XZY Euler", "Euler using the XZY rotation order"),
    item(CONSTRAINT_EULER_YXZ, "YXZ", 0, "YXZ Euler", "Euler using the YXZ rotation order"),
    item(CONSTRAINT_EULER_YZX, "YZX", 0, "YZX Euler", "Euler using the YZX rotation order"),
    item(CONSTRAINT_EULER_ZXY, "ZXY", 0, "ZXY Euler", "Euler using the ZXY rotation order"),
    item(CONSTRAINT_EULER_ZYX, "ZYX", 0, "ZYX Euler", "Euler using the ZYX rotation order"),
];

pub(crate) static constraint_distance_items: &[EnumPropertyItem] = &[
    item(LIMITDIST_INSIDE, "LIMITDIST_INSIDE", 0, "Inside", "The object is constrained inside a virtual sphere around the target object, with a radius defined by the limit distance"),
    item(LIMITDIST_OUTSIDE, "LIMITDIST_OUTSIDE", 0, "Outside", "The object is constrained outside a virtual sphere around the target object, with a radius defined by the limit distance"),
    item(LIMITDIST_ONSURFACE, "LIMITDIST_ONSURFACE", 0, "On Surface", "The object is constrained on the surface of a virtual sphere around the target object, with a radius defined by the limit distance"),
];

fn rna_def_constraint_headtail_common(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "head_tail", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, Some("bConstraint"), Some("headtail"));
    brna.def_property_ui_text(prop, "Head/Tail", "Target along length of bone: Head is 0, Tail is 1");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_bbone_shape", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, Some("bConstraint"), Some("flag"), CONSTRAINT_BBONE_SHAPE as i64);
    brna.def_property_ui_text(prop, "Follow B-Bone", "Follow shape of B-Bone segments when calculating Head/Tail position");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_target_common(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "target", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("tar"));
    brna.def_property_ui_text(prop, "Target", "Target object");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "subtarget", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("subtarget"));
    brna.def_property_ui_text(prop, "Sub-Target", "Armature bone, mesh or lattice vertex group, ...");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constrainttarget(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ConstraintTarget", None);
    brna.def_struct_ui_text(srna, "Constraint Target", "Target object for multi-target constraints");
    brna.def_struct_path_func(srna, Some("rna_ConstraintTarget_path"));
    brna.def_struct_sdna(srna, "bConstraintTarget");
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "target", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("tar"));
    brna.def_property_ui_text(prop, "Target", "Target object");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_ConstraintTarget_dependency_update"));
    prop = brna.def_property(srna, "subtarget", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("subtarget"));
    brna.def_property_ui_text(prop, "Sub-Target", "Armature bone, mesh or lattice vertex group, ...");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_ConstraintTarget_dependency_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constrainttarget_bone(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ConstraintTargetBone", None);
    brna.def_struct_ui_text(srna, "Constraint Target Bone", "Target bone for multi-target constraints");
    brna.def_struct_path_func(srna, Some("rna_ConstraintTarget_path"));
    brna.def_struct_sdna(srna, "bConstraintTarget");
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "target", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("tar"));
    brna.def_property_ui_text(prop, "Target", "Target armature");
    brna.def_property_pointer_funcs(prop, None, Some("rna_ConstraintTargetBone_target_set"), None, Some("rna_Armature_object_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_ConstraintTarget_dependency_update"));
    prop = brna.def_property(srna, "subtarget", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("subtarget"));
    brna.def_property_ui_text(prop, "Sub-Target", "Target armature bone");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_ConstraintTarget_dependency_update"));
    prop = brna.def_property(srna, "weight", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("weight"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Blend Weight", "Blending weight of this bone");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_ConstraintTarget_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_childof(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ChildOfConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Child Of Constraint", "Create constraint-based parent-child relationship");
    brna.def_struct_sdna_from(srna, "bChildOfConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_CHILDOF);
    rna_def_constraint_target_common(brna, srna);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "use_location_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CHILDOF_LOCX as i64);
    brna.def_property_ui_text(prop, "Location X", "Use X Location of Parent");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_location_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CHILDOF_LOCY as i64);
    brna.def_property_ui_text(prop, "Location Y", "Use Y Location of Parent");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_location_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CHILDOF_LOCZ as i64);
    brna.def_property_ui_text(prop, "Location Z", "Use Z Location of Parent");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_rotation_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CHILDOF_ROTX as i64);
    brna.def_property_ui_text(prop, "Rotation X", "Use X Rotation of Parent");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_rotation_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CHILDOF_ROTY as i64);
    brna.def_property_ui_text(prop, "Rotation Y", "Use Y Rotation of Parent");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_rotation_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CHILDOF_ROTZ as i64);
    brna.def_property_ui_text(prop, "Rotation Z", "Use Z Rotation of Parent");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_scale_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CHILDOF_SIZEX as i64);
    brna.def_property_ui_text(prop, "Scale X", "Use X Scale of Parent");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_scale_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CHILDOF_SIZEY as i64);
    brna.def_property_ui_text(prop, "Scale Y", "Use Y Scale of Parent");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_scale_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CHILDOF_SIZEZ as i64);
    brna.def_property_ui_text(prop, "Scale Z", "Use Z Scale of Parent");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "set_inverse_pending", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CHILDOF_SET_INVERSE as i64);
    brna.def_property_ui_text(prop, "Set Inverse Pending", "Set to true to request recalculation of the inverse matrix");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "inverse_matrix", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_float_sdna(prop, None, Some("invmat"));
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x4);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Inverse Matrix", "Transformation matrix to apply before");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_childof_inverse_matrix_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_armature_deform_targets(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "ArmatureConstraintTargets");
    srna = brna.def_struct("ArmatureConstraintTargets", None);
    brna.def_struct_sdna(srna, "bConstraint");
    brna.def_struct_ui_text(srna, "Armature Deform Constraint Targets", "Collection of target bones and weights");
    brna.def_struct_ui_icon(srna, ICON_CON_ARMATURE);
    func = brna.def_function(srna, "new", Some("rna_ArmatureConstraint_target_new"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Add a new target to the constraint");
    parm = brna.def_pointer(func, "target", "ConstraintTargetBone", "", "New target bone");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_ArmatureConstraint_target_remove"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Delete target from the constraint");
    parm = brna.def_pointer(func, "target", "ConstraintTargetBone", "", "Target to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "clear", Some("rna_ArmatureConstraint_target_clear"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Delete all targets from object");
}

fn rna_def_constraint_armature_deform(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ArmatureConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Armature Constraint", "Applies transformations done by the Armature modifier");
    brna.def_struct_sdna_from(srna, "bArmatureConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_ARMATURE);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "targets", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("targets"), None);
    brna.def_property_struct_type(prop, "ConstraintTargetBone");
    brna.def_property_ui_text(prop, "Targets", "Target Bones");
    rna_def_constraint_armature_deform_targets(brna, prop);
    prop = brna.def_property(srna, "use_deform_preserve_volume", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CONSTRAINT_ARMATURE_QUATERNION as i64);
    brna.def_property_ui_text(prop, "Preserve Volume", "Deform rotation interpolation with quaternions");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_bone_envelopes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CONSTRAINT_ARMATURE_ENVELOPE as i64);
    brna.def_property_ui_text(prop, "Use Envelopes", "Multiply weights by envelope for all bones, instead of acting like Vertex Group based blending. The specified weights are still used, and only the listed bones are considered.");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_current_location", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CONSTRAINT_ARMATURE_CUR_LOCATION as i64);
    brna.def_property_ui_text(prop, "Use Current Location", "Use the current bone location for envelopes and choosing B-Bone segments instead of rest position");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_kinematic(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static constraint_ik_axisref_items: &[EnumPropertyItem] = &[
        item(0, "BONE", 0, "Bone", ""),
        item(CONSTRAINT_IK_TARGETAXIS, "TARGET", 0, "Target", ""),
    ];
    static constraint_ik_type_items: &[EnumPropertyItem] = &[
        item(CONSTRAINT_IK_COPYPOSE, "COPY_POSE", 0, "Copy Pose", ""),
        item(CONSTRAINT_IK_DISTANCE, "DISTANCE", 0, "Distance", ""),
    ];
    srna = brna.def_struct("KinematicConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Kinematic Constraint", "Inverse Kinematics");
    brna.def_struct_sdna_from(srna, "bKinematicConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_KINEMATIC);
    rna_def_constraint_target_common(brna, srna);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "iterations", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_int_default(prop, 500);
    brna.def_property_ui_text(prop, "Iterations", "Maximum number of solving iterations");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "pole_target", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("poletar"));
    brna.def_property_ui_text(prop, "Pole Target", "Object for pole rotation");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "pole_subtarget", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("polesubtarget"));
    brna.def_property_ui_text(prop, "Pole Sub-Target", "");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "pole_angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("poleangle"));
    brna.def_property_range(prop, -3.141592653589793, M_PI);
    brna.def_property_ui_range(prop, -3.141592653589793, M_PI, 10.0, 4);
    brna.def_property_ui_text(prop, "Pole Angle", "Pole rotation offset");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "weight", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.01, 1.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Weight", "For Tree-IK: Weight of position control for this target");
    prop = brna.def_property(srna, "orient_weight", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("orientweight"));
    brna.def_property_range(prop, 0.01, 1.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Orientation Weight", "For Tree-IK: Weight of orientation control for this target");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "chain_count", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("rootbone"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, 255.0);
    brna.def_property_ui_text(prop, "Chain Length", "How many bones are included in the IK effect - 0 uses all bones");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "use_tail", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CONSTRAINT_IK_TIP as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Use Tail", "Include bone's tail as last element in chain");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "reference_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, constraint_ik_axisref_items);
    brna.def_property_ui_text(prop, "Axis Reference", "Constraint axis Lock options relative to Bone or Target reference");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "use_location", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CONSTRAINT_IK_POS as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Position", "Chain follows position of target");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "lock_location_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), CONSTRAINT_IK_NO_POS_X as i64);
    brna.def_property_ui_text(prop, "Lock X Pos", "Constraint position along X axis");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "lock_location_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), CONSTRAINT_IK_NO_POS_Y as i64);
    brna.def_property_ui_text(prop, "Lock Y Pos", "Constraint position along Y axis");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "lock_location_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), CONSTRAINT_IK_NO_POS_Z as i64);
    brna.def_property_ui_text(prop, "Lock Z Pos", "Constraint position along Z axis");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "use_rotation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CONSTRAINT_IK_ROT as i64);
    brna.def_property_ui_text(prop, "Rotation", "Chain follows rotation of target");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "lock_rotation_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), CONSTRAINT_IK_NO_ROT_X as i64);
    brna.def_property_ui_text(prop, "Lock X Rotation", "Constraint rotation along X axis");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "lock_rotation_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), CONSTRAINT_IK_NO_ROT_Y as i64);
    brna.def_property_ui_text(prop, "Lock Y Rotation", "Constraint rotation along Y axis");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "lock_rotation_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), CONSTRAINT_IK_NO_ROT_Z as i64);
    brna.def_property_ui_text(prop, "Lock Z Rotation", "Constraint rotation along Z axis");
    brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "use_stretch", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CONSTRAINT_IK_STRETCH as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Stretch", "Enable IK Stretching");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "ik_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_funcs(prop, None, Some("rna_Constraint_ik_type_set"), None);
    brna.def_property_enum_items(prop, constraint_ik_type_items);
    brna.def_property_ui_text(prop, "IK Type", "");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "limit_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, constraint_distance_items);
    brna.def_property_ui_text(prop, "Limit Mode", "Distances in relation to sphere of influence to allow");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "distance", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("dist"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Distance", "Radius of limiting sphere");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_track_to(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static up_items: &[EnumPropertyItem] = &[
        item(TRACK_X, "UP_X", 0, "X", ""),
        item(TRACK_Y, "UP_Y", 0, "Y", ""),
        item(TRACK_Z, "UP_Z", 0, "Z", ""),
    ];
    srna = brna.def_struct("TrackToConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Track To Constraint", "Aim the constrained object toward the target");
    rna_def_constraint_headtail_common(brna, srna);
    brna.def_struct_sdna_from(srna, "bTrackToConstraint", Some("data"));
    rna_def_constraint_target_common(brna, srna);
    brna.def_struct_ui_icon(srna, ICON_CON_TRACKTO);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "track_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("reserved1"));
    brna.def_property_enum_items(prop, track_axis_items);
    brna.def_property_enum_default(prop, TRACK_nZ);
    brna.def_property_ui_text(prop, "Track Axis", "Axis that points to the target object");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "up_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("reserved2"));
    brna.def_property_enum_items(prop, up_items);
    brna.def_property_ui_text(prop, "Up Axis", "Axis that points upward");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_target_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), TARGET_Z_UP as i64);
    brna.def_property_ui_text(prop, "Target Z", "Target's Z axis, not World Z axis, will constrain the Up direction");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_locate_like(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("CopyLocationConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Copy Location Constraint", "Copy the location of the target");
    brna.def_struct_ui_icon(srna, ICON_CON_LOCLIKE);
    rna_def_constraint_headtail_common(brna, srna);
    brna.def_struct_sdna_from(srna, "bLocateLikeConstraint", Some("data"));
    rna_def_constraint_target_common(brna, srna);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "use_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LOCLIKE_X as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Copy X", "Copy the target's X location");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LOCLIKE_Y as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Copy Y", "Copy the target's Y location");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LOCLIKE_Z as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Copy Z", "Copy the target's Z location");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "invert_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LOCLIKE_X_INVERT as i64);
    brna.def_property_ui_text(prop, "Invert X", "Invert the X location");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "invert_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LOCLIKE_Y_INVERT as i64);
    brna.def_property_ui_text(prop, "Invert Y", "Invert the Y location");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "invert_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LOCLIKE_Z_INVERT as i64);
    brna.def_property_ui_text(prop, "Invert Z", "Invert the Z location");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_offset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LOCLIKE_OFFSET as i64);
    brna.def_property_ui_text(prop, "Offset", "Add original location into copied location");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_rotate_like(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static mix_mode_items: &[EnumPropertyItem] = &[
        item(ROTLIKE_MIX_REPLACE, "REPLACE", 0, "Replace", "Replace the original rotation with copied"),
        item(ROTLIKE_MIX_ADD, "ADD", 0, "Add", "Add euler component values together"),
        item(ROTLIKE_MIX_BEFORE, "BEFORE", 0, "Before Original", "Apply copied rotation before original, as if the constraint target is a parent"),
        item(ROTLIKE_MIX_AFTER, "AFTER", 0, "After Original", "Apply copied rotation after original, as if the constraint target is a child"),
        item(ROTLIKE_MIX_OFFSET, "OFFSET", 0, "Offset (Legacy)", "Combine rotations like the original Offset checkbox. Does not work well for multiple axis rotations."),
    ];
    srna = brna.def_struct("CopyRotationConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Copy Rotation Constraint", "Copy the rotation of the target");
    brna.def_struct_sdna_from(srna, "bRotateLikeConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_ROTLIKE);
    rna_def_constraint_target_common(brna, srna);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "use_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ROTLIKE_X as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Copy X", "Copy the target's X rotation");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ROTLIKE_Y as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Copy Y", "Copy the target's Y rotation");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ROTLIKE_Z as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Copy Z", "Copy the target's Z rotation");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "invert_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ROTLIKE_X_INVERT as i64);
    brna.def_property_ui_text(prop, "Invert X", "Invert the X rotation");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "invert_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ROTLIKE_Y_INVERT as i64);
    brna.def_property_ui_text(prop, "Invert Y", "Invert the Y rotation");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "invert_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ROTLIKE_Z_INVERT as i64);
    brna.def_property_ui_text(prop, "Invert Z", "Invert the Z rotation");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "euler_order", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("euler_order"));
    brna.def_property_enum_items(prop, euler_order_items);
    brna.def_property_ui_text(prop, "Euler Order", "Explicitly specify the euler rotation order");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "mix_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mix_mode"));
    brna.def_property_enum_items(prop, mix_mode_items);
    brna.def_property_ui_text(prop, "Mix Mode", "Specify how the copied and existing rotations are combined");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_offset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_Constraint_RotLike_use_offset_get"), Some("rna_Constraint_RotLike_use_offset_set"));
    brna.def_property_ui_text(prop, "Offset", "DEPRECATED: Add original rotation into copied rotation");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_size_like(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("CopyScaleConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Copy Scale Constraint", "Copy the scale of the target");
    brna.def_struct_sdna_from(srna, "bSizeLikeConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_SIZELIKE);
    rna_def_constraint_target_common(brna, srna);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "use_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SIZELIKE_X as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Copy X", "Copy the target's X scale");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SIZELIKE_Y as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Copy Y", "Copy the target's Y scale");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SIZELIKE_Z as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Copy Z", "Copy the target's Z scale");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "power", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("power"));
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, 3);
    brna.def_property_ui_text(prop, "Power", "Raise the target's scale to the specified power");
    brna.def_property_translation_context(prop, Some("Constraint"));
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_make_uniform", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SIZELIKE_UNIFORM as i64);
    brna.def_property_ui_text(prop, "Make Uniform", "Redistribute the copied change in volume equally between the three axes of the owner");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_offset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SIZELIKE_OFFSET as i64);
    brna.def_property_ui_text(prop, "Offset", "Combine original scale with copied scale");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_add", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SIZELIKE_MULTIPLY as i64);
    brna.def_property_ui_text(prop, "Additive", "Use addition instead of multiplication to combine scale (2.7 compatibility)");
    brna.def_property_translation_context(prop, Some("Constraint"));
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_same_volume(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static axis_items: &[EnumPropertyItem] = &[
        item(SAMEVOL_X, "SAMEVOL_X", 0, "X", ""),
        item(SAMEVOL_Y, "SAMEVOL_Y", 0, "Y", ""),
        item(SAMEVOL_Z, "SAMEVOL_Z", 0, "Z", ""),
    ];
    static mode_items: &[EnumPropertyItem] = &[
        item(SAMEVOL_STRICT, "STRICT", 0, "Strict", "Volume is strictly preserved, overriding the scaling of non-free axes"),
        item(SAMEVOL_UNIFORM, "UNIFORM", 0, "Uniform", "Volume is preserved when the object is scaled uniformly. Deviations from uniform scale on non-free axes are passed through."),
        item(SAMEVOL_SINGLE_AXIS, "SINGLE_AXIS", 0, "Single Axis", "Volume is preserved when the object is scaled only on the free axis. Non-free axis scaling is passed through."),
    ];
    srna = brna.def_struct("MaintainVolumeConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Maintain Volume Constraint", "Maintain a constant volume along a single scaling axis");
    brna.def_struct_sdna_from(srna, "bSameVolumeConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_SAMEVOL);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "free_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("free_axis"));
    brna.def_property_enum_items(prop, axis_items);
    brna.def_property_enum_default(prop, SAMEVOL_Y);
    brna.def_property_ui_text(prop, "Free Axis", "The free scaling axis of the object");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, mode_items);
    brna.def_property_ui_text(prop, "Mode", "The way the constraint treats original non-free axis scaling");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "volume", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, 100.0, 1.0, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Volume", "Volume of the bone at rest");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_transform_like(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static mix_mode_items: &[EnumPropertyItem] = &[
        item(TRANSLIKE_MIX_REPLACE, "REPLACE", 0, "Replace", "Replace the original transformation with copied"),
        item_opt(0, "", 0, None, None),
        item(TRANSLIKE_MIX_BEFORE_FULL, "BEFORE_FULL", 0, "Before Original (Full)", "Apply copied transformation before original, using simple matrix multiplication as if the constraint target is a parent in Full Inherit Scale mode. Will create shear when combining rotation and non-uniform scale."),
        item(TRANSLIKE_MIX_BEFORE, "BEFORE", 0, "Before Original (Aligned)", "Apply copied transformation before original, as if the constraint target is a parent in Aligned Inherit Scale mode. This effectively uses Full for location and Split Channels for rotation and scale."),
        item(TRANSLIKE_MIX_BEFORE_SPLIT, "BEFORE_SPLIT", 0, "Before Original (Split Channels)", "Apply copied transformation before original, handling location, rotation and scale separately, similar to a sequence of three Copy constraints"),
        item_opt(0, "", 0, None, None),
        item(TRANSLIKE_MIX_AFTER_FULL, "AFTER_FULL", 0, "After Original (Full)", "Apply copied transformation after original, using simple matrix multiplication as if the constraint target is a child in Full Inherit Scale mode. Will create shear when combining rotation and non-uniform scale."),
        item(TRANSLIKE_MIX_AFTER, "AFTER", 0, "After Original (Aligned)", "Apply copied transformation after original, as if the constraint target is a child in Aligned Inherit Scale mode. This effectively uses Full for location and Split Channels for rotation and scale."),
        item(TRANSLIKE_MIX_AFTER_SPLIT, "AFTER_SPLIT", 0, "After Original (Split Channels)", "Apply copied transformation after original, handling location, rotation and scale separately, similar to a sequence of three Copy constraints"),
    ];
    srna = brna.def_struct("CopyTransformsConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Copy Transforms Constraint", "Copy all the transforms of the target");
    rna_def_constraint_headtail_common(brna, srna);
    brna.def_struct_sdna_from(srna, "bTransLikeConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_TRANSLIKE);
    rna_def_constraint_target_common(brna, srna);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "remove_target_shear", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TRANSLIKE_REMOVE_TARGET_SHEAR as i64);
    brna.def_property_ui_text(prop, "Remove Target Shear", "Remove shear from the target transformation before combining");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "mix_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mix_mode"));
    brna.def_property_enum_items(prop, mix_mode_items);
    brna.def_property_ui_text(prop, "Mix Mode", "Specify how the copied and existing transformations are combined");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_minmax(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static minmax_items: &[EnumPropertyItem] = &[
        item(TRACK_X, "FLOOR_X", 0, "X", ""),
        item(TRACK_Y, "FLOOR_Y", 0, "Y", ""),
        item(TRACK_Z, "FLOOR_Z", 0, "Z", ""),
        item(TRACK_nX, "FLOOR_NEGATIVE_X", 0, "-X", ""),
        item(TRACK_nY, "FLOOR_NEGATIVE_Y", 0, "-Y", ""),
        item(TRACK_nZ, "FLOOR_NEGATIVE_Z", 0, "-Z", ""),
    ];
    srna = brna.def_struct("FloorConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Floor Constraint", "Use the target object for location limitation");
    brna.def_struct_sdna_from(srna, "bMinMaxConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_FLOOR);
    rna_def_constraint_target_common(brna, srna);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "floor_location", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("minmaxflag"));
    brna.def_property_enum_items(prop, minmax_items);
    brna.def_property_enum_default(prop, TRACK_Z);
    brna.def_property_ui_text(prop, "Floor Location", "Location of target that object will not pass through");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_rotation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MINMAX_USEROT as i64);
    brna.def_property_ui_text(prop, "Use Rotation", "Use the target's rotation to determine floor");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "offset", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_ui_range(prop, -100.0, 100.0, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "Offset", "Offset of floor from object origin");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_action(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static transform_channel_items: &[EnumPropertyItem] = &[
        item(20, "LOCATION_X", 0, "X Location", ""),
        item(21, "LOCATION_Y", 0, "Y Location", ""),
        item(22, "LOCATION_Z", 0, "Z Location", ""),
        item(0, "ROTATION_X", 0, "X Rotation", ""),
        item(1, "ROTATION_Y", 0, "Y Rotation", ""),
        item(2, "ROTATION_Z", 0, "Z Rotation", ""),
        item(10, "SCALE_X", 0, "X Scale", ""),
        item(11, "SCALE_Y", 0, "Y Scale", ""),
        item(12, "SCALE_Z", 0, "Z Scale", ""),
    ];
    static mix_mode_items: &[EnumPropertyItem] = &[
        item(ACTCON_MIX_REPLACE, "REPLACE", 0, "Replace", "Replace the original transformation with the action channels"),
        item_opt(0, "", 0, None, None),
        item(ACTCON_MIX_BEFORE_FULL, "BEFORE_FULL", 0, "Before Original (Full)", "Apply the action channels before the original transformation, as if applied to an imaginary parent in Full Inherit Scale mode. Will create shear when combining rotation and non-uniform scale."),
        item(ACTCON_MIX_BEFORE, "BEFORE", 0, "Before Original (Aligned)", "Apply the action channels before the original transformation, as if applied to an imaginary parent in Aligned Inherit Scale mode. This effectively uses Full for location and Split Channels for rotation and scale."),
        item(ACTCON_MIX_BEFORE_SPLIT, "BEFORE_SPLIT", 0, "Before Original (Split Channels)", "Apply the action channels before the original transformation, handling location, rotation and scale separately"),
        item_opt(0, "", 0, None, None),
        item(ACTCON_MIX_AFTER_FULL, "AFTER_FULL", 0, "After Original (Full)", "Apply the action channels after the original transformation, as if applied to an imaginary child in Full Inherit Scale mode. Will create shear when combining rotation and non-uniform scale."),
        item(ACTCON_MIX_AFTER, "AFTER", 0, "After Original (Aligned)", "Apply the action channels after the original transformation, as if applied to an imaginary child in Aligned Inherit Scale mode. This effectively uses Full for location and Split Channels for rotation and scale."),
        item(ACTCON_MIX_AFTER_SPLIT, "AFTER_SPLIT", 0, "After Original (Split Channels)", "Apply the action channels after the original transformation, handling location, rotation and scale separately"),
    ];
    srna = brna.def_struct("ActionConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Action Constraint", "Map an action to the transform axes of a bone");
    brna.def_struct_sdna_from(srna, "bActionConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_ACTION);
    rna_def_constraint_target_common(brna, srna);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "mix_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mix_mode"));
    brna.def_property_enum_items(prop, mix_mode_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_ActionConstraint_mix_mode_set"), None);
    brna.def_property_ui_text(prop, "Mix Mode", "Specify how existing transformations and the action channels are combined");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "transform_channel", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_default(prop, 20);
    brna.def_property_enum_items(prop, transform_channel_items);
    brna.def_property_ui_text(prop, "Transform Channel", "Transformation channel from the target that is used to key the Action");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "action", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("act"));
    brna.def_property_pointer_funcs(prop, None, Some("rna_ActionConstraint_action_set"), None, Some("rna_Action_id_poll"));
    brna.def_property_ui_text(prop, "Action", "The constraining action");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "action_slot_handle", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("action_slot_handle"));
    brna.def_property_int_funcs(prop, None, Some("rna_ActionConstraint_action_slot_handle_set"), None);
    brna.def_property_ui_text(prop, "Action Slot Handle", "A number that identifies which sub-set of the Action is considered to be for this Action Constraint");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_override_funcs(prop, Some("rna_ActionConstraint_action_slot_handle_override_diff"), None, None);
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA_ACTCHANGE, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "last_slot_identifier", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("last_slot_identifier"));
    brna.def_property_ui_text(prop, "Last Action Slot Identifier", "The identifier of the most recently assigned action slot. The slot identifies which sub-set of the Action is considered to be for this constraint, and its identifier is used to find the right slot when assigning an Action.");
    prop = brna.def_property(srna, "action_slot", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ActionSlot");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Action Slot", "The slot identifies which sub-set of the Action is considered to be for this strip, and its name is used to find the right slot when assigning another Action");
    brna.def_property_pointer_funcs(prop, Some("rna_ActionConstraint_action_slot_get"), Some("rna_ActionConstraint_action_slot_set"), None, None);
    brna.def_property_update(prop, NC_ANIMATION | ND_NLA_ACTCHANGE, Some("rna_Constraint_update"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    prop = brna.def_property(srna, "action_suitable_slots", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "ActionSlot");
    brna.def_property_collection_funcs(prop, Some("rna_iterator_ActionConstraint_action_suitable_slots_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_dereference_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Action Slots", "The list of action slots suitable for this NLA strip");
    prop = brna.def_property(srna, "use_bone_object_action", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ACTCON_BONE_USE_OBJECT_ACTION as i64);
    brna.def_property_ui_text(prop, "Object Action", "Bones only: apply the object's transformation channels of the action to the constrained bone, instead of bone's channels");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "frame_start", PROP_INT, PROP_TIME);
    brna.def_property_int_sdna(prop, None, Some("start"));
    brna.def_property_range(prop, MINAFRAME as f64, MAXFRAME as f64);
    brna.def_property_ui_text(prop, "Start Frame", "First frame of the Action to use");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "frame_end", PROP_INT, PROP_TIME);
    brna.def_property_int_sdna(prop, None, Some("end"));
    brna.def_property_range(prop, MINAFRAME as f64, MAXFRAME as f64);
    brna.def_property_ui_text(prop, "End Frame", "Last frame of the Action to use");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("max"));
    brna.def_property_range(prop, -1000.0, 1000.0);
    brna.def_property_ui_text(prop, "Maximum", "Maximum value for target channel range");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.def_property_float_funcs(prop, None, None, Some("rna_ActionConstraint_minmax_range"));
    prop = brna.def_property(srna, "min", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("min"));
    brna.def_property_range(prop, -1000.0, 1000.0);
    brna.def_property_ui_text(prop, "Minimum", "Minimum value for target channel range");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.def_property_float_funcs(prop, None, None, Some("rna_ActionConstraint_minmax_range"));
    prop = brna.def_property(srna, "eval_time", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("eval_time"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Evaluation Time", "Interpolates between Action Start and End frames");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_eval_time", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ACTCON_USE_EVAL_TIME as i64);
    brna.def_property_ui_text(prop, "Use Evaluation Time", "Interpolate between Action Start and End frames, with the Evaluation Time slider instead of the Target object/bone");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_locked_track(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static lock_items: &[EnumPropertyItem] = &[
        item(TRACK_X, "LOCK_X", 0, "X", ""),
        item(TRACK_Y, "LOCK_Y", 0, "Y", ""),
        item(TRACK_Z, "LOCK_Z", 0, "Z", ""),
    ];
    srna = brna.def_struct("LockedTrackConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Locked Track Constraint", "Point toward the target along the track axis, while locking the other axis");
    brna.def_struct_ui_icon(srna, ICON_CON_LOCKTRACK);
    rna_def_constraint_headtail_common(brna, srna);
    brna.def_struct_sdna_from(srna, "bLockTrackConstraint", Some("data"));
    rna_def_constraint_target_common(brna, srna);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "track_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("trackflag"));
    brna.def_property_enum_items(prop, track_axis_items);
    brna.def_property_enum_default(prop, TRACK_Y);
    brna.def_property_ui_text(prop, "Track Axis", "Axis that points to the target object");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "lock_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("lockflag"));
    brna.def_property_enum_items(prop, lock_items);
    brna.def_property_enum_default(prop, LOCK_Z);
    brna.def_property_ui_text(prop, "Locked Axis", "Axis that points upward");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_follow_path(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static forwardpath_items: &[EnumPropertyItem] = &[
        item(TRACK_X, "FORWARD_X", 0, "X", ""),
        item(TRACK_Y, "FORWARD_Y", 0, "Y", ""),
        item(TRACK_Z, "FORWARD_Z", 0, "Z", ""),
        item(TRACK_nX, "TRACK_NEGATIVE_X", 0, "-X", ""),
        item(TRACK_nY, "TRACK_NEGATIVE_Y", 0, "-Y", ""),
        item(TRACK_nZ, "TRACK_NEGATIVE_Z", 0, "-Z", ""),
    ];
    static pathup_items: &[EnumPropertyItem] = &[
        item(TRACK_X, "UP_X", 0, "X", ""),
        item(TRACK_Y, "UP_Y", 0, "Y", ""),
        item(TRACK_Z, "UP_Z", 0, "Z", ""),
    ];
    srna = brna.def_struct("FollowPathConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Follow Path Constraint", "Lock motion to the target path");
    brna.def_struct_sdna_from(srna, "bFollowPathConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_FOLLOWPATH);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "target", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("tar"));
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Curve_object_poll"));
    brna.def_property_ui_text(prop, "Target", "Target Curve object");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "offset", PROP_FLOAT, PROP_TIME);
    brna.def_property_range(prop, MINAFRAME as f64, MAXFRAME as f64);
    brna.def_property_ui_text(prop, "Offset", "Offset from the position corresponding to the time frame");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "offset_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("offset_fac"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.01, 3);
    brna.def_property_ui_text(prop, "Offset Factor", "Percentage value defining target position along length of curve");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "forward_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("trackflag"));
    brna.def_property_enum_items(prop, forwardpath_items);
    brna.def_property_enum_default(prop, TRACK_Y);
    brna.def_property_ui_text(prop, "Forward Axis", "Axis that points forward along the path");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "up_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("upflag"));
    brna.def_property_enum_items(prop, pathup_items);
    brna.def_property_enum_default(prop, UP_Z);
    brna.def_property_ui_text(prop, "Up Axis", "Axis that points upward");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_curve_follow", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("followflag"), FOLLOWPATH_FOLLOW as i64);
    brna.def_property_ui_text(prop, "Follow Curve", "Object will follow the heading and banking of the curve");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_fixed_location", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("followflag"), FOLLOWPATH_STATIC as i64);
    brna.def_property_ui_text(prop, "Fixed Position", "Object will stay locked to a single point somewhere along the length of the curve regardless of time");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_curve_radius", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("followflag"), FOLLOWPATH_RADIUS as i64);
    brna.def_property_ui_text(prop, "Curve Radius", "Object is scaled by the curve radius");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_stretch_to(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static volume_items: &[EnumPropertyItem] = &[
        item(VOLUME_XZ, "VOLUME_XZX", 0, "XZ", ""),
        item(VOLUME_X, "VOLUME_X", 0, "X", ""),
        item(VOLUME_Z, "VOLUME_Z", 0, "Z", ""),
        item(NO_VOLUME, "NO_VOLUME", 0, "None", ""),
    ];
    static plane_items: &[EnumPropertyItem] = &[
        item(PLANE_X, "PLANE_X", 0, "XZ", "Rotate around local X, then Z"),
        item(PLANE_Z, "PLANE_Z", 0, "ZX", "Rotate around local Z, then X"),
        item(SWING_Y, "SWING_Y", 0, "Swing", "Use the smallest single axis rotation, similar to Damped Track"),
    ];
    srna = brna.def_struct("StretchToConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Stretch To Constraint", "Stretch to meet the target object");
    brna.def_struct_ui_icon(srna, ICON_CON_STRETCHTO);
    rna_def_constraint_headtail_common(brna, srna);
    brna.def_struct_sdna_from(srna, "bStretchToConstraint", Some("data"));
    rna_def_constraint_target_common(brna, srna);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "volume", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("volmode"));
    brna.def_property_enum_items(prop, volume_items);
    brna.def_property_ui_text(prop, "Maintain Volume", "Maintain the object's volume as it stretches");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "keep_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("plane"));
    brna.def_property_enum_items(prop, plane_items);
    brna.def_property_enum_default(prop, SWING_Y);
    brna.def_property_ui_text(prop, "Keep Axis", "The rotation type and axis order to use");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "rest_length", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("orglength"));
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_ui_range(prop, 0.0, 100.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "Original Length", "Length at rest position");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "bulge", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Volume Variation", "Factor between volume variation and stretching");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_bulge_min", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), STRETCHTOCON_USE_BULGE_MIN as i64);
    brna.def_property_ui_text(prop, "Use Volume Variation Minimum", "Use lower limit for volume variation");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_bulge_max", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), STRETCHTOCON_USE_BULGE_MAX as i64);
    brna.def_property_ui_text(prop, "Use Volume Variation Maximum", "Use upper limit for volume variation");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "bulge_min", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Volume Variation Minimum", "Minimum volume stretching factor");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "bulge_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 1.0, 100.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Volume Variation Maximum", "Maximum volume stretching factor");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "bulge_smooth", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Volume Variation Smoothness", "Strength of volume stretching clamping");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_clamp_to(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static clamp_items: &[EnumPropertyItem] = &[
        item(CLAMPTO_AUTO, "CLAMPTO_AUTO", 0, "Auto", ""),
        item(CLAMPTO_X, "CLAMPTO_X", 0, "X", ""),
        item(CLAMPTO_Y, "CLAMPTO_Y", 0, "Y", ""),
        item(CLAMPTO_Z, "CLAMPTO_Z", 0, "Z", ""),
    ];
    srna = brna.def_struct("ClampToConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Clamp To Constraint", "Constrain an object's location to the nearest point along the target path");
    brna.def_struct_sdna_from(srna, "bClampToConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_CLAMPTO);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "target", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("tar"));
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Curve_object_poll"));
    brna.def_property_ui_text(prop, "Target", "Target Object (Curves only)");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "main_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, clamp_items);
    brna.def_property_ui_text(prop, "Main Axis", "Main axis of movement");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_cyclic", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), CLAMPTO_CYCLIC as i64);
    brna.def_property_ui_text(prop, "Cyclic", "Treat curve as cyclic curve (no clamping to curve bounding box)");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_transform(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static transform_items: &[EnumPropertyItem] = &[
        item(TRANS_LOCATION, "LOCATION", 0, "Location", ""),
        item(TRANS_ROTATION, "ROTATION", 0, "Rotation", ""),
        item(TRANS_SCALE, "SCALE", 0, "Scale", ""),
    ];
    static mix_mode_loc_items: &[EnumPropertyItem] = &[
        item(TRANS_MIXLOC_REPLACE, "REPLACE", 0, "Replace", "Replace component values"),
        item(TRANS_MIXLOC_ADD, "ADD", 0, "Add", "Add component values together"),
    ];
    static mix_mode_rot_items: &[EnumPropertyItem] = &[
        item(TRANS_MIXROT_REPLACE, "REPLACE", 0, "Replace", "Replace component values"),
        item(TRANS_MIXROT_ADD, "ADD", 0, "Add", "Add component values together"),
        item(TRANS_MIXROT_BEFORE, "BEFORE", 0, "Before Original", "Apply new rotation before original, as if it was on a parent"),
        item(TRANS_MIXROT_AFTER, "AFTER", 0, "After Original", "Apply new rotation after original, as if it was on a child"),
    ];
    static mix_mode_scale_items: &[EnumPropertyItem] = &[
        item(TRANS_MIXSCALE_REPLACE, "REPLACE", 0, "Replace", "Replace component values"),
        item(TRANS_MIXSCALE_MULTIPLY, "MULTIPLY", 0, "Multiply", "Multiply component values together"),
    ];
    srna = brna.def_struct("TransformConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Transformation Constraint", "Map transformations of the target to the object");
    brna.def_struct_sdna_from(srna, "bTransformConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_TRANSFORM);
    rna_def_constraint_target_common(brna, srna);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "map_from", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("from"));
    brna.def_property_enum_items(prop, transform_items);
    brna.def_property_ui_text(prop, "Map From", "The transformation type to use from the target");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "map_to", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("to"));
    brna.def_property_enum_items(prop, transform_items);
    brna.def_property_ui_text(prop, "Map To", "The transformation type to affect on the constrained object");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "map_to_x_from", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("map[0]"));
    brna.def_property_enum_items(prop, rna_enum_axis_xyz_items);
    brna.def_property_ui_text(prop, "Map To X From", "The source axis constrained object's X axis uses");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "map_to_y_from", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("map[1]"));
    brna.def_property_enum_items(prop, rna_enum_axis_xyz_items);
    brna.def_property_enum_default(prop, 1);
    brna.def_property_ui_text(prop, "Map To Y From", "The source axis constrained object's Y axis uses");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "map_to_z_from", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("map[2]"));
    brna.def_property_enum_items(prop, rna_enum_axis_xyz_items);
    brna.def_property_enum_default(prop, 2);
    brna.def_property_ui_text(prop, "Map To Z From", "The source axis constrained object's Z axis uses");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_motion_extrapolate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("expo"), CLAMPTO_CYCLIC as i64);
    brna.def_property_ui_text(prop, "Extrapolate Motion", "Extrapolate ranges");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "from_rotation_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("from_rotation_mode"));
    brna.def_property_enum_items(prop, rna_enum_driver_target_rotation_mode_items);
    brna.def_property_ui_text(prop, "From Mode", "Specify the type of rotation channels to use");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "to_euler_order", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("to_euler_order"));
    brna.def_property_enum_items(prop, euler_order_items);
    brna.def_property_ui_text(prop, "To Order", "Explicitly specify the output euler rotation order");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "from_min_x", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("from_min[0]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "From Minimum X", "Bottom range of X axis source motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "from_min_y", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("from_min[1]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "From Minimum Y", "Bottom range of Y axis source motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "from_min_z", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("from_min[2]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "From Minimum Z", "Bottom range of Z axis source motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "from_max_x", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("from_max[0]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "From Maximum X", "Top range of X axis source motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "from_max_y", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("from_max[1]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "From Maximum Y", "Top range of Y axis source motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "from_max_z", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("from_max[2]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "From Maximum Z", "Top range of Z axis source motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "to_min_x", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("to_min[0]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "To Minimum X", "Bottom range of X axis destination motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "to_min_y", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("to_min[1]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "To Minimum Y", "Bottom range of Y axis destination motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "to_min_z", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("to_min[2]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "To Minimum Z", "Bottom range of Z axis destination motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "to_max_x", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("to_max[0]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "To Maximum X", "Top range of X axis destination motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "to_max_y", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("to_max[1]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "To Maximum Y", "Top range of Y axis destination motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "to_max_z", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("to_max[2]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "To Maximum Z", "Top range of Z axis destination motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "mix_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mix_mode_loc"));
    brna.def_property_enum_items(prop, mix_mode_loc_items);
    brna.def_property_ui_text(prop, "Location Mix Mode", "Specify how to combine the new location with original");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "from_min_x_rot", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("from_min_rot[0]"));
    brna.def_property_ui_range(prop, -3.1415927, 3.1415927, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "From Minimum X", "Bottom range of X axis source motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "from_min_y_rot", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("from_min_rot[1]"));
    brna.def_property_ui_range(prop, -3.1415927, 3.1415927, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "From Minimum Y", "Bottom range of Y axis source motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "from_min_z_rot", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("from_min_rot[2]"));
    brna.def_property_ui_range(prop, -3.1415927, 3.1415927, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "From Minimum Z", "Bottom range of Z axis source motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "from_max_x_rot", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("from_max_rot[0]"));
    brna.def_property_ui_range(prop, -3.1415927, 3.1415927, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "From Maximum X", "Top range of X axis source motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "from_max_y_rot", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("from_max_rot[1]"));
    brna.def_property_ui_range(prop, -3.1415927, 3.1415927, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "From Maximum Y", "Top range of Y axis source motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "from_max_z_rot", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("from_max_rot[2]"));
    brna.def_property_ui_range(prop, -3.1415927, 3.1415927, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "From Maximum Z", "Top range of Z axis source motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "to_min_x_rot", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("to_min_rot[0]"));
    brna.def_property_ui_range(prop, -3.1415927, 3.1415927, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "To Minimum X", "Bottom range of X axis destination motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "to_min_y_rot", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("to_min_rot[1]"));
    brna.def_property_ui_range(prop, -3.1415927, 3.1415927, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "To Minimum Y", "Bottom range of Y axis destination motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "to_min_z_rot", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("to_min_rot[2]"));
    brna.def_property_ui_range(prop, -3.1415927, 3.1415927, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "To Minimum Z", "Bottom range of Z axis destination motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "to_max_x_rot", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("to_max_rot[0]"));
    brna.def_property_ui_range(prop, -3.1415927, 3.1415927, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "To Maximum X", "Top range of X axis destination motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "to_max_y_rot", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("to_max_rot[1]"));
    brna.def_property_ui_range(prop, -3.1415927, 3.1415927, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "To Maximum Y", "Top range of Y axis destination motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "to_max_z_rot", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("to_max_rot[2]"));
    brna.def_property_ui_range(prop, -3.1415927, 3.1415927, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "To Maximum Z", "Top range of Z axis destination motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "mix_mode_rot", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mix_mode_rot"));
    brna.def_property_enum_items(prop, mix_mode_rot_items);
    brna.def_property_ui_text(prop, "Rotation Mix Mode", "Specify how to combine the new rotation with original");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "from_min_x_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("from_min_scale[0]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "From Minimum X", "Bottom range of X axis source motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "from_min_y_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("from_min_scale[1]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "From Minimum Y", "Bottom range of Y axis source motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "from_min_z_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("from_min_scale[2]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "From Minimum Z", "Bottom range of Z axis source motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "from_max_x_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("from_max_scale[0]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "From Maximum X", "Top range of X axis source motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "from_max_y_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("from_max_scale[1]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "From Maximum Y", "Top range of Y axis source motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "from_max_z_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("from_max_scale[2]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "From Maximum Z", "Top range of Z axis source motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "to_min_x_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("to_min_scale[0]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "To Minimum X", "Bottom range of X axis destination motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "to_min_y_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("to_min_scale[1]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "To Minimum Y", "Bottom range of Y axis destination motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "to_min_z_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("to_min_scale[2]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "To Minimum Z", "Bottom range of Z axis destination motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "to_max_x_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("to_max_scale[0]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "To Maximum X", "Top range of X axis destination motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "to_max_y_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("to_max_scale[1]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "To Maximum Y", "Top range of Y axis destination motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "to_max_z_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("to_max_scale[2]"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "To Maximum Z", "Top range of Z axis destination motion");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "mix_mode_scale", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mix_mode_scale"));
    brna.def_property_enum_items(prop, mix_mode_scale_items);
    brna.def_property_ui_text(prop, "Scale Mix Mode", "Specify how to combine the new scale with original");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_location_limit(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("LimitLocationConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Limit Location Constraint", "Limit the location of the constrained object");
    brna.def_struct_sdna_from(srna, "bLocLimitConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_LOCLIMIT);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "use_min_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIMIT_XMIN as i64);
    brna.def_property_ui_text(prop, "Minimum X", "Use the minimum X value");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_min_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIMIT_YMIN as i64);
    brna.def_property_ui_text(prop, "Minimum Y", "Use the minimum Y value");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_min_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIMIT_ZMIN as i64);
    brna.def_property_ui_text(prop, "Minimum Z", "Use the minimum Z value");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_max_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIMIT_XMAX as i64);
    brna.def_property_ui_text(prop, "Maximum X", "Use the maximum X value");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_max_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIMIT_YMAX as i64);
    brna.def_property_ui_text(prop, "Maximum Y", "Use the maximum Y value");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_max_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIMIT_ZMAX as i64);
    brna.def_property_ui_text(prop, "Maximum Z", "Use the maximum Z value");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "min_x", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("xmin"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "Minimum X", "Lowest X value to allow");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "min_y", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("ymin"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "Minimum Y", "Lowest Y value to allow");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "min_z", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("zmin"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "Minimum Z", "Lowest Z value to allow");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "max_x", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("xmax"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "Maximum X", "Highest X value to allow");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "max_y", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("ymax"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "Maximum Y", "Highest Y value to allow");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "max_z", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("zmax"));
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "Maximum Z", "Highest Z value to allow");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_transform_limit", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), LIMIT_TRANSFORM as i64);
    brna.def_property_ui_text(prop, "Affect Transform", "Transform tools are affected by this constraint as well");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_rotation_limit(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("LimitRotationConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Limit Rotation Constraint", "Limit the rotation of the constrained object");
    brna.def_struct_sdna_from(srna, "bRotLimitConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_ROTLIMIT);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "use_limit_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIMIT_XROT as i64);
    brna.def_property_ui_text(prop, "Limit X", "Use the minimum X value");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_limit_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIMIT_YROT as i64);
    brna.def_property_ui_text(prop, "Limit Y", "Use the minimum Y value");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_limit_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIMIT_ZROT as i64);
    brna.def_property_ui_text(prop, "Limit Z", "Use the minimum Z value");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "min_x", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("xmin"));
    brna.def_property_range(prop, -1000.0, 1000.0);
    brna.def_property_ui_range(prop, -6.283185307179586, 6.283185307179586, 10.0, 1);
    brna.def_property_ui_text(prop, "Minimum X", "Lower X angle bound");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "min_y", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("ymin"));
    brna.def_property_range(prop, -1000.0, 1000.0);
    brna.def_property_ui_range(prop, -6.283185307179586, 6.283185307179586, 10.0, 1);
    brna.def_property_ui_text(prop, "Minimum Y", "Lower Y angle bound");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "min_z", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("zmin"));
    brna.def_property_range(prop, -1000.0, 1000.0);
    brna.def_property_ui_range(prop, -6.283185307179586, 6.283185307179586, 10.0, 1);
    brna.def_property_ui_text(prop, "Minimum Z", "Lower Z angle bound");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "max_x", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("xmax"));
    brna.def_property_range(prop, -1000.0, 1000.0);
    brna.def_property_ui_range(prop, -6.283185307179586, 6.283185307179586, 10.0, 1);
    brna.def_property_ui_text(prop, "Maximum X", "Upper X angle bound");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "max_y", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("ymax"));
    brna.def_property_range(prop, -1000.0, 1000.0);
    brna.def_property_ui_range(prop, -6.283185307179586, 6.283185307179586, 10.0, 1);
    brna.def_property_ui_text(prop, "Maximum Y", "Upper Y angle bound");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "max_z", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("zmax"));
    brna.def_property_range(prop, -1000.0, 1000.0);
    brna.def_property_ui_range(prop, -6.283185307179586, 6.283185307179586, 10.0, 1);
    brna.def_property_ui_text(prop, "Maximum Z", "Upper Z angle bound");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "euler_order", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("euler_order"));
    brna.def_property_enum_items(prop, euler_order_items);
    brna.def_property_ui_text(prop, "Euler Order", "Explicitly specify the euler rotation order");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_transform_limit", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), LIMIT_TRANSFORM as i64);
    brna.def_property_ui_text(prop, "Affect Transform", "Transform tools are affected by this constraint as well");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_legacy_behavior", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIMIT_ROT_LEGACY_BEHAVIOR as i64);
    brna.def_property_ui_text(prop, "Legacy Behavior", "Use the old semi-broken behavior that does not understand that rotations loop around");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_size_limit(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("LimitScaleConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Limit Size Constraint", "Limit the scaling of the constrained object");
    brna.def_struct_sdna_from(srna, "bSizeLimitConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_SIZELIMIT);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "use_min_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIMIT_XMIN as i64);
    brna.def_property_ui_text(prop, "Minimum X", "Use the minimum X value");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_min_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIMIT_YMIN as i64);
    brna.def_property_ui_text(prop, "Minimum Y", "Use the minimum Y value");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_min_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIMIT_ZMIN as i64);
    brna.def_property_ui_text(prop, "Minimum Z", "Use the minimum Z value");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_max_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIMIT_XMAX as i64);
    brna.def_property_ui_text(prop, "Maximum X", "Use the maximum X value");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_max_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIMIT_YMAX as i64);
    brna.def_property_ui_text(prop, "Maximum Y", "Use the maximum Y value");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_max_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIMIT_ZMAX as i64);
    brna.def_property_ui_text(prop, "Maximum Z", "Use the maximum Z value");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "min_x", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("xmin"));
    brna.def_property_range(prop, -1000.0, 1000.0);
    brna.def_property_ui_text(prop, "Minimum X", "Lowest X value to allow");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "min_y", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("ymin"));
    brna.def_property_range(prop, -1000.0, 1000.0);
    brna.def_property_ui_text(prop, "Minimum Y", "Lowest Y value to allow");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "min_z", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("zmin"));
    brna.def_property_range(prop, -1000.0, 1000.0);
    brna.def_property_ui_text(prop, "Minimum Z", "Lowest Z value to allow");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "max_x", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("xmax"));
    brna.def_property_range(prop, -1000.0, 1000.0);
    brna.def_property_ui_text(prop, "Maximum X", "Highest X value to allow");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "max_y", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("ymax"));
    brna.def_property_range(prop, -1000.0, 1000.0);
    brna.def_property_ui_text(prop, "Maximum Y", "Highest Y value to allow");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "max_z", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("zmax"));
    brna.def_property_range(prop, -1000.0, 1000.0);
    brna.def_property_ui_text(prop, "Maximum Z", "Highest Z value to allow");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_transform_limit", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), LIMIT_TRANSFORM as i64);
    brna.def_property_ui_text(prop, "Affect Transform", "Transform tools are affected by this constraint as well");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_distance_limit(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("LimitDistanceConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Limit Distance Constraint", "Limit the distance from target object");
    rna_def_constraint_headtail_common(brna, srna);
    brna.def_struct_sdna_from(srna, "bDistLimitConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_DISTLIMIT);
    rna_def_constraint_target_common(brna, srna);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("dist"));
    brna.def_property_ui_range(prop, 0.0, 100.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "Distance", "Radius of limiting sphere");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "limit_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, constraint_distance_items);
    brna.def_property_ui_text(prop, "Limit Mode", "Distances in relation to sphere of influence to allow");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_transform_limit", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIMITDIST_TRANSFORM as i64);
    brna.def_property_ui_text(prop, "Affect Transform", "Transforms are affected by this constraint as well");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_shrinkwrap(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static type_items: &[EnumPropertyItem] = &[
        item(MOD_SHRINKWRAP_NEAREST_SURFACE, "NEAREST_SURFACE", 0, "Nearest Surface Point", "Shrink the location to the nearest target surface"),
        item(MOD_SHRINKWRAP_PROJECT, "PROJECT", 0, "Project", "Shrink the location to the nearest target surface along a given axis"),
        item(MOD_SHRINKWRAP_NEAREST_VERTEX, "NEAREST_VERTEX", 0, "Nearest Vertex", "Shrink the location to the nearest target vertex"),
        item(MOD_SHRINKWRAP_TARGET_PROJECT, "TARGET_PROJECT", 0, "Target Normal Project", "Shrink the location to the nearest target surface along the interpolated vertex normals of the target"),
    ];
    static shrink_face_cull_items: &[EnumPropertyItem] = &[
        item(0, "OFF", 0, "Off", "No culling"),
        item(CON_SHRINKWRAP_PROJECT_CULL_FRONTFACE, "FRONT", 0, "Front", "No projection when in front of the face"),
        item(CON_SHRINKWRAP_PROJECT_CULL_BACKFACE, "BACK", 0, "Back", "No projection when behind the face"),
    ];
    srna = brna.def_struct("ShrinkwrapConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Shrinkwrap Constraint", "Create constraint-based shrinkwrap relationship");
    brna.def_struct_sdna_from(srna, "bShrinkwrapConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_SHRINKWRAP);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "target", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("target"));
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Mesh_object_poll"));
    brna.def_property_ui_text(prop, "Target", "Target Mesh object");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "shrinkwrap_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("shrinkType"));
    brna.def_property_enum_items(prop, type_items);
    brna.def_property_ui_text(prop, "Shrinkwrap Type", "Select type of shrinkwrap algorithm for target position");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "wrap_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("shrinkMode"));
    brna.def_property_enum_items(prop, rna_enum_modifier_shrinkwrap_mode_items);
    brna.def_property_ui_text(prop, "Snap Mode", "Select how to constrain the object to the target surface");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("dist"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 100.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "Distance", "Distance to Target");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "project_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("projAxis"));
    brna.def_property_enum_items(prop, rna_enum_object_axis_items);
    brna.def_property_enum_default(prop, OB_POSZ);
    brna.def_property_ui_text(prop, "Project Axis", "Axis constrain to");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "project_axis_space", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("projAxisSpace"));
    brna.def_property_enum_items(prop, owner_space_pchan_items);
    brna.def_property_enum_default(prop, CONSTRAINT_SPACE_LOCAL);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_Constraint_owner_space_itemf"));
    brna.def_property_ui_text(prop, "Axis Space", "Space for the projection axis");
    prop = brna.def_property(srna, "project_limit", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("projLimit"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 100.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "Project Distance", "Limit the distance used for projection (zero disables)");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_project_opposite", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CON_SHRINKWRAP_PROJECT_OPPOSITE as i64);
    brna.def_property_ui_text(prop, "Project Opposite", "Project in both specified and opposite directions");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "cull_face", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, shrink_face_cull_items);
    brna.def_property_enum_funcs(prop, Some("rna_ShrinkwrapConstraint_face_cull_get"), Some("rna_ShrinkwrapConstraint_face_cull_set"), None);
    brna.def_property_ui_text(prop, "Face Cull", "Stop vertices from projecting to a face on the target when facing towards/away");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_invert_cull", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CON_SHRINKWRAP_PROJECT_INVERT_CULL as i64);
    brna.def_property_ui_text(prop, "Invert Cull", "When projecting in the opposite direction invert the face cull mode");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_track_normal", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CON_SHRINKWRAP_TRACK_NORMAL as i64);
    brna.def_property_ui_text(prop, "Align Axis To Normal", "Align the specified axis to the surface normal");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "track_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("trackAxis"));
    brna.def_property_enum_items(prop, track_axis_items);
    brna.def_property_ui_text(prop, "Track Axis", "Axis that is aligned to the normal");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_damped_track(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("DampedTrackConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Damped Track Constraint", "Point toward target by taking the shortest rotation path");
    brna.def_struct_ui_icon(srna, ICON_CON_TRACKTO);
    rna_def_constraint_headtail_common(brna, srna);
    brna.def_struct_sdna_from(srna, "bDampTrackConstraint", Some("data"));
    rna_def_constraint_target_common(brna, srna);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "track_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("trackflag"));
    brna.def_property_enum_default(prop, TRACK_Y);
    brna.def_property_enum_items(prop, track_axis_items);
    brna.def_property_ui_text(prop, "Track Axis", "Axis that points to the target object");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_spline_ik(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static splineik_xz_scale_mode: &[EnumPropertyItem] = &[
        item(CONSTRAINT_SPLINEIK_XZS_NONE, "NONE", 0, "None", "Don't scale the X and Z axes"),
        item(CONSTRAINT_SPLINEIK_XZS_ORIGINAL, "BONE_ORIGINAL", 0, "Bone Original", "Use the original scaling of the bones"),
        item(CONSTRAINT_SPLINEIK_XZS_INVERSE, "INVERSE_PRESERVE", 0, "Inverse Scale", "Scale of the X and Z axes is the inverse of the Y-Scale"),
        item(CONSTRAINT_SPLINEIK_XZS_VOLUMETRIC, "VOLUME_PRESERVE", 0, "Volume Preservation", "Scale of the X and Z axes are adjusted to preserve the volume of the bones"),
    ];
    static splineik_y_scale_mode: &[EnumPropertyItem] = &[
        item(CONSTRAINT_SPLINEIK_YS_NONE, "NONE", 0, "None", "Don't scale in the Y axis"),
        item(CONSTRAINT_SPLINEIK_YS_FIT_CURVE, "FIT_CURVE", 0, "Fit Curve", "Scale the bones to fit the entire length of the curve"),
        item(CONSTRAINT_SPLINEIK_YS_ORIGINAL, "BONE_ORIGINAL", 0, "Bone Original", "Use the original Y scale of the bone"),
    ];
    srna = brna.def_struct("SplineIKConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Spline IK Constraint", "Align 'n' bones along a curve");
    brna.def_struct_sdna_from(srna, "bSplineIKConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_SPLINEIK);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "target", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("tar"));
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Curve_object_poll"));
    brna.def_property_ui_text(prop, "Target", "Curve that controls this relationship");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "chain_count", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("chainlen"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 1.0, 255.0);
    brna.def_property_ui_text(prop, "Chain Length", "How many bones are included in the chain");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "joint_bindings", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_array(prop, 32);
    brna.def_property_flag(prop, PROP_DYNAMIC);
    brna.def_property_dynamic_array_funcs(prop, Some("rna_SplineIKConstraint_joint_bindings_get_length"));
    brna.def_property_float_funcs(prop, Some("rna_SplineIKConstraint_joint_bindings_get"), Some("rna_SplineIKConstraint_joint_bindings_set"), None);
    brna.def_property_ui_text(prop, "Joint Bindings", "(EXPERIENCED USERS ONLY) The relative positions of the joints along the chain, as percentages");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_chain_offset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CONSTRAINT_SPLINEIK_NO_ROOT as i64);
    brna.def_property_ui_text(prop, "Chain Offset", "Offset the entire chain relative to the root joint");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_even_divisions", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CONSTRAINT_SPLINEIK_EVENSPLITS as i64);
    brna.def_property_ui_text(prop, "Even Divisions", "Ignore the relative lengths of the bones when fitting to the curve");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_curve_radius", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), CONSTRAINT_SPLINEIK_NO_CURVERAD as i64);
    brna.def_property_ui_text(prop, "Use Curve Radius", "Average radius of the endpoints is used to tweak the X and Z Scaling of the bones, on top of XZ Scale mode");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "xz_scale_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("xzScaleMode"));
    brna.def_property_enum_items(prop, splineik_xz_scale_mode);
    brna.def_property_ui_text(prop, "XZ Scale Mode", "Method used for determining the scaling of the X and Z axes of the bones");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "y_scale_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("yScaleMode"));
    brna.def_property_enum_items(prop, splineik_y_scale_mode);
    brna.def_property_enum_default(prop, CONSTRAINT_SPLINEIK_YS_FIT_CURVE);
    brna.def_property_ui_text(prop, "Y Scale Mode", "Method used for determining the scaling of the Y axis of the bones, on top of the shape and scaling of the curve itself");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_original_scale", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CONSTRAINT_SPLINEIK_USE_ORIGINAL_SCALE as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Use Original Scale", "Apply volume preservation over the original scaling");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "bulge", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Volume Variation", "Factor between volume variation and stretching");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_bulge_min", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CONSTRAINT_SPLINEIK_USE_BULGE_MIN as i64);
    brna.def_property_ui_text(prop, "Use Volume Variation Minimum", "Use lower limit for volume variation");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_bulge_max", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CONSTRAINT_SPLINEIK_USE_BULGE_MAX as i64);
    brna.def_property_ui_text(prop, "Use Volume Variation Maximum", "Use upper limit for volume variation");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "bulge_min", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Volume Variation Minimum", "Minimum volume stretching factor");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "bulge_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 1.0, 100.0);
    brna.def_property_ui_text(prop, "Volume Variation Maximum", "Maximum volume stretching factor");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "bulge_smooth", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Volume Variation Smoothness", "Strength of volume stretching clamping");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_pivot(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static pivot_rotAxis_items: &[EnumPropertyItem] = &[
        item(PIVOTCON_AXIS_NONE, "ALWAYS_ACTIVE", 0, "Always", "Use the pivot point in every rotation"),
        item(PIVOTCON_AXIS_X_NEG, "NX", 0, "-X Rotation", "Use the pivot point in the negative rotation range around the X-axis"),
        item(PIVOTCON_AXIS_Y_NEG, "NY", 0, "-Y Rotation", "Use the pivot point in the negative rotation range around the Y-axis"),
        item(PIVOTCON_AXIS_Z_NEG, "NZ", 0, "-Z Rotation", "Use the pivot point in the negative rotation range around the Z-axis"),
        item(PIVOTCON_AXIS_X, "X", 0, "X Rotation", "Use the pivot point in the positive rotation range around the X-axis"),
        item(PIVOTCON_AXIS_Y, "Y", 0, "Y Rotation", "Use the pivot point in the positive rotation range around the Y-axis"),
        item(PIVOTCON_AXIS_Z, "Z", 0, "Z Rotation", "Use the pivot point in the positive rotation range around the Z-axis"),
    ];
    srna = brna.def_struct("PivotConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Pivot Constraint", "Rotate around a different point");
    rna_def_constraint_headtail_common(brna, srna);
    brna.def_struct_sdna_from(srna, "bPivotConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_PIVOT);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "target", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("tar"));
    brna.def_property_ui_text(prop, "Target", "Target Object, defining the position of the pivot when defined");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "subtarget", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("subtarget"));
    brna.def_property_ui_text(prop, "Sub-Target", "");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "use_relative_location", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), PIVOTCON_FLAG_OFFSET_ABS as i64);
    brna.def_property_ui_text(prop, "Use Relative Offset", "Offset will be an absolute point in space instead of relative to the target");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "offset", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("offset"));
    brna.def_property_ui_text(prop, "Offset", "Offset of pivot from target (when set), or from owner's location (when Fixed Position is off), or the absolute pivot point");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "rotation_range", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("rotAxis"));
    brna.def_property_enum_items(prop, pivot_rotAxis_items);
    brna.def_property_enum_default(prop, PIVOTCON_AXIS_X_NEG);
    brna.def_property_ui_text(prop, "Enabled Rotation Range", "Rotation range on which pivoting should occur");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_follow_track(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static frame_method_items: &[EnumPropertyItem] = &[
        item(FOLLOWTRACK_FRAME_STRETCH, "STRETCH", 0, "Stretch", ""),
        item(FOLLOWTRACK_FRAME_FIT, "FIT", 0, "Fit", ""),
        item(FOLLOWTRACK_FRAME_CROP, "CROP", 0, "Crop", ""),
    ];
    srna = brna.def_struct("FollowTrackConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Follow Track Constraint", "Lock motion to the target motion track");
    brna.def_struct_sdna_from(srna, "bFollowTrackConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_FOLLOWTRACK);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "clip", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("clip"));
    brna.def_property_ui_text(prop, "Movie Clip", "Movie Clip to get tracking data from");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "track", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("track"));
    brna.def_property_ui_text(prop, "Track", "Movie tracking track to follow");
    brna.def_property_translation_context(prop, Some("MovieClip"));
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "use_active_clip", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FOLLOWTRACK_ACTIVECLIP as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Active Clip", "Use active clip defined in scene");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "use_3d_position", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FOLLOWTRACK_USE_3D_POSITION as i64);
    brna.def_property_ui_text(prop, "3D Position", "Use 3D position of track to parent to");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "object", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("object"));
    brna.def_property_ui_text(prop, "Object", "Movie tracking object to follow (if empty, camera object is used)");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "camera", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("camera"));
    brna.def_property_ui_text(prop, "Camera", "Camera to which motion is parented (if empty active scene camera is used)");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    brna.def_property_pointer_funcs(prop, None, Some("rna_Constraint_followTrack_camera_set"), None, Some("rna_Constraint_cameraObject_poll"));
    prop = brna.def_property(srna, "depth_object", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("depth_ob"));
    brna.def_property_ui_text(prop, "Depth Object", "Object used to define depth in camera space by projecting onto surface of this object");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    brna.def_property_pointer_funcs(prop, None, Some("rna_Constraint_followTrack_depthObject_set"), None, Some("rna_Constraint_followTrack_depthObject_poll"));
    prop = brna.def_property(srna, "frame_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("frame_method"));
    brna.def_property_enum_items(prop, frame_method_items);
    brna.def_property_ui_text(prop, "Frame Method", "How the footage fits in the camera frame");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "use_undistorted_position", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FOLLOWTRACK_USE_UNDISTORTION as i64);
    brna.def_property_ui_text(prop, "Undistort", "Parent to undistorted position of 2D track");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_camera_solver(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("CameraSolverConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Camera Solver Constraint", "Lock motion to the reconstructed camera movement");
    brna.def_struct_sdna_from(srna, "bCameraSolverConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_CAMERASOLVER);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "clip", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("clip"));
    brna.def_property_ui_text(prop, "Movie Clip", "Movie Clip to get tracking data from");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "use_active_clip", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CAMERASOLVER_ACTIVECLIP as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Active Clip", "Use active clip defined in scene");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_object_solver(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ObjectSolverConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Object Solver Constraint", "Lock motion to the reconstructed object movement");
    brna.def_struct_sdna_from(srna, "bObjectSolverConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_OBJECTSOLVER);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "clip", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("clip"));
    brna.def_property_ui_text(prop, "Movie Clip", "Movie Clip to get tracking data from");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "use_active_clip", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CAMERASOLVER_ACTIVECLIP as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Active Clip", "Use active clip defined in scene");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "set_inverse_pending", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), OBJECTSOLVER_SET_INVERSE as i64);
    brna.def_property_ui_text(prop, "Set Inverse Pending", "Set to true to request recalculation of the inverse matrix");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "object", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("object"));
    brna.def_property_ui_text(prop, "Object", "Movie tracking object to follow");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "camera", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("camera"));
    brna.def_property_ui_text(prop, "Camera", "Camera to which motion is parented (if empty active scene camera is used)");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    brna.def_property_pointer_funcs(prop, None, Some("rna_Constraint_objectSolver_camera_set"), None, Some("rna_Constraint_cameraObject_poll"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_transform_cache(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("TransformCacheConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Transform Cache Constraint", "Look up transformation from an external file");
    brna.def_struct_sdna_from(srna, "bTransformCacheConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_TRANSFORM_CACHE);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "cache_file", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("cache_file"));
    brna.def_property_struct_type(prop, "CacheFile");
    brna.def_property_ui_text(prop, "Cache File", "");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "object_path", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Object Path", "Path to the object in the Alembic archive used to lookup the transform matrix");
    brna.def_property_update(prop, 0, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_constraint_geometry_attribute(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static domain_items: &[EnumPropertyItem] = &[
        item_opt(CON_ATTRIBUTE_DOMAIN_POINT, "POINT", 0, Some("Point"), None),
        item_opt(CON_ATTRIBUTE_DOMAIN_EDGE, "EDGE", 0, Some("Edge"), None),
        item_opt(CON_ATTRIBUTE_DOMAIN_FACE, "FACE", 0, Some("Face"), None),
        item_opt(CON_ATTRIBUTE_DOMAIN_FACE_CORNER, "FACE_CORNER", 0, Some("Face Corner"), None),
        item_opt(CON_ATTRIBUTE_DOMAIN_CURVE, "CURVE", 0, Some("Spline"), None),
        item_opt(CON_ATTRIBUTE_DOMAIN_INSTANCE, "INSTANCE", 0, Some("Instance"), None),
    ];
    static type_items: &[EnumPropertyItem] = &[
        item(CON_ATTRIBUTE_VECTOR, "VECTOR", 0, "Vector", "Vector data type, affects position"),
        item(CON_ATTRIBUTE_QUATERNION, "QUATERNION", 0, "Quaternion", "Quaternion data type, affects rotation"),
        item(CON_ATTRIBUTE_4X4MATRIX, "FLOAT4X4", 0, "4x4 Matrix", "4x4 Matrix data type, affects transform"),
    ];
    static attribute_mix_mode_items: &[EnumPropertyItem] = &[
        item(CON_ATTRIBUTE_MIX_REPLACE, "REPLACE", 0, "Replace", "Replace the original transformation with the transform from the attribute"),
        item_opt(0, "", 0, None, None),
        item(CON_ATTRIBUTE_MIX_BEFORE_FULL, "BEFORE_FULL", 0, "Before Original (Full)", "Apply copied transformation before original, using simple matrix multiplication as if the constraint target is a parent in Full Inherit Scale mode. Will create shear when combining rotation and non-uniform scale."),
        item(CON_ATTRIBUTE_MIX_BEFORE_SPLIT, "BEFORE_SPLIT", 0, "Before Original (Split Channels)", "Apply copied transformation before original, handling location, rotation and scale separately, similar to a sequence of three Copy constraints"),
        item_opt(0, "", 0, None, None),
        item(CON_ATTRIBUTE_MIX_AFTER_FULL, "AFTER_FULL", 0, "After Original (Full)", "Apply copied transformation after original, using simple matrix multiplication as if the constraint target is a child in Full Inherit Scale mode. Will create shear when combining rotation and non-uniform scale."),
        item(CON_ATTRIBUTE_MIX_AFTER_SPLIT, "AFTER_SPLIT", 0, "After Original (Split Channels)", "Apply copied transformation after original, handling location, rotation and scale separately, similar to a sequence of three Copy constraints"),
    ];
    srna = brna.def_struct("GeometryAttributeConstraint", Some("Constraint"));
    brna.def_struct_ui_text(srna, "Geometry Attribute Constraint", "Create a constraint-based relationship with an attribute from geometry");
    brna.def_struct_sdna_from(srna, "bGeometryAttributeConstraint", Some("data"));
    brna.def_struct_ui_icon(srna, ICON_CON_GEOMETRYATTRIBUTE);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "target", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("target"));
    brna.def_property_pointer_funcs(prop, None, None, None, None);
    brna.def_property_ui_text(prop, "Target", "Target geometry object");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "attribute_name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("attribute_name"));
    brna.def_property_ui_text(prop, "Attribute Name", "Name of the attribute to retrieve the transform from");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "domain", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("domain"));
    brna.def_property_enum_items(prop, domain_items);
    brna.def_property_ui_text(prop, "Domain Type", "Attribute domain");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "apply_target_transform", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("apply_target_transform"), 1);
    brna.def_property_ui_text(prop, "Target Transform", "Apply the target object's world transform on top of the attribute's transform");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "data_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("data_type"));
    brna.def_property_enum_items(prop, type_items);
    brna.def_property_ui_text(prop, "Data Type", "Select data type of attribute");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "sample_index", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("sample_index"));
    brna.def_property_range(prop, 0.0, f64::from(i32::MAX));
    brna.def_property_ui_text(prop, "Sample Index", "Sample Index");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "mix_loc", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MIX_LOC as i64);
    brna.def_property_ui_text(prop, "Mix Location", "Mix Location");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "mix_rot", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MIX_ROT as i64);
    brna.def_property_ui_text(prop, "Mix Rotation", "Mix Rotation");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "mix_scl", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MIX_SCALE as i64);
    brna.def_property_ui_text(prop, "Mix Scale", "Mix Scale");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "mix_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mix_mode"));
    brna.def_property_enum_items(prop, attribute_mix_mode_items);
    brna.def_property_ui_text(prop, "Mix Mode", "Specify how the copied and existing transformations are combined");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.define_lib_overridable(false);
}

pub fn def_constraint(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Constraint", None);
    brna.def_struct_ui_text(srna, "Constraint", "Constraint modifying the transformation of objects and bones");
    brna.def_struct_refine_func(srna, Some("rna_ConstraintType_refine"));
    brna.def_struct_path_func(srna, Some("rna_Constraint_path"));
    brna.def_struct_sdna(srna, "bConstraint");
    brna.def_struct_ui_icon(srna, ICON_CONSTRAINT);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, None, None, Some("rna_Constraint_name_set"));
    brna.def_property_ui_text(prop, "Name", "Constraint name");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT | NA_RENAME, None);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, rna_enum_constraint_type_items);
    brna.def_property_ui_text(prop, "Type", "");
    prop = brna.def_boolean(srna, "is_override_data", false, "Override Constraint", "In a local override object, whether this constraint comes from the linked reference object, or is local to the override");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), CONSTRAINT_OVERRIDE_LIBRARY_LOCAL as i64);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "owner_space", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("ownspace"));
    brna.def_property_enum_items(prop, owner_space_pchan_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_Constraint_owner_space_itemf"));
    brna.def_property_ui_text(prop, "Owner Space", "Space that owner is evaluated in");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "target_space", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("tarspace"));
    brna.def_property_enum_items(prop, target_space_pchan_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_Constraint_target_space_itemf"));
    brna.def_property_ui_text(prop, "Target Space", "Space that target is evaluated in");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "space_object", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("space_object"));
    brna.def_property_ui_text(prop, "Object", "Object for Custom Space");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "space_subtarget", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("space_subtarget"));
    brna.def_property_ui_text(prop, "Sub-Target", "Armature bone, mesh or lattice vertex group, ...");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_dependency_update"));
    prop = brna.def_property(srna, "mute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CONSTRAINT_OFF as i64);
    brna.def_property_ui_text(prop, "Disable", "Enable/Disable Constraint");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.def_property_ui_icon(prop, ICON_HIDE_OFF, -1);
    prop = brna.def_property(srna, "enabled", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), CONSTRAINT_OFF as i64);
    brna.def_property_ui_text(prop, "Enabled", "Use the results of this constraint");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    brna.def_property_ui_icon(prop, ICON_HIDE_ON, 1);
    prop = brna.def_property(srna, "show_expanded", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_boolean_sdna(prop, None, Some("ui_expand_flag"), 0);
    brna.def_property_ui_text(prop, "Expanded", "Constraint's panel is expanded in UI");
    brna.def_property_ui_icon(prop, ICON_RIGHTARROW, 1);
    prop = brna.def_property(srna, "is_valid", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), CONSTRAINT_DISABLE as i64);
    brna.def_property_ui_text(prop, "Valid", "Constraint has valid settings and can be evaluated");
    prop = brna.def_property(srna, "active", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CONSTRAINT_ACTIVE as i64);
    brna.def_property_ui_text(prop, "Active", "Constraint is the one being edited");
    prop = brna.def_property(srna, "influence", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("enforce"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Influence", "Amount of influence constraint will have on the final solution");
    brna.def_property_update(prop, NC_OBJECT | ND_CONSTRAINT, Some("rna_Constraint_update"));
    prop = brna.def_property(srna, "error_location", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("lin_error"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Lin error", "Amount of residual error in Blender space unit for constraints that work on position");
    prop = brna.def_property(srna, "error_rotation", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("rot_error"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Rotation error", "Amount of residual error in radians for constraints that work on orientation");
    brna.define_lib_overridable(false);
    rna_def_constrainttarget(brna);
    rna_def_constrainttarget_bone(brna);
    rna_def_constraint_childof(brna);
    rna_def_constraint_armature_deform(brna);
    rna_def_constraint_stretch_to(brna);
    rna_def_constraint_follow_path(brna);
    rna_def_constraint_locked_track(brna);
    rna_def_constraint_action(brna);
    rna_def_constraint_size_like(brna);
    rna_def_constraint_same_volume(brna);
    rna_def_constraint_locate_like(brna);
    rna_def_constraint_rotate_like(brna);
    rna_def_constraint_transform_like(brna);
    rna_def_constraint_minmax(brna);
    rna_def_constraint_track_to(brna);
    rna_def_constraint_kinematic(brna);
    rna_def_constraint_clamp_to(brna);
    rna_def_constraint_distance_limit(brna);
    rna_def_constraint_size_limit(brna);
    rna_def_constraint_rotation_limit(brna);
    rna_def_constraint_location_limit(brna);
    rna_def_constraint_transform(brna);
    rna_def_constraint_shrinkwrap(brna);
    rna_def_constraint_damped_track(brna);
    rna_def_constraint_spline_ik(brna);
    rna_def_constraint_pivot(brna);
    rna_def_constraint_follow_track(brna);
    rna_def_constraint_camera_solver(brna);
    rna_def_constraint_object_solver(brna);
    rna_def_constraint_transform_cache(brna);
    rna_def_constraint_geometry_attribute(brna);
}
