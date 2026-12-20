// SPDX-FileCopyrightText: 2012 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/tools/bmesh_decimate_dissolve.cc (v5.3.1).

//! Limited dissolve: joins faces that are nearly flat and straightens lines, the least change first.

use crate::array::Array;
use crate::bmesh_class::{
    BM_EDGE, BM_ELEM_SEAM, BM_ELEM_SMOOTH, BM_ELEM_TAG, BM_VERT, BMesh, EdgeId, FaceId, LoopId, VertId,
};
use crate::customdata::CdType;
use crate::math_extra::{Float2, Float3, isect_point_tri_v2_cw, mul_v2_m3v3};
use blenlib::heap::Heap;
use blenlib::math_base::signum_i;
use blenlib::math_geom::{axis_dominant_v3_to_m3, cross_tri_v2};
use blenlib::math_vector::{cos_v3v3v3, dot_v3, sub_v3};
use std::f32::consts::FRAC_PI_2;

const COST_INVALID: f32 = f32::MAX;

/// `BMO_Delimit`: edges that stay.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Delimit {
    /// Between faces that wind against each other.
    pub normal: bool,
    pub material: bool,
    pub seam: bool,
    pub sharp: bool,
    /// At the border of a UV island.
    pub uv: bool,
}

impl Delimit {
    /// From the bits of the operator's setting.
    #[must_use]
    pub fn from_bits(bits: i32) -> Self {
        Self {
            normal: bits & 1 != 0,
            material: bits & 2 != 0,
            seam: bits & 4 != 0,
            sharp: bits & 8 != 0,
            uv: bits & 16 != 0,
        }
    }
}

/// `bm_vert_edge_face_angle`: how much the line bends at a vertex, less where the faces beside it are
/// flat.
fn vert_edge_face_angle(bm: &BMesh, v: VertId, delimit: Delimit) -> f32 {
    const ANGLE_TO_UNIT: f32 = 1.0 / FRAC_PI_2;
    let angle = bm.vert_calc_edge_angle(v);
    match bm.verts[v].e.opt() {
        Some(e) if bm.edge_is_manifold(e) && !vert_is_delimiter(bm, v, delimit) => {
            ((angle * ANGLE_TO_UNIT) * (bm.edge_calc_face_angle(e) * ANGLE_TO_UNIT)) * FRAC_PI_2
        }
        _ => angle,
    }
}

/// `bm_edge_is_delimiter`, for an edge between two faces.
fn edge_is_delimiter(bm: &BMesh, e: EdgeId, delimit: Delimit) -> bool {
    let mat_nr = |(a, b): (FaceId, FaceId)| bm.faces[a].mat_nr != bm.faces[b].mat_nr;
    let uv_layers = || bm.ldata.layers.iter().enumerate().filter(|(_, l)| l.kind() == CdType::Float2);
    (delimit.seam && bm.edges[e].test(BM_ELEM_SEAM))
        || (delimit.sharp && !bm.edges[e].test(BM_ELEM_SMOOTH))
        || (delimit.material && bm.edge_face_pair(e).is_some_and(mat_nr))
        || (delimit.normal && !bm.edge_is_contiguous(e))
        || (delimit.uv && uv_layers().any(|(i, _)| !bm.edge_is_contiguous_loop_cd(e, i)))
}

/// `bm_vert_is_delimiter`.
fn vert_is_delimiter(bm: &BMesh, v: VertId, delimit: Delimit) -> bool {
    delimit != Delimit::default()
        && bm.edges_of_vert(v).any(|e| bm.edge_is_manifold(e) && edge_is_delimiter(bm, e, delimit))
}

/// `bm_edge_calc_dissolve_error`: minus the cosine of the angle between the faces of an edge.
fn edge_calc_dissolve_error(bm: &BMesh, e: EdgeId, delimit: Delimit) -> f32 {
    match bm.edge_face_pair(e) {
        Some((f_a, f_b)) if !edge_is_delimiter(bm, e, delimit) => {
            let cos = dot_v3(bm.faces[f_a].no, bm.faces[f_b].no);
            if bm.edge_is_contiguous(e) { -cos } else { cos }
        }
        _ => COST_INVALID,
    }
}

