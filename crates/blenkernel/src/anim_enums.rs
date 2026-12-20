// SPDX-FileCopyrightText: 2009 Blender Authors, Joshua Leung. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesdna/DNA_anim_enums.h, DNA_curve_enums.h and
// DNA_action_types.h (v5.3.1): the values the animation data stores, under their own names.

//! The numbers stored in animation data: interpolations, handle types, modifier and driver types,
//! NLA modes and the flags of each. Their types are those of the DNA members that hold them.

#![allow(clippy::identity_op)]

/// When `active_keyframe_index` is this, the F-Curve has no active keyframe.
pub const FCURVE_ACTIVE_KEYFRAME_NONE: i32 = -1;
/// The most targets a driver variable can have.
pub const MAX_DRIVER_TARGETS: usize = 8;
/// Where the handles of an Action's slots start counting.
pub const DNA_DEFAULT_ACTION_LAST_SLOT_HANDLE: i32 = 0x3762_7bf5;

// `eFModifier_Types`.
pub const FMODIFIER_TYPE_NULL: i16 = 0;
pub const FMODIFIER_TYPE_GENERATOR: i16 = 1;
pub const FMODIFIER_TYPE_FN_GENERATOR: i16 = 2;
pub const FMODIFIER_TYPE_ENVELOPE: i16 = 3;
pub const FMODIFIER_TYPE_CYCLES: i16 = 4;
pub const FMODIFIER_TYPE_NOISE: i16 = 5;
/// Was never implemented, removed in 123906.
pub const FMODIFIER_TYPE_FILTER: i16 = 6;
/// Was never implemented, removed in 123906.
pub const FMODIFIER_TYPE_PYTHON: i16 = 7;
pub const FMODIFIER_TYPE_LIMITS: i16 = 8;
pub const FMODIFIER_TYPE_STEPPED: i16 = 9;
pub const FMODIFIER_TYPE_SMOOTH: i16 = 10;
pub const FMODIFIER_NUM_TYPES: i16 = 11;

// `eFModifier_Flags`.
/// Modifier is not able to be evaluated for some reason, and should be skipped (internal).
pub const FMODIFIER_FLAG_DISABLED: i16 = 1 << 0;
/// Modifier's data is expanded (in UI). Deprecated, use `ui_expand_flag`.
pub const FMODIFIER_FLAG_EXPANDED: i16 = 1 << 1;
/// Modifier is active one (in UI) for editing purposes.
pub const FMODIFIER_FLAG_ACTIVE: i16 = 1 << 2;
/// User wants modifier to be skipped.
pub const FMODIFIER_FLAG_MUTED: i16 = 1 << 3;
/// Restrict range that F-Modifier can be considered over.
pub const FMODIFIER_FLAG_RANGERESTRICT: i16 = 1 << 4;
/// Use influence control.
pub const FMODIFIER_FLAG_USEINFLUENCE: i16 = 1 << 5;

// `eFMod_Generator_Modes`.
pub const FCM_GENERATOR_POLYNOMIAL: i32 = 0;
pub const FCM_GENERATOR_POLYNOMIAL_FACTORISED: i32 = 1;

// `eFMod_Generator_Flags`.
pub const FCM_GENERATOR_ADDITIVE: i32 = 1 << 0;

// `eFMod_Generator_Functions`.
pub const FCM_GENERATOR_FN_SIN: i32 = 0;
pub const FCM_GENERATOR_FN_COS: i32 = 1;
pub const FCM_GENERATOR_FN_TAN: i32 = 2;
pub const FCM_GENERATOR_FN_SQRT: i32 = 3;
pub const FCM_GENERATOR_FN_LN: i32 = 4;
pub const FCM_GENERATOR_FN_SINC: i32 = 5;

// `eFMod_Cycling_Modes`.
/// don't do anything
pub const FCM_EXTRAPOLATE_NONE: i16 = 0;
/// repeat keyframe range as-is
pub const FCM_EXTRAPOLATE_CYCLIC: i16 = 1;
/// repeat keyframe range, but with offset based on gradient between values
pub const FCM_EXTRAPOLATE_CYCLIC_OFFSET: i16 = 2;
/// alternate between forward and reverse playback of keyframe range
pub const FCM_EXTRAPOLATE_MIRROR: i16 = 3;

