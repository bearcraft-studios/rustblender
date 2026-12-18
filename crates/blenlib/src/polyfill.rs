// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/polyfill_2d.cc (v5.3.1), with the configuration the
// original builds: USE_CLIP_EVEN, USE_CONVEX_SKIP, USE_CLIP_SWEEP, USE_KDTREE,
// USE_KDTREE_INDEX_CACHE and USE_PRECOMPUTED_ISECT; and `axis_dominant_v3_to_m3_negate`,
// `ortho_basis_v3v3_v3`, `mul_v2_m3v3` and `cross_poly_v2` from math_geom.cc, math_vector.cc and
// math_matrix_c.cc, which the mesh tessellation projects n-gons with.

//! `BLI_polyfill_calc`: ear clipping of a single-boundary polygon into `n - 2` triangles.
//!
//! All triangles are always assigned, with distinct indices, even for degenerate input.
//! Self-intersections are degenerate (triangles will overlap). Holes can be made with key-holes
//! (the boundary doubling back on itself with exactly matching coordinates). Ears are clipped
//! alternately forwards and backwards (no lop-sided fans); concave corners are kept in a small
//! 2D kd-tree so each ear test only looks at points that can lie inside it.

use crate::Float3;

type Sign = i8;
const CONCAVE: Sign = -1;
const TANGENTIAL: Sign = 0;
const CONVEX: Sign = 1;

const UNSET: u32 = u32::MAX;

fn x(v: [f32; 2], axis: u8) -> f32 {
    if axis == 0 { v[0] } else { v[1] }
}

/// `signum_enum`.
fn signum(a: f32) -> Sign {
    if a > 0.0 {
        CONVEX
    } else if a == 0.0 {
        TANGENTIAL
    } else {
        CONCAVE
    }
}

/// `area_tri_signed_v2_alt_2x`.
fn area_tri_signed_alt_2x(v1: [f32; 2], v2: [f32; 2], v3: [f32; 2]) -> f32 {
    let d2 = [v2[0] - v1[0], v2[1] - v1[1]];
    let d3 = [v3[0] - v1[0], v3[1] - v1[1]];
    (d2[0] * d3[1]) - (d3[0] * d2[1])
}

/// `span_tri_v2_sign`.
fn span_tri_sign(v1: [f32; 2], v2: [f32; 2], v3: [f32; 2]) -> Sign {
    signum(area_tri_signed_alt_2x(v3, v2, v1))
}

/// `TriIsectPrecomputed`: edge vectors and constants for repeated point-in-triangle tests.
struct TriIsect {
    edge: [[f32; 2]; 3],
    c: [f32; 3],
}

impl TriIsect {
    fn new(vs: [[f32; 2]; 3]) -> TriIsect {
        let [a, b, c] = vs;
        let edge = [[b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]], [a[0] - c[0], a[1] - c[1]]];
        let cc = [
            (edge[0][0] * a[1]) - (a[0] * edge[0][1]),
            (edge[1][0] * b[1]) - (b[0] * edge[1][1]),
            (edge[2][0] * c[1]) - (c[0] * edge[2][1]),
        ];
        TriIsect { edge, c: cc }
    }

    /// Edge 1 (opposite `next` and `prev`) first: it fails most often.
    fn test(&self, co: [f32; 2]) -> bool {
        let (e, c) = (&self.edge, &self.c);
        ((e[1][1] * co[0]) - (e[1][0] * co[1]) + c[1] >= 0.0)
            && ((e[2][1] * co[0]) - (e[2][0] * co[1]) + c[2] >= 0.0)
            && ((e[0][1] * co[0]) - (e[0][0] * co[1]) + c[0] >= 0.0)
    }
}

#[derive(Clone, Copy)]
struct KdNode {
    neg: u32,
    pos: u32,
    index: u32,
    axis: u8,
    removed: bool,
    parent: u32,
}

/// `KDTree2D`: the concave corners, for intersection tests.
#[derive(Default)]
struct KdTree {
    nodes: Vec<KdNode>,
    root: u32,
    node_num: u32,
    /// Coordinate index to node.
    nodes_map: Vec<u32>,
}

