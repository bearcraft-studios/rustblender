// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Made by tools/make_versioning_enums.py from the original's headers (v5.3.1); don't edit.

//! The enum values and defines of the original that versioning steps use, with their names.

#![allow(non_upper_case_globals)]

// BKE_context.hh
pub const CTX_MODE_PAINT_GPENCIL_LEGACY: i32 = 17;
pub const CTX_MODE_PAINT_GREASE_PENCIL: i32 = 23;
pub const CTX_MODE_PAINT_TEXTURE: i32 = 14;
pub const CTX_MODE_PAINT_VERTEX: i32 = 13;
pub const CTX_MODE_PAINT_WEIGHT: i32 = 12;
pub const CTX_MODE_SCULPT: i32 = 11;
pub const CTX_MODE_SCULPT_CURVES: i32 = 22;
pub const CTX_MODE_SCULPT_GPENCIL_LEGACY: i32 = 19;
pub const CTX_MODE_SCULPT_GREASE_PENCIL: i32 = 24;
pub const CTX_MODE_VERTEX_GPENCIL_LEGACY: i32 = 21;
pub const CTX_MODE_VERTEX_GREASE_PENCIL: i32 = 26;
pub const CTX_MODE_WEIGHT_GPENCIL_LEGACY: i32 = 20;
pub const CTX_MODE_WEIGHT_GREASE_PENCIL: i32 = 25;

// BKE_node.hh
pub const NODE_CUSTOM: i32 = -1;
pub const NODE_GROUP: i32 = 2;
pub const NODE_GROUP_INPUT: i32 = 7;
pub const NODE_GROUP_OUTPUT: i32 = 8;
pub const NODE_REROUTE: i32 = 6;

