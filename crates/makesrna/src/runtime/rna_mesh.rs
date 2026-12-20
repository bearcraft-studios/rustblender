// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_mesh.cc (v5.3.1), the RNA_RUNTIME half: what the
// Mesh struct and its attributes tell. Normals of vertices and corners and the triangles are
// computed for a whole mesh at once and kept beside it, which data alone has no place for.

//! Meshes.

use super::rna_attribute::{lookup, value_of, values};
use crate::consts::{self, bke::AttrDomain};
use blenkernel::mesh_evaluate::{face_area_calc, face_center_calc, face_normal_calc};
use dna::Mesh;
use rna::{CollectionPropertyIterator, DataPtr, Func, PROP_EDITABLE, PointerRna, Registry, Res, Rna, RnaError};
use std::mem::{offset_of, size_of};

/// `rna_mesh`.
fn mesh<'a>(r: &'a Rna, p: &PointerRna) -> Res<&'a Mesh> {
    r.id(p)
}

/// `bm->totvertsel` and its like without an edit mesh, which a file never has.
fn none_selected(_: &Rna, _: &PointerRna) -> Res<i32> {
    Ok(0)
}

fn owner(p: &PointerRna) -> Res<DataPtr> {
    p.owner_id.ok_or(RnaError::NoData)
}

fn storage(p: &PointerRna) -> Res<DataPtr> {
    Ok(owner(p)?.offset(offset_of!(Mesh, attribute_storage)))
}

/// Where the values of one of the mesh's attributes begin.
fn first(r: &Rna, p: &PointerRna, name: &[u8]) -> Res<Option<DataPtr>> {
    let found = lookup(r, storage(p)?, name)?;
    Ok(found.map(|a| values(r, a)).transpose()?.flatten().map(|v| v.0))
}

/// The elements of a mesh: where the first is, the bytes of each and how many.
#[derive(Clone, Copy)]
enum Element {
    Vertex,
    Edge,
    Corner,
    Face,
}

impl Element {
    fn size(self) -> usize {
        match self {
            Element::Vertex => 12,
            Element::Edge => 8,
            Element::Corner | Element::Face => 4,
        }
    }

    fn first(self, r: &Rna, p: &PointerRna) -> Res<Option<DataPtr>> {
        match self {
            Element::Vertex => first(r, p, b"position"),
            Element::Edge => first(r, p, b".edge_verts"),
            Element::Corner => first(r, p, b".corner_vert"),
            Element::Face => r.main()?.follow(owner(p)?.offset(offset_of!(Mesh, face_offset_indices))),
        }
    }

    fn count(self, r: &Rna, p: &PointerRna) -> Res<i32> {
        let m = mesh(r, p)?;
        Ok(match self {
            Element::Vertex => m.verts_num,
            Element::Edge => m.edges_num,
            Element::Corner => m.corners_num,
            Element::Face => m.faces_num,
        })
    }

    fn begin(self, r: &Rna, iter: &mut CollectionPropertyIterator, p: &PointerRna) -> Res<()> {
        r.iterator_array_begin(iter, self.first(r, p)?, self.count(r, p)?, self.size() as u32, None)
    }

    /// The number of the element at `p`, by its place.
    fn index(self, r: &Rna, p: &PointerRna) -> Res<usize> {
        let first = self.first(r, p)?.ok_or(RnaError::NoData)?;
        Ok(p.dna()?.addr.0.wrapping_sub(first.addr.0) as usize / self.size())
    }

    /// The element with a number.
    fn at(self, r: &Rna, p: &PointerRna, index: i32, type_name: &str) -> Res<Option<PointerRna>> {
        let (true, Some(first)) = ((0..self.count(r, p)?).contains(&index), self.first(r, p)?) else { return Ok(None) };
        super::part(r, p, first.offset(index as usize * self.size()), type_name).map(Some)
    }

