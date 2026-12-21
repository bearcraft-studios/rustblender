// SPDX-FileCopyrightText: 2019-2022 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/draw_cache_impl_mesh.cc, draw_cache_extract_mesh.cc and
// draw_cache_extract.hh (v5.3.1): the batches of a mesh (its surface, whole and by material, with
// colours or UVs, and the edges shadows are cast from), made from the arrays the extractors give.

use crate::intern::draw_attributes;
use crate::intern::mesh_extractors::extract_mesh::{MeshRenderData, VertexLayout};
use crate::intern::mesh_extractors::extract_mesh_ibo_lines::{
    LINE_STRIDE, LINE_VERTICES, LOOSE_EDGE, LooseGeometry, extract_lines, extract_loose,
};
use crate::intern::mesh_extractors::extract_mesh_ibo_lines_adjacency::extract_lines_adjacency;
use crate::intern::mesh_extractors::extract_mesh_ibo_tris::{Tris, extract_tris};
use crate::intern::mesh_extractors::extract_mesh_vbo_attributes::{AttributeData, extract_attribute};
use crate::intern::mesh_extractors::extract_mesh_vbo_edit_data::{
    EditMeshData, EditState, extract_edit_mesh, hidden_faces,
};
use crate::intern::mesh_extractors::extract_mesh_vbo_lnor::extract_normals;
use crate::intern::mesh_extractors::extract_mesh_vbo_pos::extract_positions;
use crate::intern::mesh_extractors::extract_mesh_vbo_weights::{extract_skin_roots, extract_weights};
use blenkernel::Mesh;
use blenkernel::mesh_geometry::mesh_geometry;
use blenkernel::scene::{EvaluatedAttributeMap, EvaluatedMeshes};
use blenloader::{BlendFile, StructRef};
use gpu::batch::VertexBuffer;
use gpu::mesh_pool::{self, IndexArray, MeshArrays};
use gpu::vertex_format::VertexAttribute;
use gpu::{Batch, BatchBuffers, PrimType};
use rayon::prelude::*;
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use wgpu::util::DeviceExt;

/// What is wanted of a mesh besides its surface (`DRWBatchFlag`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MeshBatchRequest {
    /// Material slots of the objects using it.
    pub materials: usize,
    /// The active colour attribute, if there is one.
    pub color: bool,
    /// The active UV map, if there is one.
    pub uv: bool,
    /// Edges with adjacency, for shadow volumes and outlines.
    pub edge_detection: bool,
    /// Edges of faces as lines, for wireframes.
    pub wires: bool,
    /// What has no faces: loose edges, and the points of a mesh without edges.
    pub loose: bool,
    /// Without the faces that are hidden, for a mesh in edit mode.
    pub visible_only: bool,
    /// What the edit mode shows, for this kind of selection (`ToolSettings.selectmode`); 0 for a
    /// mesh that is not being edited.
    pub edit_mode: i64,
    /// Weights of the active vertex group in edit mode, and which vertices without one are marked.
    pub weights: Option<i64>,
}

impl MeshBatchRequest {
    /// A request that covers both.
    #[must_use]
    pub fn union(self, o: Self) -> Self {
        Self {
            materials: self.materials.max(o.materials),
            color: self.color || o.color,
            uv: self.uv || o.uv,
            edge_detection: self.edge_detection || o.edge_detection,
            wires: self.wires || o.wires,
            loose: self.loose || o.loose,
            visible_only: self.visible_only || o.visible_only,
            edit_mode: if o.edit_mode != 0 { o.edit_mode } else { self.edit_mode },
            weights: o.weights.or(self.weights),
        }
    }

    #[must_use]
    pub fn covers(self, o: Self) -> bool {
        self.union(o) == self
    }
}

/// How long the parts of an extraction took.
#[derive(Debug, Default, Clone, Copy)]
pub struct ExtractTimings {
    /// Normals and triangles.
    pub geometry: Duration,
    /// Vertex and index arrays.
    pub buffers: Duration,
    pub adjacency: Duration,
}

