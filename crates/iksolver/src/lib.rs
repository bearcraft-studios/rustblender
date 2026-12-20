// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from intern/iksolver/intern/IK_Solver.cpp, IK_QJacobianSolver.cpp and IK_QTask.cpp
// (v5.3.1). The goal for the centre of mass is not here: the original doesn't use it.

//! Inverse kinematics: the turns of the joints of a chain, or a tree of chains, that bring its ends
//! to their goals.
//!
//! The segments are added parents first, with their limits and stiffness; then the goals; then
//! [`Solver::solve`] turns the joints, and [`Solver::basis_change`] tells by how much.

mod jacobian;
mod math;
mod segment;

use jacobian::Jacobian;
use math::{Affine3, Matrix3, Vector3, add, cross, dot, fuzzy_zero, norm, normalize, safe_acos, scaled, sub};
use segment::{Joint, Segment};

/// `IK_XDOF` and the others: the ways a segment can move.
pub const XDOF: u32 = 1;
pub const YDOF: u32 = 2;
pub const ZDOF: u32 = 4;
pub const TRANS_XDOF: u32 = 8;
pub const TRANS_YDOF: u32 = 16;
pub const TRANS_ZDOF: u32 = 32;

/// `IK_STRETCH_STIFF_MIN` and `IK_STRETCH_STIFF_MAX`: the limits of a bone that can stretch.
pub const STRETCH_STIFF_MIN: f32 = 0.001;
pub const STRETCH_STIFF_MAX: f32 = 1e10;
const STRETCH_STIFF_EPS: f64 = 0.01f32 as f64;

/// `IK_SegmentAxis`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
    Z,
    TransX,
    TransY,
    TransZ,
}

impl Axis {
    fn number(self) -> (usize, bool) {
        match self {
            Axis::X => (0, false),
            Axis::Y => (1, false),
            Axis::Z => (2, false),
            Axis::TransX => (0, true),
            Axis::TransY => (1, true),
            Axis::TransZ => (2, true),
        }
    }
}

/// A segment that was added to a solver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SegmentId(usize);

/// `IK_QPositionTask` and `IK_QOrientationTask`.
#[derive(Clone, Debug)]
enum Goal {
    Position { goal: Vector3, clamp_length: f64 },
    Orientation(Matrix3),
}

/// `IK_QTask`.
#[derive(Clone, Debug)]
struct Task {
    goal: Goal,
    segment: usize,
    /// The place of its three numbers.
    id: usize,
    /// The square root of what was asked for.
    weight: f64,
}

/// The pole target: the chain is turned around the line to its goal.
#[derive(Clone, Copy, Debug)]
struct Pole {
    tip: usize,
    goal: Vector3,
    polegoal: Vector3,
    get_angle: bool,
}

/// `IK_Solver`.
#[derive(Clone, Debug)]
pub struct Solver {
    segments: Vec<Segment>,
    tasks: Vec<Task>,
    /// The segments in the order their degrees of freedom have.
    order: Vec<usize>,
    root_matrix: Affine3,
    pole: Option<Pole>,
    pole_angle: f32,
}

impl Default for Solver {
    fn default() -> Self {
        Solver {
            segments: Vec::new(),
            tasks: Vec::new(),
            order: Vec::new(),
            root_matrix: Affine3::IDENTITY,
            pole: None,
            pole_angle: 0.0,
        }
    }
}

/// `CreateMatrix` of what the rest of the program has: `m[column][row]`.
fn matrix(m: [[f32; 3]; 3]) -> Matrix3 {
    Matrix3(m.map(|c| c.map(f64::from))).transposed()
}

