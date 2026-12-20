// SPDX-FileCopyrightText: 2009 Blender Authors, Joshua Leung. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After `BKE_animsys_eval_animdata`, `BKE_animsys_eval_driver` and `animsys_write_orig_anim_rna` of
// source/blender/blenkernel/intern/anim_sys.cc (v5.3.1).

//! Animation and drivers on evaluated IDs, by `blenkernel`'s animation system.
//!
//! What is parsed from an ID's `AnimData` stays with its evaluated copy until that is made again, as the
//! original's copy of it does.

use crate::anim_props::{DnaProp, PropTable, describe_found, find_animated, read_by_rna};
use crate::builder::rna::context_pointer;
use crate::builder::rna_paths::{pointer_rna, rna_id_pointer};
use crate::depsgraph::{Depsgraph, EvalId};
use crate::parts::{Animation, EvalContext, RnaPointer};
use crate::rig::rig_object;
use crate::rna_data::MainData;
use blenkernel::action::{Action, Actions};
use blenkernel::anim_data::AnimData;
use blenkernel::anim_enums::*;
use blenkernel::anim_sys::{AnimCache, evaluate_animdata, resolve_path, write_to_prop};
use blenkernel::bmain::{IdData, IdRef, Main, Place};
use blenkernel::constraint::world_to_local;
use blenkernel::fcurve::calculate_fcurve;
use blenkernel::fcurve_driver::{BoneTransform, DriverContext, DriverSource, ObjectTransform, PropertyValue};
use blenkernel::id_read::IdReader;
use blenkernel::object_eval::EvalObjects;
use blenkernel::object_update::object_to_mat4;
use blenlib::Float4x4;
use dna::{Object, Ptr};
use makesrna::blender_rna;
use rna::{PropRef, Rna};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

/// The animation of an evaluated ID.
struct AnimState {
    adt: AnimData,
    cache: AnimCache,
    props: PropTable,
    drivers: Arc<Vec<DriverState>>,
}

/// The answer of [`Depsgraph::animatable`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Animatable {
    /// The path leads to a property that animation may set (it is `PROP_ANIMATABLE`).
    pub is_found: bool,
    /// Callbacks of RNA that finding it and setting it need and that aren't ported. While there are some,
    /// animation can't set it.
    pub missing: BTreeSet<String>,
}

/// The animation data of an ID in the program's data (`BKE_animdata_from_id`), without its drivers' places.
#[must_use]
pub fn read_animdata(data: &IdData) -> Option<AnimData> {
    // The first member after the ID.
    let at = data.bytes_at(data.addr)?.get(size_of::<dna::ID>()..)?.get(..8)?;
    AnimData::read_dna(&IdReader::of(data), Ptr(bytemuck::pod_read_unaligned(at)))
}

/// The Actions of a Main as the graph parses them.
#[must_use]
pub fn read_actions(main: &Main) -> Actions {
    let mut actions = Actions::default();
    for id in main.ids(*b"AC") {
        let Some(i) = main.id(*id) else { continue };
        let Some(act) = i.data.own::<dna::bAction>() else { continue };
        actions.0.insert(i.data.addr, Action::read_dna(&IdReader::of(&i.data), act, i.data.addr, i.name.clone()));
    }
    actions
}

impl Depsgraph {
    /// The evaluated value of a property by its path from an ID, a number for each element.
    #[must_use]
    pub fn value(&self, id: IdRef, path: &str) -> Option<Vec<f32>> {
        let data = self.evaluated(id)?.data.clone();
        let p = find_animated(&data, path, &mut BTreeSet::new())?;
        (0..p.info.array_length.max(1)).map(|i| p.read(&data, i)).collect()
    }

    /// What animation may do with the property a path from an evaluated ID leads to
    /// (`BKE_animsys_rna_path_resolve`); `None` when the ID isn't in the graph.
    #[must_use]
    pub fn animatable(&self, id: IdRef, path: &str) -> Option<Animatable> {
        let data = self.evaluated(id)?.data.clone();
        let mut missing = BTreeSet::new();
        let prop = find_animated(&data, path, &mut missing);
        let is_found = prop.is_some();
        missing.extend(prop.into_iter().flat_map(|p| p.missing));
        Some(Animatable { is_found, missing })
    }

