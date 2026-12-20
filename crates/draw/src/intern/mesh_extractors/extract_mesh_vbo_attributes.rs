// SPDX-FileCopyrightText: 2021 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_attributes.cc,
// extract_mesh_vbo_uv.cc and attribute_convert.hh (v5.3.1): attributes spread over face corners.

use crate::intern::draw_attributes::{AttrDomain, AttrType, MeshAttribute};
use blenkernel::Mesh;
use blenkernel::mesh_normals::corner_to_face;
use blenlib::math_color::srgb_to_linearrgb_v3;
use rayon::prelude::*;

/// `unit_float_to_ushort_clamp`.
fn unit_to_u16(v: f32) -> u16 {
    if v <= 0.0 {
        0
    } else if v > 1.0 - 0.5 / 65535.0 {
        65535
    } else {
        (65535.0 * v + 0.5) as u16
    }
}

/// One value per corner of the mesh, from values of any domain.
fn to_corners<T: Copy + Default + Send + Sync>(mesh: &Mesh<'_>, domain: AttrDomain, values: &[T]) -> Vec<T> {
    let n = mesh.corners_num();
    if let [single] = values
        && n != 1
    {
        return vec![*single; n];
    }
    let get = |i: usize| values.get(i).copied().unwrap_or_default();
    let verts = &mesh.corner_verts;
    let edges = &mesh.corner_edges;
    match domain {
        AttrDomain::Corner => (0..n).into_par_iter().with_min_len(4096).map(get).collect(),
        AttrDomain::Point => {
            (0..n).into_par_iter().with_min_len(4096).map(|c| get(verts.get(c).map_or(0, |v| *v as usize))).collect()
        }
        AttrDomain::Edge => {
            (0..n).into_par_iter().with_min_len(4096).map(|c| get(edges.get(c).map_or(0, |e| *e as usize))).collect()
        }
        AttrDomain::Face => {
            let faces = corner_to_face(mesh);
            (0..n).into_par_iter().with_min_len(4096).map(|c| get(faces.get(c).map_or(0, |f| *f as usize))).collect()
        }
    }
}

/// A vertex buffer's bytes and format, one value per corner.
#[derive(Debug, Clone, PartialEq)]
pub struct AttributeData {
    pub bytes: Vec<u8>,
    pub format: wgpu::VertexFormat,
}

/// `extract_attribute`, for the types that colours and UVs have. Others are not drawn yet.
#[must_use]
pub fn extract_attribute(mesh: &Mesh<'_>, attr: &MeshAttribute<'_>) -> Option<AttributeData> {
    match attr.kind {
        AttrType::ColorByte => {
            // 16 bits keep 8-bit sRGB colours exact in linear space.
            let values: Vec<[u16; 4]> = attr
                .data
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| {
                    let srgb = [c[0], c[1], c[2]].map(|v| f32::from(v) / 255.0);
                    let [r, g, b] = srgb_to_linearrgb_v3(srgb).map(unit_to_u16);
                    [r, g, b, u16::from(c[3]) * 257]
                })
                .collect();
            let corners = to_corners(mesh, attr.domain, &values);
            Some(AttributeData {
                bytes: bytemuck::cast_slice(&corners).to_vec(),
                format: wgpu::VertexFormat::Unorm16x4,
            })
        }
        AttrType::ColorFloat => {
            let corners = to_corners(mesh, attr.domain, &blenloader::cast_slice::<[f32; 4]>(attr.data));
            Some(AttributeData {
                bytes: bytemuck::cast_slice(&corners).to_vec(),
                format: wgpu::VertexFormat::Float32x4,
            })
        }
        AttrType::Float2 => {
            let corners = to_corners(mesh, attr.domain, &blenloader::cast_slice::<[f32; 2]>(attr.data));
            Some(AttributeData {
                bytes: bytemuck::cast_slice(&corners).to_vec(),
                format: wgpu::VertexFormat::Float32x2,
            })
        }
    }
}
