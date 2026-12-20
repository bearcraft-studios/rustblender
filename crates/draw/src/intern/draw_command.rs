// SPDX-FileCopyrightText: 2022 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/draw_command.hh and draw_command.cc (v5.3.1): the
// multi-draw buffer of a pass. Every draw becomes a prototype in the group of its batch and state;
// a compute shader then keeps the prototypes of visible resources and writes the indirect draw
// commands, so culling and instancing cost the CPU nothing per object.
//
// Where this differs: the original issues one indirect draw per group. Here the commands of groups
// that follow each other with the same buffers lie next to each other, and such a run is one
// multi-draw (see `gpu::mesh_pool`, which puts many meshes in the same buffers).

use crate::intern::draw_handle::ResourceHandle;
use crate::intern::draw_shader_shared::{DRW_COMMAND_GROUP_SIZE, DRW_RESOURCE_ID_SLOT, DrawGroup, DrawPrototype};
use gpu::batch::draw_expanded_parameters;
use gpu::{Batch, Context, PassEncoder, PrimType, ShaderCreateInfo, StorageArrayBuffer, StorageVectorBuffer};
use std::collections::HashMap;
use std::ops::Range;

/// Storage slots an expanded batch's buffers are read from by its shader.
pub const EXPAND_POS_SLOT: u32 = 3;
pub const EXPAND_INDEX_SLOT: u32 = 4;
pub const EXPAND_NOR_SLOT: u32 = 5;
pub const EXPAND_DATA_SLOT: u32 = 6;

/// What a group draws, kept on the CPU.
#[derive(Debug, Clone)]
struct GroupDesc {
    batch: Batch,
    /// Each primitive of the batch becomes this many of another type, made up by the shader.
    expand: Option<(PrimType, u32)>,
}

/// Consecutive groups drawn with one call per winding.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Run {
    /// A group of the run, for its buffers.
    group: u32,
    indexed: bool,
    /// Commands of mirrored and of other instances, as ranges of the command buffer.
    back: Range<u32>,
    front: Range<u32>,
    /// The groups, in draw order.
    groups: Range<u32>,
}

/// `DrawMulti`: draws between two changes of state.
#[derive(Debug, Clone, Default)]
struct DrawMulti {
    /// In the order they were made; drawn last to first, as the original does.
    groups: Vec<u32>,
    runs: Vec<Run>,
}

/// `DrawMultiBuf`.
#[derive(Debug)]
pub struct DrawMultiBuf {
    draws: Vec<DrawMulti>,
    group_ids: HashMap<(u32, u64), u32>,
    groups: Vec<DrawGroup>,
    descs: Vec<GroupDesc>,
    /// Group numbers in draw order, what `Run::groups` indexes.
    order: Vec<u32>,
    prototypes: Vec<DrawPrototype>,
    group_buf: StorageVectorBuffer<DrawGroup>,
    prototype_buf: StorageVectorBuffer<DrawPrototype>,
    command_indexed_buf: StorageArrayBuffer<u32>,
    command_array_buf: StorageArrayBuffer<u32>,
    resource_id_buf: StorageArrayBuffer<u32>,
    /// Commands of each kind, without the spare one at the end that unused ones are written to.
    indexed_len: u32,
    array_len: u32,
    resource_id_len: u32,
    /// Whether groups and prototypes are on the GPU as they are here.
    uploaded: bool,
    /// Draws made on the CPU: instances of each group by winding.
    cpu_instances: Vec<(Range<u32>, Range<u32>)>,
}

/// The shader that writes the commands.
#[must_use]
pub fn command_generate_info() -> ShaderCreateInfo {
    use gpu::PushType::I32;
    ShaderCreateInfo::new("draw_command_generate")
        .compute("draw_command_generate.wgsl", "command_gen")
        .storage_write(0, "group_buf", "array<DrawGroup>")
        .storage(1, "visibility_buf", "array<u32>", gpu::Frequency::Pass)
        .storage(2, "prototype_buf", "array<DrawPrototype>", gpu::Frequency::Pass)
        .storage_write(3, "command_indexed_buf", "array<u32>")
        .storage_write(4, "command_array_buf", "array<u32>")
        .storage_write(DRW_RESOURCE_ID_SLOT, "resource_id_buf", "array<u32>")
        .push_constant("prototype_len", I32, 0)
        .push_constant("visibility_word_per_draw", I32, 0)
        .push_constant("view_shift", I32, 0)
        .push_constant("view_len", I32, 0)
        .push_constant("use_custom_ids", I32, 0)
}

