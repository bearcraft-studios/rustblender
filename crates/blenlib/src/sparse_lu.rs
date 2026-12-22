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
// The column order is Eigen's `analyzePattern`: `COLAMDOrdering` (crate::colamd), then the postorder of the column
// elimination tree (Eigen/src/SparseCore/SparseColEtree.h, after SuperLU's sp_coletree.c, its notice below).
// The factorization by supernodes is in sparse_lu/supernodal.rs; the one here, a column at a time, is kept beside it.
//
// SparseColEtree.h: "This file is the modified version of sp_coletree.c file in SuperLU", -- SuperLU routine (version
// 3.1) -- Univ. of California Berkeley, Xerox Palo Alto Research Center, and Lawrence Berkeley National Lab.,
// August 1, 2008. Copyright (c) 1994 by Xerox Corporation. All rights reserved. THIS MATERIAL IS PROVIDED AS IS, WITH
// ABSOLUTELY NO WARRANTY EXPRESSED OR IMPLIED. ANY USE IS AT YOUR OWN RISK. Permission is hereby granted to use or copy
// this program for any purpose, provided the above notices are retained on all copies. Permission to modify the code
// and to distribute modified code is granted, provided the above notices are retained, and a notice that the code
// was modified is included with the above copyright notice. (Changed here: Rust, `perm` always the column order.)

//! A sparse LU factorization with partial pivoting, for square matrices in compressed columns.

mod supernodal;
pub use supernodal::SparseLu;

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

/// `SparseLU::analyzePattern`'s column permutation: the COLAMD order, then its columns renumbered by the postorder of
/// the column elimination tree of the permuted matrix (`m_perm_c = post_perm * m_perm_c`). `col_order[k]` is the
/// original column taken at step `k`. With it the elimination tree in the same numbering (`m_etree`), the roots'
/// parent being the number of columns.
#[allow(clippy::indexing_slicing)]
fn column_order(a: &SparseMatrix) -> (Vec<usize>, Vec<usize>) {
    let n = a.ncols;
    // `COLAMDOrdering`; where it fails (never for a valid matrix) the columns stay in their own order, as for an empty
    // permutation in Eigen.
    let ordered = match crate::colamd::colamd_ordering(a.nrows, n, &a.cols, &a.rows) {
        Some(order) if order.len() == n => order,
        _ => {
            let natural: Vec<usize> = (0..n).collect();
            let parent = column_etree(a, &natural);
            return (natural, parent);
        }
    };
    let parent = column_etree(a, &ordered);
    let post = tree_postorder(n, &parent);
    // Column at colamd position `i` moves to position `post[i]`.
    let mut col_order = vec![0usize; n];
    for (i, &col) in ordered.iter().enumerate() {
        col_order[post[i]] = col;
    }
    let mut etree = vec![n; n];
    for (i, &dad) in parent.iter().enumerate() {
        etree[post[i]] = post[dad];
    }
    (col_order, etree)
}

/// `internal::etree_find`: the root of the set holding `i`, with path halving.
#[allow(clippy::indexing_slicing)]
fn etree_find(mut i: usize, pp: &mut [usize]) -> usize {
    let mut p = pp[i];
    let mut gp = pp[p];
    while gp != p {
        pp[i] = gp;
        i = gp;
        p = pp[i];
        gp = pp[p];
    }
    p
}

/// `internal::coletree` of the matrix with its columns taken in `order`: the column elimination tree, `parent[c]` of
/// the roots being `n`.
#[allow(clippy::indexing_slicing)]
fn column_etree(a: &SparseMatrix, order: &[usize]) -> Vec<usize> {
    let nc = a.ncols;
    let m = a.nrows;
    let diag_size = nc.min(m);
    let mut root = vec![0usize; nc];
    let mut pp = vec![0usize; nc];
    let mut parent = vec![0usize; nc];
    // The first column in each row's pattern.
    let mut first_row_elt: Vec<usize> = (0..m).map(|i| if i < diag_size { i } else { nc }).collect();
    for (col, &pcol) in order.iter().enumerate() {
        for (row, _) in a.column(pcol) {
            first_row_elt[row] = first_row_elt[row].min(col);
        }
    }
    // Liu's algorithm for the symmetric case, (firstRowElt[r], c) in place of an edge (r, c) of A: each row clique of
    // A'A is a star centered at its first vertex, which has the same fill.
    for (col, &pcol) in order.iter().enumerate() {
        let mut found_diag = col >= m;
        pp[col] = col;
        let mut cset = col;
        root[cset] = col;
        parent[col] = nc;
        // The diagonal is treated even where it isn't in the matrix: the loop runs once more then.
        let mut rows = a.rows[a.cols[pcol]..a.cols[pcol + 1]].iter().copied();
        let mut extra_done = false;
        loop {
            let i = match rows.next() {
                Some(i) => i,
                None if !found_diag && !extra_done => {
                    extra_done = true;
                    col
                }
                None => break,
            };
            if i == col {
                found_diag = true;
            }
            let row = first_row_elt[i];
            if row >= col {
                continue;
            }
            // A sequence of interleaved find and union.
            let rset = etree_find(row, &mut pp);
            let rroot = root[rset];
            if rroot != col {
                parent[rroot] = col;
                pp[cset] = rset;
                cset = rset;
                root[cset] = col;
            }
        }
    }
    parent
}

