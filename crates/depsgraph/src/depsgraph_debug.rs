// SPDX-FileCopyrightText: 2016 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After source/blender/depsgraph/intern/depsgraph_debug.cc and
// intern/debug/deg_debug_relations_graphviz.cc (v5.3.1).

//! Looking at a graph: how big it is, and all that is in it as text.

use crate::depsgraph::Depsgraph;
use crate::node::{EvalOp, NONE, NodeType, op_flag, relation_flag};
use blenkernel::bmain::Main;

/// `DEG_stats_simple`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GraphStats {
    pub operations: usize,
    pub relations: usize,
    /// IDs and components.
    pub outer: usize,
}

impl Depsgraph {
    #[must_use]
    pub fn stats(&self) -> GraphStats {
        GraphStats {
            operations: self.operations.len(),
            relations: self.relations.iter().filter(|r| !r.is_removed).count(),
            outer: self.id_nodes.len() + self.components.len(),
        }
    }

    /// `OperationNode::full_identifier`, with the numbers of IDs in place of their names.
    pub(crate) fn full_identifier(&self, op: u32) -> String {
        let Some((o, c)) = self.operation(op).and_then(|o| Some((o, self.component(o.owner)?))) else {
            return String::from("time");
        };
        let name = self.name(c.name);
        let component = if name.is_empty() { String::new() } else { format!("{name}/") };
        format!("{}/{component}{}({})", c.owner, o.opcode.name(), self.name(o.name))
    }

    /// Every operation and relation as a line of text, sorted: what the original's
    /// `debug_relations_graphviz` draws.
    ///
    /// - `ID|component|bone|operation(name)` with ` noop` for those that do nothing or ` pinned` for those kept
    ///   for looking at, ` visible` in components that something visible needs;
    /// - `from -> to: name` with ` cyclic`, ` kept` (or neither) and ` no flush` or ` user only`.
    #[must_use]
    pub fn describe(&self, main: &Main) -> (Vec<String>, Vec<String>) {
        let name_of = |op: u32| {
            if op == NONE {
                return String::from("TIMESOURCE");
            }
            let Some((o, c)) = self.operation(op).and_then(|o| Some((o, self.component(o.owner)?))) else {
                return String::new();
            };
            let id = self.id_nodes.get(c.owner as usize).and_then(|n| main.id(n.id));
            let id = id.map_or("", |id| &id.name);
            format!("{id}|{}|{}|{}({})", c.kind.type_name(), self.name(c.name), o.opcode.name(), self.name(o.name))
        };
        let mut operations: Vec<String> = (0..self.operations.len() as u32)
            .map(|op| {
                let is_noop = self.operation(op).is_some_and(|o| o.evaluate == EvalOp::Noop);
                let is_visible = self.component_of(op).is_some_and(|c| c.affects_visible_id);
                // Those kept though they do nothing are drawn in a colour of their own.
                let is_pinned = self.op_flag(op) & op_flag::PINNED != 0;
                let noop = if is_noop && is_pinned {
                    " pinned"
                } else if is_noop {
                    " noop"
                } else {
                    ""
                };
                let visible = if is_visible { " visible" } else { "" };
                format!("{}{noop}{visible}", name_of(op))
            })
            .collect();
        let mut relations: Vec<String> = self
            .relations
            .iter()
            .filter(|r| !r.is_removed)
            .map(|r| {
                let kept = if r.flag & relation_flag::CYCLIC != 0 {
                    " cyclic"
                } else if r.flag & relation_flag::GODMODE != 0 {
                    " kept"
                } else {
                    ""
                };
                let flush = if r.flag & relation_flag::FLUSH_USER_EDIT_ONLY != 0 {
                    " user only"
                } else if r.flag & relation_flag::NO_FLUSH != 0 {
                    " no flush"
                } else {
                    ""
                };
                format!("{} -> {}: {}{kept}{flush}", name_of(r.from), name_of(r.to), r.name)
            })
            .collect();
        operations.sort_unstable();
        relations.sort_unstable();
        (operations, relations)
    }

    /// The number of nodes of a type.
    #[must_use]
    pub fn count_components(&self, kind: NodeType) -> usize {
        self.components.iter().filter(|c| c.kind == kind).count()
    }
}