// BKE_node_legacy_types.hh
pub const CMP_CHAN_A: i32 = 2;
pub const CMP_CHAN_RGB: i32 = 1;
pub const CMP_NODE_ALPHAOVER: i32 = 210;
pub const CMP_NODE_ANTIALIASING: i32 = 274;
pub const CMP_NODE_BILATERALBLUR: i32 = 255;
pub const CMP_NODE_BLUR: i32 = 211;
pub const CMP_NODE_BOKEHBLUR: i32 = 316;
pub const CMP_NODE_BOKEHIMAGE: i32 = 315;
pub const CMP_NODE_BRIGHTCONTRAST: i32 = 249;
pub const CMP_NODE_CHANNEL_MATTE: i32 = 238;
pub const CMP_NODE_CHROMA_MATTE: i32 = 237;
pub const CMP_NODE_COLORBALANCE: i32 = 260;
pub const CMP_NODE_COLORCORRECTION: i32 = 312;
pub const CMP_NODE_COLOR_MATTE: i32 = 259;
pub const CMP_NODE_COLOR_SPILL: i32 = 236;
pub const CMP_NODE_COMBHSVA_LEGACY: i32 = 246;
pub const CMP_NODE_COMBINE_COLOR: i32 = 332;
pub const CMP_NODE_COMBINE_XYZ_DEPRECATED: i32 = 331;
pub const CMP_NODE_COMBRGBA_LEGACY: i32 = 227;
pub const CMP_NODE_COMBYCCA_LEGACY: i32 = 232;
pub const CMP_NODE_COMBYUVA_LEGACY: i32 = 234;
pub const CMP_NODE_COMPOSITE_DEPRECATED: i32 = 222;
pub const CMP_NODE_CORNERPIN: i32 = 321;
pub const CMP_NODE_CROP: i32 = 253;
pub const CMP_NODE_CRYPTOMATTE: i32 = 326;
pub const CMP_NODE_CRYPTOMATTE_LEGACY: i32 = 323;
pub const CMP_NODE_CURVE_RGB: i32 = 209;
pub const CMP_NODE_CURVE_VEC_DEPRECATED: i32 = 208;
pub const CMP_NODE_DBLUR: i32 = 254;
pub const CMP_NODE_DEFOCUS: i32 = 244;
pub const CMP_NODE_DENOISE: i32 = 324;
pub const CMP_NODE_DESPECKLE: i32 = 273;
pub const CMP_NODE_DIFF_MATTE: i32 = 235;
pub const CMP_NODE_DILATEERODE: i32 = 228;
pub const CMP_NODE_DISPLACE: i32 = 245;
pub const CMP_NODE_DIST_MATTE: i32 = 257;
pub const CMP_NODE_DOUBLEEDGEMASK: i32 = 266;
pub const CMP_NODE_FILTER: i32 = 212;
pub const CMP_NODE_FLIP: i32 = 239;
pub const CMP_NODE_GAMMA_DEPRECATED: i32 = 250;
pub const CMP_NODE_GLARE: i32 = 301;
pub const CMP_NODE_HUECORRECT: i32 = 261;
pub const CMP_NODE_ID_MASK: i32 = 243;
pub const CMP_NODE_IMAGE: i32 = 220;
pub const CMP_NODE_INPAINT: i32 = 272;
pub const CMP_NODE_INVERT: i32 = 251;
pub const CMP_NODE_KEYING: i32 = 270;
pub const CMP_NODE_KEYINGSCREEN: i32 = 269;
pub const CMP_NODE_KUWAHARA: i32 = 275;
pub const CMP_NODE_LENSDIST: i32 = 303;
pub const CMP_NODE_LUMA_MATTE: i32 = 248;
pub const CMP_NODE_MAP_RANGE_DEPRECATED: i32 = 319;
pub const CMP_NODE_MAP_UV: i32 = 242;
pub const CMP_NODE_MAP_VALUE_DEPRECATED: i32 = 213;
pub const CMP_NODE_MASK: i32 = 268;
pub const CMP_NODE_MASK_BOX: i32 = 313;
pub const CMP_NODE_MASK_ELLIPSE: i32 = 314;
pub const CMP_NODE_MATH_DEPRECATED: i32 = 247;
pub const CMP_NODE_MIX_RGB_DEPRECATED: i32 = 204;
pub const CMP_NODE_MOVIEDISTORTION: i32 = 265;
pub const CMP_NODE_NORMAL: i32 = 207;
pub const CMP_NODE_OUTPUT_FILE: i32 = 223;
pub const CMP_NODE_PIXELATE: i32 = 318;
pub const CMP_NODE_PLANETRACKDEFORM: i32 = 320;
pub const CMP_NODE_PREMULKEY: i32 = 256;
pub const CMP_NODE_RGB: i32 = 202;
pub const CMP_NODE_ROTATE: i32 = 229;
pub const CMP_NODE_R_LAYERS: i32 = 221;
pub const CMP_NODE_SCALE: i32 = 230;
pub const CMP_NODE_SEPARATE_COLOR: i32 = 333;
pub const CMP_NODE_SEPARATE_XYZ_DEPRECATED: i32 = 330;
pub const CMP_NODE_SEPHSVA_LEGACY: i32 = 217;
pub const CMP_NODE_SEPRGBA_LEGACY: i32 = 216;
pub const CMP_NODE_SEPYCCA_LEGACY: i32 = 231;
pub const CMP_NODE_SEPYUVA_LEGACY: i32 = 233;
pub const CMP_NODE_SETALPHA: i32 = 218;
pub const CMP_NODE_SPLIT: i32 = 276;
pub const CMP_NODE_SPLITVIEWER__DEPRECATED: i32 = 240;
pub const CMP_NODE_STABILIZE2D: i32 = 263;
pub const CMP_NODE_SUNBEAMS_DEPRECATED: i32 = 304;
pub const CMP_NODE_SWITCH: i32 = 317;
pub const CMP_NODE_TIME: i32 = 214;
pub const CMP_NODE_TONEMAP: i32 = 302;
pub const CMP_NODE_TRACKPOS: i32 = 271;
pub const CMP_NODE_TRANSFORM: i32 = 264;
pub const CMP_NODE_TRANSLATE: i32 = 225;
pub const CMP_NODE_VALTORGB_DEPRECATED: i32 = 205;
pub const CMP_NODE_VALUE_DEPRECATED: i32 = 203;
pub const CMP_NODE_VECBLUR: i32 = 215;
pub const CMP_NODE_VIEWER: i32 = 201;
pub const CMP_NODE_VIEW_LEVELS: i32 = 258;
pub const CMP_NODE_ZCOMBINE: i32 = 226;
pub const FN_NODE_COMBINE_COLOR: i32 = 1222;
pub const FN_NODE_COMBINE_TRANSFORM: i32 = 1235;
pub const FN_NODE_COMPARE: i32 = 1202;
pub const FN_NODE_RANDOM_VALUE: i32 = 1214;
pub const FN_NODE_ROTATE_ROTATION: i32 = 1230;
pub const FN_NODE_SEPARATE_COLOR: i32 = 1221;
pub const FN_NODE_SEPARATE_TRANSFORM: i32 = 1236;
pub const FN_NODE_SLICE_STRING: i32 = 1212;
pub const GEO_NODE_ACCUMULATE_FIELD: i32 = 1146;
pub const GEO_NODE_ATTRIBUTE_STATISTIC: i32 = 1084;
pub const GEO_NODE_BLUR_ATTRIBUTE: i32 = 1190;
pub const GEO_NODE_BOUNDING_BOX: i32 = 1042;
pub const GEO_NODE_CAPTURE_ATTRIBUTE: i32 = 1080;
pub const GEO_NODE_COLLECTION_INFO: i32 = 1023;
pub const GEO_NODE_CONVEX_HULL: i32 = 1056;
pub const GEO_NODE_CURVE_LENGTH: i32 = 1054;
pub const GEO_NODE_CURVE_SPLINE_PARAMETER: i32 = 1088;
pub const GEO_NODE_CURVE_SPLINE_TYPE: i32 = 1099;
pub const GEO_NODE_CURVE_TO_MESH: i32 = 1045;
pub const GEO_NODE_DISTRIBUTE_POINTS_IN_VOLUME: i32 = 1172;
pub const GEO_NODE_DISTRIBUTE_POINTS_ON_FACES: i32 = 1090;
pub const GEO_NODE_EVALUATE_AT_INDEX: i32 = 1148;
pub const GEO_NODE_EVALUATE_ON_DOMAIN: i32 = 1163;
pub const GEO_NODE_FILLET_CURVE: i32 = 1089;
pub const GEO_NODE_FILL_CURVE: i32 = 1075;
pub const GEO_NODE_INPUT_MESH_EDGE_ANGLE: i32 = 1147;
pub const GEO_NODE_INPUT_MESH_ISLAND: i32 = 1144;
pub const GEO_NODE_INPUT_NAMED_ATTRIBUTE: i32 = 1157;
pub const GEO_NODE_JOIN_GEOMETRY: i32 = 1010;
pub const GEO_NODE_MERGE_BY_DISTANCE: i32 = 1153;
pub const GEO_NODE_MESH_BOOLEAN: i32 = 1003;
pub const GEO_NODE_MESH_PRIMITIVE_CIRCLE: i32 = 1033;
pub const GEO_NODE_MESH_PRIMITIVE_CONE: i32 = 1037;
pub const GEO_NODE_MESH_PRIMITIVE_CUBE: i32 = 1032;
pub const GEO_NODE_MESH_PRIMITIVE_CYLINDER: i32 = 1035;
pub const GEO_NODE_MESH_PRIMITIVE_GRID: i32 = 1039;
pub const GEO_NODE_MESH_PRIMITIVE_ICO_SPHERE: i32 = 1036;
pub const GEO_NODE_MESH_PRIMITIVE_LINE: i32 = 1038;
pub const GEO_NODE_MESH_PRIMITIVE_UV_SPHERE: i32 = 1034;
pub const GEO_NODE_MESH_TO_VOLUME: i32 = 1164;
pub const GEO_NODE_OBJECT_INFO: i32 = 1007;
pub const GEO_NODE_OFFSET_POINT_IN_CURVE: i32 = 1177;
pub const GEO_NODE_POINTS_TO_VOLUME: i32 = 1101;
pub const GEO_NODE_RAYCAST: i32 = 1128;
pub const GEO_NODE_REALIZE_INSTANCES: i32 = 1083;
pub const GEO_NODE_REMOVE_ATTRIBUTE: i32 = 1158;
pub const GEO_NODE_REPLACE_MATERIAL: i32 = 1051;
pub const GEO_NODE_RESAMPLE_CURVE: i32 = 1047;
pub const GEO_NODE_REVERSE_CURVE: i32 = 1095;
pub const GEO_NODE_ROTATE_INSTANCES: i32 = 1122;
pub const GEO_NODE_SAMPLE_CURVE: i32 = 1085;
pub const GEO_NODE_SAMPLE_GRID: i32 = 2125;
pub const GEO_NODE_SAMPLE_INDEX: i32 = 1174;
pub const GEO_NODE_SAMPLE_NEAREST_SURFACE: i32 = 1176;
pub const GEO_NODE_SAMPLE_UV_SURFACE: i32 = 1187;
pub const GEO_NODE_SCALE_ELEMENTS: i32 = 1151;
pub const GEO_NODE_SCALE_INSTANCES: i32 = 1121;
pub const GEO_NODE_SEPARATE_COMPONENTS: i32 = 1059;
pub const GEO_NODE_SET_CURVE_HANDLES: i32 = 1113;
pub const GEO_NODE_SET_CURVE_NORMAL: i32 = 1188;
pub const GEO_NODE_SET_CURVE_RADIUS: i32 = 1111;
pub const GEO_NODE_SET_CURVE_TILT: i32 = 1112;
pub const GEO_NODE_SET_MATERIAL: i32 = 1082;
pub const GEO_NODE_SET_POINT_RADIUS: i32 = 1117;
pub const GEO_NODE_SET_POSITION: i32 = 1077;
pub const GEO_NODE_SET_SHADE_SMOOTH: i32 = 1114;
pub const GEO_NODE_SIMULATION_OUTPUT: i32 = 2101;
pub const GEO_NODE_SPLIT_EDGES: i32 = 1123;
pub const GEO_NODE_STORE_NAMED_ATTRIBUTE: i32 = 1156;
pub const GEO_NODE_STRING_TO_CURVES: i32 = 1091;
pub const GEO_NODE_SUBDIVIDE_CURVE: i32 = 1097;
pub const GEO_NODE_SUBDIVIDE_MESH: i32 = 1029;
pub const GEO_NODE_SUBDIVISION_SURFACE: i32 = 1126;
pub const GEO_NODE_SWITCH: i32 = 1043;
pub const GEO_NODE_TRANSFER_ATTRIBUTE_DEPRECATED: i32 = 1125;
pub const GEO_NODE_TRANSFORM_GEOMETRY: i32 = 1002;
pub const GEO_NODE_TRANSLATE_INSTANCES: i32 = 1120;
pub const GEO_NODE_TRIANGULATE: i32 = 1000;
pub const GEO_NODE_TRIM_CURVE: i32 = 1071;
pub const GEO_NODE_UV_PACK_ISLANDS: i32 = 1166;
pub const GEO_NODE_UV_UNWRAP: i32 = 1165;
pub const GEO_NODE_VIEWER: i32 = 1067;
pub const GEO_NODE_VOLUME_TO_MESH: i32 = 1133;
pub const NODE_CLOSURE_INPUT: i32 = 2157;
pub const NODE_CLOSURE_OUTPUT: i32 = 2155;
pub const NODE_COMBINE_BUNDLE: i32 = 2153;
pub const NODE_EVALUATE_CLOSURE: i32 = 2156;
pub const NODE_SEPARATE_BUNDLE: i32 = 2154;
pub const SH_NODE_ADD_SHADER: i32 = 156;
pub const SH_NODE_ATTRIBUTE: i32 = 129;
pub const SH_NODE_BSDF_GLASS: i32 = 134;
pub const SH_NODE_BSDF_GLOSSY: i32 = 131;
pub const SH_NODE_BSDF_GLOSSY_LEGACY: i32 = 133;
pub const SH_NODE_BSDF_HAIR_PRINCIPLED: i32 = 701;
pub const SH_NODE_BSDF_PRINCIPLED: i32 = 193;
pub const SH_NODE_BSDF_REFRACTION: i32 = 173;
pub const SH_NODE_BSDF_SHEEN: i32 = 139;
pub const SH_NODE_BSDF_TRANSPARENT: i32 = 138;
pub const SH_NODE_BUMP: i32 = 170;
pub const SH_NODE_CLAMP: i32 = 703;
pub const SH_NODE_COMBHSV_LEGACY: i32 = 184;
pub const SH_NODE_COMBINE_COLOR: i32 = 711;
pub const SH_NODE_COMBRGB_LEGACY: i32 = 121;
pub const SH_NODE_COMBXYZ: i32 = 189;
pub const SH_NODE_CURVE_VEC: i32 = 110;
pub const SH_NODE_EEVEE_SPECULAR: i32 = 195;
pub const SH_NODE_GAMMA: i32 = 163;
pub const SH_NODE_LIGHT_ACCUMULATION: i32 = 721;
pub const SH_NODE_LIGHT_EVALUATION: i32 = 722;
pub const SH_NODE_LIGHT_INFO: i32 = 720;
pub const SH_NODE_MAPPING: i32 = 109;
pub const SH_NODE_MAP_RANGE: i32 = 702;
pub const SH_NODE_MATH: i32 = 115;
pub const SH_NODE_MIX: i32 = 713;
pub const SH_NODE_MIX_RGB_LEGACY: i32 = 103;
pub const SH_NODE_MIX_SHADER: i32 = 128;
pub const SH_NODE_NORMAL_MAP: i32 = 175;
pub const SH_NODE_OUTPUT_MATERIAL: i32 = 124;
pub const SH_NODE_OUTPUT_WORLD: i32 = 125;
pub const SH_NODE_SEPARATE_COLOR: i32 = 712;
pub const SH_NODE_SEPHSV_LEGACY: i32 = 183;
pub const SH_NODE_SEPRGB_LEGACY: i32 = 120;
pub const SH_NODE_SEPXYZ: i32 = 188;
pub const SH_NODE_SHADOW_RAYCAST: i32 = 723;
pub const SH_NODE_SUBSURFACE_SCATTERING: i32 = 177;
pub const SH_NODE_TEX_COORD: i32 = 155;
pub const SH_NODE_TEX_GRADIENT: i32 = 146;
pub const SH_NODE_TEX_MUSGRAVE_DEPRECATED: i32 = 152;
pub const SH_NODE_TEX_NOISE: i32 = 150;
pub const SH_NODE_TEX_SKY: i32 = 145;
pub const SH_NODE_TEX_VORONOI: i32 = 147;
pub const SH_NODE_TEX_WAVE: i32 = 149;
pub const SH_NODE_VALTORGB: i32 = 104;
pub const SH_NODE_VALUE: i32 = 102;
pub const SH_NODE_VECTOR_MATH: i32 = 116;
pub const SH_NODE_VECT_TRANSFORM: i32 = 182;
pub const TEX_NODE_COMBINE_COLOR: i32 = 424;
pub const TEX_NODE_COMPOSE_LEGACY: i32 = 419;
pub const TEX_NODE_DECOMPOSE_LEGACY: i32 = 420;
pub const TEX_NODE_SEPARATE_COLOR: i32 = 425;

// BKE_volume_enums.hh
pub const VOLUME_GRID_FLOAT: i32 = 2;
pub const VOLUME_GRID_VECTOR_FLOAT: i32 = 7;

