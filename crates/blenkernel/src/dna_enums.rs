// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the enums of source/blender/makesdna/DNA_*.h (v5.3.1).

//! The values that members of the DNA structs have, under the original's names, as far as objects,
//! view layers and the dependency graph look at them.

#![allow(non_upper_case_globals)]

// DNA_layer_types.h
pub const BASE_SELECTED: i32 = 1;
pub const BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT: i32 = 2;
pub const BASE_ENABLED_AND_VISIBLE_IN_DEFAULT_VIEWPORT: i32 = 1 << 4;
pub const BASE_SELECTABLE: i32 = 4;
pub const BASE_FROM_DUPLI: i32 = 8;
pub const BASE_FROM_SET: i32 = 1 << 5;
pub const BASE_ENABLED_VIEWPORT: i32 = 1 << 6;
pub const BASE_ENABLED_RENDER: i32 = 1 << 7;
pub const BASE_HIDDEN: i32 = 1 << 8;
pub const BASE_HOLDOUT: i32 = 1 << 10;
pub const BASE_INDIRECT_ONLY: i32 = 1 << 11;
pub const LAYER_COLLECTION_EXCLUDE: i32 = 1 << 4;
pub const LAYER_COLLECTION_HOLDOUT: i32 = 1 << 5;
pub const LAYER_COLLECTION_INDIRECT_ONLY: i32 = 1 << 6;
pub const LAYER_COLLECTION_HIDE: i32 = 1 << 7;
pub const LAYER_COLLECTION_HAS_OBJECTS: i32 = 1;
pub const LAYER_COLLECTION_HIDE_VIEWPORT: i32 = 4;
pub const LAYER_COLLECTION_VISIBLE_VIEW_LAYER: i32 = 1 << 4;
pub const VIEW_LAYER_RENDER: i32 = 1;

// DNA_collection_types.h
pub const COLLECTION_HIDE_VIEWPORT: i32 = 1;
pub const COLLECTION_HIDE_SELECT: i32 = 2;
pub const COLLECTION_HIDE_RENDER: i32 = 8;
pub const COLLECTION_IS_MASTER: i32 = 1 << 5;
pub const COLLECTION_LRT_EXCLUDE: i32 = 2;

// DNA_object_types.h
pub const OB_HIDE_VIEWPORT: i32 = 1;
pub const OB_HIDE_SELECT: i32 = 2;
pub const OB_HIDE_RENDER: i32 = 4;
pub const OB_EMPTY: i32 = 0;
pub const OB_MESH: i32 = 1;
pub const OB_CURVES_LEGACY: i32 = 2;
pub const OB_SURF: i32 = 3;
pub const OB_FONT: i32 = 4;
pub const OB_MBALL: i32 = 5;
pub const OB_LAMP: i32 = 10;
pub const OB_CAMERA: i32 = 11;
pub const OB_SPEAKER: i32 = 12;
pub const OB_LIGHTPROBE: i32 = 13;
pub const OB_LATTICE: i32 = 22;
pub const OB_ARMATURE: i32 = 25;
pub const OB_GPENCIL_LEGACY: i32 = 26;
pub const OB_CURVES: i32 = 27;
pub const OB_POINTCLOUD: i32 = 28;
pub const OB_VOLUME: i32 = 29;
pub const OB_GREASE_PENCIL: i32 = 30;
pub const PARTYPE: i32 = 15;
pub const PAROBJECT: i32 = 0;
pub const PARSKEL: i32 = 4;
pub const PARVERT1: i32 = 5;
pub const PARVERT3: i32 = 6;
pub const PARBONE: i32 = 7;
pub const OB_DUPLIPARTS: i32 = 1 << 11;
pub const OB_NEG_SCALE: i32 = 4;
pub const OB_DUPLIVERTS: i32 = 1 << 4;
pub const OB_DUPLIROT: i32 = 1 << 5;
pub const OB_DUPLICOLLECTION: i32 = 1 << 8;
pub const OB_DUPLIFACES: i32 = 1 << 9;
pub const OB_DUPLIFACES_SCALE: i32 = 1 << 10;
pub const OB_DUPLI: i32 = 2832;
pub const OB_PARENT_USE_FINAL_INDICES: i32 = 1 << 14;
pub const OB_DUPLI_FLAG_VIEWPORT: i32 = 1;
pub const OB_DUPLI_FLAG_RENDER: i32 = 2;
pub const OB_EMPTY_IMAGE: i32 = 8;
pub const OBJECT_LRT_INHERIT: i32 = 0;
pub const OBJECT_LRT_EXCLUDE: i32 = 4;