// `eFMod_Limit_Flags`.
pub const FCM_LIMIT_XMIN: i32 = 1 << 0;
pub const FCM_LIMIT_XMAX: i32 = 1 << 1;
pub const FCM_LIMIT_YMIN: i32 = 1 << 2;
pub const FCM_LIMIT_YMAX: i32 = 1 << 3;

// `eFMod_Noise_Modifications`.
/// Modify existing curve, matching its shape.
pub const FCM_NOISE_MODIF_REPLACE: i16 = 0;
/// Add noise to the curve.
pub const FCM_NOISE_MODIF_ADD: i16 = 1;
/// Subtract noise from the curve.
pub const FCM_NOISE_MODIF_SUBTRACT: i16 = 2;
/// Multiply the curve by noise.
pub const FCM_NOISE_MODIF_MULTIPLY: i16 = 3;

// `eFMod_Stepped_Flags`.
/// Don't affect frames before the start frame.
pub const FCM_STEPPED_NO_BEFORE: i32 = 1 << 0;
/// Don't affect frames after the end frame.
pub const FCM_STEPPED_NO_AFTER: i32 = 1 << 1;

// `eDriverTarget_Options`.
/// Use the fallback value when the target is invalid (rna_path cannot be resolved).
pub const DTAR_OPTION_USE_FALLBACK: i16 = 1 << 0;

// `eDriverTarget_Flag`.
/// used for targets that use the pchan_name instead of RNA path (i.e. rotation difference)
pub const DTAR_FLAG_STRUCT_REF: i16 = 1 << 0;
/// The `idtype` can only be "Object".
pub const DTAR_FLAG_ID_OB_ONLY: i16 = 1 << 1;
/// base flag - basically "pre parent+constraints"
pub const DTAR_FLAG_LOCALSPACE: i16 = 1 << 2;
/// include constraints transformed to space including parents
pub const DTAR_FLAG_LOCAL_CONSTS: i16 = 1 << 3;
/// error flags
pub const DTAR_FLAG_INVALID: i16 = 1 << 4;
/// the fallback value was actually used
pub const DTAR_FLAG_FALLBACK_USED: i16 = 1 << 5;

// `eDriverTarget_TransformChannels`.
pub const DTAR_TRANSCHAN_LOCX: i16 = 0;
pub const DTAR_TRANSCHAN_LOCY: i16 = 1;
pub const DTAR_TRANSCHAN_LOCZ: i16 = 2;
pub const DTAR_TRANSCHAN_ROTX: i16 = 3;
pub const DTAR_TRANSCHAN_ROTY: i16 = 4;
pub const DTAR_TRANSCHAN_ROTZ: i16 = 5;
pub const DTAR_TRANSCHAN_SCALEX: i16 = 6;
pub const DTAR_TRANSCHAN_SCALEY: i16 = 7;
pub const DTAR_TRANSCHAN_SCALEZ: i16 = 8;
pub const DTAR_TRANSCHAN_SCALE_AVG: i16 = 9;
pub const DTAR_TRANSCHAN_ROTW: i16 = 10;
pub const MAX_DTAR_TRANSCHAN_TYPES: i16 = 11;

