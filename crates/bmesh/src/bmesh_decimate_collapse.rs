// SPDX-FileCopyrightText: 2012 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/tools/bmesh_decimate_collapse.cc (v5.3.1).

//! Makes a mesh simpler by collapsing edges, those that change its shape least first.

use crate::array::Array;
use crate::bmesh_class::{
    BM_ALL, BM_EDGE, BM_ELEM_TAG, BM_FACE, BM_LOOP, BMesh, EdgeId, ElemId, FaceId, LoopId, VertId,
};
use crate::bmesh_iterators::{Cursor, LoopsOfVert};
use crate::bmesh_polygon::{NgonMethod, QuadMethod};
use crate::customdata::CustomData;
use crate::math_extra::Float3;
use blenlib::heap::Heap;
use blenlib::kdtree::KDTree;
use blenlib::math_base::interpf;
use blenlib::math_geom::{is_quad_convex_v3, line_point_factor_v3};
use blenlib::math_vector::{
    compare, cross_v3, dot_v3, interp_v3, len_squared_v3, len_squared_v3v3, len_v3v3, mid, normalize_v3, sub_v3,
};
use blenlib::quadric::Quadric;

/// Below this the shape says nothing: the length of the edge decides.
const TOPOLOGY_FALLBACK_EPS: f32 = 1e-12;
/// How much more the border counts than the faces.
const BOUNDARY_PRESERVE_WEIGHT: f64 = 100.0;
const OPTIMIZE_EPS: f64 = 1e-8;
/// For edges that can't be collapsed now, but perhaps after others were.
const COST_INVALID: f32 = f32::MAX;

/// The settings of [`BMesh::decimate_collapse`].
#[derive(Clone, Debug, Default)]
pub struct CollapseParams {
    /// How much of the faces is left, 0 to 1.
    pub factor: f32,
    /// For each vertex, by its index: 0 is never collapsed, 1 first.
    pub vweights: Option<Vec<f32>>,
    pub vweight_factor: f32,
    /// Leaves the triangles that other faces are split into.
    pub do_triangulate: bool,
    /// Keeps both sides of an axis alike.
    pub symmetry_axis: Option<usize>,
    pub symmetry_eps: f32,
}

struct Collapse<'a> {
    bm: &'a mut BMesh,
    /// Of every vertex, by its index.
    quadrics: Array<Quadric>,
    vweights: Option<Array<f32>>,
    vweight_factor: f32,
    /// The edges, with their index as the key.
    heap: Heap<EdgeId>,
    /// For each edge the one on the other side, or -1.
    symmetry_map: Option<Array<i32>>,
    do_vert: bool,
    do_edge: bool,
    do_loop: bool,
}

fn to_f64(v: Float3) -> [f64; 3] {
    v.map(f64::from)
}

