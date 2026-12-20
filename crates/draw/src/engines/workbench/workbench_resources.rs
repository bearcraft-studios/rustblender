// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/workbench/workbench_resources.cc and
// workbench_effect_cavity.cc (v5.3.1): the lights, matcap, materials and noise all passes read.

use super::workbench_materials::Material;
use super::workbench_shader_shared::{
    LightingType, SolidLightData, WB_MATCAP_SLOT, WB_MATERIAL_SLOT, WB_TILE_ARRAY_SLOT, WB_TILE_DATA_SLOT,
    WB_WORLD_SLOT, WorldData,
};
use super::workbench_state::{DrawInput, SceneState, shading_flag};
use crate::intern::draw_shader_shared::DRW_CLIPPING_UBO_SLOT;
use crate::studiolight::{self, SolidLight, StudioLight};
use crate::until_imbuf::half::float_to_half;
use blenlib::Float4x4;
use blenlib::math_rotation::axis_angle_single_to_mat3;
use blenlib::rand::hammersley_1d;
use gpu::texture::USAGE_SHADER_READ;
use gpu::{Context, SamplerState, StorageVectorBuffer, Texture, UniformBuffer};
use std::f32::consts::PI;

/// Side of the noise texture.
const JITTER_TX_SIZE: usize = 64;
/// The most samples of the cavity effect there can be, over all anti-aliasing samples.
const CAVITY_MAX_SAMPLES: usize = 512;

/// The blue noise table of eevee_lut.cc: 64x64 pixels of four 32-bit floats.
static BLUE_NOISE: &[u8] = include_bytes!("../../data/blue_noise.bin");

/// `CavityEffect`: where the cavity effect looks around each pixel.
#[derive(Debug)]
struct CavityEffect {
    samples_buf: UniformBuffer<[[f32; 4]; CAVITY_MAX_SAMPLES]>,
    sample_count: usize,
}

/// `SceneResources`.
#[derive(Debug)]
pub struct SceneResources {
    pub world_buf: UniformBuffer<WorldData>,
    pub material_buf: StorageVectorBuffer<Material>,
    clip_planes_buf: UniformBuffer<[[f32; 4]; 6]>,
    matcap_tx: Texture,
    /// The matcap in `matcap_tx`, and whether it has highlights of its own.
    current_matcap: Option<(&'static str, bool)>,
    jitter_tx: Option<Texture>,
    cavity: CavityEffect,
    dummy_tile_array_tx: Texture,
    dummy_tile_data_tx: Texture,
}

const COLOR_F16: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

fn half_bytes(pixels: &[[f32; 4]]) -> Vec<u8> {
    pixels.iter().flatten().flat_map(|v| float_to_half(*v).to_le_bytes()).collect()
}

/// `get_light_data_from_studio_solidlight`.
fn light_data(l: &SolidLight, world_shading_rotation: &Float4x4) -> SolidLightData {
    if !l.flag {
        return SolidLightData {
            direction: [1.0, 0.0, 0.0, 0.0],
            specular_color: [0.0; 4],
            diffuse_color_wrap: [0.0; 4],
        };
    }
    let d = world_shading_rotation.transform_direction(l.vec);
    SolidLightData {
        direction: [d[0], d[1], d[2], 0.0],
        specular_color: [l.spec[0], l.spec[1], l.spec[2], 0.0],
        diffuse_color_wrap: [l.col[0], l.col[1], l.col[2], l.smooth],
    }
}

/// `get_world_shading_rotation_matrix`: lights that stay with the world, turned by an angle.
fn world_shading_rotation_matrix(viewmat: &Float4x4, studiolight_rot_z: f32) -> Float4x4 {
    let rotation = axis_angle_single_to_mat3('Z', -studiolight_rot_z).to_4x4();
    let [x, y, z, w] = viewmat.mul(&rotation).0;
    Float4x4([x, z, [-y[0], -y[1], -y[2], y[3]], w])
}

impl SceneResources {
    #[must_use]
    pub fn new(ctx: &Context) -> Self {
        let (device, queue) = (&ctx.device, &ctx.queue);
        let usage = USAGE_SHADER_READ | wgpu::TextureUsages::COPY_DST;
        let black = |label: &str, bytes: usize, format: wgpu::TextureFormat| {
            let t = Texture::new_2d_array(device, label, format, (1, 1), 1, usage);
            t.update(queue, 0, &vec![0; bytes]);
            t
        };
        let tile_data = Texture::new_2d(device, "dummy_tile_data", wgpu::TextureFormat::Rgba8Unorm, (1, 2), usage, 1);
        tile_data.update(queue, 0, &[0; 8]);
        Self {
            world_buf: UniformBuffer::new(device, "world_data"),
            material_buf: StorageVectorBuffer::new("material_buf"),
            clip_planes_buf: UniformBuffer::new(device, "clip_planes"),
            matcap_tx: black("matcap_tx", 8, COLOR_F16),
            current_matcap: None,
            jitter_tx: None,
            cavity: CavityEffect { samples_buf: UniformBuffer::new(device, "cavity_samples"), sample_count: 0 },
            dummy_tile_array_tx: black("dummy_tile_array", 4, wgpu::TextureFormat::Rgba8Unorm),
            dummy_tile_data_tx: tile_data,
        }
    }

