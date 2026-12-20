// SPDX-FileCopyrightText: 2020 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/geometry/intern/mesh_merge_verts.cc and blenkernel/intern/mesh_validate.cc (v5.3.1).

//! Merging vertices of a mesh; what collapses or becomes double goes, and faces that touch themselves are split.

use crate::attribute_math::{Groups, gather_runs, mix_groups};
use crate::deform::{deform_verts, mix_deform_verts};
use crate::mesh_build::{at, gather_layers_runs, has_data, layers_mut, new_for_eval};
use crate::runs::{GRAIN, Runs, filter_map, group_by};
use blenkernel::attribute_storage::{AttrData, AttrDomain, AttrValues, Attribute};
use blenlib::kdtree_new::{KDTreeNew, Query};
use blenlib::math_vector::{len_squared_v3, madd_v3_fl, sub_v3};
use bmesh::array::Array;
use bmesh::bmesh_mesh_convert::MeshData;
use bmesh::customdata::{CdType, CustomDataLayer, LayerData};
use rayon::prelude::*;
use std::collections::BTreeSet;
use std::ops::Range;

/// What an edge is merged into when it collapses.
const COLLAPSED: i32 = -1;

/// Faces a thread takes at a time.
const FACES: usize = 1024;

fn to_i32(i: usize) -> i32 {
    i32::try_from(i).unwrap_or(-1)
}

/// The numbers from 0 on.
fn numbers(len: usize) -> Vec<i32> {
    let len = i32::try_from(len).unwrap_or(i32::MAX);
    (0..len).into_par_iter().with_min_len(GRAIN).collect()
}

/// Those that don't stay, in order.
fn find_gone(target: &[i32]) -> Vec<i32> {
    filter_map(target.len(), |i| Some(to_i32(i)).filter(|i| target.get(at(*i)) != Some(i)))
}

/// Whether sorting so many elements is quicker than going through all groups they could be in.
fn are_few(elements: usize, groups: usize) -> bool {
    elements < groups / 16
}

/// The elements that stay, and where each old one went.
struct Survivors {
    dst_to_src: Runs,
    src_to_dst: Vec<i32>,
    mixed: Groups,
}

/// `merge_survivors`, `merge_src_to_dst_map` and `merge_propagation_map`.
fn survivors(target: &[i32], gone: &[i32], do_mix: bool) -> Survivors {
    // Each that stays moves up by the number of those gone before it.
    let mut src_to_dst = vec![0; target.len()];
    src_to_dst.par_chunks_mut(GRAIN).enumerate().for_each(|(chunk, out)| {
        let (mut start, end) = (chunk * GRAIN, chunk * GRAIN + out.len());
        let before = gone.partition_point(|&g| at(g) < start);
        let here = gone.iter().skip(before).map(|&g| at(g)).take_while(|&g| g < end);
        let mut rest = out;
        for (shift, gone) in (before..).zip(here.chain([end])) {
            let Some((stay, after)) = std::mem::take(&mut rest).split_at_mut_checked(gone - start) else { return };
            stay.iter_mut().zip(to_i32(start - shift)..).for_each(|(dst, i)| *dst = i);
            rest = after.get_mut(1..).unwrap_or_default();
            start = gone + 1;
        }
    });
    let merged = |&i: &i32| {
        let to = target.get(at(i)).copied().filter(|&t| t != COLLAPSED)?;
        Some((src_to_dst.get(at(to)).copied().unwrap_or(0), i))
    };
    let mut merged: Vec<(i32, i32)> = filter_map(gone.len(), |n| gone.get(n).and_then(merged));
    for &(dst, i) in &merged {
        if let Some(d) = src_to_dst.get_mut(at(i)) {
            *d = dst;
        }
    }
    let mut mixed = Groups::new();
    if do_mix {
        let stay_num = target.len() - gone.len();
        mixed.indices.reserve_exact(merged.len() + merged.len().min(stay_num));
        // Each group starts with the target.
        let mut add = |group: &mut dyn Iterator<Item = (i32, i32)>| {
            let mut group = group.peekable();
            let Some(&(dst, first)) = group.peek() else { return };
            mixed.indices.extend(target.get(at(first)).map(|&t| at(t)));
            mixed.indices.extend(group.map(|g| at(g.1)));
            mixed.close(at(dst));
        };
        if are_few(merged.len(), stay_num) {
            merged.sort_unstable();
            merged.chunk_by(|a, b| a.0 == b.0).for_each(|group| add(&mut group.iter().copied()));
        } else {
            let (starts, elements) = group_by(merged.iter().map(|m| m.0), stay_num);
            for group in starts.windows(2) {
                let &[start, end] = group else { continue };
                let group = elements.get(start as usize..end as usize).unwrap_or(&[]);
                add(&mut group.iter().filter_map(|&n| merged.get(n as usize)).copied());
            }
        }
    }
    Survivors { dst_to_src: Runs::without(target.len(), gone), src_to_dst, mixed }
}

