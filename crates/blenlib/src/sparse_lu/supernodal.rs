// SPDX-FileCopyrightText: 2012 Désiré Nuentsa-Wakam
// SPDX-FileCopyrightText: 2008-2016 Gael Guennebaud
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: MPL-2.0
//
// Ported from Eigen/src/SparseLU (commit 8a1083e9): SparseLU.h (`factorize`, `_solve_impl`, the solve of
// `SparseLUMatrixUReturnType`), SparseLU_SupernodalMatrix.h (`solveInPlace`), SparseLU_Structs.h, SparseLU_Utils.h,
// SparseLU_relax_snode.h, SparseLU_panel_dfs.h, SparseLU_panel_bmod.h, SparseLU_kernel_bmod.h, SparseLU_column_dfs.h,
// SparseLU_column_bmod.h, SparseLU_copy_to_ucol.h, SparseLU_pivotL.h and SparseLU_pruneL.h. The dense kernels at the
// end sum in the order of Eigen's own (Core/products: TriangularSolverVector.h, TriangularSolverMatrix.h,
// GeneralMatrixVector.h, GeneralMatrixMatrix.h, GeneralBlockPanelKernel.h, for doubles in packets of two without
// fused multiply-add), so that a solution comes out as Eigen's does.
// Not kept: the memory estimates of SparseLU_Memory.h (vectors grow as needed) and the padding of each column of a
// supernode to an even length. Not ported: `heap_relax_snode` (the symmetric mode, off by default), the transposed
// solves, `toSparse`, the determinants.
//
// Eigen's files are "the modified version of" SuperLU's xpanel_dfs.c, xpanel_bmod.c, xcolumn_dfs.c, xcolumn_bmod.c,
// xcopy_to_ucol.c, xpivotL.c, xpruneL.c, heap_relax_snode.c, xmemory.c and slu_xdefs.h, with its notice:
// -- SuperLU routine (versions 2.0, November 15, 1997; 3.0, October 15, 2003; 3.1, August 1, 2008; 4.1) -- Univ. of
// California Berkeley, Xerox Palo Alto Research Center, and Lawrence Berkeley National Lab.
// Copyright (c) 1994 by Xerox Corporation. All rights reserved. THIS MATERIAL IS PROVIDED AS IS, WITH ABSOLUTELY NO
// WARRANTY EXPRESSED OR IMPLIED. ANY USE IS AT YOUR OWN RISK. Permission is hereby granted to use or copy this program
// for any purpose, provided the above notices are retained on all copies. Permission to modify the code and to
// distribute modified code is granted, provided the above notices are retained, and a notice that the code was
// modified is included with the above copyright notice. (Changed here: Rust, one work structure, no padding.)

//! The supernodal factorization behind [`super::SparseLu`]: columns with the same rows below the diagonal are kept
//! as one dense block (a supernode) and eliminated with dense kernels, a panel of up to 16 columns at a time.

// The loops over indices are Eigen's, kept to be read beside it.
#![allow(clippy::needless_range_loop)]

use super::{Info, SparseMatrix};

/// `emptyIdxLU`.
const EMPTY: usize = usize::MAX;
/// `perfvalues::panel_size`: a panel has at most so many columns.
const PANEL_SIZE: usize = 16;
/// `perfvalues::relax`.
const RELAX: usize = 1;
/// `perfvalues::maxsuper`: the most columns of a supernode.
const MAXSUPER: usize = 128;

/// `SparseLU`: `P_r A P_c = L U`, with `L` of unit diagonal, in supernodes.
#[derive(Clone, Debug)]
pub struct SparseLu {
    n: usize,
    /// The original column taken at each step (`perm_c`, inverted).
    col_order: Vec<usize>,
    /// The step each original row was pivoted at (`perm_r`).
    perm_r: Vec<usize>,
    /// The number of supernodes.
    nsuper: usize,
    /// The first column of each supernode, and the end of the last.
    xsup: Vec<usize>,
    /// The values of the supernodes, column by column: each column has all the rows of its supernode, the rows of
    /// the supernode's own columns first (`U` on and above the diagonal there, `L` below).
    lusup: Vec<f64>,
    /// Where each column starts in `lusup`.
    xlusup: Vec<usize>,
    /// The rows of each supernode, as steps.
    lsub: Vec<usize>,
    /// Where the rows of a supernode start in `lsub`, at its first column.
    xlsub: Vec<usize>,
    /// `U` outside the supernodes, by columns: values, rows (steps) and where each column starts.
    ucol: Vec<f64>,
    usub: Vec<usize>,
    xusub: Vec<usize>,
}

/// What `factorize` works with: `GlobalLU_t` and the work vectors.
struct Factor<'a> {
    a: &'a SparseMatrix,
    col_order: &'a [usize],
    m: usize,
    xsup: Vec<usize>,
    supno: Vec<usize>,
    lusup: Vec<f64>,
    xlusup: Vec<usize>,
    lsub: Vec<usize>,
    xlsub: Vec<usize>,
    ucol: Vec<f64>,
    usub: Vec<usize>,
    xusub: Vec<usize>,
    perm_r: Vec<usize>,
    segrep: Vec<usize>,
    parent: Vec<usize>,
    xplore: Vec<usize>,
    xprune: Vec<usize>,
    /// For each column of the panel (`m` apart): the first nonzero of each supernode's segment, and the new rows.
    repfnz: Vec<usize>,
    panel_lsub: Vec<usize>,
    /// The three parts of Eigen's `marker`: rows seen by the panel's search, supernodes taken by the panel, rows
    /// seen by a column's search.
    marker: Vec<usize>,
    marker1: Vec<usize>,
    marker2: Vec<usize>,
    /// The columns of the panel, scattered.
    dense: Vec<f64>,
    u: Vec<f64>,
    l: Vec<f64>,
    acc: Vec<f64>,
}

