// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/scanfill.cc and scanfill_utils.cc (v5.3.1).

//! Fills outlines with triangles by a line that sweeps over them from the top down: outlines may
//! have holes in them and need not be in order, but must not cross themselves (see
//! [`ScanFillContext::calc_self_isect`]).

use crate::math_geom::{
    add_newell_cross, axis_dominant_v3_to_m3_negate, dist_squared_to_line_v2, isect_seg_seg_v2_point,
};
use crate::math_vector::{compare, cos_v2v2v2, len_squared_v2v2, normalize_v3};
use crate::sort::qsort;
use std::cmp::Ordering;
use std::collections::HashMap;

const SF_EPSILON: f32 = 0.000_03;
const SF_EPSILON_SQ: f32 = SF_EPSILON * SF_EPSILON;

/// No vertex or edge.
const NONE: usize = usize::MAX;

/// `SF_POLY_UNSET`: adding one gives 0, for callers that number their outlines.
pub const SF_POLY_UNSET: u16 = u16::MAX;

// `BLI_SCANFILL_CALC_*`.
/// Points in the same place become one. The edges must be in order.
pub const SCANFILL_CALC_REMOVE_DOUBLES: u32 = 1 << 1;
/// Find out which vertices belong to the same outline.
pub const SCANFILL_CALC_POLYS: u32 = 1 << 2;
/// Outlines within others are holes.
pub const SCANFILL_CALC_HOLES: u32 = 1 << 3;
/// Leave out loose edges, and join ends to what they touch.
pub const SCANFILL_CALC_LOOSE: u32 = 1 << 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VertFlag {
    New,
    Available,
    ZeroLen,
}

/// `ScanFillVert`.
#[derive(Clone, Copy, Debug)]
struct ScanFillVert {
    co: [f32; 3],
    /// On the plane that gets filled.
    xy: [f32; 2],
    poly_nr: u16,
    /// How many edges use it.
    edge_count: u8,
    f: VertFlag,
    /// `tmp.v`: the vertex at the same place that it became.
    same: usize,
    /// `V_ISISECT`.
    is_isect: bool,
    /// Whether an edge uses it, for `calc_self_isect`.
    used: bool,
}

const NO_VERT: ScanFillVert = ScanFillVert {
    co: [0.0; 3],
    xy: [0.0; 2],
    poly_nr: SF_POLY_UNSET,
    edge_count: 0,
    f: VertFlag::New,
    same: NONE,
    is_isect: false,
    used: false,
};

/// `ScanFillEdge`, in one [`EdgeList`] at a time.
#[derive(Clone, Copy, Debug)]
struct ScanFillEdge {
    v1: usize,
    v2: usize,
    poly_nr: u16,
    /// `SF_EDGE_INTERNAL`: made by the filling.
    internal: bool,
    /// `E_ISDELETE`.
    is_delete: bool,
    prev: usize,
    next: usize,
}

const NO_EDGE: ScanFillEdge = ScanFillEdge {
    v1: NONE,
    v2: NONE,
    poly_nr: SF_POLY_UNSET,
    internal: false,
    is_delete: false,
    prev: NONE,
    next: NONE,
};

/// A list of edges, linked through them.
#[derive(Clone, Copy, Debug)]
struct EdgeList {
    first: usize,
    last: usize,
}

const EMPTY: EdgeList = EdgeList { first: NONE, last: NONE };

/// `ScanFillVertLink`: a vertex, with the edges down from it from left to right.
#[derive(Clone, Copy, Debug)]
struct VertLink {
    vert: usize,
    xy: [f32; 2],
    edges: EdgeList,
}

/// `PolyFill`.
#[derive(Clone, Copy, Debug)]
struct PolyFill {
    edges: usize,
    verts: usize,
    min_xy: [f32; 2],
    max_xy: [f32; 2],
    nr: u16,
    /// `SF_POLY_VALID`: some vertex has more than two edges.
    valid: bool,
}

/// `vergscdata`: from the top down, from left to right.
fn scan_order(a: [f32; 2], b: [f32; 2]) -> Ordering {
    let order = |a: f32, b: f32| a.partial_cmp(&b).unwrap_or(Ordering::Equal);
    order(b[1], a[1]).then(order(a[0], b[0]))
}

/// `testedgeside`: whether `v3` is on the inner side of the line from `v1` to `v2`.
fn testedgeside(v1: [f32; 2], v2: [f32; 2], v3: [f32; 2]) -> bool {
    let inp = (v2[0] - v1[0]) * (v1[1] - v3[1]) + (v1[1] - v2[1]) * (v1[0] - v3[0]);
    !(inp < 0.0 || (inp == 0.0 && (v1 == v3 || v2 == v3)))
}

/// `boundisect`.
fn boundisect(pf2: &PolyFill, pf1: &PolyFill) -> bool {
    pf1.edges != 0
        && pf2.edges != 0
        && !(pf2.max_xy[0] < pf1.min_xy[0]
            || pf2.max_xy[1] < pf1.min_xy[1]
            || pf2.min_xy[0] > pf1.max_xy[0]
            || pf2.min_xy[1] > pf1.max_xy[1])
}

/// `ScanFillContext`: what to fill, and the triangles.
#[derive(Clone, Debug)]
pub struct ScanFillContext {
    verts: Vec<ScanFillVert>,
    edges: Vec<ScanFillEdge>,
    /// `fillvertbase`.
    vert_order: Vec<usize>,
    /// `filledgebase`.
    edge_list: EdgeList,
    /// The triangles, as numbers of the vertices in the order they were added.
    pub faces: Vec<[usize; 3]>,
    /// The outline that what gets added next belongs to: add one before each, and the filling need
    /// not find out by itself.
    pub poly_nr: u16,
}