// DNA_object_enums.h
pub const OB_MODE_EDIT: i32 = 1;

// DNA_curve_enums.h
pub const CU_PATH: i32 = 8;
pub const CU_FOLLOW: i32 = 1 << 4;
pub const CU_PATH_CLAMP: i32 = 1 << 5;
pub const CU_PATH_RADIUS: i32 = 1 << 12;

// DNA_object_force_types.h
pub const PFIELD_NULL: i32 = 0;
pub const PFIELD_GUIDE: i32 = 5;
pub const PFIELD_TEXTURE: i32 = 6;
pub const PFIELD_FLUIDFLOW: i32 = 13;
pub const PFIELD_SHAPE_SURFACE: i32 = 2;
pub const PFIELD_SHAPE_POINTS: i32 = 3;
pub const PFIELD_VISIBILITY: i32 = 1 << 13;

// DNA_particle_types.h
pub const PART_HAIR: i32 = 2;
pub const PART_PHYS_KEYED: i32 = 2;
pub const PART_PHYS_BOIDS: i32 = 3;
pub const PART_DRAW_OB: i32 = 7;
pub const PART_DRAW_GR: i32 = 8;
pub const PSYS_HAIR_DYNAMICS: i32 = 4;
pub const PART_PHYS_NO: i32 = 0;
pub const PART_FLUID: i32 = 3;
pub const PSYS_DISABLED: i32 = 1 << 13;
pub const PSYS_DELETE: i32 = 1 << 8;

// DNA_rigidbody_types.h
pub const RBO_TYPE_ACTIVE: i32 = 0;
pub const RBO_TYPE_PASSIVE: i32 = 1;
pub const RBO_MESH_BASE: i32 = 0;
pub const RB_SHAPE_CONVEXH: i32 = 5;
pub const RB_SHAPE_TRIMESH: i32 = 6;
pub const RB_SHAPE_COMPOUND: i32 = 7;

// DNA_scene_types.h
pub const R_DOCOMP: i32 = 1 << 6;
pub const R_DOSEQ: i32 = 1;
pub const AUDIO_VOLUME_ANIMATED: i32 = 8;

// DNA_node_types.h
pub const NTREE_SHADER: i32 = 0;
pub const NTREE_COMPOSIT: i32 = 1;
pub const NTREE_TEXTURE: i32 = 2;
pub const NTREE_GEOMETRY: i32 = 3;
pub const SOCK_OBJECT: i32 = 8;
pub const SOCK_IMAGE: i32 = 9;
pub const SOCK_COLLECTION: i32 = 11;
pub const SOCK_TEXTURE: i32 = 12;
pub const SOCK_MATERIAL: i32 = 13;
pub const SOCK_FONT: i32 = 19;
pub const SOCK_SCENE: i32 = 20;
pub const SOCK_MASK: i32 = 22;
pub const SOCK_SOUND: i32 = 23;
pub const SHD_ATTRIBUTE_VIEW_LAYER: i32 = 3;
pub const GEO_NODE_TRANSFORM_SPACE_RELATIVE: i32 = 1;

// DNA_texture_types.h
pub const TEX_IMAGE: i32 = 8;
pub const TEX_NOISE: i32 = 7;

// DNA_material_types.h
pub const TEXCO_OBJECT: i32 = 1 << 5;

// DNA_anim_enums.h
pub const DTAR_FLAG_STRUCT_REF: i32 = 1;
pub const DVAR_TYPE_SINGLE_PROP: i32 = 0;
pub const DVAR_TYPE_ROT_DIFF: i32 = 1;
pub const DVAR_TYPE_LOC_DIFF: i32 = 2;
pub const DVAR_TYPE_TRANSFORM_CHAN: i32 = 3;
pub const DVAR_TYPE_CONTEXT_PROP: i32 = 4;
pub const DTAR_CONTEXT_PROPERTY_ACTIVE_SCENE: i32 = 0;
pub const DTAR_CONTEXT_PROPERTY_ACTIVE_VIEW_LAYER: i32 = 1;
pub const ADT_NLA_SOLO_TRACK: i32 = 1;
pub const NLATRACK_SOLO: i32 = 8;
pub const NLATRACK_MUTED: i32 = 4;
pub const NLATRACK_DISABLED: i32 = 1 << 10;

