// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After `BKE_nurbList_index_get_co` of source/blender/blenkernel/intern/curve.cc and the attribute
// storage of source/blender/blenkernel/intern/attribute_storage.cc (v5.3.1).

//! Points of meshes and curves as the DNA has them.

use blenkernel::bmain::IdData;
use blenkernel::mesh::{Mesh, MeshFormat};
use blenlib::Float3;
use std::borrow::Cow;

/// An attribute of a mesh (`AttributeStorage`): a value for every element, or a single one that stands
/// for all of them.
#[must_use]
pub fn mesh_attribute<'d, T: bytemuck::AnyBitPattern>(data: &'d IdData, mesh: &dna::Mesh, name: &str) -> &'d [T] {
    let storage = &mesh.attribute_storage;
    let attributes = data.structs::<dna::Attribute>(storage.dna_attributes, storage.dna_attributes_num);
    let Some(found) = attributes.iter().find(|a| data.string(a.name) == name) else { return &[] };
    // `AttributeStorageType`: an array or a single value.
    if found.storage_type == 1 {
        return data.one::<dna::AttributeSingle>(found.data).map_or(&[], |s| data.array(s.data, 1));
    }
    let Some(array) = data.one::<dna::AttributeArray>(found.data) else { return &[] };
    data.array(array.data, i32::try_from(array.size).unwrap_or(i32::MAX))
}

/// `Mesh::vert_positions`.
#[must_use]
pub fn positions<'d>(data: &'d IdData, mesh: &dna::Mesh) -> &'d [Float3] {
    mesh_attribute(data, mesh, "position")
}

/// A mesh of the running program, its arrays borrowed.
#[must_use]
pub fn mesh(data: &IdData) -> Option<Mesh<'_>> {
    let me = data.own::<dna::Mesh>().filter(|_| &data.code == b"ME")?;
    // One value can stand for all of a domain.
    let for_all = |name: &str, n: i32| -> Option<Vec<bool>> {
        let values = mesh_attribute::<u8>(data, me, name);
        let n = usize::try_from(n).ok()?;
        match values {
            [] => None,
            _ if values.len() < n => Some(vec![values.first() != Some(&0); n]),
            _ => Some(values.iter().map(|v| *v != 0).collect()),
        }
    };
    let material_indices = match mesh_attribute::<i32>(data, me, "material_index") {
        [] => None,
        values if values.len() < usize::try_from(me.faces_num).unwrap_or(0) => {
            let n = usize::try_from(me.faces_num).unwrap_or(0);
            Some(Cow::Owned(vec![values.first().copied().unwrap_or(0); n]))
        }
        values => Some(Cow::Borrowed(values)),
    };
    Some(Mesh {
        name: data.id().map(|id| dna::str_of(id.name.get(2..).unwrap_or(&[])).into_owned()).unwrap_or_default(),
        block: 0,
        positions: Cow::Borrowed(positions(data, me)),
        edges: Cow::Borrowed(mesh_attribute(data, me, ".edge_verts")),
        face_offsets: Cow::Borrowed(data.array(me.face_offset_indices, me.faces_num + 1)),
        corner_verts: Cow::Borrowed(mesh_attribute(data, me, ".corner_vert")),
        corner_edges: Cow::Borrowed(mesh_attribute(data, me, ".corner_edge")),
        sharp_faces: for_all("sharp_face", me.faces_num),
        material_indices,
        // Materials are asked for by the addresses in `Mesh.mat`.
        materials: Vec::new(),
        sharp_edges: for_all("sharp_edge", me.edges_num),
        custom_normals: match mesh_attribute::<[i16; 2]>(data, me, "custom_normal") {
            [] => None,
            values => Some(Cow::Borrowed(values)),
        },
        format: MeshFormat::Attributes,
    })
}

/// `BKE_nurbList_index_get_co`: a control point by its number among all of a curve's.
#[must_use]
pub fn curve_point(data: &IdData, mut nr: usize) -> Option<Float3> {
    /// `CU_BEZIER`.
    const CU_BEZIER: i32 = 1;
    let cu = data.own::<dna::Curve>()?;
    for (_, nu) in data.list::<dna::Nurb>(cu.nurb) {
        let len = if i32::from(nu.r#type) == CU_BEZIER {
            let points = data.structs::<dna::BezTriple>(nu.bezt, nu.pntsu);
            if let Some(p) = points.get(nr) {
                return p.vec.get(1).copied();
            }
            nu.pntsu
        } else {
            let points = data.structs::<dna::BPoint>(nu.bp, nu.pntsu * nu.pntsv);
            if let Some(p) = points.get(nr) {
                return Some([p.vec[0], p.vec[1], p.vec[2]]);
            }
            nu.pntsu * nu.pntsv
        };
        nr = nr.checked_sub(usize::try_from(len).ok()?)?;
    }
    None
}
