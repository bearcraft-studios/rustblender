// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After the callbacks of source/blender/depsgraph/intern/builder/deg_builder_nodes.cc and
// source/blender/blenkernel/intern/object_update.cc (v5.3.1).

//! What each operation does.
//!
//! An operation only ever waits for one lock at a time: where it needs two IDs, it takes what it needs
//! from one before it looks at the other. So operations that depend on each other in a circle can't
//! stop the program.

use super::copy_on_eval::SceneRuntime;
use crate::depsgraph::{Depsgraph, EvalMode};
use crate::mesh_data_update::EvaluatedMesh;
use crate::node::*;
use crate::parts::EvalContext;
use blenkernel::bmain::{IdRef, Main, Place};
use blenkernel::dna_enums::*;
use blenkernel::layer::base_eval_flags;
use blenkernel::object_update::{
    object_eval_parent, object_eval_transform_final, object_sync_to_original, object_to_mat4,
};
use dna::{CorrectiveSmoothModifierData, ModifierData, Object};
use modifiers::dna_modifier_types::eModifierType_CorrectiveSmooth;
use modifiers::modifier::BoundCoords;
use rayon::prelude::*;

impl Depsgraph {
    /// Runs an operation (`OperationNode::evaluate`).
    pub(super) fn evaluate_operation(&self, cx: &EvalContext<'_>, op: u32, node: &OperationNode) {
        let Some(id_node) = self.component(node.owner).map(|c| c.owner) else { return };
        match node.evaluate {
            EvalOp::CreateEvalCopy => {
                // The scene of the graph was copied before the evaluation started.
                if self.id_nodes.get(id_node as usize).is_some_and(|n| n.id != self.scene) {
                    self.update_eval_copy(cx.main, id_node);
                }
            }
            EvalOp::ObjectNodeVisibility => self.eval_object_visibility(id_node),
            EvalOp::ObjectModifiersModeVisibility => self.eval_modifiers_visibility(id_node),
            EvalOp::ObjectBaseFlags { scene, base, from_set } => self.eval_base_flags(id_node, scene, base, from_set),
            EvalOp::ObjectLocalTransform => {
                if let Some(mut e) = self.eval_mut(id_node)
                    && let Some(mat) = e.data.own::<Object>().map(object_to_mat4)
                {
                    e.object.object_to_world = mat;
                }
            }
            EvalOp::ObjectParent(parent) => self.eval_parent(id_node, parent),
            EvalOp::ObjectConstraints => self.parts.rig.object_constraints(cx, id_node),
            EvalOp::ObjectTransformFinal => {
                if let Some(mut e) = self.eval_mut(id_node) {
                    object_eval_transform_final(&mut e.object, self.update_count);
                }
            }
            EvalOp::ObjectShading => {
                if let Some(mut e) = self.eval_mut(id_node) {
                    e.object.last_update_shading = self.update_count;
                }
            }
            EvalOp::ObjectGeometry => self.eval_object_geometry(cx, id_node),
            EvalOp::NodesModifierUserModified(i) => self.eval_nodes_modifier_flag(id_node, op, i),
            EvalOp::Animdata => self.parts.animation.eval_animdata(cx, id_node),
            EvalOp::Driver(i) => self.parts.animation.eval_driver(cx, id_node, i),
            // `BKE_id_eval_properties_copy`: properties of meshes, without the rest.
            EvalOp::PropertiesCopy => {
                let orig = self.id_nodes.get(id_node as usize).and_then(|n| cx.main.id(n.id));
                if let (Some(orig), Some(mut e)) = (orig, self.eval_mut(id_node)) {
                    e.data = orig.data.clone();
                }
            }
            EvalOp::MeshGeometry
            | EvalOp::CurveGeometry
            | EvalOp::LatticeGeometry
            | EvalOp::VolumeGeometry
            | EvalOp::GreasePencilGeometry => self.parts.geometry.data_geometry(cx, id_node, node.evaluate),
            EvalOp::PoseInit
            | EvalOp::PoseInitIk
            | EvalOp::PoseCleanup
            | EvalOp::PoseDone
            | EvalOp::PoseIk(_)
            | EvalOp::PoseSplineIk(_)
            | EvalOp::PoseBone(_)
            | EvalOp::PoseBoneDone(_)
            | EvalOp::PoseBoneConstraints(_)
            | EvalOp::PoseBoneSegments(_) => self.parts.rig.pose(cx, id_node, node.evaluate),
            // Copied at the end, when the originals can be written to.
            EvalOp::ObjectSyncToOriginal => {}
            // Writing to our data makes it one's own first, for one writer at a time.
            EvalOp::DriverUnshare => {}
            // **Waits for** what they work on: simulations and their caches, light linking for engines,
            // images, movie clips, masks, sounds and the sequencer; and for those who look at the time of
            // the last change of materials, lights, worlds and textures.
            EvalOp::ObjectPointCacheReset
            | EvalOp::ObjectLightLinking
            | EvalOp::ObjectSelectUpdate
            | EvalOp::ObjectDataSelectUpdate
            | EvalOp::ImageAnimation
            | EvalOp::World
            | EvalOp::Light
            | EvalOp::Material
            | EvalOp::Texture
            | EvalOp::NodeTreeGeometryPreprocess
            | EvalOp::ViewLayer
            | EvalOp::RigidBodyRebuild
            | EvalOp::RigidBodySimulation
            | EvalOp::RigidBodySyncTransforms
            | EvalOp::ParticleSystemInit
            | EvalOp::ParticleSettingsReset
            | EvalOp::CacheFile
            | EvalOp::MaskAnimation
            | EvalOp::MaskUpdate
            | EvalOp::MovieClip
            | EvalOp::Sound
            | EvalOp::AudioVolume
            | EvalOp::SequencerStrips => {}
            EvalOp::Noop | EvalOp::Nothing => {}
        }
    }

