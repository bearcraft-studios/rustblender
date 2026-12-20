// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/depsgraph/intern/builder/deg_builder_relations_scene.cc,
// deg_builder_relations_view_layer.cc and the sequencer's part of deg_builder_relations.cc (v5.3.1).

//! The relations of scenes: the view layer, its collections, the sequencer, the compositor.

use super::relations::{RelationBuilder, comp, op};
use super::{lookup, strips, tag};
use crate::node::*;
use blenkernel::bmain::IdRef;
use blenkernel::dna_enums::*;
use blenkernel::layer::{LayerCollection, view_layer_default_render, view_layer_find};
use dna::{Ptr, Scene, SceneCompositorEffect, TimeMarker, ViewLayer};

impl RelationBuilder<'_> {
    /// `build_view_layer`.
    pub(super) fn build_view_layer(&mut self, scene: IdRef, view_layer: Ptr, linked_state: LinkedState) {
        let Some((data, sc)) = self.data(scene).and_then(|d| Some((d, d.own::<Scene>()?))) else { return };
        self.base.scene = Some(scene);
        let layer = self.layer_bases(scene, view_layer);
        for base in &layer.bases {
            if self.need_pull_base_into_graph(base) {
                self.build_object_from_view_layer_base(base.object);
            }
        }
        // `build_view_layer_collections`.
        self.build_layer_collections(&layer.collections, scene);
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
        main.ids(*b"MC").iter().for_each(|id| self.build_generic_id(*id));
        if let Some(vl) = data.one::<ViewLayer>(view_layer) {
            if let Some(material) = self.find(vl.mat_override) {
                self.build_material(material, None);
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
        self.build_scene_compositor(scene);
        // The scene's last step comes after the view layer.
        self.build_scene_parameters(scene);
        let from = op(scene, NodeType::LayerCollections, OperationCode::ViewLayerEval);
        self.relate(&from, &comp(scene, NodeType::Scene), "View Layer -> Scene Eval");
        if linked_state == LinkedState::Directly {
            self.build_scene_audio(scene);
            self.build_scene_sequencer(scene);
        }
        // The scene in the background.
        if let Some(set) = self.find(sc.set)
            && let Some(layer) = view_layer_default_render(self.main, set)
            // A damaged file can have scenes in a circle.
            && !self.built.check_is_built_and_tag(set, tag::SET_SCENE)
        {
            self.build_view_layer(set, layer, LinkedState::ViaSet);
        }
    }

    /// `build_layer_collections`, under the ID whose hierarchy they are in.
    fn build_layer_collections(&mut self, collections: &[LayerCollection], parent: IdRef) {
        let hide = if self.is_viewport() { COLLECTION_HIDE_VIEWPORT } else { COLLECTION_HIDE_RENDER };
        for lc in collections {
            let flag = self.own::<dna::Collection>(lc.collection).map_or(0, |c| i32::from(c.flag));
            if flag & hide != 0 {
                continue;
            }
            let mut below = parent;
            if lc.flag & LAYER_COLLECTION_EXCLUDE == 0 {
                self.build_collection(true, lc.collection);
                let to = comp(lc.collection, NodeType::Hierarchy);
                let check = relation_flag::CHECK_BEFORE_ADD;
                self.add(&comp(parent, NodeType::Hierarchy), &to, "Collection hierarchy", check);
                below = lc.collection;
            }
            self.build_layer_collections(&lc.children, below);
        }
    }

    /// `build_scene_render`.
    pub(super) fn build_scene_render(&mut self, scene: IdRef, view_layer: Ptr) {
        let Some(sc) = self.own::<Scene>(scene) else { return };
        self.base.scene = Some(scene);
        self.build_scene_parameters(scene);
        self.build_animdata(scene);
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
        camera.into_iter().chain(others).for_each(|c| self.build_object(c));
    }

    /// `build_scene_parameters`.
    pub(super) fn build_scene_parameters(&mut self, scene: IdRef) {
        if self.built.check_is_built_and_tag(scene, tag::PARAMETERS) {
            return;
        }
        self.build_id_properties(scene);
        self.build_parameters(scene);
        let exit = op(scene, NodeType::Parameters, OperationCode::ParametersExit);
        self.relate(&exit, &comp(scene, NodeType::Scene), "Parameters -> Scene Eval");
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
        let Some((data, sc)) = self.data(scene).and_then(|d| Some((d, d.own::<Scene>()?))) else { return };
        for (_, effect) in data.list::<SceneCompositorEffect>(sc.compositor_effects) {
            let Some(tree) = self.find(effect.node_group) else { continue };
            let from = op(tree, NodeType::NtreeOutput, OperationCode::NtreeOutput);
            self.relate(&from, &comp(scene, NodeType::Compositor), "NTree Output -> Compositor");
            self.build_nodetree(tree);
            if let Some(node) = self.entry_of(&from) {
                self.compositor_update_depsgraph(scene, data, effect, node);
            }
        }
    }

    /// `build_scene_sequencer`.
    fn build_scene_sequencer(&mut self, scene: IdRef) {
        let Some(data) = self.data(scene).filter(|d| strips::has_editing(d)) else { return };
        if self.built.check_is_built_and_tag(scene, tag::SCENE_SEQUENCER) {
            return;
        }
        self.build_scene_audio(scene);
        let sequencer = comp(scene, NodeType::Sequencer);
        let mut has_audio_strips = false;
        // `strip_build_prop_cb`.
        for strip in strips::all(data) {
            self.build_idproperties(scene, strip.prop);
            self.build_idproperties(scene, strip.system_properties);
            if let Some(sound) = self.find(strip.sound) {
                self.build_sound(sound);
                self.relate(&comp(sound, NodeType::Audio), &sequencer, "Sound -> Sequencer");
                has_audio_strips = true;
            }
            if let Some(used) = self.find(strip.scene) {
                self.build_scene_parameters(used);
                // Scenes have speakers.
                has_audio_strips = true;
                if strip.r#type as i32 == STRIP_TYPE_SCENE {
                    if strip.flag as i32 & SEQ_SCENE_STRIPS != 0 {
                        self.build_scene_sequencer(used);
                        let name = "Sequence Scene Audio -> Sequencer";
                        self.relate(&comp(used, NodeType::Audio), &sequencer, name);
                        self.relate(&comp(used, NodeType::Sequencer), &sequencer, "Sequence Scene -> Sequencer");
                    }
                    let name = data.string(strip.scene_view_layer_name);
                    let layer = view_layer_find(self.main, used, &name);
                    if let Some(layer) = layer.or_else(|| view_layer_default_render(self.main, used)) {
                        self.build_scene_speakers(used, layer);
                    }
                }
            }
            let effect = data.one::<dna::CompositorEffectVars>(strip.effectdata).map(|v| v.node_group);
            for group in strips::node_groups(data, strip) {
                let Some(tree) = self.find(group) else { continue };
                self.build_nodetree(tree);
                let from = op(tree, NodeType::NtreeOutput, OperationCode::NtreeOutput);
                let is_effect = effect == Some(group);
                let name = if is_effect { "Effect's Node Group" } else { "Modifier's Node Group" };
                self.relate(&from, &sequencer, name);
            }
        }
        if has_audio_strips {
            self.relate(&sequencer, &comp(scene, NodeType::Audio), "Sequencer -> Audio");
        }
    }

    /// `build_scene_audio`.
    fn build_scene_audio(&mut self, scene: IdRef) {
        let key = |opcode| op(scene, NodeType::Audio, opcode);
        let volume = key(OperationCode::AudioVolume);
        self.relate(&key(OperationCode::AudioEntry), &volume, "Audio Entry -> Volume");
        self.relate(&volume, &key(OperationCode::SoundEval), "Audio Volume -> Sound");
        if self.own::<Scene>(scene).is_some_and(|s| i32::from(s.audio.flag) & AUDIO_VOLUME_ANIMATED != 0) {
            self.relate(&comp(scene, NodeType::Animation), &volume, "Animation -> Audio Volume");
        }
    }

    /// `build_scene_speakers`.
    fn build_scene_speakers(&mut self, scene: IdRef, view_layer: Ptr) {
        for base in &self.layer_bases(scene, view_layer).bases {
            if self.object_type(base.object) == OB_SPEAKER && self.need_pull_base_into_graph(base) {
                self.build_object(base.object);
            }
        }
    }
}
