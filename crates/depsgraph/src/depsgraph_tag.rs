// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/depsgraph/intern/depsgraph_tag.cc, `tag_update` of the nodes in
// intern/node and of `geometry_tag_to_component` (v5.3.1).

//! Tagging: what was changed, from the `IDRecalcFlag`s that editing code gives to the operations that
//! have to run again.

use crate::builder::eval_copy_is_needed;
use crate::depsgraph::Depsgraph;
use crate::node::*;
use blenkernel::bmain::{IdRef, Main};
use blenkernel::dna_enums::*;
use dna::{Object, Ptr};
use std::sync::atomic::Ordering;

/// `eUpdateSource`: why something is tagged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateSource {
    /// The time changed.
    Time,
    /// The user changed it.
    UserEdit,
    /// The relations were made again.
    Relations,
    /// It became visible.
    Visibility,
    /// Something else that evaluating does is wanted, as baking.
    SideEffectRequest,
}

/// `geometry_tag_to_component`: the component that has the geometry of an ID.
pub(crate) fn geometry_tag_to_component(main: &Main, id: IdRef) -> Option<NodeType> {
    let data = &main.id(id)?.data;
    Some(match &data.code {
        b"OB" => {
            let ob = data.own::<Object>()?;
            match i32::from(ob.r#type) {
                OB_EMPTY if !ob.modifiers.first_.is_null() => NodeType::Geometry,
                OB_MESH | OB_CURVES_LEGACY | OB_SURF | OB_FONT | OB_LATTICE | OB_MBALL | OB_CURVES | OB_POINTCLOUD
                | OB_VOLUME | OB_GREASE_PENCIL => NodeType::Geometry,
                OB_ARMATURE => NodeType::EvalPose,
                _ => return None,
            }
        }
        b"ME" | b"CU" | b"LT" | b"MB" | b"CV" | b"PT" | b"VO" | b"GR" | b"GD" | b"GP" => NodeType::Geometry,
        b"LP" | b"PL" | b"MS" => NodeType::Parameters,
        _ => return None,
    })
}

/// `depsgraph_tag_to_component_opcode`: what a flag stands for on an ID of a type.
fn component_of_tag(main: &Main, id: IdRef, code: [u8; 2], tag: u32) -> Option<(NodeType, Option<OperationCode>)> {
    Some(match tag {
        ID_RECALC_TRANSFORM => (NodeType::Transform, None),
        ID_RECALC_GEOMETRY => (geometry_tag_to_component(main, id)?, None),
        ID_RECALC_ANIMATION => (NodeType::Animation, None),
        ID_RECALC_PSYS_REDO | ID_RECALC_PSYS_RESET | ID_RECALC_PSYS_CHILD | ID_RECALC_PSYS_PHYS => {
            if &code == b"PA" {
                // The settings have an operation for starting over.
                let reset = (tag == ID_RECALC_PSYS_RESET).then_some(OperationCode::ParticleSettingsReset);
                (NodeType::ParticleSettings, reset)
            } else {
                (NodeType::ParticleSystem, None)
            }
        }
        ID_RECALC_SYNC_TO_EVAL => (NodeType::CopyOnEval, None),
        ID_RECALC_SHADING => (NodeType::Shading, None),
        ID_RECALC_SELECT => match &code {
            // Selection of objects is in the view layer.
            b"SC" => (NodeType::LayerCollections, Some(OperationCode::ViewLayerEval)),
            b"OB" => (NodeType::ObjectFromLayer, Some(OperationCode::ObjectFromLayerEntry)),
            b"ME" | b"CU" | b"MB" | b"LT" | b"GD" | b"CV" | b"PT" | b"VO" => {
                (NodeType::BatchCache, Some(OperationCode::GeometrySelectUpdate))
            }
            _ => (NodeType::CopyOnEval, Some(OperationCode::CopyOnEval)),
        },
        ID_RECALC_BASE_FLAGS => match &code {
            b"SC" => (NodeType::LayerCollections, Some(OperationCode::ViewLayerEval)),
            b"OB" => (NodeType::ObjectFromLayer, Some(OperationCode::ObjectBaseFlags)),
            _ => return None,
        },
        ID_RECALC_POINT_CACHE => (NodeType::PointCache, None),
        ID_RECALC_SEQUENCER_STRIPS => (NodeType::Sequencer, None),
        ID_RECALC_FRAME_CHANGE
        | ID_RECALC_AUDIO_FPS
        | ID_RECALC_AUDIO_VOLUME
        | ID_RECALC_AUDIO_MUTE
        | ID_RECALC_AUDIO_LISTENER
        | ID_RECALC_AUDIO => (NodeType::Audio, None),
        ID_RECALC_PARAMETERS | ID_RECALC_SOURCE => (NodeType::Parameters, None),
        ID_RECALC_NTREE_OUTPUT => (NodeType::NtreeOutput, Some(OperationCode::NtreeOutput)),
        ID_RECALC_HIERARCHY => (NodeType::Hierarchy, Some(OperationCode::Hierarchy)),
        ID_RECALC_COMPOSITOR => (NodeType::Compositor, Some(OperationCode::CompositorEval)),
        // The editors' and undo's own.
        _ => return None,
    })
}