/// The arrays of one mesh, ready to go to the GPU.
#[derive(Debug, Clone)]
pub struct MeshBatchData<'a> {
    pub pos: Cow<'a, [[f32; 3]]>,
    pub nor: Vec<u32>,
    pub tris: Tris,
    /// Lines with adjacency, and whether the mesh is manifold.
    pub edge_detection: Option<(Vec<[u32; 4]>, bool)>,
    pub color: Option<AttributeData>,
    pub uv: Option<AttributeData>,
    pub layout: VertexLayout,
    pub bounds: Option<([f32; 3], [f32; 3])>,
    pub timings: ExtractTimings,
}

/// Extracts what `request` asks for. `color` and `uv` are the mesh's active ones.
#[must_use]
pub fn extract_mesh<'m>(
    mesh: &'m Mesh<'_>,
    request: MeshBatchRequest,
    color: Option<&draw_attributes::MeshAttribute<'_>>,
    uv: Option<&draw_attributes::MeshAttribute<'_>>,
    hide_poly: Vec<bool>,
) -> MeshBatchData<'m> {
    let t0 = Instant::now();
    let (color, uv) = (color.filter(|_| request.color), uv.filter(|_| request.uv));
    let mut mr = MeshRenderData::new(mesh, request.materials, color.is_some() || uv.is_some());
    mr.hide_poly = hide_poly;
    let geometry = t0.elapsed();
    let t1 = Instant::now();
    let pos = extract_positions(&mr);
    let nor = extract_normals(&mr);
    let tris = extract_tris(&mr);
    let color = color.and_then(|a| extract_attribute(mesh, a));
    let uv = uv.and_then(|a| extract_attribute(mesh, a));
    let bounds = MeshRenderData::bounds(mesh);
    let buffers = t1.elapsed();
    let t2 = Instant::now();
    let edge_detection = request.edge_detection.then(|| extract_lines_adjacency(&mr));
    MeshBatchData {
        pos,
        nor,
        tris,
        edge_detection,
        color,
        uv,
        layout: mr.layout,
        bounds,
        timings: ExtractTimings { geometry, buffers, adjacency: t2.elapsed() },
    }
}

/// `MeshBatchCache`: a mesh's batches. Each is a range of the same buffers.
#[derive(Debug, Clone)]
pub struct MeshBatchCache {
    pub request: MeshBatchRequest,
    /// All triangles, `None` for a mesh without any.
    pub surface: Option<Batch>,
    /// The triangles of each material slot, `None` for slots without any.
    pub surface_per_mat: Vec<Option<Batch>>,
    /// Edges with adjacency (`DRW_cache_mesh_edge_detection_get`).
    pub edge_detection: Option<Batch>,
    pub is_manifold: bool,
    /// Edges of faces (`wire_edges`), in numbers of three each (see extract_mesh_ibo_lines.rs).
    pub wires: Option<Batch>,
    /// Edges without faces, in the same form, and points of a mesh without edges.
    pub loose_edges: Option<Batch>,
    pub loose_points: Option<Batch>,
    pub edit: Option<EditMeshBatches>,
    /// Whether the buffers have a colour (`ac`) and a UV map (`au`).
    pub has_color: bool,
    pub has_uv: bool,
    pub bounds: Option<([f32; 3], [f32; 3])>,
    pub vertices: usize,
    pub triangles: usize,
    layout: VertexLayout,
    /// Where its vertices are.
    buffers: Arc<BatchBuffers>,
    first_vertex: u32,
}

