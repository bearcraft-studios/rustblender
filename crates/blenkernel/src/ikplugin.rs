// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/ikplugin/intern/iksolver_plugin.cc (v5.3.1). It is in this crate since
// poses and inverse kinematics call each other.

//! Inverse kinematics of poses: which chains the IK constraints of a pose make, and the standard
//! solver run on them. **Seam:** the iTaSC solver; poses set to it are evaluated without IK.

use crate::action::Actions;
use crate::armature::{Armature, Pose, inverted};
use crate::armature_update::where_is_bone;
use crate::constraint::{Constraint, ConstraintData, ConstraintOb};
use crate::object_eval::EvalObjects;
use crate::rig_enums::*;
use blenlib::math_rotation::{interp_qt, mat3_to_quat, mat4_to_quat, quat_to_mat3};
use blenlib::math_vector::{len_v3, mul_v3_fl, normalize_v3_length, sub_v3};
use blenlib::{Float3, Float3x3, Float4x4};
use dna::Ptr;
use iksolver::{Axis, STRETCH_STIFF_MAX, STRETCH_STIFF_MIN, SegmentId, Solver};

/// `PoseTarget`: an IK constraint, by its channel and place there, and the end of its chain.
#[derive(Clone, Debug)]
pub(crate) struct PoseTarget {
    con: (usize, usize),
    tip: usize,
}

/// `PoseTree`: channels that are solved together, parents first.
#[derive(Clone, Debug)]
pub(crate) struct PoseTree {
    channels: Vec<usize>,
    /// The place of each one's parent in the list.
    parents: Vec<Option<usize>>,
    targets: Vec<PoseTarget>,
    iterations: i16,
    stretch: bool,
}

impl PoseTree {
    /// The channels it changes, and those with its constraints.
    pub(crate) fn bones(&self) -> impl Iterator<Item = usize> {
        self.channels.iter().copied().chain(self.targets.iter().map(|t| t.con.0))
    }
}

/// `find_ik_constraints`: those that would do something, whatever their influence is.
fn find_ik_constraints(constraints: &[Constraint], is_armature: impl Fn(Ptr) -> bool) -> Vec<usize> {
    let used = |con: &Constraint| match &con.data {
        ConstraintData::Kinematic(d) => {
            d.flag & CONSTRAINT_IK_AUTO != 0
                || !d.tar.is_null()
                    && !(is_armature(d.tar) && d.subtarget[0] == 0)
                    && con.flag & CONSTRAINT_DISABLE == 0
        }
        _ => false,
    };
    constraints.iter().enumerate().filter(|(_, c)| used(c)).map(|(i, _)| i).collect()
}

/// `initialize_posetree`: puts the chains of a channel's IK constraints into trees.
fn initialize_posetree(pose: &mut Pose, channel: usize, is_armature: impl Fn(Ptr) -> bool) {
    let mut tip = channel;
    for con_index in find_ik_constraints(&pose.at(channel).constraints, is_armature) {
        let Some(con) = pose.at(channel).constraints.get(con_index) else { continue };
        let ConstraintData::Kinematic(d) = &con.data else { continue };
        let (flag, rootbone, iterations) = (d.flag, d.rootbone, d.iterations);
        let has_influence = con.has_influence();
        // Exclude the tip from the chain?
        if flag & CONSTRAINT_IK_TIP == 0
            && let Some(p) = pose.at(tip).parent
        {
            tip = p;
        }
        // Find the chain's root, and count the bones.
        let mut chain = Vec::new();
        let mut next = Some(tip);
        while let Some(c) = next {
            pose.at_mut(c).flag |= POSE_CHAIN;
            chain.push(c);
            if i16::try_from(chain.len()) == Ok(rootbone) || chain.len() > 255 {
                break;
            }
            next = pose.at(c).parent;
        }
        let Some(&root) = chain.last() else { continue };
        chain.reverse();

        // A tree with an end that isn't in this chain is joined; else this is a new one.
        let mut trees = pose.iktrees.remove(&root).unwrap_or_default();
        let mut joined = None;
        for (t, tree) in trees.iter().enumerate() {
            for target in &tree.targets {
                let Some(&end) = tree.channels.get(target.tip) else { continue };
                if pose.at(end).flag & POSE_CHAIN == 0 {
                    joined = Some(t);
                    break;
                }
                pose.at_mut(end).flag &= !POSE_CHAIN;
            }
            if joined.is_some() {
                break;
            }
        }
        pose.at_mut(tip).flag &= !POSE_CHAIN;

        let con = (channel, con_index);
        match joined.map(|t| trees.remove(t)) {
            None => {
                let parents = (0..chain.len()).map(|a| a.checked_sub(1)).collect();
                trees.push(PoseTree {
                    targets: vec![PoseTarget { con, tip: chain.len() - 1 }],
                    channels: chain,
                    parents,
                    iterations,
                    stretch: flag & CONSTRAINT_IK_STRETCH != 0,
                });
            }
            Some(mut tree) => {
                tree.iterations = tree.iterations.max(iterations);
                tree.stretch = tree.stretch && flag & CONSTRAINT_IK_STRETCH == 0;
                // Skip the channels that are in the tree already.
                let size = chain.len().min(tree.channels.len());
                let (mut a, mut t) = (0, 0);
                while a < size && t < tree.channels.len() {
                    while t < tree.channels.len() && tree.channels.get(t) != chain.get(a) {
                        t += 1;
                    }
                    if t >= tree.channels.len() {
                        break;
                    }
                    while a < size && t < tree.channels.len() && tree.channels.get(t) == chain.get(a) {
                        a += 1;
                        t += 1;
                    }
                }
                // Add the rest to it.
                let rest = chain.get(a..).unwrap_or(&[]);
                if let Some(&first) = rest.first() {
                    let above = pose.at(first).parent;
                    let from = a.saturating_sub(1);
                    let found = tree.channels.iter().skip(from).position(|c| Some(*c) == above).map(|i| i + from);
                    let mut parent = found.or(a.checked_sub(1));
                    for &c in rest {
                        tree.parents.push(parent);
                        parent = Some(tree.channels.len());
                        tree.channels.push(c);
                    }
                }
                tree.targets.push(PoseTarget { con, tip: tree.channels.len() - 1 });
                // Move the tree to the end: it is solved last.
                trees.push(tree);
            }
        }
        pose.iktrees.insert(root, trees);
        // Mark the root channel as having an IK tree.
        pose.at_mut(root).flag |= POSE_IKTREE;
        // Only the first constraint with an influence is used.
        if has_influence {
            break;
        }
    }
}

