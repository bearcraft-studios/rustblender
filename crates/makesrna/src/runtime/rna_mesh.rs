// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_mesh.cc (v5.3.1), the RNA_RUNTIME half: what the
// Mesh struct and its attributes tell. The lists of normals and the triangles are computed for a
// whole mesh at once and kept beside it, which data alone has no place for.

//! Meshes.

use super::rna_attribute::{custom_data_type, lookup, value_of, values};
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

/// Where the values of one of the attributes of the mesh `id` begin.
fn first_of(r: &Rna, id: DataPtr, name: &[u8]) -> Res<Option<DataPtr>> {
    let found = lookup(r, id.offset(offset_of!(Mesh, attribute_storage)), name)?;
    Ok(found.map(|a| values(r, a)).transpose()?.flatten().map(|v| v.0))
}

/// Where the values of one of the mesh's attributes begin.
fn first(r: &Rna, p: &PointerRna, name: &[u8]) -> Res<Option<DataPtr>> {
    first_of(r, owner(p)?, name)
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
    texture_space_of(r, owner(p)?)
}

/// [`texture_space`] of the mesh `id`.
fn texture_space_of(r: &Rna, id: DataPtr) -> Res<([f32; 3], [f32; 3])> {
    let m: &Mesh = r.main()?.dna(id)?;
    let auto = m.texspace_flag as i32 & consts::ME_TEXSPACE_FLAG_AUTO != 0;
    if !auto || m.texspace_flag as i32 & consts::ME_TEXSPACE_FLAG_AUTO_EVALUATED != 0 {
        return Ok((m.texspace_location, m.texspace_size));
    }
    let (mut low, mut high) = ([-1.0f32; 3], [1.0f32; 3]);
    if let (Some(at), true) = (first_of(r, id, b"position")?, m.verts_num > 0) {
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

/// `CustomData_get_layer`: where the values of the active layer of a type begin.
fn custom_layer(r: &Rna, data: DataPtr, type_: i32) -> Res<Option<DataPtr>> {
    let main = r.main()?;
    let n = main.dna::<dna::CustomData>(data)?.totlayer.max(0) as usize;
    let Some(layers) = main.follow(data.offset(offset_of!(dna::CustomData, layers)))? else { return Ok(None) };
    let layer = |i: usize| layers.offset(i * size_of::<dna::CustomDataLayer>());
    for i in 0..n {
        let first: &dna::CustomDataLayer = main.dna(layer(i))?;
        if first.r#type == type_ {
            // The first of a type tells which of them is active, counted from it.
            let active = layer(i + first.active.max(0) as usize);
            return main.follow(active.offset(offset_of!(dna::CustomDataLayer, data)));
        }
    }
    Ok(None)
}

/// The domain and type of an attribute of the mesh `id`.
fn kind_of(r: &Rna, id: DataPtr, name: &[u8]) -> Res<Option<(i32, i32)>> {
    let Some(a) = lookup(r, id.offset(offset_of!(Mesh, attribute_storage)), name)? else { return Ok(None) };
    let a: &dna::Attribute = r.main()?.dna(a)?;
    Ok(Some((i32::from(a.domain), custom_data_type(a.data_type)?)))
}

/// `n` values of an attribute of the mesh `id`; one kept for all is repeated.
fn attribute_vec<T: bytemuck::Pod>(
    r: &Rna,
    id: DataPtr,
    name: &[u8],
    kind: (i32, i32),
    n: usize,
) -> Res<Option<Vec<T>>> {
    match kind_of(r, id, name)? {
        None => return Ok(None),
        Some(k) if k == kind => {}
        // The original converts it.
        Some(_) => return Err(RnaError::NotPorted("AttributeAccessor::lookup of another type or domain".into())),
    }
    let Some(a) = lookup(r, id.offset(offset_of!(Mesh, attribute_storage)), name)? else { return Ok(None) };
    let Some((at, size, single)) = values(r, a)? else { return Ok(None) };
    if single {
        return Ok(Some(vec![r.main()?.read::<T>(at)?; n]));
    }
    if size < n {
        return Ok(None);
    }
    Ok(Some(bytemuck::pod_collect_to_vec(r.main()?.slice(at, n * size_of::<T>())?)))
}

/// The mesh `id` as the kernel's functions take it: the topology and what the normals depend on,
/// but for the custom normals.
fn kernel_mesh(r: &Rna, id: DataPtr) -> Res<blenkernel::mesh::Mesh<'static>> {
    use consts::{CD_PROP_BOOL, CD_PROP_FLOAT3, CD_PROP_INT32, CD_PROP_INT32_2D};
    let main = r.main()?;
    let m: &Mesh = main.dna(id)?;
    let size = |n: i32| n.max(0) as usize;
    let (verts, edges, faces, corners) = (size(m.verts_num), size(m.edges_num), size(m.faces_num), size(m.corners_num));
    let face_offsets = match main.follow(id.offset(offset_of!(Mesh, face_offset_indices)))? {
        Some(at) => bytemuck::pod_collect_to_vec(main.slice(at, (faces + 1) * 4)?),
        None => vec![0; faces + 1],
    };
    let of_corners = |name| attribute_vec(r, id, name, (AttrDomain::Corner, CD_PROP_INT32), corners);
    let flags = |name, domain, n| -> Res<Option<Vec<bool>>> {
        let found = attribute_vec::<u8>(r, id, name, (domain, CD_PROP_BOOL), n)?;
        Ok(found.map(|v| v.into_iter().map(|b| b != 0).collect()))
    };
    let positions = attribute_vec(r, id, b"position", (AttrDomain::Point, CD_PROP_FLOAT3), verts)?;
    let edge_verts = attribute_vec(r, id, b".edge_verts", (AttrDomain::Edge, CD_PROP_INT32_2D), edges)?;
    Ok(blenkernel::mesh::Mesh {
        name: String::new(),
        block: 0,
        positions: positions.unwrap_or_else(|| vec![[0.0; 3]; verts]).into(),
        edges: edge_verts.unwrap_or_else(|| vec![[0; 2]; edges]).into(),
        face_offsets: face_offsets.into(),
        corner_verts: of_corners(b".corner_vert")?.unwrap_or_else(|| vec![0; corners]).into(),
        corner_edges: of_corners(b".corner_edge")?.unwrap_or_else(|| vec![0; corners]).into(),
        sharp_faces: flags(b"sharp_face", AttrDomain::Face, faces)?,
        material_indices: None,
        materials: Vec::new(),
        sharp_edges: flags(b"sharp_edge", AttrDomain::Edge, edges)?,
        custom_normals: None,
        format: blenkernel::mesh::MeshFormat::Attributes,
    })
}

