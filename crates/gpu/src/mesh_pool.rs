// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Many meshes in few buffers. The original gives each mesh its own vertex and index buffers, so
//! each mesh costs a draw call on the CPU. Here the positions, normals and indices of meshes are
//! packed one after the other into shared buffers, indices already counted from the start of the
//! buffer, and the draw manager turns runs of meshes in the same buffers into one multi-draw.
//! A mesh too big to share gets buffers of its own, filled straight from its arrays.

use crate::batch::{BatchBuffers, VertexBuffer};
use crate::vertex_format::VertexAttribute;
use rayon::prelude::*;
use std::sync::Arc;

/// Vertices and indices in one shared set of buffers.
const CHUNK_VERTICES: usize = 1 << 20;
const CHUNK_INDICES: usize = 1 << 22;
/// Index ranges start at multiples of this, so a range can be read as triangles (3) and as lines
/// with adjacency (4) by shaders that count primitives from the start of the buffer.
const INDEX_ALIGN: usize = 12;

/// The arrays of one mesh. Indices count from its own first vertex.
#[derive(Debug, Clone, Copy)]
pub struct MeshArrays<'a> {
    pub pos: &'a [[f32; 3]],
    /// Packed normals ([`crate::vertex_format::normal_convert_i10`]).
    pub nor: &'a [u32],
    /// Any number of index arrays (triangles, lines, adjacency).
    pub indices: &'a [&'a [u32]],
    /// More attributes, one value per vertex. A mesh with any has its buffers to itself.
    pub attributes: &'a [(VertexAttribute, &'a [u8])],
}

/// Index data whose primitives may have other numbers besides their vertices.
#[derive(Debug, Clone, Copy)]
pub struct IndexArray<'a> {
    pub data: &'a [u32],
    /// Numbers for each primitive, and how many of the first ones are vertices.
    pub stride: usize,
    pub vertices: usize,
}

impl<'a> IndexArray<'a> {
    /// Nothing but vertices.
    #[must_use]
    pub fn plain(data: &'a [u32]) -> Self {
        Self { data, stride: 1, vertices: 1 }
    }
}

/// Where a mesh went: the buffers and the first index of each of its index arrays.
#[derive(Debug, Clone)]
pub struct MeshAllocation {
    pub buffers: Arc<BatchBuffers>,
    pub first_vertex: u32,
    pub first_index: Vec<u32>,
}

#[derive(Default)]
struct Plan {
    /// Mesh number, its first vertex and its index arrays' first indices.
    meshes: Vec<(usize, usize, Vec<usize>)>,
    vertices: usize,
    indices: usize,
}

fn index_room(m: &MeshArrays<'_>) -> usize {
    m.indices.iter().map(|i| i.len().next_multiple_of(INDEX_ALIGN)).sum()
}

fn plan(meshes: &[MeshArrays<'_>]) -> Vec<Plan> {
    let mut plans: Vec<Plan> = Vec::new();
    let mut shared: Option<Plan> = None;
    for (i, m) in meshes.iter().enumerate() {
        let (nv, ni) = (m.pos.len(), index_room(m));
        let big = nv > CHUNK_VERTICES / 2 || ni > CHUNK_INDICES / 2 || !m.attributes.is_empty();
        let mut p = if big {
            Plan::default()
        } else {
            match shared.take() {
                Some(p) if p.vertices + nv <= CHUNK_VERTICES && p.indices + ni <= CHUNK_INDICES => p,
                full => {
                    plans.extend(full);
                    Plan::default()
                }
            }
        };
        let first_vertex = p.vertices;
        let mut firsts = Vec::with_capacity(m.indices.len());
        for a in m.indices {
            firsts.push(p.indices);
            p.indices += a.len().next_multiple_of(INDEX_ALIGN);
        }
        p.vertices += nv;
        p.meshes.push((i, first_vertex, firsts));
        if big {
            plans.push(p);
        } else {
            shared = Some(p);
        }
    }
    plans.extend(shared);
    plans
}

fn mapped(device: &wgpu::Device, label: &str, bytes: usize, usage: wgpu::BufferUsages) -> wgpu::Buffer {
    // Always filled by who asks for it.
    crate::uploads::add(bytes);
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: (bytes as u64).max(16).next_multiple_of(4),
        usage: usage | wgpu::BufferUsages::STORAGE,
        mapped_at_creation: true,
    })
}

