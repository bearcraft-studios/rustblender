// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from these files of source/blender/makesrna/intern (v5.3.1) by tools/convert_refine.py;
// run it again rather than change this:
// rna_ID.cc
// rna_annotations.cc
// rna_armature.cc
// rna_asset.cc
// rna_boid.cc
// rna_brush.cc
// rna_constraint.cc
// rna_curve.cc
// rna_fcurve.cc
// rna_grease_pencil.cc
// rna_layer.cc
// rna_light.cc
// rna_lightprobe.cc
// rna_linestyle.cc
// rna_mask.cc
// rna_material.cc
// rna_modifier.cc
// rna_node_socket.cc
// rna_node_tree_interface.cc
// rna_nodetree.cc
// rna_object.cc
// rna_object_force.cc
// rna_particle.cc
// rna_pose.cc
// rna_rigidbody.cc
// rna_scene.cc
// rna_sculpt_paint.cc
// rna_sequencer.cc
// rna_shader_fx.cc
// rna_space.cc
// rna_texture.cc
// rna_timeline.cc
// rna_tracking.cc
// rna_ui.cc
// rna_userdef.cc
// rna_volume.cc
// rna_wm.cc
// rna_wm_gizmo.cc

//! The type of data whose struct has many, told by one of its members; where data keeps its ID
//! properties; and the path of data found by name.

#![allow(non_snake_case)]

use super::of_name;
use crate::consts;
use rna::{Func, IdPropsAt, PointerRna, Registry, Res, Rna, StructId, str_escape};
use std::mem::offset_of;

fn at(p: &PointerRna, offset: usize) -> Res<IdPropsAt> {
    Ok(IdPropsAt::Pointer(p.dna()?.offset(offset)))
}

/// A path with the data's own name between quotes.
fn named<T: dna::DnaStruct>(
    r: &Rna,
    p: &PointerRna,
    name: fn(&T) -> &[u8],
    before: &str,
    after: &str,
) -> Res<Option<String>> {
    Ok(Some(format!("{before}{}{after}", str_escape(&dna::str_of(name(r.dna(p)?))))))
}

fn rna_BoidRule_refine(r: &Rna, p: &PointerRna) -> Res<StructId> {
    let data: &dna::BoidRule = r.dna(p)?;
    let name = match data.r#type as i32 {
        consts::eBoidRuleType_Goal => "BoidRuleGoal",
        consts::eBoidRuleType_Avoid => "BoidRuleAvoid",
        consts::eBoidRuleType_AvoidCollision => "BoidRuleAvoidCollision",
        consts::eBoidRuleType_FollowLeader => "BoidRuleFollowLeader",
        consts::eBoidRuleType_AverageSpeed => "BoidRuleAverageSpeed",
        consts::eBoidRuleType_Fight => "BoidRuleFight",
        _ => "BoidRule",
    };
    of_name(r, name)
}

fn rna_ConstraintType_refine(r: &Rna, p: &PointerRna) -> Res<StructId> {
    let data: &dna::bConstraint = r.dna(p)?;
    let name = match data.r#type as i32 {
        consts::CONSTRAINT_TYPE_CHILDOF => "ChildOfConstraint",
        consts::CONSTRAINT_TYPE_TRACKTO => "TrackToConstraint",
        consts::CONSTRAINT_TYPE_KINEMATIC => "KinematicConstraint",
        consts::CONSTRAINT_TYPE_FOLLOWPATH => "FollowPathConstraint",
        consts::CONSTRAINT_TYPE_ROTLIKE => "CopyRotationConstraint",
        consts::CONSTRAINT_TYPE_LOCLIKE => "CopyLocationConstraint",
        consts::CONSTRAINT_TYPE_SIZELIKE => "CopyScaleConstraint",
        consts::CONSTRAINT_TYPE_SAMEVOL => "MaintainVolumeConstraint",
        consts::CONSTRAINT_TYPE_ARMATURE => "ArmatureConstraint",
        consts::CONSTRAINT_TYPE_ACTION => "ActionConstraint",
        consts::CONSTRAINT_TYPE_LOCKTRACK => "LockedTrackConstraint",
        consts::CONSTRAINT_TYPE_STRETCHTO => "StretchToConstraint",
        consts::CONSTRAINT_TYPE_MINMAX => "FloorConstraint",
        consts::CONSTRAINT_TYPE_CLAMPTO => "ClampToConstraint",
        consts::CONSTRAINT_TYPE_TRANSFORM => "TransformConstraint",
        consts::CONSTRAINT_TYPE_ROTLIMIT => "LimitRotationConstraint",
        consts::CONSTRAINT_TYPE_LOCLIMIT => "LimitLocationConstraint",
        consts::CONSTRAINT_TYPE_SIZELIMIT => "LimitScaleConstraint",
        consts::CONSTRAINT_TYPE_DISTLIMIT => "LimitDistanceConstraint",
        consts::CONSTRAINT_TYPE_SHRINKWRAP => "ShrinkwrapConstraint",
        consts::CONSTRAINT_TYPE_DAMPTRACK => "DampedTrackConstraint",
        consts::CONSTRAINT_TYPE_SPLINEIK => "SplineIKConstraint",
        consts::CONSTRAINT_TYPE_TRANSLIKE => "CopyTransformsConstraint",
        consts::CONSTRAINT_TYPE_PIVOT => "PivotConstraint",
        consts::CONSTRAINT_TYPE_FOLLOWTRACK => "FollowTrackConstraint",
        consts::CONSTRAINT_TYPE_CAMERASOLVER => "CameraSolverConstraint",
        consts::CONSTRAINT_TYPE_OBJECTSOLVER => "ObjectSolverConstraint",
        consts::CONSTRAINT_TYPE_TRANSFORM_CACHE => "TransformCacheConstraint",
        consts::CONSTRAINT_TYPE_GEOMETRY_ATTRIBUTE => "GeometryAttributeConstraint",
        _ => "UnknownType",
    };
    of_name(r, name)
}

