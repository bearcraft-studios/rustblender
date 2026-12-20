// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/intern/bmesh_polygon.cc (v5.3.1), and the cost functions of
// tools/bmesh_beautify.cc.

//! The geometry of single faces: normals, centers, areas, tangents, triangles.

use crate::array::Array;
use crate::bmesh_class::{BM_ELEM_TAG, BM_FACE, BM_LOOP, BMesh, EdgeId, ElemId, FaceId, LoopId, VertId};
use crate::bmesh_core::NOP;
use crate::math_extra::{Float2, Float3, area_squared_tri_v3, mul_v2_m3v3};
use crate::sort::std_sort;
use blenlib::math_geom::{
    IsectSeg, add_newell_cross, axis_dominant_v3_to_m3, axis_dominant_v3_to_m3_negate, closest_to_line_segment_v3,
    is_poly_convex_v2, is_quad_flip_v3, isect_point_poly_v2, isect_seg_seg_v2, normal_quad_v3, normal_tri_v3,
    safe_acos_approx,
};
use blenlib::math_matrix::Float3x3;
use blenlib::math_vector::{
    add_v3, angle_normalized_v3v3, angle_signed_on_axis_v3v3_v3, angle_signed_v2v2, axis_sort_v3, cross_v3, dot_v3,
    is_zero, len_squared_v3, len_squared_v3v3, len_v3, len_v3v3, madd_v3_fl, mid, mid3, minmax, mul_v3_fl, negate_v3,
    normalize_v3, project_plane_normalized_v3, project_v3, sub_v3,
};
use blenlib::math_vector_types::normalize;
use blenlib::polyfill::polyfill_calc;
use blenlib::polyfill_beautify::{edge_calc_rotate_beauty_area, polyfill_beautify};

/// `MOD_TRIANGULATE_QUAD_*`: where a quad is split.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum QuadMethod {
    #[default]
    Beauty = 0,
    Fixed = 1,
    Alternate = 2,
    ShortEdge = 3,
    LongEdge = 4,
}

/// `MOD_TRIANGULATE_NGON_*`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum NgonMethod {
    #[default]
    Beauty = 0,
    EarClip = 1,
}

/// What [`BMesh::face_triangulate`] made.
#[derive(Clone, Debug, Default)]
pub struct Triangulated {
    pub faces_new: Vec<FaceId>,
    pub edges_new: Vec<EdgeId>,
}

/// What makes [`BMesh::verts_calc_rotate_beauty`] refuse a turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BeautyFlag {
    /// `VERT_RESTRICT_TAG`: only between a tagged and an untagged vertex.
    pub restrict_tag: bool,
    /// `EDGE_RESTRICT_DEGENERATE`.
    pub restrict_degenerate: bool,
}

/// `angle_signed_v2v2_pos`.
fn angle_signed_v2v2_pos(v1: Float2, v2: Float2) -> f32 {
    let angle = angle_signed_v2v2(v1, v2);
    if angle < 0.0 { (f64::from(angle) + std::f64::consts::PI * 2.0) as f32 } else { angle }
}

/// Newell's method over points, from the last one on.
fn newell(points: impl Iterator<Item = Float3>, last: Float3) -> (Float3, f32) {
    let (mut n, mut prev) = ([0.0; 3], last);
    for curr in points {
        add_newell_cross(&mut n, prev, curr);
        prev = curr;
    }
    normalize_v3(n)
}

/// `BM_face_calc_normal` for corners given in order.
pub(crate) fn calc_normal(len: usize, mut cos: impl Iterator<Item = Float3>, last: Float3) -> Float3 {
    if !(3..=4).contains(&len) {
        return newell(cos, last).0;
    }
    let mut co = || cos.next().unwrap_or_default();
    let (a, b, c) = (co(), co(), co());
    if len == 4 { normal_quad_v3(a, b, c, co()) } else { normal_tri_v3(a, b, c) }
}

/// `bm_vert_tri_find_unique_edge`: where the edge of a triangle starts that differs most from the
/// others.
fn vert_tri_find_unique_edge(cos: [Float3; 3]) -> usize {
    let dif = |prev: Float3, curr: Float3, next: Float3| {
        let proj_dir = sub_v3(mid(prev, next), curr);
        len_squared_v3v3(project_v3(prev, proj_dir), project_v3(next, proj_dir))
    };
    let [a, b, c] = cos;
    axis_sort_v3([dif(b, c, a), dif(c, a, b), dif(a, b, c)])[0]
}

