// SPDX-FileCopyrightText: 2020 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/depsgraph/intern/builder/deg_builder_relations_drivers.cc and the
// animation part of deg_builder_relations.cc (v5.3.1).

//! The relations of animation and drivers: from the time to what it changes, from what drivers read
//! to what they write.

use super::anim_data::{anim_data, driver_depends_on_time, fcurves_for_slot, nlatrack_is_enabled};
use super::eval_copy_is_needed;
use super::lookup::{self, name};
use super::relations::{Key, RelationBuilder, bone, comp, op, op_named};
use super::rna::{Source, affects_parameters_node, driver_target};
use super::rna_paths::{self, rna_id_pointer};
use crate::node::relation_flag as flag;
use crate::node::*;
use crate::parts::{RnaPointer, RnaProp, RnaType};
use blenkernel::bmain::{IdData, IdRef, Main};
use blenkernel::dna_enums::*;
use dna::{FCurve, ListBase, NlaStrip, NlaTrack, Object, bPoseChannel};
use rustc_hash::FxHashSet;

/// A path's end, resolved.
type Resolved = (RnaPointer, Option<RnaProp>);

/// `data_path_maybe_shared`: writing to the property a driver is for may have to make a copy of shared
/// data first, which must not be done by several drivers at once.
pub(super) fn data_path_maybe_shared(main: &Main, id: IdRef, path: &str) -> bool {
    // As it is hard to find out whether data is shared, what is known not to be is listed.
    if path.starts_with("[\"") && path.ends_with("\"]") {
        return false;
    }
    let Some(data) = main.id(id).map(|id| &id.data) else { return true };
    match &data.code {
        b"OB" => {
            let is_armature = data.own::<Object>().is_some_and(|o| i32::from(o.r#type) == OB_ARMATURE);
            !(is_armature && path.starts_with("pose.bones["))
        }
        b"KE" => !(path.starts_with("key_blocks[") && path.ends_with("].value")),
        _ => true,
    }
}

impl RelationBuilder<'_> {
    /// `RNA_path_resolve_full`.
    fn resolve(&self, from: &RnaPointer, path: &str) -> Option<Resolved> {
        rna_paths::resolve(self.main, from, path)
    }

    /// `check_id_has_anim_component`.
    pub(super) fn has_anim_component(&self, id: IdRef) -> bool {
        anim_data(self.main, id).is_some_and(|(_, a)| self.find(a.action).is_some() || !a.nla_tracks.first_.is_null())
    }

    /// `check_id_has_driver_component`.
    pub(super) fn has_driver_component(&self, id: IdRef) -> bool {
        anim_data(self.main, id).is_some_and(|(_, a)| !a.drivers.first_.is_null())
    }

    /// `build_animdata`.
    pub(super) fn build_animdata(&mut self, id: IdRef) {
        self.build_animation_images(id);
        self.build_animdata_curves(id);
        self.build_animdata_drivers(id);
        if self.has_anim_component(id) {
            self.relate(&comp(id, NodeType::Animation), &comp(id, NodeType::Parameters), "Animation -> Parameters");
            // `build_animdata_force`: an animated force field makes the rigid bodies' world again.
            let data = self.data(id);
            let field = data.and_then(|d| d.one::<dna::PartDeflect>(d.own::<Object>()?.pd));
            if field.is_some_and(|pd| i32::from(pd.forcefield) != PFIELD_NULL)
                && let Some(scene) = self.scene
            {
                let to = op(scene, NodeType::Transform, OperationCode::RigidbodyRebuild);
                self.relate(&comp(id, NodeType::Animation), &to, "Animation -> Rigid Body");
            }
        }
    }

    fn build_animdata_curves(&mut self, id: IdRef) {
        let Some((data, adt)) = anim_data(self.main, id) else { return };
        let action = self.find(adt.action);
        if let Some(action) = action {
            self.build_action(action);
        }
        if action.is_none() && adt.nla_tracks.first_.is_null() {
            return;
        }
        let key = |opcode| op(id, NodeType::Animation, opcode);
        let eval = key(OperationCode::AnimationEval);
        self.relate(&key(OperationCode::AnimationEntry), &eval, "Init -> Eval");
        self.relate(&eval, &key(OperationCode::AnimationExit), "Eval -> Exit");
        let animation = comp(id, NodeType::Animation);
        if let Some(action) = action {
            self.relate(&comp(action, NodeType::Animation), &animation, "Action -> Animation");
        }
        // To the properties that the curves are for.
        let Some(from) = self.exit_of(&animation) else { return };
        if let Some(action) = action {
            self.build_animdata_action_targets(id, adt.slot_handle, from, action);
        }
        for (_, track) in data.list::<NlaTrack>(adt.nla_tracks).filter(|(_, t)| nlatrack_is_enabled(adt, t)) {
            self.build_animdata_nlastrip_targets(id, data, from, track.strips, 0);
        }
    }

    fn build_animdata_nlastrip_targets(&mut self, id: IdRef, data: &IdData, from: u32, strips: ListBase, depth: usize) {
        if depth > 64 {
            return;
        }
        for (_, strip) in data.list::<NlaStrip>(strips) {
            if let Some(action) = self.find(strip.act) {
                self.build_action(action);
                let to = comp(id, NodeType::Animation);
                self.relate(&comp(action, NodeType::Animation), &to, "Action -> Animation");
                self.build_animdata_action_targets(id, strip.action_slot_handle, from, action);
            } else {
                self.build_animdata_nlastrip_targets(id, data, from, strip.strips, depth + 1);
            }
        }
    }

    /// `build_animdata_action_targets`.
    fn build_animdata_action_targets(&mut self, id: IdRef, slot_handle: i32, from: u32, action: IdRef) {
        let (Some(own), Some(data)) = (rna_id_pointer(self.main, id), self.data(action)) else { return };
        for fcu in fcurves_for_slot(data, slot_handle) {
            let path = data.string(fcu.rna_path_ptr);
            self.build_animdata_fcurve_target(id, &own, from, &path);
        }
    }

    /// `build_animdata_fcurve_target`.
    fn build_animdata_fcurve_target(&mut self, id: IdRef, own: &RnaPointer, from: u32, path: &str) {
        let Some((ptr, prop)) = self.resolve(own, path) else { return };
        let Some(to) = self.entry_of(&Key::Rna { ptr, prop: prop.as_ref(), source: Source::Entry }) else { return };
        let animation = comp(id, NodeType::Animation);
        // One relation to the whole pose instead of one to each bone: bones start after it anyway.
        if self.graph.operation(to).is_some_and(|o| o.opcode == OperationCode::BoneLocal) {
            let init = op(id, NodeType::EvalPose, OperationCode::PoseInit);
            self.add(&animation, &init, "Animation -> Prop", flag::CHECK_BEFORE_ADD);
            return;
        }
        self.graph.add_new_relation(from, to, "Animation -> Prop".into(), flag::CHECK_BEFORE_ADD);
        // Animation of another ID inside of this one comes after that one's copy.
        let other = self.graph.id_node_of(to).filter(|n| Some(*n) != self.graph.id_node_of(from));
        if let Some(other) = other.and_then(|n| self.graph.id_nodes.get(n as usize)).map(|n| n.id) {
            self.add(
                &comp(other, NodeType::CopyOnEval),
                &animation,
                "Animated Copy-on-Eval -> Animation",
                flag::CHECK_BEFORE_ADD | flag::NO_FLUSH,
            );
        }
    }

    fn build_animdata_drivers(&mut self, id: IdRef) {
        let Some((data, adt)) = anim_data(self.main, id) else { return };
        if adt.drivers.first_.is_null() {
            return;
        }
        let animation = comp(id, NodeType::Animation);
        let unshare = op(id, NodeType::Parameters, OperationCode::DriverUnshare);
        let has_animation = !adt.action.is_null() || !adt.nla_tracks.first_.is_null();
        for (_, fcu) in data.list::<FCurve>(adt.drivers) {
            let path = data.string(fcu.rna_path_ptr);
            let driver = op_named(id, NodeType::Parameters, OperationCode::Driver, &path, fcu.array_index);
            self.build_driver(id, data, fcu, &path, &driver);
            // Drivers go after animation.
            if has_animation {
                self.relate(&animation, &driver, "AnimData Before Drivers");
            }
            if data_path_maybe_shared(self.main, id, &path) {
                self.relate(&unshare, &driver, "Un-share shared data before drivers");
            }
        }
        let exit = op(id, NodeType::Animation, OperationCode::AnimationExit);
        if self.has_node(&exit) && self.has_node(&unshare) {
            self.relate(&exit, &unshare, "AnimData Before Un-share");
        }
    }

    fn build_animation_images(&mut self, id: IdRef) {
        if !lookup::has_image_animation(self.main, id) {
            return;
        }
        let image = op(id, NodeType::ImageAnimation, OperationCode::ImageAnimation);
        self.relate(&Key::Time, &image, "TimeSrc -> Image Animation");
        // After the update of the material, which makes it anew for the GPU.
        let (kind, opcode, name) = match &self.code(id) {
            b"MA" => (NodeType::Shading, OperationCode::MaterialUpdate, "Material Update -> Image Animation"),
            b"WO" => (NodeType::Shading, OperationCode::WorldUpdate, "World Update -> Image Animation"),
            b"NT" => (NodeType::NtreeOutput, OperationCode::NtreeOutput, "NTree Output -> Image Animation"),
            _ => return,
        };
        self.relate(&op(id, kind, opcode), &image, name);
    }

    /// `build_action`.
    pub(super) fn build_action(&mut self, id: IdRef) {
        if self.is_built(id) {
            return;
        }
        self.build_parameters(id);
        self.build_id_properties(id);
        let Some((data, action)) = self.data(id).and_then(|d| Some((d, d.own::<dna::bAction>()?))) else { return };
        for (_, marker) in data.list::<dna::TimeMarker>(action.markers) {
            self.build_idproperties(id, marker.prop);
        }
        // `Action::is_empty`.
        let is_empty = action.layer_array_num == 0
            && action.slot_array_num == 0
            && action.curves.first_.is_null()
            && action.groups.first_.is_null();
        if !is_empty {
            self.relate(&Key::Time, &comp(id, NodeType::Animation), "TimeSrc -> Animation");
        }
    }

    fn build_driver(&mut self, id: IdRef, data: &IdData, fcu: &FCurve, path: &str, driver: &Key<'_>) {
        self.build_driver_data(id, path, driver);
        let Some(d) = data.one::<dna::ChannelDriver>(fcu.driver) else { return };
        self.build_driver_variables(id, data, d, path, driver);
        // It is hard to tell whether Python looks at the time, so most of it is taken to.
        if driver_depends_on_time(data, d) {
            self.relate(&Key::Time, driver, "TimeSrc -> Driver");
        }
    }

    /// `build_driver_data`: what the driver writes to.
    fn build_driver_data(&mut self, id: IdRef, path: &str, driver: &Key<'_>) {
        if path.is_empty() {
            return;
        }
        let Some((ptr, prop)) = rna_id_pointer(self.main, id).and_then(|own| self.resolve(&own, path)) else { return };
        let mut owner = ptr.owner;
        let is_bone = ptr.kind == RnaType::Bone;
        // A bone come to through an object is the armature's.
        if is_bone
            && &self.code(owner) == b"OB"
            && let Some(arm) = self.own::<Object>(owner).and_then(|o| self.find(o.data))
        {
            owner = arm;
        }
        if is_bone && &self.code(owner) == b"AR" {
            let prop = prop.map(|p| p.identifier).unwrap_or_default();
            self.build_driver_armature_bone(id, owner, &ptr, &prop, driver);
        } else {
            let entry = Key::Rna { ptr, prop: prop.as_ref(), source: Source::Entry };
            if self.has_node(&entry) {
                self.relate(driver, &entry, "Driver -> Driven Property");
            }
            // As with curves: a driver of another ID inside of this one waits for that one's copy.
            if ptr.owner != id {
                let copy = comp(ptr.owner, NodeType::CopyOnEval);
                self.add(&copy, driver, "Driven Copy-on-Eval -> Driver", flag::CHECK_BEFORE_ADD);
            }
            if affects_parameters_node(&ptr, prop.as_ref()) {
                let exit = Key::Rna { ptr, prop: prop.as_ref(), source: Source::Exit };
                let eval = op(id, NodeType::Parameters, OperationCode::ParametersEval);
                self.relate(&exit, &eval, "Driven Property -> Properties");
            }
        }
        // Any driver of a node tree is taken to change what comes out of it.
        if &self.code(owner) == b"NT" {
            self.relate(driver, &comp(owner, NodeType::NtreeOutput), "Drivers -> NTree Output");
            if self.own::<dna::bNodeTree>(owner).is_some_and(|t| t.r#type == NTREE_GEOMETRY) {
                let to = op(id, NodeType::NtreeGeometryPreprocess, OperationCode::NtreeGeometryPreprocess);
                self.relate(driver, &to, "Drivers -> NTree Geo Preprocess");
            }
        }
    }

    /// A driver of a bone of an armature: for the bones of all objects that have it.
    fn build_driver_armature_bone(
        &mut self,
        id: IdRef,
        armature: IdRef,
        ptr: &RnaPointer,
        prop: &str,
        driver: &Key<'_>,
    ) {
        let found = self.data(armature).and_then(|d| d.one::<dna::Bone>(ptr.data)).map(|b| name(&b.name));
        let Some(bone_name) = found else { return };
        let objects: Vec<IdRef> = self.graph.id_nodes.iter().filter(|n| &n.code == b"OB").map(|n| n.id).collect();
        for ob_id in objects {
            let Some((data, ob)) = self.data(ob_id).and_then(|d| Some((d, d.own::<Object>()?))) else { continue };
            if self.find(ob.data) != Some(armature) {
                continue;
            }
            let has_bone = data
                .one::<dna::bPose>(ob.pose)
                .is_some_and(|p| data.list::<bPoseChannel>(p.chanbase).any(|(_, c)| name(&c.name) == bone_name));
            if !has_bone {
                continue;
            }
            let opcode = if !prop.starts_with("bbone_") {
                OperationCode::BoneLocal
            } else if self.check_pchan_has_bbone(ob_id, &bone_name) {
                OperationCode::BoneSegments
            } else {
                OperationCode::BoneDone
            };
            self.relate(driver, &bone(ob_id, &bone_name, opcode), "Arm Bone -> Driver -> Bone");
        }
        if armature != id {
            let copy = comp(armature, NodeType::CopyOnEval);
            self.add(&copy, driver, "Driven Copy-on-Eval -> Driver", flag::CHECK_BEFORE_ADD);
        }
    }

    /// `build_driver_variables`: what the driver reads.
    fn build_driver_variables(
        &mut self,
        id: IdRef,
        data: &IdData,
        d: &dna::ChannelDriver,
        path: &str,
        driver: &Key<'_>,
    ) {
        let own = rna_id_pointer(self.main, id).and_then(|own| self.resolve(&own, path));
        for (_, var) in data.list::<dna::DriverVar>(d.variables) {
            for target in var.targets.iter().take(usize::try_from(var.num_targets).unwrap_or(0)) {
                let Some(prop) = driver_target(self.main, self.graph, var, target) else { continue };
                let target_id = prop.owner;
                self.build_id(target_id);
                let path = data.string(target.rna_path);
                self.build_driver_id_property(&prop, &path);
                let object = (&self.code(target_id) == b"OB").then(|| self.object_type(target_id));
                let pchan = name(&target.pchan_name);
                let is_struct = i32::from(target.flag) & DTAR_FLAG_STRUCT_REF != 0;
                if is_struct && object == Some(OB_ARMATURE) && !pchan.is_empty() {
                    let variable = bone(target_id, &pchan, OperationCode::BoneDone);
                    if !self.has_node(&variable) || self.is_same_bone_dependency(&variable, own.as_ref()) {
                        continue;
                    }
                    self.relate(&variable, driver, "Bone Target -> Driver");
                } else if is_struct {
                    // A driver that reads the transform of its own ID would wait for itself.
                    if target_id == id {
                        continue;
                    }
                    let from = op(target_id, NodeType::Transform, OperationCode::TransformFinal);
                    self.relate(&from, driver, "Target -> Driver");
                } else if !path.is_empty() {
                    self.build_driver_rna_path_variable(driver, own.as_ref(), target_id, &prop, &path);
                    if let Some(camera_path) = self.path_relative_to_scene_camera(&prop, &path)
                        && let Some(scene) = self.scene
                    {
                        self.build_driver_scene_camera_variable(driver, own.as_ref(), scene, camera_path);
                    }
                    // Reading an object's mesh can change the evaluated one.
                    let is_geometry = object.is_some_and(is_geometry_type);
                    if is_geometry && (path == "data" || path.starts_with("data.")) {
                        self.relate(&comp(target_id, NodeType::Geometry), driver, "ID -> Driver");
                    }
                }
            }
        }
    }

    /// The cameras that markers switch to, all of them, and the time that switches them.
    fn build_driver_scene_camera_variable(
        &mut self,
        driver: &Key<'_>,
        own: Option<&Resolved>,
        scene: IdRef,
        path: &str,
    ) {
        let cameras = lookup::marker_cameras(self.main, scene);
        for camera in &cameras {
            let Some(ptr) = rna_id_pointer(self.main, *camera) else { continue };
            self.build_driver_id_property(&ptr, path);
            self.build_driver_rna_path_variable(driver, own, scene, &ptr, path);
        }
        if !cameras.is_empty() {
            self.relate(&Key::Time, driver, "TimeSrc -> Driver Camera Ref");
        }
    }

    fn build_driver_rna_path_variable(
        &mut self,
        driver: &Key<'_>,
        own: Option<&Resolved>,
        target_id: IdRef,
        target: &RnaPointer,
        path: &str,
    ) {
        let Some((ptr, prop)) = self.resolve(target, path) else { return };
        let variable = Key::Rna { ptr, prop: prop.as_ref(), source: Source::Exit };
        if self.is_same_bone_dependency(&variable, own) || self.is_same_nodetree_node_dependency(&variable, own) {
            return;
        }
        self.relate(&variable, driver, "RNA Target -> Driver");
        // The path may go through one ID to another, as `data` of an object does. Then both count. Scenes
        // change too often for that.
        if target_id != ptr.owner && &self.code(target_id) != b"SC" && eval_copy_is_needed(self.code(target_id)) {
            self.relate(&comp(target_id, NodeType::CopyOnEval), driver, "Target ID -> Driver");
        }
    }

    /// `build_driver_id_property`.
    fn build_driver_id_property(&mut self, target: &RnaPointer, path: &str) {
        if path.is_empty() {
            return;
        }
        let Some((ptr, Some(prop))) = self.resolve(target, path) else { return };
        if !affects_parameters_node(&ptr, Some(&prop)) {
            return;
        }
        self.build_id(ptr.owner);
        let of_parameters = |opcode| op(ptr.owner, NodeType::Parameters, opcode);
        let check = flag::CHECK_BEFORE_ADD;
        let key = if ptr.kind == RnaType::PoseBone {
            let pchan = self.data(ptr.owner).and_then(|d| d.one::<bPoseChannel>(ptr.data));
            let key = Key::Operation {
                id: ptr.owner,
                kind: NodeType::Bone,
                component: pchan.map(|p| name(&p.name)).unwrap_or_default().into(),
                opcode: OperationCode::IdProperty,
                name: prop.identifier.as_str().into(),
                name_tag: -1,
            };
            // So that tagging the object's parameters reaches its bones' properties.
            self.add(&of_parameters(OperationCode::ParametersEntry), &key, "Init -> ID Property", check);
            key
        } else {
            op_named(ptr.owner, NodeType::Parameters, OperationCode::IdProperty, &prop.identifier, -1)
        };
        self.add(&key, &of_parameters(OperationCode::ParametersExit), "ID Property -> Done", check);
    }

    /// The operations at both ends of a relation from a variable to the property that is driven.
    fn variable_and_own(&mut self, from: &Key<'_>, own: Option<&Resolved>) -> Option<(u32, u32)> {
        let (ptr, prop) = own?;
        let from = self.exit_of(from)?;
        let to = self.entry_of(&Key::Rna { ptr: *ptr, prop: prop.as_ref(), source: Source::Entry })?;
        Some((from, to))
    }

    /// `is_same_bone_dependency`: a driver of a bone that reads the same bone's transform, as rigs have
    /// them. It isn't a dependency, or the bone would wait for itself.
    fn is_same_bone_dependency(&mut self, from: &Key<'_>, own: Option<&Resolved>) -> bool {
        let Some((from, to)) = self.variable_and_own(from, own) else { return false };
        let graph = &self.graph;
        let opcode = |op: u32| graph.operation(op).map(|o| o.opcode);
        let bone_of = |op: u32| graph.component_of(op).map(|c| c.name);
        graph.id_node_of(from) == graph.id_node_of(to)
            && opcode(from) == Some(OperationCode::BoneDone)
            && opcode(to) == Some(OperationCode::BoneLocal)
            && bone_of(from) == bone_of(to)
    }

    /// `is_same_nodetree_node_dependency`: a driver of a node tree that reads the same tree.
    fn is_same_nodetree_node_dependency(&mut self, from: &Key<'_>, own: Option<&Resolved>) -> bool {
        let Some((from, to)) = self.variable_and_own(from, own) else { return false };
        let graph = &self.graph;
        let is_eval = |op: u32| graph.operation(op).is_some_and(|o| o.opcode == OperationCode::ParametersEval);
        let node = graph.id_node_of(from);
        node == graph.id_node_of(to)
            && node.and_then(|n| graph.id_nodes.get(n as usize)).is_some_and(|n| &n.code == b"NT")
            && is_eval(from)
            && is_eval(to)
    }

    /// `build_driver_relations`: drivers that write to the same memory, as elements of one array or bits of
    /// one number, go one after the other.
    pub(super) fn build_driver_relations(&mut self, id_node: u32) {
        let Some(id) = self.graph.id_nodes.get(id_node as usize).map(|n| n.id) else { return };
        let Some((data, adt)) = anim_data(self.main, id) else { return };
        let Some(own) = rna_id_pointer(self.main, id) else { return };
        // By what comes before the last property of their paths.
        let mut groups: Vec<(String, Vec<Driver>)> = Vec::new();
        for (_, fcu) in data.list::<FCurve>(adt.drivers) {
            let path = data.string(fcu.rna_path_ptr);
            if path.is_empty() {
                continue;
            }
            // `determine_relations_needed`.
            let (needed, is_array) = if fcu.array_index > 0 {
                (true, true)
            } else {
                let prop = self.resolve(&own, &path).and_then(|(_, p)| p);
                prop.map_or((false, false), |p| (p.is_array || p.is_bits, p.is_array))
            };
            if !needed {
                continue;
            }
            // `split_rna_path`.
            let (prefix, suffix) = match path.rsplit_once('.') {
                Some((prefix, suffix)) if !suffix.is_empty() => (prefix, suffix),
                _ => ("", path.as_ref()),
            };
            let key = op_named(id, NodeType::Parameters, OperationCode::Driver, &path, fcu.array_index);
            let Some(node) = self.entry_of(&key) else { continue };
            let driver = Driver { node, suffix: suffix.to_owned(), is_array };
            match groups.iter_mut().find(|(p, _)| p == prefix) {
                Some((_, group)) => group.push(driver),
                None => groups.push((prefix.to_owned(), vec![driver])),
            }
        }
        for (_, group) in &groups {
            // Each is tied to another one where that makes no circle.
            for (i, from) in group.iter().enumerate() {
                for k in 1..group.len() {
                    let to_index = (i + k) % group.len();
                    let Some(to) = group.get(to_index) else { continue };
                    if from.node == to.node {
                        continue;
                    }
                    // Elements of one array, in order, never make one.
                    let is_same_array = from.is_array && to.is_array && from.suffix == to.suffix;
                    if !(i < to_index && is_same_array) {
                        if self.is_reachable(to.node, from.node) {
                            continue;
                        }
                        // In order already.
                        if self.is_reachable(from.node, to.node) {
                            break;
                        }
                    }
                    self.graph.add_new_relation(from.node, to.node, "Driver Serialization".into(), 0);
                    break;
                }
            }
        }
    }

    /// `is_reachable`: whether `to` comes after `from` by the relations there are.
    fn is_reachable(&self, from: u32, to: u32) -> bool {
        let mut seen = FxHashSet::default();
        let mut todo = vec![to];
        while let Some(op) = todo.pop() {
            if op == from {
                return true;
            }
            todo.extend(self.graph.inlinks(op).map(|(_, r)| r.from).filter(|f| *f != NONE && seen.insert(*f)));
        }
        false
    }
}

/// `OB_TYPE_IS_GEOMETRY`.
fn is_geometry_type(kind: i32) -> bool {
    matches!(
        kind,
        OB_MESH
            | OB_CURVES_LEGACY
            | OB_SURF
            | OB_FONT
            | OB_MBALL
            | OB_LATTICE
            | OB_CURVES
            | OB_POINTCLOUD
            | OB_VOLUME
            | OB_GREASE_PENCIL
    )
}

/// `DriverDescriptor`.
struct Driver {
    node: u32,
    /// The property at the end of the path.
    suffix: String,
    is_array: bool,
}