fn rna_Curve_refine(r: &Rna, p: &PointerRna) -> Res<StructId> {
    let data: &dna::Curve = r.dna(p)?;
    let name = match data.ob_type as i32 {
        consts::OB_FONT => "TextCurve",
        consts::OB_SURF => "SurfaceCurve",
        _ => "Curve",
    };
    of_name(r, name)
}

fn rna_FModifierType_refine(r: &Rna, p: &PointerRna) -> Res<StructId> {
    let data: &dna::FModifier = r.dna(p)?;
    let name = match data.r#type as i32 {
        consts::FMODIFIER_TYPE_GENERATOR => "FModifierGenerator",
        consts::FMODIFIER_TYPE_FN_GENERATOR => "FModifierFunctionGenerator",
        consts::FMODIFIER_TYPE_ENVELOPE => "FModifierEnvelope",
        consts::FMODIFIER_TYPE_CYCLES => "FModifierCycles",
        consts::FMODIFIER_TYPE_NOISE => "FModifierNoise",
        consts::FMODIFIER_TYPE_LIMITS => "FModifierLimits",
        consts::FMODIFIER_TYPE_STEPPED => "FModifierStepped",
        consts::FMODIFIER_TYPE_SMOOTH => "FModifierSmooth",
        _ => "UnknownType",
    };
    of_name(r, name)
}

fn rna_GreasePencilTreeNode_refine(r: &Rna, p: &PointerRna) -> Res<StructId> {
    let data: &dna::GreasePencilLayerTreeNode = r.dna(p)?;
    let name = match data.r#type as i32 {
        consts::GP_LAYER_TREE_LEAF => "GreasePencilLayer",
        consts::GP_LAYER_TREE_GROUP => "GreasePencilLayerGroup",
        _ => "UnknownType",
    };
    of_name(r, name)
}

fn rna_Light_refine(r: &Rna, p: &PointerRna) -> Res<StructId> {
    let data: &dna::Light = r.dna(p)?;
    let name = match data.r#type as i32 {
        consts::LA_LOCAL => "PointLight",
        consts::LA_SUN => "SunLight",
        consts::LA_SPOT => "SpotLight",
        consts::LA_AREA => "AreaLight",
        _ => "Light",
    };
    of_name(r, name)
}

fn rna_LightProbe_refine(r: &Rna, p: &PointerRna) -> Res<StructId> {
    let data: &dna::LightProbe = r.dna(p)?;
    let name = match data.r#type as i32 {
        consts::LIGHTPROBE_TYPE_PLANE => "LightProbePlane",
        consts::LIGHTPROBE_TYPE_SPHERE => "LightProbeSphere",
        consts::LIGHTPROBE_TYPE_VOLUME => "LightProbeVolume",
        _ => "LightProbe",
    };
    of_name(r, name)
}

