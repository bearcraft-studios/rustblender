// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After the offscreen regions of source/blender/windowmanager/intern/wm_draw.cc (v5.3.1).

//! Drawing a window of regions: every region has a picture of its own, drawn again only when
//! something in it changed, and the window is put together from the pictures and the frame
//! between them.
//!
//! Knows nothing of editors: the caller says where pictures go and what the frame looks like.

use crate::Target;
use bytemuck::{Pod, Zeroable};
use std::collections::HashMap;
use std::hash::Hash;
use std::ops::Range;
use wgpu::util::DeviceExt;

/// What region pictures are stored as: display values, blended as such.
pub const PICTURE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// How an engine that works in linear light writes into them.
pub const PICTURE_LINEAR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// A rectangle or ring of the frame. Rectangles are xmin, xmax, ymin, ymax in window pixels, y up;
/// colours display values with plain (not premultiplied) opacity.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Shape {
    pub rect: [f32; 4],
    pub color: [f32; 4],
    /// Borders: their reach in pixels, then the part of it that is border on straight sides.
    /// Outlines: line width and corner radius in pixels.
    pub params: [f32; 4],
}

/// A colour in 0..255 display values as [`Shape`] takes it.
#[must_use]
pub fn color(c: [u8; 4]) -> [f32; 4] {
    c.map(|v| f32::from(v) / 255.0)
}

/// Where a region's picture goes.
#[derive(Clone, Copy, Debug)]
pub struct Placed<K> {
    pub key: K,
    /// First pixel and size, y up.
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    /// Blended over what is there.
    pub blend: bool,
}

/// A region's picture.
pub struct Picture {
    pub size: (u32, u32),
    /// To draw display values into.
    pub view: wgpu::TextureView,
    /// To draw linear light into.
    pub linear: wgpu::TextureView,
    bind_group: wgpu::BindGroup,
}

/// The frame's shapes, in drawing order.
#[derive(Clone, Default)]
pub struct Frame {
    pub borders: Vec<Shape>,
    pub outlines: Vec<Shape>,
}

/// Puts windows together; keeps the regions' pictures, by the caller's key for each region.
pub struct WindowPainter<K> {
    picture: [wgpu::RenderPipeline; 2],
    border: wgpu::RenderPipeline,
    outline: wgpu::RenderPipeline,
    window_layout: wgpu::BindGroupLayout,
    picture_layout: wgpu::BindGroupLayout,
    pictures: HashMap<K, Picture>,
}

