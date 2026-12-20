// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_flatten.cc (v5.3.1).

//! Moving connected faces, or edges without any, into a plane.

use crate::bmesh_class::{BM_EDGE, BM_ELEM_TAG, BM_FACE, BMesh, FaceId, VertId};
use crate::bmesh_operators::BMOperator;
use crate::math_extra::Float3;
use blenlib::math_vector::{add_v3, dot_v3, interp_v3, mul_v3_fl, normalize_v3, sub_v3};
use rustc_hash::FxHashSet;

/// `FlattenMethod`.
const FLATTEN_BEST_FIT: i32 = 0;
const FLATTEN_NORMAL: i32 = 1;

/// The vertices in order, each once.
pub(crate) fn unique(verts: impl Iterator<Item = VertId>) -> Vec<VertId> {
    let mut seen = FxHashSet::default();
    verts.filter(|&v| seen.insert(v)).collect()
}

fn flatten_verts(bm: &mut BMesh, op: &BMOperator, verts: &[VertId], faces: &[FaceId]) {
    let s = &op.slots_in;
    let mut method = s.int("method");
    if method == FLATTEN_NORMAL && faces.is_empty() {
        method = FLATTEN_BEST_FIT;
    }
    let (normal, center) = if method == FLATTEN_BEST_FIT {
        let (normal, center, _) = bm.verts_calc_normal_from_cloud_ex(verts);
        (normal, center)
    } else {
        let sum = verts.iter().fold([0.0; 3], |sum, &v| add_v3(sum, bm.verts[v].co));
        let center = sum.map(|x: f32| x / verts.len() as f32);
        if method == FLATTEN_NORMAL {
            let sum = faces
                .iter()
                .fold([0.0; 3], |sum: Float3, &f| add_v3(sum, mul_v3_fl(bm.faces[f].no, bm.face_calc_area(f))));
            let (normal, len) = normalize_v3(sum);
            (if len != 0.0 { normal } else { [0.0, 0.0, 1.0] }, center)
        } else {
            (s.vec("view_normal"), center)
        }
    };
    let lock = ["lock_x", "lock_y", "lock_z"].map(|n| s.bool(n));
    let factor = s.float("factor");
    for &v in verts {
        let co = bm.verts[v].co;
        let mut projected = sub_v3(co, mul_v3_fl(normal, dot_v3(sub_v3(co, center), normal)));
        for ((p, c), lock) in projected.iter_mut().zip(co).zip(lock) {
            if lock {
                *p = c;
            }
        }
        bm.verts[v].co = interp_v3(co, projected, factor);
    }
}

pub(crate) fn bmo_flatten_exec(bm: &mut BMesh, op: &mut BMOperator) {
    bm.elem_hflag_disable_all(BM_FACE | BM_EDGE, BM_ELEM_TAG, false);
    bm.elems_hflag_enable(op.slots_in.elems("geom"), BM_FACE | BM_EDGE, BM_ELEM_TAG, false);
    let (array, groups) = bm.calc_face_groups(|_, _| true, |_, _, _| true, BM_ELEM_TAG, BM_EDGE);
    for (start, len) in groups {
        let faces = array.get(start..start + len).unwrap_or(&[]);
        for &f in faces {
            let edges: Vec<_> = bm.edges_of_face(f).collect();
            for e in edges {
                bm.edges[e].disable(BM_ELEM_TAG);
            }
        }
        let verts = unique(faces.iter().flat_map(|&f| bm.verts_of_face(f)));
        flatten_verts(bm, op, &verts, faces);
    }
    // Edges away from those faces.
    let (array, groups) = bm.calc_edge_groups(|_, _| true, BM_ELEM_TAG);
    for (start, len) in groups {
        let edges = array.get(start..start + len).unwrap_or(&[]);
        let verts = unique(edges.iter().flat_map(|&e| bm.verts_of_edge(e)));
        flatten_verts(bm, op, &verts, &[]);
    }
}
