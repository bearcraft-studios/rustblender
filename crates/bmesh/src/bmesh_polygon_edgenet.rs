// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/intern/bmesh_polygon_edgenet.cc (v5.3.1). Not ported yet: the partial connection
// of islands that touch the rest at one vertex (`USE_PARTIAL_CONNECT`: `bm_face_split_edgenet_partial_connect`),
// which `BM_face_split_edgenet_connect_islands` answers with "not ported" when asked for it.

//! Cutting a face along a net of edges, as the knife does.

use crate::bmesh_class::{
    BM_ELEM_INTERNAL_TAG, BM_ELEM_SELECT, BM_ELEM_SELECT_UV, BM_VERT, BMesh, EdgeId, ElemId, FLAG_WALK, FLAG_WALK_ALT,
    FaceId, LoopId, VertId,
};
use crate::bmesh_core::{NO_DOUBLE, NOP};
use crate::math_extra::{Float2, Float3, angle_signed_on_axis_v3v3v3_v3, mul_v2_m3v3};
use crate::sort::qsort;
use blenlib::kdopbvh::{BVHTree, BVHTreeRayHit};
use blenlib::math_geom::{
    axis_dominant_v3_to_m3, interp_weights_poly_v2, isect_seg_seg_v2_point_ex, line_point_factor_v2,
};
use blenlib::math_matrix::Float3x3;
use blenlib::math_vector::{dot_v2, len_squared_v2v2, normalize_v2, sub_v3};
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

// ------------------------------------------------------------------------------------------------------------
// `BM_face_split_edgenet_connect_islands`
//
// Islands of edges inside the face (touching neither its border nor each other) can't cut it on their own: they are
// joined to the rest by new edges first. The islands are sorted along the face's first projected axis, and each is
// joined to its neighbours by an edge from its first vertex backwards and one from its last vertex forwards, to a
// vertex that the edge can reach without crossing another.

/// `SORT_AXIS`: the projected axis the islands are sorted along.
const SORT_AXIS: usize = 0;

/// `EDGE_NOT_IN_STACK`, `VERT_NOT_IN_STACK`, `VERT_IN_ARRAY` and `VERT_IS_VALID` are all this mark.
const ISLAND_TAG: u8 = BM_ELEM_INTERNAL_TAG;
/// `EDGE_IS_NEW`: a connecting edge that didn't exist before. The original leaves it set on the new edges.
const EDGE_IS_NEW: u8 = BM_ELEM_SELECT_UV;

/// `isect_ray_seg_v2`: how far along the ray it meets the segment. Until blenlib has it.
fn isect_ray_seg_v2(ray_origin: Float2, ray_direction: Float2, v0: Float2, v1: Float2) -> Option<f32> {
    let cross = |a: Float2, b: Float2| a[0] * b[1] - a[1] * b[0];
    let v0_local = [v0[0] - ray_origin[0], v0[1] - ray_origin[1]];
    let v1_local = [v1[0] - ray_origin[0], v1[1] - ray_origin[1]];
    let s10 = [v1_local[0] - v0_local[0], v1_local[1] - v0_local[1]];
    let det = cross(ray_direction, s10);
    if det == 0.0 {
        return None;
    }
    let v = cross(v0_local, v1_local);
    let p = [(ray_direction[0] * v) / det, (ray_direction[1] * v) / det];
    let t = dot_v2(p, ray_direction) / dot_v2(ray_direction, ray_direction);
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(t >= 0.0) {
        return None;
    }
    let h = [v1_local[0] - p[0], v1_local[1] - p[1]];
    let u = dot_v2(s10, h) / dot_v2(s10, s10);
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    Some(t)
}

/// `axis_pt_cmp`.
fn axis_pt_cmp(a: Float2, b: Float2) -> Ordering {
    if a[0] < b[0] {
        Ordering::Less
    } else if a[0] > b[0] {
        Ordering::Greater
    } else if a[1] < b[1] {
        Ordering::Less
    } else if a[1] > b[1] {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}

/// `EdgeGroupIsland`: one connected group of edges.
struct EdgeGroupIsland {
    /// `edge_links`: newest first, as they were prepended.
    edge_links: Vec<EdgeId>,
    vert_len: usize,
    has_prev_edge: bool,
    /// `vert_span`: the first and last vertex along the axes, and where they are.
    min: VertId,
    max: VertId,
    min_axis: Float2,
    max_axis: Float2,
}

/// `EdgeGroup_FindConnection_Args`.
struct FindConnectionArgs<'a> {
    bvhtree: &'a BVHTree<8>,
    edge_arr: &'a [EdgeId],
    /// `edge_arr_new`: the connecting edges made so far.
    edge_arr_new: &'a [EdgeId],
    /// The indices of the vertices of the island being joined, which the tests look past.
    vert_range: [usize; 2],
}

