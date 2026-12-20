// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/workbench/workbench_effect_dof.cc (v5.3.1): blurs what
// is out of the camera's focus. The picture is scaled down with regard to how blurred each pixel
// is, blurred in the shape of the aperture, filtered, and put over the sharp one.

use super::workbench_mesh_passes::{Targets, fullscreen};
use super::workbench_resources::SceneResources;
use super::workbench_shader_cache::{self as shaders, dof_slot as slot};
use super::workbench_state::{CameraDof, SceneState};
use crate::intern::draw_shader_shared::DRW_VIEW_UBO_SLOT;
use crate::intern::draw_state::DrawState;
use crate::intern::draw_view::View;
use gpu::texture::{USAGE_ATTACHMENT, USAGE_SHADER_READ};
use gpu::{Context, FrameBuffer, SamplerState, Texture, UniformBuffer};
use std::f32::consts::{FRAC_PI_4, PI};

const KERNEL_RADIUS: i32 = 3;
const SAMPLES_LEN: usize = 49;

/// `square_to_circle`: a point of the -1..1 square to radius and angle in the unit circle.
fn square_to_circle(x: f32, y: f32) -> (f32, f32) {
    if x > -y {
        if x > y { (x, FRAC_PI_4 * (y / x)) } else { (y, FRAC_PI_4 * (2.0 - x / y)) }
    } else if x < y {
        (-x, FRAC_PI_4 * (4.0 + y / x))
    } else if y != 0.0 {
        (-y, FRAC_PI_4 * (6.0 - x / y))
    } else {
        (-y, 0.0)
    }
}

/// `DofPass::setup_samples`: rings of points in the shape of the aperture, z being the radius.
fn aperture_samples(blades: f32, rotation: f32, ratio: f32) -> [[f32; 4]; SAMPLES_LEN] {
    let mut out = [[0.0; 4]; SAMPLES_LEN];
    let mut next = out.iter_mut();
    for i in 0..=KERNEL_RADIUS {
        for j in -KERNEL_RADIUS..=KERNEL_RADIUS {
            for k in -KERNEL_RADIUS..=KERNEL_RADIUS {
                // Only the ring of radius `i`.
                if j.abs().max(k.abs()) != i {
                    continue;
                }
                let radius = KERNEL_RADIUS as f32;
                let (mut r, mut t) = square_to_circle(j as f32 / radius, k as f32 / radius);
                let Some(sample) = next.next() else { return out };
                let z = r;
                if blades > 1.0 {
                    // Bokeh shape parameterization.
                    let turn = (2.0 * PI / blades) * ((blades * t + PI) / (2.0 * PI)).floor();
                    r *= (PI / blades).cos() / (t - turn).cos();
                }
                t += rotation;
                *sample = [r * t.cos() * ratio, r * t.sin(), z, 0.0];
            }
        }
    }
    out
}

/// `DofPass`.
#[derive(Debug)]
pub struct DofPass {
    samples_buf: UniformBuffer<[[f32; 4]; SAMPLES_LEN]>,
    source_tx: Option<Texture>,
    coc_halfres_tx: Option<Texture>,
    /// Blades, rotation and ratio `samples_buf` was made for.
    shape: Option<[f32; 3]>,
    /// Aperture size, distance and inverse sensor size.
    params: [f32; 3],
    offset: f32,
}

impl DofPass {
    #[must_use]
    pub fn new(device: &wgpu::Device) -> Self {
        Self {
            samples_buf: UniformBuffer::new(device, "dof_samples"),
            source_tx: None,
            coc_halfres_tx: None,
            shape: None,
            params: [0.0; 3],
            offset: 0.0,
        }
    }

    pub fn init(&mut self, ctx: &Context, state: &SceneState, camera: Option<&CameraDof>) {
        let Some(camera) = camera.filter(|_| state.draw_dof) else {
            self.source_tx = None;
            self.coc_halfres_tx = None;
            return;
        };
        self.offset = state.sample as f32 / state.samples_len as f32;
        let half_res = ((state.resolution.0 / 2).max(1), (state.resolution.1 / 2).max(1));
        let usage = USAGE_SHADER_READ | USAGE_ATTACHMENT;
        if self.source_tx.as_ref().is_none_or(|t| t.size != half_res) {
            let make = |label, format| Some(Texture::new_2d(&ctx.device, label, format, half_res, usage, 3));
            self.source_tx = make("dof source_tx", wgpu::TextureFormat::Rgba16Float);
            self.coc_halfres_tx = make("dof coc_halfres_tx", wgpu::TextureFormat::Rg8Unorm);
        }
        const SCALE_CAMERA: f32 = 0.001;
        // The radius of the aperture.
        let aperture = 0.5 * SCALE_CAMERA * camera.lens / camera.fstop;
        let focal_len = SCALE_CAMERA * camera.lens;
        let sensor = SCALE_CAMERA * camera.sensor;
        let aperture_size = aperture * (focal_len / (camera.focus_distance - focal_len)).abs();
        self.params = [aperture_size, -camera.focus_distance, state.resolution.0 as f32 / sensor];
        let shape = [camera.blades, camera.rotation, camera.ratio];
        if self.shape != Some(shape) {
            self.shape = Some(shape);
            *self.samples_buf = aperture_samples(camera.blades, camera.rotation, camera.ratio);
            self.samples_buf.push_update(&ctx.queue);
        }
    }

