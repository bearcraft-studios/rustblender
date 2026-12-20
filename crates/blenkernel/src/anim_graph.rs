// SPDX-FileCopyrightText: 2013 Blender Authors. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After source/blender/depsgraph/intern/builder/deg_builder_relations_rig.cc,
// deg_builder_relations.cc (`build_constraints`, `build_object_parent`, `build_driver_variables`)
// and deg_builder_pchanmap.cc (v5.3.1): what has to be evaluated before what, for transforms, poses
// and drivers.

//! The order objects, bones and drivers are evaluated in. **Until the dependency graph:** one list
//! for everything in a file, worked through on one thread, each time from the start.

use crate::action::Actions;
use crate::anim_enums::DTAR_FLAG_STRUCT_REF;
use crate::armature::Pose;
use crate::armature_update as update;
use crate::constraint::{Constraint, ConstraintData, ConstraintOb};
use crate::fcurve::FCurve;
use crate::object_eval::{EvalObject, EvalObjects};
use crate::rig_enums::*;
use crate::rig_place::Owner;
use dna::{Ptr, str_of};
use rustc_hash::{FxHashMap, FxHashSet};

/// One step of an evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Op {
    /// `TRANSFORM_LOCAL` and `TRANSFORM_PARENT`.
    Transform(Ptr),
    /// `TRANSFORM_CONSTRAINTS`.
    Constraints(Ptr),
    /// `TRANSFORM_FINAL`.
    Final(Ptr),
    /// The path of a curve, for its shape keys and after the drivers of its time.
    Path(Ptr),
    /// `POSE_INIT`.
    PoseInit(Ptr),
    /// `POSE_INIT_IK`.
    PoseInitIk(Ptr),
    /// `BONE_LOCAL`: the bone's own transform is known.
    BoneLocal(Ptr, usize),
    /// `BONE_POSE_PARENT`, `BONE_CONSTRAINTS` and `BONE_READY`.
    BoneReady(Ptr, usize),
    /// `POSE_IK_SOLVER`, by the root of the chains.
    Ik(Ptr, usize),
    /// `POSE_SPLINE_IK_SOLVER`.
    SplineIk(Ptr, usize),
    /// `BONE_DONE`.
    BoneDone(Ptr, usize),
    /// `BONE_SEGMENTS`.
    BoneSegments(Ptr, usize),
    /// `DRIVER`: one of the drivers of an ID.
    Driver(Ptr, usize),
}

/// The drivers of an ID.
pub(crate) struct Driven<'d> {
    pub id: Ptr,
    pub drivers: &'d [FCurve],
    /// Who has a copy of what each of them sets.
    pub owners: Vec<Option<Owner>>,
}

#[derive(Default)]
struct Builder {
    index: FxHashMap<Op, usize>,
    nodes: Vec<Op>,
    /// What each one waits for.
    waits: Vec<Vec<usize>>,
}

impl Builder {
    fn node(&mut self, op: Op) -> usize {
        if let Some(&i) = self.index.get(&op) {
            return i;
        }
        let i = self.nodes.len();
        self.nodes.push(op);
        self.waits.push(Vec::new());
        self.index.insert(op, i);
        i
    }

    /// `add_relation`.
    fn relate(&mut self, from: Op, to: Op) {
        let (from, to) = (self.node(from), self.node(to));
        if let Some(w) = self.waits.get_mut(to) {
            w.push(from);
        }
    }

    /// The steps, each after what it waits for. Where things wait for each other in a circle, one of
    /// them goes first.
    fn finish(self) -> Vec<Op> {
        let mut seen = vec![false; self.nodes.len()];
        let mut order = Vec::with_capacity(self.nodes.len());
        for start in 0..self.nodes.len() {
            if std::mem::replace(seen.get_mut(start).unwrap_or(&mut true), true) {
                continue;
            }
            // Each with the number of things it waits for that were looked at.
            let mut stack = vec![(start, 0)];
            while let Some((node, next)) = stack.pop() {
                match self.waits.get(node).and_then(|w| w.get(next)) {
                    Some(&w) => {
                        stack.push((node, next + 1));
                        if !std::mem::replace(seen.get_mut(w).unwrap_or(&mut true), true) {
                            stack.push((w, 0));
                        }
                    }
                    None => order.extend(self.nodes.get(node)),
                }
            }
        }
        order
    }
}

