// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After source/blender/blenkernel/intern/mesh_calc_edges.cc (v5.3.1): the same edges in the same
// order. The original puts them in hash tables; here each vertex has a short list of the edges it is
// the lower end of, and a corner learns its edge when the edge is met instead of in a second search.

//! The edges of a mesh from its faces.

use crate::Mesh;
use crate::attribute_storage::{AttrData, AttrDomain, AttrValues, Attribute, AttributeStorage};
use crate::threading::{parallel_for, parallel_map};
use blenlib::math_base::power_of_2_min_i;
use blenlib::offset_indices::OffsetIndices;
use std::ops::Range;
use std::sync::atomic::{AtomicU32, Ordering};

const NONE: u32 = u32::MAX;

/// What [`calc_edges`] makes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CalcEdges {
    /// `.edge_verts`: the kept edges as they were, then the new ones, the lower vertex first.
    pub edges: Vec<[i32; 2]>,
    /// `.corner_edge`: the edge from each corner to the next one of its face.
    pub corner_edges: Vec<i32>,
    /// The old edges that were kept, for their attributes: edge `i` was `kept[i]`.
    pub kept: Vec<i32>,
    /// The edges that are new.
    pub new_edges: Range<usize>,
}

/// `get_parallel_maps_count`: how many groups the edges are made in, by the last bits of their lower
/// vertex. It shows in the order of the edges, so it must be the original's on the same machine.
fn maps_count(faces_num: usize) -> usize {
    if faces_num < 1000 {
        return 1;
    }
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8);
    power_of_2_min_i(threads as i32).cast_unsigned() as usize
}

/// `mesh_calc_edges`: with `keep_existing_edges` all of `old_edges` stay (once each), otherwise only
/// those a face uses.
#[must_use]
pub fn calc_edges(
    faces: OffsetIndices<'_>,
    corner_verts: &[i32],
    old_edges: &[[i32; 2]],
    keep_existing_edges: bool,
) -> CalcEdges {
    calc_edges_in_maps(faces, corner_verts, old_edges, keep_existing_edges, maps_count(faces.len()))
}

/// One group of edges.
#[derive(Default)]
struct EdgeMap {
    /// The edges in the order they were met, the lower vertex first.
    edges: Vec<[i32; 2]>,
    /// For each vertex of the group the last edge added that it is the lower end of.
    head: Vec<u32>,
    /// For each edge the one added before it at the same vertex.
    next: Vec<u32>,
}

impl EdgeMap {
    /// The place of an edge in the list, adding it when it is new.
    #[inline]
    fn index_of_or_add(&mut self, low: i32, high: i32, map_bits: u32) -> u32 {
        let slot = (low.cast_unsigned() >> map_bits) as usize;
        let Some(head) = self.head.get_mut(slot) else { return NONE };
        let mut at = *head;
        while let Some(&[_, h]) = self.edges.get(at as usize) {
            if h == high {
                return at;
            }
            at = self.next.get(at as usize).copied().unwrap_or(NONE);
        }
        let new = self.edges.len() as u32;
        self.next.push(*head);
        self.edges.push([low, high]);
        *head = new;
        new
    }

    /// The place of an edge, if it is there.
    fn find(&self, low: i32, high: i32, map_bits: u32) -> Option<u32> {
        let mut at = *self.head.get((low.cast_unsigned() >> map_bits) as usize)?;
        while let Some(&[_, h]) = self.edges.get(at as usize) {
            if h == high {
                return Some(at);
            }
            at = self.next.get(at as usize).copied()?;
        }
        None
    }
}

fn ordered(a: i32, b: i32) -> (i32, i32) {
    (a.min(b), a.max(b))
}

