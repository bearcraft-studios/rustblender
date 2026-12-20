// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/intern/bmesh_iterators.cc, bmesh_iterators.hh and
// bmesh_iterators_inline.hh (v5.3.1). Walks over the whole mesh are in bmesh_class.rs.

//! Walks over what belongs to an element: the loops of a face, the edges of a vertex and so on, in the
//! original's order.
//!
//! Every walk comes twice: as an iterator that borrows the mesh (`bm.loops_of_face(f)`), and as a
//! [`Cursor`] that doesn't, for code that changes elements on the way. A cursor has found the next
//! element before it gives one, as `BM_iter_step` has.

use crate::bmesh_class::{BMesh, EdgeId, FaceId, LoopId, VertId};

/// A walk that looks at the mesh only while it steps.
pub trait Cursor {
    type Item;
    /// `BM_iter_step`.
    fn step(&mut self, bm: &BMesh) -> Option<Self::Item>;
}

/// A [`Cursor`] as an iterator.
pub struct Walk<'a, C> {
    bm: &'a BMesh,
    cursor: C,
}

impl<C: Cursor> Iterator for Walk<'_, C> {
    type Item = C::Item;

    #[inline]
    fn next(&mut self) -> Option<C::Item> {
        self.cursor.step(self.bm)
    }
}

/// `BM_LOOPS_OF_FACE`.
#[derive(Clone, Copy, Debug)]
pub struct LoopsOfFace {
    first: LoopId,
    next: LoopId,
}

impl LoopsOfFace {
    #[inline]
    #[must_use]
    pub fn new(bm: &BMesh, f: FaceId) -> Self {
        Self::from_loop(bm.faces[f].l_first)
    }

    /// The face's loops starting at one of them.
    #[inline]
    #[must_use]
    pub fn from_loop(l: LoopId) -> Self {
        Self { first: l, next: l }
    }
}

impl Cursor for LoopsOfFace {
    type Item = LoopId;

    #[inline]
    fn step(&mut self, bm: &BMesh) -> Option<LoopId> {
        let l = self.next.opt()?;
        let next = bm.loops[l].next;
        self.next = if next == self.first { LoopId::NONE } else { next };
        Some(l)
    }
}

/// `BM_LOOPS_OF_EDGE`.
#[derive(Clone, Copy, Debug)]
pub struct LoopsOfEdge {
    first: LoopId,
    next: LoopId,
}

impl LoopsOfEdge {
    #[inline]
    #[must_use]
    pub fn new(bm: &BMesh, e: EdgeId) -> Self {
        Self::from_loop(bm.edges[e].l)
    }

    /// The loops on an edge starting at one of them.
    #[inline]
    #[must_use]
    pub fn from_loop(l: LoopId) -> Self {
        Self { first: l, next: l }
    }

    /// `BM_LOOPS_OF_LOOP`: the other loops on the edge of `l`.
    #[inline]
    #[must_use]
    pub fn others(bm: &BMesh, l: LoopId) -> Self {
        let next = bm.loops[l].radial_next;
        Self { first: l, next: if next == l { LoopId::NONE } else { next } }
    }
}

impl Cursor for LoopsOfEdge {
    type Item = LoopId;

    #[inline]
    fn step(&mut self, bm: &BMesh) -> Option<LoopId> {
        let l = self.next.opt()?;
        let next = bm.loops[l].radial_next;
        self.next = if next == self.first { LoopId::NONE } else { next };
        Some(l)
    }
}

/// `BM_EDGES_OF_VERT`.
#[derive(Clone, Copy, Debug)]
pub struct EdgesOfVert {
    v: VertId,
    first: EdgeId,
    next: EdgeId,
}

impl EdgesOfVert {
    #[inline]
    #[must_use]
    pub fn new(bm: &BMesh, v: VertId) -> Self {
        let e = bm.verts[v].e;
        Self { v, first: e, next: e }
    }
}

impl Cursor for EdgesOfVert {
    type Item = EdgeId;

    #[inline]
    fn step(&mut self, bm: &BMesh) -> Option<EdgeId> {
        let e = self.next.opt()?;
        let next = bm.disk_edge_next(e, self.v);
        self.next = if next == self.first { EdgeId::NONE } else { next };
        Some(e)
    }
}

/// `BM_LOOPS_OF_VERT`: the corners of faces at a vertex, edge by edge around it.
#[derive(Clone, Copy, Debug)]
pub struct LoopsOfVert {
    v: VertId,
    e_first: EdgeId,
    e_next: EdgeId,
    l_first: LoopId,
    l_next: LoopId,
}