/// `internal::treePostorder` with `nr_etdfs`: the postorder number of each node of the tree `parent` (roots have the
/// parent `n`), a depth first search without recursion from the dummy root `n`.
#[allow(clippy::indexing_slicing)]
fn tree_postorder(n: usize, parent: &[usize]) -> Vec<usize> {
    const NO_KID: usize = usize::MAX;
    let mut first_kid = vec![NO_KID; n + 1];
    let mut next_kid = vec![0usize; n + 1];
    let mut post = vec![0usize; n + 1];
    // The children's lists, in ascending order.
    for v in (0..n).rev() {
        let dad = parent[v];
        next_kid[v] = first_kid[dad];
        first_kid[dad] = v;
    }
    let mut postnum = 0;
    let mut current = n;
    while postnum != n {
        let first = first_kid[current];
        if first == NO_KID {
            // No kid for the current node: number it, then look for the next kid, going back to the parents.
            post[current] = postnum;
            postnum += 1;
            let mut next = next_kid[current];
            while next == NO_KID {
                current = parent[current];
                post[current] = postnum;
                postnum += 1;
                next = next_kid[current];
            }
            if postnum == n + 1 {
                break;
            }
            current = next;
        } else {
            current = first;
        }
    }
    post
}

/// `P_r A P_c = L U` with `L` of unit diagonal, eliminated a column at a time: the pivots and the order of
/// [`SparseLu`] without its supernodes. Kept to compare with (results to rounding, times).
#[derive(Clone, Debug)]
pub struct SimplicialLu {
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
impl SimplicialLu {
    /// `SparseLU::compute`: analyses and factorizes `a`.
    ///
    /// # Errors
    /// [`Info`] where Eigen's `info()` isn't `Success`.
    pub fn compute(a: &SparseMatrix) -> Result<Self, Info> {
        if a.nrows != a.ncols {
            return Err(Info::InvalidInput);
        }
        Self::compute_in_order(a, column_order(a).0)
    }

