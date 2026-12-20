// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Catmull-Clark subdivision surfaces, in place of the library the original uses. Written from the published
//! rules (Catmull and Clark 1978; Halstead, Kass and DeRose 1993 for the limit; DeRose, Kass and Truong 1998
//! for creases), not from that library's code.
//!
//! After one step every mesh is made of quads: one for each corner of a coarse face, from the vertex over
//! the middle of the next edge to the middle of the face. From there on a mesh is kept in parts that need no
//! lists of neighbours: the vertices of the first step, the rows of points on its edges, and a square of
//! points inside each of its quads. Nearly all points are in those squares, where every rule is the regular
//! one, so each square is worked on by itself.

use bmesh::array::Array;
use rayon::prelude::*;
use std::ops::Range;

/// Edges and vertices this sharp stay so at every step.
pub const SHARPNESS_INFINITE: f32 = 10.0;

/// What is subdivided: places, or places in a UV map.
pub trait Point: Copy + Default + Send + Sync {
    #[must_use]
    fn add(self, other: Self) -> Self;
    #[must_use]
    fn mul(self, by: f32) -> Self;
}

macro_rules! impl_point {
    ($n:literal) => {
        impl Point for [f32; $n] {
            #[inline(always)]
            fn add(mut self, other: Self) -> Self {
                for (a, b) in self.iter_mut().zip(other) {
                    *a += b;
                }
                self
            }

            #[inline(always)]
            fn mul(self, by: f32) -> Self {
                self.map(|x| x * by)
            }
        }
    };
}
impl_point!(2);
impl_point!(3);

/// Lists of numbers, one for each element.
#[derive(Clone, Debug, Default)]
pub struct Lists {
    offsets: Vec<u32>,
    items: Vec<u32>,
}

impl Lists {
    /// From pairs of an element and a number, kept in order.
    #[must_use]
    pub fn new(n: usize, pairs: impl Iterator<Item = (u32, u32)> + Clone) -> Self {
        let mut offsets: Array<u32> = Array::new(n + 1);
        for (i, _) in pairs.clone() {
            offsets[i as usize + 1] += 1;
        }
        let mut total = 0;
        for o in offsets.iter_mut() {
            total += *o;
            *o = total;
        }
        let mut at = offsets.clone();
        let mut items: Array<u32> = Array::new(total as usize);
        for (i, item) in pairs {
            let place = &mut at[i as usize];
            items[*place as usize] = item;
            *place += 1;
        }
        Self { offsets: offsets.into_vec(), items: items.into_vec() }
    }

    #[must_use]
    pub fn of(&self, i: usize) -> &[u32] {
        match self.offsets.get(i..i + 2) {
            Some(&[a, b]) => self.items.get(a as usize..b as usize).unwrap_or(&[]),
            _ => &[],
        }
    }
}

/// The coarse mesh: only vertices and edges that faces use count.
#[derive(Clone, Debug, Default)]
pub struct Topology {
    pub verts_num: usize,
    pub edges: Array<[u32; 2]>,
    /// Where the corners of each face start, and the end of the last.
    pub face_offsets: Array<u32>,
    pub corner_verts: Array<u32>,
    /// The edge from each corner to the next.
    pub corner_edges: Array<u32>,
    pub edge_sharpness: Array<f32>,
    pub vert_sharpness: Array<f32>,
    corner_faces: Array<u32>,
    corner_prev: Array<u32>,
    corner_next: Array<u32>,
    edge_corners: Lists,
    vert_corners: Lists,
    vert_edges: Lists,
    /// For each corner the edges of its quad, see [`Level::grid`].
    sides: Array<[u32; 4]>,
    /// Edges between two faces that turn the same way.
    is_regular: Array<bool>,
    /// See [`Coarse::cuts`], in order.
    cuts: Vec<(u32, u32, bool)>,
    /// The sharpness of the edges as given, without that of borders, if there are cuts.
    given_sharpness: Array<f32>,
}

/// What a mesh is made of, for [`Topology::new`].
#[derive(Clone, Debug, Default)]
pub struct Coarse {
    pub verts_num: usize,
    pub edges: Array<[u32; 2]>,
    pub face_offsets: Array<u32>,
    pub corner_verts: Array<u32>,
    pub corner_edges: Array<u32>,
    pub edge_sharpness: Array<f32>,
    pub vert_sharpness: Array<f32>,
    /// Keeps vertices with a single face sharp.
    pub sharp_corners: bool,
    /// The sharpness of the vertices is as it has to be.
    pub is_prepared: bool,
    /// Where an edge is two, one for each of its faces, but the vertex at this end is the same one: the vertex,
    /// each of the edges, and whether the vertex is moved by this one of them.
    pub cuts: Vec<(u32, u32, bool)>,
}

