// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesdna/DNA_modifier_types.h (v5.3.1) by tools/dna_modifier_types.py: don't edit.

//! The flags and choices of the modifiers, and the settings a new one has.

#![allow(non_upper_case_globals)]

use dna::*;

/// A struct with the values a new one has (`DNA_struct_default_get`).
pub trait DnaDefault {
    #[must_use]
    fn new() -> Self;
}

// `eArrayGpencil_Flag`.
pub const GP_ARRAY_INVERT_LAYER: i32 = 4;
pub const GP_ARRAY_INVERT_PASS: i32 = 8;
pub const GP_ARRAY_INVERT_LAYERPASS: i32 = 32;
pub const GP_ARRAY_INVERT_MATERIAL: i32 = 64;
pub const GP_ARRAY_USE_OFFSET: i32 = 128;
pub const GP_ARRAY_USE_RELATIVE: i32 = 256;
pub const GP_ARRAY_USE_OB_OFFSET: i32 = 512;
pub const GP_ARRAY_UNIFORM_RANDOM_SCALE: i32 = 1024;

// `eTextureGpencil_Fit`.
pub const GP_TEX_FIT_STROKE: i16 = 0;
pub const GP_TEX_CONSTANT_LENGTH: i16 = 1;

// `eNoiseGpencil_Flag`.
pub const GP_NOISE_USE_RANDOM: i32 = 1;
pub const GP_NOISE_MOD_LOCATION: i32 = 2;
pub const GP_NOISE_MOD_STRENGTH: i32 = 4;
pub const GP_NOISE_MOD_THICKNESS: i32 = 8;
pub const GP_NOISE_FULL_STROKE: i32 = 16;
pub const GP_NOISE_CUSTOM_CURVE: i32 = 32;
pub const GP_NOISE_INVERT_LAYER: i32 = 64;
pub const GP_NOISE_INVERT_PASS: i32 = 128;
pub const GP_NOISE_INVERT_VGROUP: i32 = 256;
pub const GP_NOISE_MOD_UV: i32 = 512;
pub const GP_NOISE_INVERT_LAYERPASS: i32 = 1024;
pub const GP_NOISE_INVERT_MATERIAL: i32 = 2048;

// `eNoiseRandomGpencil_Mode`.
pub const GP_NOISE_RANDOM_STEP: i16 = 0;
pub const GP_NOISE_RANDOM_KEYFRAME: i16 = 1;

// `eLengthGpencil_Flag`.
pub const GP_LENGTH_INVERT_LAYER: i32 = 1;
pub const GP_LENGTH_INVERT_PASS: i32 = 2;
pub const GP_LENGTH_INVERT_LAYERPASS: i32 = 4;
pub const GP_LENGTH_INVERT_MATERIAL: i32 = 8;
pub const GP_LENGTH_USE_CURVATURE: i32 = 16;
pub const GP_LENGTH_INVERT_CURVATURE: i32 = 32;
pub const GP_LENGTH_USE_RANDOM: i32 = 64;

// `eLengthGpencil_Type`.
pub const GP_LENGTH_RELATIVE: i32 = 0;
pub const GP_LENGTH_ABSOLUTE: i32 = 1;

// `eShrinkwrap_Type`.
pub const MOD_SHRINKWRAP_NEAREST_SURFACE: i16 = 0;
pub const MOD_SHRINKWRAP_PROJECT: i16 = 1;
pub const MOD_SHRINKWRAP_NEAREST_VERTEX: i16 = 2;
pub const MOD_SHRINKWRAP_TARGET_PROJECT: i16 = 3;

// `eShrinkwrap_Mode`.
pub const MOD_SHRINKWRAP_ON_SURFACE: i8 = 0;
pub const MOD_SHRINKWRAP_INSIDE: i8 = 1;
pub const MOD_SHRINKWRAP_OUTSIDE: i8 = 2;
pub const MOD_SHRINKWRAP_OUTSIDE_SURFACE: i8 = 3;
pub const MOD_SHRINKWRAP_ABOVE_SURFACE: i8 = 4;

// `eShrinkwrap_Opts`.
pub const MOD_SHRINKWRAP_PROJECT_ALLOW_POS_DIR: u8 = 1;
pub const MOD_SHRINKWRAP_PROJECT_ALLOW_NEG_DIR: u8 = 2;
pub const MOD_SHRINKWRAP_CULL_TARGET_FRONTFACE: u8 = 8;
pub const MOD_SHRINKWRAP_CULL_TARGET_BACKFACE: u8 = 16;
pub const MOD_SHRINKWRAP_INVERT_VGROUP: u8 = 64;
pub const MOD_SHRINKWRAP_INVERT_CULL_TARGET: u8 = 128;

// `eShrinkwrap_ProjAxis`.
pub const MOD_SHRINKWRAP_PROJECT_OVER_NORMAL: i8 = 0;
pub const MOD_SHRINKWRAP_PROJECT_OVER_X_AXIS: i8 = 1;
pub const MOD_SHRINKWRAP_PROJECT_OVER_Y_AXIS: i8 = 2;
pub const MOD_SHRINKWRAP_PROJECT_OVER_Z_AXIS: i8 = 4;

// `eDTType`.
pub const DT_TYPE_MDEFORMVERT: i32 = 1;
pub const DT_TYPE_SKIN: i32 = 4;
pub const DT_TYPE_BWEIGHT_VERT: i32 = 8;
pub const DT_TYPE_SHARP_EDGE: i32 = 256;
pub const DT_TYPE_SEAM: i32 = 512;
pub const DT_TYPE_CREASE: i32 = 1024;
pub const DT_TYPE_BWEIGHT_EDGE: i32 = 2048;
pub const DT_TYPE_FREESTYLE_EDGE: i32 = 4096;
pub const DT_TYPE_MPROPCOL_VERT: i32 = 65536;
pub const DT_TYPE_LNOR: i32 = 131072;
pub const DT_TYPE_UV: i32 = 16777216;
pub const DT_TYPE_SHARP_FACE: i32 = 33554432;
pub const DT_TYPE_FREESTYLE_FACE: i32 = 67108864;
pub const DT_TYPE_MLOOPCOL_VERT: i32 = 134217728;
pub const DT_TYPE_MPROPCOL_LOOP: i32 = 268435456;
pub const DT_TYPE_MLOOPCOL_LOOP: i32 = 536870912;
pub const DT_TYPE_VCOL_ALL: i32 = 939589632;
pub const DT_TYPE_VERT_ALL: i32 = 134283277;
pub const DT_TYPE_EDGE_ALL: i32 = 7936;
pub const DT_TYPE_LOOP_ALL: i32 = 822214656;
pub const DT_TYPE_POLY_ALL: i32 = 117440512;

// `eDTMultilayerIndex`.
pub const DT_MULTILAYER_INDEX_INVALID: i32 = -1;
pub const DT_MULTILAYER_INDEX_MDEFORMVERT: i32 = 0;
pub const DT_MULTILAYER_INDEX_VCOL_LOOP: i32 = 2;
pub const DT_MULTILAYER_INDEX_UV: i32 = 3;
pub const DT_MULTILAYER_INDEX_VCOL_VERT: i32 = 4;
pub const DT_MULTILAYER_INDEX_MAX: i32 = 5;

// `eDTLayersSrc`.
pub const DT_LAYERS_ACTIVE_SRC: i32 = -1;
pub const DT_LAYERS_ALL_SRC: i32 = -2;
pub const DT_LAYERS_VGROUP_SRC: i32 = 256;
pub const DT_LAYERS_VGROUP_SRC_BONE_SELECT: i32 = -257;
pub const DT_LAYERS_VGROUP_SRC_BONE_DEFORM: i32 = -258;

// `eDTLayersDst`.
pub const DT_LAYERS_ACTIVE_DST: i32 = -1;
pub const DT_LAYERS_NAME_DST: i32 = -2;
pub const DT_LAYERS_INDEX_DST: i32 = -3;
pub const DT_LAYERS_CREATE_DST: i32 = -4;

// `eMRemapMode`.
pub const MREMAP_USE_VERT: i32 = 16;
pub const MREMAP_USE_EDGE: i32 = 32;
pub const MREMAP_USE_LOOP: i32 = 64;
pub const MREMAP_USE_POLY: i32 = 128;
pub const MREMAP_USE_NEAREST: i32 = 256;
pub const MREMAP_USE_NORPROJ: i32 = 512;
pub const MREMAP_USE_INTERP: i32 = 1024;
pub const MREMAP_USE_NORMAL: i32 = 2048;
pub const MREMAP_MODE_VERT: i32 = 16777216;
pub const MREMAP_MODE_VERT_NEAREST: i32 = 16777488;
pub const MREMAP_MODE_VERT_EDGE_NEAREST: i32 = 16777504;
pub const MREMAP_MODE_VERT_EDGEINTERP_NEAREST: i32 = 16778528;
pub const MREMAP_MODE_VERT_FACE_NEAREST: i32 = 16777600;
pub const MREMAP_MODE_VERT_POLYINTERP_NEAREST: i32 = 16778624;
pub const MREMAP_MODE_VERT_POLYINTERP_VNORPROJ: i32 = 16778880;
pub const MREMAP_MODE_EDGE: i32 = 33554432;
pub const MREMAP_MODE_EDGE_VERT_NEAREST: i32 = 33554704;
pub const MREMAP_MODE_EDGE_NEAREST: i32 = 33554720;
pub const MREMAP_MODE_EDGE_POLY_NEAREST: i32 = 33554816;
pub const MREMAP_MODE_EDGE_EDGEINTERP_VNORPROJ: i32 = 33555984;
pub const MREMAP_MODE_LOOP: i32 = 67108864;
pub const MREMAP_MODE_LOOP_NEAREST_LOOPNOR: i32 = 67111248;
pub const MREMAP_MODE_LOOP_NEAREST_POLYNOR: i32 = 67111312;
pub const MREMAP_MODE_LOOP_POLY_NEAREST: i32 = 67109248;
pub const MREMAP_MODE_LOOP_POLYINTERP_NEAREST: i32 = 67110272;
pub const MREMAP_MODE_LOOP_POLYINTERP_LNORPROJ: i32 = 67110528;
pub const MREMAP_MODE_POLY: i32 = 134217728;
pub const MREMAP_MODE_POLY_NEAREST: i32 = 134218112;
pub const MREMAP_MODE_POLY_NOR: i32 = 134219904;
pub const MREMAP_MODE_POLY_POLYINTERP_PNORPROJ: i32 = 134219392;
pub const MREMAP_MODE_TOPOLOGY: i32 = 251658240;