/// [`calc_edges`] with a given number of groups (a power of two).
fn calc_edges_in_maps(
    faces: OffsetIndices<'_>,
    corner_verts: &[i32],
    old_edges: &[[i32; 2]],
    keep_existing_edges: bool,
    maps: usize,
) -> CalcEdges {
    if corner_verts.is_empty() && (old_edges.is_empty() || !keep_existing_edges) {
        return CalcEdges::default();
    }
    let (mask, map_bits) = (maps as u32 - 1, maps.trailing_zeros());
    let verts = corner_verts.iter().chain(old_edges.iter().flatten()).fold(0, |m, &v| m.max(v)).cast_unsigned();
    let map_of = |low: i32| (low.cast_unsigned() & mask) as usize;

    // Each corner's edge, as its place in its group.
    let corner_places: Vec<AtomicU32> = parallel_map(corner_verts.len(), 1 << 16, |_| AtomicU32::new(NONE));
    let groups: Vec<EdgeMap> = parallel_map(maps, 1, |m| {
        let mut map = EdgeMap { head: vec![NONE; (verts >> map_bits) as usize + 1], ..EdgeMap::default() };
        if keep_existing_edges {
            for &[a, b] in old_edges {
                let (low, high) = ordered(a, b);
                if map_of(low) == m && low >= 0 {
                    map.index_of_or_add(low, high, map_bits);
                }
            }
        }
        for face in faces.iter() {
            let Some(cv) = corner_verts.get(face.clone()) else { continue };
            // The edge to each corner from the one before it, whose edge it is.
            let Some(&last) = cv.last() else { continue };
            let (mut prev, mut prev_corner) = (last, face.end - 1);
            for (corner, &vert) in face.zip(cv) {
                let (low, high) = ordered(prev, vert);
                if map_of(low) == m && low >= 0 {
                    let place = map.index_of_or_add(low, high, map_bits);
                    if let Some(c) = corner_places.get(prev_corner) {
                        c.store(place, Ordering::Relaxed);
                    }
                }
                (prev, prev_corner) = (vert, corner);
            }
        }
        map
    });

    // Which old edges stay, and where each edge of each group goes.
    let find = |[a, b]: [i32; 2]| {
        let (low, high) = ordered(a, b);
        let m = map_of(low);
        groups.get(m).and_then(|g| g.find(low, high, map_bits)).map(|place| (m, place as usize))
    };
    let mut result_index: Vec<Vec<i32>> = groups.iter().map(|g| vec![-1; g.edges.len()]).collect();
    let mut out = CalcEdges::default();
    for (i, &edge) in (0i32..).zip(old_edges) {
        let Some((m, place)) = find(edge) else { continue };
        if let Some(r) = result_index.get_mut(m).and_then(|r| r.get_mut(place))
            && *r == -1
        {
            *r = out.edges.len() as i32;
            out.edges.push(edge);
            out.kept.push(i);
        }
    }
    let kept = out.edges.len();
    for (map, index) in groups.iter().zip(&mut result_index) {
        for (r, &edge) in index.iter_mut().zip(&map.edges).filter(|(r, _)| **r == -1) {
            *r = out.edges.len() as i32;
            out.edges.push(edge);
        }
    }
    out.new_edges = kept..out.edges.len();

    let corner_edges: Vec<AtomicU32> = corner_places;
    const FACES: usize = 1024;
    parallel_for(faces.len().div_ceil(FACES), 1, |block| {
        for f in block * FACES..((block + 1) * FACES).min(faces.len()) {
            let face = faces.group(f);
            let Some(cv) = corner_verts.get(face.clone()) else { continue };
            for (i, corner) in face.enumerate() {
                let (Some(&a), Some(&b)) = (cv.get(i), cv.get(i + 1).or(cv.first())) else { continue };
                if let Some(c) = corner_edges.get(corner) {
                    let place = c.load(Ordering::Relaxed) as usize;
                    let edge = result_index.get(map_of(a.min(b))).and_then(|r| r.get(place)).copied().unwrap_or(-1);
                    c.store(edge.cast_unsigned(), Ordering::Relaxed);
                }
            }
        }
    });
    out.corner_edges = corner_edges.into_iter().map(|c| c.into_inner().cast_signed()).collect();
    out
}

