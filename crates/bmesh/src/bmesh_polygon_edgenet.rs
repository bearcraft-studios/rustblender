// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/intern/bmesh_polygon_edgenet.cc (v5.3.1). Not ported yet: connecting islands
// of edges inside the face to its border (`BM_face_split_edgenet_connect_islands`).

//! Cutting a face along a net of edges, as the knife does.

use crate::bmesh_class::{BM_ELEM_SELECT, BMesh, EdgeId, ElemId, FLAG_WALK, FLAG_WALK_ALT, FaceId, LoopId, VertId};
use crate::bmesh_core::NOP;
use crate::math_extra::{Float2, Float3, angle_signed_on_axis_v3v3v3_v3, mul_v2_m3v3};
use crate::sort::qsort;
use blenlib::math_geom::{axis_dominant_v3_to_m3, interp_weights_poly_v2};
use blenlib::math_matrix::Float3x3;
use blenlib::math_vector::{dot_v2, normalize_v2, sub_v3};
use std::cmp::Ordering;

/// Marks of faces, edges and vertices while a face is split.
const FACE_NET: u8 = FLAG_WALK;
const EDGE_NET: u8 = FLAG_WALK;
const VERT_VISIT: u8 = FLAG_WALK;
const VERT_IN_QUEUE: u8 = FLAG_WALK_ALT;

/// The face that is split: its normal, and the plane it is in.
struct Plane {
    f: FaceId,
    no: Float3,
    mat: Float3x3,
}

/// `bm_edge_flagged_radial_count`: how many of the new faces an edge has.
fn edge_flagged_radial(bm: &BMesh, e: EdgeId) -> impl Iterator<Item = LoopId> + '_ {
    bm.loops_of_edge(e).filter(|&l| bm.faces[bm.loops[l].f].api_test(FACE_NET))
}

/// The edges of the net at a vertex that have one new face, and those that have none.
fn net_edges_of_vert(bm: &BMesh, v: VertId) -> (Vec<EdgeId>, Vec<EdgeId>) {
    let (mut boundary, mut wire) = (Vec::new(), Vec::new());
    for e in bm.edges_of_vert(v).filter(|&e| bm.edges[e].api_test(EDGE_NET)) {
        match edge_flagged_radial(bm, e).count() {
            0 => wire.push(e),
            1 => boundary.push(e),
            _ => {}
        }
    }
    (boundary, wire)
}

/// `bm_face_split_edgenet_find_loop_pair`: the two edges at a vertex between which the next face is.
fn find_loop_pair(bm: &BMesh, v_init: VertId, plane: &Plane) -> Option<[EdgeId; 2]> {
    let (mut boundary, mut wire) = net_edges_of_vert(bm, v_init);
    let first = boundary.pop()?;
    // With an open edge there are others to choose from; with just two the pair is clear.
    let search = if wire.is_empty() { &mut boundary } else { &mut wire };
    let mut second = search.pop()?;
    if !search.is_empty() {
        let v_co = bm.verts[v_init].co;
        let dir = |e: EdgeId| {
            let co = bm.verts[bm.edges[e].other_vert(v_init)].co;
            normalize_v2(mul_v2_m3v3(&plane.mat, sub_v3(co, v_co))).0
        };
        let dir_prev = dir(first);
        let mut best_cos = dot_v2(dir(second), dir_prev);
        while let Some(e) = search.pop() {
            let cos = dot_v2(dir_prev, dir(e));
            if cos > best_cos {
                (best_cos, second) = (cos, e);
            }
        }
    }
    let l = bm.loops[edge_flagged_radial(bm, first).next()?];
    // The new face goes the other way along the edge than the one beside it, unless that is the old one.
    let swap = (l.f == plane.f) != (l.v != v_init);
    Some(if swap { [second, first] } else { [first, second] })
}

/// `bm_face_split_edgenet_find_loop_pair_exists`.
fn find_loop_pair_exists(bm: &BMesh, v_init: VertId) -> bool {
    let (boundary, wire) = net_edges_of_vert(bm, v_init);
    !boundary.is_empty() && (!wire.is_empty() || boundary.len() >= 2)
}

