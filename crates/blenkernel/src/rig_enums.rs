// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesdna/DNA_armature_types.h, DNA_action_types.h,
// DNA_constraint_types.h, DNA_curve_enums.h, DNA_key_types.h, DNA_object_types.h and
// DNA_modifier_enums.h (v5.3.1): the values rigs store, under their own names.

//! The numbers stored in armatures, poses, constraints, legacy curves, shape keys and objects.
//! Their types are those of the DNA members that hold them.

#![allow(clippy::identity_op)]

// From DNA_armature_types.h.

// `eArmature_Flag`.
pub const ARM_RESTPOS: i32 = 1 << 0;
/// XRAY is here only for backwards converting
pub const ARM_FLAG_UNUSED_1: i32 = 1 << 1;
pub const ARM_DRAWAXES: i32 = 1 << 2;
pub const ARM_DRAWNAMES: i32 = 1 << 3;
pub const ARM_DRAW_RELATION_FROM_HEAD: i32 = 1 << 5;
pub const ARM_BCOLL_SOLO_ACTIVE: i32 = 1 << 6;
/// cleared
pub const ARM_FLAG_UNUSED_7: i32 = 1 << 7;
pub const ARM_MIRROR_EDIT: i32 = 1 << 8;
pub const ARM_FLAG_UNUSED_9: i32 = 1 << 9;
/// Made option negative, for backwards compatibility.
pub const ARM_NO_CUSTOM: i32 = 1 << 10;
/// Draw custom colors.
pub const ARM_COL_CUSTOM: i32 = 1 << 11;
/// When ghosting, only show selected bones (this should belong to ghostflag instead).
pub const ARM_FLAG_UNUSED_12: i32 = 1 << 12;
/// Dope-sheet channel is expanded
pub const ARM_DS_EXPAND: i32 = 1 << 13;
/// Other objects are used for visualizing various states (hack for efficient updates).
pub const ARM_HAS_VIZ_DEPS: i32 = 1 << 14;

// `eArmature_DeformFlag`.
pub const ARM_DEF_VGROUP: i16 = 1 << 0;
pub const ARM_DEF_ENVELOPE: i16 = 1 << 1;
pub const ARM_DEF_QUATERNION: i16 = 1 << 2;
/// deprecated
pub const ARM_DEF_B_BONE_REST: i16 = 1 << 3;
pub const ARM_DEF_INVERT_VGROUP: i16 = 1 << 4;

// `eBone_Flag`.
pub const BONE_SELECTED: i32 = 1 << 0;
pub const BONE_ROOTSEL: i32 = 1 << 1;
pub const BONE_TIPSEL: i32 = 1 << 2;
/// Used instead of BONE_SELECTED during transform (clear before use)
pub const BONE_TRANSFORM: i32 = 1 << 3;
/// When bone has a parent, connect head of bone to parent's tail.
pub const BONE_CONNECTED: i32 = 1 << 4;
/// Hidden Bones when drawing PoseChannels. When set BONE_SELECTED must be cleared.
pub const BONE_HIDDEN_P: i32 = 1 << 6;
/// For detecting cyclic dependencies
pub const BONE_DONE: i32 = 1 << 7;
/// active is on mouse clicks only - deprecated, ONLY USE FOR DRAWING
pub const BONE_DRAW_ACTIVE: i32 = 1 << 8;
/// No parent rotation or scale
pub const BONE_HINGE: i32 = 1 << 9;
/// Hidden Bones when drawing Armature edit-mode. When set, selection flags (BONE_SELECTED, BONE_ROOTSEL & BONE_TIPSEL) must be cleared.
pub const BONE_HIDDEN_A: i32 = 1 << 10;
/// multiplies vgroup with envelope
pub const BONE_MULT_VG_ENV: i32 = 1 << 11;
/// bone doesn't deform geometry
pub const BONE_NO_DEFORM: i32 = 1 << 12;
/// set to prevent destruction of its unkeyframed pose (after transform)
pub const BONE_UNKEYED: i32 = 1 << 13;
/// set to prevent hinge child bones from influencing the transform center
pub const BONE_HINGE_CHILD_TRANSFORM: i32 = 1 << 14;
/// No parent scale
pub const BONE_NO_SCALE: i32 = 1 << 15;
/// bone should be drawn as OB_WIRE, regardless of draw-types of view+armature
pub const BONE_DRAWWIRE: i32 = 1 << 17;
/// when no parent, bone will not get cyclic offset
pub const BONE_NO_CYCLICOFFSET: i32 = 1 << 18;
/// bone transforms are locked in EditMode
pub const BONE_EDITMODE_LOCKED: i32 = 1 << 19;
/// Indicates that a parent is also being transformed
pub const BONE_TRANSFORM_CHILD: i32 = 1 << 20;
/// bone cannot be selected
pub const BONE_UNSELECTABLE: i32 = 1 << 21;
/// bone location is in armature space
pub const BONE_NO_LOCAL_LOCATION: i32 = 1 << 22;
/// object child will use relative transform (like deform)
pub const BONE_RELATIVE_PARENTING: i32 = 1 << 23;
/// it will add the parent end roll to the inroll
pub const BONE_ADD_PARENT_END_ROLL: i32 = 1 << 24;
/// this bone was transformed by the mirror function
pub const BONE_TRANSFORM_MIRROR: i32 = 1 << 25;
/// this bone is associated with a locked vertex group, ONLY USE FOR DRAWING
pub const BONE_DRAW_LOCKED_WEIGHT: i32 = 1 << 26;