/// `iksolver_initialize_tree`.
pub(crate) fn initialize_trees(pose: &mut Pose, is_armature: impl Fn(Ptr) -> bool) {
    pose.iktrees.clear();
    if pose.iksolver != IKSOLVER_STANDARD {
        return;
    }
    for i in 0..pose.channels.len() {
        if pose.at(i).constflag & PCHAN_HAS_IK != 0 {
            initialize_posetree(pose, i, &is_armature);
        }
    }
}

/// The IK constraint of a target.
fn constraint_of<'p>(pose: &'p Pose, target: &PoseTarget) -> Option<(&'p Constraint, &'p dna::bKinematicConstraint)> {
    let con = pose.at(target.con.0).constraints.get(target.con.1)?;
    match &con.data {
        ConstraintData::Kinematic(d) => Some((con, d)),
        _ => None,
    }
}

/// `iksolver_execute_tree`: solves the trees that have a channel as their root.
pub(crate) fn execute_trees(objects: &mut EvalObjects<'_>, actions: &Actions, ob: Ptr, root: usize) {
    let trees = objects.get_mut(ob).and_then(|o| o.pose.as_mut()?.iktrees.remove(&root)).unwrap_or_default();
    for tree in trees {
        let Some(pose) = objects.get(ob).and_then(|o| o.pose.as_ref()) else { return };
        let has_influence =
            tree.targets.iter().any(|t| constraint_of(pose, t).is_some_and(|(con, _)| con.has_influence()));
        // First the chain without IK.
        for &c in &tree.channels {
            let done = objects.get(ob).and_then(|o| o.pose.as_ref()).is_none_or(|p| p.at(c).flag & POSE_DONE != 0);
            if !done {
                where_is_bone(objects, actions, ob, c);
            }
            if let Some(pose) = objects.get_mut(ob).and_then(|o| o.pose.as_mut()) {
                // Tell the constraints of others to use the chain as it is now.
                pose.at_mut(c).flag |= if has_influence { POSE_CHAIN } else { POSE_CHAIN | POSE_DONE };
            }
        }
        if !has_influence {
            continue;
        }
        let Some((basis_change, pole_angle)) = solve_tree(objects, actions, ob, &tree) else { continue };
        let Some((Some(arm), Some(pose))) = objects.get_mut(ob).map(|o| (o.armature.clone(), o.pose.as_mut())) else {
            continue;
        };
        if let Some((target, angle)) = pole_angle
            && let Some(con) = pose.at_mut(target.con.0).constraints.get_mut(target.con.1)
            && let ConstraintData::Kinematic(d) = &mut con.data
        {
            d.poleangle = angle;
            d.flag &= !CONSTRAINT_IK_GETANGLE;
        }
        // `make_dmats`: each in the space of its parent, before any of them moves.
        for &c in &tree.channels {
            let m = match pose.at(c).parent {
                Some(p) => inverted(&pose.at(p).pose_mat).mul(&pose.at(c).pose_mat),
                None => pose.at(c).pose_mat,
            };
            pose.at_mut(c).chan_mat = m;
        }
        for (&c, change) in tree.channels.iter().zip(&basis_change) {
            where_is_ik_bone(&arm, pose, c, change);
        }
    }
}