// `eCDTMixMode`.
pub const CDT_MIX_NOMIX: i32 = -1;
pub const CDT_MIX_TRANSFER: i32 = 0;
pub const CDT_MIX_REPLACE_ABOVE_THRESHOLD: i32 = 1;
pub const CDT_MIX_REPLACE_BELOW_THRESHOLD: i32 = 2;
pub const CDT_MIX_MIX: i32 = 16;
pub const CDT_MIX_ADD: i32 = 17;
pub const CDT_MIX_SUB: i32 = 18;
pub const CDT_MIX_MUL: i32 = 19;

// `ModifierType`.
pub const eModifierType_None: i32 = 0;
pub const eModifierType_Subsurf: i32 = 1;
pub const eModifierType_Lattice: i32 = 2;
pub const eModifierType_Curve: i32 = 3;
pub const eModifierType_Build: i32 = 4;
pub const eModifierType_Mirror: i32 = 5;
pub const eModifierType_Decimate: i32 = 6;
pub const eModifierType_Wave: i32 = 7;
pub const eModifierType_Armature: i32 = 8;
pub const eModifierType_Hook: i32 = 9;
pub const eModifierType_Softbody: i32 = 10;
pub const eModifierType_Boolean: i32 = 11;
pub const eModifierType_Array: i32 = 12;
pub const eModifierType_EdgeSplit: i32 = 13;
pub const eModifierType_Displace: i32 = 14;
pub const eModifierType_UVProject: i32 = 15;
pub const eModifierType_Smooth: i32 = 16;
pub const eModifierType_Cast: i32 = 17;
pub const eModifierType_MeshDeform: i32 = 18;
pub const eModifierType_ParticleSystem: i32 = 19;
pub const eModifierType_ParticleInstance: i32 = 20;
pub const eModifierType_Explode: i32 = 21;
pub const eModifierType_Cloth: i32 = 22;
pub const eModifierType_Collision: i32 = 23;
pub const eModifierType_Bevel: i32 = 24;
pub const eModifierType_Shrinkwrap: i32 = 25;
pub const eModifierType_Fluidsim: i32 = 26;
pub const eModifierType_Mask: i32 = 27;
pub const eModifierType_SimpleDeform: i32 = 28;
pub const eModifierType_Multires: i32 = 29;
pub const eModifierType_Surface: i32 = 30;
pub const eModifierType_ShapeKey: i32 = 32;
pub const eModifierType_Solidify: i32 = 33;
pub const eModifierType_Screw: i32 = 34;
pub const eModifierType_Warp: i32 = 35;
pub const eModifierType_WeightVGEdit: i32 = 36;
pub const eModifierType_WeightVGMix: i32 = 37;
pub const eModifierType_WeightVGProximity: i32 = 38;
pub const eModifierType_Ocean: i32 = 39;
pub const eModifierType_DynamicPaint: i32 = 40;
pub const eModifierType_Remesh: i32 = 41;
pub const eModifierType_Skin: i32 = 42;
pub const eModifierType_LaplacianSmooth: i32 = 43;
pub const eModifierType_Triangulate: i32 = 44;
pub const eModifierType_UVWarp: i32 = 45;
pub const eModifierType_MeshCache: i32 = 46;
pub const eModifierType_LaplacianDeform: i32 = 47;
pub const eModifierType_Wireframe: i32 = 48;
pub const eModifierType_DataTransfer: i32 = 49;
pub const eModifierType_NormalEdit: i32 = 50;
pub const eModifierType_CorrectiveSmooth: i32 = 51;
pub const eModifierType_MeshSequenceCache: i32 = 52;
pub const eModifierType_SurfaceDeform: i32 = 53;
pub const eModifierType_WeightedNormal: i32 = 54;
pub const eModifierType_Weld: i32 = 55;
pub const eModifierType_Fluid: i32 = 56;
pub const eModifierType_Nodes: i32 = 57;
pub const eModifierType_MeshToVolume: i32 = 58;
pub const eModifierType_VolumeDisplace: i32 = 59;
pub const eModifierType_VolumeToMesh: i32 = 60;
pub const eModifierType_GreasePencilOpacity: i32 = 61;
pub const eModifierType_GreasePencilSubdiv: i32 = 62;
pub const eModifierType_GreasePencilColor: i32 = 63;
pub const eModifierType_GreasePencilTint: i32 = 64;
pub const eModifierType_GreasePencilSmooth: i32 = 65;
pub const eModifierType_GreasePencilOffset: i32 = 66;
pub const eModifierType_GreasePencilNoise: i32 = 67;
pub const eModifierType_GreasePencilMirror: i32 = 68;
pub const eModifierType_GreasePencilThickness: i32 = 69;
pub const eModifierType_GreasePencilLattice: i32 = 70;
pub const eModifierType_GreasePencilDash: i32 = 71;
pub const eModifierType_GreasePencilMultiply: i32 = 72;
pub const eModifierType_GreasePencilLength: i32 = 73;
pub const eModifierType_GreasePencilWeightAngle: i32 = 74;
pub const eModifierType_GreasePencilArray: i32 = 75;
pub const eModifierType_GreasePencilWeightProximity: i32 = 76;
pub const eModifierType_GreasePencilHook: i32 = 77;
pub const eModifierType_GreasePencilLineart: i32 = 78;
pub const eModifierType_GreasePencilArmature: i32 = 79;
pub const eModifierType_GreasePencilTime: i32 = 80;
pub const eModifierType_GreasePencilEnvelope: i32 = 81;
pub const eModifierType_GreasePencilOutline: i32 = 82;
pub const eModifierType_GreasePencilShrinkwrap: i32 = 83;
pub const eModifierType_GreasePencilBuild: i32 = 84;
pub const eModifierType_GreasePencilSimplify: i32 = 85;
pub const eModifierType_GreasePencilTexture: i32 = 86;
pub const NUM_MODIFIER_TYPES: i32 = 87;

// `ModifierMode`.
pub const eModifierMode_Realtime: u32 = 1;
pub const eModifierMode_Render: u32 = 2;
pub const eModifierMode_Editmode: u32 = 4;
pub const eModifierMode_OnCage: u32 = 8;
pub const eModifierMode_Virtual: u32 = 32;
pub const eModifierMode_ApplyOnSpline: u32 = 64;
pub const eModifierMode_DisableTemporary: u32 = 2147483648;

// `ModifierFlag`.
pub const eModifierFlag_OverrideLibrary_Local: i16 = 1;
pub const eModifierFlag_SharedCaches: i16 = 2;
pub const eModifierFlag_Active: i16 = 4;
pub const eModifierFlag_UserModified: i16 = 8;
pub const eModifierFlag_PinLast: i16 = 16;

// `SubsurfModifierFlag`.
pub const eSubsurfModifierFlag_Incremental: i16 = 1;
pub const eSubsurfModifierFlag_DebugIncr: i16 = 2;
pub const eSubsurfModifierFlag_ControlEdges: i16 = 4;
pub const eSubsurfModifierFlag_SubsurfUv_DEPRECATED: i16 = 8;
pub const eSubsurfModifierFlag_UseCrease: i16 = 16;
pub const eSubsurfModifierFlag_UseCustomNormals: i16 = 32;
pub const eSubsurfModifierFlag_UseRecursiveSubdivision: i16 = 64;
pub const eSubsurfModifierFlag_UseAdaptiveSubdivision: i16 = 128;

// `eSubsurfAdaptiveSpace`.
pub const SUBSURF_ADAPTIVE_SPACE_PIXEL: i16 = 0;
pub const SUBSURF_ADAPTIVE_SPACE_OBJECT: i16 = 1;

// `eSubsurfModifierType`.
pub const SUBSURF_TYPE_CATMULL_CLARK: i16 = 0;
pub const SUBSURF_TYPE_SIMPLE: i16 = 1;

// `eSubsurfUVSmooth`.
pub const SUBSURF_UV_SMOOTH_NONE: i16 = 0;
pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS: i16 = 1;
pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_AND_JUNCTIONS: i16 = 2;
pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_JUNCTIONS_AND_CONCAVE: i16 = 3;
pub const SUBSURF_UV_SMOOTH_PRESERVE_BOUNDARIES: i16 = 4;
pub const SUBSURF_UV_SMOOTH_ALL: i16 = 5;

// `eSubsurfBoundarySmooth`.
pub const SUBSURF_BOUNDARY_SMOOTH_ALL: i16 = 0;
pub const SUBSURF_BOUNDARY_SMOOTH_PRESERVE_CORNERS: i16 = 1;

// `LatticeModifierFlag`.
pub const MOD_LATTICE_INVERT_VGROUP: i16 = 1;

// `CurveModifierFlag`.
pub const MOD_CURVE_INVERT_VGROUP: i16 = 1;

