// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/depsgraph/intern/builder/deg_builder_nodes_rig.cc (v5.3.1).

//! The nodes of armatures: the pose, its bones, its solvers.

use super::foreach_id;
use super::nodes::NodeBuilder;
use super::pose::Pose;
use crate::node::*;
use blenkernel::bmain::IdRef;
use blenkernel::dna_enums::*;
use dna::{Object, bKinematicConstraint, bSplineIKConstraint};

impl NodeBuilder<'_> {
    /// `build_rig`.
    pub(super) fn build_rig(&mut self, id: IdRef, ob: &Object, armature: IdRef) {
        self.build_armature(armature);
        let Some(data) = self.data(id) else { return };
        // A pose that has to be made again (`BKE_pose_rebuild`) comes with the armatures' own code.
        let Some(pose) = Pose::read(data, ob) else { return };
        let kind = NodeType::EvalPose;
        let op = self.add_operation(id, kind, OperationCode::PoseInit, EvalOp::PoseInit);
        self.set_as_entry(op);
        self.add_operation(id, kind, OperationCode::PoseInitIk, EvalOp::PoseInitIk);
        self.add_operation(id, kind, OperationCode::PoseCleanup, EvalOp::PoseCleanup);
        let op = self.add_operation(id, kind, OperationCode::PoseDone, EvalOp::PoseDone);
        self.set_as_exit(op);

        let kind = NodeType::Bone;
        for (i, c) in pose.channels.iter().enumerate() {
            let index = i as u32;
            let add =
                |b: &mut Self, opcode, evaluate| b.add_operation_named(id, kind, &c.name, opcode, evaluate, "", -1);
            let op = add(self, OperationCode::BoneLocal, EvalOp::Noop);
            self.set_as_entry(op);
            add(self, OperationCode::BoneVisibility, EvalOp::Noop);
            // With the parent and the rest pose.
            add(self, OperationCode::BonePoseParent, EvalOp::PoseBone(index));
            // Ready before inverse kinematics, done after it.
            add(self, OperationCode::BoneReady, EvalOp::Noop);
            let mut exit = add(self, OperationCode::BoneDone, EvalOp::PoseBoneDone(index));
            if self.check_pchan_has_bbone(id, &c.name) {
                exit = add(self, OperationCode::BoneSegments, EvalOp::PoseBoneSegments(index));
            }
            self.set_as_exit(exit);

            // Custom properties, as drivers read them.
            let props = [c.pchan.prop, c.pchan.system_properties];
            props.iter().for_each(|p| self.build_idproperties(id, *p));
            if props.iter().any(|p| !p.is_null()) {
                let opcode = OperationCode::ParametersEval;
                self.add_operation_named(id, NodeType::Parameters, "", opcode, EvalOp::Noop, &c.name, -1);
            }
            if !c.constraints.is_empty() {
                // `build_pose_constraints`.
                let mut ids = Vec::new();
                foreach_id::constraints(data, c.pchan.constraints, &mut |p| ids.push(p));
                ids.into_iter().for_each(|p| self.build_ptr(p));
                let opcode = OperationCode::BoneConstraints;
                self.add_operation_named(id, kind, &c.name, opcode, EvalOp::PoseBoneConstraints(index), "", -1);
            }
            for con in &c.constraints {
                // One solver for all chains from the same first bone, in a component named after it.
                let (root, opcode) = match i32::from(con.r#type) {
                    CONSTRAINT_TYPE_KINEMATIC => {
                        let Some(d) = data.one::<bKinematicConstraint>(con.data) else { continue };
                        let Some(root) = pose.ik_root(i, d) else { continue };
                        (root, OperationCode::PoseIkSolver)
                    }
                    CONSTRAINT_TYPE_SPLINEIK => {
                        let Some(d) = data.one::<bSplineIKConstraint>(con.data) else { continue };
                        (pose.spline_ik_root(i, d), OperationCode::PoseSplineIkSolver)
                    }
                    _ => continue,
                };
                let evaluate = if opcode == OperationCode::PoseIkSolver {
                    EvalOp::PoseIk(root as u32)
                } else {
                    EvalOp::PoseSplineIk(root as u32)
                };
                self.add_operation_named(id, NodeType::EvalPose, pose.name(root), opcode, evaluate, "", -1);
            }
            // A shape of its own.
            if let Some(custom) = self.find(c.pchan.custom) {
                self.build_object(None, custom, LinkedState::Indirectly, false);
            }
        }
    }
}