impl Topology {
    /// Open edges, and those where more than two faces or two faces turned against each other meet, are
    /// infinitely sharp; so are vertices where faces meet in more than one fan.
    #[must_use]
    pub fn new(c: Coarse) -> Self {
        let corners = c.corner_verts.len();
        let faces = c.face_offsets.len().saturating_sub(1);
        let mut t = Self {
            verts_num: c.verts_num,
            edges: c.edges,
            face_offsets: c.face_offsets,
            corner_verts: c.corner_verts,
            corner_edges: c.corner_edges,
            edge_sharpness: c.edge_sharpness,
            vert_sharpness: c.vert_sharpness,
            corner_faces: Array::new(corners),
            corner_prev: Array::new(corners),
            corner_next: Array::new(corners),
            ..Self::default()
        };
        for f in 0..faces {
            let face = t.face(f);
            for i in face.clone() {
                t.corner_faces[i] = f as u32;
                t.corner_prev[i] = (if i == face.start { face.end - 1 } else { i - 1 }) as u32;
                t.corner_next[i] = (if i + 1 == face.end { face.start } else { i + 1 }) as u32;
            }
        }
        let by = |of: &Array<u32>, n: usize| Lists::new(n, of.iter().enumerate().map(|(i, &x)| (x, i as u32)));
        t.edge_corners = by(&t.corner_edges, t.edges.len());
        t.vert_corners = by(&t.corner_verts, t.verts_num);
        let used = |e: &usize| !t.edge_corners.of(*e).is_empty();
        let ends = (0..t.edges.len()).filter(used).flat_map(|e| t.edges[e].map(|v| (v, e as u32)));
        t.vert_edges = Lists::new(t.verts_num, ends);
        t.sides = (0..corners).map(|i| t.sides_of(i)).collect();

        let is_smooth_edge = |e: usize| match *t.edge_corners.of(e) {
            [a, b] => t.corner_verts[a as usize] != t.corner_verts[b as usize],
            _ => false,
        };
        t.is_regular = (0..t.edges.len()).into_par_iter().map(is_smooth_edge).collect::<Vec<_>>().into();
        let sharpness = |v: usize| {
            let (edges, corners) = (t.vert_edges.of(v), t.vert_corners.of(v));
            let mut sharpness = t.vert_sharpness.at(v).copied().unwrap_or(0.0);
            if c.is_prepared {
                return sharpness;
            }
            if let ([a, b], false) = (edges, sharpness >= SHARPNESS_INFINITE) {
                // A corner of a single face, or between two: its edges' creases make it sharp.
                let of = |e: &u32| t.edge_sharpness.at(*e as usize).copied().unwrap_or(0.0);
                sharpness = (sharpness + of(a).min(of(b))).min(SHARPNESS_INFINITE);
            }
            let is_corner = c.sharp_corners && corners.len() == 1;
            if is_corner || !t.is_one_fan(v) { SHARPNESS_INFINITE } else { sharpness }
        };
        let vert_sharpness: Vec<f32> = (0..t.verts_num).into_par_iter().with_min_len(1024).map(sharpness).collect();
        t.vert_sharpness = vert_sharpness.into();
        if t.edge_sharpness.is_empty() {
            t.edge_sharpness = Array::new(t.edges.len());
        }
        if !c.cuts.is_empty() {
            t.given_sharpness = t.edge_sharpness.clone();
            t.cuts = c.cuts;
            t.cuts.sort_unstable();
        }
        for (sharpness, regular) in t.edge_sharpness.iter_mut().zip(t.is_regular.iter()) {
            if !regular {
                *sharpness = SHARPNESS_INFINITE;
            }
        }
        t
    }

    /// Whether an edge is one of two at a vertex, see [`Coarse::cuts`], and if so whether it moves the vertex.
    fn cut(&self, v: usize, e: u32) -> Option<bool> {
        if self.cuts.is_empty() {
            return None;
        }
        let i = self.cuts.binary_search_by_key(&(v as u32, e), |&(v, e, _)| (v, e)).ok()?;
        self.cuts.get(i).map(|c| c.2)
    }

    /// Whether the faces around a vertex are one fan, open or closed.
    fn is_one_fan(&self, v: usize) -> bool {
        let corners = self.vert_corners.of(v);
        let Some(&first) = corners.first() else { return true };
        // Over edges shared by two faces, one way and then, if it ends, the other.
        let mut seen = 1;
        for forward in [true, false] {
            let mut at = first;
            loop {
                let prev = self.corner_prev[at as usize];
                let e = if forward { self.corner_edges[prev as usize] } else { self.corner_edges[at as usize] };
                if !self.is_regular[e as usize] {
                    break;
                }
                let others = self.edge_corners.of(e as usize);
                // The corner of the other face at this vertex.
                let mine = if forward { prev } else { at };
                let Some(&other) = others.iter().find(|&&c| c != mine) else { break };
                at = if self.corner_verts[other as usize] as usize == v {
                    other
                } else {
                    self.corner_next[other as usize]
                };
                if at == first {
                    return seen == corners.len();
                }
                seen += 1;
                if seen > corners.len() {
                    return false;
                }
            }
        }
        seen == corners.len()
    }

    #[must_use]
    pub fn face(&self, f: usize) -> Range<usize> {
        self.face_offsets[f] as usize..self.face_offsets[f + 1] as usize
    }

