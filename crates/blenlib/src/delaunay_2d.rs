// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/delaunay_2d.cc and BLI_delaunay_2d.hh (v5.3.1), with
// `isect_seg_seg` of math_vec.cc. Waiting for exact fractions (the original's `mpq_class`), which
// the exact booleans need: their side of `Number`.

//! Constrained Delaunay triangulation in the plane: cuts points, edges and faces that may cross
//! and overlap into triangles, or into the pieces their crossings make.
//!
//! The half edges are those of Guibas and Stolfi: a half edge knows the next one around its face
//! and the next one around its vertex. Edge `e` has the half edges `2e` and `2e + 1`.

use crate::offset_indices::OffsetIndices;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

/// No half edge, vertex or face.
const NONE: usize = usize::MAX;

/// A kind of number to triangulate with.
pub trait Number: Clone + PartialOrd + std::fmt::Debug {
    /// Whether its arithmetic has no rounding, so that nothing needs a tolerance.
    const EXACT: bool;

    fn from_f64(x: f64) -> Self;
    fn to_f64(&self) -> f64;
    /// `filtered_orient2d`: greater when the three go counter-clockwise.
    fn orient2d(a: &Co<Self>, b: &Co<Self>, c: &Co<Self>) -> Ordering;
    /// `filtered_incircle`: greater when `d` is inside the circle through the others, which go
    /// counter-clockwise.
    fn incircle(a: &Co<Self>, b: &Co<Self>, c: &Co<Self>, d: &Co<Self>) -> Ordering;
    /// `in_line`: whether `b` is between `a` and `c`, which all are on a line.
    fn in_line(a: &Co<Self>, b: &Co<Self>, c: &Co<Self>) -> bool;
    /// `math::interpolate`.
    fn interpolate(a: &[Self; 2], b: &[Self; 2], t: &Self) -> [Self; 2];
    /// `math::isect_seg_seg`: how `v1`-`v2` and `v3`-`v4` cross, and how far along the first.
    fn isect_seg_seg(v1: &[Self; 2], v2: &[Self; 2], v3: &[Self; 2], v4: &[Self; 2]) -> (SegSeg, Self);
}

/// `isect_result::kind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegSeg {
    Colinear,
    None,
    /// At an end of one of them.
    Exact,
    Cross,
}

/// `FatCo`: a place, also as plain floats.
#[derive(Clone, Debug)]
pub struct Co<T> {
    pub exact: [T; 2],
    pub approx: [f64; 2],
}

impl<T: Number> Co<T> {
    fn new(exact: [T; 2]) -> Self {
        Co { approx: [exact[0].to_f64(), exact[1].to_f64()], exact }
    }
}

fn sub2(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

fn dot2(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn distance_squared(a: [f64; 2], b: [f64; 2]) -> f64 {
    let d = sub2(a, b);
    dot2(d, d)
}

fn sign(x: f64) -> Ordering {
    x.partial_cmp(&0.0).unwrap_or(Ordering::Equal)
}

impl Number for f64 {
    const EXACT: bool = false;

    fn from_f64(x: f64) -> f64 {
        x
    }

    fn to_f64(&self) -> f64 {
        *self
    }

    // Both the original and this crate have Shewchuk's predicates: the sign is always the true one.
    fn orient2d(a: &Co<f64>, b: &Co<f64>, c: &Co<f64>) -> Ordering {
        let co = |p: &Co<f64>| robust::Coord { x: p.approx[0], y: p.approx[1] };
        sign(robust::orient2d(co(a), co(b), co(c)))
    }

    fn incircle(a: &Co<f64>, b: &Co<f64>, c: &Co<f64>, d: &Co<f64>) -> Ordering {
        let co = |p: &Co<f64>| robust::Coord { x: p.approx[0], y: p.approx[1] };
        sign(robust::incircle(co(a), co(b), co(c), co(d)))
    }

    fn in_line(a: &Co<f64>, b: &Co<f64>, c: &Co<f64>) -> bool {
        let ac = sub2(c.approx, a.approx);
        !(dot2(sub2(b.approx, a.approx), ac) < 0.0) && dot2(sub2(c.approx, b.approx), ac) >= 0.0
    }

    fn interpolate(a: &[f64; 2], b: &[f64; 2], &t: &f64) -> [f64; 2] {
        [a[0] * (1.0 - t) + b[0] * t, a[1] * (1.0 - t) + b[1] * t]
    }

    fn isect_seg_seg(v1: &[f64; 2], v2: &[f64; 2], v3: &[f64; 2], v4: &[f64; 2]) -> (SegSeg, f64) {
        let div = (v2[0] - v1[0]) * (v4[1] - v3[1]) - (v2[1] - v1[1]) * (v4[0] - v3[0]);
        if div == 0.0 {
            return (SegSeg::Colinear, 0.0);
        }
        let lambda = ((v1[1] - v3[1]) * (v4[0] - v3[0]) - (v1[0] - v3[0]) * (v4[1] - v3[1])) / div;
        let mu = ((v1[1] - v3[1]) * (v2[0] - v1[0]) - (v1[0] - v3[0]) * (v2[1] - v1[1])) / div;
        let within = |x: f64| (0.0..=1.0).contains(&x);
        let end = |x: f64| x == 0.0 || x == 1.0;
        let kind = if !(within(lambda) && within(mu)) {
            SegSeg::None
        } else if end(lambda) || end(mu) {
            SegSeg::Exact
        } else {
            SegSeg::Cross
        };
        (kind, lambda)
    }
}

/// `CDT_output_type`: what of the triangulation comes back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CdtOutput {
    /// All triangles; the outside is the convex hull.
    Full,
    /// The triangles that constraints surround.
    Inside,
    /// Likewise, without the holes: what is inside an even number of times.
    InsideWithHoles,
    /// Likewise, but a hole is where the faces' turns add up to nothing.
    InsideWithHolesNonzero,
    /// Only the constraints and where they cross.
    Constraints,
    /// Likewise, with enough edges to keep each face valid in a mesh: no vertex twice, no hole.
    ConstraintsValidBmesh,
    ConstraintsValidBmeshWithHoles,
    ConstraintsValidBmeshWithHolesNonzero,
}

// `CDT_ids_needed_type`: which of the lists that lead back to the input are wanted.
pub const CDT_NO_ORIG_IDS: u32 = 0;
pub const CDT_ORIG_VERTS: u32 = 1 << 0;
pub const CDT_INTERSECTED_EDGES: u32 = 1 << 1;
pub const CDT_ORIG_EDGES: u32 = 1 << 2;
pub const CDT_ORIG_FACES: u32 = 1 << 3;
/// Clockwise faces count for [`CDT_ORIG_FACES`] too.
pub const CDT_CW_ORIG_FACES: u32 = 1 << 4;

/// `CDT_input`: points, edges between them, and faces as runs of corners (`faces` holds where each
/// starts in `face_verts`).
#[derive(Clone, Copy, Debug)]
pub struct CdtInput<'a, T> {
    pub verts: &'a [[T; 2]],
    pub edges: &'a [[i32; 2]],
    pub faces: OffsetIndices<'a>,
    pub face_verts: &'a [i32],
    /// Places nearer than this are the same.
    pub epsilon: T,
    pub needed_ids: u32,
}

/// `CDT_result`. The lists that lead back to the input are empty unless asked for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CdtResult<T> {
    pub verts: Vec<[T; 2]>,
    pub edges: Vec<[i32; 2]>,
    pub faces: Vec<Vec<i32>>,
    /// The points of the input at each vertex.
    pub vert_orig: Vec<Vec<u32>>,
    /// The edges of the input along each edge: below `face_edge_offset` the number of an edge, else
    /// `(face + 1) * face_edge_offset + corner`.
    pub edge_orig: Vec<Vec<u32>>,
    /// The two edges (numbered like that) that crossed to make a vertex, or -1.
    pub intersected_edges_orig: Vec<[i32; 2]>,
    /// The faces of the input over each face.
    pub face_orig: Vec<Vec<u32>>,
    pub face_edge_offset: u32,
}

