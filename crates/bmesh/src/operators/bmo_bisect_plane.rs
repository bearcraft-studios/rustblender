// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_bisect_plane.cc (v5.3.1).

//! Cutting along a plane and removing a side.

use crate::bmesh_class::{BM_ALL_NOLOOP, BM_EDGE, BM_ELEM_TAG, BM_VERT, BMesh, VertId};
use crate::bmesh_error::ErrorLevel;
use crate::bmesh_operators::BMOperator;
use blenlib::math_geom::{plane_from_point_normal_v3, plane_point_side_v3};
use blenlib::math_vector::is_zero;

const ELE_NEW: i16 = 1;
const ELE_CUT: i16 = 2;
const ELE_INPUT: i16 = 4;

pub(crate) fn bmo_bisect_plane_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let s = &op.slots_in;
    let dist = s.float("dist");
    let (clear_outer, clear_inner) = (s.bool("clear_outer"), s.bool("clear_inner"));
    let plane_no = s.vec("plane_no");
    if is_zero(plane_no) {
        bm.error_raise(op, ErrorLevel::Cancel, "Zero normal given");
        return;
    }
    let plane = plane_from_point_normal_v3(s.vec("plane_co"), plane_no);
    let geom = s.elems("geom");
    bm.elem_hflag_disable_all(BM_ALL_NOLOOP, BM_ELEM_TAG, false);
    bm.elems_hflag_enable(geom, BM_ALL_NOLOOP, BM_ELEM_TAG, false);
    bm.oflag_enable_all(geom, BM_ALL_NOLOOP, ELE_INPUT);
    bm.bisect_plane(plane, s.bool("use_snap_center"), true, ELE_CUT, ELE_NEW, dist);
    if clear_outer || clear_inner {
        let [x, y, z, w] = plane;
        let (outer, inner) = ([x, y, z, w - dist], [x, y, z, w + dist]);
        let mut verts: Vec<VertId> = s.verts("geom");
        verts.retain(|&v| {
            let co = bm.verts[v].co;
            (clear_outer && plane_point_side_v3(outer, co) > 0.0)
                || (clear_inner && plane_point_side_v3(inner, co) < 0.0)
        });
        while let Some(v) = verts.pop() {
            bm.vert_kill(v);
        }
    }
    op.slots_out.set_elems("geom.out", bm.elems_with_oflag(BM_ALL_NOLOOP, ELE_NEW | ELE_INPUT));
    op.slots_out.set_elems("geom_cut.out", bm.elems_with_oflag(BM_VERT | BM_EDGE, ELE_CUT));
}