    #[must_use]
    pub fn faces_num(&self) -> usize {
        self.face_offsets.len().saturating_sub(1)
    }

    #[must_use]
    pub fn next(&self, corner: usize) -> usize {
        self.corner_next[corner] as usize
    }

    #[must_use]
    pub fn prev(&self, corner: usize) -> usize {
        self.corner_prev[corner] as usize
    }

    /// Which half of an edge is at a vertex: an edge of the first step.
    #[must_use]
    pub fn half(&self, e: usize, v: u32) -> usize {
        2 * e + usize::from(self.edges[e][0] != v)
    }

    /// The edge of the first step from the middle of a corner's edge to the middle of its face.
    fn spoke(&self, corner: usize) -> usize {
        2 * self.edges.len() + corner
    }

    fn sides_of(&self, corner: usize) -> [u32; 4] {
        let (v, prev) = (self.corner_verts[corner], self.prev(corner));
        [
            self.half(self.corner_edges[corner] as usize, v),
            self.spoke(corner),
            self.spoke(prev),
            self.half(self.corner_edges[prev] as usize, v),
        ]
        .map(|s| s as u32)
    }

    /// The vertices at the ends of an edge of the first step: coarse vertices, then the middles of edges,
    /// then those of faces.
    fn ends(&self, edge: usize) -> [usize; 2] {
        let (v, e) = (self.verts_num, self.edges.len());
        match edge.checked_sub(2 * e) {
            None => [self.edges[edge / 2].get(edge % 2).map_or(0, |&v| v as usize), v + edge / 2],
            Some(corner) => [v + self.corner_edges[corner] as usize, v + e + self.corner_faces[corner] as usize],
        }
    }

    fn strips_num(&self) -> usize {
        2 * self.edges.len() + self.corner_verts.len()
    }
}

/// The sharpness after one step.
fn sharpness_after(s: f32) -> f32 {
    if s >= SHARPNESS_INFINITE {
        s
    } else if s > 1.0 {
        s - 1.0
    } else {
        0.0
    }
}

/// How a vertex moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rule {
    Smooth,
    Crease,
    Corner,
}

fn vert_rule(vert_sharpness: f32, sharp_edges: usize) -> Rule {
    match (vert_sharpness > 0.0, sharp_edges) {
        (true, _) => Rule::Corner,
        (_, 0 | 1) => Rule::Smooth,
        (_, 2) => Rule::Crease,
        _ => Rule::Corner,
    }
}

fn sum<P: Point>(points: impl Iterator<Item = P>) -> P {
    points.fold(P::default(), P::add)
}

fn mix<P: Point>(a: P, b: P, b_weight: f32) -> P {
    a.mul(1.0 - b_weight).add(b.mul(b_weight))
}

fn average4<P: Point>(p: [P; 4]) -> P {
    sum(p.into_iter()).mul(0.25)
}

/// A step or the limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum To {
    Next,
    Limit,
}

/// A vertex on a crease, between `a` and `b`.
fn crease<P: Point>(p: P, a: P, b: P, to: To) -> P {
    match to {
        To::Next => p.mul(0.75).add(a.add(b).mul(0.125)),
        To::Limit => p.mul(2.0 / 3.0).add(a.add(b).mul(1.0 / 6.0)),
    }
}

/// A vertex where `n` edges meet, by the sums of the vertices at their other ends and of those across the
/// faces.
fn smooth<P: Point>(p: P, n: usize, edges: P, across: P, to: To) -> P {
    let n = n as f32;
    match to {
        // With the new points of the faces, each the average of its four corners:
        // p (n - 2) / n + edges / n^2 + faces / n^2.
        To::Next => {
            let w = 1.0 / (n * n);
            p.mul((n - 2.0) / n + 0.25 / n).add(edges.mul(1.5 * w)).add(across.mul(0.25 * w))
        }
        To::Limit => {
            let w = 1.0 / (n * (n + 5.0));
            p.mul(n / (n + 5.0)).add(edges.mul(4.0 * w)).add(across.mul(w))
        }
    }
}

/// A mesh some steps on.
#[derive(Clone, Debug, Default)]
pub struct Level<P> {
    /// How many pieces each edge of the first step is in.
    pub s: usize,
    /// The vertices of the first step.
    verts: Array<P>,
    /// The points inside each of its edges, one edge after another.
    strips: Array<P>,
    /// The points inside each of its quads.
    inner: Array<P>,
    /// How sharp the halves of the coarse edges and the coarse vertices still are.
    edge_sharpness: Array<f32>,
    vert_sharpness: Array<f32>,
    /// The steps so far.
    steps: usize,
    /// How many more [`surface`] follows creases for.
    steps_left: usize,
}

impl<P: Point> Level<P> {
    /// A point of an edge of the first step: 0 is its first end, `s` the other.
    #[inline]
    fn strip(&self, t: &Topology, edge: usize, i: usize) -> P {
        if i == 0 || i == self.s {
            let [a, b] = t.ends(edge);
            self.verts[if i == 0 { a } else { b }]
        } else {
            self.strips[edge * (self.s - 1) + i - 1]
        }
    }

