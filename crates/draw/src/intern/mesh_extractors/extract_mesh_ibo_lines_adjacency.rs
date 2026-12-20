// SPDX-FileCopyrightText: 2021 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/mesh_extractors/extract_mesh_ibo_lines_adjacency.cc
// (v5.3.1): every edge of the triangles with the corner opposite to it on both sides, which shadow
// volumes find their silhouettes with.
//
// The original walks all triangles with one hash map of edges, on one thread. Here the triangles'
// edges are put in buckets by their lower vertex first; buckets have nothing to do with each
// other, so they are matched on all threads. Within an edge the triangles come in the same order,
// and the same cases are told apart, so the lines are the same ones in another order.

use super::extract_mesh::MeshRenderData;
use rayon::prelude::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};

/// Lines with adjacency: opposite corner, the edge, opposite corner. The second value is whether
/// the mesh is manifold: every edge has two triangles that wind in opposite directions along it.
#[must_use]
pub fn extract_lines_adjacency(mr: &MeshRenderData<'_, '_>) -> (Vec<[u32; 4]>, bool) {
    let tris = &mr.corner_tris;
    let vert = |c: u32| mr.mesh.corner_verts.get(c as usize).map_or(0, |&v| v.max(0) as u32);
    // Edge `e` of a triangle with the corner opposite to it first, as `rotate_vector` gives them.
    let rotated = |half: u32| {
        let [a, b, c] = tris.get(half as usize / 3).copied().unwrap_or_default();
        match half % 3 {
            0 => [c, a, b],
            1 => [b, c, a],
            _ => [a, b, c],
        }
    };
    let buckets = Buckets::new(tris, mr.mesh.verts_num(), &vert);
    let bucket = |v: usize, out: &mut Vec<[u32; 4]>, done: &mut Edges| -> bool {
        let mut is_manifold = true;
        done.clear();
        for &h in buckets.get(v) {
            let corners = rotated(h);
            let [_, v1, v2] = corners.map(vert);
            let (high, inverted) = (v1.max(v2), v1 > v2);
            let tri = corners.map(|c| mr.vertex_of_corner(c));
            match done.get(high) {
                None => done.push(high, EdgeState::Seen { tri, inverted }),
                Some(EdgeState::Handled) => is_manifold = false,
                Some(state @ EdgeState::Seen { .. }) => {
                    let seen = std::mem::replace(state, EdgeState::Handled);
                    let EdgeState::Seen { tri: other, inverted: other_inverted } = seen else { continue };
                    let [opposite, a, b] = tri;
                    let [across, ..] = other;
                    if other_inverted == inverted {
                        // Both wind the same way: two open edges.
                        out.push([opposite, a, b, opposite]);
                        out.push([across, a, b, across]);
                        is_manifold = false;
                    } else {
                        out.push([opposite, a, b, across]);
                    }
                }
            }
        }
        // Edges with one triangle.
        for (_, state) in &done.states {
            if let EdgeState::Seen { tri: [opposite, a, b], .. } = state {
                out.push([*opposite, *a, *b, *opposite]);
                is_manifold = false;
            }
        }
        is_manifold
    };
    const CHUNK: usize = 4096;
    let verts = mr.mesh.verts_num();
    let run = |chunk: usize| {
        let mut out = Vec::new();
        let mut done = Edges::default();
        let mut manifold = true;
        for v in chunk * CHUNK..((chunk + 1) * CHUNK).min(verts) {
            manifold &= bucket(v, &mut out, &mut done);
        }
        (out, manifold)
    };
    let chunks = verts.div_ceil(CHUNK);
    if chunks <= 2 {
        let parts: Vec<_> = (0..chunks).map(run).collect();
        let manifold = parts.iter().all(|p| p.1);
        return (parts.into_iter().flat_map(|p| p.0).collect(), manifold);
    }
    let parts: Vec<(Vec<[u32; 4]>, bool)> = (0..chunks).into_par_iter().map(run).collect();
    let manifold = parts.iter().all(|p| p.1);
    let mut out = vec![[0u32; 4]; parts.iter().map(|p| p.0.len()).sum()];
    let mut places: Vec<&mut [[u32; 4]]> = Vec::with_capacity(parts.len());
    let mut rest = out.as_mut_slice();
    for (p, _) in &parts {
        let (place, after) = std::mem::take(&mut rest).split_at_mut(p.len());
        places.push(place);
        rest = after;
    }
    places.into_par_iter().zip(&parts).for_each(|(place, (p, _))| place.copy_from_slice(p));
    (out, manifold)
}

