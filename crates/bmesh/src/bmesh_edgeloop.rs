// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/intern/bmesh_edgeloop.cc (v5.3.1).

//! Chains of edges as lists of vertices, to bridge, fill and space them.

use crate::bmesh_class::{BM_ELEM_INTERNAL_TAG, BM_VERT, BMesh, EdgeId, VertId};
use crate::math_extra::{Float3, add_newell_cross_v3};
use blenlib::math_base::divide_floor_i;
use blenlib::math_vector::{
    add_v3, cross_v3, dot_v3, is_finite, len_squared_v3v3, len_v3v3, madd_v3_fl, mul_v3_fl, negate_v3, normalize_v3,
    sub_v3,
};
use rustc_hash::FxHashSet;
use std::collections::VecDeque;

const EDGELOOP_EPS: f32 = 1e-10;

/// `BMEdgeLoopStore`: the vertices of a chain of edges, in order.
#[derive(Clone, Debug, Default)]
pub struct EdgeLoop {
    pub verts: Vec<VertId>,
    /// The last vertex is connected to the first.
    pub is_closed: bool,
    /// It starts and ends at the same vertex, where other chains do too.
    pub is_closed_junction: bool,
    pub co: Float3,
    pub no: Float3,
}

/// `BLI_FOREACH_SPARSE_RANGE`: `dst` numbers below `src`, spread evenly.
pub(crate) fn sparse_range(src: usize, dst: usize) -> Vec<usize> {
    let int = |n: usize| i32::try_from(n).unwrap_or(i32::MAX / 4);
    let (src, dst2) = (int(src), int(dst) * 2);
    let (mut error, mut i, mut out) = (dst2 - src, 0, Vec::with_capacity(dst));
    if dst2 == 0 {
        return out;
    }
    loop {
        let delta = divide_floor_i(error, dst2);
        i -= delta;
        if i >= src {
            return out;
        }
        out.push(usize::try_from(i).unwrap_or(0));
        error -= delta * dst2 + src * 2;
    }
}

impl EdgeLoop {
    /// `BM_edgeloop_from_verts`.
    #[must_use]
    pub fn from_verts(verts: Vec<VertId>, is_closed: bool) -> Self {
        Self { verts, is_closed, ..Self::default() }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.verts.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.verts.is_empty()
    }

