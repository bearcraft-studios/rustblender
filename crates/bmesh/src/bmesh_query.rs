// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/intern/bmesh_query.cc and bmesh_query_inline.hh (v5.3.1).
// Functions that only count or test the items of one walk are left to the iterators.

//! Questions about a mesh: what shares what, what is manifold, angles and lengths.

use crate::array::Array;
use crate::bmesh_class::{
    BM_EDGE, BM_ELEM_HIDDEN, BM_ELEM_INTERNAL_TAG, BM_ELEM_TAG, BM_FACE, BM_VERT, BMesh, EdgeId, ElemId, FLAG_OVERLAP,
    FLAG_WALK, FaceId, LoopId, VertId,
};
use crate::math_extra::{
    Float3, dist_signed_squared_to_corner_v3v3v3, dist_signed_squared_to_plane_v3, shell_v3v3_normalized_to_dist,
};
use blenlib::math_matrix::Float3x3;
use blenlib::math_vector::{
    add_v3, angle_normalized_v3v3, angle_v3v3v3, compare, cross_v3, dot_v3, is_zero, len_squared_v3, len_squared_v3v3,
    len_v3v3, mul_v3_fl, negate_v3, normalize_v3, sub_v3,
};
use std::f32::consts::{FRAC_PI_2, PI};

/// A group of elements found by [`BMesh::calc_face_groups`]: where it starts in the list of indices,
/// and its length.
pub type Group = (usize, usize);

impl BMesh {
    /// `BM_loop_other_edge_loop`: the loop of the face's other edge at `v`.
    #[must_use]
    pub fn loop_other_edge_loop(&self, l: LoopId, v: VertId) -> LoopId {
        debug_assert!(self.edges[self.loops[l].e].has_vert(v));
        if self.loops[l].v == v { self.loops[l].prev } else { self.loops[l].next }
    }

    /// `BM_face_other_edge_loop`.
    #[must_use]
    pub fn face_other_edge_loop(&self, f: FaceId, e: EdgeId, v: VertId) -> Option<LoopId> {
        self.face_edge_share_loop(f, e).map(|l| self.loop_other_edge_loop(l, v))
    }

    /// `BM_face_other_vert_loop`: having come from `v_prev` to `v`, the next loop round the face.
    #[must_use]
    pub fn face_other_vert_loop(&self, f: FaceId, v_prev: VertId, v: VertId) -> Option<LoopId> {
        let l = self.loops[self.face_vert_share_loop(f, v)?];
        if self.loops[l.prev].v == v_prev {
            Some(l.next)
        } else if self.loops[l.next].v == v_prev {
            Some(l.prev)
        } else {
            debug_assert!(false, "{v_prev:?} and {v:?} aren't next to each other in {f:?}");
            None
        }
    }

    /// `BM_loop_other_vert_loop`: the loop of the vertex that follows the edge of `l` beyond `v`.
    #[must_use]
    pub fn loop_other_vert_loop(&self, l: LoopId, v: VertId) -> LoopId {
        let this = self.loops[l];
        let v_prev = self.edges[this.e].other_vert(v);
        if this.v == v {
            if self.loops[this.prev].v == v_prev { this.next } else { this.prev }
        } else if self.loops[this.prev].v == v {
            self.loops[this.prev].prev
        } else {
            self.loops[this.next].next
        }
    }

    /// `BM_loop_other_vert_loop_by_edge`.
    #[must_use]
    pub fn loop_other_vert_loop_by_edge(&self, l: LoopId, e: EdgeId) -> Option<LoopId> {
        let this = self.loops[l];
        if this.e == e {
            Some(this.next)
        } else if self.loops[this.prev].e == e {
            Some(this.prev)
        } else {
            None
        }
    }

    /// `BM_vert_pair_share_face_check`.
    #[must_use]
    pub fn vert_pair_share_face_check(&self, v_a: VertId, v_b: VertId) -> bool {
        self.vert_pair_share_face_check_cb(v_a, v_b, |_| true)
    }

    /// `BM_vert_pair_share_face_check_cb`.
    pub fn vert_pair_share_face_check_cb(&self, v_a: VertId, v_b: VertId, test: impl Fn(FaceId) -> bool) -> bool {
        self.verts[v_b].e.is_some() && self.faces_of_vert(v_a).any(|f| test(f) && self.vert_in_face(v_b, f))
    }