// `eBone_InheritScaleMode`.
pub const BONE_INHERIT_SCALE_FULL: i8 = 0;
pub const BONE_INHERIT_SCALE_FIX_SHEAR: i8 = 1;
pub const BONE_INHERIT_SCALE_AVERAGE: i8 = 2;
pub const BONE_INHERIT_SCALE_NONE: i8 = 3;
pub const BONE_INHERIT_SCALE_NONE_LEGACY: i8 = 4;
pub const BONE_INHERIT_SCALE_ALIGNED: i8 = 5;

// `eBone_BBoneHandleType`.
/// Default mode based on parents & children.
pub const BBONE_HANDLE_AUTO: i8 = 0;
/// Custom handle in absolute position mode.
pub const BBONE_HANDLE_ABSOLUTE: i8 = 1;
/// Custom handle in relative position mode.
pub const BBONE_HANDLE_RELATIVE: i8 = 2;
/// Custom handle in tangent mode (use direction, not location).
pub const BBONE_HANDLE_TANGENT: i8 = 3;

// `eBone_BBoneMappingMode`.
/// Default mode that ignores the rest pose curvature.
pub const BBONE_MAPPING_STRAIGHT: i8 = 0;
/// Mode that takes the rest pose curvature into account.
pub const BBONE_MAPPING_CURVED: i8 = 1;

// `eBone_BBoneFlag`.
/// Add the parent Out roll to the In roll.
pub const BBONE_ADD_PARENT_END_ROLL: i32 = 1 << 0;
/// Multiply B-Bone easing values with Scale Length.
pub const BBONE_SCALE_EASING: i32 = 1 << 1;

// `eBone_BBoneHandleFlag`.
/// Use handle bone scaling for scale X.
pub const BBONE_HANDLE_SCALE_X: i16 = 1 << 0;
/// Use handle bone scaling for scale Y (length).
pub const BBONE_HANDLE_SCALE_Y: i16 = 1 << 1;
/// Use handle bone scaling for scale Z.
pub const BBONE_HANDLE_SCALE_Z: i16 = 1 << 2;
/// Use handle bone scaling for easing.
pub const BBONE_HANDLE_SCALE_EASE: i16 = 1 << 3;
/// Is handle scale required?
pub const BBONE_HANDLE_SCALE_ANY: i16 = 15;

// From DNA_action_types.h.

// `ePchan_Flag`.
/// When set and bPoseChan.custom_tx is not a nullptr, the gizmo will be drawn at the location and orientation of the custom_tx instead of this bone.
pub const POSE_TRANSFORM_AT_CUSTOM_TX: i16 = 1 << 4;
pub const POSE_TRANSFORM_AROUND_CUSTOM_TX: i16 = 1 << 5;
/// Marks the pose bone as selected. Do not set directly, use animrig::bone_select and animrig::bone_deselect instead.
pub const POSE_SELECTED: i16 = 1 << 6;
/// Even though root and tip selection is not used in pose mode, we still have to store that state in order to retain selection when switching back and forth between pose and edit mode.
pub const POSE_SELECTED_ROOT: i16 = 1 << 7;
pub const POSE_SELECTED_TIP: i16 = 1 << 8;
/// selection state should only be against `POSE_SELECTED`. Do not set directly, use animrig::bone_select and animrig::bone_deselect instead.
pub const POSE_SELECTED_ALL: i16 = 448;
pub const POSE_CHAIN: i16 = 1 << 9;
/// UNUSED
pub const POSE_DONE: i16 = 1 << 10;
pub const POSE_IKTREE: i16 = 1 << 13;
pub const POSE_HAS_IKS: i16 = 1 << 14;
pub const POSE_IKSPLINE: i16 = -32768;

// `ePchan_ConstFlag`.
/// Has IK constraint.
pub const PCHAN_HAS_IK: i8 = 1 << 0;
/// Has any constraint.
pub const PCHAN_HAS_CONST: i8 = 1 << 1;
/// Has (spline) IK constraint but no target is set.
pub const PCHAN_HAS_NO_TARGET: i8 = 1 << 3;
/// Has Spline IK constraint.
pub const PCHAN_HAS_SPLINEIK: i8 = 1 << 5;
/// Is part of a (non-spline) IK chain.
pub const PCHAN_INFLUENCED_BY_IK: i8 = 1 << 6;

// `ePchan_IkFlag`.
pub const BONE_IK_NO_XDOF: i16 = 1 << 0;
pub const BONE_IK_NO_YDOF: i16 = 1 << 1;
pub const BONE_IK_NO_ZDOF: i16 = 1 << 2;
pub const BONE_IK_XLIMIT: i16 = 1 << 3;
pub const BONE_IK_YLIMIT: i16 = 1 << 4;
pub const BONE_IK_ZLIMIT: i16 = 1 << 5;
pub const BONE_IK_ROTCTL: i16 = 1 << 6;
pub const BONE_IK_LINCTL: i16 = 1 << 7;
pub const BONE_IK_NO_XDOF_TEMP: i16 = 1 << 10;
pub const BONE_IK_NO_YDOF_TEMP: i16 = 1 << 11;
pub const BONE_IK_NO_ZDOF_TEMP: i16 = 1 << 12;

// `ePose_Flags`.
pub const POSE_RECALC: i16 = 1 << 0;
/// UNUSED
pub const POSE_CONSTRAINTS_TIMEDEPEND: i16 = 1 << 3;
pub const POSE_WAS_REBUILT: i16 = 1 << 5;
/// deprecated.
pub const POSE_FLAG_DEPRECATED: i16 = 1 << 6;
pub const POSE_CONSTRAINTS_NEED_UPDATE_FLAGS: i16 = 1 << 7;
pub const POSE_AUTO_IK: i16 = 1 << 8;
pub const POSE_MIRROR_EDIT: i16 = 1 << 9;
pub const POSE_MIRROR_RELATIVE: i16 = 1 << 10;