/// `where_is_ik_bone`: the pose of a bone with the turn that was solved for it.
fn where_is_ik_bone(arm: &Armature, pose: &mut Pose, i: usize, ik_mat: &Float3x3) {
    let chan_mat = pose.at(i).chan_mat;
    let m = match pose.at(i).parent {
        Some(p) => pose.at(p).pose_mat.mul(&chan_mat),
        None => chan_mat,
    };
    let with_length = |m: &Float4x4, x: f32, z: f32| {
        let column = |c: [f32; 4], len: f32| {
            let [x, y, z] = normalize_v3_length([c[0], c[1], c[2]], len).0;
            [x, y, z, c[3]]
        };
        Float4x4([column(m.0[0], x), m.0[1], column(m.0[2], z), m.0[3]])
    };
    // The turn is done with the same scale on all axes, then the bone gets its own back.
    let scale = m.to_size();
    let m = with_length(&m, scale[1], scale[1]).mul(&ik_mat.to_4x4());
    let ik_scale = ik_mat.to_size();
    let c = pose.at_mut(i);
    c.pose_mat = with_length(&m, scale[0] * ik_scale[0], scale[2] * ik_scale[2]);
    c.flag |= POSE_DONE;
    pose.where_is_bone_ends(arm, i);
}

/// The turns of the channels of a tree, and the pole angle when it was asked for.
type SolvedTree = (Vec<Float3x3>, Option<(PoseTarget, f32)>);