/// `bm_loop_collapse_is_degenerate`: cutting a corner off its face would fold the face or leave part of
/// it outside.
fn loop_collapse_is_degenerate(bm: &BMesh, l_ear: LoopId) -> bool {
    let ear = bm.loops[l_ear];
    let (prev, next) = (bm.loops[ear.prev], bm.loops[ear.next]);
    let center = bm.verts[ear.v].co;
    let axis_mat = axis_dominant_v3_to_m3(bm.faces[ear.f].no);
    // Seen from the corner, for precision.
    let flat = |co: Float3| mul_v2_m3v3(&axis_mat, sub_v3(co, center));
    let (a, b, c): (Float2, Float2, Float2) = (flat(bm.verts[prev.v].co), [0.0; 2], flat(bm.verts[next.v].co));

    // The corners beside it would turn the other way.
    let turns = |adjacent: VertId, at: Float2, from: Float2, to: Float2| {
        let adjacent = flat(bm.verts[adjacent].co);
        signum_i(cross_tri_v2(adjacent, at, from)) != signum_i(cross_tri_v2(adjacent, at, to))
    };
    if !bm.vert_is_edge_pair(prev.v) && turns(bm.loops[prev.prev].v, a, b, c) {
        return true;
    }
    if !bm.vert_is_edge_pair(next.v) && turns(bm.loops[next.next].v, c, b, a) {
        return true;
    }

    // Another corner of the face is in the triangle.
    let (b, c) = if cross_tri_v2(a, b, c) < 0.0 { (c, b) } else { (b, c) };
    let mut others = bm.loops_from(next.next).take_while(|&l| l != ear.prev);
    others.any(|l| isect_point_tri_v2_cw(flat(bm.loop_co(l)), a, b, c))
}

/// `bm_vert_collapse_is_degenerate`.
fn vert_collapse_is_degenerate(bm: &BMesh, v: VertId) -> bool {
    let Some((e_a, e_b)) = bm.vert_edge_pair(v) else { return true };
    if bm.edge_is_wire(e_a) || bm.edge_is_wire(e_b) {
        return false;
    }
    let [co_a, co_b] = [e_a, e_b].map(|e| bm.verts[bm.edges[e].other_vert(v)].co);
    // A straight line can always go.
    cos_v3v3v3(co_a, bm.verts[v].co, co_b).abs() < 1.0 - f32::EPSILON
        && bm
            .loops_of_edge(e_b)
            .any(|l| bm.faces[bm.loops[l].f].len > 3 && loop_collapse_is_degenerate(bm, bm.edge_vert_share_loop(l, v)))
}