// `eDriverTarget_RotationMode`.
/// Automatic euler mode.
pub const DTAR_ROTMODE_AUTO: i8 = 0;
/// Explicit euler rotation modes - must sync with BLI_math_rotation_c.hh defines.
pub const DTAR_ROTMODE_EULER_XYZ: i8 = 1;
pub const DTAR_ROTMODE_EULER_XZY: i8 = 2;
pub const DTAR_ROTMODE_EULER_YXZ: i8 = 3;
pub const DTAR_ROTMODE_EULER_YZX: i8 = 4;
pub const DTAR_ROTMODE_EULER_ZXY: i8 = 5;
pub const DTAR_ROTMODE_EULER_ZYX: i8 = 6;
pub const DTAR_ROTMODE_QUATERNION: i8 = 7;
/// Implements the very common Damped Track + child trick to decompose rotation into bending followed by twist around the remaining axis.
pub const DTAR_ROTMODE_SWING_TWIST_X: i8 = 8;
pub const DTAR_ROTMODE_SWING_TWIST_Y: i8 = 9;
pub const DTAR_ROTMODE_SWING_TWIST_Z: i8 = 10;
pub const DTAR_ROTMODE_EULER_MIN: i8 = 1;
pub const DTAR_ROTMODE_EULER_MAX: i8 = 6;

// `eDriverTarget_ContextProperty`.
pub const DTAR_CONTEXT_PROPERTY_ACTIVE_SCENE: i32 = 0;
pub const DTAR_CONTEXT_PROPERTY_ACTIVE_VIEW_LAYER: i32 = 1;

// `eDriverVar_Types`.
/// single RNA property
pub const DVAR_TYPE_SINGLE_PROP: i8 = 0;
/// rotation difference (between 2 bones)
pub const DVAR_TYPE_ROT_DIFF: i8 = 1;
/// distance between objects/bones
pub const DVAR_TYPE_LOC_DIFF: i8 = 2;
/// 'final' transform for object/bones
pub const DVAR_TYPE_TRANSFORM_CHAN: i8 = 3;
/// Property within a current evaluation context
pub const DVAR_TYPE_CONTEXT_PROP: i8 = 4;
/// Maximum number of variable types. * \note This must always be the last item in this list, so add new types above this line.
pub const MAX_DVAR_TYPES: i8 = 5;

// `eDriverVar_Flags`.
pub const DVAR_FLAG_ERROR: i16 = 1 << 0;
pub const DVAR_FLAG_INVALID_NAME: i16 = 1 << 1;
pub const DVAR_FLAG_INVALID_START_NUM: i16 = 1 << 2;
pub const DVAR_FLAG_INVALID_START_CHAR: i16 = 1 << 3;
pub const DVAR_FLAG_INVALID_HAS_SPACE: i16 = 1 << 4;
pub const DVAR_FLAG_INVALID_HAS_DOT: i16 = 1 << 5;
pub const DVAR_FLAG_INVALID_HAS_SPECIAL: i16 = 1 << 6;
pub const DVAR_FLAG_INVALID_PY_KEYWORD: i16 = 1 << 7;
pub const DVAR_FLAG_INVALID_EMPTY: i16 = 1 << 8;

// `eDriver_Types`.
/// target values are averaged together.
pub const DRIVER_TYPE_AVERAGE: i32 = 0;
/// python expression/function relates targets.
pub const DRIVER_TYPE_PYTHON: i32 = 1;
/// sum of all values.
pub const DRIVER_TYPE_SUM: i32 = 2;
/// smallest value.
pub const DRIVER_TYPE_MIN: i32 = 3;
/// largest value.
pub const DRIVER_TYPE_MAX: i32 = 4;

// `eDriver_Flags`.
/// Driver has invalid settings (internal flag).
pub const DRIVER_FLAG_INVALID: i32 = 1 << 0;
pub const DRIVER_FLAG_DEPRECATED: i32 = 1 << 1;
/// Use when the expression needs to be recompiled.
pub const DRIVER_FLAG_RECOMPILE: i32 = 1 << 3;
/// The names are cached so they don't need have python unicode versions created each time
pub const DRIVER_FLAG_RENAMEVAR: i32 = 1 << 4;
pub const DRIVER_FLAG_PYTHON_BLOCKED: i32 = 1 << 5;
/// Include 'self' in the drivers namespace.
pub const DRIVER_FLAG_USE_SELF: i32 = 1 << 6;