/// The ids of the input that something comes from: each once, in the order they came.
#[derive(Clone, Debug, Default)]
struct Ids(Vec<u32>);

impl Ids {
    fn add(&mut self, id: u32) {
        if !self.0.contains(&id) {
            self.0.push(id);
        }
    }

    /// `id_range_in_list`.
    fn any_within(&self, from: u32, to: u32) -> bool {
        self.0.iter().any(|&id| id >= from && id <= to)
    }
}

/// A half edge.
#[derive(Clone, Copy, Debug)]
struct SymEdge {
    /// The next around the face.
    next: usize,
    /// The next out of the vertex, counter-clockwise.
    rot: usize,
    vert: usize,
    face: usize,
}

const NO_SYM_EDGE: SymEdge = SymEdge { next: NONE, rot: NONE, vert: NONE, face: NONE };

#[derive(Clone, Debug)]
struct CdtVert<T> {
    co: Co<T>,
    /// One of the half edges out of it.
    symedge: usize,
    /// The vertex at the same place that stands for this one.
    merge_to: usize,
    visit_index: i32,
    intersected_edges: [i32; 2],
}

#[derive(Clone, Debug)]
struct CdtFace {
    symedge: usize,
    input_ids: Ids,
    visit_index: i32,
    deleted: bool,
    hole: bool,
}

/// `CDTArrangement` and `CDT_state`.
struct Cdt<T> {
    verts: Vec<CdtVert<T>>,
    sym: Vec<SymEdge>,
    /// By edge; an edge with ids is a constraint.
    edge_ids: Vec<Ids>,
    faces: Vec<CdtFace>,
    outer_face: usize,
    input_vert_num: usize,
    visit_count: i32,
    face_edge_offset: u32,
    epsilon: T,
    needed_ids: u32,
    /// How often, and which way round, the faces of the input go along an edge.
    edge_winding: Option<HashMap<usize, i32>>,
    /// How often they go along it at all.
    boundary_count: Option<HashMap<usize, i32>>,
}

/// `CrossData::lambda`, where a crossing is: at a vertex, so far along an edge, or nowhere any more.
#[derive(Clone, Debug)]
enum At<T> {
    Vert,
    Edge(T),
    Gone,
}

/// `CrossData`: one step of the way of a new constraint through the triangles.
#[derive(Clone, Debug)]
struct CrossData<T> {
    at: At<T>,
    vert: usize,
    /// At an edge: that edge. At a vertex: the half edge out of it in the triangle before.
    enter: usize,
    /// The half edge out of the vertex in the triangle after.
    leave: usize,
}

const VISIT_INDEX_UNVISITED: i32 = -1;
const VISIT_INDEX_OUTER_FACE: i32 = -2;

impl<T: Number> Cdt<T> {
    fn new(input: &CdtInput<'_, T>) -> Self {
        let (nv, ne, nf) = (input.verts.len(), input.edges.len(), input.faces.len());
        let edges = 3 * nv + 2 * ne + 6 * nf;
        let mut cdt = Cdt {
            verts: Vec::with_capacity(2 * nv),
            sym: Vec::with_capacity(2 * edges),
            edge_ids: Vec::with_capacity(edges),
            faces: Vec::with_capacity(2 * (nv + ne + nf) + 1),
            outer_face: 0,
            input_vert_num: nv,
            visit_count: 0,
            face_edge_offset: 0,
            epsilon: input.epsilon.clone(),
            needed_ids: input.needed_ids,
            edge_winding: None,
            boundary_count: None,
        };
        cdt.outer_face = cdt.add_face();
        for co in input.verts {
            cdt.add_vert(co.clone());
        }
        cdt
    }

    fn se(&self, se: usize) -> SymEdge {
        self.sym.get(se).copied().unwrap_or(NO_SYM_EDGE)
    }

    fn next(&self, se: usize) -> usize {
        self.se(se).next
    }

    fn rot(&self, se: usize) -> usize {
        self.se(se).rot
    }

    fn vert_of(&self, se: usize) -> usize {
        self.se(se).vert
    }

    fn face_of(&self, se: usize) -> usize {
        self.se(se).face
    }

    /// The other half of the edge.
    fn other(&self, se: usize) -> usize {
        self.rot(self.next(se))
    }

    /// The half edge before it around its face.
    fn prev(&self, se: usize) -> usize {
        self.rot(self.next(self.rot(se)))
    }

    fn set_next(&mut self, se: usize, next: usize) {
        if let Some(s) = self.sym.get_mut(se) {
            s.next = next;
        }
    }

    fn set_rot(&mut self, se: usize, rot: usize) {
        if let Some(s) = self.sym.get_mut(se) {
            s.rot = rot;
        }
    }

    fn set_face(&mut self, se: usize, face: usize) {
        if let Some(s) = self.sym.get_mut(se) {
            s.face = face;
        }
    }

    /// The half edges around a face, from `start` on.
    fn around_face(&self, start: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(Some(start), move |&se| Some(self.next(se)).filter(|&n| n != start))
            .take_while(|&se| se != NONE)
    }

    /// The half edges out of a vertex, from `start` on.
    fn around_vert(&self, start: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(Some(start), move |&se| Some(self.rot(se)).filter(|&n| n != start))
            .take_while(|&se| se != NONE)
    }

    fn symedge_of_vert(&self, v: usize) -> usize {
        self.verts.get(v).map_or(NONE, |v| v.symedge)
    }

    fn set_symedge_of_vert(&mut self, v: usize, se: usize) {
        if let Some(v) = self.verts.get_mut(v) {
            v.symedge = se;
        }
    }

    fn symedge_of_face(&self, f: usize) -> usize {
        self.faces.get(f).map_or(NONE, |f| f.symedge)
    }

    fn set_symedge_of_face(&mut self, f: usize, se: usize) {
        if let Some(f) = self.faces.get_mut(f) {
            f.symedge = se;
        }
    }

    fn visited(&self, f: usize) -> i32 {
        self.faces.get(f).map_or(0, |f| f.visit_index)
    }

    fn visit(&mut self, f: usize, visit: i32) {
        if let Some(f) = self.faces.get_mut(f) {
            f.visit_index = visit;
        }
    }

    fn is_deleted_edge(&self, e: usize) -> bool {
        self.next(2 * e) == NONE
    }

    fn is_constrained_edge(&self, e: usize) -> bool {
        self.edge_ids.get(e).is_some_and(|ids| !ids.0.is_empty())
    }

    fn add_edge_id(&mut self, e: usize, id: u32) {
        if let Some(ids) = self.edge_ids.get_mut(e) {
            ids.add(id);
        }
    }

    /// `get_vert_resolve_merge`.
    fn resolve_merge(&self, v: usize) -> usize {
        self.verts.get(v).map(|v| v.merge_to).filter(|&m| m != NONE).unwrap_or(v)
    }

    fn orient(&self, a: usize, b: usize, c: usize) -> Ordering {
        match (self.verts.get(a), self.verts.get(b), self.verts.get(c)) {
            (Some(a), Some(b), Some(c)) => T::orient2d(&a.co, &b.co, &c.co),
            _ => Ordering::Equal,
        }
    }

    /// Whether `d` is inside the circle through the others.
    fn in_circle(&self, a: usize, b: usize, c: usize, d: usize) -> bool {
        match (self.verts.get(a), self.verts.get(b), self.verts.get(c), self.verts.get(d)) {
            (Some(a), Some(b), Some(c), Some(d)) => T::incircle(&a.co, &b.co, &c.co, &d.co) == Ordering::Greater,
            _ => false,
        }
    }

    fn add_vert(&mut self, co: [T; 2]) -> usize {
        self.verts.push(CdtVert {
            co: Co::new(co),
            symedge: NONE,
            merge_to: NONE,
            visit_index: 0,
            intersected_edges: [-1; 2],
        });
        self.verts.len() - 1
    }

    fn add_face(&mut self) -> usize {
        let input_ids = Ids::default();
        self.faces.push(CdtFace { symedge: NONE, input_ids, visit_index: 0, deleted: false, hole: false });
        self.faces.len() - 1
    }