// `ePose_IKSolverType`.
pub const IKSOLVER_STANDARD: i32 = 0;
pub const IKSOLVER_ITASC: i32 = 1;

// From DNA_constraint_types.h.

// `eConstraintTargetFlag`.
/// Temporary target-struct that needs to be freed after use.
pub const CONSTRAINT_TAR_TEMP: i16 = 1 << 0;
/// Temporary target for the custom space reference.
pub const CONSTRAINT_TAR_CUSTOM_SPACE: i16 = 1 << 1;

// `eConstraintObType`.
/// string is ""
pub const CONSTRAINT_OBTYPE_OBJECT: i16 = 1;
/// string is bone-name
pub const CONSTRAINT_OBTYPE_BONE: i16 = 2;
/// string is vertex-group name
pub const CONSTRAINT_OBTYPE_VERT: i16 = 3;

// `eConstraint_IK_Type`.
/// 'standard' IK constraint: match position and/or orientation of target
pub const CONSTRAINT_IK_COPYPOSE: i16 = 0;
/// maintain distance with target
pub const CONSTRAINT_IK_DISTANCE: i16 = 1;

// `eGeometryAttributeConstraint_Flags`.
pub const APPLY_TARGET_TRANSFORM: u8 = 1 << 0;
pub const MIX_LOC: u8 = 1 << 1;
pub const MIX_ROT: u8 = 1 << 2;
pub const MIX_SCALE: u8 = 1 << 3;

// `Attribute_Domain`.
pub const CON_ATTRIBUTE_DOMAIN_POINT: u8 = 0;
pub const CON_ATTRIBUTE_DOMAIN_EDGE: u8 = 1;
pub const CON_ATTRIBUTE_DOMAIN_FACE: u8 = 2;
pub const CON_ATTRIBUTE_DOMAIN_FACE_CORNER: u8 = 3;
pub const CON_ATTRIBUTE_DOMAIN_CURVE: u8 = 4;
pub const CON_ATTRIBUTE_DOMAIN_INSTANCE: u8 = 5;

// `Attribute_Data_Type`.
pub const CON_ATTRIBUTE_VECTOR: u8 = 0;
pub const CON_ATTRIBUTE_QUATERNION: u8 = 1;
pub const CON_ATTRIBUTE_4X4MATRIX: u8 = 2;

// `Attribute_MixMode`.
pub const CON_ATTRIBUTE_MIX_REPLACE: u8 = 0;
pub const CON_ATTRIBUTE_MIX_BEFORE_SPLIT: u8 = 1;
pub const CON_ATTRIBUTE_MIX_AFTER_SPLIT: u8 = 2;
pub const CON_ATTRIBUTE_MIX_BEFORE_FULL: u8 = 3;
pub const CON_ATTRIBUTE_MIX_AFTER_FULL: u8 = 4;

// `eBConstraint_Types`.
/// Invalid/legacy constraint
pub const CONSTRAINT_TYPE_NULL: i16 = 0;
pub const CONSTRAINT_TYPE_CHILDOF: i16 = 1;
pub const CONSTRAINT_TYPE_TRACKTO: i16 = 2;
pub const CONSTRAINT_TYPE_KINEMATIC: i16 = 3;
pub const CONSTRAINT_TYPE_FOLLOWPATH: i16 = 4;
pub const CONSTRAINT_TYPE_ROTLIMIT: i16 = 5;
pub const CONSTRAINT_TYPE_LOCLIMIT: i16 = 6;
pub const CONSTRAINT_TYPE_SIZELIMIT: i16 = 7;
pub const CONSTRAINT_TYPE_ROTLIKE: i16 = 8;
pub const CONSTRAINT_TYPE_LOCLIKE: i16 = 9;
pub const CONSTRAINT_TYPE_SIZELIKE: i16 = 10;
pub const CONSTRAINT_TYPE_ACTION: i16 = 12;
pub const CONSTRAINT_TYPE_LOCKTRACK: i16 = 13;
pub const CONSTRAINT_TYPE_DISTLIMIT: i16 = 14;
pub const CONSTRAINT_TYPE_STRETCHTO: i16 = 15;
/// floor constraint
pub const CONSTRAINT_TYPE_MINMAX: i16 = 16;
pub const CONSTRAINT_TYPE_CLAMPTO: i16 = 18;
/// transformation (loc/rot/size -> loc/rot/size) constraint
pub const CONSTRAINT_TYPE_TRANSFORM: i16 = 19;
/// shrinkwrap (loc/rot) constraint
pub const CONSTRAINT_TYPE_SHRINKWRAP: i16 = 20;
/// Tracking constraint that minimizes twisting
pub const CONSTRAINT_TYPE_DAMPTRACK: i16 = 21;
pub const CONSTRAINT_TYPE_SPLINEIK: i16 = 22;
/// Copy transform matrix
pub const CONSTRAINT_TYPE_TRANSLIKE: i16 = 23;
/// Maintain volume during scaling
pub const CONSTRAINT_TYPE_SAMEVOL: i16 = 24;
pub const CONSTRAINT_TYPE_PIVOT: i16 = 25;
pub const CONSTRAINT_TYPE_FOLLOWTRACK: i16 = 26;
pub const CONSTRAINT_TYPE_CAMERASOLVER: i16 = 27;
pub const CONSTRAINT_TYPE_OBJECTSOLVER: i16 = 28;
pub const CONSTRAINT_TYPE_TRANSFORM_CACHE: i16 = 29;
pub const CONSTRAINT_TYPE_ARMATURE: i16 = 30;
pub const CONSTRAINT_TYPE_GEOMETRY_ATTRIBUTE: i16 = 31;
pub const NUM_CONSTRAINT_TYPES: i16 = 32;

