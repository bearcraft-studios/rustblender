// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/depsgraph/intern/builder/deg_builder_nodes.cc (v5.3.1).

//! The nodes: for every ID the view layer needs, its components and operations.

use super::anim_data::{anim_data, nlatrack_is_enabled};
use super::rna::{affects_parameters_node, driver_target};
use super::rna_paths::{self, rna_id_pointer};
use super::{Base_, BuiltMap, Cache, Pipeline, eval_copy_is_needed, foreach_id, lookup, relations_drivers, tag};
use crate::UpdateSource;
use crate::depsgraph::{Depsgraph, EvalId};
use crate::idprop::idprop_ids;
use crate::node::*;
use crate::parts::{RnaPointer, RnaType};
use blenkernel::bmain::{IdData, IdRef, Main};
use blenkernel::collection::collection_object_cache;
use blenkernel::dna_enums::*;
use dna::{ListBase, Ptr, str_of};
use rustc_hash::{FxHashMap, FxHashSet};
use std::ops::{Deref, DerefMut};

/// Where an operation is, for finding it again in the next graph.
struct SavedOperation {
    id: IdRef,
    session_uid: u32,
    kind: NodeType,
    component: String,
    opcode: OperationCode,
    name: String,
    name_tag: i32,
}

/// `IDInfo`: what is kept of an ID of the graph before.
struct IdInfo {
    eval: Option<EvalId>,
    previously_visible_components_mask: u64,
    previous_eval_flags: u32,
    previous_customdata_masks: CustomDataMasks,
    recalc: u32,
}

/// `DepsgraphNodeBuilder`.
pub(super) struct NodeBuilder<'b> {
    pub(super) base: Base_<'b>,
    is_parent_collection_visible: bool,
    infos: FxHashMap<u32, IdInfo>,
    saved_entry_tags: Vec<SavedOperation>,
    needs_update: Vec<SavedOperation>,
}

impl<'b> Deref for NodeBuilder<'b> {
    type Target = Base_<'b>;
    fn deref(&self) -> &Base_<'b> {
        &self.base
    }
}

impl DerefMut for NodeBuilder<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.base
    }
}

/// `AbstractBuilderPipeline::build_step_nodes`.
pub(super) fn build(
    main: &mut Main,
    graph: &mut Depsgraph,
    cache: &mut Cache,
    pipeline: &Pipeline,
    filter: Option<&FxHashSet<IdRef>>,
) {
    let (scene, view_layer) = (graph.scene, graph.view_layer);
    graph.has_animated_visibility = false;
    let mut b = NodeBuilder {
        base: Base_ { main, graph, cache, pipeline, filter, built: BuiltMap::default(), scene: None },
        is_parent_collection_visible: true,
        infos: FxHashMap::default(),
        saved_entry_tags: Vec::new(),
        needs_update: Vec::new(),
    };
    b.begin_build();
    match pipeline {
        Pipeline::Render => b.build_scene_render(scene, view_layer),
        _ => b.build_view_layer(scene, view_layer, LinkedState::Directly),
    }
    match pipeline {
        Pipeline::FromIds(ids) => ids.iter().for_each(|id| b.build_id(*id, true)),
        Pipeline::FromCollection(_) => filter.into_iter().flatten().for_each(|id| b.build_id(*id, true)),
        _ => {}
    }
    let NodeBuilder { saved_entry_tags, needs_update, infos, .. } = b;
    end_build(main, graph, &saved_entry_tags, &needs_update, &infos);
}

/// `end_build`: what was tagged stays so, and IDs that use others that came or went are copied
/// again.
fn end_build(
    main: &mut Main,
    graph: &mut Depsgraph,
    saved_entry_tags: &[SavedOperation],
    needs_update: &[SavedOperation],
    infos: &FxHashMap<u32, IdInfo>,
) {
    let find = |graph: &Depsgraph, s: &SavedOperation| {
        let node = graph.find_id_node(s.id)?;
        graph.id_nodes.get(node as usize).filter(|n| n.session_uid == s.session_uid)?;
        graph.find_operation(graph.find_component(node, s.kind, &s.component)?, s.opcode, &s.name, s.name_tag)
    };
    // `tag_previously_tagged_nodes`: entry tags were set by the user.
    for s in saved_entry_tags {
        if let Some(op) = find(graph, s) {
            graph.operation_tag_update(op, UpdateSource::UserEdit);
        }
    }
    for s in needs_update {
        if let Some(op) = find(graph, s) {
            graph.set_needs_update(op, 0);
        }
    }
    // `update_invalid_cow_pointers`: our copies have no pointers to evaluated IDs, but an ID that is
    // used and came into the graph or left it is a change of what uses it.
    if infos.is_empty() {
        return;
    }
    let mut changed: FxHashSet<Ptr> = FxHashSet::default();
    for node in &graph.id_nodes {
        if eval_copy_is_needed(node.code)
            && !infos.contains_key(&node.session_uid)
            && let Some(id) = main.id(node.id)
        {
            changed.insert(id.data.addr);
        }
    }
    // Those that are left over of the old graph.
    changed.extend(infos.values().filter_map(|i| i.eval.as_ref()).map(|e| e.data.addr));
    if changed.is_empty() {
        return;
    }
    let mut tags = Vec::new();
    for (i, node) in graph.id_nodes.iter().enumerate() {
        // Embedded IDs are their owners' to look after.
        if node.recalc & ID_RECALC_SYNC_TO_EVAL != 0 || main.id(node.id).is_none_or(|id| id.owner.is_some()) {
            continue;
        }
        let Some(eval) = graph.eval(i as u32).filter(|e| e.is_expanded && eval_copy_is_needed(node.code)) else {
            continue;
        };
        if foreach_id::any_id_pointer(&eval.data, &changed) {
            tags.push(node.id);
        }
    }
    for id in tags {
        graph.id_tag_update(main, id, ID_RECALC_SYNC_TO_EVAL, UpdateSource::Relations);
    }
}

