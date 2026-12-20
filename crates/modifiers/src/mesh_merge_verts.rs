// SPDX-FileCopyrightText: 2020 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/geometry/intern/mesh_merge_verts.cc and blenkernel/intern/mesh_validate.cc (v5.3.1).

//! Merging vertices of a mesh; what collapses or becomes double goes, and faces that touch themselves are split.

use crate::attribute_math::{Groups, gather, mix_groups};
use crate::deform::{deform_verts, mix_deform_verts};
use crate::mesh_build::{at, gather_layers, has_data, layers_mut, new_for_eval};
use blenkernel::attribute_storage::{AttrData, AttrDomain, AttrValues, Attribute};
use blenlib::kdtree::KDTree;
use blenlib::math_vector::{len_squared_v3, madd_v3_fl, sub_v3};
use bmesh::array::Array;
use bmesh::bmesh_mesh_convert::MeshData;
use bmesh::customdata::{CdType, CustomDataLayer, LayerData};
use rayon::prelude::*;
use std::ops::Range;

const NONE: usize = usize::MAX;

/// What becomes of an edge or a face.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Fate {
    #[default]
    Stays,
    Collapsed,
    Duplicate,
}

/// A face with merged vertices, or a part of one.
#[derive(Clone, Copy, Debug, Default)]
struct WeldFace {
    fate: Fate,
    face_src: usize,
    /// Its corners: from the start along `corner_next` to the end.
    corner_start: usize,
    corner_end: usize,
    corners_num: usize,
}

struct WeldMesh<'a> {
    mesh: &'a MeshData,
    /// For each vertex the one it is merged into.
    vert_target: &'a Array<usize>,
    /// Vertices that are merged or that others are merged into.
    affected: Array<bool>,
    /// For each edge the one it is merged into; `NONE` if it collapses.
    edge_target: Array<usize>,
    faces: Array<WeldFace>,
    new_faces_num: usize,
    corner_next: Array<usize>,
    /// For each face its place in `faces`, or `NONE`.
    face_to_weld: Array<usize>,
}

/// The elements that stay, and where each old one went.
struct Survivors {
    dst_to_src: Vec<usize>,
    src_to_dst: Array<usize>,
    mixed: Groups,
}

/// `merge_survivors`, `merge_src_to_dst_map` and `merge_propagation_map`.
fn survivors(target: &Array<usize>, do_mix: bool) -> Survivors {
    let dst_to_src: Vec<usize> = (0..target.len()).filter(|&i| target[i] == i).collect();
    let mut src_to_dst: Array<usize> = Array::new(target.len());
    for (dst, &src) in dst_to_src.iter().enumerate() {
        src_to_dst[src] = dst;
    }
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for i in 0..target.len() {
        if target[i] != i {
            if target[i] == NONE {
                src_to_dst[i] = 0;
            } else {
                src_to_dst[i] = src_to_dst[target[i]];
                if do_mix {
                    merged.push((src_to_dst[i], i));
                }
            }
        }
    }
    merged.sort_unstable();
    let mut mixed = Groups::new();
    for group in merged.chunk_by(|a, b| a.0 == b.0) {
        let Some(&(dst, _)) = group.first() else { continue };
        mixed.indices.extend(dst_to_src.get(dst));
        mixed.indices.extend(group.iter().map(|g| g.1));
        mixed.close(dst);
    }
    Survivors { dst_to_src, src_to_dst, mixed }
}

/// `copy_and_mix_attributes`.
fn copy_and_mix(
    src: &MeshData,
    dst: &mut MeshData,
    domain: AttrDomain,
    from: &[usize],
    mixed: &Groups,
    skip: &[String],
) {
    for attr in src.attributes.iter().filter(|a| a.domain == domain && !skip.contains(&a.name)) {
        let data = match &attr.data {
            AttrData::Single(v) => AttrData::Single(v.clone()),
            AttrData::Array(v) => {
                let mut values = gather(v, from);
                mix_groups(v, mixed, &mut values);
                AttrData::Array(values)
            }
        };
        dst.attributes.add(Attribute { name: attr.name.clone(), domain, data });
    }
}

impl<'a> WeldMesh<'a> {
    fn vert(&self, corner: usize) -> usize {
        self.mesh.corner_verts.get(corner).map_or(NONE, |&v| self.vert_target[at(v)])
    }

    fn edge_of(&self, corner: usize) -> usize {
        self.mesh.corner_edges.get(corner).map_or(NONE, |&e| at(e))
    }