impl Default for DrawMultiBuf {
    fn default() -> Self {
        Self {
            draws: Vec::new(),
            group_ids: HashMap::new(),
            groups: Vec::new(),
            descs: Vec::new(),
            order: Vec::new(),
            prototypes: Vec::new(),
            group_buf: StorageVectorBuffer::new("DrawGroupBuf"),
            prototype_buf: StorageVectorBuffer::new("DrawPrototypeBuf"),
            command_indexed_buf: StorageArrayBuffer::new("DrawCommandIndexedBuf"),
            command_array_buf: StorageArrayBuffer::new("DrawCommandArrayBuf"),
            resource_id_buf: StorageArrayBuffer::new("ResourceIdBuf"),
            indexed_len: 0,
            array_len: 0,
            resource_id_len: 0,
            uploaded: false,
            cpu_instances: Vec::new(),
        }
    }
}

impl DrawMultiBuf {
    pub fn clear(&mut self) {
        self.draws.clear();
        self.group_ids.clear();
        self.groups.clear();
        self.descs.clear();
        self.order.clear();
        self.prototypes.clear();
        self.uploaded = false;
    }

    /// Starts draws with a new state; gives their number.
    pub fn begin_draws(&mut self) -> u32 {
        self.draws.push(DrawMulti::default());
        (self.draws.len() - 1) as u32
    }

    #[must_use]
    pub fn prototypes_len(&self) -> usize {
        self.prototypes.len()
    }

    /// `append_draw`: adds draws of `batch` for each resource of `handle` to draws number `draw`.
    /// `vertices` draws part of the batch, which then shares its group with nothing.
    pub fn append_draw(
        &mut self,
        draw: u32,
        batch: &Batch,
        instance_len: u32,
        vertices: Option<Range<u32>>,
        handle: ResourceHandle,
        custom_id: u32,
        expand: Option<(PrimType, u32)>,
    ) {
        let Some(cmd) = self.draws.get_mut(draw as usize) else { return };
        self.uploaded = false;
        let range = vertices.clone().unwrap_or(0..batch.len);
        let (first, len) = (batch.first + range.start, range.end - range.start);
        let drawn = match expand {
            None => Some((first, len)),
            Some((prim, count)) => draw_expanded_parameters(batch.prim, prim, first, len, count),
        };
        let Some((vertex_first, vertex_len)) = drawn else { return };
        let key = (draw, batch.id());
        let inverted = handle.first.has_inverted_handedness();
        let mut group_id = if vertices.is_none() { self.group_ids.get(&key).copied() } else { None };
        for res_id in handle.ids() {
            let id = match group_id {
                Some(id) => id,
                None => {
                    let id = self.groups.len() as u32;
                    self.groups.push(DrawGroup {
                        next: cmd.groups.last().copied().unwrap_or(u32::MAX),
                        start: 0,
                        len: 0,
                        front_facing_len: 0,
                        vertex_len: vertex_len as i32,
                        vertex_first: vertex_first as i32,
                        base_index: if batch.is_indexed() && expand.is_none() { 0 } else { -1 },
                        total_counter: 0,
                        front_facing_counter: 0,
                        back_facing_counter: 0,
                        command_back: 0,
                        command_front: 0,
                    });
                    self.descs.push(GroupDesc { batch: batch.clone(), expand });
                    cmd.groups.push(id);
                    if vertices.is_none() {
                        self.group_ids.insert(key, id);
                    }
                    group_id = Some(id);
                    id
                }
            };
            if let Some(g) = self.groups.get_mut(id as usize) {
                g.len += instance_len;
                g.front_facing_len += if inverted { 0 } else { instance_len };
            }
            self.prototypes.push(DrawPrototype { group_id: id, res_id, custom_id, instance_len });
        }
    }

