// SPDX-FileCopyrightText: 2015 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from intern/eigen/intern/linear_solver.cc (v5.3.1): the sparse linear solver of `eigen_capi.h`, with
// [`crate::sparse_lu`] in the place of Eigen's `SparseLU`. Not ported: `EIG_linear_solver_print_matrix` (debugging).

//! Sparse linear systems, square or least squares (normal equations), of up to four right-hand sides, with
//! variables that can be locked to known values.

use crate::sparse_lu::{SparseLu, SparseMatrix};

/// `~0`, the index of a locked variable.
const LOCKED: usize = usize::MAX;

/// `LinearSolver::Coeff`.
#[derive(Clone, Copy, Debug, Default)]
struct Coeff {
    index: usize,
    value: f64,
}

/// `LinearSolver::Variable`.
#[derive(Clone, Debug, Default)]
struct Variable {
    value: [f64; 4],
    locked: bool,
    index: usize,
    a: Vec<Coeff>,
}

/// `LinearSolver::State`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    VariablesConstruct,
    MatrixConstruct,
    MatrixSolved,
}

/// `LinearSolver`.
#[derive(Clone, Debug)]
pub struct LinearSolver {
    state: State,
    n: usize,
    m: usize,
    triplets: Vec<(usize, usize, f64)>,
    matrix: SparseMatrix,
    b: Vec<Vec<f64>>,
    x: Vec<Vec<f64>>,
    sparse_lu: Option<SparseLu>,
    variable: Vec<Variable>,
    num_rows: usize,
    num_rhs: usize,
    least_squares: bool,
}

// The indices are the caller's, as in the original, which asserts them: one outside the sizes panics.
#[allow(clippy::indexing_slicing)]
impl LinearSolver {
    fn with(num_rows: usize, num_variables: usize, num_rhs: usize, least_squares: bool) -> Self {
        assert!(num_variables > 0 && num_rhs <= 4);
        Self {
            state: State::VariablesConstruct,
            n: 0,
            m: 0,
            triplets: Vec::new(),
            matrix: SparseMatrix::default(),
            b: Vec::new(),
            x: Vec::new(),
            sparse_lu: None,
            variable: vec![Variable::default(); num_variables],
            num_rows,
            num_rhs,
            least_squares,
        }
    }

    /// `EIG_linear_solver_new`: a square system (`num_rows` 0 or `num_columns`).
    #[must_use]
    pub fn new(num_rows: usize, num_columns: usize, num_right_hand_sides: usize) -> Self {
        Self::with(num_rows, num_columns, num_right_hand_sides, false)
    }

    /// `EIG_linear_least_squares_solver_new`: `num_rows` equations, solved through `Mᵀ M x = Mᵀ b`.
    #[must_use]
    pub fn new_least_squares(num_rows: usize, num_columns: usize, num_right_hand_sides: usize) -> Self {
        Self::with(num_rows, num_columns, num_right_hand_sides, true)
    }

    /// `EIG_linear_solver_variable_set`.
    pub fn variable_set(&mut self, rhs: usize, index: usize, value: f64) {
        self.variable[index].value[rhs] = value;
    }

    /// `EIG_linear_solver_variable_get`.
    #[must_use]
    pub fn variable_get(&self, rhs: usize, index: usize) -> f64 {
        self.variable[index].value[rhs]
    }

    /// `EIG_linear_solver_variable_lock`: only while no matrix element was added.
    pub fn variable_lock(&mut self, index: usize) {
        if !self.variable[index].locked {
            debug_assert!(self.state == State::VariablesConstruct);
            self.variable[index].locked = true;
        }
    }

    /// `EIG_linear_solver_variable_unlock`.
    pub fn variable_unlock(&mut self, index: usize) {
        if self.variable[index].locked {
            debug_assert!(self.state == State::VariablesConstruct);
            self.variable[index].locked = false;
        }
    }

