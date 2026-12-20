// SPDX-FileCopyrightText: 2012 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_symmetrize.cc (v5.3.1).

//! Replacing one half of a mesh with the mirror image of the other.

use crate::bmesh_class::{BM_ALL_NOLOOP, BMesh, Elem};
use crate::bmesh_operators::{BMOperator, SlotMap};

const ELE_OUT: i16 = 1;

pub(crate) fn bmo_symmetrize_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let dist = op.slots_in.float("dist");
    let use_shapekey = op.slots_in.bool("use_shapekey");
    // -X, -Y, -Z, X, Y, Z.
    let direction = op.slots_in.int("direction");
    let (mut plane_no, mut scale) = ([0.0; 3], [1.0; 3]);
    for (i, (no, scale)) in plane_no.iter_mut().zip(&mut scale).enumerate() {
        if i as i32 == direction % 3 {
            *no = if direction > 2 { -1.0 } else { 1.0 };
            *scale = -1.0;
        }
    }
    // Cuts off the half that goes.
    let bisect = bm.op_call("bisect_plane", |s| {
        s.copy_from("geom", &op.slots_in, "input");
        s.set_vec("plane_no", plane_no);
        s.set_float("dist", dist);
        s.set_bool("clear_outer", true);
        s.set_bool("use_snap_center", true);
    });
    let Some(bisect) = bisect else { return };
    let dupe = bm.op_call("duplicate", |s| s.copy_from("geom", &bisect.slots_out, "geom.out"));
    let Some(dupe) = dupe else { return };
    bm.oflag_enable_all(bisect.slots_out.elems("geom.out"), BM_ALL_NOLOOP, ELE_OUT);
    bm.oflag_enable_all(dupe.slots_out.elems("geom.out"), BM_ALL_NOLOOP, ELE_OUT);
    bm.op_call("scale", |s| {
        s.copy_from("verts", &dupe.slots_out, "geom.out");
        s.set_vec("vec", scale);
        s.set_bool("use_shapekey", use_shapekey);
    });
    bm.op_call("reverse_faces", |s| s.copy_from("faces", &dupe.slots_out, "geom.out"));
    // The vertices of the cut join their copies.
    let mut targetmap = SlotMap::default();
    let copies = dupe.slots_out.map("vert_map.out");
    for &v in bisect.slots_out.elems("geom_cut.out") {
        if let (Elem::Vert(_), Some(v_dupe)) = (v, copies.elem(v)) {
            targetmap.insert_elem(v_dupe, v);
        }
    }
    bm.op_call("weld_verts", |s| s.set_map("targetmap", targetmap));
    op.slots_out.set_elems("geom.out", bm.elems_with_oflag(BM_ALL_NOLOOP, ELE_OUT));
}