    /// Whether two groups can be drawn by one call.
    fn same_buffers(&self, a: u32, b: u32) -> bool {
        let (Some(a), Some(b)) = (self.descs.get(a as usize), self.descs.get(b as usize)) else { return false };
        std::sync::Arc::ptr_eq(&a.batch.buffers, &b.batch.buffers)
            && a.batch.prim == b.batch.prim
            && a.expand == b.expand
    }

    /// Gives every group its place in the resource ids and its commands, and finds the runs.
    fn layout(&mut self) {
        let mut start = 0;
        for g in &mut self.groups {
            g.start = start;
            start += g.len;
        }
        self.resource_id_len = start;
        self.order.clear();
        let (mut indexed_len, mut array_len) = (0u32, 0u32);
        let mut draws = std::mem::take(&mut self.draws);
        for d in &mut draws {
            d.runs.clear();
            let mut rest: &[u32] = &d.groups;
            while let Some((&first, _)) = rest.split_last() {
                let n = rest.iter().rev().take_while(|g| self.same_buffers(first, **g)).count();
                let (before, run) = rest.split_at(rest.len() - n);
                rest = before;
                let indexed = self.groups.get(first as usize).is_some_and(|g| g.base_index != -1);
                let next = if indexed { &mut indexed_len } else { &mut array_len };
                let groups_start = self.order.len() as u32;
                self.order.extend(run.iter().rev());
                // All mirrored instances' commands first, then the others'.
                let back_start = *next;
                for id in run.iter().rev() {
                    if let Some(g) = self.groups.get_mut(*id as usize) {
                        g.command_back = u32::MAX;
                        if g.len > g.front_facing_len {
                            g.command_back = *next;
                            *next += 1;
                        }
                    }
                }
                let front_start = *next;
                for id in run.iter().rev() {
                    if let Some(g) = self.groups.get_mut(*id as usize) {
                        g.command_front = u32::MAX;
                        if g.front_facing_len > 0 {
                            g.command_front = *next;
                            *next += 1;
                        }
                    }
                }
                d.runs.push(Run {
                    group: first,
                    indexed,
                    back: back_start..front_start,
                    front: front_start..*next,
                    groups: groups_start..self.order.len() as u32,
                });
            }
        }
        self.draws = draws;
        // Commands nobody draws still get written: to the spare one at the end.
        for g in &mut self.groups {
            let spare = if g.base_index != -1 { indexed_len } else { array_len };
            g.command_back = g.command_back.min(spare);
            g.command_front = g.command_front.min(spare);
        }
        self.indexed_len = indexed_len;
        self.array_len = array_len;
    }

    /// `generate_commands` on the GPU, from a visibility buffer.
    pub fn generate_commands(
        &mut self,
        ctx: &mut Context,
        visibility: &wgpu::Buffer,
        visibility_word_per_draw: u32,
        view_len: u32,
        use_custom_ids: bool,
    ) {
        if self.prototypes.is_empty() {
            return;
        }
        if !self.uploaded {
            self.layout();
            self.group_buf.as_mut_vec().clone_from(&self.groups);
            self.prototype_buf.as_mut_vec().clone_from(&self.prototypes);
            self.group_buf.push_update(&ctx.device, &ctx.queue);
            self.prototype_buf.push_update(&ctx.device, &ctx.queue);
            self.uploaded = true;
        }
        let per_instance = if use_custom_ids { 2 } else { 1 };
        self.resource_id_buf.ensure_size(&ctx.device, (self.resource_id_len * view_len * per_instance) as usize);
        self.command_indexed_buf.ensure_size(&ctx.device, (self.indexed_len as usize + 1) * 5);
        self.command_array_buf.ensure_size(&ctx.device, (self.array_len as usize + 1) * 4);
        let Some(shader) = ctx.shaders.get("draw_command_generate", command_generate_info) else { return };
        let buffers = [
            (0, self.group_buf.buffer()),
            (2, self.prototype_buf.buffer()),
            (3, self.command_indexed_buf.buffer()),
            (4, self.command_array_buf.buffer()),
            (DRW_RESOURCE_ID_SLOT, self.resource_id_buf.buffer()),
        ];
        ctx.bind_storage(1, visibility);
        for (slot, b) in buffers {
            if let Some(b) = b {
                ctx.bind_storage(slot, b);
            }
        }
        let shift = 32 - view_len.saturating_sub(1).leading_zeros();
        for (name, v) in [
            ("prototype_len", self.prototypes.len() as i32),
            ("visibility_word_per_draw", visibility_word_per_draw as i32),
            ("view_shift", shift as i32),
            ("view_len", view_len as i32),
            ("use_custom_ids", i32::from(use_custom_ids)),
        ] {
            ctx.push_constant(&shader, name, &v.to_ne_bytes());
        }
        ctx.compute_dispatch(&shader, (self.prototypes.len() as u32).div_ceil(DRW_COMMAND_GROUP_SIZE), 1, 1);
        self.cpu_instances.clear();
    }

