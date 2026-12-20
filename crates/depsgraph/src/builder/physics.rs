// SPDX-FileCopyrightText: 2018 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/depsgraph/intern/depsgraph_physics.cc and
// `BKE_effector_relations_create`, `BKE_collision_relations_create` of
// source/blender/blenkernel/intern/effect.cc and collision.cc (v5.3.1).

//! Force fields and what simulations run into: every object of a collection, or of the view layer, that
//! is one.

use super::relations::{Key, RelationBuilder, comp};
use crate::node::{NodeType, relation_flag};
use blenkernel::bmain::IdRef;
use blenkernel::collection::collection_object_cache;
use blenkernel::dna_enums::*;
use dna::{ModifierData, Object, PartDeflect, Ptr};
use rustc_hash::{FxHashMap, FxHashSet};
use std::rc::Rc;

/// `eModifierType_Collision`.
pub(super) const COLLISION_MODIFIER: i32 = eModifierType_Collision;
/// `OBJECT_MODIFIER_UPDATE_SUBFRAME_RECURSION_DEFAULT`.
const SUBFRAME_RECURSION: i32 = 5;

/// `EffectorRelation`.
pub(super) struct EffectorRelation {
    pub ob: IdRef,
    /// The particle system whose particles have the field.
    pub psys: Option<String>,
    pub forcefield: i32,
    pub shape: i32,
    pub flag: i32,
    pub tex: Ptr,
    pub f_source: Ptr,
}

impl EffectorRelation {
    /// The field comes from the shape of the object.
    pub(super) fn needs_geometry(&self) -> bool {
        matches!(self.shape, PFIELD_SHAPE_SURFACE | PFIELD_SHAPE_POINTS) || self.forcefield == PFIELD_GUIDE
    }
}

/// The relations found so far, by collection and type of modifier.
#[derive(Default)]
pub(super) struct PhysicsRelations {
    effectors: FxHashMap<Option<IdRef>, Rc<Vec<EffectorRelation>>>,
    collisions: FxHashMap<(Option<IdRef>, i32), Rc<Vec<IdRef>>>,
}

