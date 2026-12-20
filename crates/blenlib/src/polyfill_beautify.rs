// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/polyfill_2d_beautify.cc (v5.3.1).

//! Better triangles for a filled polygon: inner edges are turned as long as that makes the two
//! triangles beside them rounder.

use crate::Float3;
use crate::heap::Heap;
use crate::math_base::{max_ff, signum_i_ex};
use crate::math_geom::{axis_dominant_v3_to_m3, cross_tri_v2, cross_tri_v3};
use crate::math_vector::{add_v3, len_v2v2, normalize_v3};

const UNSET: u32 = u32::MAX;

/// `HalfEdge`.
#[derive(Clone, Copy, Debug)]
struct HalfEdge {
    v: u32,
    e_next: u32,
    e_radial: u32,
    base_index: u32,
}

const NO_EDGE: HalfEdge = HalfEdge { v: UNSET, e_next: UNSET, e_radial: UNSET, base_index: UNSET };

/// `BLI_polyfill_beautify_quad_rotate_calc_ex`: below zero when turning the edge from `v1`-`v3` to
/// `v2`-`v4` helps (`f32::MAX` when it can't be done), and the mean area of the triangles.
#[must_use]
pub fn quad_rotate_calc(v1: [f32; 2], v2: [f32; 2], v3: [f32; 2], v4: [f32; 2], lock_degenerate: bool) -> (f32, f32) {
    const EPS_ZERO_AREA: f32 = 1e-12;
    let area_2x_234 = cross_tri_v2(v2, v3, v4);
    let area_2x_241 = cross_tri_v2(v2, v4, v1);
    let area_2x_123 = cross_tri_v2(v1, v2, v3);
    let area_2x_134 = cross_tri_v2(v1, v3, v4);
    let area = (area_2x_234.abs() + area_2x_241.abs() + area_2x_123.abs() + area_2x_134.abs()) / 8.0;
    // The new triangles would overlap, or have no area.
    if (area_2x_123 >= 0.0) != (area_2x_134 >= 0.0) {
        return (f32::MAX, area);
    }
    if area_2x_123.abs() <= EPS_ZERO_AREA || area_2x_134.abs() <= EPS_ZERO_AREA {
        return (f32::MAX, area);
    }
    // The old ones do.
    if (area_2x_234 >= 0.0) != (area_2x_241 >= 0.0) {
        return (if lock_degenerate { f32::MAX } else { -f32::MAX }, area);
    }
    if area_2x_234.abs() <= EPS_ZERO_AREA || area_2x_241.abs() <= EPS_ZERO_AREA {
        return (-f32::MAX, area);
    }
    // Area over circumference, as a measure of roundness.
    let (len_12, len_23, len_34, len_41) = (len_v2v2(v1, v2), len_v2v2(v2, v3), len_v2v2(v3, v4), len_v2v2(v4, v1));
    let (len_13, len_24) = (len_v2v2(v1, v3), len_v2v2(v2, v4));
    let fac_24 = (area_2x_234.abs() / (len_23 + len_34 + len_24)) + (area_2x_241.abs() / (len_41 + len_12 + len_24));
    let fac_13 = (area_2x_123.abs() / (len_12 + len_23 + len_13)) + (area_2x_134.abs() / (len_34 + len_41 + len_13));
    (fac_24 - fac_13, area)
}

/// `BLI_polyfill_edge_calc_rotate_beauty__area`: [`quad_rotate_calc`] for a quad in space.
#[must_use]
pub fn edge_calc_rotate_beauty_area(v1: Float3, v2: Float3, v3: Float3, v4: Float3, lock_degenerate: bool) -> f32 {
    const EPS: f32 = 1e-5;
    let (no, no_scale) = normalize_v3(add_v3(cross_tri_v3(v2, v3, v4), cross_tri_v3(v2, v4, v1)));
    if no_scale == 0.0 {
        return f32::MAX;
    }
    let axis_mat = axis_dominant_v3_to_m3(no);
    let [v1, v2, v3, v4] = [v1, v2, v3, v4].map(|v| {
        let r = axis_mat.mul_v3(v);
        [r[0], r[1]]
    });
    // Both areas zero, or one the other way around: don't even try.
    let sides =
        signum_i_ex(cross_tri_v2(v2, v3, v4) / no_scale, EPS) + signum_i_ex(cross_tri_v2(v2, v4, v1) / no_scale, EPS);
    if sides == 0 { f32::MAX } else { quad_rotate_calc(v1, v2, v3, v4, lock_degenerate).0 }
}

struct Beautify<'a> {
    coords: &'a [[f32; 2]],
    edges: Vec<HalfEdge>,
    heap: Heap<u32>,
}

