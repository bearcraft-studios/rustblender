// SPDX-FileCopyrightText: 2016 by Mike Erwin. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/intern/gpu_context.cc, gpu_compute.cc and the binding and command
// tables of gpu/vulkan (v5.3.1): records passes and dispatches into one command buffer, with
// resources bound by slot as the original's shaders expect.

use crate::batch::{Batch, BatchBuffers, PrimType};
use crate::create_info::{Frequency, PUSH_GROUP, ResourceKind, TextureType};
use crate::device::{Capabilities, Gpu};
use crate::framebuffer::FrameBuffer;
use crate::shader::{PipelineKey, Shader, ShaderLibrary, SourceLookup};
use crate::state::State;
use crate::texture::{SamplerState, TexturePool};
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

const UNIFORM_SLOTS: usize = 16;
const STORAGE_SLOTS: usize = 16;
const TEXTURE_SLOTS: usize = 24;
/// Push constant blocks sit this far apart (the alignment of dynamic offsets).
const PUSH_STRIDE: usize = 256;
/// Blocks in one buffer of push constants.
const PUSH_BLOCKS: usize = 256;
/// Submissions a bind group is kept for after its last use.
const GROUP_KEEP: u64 = 8;

/// What is bound to the slots, by kind.
#[derive(Debug, Default)]
struct Bindings {
    uniforms: [Option<wgpu::Buffer>; UNIFORM_SLOTS],
    storages: [Option<wgpu::Buffer>; STORAGE_SLOTS],
    textures: [Option<(wgpu::TextureView, SamplerState)>; TEXTURE_SLOTS],
    /// Goes up with every change.
    generation: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum BindKey {
    Buffer(wgpu::Buffer),
    Texture(wgpu::TextureView),
    Sampler(wgpu::Sampler),
}

#[derive(Debug)]
struct CachedGroup {
    group: wgpu::BindGroup,
    last_used: u64,
}

/// The push constants of the current shader and the buffers they are passed in.
#[derive(Debug, Default)]
struct PushState {
    data: Vec<u8>,
    /// The shader `data` belongs to.
    shader: u64,
    dirty: bool,
    /// Where the current block was put: buffer and offset.
    at: (usize, u32),
    buffers: Vec<(wgpu::Buffer, Vec<u8>)>,
    used: usize,
}

/// How much was recorded, for tests and benchmarks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counters {
    /// Draw calls; a multi-draw counts once.
    pub draws: u64,
    pub dispatches: u64,
    pub render_passes: u64,
    pub bind_groups: u64,
}

/// Records GPU work (`gpu::Context`).
#[derive(Debug)]
pub struct Context {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub caps: Capabilities,
    pub shaders: ShaderLibrary,
    pub textures: TexturePool,
    encoder: Option<wgpu::CommandEncoder>,
    compute: Option<wgpu::ComputePass<'static>>,
    bindings: Bindings,
    push: PushState,
    groups: HashMap<(u64, u32, Vec<BindKey>), CachedGroup>,
    samplers: HashMap<SamplerState, wgpu::Sampler>,
    dummy_vertex: wgpu::Buffer,
    /// Goes up with every submission.
    frame: u64,
    pub counters: Counters,
}

/// The buffers of draws whose shader makes up its vertices.
static NO_BUFFERS: BatchBuffers = BatchBuffers { id: u64::MAX, verts: Vec::new(), elem: None };

