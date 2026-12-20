// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The animation of a file's IDs, with the objects and poses it moves.
//!
//! [`AnimScene`] holds the IDs of a file with their animation and its objects with their poses,
//! evaluates them at a time, and is where drivers find their targets. Animated values are written
//! through RNA ([`RnaProps`]) into a copy of the file's data, as the original writes them into its
//! evaluated copies; what objects, bones, constraints and shape keys took from that data then takes
//! the changed bytes over.
//!
//! **Until the dependency graph** the order of evaluation comes from `anim_graph.rs`.

use crate::action::{Actions, AnimatedId, is_before_slots};
use crate::anim_data::AnimData;
use crate::anim_enums::*;
use crate::anim_graph::{self, Driven, Op};
use crate::anim_rna::{RnaId, RnaProps};
use crate::anim_sys::{AnimCache, AnimatedData, PropId, PropInfo, evaluate_animdata, evaluate_drivers};
use crate::constraint::world_to_local;
use crate::fcurve_driver::{BoneTransform, DriverContext, DriverSource, ObjectTransform, PropertyValue};
use crate::id_read::IdReader;
use crate::object_eval::{EvalObject, EvalObjects};
use crate::rig_place::{Owner, Places};
use blenloader::{BlendError, BlendFile, upgrade};
use dna::{Ptr, str_of};
use rna::{BlenderRna, DataPtr, FileData, PointerRna, Rna, RnaData};
use rustc_hash::{FxHashMap, FxHashSet};
use std::ops::Range;

/// The bytes of a property that something evaluated has a copy of.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Patch {
    owner: Owner,
    /// The struct.
    base: DataPtr,
    bytes: Range<usize>,
}

/// An ID with its animation.
pub struct AnimatedIdData {
    pub id: AnimatedId,
    pub adt: AnimData,
    /// Its properties that were looked up.
    pub props: RnaProps,
    ptr: PointerRna,
    cache: AnimCache,
    patches: Vec<Patch>,
    /// How many of the properties have their patch.
    patched: usize,
}

/// The IDs of a file that the animation system works on: those with animation, and all objects, with
/// what is evaluated of them.
pub struct AnimScene<'a> {
    pub actions: Actions,
    pub ids: FxHashMap<Ptr, AnimatedIdData>,
    /// The objects, their poses and paths.
    pub objects: EvalObjects<'a>,
    /// The data of the file that properties are in, as it is now.
    pub data: FileData,
    rna: &'a BlenderRna,
    places: Places,
    /// The active scene, and the path of its view layer from there.
    active: Option<(Ptr, String)>,
    /// The order things are evaluated in, once it was needed.
    order: Option<Vec<Op>>,
}

/// An ID taken apart, for what changes its animation (inserting keys).
pub struct IdParts<'s> {
    pub data: RnaId<'s, 's>,
    pub adt: &'s mut AnimData,
    pub id: &'s mut AnimatedId,
    pub actions: &'s mut Actions,
}

