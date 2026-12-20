// SPDX-FileCopyrightText: 2022 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/draw_pass.hh (v5.3.1): a recorded list of state changes,
// bindings and draws, with sub-passes that are recorded in any order and drawn where they were
// created. A `PassMain` draws through the multi-draw buffer (culled, instanced, batched), a
// `PassSimple` draws exactly what was recorded. A pass is kept and submitted again until
// something it draws changes; only the commands are made anew for a new view.

use crate::intern::draw_command::{DrawMultiBuf, EXPAND_INDEX_SLOT, EXPAND_NOR_SLOT, EXPAND_POS_SLOT};
use crate::intern::draw_handle::ResourceHandle;
use crate::intern::draw_shader_shared::DRW_RESOURCE_ID_SLOT;
use crate::intern::draw_state::DrawState;
use gpu::batch::draw_expanded_parameters;
use gpu::{Batch, Context, PassEncoder, PrimType, SamplerState, Shader, StorageArrayBuffer};
use std::ops::Range;
use std::sync::Arc;

/// A sub-pass of a [`Pass`]; [`Pass::ROOT`] is the pass itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SubPassId(usize);

/// The bytes of a push constant.
#[derive(Debug, Clone, PartialEq)]
pub struct PushValue(Vec<u8>);

macro_rules! push_from {
    ($($t:ty),*) => {$(
        impl From<$t> for PushValue {
            fn from(v: $t) -> Self {
                Self(bytemuck::bytes_of(&v).to_vec())
            }
        }
    )*};
}
push_from!(i32, u32, f32, [f32; 2], [i32; 2], [f32; 3], [f32; 4], [[f32; 4]; 3], [[f32; 4]; 4]);

impl From<bool> for PushValue {
    fn from(v: bool) -> Self {
        Self::from(i32::from(v))
    }
}

impl PushValue {
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

/// `command::Undetermined`.
#[derive(Debug, Clone)]
enum Command {
    SubPass(SubPassId),
    ShaderSet(Arc<Shader>),
    StateSet(DrawState),
    StencilSet {
        write_mask: u8,
        reference: u8,
        compare_mask: u8,
    },
    BindTexture {
        slot: u32,
        view: wgpu::TextureView,
        sampler: SamplerState,
    },
    BindUniform {
        slot: u32,
        buffer: wgpu::Buffer,
    },
    BindStorage {
        slot: u32,
        buffer: wgpu::Buffer,
    },
    PushConstant {
        name: &'static str,
        value: PushValue,
    },
    /// Draws of the multi-draw buffer.
    DrawMulti(u32),
    /// A draw of a simple pass: vertices (of the batch, or made up), instances, resource id.
    Draw {
        batch: Option<Batch>,
        prim: PrimType,
        vertices: Range<u32>,
        instances: u32,
        id: ResourceHandle,
    },
}

#[derive(Debug, Clone, Default)]
struct SubPass {
    name: &'static str,
    commands: Vec<Command>,
}

/// `PassMain` or `PassSimple`.
#[derive(Debug)]
pub struct Pass {
    subs: Vec<SubPass>,
    /// The multi-draw buffer of a main pass.
    multi: Option<DrawMultiBuf>,
    /// Resource ids of the draws of a simple pass, by first instance.
    resource_id_buf: StorageArrayBuffer<u32>,
    /// Each draw also has a number of its own for the shader, next to its resource.
    pub use_custom_ids: bool,
    has_draws: bool,
    /// Manager contents and view the commands were made for.
    pub(crate) manager_fingerprint: u64,
    pub(crate) view_fingerprint: u32,
}

impl Pass {
    pub const ROOT: SubPassId = SubPassId(0);

    /// A pass whose draws are culled and batched.
    #[must_use]
    pub fn main(name: &'static str) -> Self {
        Self::create(name, Some(DrawMultiBuf::default()))
    }

    /// A pass that draws what it is told, in that order.
    #[must_use]
    pub fn simple(name: &'static str) -> Self {
        Self::create(name, None)
    }

