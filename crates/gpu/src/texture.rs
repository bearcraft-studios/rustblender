// SPDX-FileCopyrightText: 2022 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/GPU_texture.hh, GPU_texture_pool.hh and the `Texture` wrappers of
// draw/intern/DRW_gpu_wrapper.hh (v5.3.1): textures with their views, sampler states, and a pool
// that hands out frame-sized textures and takes them back.

use std::collections::HashMap;

/// A texture and the views the draw code needs of it.
#[derive(Debug, Clone)]
pub struct Texture {
    pub raw: wgpu::Texture,
    /// The whole texture: what a frame buffer attaches.
    pub view: wgpu::TextureView,
    /// What a shader samples: the depth of a depth-stencil texture, else the same as `view`.
    pub sampled: wgpu::TextureView,
    /// The stencil values as integers, for textures that have them.
    pub stencil: Option<wgpu::TextureView>,
    /// One view per level, when there is more than one.
    pub mips: Vec<wgpu::TextureView>,
    pub size: (u32, u32),
    pub format: wgpu::TextureFormat,
}

/// What a texture is for, as usages of the original.
pub const USAGE_SHADER_READ: wgpu::TextureUsages = wgpu::TextureUsages::TEXTURE_BINDING;
pub const USAGE_ATTACHMENT: wgpu::TextureUsages = wgpu::TextureUsages::RENDER_ATTACHMENT;
/// Read, attach and copy both ways (`GPU_TEXTURE_USAGE_GENERAL` without shader writes).
pub const USAGE_GENERAL: wgpu::TextureUsages =
    USAGE_SHADER_READ.union(USAGE_ATTACHMENT).union(wgpu::TextureUsages::COPY_SRC).union(wgpu::TextureUsages::COPY_DST);

impl Texture {
    #[must_use]
    pub fn new_2d(
        device: &wgpu::Device,
        label: &str,
        format: wgpu::TextureFormat,
        size: (u32, u32),
        usage: wgpu::TextureUsages,
        mip_levels: u32,
    ) -> Texture {
        Self::create(device, label, format, size, None, usage, mip_levels)
    }

    /// A 2D array texture with `layers` layers; at least two, or OpenGL takes it for one without
    /// layers.
    #[must_use]
    pub fn new_2d_array(
        device: &wgpu::Device,
        label: &str,
        format: wgpu::TextureFormat,
        size: (u32, u32),
        layers: u32,
        usage: wgpu::TextureUsages,
    ) -> Texture {
        Self::create(device, label, format, size, Some(layers), usage, 1)
    }

    fn create(
        device: &wgpu::Device,
        label: &str,
        format: wgpu::TextureFormat,
        size: (u32, u32),
        layers: Option<u32>,
        usage: wgpu::TextureUsages,
        mip_levels: u32,
    ) -> Texture {
        let size = (size.0.max(1), size.1.max(1));
        // No more levels than the size has.
        let levels = mip_levels.clamp(1, 32 - size.0.max(size.1).leading_zeros());
        let raw = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: size.0,
                height: size.1,
                depth_or_array_layers: layers.map_or(1, |n| n.max(2)),
            },
            mip_level_count: levels,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        });
        let dimension = layers.map(|_| wgpu::TextureViewDimension::D2Array);
        let view = |aspect: wgpu::TextureAspect, mip: Option<u32>| {
            raw.create_view(&wgpu::TextureViewDescriptor {
                label: Some(label),
                dimension,
                aspect,
                base_mip_level: mip.unwrap_or(0),
                mip_level_count: mip.map(|_| 1),
                ..Default::default()
            })
        };
        let whole = view(wgpu::TextureAspect::All, None);
        let sampled = if format.has_depth_aspect() && format.has_stencil_aspect() {
            view(wgpu::TextureAspect::DepthOnly, None)
        } else {
            whole.clone()
        };
        let stencil = (format.has_depth_aspect() && format.has_stencil_aspect())
            .then(|| view(wgpu::TextureAspect::StencilOnly, None));
        let mips = if levels > 1 {
            (0..levels).map(|m| view(wgpu::TextureAspect::All, Some(m))).collect()
        } else {
            Vec::new()
        };
        Texture { view: whole, sampled, stencil, mips, size, format, raw }
    }

    /// Writes `layer` of level 0 from tightly packed rows, bottom row first.
    pub fn update(&self, queue: &wgpu::Queue, layer: u32, data: &[u8]) {
        let bytes = self.format.block_copy_size(None).unwrap_or(4);
        crate::uploads::add(data.len());
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.raw,
                mip_level: 0,
                origin: wgpu::Origin3d { x: 0, y: 0, z: layer },
                aspect: wgpu::TextureAspect::All,
            },
            data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(self.size.0 * bytes),
                rows_per_image: Some(self.size.1),
            },
            wgpu::Extent3d { width: self.size.0, height: self.size.1, depth_or_array_layers: 1 },
        );
    }

    /// One level as a texture of its own, to attach or to sample alone (`mip_view`).
    #[must_use]
    pub fn mip_view(&self, level: u32) -> wgpu::TextureView {
        self.mips.get(level as usize).cloned().unwrap_or_else(|| self.view.clone())
    }
}