    /// `add_edge`: its half edges aren't linked yet.
    fn add_edge(&mut self, v1: usize, v2: usize, left: usize, right: usize) -> usize {
        let e = self.edge_ids.len();
        self.edge_ids.push(Ids::default());
        for (se, vert, face) in [(2 * e, v1, left), (2 * e + 1, v2, right)] {
            self.sym.push(SymEdge { vert, face, ..NO_SYM_EDGE });
            if self.symedge_of_vert(vert) == NONE {
                self.set_symedge_of_vert(vert, se);
            }
        }
        e
    }

    /// `add_diagonal`: an edge through the face from the start of `s1` to that of `s2`. The part from
    /// `s2` on becomes a new face.
    fn add_diagonal(&mut self, s1: usize, s2: usize) -> usize {
        let old = self.face_of(s1);
        let new = self.add_face();
        let s1_prev = self.prev(s1);
        let s1_prev_sym = self.other(s1_prev);
        let s2_prev = self.prev(s2);
        let s2_prev_sym = self.other(s2_prev);
        let e = self.add_edge(self.vert_of(s1), self.vert_of(s2), new, old);
        let (diag, diag_sym) = (2 * e, 2 * e + 1);
        self.set_next(diag, s2);
        self.set_next(diag_sym, s1);
        self.set_next(s2_prev, diag_sym);
        self.set_next(s1_prev, diag);
        self.set_rot(s1, diag);
        self.set_rot(diag, s1_prev_sym);
        self.set_rot(s2, diag_sym);
        self.set_rot(diag_sym, s2_prev_sym);
        let mut se = s2;
        while se != diag && se != NONE {
            self.set_face(se, new);
            se = self.next(se);
        }
        let ids = self.faces.get(old).map(|f| f.input_ids.clone()).unwrap_or_default();
        if let Some(f) = self.faces.get_mut(new) {
            f.input_ids = ids;
        }
        e
    }

    /// `add_vert_to_symedge_edge`: an edge from the new vertex `v` to the start of `se`.
    fn add_vert_to_symedge_edge(&mut self, v: usize, se: usize) -> usize {
        let se_rot = self.rot(se);
        let se_rot_sym = self.other(se_rot);
        let SymEdge { vert, face, .. } = self.se(se);
        let e = self.add_edge(v, vert, face, face);
        let (new, new_sym) = (2 * e, 2 * e + 1);
        self.set_next(new, se);
        self.set_next(new_sym, new);
        self.set_rot(new, new);
        self.set_rot(new_sym, se_rot);
        self.set_rot(se, new_sym);
        self.set_next(se_rot_sym, new_sym);
        e
    }

    /// `connect_separate_parts`: an edge between two parts, through the outside.
    fn connect_separate_parts(&mut self, se1: usize, se2: usize) -> usize {
        let se1_rot = self.rot(se1);
        let se1_rot_sym = self.other(se1_rot);
        let se2_rot = self.rot(se2);
        let se2_rot_sym = self.other(se2_rot);
        let e = self.add_edge(self.vert_of(se1), self.vert_of(se2), self.outer_face, self.outer_face);
        let (new, new_sym) = (2 * e, 2 * e + 1);
        self.set_next(new, se2);
        self.set_next(new_sym, se1);
        self.set_rot(new, se1_rot);
        self.set_rot(new_sym, se2_rot);
        self.set_rot(se1, new);
        self.set_rot(se2, new_sym);
        self.set_next(se1_rot_sym, new);
        self.set_next(se2_rot_sym, new_sym);
        e
    }

    /// `split_edge`: a new vertex so far along `se`; the new edge goes on from it.
    fn split_edge(&mut self, se: usize, lambda: &T) -> usize {
        let next = self.next(se);
        let (a, b) = (self.vert_of(se), self.vert_of(next));
        let co = match (self.verts.get(a), self.verts.get(b)) {
            (Some(a), Some(b)) => T::interpolate(&a.co.exact, &b.co.exact, lambda),
            _ => [T::from_f64(0.0), T::from_f64(0.0)],
        };
        let sesym = self.other(se);
        let sesym_prev = self.prev(sesym);
        let sesym_prev_sym = self.other(sesym_prev);
        let v = self.add_vert(co);
        let e = self.add_edge(v, b, self.face_of(se), self.face_of(sesym));
        if let Some(s) = self.sym.get_mut(sesym) {
            s.vert = v;
        }
        let (new, new_sym) = (2 * e, 2 * e + 1);
        self.set_next(se, new);
        self.set_next(new_sym, sesym);
        self.set_next(new, next);
        self.set_rot(new, sesym);
        self.set_rot(sesym, new);
        self.set_rot(next, new_sym);
        self.set_rot(new_sym, sesym_prev_sym);
        self.set_next(sesym_prev, new_sym);
        if self.symedge_of_vert(b) == sesym {
            self.set_symedge_of_vert(b, new_sym);
        }
        let ids = self.edge_ids.get(se / 2).cloned().unwrap_or_default();
        if let Some(to) = self.edge_ids.get_mut(e) {
            *to = ids;
        }
        if let Some(map) = &mut self.boundary_count
            && let Some(&count) = map.get(&(se / 2))
        {
            map.insert(e, count);
        }
        if let Some(map) = &mut self.edge_winding
            && let Some(&winding) = map.get(&(se / 2))
        {
            // The new edge goes the same way as `se`, which may be the second half of its own.
            map.insert(e, if se % 2 == 1 { -winding } else { winding });
        }
        e
    }

    /// `delete_edge`: joins the faces on its sides into that of `se`.
    fn delete_edge(&mut self, se: usize) {
        let sesym = self.other(se);
        let SymEdge { vert: v1, face: a_face, next: f, .. } = self.se(se);
        let SymEdge { vert: v2, face: b_face, next: i, .. } = self.se(sesym);
        let h = self.prev(se);
        let j = self.prev(sesym);
        let j_sym = self.other(j);
        let h_sym = self.other(h);
        let v1_isolated = i == se;
        let v2_isolated = f == sesym;
        if !v1_isolated {
            self.set_next(h, i);
            self.set_rot(i, h_sym);
        }
        if !v2_isolated {
            self.set_next(j, f);
            self.set_rot(f, j_sym);
        }
        let joined = !v1_isolated && !v2_isolated && a_face != b_face;
        if joined {
            let mut k = i;
            while k != f && k != NONE {
                self.set_face(k, a_face);
                k = self.next(k);
            }
        }
        if v1_isolated {
            self.set_symedge_of_vert(v1, NONE);
        } else if self.symedge_of_vert(v1) == se {
            self.set_symedge_of_vert(v1, i);
        }
        if v2_isolated {
            self.set_symedge_of_vert(v2, NONE);
        } else if self.symedge_of_vert(v2) == sesym {
            self.set_symedge_of_vert(v2, f);
        }
        for s in [se, sesym] {
            self.set_next(s, NONE);
            self.set_rot(s, NONE);
        }
        if joined {
            if let Some(f) = self.faces.get_mut(b_face) {
                f.deleted = true;
            }
            if self.outer_face == b_face {
                self.outer_face = a_face;
            }
        } else if v1_isolated && v2_isolated {
            if a_face == self.outer_face {
                let outer = self.symedge_of_face(a_face);
                if outer == se || outer == sesym {
                    self.set_symedge_of_face(a_face, NONE);
                }
            } else if let Some(f) = self.faces.get_mut(a_face) {
                f.deleted = true;
            }
        }
    }

    /// `initial_triangulation`: of the points alone, joining those at the same place.
    fn initial_triangulation(&mut self) {
        let co = |v: usize| self.verts.get(v).map(|v| &v.co.exact);
        let mut sites: Vec<usize> = (0..self.verts.len()).collect();
        sites.sort_by(|&a, &b| co(a).partial_cmp(&co(b)).unwrap_or(Ordering::Equal).then(a.cmp(&b)));
        // `find_site_merges`.
        let mut merges = Vec::new();
        sites.dedup_by(|b, a| {
            let same = co(*a) == co(*b);
            if same {
                merges.push((*b, *a));
            }
            same
        });
        for (from, to) in merges {
            if let Some(v) = self.verts.get_mut(from) {
                v.merge_to = to;
            }
        }
        self.dc_tri(&sites);
    }

