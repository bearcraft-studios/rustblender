// SPDX-FileCopyrightText: 1998-2003 University of Florida (Stefan I. Larimore and Timothy A. Davis)
// SPDX-FileCopyrightText: 2012 Desire Nuentsa Wakam
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: MPL-2.0
//
// Ported from Eigen/src/OrderingMethods/Eigen_Colamd.h (Eigen at the commit Blender 5.3 builds against, 8a1083e9) and
// the `COLAMDOrdering` functor of Eigen/src/OrderingMethods/Ordering.h; Eigen_Colamd.h is "modified from the
// colamd/symamd library" and carries its notice, kept here:
//
//   The authors of the code itself are Stefan I. Larimore and Timothy A. Davis (davis@cise.ufl.edu), University of
//   Florida. The algorithm was developed in collaboration with John Gilbert, Xerox PARC, and Esmond Ng, Oak Ridge
//   National Laboratory. September 8, 2003. Version 2.3. This work was supported by the National Science Foundation,
//   under grants DMS-9504974 and DMS-9803599.
//
//   Copyright (c) 1998-2003 by the University of Florida. All Rights Reserved.
//
//   THIS MATERIAL IS PROVIDED AS IS, WITH ABSOLUTELY NO WARRANTY EXPRESSED OR IMPLIED. ANY USE IS AT YOUR OWN RISK.
//
//   Permission is hereby granted to use, copy, modify, and/or distribute this program, provided that the Copyright,
//   this License, and the Availability of the original version is retained on all copies and made accessible to the
//   end-user of any code or package that includes COLAMD or any modified version of COLAMD.
//
//   Availability: the colamd/symamd library is available at http://www.suitesparse.com
//
// This file was changed from the original: Rust, the arrays Col and Row kept apart from `A` (the original lays them
// out at the end of `A`; `A`'s usable length is the same), the unions of the structures as plain fields named for
// both uses. Indices are 32 bit as Eigen's `StorageIndex` (`int`), the hash `unsigned int`.

//! The column approximate minimum degree ordering (COLAMD) of a sparse matrix.

const EMPTY: i32 = -1;
const DEAD_PRINCIPAL: i32 = -1;
const DEAD_NON_PRINCIPAL: i32 = -2;
const ALIVE: i32 = 0;
const DEAD: i32 = -1;

/// `Colamd::ColStructure`. `s1` is `thickness` (alive) or `parent` (dead), `s2` the `score` (alive) or `order` (dead),
/// `s3` the `headhash` (head of a degree list), `hash` (in a hash bucket) or `prev` (in a degree list), `s4` the
/// `degree_next` or `hash_next`.
#[derive(Clone, Copy, Default)]
struct ColStructure {
    start: i32,
    length: i32,
    s1: i32,
    s2: i32,
    s3: i32,
    s4: i32,
}

impl ColStructure {
    fn is_dead(&self) -> bool {
        self.start < ALIVE
    }
    fn is_alive(&self) -> bool {
        self.start >= ALIVE
    }
    fn is_dead_principal(&self) -> bool {
        self.start == DEAD_PRINCIPAL
    }
}

/// `Colamd::RowStructure`. `s1` is `degree` (or `p` in `init_rows_cols`), `s2` the `mark` (or `first_column` in the
/// garbage collection).
#[derive(Clone, Copy, Default)]
struct RowStructure {
    start: i32,
    length: i32,
    s1: i32,
    s2: i32,
}

impl RowStructure {
    fn is_dead(&self) -> bool {
        self.s2 < ALIVE
    }
    fn is_alive(&self) -> bool {
        self.s2 >= ALIVE
    }
    fn kill(&mut self) {
        self.s2 = DEAD;
    }
}

fn ones_complement(r: i32) -> i32 {
    -r - 1
}

/// `Colamd::recommended`, the length of `A`.
fn recommended(nnz: i32, n_row: i32, n_col: i32) -> i32 {
    // `colamd_c` and `colamd_r`: sizes of the structures in integers (6 and 4).
    let col_size = (n_col + 1) * 6;
    let row_size = (n_row + 1) * 4;
    2 * nnz + col_size + row_size + n_col + nnz / 5
}