impl Default for ScanFillContext {
    fn default() -> Self {
        Self::new()
    }
}

impl ScanFillContext {
    /// `BLI_scanfill_begin`.
    #[must_use]
    pub fn new() -> Self {
        ScanFillContext {
            verts: Vec::new(),
            edges: Vec::new(),
            vert_order: Vec::new(),
            edge_list: EMPTY,
            faces: Vec::new(),
            poly_nr: SF_POLY_UNSET,
        }
    }

    /// `BLI_scanfill_vert_add`: the vertex's number.
    pub fn vert_add(&mut self, co: [f32; 3]) -> usize {
        self.verts.push(ScanFillVert { co, poly_nr: self.poly_nr, ..NO_VERT });
        self.vert_order.push(self.verts.len() - 1);
        self.verts.len() - 1
    }

    /// `BLI_scanfill_edge_add`, between two vertices that were added.
    pub fn edge_add(&mut self, v1: usize, v2: usize) {
        let e = self.new_edge(v1, v2);
        self.add_edge_last(e);
    }

    /// Where a vertex is. The filling adds none, but [`Self::calc_self_isect`] does.
    #[must_use]
    pub fn vert_co(&self, v: usize) -> Option<[f32; 3]> {
        self.verts.get(v).map(|v| v.co)
    }

    /// The vertices' numbers in the order the filling left them, outline by outline.
    #[must_use]
    pub fn vert_order(&self) -> &[usize] {
        &self.vert_order
    }

    /// An edge that is in no list yet.
    fn new_edge(&mut self, v1: usize, v2: usize) -> usize {
        self.edges.push(ScanFillEdge { v1, v2, poly_nr: self.poly_nr, ..NO_EDGE });
        self.edges.len() - 1
    }

    /// Puts an edge at the end of the main list.
    fn add_edge_last(&mut self, e: usize) {
        let mut list = self.edge_list;
        self.add_tail(&mut list, e);
        self.edge_list = list;
    }

    fn v(&self, v: usize) -> ScanFillVert {
        self.verts.get(v).copied().unwrap_or(NO_VERT)
    }

    fn e(&self, e: usize) -> ScanFillEdge {
        self.edges.get(e).copied().unwrap_or(NO_EDGE)
    }

    fn xy(&self, v: usize) -> [f32; 2] {
        self.v(v).xy
    }

    fn change_vert(&mut self, v: usize, f: impl FnOnce(&mut ScanFillVert)) {
        if let Some(v) = self.verts.get_mut(v) {
            f(v);
        }
    }

    fn change_edge(&mut self, e: usize, f: impl FnOnce(&mut ScanFillEdge)) {
        if let Some(e) = self.edges.get_mut(e) {
            f(e);
        }
    }

    /// Adds to the edge counts of an edge's vertices.
    fn count_edge(&mut self, e: usize, by: i8) {
        let ScanFillEdge { v1, v2, .. } = self.e(e);
        for v in [v1, v2] {
            self.change_vert(v, |v| v.edge_count = v.edge_count.wrapping_add_signed(by));
        }
    }

    /// `BLI_remlink`.
    fn remove(&mut self, list: &mut EdgeList, e: usize) {
        let ScanFillEdge { prev, next, .. } = self.e(e);
        self.change_edge(next, |n| n.prev = prev);
        self.change_edge(prev, |p| p.next = next);
        if list.last == e {
            list.last = prev;
        }
        if list.first == e {
            list.first = next;
        }
    }

    /// `BLI_addtail`.
    fn add_tail(&mut self, list: &mut EdgeList, e: usize) {
        self.insert_before(list, NONE, e);
    }

    /// `BLI_insertlinkbefore`; before none is at the end.
    fn insert_before(&mut self, list: &mut EdgeList, next: usize, e: usize) {
        let prev = if next == NONE { list.last } else { self.e(next).prev };
        self.change_edge(e, |e| (e.prev, e.next) = (prev, next));
        self.change_edge(prev, |p| p.next = e);
        self.change_edge(next, |n| n.prev = e);
        if list.first == next {
            list.first = e;
        }
        if next == NONE {
            list.last = e;
        }
    }

    /// `BLI_movelisttolist`.
    fn append(&mut self, to: &mut EdgeList, from: EdgeList) {
        if from.first == NONE {
            return;
        }
        if to.first == NONE {
            *to = from;
            return;
        }
        self.change_edge(to.last, |e| e.next = from.first);
        self.change_edge(from.first, |e| e.prev = to.last);
        to.last = from.last;
    }

    /// The edges of a list, which may change while they are gone through.
    fn edges_of(&self, list: EdgeList) -> Vec<usize> {
        let next = |&e: &usize| Some(self.e(e).next).filter(|&n| n != NONE);
        std::iter::successors(Some(list.first).filter(|&e| e != NONE), next).collect()
    }

