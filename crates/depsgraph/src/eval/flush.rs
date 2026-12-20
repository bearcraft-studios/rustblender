// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/depsgraph/intern/eval/deg_eval_flush.cc (v5.3.1).

//! Passing on what was tagged to everything that depends on it.
//!
//! **Design, where it is not the original's:** the original goes through all nodes of the graph before
//! and after. Here only what a tag reaches is looked at, so that a small change costs little in a big
//! scene.

use crate::UpdateSource;
use crate::depsgraph::Depsgraph;
use crate::node::*;
use std::collections::VecDeque;

impl Depsgraph {
    /// `deg_graph_flush_updates`.
    pub(crate) fn flush_updates(&mut self) {
        // What depends on time, `TimeSourceNode::flush_update_tag`.
        if self.is_time_tagged {
            let ops: Vec<u32> = self.outlinks(NONE).map(|(_, r)| r.to).collect();
            ops.into_iter().for_each(|op| self.operation_tag_update(op, UpdateSource::Time));
        }
        if self.entry_tags.is_empty() {
            return;
        }
        let mut scheduled = vec![false; self.operations.len()];
        let mut mark = |op: u32| scheduled.get_mut(op as usize).is_some_and(|s| !std::mem::replace(s, true));
        let mut queue: VecDeque<u32> = self.entry_tags.iter().copied().collect();
        queue.iter().for_each(|op| {
            mark(*op);
        });
        let mut ids = Vec::new();
        let mut components = Vec::new();
        while let Some(op) = queue.pop_front() {
            let mut next = Some(op);
            while let Some(op) = next {
                self.set_needs_update(op, 0);
                let Some((c, id_node)) = self.operation(op).map(|o| o.owner).zip(self.id_node_of(op)) else { break };
                if let Some(n) = self.id_nodes.get_mut(id_node as usize)
                    && !std::mem::replace(&mut n.is_modified, true)
                {
                    ids.push(id_node);
                }
                self.flush_component(id_node, c, &mut queue, &mut components);
                // `flush_schedule_children`: the first one goes on here, the others wait.
                let flag = self.op_flag(op);
                if flag & op_flag::USER_MODIFIED != 0 {
                    if let Some(c) = self.components.get_mut(c as usize) {
                        c.is_user_modified = true;
                    }
                    if let Some(n) = self.id_nodes.get_mut(id_node as usize) {
                        n.is_user_modified = true;
                    }
                }
                next = None;
                for (_, r) in self.outlinks(op) {
                    if r.flag & relation_flag::NO_FLUSH != 0
                        || (r.flag & relation_flag::FLUSH_USER_EDIT_ONLY != 0 && flag & op_flag::USER_MODIFIED == 0)
                    {
                        continue;
                    }
                    // Relations only flush the update tag, not the reason, except for the user's.
                    self.set_op_flag(r.to, flag & op_flag::FLUSH, 0);
                    if !mark(r.to) {
                        continue;
                    }
                    if next.is_some() {
                        queue.push_front(r.to);
                    } else {
                        next = Some(r.to);
                    }
                }
            }
        }
        // `flush_editors_id_update`: what changed, for whoever looks at evaluated IDs.
        for id_node in ids {
            let code = self.id_nodes.get(id_node as usize).map_or([0; 2], |n| n.code);
            self.id_type_tag(code);
            if let Some(n) = self.id_nodes.get_mut(id_node as usize) {
                n.is_modified = false;
            }
        }
        for c in components {
            let Some(component) = self.components.get_mut(c as usize) else { continue };
            let was = std::mem::replace(&mut component.state, ComponentState::None);
            let (owner, tag) = (component.owner, component.kind.id_recalc_tag());
            if was == ComponentState::Done
                && let Some(n) = self.id_nodes.get_mut(owner as usize)
            {
                n.recalc |= tag;
            }
        }
    }

    /// `flush_handle_component_node`: when one operation of a component runs, all of them do.
    fn flush_component(&mut self, id_node: u32, c: u32, queue: &mut VecDeque<u32>, touched: &mut Vec<u32>) {
        let Some(component) = self.components.get_mut(c as usize) else { return };
        if component.state == ComponentState::Done {
            return;
        }
        touched.push(c);
        component.state = ComponentState::Done;
        let kind = component.kind;
        // Particles start over only when asked to.
        if !matches!(kind, NodeType::ParticleSettings | NodeType::ParticleSystem) {
            let count = component.operations.len();
            for i in 0..count {
                let Some(op) = self.component(c).and_then(|c| c.operations.get(i).copied()) else { continue };
                // Visibility of modifiers is only looked at when it was changed itself.
                let is_visibility = kind == NodeType::Geometry
                    && self.operation(op).is_some_and(|o| o.opcode == OperationCode::Visibility);
                if !is_visibility {
                    self.set_needs_update(op, 0);
                }
            }
        }
        // When some target changes the bone, it must go through the whole pose.
        if kind == NodeType::Bone
            && let Some(pose) = self.find_component(id_node, NodeType::EvalPose, "")
            && let Some(p) = self.components.get_mut(pose as usize)
            && p.state == ComponentState::None
        {
            p.state = ComponentState::Scheduled;
            let entry = p.entry();
            touched.push(pose);
            if let Some(entry) = entry {
                queue.push_front(entry);
            }
        }
    }

    /// `deg_graph_clear_tags`.
    pub(crate) fn clear_tags(&mut self) {
        for op in std::mem::take(&mut self.entry_tags) {
            self.set_op_flag(op, 0, op_flag::IN_ENTRY_TAGS);
        }
        self.is_time_tagged = false;
        // What wasn't evaluated, as nobody sees it, waits.
        let mut dirty = std::mem::take(&mut self.dirty);
        dirty.retain(|op| self.op_flag(*op) & op_flag::NEEDS_UPDATE != 0);
        self.dirty = dirty;
    }
}