impl FindConnectionArgs<'_> {
    fn outside_range(&self, v1_index: i32) -> bool {
        usize::try_from(v1_index).map_or(true, |i| i < self.vert_range[0] || i >= self.vert_range[1])
    }
}

impl BMesh {
    /// The projected position of a vertex (its first two coordinates while islands are joined).
    fn co_2d(&self, v: VertId) -> Float2 {
        let co = self.verts[v].co;
        [co[0], co[1]]
    }

    /// `edge_isect_verts_point_2d`: where the edge crosses the segment between `v_a` and `v_b`, unless they share a
    /// vertex.
    fn edge_isect_verts_point_2d(&self, e: EdgeId, v_a: VertId, v_b: VertId) -> Option<Float2> {
        const ENDPOINT_BIAS: f32 = 1e-4;
        let (v1, v2) = (self.edges[e].v1, self.edges[e].v2);
        let isect =
            isect_seg_seg_v2_point_ex(self.co_2d(v_a), self.co_2d(v_b), self.co_2d(v1), self.co_2d(v2), ENDPOINT_BIAS)?;
        (v1 != v_a && v2 != v_a && v1 != v_b && v2 != v_b).then_some(isect)
    }

    /// `test_edges_isect_2d_vert`: the nearest edge the segment from `v_origin` to `v_other` crosses.
    fn test_edges_isect_2d_vert(&self, args: &FindConnectionArgs, v_origin: VertId, v_other: VertId) -> Option<EdgeId> {
        let (co_origin, co_other) = (self.co_2d(v_origin), self.co_2d(v_other));
        let (dir, dist_orig) = normalize_v2([co_other[0] - co_origin[0], co_other[1] - co_origin[1]]);
        let mut hit = BVHTreeRayHit { index: -1, dist: dist_orig, ..BVHTreeRayHit::default() };
        // `bvhtree_test_edges_isect_2d_vert_cb`.
        let index =
            args.bvhtree.ray_cast(self.verts[v_origin].co, [dir[0], dir[1], 0.0], 0.0, &mut hit, |index, _, hit| {
                let Some(&e) = usize::try_from(index).ok().and_then(|i| args.edge_arr.get(i)) else { return };
                let v1_index = self.verts[self.edges[e].v1].index();
                if let Some(co_isect) = self.edge_isect_verts_point_2d(e, v_origin, v_other) {
                    let t = line_point_factor_v2(co_isect, co_origin, co_other);
                    let dist_new = dist_orig * t;
                    // Avoid self hits.
                    if dist_new < hit.dist && dist_new > 0.0 && args.outside_range(v1_index) {
                        hit.dist = dist_new;
                        hit.index = index;
                    }
                }
            });
        let mut e_hit = usize::try_from(index).ok().and_then(|i| args.edge_arr.get(i)).copied();
        // Check the new edges too, these are not in the tree.
        if index == -1 {
            let mut t_best = 1.0;
            for &e in args.edge_arr_new {
                if let Some(co_isect) = self.edge_isect_verts_point_2d(e, v_origin, v_other) {
                    let t_test = line_point_factor_v2(co_isect, co_origin, co_other);
                    if t_test < t_best {
                        t_best = t_test;
                        e_hit = Some(e);
                    }
                }
            }
        }
        e_hit
    }