    /// `weld_mesh_context_create`.
    fn new(mesh: &'a MeshData, vert_target: &'a Array<usize>) -> Self {
        // `find_affected_verts`.
        let mut affected = Array::filled(vert_target.len(), false);
        for (v, &target) in vert_target.iter().enumerate() {
            if target != v {
                affected[v] = true;
                affected[target] = true;
            }
        }
        let mut weld = Self {
            mesh,
            vert_target,
            affected,
            edge_target: (0..mesh.edges.len()).collect(),
            faces: Array::default(),
            new_faces_num: 0,
            corner_next: Array::default(),
            face_to_weld: Array::default(),
        };
        let has_edges = weld.find_edges();
        weld.alloc_faces();
        if has_edges {
            weld.collapse_and_split();
            weld.find_double_faces();
        } else {
            for face in weld.faces.iter_mut() {
                face.fate = Fate::Collapsed;
            }
        }
        weld
    }

    /// `find_collapsed_and_weld_edges` and `find_duplicate_edges`. Whether any edge at a merged vertex is
    /// left.
    fn find_edges(&mut self) -> bool {
        let mut edges: Vec<(usize, usize, usize)> = Vec::new();
        for (i, &[a, b]) in self.mesh.edges.iter().enumerate() {
            let (a, b) = (at(a), at(b));
            if !self.affected[a] && !self.affected[b] {
                continue;
            }
            let (a, b) = (self.vert_target[a], self.vert_target[b]);
            if a == b {
                self.edge_target[i] = NONE;
            } else {
                edges.push((a.min(b), a.max(b), i));
            }
        }
        edges.par_sort_unstable();
        let mut left = 0;
        for group in edges.chunk_by(|a, b| (a.0, a.1) == (b.0, b.1)) {
            let Some((first, rest)) = group.split_first() else { continue };
            for edge in rest {
                self.edge_target[edge.2] = first.2;
            }
            left += 1;
        }
        left != 0
    }

    /// `weld_face_corner_ctx_alloc`.
    fn alloc_faces(&mut self) {
        let mesh = self.mesh;
        let affected = &self.affected;
        let is_affected = |&f: &usize| {
            let verts = mesh.corner_verts.get(mesh.face(f)).unwrap_or(&[]);
            verts.iter().any(|&v| affected[at(v)])
        };
        let faces: Vec<usize> = (0..mesh.faces_num()).into_par_iter().with_min_len(1024).filter(is_affected).collect();
        self.corner_next = Array::new(mesh.corner_verts.len());
        self.face_to_weld = Array::filled(mesh.faces_num(), NONE);
        for (i, &f) in faces.iter().enumerate() {
            let face = mesh.face(f);
            for corner in face.clone() {
                self.corner_next[corner] = if corner + 1 == face.end { face.start } else { corner + 1 };
            }
            self.face_to_weld[f] = i;
            self.faces.push(WeldFace {
                fate: Fate::Stays,
                face_src: f,
                corner_start: face.start,
                corner_end: face.end - 1,
                corners_num: face.len(),
            });
        }
    }

    /// `weld_face_corner_ctx_setup_collapsed_and_split`.
    fn collapse_and_split(&mut self) {
        /// Smaller faces can't give several.
        const MIN_SPLIT_FACE_SIZE: usize = 6;
        let n = self.faces.len();
        for i in 0..n {
            let size = self.collapse_face(i);
            if size > 0 && size < MIN_SPLIT_FACE_SIZE {
                self.split_recursive(size, i);
            }
        }
        for i in 0..n {
            let face = self.faces[i];
            if face.fate == Fate::Stays && face.corners_num >= MIN_SPLIT_FACE_SIZE {
                self.split_recursive(face.corners_num, i);
            }
        }
    }

    /// `collapse_weld_face`: leaves out the corners whose edges collapse. How many are left, 0 if the face
    /// goes.
    fn collapse_face(&mut self, i: usize) -> usize {
        let mut face = self.faces[i];
        let mut size = face.corner_end - face.corner_start + 1;
        let mut prev = None;
        let mut changed_start = false;
        for corner in face.corner_start..=face.corner_end {
            if self.edge_target[self.edge_of(corner)] == NONE {
                if size == 3 {
                    self.faces[i].fate = Fate::Collapsed;
                    return 0;
                }
                changed_start |= corner == face.corner_start;
                size -= 1;
                continue;
            }
            if changed_start {
                face.corner_start = corner;
                changed_start = false;
            }
            if let Some(prev) = prev {
                self.corner_next[prev] = corner;
            }
            prev = Some(corner);
        }
        if let Some(prev) = prev {
            self.corner_next[prev] = face.corner_start;
            face.corner_end = prev;
        }
        face.corners_num = size;
        self.faces[i] = face;
        size
    }