// `eFCurve_Flags`.
/// Curve/keyframes are visible in editor
pub const FCURVE_VISIBLE: i16 = 1 << 0;
/// Curve is selected for editing.
pub const FCURVE_SELECTED: i16 = 1 << 1;
/// Curve is active one.
pub const FCURVE_ACTIVE: i16 = 1 << 2;
/// Keyframes (beztriples) cannot be edited.
pub const FCURVE_PROTECTED: i16 = 1 << 3;
/// FCurve will not be evaluated for the next round.
pub const FCURVE_MUTED: i16 = 1 << 4;
/// fcurve uses 'auto-handles', which stay horizontal...
pub const FCURVE_AUTO_HANDLES: i16 = 1 << 5;
pub const FCURVE_MOD_OFF: i16 = 1 << 6;
/// skip evaluation, as RNA-path cannot be resolved (similar to muting, but cannot be set by user)
pub const FCURVE_DISABLED: i16 = 1 << 10;
/// curve can only have whole-number values (integer types)
pub const FCURVE_INT_VALUES: i16 = 1 << 11;
/// curve can only have certain discrete-number values (no interpolation at all, for enums/booleans)
pub const FCURVE_DISCRETE_VALUES: i16 = 1 << 12;
/// temporary tag for editing
pub const FCURVE_TAGGED: i16 = -32768;

// `eFCurve_Extend`.
/// Just extend min/max keyframe value.
pub const FCURVE_EXTRAPOLATE_CONSTANT: i16 = 0;
/// Just extend gradient of segment between first segment keyframes.
pub const FCURVE_EXTRAPOLATE_LINEAR: i16 = 1;

// `eFCurve_Coloring`.
/// Automatically determine color using rainbow (calculated at draw-time).
pub const FCURVE_COLOR_AUTO_RAINBOW: i32 = 0;
/// Automatically determine color using XYZ (array index) <-> RGB.
pub const FCURVE_COLOR_AUTO_RGB: i32 = 1;
/// Automatically determine color where XYZ <-> RGB, but index(X) != 0.
pub const FCURVE_COLOR_AUTO_YRGB: i32 = 3;
/// Custom color.
pub const FCURVE_COLOR_CUSTOM: i32 = 2;

// `eFCurve_Smoothing`.
/// legacy mode: auto handles only consider adjacent points
pub const FCURVE_SMOOTH_NONE: i8 = 0;
/// maintain continuity of the acceleration
pub const FCURVE_SMOOTH_CONT_ACCEL: i8 = 1;

// `eNlaStrip_Blend_Mode`.
pub const NLASTRIP_MODE_REPLACE: i16 = 0;
pub const NLASTRIP_MODE_ADD: i16 = 1;
pub const NLASTRIP_MODE_SUBTRACT: i16 = 2;
pub const NLASTRIP_MODE_MULTIPLY: i16 = 3;
pub const NLASTRIP_MODE_COMBINE: i16 = 4;

// `eNlaStrip_Extrapolate_Mode`.
pub const NLASTRIP_EXTEND_HOLD: i16 = 0;
pub const NLASTRIP_EXTEND_HOLD_FORWARD: i16 = 1;
pub const NLASTRIP_EXTEND_NOTHING: i16 = 2;