    /// Callbacks of RNA that animation in this graph needs and that aren't ported yet.
    #[must_use]
    pub fn missing_callbacks(&self) -> BTreeSet<String> {
        let nodes = (0..self.id_nodes.len()).filter_map(|n| self.eval(u32::try_from(n).ok()?));
        nodes
            .filter_map(|e| Some(e.anim.as_ref()?.downcast_ref::<AnimState>()?.props.missing.clone()))
            .flatten()
            .collect()
    }
}

/// A driver, and whether it can't be evaluated until it is changed (`DRIVER_FLAG_INVALID`).
struct DriverState {
    /// The address of its `ChannelDriver`.
    at: Ptr,
    fcurve: blenkernel::fcurve::FCurve,
    is_invalid: AtomicBool,
    targets: Mutex<Targets>,
}

/// The properties a driver reads, as long as the graph isn't built again.
#[derive(Default)]
struct Targets {
    build: u64,
    found: Vec<Target>,
}

struct Target {
    /// The ID the path starts from.
    from: Ptr,
    path: String,
    id: IdRef,
    prop: DnaProp,
    index: Option<usize>,
}

impl AnimState {
    fn read(data: &IdData) -> Option<AnimState> {
        let mut adt = read_animdata(data)?;
        let at = Ptr(bytemuck::pod_read_unaligned(data.bytes_at(data.addr)?.get(size_of::<dna::ID>()..)?.get(..8)?));
        let places = data.list::<dna::FCurve>(data.one::<dna::AnimData>(at)?.drivers).map(|(_, f)| f.driver);
        let drivers = std::mem::take(&mut adt.drivers)
            .into_iter()
            .zip(places)
            .map(|(fcurve, at)| DriverState {
                at,
                fcurve,
                is_invalid: AtomicBool::new(false),
                targets: Mutex::default(),
            })
            .collect();
        Some(AnimState { adt, cache: AnimCache::new(), props: PropTable::default(), drivers: Arc::new(drivers) })
    }
}

/// The Actions of a Main as they were parsed, with the data they were parsed from.
#[derive(Default)]
struct Parsed {
    actions: Arc<Actions>,
    from: Vec<(IdRef, IdData)>,
    /// The evaluation they were checked in.
    checked: u64,
}

/// `BKE_animsys_*` over the DNA of evaluated IDs.
#[derive(Default)]
pub struct DnaAnimation {
    parsed: Mutex<Parsed>,
}

impl DnaAnimation {
    /// The Actions as they are now.
    pub(crate) fn actions(&self, cx: &EvalContext<'_>) -> Arc<Actions> {
        let mut p = self.parsed.lock().unwrap_or_else(PoisonError::into_inner);
        if p.checked != cx.graph.update_count {
            p.checked = cx.graph.update_count;
            let ids = cx.main.ids(*b"AC");
            let is_same = p.from.len() == ids.len()
                && p.from
                    .iter()
                    .zip(ids)
                    .all(|((old, data), id)| old == id && cx.main.id(*id).is_some_and(|i| i.data.is_shared_with(data)));
            if !is_same {
                p.from = ids.iter().filter_map(|id| Some((*id, cx.main.id(*id)?.data.clone()))).collect();
                p.actions = Arc::new(read_actions(cx.main));
            }
        }
        Arc::clone(&p.actions)
    }
}

/// The parsed animation of an evaluated ID, made when it isn't there.
fn state_of(e: &mut EvalId) -> Option<&mut AnimState> {
    if !e.anim.as_ref().is_some_and(|a| a.is::<AnimState>()) {
        e.anim = Some(Box::new(AnimState::read(&e.data)?));
    }
    e.anim.as_mut()?.downcast_mut::<AnimState>()
}

impl Animation for DnaAnimation {
    fn eval_animdata(&self, cx: &EvalContext<'_>, id_node: u32) {
        let actions = self.actions(cx);
        let Some(mut e) = cx.graph.eval_mut(id_node) else { return };
        // Out of the ID while that is written to.
        if state_of(&mut e).is_none() {
            return;
        }
        let Some(mut boxed) = e.anim.take() else { return };
        if let Some(AnimState { adt, cache, props, .. }) = boxed.downcast_mut::<AnimState>() {
            evaluate_animdata(&mut props.on(&mut e.data), adt, &actions, cache, cx.graph.ctime);
        }
        e.anim = Some(boxed);
    }

