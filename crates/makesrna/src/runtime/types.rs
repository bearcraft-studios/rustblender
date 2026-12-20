// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the refine callbacks of source/blender/makesrna/intern (v5.3.1) that
// tools/convert_refine.py can't convert: rna_action.cc, rna_modifier.cc, rna_node_socket.cc,
// rna_node_tree_interface.cc, rna_nodetree.cc, rna_space.cc, rna_ui.cc, rna_userdef.cc and rna_wm.cc; and the type of each
// modifier from source/blender/modifiers/intern/MOD_*.cc.

//! The type of data whose struct has many, told by a name or by a type registered at run time.

use super::of_name;
use crate::consts;
use dna::str_of;
use rna::{Func, PointerRna, Registry, Res, Rna, RnaError, StructId};

/// The struct named as the data's type is, when there is one deriving from `base`. The original
/// keeps the struct with the registered type (`typeinfo->rna_ext.srna`); both have the same name.
fn of_idname(r: &Rna, idname: &[u8], base: &str) -> Res<StructId> {
    let base = of_name(r, base)?;
    let found = r.brna.struct_find(&str_of(idname)).filter(|&s| r.brna.struct_is_a(s, base));
    Ok(found.unwrap_or(base))
}

/// A socket of a node group's interface has the struct registered for its type, named as the socket's
/// is (`node_static_socket_interface_type_new` has the same names as `node_static_socket_type`).
fn interface_item(r: &Rna, p: &PointerRna) -> Res<StructId> {
    let item: &dna::bNodeTreeInterfaceItem = r.dna(p)?;
    match i32::from(item.item_type) {
        consts::NodeTreeInterfaceItemType::Socket => {
            let at = p.dna()?.offset(std::mem::offset_of!(dna::bNodeTreeInterfaceSocket, socket_type));
            let main = r.main()?;
            let idname = main.follow(at)?.map_or(Ok(&[][..]), |text| main.c_str(text))?;
            let name = str_of(idname).replacen("NodeSocket", "NodeTreeInterfaceSocket", 1);
            of_idname(r, name.as_bytes(), "NodeTreeInterfaceSocket")
        }
        consts::NodeTreeInterfaceItemType::Panel => of_name(r, "NodeTreeInterfacePanel"),
        _ => of_name(r, "NodeTreeInterfaceItem"),
    }
}

fn viewer_path_elem(r: &Rna, p: &PointerRna) -> Res<StructId> {
    let elem: &dna::ViewerPathElem = r.dna(p)?;
    let name = match elem.r#type {
        consts::VIEWER_PATH_ELEM_TYPE_ID => "IDViewerPathElem",
        consts::VIEWER_PATH_ELEM_TYPE_MODIFIER => "ModifierViewerPathElem",
        consts::VIEWER_PATH_ELEM_TYPE_GROUP_NODE => "GroupNodeViewerPathElem",
        consts::VIEWER_PATH_ELEM_TYPE_SIMULATION_ZONE => "SimulationZoneViewerPathElem",
        consts::VIEWER_PATH_ELEM_TYPE_VIEWER_NODE => "ViewerNodeViewerPathElem",
        consts::VIEWER_PATH_ELEM_TYPE_REPEAT_ZONE => "RepeatZoneViewerPathElem",
        consts::VIEWER_PATH_ELEM_TYPE_FOREACH_GEOMETRY_ELEMENT_ZONE => "ForeachGeometryElementZoneViewerPathElem",
        consts::VIEWER_PATH_ELEM_TYPE_EVALUATE_CLOSURE => "EvaluateClosureNodeViewerPathElem",
        _ => return Err(RnaError::WrongType),
    };
    of_name(r, name)
}