    pub fn draw(&mut self, ctx: &mut Context, view: &View, res: &SceneResources, t: &Targets<'_>) {
        let (Some(source), Some(coc), Some(noise)) = (&self.source_tx, &self.coc_halfres_tx, res.jitter_tx()) else {
            return;
        };
        let device = ctx.device.clone();
        let half_res = source.size;
        let mip = SamplerState::LINEAR_MIPMAP;
        let nearest = SamplerState::DEFAULT;
        let color = DrawState::WRITE_COLOR;
        let inverted_viewport_size = [1.0 / t.size.0 as f32, 1.0 / t.size.1 as f32];
        let params = self.params;
        let offset = self.offset;
        ctx.bind_uniform(DRW_VIEW_UBO_SLOT, view.buffer());
        let level = |n: u32| {
            let size = ((half_res.0 >> n).max(1), (half_res.1 >> n).max(1));
            FrameBuffer::new("Workbench.DoF.DownSample", size).color_mip(source, n).color_mip(coc, n)
        };

        if let Some(shader) = ctx.shaders.get("workbench_effect_dof_prepare", shaders::dof_prepare) {
            ctx.bind_texture(slot::SCENE_COLOR, &t.color.sampled, nearest);
            ctx.bind_texture(slot::SCENE_DEPTH, &t.depth.sampled, nearest);
            fullscreen(ctx, &level(0), &shader, color, |p| p.push_constant("dof_params", bytemuck::bytes_of(&params)));
        }
        if let Some(shader) = ctx.shaders.get("workbench_effect_dof_downsample", shaders::dof_downsample) {
            for n in 1..3 {
                ctx.bind_texture(slot::SCENE_COLOR, &source.mip_view(n - 1), mip);
                ctx.bind_texture(slot::COC, &coc.mip_view(n - 1), mip);
                fullscreen(ctx, &level(n), &shader, color, |_| {});
            }
        }
        let usage = USAGE_SHADER_READ | USAGE_ATTACHMENT;
        let blur = ctx.textures.acquire_2d(&device, "blur_tx", half_res, wgpu::TextureFormat::Rgba16Float, usage);
        if let Some(shader) = ctx.shaders.get("workbench_effect_dof_blur1", shaders::dof_blur1) {
            ctx.bind_uniform(slot::SAMPLES, self.samples_buf.buffer());
            ctx.bind_texture(slot::NOISE, &noise.sampled, nearest);
            ctx.bind_texture(slot::COC, &coc.sampled, mip);
            ctx.bind_texture(slot::HALF_RES_COLOR, &source.sampled, mip);
            let fb = FrameBuffer::new("Workbench.DoF.Blur", half_res).color(&blur);
            fullscreen(ctx, &fb, &shader, color, |p| {
                p.push_constant("inverted_viewport_size", bytemuck::bytes_of(&inverted_viewport_size));
                p.push_constant("noise_offset", &offset.to_ne_bytes());
            });
        }
        if let Some(shader) = ctx.shaders.get("workbench_effect_dof_blur2", shaders::dof_blur2) {
            ctx.bind_texture(slot::COC, &coc.sampled, mip);
            ctx.bind_texture(slot::BLUR, &blur.sampled, SamplerState::LINEAR);
            let fb = FrameBuffer::new("Workbench.DoF.Blur2", half_res).color_mip(source, 0);
            fullscreen(ctx, &fb, &shader, color, |_| {});
        }
        let caps = ctx.caps;
        if let Some(shader) = ctx.shaders.get("workbench_effect_dof_resolve", || shaders::dof_resolve(&caps)) {
            ctx.bind_texture(slot::HALF_RES_COLOR, &source.sampled, mip);
            ctx.bind_texture(slot::SCENE_DEPTH, &t.depth.sampled, nearest);
            let blend = if caps.dual_source_blending { DrawState::BLEND_CUSTOM } else { DrawState::BLEND_ALPHA_PREMUL };
            let fb = FrameBuffer::new("Workbench.DoF.Resolve", t.size).color(t.color);
            fullscreen(ctx, &fb, &shader, color | blend, |p| {
                p.push_constant("dof_params", bytemuck::bytes_of(&params));
            });
        }
        ctx.unbind_all();
        ctx.textures.release(blur);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aperture_samples_fill_the_circle() {
        let s = aperture_samples(0.0, 0.0, 1.0);
        assert_eq!(s[0], [0.0; 4]);
        let radius = |v: &[f32; 4]| (v[0] * v[0] + v[1] * v[1]).sqrt();
        assert!(s.iter().all(|v| (radius(v) - v[2]).abs() < 1e-6));
        // Rings of 1, 8, 16 and 24 points.
        for (ring, n) in [(1.0f32, 8), (2.0, 16), (3.0, 24)] {
            assert_eq!(s.iter().filter(|v| (v[2] - ring / 3.0).abs() < 1e-6).count(), n);
        }
        // With blades the points move in from the circle, except at the corners.
        let five = aperture_samples(5.0, 0.0, 1.0);
        assert!(five.iter().all(|v| radius(v) <= v[2] + 1e-6));
    }
}