// DNA_ID_enums.h
pub const IDP_STRING: i32 = 0;
pub const IDP_INT: i32 = 1;
pub const IDP_FLOAT: i32 = 2;
pub const IDP_ARRAY: i32 = 5;
pub const IDP_GROUP: i32 = 6;
pub const IDP_ID: i32 = 7;
pub const IDP_IDPARRAY: i32 = 9;

// DNA_sequence_types.h
pub const STRIP_TYPE_META: i32 = 1;
pub const STRIP_TYPE_SCENE: i32 = 2;
pub const STRIP_TYPE_COMPOSITOR: i32 = 1 << 4;
pub const SEQ_SCENE_STRIPS: i32 = 1 << 30;
pub const eSeqModifierType_Compositor: i32 = 9;

// DNA_constraint_types.h
pub const CONSTRAINT_DISABLE: i32 = 4;
pub const CONSTRAINT_OFF: i32 = 1 << 9;
pub const CONSTRAINT_TYPE_KINEMATIC: i32 = 3;
pub const CONSTRAINT_TYPE_SPLINEIK: i32 = 22;
pub const CONSTRAINT_TYPE_ROTLIKE: i32 = 8;
pub const CONSTRAINT_TYPE_LOCLIKE: i32 = 9;
pub const CONSTRAINT_TYPE_SIZELIKE: i32 = 10;
pub const CONSTRAINT_TYPE_TRANSLIKE: i32 = 23;
pub const CONSTRAINT_TYPE_FOLLOWTRACK: i32 = 26;
pub const CONSTRAINT_TYPE_CAMERASOLVER: i32 = 27;
pub const CONSTRAINT_TYPE_OBJECTSOLVER: i32 = 28;
pub const CONSTRAINT_TYPE_TRANSFORM_CACHE: i32 = 29;
pub const CONSTRAINT_TYPE_FOLLOWPATH: i32 = 4;
pub const CONSTRAINT_TYPE_CLAMPTO: i32 = 18;
pub const CONSTRAINT_TYPE_ARMATURE: i32 = 30;
pub const CONSTRAINT_TYPE_SHRINKWRAP: i32 = 20;
pub const CONSTRAINT_TYPE_GEOMETRY_ATTRIBUTE: i32 = 31;
pub const CONSTRAINT_TYPE_CHILDOF: i32 = 1;
pub const CONSTRAINT_TYPE_TRACKTO: i32 = 2;
pub const CONSTRAINT_TYPE_ROTLIMIT: i32 = 5;
pub const CONSTRAINT_TYPE_LOCLIMIT: i32 = 6;
pub const CONSTRAINT_TYPE_SIZELIMIT: i32 = 7;
pub const CONSTRAINT_TYPE_ACTION: i32 = 12;
pub const CONSTRAINT_TYPE_LOCKTRACK: i32 = 13;
pub const CONSTRAINT_TYPE_DISTLIMIT: i32 = 14;
pub const CONSTRAINT_TYPE_STRETCHTO: i32 = 15;
pub const CONSTRAINT_TYPE_MINMAX: i32 = 1 << 4;
pub const CONSTRAINT_TYPE_TRANSFORM: i32 = 19;
pub const CONSTRAINT_TYPE_DAMPTRACK: i32 = 21;
pub const CONSTRAINT_TYPE_PIVOT: i32 = 25;
pub const CONSTRAINT_TYPE_SAMEVOL: i32 = 24;
pub const CONSTRAINT_TYPE_NULL: i32 = 0;
pub const FOLLOWTRACK_ACTIVECLIP: i32 = 1;
pub const CONSTRAINT_IK_TIP: i32 = 1;
pub const CONSTRAINT_TAR_CUSTOM_SPACE: i32 = 2;
pub const CONSTRAINT_BBONE_SHAPE: i32 = 1 << 10;

// DNA_action_types.h
pub const IKSOLVER_ITASC: i32 = 1;
pub const POSE_RECALC: i32 = 1;

// DNA_modifier_enums.h
pub const MOD_SHRINKWRAP_NEAREST_VERTEX: i32 = 2;
pub const MOD_SHRINKWRAP_TARGET_PROJECT: i32 = 3;
pub const GP_NOISE_USE_RANDOM: i32 = 1;

// DNA_armature_types.h
pub const BBONE_ADD_PARENT_END_ROLL: i32 = 1;
pub const ARM_DEF_ENVELOPE: i32 = 2;
pub const ARM_DEF_VGROUP: i32 = 1;