static FUNCS: &[(&str, Func)] = &[
    (
        "rna_ActionStrip_refine",
        Func::StructRefine(|r, p| {
            let strip: &dna::ActionStrip = r.dna(p)?;
            of_name(r, if strip.strip_type == 0 { "ActionKeyframeStrip" } else { "UnknownType" })
        }),
    ),
    ("rna_NodeTree_refine", Func::StructRefine(|r, p| of_idname(r, &r.dna::<dna::bNodeTree>(p)?.idname, "NodeTree"))),
    ("rna_Node_refine", Func::StructRefine(|r, p| of_idname(r, &r.dna::<dna::bNode>(p)?.idname, "Node"))),
    (
        "rna_NodeSocket_refine",
        Func::StructRefine(|r, p| of_idname(r, &r.dna::<dna::bNodeSocket>(p)?.idname, "NodeSocket")),
    ),
    (
        "rna_Modifier_refine",
        Func::StructRefine(|r, p| {
            let type_ = r.dna::<dna::ModifierData>(p)?.r#type;
            let name = MODIFIER_TYPES.iter().find(|(t, _)| *t == type_).map_or("Modifier", |(_, n)| n);
            of_name(r, name)
        }),
    ),
    ("rna_NodeTreeInterfaceItem_refine", Func::StructRefine(interface_item)),
    ("rna_viewer_path_elem_refine", Func::StructRefine(viewer_path_elem)),
    (
        "rna_UserAssetLibrary_refine",
        Func::StructRefine(|r, p| {
            let library: &dna::bUserAssetLibrary = r.dna(p)?;
            let project = i32::from(library.flag) & consts::ASSET_LIBRARY_PROJECT_DEFINED != 0;
            of_name(r, if project { "ProjectAssetLibrary" } else { "PreferencesAssetLibrary" })
        }),
    ),
    // Types Python registers: none is tied to the data until the interface is drawn.
    ("rna_Panel_refine", Func::StructRefine(|r, _| of_name(r, "Panel"))),
    ("rna_UIList_refine", Func::StructRefine(|r, _| of_name(r, "UIList"))),
    ("rna_OperatorProperties_refine", Func::StructRefine(|_, p| p.type_.ok_or(RnaError::NoData))),
    ("rna_AddonPref_refine", Func::StructRefine(|_, p| p.type_.ok_or(RnaError::NoData))),
    ("rna_GizmoProperties_refine", Func::StructRefine(|_, p| p.type_.ok_or(RnaError::NoData))),
    ("rna_GizmoGroupProperties_refine", Func::StructRefine(|_, p| p.type_.ok_or(RnaError::NoData))),
    ("rna_wmKeyConfigPref_refine", Func::StructRefine(|_, p| p.type_.ok_or(RnaError::NoData))),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}