    /// A value of the element at `p` in one of the mesh's attributes.
    fn value<T: bytemuck::AnyBitPattern>(self, r: &Rna, p: &PointerRna, name: &[u8], type_: i32) -> Res<Option<T>> {
        let domain = match self {
            Element::Vertex => AttrDomain::Point,
            Element::Edge => AttrDomain::Edge,
            Element::Corner => AttrDomain::Corner,
            Element::Face => AttrDomain::Face,
        };
        value_of(r, storage(p)?, name, domain, type_, self.index(r, p)?)
    }

    fn flag(self, r: &Rna, p: &PointerRna, name: &[u8]) -> Res<bool> {
        Ok(self.value::<u8>(r, p, name, consts::CD_PROP_BOOL)?.is_some_and(|v| v != 0))
    }
}

/// The corners of the face at `p`: the first and how many.
fn face_corners(r: &Rna, p: &PointerRna) -> Res<(usize, usize)> {
    let [start, end]: [i32; 2] = r.main()?.read(p.dna()?)?;
    Ok((start.max(0) as usize, (end - start).max(0) as usize))
}

/// Where the corners of the face at `p` are.
fn face_positions(r: &Rna, p: &PointerRna) -> Res<Vec<[f32; 3]>> {
    let main = r.main()?;
    let (start, n) = face_corners(r, p)?;
    let corners = first(r, p, b".corner_vert")?.ok_or(RnaError::NoData)?;
    let positions = first(r, p, b"position")?.ok_or(RnaError::NoData)?;
    let vertex = |i: usize| main.read::<i32>(corners.offset((start + i) * 4));
    (0..n).map(|i| main.read(positions.offset(vertex(i)?.max(0) as usize * 12))).collect()
}

/// `BKE_mesh_texspace_ensure`: the middle and half the size of the mesh, unless they are set.
fn texture_space(r: &Rna, p: &PointerRna) -> Res<([f32; 3], [f32; 3])> {
    let m = mesh(r, p)?;
    let auto = m.texspace_flag as i32 & consts::ME_TEXSPACE_FLAG_AUTO != 0;
    if !auto || m.texspace_flag as i32 & consts::ME_TEXSPACE_FLAG_AUTO_EVALUATED != 0 {
        return Ok((m.texspace_location, m.texspace_size));
    }
    let (mut low, mut high) = ([-1.0f32; 3], [1.0f32; 3]);
    if let (Some(at), true) = (first(r, p, b"position")?, m.verts_num > 0) {
        (low, high) = ([f32::MAX; 3], [f32::MIN; 3]);
        for co in r.main()?.slice(at, m.verts_num as usize * 12)?.as_chunks::<12>().0 {
            let co: [f32; 3] = bytemuck::pod_read_unaligned(co);
            for ((l, h), c) in low.iter_mut().zip(&mut high).zip(co) {
                (*l, *h) = (l.min(c), h.max(c));
            }
        }
    }
    let (mut location, mut size) = ([0.0; 3], [0.0; 3]);
    for (((l, s), low), high) in location.iter_mut().zip(&mut size).zip(low).zip(high) {
        *l = 0.5 * (low + high);
        *s = (high - low) / 2.0;
        *s = match *s {
            0.0 => 1.0,
            x if x > 0.0 && x < 0.00001 => 0.00001,
            x if x < 0.0 && x > -0.00001 => -0.00001,
            x => x,
        };
    }
    Ok((location, size))
}

/// Copies three numbers out.
fn give(v: &mut [f32], from: [f32; 3]) {
    v.iter_mut().zip(from).for_each(|(to, from)| *to = from);
}

