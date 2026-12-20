// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Meshes as they are made, before they are part of a file: what curves, text and the like become.

use crate::Mesh;
use crate::attribute_storage::{AttrValues, AttributeStorage};
use crate::mesh::MeshFormat;
use blenlib::Float3;

/// A new mesh.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshData {
    pub positions: Vec<Float3>,
    pub edges: Vec<[i32; 2]>,
    /// Where the corners of each face start, and their number at the end.
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    /// Everything else: `sharp_face`, `material_index`, UV maps and the user's own.
    pub attributes: AttributeStorage<'static>,
}

impl MeshData {
    /// The same as a [`Mesh`], and all its attributes.
    #[must_use]
    pub fn into_mesh(self, name: String) -> (Mesh<'static>, AttributeStorage<'static>) {
        let values = |name: &str| self.attributes.lookup(name).map(|a| a.data.values());
        let flags = |name: &str| match values(name) {
            Some(AttrValues::Bool(v)) => Some(v.iter().map(|&b| b != 0).collect()),
            _ => None,
        };
        let (sharp_faces, sharp_edges) = (flags("sharp_face"), flags("sharp_edge"));
        let material_indices = match values("material_index") {
            Some(AttrValues::Int32(v)) => Some(v.clone()),
            _ => None,
        };
        let mesh = Mesh {
            name,
            block: 0,
            positions: self.positions.into(),
            edges: self.edges.into(),
            face_offsets: self.face_offsets.into(),
            corner_verts: self.corner_verts.into(),
            corner_edges: self.corner_edges.into(),
            sharp_faces,
            material_indices,
            materials: Vec::new(),
            sharp_edges,
            custom_normals: None,
            format: MeshFormat::Attributes,
        };
        (mesh, self.attributes)
    }
}
