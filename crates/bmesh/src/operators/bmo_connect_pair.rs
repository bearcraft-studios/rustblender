// SPDX-FileCopyrightText: 2012 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_connect_pair.cc (v5.3.1).

//! Connecting two vertices with the shortest straight cut across the surface.

use crate::bmesh_class::{BM_FACE, BM_VERT, BMesh, EdgeId, Elem, FaceId, LoopId, VertId};
use crate::bmesh_iterators::{Cursor, LoopsOfEdge, LoopsOfVert};
use crate::bmesh_operators::BMOperator;
use crate::math_extra::Float3;
use blenlib::heap_simple::HeapSimple;
use blenlib::math_matrix::Float3x3;
use blenlib::math_vector::{
    add_v3, cross_v3, dot_v3, interp_v3, len_squared_v3, len_v3v3, negate_v3, normalize_v3, ortho_v3,
    project_plane_normalized_v3, sub_v3,
};

const CONNECT_EPS: f32 = 0.0001;
const VERT_OUT: i16 = 1;
const VERT_EXCLUDE: i16 = 2;
const FACE_EXCLUDE: i16 = 2;
/// Reached by some way already.
const ELE_TOUCHED: i16 = 4;

/// `PathLink`: a vertex the way goes through or an edge it crosses.
#[derive(Clone, Copy, Debug)]
struct PathLink {
    next: Option<usize>,
    ele: Elem,
}

/// `PathLinkState`: the end of a way, how long it is and where it is.
#[derive(Clone, Copy, Debug, Default)]
struct PathLinkState {
    /// The last link, and the face or edge it came from.
    link_last: Option<usize>,
    ele_from: Option<Elem>,
    dist: f32,
    co_prev: Float3,
}

/// `PathContext`: the plane the way stays in, and all ways so far.
struct PathContext {
    /// The direction across the plane, and where the plane is along it.
    axis: Float3,
    axis_sep: f32,
    states: HeapSimple<PathLinkState>,
    links: Vec<PathLink>,
}

/// `MinDistDir`: the nearest on either side.
#[derive(Clone, Copy, Debug, Default)]
struct MinDistDir {
    first: Option<(f32, Float3)>,
    second: Option<f32>,
}

impl MinDistDir {
    /// `min_dist_dir_test` and `min_dist_dir_update`: the side (0 or 1) on which something is nearer than
    /// what was found.
    fn test(&self, dir: Float3, dist: f32) -> Option<usize> {
        let Some((dist_first, dir_first)) = self.first else { return Some(0) };
        if dot_v3(dir, dir_first) > 0.0 {
            (dist < dist_first).then_some(0)
        } else {
            self.second.is_none_or(|d| dist < d).then_some(1)
        }
    }

    fn update(&mut self, side: usize, dir: Float3, dist: f32) {
        if side == 0 {
            // The direction stays that of the first one found.
            let dir = self.first.map_or(dir, |f| f.1);
            self.first = Some((dist, dir));
        } else {
            self.second = Some(dist);
        }
    }
}

impl PathContext {
    fn side(&self, co: Float3) -> f32 {
        dot_v3(self.axis, co) - self.axis_sep
    }

    /// `state_isect_co_pair`: the plane is between two positions.
    fn isect_co_pair(&self, a: Float3, b: Float3) -> bool {
        let (a, b) = (self.side(a), self.side(b));
        a.abs() >= CONNECT_EPS && b.abs() >= CONNECT_EPS && (a < 0.0) != (b < 0.0)
    }

    /// `state_isect_co_exact`.
    fn isect_co_exact(&self, co: Float3) -> bool {
        self.side(co).abs() <= CONNECT_EPS
    }

    /// `state_calc_co_pair_fac`.
    fn co_pair_fac(&self, a: Float3, b: Float3) -> f32 {
        let (a, b) = (self.side(a).abs(), self.side(b).abs());
        if a + b > f32::EPSILON { a / (a + b) } else { 0.5 }
    }

    fn co_pair(&self, a: Float3, b: Float3) -> Float3 {
        interp_v3(a, b, self.co_pair_fac(a, b))
    }

    /// `state_link_add`: goes one step on.
    fn link_add(&mut self, bm: &mut BMesh, state: &mut PathLinkState, ele: Elem, ele_from: Option<Elem>) {
        bm.oflag_enable(ele, ELE_TOUCHED);
        let co = match ele {
            Elem::Edge(e) => {
                let [a, b] = bm.verts_of_edge(e).map(|v| bm.verts[v].co);
                self.co_pair(a, b)
            }
            _ => ele.vert().map_or([0.0; 3], |v| bm.verts[v].co),
        };
        if ele_from.is_some() {
            state.dist += len_v3v3(state.co_prev, co);
        }
        state.co_prev = co;
        self.links.push(PathLink { next: state.link_last, ele });
        state.link_last = Some(self.links.len() - 1);
        state.ele_from = ele_from;
    }