fn rna_LineStyle_color_modifier_refine(r: &Rna, p: &PointerRna) -> Res<StructId> {
    let data: &dna::LineStyleModifier = r.dna(p)?;
    let name = match data.r#type as i32 {
        consts::LS_MODIFIER_ALONG_STROKE => "LineStyleColorModifier_AlongStroke",
        consts::LS_MODIFIER_DISTANCE_FROM_CAMERA => "LineStyleColorModifier_DistanceFromCamera",
        consts::LS_MODIFIER_DISTANCE_FROM_OBJECT => "LineStyleColorModifier_DistanceFromObject",
        consts::LS_MODIFIER_MATERIAL => "LineStyleColorModifier_Material",
        consts::LS_MODIFIER_TANGENT => "LineStyleColorModifier_Tangent",
        consts::LS_MODIFIER_NOISE => "LineStyleColorModifier_Noise",
        consts::LS_MODIFIER_CREASE_ANGLE => "LineStyleColorModifier_CreaseAngle",
        consts::LS_MODIFIER_CURVATURE_3D => "LineStyleColorModifier_Curvature_3D",
        _ => "LineStyleColorModifier",
    };
    of_name(r, name)
}

fn rna_LineStyle_alpha_modifier_refine(r: &Rna, p: &PointerRna) -> Res<StructId> {
    let data: &dna::LineStyleModifier = r.dna(p)?;
    let name = match data.r#type as i32 {
        consts::LS_MODIFIER_ALONG_STROKE => "LineStyleAlphaModifier_AlongStroke",
        consts::LS_MODIFIER_DISTANCE_FROM_CAMERA => "LineStyleAlphaModifier_DistanceFromCamera",
        consts::LS_MODIFIER_DISTANCE_FROM_OBJECT => "LineStyleAlphaModifier_DistanceFromObject",
        consts::LS_MODIFIER_MATERIAL => "LineStyleAlphaModifier_Material",
        consts::LS_MODIFIER_TANGENT => "LineStyleAlphaModifier_Tangent",
        consts::LS_MODIFIER_NOISE => "LineStyleAlphaModifier_Noise",
        consts::LS_MODIFIER_CREASE_ANGLE => "LineStyleAlphaModifier_CreaseAngle",
        consts::LS_MODIFIER_CURVATURE_3D => "LineStyleAlphaModifier_Curvature_3D",
        _ => "LineStyleAlphaModifier",
    };
    of_name(r, name)
}

fn rna_LineStyle_thickness_modifier_refine(r: &Rna, p: &PointerRna) -> Res<StructId> {
    let data: &dna::LineStyleModifier = r.dna(p)?;
    let name = match data.r#type as i32 {
        consts::LS_MODIFIER_ALONG_STROKE => "LineStyleThicknessModifier_AlongStroke",
        consts::LS_MODIFIER_DISTANCE_FROM_CAMERA => "LineStyleThicknessModifier_DistanceFromCamera",
        consts::LS_MODIFIER_DISTANCE_FROM_OBJECT => "LineStyleThicknessModifier_DistanceFromObject",
        consts::LS_MODIFIER_MATERIAL => "LineStyleThicknessModifier_Material",
        consts::LS_MODIFIER_CALLIGRAPHY => "LineStyleThicknessModifier_Calligraphy",
        consts::LS_MODIFIER_TANGENT => "LineStyleThicknessModifier_Tangent",
        consts::LS_MODIFIER_NOISE => "LineStyleThicknessModifier_Noise",
        consts::LS_MODIFIER_CREASE_ANGLE => "LineStyleThicknessModifier_CreaseAngle",
        consts::LS_MODIFIER_CURVATURE_3D => "LineStyleThicknessModifier_Curvature_3D",
        _ => "LineStyleThicknessModifier",
    };
    of_name(r, name)
}

fn rna_LineStyle_geometry_modifier_refine(r: &Rna, p: &PointerRna) -> Res<StructId> {
    let data: &dna::LineStyleModifier = r.dna(p)?;
    let name = match data.r#type as i32 {
        consts::LS_MODIFIER_SAMPLING => "LineStyleGeometryModifier_Sampling",
        consts::LS_MODIFIER_BEZIER_CURVE => "LineStyleGeometryModifier_BezierCurve",
        consts::LS_MODIFIER_SINUS_DISPLACEMENT => "LineStyleGeometryModifier_SinusDisplacement",
        consts::LS_MODIFIER_SPATIAL_NOISE => "LineStyleGeometryModifier_SpatialNoise",
        consts::LS_MODIFIER_PERLIN_NOISE_1D => "LineStyleGeometryModifier_PerlinNoise1D",
        consts::LS_MODIFIER_PERLIN_NOISE_2D => "LineStyleGeometryModifier_PerlinNoise2D",
        consts::LS_MODIFIER_BACKBONE_STRETCHER => "LineStyleGeometryModifier_BackboneStretcher",
        consts::LS_MODIFIER_TIP_REMOVER => "LineStyleGeometryModifier_TipRemover",
        consts::LS_MODIFIER_POLYGONIZATION => "LineStyleGeometryModifier_Polygonalization",
        consts::LS_MODIFIER_GUIDING_LINES => "LineStyleGeometryModifier_GuidingLines",
        consts::LS_MODIFIER_BLUEPRINT => "LineStyleGeometryModifier_Blueprint",
        consts::LS_MODIFIER_2D_OFFSET => "LineStyleGeometryModifier_2DOffset",
        consts::LS_MODIFIER_2D_TRANSFORM => "LineStyleGeometryModifier_2DTransform",
        consts::LS_MODIFIER_SIMPLIFICATION => "LineStyleGeometryModifier_Simplification",
        _ => "LineStyleGeometryModifier",
    };
    of_name(r, name)
}