// Everything indexes arrays and counts its loops the way the original does, in range by the algorithm's invariants.
#[allow(clippy::indexing_slicing, clippy::needless_range_loop, clippy::explicit_counter_loop)]
mod algorithm {
    use super::*;

    /// `Colamd::compute_ordering` with the default knobs (rows and columns over 50% dense are set aside): the
    /// permutation `p`, `p[i]` the column taken at step `i`; `None` where the original reports an error.
    pub(super) fn compute_ordering(n_row: i32, n_col: i32, columns: &[i32], rows: &[i32]) -> Option<(Vec<i32>, i32)> {
        if n_row < 0 || n_col < 0 {
            return None;
        }
        let nnz = *columns.get(n_col as usize)?;
        if nnz < 0 || columns.first() != Some(&0) || rows.len() < nnz as usize {
            return None;
        }
        let alen_total = recommended(nnz, n_row, n_col);
        let col_size = (n_col + 1) * 6;
        let row_size = (n_row + 1) * 4;
        // `need > Alen` cannot happen with the recommended length.
        let alen = alen_total - (col_size + row_size);
        let mut a = vec![0i32; alen as usize];
        a[..nnz as usize].copy_from_slice(&rows[..nnz as usize]);
        let mut p = columns[..=n_col as usize].to_vec();
        let mut col = vec![ColStructure::default(); n_col as usize + 1];
        let mut row = vec![RowStructure::default(); n_row as usize + 1];
        let mut stats_jumbled = false;
        init_rows_cols(n_row, n_col, &mut row, &mut col, &mut a, &mut p, &mut stats_jumbled)?;
        let (n_row2, n_col2, max_deg) = init_scoring(n_row, n_col, &mut row, &mut col, &mut a, &mut p);
        let _ = n_row2;
        let ngarbage = find_ordering(n_row, n_col, alen, &mut row, &mut col, &mut a, &mut p, n_col2, max_deg, 2 * nnz);
        order_children(n_col, &mut col, &mut p);
        p.truncate(n_col as usize);
        Some((p, ngarbage))
    }

    /// `Colamd::init_rows_cols`: the row form of the matrix, and the attributes of rows and columns. `None` for an
    /// invalid matrix (a negative column length or a row out of range).
    fn init_rows_cols(
        n_row: i32,
        n_col: i32,
        row: &mut [RowStructure],
        col: &mut [ColStructure],
        a: &mut [i32],
        p: &mut [i32],
        jumbled: &mut bool,
    ) -> Option<()> {
        for c in 0..n_col as usize {
            col[c].start = p[c];
            col[c].length = p[c + 1] - p[c];
            if col[c].length < 0 {
                return None;
            }
            col[c].s1 = 1; // thickness
            col[c].s2 = 0; // score
            col[c].s3 = EMPTY; // prev
            col[c].s4 = EMPTY; // degree_next
        }
        // Row lengths, counting a row once per column; unsorted or repeated row indices are noted and removed.
        for r in 0..n_row as usize {
            row[r].length = 0;
            row[r].s2 = -1; // mark
        }
        for c in 0..n_col {
            let mut last_row = -1;
            for cp in p[c as usize]..p[c as usize + 1] {
                let r = a[cp as usize];
                if r < 0 || r >= n_row {
                    return None;
                }
                if r <= last_row || row[r as usize].s2 == c {
                    *jumbled = true;
                }
                if row[r as usize].s2 != c {
                    row[r as usize].length += 1;
                } else {
                    // Duplicate row index in this column.
                    col[c as usize].length -= 1;
                }
                row[r as usize].s2 = c;
                last_row = r;
            }
        }
        // Each row starts after the matrix in column form.
        if n_row > 0 {
            row[0].start = p[n_col as usize];
            row[0].s1 = row[0].start; // p
            row[0].s2 = -1;
        }
        for r in 1..n_row as usize {
            row[r].start = row[r - 1].start + row[r - 1].length;
            row[r].s1 = row[r].start;
            row[r].s2 = -1;
        }
        // The row form: for each column, add it to each of its rows.
        if *jumbled {
            for c in 0..n_col {
                for cp in p[c as usize]..p[c as usize + 1] {
                    let r = a[cp as usize] as usize;
                    if row[r].s2 != c {
                        a[row[r].s1 as usize] = c;
                        row[r].s1 += 1;
                        row[r].s2 = c;
                    }
                }
            }
        } else {
            for c in 0..n_col {
                for cp in p[c as usize]..p[c as usize + 1] {
                    let r = a[cp as usize] as usize;
                    a[row[r].s1 as usize] = c;
                    row[r].s1 += 1;
                }
            }
        }
        // Row degrees and marks.
        for r in 0..n_row as usize {
            row[r].s2 = 0;
            row[r].s1 = row[r].length;
        }
        // Rebuild the column form without the duplicates.
        if *jumbled {
            if n_col > 0 {
                col[0].start = 0;
                p[0] = 0;
            }
            for c in 1..n_col as usize {
                col[c].start = col[c - 1].start + col[c - 1].length;
                p[c] = col[c].start;
            }
            for r in 0..n_row as usize {
                let start = row[r].start;
                for rp in start..start + row[r].length {
                    let c = a[rp as usize] as usize;
                    a[p[c] as usize] = r as i32;
                    p[c] += 1;
                }
            }
        }
        Some(())
    }

