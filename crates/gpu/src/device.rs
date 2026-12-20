// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The GPU device and what it can do (the job of the original's `gpu_context.cc` and
//! `gpu_capabilities.cc`), and an offscreen target that can be read back.

use crate::pipeline_cache::DiskPipelineCache;
use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// Optional abilities of the device; each has a fallback where the code needs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capabilities {
    /// 32-bit float depth with 8-bit stencil, or 24-bit where that is missing.
    pub depth_stencil: wgpu::TextureFormat,
    /// Clip planes in the vertex shader; without them the fragment shader discards.
    pub clip_distances: bool,
    pub dual_source_blending: bool,
    /// Indirect draws may start at any instance. Without it the draws are made on the CPU.
    pub indirect_first_instance: bool,
    /// Vertex shaders can read storage buffers.
    pub vertex_storage: bool,
    pub clamp_to_border: bool,
    pub timestamps: bool,
    /// Depth textures can be copied. wgpu copies only colours on OpenGL, without an error.
    pub depth_copies: bool,
}

impl Capabilities {
    fn of(adapter: &wgpu::Adapter, device: &wgpu::Device) -> Self {
        let f = device.features();
        let down = adapter.get_downlevel_capabilities();
        Self {
            depth_stencil: if f.contains(wgpu::Features::DEPTH32FLOAT_STENCIL8) {
                wgpu::TextureFormat::Depth32FloatStencil8
            } else {
                wgpu::TextureFormat::Depth24PlusStencil8
            },
            clip_distances: f.contains(wgpu::Features::CLIP_DISTANCES),
            dual_source_blending: f.contains(wgpu::Features::DUAL_SOURCE_BLENDING),
            indirect_first_instance: f.contains(wgpu::Features::INDIRECT_FIRST_INSTANCE)
                && down
                    .flags
                    .contains(wgpu::DownlevelFlags::INDIRECT_EXECUTION | wgpu::DownlevelFlags::COMPUTE_SHADERS),
            vertex_storage: down.flags.contains(wgpu::DownlevelFlags::VERTEX_STORAGE),
            clamp_to_border: f.contains(wgpu::Features::ADDRESS_MODE_CLAMP_TO_BORDER),
            timestamps: f.contains(wgpu::Features::TIMESTAMP_QUERY),
            depth_copies: adapter.get_info().backend != wgpu::Backend::Gl,
        }
    }
}

/// The optional features asked for when the adapter has them.
const WANTED_FEATURES: wgpu::Features = wgpu::Features::DEPTH32FLOAT_STENCIL8
    .union(wgpu::Features::CLIP_DISTANCES)
    .union(wgpu::Features::DUAL_SOURCE_BLENDING)
    .union(wgpu::Features::INDIRECT_FIRST_INSTANCE)
    .union(wgpu::Features::ADDRESS_MODE_CLAMP_TO_BORDER)
    .union(wgpu::Features::FLOAT32_FILTERABLE)
    .union(wgpu::Features::TIMESTAMP_QUERY);

/// The GPU device.
pub struct Gpu {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    /// Compiled pipelines kept on disk between starts (Vulkan only), when a folder was given.
    pub pipeline_cache: Option<DiskPipelineCache>,
    pub caps: Capabilities,
    /// How long bringing the device up took.
    pub start: GpuStartTimings,
}

/// The steps of bringing a GPU device up.
#[derive(Debug, Clone, Copy, Default)]
pub struct GpuStartTimings {
    pub instance: Duration,
    pub adapter: Duration,
    pub device: Duration,
    /// Loading the pipeline cache from disk.
    pub cache: Duration,
}

impl Gpu {
    /// A device with no window (tests, captures, benchmarks). `WGPU_BACKEND` picks backends;
    /// otherwise one backend is brought up at a time, in order of preference, so start-up pays
    /// for one driver, not every driver on the machine.
    pub fn headless() -> Result<Gpu, String> {
        Gpu::headless_cached(None)
    }

    /// As [`Gpu::headless`], with compiled pipelines cached in `cache_dir` between starts.
    pub fn headless_cached(cache_dir: Option<&Path>) -> Result<Gpu, String> {
        let t = Instant::now();
        if std::env::var_os("WGPU_BACKEND").is_some() {
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
            return Gpu::create(instance, None, cache_dir, t.elapsed());
        }
        let mut last = String::from("no GPU backend");
        for backends in [wgpu::Backends::VULKAN, wgpu::Backends::METAL, wgpu::Backends::DX12, wgpu::Backends::GL] {
            let t = Instant::now();
            let mut desc = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
            desc.backends = backends;
            let instance = wgpu::Instance::new(desc);
            match Gpu::create(instance, None, cache_dir, t.elapsed()) {
                Ok(gpu) => return Ok(gpu),
                Err(e) => last = e,
            }
        }
        Err(last)
    }