    /// A point of a corner's quad: `x` goes along the corner's edge, `y` along the edge before it, and the
    /// middle of the face is at `s`, `s`.
    #[inline]
    #[must_use]
    pub fn grid(&self, t: &Topology, corner: usize, x: usize, y: usize) -> P {
        let [a, b, c, d] = t.sides[corner];
        if y == 0 {
            self.strip(t, a as usize, x)
        } else if x == self.s {
            self.strip(t, b as usize, y)
        } else if y == self.s {
            self.strip(t, c as usize, x)
        } else if x == 0 {
            self.strip(t, d as usize, y)
        } else {
            let n = self.s - 1;
            self.inner[corner * n * n + (y - 1) * n + x - 1]
        }
    }

    /// A coarse vertex.
    #[must_use]
    pub fn vert(&self, v: usize) -> P {
        self.verts[v]
    }

    /// A point of the half of a coarse edge at its first or second end, counted from there.
    #[must_use]
    pub fn half_edge(&self, t: &Topology, e: usize, second: bool, i: usize) -> P {
        self.strip(t, 2 * e + usize::from(second), i)
    }

    /// A row of points beside an edge of the first step, for each quad there.
    fn rows_beside(&self, t: &Topology, edge: usize) -> Vec<Vec<P>> {
        let s = self.s;
        let row = |corner: usize, at: &dyn Fn(usize) -> (usize, usize)| {
            (0..=s)
                .map(|i| {
                    let (x, y) = at(i);
                    self.grid(t, corner, x, y)
                })
                .collect()
        };
        if let Some(corner) = edge.checked_sub(2 * t.edges.len()) {
            return vec![row(corner, &|i| (s - 1, i)), row(t.next(corner), &|i| (i, s - 1))];
        }
        let (e, v) = (edge / 2, t.edges[edge / 2].get(edge % 2).copied().unwrap_or(0));
        let beside = t.edge_corners.of(e).iter().map(|&c| {
            let c = c as usize;
            if t.corner_verts[c] == v { row(c, &|i| (i, 1)) } else { row(t.next(c), &|i| (1, i)) }
        });
        beside.collect()
    }

    /// The new points of an edge of the first step, or where its points are in the limit.
    fn strip_to(&self, t: &Topology, edge: usize, to: To, out: &mut [P]) {
        let s = self.s;
        let sharpness = if edge < 2 * t.edges.len() { self.edge_sharpness[edge / 2] } else { 0.0 };
        let along: Array<P> = (0..=s).map(|i| self.strip(t, edge, i)).collect();
        let is_sharp = sharpness >= if to == To::Next { 1.0 } else { SHARPNESS_INFINITE };
        let rows = if is_sharp { Vec::new() } else { self.rows_beside(t, edge) };
        let (a, b): (Array<P>, Array<P>) = match <[Vec<P>; 2]>::try_from(rows) {
            Ok([a, b]) => (a.into(), b.into()),
            Err(_) => (Array::default(), Array::default()),
        };
        let vertex = |i: usize| {
            let (p, prev, next) = (along[i], along[i - 1], along[i + 1]);
            let sharp = crease(p, prev, next, to);
            if is_sharp {
                return sharp;
            }
            if to == To::Limit && sharpness > 0.0 {
                let across = [a[i - 1], a[i + 1], b[i - 1], b[i + 1]];
                return Ring::on_crease(p, [prev, next], sharpness, [a[i], b[i]], across).limit(self.steps_left);
            }
            let edges = prev.add(next).add(a[i]).add(b[i]);
            let across = a[i - 1].add(a[i + 1]).add(b[i - 1]).add(b[i + 1]);
            let smooth = smooth(p, 4, edges, across, to);
            if sharpness > 0.0 { mix(smooth, sharp, sharpness) } else { smooth }
        };
        if to == To::Limit {
            for (i, out) in out.iter_mut().enumerate() {
                *out = vertex(i + 1);
            }
            return;
        }
        for (k, out) in out.iter_mut().enumerate() {
            let i = k.div_ceil(2);
            *out = if k % 2 == 1 {
                vertex(i)
            } else {
                let i = k / 2;
                let sharp = along[i].add(along[i + 1]).mul(0.5);
                if is_sharp {
                    sharp
                } else {
                    let beside = a[i].add(a[i + 1]).add(b[i]).add(b[i + 1]);
                    let smooth = along[i].add(along[i + 1]).mul(0.375).add(beside.mul(0.0625));
                    if sharpness > 0.0 { mix(smooth, sharp, sharpness) } else { smooth }
                }
            };
        }
    }