    fn create(name: &'static str, multi: Option<DrawMultiBuf>) -> Self {
        Self {
            subs: vec![SubPass { name, commands: Vec::new() }],
            multi,
            resource_id_buf: StorageArrayBuffer::new("ResourceIdBuf"),
            use_custom_ids: false,
            has_draws: false,
            manager_fingerprint: 0,
            view_fingerprint: 0,
        }
    }

    /// Forgets everything recorded. Call before recording.
    pub fn init(&mut self) {
        self.subs.truncate(1);
        if let Some(root) = self.subs.first_mut() {
            root.commands.clear();
        }
        if let Some(m) = &mut self.multi {
            m.clear();
        }
        self.has_draws = false;
        self.manager_fingerprint = 0;
        self.view_fingerprint = 0;
    }

    #[must_use]
    pub fn name(&self) -> &'static str {
        self.subs.first().map_or("", |s| s.name)
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        !self.has_draws
    }

    fn push(&mut self, sub: SubPassId, c: Command) {
        if let Some(s) = self.subs.get_mut(sub.0) {
            s.commands.push(c);
        }
    }

    /// Makes a sub-pass of `parent`, drawn at this point of it.
    pub fn sub(&mut self, parent: SubPassId, name: &'static str) -> SubPassId {
        let id = SubPassId(self.subs.len());
        self.subs.push(SubPass { name, commands: Vec::new() });
        self.push(parent, Command::SubPass(id));
        id
    }

    pub fn shader_set(&mut self, sub: SubPassId, shader: &Arc<Shader>) {
        self.push(sub, Command::ShaderSet(shader.clone()));
    }

    /// Sets the state, with stencil masks at their defaults.
    pub fn state_set(&mut self, sub: SubPassId, state: DrawState) {
        self.push(sub, Command::StateSet(state));
    }

    pub fn state_stencil(&mut self, sub: SubPassId, write_mask: u8, reference: u8, compare_mask: u8) {
        self.push(sub, Command::StencilSet { write_mask, reference, compare_mask });
    }

    pub fn bind_texture(&mut self, sub: SubPassId, slot: u32, view: &wgpu::TextureView, sampler: SamplerState) {
        self.push(sub, Command::BindTexture { slot, view: view.clone(), sampler });
    }

    pub fn bind_uniform(&mut self, sub: SubPassId, slot: u32, buffer: &wgpu::Buffer) {
        self.push(sub, Command::BindUniform { slot, buffer: buffer.clone() });
    }

    pub fn bind_storage(&mut self, sub: SubPassId, slot: u32, buffer: &wgpu::Buffer) {
        self.push(sub, Command::BindStorage { slot, buffer: buffer.clone() });
    }

    pub fn push_constant(&mut self, sub: SubPassId, name: &'static str, value: impl Into<PushValue>) {
        self.push(sub, Command::PushConstant { name, value: value.into() });
    }

    /// Changes a value recorded before, where it depends on the view and the draws do not.
    pub fn push_constant_update(&mut self, sub: SubPassId, name: &'static str, value: impl Into<PushValue>) {
        let commands = self.subs.get_mut(sub.0).map(|s| s.commands.iter_mut()).into_iter().flatten();
        let value = value.into();
        for c in commands {
            if let Command::PushConstant { name: n, value: v } = c
                && *n == name
            {
                *v = value.clone();
            }
        }
    }

    /// Changes the texture in a slot, or binds one before everything else in `sub`.
    pub fn bind_texture_update(&mut self, sub: SubPassId, slot: u32, view: &wgpu::TextureView, sampler: SamplerState) {
        let Some(s) = self.subs.get_mut(sub.0) else { return };
        let command = Command::BindTexture { slot, view: view.clone(), sampler };
        let old = s.commands.iter_mut().find(|c| matches!(c, Command::BindTexture { slot: n, .. } if *n == slot));
        match old {
            Some(c) => *c = command,
            None => s.commands.insert(0, command),
        }
    }

    /// Draws `batch` for each resource of `handle`.
    pub fn draw(&mut self, sub: SubPassId, batch: &Batch, handle: ResourceHandle, custom_id: u32) {
        self.draw_ex(sub, batch, None, 1, handle, custom_id, None);
    }

