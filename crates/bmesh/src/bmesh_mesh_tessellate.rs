// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/intern/bmesh_mesh_tessellate.cc (v5.3.1): `BM_mesh_calc_tessellation_beauty` and
// `bmesh_calc_tessellation_for_face_beauty`. Not ported: the other tessellations (`BM_mesh_calc_tessellation`, with
// partial updates, with normals).

//! Splitting the faces of a mesh into triangles of loops, with the triangles chosen to avoid thin ones.

use crate::bmesh_class::{BMesh, LoopId};
use crate::math_extra::{Float2, mul_v2_m3v3};
use blenlib::math_geom::{axis_dominant_v3_to_m3, axis_dominant_v3_to_m3_negate};
use blenlib::polyfill::polyfill_calc;
use blenlib::polyfill_beautify::{polyfill_beautify, quad_rotate_calc};

impl BMesh {
    /// `bmesh_calc_tessellation_for_face_beauty`: the triangles of one face, as the loops at their corners.
    fn face_tessellation_beauty(&self, f: crate::bmesh_class::FaceId) -> Vec<[LoopId; 3]> {
        let face = &self.faces[f];
        let l_v1 = face.l_first;
        match face.len {
            3 => {
                let l2 = self.loops[l_v1].next;
                vec![[l_v1, l2, self.loops[l2].next]]
            }
            4 => {
                let l_v2 = self.loops[l_v1].next;
                let l_v3 = self.loops[l_v2].next;
                let l_v4 = self.loops[l_v1].prev;
                // `BM_verts_calc_rotate_beauty` does more than needed here (it is for rotating edges and finds a
                // new normal): the face has its normal, so the quad is measured directly.
                let axis_mat = axis_dominant_v3_to_m3(face.no);
                let quad: [Float2; 4] =
                    [l_v1, l_v2, l_v3, l_v4].map(|l| mul_v2_m3v3(&axis_mat, self.verts[self.loops[l].v].co));
                let split_13 = quad_rotate_calc(quad[0], quad[1], quad[2], quad[3], false).0 < 0.0;
                if split_13 {
                    vec![[l_v1, l_v2, l_v3], [l_v1, l_v3, l_v4]]
                } else {
                    vec![[l_v1, l_v2, l_v4], [l_v2, l_v3, l_v4]]
                }
            }
            _ => {
                let loops: Vec<LoopId> = self.loops_of_face(f).collect();
                let axis_mat = axis_dominant_v3_to_m3_negate(face.no);
                let projverts: Vec<Float2> =
                    loops.iter().map(|&l| mul_v2_m3v3(&axis_mat, self.verts[self.loops[l].v].co)).collect();
                let mut tris = Vec::with_capacity(loops.len().saturating_sub(2));
                polyfill_calc(&projverts, 1, &mut tris);
                polyfill_beautify(&projverts, &mut tris);
                tris.iter().map(|t| t.map(|i| loops.get(i as usize).copied().unwrap_or_default())).collect()
            }
        }
    }

    /// `BM_mesh_calc_tessellation_beauty`: the triangles of every face, face by face.
    #[must_use]
    pub fn calc_tessellation_beauty(&self) -> Vec<[LoopId; 3]> {
        let mut looptris = Vec::with_capacity(self.totloop().saturating_sub(2 * self.totface()));
        for f in self.faces.ids() {
            looptris.extend(self.face_tessellation_beauty(f));
        }
        looptris
    }
}