    /// `weld_face_split_recursive`: cuts off a face of its own where a face comes to the same vertex again.
    fn split_recursive(&mut self, mut size: usize, i: usize) {
        if size < 3 {
            return;
        }
        let mut corner_end = self.faces[i].corner_end;
        let mut a_prev = corner_end;
        let mut a = self.faces[i].corner_start;
        loop {
            let vert_a = self.vert(a);
            if !self.affected[vert_a] {
                a_prev = a;
                a = self.corner_next[a];
                if a == corner_end {
                    break;
                }
                continue;
            }
            let mut dist_a = 1;
            let mut b_prev = a;
            let mut b = self.corner_next[a];
            loop {
                if vert_a != self.vert(b) {
                    dist_a += 1;
                    b_prev = b;
                    b = self.corner_next[b];
                    if b_prev == corner_end {
                        break;
                    }
                    continue;
                }
                let dist_b = size - dist_a;
                if dist_a == 2 && dist_b == 2 {
                    self.faces[i].fate = Fate::Collapsed;
                    return;
                }
                if dist_a != 1 && dist_b != 1 {
                    self.corner_next[a_prev] = b;
                    self.corner_next[b_prev] = a;
                    if self.faces[i].corner_start == a {
                        self.faces[i].corner_start = b;
                    }
                    if dist_a != 2 && dist_b == 2 {
                        corner_end = b_prev;
                        self.faces[i].corner_start = a;
                        self.faces[i].corner_end = corner_end;
                        size = dist_a;
                        break;
                    }
                    if dist_a != 2 {
                        self.new_faces_num += 1;
                        self.faces.push(WeldFace {
                            fate: Fate::Stays,
                            face_src: self.faces[i].face_src,
                            corner_start: a,
                            corner_end: b_prev,
                            corners_num: dist_a,
                        });
                        self.split_recursive(dist_a, self.faces.len() - 1);
                    }
                    a = b;
                    size = dist_b;
                    dist_a = 1;
                }
                b_prev = b;
                b = self.corner_next[b];
                if b_prev == corner_end {
                    break;
                }
            }
            a_prev = a;
            if a == corner_end {
                break;
            }
            a = self.corner_next[a];
            if a == corner_end {
                break;
            }
        }
        self.faces[i].corners_num = size;
    }

    /// `foreach_weld_face_corner`.
    fn corners(&self, face: &WeldFace) -> Vec<usize> {
        let mut corners = Vec::with_capacity(face.corners_num);
        let mut corner = face.corner_start;
        loop {
            corners.push(corner);
            corner = self.corner_next[corner];
            if corner == face.corner_start || corners.len() > self.corner_next.len() {
                return corners;
            }
        }
    }

    /// `weld_face_find_doubles`.
    fn find_double_faces(&mut self) {
        let faces = (0..self.faces.len()).filter(|&i| self.faces[i].fate == Fate::Stays);
        let verts_of = |i: usize| self.corners(&self.faces[i]).into_iter().map(|c| self.vert(c)).collect();
        let mut verts: Vec<(Vec<usize>, usize)> = faces.map(|i| (verts_of(i), i)).collect();
        for i in find_duplicate_faces(&mut verts) {
            self.faces[i].fate = Fate::Duplicate;
        }
    }

    /// `foreach_corner_in_group`: the corners of a face whose vertices became one with this one's.
    fn corner_group(&self, face: &Range<usize>, corner: usize) -> Vec<usize> {
        let vert = self.vert(corner);
        if !self.affected[vert] {
            return vec![corner];
        }
        face.clone().filter(|&c| self.vert(c) == vert).collect()
    }
}