/// Puts extracted meshes on the GPU.
pub fn upload_meshes(
    device: &wgpu::Device,
    meshes: &[(MeshBatchRequest, MeshBatchData<'_>)],
) -> Result<Vec<MeshBatchCache>, String> {
    let attributes: Vec<Vec<(VertexAttribute, &[u8])>> = meshes
        .iter()
        .map(|(_, m)| {
            let one = |name: &str, d: &'_ Option<AttributeData>| -> Option<(VertexAttribute, usize)> {
                d.as_ref().map(|d| (VertexAttribute::new(name, d.format), d.bytes.len()))
            };
            let color = one("ac", &m.color).zip(m.color.as_ref()).map(|((a, _), d)| (a, &d.bytes[..]));
            let uv = one("au", &m.uv).zip(m.uv.as_ref()).map(|((a, _), d)| (a, &d.bytes[..]));
            color.into_iter().chain(uv).collect()
        })
        .collect();
    let indices: Vec<Vec<&[u32]>> = meshes
        .iter()
        .map(|(_, m)| {
            let mut v: Vec<&[u32]> = vec![&m.tris.indices];
            if let Some((lines, _)) = &m.edge_detection {
                v.push(bytemuck::cast_slice(lines));
            }
            v
        })
        .collect();
    let arrays: Vec<MeshArrays<'_>> = meshes
        .iter()
        .zip(&indices)
        .zip(&attributes)
        .map(|(((_, m), indices), attributes)| MeshArrays { pos: &m.pos, nor: &m.nor, indices, attributes })
        .collect();
    let placed = mesh_pool::upload(device, &arrays)?;
    Ok(meshes
        .iter()
        .zip(placed)
        .map(|((request, m), at)| {
            let tris_first = at.first_index.first().copied().unwrap_or(0);
            let range = |r: &std::ops::Range<u32>| {
                (!r.is_empty())
                    .then(|| Batch::new(PrimType::Tris, at.buffers.clone(), tris_first + r.start, r.end - r.start))
            };
            let all = range(&(0..m.tris.indices.len() as u32));
            MeshBatchCache {
                // Lines for overlays are added later (`add_lines`).
                request: MeshBatchRequest { wires: false, loose: false, edit_mode: 0, weights: None, ..*request },
                wires: None,
                loose_edges: None,
                loose_points: None,
                edit: None,
                surface_per_mat: m.tris.materials.iter().map(range).collect(),
                edge_detection: m.edge_detection.as_ref().zip(at.first_index.get(1)).and_then(|((lines, _), first)| {
                    (!lines.is_empty()).then(|| {
                        Batch::new(PrimType::LinesAdjacency, at.buffers.clone(), *first, lines.len() as u32 * 4)
                    })
                }),
                is_manifold: m.edge_detection.as_ref().is_some_and(|(_, manifold)| *manifold),
                has_color: m.color.is_some(),
                has_uv: m.uv.is_some(),
                bounds: m.bounds,
                vertices: m.pos.len(),
                triangles: m.tris.indices.len() / 3,
                surface: all,
                layout: m.layout,
                first_vertex: at.first_vertex,
                buffers: at.buffers,
            }
        })
        .collect())
}

/// Lines of one mesh that `add_lines` makes.
#[derive(Default)]
struct MeshLines {
    edge_detection: Option<(Vec<[u32; 4]>, bool)>,
    wires: Option<Vec<[u32; LINE_STRIDE]>>,
    loose: Option<LooseGeometry>,
    edit: Option<EditMeshData>,
}

/// Adds the lines `wanted` has to meshes whose surfaces are there already: edges shadows are cast
/// from and outlines are made of, wires and what has no faces.
pub fn add_lines(
    device: &wgpu::Device,
    file: &BlendFile,
    evaluated: &EvaluatedMeshes,
    caches: &mut [(u32, MeshBatchCache)],
    wanted: &[MeshBatchRequest],
) -> Result<CacheStats, String> {
    let t0 = Instant::now();
    let made: Vec<MeshLines> = caches
        .par_iter()
        .zip(wanted)
        .map(|((b, c), want)| {
            let mut lines = MeshLines::default();
            let has = c.request;
            let Some(mesh) = read_mesh(file, evaluated, *b) else { return lines };
            let (edges, wires) = (want.edge_detection && !has.edge_detection, want.wires && !has.wires);
            if edges || wires {
                let mr = MeshRenderData::topology(&mesh, c.layout, edges);
                lines.edge_detection = edges.then(|| extract_lines_adjacency(&mr));
                lines.wires = wires.then(|| extract_lines(&mr));
            }
            lines.loose = (want.loose && !has.loose).then(|| extract_loose(&mesh));
            if want.edit_mode != 0
                && (want.edit_mode != has.edit_mode || (want.weights.is_some() && want.weights != has.weights))
                && let Some(block) = file.block(*b)
                && let Some(me) = block.first()
            {
                let mut mr = MeshRenderData::new(&mesh, 1, true);
                if mr.vert_normals.is_empty() {
                    mr.vert_normals = mesh_geometry(&mesh, false).vert_normals;
                }
                let mut edit = extract_edit_mesh(&mr, &mut EditState::read(&me), want.edit_mode);
                if let Some(alert) = want.weights {
                    edit.weights = extract_weights(block, &me, &mesh, alert);
                    edit.weights.resize(edit.pos.len(), 0.0);
                }
                edit.skin_roots = extract_skin_roots(&me, &mesh);
                lines.edit = Some(edit);
            }
            lines
        })
        .collect();
    let t1 = Instant::now();
    let upload = |data: &dyn Fn(&MeshLines) -> IndexArray<'_>| {
        let items: Vec<_> =
            caches.iter().zip(&made).map(|((_, c), m)| (c.buffers.clone(), c.first_vertex, data(m))).collect();
        mesh_pool::upload_indices(device, &items)
    };
    let edges = upload(&|m| {
        IndexArray::plain(m.edge_detection.as_ref().map_or(&[][..], |(lines, _)| bytemuck::cast_slice(lines)))
    })?;
    let wires = upload(&|m| IndexArray {
        data: m.wires.as_ref().map_or(&[][..], |lines| bytemuck::cast_slice(lines)),
        stride: LINE_STRIDE,
        vertices: LINE_VERTICES,
    })?;
    let loose = upload_loose(device, &made);
    for ((((((_, c), m), want), edges), wires), (loose_edges, loose_points)) in
        caches.iter_mut().zip(&made).zip(wanted).zip(edges).zip(wires).zip(loose)
    {
        if let Some(edit) = &m.edit {
            c.request.edit_mode = want.edit_mode;
            c.request.weights = want.weights;
            c.edit = Some(EditMeshBatches::upload(device, edit));
        }
        if let Some((lines, is_manifold)) = &m.edge_detection {
            let (buffers, first) = edges;
            c.request.edge_detection = true;
            c.is_manifold = *is_manifold;
            c.edge_detection = (!lines.is_empty())
                .then(|| Batch::new(PrimType::LinesAdjacency, buffers, first, lines.len() as u32 * 4));
        }
        if let Some(lines) = &m.wires {
            let (buffers, first) = wires;
            c.request.wires = true;
            // Counted as if there were two numbers to a line, as in any batch of lines.
            c.wires = (!lines.is_empty())
                .then(|| Batch::new(PrimType::Lines, buffers, first / LINE_STRIDE as u32 * 2, lines.len() as u32 * 2));
        }
        if m.loose.is_some() {
            c.request.loose = true;
            (c.loose_edges, c.loose_points) = (loose_edges, loose_points);
        }
    }
    let stats = CacheStats { extract: t1 - t0, upload: t1.elapsed(), ..CacheStats::default() };
    log::debug!("lines of {} meshes extracted in {:?}, uploaded in {:?}", caches.len(), stats.extract, stats.upload);
    Ok(stats)
}