    /// `addedgetoscanvert`: puts an edge among those of its upper vertex, unless there is one to the
    /// same lower vertex.
    fn add_edge_to_scan_vert(&mut self, list: &mut EdgeList, e: usize) -> bool {
        let ScanFillEdge { v1, v2, .. } = self.e(e);
        let [x, y] = self.xy(v1);
        let slope = |s: &Self, v2: usize| {
            let [x2, y2] = s.xy(v2);
            let fac = y2 - y;
            if fac == 0.0 { 1.0e10 * (x2 - x) } else { (x - x2) / fac }
        };
        let fac1 = slope(self, v2);
        let mut ed = list.first;
        while ed != NONE {
            let other = self.e(ed);
            if other.v2 == v2 {
                return false;
            }
            if slope(self, other.v2) > fac1 {
                break;
            }
            ed = other.next;
        }
        self.insert_before(list, ed, e);
        true
    }

    /// `addedgetoscanlist`: turns an edge to go down (or right) and puts it among those of its upper
    /// vertex. When there is one like it already, gives that vertex's place.
    fn add_edge_to_scan_list(&mut self, scdata: &mut [VertLink], e: usize) -> Option<usize> {
        let ScanFillEdge { v1, v2, .. } = self.e(e);
        let ([x1, y1], [x2, y2]) = (self.xy(v1), self.xy(v2));
        let turn = if y1 == y2 { x1 > x2 } else { y1 < y2 };
        if turn {
            self.change_edge(e, |e| (e.v1, e.v2) = (v2, v1));
        }
        let top = self.xy(if turn { v2 } else { v1 });
        let at = scdata.binary_search_by(|sc| scan_order(sc.xy, top)).ok()?;
        let sc = scdata.get_mut(at)?;
        (!self.add_edge_to_scan_vert(&mut sc.edges, e)).then_some(at)
    }

    /// `testvertexnearedge`: joins loose ends to what they lie on.
    fn join_loose_ends(&mut self) {
        for v in self.vert_order.clone() {
            let vert = self.v(v);
            if vert.edge_count != 1 {
                continue;
            }
            // Its only edge, turned to end there.
            let all = self.edges_of(self.edge_list);
            let Some(&ed1) = all.iter().find(|&&e| self.e(e).v1 == v || self.e(e).v2 == v) else { continue };
            if self.e(ed1).v1 == v {
                self.change_edge(ed1, |e| (e.v1, e.v2) = (e.v2, v));
            }
            for e in all {
                let edge = self.e(e);
                if edge.v1 == v || edge.v2 == v || vert.poly_nr != edge.poly_nr {
                    continue;
                }
                let (a, b) = (self.xy(edge.v1), self.xy(edge.v2));
                let near = |xy: [f32; 2]| compare(vert.xy, xy, SF_EPSILON);
                let touched = if near(a) {
                    Some(edge.v1)
                } else if near(b) {
                    Some(edge.v2)
                } else {
                    None
                };
                if let Some(to) = touched {
                    self.change_edge(ed1, |e| e.v2 = to);
                    self.change_vert(to, |v| v.edge_count = v.edge_count.wrapping_add(1));
                    self.change_vert(v, |v| v.edge_count = 0);
                    break;
                }
                // `boundinsideEV`.
                let within = |a: f32, b: f32, x: f32| if a < b { x >= a && x <= b } else { x >= b && x <= a };
                if within(a[0], b[0], vert.xy[0])
                    && within(a[1], b[1], vert.xy[1])
                    && dist_squared_to_line_v2(a, b, vert.xy) < SF_EPSILON_SQ
                {
                    // Cut the edge in two there.
                    let new = self.new_edge(edge.v1, v);
                    self.add_edge_last(new);
                    self.change_edge(new, |e| e.poly_nr = edge.poly_nr);
                    self.change_edge(e, |e| e.v1 = v);
                    self.change_vert(v, |v| v.edge_count = 3);
                    break;
                }
            }
        }
    }

    /// Follows a vertex to the one at the same place that stands for it.
    fn resolve_same(&self, from: usize) -> usize {
        let mut v = from;
        while self.v(v).f == VertFlag::ZeroLen {
            let same = self.v(v).same;
            if same == from || same == v || same == NONE {
                break;
            }
            v = same;
        }
        v
    }

    /// Marks vertices that an edge joins to another at the same place, and which that is.
    fn find_doubles(&mut self) {
        for e in self.edges_of(self.edge_list) {
            let ScanFillEdge { v1, v2, .. } = self.e(e);
            let (a, b) = (self.v(v1), self.v(v2));
            if a.xy != b.xy {
                continue;
            }
            let (to, same) = match (a.f == VertFlag::ZeroLen, b.f == VertFlag::ZeroLen) {
                (true, false) => (v2, a.same),
                (_, true) => (v1, b.same),
                (false, false) => (v2, v1),
            };
            self.change_vert(to, |v| (v.f, v.same) = (VertFlag::ZeroLen, same));
        }
    }

