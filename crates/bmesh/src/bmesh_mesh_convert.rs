// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/intern/bmesh_mesh_convert.cc (v5.3.1). The original makes the
// elements of a mesh one by one; a whole mesh goes into an empty BMesh here by filling the arenas on
// all threads, in the same order. Waiting for shape keys (`Key`): reading them into layers and writing
// them back (`bm_to_mesh_shape`). Waiting for objects: hooks and vertex parents that follow
// their vertices (`bmesh_to_mesh_calc_object_remap`).

//! From a mesh to a BMesh and back.

use crate::array::Array;
use crate::bmesh_class::{
    BM_EDGE, BM_ELEM_HIDDEN, BM_ELEM_SEAM, BM_ELEM_SELECT, BM_ELEM_SELECT_UV, BM_ELEM_SELECT_UV_EDGE, BM_ELEM_SMOOTH,
    BM_FACE, BM_LOOP, BM_VERT, BMEdge, BMFace, BMLoop, BMVert, BMesh, EdgeId, Elem, ElemId, Element, FaceId, LoopId,
    Pool, VertId,
};
use crate::bmesh_core::SKIP_CD;
use crate::bmesh_iterators::{Cursor, LoopsOfFace};
use crate::customdata::{CdType, CustomData, LayerData, uv_map_pin_name};
use blenkernel::attribute_storage::{AttrData, AttrDomain, AttrValues, Attribute, AttributeStorage};
use blenkernel::mesh::{Mesh, MeshFormat};
use rayon::prelude::*;
use std::borrow::Cow;

/// An element of the selection history as a mesh keeps it (`MSelect`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MSelect {
    /// `AttrDomain::Point`, `Edge` or `Face`.
    pub domain: AttrDomain,
    pub index: usize,
}

/// A whole mesh with everything it carries, owned: what goes in and out of a BMesh. `Mesh` of
/// `blenkernel` has the shape and a few attributes borrowed from a file; this has all of them, and
/// the layers that are no attributes.
#[derive(Clone, Debug, Default)]
pub struct MeshData {
    pub positions: Vec<[f32; 3]>,
    pub edges: Vec<[i32; 2]>,
    /// Where each face's corners start, and the end of the last.
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    /// Everything with a name, but for the arrays above.
    pub attributes: AttributeStorage<'static>,
    /// Layers that are no attributes: vertex groups, multires displacements and so on.
    pub vert_data: CustomData,
    pub edge_data: CustomData,
    pub face_data: CustomData,
    pub corner_data: CustomData,
    pub act_face: Option<usize>,
    pub mselect: Vec<MSelect>,
    /// The names of the active UV map and the one for rendering.
    pub active_uv_map: Option<String>,
    pub default_uv_map: Option<String>,
    /// The names of the active colour attribute and the default one (`Mesh::active_color_attribute`,
    /// `Mesh::default_color_attribute`), which `BKE_mesh_copy_parameters_for_eval` passes on.
    pub active_color: Option<String>,
    pub default_color: Option<String>,
    /// `ME_FLAG_UV_SELECT_SYNC_VALID`.
    pub uv_select_sync_valid: bool,
    /// The names of the vertex groups, in order. A BMesh doesn't keep them.
    pub vertex_group_names: Vec<String>,
    /// The material ID block of each slot (`Mesh::mat`), `None` for an empty slot. A BMesh doesn't keep them.
    pub materials: Vec<Option<u32>>,
}

impl MeshData {
    #[must_use]
    pub fn verts_num(&self) -> usize {
        self.positions.len()
    }

    #[must_use]
    pub fn faces_num(&self) -> usize {
        self.face_offsets.len().saturating_sub(1)
    }

    /// The corners of a face.
    #[must_use]
    pub fn face(&self, f: usize) -> std::ops::Range<usize> {
        let at = |i: usize| self.face_offsets.get(i).map_or(0, |&o| usize::try_from(o).unwrap_or(0));
        at(f)..at(f + 1).max(at(f))
    }

    /// The triangles of the faces by their vertices (`Mesh::corner_tris` read through `corner_verts`) and the face
    /// of each (`Mesh::corner_tri_faces`). `face_normals` are the faces' own, which the triangles of a face of five
    /// corners or more depend on. A corner outside the mesh gives `usize::MAX`.
    #[must_use]
    pub fn vert_tris(&self, face_normals: &[[f32; 3]]) -> (Vec<[usize; 3]>, Vec<usize>) {
        let vert = |corner: u32| {
            self.corner_verts.get(corner as usize).map_or(usize::MAX, |&v| usize::try_from(v).unwrap_or(usize::MAX))
        };
        let tris = blenkernel::mesh_tessellate::corner_tris(&self.as_mesh(), face_normals);
        let faces = (0..self.faces_num()).flat_map(|f| std::iter::repeat_n(f, self.face(f).len().saturating_sub(2)));
        (tris.into_iter().map(|tri| tri.map(vert)).collect(), faces.collect())
    }