    /// The inside of a quad of the first step. `grid`: room for its old points.
    fn inner_to(&self, t: &Topology, corner: usize, to: To, grid: &mut Vec<P>, out: &mut [P]) {
        let s = self.s;
        grid.clear();
        for y in 0..=s {
            grid.extend((0..=s).map(|x| self.grid(t, corner, x, y)));
        }
        let row = |y: usize| grid.get(y * (s + 1)..(y + 1) * (s + 1)).unwrap_or(&[]);
        if to == To::Limit {
            for (y, out) in out.chunks_exact_mut((s - 1).max(1)).enumerate() {
                vertex_row(row(y), row(y + 1), row(y + 2), out.iter_mut(), To::Limit);
            }
            return;
        }
        // Rows of new points: between two old rows, then on an old one.
        let width = 2 * s - 1;
        for (k, out) in out.chunks_exact_mut(width).enumerate() {
            let y = k / 2;
            if k % 2 == 0 {
                let (low, high) = (row(y), row(y + 1));
                let columns = low.windows(2).zip(high.windows(2));
                for (out, (l, h)) in out.iter_mut().step_by(2).zip(columns) {
                    if let (&[a, b], &[c, d]) = (l, h) {
                        *out = average4([a, b, c, d]);
                    }
                }
                let columns = low.windows(3).zip(high.windows(3));
                for (out, (l, h)) in out.iter_mut().skip(1).step_by(2).zip(columns) {
                    if let (&[a, b, c], &[d, e, f]) = (l, h) {
                        *out = b.add(e).mul(0.375).add(a.add(c).add(d).add(f).mul(0.0625));
                    }
                }
            } else {
                let (low, mid, high) = (row(y), row(y + 1), row(y + 2));
                let columns = low.windows(2).zip(mid.windows(2)).zip(high.windows(2));
                for (out, ((l, m), h)) in out.iter_mut().step_by(2).zip(columns) {
                    if let (&[a, b], &[c, d], &[e, f]) = (l, m, h) {
                        *out = c.add(d).mul(0.375).add(a.add(b).add(e).add(f).mul(0.0625));
                    }
                }
                vertex_row(low, mid, high, out.iter_mut().skip(1).step_by(2), To::Next);
            }
        }
    }

    /// The vertices of the first step: a coarse one, the middle of an edge or of a face.
    fn vert_to(&self, t: &Topology, i: usize, to: To) -> P {
        let s = self.s;
        let p = self.verts[i];
        if let Some(f) = i.checked_sub(t.verts_num + t.edges.len()) {
            let face = t.face(f);
            let edges = sum(face.clone().map(|c| self.strip(t, t.spoke(c), s - 1)));
            let across = sum(face.clone().map(|c| self.grid(t, c, s - 1, s - 1)));
            return smooth(p, face.len(), edges, across, to);
        }
        if let Some(e) = i.checked_sub(t.verts_num) {
            let sharpness = self.edge_sharpness[e];
            let (a, b) = (self.strip(t, 2 * e, s - 1), self.strip(t, 2 * e + 1, s - 1));
            let sharp = crease(p, a, b, to);
            if sharpness >= if to == To::Next { 1.0 } else { SHARPNESS_INFINITE } {
                return sharp;
            }
            if let (To::Limit, true, &[c, d]) = (to, sharpness > 0.0, t.edge_corners.of(e)) {
                let [c, d] = [c, d].map(|c| c as usize);
                let spokes = [c, d].map(|c| self.strip(t, t.spoke(c), 1));
                // Beside the end each corner starts from, then beside the other.
                let beside = |c: usize| {
                    let both = [self.grid(t, c, s - 1, 1), self.grid(t, t.next(c), 1, s - 1)];
                    if t.corner_verts[c] == t.edges[e][0] { both } else { [both[1], both[0]] }
                };
                let ([c0, c1], [d0, d1]) = (beside(c), beside(d));
                return Ring::on_crease(p, [a, b], sharpness, spokes, [c0, c1, d0, d1]).limit(self.steps_left);
            }
            let corners = t.edge_corners.of(e).iter().map(|&c| c as usize);
            let edges = a.add(b).add(sum(corners.clone().map(|c| self.strip(t, t.spoke(c), 1))));
            let beside = |c: usize| self.grid(t, c, s - 1, 1).add(self.grid(t, t.next(c), 1, s - 1));
            let smooth = smooth(p, 4, edges, sum(corners.map(beside)), to);
            return if sharpness > 0.0 { mix(smooth, sharp, sharpness) } else { smooth };
        }
        let corners = t.vert_corners.of(i);
        let edges = t.vert_edges.of(i);
        if corners.is_empty() {
            return p;
        }
        let sharpness = |e: u32| self.sharpness_at(t, i, e);
        if to == To::Limit && (self.vert_sharpness[i] > 0.0 || edges.iter().any(|&e| sharpness(e) > 0.0)) {
            let is_border = |e: &&u32| sharpness(**e) >= SHARPNESS_INFINITE;
            let is_plain = self.vert_sharpness[i] <= 0.0
                && corners.len() > 1
                && edges.iter().all(|e| sharpness(*e) <= 0.0 || is_border(&e))
                && edges.iter().filter(is_border).count() == 2;
            // The limit of a border is the same after any step.
            let steps = if is_plain { 0 } else { self.steps_left };
            return if self.vert_sharpness[i] >= SHARPNESS_INFINITE { p } else { self.ring(t, i).limit(steps) };
        }
        if to == To::Limit && edges.iter().any(|&e| t.cut(i, e).is_some()) {
            return self.ring(t, i).limit(self.steps_left);
        }
        let end = |e: u32| self.strip(t, t.half(e as usize, i as u32), 1);
        let smooth = || {
            let across = sum(corners.iter().map(|&c| self.grid(t, c as usize, 1, 1)));
            let edges = edges.iter().filter(|&&e| t.cut(i, e) != Some(false));
            smooth(p, corners.len(), sum(edges.map(|&e| end(e))), across, to)
        };
        if to == To::Limit {
            return smooth();
        }
        coarse_vert_next(p, self.vert_sharpness[i], edges.iter().map(|&e| (end(e), sharpness(e))), smooth)
    }

