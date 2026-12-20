// SPDX-FileCopyrightText: 2018 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/subdiv_foreach.cc (v5.3.1). The original goes
// through the elements with callbacks; here the numbers are functions of the places.

//! Which number each element of a subdivided mesh has.

use super::catmark::Topology;
use bmesh::array::Array;

/// The numbers of the elements of a subdivided mesh. Vertices: the coarse ones, then those on each coarse
/// edge, then those inside each face. Edges: the pieces of the coarse edges, then those inside each face.
///
/// Inside a face everything is named by places on squares: a quad is one square with `resolution` points a
/// side, from its first corner along its first edge; other faces have a square for each corner, up to the
/// middle of the face, with [`Self::patch_resolution`] points a side.
pub struct Layout<'a> {
    t: &'a Topology,
    /// Points along a coarse edge, with its ends (`ToMeshSettings::resolution`).
    pub resolution: usize,
    vert_offset: Array<usize>,
    edge_offset: Array<usize>,
    /// The first new face of each coarse one.
    face_offset: Array<usize>,
    pub verts_num: usize,
    pub edges_num: usize,
}

/// Inner edges of a square of `n` by `n` points (`num_inner_edges_per_ptex_face_get` of one less).
fn rows_and_columns(across: usize, down: usize) -> usize {
    across.saturating_sub(1) * down + across * down.saturating_sub(1)
}

impl<'a> Layout<'a> {
    #[must_use]
    pub fn new(t: &'a Topology, resolution: usize) -> Self {
        let mut layout = Self {
            t,
            resolution,
            vert_offset: Array::default(),
            edge_offset: Array::default(),
            face_offset: Array::default(),
            verts_num: 0,
            edges_num: 0,
        };
        let mut verts = t.verts_num + t.edges.len() * (resolution - 2);
        let mut edges = t.edges.len() * (resolution - 1);
        let mut faces = 0;
        for f in 0..t.faces_num() {
            layout.vert_offset.push(verts);
            layout.edge_offset.push(edges);
            layout.face_offset.push(faces);
            let (n, p) = (t.face(f).len(), layout.patch_resolution());
            if n == 4 {
                let inner = resolution - 2;
                verts += inner * inner;
                edges += rows_and_columns(inner, inner) + 4 * inner;
                faces += (resolution - 1) * (resolution - 1);
            } else {
                verts += 1 + n * (p - 1) * (p - 2);
                edges += n * (Self::patch_edges(p) + (p - 2) + (2 * p - 3)) + if p >= 3 { n } else { 0 };
                faces += n * (p - 1) * (p - 1);
            }
        }
        layout.face_offset.push(faces);
        (layout.verts_num, layout.edges_num) = (verts, edges);
        layout
    }

    /// Points along a side of a square of a face that isn't a quad.
    #[must_use]
    pub fn patch_resolution(&self) -> usize {
        self.resolution / 2 + 1
    }

    /// The edges inside one square of such a face.
    fn patch_edges(p: usize) -> usize {
        rows_and_columns(p - 1, p - 2)
    }

    /// The new faces of a coarse one.
    #[must_use]
    pub fn faces(&self, f: usize) -> std::ops::Range<usize> {
        self.face_offset[f]..self.face_offset[f + 1]
    }

    /// The first vertex inside a face: the middle, if it isn't a quad.
    #[must_use]
    pub fn inner_verts(&self, f: usize) -> usize {
        self.vert_offset[f]
    }

    /// The first edge inside a face.
    #[must_use]
    pub fn inner_edges(&self, f: usize) -> usize {
        self.edge_offset[f]
    }

    /// A vertex of a coarse edge, `i` places from its end at `v`.
    #[must_use]
    pub fn edge_vert(&self, e: usize, v: u32, i: usize) -> usize {
        let [a, b] = self.t.edges[e];
        let n = self.resolution - 1;
        let i = if a == v { i } else { n - i };
        if i == 0 {
            a as usize
        } else if i == n {
            b as usize
        } else {
            self.t.verts_num + e * (n - 1) + i - 1
        }
    }

    /// The piece of a coarse edge from `i` to `i + 1` places from its end at `v`.
    fn edge_piece(&self, e: usize, v: u32, i: usize) -> usize {
        let n = self.resolution - 1;
        e * n + if self.t.edges[e][0] == v { i } else { n - 1 - i }
    }

    /// The vertex and the edge of the corner `k` places after the first of a face.
    fn corner(&self, f: usize, k: usize) -> (u32, usize) {
        let c = self.t.face(f).start + k;
        (self.t.corner_verts[c], self.t.corner_edges[c] as usize)
    }