    /// [`Self::compute`] with the columns taken in `col_order` (`col_order[k]` the column of step `k`).
    fn compute_in_order(a: &SparseMatrix, col_order: Vec<usize>) -> Result<Self, Info> {
        let n = a.ncols;
        if col_order.len() != n {
            return Err(Info::InvalidInput);
        }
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

    /// The original column taken at each step of the elimination: Eigen's `colsPermutation()` inverted.
    #[must_use]
    pub fn column_order(&self) -> &[usize] {
        &self.col_order
    }

    /// The bytes the factors take.
    #[must_use]
    pub fn memory_bytes(&self) -> usize {
        let entries: usize = self.l.iter().chain(&self.u).map(Vec::capacity).sum();
        entries * std::mem::size_of::<(usize, f64)>()
            + (self.l.len() + self.u.len()) * std::mem::size_of::<Vec<(usize, f64)>>()
            + (self.col_order.len() + self.row_step.len() + self.step_row.len() + self.pivots.len()) * 8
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colamd::colamd_ordering_counted;
    use std::time::Instant;

    /// The normal equations of the 120 x 120 grid of `linear_solver`'s grid test (the edge locked, so only the inner
    /// 118 x 118 columns): COLAMD's order must give less fill than the columns' own order. Prints the fill and times of
    /// both (`--nocapture`); before COLAMD the solver test took 2.1 s with the natural order.
    #[test]
    fn grid_fill_colamd_against_natural() {
        let w = 120;
        let inner = w - 2;
        let at = |x: usize, y: usize| (y - 1) * inner + (x - 1);
        let mut t = Vec::new();
        for y in 1..w - 1 {
            for x in 1..w - 1 {
                let row = at(x, y);
                t.push((row, row, 1.0));
                for (a, b) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                    if (1..w - 1).contains(&a) && (1..w - 1).contains(&b) {
                        t.push((row, at(a, b), -0.25));
                    }
                }
            }
        }
        let n = inner * inner;
        let a = SparseMatrix::from_triplets(n, n, &t).transpose_times_self();
        let fill =
            |lu: &SimplicialLu| lu.l.iter().map(Vec::len).sum::<usize>() + lu.u.iter().map(Vec::len).sum::<usize>();
        let start = Instant::now();
        let natural = SimplicialLu::compute_in_order(&a, (0..n).collect()).unwrap();
        let natural_time = start.elapsed();
        let start = Instant::now();
        let colamd = SimplicialLu::compute(&a).unwrap();
        let colamd_time = start.elapsed();
        let off_diagonal = |lu: &SimplicialLu| (0..n).filter(|&k| lu.step_row[k] != lu.col_order[k]).count();
        println!(
            "grid {inner} x {inner} normal equations: natural order fill {} in {natural_time:?} ({} pivots off the \
             diagonal), COLAMD fill {} in {colamd_time:?} ({} off)",
            fill(&natural),
            off_diagonal(&natural),
            fill(&colamd),
            off_diagonal(&colamd)
        );
        assert!(fill(&colamd) < fill(&natural));
    }

    /// One case of the fixture: the matrix (as triplets, `lsq` for `M'M`), the right-hand side, and what Eigen
    /// (commit 8a1083e9, `SparseLU` with `COLAMDOrdering<int>`) answered.
    struct Case {
        name: String,
        rows: usize,
        cols: usize,
        lsq: bool,
        triplets: Vec<(usize, usize, f64)>,
        b: Vec<f64>,
        ok: bool,
        colamd: Vec<usize>,
        perm: Vec<usize>,
        x: Vec<f64>,
    }

    fn numbers<T: std::str::FromStr>(line: &str, tag: &str) -> Vec<T> {
        line.strip_prefix(tag)
            .map(|rest| rest.split_whitespace().filter_map(|w| w.parse().ok()).collect())
            .unwrap_or_default()
    }

    fn cases() -> Vec<Case> {
        let text = include_str!("../tests/data/eigen_sparse_lu.txt");
        let mut out = Vec::new();
        let mut lines = text.lines();
        while let Some(head) = lines.next() {
            let w: Vec<&str> = head.split_whitespace().collect();
            assert_eq!(w.first(), Some(&"case"), "fixture line {head}");
            let (rows, cols) = (w[2].parse().unwrap(), w[3].parse().unwrap());
            let flat: Vec<f64> = numbers(lines.next().unwrap(), "A ");
            let triplets = flat.chunks(3).map(|t| (t[0] as usize, t[1] as usize, t[2])).collect();
            let b = numbers(lines.next().unwrap(), "b ");
            let ok = lines.next().unwrap().trim_end() == "ok 1";
            let colamd = numbers(lines.next().unwrap(), "colamd");
            let perm = numbers(lines.next().unwrap(), "perm");
            let x = numbers(lines.next().unwrap(), "x");
            out.push(Case { name: w[1].to_string(), rows, cols, lsq: w[4] == "1", triplets, b, ok, colamd, perm, x });
        }
        out
    }

    /// `perm.indices()` of a column order (`order[position] = column`): `indices[column] = position`.
    fn indices(order: &[usize]) -> Vec<usize> {
        let mut inverse = vec![0; order.len()];
        for (position, &column) in order.iter().enumerate() {
            inverse[column] = position;
        }
        inverse
    }

    /// COLAMD's order, the postordered order of `SparseLU::analyzePattern` and the solutions equal Eigen's on seven
    /// matrices (random with and without diagonals, grids' normal equations, one dense enough to need garbage
    /// collections).
    #[test]
    fn column_order_and_solution_equal_eigens() {
        let mut worst = 0.0f64;
        for case in cases() {
            let m = SparseMatrix::from_triplets(case.rows, case.cols, &case.triplets);
            let a = if case.lsq { m.transpose_times_self() } else { m.clone() };
            let (order, garbage) = colamd_ordering_counted(a.nrows, a.ncols, &a.cols, &a.rows).unwrap();
            assert_eq!(indices(&order), case.colamd, "COLAMD of {}", case.name);
            let lu = SparseLu::compute(&a);
            assert_eq!(lu.is_ok(), case.ok, "{}", case.name);
            let Ok(lu) = lu else { continue };
            assert_eq!(indices(lu.column_order()), case.perm, "column order of {}", case.name);
            let x = if case.lsq { lu.solve(&m.transpose_times(&case.b)) } else { lu.solve(&case.b) };
            assert_eq!(x.len(), case.x.len());
            let scale = case.x.iter().fold(1.0f64, |s, v| s.max(v.abs()));
            let diff = x.iter().zip(&case.x).fold(0.0f64, |s, (a, b)| s.max((a - b).abs())) / scale;
            println!("{}: {} columns, {garbage} garbage collections, solution differs by {diff:e}", case.name, a.ncols);
            worst = worst.max(diff);
            // The elimination a column at a time gives the same to rounding.
            let old = SimplicialLu::compute(&a).unwrap();
            assert_eq!(old.column_order(), lu.column_order());
            let y = if case.lsq { old.solve(&m.transpose_times(&case.b)) } else { old.solve(&case.b) };
            worst = worst.max(x.iter().zip(&y).fold(0.0f64, |s, (a, b)| s.max((a - b).abs())) / scale);
        }
        assert!(worst < 1e-9, "worst {worst:e}");
    }

    /// The matrices of the second fixture, made by rule (the oracle has the same rules): the size, the triplets and
    /// the right-hand side. Grids of two and three dimensions, one with a weak diagonal (pivots off it), a full
    /// matrix (supernodes of the largest size) and a band.
    fn generated(kind: &str, n: usize) -> (usize, Vec<(usize, usize, f64)>, Vec<f64>) {
        let mut t = Vec::new();
        let size = match kind {
            "grid3" | "weak3" => n * n * n,
            "grid2" => n * n,
            _ => n,
        };
        for r in 0..size {
            match kind {
                "grid3" | "weak3" => {
                    let weak = kind == "weak3";
                    let (x, y, z) = (r % n, r / n % n, r / (n * n));
                    t.push((r, r, if weak { 0.5 + (r % 4) as f64 * 0.125 } else { 6.0 + (r % 5) as f64 * 0.125 }));
                    let mut nb = |c: usize| {
                        let v = if weak {
                            1.0 + ((r * 3 + c) % 5) as f64 * 0.25
                        } else {
                            -1.0 - ((r + c) % 3) as f64 * 0.0625
                        };
                        t.push((r, c, v));
                    };
                    if x > 0 {
                        nb(r - 1);
                    }
                    if x + 1 < n {
                        nb(r + 1);
                    }
                    if y > 0 {
                        nb(r - n);
                    }
                    if y + 1 < n {
                        nb(r + n);
                    }
                    if z > 0 {
                        nb(r - n * n);
                    }
                    if z + 1 < n {
                        nb(r + n * n);
                    }
                }
                "grid2" => {
                    let (x, y) = (r % n, r / n);
                    t.push((r, r, 4.0 + (r % 7) as f64 * 0.125));
                    let mut nb = |c: usize| t.push((r, c, -1.0 - ((r + 2 * c) % 3) as f64 * 0.0625));
                    if x > 0 {
                        nb(r - 1);
                    }
                    if x + 1 < n {
                        nb(r + 1);
                    }
                    if y > 0 {
                        nb(r - n);
                    }
                    if y + 1 < n {
                        nb(r + n);
                    }
                }
                "dense" => {
                    for j in 0..n {
                        let d = if r == j { 20.0 } else { 0.0 };
                        t.push((r, j, ((r * 7 + j * 13) % 17) as f64 / 8.0 - 1.0 + d));
                    }
                }
                _ => {
                    for j in r.saturating_sub(24)..(r + 25).min(n) {
                        let d = if r == j { 9.0 } else { 0.0 };
                        t.push((r, j, ((r * 5 + j * 3) % 11) as f64 / 4.0 - 1.25 + d));
                    }
                }
            }
        }
        let b = (0..size).map(|i| ((i * 37) % 101) as f64 / 16.0 - 3.0).collect();
        (size, t, b)
    }

    /// The supernodes are Eigen's (the numbers of values of `L` and `U`) and the solutions are Eigen's to the bit, on
    /// matrices made by rule: `tests/data/eigen_sparse_lu_gen.txt` has, per case, kind, size, success, `nnzL()`,
    /// `nnzU()` and the bits of the solution (Eigen 8a1083e9 built with MSVC for x86-64, no fused multiply-add).
    /// Eigen's own bits depend on the processor core it starts on: it sizes its blocks by the core's first data
    /// cache, and at 32 KiB cuts a triangular solve of 128 rows at 120, which sums the last 8 rows otherwise (283 of
    /// these 2,843 values differ then in the last bits). The fixture and [`SparseLu`] are those of a larger cache.
    #[test]
    fn solutions_equal_eigens_to_the_bit() {
        let text = include_str!("../tests/data/eigen_sparse_lu_gen.txt");
        let mut lines = text.lines();
        let (mut values, mut not_same) = (0usize, 0usize);
        while let Some(head) = lines.next() {
            let w: Vec<&str> = head.split_whitespace().collect();
            assert_eq!(w.first(), Some(&"case"), "fixture line {head}");
            let (kind, n): (&str, usize) = (w[1], w[2].parse().unwrap());
            let bits = lines.next().unwrap().split_whitespace().skip(1);
            let expected: Vec<f64> = bits.map(|h| f64::from_bits(u64::from_str_radix(h, 16).unwrap())).collect();
            let (size, t, b) = generated(kind, n);
            let a = SparseMatrix::from_triplets(size, size, &t);
            let lu = SparseLu::compute(&a);
            assert_eq!(lu.is_ok(), w[3] == "1", "{kind} {n}");
            let Ok(lu) = lu else { continue };
            let nonzeros: (usize, usize) = (w[4].parse().unwrap(), w[5].parse().unwrap());
            assert_eq!(lu.nonzeros(), nonzeros, "the values of L and of U of {kind} {n}");
            let x = lu.solve(&b);
            assert_eq!(x.len(), expected.len());
            let differ = x.iter().zip(&expected).filter(|(a, b)| a.to_bits() != b.to_bits()).count();
            let scale = expected.iter().fold(1.0f64, |s, v| s.max(v.abs()));
            let diff = x.iter().zip(&expected).fold(0.0f64, |s, (a, b)| s.max((a - b).abs())) / scale;
            println!(
                "{kind} {n}: {size} unknowns, {differ} values not Eigen's to the bit, largest difference {diff:e}"
            );
            assert!(diff < 1e-9, "{kind} {n}: {diff:e}");
            values += x.len();
            not_same += differ;
        }
        println!("{not_same} of {values} values not to the bit");
        assert_eq!(not_same, 0);
    }

    /// The times of a factorization and of a solve by supernodes and a column at a time, with the factors' sizes:
    /// `cargo test --release -p rustblender-blenlib --lib times_of_sizes -- --ignored --nocapture`.
    #[test]
    #[ignore = "a measurement"]
    fn times_of_sizes() {
        let cases = [
            ("grid2", 10),
            ("grid2", 30),
            ("grid2", 100),
            ("grid2", 300),
            ("grid3", 6),
            ("grid3", 12),
            ("grid3", 20),
            ("grid3", 28),
            ("grid3", 36),
            ("dense", 300),
            ("band", 4000),
        ];
        for (kind, n) in cases {
            let (size, t, b) = generated(kind, n);
            let a = SparseMatrix::from_triplets(size, size, &t);
            let repeats = (1_000_000 / t.len()).clamp(1, 2000);
            let runs = if size > 20_000 { 1 } else { 3 };
            let best = |run: &mut dyn FnMut()| {
                let one = |_| {
                    let start = Instant::now();
                    for _ in 0..repeats {
                        run();
                    }
                    start.elapsed().as_secs_f64() / repeats as f64
                };
                (0..runs).map(one).fold(f64::MAX, f64::min)
            };
            let new = SparseLu::compute(&a).unwrap();
            let new_factor = best(&mut || drop(std::hint::black_box(SparseLu::compute(&a))));
            let new_solve = best(&mut || drop(std::hint::black_box(new.solve(&b))));
            let (nnz_l, nnz_u) = new.nonzeros();
            println!(
                "time {kind} {n}: {size} unknowns; factorize {new_factor:.6} s, solve {new_solve:.6} s; factors {} \
                 bytes; L {nnz_l} U {nnz_u}",
                new.memory_bytes()
            );
            // A column at a time takes over a quarter of an hour at 46,656 unknowns.
            if size > 30_000 {
                continue;
            }
            let old = SimplicialLu::compute(&a).unwrap();
            let old_factor = best(&mut || drop(std::hint::black_box(SimplicialLu::compute(&a))));
            let old_solve = best(&mut || drop(std::hint::black_box(old.solve(&b))));
            let (x, y) = (new.solve(&b), old.solve(&b));
            let scale = x.iter().fold(1.0f64, |s, v| s.max(v.abs()));
            let diff = x.iter().zip(&y).fold(0.0f64, |s, (a, b)| s.max((a - b).abs())) / scale;
            println!(
                "time {kind} {n}, a column at a time: factorize {old_factor:.6} s, solve {old_solve:.6} s; factors {} \
                 bytes; differ {diff:e}",
                old.memory_bytes()
            );
            assert!(diff < 1e-9);
        }
    }
}