// `CurveModifierDefaultAxis`.
pub const MOD_CURVE_POSX: i16 = 1;
pub const MOD_CURVE_POSY: i16 = 2;
pub const MOD_CURVE_POSZ: i16 = 3;
pub const MOD_CURVE_NEGX: i16 = 4;
pub const MOD_CURVE_NEGY: i16 = 5;
pub const MOD_CURVE_NEGZ: i16 = 6;

// `BuildModifierFlag`.
pub const MOD_BUILD_FLAG_RANDOMIZE: i16 = 1;
pub const MOD_BUILD_FLAG_REVERSE: i16 = 2;

// `MaskModifierMode`.
pub const MOD_MASK_MODE_VGROUP: i16 = 0;
pub const MOD_MASK_MODE_ARM: i16 = 1;

// `MaskModifierFlag`.
pub const MOD_MASK_INV: i16 = 1;
pub const MOD_MASK_SMOOTH: i16 = 2;

// `ArrayModifierFitType`.
pub const MOD_ARR_FIXEDCOUNT: i32 = 0;
pub const MOD_ARR_FITLENGTH: i32 = 1;
pub const MOD_ARR_FITCURVE: i32 = 2;

// `ArrayModifierOffsetType`.
pub const MOD_ARR_OFF_CONST: i32 = 1;
pub const MOD_ARR_OFF_RELATIVE: i32 = 2;
pub const MOD_ARR_OFF_OBJ: i32 = 4;

// `ArrayModifierFlag`.
pub const MOD_ARR_MERGE: i32 = 1;
pub const MOD_ARR_MERGEFINAL: i32 = 2;

// `MirrorModifierFlag`.
pub const MOD_MIR_CLIPPING: i16 = 1;
pub const MOD_MIR_MIRROR_U: i16 = 2;
pub const MOD_MIR_MIRROR_V: i16 = 4;
pub const MOD_MIR_AXIS_X: i16 = 8;
pub const MOD_MIR_AXIS_Y: i16 = 16;
pub const MOD_MIR_AXIS_Z: i16 = 32;
pub const MOD_MIR_VGROUP: i16 = 64;
pub const MOD_MIR_NO_MERGE: i16 = 128;
pub const MOD_MIR_BISECT_AXIS_X: i16 = 256;
pub const MOD_MIR_BISECT_AXIS_Y: i16 = 512;
pub const MOD_MIR_BISECT_AXIS_Z: i16 = 1024;
pub const MOD_MIR_BISECT_FLIP_AXIS_X: i16 = 2048;
pub const MOD_MIR_BISECT_FLIP_AXIS_Y: i16 = 4096;
pub const MOD_MIR_BISECT_FLIP_AXIS_Z: i16 = 8192;
pub const MOD_MIR_MIRROR_UDIM: i16 = 16384;

// `EdgeSplitModifierFlag`.
pub const MOD_EDGESPLIT_FROMANGLE: i32 = 2;
pub const MOD_EDGESPLIT_FROMFLAG: i32 = 4;

// `BevelModifierFlag`.
pub const MOD_BEVEL_INVERT_VGROUP: i16 = 4;
pub const MOD_BEVEL_ANGLE: i16 = 8;
pub const MOD_BEVEL_WEIGHT: i16 = 16;
pub const MOD_BEVEL_VGROUP: i16 = 32;
pub const MOD_BEVEL_OVERLAP_OK: i16 = 8192;
pub const MOD_BEVEL_EVEN_WIDTHS: i16 = 16384;
pub const MOD_BEVEL_HARDEN_NORMALS: i16 = -32768;

// `BevelModifierValFlag`.
pub const MOD_BEVEL_AMT_OFFSET: i16 = 0;
pub const MOD_BEVEL_AMT_WIDTH: i16 = 1;
pub const MOD_BEVEL_AMT_DEPTH: i16 = 2;
pub const MOD_BEVEL_AMT_PERCENT: i16 = 3;
pub const MOD_BEVEL_AMT_ABSOLUTE: i16 = 4;

// `BevelModifierProfileType`.
pub const MOD_BEVEL_PROFILE_SUPERELLIPSE: i16 = 0;
pub const MOD_BEVEL_PROFILE_CUSTOM: i16 = 1;

// `BevelModifierEdgeFlag`.
pub const MOD_BEVEL_MARK_SEAM: i16 = 1;
pub const MOD_BEVEL_MARK_SHARP: i16 = 2;

// `BevelModifierFaceStrengthMode`.
pub const MOD_BEVEL_FACE_STRENGTH_NONE: i16 = 0;
pub const MOD_BEVEL_FACE_STRENGTH_NEW: i16 = 1;
pub const MOD_BEVEL_FACE_STRENGTH_AFFECTED: i16 = 2;
pub const MOD_BEVEL_FACE_STRENGTH_ALL: i16 = 3;

// `BevelModifierMiter`.
pub const MOD_BEVEL_MITER_SHARP: i16 = 0;
pub const MOD_BEVEL_MITER_PATCH: i16 = 1;
pub const MOD_BEVEL_MITER_ARC: i16 = 2;

// `BevelModifierVMeshMethod`.
pub const MOD_BEVEL_VMESH_ADJ: i16 = 0;
pub const MOD_BEVEL_VMESH_CUTOFF: i16 = 1;

// `BevelModifierAffectType`.
pub const MOD_BEVEL_AFFECT_VERTICES: i8 = 0;
pub const MOD_BEVEL_AFFECT_EDGES: i8 = 1;

// `FluidModifierType`.
pub const MOD_FLUID_TYPE_DOMAIN: i32 = 1;
pub const MOD_FLUID_TYPE_FLOW: i32 = 2;
pub const MOD_FLUID_TYPE_EFFEC: i32 = 4;

// `DisplaceModifierFlag`.
pub const MOD_DISP_INVERT_VGROUP: i16 = 1;

// `DisplaceModifierDirection`.
pub const MOD_DISP_DIR_X: i32 = 0;
pub const MOD_DISP_DIR_Y: i32 = 1;
pub const MOD_DISP_DIR_Z: i32 = 2;
pub const MOD_DISP_DIR_NOR: i32 = 3;
pub const MOD_DISP_DIR_RGB_XYZ: i32 = 4;
pub const MOD_DISP_DIR_CLNOR: i32 = 5;

// `DisplaceModifierTexMapping`.
pub const MOD_DISP_MAP_LOCAL: i32 = 0;
pub const MOD_DISP_MAP_GLOBAL: i32 = 1;
pub const MOD_DISP_MAP_OBJECT: i32 = 2;
pub const MOD_DISP_MAP_UV: i32 = 3;

// `DisplaceModifierSpace`.
pub const MOD_DISP_SPACE_LOCAL: i32 = 0;
pub const MOD_DISP_SPACE_GLOBAL: i32 = 1;

// `DecimateModifierFlag`.
pub const MOD_DECIM_FLAG_INVERT_VGROUP: i16 = 1;
pub const MOD_DECIM_FLAG_TRIANGULATE: i16 = 2;
pub const MOD_DECIM_FLAG_ALL_BOUNDARY_VERTS: i16 = 4;
pub const MOD_DECIM_FLAG_SYMMETRY: i16 = 8;

// `DecimateModifierMode`.
pub const MOD_DECIM_MODE_COLLAPSE: i16 = 0;
pub const MOD_DECIM_MODE_UNSUBDIV: i16 = 1;
pub const MOD_DECIM_MODE_DISSOLVE: i16 = 2;

// `SmoothModifierFlag`.
pub const MOD_SMOOTH_INVERT_VGROUP: i16 = 1;
pub const MOD_SMOOTH_X: i16 = 2;
pub const MOD_SMOOTH_Y: i16 = 4;
pub const MOD_SMOOTH_Z: i16 = 8;

// `CastModifierFlag`.
pub const MOD_CAST_INVERT_VGROUP: i16 = 1;
pub const MOD_CAST_X: i16 = 2;
pub const MOD_CAST_Y: i16 = 4;
pub const MOD_CAST_Z: i16 = 8;
pub const MOD_CAST_USE_OB_TRANSFORM: i16 = 16;
pub const MOD_CAST_SIZE_FROM_RADIUS: i16 = 32;

// `CastModifierType`.
pub const MOD_CAST_TYPE_SPHERE: i16 = 0;
pub const MOD_CAST_TYPE_CYLINDER: i16 = 1;
pub const MOD_CAST_TYPE_CUBOID: i16 = 2;

// `WaveModifierFlag`.
pub const MOD_WAVE_INVERT_VGROUP: i16 = 1;
pub const MOD_WAVE_X: i16 = 2;
pub const MOD_WAVE_Y: i16 = 4;
pub const MOD_WAVE_CYCL: i16 = 8;
pub const MOD_WAVE_NORM: i16 = 16;
pub const MOD_WAVE_NORM_X: i16 = 32;
pub const MOD_WAVE_NORM_Y: i16 = 64;
pub const MOD_WAVE_NORM_Z: i16 = 128;

// `HookModifierFlag`.
pub const MOD_HOOK_UNIFORM_SPACE: i8 = 1;
pub const MOD_HOOK_INVERT_VGROUP: i8 = 2;

// `HookModifierFalloff`.
pub const eHook_Falloff_None: i8 = 0;
pub const eHook_Falloff_Curve: i8 = 1;
pub const eHook_Falloff_Sharp: i8 = 2;
pub const eHook_Falloff_Smooth: i8 = 3;
pub const eHook_Falloff_Root: i8 = 4;
pub const eHook_Falloff_Linear: i8 = 5;
pub const eHook_Falloff_Const: i8 = 6;
pub const eHook_Falloff_Sphere: i8 = 7;
pub const eHook_Falloff_InvSquare: i8 = 8;