impl<'a> AnimScene<'a> {
    /// Reads a file. `rna` are the definitions of all properties (`makesrna::blender_rna`).
    pub fn read(file: &'a BlendFile, rna: &'a BlenderRna) -> Result<AnimScene<'a>, BlendError> {
        let (blocks, _) = upgrade::upgraded_blocks(file)?;
        let data = FileData::new(&blocks);
        let objects = EvalObjects::read(file);
        let mut scene = AnimScene {
            actions: Actions::read(file),
            ids: FxHashMap::default(),
            places: Places::new(file, &data, &objects),
            objects,
            data,
            rna,
            active: None,
            order: None,
        };
        let mut global = None;
        for (i, b) in file.blocks().iter().enumerate() {
            let Some(block) = u32::try_from(i).ok().and_then(|i| file.block(i)) else { continue };
            if &b.code == b"GLOB" {
                global = block.typed_first::<dna::FileGlobal>();
            }
            if !b.is_id() {
                continue;
            }
            if let Some(g) = global.as_ref().filter(|g| g.curscene.0 == b.old) {
                let layer = IdReader::new(block).one::<dna::ViewLayer>(g.cur_view_layer);
                let path = layer.map(|l| format!("view_layers[\"{}\"].", rna::str_escape(&str_of(&l.name))));
                scene.active = Some((g.curscene, path.unwrap_or_default()));
            }
            let adt = AnimData::read(block);
            if adt.is_none() && b.code_str() != "OB" {
                continue;
            }
            let id = AnimatedId::new(&format!("{}{}", b.code_str(), block.id_name()));
            let mut adt = adt.unwrap_or_default();
            if is_before_slots(file) {
                adt.assign_legacy_slots(&mut scene.actions, &id);
            }
            scene.add(Ptr(b.old), id, adt);
        }
        Ok(scene)
    }

    /// Takes an ID in, when it is in the data.
    fn add(&mut self, at: Ptr, id: AnimatedId, adt: AnimData) {
        let rna = Rna::new(self.rna, &self.data);
        // An ID is found by its address from any block.
        let found = self.data.find(DataPtr { addr: at, block: 0 }, at).filter(|d| self.data.owner(*d) == Some(*d));
        let Some(ptr) = found.and_then(|d| rna.id_pointer_create(d).ok()) else { return };
        let (props, cache, patches) = Default::default();
        self.ids.insert(at, AnimatedIdData { id, adt, props, ptr, cache, patches, patched: 0 });
    }

    /// The address of an ID by its name with its type in front (`OBCube`).
    #[must_use]
    pub fn find(&self, name: &str) -> Option<Ptr> {
        self.ids.iter().find(|(_, i)| i.id.name == name).map(|(p, _)| *p)
    }

    /// An ID by its name with its type in front (`OBCube`).
    pub fn id_mut(&mut self, name: &str) -> Option<&mut AnimatedIdData> {
        self.ids.values_mut().find(|i| i.id.name == name)
    }

    /// An evaluated object by its name.
    #[must_use]
    pub fn object_named(&self, name: &str) -> Option<&EvalObject<'a>> {
        self.objects.map.values().find(|o| o.name == name)
    }

    /// An ID with its data and the Actions, all to be changed.
    pub fn id_parts(&mut self, at: Ptr) -> Option<IdParts<'_>> {
        let i = self.ids.get_mut(&at)?;
        Some(IdParts {
            data: RnaId { props: &mut i.props, rna: Rna::new_mut(self.rna, &mut self.data), ptr: i.ptr.clone() },
            adt: &mut i.adt,
            id: &mut i.id,
            actions: &mut self.actions,
        })
    }

    /// The value of a property of an ID now, all elements of an array.
    pub fn value(&mut self, at: Ptr, path: &str) -> Option<Vec<f32>> {
        let i = self.ids.get_mut(&at)?;
        let rna = Rna::new(self.rna, &self.data);
        let prop = i.props.bind(&rna, &i.ptr, path)?;
        let n = i.props.info(prop).array_length.max(1);
        Some((0..n).map(|k| i.props.value(&rna, prop, k)).collect())
    }

    /// The names of RNA's callbacks that paths in use need and that aren't ported yet.
    #[must_use]
    pub fn missing_callbacks(&self) -> Vec<String> {
        let mut names: Vec<String> = self.ids.values().flat_map(|i| i.props.missing.iter().cloned()).collect();
        names.sort();
        names.dedup();
        names
    }

    /// Evaluates all Actions and NLA tracks at a time. What objects, bones and constraints have of it
    /// is put there.
    pub fn evaluate_animation(&mut self, eval_time: f32) {
        for i in self.ids.values_mut() {
            let rna = Rna::new_mut(self.rna, &mut self.data);
            let mut data = RnaId { props: &mut i.props, rna, ptr: i.ptr.clone() };
            evaluate_animdata(&mut data, &i.adt, &self.actions, &mut i.cache, eval_time);
            i.find_patches(&self.places);
            for p in &i.patches {
                self.objects.take_over(&p.owner, &self.data, p.base, &p.bytes);
            }
        }
    }

    /// Evaluates everything at a time: the animation, then transforms, poses and drivers, each after
    /// what it depends on.
    pub fn evaluate(&mut self, eval_time: f32) {
        self.evaluate_animation(eval_time);
        let order = match self.order.take() {
            Some(order) => order,
            None => self.make_order(),
        };
        for op in &order {
            match *op {
                Op::Driver(id, i) => {
                    self.evaluate_driver(id, i, eval_time);
                }
                op => op.run(&mut self.objects, &self.actions),
            }
        }
        self.order = Some(order);
    }

    /// To be called when constraints, parents, bones or drivers are added or removed.
    pub fn relations_changed(&mut self) {
        self.order = None;
    }

    /// The order of evaluation, with all that drivers read and write looked up.
    fn make_order(&mut self) -> Vec<Op> {
        self.bind_drivers();
        let mut driven: Vec<(&str, Driven<'_>)> = self
            .ids
            .iter()
            .filter(|(_, i)| !i.adt.drivers.is_empty())
            .map(|(id, i)| {
                let owner = |path: &str| Some(self.places.of(i.props.place(i.props.find(path)?)?)?.0);
                let owners = i.adt.drivers.iter().map(|f| owner(&f.rna_path)).collect();
                (i.id.name.as_str(), Driven { id: *id, drivers: &i.adt.drivers, owners })
            })
            .collect();
        driven.sort_by(|a, b| a.0.cmp(b.0).then(a.1.id.0.cmp(&b.1.id.0)));
        let driven: Vec<Driven<'_>> = driven.into_iter().map(|(_, d)| d).collect();
        anim_graph::build(&self.objects, &driven)
    }

    /// Looks up what drivers set and what they read.
    fn bind_drivers(&mut self) {
        let mut paths: FxHashSet<(Ptr, String)> = FxHashSet::default();
        for (id, i) in &self.ids {
            for f in &i.adt.drivers {
                paths.insert((*id, f.rna_path.clone()));
                for v in f.driver.iter().flat_map(|d| &d.variables) {
                    for t in v.targets.iter().filter(|t| t.flag & DTAR_FLAG_STRUCT_REF == 0) {
                        if v.kind == DVAR_TYPE_CONTEXT_PROP {
                            paths.extend(self.context_path(t.context_property, &t.rna_path));
                        } else {
                            paths.insert((t.id, t.rna_path.clone()));
                        }
                    }
                }
            }
        }
        for (id, path) in paths {
            if !self.ids.contains_key(&id) {
                // One without any animation of its own.
                self.add(id, AnimatedId::new(""), AnimData::default());
            }
            let rna = Rna::new(self.rna, &self.data);
            if let Some(i) = self.ids.get_mut(&id) {
                i.props.bind(&rna, &i.ptr, &path);
            }
        }
    }

    /// The path of a property of the active scene or view layer, from the scene.
    fn context_path(&self, which: i32, path: &str) -> Option<(Ptr, String)> {
        let (scene, layer) = self.active.as_ref()?;
        match which {
            DTAR_CONTEXT_PROPERTY_ACTIVE_SCENE => Some((*scene, path.to_owned())),
            DTAR_CONTEXT_PROPERTY_ACTIVE_VIEW_LAYER if !layer.is_empty() => Some((*scene, format!("{layer}{path}"))),
            _ => None,
        }
    }

    /// One driver of an ID.
    fn evaluate_driver(&mut self, ptr: Ptr, index: usize, eval_time: f32) -> Option<()> {
        // The ID itself is read from while its driver is evaluated, and written after.
        let mut drivers = std::mem::take(&mut self.ids.get_mut(&ptr)?.adt.drivers);
        let mut results = Vec::new();
        if let (Some(i), Some(fcu)) = (self.ids.get(&ptr), drivers.get_mut(index..index + 1)) {
            let mut to = Results { props: &i.props, rna: Rna::new(self.rna, &self.data), values: &mut results };
            evaluate_drivers(&mut to, fcu, &DriverContext::new(eval_time, self));
        }
        let i = self.ids.get_mut(&ptr)?;
        i.adt.drivers = drivers;
        for (prop, index, value) in results {
            let rna = Rna::new_mut(self.rna, &mut self.data);
            RnaId { props: &mut i.props, rna, ptr: i.ptr.clone() }.write(prop, index, value);
            if let Some((owner, base, bytes)) = i.props.place(prop).and_then(|at| self.places.of(at)) {
                self.objects.take_over(&owner, &self.data, base, &bytes);
            }
        }
        Some(())
    }
}

