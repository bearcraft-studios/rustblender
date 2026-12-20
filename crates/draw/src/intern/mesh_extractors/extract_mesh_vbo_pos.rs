// SPDX-FileCopyrightText: 2021 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_pos.cc (v5.3.1). Loose
// edges and vertices, which the original adds after the corners, come with the overlays that draw
// them.

use super::extract_mesh::{MeshRenderData, VertexLayout};
use rayon::prelude::*;
use std::borrow::Cow;

/// `extract_positions`: the mesh's own array when there is a vertex per vertex.
#[must_use]
pub fn extract_positions<'m>(mr: &MeshRenderData<'m, '_>) -> Cow<'m, [[f32; 3]]> {
    match mr.layout {
        VertexLayout::Vert => Cow::Borrowed(&mr.mesh.positions),
        VertexLayout::Corner => {
            let get = |v: &i32| mr.mesh.position(*v);
            let corners = &mr.mesh.corner_verts;
            Cow::Owned(if corners.len() < 1 << 14 {
                corners.iter().map(get).collect()
            } else {
                corners.par_iter().with_min_len(4096).map(get).collect()
            })
        }
    }
}