/// `CreateSegment`: the joint for the axes that are free.
fn create_joint(flag: u32, translate: bool) -> Option<Joint> {
    let free = [flag & XDOF != 0, flag & YDOF != 0, flag & ZDOF != 0];
    if free == [false; 3] {
        return None;
    }
    if translate {
        let zero = [0.0; 3];
        return Some(Joint::Translate {
            enabled: free,
            min: zero,
            max: zero,
            limited: [false; 3],
            new_translation: zero,
        });
    }
    let revolute = |axis| Joint::Revolute { axis, angle: 0.0, new_angle: 0.0, limit: None };
    let elbow = |axis| Joint::Elbow {
        axis,
        angle: 0.0,
        twist: 0.0,
        new_angle: 0.0,
        new_twist: 0.0,
        sin_twist: 0.0,
        cos_twist: 1.0,
        limit: None,
        limit_twist: None,
    };
    let new_basis = Matrix3::IDENTITY;
    Some(match free {
        [true, true, true] => Joint::Spherical { x: None, y: None, z: None, locked: [0.0; 3], new_basis },
        [true, false, true] => Joint::Swing { x: None, z: None, new_basis },
        [true, true, false] => elbow(0),
        [false, true, true] => elbow(2),
        [true, ..] => revolute(0),
        [_, true, _] => revolute(1),
        _ => revolute(2),
    })
}

impl Solver {
    fn at(&mut self, i: usize) -> Option<&mut Segment> {
        self.segments.get_mut(i)
    }

    /// `IK_CreateSegment` and `IK_SetParent`. `flag`: how it can move. The first one added without
    /// a parent is the root.
    pub fn add_segment(&mut self, flag: u32, parent: Option<SegmentId>) -> SegmentId {
        let (rot, trans) = (create_joint(flag, false), create_joint(flag >> 3, true));
        let id = self.segments.len();
        // A segment with a sliding part behind it has its children on that.
        let parent = parent.map(|SegmentId(p)| self.segments.get(p).and_then(|s| s.composite).unwrap_or(p));
        let (first, second) = match (rot, trans) {
            (None, None) => (Joint::Null, None),
            (None, Some(t)) => (t, None),
            (Some(r), t) => (r, t),
        };
        let mut segment = Segment::new(first);
        segment.parent = parent;
        segment.composite = second.is_some().then_some(id + 1);
        self.segments.push(segment);
        if let Some(p) = parent.and_then(|p| self.at(p)) {
            // New children come first.
            p.children.insert(0, id);
        }
        if let Some(joint) = second {
            let mut segment = Segment::new(joint);
            segment.parent = Some(id);
            self.segments.push(segment);
            if let Some(s) = self.at(id) {
                s.children.insert(0, id + 1);
            }
        }
        SegmentId(id)
    }

    /// `IK_SetTransform`: the start from the end of the parent, the rest rotation and the present
    /// one (`m[column][row]`), and the length along Y.
    pub fn set_transform(
        &mut self,
        seg: SegmentId,
        start: [f32; 3],
        rest: [[f32; 3]; 3],
        basis: [[f32; 3]; 3],
        length: f32,
    ) {
        let (start, rest, basis) = (start.map(f64::from), matrix(rest), matrix(basis));
        let length = f64::from(length);
        let composite = self.segments.get(seg.0).and_then(|s| s.composite);
        // The sliding part takes the length.
        if let Some(s) = self.at(seg.0) {
            s.set_transform(start, &rest, &basis, if composite.is_some() { 0.0 } else { length });
        }
        if let Some(s) = composite.and_then(|c| self.at(c)) {
            s.set_transform([0.0; 3], &Matrix3::IDENTITY, &Matrix3::IDENTITY, length);
        }
    }

    /// The part of a segment that an axis is for.
    fn part(&mut self, seg: SegmentId, translate: bool) -> Option<&mut Segment> {
        let s = self.segments.get(seg.0)?;
        let i = if !translate || s.is_translational() { seg.0 } else { s.composite? };
        self.at(i)
    }

    /// `IK_SetLimit`.
    pub fn set_limit(&mut self, seg: SegmentId, axis: Axis, lmin: f32, lmax: f32) {
        let (axis, translate) = axis.number();
        if let Some(s) = self.part(seg, translate) {
            s.set_limit(axis, f64::from(lmin), f64::from(lmax));
        }
    }