impl<K: Copy + Eq + Hash> WindowPainter<K> {
    /// For windows of `format`, which must not convert colours (no sRGB format).
    #[must_use]
    pub fn new(gpu: Target<'_>, format: wgpu::TextureFormat) -> WindowPainter<K> {
        let device = gpu.device;
        let window_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ui window"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let picture_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ui picture"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            }],
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ui frame"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/ui_frame.wgsl").into()),
        });
        let layout = |label: &str, groups: &[Option<&wgpu::BindGroupLayout>]| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(label),
                bind_group_layouts: groups,
                immediate_size: 0,
            })
        };
        let shapes = layout("ui shapes", &[Some(&window_layout)]);
        let pictures = layout("ui pictures", &[Some(&window_layout), Some(&picture_layout)]);
        let cache = gpu.pipeline_cache;
        let pipeline = |name: &str, layout: &wgpu::PipelineLayout, blend: Option<wgpu::BlendState>| {
            let (vs, fs) = (format!("vs_{name}"), format!("fs_{name}"));
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(name),
                layout: Some(layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some(vs.as_str()),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: size_of::<Shape>() as u64,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4],
                    })],
                },
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleStrip,
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(fs.as_str()),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })],
                }),
                multiview_mask: None,
                cache,
            })
        };
        let over = Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        WindowPainter {
            picture: [pipeline("picture", &pictures, None), pipeline("picture", &pictures, over)],
            border: pipeline("border", &shapes, over),
            outline: pipeline("outline", &shapes, over),
            window_layout,
            picture_layout,
            pictures: HashMap::new(),
        }
    }

    /// The picture of a region, made when there is none of its size. `true` with it: it is new,
    /// so all of it has to be drawn.
    pub fn picture(&mut self, gpu: Target<'_>, key: K, width: u32, height: u32) -> (&Picture, bool) {
        let size = (width.max(1), height.max(1));
        let fresh = self.pictures.get(&key).is_none_or(|p| p.size != size);
        if fresh {
            self.pictures.remove(&key);
        }
        let layout = &self.picture_layout;
        let p = self.pictures.entry(key).or_insert_with(|| new_picture(gpu, layout, size));
        (p, fresh)
    }

    /// Forgets the pictures of regions that are gone.
    pub fn retain(&mut self, keep: impl Fn(&K) -> bool) {
        self.pictures.retain(|k, _| keep(k));
    }

    /// The memory the pictures take on the GPU, in bytes.
    #[must_use]
    pub fn picture_bytes(&self) -> u64 {
        self.pictures.values().map(|p| u64::from(p.size.0) * u64::from(p.size.1) * 4).sum()
    }

    /// Puts the window together in `output`: the pictures in order, then the frame. Only the
    /// pixels of `damage` (first pixel and size, y up) when given.
    pub fn compose(
        &self,
        gpu: Target<'_>,
        output: &wgpu::TextureView,
        (width, height): (u32, u32),
        placed: &[Placed<K>],
        frame: &Frame,
        damage: Option<[u32; 4]>,
    ) -> wgpu::SubmissionIndex {
        let device = gpu.device;
        let uniform = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ui window"),
            contents: bytemuck::cast_slice(&[width as f32, height as f32, 0.0, 0.0]),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let window = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ui window"),
            layout: &self.window_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() }],
        });
        let mut shapes: Vec<Shape> = placed
            .iter()
            .map(|p| Shape {
                rect: [p.x as f32, p.x as f32 + p.width as f32, p.y as f32, p.y as f32 + p.height as f32],
                color: [1.0; 4],
                params: [0.0; 4],
            })
            .collect();
        let mut add = |list: &[Shape]| -> Range<u32> {
            let start = shapes.len() as u32;
            shapes.extend_from_slice(list);
            start..shapes.len() as u32
        };
        let borders = add(&frame.borders);
        let outlines = add(&frame.outlines);
        if shapes.is_empty() {
            shapes.push(Shape::zeroed());
        }
        let instances = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ui shapes"),
            contents: bytemuck::cast_slice(&shapes),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("ui window") });
        {
            let load = if damage.is_some() { wgpu::LoadOp::Load } else { wgpu::LoadOp::Clear(wgpu::Color::BLACK) };
            let mut pass = begin(&mut encoder, "ui window", output, load);
            if let Some([x, y, w, h]) = damage {
                let x = x.min(width);
                let top = height.saturating_sub(y.saturating_add(h));
                pass.set_scissor_rect(x, top, w.min(width - x), h.min(height - top));
            }
            pass.set_bind_group(0, &window, &[]);
            pass.set_vertex_buffer(0, instances.slice(..));
            for (n, p) in placed.iter().enumerate() {
                let Some(picture) = self.pictures.get(&p.key) else { continue };
                let [replace, over] = &self.picture;
                pass.set_pipeline(if p.blend { over } else { replace });
                pass.set_bind_group(1, &picture.bind_group, &[]);
                pass.draw(0..4, n as u32..n as u32 + 1);
            }
            for (pipeline, range) in [(&self.border, borders), (&self.outline, outlines)] {
                pass.set_pipeline(pipeline);
                pass.draw(0..4, range);
            }
        }
        gpu.queue.submit([encoder.finish()])
    }
}

fn new_picture(gpu: Target<'_>, layout: &wgpu::BindGroupLayout, (width, height): (u32, u32)) -> Picture {
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("region"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: PICTURE_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[PICTURE_LINEAR_FORMAT],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let linear =
        texture.create_view(&wgpu::TextureViewDescriptor { format: Some(PICTURE_LINEAR_FORMAT), ..Default::default() });
    let bind_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("region"),
        layout,
        entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) }],
    });
    Picture { size: (width, height), view, linear, bind_group }
}

fn begin<'a>(
    encoder: &'a mut wgpu::CommandEncoder,
    label: &str,
    view: &wgpu::TextureView,
    load: wgpu::LoadOp<wgpu::Color>,
) -> wgpu::RenderPass<'a> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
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
    })
}

/// `ED_region_clear`: fills region pictures with their background (display values; premultiplied
/// where the region is blended over others).
pub fn clear_pictures<'a>(gpu: Target<'_>, list: impl Iterator<Item = (&'a Picture, [u8; 4], bool)>) {
    let mut encoder = gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("regions") });
    for (picture, background, blend) in list {
        let [r, g, b, a] = color(background).map(f64::from);
        let clear =
            if blend { wgpu::Color { r: r * a, g: g * a, b: b * a, a } } else { wgpu::Color { r, g, b, a: 1.0 } };
        drop(begin(&mut encoder, "region", &picture.view, wgpu::LoadOp::Clear(clear)));
    }
    gpu.queue.submit([encoder.finish()]);
}