/// `copy_and_mix_attributes`.
fn copy_and_mix(src: &MeshData, dst: &mut MeshData, domain: AttrDomain, from: &Runs, mixed: &Groups, skip: &[String]) {
    for attr in src.attributes.iter().filter(|a| a.domain == domain && !skip.contains(&a.name)) {
        let data = match &attr.data {
            AttrData::Single(v) => AttrData::Single(v.clone()),
            AttrData::Array(v) => {
                let mut values = gather_runs(v, from);
                mix_groups(v, mixed, &mut values);
                AttrData::Array(values)
            }
        };
        dst.attributes.add(Attribute { name: attr.name.clone(), domain, data });
    }
}

/// `find_affected_verts`: those that are merged or that others are merged into.
fn affected_verts(target: &[i32], gone: &[i32]) -> Vec<bool> {
    let mut affected = vec![false; target.len()];
    for &v in gone {
        for v in [Some(v), target.get(at(v)).copied()].into_iter().flatten() {
            if let Some(a) = affected.get_mut(at(v)) {
                *a = true;
            }
        }
    }
    affected
}

/// `find_collapsed_and_weld_edges` and `find_duplicate_edges`: for each edge the one it is merged into, and
/// whether any edge at a merged vertex is left.
fn merge_edges(mesh: &MeshData, vert_target: &[i32], affected: &[bool]) -> (Vec<i32>, bool) {
    /// Edges a thread takes at a time.
    const EDGES: usize = 4096;
    let is_affected = |v: i32| affected.get(at(v)) == Some(&true);
    let of = |v: i32| vert_target.get(at(v)).copied().unwrap_or(v);
    let edge = |i: usize| {
        let &[a, b] = mesh.edges.get(i)?;
        (is_affected(a) || is_affected(b)).then(|| {
            let (a, b) = (of(a), of(b));
            (a.min(b), a.max(b), to_i32(i))
        })
    };
    let mut edges: Vec<(i32, i32, i32)> = filter_map(mesh.edges.len(), edge);
    let mut target = numbers(mesh.edges.len());
    // What changes among edges that are sorted, and whether any are left.
    let compare = |edges: &[(i32, i32, i32)], changes: &mut Vec<(i32, i32)>| {
        let mut are_left = false;
        for same in edges.chunk_by(|a, b| (a.0, a.1) == (b.0, b.1)) {
            let Some((&(low, high, first), rest)) = same.split_first() else { continue };
            if high == low {
                changes.extend(same.iter().map(|e| (e.2, COLLAPSED)));
            } else {
                are_left = true;
                changes.extend(rest.iter().map(|e| (e.2, first)));
            }
        }
        are_left
    };
    // Edges between the same two vertices have the same lower one.
    let is_sorted = are_few(edges.len(), vert_target.len());
    let groups = if is_sorted { 0 } else { vert_target.len() };
    let (mut changes, mut are_left) = (Vec::new(), false);
    if is_sorted {
        edges.sort_unstable();
        are_left = compare(&edges, &mut changes);
    }
    let (starts, elements) = group_by(edges.iter().take(if is_sorted { 0 } else { edges.len() }).map(|e| e.0), groups);
    let merge_some = |starts: &[u32]| {
        let (mut changes, mut are_left, mut group) = (Vec::new(), false, Vec::new());
        for ends in starts.windows(2) {
            let &[start, end] = ends else { continue };
            let elements = elements.get(start as usize..end as usize).unwrap_or(&[]);
            group.clear();
            group.extend(elements.iter().filter_map(|&n| edges.get(n as usize)).copied());
            group.sort_unstable();
            are_left |= compare(&group, &mut changes);
        }
        (changes, are_left)
    };
    // Each part goes up to the start of the next.
    let part = |i: usize| starts.get(i * EDGES..((i + 1) * EDGES + 1).min(starts.len())).unwrap_or(&[]);
    let parts = (0..groups.div_ceil(EDGES)).into_par_iter();
    let mut parts: Vec<(Vec<(i32, i32)>, bool)> = parts.map(|i| merge_some(part(i))).collect();
    parts.push((changes, are_left));
    are_left = false;
    for (changes, is_left) in parts {
        are_left |= is_left;
        for (edge, to) in changes {
            if let Some(t) = target.get_mut(at(edge)) {
                *t = to;
            }
        }
    }
    (target, are_left)
}