/// `execute_posetree`.
fn solve_tree(objects: &EvalObjects<'_>, actions: &Actions, ptr: Ptr, tree: &PoseTree) -> Option<SolvedTree> {
    let ob = objects.get(ptr)?;
    let (arm, pose) = ob.posed()?;
    let columns = |m: &Float3x3| m.0;
    let mut solver = Solver::default();
    let mut segments: Vec<SegmentId> = Vec::with_capacity(tree.channels.len());
    let mut has_stretch = false;

    for (a, (&c, parent)) in tree.channels.iter().zip(&tree.parents).enumerate() {
        let (pchan, bone) = (pose.at(c), arm.bone(c));
        // The axes that can turn.
        let mut flag = 0;
        for (locked, axis) in [
            (BONE_IK_NO_XDOF | BONE_IK_NO_XDOF_TEMP, iksolver::XDOF),
            (BONE_IK_NO_YDOF | BONE_IK_NO_YDOF_TEMP, iksolver::YDOF),
            (BONE_IK_NO_ZDOF | BONE_IK_NO_ZDOF_TEMP, iksolver::ZDOF),
        ] {
            if pchan.ikflag & locked == 0 {
                flag |= axis;
            }
        }
        let stretches = tree.stretch && pchan.ikstretch > 0.0;
        if stretches {
            flag |= iksolver::TRANS_YDOF;
            has_stretch = true;
        }
        let seg = solver.add_segment(flag, parent.and_then(|p| segments.get(p).copied()));
        segments.push(seg);

        // The matrix of the bone and of its parent, without scale.
        let bonemat = pchan.pose_mat.to_3x3();
        let parent = pchan.parent.map(|p| pose.at(p));
        let parmat = parent.map_or(Float3x3::IDENTITY, |p| p.pose_mat.to_3x3().normalized());
        // The space from the end of the parent.
        let start = match parent.filter(|_| a > 0) {
            Some(p) => sub_v3(pchan.pose_head, p.pose_tail),
            None => [0.0; 3],
        };
        // Change the length based on the scale.
        let length = bone.length * len_v3(bonemat.0[1]);
        let rest_basis = Float3x3(bone.bone_mat);
        let iparmat = inverted3(&parmat);
        let full_basis = iparmat.mul(&bonemat.normalized());
        let basis = rest_basis.transposed().mul(&full_basis);
        solver.set_transform(seg, iparmat.mul_v3(start), columns(&rest_basis), columns(&basis), length);

        let axes = [Axis::X, Axis::Y, Axis::Z];
        let limits = [BONE_IK_XLIMIT, BONE_IK_YLIMIT, BONE_IK_ZLIMIT];
        for ((axis, flag), (min, max)) in
            axes.into_iter().zip(limits).zip(pchan.limitmin.into_iter().zip(pchan.limitmax))
        {
            if pchan.ikflag & flag != 0 {
                solver.set_limit(seg, axis, min, max);
            }
        }
        for (axis, stiffness) in axes.into_iter().zip(pchan.stiffness) {
            solver.set_stiffness(seg, axis, stiffness);
        }
        if stretches {
            // This function does its own clamping.
            solver.set_stiffness(seg, Axis::TransY, 1.0 - pchan.ikstretch * pchan.ikstretch);
            solver.set_limit(seg, Axis::TransY, STRETCH_STIFF_MIN, STRETCH_STIFF_MAX);
        }
    }

    // The goals are in the space of the root: where it starts, turned as its parent is.
    let first = pose.at(*tree.channels.first()?);
    let rootmat = first.parent.map_or(Float4x4::IDENTITY, |p| pose.at(p).pose_mat.normalized_axes());
    let goalinv = inverted(&ob.object_to_world.mul(&rootmat.with_location(first.pose_head)));

    let mut result_blend = false;
    let mut result_influence = 0.0;
    let mut pole_angle_target = None;
    for target in &tree.targets {
        let (con, data) = constraint_of(pose, target)?;
        let goal_at = |index: usize| goalinv.mul(&ConstraintOb::target_matrix_get(objects, actions, ob, con, index));
        let goal = goal_at(0);
        let mut goalpos: Float3 = goal.location();
        let mut goalrot = goal.to_3x3().normalized();
        let influence = if con.flag & CONSTRAINT_OFF != 0 { 0.0 } else { con.enforce };

        // Same for the pole vector target.
        let mut pole = None;
        if !data.poletar.is_null() {
            if data.flag & CONSTRAINT_IK_SETANGLE != 0 {
                // Don't solve while the angle is being set.
                break;
            }
            pole = Some(goal_at(1).location());
            // For the pole targets, the influence is blended in after solving.
            result_blend = true;
            result_influence = influence;
            if data.flag & CONSTRAINT_IK_GETANGLE != 0 {
                pole_angle_target = Some(target.clone());
            }
        }
        // Do we need blending?
        if !result_blend && (con.flag & CONSTRAINT_OFF != 0 || con.enforce != 1.0) {
            let (fac, mfac) = (influence, 1.0 - influence);
            let end = pose.at(*tree.channels.get(target.tip)?);
            // The end effector in world space.
            let end_pose = end.pose_mat.with_location(end.pose_tail);
            let world_pose = goalinv.mul(&ob.object_to_world).mul(&end_pose);
            for (g, w) in goalpos.iter_mut().zip(world_pose.location()) {
                *g = fac * *g + mfac * w;
            }
            goalrot = quat_to_mat3(interp_qt(mat3_to_quat(&goalrot), mat4_to_quat(&world_pose), mfac));
        }
        let tip = *segments.get(target.tip)?;
        if data.flag & CONSTRAINT_IK_POS != 0 && data.weight != 0.0 {
            if let Some(pole) = pole {
                let get_angle = pole_angle_target.as_ref().is_some_and(|t| t.con == target.con);
                solver.set_pole(tip, goalpos, pole, data.poleangle, get_angle);
            }
            solver.add_goal(tip, goalpos, data.weight);
        }
        if data.flag & CONSTRAINT_IK_ROT != 0 && data.orientweight != 0.0 && data.flag & CONSTRAINT_IK_AUTO == 0 {
            solver.add_goal_orientation(tip, columns(&goalrot), data.orientweight);
        }
    }

    solver.solve(usize::try_from(tree.iterations).unwrap_or(0));
    let pole_angle = pole_angle_target.map(|t| (t, solver.pole_angle()));

    // Gather the turns, with the stretching of each bone in them.
    let mut stretches: Vec<f32> = Vec::with_capacity(segments.len());
    let mut basis_change = Vec::with_capacity(segments.len());
    for ((seg, &c), parent) in segments.iter().zip(&tree.channels).zip(&tree.parents) {
        let mut change = Float3x3(solver.basis_change(*seg));
        if has_stretch {
            // Have to compensate for the scaling that comes from the parent.
            let parent_stretch = parent.and_then(|p| stretches.get(p).copied()).unwrap_or(1.0);
            let pchan = pose.at(c);
            let own = if tree.stretch && pchan.ikstretch > 0.0 {
                let trans = solver.translation_change(*seg);
                let length = arm.bone(c).length * len_v3(pchan.pose_mat.to_3x3().0[1]);
                if length == 0.0 { 1.0 } else { (trans[1] + length) / length }
            } else {
                1.0
            };
            stretches.push(own);
            let stretch = if parent_stretch == 0.0 { 1.0 } else { own / parent_stretch };
            change = Float3x3(change.0.map(|c| mul_v3_fl(c, stretch)));
        }
        if result_blend && result_influence != 1.0 {
            change = Float3x3::blend(&Float3x3::IDENTITY, &change, result_influence);
        }
        basis_change.push(change);
    }
    Some((basis_change, pole_angle))
}

/// `invert_m3_m3`.
fn inverted3(m: &Float3x3) -> Float3x3 {
    m.inverted().unwrap_or_else(|| m.adjoint())
}