/// `deg_recalc_flags_for_legacy_zero`: what a tag without flags means.
fn flags_for_zero() -> u32 {
    let provisions = ID_RECALC_PROVISION_28 | ID_RECALC_PROVISION_29 | ID_RECALC_PROVISION_30 | ID_RECALC_PROVISION_31;
    ID_RECALC_ALL
        & !(ID_RECALC_PSYS_ALL
            | ID_RECALC_ANIMATION
            | ID_RECALC_FRAME_CHANGE
            | ID_RECALC_SOURCE
            | ID_RECALC_EDITORS
            | provisions)
}

/// The node tree that is part of an ID (`bke::node_tree_from_id`).
fn node_tree_of(main: &Main, id: IdRef) -> Option<IdRef> {
    let data = &main.id(id)?.data;
    let tree: Ptr = match &data.code {
        b"MA" => data.own::<dna::Material>()?.nodetree,
        b"WO" => data.own::<dna::World>()?.nodetree,
        b"LA" => data.own::<dna::Light>()?.nodetree,
        b"TE" => data.own::<dna::Tex>()?.nodetree,
        b"LS" => data.own::<dna::FreestyleLineStyle>()?.nodetree,
        b"SC" => data.own::<dna::Scene>()?.nodetree,
        _ => return None,
    };
    main.find(tree)
}

/// `DEG_id_tag_update`: tells all graphs of a Main that an ID was changed, with `IDRecalcFlag`s for
/// what.
pub fn id_tag_update<'g>(main: &mut Main, graphs: impl IntoIterator<Item = &'g mut Depsgraph>, id: IdRef, flags: u32) {
    for graph in graphs {
        graph.id_tag_update(main, id, flags, UpdateSource::UserEdit);
    }
    if let Some(id) = main.id_mut(id) {
        id.recalc |= if flags == 0 { flags_for_zero() } else { flags };
        id.recalc_after_undo_push |= if flags == 0 { flags_for_zero() } else { flags };
    }
}

/// `BKE_main_collection_sync_remap`: for after objects or collections were hidden, added or put elsewhere.
/// All view layers are made again, and what is evaluated of all collections and scenes.
pub fn collection_sync_remap(main: &mut Main, graphs: &mut [&mut Depsgraph]) {
    main.view_layers_need_resync();
    // `BKE_main_collections_object_cache_free`: first the collections, for what is in them.
    let scenes = main.ids(*b"SC").iter().filter_map(|s| main.find(main.own::<dna::Scene>(*s)?.master_collection));
    let collections: Vec<IdRef> = scenes.chain(main.ids(*b"GR").iter().copied()).collect();
    for id in collections {
        let flags = ID_RECALC_HIERARCHY | ID_RECALC_GEOMETRY;
        id_tag_update(main, graphs.iter_mut().map(|g| &mut **g), id, flags);
    }
    let mut ids = Vec::new();
    for scene in main.ids(*b"SC") {
        let master = main.own::<dna::Scene>(*scene).and_then(|s| main.find(s.master_collection));
        ids.extend(master);
        ids.push(*scene);
    }
    ids.extend(main.ids(*b"GR"));
    for id in ids {
        id_tag_update(main, graphs.iter_mut().map(|g| &mut **g), id, ID_RECALC_SYNC_TO_EVAL);
    }
}

