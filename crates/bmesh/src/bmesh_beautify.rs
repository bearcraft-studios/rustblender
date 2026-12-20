// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/tools/bmesh_beautify.cc (v5.3.1).

//! Turns edges between triangles until the triangles are as even as they get.

use crate::array::Array;
use crate::bmesh_class::{BM_EDGE, BMesh, EdgeId, LoopId, VertId};
use crate::bmesh_mods::EdgeRotateCheck;
use crate::bmesh_polygon::BeautyFlag;
use blenlib::heap::Heap;
use rustc_hash::FxHashSet;

/// `EdRotState`: an edge and the two vertices across it, to see that it isn't turned for ever.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct RotateState {
    v_pair: [VertId; 2],
    f_pair: [VertId; 2],
}

/// `erot_state_current`.
fn state_current(bm: &BMesh, e: EdgeId) -> RotateState {
    let ordered = |a: VertId, b: VertId| if a > b { [b, a] } else { [a, b] };
    let across = |l: LoopId| bm.loops[bm.loops[l].prev].v;
    let edge = &bm.edges[e];
    RotateState {
        v_pair: ordered(edge.v1, edge.v2),
        f_pair: ordered(across(edge.l), across(bm.loops[edge.l].radial_next)),
    }
}

struct Beautify {
    heap: Heap<EdgeId>,
    edges: Array<EdgeId>,
    seen: Array<FxHashSet<RotateState>>,
    flag: BeautyFlag,
    method: i32,
}

impl Beautify {
    /// `bm_edge_update_beauty_cost_single`.
    fn update(&mut self, bm: &BMesh, e: EdgeId) {
        let Ok(i) = usize::try_from(bm.edges[e].index()) else { return };
        if self.edges.at(i) != Some(&e) {
            return;
        }
        self.heap.remove(i as u32);
        // Never back to where it was.
        let now = state_current(bm, e);
        if self.seen[i].contains(&RotateState { v_pair: now.f_pair, f_pair: now.v_pair }) {
            return;
        }
        let cost = bm.edge_calc_rotate_beauty(e, self.flag, self.method);
        if cost < 0.0 {
            self.heap.insert_or_update(i as u32, cost, e);
        }
    }
}

impl BMesh {
    /// `bm_edge_calc_rotate_beauty`: how much turning an edge between two triangles helps; below zero
    /// is better.
    #[must_use]
    pub fn edge_calc_rotate_beauty(&self, e: EdgeId, flag: BeautyFlag, method: i32) -> f32 {
        let l = self.loops[self.edges[e].l];
        let v1 = self.loops[l.prev].v;
        let v3 = self.loops[self.loops[l.radial_next].prev].v;
        let v4 = self.loops[l.next].v;
        self.verts_calc_rotate_beauty(v1, l.v, v3, v4, flag, method)
    }

    /// `BM_mesh_beautify_fill`: turns the edges as long as it helps. All must be between two triangles.
    /// Turned edges and the faces beside them get the operator flags.
    pub fn beautify_fill(
        &mut self,
        edges: Vec<EdgeId>,
        flag: BeautyFlag,
        method: i32,
        oflag_edge: i16,
        oflag_face: i16,
    ) {
        let n = edges.len();
        let mut b = Beautify { heap: Heap::new(), edges: edges.into(), seen: Array::new(n), flag, method };
        for i in 0..n {
            let e = b.edges[i];
            let cost = self.edge_calc_rotate_beauty(e, flag, method);
            if cost < 0.0 {
                b.heap.insert_or_update(i as u32, cost, e);
            }
            self.edges[e].set_index(i);
        }
        self.elem_index_dirty |= BM_EDGE;
        while let Some(e) = b.heap.pop_min() {
            let i = self.edges[e].uindex();
            let check = EdgeRotateCheck { exists: true, ..EdgeRotateCheck::default() };
            let Some(e) = self.edge_rotate(e, false, check) else { continue };
            b.seen[i].insert(state_current(self, e));
            b.edges[i] = e;
            self.edges[e].set_index(i);
            let l = self.loops[self.edges[e].l];
            let other = self.loops[l.radial_next];
            for e in [l.next, l.prev, other.next, other.prev].map(|l| self.loops[l].e) {
                b.update(self, e);
            }
            if oflag_edge != 0 {
                self.oflag_enable(e, oflag_edge);
            }
            if oflag_face != 0 {
                self.oflag_enable(l.f, oflag_face);
                self.oflag_enable(other.f, oflag_face);
            }
        }
    }
}