    /// `Colamd::init_scoring`: kills dense and empty columns and rows, scores the columns, puts them in the degree
    /// lists (`head`). Returns `(n_row2, n_col2, max_deg)`.
    fn init_scoring(
        n_row: i32,
        n_col: i32,
        row: &mut [RowStructure],
        col: &mut [ColStructure],
        a: &mut [i32],
        head: &mut [i32],
    ) -> (i32, i32, i32) {
        // Knobs: dense rows and columns over half the size (`set_defaults`).
        let dense_row_count = ((0.5 * f64::from(n_col)) as i32).clamp(0, n_col).max(0);
        let dense_col_count = ((0.5 * f64::from(n_row)) as i32).clamp(0, n_row).max(0);
        let mut max_deg = 0;
        let mut n_col2 = n_col;
        let mut n_row2 = n_row;
        // Empty columns go last.
        for c in (0..n_col as usize).rev() {
            if col[c].length == 0 {
                n_col2 -= 1;
                col[c].s2 = n_col2; // order
                col[c].start = DEAD_PRINCIPAL;
            }
        }
        // Dense columns go last too.
        for c in (0..n_col as usize).rev() {
            if col[c].is_dead() {
                continue;
            }
            if col[c].length > dense_col_count {
                n_col2 -= 1;
                col[c].s2 = n_col2;
                for cp in col[c].start..col[c].start + col[c].length {
                    row[a[cp as usize] as usize].s1 -= 1;
                }
                col[c].start = DEAD_PRINCIPAL;
            }
        }
        // Dense and empty rows die.
        for r in 0..n_row as usize {
            let deg = row[r].s1;
            if deg > dense_row_count || deg == 0 {
                row[r].kill();
                n_row2 -= 1;
            } else {
                max_deg = max_deg.max(deg);
            }
        }
        // The columns' scores, their dead rows removed.
        for c in (0..n_col as usize).rev() {
            if col[c].is_dead() {
                continue;
            }
            let mut score = 0;
            let start = col[c].start;
            let mut new_cp = start;
            for cp in start..start + col[c].length {
                let r = a[cp as usize];
                if row[r as usize].is_dead() {
                    continue;
                }
                a[new_cp as usize] = r;
                new_cp += 1;
                score += row[r as usize].s1 - 1;
                score = score.min(n_col);
            }
            let col_length = new_cp - start;
            if col_length == 0 {
                n_col2 -= 1;
                col[c].s2 = n_col2;
                col[c].start = DEAD_PRINCIPAL;
            } else {
                col[c].length = col_length;
                col[c].s2 = score;
            }
        }
        // The degree lists.
        for h in head.iter_mut().take(n_col as usize + 1) {
            *h = EMPTY;
        }
        for c in (0..n_col as usize).rev() {
            if col[c].is_alive() {
                let score = col[c].s2;
                let next_col = head[score as usize];
                col[c].s3 = EMPTY; // prev
                col[c].s4 = next_col; // degree_next
                if next_col != EMPTY {
                    col[next_col as usize].s3 = c as i32;
                }
                head[score as usize] = c as i32;
            }
        }
        (n_row2, n_col2, max_deg)
    }