    /// A vertex of a quad.
    #[must_use]
    pub fn quad_vert(&self, f: usize, x: usize, y: usize) -> usize {
        let n = self.resolution - 1;
        let on_side = |k: usize, i: usize| {
            let (v, e) = self.corner(f, k);
            self.edge_vert(e, v, i)
        };
        if y == 0 {
            on_side(0, x)
        } else if x == n {
            on_side(1, y)
        } else if y == n {
            on_side(2, n - x)
        } else if x == 0 {
            on_side(3, n - y)
        } else {
            self.vert_offset[f] + (y - 1) * (n - 1) + x - 1
        }
    }

    /// The edge of a quad from `x`, `y` to the next `x`.
    fn quad_row(&self, f: usize, x: usize, y: usize) -> usize {
        let n = self.resolution - 1;
        let inner = n - 1;
        let start = self.edge_offset[f];
        let connections = start + rows_and_columns(inner, inner);
        let on_side = |k: usize, i: usize| {
            let (v, e) = self.corner(f, k);
            self.edge_piece(e, v, i)
        };
        if y == 0 {
            on_side(0, x)
        } else if y == n {
            on_side(2, n - 1 - x)
        } else if x == 0 {
            connections + 3 * inner + n - 1 - y
        } else if x == n - 1 {
            connections + inner + y - 1
        } else {
            start + (y - 1) * (2 * inner - 1) + x - 1
        }
    }

    /// The edge of a quad from `x`, `y` to the next `y`.
    fn quad_column(&self, f: usize, x: usize, y: usize) -> usize {
        let n = self.resolution - 1;
        let inner = n - 1;
        let start = self.edge_offset[f];
        let connections = start + rows_and_columns(inner, inner);
        let on_side = |k: usize, i: usize| {
            let (v, e) = self.corner(f, k);
            self.edge_piece(e, v, i)
        };
        if x == 0 {
            on_side(3, n - 1 - y)
        } else if x == n {
            on_side(1, y)
        } else if y == 0 {
            connections + x - 1
        } else if y == n - 1 {
            connections + 2 * inner + n - 1 - x
        } else {
            start + (y - 1) * (2 * inner - 1) + inner - 1 + x - 1
        }
    }

    /// The corner before the corner `k` of a face.
    fn before(&self, f: usize, k: usize) -> usize {
        if k == 0 { self.t.face(f).len() - 1 } else { k - 1 }
    }

    /// A vertex of the square of the corner `k` of a face that isn't a quad.
    #[must_use]
    pub fn patch_vert(&self, f: usize, k: usize, x: usize, y: usize) -> usize {
        let m = self.patch_resolution() - 1;
        let (v, e) = self.corner(f, k);
        if (x, y) == (m, m) {
            self.vert_offset[f]
        } else if y == 0 {
            self.edge_vert(e, v, x)
        } else if x == 0 {
            self.edge_vert(self.corner(f, self.before(f, k)).1, v, y)
        } else if y == m {
            self.patch_vert(f, self.before(f, k), m, x)
        } else {
            self.vert_offset[f] + 1 + k * m * (m - 1) + (y - 1) * m + x - 1
        }
    }

    /// Where the edges between and around the squares of a face start: those between two squares, those to
    /// the middle, those to the coarse edges.
    fn patch_starts(&self, f: usize) -> [usize; 3] {
        let (n, p) = (self.t.face(f).len(), self.patch_resolution());
        let between = self.edge_offset[f] + n * Self::patch_edges(p);
        let middle = between + n * (p - 2);
        [between, middle, middle + if p >= 3 { n } else { 0 }]
    }

    /// The edge of such a square from `x`, `y` to the next `x`.
    fn patch_row(&self, f: usize, k: usize, x: usize, y: usize) -> usize {
        let m = self.patch_resolution() - 1;
        let (v, e) = self.corner(f, k);
        if y == 0 {
            self.edge_piece(e, v, x)
        } else if y == m {
            self.patch_column(f, self.before(f, k), m, x)
        } else if x == 0 {
            self.patch_starts(f)[2] + k * (2 * m - 1) + m + y - 1
        } else {
            self.edge_offset[f] + k * Self::patch_edges(m + 1) + (y - 1) * (2 * m - 1) + x - 1
        }
    }

    /// The edge of such a square from `x`, `y` to the next `y`.
    fn patch_column(&self, f: usize, k: usize, x: usize, y: usize) -> usize {
        let m = self.patch_resolution() - 1;
        let v = self.corner(f, k).0;
        let [between, middle, around] = self.patch_starts(f);
        if x == 0 {
            self.edge_piece(self.corner(f, self.before(f, k)).1, v, y)
        } else if y == 0 {
            around + k * (2 * m - 1) + x - 1
        } else if (x, y) == (m, m - 1) {
            middle + k
        } else if y == m - 1 {
            between + self.before(f, k) * (m - 1) + x - 1
        } else {
            self.edge_offset[f] + k * Self::patch_edges(m + 1) + (y - 1) * (2 * m - 1) + m - 1 + x - 1
        }
    }