// DNA_ID.h
pub const FILTER_ID_ALL: u64 = 4396972769279;
pub const FILTER_ID_GR: i32 = 64;
pub const FILTER_ID_SCE: i32 = 1048576;
pub const ID_FLAG_EMBEDDED_DATA: i32 = 1024;
pub const ID_FLAG_FAKEUSER: i32 = 512;
pub const LIBOVERRIDE_FLAG_SYSTEM_DEFINED: i32 = 2;
pub const LIBOVERRIDE_OP_FLAG_IDPOINTER_MATCH_REFERENCE: i32 = 256;
pub const LIBOVERRIDE_OP_INSERT_AFTER: i32 = 201;
pub const LIBOVERRIDE_OP_NOOP: i32 = 0;

// DNA_ID_enums.h
pub const IDP_ARRAY: i32 = 5;
pub const IDP_BOOLEAN: i32 = 10;
pub const IDP_DOUBLE: i32 = 8;
pub const IDP_FLAG_OVERRIDABLE_LIBRARY: i32 = 1;
pub const IDP_FLAG_STATIC_TYPE: i32 = 16;
pub const IDP_FLOAT: i32 = 2;
pub const IDP_GROUP: i32 = 6;
pub const IDP_ID: i32 = 7;
pub const IDP_INT: i32 = 1;
pub const IDP_STRING: i32 = 0;

// DNA_action_types.h
pub const ADS_OVERLAY_SHOW_OVERLAYS: i32 = 1;
pub const ADS_SHOW_SCENE_STRIP_FRAME_RANGE: i32 = 2;
pub const DNA_DEFAULT_ACTION_LAST_SLOT_HANDLE: i32 = 929201141;
pub const IKSOLVER_ITASC: i32 = 1;
pub const ITASC_TRANSLATE_ROOT_BONES: i32 = 16;
pub const MOTIONPATH_BAKE_CAMERA_SPACE: i32 = 8;
pub const MOTIONPATH_BAKE_HAS_PATHS: i32 = 4;
pub const PCHAN_DRAW_HIDDEN: i32 = 2;
pub const SACTCONT_TIMELINE: i32 = 6;
pub const SACTION_SHOW_MARKERS: i32 = 16384;
pub const TIME_CACHE_SIMULATION_NODES: i32 = 128;

// DNA_anim_enums.h
pub const ADT_NLA_EDIT_NOMAP: i32 = 8;
pub const ADT_NLA_EDIT_ON: i32 = 4;
pub const FCURVE_DISCRETE_VALUES: i32 = 4096;
pub const FCURVE_INT_VALUES: i32 = 2048;
pub const FMODIFIER_FLAG_EXPANDED: i32 = 2;
pub const FMODIFIER_TYPE_CYCLES: i32 = 4;
pub const FMODIFIER_TYPE_ENVELOPE: i32 = 3;
pub const FMODIFIER_TYPE_FN_GENERATOR: i32 = 2;
pub const FMODIFIER_TYPE_GENERATOR: i32 = 1;
pub const FMODIFIER_TYPE_LIMITS: i32 = 8;
pub const FMODIFIER_TYPE_NOISE: i32 = 5;
pub const FMODIFIER_TYPE_SMOOTH: i32 = 10;
pub const FMODIFIER_TYPE_STEPPED: i32 = 9;
pub const NLASTRIP_EXTEND_HOLD: i32 = 0;
pub const NLASTRIP_EXTEND_HOLD_FORWARD: i32 = 1;
pub const NLASTRIP_FLAG_TWEAKUSER: i32 = 16;
pub const NLATRACK_DISABLED: i32 = 1024;
pub const NLATRACK_OVERRIDELIBRARY_LOCAL: i32 = 65536;

// DNA_armature_types.h
pub const ARM_DEF_INVERT_VGROUP: i32 = 16;
pub const ARM_DRAW_TYPE_ARMATURE_DEFINED: i32 = -1;
pub const BBONE_ADD_PARENT_END_ROLL: i32 = 1;
pub const BONE_ADD_PARENT_END_ROLL: i32 = 16777216;
pub const BONE_COLLECTION_ANCESTORS_VISIBLE: i32 = 8;
pub const BONE_COLLECTION_OVERRIDE_LIBRARY_LOCAL: i32 = 4;
pub const BONE_COLLECTION_SELECTABLE: i32 = 2;
pub const BONE_COLLECTION_VISIBLE: i32 = 1;
pub const BONE_CONNECTED: i32 = 16;
pub const BONE_HIDDEN_P: i32 = 64;
pub const BONE_INHERIT_SCALE_NONE_LEGACY: i32 = 4;
pub const BONE_NO_SCALE: i32 = 32768;

// DNA_asset_types.h
pub const ASSET_LIBRARY_ALL: i32 = 2;
pub const ASSET_LIBRARY_ESSENTIALS: i32 = 3;
pub const ASSET_LIBRARY_LOCAL: i32 = 1;

// DNA_boid_types.h
pub const eBoidRuleType_AverageSpeed: i32 = 7;
pub const eBoidRuleType_Avoid: i32 = 2;
pub const eBoidRuleType_AvoidCollision: i32 = 3;
pub const eBoidRuleType_Fight: i32 = 8;
pub const eBoidRuleType_Flock: i32 = 5;
pub const eBoidRuleType_FollowLeader: i32 = 6;
pub const eBoidRuleType_Goal: i32 = 1;
pub const eBoidRuleType_None: i32 = 0;
pub const eBoidRuleType_Separate: i32 = 4;

// DNA_brush_enums.h
pub const BRUSH_ALPHA_PRESSURE: i32 = 4;
pub const BRUSH_COLOR_JITTER_USE_HUE_AT_STROKE: i32 = 1;
pub const BRUSH_COLOR_JITTER_USE_HUE_RAND_PRESS: i32 = 8;
pub const BRUSH_COLOR_JITTER_USE_SAT_AT_STROKE: i32 = 2;
pub const BRUSH_COLOR_JITTER_USE_SAT_RAND_PRESS: i32 = 16;
pub const BRUSH_COLOR_JITTER_USE_VAL_AT_STROKE: i32 = 4;
pub const BRUSH_COLOR_JITTER_USE_VAL_RAND_PRESS: i32 = 32;
pub const BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_RADIUS: i32 = 32;
pub const BRUSH_CURVE_SPHERE: i32 = 2;
pub const BRUSH_DIR_IN: i32 = 512;
pub const BRUSH_JITTER_COLOR: i32 = 1024;
pub const BRUSH_POSE_IK_ANCHORED: i32 = 4;
pub const BRUSH_SPACE_ATTEN: i32 = 262144;
pub const BRUSH_USE_CONNECTED_ONLY: i32 = 8;
pub const GP_BRUSH_UNUSED_2: i32 = 1;
pub const GP_BRUSH_UNUSED_3: i32 = 2;
pub const GP_BRUSH_UNUSED_4: i32 = 4;
pub const GP_BRUSH_UNUSED_5: i32 = 64;
pub const GP_BRUSH_UNUSED_6: i32 = 128;
pub const GP_BRUSH_UNUSED_7: i32 = 256;
pub const SCULPT_BRUSH_TYPE_CLAY_STRIPS: i32 = 18;
pub const SCULPT_BRUSH_TYPE_CLOTH: i32 = 26;
pub const SCULPT_BRUSH_TYPE_PAINT: i32 = 28;
pub const SCULPT_BRUSH_TYPE_POSE: i32 = 22;
pub const SCULPT_BRUSH_TYPE_SMEAR: i32 = 29;

// DNA_cachefile_types.h
pub const CACHEFILE_VELOCITY_UNIT_SECOND: i32 = 1;

// DNA_camera_types.h
pub const CAM_BGIMG_FLAG_OVERRIDE_LIBRARY_LOCAL: i32 = 512;
pub const CAM_PANORAMA_FISHEYE_EQUISOLID: i32 = 2;

// DNA_collection_types.h
pub const COLLECTION_COLOR_NONE: i32 = -1;

// DNA_color_types.h
pub const COLORMANAGE_VIEW_USE_CURVES: i32 = 1;
pub const CUMA_EXTEND_EXTRAPOLATE: i32 = 16;
pub const CUMA_USE_WRAPPING: i32 = 32;
pub const CURVE_TONE_FILMLIKE: i32 = 2;

// DNA_constraint_types.h
pub const CONSTRAINT_EXPAND_DEPRECATED: i32 = 1;
pub const CONSTRAINT_OVERRIDE_LIBRARY_LOCAL: i32 = 2048;
pub const CONSTRAINT_SPACE_LOCAL: i32 = 1;
pub const CONSTRAINT_SPACE_WORLD: i32 = 0;
pub const CONSTRAINT_TYPE_ACTION: i32 = 12;
pub const CONSTRAINT_TYPE_ROTLIMIT: i32 = 5;
pub const CONSTRAINT_TYPE_TRANSFORM_CACHE: i32 = 29;
pub const LIMIT_ROT_LEGACY_BEHAVIOR: i32 = 8;
pub const ROTLIKE_MIX_OFFSET: i32 = 1;
pub const ROTLIKE_MIX_REPLACE: i32 = 0;
pub const ROTLIKE_OFFSET: i32 = 128;

// DNA_curve_enums.h
pub const BEZT_IPO_BEZ: i32 = 2;
pub const CU_3D: i32 = 1;
pub const CU_BEV_MODE_OBJECT: i32 = 1;
pub const CU_BEV_MODE_ROUND: i32 = 0;
pub const CU_NURBS: i32 = 4;
pub const CU_NURB_BEZIER: i32 = 4;
pub const CU_NURB_CUSTOM: i32 = 8;
pub const CU_NURB_CYCLIC: i32 = 1;
pub const CU_NURB_ENDPOINT: i32 = 2;
pub const CU_PATH_CLAMP: i32 = 32;
pub const HD_AUTO: i32 = 1;

// DNA_curveprofile_types.h
pub const PROF_PRESET_LINE: i32 = 0;
pub const PROF_USE_CLIP: i32 = 1;

