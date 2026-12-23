// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/node_runtime.cc (v5.3.1).

//! What follows from a tree's links: the links of each socket and the nodes sorted along them.

use crate::node::{InOut, LinkId, NodeId, NodeTree, SocketId};
use crate::node_tree_zones;
use rustc_hash::FxHashMap;

/// The topology cache (`update_topology_cache`).
#[derive(Clone, Debug, Default)]
pub struct Topology {
    links_by_socket: Vec<Vec<LinkId>>,
    pub toposort_left_to_right: Vec<NodeId>,
    pub toposort_right_to_left: Vec<NodeId>,
    /// `toposort_left_to_right_index` by the node's number.
    left_to_right_index: Vec<usize>,
    pub has_available_link_cycle: bool,
    pub(crate) node_by_identifier: FxHashMap<i32, NodeId>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    LeftToRight,
    RightToLeft,
}

#[derive(Clone, Copy, Default)]
struct State {
    is_done: bool,
    is_in_stack: bool,
}

struct Item {
    node: NodeId,
    /// Where in `linked_nodes` it is.
    next: usize,
    /// The nodes linked to it in the order of its sockets and their links, then those linked
    /// without a link.
    linked_nodes: Vec<NodeId>,
}

impl Topology {
    pub(crate) fn new(tree: &NodeTree) -> Self {
        let (nodes_len, sockets_len) = tree.places();
        let mut out = Self {
            links_by_socket: vec![Vec::new(); sockets_len],
            left_to_right_index: vec![0; nodes_len],
            ..Self::default()
        };
        // Whether a node has available links, by side.
        let mut linked = vec![[false; 2]; nodes_len];
        for (id, node) in tree.nodes() {
            out.node_by_identifier.entry(node.identifier).or_insert(id);
        }
        for (id, link) in tree.links() {
            for socket in [link.fromsock, link.tosock] {
                if let Some(links) = out.links_by_socket.get_mut(socket.0 as usize) {
                    links.push(id);
                }
            }
            if tree.link_is_available(link) {
                for (node, side) in [(link.tonode, 0), (link.fromnode, 1)] {
                    if let Some(flag) = linked.get_mut(node.0 as usize).and_then(|l| l.get_mut(side)) {
                        *flag = true;
                    }
                }
            }
        }
        for (i, links) in out.links_by_socket.iter_mut().enumerate() {
            if tree.socket(SocketId(i as u32)).is_multi_input() {
                links.sort_by_key(|l| std::cmp::Reverse(tree.link(*l).map_or(0, |l| l.multi_input_sort_id)));
            }
        }
        let has = |id: NodeId, side: usize| linked.get(id.0 as usize).and_then(|l| l.get(side)).copied() == Some(true);
        let (sorted, cycle) = out.toposort(tree, Direction::LeftToRight, |id| has(id, 1));
        out.has_available_link_cycle = cycle;
        for (i, id) in sorted.iter().enumerate() {
            if let Some(index) = out.left_to_right_index.get_mut(id.0 as usize) {
                *index = i;
            }
        }
        out.toposort_left_to_right = sorted;
        out.toposort_right_to_left = out.toposort(tree, Direction::RightToLeft, |id| has(id, 0)).0;
        out
    }

    /// `directly_linked_links`.
    #[must_use]
    pub fn links_of(&self, socket: SocketId) -> &[LinkId] {
        self.links_by_socket.get(socket.0 as usize).map_or(&[], Vec::as_slice)
    }

    #[must_use]
    pub fn left_to_right_index(&self, node: NodeId) -> usize {
        self.left_to_right_index.get(node.0 as usize).copied().unwrap_or(0)
    }

    fn item(&self, tree: &NodeTree, node: NodeId, direction: Direction) -> Item {
        let side = if direction == Direction::LeftToRight { InOut::In } else { InOut::Out };
        let mut linked_nodes: Vec<NodeId> = (tree.sockets_of(node, side).iter())
            .flat_map(|socket| self.links_of(*socket))
            .filter_map(|link| tree.link(*link))
            .filter(|link| tree.link_is_available(link))
            .map(|link| if side == InOut::In { link.fromnode } else { link.tonode })
            .collect();
        // Some nodes are linked without a link: a zone's input and output.
        if direction == Direction::LeftToRight {
            linked_nodes.extend(node_tree_zones::corresponding_input(tree, node));
        } else if let Some(output) = node_tree_zones::corresponding_output_identifier(tree, node) {
            linked_nodes.extend(self.node_by_identifier.get(&output));
        }
        Item { node, next: 0, linked_nodes }
    }

    /// `toposort_from_start_node`.
    fn toposort_from(
        &self,
        tree: &NodeTree,
        direction: Direction,
        start: NodeId,
        states: &mut [State],
        sorted: &mut Vec<NodeId>,
    ) -> bool {
        let mut cycle = false;
        let mut stack = vec![self.item(tree, start, direction)];
        if let Some(state) = states.get_mut(start.0 as usize) {
            state.is_in_stack = true;
        }
        while let Some(item) = stack.last_mut() {
            let Some(&linked) = item.linked_nodes.get(item.next) else {
                if let Some(state) = states.get_mut(item.node.0 as usize) {
                    *state = State { is_done: true, is_in_stack: false };
                }
                sorted.push(item.node);
                stack.pop();
                continue;
            };
            let Some(state) = states.get_mut(linked.0 as usize) else {
                item.next += 1;
                continue;
            };
            if state.is_done {
                item.next += 1;
            } else if state.is_in_stack {
                // A cycle: the original leaves this node's other links and takes it as done. (It still
                // tries its zone's other node first; trees with cycles are not evaluated at all.)
                cycle = true;
                item.next = item.linked_nodes.len();
            } else {
                state.is_in_stack = true;
                stack.push(self.item(tree, linked, direction));
            }
        }
        cycle
    }

    /// `update_toposort`.
    fn toposort(
        &self,
        tree: &NodeTree,
        direction: Direction,
        is_linked_on: impl Fn(NodeId) -> bool,
    ) -> (Vec<NodeId>, bool) {
        let ids = tree.node_ids();
        let mut states = vec![State::default(); tree.places().0];
        let (mut sorted, mut cycle) = (Vec::with_capacity(ids.len()), false);
        let is_done = |states: &[State], id: NodeId| states.get(id.0 as usize).is_none_or(|s| s.is_done);
        for &id in &ids {
            if !is_done(&states, id) && !is_linked_on(id) {
                cycle |= self.toposort_from(tree, direction, id, &mut states, &mut sorted);
            }
        }
        if sorted.len() < ids.len() {
            cycle = true;
            for &id in &ids {
                // Somewhere in the middle of a loop.
                if !is_done(&states, id) {
                    self.toposort_from(tree, direction, id, &mut states, &mut sorted);
                }
            }
        }
        (sorted, cycle)
    }
}