    /// `linear_solver_variables_to_vector`.
    fn variables_to_vector(&mut self) {
        for v in self.variable.iter().filter(|v| !v.locked) {
            for (x, &value) in self.x.iter_mut().zip(&v.value) {
                x[v.index] = value;
            }
        }
    }

    /// `linear_solver_vector_to_variables`.
    fn vector_to_variables(&mut self) {
        let num_rhs = self.num_rhs;
        for v in self.variable.iter_mut().filter(|v| !v.locked) {
            for (j, x) in self.x.iter().enumerate().take(num_rhs) {
                v.value[j] = x[v.index];
            }
        }
    }

    /// `linear_solver_ensure_matrix_construct`: the transition to matrix construction, if necessary.
    fn ensure_matrix_construct(&mut self) {
        if self.state != State::VariablesConstruct {
            return;
        }
        let mut n = 0;
        for v in &mut self.variable {
            if v.locked {
                v.index = LOCKED;
            } else {
                v.index = n;
                n += 1;
            }
        }
        let m = if self.num_rows == 0 { n } else { self.num_rows };
        self.m = m;
        self.n = n;
        debug_assert!(self.least_squares || m == n);
        // Reserve a reasonable estimate.
        self.triplets.clear();
        self.triplets.reserve(m.max(n) * 3);
        self.b = vec![vec![0.0; m]; self.num_rhs];
        self.x = vec![vec![0.0; n]; self.num_rhs];
        self.variables_to_vector();
        self.state = State::MatrixConstruct;
    }

    /// `EIG_linear_solver_matrix_add`: adds `value` at `row`, `col`. Ignored once solved.
    pub fn matrix_add(&mut self, row: usize, col: usize, value: f64) {
        if self.state == State::MatrixSolved {
            return;
        }
        self.ensure_matrix_construct();
        if !self.least_squares && self.variable[row].locked {
            // Nothing.
        } else if self.variable[col].locked {
            let index = if self.least_squares { row } else { self.variable[row].index };
            self.variable[col].a.push(Coeff { index, value });
        } else {
            let row = if self.least_squares { row } else { self.variable[row].index };
            let col = self.variable[col].index;
            // Direct insert into the matrix is too slow, so use triplets.
            self.triplets.push((row, col, value));
        }
    }

    /// `EIG_linear_solver_right_hand_side_add`.
    pub fn right_hand_side_add(&mut self, rhs: usize, index: usize, value: f64) {
        self.ensure_matrix_construct();
        if self.least_squares {
            self.b[rhs][index] += value;
        } else if !self.variable[index].locked {
            let index = self.variable[index].index;
            self.b[rhs][index] += value;
        }
    }

    /// `EIG_linear_solver_solve`: factorizes on the first call, then solves for each right-hand side; `false`
    /// where the factorization or a solve fails (the variables keep their values then).
    pub fn solve(&mut self) -> bool {
        // Nothing to solve, perhaps all variables were locked.
        if self.m == 0 || self.n == 0 {
            return true;
        }
        let mut result = true;
        debug_assert!(self.state != State::VariablesConstruct);
        if self.state == State::MatrixConstruct {
            // Create the matrix from the triplets.
            self.matrix = SparseMatrix::from_triplets(self.m, self.n, &self.triplets);
            self.triplets = Vec::new();
            // Create the least squares matrix (`MtM`), factorize it or the matrix itself.
            let factorized = if self.least_squares {
                SparseLu::compute(&self.matrix.transpose_times_self())
            } else {
                SparseLu::compute(&self.matrix)
            };
            result = factorized.is_ok();
            self.sparse_lu = factorized.ok();
            self.state = State::MatrixSolved;
        }
        if result {
            match &self.sparse_lu {
                Some(lu) => {
                    // Solve for each right-hand side.
                    for rhs in 0..self.num_rhs {
                        // Modify for locked variables.
                        let b = &mut self.b[rhs];
                        for variable in self.variable.iter().filter(|v| v.locked) {
                            for a in &variable.a {
                                b[a.index] -= a.value * variable.value[rhs];
                            }
                        }
                        let b = &self.b[rhs];
                        self.x[rhs] =
                            if self.least_squares { lu.solve(&self.matrix.transpose_times(b)) } else { lu.solve(b) };
                    }
                }
                // Solving again after a failed factorization: Eigen's `info()` still says so.
                None => result = false,
            }
            if result {
                self.vector_to_variables();
            }
        }
        // Clear for the next solve.
        for b in &mut self.b {
            b.iter_mut().for_each(|v| *v = 0.0);
        }
        result
    }
}

