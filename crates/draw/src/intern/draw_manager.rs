// SPDX-FileCopyrightText: 2022 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/draw_manager.hh and draw_manager.cc (v5.3.1): the buffers
// every object's matrices, bounds and colours live in, and submitting passes: which resources a
// view shows, the draw commands for them, then the draws.
//
// On devices without indirect draws that can start at any instance (`Capabilities`), bounds,
// visibility and commands are worked out on the CPU instead.

use crate::intern::draw_context::ObjectRef;
use crate::intern::draw_handle::{ResourceHandle, ResourceId};
use crate::intern::draw_pass::Pass;
use crate::intern::draw_shader_shared::{
    DRW_FINALIZE_GROUP_SIZE, DRW_OBJ_INFOS_SLOT, DRW_OBJ_MAT_SLOT, DRW_VIEW_CULLING_UBO_SLOT, DRW_VIEW_UBO_SLOT,
    DRW_VISIBILITY_GROUP_SIZE, ObjectBounds, ObjectInfos, ObjectMatrices,
};
use crate::intern::draw_view::View;
use blenlib::Float4x4;
use gpu::{Context, FrameBuffer, Frequency, PushType, ShaderCreateInfo, StorageVectorBuffer};
use std::sync::atomic::{AtomicU32, Ordering};

static SYNC_COUNTER: AtomicU32 = AtomicU32::new(1);

/// `draw::Manager`.
#[derive(Debug)]
pub struct Manager {
    matrices: StorageVectorBuffer<ObjectMatrices>,
    bounds: StorageVectorBuffer<ObjectBounds>,
    infos: StorageVectorBuffer<ObjectInfos>,
    sync_counter: u32,
    /// Whether the CPU finished the bounds that are in the buffers.
    finalized_on_cpu: bool,
    /// Make draws on the CPU even where the GPU could (tests).
    pub force_cpu: bool,
}

#[must_use]
pub fn resource_finalize_info() -> ShaderCreateInfo {
    ShaderCreateInfo::new("draw_resource_finalize")
        .compute("draw_resource_finalize.wgsl", "resource_finalize")
        .storage(0, "matrix_buf", "array<ObjectMatrices>", Frequency::Pass)
        .storage_write(1, "bounds_buf", "array<ObjectBounds>")
        .storage_write(2, "infos_buf", "array<ObjectInfos>")
        .push_constant("resource_first", PushType::I32, 0)
        .push_constant("resource_len", PushType::I32, 0)
}

#[must_use]
pub fn visibility_info() -> ShaderCreateInfo {
    ShaderCreateInfo::new("draw_visibility_compute")
        .compute("draw_visibility.wgsl", "visibility")
        .storage(0, "bounds_buf", "array<ObjectBounds>", Frequency::Pass)
        .storage_write(1, "visibility_buf", "array<atomic<u32>>")
        .uniform(DRW_VIEW_CULLING_UBO_SLOT, "view_culling_buf", "array<ViewCullingData, 64>")
        .push_constant("resource_len", PushType::I32, 0)
        .push_constant("view_len", PushType::I32, 0)
        .push_constant("visibility_word_per_draw", PushType::I32, 0)
}

impl Default for Manager {
    fn default() -> Self {
        Self::new()
    }
}

impl Manager {
    #[must_use]
    pub fn new() -> Self {
        Self {
            matrices: StorageVectorBuffer::new("matrix_buf"),
            bounds: StorageVectorBuffer::new("bounds_buf"),
            infos: StorageVectorBuffer::new("infos_buf"),
            sync_counter: 0,
            finalized_on_cpu: false,
            force_cpu: false,
        }
    }

    /// Forgets all resources; they are then added again with `resource_handle`.
    pub fn begin_sync(&mut self) {
        self.sync_counter = SYNC_COUNTER.fetch_add(2, Ordering::Relaxed).wrapping_add(2);
        self.matrices.clear();
        self.bounds.clear();
        self.infos.clear();
        // Resource 0: the identity.
        self.resource_handle(&Float4x4::IDENTITY);
    }

    fn add(&mut self, m: ObjectMatrices, b: ObjectBounds, i: ObjectInfos, inverted: bool) -> ResourceHandle {
        let index = self.matrices.append(m);
        self.bounds.append(b);
        self.infos.append(i);
        ResourceHandle { first: ResourceId::new(index, inverted), count: 1 }
    }

    /// A resource that is only a transform.
    pub fn resource_handle(&mut self, model: &Float4x4) -> ResourceHandle {
        let inverted = model.is_negative();
        self.add(ObjectMatrices::sync(model), ObjectBounds::none(), ObjectInfos::none(), inverted)
    }

