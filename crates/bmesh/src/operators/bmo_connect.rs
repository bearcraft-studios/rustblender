// SPDX-FileCopyrightText: 2012 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_connect.cc (v5.3.1).

//! Connecting vertices with edges across the faces they share.

use crate::bmesh_class::{BM_EDGE, BM_FACE, BMesh, FaceId, LoopId, VertId};
use crate::bmesh_error::ErrorLevel;
use crate::bmesh_iterators::{Cursor, LoopsOfVert};
use crate::bmesh_operators::BMOperator;

const VERT_INPUT: i16 = 1;
const EDGE_OUT: i16 = 1;
/// Edges that were there between two vertices of the input.
const EDGE_OUT_ADJ: i16 = 2;
const FACE_TAG: i16 = 2;
const FACE_EXCLUDE: i16 = 4;

/// `bm_face_connect_verts`: cuts a face between the input's vertices; `false` if it can't.
fn face_connect_verts(bm: &mut BMesh, mut f: FaceId, check_degenerate: bool) -> bool {
    let is_input = |bm: &BMesh, l: LoopId| bm.oflag_test(bm.loops[l].v, VERT_INPUT);
    let mut splits: Vec<(LoopId, LoopId)> = Vec::new();
    let (mut l_tag_first, mut l_tag_prev) = (None, LoopId::NONE);
    for l in bm.loops_of_face(f) {
        // Not between two others of the input.
        if !is_input(bm, l) || (is_input(bm, bm.loops[l].prev) && is_input(bm, bm.loops[l].next)) {
            continue;
        }
        if l_tag_first.is_none() {
            l_tag_first = Some(l);
        } else if !bm.loop_is_adjacent(l_tag_prev, l) {
            let e = bm.edge_exists(bm.loops[l_tag_prev].v, bm.loops[l].v);
            if !e.is_some_and(|e| bm.oflag_test(e, EDGE_OUT)) {
                splits.push((l_tag_prev, l));
            }
        }
        l_tag_prev = l;
    }
    let (Some(l_tag_first), Some(&first)) = (l_tag_first, splits.first()) else { return true };
    if !bm.loop_is_adjacent(l_tag_first, l_tag_prev) && first != (l_tag_first, l_tag_prev) {
        splits.push((l_tag_first, l_tag_prev));
    }
    let good = if check_degenerate {
        bm.face_splits_check_legal(f, &splits)
    } else {
        bm.face_splits_check_optimal(f, &splits)
    };
    let pairs: Vec<(VertId, VertId)> =
        splits.iter().zip(good).filter(|s| s.1).map(|(&(l_a, l_b), _)| (bm.loops[l_a].v, bm.loops[l_b].v)).collect();
    let mut result = true;
    let mut doubles: Vec<LoopId> = Vec::new();
    for (v_a, v_b) in pairs {
        let edge_exists = bm.edge_exists(v_a, v_b).is_some();
        let pair = bm.face_vert_share_loop(f, v_a).zip(bm.face_vert_share_loop(f, v_b));
        let split = pair.and_then(|(l_a, l_b)| bm.face_split(f, l_a, l_b, None, edge_exists));
        // Along an edge that was there the new faces may be there too; they are removed at the end.
        if let Some((l_a, l_b)) = pair.filter(|_| edge_exists) {
            doubles.extend([l_a, l_b].into_iter().filter(|&l| bm.face_find_double(bm.loops[l].f).is_some()));
        }
        let Some((f_new, l_new)) = split else {
            result = false;
            break;
        };
        f = f_new;
        bm.oflag_enable(bm.loops[l_new].e, EDGE_OUT);
    }
    for l in doubles {
        bm.face_kill(bm.loops[l].f);
    }
    result
}

pub(crate) fn bmo_connect_verts_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let check_degenerate = op.slots_in.bool("check_degenerate");
    let mut faces: Vec<FaceId> = Vec::new();
    bm.oflag_enable_all(op.slots_in.elems("faces_exclude"), BM_FACE, FACE_EXCLUDE);
    for v in op.slots_in.verts("verts") {
        bm.oflag_enable(v, VERT_INPUT);
        let mut loops = LoopsOfVert::new(bm, v);
        while let Some(l) = loops.step(bm) {
            let this = bm.loops[l];
            let f = this.f;
            if !bm.oflag_test(f, FACE_EXCLUDE) && !bm.oflag_test(f, FACE_TAG) {
                bm.oflag_enable(f, FACE_TAG);
                if bm.faces[f].len > 3 {
                    faces.push(f);
                }
            }
            let prev = bm.loops[this.prev];
            if bm.oflag_test(prev.v, VERT_INPUT) {
                bm.oflag_enable(prev.e, EDGE_OUT_ADJ);
            }
            if bm.oflag_test(bm.loops[this.next].v, VERT_INPUT) {
                bm.oflag_enable(this.e, EDGE_OUT_ADJ);
            }
        }
    }
    while let Some(f) = faces.pop() {
        if !face_connect_verts(bm, f, check_degenerate) {
            bm.error_raise(op, ErrorLevel::Fatal, "Could not connect vertices");
        }
    }
    op.slots_out.set_elems("edges.out", bm.elems_with_oflag(BM_EDGE, EDGE_OUT | EDGE_OUT_ADJ));
}