    /// The same on the CPU, for devices without indirect draws: `visible` says whether a resource
    /// is drawn. One view only.
    pub fn generate_commands_cpu(&mut self, ctx: &mut Context, visible: &dyn Fn(u32) -> bool, use_custom_ids: bool) {
        self.layout();
        let ids = self.resolve_cpu(visible, use_custom_ids);
        self.resource_id_buf.ensure_size(&ctx.device, ids.len());
        self.resource_id_buf.write(&ctx.queue, &ids);
        self.uploaded = false;
    }

    /// The resource ids of visible instances, and each group's instances (`cpu_instances`).
    fn resolve_cpu(&mut self, visible: &dyn Fn(u32) -> bool, use_custom_ids: bool) -> Vec<u32> {
        let per_instance = if use_custom_ids { 2 } else { 1 };
        let mut ids = vec![0u32; (self.resource_id_len as usize).max(1) * per_instance];
        let mut counts: Vec<(u32, u32)> = vec![(0, 0); self.groups.len()];
        for p in &self.prototypes {
            let (index, inverted) = (p.res_id & 0x7FFF_FFFF, p.res_id & 0x8000_0000 != 0);
            if !visible(index) {
                continue;
            }
            let (Some(g), Some(c)) = (self.groups.get(p.group_id as usize), counts.get_mut(p.group_id as usize)) else {
                continue;
            };
            let at = if inverted {
                c.0 += p.instance_len;
                g.start + c.0 - p.instance_len
            } else {
                c.1 += p.instance_len;
                g.start + (g.len - g.front_facing_len) + c.1 - p.instance_len
            };
            for i in at..at + p.instance_len {
                let first = i as usize * per_instance;
                if let Some(slot) = ids.get_mut(first) {
                    *slot = index;
                }
                if use_custom_ids && let Some(slot) = ids.get_mut(first + 1) {
                    *slot = p.custom_id;
                }
            }
        }
        self.cpu_instances = self
            .groups
            .iter()
            .zip(&counts)
            .map(|(g, &(back, front))| {
                let front_start = g.start + (g.len - g.front_facing_len);
                (g.start..g.start + back, front_start..front_start + front)
            })
            .collect();
        ids
    }

    /// Binds the resource ids the vertex shaders look their object up in.
    pub fn bind(&self, ctx: &mut Context) {
        if let Some(b) = self.resource_id_buf.buffer() {
            ctx.bind_storage(DRW_RESOURCE_ID_SLOT, b);
        }
    }

