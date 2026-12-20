// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/depsgraph/intern/builder/deg_builder_nodes_scene.cc,
// deg_builder_nodes_view_layer.cc and the sequencer's part of deg_builder_nodes.cc (v5.3.1).

//! The nodes of scenes: the view layer with its objects and collections, the sequencer, the
//! compositor.

use super::nodes::NodeBuilder;
use super::{lookup, strips, tag};
use crate::node::*;
use blenkernel::bmain::IdRef;
use blenkernel::dna_enums::*;
use blenkernel::layer::{LayerCollection, view_layer_default_render, view_layer_find};
use dna::{Ptr, Scene, SceneCompositorEffect, TimeMarker, ViewLayer};

impl NodeBuilder<'_> {
    /// `build_view_layer`.
    pub(super) fn build_view_layer(&mut self, scene: IdRef, view_layer: Ptr, linked_state: LinkedState) {
        let Some((data, sc)) = self.data(scene).and_then(|d| Some((d, d.own::<Scene>()?))) else { return };
        if let Some(node) = self.node_mut(scene) {
            node.linked_state = linked_state;
        }
        self.add_operation(scene, NodeType::Hierarchy, OperationCode::Hierarchy, EvalOp::Noop);
        self.base.scene = Some(scene);

        // The objects' places among the bases that are in the graph, as the evaluated scene has them.
        let mut index = 0;
        let layer = self.layer_bases(scene, view_layer);
        for base in &layer.bases {
            if !self.need_pull_base_into_graph(base) {
                continue;
            }
            self.build_object(Some(index), base.object, linked_state, true);
            index += 1;
            if !self.graph.has_animated_visibility {
                self.graph.has_animated_visibility = self.is_object_visibility_animated(base.object);
            }
        }
        self.build_layer_collections(&layer.collections);
        self.build_scene_camera(scene);
        if !sc.rigidbody_world.is_null() {
            self.build_rigidbody(scene);
        }
        if !sc.adt.is_null() {
            self.build_animdata(scene);
        }
        if let Some(world) = self.find(sc.world) {
            self.build_world(world);
        }
        let main = self.main;
        main.ids(*b"CF").iter().for_each(|id| self.build_cachefile(*id));
        main.ids(*b"MS").iter().for_each(|id| self.build_mask(*id));
        main.ids(*b"MC").iter().for_each(|id| self.build_movieclip(*id));
        if let Some(vl) = data.one::<ViewLayer>(view_layer) {
            if let Some(material) = self.find(vl.mat_override) {
                self.build_material(material);
            }
            if let Some(world) = self.find(vl.world_override) {
                self.build_world(world);
            }
            for (_, set) in data.list::<dna::FreestyleLineSet>(vl.freestyle_config.linesets) {
                if let Some(group) = self.find(set.group) {
                    self.build_collection(false, group);
                }
                if let Some(style) = self.find(set.linestyle) {
                    self.build_freestyle_linestyle(style);
                }
            }
        }
        if linked_state == LinkedState::Directly {
            self.build_scene_audio(scene);
            self.build_scene_sequencer(scene);
        }
        // Collections.
        self.add_operation(scene, NodeType::LayerCollections, OperationCode::ViewLayerEval, EvalOp::ViewLayer);
        self.build_scene_compositor(scene);
        self.build_scene_parameters(scene);
        // The scene in the background.
        if let Some(set) = self.find(sc.set)
            && let Some(layer) = view_layer_default_render(self.main, set)
            // A damaged file can have scenes in a circle.
            && !self.built.check_is_built_and_tag(set, tag::SET_SCENE)
        {
            self.build_view_layer(set, layer, LinkedState::ViaSet);
        }
    }

    /// `build_layer_collections`.
    fn build_layer_collections(&mut self, collections: &[LayerCollection]) {
        let hide = if self.is_viewport() { COLLECTION_HIDE_VIEWPORT } else { COLLECTION_HIDE_RENDER };
        for lc in collections {
            let flag = self.own::<dna::Collection>(lc.collection).map_or(0, |c| i32::from(c.flag));
            if flag & hide != 0 {
                continue;
            }
            if lc.flag & LAYER_COLLECTION_EXCLUDE == 0 {
                self.build_collection(true, lc.collection);
            }
            self.build_layer_collections(&lc.children);
        }
    }

    /// `build_scene_render`.
    pub(super) fn build_scene_render(&mut self, scene: IdRef, view_layer: Ptr) {
        let Some(sc) = self.own::<Scene>(scene) else { return };
        self.base.scene = Some(scene);
        if let Some(node) = self.node_mut(scene) {
            node.linked_state = LinkedState::Directly;
        }
        self.build_animdata(scene);
        self.build_scene_parameters(scene);
        self.build_scene_audio(scene);
        if sc.r.scemode & R_DOCOMP != 0 {
            self.build_scene_compositor(scene);
        }
        if sc.r.scemode & R_DOSEQ != 0 {
            self.build_scene_sequencer(scene);
            self.build_scene_speakers(scene, view_layer);
        }
        self.build_scene_camera(scene);
    }

    /// `build_scene_camera`.
    fn build_scene_camera(&mut self, scene: IdRef) {
        let camera = self.own::<Scene>(scene).and_then(|s| self.find(s.camera));
        let others = lookup::marker_cameras(self.main, scene);
        for camera in camera.into_iter().chain(others) {
            self.build_object(None, camera, LinkedState::Indirectly, true);
        }
    }

    /// `build_scene_parameters`.
    pub(super) fn build_scene_parameters(&mut self, scene: IdRef) {
        if self.built.check_is_built_and_tag(scene, tag::PARAMETERS) {
            return;
        }
        self.build_parameters(scene);
        self.build_id_properties(scene);
        self.add_operation(scene, NodeType::Scene, OperationCode::SceneEval, EvalOp::Noop);
        let Some((data, sc)) = self.data(scene).and_then(|d| Some((d, d.own::<Scene>()?))) else { return };
        for (_, marker) in data.list::<TimeMarker>(sc.markers) {
            self.build_idproperties(scene, marker.prop);
        }
    }

    /// `build_scene_compositor`.
    fn build_scene_compositor(&mut self, scene: IdRef) {
        if self.built.check_is_built_and_tag(scene, tag::SCENE_COMPOSITOR) {
            return;
        }
        // The compositor isn't evaluated here.
        self.add_operation(scene, NodeType::Compositor, OperationCode::CompositorEval, EvalOp::Nothing);
        let Some((data, sc)) = self.data(scene).and_then(|d| Some((d, d.own::<Scene>()?))) else { return };
        for (_, effect) in data.list::<SceneCompositorEffect>(sc.compositor_effects) {
            let Some(tree) = self.find(effect.node_group) else { continue };
            self.build_nodetree(tree);
            self.build_idproperties(scene, effect.system_properties);
        }
    }

    /// `build_scene_sequencer`.
    fn build_scene_sequencer(&mut self, scene: IdRef) {
        let Some(data) = self.data(scene).filter(|d| strips::has_editing(d)) else { return };
        if self.built.check_is_built_and_tag(scene, tag::SCENE_SEQUENCER) {
            return;
        }
        self.build_scene_audio(scene);
        self.add_operation(scene, NodeType::Sequencer, OperationCode::SequencesEval, EvalOp::SequencerStrips);
        // `strip_node_build_cb`.
        for strip in strips::all(data) {
            self.build_idproperties(scene, strip.prop);
            self.build_idproperties(scene, strip.system_properties);
            if let Some(sound) = self.find(strip.sound) {
                self.build_sound(sound);
            }
            if let Some(used) = self.find(strip.scene) {
                self.build_scene_parameters(used);
                if strip.r#type as i32 == STRIP_TYPE_SCENE {
                    if strip.flag as i32 & SEQ_SCENE_STRIPS != 0 {
                        self.build_scene_sequencer(used);
                    }
                    let name = data.string(strip.scene_view_layer_name);
                    let layer = view_layer_find(self.main, used, &name);
                    if let Some(layer) = layer.or_else(|| view_layer_default_render(self.main, used)) {
                        self.build_scene_speakers(used, layer);
                    }
                }
            }
            for group in strips::node_groups(data, strip) {
                if let Some(tree) = self.find(group) {
                    self.build_nodetree(tree);
                }
            }
        }
    }

    /// `build_scene_audio`.
    fn build_scene_audio(&mut self, scene: IdRef) {
        if self.built.check_is_built_and_tag(scene, tag::SCENE_AUDIO) {
            return;
        }
        let kind = NodeType::Audio;
        let op = self.add_operation(scene, kind, OperationCode::AudioEntry, EvalOp::Noop);
        self.set_as_entry(op);
        self.add_operation(scene, kind, OperationCode::SoundEval, EvalOp::Noop);
        self.add_operation(scene, kind, OperationCode::AudioVolume, EvalOp::AudioVolume);
    }

    /// `build_scene_speakers`.
    fn build_scene_speakers(&mut self, scene: IdRef, view_layer: Ptr) {
        for base in &self.layer_bases(scene, view_layer).bases {
            if self.object_type(base.object) == OB_SPEAKER && self.need_pull_base_into_graph(base) {
                self.build_object(None, base.object, LinkedState::Indirectly, true);
            }
        }
    }
}