impl Depsgraph {
    /// `OperationNode::tag_update`.
    pub(crate) fn operation_tag_update(&mut self, op: u32, source: UpdateSource) {
        if self.op_flag(op) & op_flag::IN_ENTRY_TAGS == 0 {
            self.set_op_flag(op, op_flag::IN_ENTRY_TAGS, 0);
            self.entry_tags.push(op);
        }
        if self.operation(op).is_some_and(|o| o.opcode == OperationCode::Visibility) {
            // Visibility is passed on again, also when it isn't animated.
            self.need_update_nodes_visibility.store(true, Ordering::Relaxed);
        }
        let user = if source == UpdateSource::UserEdit { op_flag::USER_MODIFIED } else { 0 };
        self.set_needs_update(op, op_flag::DIRECTLY_MODIFIED | user);
    }

    /// `ComponentNode::tag_update`.
    fn component_tag_update(&mut self, component: u32, source: UpdateSource) {
        let count = self.component(component).map_or(0, |c| c.operations.len());
        for i in 0..count {
            if let Some(op) = self.component(component).and_then(|c| c.operations.get(i).copied()) {
                self.operation_tag_update(op, source);
            }
        }
    }

    /// `depsgraph_id_tag_copy_on_write`.
    fn tag_copy_on_eval(&mut self, id_node: u32, source: UpdateSource) {
        if let Some(c) = self.find_component(id_node, NodeType::CopyOnEval, "") {
            self.component_tag_update(c, source);
        }
    }

    /// `ComponentNode::need_tag_cow_before_update`: whether the ID is copied again before a component
    /// of it is updated.
    fn needs_copy_before_update(&self, kind: NodeType, node: &IdNode) -> bool {
        match kind {
            NodeType::BatchCache
            | NodeType::Shading
            | NodeType::ObjectFromLayer
            | NodeType::Hierarchy
            | NodeType::Visibility => false,
            // Properties of meshes are copied alone.
            NodeType::Parameters => &node.code != b"ME",
            // A new frame doesn't change the scene.
            NodeType::Audio => node.recalc != ID_RECALC_FRAME_CHANGE,
            _ => true,
        }
    }

    /// `depsgraph_tag_component`.
    fn tag_component(&mut self, id_node: u32, kind: NodeType, opcode: Option<OperationCode>, source: UpdateSource) {
        let explicit = |g: &mut Depsgraph| {
            if let Some(n) = g.id_nodes.get_mut(id_node as usize) {
                n.is_cow_explicitly_tagged = true;
            }
        };
        // An animation component doesn't exist without animation; the copy is made again, as it may have
        // been there.
        let Some(component) = self.find_component(id_node, kind, "") else {
            if kind == NodeType::Animation {
                explicit(self);
                self.tag_copy_on_eval(id_node, source);
            }
            return;
        };
        match opcode {
            None => self.component_tag_update(component, source),
            Some(opcode) => {
                if let Some(op) = self.find_operation(component, opcode, "", -1) {
                    self.operation_tag_update(op, source);
                }
            }
        }
        if self.id_nodes.get(id_node as usize).is_some_and(|n| self.needs_copy_before_update(kind, n)) {
            self.tag_copy_on_eval(id_node, source);
        }
        if kind == NodeType::CopyOnEval {
            explicit(self);
        }
    }

    /// `deg_graph_id_tag_legacy_compat`: geometry of an object is that of its data, and of its shape
    /// keys.
    fn tag_legacy_compat(&mut self, main: &mut Main, id: IdRef, tag: u32, source: UpdateSource) {
        if tag != ID_RECALC_GEOMETRY && tag != 0 {
            return;
        }
        let Some(data) = main.id(id).map(|id| &id.data) else { return };
        let of = match &data.code {
            b"OB" => data.own::<Object>().map(|o| o.data),
            b"ME" => data.own::<dna::Mesh>().map(|m| m.key),
            b"LT" => data.own::<dna::Lattice>().map(|l| l.key),
            b"CU" => data.own::<dna::Curve>().map(|c| c.key),
            _ => None,
        };
        if let Some(of) = of.and_then(|p| main.find(p)) {
            self.id_tag_update(main, of, 0, source);
        }
    }