    /// The same mesh for the functions of `blenkernel`, without its attributes.
    #[must_use]
    pub fn as_mesh(&self) -> Mesh<'_> {
        Mesh {
            name: String::new(),
            block: 0,
            positions: Cow::Borrowed(&self.positions),
            edges: Cow::Borrowed(&self.edges),
            face_offsets: Cow::Borrowed(&self.face_offsets),
            corner_verts: Cow::Borrowed(&self.corner_verts),
            corner_edges: Cow::Borrowed(&self.corner_edges),
            sharp_faces: None,
            material_indices: None,
            materials: Vec::new(),
            sharp_edges: None,
            custom_normals: None,
            format: MeshFormat::Attributes,
        }
    }

    /// The values of an attribute for every element of its domain; `None` when the mesh doesn't have it.
    fn lookup<T: Copy>(
        &self,
        name: &str,
        domain: AttrDomain,
        len: usize,
        get: impl for<'a> Fn(&'a AttrValues<'static>) -> Option<&'a [T]>,
    ) -> Option<Vec<T>> {
        let attr = self.attributes.lookup(name).filter(|a| a.domain == domain)?;
        let values = get(attr.data.values())?;
        match attr.data {
            AttrData::Single(_) => Some(vec![*values.first()?; len]),
            AttrData::Array(_) => (values.len() == len).then(|| values.to_vec()),
        }
    }

    fn lookup_bool(&self, name: &str, domain: AttrDomain, len: usize) -> Option<Vec<u8>> {
        self.lookup(name, domain, len, |v| if let AttrValues::Bool(v) = v { Some(v) } else { None })
    }

    /// Every index is in range and every edge has two ends. What is wrong otherwise.
    fn check(&self) -> Result<(), String> {
        let (verts, edges, corners) = (self.positions.len(), self.edges.len(), self.corner_verts.len());
        let within = |i: i32, n: usize| usize::try_from(i).is_ok_and(|i| i < n);
        if !self.edges.par_iter().all(|&[a, b]| a != b && within(a, verts) && within(b, verts)) {
            return Err("an edge has bad vertices".into());
        }
        if self.corner_edges.len() != corners {
            return Err(format!("{} corner edges for {corners} corners", self.corner_edges.len()));
        }
        let (v, e) = (self.corner_verts.par_iter(), self.corner_edges.par_iter());
        if !v.zip(e).all(|(&v, &e)| within(v, verts) && within(e, edges)) {
            return Err("a corner has a bad vertex or edge".into());
        }
        let offsets = &self.face_offsets;
        let last = offsets.last().copied().unwrap_or(0);
        if offsets.first().is_some_and(|&o| o != 0)
            || !offsets.is_sorted()
            || usize::try_from(last) != Ok(corners)
            || offsets.windows(2).any(|w| matches!(w, [a, b] if a == b))
        {
            return Err("the faces don't fit the corners".into());
        }
        Ok(())
    }
}

/// `BM_attribute_stored_in_bmesh_builtin`: attributes a BMesh keeps in its elements.
#[must_use]
pub fn attribute_stored_in_bmesh_builtin(name: &str) -> bool {
    matches!(
        name,
        ".edge_verts"
            | ".corner_vert"
            | ".corner_edge"
            | ".hide_vert"
            | ".hide_edge"
            | ".hide_poly"
            | ".select_vert"
            | ".select_edge"
            | ".select_poly"
            | ".uv_select_vert"
            | ".uv_select_edge"
            | ".uv_select_face"
            | "position"
            | "uv_seam"
            | "material_index"
            | "sharp_face"
            | "sharp_edge"
    )
}

/// `BMeshFromMeshParams`.
#[derive(Clone, Copy, Debug)]
pub struct FromMeshParams {
    pub calc_face_normal: bool,
    pub calc_vert_normal: bool,
    /// Adds a layer that says which vertex of the mesh each one was.
    pub add_key_index: bool,
}

impl Default for FromMeshParams {
    fn default() -> Self {
        Self { calc_face_normal: true, calc_vert_normal: true, add_key_index: false }
    }
}

