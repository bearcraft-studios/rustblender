// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from BKE_main_id_refcount_recompute (source/blender/blenkernel/intern/lib_id.cc), with what
// the `foreach_id` callbacks of all kinds of IDs, editors, modifiers and constraints and
// BKE_library_foreach_ID_link (lib_query.cc) say about their pointers, v5.3.1.

//! How many users each ID has.
//!
//! The original has a callback for every kind of data, which names its pointers to IDs and whether
//! each counts as a user. Here the SDNA names the pointers, and [`USERS`] and [`REAL_USER`] say which
//! count; all data of an ID is in its blocks, so there is no way from one to the next to follow.

use crate::callbacks::Res;
use crate::data::{DataPtr, FileData, RnaData};
use crate::path::ID_PLURALS;
use dna::{DnaStruct, ID, IDProperty, NodesModifierData, Ptr};
use rustc_hash::{FxHashMap, FxHashSet};
use std::sync::OnceLock;

/// `ID_FLAG_FAKEUSER`.
const ID_FLAG_FAKEUSER: i16 = 1 << 9;
/// `IDP_ID`.
const IDP_ID: u8 = 7;

/// The pointers that are users (`IDWALK_CB_USER`), by the names files have for them.
#[rustfmt::skip]
const USERS: &[&str] = &[
    "AnimData.action", "AnimData.tmpact", "ArrayGpencilModifierData.material", "BooleanModifierData.collection",
    "Brush.paint_curve", "BrushGpencilSettings.material", "BrushGpencilSettings.material_alt",
    "BuildGpencilModifierData.material", "Camera.custom_shader", "CameraBGImage.clip", "CameraBGImage.ima",
    "CollectionChild.collection", "GroupObject.ob", "ColorGpencilModifierData.material",
    "CompositorEffectVars.node_group", "Curve.key", "Curve.vfont", "Curve.vfontb", "Curve.vfontbi", "Curve.vfonti",
    "DashGpencilModifierData.material", "DisplaceModifierData.texture", "DynamicPaintSurface.init_texture",
    "EffectorWeights.group", "EnvelopeGpencilModifierData.material", "FluidFlowSettings.noise_texture",
    "FreestyleLineSet.group", "FreestyleLineSet.linestyle", "GreasePencilDrawingReference.id_reference",
    "GreasePencilLayer.parent", "GreasePencilLineartModifierData.target_material",
    "GreasePencilModifierInfluenceData.material", "GreasePencilOutlineModifierData.outline_material",
    "HookGpencilModifierData.material", "IDOverrideLibrary.reference", "ImagePaintSettings.canvas",
    "ImagePaintSettings.clone", "ImagePaintSettings.stencil", "Lattice.key", "LatticeGpencilModifierData.material",
    "LengthGpencilModifierData.material", "LightLinking.blocker_collection", "LightLinking.receiver_collection",
    "LineartGpencilModifierData.target_material", "MTex.tex", "MappingInfoModifierData.texture", "MaskParent.id",
    "MaterialGPencilStyle.ima", "MaterialGPencilStyle.sima", "Mesh.key", "MeshSeqCacheModifierData.cache_file",
    "MirrorGpencilModifierData.material", "MovieClip.gpd", "MovieTrackingPlaneTrack.image", "MovieTrackingTrack.gpd",
    "MultiplyGpencilModifierData.material", "NlaStrip.act", "NodesModifierData.node_group",
    "NodesModifierDataBlock.id", "NoiseGpencilModifierData.material", "Object.data", "Object.dup_group",
    "OffsetGpencilModifierData.material", "OpacityGpencilModifierData.material",
    "OutlineGpencilModifierData.material", "OutlineGpencilModifierData.outline_material", "Paint.palette",
    "PartDeflect.tex", "ParticleSettings.dup_group", "ParticleSystem.part", "RigidBodyWorld.constraints",
    "RigidBodyWorld.group", "Scene.clip", "Scene.compositing_node_group", "Scene.gpd", "Scene.world",
    "SceneCompositorEffect.node_group", "Sequence.clip", "Sequence.mask", "Sequence.sound",
    "SequenceModifierData.mask_id", "SequencerCompositorModifierData.node_group",
    "ShrinkwrapGpencilModifierData.material", "SimplifyGpencilModifierData.material",
    "SmoothGpencilModifierData.material", "SpaceImage.gpd", "SpaceSeq.gpd", "Speaker.sound",
    "SubdivGpencilModifierData.material", "Tex.ima", "TextVars.text_font", "TextureGpencilModifierData.material",
    "ThickGpencilModifierData.material", "TimeGpencilModifierData.material", "TintGpencilModifierData.material",
    "ViewLayer.mat_override", "ViewLayer.world_override", "VolumeDisplaceModifierData.texture",
    "VolumeDisplaceModifierData.texture_map_object", "WarpModifierData.texture", "WaveModifierData.texture",
    "WeightAngleGpencilModifierData.material", "WeightProxGpencilModifierData.material",
    "WeightVGEditModifierData.mask_texture", "WeightVGMixModifierData.mask_texture",
    "WeightVGProximityModifierData.mask_texture", "WorkSpaceInstanceHook.active", "WorkSpaceLayout.screen",
    "bActionConstraint.act", "bCameraSolverConstraint.clip", "bFollowTrackConstraint.clip", "bNode.id",
    "bNodeSocketValueCollection.value", "bNodeSocketValueFont.value", "bNodeSocketValueImage.value",
    "bNodeSocketValueMask.value", "bNodeSocketValueMaterial.value", "bNodeSocketValueObject.value",
    "bNodeSocketValueScene.value", "bNodeSocketValueSound.value", "bNodeSocketValueText.value",
    "bNodeSocketValueTexture.value", "bNodeTree.gpd", "bPoseChannel.custom", "bTransformCacheConstraint.cache_file",
];