// `eNlaStrip_Flag`.
/// NLA strip is the active one in the track (also indicates if strip is being tweaked)
pub const NLASTRIP_FLAG_ACTIVE: u32 = 1 << 0;
pub const NLASTRIP_FLAG_SELECT: u32 = 1 << 1;
/// NLA strip uses the same action that the action being tweaked uses (not set for the tweaking one though).
pub const NLASTRIP_FLAG_TWEAKUSER: u32 = 1 << 4;
/// strip influence is controlled by local F-Curve
pub const NLASTRIP_FLAG_USR_INFLUENCE: u32 = 1 << 5;
pub const NLASTRIP_FLAG_USR_TIME: u32 = 1 << 6;
pub const NLASTRIP_FLAG_USR_TIME_CYCLIC: u32 = 1 << 7;
/// NLA strip length is synced to the length of the referenced action
pub const NLASTRIP_FLAG_SYNC_LENGTH: u32 = 1 << 9;
/// NLA strip blend-in/out values are set automatically based on overlaps
pub const NLASTRIP_FLAG_AUTO_BLENDS: u32 = 1 << 10;
/// NLA strip is played back in reverse order
pub const NLASTRIP_FLAG_REVERSE: u32 = 1 << 11;
/// NLA strip is muted (i.e. doesn't contribute in any way)
pub const NLASTRIP_FLAG_MUTED: u32 = 1 << 12;
pub const NLASTRIP_FLAG_INVALID_LOCATION: u32 = 1 << 28;
/// NLA strip should ignore frame range and hold settings, and evaluate at global time.
pub const NLASTRIP_FLAG_NO_TIME_MAP: u32 = 1 << 29;
/// NLA-Strip is really just a temporary meta used to facilitate easier transform code
pub const NLASTRIP_FLAG_TEMP_META: u32 = 1 << 30;
pub const NLASTRIP_FLAG_EDIT_TOUCHED: u32 = 1 << 31;

// `eNlaStrip_Type`.
pub const NLASTRIP_TYPE_CLIP: i16 = 0;
pub const NLASTRIP_TYPE_TRANSITION: i16 = 1;
pub const NLASTRIP_TYPE_META: i16 = 2;
pub const NLASTRIP_TYPE_SOUND: i16 = 3;

// `eNlaTrack_Flag`.
/// track is the one that settings can be modified on, also indicates if track is being 'tweaked'
pub const NLATRACK_ACTIVE: i32 = 1 << 0;
/// track is selected in UI for relevant editing operations
pub const NLATRACK_SELECTED: i32 = 1 << 1;
/// track is not evaluated
pub const NLATRACK_MUTED: i32 = 1 << 2;
/// track is the only one evaluated (must be used in conjunction with adt->flag)
pub const NLATRACK_SOLO: i32 = 1 << 3;
/// track's settings (and strips) cannot be edited (to guard against unwanted changes)
pub const NLATRACK_PROTECTED: i32 = 1 << 4;
/// track is not allowed to execute, usually as result of tweaking being enabled (internal flag)
pub const NLATRACK_DISABLED: i32 = 1 << 10;
/// Marks tracks automatically added for space while dragging strips vertically. Internal flag that's only set during transform operator.
pub const NLATRACK_TEMPORARILY_ADDED: i32 = 1 << 11;
/// This NLA track is added to an override ID, which means it is fully editable. Irrelevant in case the owner ID is not an override.
pub const NLATRACK_OVERRIDELIBRARY_LOCAL: i32 = 1 << 16;

// `eKS_Settings`.
/// Keyingset does not depend on context info (i.e. paths are absolute).
pub const KEYINGSET_ABSOLUTE: i16 = 1 << 1;

// `eInsertKeyFlags`.
pub const INSERTKEY_NOFLAGS: i16 = 0;
/// Only insert keyframes where they're needed.
pub const INSERTKEY_NEEDED: i16 = 1 << 0;
/// Insert "visual" keyframes where possible/needed.
pub const INSERTKEY_MATRIX: i16 = 1 << 1;
/// Don't recalculate handles,etc. after adding key.
pub const INSERTKEY_FAST: i16 = 1 << 2;
/// Only replace an existing keyframe (this overrides INSERTKEY_NEEDED).
pub const INSERTKEY_REPLACE: i16 = 1 << 4;
/// Ignore user-preferences (needed for predictable API use).
pub const INSERTKEY_NO_USERPREF: i16 = 1 << 6;
/// Allow to make a full copy of new key into existing one, if any, instead of 'reusing' existing handles. Used by copy/paste code.
pub const INSERTKEY_OVERWRITE_FULL: i16 = 1 << 7;
/// For cyclic FCurves, adjust key timing to preserve the cycle period and flow.
pub const INSERTKEY_CYCLE_AWARE: i16 = 1 << 9;
/// Don't create new F-Curves (implied by INSERTKEY_REPLACE).
pub const INSERTKEY_AVAILABLE: i16 = 1 << 10;