    /// The new faces of a coarse one in their order: the square they are in and their place there.
    #[must_use]
    pub fn cells(&self, f: usize) -> Vec<(usize, usize, usize)> {
        let n = self.t.face(f).len();
        let mut cells = Vec::with_capacity(self.faces(f).len());
        if n == 4 {
            let m = self.resolution - 2;
            for y in 1..m {
                cells.extend((1..m).map(|x| (0, x, y)));
            }
            // Then round the sides.
            cells.extend((0..m).map(|i| (0, i, 0)));
            cells.extend((0..m).map(|i| (0, m, i)));
            cells.extend((0..m).map(|i| (0, m - i, m)));
            cells.extend((0..m).map(|i| (0, 0, m - i)));
            return cells;
        }
        let m = self.patch_resolution() - 1;
        for k in 0..n {
            for y in 1..m.saturating_sub(1) {
                cells.extend((1..m).map(|x| (k, x, y)));
            }
        }
        for k in 0..n {
            let next = if k + 1 == n { 0 } else { k + 1 };
            cells.extend((1..m.saturating_sub(1)).map(|x| (next, x, m - 1)));
        }
        if m >= 2 {
            cells.extend((0..n).map(|k| (k, m - 1, m - 1)));
        }
        for k in 0..n {
            cells.extend((0..m).map(|x| (k, x, 0)));
            cells.extend((1..m).map(|y| (k, 0, y)));
        }
        cells
    }

    /// The vertices and edges of a new face, from its corner at the lowest place on.
    #[must_use]
    pub fn cell(&self, f: usize, (k, x, y): (usize, usize, usize)) -> [(usize, usize); 4] {
        if self.t.face(f).len() == 4 {
            [
                (self.quad_vert(f, x, y), self.quad_row(f, x, y)),
                (self.quad_vert(f, x + 1, y), self.quad_column(f, x + 1, y)),
                (self.quad_vert(f, x + 1, y + 1), self.quad_row(f, x, y + 1)),
                (self.quad_vert(f, x, y + 1), self.quad_column(f, x, y)),
            ]
        } else {
            [
                (self.patch_vert(f, k, x, y), self.patch_row(f, k, x, y)),
                (self.patch_vert(f, k, x + 1, y), self.patch_column(f, k, x + 1, y)),
                (self.patch_vert(f, k, x + 1, y + 1), self.patch_row(f, k, x, y + 1)),
                (self.patch_vert(f, k, x, y + 1), self.patch_column(f, k, x, y)),
            ]
        }
    }

    /// The edges inside a face, in their order, each with its vertices in theirs.
    #[must_use]
    pub fn edges_of_face(&self, f: usize) -> Vec<[usize; 2]> {
        let n = self.t.face(f).len();
        let mut edges = Vec::new();
        // Rows and columns in turn, of vertices `across` by `down` one after another.
        let mut square = |first: usize, across: usize, down: usize| {
            for y in 0..down {
                let row = first + y * across;
                edges.extend((1..across).map(|x| [row + x - 1, row + x]));
                if y + 1 < down {
                    edges.extend((0..across).map(|x| [row + x, row + x + across]));
                }
            }
        };
        if n == 4 {
            let r = self.resolution - 1;
            square(self.vert_offset[f], r - 1, r - 1);
            for k in 0..4 {
                let (v, e) = self.corner(f, k);
                for i in 1..r {
                    let (x, y) = match k {
                        0 => (i, 1),
                        1 => (r - 1, i),
                        2 => (r - i, r - 1),
                        _ => (1, r - i),
                    };
                    edges.push([self.edge_vert(e, v, i), self.quad_vert(f, x, y)]);
                }
            }
            return edges;
        }
        let m = self.patch_resolution() - 1;
        let middle = self.vert_offset[f];
        for k in 0..n {
            square(middle + 1 + k * m * (m - 1), m, m - 1);
        }
        for k in 0..n {
            let next = if k + 1 == n { 0 } else { k + 1 };
            edges.extend((1..m).map(|i| [self.patch_vert(f, k, m, i), self.patch_vert(f, next, i, m - 1)]));
        }
        if m >= 2 {
            edges.extend((0..n).map(|k| [middle, self.patch_vert(f, k, m, m - 1)]));
        }
        for k in 0..n {
            edges.extend((1..=m).map(|x| [self.patch_vert(f, k, x, 0), self.patch_vert(f, k, x, 1)]));
            edges.extend((1..m).map(|y| [self.patch_vert(f, k, 0, y), self.patch_vert(f, k, 1, y)]));
        }
        edges
    }
}