// The indices are the factorization's own, in range by construction (Eigen asserts them).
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
        let (col_order, etree) = super::column_order(a);
        Self::factorize(a, col_order, &etree)
    }

    /// `SparseLU::factorize`, with the columns taken in `col_order` and `etree` their elimination tree.
    fn factorize(a: &SparseMatrix, col_order: Vec<usize>, etree: &[usize]) -> Result<Self, Info> {
        let n = a.ncols;
        let m = a.nrows;
        if col_order.len() != n || etree.len() < n {
            return Err(Info::InvalidInput);
        }
        let maxpanel = PANEL_SIZE * m;
        let mut f = Factor {
            a,
            col_order: &col_order,
            m,
            xsup: vec![0; n + 1],
            supno: vec![0; n + 1],
            lusup: Vec::with_capacity(a.rows.len() * 4),
            xlusup: vec![0; n + 1],
            lsub: vec![0; a.rows.len() + n + 1],
            xlsub: vec![0; n + 1],
            ucol: Vec::with_capacity(a.rows.len()),
            usub: Vec::with_capacity(a.rows.len()),
            xusub: vec![0; n + 1],
            perm_r: vec![EMPTY; m],
            segrep: vec![0; 2 * m + 1],
            parent: vec![0; m],
            xplore: vec![0; m],
            xprune: vec![0; n],
            repfnz: vec![EMPTY; maxpanel],
            panel_lsub: vec![EMPTY; maxpanel],
            marker: vec![EMPTY; m],
            marker1: vec![EMPTY; m],
            marker2: vec![EMPTY; m],
            dense: vec![0.0; maxpanel],
            u: Vec::new(),
            l: Vec::new(),
            acc: Vec::new(),
        };
        let relax_end = relax_snode(n, etree, RELAX);
        if n > 0 {
            f.supno[0] = EMPTY;
        }
        let mut jcol = 0;
        while jcol < n {
            // The panel ends before the next relaxed supernode.
            let mut panel_size = PANEL_SIZE;
            let mut k = jcol + 1;
            while k < (jcol + panel_size).min(n) {
                if relax_end[k] != EMPTY {
                    panel_size = k - jcol;
                    break;
                }
                k += 1;
            }
            if k == n {
                panel_size = n - jcol;
            }
            // The symbolic factorization of the panel, then its update by the supernodes before it.
            let nseg1 = f.panel_dfs(panel_size, jcol);
            f.panel_bmod(panel_size, nseg1);
            // The columns within the panel.
            for jj in jcol..jcol + panel_size {
                let off = (jj - jcol) * m;
                let mut nseg = nseg1;
                f.column_dfs(jj, &mut nseg, off);
                f.column_bmod(jj, nseg1, nseg, off, jcol);
                f.copy_to_ucol(jj, nseg, off);
                let pivrow = f.pivot_l(jj)?;
                f.prune_l(jj, pivrow, nseg, off);
                for i in 0..nseg {
                    let irep = f.segrep[i];
                    f.repfnz[off + irep] = EMPTY;
                }
            }
            jcol += panel_size;
        }
        let nsuper = if n == 0 { 0 } else { f.supno[n] + 1 };
        f.fixup_l(n, nsuper);
        f.xsup.truncate(nsuper + 1);
        let Factor { xsup, mut lusup, xlusup, lsub, xlsub, mut ucol, mut usub, xusub, perm_r, .. } = f;
        lusup.shrink_to_fit();
        ucol.shrink_to_fit();
        usub.shrink_to_fit();
        Ok(Self { n, col_order, perm_r, nsuper, xsup, lusup, xlusup, lsub, xlsub, ucol, usub, xusub })
    }

    /// The original column taken at each step of the elimination: Eigen's `colsPermutation()` inverted.
    #[must_use]
    pub fn column_order(&self) -> &[usize] {
        &self.col_order
    }

    /// The bytes the factors take.
    #[must_use]
    pub fn memory_bytes(&self) -> usize {
        let indices = self.col_order.len()
            + self.perm_r.len()
            + self.xsup.len()
            + self.xlusup.len()
            + self.lsub.len()
            + self.xlsub.len()
            + self.usub.len()
            + self.xusub.len();
        (self.lusup.len() + self.ucol.len()) * std::mem::size_of::<f64>() + indices * std::mem::size_of::<usize>()
    }

    /// The numbers of values kept for `L` and `U` (`nnzL()`, `nnzU()`; the diagonal of ones counted in `L`).
    #[must_use]
    pub fn nonzeros(&self) -> (usize, usize) {
        let (mut nnz_l, mut nnz_u) = (0, self.ucol.len());
        for k in 0..self.nsuper {
            let fsupc = self.xsup[k];
            let mut jlen = self.xlsub[fsupc + 1] - self.xlsub[fsupc];
            for j in fsupc..self.xsup[k + 1] {
                nnz_l += jlen;
                nnz_u += j - fsupc + 1;
                jlen -= 1;
            }
        }
        (nnz_l, nnz_u)
    }

    /// `SparseLU::solve`: `x` with `A x = b`.
    #[must_use]
    pub fn solve(&self, b: &[f64]) -> Vec<f64> {
        let n = self.n;
        // `X = perm_r * B`.
        let mut x = vec![0.0f64; n];
        for (&step, &v) in self.perm_r.iter().zip(b) {
            x[step] = v;
        }
        let mut work: Vec<f64> = Vec::new();
        let mut acc: Vec<f64> = Vec::new();
        // `matrixL().solveInPlace(X)`.
        for k in 0..self.nsuper {
            let fsupc = self.xsup[k];
            let istart = self.xlsub[fsupc];
            let nsupr = self.xlsub[fsupc + 1] - istart;
            let nsupc = self.xsup[k + 1] - fsupc;
            let luptr = self.xlusup[fsupc];
            let rows = &self.lsub[istart + nsupc..istart + nsupr];
            if nsupc == 1 {
                let xk = x[fsupc];
                for (&irow, &v) in rows.iter().zip(&self.lusup[luptr + 1..luptr + nsupr]) {
                    x[irow] -= xk * v;
                }
            } else {
                let lda = self.xlusup[fsupc + 1] - luptr;
                solve_unit_lower(&self.lusup[luptr..], lda, &mut x[fsupc..fsupc + nsupc], &mut acc);
                work.clear();
                work.resize(nsupr - nsupc, 0.0);
                gemv(&self.lusup[luptr + nsupc..], lda, &x[fsupc..fsupc + nsupc], &mut work, 1.0, &mut acc);
                for (&irow, &v) in rows.iter().zip(&work) {
                    x[irow] -= v;
                }
            }
        }
        // `matrixU().solveInPlace(X)`.
        for k in (0..self.nsuper).rev() {
            let fsupc = self.xsup[k];
            let nsupc = self.xsup[k + 1] - fsupc;
            let luptr = self.xlusup[fsupc];
            if nsupc == 1 {
                x[fsupc] /= self.lusup[luptr];
            } else {
                let lda = self.xlusup[fsupc + 1] - luptr;
                solve_upper(&self.lusup[luptr..], lda, &mut x[fsupc..fsupc + nsupc], &mut acc);
            }
            for jcol in fsupc..fsupc + nsupc {
                let xj = x[jcol];
                for p in self.xusub[jcol]..self.xusub[jcol + 1] {
                    x[self.usub[p]] -= xj * self.ucol[p];
                }
            }
        }
        // `X = perm_c.inverse() * X`.
        let mut out = vec![0.0f64; n];
        for (k, &col) in self.col_order.iter().enumerate() {
            out[col] = x[k];
        }
        out
    }
}