/// `find_duplicate_faces`: of the faces with the same vertices in the same order, either way round, all
/// but the first.
pub fn find_duplicate_faces(faces: &mut [(Vec<usize>, usize)]) -> Vec<usize> {
    faces.par_iter_mut().with_min_len(1024).for_each(|(verts, _)| {
        // From the lowest vertex on, towards the lower one next to it.
        let first = verts.iter().enumerate().min_by_key(|(_, v)| **v).map_or(0, |(i, _)| i);
        verts.rotate_left(first);
        if let [_, next, .., prev] = verts.as_slice()
            && prev <= next
            && let Some(rest) = verts.get_mut(1..)
        {
            rest.reverse();
        }
    });
    faces.par_sort_unstable();
    let groups = faces.chunk_by(|a, b| a.0 == b.0);
    groups.flat_map(|g| g.iter().skip(1).map(|f| f.1)).collect()
}

/// `create_merged_mesh` (`mesh_merge_verts`): merges each vertex into the one `vert_target` names, itself
/// if it stays. With `do_mix_data` what is merged is averaged, otherwise the target keeps its values.
#[must_use]
pub fn mesh_merge_verts(mesh: &MeshData, vert_target: &Array<usize>, do_mix_data: bool) -> MeshData {
    let weld = WeldMesh::new(mesh, vert_target);
    let mut result = new_for_eval(mesh);

    let verts = survivors(vert_target, do_mix_data);
    result.positions =
        verts.dst_to_src.par_iter().map(|&i| mesh.positions.get(i).copied().unwrap_or_default()).collect();
    if !verts.mixed.is_empty() {
        let mut positions = AttrValues::Float3(std::mem::take(&mut result.positions).into());
        mix_groups(&AttrValues::Float3(mesh.positions.as_slice().into()), &verts.mixed, &mut positions);
        if let AttrValues::Float3(p) = positions {
            result.positions = p.into_owned();
        }
    }
    copy_and_mix(mesh, &mut result, AttrDomain::Point, &verts.dst_to_src, &verts.mixed, &mesh.vertex_group_names);
    if let Some(src) = deform_verts(mesh) {
        let mut groups: Vec<_> = verts.dst_to_src.iter().map(|&i| src.get(i).cloned().unwrap_or_default()).collect();
        for (dst, from) in verts.mixed.iter() {
            if let Some(g) = groups.get_mut(dst) {
                *g = mix_deform_verts(src, from.0);
            }
        }
        let layer = mesh.vert_data.layers.iter().find(|l| l.kind() == CdType::DeformVert);
        if let Some(layer) = layer {
            result.vert_data.layers.push(CustomDataLayer { data: LayerData::DeformVert(groups), ..layer.clone() });
        }
    }

    let edges = survivors(&weld.edge_target, do_mix_data);
    copy_and_mix(mesh, &mut result, AttrDomain::Edge, &edges.dst_to_src, &edges.mixed, &[]);
    let to_i32 = |i: usize| i32::try_from(i).unwrap_or(-1);
    let new_edge = |&i: &usize| {
        let [a, b] = mesh.edges.get(i).copied().unwrap_or_default();
        [to_i32(verts.src_to_dst[at(a)]), to_i32(verts.src_to_dst[at(b)])]
    };
    result.edges = edges.dst_to_src.par_iter().map(new_edge).collect();

    // The faces that stay, then the parts that were cut off.
    let stays = |i: usize| i == NONE || weld.faces[i].fate == Fate::Stays;
    let kept: Vec<usize> = (0..mesh.faces_num()).filter(|&f| stays(weld.face_to_weld[f])).collect();
    let first_new = weld.faces.len() - weld.new_faces_num;
    let new: Vec<usize> = (first_new..weld.faces.len()).filter(|&i| stays(i)).collect();

    // Each new face: the old one and its place among the merged ones.
    let whole = kept.iter().map(|&f| (f, weld.face_to_weld[f]));
    let parts: Vec<(usize, usize)> = whole.chain(new.iter().map(|&i| (weld.faces[i].face_src, i))).collect();
    if !parts.is_empty() {
        let size = |&(f, i): &(usize, usize)| if i == NONE { mesh.face(f).len() } else { weld.faces[i].corners_num };
        let mut offset = 0;
        result.face_offsets = std::iter::once(0)
            .chain(parts.iter().map(|part| {
                offset += to_i32(size(part));
                offset
            }))
            .collect();
    }
    // The old corner of each new one.
    let corners_of = |&(f, i): &(usize, usize)| {
        let (same, merged) = if i == NONE { (mesh.face(f), Vec::new()) } else { (0..0, weld.corners(&weld.faces[i])) };
        same.chain(merged)
    };
    let mut corners: Vec<usize> = parts.par_iter().with_min_len(1024).flat_map_iter(corners_of).collect();
    // What was merged leads to the same new element as what it was merged into.
    let new_vert = |&c: &usize| to_i32(verts.src_to_dst[mesh.corner_verts.get(c).map_or(NONE, |&v| at(v))]);
    result.corner_verts = corners.par_iter().map(new_vert).collect();
    result.corner_edges = corners.par_iter().map(|&c| to_i32(edges.src_to_dst[weld.edge_of(c)])).collect();

    let mut corners_mixed = Groups::new();
    if has_data(mesh, AttrDomain::Corner) {
        for (n, &(f, i)) in parts.iter().enumerate().filter(|(_, part)| part.1 != NONE) {
            let range = result.face(n);
            for (place, corner) in range.clone().zip(corners.get_mut(range).into_iter().flatten()) {
                let group = weld.corner_group(&mesh.face(f), *corner);
                *corner = group.first().copied().unwrap_or(*corner);
                if group.len() > 1 {
                    corners_mixed.indices.extend(group);
                    corners_mixed.close(place);
                }
            }
            debug_assert_eq!(result.face(n).len(), weld.faces[i].corners_num);
        }
    }

    // New faces get default values.
    let faces_src: Vec<usize> = kept.iter().copied().chain(new.iter().map(|_| NONE)).collect();
    copy_and_mix(mesh, &mut result, AttrDomain::Face, &faces_src, &Groups::new(), &[]);
    copy_and_mix(mesh, &mut result, AttrDomain::Corner, &corners, &corners_mixed, &[]);
    gather_layers(mesh, &mut result, AttrDomain::Corner, &corners);
    layers_mut(&mut result, AttrDomain::Corner)
        .layers
        .retain(|l| matches!(l.kind(), CdType::MDisps | CdType::GridPaintMask));
    result
}