fn dot_f64(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `bm_decim_build_quadrics`: the planes around every vertex.
fn build_quadrics(bm: &BMesh) -> Array<Quadric> {
    let mut quadrics: Array<Quadric> = Array::new(bm.totvert());
    for f in bm.faces.ids() {
        let no = to_f64(bm.faces[f].no);
        let center = bm.face_calc_center_median(f);
        let q = Quadric::from_plane([no[0], no[1], no[2], -dot_f64(no, to_f64(center))]);
        for v in bm.verts_of_face(f) {
            quadrics[bm.verts[v].uindex()] += q;
        }
    }
    // Planes across the faces at the border, so that it stays where it is.
    for e in bm.edges.ids().filter(|&e| bm.edge_is_boundary(e)) {
        let [v1, v2] = bm.verts_of_edge(e);
        let (co1, co2) = (bm.verts[v1].co, bm.verts[v2].co);
        let f = bm.loops[bm.edges[e].l].f;
        let plane = to_f64(cross_v3(sub_v3(co2, co1), bm.faces[f].no));
        // `normalize_v3_db`.
        let d = dot_f64(plane, plane);
        let len = if d > 1.0e-70 { d.sqrt() } else { 0.0 };
        if len > f64::from(f32::EPSILON) {
            let no = plane.map(|x| x * (1.0 / len));
            let center = to_f64(mid(co1, co2));
            let q = Quadric::from_plane([no[0], no[1], no[2], -dot_f64(no, center)]).scaled(BOUNDARY_PRESERVE_WEIGHT);
            quadrics[bm.verts[v1].uindex()] += q;
            quadrics[bm.verts[v2].uindex()] += q;
        }
    }
    quadrics
}

/// `bm_decim_triangulate_begin`: splits all faces into triangles; the corners at the cuts get the number
/// of their face, all others -1. How many cuts there are.
fn triangulate_begin(bm: &mut BMesh) -> usize {
    for l in bm.loops.iter_mut() {
        l.head.index = -1;
    }
    bm.elem_index_dirty |= BM_LOOP;
    let (mut cuts, mut faces_double, mut at) = (0, Vec::new(), 0);
    while let Some(f) = bm.faces.step(&mut at) {
        if bm.faces[f].len <= 3 {
            continue;
        }
        let f_index = bm.faces[f].index();
        let new = bm.face_triangulate(f, QuadMethod::Beauty, NgonMethod::Beauty, false, &mut faces_double);
        for &e in &new.edges_new {
            for l in bm.loops_of_edge(e).collect::<Vec<_>>() {
                bm.loops[l].head.index = f_index;
            }
        }
        for &f in &new.faces_new {
            bm.face_normal_update(f);
        }
        cuts += new.edges_new.len();
    }
    while let Some(f) = faces_double.pop() {
        bm.face_kill(f);
    }
    if cuts > 0 {
        bm.elem_index_ensure(BM_EDGE | BM_FACE);
    }
    cuts
}

/// `bm_decim_triangulate_end`: joins triangles again where a cut of the same face is left.
fn triangulate_end(bm: &mut BMesh) {
    let mut edges: Vec<EdgeId> = Vec::new();
    for e in bm.edges.ids() {
        let Some((l_a, l_b)) = bm.edge_loop_pair(e) else { continue };
        let (a, b) = (bm.loops[l_a], bm.loops[l_b]);
        if a.index() == -1 || a.index() != b.index() || a.v == b.v {
            continue;
        }
        // A pair on its own must give a convex quad.
        let can_merge = |l: LoopId| {
            let this = bm.loops[l];
            let other = bm.loops[this.radial_next];
            bm.loop_is_manifold(l) && this.v != other.v && this.index() == a.index() && other.index() == a.index()
        };
        let is_tri = |f: FaceId| bm.faces[f].len == 3;
        if is_tri(a.f) && is_tri(b.f) && ![a.next, a.prev, b.next, b.prev].into_iter().any(can_merge) {
            let edge = bm.edges[e];
            let across = |next: LoopId, prev: LoopId| {
                let v = bm.loops[next].v;
                if edge.has_vert(v) { bm.loops[prev].v } else { v }
            };
            let quad = [edge.v1, across(a.next, a.prev), edge.v2, across(b.next, b.prev)];
            let [co1, co2, co3, co4] = quad.map(|v| bm.verts[v].co);
            if !is_quad_convex_v3(co1, co2, co3, co4) {
                continue;
            }
        }
        edges.push(e);
    }
    for e in edges {
        let Some((l_a, l_b)) = bm.edge_loop_pair(e) else { continue };
        let mut f_double = None;
        let f_join = bm.faces_join(&[bm.loops[l_a].f, bm.loops[l_b].f], false, Some(&mut f_double));
        if let Some(f) = f_join.filter(|_| f_double.is_some()) {
            bm.face_kill(f);
        }
        if bm.edges[e].l.is_none() {
            bm.edge_kill(e);
        }
    }
}

/// `bm_edge_symmetry_map`.
fn edge_symmetry_map(bm: &BMesh, axis: usize, limit: f32) -> Array<i32> {
    let edges: Array<EdgeId> = bm.edges.ids().collect();
    let flip = |mut co: Float3| {
        if let Some(x) = co.get_mut(axis) {
            *x *= -1.0;
        }
        co
    };
    let ends = |e: EdgeId| bm.verts_of_edge(e).map(|v| bm.verts[v].co);
    let mut tree = KDTree::<3>::new(edges.len());
    for (i, &e) in edges.iter().enumerate() {
        let [co1, co2] = ends(e);
        tree.insert(i as i32, mid(co1, co2));
    }
    tree.balance();
    let mut map: Array<i32> = Array::filled(edges.len(), -1);
    let is_near = |a: Float3, b: Float3| len_squared_v3v3(a, b) <= limit * limit;
    for (i, &e) in edges.iter().enumerate() {
        if map[i] != -1 {
            continue;
        }
        let [co1, co2] = ends(e);
        let (v1, v2) = (flip(co1), flip(co2));
        let mut found = None;
        tree.range_search_cb(flip(mid(co1, co2)), limit, |index, _, _| {
            let other = usize::try_from(index).unwrap_or(0);
            let [o1, o2] = ends(edges[other]);
            let (o1, o2) = if dot_v3(sub_v3(o2, o1), sub_v3(v2, v1)) > 0.0 { (o1, o2) } else { (o2, o1) };
            if is_near(v1, o1) && is_near(v2, o2) {
                found = Some(other);
                return false;
            }
            true
        });
        if let Some(other) = found {
            map[i] = other as i32;
            map[other] = i as i32;
        }
    }
    map
}

fn is_manifold_or_boundary(bm: &BMesh, e: EdgeId) -> bool {
    bm.edges[e].l.opt().is_some_and(|l| bm.loops[bm.loops[l].radial_next].radial_next == l)
}

impl Collapse<'_> {
    fn index(&self, v: VertId) -> usize {
        self.bm.verts[v].uindex()
    }

    fn key(&self, e: EdgeId) -> u32 {
        self.bm.edges[e].uindex() as u32
    }

    /// `bm_decim_calc_target_co_db`: the place nearest to the planes of both vertices, or the middle.
    fn target_co(&self, e: EdgeId) -> [f64; 3] {
        let [v1, v2] = self.bm.verts_of_edge(e);
        let q = self.quadrics[self.index(v1)] + self.quadrics[self.index(v2)];
        q.optimize(OPTIMIZE_EPS).unwrap_or_else(|| {
            let (a, b) = (to_f64(self.bm.verts[v1].co), to_f64(self.bm.verts[v2].co));
            [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1]), 0.5 * (a[2] + b[2])]
        })
    }

    /// `bm_edge_collapse_is_degenerate_flip`: some face would turn over or lose its area.
    fn is_degenerate_flip(&self, e: EdgeId, co: Float3) -> bool {
        let bm = &*self.bm;
        bm.verts_of_edge(e).into_iter().flat_map(|v| bm.loops_of_vert(v)).any(|l| {
            let this = bm.loops[l];
            let prev = bm.loops[this.prev];
            if this.e == e || prev.e == e {
                return false;
            }
            let (co_prev, co_next) = (bm.verts[prev.v].co, bm.verts[bm.loops[this.next].v].co);
            let vec_other = sub_v3(co_prev, co_next);
            let cross_exist = cross_v3(vec_other, sub_v3(co_prev, bm.verts[this.v].co));
            let cross_optim = cross_v3(vec_other, sub_v3(co_prev, co));
            dot_v3(cross_exist, cross_optim) <= (len_squared_v3(cross_exist) + len_squared_v3(cross_optim)) * 0.01
        })
    }

    /// `bm_decim_build_edge_cost_single`: puts an edge into the queue by what collapsing it changes.
    fn build_edge_cost(&mut self, e: EdgeId) {
        let bm = &*self.bm;
        let key = self.key(e);
        let [v1, v2] = bm.verts_of_edge(e);
        let weights = self.vweights.as_ref().map(|w| (w[self.index(v1)], w[self.index(v2)]));
        let is_locked = weights.is_some_and(|w| w.0 == 0.0 || w.1 == 0.0);
        let is_usable = bm.edge_is_boundary(e) || bm.edge_is_manifold(e);
        if is_locked || !is_usable || bm.faces_of_edge(e).any(|f| bm.faces[f].len != 3) {
            self.heap.remove(key);
            return;
        }
        let co = self.target_co(e);
        let cost = self.quadrics[self.index(v1)].evaluate(co) + self.quadrics[self.index(v2)].evaluate(co);
        let mut cost = (cost as f32).abs();
        let (a, b) = (bm.verts[v1], bm.verts[v2]);
        if cost < TOPOLOGY_FALLBACK_EPS {
            // In a plane: short edges first.
            let dot = dot_v3(a.no, b.no).abs();
            if let Some(w) = weights {
                cost = dot / (-len_v3v3(a.co, b.co)).min(-f32::EPSILON) - cost;
                let weight = w.0 + w.1;
                if weight != 0.0 {
                    cost *= 1.0 + weight * self.vweight_factor;
                }
            } else {
                cost = dot / (-len_squared_v3v3(a.co, b.co)).min(-f32::EPSILON) - cost;
            }
        } else if let Some(w) = weights {
            let weight = 2.0 - (w.0 + w.1);
            if weight != 0.0 {
                cost += bm.edge_calc_length(e) * (weight * self.vweight_factor);
            }
        }
        self.heap.insert_or_update(key, cost, e);
    }

    /// `bm_decim_invalid_edge_cost_single`.
    fn invalidate(&mut self, e: EdgeId) {
        let key = self.key(e);
        self.heap.insert_or_update(key, COST_INVALID, e);
    }

    /// The vertices and faces of an edge, as `bm_edge_tag_enable` and its kin go through them.
    fn edge_tag_set(&mut self, e: EdgeId, value: bool) {
        for v in self.bm.verts_of_edge(e) {
            self.bm.verts[v].set(BM_ELEM_TAG, value);
        }
        for f in self.bm.faces_of_edge(e).take(2).collect::<Vec<_>>() {
            self.bm.faces[f].set(BM_ELEM_TAG, value);
        }
    }

    fn edge_tag_test(&self, e: EdgeId) -> bool {
        self.bm.verts_of_edge(e).iter().any(|&v| self.bm.verts[v].test(BM_ELEM_TAG))
            || self.bm.faces_of_edge(e).take(2).any(|f| self.bm.faces[f].test(BM_ELEM_TAG))
    }

    /// `bm_edge_collapse_is_degenerate_topology`: the two vertices have something in common besides the
    /// faces beside the edge.
    fn is_degenerate_topology(&mut self, e_first: EdgeId) -> bool {
        let [v1, v2] = self.bm.verts_of_edge(e_first);
        let around1: Vec<EdgeId> = self.bm.edges_of_vert(v1).collect();
        let around2: Vec<EdgeId> = self.bm.edges_of_vert(v2).collect();
        for &e in around1.iter().chain(&around2) {
            if !is_manifold_or_boundary(self.bm, e) {
                return true;
            }
            self.edge_tag_set(e, false);
        }
        for &e in &around1 {
            self.edge_tag_set(e, true);
        }
        for l in self.bm.loops_of_edge(e_first).collect::<Vec<_>>() {
            let this = self.bm.loops[l];
            self.bm.faces[this.f].disable(BM_ELEM_TAG);
            let next = self.bm.loops[this.next];
            for v in [this.v, next.v, self.bm.loops[next.next].v] {
                self.bm.verts[v].disable(BM_ELEM_TAG);
            }
        }
        around2.iter().any(|&e| self.edge_tag_test(e))
    }

    /// `bm_edge_collapse_loop_customdata`: gives the corners around both ends of an edge the data of the
    /// place between, as far as they had the same as the edge's face.
    fn collapse_loop_customdata(&mut self, l: LoopId, v_clear: VertId, fac: f32) {
        let this = self.bm.loops[l];
        let (l_clear, l_other) = if this.v == v_clear { (l, this.next) } else { (this.next, l) };
        let f_exit = self.bm.edge_is_manifold(this.e).then(|| self.bm.loops[this.radial_next].f);
        for (l_first, l_src, w) in [(l_clear, l_other, [fac, 1.0 - fac]), (l_other, l_clear, [1.0 - fac, fac])] {
            let mut e_prev = this.e;
            let mut l_iter = l_first;
            loop {
                match self.bm.vert_step_fan_loop(l_iter, &mut e_prev) {
                    Some(l) if l != l_first => l_iter = l,
                    _ => break,
                }
                if f_exit == Some(self.bm.loops[l_iter].f) {
                    break;
                }
                for i in 0..self.bm.ldata.layers.len() {
                    let ldata = &mut self.bm.ldata;
                    let is_same = ldata
                        .layers
                        .get(i)
                        .is_some_and(|l| l.data.has_math() && l.data.equals(l_first.slot(), l_iter.slot()));
                    if is_same {
                        ldata.interp_n(i, &[l_first.slot(), l_src.slot()], &w, l_iter.slot());
                    }
                }
            }
        }
    }

    /// `bm_edge_collapse`: merges `v_clear` into the other end. The indices of the edges that went with it;
    /// `None` if it can't be done.
    fn edge_collapse(&mut self, e_clear: EdgeId, v_clear: VertId, fac: f32) -> Option<Vec<usize>> {
        let v_other = self.bm.edges[e_clear].other_vert(v_clear);
        let loops: Vec<LoopId> = self.bm.loops_of_edge(e_clear).collect();
        if !self.bm.edge_is_manifold(e_clear) && !self.bm.edge_is_boundary(e_clear) {
            return None;
        }
        // Of each triangle the edge that goes and the one it becomes.
        let pairs: Vec<(EdgeId, EdgeId)> = loops
            .iter()
            .map(|&l| {
                let this = self.bm.loops[l];
                let (prev, next) = (self.bm.loops[this.prev].e, self.bm.loops[this.next].e);
                if self.bm.edges[prev].has_vert(v_clear) { (prev, next) } else { (next, prev) }
            })
            .collect();
        if let &[(a, a_to), (b, b_to)] = pairs.as_slice()
            && ([b, b_to].contains(&a) || [b, b_to].contains(&a_to))
        {
            return None;
        }
        let gone: Vec<usize> = pairs.iter().map(|p| self.bm.edges[p.0].uindex()).collect();
        if self.do_vert {
            self.bm.data_interp_from_verts(v_other, v_clear, v_other, fac);
        }
        if self.do_edge {
            for &(e, e_to) in &pairs {
                self.bm.data_interp_from_edges(e_to, e, e_to, fac);
            }
        }
        if self.do_loop {
            for &l in &loops {
                self.collapse_loop_customdata(l, v_clear, fac);
            }
        }
        self.bm.edge_kill(e_clear);
        let hflag = self.bm.verts[v_clear].head.hflag;
        self.bm.verts[v_other].head.hflag |= hflag;
        self.bm.vert_splice(v_other, v_clear);
        for &(e, e_to) in &pairs {
            let hflag = self.bm.edges[e].head.hflag;
            self.bm.edges[e_to].head.hflag |= hflag;
        }
        for &(e, e_to) in &pairs {
            self.bm.edge_splice(e_to, e);
        }
        if let Some(map) = &mut self.symmetry_map {
            for (&(_, e_to), &i) in pairs.iter().zip(&gone) {
                if let Ok(mirror) = usize::try_from(map[i]) {
                    map[mirror] = self.bm.edges[e_to].index();
                }
            }
        }
        Some(gone)
    }

    /// `bm_decim_edge_collapse`: collapses an edge and works out the cost of those around again. With `co`
    /// the place is known and was checked.
    fn decim_edge_collapse(&mut self, e: EdgeId, co: Option<Float3>) -> bool {
        let [v_other, v_clear] = self.bm.verts_of_edge(e);
        let (i_other, i_clear) = (self.index(v_other), self.index(v_clear));
        let no_clear = self.bm.verts[v_clear].no;
        let co = match co {
            Some(co) => co,
            None => {
                if self.is_degenerate_topology(e) {
                    self.invalidate(e);
                    return false;
                }
                let co = self.target_co(e).map(|x| x as f32);
                if self.is_degenerate_flip(e, co) {
                    self.invalidate(e);
                    return false;
                }
                co
            }
        };
        let (co1, co2) = (self.bm.verts[v_other].co, self.bm.verts[v_clear].co);
        let fac = if compare(co1, co2, f32::EPSILON) { 0.5 } else { line_point_factor_v3(co, co1, co2) };
        let Some(gone) = self.edge_collapse(e, v_clear, fac) else {
            self.invalidate(e);
            return false;
        };
        if let Some(w) = &mut self.vweights {
            w[i_other] = interpf(w[i_other], w[i_clear], fac).clamp(0.0, 1.0);
        }
        for i in gone {
            self.heap.remove(i as u32);
        }
        let q = self.quadrics[i_clear];
        self.quadrics[i_other] += q;
        let vert = &mut self.bm.verts[v_other];
        vert.co = co;
        vert.no = normalize_v3(interp_v3(vert.no, no_clear, fac)).0;

        // The edges at the vertex, then those across its triangles.
        for e in self.bm.edges_of_vert(v_other).collect::<Vec<_>>() {
            self.build_edge_cost(e);
        }
        let mut loops = LoopsOfVert::new(self.bm, v_other);
        while let Some(l) = loops.step(self.bm) {
            let this = self.bm.loops[l];
            if self.bm.faces[this.f].len == 3 {
                let e_prev = self.bm.loops[this.prev].e;
                let is_at_vert = self.bm.edges[e_prev].has_vert(this.v);
                self.build_edge_cost(if is_at_vert { self.bm.loops[this.next].e } else { e_prev });
            }
        }
        true
    }

    /// One step with symmetry: an edge and the one on the other side.
    fn symmetric_step(&mut self, e: EdgeId, axis: usize) {
        let i = self.bm.edges[e].uindex();
        let mirror = self.symmetry_map.as_ref().and_then(|m| usize::try_from(m[i]).ok());
        let mut e_mirror = None;
        if let Some(m) = mirror.filter(|&m| m != i) {
            match self.heap.item_of(m as u32) {
                Some(other) => {
                    e_mirror = Some(other);
                    if self.bm.edge_share_vert(e, other).is_some() {
                        // Both at once would collapse a face.
                        return;
                    }
                }
                None => {
                    self.invalidate(e);
                    return;
                }
            }
        }
        let ok = !self.is_degenerate_topology(e);
        let ok = e_mirror.is_none_or(|e| !self.is_degenerate_topology(e)) && ok;
        let mut co = self.target_co(e).map(|x| x as f32);
        if mirror == Some(i)
            && let Some(x) = co.get_mut(axis)
        {
            *x = 0.0;
        }
        if !ok || self.is_degenerate_flip(e, co) {
            self.invalidate(e);
            if let Some(e) = e_mirror {
                self.invalidate(e);
            }
            return;
        }
        let done = self.decim_edge_collapse(e, Some(co));
        // It may have gone with the first.
        let still = mirror.zip(e_mirror).filter(|&(m, _)| self.heap.value_of(m as u32).is_some());
        if let Some((m, e)) = still {
            if done {
                self.heap.remove(m as u32);
                if let Some(x) = co.get_mut(axis) {
                    *x *= -1.0;
                }
                self.decim_edge_collapse(e, Some(co));
            } else {
                self.invalidate(e);
            }
        }
    }
}