#[cfg(test)]
#[allow(clippy::indexing_slicing, clippy::needless_range_loop, clippy::unwrap_used)]
mod tests {
    use super::*;

    /// Dense Gaussian elimination with partial pivoting, for comparison.
    fn dense_solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Vec<f64> {
        let n = b.len();
        for k in 0..n {
            let p = (k..n).max_by(|&i, &j| a[i][k].abs().total_cmp(&a[j][k].abs())).unwrap();
            a.swap(k, p);
            b.swap(k, p);
            for i in k + 1..n {
                let f = a[i][k] / a[k][k];
                for j in k..n {
                    a[i][j] -= f * a[k][j];
                }
                b[i] -= f * b[k];
            }
        }
        let mut x = vec![0.0; n];
        for k in (0..n).rev() {
            let s: f64 = (k + 1..n).map(|j| a[k][j] * x[j]).sum();
            x[k] = (b[k] - s) / a[k][k];
        }
        x
    }

    fn lcg(seed: &mut u64) -> f64 {
        *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((*seed >> 11) as f64 / (1u64 << 53) as f64) * 2.0 - 1.0
    }

    /// A sparse square system that needs row exchanges, against dense elimination.
    #[test]
    fn square_system_with_pivoting() {
        let n = 40;
        let mut seed = 7;
        let mut dense = vec![vec![0.0; n]; n];
        let mut solver = LinearSolver::new(0, n, 2);
        for i in 0..n {
            for j in [i, (i * 7 + 3) % n, (i * 13 + 5) % n] {
                // Small diagonals, so the pivots are taken off it.
                let v = if i == j { 0.01 * lcg(&mut seed) } else { lcg(&mut seed) };
                dense[i][j] += v;
                solver.matrix_add(i, j, v);
            }
        }
        let b: Vec<f64> = (0..n).map(|_| lcg(&mut seed)).collect();
        for (i, &v) in b.iter().enumerate() {
            solver.right_hand_side_add(0, i, v);
            solver.right_hand_side_add(1, i, 2.0 * v);
        }
        assert!(solver.solve());
        let expected = dense_solve(dense, b);
        let worst = (0..n).map(|i| (solver.variable_get(0, i) - expected[i]).abs()).fold(0.0, f64::max);
        let worst2 = (0..n).map(|i| (solver.variable_get(1, i) - 2.0 * expected[i]).abs()).fold(0.0, f64::max);
        println!("square system: worst difference {worst:e}, {worst2:e}");
        assert!(worst < 1e-9 && worst2 < 1e-9);
    }

