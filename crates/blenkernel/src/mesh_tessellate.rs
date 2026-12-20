// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/mesh_tessellate.cc (v5.3.1): splitting faces
// into triangles of corners ("corner tris"), as `corner_tris_calc_with_normals` does: n-gons are
// projected along their face normal (`axis_dominant_v3_to_m3_negate`) and filled with the port
// of `BLI_polyfill_calc` (blenlib::polyfill).

use crate::Mesh;
use crate::mesh_geometry::quad_tris;
use crate::threading::{parallel_blocks, parallel_map};
use blenlib::math_geom::is_quad_flip_first_third;
use blenlib::polyfill::{polyfill_2d, project_to_plane};
use std::ops::Range;

/// Faces handled by one parallel task.
pub const FACE_BLOCK: usize = 4096;

/// Where each face's triangles start; the last entry is the total (`faces_num + 1` entries).
#[must_use]
pub fn tri_offsets(mesh: &Mesh<'_>) -> Vec<u32> {
    // `poly_to_tri_count`: with three corners or more everywhere, two corners of each face before
    // make no triangle.
    let offsets: &[i32] = &mesh.face_offsets;
    let corners = mesh.corners_num();
    let simple = offsets.first() == Some(&0)
        && offsets.last().is_some_and(|&o| usize::try_from(o) == Ok(corners))
        && parallel_map(offsets.len().div_ceil(FACE_BLOCK), 1, |b| {
            let block = offsets.get(b * FACE_BLOCK..).unwrap_or(&[]);
            let pairs = block.iter().zip(block.iter().skip(1)).take(FACE_BLOCK);
            pairs.fold(true, |ok, (a, b)| ok & (b.wrapping_sub(*a) >= 3))
        })
        .iter()
        .all(|&ok| ok);
    if simple {
        return parallel_map(offsets.len(), FACE_BLOCK, |f| {
            offsets.get(f).map_or(0, |&o| o.cast_unsigned()).wrapping_sub(2 * f as u32)
        });
    }
    let mut out = Vec::with_capacity(mesh.faces_num() + 1);
    let mut at = 0u32;
    out.push(0);
    for f in 0..mesh.faces_num() {
        at += mesh.face(f).len().saturating_sub(2) as u32;
        out.push(at);
    }
    out
}

/// Cuts `out` into one slice per block of `FACE_BLOCK` faces, at the given per-face offsets
/// (`offsets(f)` is where face `f`'s items start), so blocks can be filled in parallel.
pub fn split_by_face_blocks<T>(
    mut out: &mut [T],
    faces: usize,
    offsets: impl Fn(usize) -> usize,
) -> Vec<(Range<usize>, &mut [T])> {
    let mut blocks = Vec::with_capacity(faces.div_ceil(FACE_BLOCK));
    let mut f0 = 0;
    while f0 < faces {
        let f1 = (f0 + FACE_BLOCK).min(faces);
        let n = offsets(f1).saturating_sub(offsets(f0)).min(out.len());
        let (head, tail) = std::mem::take(&mut out).split_at_mut(n);
        blocks.push((f0..f1, head));
        out = tail;
        f0 = f1;
    }
    blocks
}

/// `corner_tris_calc`: every face's triangles, as corner indices, in face order. Face `f`'s
/// triangles are `tri_offsets[f]..tri_offsets[f + 1]`. Filled in parallel, straight into place.
#[must_use]
pub fn corner_tris(mesh: &Mesh<'_>, face_normals: &[[f32; 3]]) -> Vec<[u32; 3]> {
    let offs = tri_offsets(mesh);
    let total = offs.last().copied().unwrap_or(0) as usize;
    let mut out = vec![[0u32; 3]; total];
    let at = |f: usize| offs.get(f).copied().unwrap_or(0) as usize;
    parallel_blocks(split_by_face_blocks(&mut out, mesh.faces_num(), at), |(faces, dst)| {
        let base = at(faces.start);
        let mut scratch = Vec::new();
        for f in faces {
            let (s, e) = (at(f) - base, at(f + 1) - base);
            if let Some(slot) = dst.get_mut(s..e) {
                let normal = face_normals.get(f).copied().unwrap_or([0.0, 0.0, 1.0]);
                face_tris_into(mesh, f, normal, slot, &mut scratch);
            }
        }
    });
    out
}

/// Writes face `f`'s `size - 2` triangles into `dst`.
fn face_tris_into(mesh: &Mesh<'_>, f: usize, normal: [f32; 3], dst: &mut [[u32; 3]], scratch: &mut Vec<[u32; 3]>) {
    let r = mesh.face(f);
    let s = r.start as u32;
    let pos = |c: u32| mesh.corner_verts.get(c as usize).map_or([0.0; 3], |&v| mesh.position(v));
    match (r.len(), dst) {
        (3, [t]) => *t = [s, s + 1, s + 2],
        (4, [ta, tb]) => {
            let flip = is_quad_flip_first_third(pos(s), pos(s + 1), pos(s + 2), pos(s + 3));
            (*ta, *tb) = quad_tris(s, flip);
        }
        (n, dst) if n > 4 => {
            let pts: Vec<[f32; 3]> = (0..n as u32).map(|i| pos(s + i)).collect();
            let flat = project_to_plane(&pts, normal);
            scratch.clear();
            polyfill_2d(&flat, scratch);
            for (d, t) in dst.iter_mut().zip(scratch.iter()) {
                *d = [s + t[0], s + t[1], s + t[2]];
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::mesh_of;

    /// The formula for faces of three corners or more and the count for any others agree.
    #[test]
    fn offsets_count_the_triangles() {
        let count = |mesh: &Mesh<'_>| {
            let mut at = 0;
            let mut out = vec![0];
            out.extend((0..mesh.faces_num()).map(|f| {
                at += mesh.face(f).len().saturating_sub(2) as u32;
                at
            }));
            out
        };
        let face = |i: i32| (0..3 + i % 5).map(|k| (i + k) % 100).collect::<Vec<i32>>();
        for n in [0, 1, 5, FACE_BLOCK as i32, 3 * FACE_BLOCK as i32 + 1] {
            let mut faces: Vec<Vec<i32>> = (0..n).map(face).collect();
            let mesh = mesh_of(vec![[0.0; 3]; 100], &faces);
            assert_eq!(tri_offsets(&mesh), count(&mesh), "{n}");
            faces.push(vec![1, 2]);
            faces.push(vec![1, 2, 3, 4]);
            let mesh = mesh_of(vec![[0.0; 3]; 100], &faces);
            assert_eq!(tri_offsets(&mesh), count(&mesh), "{n}");
        }
    }
}
