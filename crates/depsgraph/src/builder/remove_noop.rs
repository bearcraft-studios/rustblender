// SPDX-FileCopyrightText: 2020 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/depsgraph/intern/builder/deg_builder_remove_noop.cc (v5.3.1).

//! Taking out relations to operations that do nothing and that nothing depends on.

use crate::depsgraph::Depsgraph;
use crate::node::{EvalOp, NONE, op_flag};
use std::collections::VecDeque;

/// `is_unused_noop`.
fn is_unused(graph: &Depsgraph, op: u32) -> bool {
    graph.operation(op).is_some_and(|o| o.evaluate == EvalOp::Noop)
        && graph.op_flag(op) & op_flag::PINNED == 0
        && graph.outlinks(op).next().is_none()
}

/// `deg_graph_remove_unused_noops`. The relations go all at once at the end, as in the original: an
/// operation before a removed one isn't looked at again unless it had none left at first.
pub(super) fn remove_unused_noops(graph: &mut Depsgraph) {
    let mut queue: VecDeque<u32> = (0..graph.operations.len() as u32).filter(|op| is_unused(graph, *op)).collect();
    let mut to_remove = Vec::new();
    while let Some(op) = queue.pop_front() {
        let owner = graph.operation(op).map_or(NONE, |o| o.owner);
        let relations: Vec<(u32, u32)> = graph.inlinks(op).map(|(i, r)| (i, r.from)).collect();
        for (i, from) in relations {
            // Between components visibility is passed on along it, which has to stay possible.
            let is_removable = from == NONE || graph.operation(from).is_some_and(|f| f.owner == owner);
            if !is_removable {
                continue;
            }
            to_remove.push(i);
            if from != NONE && is_unused(graph, from) {
                queue.push_back(from);
            }
        }
    }
    for i in to_remove {
        if let Some(r) = graph.relations.get_mut(i as usize) {
            r.is_removed = true;
        }
    }
}