/// The layers of one domain a BMesh takes from a mesh (`get_mesh_to_bm_custom_data`), with their
/// values.
fn mesh_layers(mesh: &MeshData, domain: AttrDomain, len: usize) -> CustomData {
    let mut cd = CustomData::default();
    for attr in mesh.attributes.iter() {
        if attr.domain != domain || attribute_stored_in_bmesh_builtin(&attr.name) {
            continue;
        }
        let i = cd.add_layer(CdType::from_attr(attr.kind()), &attr.name, 0);
        if let Some(layer) = cd.layers.get_mut(i) {
            layer.data = LayerData::from_attr(attr.data.values());
            if let AttrData::Single(_) = attr.data {
                layer.data = layer.data.gather(&vec![0; len]);
            }
            layer.data.resize(len);
        }
    }
    let other = mesh_custom_layers(mesh, domain, len);
    for from in &other.layers {
        let i = cd.add_layer(from.kind(), &from.name, 0);
        if let Some(layer) = cd.layers.get_mut(i) {
            layer.data = from.data.clone();
        }
    }
    cd
}

/// The layers of one domain of a mesh that aren't attributes and that a BMesh keeps (`CD_MASK_BMESH`), with their
/// values.
pub(crate) fn mesh_custom_layers(mesh: &MeshData, domain: AttrDomain, len: usize) -> CustomData {
    let mut cd = CustomData::default();
    let other = match domain {
        AttrDomain::Edge => &mesh.edge_data,
        AttrDomain::Face => &mesh.face_data,
        AttrDomain::Corner => &mesh.corner_data,
        _ => &mesh.vert_data,
    };
    for from in &other.layers {
        // `CD_MASK_BMESH`.
        if matches!(from.kind(), CdType::DeformVert | CdType::MDisps | CdType::GridPaintMask) {
            let i = cd.add_layer(from.kind(), &from.name, 0);
            if let Some(layer) = cd.layers.get_mut(i) {
                layer.data = from.data.clone();
                layer.data.resize(len);
            }
        }
    }
    cd
}

impl BMesh {
    /// `BM_mesh_bm_from_me`: adds a mesh. An error when its arrays don't fit each other; then nothing
    /// is added.
    pub fn from_mesh(&mut self, mesh: &MeshData, params: &FromMeshParams) -> Result<(), String> {
        mesh.check()?;
        let is_new = self.totvert() == 0
            && [&self.vdata, &self.edata, &self.ldata, &self.pdata].into_iter().all(CustomData::is_empty);
        let (verts_num, edges_num) = (mesh.positions.len(), mesh.edges.len());
        let (corners_num, faces_num) = (mesh.corner_verts.len(), mesh.faces_num());
        let vdata = mesh_layers(mesh, AttrDomain::Point, verts_num);
        let edata = mesh_layers(mesh, AttrDomain::Edge, edges_num);
        let pdata = mesh_layers(mesh, AttrDomain::Face, faces_num);
        let mut ldata = mesh_layers(mesh, AttrDomain::Corner, corners_num);
        // Every UV map has its pins, though most meshes don't store any.
        let uv_maps: Vec<String> =
            ldata.layers.iter().filter(|l| l.kind() == CdType::Float2).map(|l| l.name.clone()).collect();
        for pins in uv_maps.iter().map(|n| uv_map_pin_name(n)) {
            if ldata.named_layer_index(CdType::Bool, &pins).is_none() {
                ldata.add_layer(CdType::Bool, &pins, corners_num);
            }
        }

        let first = [self.verts.places(), self.edges.places(), self.loops.places(), self.faces.places()];
        // A BMesh that has layers already (`BM_mesh_copy_init_customdata_from_mesh_array`) keeps them, and the mesh's
        // are merged into them.
        let places = if is_new && first == [0; 4] {
            (self.vdata, self.edata, self.ldata, self.pdata) = (vdata, edata, ldata, pdata);
            self.fill_from_mesh(mesh);
            Places { verts: None, edges: None, loops: None, faces: None }
        } else {
            self.append_from_mesh(mesh, [&vdata, &edata, &ldata, &pdata])
        };
        for (name, render) in [(&mesh.active_uv_map, false), (&mesh.default_uv_map, true)] {
            let first = self.ldata.layer_index(CdType::Float2).unwrap_or(0);
            let named = name.as_ref().and_then(|n| self.ldata.named_layer_index(CdType::Float2, n));
            let n = named.map_or(0, |i| i - first);
            if render {
                self.ldata.set_layer_render(CdType::Float2, n);
            } else {
                self.ldata.set_layer_active(CdType::Float2, n);
            }
        }
        if is_new && params.add_key_index {
            let i = self.data_layer_add(BM_VERT, CdType::ShapeKeyIndex);
            for n in 0..verts_num {
                self.vdata.set_shape_key_index(i, n, n as i32);
            }
        }
        self.flags_from_mesh(mesh, &places, is_new);

        if params.calc_vert_normal {
            let normals = blenkernel::mesh_normals::vert_normals(&mesh.as_mesh());
            for (i, no) in normals.into_iter().enumerate() {
                let v = places.vert(i);
                self.verts[v].no = no;
            }
        }
        if params.calc_face_normal {
            self.faces_from_mesh_normals(&places, faces_num);
        }

        // Elements were added in order.
        let kinds = BM_VERT | BM_EDGE | BM_FACE | BM_LOOP;
        self.elem_table_dirty |= BM_VERT | BM_EDGE | BM_FACE;
        if is_new {
            self.elem_index_dirty &= !kinds;
        } else {
            self.elem_index_dirty |= kinds;
        }
        self.act_face = mesh.act_face.map_or(self.act_face, |f| places.face(f));
        if mesh.mselect.is_empty() {
            self.select_history_clear();
        }
        for m in &mesh.mselect {
            let (ele, len): (Elem, usize) = match m.domain {
                AttrDomain::Edge => (places.edge(m.index).into(), edges_num),
                AttrDomain::Face => (places.face(m.index).into(), faces_num),
                _ => (places.vert(m.index).into(), verts_num),
            };
            if m.index < len {
                self.select_history_store(ele);
            }
        }
        Ok(())
    }