    /// `test_edges_isect_2d_ray`: the nearest edge a ray from `v_origin` meets.
    fn test_edges_isect_2d_ray(&self, args: &FindConnectionArgs, v_origin: VertId, dir: Float3) -> Option<EdgeId> {
        let co_origin = self.co_2d(v_origin);
        let mut hit = BVHTreeRayHit::default();
        // `bvhtree_test_edges_isect_2d_ray_cb`.
        let index = args.bvhtree.ray_cast(self.verts[v_origin].co, dir, 0.0, &mut hit, |index, ray, hit| {
            let Some(&e) = usize::try_from(index).ok().and_then(|i| args.edge_arr.get(i)) else { return };
            let (v1, v2) = (self.edges[e].v1, self.edges[e].v2);
            let ray_dir = [ray.direction[0], ray.direction[1]];
            if let Some(dist_new) = isect_ray_seg_v2(co_origin, ray_dir, self.co_2d(v1), self.co_2d(v2))
                && dist_new < hit.dist
                && dist_new > 0.0
                && v1 != v_origin
                && v2 != v_origin
                && args.outside_range(self.verts[v1].index())
            {
                hit.dist = dist_new;
                hit.index = index;
            }
        });
        let mut e_hit = usize::try_from(index).ok().and_then(|i| args.edge_arr.get(i)).copied();
        // Check the new edges too, these are not in the tree.
        if index != -1 {
            for &e in args.edge_arr_new {
                let (v1, v2) = (self.edges[e].v1, self.edges[e].v2);
                if let Some(dist_new) = isect_ray_seg_v2(co_origin, [dir[0], dir[1]], self.co_2d(v1), self.co_2d(v2))
                    && v1 != v_origin
                    && v2 != v_origin
                    && dist_new < hit.dist
                {
                    hit.dist = dist_new;
                    e_hit = Some(e);
                }
            }
        }
        e_hit
    }

    /// `bm_face_split_edgenet_find_connection`: the index of the vertex to join `v_origin` to, looking forwards
    /// (`direction_sign`) or backwards along the sort axis; -1 for none.
    fn face_split_edgenet_find_connection(
        &mut self,
        args: &FindConnectionArgs,
        v_origin: VertId,
        direction_sign: bool,
    ) -> i32 {
        // Cast a ray along the axis, take the nearer vertex of the edge it hits, and while the way there is crossed
        // by another edge, try that edge's vertices.
        let mut dir = [0.0; 3];
        if let Some(d) = dir.get_mut(SORT_AXIS) {
            *d = if direction_sign { 1.0 } else { -1.0 };
        }
        let mut v_other = None;
        if let Some(mut e_hit) = self.test_edges_isect_2d_ray(args, v_origin, dir) {
            let mut v_other_fallback: Option<VertId>;
            let mut vert_search: Vec<VertId> = Vec::new();
            let mut vert_blacklist: Vec<VertId> = Vec::new();
            let origin_axis = self.verts[v_origin].co[SORT_AXIS];
            loop {
                let (v1, v2) = (self.edges[e_hit].v1, self.edges[e_hit].v2);
                let co_origin = self.co_2d(v_origin);
                let v_pair =
                    if len_squared_v2v2(co_origin, self.co_2d(v1)) > len_squared_v2v2(co_origin, self.co_2d(v2)) {
                        [v1, v2]
                    } else {
                        [v2, v1]
                    };
                for v_iter in v_pair {
                    if self.verts[v_iter].test(ISLAND_TAG) {
                        let axis = self.verts[v_iter].co[SORT_AXIS];
                        if if direction_sign { axis > origin_axis } else { axis < origin_axis } {
                            vert_search.push(v_iter);
                            vert_blacklist.push(v_iter);
                            self.verts[v_iter].disable(ISLAND_TAG);
                        }
                    }
                }
                v_other_fallback = v_other;
                v_other = vert_search.pop();
                let Some(v) = v_other else { break };
                match self.test_edges_isect_2d_vert(args, v_origin, v) {
                    Some(e) => e_hit = e,
                    None => break,
                }
            }
            if v_other.is_none() {
                v_other = v_other_fallback;
            }
            // Reset the blacklist flag, for future use.
            while let Some(v) = vert_blacklist.pop() {
                self.verts[v].enable(ISLAND_TAG);
            }
        }
        v_other.map_or(-1, |v| self.verts[v].index())
    }