    /// The loops of two vertices in each face they share, in the order of the first one's faces.
    fn vert_pair_loops(
        &self,
        v_a: VertId,
        v_b: VertId,
        allow_adjacent: bool,
    ) -> impl Iterator<Item = (LoopId, LoopId)> + '_ {
        let used = self.verts[v_b].e.is_some();
        self.loops_of_vert(v_a).take_while(move |_| used).filter_map(move |l_a| {
            let l_b = self.face_vert_share_loop(self.loops[l_a].f, v_b)?;
            (allow_adjacent || !self.loop_is_adjacent(l_a, l_b)).then_some((l_a, l_b))
        })
    }

    /// `BM_vert_pair_shared_face_cb`: the first face both vertices are in that passes `test`, with their
    /// loops.
    pub fn vert_pair_shared_face_cb(
        &self,
        v_a: VertId,
        v_b: VertId,
        allow_adjacent: bool,
        test: impl Fn(FaceId, LoopId, LoopId) -> bool,
    ) -> Option<(LoopId, LoopId)> {
        self.vert_pair_loops(v_a, v_b, allow_adjacent).find(|&(l_a, l_b)| test(self.loops[l_a].f, l_a, l_b))
    }

    /// `BM_vert_pair_share_face_by_len`: the loops of two vertices in the shortest face they share.
    #[must_use]
    pub fn vert_pair_share_face_by_len(
        &self,
        v_a: VertId,
        v_b: VertId,
        allow_adjacent: bool,
    ) -> Option<(LoopId, LoopId)> {
        self.vert_pair_loops(v_a, v_b, allow_adjacent).min_by_key(|&(l_a, _)| self.faces[self.loops[l_a].f].len)
    }

    /// `BM_edge_pair_share_face_by_len`.
    #[must_use]
    pub fn edge_pair_share_face_by_len(
        &self,
        e_a: EdgeId,
        e_b: EdgeId,
        allow_adjacent: bool,
    ) -> Option<(LoopId, LoopId)> {
        self.edges[e_b].l.opt()?;
        self.loops_of_edge(e_a)
            .filter_map(|l_a| {
                let l_b = self.face_edge_share_loop(self.loops[l_a].f, e_b)?;
                (allow_adjacent || !self.loop_is_adjacent(l_a, l_b)).then_some((l_a, l_b))
            })
            .min_by_key(|&(l_a, _)| self.faces[self.loops[l_a].f].len)
    }

    /// `bm_face_calc_split_dot`.
    fn face_calc_split_dot(&self, l_a: LoopId, l_b: LoopId) -> f32 {
        let (no_a, len_a) = self.face_calc_normal_subset(l_a, l_b);
        let (no_b, len_b) = self.face_calc_normal_subset(l_b, l_a);
        if len_a != 0.0 && len_b != 0.0 { dot_v3(no_a, no_b) } else { -1.0 }
    }

    /// `BM_loop_point_side_of_loop_test`.
    #[must_use]
    pub fn loop_point_side_of_loop_test(&self, l: LoopId, co: Float3) -> f32 {
        let this = self.loops[l];
        let (prev, next) = (self.loop_co(this.prev), self.loop_co(this.next));
        dist_signed_squared_to_corner_v3v3v3(co, prev, self.loop_co(l), next, self.faces[this.f].no)
    }

    /// `BM_loop_point_side_of_edge_test`.
    #[must_use]
    pub fn loop_point_side_of_edge_test(&self, l: LoopId, co: Float3) -> f32 {
        let this = self.loops[l];
        let dir = sub_v3(self.loop_co(this.next), self.loop_co(l));
        let no = cross_v3(self.faces[this.f].no, dir);
        dist_signed_squared_to_plane_v3(co, [no[0], no[1], no[2], -dot_v3(no, self.loop_co(l))])
    }

    /// `BM_vert_pair_share_face_by_angle`: the loops of two vertices in the face they share that a cut
    /// between them would fold least.
    #[must_use]
    pub fn vert_pair_share_face_by_angle(
        &self,
        v_a: VertId,
        v_b: VertId,
        allow_adjacent: bool,
    ) -> Option<(LoopId, LoopId)> {
        let mut pairs = self.vert_pair_loops(v_a, v_b, allow_adjacent);
        let mut best = pairs.next()?;
        let mut dot_best = -1.0;
        for pair in pairs {
            if dot_best == -1.0 {
                dot_best = self.face_calc_split_dot(best.0, best.1);
            }
            let dot = self.face_calc_split_dot(pair.0, pair.1);
            if dot > dot_best {
                dot_best = dot;
                best = pair;
            }
        }
        Some(best)
    }

    /// `BM_vert_find_first_loop`.
    #[must_use]
    pub fn vert_find_first_loop(&self, v: VertId) -> Option<LoopId> {
        self.disk_faceloop_find_first(self.verts[v].e.opt()?, v)
    }

    /// `BM_vert_find_first_loop_visible`.
    #[must_use]
    pub fn vert_find_first_loop_visible(&self, v: VertId) -> Option<LoopId> {
        self.disk_faceloop_find_first_visible(v)
    }

    /// `BM_vert_in_face`.
    #[must_use]
    pub fn vert_in_face(&self, v: VertId, f: FaceId) -> bool {
        self.face_vert_share_loop(f, v).is_some()
    }

    /// `BM_verts_in_face_count`.
    #[must_use]
    pub fn verts_in_face_count(&self, verts: &[VertId], f: FaceId) -> usize {
        self.verts_of_face(f).filter(|v| verts.contains(v)).count()
    }

    /// `BM_edge_in_face`.
    #[must_use]
    pub fn edge_in_face(&self, e: EdgeId, f: FaceId) -> bool {
        self.faces_of_edge(e).any(|o| o == f)
    }

    /// `BM_edge_in_loop`.
    #[must_use]
    pub fn edge_in_loop(&self, e: EdgeId, l: LoopId) -> bool {
        self.loops[l].e == e || self.loops[self.loops[l].prev].e == e
    }

    /// `BM_edge_other_loop`: the loop at the same vertex on the edge's other face.
    #[must_use]
    pub fn edge_other_loop(&self, e: EdgeId, l: LoopId) -> LoopId {
        let on_edge = if self.loops[l].e == e { l } else { self.loops[l].prev };
        let other = self.loops[on_edge].radial_next;
        if self.loops[other].v == self.loops[l].v { other } else { self.loops[other].next }
    }

    /// `BM_vert_step_fan_loop`: the next loop round a vertex, over the edge of `l` that isn't `*e_step`,
    /// which becomes the edge crossed.
    pub fn vert_step_fan_loop(&self, l: LoopId, e_step: &mut EdgeId) -> Option<LoopId> {
        let (e, e_prev) = (self.loops[l].e, self.loops[self.loops[l].prev].e);
        let e_next = if e == *e_step {
            e_prev
        } else if e_prev == *e_step {
            e
        } else {
            debug_assert!(false, "{:?} isn't an edge of {l:?}", *e_step);
            return None;
        };
        if !self.edge_is_manifold(e_next) {
            return None;
        }
        *e_step = e_next;
        Some(self.edge_other_loop(e_next, l))
    }

    /// `BM_vert_other_disk_edge`: the edge on the other side of a vertex, as many faces away both ways
    /// round; `None` next to an open edge.
    #[must_use]
    pub fn vert_other_disk_edge(&self, v: VertId, e_first: EdgeId) -> Option<EdgeId> {
        let first = self.edges[e_first].l;
        let on_edge = |l: LoopId| {
            let l = self.loop_other_vert_loop(l, v);
            if self.edges[self.loops[l].e].has_vert(v) { l } else { self.loops[l].prev }
        };
        let (mut tot, mut l) = (0, first);
        loop {
            l = on_edge(l);
            if !self.edge_is_manifold(self.loops[l].e) {
                return None;
            }
            l = self.loops[l].radial_next;
            tot += 1;
            if l == first {
                break;
            }
        }
        for _ in 0..tot / 2 {
            l = self.loops[on_edge(l)].radial_next;
        }
        let l = if self.edges[self.loops[l].e].has_vert(v) { l } else { self.loops[l].prev };
        Some(self.loops[l].e)
    }

    /// `BM_edge_calc_length`.
    #[must_use]
    pub fn edge_calc_length(&self, e: EdgeId) -> f32 {
        len_v3v3(self.verts[self.edges[e].v1].co, self.verts[self.edges[e].v2].co)
    }

    /// `BM_edge_calc_length_squared`.
    #[must_use]
    pub fn edge_calc_length_squared(&self, e: EdgeId) -> f32 {
        len_squared_v3v3(self.verts[self.edges[e].v1].co, self.verts[self.edges[e].v2].co)
    }

    /// `BM_edge_loop_pair`: the loops of an edge with exactly two.
    #[must_use]
    pub fn edge_loop_pair(&self, e: EdgeId) -> Option<(LoopId, LoopId)> {
        let la = self.edges[e].l.opt()?;
        let lb = self.loops[la].radial_next;
        (la != lb && self.loops[lb].radial_next == la).then_some((la, lb))
    }

    /// `BM_edge_face_pair`.
    #[must_use]
    pub fn edge_face_pair(&self, e: EdgeId) -> Option<(FaceId, FaceId)> {
        self.edge_loop_pair(e).map(|(la, lb)| (self.loops[la].f, self.loops[lb].f))
    }

    /// `BM_vert_edge_pair`: the edges of a vertex with exactly two.
    #[must_use]
    pub fn vert_edge_pair(&self, v: VertId) -> Option<(EdgeId, EdgeId)> {
        let e_a = self.verts[v].e.opt()?;
        let e_b = self.disk_edge_next(e_a, v);
        (e_b != e_a && self.disk_edge_next(e_b, v) == e_a).then_some((e_a, e_b))
    }

    /// `BM_vert_is_edge_pair`.
    #[must_use]
    pub fn vert_is_edge_pair(&self, v: VertId) -> bool {
        self.vert_edge_pair(v).is_some()
    }

    /// `BM_vert_is_edge_pair_manifold`.
    #[must_use]
    pub fn vert_is_edge_pair_manifold(&self, v: VertId) -> bool {
        self.vert_edge_pair(v).is_some_and(|(a, b)| self.edge_is_manifold(a) && self.edge_is_manifold(b))
    }

    /// `BM_edge_face_count`.
    #[must_use]
    pub fn edge_face_count(&self, e: EdgeId) -> usize {
        self.loops_of_edge(e).count()
    }

    /// `BM_edge_face_count_at_most`.
    #[must_use]
    pub fn edge_face_count_at_most(&self, e: EdgeId, count_max: usize) -> usize {
        self.loops_of_edge(e).take(count_max).count()
    }

    /// `BM_edge_face_count_is_over`.
    #[must_use]
    pub fn edge_face_count_is_over(&self, e: EdgeId, n: usize) -> bool {
        self.edge_face_count_at_most(e, n + 1) == n + 1
    }

    /// `BM_edge_face_count_is_equal`.
    #[must_use]
    pub fn edge_face_count_is_equal(&self, e: EdgeId, n: usize) -> bool {
        self.edge_face_count_at_most(e, n + 1) == n
    }

    /// `BM_vert_edge_count_is_equal`.
    #[must_use]
    pub fn vert_edge_count_is_equal(&self, v: VertId, n: usize) -> bool {
        self.disk_count_at_most(v, n + 1) == n
    }

    /// `BM_vert_edge_count_is_over`.
    #[must_use]
    pub fn vert_edge_count_is_over(&self, v: VertId, n: usize) -> bool {
        self.disk_count_at_most(v, n + 1) == n + 1
    }

    /// `BM_vert_face_count_is_equal`.
    #[must_use]
    pub fn vert_face_count_is_equal(&self, v: VertId, n: usize) -> bool {
        self.disk_facevert_count_at_most(v, n + 1) == n
    }

    /// `BM_vert_face_count_is_over`.
    #[must_use]
    pub fn vert_face_count_is_over(&self, v: VertId, n: usize) -> bool {
        self.disk_facevert_count_at_most(v, n + 1) == n + 1
    }

    /// `BM_vert_edge_count_nonwire`.
    #[must_use]
    pub fn vert_edge_count_nonwire(&self, v: VertId) -> usize {
        self.edges_of_vert(v).filter(|&e| !self.edge_is_wire(e)).count()
    }

    /// `BM_vert_face_check`: a face uses the vertex.
    #[must_use]
    pub fn vert_face_check(&self, v: VertId) -> bool {
        self.edges_of_vert(v).any(|e| !self.edge_is_wire(e))
    }

    /// `BM_vert_is_wire`.
    #[must_use]
    pub fn vert_is_wire(&self, v: VertId) -> bool {
        self.verts[v].e.is_some() && !self.vert_face_check(v)
    }

    /// `BM_vert_is_wire_endpoint`.
    #[must_use]
    pub fn vert_is_wire_endpoint(&self, v: VertId) -> bool {
        self.verts[v].e.opt().is_some_and(|e| self.edge_is_wire(e) && self.disk_edge_next(e, v) == e)
    }

    /// `BM_vert_is_manifold`: the faces around the vertex form one fan.
    #[must_use]
    pub fn vert_is_manifold(&self, v: VertId) -> bool {
        let Some(e_first) = self.verts[v].e.opt() else { return false };
        let mut l_first = self.edges[e_first].l;
        let (mut loop_num, mut boundary_num) = (0, 0);
        for e in self.edges_of_vert(v) {
            let Some(l) = self.edges[e].l.opt() else { return false };
            let l_other = self.loops[l].radial_next;
            if self.loops[l_other].radial_next != l {
                return false;
            }
            if self.loops[l].v == v {
                loop_num += 1;
            }
            if l_other == l {
                // Start at the open side.
                l_first = l;
                boundary_num += 1;
                if boundary_num == 3 {
                    return false;
                }
            } else if self.loops[l_other].v == v {
                loop_num += 1;
            }
        }
        let mut e_prev = self.loops[l_first].e;
        if self.loops[l_first].v != v {
            l_first = self.loops[l_first].next;
        }
        let (mut l_iter, mut loop_num_region) = (l_first, 0);
        loop {
            loop_num_region += 1;
            match self.vert_step_fan_loop(l_iter, &mut e_prev) {
                Some(l) if l != l_first => l_iter = l,
                _ => break,
            }
        }
        loop_num == loop_num_region
    }

    /// `BM_loop_region_loops_count_at_most`: the corners connected to `l` through faces at its vertex,
    /// and all corners there.
    pub fn loop_region_loops_count(&mut self, l: LoopId) -> (usize, usize) {
        let (v, e) = (self.loops[l].v, self.loops[l].e);
        let mut edges = vec![e];
        let mut region = std::collections::HashSet::new();
        self.edges[e].api_enable(FLAG_WALK);
        while let Some(e) = edges.pop() {
            let loops: Vec<LoopId> = self.loops_of_edge(e).collect();
            for l in loops {
                let at_v = if self.loops[l].v == v { l } else { self.loops[l].next };
                region.insert(at_v);
                let at = self.loops[at_v];
                for e_other in [at.e, self.loops[at.prev].e] {
                    if !self.edges[e_other].api_test(FLAG_WALK) {
                        self.edges[e_other].api_enable(FLAG_WALK);
                        edges.push(e_other);
                    }
                }
            }
        }
        let all: Vec<EdgeId> = self.edges_of_vert(v).collect();
        for e in all {
            self.edges[e].api_disable(FLAG_WALK);
        }
        (region.len(), self.disk_facevert_count(v))
    }

    /// `BM_vert_is_manifold_region`: all faces of a vertex are connected through edges at it.
    pub fn vert_is_manifold_region(&mut self, v: VertId) -> bool {
        match self.vert_find_first_loop(v) {
            Some(l) => {
                let (count, total) = self.loop_region_loops_count(l);
                count == total
            }
            None => true,
        }
    }

    /// `BM_edge_is_wire`: no face is on the edge.
    #[inline]
    #[must_use]
    pub fn edge_is_wire(&self, e: EdgeId) -> bool {
        self.edges[e].l.is_none()
    }

    /// `BM_edge_is_manifold`: exactly two faces are on the edge.
    #[inline]
    #[must_use]
    pub fn edge_is_manifold(&self, e: EdgeId) -> bool {
        self.edges[e].l.opt().is_some_and(|l| self.loop_is_manifold(l))
    }

    /// `BM_loop_is_manifold`.
    #[inline]
    #[must_use]
    pub fn loop_is_manifold(&self, l: LoopId) -> bool {
        let other = self.loops[l].radial_next;
        other != l && self.loops[other].radial_next == l
    }

    /// `BM_edge_is_contiguous`: exactly two faces are on the edge, winding the same way.
    #[inline]
    #[must_use]
    pub fn edge_is_contiguous(&self, e: EdgeId) -> bool {
        self.edge_loop_pair(e).is_some_and(|(la, lb)| self.loops[la].v != self.loops[lb].v)
    }

    /// `BM_edge_is_boundary`: exactly one face is on the edge.
    #[inline]
    #[must_use]
    pub fn edge_is_boundary(&self, e: EdgeId) -> bool {
        self.edges[e].l.opt().is_some_and(|l| self.loops[l].radial_next == l)
    }

    /// `BM_loop_is_adjacent`.
    #[inline]
    #[must_use]
    pub fn loop_is_adjacent(&self, l_a: LoopId, l_b: LoopId) -> bool {
        self.loops[l_a].next == l_b || self.loops[l_a].prev == l_b
    }

    /// `BM_edge_is_convex`.
    #[must_use]
    pub fn edge_is_convex(&self, e: EdgeId) -> bool {
        let Some((l1, l2)) = self.edge_loop_pair(e) else { return true };
        let (no1, no2) = (self.faces[self.loops[l1].f].no, self.faces[self.loops[l2].f].no);
        if no1 == no2 {
            return true;
        }
        let l_dir = sub_v3(self.loop_co(self.loops[l1].next), self.loop_co(l1));
        dot_v3(l_dir, cross_v3(no1, no2)) > 0.0
    }

    /// `BM_edge_is_contiguous_loop_cd`: all faces on an edge have the same values of a corner layer at
    /// it.
    #[must_use]
    pub fn edge_is_contiguous_loop_cd(&self, e: EdgeId, layer: usize) -> bool {
        let (Some(l), Some(cd)) = (self.edges[e].l.opt(), self.ldata.layers.get(layer)) else { return true };
        let base = self.loops[l];
        self.loops_of_loop(l).all(|o| {
            let o_next = self.loops[o].next;
            let (o1, o2) = if self.loops[o].v == base.v { (o, o_next) } else { (o_next, o) };
            cd.data.equals(l.slot(), o1.slot()) && cd.data.equals(base.next.slot(), o2.slot())
        })
    }

    /// `BM_vert_is_boundary`.
    #[must_use]
    pub fn vert_is_boundary(&self, v: VertId) -> bool {
        self.edges_of_vert(v).any(|e| self.edge_is_boundary(e))
    }

    /// `BM_face_share_face_check`: a third face has edges of both.
    #[must_use]
    pub fn face_share_face_check(&self, f_a: FaceId, f_b: FaceId) -> bool {
        self.edges_of_face(f_a)
            .flat_map(|e| self.faces_of_edge(e))
            .any(|f| f != f_a && f != f_b && self.face_share_edge_check(f, f_b))
    }

    /// `BM_face_share_edge_count`.
    #[must_use]
    pub fn face_share_edge_count(&self, f_a: FaceId, f_b: FaceId) -> usize {
        self.edges_of_face(f_a).filter(|&e| self.edge_in_face(e, f_b)).count()
    }

    /// `BM_face_share_edge_check`.
    #[must_use]
    pub fn face_share_edge_check(&self, f_a: FaceId, f_b: FaceId) -> bool {
        self.edges_of_face(f_a).any(|e| self.edge_in_face(e, f_b))
    }

    /// `BM_face_share_vert_count`.
    #[must_use]
    pub fn face_share_vert_count(&self, f_a: FaceId, f_b: FaceId) -> usize {
        self.verts_of_face(f_a).filter(|&v| self.vert_in_face(v, f_b)).count()
    }

    /// `BM_loop_share_edge_check`.
    #[must_use]
    pub fn loop_share_edge_check(&self, l_a: LoopId, l_b: LoopId) -> bool {
        let edges = |l: LoopId| [self.loops[l].e, self.loops[self.loops[l].prev].e];
        let (a, b) = (edges(l_a), edges(l_b));
        b.contains(&a[0]) || a.contains(&b[0])
    }

    /// `BM_edge_share_face_check`.
    #[must_use]
    pub fn edge_share_face_check(&self, e1: EdgeId, e2: EdgeId) -> bool {
        self.faces_of_edge(e1).any(|f| self.edge_in_face(e2, f))
    }

    /// `BM_edge_share_quad_check`.
    #[must_use]
    pub fn edge_share_quad_check(&self, e1: EdgeId, e2: EdgeId) -> bool {
        self.faces_of_edge(e1).any(|f| self.faces[f].len == 4 && self.edge_in_face(e2, f))
    }

    /// `BM_edge_share_vert`: the vertex two edges share.
    #[must_use]
    pub fn edge_share_vert(&self, e1: EdgeId, e2: EdgeId) -> Option<VertId> {
        self.verts_of_edge(e1).into_iter().find(|&v| self.edges[e2].has_vert(v))
    }

    /// `BM_edge_vert_share_loop`.
    #[must_use]
    pub fn edge_vert_share_loop(&self, l: LoopId, v: VertId) -> LoopId {
        if self.loops[l].v == v { l } else { self.loops[l].next }
    }

    /// `BM_face_vert_share_loop`: the loop of a vertex in a face.
    #[must_use]
    pub fn face_vert_share_loop(&self, f: FaceId, v: VertId) -> Option<LoopId> {
        self.loops_of_face(f).find(|&l| self.loops[l].v == v)
    }

    /// `BM_face_edge_share_loop`: the loop of an edge in a face.
    #[must_use]
    pub fn face_edge_share_loop(&self, f: FaceId, e: EdgeId) -> Option<LoopId> {
        self.loops_of_edge(e).find(|&l| self.loops[l].f == f)
    }

    /// `BM_edge_ordered_verts_ex`: an edge's vertices in the winding order of one of its loops.
    #[must_use]
    pub fn loop_edge_verts(&self, l: LoopId) -> (VertId, VertId) {
        (self.loops[l].v, self.loops[self.loops[l].next].v)
    }

    /// `BM_edge_ordered_verts`: an edge's vertices in the winding order of its first face.
    #[must_use]
    pub fn edge_ordered_verts(&self, e: EdgeId) -> (VertId, VertId) {
        self.loop_edge_verts(self.edges[e].l)
    }

    /// `BM_loop_find_prev_nodouble`: the loop before `l` that isn't in the same place.
    #[must_use]
    pub fn loop_find_prev_nodouble(&self, l: LoopId, l_stop: LoopId, eps_sq: f32) -> Option<LoopId> {
        let mut step = self.loops[l].prev;
        while len_squared_v3v3(self.loop_co(l), self.loop_co(step)) < eps_sq {
            step = self.loops[step].prev;
            if step == l_stop {
                return None;
            }
        }
        Some(step)
    }

    /// `BM_loop_find_next_nodouble`.
    #[must_use]
    pub fn loop_find_next_nodouble(&self, l: LoopId, l_stop: LoopId, eps_sq: f32) -> Option<LoopId> {
        let mut step = self.loops[l].next;
        while len_squared_v3v3(self.loop_co(l), self.loop_co(step)) < eps_sq {
            step = self.loops[step].next;
            if step == l_stop {
                return None;
            }
        }
        Some(step)
    }

    /// From a loop's vertex to the one before and the one after.
    fn loop_dirs(&self, l: LoopId) -> (Float3, Float3) {
        let (this, co) = (self.loops[l], self.loop_co(l));
        (sub_v3(self.loop_co(this.prev), co), sub_v3(self.loop_co(this.next), co))
    }

    /// `BM_loop_is_convex`.
    #[must_use]
    pub fn loop_is_convex(&self, l: LoopId) -> bool {
        let (prev, next) = self.loop_dirs(l);
        dot_v3(cross_v3(next, prev), self.faces[self.loops[l].f].no) > 0.0
    }

    /// `BM_loop_calc_face_angle`.
    #[must_use]
    pub fn loop_calc_face_angle(&self, l: LoopId) -> f32 {
        let this = self.loops[l];
        angle_v3v3v3(self.loop_co(this.prev), self.loop_co(l), self.loop_co(this.next))
    }

    /// `BM_loop_calc_face_normal_safe`: the normal at a corner, the face's where the corner is straight;
    /// and its length before it was made a unit vector (0 for the face's).
    #[must_use]
    pub fn loop_calc_face_normal_safe(&self, l: LoopId) -> (Float3, f32) {
        self.loop_calc_face_normal_safe_ex(l, 1e-5)
    }

    /// `BM_loop_calc_face_normal_safe_ex`.
    #[must_use]
    pub fn loop_calc_face_normal_safe_ex(&self, l: LoopId, epsilon_sq: f32) -> (Float3, f32) {
        let (v1, v2) = self.loop_dirs(l);
        let fac = if v2[0] != 0.0 {
            v1[0] / v2[0]
        } else if v2[1] != 0.0 {
            v1[1] / v2[1]
        } else if v2[2] != 0.0 {
            v1[2] / v2[2]
        } else {
            0.0
        };
        let v_tmp = sub_v3(mul_v3_fl(v2, fac), v1);
        if fac != 0.0 && !is_zero(v1) && len_squared_v3(v_tmp) > epsilon_sq {
            normalize_v3(cross_v3(v1, v2))
        } else {
            (self.faces[self.loops[l].f].no, 0.0)
        }
    }

    /// `BM_loop_calc_face_normal`.
    #[must_use]
    pub fn loop_calc_face_normal(&self, l: LoopId) -> Float3 {
        let (v1, v2) = self.loop_dirs(l);
        let (no, len) = normalize_v3(cross_v3(v1, v2));
        if len == 0.0 { self.faces[self.loops[l].f].no } else { no }
    }

    /// `BM_loop_calc_face_direction`: the way along the outline at a corner.
    #[must_use]
    pub fn loop_calc_face_direction(&self, l: LoopId) -> Float3 {
        let (this, co) = (self.loops[l], self.loop_co(l));
        let prev = normalize_v3(sub_v3(co, self.loop_co(this.prev))).0;
        let next = normalize_v3(sub_v3(self.loop_co(this.next), co)).0;
        normalize_v3(add_v3(prev, next)).0
    }

    /// `BM_loop_calc_face_tangent`: the way into the face at a corner.
    #[must_use]
    pub fn loop_calc_face_tangent(&self, l: LoopId) -> Float3 {
        let (this, co) = (self.loops[l], self.loop_co(l));
        let no = self.faces[this.f].no;
        let prev = normalize_v3(sub_v3(self.loop_co(this.prev), co)).0;
        let next = normalize_v3(sub_v3(co, self.loop_co(this.next))).0;
        let dir = add_v3(prev, next);
        let tangent = if compare(prev, next, f32::EPSILON * 10.0) {
            cross_v3(dir, no)
        } else {
            let nor = cross_v3(prev, next);
            cross_v3(dir, if dot_v3(nor, no) < 0.0 { negate_v3(nor) } else { nor })
        };
        normalize_v3(tangent).0
    }

    /// `BM_edge_calc_face_angle_ex`: the angle between the two faces on an edge.
    #[must_use]
    pub fn edge_calc_face_angle_ex(&self, e: EdgeId, fallback: f32) -> f32 {
        match self.edge_face_pair(e) {
            Some((f1, f2)) => angle_normalized_v3v3(self.faces[f1].no, self.faces[f2].no),
            None => fallback,
        }
    }

    /// `BM_edge_calc_face_angle`.
    #[must_use]
    pub fn edge_calc_face_angle(&self, e: EdgeId) -> f32 {
        self.edge_calc_face_angle_ex(e, FRAC_PI_2)
    }

    /// `BM_edge_calc_face_angle_with_imat3_ex`.
    #[must_use]
    pub fn edge_calc_face_angle_with_imat3_ex(&self, e: EdgeId, imat3: &Float3x3, fallback: f32) -> f32 {
        match self.edge_face_pair(e) {
            Some((f1, f2)) => {
                let no = |f: FaceId| normalize_v3(imat3.mul_transposed_v3(self.faces[f].no)).0;
                angle_normalized_v3v3(no(f1), no(f2))
            }
            None => fallback,
        }
    }

    /// `BM_edge_calc_face_angle_signed_ex`: negative where the edge is concave.
    #[must_use]
    pub fn edge_calc_face_angle_signed_ex(&self, e: EdgeId, fallback: f32) -> f32 {
        if !self.edge_is_manifold(e) {
            return fallback;
        }
        let angle = self.edge_calc_face_angle_ex(e, fallback);
        if self.edge_is_convex(e) { angle } else { -angle }
    }

    /// `BM_edge_calc_face_angle_signed`.
    #[must_use]
    pub fn edge_calc_face_angle_signed(&self, e: EdgeId) -> f32 {
        self.edge_calc_face_angle_signed_ex(e, FRAC_PI_2)
    }

    /// `BM_edge_calc_face_tangent`: the way into a face from one of its edges.
    #[must_use]
    pub fn edge_calc_face_tangent(&self, e_loop: LoopId) -> Float3 {
        let (v1, v2) = self.loop_edge_verts(e_loop);
        let tvec = sub_v3(self.verts[v1].co, self.verts[v2].co);
        normalize_v3(cross_v3(tvec, self.faces[self.loops[e_loop].f].no)).0
    }

    /// `BM_vert_calc_edge_angle_ex`: how much the line bends at a vertex with two edges.
    #[must_use]
    pub fn vert_calc_edge_angle_ex(&self, v: VertId, fallback: f32) -> f32 {
        match self.vert_edge_pair(v) {
            Some((e1, e2)) => {
                let co = |e: EdgeId| self.verts[self.edges[e].other_vert(v)].co;
                PI - angle_v3v3v3(co(e1), self.verts[v].co, co(e2))
            }
            None => fallback,
        }
    }

    /// `BM_vert_calc_edge_angle`.
    #[must_use]
    pub fn vert_calc_edge_angle(&self, v: VertId) -> f32 {
        self.vert_calc_edge_angle_ex(v, FRAC_PI_2)
    }

    /// `BM_vert_calc_shell_factor`: how much further a vertex must move along its normal for its faces to
    /// move one unit.
    #[must_use]
    pub fn vert_calc_shell_factor(&self, v: VertId) -> f32 {
        self.shell_factor(v, self.verts[v].no, |_| true).0
    }

    /// `BM_vert_calc_shell_factor_ex`: only for the faces with a flag, along another normal.
    #[must_use]
    pub fn vert_calc_shell_factor_ex(&self, v: VertId, no: Float3, hflag: u8) -> f32 {
        let (factor, angle, used, total) = self.shell_factor(v, no, |f| self.faces[f].test(hflag));
        // Without faces that have it, those it has.
        if angle == 0.0 && total != 0 && used == 0 { self.vert_calc_shell_factor(v) } else { factor }
    }

    fn shell_factor(&self, v: VertId, no: Float3, test: impl Fn(FaceId) -> bool) -> (f32, f32, usize, usize) {
        let (mut accum_shell, mut accum_angle, mut used, mut total) = (0.0f32, 0.0f32, 0, 0);
        for l in self.loops_of_vert(v) {
            let f = self.loops[l].f;
            if test(f) {
                let face_angle = self.loop_calc_face_angle(l);
                accum_shell += shell_v3v3_normalized_to_dist(no, self.faces[f].no) * face_angle;
                accum_angle += face_angle;
                used += 1;
            }
            total += 1;
        }
        let factor = if accum_angle == 0.0 { 1.0 } else { accum_shell / accum_angle };
        (factor, accum_angle, used, total)
    }

    /// `BM_vert_calc_median_tagged_edge_length`.
    #[must_use]
    pub fn vert_calc_median_tagged_edge_length(&self, v: VertId) -> f32 {
        let (mut length, mut tot) = (0.0f32, 0);
        for e in self.edges_of_vert(v) {
            if self.verts[self.edges[e].other_vert(v)].test(BM_ELEM_TAG) {
                length += self.edge_calc_length(e);
            }
            tot += 1;
        }
        if tot == 0 { 0.0 } else { length / tot as f32 }
    }

    /// `BM_face_find_shortest_loop`: the loop on the face's shortest edge.
    #[must_use]
    pub fn face_find_shortest_loop(&self, f: FaceId) -> LoopId {
        let (mut best, mut best_len) = (self.faces[f].l_first, f32::MAX);
        for l in self.loops_of_face(f) {
            let len_sq = len_squared_v3v3(self.loop_co(l), self.loop_co(self.loops[l].next));
            if len_sq <= best_len {
                (best, best_len) = (l, len_sq);
            }
        }
        best
    }

    /// `BM_face_find_longest_loop`.
    #[must_use]
    pub fn face_find_longest_loop(&self, f: FaceId) -> LoopId {
        let (mut best, mut best_len) = (self.faces[f].l_first, 0.0);
        for l in self.loops_of_face(f) {
            let len_sq = len_squared_v3v3(self.loop_co(l), self.loop_co(self.loops[l].next));
            if len_sq >= best_len {
                (best, best_len) = (l, len_sq);
            }
        }
        best
    }

    /// `BM_edge_exists`: the edge between two vertices. Looks around both at once.
    #[must_use]
    pub fn edge_exists(&self, v_a: VertId, v_b: VertId) -> Option<EdgeId> {
        self.edges_of_vert(v_a).zip(self.edges_of_vert(v_b)).find_map(|(e_a, e_b)| {
            if self.edges[e_a].has_vert(v_b) {
                Some(e_a)
            } else if self.edges[e_b].has_vert(v_a) {
                Some(e_b)
            } else {
                None
            }
        })
    }

    /// `BM_edge_find_double`: another edge with the same vertices.
    #[must_use]
    pub fn edge_find_double(&self, e: EdgeId) -> Option<EdgeId> {
        let [v, v_other] = self.verts_of_edge(e);
        let mut e_iter = self.disk_edge_next(e, v);
        while e_iter != e {
            if self.edges[e_iter].has_vert(v_other) {
                return Some(e_iter);
            }
            e_iter = self.disk_edge_next(e_iter, v);
        }
        None
    }

    /// `BM_edge_find_first_loop_visible`.
    #[must_use]
    pub fn edge_find_first_loop_visible(&self, e: EdgeId) -> Option<LoopId> {
        self.loops_of_edge(e).find(|&l| !self.faces[self.loops[l].f].test(BM_ELEM_HIDDEN))
    }

    /// `BM_face_exists`: the face with these vertices in this order, either way round.
    #[must_use]
    pub fn face_exists(&self, verts: &[VertId]) -> Option<FaceId> {
        let (&first, &second) = (verts.first()?, verts.get(1)?);
        for l in self.edges_of_vert(first).flat_map(|e| self.loops_of_edge(e)) {
            let this = self.loops[l];
            if this.v != first || self.faces[this.f].len != verts.len() {
                continue;
            }
            let rest = verts.iter().skip(2);
            let same = if self.loops[this.next].v == second {
                self.loops_from(l).skip(2).zip(rest).all(|(l, &v)| self.loops[l].v == v)
            } else if self.loops[this.prev].v == second {
                let mut l = this.prev;
                rest.copied().all(|v| {
                    l = self.loops[l].prev;
                    self.loops[l].v == v
                })
            } else {
                false
            };
            if same {
                return Some(this.f);
            }
        }
        None
    }

    /// `BM_face_exists_subset_from_face`: a face of length `f_len` on the vertices from `l_a` to `l_b`.
    #[must_use]
    pub fn face_exists_subset_from_face(&self, l_a: LoopId, l_b: LoopId, f_len: usize) -> Option<FaceId> {
        let (a, b) = (self.loops[l_a], self.loops[l_b]);
        let e_exists = self.edge_exists(a.v, b.v)?;
        self.loops_of_edge(e_exists)
            .find(|&l| {
                let this = self.loops[l];
                if self.faces[this.f].len != f_len {
                    return false;
                }
                if this.v == a.v {
                    self.face_pair_overlap_swap_winding(a.next, b.prev, this.prev)
                } else {
                    self.face_pair_overlap_same_winding(a.next, b.prev, self.loops[this.next].next)
                }
            })
            .map(|l| self.loops[l].f)
    }

    /// `BM_face_find_double`: another face with the same edges.
    #[must_use]
    pub fn face_find_double(&self, f: FaceId) -> Option<FaceId> {
        let first = self.faces[f].l_first;
        let len = self.faces[f].len;
        self.loops_of_loop(first)
            .find(|&other| {
                if self.faces[self.loops[other].f].len != len {
                    return false;
                }
                let forward = self.loops[other].v == self.loops[first].v;
                let mut l_a = first;
                self.loops_from(other).all(|l_b| {
                    let same = self.loops[l_a].e == self.loops[l_b].e;
                    l_a = if forward { self.loops[l_a].next } else { self.loops[l_a].prev };
                    same
                })
            })
            .map(|l| self.loops[l].f)
    }

    /// `BM_face_exists_multi`: faces that exist fill the outline given by its vertices and edges.
    pub fn face_exists_multi(&self, verts: &[VertId], edges: &[EdgeId]) -> bool {
        // The faces on the outline all of whose vertices are on it.
        let on_outline: rustc_hash::FxHashSet<VertId> = verts.iter().copied().collect();
        let outline: rustc_hash::FxHashSet<EdgeId> = edges.iter().copied().collect();
        let mut filling = rustc_hash::FxHashSet::default();
        for f in edges.iter().flat_map(|&e| self.faces_of_edge(e)) {
            if !filling.contains(&f) && self.verts_of_face(f).all(|v| on_outline.contains(&v)) {
                filling.insert(f);
            }
        }
        // Every edge inside must be between two of them.
        !filling.is_empty()
            && verts.iter().all(|&v| {
                self.edges_of_vert(v).all(|e| {
                    let [v1, v2] = self.verts_of_edge(e);
                    outline.contains(&e)
                        || !on_outline.contains(&v1)
                        || !on_outline.contains(&v2)
                        || self.faces_of_edge(e).filter(|f| filling.contains(f)).count() == 2
                })
            })
    }

    /// `BM_face_exists_multi_edge`.
    pub fn face_exists_multi_edge(&mut self, edges: &[EdgeId]) -> bool {
        let mut verts = Vec::with_capacity(edges.len());
        for &e in edges {
            let pair = self.verts_of_edge(e);
            for v in pair {
                self.verts[v].enable(BM_ELEM_INTERNAL_TAG);
            }
        }
        for &e in edges {
            for v in self.verts_of_edge(e) {
                if self.verts[v].test(BM_ELEM_INTERNAL_TAG) {
                    self.verts[v].disable(BM_ELEM_INTERNAL_TAG);
                    verts.push(v);
                }
            }
        }
        verts.len() == edges.len() && self.face_exists_multi(&verts, edges)
    }

    /// `BM_face_exists_overlap`: a face that has all of `verts`.
    #[must_use]
    pub fn face_exists_overlap(&self, verts: &[VertId]) -> Option<FaceId> {
        let mut seen = rustc_hash::FxHashSet::default();
        verts
            .iter()
            .flat_map(|&v| self.faces_of_vert(v))
            .filter(|&f| seen.insert(f))
            .find(|&f| self.verts_in_face_count(verts, f) >= verts.len())
    }

    /// `BM_face_exists_overlap_subset`: a face that has only vertices of `verts`. As the original, the
    /// answer is that of the face looked at last, and no vertex's faces are looked at beyond one found.
    pub fn face_exists_overlap_subset(&mut self, verts: &[VertId]) -> bool {
        for &v in verts {
            self.verts[v].api_enable(FLAG_OVERLAP);
        }
        let (mut is_overlap, mut seen) = (false, rustc_hash::FxHashSet::default());
        for &v in verts {
            for f in self.faces_of_vert(v) {
                if self.faces[f].len > verts.len() || seen.contains(&f) {
                    continue;
                }
                is_overlap = self.verts_of_face(f).all(|v| self.verts[v].api_test(FLAG_OVERLAP));
                if is_overlap {
                    break;
                }
                seen.insert(f);
            }
        }
        for &v in verts {
            self.verts[v].api_disable(FLAG_OVERLAP);
        }
        is_overlap
    }

    /// `BM_vert_is_all_edge_flag_test`.
    #[must_use]
    pub fn vert_is_all_edge_flag_test(&self, v: VertId, hflag: u8, respect_hide: bool) -> bool {
        self.edges_of_vert(v).all(|e| (respect_hide && self.edges[e].test(BM_ELEM_HIDDEN)) || self.edges[e].test(hflag))
    }

    /// `BM_vert_is_all_face_flag_test`.
    #[must_use]
    pub fn vert_is_all_face_flag_test(&self, v: VertId, hflag: u8, respect_hide: bool) -> bool {
        self.faces_of_vert(v).all(|f| (respect_hide && self.faces[f].test(BM_ELEM_HIDDEN)) || self.faces[f].test(hflag))
    }

    /// `BM_edge_is_all_face_flag_test`.
    #[must_use]
    pub fn edge_is_all_face_flag_test(&self, e: EdgeId, hflag: u8, respect_hide: bool) -> bool {
        self.faces_of_edge(e).all(|f| (respect_hide && self.faces[f].test(BM_ELEM_HIDDEN)) || self.faces[f].test(hflag))
    }

    /// `BM_edge_is_any_face_flag_test`.
    #[must_use]
    pub fn edge_is_any_face_flag_test(&self, e: EdgeId, hflag: u8) -> bool {
        self.faces_of_edge(e).any(|f| self.faces[f].test(hflag))
    }

    /// `BM_edge_is_any_vert_flag_test`.
    #[must_use]
    pub fn edge_is_any_vert_flag_test(&self, e: EdgeId, hflag: u8) -> bool {
        self.verts_of_edge(e).into_iter().any(|v| self.verts[v].test(hflag))
    }

    /// `BM_face_is_any_vert_flag_test`.
    #[must_use]
    pub fn face_is_any_vert_flag_test(&self, f: FaceId, hflag: u8) -> bool {
        self.verts_of_face(f).any(|v| self.verts[v].test(hflag))
    }

    /// `BM_face_is_any_edge_flag_test`.
    #[must_use]
    pub fn face_is_any_edge_flag_test(&self, f: FaceId, hflag: u8) -> bool {
        self.edges_of_face(f).any(|e| self.edges[e].test(hflag))
    }

    /// `BM_edge_is_any_face_len_test`.
    #[must_use]
    pub fn edge_is_any_face_len_test(&self, e: EdgeId, len: usize) -> bool {
        self.faces_of_edge(e).any(|f| self.faces[f].len == len)
    }

    /// `BM_face_is_normal_valid`.
    #[must_use]
    pub fn face_is_normal_valid(&self, f: FaceId) -> bool {
        const EPS: f32 = 0.0001;
        !(len_squared_v3v3(self.face_calc_normal(f), self.faces[f].no) >= EPS * EPS)
    }

    /// `BM_mesh_calc_volume`.
    #[must_use]
    pub fn calc_volume(&self, is_signed: bool) -> f64 {
        let mut vol = 0.0;
        for f in self.faces.ids() {
            let (loops, tris) = self.face_calc_tessellation(f, false);
            let mut face = 0.0;
            for tri in tris {
                let [p1, p2, p3] =
                    tri.map(|i| self.loop_co(loops.get(i as usize).copied().unwrap_or_default()).map(f64::from));
                let cross =
                    [p2[1] * p3[2] - p2[2] * p3[1], p2[2] * p3[0] - p2[0] * p3[2], p2[0] * p3[1] - p2[1] * p3[0]];
                face += p1[0] * cross[0] + p1[1] * cross[1] + p1[2] * cross[2];
            }
            vol += (1.0 / 6.0) * face;
        }
        if is_signed { vol } else { vol.abs() }
    }

    /// `BM_mesh_calc_face_groups`: connected faces, as indices and where each group is among them. Only
    /// faces with `hflag_test` when it isn't 0; connected through edges (`BM_EDGE`) or vertices
    /// (`BM_VERT`), where `filter` lets a loop through, and `filter_pair` a pair of loops.
    pub fn calc_face_groups(
        &mut self,
        filter: impl Fn(&Self, LoopId) -> bool,
        filter_pair: impl Fn(&Self, LoopId, LoopId) -> bool,
        hflag_test: u8,
        htype_step: u8,
    ) -> (Vec<FaceId>, Vec<Group>) {
        let (mut array, mut groups, mut tot_faces) = (Vec::new(), Vec::new(), 0);
        for (i, f) in self.faces.iter_mut().enumerate() {
            let used = hflag_test == 0 || f.test(hflag_test);
            tot_faces += usize::from(used);
            f.set(BM_ELEM_TAG, !used);
            f.set_index(i);
        }
        self.elem_index_dirty &= !BM_FACE;
        let (mut at, mut stack) = (0, Vec::new());
        while array.len() != tot_faces {
            while let Some(f) = self.faces.step(&mut at) {
                if !self.faces[f].test(BM_ELEM_TAG) {
                    self.faces[f].enable(BM_ELEM_TAG);
                    stack.push(f);
                    break;
                }
            }
            if stack.is_empty() {
                debug_assert!(false, "faces are missing from the groups");
                break;
            }
            let start = array.len();
            while let Some(f) = stack.pop() {
                array.push(f);
                let loops: Vec<LoopId> = self.loops_of_face(f).collect();
                // As the original, both steps look at the other loops on the edge.
                for step in [BM_EDGE, BM_VERT] {
                    if htype_step & step == 0 {
                        continue;
                    }
                    for &l in &loops {
                        if !filter(self, l) {
                            continue;
                        }
                        let others: Vec<FaceId> = self
                            .loops_of_loop(l)
                            .filter(|&o| filter_pair(self, l, o))
                            .map(|o| self.loops[o].f)
                            .collect();
                        for f_other in others {
                            if !self.faces[f_other].test(BM_ELEM_TAG) {
                                self.faces[f_other].enable(BM_ELEM_TAG);
                                stack.push(f_other);
                            }
                        }
                    }
                }
            }
            groups.push((start, array.len() - start));
        }
        (array, groups)
    }

    /// `BM_mesh_calc_edge_groups`: connected edges, as [`Self::calc_face_groups`]; `filter` says which
    /// vertices connect.
    pub fn calc_edge_groups(
        &mut self,
        filter: impl Fn(&Self, VertId) -> bool,
        hflag_test: u8,
    ) -> (Vec<EdgeId>, Vec<Group>) {
        let (mut array, mut groups, mut tot_edges) = (Vec::new(), Vec::new(), 0);
        for (i, e) in self.edges.iter_mut().enumerate() {
            let used = hflag_test == 0 || e.test(hflag_test);
            tot_edges += usize::from(used);
            e.set(BM_ELEM_TAG, !used);
            e.set_index(i);
        }
        self.elem_index_dirty &= !BM_EDGE;
        let (mut at, mut stack) = (0, Vec::new());
        while array.len() != tot_edges {
            while let Some(e) = self.edges.step(&mut at) {
                if !self.edges[e].test(BM_ELEM_TAG) {
                    self.edges[e].enable(BM_ELEM_TAG);
                    stack.push(e);
                    break;
                }
            }
            if stack.is_empty() {
                debug_assert!(false, "edges are missing from the groups");
                break;
            }
            let start = array.len();
            while let Some(e) = stack.pop() {
                array.push(e);
                for v in self.verts_of_edge(e) {
                    if filter(self, v) {
                        let others: Array<EdgeId> = self.edges_of_vert(v).collect();
                        for e_other in others {
                            if !self.edges[e_other].test(BM_ELEM_TAG) {
                                self.edges[e_other].enable(BM_ELEM_TAG);
                                stack.push(e_other);
                            }
                        }
                    }
                }
            }
            groups.push((start, array.len() - start));
        }
        (array, groups)
    }
}
