// SPDX-FileCopyrightText: 2015 Blender Authors. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/armature_update.cc (v5.3.1), and `BKE_pose_where_is`
// and `BKE_pose_where_is_bone` of armature.cc.

//! The steps a pose is evaluated in, and chains of bones along a curve (Spline IK).
//!
//! Each step works on one object of [`EvalObjects`] and reads what it needs of the others; the
//! order is the business of the caller (the dependency graph), or of [`pose_where_is`] for a pose alone.

use crate::action::Actions;
use crate::anim_path::AnimPath;
use crate::armature::{Armature, Pose, PoseChannel, inverted};
use crate::constraint::{Constraint, ConstraintData, ConstraintOb, limit_bulge, turned};
use crate::ikplugin;
use crate::object_eval::{EvalObject, EvalObjects};
use crate::rig_enums::*;
use blenlib::math_base::clamp_f;
use blenlib::math_rotation::{axis_angle_to_mat3, mat4_to_dquat};
use blenlib::math_vector::{axis_sort_v3, cross_v3, dot_v3, interp_v3, len_v3v3, normalize_v3, sub_v3};
use blenlib::{Float3, Float3x3, Float4x4, len_v3};
use dna::Ptr;

/// `tSplineIK_Tree`: a chain of channels that follows a curve.
#[derive(Clone, Debug)]
pub(crate) struct SplineIkTree {
    /// The channels, the tip first.
    chain: Vec<usize>,
    /// The constraint, by its channel and place there.
    con: (usize, usize),
    /// The length of the bones at rest.
    totlength: f32,
}

impl SplineIkTree {
    /// The channels it changes, and the one with its constraint.
    pub(crate) fn bones(&self) -> impl Iterator<Item = usize> {
        self.chain.iter().copied().chain([self.con.0])
    }
}

/// `splineik_init_tree_from_pchan`.
fn splineik_init_tree(pose: &mut Pose, arm: &Armature, is_curve: impl Fn(Ptr) -> bool, tip: usize) -> Option<()> {
    let at = pose
        .at(tip)
        .constraints
        .iter()
        .position(|c| matches!(&c.data, ConstraintData::SplineIk(d) if is_curve(d.dna.tar) && c.has_influence()))?;
    let ConstraintData::SplineIk(d) = &pose.at(tip).constraints.get(at)?.data else { return None };
    let chainlen = usize::try_from(d.dna.chainlen).unwrap_or(0);

    // Find the root of the chain, and the lengths of the bones.
    let mut chain = Vec::with_capacity(chainlen);
    let mut next = Some(tip);
    while let Some(c) = next.filter(|_| chain.len() < chainlen) {
        chain.push(c);
        next = pose.at(c).parent;
    }
    let lengths: Vec<f32> = chain.iter().map(|&c| arm.bone(c).length).collect();
    let totlength = lengths.iter().fold(0.0, |t, l| t + l);
    let &root = chain.last()?;

    // Perform binding step if required: the places of the joints along the curve.
    let points = (d.dna.flag & CONSTRAINT_SPLINEIK_BOUND == 0).then(|| {
        let even = d.dna.flag & CONSTRAINT_SPLINEIK_EVENSPLITS != 0 || totlength == 0.0;
        let segment = 1.0 / chain.len() as f32;
        let mut at = 1.0;
        let mut points = vec![at];
        for length in &lengths {
            at -= if even { segment } else { length / totlength };
            points.push(at);
        }
        points
    });

    let segcount = chain.len();
    if let ConstraintData::SplineIk(d) = &mut pose.at_mut(tip).constraints.get_mut(at)?.data {
        if let Some(points) = points {
            d.points = points;
            d.dna.flag |= CONSTRAINT_SPLINEIK_BOUND;
        }
        // Disallow negative values (happens with float precision).
        if let Some(p) = d.points.get_mut(segcount) {
            *p = p.max(0.0);
        }
    }
    pose.siktrees.entry(root).or_default().push(SplineIkTree { chain, con: (tip, at), totlength });
    pose.at_mut(root).flag |= POSE_IKSPLINE;
    Some(())
}

