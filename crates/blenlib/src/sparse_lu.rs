// SPDX-FileCopyrightText: 2012 Désiré Nuentsa-Wakam
// SPDX-FileCopyrightText: 2012 Gael Guennebaud
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: MPL-2.0
//
// After Eigen's SparseLU (Eigen/src/SparseLU/SparseLU.h and SparseLU_pivotL.h), the factorization the original's
// linear solver uses: a left-looking LU of the columns with partial pivoting, where the diagonal element is kept
// when it is as large as the largest one of the column (Eigen's default `diagpivotthresh` of 1.0), and a column
// with nothing but zeros left fails the factorization (`NumericalIssue`). Doubles throughout.
// Not ported yet: `COLAMDOrdering` (the columns are taken in their own order here, which changes the fill and the
// rounding, not the solution beyond it) and the supernodes with their dense kernels (the same eliminations, one
// column at a time).

//! A sparse LU factorization with partial pivoting, for square matrices in compressed columns.

const NONE: usize = usize::MAX;

/// A matrix in compressed column form: column `j` has the rows `rows[cols[j]..cols[j + 1]]` (ascending) with the
/// values beside them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SparseMatrix {
    pub nrows: usize,
    pub ncols: usize,
    pub cols: Vec<usize>,
    pub rows: Vec<usize>,
    pub values: Vec<f64>,
}

// The indices are the matrices' own, in range by construction (Eigen asserts them).
#[allow(clippy::indexing_slicing)]
impl SparseMatrix {
    /// `setFromTriplets`: entries of one row and column are summed in the order given.
    ///
    /// # Panics
    /// For a row or column outside the sizes.
    #[must_use]
    pub fn from_triplets(nrows: usize, ncols: usize, triplets: &[(usize, usize, f64)]) -> Self {
        let mut cols = vec![0usize; ncols + 1];
        for &(_, c, _) in triplets {
            cols[c + 1] += 1;
        }
        for j in 0..ncols {
            cols[j + 1] += cols[j];
        }
        let mut next = cols.clone();
        let mut entries = vec![(0usize, 0.0f64); triplets.len()];
        for &(r, c, v) in triplets {
            entries[next[c]] = (r, v);
            next[c] += 1;
        }
        let mut m = Self { nrows, ncols, cols: vec![0; ncols + 1], rows: Vec::new(), values: Vec::new() };
        for j in 0..ncols {
            let column = &mut entries[cols[j]..cols[j + 1]];
            // Stable: duplicates stay in the order given.
            column.sort_by_key(|&(r, _)| r);
            for &(r, v) in column.iter() {
                if m.rows.len() > m.cols[j] && m.rows.last() == Some(&r) {
                    if let Some(last) = m.values.last_mut() {
                        *last += v;
                    }
                } else {
                    m.rows.push(r);
                    m.values.push(v);
                }
            }
            m.cols[j + 1] = m.rows.len();
        }
        m
    }

    /// The rows and values of column `j`.
    pub fn column(&self, j: usize) -> impl Iterator<Item = (usize, f64)> + '_ {
        let range = self.cols[j]..self.cols[j + 1];
        self.rows[range.clone()].iter().copied().zip(self.values[range].iter().copied())
    }

    /// `M.transpose() * M`, each entry summed over the rows in ascending order as Eigen's product does.
    #[must_use]
    pub fn transpose_times_self(&self) -> Self {
        // The rows of `self`: for row k, its columns and values (column `k` of the transpose).
        let mut row_ptr = vec![0usize; self.nrows + 1];
        for &r in &self.rows {
            row_ptr[r + 1] += 1;
        }
        for k in 0..self.nrows {
            row_ptr[k + 1] += row_ptr[k];
        }
        let mut next = row_ptr.clone();
        let mut row_entries = vec![(0usize, 0.0f64); self.rows.len()];
        for j in 0..self.ncols {
            for (r, v) in self.column(j) {
                row_entries[next[r]] = (j, v);
                next[r] += 1;
            }
        }
        let n = self.ncols;
        let mut out = Self { nrows: n, ncols: n, cols: vec![0; n + 1], rows: Vec::new(), values: Vec::new() };
        let mut work = vec![0.0f64; n];
        let mut mark = vec![NONE; n];
        let mut pattern: Vec<usize> = Vec::new();
        for j in 0..n {
            pattern.clear();
            for (k, y) in self.column(j) {
                for &(i, x) in &row_entries[row_ptr[k]..row_ptr[k + 1]] {
                    if mark[i] == j {
                        work[i] += x * y;
                    } else {
                        mark[i] = j;
                        work[i] = x * y;
                        pattern.push(i);
                    }
                }
            }
            pattern.sort_unstable();
            for &i in &pattern {
                out.rows.push(i);
                out.values.push(work[i]);
            }
            out.cols[j + 1] = out.rows.len();
        }
        out
    }

    /// `M.transpose() * b`.
    #[must_use]
    pub fn transpose_times(&self, b: &[f64]) -> Vec<f64> {
        (0..self.ncols).map(|j| self.column(j).fold(0.0, |sum, (r, v)| sum + v * b[r])).collect()
    }
}

/// Why a factorization failed (`ComputationInfo`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Info {
    /// The matrix isn't square.
    InvalidInput,
    /// Column `0` had nothing left to pivot on (Eigen returns `column + 1`).
    NumericalIssue(usize),
}

/// `SparseLU`: `P_r A P_c = L U`, with `L` of unit diagonal.
#[derive(Clone, Debug)]
pub struct SparseLu {
    n: usize,
    /// The original column taken at each step (`perm_c`).
    col_order: Vec<usize>,
    /// The step each original row was pivoted at (`perm_r`).
    row_step: Vec<usize>,
    /// The original row pivoted at each step.
    step_row: Vec<usize>,
    /// For each step, the rows below the pivot (original numbers) and their multipliers.
    l: Vec<Vec<(usize, f64)>>,
    /// For each step, the earlier steps and their values; the pivot apart.
    u: Vec<Vec<(usize, f64)>>,
    pivots: Vec<f64>,
}

