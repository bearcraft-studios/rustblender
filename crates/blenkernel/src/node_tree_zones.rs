// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/node_tree_zones.cc and the zone types of
// source/blender/nodes/intern/node_register.cc (v5.3.1).

//! The zones of a tree: the nodes between a zone's input and its output node, and which zone lies
//! in which. The zone types here are those shader trees can have; simulation and for-each-element
//! zones wait for geometry nodes.

use crate::node::{InOut, Node, NodeId, NodeTree, SocketId};
use rustc_hash::FxHashMap;

/// `bNodeZoneType`: the idnames of a zone type's input and output node.
const ZONE_TYPES: [(&str, &str); 3] = [
    ("GeometryNodeRepeatInput", "GeometryNodeRepeatOutput"),
    ("NodeClosureInput", "NodeClosureOutput"),
    ("ShaderNodeLightIterInternalInput", "ShaderNodeLightIterInternalOutput"),
];

/// `get_corresponding_output_id` of a zone's input node.
fn output_identifier(node: &Node) -> Option<i32> {
    match &*node.idname {
        "GeometryNodeRepeatInput" => Some(node.storage::<dna::NodeGeometryRepeatInput>().output_node_id),
        "NodeClosureInput" => Some(node.storage::<dna::NodeClosureInput>().output_node_id),
        "ShaderNodeLightIterInternalInput" => Some(i32::from_ne_bytes(node.custom3.to_ne_bytes())),
        _ => None,
    }
}

/// The identifier of the output node of the zone this node is the input of.
#[must_use]
pub fn corresponding_output_identifier(tree: &NodeTree, node: NodeId) -> Option<i32> {
    output_identifier(tree.node(node))
}

/// Notes the output node in a zone's input node.
pub fn set_output_identifier(tree: &mut NodeTree, input: NodeId, identifier: i32) {
    tree.with_node(input, |node| match &*node.idname {
        "GeometryNodeRepeatInput" => {
            node.set_storage(&dna::NodeGeometryRepeatInput { output_node_id: identifier });
        }
        "NodeClosureInput" => {
            node.set_storage(&dna::NodeClosureInput { output_node_id: identifier });
        }
        "ShaderNodeLightIterInternalInput" => node.custom3 = f32::from_ne_bytes(identifier.to_ne_bytes()),
        _ => {}
    });
}

/// `get_corresponding_input` where the node is a zone's output.
#[must_use]
pub fn corresponding_input(tree: &NodeTree, node: NodeId) -> Option<NodeId> {
    let node = tree.node(node);
    let (input, _) = ZONE_TYPES.iter().find(|(_, output)| node.is_type(output))?;
    tree.nodes_by_type(input).find(|id| output_identifier(tree.node(*id)) == Some(node.identifier))
}

/// `bNodeTreeZone`.
#[derive(Clone, Debug)]
pub struct Zone {
    pub input_node: NodeId,
    pub output_node: NodeId,
    pub parent: Option<usize>,
}

/// `bNodeTreeZones`.
#[derive(Clone, Debug, Default)]
pub struct NodeTreeZones {
    pub zones: Vec<Zone>,
    zone_by_node: FxHashMap<NodeId, usize>,
}

impl NodeTreeZones {
    #[must_use]
    pub fn zone(&self, index: usize) -> Option<&Zone> {
        self.zones.get(index)
    }

    #[must_use]
    pub fn parent(&self, index: usize) -> Option<usize> {
        self.zone(index)?.parent
    }

    /// `get_zone_by_node`.
    #[must_use]
    pub fn zone_by_node(&self, node: NodeId) -> Option<usize> {
        self.zone_by_node.get(&node).copied()
    }

    /// `get_zone_by_socket`: the inputs of a zone's input node and the outputs of its output node
    /// are outside.
    #[must_use]
    pub fn zone_by_socket(&self, tree: &NodeTree, socket: SocketId) -> Option<usize> {
        let socket = tree.socket(socket);
        let index = self.zone_by_node(socket.node)?;
        let zone = self.zone(index)?;
        let is_outside = (zone.input_node == socket.node && socket.in_out == InOut::In)
            || (zone.output_node == socket.node && socket.in_out == InOut::Out);
        if is_outside { zone.parent } else { Some(index) }
    }

    /// `contains_zone_recursively`.
    #[must_use]
    pub fn contains(&self, zone: usize, other: usize) -> bool {
        let mut parent = self.parent(other);
        // Parents never go round: `discover_tree_zones` looked.
        while let Some(index) = parent {
            if index == zone {
                return true;
            }
            parent = self.parent(index);
        }
        false
    }
}