    /// Fills the empty arenas with a mesh, as if its elements were made one after another.
    fn fill_from_mesh(&mut self, mesh: &MeshData) {
        let vert = |i: i32| VertId::from_slot(usize::try_from(i).unwrap_or(usize::MAX));
        let edge = |i: i32| EdgeId::from_slot(usize::try_from(i).unwrap_or(usize::MAX));
        let verts = mesh.positions.par_iter().enumerate().map(|(i, &co)| {
            let mut v = BMVert { co, ..BMVert::NEW };
            v.set_index(i);
            v
        });
        self.verts.fill(verts.collect());
        let edges = mesh.edges.par_iter().enumerate().map(|(i, &[v1, v2])| {
            let mut e = BMEdge { v1: vert(v1), v2: vert(v2), ..BMEdge::NEW };
            e.head.hflag = 0;
            e.set_index(i);
            e
        });
        self.edges.fill(edges.collect());
        // The lists around vertices and on edges depend on the order.
        for i in 0..mesh.edges.len() {
            let e = EdgeId::from_slot(i);
            let [v1, v2] = self.verts_of_edge(e);
            self.disk_edge_append(e, v1);
            self.disk_edge_append(e, v2);
        }

        let faces_num = mesh.faces_num();
        let loops: Vec<BMLoop> = (0..faces_num)
            .into_par_iter()
            .flat_map_iter(|f| {
                let face = mesh.face(f);
                let corners = face.clone().zip(mesh.corner_verts.get(face.clone()).unwrap_or(&[]));
                let edges = mesh.corner_edges.get(face.clone()).unwrap_or(&[]);
                corners.zip(edges).map(move |((c, &v), &e)| {
                    let next = if c + 1 == face.end { face.start } else { c + 1 };
                    let prev = if c == face.start { face.end - 1 } else { c - 1 };
                    let mut l = BMLoop {
                        v: vert(v),
                        e: edge(e),
                        f: FaceId::from_slot(f),
                        next: LoopId::from_slot(next),
                        prev: LoopId::from_slot(prev),
                        ..BMLoop::NEW
                    };
                    l.set_index(c);
                    l
                })
            })
            .collect();
        self.loops.fill(loops);
        for i in 0..mesh.corner_verts.len() {
            let l = LoopId::from_slot(i);
            self.radial_loop_append(self.loops[l].e, l);
        }
        let faces = (0..faces_num).into_par_iter().map(|i| {
            let face = mesh.face(i);
            let mut f = BMFace { l_first: LoopId::from_slot(face.start), len: face.len(), ..BMFace::NEW };
            f.set_index(i);
            f
        });
        self.faces.fill(faces.collect());
    }