    /// `graph_id_tag_update_single_flag`.
    fn tag_single_flag(&mut self, main: &mut Main, id: IdRef, id_node: Option<u32>, tag: u32, source: UpdateSource) {
        let code = main.id(id).map_or([0; 2], |id| id.data.code);
        let Some((kind, opcode)) = component_of_tag(main, id, code, tag) else { return };
        let Some(id_node) = id_node else { return };
        if let Some(n) = self.id_nodes.get_mut(id_node as usize) {
            n.recalc |= kind.id_recalc_tag();
        }
        self.tag_component(id_node, kind, opcode, source);
        self.tag_legacy_compat(main, id, tag, source);
    }

    /// `graph_id_tag_update`: an ID was changed, with `IDRecalcFlag`s for what; 0 for everything.
    pub fn id_tag_update(&mut self, main: &mut Main, id: IdRef, flags: u32, source: UpdateSource) {
        if self.is_evaluating {
            // Tagging while evaluating isn't allowed.
            return;
        }
        let Some(code) = main.id(id).map(|id| id.data.code) else { return };
        let id_node = self.find_id_node(id);
        self.id_type_tag(code);
        if let (0, Some(node)) = (flags, id_node) {
            // `deg_graph_node_tag_zero`.
            if let Some(n) = self.id_nodes.get_mut(node as usize) {
                n.recalc |= flags_for_zero();
            }
            let comps = self.id_nodes.get(node as usize).map_or(Vec::new(), |n| n.components.clone());
            for c in comps {
                match self.component(c).map(|c| c.kind) {
                    // Values set by hand would be lost.
                    Some(NodeType::Animation) | None => continue,
                    Some(NodeType::CopyOnEval) => {
                        if let Some(n) = self.id_nodes.get_mut(node as usize) {
                            n.is_cow_explicitly_tagged = true;
                        }
                    }
                    _ => {}
                }
                self.component_tag_update(c, source);
            }
            self.tag_legacy_compat(main, id, 0, source);
        }
        if let Some(n) = id_node.and_then(|n| self.id_nodes.get_mut(n as usize)) {
            n.recalc |= flags;
        }
        // The original remembers until the active graph was evaluated.
        if source == UpdateSource::UserEdit
            && self.is_active
            && let Some(id) = main.id_mut(id)
        {
            id.recalc |= if flags == 0 { flags_for_zero() } else { flags };
        }
        for bit in (0..u32::BITS).map(|b| 1 << b).filter(|b| flags & b != 0) {
            self.tag_single_flag(main, id, id_node, bit, source);
        }
        // Embedded node trees (`id_tag_update_ntree_special`).
        if let Some(tree) = node_tree_of(main, id) {
            self.id_tag_update(main, tree, flags, source);
        }
        // Direct changes by the user make point caches start over.
        if source == UpdateSource::UserEdit && flags != ID_RECALC_SHADING {
            self.tag_single_flag(main, id, id_node, ID_RECALC_POINT_CACHE, source);
        }
        // `deg_graph_tag_parameters_if_needed`: most changes are changes of properties.
        let others = flags
            & !(ID_RECALC_SYNC_TO_EVAL
                | ID_RECALC_SELECT
                | ID_RECALC_BASE_FLAGS
                | ID_RECALC_SHADING
                | ID_RECALC_FRAME_CHANGE);
        if others != 0 && flags & ID_RECALC_PARAMETERS == 0 {
            self.tag_single_flag(main, id, id_node, ID_RECALC_PARAMETERS, source);
        }
    }

    /// `DEG_graph_id_type_tag`.
    pub(crate) fn id_type_tag(&mut self, code: [u8; 2]) {
        let mut tag = |code| {
            if !self.id_type_updated.contains(&code) {
                self.id_type_updated.push(code);
            }
        };
        if &code == b"NT" {
            // Node trees are parts of these; nobody asks for the trees.
            [*b"MA", *b"TE", *b"LA", *b"WO", *b"SC"].into_iter().for_each(&mut tag);
        }
        tag(code);
    }