fn rna_IKParam_refine(r: &Rna, p: &PointerRna) -> Res<StructId> {
    let data: &dna::bIKParam = r.dna(p)?;
    let name = match data.iksolver as i32 {
        consts::IKSOLVER_ITASC => "Itasc",
        _ => "IKParam",
    };
    of_name(r, name)
}

fn rna_Strip_refine(r: &Rna, p: &PointerRna) -> Res<StructId> {
    let data: &dna::Strip = r.dna(p)?;
    let name = match data.r#type as i32 {
        consts::STRIP_TYPE_IMAGE => "ImageStrip",
        consts::STRIP_TYPE_META => "MetaStrip",
        consts::STRIP_TYPE_SCENE => "SceneStrip",
        consts::STRIP_TYPE_MOVIE => "MovieStrip",
        consts::STRIP_TYPE_MOVIECLIP => "MovieClipStrip",
        consts::STRIP_TYPE_MASK => "MaskStrip",
        consts::STRIP_TYPE_SOUND => "SoundStrip",
        consts::STRIP_TYPE_CROSS => "CrossStrip",
        consts::STRIP_TYPE_ADD => "AddStrip",
        consts::STRIP_TYPE_SUB => "SubtractStrip",
        consts::STRIP_TYPE_ALPHAOVER => "AlphaOverStrip",
        consts::STRIP_TYPE_ALPHAUNDER => "AlphaUnderStrip",
        consts::STRIP_TYPE_GAMCROSS => "GammaCrossStrip",
        consts::STRIP_TYPE_COMPOSITOR => "CompositorStrip",
        consts::STRIP_TYPE_MUL => "MultiplyStrip",
        consts::STRIP_TYPE_MULTICAM => "MulticamStrip",
        consts::STRIP_TYPE_ADJUSTMENT => "AdjustmentStrip",
        consts::STRIP_TYPE_WIPE => "WipeStrip",
        consts::STRIP_TYPE_GLOW => "GlowStrip",
        consts::STRIP_TYPE_COLOR => "ColorStrip",
        consts::STRIP_TYPE_SPEED => "SpeedControlStrip",
        consts::STRIP_TYPE_GAUSSIAN_BLUR => "GaussianBlurStrip",
        consts::STRIP_TYPE_TEXT => "TextStrip",
        consts::STRIP_TYPE_COLORMIX => "ColorMixStrip",
        _ => "Strip",
    };
    of_name(r, name)
}

fn rna_StripModifier_refine(r: &Rna, p: &PointerRna) -> Res<StructId> {
    let data: &dna::StripModifierData = r.dna(p)?;
    let name = match data.r#type as i32 {
        consts::eSeqModifierType_ColorBalance => "ColorBalanceModifier",
        consts::eSeqModifierType_Curves => "CurvesModifier",
        consts::eSeqModifierType_HueCorrect => "HueCorrectModifier",
        consts::eSeqModifierType_Mask => "MaskStripModifier",
        consts::eSeqModifierType_BrightContrast => "BrightContrastModifier",
        consts::eSeqModifierType_WhiteBalance => "WhiteBalanceModifier",
        consts::eSeqModifierType_Tonemap => "SequencerTonemapModifierData",
        consts::eSeqModifierType_SoundEqualizer => "SoundEqualizerModifier",
        consts::eSeqModifierType_Compositor => "SequencerCompositorModifierData",
        consts::eSeqModifierType_Pitch => "PitchModifier",
        consts::eSeqModifierType_Echo => "EchoModifier",
        _ => "StripModifier",
    };
    of_name(r, name)
}