impl RelationBuilder<'_> {
    /// The objects of a collection, or of the view layer, that are on in this mode
    /// (`BKE_collection_or_layer_objects`).
    fn enabled_objects(&self, collection: Option<IdRef>) -> Vec<IdRef> {
        let flag = if self.is_viewport() { BASE_ENABLED_VIEWPORT } else { BASE_ENABLED_RENDER };
        match collection {
            Some(c) => {
                let bases = collection_object_cache(self.main, c);
                bases.iter().filter(|b| b.flag & flag != 0).map(|b| b.object).collect()
            }
            None => {
                let layer = self.main.layer_bases(self.graph.scene, self.graph.view_layer);
                layer.bases.iter().filter(|b| b.flag & flag != 0).map(|b| b.object).collect()
            }
        }
    }

    /// `build_effector_relations`.
    pub(super) fn effector_relations(&mut self, collection: Option<IdRef>) -> Rc<Vec<EffectorRelation>> {
        if let Some(r) = self.physics.effectors.get(&collection) {
            return Rc::clone(r);
        }
        let mut out = Vec::new();
        let relation = |ob: IdRef, psys: Option<String>, pd: &PartDeflect| EffectorRelation {
            ob,
            psys,
            forcefield: i32::from(pd.forcefield),
            shape: i32::from(pd.shape),
            flag: pd.flag,
            tex: pd.tex,
            f_source: pd.f_source,
        };
        for id in self.enabled_objects(collection) {
            let Some((data, ob)) = self.data(id).and_then(|d| Some((d, d.own::<Object>()?))) else { continue };
            if let Some(pd) = data.one::<PartDeflect>(ob.pd).filter(|p| i32::from(p.forcefield) != PFIELD_NULL) {
                out.push(relation(id, None, pd));
            }
            for (at, psys) in data.list::<dna::ParticleSystem>(ob.particlesystem) {
                let part = self.find(psys.part).and_then(|p| self.data(p));
                let Some((settings, part)) = part.and_then(|d| Some((d, d.own::<dna::ParticleSettings>()?))) else {
                    continue;
                };
                if !self.is_particle_system_enabled(id, at, psys) {
                    continue;
                }
                for pd in [part.pd, part.pd2] {
                    if let Some(pd) = settings.one::<PartDeflect>(pd).filter(|p| i32::from(p.forcefield) != PFIELD_NULL)
                    {
                        out.push(relation(id, Some(super::lookup::name(&psys.name)), pd));
                    }
                }
            }
        }
        let out = Rc::new(out);
        self.physics.effectors.insert(collection, Rc::clone(&out));
        out
    }

    /// `psys_check_enabled`.
    fn is_particle_system_enabled(&self, id: IdRef, at: Ptr, psys: &dna::ParticleSystem) -> bool {
        if psys.flag & (PSYS_DISABLED | PSYS_DELETE) != 0 {
            return false;
        }
        let mode = if self.is_viewport() { eModifierMode_Realtime } else { eModifierMode_Render };
        let Some((data, ob)) = self.data(id).and_then(|d| Some((d, d.own::<Object>()?))) else { return false };
        data.list::<ModifierData>(ob.modifiers).any(|(md_at, md)| {
            md.r#type == eModifierType_ParticleSystem
                && md.mode as i32 & mode != 0
                && data.one::<dna::ParticleSystemModifierData>(md_at).is_some_and(|m| m.psys == at)
        })
    }

    /// `build_collision_relations`: the objects with a modifier of a type.
    pub(super) fn collision_relations(&mut self, collection: Option<IdRef>, modifier: i32) -> Rc<Vec<IdRef>> {
        if let Some(r) = self.physics.collisions.get(&(collection, modifier)) {
            return Rc::clone(r);
        }
        let mut out = Vec::new();
        for ob in self.enabled_objects(collection) {
            self.add_collision_object(ob, modifier, 0, &mut out);
        }
        let out = Rc::new(out);
        self.physics.collisions.insert((collection, modifier), Rc::clone(&out));
        out
    }

    /// `add_collision_object`: with the objects of one level of instanced collections.
    fn add_collision_object(&self, id: IdRef, modifier: i32, level: i32, out: &mut Vec<IdRef>) {
        let Some((data, ob)) = self.data(id).and_then(|d| Some((d, d.own::<Object>()?))) else { return };
        if data.list::<ModifierData>(ob.modifiers).any(|(_, md)| md.r#type == modifier) {
            out.push(id);
        }
        if level == 0
            && let Some(c) = self.find(ob.instance_collection)
        {
            for base in collection_object_cache(self.main, c) {
                self.add_collision_object(base.object, modifier, level + 1, out);
            }
        }
    }

    /// `DEG_add_collision_relations`: a modifier runs into others. `filter` is a type of fluid object.
    pub(super) fn add_collision_relations(
        &mut self,
        node: u32,
        id: IdRef,
        collection: Option<IdRef>,
        modifier: i32,
        filter: Option<i32>,
        name: &'static str,
    ) {
        // Brushes of dynamic paint move with their parents, at times between frames.
        let use_parents = modifier == eModifierType_DynamicPaint;
        let mut seen = FxHashSet::default();
        for ob in self.collision_relations(collection, modifier).iter().copied().filter(|o| *o != id) {
            if filter.is_some_and(|kind| !self.is_simulation_object(ob, modifier, kind)) {
                continue;
            }
            if use_parents {
                let mut objects = Vec::new();
                self.subframe_objects(ob, true, SUBFRAME_RECURSION, &mut objects);
                for (ob, update_mesh) in objects {
                    let mut kinds = vec![NodeType::Transform];
                    kinds.extend(update_mesh.then_some(NodeType::Geometry));
                    kinds.extend((self.object_type(ob) == OB_ARMATURE).then_some(NodeType::EvalPose));
                    for kind in kinds {
                        if seen.insert((ob, kind)) {
                            self.add_object_pointcache_relation(node, ob, kind, name);
                        }
                    }
                }
                continue;
            }
            self.add_object_pointcache_relation(node, ob, NodeType::Transform, name);
            self.add_object_pointcache_relation(node, ob, NodeType::Geometry, name);
        }
    }

    /// `is_brush_cb`, `is_flow_cb`, `is_coll_cb`: the object plays a certain part in the simulation.
    fn is_simulation_object(&self, id: IdRef, modifier: i32, kind: i32) -> bool {
        let Some((data, ob)) = self.data(id).and_then(|d| Some((d, d.own::<Object>()?))) else { return false };
        let Some((at, _)) = data.list::<ModifierData>(ob.modifiers).find(|(_, md)| md.r#type == modifier) else {
            return false;
        };
        if modifier == eModifierType_DynamicPaint {
            // `pmd->brush != nullptr && pmd->type == MOD_DYNAMICPAINT_TYPE_BRUSH`.
            return data
                .one::<dna::DynamicPaintModifierData>(at)
                .is_some_and(|p| !p.brush.is_null() && p.r#type == kind);
        }
        data.one::<dna::FluidModifierData>(at).is_some_and(|f| {
            let has_settings = if kind == MOD_FLUID_TYPE_FLOW { !f.flow.is_null() } else { !f.effector.is_null() };
            f.r#type & kind != 0 && has_settings
        })
    }

    /// `object_modifier_recurse_for_update_subframe`: an object with what its place comes from.
    fn subframe_objects(&self, id: IdRef, update_mesh: bool, recursion: i32, out: &mut Vec<(IdRef, bool)>) {
        let Some((data, ob)) = self.data(id).and_then(|d| Some((d, d.own::<Object>()?))) else { return };
        // If object has parents, update them too.
        if recursion > 0 {
            for parent in [ob.parent, ob.track] {
                if let Some(parent) = self.find(parent) {
                    self.subframe_objects(parent, false, recursion - 1, out);
                }
            }
            // Skip subframe if object is parented to vertex of a dynamic paint canvas: not done here, as
            // relations have to be there in any case.
            for (_, con) in data.list::<dna::bConstraint>(ob.constraints) {
                for target in super::constraints::constraint_targets(data, con) {
                    if let Some(tar) = self.find(target.tar).filter(|t| *t != id) {
                        self.subframe_objects(tar, false, recursion - 1, out);
                    }
                }
            }
        }
        out.push((id, update_mesh));
    }

    /// `DEG_add_forcefield_relations`.
    pub(super) fn add_forcefield_relations(
        &mut self,
        node: u32,
        id: IdRef,
        group: Option<IdRef>,
        add_absorption: bool,
        skip_forcefield: i32,
        name: &'static str,
    ) {
        for r in self.effector_relations(group).iter() {
            // An object doesn't act on itself.
            if r.ob == id || r.forcefield == skip_forcefield {
                continue;
            }
            self.add_object_pointcache_relation(node, r.ob, NodeType::Transform, name);
            if r.psys.is_some() || r.needs_geometry() {
                self.add_object_pointcache_relation(node, r.ob, NodeType::Geometry, name);
            }
            if r.forcefield == PFIELD_FLUIDFLOW
                && let Some(source) = self.find(r.f_source)
            {
                for kind in [NodeType::Transform, NodeType::Geometry] {
                    self.add_object_pointcache_relation(node, source, kind, "Fluid Force Domain");
                }
            }
            if add_absorption && r.flag & PFIELD_VISIBILITY != 0 {
                self.add_collision_relations(node, id, None, COLLISION_MODIFIER, None, "Force Absorption");
            }
        }
    }

    /// `DEG_add_object_pointcache_relation`: to a modifier and to the caches of its object.
    fn add_object_pointcache_relation(&mut self, node: u32, ob: IdRef, kind: NodeType, name: &'static str) {
        self.relate(&comp(ob, kind), &Key::Node(node), name);
        let Some(id) = self.graph.id_node_of(node).and_then(|n| self.graph.id_nodes.get(n as usize)).map(|n| n.id)
        else {
            return;
        };
        let to = comp(id, NodeType::PointCache);
        if let Some(r) = self.add(&comp(ob, kind), &to, "Point Cache", 0)
            && let Some(r) = self.graph.relations.get_mut(r as usize)
        {
            r.flag |= relation_flag::FLUSH_USER_EDIT_ONLY;
        }
    }
}