/// `bm_face_split_edgenet_find_loop_walk`: walks from one edge of the pair to the other, always along the
/// edge that turns most. The way is left in the vertices' own edges.
fn find_loop_walk(bm: &mut BMesh, v_init: VertId, plane: &Plane, pair: [EdgeId; 2]) -> bool {
    let [first, last] = pair;
    let v = bm.edges[first].other_vert(v_init);
    bm.verts[v].e = first;
    let v_dst = bm.edges[last].other_vert(v_init);
    let (mut stack, mut stack_next, mut visited) = (vec![v], Vec::new(), Vec::new());
    let mut found = false;
    'walk: while let Some(mut v) = stack.pop() {
        let mut order: Vec<(f32, VertId)> = loop {
            if v == v_dst {
                found = true;
                break 'walk;
            }
            let mut order = Vec::new();
            let edges: Vec<EdgeId> = bm.edges_of_vert(v).skip(1).collect();
            for e in edges {
                if bm.edges[e].api_test(EDGE_NET) && edge_flagged_radial(bm, e).count() < 2 {
                    let v_next = bm.edges[e].other_vert(v);
                    if !bm.verts[v_next].api_test(VERT_VISIT) {
                        order.push((0.0, v_next));
                        bm.verts[v_next].e = e;
                    }
                }
            }
            // Without a fork just go on.
            match order.as_slice() {
                &[(_, v_next)] => v = v_next,
                _ => break order,
            }
        };
        if order.len() > 1 {
            let v_prev = bm.edges[bm.verts[v].e].other_vert(v);
            let co = |v: VertId| bm.verts[v].co;
            for (angle, v_next) in &mut order {
                *angle = angle_signed_on_axis_v3v3v3_v3(co(v_prev), co(v), co(*v_next), plane.no);
            }
            qsort(&mut order, |a, b| b.0.partial_cmp(&a.0).unwrap_or(Ordering::Equal));
            visited.push(v);
            bm.verts[v].api_enable(VERT_VISIT);
        }
        while let Some((_, v)) = order.pop() {
            stack_next.push(v);
        }
        if !stack_next.is_empty() {
            std::mem::swap(&mut stack, &mut stack_next);
        }
    }
    for v in visited {
        bm.verts[v].api_disable(VERT_VISIT);
    }
    found
}

/// `bm_face_split_edgenet_find_loop`: the vertices and edges of the next face at a vertex, and whether
/// it could exist already.
fn find_loop(bm: &mut BMesh, v_init: VertId, plane: &Plane) -> Option<(Vec<VertId>, Vec<EdgeId>, bool)> {
    let pair = find_loop_pair(bm, v_init, plane)?;
    if !find_loop_walk(bm, v_init, plane, pair) {
        return None;
    }
    let (mut verts, mut edges) = (vec![v_init], vec![pair[1]]);
    let mut v = bm.edges[pair[1]].other_vert(v_init);
    while v != v_init && verts.len() <= bm.totvert() {
        let e = bm.verts[v].e;
        verts.push(v);
        edges.push(e);
        v = bm.edges[e].other_vert(v);
    }
    let check_face_exists = !edges.iter().any(|&e| bm.edge_is_wire(e));
    (verts.len() >= 3).then_some((verts, edges, check_face_exists))
}

