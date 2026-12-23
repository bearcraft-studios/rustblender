// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/nodes/shader/node_shader_tree.cc (v5.3.1): from a tree of its own to
// the graph of a material.

//! A shader tree made fit for the GPU: Add and Mix Shader become the weights of the closures they
//! join, what a Shader to RGB node reads gets closures of its own, and lighting nodes get the loop
//! over the lights.

use crate::intern::node_exec::ntree_exec_begin;
use crate::intern::shader_nodes_inline::SHD_OUTPUT_EEVEE;
use crate::shader::gpu_material::MaterialSources;
use crate::shader::node_shader_util::ntree_exec_gpu_nodes;
use crate::shader::nodes::is_output_class;
use blenkernel::node::{
    InOut, Link, LinkId, NODE_DO_OUTPUT, Node, NodeId, NodeTemplate, NodeTree, SOCK_FLOAT, SOCK_RGBA, SOCK_SHADER,
    SOCK_VECTOR, Socket, SocketId, SocketValue,
};
use blenkernel::node_tree_update::{is_lighting_node, ntree_update_without_main};
use blenkernel::node_tree_zones;
use gpu::material::gpu_material::GPUMaterial;
use rustc_hash::{FxHashMap, FxHashSet};

const SH_NODE_VALUE: (&str, i32) = ("ShaderNodeValue", 102);
const SH_NODE_MATH: (&str, i32) = ("ShaderNodeMath", 115);
const SH_NODE_EMISSION: (&str, i32) = ("ShaderNodeEmission", 140);
const SH_NODE_LIGHT_ITER_INTERNAL_INPUT: (&str, i32) = ("ShaderNodeLightIterInternalInput", 724);
const SH_NODE_LIGHT_ITER_INTERNAL_OUTPUT: (&str, i32) = ("ShaderNodeLightIterInternalOutput", 725);

const NODE_MATH_ADD: i16 = 0;
const NODE_MATH_SUBTRACT: i16 = 1;
const NODE_MATH_MULTIPLY: i16 = 2;
const SHD_MATH_CLAMP: i16 = 1;
const SHD_OUTPUT_ALL: i16 = 0;

/// `ntreeShaderOutputNode`: the output for a target, the active one first.
pub fn shader_output_node(tree: &mut NodeTree, target: i16) -> Option<NodeId> {
    tree.set_output(|node| is_output_class(&node.idname));
    let mut output: Option<(NodeId, &Node)> = None;
    for (id, node) in tree.nodes() {
        if !matches!(&*node.idname, "ShaderNodeOutputMaterial" | "ShaderNodeOutputWorld" | "ShaderNodeOutputLight") {
            continue;
        }
        let is_better = match output {
            None => node.custom1 == SHD_OUTPUT_ALL || node.custom1 == target,
            Some((_, best)) => {
                let is_active = node.flag & NODE_DO_OUTPUT != 0 && best.flag & NODE_DO_OUTPUT == 0;
                if node.custom1 == SHD_OUTPUT_ALL {
                    best.custom1 == SHD_OUTPUT_ALL && is_active
                } else {
                    node.custom1 == target && (best.custom1 == SHD_OUTPUT_ALL || is_active)
                }
            }
        };
        if is_better {
            output = Some((id, node));
        }
    }
    output.map(|(id, _)| id)
}

/// `node_add_static_node`; new nodes come with the flags a tree's own iterations look at unset.
fn add_static_node(tree: &mut NodeTree, (idname, type_legacy): (&str, i32)) -> NodeId {
    let mut template = NodeTemplate::new_shader_node(idname, type_legacy);
    // `node_unique_id`: any identifier no other node has.
    template.node.identifier = tree.nodes().map(|(_, n)| n.identifier).max().unwrap_or(0).max(0) + 1;
    tree.add_node(&template)
}

fn input(tree: &NodeTree, node: NodeId, index: usize) -> Option<SocketId> {
    tree.sockets_of(node, InOut::In).get(index).copied()
}

fn output(tree: &NodeTree, node: NodeId, index: usize) -> Option<SocketId> {
    tree.sockets_of(node, InOut::Out).get(index).copied()
}

fn add_link(tree: &mut NodeTree, from: Option<SocketId>, to: Option<SocketId>) -> Option<LinkId> {
    tree.add_link(from?, to?)
}