// `eBConstraint_Flags`.
pub const CONSTRAINT_EXPAND_DEPRECATED: i16 = 1 << 0;
pub const CONSTRAINT_DISABLE: i16 = 1 << 2;
pub const CONSTRAINT_ACTIVE: i16 = 1 << 4;
pub const CONSTRAINT_SPACEONCE: i16 = 1 << 6;
pub const CONSTRAINT_OWN_IPO: i16 = 1 << 7;
pub const CONSTRAINT_OFF: i16 = 1 << 9;
pub const CONSTRAINT_BBONE_SHAPE: i16 = 1 << 10;
pub const CONSTRAINT_OVERRIDE_LIBRARY_LOCAL: i16 = 1 << 11;
pub const CONSTRAINT_BBONE_SHAPE_FULL: i16 = 1 << 12;

// `eBConstraint_SpaceTypes`.
/// Default for all - world-space.
pub const CONSTRAINT_SPACE_WORLD: i8 = 0;
/// For all - custom space.
pub const CONSTRAINT_SPACE_CUSTOM: i8 = 5;
/// For objects (relative to parent/without parent influence), for bones (along normals of bone, without parent/rest-positions).
pub const CONSTRAINT_SPACE_LOCAL: i8 = 1;
/// For posechannels - pose space.
pub const CONSTRAINT_SPACE_POSE: i8 = 2;
/// For posechannels - local with parent.
pub const CONSTRAINT_SPACE_PARLOCAL: i8 = 3;
/// For posechannels - local converted to the owner bone orientation.
pub const CONSTRAINT_SPACE_OWNLOCAL: i8 = 6;
/// For files from between 2.43-2.46 (should have been parlocal).
pub const CONSTRAINT_SPACE_INVALID: i8 = 4;

// `eConstraint_EulerOrder`.
/// Automatic euler mode.
pub const CONSTRAINT_EULER_AUTO: i8 = 0;
/// Explicit euler rotation modes - must sync with BLI_math_rotation_c.hh defines.
pub const CONSTRAINT_EULER_XYZ: i8 = 1;
pub const CONSTRAINT_EULER_XZY: i8 = 2;
pub const CONSTRAINT_EULER_YXZ: i8 = 3;
pub const CONSTRAINT_EULER_YZX: i8 = 4;
pub const CONSTRAINT_EULER_ZXY: i8 = 5;
pub const CONSTRAINT_EULER_ZYX: i8 = 6;

// `eCopyRotation_Flags`.
pub const ROTLIKE_X: i32 = 1 << 0;
pub const ROTLIKE_Y: i32 = 1 << 1;
pub const ROTLIKE_Z: i32 = 1 << 2;
pub const ROTLIKE_X_INVERT: i32 = 1 << 4;
pub const ROTLIKE_Y_INVERT: i32 = 1 << 5;
pub const ROTLIKE_Z_INVERT: i32 = 1 << 6;
pub const ROTLIKE_OFFSET: i32 = 1 << 7;

// `eCopyRotation_MixMode`.
pub const ROTLIKE_MIX_REPLACE: i8 = 0;
pub const ROTLIKE_MIX_OFFSET: i8 = 1;
pub const ROTLIKE_MIX_ADD: i8 = 2;
pub const ROTLIKE_MIX_BEFORE: i8 = 3;
pub const ROTLIKE_MIX_AFTER: i8 = 4;

// `eCopyLocation_Flags`.
pub const LOCLIKE_X: i32 = 1 << 0;
pub const LOCLIKE_Y: i32 = 1 << 1;
pub const LOCLIKE_Z: i32 = 1 << 2;
/// LOCLIKE_TIP is a deprecated option... use headtail=1.0f instead
pub const LOCLIKE_TIP: i32 = 1 << 3;
pub const LOCLIKE_X_INVERT: i32 = 1 << 4;
pub const LOCLIKE_Y_INVERT: i32 = 1 << 5;
pub const LOCLIKE_Z_INVERT: i32 = 1 << 6;
pub const LOCLIKE_OFFSET: i32 = 1 << 7;

// `eCopyScale_Flags`.
pub const SIZELIKE_X: i32 = 1 << 0;
pub const SIZELIKE_Y: i32 = 1 << 1;
pub const SIZELIKE_Z: i32 = 1 << 2;
pub const SIZELIKE_OFFSET: i32 = 1 << 3;
pub const SIZELIKE_MULTIPLY: i32 = 1 << 4;
pub const SIZELIKE_UNIFORM: i32 = 1 << 5;

// `eCopyTransforms_Flags`.
pub const TRANSLIKE_REMOVE_TARGET_SHEAR: i32 = 1 << 0;

// `eCopyTransforms_MixMode`.
pub const TRANSLIKE_MIX_REPLACE: i8 = 0;
pub const TRANSLIKE_MIX_BEFORE: i8 = 1;
pub const TRANSLIKE_MIX_AFTER: i8 = 2;
pub const TRANSLIKE_MIX_BEFORE_SPLIT: i8 = 3;
pub const TRANSLIKE_MIX_AFTER_SPLIT: i8 = 4;
pub const TRANSLIKE_MIX_BEFORE_FULL: i8 = 5;
pub const TRANSLIKE_MIX_AFTER_FULL: i8 = 6;