// `BooleanModifierMaterialMode`.
pub const eBooleanModifierMaterialMode_Index: i8 = 0;
pub const eBooleanModifierMaterialMode_Transfer: i8 = 1;

// `BooleanModifierOp`.
pub const eBooleanModifierOp_Intersect: i8 = 0;
pub const eBooleanModifierOp_Union: i8 = 1;
pub const eBooleanModifierOp_Difference: i8 = 2;

// `BooleanModifierSolver`.
pub const eBooleanModifierSolver_Float: i8 = 0;
pub const eBooleanModifierSolver_Mesh_Arr: i8 = 1;
pub const eBooleanModifierSolver_Manifold: i8 = 2;

// `BooleanModifierFlag`.
pub const eBooleanModifierFlag_Self: i8 = 1;
pub const eBooleanModifierFlag_Object: i8 = 2;
pub const eBooleanModifierFlag_Collection: i8 = 4;
pub const eBooleanModifierFlag_HoleTolerant: i8 = 8;

// `BooleanModifierBMeshFlag`.
pub const eBooleanModifierBMeshFlag_BMesh_Separate: i8 = 1;
pub const eBooleanModifierBMeshFlag_BMesh_NoDissolve: i8 = 2;
pub const eBooleanModifierBMeshFlag_BMesh_NoConnectRegions: i8 = 4;

// `MeshDeformModifierFlag`.
pub const MOD_MDEF_INVERT_VGROUP: i16 = 1;
pub const MOD_MDEF_DYNAMIC_BIND: i16 = 2;

// `ParticleSystemModifierFlag`.
pub const eParticleSystemFlag_Pars: i16 = 1;
pub const eParticleSystemFlag_psys_updated: i16 = 2;
pub const eParticleSystemFlag_file_loaded: i16 = 4;

// `ParticleInstanceModifierFlag`.
pub const eParticleInstanceFlag_Parents: i16 = 1;
pub const eParticleInstanceFlag_Children: i16 = 2;
pub const eParticleInstanceFlag_Path: i16 = 4;
pub const eParticleInstanceFlag_Unborn: i16 = 8;
pub const eParticleInstanceFlag_Alive: i16 = 16;
pub const eParticleInstanceFlag_Dead: i16 = 32;
pub const eParticleInstanceFlag_KeepShape: i16 = 64;
pub const eParticleInstanceFlag_UseSize: i16 = 128;

// `ParticleInstanceModifierSpace`.
pub const eParticleInstanceSpace_World: i16 = 0;
pub const eParticleInstanceSpace_Local: i16 = 1;

// `ExplodeModifierFlag`.
pub const eExplodeFlag_CalcFaces: i16 = 1;
pub const eExplodeFlag_PaSize: i16 = 2;
pub const eExplodeFlag_EdgeCut: i16 = 4;
pub const eExplodeFlag_Unborn: i16 = 8;
pub const eExplodeFlag_Alive: i16 = 16;
pub const eExplodeFlag_Dead: i16 = 32;
pub const eExplodeFlag_INVERT_VGROUP: i16 = 64;

// `MultiresModifierFlag`.
pub const eMultiresModifierFlag_ControlEdges: i8 = 1;
pub const eMultiresModifierFlag_PlainUv_DEPRECATED: i8 = 2;
pub const eMultiresModifierFlag_UseCrease: i8 = 4;
pub const eMultiresModifierFlag_UseCustomNormals: i8 = 8;
pub const eMultiresModifierFlag_UseSculptBaseMesh: i8 = 16;

// `SimpleDeformModifierFlag`.
pub const MOD_SIMPLEDEFORM_FLAG_INVERT_VGROUP: i8 = 1;

// `SimpleDeformModifierMode`.
pub const MOD_SIMPLEDEFORM_MODE_TWIST: i8 = 1;
pub const MOD_SIMPLEDEFORM_MODE_BEND: i8 = 2;
pub const MOD_SIMPLEDEFORM_MODE_TAPER: i8 = 3;
pub const MOD_SIMPLEDEFORM_MODE_STRETCH: i8 = 4;

// `SimpleDeformModifierLockAxis`.
pub const MOD_SIMPLEDEFORM_LOCK_AXIS_X: i8 = 1;
pub const MOD_SIMPLEDEFORM_LOCK_AXIS_Y: i8 = 2;
pub const MOD_SIMPLEDEFORM_LOCK_AXIS_Z: i8 = 4;

// `SolidifyModifierFlag`.
pub const MOD_SOLIDIFY_RIM: i32 = 1;
pub const MOD_SOLIDIFY_EVEN: i32 = 2;
pub const MOD_SOLIDIFY_NORMAL_CALC: i32 = 4;
pub const MOD_SOLIDIFY_VGROUP_INV: i32 = 8;
pub const MOD_SOLIDIFY_FLIP: i32 = 32;
pub const MOD_SOLIDIFY_NOSHELL: i32 = 64;
pub const MOD_SOLIDIFY_OFFSET_ANGLE_CLAMP: i32 = 128;
pub const MOD_SOLIDIFY_NONMANIFOLD_FLAT_FACES: i32 = 256;

// `SolidifyModifierMode`.
pub const MOD_SOLIDIFY_MODE_EXTRUDE: i8 = 0;
pub const MOD_SOLIDIFY_MODE_NONMANIFOLD: i8 = 1;

// `SolifyModifierNonManifoldOffsetMode`.
pub const MOD_SOLIDIFY_NONMANIFOLD_OFFSET_MODE_FIXED: i8 = 0;
pub const MOD_SOLIDIFY_NONMANIFOLD_OFFSET_MODE_EVEN: i8 = 1;
pub const MOD_SOLIDIFY_NONMANIFOLD_OFFSET_MODE_CONSTRAINTS: i8 = 2;

// `SolidifyModifierNonManifoldBoundaryMode`.
pub const MOD_SOLIDIFY_NONMANIFOLD_BOUNDARY_MODE_NONE: i8 = 0;
pub const MOD_SOLIDIFY_NONMANIFOLD_BOUNDARY_MODE_ROUND: i8 = 1;
pub const MOD_SOLIDIFY_NONMANIFOLD_BOUNDARY_MODE_FLAT: i8 = 2;

// `ScrewModifierFlag`.
pub const MOD_SCREW_NORMAL_FLIP: i16 = 1;
pub const MOD_SCREW_NORMAL_CALC: i16 = 2;
pub const MOD_SCREW_OBJECT_OFFSET: i16 = 4;
pub const MOD_SCREW_SMOOTH_SHADING: i16 = 32;
pub const MOD_SCREW_UV_STRETCH_U: i16 = 64;
pub const MOD_SCREW_UV_STRETCH_V: i16 = 128;
pub const MOD_SCREW_MERGE: i16 = 256;

// `OceanModifierGeometryMode`.
pub const MOD_OCEAN_GEOM_GENERATE: i8 = 0;
pub const MOD_OCEAN_GEOM_DISPLACE: i8 = 1;
pub const MOD_OCEAN_GEOM_SIM_ONLY: i8 = 2;

// `OceanModifierSpectrum`.
pub const MOD_OCEAN_SPECTRUM_PHILLIPS: i32 = 0;
pub const MOD_OCEAN_SPECTRUM_PIERSON_MOSKOWITZ: i32 = 1;
pub const MOD_OCEAN_SPECTRUM_JONSWAP: i32 = 2;
pub const MOD_OCEAN_SPECTRUM_TEXEL_MARSEN_ARSLOE: i32 = 3;

// `OceanModifierFlag`.
pub const MOD_OCEAN_GENERATE_FOAM: i8 = 1;
pub const MOD_OCEAN_GENERATE_NORMALS: i8 = 2;
pub const MOD_OCEAN_GENERATE_SPRAY: i8 = 4;
pub const MOD_OCEAN_INVERT_SPRAY: i8 = 8;

// `WarpModifierFlag`.
pub const MOD_WARP_VOLUME_PRESERVE: i8 = 1;
pub const MOD_WARP_INVERT_VGROUP: i8 = 2;

// `WarpModifierFalloff`.
pub const eWarp_Falloff_None: i8 = 0;
pub const eWarp_Falloff_Curve: i8 = 1;
pub const eWarp_Falloff_Sharp: i8 = 2;
pub const eWarp_Falloff_Smooth: i8 = 3;
pub const eWarp_Falloff_Root: i8 = 4;
pub const eWarp_Falloff_Linear: i8 = 5;
pub const eWarp_Falloff_Const: i8 = 6;
pub const eWarp_Falloff_Sphere: i8 = 7;
pub const eWarp_Falloff_InvSquare: i8 = 8;

// `WeigthVGEditModifierEditFlags`.
pub const MOD_WVG_EDIT_WEIGHTS_NORMALIZE: i16 = 1;
pub const MOD_WVG_INVERT_FALLOFF: i16 = 2;
pub const MOD_WVG_EDIT_INVERT_VGROUP_MASK: i16 = 4;
pub const MOD_WVG_EDIT_ADD2VG: i16 = 8;
pub const MOD_WVG_EDIT_REMFVG: i16 = 16;

// `WeightVGMixModifierMixMode`.
pub const MOD_WVG_MIX_SET: i8 = 1;
pub const MOD_WVG_MIX_ADD: i8 = 2;
pub const MOD_WVG_MIX_SUB: i8 = 3;
pub const MOD_WVG_MIX_MUL: i8 = 4;
pub const MOD_WVG_MIX_DIV: i8 = 5;
pub const MOD_WVG_MIX_DIF: i8 = 6;
pub const MOD_WVG_MIX_AVG: i8 = 7;
pub const MOD_WVG_MIX_MIN: i8 = 8;
pub const MOD_WVG_MIX_MAX: i8 = 9;