fn set_float(tree: &mut NodeTree, socket: Option<SocketId>, value: f32) {
    if let Some(id) = socket {
        tree.with_socket(id, |s| s.value = SocketValue::Float(value));
    }
}

fn link_into(tree: &NodeTree, socket: Option<SocketId>) -> Option<(LinkId, Link)> {
    let id = tree.socket(socket?).link?;
    Some((id, *tree.link(id)?))
}

/// `ntree_shader_unlink_script_nodes`.
fn unlink_script_nodes(tree: &mut NodeTree) {
    for id in tree.link_ids() {
        let is_script = |node| tree.node(node).is_type("ShaderNodeScript");
        if tree.link(id).is_some_and(|l| is_script(l.tonode) || is_script(l.fromnode)) {
            tree.remove_link(id);
        }
    }
}

/// `ntree_shader_copy_branch`: copies of the nodes `filter` takes that lead to `start`, which reads
/// the copies from now on.
fn copy_branch(tree: &mut NodeTree, start: NodeId, filter: fn(&Node) -> bool) {
    let mut branch: FxHashSet<NodeId> = FxHashSet::from_iter([start]);
    tree.chain_iterator_backwards(start, 0, |_, from, _| {
        branch.insert(from);
        true
    });
    let mut copied: FxHashSet<NodeId> = FxHashSet::default();
    tree.chain_iterator_backwards(start, 1, |tree, from, to| {
        for id in [from, to] {
            if filter(tree.node(id)) {
                copied.insert(id);
            }
        }
        true
    });
    let mut copies: FxHashMap<NodeId, NodeId> = FxHashMap::default();
    for id in tree.node_ids().into_iter().filter(|id| copied.contains(id)) {
        let source = tree.node(id);
        let sockets = |ids: &[SocketId]| ids.iter().map(|s| tree.socket(*s).clone()).collect();
        let template =
            NodeTemplate { inputs: sockets(&source.inputs), outputs: sockets(&source.outputs), node: source.clone() };
        copies.insert(id, tree.add_node(&template));
    }
    let same_socket = |tree: &NodeTree, node: NodeId, in_out, socket: SocketId| {
        tree.find_socket(node, in_out, &tree.socket(socket).identifier)
    };
    for id in tree.link_ids() {
        let Some(link) = tree.link(id).copied() else { continue };
        let (from, to) = (copies.get(&link.fromnode).copied(), copies.get(&link.tonode).copied());
        let from_socket = from.map_or(Some(link.fromsock), |n| same_socket(tree, n, InOut::Out, link.fromsock));
        let to_socket = to.map_or(Some(link.tosock), |n| same_socket(tree, n, InOut::In, link.tosock));
        if to.is_some() {
            add_link(tree, from_socket, to_socket);
        } else if from.is_some() && branch.contains(&link.tonode) {
            add_link(tree, from_socket, to_socket);
            tree.remove_link(id);
        }
    }
}

/// `ntree_shader_implicit_closure_cast`: values linked to shaders become emission, shaders linked
/// to values nothing.
fn implicit_closure_cast(tree: &mut NodeTree) {
    let mut modified = false;
    for id in tree.link_ids() {
        let Some(link) = tree.link(id).copied() else { continue };
        let (from, to) = (tree.socket(link.fromsock).ty, tree.socket(link.tosock).ty);
        if from != SOCK_SHADER && to == SOCK_SHADER {
            let emission = add_static_node(tree, SH_NODE_EMISSION);
            let color = tree.find_socket(emission, InOut::In, "Color");
            let shader = tree.find_socket(emission, InOut::Out, "Emission");
            add_link(tree, Some(link.fromsock), color);
            add_link(tree, shader, Some(link.tosock));
            tree.remove_link(id);
            modified = true;
        } else if from == SOCK_SHADER && to != SOCK_SHADER {
            tree.remove_link(id);
            modified = true;
        }
    }
    if modified {
        ntree_update_without_main(tree);
    }
}

/// `ntree_weight_tree_merge_weight`: a weight that has a link already is added to.
fn merge_weight(tree: &mut NodeTree, from: Option<SocketId>, to: Option<SocketId>) -> Option<SocketId> {
    let Some((old, link)) = link_into(tree, from) else { return to };
    // (`custom1` of a new Math node is NODE_MATH_ADD.)
    let add = add_static_node(tree, SH_NODE_MATH);
    let (in0, in1) = (input(tree, add, 0), input(tree, add, 1));
    add_link(tree, Some(link.fromsock), in0);
    add_link(tree, to, in1);
    tree.remove_link(old);
    output(tree, add, 0)
}