/// A face with merged vertices, or a part of one.
#[derive(Clone, Copy, Debug, Default)]
struct WeldFace {
    /// The old face.
    src: u32,
    /// Its place in `WeldFaces::corners`, or `WHOLE` if it keeps all its corners.
    start: u32,
    /// How many corners it has, 0 if it goes.
    len: u32,
}

const WHOLE: u32 = u32::MAX;

fn to_u32(i: usize) -> u32 {
    u32::try_from(i).unwrap_or(0)
}

impl WeldFace {
    fn places(&self) -> Range<usize> {
        self.start as usize..(self.start + self.len) as usize
    }
}

/// The faces with merged vertices.
#[derive(Default)]
struct WeldFaces {
    /// What is left of each, in their order.
    kept: Vec<WeldFace>,
    /// The parts that were cut off.
    new: Vec<WeldFace>,
    /// The old corners of all.
    corners: Vec<i32>,
}

/// A face that is being cut: its corners are numbered from 0 on and follow each other as `next` says.
#[derive(Default)]
struct Cutter {
    next: Vec<usize>,
    /// The vertex each corner has in the end, and whether any was merged there.
    verts: Vec<(i32, bool)>,
    /// The face itself and what was cut off: the first and last corner and how many there are.
    parts: Vec<[usize; 3]>,
}

impl Cutter {
    fn vert(&self, corner: usize) -> (i32, bool) {
        self.verts.get(corner).copied().unwrap_or((-1, false))
    }

    fn next(&self, corner: usize) -> usize {
        self.next.get(corner).copied().unwrap_or(0)
    }

    fn link(&mut self, corner: usize, to: usize) {
        if let Some(next) = self.next.get_mut(corner) {
            *next = to;
        }
    }

    fn set_part(&mut self, part: usize, value: [usize; 3]) {
        if let Some(p) = self.parts.get_mut(part) {
            *p = value;
        }
    }

    /// `collapse_weld_face`: leaves out the corners whose edges collapse. Whether a face is left.
    fn collapse(&mut self, collapses: impl Fn(usize) -> bool) -> bool {
        let len = self.next.len();
        let (mut start, mut size) = (0, len);
        let (mut prev, mut changed_start) = (None, false);
        for corner in 0..len {
            if collapses(corner) {
                if size == 3 {
                    return false;
                }
                changed_start |= corner == start;
                size -= 1;
                continue;
            }
            if changed_start {
                start = corner;
                changed_start = false;
            }
            if let Some(prev) = prev {
                self.link(prev, corner);
            }
            prev = Some(corner);
        }
        let Some(end) = prev else { return false };
        self.link(end, start);
        self.parts.push([start, end, size]);
        true
    }