// `WeightVGMixModifierMixSet`.
pub const MOD_WVG_SET_ALL: i8 = 1;
pub const MOD_WVG_SET_A: i8 = 2;
pub const MOD_WVG_SET_B: i8 = 3;
pub const MOD_WVG_SET_OR: i8 = 4;
pub const MOD_WVG_SET_AND: i8 = 5;

// `WeightVGMixModifierFlag`.
pub const MOD_WVG_MIX_INVERT_VGROUP_MASK: i8 = 1;
pub const MOD_WVG_MIX_WEIGHTS_NORMALIZE: i8 = 2;
pub const MOD_WVG_MIX_INVERT_VGROUP_A: i8 = 4;
pub const MOD_WVG_MIX_INVERT_VGROUP_B: i8 = 8;

// `GreasePencilWeightProximityFlag`.
pub const MOD_GREASE_PENCIL_WEIGHT_PROXIMITY_INVERT_OUTPUT: i32 = 1;
pub const MOD_GREASE_PENCIL_WEIGHT_PROXIMITY_MULTIPLY_DATA: i32 = 2;

// `WeightVGProximityModifierProximityMode`.
pub const MOD_WVG_PROXIMITY_OBJECT: i32 = 1;
pub const MOD_WVG_PROXIMITY_GEOMETRY: i32 = 2;

// `WeightVGProximityModifierFlag`.
pub const MOD_WVG_PROXIMITY_GEOM_VERTS: i32 = 1;
pub const MOD_WVG_PROXIMITY_GEOM_EDGES: i32 = 2;
pub const MOD_WVG_PROXIMITY_GEOM_FACES: i32 = 4;
pub const MOD_WVG_PROXIMITY_INVERT_VGROUP_MASK: i32 = 8;
pub const MOD_WVG_PROXIMITY_INVERT_FALLOFF: i32 = 16;
pub const MOD_WVG_PROXIMITY_WEIGHTS_NORMALIZE: i32 = 32;

// `WeightVGProximityFalloff`.
pub const MOD_WVG_MAPPING_NONE: i16 = 0;
pub const MOD_WVG_MAPPING_CURVE: i16 = 1;
pub const MOD_WVG_MAPPING_SHARP: i16 = 2;
pub const MOD_WVG_MAPPING_SMOOTH: i16 = 3;
pub const MOD_WVG_MAPPING_ROOT: i16 = 4;
pub const MOD_WVG_MAPPING_SPHERE: i16 = 7;
pub const MOD_WVG_MAPPING_RANDOM: i16 = 8;
pub const MOD_WVG_MAPPING_STEP: i16 = 9;

// `WeightVGProximityModifierMaskTexChannel`.
pub const MOD_WVG_MASK_TEX_USE_INT: i32 = 1;
pub const MOD_WVG_MASK_TEX_USE_RED: i32 = 2;
pub const MOD_WVG_MASK_TEX_USE_GREEN: i32 = 3;
pub const MOD_WVG_MASK_TEX_USE_BLUE: i32 = 4;
pub const MOD_WVG_MASK_TEX_USE_HUE: i32 = 5;
pub const MOD_WVG_MASK_TEX_USE_SAT: i32 = 6;
pub const MOD_WVG_MASK_TEX_USE_VAL: i32 = 7;
pub const MOD_WVG_MASK_TEX_USE_ALPHA: i32 = 8;

// `DynamicPaintModifierType`.
pub const MOD_DYNAMICPAINT_TYPE_CANVAS: i32 = 1;
pub const MOD_DYNAMICPAINT_TYPE_BRUSH: i32 = 2;

// `eRemeshModifierFlags`.
pub const MOD_REMESH_FLOOD_FILL: i8 = 1;
pub const MOD_REMESH_SMOOTH_SHADING: i8 = 2;

// `eRemeshModifierMode`.
pub const MOD_REMESH_CENTROID: i8 = 0;
pub const MOD_REMESH_MASS_POINT: i8 = 1;
pub const MOD_REMESH_SHARP_FEATURES: i8 = 2;
pub const MOD_REMESH_VOXEL: i8 = 3;

// `SkinModifierSymmetryAxis`.
pub const MOD_SKIN_SYMM_X: i8 = 1;
pub const MOD_SKIN_SYMM_Y: i8 = 2;
pub const MOD_SKIN_SYMM_Z: i8 = 4;

// `SkinModifierFlag`.
pub const MOD_SKIN_SMOOTH_SHADING: i8 = 1;

// `TriangulateModifierFlag`.
pub const MOD_TRIANGULATE_KEEP_CUSTOMLOOP_NORMALS: i32 = 2;

// `TriangulateModifierNgonMethod`.
pub const MOD_TRIANGULATE_NGON_BEAUTY: i32 = 0;
pub const MOD_TRIANGULATE_NGON_EARCLIP: i32 = 1;

// `TriangulateModifierQuadMethod`.
pub const MOD_TRIANGULATE_QUAD_BEAUTY: i32 = 0;
pub const MOD_TRIANGULATE_QUAD_FIXED: i32 = 1;
pub const MOD_TRIANGULATE_QUAD_ALTERNATE: i32 = 2;
pub const MOD_TRIANGULATE_QUAD_SHORTEDGE: i32 = 3;
pub const MOD_TRIANGULATE_QUAD_LONGEDGE: i32 = 4;

// `LaplacianSmoothModifierFlag`.
pub const MOD_LAPLACIANSMOOTH_X: i16 = 2;
pub const MOD_LAPLACIANSMOOTH_Y: i16 = 4;
pub const MOD_LAPLACIANSMOOTH_Z: i16 = 8;
pub const MOD_LAPLACIANSMOOTH_PRESERVE_VOLUME: i16 = 16;
pub const MOD_LAPLACIANSMOOTH_NORMALIZED: i16 = 32;
pub const MOD_LAPLACIANSMOOTH_INVERT_VGROUP: i16 = 64;

// `CorrectiveSmoothModifierType`.
pub const MOD_CORRECTIVESMOOTH_SMOOTH_SIMPLE: i8 = 0;
pub const MOD_CORRECTIVESMOOTH_SMOOTH_LENGTH_WEIGHT: i8 = 1;

// `CorrectiveSmoothRestSource`.
pub const MOD_CORRECTIVESMOOTH_RESTSOURCE_ORCO: i8 = 0;
pub const MOD_CORRECTIVESMOOTH_RESTSOURCE_BIND: i8 = 1;

// `CorrectiveSmoothModifierFlag`.
pub const MOD_CORRECTIVESMOOTH_INVERT_VGROUP: i16 = 1;
pub const MOD_CORRECTIVESMOOTH_ONLY_SMOOTH: i16 = 2;
pub const MOD_CORRECTIVESMOOTH_PIN_BOUNDARY: i16 = 4;

// `UVWarpModifierFlag`.
pub const MOD_UVWARP_INVERT_VGROUP: i16 = 1;

// `MeshCacheModifierFlag`.
pub const MOD_MESHCACHE_INVERT_VERTEX_GROUP: i8 = 1;

// `MeshCacheModifierType`.
pub const MOD_MESHCACHE_TYPE_MDD: i8 = 1;
pub const MOD_MESHCACHE_TYPE_PC2: i8 = 2;

// `MeshCacheModifierDeformMode`.
pub const MOD_MESHCACHE_DEFORM_OVERWRITE: i8 = 0;
pub const MOD_MESHCACHE_DEFORM_INTEGRATE: i8 = 1;

// `MeshCacheModifierInterpolation`.
pub const MOD_MESHCACHE_INTERP_NONE: i8 = 0;
pub const MOD_MESHCACHE_INTERP_LINEAR: i8 = 1;

// `MeshCacheModifierTimeMode`.
pub const MOD_MESHCACHE_TIME_FRAME: i8 = 0;
pub const MOD_MESHCACHE_TIME_SECONDS: i8 = 1;
pub const MOD_MESHCACHE_TIME_FACTOR: i8 = 2;

// `MeshCacheModifierPlayMode`.
pub const MOD_MESHCACHE_PLAY_CFEA: i8 = 0;
pub const MOD_MESHCACHE_PLAY_EVAL: i8 = 1;

// `MeshCacheModifierFlipAxis`.
pub const MOD_MESHCACHE_FLIP_AXIS_X: i8 = 1;
pub const MOD_MESHCACHE_FLIP_AXIS_Y: i8 = 2;
pub const MOD_MESHCACHE_FLIP_AXIS_Z: i8 = 4;

// `LaplacianDeformModifierFlag`.
pub const MOD_LAPLACIANDEFORM_BIND: i16 = 1;
pub const MOD_LAPLACIANDEFORM_INVERT_VGROUP: i16 = 2;

// `WireframeModifierFlag`.
pub const MOD_WIREFRAME_INVERT_VGROUP: i16 = 1;
pub const MOD_WIREFRAME_REPLACE: i16 = 2;
pub const MOD_WIREFRAME_BOUNDARY: i16 = 4;
pub const MOD_WIREFRAME_OFS_EVEN: i16 = 8;
pub const MOD_WIREFRAME_OFS_RELATIVE: i16 = 16;
pub const MOD_WIREFRAME_CREASE: i16 = 32;

// `WeldModifierFlag`.
pub const MOD_WELD_INVERT_VGROUP: i8 = 1;
pub const MOD_WELD_LOOSE_EDGES: i8 = 2;

// `WeldModifierMode`.
pub const MOD_WELD_MODE_ALL: i8 = 0;
pub const MOD_WELD_MODE_CONNECTED: i8 = 1;