    /// `dc_tri`: triangulates the points, which are in order, half by half. Gives the half edge out of
    /// the leftmost point and that out of the rightmost one that the outside is next to, in the
    /// clockwise and in the counter-clockwise way.
    fn dc_tri(&mut self, sites: &[usize]) -> (usize, usize) {
        let outer = self.outer_face;
        match *sites {
            [] | [_] => return (NONE, NONE),
            [v1, v2] | [v1, v2, _] => {
                let a = 2 * self.add_edge(v1, v2, outer, outer);
                self.set_next(a, a + 1);
                self.set_next(a + 1, a);
                self.set_rot(a, a);
                self.set_rot(a + 1, a + 1);
                let &[_, _, v3] = sites else { return (a, a + 1) };
                let b = 2 * self.add_vert_to_symedge_edge(v3, a + 1);
                return match self.orient(v1, v2, v3) {
                    Ordering::Greater => {
                        self.add_diagonal(b, a);
                        (a, b)
                    }
                    Ordering::Less => {
                        self.add_diagonal(a, b);
                        (self.rot(a), self.rot(b))
                    }
                    Ordering::Equal => (a, b),
                };
            }
            _ => {}
        }
        let (left, right) = sites.split_at(sites.len() / 2);
        // Left and right half, outer and inner.
        let (mut ldo, mut ldi) = self.dc_tri(left);
        let (mut rdi, mut rdo) = self.dc_tri(right);

        // The lower common tangent.
        loop {
            let end = |se: usize| self.vert_of(self.next(se));
            if self.orient(self.vert_of(rdi), self.vert_of(ldi), end(ldi)) == Ordering::Greater {
                ldi = self.next(ldi);
            } else if self.orient(self.vert_of(ldi), end(rdi), self.vert_of(rdi)) == Ordering::Greater {
                rdi = self.rot(self.other(rdi));
            } else {
                break;
            }
        }
        let from = self.next(self.other(rdi));
        let mut basel = 2 * self.connect_separate_parts(from, ldi);
        if self.vert_of(ldi) == self.vert_of(ldo) {
            ldo = basel + 1;
        }
        if self.vert_of(rdi) == self.vert_of(rdo) {
            rdo = basel;
        }

        // Upwards between the halves.
        loop {
            let basel_sym = basel + 1;
            let (base_r, base_l) = (self.vert_of(basel), self.vert_of(basel_sym));
            let mut lcand = self.rot(basel_sym);
            let mut rcand = self.next(basel_sym);
            // `dc_tri_valid`: its other end is above the base.
            let valid = |s: &Self, se: usize| s.orient(s.vert_of(s.next(se)), base_l, base_r) == Ordering::Greater;
            if valid(self, lcand) {
                loop {
                    let t = self.rot(lcand);
                    let (end, beyond) = (self.vert_of(self.next(lcand)), self.vert_of(self.next(t)));
                    if !self.in_circle(base_l, base_r, end, beyond) {
                        break;
                    }
                    self.delete_edge(self.other(lcand));
                    lcand = t;
                }
            }
            if valid(self, rcand) {
                loop {
                    let t = self.next(self.other(rcand));
                    let (end, beyond) = (self.vert_of(self.next(rcand)), self.vert_of(self.next(t)));
                    if !self.in_circle(base_l, base_r, end, beyond) {
                        break;
                    }
                    self.delete_edge(rcand);
                    rcand = t;
                }
            }
            let (valid_l, valid_r) = (valid(self, lcand), valid(self, rcand));
            if !valid_l && !valid_r {
                return (ldo, rdo);
            }
            let (lnext, rnext) = (self.next(lcand), self.next(rcand));
            let [l, r] = [lcand, rcand].map(|se| self.vert_of(se));
            let right = !valid_l || (valid_r && self.in_circle(self.vert_of(lnext), l, r, self.vert_of(rnext)));
            let e = if right {
                self.add_diagonal(rnext, basel_sym)
            } else {
                self.add_diagonal(self.next(basel_sym), self.other(lcand))
            };
            basel = 2 * e;
        }
    }

    /// `find_symedge_between_verts`.
    fn symedge_between(&self, v1: usize, v2: usize) -> Option<usize> {
        self.around_vert(self.symedge_of_vert(v1)).find(|&se| self.vert_of(self.next(se)) == v2)
    }

    /// `re_delaunay_triangulate`: fills the face of `se` with triangles again.
    fn re_delaunay_triangulate(&mut self, se: usize) {
        let mut todo = vec![se];
        while let Some(se) = todo.pop() {
            if self.face_of(se) == self.outer_face || self.face_of(self.other(se)) == self.outer_face {
                continue;
            }
            if self.around_face(se).take(4).count() <= 3 {
                continue;
            }
            // The vertex whose circle with the edge has no other in it.
            let (a, b) = (self.vert_of(se), self.vert_of(self.next(se)));
            let first = self.next(self.next(se));
            let (mut c, mut cse) = (self.vert_of(first), first);
            let mut ss = self.next(first);
            while ss != se && ss != NONE {
                let v = self.vert_of(ss);
                if self.in_circle(a, b, c, v) {
                    (c, cse) = (v, ss);
                }
                ss = self.next(ss);
            }
            let bc = self.symedge_between(b, c).is_none().then(|| self.add_diagonal(self.next(se), cse));
            let ca = self.symedge_between(c, a).is_none().then(|| self.add_diagonal(cse, se));
            // The first one first.
            todo.extend(ca.map(|e| 2 * e + 1));
            todo.extend(bc.map(|e| 2 * e + 1));
        }
    }

    /// `fill_crossdata_for_through_vert`: the next crossing is at vertex `v`.
    fn cross_vert(&self, v: usize, leave: usize, cd: &mut CrossData<T>) -> CrossData<T> {
        let mut next = CrossData { at: At::Vert, vert: v, enter: NONE, leave: NONE };
        if matches!(cd.at, At::Vert) {
            cd.leave = leave;
        } else {
            let mut se = self.other(cd.enter);
            for _ in 0..2 {
                if self.vert_of(se) != v {
                    se = self.next(se);
                }
            }
            next.enter = se;
        }
        next
    }

    /// `fill_crossdata_for_intersect`: the way from `from` to vertex `v2` leaves a triangle through its
    /// side `t`.
    fn cross_edge(&self, from: &Co<T>, v2: usize, t: usize, cd: &mut CrossData<T>) -> CrossData<T> {
        let t_next = self.next(t);
        let (va, vb) = (self.vert_of(t), self.vert_of(t_next));
        let (vcvb, vcva) = (self.other(t_next), self.next(t_next));
        let (Some(a), Some(b), Some(to)) = (self.verts.get(va), self.verts.get(vb), self.verts.get(v2)) else {
            return self.cross_vert(va, vcva, cd);
        };
        let (a, b, to) = (&a.co, &b.co, &to.co);
        let (kind, lambda) = T::isect_seg_seg(&a.exact, &b.exact, &from.exact, &to.exact);
        // Through which end, if through one.
        let first = match kind {
            SegSeg::Cross if T::EXACT => None,
            SegSeg::Cross => {
                let len = distance_squared(a.approx, b.approx).sqrt();
                let (lambda, epsilon) = (lambda.to_f64(), self.epsilon.to_f64());
                if lambda * len <= epsilon {
                    Some(true)
                } else if (1.0 - lambda) * len <= epsilon {
                    Some(false)
                } else {
                    None
                }
            }
            SegSeg::Exact if lambda == T::from_f64(0.0) => Some(true),
            SegSeg::Exact if lambda == T::from_f64(1.0) => Some(false),
            SegSeg::Exact => None,
            // Rounding; the nearer one.
            SegSeg::None => Some(lambda <= T::from_f64(0.5)),
            SegSeg::Colinear => Some(distance_squared(a.approx, to.approx) <= distance_squared(b.approx, to.approx)),
        };
        match first {
            Some(true) => self.cross_vert(va, vcva, cd),
            Some(false) => self.cross_vert(vb, vcvb, cd),
            None => {
                if matches!(cd.at, At::Vert) {
                    cd.leave = vcva;
                }
                CrossData { at: At::Edge(lambda), vert: NONE, enter: t, leave: NONE }
            }
        }
    }

