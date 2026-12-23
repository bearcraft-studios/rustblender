// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/node_tree_update.cc (v5.3.1): what an update does to
// a shader tree that is being evaluated.

//! `BKE_ntree_update_without_main` of a shader tree: each input's link, the links inside muted
//! nodes, and which links are valid.
//!
//! What a node's own update does to its sockets (`updatefunc`) is the caller's, as it is the node
//! types'. Structure types (`get_structure_type_link_error`) are not ported: they forbid links of
//! geometry nodes' grids and lists.

use crate::node::{
    InOut, Link, NODE_LINK_VALID, Node, NodeTree, SOCK_BOOLEAN, SOCK_BUNDLE, SOCK_CLOSURE, SOCK_CUSTOM, SOCK_FLOAT,
    SOCK_INT, SOCK_MENU, SOCK_RGBA, SOCK_ROTATION, SOCK_SHADER, SOCK_STRING, SOCK_VECTOR, Socket, SocketId,
};

/// `get_internal_link_type_priority`.
fn internal_link_type_priority(from: &Socket, to: &Socket) -> i32 {
    let order: &[i16] = match to.ty {
        SOCK_RGBA => &[SOCK_BOOLEAN, SOCK_INT, SOCK_FLOAT, SOCK_RGBA],
        SOCK_VECTOR => &[SOCK_BOOLEAN, SOCK_INT, SOCK_FLOAT, SOCK_VECTOR],
        SOCK_FLOAT => &[SOCK_VECTOR, SOCK_RGBA, SOCK_BOOLEAN, SOCK_INT, SOCK_FLOAT],
        SOCK_INT => &[SOCK_VECTOR, SOCK_RGBA, SOCK_BOOLEAN, SOCK_FLOAT, SOCK_INT],
        SOCK_BOOLEAN => &[SOCK_VECTOR, SOCK_RGBA, SOCK_FLOAT, SOCK_INT, SOCK_BOOLEAN],
        SOCK_ROTATION => &[SOCK_FLOAT, SOCK_VECTOR, SOCK_ROTATION],
        // The other types only take their own, custom ones by name.
        _ if to.ty == from.ty && (to.ty != SOCK_CUSTOM || to.idname == from.idname) => return 1,
        _ => return -1,
    };
    order.iter().position(|ty| *ty == from.ty).map_or(-1, |i| i as i32 + 1)
}

/// `no_muted_links` of the declarations (nodes/*/nodes, v5.3.1): a socket a muted node passes nothing
/// from or to.
fn no_muted_links(node: &Node, socket: &Socket) -> bool {
    let identifiers: &[&str] = match (&*node.idname, socket.in_out) {
        ("GeometryNodeImageTexture", InOut::Out) => &["Color", "Alpha"],
        ("GeometryNodeMeshBevel", InOut::Out) => &["Vertex Face", "Edge Face", "Outer Edge", "Mid Edge"],
        ("ShaderNodeVectorCurve", InOut::In) => &["Fac"],
        ("ShaderNodeRGBCurve", InOut::In) => &["Fac"],
        ("ShaderNodeFloatCurve", InOut::In) => &["Factor"],
        ("ShaderNodeMix", InOut::In) => &["Factor_Float", "Factor_Vector"],
        ("ShaderNodeRadialTiling", InOut::Out) => {
            &["Segment Coordinates", "Segment ID", "Segment Width", "Segment Rotation"]
        }
        ("ShaderNodeTexBrick", InOut::In) => {
            &["Mortar", "Scale", "Mortar Size", "Mortar Smooth", "Bias", "Brick Width", "Row Height"]
        }
        ("ShaderNodeTexChecker", InOut::In) => &["Scale"],
        ("ShaderNodeTexEnvironment", InOut::Out) => &["Color"],
        ("ShaderNodeTexGradient", InOut::Out) => &["Color", "Fac"],
        ("ShaderNodeTexImage", InOut::Out) => &["Color", "Alpha"],
        ("ShaderNodeTexMagic", InOut::Out) => &["Color", "Fac"],
        ("ShaderNodeTexNoise", InOut::Out) => &["Fac", "Color"],
        ("ShaderNodeTexSky", InOut::Out) => &["Color"],
        ("ShaderNodeTexVoronoi", InOut::Out) => &["Distance", "Color", "Position", "W", "Radius"],
        ("ShaderNodeTexWave", InOut::Out) => &["Color", "Fac"],
        _ => &[],
    };
    identifiers.contains(&&*socket.identifier)
}

