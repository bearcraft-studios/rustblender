// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_join_triangles.cc (v5.3.1).

//! Joining triangles to quads, the best shaped pairs first.

use crate::bmesh_class::{BM_ELEM_SEAM, BM_ELEM_SMOOTH, BM_FACE, BMesh, EdgeId, FaceId, LoopId, VertId};
use crate::bmesh_operators::BMOperator;
use crate::customdata::CdType;
use crate::math_extra::Float3;
use blenlib::heap::Heap;
use blenlib::math_geom::{area_tri_v3, is_quad_flip_v3, normal_quad_v3, normal_tri_v3};

use blenlib::math_vector::{
    add_v3, angle_normalized_v3v3, angle_signed_on_axis_v3v3_v3, compare, dot_v3, normalize_v3, rotate_normalized_v3,
    sub_v3,
};
use std::f64::consts::PI;

const FACE_OUT: i16 = 1 << 0;
const FACE_INPUT: i16 = 1 << 2;

/// However well a neighbour fits, some of an edge's own error stays.
const MAXIMUM_IMPROVEMENT: f32 = 0.99;

type Quad = [Float3; 4];

/// The directions of a quad's edges.
fn edge_vecs([v1, v2, v3, v4]: Quad) -> Quad {
    [sub_v3(v1, v2), sub_v3(v2, v3), sub_v3(v3, v4), sub_v3(v4, v1)].map(|v| normalize_v3(v).0)
}

/// How far each corner is from a right angle.
fn corner_errors([e1, e2, e3, e4]: Quad) -> [f32; 4] {
    let half_pi = std::f32::consts::FRAC_PI_2;
    [(e1, e2), (e2, e3), (e3, e4), (e4, e1)].map(|(a, b)| (angle_normalized_v3v3(a, b) - half_pi).abs())
}

/// `quad_calc_error`: how far a quad is from a flat rectangle.
fn quad_calc_error(quad: Quad) -> f32 {
    let [v1, v2, v3, v4] = quad;
    let two_pi = (PI * 2.0) as f32;
    // Bent along either diagonal.
    let bend = |n1: Float3, n2: Float3| {
        if compare(n1, n2, f32::EPSILON) { 0.0 } else { angle_normalized_v3v3(n1, n2) }
    };
    let angle_a = bend(normal_tri_v3(v1, v2, v3), normal_tri_v3(v1, v3, v4));
    let angle_b = bend(normal_tri_v3(v2, v3, v4), normal_tri_v3(v4, v1, v2));
    let mut error = (angle_a + angle_b) / two_pi;
    // Corners that aren't right angles.
    let [c1, c2, c3, c4] = corner_errors(edge_vecs(quad));
    error += (c1 + c2 + c3 + c4) / two_pi;
    // Concave: the area depends on the diagonal.
    let area_a = area_tri_v3(v1, v2, v3) + area_tri_v3(v1, v3, v4);
    let area_b = area_tri_v3(v2, v3, v4) + area_tri_v3(v4, v1, v2);
    let (area_min, area_max) = (area_a.min(area_b), area_a.max(area_b));
    error + if area_max == 0.0 { 1.0 } else { 1.0 - area_min / area_max }
}

/// `bm_edge_to_quad_verts`: the vertices round the two triangles at an edge.
fn edge_to_quad_verts(bm: &BMesh, e: EdgeId) -> [VertId; 4] {
    let l = bm.loops[bm.edges[e].l];
    let across = bm.loops[bm.loops[l.radial_next].prev].v;
    [l.v, across, bm.loops[l.next].v, bm.loops[l.prev].v]
}

fn cos(bm: &BMesh, verts: [VertId; 4]) -> Quad {
    verts.map(|v| bm.verts[v].co)
}

/// `DelimitData`: what keeps two triangles apart.
struct Delimit {
    seam: bool,
    sharp: bool,
    material: bool,
    angle_face_cos: Option<f32>,
    angle_shape: Option<f32>,
    /// Layers of the corners that must go on across the edge.
    layers: Vec<usize>,
}

impl Delimit {
    /// `bm_edge_delmimit_data_from_op`.
    fn new(bm: &BMesh, op: &BMOperator) -> Self {
        let s = &op.slots_in;
        let below_half_turn = |name: &str| Some(s.float(name)).filter(|&a| a < std::f32::consts::PI);
        let mut kinds = Vec::new();
        if s.bool("cmp_uvs") {
            kinds.push(CdType::Float2);
        }
        if s.bool("cmp_vcols") {
            kinds.extend([CdType::ColorByte, CdType::Color]);
        }
        let layers = kinds
            .into_iter()
            .flat_map(|kind| (0..bm.ldata.number_of_layers(kind)).filter_map(move |n| bm.ldata.layer_index_n(kind, n)));
        Self {
            seam: s.bool("cmp_seam"),
            sharp: s.bool("cmp_sharp"),
            material: s.bool("cmp_materials"),
            angle_face_cos: below_half_turn("angle_face_threshold").map(f32::cos),
            angle_shape: below_half_turn("angle_shape_threshold"),
            layers: layers.collect(),
        }
    }

