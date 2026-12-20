// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/mesh_mapping.cc (v5.3.1).

//! What uses what in a mesh: the faces, edges and corners of each vertex or edge, the corners that
//! share a place in a UV map, smooth groups, and the islands seams cut a mesh into.

use crate::Mesh;
use blenlib::bits::BitVector;
use blenlib::offset_indices::{GroupedSpan, OffsetIndices, build_groups_from_indices, build_reverse_map};
use blenlib::polyfill::cross_poly_v2;
use blenlib::threading::parallel_map;

/// For each item (a vertex, say) the list of those that use it, ascending.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ElemMap {
    pub offsets: Vec<i32>,
    pub indices: Vec<i32>,
}

impl ElemMap {
    fn new((offsets, indices): (Vec<i32>, Vec<i32>)) -> Self {
        ElemMap { offsets, indices }
    }

    /// The users of item `i`.
    #[must_use]
    pub fn group(&self, i: usize) -> &[i32] {
        self.as_grouped().group(i)
    }

    #[must_use]
    pub fn as_grouped(&self) -> GroupedSpan<'_, i32> {
        GroupedSpan { offsets: OffsetIndices::new(&self.offsets), data: &self.indices }
    }

    /// The map with each user replaced by what it belongs to.
    fn through(mut self, of: impl Fn(usize) -> i32) -> Self {
        for i in &mut self.indices {
            *i = usize::try_from(*i).map_or(-1, &of);
        }
        self
    }
}

impl Mesh<'_> {
    /// `build_corner_to_face_map`.
    #[must_use]
    pub fn corner_to_face_map(&self) -> Vec<i32> {
        build_reverse_map(OffsetIndices::new(&self.face_offsets))
    }

    /// `build_vert_to_edge_map`.
    #[must_use]
    pub fn vert_to_edge_map(&self) -> ElemMap {
        let edge_verts = self.edges.as_flattened();
        ElemMap::new(build_groups_from_indices(edge_verts, self.verts_num())).through(|i| (i / 2) as i32)
    }

    /// `build_vert_to_corner_map`.
    #[must_use]
    pub fn vert_to_corner_map(&self) -> ElemMap {
        ElemMap::new(build_groups_from_indices(&self.corner_verts, self.verts_num()))
    }

    /// `build_vert_to_face_map`.
    #[must_use]
    pub fn vert_to_face_map(&self) -> ElemMap {
        let of_corner = self.corner_to_face_map();
        self.vert_to_corner_map().through(|c| of_corner.get(c).copied().unwrap_or(-1))
    }

    /// `build_edge_to_corner_map`.
    #[must_use]
    pub fn edge_to_corner_map(&self) -> ElemMap {
        ElemMap::new(build_groups_from_indices(&self.corner_edges, self.edges.len()))
    }

    /// `build_edge_to_face_map`.
    #[must_use]
    pub fn edge_to_face_map(&self) -> ElemMap {
        let of_corner = self.corner_to_face_map();
        self.edge_to_corner_map().through(|c| of_corner.get(c).copied().unwrap_or(-1))
    }

    /// `BKE_mesh_vert_corner_tri_map_create`: the triangles of each vertex.
    #[must_use]
    pub fn vert_to_corner_tri_map(&self, corner_tris: &[[u32; 3]]) -> ElemMap {
        let vert = |&c: &u32| self.corner_verts.get(c as usize).copied().unwrap_or(-1);
        let verts: Vec<i32> = corner_tris.as_flattened().iter().map(vert).collect();
        ElemMap::new(build_groups_from_indices(&verts, self.verts_num())).through(|i| (i / 3) as i32)
    }
}

/// `BKE_mesh_origindex_map_create`: for each of `source_num` elements those made from it, by the number
/// of the element each was made from (-1 for none).
#[must_use]
pub fn origindex_map(origindex: &[i32], source_num: usize) -> ElemMap {
    ElemMap::new(build_groups_from_indices(origindex, source_num))
}