/// Puts `meshes` on the GPU; one allocation per mesh, in order.
pub fn upload(device: &wgpu::Device, meshes: &[MeshArrays<'_>]) -> Result<Vec<MeshAllocation>, String> {
    let mut out: Vec<Option<MeshAllocation>> = vec![None; meshes.len()];
    let limit = device.limits().max_buffer_size;
    for p in plan(meshes) {
        if (p.vertices * 12) as u64 > limit || (p.indices * 4) as u64 > limit {
            return Err("a mesh is bigger than the largest buffer of this GPU".into());
        }
        let pos = mapped(device, "mesh positions", p.vertices * 12, wgpu::BufferUsages::VERTEX);
        let nor = mapped(device, "mesh normals", p.vertices * 4, wgpu::BufferUsages::VERTEX);
        let elem = mapped(device, "mesh indices", p.indices * 4, wgpu::BufferUsages::INDEX);
        {
            let mut pos_map = pos.get_mapped_range_mut(..).map_err(|e| e.to_string())?;
            let mut nor_map = nor.get_mapped_range_mut(..).map_err(|e| e.to_string())?;
            let mut elem_map = elem.get_mapped_range_mut(..).map_err(|e| e.to_string())?;
            for (i, first, firsts) in &p.meshes {
                let Some(m) = meshes.get(*i) else { continue };
                let bytes: &[u8] = bytemuck::cast_slice(m.pos);
                if !bytes.is_empty() {
                    pos_map.slice(first * 12..first * 12 + bytes.len()).copy_from_slice(bytes);
                }
                let n = m.nor.len().min(m.pos.len());
                let bytes: &[u8] = bytemuck::cast_slice(m.nor.get(..n).unwrap_or(&[]));
                if !bytes.is_empty() {
                    nor_map.slice(first * 4..first * 4 + bytes.len()).copy_from_slice(bytes);
                }
                for (a, at) in m.indices.iter().zip(firsts) {
                    if a.is_empty() {
                        continue;
                    }
                    let mut dst = elem_map.slice(at * 4..(at + a.len()) * 4);
                    if *first == 0 {
                        dst.copy_from_slice(bytemuck::cast_slice(a));
                    } else {
                        let base = *first as u32;
                        let moved: Vec<u32> = if a.len() < 1 << 14 {
                            a.iter().map(|v| v + base).collect()
                        } else {
                            a.par_iter().map(|v| v + base).collect()
                        };
                        dst.copy_from_slice(bytemuck::cast_slice(&moved));
                    }
                }
            }
        }
        pos.unmap();
        nor.unmap();
        elem.unmap();
        let mut verts = vec![
            VertexBuffer { buffer: pos, attribute: VertexAttribute::new("pos", wgpu::VertexFormat::Float32x3) },
            VertexBuffer {
                buffer: nor,
                attribute: VertexAttribute::new("nor", wgpu::VertexFormat::Uint32).alias("lnor").alias("vnor"),
            },
        ];
        // Only a mesh on its own has these, so they start at its first vertex too.
        let extra = p.meshes.first().and_then(|(i, ..)| meshes.get(*i)).map_or(&[][..], |m| m.attributes);
        for (attribute, bytes) in extra {
            let buffer = mapped(device, "mesh attribute", bytes.len(), wgpu::BufferUsages::VERTEX);
            if !bytes.is_empty() {
                let mut map = buffer.get_mapped_range_mut(..).map_err(|e| e.to_string())?;
                map.slice(0..bytes.len()).copy_from_slice(bytes);
            }
            buffer.unmap();
            verts.push(VertexBuffer { buffer, attribute: attribute.clone() });
        }
        let buffers = BatchBuffers::new(verts, Some(elem));
        for (i, first, firsts) in p.meshes {
            if let Some(slot) = out.get_mut(i) {
                *slot = Some(MeshAllocation {
                    buffers: buffers.clone(),
                    first_vertex: first as u32,
                    first_index: firsts.iter().map(|f| *f as u32).collect(),
                });
            }
        }
    }
    out.into_iter().collect::<Option<Vec<_>>>().ok_or_else(|| "a mesh was not placed".to_owned())
}

/// Puts more index arrays of meshes that are on the GPU already in buffers of their own: for each
/// the mesh's buffers, its first vertex in them and the indices. Meshes next to each other that
/// share their buffers share the new one too. Gives the buffers to draw with and the first index.
pub fn upload_indices(
    device: &wgpu::Device,
    items: &[(Arc<BatchBuffers>, u32, IndexArray<'_>)],
) -> Result<Vec<(Arc<BatchBuffers>, u32)>, String> {
    let limit = device.limits().max_buffer_size;
    let mut out = Vec::with_capacity(items.len());
    for group in items.chunk_by(|a, b| Arc::ptr_eq(&a.0, &b.0)) {
        let Some((shared, ..)) = group.first() else { continue };
        let firsts: Vec<usize> = group
            .iter()
            .scan(0, |at, (_, _, a)| {
                let first = *at;
                *at += a.data.len().next_multiple_of(INDEX_ALIGN);
                Some(first)
            })
            .collect();
        let total = firsts.last().zip(group.last()).map_or(0, |(f, (_, _, a))| f + a.data.len());
        if (total * 4) as u64 > limit {
            return Err("a mesh has more edges than the largest buffer of this GPU holds".into());
        }
        let elem = mapped(device, "mesh edges", total * 4, wgpu::BufferUsages::INDEX);
        {
            let mut map = elem.get_mapped_range_mut(..).map_err(|e| e.to_string())?;
            for ((_, base, a), at) in group.iter().zip(&firsts) {
                if a.data.is_empty() {
                    continue;
                }
                let mut dst = map.slice(at * 4..(at + a.data.len()) * 4);
                if *base == 0 {
                    dst.copy_from_slice(bytemuck::cast_slice(a.data));
                } else {
                    let mut moved = a.data.to_vec();
                    for primitive in moved.chunks_mut(a.stride.max(1)) {
                        primitive.iter_mut().take(a.vertices).for_each(|v| *v += base);
                    }
                    dst.copy_from_slice(bytemuck::cast_slice(&moved));
                }
            }
        }
        elem.unmap();
        let buffers = BatchBuffers::new(shared.verts.clone(), Some(elem));
        out.extend(firsts.iter().map(|f| (buffers.clone(), *f as u32)));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_meshes_share_and_big_ones_do_not() {
        let pos = vec![[0.0f32; 3]; 24];
        let big = vec![[0.0f32; 3]; CHUNK_VERTICES];
        let idx: Vec<u32> = (0..36).collect();
        let adj: Vec<u32> = (0..20).collect();
        let arrays: [&[u32]; 2] = [&idx, &adj];
        let small = MeshArrays { pos: &pos, nor: &[], indices: &arrays, attributes: &[] };
        let large = MeshArrays { pos: &big, nor: &[], indices: &arrays, attributes: &[] };
        let p = plan(&[small, large, small]);
        assert_eq!(p.len(), 2);
        // The big one alone, then the two small ones together, at aligned indices.
        assert_eq!(p[0].meshes, vec![(1, 0, vec![0, 36])]);
        assert_eq!(p[1].meshes, vec![(0, 0, vec![0, 36]), (2, 24, vec![60, 96])]);
        assert_eq!(p[1].vertices, 48);
    }

    #[test]
    fn ten_thousand_cubes_fit_one_chunk() {
        let pos = vec![[0.0f32; 3]; 24];
        let idx: Vec<u32> = (0..36).collect();
        let arrays: [&[u32]; 1] = [&idx];
        let meshes = vec![MeshArrays { pos: &pos, nor: &[], indices: &arrays, attributes: &[] }; 10_000];
        assert_eq!(plan(&meshes).len(), 1);
    }
}
