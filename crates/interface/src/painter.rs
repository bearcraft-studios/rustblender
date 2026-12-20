// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Draws a [`DrawList`] into a picture: one pipeline, one draw call for each clip rectangle.

use crate::Target;
use crate::list::{Color, DrawList, GlyphQuad, Item};
use blenfont::Fonts;
use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

/// How far the region's pixels are moved, so that edges on whole pixels round the same everywhere
/// (`wmOrtho2_region_pixelspace`).
const PIXEL_SHIFT: f32 = 0.01;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct View {
    size: [f32; 2],
    shift: f32,
    checker_size: f32,
    checker_dark: f32,
    checker_light: f32,
    _pad: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GlyphData {
    position: [i32; 4],
    color: Color,
    size: [i32; 2],
    offset: i32,
    flags: u32,
}

/// The pixels of glyphs on the GPU, one after another.
struct Texels {
    buffer: wgpu::Buffer,
    data: Vec<u8>,
    /// How much of `data` the GPU has.
    sent: usize,
    /// Where each glyph starts, by its number.
    starts: Vec<Option<u32>>,
}

impl Texels {
    fn new(device: &wgpu::Device, data: Vec<u8>, starts: Vec<Option<u32>>) -> Texels {
        let size = (data.len() * 2).next_power_of_two().max(1 << 18) as u64;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ui glyphs' pixels"),
            size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Texels { buffer, data, sent: 0, starts }
    }

    /// Where a glyph's pixels start; they are added if they are new.
    fn start(&mut self, fonts: &Fonts, g: &GlyphQuad) -> u32 {
        let i = g.glyph.0 as usize;
        if let Some(Some(start)) = self.starts.get(i) {
            return *start;
        }
        let start = self.data.len() as u32;
        if let Some(glyph) = fonts.glyph_by_id(g.glyph) {
            self.data.extend_from_slice(&glyph.bitmap);
        }
        // Whole words, so that what comes later never writes where this is.
        self.data.resize(self.data.len().next_multiple_of(4), 0);
        if self.starts.len() <= i {
            self.starts.resize(i + 1, None);
        }
        if let Some(s) = self.starts.get_mut(i) {
            *s = Some(start);
        }
        start
    }

    fn send(&mut self, gpu: Target<'_>) {
        if self.data.len() as u64 > self.buffer.size() {
            *self = Texels::new(gpu.device, std::mem::take(&mut self.data), std::mem::take(&mut self.starts));
        }
        if let Some(new) = self.data.get(self.sent..).filter(|d| !d.is_empty()) {
            gpu.queue.write_buffer(&self.buffer, self.sent as u64, new);
            self.sent = self.data.len();
        }
    }
}

pub struct ListPainter {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    texels: Texels,
}

impl ListPainter {
    /// For pictures of `format`, which must not convert colours (no sRGB format).
    #[must_use]
    pub fn new(gpu: Target<'_>, format: wgpu::TextureFormat) -> ListPainter {
        let device = gpu.device;
        let entry =
            |binding: u32, visibility: wgpu::ShaderStages, ty: wgpu::BufferBindingType| wgpu::BindGroupLayoutEntry {
                binding,
                visibility,
                ty: wgpu::BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None },
                count: None,
            };
        let both = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let read = wgpu::BufferBindingType::Storage { read_only: true };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ui list"),
            entries: &[
                entry(0, both, wgpu::BufferBindingType::Uniform),
                entry(1, both, read),
                entry(2, both, read),
                entry(3, wgpu::ShaderStages::VERTEX, read),
                entry(4, wgpu::ShaderStages::FRAGMENT, read),
            ],
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ui list"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/ui_list.wgsl").into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ui list"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ui list"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 4,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![0 => Uint32],
                })],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    // `GPU_BLEND_ALPHA`.
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: gpu.pipeline_cache,
        });
        ListPainter { pipeline, layout, texels: Texels::new(device, Vec::new(), Vec::new()) }
    }

    /// Draws `list` into `view`, over what is there or over the colour `clear` (as it is: this
    /// one is not multiplied with its opacity).
    pub fn draw(
        &mut self,
        gpu: Target<'_>,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: (u32, u32),
        clear: Option<Color>,
        list: &DrawList,
        fonts: &Fonts,
    ) {
        let glyphs: Vec<GlyphData> = list
            .glyphs
            .iter()
            .map(|g| GlyphData {
                position: g.position,
                color: g.color,
                size: g.size,
                offset: self.texels.start(fonts, g) as i32,
                flags: g.shadow | g.channels << 4,
            })
            .collect();
        self.texels.send(gpu);
        let constants = View {
            size: [size.0 as f32, size.1 as f32],
            shift: PIXEL_SHIFT,
            checker_size: 8.0,
            checker_dark: 100.0 / 255.0,
            checker_light: 160.0 / 255.0,
            _pad: [0.0; 2],
        };
        let buffer = |bytes: &[u8], least: usize, usage: wgpu::BufferUsages| {
            let empty = vec![0u8; least];
            let contents = if bytes.is_empty() { empty.as_slice() } else { bytes };
            gpu.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("ui list"), contents, usage })
        };
        let storage = wgpu::BufferUsages::STORAGE;
        let view_buffer = buffer(bytemuck::bytes_of(&constants), 32, wgpu::BufferUsages::UNIFORM);
        let widgets = buffer(bytemuck::cast_slice(&list.widgets), size_of::<crate::list::Widget>(), storage);
        let glyphs = buffer(bytemuck::cast_slice(&glyphs), size_of::<GlyphData>(), storage);
        let solids = buffer(bytemuck::cast_slice(&list.solids), size_of::<crate::list::Solid>(), storage);
        let items: Vec<u32> = list.items.iter().map(|i: &Item| i.0).collect();
        let items = buffer(bytemuck::cast_slice(&items), 4, wgpu::BufferUsages::VERTEX);
        let entries: Vec<wgpu::BindGroupEntry<'_>> = [&view_buffer, &widgets, &glyphs, &solids, &self.texels.buffer]
            .into_iter()
            .zip(0..)
            .map(|(b, binding)| wgpu::BindGroupEntry { binding, resource: b.as_entire_binding() })
            .collect();
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ui list"),
            layout: &self.layout,
            entries: &entries,
        });

        let load = clear.map_or(wgpu::LoadOp::Load, |c| {
            let [r, g, b, a] = c.map(f64::from);
            wgpu::LoadOp::Clear(wgpu::Color { r, g, b, a })
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("ui list"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load, store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.set_vertex_buffer(0, items.slice(..));
        let end = list.items.len();
        let first = [(0usize, None)];
        let cuts: Vec<_> = first.iter().chain(&list.clips).copied().collect();
        for (i, (from, rect)) in cuts.iter().enumerate() {
            let to = cuts.get(i + 1).map_or(end, |c| c.0);
            let (w, h) = (size.0 as i32, size.1 as i32);
            let [x0, x1, y0, y1] = rect.unwrap_or([0, w, 0, h]);
            let (x0, x1, y0, y1) = (x0.clamp(0, w), x1.clamp(0, w), y0.clamp(0, h), y1.clamp(0, h));
            if *from >= to || x1 <= x0 || y1 <= y0 {
                continue;
            }
            // The GPU counts rows from the top.
            pass.set_scissor_rect(x0 as u32, (h - y1) as u32, (x1 - x0) as u32, (y1 - y0) as u32);
            pass.draw(0..6, *from as u32..to as u32);
        }
    }
}