impl Context {
    /// A context on `gpu` that finds shader sources through `sources` (after this crate's own).
    #[must_use]
    pub fn new(gpu: &Gpu, sources: Box<SourceLookup>) -> Self {
        let lookup = move |name: &str| {
            crate::SOURCES.iter().find(|(n, _)| *n == name).map(|(_, s)| *s).or_else(|| sources(name))
        };
        let cache = gpu.pipeline_cache.as_ref().map(|c| c.cache.clone());
        Self {
            device: gpu.device.clone(),
            queue: gpu.queue.clone(),
            caps: gpu.caps,
            shaders: ShaderLibrary::new(&gpu.device, Box::new(lookup), cache),
            textures: TexturePool::default(),
            encoder: None,
            compute: None,
            bindings: Bindings::default(),
            push: PushState::default(),
            groups: HashMap::new(),
            samplers: HashMap::new(),
            dummy_vertex: gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("missing attribute"),
                size: 64,
                usage: wgpu::BufferUsages::VERTEX,
                mapped_at_creation: false,
            }),
            frame: 0,
            counters: Counters::default(),
        }
    }

    /// The command encoder, with no pass open on it.
    pub fn encoder(&mut self) -> &mut wgpu::CommandEncoder {
        self.compute = None;
        self.encoder.get_or_insert_with(|| {
            self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("draw") })
        })
    }

    pub fn bind_uniform(&mut self, slot: u32, buffer: &wgpu::Buffer) {
        if let Some(s) = self.bindings.uniforms.get_mut(slot as usize)
            && s.as_ref() != Some(buffer)
        {
            *s = Some(buffer.clone());
            self.bindings.generation += 1;
        }
    }

    pub fn bind_storage(&mut self, slot: u32, buffer: &wgpu::Buffer) {
        if let Some(s) = self.bindings.storages.get_mut(slot as usize)
            && s.as_ref() != Some(buffer)
        {
            *s = Some(buffer.clone());
            self.bindings.generation += 1;
        }
    }

    pub fn bind_texture(&mut self, slot: u32, view: &wgpu::TextureView, sampler: SamplerState) {
        if let Some(s) = self.bindings.textures.get_mut(slot as usize)
            && s.as_ref().is_none_or(|(v, sm)| v != view || *sm != sampler)
        {
            *s = Some((view.clone(), sampler));
            self.bindings.generation += 1;
        }
    }

    /// Forgets every binding, so that no later pass finds one by accident and no texture is kept
    /// alive by it.
    pub fn unbind_all(&mut self) {
        self.bindings = Bindings { generation: self.bindings.generation + 1, ..Default::default() };
    }

    fn sampler(&mut self, state: SamplerState) -> wgpu::Sampler {
        let border = self.caps.clamp_to_border;
        self.samplers.entry(state).or_insert_with(|| state.create(&self.device, border)).clone()
    }

    /// Makes `shader`'s push constants the current ones, at zero unless they already were.
    fn push_use(&mut self, shader: &Shader) {
        if self.push.shader != shader.id {
            self.push.shader = shader.id;
            self.push.data.clear();
            self.push.data.resize(shader.info.push_size() as usize, 0);
            self.push.dirty = true;
        }
    }

    /// Sets a push constant of `shader` by name; its other ones keep their values while the same
    /// shader stays in use. A name the shader does not have is ignored, as in the original.
    pub fn push_constant(&mut self, shader: &Shader, name: &str, value: &[u8]) {
        self.push_use(shader);
        let Some(p) = shader.info.push_constants.iter().find(|p| p.name == name) else { return };
        let n = value.len().min(p.size as usize);
        let at = p.offset as usize;
        if let (Some(dst), Some(src)) = (self.push.data.get_mut(at..at + n), value.get(..n))
            && dst != src
        {
            dst.copy_from_slice(src);
            self.push.dirty = true;
        }
    }

    /// Puts the push constants where the GPU will find them; gives their bind group and offset.
    fn push_flush(&mut self, shader: &Shader) -> Option<(wgpu::BindGroup, u32)> {
        self.push_use(shader);
        let size = self.push.data.len();
        if size == 0 || size > PUSH_STRIDE {
            return None;
        }
        if self.push.dirty {
            self.push.dirty = false;
            let (chunk, block) = (self.push.used / PUSH_BLOCKS, self.push.used % PUSH_BLOCKS);
            self.push.used += 1;
            if chunk >= self.push.buffers.len() {
                let bytes = PUSH_BLOCKS * PUSH_STRIDE;
                let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("push constants"),
                    size: bytes as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                self.push.buffers.push((buffer, vec![0; bytes]));
            }
            let at = block * PUSH_STRIDE;
            let dst = self.push.buffers.get_mut(chunk).and_then(|(_, d)| d.get_mut(at..at + size))?;
            dst.copy_from_slice(&self.push.data);
            self.push.at = (chunk, at as u32);
        }
        let (chunk, offset) = self.push.at;
        let buffer = self.push.buffers.get(chunk)?.0.clone();
        let key = (shader.id, PUSH_GROUP, vec![BindKey::Buffer(buffer.clone())]);
        let frame = self.frame;
        if let Some(g) = self.groups.get_mut(&key) {
            g.last_used = frame;
            return Some((g.group.clone(), offset));
        }
        let [.., layout] = &shader.groups;
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("push constants"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &buffer,
                    offset: 0,
                    size: wgpu::BufferSize::new(size as u64),
                }),
            }],
        });
        self.counters.bind_groups += 1;
        self.groups.insert(key, CachedGroup { group: group.clone(), last_used: frame });
        Some((group, offset))
    }

    /// The bind group of `frequency` for what is bound now. `Ok(None)` when the shader needs no
    /// such group, an error naming the resource that is not bound.
    fn bind_group(&mut self, shader: &Shader, frequency: Frequency) -> Result<Option<wgpu::BindGroup>, String> {
        let mut keys = Vec::new();
        let mut bindings = Vec::new();
        for (binding, r) in shader.info.group(frequency) {
            let slot = r.slot as usize;
            let missing = || format!("{}: nothing bound to {} (slot {slot})", shader.name(), r.name);
            match &r.kind {
                ResourceKind::Uniform(_) => {
                    keys.push(BindKey::Buffer(
                        self.bindings.uniforms.get(slot).cloned().flatten().ok_or_else(missing)?,
                    ));
                    bindings.push(binding);
                }
                ResourceKind::Storage { .. } => {
                    keys.push(BindKey::Buffer(
                        self.bindings.storages.get(slot).cloned().flatten().ok_or_else(missing)?,
                    ));
                    bindings.push(binding);
                }
                ResourceKind::Texture { ty, sampler } => {
                    let (view, mut state) = self.bindings.textures.get(slot).cloned().flatten().ok_or_else(missing)?;
                    keys.push(BindKey::Texture(view));
                    bindings.push(binding);
                    if *sampler {
                        if !matches!(ty, TextureType::Float2D | TextureType::Float2DArray) {
                            state.linear = false;
                        }
                        keys.push(BindKey::Sampler(self.sampler(state)));
                        bindings.push(binding + 1);
                    }
                }
            }
        }
        // The push constants' group comes after the batch group, which then has to exist too.
        if keys.is_empty() && frequency == Frequency::Batch && shader.info.push_size() == 0 {
            return Ok(None);
        }
        let key = (shader.id, frequency.group(), keys);
        let frame = self.frame;
        if let Some(g) = self.groups.get_mut(&key) {
            g.last_used = frame;
            return Ok(Some(g.group.clone()));
        }
        let entries: Vec<wgpu::BindGroupEntry<'_>> = key
            .2
            .iter()
            .zip(&bindings)
            .map(|(k, &binding)| wgpu::BindGroupEntry {
                binding,
                resource: match k {
                    BindKey::Buffer(b) => b.as_entire_binding(),
                    BindKey::Texture(v) => wgpu::BindingResource::TextureView(v),
                    BindKey::Sampler(s) => wgpu::BindingResource::Sampler(s),
                },
            })
            .collect();
        let [pass, batch, _] = &shader.groups;
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(shader.name()),
            layout: if frequency == Frequency::Pass { pass } else { batch },
            entries: &entries,
        });
        self.counters.bind_groups += 1;
        self.groups.insert(key, CachedGroup { group: group.clone(), last_used: frame });
        Ok(Some(group))
    }

    /// `GPU_compute_dispatch` with what is bound now.
    pub fn compute_dispatch(&mut self, shader: &Shader, x: u32, y: u32, z: u32) {
        let groups = match (self.bind_group(shader, Frequency::Pass), self.bind_group(shader, Frequency::Batch)) {
            (Ok(a), Ok(b)) => [a, b],
            (Err(e), _) | (_, Err(e)) => {
                log::error!("{e}");
                return;
            }
        };
        let push = self.push_flush(shader);
        let Some(pipeline) = shader.compute_pipeline(&self.device).cloned() else { return };
        if self.compute.is_none() {
            let pass = self
                .encoder()
                .begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("compute"), timestamp_writes: None })
                .forget_lifetime();
            self.compute = Some(pass);
        }
        let Some(pass) = &mut self.compute else { return };
        pass.set_pipeline(&pipeline);
        for (i, g) in groups.iter().enumerate() {
            if let Some(g) = g {
                pass.set_bind_group(i as u32, g, &[]);
            }
        }
        if let Some((g, offset)) = &push {
            pass.set_bind_group(PUSH_GROUP, g, &[*offset]);
        }
        pass.dispatch_workgroups(x, y, z);
        self.counters.dispatches += 1;
    }

    /// Records a render pass into `fb`.
    pub fn render_pass<R>(&mut self, fb: &FrameBuffer, f: impl FnOnce(&mut PassEncoder<'_>) -> R) -> R {
        let pass = fb.begin(self.encoder());
        self.counters.render_passes += 1;
        let mut e = PassEncoder {
            colors: fb.colors.iter().map(|c| c.as_ref().map(|a| a.format)).collect(),
            depth: fb.depth.as_ref().map(|d| d.format),
            ctx: self,
            pass,
            shader: None,
            state: State::default(),
            bound_generation: 0,
            bound_shader: 0,
            bound_buffers: 0,
            pipeline: None,
            vertex_formats: Vec::new(),
        };
        f(&mut e)
    }

    /// Copies a whole texture into another of the same size and format (`GPU_texture_copy`).
    pub fn texture_copy(&mut self, dst: &wgpu::Texture, src: &wgpu::Texture) {
        let size = src.size();
        self.encoder().copy_texture_to_texture(src.as_image_copy(), dst.as_image_copy(), size);
    }

    /// Fills a storage buffer with zeros.
    pub fn clear_buffer(&mut self, buffer: &wgpu::Buffer) {
        self.encoder().clear_buffer(buffer, 0, None);
    }

    /// Submits everything recorded so far (`GPU_flush`).
    pub fn flush(&mut self) -> wgpu::SubmissionIndex {
        self.compute = None;
        let mut left = self.push.used;
        for (buffer, data) in &self.push.buffers {
            let blocks = left.min(PUSH_BLOCKS);
            if let Some(d) = data.get(..blocks * PUSH_STRIDE)
                && !d.is_empty()
            {
                crate::uploads::add(d.len());
                self.queue.write_buffer(buffer, 0, d);
            }
            left -= blocks;
        }
        self.push.used = 0;
        self.push.dirty = true;
        let frame = self.frame;
        self.groups.retain(|_, g| frame - g.last_used < GROUP_KEEP);
        self.frame += 1;
        self.queue.submit(self.encoder.take().map(wgpu::CommandEncoder::finish))
    }
}