/// `tSplineIk_EvalState`.
struct SplineIkState {
    /// Where on the curve the next bone starts (0 to 1), and the length of the bones for that of
    /// the curve.
    curve_position: f32,
    curve_scale: f32,
    /// The change the bones before have made.
    locrot_offset: Float4x4,
    prev_tail_loc: Float3,
    prev_tail_radius: f32,
    prev_tail_seg: usize,
}

/// `position_tail_on_spline`: where a curve leaves a ball around a point: the place, how far along
/// the curve it is, the radius there and the segment.
fn position_tail_on_spline(
    path: &AnimPath,
    head_pos: Float3,
    sphere_radius: f32,
    prev_seg: usize,
    curve_pos: f32,
) -> (Float3, f32, f32, usize) {
    // This is using the tessellated curve data. So we are working with piecewise linear curve segments.
    let len = |i: usize| path.accum_length.get(i).copied().unwrap_or(0.0);
    let max_seg = path.accum_length.len().saturating_sub(1);
    let spline_len = path.length();
    // The last segment that can contain the end.
    let guessed_len = curve_pos * spline_len;
    let mut cur_seg = prev_seg;
    while cur_seg < max_seg && guessed_len > len(cur_seg) {
        cur_seg += 1;
    }
    let mut i = cur_seg + 1;
    let points = &path.list.points;
    let point = |i: usize| points.get(i).copied().unwrap_or_default();
    let (mut bp, mut prev_bp) = (cur_seg + 1, cur_seg);
    if bp >= points.len() && path.list.is_cyclic {
        bp = 0;
    }
    // Go on until the next point is outside of the ball.
    while len_v3v3(head_pos, point(bp).vec) < sphere_radius {
        if i > max_seg {
            // We are outside the defined curve. We will now extrapolate the intersection point.
            break;
        }
        prev_bp = bp;
        bp = if path.list.is_cyclic && i == max_seg { 0 } else { bp + 1 };
        i += 1;
    }
    let (bp, prev_bp) = (point(bp), point(prev_bp));

    // Calculate the intersection point using the secant root finding method.
    let (mut x0, mut x1) = (0.0f32, 1.0f32);
    let epsilon = 1.0f32.max(len_v3(head_pos)).max(len_v3(bp.vec)) * f32::EPSILON;
    let start = if prev_seg + 1 == i { head_pos } else { prev_bp.vec };
    let shell = |p: Float3| sphere_radius - len_v3(sub_v3(head_pos, p));
    let mut tail = interp_v3(start, bp.vec, x1);
    for _ in 0..10 {
        let p0 = interp_v3(start, bp.vec, x0);
        tail = interp_v3(start, bp.vec, x1);
        let (f0, f1) = (shell(p0), shell(tail));
        if f1.abs() <= epsilon || f0 == f1 {
            break;
        }
        let x2 = x1 - f1 * (x1 - x0) / (f1 - f0);
        (x0, x1) = (x1, x2);
    }
    // Found the bone tail position. Now the place along the curve.
    let prev_seg_len = i.checked_sub(2).map_or(0.0, len);
    let isect_seg_len = len_v3v3(prev_bp.vec, tail);
    let frac = isect_seg_len / len_v3v3(prev_bp.vec, bp.vec);
    let pos = (prev_seg_len + isect_seg_len) / spline_len;
    let radius = if pos > 1.0 { bp.radius } else { (1.0 - frac) * prev_bp.radius + frac * bp.radius };
    (tail, pos, radius, i - 1)
}

/// What a spline IK chain reads from.
struct SplineIkSource<'a> {
    ob: &'a EvalObject<'a>,
    target: &'a EvalObject<'a>,
    path: &'a AnimPath,
    d: &'a dna::bSplineIKConstraint,
    points: &'a [f32],
    enforce: f32,
}