/// `RootPChanMap`: the roots of the chains that each bone is in.
#[derive(Default)]
struct RootMap(FxHashMap<usize, FxHashSet<usize>>);

impl RootMap {
    fn add(&mut self, bone: usize, root: usize) {
        self.0.entry(bone).or_default().insert(root);
    }

    fn has_common_root(&self, a: usize, b: usize) -> bool {
        match (self.0.get(&a), self.0.get(&b)) {
            (Some(a), Some(b)) => a.iter().any(|r| b.contains(r)),
            _ => false,
        }
    }
}

/// The bones of a chain, the tip first (`BKE_armature_ik_solver_find_root`,
/// `BKE_armature_splineik_solver_find_root`). A length of 0 goes up to the last parent.
fn chain_of(pose: &Pose, tip: usize, length: i16) -> Vec<usize> {
    let mut chain = Vec::new();
    let mut next = Some(tip);
    while let Some(i) = next {
        chain.push(i);
        if i16::try_from(chain.len()) == Ok(length) || chain.len() > 255 {
            break;
        }
        next = pose.at(i).parent;
    }
    chain
}

struct Scene<'s, 'a> {
    objects: &'s EvalObjects<'a>,
    b: Builder,
}

/// The order for the objects of a scene and the drivers of its IDs.
pub(crate) fn build(objects: &EvalObjects<'_>, driven: &[Driven<'_>]) -> Vec<Op> {
    let mut s = Scene { objects, b: Builder::default() };
    // By name, so that a file always gives the same order.
    let mut list: Vec<(&Ptr, &EvalObject<'_>)> = objects.map.iter().collect();
    list.sort_by(|a, b| a.1.name.cmp(&b.1.name).then(a.0.0.cmp(&b.0.0)));
    for (ptr, ob) in &list {
        s.object(**ptr, ob);
    }
    for (ptr, ob) in &list {
        s.rig(**ptr, ob);
    }
    for d in driven {
        for i in 0..d.drivers.len() {
            s.driver(d, i, driven);
        }
    }
    s.b.finish()
}

impl Scene<'_, '_> {
    /// `build_object` and `build_object_parent`.
    fn object(&mut self, ptr: Ptr, ob: &EvalObject<'_>) {
        self.b.relate(Op::Transform(ptr), Op::Constraints(ptr));
        self.b.relate(Op::Constraints(ptr), Op::Final(ptr));
        if let Some(parent) = self.objects.get(ob.parent) {
            self.b.relate(Op::Final(ob.parent), Op::Transform(ptr));
            if parent.curve.is_some() {
                self.b.relate(Op::Path(ob.parent), Op::Transform(ptr));
            }
            if ob.partype == PARBONE
                && let Some(i) = parent.posed().and_then(|(arm, _)| arm.find(&ob.parsubstr))
            {
                self.b.relate(Op::BoneDone(ob.parent, i), Op::Transform(ptr));
            }
        }
        self.constraints(ptr, None, &ob.constraints, Op::Constraints(ptr), &RootMap::default());
    }

    /// `build_constraints`.
    fn constraints(&mut self, ptr: Ptr, bone: Option<usize>, constraints: &[Constraint], to: Op, roots: &RootMap) {
        for con in constraints {
            // The targets of chains are for their solvers.
            if matches!(con.data, ConstraintData::Kinematic(_) | ConstraintData::SplineIk(_)) {
                continue;
            }
            for t in con.targets() {
                let Some(ob) = self.objects.get(t.tar) else { continue };
                if ob.curve.is_some() {
                    self.b.relate(Op::Path(t.tar), to);
                }
                let target_bone = ob.posed().and_then(|(arm, _)| Some((arm.find(&t.subtarget)?, arm)));
                let from = if let Some((i, arm)) = target_bone {
                    // `bone_target_opcode`.
                    let in_chain = t.tar == ptr && bone.is_some_and(|b| roots.has_common_root(b, i));
                    if con.target_uses_bbone(&t) && arm.bone(i).segments() > 1 {
                        Op::BoneSegments(t.tar, i)
                    } else if in_chain && !matches!(con.data, ConstraintData::Armature(_)) {
                        Op::BoneReady(t.tar, i)
                    } else {
                        Op::BoneDone(t.tar, i)
                    }
                } else if t.tar == ptr && bone.is_none() {
                    Op::Transform(t.tar)
                } else {
                    Op::Final(t.tar)
                };
                self.b.relate(from, to);
            }
        }
    }

    /// A target of a solver: its transform, and the bone when it is one. Returns a bone of the same
    /// armature.
    fn solver_target(&mut self, ptr: Ptr, tar: Ptr, subtarget: &str, solver: Op) -> Option<usize> {
        let ob = self.objects.get(tar)?;
        if tar != ptr {
            self.b.relate(Op::Final(tar), solver);
        }
        let i = ob.posed()?.0.find(subtarget)?;
        self.b.relate(Op::BoneDone(tar, i), solver);
        (tar == ptr).then_some(i)
    }

    /// The bones of a chain around its solver.
    fn chain(&mut self, ptr: Ptr, chain: Vec<usize>, root: usize, solver: Op, roots: &mut RootMap) {
        self.b.relate(Op::PoseInitIk(ptr), solver);
        for i in chain {
            roots.add(i, root);
            self.b.relate(Op::BoneReady(ptr, i), solver);
            self.b.relate(solver, Op::BoneDone(ptr, i));
        }
    }

    /// `build_rig`.
    fn rig(&mut self, ptr: Ptr, ob: &EvalObject<'_>) {
        let Some((arm, pose)) = ob.posed() else { return };
        self.b.relate(Op::Final(ptr), Op::PoseInit(ptr));
        self.b.relate(Op::PoseInit(ptr), Op::PoseInitIk(ptr));

        // The chains first (`build_ik_pose`, `build_splineik_pose`).
        let mut roots = RootMap::default();
        let mut solvers = Vec::new();
        for (tip, c) in pose.channels.iter().enumerate() {
            for con in &c.constraints {
                match &con.data {
                    ConstraintData::Kinematic(d) => {
                        let tip = if d.flag & CONSTRAINT_IK_TIP != 0 { Some(tip) } else { c.parent };
                        let Some(chain) = tip.map(|t| chain_of(pose, t, d.rootbone)) else { continue };
                        let Some(&root) = chain.last() else { continue };
                        let solver = Op::Ik(ptr, root);
                        solvers.push((solver, root));
                        // The target bone counts as a part of the chain.
                        if let Some(i) = self.solver_target(ptr, d.tar, &str_of(&d.subtarget), solver) {
                            roots.add(i, root);
                        }
                        self.solver_target(ptr, d.poletar, &str_of(&d.polesubtarget), solver);
                        self.chain(ptr, chain, root, solver, &mut roots);
                    }
                    ConstraintData::SplineIk(d) if d.dna.chainlen > 0 => {
                        let chain = chain_of(pose, tip, d.dna.chainlen);
                        let Some(&root) = chain.last() else { continue };
                        let solver = Op::SplineIk(ptr, root);
                        if self.objects.get(d.dna.tar).is_some() {
                            self.b.relate(Op::Final(d.dna.tar), solver);
                            self.b.relate(Op::Path(d.dna.tar), solver);
                        }
                        self.chain(ptr, chain, root, solver, &mut roots);
                    }
                    _ => {}
                }
            }
        }
        // `build_inter_ik_chains`: a chain on top of others waits for them.
        for (solver, root) in solvers {
            let mut deepest = None;
            let mut next = pose.at(root).parent;
            while let Some(p) = next.filter(|p| roots.has_common_root(root, *p)) {
                deepest = Some(p);
                next = pose.at(p).parent;
            }
            if let Some(p) = deepest {
                self.b.relate(Op::BoneDone(ptr, p), solver);
            }
        }
        for (i, (c, bone)) in pose.channels.iter().zip(&arm.bones).enumerate() {
            let ready = Op::BoneReady(ptr, i);
            self.b.relate(Op::PoseInit(ptr), Op::BoneLocal(ptr, i));
            self.b.relate(Op::BoneLocal(ptr, i), ready);
            // Which bones are in chains is known then.
            self.b.relate(Op::PoseInitIk(ptr), ready);
            if let Some(p) = c.parent {
                let in_chain = roots.has_common_root(i, p);
                self.b.relate(if in_chain { Op::BoneReady(ptr, p) } else { Op::BoneDone(ptr, p) }, ready);
            }
            self.constraints(ptr, Some(i), &c.constraints, ready, &roots);
            self.b.relate(ready, Op::BoneDone(ptr, i));
            if bone.segments() > 1 {
                let segments = Op::BoneSegments(ptr, i);
                self.b.relate(Op::BoneDone(ptr, i), segments);
                let (prev, next) = pose.bbone_handles(arm, i);
                if let Some(p) = prev {
                    let with_roll = bone.bbone_flag & BBONE_ADD_PARENT_END_ROLL != 0 && arm.bone(p).segments() > 1;
                    self.b.relate(if with_roll { Op::BoneSegments(ptr, p) } else { Op::BoneDone(ptr, p) }, segments);
                }
                if let Some(n) = next {
                    self.b.relate(Op::BoneDone(ptr, n), segments);
                }
            }
        }
    }

    /// `build_driver_data` and `build_driver_variables`.
    fn driver(&mut self, d: &Driven<'_>, i: usize, all: &[Driven<'_>]) {
        let driver = Op::Driver(d.id, i);
        self.b.node(driver);
        // What reads the property.
        let mut own_bone = None;
        match d.owners.get(i).copied().flatten() {
            Some(Owner::Object(p)) => self.b.relate(driver, Op::Transform(p)),
            Some(Owner::Bone(p, bone)) => {
                own_bone = Some(bone);
                self.b.relate(driver, Op::BoneLocal(p, bone));
            }
            Some(Owner::Constraint(at) | Owner::ConstraintData(at) | Owner::ConstraintTarget(at, _)) => {
                own_bone = at.bone;
                match at.bone {
                    Some(bone) => {
                        self.b.relate(driver, Op::BoneLocal(at.object, bone));
                        // Chains are set up by the influence of their constraints.
                        let pose = self.objects.get(at.object).and_then(|o| o.pose.as_ref());
                        let con = pose.and_then(|p| p.at(bone).constraints.get(at.index));
                        let is_chain = |c: &Constraint| {
                            matches!(c.data, ConstraintData::Kinematic(_) | ConstraintData::SplineIk(_))
                        };
                        if con.is_some_and(is_chain) {
                            self.b.relate(driver, Op::PoseInitIk(at.object));
                        }
                    }
                    None => self.b.relate(driver, Op::Constraints(at.object)),
                }
            }
            Some(Owner::Curve(id)) => {
                for (p, _) in self.objects.map.iter().filter(|(_, o)| o.data == id) {
                    self.b.relate(driver, Op::Path(*p));
                }
            }
            // Other shapes than those of paths are mixed after everything here.
            Some(Owner::Key(id) | Owner::KeyBlock(id, _)) => {
                let keyed = |o: &EvalObject<'_>| o.curve.as_ref().is_some_and(|c| c.key == id);
                for (p, _) in self.objects.map.iter().filter(|(_, o)| keyed(o)) {
                    self.b.relate(driver, Op::Path(*p));
                }
            }
            None => {}
        }
        let Some(fcu) = d.drivers.get(i) else { return };
        for t in fcu.driver.iter().flat_map(|d| &d.variables).flat_map(|v| &v.targets) {
            let ob = self.objects.get(t.id);
            if t.flag & DTAR_FLAG_STRUCT_REF != 0 {
                match ob.and_then(|o| o.posed()?.0.find(&t.pchan_name)) {
                    // A bone may read its own transform.
                    Some(b) if t.id == d.id && own_bone == Some(b) => {}
                    Some(b) => self.b.relate(Op::BoneDone(t.id, b), driver),
                    None if t.id != d.id && ob.is_some() => self.b.relate(Op::Final(t.id), driver),
                    None => {}
                }
                continue;
            }
            // Other drivers of the property that is read.
            for other in all.iter().filter(|o| o.id == t.id) {
                for (j, f) in other.drivers.iter().enumerate() {
                    if t.rna_path.starts_with(&f.rna_path) && (other.id, j) != (d.id, i) {
                        self.b.relate(Op::Driver(other.id, j), driver);
                    }
                }
            }
        }
    }
}