/// The weights of the vertex at `p` (`MDeformVert`).
fn weights(r: &Rna, iter: &mut CollectionPropertyIterator, p: &PointerRna) -> Res<()> {
    let main = r.main()?;
    let verts = owner(p)?.offset(offset_of!(Mesh, vert_data));
    let n = main.dna::<dna::CustomData>(verts)?.totlayer.max(0) as usize;
    let layers = main.follow(verts.offset(offset_of!(dna::CustomData, layers)))?;
    for at in (0..n).filter_map(|i| layers.map(|l| l.offset(i * size_of::<dna::CustomDataLayer>()))) {
        if main.dna::<dna::CustomDataLayer>(at)?.r#type != consts::CD_MDEFORMVERT {
            continue;
        }
        let Some(all) = main.follow(at.offset(offset_of!(dna::CustomDataLayer, data)))? else { break };
        let vertex = all.offset(Element::Vertex.index(r, p)? * size_of::<dna::MDeformVert>());
        let n = main.dna::<dna::MDeformVert>(vertex)?.totweight;
        let first = main.follow(vertex.offset(offset_of!(dna::MDeformVert, dw)))?;
        return r.iterator_array_begin(iter, first, n, size_of::<dna::MDeformWeight>() as u32, None);
    }
    r.iterator_array_begin(iter, None, 0, 0, None)
}

