// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/workbench/workbench_effect_antialiasing.cc and
// workbench_effect_outline.cc (v5.3.1): jittered samples gathered in log2 space, SMAA on top of
// the first few, and the outlines of objects from their ids.

use super::workbench_mesh_passes::{Targets, fullscreen, stencil_bits};
use super::workbench_resources::SceneResources;
use super::workbench_shader_cache as shaders;
use super::workbench_shader_shared::WB_WORLD_SLOT;
use super::workbench_state::SceneState;
use crate::intern::draw_depth_copy::depth_copy;
use crate::intern::draw_state::DrawState;
use crate::intern::draw_view::View;
use crate::intern::until_blenlib::{jitter_init, window_translate_m4};
use blenlib::Float4x4;
use gpu::texture::{USAGE_ATTACHMENT, USAGE_GENERAL, USAGE_SHADER_READ};
use gpu::{Context, FrameBuffer, SamplerState, Texture};
use std::sync::OnceLock;

/// Size of the SMAA tables (`AREATEX_WIDTH`...), MIT licensed like the method.
const AREATEX_SIZE: (u32, u32) = (160, 560);
const SEARCHTEX_SIZE: (u32, u32) = (64, 16);
static AREA_TEX: &[u8] = include_bytes!("../../data/smaa_area.bin");
static SEARCH_TEX: &[u8] = include_bytes!("../../data/smaa_search.bin");

/// `TaaSamples::init_samples`: pixel offsets from -1 to 1, the first in the centre, each as far as
/// possible from the one before.
fn init_samples(num: usize) -> Vec<[f32; 2]> {
    let mut samples = jitter_init(num);
    let length_squared = |s: &[f32; 2]| s[0] * s[0] + s[1] * s[1];
    let (mut closest, mut closest_distance) = (0, 1.0);
    for (i, s) in samples.iter().enumerate() {
        let d = length_squared(s);
        if d < closest_distance {
            closest_distance = d;
            closest = i;
        }
    }
    let center = samples.get(closest).copied().unwrap_or_default();
    for s in &mut samples {
        for (v, c) in s.iter_mut().zip(center) {
            // The closest sample becomes the centre; what that moves out of the pixel wraps around.
            *v = ((*v - c) + 0.5) % 1.0;
            *v = *v * 2.0 - 1.0;
        }
    }
    samples.swap(0, closest);
    for i in 0..samples.len().saturating_sub(2) {
        let Some(from) = samples.get(i).copied() else { break };
        let (mut index, mut farthest) = (i, 0.0);
        for (j, s) in samples.iter().enumerate().skip(i + 1) {
            let d = length_squared(&[from[0] - s[0], from[1] - s[1]]);
            if d > farthest {
                farthest = d;
                index = j;
            }
        }
        samples.swap(i + 1, index);
    }
    samples
}

/// The offset of sample `i` of `len`.
#[must_use]
pub fn taa_sample(len: u32, i: u32) -> [f32; 2] {
    static SAMPLES: OnceLock<[Vec<[f32; 2]>; 5]> = OnceLock::new();
    let [x5, x8, x11, x16, x32] = SAMPLES.get_or_init(|| [5, 8, 11, 16, 32].map(init_samples));
    let list = match len {
        8 => x8,
        11 => x11,
        16 => x16,
        32 => x32,
        _ => x5,
    };
    list.get(i as usize).copied().unwrap_or_default()
}

fn filter_blackman_harris(x: f32, width: f32) -> f32 {
    if x > width * 0.5 {
        return 0.0;
    }
    let x = 2.0 * std::f32::consts::PI * (x / width + 0.5).clamp(0.0, 1.0);
    0.35875 - 0.48829 * x.cos() + 0.14128 * (2.0 * x).cos() - 0.01168 * (3.0 * x).cos()
}