    /// `IK_SetStiffness`.
    pub fn set_stiffness(&mut self, seg: SegmentId, axis: Axis, stiffness: f32) {
        if stiffness < 0.0 {
            return;
        }
        let stiffness = f64::from(stiffness).min(1.0 - STRETCH_STIFF_EPS) as f32;
        let weight = f64::from(1.0 - stiffness);
        let (axis, translate) = axis.number();
        if let Some(s) = self.part(seg, translate) {
            s.set_weight(axis, weight);
        }
    }

    /// The end of a segment: of its sliding part when it has one.
    fn tip(&self, seg: SegmentId) -> usize {
        self.segments.get(seg.0).and_then(|s| s.composite).unwrap_or(seg.0)
    }

    /// The segments from one to the root.
    fn chain(&self, tip: usize) -> impl Iterator<Item = &Segment> {
        std::iter::successors(self.segments.get(tip), |s| s.parent.and_then(|p| self.segments.get(p)))
    }

    /// `IK_SolverAddGoal`: the end of a segment wants to be somewhere.
    pub fn add_goal(&mut self, tip: SegmentId, goal: [f32; 3], weight: f32) {
        let segment = self.tip(tip);
        let (mut clamp_length, mut num) = (0.0, 0);
        for s in self.chain(segment) {
            clamp_length += s.max_extension;
            num += 1;
        }
        clamp_length /= f64::from(2 * num);
        let goal = Goal::Position { goal: goal.map(f64::from), clamp_length };
        self.tasks.push(Task { goal, segment, id: 0, weight: f64::from(weight).sqrt() });
    }

    /// `IK_SolverAddGoalOrientation`: a segment wants to be turned some way.
    pub fn add_goal_orientation(&mut self, tip: SegmentId, goal: [[f32; 3]; 3], weight: f32) {
        let goal = Goal::Orientation(matrix(goal));
        self.tasks.push(Task { goal, segment: self.tip(tip), id: 0, weight: f64::from(weight).sqrt() });
    }

    /// `IK_SolverSetPoleVectorConstraint`. With `get_angle` the angle that keeps the chain as it is
    /// is found instead ([`Solver::pole_angle`]).
    pub fn set_pole(&mut self, tip: SegmentId, goal: [f32; 3], polegoal: [f32; 3], angle: f32, get_angle: bool) {
        self.pole =
            Some(Pole { tip: self.tip(tip), goal: goal.map(f64::from), polegoal: polegoal.map(f64::from), get_angle });
        self.pole_angle = if get_angle { 0.0 } else { angle };
    }

    /// `IK_SolverGetPoleAngle`.
    #[must_use]
    pub fn pole_angle(&self) -> f32 {
        self.pole_angle
    }

    /// `IK_GetBasisChange`: how a segment turned (`m[column][row]`).
    #[must_use]
    pub fn basis_change(&self, seg: SegmentId) -> [[f32; 3]; 3] {
        // A part that only slides has no rotation to tell of.
        let change = self.segments.get(seg.0).map_or(Matrix3::IDENTITY, Segment::basis_change);
        change.transposed().0.map(|c| c.map(|x| x as f32))
    }

    /// `IK_GetTranslationChange`: how much longer a segment became.
    #[must_use]
    pub fn translation_change(&self, seg: SegmentId) -> [f32; 3] {
        let i = match self.segments.get(seg.0) {
            Some(s) if !s.is_translational() => s.composite.unwrap_or(seg.0),
            _ => seg.0,
        };
        self.segments.get(i).map_or([0.0; 3], |s| s.translation_change().map(|x| x as f32))
    }

    /// The children of a segment after it, the last one added first (`AddSegmentList`).
    fn list_segments(&self) -> Vec<usize> {
        let mut order = Vec::with_capacity(self.segments.len());
        let mut stack = vec![0];
        while let Some(i) = stack.pop() {
            if let Some(s) = self.segments.get(i) {
                order.push(i);
                stack.extend(s.children.iter().rev());
            }
        }
        order
    }

