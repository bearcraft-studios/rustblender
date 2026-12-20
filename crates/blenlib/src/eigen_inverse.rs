// SPDX-FileCopyrightText: 2001 Intel Corporation
// SPDX-FileCopyrightText: 2009 Benoit Jacob
// SPDX-FileCopyrightText: 2010 Gael Guennebaud
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: MPL-2.0
//
// After the 4x4 inverse and determinant of Eigen 3.4 (Eigen/src/LU/arch/InverseSize4.h and
// Determinant.h), which the original inverts its matrices with (`EIG_invert_m4_m4`): the same
// operations in the same order, on plain arrays instead of SIMD registers.

//! The inverse of a 4x4 matrix out of its four 2x2 blocks, with the rounding of the library the
//! original uses.

type V4 = [f32; 4];

#[inline(always)]
fn mul(a: V4, b: V4) -> V4 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

#[inline(always)]
fn add(a: V4, b: V4) -> V4 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

#[inline(always)]
fn sub(a: V4, b: V4) -> V4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

#[inline(always)]
fn scale(a: V4, f: f32) -> V4 {
    [a[0] * f, a[1] * f, a[2] * f, a[3] * f]
}

/// The determinant of a 2x2 block stored as `[m00, m01, m10, m11]`.
#[inline(always)]
fn det2(m: V4) -> f32 {
    m[3] * m[0] - m[1] * m[2]
}

/// `adjugate(a) * b` of two 2x2 blocks.
#[inline(always)]
fn adj_mul(a: V4, b: V4) -> V4 {
    sub(mul([a[3], a[3], a[0], a[0]], b), mul([a[1], a[1], a[2], a[2]], [b[2], b[3], b[0], b[1]]))
}

/// `c * ab` of two 2x2 blocks.
#[inline(always)]
fn block_mul(m: V4, v: V4) -> V4 {
    add(
        mul([m[0], m[0], m[2], m[2]], [v[0], v[1], v[0], v[1]]),
        mul([m[1], m[1], m[3], m[3]], [v[2], v[3], v[2], v[3]]),
    )
}

/// `m * adjugate(v)` of two 2x2 blocks.
#[inline(always)]
fn mul_adj(m: V4, v: V4) -> V4 {
    sub(mul(m, [v[3], v[0], v[3], v[0]]), mul([m[1], m[0], m[3], m[2]], [v[2], v[1], v[2], v[1]]))
}

/// The determinant the original tests for zero before it inverts.
fn determinant(m: &[V4; 4]) -> f32 {
    let d2 = |a: &V4, b: &V4| a[0] * b[1] - b[0] * a[1];
    let d3 = |a: f32, da: f32, b: f32, db: f32, c: f32, dc: f32| a * da + (-b * db + c * dc);
    // `m(row, col)` there is `m[col][row]` here, and it is the rows that are paired.
    let [c0, c1, c2, c3] = m;
    let r0 = [c0[0], c1[0], c2[0], c3[0]];
    let r1 = [c0[1], c1[1], c2[1], c3[1]];
    let r2 = [c0[2], c1[2], c2[2], c3[2]];
    let r3 = [c0[3], c1[3], c2[3], c3[3]];
    let (d01, d02, d03) = (d2(&r0, &r1), d2(&r0, &r2), d2(&r0, &r3));
    let (d12, d13, d23) = (d2(&r1, &r2), d2(&r1, &r3), d2(&r2, &r3));
    let e0 = d3(r1[2], d23, r2[2], d13, r3[2], d12);
    let e1 = d3(r0[2], d23, r2[2], d03, r3[2], d02);
    let e2 = d3(r0[2], d13, r1[2], d03, r3[2], d01);
    let e3 = d3(r0[2], d12, r1[2], d02, r2[2], d01);
    (-r0[3] * e0 + r1[3] * e1) + (-r2[3] * e2 + r3[3] * e3)
}

/// The inverse of `m[col][row]`, or `None` when the determinant is zero.
#[must_use]
pub fn invert_m4(m: &[V4; 4]) -> Option<[V4; 4]> {
    let check = determinant(m);
    if check == 0.0 || check.is_nan() {
        return None;
    }
    let [l1, l2, l3, l4] = *m;
    let a = [l1[0], l1[1], l2[0], l2[1]];
    let b = [l1[2], l1[3], l2[2], l2[3]];
    let c = [l3[0], l3[1], l4[0], l4[1]];
    let d = [l3[2], l3[3], l4[2], l4[3]];
    let ab = adj_mul(a, b);
    let dc = adj_mul(d, c);
    let (da, db, dct, dd) = (det2(a), det2(b), det2(c), det2(d));
    let t = mul([dc[0], dc[2], dc[1], dc[3]], ab);
    let trace = (t[0] + t[2]) + (t[1] + t[3]);
    let det = (da * dd + db * dct) - trace;
    let rd = 1.0 / det;
    let id = sub(scale(d, da), block_mul(c, ab));
    let ia = sub(scale(a, dd), block_mul(b, dc));
    let ib = sub(scale(c, db), mul_adj(d, ab));
    let ic = sub(scale(b, dct), mul_adj(a, dc));
    let sign = [rd, -rd, -rd, rd];
    let (ia, ib, ic, id) = (mul(ia, sign), mul(ib, sign), mul(ic, sign), mul(id, sign));
    Some([
        [ia[3], ia[1], ib[3], ib[1]],
        [ia[2], ia[0], ib[2], ib[0]],
        [ic[3], ic[1], id[3], id[1]],
        [ic[2], ic[0], id[2], id[0]],
    ])
}