/// `Mesh::vert_normals` or `Mesh::corner_normals`. Custom normals are in the space of their corners
/// (two short integers) or free: vectors, of any domain, which the kernel's mesh doesn't hold.
fn normals(r: &Rna, id: DataPtr, element: Element) -> Res<Vec<[f32; 3]>> {
    use blenkernel::mesh_normals::{NormalsDomain, mix_normals_corner_to_vert, normals_domain, vert_normals_gathered};
    use consts::{CD_PROP_FLOAT3, CD_PROP_INT16_2D};
    const NAME: &[u8] = b"custom_normal";
    let mut mesh = kernel_mesh(r, id)?;
    let (faces, corners) = (mesh.faces_num(), mesh.corners_num());
    let (domain, type_) = kind_of(r, id, NAME)?.map_or((None, 0), |(d, t)| (Some(d), t));
    let mut free: Vec<[f32; 3]> = Vec::new();
    if let Some(domain) = domain
        && type_ == CD_PROP_FLOAT3
    {
        let n = match domain {
            AttrDomain::Point => mesh.verts_num(),
            AttrDomain::Face => faces,
            AttrDomain::Corner => corners,
            _ => 0,
        };
        free = attribute_vec(r, id, NAME, (domain, type_), n)?.ok_or(RnaError::NoData)?;
    } else if (domain, type_) == (Some(AttrDomain::Corner), CD_PROP_INT16_2D) {
        mesh.custom_normals = attribute_vec(r, id, NAME, (AttrDomain::Corner, type_), corners)?.map(Into::into);
    }
    let is_free = type_ == CD_PROP_FLOAT3;
    let of_verts = |mesh: &blenkernel::mesh::Mesh, free: Vec<[f32; 3]>| match domain {
        Some(AttrDomain::Point) if is_free => free,
        Some(AttrDomain::Face) if is_free => vert_normals_gathered(mesh, &free),
        Some(AttrDomain::Corner) if is_free => mix_normals_corner_to_vert(mesh, &free),
        // With two short integers in the corners from those, else from the faces.
        _ => mesh.vert_normals(),
    };
    if matches!(element, Element::Vertex) {
        return Ok(of_verts(&mesh, free));
    }
    if faces == 0 {
        return Ok(Vec::new());
    }
    // The domain of the custom normals is that of the normals, but for edges.
    let varies = match domain {
        Some(AttrDomain::Point) => NormalsDomain::Point,
        Some(AttrDomain::Face) => NormalsDomain::Face,
        Some(AttrDomain::Corner) => NormalsDomain::Corner,
        _ => normals_domain(&mesh),
    };
    Ok(match varies {
        NormalsDomain::Point => {
            let verts = of_verts(&mesh, free);
            let of = |&v: &i32| usize::try_from(v).ok().and_then(|v| verts.get(v)).copied().unwrap_or([0.0; 3]);
            mesh.corner_verts.iter().map(of).collect()
        }
        NormalsDomain::Face => {
            let of_faces = if is_free && domain == Some(AttrDomain::Face) { free } else { mesh.face_normals() };
            let mut out = vec![[0.0; 3]; corners];
            for (face, normal) in of_faces.into_iter().enumerate() {
                if let Some(c) = out.get_mut(mesh.face(face)) {
                    c.fill(normal);
                }
            }
            out
        }
        NormalsDomain::Corner if is_free && domain == Some(AttrDomain::Corner) => free,
        // `Mesh::corner_normals` makes none of those of edges, nor of other types.
        NormalsDomain::Corner if domain.is_some() && mesh.custom_normals.is_none() => Vec::new(),
        NormalsDomain::Corner => mesh.corner_normals(),
    })
}

