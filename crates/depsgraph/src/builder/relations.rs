// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/depsgraph/intern/builder/deg_builder_relations.cc, its templates in
// deg_builder_relations_impl.h and the node handles of intern/depsgraph_build.cc (v5.3.1).

//! The relations: what has to be evaluated before what.

use super::constraints::{constraint_name, constraint_targets};
use super::lookup;
use super::physics::{COLLISION_MODIFIER, PhysicsRelations};
use super::rna::Source;
use super::{Base_, BuiltMap, Cache, Pipeline, eval_copy_is_needed, foreach_id, tag};
use crate::depsgraph::Depsgraph;
use crate::idprop::idprop_ids;
use crate::node::relation_flag as flag;
use crate::node::*;
use crate::parts::{RnaPointer, RnaProp};
use blenkernel::bmain::{IdData, IdRef, Main};
use blenkernel::collection::collection_object_cache;
use blenkernel::dna_enums::*;
use dna::{ListBase, ModifierData, Object, Ptr, bConstraint, bNode, bNodeSocket, bNodeTree, str_of};
use rustc_hash::FxHashSet;
use std::borrow::Cow;
use std::ops::{Deref, DerefMut};

/// `DAG_EVAL_NEED_CURVE_PATH`: the path of a curve is needed.
pub(super) const NEED_CURVE_PATH: u32 = 1 << 0;
/// `DAG_EVAL_NEED_SHRINKWRAP_BOUNDARY`.
pub(super) const NEED_SHRINKWRAP_BOUNDARY: u32 = 1 << 1;
/// `CD_MASK_ORIGINDEX`.
const CD_MASK_ORIGINDEX: u64 = 1 << 7;
/// `CD_MASK_MDEFORMVERT`.
pub(super) const CD_MASK_MDEFORMVERT: u64 = 1 << 2;

/// What a relation goes from or to: `TimeSourceKey`, `ComponentKey`, `OperationKey`, `RNAPathKey`.
#[derive(Debug, Clone)]
pub(super) enum Key<'k> {
    Time,
    Component {
        id: IdRef,
        kind: NodeType,
        name: Cow<'k, str>,
    },
    Operation {
        id: IdRef,
        kind: NodeType,
        component: Cow<'k, str>,
        opcode: OperationCode,
        name: Cow<'k, str>,
        name_tag: i32,
    },
    Rna {
        ptr: RnaPointer,
        prop: Option<&'k RnaProp>,
        source: Source,
    },
    /// An operation that was found already.
    Node(u32),
}

/// `ComponentKey`.
pub(super) fn comp<'k>(id: IdRef, kind: NodeType) -> Key<'k> {
    Key::Component { id, kind, name: Cow::Borrowed("") }
}

/// `OperationKey`.
pub(super) fn op<'k>(id: IdRef, kind: NodeType, opcode: OperationCode) -> Key<'k> {
    op_in(id, kind, "", opcode)
}

/// `OperationKey` of a component with a name.
pub(super) fn op_in<'k>(id: IdRef, kind: NodeType, component: &'k str, opcode: OperationCode) -> Key<'k> {
    Key::Operation { id, kind, component: component.into(), opcode, name: Cow::Borrowed(""), name_tag: -1 }
}

/// `OperationKey` with a name.
pub(super) fn op_named<'k>(id: IdRef, kind: NodeType, opcode: OperationCode, name: &'k str, name_tag: i32) -> Key<'k> {
    Key::Operation { id, kind, component: Cow::Borrowed(""), opcode, name: name.into(), name_tag }
}

/// A bone's operation.
pub(super) fn bone<'k>(id: IdRef, name: &'k str, opcode: OperationCode) -> Key<'k> {
    op_in(id, NodeType::Bone, name, opcode)
}

/// What a key leads to.
#[derive(Clone, Copy)]
enum Found {
    Time,
    Component(u32),
    Operation(u32),
}

/// `DepsgraphRelationBuilder`.
pub(super) struct RelationBuilder<'b> {
    pub(super) base: Base_<'b>,
    pub(super) physics: PhysicsRelations,
}

impl<'b> Deref for RelationBuilder<'b> {
    type Target = Base_<'b>;
    fn deref(&self) -> &Base_<'b> {
        &self.base
    }
}

impl DerefMut for RelationBuilder<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.base
    }
}

/// `AbstractBuilderPipeline::build_step_relations`.
pub(super) fn build(
    main: &Main,
    graph: &mut Depsgraph,
    cache: &mut Cache,
    pipeline: &Pipeline,
    filter: Option<&FxHashSet<IdRef>>,
) {
    let (scene, view_layer) = (graph.scene, graph.view_layer);
    let mut b = RelationBuilder {
        base: Base_ { main, graph, cache, pipeline, filter, built: BuiltMap::default(), scene: None },
        physics: PhysicsRelations::default(),
    };
    match pipeline {
        Pipeline::Render => b.build_scene_render(scene, view_layer),
        _ => b.build_view_layer(scene, view_layer, LinkedState::Directly),
    }
    match pipeline {
        Pipeline::FromIds(ids) => ids.iter().for_each(|id| b.build_id(*id)),
        Pipeline::FromCollection(_) => filter.into_iter().flatten().for_each(|id| b.build_id(*id)),
        _ => {}
    }
    for node in 0..b.graph.id_nodes.len() as u32 {
        b.build_copy_on_write_relations(node);
    }
    for node in 0..b.graph.id_nodes.len() as u32 {
        b.build_driver_relations(node);
    }
}

