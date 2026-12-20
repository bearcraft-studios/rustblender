// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_triangulate.cc and tools/bmesh_triangulate.cc
// (v5.3.1).

//! Triangulating faces.

use crate::bmesh_class::{BM_EDGE, BM_ELEM_TAG, BM_FACE, BMesh, EdgeId, FaceId, LoopId, VertId};
use crate::bmesh_core::NO_DOUBLE;
use crate::bmesh_operators::{BMOperator, SlotMap};
use crate::bmesh_polygon::{NgonMethod, QuadMethod};
use crate::math_extra::Float3;
use crate::sort::qsort;
use blenlib::math_vector::{add_v3, cross_v3, dot_v3, is_zero, len_squared_v3, negate_v3, normalize_v3, sub_v3};
use blenlib::scanfill::{SCANFILL_CALC_HOLES, SCANFILL_CALC_LOOSE, SCANFILL_CALC_POLYS, ScanFillContext};
use rustc_hash::FxHashMap;

const ELE_NEW: i16 = 1;
const EDGE_MARK: i16 = 4;

impl BMesh {
    /// `BM_mesh_triangulate`: triangulates faces of at least `min_vertices` corners, with `tag_only` those
    /// with `BM_ELEM_TAG`. `maps` gets which face each new one came from, and which of them cover a face
    /// that exists; without it those are removed.
    pub fn triangulate(
        &mut self,
        quad_method: QuadMethod,
        ngon_method: NgonMethod,
        min_vertices: usize,
        tag_only: bool,
        maps: Option<(&mut SlotMap, &mut SlotMap)>,
    ) {
        let mut faces_double: Vec<FaceId> = Vec::new();
        let mut maps = maps;
        let mut at = 0;
        // New faces are triangles.
        while let Some(f) = self.faces.step(&mut at) {
            if self.faces[f].len < min_vertices || (tag_only && !self.faces[f].test(BM_ELEM_TAG)) {
                continue;
            }
            let new = self.face_triangulate(f, quad_method, ngon_method, tag_only, &mut faces_double);
            if let Some((map, map_double)) = maps.as_mut()
                && !new.faces_new.is_empty()
            {
                map.insert_elem(f, f);
                new.faces_new.iter().for_each(|&f_new| map.insert_elem(f_new, f));
                while let Some(double) = faces_double.pop() {
                    map_double.insert_elem(double, f);
                }
            }
        }
        if maps.is_none() {
            while let Some(f) = faces_double.pop() {
                self.face_kill(f);
            }
        }
    }
}

impl QuadMethod {
    /// From the operator's setting.
    #[must_use]
    pub fn from_int(v: i32) -> Self {
        let all = [Self::Beauty, Self::Fixed, Self::Alternate, Self::ShortEdge, Self::LongEdge];
        all.into_iter().find(|m| *m as i32 == v).unwrap_or_default()
    }
}

impl NgonMethod {
    /// From the operator's setting.
    #[must_use]
    pub fn from_int(v: i32) -> Self {
        if v == Self::EarClip as i32 { Self::EarClip } else { Self::Beauty }
    }
}

/// A direction the outline turns at a vertex, with the size of the turn.
type Turn = (f32, Float3);

