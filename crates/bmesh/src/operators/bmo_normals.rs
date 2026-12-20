// SPDX-FileCopyrightText: 2012 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_normals.cc (v5.3.1).

//! Making all faces of a surface look outside.

use crate::bmesh_class::{BM_EDGE, BM_FACE, BMesh, FaceId};
use crate::bmesh_operators::BMOperator;
use crate::math_extra::Float3;
use blenlib::math_vector::{cross_v3, dot_v3, len_squared_v3, madd_v3_fl, mul_v3_fl, negate_v3, normalize_v3, sub_v3};

const FACE_FLAG: i16 = 1 << 0;
const FACE_FLIP: i16 = 1 << 1;
const FACE_TEMP: i16 = 1 << 2;

/// How far out a corner is, and how well it shows which way is out.
#[derive(Clone, Copy)]
struct Corner {
    dist_sq: f32,
    edge_dot: f32,
    loop_dot: f32,
}

/// `recalc_face_normals_find_index`: the face with the corner furthest from the middle, whose outside is
/// known, and whether it looks inside.
fn find_outer_face(bm: &BMesh, faces: &[FaceId]) -> (usize, bool) {
    const EPS: f32 = f32::EPSILON;
    let cent_fac = 1.0 / faces.len() as f32;
    let (mut cent, mut area_accum): (Float3, f32) = ([0.0; 3], 0.0);
    for &f in faces {
        let area = bm.face_calc_area(f);
        cent = madd_v3_fl(cent, bm.face_calc_center_median_weighted(f), cent_fac * area);
        area_accum += area;
    }
    if area_accum != 0.0 {
        cent = mul_v3_fl(cent, 1.0 / area_accum);
    }

    let mut best = Corner { dist_sq: EPS, edge_dot: -f32::MAX, loop_dot: -f32::MAX };
    let mut found = (0, false);
    for (i, &f) in faces.iter().enumerate() {
        for l in bm.loops_of_face(f) {
            let (this, co) = (bm.loops[l], bm.loop_co(l));
            let dir = sub_v3(co, cent);
            let dist_sq = len_squared_v3(dir);
            let best_dist = dist_sq > best.dist_sq;
            if !best_dist && dist_sq != best.dist_sq {
                continue;
            }
            let dir = mul_v3_fl(dir, 1.0 / dist_sq.sqrt());
            let (edge_a, len_a) = normalize_v3(sub_v3(bm.loop_co(this.next), co));
            let (edge_b, len_b) = normalize_v3(sub_v3(bm.loop_co(this.prev), co));
            if !(len_a > EPS && len_b > EPS) {
                continue;
            }
            let (dot_a, dot_b) = (dot_v3(dir, edge_a), dot_v3(dir, edge_b));
            let edge_dot = if dot_a > dot_b { dot_a } else { dot_b };
            let best_edge = edge_dot > best.edge_dot;
            if !best_dist && !best_edge && edge_dot != best.edge_dot {
                continue;
            }
            let (mut loop_dir, len) = normalize_v3(cross_v3(edge_a, edge_b));
            if !(len > EPS) {
                continue;
            }
            // As the face looks, which a corner of a concave face may not.
            if dot_v3(loop_dir, bm.faces[f].no) < 0.0 {
                loop_dir = negate_v3(loop_dir);
            }
            let dot = dot_v3(dir, loop_dir);
            if best_dist || best_edge || dot.abs() > best.loop_dot {
                best = Corner { dist_sq, edge_dot, loop_dot: dot.abs() };
                found = (i, dot < 0.0);
            }
        }
    }
    found
}

/// `bmo_recalc_face_normals_array`: turns the faces of one connected group outside.
fn recalc_face_normals_array(bm: &mut BMesh, faces: &[FaceId]) {
    let (start, is_flip) = find_outer_face(bm, faces);
    let Some(&f_start) = faces.get(start) else { return };
    if is_flip {
        bm.oflag_enable(f_start, FACE_FLIP);
    }
    bm.oflag_enable(f_start, FACE_TEMP);
    let mut stack = vec![f_start];
    while let Some(f) = stack.pop() {
        let flip_state = bm.oflag_test(f, FACE_FLIP);
        let others: Vec<(FaceId, bool)> = bm
            .loops_of_face(f)
            .filter(|&l| bm.edge_is_manifold(bm.loops[l].e))
            .map(|l| {
                let other = bm.loops[bm.loops[l].radial_next];
                (other.f, (other.v == bm.loops[l].v) != flip_state)
            })
            .collect();
        for (f_other, flip) in others {
            if !bm.oflag_test(f_other, FACE_TEMP) {
                bm.oflag_enable(f_other, FACE_TEMP);
                bm.oflag_set(f_other, FACE_FLIP, flip);
                stack.push(f_other);
            }
        }
    }
    for &f in faces {
        if bm.oflags(f) & (FACE_FLAG | FACE_FLIP) == FACE_FLAG | FACE_FLIP {
            bm.face_normal_flip(f);
        }
        bm.oflag_disable(f, FACE_TEMP);
    }
}

pub(crate) fn bmo_recalc_face_normals_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let (faces, groups) = bm.calc_face_groups(|bm, l| bm.edge_is_manifold(bm.loops[l].e), |_, _, _| true, 0, BM_EDGE);
    bm.oflag_enable_all(op.slots_in.elems("faces"), BM_FACE, FACE_FLAG);
    for (start, len) in groups {
        let group = faces.get(start..start + len).unwrap_or(&[]);
        if group.iter().any(|&f| bm.oflag_test(f, FACE_FLAG)) {
            recalc_face_normals_array(bm, group);
        }
    }
}