// `eTransform_ToFrom`.
pub const TRANS_LOCATION: i16 = 0;
pub const TRANS_ROTATION: i16 = 1;
pub const TRANS_SCALE: i16 = 2;

// `eTransform_MixModeLoc`.
pub const TRANS_MIXLOC_ADD: i8 = 0;
pub const TRANS_MIXLOC_REPLACE: i8 = 1;

// `eTransform_MixModeRot`.
pub const TRANS_MIXROT_ADD: i8 = 0;
pub const TRANS_MIXROT_REPLACE: i8 = 1;
pub const TRANS_MIXROT_BEFORE: i8 = 2;
pub const TRANS_MIXROT_AFTER: i8 = 3;

// `eTransform_MixModeScale`.
pub const TRANS_MIXSCALE_REPLACE: i8 = 0;
pub const TRANS_MIXSCALE_MULTIPLY: i8 = 1;

// `eSameVolume_Axis`.
pub const SAMEVOL_X: i8 = 0;
pub const SAMEVOL_Y: i8 = 1;
pub const SAMEVOL_Z: i8 = 2;

// `eSameVolume_Mode`.
pub const SAMEVOL_STRICT: i8 = 0;
pub const SAMEVOL_UNIFORM: i8 = 1;
pub const SAMEVOL_SINGLE_AXIS: i8 = 2;

// `eActionConstraint_Flags`.
pub const ACTCON_BONE_USE_OBJECT_ACTION: i32 = 1 << 0;
pub const ACTCON_USE_EVAL_TIME: i32 = 1 << 1;

// `eActionConstraint_MixMode`.
pub const ACTCON_MIX_REPLACE: i8 = 6;
pub const ACTCON_MIX_AFTER_FULL: i8 = 0;
pub const ACTCON_MIX_BEFORE_FULL: i8 = 3;
pub const ACTCON_MIX_AFTER: i8 = 1;
pub const ACTCON_MIX_BEFORE: i8 = 2;
pub const ACTCON_MIX_AFTER_SPLIT: i8 = 4;
pub const ACTCON_MIX_BEFORE_SPLIT: i8 = 5;

// `eLockAxis_Modes`.
pub const LOCK_X: i32 = 0;
pub const LOCK_Y: i32 = 1;
pub const LOCK_Z: i32 = 2;

// `eUpAxis_Modes`.
pub const UP_X: i32 = 0;
pub const UP_Y: i32 = 1;
pub const UP_Z: i32 = 2;

// `eTrackToAxis_Modes`.
pub const TRACK_X: i32 = 0;
pub const TRACK_Y: i32 = 1;
pub const TRACK_Z: i32 = 2;
pub const TRACK_N_X: i32 = 3;
pub const TRACK_N_Y: i32 = 4;
pub const TRACK_N_Z: i32 = 5;

// `eShrinkwrap_Flags`.
pub const CON_SHRINKWRAP_PROJECT_OPPOSITE: i8 = 1 << 0;
pub const CON_SHRINKWRAP_PROJECT_INVERT_CULL: i8 = 1 << 1;
pub const CON_SHRINKWRAP_TRACK_NORMAL: i8 = 1 << 2;
pub const CON_SHRINKWRAP_PROJECT_CULL_FRONTFACE: i8 = 1 << 3;
pub const CON_SHRINKWRAP_PROJECT_CULL_BACKFACE: i8 = 1 << 4;

// `eFollowPath_Flags`.
pub const FOLLOWPATH_FOLLOW: i32 = 1 << 0;
pub const FOLLOWPATH_STATIC: i32 = 1 << 1;
pub const FOLLOWPATH_RADIUS: i32 = 1 << 2;

// `eTrackTo_Flags`.
pub const TARGET_Z_UP: i32 = 1 << 0;

// `eStretchTo_VolMode`.
pub const VOLUME_XZ: i32 = 0;
pub const VOLUME_X: i32 = 1;
pub const VOLUME_Z: i32 = 2;
pub const NO_VOLUME: i32 = 3;

// `eStretchTo_PlaneMode`.
pub const PLANE_X: i32 = 0;
pub const SWING_Y: i32 = 1;
pub const PLANE_Z: i32 = 2;

// `eClampTo_Modes`.
pub const CLAMPTO_AUTO: i32 = 0;
pub const CLAMPTO_X: i32 = 1;
pub const CLAMPTO_Y: i32 = 2;
pub const CLAMPTO_Z: i32 = 3;

// `eClampTo_Flags`.
pub const CLAMPTO_CYCLIC: i32 = 1 << 0;

// `eKinematic_Flags`.
pub const CONSTRAINT_IK_TIP: i16 = 1 << 0;
pub const CONSTRAINT_IK_ROT: i16 = 1 << 1;
pub const CONSTRAINT_IK_AUTO: i16 = 1 << 2;
pub const CONSTRAINT_IK_TEMP: i16 = 1 << 3;
pub const CONSTRAINT_IK_STRETCH: i16 = 1 << 4;
pub const CONSTRAINT_IK_POS: i16 = 1 << 5;
pub const CONSTRAINT_IK_SETANGLE: i16 = 1 << 6;
pub const CONSTRAINT_IK_GETANGLE: i16 = 1 << 7;
pub const CONSTRAINT_IK_NO_POS_X: i16 = 1 << 8;
pub const CONSTRAINT_IK_NO_POS_Y: i16 = 1 << 9;
pub const CONSTRAINT_IK_NO_POS_Z: i16 = 1 << 10;
pub const CONSTRAINT_IK_NO_ROT_X: i16 = 1 << 11;
pub const CONSTRAINT_IK_NO_ROT_Y: i16 = 1 << 12;
pub const CONSTRAINT_IK_NO_ROT_Z: i16 = 1 << 13;
pub const CONSTRAINT_IK_TARGETAXIS: i16 = 1 << 14;

