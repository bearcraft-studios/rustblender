// SPDX-FileCopyrightText: 2008-2014 Gael Guennebaud
// SPDX-FileCopyrightText: 2009-2010 Benoit Jacob
// SPDX-FileCopyrightText: 2013-2014 Gauthier Brun
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: MPL-2.0
//
// After Eigen 3.4 (Eigen/src/SVD/JacobiSVD.h, Eigen/src/QR/ColPivHouseholderQR.h,
// Eigen/src/Householder/Householder.h and Eigen/src/Jacobi/Jacobi.h), which the original takes
// matrices apart with: the same steps in the same order. Where several singular values are equal,
// which vectors come out depends on those steps, and the solver's damping on the vectors.

//! Singular value decompositions with the results of the library the original uses: rotations of
//! pairs of rows and columns until what is left is diagonal; before that, for matrices with more rows
//! than columns, a QR decomposition with the largest column first.

/// What both kinds of numbers have.
trait Real:
    Copy
    + PartialOrd
    + std::ops::Add<Output = Self>
    + std::ops::Sub<Output = Self>
    + std::ops::Mul<Output = Self>
    + std::ops::Div<Output = Self>
    + std::ops::Neg<Output = Self>
{
    const ZERO: Self;
    const ONE: Self;
    /// The smallest normal number.
    const MIN: Self;
    fn root(self) -> Self;
    fn size(self) -> Self;
}

macro_rules! real {
    ($($t:ident),+) => { $(
        impl Real for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const MIN: Self = $t::MIN_POSITIVE;
            fn root(self) -> Self {
                self.sqrt()
            }
            fn size(self) -> Self {
                self.abs()
            }
        }
    )+ };
}
real!(f32, f64);

/// `std::max` as the library has it.
fn larger<T: Real>(a: T, b: T) -> T {
    if a < b { b } else { a }
}

/// A matrix of any size, column by column.
#[derive(Clone, Debug, Default)]
pub struct MatrixX {
    rows: usize,
    cols: usize,
    data: Vec<f64>,
}

impl MatrixX {
    #[must_use]
    pub fn zeros(rows: usize, cols: usize) -> MatrixX {
        MatrixX { rows, cols, data: vec![0.0; rows * cols] }
    }

    #[must_use]
    pub fn identity(rows: usize, cols: usize) -> MatrixX {
        let mut m = MatrixX::zeros(rows, cols);
        (0..rows.min(cols)).for_each(|i| m.set(i, i, 1.0));
        m
    }

    #[must_use]
    pub fn rows(&self) -> usize {
        self.rows
    }

    #[must_use]
    pub fn cols(&self) -> usize {
        self.cols
    }

    #[must_use]
    pub fn at(&self, row: usize, col: usize) -> f64 {
        self.data.get(col * self.rows + row).copied().unwrap_or(0.0)
    }

    pub fn set(&mut self, row: usize, col: usize, v: f64) {
        if let Some(x) = self.data.get_mut(col * self.rows + row) {
            *x = v;
        }
    }

    #[must_use]
    pub fn col(&self, j: usize) -> &[f64] {
        self.data.get(j * self.rows..(j + 1) * self.rows).unwrap_or(&[])
    }

    pub fn col_mut(&mut self, j: usize) -> &mut [f64] {
        self.data.get_mut(j * self.rows..(j + 1) * self.rows).unwrap_or(&mut [])
    }

    /// Two different columns at once.
    fn two_cols(&mut self, p: usize, q: usize) -> (&mut [f64], &mut [f64]) {
        let (a, b) = (p.min(q), p.max(q));
        let (before, after) = self.data.split_at_mut(b * self.rows);
        let first = before.get_mut(a * self.rows..(a + 1) * self.rows).unwrap_or(&mut []);
        let second = after.get_mut(..self.rows).unwrap_or(&mut []);
        if p < q { (first, second) } else { (second, first) }
    }

    fn swap_cols(&mut self, p: usize, q: usize) {
        if p != q {
            let (a, b) = self.two_cols(p, q);
            a.swap_with_slice(b);
        }
    }