    /// `scanfill`: fills the outlines of one kind, which are the only ones in the lists.
    fn scanfill(&mut self, pf: &PolyFill, flag: u32) -> usize {
        let remove_doubles = flag & SCANFILL_CALC_REMOVE_DOUBLES != 0;
        if remove_doubles {
            self.find_doubles();
        }
        let mut scdata = Vec::with_capacity(pf.verts);
        for &v in &self.vert_order {
            if let Some(vert) = self.verts.get_mut(v)
                && vert.poly_nr == pf.nr
                && vert.f != VertFlag::ZeroLen
            {
                vert.f = VertFlag::New;
                scdata.push(VertLink { vert: v, xy: vert.xy, edges: EMPTY });
            }
        }
        // Vertices in the same place end up in the order that the C library leaves them in.
        qsort(&mut scdata, &mut |a, b| scan_order(a.xy, b.xy));
        let verts = scdata.len();

        let all = self.edges_of(self.edge_list);
        self.edge_list = EMPTY;
        for e in all {
            let ScanFillEdge { mut v1, mut v2, .. } = self.e(e);
            if remove_doubles {
                (v1, v2) = (self.resolve_same(v1), self.resolve_same(v2));
                self.change_edge(e, |e| (e.v1, e.v2) = (v1, v2));
            }
            if v1 != v2 {
                self.add_edge_to_scan_list(&mut scdata, e);
            }
        }

        // Every edge is the side of one triangle only.
        let twoconnected = !pf.valid;
        let maxface = if flag & SCANFILL_CALC_HOLES != 0 { 2 * verts } else { verts.wrapping_sub(2) };
        let mut totface = 0;
        // The finished edges.
        let mut done = EMPTY;
        'verts: for a in 0..verts {
            let Some(mut list) = scdata.get(a).map(|sc| sc.edges) else { break };
            for e in self.edges_of(list) {
                let ScanFillEdge { v1, v2, .. } = self.e(e);
                if self.v(v1).edge_count == 1 || self.v(v2).edge_count == 1 {
                    self.drop_loose_edge(&mut list, &mut done, e);
                } else {
                    self.change_vert(v2, |v| v.f = VertFlag::Available);
                }
            }
            while list.first != NONE {
                let ed1 = list.first;
                let ed2 = self.e(ed1).next;
                if totface >= maxface {
                    break 'verts;
                }
                if ed2 == NONE {
                    self.finish_edge(&mut list, &mut done, ed1);
                } else {
                    // A triangle of the two leftmost edges, unless a vertex is in it.
                    let (v1, v2, v3) = (self.e(ed1).v2, self.e(ed1).v1, self.e(ed2).v2);
                    if v1 == v2 || v2 == v3 {
                        break;
                    }
                    if let Some(best) = self.vert_inside(&scdata, a, [v1, v2, v3]) {
                        let ed3 = self.new_internal_edge(v2, best);
                        self.insert_before(&mut list, ed2, ed3);
                        self.change_vert(best, |v| v.f = VertFlag::Available);
                    } else {
                        self.faces.push([v1, v2, v3]);
                        totface += 1;
                        self.finish_edge(&mut list, &mut done, ed1);
                        if !self.e(ed2).internal && twoconnected {
                            self.finish_edge(&mut list, &mut done, ed2);
                        }
                        // The triangle's third side, further down.
                        let ed3 = self.new_internal_edge(v1, v3);
                        // (From this vertex when others are at the same place.)
                        if let Some(sc) = scdata.get_mut(a) {
                            sc.edges = list;
                        }
                        if let Some(at) = self.add_edge_to_scan_list(&mut scdata, ed3) {
                            self.count_edge(ed3, -1);
                            if twoconnected {
                                self.finish_double(&mut scdata, at, [v1, v3], &mut done);
                            }
                        }
                        list = scdata.get(a).map_or(EMPTY, |sc| sc.edges);
                    }
                }
                // Edges that got loose.
                for e in self.edges_of(list) {
                    let ScanFillEdge { v1, v2, .. } = self.e(e);
                    if self.v(v1).edge_count < 2 || self.v(v2).edge_count < 2 {
                        self.drop_loose_edge(&mut list, &mut done, e);
                    }
                }
            }
        }
        self.edge_list = done;
        totface
    }

    fn new_internal_edge(&mut self, v1: usize, v2: usize) -> usize {
        let e = self.new_edge(v1, v2);
        self.change_edge(e, |e| e.internal = true);
        self.count_edge(e, 1);
        e
    }

    /// Moves a loose edge to the finished ones.
    fn drop_loose_edge(&mut self, list: &mut EdgeList, done: &mut EdgeList, e: usize) {
        self.remove(list, e);
        self.add_tail(done, e);
        let ScanFillEdge { v1, v2, .. } = self.e(e);
        for v in [v1, v2] {
            self.change_vert(v, |v| v.edge_count -= u8::from(v.edge_count > 1));
        }
    }

    /// Moves an edge to the finished ones after its triangle was made.
    fn finish_edge(&mut self, list: &mut EdgeList, done: &mut EdgeList, e: usize) {
        self.remove(list, e);
        self.add_tail(done, e);
        self.change_vert(self.e(e).v2, |v| v.f = VertFlag::New);
        self.count_edge(e, -1);
    }

    /// The edge between two vertices that is at place `at` of the list already is finished too: it has
    /// its two triangles.
    fn finish_double(&mut self, scdata: &mut [VertLink], at: usize, ends: [usize; 2], done: &mut EdgeList) {
        let Some(sc) = scdata.get_mut(at) else { return };
        let same = |&e: &usize| {
            let ScanFillEdge { v1, v2, .. } = self.e(e);
            [v1, v2] == ends || [v2, v1] == ends
        };
        if let Some(e) = self.edges_of(sc.edges).into_iter().find(same) {
            self.remove(&mut sc.edges, e);
            self.add_tail(done, e);
            self.count_edge(e, -1);
        }
    }

    /// The vertex within the triangle, further down the list than `a`, that is the nearest to its
    /// first side by angle.
    fn vert_inside(&self, scdata: &[VertLink], a: usize, tri: [usize; 3]) -> Option<usize> {
        let [p1, p2, p3] = tri.map(|v| self.xy(v));
        let miny = if p1[1] < p3[1] { p1[1] } else { p3[1] };
        let mut best: Option<(&VertLink, Option<f32>)> = None;
        for sc in scdata.get(a + 1..).unwrap_or(&[]) {
            if self.v(sc.vert).f != VertFlag::New {
                continue;
            }
            if sc.xy[1] <= miny {
                break;
            }
            if !(testedgeside(p1, p2, sc.xy) && testedgeside(p2, p3, sc.xy) && testedgeside(p3, p1, sc.xy)) {
                continue;
            }
            best = Some(match best {
                None => (sc, None),
                Some((b, cos)) => {
                    let best_cos = cos.unwrap_or_else(|| cos_v2v2v2(p2, p1, b.xy));
                    let test_cos = cos_v2v2v2(p2, p1, sc.xy);
                    if test_cos > best_cos { (sc, Some(test_cos)) } else { (b, Some(best_cos)) }
                }
            });
        }
        best.map(|(sc, _)| sc.vert)
    }

    /// `BLI_scanfill_calc`: how many triangles it made, which are in `faces`.
    pub fn calc(&mut self, flag: u32) -> usize {
        self.calc_ex(flag, None)
    }

    /// `BLI_scanfill_calc_ex`: the same, with a normal of the plane to fill in; without one it is
    /// worked out.
    pub fn calc_ex(&mut self, flag: u32, nor_proj: Option<[f32; 3]>) -> usize {
        let all = self.edges_of(self.edge_list);
        for &e in &all {
            let ScanFillEdge { v1, v2, .. } = self.e(e);
            for v in [v1, v2] {
                self.change_vert(v, |v| v.f = VertFlag::Available);
            }
        }
        if !self.vert_order.iter().any(|&v| self.v(v).f == VertFlag::Available) {
            return 0;
        }
        let (n, len) = normalize_v3(nor_proj.unwrap_or_else(|| self.normal()));
        if len == 0.0 {
            return 0;
        }
        let mat_2d = axis_dominant_v3_to_m3_negate(n);
        for &v in &self.vert_order {
            if let Some(v) = self.verts.get_mut(v) {
                let [x, y, _] = mat_2d.mul_v3(v.co);
                v.xy = [x, y];
            }
        }

        // How many outlines there are, and which vertex and edge belongs to which.
        let mut poly = 0_u16;
        if self.poly_nr != SF_POLY_UNSET {
            poly = self.poly_nr + 1;
            self.poly_nr = SF_POLY_UNSET;
        }
        if poly == 0 && flag & SCANFILL_CALC_POLYS != 0 {
            poly = self.find_polys(&all);
        } else if poly == 0 {
            poly = 1;
            for &v in &self.vert_order {
                if let Some(v) = self.verts.get_mut(v) {
                    v.poly_nr = 0;
                }
            }
            for &e in &all {
                self.change_edge(e, |e| e.poly_nr = 0);
            }
        }

        // How many edges use each vertex.
        if flag & SCANFILL_CALC_LOOSE == 0 {
            all.iter().for_each(|&e| self.count_edge(e, 1));
        } else {
            for &e in &all {
                let ScanFillEdge { v1, v2, .. } = self.e(e);
                for v in [v1, v2] {
                    let count = self.v(v).edge_count;
                    self.change_vert(v, |v| v.edge_count = v.edge_count.wrapping_add(1));
                    if count > 250 {
                        return 0;
                    }
                }
            }
            self.join_loose_ends();
            if !self.remove_loose_edges() {
                return 0;
            }
        }

        let mut polys = self.outlines(poly);
        // Outlines that may touch go together: one is a hole in the other, or they overlap.
        if flag & SCANFILL_CALC_HOLES != 0 && poly > 1 {
            self.merge_polys(&mut polys);
        }

        // Fill them one by one, each alone in the lists.
        let mut rest_verts = std::mem::take(&mut self.vert_order);
        let mut rest_edges = std::mem::replace(&mut self.edge_list, EMPTY);
        let mut totfaces = 0;
        for pf in polys.iter().filter(|pf| pf.edges > 1) {
            // `splitlist`.
            rest_verts.append(&mut self.vert_order);
            let filled = std::mem::replace(&mut self.edge_list, EMPTY);
            self.append(&mut rest_edges, filled);
            (self.vert_order, rest_verts) = rest_verts.iter().partition(|&&v| self.v(v).poly_nr == pf.nr);
            for e in self.edges_of(rest_edges) {
                if self.e(e).poly_nr == pf.nr {
                    self.remove(&mut rest_edges, e);
                    self.add_edge_last(e);
                }
            }
            totfaces += self.scanfill(pf, flag);
        }
        self.vert_order.append(&mut rest_verts);
        let mut list = self.edge_list;
        self.append(&mut list, rest_edges);
        self.edge_list = list;
        totfaces
    }

    /// The normal of the vertices as one outline.
    fn normal(&self) -> [f32; 3] {
        let mut n = [0.0; 3];
        let mut prev = self.vert_order.last().map_or([0.0; 3], |&v| self.v(v).co);
        for &v in &self.vert_order {
            let co = self.v(v).co;
            if !compare(prev, co, SF_EPSILON) {
                add_newell_cross(&mut n, prev, co);
                prev = co;
            }
        }
        n
    }

    /// The size of each outline.
    fn outlines(&self, poly: u16) -> Vec<PolyFill> {
        let empty = |nr| PolyFill { edges: 0, verts: 0, min_xy: [1.0e20; 2], max_xy: [-1.0e20; 2], nr, valid: false };
        let mut polys: Vec<PolyFill> = (0..poly).map(empty).collect();
        for e in self.edges_of(self.edge_list) {
            if let Some(pf) = polys.get_mut(usize::from(self.e(e).poly_nr)) {
                pf.edges += 1;
            }
        }
        for &v in &self.vert_order {
            let vert = self.v(v);
            let Some(pf) = polys.get_mut(usize::from(vert.poly_nr)) else { continue };
            pf.verts += 1;
            for (min, x) in pf.min_xy.iter_mut().zip(vert.xy) {
                *min = if *min < x { *min } else { x };
            }
            for (max, x) in pf.max_xy.iter_mut().zip(vert.xy) {
                *max = if *max > x { *max } else { x };
            }
            pf.valid |= vert.edge_count > 2;
        }
        polys
    }

    /// Numbers the outlines: what edges connect has the same number. Gives how many there are.
    fn find_polys(&mut self, edges: &[usize]) -> u16 {
        let mut poly = 0;
        for first in self.vert_order.clone() {
            if self.v(first).poly_nr != SF_POLY_UNSET {
                continue;
            }
            self.change_vert(first, |v| v.poly_nr = poly);
            // To and fro, which is fast for edges that are in order.
            let mut forward = false;
            let mut more = true;
            while more {
                more = false;
                forward = !forward;
                for i in 0..edges.len() {
                    let at = if forward { i } else { edges.len() - 1 - i };
                    let Some(&e) = edges.get(at) else { break };
                    let ScanFillEdge { v1, v2, poly_nr, .. } = self.e(e);
                    let (a, b) = (self.v(v1).poly_nr, self.v(v2).poly_nr);
                    if a == SF_POLY_UNSET && b == poly {
                        self.change_vert(v1, |v| v.poly_nr = poly);
                    } else if b == SF_POLY_UNSET && a == poly {
                        self.change_vert(v2, |v| v.poly_nr = poly);
                    } else if !(poly_nr == SF_POLY_UNSET && a == poly && b == poly) {
                        continue;
                    }
                    self.change_edge(e, |e| e.poly_nr = poly);
                    more = true;
                }
            }
            poly += 1;
        }
        poly
    }

    /// Takes away edges with a loose end until there are none; `false` when no edge is left.
    fn remove_loose_edges(&mut self) -> bool {
        let mut forward = false;
        loop {
            let mut more = false;
            forward = !forward;
            let mut list = self.edge_list;
            let mut e = if forward { list.first } else { list.last };
            while e != NONE {
                let edge = self.e(e);
                let loose = |v: usize| self.v(v).edge_count == 1;
                let ends = if loose(edge.v1) {
                    Some((edge.v1, edge.v2))
                } else if loose(edge.v2) {
                    Some((edge.v2, edge.v1))
                } else {
                    None
                };
                if let Some((end, other)) = ends {
                    self.change_vert(other, |v| v.edge_count = v.edge_count.wrapping_sub(1));
                    self.vert_order.retain(|&v| v != end);
                    self.remove(&mut list, e);
                    more = true;
                }
                e = if forward { edge.next } else { edge.prev };
            }
            self.edge_list = list;
            if !more {
                return list.first != NONE;
            }
        }
    }

    /// Joins the outlines whose bounds touch, also over others.
    fn merge_polys(&mut self, polys: &mut [PolyFill]) {
        let mut target: Vec<usize> = (0..polys.len()).collect();
        for a in 0..polys.len() {
            if target.get(a) != Some(&a) {
                continue;
            }
            // `fill_target_map_recursive`: what one touches, then what that touches.
            let mut stack = vec![(a, a + 1)];
            while let Some((test, from)) = stack.pop() {
                let Some(&pf_a) = polys.get(test) else { continue };
                let touches =
                    |b: &usize| target.get(*b) == Some(b) && polys.get(*b).is_some_and(|pf_b| boundisect(&pf_a, pf_b));
                let Some(b) = (from..polys.len()).find(touches) else { continue };
                if let Some(t) = target.get_mut(b) {
                    *t = a;
                }
                stack.extend([(test, b + 1), (b, a + 1)]);
            }
        }
        // `mergepolysSimp`.
        let new_nr = |nr: u16| target.get(usize::from(nr)).map_or(nr, |&t| t as u16);
        for &v in &self.vert_order {
            if let Some(v) = self.verts.get_mut(v) {
                v.poly_nr = new_nr(v.poly_nr);
            }
        }
        for e in self.edges_of(self.edge_list) {
            self.change_edge(e, |e| e.poly_nr = new_nr(e.poly_nr));
        }
        for (a, &to) in target.iter().enumerate() {
            if a == to {
                continue;
            }
            let Some(src) = polys.get_mut(a) else { continue };
            let PolyFill { edges, verts, valid, .. } = *src;
            (src.edges, src.verts) = (0, 0);
            if let Some(dst) = polys.get_mut(to) {
                dst.verts += verts;
                dst.edges += edges;
                dst.valid |= valid;
            }
        }
    }
}