// `DataTransferModifierFlag`.
pub const MOD_DATATRANSFER_OBSRC_TRANSFORM: u32 = 1;
pub const MOD_DATATRANSFER_MAP_MAXDIST: u32 = 2;
pub const MOD_DATATRANSFER_INVERT_VGROUP: u32 = 4;
pub const MOD_DATATRANSFER_USE_VERT: u32 = 268435456;
pub const MOD_DATATRANSFER_USE_EDGE: u32 = 536870912;
pub const MOD_DATATRANSFER_USE_LOOP: u32 = 1073741824;
pub const MOD_DATATRANSFER_USE_POLY: u32 = 2147483648;

// `NormalEditModifierMode`.
pub const MOD_NORMALEDIT_MODE_RADIAL: i16 = 0;
pub const MOD_NORMALEDIT_MODE_DIRECTIONAL: i16 = 1;

// `NormalEditModifierFlag`.
pub const MOD_NORMALEDIT_INVERT_VGROUP: i16 = 1;
pub const MOD_NORMALEDIT_USE_DIRECTION_PARALLEL: i16 = 2;
pub const MOD_NORMALEDIT_NO_POLYNORS_FIX: i16 = 4;

// `NormalEditModifierMixMode`.
pub const MOD_NORMALEDIT_MIX_COPY: i16 = 0;
pub const MOD_NORMALEDIT_MIX_ADD: i16 = 1;
pub const MOD_NORMALEDIT_MIX_SUB: i16 = 2;
pub const MOD_NORMALEDIT_MIX_MUL: i16 = 3;

// `MeshSeqCacheModifierReadFlag`.
pub const MOD_MESHSEQ_READ_VERT: i8 = 1;
pub const MOD_MESHSEQ_READ_POLY: i8 = 2;
pub const MOD_MESHSEQ_READ_UV: i8 = 4;
pub const MOD_MESHSEQ_READ_COLOR: i8 = 8;
pub const MOD_MESHSEQ_INTERPOLATE_VERTICES: i8 = 16;
pub const MOD_MESHSEQ_READ_ATTRIBUTES: i8 = 32;

// `SurfaceDeformModifierFlag`.
pub const MOD_SDEF_BIND: i32 = 1;
pub const MOD_SDEF_INVERT_VGROUP: i32 = 2;
pub const MOD_SDEF_SPARSE_BIND: i32 = 4;

// `SurfaceDeformModifierBindMode`.
pub const MOD_SDEF_MODE_CORNER_TRIS: i32 = 0;
pub const MOD_SDEF_MODE_NGONS: i32 = 1;
pub const MOD_SDEF_MODE_CENTROID: i32 = 2;

// `WeightedNormalModifierMode`.
pub const MOD_WEIGHTEDNORMAL_MODE_FACE: i8 = 0;
pub const MOD_WEIGHTEDNORMAL_MODE_ANGLE: i8 = 1;
pub const MOD_WEIGHTEDNORMAL_MODE_FACE_ANGLE: i8 = 2;

// `WeightedNormalModifierFlag`.
pub const MOD_WEIGHTEDNORMAL_KEEP_SHARP: i8 = 1;
pub const MOD_WEIGHTEDNORMAL_INVERT_VGROUP: i8 = 2;
pub const MOD_WEIGHTEDNORMAL_FACE_INFLUENCE: i8 = 4;

// `NodesModifierPanelFlag`.
pub const NODES_MODIFIER_PANEL_OPEN: u32 = 1;

// `NodesModifierBakeFlag`.
pub const NODES_MODIFIER_BAKE_CUSTOM_SIMULATION_FRAME_RANGE: u32 = 1;
pub const NODES_MODIFIER_BAKE_CUSTOM_PATH: u32 = 2;

// `NodesModifierBakeTarget`.
pub const NODES_MODIFIER_BAKE_TARGET_INHERIT: i8 = 0;
pub const NODES_MODIFIER_BAKE_TARGET_PACKED: i8 = 1;
pub const NODES_MODIFIER_BAKE_TARGET_DISK: i8 = 2;

// `NodesModifierBakeMode`.
pub const NODES_MODIFIER_BAKE_MODE_ANIMATION: u8 = 0;
pub const NODES_MODIFIER_BAKE_MODE_STILL: u8 = 1;

// `GeometryNodesModifierPanel`.
pub const NODES_MODIFIER_PANEL_OUTPUT_ATTRIBUTES: i32 = 0;
pub const NODES_MODIFIER_PANEL_MANAGE: i32 = 1;
pub const NODES_MODIFIER_PANEL_BAKE: i32 = 2;
pub const NODES_MODIFIER_PANEL_NAMED_ATTRIBUTES: i32 = 3;
pub const NODES_MODIFIER_PANEL_BAKE_DATA_BLOCKS: i32 = 4;
pub const NODES_MODIFIER_PANEL_WARNINGS: i32 = 5;

// `NodesModifierFlag`.
pub const NODES_MODIFIER_HIDE_DATABLOCK_SELECTOR: i8 = 1;
pub const NODES_MODIFIER_HIDE_MANAGE_PANEL: i8 = 2;

// `MeshToVolumeModifierResolutionMode`.
pub const MESH_TO_VOLUME_RESOLUTION_MODE_VOXEL_AMOUNT: i32 = 0;
pub const MESH_TO_VOLUME_RESOLUTION_MODE_VOXEL_SIZE: i32 = 1;

// `VolumeDisplaceModifierTextureMapMode`.
pub const MOD_VOLUME_DISPLACE_MAP_LOCAL: i32 = 0;
pub const MOD_VOLUME_DISPLACE_MAP_GLOBAL: i32 = 1;
pub const MOD_VOLUME_DISPLACE_MAP_OBJECT: i32 = 2;

// `VolumeToMeshResolutionMode`.
pub const VOLUME_TO_MESH_RESOLUTION_MODE_GRID: i32 = 0;
pub const VOLUME_TO_MESH_RESOLUTION_MODE_VOXEL_AMOUNT: i32 = 1;
pub const VOLUME_TO_MESH_RESOLUTION_MODE_VOXEL_SIZE: i32 = 2;

// `VolumeToMeshFlag`.
pub const VOLUME_TO_MESH_USE_SMOOTH_SHADE: u32 = 1;

// `GreasePencilModifierInfluenceFlag`.
pub const GREASE_PENCIL_INFLUENCE_INVERT_LAYER_FILTER: i32 = 1;
pub const GREASE_PENCIL_INFLUENCE_USE_LAYER_PASS_FILTER: i32 = 2;
pub const GREASE_PENCIL_INFLUENCE_INVERT_LAYER_PASS_FILTER: i32 = 4;
pub const GREASE_PENCIL_INFLUENCE_INVERT_MATERIAL_FILTER: i32 = 8;
pub const GREASE_PENCIL_INFLUENCE_USE_MATERIAL_PASS_FILTER: i32 = 16;
pub const GREASE_PENCIL_INFLUENCE_INVERT_MATERIAL_PASS_FILTER: i32 = 32;
pub const GREASE_PENCIL_INFLUENCE_INVERT_VERTEX_GROUP: i32 = 64;
pub const GREASE_PENCIL_INFLUENCE_USE_CUSTOM_CURVE: i32 = 128;
pub const GREASE_PENCIL_INFLUENCE_USE_LAYER_GROUP_FILTER: i32 = 256;

// `GreasePencilModifierColorMode`.
pub const MOD_GREASE_PENCIL_COLOR_STROKE: i8 = 0;
pub const MOD_GREASE_PENCIL_COLOR_FILL: i8 = 1;
pub const MOD_GREASE_PENCIL_COLOR_BOTH: i8 = 2;
pub const MOD_GREASE_PENCIL_COLOR_HARDNESS: i8 = 3;

// `GreasePencilOpacityModifierFlag`.
pub const MOD_GREASE_PENCIL_OPACITY_USE_WEIGHT_AS_FACTOR: i32 = 1;
pub const MOD_GREASE_PENCIL_OPACITY_USE_UNIFORM_OPACITY: i32 = 2;

// `GreasePencilSubdivideType`.
pub const MOD_GREASE_PENCIL_SUBDIV_CATMULL: i32 = 0;
pub const MOD_GREASE_PENCIL_SUBDIV_SIMPLE: i32 = 1;

// `GreasePencilTintModifierMode`.
pub const MOD_GREASE_PENCIL_TINT_UNIFORM: i8 = 0;
pub const MOD_GREASE_PENCIL_TINT_GRADIENT: i8 = 1;

// `GreasePencilTintModifierFlag`.
pub const MOD_GREASE_PENCIL_TINT_USE_WEIGHT_AS_FACTOR: i16 = 1;

// `eGreasePencilSmooth_Flag`.
pub const MOD_GREASE_PENCIL_SMOOTH_MOD_LOCATION: i32 = 1;
pub const MOD_GREASE_PENCIL_SMOOTH_MOD_STRENGTH: i32 = 2;
pub const MOD_GREASE_PENCIL_SMOOTH_MOD_THICKNESS: i32 = 4;
pub const MOD_GREASE_PENCIL_SMOOTH_MOD_UV: i32 = 8;
pub const MOD_GREASE_PENCIL_SMOOTH_KEEP_SHAPE: i32 = 16;
pub const MOD_GREASE_PENCIL_SMOOTH_SMOOTH_ENDS: i32 = 32;

// `GreasePencilOffsetModifierFlag`.
pub const MOD_GREASE_PENCIL_OFFSET_UNIFORM_RANDOM_SCALE: i32 = 1;

// `GreasePencilOffsetModifierMode`.
pub const MOD_GREASE_PENCIL_OFFSET_RANDOM: i32 = 0;
pub const MOD_GREASE_PENCIL_OFFSET_LAYER: i32 = 1;
pub const MOD_GREASE_PENCIL_OFFSET_MATERIAL: i32 = 2;
pub const MOD_GREASE_PENCIL_OFFSET_STROKE: i32 = 3;