// `eSplineIK_Flags`.
/// Chain has been attached to spline.
pub const CONSTRAINT_SPLINEIK_BOUND: i16 = 1 << 0;
/// Root of chain is not influenced by the constraint.
pub const CONSTRAINT_SPLINEIK_NO_ROOT: i16 = 1 << 1;
/// Bones in the chain should not scale to fit the curve.
pub const CONSTRAINT_SPLINEIK_SCALE_LIMITED: i16 = 1 << 2;
/// Evenly distribute the bones along the path regardless of length.
pub const CONSTRAINT_SPLINEIK_EVENSPLITS: i16 = 1 << 3;
/// Don't adjust the X and Z scaling of the bones by the curve radius.
pub const CONSTRAINT_SPLINEIK_NO_CURVERAD: i16 = 1 << 4;
/// For "volumetric" XZ scale mode, limit the minimum or maximum scale values.
pub const CONSTRAINT_SPLINEIK_USE_BULGE_MIN: i16 = 1 << 5;
pub const CONSTRAINT_SPLINEIK_USE_BULGE_MAX: i16 = 1 << 6;
/// Apply volume preservation over original scaling of the bone.
pub const CONSTRAINT_SPLINEIK_USE_ORIGINAL_SCALE: i16 = 1 << 7;

// `eSplineIK_XZScaleModes`.
/// No X/Z scaling.
pub const CONSTRAINT_SPLINEIK_XZS_NONE: i16 = 0;
/// Bones in the chain should take their X/Z scales from the original scaling.
pub const CONSTRAINT_SPLINEIK_XZS_ORIGINAL: i16 = 1;
/// X/Z scales are the inverse of the Y-scale.
pub const CONSTRAINT_SPLINEIK_XZS_INVERSE: i16 = 2;
/// X/Z scales are computed using a volume preserving technique (from Stretch To constraint).
pub const CONSTRAINT_SPLINEIK_XZS_VOLUMETRIC: i16 = 3;

// `eSplineIK_YScaleModes`.
/// No Y scaling.
pub const CONSTRAINT_SPLINEIK_YS_NONE: i16 = 0;
/// Bones in the chain should be scaled to fit the length of the curve.
pub const CONSTRAINT_SPLINEIK_YS_FIT_CURVE: i16 = 1;
/// Bones in the chain should take their y scales from the original scaling.
pub const CONSTRAINT_SPLINEIK_YS_ORIGINAL: i16 = 2;

// `eArmature_Flags`.
/// use dual quaternion blending
pub const CONSTRAINT_ARMATURE_QUATERNION: i32 = 1 << 0;
/// use envelopes
pub const CONSTRAINT_ARMATURE_ENVELOPE: i32 = 1 << 1;
/// use current bone location
pub const CONSTRAINT_ARMATURE_CUR_LOCATION: i32 = 1 << 2;

// `eFloor_Flags`.
pub const MINMAX_USEROT: i32 = 1 << 2;

// `eTransformLimits_Flags2`.
pub const LIMIT_TRANSFORM: i16 = 1 << 1;

// `eTransformLimits_Flags`.
pub const LIMIT_XMIN: i16 = 1 << 0;
pub const LIMIT_XMAX: i16 = 1 << 1;
pub const LIMIT_YMIN: i16 = 1 << 2;
pub const LIMIT_YMAX: i16 = 1 << 3;
pub const LIMIT_ZMIN: i16 = 1 << 4;
pub const LIMIT_ZMAX: i16 = 1 << 5;

// `eRotLimit_Flags`.
pub const LIMIT_XROT: i16 = 1 << 0;
pub const LIMIT_YROT: i16 = 1 << 1;
pub const LIMIT_ZROT: i16 = 1 << 2;
pub const LIMIT_ROT_LEGACY_BEHAVIOR: i16 = 1 << 3;

// `eDistLimit_Flag`.
pub const LIMITDIST_USESOFT: i16 = 1 << 0;
pub const LIMITDIST_TRANSFORM: i16 = 1 << 1;

// `eDistLimit_Modes`.
pub const LIMITDIST_INSIDE: i16 = 0;
pub const LIMITDIST_OUTSIDE: i16 = 1;
pub const LIMITDIST_ONSURFACE: i16 = 2;

// `eChildOf_Flags`.
pub const CHILDOF_LOCX: i32 = 1 << 0;
pub const CHILDOF_LOCY: i32 = 1 << 1;
pub const CHILDOF_LOCZ: i32 = 1 << 2;
pub const CHILDOF_ROTX: i32 = 1 << 3;
pub const CHILDOF_ROTY: i32 = 1 << 4;
pub const CHILDOF_ROTZ: i32 = 1 << 5;
pub const CHILDOF_SIZEX: i32 = 1 << 6;
pub const CHILDOF_SIZEY: i32 = 1 << 7;
pub const CHILDOF_SIZEZ: i32 = 1 << 8;
pub const CHILDOF_ALL: i32 = 511;
pub const CHILDOF_SET_INVERSE: i32 = 1 << 9;