    /// Adds a mesh to the elements that are there.
    fn append_from_mesh(&mut self, mesh: &MeshData, layers: [&CustomData; 4]) -> Places {
        let [vdata, edata, ldata, pdata] = layers;
        let (v_len, e_len) = (self.verts.places(), self.edges.places());
        let (l_len, f_len) = (self.loops.places(), self.faces.places());
        self.vdata.merge_layout(vdata, |_| true, v_len);
        self.edata.merge_layout(edata, |_| true, e_len);
        self.ldata.merge_layout(ldata, |_| true, l_len);
        self.pdata.merge_layout(pdata, |_| true, f_len);
        let maps = [
            self.vdata.copy_map(vdata),
            self.edata.copy_map(edata),
            self.ldata.copy_map(ldata),
            self.pdata.copy_map(pdata),
        ];
        let [vmap, emap, lmap, fmap] = &maps;
        let at = |i: i32| usize::try_from(i).unwrap_or(usize::MAX);
        let mut verts: Array<VertId> = Array::with_capacity(mesh.positions.len());
        for (i, &co) in mesh.positions.iter().enumerate() {
            let v = self.vert_create(co, None, SKIP_CD);
            self.vdata.copy_block_from(vdata, vmap, i, v.slot());
            verts.push(v);
        }
        let mut edges: Array<EdgeId> = Array::with_capacity(mesh.edges.len());
        for (i, &[v1, v2]) in mesh.edges.iter().enumerate() {
            let e = self.edge_create(verts[at(v1)], verts[at(v2)], None, SKIP_CD);
            self.edges[e].head.hflag = 0;
            self.edata.copy_block_from(edata, emap, i, e.slot());
            edges.push(e);
        }
        let (mut faces, mut loops) = (Array::default(), Array::default());
        for i in 0..mesh.faces_num() {
            let face = mesh.face(i);
            let f_verts: Vec<VertId> =
                mesh.corner_verts.get(face.clone()).unwrap_or(&[]).iter().map(|&v| verts[at(v)]).collect();
            let f_edges: Vec<EdgeId> =
                mesh.corner_edges.get(face.clone()).unwrap_or(&[]).iter().map(|&e| edges[at(e)]).collect();
            let f = self.face_create(&f_verts, &f_edges, None, SKIP_CD);
            self.pdata.copy_block_from(pdata, fmap, i, f.slot());
            faces.push(f);
            let mut walk = LoopsOfFace::new(self, f);
            for c in face {
                let Some(l) = walk.step(self) else { break };
                self.ldata.copy_block_from(ldata, lmap, c, l.slot());
                loops.push(l);
            }
        }
        Places { verts: Some(verts), edges: Some(edges), loops: Some(loops), faces: Some(faces) }
    }

    /// Flags, materials and selection of the elements a mesh was read into.
    fn flags_from_mesh(&mut self, mesh: &MeshData, places: &Places, is_new: bool) {
        let (verts_num, edges_num) = (mesh.positions.len(), mesh.edges.len());
        let (corners_num, faces_num) = (mesh.corner_verts.len(), mesh.faces_num());
        let on = |v: &Option<Vec<u8>>, i: usize| v.as_ref().is_some_and(|v| v.get(i).is_some_and(|&b| b != 0));
        let verts = |name| mesh.lookup_bool(name, AttrDomain::Point, verts_num);
        let edges = |name| mesh.lookup_bool(name, AttrDomain::Edge, edges_num);
        let faces = |name| mesh.lookup_bool(name, AttrDomain::Face, faces_num);
        let corners = |name| mesh.lookup_bool(name, AttrDomain::Corner, corners_num);

        let (hide_vert, select_vert) = (verts(".hide_vert"), verts(".select_vert"));
        if hide_vert.is_some() || select_vert.is_some() {
            for i in 0..verts_num {
                let v = places.vert(i);
                self.verts[v].set(BM_ELEM_HIDDEN, on(&hide_vert, i));
                if on(&select_vert, i) {
                    self.vert_select_set(v, true);
                }
            }
        }
        let (hide_edge, select_edge) = (edges(".hide_edge"), edges(".select_edge"));
        let (seam, sharp_edge) = (edges("uv_seam"), edges("sharp_edge"));
        for i in 0..edges_num {
            let e = places.edge(i);
            let edge = &mut self.edges[e];
            edge.set(BM_ELEM_SEAM, on(&seam, i));
            edge.set(BM_ELEM_HIDDEN, on(&hide_edge, i));
            edge.set(BM_ELEM_SMOOTH, !on(&sharp_edge, i));
            if on(&select_edge, i) {
                self.edge_select_set(e, true);
            }
        }
        let (hide_poly, select_poly) = (faces(".hide_poly"), faces(".select_poly"));
        let sharp_face = faces("sharp_face");
        let materials = mesh.lookup("material_index", AttrDomain::Face, faces_num, |v| {
            if let AttrValues::Int32(v) = v { Some(v) } else { None }
        });
        let uv_vert = corners(".uv_select_vert").filter(|_| is_new);
        let uv_edge = corners(".uv_select_edge").filter(|_| is_new);
        let uv_face = faces(".uv_select_face").filter(|_| is_new);
        let need_uv_select = uv_vert.is_some() && uv_edge.is_some() && uv_face.is_some();
        for i in 0..faces_num {
            let f = places.face(i);
            let face = &mut self.faces[f];
            face.set(BM_ELEM_SMOOTH, !on(&sharp_face, i));
            face.set(BM_ELEM_HIDDEN, on(&hide_poly, i));
            face.set(BM_ELEM_SELECT_UV, need_uv_select && on(&uv_face, i));
            // As the original, which keeps it in 16 bits.
            face.mat_nr = materials.as_ref().and_then(|m| m.get(i)).map_or(0, |&m| m as i16);
            if on(&select_poly, i) {
                self.face_select_set(f, true);
            }
        }
        if need_uv_select {
            for i in 0..corners_num {
                let l = &mut self.loops[places.corner(i)];
                l.set(BM_ELEM_SELECT_UV, on(&uv_vert, i));
                l.set(BM_ELEM_SELECT_UV_EDGE, on(&uv_edge, i));
            }
        }
        self.uv_select_sync_valid = need_uv_select && mesh.uv_select_sync_valid;
    }