/// `PolyInfo`: where an outline's edges start and end in the list.
#[derive(Clone, Copy, Debug)]
struct PolyInfo {
    first: usize,
    last: usize,
}

impl ScanFillContext {
    /// `BLI_scanfill_calc_self_isect`: before the filling, cuts outlines that cross themselves where
    /// they do, and takes away the parts inside. The outlines must be numbered (`poly_nr`), closed
    /// and in order. `false` when nothing changed.
    pub fn calc_self_isect(&mut self) -> bool {
        if self.poly_nr == SF_POLY_UNSET {
            return false;
        }
        let EdgeList { first, last } = self.edge_list;
        let mut info = vec![PolyInfo { first: NONE, last: NONE }; usize::from(self.poly_nr) + 1];
        if let [all] = info.as_mut_slice() {
            *all = PolyInfo { first, last };
        } else {
            let mut nr = 0;
            for e in self.edges_of(self.edge_list) {
                let poly_nr = self.e(e).poly_nr;
                if info.get(nr).is_some_and(|p| p.last != NONE && self.e(p.last).poly_nr != poly_nr) {
                    nr += 1;
                }
                let Some(p) = info.get_mut(nr) else { break };
                if p.first == NONE {
                    *p = PolyInfo { first: e, last: e };
                } else if self.e(p.last).poly_nr == poly_nr {
                    p.last = e;
                }
            }
        }
        let mut changed = false;
        for (nr, p) in info.into_iter().enumerate() {
            changed |= self.cut_self_isect(p, nr as u16);
        }
        if !changed {
            return false;
        }
        let mut list = self.edge_list;
        for e in self.edges_of(list) {
            if self.e(e).is_delete {
                self.remove(&mut list, e);
                continue;
            }
            let ScanFillEdge { v1, v2, .. } = self.e(e);
            for v in [v1, v2] {
                self.change_vert(v, |v| v.used = true);
            }
            self.change_edge(e, |e| e.poly_nr = SF_POLY_UNSET);
        }
        self.edge_list = list;
        for v in &mut self.verts {
            v.poly_nr = SF_POLY_UNSET;
        }
        let verts = &self.verts;
        self.vert_order.retain(|&v| verts.get(v).is_some_and(|v| v.used));
        self.poly_nr = SF_POLY_UNSET;
        true
    }

