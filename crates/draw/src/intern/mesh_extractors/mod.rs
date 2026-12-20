// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! A mesh's vertex and index arrays, one file per kind as the original's
//! `source/blender/draw/intern/mesh_extractors`. Meshes only: edit meshes (BMesh) and subdivision
//! on the GPU wait for those parts of the kernel.
//!
//! The original always makes one vertex per face corner. Here a mesh whose normals are per vertex
//! (no sharp edges or faces) gets one vertex per *vertex* as long as nothing drawn needs a value
//! per corner: on quad meshes a quarter of the vertices to store, upload and shade, with the same
//! picture. [`VertexLayout`] says which a mesh has.

pub mod extract_mesh;
pub mod extract_mesh_ibo_lines;
pub mod extract_mesh_ibo_lines_adjacency;
pub mod extract_mesh_ibo_tris;
pub mod extract_mesh_vbo_attributes;
pub mod extract_mesh_vbo_edit_data;
pub mod extract_mesh_vbo_lnor;
pub mod extract_mesh_vbo_pos;
pub mod extract_mesh_vbo_weights;

pub use extract_mesh::{MeshRenderData, VertexLayout};