// `GreasePencilMirrorModifierFlag`.
pub const MOD_GREASE_PENCIL_MIRROR_AXIS_X: i32 = 1;
pub const MOD_GREASE_PENCIL_MIRROR_AXIS_Y: i32 = 2;
pub const MOD_GREASE_PENCIL_MIRROR_AXIS_Z: i32 = 4;

// `GreasePencilThicknessModifierFlag`.
pub const MOD_GREASE_PENCIL_THICK_NORMALIZE: i32 = 1;
pub const MOD_GREASE_PENCIL_THICK_WEIGHT_FACTOR: i32 = 2;

// `GreasePencilDashModifierFlag`.
pub const MOD_GREASE_PENCIL_DASH_USE_CYCLIC: i32 = 1;

// `GreasePencilMultiplyModifierFlag`.
pub const MOD_GREASE_PENCIL_MULTIPLY_ENABLE_FADING: i32 = 4;

// `GreasePencilWeightAngleModifierFlag`.
pub const MOD_GREASE_PENCIL_WEIGHT_ANGLE_MULTIPLY_DATA: i32 = 32;
pub const MOD_GREASE_PENCIL_WEIGHT_ANGLE_INVERT_OUTPUT: i32 = 64;

// `GreasePencilWeightAngleModifierSpace`.
pub const MOD_GREASE_PENCIL_WEIGHT_ANGLE_SPACE_LOCAL: i16 = 0;
pub const MOD_GREASE_PENCIL_WEIGHT_ANGLE_SPACE_WORLD: i16 = 1;

// `GreasePencilArrayModifierFlag`.
pub const MOD_GREASE_PENCIL_ARRAY_USE_OFFSET: i32 = 128;
pub const MOD_GREASE_PENCIL_ARRAY_USE_RELATIVE: i32 = 256;
pub const MOD_GREASE_PENCIL_ARRAY_USE_OB_OFFSET: i32 = 512;
pub const MOD_GREASE_PENCIL_ARRAY_UNIFORM_RANDOM_SCALE: i32 = 1024;

// `GreasePencilHookFlag`.
pub const MOD_GREASE_PENCIL_HOOK_UNIFORM_SPACE: i32 = 1;

// `GreasePencilHookFalloff`.
pub const MOD_GREASE_PENCIL_HOOK_Falloff_None: i8 = 0;
pub const MOD_GREASE_PENCIL_HOOK_Falloff_Curve: i8 = 1;
pub const MOD_GREASE_PENCIL_HOOK_Falloff_Sharp: i8 = 2;
pub const MOD_GREASE_PENCIL_HOOK_Falloff_Smooth: i8 = 3;
pub const MOD_GREASE_PENCIL_HOOK_Falloff_Root: i8 = 4;
pub const MOD_GREASE_PENCIL_HOOK_Falloff_Linear: i8 = 5;
pub const MOD_GREASE_PENCIL_HOOK_Falloff_Const: i8 = 6;
pub const MOD_GREASE_PENCIL_HOOK_Falloff_Sphere: i8 = 7;
pub const MOD_GREASE_PENCIL_HOOK_Falloff_InvSquare: i8 = 8;

// `eGreasePencilLineartFlags`.
pub const LINEART_GPENCIL_BINARY_WEIGHTS: i32 = 4;
pub const LINEART_GPENCIL_IS_BAKED: i32 = 8;
pub const LINEART_GPENCIL_USE_CACHE: i32 = 16;
pub const LINEART_GPENCIL_OFFSET_TOWARDS_CUSTOM_CAMERA: i32 = 32;
pub const LINEART_GPENCIL_INVERT_COLLECTION: i32 = 64;
pub const LINEART_GPENCIL_INVERT_SILHOUETTE_FILTER: i32 = 128;

// `GreasePencilLineartModifierSource`.
pub const LINEART_SOURCE_COLLECTION: i8 = 0;
pub const LINEART_SOURCE_OBJECT: i8 = 1;
pub const LINEART_SOURCE_SCENE: i8 = 2;

// `GreasePencilLineartModifierShadowFilter`.
pub const LINEART_SHADOW_FILTER_NONE: u8 = 0;
pub const LINEART_SHADOW_FILTER_ILLUMINATED: u8 = 1;
pub const LINEART_SHADOW_FILTER_SHADED: u8 = 2;
pub const LINEART_SHADOW_FILTER_ILLUMINATED_ENCLOSED_SHAPES: u8 = 3;

// `GreasePencilLineartMaskSwitches`.
pub const MOD_LINEART_MATERIAL_MASK_ENABLE: u8 = 1;
pub const MOD_LINEART_MATERIAL_MASK_MATCH: u8 = 2;
pub const MOD_LINEART_INTERSECTION_MATCH: u8 = 4;

// `eGreasePencilLineartMaskSwitches`.
pub const LINEART_GPENCIL_MATERIAL_MASK_ENABLE: i8 = 1;
pub const LINEART_GPENCIL_MATERIAL_MASK_MATCH: i8 = 2;
pub const LINEART_GPENCIL_INTERSECTION_MATCH: i8 = 4;

// `eGreasePencilLineartSilhouetteFilter`.
pub const LINEART_SILHOUETTE_FILTER_NONE: u8 = 0;
pub const LINEART_SILHOUETTE_FILTER_GROUP: u8 = 1;
pub const LINEART_SILHOUETTE_FILTER_INDIVIDUAL: u8 = 2;

// `GreasePencilTimeModifierFlag`.
pub const MOD_GREASE_PENCIL_TIME_KEEP_LOOP: i32 = 1;
pub const MOD_GREASE_PENCIL_TIME_CUSTOM_RANGE: i32 = 2;

// `GreasePencilTimeModifierMode`.
pub const MOD_GREASE_PENCIL_TIME_MODE_NORMAL: i32 = 0;
pub const MOD_GREASE_PENCIL_TIME_MODE_REVERSE: i32 = 1;
pub const MOD_GREASE_PENCIL_TIME_MODE_FIX: i32 = 2;
pub const MOD_GREASE_PENCIL_TIME_MODE_PINGPONG: i32 = 3;
pub const MOD_GREASE_PENCIL_TIME_MODE_CHAIN: i32 = 4;

// `GreasePencilTimeModifierSegmentMode`.
pub const MOD_GREASE_PENCIL_TIME_SEG_MODE_NORMAL: i32 = 0;
pub const MOD_GREASE_PENCIL_TIME_SEG_MODE_REVERSE: i32 = 1;
pub const MOD_GREASE_PENCIL_TIME_SEG_MODE_PINGPONG: i32 = 2;

// `GreasePencilEnvelopeModifierMode`.
pub const MOD_GREASE_PENCIL_ENVELOPE_DEFORM: i32 = 0;
pub const MOD_GREASE_PENCIL_ENVELOPE_SEGMENTS: i32 = 1;
pub const MOD_GREASE_PENCIL_ENVELOPE_FILLS: i32 = 2;

// `GreasePencilOutlineModifierFlag`.
pub const MOD_GREASE_PENCIL_OUTLINE_KEEP_SHAPE: i32 = 1;

// `GreasePencilBuildMode`.
pub const MOD_GREASE_PENCIL_BUILD_MODE_SEQUENTIAL: i16 = 0;
pub const MOD_GREASE_PENCIL_BUILD_MODE_CONCURRENT: i16 = 1;
pub const MOD_GREASE_PENCIL_BUILD_MODE_ADDITIVE: i16 = 2;

// `GreasePencilBuildTransition`.
pub const MOD_GREASE_PENCIL_BUILD_TRANSITION_GROW: i16 = 0;
pub const MOD_GREASE_PENCIL_BUILD_TRANSITION_SHRINK: i16 = 1;
pub const MOD_GREASE_PENCIL_BUILD_TRANSITION_VANISH: i16 = 2;

// `GreasePencilBuildTimeAlignment`.
pub const MOD_GREASE_PENCIL_BUILD_TIMEALIGN_START: i16 = 0;
pub const MOD_GREASE_PENCIL_BUILD_TIMEALIGN_END: i16 = 1;

// `GreasePencilBuildTimeMode`.
pub const MOD_GREASE_PENCIL_BUILD_TIMEMODE_FRAMES: i16 = 0;
pub const MOD_GREASE_PENCIL_BUILD_TIMEMODE_PERCENTAGE: i16 = 1;
pub const MOD_GREASE_PENCIL_BUILD_TIMEMODE_DRAWSPEED: i16 = 2;

// `GreasePencilBuildFlag`.
pub const MOD_GREASE_PENCIL_BUILD_RESTRICT_TIME: i16 = 1;
pub const MOD_GREASE_PENCIL_BUILD_USE_FADING: i16 = 16384;

// `GreasePencilSimplifyModifierMode`.
pub const MOD_GREASE_PENCIL_SIMPLIFY_FIXED: i16 = 0;
pub const MOD_GREASE_PENCIL_SIMPLIFY_ADAPTIVE: i16 = 1;
pub const MOD_GREASE_PENCIL_SIMPLIFY_SAMPLE: i16 = 2;
pub const MOD_GREASE_PENCIL_SIMPLIFY_MERGE: i16 = 3;

// `GreasePencilTextureModifierFit`.
pub const MOD_GREASE_PENCIL_TEXTURE_FIT_STROKE: i16 = 0;
pub const MOD_GREASE_PENCIL_TEXTURE_CONSTANT_LENGTH: i16 = 1;

// `GreasePencilTextureModifierMode`.
pub const MOD_GREASE_PENCIL_TEXTURE_STROKE: i16 = 0;
pub const MOD_GREASE_PENCIL_TEXTURE_FILL: i16 = 1;
pub const MOD_GREASE_PENCIL_TEXTURE_STROKE_AND_FILL: i16 = 2;