impl Mesh<'_> {
    /// `mesh_calc_edges`: makes the edges of the faces, and each corner's edge. Edges that stay keep their
    /// attributes; new ones have zeros. With `select_new_edges` the new ones are selected, and no
    /// others.
    pub fn calc_edges(
        &mut self,
        attributes: &mut AttributeStorage<'_>,
        keep_existing_edges: bool,
        select_new_edges: bool,
    ) {
        let faces = OffsetIndices::new(&self.face_offsets);
        let made = calc_edges(faces, &self.corner_verts, &self.edges, keep_existing_edges);
        let edges_num = made.edges.len();
        let mut from = made.kept;
        from.resize(edges_num, -1);
        for a in attributes.iter_mut().filter(|a| a.domain == AttrDomain::Edge) {
            if let AttrData::Array(values) = &a.data {
                a.data = AttrData::Array(values.gather(&from));
            }
        }
        if let Some(sharp) = &mut self.sharp_edges {
            let of = |&i: &i32| usize::try_from(i).is_ok_and(|i| sharp.get(i) == Some(&true));
            *sharp = from.iter().map(of).collect();
        }
        self.edges = made.edges.into();
        self.corner_edges = made.corner_edges.into();
        if select_new_edges {
            attributes.remove(".select_edge");
            let selected: Vec<u8> = from.iter().map(|&i| u8::from(i < 0)).collect();
            let data = AttrData::Array(AttrValues::Bool(selected.into()));
            attributes.add(Attribute { name: ".select_edge".into(), domain: AttrDomain::Edge, data });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Every edge of every face is there once, and every corner knows its own.
    fn check(e: &CalcEdges, offsets: &[i32], cv: &[i32]) {
        let sorted: Vec<[i32; 2]> = e.edges.iter().map(|&[a, b]| [a.min(b), a.max(b)]).collect();
        assert_eq!(sorted.iter().collect::<HashSet<_>>().len(), e.edges.len());
        for f in OffsetIndices::new(offsets).iter() {
            for c in f.clone() {
                let next = if c + 1 == f.end { f.start } else { c + 1 };
                let (a, b) = (cv[c], cv[next]);
                assert_eq!(sorted[e.corner_edges[c] as usize], [a.min(b), a.max(b)], "corner {c}");
            }
        }
    }

    #[test]
    fn edges_of_a_grid() {
        let n = 60;
        let at = |x: i32, y: i32| (y * (n + 1) + x) * 7 % ((n + 1) * (n + 1));
        let cv: Vec<i32> = (0..n * n)
            .flat_map(|i| {
                let (x, y) = (i % n, i / n);
                [at(x, y), at(x + 1, y), at(x + 1, y + 1), at(x, y + 1)]
            })
            .collect();
        let offsets: Vec<i32> = (0..=n * n).map(|f| f * 4).collect();
        let faces = OffsetIndices::new(&offsets);
        for maps in [1, 4, 8] {
            let e = calc_edges_in_maps(faces, &cv, &[], true, maps);
            assert_eq!((e.edges.len() as i32, e.new_edges.clone()), (2 * n * (n + 1), 0..e.edges.len()));
            check(&e, &offsets, &cv);
            // All of them kept: nothing changes but the order of the new ones, of which there are none.
            let again = calc_edges_in_maps(faces, &cv, &e.edges, true, maps);
            assert_eq!((&again.edges, &again.corner_edges), (&e.edges, &e.corner_edges));
            assert!(again.new_edges.is_empty());
        }
    }

    #[test]
    fn old_edges_stay_or_go() {
        let (offsets, cv) = ([0, 4], [0, 1, 2, 3]);
        let faces = OffsetIndices::new(&offsets);
        // One of the face the other way around, twice, and a loose one.
        let old = [[2, 1], [5, 4], [1, 2]];
        let e = calc_edges_in_maps(faces, &cv, &old, true, 1);
        assert_eq!(e.edges, [[2, 1], [5, 4], [0, 3], [0, 1], [2, 3]]);
        assert_eq!((e.kept.clone(), e.new_edges.clone()), (vec![0, 1], 2..5));
        check(&e, &offsets, &cv);
        let e = calc_edges_in_maps(faces, &cv, &old, false, 1);
        assert_eq!((e.edges, e.kept), (vec![[2, 1], [0, 3], [0, 1], [2, 3]], vec![0]));
        // Broken vertices give no edge and no crash.
        let e = calc_edges_in_maps(faces, &[0, -1, 2, 3], &[], true, 2);
        assert_eq!(e.corner_edges.iter().filter(|&&c| c == -1).count(), 2);
    }
}