impl SplineIkSource<'_> {
    /// `apply_curve_transform`: from the curve to the pose, with the mean of two radiuses.
    fn to_pose(&self, vec: Float3, radius: f32, other: f32) -> (Float3, f32) {
        // Apply the curve's object-mode transforms to the position unless the option to allow curve
        // to be positioned elsewhere is activated (i.e. no root).
        let vec = if self.d.flag & CONSTRAINT_SPLINEIK_NO_ROOT == 0 {
            self.target.object_to_world.transform_point(vec)
        } else {
            vec
        };
        (self.ob.world_to_object.transform_point(vec), (radius + other) / 2.0)
    }

    /// `splineik_evaluate_bone`: puts one bone of the chain on the curve. `index` counts from the tip.
    fn evaluate_bone(
        &self,
        pose: &mut Pose,
        tree: &SplineIkTree,
        index: usize,
        bone_length: f32,
        state: &mut SplineIkState,
    ) {
        let d = self.d;
        let Some(&channel) = tree.chain.get(index) else { return };
        let pchan = pose.at_mut(channel);
        pchan.flag |= POSE_DONE;
        if bone_length < f32::EPSILON {
            // Only move the bone position with zero length bones.
            let p = self.path.where_is(state.curve_position).unwrap_or_default();
            let (pos, _) = self.to_pose(p.vec, p.radius, p.radius);
            pchan.pose_mat = pchan.pose_mat.with_location(pos);
            (pchan.pose_head, pchan.pose_tail) = (pos, pos);
            return;
        }
        // Step 1: the ends of the bone as the chain before it left them, and where its part of the
        // curve starts and ends.
        let offset = state.locrot_offset;
        let (mut pose_head, mut pose_tail) =
            (offset.transform_point(pchan.pose_head), offset.transform_point(pchan.pose_tail));
        let orig_head = pose_head;
        let place = |i: usize| self.points.get(i).copied().unwrap_or(0.0);
        let curve_len = place(index) - place(index + 1);
        let bone_len = len_v3v3(pose_head, pose_tail);
        let point_start = state.curve_position;
        let pose_scale = bone_len / bone_length;
        let base_scale = if d.yScaleMode == CONSTRAINT_SPLINEIK_YS_ORIGINAL { pose_scale } else { 1.0 };
        let mut point_end = point_start + curve_len * base_scale * state.curve_scale;
        state.curve_position = point_end;

        // Step 2: the ends of the bone on the curve.
        let mut radius = 1.0;
        // Beyond the end of the curve bones go on as they are.
        let mut tail_blend_fac = 0.0;
        if point_start < 1.0 {
            let (head, rad) = if point_start == 0.0 {
                let p = self.path.where_is(point_start).unwrap_or_default();
                (p.vec, p.radius)
            } else {
                (state.prev_tail_loc, state.prev_tail_radius)
            };
            (pose_head, radius) = self.to_pose(head, rad, rad);
            if d.yScaleMode == CONSTRAINT_SPLINEIK_YS_FIT_CURVE {
                // Don't keep the length: the bone ends at its place on the curve.
                if let Some(p) = self.path.where_is(point_end) {
                    (state.prev_tail_radius, state.prev_tail_loc) = (p.radius, p.vec);
                    (pose_tail, radius) = self.to_pose(p.vec, p.radius, radius);
                }
            } else {
                let sphere_radius =
                    if d.yScaleMode == CONSTRAINT_SPLINEIK_YS_ORIGINAL { bone_len } else { bone_length };
                let (tail, pos, rad, seg) =
                    position_tail_on_spline(self.path, head, sphere_radius, state.prev_tail_seg, point_end);
                (state.prev_tail_seg, state.prev_tail_radius, state.prev_tail_loc) = (seg, rad, tail);
                (pose_tail, radius) = self.to_pose(tail, rad, radius);
                point_end = pos;
                state.curve_position = pos;
            }
            // The part of the bone that is on the curve.
            tail_blend_fac = if point_end >= 1.0 { (1.0 - point_start) / (point_end - point_start) } else { 1.0 };
        }

        // Step 3: the rotation that points the bone along the curve.
        let spline_vec = sub_v3(pose_tail, pose_head);
        let mut scale_fac = len_v3(spline_vec) / bone_length;
        let enforce = self.enforce * tail_blend_fac;
        let mut base_pose_mat = offset.mul(&pchan.pose_mat).to_3x3();
        let rmat = base_pose_mat.normalized();
        let spline_vec = normalize_v3(spline_vec).0;
        let (mut raxis, norm) = normalize_v3(cross_v3(rmat.0[1], spline_vec));
        if norm < f32::EPSILON {
            // Can't normalize: any axis perpendicular to the bone.
            let order = axis_sort_v3(spline_vec);
            let mut axis = [0.0; 3];
            if let Some(a) = axis.get_mut(order[1]) {
                *a = 1.0;
            }
            raxis = cross_v3(axis, spline_vec);
        }
        // To avoid precision errors, the cosine is limited.
        let rangle = clamp_f(dot_v3(rmat.0[1], spline_vec), -1.0, 1.0).acos() * enforce;
        // Construct rotation matrix from the axis-angle rotation found above, and turn everything after it too.
        let dmat = axis_angle_to_mat3(raxis, rangle);
        let mut pose_mat = dmat.mul(&rmat).normalized();
        base_pose_mat = dmat.mul(&base_pose_mat);
        state.locrot_offset = turned(&dmat, &offset);

        // Step 4: the scale. Only Y is for the length.
        let times = |m: &mut Float3x3, x: f32, y: f32, z: f32| {
            let [a, b, c] = m.0;
            *m = Float3x3([a.map(|v| v * x), b.map(|v| v * y), c.map(|v| v * z)]);
        };
        times(&mut pose_mat, 1.0, scale_fac, 1.0);
        if d.xzScaleMode != CONSTRAINT_SPLINEIK_XZS_NONE {
            // First, apply the original scale if enabled.
            if d.xzScaleMode == CONSTRAINT_SPLINEIK_XZS_ORIGINAL || d.flag & CONSTRAINT_SPLINEIK_USE_ORIGINAL_SCALE != 0
            {
                let m = pchan.pose_mat.to_3x3();
                times(&mut pose_mat, len_v3(m.0[0]), 1.0, len_v3(m.0[2]));
                // Adjust the scale factor used for volume preservation to consider the pre-IK scaling.
                scale_fac /= pose_scale;
            }
            let scale = match d.xzScaleMode {
                CONSTRAINT_SPLINEIK_XZS_INVERSE if scale_fac.abs() != 0.0 => {
                    // Old 'volume preservation' method using the inverse scale.
                    (1.0 / scale_fac.abs()).clamp(0.0001, 100_000.0)
                }
                CONSTRAINT_SPLINEIK_XZS_VOLUMETRIC if scale_fac.abs() != 0.0 => limit_bulge(
                    (1.0 / scale_fac.abs()).powf(d.bulge),
                    (d.flag & CONSTRAINT_SPLINEIK_USE_BULGE_MAX != 0).then_some(d.bulge_max),
                    (d.flag & CONSTRAINT_SPLINEIK_USE_BULGE_MIN != 0).then_some(d.bulge_min),
                    d.bulge_smooth,
                )
                .sqrt(),
                _ => 1.0,
            };
            times(&mut pose_mat, scale, 1.0, scale);
        }
        // Finally, multiply the x and z scaling by the radius of the curve too.
        if d.flag & CONSTRAINT_SPLINEIK_NO_CURVERAD == 0 {
            times(&mut pose_mat, radius, 1.0, radius);
        }
        // Blend the scaling of the matrix according to the influence.
        let blend = |a: Float3, b: Float3| {
            let mut out = a;
            for (o, b) in out.iter_mut().zip(b) {
                *o += (b - *o) * enforce;
            }
            out
        };
        let (from, to) = (base_pose_mat.0, pose_mat.0);
        let pose_mat = Float3x3([blend(from[0], to[0]), blend(from[1], to[1]), blend(from[2], to[2])]);

        // Step 5: the head of the bone.
        if d.flag & CONSTRAINT_SPLINEIK_NO_ROOT != 0 {
            // When the 'no-root' option is affected, the chain can retain the shape but be moved elsewhere.
            pose_head = orig_head;
        } else if self.enforce < 1.0 {
            // When the influence is too low: blend the positions for the root bone, stay attached for the others.
            pose_head =
                if index + 1 < tree.chain.len() { orig_head } else { interp_v3(orig_head, pose_head, self.enforce) };
        }

        // Finally, store the new transform, and the change for the rest of the chain.
        let orig_tail = state.locrot_offset.transform_direction(pchan.pose_tail);
        pchan.pose_mat = pose_mat.to_4x4().with_location(pose_head);
        pchan.pose_head = pose_head;
        let y = pchan.pose_mat.0[1];
        let tail = blenlib::math_vector::mul_v3_fl([y[0], y[1], y[2]], bone_length);
        pchan.pose_tail = blenlib::add_v3(pose_head, tail);
        state.locrot_offset = state.locrot_offset.with_location(sub_v3(pchan.pose_tail, orig_tail));
    }
}