fn is_weight_tree(node: &Node) -> bool {
    matches!(
        &*node.idname,
        "ShaderNodeAddShader"
            | "ShaderNodeMixShader"
            | "ShaderNodeOutputWorld"
            | "ShaderNodeOutputMaterial"
            | "ShaderNodeShaderToRGB"
    )
}

/// The nodes that stand for one of the weight tree in the tree turned round.
#[derive(Clone, Copy)]
enum Inverted {
    One(NodeId),
    /// Of a Mix Shader: factor times weight, weight less that, the clamped factor, and the weight.
    Mix([NodeId; 4]),
}

/// `ntree_shader_weight_tree_invert`: turns the tree of Add and Mix Shader nodes round, so that it
/// gives each closure its weight.
fn weight_tree_invert(tree: &mut NodeTree, output_node: NodeId) {
    // The displacement and the thickness are not weights: their links are not seen meanwhile.
    let mut set_aside = Vec::new();
    for name in ["Displacement", "Thickness"] {
        let socket = tree.find_socket(output_node, InOut::In, name);
        if let (Some(socket), Some((_, link))) = (socket, link_into(tree, socket)) {
            tree.with_socket(socket, |s| s.link = None);
            set_aside.push((link, socket));
        }
    }
    let mut tagged: FxHashSet<NodeId> = FxHashSet::from_iter([output_node]);
    tree.chain_iterator_backwards(output_node, 0, |tree, from, to| {
        let to_node = is_weight_tree(tree.node(to));
        if to_node {
            tagged.insert(to);
        }
        let from_node = tree.node(from);
        if matches!(&*from_node.idname, "ShaderNodeAddShader" | "ShaderNodeMixShader") {
            tagged.insert(from);
        }
        // Not past another Shader to RGB: each is dealt with on its own.
        to_node && !from_node.is_type("ShaderNodeShaderToRGB")
    });
    let originals: Vec<NodeId> = tree.node_ids().into_iter().filter(|id| tagged.contains(id)).collect();
    let mut inverted: FxHashMap<NodeId, Inverted> = FxHashMap::default();
    for &id in &originals {
        let new = match &*tree.node(id).idname {
            "ShaderNodeAddShader" => {
                // Every input gets the same weight.
                let node = add_static_node(tree, SH_NODE_MATH);
                let first = input(tree, node, 0);
                set_float(tree, first, 0.0);
                Inverted::One(node)
            }
            "ShaderNodeMixShader" => {
                let mut math = |operation: i16, clamp: i16| {
                    let node = add_static_node(tree, SH_NODE_MATH);
                    tree.with_node(node, |n| {
                        n.custom1 = operation;
                        if clamp != 0 {
                            n.custom2 = clamp;
                        }
                    });
                    node
                };
                let multiply = math(NODE_MATH_MULTIPLY, 0);
                let subtract = math(NODE_MATH_SUBTRACT, 0);
                let factor = math(NODE_MATH_ADD, SHD_MATH_CLAMP);
                let weight = math(NODE_MATH_ADD, 0);
                let zero = input(tree, factor, 0);
                set_float(tree, zero, 0.0);
                if let Some(fac) = tree.find_socket(id, InOut::In, "Fac")
                    && tree.socket(fac).link.is_none()
                    && let SocketValue::Float(value) = tree.socket(fac).value
                {
                    let to = input(tree, factor, 1);
                    set_float(tree, to, value);
                }
                let zero = input(tree, weight, 0);
                set_float(tree, zero, 0.0);
                for (from, to, index) in
                    [(multiply, subtract, 1), (factor, multiply, 1), (weight, multiply, 0), (weight, subtract, 0)]
                {
                    let (from, to) = (output(tree, from, 0), input(tree, to, index));
                    add_link(tree, from, to);
                }
                Inverted::Mix([multiply, subtract, factor, weight])
            }
            _ => {
                // The start: the full weight.
                let node = add_static_node(tree, SH_NODE_VALUE);
                let value = output(tree, node, 0);
                set_float(tree, value, 1.0);
                Inverted::One(node)
            }
        };
        inverted.insert(id, new);
    }
    for &id in &originals {
        let Some(&new) = inverted.get(&id) else { continue };
        for (index, socket) in tree.sockets_of(id, InOut::In).to_vec().into_iter().enumerate() {
            // Named by the links there were; the new ones go the other way.
            let to = match (new, index) {
                (Inverted::One(node), _) => output(tree, node, 0),
                (Inverted::Mix([_, _, factor, _]), 0) => input(tree, factor, 1),
                (Inverted::Mix([_, subtract, ..]), 1) => output(tree, subtract, 0),
                (Inverted::Mix([multiply, ..]), _) => output(tree, multiply, 0),
            };
            let Some((_, link)) = link_into(tree, Some(socket)) else { continue };
            let from_node = tree.node(link.fromnode);
            let weight = match &*from_node.idname {
                "ShaderNodeAddShader" | "ShaderNodeMixShader" => match inverted.get(&link.fromnode) {
                    Some(Inverted::One(node) | Inverted::Mix([_, _, _, node])) => input(tree, *node, 1),
                    None => continue,
                },
                _ if has_weight(from_node) => tree.find_socket(link.fromnode, InOut::In, "Weight"),
                _ => {
                    let new = add_link(tree, Some(link.fromsock), to);
                    tree.with_socket(link.fromsock, |s| s.link = new);
                    continue;
                }
            };
            let to = merge_weight(tree, weight, to);
            let new = add_link(tree, weight, to);
            if let Some(weight) = weight {
                tree.with_socket(weight, |s| s.link = new);
            }
        }
    }
    for (link, socket) in set_aside {
        tree.add_link(link.fromsock, socket);
    }
    ntree_update_without_main(tree);
}

