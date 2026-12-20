// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/intern/bmesh_structure.cc and bmesh_structure_inline.hh (v5.3.1).

//! The circular lists of the structure: the disk list (edges around a vertex) and the radial list
//! (loops on an edge). Their order is part of the results: tools walk them.

use crate::bmesh_class::{BM_ELEM_HIDDEN, BMesh, DiskLink, EdgeId, FaceId, LoopId, VertId};
use crate::bmesh_iterators::{Cursor, LoopsOfEdge};

/// `BM_LOOP_RADIAL_MAX`: a longer radial list is broken.
const BM_LOOP_RADIAL_MAX: usize = 10_000;

impl BMesh {
    /// `bmesh_disk_edge_next`.
    #[inline]
    #[must_use]
    pub fn disk_edge_next(&self, e: EdgeId, v: VertId) -> EdgeId {
        self.edges[e].disk_link(v).next
    }

    /// `bmesh_disk_edge_prev`.
    #[inline]
    #[must_use]
    pub fn disk_edge_prev(&self, e: EdgeId, v: VertId) -> EdgeId {
        self.edges[e].disk_link(v).prev
    }

    /// `bmesh_disk_vert_swap`.
    fn disk_vert_swap(&mut self, e: EdgeId, v_dst: VertId, v_src: VertId) {
        let edge = &mut self.edges[e];
        if edge.v1 == v_src {
            edge.v1 = v_dst;
            edge.v1_disk_link = DiskLink::NONE;
        } else if edge.v2 == v_src {
            edge.v2 = v_dst;
            edge.v2_disk_link = DiskLink::NONE;
        } else {
            debug_assert!(false, "{v_src:?} isn't in {e:?}");
        }
    }

    /// `bmesh_edge_vert_swap`: gives an edge and the loops on it another vertex.
    pub(crate) fn edge_vert_swap(&mut self, e: EdgeId, v_dst: VertId, v_src: VertId) {
        let mut radial = LoopsOfEdge::new(self, e);
        while let Some(l) = radial.step(self) {
            if self.loops[l].v == v_src {
                self.loops[l].v = v_dst;
            } else {
                let next = self.loops[l].next;
                if self.loops[next].v == v_src {
                    self.loops[next].v = v_dst;
                }
            }
        }
        self.disk_vert_replace(e, v_dst, v_src);
    }

    /// `bmesh_disk_vert_replace`: moves an edge from one vertex's disk list to another's.
    pub(crate) fn disk_vert_replace(&mut self, e: EdgeId, v_dst: VertId, v_src: VertId) {
        self.disk_edge_remove(e, v_src);
        self.disk_vert_swap(e, v_dst, v_src);
        self.disk_edge_append(e, v_dst);
        debug_assert!(self.edges[e].v1 != self.edges[e].v2);
    }

    /// `bmesh_disk_edge_append`.
    pub(crate) fn disk_edge_append(&mut self, e: EdgeId, v: VertId) {
        let first = self.verts[v].e;
        if first.is_none() {
            self.verts[v].e = e;
            *self.edges[e].disk_link_mut(v) = DiskLink { next: e, prev: e };
            return;
        }
        let last = self.edges[first].disk_link(v).prev;
        *self.edges[e].disk_link_mut(v) = DiskLink { next: first, prev: last };
        self.edges[first].disk_link_mut(v).prev = e;
        if last.is_some() {
            self.edges[last].disk_link_mut(v).next = e;
        }
    }

    /// `bmesh_disk_edge_remove`.
    pub(crate) fn disk_edge_remove(&mut self, e: EdgeId, v: VertId) {
        let link = *self.edges[e].disk_link(v);
        if link.prev.is_some() {
            self.edges[link.prev].disk_link_mut(v).next = link.next;
        }
        if link.next.is_some() {
            self.edges[link.next].disk_link_mut(v).prev = link.prev;
        }
        if self.verts[v].e == e {
            self.verts[v].e = if e == link.next { EdgeId::NONE } else { link.next };
        }
        *self.edges[e].disk_link_mut(v) = DiskLink::NONE;
    }

    /// `bmesh_disk_count`: the number of edges of a vertex.
    #[must_use]
    pub fn disk_count(&self, v: VertId) -> usize {
        self.edges_of_vert(v).count()
    }