    /// `DEG_graph_time_tag_update`.
    pub fn time_tag_update(&mut self) {
        self.is_time_tagged = true;
    }

    /// `DEG_graph_tag_relations_update`: the graph has to be built again.
    pub fn tag_relations_update(&mut self, main: &mut Main) {
        self.need_update_relations = true;
        // New bases mean a new list of them.
        if self.find_id_node(self.scene).is_some() {
            let flags = ID_RECALC_BASE_FLAGS | ID_RECALC_HIERARCHY;
            self.id_tag_update(main, self.scene, flags, UpdateSource::Relations);
        }
    }

    /// `DEG_graph_tag_on_visible_update`: IDs that are seen for the first time, or again, are tagged
    /// before the next evaluation; with `do_time` also their animation.
    pub fn tag_on_visible_update(&mut self, do_time: bool) {
        self.need_tag_id_on_graph_visibility_update = true;
        self.need_tag_id_on_graph_visibility_time_update |= do_time;
    }

    /// `graph_tag_ids_for_visible_update`.
    pub(crate) fn tag_ids_for_visible_update(&mut self, main: &mut Main) {
        if !self.need_tag_id_on_graph_visibility_update {
            return;
        }
        let do_time = self.need_tag_id_on_graph_visibility_time_update;
        for i in 0..self.id_nodes.len() as u32 {
            let Some(node) = self.id_nodes.get(i as usize) else { continue };
            if node.visible_components_mask == 0 {
                // Nobody sees it yet.
                continue;
            }
            let (id, code) = (node.id, node.code);
            let mut flags = 0;
            if !self.is_expanded(i) {
                flags |= ID_RECALC_SYNC_TO_EVAL;
                if do_time && crate::builder::anim_data::anim_data(main, id).is_some() {
                    flags |= ID_RECALC_ANIMATION;
                }
            } else if node.visible_components_mask == node.previously_visible_components_mask {
                // The same of it is seen as before.
                continue;
            }
            // Only the objects' transform and geometry is evaluated later, when they are seen.
            if &code == b"OB" {
                flags |= ID_RECALC_TRANSFORM | ID_RECALC_GEOMETRY;
            }
            if eval_copy_is_needed(code) || flags != 0 {
                self.id_tag_update(main, id, flags, UpdateSource::Visibility);
            }
            if &code == b"SC" {
                // All of the scene.
                let comps = self.id_nodes.get(i as usize).map_or(Vec::new(), |n| n.components.clone());
                comps.into_iter().for_each(|c| self.component_tag_update(c, UpdateSource::Visibility));
            }
            if let Some(n) = self.id_nodes.get_mut(i as usize) {
                n.previously_visible_components_mask = n.visible_components_mask;
            }
        }
        self.need_tag_id_on_graph_visibility_update = false;
        self.need_tag_id_on_graph_visibility_time_update = false;
    }

    /// `DEG_ids_clear_recalc`: what changed was looked at. With `backup` it can be brought back.
    pub fn ids_clear_recalc(&mut self, main: &mut Main, backup: bool) {
        if self.id_type_updated.is_empty() {
            return;
        }
        for node in &mut self.id_nodes {
            if backup {
                node.recalc_backup |= node.recalc;
            }
            node.is_user_modified = false;
            node.is_cow_explicitly_tagged = false;
            node.recalc = 0;
            if self.is_active
                && let Some(id) = main.id_mut(node.id)
            {
                id.recalc = 0;
            }
        }
        for c in &mut self.components {
            c.is_user_modified = false;
        }
        if backup {
            let updated = std::mem::take(&mut self.id_type_updated);
            for code in updated {
                if !self.id_type_updated_backup.contains(&code) {
                    self.id_type_updated_backup.push(code);
                }
            }
        }
        self.id_type_updated.clear();
    }

    /// `DEG_ids_restore_recalc`.
    pub fn ids_restore_recalc(&mut self) {
        for node in &mut self.id_nodes {
            node.recalc |= std::mem::take(&mut node.recalc_backup);
        }
        for code in std::mem::take(&mut self.id_type_updated_backup) {
            self.id_type_tag(code);
        }
    }
}
