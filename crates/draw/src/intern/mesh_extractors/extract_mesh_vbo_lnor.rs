// SPDX-FileCopyrightText: 2021 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_lnor.cc (v5.3.1):
// normals at the default 10-bit precision (the high quality option is a render setting the
// original only uses for scenes that ask for it).

use super::extract_mesh::{MeshRenderData, VertexLayout};
use blenkernel::mesh_normals::{NormalsDomain, corner_to_face};
use gpu::vertex_format::normal_convert_i10;
use rayon::prelude::*;

/// Below this many vertices a mesh stays on the calling thread.
const GRAIN: usize = 1 << 14;

fn convert(normals: &[[f32; 3]]) -> Vec<u32> {
    if normals.len() < GRAIN {
        normals.iter().map(|n| normal_convert_i10(*n)).collect()
    } else {
        normals.par_iter().with_min_len(4096).map(|n| normal_convert_i10(*n)).collect()
    }
}

/// `extract_normals`.
#[must_use]
pub fn extract_normals(mr: &MeshRenderData<'_, '_>) -> Vec<u32> {
    // Converted once per vertex or face, then spread over the corners.
    let spread = |values: Vec<u32>, index: &(dyn Fn(usize) -> usize + Sync)| -> Vec<u32> {
        let n = mr.mesh.corners_num();
        let get = |c: usize| values.get(index(c)).copied().unwrap_or(0);
        if n < GRAIN { (0..n).map(get).collect() } else { (0..n).into_par_iter().with_min_len(4096).map(get).collect() }
    };
    match (mr.normals_domain, mr.layout) {
        (NormalsDomain::Point, VertexLayout::Vert) => convert(&mr.vert_normals),
        (NormalsDomain::Point, VertexLayout::Corner) => {
            let verts = &mr.mesh.corner_verts;
            spread(convert(&mr.vert_normals), &|c| verts.get(c).map_or(0, |&v| v.max(0) as usize))
        }
        (NormalsDomain::Face, _) => {
            let faces = corner_to_face(mr.mesh);
            spread(convert(&mr.face_normals), &|c| faces.get(c).map_or(0, |&f| f as usize))
        }
        (NormalsDomain::Corner, _) => convert(&mr.corner_normals),
    }
}
