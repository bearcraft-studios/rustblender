// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/depsgraph/intern/builder/deg_builder_relations_rig.cc (v5.3.1).

//! The relations in armatures: bones after their parents, solvers between the bones of their chains.

use super::foreach_id;
use super::lookup::name;
use super::pose::{Pose, RootMap};
use super::relations::{CD_MASK_MDEFORMVERT, Key, NEED_CURVE_PATH, RelationBuilder, bone, comp, op, op_in};
use super::rna_paths::rna_id_pointer;
use crate::node::relation_flag as flag;
use crate::node::*;
use blenkernel::bmain::{IdData, IdRef};
use blenkernel::dna_enums::*;
use dna::{Object, Ptr, bConstraint, bKinematicConstraint, bSplineIKConstraint};

impl RelationBuilder<'_> {
    /// `build_rig`.
    pub(super) fn build_rig(&mut self, id: IdRef, ob: &Object, armature: IdRef) {
        let of_pose = |opcode| op(id, NodeType::EvalPose, opcode);
        let init = of_pose(OperationCode::PoseInit);
        let init_ik = of_pose(OperationCode::PoseInitIk);
        let cleanup = of_pose(OperationCode::PoseCleanup);
        let done = of_pose(OperationCode::PoseDone);
        let transform = comp(id, NodeType::Transform);
        self.relate(&transform, &init, "Local Transform -> Pose Init");
        self.relate(&init, &init_ik, "Pose Init -> Pose Init IK");
        self.relate(&init_ik, &done, "Pose Init IK -> Pose Cleanup");
        // Make sure pose is up-to-date with armature updates.
        self.build_armature(armature);
        let arm = op(armature, NodeType::Armature, OperationCode::ArmatureEval);
        self.relate(&arm, &init, "Data dependency");
        // Run cleanup even when there are no bones.
        self.relate(&init_ik, &cleanup, "Init -> Cleanup");
        // Relation to the instance, so that instancer can use pose of this object.
        let instance = op(id, NodeType::Instancing, OperationCode::Instance);
        self.relate(&comp(id, NodeType::EvalPose), &instance, "Transform -> Instance");

        let Some(data) = self.data(id) else { return };
        let Some(pose) = Pose::read(data, ob) else { return };
        // Solvers first: which chains a bone is in says how others wait for it.
        let mut roots = RootMap::default();
        let mut depends_on_transform = false;
        for (i, c) in pose.channels.iter().enumerate() {
            for con in &c.constraints {
                match i32::from(con.r#type) {
                    CONSTRAINT_TYPE_KINEMATIC => {
                        self.build_ik_pose(id, data, &pose, i, con, &mut roots);
                        depends_on_transform = true;
                    }
                    CONSTRAINT_TYPE_SPLINEIK => {
                        self.build_splineik_pose(id, data, &pose, i, con, &mut roots);
                        depends_on_transform = true;
                    }
                    // Constraints which needs world's matrix for transform.
                    CONSTRAINT_TYPE_ROTLIKE
                    | CONSTRAINT_TYPE_SIZELIKE
                    | CONSTRAINT_TYPE_LOCLIKE
                    | CONSTRAINT_TYPE_TRANSLIKE => depends_on_transform = true,
                    _ => {}
                }
            }
        }
        if depends_on_transform {
            self.relate(&transform, &comp(id, NodeType::EvalPose), "Local Transforms");
        }
        for (i, c) in pose.channels.iter().enumerate() {
            self.build_idproperties(id, c.pchan.prop);
            self.build_idproperties(id, c.pchan.system_properties);
            let local = bone(id, &c.name, OperationCode::BoneLocal);
            let parented = bone(id, &c.name, OperationCode::BonePoseParent);
            let ready = bone(id, &c.name, OperationCode::BoneReady);
            let bone_done = bone(id, &c.name, OperationCode::BoneDone);
            // Pose init to bone local, local transform to pose transform.
            self.add(&init, &local, "Pose Init - Bone Local", flag::GODMODE);
            self.relate(&local, &parented, "Bone Local - Bone Pose");
            if let Some(parent) = c.parent {
                // Within one chain the parent is ready before the solver, else done.
                let parent = pose.name(parent);
                let opcode = if roots.has_common_root(&c.name, parent) {
                    OperationCode::BoneReady
                } else {
                    OperationCode::BoneDone
                };
                self.relate(&bone(id, parent, opcode), &parented, "Parent Bone -> Child Bone");
            }
            if c.constraints.is_empty() {
                self.relate(&parented, &ready, "Pose -> Ready");
            } else {
                // Build relations for indirectly linked objects.
                let mut ids = Vec::new();
                foreach_id::constraints(data, c.pchan.constraints, &mut |p| ids.push(p));
                ids.into_iter().for_each(|p| self.build_ptr(p));
                self.build_constraints(id, NodeType::Bone, &c.name, c.pchan.constraints, Some(&roots));
                let stack = bone(id, &c.name, OperationCode::BoneConstraints);
                self.relate(&parented, &stack, "Pose -> Constraints Stack");
                self.relate(&local, &stack, "Local -> Constraints Stack");
                self.relate(&stack, &ready, "Constraints -> Ready");
            }
            // Bone ready -> Bone done. For bones in a chain the solver comes between.
            self.relate(&ready, &bone_done, "Ready -> Done");
            if self.check_pchan_has_bbone(id, &c.name) {
                self.build_bbone(id, data, &pose, i, armature);
                let segments = bone(id, &c.name, OperationCode::BoneSegments);
                self.add(&segments, &done, "PoseEval Result-Bone Link", flag::GODMODE);
                self.relate(&segments, &cleanup, "Cleanup dependency");
            } else {
                // Assume that all bones must be done for the pose to be ready.
                self.relate(&bone_done, &done, "PoseEval Result-Bone Link");
                // Bones must be traversed before cleanup.
                self.relate(&bone_done, &cleanup, "Done -> Cleanup");
                self.relate(&ready, &cleanup, "Ready -> Cleanup");
            }
            // Custom shape.
            if let Some(custom) = self.find(c.pchan.custom) {
                self.build_object(custom);
                self.add_visibility_relation(custom, armature);
            }
        }
    }

    /// The bones that bend a bendy bone.
    fn build_bbone(&mut self, id: IdRef, data: &IdData, pose: &Pose<'_>, i: usize, armature: IdRef) {
        /// `BONE_CONNECTED`.
        const BONE_CONNECTED: i32 = 1 << 4;
        let own = pose.name(i).to_owned();
        let segments = bone(id, &own, OperationCode::BoneSegments);
        self.relate(&bone(id, &own, OperationCode::BoneDone), &segments, "Done -> B-Bone Segments");
        let Some((_, b)) = self.data(armature).and_then(|d| super::find_bone(d, &own)) else { return };
        let (prev, next) = pose.bbone_handles(data, i, b, |_| b.flag & BONE_CONNECTED != 0);
        if let Some(prev) = prev {
            // Inheriting parent roll requires access to prev handle's B-Bone properties.
            let prev = pose.name(prev);
            let with_segments = b.bbone_flag & BBONE_ADD_PARENT_END_ROLL != 0 && self.check_pchan_has_bbone(id, prev);
            let opcode = if with_segments { OperationCode::BoneSegments } else { OperationCode::BoneDone };
            self.relate(&bone(id, prev, opcode), &segments, "Prev Handle -> B-Bone Segments");
        }
        if let Some(next) = next {
            let next = bone(id, pose.name(next), OperationCode::BoneDone);
            self.relate(&next, &segments, "Next Handle -> B-Bone Segments");
        }
    }

    /// The target of a solver: an object, one of its bones, or a vertex group.
    fn build_ik_target(
        &mut self,
        id: IdRef,
        tar: Ptr,
        subtarget: &str,
        con_name: &str,
        to: &Key<'_>,
        init_ik: &Key<'_>,
    ) {
        let Some(tar) = self.find(tar) else { return };
        if tar != id {
            self.add(&comp(tar, NodeType::Transform), to, con_name.to_owned(), 0);
            // Ensure target evaluated state is ready by the time IK tree is built, as it copies from it.
            let copy = comp(tar, NodeType::CopyOnEval);
            self.add(&copy, init_ik, "IK Target Copy-on-Eval -> Init IK Tree", flag::CHECK_BEFORE_ADD);
        }
        if subtarget.is_empty() {
            return;
        }
        match self.object_type(tar) {
            OB_ARMATURE => {
                self.add(&bone(tar, subtarget, OperationCode::BoneDone), to, con_name.to_owned(), 0);
            }
            OB_MESH | OB_LATTICE => {
                self.add(&comp(tar, NodeType::Geometry), to, con_name.to_owned(), 0);
                let masks = CustomDataMasks { vert: CD_MASK_MDEFORMVERT, ..Default::default() };
                self.add_customdata_mask(tar, masks);
            }
            _ => {}
        }
    }

    /// `build_ik_pose`.
    fn build_ik_pose(
        &mut self,
        id: IdRef,
        data: &IdData,
        pose: &Pose<'_>,
        tip: usize,
        con: &bConstraint,
        roots: &mut RootMap,
    ) {
        if i32::from(con.flag) & CONSTRAINT_DISABLE != 0 {
            // Do not add disabled IK constraints to the relations.
            return;
        }
        let Some(d) = data.one::<bKinematicConstraint>(con.data) else { return };
        let Some(root) = pose.ik_root(tip, d) else { return };
        let (tip_name, root_name) = (pose.name(tip), pose.name(root));
        let init_ik = op(id, NodeType::EvalPose, OperationCode::PoseInitIk);
        let solver = op_in(id, NodeType::EvalPose, root_name, OperationCode::PoseIkSolver);
        let cleanup = op(id, NodeType::EvalPose, OperationCode::PoseCleanup);
        // If any of the constraint parameters are animated, connect the relation. Since there is only
        // one Init IK node per armature, this link has quite high risk of spurious dependency cycles.
        let is_itasc = pose.pose.iksolver == IKSOLVER_ITASC;
        if is_itasc || self.is_constraint_animated(id, data, pose, tip, con) {
            let local = bone(id, tip_name, OperationCode::BoneLocal);
            self.relate(&local, &init_ik, "IK Constraint -> Init IK Tree");
        }
        self.relate(&init_ik, &solver, "Init IK -> IK Solver");
        // Never cleanup before solver is run.
        self.add(&solver, &cleanup, "IK Solver -> Cleanup", flag::GODMODE);
        // The ITASC solver currently accesses the target transforms in init tree.
        let to = if is_itasc { init_ik.clone() } else { solver.clone() };
        let con_name = name(&con.name);
        let subtarget = name(&d.subtarget);
        self.build_ik_target(id, d.tar, &subtarget, &con_name, &to, &init_ik);
        if self.find(d.tar) == Some(id) && !subtarget.is_empty() {
            // Prevent target's constraints from linking to anything from same chain that it controls.
            roots.add(&subtarget, root_name);
        }
        self.build_ik_target(id, d.poletar, &name(&d.polesubtarget), &con_name, &to, &init_ik);

        // Exclude tip from chain if needed.
        let mut at = if i32::from(d.flag) & CONSTRAINT_IK_TIP != 0 {
            Some(tip)
        } else {
            pose.channels.get(tip).and_then(|c| c.parent)
        };
        if let Some(first) = at {
            roots.add(pose.name(first), root_name);
            let ready = bone(id, pose.name(first), OperationCode::BoneReady);
            self.relate(&ready, &solver, "IK Solver Owner");
        }
        // Walk to the chain's root.
        let mut segcount = 0;
        while let Some(i) = at {
            let bone_name = pose.name(i);
            let bone_done = bone(id, bone_name, OperationCode::BoneDone);
            if i == tip {
                self.relate(&solver, &bone_done, "IK Solver Result");
            } else {
                self.relate(&bone(id, bone_name, OperationCode::BoneReady), &solver, "IK Chain Parent");
                self.relate(&solver, &bone_done, "IK Chain Result");
            }
            roots.add(bone_name, root_name);
            segcount += 1;
            if segcount == i32::from(d.rootbone) || segcount > 255 {
                break;
            }
            at = pose.channels.get(i).and_then(|c| c.parent);
        }
        let done = op(id, NodeType::EvalPose, OperationCode::PoseDone);
        self.relate(&solver, &done, "PoseEval Result-Bone Link");
        // Add relation when the root of this IK chain is influenced by another IK chain.
        self.build_inter_ik_chains(id, pose, &solver, root, roots);
    }

    /// Whether any property of a bone's constraint is animated (`isAnyPropertyAnimated`).
    fn is_constraint_animated(
        &mut self,
        id: IdRef,
        data: &IdData,
        pose: &Pose<'_>,
        channel: usize,
        con: &bConstraint,
    ) -> bool {
        let list = pose.channels.get(channel).map(|c| c.pchan.constraints);
        let at = list.and_then(|l| data.list::<bConstraint>(l).find(|(_, c)| c.name == con.name)).map(|(p, _)| p);
        rna_id_pointer(self.main, id).is_some()
            && at.is_some_and(|at| {
                let base = &mut self.base;
                base.cache.is_any_property_animated(base.main, id, at)
            })
    }

    /// `build_splineik_pose`.
    fn build_splineik_pose(
        &mut self,
        id: IdRef,
        data: &IdData,
        pose: &Pose<'_>,
        tip: usize,
        con: &bConstraint,
        roots: &mut RootMap,
    ) {
        let Some(d) = data.one::<bSplineIKConstraint>(con.data) else { return };
        let root = pose.spline_ik_root(tip, d);
        let (tip_name, root_name) = (pose.name(tip), pose.name(root));
        let init_ik = op(id, NodeType::EvalPose, OperationCode::PoseInitIk);
        let solver = op_in(id, NodeType::EvalPose, root_name, OperationCode::PoseSplineIkSolver);
        let cleanup = op(id, NodeType::EvalPose, OperationCode::PoseCleanup);
        // Solver depends on initialization, and is never cleaned up before it has run.
        self.relate(&init_ik, &solver, "Init IK -> IK Solver");
        self.relate(&solver, &cleanup, "IK Solver -> Cleanup");
        // Attach owner to IK Solver.
        let ready = bone(id, tip_name, OperationCode::BoneReady);
        self.add(&ready, &solver, "Spline IK Solver Owner", flag::GODMODE);
        // Attach path dependency to solver.
        if let Some(tar) = self.find(d.tar) {
            self.relate(&comp(tar, NodeType::Geometry), &solver, "Curve.Path -> Spline IK");
            self.relate(&comp(tar, NodeType::Transform), &solver, "Curve.Transform -> Spline IK");
            self.add_special_eval_flag(tar, NEED_CURVE_PATH);
        }
        self.relate(&solver, &bone(id, tip_name, OperationCode::BoneDone), "Spline IK Result");
        roots.add(tip_name, root_name);
        // Walk to the chain's root.
        let mut segcount = 1;
        let mut at = pose.channels.get(tip).and_then(|c| c.parent);
        while let Some(i) = at.filter(|_| segcount < i32::from(d.chainlen)) {
            let bone_name = pose.name(i);
            // Make Spline IK solver dependent on this bone's result, and the final transform on it.
            self.relate(&bone(id, bone_name, OperationCode::BoneReady), &solver, "Spline IK Solver Update");
            self.relate(&solver, &bone(id, bone_name, OperationCode::BoneDone), "Spline IK Solver Result");
            roots.add(bone_name, root_name);
            at = pose.channels.get(i).and_then(|c| c.parent);
            segcount += 1;
        }
        let done = op(id, NodeType::EvalPose, OperationCode::PoseDone);
        self.relate(&solver, &done, "PoseEval Result-Bone Link");
        self.build_inter_ik_chains(id, pose, &solver, root, roots);
    }

    /// `build_inter_ik_chains`.
    fn build_inter_ik_chains(&mut self, id: IdRef, pose: &Pose<'_>, solver: &Key<'_>, root: usize, roots: &RootMap) {
        // Find the last overlapping root bone of another chain above this one's.
        let mut deepest = None;
        let mut at = pose.channels.get(root).and_then(|c| c.parent);
        while let Some(i) = at {
            if !roots.has_common_root(pose.name(root), pose.name(i)) {
                break;
            }
            deepest = Some(i);
            at = pose.channels.get(i).and_then(|c| c.parent);
        }
        if let Some(i) = deepest {
            self.relate(&bone(id, pose.name(i), OperationCode::BoneDone), solver, "IK Chain Overlap");
        }
    }
}