#[derive(Clone, Copy)]
struct PolyIndex {
    next: u32,
    prev: u32,
    index: u32,
    sign: Sign,
    /// `PolyIndexFlag::IndexCacheDirty`.
    cache_dirty: bool,
    /// Vertex that last blocked this ear.
    index_last_hit: u32,
}

struct PolyFill<'a> {
    indices: Vec<PolyIndex>,
    /// The list's head (`pf->indices`).
    head: u32,
    coords: &'a [[f32; 2]],
    coords_num: u32,
    coords_num_concave: u32,
    tris: Vec<[u32; 3]>,
    kdtree: KdTree,
}

const NO_INDEX: PolyIndex =
    PolyIndex { next: 0, prev: 0, index: UNSET, sign: TANGENTIAL, cache_dirty: false, index_last_hit: UNSET };

impl KdTree {
    fn node(&self, i: u32) -> Option<&KdNode> {
        self.nodes.get(i as usize)
    }

    /// `kdtree2d_balance_recursive` over `nodes[start..start + num]`.
    fn balance(&mut self, start: usize, num: usize, axis: u8, coords: &[[f32; 2]]) -> u32 {
        if num == 0 {
            return UNSET;
        }
        if num == 1 {
            return start as u32;
        }
        let key = |nodes: &[KdNode], k: usize| -> f32 {
            nodes.get(start + k).and_then(|n| coords.get(n.index as usize)).map_or(f32::NAN, |&c| x(c, axis))
        };
        // Quick-sort style partition around the median.
        let (mut neg, mut pos, median) = (0usize, num - 1, num / 2);
        while pos > neg {
            let co = key(&self.nodes, pos);
            let mut i = neg.wrapping_sub(1);
            let mut j = pos;
            loop {
                // `while (key(++i) < co)`: stops at anything not less (NaN included).
                loop {
                    i = i.wrapping_add(1);
                    let less = key(&self.nodes, i).partial_cmp(&co) == Some(std::cmp::Ordering::Less);
                    if !less || i >= pos {
                        break;
                    }
                }
                // `while (key(--j) > co && j > neg)`.
                loop {
                    j -= 1;
                    let more = key(&self.nodes, j).partial_cmp(&co) == Some(std::cmp::Ordering::Greater);
                    if !more || j <= neg {
                        break;
                    }
                }
                if i >= j {
                    break;
                }
                self.swap_head(start + i, start + j);
            }
            self.swap_head(start + i, start + pos);
            if i >= median {
                pos = i.saturating_sub(1);
            }
            if i <= median {
                neg = i + 1;
            }
        }
        let next_axis = 1 - axis;
        let neg_child = self.balance(start, median, next_axis, coords);
        let pos_child = self.balance(start + median + 1, num - (median + 1), next_axis, coords);
        if let Some(n) = self.nodes.get_mut(start + median) {
            n.axis = axis;
            n.neg = neg_child;
            n.pos = pos_child;
        }
        (start + median) as u32
    }

    /// Swaps `KDTreeNode2D_head` (`neg`, `pos`, `index`).
    fn swap_head(&mut self, a: usize, b: usize) {
        let (Some(&na), Some(&nb)) = (self.nodes.get(a), self.nodes.get(b)) else { return };
        if let Some(n) = self.nodes.get_mut(a) {
            (n.neg, n.pos, n.index) = (nb.neg, nb.pos, nb.index);
        }
        if let Some(n) = self.nodes.get_mut(b) {
            (n.neg, n.pos, n.index) = (na.neg, na.pos, na.index);
        }
    }

    /// `kdtree2d_init_mapping`.
    fn init_mapping(&mut self) {
        for i in 0..self.nodes.len() {
            let Some(&n) = self.nodes.get(i) else { continue };
            for child in [n.neg, n.pos] {
                if let Some(c) = self.nodes.get_mut(child as usize) {
                    c.parent = i as u32;
                }
            }
            if let Some(m) = self.nodes_map.get_mut(n.index as usize) {
                *m = i as u32;
            }
        }
        if let Some(r) = self.nodes.get_mut(self.root as usize) {
            r.parent = UNSET;
        }
    }