    /// Least squares with a locked variable: `x0 = 1` locked, `x1 - x0 = 1`, `x2 - x1 = 1`, `x2 = 3` gives
    /// the normal equations `[[2, -1], [-1, 2]] [x1, x2] = [1, 4]`: `x1 = 2`, `x2 = 3`.
    #[test]
    fn least_squares_with_locked_variable() {
        let mut solver = LinearSolver::new_least_squares(3, 3, 1);
        solver.variable_set(0, 0, 1.0);
        solver.variable_lock(0);
        let rows: [&[(usize, f64)]; 3] = [&[(1, 1.0), (0, -1.0)], &[(2, 1.0), (1, -1.0)], &[(2, 1.0)]];
        for (r, row) in rows.iter().enumerate() {
            for &(c, v) in *row {
                solver.matrix_add(r, c, v);
            }
        }
        for (r, v) in [1.0, 1.0, 3.0].into_iter().enumerate() {
            solver.right_hand_side_add(0, r, v);
        }
        assert!(solver.solve());
        let got = [solver.variable_get(0, 0), solver.variable_get(0, 1), solver.variable_get(0, 2)];
        assert!(
            (got[0] - 1.0).abs() < 1e-12 && (got[1] - 2.0).abs() < 1e-12 && (got[2] - 3.0).abs() < 1e-12,
            "{got:?}"
        );
        // A second solve keeps the factorization; the right-hand side was cleared.
        for (r, v) in [2.0, 2.0, 5.0].into_iter().enumerate() {
            solver.right_hand_side_add(0, r, v);
        }
        assert!(solver.solve());
        // x1 - 1 = 2, x2 - x1 = 2, x2 = 5: [[2, -1], [-1, 2]] [x1, x2] = [1, 7] gives 3, 5.
        assert!((solver.variable_get(0, 1) - 3.0).abs() < 1e-12 && (solver.variable_get(0, 2) - 5.0).abs() < 1e-12);
    }

    /// A grid's Laplacian as least squares, the edge locked (the shape of the smoothing modifiers' systems):
    /// every equation holds, and the time for a 120 by 120 grid is printed.
    #[test]
    fn grid_laplacian_least_squares() {
        let w = 120;
        let at = |x: usize, y: usize| y * w + x;
        let mut solver = LinearSolver::new_least_squares(w * w, w * w, 1);
        for y in 0..w {
            for x in 0..w {
                if x == 0 || y == 0 || x == w - 1 || y == w - 1 {
                    solver.variable_set(0, at(x, y), (x * x + y) as f64 / w as f64);
                    solver.variable_lock(at(x, y));
                }
            }
        }
        let start = std::time::Instant::now();
        // Equations for the inner points only: the rows of the edge stay empty.
        for y in 1..w - 1 {
            for x in 1..w - 1 {
                let row = at(x, y);
                solver.matrix_add(row, row, 1.0);
                let neighbours = [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)];
                let inside: Vec<usize> =
                    neighbours.iter().filter(|&&(a, b)| a < w && b < w).map(|&(a, b)| at(a, b)).collect();
                for &n in &inside {
                    solver.matrix_add(row, n, -1.0 / inside.len() as f64);
                }
            }
        }
        assert!(solver.solve());
        println!("grid {w} x {w}: solved in {:?}", start.elapsed());
        // The inner points are the averages of their neighbours.
        let mut worst = 0.0f64;
        for y in 1..w - 1 {
            for x in 1..w - 1 {
                let v = |a, b| solver.variable_get(0, at(a, b));
                let avg = (v(x - 1, y) + v(x + 1, y) + v(x, y - 1) + v(x, y + 1)) / 4.0;
                worst = worst.max((v(x, y) - avg).abs());
            }
        }
        println!("grid: worst equation {worst:e}");
        assert!(worst < 1e-9);
    }

    /// A column with nothing to pivot on fails, and the variables keep their values; nothing to solve is true.
    #[test]
    fn singular_and_empty() {
        let mut solver = LinearSolver::new(0, 2, 1);
        solver.variable_set(0, 1, 9.0);
        solver.matrix_add(0, 0, 1.0);
        solver.matrix_add(1, 0, 1.0);
        solver.right_hand_side_add(0, 0, 1.0);
        assert!(!solver.solve());
        assert!((solver.variable_get(0, 1) - 9.0).abs() < f64::EPSILON);
        let mut all_locked = LinearSolver::new(0, 1, 1);
        all_locked.variable_lock(0);
        all_locked.matrix_add(0, 0, 1.0);
        assert!(all_locked.solve());
    }
}
