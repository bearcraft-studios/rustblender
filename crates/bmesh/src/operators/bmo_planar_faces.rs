// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_planar_faces.cc (v5.3.1).

//! Moving vertices until faces are flat.

use crate::bmesh_class::{BMesh, VertId};
use crate::bmesh_operators::BMOperator;
use crate::math_extra::Float3;
use blenlib::math_geom::{closest_to_plane_normalized_v3, plane_from_point_normal_v3};
use blenlib::math_vector::{interp_v3, len_squared_v3v3};
use rustc_hash::FxHashMap;

const ELE_FACE_ADJUST: i16 = 1 << 1;

pub(crate) fn bmo_planar_faces_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let fac = op.slots_in.float("factor");
    let eps_sq = 0.00001_f32 * 0.00001;
    let faces = op.slots_in.faces("faces");
    let centers: Vec<Option<Float3>> =
        faces.iter().map(|&f| (bm.faces[f].len != 3).then(|| bm.face_calc_center_median_weighted(f))).collect();
    for (&f, _) in faces.iter().zip(&centers).filter(|c| c.1.is_some()) {
        bm.oflag_enable(f, ELE_FACE_ADJUST);
    }
    for _ in 0..op.slots_in.int("iterations") {
        // Where each vertex would go for each face, averaged.
        let mut accum: FxHashMap<VertId, (Float3, i32)> = FxHashMap::default();
        for (&f, center) in faces.iter().zip(&centers) {
            let Some(center) = center.filter(|_| bm.oflag_test(f, ELE_FACE_ADJUST)) else { continue };
            bm.oflag_disable(f, ELE_FACE_ADJUST);
            let plane = plane_from_point_normal_v3(center, bm.faces[f].no);
            for v in bm.verts_of_face(f) {
                let co = closest_to_plane_normalized_v3(plane, bm.verts[v].co);
                let (sum, tot) = accum.entry(v).or_default();
                *tot += 1;
                *sum = interp_v3(*sum, co, 1.0 / *tot as f32);
            }
        }
        let mut changed = false;
        for (&v, &(co, _)) in &accum {
            let v_co = bm.verts[v].co;
            if len_squared_v3v3(v_co, co) > eps_sq {
                bm.verts[v].co = interp_v3(v_co, co, fac);
                changed = true;
            }
            let around: Vec<_> = bm.faces_of_vert(v).filter(|&f| bm.faces[f].len != 3).collect();
            for f in around {
                bm.oflag_enable(f, ELE_FACE_ADJUST);
            }
        }
        if !changed {
            break;
        }
    }
}