// `eKSP_Settings`.
pub const KSP_FLAG_WHOLE_ARRAY: i16 = 1 << 0;

// `eKSP_Grouping`.
/// Path should be grouped using group name stored in path.
pub const KSP_GROUP_NAMED: i16 = 0;
/// Path should not be grouped at all.
pub const KSP_GROUP_NONE: i16 = 1;
/// Path should be grouped using KeyingSet's name.
pub const KSP_GROUP_KSNAME: i16 = 2;

// `eAnimData_Flag`.
/// Only evaluate a single track in the NLA.
pub const ADT_NLA_SOLO_TRACK: i32 = 1 << 0;
/// Don't use NLA
pub const ADT_NLA_EVAL_OFF: i32 = 1 << 1;
/// NLA is being 'tweaked' (i.e. in EditMode).
pub const ADT_NLA_EDIT_ON: i32 = 1 << 2;
/// Active Action for 'tweaking' does not have mapping applied for editing.
pub const ADT_NLA_EDIT_NOMAP: i32 = 1 << 3;
/// NLA-Strip F-Curves are expanded in UI.
pub const ADT_NLA_SKEYS_COLLAPSED: i32 = 1 << 4;
pub const ADT_NLA_EVAL_UPPER_TRACKS: i32 = 1 << 5;
/// Drivers expanded in UI.
pub const ADT_DRIVERS_COLLAPSED: i32 = 1 << 10;
/// AnimData block is selected in UI.
pub const ADT_UI_SELECTED: i32 = 1 << 14;
/// AnimData block is active in UI.
pub const ADT_UI_ACTIVE: i32 = 1 << 15;
/// F-Curves from this AnimData block are not visible in the Graph Editor.
pub const ADT_CURVES_NOT_VISIBLE: i32 = 1 << 16;
/// F-Curves from this AnimData block are always visible.
pub const ADT_CURVES_ALWAYS_VISIBLE: i32 = 1 << 17;
/// Animation pointer to by this AnimData block is expanded in UI. This is stored on the AnimData so that each user of the Animation can have its own expansion/contraction state.
pub const ADT_UI_EXPANDED: i32 = 1 << 18;

// From DNA_curve_enums.h.

// `eBezTriple_Flag`.
pub const BEZT_FLAG_SELECT: u8 = 1 << 0;
/// always clear.
pub const BEZT_FLAG_TEMP_TAG: u8 = 1 << 1;
pub const BEZT_FLAG_IGNORE_TAG: u8 = 1 << 2;

// `eBezTriple_Handle`.
pub const HD_FREE: u8 = 0;
pub const HD_AUTO: u8 = 1;
pub const HD_VECT: u8 = 2;
pub const HD_ALIGN: u8 = 3;
/// auto-clamped handles for animation
pub const HD_AUTO_ANIM: u8 = 4;
/// align handles, displayed both of them. used for masks
pub const HD_ALIGN_DOUBLESIDE: u8 = 5;

// `eBezTriple_Auto_Type`.
pub const HD_AUTOTYPE_NORMAL: i8 = 0;
pub const HD_AUTOTYPE_LOCKED_FINAL: i8 = 1;

// `eBezTriple_Interpolation`.
/// constant interpolation
pub const BEZT_IPO_CONST: i8 = 0;
/// linear interpolation
pub const BEZT_IPO_LIN: i8 = 1;
/// bezier interpolation
pub const BEZT_IPO_BEZ: i8 = 2;
pub const BEZT_IPO_BACK: i8 = 3;
pub const BEZT_IPO_BOUNCE: i8 = 4;
pub const BEZT_IPO_CIRC: i8 = 5;
pub const BEZT_IPO_CUBIC: i8 = 6;
pub const BEZT_IPO_ELASTIC: i8 = 7;
pub const BEZT_IPO_EXPO: i8 = 8;
pub const BEZT_IPO_QUAD: i8 = 9;
pub const BEZT_IPO_QUART: i8 = 10;
pub const BEZT_IPO_QUINT: i8 = 11;
pub const BEZT_IPO_SINE: i8 = 12;

