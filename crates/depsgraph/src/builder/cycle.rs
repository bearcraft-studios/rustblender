// SPDX-FileCopyrightText: 2015 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/depsgraph/intern/builder/deg_builder_cycle.cc (v5.3.1).

//! Finding things that depend on each other in a circle, and the relation in each circle that isn't
//! followed.

use crate::depsgraph::Depsgraph;
use crate::node::{NONE, relation_flag};

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    NotVisited,
    /// Visited and not on the stack any more.
    Visited,
    InStack,
}

/// `StackEntry`.
struct Entry {
    node: u32,
    /// The relation it was come to by.
    via: u32,
    /// The next relation to look at.
    next: u32,
}

/// `deg_graph_detect_cycles`.
pub(super) fn detect_cycles(graph: &mut Depsgraph) {
    let count = graph.operations.len();
    let mut state = vec![State::NotVisited; count];
    let mut cyclic = Vec::new();
    // First what can be reached from operations that depend on nothing (but the time), from the last
    // one on, as the original's stack gives them back.
    let mut roots = Vec::new();
    for op in 0..count as u32 {
        if graph.inlinks(op).all(|(_, r)| r.from == NONE) {
            roots.push(op);
            if let Some(s) = state.get_mut(op as usize) {
                *s = State::InStack;
            }
        }
    }
    for op in roots.into_iter().rev() {
        solve(graph, op, &mut state, &mut cyclic);
    }
    // Closed circles that nothing else leads to.
    for op in 0..count as u32 {
        if state.get(op as usize) == Some(&State::NotVisited) {
            solve(graph, op, &mut state, &mut cyclic);
        }
    }
    if !cyclic.is_empty() {
        log::warn!("Detected {} dependency cycles", cyclic.len());
    }
}

/// `solve_cycles`, for what one operation leads to.
fn solve(graph: &mut Depsgraph, root: u32, state: &mut [State], cyclic: &mut Vec<u32>) {
    let first = |graph: &Depsgraph, op: u32| graph.operation(op).map_or(NONE, |o| o.first_out);
    let set = |state: &mut [State], op: u32, to: State| {
        if let Some(s) = state.get_mut(op as usize) {
            *s = to;
        }
    };
    set(state, root, State::InStack);
    let mut stack = vec![Entry { node: root, via: NONE, next: first(graph, root) }];
    while let Some(entry) = stack.last_mut() {
        let Some(relation) = graph.relations.get(entry.next as usize) else {
            set(state, entry.node, State::Visited);
            stack.pop();
            continue;
        };
        let this = entry.next;
        entry.next = relation.next_out;
        if relation.is_removed {
            continue;
        }
        let to = relation.to;
        match state.get(to as usize) {
            Some(State::InStack) => {
                let sacrificed = select_relation(graph, this, to, &stack);
                if log::log_enabled!(log::Level::Warn) {
                    log::warn!("Dependency cycle detected:\n{}", describe(graph, this, to, &stack));
                }
                if let Some(r) = graph.relations.get_mut(sacrificed as usize) {
                    r.flag |= relation_flag::CYCLIC;
                }
                cyclic.push(sacrificed);
            }
            Some(State::NotVisited) => {
                set(state, to, State::InStack);
                let next = first(graph, to);
                stack.push(Entry { node: to, via: this, next });
            }
            _ => {}
        }
    }
}

/// `select_relation_to_murder`: the relation that closes the circle, or the nearest one before it that
/// isn't to be kept.
fn select_relation(graph: &Depsgraph, relation: u32, to: u32, stack: &[Entry]) -> u32 {
    let is_kept = |r: u32| graph.relations.get(r as usize).is_none_or(|r| r.flag & relation_flag::GODMODE != 0);
    if !is_kept(relation) {
        return relation;
    }
    let circle = stack.iter().rev().take_while(|e| e.node != to);
    circle.map(|e| e.via).find(|via| !is_kept(*via)).unwrap_or(relation)
}

fn describe(graph: &Depsgraph, relation: u32, to: u32, stack: &[Entry]) -> String {
    let name = |r: u32| graph.relations.get(r as usize).map_or("", |r| &r.name);
    let from = stack.last().map_or(NONE, |e| e.node);
    let mut s = format!(
        "  {} depends on\n  {} via '{}'\n",
        graph.full_identifier(to),
        graph.full_identifier(from),
        name(relation)
    );
    for (e, before) in stack.iter().rev().zip(stack.iter().rev().skip(1)) {
        if e.node == to {
            break;
        }
        s += &format!("  {} via '{}'\n", graph.full_identifier(before.node), name(e.via));
    }
    s
}