    /// `Colamd::find_ordering`: orders the principal columns by minimum approximate degree, merging rows into pivot
    /// rows in the workspace `a` (from `pfree`). Returns the number of garbage collections.
    fn find_ordering(
        n_row: i32,
        n_col: i32,
        alen: i32,
        row: &mut [RowStructure],
        col: &mut [ColStructure],
        a: &mut [i32],
        head: &mut [i32],
        n_col2: i32,
        mut max_deg: i32,
        mut pfree: i32,
    ) -> i32 {
        let max_mark = i32::MAX - n_col;
        let mut tag_mark = clear_mark(n_row, row);
        let mut min_score = 0;
        let mut ngarbage = 0;
        let mut k = 0;
        while k < n_col2 {
            // Select the pivot column of least score.
            while min_score < n_col && head[min_score as usize] == EMPTY {
                min_score += 1;
            }
            let pivot_col = head[min_score as usize];
            let mut next_col = col[pivot_col as usize].s4;
            head[min_score as usize] = next_col;
            if next_col != EMPTY {
                col[next_col as usize].s3 = EMPTY;
            }
            let pivot_col_score = col[pivot_col as usize].s2;
            // The pivot column is the kth column in the ordering.
            col[pivot_col as usize].s2 = k;
            let pivot_col_thickness = col[pivot_col as usize].s1;
            k += pivot_col_thickness;
            let needed_memory = pivot_col_score.min(n_col - k);
            // Garbage collection when the workspace is full.
            if pfree + needed_memory >= alen {
                pfree = garbage_collection(n_row, n_col, row, col, a, pfree);
                ngarbage += 1;
                tag_mark = clear_mark(n_row, row);
            }
            // The pivot row: the union of the live columns of the pivot column's rows.
            let pivot_row_start = pfree;
            let mut pivot_row_degree = 0;
            col[pivot_col as usize].s1 = -pivot_col_thickness;
            let cstart = col[pivot_col as usize].start;
            for cp in cstart..cstart + col[pivot_col as usize].length {
                let r = a[cp as usize] as usize;
                if row[r].is_dead() {
                    continue;
                }
                for rp in row[r].start..row[r].start + row[r].length {
                    let c = a[rp as usize] as usize;
                    let col_thickness = col[c].s1;
                    if col_thickness > 0 && col[c].is_alive() {
                        // Mark the column as in the pivot row.
                        col[c].s1 = -col_thickness;
                        a[pfree as usize] = c as i32;
                        pfree += 1;
                        pivot_row_degree += col_thickness;
                    }
                }
            }
            // Restore the pivot column's thickness.
            col[pivot_col as usize].s1 = pivot_col_thickness;
            max_deg = max_deg.max(pivot_row_degree);
            // Kill all rows used to construct the pivot row.
            for cp in cstart..cstart + col[pivot_col as usize].length {
                row[a[cp as usize] as usize].kill();
            }
            // The pivot row is the first row of the pivot column, unless it is empty.
            let pivot_row_length = pfree - pivot_row_start;
            let pivot_row = if pivot_row_length > 0 { a[col[pivot_col as usize].start as usize] } else { EMPTY };
            // Approximate degree computation, step one: the set differences of the rows with the pivot row.
            for rp in pivot_row_start..pivot_row_start + pivot_row_length {
                let c = a[rp as usize] as usize;
                // Unmark the column.
                let col_thickness = -col[c].s1;
                col[c].s1 = col_thickness;
                // Remove it from its degree list.
                let cur_score = col[c].s2;
                let prev_col = col[c].s3;
                next_col = col[c].s4;
                if prev_col == EMPTY {
                    head[cur_score as usize] = next_col;
                } else {
                    col[prev_col as usize].s4 = next_col;
                }
                if next_col != EMPTY {
                    col[next_col as usize].s3 = prev_col;
                }
                // Scan the column.
                for cp in col[c].start..col[c].start + col[c].length {
                    let r = a[cp as usize] as usize;
                    if row[r].is_dead() {
                        continue;
                    }
                    let row_mark = row[r].s2;
                    let mut set_difference = row_mark - tag_mark;
                    // Check if the row has been seen yet.
                    if set_difference < 0 {
                        set_difference = row[r].s1;
                    }
                    // Subtract the column's thickness from this row's set difference.
                    set_difference -= col_thickness;
                    if set_difference == 0 {
                        // Absorbed: the row is a subset of the pivot row.
                        row[r].kill();
                    } else {
                        row[r].s2 = set_difference + tag_mark;
                    }
                }
            }
            // Step two: the scores of the columns in the pivot row, and their hash values.
            for rp in pivot_row_start..pivot_row_start + pivot_row_length {
                let c = a[rp as usize] as usize;
                let mut hash: u32 = 0;
                let mut cur_score = 0;
                let start = col[c].start;
                let mut new_cp = start;
                for cp in start..start + col[c].length {
                    let r = a[cp as usize];
                    if row[r as usize].is_dead() {
                        continue;
                    }
                    let row_mark = row[r as usize].s2;
                    // Keep the live row.
                    a[new_cp as usize] = r;
                    new_cp += 1;
                    hash = hash.wrapping_add(r as u32);
                    cur_score += row_mark - tag_mark;
                    cur_score = cur_score.min(n_col);
                }
                col[c].length = new_cp - start;
                if col[c].length == 0 {
                    // A column with no rows left is ordered now.
                    col[c].start = DEAD_PRINCIPAL;
                    pivot_row_degree -= col[c].s1;
                    col[c].s2 = k;
                    k += col[c].s1;
                } else {
                    col[c].s2 = cur_score;
                    // Place it in the hash bucket.
                    let hash = hash % (n_col as u32 + 1);
                    let head_column = head[hash as usize];
                    let first_col;
                    if head_column > EMPTY {
                        // Degree list "hash" is non-empty: use its `headhash` to hold the hash bucket.
                        first_col = col[head_column as usize].s3;
                        col[head_column as usize].s3 = c as i32;
                    } else {
                        // Degree list "hash" is empty: the bucket goes into `head` itself.
                        first_col = -(head_column + 2);
                        head[hash as usize] = -(c as i32 + 2);
                    }
                    col[c].s4 = first_col; // hash_next
                    col[c].s3 = hash as i32; // hash
                }
            }
            // Supercolumn detection among the columns of the pivot row.
            detect_super_cols(col, a, head, pivot_row_start, pivot_row_length);
            // The pivot column is ordered.
            col[pivot_col as usize].start = DEAD_PRINCIPAL;
            // Clear the marks of the rows for the next pivot: all stand at least `max_deg + 1` above.
            tag_mark += max_deg + 1;
            if tag_mark >= max_mark {
                tag_mark = clear_mark(n_row, row);
            }
            // Step three: the columns of the pivot row get the pivot row, their scores, and go into degree lists.
            let mut new_rp = pivot_row_start;
            for rp in pivot_row_start..pivot_row_start + pivot_row_length {
                let c = a[rp as usize] as usize;
                if col[c].is_dead() {
                    continue;
                }
                a[new_rp as usize] = c as i32;
                new_rp += 1;
                // Add the pivot row to the column.
                let at = col[c].start + col[c].length;
                col[c].length += 1;
                a[at as usize] = pivot_row;
                // The approximate external degree.
                let mut cur_score = col[c].s2 + pivot_row_degree;
                let max_score = n_col - k - col[c].s1;
                cur_score -= col[c].s1;
                cur_score = cur_score.min(max_score);
                col[c].s2 = cur_score;
                // Place it in the degree list.
                next_col = head[cur_score as usize];
                col[c].s4 = next_col;
                col[c].s3 = EMPTY;
                if next_col != EMPTY {
                    col[next_col as usize].s3 = c as i32;
                }
                head[cur_score as usize] = c as i32;
                min_score = min_score.min(cur_score);
            }
            // The pivot row becomes a new row, unless it is empty.
            if pivot_row_degree > 0 {
                let r = pivot_row as usize;
                row[r].start = pivot_row_start;
                row[r].length = new_rp - pivot_row_start;
                row[r].s1 = pivot_row_degree;
                row[r].s2 = 0;
            }
        }
        ngarbage
    }

