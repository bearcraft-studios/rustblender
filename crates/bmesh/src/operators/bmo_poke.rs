// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_poke.cc (v5.3.1). Waiting for multires displacements
// (`BM_face_interp_multires_ex`).

//! Splitting faces into a fan of triangles round a new vertex.

use crate::bmesh_class::{BM_FACE, BM_VERT, BMesh};
use crate::bmesh_core::NOP;
use crate::bmesh_iterators::{Cursor, LoopsOfFace};
use crate::bmesh_operators::BMOperator;
use blenlib::math_vector::{len_v3v3, madd_v3_fl};

const ELE_NEW: i16 = 1;

pub(crate) fn bmo_poke_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let offset = op.slots_in.float("offset");
    let use_relative_offset = op.slots_in.bool("use_relative_offset");
    let center_mode = op.slots_in.int("center_mode");
    for f in op.slots_in.faces("faces") {
        // `BMOP_POKE_MEDIAN_WEIGHTED`, `BMOP_POKE_MEDIAN`, `BMOP_POKE_BOUNDS`.
        let f_center = match center_mode {
            0 => bm.face_calc_center_median_weighted(f),
            1 => bm.face_calc_center_median(f),
            2 => bm.face_calc_center_bounds(f),
            _ => return,
        };
        let v_center = bm.vert_create(f_center, None, NOP);
        bm.oflag_enable(v_center, ELE_NEW);
        let mut offset_fac = if use_relative_offset { 0.0 } else { 1.0 };
        // Only the first triangle's corner is worked out; the others get the same.
        let mut l_center_example = None;
        let mut loops = LoopsOfFace::new(bm, f);
        while let Some(l) = loops.step(bm) {
            let this = bm.loops[l];
            let f_new = bm.face_create_quad_tri(&[this.v, bm.loops[this.next].v, v_center], Some(f), NOP);
            let l_new = bm.faces[f_new].l_first;
            let l_center = bm.loops[l_new].prev;
            match l_center_example {
                None => {
                    bm.loop_interp_from_face(l_center, f, true, false);
                    l_center_example = Some(l_center);
                }
                Some(example) => bm.loop_attrs_copy(example, l_center),
            }
            bm.loop_attrs_copy(l, l_new);
            bm.loop_attrs_copy(this.next, bm.loops[l_new].next);
            bm.oflag_enable(f_new, ELE_NEW);
            if use_relative_offset {
                offset_fac += len_v3v3(f_center, bm.verts[this.v].co);
            }
        }
        if use_relative_offset {
            offset_fac /= bm.faces[f].len as f32;
        }
        let no = bm.faces[f].no;
        bm.verts[v_center].no = no;
        bm.verts[v_center].co = madd_v3_fl(bm.verts[v_center].co, no, offset * offset_fac);
        bm.face_kill(f);
    }
    op.slots_out.set_elems("verts.out", bm.elems_with_oflag(BM_VERT, ELE_NEW));
    op.slots_out.set_elems("faces.out", bm.elems_with_oflag(BM_FACE, ELE_NEW));
}