/// `GPUSamplerExtendMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ExtendMode {
    #[default]
    Extend,
    Repeat,
    MirroredRepeat,
    /// Transparent black outside. Without `Capabilities::clamp_to_border` it samples as `Extend`, and the
    /// shader has to leave out what is outside.
    ClampToBorder,
}

/// `GPUSamplerState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SamplerState {
    pub linear: bool,
    pub mipmap: bool,
    pub extend_x: ExtendMode,
    pub extend_yz: ExtendMode,
}

impl SamplerState {
    /// Nearest texel, edge colour outside (`default_sampler`).
    pub const DEFAULT: Self =
        Self { linear: false, mipmap: false, extend_x: ExtendMode::Extend, extend_yz: ExtendMode::Extend };
    pub const LINEAR: Self = Self { linear: true, ..Self::DEFAULT };
    /// Linear within and between levels.
    pub const LINEAR_MIPMAP: Self = Self { linear: true, mipmap: true, ..Self::DEFAULT };

    pub(crate) fn create(self, device: &wgpu::Device, clamp_to_border: bool) -> wgpu::Sampler {
        let mode = |e: ExtendMode| match e {
            ExtendMode::Extend => wgpu::AddressMode::ClampToEdge,
            ExtendMode::Repeat => wgpu::AddressMode::Repeat,
            ExtendMode::MirroredRepeat => wgpu::AddressMode::MirrorRepeat,
            ExtendMode::ClampToBorder if clamp_to_border => wgpu::AddressMode::ClampToBorder,
            ExtendMode::ClampToBorder => wgpu::AddressMode::ClampToEdge,
        };
        let border = [self.extend_x, self.extend_yz].contains(&ExtendMode::ClampToBorder) && clamp_to_border;
        let filter = if self.linear { wgpu::FilterMode::Linear } else { wgpu::FilterMode::Nearest };
        device.create_sampler(&wgpu::SamplerDescriptor {
            label: None,
            address_mode_u: mode(self.extend_x),
            address_mode_v: mode(self.extend_yz),
            address_mode_w: mode(self.extend_yz),
            mag_filter: filter,
            min_filter: filter,
            mipmap_filter: if self.linear && self.mipmap {
                wgpu::MipmapFilterMode::Linear
            } else {
                wgpu::MipmapFilterMode::Nearest
            },
            border_color: border.then_some(wgpu::SamplerBorderColor::TransparentBlack),
            ..Default::default()
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct PoolKey {
    format: wgpu::TextureFormat,
    size: (u32, u32),
    usage: wgpu::TextureUsages,
}

/// Textures that only live for part of a frame, reused from frame to frame
/// (`gpu::TexturePool`).
#[derive(Debug, Default)]
pub struct TexturePool {
    free: HashMap<PoolKey, Vec<(Texture, u32)>>,
}

/// Frames a free texture is kept for.
const POOL_KEEP_FRAMES: u32 = 8;

impl TexturePool {
    pub fn acquire_2d(
        &mut self,
        device: &wgpu::Device,
        label: &str,
        size: (u32, u32),
        format: wgpu::TextureFormat,
        usage: wgpu::TextureUsages,
    ) -> Texture {
        let size = (size.0.max(1), size.1.max(1));
        let key = PoolKey { format, size, usage };
        match self.free.get_mut(&key).and_then(Vec::pop) {
            Some((t, _)) => t,
            None => Texture::new_2d(device, label, format, size, usage, 1),
        }
    }

    pub fn release(&mut self, t: Texture) {
        let key = PoolKey { format: t.format, size: t.size, usage: t.raw.usage() };
        self.free.entry(key).or_default().push((t, 0));
    }

    /// Once per frame: frees what nothing has asked for in a while.
    pub fn reset(&mut self) {
        self.free.retain(|_, list| {
            list.retain_mut(|(_, age)| {
                *age += 1;
                *age <= POOL_KEEP_FRAMES
            });
            !list.is_empty()
        });
    }
}
