// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/GPU_batch.hh, GPU_primitive.hh and intern/gpu_batch.cc (v5.3.1):
// what a draw call reads, vertex buffers by attribute name and an index buffer, with the range of
// them to draw.
//
// Unlike the original, the buffers are shared: batches of many meshes live in the same few
// buffers (`mesh_pool`), so that draws which differ only in their range become one multi-draw.

use crate::vertex_format::VertexAttribute;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// `GPUPrimType`, as far as it is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrimType {
    Points,
    Lines,
    LineStrip,
    Tris,
    TriStrip,
    /// Lines with the corner opposite to them on each side; only read by shaders that expand them.
    LinesAdjacency,
}

impl PrimType {
    /// `indices_per_primitive`, `None` for strips.
    #[must_use]
    pub fn indices_per_primitive(self) -> Option<u32> {
        match self {
            PrimType::Points => Some(1),
            PrimType::Lines => Some(2),
            PrimType::Tris => Some(3),
            PrimType::LinesAdjacency => Some(4),
            PrimType::LineStrip | PrimType::TriStrip => None,
        }
    }

    #[must_use]
    pub fn topology(self) -> wgpu::PrimitiveTopology {
        match self {
            PrimType::Points => wgpu::PrimitiveTopology::PointList,
            PrimType::Lines | PrimType::LinesAdjacency => wgpu::PrimitiveTopology::LineList,
            PrimType::LineStrip => wgpu::PrimitiveTopology::LineStrip,
            PrimType::Tris => wgpu::PrimitiveTopology::TriangleList,
            PrimType::TriStrip => wgpu::PrimitiveTopology::TriangleStrip,
        }
    }
}

/// One vertex buffer.
#[derive(Debug, Clone)]
pub struct VertexBuffer {
    pub buffer: wgpu::Buffer,
    pub attribute: VertexAttribute,
}

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn next_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

/// The buffers batches are ranges of.
#[derive(Debug)]
pub struct BatchBuffers {
    pub(crate) id: u64,
    pub verts: Vec<VertexBuffer>,
    /// 32-bit indices.
    pub elem: Option<wgpu::Buffer>,
}

impl BatchBuffers {
    #[must_use]
    pub fn new(verts: Vec<VertexBuffer>, elem: Option<wgpu::Buffer>) -> Arc<Self> {
        Arc::new(Self { id: next_id(), verts, elem })
    }

    #[must_use]
    pub fn attribute(&self, name: &str) -> Option<&VertexBuffer> {
        self.verts.iter().find(|v| v.attribute.has_name(name))
    }
}

/// `gpu::Batch`: a range of vertices or indices, and how they form primitives.
#[derive(Debug, Clone)]
pub struct Batch {
    pub(crate) id: u64,
    pub prim: PrimType,
    pub buffers: Arc<BatchBuffers>,
    /// First index (or vertex, without an index buffer) and how many.
    pub first: u32,
    pub len: u32,
}

impl Batch {
    #[must_use]
    pub fn new(prim: PrimType, buffers: Arc<BatchBuffers>, first: u32, len: u32) -> Self {
        Self { id: next_id(), prim, buffers, first, len }
    }

    /// A batch without buffers, for shaders that make their vertices from the vertex index.
    #[must_use]
    pub fn procedural(prim: PrimType, vertex_len: u32) -> Self {
        Self::new(prim, BatchBuffers::new(Vec::new(), None), 0, vertex_len)
    }

    #[must_use]
    pub fn is_indexed(&self) -> bool {
        self.buffers.elem.is_some()
    }

    /// Tells one batch from another.
    #[must_use]
    pub fn id(&self) -> u64 {
        self.id
    }
}

/// `GPU_batch_draw_expanded_parameter_get`: first vertex and vertex count when each primitive of
/// `input` becomes `output_count` primitives of `output`.
#[must_use]
pub fn draw_expanded_parameters(
    input: PrimType,
    output: PrimType,
    first: u32,
    len: u32,
    output_count: u32,
) -> Option<(u32, u32)> {
    let per_output = output.indices_per_primitive()?;
    let per_input = input.indices_per_primitive();
    let prim_first = first / per_input.unwrap_or(1);
    let prim_len = match per_input {
        Some(n) => len / n,
        None => len.saturating_sub(1),
    };
    Some((prim_first * per_output * output_count, prim_len * per_output * output_count))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expansion_counts_primitives() {
        // 5 edges with adjacency starting at edge 2, two triangles each.
        assert_eq!(draw_expanded_parameters(PrimType::LinesAdjacency, PrimType::Tris, 8, 20, 2), Some((12, 30)));
        assert_eq!(draw_expanded_parameters(PrimType::Tris, PrimType::Tris, 3, 6, 2), Some((6, 12)));
        assert_eq!(draw_expanded_parameters(PrimType::Tris, PrimType::TriStrip, 3, 6, 2), None);
    }
}