    /// `kdtree2d_node_remove`: removes coordinate `index`, collapsing nodes left with one child.
    fn remove(&mut self, index: u32) {
        let Some(&first) = self.nodes_map.get(index as usize) else { return };
        let mut node_index = first;
        if node_index == UNSET {
            return;
        }
        if let Some(m) = self.nodes_map.get_mut(index as usize) {
            *m = UNSET;
        }
        self.node_num = self.node_num.saturating_sub(1);
        if let Some(n) = self.nodes.get_mut(node_index as usize) {
            n.removed = true;
        }
        while let Some(&node) = self.nodes.get(node_index as usize) {
            if node.parent == UNSET {
                break;
            }
            let child = if node.neg == UNSET {
                node.pos
            } else if node.pos == UNSET {
                node.neg
            } else {
                // Both children set: nothing to collapse.
                break;
            };
            let Some(parent) = self.nodes.get_mut(node.parent as usize) else { break };
            if parent.neg == node_index {
                parent.neg = child;
            } else {
                parent.pos = child;
            }
            let parent_removed = parent.removed;
            if let Some(c) = self.nodes.get_mut(child as usize) {
                c.parent = node.parent;
            }
            if !parent_removed {
                break;
            }
            node_index = node.parent;
        }
    }

    /// `kdtree2d_isect_tri_recursive`.
    fn isect_recursive(
        &self,
        coords: &[[f32; 2]],
        ind: [u32; 3],
        t: &TriIsect,
        center: [f32; 2],
        bounds: [[f32; 2]; 2],
        node_i: u32,
        depth: u32,
    ) -> u32 {
        let Some(node) = self.node(node_i) else { return UNSET };
        let co = coords.get(node.index as usize).copied().unwrap_or([f32::NAN; 2]);
        if !node.removed && t.test(co) && !ind.contains(&node.index) {
            return node.index;
        }
        if depth > 64 {
            return UNSET;
        }
        let axis = node.axis;
        let b = if axis == 0 { bounds[0] } else { bounds[1] };
        let neg = || {
            if node.neg != UNSET && x(co, axis) >= b[0] {
                self.isect_recursive(coords, ind, t, center, bounds, node.neg, depth + 1)
            } else {
                UNSET
            }
        };
        let pos = || {
            if node.pos != UNSET && x(co, axis) <= b[1] {
                self.isect_recursive(coords, ind, t, center, bounds, node.pos, depth + 1)
            } else {
                UNSET
            }
        };
        if x(center, axis) > x(co, axis) {
            let r = pos();
            if r == UNSET { neg() } else { r }
        } else {
            let r = neg();
            if r == UNSET { pos() } else { r }
        }
    }

    /// `kdtree2d_isect_tri`: a remaining concave corner inside the triangle `ind`, or `UNSET`.
    fn isect_tri(&self, coords: &[[f32; 2]], ind: [u32; 3]) -> u32 {
        let c = |i: u32| coords.get(i as usize).copied().unwrap_or([f32::NAN; 2]);
        let vs = [c(ind[0]), c(ind[1]), c(ind[2])];
        let min3 = |a: f32, b: f32, c: f32| {
            let mut m = a;
            for v in [b, c] {
                if v < m {
                    m = v;
                }
            }
            m
        };
        let max3 = |a: f32, b: f32, c: f32| {
            let mut m = a;
            for v in [b, c] {
                if m < v {
                    m = v;
                }
            }
            m
        };
        let bounds = [
            [min3(vs[0][0], vs[1][0], vs[2][0]), max3(vs[0][0], vs[1][0], vs[2][0])],
            [min3(vs[0][1], vs[1][1], vs[2][1]), max3(vs[0][1], vs[1][1], vs[2][1])],
        ];
        let center = [(vs[0][0] + vs[1][0] + vs[2][0]) * (1.0 / 3.0), (vs[0][1] + vs[1][1] + vs[2][1]) * (1.0 / 3.0)];
        let t = TriIsect::new(vs);
        self.isect_recursive(coords, ind, &t, center, bounds, self.root, 0)
    }

