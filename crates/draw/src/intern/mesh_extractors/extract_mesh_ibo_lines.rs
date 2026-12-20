// SPDX-FileCopyrightText: 2021 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/mesh_extractors/extract_mesh_ibo_lines.cc and
// extract_mesh_vbo_edge_fac.cc (v5.3.1): a mesh's edges as lines, and how sharp each is.
//
// The original keeps the sharpness with the vertices, of which every face corner has one. Here
// smooth meshes have fewer vertices, so it goes with the lines: three numbers for each, its two
// vertices and the sharpness of the edges that start at both.

use crate::intern::mesh_extractors::extract_mesh::MeshRenderData;
use blenkernel::Mesh;
use rayon::prelude::*;
use std::sync::atomic::{AtomicU8, AtomicU32, Ordering::Relaxed};

/// Numbers a line is made of, and how many of those are vertices.
pub const LINE_STRIDE: usize = 3;
pub const LINE_VERTICES: usize = 2;
/// The sharpness of edges without faces: these have no normals either.
pub const LOOSE_EDGE: u32 = u32::MAX;

/// Edges without faces, and the points of a mesh without any edges. Few meshes have some, so they
/// have positions of their own.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LooseGeometry {
    /// Two for each edge.
    pub edges: Vec<[f32; 3]>,
    pub points: Vec<[f32; 3]>,
}

impl LooseGeometry {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.edges.is_empty() && self.points.is_empty()
    }
}

/// `edge_factor_calc`: 0 for an edge between faces that meet at a sharp angle, nearly 1 for one
/// between faces in a plane.
fn edge_factor(a: [f32; 3], b: [f32; 3]) -> f32 {
    let cosine = blenlib::dot_v3(a, b);
    // Angles this small are still told apart.
    let fac = (200.0 * (cosine - 1.0) + 1.0).clamp(0.0, 1.0);
    // The largest value has to stay below the threshold that shows every edge.
    fac * (254.0 / 255.0)
}

fn unorm16(v: f32) -> u32 {
    (v * 65535.0 + 0.5) as u32
}

/// What the faces around each edge are, gathered by all threads at once.
struct EdgeFaces {
    /// The first corner that the edge starts at.
    corner: Vec<AtomicU32>,
    /// The first and the last face with the edge.
    first: Vec<AtomicU32>,
    last: Vec<AtomicU32>,
    count: Vec<AtomicU8>,
}

impl EdgeFaces {
    fn new(mesh: &Mesh<'_>) -> Self {
        let edges = mesh.edges.len();
        let with = |v: u32| (0..edges).map(|_| AtomicU32::new(v)).collect::<Vec<_>>();
        let s = Self {
            corner: with(u32::MAX),
            first: with(u32::MAX),
            last: with(0),
            count: (0..edges).map(|_| AtomicU8::new(0)).collect(),
        };
        let faces = mesh.faces_num();
        (0..faces).into_par_iter().with_min_len(2048).for_each(|face| {
            for corner in mesh.face(face) {
                let Some(edge) = mesh.corner_edges.get(corner).map(|&e| e as usize) else { continue };
                let (Some(c), Some(first), Some(last), Some(n)) =
                    (s.corner.get(edge), s.first.get(edge), s.last.get(edge), s.count.get(edge))
                else {
                    continue;
                };
                c.fetch_min(corner as u32, Relaxed);
                first.fetch_min(face as u32, Relaxed);
                last.fetch_max(face as u32, Relaxed);
                // Anything above two counts the same, and must not come round to it again.
                if n.fetch_add(1, Relaxed) > 100 {
                    n.store(100, Relaxed);
                }
            }
        });
        s
    }
}

/// `extract_lines` and `extract_edge_factor`: the edges with faces, in their order.
#[must_use]
pub fn extract_lines(mr: &MeshRenderData<'_, '_>) -> Vec<[u32; LINE_STRIDE]> {
    let mesh = mr.mesh;
    let around = EdgeFaces::new(mesh);
    let sharpness = |edge: usize| -> f32 {
        if around.count.get(edge).map(|n| n.load(Relaxed)) != Some(2) {
            return 0.0;
        }
        let normal = |faces: &[AtomicU32]| {
            faces.get(edge).and_then(|f| mr.face_normals.get(f.load(Relaxed) as usize)).copied().unwrap_or_default()
        };
        edge_factor(normal(&around.first), normal(&around.last))
    };
    (0..mesh.edges.len())
        .into_par_iter()
        .with_min_len(4096)
        .filter_map(|edge| {
            let corner = around.corner.get(edge)?.load(Relaxed);
            if corner == u32::MAX {
                return None;
            }
            let face = mesh.face(around.first.get(edge)?.load(Relaxed) as usize);
            let next = if corner as usize + 1 == face.end { face.start } else { corner as usize + 1 };
            let next_edge = mesh.corner_edges.get(next).map_or(0, |&e| e as usize);
            let sharp = unorm16(sharpness(edge)) | unorm16(sharpness(next_edge)) << 16;
            Some([mr.vertex_of_corner(corner), mr.vertex_of_corner(next as u32), sharp])
        })
        .collect()
}

/// Edges without faces, and the vertices of a mesh that has no edges.
#[must_use]
pub fn extract_loose(mesh: &Mesh<'_>) -> LooseGeometry {
    let mut loose = LooseGeometry::default();
    if mesh.edges.is_empty() {
        loose.points = mesh.positions.to_vec();
        return loose;
    }
    let used: Vec<AtomicU8> = (0..mesh.edges.len()).map(|_| AtomicU8::new(0)).collect();
    mesh.corner_edges.par_iter().with_min_len(8192).for_each(|&e| {
        if let Some(u) = used.get(e as usize) {
            u.store(1, Relaxed);
        }
    });
    loose.edges = used
        .par_iter()
        .zip(mesh.edges.par_iter())
        .with_min_len(8192)
        .filter(|(u, _)| u.load(Relaxed) == 0)
        .flat_map_iter(|(_, verts)| {
            verts.iter().map(|&v| mesh.positions.get(v as usize).copied().unwrap_or_default()).collect::<Vec<_>>()
        })
        .collect();
    loose
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_edges_stay_below_the_threshold_that_shows_all() {
        let up = [0.0, 0.0, 1.0];
        let flat = edge_factor(up, up);
        assert_eq!(flat, 254.0 / 255.0);
        // The shader gets back what the threshold is compared with.
        assert_eq!(unorm16(flat) as f32 / 65535.0, 254.0 / 255.0);
        assert_eq!(edge_factor(up, [1.0, 0.0, 0.0]), 0.0);
        let slightly = edge_factor(up, [0.0, 0.05f32.sin(), 0.05f32.cos()]);
        assert!(slightly > 0.7 && slightly < 0.8, "{slightly}");
    }
}