// `eBezTriple_Easing`.
pub const BEZT_IPO_EASE_AUTO: i8 = 0;
pub const BEZT_IPO_EASE_IN: i8 = 1;
pub const BEZT_IPO_EASE_OUT: i8 = 2;
pub const BEZT_IPO_EASE_IN_OUT: i8 = 3;

// `eBezTriple_KeyframeType`.
/// default - 'proper' Keyframe
pub const BEZT_KEYTYPE_KEYFRAME: i8 = 0;
/// 'extreme' keyframe
pub const BEZT_KEYTYPE_EXTREME: i8 = 1;
/// 'breakdown' keyframe
pub const BEZT_KEYTYPE_BREAKDOWN: i8 = 2;
/// 'jitter' keyframe (for adding 'filler' secondary motion)
pub const BEZT_KEYTYPE_JITTER: i8 = 3;
/// one end of a 'moving hold'
pub const BEZT_KEYTYPE_MOVEHOLD: i8 = 4;
/// Key set by some automatic helper tool, marking that this key can be erased and the tool re-run.
pub const BEZT_KEYTYPE_GENERATED: i8 = 5;

// From DNA_action_types.h.

// `eRotationModes`.
pub const ROT_MODE_QUAT: i16 = 0;
/// Blender 'default' (classic) - must be as 1 to sync with BLI_math_rotation_c.hh defines
pub const ROT_MODE_EUL: i16 = 1;
pub const ROT_MODE_XYZ: i16 = 1;
pub const ROT_MODE_XZY: i16 = 2;
pub const ROT_MODE_YXZ: i16 = 3;
pub const ROT_MODE_YZX: i16 = 4;
pub const ROT_MODE_ZXY: i16 = 5;
pub const ROT_MODE_ZYX: i16 = 6;
pub const ROT_MODE_AXISANGLE: i16 = -1;
/// sentinel for Py API
pub const ROT_MODE_MIN: i16 = -1;
pub const ROT_MODE_MAX: i16 = 6;

// `eActionGroup_Flag`.
pub const AGRP_SELECTED: u32 = 1 << 0;
pub const AGRP_ACTIVE: u32 = 1 << 1;
pub const AGRP_PROTECTED: u32 = 1 << 2;
pub const AGRP_EXPANDED: u32 = 1 << 3;
pub const AGRP_MUTED: u32 = 1 << 4;
pub const AGRP_NOTVISIBLE: u32 = 1 << 5;
pub const AGRP_EXPANDED_G: u32 = 1 << 6;
pub const AGRP_MODIFIERS_OFF: u32 = 1 << 7;
/// F-Curves from this Action Group are always visible.
pub const AGRP_CURVES_ALWAYS_VISIBLE: u32 = 1 << 17;
pub const AGRP_TEMP: u32 = 1 << 30;
pub const AGRP_MOVED: u32 = 1 << 31;

// `eAction_Flags`.
pub const ACT_COLLAPSED: i32 = 1 << 0;
pub const ACT_SELECTED: i32 = 1 << 1;
/// UNUSED
pub const ACT_MUTED: i32 = 1 << 9;
/// The action has a manually set intended playback frame range.
pub const ACT_FRAME_RANGE: i32 = 1 << 12;
/// The action is intended to be a cycle (requires ACT_FRAME_RANGE).
pub const ACT_CYCLIC: i32 = 1 << 13;

/// All invalid `dvar` name flags.
pub const DVAR_ALL_INVALID_FLAGS: i16 = DVAR_FLAG_INVALID_NAME
    | DVAR_FLAG_INVALID_START_NUM
    | DVAR_FLAG_INVALID_START_CHAR
    | DVAR_FLAG_INVALID_HAS_SPACE
    | DVAR_FLAG_INVALID_HAS_DOT
    | DVAR_FLAG_INVALID_HAS_SPECIAL
    | DVAR_FLAG_INVALID_PY_KEYWORD
    | DVAR_FLAG_INVALID_EMPTY;