    /// `weld_face_split_recursive`: cuts off a face of its own where a face comes to the same vertex again.
    fn split(&mut self, part: usize) {
        let Some(&[mut start, mut end, mut size]) = self.parts.get(part) else { return };
        if size < 3 {
            return;
        }
        let mut a_prev = end;
        let mut a = start;
        loop {
            let (vert_a, is_affected) = self.vert(a);
            if !is_affected {
                a_prev = a;
                a = self.next(a);
                if a == end {
                    break;
                }
                continue;
            }
            let mut dist_a = 1;
            let mut b_prev = a;
            let mut b = self.next(a);
            loop {
                if vert_a != self.vert(b).0 {
                    dist_a += 1;
                    b_prev = b;
                    b = self.next(b);
                    if b_prev == end {
                        break;
                    }
                    continue;
                }
                let dist_b = size - dist_a;
                if dist_a == 2 && dist_b == 2 {
                    self.set_part(part, [0; 3]);
                    return;
                }
                if dist_a != 1 && dist_b != 1 {
                    self.link(a_prev, b);
                    self.link(b_prev, a);
                    if start == a {
                        start = b;
                    }
                    if dist_a != 2 && dist_b == 2 {
                        start = a;
                        end = b_prev;
                        size = dist_a;
                        break;
                    }
                    if dist_a != 2 {
                        self.parts.push([a, b_prev, dist_a]);
                        self.split(self.parts.len() - 1);
                    }
                    a = b;
                    size = dist_b;
                    dist_a = 1;
                }
                b_prev = b;
                b = self.next(b);
                if b_prev == end {
                    break;
                }
            }
            a_prev = a;
            if a == end {
                break;
            }
            a = self.next(a);
            if a == end {
                break;
            }
        }
        self.set_part(part, [start, end, size]);
    }
}

/// `weld_face_corner_ctx_alloc` and `weld_face_corner_ctx_setup_collapsed_and_split`.
fn cut_faces(mesh: &MeshData, vert_target: &[i32], affected: &[bool], edge_target: &[i32]) -> WeldFaces {
    /// Up to so many corners each is compared with all others.
    const SMALL: usize = 8;
    let is_affected = |v: i32| affected.get(at(v)) == Some(&true);
    let cut_some = |range: Range<usize>| {
        let mut out = WeldFaces::default();
        let mut cutter = Cutter::default();
        for src in range {
            let face = mesh.face(src);
            let verts = mesh.corner_verts.get(face.clone()).unwrap_or(&[]);
            if !verts.iter().any(|&v| is_affected(v)) {
                continue;
            }
            cutter.next.clear();
            cutter.next.extend((1..face.len()).chain([0]));
            cutter.parts.clear();
            cutter.verts.clear();
            cutter.verts.extend(verts.iter().map(|&v| {
                let target = vert_target.get(at(v)).copied().unwrap_or(v);
                (target, is_affected(target))
            }));
            let edges = mesh.corner_edges.get(face.clone()).unwrap_or(&[]);
            let collapses = |e: i32| edge_target.get(at(e)) == Some(&COLLAPSED);
            let (len, verts) = (face.len(), &cutter.verts);
            let is_new = |(i, v): (usize, &(i32, bool))| verts.iter().take(i).all(|other| other.0 != v.0);
            let src = to_u32(src);
            if len <= SMALL && !edges.iter().any(|&e| collapses(e)) && verts.iter().enumerate().all(is_new) {
                out.kept.push(WeldFace { src, start: WHOLE, len: to_u32(len) });
                continue;
            }
            if cutter.collapse(|c| edges.get(c).is_some_and(|&e| collapses(e))) {
                cutter.split(0);
            } else {
                cutter.parts.push([0; 3]);
            }
            for (i, &[first, _, len]) in cutter.parts.iter().enumerate() {
                let part = WeldFace { src, start: to_u32(out.corners.len()), len: to_u32(len) };
                let mut corner = first;
                for _ in 0..len {
                    out.corners.push(to_i32(face.start + corner));
                    corner = cutter.next(corner);
                }
                let parts = if i == 0 { &mut out.kept } else { &mut out.new };
                parts.push(part);
            }
        }
        out
    };
    let faces = mesh.faces_num();
    let chunks = (0..faces.div_ceil(FACES)).into_par_iter();
    let chunks: Vec<WeldFaces> = chunks.map(|c| cut_some(c * FACES..((c + 1) * FACES).min(faces))).collect();
    let mut all = WeldFaces::default();
    for chunk in chunks {
        let shift = to_u32(all.corners.len());
        let moved = |f: WeldFace| WeldFace { start: if f.start == WHOLE { WHOLE } else { f.start + shift }, ..f };
        all.kept.extend(chunk.kept.into_iter().map(moved));
        all.new.extend(chunk.new.into_iter().map(moved));
        all.corners.extend(chunk.corners);
    }
    all
}