    /// `Colamd::order_children`: orders the non-principal columns right after their parents and writes the
    /// permutation into `p`.
    fn order_children(n_col: i32, col: &mut [ColStructure], p: &mut [i32]) {
        for i in 0..n_col as usize {
            if !col[i].is_dead_principal() && col[i].s2 == EMPTY {
                // Find the parent that is ordered.
                let mut parent = i;
                loop {
                    parent = col[parent].s1 as usize;
                    if col[parent].is_dead_principal() {
                        break;
                    }
                }
                // The order is that of the parent, then the child, and so on up the tree.
                let mut c = i;
                let mut order = col[parent].s2;
                loop {
                    col[c].s2 = order;
                    order += 1;
                    col[c].s1 = parent as i32;
                    c = col[c].s1 as usize;
                    if col[c].s2 != EMPTY {
                        break;
                    }
                }
                col[parent].s2 = order;
            }
        }
        for c in 0..n_col as usize {
            p[col[c].s2 as usize] = c as i32;
        }
    }

    /// `Colamd::detect_super_cols`: columns of the pivot row with the same pattern and score are merged into one.
    fn detect_super_cols(col: &mut [ColStructure], a: &[i32], head: &mut [i32], row_start: i32, row_length: i32) {
        for rp in row_start..row_start + row_length {
            let c0 = a[rp as usize] as usize;
            if col[c0].is_dead() {
                continue;
            }
            let hash = col[c0].s3;
            let head_column = head[hash as usize];
            let first_col = if head_column > EMPTY { col[head_column as usize].s3 } else { -(head_column + 2) };
            // Consider each column of the bucket against those after it.
            let mut super_c = first_col;
            while super_c != EMPTY {
                let length = col[super_c as usize].length;
                let mut prev_c = super_c;
                let mut c = col[super_c as usize].s4;
                while c != EMPTY {
                    if col[c as usize].length != length || col[c as usize].s2 != col[super_c as usize].s2 {
                        prev_c = c;
                        c = col[c as usize].s4;
                        continue;
                    }
                    // The same length and score: compare the rows.
                    let cp1 = col[super_c as usize].start;
                    let cp2 = col[c as usize].start;
                    let same = (0..length).all(|i| a[(cp1 + i) as usize] == a[(cp2 + i) as usize]);
                    if !same {
                        prev_c = c;
                        c = col[c as usize].s4;
                        continue;
                    }
                    // Absorb `c` into `super_c`.
                    col[super_c as usize].s1 += col[c as usize].s1;
                    col[c as usize].s1 = super_c; // parent
                    col[c as usize].start = DEAD_NON_PRINCIPAL;
                    col[c as usize].s2 = EMPTY; // order, set later
                    // Remove it from the hash bucket.
                    let next = col[c as usize].s4;
                    col[prev_c as usize].s4 = next;
                    c = next;
                }
                super_c = col[super_c as usize].s4;
            }
            // Empty this hash bucket.
            if head_column > EMPTY {
                col[head_column as usize].s3 = EMPTY;
            } else {
                head[hash as usize] = EMPTY;
            }
        }
    }