    /// `bmesh_disk_count_at_most`.
    #[must_use]
    pub fn disk_count_at_most(&self, v: VertId, count_max: usize) -> usize {
        self.edges_of_vert(v).take(count_max).count()
    }

    /// `bmesh_disk_facevert_count`: the number of loops (face corners) of a vertex.
    #[must_use]
    pub fn disk_facevert_count(&self, v: VertId) -> usize {
        self.edges_of_vert(v).map(|e| self.loops_of_edge(e).filter(|&l| self.loops[l].v == v).count()).sum()
    }

    /// `bmesh_disk_facevert_count_at_most`.
    #[must_use]
    pub fn disk_facevert_count_at_most(&self, v: VertId, count_max: usize) -> usize {
        self.edges_of_vert(v)
            .flat_map(|e| self.loops_of_edge(e))
            .filter(|&l| self.loops[l].v == v)
            .take(count_max)
            .count()
    }

    /// `bmesh_disk_faceloop_find_first`.
    pub(crate) fn disk_faceloop_find_first(&self, e: EdgeId, v: VertId) -> Option<LoopId> {
        let mut e_iter = e;
        loop {
            if let Some(l) = self.edges[e_iter].l.opt() {
                return Some(if self.loops[l].v == v { l } else { self.loops[l].next });
            }
            e_iter = self.disk_edge_next(e_iter, v);
            if e_iter == e || e_iter.is_none() {
                return None;
            }
        }
    }

    /// `bmesh_disk_faceloop_find_first_visible`.
    pub(crate) fn disk_faceloop_find_first_visible(&self, v: VertId) -> Option<LoopId> {
        self.edges_of_vert(v)
            .filter(|&e| !self.edges[e].test(BM_ELEM_HIDDEN))
            .flat_map(|e| self.loops_of_edge(e))
            .find(|&l| !self.faces[self.loops[l].f].test(BM_ELEM_HIDDEN))
            .map(|l| if self.loops[l].v == v { l } else { self.loops[l].next })
    }

    /// `bmesh_disk_faceedge_find_next`: the next edge around `v` on which a face's corner at `v` starts.
    pub(crate) fn disk_faceedge_find_next(&self, e: EdgeId, v: VertId) -> EdgeId {
        let mut e_find = self.disk_edge_next(e, v);
        loop {
            if self.edges[e_find].l.opt().is_some_and(|l| self.radial_facevert_check(l, v)) {
                return e_find;
            }
            e_find = self.disk_edge_next(e_find, v);
            if e_find == e || e_find.is_none() {
                return e;
            }
        }
    }

    /// `bmesh_radial_loop_append`.
    pub(crate) fn radial_loop_append(&mut self, e: EdgeId, l: LoopId) {
        let first = self.edges[e].l;
        if first.is_none() {
            self.loops[l].radial_next = l;
            self.loops[l].radial_prev = l;
        } else {
            let next = self.loops[first].radial_next;
            self.loops[l].radial_prev = first;
            self.loops[l].radial_next = next;
            self.loops[next].radial_prev = l;
            self.loops[first].radial_next = l;
        }
        self.edges[e].l = l;
        debug_assert!(self.loops[l].e.is_none() || self.loops[l].e == e, "{l:?} is on another edge");
        self.loops[l].e = e;
    }

    /// `bmesh_radial_loop_remove`.
    pub(crate) fn radial_loop_remove(&mut self, e: EdgeId, l: LoopId) {
        debug_assert!(self.loops[l].e == e, "{l:?} is on another edge");
        let next = self.loops[l].radial_next;
        if self.edges[e].l == l {
            self.edges[e].l = if next == l { LoopId::NONE } else { next };
        }
        self.radial_loop_unlink(l);
    }

    /// `bmesh_radial_loop_unlink`.
    pub(crate) fn radial_loop_unlink(&mut self, l: LoopId) {
        let (next, prev) = (self.loops[l].radial_next, self.loops[l].radial_prev);
        if next != l {
            self.loops[next].radial_prev = prev;
            self.loops[prev].radial_next = next;
        }
        let this = &mut self.loops[l];
        this.radial_next = LoopId::NONE;
        this.radial_prev = LoopId::NONE;
        this.e = EdgeId::NONE;
    }

