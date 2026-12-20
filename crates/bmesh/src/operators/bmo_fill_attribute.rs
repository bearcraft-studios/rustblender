// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_fill_attribute.cc (v5.3.1).

//! Gives new faces the direction, the settings and the corner data of those beside them.

use crate::bmesh_class::{BM_ELEM_TAG, BM_FACE, BMesh, FaceId, LoopId};
use crate::bmesh_operators::BMOperator;

fn is_face_tagged(bm: &BMesh, l: LoopId) -> bool {
    bm.faces[bm.loops[l].f].test(BM_ELEM_TAG)
}

/// `bm_loop_is_all_radial_tag`: all other faces at an edge are tagged.
fn loop_is_all_radial_tag(bm: &BMesh, l: LoopId) -> bool {
    let mut l_iter = bm.loops[l].radial_next;
    // As the original, which looks at the edge's own face if there is no other.
    loop {
        if !is_face_tagged(bm, l_iter) {
            return false;
        }
        l_iter = bm.loops[l_iter].radial_next;
        if l_iter == l {
            return true;
        }
    }
}

/// `bm_face_copy_shared_all`.
fn face_copy_shared_all(bm: &mut BMesh, l: LoopId, use_normals: bool, use_data: bool) {
    let f = bm.loops[l].f;
    let mut l_other = bm.loops[l].radial_next;
    while is_face_tagged(bm, l_other) {
        l_other = bm.loops[l_other].radial_next;
    }
    if use_data {
        bm.face_attrs_copy(bm.loops[l_other].f, f);
        bm.face_copy_shared(f, |bm, l| !is_face_tagged(bm, l));
    }
    // Copying the corners doesn't depend on the direction, so it is turned last.
    if use_normals && bm.loops[l].v == bm.loops[l_other].v {
        bm.face_normal_flip(f);
    }
}

/// `bmesh_face_attribute_fill`: works from the edges of the tagged faces inwards. How many were reached.
fn face_attribute_fill(bm: &mut BMesh, use_normals: bool, use_data: bool) -> usize {
    let mut face_tot = 0;
    let tagged: Vec<FaceId> = bm.faces.ids().filter(|&f| bm.faces[f].test(BM_ELEM_TAG)).collect();
    let mut queue: Vec<LoopId> =
        tagged.iter().flat_map(|&f| bm.loops_of_face(f)).filter(|&l| !loop_is_all_radial_tag(bm, l)).collect();
    while !queue.is_empty() {
        let mut next = Vec::new();
        while let Some(l) = queue.pop() {
            let f = bm.loops[l].f;
            if !bm.faces[f].test(BM_ELEM_TAG) {
                continue;
            }
            bm.faces[f].disable(BM_ELEM_TAG);
            for l_iter in bm.loops_from(l).skip(1) {
                next.extend(bm.radial(l_iter).skip(1).filter(|&l| is_face_tagged(bm, l)));
            }
            face_copy_shared_all(bm, l, use_normals, use_data);
            face_tot += 1;
        }
        queue = next;
    }
    face_tot
}

pub(crate) fn bmo_face_attribute_fill_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let use_normals = op.slots_in.bool("use_normals");
    let use_data = op.slots_in.bool("use_data");
    bm.elem_hflag_disable_all(BM_FACE, BM_ELEM_TAG, false);
    bm.elems_hflag_enable(op.slots_in.elems("faces"), BM_FACE, BM_ELEM_TAG, false);
    let face_tot = face_attribute_fill(bm, use_normals, use_data);
    if face_tot != op.slots_in.elems("faces").len() {
        // Faces that have no other beside them.
        op.slots_out.set_elems("faces_fail.out", bm.elems_with_hflag(BM_FACE, BM_ELEM_TAG, true));
    }
}