    /// `kdtree2d_isect_tri_single`: whether coordinate `test` is still a concave corner inside
    /// the triangle.
    fn isect_tri_single(&self, coords: &[[f32; 2]], ind: [u32; 3], test: u32) -> bool {
        if self.nodes_map.get(test as usize).is_none_or(|&m| m == UNSET) || ind.contains(&test) {
            return false;
        }
        let c = |i: u32| coords.get(i as usize).copied().unwrap_or([f32::NAN; 2]);
        TriIsect::new([c(ind[0]), c(ind[1]), c(ind[2])]).test(c(test))
    }
}

impl PolyFill<'_> {
    fn pi(&self, i: u32) -> PolyIndex {
        self.indices.get(i as usize).copied().unwrap_or(NO_INDEX)
    }

    fn pi_mut(&mut self, i: u32) -> Option<&mut PolyIndex> {
        self.indices.get_mut(i as usize)
    }

    fn co(&self, index: u32) -> [f32; 2] {
        self.coords.get(index as usize).copied().unwrap_or([f32::NAN; 2])
    }

    /// `pf_coord_sign_calc`.
    fn sign_calc(&mut self, i: u32) {
        let p = self.pi(i);
        let s = span_tri_sign(self.co(self.pi(p.prev).index), self.co(p.index), self.co(self.pi(p.next).index));
        if let Some(p) = self.pi_mut(i) {
            p.sign = s;
        }
    }

    /// `pf_coord_remove`.
    fn coord_remove(&mut self, i: u32) {
        let p = self.pi(i);
        if self.kdtree.node_num > 0 {
            self.kdtree.remove(p.index);
        }
        if let Some(n) = self.pi_mut(p.next) {
            n.prev = p.prev;
        }
        if let Some(n) = self.pi_mut(p.prev) {
            n.next = p.next;
        }
        if self.head == i {
            self.head = p.next;
        }
        self.coords_num = self.coords_num.saturating_sub(1);
    }

    /// `pf_ear_tip_cut`.
    fn ear_tip_cut(&mut self, i: u32) {
        let p = self.pi(i);
        let tri = [self.pi(p.prev).index, p.index, self.pi(p.next).index];
        self.tris.push(tri);
        self.coord_remove(i);
    }

    /// `pf_ear_tip_check`.
    fn ear_tip_check(&mut self, i: u32, sign_accept: Sign) -> bool {
        // Fast path for circles.
        if self.coords_num_concave == 0 {
            return true;
        }
        let p = self.pi(i);
        if p.sign != sign_accept {
            return false;
        }
        let ind = [p.index, self.pi(p.next).index, self.pi(p.prev).index];
        let cached = p.index_last_hit;
        if cached != UNSET {
            if !p.cache_dirty {
                // Triangle unchanged since caching: the last hit still blocks while it is in the tree.
                if self.kdtree.nodes_map.get(cached as usize).is_some_and(|&m| m != UNSET) {
                    return false;
                }
            } else if self.kdtree.isect_tri_single(self.coords, ind, cached) {
                if let Some(p) = self.pi_mut(i) {
                    p.cache_dirty = false;
                }
                return false;
            }
        }
        let hit = self.kdtree.isect_tri(self.coords, ind);
        if hit != UNSET {
            if let Some(p) = self.pi_mut(i) {
                p.index_last_hit = hit;
                p.cache_dirty = false;
            }
            return false;
        }
        true
    }

    /// `pf_ear_tip_find`: a good (convex) ear first, a tangential one second, any non-concave
    /// corner in desperation (degenerate polygons), else the last one looked at.
    fn ear_tip_find(&mut self, ear_init: u32, reverse: bool) -> u32 {
        let coords_num = self.coords_num;
        for sign_accept in [CONVEX, TANGENTIAL] {
            let mut ear = ear_init;
            for _ in 0..coords_num {
                if self.ear_tip_check(ear, sign_accept) {
                    return ear;
                }
                let p = self.pi(ear);
                ear = if reverse { p.prev } else { p.next };
            }
        }
        let mut ear = ear_init;
        for _ in 0..coords_num {
            let p = self.pi(ear);
            if p.sign != CONCAVE {
                return ear;
            }
            ear = p.next;
        }
        ear
    }

    /// `pf_triangulate`.
    fn triangulate(&mut self) {
        let mut ear_init = self.head;
        let mut reverse = false;
        while self.coords_num > 3 {
            let ear = self.ear_tip_find(ear_init, reverse);
            let p = self.pi(ear);
            if p.sign != CONVEX {
                self.coords_num_concave = self.coords_num_concave.saturating_sub(1);
            }
            let (prev, next) = (p.prev, p.next);
            self.ear_tip_cut(ear);
            for n in [prev, next] {
                if let Some(q) = self.pi_mut(n) {
                    q.cache_dirty = true;
                }
            }
            // The corners beside the clipped one may have changed type.
            for n in [prev, next] {
                if self.pi(n).sign != CONVEX {
                    self.sign_calc(n);
                    let q = self.pi(n);
                    if q.sign == CONVEX {
                        self.coords_num_concave = self.coords_num_concave.saturating_sub(1);
                        self.kdtree.remove(q.index);
                    }
                }
            }
            ear_init = if reverse { self.pi(prev).prev } else { self.pi(next).next };
            if self.pi(ear_init).sign != CONVEX {
                // Take the extra step: this ear isn't a good candidate.
                let q = self.pi(ear_init);
                ear_init = if reverse { q.prev } else { q.next };
                reverse = !reverse;
            }
        }
        if self.coords_num == 3 {
            let a = self.pi(self.head);
            let b = self.pi(a.next);
            let c = self.pi(b.next);
            self.tris.push([a.index, b.index, c.index]);
        }
    }
}