// `ePivotConstraint_Axis`.
/// Do not consider this activity-clamping.
pub const PIVOTCON_AXIS_NONE: i16 = -1;
/// Consider -VE X-axis rotations.
pub const PIVOTCON_AXIS_X_NEG: i16 = 0;
/// Consider -VE Y-axis rotations.
pub const PIVOTCON_AXIS_Y_NEG: i16 = 1;
/// Consider -VE Z-axis rotations.
pub const PIVOTCON_AXIS_Z_NEG: i16 = 2;
/// Consider +VE X-axis rotations.
pub const PIVOTCON_AXIS_X: i16 = 3;
/// Consider +VE Y-axis rotations.
pub const PIVOTCON_AXIS_Y: i16 = 4;
/// Consider +VE Z-axis rotations.
pub const PIVOTCON_AXIS_Z: i16 = 5;

// `ePivotConstraint_Flag`.
pub const PIVOTCON_FLAG_OFFSET_ABS: i16 = 1 << 0;
pub const PIVOTCON_FLAG_ROTACT_NEG: i16 = 1 << 1;

// `eFollowTrack_Flags`.
pub const FOLLOWTRACK_ACTIVECLIP: i32 = 1 << 0;
pub const FOLLOWTRACK_USE_3D_POSITION: i32 = 1 << 1;
pub const FOLLOWTRACK_USE_UNDISTORTION: i32 = 1 << 2;

// `eFollowTrack_FrameMethod`.
pub const FOLLOWTRACK_FRAME_STRETCH: i32 = 0;
pub const FOLLOWTRACK_FRAME_FIT: i32 = 1;
pub const FOLLOWTRACK_FRAME_CROP: i32 = 2;

// `eCameraSolver_Flags`.
pub const CAMERASOLVER_ACTIVECLIP: i32 = 1 << 0;

// `eObjectSolver_Flags`.
pub const OBJECTSOLVER_ACTIVECLIP: i32 = 1 << 0;
pub const OBJECTSOLVER_SET_INVERSE: i32 = 1 << 1;

// `eStretchTo_Flags`.
pub const STRETCHTOCON_USE_BULGE_MIN: i32 = 1 << 0;
pub const STRETCHTOCON_USE_BULGE_MAX: i32 = 1 << 1;

// From DNA_curve_enums.h.

// `eCurveFlag`.
pub const CU_3D: i32 = 1 << 0;
pub const CU_FRONT: i32 = 1 << 1;
pub const CU_BACK: i32 = 1 << 2;
pub const CU_PATH: i32 = 1 << 3;
pub const CU_FOLLOW: i32 = 1 << 4;
pub const CU_PATH_CLAMP: i32 = 1 << 5;
pub const CU_DEFORM_BOUNDS_OFF: i32 = 1 << 6;
/// DEPRECATED
pub const CU_STRETCH: i32 = 1 << 7;
/// Font: no filling inside editmode
pub const CU_FAST: i32 = 1 << 9;
pub const CU_DS_EXPAND: i32 = 1 << 11;
/// make use of the path radius if this is enabled (default for new curves)
pub const CU_PATH_RADIUS: i32 = 1 << 12;
/// fill bevel caps
pub const CU_FILL_CAPS: i32 = 1 << 14;
/// map taper object to beveled area
pub const CU_MAP_TAPER: i32 = 1 << 15;

// `eCurveBevfacMapping`.
pub const CU_BEVFAC_MAP_RESOLU: i8 = 0;
pub const CU_BEVFAC_MAP_SEGMENT: i8 = 1;
pub const CU_BEVFAC_MAP_SPLINE: i8 = 2;

// `eCurveBevelMode`.
pub const CU_BEV_MODE_ROUND: i8 = 0;
pub const CU_BEV_MODE_OBJECT: i8 = 1;
pub const CU_BEV_MODE_CURVE_PROFILE: i8 = 2;

// `eCurveTaperRadiusMode`.
pub const CU_TAPER_RADIUS_OVERRIDE: i8 = 0;
pub const CU_TAPER_RADIUS_MULTIPLY: i8 = 1;
pub const CU_TAPER_RADIUS_ADD: i8 = 2;

// `CurveFillSolverType`, `CurveFillRuleType`.
pub const CU_FILL_SOLVER_SWEEP_LINE: i8 = 0;
pub const CU_FILL_SOLVER_CDT: i8 = 1;
pub const CU_FILL_RULE_EVEN_ODD: i8 = 0;
pub const CU_FILL_RULE_NONZERO: i8 = 1;

/// `Nurb.flag`: shaded smoothly.
pub const CU_SMOOTH: i16 = 1 << 0;

// `eCurveTwistMode`.
/// not used yet
pub const CU_TWIST_Z_UP: i16 = 0;
pub const CU_TWIST_MINIMUM: i16 = 3;
pub const CU_TWIST_TANGENT: i16 = 4;

// `eNurbType`.
pub const CU_POLY: i16 = 0;
pub const CU_BEZIER: i16 = 1;
pub const CU_NURBS: i16 = 4;
pub const CU_TYPE: i16 = 5;
pub const CU_PRIMITIVE: i16 = 3840;
pub const CU_PRIM_CURVE: i16 = 256;
pub const CU_PRIM_CIRCLE: i16 = 512;
pub const CU_PRIM_PATCH: i16 = 768;
pub const CU_PRIM_TUBE: i16 = 1024;
pub const CU_PRIM_SPHERE: i16 = 1280;
pub const CU_PRIM_DONUT: i16 = 1536;
pub const CU_PRIM_PATH: i16 = 1792;