    /// An object's resource.
    pub fn unique_handle(&mut self, ob: &ObjectRef) -> ResourceHandle {
        let inverted = ob.object_to_world.is_negative();
        self.add(
            ObjectMatrices::sync(&ob.object_to_world),
            ObjectBounds::sync(ob.bounds),
            ObjectInfos::sync(ob),
            inverted,
        )
    }

    #[must_use]
    pub fn resource_len(&self) -> u32 {
        self.matrices.as_slice().len() as u32
    }

    /// Whether draws are worked out on the CPU.
    #[must_use]
    pub fn on_cpu(&self, ctx: &Context) -> bool {
        self.force_cpu || !ctx.caps.indirect_first_instance
    }

    /// Finishes every entry's bounds on the CPU.
    fn finalize_cpu(&mut self) {
        let (matrices, infos) = (self.matrices.as_slice(), self.infos.as_slice());
        for ((b, m), i) in self.bounds.as_mut_vec().iter_mut().zip(matrices).zip(infos) {
            *b = b.finalized(m, i);
        }
    }

    /// Uploads the resources and finishes their bounds: those that aren't there already, finished, from
    /// the last sync.
    pub fn end_sync(&mut self, ctx: &mut Context) {
        let on_cpu = self.on_cpu(ctx);
        if on_cpu {
            self.finalize_cpu();
        }
        if std::mem::replace(&mut self.finalized_on_cpu, on_cpu) != on_cpu {
            self.bounds.forget_sent();
            self.infos.forget_sent();
        }
        let changed =
            [self.matrices.changed(&ctx.device), self.bounds.changed(&ctx.device), self.infos.changed(&ctx.device)];
        let changed = changed.into_iter().filter(|r| !r.is_empty());
        let Some(changed) = changed.reduce(|a, b| a.start.min(b.start)..a.end.max(b.end)) else { return };
        // The shader changes bounds and infos where they are, so all three go for each resource.
        self.matrices.push_range(&ctx.queue, changed.clone());
        self.bounds.push_range(&ctx.queue, changed.clone());
        self.infos.push_range(&ctx.queue, changed.clone());
        if on_cpu {
            return;
        }
        let Some(shader) = ctx.shaders.get("draw_resource_finalize", resource_finalize_info) else { return };
        for (slot, b) in [(0, self.matrices.buffer()), (1, self.bounds.buffer()), (2, self.infos.buffer())] {
            if let Some(b) = b {
                ctx.bind_storage(slot, b);
            }
        }
        ctx.push_constant(&shader, "resource_first", &(changed.start as i32).to_ne_bytes());
        ctx.push_constant(&shader, "resource_len", &(changed.end as i32).to_ne_bytes());
        ctx.compute_dispatch(&shader, (changed.len() as u32).div_ceil(DRW_FINALIZE_GROUP_SIZE), 1, 1);
    }

    /// A number that is different whenever the resources are (`fingerprint_get`).
    #[must_use]
    pub fn fingerprint(&self) -> u64 {
        u64::from(self.sync_counter) | (u64::from(self.resource_len()) << 32)
    }

    #[must_use]
    pub fn bounds_buffer(&self) -> Option<&wgpu::Buffer> {
        self.bounds.buffer()
    }

    /// The bounds as they were synced; finished only when the draws are made on the CPU.
    #[must_use]
    pub fn bounds(&self) -> &[ObjectBounds] {
        self.bounds.as_slice()
    }

    #[must_use]
    pub fn matrices(&self) -> &[ObjectMatrices] {
        self.matrices.as_slice()
    }

    #[must_use]
    pub fn infos(&self) -> &[ObjectInfos] {
        self.infos.as_slice()
    }

    /// `compute_visibility`: which resources the view shows.
    pub fn compute_visibility(&self, ctx: &mut Context, view: &mut View) {
        view.manager_fingerprint = self.fingerprint();
        view.upload(&ctx.queue);
        let len = self.resource_len();
        let words = view.visibility_words(len) as usize;
        let device = ctx.device.clone();
        view.visibility_mut().ensure_size(&device, words);
        // All visible, then the shader clears what is not.
        view.visibility_mut().write(&ctx.queue, &vec![u32::MAX; words]);
        let Some(shader) = ctx.shaders.get("draw_visibility_compute", visibility_info) else { return };
        ctx.bind_uniform(DRW_VIEW_CULLING_UBO_SLOT, view.culling_buffer());
        for (slot, b) in [(0, self.bounds.buffer()), (1, view.visibility_buffer())] {
            if let Some(b) = b {
                ctx.bind_storage(slot, b);
            }
        }
        for (name, v) in [
            ("resource_len", len),
            ("view_len", view.view_len()),
            ("visibility_word_per_draw", view.visibility_word_per_draw()),
        ] {
            ctx.push_constant(&shader, name, &(v as i32).to_ne_bytes());
        }
        ctx.compute_dispatch(&shader, len.div_ceil(DRW_VISIBILITY_GROUP_SIZE), 1, 1);
    }