    /// `get_next_crossing_from_vert`: on from a vertex towards `v2`.
    fn next_crossing_from_vert(&self, cd: &mut CrossData<T>, v2: usize) -> Option<CrossData<T>> {
        let vcur = cd.vert;
        for t in self.around_vert(self.symedge_of_vert(vcur)) {
            let t_next = self.next(t);
            let (va, vb) = (self.vert_of(t_next), self.vert_of(self.next(t_next)));
            let orient1 = self.orient(vcur, va, v2);
            let (cur, a, to) = (self.verts.get(vcur)?, self.verts.get(va)?, self.verts.get(v2)?);
            if orient1 == Ordering::Equal && T::in_line(&cur.co, &a.co, &to.co) {
                return Some(self.cross_vert(va, t, cd));
            }
            if self.face_of(t) != self.outer_face
                && orient1 == Ordering::Greater
                && self.orient(vcur, vb, v2) == Ordering::Less
            {
                return Some(self.cross_edge(&cur.co, v2, t_next, cd));
            }
        }
        None
    }

    /// `get_next_crossing_from_edge`: on from the middle of an edge towards `v2`.
    fn next_crossing_from_edge(&self, cd: &mut CrossData<T>, lambda: &T, v2: usize) -> Option<CrossData<T>> {
        let (va, vb) = (self.vert_of(cd.enter), self.vert_of(self.next(cd.enter)));
        let co = T::interpolate(&self.verts.get(va)?.co.exact, &self.verts.get(vb)?.co.exact, lambda);
        let cur = Co::new(co);
        let se_ac = self.next(self.other(cd.enter));
        let se_cb = self.next(se_ac);
        let vc = self.vert_of(se_cb);
        Some(match T::orient2d(&cur, &self.verts.get(v2)?.co, &self.verts.get(vc)?.co) {
            Ordering::Less => self.cross_edge(&cur, v2, se_cb, cd),
            Ordering::Greater => self.cross_edge(&cur, v2, se_ac, cd),
            Ordering::Equal => CrossData { at: At::Vert, vert: vc, enter: se_cb, leave: NONE },
        })
    }

    /// The crossings of a way from `v1` to `v2`, or none when it can't be made.
    fn crossings(&mut self, v1: usize, v2: usize) -> Option<Vec<CrossData<T>>> {
        const UNREASONABLY_LARGE_CROSSINGS: usize = 100_000;
        self.visit_count += 1;
        let visit = self.visit_count;
        let mut crossings = vec![CrossData { at: At::Vert, vert: v1, enter: NONE, leave: NONE }];
        while crossings.last().is_some_and(|c| c.vert != v2) {
            let mut cd = crossings.pop()?;
            let next = match cd.at.clone() {
                At::Edge(lambda) => self.next_crossing_from_edge(&mut cd, &lambda, v2)?,
                _ => self.next_crossing_from_vert(&mut cd, v2)?,
            };
            if crossings.len() + 2 == UNREASONABLY_LARGE_CROSSINGS {
                return None;
            }
            if matches!(next.at, At::Vert) {
                let v = self.verts.get_mut(next.vert)?;
                // Only rounding leads to the same vertex again.
                if v.visit_index == visit {
                    return None;
                }
                v.visit_index = visit;
            }
            crossings.extend([cd, next]);
        }

        // Crossings of edges around a vertex that the way also goes through count as that vertex.
        for i in 2..crossings.len() {
            let (before, rest) = crossings.split_at_mut(i);
            let Some(cd) = rest.first_mut().filter(|cd| matches!(cd.at, At::Vert)) else { continue };
            let v = cd.vert;
            let mut j = i - 1;
            while j > 0 {
                let prev = before.get_mut(j)?;
                let other = match prev.at {
                    At::Vert => prev.vert != v,
                    _ => self.vert_of(prev.enter) != v && self.vert_of(self.next(prev.enter)) != v,
                };
                if other {
                    break;
                }
                prev.at = At::Gone;
                j -= 1;
            }
            if j < i - 1 {
                let prev = before.get_mut(j)?;
                if matches!(prev.at, At::Vert) {
                    prev.leave = self.symedge_between(prev.vert, v)?;
                    cd.enter = NONE;
                } else {
                    // `find_symedge_with_face`.
                    let face = self.face_of(self.other(prev.enter));
                    let mut out = self.around_vert(self.symedge_of_vert(v));
                    cd.enter = out.find(|&se| self.face_of(se) == face)?;
                }
            }
        }
        Some(crossings)
    }

    /// `add_edge_constraint`: puts an edge from `v1` to `v2` into the triangulation, cutting the
    /// constraints it crosses. Gives its pieces, from `v1` on.
    fn add_edge_constraint(&mut self, v1: usize, v2: usize, input_id: u32) -> Vec<usize> {
        if v1 == v2 {
            return Vec::new();
        }
        if let Some(se) = self.symedge_between(v1, v2) {
            self.add_edge_id(se / 2, input_id);
            return vec![se / 2];
        }
        let Some(mut crossings) = self.crossings(v1, v2) else { return Vec::new() };
        for cd in &mut crossings {
            if let At::Edge(lambda) = &cd.at
                && self.is_constrained_edge(cd.enter / 2)
            {
                let e = self.split_edge(cd.enter, lambda);
                cd.vert = self.vert_of(2 * e);
                if self.needed_ids & CDT_INTERSECTED_EDGES != 0 {
                    let first = self.edge_ids.get(cd.enter / 2).and_then(|ids| ids.0.first().copied());
                    if let Some(v) = self.verts.get_mut(cd.vert) {
                        v.intersected_edges = [first.map_or(-1, |id| id as i32), input_id as i32];
                    }
                }
            }
        }
        // Make room by deleting the other edges on the way.
        for cd in &crossings {
            if matches!(cd.at, At::Edge(_)) && !self.is_constrained_edge(cd.enter / 2) {
                self.delete_edge(cd.enter);
            }
        }
        // Put the pieces in, and triangles on their sides.
        let mut edges = Vec::new();
        let mut tstart = crossings.first().map_or(NONE, |cd| cd.leave);
        for (i, cd) in crossings.iter().enumerate().skip(1) {
            let (t, tnext) = match cd.at {
                At::Gone => continue,
                At::Edge(_) if self.is_constrained_edge(cd.enter / 2) => {
                    let t = self.symedge_of_vert(cd.vert);
                    (t, self.next(self.other(t)))
                }
                At::Edge(_) => (NONE, NONE),
                At::Vert => {
                    if cd.enter == NONE {
                        // The way goes along an edge that is there.
                        let before = crossings.get(..i).unwrap_or(&[]);
                        if let Some(prev) = before.iter().rfind(|cd| !matches!(cd.at, At::Gone)) {
                            self.add_edge_id(prev.leave / 2, input_id);
                            edges.push(prev.leave / 2);
                        }
                    }
                    (cd.enter, cd.leave)
                }
            };
            if t != NONE {
                let e = if self.vert_of(self.next(tstart)) == self.vert_of(t) {
                    tstart / 2
                } else {
                    self.add_diagonal(tstart, t)
                };
                self.add_edge_id(e, input_id);
                edges.push(e);
                self.re_delaunay_triangulate(2 * e);
                self.re_delaunay_triangulate(2 * e + 1);
            }
            if tnext != NONE {
                tstart = tnext;
            }
        }
        edges
    }

    /// The vertices of the input's points `v1` and `v2`, if there are such points.
    fn input_pair(&self, v1: i32, v2: i32) -> Option<(usize, usize)> {
        let vert = |v: i32| {
            let v = usize::try_from(v).ok().filter(|&v| v < self.input_vert_num)?;
            Some(self.resolve_merge(v))
        };
        Some((vert(v1)?, vert(v2)?))
    }