// DNA_curves_types.h
pub const CURVE_TYPE_BEZIER: i32 = 2;
pub const CURVE_TYPE_NURBS: i32 = 3;
pub const CURVE_TYPE_POLY: i32 = 1;
pub const NURBS_KNOT_MODE_CUSTOM: i32 = 4;
pub const NURBS_KNOT_MODE_NORMAL: i32 = 0;

// DNA_customdata_types.h
pub const CD_PROP_BOOL: i32 = 50;
pub const CD_PROP_BYTE_COLOR: i32 = 17;
pub const CD_PROP_COLOR: i32 = 47;
pub const CD_PROP_FLOAT: i32 = 10;
pub const CD_PROP_FLOAT2: i32 = 49;
pub const CD_PROP_FLOAT3: i32 = 48;
pub const CD_PROP_FLOAT4X4: i32 = 20;
pub const CD_PROP_INT32: i32 = 11;
pub const CD_PROP_INT8: i32 = 45;
pub const CD_PROP_QUATERNION: i32 = 52;
pub const CD_PROP_STRING: i32 = 12;

// DNA_fluid_types.h
pub const FLUID_DOMAIN_BORDER_BACK: i32 = 4;
pub const FLUID_DOMAIN_BORDER_BOTTOM: i32 = 64;
pub const FLUID_DOMAIN_BORDER_FRONT: i32 = 2;
pub const FLUID_DOMAIN_BORDER_LEFT: i32 = 16;
pub const FLUID_DOMAIN_BORDER_RIGHT: i32 = 8;
pub const FLUID_DOMAIN_BORDER_TOP: i32 = 32;
pub const FLUID_DOMAIN_FIELD_PHI: i32 = 14;
pub const FLUID_DOMAIN_TYPE_GAS: i32 = 0;
pub const FLUID_DOMAIN_TYPE_LIQUID: i32 = 1;
pub const FLUID_EFFECTOR_TYPE_COLLISION: i32 = 0;
pub const FLUID_EFFECTOR_TYPE_GUIDE: i32 = 1;
pub const FLUID_FLOW_BEHAVIOR_GEOMETRY: i32 = 2;
pub const FLUID_FLOW_BEHAVIOR_INFLOW: i32 = 0;
pub const FLUID_FLOW_BEHAVIOR_OUTFLOW: i32 = 1;
pub const FLUID_FLOW_TYPE_LIQUID: i32 = 4;
pub const FLUID_FLOW_TYPE_SMOKE: i32 = 1;

// DNA_gpencil_legacy_types.h
pub const GP_DATA_ANNOTATIONS: i32 = 1;
pub const GP_DATA_CURVE_ADAPTIVE_RESOLUTION: i32 = 4194304;
pub const GP_DEFAULT_CURVE_RESOLUTION: i32 = 32;
pub const GP_LAYER_IS_RULER: i32 = 16384;
pub const GP_LAYER_USE_LIGHTS: i32 = 2048;

// DNA_grease_pencil_modifier_types.h
pub const GP_SUBDIV_SIMPLE: i32 = 1;
pub const MOD_LINEART_USE_CACHE: i32 = 16;
pub const eGpencilModifierMode_Expanded_DEPRECATED: i32 = 8;

// DNA_image_types.h
pub const IMA_SRC_TILED: i32 = 6;
pub const IMA_TYPE_COMPOSITE: i32 = 5;
pub const IMA_TYPE_R_RESULT: i32 = 4;

// DNA_layer_types.h
pub const AOV_TYPE_COLOR: i32 = 1;
pub const AOV_TYPE_VALUE: i32 = 0;
pub const EEVEE_RENDER_PASS_UNUSED_8: i32 = 256;
pub const VIEW_LAYER_CRYPTOMATTE_ACCURATE: i32 = 8;
pub const VIEW_LAYER_CRYPTOMATTE_ALL: i32 = 7;
pub const VIEW_LAYER_CRYPTOMATTE_ASSET: i32 = 4;
pub const VIEW_LAYER_CRYPTOMATTE_MATERIAL: i32 = 2;
pub const VIEW_LAYER_CRYPTOMATTE_OBJECT: i32 = 1;
pub const VIEW_LAYER_RENDER: i32 = 1;

// DNA_light_types.h
pub const LA_AREA: i32 = 4;
pub const LA_LOCAL: i32 = 0;
pub const LA_SHADOW: i32 = 1;
pub const LA_SHAD_RES_ABSOLUTE: i32 = 4194304;
pub const LA_SPOT: i32 = 2;
pub const LA_SUN: i32 = 1;
pub const LA_USE_SOFT_FALLOFF: i32 = 2097152;

// DNA_lightprobe_types.h
pub const LIGHTPROBE_GRID_CAPTURE_EMISSION: i32 = 4;
pub const LIGHTPROBE_GRID_CAPTURE_INDIRECT: i32 = 2;
pub const LIGHTPROBE_GRID_CAPTURE_WORLD: i32 = 1;

// DNA_lineart_types.h
pub const MOD_LINEART_USE_CREASE_ON_SMOOTH_SURFACES: i32 = 32768;

// DNA_mask_types.h
pub const MASK_DRAWFLAG_SPLINE: i32 = 4;

// DNA_material_types.h
pub const GP_MATERIAL_FILL_SHOW: i32 = 512;
pub const GP_MATERIAL_FILL_STYLE_CHECKER: i32 = 2;
pub const GP_MATERIAL_FILL_STYLE_GRADIENT: i32 = 1;
pub const GP_MATERIAL_FILL_STYLE_SOLID: i32 = 0;
pub const GP_MATERIAL_FILL_STYLE_TEXTURE: i32 = 3;
pub const GP_MATERIAL_STROKE_PATTERN: i32 = 128;
pub const GP_MATERIAL_STROKE_SHOW: i32 = 256;
pub const GP_MATERIAL_STROKE_TEX_MIX: i32 = 2048;
pub const LRT_MATERIAL_CUSTOM_OCCLUSION_EFFECTIVENESS: i32 = 2;
pub const MA_BL_SS_REFRACTION: i32 = 2;
pub const MA_BL_THICKNESS_FROM_SHADOW: i32 = 128;
pub const MA_BL_TRANSLUCENCY: i32 = 8;
pub const MA_BL_TRANSPARENT_SHADOW: i32 = 64;
pub const MA_BM_BLEND: i32 = 5;
pub const MA_BM_CLIP: i32 = 3;
pub const MA_BM_HASHED: i32 = 4;
pub const MA_BS_CLIP: i32 = 2;
pub const MA_BS_HASHED: i32 = 3;
pub const MA_BS_NONE: i32 = 0;
pub const MA_BS_SOLID: i32 = 1;
pub const MA_DISPLACEMENT_BUMP: i32 = 0;
pub const MA_RAMP_BLEND: i32 = 0;
pub const MA_SURFACE_METHOD_DEFERRED: i32 = 0;
pub const MA_SURFACE_METHOD_FORWARD: i32 = 1;
pub const MA_THICKNESS_SLAB: i32 = 1;

// DNA_mesh_types.h
pub const ME_AUTOSMOOTH_LEGACY: i32 = 32;
pub const ME_NO_OVERLAPPING_TOPOLOGY: i32 = 2048;
pub const ME_SYMMETRY_X: i32 = 1;
pub const ME_SYMMETRY_Y: i32 = 2;
pub const ME_SYMMETRY_Z: i32 = 4;

// DNA_modifier_enums.h
pub const DT_LAYERS_ALL_SRC: i32 = -2;
pub const DT_LAYERS_NAME_DST: i32 = -2;
pub const GP_ARRAY_USE_OB_OFFSET: i32 = 512;
pub const GP_ARRAY_USE_OFFSET: i32 = 128;
pub const GP_NOISE_FULL_STROKE: i32 = 16;
pub const GP_NOISE_MOD_LOCATION: i32 = 2;
pub const GP_NOISE_MOD_STRENGTH: i32 = 4;
pub const GP_NOISE_MOD_THICKNESS: i32 = 8;
pub const GP_NOISE_MOD_UV: i32 = 512;

// DNA_modifier_types.h
pub const MOD_BEVEL_AFFECT_EDGES: i32 = 1;
pub const MOD_BEVEL_AFFECT_VERTICES: i32 = 0;
pub const MOD_BEVEL_CUSTOM_PROFILE_DEPRECATED: i32 = 128;
pub const MOD_BEVEL_HARDEN_NORMALS: i32 = 32768;
pub const MOD_BEVEL_PROFILE_CUSTOM: i32 = 1;
pub const MOD_BEVEL_PROFILE_SUPERELLIPSE: i32 = 0;
pub const MOD_BEVEL_VERT_DEPRECATED: i32 = 2;
pub const MOD_FLUID_TYPE_DOMAIN: i32 = 1;
pub const MOD_FLUID_TYPE_EFFEC: i32 = 4;
pub const MOD_FLUID_TYPE_FLOW: i32 = 2;
pub const MOD_MESHSEQ_INTERPOLATE_VERTICES: i32 = 16;
pub const MOD_WEIGHTEDNORMAL_KEEP_SHARP: i32 = 1;
pub const MOD_WVG_EDIT_WEIGHTS_NORMALIZE: i32 = 1;
pub const MOD_WVG_PROXIMITY_INVERT_VGROUP_MASK: i32 = 8;
pub const MOD_WVG_PROXIMITY_WEIGHTS_NORMALIZE: i32 = 32;
pub const NODES_MODIFIER_BAKE_TARGET_DISK: i32 = 2;
pub const NODES_MODIFIER_BAKE_TARGET_INHERIT: i32 = 0;
pub const NODES_MODIFIER_BAKE_TARGET_PACKED: i32 = 1;
pub const NODES_MODIFIER_PANEL_WARNINGS: i32 = 5;
pub const SUBSURF_ADAPTIVE_SPACE_PIXEL: i32 = 0;
pub const eBooleanModifierFlag_Object: i32 = 2;
pub const eBooleanModifierSolver_Float: i32 = 0;
pub const eModifierFlag_OverrideLibrary_Local: i32 = 1;
pub const eModifierMode_Editmode: i32 = 4;
pub const eModifierMode_Expanded_DEPRECATED: i32 = 16;
pub const eModifierMode_Realtime: i32 = 1;
pub const eModifierMode_Render: i32 = 2;
pub const eModifierType_Armature: i32 = 8;
pub const eModifierType_Bevel: i32 = 24;
pub const eModifierType_Fluid: i32 = 56;
pub const eModifierType_Fluidsim: i32 = 26;
pub const eModifierType_Lattice: i32 = 2;
pub const eModifierType_MeshDeform: i32 = 18;
pub const eModifierType_Nodes: i32 = 57;
pub const eModifierType_NormalEdit: i32 = 50;
pub const eModifierType_Smoke: i32 = 31;
pub const eModifierType_WeightedNormal: i32 = 54;
pub const eSubsurfModifierFlag_UseAdaptiveSubdivision: i32 = 128;