impl Beautify<'_> {
    fn e(&self, i: u32) -> HalfEdge {
        self.edges.get(i as usize).copied().unwrap_or(NO_EDGE)
    }

    /// `polyedge_rotate_beauty_calc`.
    fn rotate_calc(&self, e_a: HalfEdge) -> (f32, f32) {
        let e_b = self.e(e_a.e_radial);
        let opposite = |e: HalfEdge| self.e(self.e(e.e_next).e_next).v;
        let co = |v: u32| self.coords.get(v as usize).copied().unwrap_or([f32::NAN; 2]);
        quad_rotate_calc(co(opposite(e_a)), co(e_a.v), co(opposite(e_b)), co(e_b.v), false)
    }

    /// `polyedge_beauty_cost_update_single`.
    fn cost_update_single(&mut self, i: u32) {
        let e = self.e(i);
        if e.base_index == UNSET {
            return;
        }
        let (cost, area) = self.rotate_calc(e);
        // Clearly better only: rounding must not turn an edge back and forth.
        if cost < -1e-6 * max_ff(area, 1.0) {
            self.heap.insert_or_update(e.base_index, cost, i);
        } else {
            self.heap.remove(e.base_index);
        }
    }

    /// `polyedge_rotate`, then `polyedge_beauty_cost_update` of the four edges around.
    fn rotate(&mut self, i0: u32) {
        let i1 = self.e(i0).e_next;
        let i2 = self.e(i1).e_next;
        let i3 = self.e(i0).e_radial;
        let i4 = self.e(i3).e_next;
        let i5 = self.e(i4).e_next;
        let (v0, v3) = (self.e(i5).v, self.e(i2).v);
        for (i, next, v) in
            [(i0, i2, Some(v0)), (i1, i3, None), (i2, i4, None), (i3, i5, Some(v3)), (i4, i0, None), (i5, i1, None)]
        {
            if let Some(e) = self.edges.get_mut(i as usize) {
                e.e_next = next;
                e.v = v.unwrap_or(e.v);
            }
        }
        for side in [i0, i3] {
            let a = self.e(side).e_next;
            let b = self.e(a).e_next;
            self.cost_update_single(a);
            self.cost_update_single(b);
        }
    }
}

/// `BLI_polyfill_beautify`: improves the triangles [`crate::polyfill::polyfill_calc`] made of
/// `coords`, in place.
pub fn polyfill_beautify(coords: &[[f32; 2]], tris: &mut [[u32; 3]]) {
    let Some(coord_last) = (coords.len() as u32).checked_sub(1) else { return };
    let mut edges = vec![NO_EDGE; tris.len() * 3];
    // Every inner edge twice, sorted so that its two halves are neighbours.
    let mut order: Vec<(u32, u32, u32)> = Vec::with_capacity(tris.len() * 2);
    for (t, tri) in (0u32..).zip(tris.iter()) {
        for (prev, curr) in [(2, 0), (0, 1), (1, 2)] {
            let [a, b] = [prev, curr].map(|j: u32| tri.get(j as usize).copied().unwrap_or(0));
            let e_prev = t * 3 + prev;
            if let Some(e) = edges.get_mut(e_prev as usize) {
                (e.v, e.e_next) = (a, t * 3 + curr);
            }
            let (a, b) = (a.min(b), a.max(b));
            // `is_boundary_edge`.
            if !(a + 1 == b || (a == 0 && b == coord_last)) {
                order.push((a, b, e_prev));
            }
        }
    }
    order.sort_unstable();
    for (base_index, pair) in (0u32..).zip(order.as_chunks::<2>().0) {
        for (one, other) in [(pair[0].2, pair[1].2), (pair[1].2, pair[0].2)] {
            if let Some(e) = edges.get_mut(one as usize) {
                (e.e_radial, e.base_index) = (other, base_index);
            }
        }
    }
    let mut b = Beautify { coords, edges, heap: Heap::new() };
    for i in 0..b.edges.len() as u32 {
        let e = b.e(i);
        if e.e_radial < i {
            let (cost, _) = b.rotate_calc(e);
            if cost < 0.0 {
                b.heap.insert_or_update(e.base_index, cost, i);
            }
        }
    }
    while let Some(i) = b.heap.pop_min() {
        b.rotate(i);
    }
    // The triangles, in the order their first half edge is met.
    let mut out = tris.iter_mut();
    for i in 0..b.edges.len() as u32 {
        if b.e(i).v == UNSET {
            continue;
        }
        let Some(tri) = out.next() else { return };
        let mut at = i;
        for v in tri {
            *v = b.e(at).v;
            let next = b.e(at).e_next;
            if let Some(e) = b.edges.get_mut(at as usize) {
                e.v = UNSET;
            }
            at = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::polyfill::polyfill_calc;

    /// A strip filled corner by corner has slivers; beautified it has none, and covers the same.
    #[test]
    fn slivers_go_away() {
        let top = (0..20).map(|i| [i as f32, 0.0]);
        let bottom = (0..20).rev().map(|i| [i as f32, 1.0]);
        let coords: Vec<[f32; 2]> = top.chain(bottom).collect();
        let mut tris = Vec::new();
        polyfill_calc(&coords, 0, &mut tris);
        let quality = |tris: &[[u32; 3]]| {
            tris.iter()
                .map(|t| {
                    let [a, b, c] = t.map(|i| coords[i as usize]);
                    let round = len_v2v2(a, b) + len_v2v2(b, c) + len_v2v2(c, a);
                    (cross_tri_v2(a, b, c).abs(), round)
                })
                .fold((0.0, 0.0), |(s, m), (area, round)| (s + area, f32::max(m, round)))
        };
        let (area, _) = quality(&tris);
        let n = tris.len();
        polyfill_beautify(&coords, &mut tris);
        let (area_after, longest) = quality(&tris);
        assert_eq!((tris.len(), n), (38, 38));
        assert!((area - area_after).abs() < 1e-4, "{area} {area_after}");
        assert!(longest < 3.5, "{longest}");
    }
}