impl NodeBuilder<'_> {
    /// `begin_build`: keeps what can be used again and empties the graph.
    fn begin_build(&mut self) {
        let graph = &*self.base.graph;
        let save = |op: u32| {
            let o = graph.operation(op)?;
            let c = graph.component(o.owner)?;
            let node = graph.id_nodes.get(c.owner as usize)?;
            Some(SavedOperation {
                id: node.id,
                session_uid: node.session_uid,
                kind: c.kind,
                component: graph.name(c.name).to_owned(),
                opcode: o.opcode,
                name: graph.name(o.name).to_owned(),
                name_tag: o.name_tag,
            })
        };
        let entry_tags: Vec<SavedOperation> = graph.entry_tags.iter().filter_map(|op| save(*op)).collect();
        let dirty: FxHashSet<u32> =
            graph.dirty.iter().copied().filter(|op| graph.op_flag(*op) & op_flag::NEEDS_UPDATE != 0).collect();
        let needs_update = dirty.into_iter().filter_map(save).collect();
        self.saved_entry_tags = entry_tags;
        self.needs_update = needs_update;
        let (nodes, eval) = self.base.graph.clear();
        for (node, eval) in nodes.into_iter().zip(eval) {
            let eval = eval.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner);
            let info = IdInfo {
                // One that was never made isn't kept.
                eval: Some(eval).filter(|e| e.is_expanded),
                previously_visible_components_mask: node.visible_components_mask,
                previous_eval_flags: node.eval_flags,
                previous_customdata_masks: node.customdata_masks,
                recalc: node.recalc,
            };
            self.infos.insert(node.session_uid, info);
        }
    }

    /// `add_id_node`: the node of an ID, with the operations that every one has.
    pub(super) fn add_id_node(&mut self, id: IdRef) -> u32 {
        if let Some(node) = self.graph.find_id_node(id) {
            return node;
        }
        let main = self.main;
        let Some(orig) = main.id(id) else { return NONE };
        let mut node = IdNode::new(id, orig.session_uid, orig.data.code);
        let mut eval = None;
        if let Some(info) = self.infos.get_mut(&orig.session_uid) {
            eval = info.eval.take();
            node.previously_visible_components_mask = info.previously_visible_components_mask;
            node.previous_eval_flags = info.previous_eval_flags;
            node.previous_customdata_masks = info.previous_customdata_masks;
            if eval.is_some() {
                node.recalc = info.recalc;
            }
        }
        let code = node.code;
        let eval = eval.unwrap_or_else(|| EvalId::new(orig.data.clone()));
        let i = self.graph.push_id_node(node, eval);
        if eval_copy_is_needed(code) {
            let c = self.graph.add_component(i, NodeType::CopyOnEval, "");
            self.graph.add_operation(c, OperationCode::CopyOnEval, EvalOp::CreateEvalCopy, "", -1);
        }
        // Only the visibility of objects is evaluated; for others the operation ties relations together.
        let evaluate = if &code == b"OB" { EvalOp::ObjectNodeVisibility } else { EvalOp::Noop };
        let c = self.graph.add_component(i, NodeType::Visibility, "");
        let op = self.graph.add_operation(c, OperationCode::Visibility, evaluate, "", -1);
        // Kept, as it makes it easier to follow visibility.
        self.graph.set_op_flag(op, op_flag::PINNED | op_flag::AFFECTS_VISIBILITY, 0);
        i
    }

    /// `add_operation_node`, in a component with a name.
    pub(super) fn add_operation_named(
        &mut self,
        id: IdRef,
        kind: NodeType,
        component: &str,
        opcode: OperationCode,
        evaluate: EvalOp,
        name: &str,
        name_tag: i32,
    ) -> u32 {
        let node = self.add_id_node(id);
        let c = self.graph.add_component(node, kind, component);
        // The original says so when there is one already, and takes that.
        if let Some(op) = self.graph.find_operation(c, opcode, name, name_tag) {
            return op;
        }
        self.graph.add_operation(c, opcode, evaluate, name, name_tag)
    }

    pub(super) fn add_operation(&mut self, id: IdRef, kind: NodeType, opcode: OperationCode, evaluate: EvalOp) -> u32 {
        self.add_operation_named(id, kind, "", opcode, evaluate, "", -1)
    }

    /// `set_as_entry`.
    pub(super) fn set_as_entry(&mut self, op: u32) {
        if let Some(c) = self.graph.operation(op).map(|o| o.owner)
            && let Some(c) = self.graph.components.get_mut(c as usize)
        {
            c.entry_operation = op;
        }
    }

    /// `set_as_exit`.
    pub(super) fn set_as_exit(&mut self, op: u32) {
        if let Some(c) = self.graph.operation(op).map(|o| o.owner)
            && let Some(c) = self.graph.components.get_mut(c as usize)
        {
            c.exit_operation = op;
        }
    }

    pub(super) fn node_mut(&mut self, id: IdRef) -> Option<&mut IdNode> {
        let node = self.add_id_node(id);
        self.graph.id_nodes.get_mut(node as usize)
    }

    pub(super) fn build_ptr(&mut self, ptr: Ptr) {
        if let Some(id) = self.find(ptr) {
            self.build_id(id, false);
        }
    }

    /// `build_id`.
    pub(super) fn build_id(&mut self, id: IdRef, force_be_visible: bool) {
        match &self.code(id) {
            b"AC" => self.build_action(id),
            b"AR" => self.build_armature(id),
            b"CA" => self.build_camera(id),
            b"GR" => self.build_collection(false, id),
            b"OB" => self.build_object(None, id, LinkedState::Indirectly, force_be_visible),
            b"KE" => self.build_shapekeys(id),
            b"LA" => self.build_light(id),
            b"LP" => self.build_lightprobe(id),
            b"NT" => self.build_nodetree(id),
            b"MA" => self.build_material(id),
            b"TE" => self.build_texture(id),
            b"IM" => self.build_image(id),
            b"WO" => self.build_world(id),
            b"MS" => self.build_mask(id),
            b"LS" => self.build_freestyle_linestyle(id),
            b"MC" => self.build_movieclip(id),
            b"ME" | b"MB" | b"CU" | b"LT" | b"GD" | b"CV" | b"PT" | b"VO" | b"GP" => {
                self.build_object_data_geometry_datablock(id);
            }
            b"SK" => self.build_speaker(id),
            b"SO" => self.build_sound(id),
            b"CF" => self.build_cachefile(id),
            b"SC" => self.build_scene_parameters(id),
            b"PA" => self.build_particle_settings(id),
            b"VF" => self.build_vfont(id),
            b"LI" | b"SR" | b"BR" | b"WM" | b"PL" | b"PC" | b"WS" => self.build_generic_id(id),
            // Texts aren't part of the graph.
            _ => {}
        }
    }

    fn is_built(&mut self, id: IdRef) -> bool {
        self.base.built.check_is_built_and_tag(id, tag::COMPLETE)
    }

    fn build_generic_id(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
    }

    /// `build_idproperties`.
    pub(super) fn build_idproperties(&mut self, id: IdRef, group: Ptr) {
        if group.is_null() || *self.pipeline == Pipeline::Render {
            return;
        }
        let Some(data) = self.data(id) else { return };
        let mut ids = Vec::new();
        idprop_ids(data, group, &mut |p| ids.push(p));
        ids.into_iter().for_each(|p| self.build_ptr(p));
    }

    /// The custom properties of the ID itself.
    pub(super) fn build_id_properties(&mut self, id: IdRef) {
        if let Some(dna) = self.data(id).and_then(IdData::id) {
            self.build_idproperties(id, dna.properties);
            self.build_idproperties(id, dna.system_properties);
        }
    }

    /// `build_collection`. From a layer collection only the collection itself: the view layer's
    /// builder goes deeper.
    pub(super) fn build_collection(&mut self, from_layer: bool, id: IdRef) {
        let Some(collection) = self.own::<dna::Collection>(id) else { return };
        let hide = if self.is_viewport() { COLLECTION_HIDE_VIEWPORT } else { COLLECTION_HIDE_RENDER };
        let is_visible = i32::from(collection.flag) & hide == 0 && self.is_parent_collection_visible;
        if self.is_built(id) {
            let Some(node) = self.node_mut(id) else { return };
            let became_visible = is_visible && !node.is_visible_on_build && node.is_collection_fully_expanded;
            // Built from a layer at first, and now with its objects.
            let is_to_expand = !from_layer && !node.is_collection_fully_expanded;
            if !became_visible && !is_to_expand {
                return;
            }
        } else {
            if let Some(node) = self.node_mut(id) {
                node.is_visible_on_build = is_visible;
            }
            self.add_operation(id, NodeType::Hierarchy, OperationCode::Hierarchy, EvalOp::Noop);
            self.build_id_properties(id);
            self.build_parameters(id);
            self.add_operation(id, NodeType::Geometry, OperationCode::GeometryEvalDone, EvalOp::Noop);
        }
        if from_layer {
            return;
        }
        let parent_visible = std::mem::replace(&mut self.is_parent_collection_visible, is_visible);
        let Some(data) = self.data(id) else { return };
        for (_, cob) in data.list::<dna::CollectionObject>(collection.gobject) {
            if let Some(ob) = self.find(cob.ob) {
                self.build_object(None, ob, LinkedState::Indirectly, is_visible);
            }
        }
        for (_, child) in data.list::<dna::CollectionChild>(collection.children) {
            if let Some(child) = self.find(child.collection) {
                self.build_collection(false, child);
            }
        }
        self.is_parent_collection_visible = parent_visible;
        if let Some(node) = self.node_mut(id) {
            node.is_collection_fully_expanded = true;
        }
    }

    /// `build_object`. `base` is the place of its base among those in the graph.
    pub(super) fn build_object(&mut self, base: Option<u32>, id: IdRef, linked_state: LinkedState, is_visible: bool) {
        let Some(ob) = self.own::<dna::Object>(id) else { return };
        // One that is there already may be seen now, and gets a base. What it needs becomes visible
        // when visibility is passed on.
        if self.is_built(id) {
            if self.node_mut(id).is_some_and(|n| n.linked_state == LinkedState::Indirectly) {
                self.build_object_flags(base, id, linked_state);
            }
            if let Some(node) = self.node_mut(id) {
                node.linked_state = node.linked_state.max(linked_state);
                node.is_visible_on_build |= is_visible;
                node.has_base |= base.is_some();
            }
            self.build_object_instance_collection(ob, is_visible);
            return;
        }
        let is_single_threaded = lookup::is_single_threaded(self.main, id);
        let is_camera =
            self.scene.and_then(|s| self.own::<dna::Scene>(s)).is_some_and(|s| self.find(s.camera) == Some(id));
        if let Some(node) = self.node_mut(id) {
            node.linked_state = linked_state;
            node.is_visible_on_build = is_visible || is_camera;
            node.has_base |= base.is_some();
            node.is_single_threaded = is_single_threaded;
        }
        self.add_operation(id, NodeType::Hierarchy, OperationCode::Hierarchy, EvalOp::Noop);

        // `build_object_from_layer`.
        let kind = NodeType::ObjectFromLayer;
        let entry = self.add_operation(id, kind, OperationCode::ObjectFromLayerEntry, EvalOp::Noop);
        self.set_as_entry(entry);
        let exit = self.add_operation(id, kind, OperationCode::ObjectFromLayerExit, EvalOp::Noop);
        self.set_as_exit(exit);
        self.build_object_flags(base, id, linked_state);

        self.build_object_transform(id, ob);
        if let Some(parent) = self.find(ob.parent) {
            self.build_object(None, parent, LinkedState::Indirectly, is_visible);
        }
        self.build_object_modifiers(id, ob);
        let Some(data) = self.data(id) else { return };
        let mut ids = Vec::new();
        foreach_id::gpencil_modifiers(data, ob, &mut |p| ids.push(p));
        foreach_id::shader_fx(data, ob, &mut |p| ids.push(p));
        foreach_id::constraints(data, ob.constraints, &mut |p| ids.push(p));
        ids.into_iter().for_each(|p| self.build_ptr(p));

        self.build_object_data(id, ob);
        // Used by drivers and animation, and to tell of changes in the object's data.
        self.build_parameters(id);
        self.build_id_properties(id);
        self.build_animdata(id);
        if !ob.particlesystem.first_.is_null() {
            self.build_particle_systems(id, ob, is_visible);
        }
        // The texture of a force field.
        if let Some(pd) = data.one::<dna::PartDeflect>(ob.pd)
            && i32::from(pd.forcefield) == PFIELD_TEXTURE
            && let Some(tex) = self.find(pd.tex)
        {
            self.build_texture(tex);
        }

        let kind = NodeType::Instancing;
        if self.find(ob.instance_collection).is_some() {
            self.build_object_instance_collection(ob, is_visible);
            let op = self.add_operation(id, kind, OperationCode::Instancer, EvalOp::Noop);
            self.graph.set_op_flag(op, op_flag::PINNED, 0);
        }
        for opcode in [OperationCode::Instance, OperationCode::InstanceGeometry] {
            let op = self.add_operation(id, kind, opcode, EvalOp::Noop);
            self.graph.set_op_flag(op, op_flag::PINNED, 0);
        }
        self.build_object_light_linking(id, ob);
        // `build_object_shading`.
        self.add_operation(id, NodeType::Shading, OperationCode::Shading, EvalOp::ObjectShading);
        let done = self.add_operation(id, NodeType::Shading, OperationCode::ShadingDone, EvalOp::Noop);
        self.set_as_exit(done);
        // Back to the original object.
        let kind = NodeType::Synchronization;
        self.add_operation(id, kind, OperationCode::SynchronizeToOriginal, EvalOp::ObjectSyncToOriginal);
    }

    /// `build_object_flags`.
    fn build_object_flags(&mut self, base: Option<u32>, id: IdRef, linked_state: LinkedState) {
        let (Some(base), Some(scene)) = (base, self.scene) else { return };
        let from_set = linked_state == LinkedState::ViaSet;
        let evaluate = EvalOp::ObjectBaseFlags { scene, base, from_set };
        self.add_operation(id, NodeType::ObjectFromLayer, OperationCode::ObjectBaseFlags, evaluate);
    }

    fn build_object_instance_collection(&mut self, ob: &dna::Object, is_object_visible: bool) {
        let Some(collection) = self.find(ob.instance_collection) else { return };
        let parent_visible = std::mem::replace(&mut self.is_parent_collection_visible, is_object_visible);
        self.build_collection(false, collection);
        self.is_parent_collection_visible = parent_visible;
    }

    fn build_object_modifiers(&mut self, id: IdRef, ob: &dna::Object) {
        if ob.modifiers.first_.is_null() {
            return;
        }
        let Some(data) = self.data(id) else { return };
        let mode = if self.is_viewport() { eModifierMode_Realtime } else { eModifierMode_Render };
        let kind = NodeType::Geometry;
        self.add_operation(id, kind, OperationCode::Visibility, EvalOp::ObjectModifiersModeVisibility);
        for (i, (at, md)) in data.list::<dna::ModifierData>(ob.modifiers).enumerate() {
            // Nodes modifiers are told when the user changed something.
            let evaluate = if md.r#type == eModifierType_Nodes {
                EvalOp::NodesModifierUserModified(i as u32)
            } else {
                EvalOp::Noop
            };
            let op = self.add_operation_named(id, kind, "", OperationCode::Modifier, evaluate, &str_of(&md.name), -1);
            // Modifiers that aren't on in this mode are off, as long as that isn't animated.
            if md.mode as i32 & mode == 0 {
                self.graph.set_op_flag(op, op_flag::MUTE, 0);
            }
            if self.is_modifier_visibility_animated(id, at) {
                self.graph.has_animated_visibility = true;
            }
        }
        // Whether collections that modifiers use are seen comes from the modifier, when visibility is
        // passed on.
        let parent_visible = std::mem::replace(&mut self.is_parent_collection_visible, false);
        let mut ids = Vec::new();
        foreach_id::modifiers(data, ob, &mut |p| ids.push(p));
        ids.into_iter().for_each(|p| self.build_ptr(p));
        self.is_parent_collection_visible = parent_visible;
    }

    fn build_object_data(&mut self, id: IdRef, ob: &dna::Object) {
        let ob_data = self.find(ob.data);
        let kind = i32::from(ob.r#type);
        if kind != OB_EMPTY && ob_data.is_none() {
            return;
        }
        match (kind, ob_data) {
            (OB_EMPTY, _) => self.build_empty_object(id, ob),
            (
                OB_MESH | OB_CURVES_LEGACY | OB_FONT | OB_SURF | OB_MBALL | OB_LATTICE | OB_CURVES | OB_POINTCLOUD
                | OB_VOLUME,
                Some(data),
            ) => self.build_object_data_geometry(id, ob, data),
            (OB_GREASE_PENCIL, Some(data)) => {
                // The parents of layers.
                let layers = self.data(data).map(lookup::grease_pencil_layers).unwrap_or_default();
                let parents: Vec<IdRef> = layers.iter().filter_map(|l| self.main.find(l.parent)).collect();
                for parent in parents {
                    self.build_object(None, parent, LinkedState::Indirectly, false);
                }
                self.build_object_data_geometry(id, ob, data);
            }
            (OB_ARMATURE, Some(data)) => self.build_rig(id, ob, data),
            (OB_LAMP, Some(data)) => self.build_light(data),
            (OB_CAMERA, Some(data)) => self.build_camera(data),
            (OB_LIGHTPROBE, Some(data)) => {
                self.build_lightprobe(data);
                self.add_operation(id, NodeType::Parameters, OperationCode::LightProbeEval, EvalOp::Noop);
            }
            (OB_SPEAKER, Some(data)) => {
                self.build_speaker(data);
                self.add_operation(id, NodeType::Audio, OperationCode::SpeakerEval, EvalOp::Noop);
            }
            (_, Some(data)) if !self.built.check_is_built(data, tag::COMPLETE) => self.build_animdata(data),
            _ => {}
        }
        if let Some(data) = ob_data {
            let materials = self.data(data).map(lookup::data_materials).unwrap_or_default();
            self.build_materials(&materials);
        }
    }

    fn build_object_transform(&mut self, id: IdRef, ob: &dna::Object) {
        let kind = NodeType::Transform;
        let op = self.add_operation(id, kind, OperationCode::TransformInit, EvalOp::Noop);
        self.set_as_entry(op);
        // Location, rotation and scale with their deltas.
        self.add_operation(id, kind, OperationCode::TransformLocal, EvalOp::ObjectLocalTransform);
        if let Some(parent) = self.find(ob.parent) {
            self.add_operation(id, kind, OperationCode::TransformParent, EvalOp::ObjectParent(parent));
        }
        if !ob.constraints.first_.is_null() {
            // The whole stack at once.
            self.add_operation(id, kind, OperationCode::TransformConstraints, EvalOp::ObjectConstraints);
        }
        self.add_operation(id, kind, OperationCode::TransformEval, EvalOp::Nothing);
        // For rigid and soft bodies, whose caches start over when it changes.
        self.add_operation(id, kind, OperationCode::TransformSimulationInit, EvalOp::Noop);
        let op = self.add_operation(id, kind, OperationCode::TransformFinal, EvalOp::ObjectTransformFinal);
        self.set_as_exit(op);
    }

    fn build_object_light_linking(&mut self, id: IdRef, ob: &dna::Object) {
        // In the component that changes with the view layer.
        let evaluate = EvalOp::ObjectLightLinking;
        self.add_operation(id, NodeType::Shading, OperationCode::LightLinkingUpdate, evaluate);
        let Some(linking) = self.data(id).and_then(|d| d.one::<dna::LightLinking>(ob.light_linking)) else { return };
        for collection in [linking.receiver_collection, linking.blocker_collection] {
            let Some(collection) = self.find(collection) else { continue };
            // Objects of it that aren't in the scene come along unseen.
            let parent_visible = std::mem::replace(&mut self.is_parent_collection_visible, false);
            self.build_collection(false, collection);
            self.is_parent_collection_visible = parent_visible;
            self.add_operation(collection, NodeType::Parameters, OperationCode::LightLinkingUpdate, EvalOp::Noop);
        }
    }

    /// `build_animdata`.
    pub(super) fn build_animdata(&mut self, id: IdRef) {
        // Images that change with time.
        if lookup::has_image_animation(self.main, id) {
            let evaluate = EvalOp::ImageAnimation;
            self.add_operation(id, NodeType::ImageAnimation, OperationCode::ImageAnimation, evaluate);
        }
        let Some((data, adt)) = anim_data(self.main, id) else { return };
        let action = self.find(adt.action);
        if let Some(action) = action {
            self.build_action(action);
        }
        self.add_id_node(id);
        if action.is_some() || !adt.nla_tracks.first_.is_null() {
            let kind = NodeType::Animation;
            let op = self.add_operation(id, kind, OperationCode::AnimationEntry, EvalOp::Noop);
            self.set_as_entry(op);
            self.add_operation(id, kind, OperationCode::AnimationEval, EvalOp::Animdata);
            let op = self.add_operation(id, kind, OperationCode::AnimationExit, EvalOp::Noop);
            self.set_as_exit(op);
        }
        for (_, track) in data.list::<dna::NlaTrack>(adt.nla_tracks).filter(|(_, t)| nlatrack_is_enabled(adt, t)) {
            self.build_animdata_nlastrip_targets(data, track.strips, 0);
        }
        self.build_animdata_drivers(id, data, adt);
    }

    fn build_animdata_nlastrip_targets(&mut self, data: &IdData, strips: ListBase, depth: usize) {
        if depth > 64 {
            return;
        }
        for (_, strip) in data.list::<dna::NlaStrip>(strips) {
            if let Some(action) = self.find(strip.act) {
                self.build_action(action);
            } else {
                self.build_animdata_nlastrip_targets(data, strip.strips, depth + 1);
            }
        }
    }

    fn build_action(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        // Drivers can read from it.
        self.build_parameters(id);
        self.build_id_properties(id);
        if let Some((data, action)) = self.data(id).and_then(|d| Some((d, d.own::<dna::bAction>()?))) {
            for (_, marker) in data.list::<dna::TimeMarker>(action.markers) {
                self.build_idproperties(id, marker.prop);
            }
        }
        self.add_operation(id, NodeType::Animation, OperationCode::AnimationEval, EvalOp::Noop);
    }

    fn build_animdata_drivers(&mut self, id: IdRef, data: &IdData, adt: &dna::AnimData) {
        let mut needs_unshare = false;
        for (i, (_, fcu)) in data.list::<dna::FCurve>(adt.drivers).enumerate() {
            self.build_driver(id, data, fcu, i as u32);
            let path = data.string(fcu.rna_path_ptr);
            needs_unshare = needs_unshare || relations_drivers::data_path_maybe_shared(self.main, id, &path);
        }
        if needs_unshare {
            self.add_operation(id, NodeType::Parameters, OperationCode::DriverUnshare, EvalOp::DriverUnshare);
        }
    }

    fn build_driver(&mut self, id: IdRef, data: &IdData, fcu: &dna::FCurve, index: u32) {
        let path = data.string(fcu.rna_path_ptr);
        let (kind, evaluate) = (NodeType::Parameters, EvalOp::Driver(index));
        self.add_operation_named(id, kind, "", OperationCode::Driver, evaluate, &path, fcu.array_index);
        // `build_driver_variables`.
        if let Some(own) = rna_id_pointer(self.main, id) {
            self.build_driver_id_property(&own, &path);
        }
        let Some(driver) = data.one::<dna::ChannelDriver>(fcu.driver) else { return };
        for (_, var) in data.list::<dna::DriverVar>(driver.variables) {
            for target in var.targets.iter().take(usize::try_from(var.num_targets).unwrap_or(0)) {
                let Some(prop) = driver_target(self.main, self.graph, var, target) else { continue };
                self.build_id(prop.owner, false);
                let path = data.string(target.rna_path);
                self.build_driver_id_property(&prop, &path);
                // Other cameras that the scene's markers switch to.
                if i32::from(target.flag) & DTAR_FLAG_STRUCT_REF == 0
                    && let Some(path) = self.path_relative_to_scene_camera(&prop, &path)
                    && let Some(scene) = self.scene
                {
                    for camera in lookup::marker_cameras(self.main, scene) {
                        if let Some(ptr) = rna_id_pointer(self.main, camera) {
                            self.build_driver_id_property(&ptr, path);
                        }
                    }
                }
            }
        }
    }

    /// `build_driver_id_property`: custom properties that drivers read or write have operations of
    /// their own.
    fn build_driver_id_property(&mut self, target: &RnaPointer, path: &str) {
        if path.is_empty() {
            return;
        }
        let Some((ptr, Some(prop))) = rna_paths::resolve(self.main, target, path) else { return };
        if !affects_parameters_node(&ptr, Some(&prop)) {
            return;
        }
        self.build_id(ptr.owner, false);
        let (kind, component) = if ptr.kind == RnaType::PoseBone {
            // Those of bones are in the bones' components.
            let pchan = self.data(ptr.owner).and_then(|d| d.one::<dna::bPoseChannel>(ptr.data));
            (NodeType::Bone, pchan.map(|p| str_of(&p.name).into_owned()).unwrap_or_default())
        } else {
            (NodeType::Parameters, String::new())
        };
        let opcode = OperationCode::IdProperty;
        self.add_operation_named(ptr.owner, kind, &component, opcode, EvalOp::Noop, &prop.identifier, -1);
    }

    /// `build_parameters`.
    pub(super) fn build_parameters(&mut self, id: IdRef) {
        let kind = NodeType::Parameters;
        let op = self.add_operation(id, kind, OperationCode::ParametersEntry, EvalOp::Noop);
        self.set_as_entry(op);
        // Meshes take over changed properties without a new copy (`ID_TYPE_SUPPORTS_PARAMS_WITHOUT_COW`).
        let evaluate = if &self.code(id) == b"ME" { EvalOp::PropertiesCopy } else { EvalOp::Noop };
        self.add_operation(id, kind, OperationCode::ParametersEval, evaluate);
        let op = self.add_operation(id, kind, OperationCode::ParametersExit, EvalOp::Noop);
        self.set_as_exit(op);
    }

    pub(super) fn build_world(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.add_operation(id, NodeType::Shading, OperationCode::WorldUpdate, EvalOp::World);
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        if let Some(tree) = self.own::<dna::World>(id).and_then(|w| self.find(w.nodetree)) {
            self.build_nodetree(tree);
        }
    }

    /// `build_rigidbody`: rebuilding the world, the simulation, and the results of each object.
    pub(super) fn build_rigidbody(&mut self, scene: IdRef) {
        let Some(rbw) = lookup::rigidbody_world(self.main, scene) else { return };
        let kind = NodeType::Transform;
        self.add_operation(scene, kind, OperationCode::RigidbodyRebuild, EvalOp::RigidBodyRebuild);
        let op = self.add_operation(scene, kind, OperationCode::RigidbodySim, EvalOp::RigidBodySimulation);
        self.set_as_entry(op);
        self.set_as_exit(op);
        if let Some(group) = self.find(rbw.group) {
            self.build_collection(false, group);
            for base in collection_object_cache(self.main, group) {
                let body = lookup::rigidbody_object(self.main, base.object);
                if self.object_type(base.object) != OB_MESH
                    || body.is_none_or(|b| i32::from(b.r#type) == RBO_TYPE_PASSIVE)
                {
                    continue;
                }
                let opcode = OperationCode::RigidbodyTransformCopy;
                self.add_operation(base.object, kind, opcode, EvalOp::RigidBodySyncTransforms);
            }
        }
        if let Some(constraints) = self.find(rbw.constraints) {
            for base in collection_object_cache(self.main, constraints) {
                let Some(ob) = self.own::<dna::Object>(base.object) else { continue };
                let con = self.data(base.object).and_then(|d| d.one::<dna::RigidBodyCon>(ob.rigidbody_constraint));
                // Without both objects it does nothing.
                let Some((a, b)) = con.and_then(|c| Some((self.find(c.ob1)?, self.find(c.ob2)?))) else { continue };
                for ob in [base.object, a, b] {
                    self.build_object(None, ob, LinkedState::Indirectly, false);
                }
            }
        }
    }

    fn build_particle_systems(&mut self, id: IdRef, ob: &dna::Object, is_object_visible: bool) {
        let kind = NodeType::ParticleSystem;
        let op = self.add_operation(id, kind, OperationCode::ParticleSystemInit, EvalOp::ParticleSystemInit);
        self.set_as_entry(op);
        let Some(data) = self.data(id) else { return };
        for (_, psys) in data.list::<dna::ParticleSystem>(ob.particlesystem) {
            let Some(part_id) = self.find(psys.part) else { continue };
            self.build_particle_settings(part_id);
            let opcode = OperationCode::ParticleSystemEval;
            self.add_operation_named(id, kind, "", opcode, EvalOp::Noop, &str_of(&psys.name), -1);
            let Some(part) = self.own::<dna::ParticleSettings>(part_id) else { continue };
            if matches!(i32::from(part.phystype), PART_PHYS_KEYED | PART_PHYS_BOIDS) {
                for (_, target) in data.list::<dna::ParticleTarget>(psys.targets) {
                    if let Some(target) = self.find(target.ob).filter(|t| *t != id) {
                        self.build_object(None, target, LinkedState::Indirectly, is_object_visible);
                    }
                }
            }
            // What is drawn for the particles.
            match i32::from(part.ren_as) {
                PART_DRAW_OB => {
                    if let Some(ob) = self.find(part.instance_object) {
                        self.build_object(None, ob, LinkedState::Indirectly, is_object_visible);
                    }
                }
                PART_DRAW_GR => {
                    if let Some(collection) = self.find(part.instance_collection) {
                        self.build_collection(false, collection);
                    }
                }
                _ => {}
            }
        }
        let op = self.add_operation(id, kind, OperationCode::ParticleSystemDone, EvalOp::Noop);
        self.set_as_exit(op);
    }

    fn build_particle_settings(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.add_id_node(id);
        self.build_animdata(id);
        self.build_parameters(id);
        let kind = NodeType::ParticleSettings;
        let op = self.add_operation(id, kind, OperationCode::ParticleSettingsInit, EvalOp::Noop);
        self.set_as_entry(op);
        self.add_operation(id, kind, OperationCode::ParticleSettingsReset, EvalOp::ParticleSettingsReset);
        let op = self.add_operation(id, kind, OperationCode::ParticleSettingsEval, EvalOp::Noop);
        self.set_as_exit(op);
        for (tex, _) in lookup::particle_textures(self.main, id) {
            self.build_texture(tex);
        }
    }

    fn build_shapekeys(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        // The end of the whole key, which modifiers wait for.
        self.add_operation(id, NodeType::Geometry, OperationCode::GeometryShapekey, EvalOp::Noop);
        // One for each key, as drivers of one may read another.
        let Some((data, key)) = self.data(id).and_then(|d| Some((d, d.own::<dna::Key>()?))) else { return };
        for (_, block) in data.list::<dna::KeyBlock>(key.block) {
            let opcode = OperationCode::ParametersEval;
            self.add_operation_named(id, NodeType::Parameters, "", opcode, EvalOp::Noop, &str_of(&block.name), -1);
        }
    }

    fn build_empty_object(&mut self, id: IdRef, ob: &dna::Object) {
        if ob.modifiers.first_.is_null() {
            return;
        }
        let kind = NodeType::Geometry;
        let op = self.add_operation(id, kind, OperationCode::GeometryEvalInit, EvalOp::Noop);
        self.set_as_entry(op);
        // Geometry nodes can make geometry out of nothing.
        let op = self.add_operation(id, kind, OperationCode::GeometryEval, EvalOp::ObjectGeometry);
        self.set_as_exit(op);
    }

    fn build_object_data_geometry(&mut self, id: IdRef, ob: &dna::Object, data: IdRef) {
        let kind = NodeType::Geometry;
        let op = self.add_operation(id, kind, OperationCode::GeometryEvalInit, EvalOp::Noop);
        self.set_as_entry(op);
        let op = self.add_operation(id, kind, OperationCode::GeometryEval, EvalOp::ObjectGeometry);
        self.set_as_exit(op);
        let materials = self.data(id).map(|d| d.array::<Ptr>(ob.mat, ob.totcol).to_vec()).unwrap_or_default();
        self.build_materials(&materials);
        // `build_object_pointcache`.
        if lookup::has_point_cache(self.main, self.scene, id) {
            let evaluate = EvalOp::ObjectPointCacheReset;
            self.add_operation(id, NodeType::PointCache, OperationCode::PointCacheReset, evaluate);
        }
        self.build_object_data_geometry_datablock(data);
        // `build_dimensions`: the size, from both the geometry and the transform.
        self.add_operation(id, NodeType::Parameters, OperationCode::Dimensions, EvalOp::Noop);
        let evaluate = EvalOp::ObjectSelectUpdate;
        self.add_operation(id, NodeType::BatchCache, OperationCode::GeometrySelectUpdate, evaluate);
    }

    fn build_object_data_geometry_datablock(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.add_id_node(id);
        self.build_id_properties(id);
        self.build_animdata(id);
        if let Some(key) = lookup::key_from_id(self.main, id) {
            self.build_shapekeys(key);
        }
        let code = self.code(id);
        let evaluate = match &code {
            b"ME" => EvalOp::MeshGeometry,
            b"CU" => EvalOp::CurveGeometry,
            b"LT" => EvalOp::LatticeGeometry,
            b"VO" => EvalOp::VolumeGeometry,
            b"GP" => EvalOp::GreasePencilGeometry,
            _ => EvalOp::Noop,
        };
        let kind = NodeType::Geometry;
        if &code != b"GD" {
            let op = self.add_operation(id, kind, OperationCode::GeometryEval, evaluate);
            self.set_as_entry(op);
        }
        // Objects that shape curves, or that they grow on.
        for ob in lookup::curve_objects(self.main, id) {
            self.build_object(None, ob, LinkedState::Indirectly, false);
        }
        let op = self.add_operation(id, kind, OperationCode::GeometryEvalDone, EvalOp::Noop);
        self.set_as_exit(op);
        self.build_parameters(id);
        let evaluate = EvalOp::ObjectDataSelectUpdate;
        self.add_operation(id, NodeType::BatchCache, OperationCode::GeometrySelectUpdate, evaluate);
        // Lets changes of materials reach the object.
        self.add_operation(id, NodeType::Shading, OperationCode::Shading, EvalOp::Noop);
    }

    pub(super) fn build_armature(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        // Does nothing any more, but others wait for it.
        self.add_operation(id, NodeType::Armature, OperationCode::ArmatureEval, EvalOp::Nothing);
        for prop in self.data(id).map(lookup::armature_properties).unwrap_or_default() {
            self.build_idproperties(id, prop);
        }
    }

    fn build_camera(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        if let Some(focus) = self.own::<dna::Camera>(id).and_then(|c| self.find(c.dof.focus_object)) {
            self.build_object(None, focus, LinkedState::Indirectly, false);
        }
    }

    fn build_light(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        if let Some(tree) = self.own::<dna::Light>(id).and_then(|l| self.find(l.nodetree)) {
            self.build_nodetree(tree);
        }
        self.add_operation(id, NodeType::Shading, OperationCode::LightUpdate, EvalOp::Light);
    }

    pub(super) fn build_nodetree(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        let Some((data, tree)) = self.data(id).and_then(|d| Some((d, d.own::<dna::bNodeTree>()?))) else { return };
        self.add_id_node(id);
        self.build_parameters(id);
        self.build_id_properties(id);
        self.build_animdata(id);
        self.add_operation(id, NodeType::NtreeOutput, OperationCode::NtreeOutput, EvalOp::Noop);
        if tree.r#type == NTREE_GEOMETRY {
            let opcode = OperationCode::NtreeGeometryPreprocess;
            self.add_operation(id, NodeType::NtreeGeometryPreprocess, opcode, EvalOp::NodeTreeGeometryPreprocess);
        }
        for (_, node) in data.list::<dna::bNode>(tree.nodes) {
            self.build_idproperties(id, node.prop);
            for list in [node.inputs, node.outputs] {
                for (_, socket) in data.list::<dna::bNodeSocket>(list) {
                    self.build_idproperties(id, socket.prop);
                    if let Some(used) = lookup::socket_id(data, socket) {
                        self.build_ptr(used);
                    }
                }
            }
            let Some(used) = self.find(node.id) else { continue };
            match &self.code(used) {
                b"MA" => self.build_material(used),
                b"TE" => self.build_texture(used),
                b"IM" => self.build_image(used),
                b"OB" => self.build_object(None, used, LinkedState::Indirectly, true),
                b"SC" => {
                    self.build_scene_parameters(used);
                    // The defocus node uses the camera.
                    if let Some(camera) = self.own::<dna::Scene>(used).and_then(|s| self.find(s.camera)) {
                        self.build_object(None, camera, LinkedState::Indirectly, true);
                    }
                }
                b"MS" => self.build_mask(used),
                b"MC" => self.build_movieclip(used),
                b"VF" => self.build_vfont(used),
                b"GR" => self.build_collection(false, used),
                b"NT" if lookup::is_group_node(node) => self.build_nodetree(used),
                _ => {}
            }
        }
        for prop in lookup::interface_properties(data, tree) {
            self.build_idproperties(id, prop);
        }
    }

    pub(super) fn build_material(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.add_operation(id, NodeType::Shading, OperationCode::MaterialUpdate, EvalOp::Material);
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        if let Some(tree) = self.own::<dna::Material>(id).and_then(|m| self.find(m.nodetree)) {
            self.build_nodetree(tree);
        }
    }

    fn build_materials(&mut self, materials: &[Ptr]) {
        for material in materials {
            if let Some(material) = self.find(*material) {
                self.build_material(material);
            }
        }
    }

    fn build_texture(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.add_id_node(id);
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        let Some(tex) = self.own::<dna::Tex>(id) else { return };
        if let Some(tree) = self.find(tex.nodetree) {
            self.build_nodetree(tree);
        }
        if i32::from(tex.r#type) == TEX_IMAGE
            && let Some(image) = self.find(tex.ima)
        {
            self.build_image(image);
        }
        let kind = NodeType::GenericDatablock;
        self.add_operation(id, kind, OperationCode::GenericDatablockUpdate, EvalOp::Texture);
    }

    fn build_image(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.build_parameters(id);
        self.build_id_properties(id);
        self.add_operation(id, NodeType::GenericDatablock, OperationCode::GenericDatablockUpdate, EvalOp::Noop);
    }

    pub(super) fn build_cachefile(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.add_id_node(id);
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        self.add_operation(id, NodeType::Cache, OperationCode::FileCacheUpdate, EvalOp::CacheFile);
    }

    pub(super) fn build_mask(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.add_id_node(id);
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        // Shapes by keyframes of the mask's own, then the final shape.
        self.add_operation(id, NodeType::Animation, OperationCode::MaskAnimation, EvalOp::MaskAnimation);
        self.add_operation(id, NodeType::Parameters, OperationCode::MaskEval, EvalOp::MaskUpdate);
        for parent in self.data(id).map(lookup::mask_parents).unwrap_or_default() {
            self.build_ptr(parent.id);
        }
    }

    pub(super) fn build_freestyle_linestyle(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.build_parameters(id);
        self.build_id_properties(id);
        self.build_animdata(id);
        if let Some(tree) = self.own::<dna::FreestyleLineStyle>(id).and_then(|l| self.find(l.nodetree)) {
            self.build_nodetree(tree);
        }
    }

    pub(super) fn build_movieclip(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.add_id_node(id);
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        self.add_operation(id, NodeType::Parameters, OperationCode::MovieclipEval, EvalOp::MovieClip);
    }

    fn build_lightprobe(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.add_operation(id, NodeType::Parameters, OperationCode::LightProbeEval, EvalOp::Noop);
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
    }

    fn build_speaker(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.add_operation(id, NodeType::Audio, OperationCode::SpeakerEval, EvalOp::Noop);
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        if let Some(sound) = self.own::<dna::Speaker>(id).and_then(|s| self.find(s.sound)) {
            self.build_sound(sound);
        }
    }

    pub(super) fn build_sound(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.add_id_node(id);
        self.add_operation(id, NodeType::Audio, OperationCode::SoundEval, EvalOp::Sound);
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
    }

    fn build_vfont(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.build_parameters(id);
        self.build_id_properties(id);
    }
}