    fn faces_from_mesh_normals(&mut self, places: &Places, faces_num: usize) {
        for i in 0..faces_num {
            self.face_normal_update(places.face(i));
        }
    }

    /// `BM_mesh_bm_to_me`: the mesh as arrays. The indices of the elements are brought up to date.
    pub fn to_mesh(&mut self) -> MeshData {
        self.elem_index_ensure(BM_VERT | BM_EDGE | BM_FACE | BM_LOOP);
        let (verts, edges, loops, faces) = (&self.verts, &self.edges, &self.loops, &self.faces);
        let (v_rows, e_rows, f_rows) = (rows_of(verts), rows_of(edges), rows_of(faces));
        // With no free places between them, an element's number is its place.
        let vert = |id: VertId| if v_rows.is_none() { number(id) } else { verts[id].index() };
        let edge = |id: EdgeId| if e_rows.is_none() { number(id) } else { edges[id].index() };

        let (positions, v_flags) = read_all(verts, v_rows.as_deref(), |v| (v.co, v.head.hflag));
        let (edge_verts, e_flags) = read_all(edges, e_rows.as_deref(), |e| ([vert(e.v1), vert(e.v2)], e.head.hflag));
        let (shapes, f_looks) = read_all(faces, f_rows.as_deref(), |f| ((f.l_first, f.len), (f.head.hflag, f.mat_nr)));
        let (f_flags, materials): (Vec<u8>, Vec<i16>) = f_looks.into_iter().unzip();
        let mut mesh = MeshData { positions, edges: edge_verts, ..MeshData::default() };
        mesh.face_offsets = Vec::with_capacity(shapes.len() + 1);
        let mut corners = 0;
        mesh.face_offsets.push(0);
        mesh.face_offsets.extend(shapes.iter().map(|&(_, len)| {
            corners += len;
            i32::try_from(corners).unwrap_or(0)
        }));
        let need_uv_select = self.ldata.has_layer(CdType::Float2);
        mesh.corner_verts = vec![0; corners];
        mesh.corner_edges = vec![0; corners];
        let mut l_flags = vec![0; if need_uv_select { corners } else { 0 }];
        // Each thread gets some faces and the places of their corners.
        let mut parts = Vec::with_capacity(shapes.len() / FACES + 1);
        let mut rest = (mesh.corner_verts.as_mut_slice(), mesh.corner_edges.as_mut_slice(), l_flags.as_mut_slice());
        for shapes in shapes.chunks(FACES) {
            let len = shapes.iter().map(|&(_, len)| len).sum();
            let (v, e, flags) = rest;
            let (Some((v, v_rest)), Some((e, e_rest))) = (v.split_at_mut_checked(len), e.split_at_mut_checked(len))
            else {
                break;
            };
            let (flags, flags_rest) = flags.split_at_mut_checked(len).unwrap_or_default();
            parts.push((shapes, v, e, flags));
            rest = (v_rest, e_rest, flags_rest);
        }
        parts.into_par_iter().for_each(|(shapes, v, e, flags)| {
            let (mut corners, mut flags) = (v.iter_mut().zip(e), flags.iter_mut());
            for &(first, len) in shapes {
                let mut l = first;
                for (v, e) in corners.by_ref().take(len) {
                    let corner = &loops[l];
                    (*v, *e) = (vert(corner.v), edge(corner.e));
                    if let Some(flag) = flags.next() {
                        *flag = corner.head.hflag;
                    }
                    l = corner.next;
                }
            }
        });

        let all = |rows: &Option<Vec<usize>>, n: usize| rows.clone().unwrap_or_else(|| (0..n).collect());
        for (cd, domain) in [
            (&self.vdata, AttrDomain::Point),
            (&self.edata, AttrDomain::Edge),
            (&self.pdata, AttrDomain::Face),
            (&self.ldata, AttrDomain::Corner),
        ] {
            if cd.layers.is_empty() {
                continue;
            }
            let rows = match domain {
                AttrDomain::Point => all(&v_rows, verts.len()),
                AttrDomain::Edge => all(&e_rows, edges.len()),
                AttrDomain::Face => all(&f_rows, faces.len()),
                _ => self.loops_in_order().into_iter().map(ElemId::slot).collect(),
            };
            add_layers_to_mesh(&mut mesh, cd, domain, &rows);
        }
        let name_of = |i: Option<usize>| i.and_then(|i| self.ldata.layers.get(i)).map(|l| l.name.clone());
        mesh.active_uv_map = name_of(self.ldata.active_layer_index(CdType::Float2));
        mesh.default_uv_map = name_of(self.ldata.render_layer_index(CdType::Float2));

        // What an element's flags say is an attribute only if it is so anywhere.
        mesh.uv_select_sync_valid = need_uv_select && self.uv_select_sync_valid;
        let (point, edge_d, face_d, corner_d) =
            (AttrDomain::Point, AttrDomain::Edge, AttrDomain::Face, AttrDomain::Corner);
        for (name, domain, flags, flag, inverse, always) in [
            (".select_vert", point, &v_flags, BM_ELEM_SELECT, false, false),
            (".hide_vert", point, &v_flags, BM_ELEM_HIDDEN, false, false),
            (".select_edge", edge_d, &e_flags, BM_ELEM_SELECT, false, false),
            ("sharp_edge", edge_d, &e_flags, BM_ELEM_SMOOTH, true, false),
            ("uv_seam", edge_d, &e_flags, BM_ELEM_SEAM, false, false),
            (".hide_edge", edge_d, &e_flags, BM_ELEM_HIDDEN, false, false),
            (".select_poly", face_d, &f_flags, BM_ELEM_SELECT, false, false),
            (".hide_poly", face_d, &f_flags, BM_ELEM_HIDDEN, false, false),
            ("sharp_face", face_d, &f_flags, BM_ELEM_SMOOTH, true, false),
            (".uv_select_vert", corner_d, &l_flags, BM_ELEM_SELECT_UV, false, need_uv_select),
            (".uv_select_edge", corner_d, &l_flags, BM_ELEM_SELECT_UV_EDGE, false, need_uv_select),
            (".uv_select_face", face_d, &f_flags, BM_ELEM_SELECT_UV, false, need_uv_select),
        ] {
            let is = |f: u8| (f & flag != 0) != inverse;
            if always || (!name.starts_with(".uv_select") && flags.par_iter().with_min_len(4096).any(|&f| is(f))) {
                let values: Vec<u8> = flags.par_iter().map(|&f| u8::from(is(f))).collect();
                add_attribute(&mut mesh.attributes, name, domain, AttrValues::Bool(Cow::Owned(values)));
            }
        }
        if materials.iter().any(|&m| m != 0) {
            let values: Vec<i32> = materials.iter().map(|&m| i32::from(m)).collect();
            add_attribute(&mut mesh.attributes, "material_index", face_d, AttrValues::Int32(Cow::Owned(values)));
        }

        let index = |i: i32| usize::try_from(i).unwrap_or(usize::MAX);
        mesh.act_face = self.act_face.opt().map(|f| index(self.faces[f].index()));
        mesh.mselect = self
            .selected
            .iter()
            .filter_map(|&ele| {
                let domain = match ele {
                    Elem::Vert(_) => point,
                    Elem::Edge(_) => edge_d,
                    Elem::Face(_) => face_d,
                    Elem::Loop(_) => return None,
                };
                Some(MSelect { domain, index: index(self.head(ele).index) })
            })
            .collect();
        mesh
    }
}