    /// `DrawMulti::execute`: draws number `draw`. `inverted_view` turns every winding round.
    pub fn execute(&self, pass: &mut PassEncoder<'_>, draw: u32, inverted_view: bool) {
        let Some(d) = self.draws.get(draw as usize) else { return };
        for run in &d.runs {
            let Some(desc) = self.descs.get(run.group as usize) else { continue };
            let buffers = &desc.batch.buffers;
            let (prim, vertex_buffers) = match desc.expand {
                None => (desc.batch.prim, Some(&**buffers)),
                Some((prim, _)) => {
                    // The shader reads the batch's buffers itself.
                    if let Some(pos) = buffers.attribute("pos") {
                        pass.ctx.bind_storage(EXPAND_POS_SLOT, &pos.buffer);
                    }
                    if let Some(elem) = &buffers.elem {
                        pass.ctx.bind_storage(EXPAND_INDEX_SLOT, elem);
                    }
                    if let Some(nor) = buffers.attribute("nor") {
                        pass.ctx.bind_storage(EXPAND_NOR_SLOT, &nor.buffer);
                    }
                    if let Some(data) = buffers.attribute("data") {
                        pass.ctx.bind_storage(EXPAND_DATA_SLOT, &data.buffer);
                    }
                    (prim, None)
                }
            };
            if !self.cpu_instances.is_empty() {
                self.execute_cpu(pass, run, prim, inverted_view);
                continue;
            }
            for (commands, mirrored) in [(&run.back, true), (&run.front, false)] {
                if commands.is_empty() {
                    continue;
                }
                pass.set_invert_facing(mirrored != inverted_view);
                let count = commands.end - commands.start;
                if run.indexed {
                    if let (Some(b), Some(v)) = (self.command_indexed_buf.buffer(), vertex_buffers) {
                        pass.multi_draw_indexed_indirect(v, prim, b, commands.start, count);
                    }
                } else if let Some(b) = self.command_array_buf.buffer() {
                    pass.multi_draw_indirect(vertex_buffers, prim, b, commands.start, count);
                }
            }
        }
    }

    fn execute_cpu(&self, pass: &mut PassEncoder<'_>, run: &Run, prim: PrimType, inverted_view: bool) {
        let groups = self.order.get(run.groups.start as usize..run.groups.end as usize).unwrap_or(&[]);
        for mirrored in [true, false] {
            pass.set_invert_facing(mirrored != inverted_view);
            for id in groups {
                let (Some(g), Some(desc), Some((back, front))) =
                    (self.groups.get(*id as usize), self.descs.get(*id as usize), self.cpu_instances.get(*id as usize))
                else {
                    continue;
                };
                let instances = if mirrored { back } else { front };
                if instances.is_empty() {
                    continue;
                }
                let first = g.vertex_first as u32;
                let range = first..first + g.vertex_len as u32;
                if desc.expand.is_some() {
                    pass.draw_procedural(prim, range, instances.clone());
                } else {
                    pass.draw(&desc.batch, range, instances.clone());
                }
            }
        }
    }

    /// The generated commands and resource ids, read back from the GPU (`submit_debug`): for each
    /// group its resources by winding, sorted. For tests.
    #[must_use]
    pub fn debug_buffers(&self) -> [Option<&wgpu::Buffer>; 3] {
        [self.command_indexed_buf.buffer(), self.command_array_buf.buffer(), self.resource_id_buf.buffer()]
    }