// DNA_node_tree_interface_types.h
pub const NODE_DEFAULT_INPUT_POSITION_FIELD: i32 = 4;
pub const NODE_DEFAULT_INPUT_VALUE: i32 = 0;
pub const NODE_INTERFACE_PANEL_ALLOW_CHILD_PANELS_LEGACY: i32 = 2;
pub const NODE_INTERFACE_SOCKET_HIDE_IN_MODIFIER: i32 = 8;
pub const NODE_INTERFACE_SOCKET_HIDE_VALUE: i32 = 4;
pub const NODE_INTERFACE_SOCKET_INPUT: i32 = 1;
pub const NODE_INTERFACE_SOCKET_LAYER_SELECTION: i32 = 64;
pub const NODE_INTERFACE_SOCKET_OPTIONAL_LABEL: i32 = 1024;
pub const NODE_INTERFACE_SOCKET_OUTPUT: i32 = 2;
pub const NODE_INTERFACE_SOCKET_SINGLE_VALUE_ONLY_LEGACY: i32 = 32;

// DNA_node_types.h
pub const CMP_NODE_ALPHA_CONVERT_PREMULTIPLY: i32 = 0;
pub const CMP_NODE_ALPHA_CONVERT_UNPREMULTIPLY: i32 = 1;
pub const CMP_NODE_BLUR_ASPECT_X: i32 = 2;
pub const CMP_NODE_BLUR_ASPECT_Y: i32 = 1;
pub const CMP_NODE_BLUR_TYPE_FAST_GAUSS: i32 = 7;
pub const CMP_NODE_COLOR_BALANCE_LGG: i32 = 0;
pub const CMP_NODE_COMBSEP_COLOR_HSV: i32 = 1;
pub const CMP_NODE_COMBSEP_COLOR_RGB: i32 = 0;
pub const CMP_NODE_COMBSEP_COLOR_YCC: i32 = 3;
pub const CMP_NODE_COMBSEP_COLOR_YUV: i32 = 4;
pub const CMP_NODE_CRYPTOMATTE_SOURCE_RENDER: i32 = 0;
pub const CMP_NODE_DENOISE_PREFILTER_ACCURATE: i32 = 2;
pub const CMP_NODE_EXTENSION_MODE_CLIP: i32 = 0;
pub const CMP_NODE_EXTENSION_MODE_REPEAT: i32 = 2;
pub const CMP_NODE_GLARE_BLOOM: i32 = 4;
pub const CMP_NODE_GLARE_QUALITY_HIGH: i32 = 0;
pub const CMP_NODE_GLARE_SUN_BEAMS: i32 = 5;
pub const CMP_NODE_INTERPOLATION_ANISOTROPIC: i32 = 3;
pub const CMP_NODE_INTERPOLATION_BILINEAR: i32 = 1;
pub const CMP_NODE_LENS_DISTORTION_HORIZONTAL: i32 = 1;
pub const CMP_NODE_LENS_DISTORTION_RADIAL: i32 = 0;
pub const CMP_NODE_MASK_FLAG_MOTION_BLUR: i32 = 4;
pub const CMP_NODE_MASK_FLAG_NO_FEATHER: i32 = 2;
pub const CMP_NODE_OUTPUT_IGNORE_ALPHA: i32 = 1;
pub const CMP_NODE_RELATIVE_TO_PIXEL_DATA_TYPE_FLOAT: i32 = 0;
pub const CMP_NODE_RELATIVE_TO_PIXEL_DATA_TYPE_VECTOR: i32 = 1;
pub const CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_GREATER: i32 = 3;
pub const CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_PER_DIMENSION: i32 = 0;
pub const CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_X: i32 = 1;
pub const CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_Y: i32 = 2;
pub const CMP_NODE_SCALE_RENDER_SIZE: i32 = 3;
pub const CMP_NODE_SETALPHA_MODE_REPLACE_ALPHA: i32 = 1;
pub const CMP_NODE_TRANSLATE_REPEAT_AXIS_NONE: i32 = 0;
pub const CMP_NODE_TRANSLATE_REPEAT_AXIS_X: i32 = 1;
pub const CMP_NODE_TRANSLATE_REPEAT_AXIS_XY: i32 = 3;
pub const CMP_NODE_TRANSLATE_REPEAT_AXIS_Y: i32 = 2;
pub const COMPOSIT_NODE_ASSET_SCENE_EFFECT: i32 = 2;
pub const COMPOSIT_NODE_ASSET_STRIP_MODIFIER: i32 = 1;
pub const GEO_NODE_ASSET_MODIFIER: i32 = 64;
pub const GEO_NODE_ATTRIBUTE_TRANSFER_INDEX: i32 = 2;
pub const GEO_NODE_ATTRIBUTE_TRANSFER_NEAREST: i32 = 1;
pub const GEO_NODE_ATTRIBUTE_TRANSFER_NEAREST_FACE_INTERPOLATED: i32 = 0;
pub const GEO_NODE_EXTRUDE_MESH_EDGES: i32 = 1;
pub const GEO_NODE_MERGE_BY_DISTANCE_MODE_ALL: i32 = 0;
pub const GEO_NODE_REALIZE_TO_POINT_DOMAIN: i32 = 1;
pub const GEO_NODE_TRANSFORM_SPACE_RELATIVE: i32 = 1;
pub const NODE_BOOLEAN_MATH_AND: i32 = 0;
pub const NODE_CLAMP_MINMAX: i32 = 0;
pub const NODE_COLLAPSED: i32 = 8;
pub const NODE_COMBSEP_COLOR_HSV: i32 = 1;
pub const NODE_COMBSEP_COLOR_RGB: i32 = 0;
pub const NODE_COMPARE_GREATER_EQUAL: i32 = 3;
pub const NODE_COMPARE_LESS_EQUAL: i32 = 1;
pub const NODE_DO_OUTPUT: i32 = 64;
pub const NODE_INIT: i32 = 65536;
pub const NODE_LINK_VALID: i32 = 2;
pub const NODE_MAP_RANGE_LINEAR: i32 = 0;
pub const NODE_MATH_ABSOLUTE: i32 = 18;
pub const NODE_MATH_ADD: i32 = 0;
pub const NODE_MATH_ARCCOSINE: i32 = 8;
pub const NODE_MATH_ARCSINE: i32 = 7;
pub const NODE_MATH_ARCTANGENT: i32 = 9;
pub const NODE_MATH_CEIL: i32 = 21;
pub const NODE_MATH_COSINE: i32 = 5;
pub const NODE_MATH_FLOOR: i32 = 20;
pub const NODE_MATH_FRACTION: i32 = 22;
pub const NODE_MATH_GREATER_THAN: i32 = 16;
pub const NODE_MATH_MAXIMUM: i32 = 13;
pub const NODE_MATH_MINIMUM: i32 = 12;
pub const NODE_MATH_MULTIPLY: i32 = 2;
pub const NODE_MATH_POWER: i32 = 10;
pub const NODE_MATH_ROUND: i32 = 14;
pub const NODE_MATH_SINE: i32 = 4;
pub const NODE_MATH_SQRT: i32 = 23;
pub const NODE_MATH_SUBTRACT: i32 = 1;
pub const NODE_MATH_TANGENT: i32 = 6;
pub const NODE_MIX_MODE_UNIFORM: i32 = 0;
pub const NODE_MUTED: i32 = 512;
pub const NODE_OPTIONS: i32 = 2;
pub const NODE_PANEL_COLLAPSED: i32 = 1;
pub const NODE_PREVIEW: i32 = 4;
pub const NODE_SELECT: i32 = 1;
pub const NODE_VECTOR_MATH_ABSOLUTE: i32 = 17;
pub const NODE_VECTOR_MATH_ADD: i32 = 0;
pub const NODE_VECTOR_MATH_CROSS_PRODUCT: i32 = 4;
pub const NODE_VECTOR_MATH_DOT_PRODUCT: i32 = 7;
pub const NODE_VECTOR_MATH_LENGTH: i32 = 9;
pub const NODE_VECTOR_MATH_MAXIMUM: i32 = 19;
pub const NODE_VECTOR_MATH_MINIMUM: i32 = 18;
pub const NODE_VECTOR_MATH_MULTIPLY: i32 = 2;
pub const NODE_VECTOR_MATH_NORMALIZE: i32 = 11;
pub const NODE_VECTOR_MATH_SCALE: i32 = 10;
pub const NODE_VECTOR_MATH_SUBTRACT: i32 = 1;
pub const NODE_VIEWER_SHORTCUT_NONE: i32 = 0;
pub const NTREE_COMPOSIT: i32 = 1;
pub const NTREE_CUSTOM: i32 = -1;
pub const NTREE_GEOMETRY: i32 = 3;
pub const NTREE_SHADER: i32 = 0;
pub const NTREE_TEXTURE: i32 = 2;
pub const NTREE_UNUSED_2: i32 = 4;
pub const SHD_BLEND_DIAGONAL: i32 = 3;
pub const SHD_BLEND_LINEAR: i32 = 0;
pub const SHD_BLEND_QUADRATIC: i32 = 1;
pub const SHD_GLOSSY_GGX: i32 = 2;
pub const SHD_GLOSSY_SHARP_DEPRECATED: i32 = 1;
pub const SHD_MATH_CLAMP: i32 = 1;
pub const SHD_MIXRGB_CLAMP: i32 = 2;
pub const SHD_MIXRGB_USE_ALPHA: i32 = 1;
pub const SHD_NOISE_FBM: i32 = 1;
pub const SHD_NOISE_HETERO_TERRAIN: i32 = 4;
pub const SHD_NOISE_MULTIFRACTAL: i32 = 0;
pub const SHD_NOISE_RIDGED_MULTIFRACTAL: i32 = 3;
pub const SHD_NORMAL_MAP_BASE_DISPLACED: i32 = 1;
pub const SHD_OUTPUT_ALL: i32 = 0;
pub const SHD_OUTPUT_CYCLES: i32 = 2;
pub const SHD_OUTPUT_EEVEE: i32 = 1;
pub const SHD_PRINCIPLED_HAIR_CHIANG: i32 = 0;
pub const SHD_SHEEN_ASHIKHMIN: i32 = 0;
pub const SHD_SKY_MULTIPLE_SCATTERING: i32 = 3;
pub const SHD_SKY_SINGLE_SCATTERING: i32 = 2;
pub const SHD_SUBSURFACE_BURLEY: i32 = 3;
pub const SHD_SUBSURFACE_RANDOM_WALK_LEGACY: i32 = 4;
pub const SHD_SUBSURFACE_RANDOM_WALK_SKIN: i32 = 5;
pub const SHD_VECT_TRANSFORM_TYPE_NORMAL: i32 = 2;
pub const SHD_VORONOI_EUCLIDEAN: i32 = 0;
pub const SHD_VORONOI_F1: i32 = 0;
pub const SHD_VORONOI_F2: i32 = 1;
pub const SHD_WAVE_BANDS_DIRECTION_DIAGONAL: i32 = 3;
pub const SHD_WAVE_PROFILE_SIN: i32 = 0;
pub const SHD_WAVE_RINGS_DIRECTION_SPHERICAL: i32 = 3;
pub const SOCK_BOOLEAN: i32 = 4;
pub const SOCK_BUNDLE: i32 = 17;
pub const SOCK_CLOSURE: i32 = 18;
pub const SOCK_COLLAPSED: i32 = 64;
pub const SOCK_COLLECTION: i32 = 11;
pub const SOCK_CUSTOM: i32 = -1;
pub const SOCK_FLOAT: i32 = 0;
pub const SOCK_FONT: i32 = 19;
pub const SOCK_GEOMETRY: i32 = 10;
pub const SOCK_HIDDEN: i32 = 2;
pub const SOCK_HIDE_IN_MODIFIER: i32 = 8192;
pub const SOCK_HIDE_VALUE: i32 = 128;
pub const SOCK_IMAGE: i32 = 9;
pub const SOCK_IN: i32 = 1;
pub const SOCK_INT: i32 = 6;
pub const SOCK_INT_VECTOR: i32 = 24;
pub const SOCK_IS_LINKED: i32 = 4;
pub const SOCK_MASK: i32 = 22;
pub const SOCK_MATERIAL: i32 = 13;
pub const SOCK_MATRIX: i32 = 16;
pub const SOCK_MENU: i32 = 15;
pub const SOCK_MULTI_INPUT: i32 = 2048;
pub const SOCK_OBJECT: i32 = 8;
pub const SOCK_OUT: i32 = 2;
pub const SOCK_RGBA: i32 = 2;
pub const SOCK_ROTATION: i32 = 14;
pub const SOCK_SCENE: i32 = 20;
pub const SOCK_SHADER: i32 = 3;
pub const SOCK_SOUND: i32 = 23;
pub const SOCK_STRING: i32 = 7;
pub const SOCK_TEXTURE: i32 = 12;
pub const SOCK_TEXT_ID: i32 = 21;
pub const SOCK_UNAVAIL: i32 = 8;
pub const SOCK_VECTOR: i32 = 1;