    /// Each vertex with the next one; the last with the first when it is closed.
    pub fn pairs(&self) -> impl Iterator<Item = (VertId, VertId)> + '_ {
        let next = self.verts.iter().skip(1).chain(self.verts.first().filter(|_| self.is_closed));
        self.verts.iter().copied().zip(next.copied())
    }

    /// `BM_edgeloop_edges_get`. As in the original, the closing edge is the last.
    #[must_use]
    pub fn edges(&self, bm: &BMesh) -> Vec<EdgeId> {
        self.pairs().filter_map(|(v, v_next)| bm.edge_exists(v, v_next)).collect()
    }

    /// `BM_edgeloop_calc_center`: the middle, where long edges count for more.
    pub fn calc_center(&mut self, bm: &BMesh) {
        let co = |v: &VertId| bm.verts[*v].co;
        self.co = [0.0; 3];
        let mut back = self.verts.iter().rev();
        let (Some(last), Some(before)) = (back.next(), back.next()) else { return };
        let mut v_curr = co(last);
        let mut w_prev = len_v3v3(co(before), v_curr);
        let mut totw = 0.0;
        for v in &self.verts {
            let v_next = co(v);
            let w_curr = len_v3v3(v_curr, v_next);
            let w = w_curr + w_prev;
            self.co = madd_v3_fl(self.co, v_curr, w);
            totw += w;
            w_prev = w_curr;
            v_curr = v_next;
        }
        if totw != 0.0 {
            self.co = mul_v3_fl(self.co, 1.0 / totw);
        }
    }

    /// Sums up `f` of every vertex and the one before, and makes that the normal; `false` if it is zero.
    fn calc_normal_from(&mut self, bm: &BMesh, f: impl Fn(Float3, Float3, Float3) -> Float3) -> bool {
        let Some(last) = self.verts.last() else { return false };
        let mut v_prev = bm.verts[*last].co;
        let mut no = [0.0; 3];
        for v in &self.verts {
            let v_curr = bm.verts[*v].co;
            no = f(no, v_prev, v_curr);
            v_prev = v_curr;
        }
        let (no, len) = normalize_v3(no);
        self.no = no;
        if len < EDGELOOP_EPS {
            self.no = [no[0], no[1], 1.0];
            return false;
        }
        true
    }

    /// `BM_edgeloop_calc_normal`.
    pub fn calc_normal(&mut self, bm: &BMesh) -> bool {
        self.calc_normal_from(bm, add_newell_cross_v3)
    }

    /// `BM_edgeloop_calc_normal_aligned`: as near to `no_align` as it can be at a right angle to the
    /// edges.
    pub fn calc_normal_aligned(&mut self, bm: &BMesh, no_align: Float3) -> bool {
        self.calc_normal_from(bm, |no, v_prev, v_curr| {
            let dir = sub_v3(v_curr, v_prev);
            add_v3(no, cross_v3(dir, cross_v3(no_align, dir)))
        })
    }

    /// `BM_edgeloop_flip`.
    pub fn flip(&mut self) {
        self.no = negate_v3(self.no);
        self.verts.reverse();
    }

    /// `BM_edgeloop_expand`: makes the chain longer, with vertices twice; with `split_edges` the edges
    /// are split instead, and the new ones are added there.
    pub fn expand(&mut self, bm: &mut BMesh, len: usize, mut split_edges: Option<&mut Vec<EdgeId>>) {
        let mut split_swap = true;
        // Doubles the vertex at a place.
        let mut double = |this: &mut Self, at: usize, split_swap: bool| {
            let Some(&v) = this.verts.get(at) else { return };
            let next = this.verts.get(at + 1).or_else(|| this.verts.first().filter(|_| this.is_closed)).copied();
            let Some(split_edges) = split_edges.as_deref_mut() else {
                this.verts.insert(at + 1, v);
                return;
            };
            // The new vertex goes towards the next one, or at the open end towards the one before.
            let before = at.checked_sub(1).and_then(|i| this.verts.get(i)).copied();
            let Some(v_other) = next.or(before) else { return };
            let Some(e_other) = bm.edge_exists(v, v_other) else { return };
            let (v_split, e_split) = bm.edge_split(e_other, if split_swap { v } else { v_other }, 0.0);
            bm.verts[v_split].e = e_split;
            if !split_edges.contains(&e_split) {
                split_edges.push(e_split);
            }
            this.verts.insert(if next.is_some() { at + 1 } else { at }, v_split);
        };
        while self.len() * 2 < len {
            for i in 0..self.len() {
                double(self, i * 2, split_swap);
                split_swap = !split_swap;
            }
            split_swap = !split_swap;
        }
        if self.len() < len {
            for (added, at) in sparse_range(self.len(), len - self.len()).into_iter().enumerate() {
                double(self, at + added, split_swap);
                split_swap = !split_swap;
            }
        }
    }
}

/// `BM_mesh_edgeloops_calc_order`: puts each chain next to the nearest, from the outermost on. With
/// `use_normals` chains that face each other count as near.
#[must_use]
pub fn edgeloops_calc_order(mut eloops: Vec<EdgeLoop>, use_normals: bool) -> Vec<EdgeLoop> {
    let (mut cent, mut tot) = ([0.0; 3], 0);
    for l in eloops.iter().filter(|l| is_finite(l.co)) {
        cent = add_v3(cent, l.co);
        tot += 1;
    }
    if tot > 0 {
        cent = mul_v3_fl(cent, 1.0 / tot as f32);
        if !is_finite(cent) {
            cent = [0.0; 3];
        }
    }
    let mut best: Option<(usize, f32)> = None;
    for (i, l) in eloops.iter().enumerate() {
        let len_sq = len_squared_v3v3(cent, l.co);
        if best.is_none_or(|b| len_sq > b.1) {
            best = Some((i, len_sq));
        }
    }
    let mut ordered = Vec::with_capacity(eloops.len());
    while let Some((i, _)) = best {
        let last = eloops.remove(i);
        best = None;
        for (i, l) in eloops.iter().enumerate() {
            let dist = if use_normals {
                let (dir, len) = normalize_v3(sub_v3(last.co, l.co));
                len * ((1.0 - dot_v3(dir, last.no).abs()) + (1.0 - dot_v3(dir, l.no).abs()))
            } else {
                len_squared_v3v3(last.co, l.co)
            };
            if best.is_none_or(|b| dist < b.1) {
                best = Some((i, dist));
            }
        }
        ordered.push(last);
    }
    ordered
}