    /// `get_matcap_tx`: makes the matcap called `name` the current one; whether it has highlights.
    fn load_matcap(&mut self, ctx: &Context, name: &str) -> Option<bool> {
        let name = studiolight::find_matcap(name)?;
        if let Some((current, specular)) = self.current_matcap
            && current == name
        {
            return Some(specular);
        }
        let m = studiolight::load_matcap(name)?;
        let layers = if m.specular.is_some() { 2 } else { 1 };
        let usage = USAGE_SHADER_READ | wgpu::TextureUsages::COPY_DST;
        let size = (m.width as u32, m.height as u32);
        let tx = Texture::new_2d_array(&ctx.device, name, COLOR_F16, size, layers, usage);
        tx.update(&ctx.queue, 0, &half_bytes(&m.diffuse));
        if let Some(s) = &m.specular {
            tx.update(&ctx.queue, 1, &half_bytes(s));
        }
        self.matcap_tx = tx;
        self.current_matcap = Some((name, m.specular.is_some()));
        Some(m.specular.is_some())
    }

    /// `load_jitter_tx`: rotations and offsets that differ from pixel to pixel.
    fn load_jitter_tx(&mut self, ctx: &Context, total_samples: usize) {
        let total_samples_inv = 1.0 / total_samples as f32;
        let texels: Vec<[f32; 4]> = BLUE_NOISE
            .as_chunks::<16>()
            .0
            .iter()
            .map(|b| {
                let [x, y, ..] = bytemuck::pod_read_unaligned::<[f32; 4]>(b);
                let phi = x * 2.0 * PI;
                // Offset along the direction, less banding; the clamp avoids fireflies.
                let bn = (y - 0.5).clamp(-0.499, 0.499);
                [phi.cos(), phi.sin(), bn * total_samples_inv, y]
            })
            .collect();
        let size = (JITTER_TX_SIZE as u32, JITTER_TX_SIZE as u32);
        let usage = USAGE_SHADER_READ | wgpu::TextureUsages::COPY_DST;
        let tx = Texture::new_2d(&ctx.device, "wb_jitter_tx", COLOR_F16, size, usage, 1);
        tx.update(&ctx.queue, 0, &half_bytes(&texels));
        self.jitter_tx = Some(tx);
    }

    /// `CavityEffect::init`.
    fn cavity_init(&mut self, ctx: &Context, state: &SceneState, input: &DrawInput) {
        let ssao_samples = input.display.matcap_ssao_samples.max(1) as usize;
        let sample_count = (state.samples_len as usize * ssao_samples).min(CAVITY_MAX_SAMPLES);
        let max_iter_count = (sample_count / ssao_samples).max(1);
        let sample = state.sample as usize % max_iter_count;
        let world = &mut *self.world_buf;
        world.cavity_sample_start = (ssao_samples * sample) as i32;
        world.cavity_sample_end = (ssao_samples * (sample + 1)) as i32;
        world.cavity_sample_count_inv = 1.0 / ssao_samples as f32;
        world.cavity_jitter_scale = 1.0 / 64.0;
        world.cavity_valley_factor = state.shading.cavity_valley_factor;
        world.cavity_ridge_factor = state.shading.cavity_ridge_factor;
        world.cavity_attenuation = input.display.matcap_ssao_attenuation;
        world.cavity_distance = input.display.matcap_ssao_distance;
        let square = |v: f32| (v * v).max(1e-4);
        world.curvature_ridge = 0.5 / square(state.shading.curvature_ridge_factor);
        world.curvature_valley = 0.7 / square(state.shading.curvature_valley_factor);

        if state.draw_cavity && self.cavity.sample_count != sample_count {
            self.cavity.sample_count = sample_count;
            // Points on a disk, by a Hammersley distribution.
            let iteration_samples_inv = 1.0 / ssao_samples as f32;
            for (i, s) in self.cavity.samples_buf.iter_mut().enumerate().take(sample_count) {
                let it_add = (i / ssao_samples) as f32 * 0.499;
                let r = ((i as f32 + 0.5 + it_add) * iteration_samples_inv) % 1.0;
                let phi = hammersley_1d(i as u32) as f32 * 2.0 * PI + it_add;
                // More samples at the centre of the disk on purpose.
                *s = [phi.cos(), phi.sin(), r, 0.0];
            }
            self.cavity.samples_buf.push_update(&ctx.queue);
            self.load_jitter_tx(ctx, sample_count);
        }
    }