    /// `bm_edge_is_delimit`.
    fn is_delimit(&self, bm: &BMesh, e: EdgeId) -> bool {
        let edge = &bm.edges[e];
        let l = bm.loops[edge.l];
        let (f_a, f_b) = (&bm.faces[l.f], &bm.faces[bm.loops[l.radial_next].f]);
        if (self.seam && edge.test(BM_ELEM_SEAM))
            || (self.sharp && !edge.test(BM_ELEM_SMOOTH))
            || (self.material && f_a.mat_nr != f_b.mat_nr)
            || self.angle_face_cos.is_some_and(|cos| dot_v3(f_a.no, f_b.no) < cos)
        {
            return true;
        }
        if let Some(limit) = self.angle_shape {
            let quad = cos(bm, edge_to_quad_verts(bm, e));
            let [v1, v2, v3, v4] = quad;
            if is_quad_flip_v3(v1, v2, v3, v4) != 0 || corner_errors(edge_vecs(quad)).iter().any(|&a| a > limit) {
                return true;
            }
        }
        self.layers.iter().any(|&layer| !bm.edge_is_contiguous_loop_cd(e, layer))
    }
}

/// `JoinEdgesState`.
struct State {
    /// The edges between two triangles by the quad's error, with their index as the key.
    queue: Heap<EdgeId>,
    topo_influence: f32,
}

/// `add_neighbors`: the edges two steps away from a quad's side that could make the next quad, with the
/// loop on that side.
fn add_neighbors(bm: &BMesh, l_in_quad: LoopId, items: &mut Vec<(EdgeId, LoopId)>) {
    let l = bm.loops[l_in_quad];
    let l_in_neighbor = l.radial_next;
    if !bm.edge_is_manifold(l.e) || bm.faces[bm.loops[l_in_neighbor].f].len != 3 {
        return;
    }
    let neighbor = bm.loops[l_in_neighbor];
    for l_other in [neighbor.prev, neighbor.next] {
        let other = bm.loops[l_other];
        if bm.edge_is_manifold(other.e) && bm.faces[bm.loops[other.radial_next].f].len == 3 {
            items.push((other.e, l_in_neighbor));
        }
    }
}

/// `compute_alignment`: how well a quad continues the grid of its neighbour, 0 to 1, after turning it
/// round the shared edge into the neighbour's plane.
fn compute_alignment(
    bm: &BMesh,
    quad_a_vecs: &Quad,
    quad_b_verts: [VertId; 4],
    l_shared: LoopId,
    plane_normal: Float3,
) -> f32 {
    let (v_shared, v_shared_next) = (bm.loops[l_shared].v, bm.loops[bm.loops[l_shared].next].v);
    let co_shared = bm.verts[v_shared].co;
    let axis = normalize_v3(sub_v3(co_shared, bm.verts[v_shared_next].co)).0;
    let [v1, v2, v3, v4] = cos(bm, quad_b_verts);
    let angle = angle_signed_on_axis_v3v3_v3(plane_normal, normal_quad_v3(v1, v2, v3, v4), axis);
    let turned = quad_b_verts.map(|v| {
        let co = bm.verts[v].co;
        if v == v_shared || v == v_shared_next {
            return co;
        }
        add_v3(rotate_normalized_v3(sub_v3(co, co_shared), axis, angle), co_shared)
    });
    let [b1, b2, b3, b4] = edge_vecs(turned);
    // The four ways the sides can lie along each other.
    let mut error = [0.0_f32; 4];
    for ((&a, b), b_next) in quad_a_vecs.iter().zip([b1, b2, b3, b4]).zip([b2, b3, b4, b1]) {
        let angle_a = angle_normalized_v3v3(a, b).abs();
        let angle_b = angle_normalized_v3v3(a, b_next).abs();
        error[0] += angle_a;
        error[1] += angle_b;
        error[2] = (f64::from(error[2]) + (PI - f64::from(angle_a))) as f32;
        error[3] = (f64::from(error[3]) + (PI - f64::from(angle_b))) as f32;
    }
    let best_error = error.into_iter().fold(f32::INFINITY, f32::min) / 4.0;
    ((1.0 - f64::from(best_error) / (PI / 4.0)) as f32).max(0.0)
}

