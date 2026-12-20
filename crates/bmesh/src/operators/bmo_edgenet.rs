// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_edgenet.cc (v5.3.1).

//! Filling a net of edges, and closing open chains first.

use crate::bmesh_class::{BM_EDGE, BM_ELEM_SMOOTH, BM_ELEM_TAG, BM_FACE, BMesh, EdgeId, VertId};
use crate::bmesh_core::NO_DOUBLE;
use crate::bmesh_operators::BMOperator;
use blenlib::math_geom::normal_tri_v3;
use blenlib::math_vector::dot_v3;

const EDGE_MARK: i16 = 1;
const EDGE_VIS: i16 = 2;
const ELE_NEW: i16 = 1;

pub(crate) fn bmo_edgenet_fill_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let mat_nr = op.slots_in.int("mat_nr") as i16;
    let use_smooth = op.slots_in.bool("use_smooth");
    if bm.totvert() == 0 || bm.totedge() == 0 {
        return;
    }
    bm.elem_hflag_disable_all(BM_EDGE, BM_ELEM_TAG, false);
    bm.elems_hflag_enable(op.slots_in.elems("edges"), BM_EDGE, BM_ELEM_TAG, false);
    bm.elem_hflag_disable_all(BM_FACE, BM_ELEM_TAG, false);
    bm.edgenet(true, true);
    op.slots_out.set_elems("faces.out", bm.elems_with_hflag(BM_FACE, BM_ELEM_TAG, true));
    for f in op.slots_out.faces("faces.out") {
        bm.faces[f].mat_nr = mat_nr;
        if use_smooth {
            bm.faces[f].enable(BM_ELEM_SMOOTH);
        }
        bm.face_normal_update(f);
    }
    let op_attr = bm.op_call("face_attribute_fill", |s| {
        s.copy_from("faces", &op.slots_out, "faces.out");
        s.set_bool("use_normals", true);
        s.set_bool("use_data", true);
    });
    if let Some(op_attr) = op_attr.filter(|o| !o.slots_out.elems("faces_fail.out").is_empty()) {
        bm.op_call("recalc_face_normals", |s| s.copy_from("faces", &op_attr.slots_out, "faces_fail.out"));
    }
}

fn marked_count(bm: &BMesh, v: VertId) -> usize {
    bm.edges_of_vert(v).filter(|&e| bm.oflag_test(e, EDGE_MARK)).count()
}

/// `edge_next`: a marked edge beside this one that wasn't visited.
fn edge_next(bm: &BMesh, e: EdgeId) -> Option<EdgeId> {
    bm.verts_of_edge(e).into_iter().find_map(|v| {
        bm.edges_of_vert(v).find(|&e2| bm.oflag_test(e2, EDGE_MARK) && !bm.oflag_test(e2, EDGE_VIS) && e2 != e)
    })
}

/// The two ends of a chain of edges.
fn chain_ends(bm: &BMesh, edges: &[EdgeId]) -> Option<(VertId, VertId)> {
    let end = |e: EdgeId, beside: EdgeId| {
        let [v1, v2] = bm.verts_of_edge(e);
        if bm.verts_of_edge(beside).contains(&v1) { v2 } else { v1 }
    };
    match edges {
        [] => None,
        &[e] => Some(bm.verts_of_edge(e).into()),
        &[first, second, ..] => {
            let mut back = edges.iter().rev();
            let (last, before) = (*back.next()?, *back.next()?);
            Some((end(first, second), end(last, before)))
        }
    }
}

pub(crate) fn bmo_edgenet_prepare_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let input = op.slots_in.edges("edges");
    bm.oflag_enable_all(op.slots_in.elems("edges"), BM_EDGE, EDGE_MARK);
    // No forks.
    if input.iter().any(|&e| bm.verts_of_edge(e).iter().any(|&v| marked_count(bm, v) > 2)) {
        return;
    }
    // At most two open chains.
    let mut chains = [Vec::new(), Vec::new()];
    for chain in &mut chains {
        let is_end = |e: EdgeId| bm.verts_of_edge(e).iter().any(|&v| marked_count(bm, v) == 1);
        let mut at = input.iter().copied().find(|&e| !bm.oflag_test(e, EDGE_VIS) && is_end(e));
        while let Some(e) = at {
            bm.oflag_enable(e, EDGE_VIS);
            chain.push(e);
            at = edge_next(bm, e);
        }
        if chain.is_empty() {
            break;
        }
    }
    let is_closed = |edges: &[EdgeId]| match edges {
        [first, _, .., last] => bm.edge_share_vert(*first, *last).is_some(),
        _ => false,
    };
    let [mut edges1, mut edges2] = chains;
    if is_closed(&edges1) {
        if is_closed(&edges2) {
            return;
        }
        edges1 = std::mem::take(&mut edges2);
    }
    if is_closed(&edges2) {
        edges2.clear();
    }
    let add = |bm: &mut BMesh, v1: VertId, v2: VertId| {
        let e = bm.edge_create(v1, v2, None, NO_DOUBLE);
        bm.oflag_enable(e, ELE_NEW);
    };
    match (chain_ends(bm, &edges1), chain_ends(bm, &edges2)) {
        (Some((v1, v2)), Some((mut v3, mut v4))) => {
            // Connects the ends so that the sides don't cross.
            let co = |v: VertId| bm.verts[v].co;
            let no = |a: VertId, b: VertId, c: VertId| normal_tri_v3(co(a), co(b), co(c));
            let dot_24 = dot_v3(no(v1, v2, v4), no(v1, v4, v3));
            let dot_13 = dot_v3(no(v1, v2, v3), no(v1, v3, v4));
            if dot_24 < dot_13 {
                std::mem::swap(&mut v3, &mut v4);
            }
            add(bm, v1, v3);
            add(bm, v2, v4);
        }
        (Some((v1, v2)), None) if edges1.len() > 1 => add(bm, v1, v2),
        _ => {}
    }
    op.slots_out.set_elems("edges.out", bm.elems_with_oflag(BM_EDGE, ELE_NEW));
}
