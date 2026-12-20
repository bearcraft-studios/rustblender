// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from intern/iksolver/intern/IK_QSegment.cpp (v5.3.1).

//! The parts of a chain: each has a start (in the space of its parent), a rest rotation, a joint
//! that turns or slides, and a length.

use crate::jacobian::Jacobian;
use crate::math::*;
use std::f64::consts::PI;

/// The kind of joint, with its state and limits.
#[derive(Clone, Copy, Debug)]
pub enum Joint {
    /// `IK_QNullSegment`: it doesn't move.
    Null,
    /// `IK_QSphericalSegment`: all three axes. Limits: the swing in X and Z, and the twist.
    Spherical { x: Option<[f64; 2]>, y: Option<[f64; 2]>, z: Option<[f64; 2]>, locked: Vector3, new_basis: Matrix3 },
    /// `IK_QRevoluteSegment`: one axis.
    Revolute { axis: usize, angle: f64, new_angle: f64, limit: Option<[f64; 2]> },
    /// `IK_QSwingSegment`: X and Z.
    Swing { x: Option<[f64; 2]>, z: Option<[f64; 2]>, new_basis: Matrix3 },
    /// `IK_QElbowSegment`: X or Z, and the twist.
    Elbow {
        axis: usize,
        angle: f64,
        twist: f64,
        new_angle: f64,
        new_twist: f64,
        sin_twist: f64,
        cos_twist: f64,
        limit: Option<[f64; 2]>,
        limit_twist: Option<[f64; 2]>,
    },
    /// `IK_QTranslateSegment`: slides along the axes that are set.
    Translate { enabled: [bool; 3], min: Vector3, max: Vector3, limited: [bool; 3], new_translation: Vector3 },
}

/// `IK_QSegment`. Links are indices in the list of segments.
#[derive(Clone, Debug)]
pub struct Segment {
    pub joint: Joint,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    /// The sliding part that comes after the turning one.
    pub composite: Option<usize>,
    start: Vector3,
    rest_basis: Matrix3,
    basis: Matrix3,
    translation: Vector3,
    orig_basis: Matrix3,
    orig_translation: Vector3,
    pub max_extension: f64,
    pub global_start: Vector3,
    pub global_transform: Affine3,
    pub dof_id: usize,
    locked: [bool; 3],
    weight: [f64; 3],
}

/// `Clamp` to half a turn both ways; nothing for limits the wrong way around.
fn half_turn(lmin: f64, lmax: f64) -> Option<[f64; 2]> {
    (lmin <= lmax).then(|| [lmin.clamp(-PI, PI), lmax.clamp(-PI, PI)])
}

/// The limits of a swing, as the sines of half the angles.
fn swing_limit(lmin: f64, lmax: f64) -> Option<[f64; 2]> {
    half_turn(lmin, lmax).map(|[a, b]| [-(b * 0.5).sin(), -(a * 0.5).sin()])
}

/// A number put back into its limits, when it is outside.
fn outside(v: f64, limit: Option<[f64; 2]>) -> Option<f64> {
    let [min, max] = limit?;
    if v > max {
        Some(max)
    } else if v < min {
        Some(min)
    } else {
        None
    }
}

/// A swing put back into its limits: `[ax, az]`, with which of the two were outside.
fn limit_swing(ax: f64, az: f64, x: Option<[f64; 2]>, z: Option<[f64; 2]>) -> ([f64; 2], [bool; 2]) {
    if let (Some(x), Some(z)) = (x, z) {
        return match ellipse_clamp(ax, az, [x[0], z[0]], [x[1], z[1]]) {
            Some(a) => (a, [true; 2]),
            None => ([ax, az], [false; 2]),
        };
    }
    let (cx, cz) = (outside(ax, x), outside(az, z));
    ([cx.unwrap_or(ax), cz.unwrap_or(az)], [cx.is_some(), cz.is_some()])
}

/// What stops a joint: how far it can still go, and on which axes it is stopped.
pub type Stop = (Vector3, [bool; 3]);

impl Segment {
    #[must_use]
    pub fn new(joint: Joint) -> Segment {
        Segment {
            joint,
            parent: None,
            children: Vec::new(),
            composite: None,
            start: [0.0; 3],
            rest_basis: Matrix3::IDENTITY,
            basis: Matrix3::IDENTITY,
            translation: [0.0; 3],
            orig_basis: Matrix3::IDENTITY,
            orig_translation: [0.0; 3],
            max_extension: 0.0,
            global_start: [0.0; 3],
            global_transform: Affine3::IDENTITY,
            dof_id: 0,
            locked: [false; 3],
            weight: [1.0; 3],
        }
    }