impl Op {
    /// Does one step; drivers are the caller's.
    pub(crate) fn run(self, objects: &mut EvalObjects<'_>, actions: &Actions) {
        match self {
            Op::Transform(p) => {
                // `BKE_object_eval_local_transform`, `BKE_object_eval_parent`.
                let Some(ob) = objects.get(p) else { return };
                let local = ob.ob.to_mat4();
                let world = match objects.get(ob.parent) {
                    Some(parent) => parent.parent_matrix(ob).mul(&ob.ob.parentinv).mul(&local),
                    None => local,
                };
                if let Some(ob) = objects.get_mut(p) {
                    ob.object_to_world = world;
                }
            }
            Op::Constraints(p) => {
                // `BKE_object_eval_constraints`.
                let Some(ob) = objects.get_mut(p).filter(|o| !o.constraints.is_empty()) else { return };
                let mut constraints = std::mem::take(&mut ob.constraints);
                let Some(ob) = objects.get(p) else { return };
                let mut cob = ConstraintOb::new(objects, actions, ob, None);
                cob.solve(&mut constraints);
                let solved = cob.finish();
                if let Some(ob) = objects.get_mut(p) {
                    ob.constraints = constraints;
                    ob.object_to_world = solved.matrix;
                    ob.constinv = solved.constinv;
                }
            }
            Op::Final(p) => {
                if let Some(ob) = objects.get_mut(p) {
                    ob.eval_transform_final();
                }
            }
            Op::PoseInit(p) => update::pose_eval_init(objects, p),
            Op::PoseInitIk(p) => update::pose_eval_init_ik(objects, p),
            Op::BoneReady(p, i) => update::pose_eval_bone(objects, actions, p, i),
            Op::Ik(p, i) => update::pose_iktree_evaluate(objects, actions, p, i),
            Op::SplineIk(p, i) => update::pose_splineik_evaluate(objects, actions, p, i),
            Op::BoneDone(p, i) => update::pose_bone_done(objects, p, i),
            Op::BoneSegments(p, i) => update::pose_eval_bbone_segments(objects, p, i),
            Op::Path(p) => objects.eval_path(p),
            Op::BoneLocal(..) | Op::Driver(..) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_come_after_what_they_wait_for() {
        let mut b = Builder::default();
        let op = |i: u64| Op::Final(Ptr(i));
        for (from, to) in [(3, 1), (2, 1), (4, 2), (3, 4), (5, 3)] {
            b.relate(op(from), op(to));
        }
        assert_eq!(b.finish(), [op(5), op(3), op(4), op(2), op(1)]);
        // A circle ends somewhere, and nothing is lost.
        let mut b = Builder::default();
        for (from, to) in [(1, 2), (2, 3), (3, 1)] {
            b.relate(op(from), op(to));
        }
        assert_eq!(b.finish().len(), 3);
    }
}