static ELEMENTS: &[(&str, Func)] = &[
    ("rna_Mesh_vertices_begin", Func::CollectionBegin(|r, i, p| Element::Vertex.begin(r, i, p))),
    ("rna_Mesh_edges_begin", Func::CollectionBegin(|r, i, p| Element::Edge.begin(r, i, p))),
    ("rna_Mesh_loops_begin", Func::CollectionBegin(|r, i, p| Element::Corner.begin(r, i, p))),
    ("rna_Mesh_polygons_begin", Func::CollectionBegin(|r, i, p| Element::Face.begin(r, i, p))),
    ("rna_Mesh_vertices_lookup_int", Func::CollectionLookupInt(|r, p, i| Element::Vertex.at(r, p, i, "MeshVertex"))),
    ("rna_Mesh_edges_lookup_int", Func::CollectionLookupInt(|r, p, i| Element::Edge.at(r, p, i, "MeshEdge"))),
    ("rna_Mesh_loops_lookup_int", Func::CollectionLookupInt(|r, p, i| Element::Corner.at(r, p, i, "MeshLoop"))),
    ("rna_Mesh_polygons_lookup_int", Func::CollectionLookupInt(|r, p, i| Element::Face.at(r, p, i, "MeshPolygon"))),
    ("rna_MeshVertex_index_get", Func::IntGet(|r, p| Ok(Element::Vertex.index(r, p)? as i32))),
    ("rna_MeshEdge_index_get", Func::IntGet(|r, p| Ok(Element::Edge.index(r, p)? as i32))),
    ("rna_MeshLoop_index_get", Func::IntGet(|r, p| Ok(Element::Corner.index(r, p)? as i32))),
    ("rna_MeshPolygon_index_get", Func::IntGet(|r, p| Ok(Element::Face.index(r, p)? as i32))),
    ("rna_MeshVertex_path", Func::StructPath(|r, p| Ok(Some(format!("vertices[{}]", Element::Vertex.index(r, p)?))))),
    ("rna_MeshEdge_path", Func::StructPath(|r, p| Ok(Some(format!("edges[{}]", Element::Edge.index(r, p)?))))),
    ("rna_MeshLoop_path", Func::StructPath(|r, p| Ok(Some(format!("loops[{}]", Element::Corner.index(r, p)?))))),
    ("rna_MeshPolygon_path", Func::StructPath(|r, p| Ok(Some(format!("polygons[{}]", Element::Face.index(r, p)?))))),
    (
        "rna_MeshVertex_co_get",
        Func::FloatArrayGet(|r, p, v| {
            give(v, r.main()?.read(p.dna()?)?);
            Ok(())
        }),
    ),
    ("rna_MeshVertex_hide_get", Func::BoolGet(|r, p| Element::Vertex.flag(r, p, b".hide_vert"))),
    ("rna_MeshVertex_select_get", Func::BoolGet(|r, p| Element::Vertex.flag(r, p, b".select_vert"))),
    ("rna_MeshVertex_groups_begin", Func::CollectionBegin(weights)),
    ("rna_MeshEdge_hide_get", Func::BoolGet(|r, p| Element::Edge.flag(r, p, b".hide_edge"))),
    ("rna_MeshEdge_select_get", Func::BoolGet(|r, p| Element::Edge.flag(r, p, b".select_edge"))),
    ("rna_MeshEdge_use_edge_sharp_get", Func::BoolGet(|r, p| Element::Edge.flag(r, p, b"sharp_edge"))),
    ("rna_MeshEdge_use_seam_get", Func::BoolGet(|r, p| Element::Edge.flag(r, p, b"uv_seam"))),
    (
        // `Mesh::loose_edges`: no corner has it.
        "rna_MeshEdge_is_loose_get",
        Func::BoolGet(|r, p| {
            let index = Element::Edge.index(r, p)? as i32;
            let Some(corners) = first(r, p, b".corner_edge")? else { return Ok(true) };
            let all = r.main()?.slice(corners, mesh(r, p)?.corners_num.max(0) as usize * 4)?;
            Ok(!all.as_chunks::<4>().0.iter().any(|c| i32::from_le_bytes(*c) == index))
        }),
    ),
    ("rna_MeshLoop_vertex_index_get", Func::IntGet(|r, p| r.main()?.read(p.dna()?))),
    (
        "rna_MeshLoop_edge_index_get",
        Func::IntGet(|r, p| {
            Element::Corner.value(r, p, b".corner_edge", consts::CD_PROP_INT32)?.ok_or(RnaError::NoData)
        }),
    ),
    ("rna_MeshPolygon_hide_get", Func::BoolGet(|r, p| Element::Face.flag(r, p, b".hide_poly"))),
    ("rna_MeshPolygon_select_get", Func::BoolGet(|r, p| Element::Face.flag(r, p, b".select_poly"))),
    ("rna_MeshPolygon_use_smooth_get", Func::BoolGet(|r, p| Ok(!Element::Face.flag(r, p, b"sharp_face")?))),
    (
        "rna_MeshPolygon_material_index_get",
        Func::IntGet(|r, p| Ok(Element::Face.value(r, p, b"material_index", consts::CD_PROP_INT32)?.unwrap_or(0))),
    ),
    ("rna_MeshPolygon_loop_total_get", Func::IntGet(|r, p| Ok(face_corners(r, p)?.1 as i32))),
    (
        "rna_MeshPoly_vertices_get_length",
        Func::ArrayLengthGet(|r, p, length| {
            let n = face_corners(r, p)?.1 as i32;
            length.iter_mut().take(1).for_each(|l| *l = n);
            Ok(n)
        }),
    ),
    (
        "rna_MeshPoly_vertices_get",
        Func::IntArrayGet(|r, p, v| {
            let corners = first(r, p, b".corner_vert")?.ok_or(RnaError::NoData)?;
            let (start, _) = face_corners(r, p)?;
            for (i, to) in v.iter_mut().enumerate() {
                *to = r.main()?.read(corners.offset((start + i) * 4))?;
            }
            Ok(())
        }),
    ),
    ("rna_MeshPolygon_area_get", Func::FloatGet(|r, p| Ok(face_area_calc(&face_positions(r, p)?)))),
    (
        "rna_MeshPolygon_center_get",
        Func::FloatArrayGet(|r, p, v| {
            give(v, face_center_calc(&face_positions(r, p)?));
            Ok(())
        }),
    ),
    (
        "rna_MeshPolygon_normal_get",
        Func::FloatArrayGet(|r, p, v| {
            give(v, face_normal_calc(&face_positions(r, p)?));
            Ok(())
        }),
    ),
    (
        "rna_Mesh_texspace_editable",
        Func::Editable(|r, p| {
            let auto = mesh(r, p)?.texspace_flag as i32 & consts::ME_TEXSPACE_FLAG_AUTO != 0;
            Ok((if auto { 0 } else { PROP_EDITABLE }, None))
        }),
    ),
    (
        "rna_Mesh_texspace_location_get",
        Func::FloatArrayGet(|r, p, v| {
            give(v, texture_space(r, p)?.0);
            Ok(())
        }),
    ),
    (
        "rna_Mesh_texspace_size_get",
        Func::FloatArrayGet(|r, p, v| {
            give(v, texture_space(r, p)?.1);
            Ok(())
        }),
    ),
];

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
    r.add(ELEMENTS);
}