/// `relax_snode`: the last column of each relaxed supernode at its first one, [`EMPTY`] elsewhere. With `relax` 1
/// these are the leaves of the tree, each alone.
#[allow(clippy::indexing_slicing)]
fn relax_snode(n: usize, et: &[usize], relax_columns: usize) -> Vec<usize> {
    let mut relax_end = vec![EMPTY; n];
    let mut descendants = vec![0usize; n + 1];
    for j in 0..n {
        let parent = et[j];
        if parent != n {
            descendants[parent] += descendants[j] + 1;
        }
    }
    let mut j = 0;
    while j < n {
        let mut parent = et[j];
        let snode_start = j;
        while parent != n && descendants[parent] < relax_columns {
            j = parent;
            parent = et[j];
        }
        relax_end[snode_start] = j;
        j += 1;
        while j < n && descendants[j] != 0 {
            j += 1;
        }
    }
    relax_end
}

// The indices are the factorization's own, in range by construction (Eigen asserts them).
#[allow(clippy::indexing_slicing)]
impl Factor<'_> {
    /// `dfs_kernel`: the depth first search from row `krow` of column `jj` over the pruned graph of `L`, by
    /// supernodes. `panel` is the panel's first column for `panel_dfs` (new rows go to `panel_lsub`, a supernode is
    /// a segment once per panel), `None` for `column_dfs` (new rows go to `lsub`; a row that the column before didn't
    /// have ends the supernode: `jsuper` empty).
    #[allow(clippy::too_many_arguments)]
    fn dfs_kernel(
        &mut self,
        jj: usize,
        nseg: &mut usize,
        rep: usize,
        nextl: &mut usize,
        krow: usize,
        panel: Option<usize>,
        jsuper: &mut usize,
    ) {
        let kmark = self.mark(panel, krow, jj);
        let kperm = self.perm_r[krow];
        if kperm == EMPTY {
            // The row is in `L`: it goes to the structure of the column.
            self.new_row(panel, nextl, krow, kmark, jj, jsuper);
            return;
        }
        // The row is in `U`: the supernode's representative, whose first nonzero may already be known.
        let mut krep = self.xsup[self.supno[kperm] + 1] - 1;
        let myfnz = self.repfnz[rep + krep];
        if myfnz != EMPTY {
            if myfnz > kperm {
                self.repfnz[rep + krep] = kperm;
            }
            return;
        }
        self.parent[krep] = EMPTY;
        self.repfnz[rep + krep] = kperm;
        let mut xdfs = self.xlsub[krep];
        let mut maxdfs = self.xprune[krep];
        loop {
            // For each unmarked child of `krep`.
            while xdfs < maxdfs {
                let kchild = self.lsub[xdfs];
                xdfs += 1;
                let chmark = self.marked(panel, kchild);
                if chmark == jj {
                    continue;
                }
                self.mark(panel, kchild, jj);
                let chperm = self.perm_r[kchild];
                if chperm == EMPTY {
                    self.new_row(panel, nextl, kchild, chmark, jj, jsuper);
                    continue;
                }
                let chrep = self.xsup[self.supno[chperm] + 1] - 1;
                let myfnz = self.repfnz[rep + chrep];
                if myfnz != EMPTY {
                    if myfnz > chperm {
                        self.repfnz[rep + chrep] = chperm;
                    }
                } else {
                    // Go on at the representative of the child's supernode.
                    self.xplore[krep] = xdfs;
                    let oldrep = krep;
                    krep = chrep;
                    self.parent[krep] = oldrep;
                    self.repfnz[rep + krep] = chperm;
                    xdfs = self.xlsub[krep];
                    maxdfs = self.xprune[krep];
                }
            }
            // No more unexplored neighbours: `krep` goes to the segments in postorder, then back to its parent.
            let take = match panel {
                Some(jcol) => {
                    let seen = self.marker1[krep];
                    let new = seen == EMPTY || seen < jcol;
                    if new {
                        self.marker1[krep] = jj;
                    }
                    new
                }
                None => true,
            };
            if take {
                self.segrep[*nseg] = krep;
                *nseg += 1;
            }
            let kpar = self.parent[krep];
            if kpar == EMPTY {
                break;
            }
            krep = kpar;
            xdfs = self.xplore[krep];
            maxdfs = self.xprune[krep];
        }
    }

    fn marked(&self, panel: Option<usize>, row: usize) -> usize {
        if panel.is_some() { self.marker[row] } else { self.marker2[row] }
    }

    /// Marks `row` as seen by column `jj`; what it was marked with.
    fn mark(&mut self, panel: Option<usize>, row: usize, jj: usize) -> usize {
        let slot = if panel.is_some() { &mut self.marker[row] } else { &mut self.marker2[row] };
        std::mem::replace(slot, jj)
    }

    /// A row not pivoted yet joins the column's structure (with the traits' `mem_expand`).
    fn new_row(
        &mut self,
        panel: Option<usize>,
        nextl: &mut usize,
        row: usize,
        old_mark: usize,
        jj: usize,
        jsuper: &mut usize,
    ) {
        if panel.is_some() {
            self.panel_lsub[*nextl] = row;
        } else {
            if *nextl >= self.lsub.len() {
                self.lsub.resize((self.lsub.len() * 2).max(*nextl + 1), 0);
            }
            self.lsub[*nextl] = row;
            // A row the column before didn't have: the column can't join its supernode. (For column 0 "the column
            // before" is the empty index, as in Eigen's `-1`.)
            if old_mark != jj.wrapping_sub(1) {
                *jsuper = EMPTY;
            }
        }
        *nextl += 1;
    }

    /// `panel_dfs`: scatters the `w` columns from `jcol` into `dense` and finds, for all of them, the supernodes
    /// that update them (`segrep[..nseg]`, in topological order from the end) with the first nonzero of each
    /// (`repfnz`), and the rows of `L` they have so far (`panel_lsub`). The number of segments.
    fn panel_dfs(&mut self, w: usize, jcol: usize) -> usize {
        let a = self.a;
        let m = self.m;
        let mut nseg = 0;
        let mut jsuper = EMPTY;
        for jj in jcol..jcol + w {
            let off = (jj - jcol) * m;
            let mut nextl_col = off;
            let column = self.col_order[jj];
            for p in a.cols[column]..a.cols[column + 1] {
                let krow = a.rows[p];
                self.dense[off + krow] = a.values[p];
                if self.marker[krow] == jj {
                    continue;
                }
                self.dfs_kernel(jj, &mut nseg, off, &mut nextl_col, krow, Some(jcol), &mut jsuper);
            }
        }
        nseg
    }

    /// `panel_bmod`: the numeric update of the panel's columns by the supernodes before the panel, each supernode
    /// for all the columns at once (a triangular solve and a product of dense blocks).
    fn panel_bmod(&mut self, w: usize, nseg: usize) {
        let m = self.m;
        for k in (0..nseg).rev() {
            let krep = self.segrep[k];
            let fsupc = self.xsup[self.supno[krep]];
            let nsupc = krep - fsupc + 1;
            let lptr = self.xlsub[fsupc];
            let nsupr = self.xlsub[fsupc + 1] - lptr;
            let nrow = nsupr - nsupc;
            let lda = self.xlusup[fsupc + 1] - self.xlusup[fsupc];
            if nsupc < 2 {
                // A supernode of one column: its segments have one element.
                for jj in 0..w {
                    let kfnz = self.repfnz[jj * m + krep];
                    if kfnz != EMPTY {
                        self.kernel_bmod(jj * m, krep - kfnz + 1, self.xlusup[fsupc], lda, nrow, lptr, kfnz - fsupc);
                    }
                }
                continue;
            }
            // The size of the block of segments: the longest one, and the columns that have one.
            let (mut u_rows, mut u_cols) = (0, 0);
            for jj in 0..w {
                let kfnz = self.repfnz[jj * m + krep];
                if kfnz != EMPTY {
                    u_cols += 1;
                    u_rows = u_rows.max(krep - kfnz + 1);
                }
            }
            if u_cols == 0 {
                continue;
            }
            let no_zeros = (krep + 1 - u_rows) - fsupc;
            let luptr = self.xlusup[fsupc] + lda * no_zeros + no_zeros;
            let Self { u, l, acc, dense, repfnz, lsub, lusup, .. } = &mut *self;
            // Gather the segments, zeros above the shorter ones.
            u.clear();
            u.resize(u_rows * u_cols, 0.0);
            let mut u_col = 0;
            for jj in 0..w {
                let kfnz = repfnz[jj * m + krep];
                if kfnz == EMPTY {
                    continue;
                }
                let segsize = krep - kfnz + 1;
                let isub = lptr + (kfnz - fsupc);
                let dense_col = &dense[jj * m..(jj + 1) * m];
                let column = &mut u[(u_col + 1) * u_rows - segsize..(u_col + 1) * u_rows];
                for (x, &irow) in column.iter_mut().zip(&lsub[isub..isub + segsize]) {
                    *x = dense_col[irow];
                }
                u_col += 1;
            }
            // `U = A^-1 U` with the supernode's unit triangle, then `L = B U` with its rows below.
            for column in u.chunks_exact_mut(u_rows) {
                solve_unit_lower_of_matrix(&lusup[luptr..], lda, column, acc);
            }
            l.clear();
            l.resize(nrow * u_cols, 0.0);
            product(&lusup[luptr + u_rows..], lda, nrow, u, u_rows, l, acc);
            // Scatter back.
            let mut u_col = 0;
            for jj in 0..w {
                let kfnz = repfnz[jj * m + krep];
                if kfnz == EMPTY {
                    continue;
                }
                let segsize = krep - kfnz + 1;
                let isub = lptr + (kfnz - fsupc);
                let dense_col = &mut dense[jj * m..(jj + 1) * m];
                let column = &u[(u_col + 1) * u_rows - segsize..(u_col + 1) * u_rows];
                for (&x, &irow) in column.iter().zip(&lsub[isub..isub + segsize]) {
                    dense_col[irow] = x;
                }
                let below = &lsub[isub + segsize..isub + segsize + nrow];
                for (&x, &irow) in l[u_col * nrow..(u_col + 1) * nrow].iter().zip(below) {
                    dense_col[irow] -= x;
                }
                u_col += 1;
            }
        }
    }

    /// `LU_kernel_bmod::run`: the update of the scattered column at `off` by a segment of `segsize` columns of a
    /// supernode: a triangular solve with the segment's values, then the rows below less the block times them.
    /// (`LU_kernel_bmod<1>` for one column; the kernels of 2 and 3 are never reached in Eigen.)
    #[allow(clippy::too_many_arguments)]
    fn kernel_bmod(
        &mut self,
        off: usize,
        segsize: usize,
        luptr: usize,
        lda: usize,
        nrow: usize,
        lptr: usize,
        no_zeros: usize,
    ) {
        let m = self.m;
        let Self { dense, lusup, lsub, u, l, acc, .. } = &mut *self;
        let dense = &mut dense[off..off + m];
        let isub = lptr + no_zeros;
        let rows_u = &lsub[isub..isub + segsize];
        let rows_l = &lsub[isub + segsize..isub + segsize + nrow];
        let luptr = luptr + lda * no_zeros + no_zeros;
        if segsize == 1 {
            let f = dense[rows_u[0]];
            for (&irow, &a) in rows_l.iter().zip(&lusup[luptr + 1..luptr + 1 + nrow]) {
                dense[irow] -= f * a;
            }
            return;
        }
        u.clear();
        u.extend(rows_u.iter().map(|&irow| dense[irow]));
        solve_unit_lower(&lusup[luptr..], lda, u, acc);
        l.clear();
        l.resize(nrow, 0.0);
        gemv(&lusup[luptr + segsize..], lda, u, l, 1.0, acc);
        for (&irow, &x) in rows_u.iter().zip(u.iter()) {
            dense[irow] = x;
        }
        for (&irow, &x) in rows_l.iter().zip(l.iter()) {
            dense[irow] -= x;
        }
    }

    /// `column_dfs`: the search of column `jcol` from the rows the panel's search left for it, now with the columns
    /// of the panel before it; then whether the column goes on with the supernode of the one before.
    fn column_dfs(&mut self, jcol: usize, nseg: &mut usize, off: usize) {
        let m = self.m;
        let mut jsuper = self.supno[jcol];
        let mut nextl = self.xlsub[jcol];
        let mut k = 0;
        while k < m && self.panel_lsub[off + k] != EMPTY {
            let krow = self.panel_lsub[off + k];
            self.panel_lsub[off + k] = EMPTY;
            k += 1;
            if self.marker2[krow] != jcol {
                self.dfs_kernel(jcol, nseg, off, &mut nextl, krow, None, &mut jsuper);
            }
        }
        let mut nsuper = self.supno[jcol];
        if jcol == 0 {
            nsuper = 0;
            self.supno[0] = 0;
        } else {
            let jcolm1 = jcol - 1;
            let fsupc = self.xsup[nsuper];
            let jptr = self.xlsub[jcol];
            let jm1ptr = self.xlsub[jcolm1];
            // The column must have the rows of the one before, less its pivot; and a supernode has a largest size.
            if nextl - jptr + 1 != jptr - jm1ptr {
                jsuper = EMPTY;
            }
            if jcol - fsupc >= MAXSUPER {
                jsuper = EMPTY;
            }
            if jsuper == EMPTY {
                // A new supernode starts. Of the one before, of three columns or more, only the rows of the first
                // column and of the last (for pruning) are kept.
                if fsupc + 1 < jcolm1 {
                    let ito = self.xlsub[fsupc + 1];
                    self.xlsub[jcolm1] = ito;
                    let istop = ito + jptr - jm1ptr;
                    self.xprune[jcolm1] = istop;
                    self.xlsub[jcol] = istop;
                    self.lsub.copy_within(jm1ptr..nextl, ito);
                    nextl = ito + (nextl - jm1ptr);
                }
                nsuper += 1;
                self.supno[jcol] = nsuper;
            }
        }
        self.xsup[nsuper + 1] = jcol + 1;
        self.supno[jcol + 1] = nsuper;
        self.xprune[jcol] = nextl;
        self.xlsub[jcol + 1] = nextl;
    }

    /// `column_bmod`: the update of column `jcol` by the supernodes within the panel (`segrep[nseg1..nseg]`), its
    /// copy into the supernode's values, and the update by the columns of its own supernode.
    fn column_bmod(&mut self, jcol: usize, nseg1: usize, nseg: usize, off: usize, fpanelc: usize) {
        let m = self.m;
        let jsupno = self.supno[jcol];
        for k in (nseg1..nseg).rev() {
            let krep = self.segrep[k];
            let ksupno = self.supno[krep];
            if jsupno == ksupno {
                continue;
            }
            // Outside the rectangular supernode: only the part of it inside the panel is left to do.
            let fsupc = self.xsup[ksupno];
            let fst_col = fsupc.max(fpanelc);
            let d_fsupc = fst_col - fsupc;
            let luptr = self.xlusup[fst_col] + d_fsupc;
            let lptr = self.xlsub[fsupc] + d_fsupc;
            let first = self.repfnz[off + krep];
            let kfnz = if first == EMPTY { fpanelc } else { first.max(fpanelc) };
            let nsupc = krep - fst_col + 1;
            let nsupr = self.xlsub[fsupc + 1] - self.xlsub[fsupc];
            let nrow = nsupr - d_fsupc - nsupc;
            let lda = self.xlusup[fst_col + 1] - self.xlusup[fst_col];
            self.kernel_bmod(off, krep - kfnz + 1, luptr, lda, nrow, lptr, kfnz - fst_col);
        }
        // The column goes into the values of its supernode.
        let fsupc = self.xsup[jsupno];
        let start = self.xlusup[jcol];
        let nsupr = self.xlsub[fsupc + 1] - self.xlsub[fsupc];
        let dense = &mut self.dense[off..off + m];
        for &irow in &self.lsub[self.xlsub[fsupc]..self.xlsub[fsupc + 1]] {
            self.lusup.push(dense[irow]);
            dense[irow] = 0.0;
        }
        self.xlusup[jcol + 1] = self.lusup.len();
        // The update within the supernode, by its columns from the panel's first one: `fsupc < fpanelc` where the
        // supernode started before the panel.
        let fst_col = fsupc.max(fpanelc);
        if fst_col < jcol {
            let d_fsupc = fst_col - fsupc;
            let luptr = self.xlusup[fst_col] + d_fsupc;
            let nsupc = jcol - fst_col;
            let nrow = nsupr - d_fsupc - nsupc;
            let (before, column) = self.lusup.split_at_mut(start);
            let (u, l) = column[d_fsupc..].split_at_mut(nsupc);
            solve_unit_lower(&before[luptr..], nsupr, u, &mut self.acc);
            gemv(&before[luptr + nsupc..], nsupr, u, &mut l[..nrow], -1.0, &mut self.acc);
        }
    }

    /// `copy_to_ucol`: the segments of the column above its supernode go to `U`, rows as steps.
    fn copy_to_ucol(&mut self, jcol: usize, nseg: usize, off: usize) {
        let jsupno = self.supno[jcol];
        for k in (0..nseg).rev() {
            let krep = self.segrep[k];
            let ksupno = self.supno[krep];
            let kfnz = self.repfnz[off + krep];
            if jsupno == ksupno || kfnz == EMPTY {
                continue;
            }
            let fsupc = self.xsup[ksupno];
            let isub = self.xlsub[fsupc] + kfnz - fsupc;
            for &irow in &self.lsub[isub..isub + (krep - kfnz + 1)] {
                self.usub.push(self.perm_r[irow]);
                self.ucol.push(self.dense[off + irow]);
                self.dense[off + irow] = 0.0;
            }
        }
        self.xusub[jcol + 1] = self.usub.len();
    }

    /// `pivotL`: the pivot of column `jcol`, the largest element unless the diagonal's is as large
    /// (`diagpivotthresh` 1.0); its row comes first in the supernode, and the column is divided by it. The row.
    fn pivot_l(&mut self, jcol: usize) -> Result<usize, Info> {
        let fsupc = self.xsup[self.supno[jcol]];
        let nsupc = jcol - fsupc;
        let lptr = self.xlsub[fsupc];
        let nsupr = self.xlsub[fsupc + 1] - lptr;
        let lda = self.xlusup[fsupc + 1] - self.xlusup[fsupc];
        let sup = self.xlusup[fsupc];
        let col = self.xlusup[jcol];
        let diagind = self.col_order[jcol];
        let mut pivmax = -1.0f64;
        let mut pivptr = nsupc;
        let mut diag = EMPTY;
        for isub in nsupc..nsupr {
            let rtemp = self.lusup[col + isub].abs();
            if rtemp > pivmax {
                pivmax = rtemp;
                pivptr = isub;
            }
            if self.lsub[lptr + isub] == diagind {
                diag = isub;
            }
        }
        // A singular column.
        if pivmax <= 0.0 {
            return Err(Info::NumericalIssue(jcol));
        }
        if diag != EMPTY {
            let rtemp = self.lusup[col + diag].abs();
            if rtemp != 0.0 && rtemp >= pivmax {
                pivptr = diag;
            }
        }
        let pivrow = self.lsub[lptr + pivptr];
        self.perm_r[pivrow] = jcol;
        // Interchange the rows of the whole supernode.
        if pivptr != nsupc {
            self.lsub.swap(lptr + pivptr, lptr + nsupc);
            for icol in 0..=nsupc {
                self.lusup.swap(sup + pivptr + icol * lda, sup + nsupc + icol * lda);
            }
        }
        let temp = 1.0 / self.lusup[col + nsupc];
        for v in &mut self.lusup[col + nsupc + 1..col + nsupr] {
            *v *= temp;
        }
        Ok(pivrow)
    }

    /// `pruneL`: for the supernodes that updated the column and have the pivot's row, the rows already pivoted
    /// come first, and later searches stop there (`xprune`).
    fn prune_l(&mut self, jcol: usize, pivrow: usize, nseg: usize, off: usize) {
        let jsupno = self.supno[jcol];
        for i in 0..nseg {
            let irep = self.segrep[i];
            let irep1 = irep + 1;
            // No pruning for a zero segment, nor inside a supernode, nor in the column's own.
            if self.repfnz[off + irep] == EMPTY
                || self.supno[irep] == self.supno[irep1]
                || self.supno[irep] == jsupno
                || self.xprune[irep] < self.xlsub[irep1]
            {
                continue;
            }
            let mut kmin = self.xlsub[irep];
            let mut kend = self.xlsub[irep1];
            if !self.lsub[kmin..kend].contains(&pivrow) {
                continue;
            }
            // A supernode of one column keeps its values beside the rows: they move too.
            let movnum = irep == self.xsup[self.supno[irep]];
            let first = self.xlsub[irep];
            while kmin < kend {
                if self.perm_r[self.lsub[kend - 1]] == EMPTY {
                    kend -= 1;
                } else if self.perm_r[self.lsub[kmin]] != EMPTY {
                    kmin += 1;
                } else {
                    self.lsub.swap(kmin, kend - 1);
                    if movnum {
                        let at = self.xlusup[irep];
                        self.lusup.swap(at + (kmin - first), at + (kend - 1 - first));
                    }
                    kmin += 1;
                    kend -= 1;
                }
            }
            self.xprune[irep] = kmin;
        }
    }

    /// `fixupL`: the rows of `L` become steps, and the lists of the supernodes close up.
    fn fixup_l(&mut self, n: usize, nsuper: usize) {
        let mut nextl = 0;
        for i in 0..nsuper {
            let fsupc = self.xsup[i];
            let jstart = self.xlsub[fsupc];
            self.xlsub[fsupc] = nextl;
            for j in jstart..self.xlsub[fsupc + 1] {
                self.lsub[nextl] = self.perm_r[self.lsub[j]];
                nextl += 1;
            }
            for k in fsupc + 1..self.xsup[i + 1] {
                self.xlsub[k] = nextl;
            }
        }
        self.xlsub[n] = nextl;
        self.lsub.truncate(nextl);
        self.lsub.shrink_to_fit();
    }
}