    /// How sharp an edge is for the vertex at one of its ends.
    fn sharpness_at(&self, t: &Topology, v: usize, e: u32) -> f32 {
        if t.cut(v, e).is_none() {
            return self.edge_sharpness[e as usize];
        }
        // Of two edges that are one here only one counts, as it was before it was cut.
        let given = t.given_sharpness[e as usize];
        if t.cut(v, e) == Some(false) {
            0.0
        } else if given >= SHARPNESS_INFINITE {
            given
        } else {
            (given - self.steps as f32).max(0.0)
        }
    }

    /// What is around a coarse vertex.
    fn ring(&self, t: &Topology, v: usize) -> Ring<P> {
        let edges = t.vert_edges.of(v);
        let of_edge = |&e: &u32| RingEdge {
            p: self.strip(t, t.half(e as usize, v as u32), 1),
            own: self.edge_sharpness[e as usize],
            for_vert: self.sharpness_at(t, v, e),
            is_counted: t.cut(v, e) != Some(false),
        };
        let of_corner = |&c: &u32| {
            let c = c as usize;
            let at = |c: usize| edges.iter().position(|&e| e == t.corner_edges[c]).unwrap_or(0);
            ([at(c), at(t.prev(c))], self.grid(t, c, 1, 1))
        };
        Ring {
            p: self.verts[v],
            sharpness: self.vert_sharpness[v],
            edges: edges.iter().map(of_edge).collect(),
            faces: t.vert_corners.of(v).iter().map(of_corner).collect(),
        }
    }

    fn to(&self, t: &Topology, to: To) -> Self {
        let s = if to == To::Next { self.s * 2 } else { self.s };
        let verts = (0..self.verts.len()).into_par_iter().with_min_len(256).map(|i| self.vert_to(t, i, to));
        let verts: Vec<P> = verts.collect();
        let n = s - 1;
        let mut strips = vec![P::default(); t.strips_num() * n];
        let mut inner = vec![P::default(); t.corner_verts.len() * n * n];
        if n > 0 {
            let strips = strips.par_chunks_exact_mut(n).with_min_len(64).enumerate();
            strips.for_each(|(edge, out)| self.strip_to(t, edge, to, out));
            let inner = inner.par_chunks_exact_mut(n * n).with_min_len(16).enumerate();
            inner.for_each_init(Vec::new, |grid, (corner, out)| self.inner_to(t, corner, to, grid, out));
        }
        let after = |sharpness: &Array<f32>| match to {
            To::Next => sharpness.iter().map(|&s| sharpness_after(s)).collect(),
            To::Limit => sharpness.clone(),
        };
        Self {
            s,
            verts: verts.into(),
            strips: strips.into(),
            inner: inner.into(),
            edge_sharpness: after(&self.edge_sharpness),
            vert_sharpness: after(&self.vert_sharpness),
            steps: self.steps + 1,
            steps_left: self.steps_left.saturating_sub(1),
        }
    }

    /// The next step.
    #[must_use]
    pub fn refined(&self, t: &Topology) -> Self {
        self.to(t, To::Next)
    }

    /// Takes what is still sharp from here on as smooth, as [`Ring::limit`] does.
    fn end_creases(&mut self, t: &Topology) {
        for v in 0..t.verts_num {
            let (corners, edges) = (t.vert_corners.of(v), t.vert_edges.of(v));
            let is_kept = |s: f32| s >= SHARPNESS_INFINITE;
            let sharp = || edges.iter().map(|&e| self.sharpness_at(t, v, e)).filter(|&s| s > 0.0);
            let is_fading = self.vert_sharpness[v] > 0.0 || sharp().any(|s| !is_kept(s));
            let stays = corners.len() == 1 || (is_fading && sharp().filter(|&s| is_kept(s)).count() == 1);
            if stays {
                self.vert_sharpness[v] = SHARPNESS_INFINITE;
            }
        }
        for s in self.edge_sharpness.iter_mut().chain(self.vert_sharpness.iter_mut()) {
            if *s < SHARPNESS_INFINITE {
                *s = 0.0;
            }
        }
    }

    /// Where all points end up after endless steps.
    #[must_use]
    pub fn limit(&self, t: &Topology) -> Self {
        self.to(t, To::Limit)
    }