fn rna_ShaderFx_refine(r: &Rna, p: &PointerRna) -> Res<StructId> {
    let data: &dna::ShaderFxData = r.dna(p)?;
    let name = match data.r#type as i32 {
        consts::eShaderFxType_Blur => "ShaderFxBlur",
        consts::eShaderFxType_Colorize => "ShaderFxColorize",
        consts::eShaderFxType_Wave => "ShaderFxWave",
        consts::eShaderFxType_Pixel => "ShaderFxPixel",
        consts::eShaderFxType_Rim => "ShaderFxRim",
        consts::eShaderFxType_Shadow => "ShaderFxShadow",
        consts::eShaderFxType_Swirl => "ShaderFxSwirl",
        consts::eShaderFxType_Flip => "ShaderFxFlip",
        consts::eShaderFxType_Glow => "ShaderFxGlow",
        _ => "ShaderFx",
    };
    of_name(r, name)
}

fn rna_Space_refine(r: &Rna, p: &PointerRna) -> Res<StructId> {
    let data: &dna::SpaceLink = r.dna(p)?;
    let name = match data.spacetype as i32 {
        consts::SPACE_VIEW3D => "SpaceView3D",
        consts::SPACE_GRAPH => "SpaceGraphEditor",
        consts::SPACE_OUTLINER => "SpaceOutliner",
        consts::SPACE_PROPERTIES => "SpaceProperties",
        consts::SPACE_FILE => "SpaceFileBrowser",
        consts::SPACE_IMAGE => "SpaceImageEditor",
        consts::SPACE_INFO => "SpaceInfo",
        consts::SPACE_SEQ => "SpaceSequenceEditor",
        consts::SPACE_TEXT => "SpaceTextEditor",
        consts::SPACE_ACTION => "SpaceDopeSheetEditor",
        consts::SPACE_NLA => "SpaceNLA",
        consts::SPACE_NODE => "SpaceNodeEditor",
        consts::SPACE_CONSOLE => "SpaceConsole",
        consts::SPACE_USERPREF => "SpacePreferences",
        consts::SPACE_CLIP => "SpaceClipEditor",
        consts::SPACE_SPREADSHEET => "SpaceSpreadsheet",
        consts::SPACE_PROJECT => "SpaceProject",
        _ => "Space",
    };
    of_name(r, name)
}

fn rna_SpreadsheetTableID_refine(r: &Rna, p: &PointerRna) -> Res<StructId> {
    let data: &dna::SpreadsheetTableID = r.dna(p)?;
    let name = match data.r#type as i32 {
        consts::SPREADSHEET_TABLE_ID_TYPE_GEOMETRY => "SpreadsheetTableIDGeometry",
        _ => "SpreadsheetTableID",
    };
    of_name(r, name)
}

fn rna_Texture_refine(r: &Rna, p: &PointerRna) -> Res<StructId> {
    let data: &dna::Tex = r.dna(p)?;
    let name = match data.r#type as i32 {
        consts::TEX_BLEND => "BlendTexture",
        consts::TEX_CLOUDS => "CloudsTexture",
        consts::TEX_DISTNOISE => "DistortedNoiseTexture",
        consts::TEX_IMAGE => "ImageTexture",
        consts::TEX_MAGIC => "MagicTexture",
        consts::TEX_MARBLE => "MarbleTexture",
        consts::TEX_MUSGRAVE => "MusgraveTexture",
        consts::TEX_NOISE => "NoiseTexture",
        consts::TEX_STUCCI => "StucciTexture",
        consts::TEX_VORONOI => "VoronoiTexture",
        consts::TEX_WOOD => "WoodTexture",
        _ => "Texture",
    };
    of_name(r, name)
}