    /// `IK_QJacobianSolver::Setup`.
    fn setup(&mut self) -> Option<Jacobian> {
        self.order = self.list_segments();
        let mut num_dof = 0;
        for &i in &self.order {
            if let Some(s) = self.segments.get_mut(i) {
                s.dof_id = num_dof;
                num_dof += s.dof_count();
            }
        }
        let total: f64 = self.tasks.iter().map(|t| t.weight * t.weight).sum();
        if num_dof == 0 || self.tasks.is_empty() || fuzzy_zero(total) {
            return None;
        }
        // The weights add up to one.
        let rescale = 1.0 / total;
        for (i, t) in self.tasks.iter_mut().enumerate() {
            t.id = i * 3;
            t.weight = (t.weight * t.weight * rescale).sqrt();
        }
        let mut jacobian = Jacobian::new(num_dof, self.tasks.len() * 3);
        for s in self.order.iter().filter_map(|i| self.segments.get(*i)) {
            (0..s.dof_count()).for_each(|d| jacobian.set_dof_weight(s.dof_id + d, s.weight(d)));
        }
        Some(jacobian)
    }

    /// `IK_QSegment::UpdateTransform` from the root.
    fn update_transforms(&mut self) {
        let root = self.root_matrix;
        for k in 0..self.order.len() {
            let Some(&i) = self.order.get(k) else { break };
            let parent = self.segments.get(i).and_then(|s| s.parent).and_then(|p| self.segments.get(p));
            let global = parent.map_or(root, |p| p.global_transform);
            if let Some(s) = self.at(i) {
                s.update_transform(&global);
            }
        }
    }

    /// `IK_QJacobianSolver::Scale`.
    fn scale(&mut self, scale: f64) {
        for t in &mut self.tasks {
            if let Goal::Position { goal, clamp_length } = &mut t.goal {
                *goal = scaled(*goal, scale);
                *clamp_length *= scale;
            }
        }
        self.segments.iter_mut().for_each(|s| s.scale(scale));
        self.root_matrix.translation = scaled(self.root_matrix.translation, scale);
        if let Some(p) = &mut self.pole {
            p.goal = scaled(p.goal, scale);
            p.polegoal = scaled(p.polegoal, scale);
        }
    }

    /// `IK_QJacobianSolver::ConstrainPoleVector`: turns the whole chain so that it bends towards
    /// the pole.
    fn constrain_pole_vector(&mut self) {
        let Some(mut pole) = self.pole else { return };
        // With several goals it can't be done.
        if self.tasks.iter().filter(|t| matches!(t.goal, Goal::Position { .. })).count() >= 2 {
            self.pole = None;
            return;
        }
        self.update_transforms();
        let (Some(root), Some(tip)) = (self.segments.first(), self.segments.get(pole.tip)) else { return };
        let (rootpos, rootbasis) = (root.global_start, root.global_transform.linear);
        // The direction the chain has and the one it should have, each with its up vector.
        let dir = normalize(sub(tip.global_transform.translation, rootpos));
        let (rootx, rootz) = (rootbasis.col(0), rootbasis.col(2));
        let frame = |dir: Vector3, up: Vector3| {
            let x = normalize(cross(dir, up));
            Matrix3([x, cross(x, dir), dir.map(|v| -v)])
        };
        loop {
            // In single precision, as the angle is.
            let turn = |angle: f32| (f64::from(angle.cos()), f64::from(angle.sin()));
            let (cos, sin) = turn(self.pole_angle);
            let up = add(scaled(rootx, cos), scaled(rootz, sin));
            // While the angle is found the goal isn't reached yet.
            let poledir = if pole.get_angle { dir } else { normalize(sub(pole.goal, rootpos)) };
            let poleup = normalize(sub(pole.polegoal, rootpos));
            let (mat, polemat) = (frame(dir, up), frame(poledir, poleup));
            if pole.get_angle {
                self.pole_angle = safe_acos(dot(mat.0[1], polemat.0[1])) as f32;
                let (cos, sin) = turn(self.pole_angle);
                let dt = dot(rootz, add(scaled(mat.0[1], cos), scaled(mat.0[0], sin)));
                if dt > 0.0 {
                    self.pole_angle = -self.pole_angle;
                }
                // Solve again, with the angle it has now.
                pole.get_angle = false;
                self.pole = Some(pole);
                continue;
            }
            // The original's root matrix has no location here, so that only the rotation changes.
            let turn = polemat.transposed().mul(&mat);
            self.root_matrix = Affine3 {
                linear: turn.mul(&self.root_matrix.linear),
                translation: turn.mul_v3(self.root_matrix.translation),
            };
            return;
        }
    }

