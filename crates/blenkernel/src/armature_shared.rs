// SPDX-FileCopyrightText: 2015 Blender Authors. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After source/blender/blenkernel/intern/armature_update.cc (v5.3.1): the steps of a pose as
// operations of the dependency graph.

//! A pose that many threads evaluate at once, a bone or a chain each.
//!
//! The original writes into the channels of one pose, and its graph sees to it that nobody reads a bone
//! before it is done. Here every bone has a cell that is written once ([`SharedPose::publish`]) and read
//! without a lock. A step works on a [`Pose`] of its own ([`SharedPose::view`]), which has copies of just
//! the channels it changes and finds the others in the cells.

use crate::armature::{Armature, Pose, PoseChannel};
use crate::armature_update::{pose_bone_finish, pose_clear, pose_init_ik};
use crate::bmain::IdData;
use crate::constraint::{Constraint, ConstraintData, constraints_read};
use crate::id_read::IdReader;
use crate::rig_enums::*;
use dna::{Ptr, str_of};
use std::sync::{Arc, OnceLock};

/// What a bone is after the steps that worked on it, the last one at the end: most have one, bendy bones
/// and those in several chains more.
#[derive(Default)]
struct Cell {
    channel: OnceLock<PoseChannel>,
    next: OnceLock<Box<Cell>>,
}

/// The pose of an object in one evaluation.
pub struct SharedPose {
    pub armature: Arc<Armature>,
    /// The pose before the first bone: links, names and constraints.
    base: Arc<Pose>,
    /// The same with the chains, when it has any. Bones don't wait for it, only the chains do.
    chains: OnceLock<Pose>,
    places: Arc<Places>,
    cells: Vec<Cell>,
}

/// Where the channels are in the object's data.
struct Places {
    /// The address of each bone's channel.
    channels: Vec<Ptr>,
    /// The bone of each channel, in the order of `bPose.chanbase`.
    bones: Vec<usize>,
}

impl SharedPose {
    /// `BKE_pose_eval_init` for an object with its evaluated data.
    /// `kind` gives the type of an object (`ObjectType`). `last` is the pose of the evaluation before,
    /// when neither the object nor the armature were copied again since: what can't have changed is taken
    /// from there.
    #[must_use]
    pub fn new(
        data: &IdData,
        armature: &Arc<Armature>,
        kind: impl Fn(Ptr) -> Option<i16>,
        last: Option<&SharedPose>,
    ) -> Option<SharedPose> {
        let with = |base: Arc<Pose>, places: Arc<Places>| {
            let cells = armature.bones.iter().map(|_| Cell::default()).collect();
            Some(SharedPose { armature: Arc::clone(armature), base, chains: OnceLock::new(), places, cells })
        };
        if let Some(last) = last {
            return with(Arc::clone(&last.base), Arc::clone(&last.places));
        }
        let r = IdReader::of(data);
        let dna = data.one::<dna::bPose>(data.own::<dna::Object>()?.pose)?;
        let mut base = Pose::read(&r, dna, armature);
        base.update_constraint_flags(armature, |p| kind(p) == Some(OB_ARMATURE));
        pose_clear(&mut base, armature);
        let mut places = Places { channels: vec![Ptr::NULL; armature.bones.len()], bones: Vec::new() };
        for (at, c) in data.list::<dna::bPoseChannel>(dna.chanbase) {
            let bone = armature.find(&str_of(&c.name)).unwrap_or(usize::MAX);
            places.bones.push(bone);
            if let Some(to) = places.channels.get_mut(bone) {
                *to = at;
            }
        }
        with(Arc::new(base), Arc::new(places))
    }

    /// `BKE_pose_eval_init_ik`: finds the chains.
    pub fn init_chains(&self, data: &IdData, kind: impl Fn(Ptr) -> Option<i16>) {
        let makes_chains = |c: &PoseChannel| c.constflag & (PCHAN_HAS_IK | PCHAN_HAS_SPLINEIK) != 0;
        if !self.base.channels.iter().any(makes_chains) {
            return;
        }
        let mut pose = Pose::clone(&self.base);
        // Which constraints have an influence can be animated or driven.
        for i in (0..self.base.channels.len()).filter(|i| makes_chains(self.base.at(*i))) {
            self.refresh(&mut pose, data, i);
        }
        pose_init_ik(&mut pose, &self.armature, kind);
        // The graph comes here once in an evaluation.
        let _ = self.chains.set(pose);
    }

