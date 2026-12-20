// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_mirror.cc (v5.3.1).

//! Mirror: a mirrored copy, merged with the original where they meet.

use crate::bmesh_class::{BM_ALL_NOLOOP, BM_VERT, BMesh, ElemId, LoopId};
use crate::bmesh_operators::{BMOperator, SlotMap};
use crate::customdata::CdType;

const ELE_NEW: i16 = 1;

pub(crate) fn bmo_mirror_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let dist = op.slots_in.float("merge_dist");
    let axis = op.slots_in.int("axis");
    let mirror = [op.slots_in.bool("mirror_u"), op.slots_in.bool("mirror_v")];
    let mirror_udim = op.slots_in.bool("mirror_udim");

    let Some(dupeop) = bm.op_call("duplicate", |s| s.copy_from("geom", &op.slots_in, "geom")) else { return };
    bm.oflag_enable_all(dupeop.slots_out.elems("geom.out"), BM_ALL_NOLOOP, ELE_NEW);
    let on_axis = |co: [f32; 3]| match axis {
        0 => co[0],
        1 => co[1],
        _ => co[2],
    };
    let scale = [0, 1, 2].map(|i| if i == axis { -1.0 } else { 1.0 });
    let verts = bm.elems_with_oflag(BM_VERT, ELE_NEW);
    bm.op_call("scale", |s| {
        s.set_elems("verts", verts);
        s.set_vec("vec", scale);
        s.copy_from("space", &op.slots_in, "matrix");
        s.copy_from("use_shapekey", &op.slots_in, "use_shapekey");
    });

    let mut map = SlotMap::default();
    for v in op.slots_in.verts("geom") {
        if on_axis(bm.verts[v].co).abs() <= dist
            && let Some(v_new) = dupeop.slots_out.map("vert_map.out").elem(v)
        {
            map.insert_elem(v_new, v);
        }
    }

    if mirror != [false; 2] {
        let flip = |x: f32| if mirror_udim { x.ceil() - x % 1.0 } else { 1.0 - x };
        let layers: Vec<usize> = (0..).map_while(|n| bm.ldata.layer_index_n(CdType::Float2, n)).collect();
        for f in dupeop.slots_out.faces("geom.out") {
            let loops: Vec<LoopId> = bm.loops_of_face(f).collect();
            for l in loops {
                for &layer in &layers {
                    let [u, v] = bm.ldata.get_float2(layer, l.slot());
                    let uv = [if mirror[0] { flip(u) } else { u }, if mirror[1] { flip(v) } else { v }];
                    bm.ldata.set_float2(layer, l.slot(), uv);
                }
            }
        }
    }
    bm.op_call("weld_verts", |s| s.set_map("targetmap", map));
    op.slots_out.set_elems("geom.out", bm.elems_with_oflag(BM_ALL_NOLOOP, ELE_NEW));
}
