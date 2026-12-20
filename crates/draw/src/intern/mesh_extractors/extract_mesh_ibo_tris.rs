// SPDX-FileCopyrightText: 2021 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/mesh_extractors/extract_mesh_ibo_tris.cc and the face
// sorting of draw_cache_extract_mesh_render_data.cc (v5.3.1): triangles sorted by material, so
// that each material is a range of the index buffer.

use super::extract_mesh::MeshRenderData;
use rayon::prelude::*;
use std::ops::Range;

/// The triangles' vertices, and the range of them each material slot draws.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tris {
    pub indices: Vec<u32>,
    pub materials: Vec<Range<u32>>,
}

/// The same without faces that are hidden, for a mesh being edited.
fn extract_visible_tris(mr: &MeshRenderData<'_, '_>, slot_of_face: &dyn Fn(usize) -> usize) -> Tris {
    let mut by_slot: Vec<Vec<u32>> = vec![Vec::new(); mr.materials_num];
    for (f, w) in mr.tri_offsets().windows(2).enumerate() {
        let [a, b] = *w else { continue };
        if mr.hide_poly.get(f).copied().unwrap_or(false) {
            continue;
        }
        if let (Some(slot), Some(tris)) = (by_slot.get_mut(slot_of_face(f)), mr.corner_tris.get(a as usize..b as usize))
        {
            slot.extend(tris.iter().flatten().map(|c| mr.vertex_of_corner(*c)));
        }
    }
    let mut out = Tris::default();
    for slot in by_slot {
        let start = out.indices.len() as u32;
        out.indices.extend(slot);
        out.materials.push(start..out.indices.len() as u32);
    }
    out
}

/// `extract_tris` and `create_material_subranges`.
#[must_use]
pub fn extract_tris(mr: &MeshRenderData<'_, '_>) -> Tris {
    let tris = &mr.corner_tris;
    let slots = mr.materials_num;
    let mat_last = slots - 1;
    let slot_of_face = |f: usize| (mr.mesh.material_index(f).max(0) as usize).min(mat_last);
    let single = slots == 1 || mr.mesh.material_indices.is_none();
    if !mr.hide_poly.is_empty() {
        return extract_visible_tris(mr, &slot_of_face);
    }
    let mut counts = vec![0u32; slots];
    let offsets = if single { Vec::new() } else { mr.tri_offsets() };
    if single {
        if let Some(c) = counts.first_mut() {
            *c = tris.len() as u32;
        }
    } else {
        for (f, w) in offsets.windows(2).enumerate() {
            if let [a, b] = *w
                && let Some(c) = counts.get_mut(slot_of_face(f))
            {
                *c += b - a;
            }
        }
    }
    let mut start = 0;
    let materials: Vec<Range<u32>> = counts
        .iter()
        .map(|c| {
            let r = start * 3..(start + c) * 3;
            start += c;
            r
        })
        .collect();
    let mut indices = vec![0u32; tris.len() * 3];
    let (triples, _) = indices.as_chunks_mut::<3>();
    if single || counts.iter().filter(|c| **c > 0).count() <= 1 {
        let copy = |(dst, tri): (&mut [u32; 3], &[u32; 3])| *dst = tri.map(|c| mr.vertex_of_corner(c));
        if tris.len() < 1 << 14 {
            triples.iter_mut().zip(tris).for_each(copy);
        } else {
            triples.par_iter_mut().with_min_len(4096).zip(tris.par_iter()).for_each(copy);
        }
        return Tris { indices, materials };
    }
    // Faces keep their order within a material.
    let mut next: Vec<u32> = materials.iter().map(|r| r.start / 3).collect();
    for (f, w) in offsets.windows(2).enumerate() {
        let [a, b] = *w else { continue };
        let Some(at) = next.get_mut(slot_of_face(f)) else { continue };
        let n = (b - a) as usize;
        let (src, dst) = (tris.get(a as usize..b as usize), triples.get_mut(*at as usize..*at as usize + n));
        if let (Some(src), Some(dst)) = (src, dst) {
            for (d, s) in dst.iter_mut().zip(src) {
                *d = s.map(|c| mr.vertex_of_corner(c));
            }
        }
        *at += b - a;
    }
    Tris { indices, materials }
}