/// A corner of a triangle and those after it.
fn tri_from(cos: [Float3; 3], index: usize) -> [Float3; 3] {
    let [a, b, c] = cos;
    match index {
        0 => [a, b, c],
        1 => [b, c, a],
        _ => [c, a, b],
    }
}

/// The second tangent of a pair: the edge vector further from the first one.
fn tangent_other(tangent_a: Float3, vec_prev: Float3, vec_next: Float3) -> Float3 {
    let (prev, next) = (cross_v3(tangent_a, vec_prev), cross_v3(tangent_a, vec_next));
    normalize_v3(if len_squared_v3(next) > len_squared_v3(prev) { vec_next } else { vec_prev }).0
}

impl BMesh {
    /// The positions of a face's corners.
    pub(crate) fn face_cos(&self, f: FaceId) -> impl Iterator<Item = Float3> + '_ {
        self.verts_of_face(f).map(|v| self.verts[v].co)
    }

    /// The positions of the first corners of a face.
    fn face_cos_n<const N: usize>(&self, f: FaceId) -> [Float3; N] {
        let mut cos = self.face_cos(f);
        std::array::from_fn(|_| cos.next().unwrap_or_default())
    }

    /// `BM_face_calc_tessellation`: the face's loops and its triangles, indices into them. With
    /// `use_fixed_quad` quads are always split between the first and third corner.
    #[must_use]
    pub fn face_calc_tessellation(&self, f: FaceId, use_fixed_quad: bool) -> (Vec<LoopId>, Vec<[u32; 3]>) {
        let loops: Vec<LoopId> = self.loops_of_face(f).collect();
        let mut tris = Vec::with_capacity(loops.len().saturating_sub(2));
        match loops.len() {
            3 => tris.push([0, 1, 2]),
            4 if use_fixed_quad => tris.extend([[0, 1, 2], [0, 2, 3]]),
            _ => {
                let axis_mat = axis_dominant_v3_to_m3_negate(self.faces[f].no);
                let projverts: Vec<Float2> = self.face_cos(f).map(|co| mul_v2_m3v3(&axis_mat, co)).collect();
                polyfill_calc(&projverts, 1, &mut tris);
            }
        }
        (loops, tris)
    }

    /// `BM_face_calc_point_in_face`: the middle of the face's largest triangle.
    #[must_use]
    pub fn face_calc_point_in_face(&self, f: FaceId) -> Float3 {
        let l = self.faces[f].l_first;
        let mut best = [l, self.loops[l].next, self.loops[l].prev];
        if self.faces[f].len != 3 {
            let (loops, tris) = self.face_calc_tessellation(f, false);
            let mut area_best = -1.0;
            for tri in tris {
                let tri = tri.map(|i| loops.get(i as usize).copied().unwrap_or_default());
                let [p1, p2, p3] = tri.map(|l| self.loop_co(l));
                let area = area_squared_tri_v3(p1, p2, p3);
                if area > area_best {
                    (best, area_best) = (tri, area);
                }
            }
        }
        let [p1, p2, p3] = best.map(|l| self.loop_co(l));
        mid3(p1, p2, p3)
    }

    /// `BM_face_calc_area`.
    #[must_use]
    pub fn face_calc_area(&self, f: FaceId) -> f32 {
        let mut n = [0.0; 3];
        for l in self.loops_of_face(f) {
            add_newell_cross(&mut n, self.loop_co(l), self.loop_co(self.loops[l].next));
        }
        len_v3(n) * 0.5
    }

    /// `BM_face_calc_area_with_mat3`.
    #[must_use]
    pub fn face_calc_area_with_mat3(&self, f: FaceId, mat3: &Float3x3) -> f32 {
        let mut n = [0.0; 3];
        for l in self.loops_of_face(f) {
            add_newell_cross(&mut n, mat3.mul_v3(self.loop_co(l)), mat3.mul_v3(self.loop_co(self.loops[l].next)));
        }
        len_v3(n) * 0.5
    }

    /// `BM_face_calc_area_uv_signed`: `uv` is the index of a UV map's layer.
    #[must_use]
    pub fn face_calc_area_uv_signed(&self, f: FaceId, uv: usize) -> f32 {
        let at = |l: LoopId| self.ldata.get_float2(uv, l.slot());
        let cross = self.loops_of_face(f).fold(0.0f32, |cross, l| {
            let (luv, luv_next) = (at(l), at(self.loops[l].next));
            cross + (luv_next[0] - luv[0]) * (luv_next[1] + luv[1])
        });
        cross * 0.5
    }

    /// `BM_face_calc_perimeter`.
    #[must_use]
    pub fn face_calc_perimeter(&self, f: FaceId) -> f32 {
        self.loops_of_face(f).fold(0.0, |sum, l| sum + len_v3v3(self.loop_co(l), self.loop_co(self.loops[l].next)))
    }

    /// `BM_face_calc_tangent_from_edge`: along the longest edge.
    #[must_use]
    pub fn face_calc_tangent_from_edge(&self, f: FaceId) -> Float3 {
        let l = self.face_find_longest_loop(f);
        normalize_v3(sub_v3(self.loop_co(l), self.loop_co(self.loops[l].next))).0
    }

    /// The two middle axes of a quad.
    fn quad_axes(&self, f: FaceId) -> (Float3, Float3) {
        let [v0, v1, v2, v3] = self.face_cos_n(f);
        (add_v3(sub_v3(v3, v2), sub_v3(v0, v1)), add_v3(sub_v3(v0, v3), sub_v3(v1, v2)))
    }

    /// `bm_face_calc_tangent_pair_from_quad_edge_pair`.
    fn face_calc_tangent_pair_from_quad_edge_pair(&self, f: FaceId) -> (Float3, Float3) {
        let (a, b) = self.quad_axes(f);
        let ((a, len_a), (b, len_b)) = (normalize_v3(a), normalize_v3(b));
        if len_a < len_b { (b, a) } else { (a, b) }
    }

    /// `BM_face_calc_tangent_pair_from_edge`.
    #[must_use]
    pub fn face_calc_tangent_pair_from_edge(&self, f: FaceId) -> (Float3, Float3) {
        let l = self.loops[self.face_find_longest_loop(f)];
        let (co, next) = (self.verts[l.v].co, self.loop_co(l.next));
        let tangent_a = normalize_v3(sub_v3(co, next)).0;
        let vec_prev = sub_v3(self.loop_co(l.prev), co);
        let vec_next = sub_v3(next, self.loop_co(self.loops[l.next].next));
        (tangent_a, tangent_other(tangent_a, vec_prev, vec_next))
    }

    /// `BM_face_calc_tangent_from_edge_pair`: along the two longest edges that aren't neighbours.
    #[must_use]
    pub fn face_calc_tangent_from_edge_pair(&self, f: FaceId) -> Float3 {
        match self.faces[f].len {
            3 => {
                let cos = self.face_cos_n(f);
                let [a, b, other] = tri_from(cos, vert_tri_find_unique_edge(cos));
                normalize_v3(sub_v3(other, mid(a, b))).0
            }
            4 => self.face_calc_tangent_pair_from_quad_edge_pair(f).0,
            _ => {
                let l_long = self.face_find_longest_loop(f);
                let long = self.loops[l_long];
                let (mut other, mut len_max_sq) = (LoopId::NONE, 0.0);
                let mut l = self.loops[long.prev].prev;
                loop {
                    let len_sq = len_squared_v3v3(self.loop_co(l), self.loop_co(self.loops[l].next));
                    if len_sq >= len_max_sq {
                        (other, len_max_sq) = (l, len_sq);
                    }
                    l = self.loops[l].prev;
                    if l == long.next {
                        break;
                    }
                }
                let vec_a = sub_v3(self.loop_co(long.next), self.loop_co(l_long));
                if other.is_none() {
                    return normalize_v3(vec_a).0;
                }
                let vec_b = sub_v3(self.loop_co(other), self.loop_co(self.loops[other].next));
                let (tangent, len) = normalize_v3(add_v3(vec_a, vec_b));
                if len == 0.0 { normalize_v3(vec_a).0 } else { tangent }
            }
        }
    }

    /// `BM_face_calc_tangent_from_edge_diagonal`: from a corner to the furthest edge.
    #[must_use]
    pub fn face_calc_tangent_from_edge_diagonal(&self, f: FaceId) -> Float3 {
        let (mut tangent, mut dist_max_sq) = ([0.0; 3], 0.0);
        for l in self.loops_of_face(f) {
            let (co, last) = (self.loop_co(l), self.loops[l].prev);
            let mut other = self.loops[l].next;
            loop {
                let next = self.loops[other].next;
                let vec = sub_v3(co, closest_to_line_segment_v3(co, self.loop_co(other), self.loop_co(next)).0);
                let dist_sq = len_squared_v3(vec);
                if dist_sq > dist_max_sq {
                    (tangent, dist_max_sq) = (vec, dist_sq);
                }
                other = next;
                if other == last {
                    break;
                }
            }
        }
        normalize_v3(tangent).0
    }

    /// `BM_face_calc_tangent_from_vert_diagonal`: between the corners furthest apart.
    #[must_use]
    pub fn face_calc_tangent_from_vert_diagonal(&self, f: FaceId) -> Float3 {
        let (mut tangent, mut dist_max_sq) = ([0.0; 3], 0.0);
        for l in self.loops_of_face(f) {
            for other in self.loops_from(l).skip(1) {
                let vec = sub_v3(self.loop_co(l), self.loop_co(other));
                let dist_sq = len_squared_v3(vec);
                if dist_sq > dist_max_sq {
                    (tangent, dist_max_sq) = (vec, dist_sq);
                }
            }
        }
        normalize_v3(tangent).0
    }

    /// `BM_face_calc_tangent_auto`: an axis in the face that suits its shape.
    #[must_use]
    pub fn face_calc_tangent_auto(&self, f: FaceId) -> Float3 {
        match self.faces[f].len {
            3 => {
                let cos = self.face_cos_n(f);
                let [a, b, _] = tri_from(cos, vert_tri_find_unique_edge(cos));
                normalize_v3(sub_v3(a, b)).0
            }
            4 => {
                let (a, b) = self.quad_axes(f);
                normalize_v3(if len_squared_v3(a) < len_squared_v3(b) { b } else { a }).0
            }
            _ => self.face_calc_tangent_from_edge(f),
        }
    }

    /// `BM_face_calc_tangent_pair_auto`: two axes in the face.
    #[must_use]
    pub fn face_calc_tangent_pair_auto(&self, f: FaceId) -> (Float3, Float3) {
        match self.faces[f].len {
            3 => {
                let cos = self.face_cos_n(f);
                let [co, next, prev] = tri_from(cos, vert_tri_find_unique_edge(cos));
                let tangent_a = normalize_v3(sub_v3(co, next)).0;
                (tangent_a, tangent_other(tangent_a, sub_v3(prev, co), sub_v3(next, prev)))
            }
            4 => self.face_calc_tangent_pair_from_quad_edge_pair(f),
            _ => self.face_calc_tangent_pair_from_edge(f),
        }
    }

    /// `BM_face_calc_bounds_expand`.
    pub fn face_calc_bounds_expand(&self, f: FaceId, min: &mut Float3, max: &mut Float3) {
        for co in self.face_cos(f) {
            minmax(min, max, co);
        }
    }

    /// `BM_face_calc_center_bounds`: the middle of the face's box.
    #[must_use]
    pub fn face_calc_center_bounds(&self, f: FaceId) -> Float3 {
        // `INIT_MINMAX`.
        let (mut min, mut max) = ([1.0e30; 3], [-1.0e30; 3]);
        self.face_calc_bounds_expand(f, &mut min, &mut max);
        mid(min, max)
    }

    /// `BM_face_calc_center_median`: the mean of the face's corners.
    #[must_use]
    pub fn face_calc_center_median(&self, f: FaceId) -> Float3 {
        mul_v3_fl(self.face_cos(f).fold([0.0; 3], add_v3), 1.0 / self.faces[f].len as f32)
    }

    /// `BM_face_calc_center_median_weighted`: corners count by the lengths of their edges.
    #[must_use]
    pub fn face_calc_center_median_weighted(&self, f: FaceId) -> Float3 {
        let (mut cent, mut totw) = ([0.0; 3], 0.0f32);
        let first = self.loops[self.faces[f].l_first];
        let mut w_prev = self.edge_calc_length(self.loops[first.prev].e);
        for l in self.loops_of_face(f) {
            let w_curr = self.edge_calc_length(self.loops[l].e);
            let w = w_curr + w_prev;
            cent = madd_v3_fl(cent, self.loop_co(l), w);
            totw += w;
            w_prev = w_curr;
        }
        if totw == 0.0 { cent } else { mul_v3_fl(cent, 1.0 / totw) }
    }

    /// `BM_edge_normals_update`.
    pub fn edge_normals_update(&mut self, e: EdgeId) {
        let faces: Vec<FaceId> = self.faces_of_edge(e).collect();
        faces.into_iter().for_each(|f| self.face_normal_update(f));
        self.verts_of_edge(e).into_iter().for_each(|v| self.vert_normal_update(v));
    }

    /// `bm_loop_normal_accum`: adds a corner's normal weighted by its angle.
    fn loop_normal_accum(&self, l: LoopId, no: Float3) -> Float3 {
        let (this, co) = (self.loops[l], self.loop_co(l));
        let vec1 = normalize_v3(sub_v3(co, self.loop_co(this.prev))).0;
        let vec2 = normalize_v3(sub_v3(self.loop_co(this.next), co)).0;
        madd_v3_fl(no, self.faces[this.f].no, safe_acos_approx(-dot_v3(vec1, vec2)))
    }

    /// `BM_vert_calc_normal`, for the faces that pass `test` (`BM_vert_calc_normal_ex`); `None` without
    /// any.
    pub fn vert_calc_normal_ex(&self, v: VertId, test: impl Fn(FaceId) -> bool) -> Option<Float3> {
        let (mut no, mut any) = ([0.0; 3], false);
        for l in self.edges_of_vert(v).flat_map(|e| self.loops_of_edge(e)) {
            if self.loops[l].v == v && test(self.loops[l].f) {
                no = self.loop_normal_accum(l, no);
                any = true;
            }
        }
        any.then(|| normalize_v3(no).0)
    }

    /// `BM_vert_normal_update_all`: with the normals of its faces.
    pub fn vert_normal_update_all(&mut self, v: VertId) {
        let faces: Vec<FaceId> = self.faces_of_vert(v).collect();
        faces.into_iter().for_each(|f| self.face_normal_update(f));
        self.vert_normal_update(v);
    }

    /// `BM_vert_normal_update`.
    pub fn vert_normal_update(&mut self, v: VertId) {
        self.verts[v].no = self.vert_calc_normal_ex(v, |_| true).unwrap_or_default();
    }

    /// `BM_face_calc_normal`.
    #[must_use]
    pub fn face_calc_normal(&self, f: FaceId) -> Float3 {
        let last = self.loop_co(self.loops[self.faces[f].l_first].prev);
        calc_normal(self.faces[f].len, self.face_cos(f), last)
    }

    /// `BM_face_calc_normal_vcos`: with the vertices elsewhere, by their index.
    pub fn face_calc_normal_vcos(&self, f: FaceId, co: impl Fn(usize) -> Float3) -> Float3 {
        let at = |v: VertId| co(self.verts[v].uindex());
        let last = at(self.loops[self.loops[self.faces[f].l_first].prev].v);
        calc_normal(self.faces[f].len, self.verts_of_face(f).map(at), last)
    }

    /// `BM_face_normal_update`.
    pub fn face_normal_update(&mut self, f: FaceId) {
        self.faces[f].no = self.face_calc_normal(f);
    }

    /// `BM_verts_calc_normal_from_cloud_ex`: the normal of the plane some vertices lie in, their middle,
    /// and which one is furthest from it.
    #[must_use]
    pub fn verts_calc_normal_from_cloud_ex(&self, verts: &[VertId]) -> (Float3, Float3, usize) {
        let cos: Array<Float3> = verts.iter().map(|&v| self.verts[v].co).collect();
        if cos.is_empty() {
            return ([0.0; 3], [0.0; 3], 0);
        }
        let len_inv = 1.0 / cos.len() as f32;
        let center = cos.iter().fold([0.0; 3], |c, &co| madd_v3_fl(c, co, len_inv));

        // The furthest by some measure; as in the original, not a number counts as further.
        let furthest = |measure: &dyn Fn(Float3) -> f32, skip: Option<usize>| {
            let (mut best, mut max) = (None, -1.0f32);
            for (i, &co) in cos.iter().enumerate().filter(|x| skip != Some(x.0)) {
                let dist = measure(co);
                if dist > max || dist.is_nan() || max.is_nan() {
                    (best, max) = (Some(i), dist);
                }
            }
            best
        };
        let a = furthest(&|co| len_squared_v3v3(co, center), None).unwrap_or(0);
        let co_a = cos[a];
        let dir_a = normalize_v3(sub_v3(co_a, center)).0;
        // The furthest at a right angle to that.
        let dir_at = |co: Float3, no: Float3| project_plane_normalized_v3(sub_v3(co, center), no);
        let Some(b) = furthest(&|co| len_squared_v3(dir_at(co, dir_a)), Some(a)) else {
            return ([0.0; 3], center, a);
        };
        let co_b = cos[b];
        if cos.len() <= 3 {
            return (normal_tri_v3(center, co_a, co_b), center, a);
        }

        let dir_b = normalize_v3(dir_at(co_b, dir_a)).0;
        let opposite = |dir: Float3, skip: usize| {
            let (mut best, mut min) = (None, f32::MAX);
            for (_, &co) in cos.iter().enumerate().filter(|x| x.0 != skip) {
                let dot = dot_v3(dir, co);
                if dot < min || best.is_none() {
                    (best, min) = (Some(co), dot);
                }
            }
            best.unwrap_or_default()
        };
        let normal = normal_quad_v3(co_a, co_b, opposite(dir_a, a), opposite(dir_b, b));
        if is_zero(normal) {
            return (normal, center, a);
        }
        // Again from all of them, sorted around the middle.
        let mut order: Vec<(f32, Float3)> = cos
            .iter()
            .map(|&co| {
                let angle = angle_signed_on_axis_v3v3_v3(dir_a, sub_v3(co, center), normal);
                (if angle.is_finite() { angle } else { 0.0 }, co)
            })
            .collect();
        std_sort(&mut order, |a, b| a.0 > b.0);
        let last = order.last().map_or([0.0; 3], |o| o.1);
        let (refined, len) = newell(order.iter().map(|o| o.1), last);
        if len == 0.0 {
            return (normal, center, a);
        }
        (refined, center, furthest(&|co| len_squared_v3(dir_at(co, refined)), None).unwrap_or(a))
    }

    /// `BM_verts_calc_normal_from_cloud`.
    #[must_use]
    pub fn verts_calc_normal_from_cloud(&self, verts: &[VertId]) -> Float3 {
        self.verts_calc_normal_from_cloud_ex(verts).0
    }

    /// `BM_face_calc_normal_subset`: the normal of the part of a face from one loop to another, and its
    /// length before it was made a unit vector.
    #[must_use]
    pub fn face_calc_normal_subset(&self, l_first: LoopId, l_last: LoopId) -> (Float3, f32) {
        let term = self.loops[l_last].next;
        let loops = std::iter::once(l_first).chain(self.loops_from(l_first).skip(1).take_while(|&l| l != term));
        newell(loops.map(|l| self.loop_co(l)), self.loop_co(l_last))
    }

    /// `BM_face_normal_flip`: turns a face round.
    pub fn face_normal_flip(&mut self, f: FaceId) {
        self.face_normal_flip_ex(f, true);
    }

    /// `BM_face_normal_flip_ex`.
    pub fn face_normal_flip_ex(&mut self, f: FaceId, flip_multires: bool) {
        self.kernel_loop_reverse(f, flip_multires);
        self.faces[f].no = negate_v3(self.faces[f].no);
    }

    /// `BM_face_point_inside_test`.
    #[must_use]
    pub fn face_point_inside_test(&self, f: FaceId, co: Float3) -> bool {
        let axis_mat = axis_dominant_v3_to_m3(self.faces[f].no);
        let projverts: Vec<Float2> = self.face_cos(f).map(|co| mul_v2_m3v3(&axis_mat, co)).collect();
        isect_point_poly_v2(mul_v2_m3v3(&axis_mat, co), &projverts)
    }

    /// The loops and triangles [`Self::face_triangulate`] makes.
    fn face_triangulate_calc(
        &self,
        f: FaceId,
        quad_method: QuadMethod,
        ngon_method: NgonMethod,
    ) -> (Array<LoopId>, Vec<[u32; 3]>) {
        if self.faces[f].len != 4 {
            let axis_mat = axis_dominant_v3_to_m3_negate(self.faces[f].no);
            let loops: Array<LoopId> = self.loops_of_face(f).collect();
            let projverts: Vec<Float2> = loops.iter().map(|&l| mul_v2_m3v3(&axis_mat, self.loop_co(l))).collect();
            let mut tris = Vec::new();
            polyfill_calc(&projverts, 1, &mut tris);
            if ngon_method == NgonMethod::Beauty {
                polyfill_beautify(&projverts, &mut tris);
            }
            return (loops, tris);
        }
        let l_first = self.faces[f].l_first;
        let first = self.loops[l_first];
        let (l_v1, l_v2) = match quad_method {
            QuadMethod::Fixed => (l_first, self.loops[first.next].next),
            QuadMethod::Alternate => (first.next, first.prev),
            QuadMethod::ShortEdge | QuadMethod::LongEdge | QuadMethod::Beauty => {
                let [l1, l2, l3, l4] = [first.next, self.loops[first.next].next, first.prev, l_first];
                let [co1, co2, co3, co4] = [l1, l2, l3, l4].map(|l| self.loop_co(l));
                let (d1, d2) = (len_squared_v3v3(co4, co2), len_squared_v3v3(co1, co3));
                let split_24 = match quad_method {
                    QuadMethod::ShortEdge => d2 - d1 > 0.0,
                    QuadMethod::LongEdge => d2 - d1 < 0.0,
                    _ => match is_quad_flip_v3(co1, co2, co3, co4) {
                        flip if flip & 1 != 0 => true,
                        flip if flip & 2 != 0 => false,
                        _ => {
                            let [v1, v2, v3, v4] = [l1, l2, l3, l4].map(|l| self.loops[l].v);
                            self.verts_calc_rotate_beauty(v1, v2, v3, v4, BeautyFlag::default(), 0) > 0.0
                        }
                    },
                };
                if split_24 { (l4, l2) } else { (l1, l3) }
            }
        };
        let loops = [l_v1, self.loops[l_v1].next, l_v2, self.loops[l_v2].next];
        (loops.into_iter().collect(), vec![[0, 1, 2], [0, 2, 3]])
    }

    /// `BM_face_triangulate`: splits a face into triangles; the face itself becomes the last one. New
    /// faces that cover an existing one are added to `faces_double`. With `use_tag` new faces and edges
    /// get `BM_ELEM_TAG`.
    pub fn face_triangulate(
        &mut self,
        f: FaceId,
        quad_method: QuadMethod,
        ngon_method: NgonMethod,
        use_tag: bool,
        faces_double: &mut Vec<FaceId>,
    ) -> Triangulated {
        let (loops, tris) = self.face_triangulate_calc(f, quad_method, ngon_method);
        let mut out = Triangulated::default();
        let last_tri = tris.len().saturating_sub(1);
        let mut f_new = FaceId::NONE;
        for (i, tri) in tris.into_iter().enumerate() {
            let ltri = tri.map(|i| loops[i as usize]);
            f_new = self.face_create_quad_tri(&ltri.map(|l| self.loops[l].v), Some(f), NOP);
            let l_new = self.faces[f_new].l_first;
            let (next, prev) = (self.loops[l_new].next, self.loops[l_new].prev);

            let double = self.loops_of_loop(l_new).any(|l| {
                self.faces[self.loops[l].f].len == 3 && self.loops[self.loops[l].prev].v == self.loops[prev].v
            });
            if double {
                faces_double.push(if i == last_tri { f } else { f_new });
            }
            for (from, to) in ltri.into_iter().zip([l_new, next, prev]) {
                self.loop_attrs_copy(from, to);
            }
            if i != last_tri {
                if use_tag {
                    self.faces[f_new].enable(BM_ELEM_TAG);
                }
                out.faces_new.push(f_new);
            }
            for l in [l_new, next, prev] {
                if self.loops[l].radial_next == l {
                    let e = self.loops[l].e;
                    if use_tag {
                        self.edges[e].enable(BM_ELEM_TAG);
                    }
                    out.edges_new.push(e);
                }
            }
        }
        if f_new.is_some() {
            // The old face keeps its place: it takes the last triangle's loops.
            self.face_swap_data(f, f_new);
            self.face_kill(f_new);
        }
        self.elem_index_dirty |= BM_FACE;
        out
    }

    /// `BM_face_splits_check_legal`: of splits between pairs of loops of a face, whether each stays
    /// inside the face and doesn't cross another.
    pub fn face_splits_check_legal(&mut self, f: FaceId, splits: &[(LoopId, LoopId)]) -> Vec<bool> {
        let axis_mat = axis_dominant_v3_to_m3(self.faces[f].no);
        let mut projverts: Array<Float2> = self.face_cos(f).map(|co| mul_v2_m3v3(&axis_mat, co)).collect();
        let mut legal = vec![true; splits.len()];
        if is_poly_convex_v2(projverts.as_slice()) {
            return legal;
        }
        let len = projverts.len();
        // Around the origin, for precision.
        let sum = projverts.iter().fold([0.0f32; 2], |c, p| [c[0] + p[0], c[1] + p[1]]);
        let center = sum.map(|x| x * (1.0 / len as f32));
        for p in projverts.iter_mut() {
            *p = [p[0] - center[0], p[1] - center[1]];
        }
        let loops: Vec<LoopId> = self.loops_of_face(f).collect();
        for (i, l) in loops.into_iter().enumerate() {
            self.loops[l].set_index(i);
        }
        self.elem_index_dirty |= BM_LOOP;
        let at = |l: LoopId| self.loops[l].uindex();
        let pairs: Vec<[usize; 2]> = splits.iter().map(|&(a, b)| [at(a), at(b)]).collect();

        // Splits that leave their corner on the outside.
        let wrap = |i: usize, step: usize| (i + step) % len;
        for (ok, &[a, b]) in legal.iter_mut().zip(&pairs) {
            if projverts[a] == projverts[b] {
                continue;
            }
            let sub = |a: Float2, b: Float2| [a[0] - b[0], a[1] - b[1]];
            let pair_dir = normalize(sub(projverts[b], projverts[a]));
            for (side, corner) in [a, b].into_iter().enumerate() {
                let co = projverts[corner];
                // The direction to the nearest corner in another place.
                let beside = |step: usize| {
                    let (mut i, mut limit) = (wrap(corner, step), len.saturating_sub(3));
                    while projverts[i] == co && limit > 0 {
                        limit -= 1;
                        i = wrap(i, step);
                    }
                    normalize(sub(projverts[i], co))
                };
                let (dir_prev, dir_next) = (beside(len - 1), beside(1));
                let dir_other = if side == 0 { pair_dir } else { pair_dir.map(|x| -x) };
                if angle_signed_v2v2_pos(dir_prev, dir_other) > angle_signed_v2v2_pos(dir_prev, dir_next) {
                    *ok = false;
                    break;
                }
            }
        }
        let share = |a: [usize; 2], b: [usize; 2]| b.contains(&a[0]) || b.contains(&a[1]);
        let cross = |a: [usize; 2], b: [usize; 2]| {
            let seg = isect_seg_seg_v2(projverts[a[0]], projverts[a[1]], projverts[b[0]], projverts[b[1]]);
            matches!(seg, IsectSeg::Cross)
        };
        // Splits that cross the outline, then those that cross one after them.
        for i in 0..len {
            let edge = [wrap(i, len - 1), i];
            for (ok, &pair) in legal.iter_mut().zip(&pairs) {
                if *ok && !share(edge, pair) && cross(edge, pair) {
                    *ok = false;
                }
            }
        }
        for (i, &a) in pairs.iter().enumerate() {
            let crosses = legal.get(i) == Some(&true)
                && pairs.iter().zip(&legal).skip(i + 1).any(|(&b, &ok)| ok && !share(a, b) && cross(a, b));
            if crosses && let Some(ok) = legal.get_mut(i) {
                *ok = false;
            }
        }
        legal
    }

    /// `BM_face_splits_check_optimal`: whether each split is in the face that folds least by it.
    #[must_use]
    pub fn face_splits_check_optimal(&self, f: FaceId, splits: &[(LoopId, LoopId)]) -> Vec<bool> {
        splits
            .iter()
            .map(|&(a, b)| {
                let best = self.vert_pair_share_face_by_angle(self.loops[a].v, self.loops[b].v, false);
                best.is_some_and(|(l, _)| self.loops[l].f == f)
            })
            .collect()
    }

    /// `BM_verts_calc_rotate_beauty`: how much an edge between the second and fourth vertex of two
    /// triangles is worse than one between the first and third; negative when that is better. `method`
    /// 0 goes by area, others by angle.
    #[must_use]
    pub fn verts_calc_rotate_beauty(
        &self,
        v1: VertId,
        v2: VertId,
        v3: VertId,
        v4: VertId,
        flag: BeautyFlag,
        method: i32,
    ) -> f32 {
        let same_tag = || self.verts[v1].test(BM_ELEM_TAG) == self.verts[v3].test(BM_ELEM_TAG);
        if (flag.restrict_tag && same_tag()) || v1 == v3 {
            return f32::MAX;
        }
        let [co1, co2, co3, co4] = [v1, v2, v3, v4].map(|v| self.verts[v].co);
        if method == 0 {
            return edge_calc_rotate_beauty_area(co1, co2, co3, co4, flag.restrict_degenerate);
        }
        let (no_a, no_b) = (normal_tri_v3(co1, co2, co3), normal_tri_v3(co1, co3, co4));
        if is_zero(no_a) || is_zero(no_b) {
            return f32::MAX;
        }
        let angle_24 = angle_normalized_v3v3(normal_tri_v3(co2, co3, co4), normal_tri_v3(co2, co4, co1));
        angle_normalized_v3v3(no_a, no_b) - angle_24
    }
}