impl State {
    /// `reprioritize_join`: an edge that continues a good quad comes sooner.
    fn reprioritize_join(
        &mut self,
        bm: &BMesh,
        (e_merge, l_shared): (EdgeId, LoopId),
        neighbor_vecs: &Quad,
        neighbor_error: f32,
        neighbor_normal: Float3,
    ) {
        let key = bm.edges[e_merge].uindex() as u32;
        let Some(error_curr) = self.queue.value_of(key).filter(|&e| neighbor_error <= e) else { return };
        let alignment =
            compute_alignment(bm, neighbor_vecs, edge_to_quad_verts(bm, e_merge), l_shared, neighbor_normal);
        let multiplier = (self.topo_influence * alignment).min(MAXIMUM_IMPROVEMENT);
        let error_next = error_curr + (neighbor_error - error_curr) * multiplier;
        self.queue.insert_or_update(key, error_next, e_merge);
    }

    /// `reprioritize_face_neighbors`.
    fn reprioritize_face_neighbors(&mut self, bm: &BMesh, f: FaceId, f_error: f32) {
        let loops: Vec<LoopId> = bm.loops_of_face(f).collect();
        let mut items = Vec::new();
        for &l in &loops {
            add_neighbors(bm, l, &mut items);
        }
        let &[l1, l2, l3, l4] = loops.as_slice() else { return };
        let vecs = edge_vecs(cos(bm, [l1, l2, l3, l4].map(|l| bm.loops[l].v)));
        for item in items {
            self.reprioritize_join(bm, item, &vecs, f_error, bm.faces[f].no);
        }
    }
}

/// `bm_faces_join_pair_by_edge`.
fn faces_join_pair_by_edge(bm: &mut BMesh, e: EdgeId) -> Option<FaceId> {
    let l_a = bm.edges[e].l;
    let l_b = bm.loops[l_a].radial_next;
    let is_tri = |l: LoopId| bm.faces[bm.loops[l].f].len == 3;
    // One may be in a quad by now.
    if !is_tri(l_a) || !is_tri(l_b) || bm.face_exists(&edge_to_quad_verts(bm, e)).is_some() {
        return None;
    }
    bm.faces_join_pair(l_a, l_b, true, None)
}

pub(crate) fn bmo_join_triangles_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let delimit = Delimit::new(bm, op);
    let mut s = State { queue: Heap::new(), topo_influence: op.slots_in.float("topology_influence") };
    let select_tris_only = op.slots_in.bool("deselect_joined");
    let faces = op.slots_in.faces("faces");
    for &f in &faces {
        if bm.faces[f].len == 3 {
            bm.oflag_enable(f, FACE_INPUT);
            if select_tris_only {
                bm.oflag_enable(f, FACE_OUT);
            }
        }
    }
    let edges: Vec<EdgeId> = bm.edges.ids().collect();
    for (i, e) in edges.into_iter().enumerate() {
        bm.edges[e].set_index(i);
        let is_input = bm
            .edge_face_pair(e)
            .is_some_and(|(f_a, f_b)| bm.oflag_test(f_a, FACE_INPUT) && bm.oflag_test(f_b, FACE_INPUT));
        if is_input && !delimit.is_delimit(bm, e) {
            s.queue.insert_or_update(i as u32, quad_calc_error(cos(bm, edge_to_quad_verts(bm, e))), e);
        }
    }
    if s.topo_influence != 0.0 && !s.queue.is_empty() {
        // Quads that are there already lead the way too.
        for &f in &faces {
            let verts: Vec<VertId> = bm.verts_of_face(f).collect();
            let Ok(quad) = <[VertId; 4]>::try_from(verts) else { continue };
            let error = quad_calc_error(cos(bm, quad)) * (2.0 - s.topo_influence * MAXIMUM_IMPROVEMENT);
            s.reprioritize_face_neighbors(bm, f, error);
        }
    }
    while let Some(error) = s.queue.top_value() {
        let Some(e) = s.queue.pop_min() else { break };
        let Some(f_new) = faces_join_pair_by_edge(bm, e) else { continue };
        if !select_tris_only {
            bm.oflag_enable(f_new, FACE_OUT);
        }
        if s.topo_influence != 0.0 {
            s.reprioritize_face_neighbors(bm, f_new, error);
        }
    }
    op.slots_out.set_elems("faces.out", bm.elems_with_oflag(BM_FACE, FACE_OUT));
}