/// `acc[i] += a(i, first + j) * b[j]` for the columns `j` in order (column `c` of `a` starts at `c * lda`).
#[allow(clippy::indexing_slicing)]
fn sum_columns(a: &[f64], lda: usize, b: &[f64], first: usize, acc: &mut [f64]) {
    let rows = acc.len();
    let (quads, rest) = b.as_chunks::<4>();
    let mut at = first * lda;
    for &[b0, b1, b2, b3] in quads {
        let (c0, c1) = (&a[at..at + rows], &a[at + lda..at + lda + rows]);
        let (c2, c3) = (&a[at + 2 * lda..at + 2 * lda + rows], &a[at + 3 * lda..at + 3 * lda + rows]);
        for ((((s, &x0), &x1), &x2), &x3) in acc.iter_mut().zip(c0).zip(c1).zip(c2).zip(c3) {
            *s = (((*s + x0 * b0) + x1 * b1) + x2 * b2) + x3 * b3;
        }
        at += 4 * lda;
    }
    for &bj in rest {
        for (s, &x) in acc.iter_mut().zip(&a[at..at + rows]) {
            *s += x * bj;
        }
        at += lda;
    }
}

/// `general_matrix_vector_product` by columns: `res += alpha * (A b)`, the sum of each row taken over the columns
/// in order from zero (over blocks of columns from 128 columns on), then scaled and added. One row alone is the
/// inner product Eigen takes then, over all the columns.
#[allow(clippy::indexing_slicing)]
fn gemv(a: &[f64], lda: usize, b: &[f64], res: &mut [f64], alpha: f64, acc: &mut Vec<f64>) {
    let (rows, cols) = (res.len(), b.len());
    if rows == 0 || cols == 0 {
        return;
    }
    // Eigen's stride is the column's length made even.
    let block = if cols < 128 || rows == 1 {
        cols
    } else if (lda + (lda & 1)) * std::mem::size_of::<f64>() < 32000 {
        16
    } else {
        4
    };
    acc.clear();
    acc.resize(rows, 0.0);
    let mut j2 = 0;
    while j2 < cols {
        let jend = (j2 + block).min(cols);
        if j2 > 0 {
            acc.fill(0.0);
        }
        sum_columns(a, lda, &b[j2..jend], j2, acc);
        for (r, &c) in res.iter_mut().zip(acc.iter()) {
            *r += c * alpha;
        }
        j2 = jend;
    }
}

