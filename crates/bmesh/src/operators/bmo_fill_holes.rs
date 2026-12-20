// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_fill_holes.cc (v5.3.1).

//! Filling holes with faces.

use crate::bmesh_class::{BM_EDGE, BM_ELEM_TAG, BM_FACE, BMesh};
use crate::bmesh_operators::BMOperator;

pub(crate) fn bmo_holes_fill_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let sides = usize::try_from(op.slots_in.int("sides")).unwrap_or(usize::MAX);
    bm.elem_hflag_disable_all(BM_EDGE | BM_FACE, BM_ELEM_TAG, false);
    bm.elems_hflag_enable(op.slots_in.elems("edges"), BM_EDGE, BM_ELEM_TAG, false);
    bm.edgenet(true, true);
    if sides != 0 {
        for f in bm.elems_with_hflag(BM_FACE, BM_ELEM_TAG, true).into_iter().filter_map(|f| f.face()) {
            if bm.faces[f].len > sides {
                bm.face_kill(f);
            }
        }
    }
    op.slots_out.set_elems("faces.out", bm.elems_with_hflag(BM_FACE, BM_ELEM_TAG, true));
    let op_attr = bm.op_call("face_attribute_fill", |s| {
        s.copy_from("faces", &op.slots_out, "faces.out");
        s.set_bool("use_normals", true);
        s.set_bool("use_data", true);
    });
    // Faces away from any other: their direction is a guess.
    let Some(op_attr) = op_attr.filter(|o| !o.slots_out.elems("faces_fail.out").is_empty()) else { return };
    for f in op_attr.slots_out.faces("faces_fail.out") {
        bm.face_normal_update(f);
    }
    bm.op_call("recalc_face_normals", |s| s.copy_from("faces", &op_attr.slots_out, "faces_fail.out"));
}