// The indices are the matrices' own, in range by construction (Eigen asserts them).
#[allow(clippy::indexing_slicing)]
impl SparseLu {
    /// `SparseLU::compute`: analyses and factorizes `a`.
    ///
    /// # Errors
    /// [`Info`] where Eigen's `info()` isn't `Success`.
    pub fn compute(a: &SparseMatrix) -> Result<Self, Info> {
        if a.nrows != a.ncols {
            return Err(Info::InvalidInput);
        }
        let n = a.ncols;
        // `COLAMDOrdering` is not ported yet: the columns in their own order.
        let col_order: Vec<usize> = (0..n).collect();
        let mut lu = Self {
            n,
            col_order,
            row_step: vec![NONE; n],
            step_row: Vec::with_capacity(n),
            l: Vec::with_capacity(n),
            u: Vec::with_capacity(n),
            pivots: Vec::with_capacity(n),
        };
        let mut x = vec![0.0f64; n];
        let mut in_pattern = vec![NONE; n];
        let mut pattern: Vec<usize> = Vec::new();
        let mut visited = vec![NONE; n];
        let mut topo: Vec<usize> = Vec::new();
        let mut stack: Vec<(usize, usize)> = Vec::new();
        for k in 0..n {
            let jcol = lu.col_order[k];
            // Scatter the column (`column_dfs` and `copy_to_ucol` in Eigen, by supernodes).
            pattern.clear();
            for (r, v) in a.column(jcol) {
                if in_pattern[r] != k {
                    in_pattern[r] = k;
                    pattern.push(r);
                    x[r] = 0.0;
                }
                x[r] += v;
            }
            // The steps that reach this column, in topological order: depth first over the columns of L.
            topo.clear();
            for &r in &pattern {
                let start = lu.row_step[r];
                if start == NONE || visited[start] == k {
                    continue;
                }
                visited[start] = k;
                stack.push((start, 0));
                while let Some(top) = stack.last_mut() {
                    let (step, mut at) = *top;
                    let column = &lu.l[step];
                    let mut child = NONE;
                    while at < column.len() {
                        let next = lu.row_step[column[at].0];
                        at += 1;
                        if next != NONE && visited[next] != k {
                            visited[next] = k;
                            child = next;
                            break;
                        }
                    }
                    top.1 = at;
                    if child == NONE {
                        topo.push(step);
                        stack.pop();
                    } else {
                        stack.push((child, 0));
                    }
                }
            }
            // Eliminate with the earlier columns (`column_bmod`).
            let mut u_col: Vec<(usize, f64)> = Vec::with_capacity(topo.len());
            for &step in topo.iter().rev() {
                let row = lu.step_row[step];
                let ukj = if in_pattern[row] == k { x[row] } else { 0.0 };
                u_col.push((step, ukj));
                for &(i, lij) in &lu.l[step] {
                    if in_pattern[i] != k {
                        in_pattern[i] = k;
                        pattern.push(i);
                        x[i] = 0.0;
                    }
                    x[i] -= lij * ukj;
                }
            }
            // `pivotL`: the largest element of the rows not pivoted yet, unless the diagonal is as large.
            let diagind = jcol;
            let mut pivmax = -1.0f64;
            let mut pivrow = NONE;
            let mut diag = NONE;
            for &r in &pattern {
                if lu.row_step[r] != NONE {
                    continue;
                }
                let rtemp = x[r].abs();
                if rtemp > pivmax {
                    pivmax = rtemp;
                    pivrow = r;
                }
                if r == diagind {
                    diag = r;
                }
            }
            if pivmax <= 0.0 {
                return Err(Info::NumericalIssue(k));
            }
            let thresh = pivmax; // `diagpivotthresh` (1.0) times `pivmax`.
            if diag != NONE {
                let rtemp = x[diag].abs();
                if rtemp != 0.0 && rtemp >= thresh {
                    pivrow = diag;
                }
            }
            let pivot = x[pivrow];
            lu.row_step[pivrow] = k;
            lu.step_row.push(pivrow);
            // Scale the rest of the column by the pivot.
            let temp = 1.0 / pivot;
            let l_col: Vec<(usize, f64)> =
                pattern.iter().filter(|&&r| lu.row_step[r] == NONE).map(|&r| (r, x[r] * temp)).collect();
            lu.l.push(l_col);
            lu.u.push(u_col);
            lu.pivots.push(pivot);
        }
        Ok(lu)
    }

    /// `SparseLU::solve`: `x` with `A x = b`.
    #[must_use]
    pub fn solve(&self, b: &[f64]) -> Vec<f64> {
        let n = self.n;
        // `X = perm_r * B`.
        let mut y = vec![0.0f64; n];
        for (r, &step) in self.row_step.iter().enumerate() {
            y[step] = b[r];
        }
        // `matrixL().solveInPlace(X)`.
        for k in 0..n {
            let yk = y[k];
            for &(r, l) in &self.l[k] {
                y[self.row_step[r]] -= l * yk;
            }
        }
        // `matrixU().solveInPlace(X)`.
        for k in (0..n).rev() {
            y[k] /= self.pivots[k];
            let yk = y[k];
            for &(j, u) in &self.u[k] {
                y[j] -= u * yk;
            }
        }
        // `X = perm_c.inverse() * X`.
        let mut x = vec![0.0f64; n];
        for (k, &col) in self.col_order.iter().enumerate() {
            x[col] = y[k];
        }
        x
    }
}