    /// One driver (`animsys_calculate_driver`).
    fn eval_driver(&self, cx: &EvalContext<'_>, id_node: u32, driver: u32) {
        let drivers = {
            let Some(mut e) = cx.graph.eval_mut(id_node) else { return };
            let Some(state) = state_of(&mut e) else { return };
            Arc::clone(&state.drivers)
        };
        let Some(d) = drivers.get(driver as usize) else { return };
        let off = d.fcurve.flag & (FCURVE_MUTED | FCURVE_DISABLED) != 0
            || d.fcurve.driver.as_ref().is_none_or(|d| d.flag & DRIVER_FLAG_INVALID != 0);
        if off || d.is_invalid.load(Ordering::Relaxed) {
            return;
        }
        // What it reads can be in this ID too, so that isn't locked yet.
        let source = GraphSource { cx, targets: &d.targets };
        let context = DriverContext::new(cx.graph.ctime, &source);
        let value = calculate_fcurve(&d.fcurve, &context);
        let mut done = false;
        if let Some(mut e) = cx.graph.eval_mut(id_node)
            && let Some(mut boxed) = e.anim.take()
        {
            if let Some(state) = boxed.downcast_mut::<AnimState>() {
                let mut data = state.props.on(&mut e.data);
                if let Some((prop, index)) = resolve_path(&mut data, &d.fcurve.rna_path, d.fcurve.array_index) {
                    write_to_prop(&mut data, prop, index, value);
                    done = true;
                }
            }
            e.anim = Some(boxed);
        }
        if !done || context.failed.get() {
            d.is_invalid.store(true, Ordering::Relaxed);
        }
    }

    fn write_back(&self, eval: &EvalId, main: &mut Main, id: IdRef) {
        let Some(state) = eval.anim.as_ref().and_then(|a| a.downcast_ref::<AnimState>()) else { return };
        let changed = main.id(id).map_or(Vec::new(), |i| state.props.changes(&eval.data, &i.data));
        // Drivers that can't work aren't tried again until somebody changes them.
        let invalid: Vec<(Place, i32)> = state
            .drivers
            .iter()
            .filter(|d| d.is_invalid.load(Ordering::Relaxed))
            .map(|d| {
                let flag = d.fcurve.driver.as_ref().map_or(0, |d| d.flag) | DRIVER_FLAG_INVALID;
                (Place::new(d.at, std::mem::offset_of!(dna::ChannelDriver, flag)), flag)
            })
            .collect();
        if changed.is_empty() && invalid.is_empty() {
            return;
        }
        main.edit_values(id, |data| {
            changed.iter().for_each(|(prop, index, value)| prop.write(data, *index, *value));
            for (place, flag) in &invalid {
                data.write(*place, flag);
            }
        });
    }
}

/// What drivers read: evaluated IDs.
struct GraphSource<'s> {
    cx: &'s EvalContext<'s>,
    targets: &'s Mutex<Targets>,
}

/// A number of a property, where an array needs the index that the path has to have.
fn element(length: usize, index: Option<usize>, read: impl Fn(usize) -> Option<f32>) -> PropertyValue {
    let at = match (length, index) {
        (0, _) => 0,
        (n, Some(i)) if i < n => i,
        _ => return PropertyValue::OutOfBounds,
    };
    read(at).map_or(PropertyValue::NotFound, PropertyValue::Value)
}