    /// `state_link_add_test`: the first step changes the state itself, others start ways of their own.
    fn link_add_test(
        &mut self,
        bm: &mut BMesh,
        state: &mut PathLinkState,
        orig: &PathLinkState,
        ele: Elem,
        from: Elem,
    ) {
        if state.link_last == orig.link_last {
            self.link_add(bm, state, ele, Some(from));
        } else {
            let mut new = *orig;
            self.link_add(bm, &mut new, ele, Some(from));
            self.states.insert(new.dist, new);
        }
    }

    /// `state_step__face_edges` and `state_step__face_verts`: steps from a face to its nearest edges that
    /// cross the plane, or its nearest vertices on it, between two of its corners.
    fn step_face(
        &mut self,
        bm: &mut BMesh,
        state: &mut PathLinkState,
        orig: &PathLinkState,
        (l_first, l_last): (LoopId, LoopId),
        use_edges: bool,
        mddir: &mut MinDistDir,
    ) {
        let f = bm.loops[l_first].f;
        let mut best: [Option<Elem>; 2] = [None; 2];
        let mut l = l_first;
        loop {
            let this = bm.loops[l];
            let co = bm.verts[this.v].co;
            let (ele, co_isect): (Elem, Option<Float3>) = if use_edges {
                let co_next = bm.verts[bm.loops[this.next].v].co;
                let isect = self.isect_co_pair(co, co_next).then(|| self.co_pair(co, co_next));
                (this.e.into(), isect)
            } else {
                (this.v.into(), self.isect_co_exact(co).then_some(co))
            };
            if let Some(co) = co_isect {
                let dir = sub_v3(co, orig.co_prev);
                let dist = len_squared_v3(dir);
                if let Some(side) = mddir.test(dir, dist)
                    && !bm.oflag_test(f, FACE_EXCLUDE)
                    && !bm.oflag_test(ele, ELE_TOUCHED)
                {
                    mddir.update(side, dir, dist);
                    if let Some(b) = best.get_mut(side) {
                        *b = Some(ele);
                    }
                }
            }
            l = this.next;
            if l == l_last {
                break;
            }
        }
        for ele in best.into_iter().flatten() {
            self.link_add_test(bm, state, orig, ele, f.into());
        }
    }

    /// `state_step`: goes on from the end of a way; `false` if it goes nowhere.
    fn step(&mut self, bm: &mut BMesh, state: &mut PathLinkState) -> bool {
        let orig = *state;
        let is_open = |bm: &BMesh, f: FaceId| Some(Elem::Face(f)) != orig.ele_from && !bm.oflag_test(f, FACE_EXCLUDE);
        match orig.link_last.and_then(|i| self.links.get(i)).map(|l| l.ele) {
            Some(Elem::Edge(e)) => {
                // Across the faces beside an edge.
                let mut loops = LoopsOfEdge::new(bm, e);
                while let Some(l_start) = loops.step(bm) {
                    let this = bm.loops[l_start];
                    if is_open(bm, this.f) {
                        let mut mddir = MinDistDir::default();
                        self.step_face(bm, state, &orig, (this.next, l_start), true, &mut mddir);
                        let l_after = bm.loops[this.next].next;
                        self.step_face(bm, state, &orig, (l_after, l_start), false, &mut mddir);
                    }
                }
            }
            Some(Elem::Vert(v)) => {
                // Across the faces around a vertex.
                let mut loops = LoopsOfVert::new(bm, v);
                while let Some(l_start) = loops.step(bm) {
                    let this = bm.loops[l_start];
                    if is_open(bm, this.f) {
                        let mut mddir = MinDistDir::default();
                        self.step_face(bm, state, &orig, (this.next, this.prev), true, &mut mddir);
                        if bm.faces[this.f].len > 3 {
                            let l_after = bm.loops[this.next].next;
                            self.step_face(bm, state, &orig, (l_after, this.prev), false, &mut mddir);
                        }
                    }
                }
                // Along its edges.
                let edges: Vec<EdgeId> = bm.edges_of_vert(v).collect();
                for e in edges {
                    let v_other = bm.edges[e].other_vert(v);
                    if Some(Elem::Edge(e)) != orig.ele_from
                        && !bm.oflag_test(v_other, VERT_EXCLUDE)
                        && self.isect_co_exact(bm.verts[v_other].co)
                        && !bm.oflag_test(v_other, ELE_TOUCHED)
                    {
                        self.link_add_test(bm, state, &orig, v_other.into(), e.into());
                    }
                }
            }
            _ => {}
        }
        orig.link_last != state.link_last
    }
}

