// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_mesh.cc (v5.3.1), the RNA_RUNTIME half: what the
// Mesh struct itself tells. What is in attributes waits for rna_attribute.cc.

//! Meshes.

use dna::Mesh;
use rna::{Func, PointerRna, Registry, Res, Rna};

/// `rna_mesh`.
fn mesh<'a>(r: &'a Rna, p: &PointerRna) -> Res<&'a Mesh> {
    r.id(p)
}

/// `bm->totvertsel` and its like without an edit mesh, which a file never has.
fn none_selected(_: &Rna, _: &PointerRna) -> Res<i32> {
    Ok(0)
}

static FUNCS: &[(&str, Func)] = &[
    ("rna_Mesh_vertices_length", Func::CollectionLength(|r, p| Ok(mesh(r, p)?.verts_num))),
    ("rna_Mesh_vertex_normals_length", Func::CollectionLength(|r, p| Ok(mesh(r, p)?.verts_num))),
    ("rna_Mesh_edges_length", Func::CollectionLength(|r, p| Ok(mesh(r, p)?.edges_num))),
    ("rna_Mesh_polygons_length", Func::CollectionLength(|r, p| Ok(mesh(r, p)?.faces_num))),
    ("rna_Mesh_poly_normals_length", Func::CollectionLength(|r, p| Ok(mesh(r, p)?.faces_num))),
    ("rna_Mesh_loops_length", Func::CollectionLength(|r, p| Ok(mesh(r, p)?.corners_num))),
    ("rna_Mesh_corner_normals_length", Func::CollectionLength(|r, p| Ok(mesh(r, p)?.corners_num))),
    (
        // `poly_to_tri_count`.
        "rna_Mesh_loop_triangles_length",
        Func::CollectionLength(|r, p| Ok(mesh(r, p)?.corners_num - mesh(r, p)?.faces_num * 2)),
    ),
    ("rna_Mesh_tot_vert_get", Func::IntGet(none_selected)),
    ("rna_Mesh_tot_edge_get", Func::IntGet(none_selected)),
    ("rna_Mesh_tot_face_get", Func::IntGet(none_selected)),
    ("rna_Mesh_is_editmode_get", Func::BoolGet(|_, _| Ok(false))),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
