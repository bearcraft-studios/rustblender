// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Meshes as they are made, before they are part of a file: what curves, text and the like become.

use crate::Mesh;
use crate::attribute_storage::{AttrData, AttrValues, AttributeStorage};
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
        let mesh = mesh_of_geometry(
            name,
            0,
            Geometry {
                positions: &self.positions,
                edges: &self.edges,
                face_offsets: &self.face_offsets,
                corner_verts: &self.corner_verts,
                corner_edges: &self.corner_edges,
                attributes: &self.attributes,
            },
        );
        (mesh, self.attributes)
    }
}

/// The places and connections of a mesh being made, and its attributes.
#[derive(Clone, Copy)]
pub struct Geometry<'a> {
    pub positions: &'a [Float3],
    pub edges: &'a [[i32; 2]],
    pub face_offsets: &'a [i32],
    pub corner_verts: &'a [i32],
    pub corner_edges: &'a [i32],
    /// Everything else: `sharp_face`, `material_index`, `sharp_edge`, `custom_normal`.
    pub attributes: &'a AttributeStorage<'static>,
}

/// One value for each of `n` elements: the values as they are, or the one that stands for all of them
/// (`AttrStorageType::Single`).
fn per_element<T: Clone>(data: &AttrData<'_>, values: &[T], n: usize) -> Vec<T> {
    match data {
        AttrData::Array(_) => values.to_vec(),
        AttrData::Single(_) => values.first().map_or_else(Vec::new, |v| vec![v.clone(); n]),
    }
}

/// A [`Mesh`] with what a mesh being made says of its faces, edges and corners. `block` is the key the
/// drawing finds the mesh by. A single value fills every element of its domain, as it does in the original.
#[must_use]
pub fn mesh_of_geometry(name: String, block: u32, g: Geometry<'_>) -> Mesh<'static> {
    let faces = g.face_offsets.len().saturating_sub(1);
    let data = |name: &str| g.attributes.lookup(name).map(|a| &a.data);
    let flags = |name: &str, n: usize| match data(name) {
        Some(d @ AttrData::Array(AttrValues::Bool(v)) | d @ AttrData::Single(AttrValues::Bool(v))) => {
            Some(per_element(d, v, n).into_iter().map(|b| b != 0).collect())
        }
        _ => None,
    };
    Mesh {
        name,
        block,
        positions: g.positions.to_vec().into(),
        edges: g.edges.to_vec().into(),
        face_offsets: g.face_offsets.to_vec().into(),
        corner_verts: g.corner_verts.to_vec().into(),
        corner_edges: g.corner_edges.to_vec().into(),
        sharp_faces: flags("sharp_face", faces),
        material_indices: match data("material_index") {
            Some(d @ AttrData::Array(AttrValues::Int32(v)) | d @ AttrData::Single(AttrValues::Int32(v))) => {
                Some(per_element(d, v, faces).into())
            }
            _ => None,
        },
        materials: Vec::new(),
        sharp_edges: flags("sharp_edge", g.edges.len()),
        custom_normals: match data("custom_normal") {
            Some(d @ AttrData::Array(AttrValues::Int16_2D(v)) | d @ AttrData::Single(AttrValues::Int16_2D(v))) => {
                Some(per_element(d, v, g.corner_verts.len()).into())
            }
            _ => None,
        },
        format: MeshFormat::Attributes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attribute_storage::{AttrDomain, Attribute};

    fn attr(name: &str, domain: AttrDomain, data: AttrData<'static>) -> Attribute<'static> {
        Attribute { name: name.to_owned(), domain, data }
    }

    /// A single value stands for every element of the domain, as in the original; an array is kept.
    #[test]
    fn a_single_value_fills_every_element() {
        let mut attributes = AttributeStorage::default();
        attributes.add(attr("sharp_face", AttrDomain::Face, AttrData::Single(AttrValues::Bool(vec![1].into()))));
        attributes.add(attr("material_index", AttrDomain::Face, AttrData::Single(AttrValues::Int32(vec![3].into()))));
        attributes.add(attr("sharp_edge", AttrDomain::Edge, AttrData::Array(AttrValues::Bool(vec![0, 1, 0].into()))));
        attributes.add(attr(
            "custom_normal",
            AttrDomain::Corner,
            AttrData::Single(AttrValues::Int16_2D(vec![[5, 6]].into())),
        ));
        let data = MeshData {
            positions: vec![[0.0; 3]; 4],
            edges: vec![[0, 1], [1, 2], [2, 0]],
            face_offsets: vec![0, 3, 6, 9],
            corner_verts: vec![0, 1, 2, 0, 1, 2, 0, 1, 2],
            corner_edges: vec![0, 1, 2, 0, 1, 2, 0, 1, 2],
            attributes,
        };
        let (mesh, _) = data.into_mesh("m".into());
        assert_eq!(mesh.sharp_faces, Some(vec![true; 3]));
        assert_eq!(mesh.material_indices.as_deref(), Some(&[3, 3, 3][..]));
        assert_eq!(mesh.sharp_edges, Some(vec![false, true, false]));
        assert_eq!(mesh.custom_normals.as_deref(), Some(&[[5, 6]; 9][..]));
    }
}