/// What the edit mode draws of a mesh.
#[derive(Debug, Clone)]
pub struct EditMeshBatches {
    pub tris: Option<Batch>,
    pub lines: Option<Batch>,
    /// The mesh's vertices.
    pub points: Option<Batch>,
    /// The triangles' corners, with their normals, and the vertices with theirs.
    pub corners: Option<Batch>,
    pub vert_normals: Option<Batch>,
    /// The middles of faces: their normals are four floats, the last one saying what is selected.
    pub fdots: Option<Batch>,
    /// The triangles with a weight for each corner, when weights are shown.
    pub weights: Option<Batch>,
    pub skin_roots: Option<Batch>,
}

impl EditMeshBatches {
    fn upload(device: &wgpu::Device, m: &EditMeshData) -> Self {
        let buffer = |label: &'static str, contents: &[u8], usage: wgpu::BufferUsages| {
            // A buffer of no size cannot be bound.
            let contents = if contents.is_empty() { &[0u8; 16][..] } else { contents };
            let usage = usage | wgpu::BufferUsages::STORAGE;
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents, usage })
        };
        let vertex = |name: &str, format, contents: &[u8]| VertexBuffer {
            buffer: buffer("edit mesh", contents, wgpu::BufferUsages::VERTEX),
            attribute: VertexAttribute::new(name, format),
        };
        let u32x1 = wgpu::VertexFormat::Uint32;
        let pos = vertex("pos", wgpu::VertexFormat::Float32x3, bytemuck::cast_slice(&m.pos));
        let data = vertex("data", u32x1, bytemuck::cast_slice(&m.data));
        let nor = vertex("nor", u32x1, bytemuck::cast_slice(&m.nor));
        let vnor = vertex("nor", u32x1, bytemuck::cast_slice(&m.vnor));
        let batch = |prim, verts: &[&VertexBuffer], index: &[u32]| {
            let elem = buffer("edit mesh indices", bytemuck::cast_slice(index), wgpu::BufferUsages::INDEX);
            let buffers = BatchBuffers::new(verts.iter().map(|v| (*v).clone()).collect(), Some(elem));
            (!index.is_empty()).then(|| Batch::new(prim, buffers, 0, index.len() as u32))
        };
        let with_corners = [&pos, &nor, &data];
        let (dots, dot_normals): (Vec<[f32; 3]>, Vec<[f32; 4]>) = m.fdots.iter().copied().unzip();
        let dots_verts = vec![
            vertex("pos", wgpu::VertexFormat::Float32x3, bytemuck::cast_slice(&dots)),
            vertex("nor", wgpu::VertexFormat::Float32x4, bytemuck::cast_slice(&dot_normals)),
        ];
        let weight = vertex("weight", wgpu::VertexFormat::Float32, bytemuck::cast_slice(&m.weights));
        let roots = vec![vertex("pos", wgpu::VertexFormat::Float32x4, bytemuck::cast_slice(&m.skin_roots))];
        Self {
            weights: (!m.weights.is_empty())
                .then(|| batch(PrimType::Tris, &[&pos, &nor, &weight], m.tris.as_flattened()))
                .flatten(),
            skin_roots: (!m.skin_roots.is_empty())
                .then(|| Batch::new(PrimType::Points, BatchBuffers::new(roots, None), 0, m.skin_roots.len() as u32)),
            tris: batch(PrimType::Tris, &with_corners, m.tris.as_flattened()),
            lines: batch(PrimType::Lines, &with_corners, m.lines.as_flattened()),
            points: batch(PrimType::Points, &with_corners, &m.points),
            corners: batch(PrimType::Points, &with_corners, m.tris.as_flattened()),
            vert_normals: batch(PrimType::Points, &[&pos, &vnor], &m.points),
            fdots: (!dots.is_empty())
                .then(|| Batch::new(PrimType::Points, BatchBuffers::new(dots_verts, None), 0, dots.len() as u32)),
        }
    }
}