/// `find_internally_linked_input`.
fn find_internally_linked_input(tree: &NodeTree, node: &Node, output: &Socket) -> Option<SocketId> {
    // The types' own `internally_linked_input` (nodes/geometry/nodes).
    match &*node.idname {
        "NodeEnableOutput" => {
            return node.inputs.iter().copied().find(|s| tree.socket(*s).identifier == output.identifier);
        }
        "GeometryNodeSwitch" => return node.inputs.get(1).copied(),
        "GeometryNodeIndexSwitch" => {
            let has_items = node.storage::<dna::NodeIndexSwitch>().items_num != 0;
            return node.inputs.get(1).copied().filter(|_| has_items);
        }
        "GeometryNodeMenuSwitch" => {
            let has_items = node.storage::<dna::NodeMenuSwitch>().enum_definition.items_num != 0;
            let is_first = node.outputs.first().is_some_and(|s| tree.socket(*s).identifier == output.identifier);
            return node.inputs.get(1).copied().filter(|_| has_items && is_first);
        }
        // Follows the closure's signature, which waits for closures.
        "NodeEvaluateClosure" => {
            log::error!("not ported: links through a muted Evaluate Closure node");
            return None;
        }
        _ => {}
    }
    let mut selected: Option<(SocketId, i32, bool)> = None;
    for &id in &node.inputs {
        let input = tree.socket(id);
        if !input.is_available() || no_muted_links(node, input) {
            continue;
        }
        let priority = internal_link_type_priority(input, output);
        if priority < 0 {
            continue;
        }
        let is_linked = !tree.topology().links_of(id).is_empty();
        if selected.is_none_or(|(_, best, best_linked)| priority > best || (is_linked && !best_linked)) {
            selected = Some((id, priority, is_linked));
        }
    }
    selected.map(|(id, ..)| id)
}

/// `update_internal_links`.
pub fn update_internal_links(tree: &mut NodeTree) {
    for id in tree.node_ids() {
        let node = tree.node(id);
        let internal_links: Vec<_> = node
            .outputs
            .iter()
            .map(|output| (*output, tree.socket(*output)))
            .filter(|(_, output)| output.is_available() && !no_muted_links(node, output))
            .filter_map(|(id, output)| Some((find_internally_linked_input(tree, node, output)?, id)))
            .collect();
        for &(input, output) in &internal_links {
            tree.with_socket(output, |s| s.internal_link_input = Some(input));
        }
        tree.with_node(id, |n| n.internal_links = internal_links);
    }
}

/// `update_socket_link_and_use`.
fn update_socket_links(tree: &mut NodeTree) {
    for id in tree.node_ids() {
        for socket in tree.sockets_of(id, InOut::In).to_vec() {
            let link = tree.topology().links_of(socket).first().copied();
            tree.with_socket(socket, |s| s.link = link);
        }
    }
}

/// `shader_validate_link` (nodes/shader/node_shader_tree.cc): whether a link between these types
/// means something. A shader goes only into shaders; anything with a value into a shader is
/// emission.
#[must_use]
pub fn shader_validate_link(from: i16, to: i16) -> bool {
    if from == SOCK_SHADER {
        return to == SOCK_SHADER;
    }
    let special = |ty| matches!(ty, SOCK_BUNDLE | SOCK_CLOSURE | SOCK_MENU | SOCK_STRING);
    if special(from) || special(to) { from == to } else { true }
}

/// `ShaderNodeAncestorFlags`: what an input of a node leads to.
type Ancestors = u8;
const MATERIAL_OUTPUT: Ancestors = 1;
const OTHER_OUTPUT: Ancestors = 1 << 1;
const SHADER_TO_RGB: Ancestors = 1 << 2;
const LIGHT_ACCUMULATION_COLOR: Ancestors = 1 << 3;