/// `UvMapVert`: a corner, as one of a face.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UvMapVert {
    pub face_index: u32,
    /// Which corner of the face.
    pub loop_of_face_index: u16,
    /// The first of those at another place in the UV map than the ones before.
    pub separate: bool,
}

/// `UvVertMap`: for each vertex its corners, those at the same place in a UV map together.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UvVertMap {
    offsets: Vec<i32>,
    corners: Vec<UvMapVert>,
}

impl UvVertMap {
    /// `BKE_mesh_uv_vert_map_create`: places nearer than `limit` are the same. With `use_winding` corners of
    /// faces that lie mirrored in the map aren't. `None` without faces.
    #[must_use]
    pub fn new(mesh: &Mesh<'_>, uv_map: &[[f32; 2]], limit: [f32; 2], use_winding: bool) -> Option<Self> {
        if mesh.faces_num() == 0 {
            return None;
        }
        let mirrored = |f: usize| use_winding && uv_map.get(mesh.face(f)).is_some_and(|uvs| cross_poly_v2(uvs) < 0.0);
        let mirrored = parallel_map(mesh.faces_num(), 1024, mirrored);
        let of_corner = mesh.corner_to_face_map();
        let map = mesh.vert_to_corner_map();
        let face_of = |c: i32| {
            let f = usize::try_from(c).ok().and_then(|c| of_corner.get(c)).copied().unwrap_or(0);
            usize::try_from(f).unwrap_or(0)
        };
        let uv_of = |c: i32| usize::try_from(c).ok().and_then(|c| uv_map.get(c)).copied().unwrap_or_default();
        let same = |a: i32, b: i32| {
            let ([ax, ay], [bx, by]) = (uv_of(a), uv_of(b));
            (ax - bx).abs() < limit[0]
                && (ay - by).abs() < limit[1]
                && mirrored.get(face_of(a)) == mirrored.get(face_of(b))
        };
        let of_vert = |v: usize| {
            // The original puts each corner it meets in front of the ones before, twice.
            let mut left: Vec<i32> = map.group(v).iter().rev().copied().collect();
            let mut sorted: Vec<UvMapVert> = Vec::with_capacity(left.len());
            while !left.is_empty() {
                let first = left.remove(0);
                let mut run = vec![first];
                left.retain(|&c| {
                    let same = same(first, c);
                    if same {
                        run.push(c);
                    }
                    !same
                });
                let of = |(i, &c): (usize, &i32)| {
                    let f = face_of(c);
                    let start = mesh.face(f).start;
                    let corner = usize::try_from(c).unwrap_or(0).saturating_sub(start);
                    UvMapVert { face_index: f as u32, loop_of_face_index: corner as u16, separate: i == 0 }
                };
                let run: Vec<UvMapVert> = run.iter().rev().enumerate().map(of).collect();
                sorted.splice(0..0, run);
            }
            sorted
        };
        let corners = parallel_map(mesh.verts_num(), 1024, of_vert).concat();
        Some(UvVertMap { offsets: map.offsets, corners })
    }

    /// `BKE_mesh_uv_vert_map_get_vert`.
    #[must_use]
    pub fn vert(&self, v: usize) -> &[UvMapVert] {
        self.corners.get(OffsetIndices::new(&self.offsets).group(v)).unwrap_or(&[])
    }
}

/// `face_edge_loop_islands_calc` without bit flags: numbers the runs of faces that `is_boundary` (an
/// edge, seen from a face) doesn't part, from 1 on. Gives each face's number, how many there
/// are, and the edges that part them.
fn face_islands(
    mesh: &Mesh<'_>,
    edge_to_face: &ElemMap,
    is_boundary: impl Fn(usize, i32, &[i32]) -> bool,
) -> (Vec<i32>, i32, BitVector) {
    let mut groups = vec![0; mesh.faces_num()];
    let mut boundaries = BitVector::new(mesh.edges.len(), false);
    let mut tot_group = 0;
    for first in 0..groups.len() {
        if groups.get(first) != Some(&0) {
            continue;
        }
        tot_group += 1;
        for_each_in_island(mesh, edge_to_face, &mut groups, first, tot_group, &is_boundary, |_, edge| {
            if let Ok(e) = usize::try_from(edge) {
                boundaries.set(e, true);
            }
        });
    }
    (groups, tot_group, boundaries)
}