/// `mesh_merge_by_distance_all`: merges vertices that are near each other; `None` if there are none.
#[must_use]
pub fn mesh_merge_by_distance_all(mesh: &MeshData, selection: Option<&Array<bool>>, distance: f32) -> Option<MeshData> {
    let mut tree = KDTree::<3>::new(mesh.positions.len());
    let mut target = vec![-1; mesh.positions.len()];
    for (i, &co) in mesh.positions.iter().enumerate() {
        if selection.is_none_or(|s| s[i]) {
            tree.insert(i32::try_from(i).ok()?, co);
        }
    }
    tree.balance();
    if tree.calc_duplicates_fast(distance, true, &mut target) == 0 {
        return None;
    }
    let target = target.into_iter().enumerate().map(|(i, t)| if t == -1 { i } else { at(t) }).collect();
    Some(mesh_merge_verts(mesh, &target, true))
}

/// `mesh_merge_by_distance_connected`: only along edges.
#[must_use]
pub fn mesh_merge_by_distance_connected(
    mesh: &MeshData,
    selection: Option<&Array<bool>>,
    distance: f32,
    only_loose_edges: bool,
) -> Option<MeshData> {
    let mut target: Array<usize> = (0..mesh.positions.len()).collect();
    let mut clusters: Array<([f32; 3], usize)> = mesh.positions.iter().map(|&co| (co, 0)).collect();
    let mut is_loose = Array::filled(mesh.edges.len(), true);
    if only_loose_edges {
        for &e in &mesh.corner_edges {
            is_loose[at(e)] = false;
        }
    }
    let root = |target: &Array<usize>, mut v: usize| {
        while target[v] != v {
            v = target[v];
        }
        v
    };
    let mut removed = 0;
    for (i, &[a, b]) in mesh.edges.iter().enumerate() {
        if !is_loose[i] {
            continue;
        }
        let (a, b) = (root(&target, at(a)), root(&target, at(b)));
        if a == b || selection.is_some_and(|s| !s[a] || !s[b]) {
            continue;
        }
        let (a, b) = (a.min(b), a.max(b));
        let ((co_a, merged_a), (co_b, merged_b)) = (clusters[a], clusters[b]);
        let dir = sub_v3(co_b, co_a);
        if len_squared_v3(dir) <= distance * distance {
            let influence = (merged_b + 1) as f32 / (merged_a + merged_b + 2) as f32;
            clusters[a] = (madd_v3_fl(co_a, dir, influence), merged_a + merged_b + 1);
            target[b] = a;
            removed += 1;
        }
    }
    if removed == 0 {
        return None;
    }
    let target = (0..target.len()).map(|v| root(&target, v)).collect();
    Some(mesh_merge_verts(mesh, &target, true))
}