/// The direction to fill in, from the outline itself.
fn fill_normal(bm: &BMesh, verts: &[VertId]) -> Float3 {
    let mut normal = [0.0; 3];
    let mut turns: Vec<Turn> = Vec::with_capacity(verts.len());
    let mut is_degenerate = true;
    for &v in verts {
        normal = add_v3(normal, bm.verts[v].no);
        let marked: Vec<EdgeId> = bm.edges_of_vert(v).filter(|&e| bm.oflag_test(e, EDGE_MARK)).take(3).collect();
        let mut turn = (-1.0, [0.0; 3]);
        if let &[e_a, e_b] = marked.as_slice() {
            is_degenerate = false;
            let dir = |e: EdgeId| sub_v3(bm.verts[v].co, bm.verts[bm.edges[e].other_vert(v)].co);
            let (dir_a, dir_b) = (dir(e_a), dir(e_b));
            let no = cross_v3(dir_a, dir_b);
            let is_longer = len_squared_v3(dir_a) > len_squared_v3(dir_b);
            turn = (len_squared_v3(no), if is_longer { negate_v3(no) } else { no });
        }
        turns.push(turn);
    }
    if is_degenerate {
        // The sum of the vertices' normals has to do.
        return normal;
    }
    // The sharpest corner says which way is up.
    qsort(&mut turns, |a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut normal = turns.first().map_or([0.0; 3], |t| t.1);
    for (value, no) in turns {
        if value == -1.0 {
            break;
        }
        normal = add_v3(normal, if dot_v3(normal, no) < 0.0 { negate_v3(no) } else { no });
    }
    normalize_v3(normal).0
}

pub(crate) fn bmo_triangle_fill_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let mut fill = ScanFillContext::new();
    let mut verts: Vec<VertId> = Vec::new();
    let mut places: FxHashMap<VertId, usize> = FxHashMap::default();
    let mut calc_winding = false;
    for e in op.slots_in.edges("edges") {
        bm.oflag_enable(e, EDGE_MARK);
        calc_winding |= bm.edge_is_boundary(e);
        let [a, b] = bm.verts_of_edge(e).map(|v| {
            *places.entry(v).or_insert_with(|| {
                verts.push(v);
                fill.vert_add(bm.verts[v].co)
            })
        });
        fill.edge_add(a, b);
    }
    let mut normal = op.slots_in.vec("normal");
    if is_zero(normal) {
        normal = fill_normal(bm, &verts);
    } else {
        calc_winding = false;
    }
    let (mut normal, len) = normalize_v3(normal);
    if len == 0.0 {
        normal = [normal[0], normal[1], 1.0];
    }
    fill.calc_ex(SCANFILL_CALC_HOLES | SCANFILL_CALC_POLYS | SCANFILL_CALC_LOOSE, Some(normal));
    let vert = |i: usize| verts.get(i).copied().unwrap_or_default();
    let mut tris: Vec<[VertId; 3]> = fill.faces.iter().map(|t| t.map(vert)).collect();

    if calc_winding {
        // Against the faces beside the outline.
        let mut votes = 0;
        for &[a, b, c] in &tris {
            for (v_prev, v) in [(c, a), (a, b), (b, c)] {
                let e = bm.edge_exists(v, v_prev);
                if let Some(e) = e.filter(|&e| bm.edge_is_boundary(e) && bm.oflag_test(e, EDGE_MARK)) {
                    votes += if bm.loops[bm.edges[e].l].v == v { 1 } else { -1 };
                }
            }
        }
        if votes < 0 {
            for tri in &mut tris {
                let [a, b, c] = *tri;
                *tri = [a, c, b];
            }
        }
    }
    for tri in tris {
        let f = bm.face_create_quad_tri(&tri, None, NO_DOUBLE);
        bm.oflag_enable(f, ELE_NEW);
        let edges: Vec<EdgeId> = bm.edges_of_face(f).collect();
        for e in edges {
            if !bm.oflag_test(e, EDGE_MARK) {
                bm.oflag_enable(e, ELE_NEW);
            }
        }
    }

    if op.slots_in.bool("use_beauty") {
        let faces = bm.elems_with_oflag(BM_FACE, ELE_NEW);
        let mut edges = bm.elems_all(BM_EDGE);
        edges.retain(|&e| !bm.oflag_test(e, EDGE_MARK));
        let beauty = bm.op_call("beautify_fill", |s| {
            s.set_elems("faces", faces);
            s.set_elems("edges", edges);
        });
        if let Some(beauty) = beauty {
            bm.oflag_enable_all(beauty.slots_out.elems("geom.out"), BM_FACE | BM_EDGE, ELE_NEW);
        }
    }
    if op.slots_in.bool("use_dissolve") {
        dissolve_new_edges(bm);
    }
    op.slots_out.set_elems("geom.out", bm.elems_with_oflag(BM_EDGE | BM_FACE, ELE_NEW));
}

/// Joins the new triangles again.
fn dissolve_new_edges(bm: &mut BMesh) {
    let mut walk = bm.edges.iter_mutable();
    while let Some(e) = walk.step(&bm.edges) {
        if !bm.oflag_test(e, ELE_NEW) {
            continue;
        }
        let is_new = |l: LoopId| bm.oflag_test(bm.loops[l].f, ELE_NEW);
        if bm.edge_loop_pair(e).is_some_and(|(l_a, l_b)| is_new(l_a) && is_new(l_b)) {
            let l = bm.edges[e].l;
            let mut f_double = None;
            let f_new = bm.faces_join_pair(l, bm.loops[l].radial_next, false, Some(&mut f_double));
            if f_double.is_some() {
                if let Some(f) = f_new {
                    bm.face_kill(f);
                }
                bm.edge_kill(e);
            } else if let Some(f) = f_new {
                bm.oflag_enable(f, ELE_NEW);
                bm.edge_kill(e);
            }
        } else if bm.edges[e].l.is_none() {
            bm.edge_kill(e);
        }
    }
}

pub(crate) fn bmo_triangulate_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let quad_method = QuadMethod::from_int(op.slots_in.int("quad_method"));
    let ngon_method = NgonMethod::from_int(op.slots_in.int("ngon_method"));
    bm.elem_hflag_disable_all(BM_FACE | BM_EDGE, BM_ELEM_TAG, false);
    bm.elems_hflag_enable(op.slots_in.elems("faces"), BM_FACE, BM_ELEM_TAG, false);
    let (mut map, mut map_double) = (SlotMap::default(), SlotMap::default());
    bm.triangulate(quad_method, ngon_method, 4, true, Some((&mut map, &mut map_double)));
    op.slots_out.set_map("face_map.out", map);
    op.slots_out.set_map("face_map_double.out", map_double);
    op.slots_out.set_elems("edges.out", bm.elems_with_hflag(BM_EDGE, BM_ELEM_TAG, op.respect_hide));
    op.slots_out.set_elems("faces.out", bm.elems_with_hflag(BM_FACE, BM_ELEM_TAG, op.respect_hide));
}
