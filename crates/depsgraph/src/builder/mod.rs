// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/depsgraph/intern/builder/deg_builder.cc, deg_builder_cache.cc,
// deg_builder_map.cc, pipeline.cc and its view layer, render, IDs, collection and all objects kinds
// (v5.3.1).

//! Building the graph from the data: first the nodes of everything the view layer shows or needs,
//! then the relations between them, then cycles are broken, what nothing needs is taken out, and what
//! is new or changed is tagged.

pub(crate) mod anim_data;
mod constraints;
mod cycle;
mod foreach_id;
pub(crate) mod lookup;
mod modifiers;
mod nodes;
mod nodes_rig;
mod nodes_scene;
mod physics;
mod pose;
mod relations;
mod relations_drivers;
mod relations_rig;
mod relations_scene;
mod remove_noop;
pub(crate) mod rna;
pub(crate) mod rna_paths;
mod strips;

use crate::depsgraph::{Depsgraph, EvalMode};
use crate::parts::{RnaPointer, RnaProp};
use blenkernel::bmain::{IdRef, Main};
use blenkernel::dna_enums::*;
use blenkernel::layer::{Base, LayerBases};
use dna::{Ptr, str_of};
use rustc_hash::{FxHashMap, FxHashSet};
use std::sync::Arc;

/// Which bases come into the graph, and how much of the scene (`AbstractBuilderPipeline` and its
/// kinds).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pipeline {
    /// `ViewLayerBuilderPipeline`: what the view layer shows.
    ViewLayer,
    /// `AllObjectsBuilderPipeline`: hidden objects too.
    AllObjects,
    /// `RenderBuilderPipeline`: what the compositor and the sequencer need.
    Render,
    /// `FromIDsBuilderPipeline`: some IDs and what they need.
    FromIds(Vec<IdRef>),
    /// `FromCollectionBuilderPipeline`: the objects of a collection and what they need.
    FromCollection(IdRef),
}

/// `BuilderMap`: what was built already, as flags by ID.
#[derive(Default)]
struct BuiltMap(Vec<u16>);

/// `BuilderMap::TAG_*`.
mod tag {
    pub const ANIMATION: u16 = 1 << 0;
    pub const PARAMETERS: u16 = 1 << 1;
    pub const TRANSFORM: u16 = 1 << 2;
    pub const GEOMETRY: u16 = 1 << 3;
    pub const SCENE_COMPOSITOR: u16 = 1 << 4;
    pub const SCENE_SEQUENCER: u16 = 1 << 5;
    pub const SCENE_AUDIO: u16 = 1 << 6;
    pub const COLLECTION_CHILDREN_HIERARCHY: u16 = 1 << 7;
    pub const COLLECTION_PROPERTIES: u16 = 1 << 8;
    /// Built as a background scene.
    pub const SET_SCENE: u16 = 1 << 9;
    /// All ID components have been built.
    pub const COMPLETE: u16 = ANIMATION
        | PARAMETERS
        | TRANSFORM
        | GEOMETRY
        | SCENE_COMPOSITOR
        | SCENE_SEQUENCER
        | SCENE_AUDIO
        | COLLECTION_PROPERTIES;
}

impl BuiltMap {
    fn check_is_built(&self, id: IdRef, tag: u16) -> bool {
        self.0.get(id.0 as usize).is_some_and(|t| t & tag == tag)
    }

    /// Whether it was built, and from now on it is.
    fn check_is_built_and_tag(&mut self, id: IdRef, tag: u16) -> bool {
        let i = id.0 as usize;
        if self.0.len() <= i {
            self.0.resize(i + 1, 0);
        }
        let Some(t) = self.0.get_mut(i) else { return true };
        let was = *t & tag == tag;
        *t |= tag;
        was
    }
}

/// `DepsgraphBuilderCache`: which properties are animated, found out per ID when asked.
#[derive(Default)]
struct Cache {
    of_id: FxHashMap<IdRef, Animated>,
}

/// `AnimatedPropertyStorage`.
#[derive(Default)]
struct Animated {
    is_initialized: bool,
    objects: FxHashSet<Ptr>,
    properties: FxHashSet<(Ptr, String)>,
}

impl Cache {
    /// `ensureInitializedAnimatedPropertyStorage`.
    fn ensure(&mut self, main: &Main, id: IdRef) -> &Animated {
        if !self.of_id.get(&id).is_some_and(|a| a.is_initialized) {
            let mut found: Vec<(RnaPointer, RnaProp)> = Vec::new();
            if let Some(own) = rna_paths::rna_id_pointer(main, id) {
                anim_data::fcurves_id(main, id, &mut |data, fcu| {
                    let path = data.string(fcu.rna_path_ptr);
                    if !path.is_empty()
                        && let Some((ptr, Some(prop))) = rna_paths::resolve(main, &own, &path)
                    {
                        found.push((ptr, prop));
                    }
                });
            }
            for (ptr, prop) in found {
                // Part of another ID can be animated through this one.
                let a = self.of_id.entry(ptr.owner).or_default();
                a.objects.insert(ptr.data);
                a.properties.insert((ptr.data, prop.identifier));
            }
            self.of_id.entry(id).or_default().is_initialized = true;
        }
        self.of_id.entry(id).or_default()
    }