/// `splineik_execute_tree`: the chains that have a channel as their root.
fn splineik_execute_trees(objects: &mut EvalObjects<'_>, actions: &Actions, ptr: Ptr, root: usize) {
    let trees = objects.get_mut(ptr).and_then(|o| o.pose.as_mut()?.siktrees.remove(&root)).unwrap_or_default();
    for tree in trees {
        // Firstly, calculate the bone matrix the standard way, since this is needed for roll control.
        for &c in tree.chain.iter().rev() {
            where_is_bone(objects, actions, ptr, c);
        }
        // The pose is taken out of the object while the rest is read.
        let Some(mut pose) = objects.get_mut(ptr).and_then(|o| o.pose.take()) else { return };
        splineik_solve(objects, ptr, &mut pose, &tree);
        if let Some(ob) = objects.get_mut(ptr) {
            ob.pose = Some(pose);
        }
    }
}

fn splineik_solve(objects: &EvalObjects<'_>, ptr: Ptr, pose: &mut Pose, tree: &SplineIkTree) -> Option<()> {
    let ob = objects.get(ptr)?;
    let arm = ob.armature.as_ref()?;
    let con = pose.at(tree.con.0).constraints.get(tree.con.1)?.clone();
    let ConstraintData::SplineIk(d) = &con.data else { return None };
    let target = objects.get(d.dna.tar)?;
    let path = target.curve.as_ref()?.path.as_ref()?;
    let source = SplineIkSource { ob, target, path, d: &d.dna, points: &d.points, enforce: con.enforce };
    // `splineik_evaluate_init`: the scale of the bones for the length of the curve.
    let fit = d.dna.yScaleMode == CONSTRAINT_SPLINEIK_YS_FIT_CURVE || tree.totlength == 0.0;
    let mut state = SplineIkState {
        curve_position: 0.0,
        curve_scale: if fit { 1.0 } else { tree.totlength / path.length() },
        locrot_offset: Float4x4::IDENTITY,
        prev_tail_loc: [0.0; 3],
        prev_tail_radius: 1.0,
        prev_tail_seg: 0,
    };
    // Walk over each bone in the chain from the root.
    for (i, &c) in tree.chain.iter().enumerate().rev() {
        source.evaluate_bone(pose, tree, i, arm.bone(c).length, &mut state);
    }
    Some(())
}