/// `triangular_solve_vector`, lower with a unit diagonal, by columns: `x = A^-1 x` in panels of 8 columns, the rows
/// below a panel updated by [`gemv`].
#[allow(clippy::indexing_slicing)]
fn solve_unit_lower(a: &[f64], lda: usize, x: &mut [f64], acc: &mut Vec<f64>) {
    let size = x.len();
    let mut pi = 0;
    while pi < size {
        let end = (pi + 8).min(size);
        for i in pi..end {
            let xi = x[i];
            if xi != 0.0 {
                for (r, &l) in x[i + 1..end].iter_mut().zip(&a[i * lda + i + 1..i * lda + end]) {
                    *r -= xi * l;
                }
            }
        }
        if end < size {
            let (head, tail) = x.split_at_mut(end);
            gemv(&a[pi * lda + end..], lda, &head[pi..end], tail, -1.0, acc);
        }
        pi = end;
    }
}

/// `triangular_solve_vector`, upper, by columns: `x = A^-1 x` from the last panel of 8 columns to the first.
#[allow(clippy::indexing_slicing)]
fn solve_upper(a: &[f64], lda: usize, x: &mut [f64], acc: &mut Vec<f64>) {
    let mut pi = x.len();
    while pi > 0 {
        let start = pi - pi.min(8);
        for i in (start..pi).rev() {
            if x[i] != 0.0 {
                x[i] /= a[i * lda + i];
                let xi = x[i];
                for (r, &u) in x[start..i].iter_mut().zip(&a[i * lda + start..i * lda + i]) {
                    *r -= xi * u;
                }
            }
        }
        if start > 0 {
            let (res, rest) = x.split_at_mut(start);
            gemv(&a[start * lda..], lda, &rest[..pi - start], res, -1.0, acc);
        }
        pi = start;
    }
}