/// The pointers that see to it that there is one user (`IDWALK_CB_USER_ONE`).
#[rustfmt::skip]
const REAL_USER: &[&str] = &[
    "MaskSpaceInfo.mask", "SpaceClip.clip", "SpaceImage.image", "SpaceNode.geometry_nodes_tool_tree",
    "SpaceNode.nodetree", "SpaceText.text", "XrSessionSettings.base_pose_object", "bNodeTreePath.nodetree",
    "wmWindow.scene",
];

/// Arrays of users, and how many there are.
const ARRAYS: &[(&str, &str)] = &[
    ("Curve.mat", "totcol"),
    ("Curves.mat", "totcol"),
    ("GreasePencil.material_array", "material_array_size"),
    ("Mesh.mat", "totcol"),
    ("MetaBall.mat", "totcol"),
    ("Object.mat", "totcol"),
    ("PointCloud.mat", "totcol"),
    ("Volume.mat", "totcol"),
    ("bGPdata.mat", "totcol"),
];

/// What a pointer in a struct is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Use {
    User,
    RealUser,
    /// To an array of users: where the struct has its length, and in how many bytes.
    Array(usize, usize),
}

/// The pointers to users in a struct and in those that are part of it, by their offsets.
fn collect(sdna: &makesdna::Sdna, st: &makesdna::Struct, base: usize, out: &mut Vec<(usize, Use)>) {
    for m in &st.members {
        let name = format!("{}.{}", st.name, m.name);
        for i in 0..m.array_len {
            let at = base + m.offset + i * m.elem_size;
            if !m.is_pointer {
                if let Some(inner) = sdna.struct_for_type(m.type_index) {
                    collect(sdna, inner, at, out);
                }
            } else if USERS.contains(&&*name) {
                out.push((at, Use::User));
            } else if REAL_USER.contains(&&*name) {
                out.push((at, Use::RealUser));
            } else if let Some((_, n)) = ARRAYS.iter().find(|a| a.0 == name)
                && let Some(n) = st.members.iter().find(|m| m.name == *n)
            {
                out.push((at, Use::Array(base + n.offset, n.size)));
            }
        }
    }
}

/// [`collect`] for every struct of the SDNA, by its index.
fn uses(sdna_index: usize) -> &'static [(usize, Use)] {
    static USES: OnceLock<Vec<Vec<(usize, Use)>>> = OnceLock::new();
    let all = USES.get_or_init(|| {
        let Some(sdna) = dna::current() else { return Vec::new() };
        let of = |st| {
            let mut out = Vec::new();
            collect(sdna, st, 0, &mut out);
            out
        };
        sdna.structs.iter().map(of).collect()
    });
    all.get(sdna_index).map_or(&[], Vec::as_slice)
}

fn pointer(bytes: &[u8], at: usize) -> Ptr {
    bytes.get(at..at + 8).map_or(Ptr::NULL, |p| Ptr(bytemuck::pod_read_unaligned(p)))
}