/// `setup_taa_weights`: how much each pixel around a sample counts, and the sum of that.
#[must_use]
pub fn taa_weights(offset: [f32; 2]) -> ([f32; 9], f32) {
    const FILTER_WIDTH: f32 = 2.0;
    let mut weights = [0.0; 9];
    let mut sum = 0.0;
    let at = [-1.0f32, 0.0, 1.0];
    for (w, (x, y)) in weights.iter_mut().zip(at.iter().flat_map(|x| at.iter().map(move |y| (x, y)))) {
        let (dx, dy) = (x - offset[0], y - offset[1]);
        *w = filter_blackman_harris((dx * dx + dy * dy).sqrt(), FILTER_WIDTH);
        sum += *w;
    }
    (weights, sum)
}

/// `AntiAliasingPass`.
#[derive(Debug)]
pub struct AntiAliasingPass {
    weight_accum: f32,
    weights: [f32; 9],
    weights_sum: f32,
    sample0_depth_tx: Option<Texture>,
    sample0_depth_in_front_tx: Option<Texture>,
    taa_accumulation_tx: Option<Texture>,
    smaa_search_tx: Texture,
    smaa_area_tx: Texture,
}

impl AntiAliasingPass {
    #[must_use]
    pub fn new(ctx: &Context) -> Self {
        let usage = USAGE_SHADER_READ | wgpu::TextureUsages::COPY_DST;
        let table = |label, size, format, data| {
            let t = Texture::new_2d(&ctx.device, label, format, size, usage, 1);
            t.update(&ctx.queue, 0, data);
            t
        };
        Self {
            weight_accum: 0.0,
            weights: [0.0; 9],
            weights_sum: 0.0,
            sample0_depth_tx: None,
            sample0_depth_in_front_tx: None,
            taa_accumulation_tx: None,
            smaa_search_tx: table("smaa_search_tx", SEARCHTEX_SIZE, wgpu::TextureFormat::R8Unorm, SEARCH_TEX),
            smaa_area_tx: table("smaa_area_tx", AREATEX_SIZE, wgpu::TextureFormat::Rg8Unorm, AREA_TEX),
        }
    }

    /// `setup_view`: the view of this sample.
    pub fn setup_view(&mut self, view: &mut View, state: &SceneState, viewmat: &Float4x4, winmat: &Float4x4) {
        if !state.draw_aa {
            view.sync(viewmat, winmat, 0);
            return;
        }
        let offset = taa_sample(state.samples_len, state.sample);
        (self.weights, self.weights_sum) = taa_weights(offset);
        let persmat = winmat.mul(viewmat);
        let mut moved = *winmat;
        let size = state.resolution;
        window_translate_m4(&mut moved.0, &persmat.0, offset[0] / size.0 as f32, offset[1] / size.1 as f32);
        view.sync(viewmat, &moved, 0);
    }