    /// `isPropertyAnimated`.
    fn is_property_animated(&mut self, main: &Main, id: IdRef, data: Ptr, name: &str) -> bool {
        // Most IDs have no animation at all.
        if anim_data::anim_data(main, id).is_none() && !self.of_id.contains_key(&id) {
            return false;
        }
        self.ensure(main, id).properties.contains(&(data, name.to_owned()))
    }

    /// `isAnyPropertyAnimated`.
    fn is_any_property_animated(&mut self, main: &Main, id: IdRef, data: Ptr) -> bool {
        self.ensure(main, id).objects.contains(&data)
    }
}

/// `deg_eval_copy_is_needed` (`ID_TYPE_USE_COPY_ON_EVAL`): whether IDs of a type have evaluated copies.
#[must_use]
pub fn eval_copy_is_needed(code: [u8; 2]) -> bool {
    !matches!(&code, b"LI" | b"SR" | b"VF" | b"BR" | b"WM" | b"PL" | b"PC" | b"WS" | b"IM")
}

/// What both builders share (`DepsgraphBuilder`).
struct Base_<'b> {
    main: &'b Main,
    graph: &'b mut Depsgraph,
    cache: &'b mut Cache,
    pipeline: &'b Pipeline,
    /// The objects that may come in, when only some may.
    filter: Option<&'b FxHashSet<IdRef>>,
    built: BuiltMap,
    scene: Option<IdRef>,
}

impl<'b> Base_<'b> {
    /// The data of an ID.
    fn data(&self, id: IdRef) -> Option<&'b blenkernel::bmain::IdData> {
        self.main.id(id).map(|id| &id.data)
    }

    /// The struct of an ID.
    fn own<T: dna::DnaStruct>(&self, id: IdRef) -> Option<&'b T> {
        self.main.own(id)
    }

    fn code(&self, id: IdRef) -> [u8; 2] {
        self.main.id(id).map_or([0; 2], |id| id.data.code)
    }

    fn find(&self, ptr: Ptr) -> Option<IdRef> {
        self.main.find(ptr)
    }

    fn object_type(&self, id: IdRef) -> i32 {
        self.own::<dna::Object>(id).map_or(OB_EMPTY, |ob| i32::from(ob.r#type))
    }

    fn is_viewport(&self) -> bool {
        self.graph.mode == EvalMode::Viewport
    }

    /// `need_pull_base_into_graph`.
    fn need_pull_base_into_graph(&mut self, base: &Base) -> bool {
        if *self.pipeline == Pipeline::AllObjects {
            return true;
        }
        if self.filter.is_some_and(|f| !f.contains(&base.object)) {
            return false;
        }
        // Enabled bases are always part of the graph.
        let flag = if self.is_viewport() { BASE_ENABLED_VIEWPORT } else { BASE_ENABLED_RENDER };
        if !self.graph.use_visibility_optimization || base.flag & flag != 0 {
            return true;
        }
        // Those whose visibility changes with time too: the graph stays the same over time.
        self.is_object_visibility_animated(base.object)
    }

    fn is_object_visibility_animated(&mut self, ob: IdRef) -> bool {
        let name = if self.is_viewport() { "hide_viewport" } else { "hide_render" };
        let Some(addr) = self.data(ob).map(|d| d.addr) else { return false };
        self.cache.is_property_animated(self.main, ob, addr, name)
    }

    fn is_modifier_visibility_animated(&mut self, ob: IdRef, modifier: Ptr) -> bool {
        let name = if self.is_viewport() { "show_viewport" } else { "show_render" };
        self.cache.is_property_animated(self.main, ob, modifier, name)
    }

    /// `check_pchan_has_bbone`: whether a bone of a pose has bendy segments, or can get them from
    /// animation.
    fn check_pchan_has_bbone(&mut self, ob: IdRef, pchan_name: &str) -> bool {
        let Some(arm) = self.own::<dna::Object>(ob).and_then(|o| self.find(o.data)) else { return false };
        let Some(data) = self.data(arm) else { return false };
        let Some((at, bone)) = find_bone(data, pchan_name) else { return false };
        if bone.segments > 1 {
            return true;
        }
        // Drivers of armatures are often made in the object's animation data.
        self.cache.is_property_animated(self.main, ob, at, "bbone_segments")
            || self.cache.is_property_animated(self.main, arm, at, "bbone_segments")
    }

    /// `get_rna_path_relative_to_scene_camera`.
    fn path_relative_to_scene_camera<'p>(&self, target: &RnaPointer, path: &'p str) -> Option<&'p str> {
        if Some(target.owner) != self.scene || target.kind != crate::parts::RnaType::Scene {
            return None;
        }
        let rest = path.strip_prefix("camera")?;
        match rest.chars().next()? {
            '.' => rest.get(1..),
            '[' => Some(rest),
            _ => None,
        }
    }

    fn layer_bases(&self, scene: IdRef, view_layer: Ptr) -> Arc<LayerBases> {
        self.main.layer_bases(scene, view_layer)
    }
}