/// `find_zone_nodes`; an input or output without its partner makes all zones invalid (none here).
fn find_zone_nodes(tree: &NodeTree) -> (Vec<Zone>, FxHashMap<NodeId, usize>) {
    let (mut zones, mut by_node) = (Vec::new(), FxHashMap::default());
    for (_, output) in ZONE_TYPES {
        for output_node in tree.nodes_by_type(output) {
            let Some(input_node) = corresponding_input(tree, output_node) else {
                return Default::default();
            };
            by_node.insert(output_node, zones.len());
            by_node.insert(input_node, zones.len());
            zones.push(Zone { input_node, output_node, parent: None });
        }
    }
    (zones, by_node)
}

/// `discover_tree_zones`.
pub(crate) fn discover_tree_zones(tree: &NodeTree) -> Option<NodeTreeZones> {
    let topology = tree.topology();
    if topology.has_available_link_cycle {
        return None;
    }
    let (mut zones, inout) = find_zone_nodes(tree);
    if zones.is_empty() {
        return Some(NodeTreeZones::default());
    }
    // For each node, the zones it is in and the zones it comes after.
    let mut flags: FxHashMap<NodeId, (Vec<bool>, Vec<bool>)> = FxHashMap::default();
    let none = || (vec![false; zones.len()], vec![false; zones.len()]);
    let join = |to: &mut (Vec<bool>, Vec<bool>), from: Option<&(Vec<bool>, Vec<bool>)>| {
        let Some(from) = from else { return };
        to.0.iter_mut().zip(&from.0).for_each(|(a, b)| *a |= b);
        to.1.iter_mut().zip(&from.1).for_each(|(a, b)| *a |= b);
    };
    for &id in &topology.toposort_left_to_right {
        let mut own = none();
        for socket in tree.sockets_of(id, InOut::In) {
            if !tree.socket(*socket).is_available() {
                continue;
            }
            for link in topology.links_of(*socket).iter().filter_map(|l| tree.link(*l)).filter(|l| !l.is_muted()) {
                join(&mut own, flags.get(&link.fromnode));
            }
        }
        if let Some((index, zone)) = inout.get(&id).and_then(|i| Some((*i, zones.get(*i)?))) {
            if zone.input_node == id {
                own.0.get_mut(index).into_iter().for_each(|b| *b = true);
            } else {
                join(&mut own, flags.get(&zone.input_node));
                own.0.get_mut(index).into_iter().for_each(|b| *b = false);
                own.1.get_mut(index).into_iter().for_each(|b| *b = true);
            }
        }
        if own.0.iter().zip(&own.1).any(|(a, b)| *a && *b) {
            // A node can't be in and after a zone at once.
            return None;
        }
        flags.insert(id, own);
    }
    // `get_direct_zone_relations`: the zones around a zone, the innermost its parent.
    let around: Vec<Vec<usize>> = zones
        .iter()
        .enumerate()
        .map(|(i, zone)| {
            let inside = flags.get(&zone.output_node).map_or(&[][..], |f| f.0.as_slice());
            inside.iter().enumerate().filter(|(p, is_in)| **is_in && *p != i).map(|(p, _)| p).collect()
        })
        .collect();
    let is_around = |outer: usize, inner: usize| around.get(inner).is_some_and(|a| a.contains(&outer));
    for (i, parents) in around.iter().enumerate() {
        if parents.iter().any(|p| is_around(i, *p)) {
            return None;
        }
        let direct = parents.iter().copied().find(|p| !parents.iter().any(|other| is_around(*p, *other)));
        if let Some(zone) = zones.get_mut(i) {
            zone.parent = direct;
        }
    }
    let mut out = NodeTreeZones { zones, zone_by_node: FxHashMap::default() };
    // `update_zone_per_node`.
    for (id, _) in tree.nodes() {
        let mut found: Option<usize> = None;
        let own = flags.get(&id).map_or(&[][..], |f| f.0.as_slice());
        for index in own.iter().enumerate().filter(|(_, is_in)| **is_in).map(|(i, _)| i) {
            if inout.get(&id) == Some(&index) {
                continue;
            }
            match found {
                None => found = Some(index),
                Some(parent) if out.contains(parent, index) => found = Some(index),
                Some(parent) if out.contains(index, parent) => {}
                // In two zones, neither in the other.
                Some(_) => return None,
            }
        }
        if let Some(index) = found {
            out.zone_by_node.insert(id, index);
        }
    }
    out.zone_by_node.extend(inout);
    let is_output = |node: &Node| {
        matches!(
            &*node.idname,
            "NodeGroupOutput"
                | "ShaderNodeOutputMaterial"
                | "ShaderNodeOutputLight"
                | "ShaderNodeOutputWorld"
                | "ShaderNodeOutputAOV"
        )
    };
    if tree.nodes().any(|(id, node)| is_output(node) && out.zone_by_node(id).is_some()) {
        return None;
    }
    Some(out)
}