    /// Draws each primitive of `batch` as `count` primitives of type `prim`, made up by the
    /// vertex shader from the batch's buffers (`draw_expand`).
    pub fn draw_expand(&mut self, sub: SubPassId, batch: &Batch, prim: PrimType, count: u32, handle: ResourceHandle) {
        self.draw_ex(sub, batch, None, 1, handle, 0, Some((prim, count)));
    }

    /// Draws part of a batch, several times, with everything there is to say about it.
    pub fn draw_ex(
        &mut self,
        sub: SubPassId,
        batch: &Batch,
        vertices: Option<Range<u32>>,
        instance_len: u32,
        handle: ResourceHandle,
        custom_id: u32,
        expand: Option<(PrimType, u32)>,
    ) {
        self.has_draws = true;
        let Some(multi) = &mut self.multi else {
            let vertices = vertices.unwrap_or(0..batch.len);
            let vertices = batch.first + vertices.start..batch.first + vertices.end;
            let c = Command::Draw {
                batch: Some(batch.clone()),
                prim: batch.prim,
                vertices,
                instances: instance_len,
                id: handle,
            };
            self.push(sub, c);
            return;
        };
        let Some(s) = self.subs.get_mut(sub.0) else { return };
        let draw = match s.commands.last() {
            Some(Command::DrawMulti(n)) => *n,
            // Something changed since the last draw: a new set of groups.
            _ => {
                let n = multi.begin_draws();
                s.commands.push(Command::DrawMulti(n));
                n
            }
        };
        multi.append_draw(draw, batch, instance_len, vertices, handle, custom_id, expand);
    }

    /// Draws `batch` several times in a simple pass, each primitive as `expand` says, made up by the
    /// vertex shader from the batch's buffers (`draw_expand` with an instance count).
    pub fn draw_shape(&mut self, sub: SubPassId, batch: &Batch, expand: (PrimType, u32), instances: u32) {
        let (prim, count) = expand;
        let Some((first, len)) = draw_expanded_parameters(batch.prim, prim, batch.first, batch.len, count) else {
            return;
        };
        if let Some(pos) = batch.buffers.attribute("pos") {
            self.bind_storage(sub, EXPAND_POS_SLOT, &pos.buffer);
        }
        if let Some(elem) = &batch.buffers.elem {
            self.bind_storage(sub, EXPAND_INDEX_SLOT, elem);
        }
        if let Some(nor) = batch.buffers.attribute("nor") {
            self.bind_storage(sub, EXPAND_NOR_SLOT, &nor.buffer);
        }
        self.has_draws = true;
        let id = ResourceHandle::default();
        self.push(sub, Command::Draw { batch: None, prim, vertices: first..first + len, instances, id });
    }

    /// Draws vertices the shader makes up. In a simple pass only.
    pub fn draw_procedural(&mut self, sub: SubPassId, prim: PrimType, instances: u32, vertex_len: u32) {
        self.has_draws = true;
        let id = ResourceHandle::default();
        self.push(sub, Command::Draw { batch: None, prim, vertices: 0..vertex_len, instances, id });
    }

    pub(crate) fn multi_mut(&mut self) -> Option<&mut DrawMultiBuf> {
        self.multi.as_mut()
    }

    /// The multi-draw buffer, made if this is a simple pass.
    pub fn multi_mut_for_tests(&mut self) -> &mut DrawMultiBuf {
        self.multi.get_or_insert_with(DrawMultiBuf::default)
    }

    /// The multi-draw buffer of a main pass.
    #[must_use]
    pub fn multi(&self) -> Option<&DrawMultiBuf> {
        self.multi.as_ref()
    }

    /// Puts the resource ids of a simple pass's draws where their shaders look for them. The
    /// first one is the identity, for draws without a resource.
    pub(crate) fn upload_simple(&mut self, ctx: &mut Context) {
        let mut ids = vec![0u32];
        for c in self.subs.iter().flat_map(|s| &s.commands) {
            if let Command::Draw { instances, id, .. } = c
                && id.is_valid()
            {
                ids.extend(std::iter::repeat_n(id.first.index(), *instances as usize));
            }
        }
        self.resource_id_buf.ensure_size(&ctx.device, ids.len());
        self.resource_id_buf.write(&ctx.queue, &ids);
    }