/// A normal of the mesh at `p`: of a vertex, or of a corner.
fn normal_at(r: &Rna, p: &PointerRna, element: Element) -> Res<[f32; 3]> {
    let id = owner(p)?;
    let what = if matches!(element, Element::Vertex) { "Mesh::vert_normals" } else { "Mesh::corner_normals" };
    let all = r.derived(id, what, || normals(r, id, element))?;
    all.get(element.index(r, p)?).copied().ok_or(RnaError::NoData)
}

/// The tangent layer of the corner at `p`: four numbers, if the mesh has one.
fn corner_tangent(r: &Rna, p: &PointerRna) -> Res<Option<[f32; 4]>> {
    let id = owner(p)?;
    let Some(at) = custom_layer(r, id.offset(offset_of!(Mesh, corner_data)), consts::CD_MLOOPTANGENT)? else {
        return Ok(None);
    };
    r.main()?.read(at.offset(Element::Corner.index(r, p)? * 16)).map(Some)
}

/// `BKE_mesh_texspace_get`: of the mesh that gives the texture space (`texcomesh`) if there is one.
fn texture_space_source(r: &Rna, p: &PointerRna) -> Res<([f32; 3], [f32; 3])> {
    let id = owner(p)?;
    let from = r.main()?.follow(id.offset(offset_of!(Mesh, texcomesh)))?;
    texture_space_of(r, from.unwrap_or(id))
}

/// `rna_Mesh_update_draw`. The original does nothing for a mesh without users, to spare importers the
/// time; files have no count of them, and until the loader counts, all would be such.
fn update_draw(r: &mut Rna, p: &PointerRna) -> Res<()> {
    r.add_notifier(consts::NC_GEOM | consts::ND_DATA, p.owner_id);
    Ok(())
}

