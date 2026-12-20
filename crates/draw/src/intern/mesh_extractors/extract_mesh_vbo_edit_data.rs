// SPDX-FileCopyrightText: 2021 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_edit_data.cc,
// extract_mesh.cc, extract_mesh_ibo_points.cc, extract_mesh_ibo_fdots.cc,
// extract_mesh_vbo_fdots_pos.cc and extract_mesh_vbo_fdots_nor.cc (v5.3.1): what the edit mode
// shows of a mesh, its vertices, edges and faces with what is selected and marked.
//
// Seam, until meshes are edited as BMesh: the selection comes from the attributes a file keeps it
// in, which is what the edit mesh had when the file was saved.

use super::extract_mesh::{MeshRenderData, VertexLayout};
use super::extract_mesh_vbo_lnor::extract_normals;
use super::extract_mesh_vbo_weights::SkinRoot;
use crate::intern::draw_attributes::{AttributeValues, attribute_values};
use blenkernel::Mesh;
use blenkernel::customdata::cd;
use blenloader::StructRef;
use bytemuck::{Pod, Zeroable};
use gpu::vertex_format::normal_convert_i10;
use rayon::prelude::*;

/// `ToolSettings.selectmode`.
pub mod select_mode {
    pub const VERTEX: i64 = 1 << 0;
    pub const EDGE: i64 = 1 << 1;
    pub const FACE: i64 = 1 << 2;
}

/// Bits of [`EditLoopData::e_flag`].
mod edge_flag {
    pub const VERT_ACTIVE: u8 = 1 << 0;
    pub const VERT_SELECTED: u8 = 1 << 1;
    pub const EDGE_ACTIVE: u8 = 1 << 3;
    pub const EDGE_SELECTED: u8 = 1 << 4;
    pub const EDGE_SEAM: u8 = 1 << 5;
    pub const EDGE_SHARP: u8 = 1 << 6;
    pub const EDGE_FREESTYLE: u8 = 1 << 7;
}

/// Bits of [`EditLoopData::v_flag`].
mod face_flag {
    pub const ACTIVE: u8 = 1 << 0;
    pub const SELECTED: u8 = 1 << 1;
    pub const FREESTYLE: u8 = 1 << 2;
}

/// `EditLoopData`: the state of a corner, its face and the edge that starts there.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq, Eq, Default)]
pub struct EditLoopData {
    /// The face's bits.
    pub v_flag: u8,
    /// The edge's and the vertex's bits.
    pub e_flag: u8,
    /// Crease of the edge in the low four bits, of the vertex in the high ones.
    pub crease: u8,
    pub bweight: u8,
}

/// A face's normal with, in `w`, 1 for a selected one and -1 for the active one.
pub type NormalAndFlag = [f32; 4];

/// What is selected, hidden and marked in a mesh. Missing attributes mean nothing is.
#[derive(Debug, Default)]
pub struct EditState<'a> {
    select_vert: Option<AttributeValues<'a>>,
    select_edge: Option<AttributeValues<'a>>,
    select_poly: Option<AttributeValues<'a>>,
    hide_vert: Option<AttributeValues<'a>>,
    hide_edge: Option<AttributeValues<'a>>,
    hide_poly: Option<AttributeValues<'a>>,
    seam: Option<AttributeValues<'a>>,
    sharp: Option<AttributeValues<'a>>,
    freestyle_edge: Option<AttributeValues<'a>>,
    freestyle_face: Option<AttributeValues<'a>>,
    crease_edge: Option<AttributeValues<'a>>,
    crease_vert: Option<AttributeValues<'a>>,
    bevel_weight: Option<AttributeValues<'a>>,
    active_vert: Option<usize>,
    active_edge: Option<usize>,
    active_face: Option<usize>,
    /// The edges of that face, while only faces are selected.
    active_face_edges: Vec<usize>,
}

fn flag(values: &Option<AttributeValues<'_>>, i: usize) -> bool {
    values.as_ref().and_then(|v| v.get::<u8>(i)).is_some_and(|v| v != 0)
}