/// Puts what has no faces into one set of buffers: each mesh's edges and points.
fn upload_loose(device: &wgpu::Device, made: &[MeshLines]) -> Vec<(Option<Batch>, Option<Batch>)> {
    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut elem: Vec<[u32; LINE_STRIDE]> = Vec::new();
    let mut ranges = Vec::with_capacity(made.len());
    for m in made {
        let empty = LooseGeometry::default();
        let loose = m.loose.as_ref().unwrap_or(&empty);
        let (first_line, first) = (elem.len() as u32, pos.len() as u32);
        pos.extend_from_slice(&loose.edges);
        let lines = loose.edges.len() as u32 / 2;
        elem.extend((0..lines).map(|i| [first + 2 * i, first + 2 * i + 1, LOOSE_EDGE]));
        let first_point = pos.len() as u32;
        pos.extend_from_slice(&loose.points);
        ranges.push((first_line, lines, first_point, loose.points.len() as u32));
    }
    if pos.is_empty() {
        return vec![(None, None); made.len()];
    }
    let buffer = |label: &'static str, contents: &[u8], usage: wgpu::BufferUsages| {
        let usage = usage | wgpu::BufferUsages::STORAGE;
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents, usage })
    };
    let verts = buffer("loose vertices", bytemuck::cast_slice(&pos), wgpu::BufferUsages::VERTEX);
    if elem.is_empty() {
        elem.push([0; LINE_STRIDE]);
    }
    let elem = buffer("loose edges", bytemuck::cast_slice(&elem), wgpu::BufferUsages::INDEX);
    let attribute =
        |name: &str, format| VertexBuffer { buffer: verts.clone(), attribute: VertexAttribute::new(name, format) };
    // They have no normals; the shader does not look at those, but something has to be bound.
    let verts = vec![attribute("pos", wgpu::VertexFormat::Float32x3), attribute("nor", wgpu::VertexFormat::Uint32)];
    let buffers = BatchBuffers::new(verts, Some(elem));
    let batch = |prim, first, len| (len != 0).then(|| Batch::new(prim, buffers.clone(), first, len));
    ranges
        .into_iter()
        .map(|(line, lines, point, points)| {
            (batch(PrimType::Lines, line * 2, lines * 2), batch(PrimType::Points, point, points))
        })
        .collect()
}