    /// The first step, from the coarse vertices.
    #[must_use]
    pub fn first(t: &Topology, points: &[P]) -> Self {
        let point = |v: u32| points.get(v as usize).copied().unwrap_or_default();
        let face = |f: usize| {
            let face = t.face(f);
            let n = face.len();
            sum(face.map(|c| point(t.corner_verts[c]))).mul(1.0 / n as f32)
        };
        let faces: Array<P> = (0..t.faces_num()).into_par_iter().with_min_len(256).map(face).collect::<Vec<_>>().into();
        let face_of = |c: u32| faces[t.corner_faces[c as usize] as usize];
        let edge = |e: usize| {
            let [a, b] = t.edges[e].map(point);
            let sharpness = t.edge_sharpness[e];
            let sharp = a.add(b).mul(0.5);
            if sharpness >= 1.0 {
                return sharp;
            }
            let beside = sum(t.edge_corners.of(e).iter().map(|&c| face_of(c)));
            let smooth = a.add(b).add(beside).mul(0.25);
            if sharpness > 0.0 { mix(smooth, sharp, sharpness) } else { smooth }
        };
        let vert = |v: usize| {
            let p = point(v as u32);
            let (corners, edges) = (t.vert_corners.of(v), t.vert_edges.of(v));
            if corners.is_empty() {
                return p;
            }
            let is_counted = |e: u32| t.cut(v, e) != Some(false);
            let end = |e: u32| {
                let [a, b] = t.edges[e as usize];
                point(if a as usize == v { b } else { a })
            };
            let smooth = || {
                let n = corners.len() as f32;
                let w = 1.0 / (n * n);
                let around = sum(edges.iter().filter(|e| is_counted(**e)).map(|&e| end(e)))
                    .add(sum(corners.iter().map(|&c| face_of(c))));
                p.mul((n - 2.0) / n).add(around.mul(w))
            };
            let sharpness = |e: u32| match t.cut(v, e) {
                None => t.edge_sharpness[e as usize],
                Some(true) => t.given_sharpness[e as usize],
                Some(false) => 0.0,
            };
            coarse_vert_next(p, t.vert_sharpness[v], edges.iter().map(|&e| (end(e), sharpness(e))), smooth)
        };
        let (v, e) = (t.verts_num, t.edges.len());
        let new = |i: usize| match (i.checked_sub(v + e), i.checked_sub(v)) {
            (Some(f), _) => faces[f],
            (None, Some(e)) => edge(e),
            _ => vert(i),
        };
        let verts: Vec<P> = (0..v + e + faces.len()).into_par_iter().with_min_len(256).map(new).collect();
        Self {
            s: 1,
            verts: verts.into(),
            strips: Array::default(),
            inner: Array::default(),
            edge_sharpness: t.edge_sharpness.iter().map(|&s| sharpness_after(s)).collect(),
            vert_sharpness: t.vert_sharpness.iter().map(|&s| sharpness_after(s)).collect(),
            steps: 1,
            steps_left: 0,
        }
    }
}

/// New points on an old row, in the middle of the three given, all regular vertices.
fn vertex_row<'a, P: Point + 'a>(low: &[P], mid: &[P], high: &[P], out: impl Iterator<Item = &'a mut P>, to: To) {
    let (w, we, wa) = if to == To::Next { (0.5625, 0.09375, 0.015625) } else { (16.0 / 36.0, 4.0 / 36.0, 1.0 / 36.0) };
    for (out, ((l, m), h)) in out.zip(low.windows(3).zip(mid.windows(3)).zip(high.windows(3))) {
        if let (&[a, b, c], &[d, p, e], &[f, g, i]) = (l, m, h) {
            let edges = b.add(d).add(e).add(g);
            let across = a.add(c).add(f).add(i);
            *out = p.mul(w).add(edges.mul(we)).add(across.mul(wa));
        }
    }
}

/// A coarse vertex after one more step, by its sharpness and that of its edges, whose other ends are given.
/// Where the rule changes with this step, something of both.
fn coarse_vert_next<P: Point>(
    p: P,
    vert_sharpness: f32,
    edges: impl Iterator<Item = (P, f32)> + Clone,
    smooth: impl Fn() -> P,
) -> P {
    let by_rule = |rule: Rule, ends: &mut dyn Iterator<Item = P>| match (rule, ends.next(), ends.next()) {
        (Rule::Smooth, ..) => smooth(),
        (Rule::Crease, Some(a), Some(b)) => crease(p, a, b, To::Next),
        _ => p,
    };
    let rule = vert_rule(vert_sharpness, edges.clone().filter(|e| e.1 > 0.0).count());
    let now = by_rule(rule, &mut edges.clone().filter(|e| e.1 > 0.0).map(|e| e.0));
    if rule == Rule::Smooth {
        return now;
    }
    let sharp_after = |s: f32| sharpness_after(s) > 0.0;
    let rule_after = vert_rule(sharpness_after(vert_sharpness), edges.clone().filter(|e| sharp_after(e.1)).count());
    if rule_after == rule {
        return now;
    }
    let after = by_rule(rule_after, &mut edges.clone().filter(|e| sharp_after(e.1)).map(|e| e.0));
    // By what stops being sharp.
    let ending = std::iter::once(vert_sharpness).chain(edges.map(|e| e.1)).filter(|&s| s > 0.0 && !sharp_after(s));
    let (total, count) = ending.fold((0.0, 0), |(total, count), s| (total + s, count + 1));
    let weight = if count == 0 { 0.0 } else { (total / count as f32).min(1.0) };
    mix(after, now, weight)
}