/// Vertices whose buckets one task sorts.
const SORT_CHUNK: usize = 1 << 14;

/// The triangles' edges sorted by their lower vertex: where each vertex's start in `halves`, which
/// holds triangle number * 3 + edge.
struct Buckets {
    offsets: Vec<u32>,
    halves: Vec<u32>,
}

/// The lower vertex of each edge of a triangle, in the order of `rotated`.
fn lows([a, b, c]: [u32; 3]) -> [u32; 3] {
    [a.min(b), c.min(a), b.min(c)]
}

impl Buckets {
    fn new(tris: &[[u32; 3]], verts_num: usize, vert: &(dyn Fn(u32) -> u32 + Sync)) -> Self {
        if tris.len() < 1 << 14 || rayon::current_num_threads() == 1 {
            return Self::one_thread(tris, verts_num, vert);
        }
        let counts: Vec<AtomicU32> = (0..=verts_num).into_par_iter().map(|_| AtomicU32::new(0)).collect();
        tris.par_iter().with_min_len(4096).for_each(|t| {
            for v in lows(t.map(vert)) {
                if let Some(c) = counts.get(v as usize) {
                    c.fetch_add(1, Ordering::Relaxed);
                }
            }
        });
        let mut total = 0;
        let offsets: Vec<u32> = counts
            .into_iter()
            .map(|c| {
                let start = total;
                total += c.into_inner();
                start
            })
            .collect();
        let next: Vec<AtomicU32> = offsets.par_iter().map(|o| AtomicU32::new(*o)).collect();
        let halves: Vec<AtomicU32> = (0..total).into_par_iter().map(|_| AtomicU32::new(0)).collect();
        tris.par_iter().enumerate().with_min_len(4096).for_each(|(i, t)| {
            for (e, v) in lows(t.map(vert)).into_iter().enumerate() {
                let Some(next) = next.get(v as usize) else { continue };
                if let Some(h) = halves.get(next.fetch_add(1, Ordering::Relaxed) as usize) {
                    h.store((i * 3 + e) as u32, Ordering::Relaxed);
                }
            }
        });
        drop(next);
        let mut halves: Vec<u32> = halves.into_par_iter().map(AtomicU32::into_inner).collect();
        // Threads fill a bucket in any order; the first two triangles of an edge are told by theirs.
        let mut parts: Vec<&mut [u32]> = Vec::with_capacity(verts_num / SORT_CHUNK + 1);
        let mut rest = halves.as_mut_slice();
        let mut at = 0;
        for end in (SORT_CHUNK..verts_num).step_by(SORT_CHUNK).chain([verts_num]) {
            let end = offsets.get(end).copied().unwrap_or(total) as usize;
            let (part, after) = std::mem::take(&mut rest).split_at_mut(end - at);
            parts.push(part);
            rest = after;
            at = end;
        }
        parts.into_par_iter().enumerate().for_each(|(i, part)| {
            let first = i * SORT_CHUNK;
            let base = offsets.get(first).copied().unwrap_or(0);
            for w in offsets.get(first..=(first + SORT_CHUNK).min(verts_num)).unwrap_or(&[]).windows(2) {
                if let [a, b] = *w
                    && let Some(bucket) = part.get_mut((a - base) as usize..(b - base) as usize)
                {
                    bucket.sort_unstable();
                }
            }
        });
        Self { offsets, halves }
    }