    /// `NumberOfDoF`.
    #[must_use]
    pub fn dof_count(&self) -> usize {
        match &self.joint {
            Joint::Null => 0,
            Joint::Spherical { .. } => 3,
            Joint::Revolute { .. } => 1,
            Joint::Swing { .. } | Joint::Elbow { .. } => 2,
            Joint::Translate { enabled, .. } => enabled.iter().filter(|e| **e).count(),
        }
    }

    #[must_use]
    pub fn is_translational(&self) -> bool {
        matches!(self.joint, Joint::Translate { .. })
    }

    /// The axis of the space that a degree of freedom of a sliding joint is for.
    fn translate_axis(enabled: &[bool; 3], dof: usize) -> usize {
        (0..3).filter(|i| enabled.get(*i) == Some(&true)).nth(dof).unwrap_or(0)
    }

    #[must_use]
    pub fn weight(&self, dof: usize) -> f64 {
        self.weight.get(dof).copied().unwrap_or(1.0)
    }

    #[must_use]
    pub fn is_locked(&self, dof: usize) -> bool {
        self.locked.get(dof) == Some(&true)
    }

    pub fn unlock(&mut self) {
        self.locked = [false; 3];
    }

    /// `SetTransform`.
    pub fn set_transform(&mut self, start: Vector3, rest_basis: &Matrix3, basis: &Matrix3, length: f64) {
        self.max_extension = norm(start) + length;
        self.start = start;
        self.rest_basis = *rest_basis;
        self.orig_basis = *basis;
        self.set_basis(basis);
        self.translation = [0.0, length, 0.0];
        self.orig_translation = self.translation;
    }

    /// `SetBasis`: the part of a rotation that the joint can do.
    fn set_basis(&mut self, b: &Matrix3) {
        self.basis = match &mut self.joint {
            Joint::Null => Matrix3::IDENTITY,
            Joint::Spherical { .. } | Joint::Translate { .. } => *b,
            Joint::Revolute { axis, angle, .. } => {
                *angle = if *axis == 1 { twist(b) } else { euler_angle(b, *axis) };
                rotation(*angle, *axis)
            }
            Joint::Swing { .. } => without_twist(b),
            Joint::Elbow { axis, angle, twist: t, .. } => {
                *t = twist(b);
                *angle = euler_angle(b, *axis);
                rotation(*angle, *axis).mul(&rotation(*t, 1))
            }
        };
    }

    /// `SetLimit`.
    pub fn set_limit(&mut self, for_axis: usize, lmin: f64, lmax: f64) {
        match &mut self.joint {
            Joint::Null => {}
            Joint::Spherical { x, y, z, .. } => {
                let (to, limit) = match for_axis {
                    0 => (x, swing_limit(lmin, lmax)),
                    1 => (y, half_turn(lmin, lmax)),
                    _ => (z, swing_limit(lmin, lmax)),
                };
                *to = limit.or(*to);
            }
            Joint::Revolute { axis, limit, .. } => {
                if *axis == for_axis {
                    *limit = half_turn(lmin, lmax).or(*limit);
                }
            }
            Joint::Swing { x, z, .. } => match for_axis {
                0 => *x = swing_limit(lmin, lmax).or(*x),
                2 => *z = swing_limit(lmin, lmax).or(*z),
                _ => {}
            },
            Joint::Elbow { axis, limit, limit_twist, .. } => {
                if for_axis == 1 {
                    *limit_twist = half_turn(lmin, lmax).or(*limit_twist);
                } else if for_axis == *axis {
                    *limit = half_turn(lmin, lmax).or(*limit);
                }
            }
            Joint::Translate { min, max, limited, .. } => {
                if lmax < lmin {
                    return;
                }
                if let (Some(a), Some(b), Some(l)) =
                    (min.get_mut(for_axis), max.get_mut(for_axis), limited.get_mut(for_axis))
                {
                    (*a, *b, *l) = (lmin, lmax, true);
                }
            }
        }
    }

    /// `SetWeight`: a small weight is a stiff joint.
    pub fn set_weight(&mut self, for_axis: usize, weight: f64) {
        let dof = match &self.joint {
            Joint::Null => None,
            Joint::Spherical { .. } => Some(for_axis),
            Joint::Revolute { axis, .. } => (*axis == for_axis).then_some(0),
            Joint::Swing { .. } => match for_axis {
                0 => Some(0),
                2 => Some(1),
                _ => None,
            },
            Joint::Elbow { axis, .. } => {
                if for_axis == *axis {
                    Some(0)
                } else {
                    (for_axis == 1).then_some(1)
                }
            }
            Joint::Translate { enabled, .. } => {
                (0..self.dof_count()).find(|d| Self::translate_axis(enabled, *d) == for_axis)
            }
        };
        if let Some(w) = dof.and_then(|d| self.weight.get_mut(d)) {
            *w = weight;
        }
    }