/// `BM_mesh_decimate_dissolve_ex`: dissolves the given edges between faces less than `angle_limit` from
/// flat, then the given vertices where the line between them bends less than that (all with two edges
/// with `do_dissolve_boundaries`). Faces made get the tool flag `oflag_out`.
pub fn decimate_dissolve(
    bm: &mut BMesh,
    angle_limit: f32,
    do_dissolve_boundaries: bool,
    mut delimit: Delimit,
    vinput: &[VertId],
    einput: &[EdgeId],
    oflag_out: i16,
) {
    let angle_limit_cos_neg = -angle_limit.cos();
    delimit.uv &= bm.ldata.has_layer(CdType::Float2);
    let mut vinput: Vec<Option<VertId>> = vinput.iter().map(|&v| Some(v)).collect();

    // Edges.
    let wire: Vec<bool> = bm.edges.iter().map(|e| e.l.is_none()).collect();
    for (e, wire) in bm.edges.iter_mut().zip(wire) {
        // Those that were wire already stay.
        e.set(BM_ELEM_TAG, wire);
        e.head.index = -1;
    }
    bm.elem_index_dirty |= BM_EDGE;
    let mut heap: Heap<EdgeId> = Heap::new();
    for (i, &e) in einput.iter().enumerate() {
        heap.insert_or_update(i as u32, edge_calc_dissolve_error(bm, e, delimit), e);
        bm.edges[e].set_index(i);
    }
    while let Some((key, e)) = heap.top().filter(|_| heap.top_value().is_some_and(|v| v < angle_limit_cos_neg)) {
        let f_new = bm.edge_loop_pair(e).and_then(|(l_a, l_b)| bm.faces_join_pair(l_a, l_b, false, None));
        let Some(f_new) = f_new else {
            heap.insert_or_update(key, COST_INVALID, e);
            continue;
        };
        heap.remove(key);
        bm.face_normal_update(f_new);
        if oflag_out != 0 {
            bm.oflag_enable(f_new, oflag_out);
        }
        // The face may have another normal now: its other edges are judged again.
        for e in bm.edges_of_face(f_new) {
            if let Ok(j) = u32::try_from(bm.edges[e].index())
                && heap.value_of(j).is_some()
            {
                heap.insert_or_update(j, edge_calc_dissolve_error(bm, e, delimit), e);
            }
        }
    }

    // What is left of the edges, from the last to the first.
    bm.elem_index_ensure(BM_VERT);
    let mut reverse_lookup: Array<Option<usize>> = Array::new(bm.totvert());
    for (i, v) in vinput.iter().enumerate() {
        if let Some(v) = v {
            reverse_lookup[bm.verts[*v].uindex()] = Some(i);
        }
    }
    let edges: Vec<EdgeId> = bm.edges.ids().collect();
    for e in edges.into_iter().rev() {
        if !bm.edge_is_wire(e) || bm.edges[e].test(BM_ELEM_TAG) {
            continue;
        }
        let ends = bm.verts_of_edge(e);
        bm.edge_kill(e);
        for v in ends {
            if bm.verts[v].e.is_none() {
                if let Some(i) = reverse_lookup[bm.verts[v].uindex()]
                    && let Some(v) = vinput.get_mut(i)
                {
                    *v = None;
                }
                bm.vert_kill(v);
            }
        }
    }

    // Vertices.
    if do_dissolve_boundaries {
        for v in vinput.into_iter().flatten() {
            if bm.vert_is_edge_pair(v) {
                bm.vert_collapse_edge(bm.verts[v].e, v, true, true, true);
            }
        }
        return;
    }
    bm.verts.iter_mut().for_each(|v| v.head.index = -1);
    bm.elem_index_dirty |= BM_VERT;
    let mut heap: Heap<VertId> = Heap::new();
    for (i, v) in vinput.into_iter().enumerate() {
        if let Some(v) = v {
            heap.insert_or_update(i as u32, vert_edge_face_angle(bm, v, delimit), v);
            bm.verts[v].set_index(i);
        }
    }
    while let Some((key, v)) = heap.top().filter(|_| heap.top_value().is_some_and(|x| x < angle_limit)) {
        let e_new = if vert_collapse_is_degenerate(bm, v) {
            None
        } else {
            bm.vert_collapse_edge(bm.verts[v].e, v, true, true, true)
        };
        let Some(e_new) = e_new else {
            heap.insert_or_update(key, COST_INVALID, v);
            continue;
        };
        heap.remove(key);
        let faces: Vec<FaceId> = bm.faces_of_edge(e_new).collect();
        faces.into_iter().for_each(|f| bm.face_normal_update(f));
        let update = |heap: &mut Heap<VertId>, v: VertId, only_invalid: bool| {
            if let Ok(j) = u32::try_from(bm.verts[v].index())
                && heap.value_of(j).is_some_and(|old| !only_invalid || old == COST_INVALID)
            {
                heap.insert_or_update(j, vert_edge_face_angle(bm, v, delimit), v);
            }
        };
        for v in bm.verts_of_edge(e_new) {
            update(&mut heap, v, false);
        }
        // Corners that couldn't go before may be able to now.
        for l in bm.loops_of_edge(e_new) {
            let end = bm.loops[l].prev;
            for l in bm.loops_from(bm.loops[bm.loops[l].next].next).take_while(|&l| l != end) {
                update(&mut heap, bm.loops[l].v, true);
            }
        }
    }
}

impl BMesh {
    /// `BM_mesh_decimate_dissolve`: [`decimate_dissolve`] for the whole mesh.
    pub fn decimate_dissolve(&mut self, angle_limit: f32, do_dissolve_boundaries: bool, delimit: Delimit) {
        let verts: Vec<VertId> = self.verts.ids().collect();
        let edges: Vec<EdgeId> = self.edges.ids().collect();
        decimate_dissolve(self, angle_limit, do_dissolve_boundaries, delimit, &verts, &edges, 0);
    }
}
