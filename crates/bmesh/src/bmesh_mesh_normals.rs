// SPDX-FileCopyrightText: 2022 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/intern/bmesh_mesh_normals.cc (v5.3.1): the normals of faces and
// vertices. Not ported yet: corner normals and their spaces (`BM_loops_calc_normal_vcos`,
// `BM_lnorspace_*`), which keep custom normals through edits.

//! The normals of a whole mesh.

use crate::bmesh_class::{
    BM_FACE, BM_THREAD_LIMIT, BMEdge, BMFace, BMLoop, BMVert, BMesh, EdgeId, ElemId, Element, Pool, VertId,
};
use crate::bmesh_polygon::calc_normal;
use blenlib::math_geom::safe_acos_approx;
use blenlib::math_vector::{dot_v3, madd_v3_fl, normalize_v3, sub_v3};
use rayon::prelude::*;

/// Runs `f` for every element in use.
fn for_each<T: Element>(items: &mut [T], many: bool, f: impl Fn(&mut T) + Sync + Send) {
    let used = |e: &mut T| {
        if e.head().htype != 0 {
            f(e);
        }
    };
    if many { items.par_iter_mut().with_min_len(512).for_each(used) } else { items.iter_mut().for_each(used) }
}

/// `bm_vert_calc_normals_impl`: the normals of the faces around a vertex, weighted by their angle at it;
/// the way from the origin without any. `e_first` is the vertex's edge.
fn vert_calc_normal(
    id: VertId,
    e_first: EdgeId,
    co: impl Fn(VertId) -> [f32; 3],
    edges: &Pool<BMEdge>,
    loops: &Pool<BMLoop>,
    faces: &Pool<BMFace>,
) -> [f32; 3] {
    let diff = |e: &BMEdge| normalize_v3(sub_v3(co(e.v1), co(e.v2))).0;
    let mut no = [0.0f32; 3];
    let mut e_iter = e_first;
    while e_iter.is_some() {
        let edge = &edges[e_iter];
        if edge.l.is_some() {
            let e2diff = diff(edge);
            let mut l_iter = edge.l;
            loop {
                let l = &loops[l_iter];
                if l.v == id {
                    let prev = &loops[l.prev];
                    let e_prev = &edges[prev.e];
                    let mut dotprod = dot_v3(diff(e_prev), e2diff);
                    // The edges may point either way.
                    if (e_prev.v1 == prev.v) != (edge.v1 == id) {
                        dotprod = -dotprod;
                    }
                    no = madd_v3_fl(no, faces[l.f].no, safe_acos_approx(-dotprod));
                }
                l_iter = l.radial_next;
                if l_iter == edge.l || l_iter.is_none() {
                    break;
                }
            }
        }
        e_iter = edge.disk_link(id).next;
        if e_iter == e_first {
            break;
        }
    }
    let (no, len) = normalize_v3(no);
    if len == 0.0 { normalize_v3(co(id)).0 } else { no }
}

impl BMesh {
    /// `BM_mesh_normals_update`: the normals of all faces and vertices.
    pub fn normals_update(&mut self) {
        self.normals_update_ex(true);
    }

    /// `BM_mesh_normals_update_ex`: the vertices' normals, and the faces' first if asked.
    pub fn normals_update_ex(&mut self, face_normals: bool) {
        if face_normals {
            let (verts, loops, many) = (&self.verts, &self.loops, self.edges.len() >= BM_THREAD_LIMIT);
            for_each(self.faces.items_mut(), many, |f: &mut BMFace| {
                let first = &loops[f.l_first];
                let mut l = first;
                let cos = (0..f.len).map(|_| {
                    let co = verts[l.v].co;
                    l = &loops[l.next];
                    co
                });
                f.no = calc_normal(f.len, cos, verts[loops[first.prev].v].co);
            });
        }
        self.elem_index_ensure(BM_FACE);
        let many = self.verts.len() >= BM_THREAD_LIMIT;
        let (verts, edges, loops, faces) = (&self.verts, &self.edges, &self.loops, &self.faces);
        let normal = |(slot, v): (usize, &BMVert)| {
            if v.head.htype == 0 {
                return v.no;
            }
            vert_calc_normal(VertId::from_slot(slot), v.e, |v| verts[v].co, edges, loops, faces)
        };
        let items = verts.items();
        let normals: Vec<[f32; 3]> = if many {
            items.par_iter().enumerate().with_min_len(512).map(normal).collect()
        } else {
            items.iter().enumerate().map(normal).collect()
        };
        for (v, no) in self.verts.items_mut().iter_mut().zip(normals) {
            v.no = no;
        }
    }
}