fn number(values: &Option<AttributeValues<'_>>, i: usize) -> f32 {
    values.as_ref().and_then(|v| v.get::<f32>(i)).unwrap_or(0.0)
}

impl<'a> EditState<'a> {
    /// Reads them from a mesh's block.
    #[must_use]
    pub fn read(me: &StructRef<'a>) -> Self {
        const POINT: (i64, &str) = (0, "vdata");
        const EDGE: (i64, &str) = (1, "edata");
        const FACE: (i64, &str) = (2, "pdata");
        let bools =
            |name: &str, (domain, member): (i64, &str)| attribute_values(me, name, domain, member, cd::PROP_BOOL);
        let floats =
            |name: &str, (domain, member): (i64, &str)| attribute_values(me, name, domain, member, cd::PROP_FLOAT);
        let mut s = Self {
            select_vert: bools(".select_vert", POINT),
            select_edge: bools(".select_edge", EDGE),
            select_poly: bools(".select_poly", FACE),
            hide_vert: bools(".hide_vert", POINT),
            hide_edge: bools(".hide_edge", EDGE),
            hide_poly: bools(".hide_poly", FACE),
            seam: bools("uv_seam", EDGE).or_else(|| bools(".uv_seam", EDGE)),
            sharp: bools("sharp_edge", EDGE),
            freestyle_edge: bools("freestyle_edge", EDGE),
            freestyle_face: bools("freestyle_face", FACE),
            crease_edge: floats("crease_edge", EDGE),
            crease_vert: floats("crease_vert", POINT),
            bevel_weight: floats("bevel_weight_edge", EDGE),
            ..Self::default()
        };
        // `BM_mesh_active_face_get`, only while it is selected.
        let active_face = me.int("act_face").and_then(|f| usize::try_from(f).ok());
        s.active_face = active_face.filter(|f| flag(&s.select_poly, *f));
        // The last of the selection history (`BM_mesh_active_vert_get`).
        let total = me.int("totselect").and_then(|n| usize::try_from(n).ok()).unwrap_or(0);
        let last = me.deref("mselect").and_then(|b| b.get(total.checked_sub(1)?));
        if let Some(last) = last {
            const ME_VSEL: i64 = 0;
            const ME_ESEL: i64 = 1;
            let index = last.int("index").and_then(|i| usize::try_from(i).ok());
            match last.int("type") {
                Some(ME_VSEL) => s.active_vert = index,
                Some(ME_ESEL) => s.active_edge = index,
                _ => {}
            }
        }
        s
    }

    /// `mesh_render_data_vert_flag`
    fn vert(&self, v: usize, data: &mut EditLoopData) {
        if self.active_vert == Some(v) {
            data.e_flag |= edge_flag::VERT_ACTIVE;
        }
        if flag(&self.select_vert, v) {
            data.e_flag |= edge_flag::VERT_SELECTED;
        }
        let crease = number(&self.crease_vert, v);
        if crease > 0.0 {
            data.crease |= ((crease * 15.0).ceil() as u8) << 4;
        }
    }

    /// `mesh_render_data_edge_flag`
    fn edge(&self, e: usize, verts: [usize; 2], mode: i64, data: &mut EditLoopData) {
        if self.active_edge == Some(e) || self.active_face_edges.contains(&e) {
            data.e_flag |= edge_flag::EDGE_ACTIVE;
        }
        // While vertices are selected, an edge is when both of its vertices are.
        if mode & select_mode::VERTEX == 0 {
            if flag(&self.select_edge, e) {
                data.e_flag |= edge_flag::EDGE_SELECTED;
            }
        } else if verts.iter().all(|v| flag(&self.select_vert, *v)) {
            data.e_flag |= edge_flag::EDGE_SELECTED | edge_flag::VERT_SELECTED;
        }
        for (values, bit) in [
            (&self.seam, edge_flag::EDGE_SEAM),
            (&self.sharp, edge_flag::EDGE_SHARP),
            (&self.freestyle_edge, edge_flag::EDGE_FREESTYLE),
        ] {
            if flag(values, e) {
                data.e_flag |= bit;
            }
        }
        let crease = number(&self.crease_edge, e);
        if crease > 0.0 {
            data.crease = (crease * 15.0).ceil() as u8;
        }
        let bweight = number(&self.bevel_weight, e);
        if bweight > 0.0 {
            data.bweight = (bweight * 255.0) as u8;
        }
    }