    /// `BKE_object_eval_parent`.
    fn eval_parent(&self, id_node: u32, parent: IdRef) {
        let Some((data, mut runtime)) = self.eval(id_node).map(|e| (e.data.clone(), e.object.clone())) else { return };
        let Some(ob) = data.own::<Object>() else { return };
        {
            let Some(par) = self.evaluated(parent) else { return };
            let Some(par_ob) = par.data.own::<Object>() else { return };
            object_eval_parent(ob, &mut runtime, par_ob, &par.object);
        }
        if let Some(mut e) = self.eval_mut(id_node) {
            e.object.object_to_world = runtime.object_to_world;
            e.object.parent_display_origin = runtime.parent_display_origin;
        }
    }

    /// `BKE_object_eval_eval_base_flags`: how the view layer shows the object.
    fn eval_base_flags(&self, id_node: u32, scene: IdRef, base: u32, from_set: bool) {
        let Some(mut base) = self
            .evaluated(scene)
            .and_then(|s| s.runtime.as_ref()?.downcast_ref::<SceneRuntime>()?.bases.get(base as usize).copied())
        else {
            return;
        };
        let Some(mut e) = self.eval_mut(id_node) else { return };
        // Set base flags based on collection and object restriction.
        let visibility = e.data.own::<Object>().map_or(0, |ob| ob.visibility_flag);
        base_eval_flags(&mut base, visibility);
        // For render, compute base visibility again since BKE_base_eval_flags assumed viewport visibility.
        if self.mode == EvalMode::Render {
            if base.flag & BASE_ENABLED_RENDER != 0 {
                base.flag |= BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT;
            } else {
                base.flag &= !BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT;
            }
        }
        // Copy flags and settings from base.
        if from_set {
            base.flag |= BASE_FROM_SET;
            base.flag &= !(BASE_SELECTED | BASE_SELECTABLE);
        }
        e.object.base_flag = base.flag;
        e.object.base_local_view_bits = base.local_view_bits;
        e.object.local_collections_bits = base.local_collections_bits;
    }

    /// `BKE_object_eval_uber_data`.
    fn eval_object_geometry(&self, cx: &EvalContext<'_>, id_node: u32) {
        let Some(node) = self.id_nodes.get(id_node as usize) else { return };
        let data = cx.main.own::<Object>(node.id).and_then(|ob| cx.main.find(ob.data));
        let geometry = {
            let Some(ob) = self.eval(id_node) else { return };
            // The data isn't written to any more: whoever needs it waits for it, not the other way round.
            let data = data.and_then(|d| self.evaluated(d));
            self.parts.geometry.object_geometry(cx, &ob, data.as_deref())
        };
        if let Some(mut e) = self.eval_mut(id_node) {
            e.object.data_eval = geometry;
            e.object.last_update_geometry = self.update_count;
        }
    }

    /// Tells a nodes modifier whether the user changed something it depends on
    /// (`eModifierFlag_UserModified`).
    fn eval_nodes_modifier_flag(&self, id_node: u32, op: u32, index: u32) {
        /// `eModifierFlag_UserModified`.
        const USER_MODIFIED: i16 = 1 << 3;
        let is_user_modified = self.op_flag(op) & op_flag::USER_MODIFIED != 0;
        let Some(mut e) = self.eval_mut(id_node) else { return };
        let found = e.data.own::<Object>().and_then(|ob| {
            let (at, md) = e.data.list::<ModifierData>(ob.modifiers).nth(index as usize)?;
            Some((at, md.flag))
        });
        let Some((at, flag)) = found else { return };
        let new = if is_user_modified { flag | USER_MODIFIED } else { flag & !USER_MODIFIED };
        if new != flag {
            e.data.write(Place::new(at, std::mem::offset_of!(ModifierData, flag)), &new);
        }
    }