    /// `Colamd::garbage_collection`: compacts columns and rows in `a` after the workspace filled; returns the new
    /// first free position.
    fn garbage_collection(
        n_row: i32,
        n_col: i32,
        row: &mut [RowStructure],
        col: &mut [ColStructure],
        a: &mut [i32],
        pfree: i32,
    ) -> i32 {
        // Defragment the columns.
        let mut pdest = 0i32;
        for c in 0..n_col as usize {
            if col[c].is_alive() {
                let mut psrc = col[c].start;
                col[c].start = pdest;
                let length = col[c].length;
                for _ in 0..length {
                    let r = a[psrc as usize];
                    psrc += 1;
                    if row[r as usize].is_alive() {
                        a[pdest as usize] = r;
                        pdest += 1;
                    }
                }
                col[c].length = pdest - col[c].start;
            }
        }
        // Prepare to defragment the rows: the first entry of each live row is replaced by its row number.
        for r in 0..n_row as usize {
            if row[r].is_alive() {
                if row[r].length == 0 {
                    row[r].kill();
                } else {
                    let psrc = row[r].start as usize;
                    row[r].s2 = a[psrc]; // first_column
                    a[psrc] = ones_complement(r as i32);
                }
            }
        }
        // Defragment the rows.
        let mut psrc = pdest;
        while psrc < pfree {
            let entry = a[psrc as usize];
            psrc += 1;
            if entry < 0 {
                psrc -= 1;
                let r = ones_complement(a[psrc as usize]) as usize;
                a[psrc as usize] = row[r].s2;
                row[r].start = pdest;
                let length = row[r].length;
                for _ in 0..length {
                    let c = a[psrc as usize] as usize;
                    psrc += 1;
                    if col[c].is_alive() {
                        a[pdest as usize] = c as i32;
                        pdest += 1;
                    }
                }
                row[r].length = pdest - row[r].start;
            }
        }
        pdest
    }