impl AnimatedIdData {
    /// Finds who has copies of the properties that are new since the last time.
    fn find_patches(&mut self, places: &Places) {
        for k in self.patched..self.props.len() {
            let prop = PropId::try_from(k).ok().filter(|p| self.props.is_writable(*p));
            let found = prop.and_then(|p| self.props.place(p)).and_then(|at| places.of(at));
            if let Some((owner, base, bytes)) = found {
                let patch = Patch { owner, base, bytes };
                if !self.patches.contains(&patch) {
                    self.patches.push(patch);
                }
            }
        }
        self.patched = self.props.len();
    }
}

/// Where the results of an ID's drivers go before they are written.
struct Results<'r> {
    props: &'r RnaProps,
    rna: Rna<'r>,
    values: &'r mut Vec<(PropId, usize, f32)>,
}

impl AnimatedData for Results<'_> {
    fn resolve(&mut self, rna_path: &str) -> Option<PropId> {
        self.props.find(rna_path).filter(|p| self.props.is_writable(*p))
    }

    fn info(&self, prop: PropId) -> PropInfo {
        self.props.info(prop)
    }

    fn default_value(&self, prop: PropId, index: usize) -> f32 {
        self.props.default_value(prop, index)
    }

    fn read(&self, prop: PropId, index: usize) -> f32 {
        self.props.value(&self.rna, prop, index)
    }

    fn write(&mut self, prop: PropId, index: usize, value: f32) {
        self.values.push((prop, index, value));
    }
}