/// `cross_poly_v2`: twice the signed area (negative for counter-clockwise).
#[must_use]
pub fn cross_poly_v2(verts: &[[f32; 2]]) -> f32 {
    let Some(&last) = verts.last() else { return 0.0 };
    let mut prev = last;
    let mut cross = 0.0f32;
    for &curr in verts {
        cross += (prev[0] - curr[0]) * (curr[1] + prev[1]);
        prev = curr;
    }
    cross
}

/// `BLI_polyfill_calc`: triangulates `coords` into `coords.len() - 2` triangles of indices into
/// `coords`, appended to `out`. `coords_sign` is 1 for clockwise winding (in the original's
/// sense: `cross_poly_v2 <= 0`), -1 for the other, 0 to compute it.
pub fn polyfill_calc(coords: &[[f32; 2]], coords_sign: i32, out: &mut Vec<[u32; 3]>) {
    let n = coords.len();
    if n < 3 || n > u32::MAX as usize / 2 {
        return;
    }
    let n32 = n as u32;
    let sign = if coords_sign == 0 { if cross_poly_v2(coords) <= 0.0 { 1 } else { -1 } } else { coords_sign };
    // `polyfill_prepare`.
    let indices = (0..n32)
        .map(|i| PolyIndex {
            next: if i + 1 == n32 { 0 } else { i + 1 },
            prev: if i == 0 { n32 - 1 } else { i - 1 },
            index: if sign == 1 { i } else { n32 - 1 - i },
            ..NO_INDEX
        })
        .collect();
    let mut pf = PolyFill {
        indices,
        head: 0,
        coords,
        coords_num: n32,
        coords_num_concave: 0,
        tris: Vec::with_capacity(n - 2),
        kdtree: KdTree::default(),
    };
    for i in 0..n32 {
        pf.sign_calc(i);
        if pf.pi(i).sign != CONVEX {
            pf.coords_num_concave += 1;
        }
    }
    // `polyfill_calc`: the kd-tree of concave corners, when there are any.
    if pf.coords_num_concave > 0 {
        let nodes = pf
            .indices
            .iter()
            .filter(|p| p.sign != CONVEX)
            .map(|p| KdNode { neg: UNSET, pos: UNSET, index: p.index, axis: 0, removed: false, parent: UNSET })
            .collect::<Vec<_>>();
        pf.kdtree = KdTree { node_num: nodes.len() as u32, nodes, root: UNSET, nodes_map: vec![UNSET; n] };
        let num = pf.kdtree.nodes.len();
        pf.kdtree.root = pf.kdtree.balance(0, num, 0, coords);
        pf.kdtree.init_mapping();
    }
    pf.triangulate();
    out.extend_from_slice(&pf.tris);
}