    /// Draws the pass (`submit`). The commands must have been made before the render pass began.
    pub(crate) fn submit(&self, pass: &mut PassEncoder<'_>, inverted_view: bool) {
        match &self.multi {
            Some(m) => m.bind(pass.ctx),
            None => {
                if let Some(b) = self.resource_id_buf.buffer() {
                    pass.ctx.bind_storage(DRW_RESOURCE_ID_SLOT, b);
                }
            }
        }
        let mut instance_offset = 1;
        self.submit_sub(pass, Self::ROOT, inverted_view, &mut instance_offset);
    }

    fn submit_sub(&self, pass: &mut PassEncoder<'_>, sub: SubPassId, inverted_view: bool, instance_offset: &mut u32) {
        let Some(s) = self.subs.get(sub.0) else { return };
        for c in &s.commands {
            match c {
                Command::SubPass(id) => self.submit_sub(pass, *id, inverted_view, instance_offset),
                Command::ShaderSet(shader) => pass.set_shader(shader),
                Command::StateSet(state) => pass.set_state(state.to_gpu()),
                Command::StencilSet { write_mask, reference, compare_mask } => {
                    let mut state = pass.state();
                    state.stencil_write_mask = *write_mask;
                    state.stencil_compare_mask = *compare_mask;
                    pass.set_state(state);
                    pass.set_stencil_reference(*reference);
                }
                Command::BindTexture { slot, view, sampler } => pass.ctx.bind_texture(*slot, view, *sampler),
                Command::BindUniform { slot, buffer } => pass.ctx.bind_uniform(*slot, buffer),
                Command::BindStorage { slot, buffer } => pass.ctx.bind_storage(*slot, buffer),
                Command::PushConstant { name, value } => pass.push_constant(name, value.bytes()),
                Command::DrawMulti(n) => {
                    if let Some(m) = &self.multi {
                        m.execute(pass, *n, inverted_view);
                    }
                }
                Command::Draw { batch, prim, vertices, instances, id } => {
                    let first = if id.is_valid() {
                        *instance_offset += instances;
                        *instance_offset - instances
                    } else {
                        0
                    };
                    pass.set_invert_facing(id.first.has_inverted_handedness() != inverted_view);
                    match batch {
                        Some(b) => pass.draw(b, vertices.clone(), first..first + instances),
                        None => pass.draw_procedural(*prim, vertices.clone(), first..first + instances),
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intern::draw_handle::ResourceId;
    use gpu::BatchBuffers;

    #[test]
    fn a_state_change_starts_new_draws() {
        let b = Batch::new(PrimType::Tris, BatchBuffers::new(Vec::new(), None), 0, 3);
        let h = ResourceHandle { first: ResourceId::new(1, false), count: 1 };
        let mut p = Pass::main("test");
        assert!(p.is_empty());
        p.draw(Pass::ROOT, &b, h, 0);
        p.draw(Pass::ROOT, &b, h, 0);
        p.state_set(Pass::ROOT, DrawState::WRITE_COLOR);
        p.draw(Pass::ROOT, &b, h, 0);
        let sub = p.sub(Pass::ROOT, "sub");
        p.draw(sub, &b, h, 0);
        // Recorded later, drawn where the sub-pass was made.
        p.draw(Pass::ROOT, &b, h, 0);
        let multi: Vec<u32> = p.subs[0]
            .commands
            .iter()
            .filter_map(|c| if let Command::DrawMulti(n) = c { Some(*n) } else { None })
            .collect();
        assert_eq!(multi, vec![0, 1, 3]);
        assert_eq!(p.multi().map(DrawMultiBuf::prototypes_len), Some(5));
        p.init();
        assert!(p.is_empty());
        assert_eq!(p.subs.len(), 1);
    }
}
