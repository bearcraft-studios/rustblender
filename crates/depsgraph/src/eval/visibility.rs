// SPDX-FileCopyrightText: 2022 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/depsgraph/intern/eval/deg_eval_visibility.cc (v5.3.1).

//! What has to be evaluated because something visible needs it.

use crate::depsgraph::{Depsgraph, EvalMode};
use crate::node::*;
use blenkernel::dna_enums::*;
use dna::{ModifierData, Object, str_of};
use std::sync::atomic::Ordering::Relaxed;

impl Depsgraph {
    /// `deg_evaluate_object_node_visibility`: whether the view layer shows an object now.
    pub(crate) fn eval_object_visibility(&self, id_node: u32) {
        let required = if self.mode == EvalMode::Viewport { BASE_ENABLED_VIEWPORT } else { BASE_ENABLED_RENDER };
        let Some(base_flag) = self.eval(id_node).map(|e| e.object.base_flag) else { return };
        let is_enabled = !self.use_visibility_optimization || base_flag & required != 0;
        let Some(node) = self.id_nodes.get(id_node as usize) else { return };
        if node.is_enabled_on_eval.swap(is_enabled, Relaxed) != is_enabled {
            // Passed on before the rest is evaluated.
            self.need_update_nodes_visibility.store(true, Relaxed);
        }
    }

    /// `deg_evaluate_object_modifiers_mode_node_visibility`: which modifiers are on now.
    pub(crate) fn eval_modifiers_visibility(&self, id_node: u32) {
        let Some(data) = self.eval(id_node).map(|e| e.data.clone()) else { return };
        let Some(ob) = data.own::<Object>() else { return };
        let mode = if self.mode == EvalMode::Viewport { eModifierMode_Realtime } else { eModifierMode_Render };
        let Some(geometry) = self.find_component(id_node, NodeType::Geometry, "") else { return };
        for (_, md) in data.list::<ModifierData>(ob.modifiers) {
            let Some(op) = self.find_operation(geometry, OperationCode::Modifier, &str_of(&md.name), -1) else {
                continue;
            };
            let is_on = !self.use_visibility_optimization || md.mode as i32 & mode != 0;
            let Some(flag) = self.op_flags.get(op as usize) else { continue };
            let was_on = if is_on {
                flag.fetch_and(!op_flag::MUTE, Relaxed) & op_flag::MUTE == 0
            } else {
                flag.fetch_or(op_flag::MUTE, Relaxed) & op_flag::MUTE == 0
            };
            if was_on != is_on {
                self.need_update_nodes_visibility.store(true, Relaxed);
            }
        }
    }

    /// `deg_graph_flush_visibility_flags`: from what is visible back along the relations to all that it
    /// needs.
    pub(crate) fn flush_visibility_flags(&mut self) {
        for c in &mut self.components {
            let Some(node) = self.id_nodes.get(c.owner as usize) else { continue };
            c.possibly_affects_visible_id = node.is_visible_on_build;
            c.affects_visible_id = node.is_visible_on_build && node.is_enabled_on_eval.load(Relaxed);
            // The visibility of a visible ID is looked at always: it may be hidden now and not later.
            if c.kind == NodeType::Visibility {
                c.affects_visible_id = node.is_visible_on_build;
            }
            // So is the writing back to the original.
            if c.kind == NodeType::Synchronization {
                c.possibly_affects_visible_id = true;
                c.affects_visible_id = true;
            }
        }
        // From operations that nothing depends on to what they depend on, each when all that depends on it
        // was looked at. Relations that close a circle don't count for the order.
        let mut pending = vec![0u32; self.operations.len()];
        for r in self.relations.iter().filter(|r| !r.is_removed && r.flag & relation_flag::CYCLIC == 0) {
            if let Some(p) = pending.get_mut(r.from as usize) {
                *p += 1;
            }
        }
        let mut visited: Vec<bool> = pending.iter().map(|p| *p == 0).collect();
        let mut stack: Vec<u32> = (0..).zip(&pending).filter(|(_, p)| **p == 0).map(|(op, _)| op).collect();
        while let Some(op) = stack.pop() {
            let Some(to) = self.operation(op).map(|o| o.owner) else { continue };
            let to_flag = self.op_flag(op);
            let relations: Vec<(u32, u32)> = self.inlinks(op).map(|(_, r)| (r.from, r.flag)).collect();
            for &(from_op, flag) in &relations {
                let Some(from) = self.operation(from_op).map(|o| o.owner) else { continue };
                self.pass_visibility(from_op, from, to, to_flag, flag);
            }
            for (from_op, flag) in relations {
                let Some(p) = pending.get_mut(from_op as usize) else { continue };
                if flag & relation_flag::CYCLIC == 0 {
                    *p = p.saturating_sub(1);
                }
                if *p == 0
                    && let Some(v) = visited.get_mut(from_op as usize)
                    && !std::mem::replace(v, true)
                {
                    stack.push(from_op);
                }
            }
        }
        self.need_update_nodes_visibility.store(false, Relaxed);
    }

    /// The visibility of a component for one that it depends on.
    fn pass_visibility(&mut self, from_op: u32, from: u32, to: u32, to_flag: u32, relation: u32) {
        let Some(t) = self.component(to) else { return };
        // Writing back to the original is no reason to evaluate anything.
        if t.kind == NodeType::Synchronization {
            return;
        }
        let (possibly, mut now) = (t.possibly_affects_visible_id, t.affects_visible_id);
        self.set_op_flag(from_op, to_flag & op_flag::AFFECTS_VISIBILITY, 0);
        if relation & relation_flag::NO_VISIBILITY_CHANGE != 0 {
            return;
        }
        // What a muted operation needs of others isn't needed.
        if from != to && to_flag & op_flag::MUTE != 0 {
            now = false;
        }
        let Some(f) = self.component(from) else { return };
        if f.kind == NodeType::Visibility {
            // The visibility component stands for all of the ID.
            if !possibly && !now {
                return;
            }
            let comps = self.id_nodes.get(f.owner as usize).map_or(&[][..], |n| &n.components);
            for c in comps {
                if let Some(c) = self.components.get_mut(*c as usize) {
                    c.possibly_affects_visible_id |= possibly;
                    c.affects_visible_id |= now;
                }
            }
        } else if let Some(f) = self.components.get_mut(from as usize) {
            f.possibly_affects_visible_id |= possibly;
            f.affects_visible_id |= now;
        }
    }
}