// DNA_modifier_types.h
pub const eModifierMode_Realtime: i32 = 1;
pub const eModifierMode_Render: i32 = 2;
pub const eModifierType_Nodes: i32 = 57;
pub const eModifierType_Collision: i32 = 23;
pub const eModifierType_Surface: i32 = 30;
pub const eModifierType_Fluid: i32 = 56;
pub const eModifierType_DynamicPaint: i32 = 40;
pub const eModifierType_ParticleSystem: i32 = 19;
pub const MOD_FLUID_TYPE_DOMAIN: i32 = 1;
pub const MOD_DYNAMICPAINT_TYPE_CANVAS: i32 = 1;
pub const eModifierType_Cloth: i32 = 22;
pub const eModifierType_Armature: i32 = 8;
pub const eModifierType_Array: i32 = 12;
pub const eModifierType_Boolean: i32 = 11;
pub const eModifierType_Build: i32 = 4;
pub const eModifierType_Cast: i32 = 17;
pub const eModifierType_Curve: i32 = 3;
pub const eModifierType_DataTransfer: i32 = 49;
pub const eModifierType_Displace: i32 = 14;
pub const eModifierType_Explode: i32 = 21;
pub const eModifierType_Hook: i32 = 9;
pub const eModifierType_Lattice: i32 = 2;
pub const eModifierType_Mask: i32 = 27;
pub const eModifierType_MeshToVolume: i32 = 58;
pub const eModifierType_MeshCache: i32 = 46;
pub const eModifierType_MeshDeform: i32 = 18;
pub const eModifierType_MeshSequenceCache: i32 = 52;
pub const eModifierType_Mirror: i32 = 5;
pub const eModifierType_NormalEdit: i32 = 50;
pub const eModifierType_ParticleInstance: i32 = 20;
pub const eModifierType_Screw: i32 = 34;
pub const eModifierType_Shrinkwrap: i32 = 25;
pub const eModifierType_SimpleDeform: i32 = 28;
pub const eModifierType_Softbody: i32 = 10;
pub const eModifierType_SurfaceDeform: i32 = 53;
pub const eModifierType_UVProject: i32 = 15;
pub const eModifierType_UVWarp: i32 = 45;
pub const eModifierType_VolumeDisplace: i32 = 59;
pub const eModifierType_VolumeToMesh: i32 = 60;
pub const eModifierType_Warp: i32 = 35;
pub const eModifierType_Wave: i32 = 7;
pub const eModifierType_WeightVGEdit: i32 = 36;
pub const eModifierType_WeightVGMix: i32 = 37;
pub const eModifierType_WeightVGProximity: i32 = 38;
pub const eModifierType_Ocean: i32 = 39;
pub const eModifierType_GreasePencilArmature: i32 = 79;
pub const eModifierType_GreasePencilArray: i32 = 75;
pub const eModifierType_GreasePencilBuild: i32 = 84;
pub const eModifierType_GreasePencilHook: i32 = 77;
pub const eModifierType_GreasePencilLattice: i32 = 70;
pub const eModifierType_GreasePencilMirror: i32 = 68;
pub const eModifierType_GreasePencilNoise: i32 = 67;
pub const eModifierType_GreasePencilOffset: i32 = 66;
pub const eModifierType_GreasePencilOutline: i32 = 82;
pub const eModifierType_GreasePencilShrinkwrap: i32 = 83;
pub const eModifierType_GreasePencilTint: i32 = 1 << 6;
pub const eModifierType_GreasePencilWeightProximity: i32 = 76;
pub const eModifierType_GreasePencilLineart: i32 = 78;
pub const eBooleanModifierFlag_Object: i32 = 2;
pub const eBooleanModifierFlag_Collection: i32 = 4;
pub const MOD_DATATRANSFER_OBSRC_TRANSFORM: i32 = 1;
pub const MOD_DISP_SPACE_GLOBAL: i32 = 1;
pub const MOD_DISP_DIR_X: i32 = 0;
pub const MOD_DISP_DIR_Y: i32 = 1;
pub const MOD_DISP_DIR_Z: i32 = 2;
pub const MOD_DISP_DIR_RGB_XYZ: i32 = 4;
pub const MOD_DISP_MAP_OBJECT: i32 = 2;
pub const MOD_DISP_MAP_GLOBAL: i32 = 1;
pub const MOD_MESHCACHE_PLAY_CFEA: i32 = 0;
pub const MOD_VOLUME_DISPLACE_MAP_OBJECT: i32 = 2;
pub const MOD_WVG_PROXIMITY_GEOMETRY: i32 = 2;
pub const NODES_MODIFIER_BAKE_MODE_ANIMATION: i32 = 0;
pub const MOD_FLUID_TYPE_FLOW: i32 = 2;
pub const MOD_FLUID_TYPE_EFFEC: i32 = 4;
pub const MOD_DYNAMICPAINT_TYPE_BRUSH: i32 = 2;
pub const MOD_WAVE_CYCL: i32 = 8;

