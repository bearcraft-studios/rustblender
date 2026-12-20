// SPDX-FileCopyrightText: 2019-2022 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/draw_cache_impl_mesh.cc, draw_cache_extract_mesh.cc and
// draw_cache_extract.hh (v5.3.1): the batches of a mesh (its surface, whole and by material, with
// colours or UVs, and the edges shadows are cast from), made from the arrays the extractors give.

use crate::intern::draw_attributes;
use crate::intern::mesh_extractors::extract_mesh::{MeshRenderData, VertexLayout};
use crate::intern::mesh_extractors::extract_mesh_ibo_lines_adjacency::extract_lines_adjacency;
use crate::intern::mesh_extractors::extract_mesh_ibo_tris::{Tris, extract_tris};
use crate::intern::mesh_extractors::extract_mesh_vbo_attributes::{AttributeData, extract_attribute};
use crate::intern::mesh_extractors::extract_mesh_vbo_lnor::extract_normals;
use crate::intern::mesh_extractors::extract_mesh_vbo_pos::extract_positions;
use blenkernel::Mesh;
use blenloader::BlendFile;
use gpu::mesh_pool::{self, MeshArrays};
use gpu::vertex_format::VertexAttribute;
use gpu::{Batch, BatchBuffers, PrimType};
use rayon::prelude::*;
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// What is wanted of a mesh besides its surface (`DRWBatchFlag`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MeshBatchRequest {
    /// Material slots of the objects using it.
    pub materials: usize,
    /// The active colour attribute, if there is one.
    pub color: bool,
    /// The active UV map, if there is one.
    pub uv: bool,
    /// Edges with adjacency, for shadow volumes.
    pub edge_detection: bool,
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
) -> MeshBatchData<'m> {
    let t0 = Instant::now();
    let (color, uv) = (color.filter(|_| request.color), uv.filter(|_| request.uv));
    let mr = MeshRenderData::new(mesh, request.materials, color.is_some() || uv.is_some());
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
                request: *request,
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

/// Adds the edges shadows are cast from to meshes that have everything else.
pub fn add_edges(
    device: &wgpu::Device,
    file: &BlendFile,
    caches: &mut [(u32, MeshBatchCache)],
) -> Result<CacheStats, String> {
    let t0 = Instant::now();
    let edges: Vec<Option<(Vec<[u32; 4]>, bool)>> = caches
        .par_iter()
        .map(|(b, c)| {
            let mesh = Mesh::read(file.block(*b)?).ok()?;
            Some(extract_lines_adjacency(&MeshRenderData::topology(&mesh, c.layout)))
        })
        .collect();
    let t1 = Instant::now();
    let items: Vec<(Arc<BatchBuffers>, u32, &[u32])> = caches
        .iter()
        .zip(&edges)
        .map(|((_, c), e)| {
            let lines = e.as_ref().map_or(&[][..], |(lines, _)| lines);
            (c.buffers.clone(), c.first_vertex, bytemuck::cast_slice(lines))
        })
        .collect();
    let placed = mesh_pool::upload_indices(device, &items)?;
    for (((_, c), e), (buffers, first)) in caches.iter_mut().zip(&edges).zip(placed) {
        c.request.edge_detection = true;
        let Some((lines, is_manifold)) = e else { continue };
        c.is_manifold = *is_manifold;
        c.edge_detection =
            (!lines.is_empty()).then(|| Batch::new(PrimType::LinesAdjacency, buffers, first, lines.len() as u32 * 4));
    }
    let stats = CacheStats { extract: t1 - t0, upload: t1.elapsed(), ..CacheStats::default() };
    log::debug!("edges of {} meshes extracted in {:?}, uploaded in {:?}", caches.len(), stats.extract, stats.upload);
    Ok(stats)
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
    wanted
        .par_iter()
        .filter_map(|(b, request)| match Mesh::read(file.block(*b)?) {
            Ok(m) => Some((*b, *request, m)),
            Err(e) => {
                log::warn!("{e}");
                None
            }
        })
        .collect()
}

/// Extracts meshes read from `file`, all at once.
#[must_use]
pub fn extract_meshes<'m>(
    file: &BlendFile,
    meshes: &'m [(u32, MeshBatchRequest, Mesh<'_>)],
) -> Vec<(u32, MeshBatchRequest, MeshBatchData<'m>)> {
    meshes
        .par_iter()
        .map(|(b, request, mesh)| {
            let me = file.block(*b).and_then(|b| b.first()).filter(|_| request.color || request.uv);
            let color = me.as_ref().filter(|_| request.color).and_then(draw_attributes::active_color);
            let uv = me.as_ref().filter(|_| request.uv).and_then(draw_attributes::active_uv_map);
            (*b, *request, extract_mesh(mesh, *request, color.as_ref(), uv.as_ref()))
        })
        .collect()
}

/// The batches of mesh blocks, read, extracted and uploaded.
pub fn mesh_caches(
    device: &wgpu::Device,
    file: &BlendFile,
    wanted: &[(u32, MeshBatchRequest)],
) -> Result<(HashMap<u32, MeshBatchCache>, CacheStats), String> {
    let t0 = Instant::now();
    let read = read_meshes(file, wanted);
    let t1 = Instant::now();
    let extracted = extract_meshes(file, &read);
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