/// Gives face `first` and all it is joined to the number `group`, going outwards. `at_boundary` gets the
/// corners and edges at the rim. Gives the faces.
fn for_each_in_island(
    mesh: &Mesh<'_>,
    edge_to_face: &ElemMap,
    groups: &mut [i32],
    first: usize,
    group: i32,
    is_boundary: &impl Fn(usize, i32, &[i32]) -> bool,
    mut at_boundary: impl FnMut(usize, i32),
) -> Vec<usize> {
    let mut faces = vec![first];
    if let Some(g) = groups.get_mut(first) {
        *g = group;
    }
    let mut at = 0;
    while let Some(&face) = faces.get(at) {
        at += 1;
        for c in mesh.face(face) {
            let Some(&edge) = mesh.corner_edges.get(c) else { continue };
            let users = usize::try_from(edge).map_or(&[][..], |e| edge_to_face.group(e));
            if is_boundary(face, edge, users) {
                at_boundary(c, edge);
                continue;
            }
            for f in users.iter().filter_map(|&f| usize::try_from(f).ok()) {
                if let Some(g @ 0) = groups.get_mut(f) {
                    *g = group;
                    faces.push(f);
                }
            }
        }
    }
    faces
}

/// `face_is_island_boundary_smooth`: whether smooth shading stops at an edge.
fn smooth_boundary<'a>(mesh: &'a Mesh<'_>) -> impl Fn(usize, i32, &[i32]) -> bool + 'a {
    move |face, edge, users| {
        let sharp = mesh.sharp_edges.as_ref().zip(usize::try_from(edge).ok());
        if mesh.is_sharp(face) || sharp.is_some_and(|(s, e)| s.get(e) == Some(&true)) {
            return true;
        }
        let &[a, b] = users else { return true };
        let other = if usize::try_from(a) == Ok(face) { b } else { a };
        usize::try_from(other).is_ok_and(|f| mesh.is_sharp(f))
    }
}

/// `BKE_mesh_calc_smoothgroups`: numbers the faces that are shaded smoothly together, from 1 on, and says
/// how many numbers there are.
#[must_use]
pub fn calc_smoothgroups(mesh: &Mesh<'_>) -> (Vec<i32>, i32) {
    let (groups, count, _) = face_islands(mesh, &mesh.edge_to_face_map(), smooth_boundary(mesh));
    (groups, count)
}

/// `BKE_mesh_calc_smoothgroups_bitflags`: like it, but each number has one bit set, and only groups that
/// touch (with `use_boundary_vertices` also at a vertex) have different ones. 0 is for faces for
/// which no bit was left.
#[must_use]
pub fn calc_smoothgroups_bitflags(mesh: &Mesh<'_>, use_boundary_vertices: bool) -> (Vec<i32>, i32) {
    /// Neither number has one bit, so they can't be a group's.
    const TEMP: i32 = 3;
    const OVERFLOWED: i32 = 5;
    let mut groups = vec![0; mesh.faces_num()];
    if groups.is_empty() {
        return (groups, 0);
    }
    let edge_to_face = mesh.edge_to_face_map();
    let vert_to_face = if use_boundary_vertices { mesh.vert_to_face_map() } else { ElemMap::default() };
    let is_boundary = smooth_boundary(mesh);
    let (mut tot_group, mut overflow) = (0, false);
    for first in 0..groups.len() {
        if groups.get(first) != Some(&0) {
            continue;
        }
        let mut rim = Vec::new();
        let island = for_each_in_island(mesh, &edge_to_face, &mut groups, first, TEMP, &is_boundary, |c, edge| {
            rim.push((c, edge));
        });
        // `face_edge_loop_islands_calc_bitflags_exclude_at_boundary`.
        let mut taken = 0;
        for (c, edge) in rim {
            let by_edge = usize::try_from(edge).map_or(&[][..], |e| edge_to_face.group(e));
            let vert = mesh.corner_verts.get(c).filter(|_| use_boundary_vertices);
            let by_vert = vert.and_then(|&v| usize::try_from(v).ok()).map_or(&[][..], |v| vert_to_face.group(v));
            for f in by_edge.iter().chain(by_vert).filter_map(|&f| usize::try_from(f).ok()) {
                match groups.get(f) {
                    None | Some(&(0 | TEMP | OVERFLOWED)) => {}
                    Some(&bit) => taken |= bit,
                }
            }
        }
        let bit = (!taken).trailing_zeros();
        overflow |= bit > 31;
        tot_group = tot_group.max(bit.min(32) as i32);
        let group = if bit > 31 { OVERFLOWED } else { 1 << bit };
        for f in island {
            if let Some(g) = groups.get_mut(f) {
                *g = group;
            }
        }
    }
    for g in groups.iter_mut().filter(|g| **g == OVERFLOWED) {
        *g = 0;
    }
    (groups, tot_group + 1 + i32::from(overflow))
}