/// `ModifierTypeInfo::srna`.
#[rustfmt::skip]
static MODIFIER_TYPES: &[(i32, &str)] = &[
    (consts::eModifierType_Armature, "ArmatureModifier"),
    (consts::eModifierType_Array, "ArrayModifier"),
    (consts::eModifierType_Bevel, "BevelModifier"),
    (consts::eModifierType_Boolean, "BooleanModifier"),
    (consts::eModifierType_Build, "BuildModifier"),
    (consts::eModifierType_Cast, "CastModifier"),
    (consts::eModifierType_Cloth, "ClothModifier"),
    (consts::eModifierType_Collision, "CollisionModifier"),
    (consts::eModifierType_CorrectiveSmooth, "CorrectiveSmoothModifier"),
    (consts::eModifierType_Curve, "CurveModifier"),
    (consts::eModifierType_DataTransfer, "DataTransferModifier"),
    (consts::eModifierType_Decimate, "DecimateModifier"),
    (consts::eModifierType_Displace, "DisplaceModifier"),
    (consts::eModifierType_DynamicPaint, "DynamicPaintModifier"),
    (consts::eModifierType_EdgeSplit, "EdgeSplitModifier"),
    (consts::eModifierType_Explode, "ExplodeModifier"),
    (consts::eModifierType_Fluid, "FluidModifier"),
    (consts::eModifierType_GreasePencilArmature, "GreasePencilArmatureModifier"),
    (consts::eModifierType_GreasePencilArray, "GreasePencilArrayModifier"),
    (consts::eModifierType_GreasePencilBuild, "GreasePencilBuildModifier"),
    (consts::eModifierType_GreasePencilColor, "GreasePencilColorModifier"),
    (consts::eModifierType_GreasePencilDash, "GreasePencilDashModifierData"),
    (consts::eModifierType_GreasePencilEnvelope, "GreasePencilEnvelopeModifier"),
    (consts::eModifierType_GreasePencilHook, "GreasePencilHookModifier"),
    (consts::eModifierType_GreasePencilLattice, "GreasePencilLatticeModifier"),
    (consts::eModifierType_GreasePencilLength, "GreasePencilLengthModifier"),
    (consts::eModifierType_GreasePencilMirror, "GreasePencilMirrorModifier"),
    (consts::eModifierType_GreasePencilMultiply, "GreasePencilMultiplyModifier"),
    (consts::eModifierType_GreasePencilNoise, "GreasePencilNoiseModifier"),
    (consts::eModifierType_GreasePencilOffset, "GreasePencilOffsetModifier"),
    (consts::eModifierType_GreasePencilOpacity, "GreasePencilOpacityModifier"),
    (consts::eModifierType_GreasePencilOutline, "GreasePencilOutlineModifier"),
    (consts::eModifierType_GreasePencilShrinkwrap, "GreasePencilShrinkwrapModifier"),
    (consts::eModifierType_GreasePencilSimplify, "GreasePencilSimplifyModifier"),
    (consts::eModifierType_GreasePencilSmooth, "GreasePencilSmoothModifier"),
    (consts::eModifierType_GreasePencilSubdiv, "GreasePencilSubdivModifier"),
    (consts::eModifierType_GreasePencilTexture, "GreasePencilTextureModifier"),
    (consts::eModifierType_GreasePencilThickness, "GreasePencilThickModifierData"),
    (consts::eModifierType_GreasePencilTime, "GreasePencilTimeModifier"),
    (consts::eModifierType_GreasePencilTint, "GreasePencilTintModifier"),
    (consts::eModifierType_GreasePencilWeightAngle, "GreasePencilWeightAngleModifier"),
    (consts::eModifierType_GreasePencilWeightProximity, "GreasePencilWeightProximityModifier"),
    (consts::eModifierType_Hook, "HookModifier"),
    (consts::eModifierType_LaplacianDeform, "LaplacianDeformModifier"),
    (consts::eModifierType_LaplacianSmooth, "LaplacianSmoothModifier"),
    (consts::eModifierType_Lattice, "LatticeModifier"),
    (consts::eModifierType_GreasePencilLineart, "GreasePencilLineartModifier"),
    (consts::eModifierType_Mask, "MaskModifier"),
    (consts::eModifierType_MeshToVolume, "MeshToVolumeModifier"),
    (consts::eModifierType_MeshCache, "MeshCacheModifier"),
    (consts::eModifierType_MeshDeform, "MeshDeformModifier"),
    (consts::eModifierType_MeshSequenceCache, "MeshSequenceCacheModifier"),
    (consts::eModifierType_Mirror, "MirrorModifier"),
    (consts::eModifierType_Multires, "MultiresModifier"),
    (consts::eModifierType_Nodes, "NodesModifier"),
    (consts::eModifierType_None, "Modifier"),
    (consts::eModifierType_NormalEdit, "NormalEditModifier"),
    (consts::eModifierType_Ocean, "OceanModifier"),
    (consts::eModifierType_ParticleInstance, "ParticleInstanceModifier"),
    (consts::eModifierType_ParticleSystem, "ParticleSystemModifier"),
    (consts::eModifierType_Remesh, "RemeshModifier"),
    (consts::eModifierType_Screw, "ScrewModifier"),
    (consts::eModifierType_ShapeKey, "Modifier"),
    (consts::eModifierType_Shrinkwrap, "ShrinkwrapModifier"),
    (consts::eModifierType_SimpleDeform, "SimpleDeformModifier"),
    (consts::eModifierType_Skin, "SkinModifier"),
    (consts::eModifierType_Smooth, "SmoothModifier"),
    (consts::eModifierType_Softbody, "SoftBodyModifier"),
    (consts::eModifierType_Solidify, "SolidifyModifier"),
    (consts::eModifierType_Subsurf, "SubsurfModifier"),
    (consts::eModifierType_Surface, "SurfaceModifier"),
    (consts::eModifierType_SurfaceDeform, "SurfaceDeformModifier"),
    (consts::eModifierType_Triangulate, "TriangulateModifier"),
    (consts::eModifierType_UVProject, "UVProjectModifier"),
    (consts::eModifierType_UVWarp, "UVWarpModifier"),
    (consts::eModifierType_VolumeDisplace, "VolumeDisplaceModifier"),
    (consts::eModifierType_VolumeToMesh, "VolumeToMeshModifier"),
    (consts::eModifierType_Warp, "WarpModifier"),
    (consts::eModifierType_Wave, "WaveModifier"),
    (consts::eModifierType_WeightedNormal, "WeightedNormalModifier"),
    (consts::eModifierType_WeightVGEdit, "VertexWeightEditModifier"),
    (consts::eModifierType_WeightVGMix, "VertexWeightMixModifier"),
    (consts::eModifierType_WeightVGProximity, "VertexWeightProximityModifier"),
    (consts::eModifierType_Weld, "WeldModifier"),
    (consts::eModifierType_Wireframe, "WireframeModifier"),
];
