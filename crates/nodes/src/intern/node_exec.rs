// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/nodes/intern/node_exec.cc and node_exec.hh (v5.3.1).

//! A tree made ready to be run node by node: the order of its nodes, and a place for each socket's
//! value, which an input shares with the output it is linked to.

use blenkernel::node::{
    InOut, NodeId, NodeTree, SOCK_BOOLEAN, SOCK_FLOAT, SOCK_INT, SOCK_RGBA, SOCK_ROTATION, SOCK_SHADER, SOCK_VECTOR,
    SocketId, SocketValue,
};
use blenkernel::node_tree_update::ntree_update_without_main;
use gpu::material::gpu_node_graph::GPUNodeLink;

/// `bNodeStack`.
#[derive(Clone, Debug)]
pub struct NodeStack {
    pub vec: [f32; 4],
    pub data: Option<GPUNodeLink>,
    pub hasinput: bool,
    pub hasoutput: bool,
    pub sockettype: i16,
}

/// `bNodeTreeExec`.
#[derive(Debug)]
pub struct NodeTreeExec<'a> {
    pub tree: &'a mut NodeTree,
    pub nodes: Vec<NodeId>,
    pub stack: Vec<NodeStack>,
}

/// `node_exec_socket_use_stack`.
fn uses_stack(ty: i16) -> bool {
    matches!(ty, SOCK_INT | SOCK_BOOLEAN | SOCK_FLOAT | SOCK_VECTOR | SOCK_RGBA | SOCK_SHADER | SOCK_ROTATION)
}

/// `eul_to_quat`: Euler angles in the order XYZ as w, x, y, z.
#[must_use]
pub fn eul_to_quat(eul: [f32; 3]) -> [f32; 4] {
    let [(si, ci), (sj, cj), (sh, ch)] = eul.map(|a| (a * 0.5).sin_cos());
    let (cc, cs, sc, ss) = (ci * ch, ci * sh, si * ch, si * sh);
    [cj * cc + sj * ss, cj * sc - sj * cs, cj * ss + sj * cc, cj * cs - sj * sc]
}

/// `get_node_code_gen_order`: along the links, the nodes of a zone packed right before its output.
fn node_code_gen_order(tree: &NodeTree) -> Vec<NodeId> {
    let mut nodes = tree.topology().toposort_left_to_right.clone();
    let Some(zones) = tree.zones().filter(|z| !z.zones.is_empty()) else { return nodes };
    for old_i in (0..nodes.len()).rev() {
        let Some(&node) = nodes.get(old_i) else { continue };
        let mut zone = zones.zone_by_node(node);
        if let Some(index) = zone
            && zones.zone(index).is_some_and(|z| z.output_node == node)
        {
            // An output stays, except that it is packed with the zone around its own.
            zone = zones.parent(index);
        }
        let Some(zone) = zone else { continue };
        for new_i in old_i + 1..nodes.len() {
            let next = nodes.get(new_i).and_then(|n| zones.zone_by_node(*n));
            if next.is_some_and(|other| other == zone || zones.contains(zone, other)) {
                break;
            }
            nodes.swap(new_i - 1, new_i);
        }
    }
    nodes
}

/// The numbers a socket's value starts with (`node_socket_get_float` and the others).
fn socket_vec(value: &SocketValue) -> [f32; 4] {
    match value {
        SocketValue::Float(v) => [*v, 0.0, 0.0, 0.0],
        SocketValue::Int(v) => [*v as f32, 0.0, 0.0, 0.0],
        SocketValue::Bool(v) => [f32::from(u8::from(*v)), 0.0, 0.0, 0.0],
        SocketValue::Vector { value, .. } => *value,
        SocketValue::Rgba(v) => *v,
        SocketValue::Rotation(v) => eul_to_quat(*v),
        SocketValue::None | SocketValue::Menu(_) | SocketValue::String(_) => [0.0; 4],
    }
}

/// `ntree_exec_begin`.
pub fn ntree_exec_begin(tree: &mut NodeTree) -> NodeTreeExec<'_> {
    ntree_update_without_main(tree);
    let nodes = node_code_gen_order(tree);
    let mut size = 0;
    let mut new_index = |ty: i16| {
        if !uses_stack(ty) {
            return -1;
        }
        size += 1;
        size - 1
    };
    // Whether a socket reads the value of the output it is linked to.
    let link_of = |tree: &NodeTree, id: SocketId| {
        tree.socket(id).link.and_then(|l| tree.link(l)).copied().filter(|l| !l.is_muted())
    };
    for &node in &nodes {
        for id in tree.sockets_of(node, InOut::In).to_vec() {
            let from = link_of(tree, id).map(|l| tree.socket(l.fromsock).stack_index).filter(|i| *i >= 0);
            let index = from.unwrap_or_else(|| new_index(tree.socket(id).ty));
            tree.with_socket(id, |s| s.stack_index = index);
        }
        let passes = tree.node(node).is_muted() || tree.node(node).is_reroute();
        for id in tree.sockets_of(node, InOut::Out).to_vec() {
            let inside = tree.socket(id).internal_link_input.filter(|_| passes);
            let index = inside.map_or_else(|| new_index(tree.socket(id).ty), |input| tree.socket(input).stack_index);
            tree.with_socket(id, |s| s.stack_index = index);
        }
    }
    // All results that are not constant count as inputs.
    let empty = NodeStack { vec: [0.0; 4], data: None, hasinput: true, hasoutput: false, sockettype: 0 };
    let mut stack = vec![empty; usize::try_from(size).unwrap_or(0)];
    for &id in &nodes {
        // A node with an invalid link is not run.
        let node = tree.node(id);
        let is_invalid = |s: &SocketId| tree.socket(*s).link.and_then(|l| tree.link(l)).is_some_and(|l| !l.is_valid());
        let is_disabled = node.inputs.iter().any(is_invalid);
        for (in_out, sockets) in [(InOut::In, &node.inputs), (InOut::Out, &node.outputs)] {
            for &id in sockets {
                let socket = tree.socket(id);
                let Some(ns) = usize::try_from(socket.stack_index).ok().and_then(|i| stack.get_mut(i)) else {
                    continue;
                };
                // `setup_stack`: a value from elsewhere is not touched.
                let from_elsewhere = link_of(tree, id).is_some()
                    || (node.is_muted() && socket.internal_link_input.is_some())
                    || (in_out == InOut::Out && node.is_reroute());
                if !from_elsewhere {
                    ns.sockettype = socket.ty;
                    if socket.ty != SOCK_SHADER {
                        ns.vec = socket_vec(&socket.value);
                    }
                }
                if in_out == InOut::In {
                    ns.hasoutput = true;
                }
            }
        }
        if is_disabled {
            tree.with_node(id, |n| n.need_exec = false);
        }
    }
    NodeTreeExec { tree, nodes, stack }
}