impl RelationBuilder<'_> {
    /// `get_node`.
    fn find_key(&mut self, key: &Key<'_>) -> Option<Found> {
        let component = |b: &Self, id: IdRef, kind: NodeType, name: &str| {
            b.graph.find_component(b.graph.find_id_node(id)?, kind, name)
        };
        match key {
            Key::Time => Some(Found::Time),
            Key::Node(op) => Some(Found::Operation(*op)),
            Key::Component { id, kind, name } => component(self, *id, *kind, name).map(Found::Component),
            Key::Operation { id, kind, component: c, opcode, name, name_tag } => {
                let c = component(self, *id, *kind, c)?;
                self.graph.find_operation(c, *opcode, name, *name_tag).map(Found::Operation)
            }
            Key::Rna { ptr, prop, source } => {
                let n = self.node_identifier(ptr, *prop, *source)?;
                let c = component(self, n.id, n.kind, &n.component)?;
                match n.opcode {
                    Some(opcode) => self.graph.find_operation(c, opcode, &n.name, -1).map(Found::Operation),
                    None => Some(Found::Component(c)),
                }
            }
        }
    }

    /// The operation others wait for (`get_exit_operation`).
    pub(super) fn exit_of(&mut self, key: &Key<'_>) -> Option<u32> {
        match self.find_key(key)? {
            Found::Time => None,
            Found::Component(c) => self.graph.component(c)?.exit(),
            Found::Operation(op) => Some(op),
        }
    }

    /// The operation that waits for others (`get_entry_operation`).
    pub(super) fn entry_of(&mut self, key: &Key<'_>) -> Option<u32> {
        match self.find_key(key)? {
            Found::Time => None,
            Found::Component(c) => self.graph.component(c)?.entry(),
            Found::Operation(op) => Some(op),
        }
    }

    pub(super) fn has_node(&mut self, key: &Key<'_>) -> bool {
        self.find_key(key).is_some()
    }

    /// `add_relation`.
    pub(super) fn add(
        &mut self,
        from: &Key<'_>,
        to: &Key<'_>,
        name: impl Into<Cow<'static, str>>,
        flags: u32,
    ) -> Option<u32> {
        let name = name.into();
        let from_op = if matches!(from, Key::Time) { Some(NONE) } else { self.exit_of(from) };
        let to_op = self.entry_of(to);
        if let (Some(from), Some(to)) = (from_op, to_op) {
            return Some(self.graph.add_new_relation(from, to, name, flags));
        }
        // The original prints it and goes on.
        if !matches!(from, Key::Time) {
            let missing = if from_op.is_none() { from } else { to };
            log::debug!("Failed to add relation \"{name}\": no {missing:?}");
            self.graph.failed_relations.push(format!("{name}: {missing:?}"));
        }
        None
    }

    /// `add_relation` without flags.
    pub(super) fn relate(&mut self, from: &Key<'_>, to: &Key<'_>, name: &'static str) {
        self.add(from, to, name, 0);
    }

    /// `add_customdata_mask`.
    pub(super) fn add_customdata_mask(&mut self, ob: IdRef, masks: CustomDataMasks) {
        if self.object_type(ob) == OB_MESH
            && let Some(node) = self.graph.find_id_node(ob)
            && let Some(node) = self.graph.id_nodes.get_mut(node as usize)
        {
            node.customdata_masks |= masks;
        }
    }

    /// `add_special_eval_flag`.
    pub(super) fn add_special_eval_flag(&mut self, id: IdRef, eval_flag: u32) {
        if let Some(node) = self.graph.find_id_node(id)
            && let Some(node) = self.graph.id_nodes.get_mut(node as usize)
        {
            node.eval_flags |= eval_flag;
        }
    }

    /// `add_visibility_relation`.
    pub(super) fn add_visibility_relation(&mut self, from: IdRef, to: IdRef) {
        self.relate(&comp(from, NodeType::Visibility), &comp(to, NodeType::Visibility), "visibility");
    }

    /// `add_depends_on_transform_relation`.
    pub(super) fn add_depends_on_transform(&mut self, id: IdRef, to: &Key<'_>, name: &'static str) {
        // Rigid bodies with the evaluated shape are simulated after their geometry: that must not
        // wait for the final transform.
        let from = if lookup::rigidbody_depends_on_geometry(lookup::rigidbody_object(self.main, id)) {
            op(id, NodeType::Transform, OperationCode::TransformEval)
        } else {
            comp(id, NodeType::Transform)
        };
        self.relate(&from, to, name);
    }

    /// `add_particle_collision_relations`.
    fn add_particle_collision_relations(
        &mut self,
        to: &Key<'_>,
        ob: IdRef,
        collection: Option<IdRef>,
        name: &'static str,
    ) {
        for other in self.collision_relations(collection, COLLISION_MODIFIER).iter().filter(|o| **o != ob) {
            self.relate(&comp(*other, NodeType::Transform), to, name);
            self.relate(&comp(*other, NodeType::Geometry), to, name);
        }
    }

    /// `add_particle_forcefield_relations`.
    fn add_particle_forcefield_relations(
        &mut self,
        to: &Key<'_>,
        ob: IdRef,
        psys: &str,
        weights: Option<Ptr>,
        add_absorption: bool,
        name: &'static str,
    ) {
        let group = weights.and_then(|p| self.find(p));
        let relations = self.effector_relations(group);
        if !relations.is_empty() {
            // Needed for moving force fields with static particles.
            let geometry = comp(ob, NodeType::Geometry);
            self.add(&Key::Time, &geometry, "Effector Time -> Particle", flag::CHECK_BEFORE_ADD);
        }
        for r in relations.iter() {
            if r.ob != ob {
                self.relate(&comp(r.ob, NodeType::Transform), to, name);
                if r.needs_geometry() {
                    self.relate(&comp(r.ob, NodeType::Geometry), to, name);
                }
                if r.forcefield == PFIELD_TEXTURE
                    && let Some(tex) = self.find(r.tex)
                {
                    self.relate(&comp(tex, NodeType::GenericDatablock), to, "Force field Texture");
                }
                // Flow force fields get their flow from a fluid domain.
                if r.forcefield == PFIELD_FLUIDFLOW
                    && let Some(source) = self.find(r.f_source)
                {
                    self.relate(&comp(source, NodeType::Transform), to, "Smoke Force Domain");
                    self.relate(&comp(source, NodeType::Geometry), to, "Smoke Force Domain");
                }
                if add_absorption && r.flag & PFIELD_VISIBILITY != 0 {
                    self.add_particle_collision_relations(to, ob, None, "Force Absorption");
                }
            }
            if let Some(other) = &r.psys {
                if r.ob != ob {
                    self.relate(&comp(r.ob, NodeType::ParticleSystem), to, name);
                    self.relate(&comp(r.ob, NodeType::Geometry), to, name);
                } else if other != psys {
                    let kind = NodeType::ParticleSystem;
                    let from = op_named(r.ob, kind, OperationCode::ParticleSystemEval, other, -1);
                    self.relate(&from, to, name);
                }
            }
        }
    }

    pub(super) fn build_ptr(&mut self, ptr: Ptr) {
        if let Some(id) = self.find(ptr) {
            self.build_id(id);
        }
    }

    pub(super) fn is_built(&mut self, id: IdRef) -> bool {
        self.base.built.check_is_built_and_tag(id, tag::COMPLETE)
    }

    /// `build_id`.
    pub(super) fn build_id(&mut self, id: IdRef) {
        match &self.code(id) {
            b"AC" => self.build_action(id),
            b"AR" => self.build_armature(id),
            b"CA" => self.build_camera(id),
            b"GR" => self.build_collection(false, id),
            b"OB" => self.build_object(id),
            b"KE" => self.build_shapekeys(id),
            b"LA" => self.build_light(id),
            b"NT" => self.build_nodetree(id),
            b"MA" => self.build_material(id, None),
            b"TE" => self.build_texture(id),
            b"IM" => self.build_image(id),
            b"WO" => self.build_world(id),
            b"MS" => self.build_mask(id),
            b"LS" => self.build_freestyle_linestyle(id),
            b"ME" | b"MB" | b"CU" | b"LT" | b"GD" | b"CV" | b"PT" | b"VO" | b"GP" => {
                self.build_object_data_geometry_datablock(id);
            }
            b"SK" => self.build_speaker(id),
            b"SO" => self.build_sound(id),
            b"CF" => self.build_cachefile(id),
            b"SC" => self.build_scene_parameters(id),
            b"PA" => self.build_particle_settings(id),
            b"VF" => self.build_vfont(id),
            b"LP" | b"MC" | b"LI" | b"SR" | b"BR" | b"WM" | b"PL" | b"PC" | b"WS" => self.build_generic_id(id),
            _ => {}
        }
    }

    /// `build_generic_id`, which is all for light probes and movie clips too.
    pub(super) fn build_generic_id(&mut self, id: IdRef) {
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

    pub(super) fn build_id_properties(&mut self, id: IdRef) {
        if let Some(dna) = self.data(id).and_then(IdData::id) {
            self.build_idproperties(id, dna.properties);
            self.build_idproperties(id, dna.system_properties);
        }
    }

    /// `build_collection`.
    pub(super) fn build_collection(&mut self, from_layer: bool, id: IdRef) {
        let Some((data, collection)) = self.data(id).and_then(|d| Some((d, d.own::<dna::Collection>()?))) else {
            return;
        };
        if !self.built.check_is_built_and_tag(id, tag::COLLECTION_PROPERTIES) {
            self.build_id_properties(id);
            self.build_parameters(id);
        }
        let objects: Vec<IdRef> =
            data.list::<dna::CollectionObject>(collection.gobject).filter_map(|(_, o)| self.main.find(o.ob)).collect();
        let hierarchy = comp(id, NodeType::Hierarchy);
        if from_layer {
            // The view layer's builder goes deeper; here its objects are told of changes in the
            // hierarchy, those that are in the graph.
            if !self.built.check_is_built_and_tag(id, tag::COLLECTION_CHILDREN_HIERARCHY) {
                for ob in objects {
                    let of_object = comp(ob, NodeType::Hierarchy);
                    if self.has_node(&of_object) {
                        self.build_object(ob);
                        self.relate(&hierarchy, &of_object, "Collection -> Object hierarchy");
                    }
                }
            }
            return;
        }
        if self.is_built(id) {
            return;
        }
        let geometry = op(id, NodeType::Geometry, OperationCode::GeometryEvalDone);
        for ob in objects {
            self.build_object(ob);
            self.relate(&hierarchy, &comp(ob, NodeType::Hierarchy), "Collection -> Object hierarchy");
            // Geometry of the objects and of what they instance is the collection's.
            let instance = op(ob, NodeType::Instancing, OperationCode::InstanceGeometry);
            self.relate(&instance, &geometry, "Collection Geometry");
            if self.object_type(ob) == OB_EMPTY
                && let Some(instanced) = self.own::<Object>(ob).and_then(|o| self.find(o.instance_collection))
            {
                let from = op(instanced, NodeType::Geometry, OperationCode::GeometryEvalDone);
                self.relate(&from, &geometry, "Collection Geometry");
            }
        }
        for (_, child) in data.list::<dna::CollectionChild>(collection.children) {
            let Some(child) = self.find(child.collection) else { continue };
            self.build_collection(false, child);
            let from = op(child, NodeType::Geometry, OperationCode::GeometryEvalDone);
            self.relate(&from, &geometry, "Collection Geometry");
        }
    }

    /// `build_object`.
    pub(super) fn build_object(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        let Some((data, ob)) = self.data(id).and_then(|d| Some((d, d.own::<Object>()?))) else { return };
        let transform = |opcode| op(id, NodeType::Transform, opcode);
        let parent = self.find(ob.parent);
        let local = transform(OperationCode::TransformLocal);
        let own = transform(OperationCode::TransformParent);
        let base = if parent.is_some() { own.clone() } else { local.clone() };
        let eval = transform(OperationCode::TransformEval);
        let done = transform(OperationCode::TransformFinal);
        let simulation = transform(OperationCode::TransformSimulationInit);

        self.relate(&transform(OperationCode::TransformInit), &local, "Transform Init");
        self.build_object_layer_component_relations(id);
        if let Some(parent) = parent {
            self.build_object(parent);
            self.build_object_parent(id, ob, parent);
            // Local to parent.
            self.relate(&local, &own, "ObLocal -> ObParent");
        }
        let instance = op(id, NodeType::Instancing, OperationCode::Instance);
        let instance_geometry = op(id, NodeType::Instancing, OperationCode::InstanceGeometry);
        self.relate(&instance_geometry, &instance, "Instance Geometry -> Geometry");
        self.relate(&comp(id, NodeType::Transform), &instance_geometry, "Transform -> Instance Geometry");

        self.build_object_modifiers(id, ob);
        let mut ids = Vec::new();
        foreach_id::gpencil_modifiers(data, ob, &mut |p| ids.push(p));
        foreach_id::shader_fx(data, ob, &mut |p| ids.push(p));
        foreach_id::constraints(data, ob.constraints, &mut |p| ids.push(p));
        ids.into_iter().for_each(|p| self.build_ptr(p));

        if !ob.constraints.first_.is_null() {
            let constraints = transform(OperationCode::TransformConstraints);
            self.build_constraints(id, NodeType::Transform, "", ob.constraints, None);
            self.relate(&base, &constraints, "ObBase-> Constraint Stack");
            self.relate(&constraints, &done, "ObConstraints -> Done");
            self.relate(&constraints, &eval, "Constraint -> Transform Eval");
        } else {
            self.relate(&base, &eval, "Eval");
        }
        self.relate(&eval, &simulation, "Transform Eval -> Simulation Init");
        self.relate(&simulation, &done, "Simulation -> Final Transform");

        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_object_data(id, ob);
        if !ob.particlesystem.first_.is_null() {
            self.build_particle_systems(id, ob);
        }
        if let Some(pd) = data.one::<dna::PartDeflect>(ob.pd)
            && i32::from(pd.forcefield) == PFIELD_TEXTURE
            && let Some(tex) = self.find(pd.tex)
        {
            self.build_texture(tex);
        }
        self.build_object_instance_collection(id, ob);
        self.build_object_pointcache(id);

        // `build_object_shading`.
        let shading_done = op(id, NodeType::Shading, OperationCode::ShadingDone);
        self.relate(&op(id, NodeType::Shading, OperationCode::Shading), &shading_done, "Shading -> Done");
        // An instance has to have the light linking of its original.
        self.add(&shading_done, &instance, "Light Linking -> Instance", flag::NO_FLUSH);
        self.build_object_light_linking(id, ob);

        let synchronize = op(id, NodeType::Synchronization, OperationCode::SynchronizeToOriginal);
        self.relate(&done, &synchronize, "Synchronize to Original");
        self.build_parameters(id);
        // Visibility.
        let layer = comp(id, NodeType::ObjectFromLayer);
        self.relate(&layer, &comp(id, NodeType::Visibility), "Object Visibility");
    }

    /// `build_object_from_view_layer_base`.
    pub(super) fn build_object_from_view_layer_base(&mut self, id: IdRef) {
        let Some(scene) = self.scene else { return };
        // The view layer gives objects their flags.
        let from = op(scene, NodeType::LayerCollections, OperationCode::ViewLayerEval);
        let to = op(id, NodeType::ObjectFromLayer, OperationCode::ObjectFromLayerEntry);
        self.relate(&from, &to, "View Layer flags to Object");
        self.build_object(id);
    }

    fn build_object_layer_component_relations(&mut self, id: IdRef) {
        let key = |opcode| op(id, NodeType::ObjectFromLayer, opcode);
        let entry = key(OperationCode::ObjectFromLayerEntry);
        let exit = key(OperationCode::ObjectFromLayerExit);
        let flags = key(OperationCode::ObjectBaseFlags);
        if !self.has_node(&flags) {
            // Objects from outside of the view layer have no flags there.
            self.relate(&entry, &exit, "Object from Layer");
            return;
        }
        self.relate(&entry, &flags, "Base flags flush Entry");
        self.relate(&flags, &exit, "Base flags flush Exit");
        let synchronize = op(id, NodeType::Synchronization, OperationCode::SynchronizeToOriginal);
        self.relate(&exit, &synchronize, "Synchronize to Original");
    }

    fn build_object_modifiers(&mut self, id: IdRef, ob: &Object) {
        if ob.modifiers.first_.is_null() {
            return;
        }
        let Some(data) = self.data(id) else { return };
        let geometry = |opcode| op(id, NodeType::Geometry, opcode);
        let eval = geometry(OperationCode::GeometryEval);
        let visibility = geometry(OperationCode::Visibility);
        self.add(
            &visibility,
            &comp(id, NodeType::Visibility),
            "modifier -> object visibility",
            flag::NO_VISIBILITY_CHANGE,
        );
        self.relate(&visibility, &eval, "modifier visibility -> geometry eval");
        let mut previous = geometry(OperationCode::GeometryEvalInit);
        for (at, md) in data.list::<ModifierData>(ob.modifiers) {
            let name = lookup::name(&md.name);
            let key = Key::Operation {
                id,
                kind: NodeType::Geometry,
                component: Cow::Borrowed(""),
                opcode: OperationCode::Modifier,
                name: name.into(),
                name_tag: -1,
            };
            // Each after the one before.
            self.relate(&previous, &key, "Modifier");
            if let Some(node) = self.entry_of(&key) {
                self.modifier_update_depsgraph(id, data, at, md, node);
            }
            // Time is a relation of every modifier that uses it.
            if self.modifier_depends_on_time(data, at, md) {
                self.relate(&Key::Time, &key, "Time Source -> Modifier");
            }
            previous = key;
        }
        self.relate(&previous, &eval, "modifier stack order");
        // Build IDs referenced by the modifiers.
        let mut ids = Vec::new();
        foreach_id::modifiers(data, ob, &mut |p| ids.push(p));
        ids.into_iter().for_each(|p| self.build_ptr(p));
    }

    fn build_object_data(&mut self, id: IdRef, ob: &Object) {
        let kind = i32::from(ob.r#type);
        if kind == OB_EMPTY && !ob.modifiers.first_.is_null() {
            self.build_object_data_empty(id, ob);
            return;
        }
        let Some(data) = self.find(ob.data) else { return };
        // Animation of the data, if not from its own builder.
        if !self.built.check_is_built(data, tag::COMPLETE) {
            self.build_animdata(data);
        }
        let parameters = comp(id, NodeType::Parameters);
        let shading = op(id, NodeType::Shading, OperationCode::Shading);
        match kind {
            OB_MESH | OB_CURVES_LEGACY | OB_FONT | OB_SURF | OB_MBALL | OB_LATTICE | OB_CURVES | OB_POINTCLOUD
            | OB_VOLUME | OB_GREASE_PENCIL => {
                self.build_object_data_geometry(id, ob, data);
                // Text on a curve is as far along as the text object is, and needs the path.
                if kind == OB_FONT
                    && let Some(curve) = self.own::<dna::Curve>(data).and_then(|c| self.find(c.textoncurve))
                {
                    let from = comp(id, NodeType::Transform);
                    self.relate(&from, &comp(data, NodeType::Geometry), "Text on Curve own Transform");
                    self.add_special_eval_flag(curve, NEED_CURVE_PATH);
                }
            }
            OB_ARMATURE => self.build_rig(id, ob, data),
            OB_LAMP => {
                self.build_light(data);
                let light = comp(data, NodeType::Parameters);
                self.relate(&light, &parameters, "Light -> Object");
                self.relate(&light, &shading, "Light -> Object Shading");
            }
            OB_CAMERA => {
                self.build_camera(data);
                self.relate(&comp(data, NodeType::Parameters), &parameters, "Camera -> Object");
            }
            OB_LIGHTPROBE => {
                self.build_generic_id(data);
                let probe = op(data, NodeType::Parameters, OperationCode::LightProbeEval);
                let own = op(id, NodeType::Parameters, OperationCode::LightProbeEval);
                self.relate(&probe, &own, "LightProbe Update");
                self.relate(&probe, &shading, "LightProbe -> Object Shading");
            }
            OB_SPEAKER => {
                self.build_speaker(data);
                self.relate(&comp(data, NodeType::Audio), &comp(id, NodeType::Audio), "Speaker Update");
            }
            _ => {}
        }
        if let Some(key) = lookup::key_from_id(self.main, data) {
            self.relate(&comp(key, NodeType::Geometry), &comp(data, NodeType::Geometry), "Shapekeys");
            // `build_nested_shapekey`.
            self.build_nested_datablock(id, key, true);
        }
        let materials = self.data(data).map(lookup::data_materials).unwrap_or_default();
        self.build_materials(data, &materials);
    }

    /// `build_object_parent`.
    fn build_object_parent(&mut self, id: IdRef, ob: &Object, parent: IdRef) {
        let Some(par) = self.own::<Object>(parent) else { return };
        let transform = comp(id, NodeType::Transform);
        let of_parent = comp(parent, NodeType::Transform);
        let parent_geometry = comp(parent, NodeType::Geometry);
        match i32::from(ob.partype) {
            // Armature deform: a virtual modifier.
            PARSKEL => {
                self.relate(&of_parent, &transform, "Parent Armature Transform");
                if i32::from(par.r#type) == OB_ARMATURE {
                    let geometry = comp(id, NodeType::Geometry);
                    self.relate(&of_parent, &geometry, "Parent Armature Transform -> Geometry");
                    self.relate(&comp(parent, NodeType::EvalPose), &geometry, "Parent Armature Pose -> Geometry");
                    self.add_depends_on_transform(id, &geometry, "Virtual Armature Modifier");
                }
            }
            PARVERT1 | PARVERT3 => {
                self.relate(&parent_geometry, &transform, "Vertex Parent");
                // The vertices are named by their numbers in the original.
                let mask = CD_MASK_ORIGINDEX;
                self.add_customdata_mask(
                    parent,
                    CustomDataMasks { vert: mask, edge: mask, face: mask, loop_: 0, poly: mask },
                );
                self.relate(&of_parent, &transform, "Vertex Parent TFM");
            }
            PARBONE => {
                let name = lookup::name(&ob.parsubstr);
                if !name.is_empty() {
                    let from = Key::Component { id: parent, kind: NodeType::Bone, name: name.into() };
                    self.relate(&from, &transform, "Bone Parent");
                    let from = op(parent, NodeType::Transform, OperationCode::TransformFinal);
                    self.relate(&from, &transform, "Armature Parent");
                }
            }
            _ => match i32::from(par.r#type) {
                OB_LATTICE => {
                    // Lattice deform: a virtual modifier as well.
                    self.relate(&of_parent, &transform, "Lattice Deform Parent");
                    self.relate(&parent_geometry, &transform, "Lattice Deform Parent Geom");
                }
                OB_CURVES_LEGACY => {
                    let curve = self.find(par.data).and_then(|d| self.own::<dna::Curve>(d));
                    if curve.is_some_and(|c| c.flag & CU_PATH != 0) {
                        self.relate(&parent_geometry, &transform, "Curve Follow Parent");
                        self.relate(&of_parent, &transform, "Curve Follow TFM");
                    } else {
                        self.relate(&of_parent, &transform, "Curve Parent");
                    }
                }
                _ => self.relate(&of_parent, &transform, "Parent"),
            },
        }
        // Metaballs under an instancer make one surface with the instances.
        let transflag = i32::from(par.transflag);
        if i32::from(ob.r#type) == OB_MBALL && transflag & OB_DUPLI != 0 {
            self.relate(&parent_geometry, &transform, "Parent");
        }
        // Dupli uses original vertex index.
        if transflag & OB_DUPLIVERTS != 0 {
            self.add_customdata_mask(parent, CustomDataMasks { vert: CD_MASK_ORIGINDEX, ..Default::default() });
        }
    }

    /// `build_object_pointcache`.
    fn build_object_pointcache(&mut self, id: IdRef) {
        let caches = lookup::point_caches(self.main, self.scene, id);
        let Some(scene) = self.scene.filter(|_| !caches.is_empty()) else { return };
        let Some((data, ob)) = self.data(id).and_then(|d| Some((d, d.own::<Object>()?))) else { return };
        let cache = comp(id, NodeType::PointCache);
        let eval = op(id, NodeType::Geometry, OperationCode::GeometryEval);
        // The geometry needs the caches reset.
        self.relate(&cache, &eval, "Point Cache -> Geometry");
        let user_only = flag::FLUSH_USER_EDIT_ONLY;
        if caches.iter().any(|c| c.is_rigidbody)
            && lookup::rigidbody_object(self.main, id).is_some_and(|b| i32::from(b.r#type) != RBO_TYPE_PASSIVE)
        {
            let to = op(id, NodeType::Transform, OperationCode::TransformSimulationInit);
            self.relate(&cache, &to, "Point Cache -> Rigid Body");
            // Changes of effectors and the like reset all of the simulation.
            if !self.graph.is_render_pipeline_depsgraph {
                let from = op(scene, NodeType::Transform, OperationCode::RigidbodyRebuild);
                self.add(&from, &cache, "Rigid Body Rebuild -> Point Cache Reset", user_only);
            }
        }
        // Manual edits to the transform reset caches, and changes of the geometry that goes in: of the
        // last modifier before one with a cache.
        let eval = op(id, NodeType::Transform, OperationCode::TransformEval);
        self.add(&eval, &cache, "Transform Simulation -> Point Cache", user_only);
        let last = caches.iter().filter_map(|c| c.modifier?.checked_sub(1)).max();
        let last = last.and_then(|i| data.list::<ModifierData>(ob.modifiers).nth(i));
        if let Some((_, md)) = last {
            let name = lookup::name(&md.name);
            let from = op_named(id, NodeType::Geometry, OperationCode::Modifier, &name, -1);
            self.add(&from, &cache, "Previous Modifier -> Point Cache", user_only);
        } else {
            let from = op(id, NodeType::Geometry, OperationCode::GeometryEvalInit);
            self.add(&from, &cache, "Geometry Init -> Point Cache", user_only);
        }
    }

    /// `build_object_instance_collection`.
    fn build_object_instance_collection(&mut self, id: IdRef, ob: &Object) {
        let Some(collection) = self.find(ob.instance_collection) else { return };
        self.build_collection(false, collection);
        let done = op(id, NodeType::Transform, OperationCode::TransformFinal);
        let instancer = op(id, NodeType::Instancing, OperationCode::Instancer);
        // `FOREACH_COLLECTION_VISIBLE_OBJECT_RECURSIVE_BEGIN`.
        let shown = if self.is_viewport() { BASE_ENABLED_VIEWPORT } else { BASE_ENABLED_RENDER };
        for base in collection_object_cache(self.main, collection).iter().filter(|b| b.flag & shown != 0) {
            self.relate(&comp(base.object, NodeType::Transform), &done, "Dupligroup");
            // Keep the instancer updated with the instances.
            let instance = op(base.object, NodeType::Instancing, OperationCode::Instance);
            self.relate(&instance, &instancer, "Instance -> Instancer");
        }
    }

    /// `build_object_light_linking`.
    fn build_object_light_linking(&mut self, id: IdRef, ob: &Object) {
        let update = op(id, NodeType::Shading, OperationCode::LightLinkingUpdate);
        self.relate(&comp(id, NodeType::Hierarchy), &update, "Light Linking From Layer");
        let done = op(id, NodeType::Shading, OperationCode::ShadingDone);
        self.relate(&update, &done, "Light Linking -> Shading Done");
        let Some(linking) = self.data(id).and_then(|d| d.one::<dna::LightLinking>(ob.light_linking)) else { return };
        for collection in [linking.receiver_collection, linking.blocker_collection] {
            let Some(c) = self.find(collection) else { continue };
            self.build_collection(false, c);
            let key = |opcode| op(c, NodeType::Parameters, opcode);
            let of_collection = key(OperationCode::LightLinkingUpdate);
            let check = flag::CHECK_BEFORE_ADD;
            self.add(&key(OperationCode::ParametersEntry), &of_collection, "Entry -> Collection Light Linking", check);
            self.add(&of_collection, &key(OperationCode::ParametersExit), "Collection Light Linking -> Exit", check);
            let hierarchy = op(c, NodeType::Hierarchy, OperationCode::Hierarchy);
            self.add(&hierarchy, &of_collection, "Collection Hierarchy -> Light Linking", check);
            // Order of evaluation.
            self.relate(&of_collection, &update, "Collection -> Object Light Linking");
        }
    }

    /// `build_constraints`, of an object or of one of its bones.
    pub(super) fn build_constraints(
        &mut self,
        id: IdRef,
        kind: NodeType,
        component: &str,
        list: ListBase,
        roots: Option<&super::pose::RootMap>,
    ) {
        let Some(data) = self.data(id) else { return };
        let is_bone = kind == NodeType::Bone;
        let opcode = if is_bone { OperationCode::BoneConstraints } else { OperationCode::TransformConstraints };
        let to = op_in(id, kind, component, opcode);
        let transform_of = |id| comp(id, NodeType::Transform);
        let geometry_of = |id| comp(id, NodeType::Geometry);
        for (_, con) in data.list::<bConstraint>(list) {
            let con_type = i32::from(con.r#type);
            let Some(name) = constraint_name(con_type) else { continue };
            match con_type {
                // The camera, the clip and the mesh they are put on; time, as the clip goes on.
                CONSTRAINT_TYPE_FOLLOWTRACK | CONSTRAINT_TYPE_CAMERASOLVER | CONSTRAINT_TYPE_OBJECTSOLVER => {
                    let mut depends_on_camera = con_type == CONSTRAINT_TYPE_OBJECTSOLVER;
                    if con_type == CONSTRAINT_TYPE_FOLLOWTRACK
                        && let Some(d) = data.one::<dna::bFollowTrackConstraint>(con.data)
                    {
                        let has_clip = !d.clip.is_null() || d.flag & FOLLOWTRACK_ACTIVECLIP != 0;
                        depends_on_camera = has_clip && d.track.first().is_some_and(|c| *c != 0);
                        if let Some(depth) = self.find(d.depth_ob) {
                            self.relate(&transform_of(depth), &to, name);
                            self.relate(&geometry_of(depth), &to, name);
                        }
                    }
                    let camera = self.scene.and_then(|s| self.own::<dna::Scene>(s)).and_then(|s| self.find(s.camera));
                    if let Some(camera) = camera.filter(|_| depends_on_camera) {
                        self.relate(&transform_of(camera), &to, name);
                    }
                    self.relate(&Key::Time, &to, "TimeSrc -> Animation");
                    continue;
                }
                CONSTRAINT_TYPE_TRANSFORM_CACHE => {
                    self.relate(&Key::Time, &to, "TimeSrc -> Animation");
                    let cache =
                        data.one::<dna::bTransformCacheConstraint>(con.data).and_then(|d| self.find(d.cache_file));
                    if let Some(cache) = cache {
                        self.relate(&comp(cache, NodeType::Cache), &to, name);
                    }
                    continue;
                }
                _ => {}
            }
            for target in constraint_targets(data, con) {
                let Some(tar) = self.find(target.tar) else { continue };
                let tar_type = self.object_type(tar);
                match con_type {
                    // Their targets are for the solvers.
                    CONSTRAINT_TYPE_KINEMATIC | CONSTRAINT_TYPE_SPLINEIK => {}
                    CONSTRAINT_TYPE_FOLLOWPATH | CONSTRAINT_TYPE_CLAMPTO => {
                        // Curves need their path made first.
                        self.relate(&geometry_of(tar), &to, name);
                        self.relate(&transform_of(tar), &to, name);
                    }
                    _ if tar_type == OB_ARMATURE && !target.subtarget.is_empty() => {
                        // Another bone of the same chain is ready before the solver, not done. For the
                        // armature constraint the bones are always done.
                        let is_in_chain = tar == id
                            && roots.is_some_and(|r| r.has_common_root(component, &target.subtarget))
                            && con_type != CONSTRAINT_TYPE_ARMATURE;
                        let mut opcode = if is_in_chain { OperationCode::BoneReady } else { OperationCode::BoneDone };
                        // `BKE_constraint_target_uses_bbone`.
                        let uses_bbone = target.flag & CONSTRAINT_TAR_CUSTOM_SPACE == 0
                            && (i32::from(con.flag) & CONSTRAINT_BBONE_SHAPE != 0
                                || con_type == CONSTRAINT_TYPE_ARMATURE);
                        if uses_bbone && self.check_pchan_has_bbone(tar, &target.subtarget) {
                            opcode = OperationCode::BoneSegments;
                        }
                        self.relate(&bone(tar, &target.subtarget, opcode), &to, name);
                    }
                    _ if matches!(tar_type, OB_MESH | OB_LATTICE) && !target.subtarget.is_empty() => {
                        // A vertex group.
                        self.relate(&transform_of(tar), &to, name);
                        self.relate(&geometry_of(tar), &to, name);
                        self.add_customdata_mask(
                            tar,
                            CustomDataMasks { vert: CD_MASK_MDEFORMVERT, ..Default::default() },
                        );
                    }
                    CONSTRAINT_TYPE_SHRINKWRAP => {
                        // The surface.
                        self.relate(&geometry_of(tar), &to, name);
                        let shrink = data.one::<dna::bShrinkwrapConstraint>(con.data);
                        if tar_type == OB_MESH
                            && shrink.is_some_and(|s| i32::from(s.shrinkType) == MOD_SHRINKWRAP_TARGET_PROJECT)
                        {
                            self.add_special_eval_flag(tar, NEED_SHRINKWRAP_BOUNDARY);
                        }
                        self.relate(&transform_of(tar), &to, name);
                    }
                    CONSTRAINT_TYPE_GEOMETRY_ATTRIBUTE => {
                        self.relate(&geometry_of(tar), &to, name);
                        self.relate(&transform_of(tar), &to, name);
                    }
                    _ => {
                        // An object that looks at itself sees its own transform before constraints; its
                        // bones see the final one.
                        let is_local = tar == id && !(tar_type == OB_ARMATURE && is_bone);
                        let opcode =
                            if is_local { OperationCode::TransformLocal } else { OperationCode::TransformFinal };
                        self.relate(&op(tar, NodeType::Transform, opcode), &to, name);
                    }
                }
                // Constraints that can use the space of the whole object need its transform.
                if matches!(
                    con_type,
                    CONSTRAINT_TYPE_ROTLIKE
                        | CONSTRAINT_TYPE_SIZELIKE
                        | CONSTRAINT_TYPE_LOCLIKE
                        | CONSTRAINT_TYPE_TRANSLIKE
                ) {
                    self.relate(&transform_of(tar), &to, name);
                }
            }
        }
    }

    /// `build_parameters`.
    pub(super) fn build_parameters(&mut self, id: IdRef) {
        let key = |opcode| op(id, NodeType::Parameters, opcode);
        let eval = key(OperationCode::ParametersEval);
        self.relate(&key(OperationCode::ParametersEntry), &eval, "Entry -> Eval");
        self.relate(&eval, &key(OperationCode::ParametersExit), "Entry -> Exit");
    }

    pub(super) fn build_world(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        let update = op(id, NodeType::Shading, OperationCode::WorldUpdate);
        self.relate(&comp(id, NodeType::Parameters), &update, "World's parameters");
        let tree = self.own::<dna::World>(id).and_then(|w| self.find(w.nodetree));
        self.build_own_nodetree(id, tree, &update, "World's NTree");
    }

    /// The node tree that is part of an ID.
    fn build_own_nodetree(&mut self, id: IdRef, tree: Option<IdRef>, to: &Key<'_>, name: &'static str) {
        let Some(tree) = tree else { return };
        self.build_nodetree(tree);
        self.relate(&op(tree, NodeType::NtreeOutput, OperationCode::NtreeOutput), to, name);
        // `build_nested_nodetree`.
        self.build_nested_datablock(id, tree, false);
    }

    /// `build_rigidbody`.
    pub(super) fn build_rigidbody(&mut self, scene: IdRef) {
        let Some(rbw) = lookup::rigidbody_world(self.main, scene) else { return };
        let init = op(scene, NodeType::Transform, OperationCode::RigidbodyRebuild);
        let simulate = op(scene, NodeType::Transform, OperationCode::RigidbodySim);
        self.relate(&Key::Time, &init, "TimeSrc -> Rigidbody Init");
        // The simulation only after its world is there.
        self.add(&init, &simulate, "Rigidbody [Init -> SimStep]", flag::GODMODE);
        let weights = self.data(scene).and_then(|d| d.one::<dna::EffectorWeights>(rbw.effector_weights));
        let group = weights.and_then(|w| self.find(w.group));
        for r in self.effector_relations(group).iter() {
            self.relate(&comp(r.ob, NodeType::Transform), &init, "RigidBody Field");
            if matches!(r.shape, PFIELD_SHAPE_SURFACE | PFIELD_SHAPE_POINTS) {
                self.relate(&comp(r.ob, NodeType::Geometry), &init, "RigidBody Field");
            }
            if r.forcefield == PFIELD_TEXTURE
                && let Some(tex) = self.find(r.tex)
            {
                self.relate(&comp(tex, NodeType::GenericDatablock), &init, "Force field Texture");
            }
        }
        let Some(group) = self.find(rbw.group) else { return };
        self.build_collection(false, group);
        for base in collection_object_cache(self.main, group) {
            let id = base.object;
            if self.object_type(id) != OB_MESH {
                continue;
            }
            let Some(body) = lookup::rigidbody_object(self.main, id) else { continue };
            // Children of compounds are moved by them.
            let parent = self.own::<Object>(id).and_then(|o| self.find(o.parent));
            let of_parent = parent.and_then(|p| lookup::rigidbody_object(self.main, p));
            if of_parent.is_some_and(|b| i32::from(b.shape) == RB_SHAPE_COMPOUND) {
                continue;
            }
            let transform = |opcode| op(id, NodeType::Transform, opcode);
            // The simulation starts from where the object is.
            let start = transform(OperationCode::TransformSimulationInit);
            self.relate(&start, &simulate, "Object Transform -> Rigidbody Sim Eval");
            if lookup::rigidbody_depends_on_geometry(Some(body)) {
                let geometry = comp(id, NodeType::Geometry);
                self.add(&geometry, &simulate, "Object Geom Eval -> Rigidbody Sim Eval", flag::GODMODE);
            }
            if i32::from(body.r#type) == RBO_TYPE_ACTIVE {
                let copy = transform(OperationCode::RigidbodyTransformCopy);
                self.relate(&simulate, &copy, "Rigidbody Sim Eval -> RBO Sync");
                let done = transform(OperationCode::TransformFinal);
                self.relate(&copy, &done, "Rigidbody Sync -> Transform Final");
            }
        }
    }

    fn build_particle_systems(&mut self, id: IdRef, ob: &Object) {
        let Some(data) = self.data(id) else { return };
        let kind = NodeType::ParticleSystem;
        let eval = op(id, NodeType::Geometry, OperationCode::GeometryEval);
        let init = op(id, kind, OperationCode::ParticleSystemInit);
        let done = op(id, kind, OperationCode::ParticleSystemDone);
        if lookup::has_point_cache(self.main, self.scene, id) {
            let cache = comp(id, NodeType::PointCache);
            self.add(&comp(id, kind), &cache, "Particle Point Cache", flag::FLUSH_USER_EDIT_ONLY);
        }
        for (_, psys) in data.list::<dna::ParticleSystem>(ob.particlesystem) {
            let Some(part_id) = self.find(psys.part) else { continue };
            let Some((settings, part)) = self.data(part_id).and_then(|d| Some((d, d.own::<dna::ParticleSettings>()?)))
            else {
                continue;
            };
            self.build_particle_settings(part_id);
            let name = lookup::name(&psys.name);
            let system = op_named(id, kind, OperationCode::ParticleSystemEval, &name, -1);
            let from = op(part_id, NodeType::ParticleSettings, OperationCode::ParticleSettingsEval);
            self.relate(&from, &init, "Particle Settings Change");
            self.relate(&init, &system, "Init -> PSys");
            self.relate(&system, &done, "PSys -> Done");
            self.relate(&system, &eval, "PSys -> UberEval");
            // What they run into: hair, when it moves like cloth.
            let is_hair = i32::from(part.r#type) == PART_HAIR;
            if !is_hair {
                let group = self.find(part.collision_group);
                self.add_particle_collision_relations(&system, id, group, "Particle Collision");
            } else if psys.flag & PSYS_HAIR_DYNAMICS != 0
                && let Some(clmd) = data.one::<dna::ClothModifierData>(psys.clmd)
                && let Some(coll) = data.one::<dna::ClothCollSettings>(clmd.coll_parms)
            {
                let group = self.find(coll.group);
                self.add_particle_collision_relations(&system, id, group, "Hair Collision");
            }
            let weights = settings.one::<dna::EffectorWeights>(part.effector_weights).map(|w| w.group);
            self.add_particle_forcefield_relations(&system, id, &name, weights, is_hair, "Particle Field");
            if let Some(boids) = settings.one::<dna::BoidSettings>(part.boids) {
                for (_, state) in settings.list::<dna::BoidState>(boids.states) {
                    for (at, rule) in settings.list::<dna::BoidRule>(state.rules) {
                        let target = match rule.r#type {
                            eBoidRuleType_Avoid => settings.one::<dna::BoidRuleGoalAvoid>(at).map(|r| r.ob),
                            eBoidRuleType_FollowLeader => settings.one::<dna::BoidRuleFollowLeader>(at).map(|r| r.ob),
                            _ => None,
                        };
                        if let Some(target) = target.and_then(|p| self.find(p)) {
                            self.relate(&comp(target, NodeType::Transform), &system, "Boid Rule");
                        }
                    }
                }
            }
            if matches!(i32::from(part.phystype), PART_PHYS_KEYED | PART_PHYS_BOIDS) {
                for (_, target) in data.list::<dna::ParticleTarget>(psys.targets) {
                    if let Some(target) = self.find(target.ob).filter(|t| *t != id) {
                        self.build_object(target);
                        self.relate(&comp(target, NodeType::Geometry), &system, "Keyed Target");
                    }
                }
            }
            match i32::from(part.ren_as) {
                PART_DRAW_OB => {
                    if let Some(shown) = self.find(part.instance_object) {
                        self.build_object(shown);
                        self.build_particle_visualization(&system, &eval, shown);
                    }
                }
                PART_DRAW_GR => {
                    if let Some(shown) = self.find(part.instance_collection) {
                        self.build_collection(false, shown);
                        for ob in blenkernel::layer::collection_objects(self.main, shown).collect::<Vec<_>>() {
                            self.build_particle_visualization(&system, &eval, ob);
                        }
                    }
                }
                _ => {}
            }
        }
        // Particles depend on the object's transform, so that velocities are right.
        self.add_depends_on_transform(id, &eval, "Particle Eval");
    }

    /// `build_particle_system_visualization_object`.
    fn build_particle_visualization(&mut self, system: &Key<'_>, eval: &Key<'_>, shown: IdRef) {
        self.relate(&comp(shown, NodeType::Transform), system, "Particle Object Visualization");
        if self.object_type(shown) == OB_MBALL {
            self.relate(eval, &comp(shown, NodeType::Geometry), "Particle MBall Visualization");
        }
    }

    fn build_particle_settings(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.build_animdata(id);
        self.build_parameters(id);
        let key = |opcode| op(id, NodeType::ParticleSettings, opcode);
        let eval = key(OperationCode::ParticleSettingsEval);
        let reset = key(OperationCode::ParticleSettingsReset);
        self.relate(&key(OperationCode::ParticleSettingsInit), &eval, "Particle Settings Init Order");
        self.relate(&reset, &eval, "Particle Settings Reset");
        for (tex, mtex) in lookup::particle_textures(self.main, id) {
            self.build_texture(tex);
            let from = comp(tex, NodeType::GenericDatablock);
            self.add(&from, &reset, "Particle Texture -> Particle Reset", flag::FLUSH_USER_EDIT_ONLY);
            self.relate(&from, &eval, "Particle Texture -> Particle Eval");
            // The space of the texture.
            if i32::from(mtex.texco) == TEXCO_OBJECT
                && let Some(ob) = self.find(mtex.object)
            {
                self.relate(&comp(ob, NodeType::Transform), &eval, "Particle Texture Space");
            }
        }
        if self.has_anim_component(id) {
            self.relate(&comp(id, NodeType::Animation), &eval, "Particle Settings Animation");
        }
    }

    fn build_shapekeys(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        let Some((data, key)) = self.data(id).and_then(|d| Some((d, d.own::<dna::Key>()?))) else { return };
        let geometry = comp(id, NodeType::Geometry);
        let eval = op(id, NodeType::Parameters, OperationCode::ParametersEval);
        for (_, block) in data.list::<dna::KeyBlock>(key.block) {
            let name = lookup::name(&block.name);
            let from = op_named(id, NodeType::Parameters, OperationCode::ParametersEval, &name, -1);
            self.relate(&from, &geometry, "Key Block Properties");
            self.relate(&from, &eval, "Key Block Properties");
        }
    }

    /// `build_object_data_geometry`.
    fn build_object_data_geometry(&mut self, id: IdRef, ob: &Object, data: IdRef) {
        let geometry = comp(id, NodeType::Geometry);
        let data_geometry = comp(data, NodeType::Geometry);
        // The object's geometry starts from its data's.
        self.relate(&data_geometry, &geometry, "Object Geometry Base Data");
        let eval = op(id, NodeType::Geometry, OperationCode::GeometryEval);
        // The scene's custom data masks are needed.
        if let Some(scene) = self.scene {
            self.add(&comp(scene, NodeType::Scene), &eval, "Copy-on-Eval Relation", flag::NO_FLUSH);
        }
        let instance_geometry = op(id, NodeType::Instancing, OperationCode::InstanceGeometry);
        self.relate(&geometry, &instance_geometry, "Transform -> Instance Geometry");
        self.build_shader_fx(id, ob, &eval);

        let materials = self.data(id).map(|d| d.array::<Ptr>(ob.mat, ob.totcol).to_vec()).unwrap_or_default();
        self.build_materials(id, &materials);
        if ob.modifiers.first_.is_null() {
            let init = op(id, NodeType::Geometry, OperationCode::GeometryEvalInit);
            self.relate(&init, &eval, "Object Geometry UberEval");
        }
        let kind = i32::from(ob.r#type);
        if kind == OB_MBALL
            && let Some(scene) = self.scene
        {
            let mother = lookup::mball_basis_find(self.main, scene, id);
            let of_mother = comp(mother, NodeType::Geometry);
            let transform = comp(id, NodeType::Transform);
            // The mother ball makes the surface of all of them, in its own space.
            if mother == id {
                self.relate(&transform, &of_mother, "Metaball Motherball Transform -> Geometry");
            } else {
                self.relate(&geometry, &of_mother, "Metaball Motherball");
                self.relate(&transform, &of_mother, "Metaball Motherball");
            }
        }
        if kind == OB_MESH && self.particles_depend_on_time(id, ob) {
            self.relate(&Key::Time, &eval, "Legacy particle time");
        }
        self.build_object_data_geometry_datablock(data);
        if let Some(key) = lookup::key_from_id(self.main, data)
            && self.has_anim_component(key)
        {
            self.relate(&comp(key, NodeType::Animation), &data_geometry, "Animation");
        }
        // `build_dimensions`.
        let dimensions = op(id, NodeType::Parameters, OperationCode::Dimensions);
        self.relate(&geometry, &dimensions, "Geometry -> Dimensions");
        self.relate(&comp(id, NodeType::Transform), &dimensions, "Transform -> Dimensions");
        let synchronize = op(id, NodeType::Synchronization, OperationCode::SynchronizeToOriginal);
        self.relate(&geometry, &synchronize, "Synchronize to Original");
        // Selection.
        let select = |id| op(id, NodeType::BatchCache, OperationCode::GeometrySelectUpdate);
        self.relate(&select(data), &select(id), "Data Selection -> Object Selection");
        self.add(&geometry, &select(id), "Object Geometry -> Select Update", flag::NO_FLUSH);
        // Shading of the data reaches the object.
        let shading = op(id, NodeType::Shading, OperationCode::Shading);
        self.relate(&comp(data, NodeType::Shading), &shading, "Geometry Shading -> Object Shading");
    }

    /// `object_particles_depends_on_time`.
    fn particles_depend_on_time(&self, id: IdRef, ob: &Object) -> bool {
        self.data(id).is_some_and(|data| {
            data.list::<dna::ParticleSystem>(ob.particlesystem).any(|(_, psys)| {
                let part = self.find(psys.part).and_then(|p| self.own::<dna::ParticleSettings>(p));
                // Emitters always, and hair with dynamics.
                part.is_some_and(|p| i32::from(p.r#type) != PART_HAIR) || psys.flag & PSYS_HAIR_DYNAMICS != 0
            })
        })
    }

    /// `build_object_data_geometry_datablock`.
    fn build_object_data_geometry_datablock(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        if let Some(key) = lookup::key_from_id(self.main, id) {
            self.build_shapekeys(key);
        }
        // Link object data evaluation node to exit operation.
        let eval = op(id, NodeType::Geometry, OperationCode::GeometryEval);
        let done = op(id, NodeType::Geometry, OperationCode::GeometryEvalDone);
        self.relate(&eval, &done, "ObData Geom Eval Done");
        // Link object data evaluation to the (final) parameter evaluation.
        self.relate(&comp(id, NodeType::Parameters), &eval, "ObData Geom Params");
        let geometry = comp(id, NodeType::Geometry);
        let Some(data) = self.data(id) else { return };
        match &data.code {
            b"CU" => {
                let Some(cu) = data.own::<dna::Curve>() else { return };
                for (ob, of_geometry, of_transform) in [
                    (cu.bevobj, "Curve Bevel Geometry", "Curve Bevel Transform"),
                    (cu.taperobj, "Curve Taper", ""),
                    (cu.textoncurve, "Text on Curve Geometry", "Text on Curve Transform"),
                ] {
                    let Some(ob) = self.find(ob) else { continue };
                    self.relate(&comp(ob, NodeType::Geometry), &eval, of_geometry);
                    if !of_transform.is_empty() {
                        self.relate(&comp(ob, NodeType::Transform), &eval, of_transform);
                    }
                    self.build_object(ob);
                }
                // Selecting a spline can change the active one, which is drawn.
                let select = op(id, NodeType::BatchCache, OperationCode::GeometrySelectUpdate);
                self.relate(&select, &eval, "Active Spline Update");
            }
            b"CV" => {
                if let Some(surface) = data.own::<dna::Curves>().and_then(|c| self.find(c.surface)) {
                    self.build_object(surface);
                    self.relate(&comp(surface, NodeType::Geometry), &eval, "Curves Object Surface");
                    self.relate(&comp(surface, NodeType::Transform), &eval, "Curves Object Surface");
                }
            }
            b"VO" => {
                if data.own::<dna::Volume>().is_some_and(|v| v.is_sequence != 0) {
                    self.relate(&Key::Time, &geometry, "Volume sequence time");
                }
            }
            b"GP" => {
                self.relate(&Key::Time, &geometry, "Grease Pencil Frame Change");
                for layer in lookup::grease_pencil_layers(data) {
                    let Some(parent) = self.find(layer.parent) else { continue };
                    if self.object_type(parent) == OB_ARMATURE && !layer.parent_bone.is_empty() {
                        let from = Key::Component { id: parent, kind: NodeType::Bone, name: layer.parent_bone.into() };
                        self.relate(&from, &geometry, "Grease Pencil Layer Bone Parent");
                        let from = op(parent, NodeType::Transform, OperationCode::TransformFinal);
                        self.relate(&from, &geometry, "Grease Pencil Layer Armature Parent");
                    } else {
                        let from = comp(parent, NodeType::Transform);
                        self.relate(&from, &geometry, "Grease Pencil Layer Object Parent");
                    }
                }
            }
            b"GD" => {
                self.relate(&Key::Time, &geometry, "GP Frame Change");
                let Some(gpd) = data.own::<dna::bGPdata>() else { return };
                for ma in data.array::<Ptr>(gpd.mat, i32::from(gpd.totcol)) {
                    let Some(ma) = self.find(*ma) else { continue };
                    if self.own::<dna::Material>(ma).is_some_and(|m| !m.gp_style.is_null()) {
                        let from = op(ma, NodeType::Shading, OperationCode::MaterialUpdate);
                        self.relate(&from, &geometry, "Material -> GP Data");
                    }
                }
            }
            _ => {}
        }
    }

    /// `build_object_data_empty`.
    fn build_object_data_empty(&mut self, id: IdRef, ob: &Object) {
        let geometry = comp(id, NodeType::Geometry);
        if let Some(scene) = self.scene {
            let eval = op(id, NodeType::Geometry, OperationCode::GeometryEval);
            self.add(&comp(scene, NodeType::Scene), &eval, "Copy-on-Eval Relation", flag::NO_FLUSH);
        }
        let instance_geometry = op(id, NodeType::Instancing, OperationCode::InstanceGeometry);
        self.relate(&geometry, &instance_geometry, "Transform -> Instance Geometry");
        let synchronize = op(id, NodeType::Synchronization, OperationCode::SynchronizeToOriginal);
        self.relate(&geometry, &synchronize, "Synchronize to Original");
        if let Some(collection) = self.find(ob.instance_collection) {
            let from = comp(collection, NodeType::Geometry);
            self.relate(&from, &geometry, "Collection Geometry -> Empty Geometry");
        }
    }

    pub(super) fn build_armature(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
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
        let Some(camera) = self.own::<dna::Camera>(id) else { return };
        if let Some(focus) = self.find(camera.dof.focus_object) {
            self.build_object(focus);
            let parameters = comp(id, NodeType::Parameters);
            self.relate(&comp(focus, NodeType::Transform), &parameters, "Camera DOF");
            let target = lookup::name(&camera.dof.focus_subtarget);
            if self.object_type(focus) == OB_ARMATURE && !target.is_empty() {
                self.relate(&bone(focus, &target, OperationCode::BoneDone), &parameters, "Camera DOF subtarget");
            }
        }
    }

    fn build_light(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        // For allowing drivers on light properties.
        let shading = comp(id, NodeType::Shading);
        self.relate(&comp(id, NodeType::Parameters), &shading, "Light Shading Parameters");
        let tree = self.own::<dna::Light>(id).and_then(|l| self.find(l.nodetree));
        self.build_own_nodetree(id, tree, &shading, "NTree->Light Parameters");
    }

    /// `build_nodetree`.
    pub(super) fn build_nodetree(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        let Some((data, tree)) = self.data(id).and_then(|d| Some((d, d.own::<bNodeTree>()?))) else { return };
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        let output = op(id, NodeType::NtreeOutput, OperationCode::NtreeOutput);
        let preprocess = |id| op(id, NodeType::NtreeGeometryPreprocess, OperationCode::NtreeGeometryPreprocess);
        let is_geometry = tree.r#type == NTREE_GEOMETRY;
        if is_geometry {
            let copy = op(id, NodeType::CopyOnEval, OperationCode::CopyOnEval);
            self.relate(&copy, &preprocess(id), "Copy-on-Eval -> Preprocess");
            self.add(&preprocess(id), &output, "Preprocess -> Output", flag::NO_FLUSH);
        }
        for (_, node) in data.list::<bNode>(tree.nodes) {
            self.build_idproperties(id, node.prop);
            for list in [node.inputs, node.outputs] {
                for (_, socket) in data.list::<bNodeSocket>(list) {
                    self.build_idproperties(id, socket.prop);
                    if let Some(used) = lookup::socket_id(data, socket) {
                        self.build_ptr(used);
                    }
                }
            }
            // Attribute nodes can read the frame.
            if tree.r#type == NTREE_SHADER
                && str_of(&node.idname) == "ShaderNodeAttribute"
                && let Some(attr) = data.one::<dna::NodeShaderAttribute>(node.storage)
                && attr.r#type == SHD_ATTRIBUTE_VIEW_LAYER
                && str_of(&attr.name) == "frame_current"
            {
                self.relate(&Key::Time, &output, "TimeSrc -> Node");
            }
            let Some(used) = self.find(node.id) else { continue };
            match &self.code(used) {
                b"MA" => {
                    self.build_material(used, None);
                    self.relate(&comp(used, NodeType::Shading), &output, "Material -> Node");
                }
                b"TE" => {
                    self.build_texture(used);
                    self.relate(&comp(used, NodeType::GenericDatablock), &output, "Texture -> Node");
                }
                b"IM" => {
                    self.build_image(used);
                    self.relate(&comp(used, NodeType::GenericDatablock), &output, "Image -> Node");
                }
                b"OB" => {
                    self.build_object(used);
                    self.relate(&comp(used, NodeType::Transform), &output, "Object Transform -> Node");
                    // `object_have_geometry_component`.
                    if matches!(
                        self.object_type(used),
                        OB_MESH | OB_CURVES_LEGACY | OB_FONT | OB_SURF | OB_MBALL | OB_LATTICE
                    ) {
                        self.relate(&comp(used, NodeType::Geometry), &output, "Object Geometry -> Node");
                    }
                }
                b"SC" => {
                    self.build_scene_parameters(used);
                    if let Some(camera) = self.own::<dna::Scene>(used).and_then(|s| self.find(s.camera)) {
                        self.build_object(camera);
                    }
                }
                b"MS" => {
                    self.build_mask(used);
                    let from = op(used, NodeType::Parameters, OperationCode::MaskEval);
                    self.relate(&from, &output, "Mask -> Node");
                }
                b"MC" => {
                    self.build_generic_id(used);
                    let from = op(used, NodeType::Parameters, OperationCode::MovieclipEval);
                    self.relate(&from, &output, "Clip -> Node");
                }
                b"VF" => {
                    self.build_vfont(used);
                    self.relate(&comp(used, NodeType::Parameters), &output, "VFont -> Node");
                }
                b"GR" => self.build_collection(false, used),
                b"NT" if lookup::is_group_node(node) => {
                    self.build_nodetree(used);
                    self.relate(&comp(used, NodeType::NtreeOutput), &output, "Group Node");
                    if self.own::<bNodeTree>(used).is_some_and(|t| t.r#type == NTREE_GEOMETRY) {
                        self.relate(&preprocess(used), &preprocess(id), "Group Node Preprocess");
                    }
                }
                _ => {}
            }
        }
        for prop in lookup::interface_properties(data, tree) {
            self.build_idproperties(id, prop);
        }
        if self.has_anim_component(id) {
            let animation = comp(id, NodeType::Animation);
            self.relate(&animation, &output, "NTree Shading Parameters");
            if is_geometry {
                self.relate(&animation, &preprocess(id), "NTree Animation -> Preprocess");
            }
        }
    }

    /// `build_material`. `owner` is what is drawn with it.
    pub(super) fn build_material(&mut self, id: IdRef, owner: Option<IdRef>) {
        if let Some(owner) = owner {
            let to = op(owner, NodeType::Shading, OperationCode::Shading);
            self.relate(&comp(id, NodeType::Shading), &to, "Material -> Owner Shading");
        }
        if self.is_built(id) {
            return;
        }
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        let update = op(id, NodeType::Shading, OperationCode::MaterialUpdate);
        self.relate(&comp(id, NodeType::Parameters), &update, "Material's parameters");
        let tree = self.own::<dna::Material>(id).and_then(|m| self.find(m.nodetree));
        self.build_own_nodetree(id, tree, &update, "Material's NTree");
    }

    fn build_materials(&mut self, owner: IdRef, materials: &[Ptr]) {
        for material in materials {
            if let Some(material) = self.find(*material) {
                self.build_material(material, Some(owner));
            }
        }
    }

    pub(super) fn build_texture(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        let texture = comp(id, NodeType::GenericDatablock);
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        let Some(tex) = self.own::<dna::Tex>(id) else { return };
        let tree = self.find(tex.nodetree);
        self.build_own_nodetree(id, tree, &texture, "Texture's NTree");
        if i32::from(tex.r#type) == TEX_IMAGE
            && let Some(image) = self.find(tex.ima)
        {
            self.build_image(image);
            self.relate(&comp(image, NodeType::GenericDatablock), &texture, "Texture Image");
        }
        if self.has_anim_component(id) {
            self.relate(&comp(id, NodeType::Animation), &texture, "Datablock Animation");
        }
        if self.data(id).is_some_and(|d| lookup::image_user_id_has_animation(self.main, d)) {
            self.relate(&comp(id, NodeType::ImageAnimation), &texture, "Datablock Image Animation");
        }
    }

    fn build_image(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.build_id_properties(id);
        self.build_parameters(id);
    }

    pub(super) fn build_cachefile(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        let cache = comp(id, NodeType::Cache);
        if self.has_anim_component(id) {
            self.relate(&comp(id, NodeType::Animation), &cache, "Datablock Animation");
        }
        if self.has_driver_component(id) {
            self.relate(&comp(id, NodeType::Parameters), &cache, "Drivers -> Cache Eval");
        }
        if self.own::<dna::CacheFile>(id).is_some_and(|c| c.is_sequence != 0) {
            let update = op(id, NodeType::Cache, OperationCode::FileCacheUpdate);
            self.relate(&Key::Time, &update, "TimeSrc -> Cache File Eval");
        }
    }

    pub(super) fn build_mask(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        let Some(data) = self.data(id) else { return };
        let animation = op(id, NodeType::Animation, OperationCode::MaskAnimation);
        if lookup::mask_is_animated(data) {
            self.relate(&Key::Time, &animation, "TimeSrc -> Mask Animation");
        }
        let eval = op(id, NodeType::Parameters, OperationCode::MaskEval);
        self.relate(&animation, &eval, "Mask Animation -> Mask Eval");
        for parent in lookup::mask_parents(data) {
            let Some(clip) = self.find(parent.id) else { continue };
            self.build_id(clip);
            if parent.id_type == i32::from(i16::from_le_bytes(*b"MC")) {
                let from = op(clip, NodeType::Parameters, OperationCode::MovieclipEval);
                self.relate(&from, &eval, "Movie Clip -> Mask Eval");
            }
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

    fn build_speaker(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        if let Some(sound) = self.own::<dna::Speaker>(id).and_then(|s| self.find(s.sound)) {
            self.build_sound(sound);
            self.relate(&comp(sound, NodeType::Audio), &comp(id, NodeType::Audio), "Sound -> Speaker");
        }
    }

    pub(super) fn build_sound(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.build_id_properties(id);
        self.build_animdata(id);
        self.build_parameters(id);
        self.relate(&comp(id, NodeType::Parameters), &comp(id, NodeType::Audio), "Parameters -> Audio");
    }

    fn build_vfont(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.build_parameters(id);
        self.build_id_properties(id);
    }

    /// `build_nested_datablock`: an ID that is part of another, or used as one.
    fn build_nested_datablock(&mut self, owner: IdRef, id: IdRef, flush_cow_changes: bool) {
        let copy = |id| op(id, NodeType::CopyOnEval, OperationCode::CopyOnEval);
        let flags = if flush_cow_changes { 0 } else { flag::NO_FLUSH };
        self.add(&copy(id), &copy(owner), "Eval Order", flags);
    }

    /// `build_copy_on_write_relations`: every component comes after the copy of its ID.
    fn build_copy_on_write_relations(&mut self, id_node: u32) {
        let Some(node) = self.graph.id_nodes.get(id_node as usize) else { return };
        let (id, code) = (node.id, node.code);
        if !eval_copy_is_needed(code) {
            return;
        }
        let Some(copy) =
            self.graph.find_component(id_node, NodeType::CopyOnEval, "").and_then(|c| self.graph.component(c)?.exit())
        else {
            return;
        };
        for c in self.graph.components_in_map_order(id_node) {
            let Some(component) = self.graph.component(c) else { continue };
            let kind = component.kind;
            if kind == NodeType::CopyOnEval {
                continue;
            }
            // Most components only have to come later; a new copy isn't a change of them. These are
            // made again from the new copy.
            let mut flags = flag::NO_FLUSH | flag::GODMODE;
            if matches!(
                (&code, kind),
                (b"ME" | b"CV" | b"PT" | b"VO", NodeType::Geometry)
                    | (b"CF", NodeType::Cache)
                    // The sound itself has no update of its own.
                    | (b"SO", _)
                    | (_, NodeType::LayerCollections)
                    | (b"MS", NodeType::Parameters)
                    | (b"GR", NodeType::Hierarchy)
            ) {
                flags &= !flag::NO_FLUSH;
            }
            let name = "Copy-on-Eval Dependency";
            let entry = component.entry();
            if let Some(entry) = entry {
                self.graph.add_new_relation(copy, entry, name.into(), flags);
            }
            // All dangling operations should also be executed after copy-on-evaluation.
            for op in self.graph.operations_in_map_order(c) {
                if Some(op) == entry {
                    continue;
                }
                let has_same_comp_dependency = self
                    .graph
                    .inlinks(op)
                    .any(|(_, r)| self.graph.operation(r.from).is_some_and(|from| from.owner == c));
                if !has_same_comp_dependency {
                    self.graph.add_new_relation(copy, op, name.into(), flags);
                }
            }
        }
        // An object is copied after its data, as it looks at it.
        if &code == b"OB"
            && let Some(data) = self.own::<Object>(id).and_then(|o| self.find(o.data))
            && eval_copy_is_needed(self.code(data))
        {
            let from = op(data, NodeType::CopyOnEval, OperationCode::CopyOnEval);
            self.add(&from, &Key::Node(copy), "Eval Order", flag::GODMODE);
        }
    }
}