/// `BKE_pose_where_is_bone`: the pose matrix of a bone from its parent, its own transform and its
/// constraints.
pub fn where_is_bone(objects: &mut EvalObjects<'_>, actions: &Actions, ptr: Ptr, i: usize) {
    let Some(ob) = objects.get_mut(ptr) else { return };
    let (Some(arm), Some(pose)) = (ob.armature.as_deref(), ob.pose.as_mut()) else { return };
    pose.where_is_bone_without_constraints(arm, i, true);
    if !pose.at(i).constraints.is_empty() {
        let before = pose.at(i).pose_mat.location();
        let connected = arm.bone(i).flag & BONE_CONNECTED != 0;
        // The constraints store something at their first use.
        let mut constraints = std::mem::take(&mut pose.at_mut(i).constraints);
        let Some(ob) = objects.get(ptr) else { return };
        let mut cob = ConstraintOb::new(objects, actions, ob, Some(i));
        cob.solve(&mut constraints);
        let solved = cob.finish();
        let Some(pose) = objects.get_mut(ptr).and_then(|o| o.pose.as_mut()) else { return };
        let c = pose.at_mut(i);
        c.constraints = constraints;
        // Prevent constraints breaking a chain.
        c.pose_mat = if connected { solved.matrix.with_location(before) } else { solved.matrix };
        c.constinv = solved.constinv;
    }
    if let Some(ob) = objects.get_mut(ptr)
        && let (Some(arm), Some(pose)) = (ob.armature.as_deref(), ob.pose.as_mut())
    {
        pose.where_is_bone_ends(arm, i);
    }
}