// DNA_image_types.h
pub const IMA_SRC_SEQUENCE: i32 = 2;
pub const IMA_SRC_MOVIE: i32 = 3;
pub const IMA_ANIM_ALWAYS: i32 = 1;

// DNA_ID.h
pub const ID_RECALC_TRANSFORM: u32 = 1 << 0;
pub const ID_RECALC_GEOMETRY: u32 = 1 << 1;
pub const ID_RECALC_GEOMETRY_ALL_MODES: u32 = 0x2002;
pub const ID_RECALC_ANIMATION: u32 = 1 << 2;
pub const ID_RECALC_PSYS_REDO: u32 = 1 << 3;
pub const ID_RECALC_PSYS_RESET: u32 = 1 << 4;
pub const ID_RECALC_PSYS_CHILD: u32 = 1 << 5;
pub const ID_RECALC_PSYS_PHYS: u32 = 1 << 6;
pub const ID_RECALC_PSYS_ALL: u32 = 0x78;
pub const ID_RECALC_SYNC_TO_EVAL: u32 = 1 << 13;
pub const ID_RECALC_SHADING: u32 = 1 << 7;
pub const ID_RECALC_SELECT: u32 = 1 << 9;
pub const ID_RECALC_BASE_FLAGS: u32 = 1 << 10;
pub const ID_RECALC_POINT_CACHE: u32 = 1 << 11;
pub const ID_RECALC_EDITORS: u32 = 1 << 12;
pub const ID_RECALC_SEQUENCER_STRIPS: u32 = 1 << 14;
pub const ID_RECALC_FRAME_CHANGE: u32 = 1 << 15;
pub const ID_RECALC_AUDIO_FPS: u32 = 1 << 16;
pub const ID_RECALC_AUDIO_VOLUME: u32 = 1 << 17;
pub const ID_RECALC_AUDIO_MUTE: u32 = 1 << 18;
pub const ID_RECALC_AUDIO_LISTENER: u32 = 1 << 19;
pub const ID_RECALC_AUDIO: u32 = 1 << 20;
pub const ID_RECALC_PARAMETERS: u32 = 1 << 21;
pub const ID_RECALC_SOURCE: u32 = 1 << 23;
pub const ID_RECALC_TAG_FOR_UNDO: u32 = 1 << 24;
pub const ID_RECALC_NTREE_OUTPUT: u32 = 1 << 25;
pub const ID_RECALC_HIERARCHY: u32 = 1 << 26;
pub const ID_RECALC_COMPOSITOR: u32 = 1 << 27;
pub const ID_RECALC_PROVISION_28: u32 = 1 << 28;
pub const ID_RECALC_PROVISION_29: u32 = 1 << 29;
pub const ID_RECALC_PROVISION_30: u32 = 1 << 30;
pub const ID_RECALC_PROVISION_31: u32 = 1 << 31;
pub const ID_RECALC_ALL: u32 = 0xffffffff;

// DNA_grease_pencil_types.h
pub const GP_LAYER_TREE_GROUP: i32 = 1;

// DNA_node_tree_interface_types.h
pub const NODE_INTERFACE_SOCKET_INPUT: i32 = 1;
pub const NODE_INTERFACE_SOCKET_OUTPUT: i32 = 2;

// DNA_cloth_types.h
pub const CLOTH_COLLSETTINGS_FLAG_ENABLED: i32 = 2;

// DNA_dynamicpaint_types.h
pub const MOD_DPAINT_EFFECT_DO_DRIP: i32 = 2;

// DNA_lineart_types.h
pub const MOD_LINEART_USE_CUSTOM_CAMERA: i32 = 1 << 17;

// DNA_shader_fx_types.h
pub const eShaderFxType_Shadow: i32 = 9;
pub const eShaderFxType_Swirl: i32 = 5;

// DNA_boid_types.h
pub const eBoidRuleType_Avoid: i32 = 2;
pub const eBoidRuleType_FollowLeader: i32 = 6;