impl LoopsOfVert {
    #[must_use]
    pub fn new(bm: &BMesh, v: VertId) -> Self {
        let first = bm.verts[v].e.opt().and_then(|e| bm.disk_faceloop_find_first(e, v));
        let (l, e) = first.map_or((LoopId::NONE, EdgeId::NONE), |l| (l, bm.loops[l].e));
        Self { v, e_first: e, e_next: e, l_first: l, l_next: l }
    }
}

impl Cursor for LoopsOfVert {
    type Item = LoopId;

    fn step(&mut self, bm: &BMesh) -> Option<LoopId> {
        let l = self.l_next.opt()?;
        self.l_next = bm.radial_faceloop_find_next(l, self.v);
        if self.l_next == self.l_first || self.l_next == l {
            // All corners on this edge were given: on to the next edge that has any.
            self.e_next = bm.disk_faceedge_find_next(self.e_next, self.v);
            self.l_next = if self.e_next == self.e_first {
                LoopId::NONE
            } else {
                bm.radial_faceloop_find_first(bm.edges[self.e_next].l, self.v).into()
            };
            self.l_first = self.l_next;
        }
        Some(l)
    }
}

impl BMesh {
    /// `BM_LOOPS_OF_FACE`.
    #[inline]
    pub fn loops_of_face(&self, f: FaceId) -> Walk<'_, LoopsOfFace> {
        Walk { bm: self, cursor: LoopsOfFace::new(self, f) }
    }

    /// The loops of a face from one of them on.
    #[inline]
    pub fn loops_from(&self, l: LoopId) -> Walk<'_, LoopsOfFace> {
        Walk { bm: self, cursor: LoopsOfFace::from_loop(l) }
    }

    /// `BM_VERTS_OF_FACE`.
    #[inline]
    pub fn verts_of_face(&self, f: FaceId) -> impl Iterator<Item = VertId> + '_ {
        self.loops_of_face(f).map(|l| self.loops[l].v)
    }

    /// `BM_EDGES_OF_FACE`.
    #[inline]
    pub fn edges_of_face(&self, f: FaceId) -> impl Iterator<Item = EdgeId> + '_ {
        self.loops_of_face(f).map(|l| self.loops[l].e)
    }

    /// `BM_LOOPS_OF_EDGE`.
    #[inline]
    pub fn loops_of_edge(&self, e: EdgeId) -> Walk<'_, LoopsOfEdge> {
        Walk { bm: self, cursor: LoopsOfEdge::new(self, e) }
    }

    /// The loops on an edge from one of them on.
    #[inline]
    pub fn radial(&self, l: LoopId) -> Walk<'_, LoopsOfEdge> {
        Walk { bm: self, cursor: LoopsOfEdge::from_loop(l) }
    }

    /// `BM_LOOPS_OF_LOOP`.
    #[inline]
    pub fn loops_of_loop(&self, l: LoopId) -> Walk<'_, LoopsOfEdge> {
        Walk { bm: self, cursor: LoopsOfEdge::others(self, l) }
    }

    /// `BM_FACES_OF_EDGE`.
    #[inline]
    pub fn faces_of_edge(&self, e: EdgeId) -> impl Iterator<Item = FaceId> + '_ {
        self.loops_of_edge(e).map(|l| self.loops[l].f)
    }

    /// `BM_VERTS_OF_EDGE`.
    #[inline]
    #[must_use]
    pub fn verts_of_edge(&self, e: EdgeId) -> [VertId; 2] {
        [self.edges[e].v1, self.edges[e].v2]
    }

    /// `BM_EDGES_OF_VERT`.
    #[inline]
    pub fn edges_of_vert(&self, v: VertId) -> Walk<'_, EdgesOfVert> {
        Walk { bm: self, cursor: EdgesOfVert::new(self, v) }
    }

    /// `BM_LOOPS_OF_VERT`.
    #[inline]
    pub fn loops_of_vert(&self, v: VertId) -> Walk<'_, LoopsOfVert> {
        Walk { bm: self, cursor: LoopsOfVert::new(self, v) }
    }

    /// `BM_FACES_OF_VERT`.
    #[inline]
    pub fn faces_of_vert(&self, v: VertId) -> impl Iterator<Item = FaceId> + '_ {
        self.loops_of_vert(v).map(|l| self.loops[l].f)
    }
}