/// The bone of an armature with a name (`BKE_armature_find_bone_name`).
pub(crate) fn find_bone<'d>(data: &'d blenkernel::bmain::IdData, name: &str) -> Option<(Ptr, &'d dna::Bone)> {
    fn search<'d>(
        data: &'d blenkernel::bmain::IdData,
        list: dna::ListBase,
        name: &str,
        depth: usize,
    ) -> Option<(Ptr, &'d dna::Bone)> {
        if depth > 256 {
            return None;
        }
        data.list::<dna::Bone>(list).find_map(|(at, b)| {
            if str_of(&b.name) == name { Some((at, b)) } else { search(data, b.childbase, name, depth + 1) }
        })
    }
    search(data, data.own::<dna::bArmature>()?.bonebase, name, 0)
}

impl Depsgraph {
    /// `DEG_graph_build_from_view_layer` and the like: makes the nodes and relations again from the
    /// data. Evaluated copies of IDs that are still in it are kept.
    pub fn build(&mut self, main: &mut Main, pipeline: &Pipeline) {
        self.is_render_pipeline_depsgraph = *pipeline == Pipeline::Render;
        let filter: Option<FxHashSet<IdRef>> = match pipeline {
            Pipeline::FromIds(ids) => Some(ids.iter().copied().collect()),
            Pipeline::FromCollection(collection) => {
                let flag = if self.mode == EvalMode::Render { BASE_ENABLED_RENDER } else { BASE_ENABLED_VIEWPORT };
                Some(
                    blenkernel::collection::collection_object_cache(main, *collection)
                        .iter()
                        .filter(|b| !self.use_visibility_optimization || b.flag & flag != 0)
                        .map(|b| b.object)
                        .collect(),
                )
            }
            _ => None,
        };
        let mut cache = Cache::default();
        nodes::build(main, self, &mut cache, pipeline, filter.as_ref());
        relations::build(main, self, &mut cache, pipeline, filter.as_ref());
        cycle::detect_cycles(self);
        self.build_finalize(main);
        self.tag_on_visible_update(false);
        self.need_update_relations = false;
        self.build_count += 1;
    }

    /// `DEG_graph_relations_update`: builds the graph again when something asked for it.
    pub fn relations_update(&mut self, main: &mut Main) {
        if self.need_update_relations {
            self.build(main, &Pipeline::ViewLayer);
        }
    }

    /// `deg_graph_build_finalize`.
    fn build_finalize(&mut self, main: &mut Main) {
        self.flush_visibility_flags();
        remove_noop::remove_unused_noops(self);
        // IDs are tagged again when they were before the relations were to be updated.
        for i in 0..self.id_nodes.len() as u32 {
            let Some(node) = self.id_nodes.get(i as usize) else { continue };
            let (id, code) = (node.id, node.code);
            let mut flag = 0;
            // The evaluation others need of it changed.
            if node.eval_flags != node.previous_eval_flags {
                flag |= ID_RECALC_TRANSFORM | ID_RECALC_GEOMETRY;
            }
            if node.customdata_masks != node.previous_customdata_masks {
                flag |= ID_RECALC_GEOMETRY;
            }
            let mask = self.visible_components_mask(i);
            if let Some(node) = self.id_nodes.get_mut(i as usize) {
                node.visible_components_mask = mask;
            }
            let is_expanded = self.is_expanded(i);
            if !is_expanded {
                flag |= ID_RECALC_SYNC_TO_EVAL;
                // New in the graph, which is like becoming visible.
                match &code {
                    b"OB" => flag |= ID_RECALC_TRANSFORM | ID_RECALC_GEOMETRY,
                    b"NT" => flag |= ID_RECALC_NTREE_OUTPUT,
                    b"SC" => flag |= ID_RECALC_COMPOSITOR,
                    _ => {}
                }
            } else if &code == b"SC" {
                flag |= ID_RECALC_AUDIO | ID_RECALC_SEQUENCER_STRIPS;
            }
            // What an operator tagged on the original, carried over by undo.
            if self.is_active || !is_expanded {
                flag |= main.id(id).map_or(0, |id| id.recalc);
            }
            if flag != 0 {
                self.id_tag_update(main, id, flag, crate::UpdateSource::Relations);
            }
        }
    }

    /// `IDNode::get_visible_components_mask`.
    fn visible_components_mask(&self, id_node: u32) -> u64 {
        let comps = self.id_nodes.get(id_node as usize).map_or(&[][..], |n| &n.components);
        comps
            .iter()
            .filter_map(|c| self.component(*c))
            .filter(|c| c.possibly_affects_visible_id)
            .fold(0, |m, c| m | 1 << c.kind as u32)
    }

    /// `deg_eval_copy_is_expanded`: the evaluated copy was made. IDs without one are their own.
    pub(crate) fn is_expanded(&self, id_node: u32) -> bool {
        let Some(node) = self.id_nodes.get(id_node as usize) else { return false };
        !eval_copy_is_needed(node.code) || self.eval(id_node).is_some_and(|e| e.is_expanded)
    }
}