    /// `Axis`: the axis of a degree of freedom in the world.
    #[must_use]
    pub fn axis(&self, dof: usize) -> Vector3 {
        let m = &self.global_transform.linear;
        match &self.joint {
            Joint::Null => [0.0; 3],
            Joint::Spherical { .. } => m.col(dof),
            Joint::Revolute { axis, .. } => m.col(*axis),
            Joint::Swing { .. } => m.col(if dof == 0 { 0 } else { 2 }),
            Joint::Elbow { axis, sin_twist, cos_twist, .. } => {
                if dof != 0 {
                    return m.col(1);
                }
                m.mul_v3(if *axis == 0 { [*cos_twist, 0.0, *sin_twist] } else { [-sin_twist, 0.0, *cos_twist] })
            }
            Joint::Translate { enabled, .. } => m.col(Self::translate_axis(enabled, dof)),
        }
    }

    /// `UpdateAngle`: the next state, with what stops it.
    pub fn update_angle(&mut self, jacobian: &Jacobian) -> Option<Stop> {
        let update = |dof: usize| jacobian.angle_update(self.dof_id + dof);
        let locked = self.locked;
        let basis = self.basis;
        match &mut self.joint {
            Joint::Null => None,
            Joint::Spherical { x, y, z, locked: held, new_basis } => {
                if locked == [true; 3] {
                    return None;
                }
                let turn = rotation_from_vector([update(0), update(1), update(2)]);
                *new_basis = turn.map_or(basis, |m| basis.mul(&m));
                if x.is_none() && y.is_none() && z.is_none() {
                    return None;
                }
                let mut a = spherical_range_parameters(new_basis);
                for ((a, held), locked) in a.iter_mut().zip(*held).zip(locked) {
                    if locked {
                        *a = held;
                    }
                }
                let clamped_y = outside(a[1], *y);
                let ay = clamped_y.unwrap_or(a[1]);
                let ([ax, az], [cx, cz]) = limit_swing(a[0], a[2], *x, *z);
                let clamp = [cx, clamped_y.is_some(), cz];
                if clamp == [false; 3] {
                    if locked != [false; 3] {
                        *new_basis = swing(ax, az).mul(&rotation(ay, 1));
                    }
                    return None;
                }
                *new_basis = swing(ax, az).mul(&rotation(ay, 1));
                let delta = matrix_to_axis_angle(&basis.transposed().mul(new_basis));
                if !(locked[0] || locked[2]) && (cx || cz) {
                    (held[0], held[2]) = (ax, az);
                }
                if !locked[1] && clamp[1] {
                    held[1] = ay;
                }
                Some((delta, clamp))
            }
            Joint::Revolute { angle, new_angle, limit, .. } => {
                if locked[0] {
                    return None;
                }
                *new_angle = *angle + update(0);
                let delta = outside(*new_angle, *limit)? - *angle;
                *new_angle = *angle + delta;
                Some(([delta, 0.0, 0.0], [true, false, false]))
            }
            Joint::Swing { x, z, new_basis } => {
                if locked[0] && locked[1] {
                    return None;
                }
                let turn = rotation_from_vector([update(0), 0.0, update(1)]);
                *new_basis = turn.map_or(basis, |m| without_twist(&basis.mul(&m)));
                if x.is_none() && z.is_none() {
                    return None;
                }
                let a = spherical_range_parameters(new_basis);
                // With one limit only, the other number isn't looked at: the original leaves both
                // at zero then and compares that.
                let (ax, az) = if x.is_some() && z.is_some() { (a[0], a[2]) } else { (0.0, 0.0) };
                let ([ax, az], clamp) = limit_swing(ax, az, *x, *z);
                if clamp == [false; 2] {
                    return None;
                }
                *new_basis = swing(ax, az);
                let delta = matrix_to_axis_angle(&basis.transposed().mul(new_basis));
                Some(([delta[0], delta[2], 0.0], [clamp[0], clamp[1], false]))
            }
            Joint::Elbow { angle, twist, new_angle, new_twist, limit, limit_twist, .. } => {
                if locked[0] && locked[1] {
                    return None;
                }
                let (mut delta, mut clamp) = ([0.0; 3], [false; 3]);
                if !locked[0] {
                    *new_angle = *angle + update(0);
                    if let Some(a) = outside(*new_angle, *limit) {
                        (delta[0], *new_angle, clamp[0]) = (a - *angle, a, true);
                    }
                }
                if !locked[1] {
                    *new_twist = *twist + update(1);
                    if let Some(a) = outside(*new_twist, *limit_twist) {
                        (delta[1], *new_twist, clamp[1]) = (a - *twist, a, true);
                    }
                }
                (clamp != [false; 3]).then_some((delta, clamp))
            }
            Joint::Translate { enabled, min, max, limited, new_translation } => {
                let (mut delta, mut clamp) = ([0.0; 3], [false; 3]);
                let mut dof = 0;
                let axes = new_translation.iter_mut().zip(self.translation).zip(enabled).zip(limited);
                for ((((new, old), enabled), limited), (min, max)) in axes.zip(min.iter().zip(max.iter())) {
                    if !*enabled {
                        *new = old;
                        continue;
                    }
                    if locked.get(dof) == Some(&false) {
                        *new = old + update(dof);
                        if let Some(v) = outside(*new, limited.then_some([*min, *max])) {
                            *new = v;
                            if let (Some(d), Some(c)) = (delta.get_mut(dof), clamp.get_mut(dof)) {
                                (*d, *c) = (v - old, true);
                            }
                        }
                    }
                    dof += 1;
                }
                (clamp != [false; 3]).then_some((delta, clamp))
            }
        }
    }

