// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/armature.cc (`BKE_armature_ik_solver_find_root`,
// `BKE_armature_splineik_solver_find_root`, `BKE_pchan_bbone_handles_get`) and
// source/blender/depsgraph/intern/builder/deg_builder_pchanmap.cc (v5.3.1).

//! The bones of a pose as the builders look at them: by number, with their parents and constraints.

use super::lookup::name;
use blenkernel::bmain::IdData;
use blenkernel::dna_enums::*;
use dna::{Object, Ptr, bConstraint, bKinematicConstraint, bPose, bPoseChannel, bSplineIKConstraint};
use rustc_hash::{FxHashMap, FxHashSet};

/// The bones of an object's pose.
pub(super) struct Pose<'d> {
    pub pose: &'d bPose,
    pub channels: Vec<Channel<'d>>,
    by_name: FxHashMap<String, usize>,
}

/// A bone of a pose.
pub(super) struct Channel<'d> {
    pub name: String,
    pub pchan: &'d bPoseChannel,
    pub parent: Option<usize>,
    pub constraints: Vec<&'d bConstraint>,
}

impl<'d> Pose<'d> {
    pub(super) fn read(data: &'d IdData, ob: &Object) -> Option<Pose<'d>> {
        let pose = data.one::<bPose>(ob.pose)?;
        let list: Vec<(Ptr, &bPoseChannel)> = data.list(pose.chanbase).collect();
        let at: FxHashMap<Ptr, usize> = list.iter().enumerate().map(|(i, (p, _))| (*p, i)).collect();
        let channels: Vec<Channel<'d>> = list
            .iter()
            .map(|(_, pchan)| Channel {
                name: name(&pchan.name),
                pchan,
                parent: at.get(&pchan.parent).copied(),
                constraints: data.list::<bConstraint>(pchan.constraints).map(|(_, c)| c).collect(),
            })
            .collect();
        let mut by_name = FxHashMap::default();
        for (i, c) in channels.iter().enumerate() {
            by_name.entry(c.name.clone()).or_insert(i);
        }
        Some(Pose { pose, channels, by_name })
    }

    /// `BKE_pose_channel_find_name`.
    pub(super) fn find(&self, name: &str) -> Option<usize> {
        self.by_name.get(name).copied()
    }

    pub(super) fn name(&self, i: usize) -> &str {
        self.channels.get(i).map_or("", |c| &c.name)
    }

    fn parent(&self, i: usize) -> Option<usize> {
        self.channels.get(i)?.parent
    }

    /// `BKE_armature_ik_solver_find_root`: the first bone of the chain that a constraint moves.
    pub(super) fn ik_root(&self, tip: usize, con: &bKinematicConstraint) -> Option<usize> {
        let mut root = if i32::from(con.flag) & CONSTRAINT_IK_TIP != 0 { tip } else { self.parent(tip)? };
        let mut segcount = 0;
        loop {
            segcount += 1;
            if segcount == i32::from(con.rootbone) || segcount as usize > self.channels.len() {
                return Some(root);
            }
            match self.parent(root) {
                Some(parent) => root = parent,
                None => return Some(root),
            }
        }
    }

    /// `BKE_armature_splineik_solver_find_root`.
    pub(super) fn spline_ik_root(&self, tip: usize, con: &bSplineIKConstraint) -> usize {
        let mut root = tip;
        let mut segcount = 0;
        loop {
            segcount += 1;
            if segcount == i32::from(con.chainlen) || segcount as usize > self.channels.len() {
                return root;
            }
            match self.parent(root) {
                Some(parent) => root = parent,
                None => return root,
            }
        }
    }

    /// `BKE_pchan_bbone_handles_get`: the bones that bend the ends of a bendy bone.
    pub(super) fn bbone_handles(
        &self,
        data: &IdData,
        i: usize,
        bone: &dna::Bone,
        is_connected: impl Fn(usize) -> bool,
    ) -> (Option<usize>, Option<usize>) {
        /// `BBONE_HANDLE_AUTO`.
        const BBONE_HANDLE_AUTO: i8 = 0;
        let at = |p: Ptr| {
            let pchan = data.one::<bPoseChannel>(p)?;
            self.find(&name(&pchan.name))
        };
        let Some(channel) = self.channels.get(i) else { return (None, None) };
        let prev = if bone.bbone_prev_type == BBONE_HANDLE_AUTO {
            // Use connected parent.
            channel.parent.filter(|_| is_connected(i))
        } else {
            at(channel.pchan.bbone_prev)
        };
        let next = if bone.bbone_next_type == BBONE_HANDLE_AUTO {
            // Use connected child.
            at(channel.pchan.child)
        } else {
            at(channel.pchan.bbone_next)
        };
        (prev, next)
    }
}

/// `RootPChanMap`: for each bone, the first bones of the chains it is in, of any solver.
#[derive(Default)]
pub(super) struct RootMap(FxHashMap<String, FxHashSet<String>>);

impl RootMap {
    /// `add_bone`.
    pub(super) fn add(&mut self, bone: &str, root: &str) {
        self.0.entry(bone.to_owned()).or_default().insert(root.to_owned());
    }

    /// `has_common_root`.
    pub(super) fn has_common_root(&self, bone: &str, other: &str) -> bool {
        match (self.0.get(bone), self.0.get(other)) {
            (Some(a), Some(b)) => a.iter().any(|root| b.contains(root)),
            _ => false,
        }
    }
}