    /// `BM_face_split_edgenet_connect_islands`: when the edges `edge_net_init` inside the face form islands, joins
    /// them to each other and to the face's border with new edges, and gives the net with those added (`None` when
    /// there was a single group and nothing to join). `use_partial_connect` is not ported.
    pub fn face_split_edgenet_connect_islands(
        &mut self,
        f: FaceId,
        edge_net_init: &[EdgeId],
        use_partial_connect: bool,
    ) -> Result<Option<Vec<EdgeId>>, &'static str> {
        if use_partial_connect {
            return Err(
                "not ported: the partial connection of edge net islands (bm_face_split_edgenet_partial_connect)",
            );
        }
        // The net's edges, then the face's.
        let mut edge_arr: Vec<EdgeId> = edge_net_init.to_vec();
        edge_arr.extend(self.loops_of_face(f).map(|l| self.loops[l].e));
        for &e in &edge_arr {
            self.edges[e].enable(ISLAND_TAG);
            let (v1, v2) = (self.edges[e].v1, self.edges[e].v2);
            self.verts[v1].enable(ISLAND_TAG);
            self.verts[v2].enable(ISLAND_TAG);
        }

        // Split the edges into groups.
        let mut groups: Vec<EdgeGroupIsland> = Vec::new();
        {
            let mut edge_index = edge_arr.len().saturating_sub(1);
            let mut edge_in_group_tot = 0;
            let mut vstack: Vec<VertId> = Vec::new();
            while let Some(&e_start) = edge_arr.get(edge_index) {
                let mut edge_links: Vec<EdgeId> = Vec::new();
                let mut unique_verts_in_group = 0;
                let v_start = self.edges[e_start].v1;
                vstack.push(v_start);
                self.verts[v_start].disable(ISLAND_TAG);
                while let Some(v_iter) = vstack.pop() {
                    unique_verts_in_group += 1;
                    let e_first = self.verts[v_iter].e;
                    let mut e_iter = e_first;
                    loop {
                        if self.edges[e_iter].test(ISLAND_TAG) {
                            self.edges[e_iter].disable(ISLAND_TAG);
                            edge_links.insert(0, e_iter);
                            let v_other = self.edges[e_iter].other_vert(v_iter);
                            if self.verts[v_other].test(ISLAND_TAG) {
                                vstack.push(v_other);
                                self.verts[v_other].disable(ISLAND_TAG);
                            }
                        }
                        e_iter = self.disk_edge_next(e_iter, v_iter);
                        if e_iter == e_first {
                            break;
                        }
                    }
                }
                edge_in_group_tot += edge_links.len();
                let (min, max) =
                    edge_links.first().map_or((v_start, v_start), |&e| (self.edges[e].v1, self.edges[e].v2));
                groups.push(EdgeGroupIsland {
                    edge_links,
                    vert_len: unique_verts_in_group,
                    has_prev_edge: false,
                    min,
                    max,
                    min_axis: [f32::MAX; 2],
                    max_axis: [-f32::MAX; 2],
                });
                // Single group - no holes.
                if edge_in_group_tot >= edge_arr.len() {
                    break;
                }
                // Skip edges which are already in a group.
                while edge_arr.get(edge_index).is_some_and(|&e| !self.edges[e].test(ISLAND_TAG)) {
                    let Some(next) = edge_index.checked_sub(1) else { break };
                    edge_index = next;
                }
                // Only with an edge given twice, which the original doesn't expect (it would read before the array).
                if edge_arr.get(edge_index).is_none_or(|&e| !self.edges[e].test(ISLAND_TAG)) {
                    break;
                }
            }
        }

        let result = if groups.len() > 1 {
            Some(self.face_split_edgenet_connect_groups(f, &edge_arr, groups, edge_net_init))
        } else {
            None
        };