    /// `mesh_render_data_face_flag`
    fn face(&self, f: usize) -> EditLoopData {
        let mut data = EditLoopData::default();
        if self.active_face == Some(f) {
            data.v_flag |= face_flag::ACTIVE;
        }
        if flag(&self.select_poly, f) {
            data.v_flag |= face_flag::SELECTED;
        }
        if flag(&self.freestyle_face, f) {
            data.v_flag |= face_flag::FREESTYLE;
        }
        data
    }
}

/// Which faces of a mesh's block are hidden; empty when none are.
#[must_use]
pub fn hidden_faces(me: &StructRef<'_>, faces: usize) -> Vec<bool> {
    let hide_poly = attribute_values(me, ".hide_poly", 2, "pdata", cd::PROP_BOOL);
    if hide_poly.is_none() { Vec::new() } else { (0..faces).map(|f| flag(&hide_poly, f)).collect() }
}

/// A mesh as the edit mode draws it. Vertices are those of the face corners, then two for each
/// edge without faces, then those without edges.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EditMeshData {
    pub pos: Vec<[f32; 3]>,
    /// Normals of the corners, and those of the mesh's vertices.
    pub nor: Vec<u32>,
    pub vnor: Vec<u32>,
    pub data: Vec<EditLoopData>,
    pub tris: Vec<[u32; 3]>,
    pub lines: Vec<[u32; 2]>,
    /// One for each vertex of the mesh that is shown.
    pub points: Vec<u32>,
    /// In the middle of each face that is shown.
    pub fdots: Vec<([f32; 3], NormalAndFlag)>,
    /// A weight for each of `pos`, when they are shown.
    pub weights: Vec<f32>,
    pub skin_roots: Vec<SkinRoot>,
}

