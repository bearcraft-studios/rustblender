// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_create.cc (v5.3.1).

//! Making an edge or faces from whatever is selected.

use crate::bmesh_class::{BM_EDGE, BM_ELEM_SMOOTH, BM_FACE, BMesh, Elem, VertId};
use crate::bmesh_core::NO_DOUBLE;
use crate::bmesh_operators::{BMOperator, Slots};

const ELE_NEW: i16 = 1;
const ELE_OUT: i16 = 2;

/// Runs an operator on the marked elements; whether its output has any.
fn try_op(
    bm: &mut BMesh,
    op: &mut BMOperator,
    name: &str,
    input: (&str, u8),
    output: &str,
    set: impl FnOnce(&mut Slots),
) -> bool {
    let elems = bm.elems_with_oflag(input.1, ELE_NEW);
    let sub = bm.op_call(name, |s| {
        s.set_elems(input.0, elems);
        set(s);
    });
    let Some(sub) = sub.filter(|s| !s.slots_out.elems(output).is_empty()) else { return false };
    op.slots_out.copy_from("faces.out", &sub.slots_out, output);
    true
}

pub(crate) fn bmo_contextual_create_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let mat_nr = op.slots_in.int("mat_nr");
    let use_smooth = op.slots_in.bool("use_smooth");
    let (mut totv, mut tote, mut totf) = (0, 0, 0);
    for &ele in op.slots_in.elems("geom") {
        bm.oflag_enable(ele, ELE_NEW);
        match ele {
            Elem::Vert(_) => totv += 1,
            Elem::Edge(_) => tote += 1,
            Elem::Face(_) => totf += 1,
            Elem::Loop(_) => {}
        }
    }
    let mut verts = op.slots_in.verts("geom");

    // Two vertices make an edge.
    if let (&[v1, v2], 0, 0) = (verts.as_slice(), tote, totf) {
        let e = bm.edge_create(v1, v2, None, NO_DOUBLE);
        bm.oflag_enable(e, ELE_OUT);
        op.slots_out.set_elems("edges.out", bm.elems_with_oflag(BM_EDGE, ELE_OUT));
        return;
    }

    // A chain of edges and one loose vertex: connects it to both ends.
    if totf == 0 && totv >= 4 && totv == tote + 2 {
        let count = |v: VertId| bm.edges_of_vert(v).filter(|&e| bm.oflag_test(e, ELE_NEW)).count();
        let counts: Vec<(VertId, usize)> = verts.iter().map(|&v| (v, count(v))).collect();
        let with = |n: usize| counts.iter().filter(move |c| c.1 == n).map(|c| c.0).collect::<Vec<_>>();
        if counts.iter().all(|c| c.1 <= 2)
            && let (&[v_free], &[v_a, v_b]) = (with(0).as_slice(), with(1).as_slice())
        {
            for v in [v_a, v_b] {
                let e = bm.edge_create(v_free, v, None, NO_DOUBLE);
                bm.oflag_enable(e, ELE_NEW);
            }
            tote += 2;
        }
    }

    // Edges: closes open chains, then fills the net.
    if tote != 0 {
        let edges = bm.elems_with_oflag(BM_EDGE, ELE_NEW);
        if let Some(sub) = bm.op_call("edgenet_prepare", |s| s.set_elems("edges", edges)) {
            bm.oflag_enable_all(sub.slots_out.elems("edges.out"), BM_EDGE, ELE_NEW);
        }
        let set = |s: &mut Slots| {
            s.set_int("mat_nr", mat_nr);
            s.set_bool("use_smooth", use_smooth);
            s.set_int("sides", 10000);
        };
        if try_op(bm, op, "edgenet_fill", ("edges", BM_EDGE), "faces.out", set) {
            return;
        }
    }
    // Faces become one.
    if totf != 0 && try_op(bm, op, "dissolve_faces", ("faces", BM_FACE), "region.out", |_| {}) {
        return;
    }
    // A loop of edges that all have faces.
    if tote > 2 && try_op(bm, op, "edgeloop_fill", ("edges", BM_EDGE), "faces.out", |_| {}) {
        return;
    }
    // Vertices alone: round their middle.
    if totv > 2 {
        bm.verts_sort_radial_plane(&mut verts);
        if let Some(f) = bm.face_create_ngon_verts(&verts, None, NO_DOUBLE, true, true) {
            bm.oflag_enable(f, ELE_OUT);
            bm.faces[f].mat_nr = mat_nr as i16;
            if use_smooth {
                bm.faces[f].enable(BM_ELEM_SMOOTH);
            }
            bm.face_copy_shared(f, |_, _| true);
            op.slots_out.set_elems("faces.out", bm.elems_with_oflag(BM_FACE, ELE_OUT));
        }
    }
}