    /// A device that can draw into `surface`, made from `instance`.
    pub fn for_surface(instance: wgpu::Instance, surface: &wgpu::Surface<'_>) -> Result<Gpu, String> {
        Gpu::create(instance, Some(surface), None, Duration::ZERO)
    }

    /// As [`Gpu::for_surface`], with compiled pipelines cached in `cache_dir` between starts.
    pub fn for_surface_cached(
        instance: wgpu::Instance,
        surface: &wgpu::Surface<'_>,
        cache_dir: Option<&Path>,
    ) -> Result<Gpu, String> {
        Gpu::create(instance, Some(surface), cache_dir, Duration::ZERO)
    }

    fn create(
        instance: wgpu::Instance,
        surface: Option<&wgpu::Surface<'_>>,
        cache_dir: Option<&Path>,
        instance_time: Duration,
    ) -> Result<Gpu, String> {
        let t = Instant::now();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: surface,
            apply_limit_buckets: false,
        }))
        .map_err(|e| format!("no GPU: {e}"))?;
        let adapter_time = t.elapsed();
        let info = adapter.get_info();
        log::info!("GPU: {} ({:?}), driver {} {}", info.name, info.backend, info.driver, info.driver_info);
        let t = Instant::now();
        let mut wanted = WANTED_FEATURES;
        wanted.set(wgpu::Features::PIPELINE_CACHE, cache_dir.is_some());
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("blendercraft"),
            required_features: adapter.features() & wanted,
            required_limits: adapter.limits(),
            memory_hints: wgpu::MemoryHints::Performance,
            ..Default::default()
        }))
        .map_err(|e| format!("the GPU's device: {e}"))?;
        device.on_uncaptured_error(std::sync::Arc::new(|e| log::error!("GPU error: {e}")));
        let device_time = t.elapsed();
        let t = Instant::now();
        let pipeline_cache = cache_dir.and_then(|dir| DiskPipelineCache::load(&device, &info, dir));
        let start =
            GpuStartTimings { instance: instance_time, adapter: adapter_time, device: device_time, cache: t.elapsed() };
        let caps = Capabilities::of(&adapter, &device);
        Ok(Gpu { instance, adapter, device, queue, pipeline_cache, caps, start })
    }

    #[must_use]
    pub fn describe(&self) -> String {
        let i = self.adapter.get_info();
        format!("{} ({:?})", i.name, i.backend)
    }

    /// Saves newly compiled pipelines to the cache on disk (a no-op without a cache).
    pub fn save_pipeline_cache(&self) {
        if let Some(c) = &self.pipeline_cache
            && let Err(e) = c.save()
        {
            log::warn!("could not save the pipeline cache: {e}");
        }
    }
}

/// An offscreen output texture for headless frames.
pub struct Offscreen {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub size: (u32, u32),
}

impl Offscreen {
    #[must_use]
    pub fn new(gpu: &Gpu, w: u32, h: u32, format: wgpu::TextureFormat) -> Offscreen {
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("offscreen"),
            size: wgpu::Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        Offscreen { texture, view, size: (w.max(1), h.max(1)) }
    }

    /// Reads the texture back: 4 bytes a pixel, rows top to bottom.
    pub fn read_rgba(&self, gpu: &Gpu) -> Result<Vec<u8>, String> {
        let (width, height) = self.size;
        let row = width as usize * 4;
        let padded = row.div_ceil(256) * 256;
        let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: (padded * height as usize) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder =
            gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("readback") });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded as u32),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );
        gpu.queue.submit([encoder.finish()]);
        let (tx, rx) = mpsc::channel();
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        gpu.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        rx.recv().map_err(|e| e.to_string())?.map_err(|e| e.to_string())?;
        let view = buffer.slice(..).get_mapped_range().map_err(|e| e.to_string())?;
        let mut out = Vec::with_capacity(row * height as usize);
        for chunk in view.chunks(padded.max(1)) {
            out.extend_from_slice(chunk.get(..row).unwrap_or(chunk));
        }
        drop(view);
        buffer.unmap();
        Ok(out)
    }
}

/// Waits for all submitted GPU work.
pub fn wait_idle(gpu: &Gpu) -> Result<(), String> {
    gpu.device.poll(wgpu::PollType::wait_indefinitely()).map(|_| ()).map_err(|e| e.to_string())
}