/// The closures, which have a Weight input (`closure_node_filter` without Add and Mix Shader, and
/// with Light Accumulation).
fn has_weight(node: &Node) -> bool {
    is_closure(node) || node.is_type("ShaderNodeLightAccumulation")
}

fn is_closure(node: &Node) -> bool {
    matches!(
        &*node.idname,
        "ShaderNodeBackground"
            | "ShaderNodeBsdfMetallic"
            | "ShaderNodeBsdfDiffuse"
            | "ShaderNodeBsdfGlass"
            | "ShaderNodeBsdfAnisotropic"
            | "ShaderNodeBsdfHairPrincipled"
            | "ShaderNodeBsdfHair"
            | "ShaderNodeBsdfPrincipled"
            | "ShaderNodeBsdfRayPortal"
            | "ShaderNodeBsdfRefraction"
            | "ShaderNodeBsdfToon"
            | "ShaderNodeBsdfTranslucent"
            | "ShaderNodeBsdfTransparent"
            | "ShaderNodeBsdfSheen"
            | "ShaderNodeEeveeSpecular"
            | "ShaderNodeEmission"
            | "ShaderNodeHoldout"
            | "ShaderNodeSubsurfaceScattering"
            | "ShaderNodeVolumeAbsorption"
            | "ShaderNodeVolumePrincipled"
            | "ShaderNodeVolumeScatter"
            | "ShaderNodeVolumeCoefficients"
    )
}

/// `closure_node_filter`.
fn closure_node_filter(node: &Node) -> bool {
    is_closure(node) || matches!(&*node.idname, "ShaderNodeAddShader" | "ShaderNodeMixShader")
}

/// `ntree_shader_shader_to_rgba_branches`.
fn shader_to_rgba_branches(tree: &mut NodeTree) {
    let nodes: Vec<NodeId> = tree.nodes_by_type("ShaderNodeShaderToRGB").collect();
    for node in nodes {
        if link_into(tree, input(tree, node, 0)).is_none() {
            continue;
        }
        copy_branch(tree, node, closure_node_filter);
        ntree_update_without_main(tree);
        weight_tree_invert(tree, node);
    }
}

