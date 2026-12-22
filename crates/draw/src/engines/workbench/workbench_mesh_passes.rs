// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/workbench/workbench_mesh_passes.cc (v5.3.1): opaque
// surfaces into a G-buffer that is then lit at once, see-through ones blended without sorting, and
// the depth of those for the overlays.

use super::workbench_materials::MaterialTexture;
use super::workbench_resources::SceneResources;
use super::workbench_shader_cache as shaders;
use super::workbench_shader_shared::{GeometryType, LightingType, PipelineType, ShaderType, WB_TEXTURE_SLOT};
use super::workbench_shadow::ShadowPass;
use super::workbench_state::SceneState;
use crate::intern::draw_curves::CurveShape;
use crate::intern::draw_depth_copy::depth_copy;
use crate::intern::draw_handle::ResourceHandle;
use crate::intern::draw_manager::Manager;
use crate::intern::draw_pass::{Pass, SubPassId};
use crate::intern::draw_pointcloud::TRIS_PER_POINT;
use crate::intern::draw_state::DrawState;
use crate::intern::draw_view::View;
use gpu::texture::{ExtendMode, USAGE_ATTACHMENT, USAGE_GENERAL, USAGE_SHADER_READ};
use gpu::{Batch, Context, FrameBuffer, PrimType, SamplerState, Shader, Texture};
use std::collections::HashMap;
use std::sync::Arc;

/// `StencilBits`.
pub mod stencil_bits {
    pub const OBJECT: u8 = 1 << 0;
    pub const OBJECT_IN_FRONT: u8 = 1 << 1;
}

/// The frame's targets, and the object ids other passes read.
#[derive(Debug)]
pub struct Targets<'t> {
    pub size: (u32, u32),
    pub color: &'t Texture,
    pub depth: &'t Texture,
    /// Depth of "in front" objects, for the overlays.
    pub depth_in_front: &'t Texture,
    pub object_id: Option<&'t Texture>,
}