impl WeldFaces {
    /// The vertices of a face from the lowest one on, towards the lower one next to it.
    fn verts_in_order(&self, face: &WeldFace, mesh: &MeshData, vert_target: &[i32], verts: &mut Vec<i32>) {
        let vert = |&v: &i32| vert_target.get(at(v)).copied().unwrap_or(-1);
        verts.clear();
        if face.start == WHOLE {
            verts.extend(mesh.corner_verts.get(mesh.face(face.src as usize)).unwrap_or(&[]).iter().map(vert));
        } else {
            let corners = self.corners.get(face.places()).unwrap_or(&[]);
            verts.extend(corners.iter().filter_map(|&c| mesh.corner_verts.get(at(c))).map(vert));
        }
        let first = verts.iter().enumerate().min_by_key(|(_, v)| **v).map_or(0, |(i, _)| i);
        verts.rotate_left(first);
        if let [_, next, .., prev] = verts.as_slice()
            && prev <= next
            && let Some(rest) = verts.get_mut(1..)
        {
            rest.reverse();
        }
    }

    /// `weld_face_find_doubles` and `find_duplicate_faces`: of the faces with the same vertices in the same
    /// order, either way round, all but the first go.
    fn remove_doubles(&mut self, mesh: &MeshData, vert_target: &[i32]) {
        // Those that are the same have the same hash, and few others.
        let hash = |verts: &mut Vec<i32>, (i, face): (usize, &WeldFace)| {
            self.verts_in_order(face, mesh, vert_target, verts);
            let mix = |hash: u64, &v: &i32| {
                let x = (hash ^ u64::from(v.cast_unsigned())).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                x ^ (x >> 29)
            };
            (verts.iter().fold(u64::from(face.len), mix), i)
        };
        let faces = self.kept.par_iter().chain(&self.new).with_min_len(FACES).enumerate();
        let mut hashes: Vec<(u64, usize)> = faces.filter(|(_, f)| f.len > 0).map_init(Vec::new, hash).collect();
        hashes.par_sort_unstable();
        let kept = self.kept.len();
        let face_at = |i: usize| if i < kept { self.kept.get(i) } else { self.new.get(i - kept) };
        let mut doubles = Vec::new();
        for group in hashes.chunk_by(|a, b| a.0 == b.0).filter(|g| g.len() > 1) {
            let mut seen: BTreeSet<Vec<i32>> = BTreeSet::new();
            for &(_, i) in group {
                let mut verts = Vec::new();
                if let Some(face) = face_at(i) {
                    self.verts_in_order(face, mesh, vert_target, &mut verts);
                }
                if !seen.insert(verts) {
                    doubles.push(i);
                }
            }
        }
        for i in doubles {
            let face = if i < kept { self.kept.get_mut(i) } else { self.new.get_mut(i - kept) };
            if let Some(face) = face {
                face.len = 0;
            }
        }
    }
}

