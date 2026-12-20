// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_triangulate.cc (v5.3.1). Waiting for corner normals: keeping them (`MOD_TRIANGULATE_KEEP_CUSTOMLOOP_NORMALS`).

//! Splits faces into triangles.

use crate::mesh_build::{mesh_from_bmesh_for_eval, mesh_to_bmesh};
use bmesh::bmesh_mesh_convert::MeshData;
use bmesh::bmesh_polygon::{NgonMethod, QuadMethod};
use dna::TriangulateModifierData;

#[must_use]
pub fn modify_mesh(tmd: &TriangulateModifierData, mesh: MeshData) -> MeshData {
    let quads =
        [QuadMethod::Beauty, QuadMethod::Fixed, QuadMethod::Alternate, QuadMethod::ShortEdge, QuadMethod::LongEdge];
    let quad = quads.into_iter().find(|&m| m as i32 == tmd.quad_method).unwrap_or_default();
    let ngon = if tmd.ngon_method == NgonMethod::EarClip as i32 { NgonMethod::EarClip } else { NgonMethod::Beauty };
    let mut bm = mesh_to_bmesh(&mesh, true, false);
    bm.triangulate(quad, ngon, usize::try_from(tmd.min_vertices).unwrap_or(0), false, None);
    mesh_from_bmesh_for_eval(&mut bm, &mesh)
}