impl DnaDefault for ModifierData {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for MappingInfoModifierData {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for SubsurfModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.levels = 1;
        d.renderLevels = 2;
        d.flags = 20;
        d.uv_smooth = 4;
        d.quality = 3;
        d.adaptive_pixel_size = 1.0;
        d.adaptive_object_edge_length = 0.01;
        d
    }
}

impl DnaDefault for LatticeModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.strength = 1.0;
        d
    }
}

impl DnaDefault for CurveModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.defaxis = 1;
        d
    }
}

impl DnaDefault for BuildModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.start = 1.0;
        d.length = 100.0;
        d
    }
}

impl DnaDefault for MaskModifierData {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for ArrayModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.offset = [1.0, 0.0, 0.0];
        d.scale = [1.0, 0.0, 0.0];
        d.merge_dist = 0.01;
        d.offset_type = 2;
        d.count = 2;
        d
    }
}

impl DnaDefault for MirrorModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.flag = 72;
        d.tolerance = 0.001;
        d.bisect_threshold = 0.001;
        d.use_correct_order_on_merge = 1;
        d
    }
}

impl DnaDefault for EdgeSplitModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.split_angle = std::f32::consts::FRAC_PI_6;
        d.flags = 6;
        d
    }
}

impl DnaDefault for BevelModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.value = 0.1;
        d.res = 1;
        d.lim_flags = 8;
        d.mat = -1;
        d.affect_type = 1;
        d.profile = 0.5;
        d.bevel_angle = std::f32::consts::FRAC_PI_6;
        d.spread = 0.1;
        dna::set_str(&mut d.edge_weight_name, "bevel_weight_edge");
        dna::set_str(&mut d.vertex_weight_name, "bevel_weight_vert");
        d
    }
}

impl DnaDefault for FluidModifierData {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for DisplaceModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.strength = 1.0;
        d.direction = 3;
        d.midlevel = 0.5;
        d
    }
}

impl DnaDefault for UVProjectModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.projectors_num = 1;
        d.aspectx = 1.0;
        d.aspecty = 1.0;
        d.scalex = 1.0;
        d.scaley = 1.0;
        d
    }
}

impl DnaDefault for DecimateModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.percent = 1.0;
        d.angle = 0.08726646;
        d.defgrp_factor = 1.0;
        d
    }
}

impl DnaDefault for SmoothModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.fac = 0.5;
        d.flag = 14;
        d.repeat = 1;
        d
    }
}

impl DnaDefault for CastModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.fac = 0.5;
        d.flag = 46;
        d
    }
}

impl DnaDefault for WaveModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.flag = 238;
        d.height = 0.5;
        d.width = 1.5;
        d.narrow = 1.5;
        d.speed = 0.25;
        d.damp = 10.0;
        d
    }
}

impl DnaDefault for ArmatureModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.deformflag = 1;
        d
    }
}

impl DnaDefault for HookModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.falloff_type = 3;
        d.parentinv = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
        d.force = 1.0;
        d
    }
}

impl DnaDefault for SoftbodyModifierData {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for ClothModifierData {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for CollisionModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.time_x = -1000.0;
        d.time_xnew = -1000.0;
        d
    }
}

impl DnaDefault for SurfaceModifierData_Runtime {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for SurfaceModifierData {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for BooleanModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.double_threshold = 1e-06;
        d.operation = 2;
        d.solver = 1;
        d.flag = 2;
        d
    }
}

impl DnaDefault for MDefInfluence {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for MDefCell {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for MeshDeformModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.gridsize = 5;
        d.bindmat = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
        d
    }
}

impl DnaDefault for ParticleSystemModifierData {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for ParticleInstanceModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.psys = 1;
        d.flag = 57;
        d.axis = 2;
        d.position = 1.0;
        d.particle_amount = 1.0;
        d
    }
}

impl DnaDefault for ExplodeModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.flag = 56;
        d
    }
}

impl DnaDefault for MultiresModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.flags = 5;
        d.quality = 4;
        d.uv_smooth = 4;
        d
    }
}

impl DnaDefault for FluidsimModifierData {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for SmokeModifierData {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for ShrinkwrapModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.shrinkOpts = 1;
        d
    }
}

impl DnaDefault for SimpleDeformModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.factor = std::f32::consts::FRAC_PI_4;
        d.limit = [0.0, 1.0];
        d.mode = 1;
        d
    }
}

impl DnaDefault for ShapeKeyModifierData {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for SolidifyModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.offset = 0.01;
        d.offset_fac = -1.0;
        d.nonmanifold_offset_mode = 2;
        d.flag = 1;
        d.merge_tolerance = 0.0001;
        d
    }
}

impl DnaDefault for ScrewModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.steps = 16;
        d.render_steps = 16;
        d.iter = 1;
        d.angle = std::f32::consts::TAU;
        d.merge_dist = 0.01;
        d.flag = 32;
        d.axis = 2;
        d
    }
}

impl DnaDefault for OceanModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.resolution = 7;
        d.viewport_resolution = 7;
        d.spatial_size = 50;
        d.wind_velocity = 30.0;
        d.damp = 0.5;
        d.smallest_wave = 0.01;
        d.depth = 200.0;
        d.wave_scale = 1.0;
        d.chop_amount = 1.0;
        d.time = 1.0;
        d.fetch_jonswap = 120.0;
        d.bakestart = 1;
        d.bakeend = 250;
        d.repeat_x = 1;
        d.repeat_y = 1;
        d.size = 1.0;
        d.foam_fade = 0.98;
        d
    }
}

impl DnaDefault for WarpModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.strength = 1.0;
        d.falloff_radius = 1.0;
        d.falloff_type = 3;
        d
    }
}

impl DnaDefault for WeightVGEditModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.add_threshold = 0.01;
        d.rem_threshold = 0.01;
        d.mask_constant = 1.0;
        d.mask_tex_use_channel = 1;
        d
    }
}

impl DnaDefault for WeightVGMixModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.mix_mode = 1;
        d.mix_set = 5;
        d.mask_constant = 1.0;
        d.mask_tex_use_channel = 1;
        d
    }
}

impl DnaDefault for WeightVGProximityModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.proximity_mode = 1;
        d.proximity_flags = 1;
        d.mask_constant = 1.0;
        d.mask_tex_use_channel = 1;
        d.max_dist = 1.0;
        d
    }
}

impl DnaDefault for DynamicPaintModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.r#type = 1;
        d
    }
}

impl DnaDefault for RemeshModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.threshold = 1.0;
        d.scale = 0.9;
        d.hermite_num = 1.0;
        d.depth = 4;
        d.flag = 1;
        d.mode = 3;
        d.voxel_size = 0.1;
        d
    }
}

impl DnaDefault for SkinModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.symmetry_axes = 1;
        d
    }
}

impl DnaDefault for TriangulateModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.quad_method = 3;
        d.min_vertices = 4;
        d
    }
}

impl DnaDefault for LaplacianSmoothModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.lambda = 0.01;
        d.lambda_border = 0.01;
        d.flag = 62;
        d.repeat = 1;
        d
    }
}

impl DnaDefault for CorrectiveSmoothDeltaCache {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for CorrectiveSmoothModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.lambda = 0.5;
        d.scale = 1.0;
        d.repeat = 5;
        d
    }
}

impl DnaDefault for UVWarpModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.axis_v = 1;
        d.center = [0.5, 0.5];
        d.scale = [1.0, 1.0];
        d
    }
}

impl DnaDefault for MeshCacheModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.r#type = 1;
        d.forward_axis = 1;
        d.up_axis = 2;
        d.interp = 1;
        d.factor = 1.0;
        d.frame_scale = 1.0;
        d
    }
}

impl DnaDefault for LaplacianDeformModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.repeat = 1;
        d
    }
}

impl DnaDefault for WireframeModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.offset = 0.02;
        d.crease_weight = 1.0;
        d.flag = 10;
        d
    }
}

impl DnaDefault for WeldModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.merge_dist = 0.001;
        d
    }
}

impl DnaDefault for DataTransferModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.vmap_mode = 16777488;
        d.emap_mode = 33554720;
        d.lmap_mode = 67111312;
        d.pmap_mode = 134218112;
        d.map_max_distance = 1.0;
        d.flags = 1;
        d
    }
}

impl DnaDefault for NormalEditModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.mix_factor = 1.0;
        d.mix_limit = std::f32::consts::PI;
        d
    }
}

impl DnaDefault for MeshSeqCacheModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.read_flag = 63;
        d.velocity_scale = 1.0;
        d
    }
}

impl DnaDefault for SDefBind {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for SDefVert {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for SurfaceDeformModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.falloff = 4.0;
        d.strength = 1.0;
        d
    }
}

impl DnaDefault for WeightedNormalModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.weight = 50;
        d.thresh = 0.01;
        d
    }
}

impl DnaDefault for NodesModifierSettings {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for NodesModifierDataBlock {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for NodesModifierBakeFile {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for NodesModifierPackedBake {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for NodesModifierBake {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for NodesModifierData {
    fn new() -> Self {
        let mut d: Self = bytemuck::Zeroable::zeroed();
        d.bake_target = 1;
        d
    }
}

impl DnaDefault for MeshToVolumeModifierData {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for VolumeDisplaceModifierData {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}

impl DnaDefault for VolumeToMeshModifierData {
    fn new() -> Self {
        let d: Self = bytemuck::Zeroable::zeroed();
        d
    }
}
