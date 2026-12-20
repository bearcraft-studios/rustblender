// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/intern/bmesh_walkers.cc and bmesh_walkers_impl.cc (v5.3.1). Ported
// so far: the shells of vertices, the islands of faces and the islands of corner data. Waiting: the
// loops and rings of edges and faces, which the selection tools use.

//! Walkers: going from element to element over a mesh. Each gives everything it reaches from where it
//! starts, in the original's order, and doesn't give anything twice, over several starts too.

use crate::bmesh_class::{BM_ELEM_HIDDEN, BMesh, EdgeId, ElemId, FaceId, LoopId, VertId};
use rustc_hash::FxHashSet;
use std::collections::VecDeque;

/// What a walker may go over (`BMW_init`): elements with a flag of the running operator (0 for all), and
/// with `test_hidden` (`BMW_FLAG_TEST_HIDDEN`) only visible ones.
#[derive(Clone, Copy, Debug, Default)]
pub struct WalkMask {
    pub edge: i16,
    pub face: i16,
    pub test_hidden: bool,
}

impl WalkMask {
    /// `bmw_mask_check_edge`.
    fn check_edge(self, bm: &BMesh, e: EdgeId) -> bool {
        !(self.test_hidden && bm.edges[e].test(BM_ELEM_HIDDEN)) && (self.edge == 0 || bm.oflag_test(e, self.edge))
    }

    /// `bmw_mask_check_face`.
    fn check_face(self, bm: &BMesh, f: FaceId) -> bool {
        !(self.test_hidden && bm.faces[f].test(BM_ELEM_HIDDEN)) && (self.face == 0 || bm.oflag_test(f, self.face))
    }
}

/// `BMW_VERT_SHELL`: edges connected through vertices.
#[derive(Debug, Default)]
pub struct VertShellWalker {
    pub mask: WalkMask,
    visited: FxHashSet<EdgeId>,
}

impl VertShellWalker {
    #[must_use]
    pub fn new(mask: WalkMask) -> Self {
        Self { mask, visited: FxHashSet::default() }
    }

    fn visit(&mut self, bm: &BMesh, e: EdgeId, states: &mut VecDeque<EdgeId>) {
        if !self.visited.contains(&e) && self.mask.check_edge(bm, e) {
            self.visited.insert(e);
            states.push_back(e);
        }
    }

    /// Everything reached from a vertex.
    pub fn walk(&mut self, bm: &BMesh, v: VertId) -> Vec<EdgeId> {
        let (mut states, mut out) = (VecDeque::new(), Vec::new());
        for e in bm.edges_of_vert(v) {
            self.visit(bm, e, &mut states);
        }
        while let Some(e) = states.pop_front() {
            for v in bm.verts_of_edge(e) {
                for e2 in bm.edges_of_vert(v) {
                    self.visit(bm, e2, &mut states);
                }
            }
            out.push(e);
        }
        out
    }
}

/// `BMW_ISLAND`, `BMW_ISLAND_MANIFOLD`: faces connected through edges; with `only_manifold` not through
/// edges that more than two of them are on.
#[derive(Debug, Default)]
pub struct IslandWalker {
    pub mask: WalkMask,
    pub only_manifold: bool,
    visited: FxHashSet<FaceId>,
}

impl IslandWalker {
    #[must_use]
    pub fn new(mask: WalkMask, only_manifold: bool) -> Self {
        Self { mask, only_manifold, visited: FxHashSet::default() }
    }

    /// Everything reached from a face, itself first.
    pub fn walk(&mut self, bm: &BMesh, f: FaceId) -> Vec<FaceId> {
        let (mut states, mut out) = (VecDeque::new(), Vec::new());
        if self.mask.check_face(bm, f) {
            self.visited.insert(f);
            states.push_back(f);
        }
        while let Some(cur) = states.pop_front() {
            for l in bm.loops_of_face(cur) {
                if !self.mask.check_edge(bm, bm.loops[l].e) {
                    continue;
                }
                let others = || bm.loops_of_loop(l).map(|o| bm.loops[o].f).filter(|&f| self.mask.check_face(bm, f));
                if self.only_manifold && bm.loops[l].radial_next != l && others().take(2).count() != 1 {
                    continue;
                }
                // One new face per edge.
                let next = others().find(|f| *f != cur && !self.visited.contains(f));
                if let Some(f) = next {
                    self.visited.insert(f);
                    states.push_back(f);
                }
            }
            out.push(cur);
        }
        out
    }
}

/// `BMW_LOOPDATA_ISLAND`: corners connected through edges with the same values of a layer at both ends.
#[derive(Debug)]
pub struct LoopDataIslandWalker {
    pub mask: WalkMask,
    pub layer: usize,
    visited: FxHashSet<LoopId>,
}

impl LoopDataIslandWalker {
    #[must_use]
    pub fn new(mask: WalkMask, layer: usize) -> Self {
        Self { mask, layer, visited: FxHashSet::default() }
    }

    /// `BMW_begin` and `BMW_step` until the end: everything reached from a loop, itself first.
    pub fn walk(&mut self, bm: &BMesh, l: LoopId) -> Vec<LoopId> {
        let Some(data) = bm.ldata.layers.get(self.layer).map(|d| &d.data) else { return Vec::new() };
        let (mut states, mut out) = (Vec::new(), Vec::new());
        if self.visited.insert(l) {
            states.push(l);
        }
        while let Some(l) = states.pop() {
            out.push(l);
            if !self.mask.check_edge(bm, bm.loops[l].e) {
                continue;
            }
            // Around both ends of the edge.
            for l_pivot in [l, bm.loops[l].next] {
                let v_pivot = bm.loops[l_pivot].v;
                for l_first in bm.loops_of_vert(v_pivot) {
                    for l_radial in bm.radial(l_first) {
                        let radial = bm.loops[l_radial];
                        if self.visited.contains(&l_radial)
                            || (radial.v != v_pivot && !self.mask.check_edge(bm, radial.e))
                        {
                            continue;
                        }
                        let l_other = if radial.v == v_pivot { l_radial } else { radial.next };
                        if data.equals(l_pivot.slot(), l_other.slot()) {
                            self.visited.insert(l_radial);
                            states.push(l_radial);
                        }
                    }
                    // An open edge that ends here has no loop at the vertex.
                    if self.mask.edge != 0 {
                        let l_boundary = bm.loops[l_first].prev;
                        let e = bm.loops[l_boundary].e;
                        if bm.edge_is_boundary(e) && self.mask.check_edge(bm, e) && self.visited.insert(l_boundary) {
                            states.push(l_boundary);
                        }
                    }
                }
            }
        }
        out
    }
}