    /// `ComputeJacobian` of a goal.
    fn compute_jacobian(&self, task: &Task, jacobian: &mut Jacobian) {
        let Some(tip) = self.segments.get(task.segment) else { return };
        let pos = tip.global_transform.translation;
        match &task.goal {
            Goal::Position { goal, clamp_length } => {
                let mut d_pos = sub(*goal, pos);
                let length = norm(d_pos);
                if length > *clamp_length {
                    d_pos = scaled(d_pos, clamp_length / length);
                }
                jacobian.set_betas(task.id, scaled(d_pos, task.weight));
            }
            Goal::Orientation(goal) => {
                let m = goal.mul(&tip.global_transform.linear.transposed()).transposed().0;
                let d_rot = [m[2][1] - m[1][2], m[0][2] - m[2][0], m[1][0] - m[0][1]].map(|x| -0.5 * x);
                jacobian.set_betas(task.id, scaled(d_rot, task.weight));
            }
        }
        for s in self.chain(task.segment) {
            let p = sub(s.global_start, pos);
            for i in 0..s.dof_count() {
                let axis = scaled(s.axis(i), task.weight);
                // Sliding counts more when it is asked whether anything still moves.
                let (v, norm_weight) = match (&task.goal, s.is_translational()) {
                    (Goal::Position { .. }, true) => (axis, 1e2),
                    (Goal::Position { .. }, false) => (cross(p, axis), 1.0),
                    (Goal::Orientation(_), true) => ([0.0; 3], 1e2),
                    (Goal::Orientation(_), false) => (axis, 1.0),
                };
                jacobian.set_derivatives(task.id, s.dof_id + i, v, norm_weight);
            }
        }
    }

    /// `IK_QJacobianSolver::UpdateAngles`: turns the joints, or stops one at its limit; then the
    /// rest has to be found again (true).
    fn update_angles(&mut self, jacobian: &mut Jacobian, max_norm: &mut f64) -> bool {
        let mut locked = false;
        // The joint that is stopped first.
        let mut min: Option<(f64, usize, usize, Vector3)> = None;
        for &i in &self.order {
            let Some(s) = self.segments.get_mut(i) else { continue };
            let Some((delta, clamp)) = s.update_angle(jacobian) else { continue };
            for (dof, (d, clamp)) in delta.iter().zip(clamp).enumerate().take(s.dof_count()) {
                if !clamp || s.is_locked(dof) {
                    continue;
                }
                let absdelta = d.abs();
                if absdelta < math::EPSILON {
                    s.lock(dof, jacobian, &delta);
                    locked = true;
                } else if absdelta < min.map_or(1e10, |m| m.0) {
                    min = Some((absdelta, i, dof, delta));
                }
            }
        }
        if let Some((absdelta, i, dof, delta)) = min
            && let Some(s) = self.segments.get_mut(i)
        {
            s.lock(dof, jacobian, &delta);
            locked = true;
            *max_norm = absdelta.max(*max_norm);
        }
        if !locked {
            for &i in &self.order {
                if let Some(s) = self.segments.get_mut(i) {
                    s.unlock();
                    s.update_angle_apply();
                }
            }
        }
        locked
    }

