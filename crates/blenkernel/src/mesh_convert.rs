// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/mesh_convert.cc (v5.3.1): `mesh_nurbs_displist_to_mesh`.

//! Display lists as a mesh.

use crate::attribute_storage::{AttrData, AttrDomain, AttrValues, Attribute};
use crate::displist::{DL_CYCL_U, DL_CYCL_V, DispKind, DispList};
use crate::mesh_calc_edges::calc_edges;
use crate::mesh_data::MeshData;
use blenlib::offset_indices::OffsetIndices;
use std::borrow::Cow;

/// `mesh_nurbs_displist_to_mesh`. `outlines_are_filled` is for flat curves with a fill: their outlines are in the
/// display lists beside the triangles, and stay out of the mesh.
#[must_use]
pub fn displist_to_mesh(lists: &[DispList], outlines_are_filled: bool) -> MeshData {
    let used = || lists.iter().filter(|dl| dl.kind != DispKind::Poly || !outlines_are_filled);
    let mut mesh = MeshData { face_offsets: vec![0], ..MeshData::default() };
    let total: usize = used().map(|dl| dl.verts.len()).sum();
    if total == 0 {
        return mesh;
    }
    mesh.positions.reserve(total);
    let mut materials: Vec<i32> = Vec::new();
    let mut sharp: Vec<u8> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    for dl in used() {
        let start = mesh.positions.len() as i32;
        mesh.positions.extend_from_slice(&dl.verts);
        let nr = dl.nr as i32;
        let faces_before = mesh.face_offsets.len();
        match dl.kind {
            DispKind::Segm | DispKind::Poly => {
                for row in 0..dl.parts as i32 {
                    let first = start + row * nr;
                    mesh.edges.extend((1..nr).map(|b| [first + b - 1, first + b]));
                    if dl.kind == DispKind::Poly && nr > 0 {
                        mesh.edges.push([first + nr - 1, first]);
                    }
                }
            }
            DispKind::Index3 => {
                for &[a, b, c] in dl.index.as_chunks().0 {
                    for v in [a, c, b] {
                        mesh.corner_verts.push(start + v);
                        uvs.push([v as f32 / (nr - 1) as f32, 0.0]);
                    }
                    mesh.face_offsets.push(mesh.corner_verts.len() as i32);
                }
            }
            DispKind::Surf => {
                let (cyclic_u, cyclic_v) = (dl.flag & DL_CYCL_U != 0, dl.flag & DL_CYCL_V != 0);
                // How many steps there are each way.
                let size_u = (nr - 1 + i32::from(cyclic_u)) as f32;
                let size_v = (dl.parts as i32 - 1 + i32::from(cyclic_v)) as f32;
                for [p1, p2, p4, p3] in dl.surf_indices() {
                    for (i, v) in [p1, p3, p4, p2].into_iter().enumerate() {
                        mesh.corner_verts.push(start + v);
                        // Where the surface closes, the last place is at 1 and not at 0.
                        let [mut x, mut y] = [(v / nr) as f32 / size_v, (v % nr) as f32 / size_u];
                        if matches!(i, 1 | 2) && x == 0.0 {
                            x = 1.0;
                        }
                        if matches!(i, 0 | 1) && y == 0.0 {
                            y = 1.0;
                        }
                        uvs.push([x, y]);
                    }
                    mesh.face_offsets.push(mesh.corner_verts.len() as i32);
                }
            }
        }
        let faces = mesh.face_offsets.len() - faces_before;
        materials.resize(materials.len() + faces, i32::from(dl.col));
        sharp.resize(sharp.len() + faces, u8::from(!dl.is_smooth));
    }
    if !materials.is_empty() {
        let edges = calc_edges(OffsetIndices::new(&mesh.face_offsets), &mesh.corner_verts, &mesh.edges, true);
        (mesh.edges, mesh.corner_edges) = (edges.edges, edges.corner_edges);
    }
    let mut add = |name: &str, domain: AttrDomain, values: AttrValues<'static>| {
        mesh.attributes.add(Attribute { name: name.into(), domain, data: AttrData::Array(values) });
    };
    add("material_index", AttrDomain::Face, AttrValues::Int32(Cow::Owned(materials)));
    add("sharp_face", AttrDomain::Face, AttrValues::Bool(Cow::Owned(sharp)));
    add("UVMap", AttrDomain::Corner, AttrValues::Float2(Cow::Owned(uvs)));
    mesh
}