/// Where the search from both ends met.
type Match = Option<(VertId, VertId)>;

impl BMesh {
    /// Marks the edges that pass the test, and their vertices. The edges, in order.
    fn edgeloops_mark(&mut self, test: impl Fn(&Self, EdgeId) -> bool) -> Vec<EdgeId> {
        for v in self.verts.iter_mut() {
            v.disable(BM_ELEM_INTERNAL_TAG);
        }
        let mut edges: Vec<EdgeId> = self.edges.ids().collect();
        edges.retain(|&e| {
            let ok = test(self, e);
            self.edges[e].set(BM_ELEM_INTERNAL_TAG, ok);
            if ok {
                for v in self.verts_of_edge(e) {
                    self.verts[v].enable(BM_ELEM_INTERNAL_TAG);
                }
            }
            ok
        });
        edges
    }

    fn edgeloops_unmark(&mut self, edges: &[EdgeId]) {
        for &e in edges {
            self.edges[e].disable(BM_ELEM_INTERNAL_TAG);
            for v in self.verts_of_edge(e) {
                self.verts[v].disable(BM_ELEM_INTERNAL_TAG);
            }
        }
    }

    /// `bm_loop_build`: follows marked edges from a vertex and adds what it finds at one end. `false` at a
    /// fork.
    fn edgeloop_build(
        &mut self,
        verts: &mut VecDeque<VertId>,
        is_closed: &mut bool,
        mut v_prev: VertId,
        v_first: VertId,
        at_front: bool,
        junctions: &FxHashSet<VertId>,
    ) -> bool {
        if !self.verts[v_first].test(BM_ELEM_INTERNAL_TAG) {
            return true;
        }
        let mut v = v_first;
        loop {
            if at_front {
                verts.push_front(v);
            } else {
                verts.push_back(v);
            }
            if junctions.contains(&v) {
                return true;
            }
            self.verts[v].disable(BM_ELEM_INTERNAL_TAG);
            let next: Vec<EdgeId> = self
                .edges_of_vert(v)
                .filter(|&e| self.edges[e].test(BM_ELEM_INTERNAL_TAG) && self.edges[e].other_vert(v) != v_prev)
                .collect();
            match next.as_slice() {
                [] => return true,
                &[e_next] => {
                    let v_next = self.edges[e_next].other_vert(v);
                    self.edges[e_next].disable(BM_ELEM_INTERNAL_TAG);
                    if v_next == v_first {
                        *is_closed = true;
                        return true;
                    }
                    (v_prev, v) = (v, v_next);
                }
                _ => return false,
            }
        }
    }

    /// `BM_mesh_edgeloops_find`: all chains of edges that pass the test. Chains with forks are left out;
    /// with `use_vert_junction` they end there instead.
    pub fn edgeloops_find(&mut self, test: impl Fn(&Self, EdgeId) -> bool, use_vert_junction: bool) -> Vec<EdgeLoop> {
        let edges = self.edgeloops_mark(test);
        let mut junctions = FxHashSet::default();
        if use_vert_junction {
            for v in edges.iter().flat_map(|&e| self.verts_of_edge(e)) {
                let marked = self.edges_of_vert(v).filter(|&e| self.edges[e].test(BM_ELEM_INTERNAL_TAG));
                if marked.count() > 2 {
                    junctions.insert(v);
                }
            }
        }
        let mut eloops = Vec::new();
        for &e in &edges {
            if !self.edges[e].test(BM_ELEM_INTERNAL_TAG) {
                continue;
            }
            let (mut verts, mut is_closed, mut is_closed_junction) = (VecDeque::new(), false, false);
            let [v1, v2] = self.verts_of_edge(e);
            let built = self.edgeloop_build(&mut verts, &mut is_closed, v1, v2, true, &junctions)
                && self.edgeloop_build(&mut verts, &mut is_closed, v2, v1, false, &junctions);
            if !junctions.is_empty() && built && verts.len() >= 2 && verts.front() == verts.back() {
                verts.pop_back();
                is_closed_junction = true;
            }
            if built && verts.len() > 1 {
                eloops.push(EdgeLoop { verts: verts.into(), is_closed, is_closed_junction, ..EdgeLoop::default() });
            }
        }
        self.edgeloops_unmark(&edges);
        eloops
    }