/// The three updates of the selection modes of painting: which flags are cleared. The original also
/// marks what it keeps on the GPU of the mesh; here whoever draws sees the notifier.
fn clear_edit_flags(r: &mut Rna, p: &PointerRna, clear: i32, only_if_both: bool) -> Res<()> {
    let m: &mut Mesh = r.id_mut(p)?;
    let flag = i32::from(m.editflag);
    let both = consts::ME_EDIT_PAINT_VERT_SEL | consts::ME_EDIT_PAINT_FACE_SEL;
    if !only_if_both || flag & both == both {
        m.editflag = (flag & !clear) as _;
    }
    update_draw(r, p)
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
    (
        // `Mesh::tag_positions_changed` has nothing to forget: what is derived from the positions is worked out anew.
        "rna_MeshVertex_co_set",
        Func::FloatArraySet(|r, p, v| {
            let co = v.first_chunk::<3>().ok_or(RnaError::WrongType)?;
            r.main_mut()?.write(p.dna()?, *co)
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
        "rna_MeshVertex_normal_get",
        Func::FloatArrayGet(|r, p, v| {
            give(v, normal_at(r, p, Element::Vertex)?);
            Ok(())
        }),
    ),
    (
        "rna_MeshVertex_undeformed_co_get",
        Func::FloatArrayGet(|r, p, v| {
            let id = owner(p)?;
            let index = Element::Vertex.index(r, p)?;
            let orco = custom_layer(r, id.offset(offset_of!(Mesh, vert_data)), consts::CD_ORCO)?;
            let out = match orco {
                // Normalised to 0..1 in the layer: back to where the vertex is.
                Some(at) => {
                    let orco: [f32; 3] = r.main()?.read(at.offset(index * 12))?;
                    let (mut out, size) = texture_space_source(r, p)?;
                    for ((o, c), s) in out.iter_mut().zip(orco).zip(size) {
                        *o += c * s;
                    }
                    out
                }
                None => r.main()?.read(p.dna()?)?,
            };
            give(v, out);
            Ok(())
        }),
    ),
    (
        "rna_MeshLoop_normal_get",
        Func::FloatArrayGet(|r, p, v| {
            give(v, normal_at(r, p, Element::Corner)?);
            Ok(())
        }),
    ),
    (
        "rna_MeshLoop_tangent_get",
        Func::FloatArrayGet(|r, p, v| {
            let t = corner_tangent(r, p)?.unwrap_or([0.0; 4]);
            give(v, [t[0], t[1], t[2]]);
            Ok(())
        }),
    ),
    ("rna_MeshLoop_bitangent_sign_get", Func::FloatGet(|r, p| Ok(corner_tangent(r, p)?.map_or(0.0, |t| t[3])))),
    (
        "rna_MeshLoop_bitangent_get",
        Func::FloatArrayGet(|r, p, v| {
            let Some(t) = corner_tangent(r, p)? else {
                give(v, [0.0; 3]);
                return Ok(());
            };
            let n = normal_at(r, p, Element::Corner)?;
            // `cross_v3_v3v3` of the normal and the tangent, scaled by the sign.
            let c = [n[1] * t[2] - n[2] * t[1], n[2] * t[0] - n[0] * t[2], n[0] * t[1] - n[1] * t[0]];
            give(v, [c[0] * t[3], c[1] * t[3], c[2] * t[3]]);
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
    (
        "rna_Mesh_update_bone_selection_mode",
        Func::Update(|r, p, _| {
            clear_edit_flags(r, p, consts::ME_EDIT_PAINT_VERT_SEL | consts::ME_EDIT_PAINT_FACE_SEL, false)
        }),
    ),
    ("rna_Mesh_update_vertmask", Func::Update(|r, p, _| clear_edit_flags(r, p, consts::ME_EDIT_PAINT_FACE_SEL, true))),
    ("rna_Mesh_update_facemask", Func::Update(|r, p, _| clear_edit_flags(r, p, consts::ME_EDIT_PAINT_VERT_SEL, true))),
    ("rna_Mesh_update_draw", Func::Update(|r, p, _| update_draw(r, p))),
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