    #[must_use]
    pub fn transposed(&self) -> MatrixX {
        let mut t = MatrixX::zeros(self.cols, self.rows);
        for j in 0..self.cols {
            for (i, v) in self.col(j).iter().enumerate() {
                t.set(j, i, *v);
            }
        }
        t
    }

    #[must_use]
    pub fn mul(&self, b: &MatrixX) -> MatrixX {
        let mut out = MatrixX::zeros(self.rows, b.cols);
        for j in 0..b.cols {
            for (k, f) in b.col(j).iter().enumerate() {
                for (o, v) in out.col_mut(j).iter_mut().zip(self.col(k)) {
                    *o += v * f;
                }
            }
        }
        out
    }
}

fn norm(v: &[f64]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// `makeHouseholderInPlace`: the reflection that turns a column into its first axis. Returns its
/// factor and the length that is left.
fn make_householder(col: &mut [f64]) -> (f64, f64) {
    let Some((first, tail)) = col.split_first_mut() else { return (0.0, 0.0) };
    let c0 = *first;
    let tail_sq_norm: f64 = tail.iter().map(|x| x * x).sum();
    if tail_sq_norm <= f64::MIN_POSITIVE {
        tail.fill(0.0);
        return (0.0, c0);
    }
    let beta = (c0 * c0 + tail_sq_norm).sqrt();
    let beta = if c0 >= 0.0 { -beta } else { beta };
    tail.iter_mut().for_each(|x| *x /= c0 - beta);
    ((beta - c0) / beta, beta)
}

/// `applyHouseholderOnTheLeft` on one column. `essential`: the reflection without its first 1.
fn apply_householder(col: &mut [f64], essential: &[f64], tau: f64) {
    let Some((first, tail)) = col.split_first_mut() else { return };
    if tau == 0.0 {
        return;
    }
    let tmp = tail.iter().zip(essential).map(|(a, b)| a * b).sum::<f64>() + *first;
    *first -= tau * tmp;
    for (x, e) in tail.iter_mut().zip(essential) {
        *x -= tau * e * tmp;
    }
}

/// `ColPivHouseholderQR`: reflections below the diagonal, R above it, and the order of the columns.
struct Qr {
    qr: MatrixX,
    coeffs: Vec<f64>,
    permutation: Vec<usize>,
}

/// The first of the largest values.
fn largest(values: &[f64]) -> Option<(usize, f64)> {
    let mut best: Option<(usize, f64)> = None;
    for (i, v) in values.iter().enumerate() {
        if best.is_none_or(|(_, b)| *v > b) {
            best = Some((i, *v));
        }
    }
    best
}

fn col_piv_householder_qr(mut qr: MatrixX) -> Qr {
    let (rows, cols) = (qr.rows, qr.cols);
    let mut direct: Vec<f64> = (0..cols).map(|j| norm(qr.col(j))).collect();
    let mut updated = direct.clone();
    let threshold = f64::EPSILON.sqrt();
    let mut permutation: Vec<usize> = (0..cols).collect();
    let mut coeffs = Vec::with_capacity(cols);
    for k in 0..cols.min(rows) {
        let biggest = k + largest(updated.get(k..).unwrap_or(&[])).map_or(0, |(i, _)| i);
        qr.swap_cols(k, biggest);
        updated.swap(k, biggest);
        direct.swap(k, biggest);
        permutation.swap(k, biggest);
        let (tau, beta) = make_householder(qr.col_mut(k).get_mut(k..).unwrap_or(&mut []));
        coeffs.push(tau);
        qr.set(k, k, beta);
        let essential = qr.col(k).get(k + 1..).unwrap_or(&[]).to_vec();
        for (j, (updated, direct)) in updated.iter_mut().zip(&mut direct).enumerate().skip(k + 1) {
            apply_householder(qr.col_mut(j).get_mut(k..).unwrap_or(&mut []), &essential, tau);
            // The length of the rest of the column, from the length before where that is precise.
            if *updated != 0.0 {
                let temp = qr.at(k, j).abs() / *updated;
                let temp = ((1.0 + temp) * (1.0 - temp)).max(0.0);
                if temp * (*updated / *direct) * (*updated / *direct) <= threshold {
                    *direct = norm(qr.col(j).get(k + 1..).unwrap_or(&[]));
                    *updated = *direct;
                } else {
                    *updated *= temp.sqrt();
                }
            }
        }
    }
    Qr { qr, coeffs, permutation }
}

/// `JacobiRotation`: a turn in the plane of two rows or columns.
#[derive(Clone, Copy)]
struct Rotation<T> {
    c: T,
    s: T,
}

impl<T: Real> Rotation<T> {
    const IDENTITY: Self = Rotation { c: T::ONE, s: T::ZERO };

    /// `makeJacobi`: what makes the symmetric matrix `x y, y z` diagonal.
    fn make_jacobi(x: T, y: T, z: T) -> Self {
        let deno = (T::ONE + T::ONE) * y.size();
        if deno < T::MIN {
            return Self::IDENTITY;
        }
        let tau = (x - z) / deno;
        let w = (tau * tau + T::ONE).root();
        let t = if tau > T::ZERO { T::ONE / (tau + w) } else { T::ONE / (tau - w) };
        let sign_t = if t > T::ZERO { T::ONE } else { -T::ONE };
        let n = T::ONE / (t * t + T::ONE).root();
        Rotation { c: n, s: -sign_t * (y / y.size()) * t.size() * n }
    }

    fn transposed(self) -> Self {
        Rotation { c: self.c, s: -self.s }
    }

    fn mul(self, b: Self) -> Self {
        Rotation { c: self.c * b.c - self.s * b.s, s: self.c * b.s + self.s * b.c }
    }

    /// `apply_rotation_in_the_plane`.
    fn apply(self, x: &mut T, y: &mut T) {
        let (a, b) = (*x, *y);
        *x = self.c * a + self.s * b;
        *y = -self.s * a + self.c * b;
    }

    fn is_identity(self) -> bool {
        self.c == T::ONE && self.s == T::ZERO
    }

    /// `real_2x2_jacobi_svd`: the rotations of two rows and of two columns that make `a b, c d`
    /// diagonal.
    fn of_2x2([mut a, mut b, mut c, mut d]: [T; 4]) -> (Self, Self) {
        // First make it symmetric.
        let (t, diff) = (a + d, c - b);
        let rot1 = if diff.size() < T::MIN {
            Self::IDENTITY
        } else {
            let u = t / diff;
            let tmp = (T::ONE + u * u).root();
            Rotation { c: u / tmp, s: T::ONE / tmp }
        };
        if !rot1.is_identity() {
            rot1.apply(&mut a, &mut c);
            rot1.apply(&mut b, &mut d);
        }
        let right = Self::make_jacobi(a, b, d);
        (rot1.mul(right.transposed()), right)
    }
}

impl Rotation<f64> {
    /// `applyOnTheLeft`: turns two rows.
    fn on_the_left(self, m: &mut MatrixX, p: usize, q: usize) {
        if self.is_identity() {
            return;
        }
        for j in 0..m.cols {
            let (mut x, mut y) = (m.at(p, j), m.at(q, j));
            self.apply(&mut x, &mut y);
            m.set(p, j, x);
            m.set(q, j, y);
        }
    }

    /// `applyOnTheRight`: turns two columns.
    fn on_the_right(self, m: &mut MatrixX, p: usize, q: usize) {
        let r = self.transposed();
        if r.is_identity() {
            return;
        }
        let (a, b) = m.two_cols(p, q);
        a.iter_mut().zip(b).for_each(|(x, y)| r.apply(x, y));
    }
}

/// Three columns.
type Columns = [[f32; 3]; 3];

/// Turns two columns of a 3x3 matrix.
fn turn_columns(m: &mut Columns, (p, q): (usize, usize), r: Rotation<f32>) {
    if r.is_identity() {
        return;
    }
    if let Ok([a, b]) = m.get_disjoint_mut([p, q]) {
        a.iter_mut().zip(b).for_each(|(x, y)| r.apply(x, y));
    }
}

/// `EIG_svd_square_matrix` for a 3x3 matrix, by columns: `M = U * diag(S) * V^T`, with the singular
/// values from the largest down.
#[must_use]
pub fn svd_3x3(m: &Columns) -> (Columns, [f32; 3], Columns) {
    const ONE: Columns = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let (mut u, mut v) = (ONE, ONE);
    let mut scale = m.iter().flatten().fold(0.0, |s, x| larger(s, x.abs()));
    if !scale.is_finite() || m.iter().flatten().any(|x| x.is_nan()) {
        return (u, [f32::NAN; 3], v);
    }
    if scale == 0.0 {
        scale = 1.0;
    }
    let mut work = m.map(|c| c.map(|x| x / scale));
    let at = |m: &Columns, row: usize, col: usize| m.get(col).and_then(|c| c.get(row)).copied().unwrap_or(0.0);
    let mut max_diag = larger(larger(work[0][0].abs(), work[1][1].abs()), work[2][2].abs());
    let mut finished = false;
    while !finished {
        finished = true;
        for pair in [(1, 0), (2, 0), (2, 1)] {
            let (p, q) = pair;
            let threshold = larger(f32::MIN_POSITIVE, 2.0 * f32::EPSILON * max_diag);
            if at(&work, p, q).abs() <= threshold && at(&work, q, p).abs() <= threshold {
                continue;
            }
            finished = false;
            let (left, right) = Rotation::of_2x2([at(&work, p, p), at(&work, p, q), at(&work, q, p), at(&work, q, q)]);
            if !left.is_identity() {
                for c in &mut work {
                    if let Ok([x, y]) = c.get_disjoint_mut([p, q]) {
                        left.apply(x, y);
                    }
                }
            }
            turn_columns(&mut u, pair, left);
            turn_columns(&mut work, pair, right.transposed());
            turn_columns(&mut v, pair, right.transposed());
            max_diag = larger(max_diag, larger(at(&work, p, p).abs(), at(&work, q, q).abs()));
        }
    }
    let mut s = [work[0][0], work[1][1], work[2][2]];
    for (s, u) in s.iter_mut().zip(&mut u) {
        if *s < 0.0 {
            *u = u.map(|x| -x);
        }
        *s = s.abs() * scale;
    }
    for i in 0..3 {
        // The first of the largest of the rest.
        let rest = s.get(i..).unwrap_or(&[]).iter();
        let Some((pos, max)) = rest.enumerate().fold(None, |best: Option<(usize, f32)>, (k, &x)| match best {
            Some((_, b)) if x <= b => best,
            _ => Some((k, x)),
        }) else {
            break;
        };
        if max == 0.0 {
            break;
        }
        s.swap(i, i + pos);
        u.swap(i, i + pos);
        v.swap(i, i + pos);
    }
    (u, s, v)
}

/// `M = U * diag(S) * V^T`, with the singular values from the largest down.
#[derive(Clone, Debug, Default)]
pub struct Svd {
    pub u: MatrixX,
    pub singular_values: Vec<f64>,
    pub v: MatrixX,
}

/// `JacobiSVD` with thin U and V. The matrix must have at least as many rows as columns. `None`
/// when a number in it is not finite.
#[must_use]
pub fn jacobi_svd(m: &MatrixX) -> Option<Svd> {
    let (rows, cols) = (m.rows, m.cols);
    let mut scale = 0.0f64;
    for x in &m.data {
        if !x.is_finite() {
            return None;
        }
        scale = scale.max(x.abs());
    }
    if scale == 0.0 {
        scale = 1.0;
    }
    let mut scaled = m.clone();
    scaled.data.iter_mut().for_each(|x| *x /= scale);

    // The QR decomposition, when the matrix isn't square.
    let (mut work, mut u, mut v) = if rows == cols {
        (scaled, MatrixX::identity(rows, cols), MatrixX::identity(cols, cols))
    } else {
        let Qr { qr, coeffs, permutation } = col_piv_householder_qr(scaled);
        let mut r = MatrixX::zeros(cols, cols);
        for j in 0..cols {
            (0..=j).for_each(|i| r.set(i, j, qr.at(i, j)));
        }
        let mut u = MatrixX::identity(rows, cols);
        for (k, tau) in coeffs.iter().enumerate().rev() {
            let essential = qr.col(k).get(k + 1..).unwrap_or(&[]);
            for j in 0..cols {
                apply_householder(u.col_mut(j).get_mut(k..).unwrap_or(&mut []), essential, *tau);
            }
        }
        let mut v = MatrixX::zeros(cols, cols);
        permutation.iter().enumerate().for_each(|(i, p)| v.set(*p, i, 1.0));
        (r, u, v)
    };

    // The rotations.
    let precision = 2.0 * f64::EPSILON;
    let mut max_diag = (0..cols).fold(0.0f64, |m, i| m.max(work.at(i, i).abs()));
    let mut finished = false;
    while !finished {
        finished = true;
        for p in 1..cols {
            for q in 0..p {
                let threshold = f64::MIN_POSITIVE.max(precision * max_diag);
                if work.at(p, q).abs() <= threshold && work.at(q, p).abs() <= threshold {
                    continue;
                }
                finished = false;
                let (left, right) = Rotation::of_2x2([work.at(p, p), work.at(p, q), work.at(q, p), work.at(q, q)]);
                left.on_the_left(&mut work, p, q);
                left.transposed().on_the_right(&mut u, p, q);
                right.on_the_right(&mut work, p, q);
                right.on_the_right(&mut v, p, q);
                max_diag = max_diag.max(work.at(p, p).abs()).max(work.at(q, q).abs());
            }
        }
    }

    // The singular values are positive, and sorted.
    let mut singular_values = Vec::with_capacity(cols);
    for i in 0..cols {
        let a = work.at(i, i);
        singular_values.push(a.abs() * scale);
        if a < 0.0 {
            u.col_mut(i).iter_mut().for_each(|x| *x = -*x);
        }
    }
    for i in 0..cols {
        let Some((pos, max)) = largest(singular_values.get(i..).unwrap_or(&[])) else { break };
        if max == 0.0 {
            break;
        }
        singular_values.swap(i, i + pos);
        u.swap_cols(i, i + pos);
        v.swap_cols(i, i + pos);
    }
    Some(Svd { u, singular_values, v })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers that look random.
    fn made(rows: usize, cols: usize, seed: u64) -> MatrixX {
        let mut m = MatrixX::zeros(rows, cols);
        let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        for v in &mut m.data {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            *v = (x % 2000) as f64 / 1000.0 - 1.0;
        }
        m
    }

    fn product(svd: &Svd) -> MatrixX {
        let mut us = svd.u.clone();
        for (j, s) in svd.singular_values.iter().enumerate() {
            us.col_mut(j).iter_mut().for_each(|x| *x *= s);
        }
        us.mul(&svd.v.transposed())
    }

    #[test]
    fn matrices_come_apart_and_together() {
        for (rows, cols) in [(3, 3), (6, 3), (12, 6), (9, 9), (30, 3), (4, 1)] {
            for seed in 0..20 {
                let mut m = made(rows, cols, seed);
                // Also columns that depend on others, and empty ones.
                if seed % 3 == 1 && cols > 1 {
                    let c = m.col(0).to_vec();
                    m.col_mut(1).copy_from_slice(&c);
                } else if seed % 3 == 2 {
                    m.col_mut(cols - 1).fill(0.0);
                }
                let svd = jacobi_svd(&m).unwrap();
                let back = product(&svd);
                assert!(m.data.iter().zip(&back.data).all(|(a, b)| (a - b).abs() < 1e-13), "{rows}x{cols} {seed}");
                assert!(svd.singular_values.windows(2).all(|s| s[0] >= s[1] && s[1] >= 0.0));
                let vtv = svd.v.transposed().mul(&svd.v);
                let one = MatrixX::identity(cols, cols);
                assert!(vtv.data.iter().zip(&one.data).all(|(a, b)| (a - b).abs() < 1e-13));
            }
        }
        assert!(jacobi_svd(&MatrixX::zeros(3, 2)).unwrap().singular_values.iter().all(|s| *s == 0.0));
        let mut m = MatrixX::zeros(2, 2);
        m.set(0, 0, f64::NAN);
        assert!(jacobi_svd(&m).is_none());
    }
}