/// `ortho_basis_v3v3_v3`: two unit vectors perpendicular to the unit vector `n`.
#[must_use]
pub fn ortho_basis_v3v3_v3(n: Float3) -> (Float3, Float3) {
    let f = n[0] * n[0] + n[1] * n[1];
    if f > f32::EPSILON {
        let d = 1.0 / f.sqrt();
        let n1 = [n[1] * d, -n[0] * d, 0.0];
        let n2 = [-n[2] * n1[1], n[2] * n1[0], n[0] * n1[1] - n[1] * n1[0]];
        (n1, n2)
    } else {
        // Degenerate case.
        ([if n[2] < 0.0 { -1.0 } else { 1.0 }, 0.0, 0.0], [0.0, 1.0, 0.0])
    }
}

/// `axis_dominant_v3_to_m3_negate` followed by `mul_v2_m3v3`: the 2D coordinates n-gons are
/// filled in, for a face with unit normal `normal` (as `mesh_calc_tessellation_for_face_impl`
/// projects them; the result winds so `coords_sign` 1 applies).
#[must_use]
pub fn project_to_plane(points: &[Float3], normal: Float3) -> Vec<[f32; 2]> {
    let (n1, n2) = ortho_basis_v3v3_v3([-normal[0], -normal[1], -normal[2]]);
    points
        .iter()
        .map(|a| [n1[0] * a[0] + n1[1] * a[1] + n1[2] * a[2], n2[0] * a[0] + n2[1] * a[1] + n2[2] * a[2]])
        .collect()
}

/// The fill the mesh tessellation uses for an n-gon already projected with [`project_to_plane`].
pub fn polyfill_2d(coords: &[[f32; 2]], out: &mut Vec<[u32; 3]>) {
    polyfill_calc(coords, 1, out);
}

#[cfg(test)]
mod tests {
    // Test polygons and checks from source/blender/blenlib/tests/BLI_polyfill_2d_test.cc
    // (SPDX-FileCopyrightText: 2023 Blender Authors, SPDX-License-Identifier: Apache-2.0).
    use super::*;
    use std::collections::HashMap;

    fn area_tri(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
        0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs()
    }

    /// `test_polyfill_simple`, `test_polyfill_topology`, `test_polyfill_winding` and
    /// `test_polyfill_area`.
    fn check(name: &str, poly: &[[f32; 2]], degenerate: bool) {
        let n = poly.len();
        let mut tris = Vec::new();
        polyfill_calc(poly, 0, &mut tris);
        assert_eq!(tris.len(), n - 2, "{name}: count");
        let mut used = vec![0; n];
        for t in &tris {
            for &v in t {
                used[v as usize] += 1;
            }
            assert!(t[0] != t[1] && t[1] != t[2] && t[2] != t[0], "{name}: {t:?}");
        }
        assert!(used.iter().all(|&u| u > 0), "{name}: unused corner");
        let mut edges: HashMap<(u32, u32), i32> = HashMap::new();
        for t in &tris {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
        assert_eq!(edges.len(), n + (n - 3), "{name}: edges");
        for i in 0..n as u32 {
            let j = (i + 1) % n as u32;
            assert_eq!(edges.get(&(i.min(j), i.max(j))), Some(&1), "{name}: boundary edge {i}");
        }
        assert!(edges.values().all(|&v| v == 1 || v == 2), "{name}");
        if !degenerate {
            let mut count = [0; 2];
            for t in &tris {
                let (a, b, c) = (poly[t[0] as usize], poly[t[1] as usize], poly[t[2] as usize]);
                let w = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
                if w.abs() > f32::EPSILON {
                    count[usize::from(w < 0.0)] += 1;
                }
            }
            assert!(count[0] == 0 || count[1] == 0, "{name}: winding {count:?}");
            let total = cross_poly_v2(poly).abs() * 0.5;
            let sum: f32 =
                tris.iter().map(|t| area_tri(poly[t[0] as usize], poly[t[1] as usize], poly[t[2] as usize])).sum();
            let eps = if total > 1.0 { total * 0.00001 } else { 0.00001 };
            assert!((total - sum).abs() <= eps, "{name}: area {total} vs {sum}");
        }
    }

    /// `test_polyfill_template_flip_sign`: the polygon mirrored on each axis. (The original's
    /// `test_polyfill_template_main` loops over rotations and reversals too, but hands the
    /// unrotated polygon to every pass, so these four are what it checks.)
    fn check_all(name: &str, poly: &[[f32; 2]], degenerate: bool) {
        for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
            let q: Vec<[f32; 2]> = poly.iter().map(|v| [v[0] * sx, v[1] * sy]).collect();
            check(name, &q, degenerate);
        }
    }