// DNA_object_enums.h
pub const OB_MODE_SCULPT: i32 = 2;
pub const OB_MODE_SCULPT_CURVES: i32 = 4096;
pub const OB_SOLID: i32 = 3;
pub const OB_WIRE: i32 = 2;

// DNA_object_fluidsim_types.h
pub const OB_FLUIDSIM_CONTROL: i32 = 128;
pub const OB_FLUIDSIM_DOMAIN: i32 = 2;
pub const OB_FLUIDSIM_FLUID: i32 = 4;
pub const OB_FLUIDSIM_INFLOW: i32 = 16;
pub const OB_FLUIDSIM_OBSTACLE: i32 = 8;
pub const OB_FLUIDSIM_OUTFLOW: i32 = 32;

// DNA_object_types.h
pub const OB_ARMATURE: i32 = 25;
pub const OB_CURVES: i32 = 27;
pub const OB_CURVES_LEGACY: i32 = 2;
pub const OB_DRAWBOUNDOX: i32 = 1;
pub const OB_DUPLICOLLECTION: i32 = 256;
pub const OB_EMPTY: i32 = 0;
pub const OB_FLAG_USE_SIMULATION_CACHE: i32 = 2048;
pub const OB_FONT: i32 = 4;
pub const OB_GPENCIL_LEGACY: i32 = 26;
pub const OB_GREASE_PENCIL: i32 = 30;
pub const OB_HIDE_CAMERA: i32 = 8;
pub const OB_HIDE_DIFFUSE: i32 = 16;
pub const OB_HIDE_GLOSSY: i32 = 32;
pub const OB_HIDE_RENDER: i32 = 4;
pub const OB_HIDE_SELECT: i32 = 2;
pub const OB_HIDE_SHADOW: i32 = 256;
pub const OB_HIDE_TRANSMISSION: i32 = 64;
pub const OB_HIDE_VIEWPORT: i32 = 1;
pub const OB_HIDE_VOLUME_SCATTER: i32 = 128;
pub const OB_HOLDOUT: i32 = 512;
pub const OB_LAMP: i32 = 10;
pub const OB_MESH: i32 = 1;
pub const OB_SHADOW_CATCHER: i32 = 1024;
pub const OB_SURF: i32 = 3;

// DNA_particle_types.h
pub const PART_FLUID_BUBBLE: i32 = 6;
pub const PART_FLUID_FLIP: i32 = 4;
pub const PART_FLUID_FOAM: i32 = 7;
pub const PART_FLUID_SPRAY: i32 = 5;
pub const PART_PHYS_NO: i32 = 0;

// DNA_pointcache_types.h
pub const PTCACHE_COMPRESS_LZMA_DEPRECATED: i32 = 2;
pub const PTCACHE_COMPRESS_LZO_DEPRECATED: i32 = 1;
pub const PTCACHE_COMPRESS_ZSTD_FILTERED: i32 = 3;
pub const PTCACHE_DISK_CACHE: i32 = 64;

// DNA_rigidbody_types.h
pub const RBC_TYPE_6DOF_SPRING: i32 = 6;
pub const RBC_TYPE_MOTOR: i32 = 11;
pub const RBC_TYPE_SLIDER: i32 = 3;

// DNA_scene_enums.h
pub const PAINT_SYMMETRY_FEATHER: i32 = 8;
pub const S3D_DISPLAY_ANAGLYPH: i32 = 0;
pub const S3D_DISPLAY_PAGEFLIP: i32 = 2;
pub const SCE_PASS_COMBINED: i32 = 1;
pub const UNIFIED_PAINT_FLAG_UNUSED_0: i32 = 8;
pub const UNIFIED_PAINT_FLAG_UNUSED_1: i32 = 16;