    /// `vs_add`: the way back is kept in the vertex's own edge, as in the original: it changes the order
    /// of the edges around the vertex.
    fn path_step_add(&mut self, verts: &mut Vec<VertId>, v: VertId, e_prev: EdgeId, step: i32) {
        let vert = &mut self.verts[v];
        vert.head.index = step;
        vert.e = e_prev;
        verts.push(v);
    }

    /// `bm_loop_path_build_step`: one step further from every vertex; `false` when there is none.
    fn path_build_step(&mut self, verts: &mut Vec<VertId>, dir: i32, found: &mut Match) -> bool {
        let mut next = Vec::new();
        for &v in verts.iter() {
            let step = self.verts[v].index() + dir;
            let edges: Vec<EdgeId> = self.edges_of_vert(v).collect();
            for e in edges {
                if !self.edges[e].test(BM_ELEM_INTERNAL_TAG) {
                    continue;
                }
                let v_next = self.edges[e].other_vert(v);
                let next_index = self.verts[v_next].index();
                self.edges[e].disable(BM_ELEM_INTERNAL_TAG);
                if next_index == 0 {
                    self.path_step_add(&mut next, v_next, e, step);
                } else if (dir < 0) != (next_index < 0) {
                    *found = Some(if dir == 1 { (v, v_next) } else { (v_next, v) });
                    return true;
                }
            }
        }
        *verts = next;
        !verts.is_empty()
    }

    /// `BM_mesh_edgeloops_find_path`: the shortest way along edges that pass the test.
    pub fn edgeloops_find_path(
        &mut self,
        test: impl Fn(&Self, EdgeId) -> bool,
        v_src: VertId,
        v_dst: VertId,
    ) -> Option<EdgeLoop> {
        for v in self.verts.iter_mut() {
            v.head.index = 0;
        }
        self.elem_index_dirty |= BM_VERT;
        let edges = self.edgeloops_mark(test);
        let (mut from_src, mut from_dst) = (Vec::new(), Vec::new());
        self.path_step_add(&mut from_src, v_src, self.verts[v_src].e, 1);
        self.path_step_add(&mut from_dst, v_dst, self.verts[v_dst].e, -1);
        let mut found: Match = None;
        while self.path_build_step(&mut from_src, 1, &mut found)
            && found.is_none()
            && self.path_build_step(&mut from_dst, -1, &mut found)
            && found.is_none()
        {}
        self.edgeloops_unmark(&edges);
        let (v_a, v_b) = found?;
        let back_to = |mut v: VertId, end: VertId| {
            let mut verts = vec![v];
            while v != end && verts.len() <= self.totvert() {
                v = self.edges[self.verts[v].e].other_vert(v);
                verts.push(v);
            }
            verts
        };
        let mut verts = back_to(v_a, v_src);
        verts.reverse();
        verts.extend(back_to(v_b, v_dst));
        Some(EdgeLoop::from_verts(verts, false))
    }
}

/// `BM_edgeloop_overlap_check`: whether two chains have a vertex in common.
#[must_use]
pub fn edgeloop_overlap_check(a: &EdgeLoop, b: &EdgeLoop) -> bool {
    let verts: FxHashSet<VertId> = a.verts.iter().copied().collect();
    b.verts.iter().any(|v| verts.contains(v))
}

#[cfg(test)]
mod tests {
    use super::sparse_range;

    /// The examples beside the original's macro.
    #[test]
    fn numbers_are_spread_evenly() {
        assert_eq!(sparse_range(19, 4), [2, 7, 11, 16]);
        assert_eq!(sparse_range(100, 5), [9, 29, 49, 69, 89]);
        assert_eq!(sparse_range(100, 3), [16, 49, 83]);
        assert_eq!(sparse_range(100, 100), (0..100).collect::<Vec<_>>());
        assert!(sparse_range(5, 0).is_empty());
    }
}