    /// `add_edge_constraints`.
    fn add_edge_constraints(&mut self, input: &CdtInput<'_, T>) {
        for (i, &[v1, v2]) in input.edges.iter().enumerate() {
            if let Some((v1, v2)) = self.input_pair(v1, v2) {
                let ids = self.needed_ids & (CDT_ORIG_EDGES | CDT_INTERSECTED_EDGES) != 0;
                self.add_edge_constraint(v1, v2, if ids { i as u32 } else { 0 });
            }
        }
        self.face_edge_offset = input.edges.len() as u32;
    }

    /// `add_face_ids`: marks what is within the edges from `fedge_start` to `fedge_end` as part of a
    /// face.
    fn add_face_ids(&mut self, start: usize, face_id: u32, fedge_start: u32, fedge_end: u32) {
        self.visit_count += 1;
        let visit = self.visit_count;
        let mut stack = vec![start];
        while let Some(se) = stack.pop() {
            let face = self.face_of(se);
            let Some(f) = self.faces.get_mut(face) else { continue };
            if f.visit_index == visit {
                continue;
            }
            f.visit_index = visit;
            f.input_ids.add(face_id);
            for se in self.around_face(se).skip(1) {
                let other = self.other(se);
                let ids = self.edge_ids.get(se / 2);
                if self.visited(self.face_of(other)) != visit
                    && !ids.is_some_and(|ids| ids.any_within(fedge_start, fedge_end))
                {
                    stack.push(other);
                }
            }
        }
    }

    /// `add_face_constraints`: how many sides of faces there were.
    fn add_face_constraints(&mut self, input: &CdtInput<'_, T>, output: CdtOutput) -> usize {
        use CdtOutput::{ConstraintsValidBmesh, ConstraintsValidBmeshWithHoles, ConstraintsValidBmeshWithHolesNonzero};
        let longest = input.faces.iter().map(|f| f.len()).max().unwrap_or(0);
        self.face_edge_offset = self.face_edge_offset.max(longest as u32);
        let orig_faces = self.needed_ids & CDT_ORIG_FACES != 0;
        let need_face_ids = orig_faces || output == ConstraintsValidBmesh;
        let skip_cw_ids = need_face_ids
            && self.needed_ids & CDT_CW_ORIG_FACES == 0
            && !matches!(
                output,
                ConstraintsValidBmesh | ConstraintsValidBmeshWithHoles | ConstraintsValidBmeshWithHolesNonzero
            );
        let mut faces_added = 0;
        let mut face_symedge = NONE;
        for (f, range) in input.faces.iter().enumerate() {
            let face = input.face_verts.get(range).unwrap_or(&[]);
            if face.len() <= 2 {
                continue;
            }
            let mut signed_area = 0.0;
            let fedge_start = (f as u32 + 1).wrapping_mul(self.face_edge_offset);
            let nexts = face.iter().skip(1).chain(face.first());
            for (i, (&v1, &v2)) in face.iter().zip(nexts).enumerate() {
                let Some((v1, v2)) = self.input_pair(v1, v2) else { continue };
                faces_added += 1;
                if skip_cw_ids && let (Some(a), Some(b)) = (self.verts.get(v1), self.verts.get(v2)) {
                    let ([ax, ay], [bx, by]) = (a.co.approx, b.co.approx);
                    signed_area += ax * by - ay * bx;
                }
                let edges = self.add_edge_constraint(v1, v2, fedge_start.wrapping_add(i as u32));
                let Some(&first) = edges.first() else { continue };
                face_symedge = if self.vert_of(2 * first) == v1 { 2 * first } else { 2 * first + 1 };
                let mut vert = v1;
                for e in edges {
                    let (from, to) = (self.vert_of(2 * e), self.vert_of(2 * e + 1));
                    let along = from == vert;
                    vert = if along { to } else { from };
                    if let Some(map) = &mut self.boundary_count {
                        *map.entry(e).or_default() += 1;
                    }
                    if let Some(map) = &mut self.edge_winding {
                        *map.entry(e).or_default() += if along { 1 } else { -1 };
                    }
                }
            }
            let fedge_end = fedge_start.wrapping_add(face.len() as u32 - 1);
            if face_symedge != NONE && need_face_ids && (!skip_cw_ids || signed_area >= 0.0) {
                self.add_face_ids(face_symedge, if orig_faces { f as u32 } else { 0 }, fedge_start, fedge_end);
            }
        }
        faces_added
    }

    /// `dissolve_symedge`: deletes an edge, keeping each face's and the outside's half edge right.
    fn dissolve_symedge(&mut self, mut se: usize) {
        let mut symse = self.other(se);
        if self.face_of(symse) == self.outer_face {
            se = self.other(se);
            symse = self.other(se);
        }
        let outer = self.symedge_of_face(self.outer_face);
        if outer == se || outer == symse {
            let on = self.next(self.next(se));
            self.set_symedge_of_face(self.outer_face, if on == se { NONE } else { on });
        } else {
            let v1_isolated = self.next(symse) == se;
            let v2_isolated = self.next(se) == symse;
            for (se, isolated) in [(se, v2_isolated), (symse, v1_isolated)] {
                let face = self.face_of(se);
                if self.symedge_of_face(face) == se {
                    self.set_symedge_of_face(face, if isolated { self.prev(se) } else { self.next(se) });
                }
            }
        }
        self.delete_edge(se);
    }

    /// `remove_non_constraint_edges`.
    fn remove_non_constraint_edges(&mut self) {
        for e in 0..self.edge_ids.len() {
            if !self.is_deleted_edge(e) && !self.is_constrained_edge(e) {
                self.dissolve_symedge(2 * e);
            }
        }
    }