/// `iter_shader_to_rgba_depth_count`: notes in `tmp_flag` how many Shader to RGB nodes are between a
/// node and the output.
fn shader_to_rgba_depth_count(tree: &mut NodeTree, start: NodeId, max_depth: &mut i16) {
    let (mut stack, mut zone_stack) = (vec![(start, 0i16)], Vec::new());
    while let Some((id, mut depth)) = stack.pop().or_else(|| zone_stack.pop()) {
        let node = tree.node(id);
        if node.tmp_flag >= depth {
            continue;
        }
        if node.is_type("ShaderNodeShaderToRGB") {
            depth += 1;
            *max_depth = depth.max(*max_depth);
        }
        for &socket in &node.inputs {
            if let Some((_, link)) = link_into(tree, Some(socket)).filter(|(_, l)| l.is_valid()) {
                stack.push((link.fromnode, depth));
            }
        }
        zone_stack.extend(node_tree_zones::corresponding_input(tree, id).map(|input| (input, depth)));
        tree.with_node(id, |n| n.tmp_flag = n.tmp_flag.max(depth));
    }
}

fn disconnect_input(tree: &mut NodeTree, node: NodeId, index: usize) {
    if let Some((link, _)) = link_into(tree, input(tree, node, index)) {
        tree.remove_link(link);
    }
}

/// `shader_node_disconnect_inactive_mix_branch`.
fn disconnect_inactive_mix_branch(
    tree: &mut NodeTree,
    node: NodeId,
    factor_index: usize,
    a_index: Option<usize>,
    b_index: Option<usize>,
    clamp_factor: bool,
) {
    let Some(socket) = input(tree, node, factor_index) else { return };
    if link_into(tree, Some(socket)).is_some() {
        return;
    }
    let clamped = |v: f32| if clamp_factor { v.clamp(0.0, 1.0) } else { v };
    let factor = match (tree.socket(socket).ty, &tree.socket(socket).value) {
        (SOCK_FLOAT, SocketValue::Float(value)) => clamped(*value),
        (SOCK_VECTOR, SocketValue::Vector { value: [x, y, z, _], .. }) => {
            let [x, y, z] = [*x, *y, *z].map(clamped);
            if x == y && x == z { x } else { 0.5 }
        }
        _ => 0.5,
    };
    let unused = if factor == 1.0 && a_index.is_some() {
        a_index
    } else if factor == 0.0 {
        b_index
    } else {
        None
    };
    if let Some(index) = unused {
        disconnect_input(tree, node, index);
    }
}

/// `ntree_shader_disconnect_inactive_mix_branches`.
fn disconnect_inactive_mix_branches(tree: &mut NodeTree) {
    for id in tree.node_ids() {
        let node = tree.node(id);
        if node.is_type("ShaderNodeMixShader") {
            disconnect_inactive_mix_branch(tree, id, 0, Some(1), Some(2), true);
            continue;
        }
        if !node.is_type("ShaderNodeMix") {
            continue;
        }
        let storage: dna::NodeShaderMix = node.storage();
        let clamp = storage.clamp_factor != 0;
        // Then the sockets of the other data types, which are not in use.
        let unused: Vec<usize> = match storage.data_type {
            SOCK_FLOAT => {
                disconnect_inactive_mix_branch(tree, id, 0, Some(2), Some(3), clamp);
                vec![1, 4, 5, 6, 7]
            }
            SOCK_VECTOR => {
                // `NODE_MIX_MODE_UNIFORM`.
                let factor = usize::from(storage.factor_mode != 0);
                disconnect_inactive_mix_branch(tree, id, factor, Some(4), Some(5), clamp);
                vec![1 - factor, 2, 3, 6, 7]
            }
            SOCK_RGBA => {
                // A's alpha is always used, whatever the factor.
                disconnect_inactive_mix_branch(tree, id, 0, None, Some(7), clamp);
                vec![1, 2, 3, 4, 5]
            }
            _ => Vec::new(),
        };
        for index in unused {
            disconnect_input(tree, id, index);
        }
    }
}

/// `ntree_shader_pruned_unused`.
fn prune_unused(tree: &mut NodeTree, output_node: Option<NodeId>) {
    disconnect_inactive_mix_branches(tree);
    let mut used: FxHashSet<NodeId> = FxHashSet::default();
    let starts: Vec<NodeId> = output_node.into_iter().chain(tree.nodes_by_type("ShaderNodeOutputAOV")).collect();
    for start in starts {
        used.insert(start);
        tree.chain_iterator_backwards(start, 0, |_, from, to| {
            used.extend([from, to]);
            true
        });
    }
    if tree.nodes().any(|(id, _)| !used.contains(&id)) {
        tree.remove_nodes(|id| !used.contains(&id));
        ntree_update_without_main(tree);
    }
}