// DNA_scene_types.h
pub const GP_PROJECT_CURSOR: i32 = 32;
pub const GP_PROJECT_VIEWSPACE: i32 = 1;
pub const MAXFRAME: i32 = 1048574;
pub const MEDIA_TYPE_IMAGE: i32 = 0;
pub const MEDIA_TYPE_MULTI_LAYER_IMAGE: i32 = 1;
pub const MEDIA_TYPE_VIDEO: i32 = 2;
pub const MINAFRAME: i32 = -1048574;
pub const PAINT_SHOW_BRUSH: i32 = 1;
pub const RAYTRACE_EEVEE_DENOISE_BILATERAL: i32 = 4;
pub const RAYTRACE_EEVEE_DENOISE_SPATIAL: i32 = 1;
pub const RAYTRACE_EEVEE_DENOISE_TEMPORAL: i32 = 2;
pub const RAYTRACE_EEVEE_USE_DENOISE: i32 = 1;
pub const R_BAKE_LORES_MESH: i32 = 32;
pub const R_BAKE_MULTIRES: i32 = 16;
pub const R_BAKE_NORMALS: i32 = 0;
pub const R_BORDER: i32 = 512;
pub const R_CROP: i32 = 2048;
pub const R_DOCOMP: i32 = 64;
pub const R_EXTENSION: i32 = 16;
pub const R_IMF_IMTYPE_FFMPEG: i32 = 24;
pub const R_IMF_IMTYPE_MULTILAYER: i32 = 28;
pub const R_IMF_IMTYPE_OPENEXR: i32 = 23;
pub const R_IMF_IMTYPE_RADHDR: i32 = 21;
pub const R_MBLUR: i32 = 16384;
pub const R_SIMPLIFY: i32 = 16777216;
pub const SCE_COMPOSITOR_DENOISE_BALANCED: i32 = 1;
pub const SCE_COMPOSITOR_DENOISE_HIGH: i32 = 0;
pub const SCE_COMPOSITOR_DEVICE_GPU: i32 = 1;
pub const SCE_EEVEE_MOTION_BLUR_ENABLED_DEPRECATED: i32 = 512;
pub const SCE_EEVEE_SHADOW_ENABLED: i32 = 16777216;
pub const SCE_EEVEE_VOLUME_CUSTOM_RANGE: i32 = 134217728;
pub const SCE_MB_CENTER: i32 = 0;
pub const SCE_MB_END: i32 = 2;
pub const SCE_MB_START: i32 = 1;
pub const SCE_NLA_EDIT_ON: i32 = 4;
pub const SCE_SNAP: i32 = 1;
pub const SCE_SNAP_INDIVIDUAL_NEAREST: i32 = 512;
pub const SCE_SNAP_INDIVIDUAL_PROJECT: i32 = 1024;
pub const SCE_SNAP_TO_EDGE: i32 = 16;
pub const SCE_SNAP_TO_EDGE_MIDPOINT: i32 = 2;
pub const SCE_SNAP_TO_EDGE_PERPENDICULAR: i32 = 8;
pub const SCE_SNAP_TO_FACE: i32 = 32;
pub const SCE_SNAP_TO_FRAME: i32 = 1;
pub const SCE_SNAP_TO_GRID: i32 = 128;
pub const SCE_SNAP_TO_INCLUDE_EDITED: i32 = 256;
pub const SCE_SNAP_TO_INCLUDE_NONEDITED: i32 = 512;
pub const SCE_SNAP_TO_INCREMENT: i32 = 256;
pub const SCE_SNAP_TO_KEYS: i32 = 8;
pub const SCE_SNAP_TO_MARKERS: i32 = 4;
pub const SCE_SNAP_TO_SECOND: i32 = 2;
pub const SCE_SNAP_TO_STRIPS: i32 = 16;
pub const SCE_SNAP_TO_VERTEX: i32 = 5;
pub const SCE_SNAP_TO_VOLUME: i32 = 64;
pub const SEQ_OVERLAP_SHUFFLE: i32 = 2;
pub const SEQ_SNAP_TO_CURRENT_FRAME: i32 = 2;
pub const SEQ_SNAP_TO_STRIPS: i32 = 1;
pub const SEQ_SNAP_TO_STRIP_HOLD: i32 = 4;
pub const UV_FLAG_SELECT_ISLAND: i32 = 4;
pub const UV_SELECT_VERT: i32 = 1;

// DNA_screen_types.h
pub const AREA_FLAG_ACTIVE_TOOL_UPDATE: i32 = 16;
pub const AREA_FLAG_UNUSED_6: i32 = 64;
pub const PNL_CLOSED: i32 = 4;
pub const PNL_UNUSED_1: i32 = 2;
pub const RGN_ALIGN_BOTTOM: i32 = 2;
pub const RGN_ALIGN_LEFT: i32 = 3;
pub const RGN_ALIGN_NONE: i32 = 0;
pub const RGN_ALIGN_RIGHT: i32 = 4;
pub const RGN_ALIGN_TOP: i32 = 1;
pub const RGN_FLAG_DYNAMIC_SIZE: i32 = 4;
pub const RGN_FLAG_HIDDEN: i32 = 1;
pub const RGN_FLAG_HIDDEN_BY_USER: i32 = 128;
pub const RGN_FLAG_NO_USER_RESIZE: i32 = 16;
pub const RGN_SPLIT_PREV: i32 = 32;
pub const RGN_TYPE_CHANNELS: i32 = 2;
pub const RGN_TYPE_EXECUTE: i32 = 10;
pub const RGN_TYPE_FOOTER: i32 = 11;
pub const RGN_TYPE_HEADER: i32 = 1;
pub const RGN_TYPE_PREVIEW: i32 = 7;
pub const RGN_TYPE_TOOLS: i32 = 5;
pub const RGN_TYPE_TOOL_HEADER: i32 = 12;
pub const RGN_TYPE_TOOL_PROPS: i32 = 6;
pub const RGN_TYPE_UI: i32 = 4;
pub const RGN_TYPE_WINDOW: i32 = 0;
pub const UI_PANEL_DATA_EXPAND_ROOT: i32 = 1;

// DNA_sequence_types.h
pub const SEQ_CACHE_STORE_FINAL_OUT: i32 = 8;
pub const SEQ_CACHE_STORE_RAW: i32 = 1;
pub const SEQ_CACHE_UNUSED_5: i32 = 32;
pub const SEQ_CACHE_UNUSED_6: i32 = 64;
pub const SEQ_CACHE_UNUSED_7: i32 = 128;
pub const SEQ_CACHE_UNUSED_8: i32 = 256;
pub const SEQ_CACHE_UNUSED_9: i32 = 512;
pub const SEQ_COLOR_BALANCE_METHOD_LIFTGAMMAGAIN: i32 = 0;
pub const SEQ_EDIT_SHOW_MISSING_MEDIA: i32 = 1;
pub const SEQ_SINGLE_FRAME_CONTENT: i32 = 262144;
pub const SEQ_SPEED_FRAME_NUMBER: i32 = 3;
pub const SEQ_SPEED_LENGTH: i32 = 2;
pub const SEQ_SPEED_MULTIPLY: i32 = 1;
pub const SEQ_SPEED_STRETCH: i32 = 0;
pub const SEQ_TEXT_ALIGN_X_LEFT: i32 = 0;
pub const SEQ_TEXT_USE_ABSOLUTE_LINE_SPACING: i32 = 32;
pub const SEQ_TRANSFORM_FILTER_AUTO: i32 = -1;
pub const SEQ_TRANSFORM_FILTER_BILINEAR: i32 = 1;
pub const SEQ_USE_EFFECT_DEFAULT_FADE: i32 = 4194304;
pub const SEQ_USE_PROXY: i32 = 32768;
pub const STRIP_BLEND_ALPHAOVER: i32 = 11;
pub const STRIP_BLEND_OVERDROP_REMOVED: i32 = 15;
pub const STRIP_COLOR_NONE: i32 = -1;
pub const STRIP_MODIFIER_FLAG_ACTIVE: i32 = 4;
pub const STRIP_MODIFIER_FLAG_MUTE: i32 = 1;
pub const STRIP_MODIFIER_FLAG_SHOW_PREVIEW: i32 = 8;
pub const STRIP_TYPE_ADD: i32 = 9;
pub const STRIP_TYPE_ALPHAOVER: i32 = 11;
pub const STRIP_TYPE_ALPHAUNDER: i32 = 12;
pub const STRIP_TYPE_COLOR: i32 = 28;
pub const STRIP_TYPE_COLORMIX: i32 = 42;
pub const STRIP_TYPE_COMPOSITOR: i32 = 16;
pub const STRIP_TYPE_CROSS: i32 = 8;
pub const STRIP_TYPE_GAMCROSS: i32 = 13;
pub const STRIP_TYPE_GAUSSIAN_BLUR: i32 = 40;
pub const STRIP_TYPE_GLOW: i32 = 26;
pub const STRIP_TYPE_IMAGE: i32 = 0;
pub const STRIP_TYPE_MASK: i32 = 7;
pub const STRIP_TYPE_META: i32 = 1;
pub const STRIP_TYPE_MOVIE: i32 = 3;
pub const STRIP_TYPE_MOVIECLIP: i32 = 6;
pub const STRIP_TYPE_MUL: i32 = 14;
pub const STRIP_TYPE_OVERDROP_REMOVED: i32 = 15;
pub const STRIP_TYPE_SCENE: i32 = 2;
pub const STRIP_TYPE_SOUND: i32 = 4;
pub const STRIP_TYPE_SOUND_HD: i32 = 5;
pub const STRIP_TYPE_SPEED: i32 = 29;
pub const STRIP_TYPE_SUB: i32 = 10;
pub const STRIP_TYPE_TEXT: i32 = 41;
pub const STRIP_TYPE_TRANSFORM_LEGACY: i32 = 27;
pub const STRIP_TYPE_WIPE: i32 = 25;

// DNA_shader_fx_types.h
pub const eShaderFxColorizeMode_GrayScale: i32 = 0;
pub const eShaderFxColorizeMode_Sepia: i32 = 1;
pub const eShaderFxFlag_OverrideLibrary_Local: i32 = 1;
pub const eShaderFxMode_Expanded_DEPRECATED: i32 = 8;

