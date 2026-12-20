// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from intern/iksolver/intern/IK_QJacobian.cpp (v5.3.1). `InvertDLS` and goals of
// second rank (`SubTask`) are not here: the original never asks for them.

//! The Jacobian: how each turn of each joint moves the goals, and its inverse: which turns bring the
//! goals nearer, with damping where the chain is nearly straight (selectively damped least squares).

use crate::math::{Vector3, dot, norm};
use blenlib::eigen_svd::{MatrixX, Svd, jacobi_svd};
use std::f64::consts::FRAC_PI_4;

#[derive(Clone, Debug, Default)]
pub struct Jacobian {
    dof: usize,
    task_size: usize,
    jacobian: MatrixX,
    beta: Vec<f64>,
    d_theta: Vec<f64>,
    d_norm_weight: Vec<f64>,
    svd: Svd,
    weight: Vec<f64>,
    weight_sqrt: Vec<f64>,
}

fn put(v: &mut [f64], i: usize, x: f64) {
    if let Some(to) = v.get_mut(i) {
        *to = x;
    }
}

fn at(v: &[f64], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(0.0)
}

/// The parts of a column that belong to one goal each.
fn by_goal(v: &[f64]) -> impl Iterator<Item = Vector3> {
    v.as_chunks::<3>().0.iter().copied()
}

impl Jacobian {
    /// `ArmMatrices`.
    #[must_use]
    pub fn new(dof: usize, task_size: usize) -> Jacobian {
        Jacobian {
            dof,
            task_size,
            jacobian: MatrixX::zeros(task_size, dof),
            beta: vec![0.0; task_size],
            d_theta: vec![0.0; dof],
            d_norm_weight: vec![0.0; dof],
            svd: Svd::default(),
            weight: vec![1.0; dof],
            weight_sqrt: vec![1.0; dof],
        }
    }

    /// `SetDoFWeight`.
    pub fn set_dof_weight(&mut self, dof: usize, weight: f64) {
        put(&mut self.weight, dof, weight);
        put(&mut self.weight_sqrt, dof, weight.sqrt());
    }

    /// `SetBetas`: how far a goal is away.
    pub fn set_betas(&mut self, id: usize, v: Vector3) {
        v.iter().enumerate().for_each(|(i, x)| put(&mut self.beta, id + i, *x));
    }

    /// `SetDerivatives`: how a goal moves with one turn.
    pub fn set_derivatives(&mut self, id: usize, dof_id: usize, v: Vector3, norm_weight: f64) {
        let weight = at(&self.weight_sqrt, dof_id);
        v.iter().enumerate().for_each(|(i, x)| self.jacobian.set(id + i, dof_id, x * weight));
        put(&mut self.d_norm_weight, dof_id, norm_weight);
    }

    /// `Invert`; false when there is no answer (the original stops then).
    #[must_use]
    pub fn invert(&mut self) -> bool {
        let svd = if self.task_size >= self.dof {
            jacobi_svd(&self.jacobian)
        } else {
            jacobi_svd(&self.jacobian.transposed()).map(|s| Svd { u: s.v, singular_values: s.singular_values, v: s.u })
        };
        let Some(svd) = svd else { return false };
        self.svd = svd;
        self.invert_sdls();
        true
    }

    /// `InvertSDLS`: "Selectively Damped Least Squares for Inverse Kinematics", Samuel R. Buss and
    /// Jin-Su Kim.
    fn invert_sdls(&mut self) {
        const MAX_ANGLE_CHANGE: f64 = FRAC_PI_4;
        const EPSILON: f64 = 1e-10;
        let norms: Vec<f64> = (0..self.dof).map(|i| by_goal(self.jacobian.col(i)).map(norm).sum()).collect();
        self.d_theta.fill(0.0);
        for (i, w) in self.svd.singular_values.iter().enumerate() {
            if *w <= EPSILON {
                continue;
            }
            let w_inv = 1.0 / w;
            // Alpha: the part of the goals along this vector.
            let u = self.svd.u.col(i);
            let mut alpha = 0.0;
            for (u, b) in by_goal(u).zip(by_goal(&self.beta)) {
                alpha += u[0] * b[0];
                alpha += u[1] * b[1];
                alpha += u[2] * b[2];
            }
            alpha *= w_inv;
            let n: f64 = by_goal(u).map(|u| dot(u, u).sqrt()).sum();
            // M: how far the goals would move by the single turns.
            let (mut m, mut max_dtheta) = (0.0, 0.0f64);
            let v = self.svd.v.col(i);
            for ((v, norm), weight_sqrt) in v.iter().zip(&norms).zip(&self.weight_sqrt) {
                m += v.abs() * norm;
                max_dtheta = max_dtheta.max((v * alpha).abs() * weight_sqrt);
            }
            m *= w_inv;
            let gamma = if n < m { MAX_ANGLE_CHANGE * (n / m) } else { MAX_ANGLE_CHANGE };
            let damp = if gamma < max_dtheta { gamma / max_dtheta } else { 1.0 };
            for ((d, v), weight) in self.d_theta.iter_mut().zip(v).zip(&self.weight) {
                // Slightly less than the whole, so that it doesn't swing around the goal.
                *d += 0.80 * (damp / weight).min(1.0) * (v * alpha);
            }
        }
        // Scale back where a joint turns too much.
        let mut max_angle = 0.0f64;
        for (d, weight) in self.d_theta.iter_mut().zip(&self.weight) {
            *d *= weight;
            max_angle = max_angle.max(d.abs());
        }
        if max_angle > MAX_ANGLE_CHANGE {
            let damp = MAX_ANGLE_CHANGE / (MAX_ANGLE_CHANGE + max_angle);
            self.d_theta.iter_mut().for_each(|d| *d *= damp);
        }
    }

    /// `AngleUpdate`.
    #[must_use]
    pub fn angle_update(&self, dof_id: usize) -> f64 {
        at(&self.d_theta, dof_id)
    }

    /// `AngleUpdateNorm`.
    #[must_use]
    pub fn angle_update_norm(&self) -> f64 {
        self.d_theta.iter().zip(&self.d_norm_weight).fold(0.0, |m, (d, w)| m.max((d * w).abs()))
    }

    /// `Lock`: one turn is done; the others do the rest.
    pub fn lock(&mut self, dof_id: usize, delta: f64) {
        for (b, j) in self.beta.iter_mut().zip(self.jacobian.col_mut(dof_id)) {
            *b -= *j * delta;
            *j = 0.0;
        }
        put(&mut self.d_theta, dof_id, 0.0);
    }
}