    /// `remove_non_constraint_edges_leave_valid_bmesh`: the shortest first, as the original.
    fn remove_non_constraint_edges_leave_valid_bmesh(&mut self, use_hole_status: bool) {
        let mut edges: Vec<(f64, [usize; 2], usize)> = (0..self.edge_ids.len())
            .filter(|&e| !self.is_deleted_edge(e) && !self.is_constrained_edge(e))
            .map(|e| {
                let (a, b) = (self.vert_of(2 * e), self.vert_of(2 * e + 1));
                let co = |v: usize| self.verts.get(v).map_or([0.0; 2], |v| v.co.approx);
                (distance_squared(co(a), co(b)), [a.min(b), a.max(b)], e)
            })
            .collect();
        edges.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(Ordering::Equal).then(a.1.cmp(&b.1)));
        for (_, _, e) in edges {
            let se = 2 * e;
            let (left, right) = (self.face_of(se), self.face_of(self.other(se)));
            let is_output = |f: usize| {
                let is = |f: &CdtFace| if use_hole_status { !f.hole } else { !f.input_ids.0.is_empty() };
                self.faces.get(f).is_some_and(is)
            };
            let inside = left != self.outer_face && right != self.outer_face;
            // Does the other face touch this one anywhere else?
            let touches = |se2: usize| {
                let v = self.vert_of(se2);
                self.face_of(self.other(se2)) == right
                    || (v != self.vert_of(self.next(se))
                        && self.around_vert(self.symedge_of_vert(v)).any(|s| self.face_of(s) == right))
            };
            let keep = inside && (is_output(left) || is_output(right)) && self.around_face(se).skip(1).any(touches);
            if !keep {
                self.dissolve_symedge(se);
            }
        }
    }

    /// `remove_outer_edges_until_constraints`.
    fn remove_outer_edges_until_constraints(&mut self) {
        self.visit_count += 1;
        let visit = self.visit_count;
        self.visit(self.outer_face, visit);
        let mut stack = Vec::new();
        for se in self.around_face(self.symedge_of_face(self.outer_face)) {
            let face = self.face_of(self.other(se));
            if !self.is_constrained_edge(se / 2) && self.visited(face) != visit {
                stack.push(face);
            }
        }
        while let Some(f) = stack.pop() {
            if self.visited(f) == visit {
                continue;
            }
            self.visit(f, visit);
            let mut to_dissolve = Vec::new();
            for se in self.around_face(self.symedge_of_face(f)) {
                if !self.is_constrained_edge(se / 2) {
                    let face = self.face_of(self.other(se));
                    if self.visited(face) == visit {
                        to_dissolve.push(se);
                    } else {
                        stack.push(face);
                    }
                }
            }
            while let Some(se) = to_dissolve.pop() {
                if self.next(se) != NONE {
                    self.dissolve_symedge(se);
                }
            }
        }
    }

    /// `remove_faces_in_holes`.
    fn remove_faces_in_holes(&mut self) {
        for f in 0..self.faces.len() {
            let Some(face) = self.faces.get_mut(f).filter(|f| !f.deleted && f.hole) else { continue };
            face.deleted = true;
            let start = face.symedge;
            let around: Vec<usize> = self.around_face(start).collect();
            for se in around {
                if !self.is_constrained_edge(se / 2) {
                    self.set_next(se, NONE);
                }
            }
        }
    }

    /// The walk both hole rules share: numbers the runs of faces that no constraint parts in
    /// `visit_index`, and gives what is known of each from where it meets the outside. `border` sees
    /// each half edge there, with that value and a flag of its own.
    fn number_regions(&mut self, border: impl Fn(&Self, usize, &mut (Option<i32>, bool))) -> Vec<Option<i32>> {
        for f in &mut self.faces {
            f.visit_index = VISIT_INDEX_UNVISITED;
        }
        self.visit(self.outer_face, VISIT_INDEX_OUTER_FACE);
        let untouched =
            |s: &Self, f: usize| s.faces.get(f).is_some_and(|f| !f.deleted && f.visit_index == VISIT_INDEX_UNVISITED);
        let mut regions = Vec::new();
        for first in 0..self.faces.len() {
            if !untouched(self, first) || self.symedge_of_face(first) == NONE {
                continue;
            }
            let region = regions.len() as i32;
            self.visit(first, region);
            let mut value = (None, false);
            let mut stack = vec![first];
            while let Some(f) = stack.pop() {
                let start = self.symedge_of_face(f);
                let mut se = start;
                while se != NONE {
                    let neighbor = self.face_of(self.other(se));
                    if neighbor == self.outer_face {
                        border(self, se, &mut value);
                    } else if !self.is_constrained_edge(se / 2) && untouched(self, neighbor) {
                        self.visit(neighbor, region);
                        stack.push(neighbor);
                    }
                    se = self.next(se);
                    if se == start {
                        break;
                    }
                }
            }
            regions.push(value.0);
        }
        self.visit_count = regions.len() as i32;
        regions
    }

    /// `flood_fill_region_values`: from the runs whose value is known over constraints to the others.
    /// `step` is what a constraint changes, going from its first half edge's side to the other, and
    /// back.
    fn flood_fill_regions(
        &self,
        regions: &mut [Option<i32>],
        step: impl Fn(usize) -> [i32; 2],
        combine: impl Fn(i32, i32) -> i32,
    ) {
        let mut known = HashSet::new();
        let mut neighbors: Vec<Vec<(usize, i32)>> = vec![Vec::new(); regions.len()];
        for e in 0..self.edge_ids.len() {
            if self.is_deleted_edge(e) || !self.is_constrained_edge(e) {
                continue;
            }
            let [a, b] = [2 * e, 2 * e + 1].map(|se| usize::try_from(self.visited(self.face_of(se))).ok());
            let (Some(a), Some(b)) = (a, b) else { continue };
            if a == b {
                continue;
            }
            let [there, back] = step(e);
            for (from, to, value) in [(a, b, there), (b, a, back)] {
                if known.insert((from, to))
                    && let Some(n) = neighbors.get_mut(from)
                {
                    n.push((to, value));
                }
            }
        }
        let mut stack: Vec<usize> = regions.iter().enumerate().filter(|(_, v)| v.is_some()).map(|(r, _)| r).collect();
        while let Some(r) = stack.pop() {
            let Some(value) = regions.get(r).copied().flatten() else { continue };
            for &(to, change) in neighbors.get(r).into_iter().flatten() {
                if let Some(v) = regions.get_mut(to).filter(|v| v.is_none()) {
                    *v = Some(combine(value, change));
                    stack.push(to);
                }
            }
        }
    }

    /// `detect_holes_with_fillrule_even_odd` and `detect_holes_with_fillrule_nonzero`.
    fn detect_holes(&mut self, nonzero: bool) {
        let of =
            |map: &Option<HashMap<usize, i32>>, e: usize| map.as_ref().and_then(|m| m.get(&e)).copied().unwrap_or(0);
        let mut regions = self.number_regions(|s, se, (value, found)| {
            if !nonzero {
                let flip = of(&s.boundary_count, se / 2) & 1;
                *value = Some(if value.is_none_or(|v| v == flip) { flip } else { 1 });
            } else if !s.is_constrained_edge(se / 2) {
                value.get_or_insert(0);
            } else if !std::mem::replace(found, true) {
                // The first constraint decides.
                let winding = of(&s.edge_winding, se / 2);
                *value = Some(if se % 2 == 0 { winding } else { -winding });
            }
        });
        if nonzero {
            let step = |e: usize| {
                let winding = of(&self.edge_winding, e);
                [-winding, winding]
            };
            self.flood_fill_regions(&mut regions, step, |cur, delta| cur + delta);
        } else {
            let step = |e: usize| [of(&self.boundary_count, e) & 1; 2];
            self.flood_fill_regions(&mut regions, step, |cur, flip| cur ^ flip);
        }
        for f in &mut self.faces {
            if let Ok(r) = usize::try_from(f.visit_index) {
                let value = regions.get(r).copied().flatten();
                f.hole = if nonzero { value.unwrap_or(0) == 0 } else { value != Some(1) };
            }
        }
    }

    /// `prepare_cdt_for_output`.
    fn prepare_for_output(&mut self, output: CdtOutput) {
        for se in 0..self.sym.len() {
            let face = self.face_of(se);
            if !self.is_deleted_edge(se / 2) && self.symedge_of_face(face) == NONE {
                self.set_symedge_of_face(face, se);
            }
        }
        match output {
            CdtOutput::Full => {}
            CdtOutput::Constraints => self.remove_non_constraint_edges(),
            CdtOutput::ConstraintsValidBmesh => self.remove_non_constraint_edges_leave_valid_bmesh(false),
            CdtOutput::Inside => self.remove_outer_edges_until_constraints(),
            CdtOutput::InsideWithHoles | CdtOutput::InsideWithHolesNonzero => {
                self.detect_holes(output == CdtOutput::InsideWithHolesNonzero);
                self.remove_outer_edges_until_constraints();
                self.remove_faces_in_holes();
            }
            CdtOutput::ConstraintsValidBmeshWithHoles | CdtOutput::ConstraintsValidBmeshWithHolesNonzero => {
                self.detect_holes(output == CdtOutput::ConstraintsValidBmeshWithHolesNonzero);
                self.remove_outer_edges_until_constraints();
                self.remove_non_constraint_edges_leave_valid_bmesh(true);
                self.remove_faces_in_holes();
            }
        }
    }

    /// The numbers the vertices get in the result; one that stands for others gives them its own.
    fn output_numbers(&self) -> Vec<i32> {
        let mut n = 0;
        let mut numbers: Vec<i32> = Vec::with_capacity(self.verts.len());
        for v in &self.verts {
            numbers.push(n);
            n += i32::from(v.merge_to == NONE);
        }
        for (i, v) in self.verts.iter().enumerate() {
            if let Some(to) = numbers.get(v.merge_to).copied()
                && let Some(m) = numbers.get_mut(i)
            {
                *m = to;
            }
        }
        numbers
    }

    /// The points of the input at each vertex: its own first.
    fn vert_orig(&self) -> Vec<Vec<u32>> {
        let mut orig = vec![Vec::new(); self.verts.len()];
        for own in [true, false] {
            for (i, v) in self.verts.iter().enumerate().take(self.input_vert_num) {
                let to = if v.merge_to == NONE { i } else { v.merge_to };
                if (to == i) == own
                    && let Some(ids) = orig.get_mut(to)
                {
                    ids.push(i as u32);
                }
            }
        }
        let kept = orig.into_iter().zip(&self.verts).filter(|(_, v)| v.merge_to == NONE);
        kept.map(|(ids, _)| ids).collect()
    }

    /// `get_cdt_output`.
    fn into_result(mut self, output: CdtOutput) -> CdtResult<T> {
        if !self.edge_ids.is_empty() {
            self.prepare_for_output(output);
        }
        let needs = |ids: u32| self.needed_ids & ids != 0;
        let numbers = self.output_numbers();
        let vert = |se: usize| numbers.get(self.vert_of(se)).copied().unwrap_or(0);
        let kept = || self.verts.iter().filter(|v| v.merge_to == NONE);
        let edges = || (0..self.edge_ids.len()).filter(|&e| !self.is_deleted_edge(e));
        let faces = || {
            let all = self.faces.iter().enumerate();
            all.filter(|(i, f)| !f.deleted && *i != self.outer_face).map(|(_, f)| f)
        };
        let mut result = CdtResult {
            verts: kept().map(|v| v.co.exact.clone()).collect(),
            edges: edges().map(|e| [vert(2 * e), vert(2 * e + 1)]).collect(),
            faces: faces().map(|f| self.around_face(f.symedge).map(vert).collect()).collect(),
            vert_orig: Vec::new(),
            edge_orig: Vec::new(),
            intersected_edges_orig: Vec::new(),
            face_orig: Vec::new(),
            face_edge_offset: self.face_edge_offset,
        };
        if needs(CDT_ORIG_VERTS) {
            result.vert_orig = self.vert_orig();
        }
        if needs(CDT_ORIG_EDGES) {
            result.edge_orig = edges().filter_map(|e| Some(self.edge_ids.get(e)?.0.clone())).collect();
        }
        if needs(CDT_INTERSECTED_EDGES) {
            result.intersected_edges_orig = kept().map(|v| v.intersected_edges).collect();
        }
        if needs(CDT_ORIG_FACES) {
            result.face_orig = faces().map(|f| f.input_ids.0.clone()).collect();
        }
        result
    }
}