    /// `Lock`: the joint stays at its limit; the others do the rest.
    pub fn lock(&mut self, dof: usize, jacobian: &mut Jacobian, delta: &Vector3) {
        // The two axes of a swing go together.
        let dofs: &[usize] = match &self.joint {
            Joint::Null => &[],
            Joint::Spherical { .. } if dof == 1 => &[1],
            Joint::Spherical { .. } => &[0, 2],
            Joint::Swing { .. } => &[0, 1],
            _ => std::slice::from_ref(&dof),
        };
        for &d in dofs {
            if let (Some(l), Some(delta)) = (self.locked.get_mut(d), delta.get(d)) {
                *l = true;
                jacobian.lock(self.dof_id + d, *delta);
            }
        }
    }

    /// `UpdateAngleApply`.
    pub fn update_angle_apply(&mut self) {
        match &mut self.joint {
            Joint::Null => {}
            Joint::Spherical { new_basis, .. } | Joint::Swing { new_basis, .. } => self.basis = *new_basis,
            Joint::Revolute { axis, angle, new_angle, .. } => {
                *angle = *new_angle;
                self.basis = rotation(*angle, *axis);
            }
            Joint::Elbow { axis, angle, twist, new_angle, new_twist, sin_twist, cos_twist, .. } => {
                (*angle, *twist) = (*new_angle, *new_twist);
                (*sin_twist, *cos_twist) = (twist.sin(), twist.cos());
                self.basis = rotation(*angle, *axis).mul(&rotation_sin_cos(*sin_twist, *cos_twist, 1));
            }
            Joint::Translate { new_translation, .. } => self.translation = *new_translation,
        }
    }

    /// `BasisChange`.
    #[must_use]
    pub fn basis_change(&self) -> Matrix3 {
        self.orig_basis.transposed().mul(&self.basis)
    }

    /// `TranslationChange`.
    #[must_use]
    pub fn translation_change(&self) -> Vector3 {
        sub(self.translation, self.orig_translation)
    }

    /// `UpdateTransform` of this segment alone.
    pub fn update_transform(&mut self, global: &Affine3) {
        self.global_start = add(global.translation, global.linear.mul_v3(self.start));
        let linear = global.linear.mul(&self.rest_basis).mul(&self.basis);
        self.global_transform =
            Affine3 { linear, translation: add(self.global_start, linear.mul_v3(self.translation)) };
    }

    /// `PrependBasis`.
    pub fn prepend_basis(&mut self, mat: &Matrix3) {
        self.basis = self.rest_basis.inverse().mul(mat).mul(&self.rest_basis).mul(&self.basis);
    }

    /// `Scale`.
    pub fn scale(&mut self, scale: f64) {
        self.start = scaled(self.start, scale);
        self.translation = scaled(self.translation, scale);
        self.orig_translation = scaled(self.orig_translation, scale);
        self.global_start = scaled(self.global_start, scale);
        self.global_transform.translation = scaled(self.global_transform.translation, scale);
        self.max_extension *= scale;
        if let Joint::Translate { min, max, new_translation, .. } = &mut self.joint {
            // As the original: only the X of the minimum and the Y of the maximum, three times each.
            for _ in 0..3 {
                min[0] *= scale;
                max[1] *= scale;
            }
            *new_translation = scaled(*new_translation, scale);
        }
    }
}