/// `triangular_solve_matrix` for one column of the right-hand side, lower with a unit diagonal: panels of 4 columns
/// (`SmallPanelWidth` for doubles), the rows below a panel less their sums over its columns (the block kernel with
/// fewer than 8 columns sums in order). Eigen cuts the solve in blocks sized by the first data cache of the core it
/// runs on: none for the 128 rows a supernode has at most, unless that cache is of 32 KiB or less (then one of 120
/// rows, and the last bits of a solution differ). Here it is never cut.
#[allow(clippy::indexing_slicing)]
fn solve_unit_lower_of_matrix(a: &[f64], lda: usize, x: &mut [f64], acc: &mut Vec<f64>) {
    let size = x.len();
    let mut k1 = 0;
    while k1 < size {
        let end = (k1 + 4).min(size);
        for i in k1..end {
            let b = x[i];
            for (r, &l) in x[i + 1..end].iter_mut().zip(&a[i * lda + i + 1..i * lda + end]) {
                *r -= b * l;
            }
        }
        if end < size {
            let (head, tail) = x.split_at_mut(end);
            acc.clear();
            acc.resize(tail.len(), 0.0);
            sum_columns(&a[end..], lda, &head[k1..end], k1, acc);
            for (r, &c) in tail.iter_mut().zip(acc.iter()) {
                *r -= c;
            }
        }
        k1 = end;
    }
}