/// One island of a [`MeshIslandStore`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MeshIsland {
    pub faces: Vec<i32>,
    /// The seams that both sides of belong to it.
    pub innercut_edges: Vec<i32>,
}

/// `MeshIslandStore`: the islands of a mesh, and the one each corner is in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MeshIslandStore {
    pub corner_islands: Vec<i32>,
    pub islands: Vec<MeshIsland>,
}

/// `BKE_mesh_calc_islands_loop_face_edgeseam`: the pieces the seams cut the surface into.
#[must_use]
pub fn calc_islands_by_seams(mesh: &Mesh<'_>, uv_seams: &[bool]) -> MeshIslandStore {
    let edge_to_face = mesh.edge_to_face_map();
    let is_seam = |_: usize, edge: i32, _: &[i32]| usize::try_from(edge).is_ok_and(|e| uv_seams.get(e) == Some(&true));
    let (groups, count, seams) = face_islands(mesh, &edge_to_face, is_seam);
    let mut store = MeshIslandStore {
        corner_islands: vec![0; mesh.corners_num()],
        islands: vec![MeshIsland::default(); usize::try_from(count).unwrap_or(0)],
    };
    // How often each island has met a seam, only as far as 2: the last island that met it, and the count.
    let mut met = vec![(-1, 0_u8); mesh.edges.len()];
    let mut by_island: Vec<(i32, usize)> = groups.iter().enumerate().map(|(f, &g)| (g - 1, f)).collect();
    by_island.sort_by_key(|&(i, _)| i);
    for (i, face) in by_island {
        let Some(island) = usize::try_from(i).ok().and_then(|i| store.islands.get_mut(i)) else { continue };
        island.faces.push(face as i32);
        for c in mesh.face(face) {
            if let Some(at) = store.corner_islands.get_mut(c) {
                *at = i;
            }
            let Some(&edge) = mesh.corner_edges.get(c) else { continue };
            let Some(e) = usize::try_from(edge).ok().filter(|&e| seams.get(e)) else { continue };
            if let Some((last, count)) = met.get_mut(e) {
                if *last != i {
                    (*last, *count) = (i, 0);
                }
                *count = count.saturating_add(1);
                if *count == 2 {
                    island.innercut_edges.push(edge);
                }
            }
        }
    }
    store
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::mesh_of;
    use crate::mesh_calc_edges::calc_edges;

    /// A grid of `n` by `n` quads.
    fn grid(n: i32) -> Mesh<'static> {
        let w = n + 1;
        let p = (0..w * w).map(|i| [(i % w) as f32, (i / w) as f32, 0.0]).collect();
        let faces: Vec<Vec<i32>> = (0..n * n)
            .map(|f| {
                let v = f / n * w + f % n;
                vec![v, v + 1, v + w + 1, v + w]
            })
            .collect();
        let mut m = mesh_of(p, &faces);
        let e = calc_edges(OffsetIndices::new(&m.face_offsets), &m.corner_verts, &[], true);
        (m.edges, m.corner_edges) = (e.edges.into(), e.corner_edges.into());
        m
    }

    #[test]
    fn maps_go_both_ways() {
        let m = grid(3);
        let (faces, corners, edges) = (m.vert_to_face_map(), m.vert_to_corner_map(), m.vert_to_edge_map());
        assert_eq!((faces.group(0), faces.group(5)), (&[0][..], &[0, 1, 3, 4][..]));
        for v in 0..16 {
            assert!(corners.group(v).iter().all(|&c| m.corner_verts[c as usize] == v as i32));
            assert!(edges.group(v).iter().all(|&e| m.edges[e as usize].contains(&(v as i32))));
        }
        let by_edge = m.edge_to_face_map();
        assert_eq!((0..24).map(|e| by_edge.group(e).len()).sum::<usize>(), 36);
        assert_eq!(origindex_map(&[2, 0, -1, 2], 3).indices, [1, 0, 3]);
        assert_eq!(m.vert_to_corner_tri_map(&[[0, 1, 2], [0, 2, 3]]).group(0), [0, 1]);
    }

    #[test]
    fn smooth_groups_stop_at_sharp_edges() {
        let mut m = grid(2);
        assert_eq!(calc_smoothgroups(&m), (vec![1; 4], 1));
        // Cut the left half from the right one.
        let cut = |m: &Mesh<'_>| {
            let across = |&[a, b]: &[i32; 2]| a % 3 == 1 && b % 3 == 1;
            m.edges.iter().map(across).collect::<Vec<bool>>()
        };
        m.sharp_edges = Some(cut(&m));
        assert_eq!(calc_smoothgroups(&m), (vec![1, 2, 1, 2], 2));
        assert_eq!(calc_smoothgroups_bitflags(&m, false), (vec![1, 2, 1, 2], 2));
        // All flat: every face alone, and in corners they touch too.
        m.sharp_faces = Some(vec![true; 4]);
        assert_eq!(calc_smoothgroups(&m).1, 4);
        assert_eq!(calc_smoothgroups_bitflags(&m, false), (vec![1, 2, 2, 1], 2));
        assert_eq!(calc_smoothgroups_bitflags(&m, true), (vec![1, 2, 4, 8], 4));
        // The seam parts two islands; one that doesn't go through is within one.
        let islands = calc_islands_by_seams(&m, &cut(&m));
        assert_eq!(islands.islands.iter().map(|i| i.faces.clone()).collect::<Vec<_>>(), [[0, 2], [1, 3]]);
        assert!(islands.islands.iter().all(|i| i.innercut_edges.is_empty()));
        let mut half = cut(&m);
        let first = half.iter().position(|&s| s).unwrap();
        half[first + 1..].fill(false);
        let islands = calc_islands_by_seams(&m, &half);
        assert_eq!((islands.islands.len(), &islands.islands[0].innercut_edges), (1, &vec![first as i32]));
    }

    #[test]
    fn corners_are_sorted_by_their_uv() {
        let m = grid(2);
        // Every face on its own, but the first two joined.
        let mut uv: Vec<[f32; 2]> = m.corner_verts.iter().map(|&v| [(v % 3) as f32, (v / 3) as f32]).collect();
        uv[8..].iter_mut().for_each(|uv| uv[0] += 10.0);
        uv[12..].iter_mut().for_each(|uv| uv[1] += 10.0);
        let map = UvVertMap::new(&m, &uv, [0.01; 2], false).unwrap();
        let at: Vec<(u32, u16, bool)> =
            map.vert(4).iter().map(|c| (c.face_index, c.loop_of_face_index, c.separate)).collect();
        assert_eq!(at, [(0, 2, true), (1, 3, false), (2, 1, true), (3, 0, true)]);
        assert!(UvVertMap::new(&mesh_of(Vec::new(), &[]), &[], [0.0; 2], true).is_none());
    }
}