    /// `bmesh_radial_faceloop_find_first`.
    pub(crate) fn radial_faceloop_find_first(&self, l: LoopId, v: VertId) -> Option<LoopId> {
        self.radial(l).find(|&l| self.loops[l].v == v)
    }

    /// `bmesh_radial_faceloop_find_next`.
    pub(crate) fn radial_faceloop_find_next(&self, l: LoopId, v: VertId) -> LoopId {
        self.radial(l).skip(1).find(|&l| self.loops[l].v == v).unwrap_or(l)
    }

    /// `bmesh_radial_length`: the number of loops on an edge, given one of them.
    #[must_use]
    pub fn radial_length(&self, l: LoopId) -> usize {
        if l.is_none() { 0 } else { self.radial(l).take(BM_LOOP_RADIAL_MAX).count() }
    }

    /// `bmesh_radial_facevert_check`.
    pub(crate) fn radial_facevert_check(&self, l: LoopId, v: VertId) -> bool {
        self.radial(l).any(|l| self.loops[l].v == v)
    }

    /// `bmesh_loop_validate`: a face's loops form one ring of its length, both ways round.
    #[must_use]
    pub fn loop_validate(&self, f: FaceId) -> bool {
        let (len, first) = (self.faces[f].len, self.faces[f].l_first);
        if first.is_none() || !self.loops.contains(first) {
            return false;
        }
        let ring = |step: fn(&crate::bmesh_class::BMLoop) -> LoopId| {
            let mut l = step(&self.loops[first]);
            for _ in 1..len {
                if l == first || !self.loops.contains(l) || self.loops[l].f != f {
                    return false;
                }
                l = step(&self.loops[l]);
            }
            l == first
        };
        ring(|l| l.next) && ring(|l| l.prev)
    }

    /// The whole structure is consistent: every list is a ring and the counts agree. What is wrong
    /// otherwise, for tests (after `BM_mesh_validate` and `bmesh_elem_check`).
    pub fn validate(&self) -> Result<(), String> {
        let check = |ok: bool, what: &dyn Fn() -> String| if ok { Ok(()) } else { Err(what()) };
        for e in self.edges.ids() {
            let edge = self.edges[e];
            check(edge.v1 != edge.v2 && self.verts.contains(edge.v1) && self.verts.contains(edge.v2), &|| {
                format!("{e:?} has bad vertices")
            })?;
            for v in [edge.v1, edge.v2] {
                let link = edge.disk_link(v);
                let around = self.edges.contains(link.next)
                    && self.edges.contains(link.prev)
                    && self.disk_edge_prev(link.next, v) == e
                    && self.disk_edge_next(link.prev, v) == e;
                check(around, &|| format!("{e:?} is badly linked at {v:?}"))?;
                check(self.edges_of_vert(v).any(|o| o == e), &|| format!("{e:?} isn't in the disk of {v:?}"))?;
            }
        }
        for v in self.verts.ids() {
            let ok = self.verts[v].e.is_none()
                || (self.edges.contains(self.verts[v].e) && self.edges[self.verts[v].e].has_vert(v));
            check(ok, &|| format!("{v:?} has a bad edge"))?;
        }
        let mut loops = 0;
        for f in self.faces.ids() {
            check(self.loop_validate(f), &|| format!("{f:?} isn't a ring of {} loops", self.faces[f].len))?;
            for l in self.loops_of_face(f) {
                loops += 1;
                let this = self.loops[l];
                let edge = self.edges.contains(this.e)
                    && self.edges[this.e].has_verts(this.v, self.loops[this.next].v)
                    && self.loops_of_edge(this.e).any(|o| o == l);
                check(edge, &|| format!("{l:?} of {f:?} is on a wrong edge"))?;
                let radial =
                    self.loops[this.radial_next].radial_prev == l && self.loops[this.radial_prev].radial_next == l;
                check(radial, &|| format!("{l:?} is badly linked on its edge"))?;
            }
        }
        check(loops == self.totloop(), &|| format!("{} loops, {loops} in faces", self.totloop()))?;
        let clean = self.verts.iter().all(|v| v.head.api_flag == 0)
            && self.edges.iter().all(|e| e.head.api_flag == 0)
            && self.loops.iter().all(|l| l.head.api_flag == 0)
            && self.faces.iter().all(|f| f.head.api_flag == 0);
        check(clean, &|| "a function left its marks".into())
    }
}