    #[test]
    fn simple_shapes() {
        check_all("TriangleCCW", &[[0.0, 0.0], [0.0, 1.0], [1.0, 0.0]], false);
        check_all("SquareCCW", &[[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]], false);
        check_all("Starfleet", &[[0.0, 0.0], [0.6, 0.4], [1.0, 0.0], [0.5, 1.0]], false);
        check_all("StarfleetDegenerate", &[[0.0, 0.0], [0.6, 0.4], [0.6, 0.4], [1.0, 0.0], [0.5, 1.0]], false);
        check_all("3Colinear", &[[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]], false);
        check_all("4Colinear", &[[0.0, 0.0], [1.0, 0.0], [2.0, 0.0], [3.0, 0.0]], false);
        check_all("UnorderedColinear", &[[0.0, 0.0], [1.0, 1.0], [2.0, 0.0], [3.0, 1.0], [4.0, 0.0]], false);
    }

    #[test]
    fn concave_shapes() {
        let plus: [[f32; 2]; 12] = [
            [1.0, 0.0],
            [2.0, 0.0],
            [2.0, 1.0],
            [3.0, 1.0],
            [3.0, 2.0],
            [2.0, 2.0],
            [2.0, 3.0],
            [1.0, 3.0],
            [1.0, 2.0],
            [0.0, 2.0],
            [0.0, 1.0],
            [1.0, 1.0],
        ];
        check_all("PlusShape", &plus, false);
        let star: [[f32; 2]; 8] =
            [[4.0, 0.0], [5.0, 3.0], [8.0, 4.0], [5.0, 5.0], [4.0, 8.0], [3.0, 5.0], [0.0, 4.0], [3.0, 3.0]];
        check_all("StarShape", &star, false);
        let u: [[f32; 2]; 10] = [
            [1.0, 0.0],
            [2.0, 0.0],
            [3.0, 1.0],
            [3.0, 3.0],
            [2.0, 3.0],
            [2.0, 1.0],
            [1.0, 1.0],
            [1.0, 3.0],
            [0.0, 3.0],
            [0.0, 1.0],
        ];
        check_all("UShape", &u, false);
        let spiral: [[f32; 2]; 16] = [
            [1.0, 0.0],
            [4.0, 0.0],
            [5.0, 1.0],
            [5.0, 4.0],
            [4.0, 5.0],
            [1.0, 5.0],
            [0.0, 4.0],
            [0.0, 3.0],
            [1.0, 2.0],
            [2.0, 2.0],
            [3.0, 3.0],
            [1.0, 3.0],
            [1.0, 4.0],
            [4.0, 4.0],
            [4.0, 1.0],
            [0.0, 1.0],
        ];
        check_all("Spiral", &spiral, false);
    }

    #[test]
    fn circles_fill_alternately() {
        // A regular 8-gon: all convex, filled from both ends in turn (no fan from one corner).
        let poly: Vec<[f32; 2]> = (0..8)
            .map(|i| {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                [a.cos(), a.sin()]
            })
            .collect();
        let mut tris = Vec::new();
        polyfill_calc(&poly, 0, &mut tris);
        assert_eq!(tris.len(), 6);
        let fan = tris.iter().all(|t| t.contains(&tris[0][0]));
        assert!(!fan, "{tris:?}");
    }
}