impl GraphSource<'_> {
    fn eval(&self, id: Ptr) -> Option<(IdRef, IdData, Float4x4)> {
        let id = self.cx.main.find(id)?;
        match self.cx.graph.evaluated(id) {
            Some(e) => Some((id, e.data.clone(), e.object.object_to_world)),
            None => Some((id, self.cx.main.id(id)?.data.clone(), Float4x4::IDENTITY)),
        }
    }

    /// `driver_get_variable_property`: the value at the end of a path from an ID.
    /// `start` is asked for when the property wasn't found before.
    fn value(&self, from: Ptr, path: &str, start: impl FnOnce() -> Option<RnaPointer>) -> PropertyValue {
        let graph = self.cx.graph;
        let mut targets = self.targets.lock().unwrap_or_else(PoisonError::into_inner);
        if targets.build != graph.build_count {
            *targets = Targets { build: graph.build_count, found: Vec::new() };
        }
        if let Some(t) = targets.found.iter().find(|t| t.from == from && t.path == path)
            && let Some(e) = graph.evaluated(t.id)
        {
            let value = element(t.prop.info.array_length, t.index, |i| t.prop.read(&e.data, i));
            // Gone when the data was made again.
            if value != PropertyValue::NotFound {
                return value;
            }
        }
        targets.found.retain(|t| t.from != from || t.path != path);
        let data = MainData::new(self.cx.main, Some(graph));
        let rna = Rna::new(blender_rna(), &data);
        let start = start().and_then(|start| pointer_rna(&rna, &data, self.cx.main, &start));
        let found = start.and_then(|start| {
            let found = rna.path_resolve_property(&start, path);
            found.map_err(|e| log::debug!("the path {path} of a driver: {e}")).ok()?
        });
        let Some(found) = found else { return PropertyValue::NotFound };
        // What objects only have while the program runs.
        if let Some(PropRef::Rna(prop)) = found.prop
            && rna.brna.prop(prop).identifier == "matrix_world"
            && let Some((id, _)) = found.ptr.owner_id.and_then(|o| data.place(o))
            && let Some(e) = graph.evaluated(id)
        {
            let world = e.object.object_to_world.0;
            return element(16, found.index, |i| world.as_flattened().get(i).copied());
        }
        let Some(target) = describe_found(&rna, &data, &found) else {
            // Strings and pointers count as 0.
            return PropertyValue::Value(0.0);
        };
        let length = target.prop.info.array_length;
        if !target.prop.is_direct() {
            let Some(PropRef::Rna(prop)) = found.prop else { return PropertyValue::NotFound };
            let read = |i| read_by_rna(&rna, &found.ptr, prop, &target.prop.info, i);
            return element(length, target.index, read);
        }
        let Some(of) = data.id_data(target.id) else { return PropertyValue::NotFound };
        let value = element(length, target.index, |i| target.prop.read(of, i));
        let (id, prop, index) = (target.id, target.prop, target.index);
        targets.found.push(Target { from, path: path.to_owned(), id, prop, index });
        value
    }
}

impl DriverSource for GraphSource<'_> {
    fn property(&self, id: Ptr, rna_path: &str) -> PropertyValue {
        let main = self.cx.main;
        self.value(id, rna_path, || rna_id_pointer(main, main.find(id)?))
    }

    fn context_property(&self, which: i32, rna_path: &str) -> PropertyValue {
        let (main, graph) = (self.cx.main, self.cx.graph);
        let Some(start) = context_pointer(main, graph, which) else { return PropertyValue::NotFound };
        self.value(start.data, rna_path, || Some(start))
    }

    fn object(&self, id: Ptr) -> Option<ObjectTransform> {
        let (_, data, world) = self.eval(id)?;
        let ob = data.own::<Object>()?;
        let local = object_to_mat4(ob);
        // `BKE_constraint_mat_convertspace` from world to local space: without the parent's, else without
        // its own rotation.
        let space = match self.eval(ob.parent) {
            Some((_, _, parent)) => parent.mul(&Float4x4(ob.parentinv)),
            None => local.normalized_axes().with_location([0.0; 3]),
        };
        Some(ObjectTransform {
            world,
            loc: ob.loc,
            rot: ob.rot,
            rotmode: ob.rotmode,
            local,
            local_with_constraints: space.inverted_safe().mul(&world),
        })
    }

    fn bone(&self, id: Ptr, name: &str) -> Option<BoneTransform> {
        let shared = rig_object(self.cx, self.cx.main.find(id)?, false)?;
        let (arm, pose) = shared.posed()?;
        let i = arm.find(name)?;
        let c = pose.at(i);
        Some(BoneTransform {
            pose_mat: c.pose_mat,
            pose_head: c.pose_head,
            loc: c.loc,
            eul: c.eul,
            rotmode: c.rotmode,
            local: c.to_mat4(arm.bone(i)),
            local_with_constraints: world_to_local(&EvalObjects::default(), &shared, Some(i)),
        })
    }
}