        for &e in &edge_arr {
            self.edges[e].disable(ISLAND_TAG | EDGE_IS_NEW);
            let (v1, v2) = (self.edges[e].v1, self.edges[e].v2);
            self.verts[v1].disable(ISLAND_TAG);
            self.verts[v2].disable(ISLAND_TAG);
        }
        Ok(result)
    }

    /// The part of `BM_face_split_edgenet_connect_islands` after the groups are found, when there are several: the
    /// net with the connecting edges.
    fn face_split_edgenet_connect_groups(
        &mut self,
        f: FaceId,
        edge_arr: &[EdgeId],
        mut group_arr: Vec<EdgeGroupIsland>,
        edge_net_init: &[EdgeId],
    ) -> Vec<EdgeId> {
        let axis_mat = axis_dominant_v3_to_m3(self.faces[f].no);
        // Where each group starts and ends along the axis.
        for g in &mut group_arr {
            for &e in &g.edge_links {
                for v_iter in [self.edges[e].v1, self.edges[e].v2] {
                    let axis_value = mul_v2_m3v3(&axis_mat, self.verts[v_iter].co);
                    if axis_pt_cmp(axis_value, g.min_axis) == Ordering::Less {
                        g.min = v_iter;
                        g.min_axis = axis_value;
                    }
                    if axis_pt_cmp(axis_value, g.max_axis) == Ordering::Greater {
                        g.max = v_iter;
                        g.max_axis = axis_value;
                    }
                }
            }
        }
        // `group_min_cmp_fn`.
        qsort(&mut group_arr, |g1, g2| {
            axis_pt_cmp(g1.min_axis, g2.min_axis).then_with(|| axis_pt_cmp(g1.max_axis, g2.max_axis))
        });

        // Project the vertices into the face's plane (the first vertex at the origin), group by group, numbering
        // them in that order.
        let f_co_ref = self.verts[self.loops[self.faces[f].l_first].v].co;
        let mut vert_arr: Vec<VertId> = Vec::new();
        let mut verts_group_table: Vec<usize> = Vec::new();
        let mut vert_coords_backup: Vec<Float3> = Vec::new();
        for (g_index, g) in group_arr.iter().enumerate() {
            for &e in &g.edge_links {
                for v_iter in [self.edges[e].v1, self.edges[e].v2] {
                    if self.verts[v_iter].test(ISLAND_TAG) {
                        continue;
                    }
                    self.verts[v_iter].enable(ISLAND_TAG);
                    let co = self.verts[v_iter].co;
                    vert_coords_backup.push(co);
                    let co_2d = mul_v2_m3v3(&axis_mat, sub_v3(co, f_co_ref));
                    self.verts[v_iter].co = [co_2d[0], co_2d[1], 0.0];
                    self.verts[v_iter].set_index(vert_arr.len());
                    vert_arr.push(v_iter);
                    verts_group_table.push(g_index);
                }
            }
        }
        self.elem_index_dirty |= BM_VERT;

        // Edges in the projected plane.
        let mut bvhtree = BVHTree::<8>::new(edge_arr.len(), 1e-4, 8);
        for (i, &e) in edge_arr.iter().enumerate() {
            let (c1, c2) = (self.co_2d(self.edges[e].v1), self.co_2d(self.edges[e].v2));
            bvhtree.insert(i as i32, &[[c1[0], c1[1], 0.0], [c2[0], c2[1], 0.0]]);
        }
        bvhtree.balance();

        let mut edge_net_new: Vec<EdgeId> = edge_net_init.to_vec();
        let edge_net_init_len = edge_net_init.len();
        let mut vert_range = [0, group_arr.first().map_or(0, |g| g.vert_len)];
        for g_index in 1..group_arr.len() {
            let Some(g) = group_arr.get(g_index) else { break };
            vert_range[0] = vert_range[1];
            vert_range[1] += g.vert_len;
            let (has_prev_edge, v_min, v_max) = (g.has_prev_edge, g.min, g.max);
            for (v_origin, direction_sign) in [(v_min, false), (v_max, true)] {
                if !direction_sign && has_prev_edge {
                    continue;
                }
                let args = FindConnectionArgs {
                    bvhtree: &bvhtree,
                    edge_arr,
                    edge_arr_new: edge_net_new.get(edge_net_init_len..).unwrap_or_default(),
                    vert_range,
                };
                let index_other = self.face_split_edgenet_find_connection(&args, v_origin, direction_sign);
                let Some(&v_end) = usize::try_from(index_other).ok().and_then(|i| vert_arr.get(i)) else { continue };
                let totedge_prev = self.totedge();
                let e_new = self.edge_create(v_origin, v_end, None, NO_DOUBLE);
                let is_new = self.totedge() != totedge_prev;
                self.edges[e_new].set(EDGE_IS_NEW, is_new);
                edge_net_new.push(e_new);
                if direction_sign {
                    let g_index_other =
                        usize::try_from(index_other).ok().and_then(|i| verts_group_table.get(i)).copied();
                    if let Some(g_other) = g_index_other.and_then(|i| group_arr.get_mut(i)) {
                        g_other.has_prev_edge = true;
                    }
                }
            }
        }

        for (&v, &co) in vert_arr.iter().zip(&vert_coords_backup) {
            self.verts[v].co = co;
        }
        edge_net_new
    }
}