/// The custom properties of Geometry Nodes modifiers that are written a second time for older versions
/// (`NodesModifierData::settings_legacy`): reading frees them.
fn legacy_properties(main: &dyn RnaData, blocks: &[DataPtr]) -> FxHashSet<Ptr> {
    let mut out = FxHashSet::default();
    for at in blocks.iter().filter(|b| main.sdna_index(**b) == NodesModifierData::SDNA_INDEX) {
        let Ok(m) = main.dna::<NodesModifierData>(*at) else { continue };
        let mut todo = vec![m.settings_legacy.properties];
        while let Some(p) = todo.pop() {
            // Without the new ones they are what is made from them.
            let has_new = !m.modifier.system_properties.is_null();
            let Some(at) = main.find(*at, p).filter(|_| has_new && !p.is_null() && out.insert(p)) else { continue };
            if let Ok(p) = main.dna::<IDProperty>(at) {
                todo.extend([p.next, p.data.group.first_]);
            }
        }
    }
    out
}

/// The IDs a block's data uses.
fn used_by(main: &dyn RnaData, block: DataPtr, f: &mut impl FnMut(Ptr, Use)) {
    let index = main.sdna_index(block);
    let uses = uses(index);
    // The first struct is what raw data is given: it says nothing about it.
    if index == 0 || (uses.is_empty() && index != IDProperty::SDNA_INDEX) {
        return;
    }
    let (Some(bytes), Some(size)) = (main.bytes(block), dna::current().and_then(|s| s.structs.get(index))) else {
        return;
    };
    for (n, item) in bytes.chunks_exact(size.size.max(1)).enumerate() {
        if index == IDProperty::SDNA_INDEX {
            let kind = std::mem::offset_of!(IDProperty, r#type);
            let data = std::mem::offset_of!(IDProperty, data) + std::mem::offset_of!(dna::IDPropertyData, pointer);
            if item.get(kind) == Some(&IDP_ID) {
                f(pointer(item, data), Use::User);
            }
        }
        for &(at, how) in uses {
            let p = pointer(item, at);
            let Use::Array(count, width) = how else {
                f(p, how);
                continue;
            };
            let count = match item.get(count..count + width) {
                Some(&[a, b]) => i32::from(i16::from_ne_bytes([a, b])),
                Some(&[a, b, c, d]) => i32::from_ne_bytes([a, b, c, d]),
                _ => 0,
            };
            let from = block.offset(n * size.size + at);
            let array = main.find(from, p).filter(|_| !p.is_null()).and_then(|a| main.bytes(a));
            for i in 0..count.max(0) as usize {
                f(array.map_or(Ptr::NULL, |a| pointer(a, i * 8)), Use::User);
            }
        }
    }
}

/// `BKE_main_id_refcount_recompute`, of all IDs.
pub fn main_id_refcount_recompute(main: &mut FileData) -> Res<()> {
    let ids: Vec<([u8; 2], DataPtr)> =
        ID_PLURALS.iter().flat_map(|(code, _)| main.ids(**code).into_iter().map(|id| (**code, id))).collect();
    let mut counts: FxHashMap<Ptr, i32> = FxHashMap::default();
    let mut real: FxHashSet<Ptr> = FxHashSet::default();
    for (code, id) in &ids {
        // These always have a user.
        if matches!(code, b"SC" | b"WM" | b"WS") {
            real.insert(id.addr);
        }
        let blocks = main.blocks_of(*id);
        let legacy = legacy_properties(main, &blocks);
        for block in blocks.into_iter().filter(|b| !legacy.contains(&b.addr)) {
            used_by(main, block, &mut |to, how| match how {
                Use::RealUser => {
                    real.insert(to);
                }
                _ => *counts.entry(to).or_default() += 1,
            });
        }
    }
    for (_, id) in ids {
        let users = counts.get(&id.addr).copied().unwrap_or(0).max(i32::from(real.contains(&id.addr)));
        let main: &mut dyn RnaData = main;
        let i = main.dna_mut::<ID>(id)?;
        i.us = i32::from(i.flag & ID_FLAG_FAKEUSER != 0) + users;
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// The pointers that aren't users: `IDWALK_CB_NOP`, those to where something belongs, embedded IDs,
    /// what only old files have, and what no `foreach_id` names.
    #[rustfmt::skip]
    const NO_USERS: &[&str] = &[
        "ArmatureGpencilModifierData.object", "ArmatureModifierData.object", "ArrayGpencilModifierData.object",
        "ArrayModifierData.curve_ob", "ArrayModifierData.end_cap", "ArrayModifierData.offset_ob",
        "ArrayModifierData.start_cap", "BakeData.cage_object", "Base.object", "BoidParticle.ground",
        "BoidRuleFollowLeader.ob", "BoidRuleGoalAvoid.ob", "BooleanModifierData.object",
        "BuildGpencilModifierData.object", "Camera.dof_ob", "CameraDOFSettings.focus_object", "CastModifierData.object",
        "ClothCollSettings.group", "Group.owner_id", "Curve.bevobj", "Curve.curve_eval", "Curve.taperobj",
        "Curve.textoncurve", "CurveModifierData.object", "Curves.surface", "DataTransferModifierData.ob_source",
        "DisplaceModifierData.map_object", "DriverTarget.id", "DynamicPaintSurface.brush_group",
        "EvaluateClosureNodeViewerPathElem.source_node_tree", "FileGlobal.curscene", "FileGlobal.curscreen",
        "FileSelectParams.rename_id", "FluidDomainSettings.effector_group", "FluidDomainSettings.fluid_group",
        "FluidDomainSettings.force_group", "FluidDomainSettings.guiding_parent", "FluidEffectorSettings.mesh",
        "FluidFlowSettings.mesh", "FreestyleLineStyle.nodetree", "FreestyleModuleConfig.script",
        "GP_Sculpt_Guide.reference_object", "GreasePencilArmatureModifierData.object",
        "GreasePencilArrayModifierData.object", "GreasePencilBuildModifierData.object",
        "GreasePencilHookModifierData.object", "GreasePencilLatticeModifierData.object",
        "GreasePencilLineartModifierData.light_contour_object", "GreasePencilLineartModifierData.source_camera",
        "GreasePencilLineartModifierData.source_collection", "GreasePencilLineartModifierData.source_object",
        "GreasePencilMirrorModifierData.object", "GreasePencilOutlineModifierData.object",
        "GreasePencilShrinkwrapModifierData.aux_target", "GreasePencilShrinkwrapModifierData.target",
        "GreasePencilTintModifierData.object", "GreasePencilWeightProximityModifierData.object",
        "HookGpencilModifierData.object", "HookModifierData.object", "IDOverrideLibrary.hierarchy_root",
        "IDOverrideLibraryPropertyOperation.subitem_local_id", "IDOverrideLibraryPropertyOperation.subitem_reference_id",
        "IDViewerPathElem.id", "ImageUser.scene", "KS_Path.id", "Key.from", "Lamp.nodetree",
        "LatticeGpencilModifierData.object", "LatticeModifierData.object", "LayerCollection.collection",
        "Library.archive_parent_library", "LightProbe.visibility_grp", "LineStyleAlphaModifier_DistanceFromObject.target",
        "LineStyleColorModifier_DistanceFromObject.target", "LineStyleThicknessModifier_DistanceFromObject.target",
        "LineartGpencilModifierData.light_contour_object", "LineartGpencilModifierData.source_camera",
        "LineartGpencilModifierData.source_collection", "LineartGpencilModifierData.source_object", "MTex.object",
        "MappingInfoModifierData.map_object", "MaskModifierData.ob_arm", "Material.nodetree", "Mesh.texcomesh",
        "MeshDeformModifierData.object", "MeshToVolumeModifierData.object", "MirrorGpencilModifierData.object",
        "MirrorModifierData.mirror_ob", "NormalEditModifierData.target", "ObHook.parent", "Object.gpd", "Object.parent",
        "Object.poselib", "Object.proxy", "Object.proxy_from", "Object.proxy_group", "Object.track",
        "OutlineGpencilModifierData.object", "Paint.brush", "PaintModeSettings.canvas_image", "PartDeflect.f_source",
        "PartEff.group", "ParticleDupliWeight.ob", "ParticleEditSettings.object", "ParticleEditSettings.scene",
        "ParticleEditSettings.shape_object", "ParticleInstanceModifierData.ob", "ParticleSettings.bb_ob",
        "ParticleSettings.collision_group", "ParticleSettings.dup_ob", "ParticleSettings.force_group",
        "ParticleSystem.hair_in_mesh", "ParticleSystem.hair_out_mesh", "ParticleSystem.parent",
        "ParticleSystem.target_ob", "ParticleSystemModifierData.mesh_final", "ParticleSystemModifierData.mesh_original",
        "ParticleTarget.ob", "RigidBodyCon.ob1", "RigidBodyCon.ob2", "Scene.camera", "Scene.master_collection",
        "Scene.nodetree", "Scene.set", "SceneRenderLayer.mat_override", "SceneRenderLayer.world_override", "ScrArea.full",
        "ScrewModifierData.ob_axis", "Sculpt.gravity_object", "Sequence.scene", "Sequence.scene_camera",
        "ShadowShaderFxData.object", "ShrinkwrapGpencilModifierData.aux_target", "ShrinkwrapGpencilModifierData.target",
        "ShrinkwrapModifierData.auxTarget", "ShrinkwrapModifierData.target", "SimpleDeformModifierData.origin",
        "SoftBody.collision_group", "SpaceAction.action", "SpaceButs.pinid", "SpaceNode.edittree", "SpaceNode.from",
        "SpaceNode.gpd", "SpaceNode.id", "SpaceScript.script", "SurfaceDeformModifierData.target",
        "SurfaceModifierData_Runtime.mesh", "SwirlShaderFxData.object", "Tex.nodetree", "TexMapping.ob",
        "TexPaintSlot.ima", "TimeMarker.camera", "TintGpencilModifierData.object", "ToolSettings.anim_mirror_object",
        "ToolSettings.anim_relative_object", "TreeStoreElem.id", "UVProjectModifierData.projectors",
        "UVWarpModifierData.object_dst", "UVWarpModifierData.object_src", "View3D.camera", "View3D.gpd",
        "View3D.ob_centre", "VolumeToMeshModifierData.object", "WarpModifierData.map_object",
        "WarpModifierData.object_from", "WarpModifierData.object_to", "WaveModifierData.map_object",
        "WaveModifierData.objectcenter", "WeightProxGpencilModifierData.object",
        "WeightVGEditModifierData.mask_tex_map_obj", "WeightVGMixModifierData.mask_tex_map_obj",
        "WeightVGProximityModifierData.mask_tex_map_obj", "WeightVGProximityModifierData.proximity_ob_target",
        "WorkSpace.pin_scene", "WorkSpace.sequencer_scene", "WorkSpaceInstanceHook.temp_workspace_store",
        "World.nodetree", "bActionConstraint.tar", "bActionModifier.ob", "bActionStrip.act", "bActionStrip.object",
        "bChildOfConstraint.tar", "bClampToConstraint.tar", "bConstraint.space_object", "bConstraintTarget.tar",
        "bDampTrackConstraint.tar", "bDistLimitConstraint.tar", "bDopeSheet.filter_grp", "bDopeSheet.source",
        "bFollowPathConstraint.tar", "bFollowTrackConstraint.camera", "bFollowTrackConstraint.depth_ob",
        "bGPDlayer.parent", "bGeometryAttributeConstraint.target", "bKinematicConstraint.poletar",
        "bKinematicConstraint.tar", "bLocateLikeConstraint.tar", "bLockTrackConstraint.tar", "bMinMaxConstraint.tar",
        "bNodeTree.owner_id", "bObjectSolverConstraint.camera", "bObjectSolverConstraint.clip", "bPivotConstraint.tar",
        "bRigidBodyJointConstraint.child", "bRigidBodyJointConstraint.tar",
        "bRotateLikeConstraint.tar", "Screen.scene", "bShrinkwrapConstraint.target", "bSizeLikeConstraint.tar",
        "bSplineIKConstraint.tar", "bStretchToConstraint.tar", "bTrackToConstraint.tar", "bTransLikeConstraint.tar",
        "bTransformConstraint.tar", "wmWindow.new_scene", "wmWindow.screen", "wmWindow.unpinned_scene",
    ];

    /// Every pointer to an ID there is in the SDNA is in one of the lists, and nothing else is.
    #[test]
    fn every_pointer_to_an_id_is_decided() {
        let sdna = dna::current().unwrap();
        let is_id = |t: usize| {
            let id = |m: &makesdna::Member| m.name == "id" && !m.is_pointer && sdna.type_name(m.type_index) == "ID";
            sdna.struct_for_type(t).is_some_and(|s| s.name == "ID" || s.members.first().is_some_and(id))
        };
        let mut there = BTreeSet::new();
        for st in sdna.structs.iter().filter(|s| s.name != "ID") {
            for m in st.members.iter().filter(|m| m.is_pointer && is_id(m.type_index)) {
                there.insert(format!("{}.{}", st.name, m.name));
            }
        }
        let arrays = ARRAYS.iter().map(|a| a.0).chain(["RigidBodyWorld.objects"]);
        let listed: Vec<String> =
            [USERS, REAL_USER, NO_USERS].concat().into_iter().chain(arrays).map(str::to_owned).collect();
        let once: BTreeSet<String> = listed.iter().cloned().collect();
        assert_eq!(once.len(), listed.len(), "one is listed twice");
        let undecided: Vec<_> = there.difference(&once).collect();
        let unknown: Vec<_> = once.difference(&there).collect();
        assert!(undecided.is_empty() && unknown.is_empty(), "undecided {undecided:?}, not in the SDNA {unknown:?}");
        for (array, count) in ARRAYS {
            let (st, _) = array.split_once('.').unwrap();
            let st = sdna.structs.iter().find(|s| s.name == st).unwrap();
            assert!(st.members.iter().any(|m| m.name == *count), "{array} has no {count}");
        }
        println!("{} pointers to IDs decided", there.len());
    }
}