impl BMesh {
    /// `BM_mesh_decimate_collapse`: collapses edges until `factor` of the faces is left. Faces are split
    /// into triangles first. The indices of vertices and faces must be up to date.
    pub fn decimate_collapse(&mut self, p: &CollapseParams) {
        let cuts = triangulate_begin(self);
        self.elem_index_ensure(BM_EDGE);
        let has_interp = |cd: &CustomData| cd.layers.iter().any(|l| l.data.has_interp());
        let (do_vert, do_edge, do_loop) = (has_interp(&self.vdata), has_interp(&self.edata), self.ldata.has_math());
        let quadrics = build_quadrics(self);
        let edges: Vec<EdgeId> = self.edges.ids().collect();
        for (i, &e) in edges.iter().enumerate() {
            self.edges[e].set_index(i);
        }
        let mut c = Collapse {
            bm: self,
            quadrics,
            vweights: p.vweights.clone().map(Array::from),
            vweight_factor: p.vweight_factor,
            heap: Heap::new(),
            symmetry_map: None,
            do_vert,
            do_edge,
            do_loop,
        };
        for e in edges {
            c.build_edge_cost(e);
        }
        let target = (c.bm.totface() as f32 * p.factor) as usize;
        c.symmetry_map = p.symmetry_axis.map(|axis| edge_symmetry_map(c.bm, axis, p.symmetry_eps));
        while c.bm.totface() > target && c.heap.top_value().is_some_and(|v| v != COST_INVALID) {
            let Some(e) = c.heap.pop_min() else { break };
            match p.symmetry_axis {
                Some(axis) => c.symmetric_step(e, axis),
                None => {
                    c.decim_edge_collapse(e, None);
                }
            }
        }
        self.elem_index_dirty |= BM_ALL;
        if !p.do_triangulate && cuts > 0 {
            triangulate_end(self);
        }
    }
}