/// `L.noalias() = B * U` of `panel_bmod` (`l` zero on entry; `b` has `nrow` rows, `u` columns of `u_rows`). Eigen
/// takes the sum of each element in order, but for: one column (its matrix-vector product, [`gemv`]); one row (sums
/// of the even and of the odd terms, added); and, in the block kernel (sizes of 20 together and more), the two rows
/// after the last full four, summed likewise over the terms before the last full eight in the columns of full fours.
#[allow(clippy::indexing_slicing)]
fn product(b: &[f64], lda: usize, nrow: usize, u: &[f64], u_rows: usize, l: &mut [f64], acc: &mut Vec<f64>) {
    if nrow == 0 || u_rows == 0 {
        return;
    }
    let u_cols = u.len() / u_rows;
    let small = u_rows + nrow + u_cols < 20;
    let pair = nrow & !3;
    for (j, (ucol, lcol)) in u.chunks_exact(u_rows).zip(l.chunks_exact_mut(nrow)).enumerate() {
        if !small && u_cols == 1 {
            gemv(b, lda, ucol, lcol, 1.0, acc);
        } else if !small && nrow == 1 {
            let (mut even, mut odd) = (0.0f64, 0.0f64);
            let (pairs, rest) = ucol.as_chunks::<2>();
            let mut at = 0;
            for &[p0, p1] in pairs {
                even += p0 * b[at];
                odd += p1 * b[at + lda];
                at += 2 * lda;
            }
            let mut sum = even + odd;
            for &last in rest {
                sum += last * b[at];
            }
            lcol[0] += sum;
        } else {
            sum_columns(b, lda, ucol, 0, lcol);
            if !small && nrow - pair >= 2 && j < (u_cols & !3) && u_rows >= 8 {
                let peeled = u_rows & !7;
                for i in pair..pair + 2 {
                    let (mut c, mut d) = (0.0f64, 0.0f64);
                    for k in (0..peeled).step_by(2) {
                        c += b[k * lda + i] * ucol[k];
                        d += b[(k + 1) * lda + i] * ucol[k + 1];
                    }
                    c += d;
                    for k in peeled..u_rows {
                        c += b[k * lda + i] * ucol[k];
                    }
                    lcol[i] = c;
                }
            }
        }
    }
}
