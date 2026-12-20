// SPDX-FileCopyrightText: 2014 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_connect_nonplanar.cc (v5.3.1).

//! Splitting faces that are bent into flatter ones.

use crate::array::Array;
use crate::bmesh_class::{BM_EDGE, BM_FACE, BMesh, FaceId, LoopId};
use crate::bmesh_operators::BMOperator;
use crate::math_extra::Float3;
use blenlib::math_geom::axis_dominant_v3_to_m3;
use blenlib::math_vector::dot_v3;

const EDGE_OUT: i16 = 1 << 0;
const FACE_OUT: i16 = 1 << 1;

/// `bm_face_subset_calc_planar`: how far part of a face goes up and down along a normal.
fn face_subset_calc_planar(bm: &BMesh, l_first: LoopId, l_last: LoopId, no: Float3) -> f32 {
    let [x, y, z] = axis_dominant_v3_to_m3(no).0;
    let height = |l: LoopId| {
        let co = bm.verts[bm.loops[l].v].co;
        x[2] * co[0] + y[2] * co[1] + z[2] * co[2]
    };
    let mut z_prev = height(l_last);
    let mut delta_z = 0.0;
    let mut l = l_first;
    loop {
        let z_curr = height(l);
        delta_z += (z_curr - z_prev).abs();
        z_prev = z_curr;
        if l == l_last {
            return delta_z;
        }
        l = bm.loops[l].next;
    }
}

/// `bm_face_split_find`: the split that gives the flattest parts, and the cosine between them.
fn face_split_find(bm: &mut BMesh, f: FaceId) -> Option<(LoopId, LoopId, f32)> {
    let loops: Array<LoopId> = bm.loops_of_face(f).collect();
    let mut best = None;
    let mut err_best = f32::MAX;
    for i_a in 0..loops.len() {
        for i_b in i_a + 2..loops.len() {
            let (l_a, l_b) = (loops[i_a], loops[i_b]);
            if bm.loop_is_adjacent(l_a, l_b) {
                continue;
            }
            let (no_a, len_a) = bm.face_calc_normal_subset(l_a, l_b);
            let (no_b, len_b) = bm.face_calc_normal_subset(l_b, l_a);
            if len_a == 0.0 || len_b == 0.0 {
                continue;
            }
            let err = face_subset_calc_planar(bm, l_a, l_b, no_a) + face_subset_calc_planar(bm, l_b, l_a, no_b);
            if err < err_best && bm.face_splits_check_legal(f, &[(l_a, l_b)]).first() == Some(&true) {
                err_best = err;
                best = Some((l_a, l_b, dot_v3(no_a, no_b)));
            }
        }
    }
    best
}

pub(crate) fn bmo_connect_verts_nonplanar_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let angle_limit_cos = op.slots_in.float("angle_limit").cos();
    let mut stack: Vec<FaceId> = op.slots_in.faces("faces");
    stack.retain(|&f| bm.faces[f].len > 3);
    let mut changed = false;
    while let Some(f) = stack.pop() {
        let Some((l_a, l_b, _)) = face_split_find(bm, f).filter(|s| s.2 < angle_limit_cos) else { continue };
        let Some((f_new, l_new)) = bm.face_split(f, l_a, l_b, None, false) else { continue };
        bm.oflag_enable(bm.loops[l_new].e, EDGE_OUT);
        for f in [f, f_new] {
            bm.oflag_enable(f, FACE_OUT);
            bm.face_normal_update(f);
            if bm.faces[f].len > 3 {
                stack.push(f);
            }
        }
        changed = true;
    }
    if changed {
        op.slots_out.set_elems("edges.out", bm.elems_with_oflag(BM_EDGE, EDGE_OUT));
        op.slots_out.set_elems("faces.out", bm.elems_with_oflag(BM_FACE, FACE_OUT));
    }
}