    /// Adds the sample in `t.color` to the ones before and puts the picture of all of them there.
    /// `in_front` says whether "in front" objects were drawn this time.
    pub fn draw(
        &mut self,
        ctx: &mut Context,
        state: &SceneState,
        t: &Targets<'_>,
        in_front: bool,
        is_scene_render: bool,
    ) {
        if in_front && state.sample == 0 {
            self.overlay_depth(ctx, t);
        }
        if !state.draw_aa {
            self.taa_accumulation_tx = None;
            self.sample0_depth_tx = None;
            return;
        }
        let last_sample = state.sample + 1 == state.samples_len;
        let device = ctx.device.clone();
        if state.samples_len > 1 {
            let depth = |label, kept: Option<Texture>| {
                kept.filter(|d| d.size == t.size)
                    .unwrap_or_else(|| Texture::new_2d(&device, label, t.depth.format, t.size, USAGE_GENERAL, 1))
            };
            if state.sample == 0 {
                let d = depth("sample0_depth_tx", self.sample0_depth_tx.take());
                depth_copy(ctx, &d, t.depth);
                self.sample0_depth_tx = Some(d);
                let kept = self.sample0_depth_in_front_tx.take();
                if in_front {
                    let d = depth("sample0_depth_in_front_tx", kept);
                    depth_copy(ctx, &d, t.depth_in_front);
                    self.sample0_depth_in_front_tx = Some(d);
                }
            } else if !is_scene_render || last_sample {
                // The first sample's depth again, for correct overlays.
                if let Some(d) = &self.sample0_depth_tx {
                    depth_copy(ctx, t.depth, d);
                }
                if let Some(d) = &self.sample0_depth_in_front_tx {
                    depth_copy(ctx, t.depth_in_front, d);
                }
            }
        }
        let accumulation = match self.taa_accumulation_tx.take() {
            Some(a) if a.size == t.size => a,
            _ => Texture::new_2d(&device, "taa_accumulation_tx", t.color.format, t.size, USAGE_GENERAL, 1),
        };
        let taa_finished = state.sample >= state.samples_len;
        if !taa_finished {
            if state.sample == 0 {
                self.weight_accum = 0.0;
            }
            if let Some(shader) = ctx.shaders.get("workbench_taa", shaders::taa_accumulation) {
                let blend = if state.sample == 0 { DrawState::NO_DRAW } else { DrawState::BLEND_ADD_FULL };
                let mut weights = [0.0f32; 12];
                for (w, v) in weights.iter_mut().zip(self.weights) {
                    *w = v;
                }
                ctx.bind_texture(0, &t.color.sampled, SamplerState::LINEAR);
                let fb = FrameBuffer::new("TAA.Accumulation", t.size).color(&accumulation);
                fullscreen(ctx, &fb, &shader, DrawState::WRITE_COLOR | blend, |p| {
                    p.push_constant("samples_weights", bytemuck::cast_slice(&weights));
                });
            }
            self.weight_accum += self.weights_sum;
        }
        if !is_scene_render || last_sample || taa_finished {
            self.smaa(ctx, state, t, &accumulation);
        }
        self.taa_accumulation_tx = Some(accumulation);
        ctx.unbind_all();
    }

    /// Depth 0 where "in front" objects are, so that overlays stay behind them.
    fn overlay_depth(&self, ctx: &mut Context, t: &Targets<'_>) {
        let Some(shader) = ctx.shaders.get("workbench_overlay_depth", shaders::overlay_depth) else { return };
        let state = DrawState::WRITE_DEPTH | DrawState::DEPTH_ALWAYS | DrawState::STENCIL_EQUAL;
        let fb = FrameBuffer::new("Overlay Depth", t.size).depth(t.depth);
        fullscreen(ctx, &fb, &shader, state, |p| {
            let mut s = p.state();
            s.stencil_write_mask = 0x00;
            s.stencil_compare_mask = stencil_bits::OBJECT_IN_FRONT;
            p.set_state(s);
            p.set_stencil_reference(0xFF);
        });
    }