/// `BKE_pose_eval_init`.
pub fn pose_eval_init(objects: &mut EvalObjects<'_>, ptr: Ptr) {
    let Some(ob) = objects.get_mut(ptr) else { return };
    ob.world_to_object = inverted(&ob.object_to_world);
    if let (Some(arm), Some(pose)) = (ob.armature.as_deref(), ob.pose.as_mut()) {
        pose_clear(pose, arm);
    }
}

/// The part of `BKE_pose_eval_init` that is about the pose.
pub(crate) fn pose_clear(pose: &mut Pose, arm: &Armature) {
    pose.siktrees.clear();
    pose.iktrees.clear();
    for (c, bone) in pose.channels.iter_mut().zip(&arm.bones) {
        c.flag &= !(POSE_DONE | POSE_CHAIN | POSE_IKTREE | POSE_IKSPLINE);
        if bone.segments() <= 1 {
            c.bbone = None;
        }
    }
}

/// The pose is shown as it is at rest (`ARM_RESTPOS`).
fn is_at_rest(ob: &EvalObject<'_>) -> bool {
    ob.armature.as_ref().is_none_or(|a| a.flag & ARM_RESTPOS != 0)
}

/// `BKE_pose_eval_init_ik`.
pub fn pose_eval_init_ik(objects: &mut EvalObjects<'_>, ptr: Ptr) {
    let Some(ob) = objects.get(ptr) else { return };
    // The types of the targets; the pose is written to.
    let of_pose = ob.pose.iter().flat_map(|p| &p.channels).flat_map(|c| &c.constraints);
    let targets = of_pose.flat_map(Constraint::targets).map(|t| t.tar);
    let kinds: Vec<(Ptr, i16)> = targets.filter_map(|p| Some((p, objects.get(p)?.kind))).collect();
    if let Some(ob) = objects.get_mut(ptr)
        && let (Some(arm), Some(pose)) = (ob.armature.as_deref(), ob.pose.as_mut())
    {
        pose_init_ik(pose, arm, |p| kinds.iter().find(|(t, _)| *t == p).map(|(_, kind)| *kind));
    }
}

/// The same for a pose alone; `kind` gives the type of an object.
pub(crate) fn pose_init_ik(pose: &mut Pose, arm: &Armature, kind: impl Fn(Ptr) -> Option<i16>) {
    if arm.flag & ARM_RESTPOS != 0 {
        return;
    }
    let has = |flag: u8| -> Vec<usize> {
        pose.channels.iter().enumerate().filter(|(_, c)| c.constflag & flag != 0).map(|(i, _)| i).collect()
    };
    let (chains, splines) = (has(PCHAN_HAS_IK), has(PCHAN_HAS_SPLINEIK));
    if !chains.is_empty() {
        ikplugin::initialize_trees(pose, |p| kind(p) == Some(OB_ARMATURE));
    }
    for i in splines {
        splineik_init_tree(pose, arm, |p| kind(p) == Some(OB_CURVES_LEGACY), i);
    }
}

/// `BKE_pose_eval_bone`: a bone without constraints that isn't the root of a chain, or any at rest.
pub fn pose_bone_without_constraints(pose: &mut Pose, arm: &Armature, i: usize) {
    let c = pose.at_mut(i);
    if arm.flag & ARM_RESTPOS != 0 {
        let bone = arm.bone(i);
        (c.pose_mat, c.pose_head, c.pose_tail) = (bone.arm_mat, bone.arm_head, bone.arm_tail);
    } else if c.flag & (POSE_IKTREE | POSE_IKSPLINE | POSE_DONE) == 0 {
        pose.where_is_bone_without_constraints(arm, i, true);
        pose.where_is_bone_ends(arm, i);
    }
}