/// `ntree_shader_setup_custom_lighting_zone`.
fn setup_custom_lighting_zone(tree: &mut NodeTree) {
    if tree.nodes_by_type("ShaderNodeLightAccumulation").next().is_none() {
        return;
    }
    let mut zone: Option<(NodeId, NodeId)> = None;
    let mut zone_outs: FxHashMap<SocketId, SocketId> = FxHashMap::default();
    // (The nodes added on the way are none of these.)
    for id in tree.node_ids() {
        if !is_lighting_node(tree.node(id)) {
            continue;
        }
        let (zone_input, zone_output) = *zone.get_or_insert_with(|| {
            let zone_input = add_static_node(tree, SH_NODE_LIGHT_ITER_INTERNAL_INPUT);
            let zone_output = add_static_node(tree, SH_NODE_LIGHT_ITER_INTERNAL_OUTPUT);
            let identifier = tree.node(zone_output).identifier;
            node_tree_zones::set_output_identifier(tree, zone_input, identifier);
            (zone_input, zone_output)
        });
        let light_index = tree.find_socket(id, InOut::In, "LightIndex");
        let index = output(tree, zone_input, 0);
        add_link(tree, index, light_index);
        if tree.node(id).is_type("ShaderNodeLightAccumulation") {
            // The zone hands each accumulation on by sockets of its own.
            let socket = Socket {
                identifier: "ShaderZoneIO".into(),
                name: "ShaderZoneIO".into(),
                idname: "NodeSocketShader".into(),
                ty: SOCK_SHADER,
                default_is_value: true,
                stack_index: -1,
                ..Default::default()
            };
            tree.add_socket(zone_input, InOut::In, socket.clone());
            tree.add_socket(zone_input, InOut::Out, socket.clone());
            let zone_in = tree.add_socket(zone_output, InOut::In, socket.clone());
            let zone_out = tree.add_socket(zone_output, InOut::Out, socket);
            if let Some(accumulated) = output(tree, id, 0) {
                tree.add_link(accumulated, zone_in);
                zone_outs.insert(accumulated, zone_out);
            }
        }
    }
    for id in tree.link_ids() {
        let Some(link) = tree.link(id).copied() else { continue };
        let is_inside = tree.node(link.tonode).is_type("ShaderNodeLightIterInternalOutput");
        if let Some(&from) = zone_outs.get(&link.fromsock).filter(|_| !is_inside) {
            tree.add_link(from, link.tosock);
            tree.remove_link(id);
        }
    }
}

/// `ntreeGPUMaterialNodes`: the graph of a tree that `inline_shader_node_tree` made.
pub fn ntree_gpu_material_nodes(tree: &mut NodeTree, material: &mut GPUMaterial, sources: &dyn MaterialSources) {
    unlink_script_nodes(tree);
    let output_node = shader_output_node(tree, SHD_OUTPUT_EEVEE);
    implicit_closure_cast(tree);
    prune_unused(tree, output_node);
    if let Some(output_node) = output_node {
        shader_to_rgba_branches(tree);
        weight_tree_invert(tree, output_node);
        setup_custom_lighting_zone(tree);
    }
    // `ntreeShaderBeginExecTree`.
    tree.set_output(|node| is_output_class(&node.idname));
    let mut exec = ntree_exec_begin(tree);
    for id in exec.tree.node_ids() {
        // (Which also runs the nodes that `ntree_exec_begin` had turned off for an invalid link.)
        exec.tree.with_node(id, |n| {
            n.tmp_flag = -1;
            n.need_exec = true;
        });
    }
    // By the number of Shader to RGB nodes on the way, so that each finds its closures ready.
    let mut max_depth = 0;
    let aovs: Vec<NodeId> = exec.tree.nodes_by_type("ShaderNodeOutputAOV").collect();
    for start in output_node.into_iter().chain(aovs.iter().copied()) {
        shader_to_rgba_depth_count(exec.tree, start, &mut max_depth);
    }
    for depth in (0..=max_depth).rev() {
        ntree_exec_gpu_nodes(&mut exec, material, output_node, depth, sources);
        for &aov in &aovs {
            ntree_exec_gpu_nodes(&mut exec, material, Some(aov), depth, sources);
        }
    }
}