/// An edge of a [`Ring`]: the point at its other end, how sharp it is itself and for the vertex in the middle,
/// and whether it moves that at all.
#[derive(Clone, Copy, Debug)]
struct RingEdge<P> {
    p: P,
    own: f32,
    for_vert: f32,
    is_counted: bool,
}

/// A vertex and the points around it, which are all that decides where it ends up: the next step of these needs
/// no others. Where creases meet this takes the steps that the rest of the mesh is spared.
struct Ring<P> {
    p: P,
    sharpness: f32,
    edges: Vec<RingEdge<P>>,
    /// The two edges of each face and the point across it.
    faces: Vec<([usize; 2], P)>,
}

impl<P: Point> Ring<P> {
    /// Of a vertex on a crease between `along`. `across`: beside the first of these and the second, on one
    /// side and the other.
    fn on_crease(p: P, along: [P; 2], sharpness: f32, beside: [P; 2], across: [P; 4]) -> Self {
        let edge = |p: P, s: f32| RingEdge { p, own: s, for_vert: s, is_counted: true };
        let [a, b, c, d] = across;
        Self {
            p,
            sharpness: 0.0,
            edges: along.map(|p| edge(p, sharpness)).into_iter().chain(beside.map(|p| edge(p, 0.0))).collect(),
            faces: vec![([0, 2], a), ([1, 2], b), ([0, 3], c), ([1, 3], d)],
        }
    }

    fn smooth(&self, to: To) -> P {
        let edges = sum(self.edges.iter().filter(|e| e.is_counted).map(|e| e.p));
        smooth(self.p, self.faces.len(), edges, sum(self.faces.iter().map(|f| f.1)), to)
    }

    fn step(&mut self) {
        let next = {
            let edges = self.edges.iter().map(|e| (e.p, e.for_vert));
            coarse_vert_next(self.p, self.sharpness, edges, || self.smooth(To::Next))
        };
        let end = |i: usize| self.edges.get(i).map_or(self.p, |e| e.p);
        let centers: Vec<P> = self.faces.iter().map(|&([a, b], c)| average4([self.p, end(a), end(b), c])).collect();
        for (i, e) in self.edges.iter_mut().enumerate() {
            let sharp = self.p.add(e.p).mul(0.5);
            let beside = self.faces.iter().zip(&centers).filter(|(f, _)| f.0.contains(&i)).map(|(_, &c)| c);
            e.p = if e.own >= 1.0 { sharp } else { mix(self.p.add(e.p).add(sum(beside)).mul(0.25), sharp, e.own) };
            (e.own, e.for_vert) = (sharpness_after(e.own), sharpness_after(e.for_vert));
        }
        for (f, c) in self.faces.iter_mut().zip(centers) {
            f.1 = c;
        }
        (self.p, self.sharpness) = (next, sharpness_after(self.sharpness));
    }

    /// Where the vertex ends up if creases have an effect for so many steps more. After that the original takes
    /// what is still sharp as smooth, unless it meets an edge that stays sharp; and a vertex with a single face
    /// doesn't move.
    fn limit(mut self, steps: usize) -> P {
        for _ in 0..steps {
            self.step();
        }
        if self.sharpness >= SHARPNESS_INFINITE || self.faces.len() == 1 {
            return self.p;
        }
        let is_fading =
            self.sharpness > 0.0 || self.edges.iter().any(|e| e.for_vert > 0.0 && e.for_vert < SHARPNESS_INFINITE);
        let mut ends = self.edges.iter().filter(|e| e.for_vert >= SHARPNESS_INFINITE).map(|e| e.p);
        match (ends.next(), ends.next(), ends.next()) {
            (None, ..) => self.smooth(To::Limit),
            (Some(_), None, _) if !is_fading => self.smooth(To::Limit),
            (Some(a), Some(b), None) => crease(self.p, a, b, To::Limit),
            _ => self.p,
        }
    }
}

/// The surface of a mesh, `steps` steps on.
///
/// `quality`: the points are on the surface itself instead of near it, as far as the original's patches are.
/// Those follow creases for so many steps at most, see [`Ring::limit`].
#[must_use]
pub fn surface<P: Point>(t: &Topology, points: &[P], steps: usize, quality: Option<usize>) -> Level<P> {
    let steps = steps.max(1);
    let quality = quality.map(|q| q.max(1));
    let mut level = Level::first(t, points);
    for step in 1..=steps {
        if quality == Some(step) {
            level.end_creases(t);
        }
        if step < steps {
            level = level.refined(t);
        }
    }
    let Some(quality) = quality else { return level };
    level.steps_left = quality.saturating_sub(steps);
    level.limit(t)
}