    /// What the active graph found out, for the originals: objects' transforms and flags
    /// (`BKE_object_sync_to_original`), and the values of animation. `ran` holds the operations that were
    /// to run; those still flagged didn't.
    pub(super) fn write_back(&self, main: &mut Main, ran: &[u32]) {
        let mut objects: Vec<(usize, u32)> = Vec::new();
        let mut animated: Vec<u32> = Vec::new();
        let mut based: Vec<u32> = Vec::new();
        let mut bound: Vec<(IdRef, BoundCoords)> = Vec::new();
        for op in ran.iter().filter(|op| self.op_flag(**op) & op_flag::NEEDS_UPDATE == 0) {
            let (Some(o), Some(node)) = (self.operation(*op), self.id_node_of(*op)) else { continue };
            match o.evaluate {
                EvalOp::ObjectSyncToOriginal => {
                    if let Some(n) = self.id_nodes.get(node as usize) {
                        objects.push((n.id.0 as usize, node));
                    }
                }
                // Objects that others brought into the graph have no base there to say anything of.
                EvalOp::ObjectBaseFlags { scene, .. } if scene == self.scene => based.push(node),
                EvalOp::Animdata | EvalOp::Driver(_) => animated.push(node),
                EvalOp::ObjectGeometry => {
                    if let (Some(n), Some(e)) = (self.id_nodes.get(node as usize), self.eval(node))
                        && let Some(mesh) = EvaluatedMesh::of(e.object.data_eval.as_ref())
                    {
                        bound.extend(mesh.bound.iter().map(|b| (n.id, b.clone())));
                    }
                }
                _ => {}
            }
        }
        for (id, bound) in bound {
            corrective_smooth_bind_to_original(main, id, &bound);
        }
        objects.sort_unstable();
        // `base_orig->flag = base->flag`: what can't be selected isn't any more.
        let flags: Vec<(IdRef, i32)> = based
            .iter()
            .filter_map(|n| Some((self.id_nodes.get(*n as usize)?.id, self.eval(*n)?.object.base_flag)))
            .collect();
        let sync = |slot: &mut Option<blenkernel::bmain::Id>, node: u32| {
            if let (Some(id), Some(e)) = (slot, self.eval(node)) {
                object_sync_to_original(&e.object, id.runtime.get_or_insert_with(Box::default));
            }
        };
        if objects.len() > 2048 {
            // The places are sorted: each piece of the Main's list has its part of them.
            let size = 1024;
            main.all_ids_mut().par_chunks_mut(size).enumerate().for_each(|(i, ids)| {
                let from = objects.partition_point(|(at, _)| *at < i * size);
                for (at, node) in objects.iter().skip(from).take_while(|(at, _)| *at < (i + 1) * size) {
                    if let Some(slot) = ids.get_mut(at - i * size) {
                        sync(slot, *node);
                    }
                }
            });
        } else {
            for (at, node) in &objects {
                if let Some(slot) = main.all_ids_mut().get_mut(*at) {
                    sync(slot, *node);
                }
            }
        }
        if !flags.is_empty() {
            self.write_back_base_flags(main, &flags);
        }
        animated.sort_unstable();
        animated.dedup();
        for node in animated {
            let (Some(n), Some(e)) = (self.id_nodes.get(node as usize), self.eval(node)) else { continue };
            self.parts.animation.write_back(&e, main, n.id);
        }
    }

    /// The flags of the original bases, as far as they differ.
    fn write_back_base_flags(&self, main: &Main, flags: &[(IdRef, i32)]) {
        let bases = main.layer_bases(self.scene, self.view_layer);
        let wanted: rustc_hash::FxHashMap<IdRef, i32> = flags.iter().copied().collect();
        let is_other = |b: &blenkernel::layer::Base| wanted.get(&b.object).is_some_and(|f| *f != b.flag);
        if !bases.bases.iter().any(is_other) {
            return;
        }
        drop(bases);
        main.modify_layer_bases(self.scene, self.view_layer, |l| {
            for b in &mut l.bases {
                if let Some(flag) = wanted.get(&b.object) {
                    b.flag = *flag;
                }
            }
        });
    }
}

/// `correctivesmooth_modifier_do`: copies bound data to the original modifier, if it still asks for a bind.
fn corrective_smooth_bind_to_original(main: &mut Main, id: IdRef, (uid, coords): &BoundCoords) {
    let wanted = main.id(id).and_then(|i| {
        let modifiers = i.data.own::<Object>()?.modifiers;
        let mut all = i.data.list::<ModifierData>(modifiers);
        let (at, _) = all.find(|(_, md)| md.persistent_uid == *uid && md.r#type == eModifierType_CorrectiveSmooth)?;
        i.data.one::<CorrectiveSmoothModifierData>(at).filter(|md| md.bind_coords_num == u32::MAX).map(|_| at)
    });
    let Some(at) = wanted else { return };
    // Plain floats, as `BLO_write_float3_array` has them.
    let bind_coords = main.alloc_bytes(id, 0, bytemuck::cast_slice(coords));
    main.edit(id, |data| {
        data.modify::<CorrectiveSmoothModifierData>(at, |md| {
            md.bind_coords = bind_coords;
            md.bind_coords_num = u32::try_from(coords.len()).unwrap_or(0);
        })
    });
}
