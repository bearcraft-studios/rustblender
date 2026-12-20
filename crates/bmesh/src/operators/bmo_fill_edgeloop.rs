// SPDX-FileCopyrightText: 2012 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_fill_edgeloop.cc (v5.3.1).

//! Filling closed loops of edges with one face each.

use crate::array::Array;
use crate::bmesh_class::{BM_ELEM_SMOOTH, BM_FACE, BMesh, EdgeId, VertId};
use crate::bmesh_core::NOP;
use crate::bmesh_operators::BMOperator;

const VERT_USED: i16 = 1;
const EDGE_MARK: i16 = 2;
const ELE_OUT: i16 = 4;

pub(crate) fn bmo_edgeloop_fill_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let mat_nr = op.slots_in.int("mat_nr") as i16;
    let use_smooth = op.slots_in.bool("use_smooth");
    let edges = op.slots_in.edges("edges");
    // Closed loops have as many vertices as edges, each on two edges.
    let mut verts: Array<VertId> = Array::with_capacity(edges.len());
    for &e in &edges {
        bm.oflag_enable(e, EDGE_MARK);
        for v in bm.verts_of_edge(e) {
            if !bm.oflag_test(v, VERT_USED) {
                if verts.len() == edges.len() {
                    return;
                }
                bm.oflag_enable(v, VERT_USED);
                verts.push(v);
            }
        }
    }
    let is_marked = |bm: &BMesh, e: EdgeId| bm.oflag_test(e, EDGE_MARK);
    if verts.len() != edges.len()
        || verts.iter().any(|&v| bm.edges_of_vert(v).filter(|&e| is_marked(bm, e)).count() != 2)
    {
        return;
    }
    while let Some(&v_first) = verts.iter().find(|&&v| bm.oflag_test(v, VERT_USED)) {
        // Round one loop.
        let mut f_verts = Vec::new();
        let (mut v, mut e_prev) = (v_first, None);
        loop {
            let e_next = bm.edges_of_vert(v).find(|&e| is_marked(bm, e) && Some(e) != e_prev);
            f_verts.push(v);
            bm.oflag_disable(v, VERT_USED);
            let Some(e) = e_next else { return };
            v = bm.edges[e].other_vert(v);
            e_prev = Some(e);
            if v == v_first {
                break;
            }
        }
        if bm.face_exists(&f_verts).is_none()
            && let Some(f) = bm.face_create_ngon_verts(&f_verts, None, NOP, true, false)
        {
            bm.oflag_enable(f, ELE_OUT);
            bm.faces[f].mat_nr = mat_nr;
            if use_smooth {
                bm.faces[f].enable(BM_ELEM_SMOOTH);
            }
        }
    }
    op.slots_out.set_elems("faces.out", bm.elems_with_oflag(BM_FACE, ELE_OUT));
}
