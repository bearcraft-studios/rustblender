// SPDX-FileCopyrightText: 2012 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_connect_concave.cc (v5.3.1).

//! Splitting faces that bend inwards into convex ones.

use crate::bmesh_class::{BM_EDGE, BM_ELEM_TAG, BM_FACE, BMesh, FaceId};
use crate::bmesh_operators::BMOperator;
use crate::bmesh_polygon::{NgonMethod, QuadMethod};
use crate::sort::std_sort;
use blenlib::math_geom::cross_tri_v3;
use blenlib::math_vector::dot_v3;

const EDGE_OUT: i16 = 1 << 0;
const FACE_OUT: i16 = 1 << 1;

/// `bm_face_split_by_concave`: splits into triangles, then joins them again where the result is convex.
fn face_split_by_concave(bm: &mut BMesh, f_base: FaceId, eps: f32) {
    let normal = bm.faces[f_base].no;
    let mut faces_double = Vec::new();
    let mut new = bm.face_triangulate(f_base, QuadMethod::Beauty, NgonMethod::Beauty, false, &mut faces_double);
    for &f in new.faces_new.iter().chain([&f_base]) {
        bm.oflag_enable(f, FACE_OUT);
    }
    // Edges between two inward corners last, then the longest first.
    let is_concave = |e| bm.verts_of_edge(e).iter().all(|&v| bm.verts[v].test(BM_ELEM_TAG));
    std_sort(&mut new.edges_new, |&a, &b| {
        let (a_concave, b_concave) = (is_concave(a), is_concave(b));
        if a_concave != b_concave {
            return !a_concave & b_concave;
        }
        bm.edge_calc_length_squared(a) > bm.edge_calc_length_squared(b)
    });
    for e in new.edges_new {
        bm.oflag_enable(e, EDGE_OUT);
        if !bm.edge_is_contiguous(e) {
            continue;
        }
        let Some((l_a, l_b)) = bm.edge_loop_pair(e) else { continue };
        let stays_convex = [l_a, l_b].into_iter().all(|l| {
            let this = bm.loops[l];
            let l_across = bm.loops[bm.loops[this.radial_next].next].next;
            let [a, b, c] = [l, l_across, this.prev].map(|l| bm.verts[bm.loops[l].v].co);
            dot_v3(cross_tri_v3(a, b, c), normal) > eps
        });
        if !stays_convex {
            continue;
        }
        let mut f_double = None;
        match bm.faces_join(&[bm.loops[l_a].f, bm.loops[l_b].f], true, Some(&mut f_double)) {
            Some(f) if f_double.is_some() => faces_double.push(f),
            Some(f) => bm.oflag_enable(f, FACE_OUT),
            None => {}
        }
    }
    while let Some(f) = faces_double.pop() {
        bm.face_kill(f);
    }
}

/// `bm_face_convex_tag_verts`: tags the corners that bend inwards; whether there are any.
fn face_convex_tag_verts(bm: &mut BMesh, f: FaceId) -> bool {
    let corners: Vec<_> = bm.loops_of_face(f).map(|l| (bm.loops[l].v, bm.loop_is_convex(l))).collect();
    for &(v, is_convex) in &corners {
        bm.verts[v].set(BM_ELEM_TAG, !is_convex);
    }
    corners.iter().any(|c| !c.1)
}

pub(crate) fn bmo_connect_verts_concave_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let mut changed = false;
    for f in op.slots_in.faces("faces") {
        if bm.faces[f].len > 3 && face_convex_tag_verts(bm, f) {
            face_split_by_concave(bm, f, f32::EPSILON);
            changed = true;
        }
    }
    if changed {
        op.slots_out.set_elems("edges.out", bm.elems_with_oflag(BM_EDGE, EDGE_OUT));
        op.slots_out.set_elems("faces.out", bm.elems_with_oflag(BM_FACE, FACE_OUT));
    }
}