    fn one_thread(tris: &[[u32; 3]], verts_num: usize, vert: &(dyn Fn(u32) -> u32 + Sync)) -> Self {
        let mut offsets = vec![0u32; verts_num + 1];
        for t in tris {
            for v in lows(t.map(vert)) {
                if let Some(o) = offsets.get_mut(v as usize) {
                    *o += 1;
                }
            }
        }
        let mut total = 0;
        for o in &mut offsets {
            let n = std::mem::replace(o, total);
            total += n;
        }
        let mut halves = vec![0u32; total as usize];
        let mut next = offsets.clone();
        for (i, t) in tris.iter().enumerate() {
            for (e, v) in lows(t.map(vert)).into_iter().enumerate() {
                if let Some(n) = next.get_mut(v as usize) {
                    if let Some(h) = halves.get_mut(*n as usize) {
                        *h = (i * 3 + e) as u32;
                    }
                    *n += 1;
                }
            }
        }
        Self { offsets, halves }
    }

    fn get(&self, v: usize) -> &[u32] {
        match (self.offsets.get(v), self.offsets.get(v + 1)) {
            (Some(&a), Some(&b)) => self.halves.get(a as usize..b as usize).unwrap_or(&[]),
            _ => &[],
        }
    }
}

/// The edges from one vertex to higher ones. Most vertices have a handful; the middle of a fan can
/// have as many as the mesh, so those get a map.
#[derive(Default)]
struct Edges {
    states: Vec<(u32, EdgeState)>,
    by_high: HashMap<u32, usize>,
}

impl Edges {
    const MANY: usize = 32;

    fn clear(&mut self) {
        self.states.clear();
        self.by_high.clear();
    }

    fn get(&mut self, high: u32) -> Option<&mut EdgeState> {
        if self.states.len() <= Self::MANY {
            return self.states.iter_mut().find(|(k, _)| *k == high).map(|(_, s)| s);
        }
        self.by_high.get(&high).and_then(|i| self.states.get_mut(*i)).map(|(_, s)| s)
    }

    fn push(&mut self, high: u32, state: EdgeState) {
        self.states.push((high, state));
        match self.states.len() {
            n if n <= Self::MANY => {}
            n if n == Self::MANY + 1 => {
                self.by_high.extend(self.states.iter().enumerate().map(|(i, (k, _))| (*k, i)));
            }
            n => {
                self.by_high.insert(high, n - 1);
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum EdgeState {
    /// One triangle so far: opposite corner and edge, and whether it runs from the higher vertex.
    Seen {
        tri: [u32; 3],
        inverted: bool,
    },
    Handled,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threads_sort_the_edges_as_one_does() {
        // A grid of triangles, and one vertex that is in ten thousand of them.
        let mut tris: Vec<[u32; 3]> = Vec::new();
        let n = 200;
        for y in 0..n - 1 {
            for x in 0..n - 1 {
                let v = y * n + x;
                tris.push([v, v + 1, v + n + 1]);
                tris.push([v + n + 1, v + n, v]);
            }
        }
        tris.extend((1..10_000).map(|i| [0, i, i + 1]));
        assert!(tris.len() >= 1 << 14);
        let verts = (n * n) as usize;
        let many = Buckets::new(&tris, verts, &|c| c);
        let one = Buckets::one_thread(&tris, verts, &|c| c);
        assert!(many.offsets == one.offsets && many.halves == one.halves);
        assert_eq!(one.halves.len(), tris.len() * 3);
    }

    #[test]
    fn a_vertex_may_have_any_number_of_edges() {
        let mut edges = Edges::default();
        for high in 0..1000 {
            assert!(edges.get(high).is_none());
            edges.push(high, EdgeState::Seen { tri: [high, 0, 0], inverted: false });
        }
        for high in 0..1000 {
            assert!(matches!(edges.get(high), Some(EdgeState::Seen { tri: [t, ..], .. }) if *t == high));
        }
        edges.clear();
        assert!(edges.get(5).is_none());
    }
}