    /// An outline's edges.
    fn edges_between(&self, p: PolyInfo) -> Vec<usize> {
        let next = |&e: &usize| Some(self.e(e).next).filter(|&n| n != NONE && e != p.last);
        std::iter::successors(Some(p.first).filter(|&e| e != NONE), next).collect()
    }

    /// `scanfill_preprocess_self_isect`.
    fn cut_self_isect(&mut self, mut p: PolyInfo, poly_nr: u16) -> bool {
        // Where they cross.
        let mut crossings: HashMap<usize, Vec<usize>> = HashMap::new();
        let edges = self.edges_between(p);
        let flat = |co: [f32; 3]| [co[0], co[1]];
        for (i, &e) in edges.iter().enumerate() {
            let edge = self.e(e);
            for &o in edges.get(i + 1..).unwrap_or(&[]) {
                let other = self.e(o);
                if [other.v1, other.v2].iter().any(|v| [edge.v1, edge.v2].contains(v)) {
                    continue;
                }
                let [a, b, c, d] = [edge.v1, edge.v2, other.v1, other.v2].map(|v| flat(self.v(v).co));
                let Some([x, y]) = isect_seg_seg_v2_point(a, b, c, d) else { continue };
                let from = self.v(edge.v1);
                let v = self.vert_add([x, y, from.co[2]]);
                self.change_vert(v, |v| (v.poly_nr, v.is_isect) = (from.poly_nr, true));
                for e in [e, o] {
                    crossings.entry(e).or_default().push(v);
                }
            }
        }
        if crossings.is_empty() {
            return false;
        }

        // Cut the edges there.
        let mut list = self.edge_list;
        for e in edges {
            let Some(mut verts) = crossings.remove(&e) else { continue };
            let ScanFillEdge { v1, v2, .. } = self.e(e);
            let end = flat(self.v(v2).co);
            // The farthest from the end first.
            let far = |v: usize| len_squared_v2v2(end, flat(self.v(v).co));
            verts.sort_by(|&a, &b| far(b).partial_cmp(&far(a)).unwrap_or(Ordering::Equal));
            // A copy takes the edge's place.
            let next = self.e(e).next;
            self.remove(&mut list, e);
            let first = self.new_edge(v1, v2);
            self.insert_before(&mut list, next, first);
            let mut last = first;
            for v in verts {
                let part = self.new_edge(v, v2);
                self.change_edge(part, |e| e.poly_nr = poly_nr);
                self.change_edge(last, |e| e.v2 = v);
                self.insert_before(&mut list, next, part);
                last = part;
            }
            if p.first == e {
                p.first = first;
            }
            if p.last == e {
                p.last = last;
            }
        }
        self.edge_list = list;
        self.mark_inside(p);
        true
    }