/// New faces next to each other whose corners are all equally far from the old ones'.
#[derive(Clone, Copy, Debug)]
struct OffsetRun {
    start: usize,
    old: usize,
    shift: i32,
}

/// Where each of the faces that stay starts.
fn new_offsets(old: &[i32], runs: &[OffsetRun], faces_num: usize) -> Vec<i32> {
    let mut offsets = vec![0; faces_num];
    offsets.par_chunks_mut(GRAIN).enumerate().for_each(|(chunk, out)| {
        let start = chunk * GRAIN;
        let end = start + out.len();
        let first = runs.partition_point(|r| r.start <= start).saturating_sub(1);
        let mut rest = out;
        let mut here = runs.iter().skip(first).take_while(|r| r.start < end).peekable();
        while let Some(run) = here.next() {
            let from = run.start.max(start);
            let to = here.peek().map_or(end, |r| r.start);
            let Some((out, after)) = std::mem::take(&mut rest).split_at_mut_checked(to - from) else { return };
            rest = after;
            let old = old.get(run.old + (from - run.start)..).unwrap_or(&[]);
            out.iter_mut().zip(old).for_each(|(o, &x)| *o = x + run.shift);
        }
    });
    offsets
}

/// `create_merged_mesh` (`mesh_merge_verts`): merges each vertex into the one `vert_target` names, itself
/// if it stays. With `do_mix_data` what is merged is averaged, otherwise the target keeps its values.
#[must_use]
pub fn mesh_merge_verts(mesh: &MeshData, vert_target: &[i32], do_mix_data: bool) -> MeshData {
    let gone = find_gone(vert_target);
    let affected = affected_verts(vert_target, &gone);
    let (edge_target, are_left) = merge_edges(mesh, vert_target, &affected);
    let mut weld = cut_faces(mesh, vert_target, &affected, &edge_target);
    if are_left {
        weld.remove_doubles(mesh, vert_target);
    } else {
        weld.kept.iter_mut().for_each(|f| f.len = 0);
        weld.new.clear();
    }
    weld.new.retain(|f| f.len > 0);

    let mut result = new_for_eval(mesh);
    let verts = survivors(vert_target, &gone, do_mix_data);
    result.positions = verts.dst_to_src.collect(&mesh.positions, [0.0; 3], |co| co);
    if !verts.mixed.is_empty() {
        let mut positions = AttrValues::Float3(std::mem::take(&mut result.positions).into());
        mix_groups(&AttrValues::Float3(mesh.positions.as_slice().into()), &verts.mixed, &mut positions);
        if let AttrValues::Float3(p) = positions {
            result.positions = p.into_owned();
        }
    }
    copy_and_mix(mesh, &mut result, AttrDomain::Point, &verts.dst_to_src, &verts.mixed, &mesh.vertex_group_names);
    if let Some(src) = deform_verts(mesh) {
        let from = verts.dst_to_src.to_indices();
        let mut groups: Vec<_> = from.iter().map(|&i| src.get(i).cloned().unwrap_or_default()).collect();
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

    let mix_edges = do_mix_data && has_data(mesh, AttrDomain::Edge);
    let edges = survivors(&edge_target, &find_gone(&edge_target), mix_edges);
    copy_and_mix(mesh, &mut result, AttrDomain::Edge, &edges.dst_to_src, &edges.mixed, &[]);
    // What was merged leads to the same new element as what it was merged into.
    let new_vert = |v: i32| verts.src_to_dst.get(at(v)).copied().unwrap_or(0);
    let new_edge = |e: i32| edges.src_to_dst.get(at(e)).copied().unwrap_or(0);
    result.edges = edges.dst_to_src.collect(&mesh.edges, [0; 2], |e: [i32; 2]| e.map(new_vert));

    // The faces that stay, then the parts that were cut off.
    let old_start = |f: usize| mesh.face_offsets.get(f).map_or(0, |&o| at(o));
    let mut faces = Runs::default();
    let mut corners = Runs::with_list(std::mem::take(&mut weld.corners));
    let mut offsets: Vec<OffsetRun> = Vec::new();
    let mut listed: Vec<(WeldFace, usize)> = Vec::new();
    let mut next = 0;
    let end = WeldFace { src: to_u32(mesh.faces_num()), ..WeldFace::default() };
    for weld_face in weld.kept.iter().chain([&end]) {
        let src = weld_face.src as usize;
        for (old, part) in [(next..src, None), (src..src + 1, Some(weld_face))] {
            if old.is_empty() || part.is_some_and(|p| p.len == 0) {
                continue;
            }
            let old_corners = old_start(old.start)..old_start(old.end);
            let shift = to_i32(corners.len()).wrapping_sub(to_i32(old_corners.start));
            let run = OffsetRun { start: faces.len(), old: old.start, shift };
            let goes_on = |r: &OffsetRun| r.shift == shift && r.old + (run.start - r.start) == run.old;
            if !offsets.last().is_some_and(goes_on) {
                offsets.push(run);
            }
            faces.push_old(old);
            match part {
                Some(part) if part.start != WHOLE => {
                    listed.push((*part, corners.len()));
                    corners.push_listed(part.places());
                }
                _ => corners.push_old(old_corners),
            }
        }
        next = src + 1;
    }
    if !faces.is_empty() || !weld.new.is_empty() {
        result.face_offsets = new_offsets(&mesh.face_offsets, &offsets, faces.len());
        result.face_offsets.push(to_i32(corners.len()));
    }
    for part in &weld.new {
        listed.push((*part, corners.len()));
        corners.push_listed(part.places());
        result.face_offsets.push(to_i32(corners.len()));
    }
    result.corner_verts = corners.collect(&mesh.corner_verts, 0, new_vert);
    result.corner_edges = corners.collect(&mesh.corner_edges, 0, new_edge);

    // `foreach_corner_in_group`: the corners whose vertices became one are one, too. Faces that kept all
    // their corners have none.
    let mut corners_mixed = Groups::new();
    if has_data(mesh, AttrDomain::Corner) {
        let vert = |c: usize| mesh.corner_verts.get(c).and_then(|&v| vert_target.get(at(v))).copied();
        for (part, start) in &listed {
            for (corner, new) in corners.list.get_mut(part.places()).into_iter().flatten().zip(*start..) {
                let target = vert(at(*corner));
                if target.and_then(|t| affected.get(at(t))) != Some(&true) {
                    continue;
                }
                let first = corners_mixed.indices.len();
                corners_mixed.indices.extend(mesh.face(part.src as usize).filter(|&c| vert(c) == target));
                if let Some(&c) = corners_mixed.indices.get(first) {
                    *corner = to_i32(c);
                }
                if corners_mixed.indices.len() > first + 1 {
                    corners_mixed.close(new);
                } else {
                    corners_mixed.indices.truncate(first);
                }
            }
        }
    }

    // New faces get default values.
    faces.push_new(weld.new.len());
    copy_and_mix(mesh, &mut result, AttrDomain::Face, &faces, &Groups::new(), &[]);
    copy_and_mix(mesh, &mut result, AttrDomain::Corner, &corners, &corners_mixed, &[]);
    gather_layers_runs(mesh, &mut result, AttrDomain::Corner, &corners);
    layers_mut(&mut result, AttrDomain::Corner)
        .layers
        .retain(|l| matches!(l.kind(), CdType::MDisps | CdType::GridPaintMask));
    result
}

/// The points around one, up to a number of them.
struct Near<'a> {
    own: i32,
    distance_sq: f32,
    found: &'a mut Vec<i32>,
    /// How long `found` may get.
    room: usize,
    is_full: bool,
}