/// `BKE_pose_eval_bone` and `BKE_pose_constraints_evaluate`: a bone that isn't the root of a chain.
pub fn pose_eval_bone(objects: &mut EvalObjects<'_>, actions: &Actions, ptr: Ptr, i: usize) {
    let Some(ob) = objects.get_mut(ptr) else { return };
    let at_rest = is_at_rest(ob);
    let (Some(arm), Some(pose)) = (ob.armature.as_deref(), ob.pose.as_mut()) else { return };
    let c = pose.at_mut(i);
    if at_rest {
        let bone = arm.bone(i);
        (c.pose_mat, c.pose_head, c.pose_tail) = (bone.arm_mat, bone.arm_head, bone.arm_tail);
    } else if c.flag & (POSE_IKTREE | POSE_IKSPLINE | POSE_DONE) == 0 {
        where_is_bone(objects, actions, ptr, i);
    }
}

/// `BKE_pose_iktree_evaluate`.
pub fn pose_iktree_evaluate(objects: &mut EvalObjects<'_>, actions: &Actions, ptr: Ptr, root: usize) {
    if objects.get(ptr).is_some_and(|ob| !is_at_rest(ob)) {
        ikplugin::execute_trees(objects, actions, ptr, root);
    }
}

/// `BKE_pose_splineik_evaluate`.
pub fn pose_splineik_evaluate(objects: &mut EvalObjects<'_>, actions: &Actions, ptr: Ptr, root: usize) {
    if objects.get(ptr).is_some_and(|ob| !is_at_rest(ob)) {
        splineik_execute_trees(objects, actions, ptr, root);
    }
}

/// `BKE_pose_bone_done`: the change from rest to pose, for deforming.
pub fn pose_bone_done(objects: &mut EvalObjects<'_>, ptr: Ptr, i: usize) {
    let Some(ob) = objects.get_mut(ptr) else { return };
    let (Some(arm), Some(pose)) = (ob.armature.as_deref(), ob.pose.as_mut()) else { return };
    pose_bone_finish(arm, i, pose.at_mut(i));
}

/// The same for a channel.
pub(crate) fn pose_bone_finish(arm: &Armature, i: usize, c: &mut PoseChannel) {
    let bone = arm.bone(i);
    c.chan_mat = c.pose_mat.mul(&inverted(&bone.arm_mat));
    if bone.flag & BONE_NO_DEFORM == 0 {
        c.deform_dual_quat = mat4_to_dquat(&bone.arm_mat, &c.chan_mat);
    }
}

/// `BKE_pose_eval_bbone_segments`.
pub fn pose_eval_bbone_segments(objects: &mut EvalObjects<'_>, ptr: Ptr, i: usize) {
    let Some(ob) = objects.get_mut(ptr) else { return };
    let (Some(arm), Some(pose)) = (ob.armature.as_deref(), ob.pose.as_mut()) else { return };
    if arm.bone(i).segments() > 1 {
        pose.bbone_segments_compute(arm, i);
    }
}

/// `BKE_pose_where_is`: a whole pose, the bones in their order. Targets in other objects, and bones
/// further down, are read as they are.
pub fn pose_where_is(objects: &mut EvalObjects<'_>, actions: &Actions, ptr: Ptr) {
    pose_eval_init(objects, ptr);
    pose_eval_init_ik(objects, ptr);
    let count = objects.get(ptr).and_then(|o| o.pose.as_ref()).map_or(0, |p| p.channels.len());
    for i in 0..count {
        let flag = objects.get(ptr).and_then(|o| o.pose.as_ref()).map_or(0, |p| p.at(i).flag);
        if flag & POSE_IKTREE != 0 {
            pose_iktree_evaluate(objects, actions, ptr, i);
        } else if flag & POSE_IKSPLINE != 0 {
            pose_splineik_evaluate(objects, actions, ptr, i);
        } else {
            pose_eval_bone(objects, actions, ptr, i);
        }
    }
    (0..count).for_each(|i| pose_bone_done(objects, ptr, i));
    (0..count).for_each(|i| pose_eval_bbone_segments(objects, ptr, i));
}
