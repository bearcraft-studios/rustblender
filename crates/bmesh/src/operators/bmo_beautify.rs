// SPDX-FileCopyrightText: 2012 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_beautify.cc (v5.3.1).

//! Making triangles more even by turning edges.

use crate::bmesh_class::{BM_EDGE, BM_ELEM_TAG, BM_FACE, BMesh, EdgeId};
use crate::bmesh_operators::BMOperator;
use crate::bmesh_polygon::BeautyFlag;

const ELE_NEW: i16 = 1;
const FACE_MARK: i16 = 2;

pub(crate) fn bmo_beautify_fill_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let flag = BeautyFlag { restrict_tag: op.slots_in.bool("use_restrict_tag"), restrict_degenerate: true };
    let method = op.slots_in.int("method");
    for f in op.slots_in.faces("faces") {
        if bm.faces[f].len == 3 {
            bm.oflag_enable(f, FACE_MARK);
        }
    }
    bm.elem_hflag_disable_all(BM_EDGE, BM_ELEM_TAG, false);
    let edges: Vec<EdgeId> = op
        .slots_in
        .edges("edges")
        .into_iter()
        .filter(|&e| bm.edge_rotate_check(e) && bm.faces_of_edge(e).all(|f| bm.oflag_test(f, FACE_MARK)))
        .collect();
    bm.beautify_fill(edges, flag, method, ELE_NEW, FACE_MARK | ELE_NEW);
    op.slots_out.set_elems("geom.out", bm.elems_with_oflag(BM_EDGE | BM_FACE, ELE_NEW));
}
