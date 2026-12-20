// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/GPU_framebuffer.hh (v5.3.1): the textures a pass draws into, and
// what happens to their old contents.

use crate::texture::Texture;

#[derive(Debug, Clone)]
pub struct Attachment {
    pub view: wgpu::TextureView,
    pub format: wgpu::TextureFormat,
}

impl Attachment {
    #[must_use]
    pub fn new(t: &Texture) -> Self {
        Self { view: t.view.clone(), format: t.format }
    }

    #[must_use]
    pub fn mip(t: &Texture, level: u32) -> Self {
        Self { view: t.mip_view(level), format: t.format }
    }
}

/// A frame buffer: a depth-stencil texture and any number of colour textures. Attachments keep
/// their contents unless a clear value is given for the pass.
#[derive(Debug, Clone, Default)]
pub struct FrameBuffer {
    pub label: &'static str,
    pub size: (u32, u32),
    pub depth: Option<Attachment>,
    pub colors: Vec<Option<Attachment>>,
    /// Clear values, by attachment; `None` keeps the contents.
    pub clear_colors: Vec<Option<[f64; 4]>>,
    pub clear_depth: Option<f32>,
    pub clear_stencil: Option<u32>,
}

impl FrameBuffer {
    #[must_use]
    pub fn new(label: &'static str, size: (u32, u32)) -> Self {
        Self { label, size, ..Default::default() }
    }

    #[must_use]
    pub fn depth(mut self, t: &Texture) -> Self {
        self.depth = Some(Attachment::new(t));
        self
    }

    #[must_use]
    pub fn color(mut self, t: &Texture) -> Self {
        self.colors.push(Some(Attachment::new(t)));
        self
    }

    /// An attachment that may be missing (`GPU_ATTACHMENT_NONE`).
    #[must_use]
    pub fn color_opt(mut self, t: Option<&Texture>) -> Self {
        self.colors.push(t.map(Attachment::new));
        self
    }

    #[must_use]
    pub fn color_mip(mut self, t: &Texture, level: u32) -> Self {
        self.colors.push(Some(Attachment::mip(t, level)));
        self
    }

    /// A colour attachment that is only known as a view (a window's).
    #[must_use]
    pub fn color_view(mut self, view: &wgpu::TextureView, format: wgpu::TextureFormat) -> Self {
        self.colors.push(Some(Attachment { view: view.clone(), format }));
        self
    }

    /// Clears colour attachment `i` when the pass starts.
    #[must_use]
    pub fn clear_color(mut self, i: usize, color: [f64; 4]) -> Self {
        if self.clear_colors.len() <= i {
            self.clear_colors.resize(i + 1, None);
        }
        if let Some(c) = self.clear_colors.get_mut(i) {
            *c = Some(color);
        }
        self
    }

    #[must_use]
    pub fn clear_depth_stencil(mut self, depth: Option<f32>, stencil: Option<u32>) -> Self {
        self.clear_depth = depth;
        self.clear_stencil = stencil;
        self
    }

    /// Whether a pass on it does something even without any draws.
    #[must_use]
    pub fn clears(&self) -> bool {
        self.clear_depth.is_some() || self.clear_stencil.is_some() || self.clear_colors.iter().any(Option::is_some)
    }

    /// Starts a render pass on these attachments.
    pub(crate) fn begin(&self, encoder: &mut wgpu::CommandEncoder) -> wgpu::RenderPass<'static> {
        let colors: Vec<Option<wgpu::RenderPassColorAttachment<'_>>> = self
            .colors
            .iter()
            .enumerate()
            .map(|(i, c)| {
                c.as_ref().map(|a| wgpu::RenderPassColorAttachment {
                    view: &a.view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: match self.clear_colors.get(i).copied().flatten() {
                            Some([r, g, b, a]) => wgpu::LoadOp::Clear(wgpu::Color { r, g, b, a }),
                            None => wgpu::LoadOp::Load,
                        },
                        store: wgpu::StoreOp::Store,
                    },
                })
            })
            .collect();
        let depth = self.depth.as_ref().map(|d| wgpu::RenderPassDepthStencilAttachment {
            view: &d.view,
            depth_ops: Some(wgpu::Operations {
                load: self.clear_depth.map_or(wgpu::LoadOp::Load, wgpu::LoadOp::Clear),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: d.format.has_stencil_aspect().then(|| wgpu::Operations {
                load: self.clear_stencil.map_or(wgpu::LoadOp::Load, wgpu::LoadOp::Clear),
                store: wgpu::StoreOp::Store,
            }),
        });
        encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(self.label),
                color_attachments: &colors,
                depth_stencil_attachment: depth,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            })
            .forget_lifetime()
    }
}
