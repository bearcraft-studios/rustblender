// SPDX-FileCopyrightText: 2016 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_offset_edgeloops.cc (v5.3.1).

//! Adding loops of edges on both sides of others, in the same place, to slide them away.

use crate::bmesh_class::{BM_EDGE, BM_ELEM_TAG, BM_FACE, BM_VERT, BMesh, EdgeId, LoopId, VertId};
use crate::bmesh_iterators::{Cursor, EdgesOfVert, LoopsOfVert};
use crate::bmesh_operators::BMOperator;
use crate::math_extra::Float3;

const ELE_NEW: i16 = 1 << 0;
const ELE_VERT_ENDPOINT: i16 = 1 << 1;

fn is_new_vert(bm: &BMesh, l: LoopId) -> bool {
    bm.verts[bm.loops[l].v].index() == -1
}

/// `bm_face_split_walk_back`: cuts a face from after a corner back to the next new vertex, along the old
/// ones.
fn face_split_walk_back(bm: &mut BMesh, l_src: LoopId) -> Option<LoopId> {
    let mut cos: Vec<Float3> = Vec::new();
    let mut l_dst = bm.loops[l_src].prev;
    while !is_new_vert(bm, bm.loops[l_dst].prev) {
        cos.push(bm.verts[bm.loops[l_dst].v].co);
        l_dst = bm.loops[l_dst].prev;
    }
    cos.reverse();
    let this = bm.loops[l_src];
    bm.face_split_n(this.f, bm.loops[l_dst].prev, this.next, &cos, None).map(|(_, l)| l)
}

/// Cuts the faces at a vertex between the new vertices beside it.
fn split_faces_at_vert(bm: &mut BMesh, v: VertId, use_cap_endpoint: bool) {
    let mut loops = LoopsOfVert::new(bm, v);
    while let Some(l) = loops.step(bm) {
        let this = bm.loops[l];
        let len = bm.faces[this.f].len;
        if !bm.faces[this.f].test(BM_ELEM_TAG) || len == 3 {
            continue;
        }
        let (l_prev, l_next) = (this.prev, this.next);
        if is_new_vert(bm, l_next) && is_new_vert(bm, l_prev) {
            if (use_cap_endpoint || !bm.oflag_test(v, ELE_VERT_ENDPOINT))
                && !bm.face_split_check_double_face(l_prev, l_next, 3)
                && let Some((_, l_new)) = bm.face_split(this.f, l_prev, l_next, None, true)
            {
                bm.oflag_enable(bm.loops[l_new].e, ELE_NEW);
            }
            continue;
        }
        let is_tagged = |e: EdgeId| bm.edges[e].test(BM_ELEM_TAG);
        if len <= 4 || is_tagged(this.e) == is_tagged(bm.loops[l_prev].e) || !is_new_vert(bm, l_next) {
            continue;
        }
        let l_prev_prev = bm.loops[l_prev].prev;
        if is_new_vert(bm, l_prev_prev) {
            if !bm.face_split_check_double_face(l_prev_prev, l_next, 4)
                && let Some((_, l_new)) = bm.face_split(this.f, l_prev_prev, l_next, None, true)
            {
                bm.oflag_enable(bm.loops[l_new].e, ELE_NEW);
                let f = bm.loops[l].f;
                bm.faces[f].disable(BM_ELEM_TAG);
            }
        } else if let Some(mut l_new) = face_split_walk_back(bm, l) {
            loop {
                bm.oflag_enable(bm.loops[l_new].e, ELE_NEW);
                l_new = bm.loops[l_new].next;
                if !bm.vert_is_edge_pair(bm.loops[l_new].v) {
                    break;
                }
            }
            let f = bm.loops[l].f;
            bm.faces[f].disable(BM_ELEM_TAG);
        }
    }
}

pub(crate) fn bmo_offset_edgeloops_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let use_cap_endpoint = op.slots_in.bool("use_cap_endpoint");
    bm.elem_index_ensure(BM_VERT);
    bm.elem_hflag_disable_all(BM_VERT | BM_EDGE | BM_FACE, BM_ELEM_TAG, false);
    let mut verts: Vec<VertId> = Vec::new();
    for e in op.slots_in.edges("edges") {
        bm.edges[e].enable(BM_ELEM_TAG);
        for v in bm.verts_of_edge(e) {
            if !bm.verts[v].test(BM_ELEM_TAG) {
                bm.verts[v].enable(BM_ELEM_TAG);
                verts.push(v);
            }
        }
    }
    // Vertices with other edges too. As in the original, the one that takes the place of a removed one
    // isn't looked at.
    let mut i = 0;
    while let Some(&v) = verts.get(i) {
        let (mut tagged, mut untagged) = (false, false);
        for e in bm.edges_of_vert(v) {
            if bm.edges[e].test(BM_ELEM_TAG) {
                tagged = true;
            } else {
                untagged = true;
            }
        }
        if !(tagged && untagged) {
            verts.swap_remove(i);
        }
        i += 1;
    }
    if verts.is_empty() {
        return;
    }
    // Splits their other edges right beside them.
    for &v in &verts {
        let mut tagged = 0;
        let mut edges = EdgesOfVert::new(bm, v);
        while let Some(e) = edges.step(bm) {
            if bm.edges[e].test(BM_ELEM_TAG) {
                tagged += 1;
                continue;
            }
            let faces: Vec<_> = bm.faces_of_edge(e).collect();
            for f in faces {
                bm.faces[f].enable(BM_ELEM_TAG);
            }
            let v_other = bm.edges[e].other_vert(v);
            bm.edge_split(e, v_other, 1.0);
        }
        if tagged == 1 {
            bm.oflag_enable(v, ELE_VERT_ENDPOINT);
        }
    }
    for &v in &verts {
        split_faces_at_vert(bm, v, use_cap_endpoint);
    }
    if !use_cap_endpoint {
        // New vertices that nothing was connected to go again.
        for &v in &verts {
            let mut around: Vec<(EdgeId, VertId)> =
                bm.edges_of_vert(v).map(|e| (e, bm.edges[e].other_vert(v))).collect();
            around.retain(|&(_, v_other)| bm.verts[v_other].index() == -1 && bm.vert_is_edge_pair(v_other));
            for &(e, v_other) in &around {
                bm.verts[v_other].e = e;
            }
            while let Some((e, v_other)) = around.pop() {
                bm.kernel_join_edge_kill_vert(e, v_other, true, false, false, true);
            }
        }
    }
    op.slots_out.set_elems("edges.out", bm.elems_with_oflag(BM_EDGE, ELE_NEW));
}