/// `extract_edit_data`, `extract_lines`, `extract_points` and `extract_face_dots`. `mr` has a vertex
/// for each corner; `mode` is what is being selected ([`select_mode`]).
#[must_use]
pub fn extract_edit_mesh(mr: &MeshRenderData<'_, '_>, state: &mut EditState<'_>, mode: i64) -> EditMeshData {
    let mesh: &Mesh<'_> = mr.mesh;
    state.active_face_edges = match state.active_face {
        Some(f) if mode == select_mode::FACE => {
            let edges = mesh.face(f).filter_map(|c| mesh.corner_edges.get(c));
            edges.map(|&e| e.max(0) as usize).collect()
        }
        _ => Vec::new(),
    };
    let state = &*state;
    debug_assert_eq!(mr.layout, VertexLayout::Corner);
    let verts_of_edge = |e: usize| mesh.edges.get(e).map_or([0; 2], |v| v.map(|v| v.max(0) as usize));
    let position = |v: usize| mesh.positions.get(v).copied().unwrap_or_default();

    let mut out = EditMeshData { nor: extract_normals(mr), ..EditMeshData::default() };
    let corners: Vec<(u32, EditLoopData)> = (0..mesh.faces_num())
        .into_par_iter()
        .with_min_len(2048)
        .flat_map_iter(|f| {
            let face = state.face(f);
            mesh.face(f).map(move |c| {
                let mut data = face;
                if let Some(&e) = mesh.corner_edges.get(c) {
                    let e = e.max(0) as usize;
                    state.edge(e, verts_of_edge(e), mode, &mut data);
                }
                let v = mesh.corner_verts.get(c).map_or(0, |&v| v.max(0) as u32);
                state.vert(v as usize, &mut data);
                (v, data)
            })
        })
        .collect();
    out.pos = corners.par_iter().with_min_len(4096).map(|(v, _)| position(*v as usize)).collect();
    out.data = corners.iter().map(|(_, d)| *d).collect();

    // The triangles of faces that are not hidden.
    let offsets = mr.tri_offsets();
    out.tris = (0..mesh.faces_num())
        .filter(|f| !flag(&state.hide_poly, *f))
        .filter_map(|f| {
            let range = *offsets.get(f)? as usize..*offsets.get(f + 1)? as usize;
            mr.corner_tris.get(range)
        })
        .flatten()
        .copied()
        .collect();

    // An edge runs from a corner of the last face that has it, as in a BMesh made of the mesh.
    const NONE: u32 = u32::MAX;
    let mut line_of_edge = vec![[NONE; 2]; mesh.edges.len()];
    let mut first_of_vert = vec![NONE; mesh.positions.len()];
    for f in 0..mesh.faces_num() {
        let face = mesh.face(f);
        for c in face.clone() {
            let next = if c + 1 == face.end { face.start } else { c + 1 };
            if let Some(line) = mesh.corner_edges.get(c).and_then(|&e| line_of_edge.get_mut(e.max(0) as usize)) {
                *line = [c as u32, next as u32];
            }
            if let Some(first) = mesh.corner_verts.get(c).and_then(|&v| first_of_vert.get_mut(v.max(0) as usize))
                && *first == NONE
            {
                *first = c as u32;
            }
        }
    }
    for (e, line) in line_of_edge.iter_mut().enumerate().filter(|(_, l)| **l == [NONE; 2]) {
        let verts = verts_of_edge(e);
        let mut edge = EditLoopData::default();
        state.edge(e, verts, mode, &mut edge);
        let at = out.pos.len() as u32;
        *line = [at, at + 1];
        for (v, i) in verts.into_iter().zip(at..) {
            let mut data = edge;
            state.vert(v, &mut data);
            out.pos.push(position(v));
            out.data.push(data);
            if let Some(first) = first_of_vert.get_mut(v)
                && *first == NONE
            {
                *first = i;
            }
        }
    }
    for (v, first) in first_of_vert.iter_mut().enumerate().filter(|(_, f)| **f == NONE) {
        let mut data = EditLoopData::default();
        state.vert(v, &mut data);
        *first = out.pos.len() as u32;
        out.pos.push(position(v));
        out.data.push(data);
    }
    // What has no face has no normal of a corner.
    out.nor.resize(out.pos.len(), 0);
    out.vnor = vec![0; out.pos.len()];
    for (corner, v) in out.vnor.iter_mut().zip(&mesh.corner_verts[..]) {
        *corner = mr.vert_normals.get((*v).max(0) as usize).map_or(0, |n| normal_convert_i10(*n));
    }

    let shown = |hidden: &Option<AttributeValues<'_>>, i: usize| !flag(hidden, i);
    out.lines = line_of_edge.iter().enumerate().filter(|(e, _)| shown(&state.hide_edge, *e)).map(|(_, l)| *l).collect();
    out.points =
        first_of_vert.iter().enumerate().filter(|(v, _)| shown(&state.hide_vert, *v)).map(|(_, p)| *p).collect();
    out.fdots = (0..mesh.faces_num())
        .filter(|f| shown(&state.hide_poly, *f))
        .map(|f| {
            let face = mesh.face(f);
            let count = face.len().max(1) as f32;
            let mut middle = [0.0f32; 3];
            for c in face {
                let v = mesh.corner_verts.get(c).map_or(0, |&v| v.max(0) as usize);
                middle = blenlib::add_v3(middle, position(v));
            }
            let [x, y, z] = mr.face_normals.get(f).copied().unwrap_or_default();
            let w = if state.active_face == Some(f) {
                -1.0
            } else if flag(&state.select_poly, f) {
                1.0
            } else {
                0.0
            };
            (middle.map(|c| c / count), [x, y, z, w])
        })
        .collect();
    out
}