/// Timings and sizes of getting meshes ready to draw.
#[derive(Debug, Clone, Copy, Default)]
pub struct CacheStats {
    pub meshes: usize,
    pub vertices: usize,
    pub triangles: usize,
    /// Reading meshes out of the file (parallel over meshes).
    pub read: Duration,
    /// Normals, triangles and vertex arrays (parallel over meshes and inside each).
    pub extract: Duration,
    pub upload: Duration,
}

/// Reads mesh blocks from the file, with what they are wanted for. Unreadable ones are left out.
#[must_use]
pub fn read_meshes<'a>(
    file: &'a BlendFile,
    wanted: &[(u32, MeshBatchRequest)],
) -> Vec<(u32, MeshBatchRequest, Mesh<'a>)> {
    static NONE: std::sync::LazyLock<EvaluatedMeshes> = std::sync::LazyLock::new(EvaluatedMeshes::default);
    read_meshes_with(file, &NONE, wanted)
}

/// The same, where a key of `evaluated` is that mesh in place of a block.
#[must_use]
pub fn read_meshes_with<'a>(
    file: &'a BlendFile,
    evaluated: &'a EvaluatedMeshes,
    wanted: &[(u32, MeshBatchRequest)],
) -> Vec<(u32, MeshBatchRequest, Mesh<'a>)> {
    wanted.par_iter().filter_map(|(b, request)| Some((*b, *request, read_mesh(file, evaluated, *b)?))).collect()
}

/// An evaluated mesh, or the block's, borrowed where it can be.
fn read_mesh<'a>(file: &'a BlendFile, evaluated: &'a EvaluatedMeshes, key: u32) -> Option<Mesh<'a>> {
    if let Some(m) = evaluated.get(&key) {
        return Some(borrowed(m));
    }
    match Mesh::read(file.block(key)?) {
        Ok(m) => Some(m),
        Err(e) => {
            log::warn!("{e}");
            None
        }
    }
}

/// A mesh whose arrays are `m`'s.
fn borrowed<'a>(m: &'a Mesh<'_>) -> Mesh<'a> {
    Mesh {
        name: m.name.clone(),
        block: m.block,
        positions: Cow::Borrowed(&*m.positions),
        edges: Cow::Borrowed(&*m.edges),
        face_offsets: Cow::Borrowed(&*m.face_offsets),
        corner_verts: Cow::Borrowed(&*m.corner_verts),
        corner_edges: Cow::Borrowed(&*m.corner_edges),
        sharp_faces: m.sharp_faces.clone(),
        material_indices: m.material_indices.as_deref().map(Cow::Borrowed),
        materials: m.materials.clone(),
        sharp_edges: m.sharp_edges.clone(),
        custom_normals: m.custom_normals.as_deref().map(Cow::Borrowed),
        format: m.format,
    }
}

