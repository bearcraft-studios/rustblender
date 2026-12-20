// SPDX-FileCopyrightText: 2017-2022 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/draw_pointcloud.cc and draw_cache_impl_pointcloud.cc
// (v5.3.1): points drawn as little domes that always face the view. The original's strip of seven
// vertices and a break per point is five triangles here (wgpu has no break without an index
// buffer). Gaussian splats, a kind of point cloud of their own, are not ported.

use super::draw_attributes::attribute_values;
use blenkernel::customdata::cd;

use blenloader::BlendFile;
use gpu::batch::VertexBuffer;
use gpu::vertex_format::VertexAttribute;
use gpu::{Batch, BatchBuffers, PrimType};
use wgpu::util::DeviceExt;

/// `OB_POINTCLOUD`.
pub const OB_POINTCLOUD: i64 = 28;
/// Triangles each point is drawn with (`DRW_POINTCLOUD_STRIP_TILE_SIZE` vertices in a strip).
pub const TRIS_PER_POINT: u32 = 5;

/// `pointcloud_extract_position_and_radius`: a point's place and radius.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PointCloudData {
    pub pos_rad: Vec<[f32; 4]>,
    pub bounds: Option<([f32; 3], [f32; 3])>,
}

impl PointCloudData {
    /// Reads point cloud block `data`. `None` for other data and for Gaussian splats.
    #[must_use]
    pub fn read(file: &BlendFile, data: u32) -> Option<Self> {
        let block = file.block(data).filter(|b| b.bhead().code_str() == "PT")?;
        let pt = block.first()?;
        const GSPLAT: i64 = 1;
        if pt.int("type") == Some(GSPLAT) {
            log::warn!("{}: Gaussian splats are not drawn yet", block.id_name());
            return None;
        }
        let n = usize::try_from(pt.int("totpoint")?).ok()?;
        let member = if pt.has("pdata_legacy") { "pdata_legacy" } else { "pdata" };
        const POINT: i64 = 0;
        let positions = attribute_values(&pt, "position", POINT, member, cd::PROP_FLOAT3)?;
        let radii = attribute_values(&pt, "radius", POINT, member, cd::PROP_FLOAT);
        let pos_rad: Vec<[f32; 4]> = (0..n)
            .map_while(|i| {
                let [x, y, z] = positions.get::<[f32; 3]>(i)?;
                Some([x, y, z, radii.as_ref().map_or(Some(0.01), |r| r.get::<f32>(i))?])
            })
            .collect();
        let bounds = pos_rad.iter().fold(None, |b: Option<([f32; 3], [f32; 3])>, p| {
            let at = |f: fn(f32, f32) -> f32| [f(p[0], p[3]), f(p[1], p[3]), f(p[2], p[3])];
            let (lo, hi) = (at(|c, r| c - r), at(|c, r| c + r));
            let Some((a, z)) = b else { return Some((lo, hi)) };
            let join = |x: [f32; 3], y: [f32; 3], f: fn(f32, f32) -> f32| [f(x[0], y[0]), f(x[1], y[1]), f(x[2], y[2])];
            Some((join(a, lo, f32::min), join(z, hi, f32::max)))
        });
        Some(Self { pos_rad, bounds })
    }

    /// `pointcloud_surface_get`.
    #[must_use]
    pub fn upload(&self, device: &wgpu::Device) -> PointCloudBatchCache {
        let surface = (!self.pos_rad.is_empty()).then(|| {
            let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("point cloud"),
                contents: bytemuck::cast_slice(&self.pos_rad),
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::VERTEX,
            });
            let attribute = VertexAttribute::new("pos", wgpu::VertexFormat::Float32x4).alias("pos_rad");
            let buffers = BatchBuffers::new(vec![VertexBuffer { buffer, attribute }], None);
            Batch::new(PrimType::Points, buffers, 0, self.pos_rad.len() as u32)
        });
        PointCloudBatchCache { surface, bounds: self.bounds }
    }
}

/// `PointCloudBatchCache`.
#[derive(Debug, Clone)]
pub struct PointCloudBatchCache {
    pub surface: Option<Batch>,
    pub bounds: Option<([f32; 3], [f32; 3])>,
}