    /// Makes the commands of `pass` for `view`, unless they are the ones it has. `submit` does it
    /// too; doing it for all passes first keeps the compute work from splitting up the drawing.
    pub fn prepare(&self, ctx: &mut Context, pass: &mut Pass, view: &mut View) {
        if pass.is_empty() {
            return;
        }
        if pass.multi().is_some() {
            self.generate_commands(ctx, pass, view);
        } else if pass.manager_fingerprint != self.fingerprint() {
            pass.manager_fingerprint = self.fingerprint();
            pass.upload_simple(ctx);
        }
    }

    /// Draws a pass with nothing culled, its draws made on the CPU.
    pub fn submit_unculled(&self, ctx: &mut Context, pass: &mut Pass, view: &mut View, fb: &FrameBuffer) {
        if pass.is_empty() {
            return;
        }
        let custom = pass.use_custom_ids;
        if let Some(m) = pass.multi_mut() {
            m.generate_commands_cpu(ctx, &|_| true, custom);
        }
        pass.view_fingerprint = 0;
        self.draw(ctx, pass, view, fb);
    }

    fn generate_commands(&self, ctx: &mut Context, pass: &mut Pass, view: &mut View) {
        let (manager, seen) = (self.fingerprint(), view.fingerprint());
        if pass.manager_fingerprint == manager && pass.view_fingerprint == seen {
            return;
        }
        pass.manager_fingerprint = manager;
        pass.view_fingerprint = seen;
        let custom = pass.use_custom_ids;
        if self.on_cpu(ctx) {
            let bounds = self.bounds.as_slice();
            if let Some(m) = pass.multi_mut() {
                let visible = |i: u32| bounds.get(i as usize).is_none_or(|b| view.is_visible(b));
                m.generate_commands_cpu(ctx, &visible, custom);
            }
            return;
        }
        if view.manager_fingerprint != manager {
            self.compute_visibility(ctx, view);
        }
        if let (Some(m), Some(v)) = (pass.multi_mut(), view.visibility_buffer()) {
            m.generate_commands(ctx, v, view.visibility_word_per_draw(), view.view_len(), custom);
        }
    }

    /// As the GPU path of `submit`, with visibility that something else worked out
    /// (`View::compute_visibility` overridden in the original).
    pub fn submit_with_visibility(
        &self,
        ctx: &mut Context,
        pass: &mut Pass,
        view: &mut View,
        visibility: &wgpu::Buffer,
        fb: &FrameBuffer,
    ) {
        if pass.is_empty() {
            return;
        }
        let custom = pass.use_custom_ids;
        if let Some(m) = pass.multi_mut() {
            m.generate_commands(ctx, visibility, view.visibility_word_per_draw(), view.view_len(), custom);
        }
        // The next submission with a view's own visibility has to make its commands again.
        pass.view_fingerprint = 0;
        self.draw(ctx, pass, view, fb);
    }

    /// Binds what all shaders may read: the view and the objects.
    pub fn bind(&self, ctx: &mut Context, view: &mut View) {
        view.upload(&ctx.queue);
        ctx.bind_uniform(DRW_VIEW_UBO_SLOT, view.buffer());
        ctx.bind_uniform(DRW_VIEW_CULLING_UBO_SLOT, view.culling_buffer());
        for (slot, b) in [(DRW_OBJ_MAT_SLOT, self.matrices.buffer()), (DRW_OBJ_INFOS_SLOT, self.infos.buffer())] {
            if let Some(b) = b {
                ctx.bind_storage(slot, b);
            }
        }
    }

    fn draw(&self, ctx: &mut Context, pass: &Pass, view: &mut View, fb: &FrameBuffer) {
        self.bind(ctx, view);
        let inverted = view.is_inverted();
        ctx.render_pass(fb, |p| pass.submit(p, inverted));
    }

    /// Draws passes one after the other, in one render pass.
    pub fn submit_all(&self, ctx: &mut Context, passes: &mut [&mut Pass], view: &mut View, fb: &FrameBuffer) {
        let clears = fb.clears();
        if !clears && passes.iter().all(|p| p.is_empty()) {
            return;
        }
        for pass in passes.iter_mut() {
            self.prepare(ctx, pass, view);
        }
        self.bind(ctx, view);
        let inverted = view.is_inverted();
        ctx.render_pass(fb, |p| {
            for pass in passes.iter().filter(|p| !p.is_empty()) {
                pass.submit(p, inverted);
            }
        });
    }

    /// `Manager::submit`: draws a pass as `view` sees it into `fb`.
    pub fn submit(&self, ctx: &mut Context, pass: &mut Pass, view: &mut View, fb: &FrameBuffer) {
        if pass.is_empty() {
            return;
        }
        self.prepare(ctx, pass, view);
        self.draw(ctx, pass, view, fb);
    }
}