impl BMesh {
    /// `BM_face_split_edgenet`: cuts a face along a net of edges that is connected to its border. The
    /// parts; the face itself is the first. `None` without edges.
    pub fn face_split_edgenet(&mut self, f: FaceId, edge_net: &[EdgeId]) -> Option<Vec<FaceId>> {
        if edge_net.is_empty() {
            return None;
        }
        self.faces[f].api_enable(FACE_NET);
        for &e in edge_net {
            self.edges[e].api_enable(EDGE_NET);
            for v in self.verts_of_edge(e) {
                self.verts[v].api_disable(VERT_IN_QUEUE);
            }
        }
        let f_loops: Vec<LoopId> = self.loops_of_face(f).collect();
        for &l in &f_loops {
            let this = self.loops[l];
            self.edges[this.e].api_enable(EDGE_NET);
            self.verts[this.v].api_disable(VERT_IN_QUEUE);
        }
        let (no, f_hflag) = (self.faces[f].no, self.faces[f].head.hflag);
        let plane = Plane { f, no, mat: axis_dominant_v3_to_m3(no) };

        // From every vertex of a new face to the next, until no edge has room.
        let mut faces: Vec<FaceId> = Vec::new();
        let v_first = self.loops[self.faces[f].l_first].v;
        let mut queue = vec![v_first];
        self.verts[v_first].api_enable(VERT_IN_QUEUE);
        while let Some(v) = queue.pop() {
            self.verts[v].api_disable(VERT_IN_QUEUE);
            let Some((verts, edges, check_face_exists)) = find_loop(self, v, &plane) else { continue };
            if check_face_exists && self.face_exists(&verts).is_some() {
                continue;
            }
            let Some(f_new) = self.face_create(&verts, &edges, Some(f), NOP).opt() else { continue };
            faces.push(f_new);
            let face = &mut self.faces[f_new];
            face.no = no;
            face.head.hflag = f_hflag;
            face.api_enable(FACE_NET);
            self.totfacesel += i32::from(f_hflag & BM_ELEM_SELECT != 0);
            for v in self.verts_of_face(f_new).collect::<Vec<_>>() {
                if !self.verts[v].api_test(VERT_IN_QUEUE) && find_loop_pair_exists(self, v) {
                    queue.push(v);
                    self.verts[v].api_enable(VERT_IN_QUEUE);
                }
            }
        }

        if self.ldata.has_math() {
            self.edgenet_interp(f, &f_loops, edge_net, &plane);
        }

        for &e in edge_net {
            self.edges[e].api_disable(EDGE_NET);
            for v in self.verts_of_edge(e) {
                self.verts[v].api_disable(VERT_VISIT);
            }
        }
        for &l in &f_loops {
            let this = self.loops[l];
            self.edges[this.e].api_disable(EDGE_NET);
            self.verts[this.v].api_disable(VERT_VISIT);
        }
        if let Some(first) = faces.first_mut() {
            // The old face becomes the first part.
            self.face_swap_data(f, *first);
            self.face_kill(*first);
            *first = f;
        }
        self.faces[f].api_disable(FACE_NET);
        for &f in &faces {
            self.faces[f].api_disable(FACE_NET);
        }
        Some(faces)
    }

    /// Gives the corners of the parts the data the face had there.
    fn edgenet_interp(&mut self, f: FaceId, f_loops: &[LoopId], edge_net: &[EdgeId], plane: &Plane) {
        // Corners on those of the old face have the same.
        let mut cos_2d: Vec<Float2> = Vec::with_capacity(f_loops.len());
        for &l in f_loops {
            let v = self.loops[l].v;
            let around: Vec<LoopId> = self.loops_of_vert(v).collect();
            for l_other in around {
                let f_other = self.loops[l_other].f;
                if f_other != f && self.faces[f_other].api_test(FACE_NET) {
                    self.ldata.copy_block(l.slot(), l_other.slot());
                }
            }
            self.verts[v].api_enable(VERT_VISIT);
            cos_2d.push(mul_v2_m3v3(&plane.mat, self.verts[v].co));
        }
        let blocks: Vec<usize> = f_loops.iter().map(|l| l.slot()).collect();
        for v in edge_net.iter().flat_map(|&e| self.verts_of_edge(e)).collect::<Vec<_>>() {
            if self.verts[v].api_test(VERT_VISIT) {
                continue;
            }
            self.verts[v].api_enable(VERT_VISIT);
            let around: Vec<LoopId> =
                self.loops_of_vert(v).filter(|&l| self.faces[self.loops[l].f].api_test(FACE_NET)).collect();
            let Some((&first, rest)) = around.split_first() else { continue };
            let w = interp_weights_poly_v2(&cos_2d, mul_v2_m3v3(&plane.mat, self.verts[v].co));
            self.ldata.interp(&blocks, Some(&w), first.slot());
            for l in rest {
                self.ldata.copy_block(first.slot(), l.slot());
            }
        }
    }
}