    /// A channel as it is before anything works on it.
    fn before(&self, i: usize) -> &PoseChannel {
        self.chains.get().unwrap_or(&self.base).at(i)
    }

    /// The bone of a channel by its number in `bPose.chanbase`.
    #[must_use]
    pub fn bone_of(&self, channel: u32) -> Option<usize> {
        self.places.bones.get(channel as usize).copied().filter(|b| *b < self.cells.len())
    }

    /// The channel of a bone as it is now.
    #[must_use]
    pub fn at(&self, i: usize) -> &PoseChannel {
        let Some(mut cell) = self.cells.get(i) else { return self.before(i) };
        let mut channel = cell.channel.get();
        while let Some(next) = cell.next.get()
            && let Some(c) = next.channel.get()
        {
            cell = next;
            channel = Some(c);
        }
        channel.unwrap_or_else(|| self.before(i))
    }

    /// Whether a chain starts at the bone: the step of that evaluates it.
    #[must_use]
    pub fn is_chain_root(&self, i: usize) -> bool {
        self.before(i).flag & (POSE_IKTREE | POSE_IKSPLINE) != 0
    }

    /// Whether the bone has constraints: they have a step of their own.
    #[must_use]
    pub fn has_constraints(&self, i: usize) -> bool {
        !self.base.at(i).constraints.is_empty()
    }

    #[must_use]
    pub fn is_at_rest(&self) -> bool {
        self.armature.flag & ARM_RESTPOS != 0
    }

    /// A pose to work on: it reads from this one and keeps its changes until they are published.
    #[must_use]
    pub fn view(self: &Arc<Self>) -> Pose {
        Pose::of_shared(self, &self.base)
    }

    /// A view for one bone, with its numbers as animation and drivers left them.
    #[must_use]
    pub fn view_of_bone(self: &Arc<Self>, data: &IdData, i: usize) -> Pose {
        let mut pose = self.view();
        self.refresh(&mut pose, data, i);
        pose
    }

    /// A view for the chains with their root at a bone.
    #[must_use]
    pub fn view_of_chains(self: &Arc<Self>, data: &IdData, root: usize) -> Pose {
        let mut pose = self.view();
        if let Some(chains) = self.chains.get() {
            pose.take_chains(chains, root);
        }
        for i in pose.chain_channels(root) {
            self.refresh(&mut pose, data, i);
        }
        pose
    }

    /// Reads the numbers and constraints of a bone as they are in the data now.
    fn refresh(&self, pose: &mut Pose, data: &IdData, i: usize) {
        let at = self.places.channels.get(i).copied().unwrap_or(Ptr::NULL);
        let Some(fresh) = data.one::<dna::bPoseChannel>(at) else { return };
        let c = pose.at_mut(i);
        c.take_dna(fresh);
        if !c.constraints.is_empty() {
            c.constraints = constraints_read(&IdReader::of(data), fresh.constraints);
            for (new, old) in c.constraints.iter_mut().zip(&self.before(i).constraints) {
                keep_initialized(new, old);
            }
        }
    }

    /// `BKE_pose_bone_done` for the bones that a step has worked on, and their place for the others.
    pub fn publish(&self, pose: Pose) {
        for (i, mut c) in pose.into_changed() {
            pose_bone_finish(&self.armature, i, &mut c);
            let Some(mut cell) = self.cells.get(i) else { continue };
            while let Err(back) = cell.channel.set(c) {
                c = back;
                cell = cell.next.get_or_init(Box::default);
            }
        }
    }

    /// The constraints of a bone as they were at the start: enough to know their targets.
    #[must_use]
    pub fn constraints(&self, i: usize) -> &[Constraint] {
        &self.base.at(i).constraints
    }

    /// The bones whose constraints the chains of a root look at.
    #[must_use]
    pub fn chain_channels(&self, root: usize) -> Vec<usize> {
        self.chains.get().map_or_else(Vec::new, |c| c.chain_channels(root))
    }
}

/// What the start of the evaluation found out about a constraint.
fn keep_initialized(new: &mut Constraint, old: &Constraint) {
    match (&mut new.data, &old.data) {
        (ConstraintData::Kinematic(new), ConstraintData::Kinematic(old)) => new.rootbone = old.rootbone,
        (ConstraintData::SplineIk(new), ConstraintData::SplineIk(old)) => {
            new.points.clone_from(&old.points);
            new.dna.flag |= old.dna.flag & CONSTRAINT_SPLINEIK_BOUND;
        }
        _ => {}
    }
}