/// Faces a thread takes at a time.
const FACES: usize = 2048;

/// The places in use of an arena, in order; none if all are.
fn rows_of<T: Element>(pool: &Pool<T>) -> Option<Vec<usize>> {
    (pool.len() != pool.places()).then(|| pool.ids().map(ElemId::slot).collect())
}

fn number(id: impl ElemId) -> i32 {
    i32::try_from(id.slot()).unwrap_or(0)
}

/// Two things of each element, in order.
fn read_all<T: Element + Sync, A: Send, B: Send>(
    pool: &Pool<T>,
    rows: Option<&[usize]>,
    read: impl Fn(&T) -> (A, B) + Send + Sync,
) -> (Vec<A>, Vec<B>) {
    let (mut a, mut b) = (Vec::new(), Vec::new());
    let (items, null) = (pool.items(), T::NULL);
    match rows {
        None => items.par_iter().with_min_len(4096).map(read).unzip_into_vecs(&mut a, &mut b),
        Some(rows) => {
            let element = |&i: &usize| read(items.get(i).unwrap_or(&null));
            rows.par_iter().with_min_len(4096).map(element).unzip_into_vecs(&mut a, &mut b);
        }
    }
    (a, b)
}

/// Where the elements of a mesh went; `None` where the place is the element's number.
struct Places {
    verts: Option<Array<VertId>>,
    edges: Option<Array<EdgeId>>,
    loops: Option<Array<LoopId>>,
    faces: Option<Array<FaceId>>,
}