#[rustfmt::skip]
static FUNCS: &[(&str, Func)] = &[
    ("rna_ID_idprops", Func::IdProperties(|_, p| at(p, offset_of!(dna::ID, properties)))),
    ("rna_ID_system_idprops", Func::IdProperties(|_, p| at(p, offset_of!(dna::ID, system_properties)))),
    ("rna_PropertyGroup_idprops", Func::IdProperties(|_, p| Ok(IdPropsAt::Group(p.dna()?)))),
    ("rna_IDPropertyWrapPtr_idprops", Func::IdProperties(|_, p| Ok(IdPropsAt::Group(p.dna()?)))),
    ("rna_annotation_layer_path", Func::StructPath(|r, p| named(r, p, |d: &dna::bGPDlayer| &d.info, "layers[\"", "\"]"))),
    ("rna_BoneCollection_path", Func::StructPath(|r, p| named(r, p, |d: &dna::BoneCollection| &d.name, "collections_all[\"", "\"]"))),
    ("rna_BoneCollection_idprops", Func::IdProperties(|_, p| at(p, offset_of!(dna::BoneCollection, prop)))),
    ("rna_BoneCollection_system_idprops", Func::IdProperties(|_, p| at(p, offset_of!(dna::BoneCollection, system_properties)))),
    ("rna_Bone_idprops", Func::IdProperties(|_, p| at(p, offset_of!(dna::Bone, prop)))),
    ("rna_Bone_system_idprops", Func::IdProperties(|_, p| at(p, offset_of!(dna::Bone, system_properties)))),
    ("rna_AssetMetaData_path", Func::StructPath(|_, _| Ok(Some("asset_data".into())))),
    ("rna_AssetTag_path", Func::StructPath(|r, p| named(r, p, |d: &dna::AssetTag| &d.name, "asset_data.tags[\"", "\"]"))),
    ("rna_AssetMetaData_idprops", Func::IdProperties(|_, p| at(p, offset_of!(dna::AssetMetaData, properties)))),
    ("rna_BoidRule_refine", Func::StructRefine(rna_BoidRule_refine)),
    ("rna_BoidRule_path", Func::StructPath(|r, p| named(r, p, |d: &dna::BoidRule| &d.name, "rules[\"", "\"]"))),
    ("rna_BrushGpencilSettings_path", Func::StructPath(|_, _| Ok(Some("gpencil_settings".into())))),
    ("rna_BrushCurvesSculptSettings_path", Func::StructPath(|_, _| Ok(Some("curves_sculpt_settings".into())))),
    ("rna_ConstraintType_refine", Func::StructRefine(rna_ConstraintType_refine)),
    ("rna_Curve_refine", Func::StructRefine(rna_Curve_refine)),
    ("rna_FModifierType_refine", Func::StructRefine(rna_FModifierType_refine)),
    ("rna_GreasePencilTreeNode_refine", Func::StructRefine(rna_GreasePencilTreeNode_refine)),
    ("rna_ViewLayer_idprops", Func::IdProperties(|_, p| at(p, offset_of!(dna::ViewLayer, id_properties)))),
    ("rna_ViewLayer_system_idprops", Func::IdProperties(|_, p| at(p, offset_of!(dna::ViewLayer, system_properties)))),
    ("rna_Light_refine", Func::StructRefine(rna_Light_refine)),
    ("rna_LightProbe_refine", Func::StructRefine(rna_LightProbe_refine)),
    ("rna_LineStyle_color_modifier_refine", Func::StructRefine(rna_LineStyle_color_modifier_refine)),
    ("rna_LineStyle_alpha_modifier_refine", Func::StructRefine(rna_LineStyle_alpha_modifier_refine)),
    ("rna_LineStyle_thickness_modifier_refine", Func::StructRefine(rna_LineStyle_thickness_modifier_refine)),
    ("rna_LineStyle_geometry_modifier_refine", Func::StructRefine(rna_LineStyle_geometry_modifier_refine)),
    ("rna_LineStyle_color_modifier_path", Func::StructPath(|r, p| named(r, p, |d: &dna::LineStyleModifier| &d.name, "color_modifiers[\"", "\"]"))),
    ("rna_LineStyle_alpha_modifier_path", Func::StructPath(|r, p| named(r, p, |d: &dna::LineStyleModifier| &d.name, "alpha_modifiers[\"", "\"]"))),
    ("rna_LineStyle_thickness_modifier_path", Func::StructPath(|r, p| named(r, p, |d: &dna::LineStyleModifier| &d.name, "thickness_modifiers[\"", "\"]"))),
    ("rna_LineStyle_geometry_modifier_path", Func::StructPath(|r, p| named(r, p, |d: &dna::LineStyleModifier| &d.name, "geometry_modifiers[\"", "\"]"))),
    ("rna_MaskLayer_path", Func::StructPath(|r, p| named(r, p, |d: &dna::MaskLayer| &d.name, "layers[\"", "\"]"))),
    ("rna_MaterialLineArt_path", Func::StructPath(|_, _| Ok(Some("lineart".into())))),
    ("rna_GpencilColorData_path", Func::StructPath(|_, _| Ok(Some("grease_pencil".into())))),
    ("rna_Modifier_path", Func::StructPath(|r, p| named(r, p, |d: &dna::ModifierData| &d.name, "modifiers[\"", "\"]"))),
    ("rna_NodeSocket_idprops", Func::IdProperties(|_, p| at(p, offset_of!(dna::bNodeSocket, prop)))),
    ("rna_NodeTreeInterfaceSocket_idprops", Func::IdProperties(|_, p| at(p, offset_of!(dna::bNodeTreeInterfaceSocket, properties)))),
    ("rna_Node_path", Func::StructPath(|r, p| named(r, p, |d: &dna::bNode| &d.name, "nodes[\"", "\"]"))),
    ("rna_Node_idprops", Func::IdProperties(|_, p| at(p, offset_of!(dna::bNode, prop)))),
    ("rna_Node_system_idprops", Func::IdProperties(|_, p| at(p, offset_of!(dna::bNode, system_properties)))),
    ("rna_ObjectDisplay_path", Func::StructPath(|_, _| Ok(Some("display".into())))),
    ("rna_ObjectLineArt_path", Func::StructPath(|_, _| Ok(Some("lineart".into())))),
    ("rna_ObjectLightLinking_path", Func::StructPath(|_, _| Ok(Some("light_linking".into())))),
    ("rna_CollisionSettings_path", Func::StructPath(|_, _| Ok(Some("collision".into())))),
    ("rna_ParticleSystem_path", Func::StructPath(|r, p| named(r, p, |d: &dna::ParticleSystem| &d.name, "particle_systems[\"", "\"]"))),
    ("rna_Pose_path", Func::StructPath(|_, _| Ok(Some("pose".into())))),
    ("rna_PoseBone_idprops", Func::IdProperties(|_, p| at(p, offset_of!(dna::bPoseChannel, prop)))),
    ("rna_PoseBone_system_idprops", Func::IdProperties(|_, p| at(p, offset_of!(dna::bPoseChannel, system_properties)))),
    ("rna_IKParam_refine", Func::StructRefine(rna_IKParam_refine)),
    ("rna_RigidBodyWorld_path", Func::StructPath(|_, _| Ok(Some("rigidbody_world".into())))),
    ("rna_RigidBodyOb_path", Func::StructPath(|_, _| Ok(Some("rigid_body".into())))),
    ("rna_RigidBodyCon_path", Func::StructPath(|_, _| Ok(Some("rigid_body_constraint".into())))),
    ("rna_SceneEEVEE_path", Func::StructPath(|_, _| Ok(Some("eevee".into())))),
    ("rna_RaytraceEEVEE_path", Func::StructPath(|_, _| Ok(Some("eevee.ray_tracing_options".into())))),
    ("rna_SceneGpencil_path", Func::StructPath(|_, _| Ok(Some("grease_pencil_settings".into())))),
    ("rna_SceneHydra_path", Func::StructPath(|_, _| Ok(Some("hydra".into())))),
    ("rna_RenderSettings_path", Func::StructPath(|_, _| Ok(Some("render".into())))),
    ("rna_BakeSettings_path", Func::StructPath(|_, _| Ok(Some("render.bake".into())))),
    ("rna_SceneRenderView_path", Func::StructPath(|r, p| named(r, p, |d: &dna::SceneRenderView| &d.name, "render.views[\"", "\"]"))),
    ("rna_View3DCursor_path", Func::StructPath(|_, _| Ok(Some("cursor".into())))),
    ("rna_Scene_KeyingsSetsAll_path", Func::StructPath(|_, _| Ok(Some("keying_sets_all".into())))),
    ("rna_CurvePaintSettings_path", Func::StructPath(|_, _| Ok(Some("tool_settings.curve_paint_settings".into())))),
    ("rna_SequencerToolSettings_path", Func::StructPath(|_, _| Ok(Some("tool_settings.sequencer_tool_settings".into())))),
    ("rna_MeshStatVis_path", Func::StructPath(|_, _| Ok(Some("tool_settings.statvis".into())))),
    ("rna_ToolSettings_path", Func::StructPath(|_, _| Ok(Some("tool_settings".into())))),
    ("rna_UnitSettings_path", Func::StructPath(|_, _| Ok(Some("unit_settings".into())))),
    ("rna_FFmpegSettings_path", Func::StructPath(|_, _| Ok(Some("render.ffmpeg".into())))),
    ("rna_SceneCompositorEffect_idprops", Func::IdProperties(|_, p| at(p, offset_of!(dna::SceneCompositorEffect, system_properties)))),
    ("rna_ParticleEdit_path", Func::StructPath(|_, _| Ok(Some("tool_settings.particle_edit".into())))),
    ("rna_Sculpt_path", Func::StructPath(|_, _| Ok(Some("tool_settings.sculpt".into())))),
    ("rna_ImagePaintSettings_path", Func::StructPath(|_, _| Ok(Some("tool_settings.image_paint".into())))),
    ("rna_PaintModeSettings_path", Func::StructPath(|_, _| Ok(Some("tool_settings.paint_mode".into())))),
    ("rna_UvSculpt_path", Func::StructPath(|_, _| Ok(Some("tool_settings.uv_sculpt".into())))),
    ("rna_CurvesSculpt_path", Func::StructPath(|_, _| Ok(Some("tool_settings.curves_sculpt".into())))),
    ("rna_GpPaint_path", Func::StructPath(|_, _| Ok(Some("tool_settings.gpencil_paint".into())))),
    ("rna_GpVertexPaint_path", Func::StructPath(|_, _| Ok(Some("tool_settings.gpencil_vertex_paint".into())))),
    ("rna_GpSculptPaint_path", Func::StructPath(|_, _| Ok(Some("tool_settings.gpencil_sculpt_paint".into())))),
    ("rna_GpWeightPaint_path", Func::StructPath(|_, _| Ok(Some("tool_settings.gpencil_weight_paint".into())))),
    ("rna_ParticleBrush_path", Func::StructPath(|_, _| Ok(Some("tool_settings.particle_edit.brush".into())))),
    ("rna_GPencilSculptSettings_path", Func::StructPath(|_, _| Ok(Some("tool_settings.gpencil_sculpt".into())))),
    ("rna_GPencilSculptGuide_path", Func::StructPath(|_, _| Ok(Some("tool_settings.gpencil_sculpt.guide".into())))),
    ("rna_SequenceEditor_path", Func::StructPath(|_, _| Ok(Some("sequence_editor".into())))),
    ("rna_Strip_refine", Func::StructRefine(rna_Strip_refine)),
    ("rna_Strip_idprops", Func::IdProperties(|_, p| at(p, offset_of!(dna::Strip, prop)))),
    ("rna_Strip_system_idprops", Func::IdProperties(|_, p| at(p, offset_of!(dna::Strip, system_properties)))),
    ("rna_StripModifier_refine", Func::StructRefine(rna_StripModifier_refine)),
    ("rna_ShaderFx_refine", Func::StructRefine(rna_ShaderFx_refine)),
    ("rna_ShaderFx_path", Func::StructPath(|r, p| named(r, p, |d: &dna::ShaderFxData| &d.name, "shader_effects[\"", "\"]"))),
    ("rna_Space_refine", Func::StructRefine(rna_Space_refine)),
    ("rna_View3DShading_idprops", Func::IdProperties(|_, p| at(p, offset_of!(dna::View3DShading, prop)))),
    ("rna_SpreadsheetTableID_refine", Func::StructRefine(rna_SpreadsheetTableID_refine)),
    ("rna_Texture_refine", Func::StructRefine(rna_Texture_refine)),
    ("rna_TimelineMarker_idprops", Func::IdProperties(|_, p| at(p, offset_of!(dna::TimeMarker, prop)))),
    ("rna_tracking_path", Func::StructPath(|_, _| Ok(Some("tracking".into())))),
    ("rna_trackingSettings_path", Func::StructPath(|_, _| Ok(Some("tracking.settings".into())))),
    ("rna_trackingCamera_path", Func::StructPath(|_, _| Ok(Some("tracking.camera".into())))),
    ("rna_trackingStabilization_path", Func::StructPath(|_, _| Ok(Some("tracking.stabilization".into())))),
    ("rna_trackingDopesheet_path", Func::StructPath(|_, _| Ok(Some("tracking.dopesheet".into())))),
    ("rna_UIList_idprops", Func::IdProperties(|_, p| at(p, offset_of!(dna::uiList, properties)))),
    ("rna_AddonPref_idprops", Func::IdProperties(|_, p| Ok(IdPropsAt::Group(p.dna()?)))),
    ("rna_VolumeRender_path", Func::StructPath(|_, _| Ok(Some("render".into())))),
    ("rna_VolumeDisplay_path", Func::StructPath(|_, _| Ok(Some("display".into())))),
    ("rna_OperatorProperties_idprops", Func::IdProperties(|_, p| Ok(IdPropsAt::Group(p.dna()?)))),
    ("rna_wmKeyConfigPref_idprops", Func::IdProperties(|_, p| Ok(IdPropsAt::Group(p.dna()?)))),
    ("rna_GizmoProperties_idprops", Func::IdProperties(|_, p| Ok(IdPropsAt::Group(p.dna()?)))),
    ("rna_GizmoGroupProperties_idprops", Func::IdProperties(|_, p| Ok(IdPropsAt::Group(p.dna()?)))),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