    /// Works out what this frame's (and sample's) passes read. The shadow pass has set its values
    /// in `world_buf` before.
    pub fn init(&mut self, ctx: &Context, state: &SceneState, input: &DrawInput) {
        let shading = &state.shading;
        let size = [state.resolution.0 as f32, state.resolution.1 as f32];
        let is_matcap = state.lighting_type == LightingType::Matcap;
        let matcap_specular = if is_matcap { self.load_matcap(ctx, &shading.matcap) } else { None };
        let studio: StudioLight = match matcap_specular {
            Some(specular_pass) => StudioLight { specular_pass, ..Default::default() },
            // A missing matcap falls back to a studio light.
            None => studiolight::find_studio(&shading.studio_light),
        };
        let rotation = if shading.flag & shading_flag::WORLD_ORIENTATION != 0 {
            world_shading_rotation_matrix(&input.viewmat, shading.studiolight_rot_z)
        } else {
            Float4x4::IDENTITY
        };
        let o = shading.object_outline_color;
        let world = &mut *self.world_buf;
        world.viewport_size = size;
        world.viewport_size_inv = size.map(|s| 1.0 / s);
        world.xray_mode = i32::from(state.xray_mode);
        world.xray_alpha = shading.xray_alpha;
        world.background_color = state.background_color;
        world.object_outline_color = [o[0], o[1], o[2], 1.0];
        world.ui_scale = if input.is_scene_render { 1.0 } else { input.pixelsize };
        world.matcap_orientation = i32::from(shading.flag & shading_flag::MATCAP_FLIP_X != 0);
        world.lights = studio.lights.map(|l| light_data(&l, &rotation));
        world.ambient_color = [studio.ambient[0], studio.ambient[1], studio.ambient[2], 0.0];
        world.use_specular = i32::from(shading.flag & shading_flag::SPECULAR_HIGHLIGHT != 0 && studio.specular_pass);
        self.cavity_init(ctx, state, input);
        if state.draw_dof && self.jitter_tx.is_none() {
            // Depth of field only reads the part that does not depend on the count.
            self.load_jitter_tx(ctx, 1);
        }
        self.world_buf.push_update(&ctx.queue);
        for (i, p) in self.clip_planes_buf.iter_mut().enumerate() {
            *p = state.clip_planes.get(i).copied().unwrap_or([0.0; 4]);
        }
        self.clip_planes_buf.push_update(&ctx.queue);
    }

    /// Binds everything here that a pass may read.
    pub fn bind(&self, ctx: &mut Context) {
        ctx.bind_uniform(WB_WORLD_SLOT, self.world_buf.buffer());
        ctx.bind_uniform(DRW_CLIPPING_UBO_SLOT, self.clip_planes_buf.buffer());
        if let Some(b) = self.material_buf.buffer() {
            ctx.bind_storage(WB_MATERIAL_SLOT, b);
        }
        ctx.bind_texture(WB_MATCAP_SLOT, &self.matcap_tx.sampled, SamplerState::LINEAR);
        ctx.bind_texture(WB_TILE_ARRAY_SLOT, &self.dummy_tile_array_tx.sampled, SamplerState::LINEAR);
        ctx.bind_texture(WB_TILE_DATA_SLOT, &self.dummy_tile_data_tx.sampled, SamplerState::DEFAULT);
    }

    #[must_use]
    pub fn jitter_tx(&self) -> Option<&Texture> {
        self.jitter_tx.as_ref()
    }

    #[must_use]
    pub fn cavity_samples(&self) -> &wgpu::Buffer {
        self.cavity.samples_buf.buffer()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blue_noise_is_complete() {
        assert_eq!(BLUE_NOISE.len(), JITTER_TX_SIZE * JITTER_TX_SIZE * 16);
        let v = BLUE_NOISE.as_chunks::<4>().0;
        assert_eq!(f32::from_le_bytes(v[0]), 0.367_188);
        assert!(v.iter().all(|b| (0.0..1.0).contains(&f32::from_le_bytes(*b))));
    }

    #[test]
    fn world_lights_do_not_turn_with_the_view() {
        // With an identity view the light's "up" (Y) is the world's Z.
        let m = world_shading_rotation_matrix(&Float4x4::IDENTITY, 0.0);
        assert_eq!(m.transform_direction([0.0, 1.0, 0.0]), [0.0, 0.0, 1.0]);
        assert_eq!(m.transform_direction([0.0, 0.0, 1.0]), [0.0, -1.0, 0.0]);
    }
}