// DNA_space_enums.h
pub const FILE_ASSET_IMPORT_APPEND: i32 = 1;
pub const FILE_ASSET_IMPORT_APPEND_REUSE: i32 = 2;
pub const FILE_ASSET_IMPORT_FOLLOW_PREFS: i32 = 3;
pub const FILE_ASSET_IMPORT_INSTANCE_COLLECTIONS_ON_LINK: i32 = 1;
pub const FILE_BROWSE_MODE_ASSETS: i32 = 1;
pub const FILE_DETAILS_DATETIME: i32 = 2;
pub const FILE_DETAILS_SIZE: i32 = 1;
pub const FILE_PARAMS_FLAG_UNUSED_1: i32 = 1;
pub const FILE_PARAMS_FLAG_UNUSED_2: i32 = 64;
pub const FILE_PARAMS_FLAG_UNUSED_3: i32 = 512;
pub const FILE_PATH_TOKENS_ALLOW: i32 = 1024;
pub const FILE_SORT_ASSET_CATALOG: i32 = 5;
pub const PROPERTIES_SYNC_AUTO: i32 = 0;
pub const SC_SHOW_CURSOR: i32 = 2;
pub const SC_SHOW_OVERLAYS: i32 = 1;
pub const SEQ_CACHE_SHOW_FINAL_OUT: i32 = 32;
pub const SEQ_CLAMP_VIEW: i32 = 8;
pub const SEQ_DRAW_IMG_IMBUF: i32 = 1;
pub const SEQ_DRAW_UNUSED_0: i32 = 1;
pub const SEQ_PREVIEW_SHOW_GPENCIL: i32 = 16;
pub const SEQ_PREVIEW_SHOW_METADATA: i32 = 1024;
pub const SEQ_PREVIEW_SHOW_OUTLINE_SELECTED: i32 = 4;
pub const SEQ_PREVIEW_SHOW_SAFE_CENTER: i32 = 512;
pub const SEQ_PREVIEW_SHOW_SAFE_MARGINS: i32 = 8;
pub const SEQ_RENDER_SIZE_FULL_DEPRECATED: i32 = 100;
pub const SEQ_RENDER_SIZE_PROXY_100: i32 = 99;
pub const SEQ_RENDER_SIZE_PROXY_25: i32 = 25;
pub const SEQ_RENDER_SIZE_PROXY_50: i32 = 50;
pub const SEQ_RENDER_SIZE_PROXY_75: i32 = 75;
pub const SEQ_SHOW_MARKERS: i32 = 2048;
pub const SEQ_SHOW_OVERLAY: i32 = 8192;
pub const SEQ_TIMELINE_SHOW_FCURVES: i32 = 32;
pub const SEQ_TIMELINE_SHOW_GRID: i32 = 262144;
pub const SEQ_TIMELINE_SHOW_STRIP_COLOR_TAG: i32 = 8;
pub const SEQ_TIMELINE_SHOW_STRIP_DURATION: i32 = 65536;
pub const SEQ_TIMELINE_SHOW_STRIP_NAME: i32 = 16384;
pub const SEQ_TIMELINE_SHOW_STRIP_OFFSETS: i32 = 2;
pub const SEQ_TIMELINE_SHOW_STRIP_RETIMING: i32 = 16;
pub const SEQ_TIMELINE_SHOW_STRIP_SOURCE: i32 = 32768;
pub const SEQ_USE_PROXIES: i32 = 131072;
pub const SEQ_VIEW_PREVIEW: i32 = 2;
pub const SEQ_VIEW_SEQUENCE_PREVIEW: i32 = 3;
pub const SIPO_SHOW_MARKERS: i32 = 65536;
pub const SI_FLAG_UNUSED_18: i32 = 262144;
pub const SI_FLAG_UNUSED_20: i32 = 1048576;
pub const SI_GRID_SHAPE_FIXED: i32 = 1;
pub const SI_MODE_PAINT: i32 = 1;
pub const SI_NO_DRAW_TEXPAINT: i32 = 33554432;
pub const SI_NO_DRAW_UV_GUIDE: i32 = -2147483648;
pub const SI_OVERLAY_SHOW_GRID_BACKGROUND: i32 = 2;
pub const SI_OVERLAY_SHOW_OVERLAYS: i32 = 1;
pub const SNLA_SHOW_MARKERS: i32 = 256;
pub const SNODE_FLAG_UNUSED_5: i32 = 32;
pub const SN_OVERLAY_SHOW_NAMED_ATTRIBUTES: i32 = 32;
pub const SN_OVERLAY_SHOW_OVERLAYS: i32 = 2;
pub const SN_OVERLAY_SHOW_PATH: i32 = 16;
pub const SN_OVERLAY_SHOW_PREVIEWS: i32 = 64;
pub const SN_OVERLAY_SHOW_REROUTE_AUTO_LABELS: i32 = 128;
pub const SN_OVERLAY_SHOW_WIRE_COLORS: i32 = 4;
pub const SO_FILTER_CLEARED_1: i32 = 2;
pub const SO_FILTER_NO_VIEW_LAYERS: i32 = 262144;
pub const SO_FILTER_OB_HIDDEN: i32 = 2;
pub const SO_FILTER_OB_STATE_INVERSE: i32 = 16384;
pub const SO_FILTER_OB_VISIBLE: i32 = 1;
pub const SO_MODE_COLUMN: i32 = 64;
pub const SO_RESTRICT_RENDER: i32 = 16;
pub const SO_SYNC_SELECT: i32 = 32;
pub const SPACE_ACTION: i32 = 12;
pub const SPACE_CLIP: i32 = 20;
pub const SPACE_EMPTY: i32 = 0;
pub const SPACE_GRAPH: i32 = 2;
pub const SPACE_IMAGE: i32 = 6;
pub const SPACE_NLA: i32 = 13;
pub const SPACE_SEQ: i32 = 8;
pub const SPACE_VIEW3D: i32 = 1;
pub const SPREADSHEET_FILTER_ENABLE: i32 = 2;
pub const ST_FLAG_UNUSED_4: i32 = 16;

// DNA_text_types.h
pub const TXT_ISSCRIPT: i32 = 16;

// DNA_texture_types.h
pub const MTEX_FLAT: i32 = 0;
pub const PROJ_X: i32 = 1;
pub const PROJ_Y: i32 = 2;
pub const PROJ_Z: i32 = 3;
pub const TEXMAP_CLIP_MAX: i32 = 2;
pub const TEXMAP_CLIP_MIN: i32 = 1;
pub const TEXMAP_TYPE_POINT: i32 = 0;

// DNA_tracking_types.h
pub const REFINE_FOCAL_LENGTH: i32 = 1;
pub const REFINE_PRINCIPAL_POINT: i32 = 2;
pub const REFINE_RADIAL_DISTORTION: i32 = 4;
pub const TRACKING_OBJECT_CAMERA: i32 = 1;

// DNA_view2d_types.h
pub const V2D_ALIGN_FREE: i32 = 0;
pub const V2D_ALIGN_NO_NEG_Y: i32 = 8;
pub const V2D_KEEPASPECT: i32 = 2;
pub const V2D_KEEPOFS_X: i32 = 8;
pub const V2D_KEEPOFS_Y: i32 = 16;
pub const V2D_KEEPTOT_FREE: i32 = 0;
pub const V2D_KEEPZOOM: i32 = 4;
pub const V2D_LIMITZOOM: i32 = 1;
pub const V2D_SCROLL_BOTTOM: i32 = 8;
pub const V2D_SCROLL_RIGHT: i32 = 2;
pub const V2D_SCROLL_VERTICAL_HIDE: i32 = 128;
pub const V2D_VIEWSYNC_AREA_VERTICAL: i32 = 2;
pub const V2D_VIEWSYNC_SCREEN_TIME: i32 = 1;
pub const V2D_ZOOM_IGNORE_KEEPOFS: i32 = 4096;

// DNA_view3d_enums.h
pub const V3D_OFSDRAW_SHOW_ANNOTATION: i32 = 1;
pub const V3D_OFSDRAW_SHOW_GRIDFLOOR: i32 = 4;
pub const V3D_OFSDRAW_SHOW_SELECTION: i32 = 8;
pub const V3D_OFSDRAW_XR_SHOW_CONTROLLERS: i32 = 16;
pub const V3D_OFSDRAW_XR_SHOW_CUSTOM_OVERLAYS: i32 = 32;

// DNA_view3d_types.h
pub const V3D_AROUND_CENTER_MEDIAN: i32 = 3;
pub const V3D_OVERLAY_FADE_INACTIVE: i32 = 4096;
pub const V3D_OVERLAY_SCULPT_CURVES_CAGE: i32 = 65536;
pub const V3D_OVERLAY_SCULPT_SHOW_FACE_SETS: i32 = 32768;
pub const V3D_OVERLAY_SCULPT_SHOW_MASK: i32 = 16384;
pub const V3D_OVERLAY_VIEWER_ATTRIBUTE: i32 = 8192;
pub const V3D_SHADING_SCENE_LIGHTS_RENDER: i32 = 4096;
pub const V3D_SHADING_SCENE_WORLD_RENDER: i32 = 8192;
pub const V3D_SHADING_WORLD_ORIENTATION: i32 = 512;
pub const V3D_SHOW_CAMERA_GUIDES: i32 = 262144;
pub const V3D_SHOW_CAMERA_PASSEPARTOUT: i32 = 524288;
pub const V3D_SHOW_VIEWER: i32 = 8;

// DNA_windowmanager_types.h
pub const WM_EXTENSIONS_UPDATE_UNSET: i32 = -2;
pub const WM_OUTLINER_SYNC_SELECT_FROM_ALL: i32 = 15;

// DNA_world_types.h
pub const LIGHT_PROBE_RESOLUTION_1024: i32 = 10;
pub const WO_USE_EEVEE_FINITE_VOLUME: i32 = 8;
pub const WO_USE_SUN_SHADOW: i32 = 16;

// DNA_xr_types.h
pub const XR_SESSION_USE_POSITION_TRACKING: i32 = 1;

// RNA_types.hh
pub const PROP_ACCELERATION: i32 = 589848;
pub const PROP_ANGLE: i32 = 327696;
pub const PROP_COLOR_TEMPERATURE: i32 = 917549;
pub const PROP_DIRECTION: i32 = 22;
pub const PROP_DISTANCE: i32 = 65554;
pub const PROP_EULER: i32 = 327706;
pub const PROP_FACTOR: i32 = 15;
pub const PROP_FILEPATH: i32 = 1;
pub const PROP_FREQUENCY: i32 = 983086;
pub const PROP_MASS: i32 = 262193;
pub const PROP_NONE: i32 = 0;
pub const PROP_PERCENTAGE: i32 = 14;
pub const PROP_PIXEL: i32 = 12;
pub const PROP_TIME: i32 = 393233;
pub const PROP_TIME_ABSOLUTE: i32 = 458769;
pub const PROP_TRANSLATION: i32 = 65557;
pub const PROP_UNSIGNED: i32 = 13;
pub const PROP_VELOCITY: i32 = 524311;
pub const PROP_WAVELENGTH: i32 = 852012;
pub const PROP_XYZ: i32 = 29;