    /// What the GPU should have written, from the CPU's version of the same: (indexed commands,
    /// array commands, resource ids). The order of instances in a group is the GPU's to choose.
    #[must_use]
    pub fn debug_expected(
        &mut self,
        visible: &dyn Fn(u32) -> bool,
        use_custom_ids: bool,
    ) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
        self.layout();
        let ids = self.resolve_cpu(visible, use_custom_ids);
        let mut indexed = vec![0u32; self.indexed_len as usize * 5];
        let mut array = vec![0u32; self.array_len as usize * 4];
        for (g, (back, front)) in self.groups.iter().zip(&self.cpu_instances) {
            for (at, r) in [(g.command_back, back), (g.command_front, front)] {
                let (len, first) = (g.vertex_len as u32, g.vertex_first as u32);
                let n = r.end - r.start;
                if g.base_index != -1 {
                    if let Some(c) = indexed.get_mut(at as usize * 5..at as usize * 5 + 5) {
                        c.copy_from_slice(&[len, n, first, 0, r.start]);
                    }
                } else if let Some(c) = array.get_mut(at as usize * 4..at as usize * 4 + 4) {
                    c.copy_from_slice(&[len, n, first, r.start]);
                }
            }
        }
        self.cpu_instances.clear();
        (indexed, array, ids)
    }

    /// Instances each group has at most: (first, mirrored, others). For tests.
    #[must_use]
    pub fn debug_groups(&self) -> Vec<(u32, u32, u32)> {
        self.groups.iter().map(|g| (g.start, g.len - g.front_facing_len, g.front_facing_len)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intern::draw_handle::ResourceId;
    use gpu::BatchBuffers;

    fn handle(index: u32, inverted: bool) -> ResourceHandle {
        ResourceHandle { first: ResourceId::new(index, inverted), count: 1 }
    }

    /// Three batches in shared buffers, one in buffers of its own, resource 3 mirrored.
    fn filled() -> DrawMultiBuf {
        let shared = BatchBuffers::new(Vec::new(), None);
        let own = BatchBuffers::new(Vec::new(), None);
        let batch = |b: &std::sync::Arc<BatchBuffers>, first, len| Batch::new(PrimType::Tris, b.clone(), first, len);
        let (a, b, c, d) = (batch(&shared, 0, 3), batch(&shared, 3, 6), batch(&shared, 9, 12), batch(&own, 0, 9));
        let mut buf = DrawMultiBuf::default();
        let cmd = buf.begin_draws();
        buf.append_draw(cmd, &a, 1, None, handle(1, false), 7, None);
        buf.append_draw(cmd, &b, 1, None, handle(2, false), 8, None);
        buf.append_draw(cmd, &a, 1, None, handle(3, true), 9, None);
        buf.append_draw(cmd, &d, 1, None, handle(4, false), 10, None);
        buf.append_draw(cmd, &c, 1, None, handle(5, false), 11, None);
        buf
    }

    #[test]
    fn groups_share_batches_and_runs_share_buffers() {
        let mut buf = filled();
        buf.layout();
        // Resources 1 and 3 draw the same batch: one group of two, one of them mirrored.
        assert_eq!(buf.debug_groups(), vec![(0, 1, 1), (2, 0, 1), (3, 0, 1), (4, 0, 1)]);
        let runs = &buf.draws[0].runs;
        // Drawn last to first: `c` alone, `d`, then `b` and `a` together.
        assert_eq!(runs.len(), 3);
        assert_eq!(runs[2].back, 2..3);
        assert_eq!(runs[2].front, 3..5);
        assert_eq!(buf.order, vec![3, 2, 1, 0]);
        // No index buffers, so every command is an array command.
        assert_eq!((buf.indexed_len, buf.array_len), (0, 5));
    }

    #[test]
    fn hidden_resources_leave_no_instances() {
        let mut buf = filled();
        let (indexed, array, ids) = buf.debug_expected(&|r| r != 2, true);
        assert!(indexed.is_empty());
        let commands: Vec<&[u32]> = array.chunks(4).collect();
        assert_eq!(commands[0], [12, 1, 9, 4]);
        assert_eq!(commands[1], [9, 1, 0, 3]);
        // `a` mirrored, then `b` without its hidden instance and `a`.
        assert_eq!(commands[2], [3, 1, 0, 0]);
        assert_eq!(commands[3], [6, 0, 3, 2]);
        assert_eq!(commands[4], [3, 1, 0, 1]);
        // Resource and custom id of each instance.
        assert_eq!(ids, vec![3, 9, 1, 7, 0, 0, 4, 10, 5, 11]);
    }

    #[test]
    fn partial_draws_have_groups_of_their_own() {
        let buffers = BatchBuffers::new(Vec::new(), None);
        let b = Batch::new(PrimType::Tris, buffers, 6, 12);
        let mut buf = DrawMultiBuf::default();
        let cmd = buf.begin_draws();
        buf.append_draw(cmd, &b, 1, Some(3..6), handle(1, false), 0, None);
        buf.append_draw(cmd, &b, 1, Some(3..6), handle(2, false), 0, None);
        buf.append_draw(cmd, &b, 1, None, handle(2, false), 0, Some((PrimType::Tris, 2)));
        assert_eq!(buf.groups.len(), 3);
        assert_eq!((buf.groups[0].vertex_first, buf.groups[0].vertex_len), (9, 3));
        assert_eq!((buf.groups[2].vertex_first, buf.groups[2].vertex_len), (12, 24));
    }
}