    /// `IK_Solve`: whether the goals were reached as well as they can be.
    pub fn solve(&mut self, max_iterations: usize) -> bool {
        let Some(mut jacobian) = self.setup() else { return false };
        // The chain has about the length one, so that angles and distances are comparable.
        let length: f64 = self.order.iter().filter_map(|i| self.segments.get(*i)).map(|s| s.max_extension).sum();
        let scale = (if length == 0.0 { 1.0 } else { 1.0 / length }) as f32;
        self.scale(f64::from(scale));
        self.constrain_pole_vector();
        self.update_transforms();
        let mut solved = false;
        for iteration in 0..max_iterations {
            self.update_transforms();
            for t in &self.tasks {
                self.compute_jacobian(t, &mut jacobian);
            }
            let mut max_norm = 0.0;
            loop {
                if !jacobian.invert() {
                    return false;
                }
                if !self.update_angles(&mut jacobian, &mut max_norm) {
                    break;
                }
            }
            self.segments.iter_mut().for_each(Segment::unlock);
            max_norm = jacobian.angle_update_norm().max(max_norm);
            // Nothing moves any more.
            if max_norm < 1e-3 && iteration > 10 {
                solved = true;
                break;
            }
        }
        if self.pole.is_some() {
            let basis = self.root_matrix.linear;
            if let Some(root) = self.at(0) {
                root.prepend_basis(&basis);
            }
        }
        self.scale(f64::from(1.0 / scale));
        solved
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

    /// Where the end of a chain of segments of length one is, from what the solver says.
    fn end(solver: &Solver, chain: &[SegmentId], basis: [[f32; 3]; 3]) -> [f64; 3] {
        let (mut m, mut p) = (Matrix3::IDENTITY, [0.0; 3]);
        for s in chain {
            m = m.mul(&matrix(basis)).mul(&matrix(solver.basis_change(*s)));
            p = add(p, m.mul_v3([0.0, 1.0, 0.0]));
        }
        p
    }

    /// Three segments, slightly bent.
    fn chain(solver: &mut Solver, flag: u32) -> (Vec<SegmentId>, [[f32; 3]; 3]) {
        let (s, c) = 0.1f32.sin_cos();
        let bent = [[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]];
        let mut ids = Vec::new();
        for _ in 0..3 {
            let id = solver.add_segment(flag, ids.last().copied());
            solver.set_transform(id, [0.0; 3], ONE, bent, 1.0);
            ids.push(id);
        }
        (ids, bent)
    }

    #[test]
    fn the_end_reaches_its_goal() {
        for goal in [[0.0, 2.0, 1.0], [1.0, 1.0, -1.0], [-0.5, -2.0, 0.3]] {
            let mut solver = Solver::default();
            let (ids, bent) = chain(&mut solver, XDOF | YDOF | ZDOF);
            solver.add_goal(ids[2], goal, 1.0);
            assert!(solver.solve(500));
            let e = end(&solver, &ids, bent);
            assert!(norm(sub(e, goal.map(f64::from))) < 1e-2, "{goal:?}: {e:?}");
        }
    }

    #[test]
    fn limited_joints_stay_in_their_range() {
        let mut solver = Solver::default();
        let (ids, bent) = chain(&mut solver, XDOF);
        for &id in &ids {
            solver.set_limit(id, Axis::X, 0.0, 0.5);
        }
        solver.add_goal(ids[2], [0.0, -1.0, 1.0], 1.0);
        solver.solve(500);
        for &id in &ids {
            let m = matrix(bent).mul(&matrix(solver.basis_change(id)));
            let angle = m.0[2][1].atan2(m.0[1][1]);
            assert!((-1e-6..=0.5 + 1e-6).contains(&angle), "{angle}");
        }
    }

    #[test]
    fn stretching_reaches_further() {
        let mut solver = Solver::default();
        let (ids, _) = chain(&mut solver, XDOF | YDOF | ZDOF | TRANS_YDOF);
        for &id in &ids {
            solver.set_stiffness(id, Axis::TransY, 0.5);
            solver.set_limit(id, Axis::TransY, STRETCH_STIFF_MIN, STRETCH_STIFF_MAX);
        }
        solver.add_goal(ids[2], [0.0, 6.0, 0.0], 1.0);
        solver.solve(500);
        let longer: f32 = ids.iter().map(|id| solver.translation_change(*id)[1]).sum();
        assert!((longer - 3.0).abs() < 0.05, "{longer}");
    }
}
