// SPDX-FileCopyrightText: 2016 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_rotate_edges.cc (v5.3.1).

//! Turning edges inside the two faces beside them.

use crate::bmesh_class::{BM_EDGE, BMesh, EdgeId};
use crate::bmesh_mods::EdgeRotateCheck;
use crate::bmesh_operators::BMOperator;
use blenlib::heap::Heap;

const EDGE_OUT: i16 = 1;
const FACE_MARK: i16 = 1;

/// `bm_rotate_edges_simple`: no two edges share a face, so the order doesn't matter.
fn rotate_edges_simple(bm: &mut BMesh, edges: &[EdgeId], check: EdgeRotateCheck, use_ccw: bool) {
    for &e in edges {
        if bm.edge_rotate_check(e)
            && let Some(e_rotate) = bm.edge_rotate(e, use_ccw, check)
        {
            bm.oflag_enable(e_rotate, EDGE_OUT);
        }
    }
}

/// The other edges of the faces beside an edge, face by face.
fn edges_around(bm: &BMesh, e: EdgeId) -> Vec<Vec<EdgeId>> {
    bm.loops_of_edge(e).map(|l| bm.loops_from(l).skip(1).map(|l| bm.loops[l].e).collect()).collect()
}

/// `bm_edge_rotate_is_boundary`: at most one of the faces beside an edge has others to turn.
fn rotate_is_boundary(bm: &BMesh, e: EdgeId) -> bool {
    edges_around(bm, e).iter().filter(|edges| edges.iter().any(|&e| bm.edges[e].index() != -1)).count() <= 1
}

/// `bm_rotate_edges_shared`: the longest edges first, from the outside of the region inwards.
fn rotate_edges_shared(bm: &mut BMesh, edges: &[EdgeId], check: EdgeRotateCheck, use_ccw: bool) {
    let mut heap: Heap<EdgeId> = Heap::new();
    let mut done = vec![false; edges.len()];
    let all: Vec<EdgeId> = bm.edges.ids().collect();
    for e in all {
        bm.edges[e].head.index = -1;
    }
    bm.elem_index_dirty |= BM_EDGE;
    for (i, &e) in edges.iter().enumerate() {
        if bm.edge_is_manifold(e) {
            bm.edges[e].set_index(i);
        } else {
            bm.edges[e].head.index = -1;
        }
    }
    let mut rotated = 0;
    let mut only_boundary = true;
    while rotated != edges.len() {
        for (i, &e) in edges.iter().enumerate() {
            if done.get(i) == Some(&true) || bm.edges[e].index() == -1 || !bm.edge_rotate_check(e) {
                continue;
            }
            let cost = -bm.edge_calc_length_squared(e);
            if !only_boundary {
                heap.insert_or_update(i as u32, cost, e);
            } else if rotate_is_boundary(bm, e) {
                // Shortest first at the border.
                heap.insert_or_update(i as u32, if cost == 0.0 { f32::MAX } else { -1.0 / cost }, e);
            }
        }
        let rotated_before = rotated;
        while let Some(e_best) = heap.pop_min() {
            if !bm.edge_rotate_check(e_best) {
                continue;
            }
            let i_best = bm.edges[e_best].uindex();
            let Some(e_rotate) = bm.edge_rotate(e_best, use_ccw, check) else { continue };
            bm.oflag_enable(e_rotate, EDGE_OUT);
            bm.edges[e_rotate].head.index = -1;
            if let Some(d) = done.get_mut(i_best) {
                *d = true;
            }
            rotated += 1;
            for e_iter in edges_around(bm, e_rotate).concat() {
                let Ok(i) = u32::try_from(bm.edges[e_iter].index()) else { continue };
                if heap.value_of(i).is_none() && done.get(i as usize) != Some(&true) && bm.edge_rotate_check(e_iter) {
                    heap.insert_or_update(i, -bm.edge_calc_length_squared(e_iter), e_iter);
                }
            }
        }
        if rotated == rotated_before {
            if !only_boundary {
                break;
            }
            only_boundary = false;
        }
    }
}

pub(crate) fn bmo_rotate_edges_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let edges = op.slots_in.edges("edges");
    let use_ccw = op.slots_in.bool("use_ccw");
    let is_single = edges.len() == 1;
    let check = EdgeRotateCheck { exists: true, degenerate: !is_single, ..EdgeRotateCheck::default() };
    let mut is_simple = true;
    if !is_single {
        'edges: for &e in &edges {
            let Some((f_a, f_b)) = bm.edge_face_pair(e) else { continue };
            for f in [f_a, f_b] {
                if bm.oflag_test(f, FACE_MARK) {
                    is_simple = false;
                    break 'edges;
                }
                bm.oflag_enable(f, FACE_MARK);
            }
        }
    }
    if is_simple {
        rotate_edges_simple(bm, &edges, check, use_ccw);
    } else {
        rotate_edges_shared(bm, &edges, check, use_ccw);
    }
    op.slots_out.set_elems("edges.out", bm.elems_with_oflag(BM_EDGE, EDGE_OUT));
}
