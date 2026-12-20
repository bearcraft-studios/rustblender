// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_split_edges.cc (v5.3.1).

//! Splitting a mesh along edges.

use crate::bmesh_class::{BM_EDGE, BM_ELEM_TAG, BM_VERT, BMesh};
use crate::bmesh_operators::BMOperator;

pub(crate) fn bmo_split_edges_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let use_verts = op.slots_in.bool("use_verts");
    bm.elem_hflag_disable_all(BM_EDGE, BM_ELEM_TAG, false);
    bm.elems_hflag_enable(op.slots_in.elems("edges"), BM_EDGE, BM_ELEM_TAG, false);
    if use_verts {
        // As in the original, vertices tagged before stay so.
        bm.elems_hflag_enable(op.slots_in.elems("verts"), BM_VERT, BM_ELEM_TAG, false);
    }
    bm.edgesplit(use_verts, true, false);
    op.slots_out.set_elems("edges.out", bm.elems_with_hflag(BM_EDGE, BM_ELEM_TAG, true));
}