// `eNurbKnotFlag`.
pub const CU_NURB_CYCLIC: i16 = 1 << 0;
pub const CU_NURB_ENDPOINT: i16 = 1 << 1;
pub const CU_NURB_BEZIER: i16 = 1 << 2;
pub const CU_NURB_CUSTOM: i16 = 1 << 3;

// From DNA_key_types.h.

// `ShapekeyContainerType`.
pub const KEY_NORMAL: i8 = 0;
pub const KEY_RELATIVE: i8 = 1;

// `ShapekeyContainerFlag`.
pub const KEY_DS_EXPAND: i16 = 1;

// `KeyInterpolationType`.
pub const KEY_LINEAR: i16 = 0;
pub const KEY_CARDINAL: i16 = 1;
pub const KEY_BSPLINE: i16 = 2;
pub const KEY_CATMULL_ROM: i16 = 3;

// `KeyBlockFlag`.
pub const KEYBLOCK_MUTE: i16 = 1 << 0;
pub const KEYBLOCK_SEL: i16 = 1 << 1;
pub const KEYBLOCK_LOCKED: i16 = 1 << 2;
pub const KEYBLOCK_LOCKED_SHAPE: i16 = 1 << 3;

// From DNA_object_types.h.

// `ObjectType`.
pub const OB_EMPTY: i16 = 0;
pub const OB_MESH: i16 = 1;
/// Curve object is still used but replaced by "Curves" for the future (see 95355).
pub const OB_CURVES_LEGACY: i16 = 2;
pub const OB_SURF: i16 = 3;
pub const OB_FONT: i16 = 4;
pub const OB_MBALL: i16 = 5;
pub const OB_LAMP: i16 = 10;
pub const OB_CAMERA: i16 = 11;
pub const OB_SPEAKER: i16 = 12;
pub const OB_LIGHTPROBE: i16 = 13;
pub const OB_LATTICE: i16 = 22;
pub const OB_ARMATURE: i16 = 25;
pub const OB_GPENCIL_LEGACY: i16 = 26;
pub const OB_CURVES: i16 = 27;
pub const OB_POINTCLOUD: i16 = 28;
pub const OB_VOLUME: i16 = 29;
pub const OB_GREASE_PENCIL: i16 = 30;
pub const OB_TYPE_MAX: i16 = 31;

// `eObject_Partype`.
pub const PAROBJECT: i16 = 0;
pub const PARSKEL: i16 = 4;
pub const PARVERT1: i16 = 5;
pub const PARVERT3: i16 = 6;
pub const PARBONE: i16 = 7;
/// Mask for the parent type bits.
pub const PARTYPE: i16 = 15;

// `eObject_Axis`.
pub const OB_POSX: i16 = 0;
pub const OB_POSY: i16 = 1;
pub const OB_POSZ: i16 = 2;
pub const OB_NEGX: i16 = 3;
pub const OB_NEGY: i16 = 4;
pub const OB_NEGZ: i16 = 5;

// `eObject_ProtectFlag`.
pub const OB_LOCK_LOCX: i16 = 1 << 0;
pub const OB_LOCK_LOCY: i16 = 1 << 1;
pub const OB_LOCK_LOCZ: i16 = 1 << 2;
pub const OB_LOCK_LOC: i16 = 7;
pub const OB_LOCK_ROTX: i16 = 1 << 3;
pub const OB_LOCK_ROTY: i16 = 1 << 4;
pub const OB_LOCK_ROTZ: i16 = 1 << 5;
pub const OB_LOCK_ROT: i16 = 56;
pub const OB_LOCK_SCALEX: i16 = 1 << 6;
pub const OB_LOCK_SCALEY: i16 = 1 << 7;
pub const OB_LOCK_SCALEZ: i16 = 1 << 8;
pub const OB_LOCK_SCALE: i16 = 448;
pub const OB_LOCK_ROTW: i16 = 1 << 9;
pub const OB_LOCK_ROT4D: i16 = 1 << 10;

// From DNA_modifier_enums.h.

// `eShrinkwrap_Type`.
pub const MOD_SHRINKWRAP_NEAREST_SURFACE: i16 = 0;
pub const MOD_SHRINKWRAP_PROJECT: i16 = 1;
pub const MOD_SHRINKWRAP_NEAREST_VERTEX: i16 = 2;
pub const MOD_SHRINKWRAP_TARGET_PROJECT: i16 = 3;

// `eShrinkwrap_Mode`.
/// Move vertex to the surface of the target object (keepDist towards original position)
pub const MOD_SHRINKWRAP_ON_SURFACE: i8 = 0;
/// Move the vertex inside the target object; don't change if already inside
pub const MOD_SHRINKWRAP_INSIDE: i8 = 1;
/// Move the vertex outside the target object; don't change if already outside
pub const MOD_SHRINKWRAP_OUTSIDE: i8 = 2;
/// Move vertex to the surface of the target object, with keepDist towards the outside
pub const MOD_SHRINKWRAP_OUTSIDE_SURFACE: i8 = 3;
/// Move vertex to the surface of the target object, with keepDist along the normal
pub const MOD_SHRINKWRAP_ABOVE_SURFACE: i8 = 4;

// `eShrinkwrap_ProjAxis`.
/// projection over normal is used if no axis is selected
pub const MOD_SHRINKWRAP_PROJECT_OVER_NORMAL: i8 = 0;
pub const MOD_SHRINKWRAP_PROJECT_OVER_X_AXIS: i8 = 1 << 0;
pub const MOD_SHRINKWRAP_PROJECT_OVER_Y_AXIS: i8 = 1 << 1;
pub const MOD_SHRINKWRAP_PROJECT_OVER_Z_AXIS: i8 = 1 << 2;