/// `shader_tree_tag_inputs_by_ancestor`, by the sockets' numbers.
fn tag_inputs_by_ancestor(tree: &NodeTree) -> Vec<Ancestors> {
    let mut tags = vec![0; tree.places().1];
    let topology = tree.topology();
    for &id in &topology.toposort_right_to_left {
        let node = tree.node(id);
        let is_output = matches!(
            &*node.idname,
            "ShaderNodeOutputMaterial" | "ShaderNodeOutputWorld" | "ShaderNodeOutputLight" | "ShaderNodeOutputAOV"
        );
        let mut flags = 0;
        for link in node.outputs.iter().flat_map(|s| topology.links_of(*s)).filter_map(|l| tree.link(*l)) {
            if tree.link_is_used(link) {
                flags |= tags.get(link.tosock.0 as usize).copied().unwrap_or(0);
            }
        }
        let is_accumulation = node.is_type("ShaderNodeLightAccumulation");
        if node.is_type("ShaderNodeShaderToRGB") {
            flags |= SHADER_TO_RGB;
        } else if is_accumulation {
            flags = 0;
        }
        for &socket in &node.inputs {
            let identifier = &*tree.socket(socket).identifier;
            let tag = if is_output {
                if node.is_type("ShaderNodeOutputMaterial") && identifier == "Surface" {
                    MATERIAL_OUTPUT
                } else {
                    OTHER_OUTPUT
                }
            } else if is_accumulation && matches!(identifier, "Diffuse Color" | "Glossy Color" | "Transmission Color") {
                flags | LIGHT_ACCUMULATION_COLOR
            } else {
                flags
            };
            if let Some(slot) = tags.get_mut(socket.0 as usize) {
                *slot = tag;
            }
        }
    }
    tags
}

/// `SHD_ATTRIBUTE_LIGHT` and `SHD_VECT_TRANSFORM_SPACE_LIGHT`.
const SHD_ATTRIBUTE_LIGHT: i32 = 4;
const SHD_VECT_TRANSFORM_SPACE_LIGHT: i32 = 3;

/// `is_lighting_node`.
#[must_use]
pub fn is_lighting_node(node: &Node) -> bool {
    match &*node.idname {
        "ShaderNodeLightAccumulation"
        | "ShaderNodeLightInfo"
        | "ShaderNodeLightEvaluation"
        | "ShaderNodeShadowRaycast" => true,
        "ShaderNodeAttribute" => node.storage::<dna::NodeShaderAttribute>().r#type == SHD_ATTRIBUTE_LIGHT,
        "ShaderNodeVectorTransform" => {
            let storage = node.storage::<dna::NodeShaderVectTransform>();
            [storage.convert_from, storage.convert_to].contains(&SHD_VECT_TRANSFORM_SPACE_LIGHT)
        }
        _ => false,
    }
}

/// Whether `shader_tree_link_error` has something against a link.
fn has_link_error(tree: &NodeTree, link: &Link, tags: &[Ancestors]) -> bool {
    let from = tree.node(link.fromnode);
    if !is_lighting_node(from) {
        return false;
    }
    let to = tags.get(link.tosock.0 as usize).copied().unwrap_or(0);
    let forbidden = if from.is_type("ShaderNodeLightAccumulation") {
        OTHER_OUTPUT
    } else {
        MATERIAL_OUTPUT | OTHER_OUTPUT | LIGHT_ACCUMULATION_COLOR
    };
    to & (SHADER_TO_RGB | forbidden) != 0
}

/// `update_link_validation`.
fn update_link_validation(tree: &mut NodeTree) {
    let tags = tag_inputs_by_ancestor(tree);
    let topology = tree.topology();
    let valid: Vec<_> = tree
        .links()
        .map(|(id, link)| {
            let is_valid = tree.link_is_available(link)
                && topology.left_to_right_index(link.fromnode) <= topology.left_to_right_index(link.tonode)
                && shader_validate_link(tree.socket(link.fromsock).ty, tree.socket(link.tosock).ty)
                && !has_link_error(tree, link, &tags);
            (id, is_valid)
        })
        .collect();
    for (id, is_valid) in valid {
        tree.with_link(id, |l| if is_valid { l.flag |= NODE_LINK_VALID } else { l.flag &= !NODE_LINK_VALID });
    }
}

/// `BKE_ntree_update_without_main`.
pub fn ntree_update_without_main(tree: &mut NodeTree) {
    update_socket_links(tree);
    update_internal_links(tree);
    update_link_validation(tree);
}