/// The faces `request` leaves out.
fn hidden(request: MeshBatchRequest, me: Option<&StructRef<'_>>, mesh: &Mesh<'_>) -> Vec<bool> {
    me.filter(|_| request.visible_only).map(|me| hidden_faces(me, mesh.faces_num())).unwrap_or_default()
}

/// Extracts meshes read from `file`, all at once.
#[must_use]
pub fn extract_meshes<'m>(
    file: &BlendFile,
    meshes: &'m [(u32, MeshBatchRequest, Mesh<'_>)],
) -> Vec<(u32, MeshBatchRequest, MeshBatchData<'m>)> {
    extract_meshes_with(file, &EvaluatedAttributeMap::default(), meshes)
}

/// The same, where a key of `evaluated` has the colours and UV maps of that evaluated mesh in place of
/// those of a block.
#[must_use]
pub fn extract_meshes_with<'m>(
    file: &BlendFile,
    evaluated: &EvaluatedAttributeMap,
    meshes: &'m [(u32, MeshBatchRequest, Mesh<'_>)],
) -> Vec<(u32, MeshBatchRequest, MeshBatchData<'m>)> {
    meshes
        .par_iter()
        .map(|(b, request, mesh)| {
            // `mesh_render_data_create`'s colour and UV lookups, in the mesh the cache was made of.
            if let Some(attrs) = evaluated.get(b) {
                let color = draw_attributes::active_color_evaluated(attrs).filter(|_| request.color);
                let uv = draw_attributes::active_uv_map_evaluated(attrs).filter(|_| request.uv);
                return (*b, *request, extract_mesh(mesh, *request, color.as_ref(), uv.as_ref(), Vec::new()));
            }
            let me =
                file.block(*b).and_then(|b| b.first()).filter(|_| request.color || request.uv || request.visible_only);
            let color = me.as_ref().filter(|_| request.color).and_then(draw_attributes::active_color);
            let uv = me.as_ref().filter(|_| request.uv).and_then(draw_attributes::active_uv_map);
            (
                *b,
                *request,
                extract_mesh(mesh, *request, color.as_ref(), uv.as_ref(), hidden(*request, me.as_ref(), mesh)),
            )
        })
        .collect()
}

/// The batches of mesh blocks, read, extracted and uploaded.
pub fn mesh_caches(
    device: &wgpu::Device,
    file: &BlendFile,
    evaluated: &EvaluatedMeshes,
    attributes: &EvaluatedAttributeMap,
    wanted: &[(u32, MeshBatchRequest)],
) -> Result<(HashMap<u32, MeshBatchCache>, CacheStats), String> {
    let t0 = Instant::now();
    let read = read_meshes_with(file, evaluated, wanted);
    let t1 = Instant::now();
    let extracted = extract_meshes_with(file, attributes, &read);
    let t2 = Instant::now();
    let sum = |f: fn(&ExtractTimings) -> Duration| extracted.iter().map(|(_, _, d)| f(&d.timings)).sum::<Duration>();
    log::debug!(
        "{} meshes read in {:?}, extracted in {:?} (over all threads: geometry {:?}, buffers {:?}, edges {:?})",
        read.len(),
        t1 - t0,
        t2 - t1,
        sum(|t| t.geometry),
        sum(|t| t.buffers),
        sum(|t| t.adjacency)
    );
    let (blocks, data): (Vec<u32>, Vec<_>) = extracted.into_iter().map(|(b, r, d)| (b, (r, d))).unzip();
    let caches = upload_meshes(device, &data)?;
    log::debug!("uploaded in {:?}", t2.elapsed());
    let stats = CacheStats {
        meshes: caches.len(),
        vertices: caches.iter().map(|c| c.vertices).sum(),
        triangles: caches.iter().map(|c| c.triangles).sum(),
        read: t1 - t0,
        extract: t2 - t1,
        upload: t2.elapsed(),
    };
    Ok((blocks.into_iter().zip(caches).collect(), stats))
}