    /// SMAA on top of the samples, less of it with each, and out of log2 space.
    fn smaa(&self, ctx: &mut Context, state: &SceneState, t: &Targets<'_>, accumulation: &Texture) {
        let device = ctx.device.clone();
        let usage = USAGE_SHADER_READ | USAGE_ATTACHMENT;
        let weight = ctx.textures.acquire_2d(&device, "smaa_weight_tx", t.size, wgpu::TextureFormat::Rgba8Unorm, usage);
        let edge = ctx.textures.acquire_2d(&device, "smaa_edge_tx", t.size, wgpu::TextureFormat::Rg8Unorm, usage);
        let (w, h) = (t.size.0 as f32, t.size.1 as f32);
        let metrics = [1.0 / w, 1.0 / h, w, h];
        let mix_factor = 1.0 - (state.sample as f32 / 4.0).clamp(0.0, 1.0);
        let linear = SamplerState::LINEAR;
        if mix_factor > 0.0 {
            if let Some(shader) = ctx.shaders.get("workbench_smaa_stage_0", shaders::smaa_edge_detect) {
                ctx.bind_texture(0, &accumulation.sampled, linear);
                let fb = FrameBuffer::new("SMAA.EdgeDetect", t.size).color(&edge).clear_color(0, [0.0; 4]);
                fullscreen(ctx, &fb, &shader, DrawState::WRITE_COLOR, |p| {
                    p.push_constant("viewport_metrics", bytemuck::bytes_of(&metrics));
                });
            }
            if let Some(shader) = ctx.shaders.get("workbench_smaa_stage_1", shaders::smaa_aa_weight) {
                ctx.bind_texture(0, &edge.sampled, linear);
                ctx.bind_texture(1, &self.smaa_area_tx.sampled, linear);
                ctx.bind_texture(2, &self.smaa_search_tx.sampled, linear);
                let fb = FrameBuffer::new("SMAA.BlendWeights", t.size).color(&weight).clear_color(0, [0.0; 4]);
                fullscreen(ctx, &fb, &shader, DrawState::WRITE_COLOR, |p| {
                    p.push_constant("viewport_metrics", bytemuck::bytes_of(&metrics));
                });
            }
        }
        if let Some(shader) = ctx.shaders.get("workbench_smaa_stage_2", shaders::smaa_resolve) {
            ctx.bind_texture(0, &accumulation.sampled, linear);
            ctx.bind_texture(1, &weight.sampled, linear);
            let accumulated = self.weight_accum;
            let fb = FrameBuffer::new("SMAA.Resolve", t.size).color(t.color).clear_color(0, [0.0; 4]);
            fullscreen(ctx, &fb, &shader, DrawState::WRITE_COLOR, |p| {
                p.push_constant("viewport_metrics", bytemuck::bytes_of(&metrics));
                p.push_constant("mix_factor", &mix_factor.to_ne_bytes());
                p.push_constant("taa_accumulated_weight", &accumulated.to_ne_bytes());
            });
        }
        ctx.textures.release(weight);
        ctx.textures.release(edge);
    }
}

/// `OutlinePass::draw`.
pub fn draw_outline(ctx: &mut Context, res: &SceneResources, t: &Targets<'_>) {
    let Some(id) = t.object_id else { return };
    let Some(shader) = ctx.shaders.get("workbench_effect_outline", shaders::outline) else { return };
    ctx.bind_uniform(WB_WORLD_SLOT, res.world_buf.buffer());
    ctx.bind_texture(0, &id.sampled, SamplerState::DEFAULT);
    let fb = FrameBuffer::new("Workbench.Outline", t.size).color(t.color);
    fullscreen(ctx, &fb, &shader, DrawState::WRITE_COLOR | DrawState::BLEND_ALPHA_PREMUL, |_| {});
    ctx.unbind_all();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_start_in_the_centre_and_spread() {
        for len in [5, 8, 11, 16, 32] {
            assert_eq!(taa_sample(len, 0), [0.0, 0.0], "{len}");
            for i in 0..len {
                let s = taa_sample(len, i);
                // The original's `fmodf` keeps the sign, so a sample can lie a little outside -1..1.
                assert!(s.iter().all(|v| (-1.5..=1.0).contains(v)), "{len} {i} {s:?}");
                assert!((0..i).all(|j| taa_sample(len, j) != s), "{len} {i} is there twice");
            }
        }
    }

    #[test]
    fn the_centre_sample_weighs_most_in_its_own_pixel() {
        let (w, sum) = taa_weights([0.0, 0.0]);
        assert!((w[4] - 1.0).abs() < 1e-4, "{w:?}");
        // The neighbours are at the edge of the filter, the corners outside.
        assert!(w[1] < 1e-3 && w[0] == 0.0);
        assert!((sum - w.iter().sum::<f32>()).abs() < 1e-6);
    }

    #[test]
    fn tables_have_their_sizes() {
        assert_eq!(AREA_TEX.len() as u32, AREATEX_SIZE.0 * AREATEX_SIZE.1 * 2);
        assert_eq!(SEARCH_TEX.len() as u32, SEARCHTEX_SIZE.0 * SEARCHTEX_SIZE.1);
    }
}
