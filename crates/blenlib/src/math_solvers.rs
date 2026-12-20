// SPDX-FileCopyrightText: 2015 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/math_solvers.cc (v5.3.1): the tridiagonal solvers
// and Newton's method in three dimensions. The eigenvalue solver is not ported yet.

//! Solvers of small systems of equations.

use crate::math_vector::len_squared_v3;
use crate::{Float3, Float3x3, len_v3, mul_v3_fl, sub_v3};

/// `BLI_tridiagonal_solve`: `a[i] x[i-1] + b[i] x[i] + c[i] x[i+1] = d[i]` (the first `a` and the
/// last `c` are ignored). All slices are as long as `d`. `None` when there is no finite solution.
#[must_use]
pub fn tridiagonal_solve(a: &[f32], b: &[f32], c: &[f32], d: &[f32]) -> Option<Vec<f32>> {
    let mut rows = a.iter().zip(b).zip(c).zip(d).map(|(((&a, &b), &c), &d)| (a, b, c, d));
    // Forward pass: the new `c` and `d` of every row.
    let (_, b0, c0, d0) = rows.next()?;
    let mut c_prev = f64::from(c0) / f64::from(b0);
    let mut d_prev = f64::from(d0) / f64::from(b0);
    let mut cd = Vec::with_capacity(d.len());
    cd.push((c_prev, d_prev));
    for (a, b, c, d) in rows {
        let denum = f64::from(b) - f64::from(a) * c_prev;
        c_prev = f64::from(c) / denum;
        d_prev = (f64::from(d) - f64::from(a) * d_prev) / denum;
        cd.push((c_prev, d_prev));
    }
    // Back pass.
    let mut x = vec![0.0f32; cd.len()];
    let mut x_prev = d_prev;
    for (i, (x, (c1, d1))) in x.iter_mut().zip(&cd).rev().enumerate() {
        if i > 0 {
            x_prev = d1 - c1 * x_prev;
        }
        *x = x_prev as f32;
    }
    x_prev.is_finite().then_some(x)
}

/// `BLI_tridiagonal_solve_cyclic`: the same, where `a[0]` is the factor of the last unknown and
/// the last `c` that of the first.
#[must_use]
pub fn tridiagonal_solve_cyclic(a: &[f32], b: &[f32], c: &[f32], d: &[f32]) -> Option<Vec<f32>> {
    match (a, b, c, d) {
        ([], ..) => return None,
        // Degenerate case not handled correctly by the generic formula.
        ([a], [b], [c], [d]) => {
            let x = d / (a + b + c);
            return x.is_finite().then(|| vec![x]);
        }
        // Degenerate case that works but can be simplified.
        ([a0, a1], _, [c0, c1], _) => return tridiagonal_solve(&[0.0, a1 + c1], b, &[a0 + c0, 0.0], d),
        _ => {}
    }
    // If not really cyclic, fall back to the simple solver.
    let (Some(&a0), Some(&cn)) = (a.first(), c.last()) else { return None };
    if a0 == 0.0 && cn == 0.0 {
        return tridiagonal_solve(a, b, c, d);
    }
    // The non-cyclic system; relies on the simple solver ignoring the two corner values.
    let mut b2 = b.to_vec();
    let mut tmp = vec![0.0f32; d.len()];
    if let Some(v) = b2.first_mut() {
        *v -= a0;
    }
    if let Some(v) = b2.last_mut() {
        *v -= cn;
    }
    if let Some(v) = tmp.first_mut() {
        *v = a0;
    }
    if let Some(v) = tmp.last_mut() {
        *v = cn;
    }
    // Solve for the partial solution and the adjustment vector.
    let tmp = tridiagonal_solve(a, &b2, c, &tmp)?;
    let mut x = tridiagonal_solve(a, &b2, c, d)?;
    let ends = |v: &[f32]| (v.first().copied().unwrap_or(0.0), v.last().copied().unwrap_or(0.0));
    let ((x0, xn), (t0, tn)) = (ends(&x), ends(&tmp));
    let coeff = (x0 + xn) / (1.0 + t0 + tn);
    for (x, t) in x.iter_mut().zip(&tmp) {
        *x -= coeff * t;
    }
    Some(x)
}