    /// Walks around an outline from the leftmost vertex, which is on the outside for sure, and marks
    /// what is inside: from one crossing to the next.
    fn mark_inside(&mut self, p: PolyInfo) {
        let edges = self.edges_between(p);
        let (mut curr, mut next) = (p.last, p.first);
        let mut min_x = f32::MAX;
        let mut prev = p.last;
        for &e in &edges {
            let [x, ..] = self.v(self.e(e).v2).co;
            if x < min_x {
                min_x = x;
                (curr, next) = (prev, e);
            }
            prev = e;
        }
        let init = curr;
        let mut v_curr = self.e(curr).v2;
        let mut inside = false;
        // Each edge comes up once; an outline that isn't closed has no way around.
        for _ in &edges {
            let ScanFillEdge { v1, v2, .. } = self.e(next);
            let v_next = if v1 == v_curr { v2 } else { v1 };
            if inside {
                self.change_edge(next, |e| e.is_delete = true);
            }
            inside ^= self.v(v_next).is_isect;
            let v_prev = std::mem::replace(&mut v_curr, v_next);
            if next == init {
                break;
            }
            let Some(step) = self.edge_step(p, v_prev, v_curr, next) else { break };
            next = step;
        }
    }

    /// `edge_step`: the edge beside `e_curr` that goes on from `v_curr`.
    fn edge_step(&self, p: PolyInfo, v_prev: usize, v_curr: usize, e_curr: usize) -> Option<usize> {
        let ScanFillEdge { next, prev, .. } = self.e(e_curr);
        let next = if next != NONE && e_curr != p.last { next } else { p.first };
        let prev = if prev != NONE && e_curr != p.first { prev } else { p.last };
        [next, prev].into_iter().find(|&e| {
            let ends = [self.e(e).v1, self.e(e).v2];
            ends.contains(&v_curr) && !ends.contains(&v_prev)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UP: Option<[f32; 3]> = Some([0.0, 0.0, 1.0]);
    const SQUARE: [[f32; 2]; 4] = [[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]];
    const HOLE: [[f32; 2]; 4] = [[1.0, 1.0], [2.0, 1.0], [2.0, 2.5], [1.0, 2.5]];

    fn outline(c: &mut ScanFillContext, points: &[[f32; 2]]) {
        let first = points.iter().map(|&[x, y]| c.vert_add([x, y, 0.0])).min().unwrap();
        for i in 0..points.len() {
            c.edge_add(first + i, first + (i + 1) % points.len());
        }
    }

    fn area(c: &ScanFillContext) -> f32 {
        let of = |f: &[usize; 3]| {
            let [a, b, d] = f.map(|v| c.vert_co(v).unwrap());
            ((b[0] - a[0]) * (d[1] - a[1]) - (d[0] - a[0]) * (b[1] - a[1])) / 2.0
        };
        c.faces.iter().map(|f| of(f).abs()).sum()
    }

    #[test]
    fn a_hole_stays_open() {
        for numbered in [true, false] {
            let mut c = ScanFillContext::new();
            c.poly_nr = if numbered { 0 } else { SF_POLY_UNSET };
            outline(&mut c, &SQUARE);
            let flag = SCANFILL_CALC_HOLES | SCANFILL_CALC_POLYS;
            assert_eq!(c.clone().calc_ex(flag, UP), 2);
            c.poly_nr = c.poly_nr.wrapping_add(u16::from(numbered));
            outline(&mut c, &HOLE);
            for flag in [flag, flag | SCANFILL_CALC_REMOVE_DOUBLES, flag | SCANFILL_CALC_LOOSE] {
                let mut c = c.clone();
                assert_eq!((c.calc_ex(flag, UP), area(&c)), (8, 14.5), "{numbered} {flag}");
            }
        }
    }

    #[test]
    fn nothing_to_fill() {
        let mut c = ScanFillContext::new();
        assert_eq!(c.calc(SCANFILL_CALC_POLYS), 0);
        let (a, b) = (c.vert_add([0.0; 3]), c.vert_add([1.0, 0.0, 0.0]));
        assert_eq!(c.clone().calc(SCANFILL_CALC_POLYS), 0);
        c.edge_add(a, b);
        assert_eq!(c.clone().calc_ex(SCANFILL_CALC_POLYS | SCANFILL_CALC_LOOSE, UP), 0);
        let d = c.vert_add([2.0, 0.0, 0.0]);
        c.edge_add(b, d);
        c.edge_add(d, a);
        assert_eq!(c.calc(SCANFILL_CALC_POLYS), 0, "a flat one has no normal");
        assert!(!ScanFillContext::new().calc_self_isect());
    }

    #[test]
    fn loose_edges_are_left_out_and_ends_joined() {
        let flag = SCANFILL_CALC_HOLES | SCANFILL_CALC_POLYS | SCANFILL_CALC_LOOSE;
        let mut c = ScanFillContext::new();
        outline(&mut c, &SQUARE);
        let end = c.vert_add([2.0, 2.0, 0.0]);
        c.edge_add(0, end);
        assert_eq!(c.calc_ex(flag, UP), 2);
        assert!(c.faces.iter().flatten().all(|&v| v != end));
        // An edge across, whose ends only lie on the outline.
        let mut c = ScanFillContext::new();
        outline(&mut c, &SQUARE);
        let (a, b) = (c.vert_add([2.0, 0.0, 0.0]), c.vert_add([2.0, 4.0, 0.0]));
        c.edge_add(a, b);
        for v in &mut c.verts {
            v.poly_nr = 0;
        }
        for e in &mut c.edges {
            e.poly_nr = 0;
        }
        c.poly_nr = 0;
        assert_eq!((c.calc_ex(flag, UP), area(&c)), (4, 16.0));
        assert!([a, b].iter().all(|v| c.faces.iter().flatten().any(|f| f == v)));
    }

    /// A figure of eight crosses itself once; the half that is inside out goes.
    #[test]
    fn crossings_are_cut() {
        let mut c = ScanFillContext::new();
        c.poly_nr = 0;
        outline(&mut c, &[[0.0, 0.0], [4.0, 4.0], [4.0, 0.0], [0.0, 4.0]]);
        assert!(c.calc_self_isect());
        assert_eq!(c.vert_co(4), Some([2.0, 2.0, 0.0]));
        assert_eq!((c.calc_ex(SCANFILL_CALC_HOLES | SCANFILL_CALC_POLYS, UP), area(&c)), (1, 4.0));
    }
}