impl Query for Near<'_> {
    const INCLUSIVE: bool = true;

    #[inline]
    fn add_point(&mut self, _distance_sq: f32, index: i32) -> bool {
        if index != self.own {
            self.is_full = self.found.len() == self.room;
            if !self.is_full {
                self.found.push(index);
            }
        }
        !self.is_full
    }

    #[inline]
    fn max_distance_sq(&self) -> f32 {
        self.distance_sq
    }
}

/// For some points where the list of those near each ends and whether it lacks some, and the lists.
type Looked = (Vec<(usize, bool)>, Vec<i32>);

/// `kdtree::calc_duplicates` with all threads looking for what is near; the points still claim those around
/// them one after another, so nothing else changes.
fn merge_targets(
    tree: &KDTreeNew<'_, 3>,
    positions: &[[f32; 3]],
    order: &[i32],
    distance: f32,
    target: &mut [i32],
) -> usize {
    /// Points looked at before they claim others, and how many a thread takes at a time.
    const BLOCK: usize = 1 << 16;
    const POINTS: usize = 1024;
    /// Where more are near they are looked for again when it is the point's turn, if it still is one by then.
    const NEAR_MAX: usize = 16;
    if rayon::current_num_threads() == 1 {
        return tree.calc_duplicates(distance, order, target);
    }
    let is_taken = |target: &[i32], i: i32| target.get(at(i)).is_none_or(|&t| t != -1 && t != i);
    let mut found = 0;
    for block in order.chunks(BLOCK) {
        let before: &[i32] = target;
        let look = |points: &[i32]| {
            let (mut ends, mut near) = (Vec::with_capacity(points.len()), Vec::new());
            for &own in points {
                let mut is_full = false;
                if let Some(co) = positions.get(at(own)).filter(|_| !is_taken(before, own)) {
                    let room = near.len() + NEAR_MAX;
                    let mut query =
                        Near { own, distance_sq: distance * distance, found: &mut near, room, is_full: false };
                    tree.search(&mut query, co);
                    is_full = query.is_full;
                }
                ends.push((near.len(), is_full));
            }
            (ends, near)
        };
        let looked: Vec<Looked> = block.par_chunks(POINTS).map(look).collect();
        for (points, (ends, near)) in block.chunks(POINTS).zip(&looked) {
            let mut start = 0;
            for (&own, &(end, is_full)) in points.iter().zip(ends) {
                let others = near.get(start..end).unwrap_or(&[]);
                start = end;
                if is_taken(target, own) {
                    continue;
                }
                if is_full {
                    found += tree.calc_duplicates(distance, &[own], target);
                    continue;
                }
                let found_before = found;
                for &other in others {
                    if let Some(t) = target.get_mut(at(other)).filter(|t| **t == -1) {
                        *t = own;
                        found += 1;
                    }
                }
                if let Some(t) = target.get_mut(at(own)).filter(|_| found != found_before) {
                    *t = own;
                }
            }
        }
    }
    found
}

/// `mesh_merge_by_distance_all`: merges vertices that are near each other; `None` if there are none.
#[must_use]
pub fn mesh_merge_by_distance_all(mesh: &MeshData, selection: Option<&Array<bool>>, distance: f32) -> Option<MeshData> {
    let mut order = numbers(mesh.positions.len());
    let tree = if let Some(s) = selection {
        order.retain(|&i| s.at(at(i)) == Some(&true));
        KDTreeNew::of(&mesh.positions, &order)
    } else {
        KDTreeNew::new(&mesh.positions)
    };
    let mut target = vec![-1; mesh.positions.len()];
    if merge_targets(&tree, &mesh.positions, &order, distance, &mut target) == 0 {
        return None;
    }
    for (t, i) in target.iter_mut().zip(0..) {
        if *t == -1 {
            *t = i;
        }
    }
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
    let target: Vec<i32> = (0..target.len()).map(|v| to_i32(root(&target, v))).collect();
    Some(mesh_merge_verts(mesh, &target, true))
}