/// `bm_vert_pair_to_matrix`: the direction across the plane through two vertices and their normals.
fn vert_pair_axis(bm: &BMesh, pair: [VertId; 2]) -> Float3 {
    const EPS: f32 = 1e-8;
    let [v_a, v_b] = pair.map(|v| bm.verts[v]);
    let basis_dir = normalize_v3(sub_v3(v_a.co, v_b.co)).0;
    let nor_a = project_plane_normalized_v3(v_a.no, basis_dir);
    let mut nor_b = project_plane_normalized_v3(v_b.no, basis_dir);
    if dot_v3(nor_a, nor_b) < 0.0 {
        // Don't let the normals cancel each other out.
        nor_b = negate_v3(nor_b);
    }
    let mut basis_nor = normalize_v3(add_v3(nor_a, nor_b)).0;
    let mut basis_tmp = normalize_v3(cross_v3(basis_dir, basis_nor));
    if basis_tmp.1 < EPS {
        // The normals point along the line: use the faces instead.
        let best = |v: VertId| {
            let mut best = ([0.0; 3], -f32::MAX);
            for l in bm.loops_of_vert(v) {
                let no = bm.faces[bm.loops[l].f].no;
                let (proj, len) = normalize_v3(project_plane_normalized_v3(basis_dir, no));
                let angle_cos = dot_v3(proj, basis_dir);
                if len > EPS && angle_cos > best.1 {
                    best = (proj, angle_cos);
                }
            }
            best
        };
        let [a, b] = pair.map(best);
        basis_nor = project_plane_normalized_v3(if a.1 < b.1 { b.0 } else { a.0 }, basis_dir);
        basis_tmp = normalize_v3(cross_v3(basis_dir, basis_nor));
        if basis_tmp.1 < EPS {
            basis_nor = normalize_v3(ortho_v3(basis_dir)).0;
            basis_tmp = normalize_v3(cross_v3(basis_dir, basis_nor));
        }
    }
    let m = Float3x3([basis_tmp.0, basis_dir, basis_nor]).inverted().unwrap_or(Float3x3::IDENTITY);
    // The first row of the matrix.
    let [x, y, z] = m.0;
    [x[0], y[0], z[0]]
}

pub(crate) fn bmo_connect_vert_pair_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let &[v_a, v_b] = op.slots_in.verts("verts").as_slice() else { return };
    bm.oflag_enable_all(op.slots_in.elems("faces_exclude"), BM_FACE, FACE_EXCLUDE);
    bm.oflag_enable_all(op.slots_in.elems("verts_exclude"), BM_VERT, VERT_EXCLUDE);
    let axis = vert_pair_axis(bm, [v_a, v_b]);
    let axis_sep = dot_v3(axis, bm.verts[v_a].co);
    let mut pc = PathContext { axis, axis_sep, states: HeapSimple::new(), links: Vec::new() };
    let mut state = PathLinkState::default();
    pc.link_add(bm, &mut state, v_a.into(), None);
    pc.states.insert(state.dist, state);

    let mut best = None;
    while let Some(mut state) = pc.states.pop_min() {
        let at = state.link_last.and_then(|i| pc.links.get(i)).map(|l| l.ele);
        if at == Some(Elem::Vert(v_b)) {
            best = state.link_last;
            break;
        }
        if pc.step(bm, &mut state) {
            pc.states.insert(state.dist, state);
        }
    }

    let found = best.is_some();
    while let Some(link) = best.and_then(|i| pc.links.get(i)).copied() {
        match link.ele {
            Elem::Edge(e) => {
                let [v1, v2] = bm.verts_of_edge(e);
                let fac = pc.co_pair_fac(bm.verts[v1].co, bm.verts[v2].co);
                let (v_new, _) = bm.edge_split(e, v1, fac);
                let faces: Vec<FaceId> = bm.faces_of_edge(e).collect();
                for f in faces {
                    bm.face_normal_update(f);
                }
                bm.oflag_enable(v_new, VERT_OUT);
            }
            ele => bm.oflag_enable(ele, VERT_OUT),
        }
        best = link.next;
    }
    bm.oflag_enable(v_a, VERT_OUT);
    bm.oflag_enable(v_b, VERT_OUT);
    if found {
        let verts = bm.elems_with_oflag(BM_VERT, VERT_OUT);
        let sub = bm.op_call("connect_verts", |s| {
            s.set_elems("verts", verts);
            s.copy_from("faces_exclude", &op.slots_in, "faces_exclude");
            s.set_bool("check_degenerate", true);
        });
        if let Some(sub) = sub {
            op.slots_out.copy_from("edges.out", &sub.slots_out, "edges.out");
        }
    }
}