/// `delaunay_2d_calc`.
pub fn delaunay_2d_calc<T: Number>(input: &CdtInput<'_, T>, mut output: CdtOutput) -> CdtResult<T> {
    use CdtOutput::{Constraints, Full, Inside};
    let mut cdt = Cdt::new(input);
    match output {
        CdtOutput::InsideWithHolesNonzero | CdtOutput::ConstraintsValidBmeshWithHolesNonzero => {
            cdt.edge_winding = Some(HashMap::new());
        }
        CdtOutput::InsideWithHoles | CdtOutput::ConstraintsValidBmeshWithHoles => {
            cdt.boundary_count = Some(HashMap::new());
        }
        _ => {}
    }
    cdt.initial_triangulation();
    cdt.add_edge_constraints(input);
    if cdt.add_face_constraints(input, output) == 0 && !matches!(output, Full | Inside | Constraints) {
        output = Inside;
    }
    cdt.into_result(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calc(verts: &[[f64; 2]], edges: &[[i32; 2]], faces: &[&[i32]], output: CdtOutput) -> CdtResult<f64> {
        let offsets: Vec<i32> = std::iter::once(0)
            .chain(faces.iter().scan(0, |at, f| {
                *at += f.len() as i32;
                Some(*at)
            }))
            .collect();
        let input = CdtInput {
            verts,
            edges,
            faces: OffsetIndices::new(&offsets),
            face_verts: &faces.concat(),
            epsilon: 1e-5,
            needed_ids: CDT_ORIG_VERTS | CDT_ORIG_EDGES | CDT_ORIG_FACES | CDT_INTERSECTED_EDGES,
        };
        delaunay_2d_calc(&input, output)
    }

    fn area(r: &CdtResult<f64>) -> f64 {
        let co = |v: i32| r.verts[v as usize];
        let cross = |[ax, ay]: [f64; 2], [bx, by]: [f64; 2]| ax * by - ay * bx;
        let of = |f: &Vec<i32>| -> f64 {
            (0..f.len()).map(|i| cross(co(f[i]), co(f[(i + 1) % f.len()]))).sum::<f64>() / 2.0
        };
        r.faces.iter().map(of).sum()
    }

    #[test]
    fn nothing_and_next_to_nothing() {
        for output in [CdtOutput::Full, CdtOutput::Inside, CdtOutput::InsideWithHoles, CdtOutput::Constraints] {
            assert_eq!(calc(&[], &[], &[], output), CdtResult { ..Default::default() });
            let one = calc(&[[1.0, 2.0]; 3], &[[0, 1]], &[&[0, 1, 2]], output);
            assert_eq!((one.verts.len(), one.faces.len(), &one.vert_orig), (1, 0, &vec![vec![0, 1, 2]]));
            // Numbers of points that aren't there do nothing.
            let two = calc(&[[0.0, 0.0], [1.0, 0.0]], &[[0, 7], [-1, 1]], &[&[0, 1, 9]], output);
            assert_eq!(two.faces.len(), 0);
        }
    }

    #[test]
    fn crossing_edges_meet_in_a_vertex() {
        let r = calc(&[[0.0, 0.0], [2.0, 2.0], [0.0, 2.0], [2.0, 0.0]], &[[0, 1], [2, 3]], &[], CdtOutput::Full);
        assert_eq!((r.verts.len(), r.edges.len(), r.faces.len()), (5, 8, 4));
        assert_eq!(r.verts[4], [1.0, 1.0]);
        assert_eq!(r.intersected_edges_orig[4], [0, 1]);
        assert_eq!(r.edge_orig.iter().filter(|ids| **ids == [0]).count(), 2);
    }

    #[test]
    fn holes_by_either_rule() {
        let square = |x: f64, y: f64, s: f64| [[x, y], [x + s, y], [x + s, y + s], [x, y + s]];
        let verts = [square(0.0, 0.0, 4.0), square(1.0, 1.0, 1.0)].concat();
        let (outer, same, back): (&[i32], &[i32], &[i32]) = (&[0, 1, 2, 3], &[4, 5, 6, 7], &[7, 6, 5, 4]);
        for (inner, output, want) in [
            (same, CdtOutput::InsideWithHoles, 15.0),
            (back, CdtOutput::InsideWithHoles, 15.0),
            (same, CdtOutput::InsideWithHolesNonzero, 16.0),
            (back, CdtOutput::InsideWithHolesNonzero, 15.0),
            (same, CdtOutput::ConstraintsValidBmeshWithHoles, 15.0),
            (back, CdtOutput::ConstraintsValidBmeshWithHolesNonzero, 15.0),
            (same, CdtOutput::Inside, 16.0),
        ] {
            let r = calc(&verts, &[], &[outer, inner], output);
            assert_eq!(area(&r), want, "{output:?}");
        }
    }

    /// No point is inside the circle through a triangle, and the triangles fill the hull.
    #[test]
    fn points_alone_are_delaunay() {
        let mut seed = 5_u32;
        let mut number = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            f64::from((seed >> 8) % 4096) / 4096.0
        };
        let verts: Vec<[f64; 2]> = (0..200).map(|_| [number(), number()]).collect();
        let r = calc(&verts, &[], &[], CdtOutput::Full);
        assert_eq!(r.verts.len() + r.faces.len() - 1, r.edges.len());
        let co = |v: i32| Co::new(r.verts[v as usize]);
        for f in &r.faces {
            let [a, b, c] = [co(f[0]), co(f[1]), co(f[2])];
            assert_eq!((f.len(), f64::orient2d(&a, &b, &c)), (3, Ordering::Greater));
            assert!(r.verts.iter().all(|&p| f64::incircle(&a, &b, &c, &Co::new(p)) != Ordering::Greater));
        }
    }
}