/// A render pass being recorded.
pub struct PassEncoder<'c> {
    pub ctx: &'c mut Context,
    pass: wgpu::RenderPass<'static>,
    colors: Vec<Option<wgpu::TextureFormat>>,
    depth: Option<wgpu::TextureFormat>,
    shader: Option<Arc<Shader>>,
    state: State,
    /// Binding generation, shader and batch buffers the pass was last set up for.
    bound_generation: u64,
    bound_shader: u64,
    bound_buffers: u64,
    pipeline: Option<(PipelineKey, u64)>,
    vertex_formats: Vec<Option<wgpu::VertexFormat>>,
}

impl PassEncoder<'_> {
    pub fn set_shader(&mut self, shader: &Arc<Shader>) {
        if self.shader.as_ref().is_none_or(|s| s.id != shader.id) {
            self.shader = Some(shader.clone());
        }
    }

    pub fn set_state(&mut self, state: State) {
        self.state = state;
    }

    #[must_use]
    pub fn state(&self) -> State {
        self.state
    }

    /// Winding of mirrored geometry (`GPU_front_facing`).
    pub fn set_invert_facing(&mut self, invert: bool) {
        self.state.invert_facing = invert;
    }

    pub fn set_stencil_reference(&mut self, reference: u8) {
        self.pass.set_stencil_reference(u32::from(reference));
    }

    /// Sets a push constant of the current shader.
    pub fn push_constant(&mut self, name: &str, value: &[u8]) {
        if let Some(s) = self.shader.clone() {
            self.ctx.push_constant(&s, name, value);
        }
    }

    /// Sets up pipeline, bindings and buffers for a draw. False when something is missing.
    fn prepare(&mut self, buffers: &BatchBuffers, prim: PrimType) -> bool {
        let Some(shader) = self.shader.clone() else { return false };
        let shader_changed = self.bound_shader != shader.id;
        let buffers_changed = shader_changed || self.bound_buffers != buffers.id;
        if buffers_changed {
            self.vertex_formats = shader.vertex_formats(buffers);
        }
        let key = PipelineKey {
            state: self.state,
            topology: prim.topology(),
            vertex: std::mem::take(&mut self.vertex_formats),
            colors: std::mem::take(&mut self.colors),
            depth: self.depth,
        };
        let same = self.pipeline.as_ref().is_some_and(|(k, id)| *id == shader.id && *k == key);
        let ready = same || {
            let p = shader.pipeline(&self.ctx.device, &key);
            if let Some(p) = &p {
                self.pass.set_pipeline(p);
                self.pipeline = Some((key.clone(), shader.id));
            }
            p.is_some()
        };
        self.vertex_formats = key.vertex;
        self.colors = key.colors;
        if !ready {
            return false;
        }
        if buffers_changed {
            for (slot, input) in shader.info.vertex_in.iter().enumerate() {
                let buffer = buffers.attribute(input.name).map_or(&self.ctx.dummy_vertex, |v| &v.buffer);
                self.pass.set_vertex_buffer(slot as u32, buffer.slice(..));
            }
            if let Some(e) = &buffers.elem {
                self.pass.set_index_buffer(e.slice(..), wgpu::IndexFormat::Uint32);
            }
            self.bound_buffers = buffers.id;
        }
        if shader_changed || self.bound_generation != self.ctx.bindings.generation {
            for (index, frequency) in [(0, Frequency::Pass), (1, Frequency::Batch)] {
                match self.ctx.bind_group(&shader, frequency) {
                    Ok(Some(g)) => self.pass.set_bind_group(index, &g, &[]),
                    Ok(None) => {}
                    Err(e) => {
                        log::error!("{e}");
                        return false;
                    }
                }
            }
            self.bound_generation = self.ctx.bindings.generation;
            self.bound_shader = shader.id;
        }
        if (shader_changed || self.ctx.push.dirty)
            && let Some((g, offset)) = self.ctx.push_flush(&shader)
        {
            self.pass.set_bind_group(PUSH_GROUP, &g, &[offset]);
        }
        self.ctx.counters.draws += 1;
        true
    }

    /// Draws a range of a batch's indices (or vertices, without an index buffer).
    pub fn draw(&mut self, batch: &Batch, range: Range<u32>, instances: Range<u32>) {
        if !self.prepare(&batch.buffers, batch.prim) {
            return;
        }
        if batch.is_indexed() {
            self.pass.draw_indexed(range, 0, instances);
        } else {
            self.pass.draw(range, instances);
        }
    }

    /// Draws vertices a shader makes up itself (`draw_procedural`).
    pub fn draw_procedural(&mut self, prim: PrimType, vertices: Range<u32>, instances: Range<u32>) {
        if self.prepare(&NO_BUFFERS, prim) {
            self.pass.draw(vertices, instances);
        }
    }

    /// `count` indexed draws of `buffers` from tightly packed commands (5 words each).
    pub fn multi_draw_indexed_indirect(
        &mut self,
        buffers: &BatchBuffers,
        prim: PrimType,
        commands: &wgpu::Buffer,
        first: u32,
        count: u32,
    ) {
        if self.prepare(buffers, prim) {
            self.pass.multi_draw_indexed_indirect(commands, u64::from(first) * 20, count);
        }
    }

    /// `count` draws without an index buffer from tightly packed commands (4 words each).
    /// `buffers` gives the vertex inputs, `None` for shaders that make up their vertices.
    pub fn multi_draw_indirect(
        &mut self,
        buffers: Option<&BatchBuffers>,
        prim: PrimType,
        commands: &wgpu::Buffer,
        first: u32,
        count: u32,
    ) {
        if self.prepare(buffers.unwrap_or(&NO_BUFFERS), prim) {
            self.pass.multi_draw_indirect(commands, u64::from(first) * 16, count);
        }
    }
}
