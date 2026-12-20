// SPDX-FileCopyrightText: 2021 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/mesh_extractors/extract_mesh.hh and
// draw_cache_extract_mesh_render_data.cc (v5.3.1): what all extractors of one mesh share.

use blenkernel::Mesh;
use blenkernel::mesh_geometry::{MeshGeometry, mesh_geometry};
use blenkernel::mesh_normals::{NormalsDomain, corner_normals, face_normals, normals_domain};
use blenkernel::mesh_tessellate::{corner_tris, tri_offsets};
use rayon::prelude::*;

/// What a vertex of the vertex buffers stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VertexLayout {
    /// A face corner, as in the original.
    Corner,
    /// A vertex of the mesh, shared by the faces around it.
    Vert,
}

/// `MeshRenderData`.
#[derive(Debug)]
pub struct MeshRenderData<'m, 'a> {
    pub mesh: &'m Mesh<'a>,
    pub normals_domain: NormalsDomain,
    pub layout: VertexLayout,
    pub face_normals: Vec<[f32; 3]>,
    pub vert_normals: Vec<[f32; 3]>,
    pub corner_normals: Vec<[f32; 3]>,
    /// Corners of each triangle, faces in order.
    pub corner_tris: Vec<[u32; 3]>,
    /// `materials_num`: at least 1.
    pub materials_num: usize,
    /// Faces that are left out, in edit mode; empty when none are.
    pub hide_poly: Vec<bool>,
}

impl<'m, 'a> MeshRenderData<'m, 'a> {
    /// `per_corner` asks for a vertex per corner even where one per vertex would do, because
    /// attributes of corners are drawn too.
    #[must_use]
    pub fn new(mesh: &'m Mesh<'a>, materials_num: usize, per_corner: bool) -> Self {
        let normals_domain = normals_domain(mesh);
        // With vertex normals, the triangles come out of the same pass.
        let all_smooth = normals_domain == NormalsDomain::Point;
        let MeshGeometry { vert_normals, corner_tris: smooth_tris, face_normals: smooth_normals } =
            if all_smooth { mesh_geometry(mesh, true) } else { MeshGeometry::default() };
        let face_normals = if all_smooth { smooth_normals } else { face_normals(mesh) };
        let corner_normals =
            if normals_domain == NormalsDomain::Corner { corner_normals(mesh, &face_normals) } else { Vec::new() };
        let corner_tris = if all_smooth { smooth_tris } else { corner_tris(mesh, &face_normals) };
        let layout = if normals_domain == NormalsDomain::Point && !per_corner {
            VertexLayout::Vert
        } else {
            VertexLayout::Corner
        };
        Self {
            mesh,
            normals_domain,
            layout,
            face_normals,
            vert_normals,
            corner_normals,
            corner_tris,
            materials_num: materials_num.max(1),
            hide_poly: Vec::new(),
        }
    }

    /// Only what the edges need, for a mesh whose vertices are on the GPU already in `layout`. With
    /// `tris` also its triangles.
    #[must_use]
    pub fn topology(mesh: &'m Mesh<'a>, layout: VertexLayout, tris: bool) -> Self {
        let face_normals = face_normals(mesh);
        Self {
            mesh,
            normals_domain: NormalsDomain::Face,
            layout,
            vert_normals: Vec::new(),
            corner_normals: Vec::new(),
            corner_tris: if tris { corner_tris(mesh, &face_normals) } else { Vec::new() },
            face_normals,
            materials_num: 1,
            hide_poly: Vec::new(),
        }
    }

    /// The vertex that stands for corner `c`.
    #[inline]
    #[must_use]
    pub fn vertex_of_corner(&self, c: u32) -> u32 {
        match self.layout {
            VertexLayout::Corner => c,
            VertexLayout::Vert => self.mesh.corner_verts.get(c as usize).map_or(0, |&v| v.max(0) as u32),
        }
    }

    /// Number of vertices in the vertex buffers.
    #[must_use]
    pub fn vertices_num(&self) -> usize {
        match self.layout {
            VertexLayout::Corner => self.mesh.corners_num(),
            VertexLayout::Vert => self.mesh.verts_num(),
        }
    }

    /// First triangle of each face, and the total at the end.
    #[must_use]
    pub fn tri_offsets(&self) -> Vec<u32> {
        tri_offsets(self.mesh)
    }

    /// `BKE_mesh_minmax`: lowest and highest corner of the positions; `None` without vertices.
    #[must_use]
    pub fn bounds(mesh: &Mesh<'_>) -> Option<([f32; 3], [f32; 3])> {
        let start = || ([f32::MAX; 3], [-f32::MAX; 3]);
        let join = |a: ([f32; 3], [f32; 3]), b: ([f32; 3], [f32; 3])| {
            let mut r = a;
            for ((lo, hi), (l, h)) in r.0.iter_mut().zip(&mut r.1).zip(b.0.iter().zip(&b.1)) {
                *lo = lo.min(*l);
                *hi = hi.max(*h);
            }
            r
        };
        let chunk = |c: &[[f32; 3]]| c.iter().fold(start(), |a, p| join(a, (*p, *p)));
        let positions = &mesh.positions;
        match positions.len() {
            0 => None,
            n if n < 1 << 14 => Some(chunk(positions)),
            _ => Some(positions.par_chunks(1 << 13).map(chunk).reduce(start, join)),
        }
    }
}