fn place<I: ElemId + Default>(table: &Option<Array<I>>, i: usize) -> I {
    match table {
        Some(t) => t.at(i).copied().unwrap_or_default(),
        None => I::from_slot(i),
    }
}

impl Places {
    fn vert(&self, i: usize) -> VertId {
        place(&self.verts, i)
    }

    fn edge(&self, i: usize) -> EdgeId {
        place(&self.edges, i)
    }

    fn corner(&self, i: usize) -> LoopId {
        place(&self.loops, i)
    }

    fn face(&self, i: usize) -> FaceId {
        place(&self.faces, i)
    }
}

/// `add_bm_cd_to_mesh` and the copying of the values after it. `rows` are the places of the elements.
fn add_layers_to_mesh(mesh: &mut MeshData, cd: &CustomData, domain: AttrDomain, rows: &[usize]) {
    let is_pin = |name: &str| name.starts_with(".pn.") && domain == AttrDomain::Corner;
    let whole = rows.iter().enumerate().all(|(i, &r)| i == r);
    for layer in cd.layers.iter().filter(|l| !l.nocopy) {
        let mut data =
            if whole && layer.data.len() == rows.len() { layer.data.clone() } else { layer.data.gather(rows) };
        data.resize(rows.len());
        // Pins are there for every UV map, but a mesh stores them only if there are any.
        if is_pin(&layer.name) && matches!(&data, LayerData::Bool(v) if !v.contains(&true)) {
            continue;
        }
        match layer.kind() {
            CdType::DeformVert | CdType::MDisps | CdType::GridPaintMask => {
                let other = match domain {
                    AttrDomain::Edge => &mut mesh.edge_data,
                    AttrDomain::Face => &mut mesh.face_data,
                    AttrDomain::Corner => &mut mesh.corner_data,
                    _ => &mut mesh.vert_data,
                };
                let i = other.add_layer(layer.kind(), &layer.name, 0);
                if let Some(l) = other.layers.get_mut(i) {
                    l.data = data;
                }
            }
            _ => {
                if let Some(values) = data.into_attr() {
                    add_attribute(&mut mesh.attributes, &layer.name, domain, values);
                }
            }
        }
    }
}

/// Adds an attribute; one value stands for all when they are the same (`AttrSingleValueChecker`).
fn add_attribute(storage: &mut AttributeStorage<'static>, name: &str, domain: AttrDomain, values: AttrValues<'static>) {
    macro_rules! single {
        ($($kind:ident)+) => {
            match &values {
                $(AttrValues::$kind(v) => match v.split_first() {
                    Some((first, rest)) if rest.par_iter().all(|x| x == first) => {
                        Some(AttrValues::$kind(Cow::Owned(vec![*first])))
                    }
                    _ => None,
                },)+
            }
        };
    }
    let one =
        single!(Bool Int8 Int16_2D Int32 Int32_2D Float Float2 Float3 Float4x4 ColorByte ColorFloat Quaternion Float4);
    let data = match one {
        Some(one) => AttrData::Single(one),
        None => AttrData::Array(values),
    };
    storage.add(Attribute { name: name.to_owned(), domain, data });
}