/// A full-screen pass of one triangle. `setup` sets what the shader needs besides its bindings.
pub fn fullscreen(
    ctx: &mut Context,
    fb: &FrameBuffer,
    shader: &Arc<Shader>,
    state: DrawState,
    setup: impl FnOnce(&mut gpu::PassEncoder<'_>),
) {
    ctx.render_pass(fb, |p| {
        p.set_shader(shader);
        p.set_state(state.to_gpu());
        setup(p);
        p.draw_procedural(PrimType::Tris, 0..3, 0..1);
    });
}

/// `MeshPass`: surfaces by shader and by image.
#[derive(Debug)]
pub struct MeshPass {
    pass: Pass,
    pipeline: PipelineType,
    lighting: LightingType,
    clip: bool,
    shader_subs: HashMap<(GeometryType, ShaderType), SubPassId>,
    texture_subs: HashMap<(wgpu::TextureView, SamplerState), SubPassId>,
}

/// Write mask, reference and compare mask.
type Stencil = (u8, u8, u8);

impl MeshPass {
    #[must_use]
    pub fn new(name: &'static str) -> Self {
        Self {
            pass: Pass::main(name),
            pipeline: PipelineType::Opaque,
            lighting: LightingType::Flat,
            clip: false,
            shader_subs: HashMap::new(),
            texture_subs: HashMap::new(),
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.pass.is_empty()
    }

    /// `init_pass` and `init_subpasses`.
    fn init(
        &mut self,
        state: DrawState,
        stencil: Option<Stencil>,
        pipeline: PipelineType,
        lighting: LightingType,
        clip: bool,
    ) {
        self.pass.use_custom_ids = true;
        self.pass.init();
        self.pass.state_set(Pass::ROOT, state);
        if let Some((write, reference, compare)) = stencil {
            self.pass.state_stencil(Pass::ROOT, write, reference, compare);
        }
        self.pipeline = pipeline;
        self.lighting = lighting;
        self.clip = clip;
        self.shader_subs.clear();
        self.texture_subs.clear();
    }

    fn shader_sub(&mut self, ctx: &Context, geometry: GeometryType, shader_type: ShaderType) -> Option<SubPassId> {
        if let Some(sub) = self.shader_subs.get(&(geometry, shader_type)) {
            return Some(*sub);
        }
        let info = shaders::prepass(&ctx.caps, geometry, self.pipeline, self.lighting, shader_type, self.clip);
        let name = info.name.to_string();
        let shader = ctx.shaders.get(&name, || info)?;
        let sub = self.pass.sub(Pass::ROOT, "Geometry");
        self.pass.shader_set(sub, &shader);
        self.shader_subs.insert((geometry, shader_type), sub);
        Some(sub)
    }

    /// `MeshPass::get_subpass`: where surfaces with this image (or none) are drawn.
    fn subpass(&mut self, ctx: &Context, texture: Option<&MaterialTexture>) -> Option<SubPassId> {
        let Some(t) = texture else { return self.shader_sub(ctx, GeometryType::Mesh, ShaderType::Material) };
        let key = (t.texture.sampled.clone(), t.sampler);
        if let Some(sub) = self.texture_subs.get(&key) {
            return Some(*sub);
        }
        let parent = self.shader_sub(ctx, GeometryType::Mesh, ShaderType::Texture)?;
        let sub = self.pass.sub(parent, "Image");
        self.pass.bind_texture(sub, WB_TEXTURE_SLOT, &t.texture.sampled, t.sampler);
        self.pass.push_constant(sub, "is_image_tile", false);
        self.pass.push_constant(sub, "image_premult", t.premultiplied);
        self.pass.push_constant(sub, "image_transparency_cutoff", if t.alpha_cutoff { 0.1f32 } else { f32::MIN });
        if !ctx.caps.clamp_to_border {
            let clips = t.sampler.extend_x == ExtendMode::ClampToBorder;
            self.pass.push_constant(sub, "image_clip", if clips { 1 + i32::from(t.sampler.linear) } else { 0 });
        }
        self.texture_subs.insert(key, sub);
        Some(sub)
    }

    pub fn draw(
        &mut self,
        ctx: &Context,
        batch: &Batch,
        texture: Option<&MaterialTexture>,
        handle: ResourceHandle,
        material_index: u32,
    ) {
        if let Some(sub) = self.subpass(ctx, texture) {
            self.pass.draw(sub, batch, handle, material_index);
        }
    }

    /// Draws curves: `batch` is the strip [`CurveShape`] is drawn from.
    pub fn draw_curves(
        &mut self,
        ctx: &Context,
        shape: CurveShape,
        batch: &Batch,
        handle: ResourceHandle,
        material_index: u32,
    ) {
        if let Some(sub) = self.shader_sub(ctx, GeometryType::Curves(shape), ShaderType::Material) {
            self.pass.draw_ex(sub, batch, None, 1, handle, material_index, Some(shape.expand()));
        }
    }

    /// Draws the points of a point cloud.
    pub fn draw_points(&mut self, ctx: &Context, batch: &Batch, handle: ResourceHandle, material_index: u32) {
        if let Some(sub) = self.shader_sub(ctx, GeometryType::PointCloud, ShaderType::Material) {
            let expand = Some((PrimType::Tris, TRIS_PER_POINT));
            self.pass.draw_ex(sub, batch, None, 1, handle, material_index, expand);
        }
    }

    /// Makes the draw commands ahead of time, so that all compute work of a frame comes first.
    pub fn prepare(&mut self, ctx: &mut Context, manager: &Manager, view: &mut View) {
        manager.prepare(ctx, &mut self.pass, view);
    }

    fn submit(
        &mut self,
        ctx: &mut Context,
        manager: &Manager,
        view: &mut View,
        res: &SceneResources,
        fb: &FrameBuffer,
    ) {
        res.bind(ctx);
        manager.submit(ctx, &mut self.pass, view, fb);
    }

    /// For tests.
    #[must_use]
    pub fn pass_mut(&mut self) -> &mut Pass {
        &mut self.pass
    }
}

const GBUFFER_USAGE: wgpu::TextureUsages = USAGE_SHADER_READ.union(USAGE_ATTACHMENT);

/// Stencil of objects in front: written where they are drawn.
const STENCIL_IN_FRONT: Stencil = (stencil_bits::OBJECT_IN_FRONT, 0xFF, 0x00);
/// Stencil of other objects: not drawn over those in front.
const STENCIL_MAIN: Stencil = (stencil_bits::OBJECT, 0xFF, stencil_bits::OBJECT_IN_FRONT);

/// The state of passes that fill depth and stencil.
fn depth_state(state: &SceneState) -> DrawState {
    DrawState::WRITE_COLOR
        | DrawState::WRITE_DEPTH
        | DrawState::DEPTH_LESS_EQUAL
        | DrawState::WRITE_STENCIL
        | state.cull_state
}

/// `OpaquePass`.
#[derive(Debug)]
pub struct OpaquePass {
    pub gbuffer_ps: MeshPass,
    pub gbuffer_in_front_ps: MeshPass,
    shadow_depth_stencil_tx: Option<Texture>,
}

impl Default for OpaquePass {
    fn default() -> Self {
        Self {
            gbuffer_ps: MeshPass::new("Opaque.Gbuffer"),
            gbuffer_in_front_ps: MeshPass::new("Opaque.GbufferInFront"),
            shadow_depth_stencil_tx: None,
        }
    }
}

impl OpaquePass {
    pub fn sync(&mut self, state: &SceneState) {
        let base = depth_state(state);
        let clip = !state.clip_planes.is_empty();
        let (opaque, lighting) = (PipelineType::Opaque, state.lighting_type);
        self.gbuffer_in_front_ps.init(base | DrawState::STENCIL_ALWAYS, Some(STENCIL_IN_FRONT), opaque, lighting, clip);
        self.gbuffer_ps.init(base | DrawState::STENCIL_NEQUAL, Some(STENCIL_MAIN), opaque, lighting, clip);
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.gbuffer_ps.is_empty() && self.gbuffer_in_front_ps.is_empty()
    }

    pub fn draw(
        &mut self,
        ctx: &mut Context,
        manager: &Manager,
        view: &mut View,
        res: &SceneResources,
        state: &SceneState,
        t: &Targets<'_>,
        shadow_pass: Option<&mut ShadowPass>,
    ) {
        if self.is_empty() {
            return;
        }
        let device = ctx.device.clone();
        let mut acquire = |label: &str, format| ctx.textures.acquire_2d(&device, label, t.size, format, GBUFFER_USAGE);
        let material_tx = acquire("gbuffer_material_tx", wgpu::TextureFormat::Rgba16Float);
        let normal_tx = acquire("gbuffer_normal_tx", wgpu::TextureFormat::Rg16Float);
        let gbuffer = |label| {
            FrameBuffer::new(label, t.size).depth(t.depth).color(&material_tx).color(&normal_tx).color_opt(t.object_id)
        };
        let in_front = !self.gbuffer_in_front_ps.is_empty();
        if in_front {
            self.gbuffer_in_front_ps.submit(ctx, manager, view, res, &gbuffer("Opaque.GbufferInFront"));
            depth_copy(ctx, t.depth_in_front, t.depth);
        }
        if !self.gbuffer_ps.is_empty() {
            self.gbuffer_ps.submit(ctx, manager, view, res, &gbuffer("Opaque.Gbuffer"));
        }
        let kept = self.shadow_depth_stencil_tx.take().filter(|tx| tx.size == t.size);
        let shadow_stencil = shadow_pass.and_then(|shadow| {
            let tx = kept.unwrap_or_else(|| {
                Texture::new_2d(&device, "shadow_depth_stencil_tx", t.depth.format, t.size, USAGE_GENERAL, 1)
            });
            depth_copy(ctx, &tx, t.depth);
            shadow.draw(ctx, manager, view, &tx, in_front);
            let stencil = tx.stencil.clone();
            self.shadow_depth_stencil_tx = Some(tx);
            stencil
        });
        self.resolve(ctx, manager, view, res, state, t, &material_tx, &normal_tx, shadow_stencil.as_ref());
        ctx.unbind_all();
        ctx.textures.release(material_tx);
        ctx.textures.release(normal_tx);
    }

    /// The deferred pass: lights the G-buffer.
    fn resolve(
        &self,
        ctx: &mut Context,
        manager: &Manager,
        view: &mut View,
        res: &SceneResources,
        state: &SceneState,
        t: &Targets<'_>,
        material_tx: &Texture,
        normal_tx: &Texture,
        shadow_stencil: Option<&wgpu::TextureView>,
    ) {
        use shaders::resolve_slot as slot;
        let info =
            shaders::resolve(state.lighting_type, state.draw_cavity, state.draw_curvature, shadow_stencil.is_some());
        let name = info.name.to_string();
        let Some(shader) = ctx.shaders.get(&name, || info) else { return };
        res.bind(ctx);
        manager.bind(ctx, view);
        ctx.bind_texture(slot::DEPTH, &t.depth.sampled, SamplerState::DEFAULT);
        ctx.bind_texture(slot::NORMAL, &normal_tx.sampled, SamplerState::LINEAR);
        ctx.bind_texture(slot::MATERIAL, &material_tx.sampled, SamplerState::LINEAR);
        if let Some(id) = t.object_id {
            ctx.bind_texture(slot::OBJECT_ID, &id.sampled, SamplerState::DEFAULT);
        }
        if let Some(s) = shadow_stencil {
            ctx.bind_texture(slot::STENCIL, s, SamplerState::DEFAULT);
        }
        if state.draw_cavity
            && let Some(j) = res.jitter_tx()
        {
            let repeat = gpu::ExtendMode::Repeat;
            let sampler = SamplerState { extend_x: repeat, extend_yz: repeat, ..SamplerState::DEFAULT };
            ctx.bind_texture(slot::JITTER, &j.sampled, sampler);
            ctx.bind_uniform(slot::CAVITY_SAMPLES, res.cavity_samples());
        }
        let fb = FrameBuffer::new("Opaque.Deferred", t.size).color(t.color);
        fullscreen(ctx, &fb, &shader, DrawState::WRITE_COLOR, |_| {});
    }
}

/// `TransparentPass`.
#[derive(Debug)]
pub struct TransparentPass {
    pub accumulation_ps: MeshPass,
    pub accumulation_in_front_ps: MeshPass,
}

impl Default for TransparentPass {
    fn default() -> Self {
        Self {
            accumulation_ps: MeshPass::new("Transparent.Accumulation"),
            accumulation_in_front_ps: MeshPass::new("Transparent.AccumulationInFront"),
        }
    }
}

impl TransparentPass {
    pub fn sync(&mut self, state: &SceneState) {
        let base = DrawState::WRITE_COLOR | DrawState::DEPTH_LESS_EQUAL | DrawState::BLEND_OIT | state.cull_state;
        let clip = !state.clip_planes.is_empty();
        let (kind, lighting) = (PipelineType::Transparent, state.lighting_type);
        self.accumulation_ps.init(base | DrawState::STENCIL_NEQUAL, Some(STENCIL_MAIN), kind, lighting, clip);
        self.accumulation_in_front_ps.init(base, None, kind, lighting, clip);
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.accumulation_ps.is_empty() && self.accumulation_in_front_ps.is_empty()
    }

    pub fn draw(
        &mut self,
        ctx: &mut Context,
        manager: &Manager,
        view: &mut View,
        res: &SceneResources,
        t: &Targets<'_>,
    ) {
        if self.is_empty() {
            return;
        }
        let device = ctx.device.clone();
        let mut acquire = |label: &str, format| ctx.textures.acquire_2d(&device, label, t.size, format, GBUFFER_USAGE);
        let accumulation_tx = acquire("accumulation_accumulation_tx", wgpu::TextureFormat::Rgba16Float);
        let reveal_tx = acquire("accumulation_reveal_tx", wgpu::TextureFormat::R16Float);
        for (ps, depth) in
            [(&mut self.accumulation_ps, t.depth), (&mut self.accumulation_in_front_ps, t.depth_in_front)]
        {
            if ps.is_empty() {
                continue;
            }
            let clear = [0.0, 0.0, 0.0, 1.0];
            let fb = FrameBuffer::new("Transparent.Accumulation", t.size)
                .depth(depth)
                .color(&accumulation_tx)
                .color(&reveal_tx)
                .clear_color(0, clear)
                .clear_color(1, clear);
            ps.submit(ctx, manager, view, res, &fb);
            if let Some(shader) = ctx.shaders.get("workbench_transparent_resolve", shaders::transparent_resolve) {
                ctx.bind_texture(0, &accumulation_tx.sampled, SamplerState::LINEAR);
                ctx.bind_texture(1, &reveal_tx.sampled, SamplerState::LINEAR);
                let fb = FrameBuffer::new("Transparent.Resolve", t.size).color(t.color);
                fullscreen(ctx, &fb, &shader, DrawState::WRITE_COLOR | DrawState::BLEND_ALPHA, |_| {});
            }
        }
        ctx.unbind_all();
        ctx.textures.release(accumulation_tx);
        ctx.textures.release(reveal_tx);
    }
}

/// `TransparentDepthPass`.
#[derive(Debug)]
pub struct TransparentDepthPass {
    pub main_ps: MeshPass,
    pub in_front_ps: MeshPass,
}

impl Default for TransparentDepthPass {
    fn default() -> Self {
        Self { main_ps: MeshPass::new("TransparentDepth.Main"), in_front_ps: MeshPass::new("TransparentDepth.InFront") }
    }
}

impl TransparentDepthPass {
    pub fn sync(&mut self, state: &SceneState) {
        let base = depth_state(state);
        let clip = !state.clip_planes.is_empty();
        let (opaque, flat) = (PipelineType::Opaque, LightingType::Flat);
        self.in_front_ps.init(base | DrawState::STENCIL_ALWAYS, Some(STENCIL_IN_FRONT), opaque, flat, clip);
        self.main_ps.init(base | DrawState::STENCIL_NEQUAL, Some(STENCIL_MAIN), opaque, flat, clip);
    }

    pub fn draw(
        &mut self,
        ctx: &mut Context,
        manager: &Manager,
        view: &mut View,
        res: &SceneResources,
        t: &Targets<'_>,
    ) {
        let fb = |label, depth| {
            FrameBuffer::new(label, t.size).depth(depth).color_opt(None).color_opt(None).color_opt(t.object_id)
        };
        if !self.in_front_ps.is_empty() {
            self.in_front_ps.submit(ctx, manager, view, res, &fb("TransparentDepth.InFront", t.depth_in_front));
            if let Some(shader) = ctx.shaders.get("workbench_merge_depth", shaders::merge_depth) {
                let state = DrawState::WRITE_DEPTH
                    | DrawState::DEPTH_LESS
                    | DrawState::WRITE_STENCIL
                    | DrawState::STENCIL_EQUAL;
                ctx.bind_texture(0, &t.depth_in_front.sampled, SamplerState::DEFAULT);
                let merge = FrameBuffer::new("TransparentDepth.Merge", t.size).depth(t.depth);
                fullscreen(ctx, &merge, &shader, state, |p| {
                    let mut s = p.state();
                    s.stencil_write_mask = stencil_bits::OBJECT_IN_FRONT;
                    s.stencil_compare_mask = stencil_bits::OBJECT_IN_FRONT;
                    p.set_state(s);
                    p.set_stencil_reference(0xFF);
                });
            }
        }
        if !self.main_ps.is_empty() {
            self.main_ps.submit(ctx, manager, view, res, &fb("TransparentDepth.Main", t.depth));
        }
        ctx.unbind_all();
    }
}