    /// `Colamd::clear_mark`: the marks of the live rows to zero; the new `tag_mark`.
    fn clear_mark(n_row: i32, row: &mut [RowStructure]) -> i32 {
        for r in row.iter_mut().take(n_row as usize) {
            if r.is_alive() {
                r.s2 = 0;
            }
        }
        1
    }
}

/// `COLAMDOrdering::operator()` (Ordering.h): the column order of the `n_row` by `n_col` matrix with compressed columns
/// `columns` (`n_col + 1` offsets) of `rows`: element `i` is the column taken at step `i` (`p` in the original;
/// `perm.indices()(p(i)) = i`). `None` where the original's `compute_ordering` fails.
#[must_use]
pub fn colamd_ordering(n_row: usize, n_col: usize, columns: &[usize], rows: &[usize]) -> Option<Vec<usize>> {
    colamd_ordering_counted(n_row, n_col, columns, rows).map(|(order, _)| order)
}

/// [`colamd_ordering`] and the number of garbage collections (`stats[DefragCount]`).
#[must_use]
pub fn colamd_ordering_counted(
    n_row: usize,
    n_col: usize,
    columns: &[usize],
    rows: &[usize],
) -> Option<(Vec<usize>, usize)> {
    let n_row = i32::try_from(n_row).ok()?;
    let n_col = i32::try_from(n_col).ok()?;
    let columns = columns.iter().map(|&c| i32::try_from(c).ok()).collect::<Option<Vec<i32>>>()?;
    let rows = rows.iter().map(|&r| i32::try_from(r).ok()).collect::<Option<Vec<i32>>>()?;
    // `recommended` must fit the 32-bit index.
    let nnz = i64::from(columns.last().copied().unwrap_or(0));
    let need = 2 * nnz + 6 * (i64::from(n_col) + 1) + 4 * (i64::from(n_row) + 1) + i64::from(n_col) + nnz / 5;
    if need > i64::from(i32::MAX) {
        return None;
    }
    let (p, ngarbage) = algorithm::compute_ordering(n_row, n_col, &columns, &rows)?;
    let order = p.into_iter().map(|c| usize::try_from(c).ok()).collect::<Option<Vec<usize>>>()?;
    Some((order, usize::try_from(ngarbage).ok()?))
}