impl DriverSource for AnimScene<'_> {
    fn property(&self, id: Ptr, rna_path: &str) -> PropertyValue {
        let Some(i) = self.ids.get(&id) else { return PropertyValue::NotFound };
        let Some(prop) = i.props.find(rna_path) else { return PropertyValue::NotFound };
        let rna = Rna::new(self.rna, &self.data);
        match (i.props.info(prop).array_length, i.props.element(prop)) {
            (0, _) => PropertyValue::Value(i.props.value(&rna, prop, 0)),
            (n, Some(k)) if k < n => PropertyValue::Value(i.props.value(&rna, prop, k)),
            _ => PropertyValue::OutOfBounds,
        }
    }

    fn context_property(&self, which: i32, rna_path: &str) -> PropertyValue {
        self.context_path(which, rna_path).map_or(PropertyValue::NotFound, |(id, path)| self.property(id, &path))
    }

    fn object(&self, id: Ptr) -> Option<ObjectTransform> {
        let ob = self.objects.get(id)?;
        Some(ObjectTransform {
            world: ob.object_to_world,
            loc: ob.ob.loc,
            rot: ob.ob.rot,
            rotmode: i16::try_from(ob.ob.rotmode).unwrap_or(ROT_MODE_EUL),
            local: ob.ob.to_mat4(),
            local_with_constraints: world_to_local(&self.objects, ob, None),
        })
    }

    fn bone(&self, id: Ptr, name: &str) -> Option<BoneTransform> {
        let ob = self.objects.get(id)?;
        let (arm, pose) = ob.posed()?;
        let i = arm.find(name)?;
        let c = pose.at(i);
        Some(BoneTransform {
            pose_mat: c.pose_mat,
            pose_head: c.pose_head,
            loc: c.loc,
            eul: c.eul,
            rotmode: c.rotmode,
            local: c.to_mat4(arm.bone(i)),
            local_with_constraints: world_to_local(&self.objects, ob, Some(i)),
        })
    }
}