/// `BLI_newton3d_solve`: the place where a function of three numbers is zero, from a first guess.
///
/// `jacobian` gives the derivatives (by columns); `correction` may shorten a step and gives the next
/// place, or stops the search (`None`). `None` when no place was found.
pub fn newton3d_solve(
    mut delta: impl FnMut(Float3) -> Float3,
    mut jacobian: impl FnMut(Float3) -> Float3x3,
    mut correction: impl FnMut(Float3, &mut Float3, Float3) -> Option<Float3>,
    epsilon: f32,
    max_iterations: usize,
    x_init: Float3,
) -> Option<Float3> {
    let epsilon = epsilon * epsilon;
    let mut x = x_init;
    let mut fdelta = delta(x);
    let mut fdeltav = len_squared_v3(fdelta);
    let mut i = 0;
    while i == 0 || (i < max_iterations && fdeltav > epsilon) {
        // Newton's method step.
        let mut step = jacobian(x).inverted()?.mul_v3(fdelta);
        let next = sub_v3(x, step);
        let mut x_next = correction(x, &mut step, next)?;
        fdelta = delta(x_next);
        let mut next_fdeltav = len_squared_v3(fdelta);
        // Line search correction.
        while next_fdeltav > fdeltav && next_fdeltav > epsilon {
            let (g0, g1) = (fdeltav.sqrt(), next_fdeltav.sqrt());
            let g01 = -g0 / len_v3(step);
            let det = 2.0 * (g1 - g0 - g01);
            let l = if det == 0.0 { 0.1 } else { -g01 / det };
            step = mul_v3_fl(step, if l < 0.1 { 0.1 } else { l });
            x_next = sub_v3(x, step);
            fdelta = delta(x_next);
            next_fdeltav = len_squared_v3(fdelta);
        }
        x = x_next;
        fdeltav = next_fdeltav;
        i += 1;
    }
    (fdeltav <= epsilon).then_some(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newton_finds_a_root() {
        // x^2 + y = 3, y z = 2, z = 2 x - 1.
        let f = |[x, y, z]: Float3| [x * x + y - 3.0, y * z - 2.0, z - 2.0 * x + 1.0];
        let df = |[x, y, z]: Float3| Float3x3([[2.0 * x, 0.0, -2.0], [1.0, z, 0.0], [0.0, y, 1.0]]);
        let x = newton3d_solve(f, df, |_, _, next| Some(next), 1e-5, 20, [2.0, 1.0, 2.0]).unwrap();
        assert!(len_v3(f(x)) <= 1e-5, "{x:?}");
        assert!(newton3d_solve(f, df, |_, _, _| None, 1e-5, 20, [2.0, 1.0, 2.0]).is_none());
    }

    // After source/blender/blenlib/tests/BLI_math_solvers_test.cc.

    fn near(got: &[f32], want: &[f32], eps: f32) {
        assert_eq!(got.len(), want.len());
        for (g, w) in got.iter().zip(want) {
            assert!((g - w).abs() < eps, "{got:?} against {want:?}");
        }
    }

    #[test]
    fn one_row() {
        near(&tridiagonal_solve(&[1.0], &[2.0], &[3.0], &[4.0]).unwrap(), &[2.0], 1e-6);
        near(&tridiagonal_solve_cyclic(&[1.0], &[2.0], &[3.0], &[12.0]).unwrap(), &[2.0], 1e-6);
        assert!(tridiagonal_solve(&[], &[], &[], &[]).is_none());
        assert!(tridiagonal_solve(&[0.0], &[0.0], &[0.0], &[1.0]).is_none());
    }

    #[test]
    fn solutions_fit_their_equations() {
        let a = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let b = [10.0, 11.0, 12.0, 13.0, 14.0, 15.0];
        let c = [6.0, 5.0, 4.0, 3.0, 2.0, 1.0];
        let d = [1.0, -2.0, 3.0, -4.0, 5.0, -6.0];
        for n in 2..=6usize {
            let (a, b, c, d) = (&a[..n], &b[..n], &c[..n], &d[..n]);
            let x = tridiagonal_solve_cyclic(a, b, c, d).unwrap();
            let y = tridiagonal_solve(a, b, c, d).unwrap();
            for i in 0..n {
                let cyclic = a[i] * x[(i + n - 1) % n] + b[i] * x[i] + c[i] * x[(i + 1) % n];
                assert!((cyclic - d[i]).abs() < 1e-5, "cyclic, {n} rows, row {i}: {cyclic} against {}", d[i]);
                let before = if i > 0 { a[i] * y[i - 1] } else { 0.0 };
                let after = if i + 1 < n { c[i] * y[i + 1] } else { 0.0 };
                let plain = before + b[i] * y[i] + after;
                assert!((plain - d[i]).abs() < 1e-5, "plain, {n} rows, row {i}: {plain} against {}", d[i]);
            }
        }
    }
}
