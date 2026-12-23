// SPDX-FileCopyrightText: 2025 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/nodes/intern/shader_nodes_inline.cc, and the conversions it uses of
// source/blender/blenkernel/intern/type_conversions.cc (v5.3.1).

//! A shader tree without groups, reroutes, muted nodes and zones that can be unrolled: the nodes
//! that matter for the outputs are copied to a new tree, and what only depends on constants is
//! worked out here.
//!
//! Not ported yet, each named in the errors where a tree has one: closures, bundles, the switches
//! (menu, index, plain, Enable Output), Menu input, Implicit Conversion and Warning.

use crate::shader::nodes::{Folded, fold};
use blenkernel::node::{
    InOut, Link, Node, NodeId, NodeTemplate, NodeTree, SOCK_BOOLEAN, SOCK_FLOAT, SOCK_HIDE_VALUE, SOCK_INT, SOCK_MENU,
    SOCK_RGBA, SOCK_SHADER, SOCK_STRING, SOCK_VECTOR, Socket, SocketId, SocketValue as Default_,
};
use blenkernel::node_tree_update::shader_validate_link;
use blenkernel::node_tree_zones::{self, NodeTreeZones};
use rustc_hash::{FxHashMap, FxHashSet};
use std::sync::Arc;

/// `NodeShaderOutputTarget`.
pub const SHD_OUTPUT_ALL: i16 = 0;
pub const SHD_OUTPUT_EEVEE: i16 = 1;
pub const SHD_OUTPUT_CYCLES: i16 = 2;

/// `NodeWarningType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeWarningType {
    Error,
    Warning,
    Info,
}

/// `InlineShaderNodeTreeParams::ErrorMessage`; the node is named by its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErrorMessage {
    pub node: Arc<str>,
    pub message: String,
    pub ty: NodeWarningType,
}

/// The type of the data-block a tree belongs to, which tells what its outputs are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TreeOwner {
    #[default]
    Material,
    World,
    Light,
    LineStyle,
}

/// `InlineShaderNodeTreeParams`.
#[derive(Clone, Debug)]
pub struct InlineShaderNodeTreeParams {
    /// Keep repeat zones in the tree (for engines that can run them); some may still be unrolled.
    pub allow_preserving_repeat_zones: bool,
    pub target_engine: i16,
    pub owner: TreeOwner,
    /// `U.nodes_stack_limit`.
    pub nodes_stack_limit: usize,
    pub error_messages: Vec<ErrorMessage>,
}

impl Default for InlineShaderNodeTreeParams {
    fn default() -> Self {
        Self {
            allow_preserving_repeat_zones: false,
            target_engine: SHD_OUTPUT_ALL,
            owner: TreeOwner::Material,
            nodes_stack_limit: 100,
            error_messages: Vec::new(),
        }
    }
}

/// `PrimitiveSocketValue`.
#[derive(Clone, Debug, PartialEq)]
pub enum Primitive {
    Int(i32),
    Float(f32),
    Bool(bool),
    Color([f32; 4]),
    Vector([f32; 3]),
    Menu(i32),
    String(Arc<str>),
}

/// `IMB_colormanagement_get_luminance` with the coefficients of the default configuration.
#[must_use]
pub fn luminance(rgb: &[f32]) -> f32 {
    rgb.iter().zip([0.2126, 0.7152, 0.0722]).fold(0.0, |sum, (c, w)| sum + c * w)
}

impl Primitive {
    /// The value a type starts with (`default_value` of its CPPType).
    fn zero(ty: i16) -> Option<Self> {
        Some(match ty {
            SOCK_INT => Self::Int(0),
            SOCK_BOOLEAN => Self::Bool(false),
            SOCK_VECTOR => Self::Vector([0.0; 3]),
            SOCK_RGBA => Self::Color([0.0; 4]),
            SOCK_FLOAT => Self::Float(0.0),
            SOCK_STRING => Self::String("".into()),
            SOCK_MENU => Self::Menu(0),
            _ => return None,
        })
    }

    /// `DataTypeConversions`: as a value of a socket of another type, where that is possible.
    #[must_use]
    pub fn converted(&self, ty: i16) -> Option<Self> {
        let splat = |v: f32| [v, v, v, 1.0];
        Some(match (ty, self) {
            (SOCK_FLOAT, Self::Float(_))
            | (SOCK_INT, Self::Int(_))
            | (SOCK_BOOLEAN, Self::Bool(_))
            | (SOCK_VECTOR, Self::Vector(_))
            | (SOCK_RGBA, Self::Color(_))
            | (SOCK_MENU, Self::Menu(_))
            | (SOCK_STRING, Self::String(_)) => self.clone(),
            (SOCK_FLOAT, Self::Int(v)) => Self::Float(*v as f32),
            (SOCK_FLOAT, Self::Bool(v)) => Self::Float(f32::from(u8::from(*v))),
            (SOCK_FLOAT, Self::Vector([x, y, z])) => Self::Float((x + y + z) / 3.0),
            (SOCK_FLOAT, Self::Color(c)) => Self::Float(luminance(c)),
            (SOCK_INT, Self::Float(v)) => Self::Int(*v as i32),
            (SOCK_INT, Self::Bool(v)) => Self::Int(i32::from(*v)),
            (SOCK_INT, Self::Vector([x, y, z])) => Self::Int(((x + y + z) / 3.0) as i32),
            (SOCK_INT, Self::Color(c)) => Self::Int(luminance(c) as i32),
            (SOCK_BOOLEAN, Self::Float(v)) => Self::Bool(*v > 0.0),
            (SOCK_BOOLEAN, Self::Int(v)) => Self::Bool(*v > 0),
            (SOCK_BOOLEAN, Self::Vector(v)) => Self::Bool(v.iter().any(|c| *c != 0.0)),
            (SOCK_BOOLEAN, Self::Color(c)) => Self::Bool(luminance(c) > 0.0),
            (SOCK_VECTOR, Self::Float(v)) => Self::Vector([*v; 3]),
            (SOCK_VECTOR, Self::Int(v)) => Self::Vector([*v as f32; 3]),
            (SOCK_VECTOR, Self::Bool(v)) => Self::Vector([f32::from(u8::from(*v)); 3]),
            (SOCK_VECTOR, Self::Color([r, g, b, _])) => Self::Vector([*r, *g, *b]),
            (SOCK_RGBA, Self::Float(v)) => Self::Color(splat(*v)),
            (SOCK_RGBA, Self::Int(v)) => Self::Color(splat(*v as f32)),
            (SOCK_RGBA, Self::Bool(v)) => Self::Color(splat(f32::from(u8::from(*v)))),
            (SOCK_RGBA, Self::Vector([x, y, z])) => Self::Color([*x, *y, *z, 1.0]),
            _ => return None,
        })
    }
}

/// `ComputeContext`: where a tree is evaluated. 0 is the tree itself.
type ContextId = u32;
const ROOT: ContextId = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum ContextKind {
    Root,
    /// Inside the group of this node, which is in the tree with this number.
    Group {
        node: NodeId,
        tree: u32,
    },
    /// In one iteration of the zone with this output node.
    Repeat {
        output: NodeId,
        iteration: i32,
    },
}

#[derive(Clone, Copy, Debug)]
struct Context {
    parent: ContextId,
    kind: ContextKind,
    depth: usize,
}

/// The iteration that stands for the whole zone when it is kept.
const PRESERVED_ITERATION: i32 = -1;

/// `SocketInContext`: with the number of its tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Sock {
    context: ContextId,
    tree: u32,
    socket: SocketId,
}

/// `NodeInContext`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct NodeIn {
    context: ContextId,
    tree: u32,
    node: NodeId,
}

/// `SocketValue`.
#[derive(Clone, Debug)]
enum Value {
    Fallback,
    /// Ignored when it is linked to an input.
    Dangling,
    /// An output of the new tree.
    Linked(SocketId),
    /// An input of an original tree, with its own value.
    Input(u32, SocketId),
    Primitive(Primitive),
}

#[derive(Default)]
struct PreservedZone {
    input: Option<NodeId>,
    output: Option<NodeId>,
}

struct Inputs {
    has_missing: bool,
    all_primitive: bool,
}

struct Inliner<'a> {
    trees: Vec<Arc<NodeTree>>,
    dst: NodeTree,
    params: &'a mut InlineShaderNodeTreeParams,
    contexts: Vec<Context>,
    context_ids: FxHashMap<(ContextId, ContextKind), ContextId>,
    /// `parent_zone_contexts_`: the context around a zone's.
    parent_zone_contexts: FxHashMap<ContextId, ContextId>,
    values: FxHashMap<Sock, Value>,
    copied_zones: FxHashMap<NodeIn, PreservedZone>,
    scheduled: Vec<Sock>,
    counter: i32,
    repeat_zones_to_force_inline: FxHashSet<(ContextId, NodeId)>,
}

/// `socket_is_ignored`.
fn is_ignored(socket: &Socket) -> bool {
    !socket.is_available() || &*socket.idname == "NodeSocketVirtual"
}

impl Inliner<'_> {
    fn tree(&self, index: u32) -> Arc<NodeTree> {
        self.trees.get(index as usize).cloned().unwrap_or_default()
    }

    fn tree_index(&mut self, tree: &Arc<NodeTree>) -> u32 {
        let found = self.trees.iter().position(|t| Arc::ptr_eq(t, tree));
        found.unwrap_or_else(|| {
            self.trees.push(Arc::clone(tree));
            self.trees.len() - 1
        }) as u32
    }

    /// `compute_context_cache_`.
    fn context(&mut self, parent: ContextId, kind: ContextKind) -> ContextId {
        if let Some(id) = self.context_ids.get(&(parent, kind)) {
            return *id;
        }
        let id = self.contexts.len() as ContextId;
        let depth = self.contexts.get(parent as usize).map_or(0, |c| c.depth) + 1;
        self.contexts.push(Context { parent, kind, depth });
        self.context_ids.insert((parent, kind), id);
        id
    }

    fn context_of(&self, id: ContextId) -> Context {
        self.contexts.get(id as usize).copied().unwrap_or(Context { parent: ROOT, kind: ContextKind::Root, depth: 0 })
    }

    fn report_error(&mut self, node: NodeIn, message: &str, ty: NodeWarningType) {
        // `NodeWarningPropagation`: all, none, only errors, errors and warnings.
        let is_propagated = |propagation: i8| match propagation {
            0 => true,
            2 => ty == NodeWarningType::Error,
            3 => ty != NodeWarningType::Info,
            _ => false,
        };
        let (mut at, mut context) = (node, node.context);
        loop {
            let tree = self.tree(at.tree);
            let source = tree.node(at.node);
            self.params.error_messages.push(ErrorMessage { node: source.name.clone(), message: message.into(), ty });
            loop {
                if context == ROOT || !is_propagated(source.warning_propagation) {
                    return;
                }
                let around = self.context_of(context);
                context = around.parent;
                if let ContextKind::Group { node, tree } = around.kind {
                    at = NodeIn { context, tree, node };
                    break;
                }
            }
        }
    }

    fn find_trees(&mut self, context: ContextId, tree: &Arc<NodeTree>, out: &mut Vec<(ContextId, u32)>) {
        let Some(zones) = tree.zones() else { return };
        let index = self.tree_index(tree);
        out.push((context, index));
        for (id, node) in tree.nodes() {
            // Groups in zones are ignored.
            if !node.is_group() || node.is_muted() || zones.zone_by_node(id).is_some() {
                continue;
            }
            if let Some(group) = &node.group {
                let inside = self.context(context, ContextKind::Group { node: id, tree: index });
                self.find_trees(inside, group, out);
            }
        }
    }

    /// `find_final_output_sockets`.
    fn find_final_output_sockets(&mut self) -> Vec<Sock> {
        let mut trees = Vec::new();
        let source = self.tree(0);
        self.find_trees(ROOT, &source, &mut trees);
        let types: &[&str] = match self.params.owner {
            TreeOwner::Material => &["ShaderNodeOutputMaterial", "ShaderNodeOutputLight", "ShaderNodeOutputAOV"],
            TreeOwner::World => &["ShaderNodeOutputWorld", "ShaderNodeOutputAOV"],
            TreeOwner::Light => &["ShaderNodeOutputLight"],
            TreeOwner::LineStyle => &["ShaderNodeOutputLineStyle"],
        };
        let mut out = Vec::new();
        for ty in types {
            for &(context, index) in &trees {
                let tree = self.tree(index);
                for id in tree.nodes_by_type(ty) {
                    let node = tree.node(id);
                    let has_target =
                        matches!(*ty, "ShaderNodeOutputMaterial" | "ShaderNodeOutputLight" | "ShaderNodeOutputWorld");
                    let target = if has_target { node.custom1 } else { SHD_OUTPUT_ALL };
                    if target != SHD_OUTPUT_ALL && target != self.params.target_engine {
                        continue;
                    }
                    if tree.zones().is_some_and(|z| z.zone_by_node(id).is_some()) {
                        let node = NodeIn { context, tree: index, node: id };
                        self.report_error(node, "Output node must not be in zone", NodeWarningType::Error);
                        continue;
                    }
                    out.extend(node.inputs.iter().map(|&socket| Sock { context, tree: index, socket }));
                }
            }
        }
        out
    }

    /// `do_inline`.
    fn do_inline(&mut self) -> bool {
        let source = self.tree(0);
        if source.topology().has_available_link_cycle {
            return false;
        }
        let outputs = self.find_final_output_sockets();
        self.scheduled.extend(&outputs);
        while let Some(&socket) = self.scheduled.last() {
            let before = self.scheduled.len();
            self.handle_socket(socket);
            // Nothing more to wait for: this one is done.
            if self.scheduled.len() == before {
                self.scheduled.pop();
            }
        }
        let mut copies: FxHashMap<NodeIn, NodeId> = FxHashMap::default();
        for socket in outputs {
            let tree = self.tree(socket.tree);
            let node = NodeIn { context: socket.context, tree: socket.tree, node: tree.socket(socket.socket).node };
            let copy = match copies.get(&node) {
                Some(copy) => *copy,
                None => {
                    let copy = self.copy_node(&tree, node.node);
                    copies.insert(node, copy);
                    copy
                }
            };
            let index = tree.socket_index(socket.socket);
            // (An unavailable socket has no value: the original's lookup only asserts.)
            if let (Some(&to), Some(value)) = (self.dst.node(copy).inputs.get(index), self.values.get(&socket).cloned())
            {
                self.set_input_socket_value(node, to, &value);
            }
        }
        // `restore_zones_in_output_tree`.
        for zone in std::mem::take(&mut self.copied_zones).into_values() {
            if let (Some(input), Some(output)) = (zone.input, zone.output) {
                let identifier = self.dst.node(output).identifier;
                node_tree_zones::set_output_identifier(&mut self.dst, input, identifier);
            }
        }
        true
    }

    fn copy_node(&mut self, tree: &NodeTree, node: NodeId) -> NodeId {
        self.counter += 1;
        let identifier = self.counter;
        let copy = self.dst.copy_node(tree, node);
        self.dst.with_node(copy, |n| n.identifier = identifier);
        copy
    }

    /// `add_node`.
    fn add_node(&mut self, idname: &str, type_legacy: i32) -> NodeId {
        self.counter += 1;
        let mut template = NodeTemplate::new_shader_node(idname, type_legacy);
        template.node.identifier = self.counter;
        self.dst.add_node(&template)
    }

    fn handle_socket(&mut self, at: Sock) {
        let tree = self.tree(at.tree);
        let socket = tree.socket(at.socket);
        if !socket.is_available() || self.values.contains_key(&at) {
            return;
        }
        if socket.in_out == InOut::In { self.handle_input_socket(&tree, at) } else { self.handle_output(&tree, at) }
    }

    fn should_use_link(&self, tree: &NodeTree, link: &Link) -> bool {
        tree.link_is_used(link) && link.is_valid() && !is_ignored(tree.socket(link.fromsock))
    }

    fn handle_input_socket(&mut self, tree: &NodeTree, at: Sock) {
        let socket = tree.socket(at.socket);
        let node = tree.node(socket.node);
        if socket.is_multi_input() {
            // Only bundles join many links.
            self.not_ported(tree, at);
            return;
        }
        let links = tree.topology().links_of(at.socket).iter().filter_map(|l| tree.link(*l));
        let used = links.filter(|link| self.should_use_link(tree, link)).last().copied();
        let own = if node.is_reroute() || node.is_muted() { Value::Dangling } else { Value::Input(at.tree, at.socket) };
        let Some(link) = used else {
            self.values.insert(at, own);
            return;
        };
        let origin = Sock { context: self.link_source_context(tree, &link, at), socket: link.fromsock, ..at };
        match self.values.get(&origin).cloned() {
            Some(Value::Dangling) => {
                self.values.insert(at, own);
            }
            Some(value) => {
                let value = self.implicit_conversion(&value, tree.socket(link.fromsock).ty, socket.ty);
                self.values.insert(at, value);
            }
            None => self.scheduled.push(origin),
        }
    }

    /// `get_link_source_context`.
    fn link_source_context(&self, tree: &NodeTree, link: &Link, to: Sock) -> ContextId {
        let Some(zones) = tree.zones() else { return ROOT };
        let from_zone = zones.zone_by_socket(tree, link.fromsock);
        let (mut zone, mut context) = (zones.zone_by_socket(tree, to.socket), to.context);
        while let Some(index) = zone.filter(|_| zone != from_zone) {
            context = self.parent_zone_contexts.get(&context).copied().unwrap_or(ROOT);
            zone = zones.parent(index);
        }
        context
    }

    fn not_ported(&mut self, tree: &NodeTree, at: Sock) {
        let node = NodeIn { context: at.context, tree: at.tree, node: tree.socket(at.socket).node };
        let message = format!("not ported: {}", tree.node(node.node).idname);
        log::error!("{message}");
        self.report_error(node, &message, NodeWarningType::Error);
        self.values.insert(at, Value::Fallback);
    }

    fn handle_output(&mut self, tree: &NodeTree, at: Sock) {
        let id = tree.socket(at.socket).node;
        let node = tree.node(id);
        let here = NodeIn { context: at.context, tree: at.tree, node: id };
        if node.is_reroute() {
            match node.inputs.first() {
                Some(&socket) => self.forward_or_schedule(at, Sock { socket, ..at }),
                None => {
                    self.values.insert(at, Value::Dangling);
                }
            }
            return;
        }
        if node.is_muted() {
            match node.internal_links.iter().find(|(_, out)| *out == at.socket) {
                Some(&(input, _)) => self.forward_or_schedule(at, Sock { socket: input, ..at }),
                // No input stands for this output, so its value is ignored.
                None => {
                    self.values.insert(at, Value::Dangling);
                }
            }
            return;
        }
        if node.is_group() {
            self.handle_group(tree, node, here, at);
            return;
        }
        match &*node.idname {
            "NodeGroupInput" => {
                let context = self.context_of(at.context);
                let ContextKind::Group { node: group_node, tree: outer } = context.kind else {
                    self.values.insert(at, Value::Fallback);
                    return;
                };
                // The group node's own input.
                let input = self.tree(outer).node(group_node).inputs.get(tree.socket_index(at.socket)).copied();
                match input {
                    Some(socket) => {
                        self.forward_or_schedule(at, Sock { context: context.parent, tree: outer, socket });
                    }
                    None => {
                        self.values.insert(at, Value::Fallback);
                    }
                }
            }
            "GeometryNodeRepeatOutput" => {
                if self.should_preserve_repeat_zone(tree, at.context, id) {
                    self.handle_preserved_repeat_output(tree, here);
                } else {
                    self.handle_repeat_output(tree, here, at);
                }
            }
            "GeometryNodeRepeatInput" => match self.context_of(at.context).kind {
                ContextKind::Repeat { iteration: PRESERVED_ITERATION, .. } => {
                    self.handle_preserved_repeat_input(tree, here);
                }
                ContextKind::Repeat { output, iteration } => self.handle_repeat_input(tree, at, output, iteration),
                _ => {
                    self.values.insert(at, Value::Fallback);
                }
            },
            "NodeClosureOutput"
            | "NodeClosureInput"
            | "NodeEvaluateClosure"
            | "NodeCombineBundle"
            | "NodeSeparateBundle"
            | "NodeJoinBundle"
            | "GeometryNodeMenuSwitch"
            | "GeometryNodeIndexSwitch"
            | "GeometryNodeSwitch"
            | "FunctionNodeInputMenu"
            | "NodeImplicitConversion"
            | "GeometryNodeWarning"
            | "NodeEnableOutput" => self.not_ported(tree, at),
            _ => self.handle_eval(tree, node, here, at),
        }
    }

    fn handle_group(&mut self, tree: &NodeTree, node: &Node, here: NodeIn, at: Sock) {
        let Some(group) = &node.group else {
            self.values.insert(at, Value::Fallback);
            return;
        };
        if self.context_of(at.context).depth > self.params.nodes_stack_limit {
            self.values.insert(at, Value::Fallback);
            let message = "Nodes stack limit reached (too many levels of nested nodes)";
            self.report_error(here, message, NodeWarningType::Error);
            return;
        }
        // `group_output_node`: the active one, or the first.
        let outputs: Vec<_> = group.nodes_by_type("NodeGroupOutput").collect();
        let is_active = |id: &&NodeId| group.node(**id).flag & blenkernel::node::NODE_DO_OUTPUT != 0;
        let output = outputs.iter().find(is_active).or(outputs.first());
        let input = output.and_then(|o| group.node(*o).inputs.get(tree.socket_index(at.socket)).copied());
        let Some(socket) = input else {
            self.values.insert(at, Value::Fallback);
            return;
        };
        let context = self.context(at.context, ContextKind::Group { node: here.node, tree: at.tree });
        let index = self.tree_index(group);
        self.forward_or_schedule(at, Sock { context, tree: index, socket });
    }

    /// `should_preserve_repeat_zone_node`.
    fn should_preserve_repeat_zone(&self, tree: &NodeTree, outer: ContextId, node: NodeId) -> bool {
        let Some(zone) = tree.zones().and_then(|z| z.zone(z.zone_by_node(node)?)) else { return false };
        let of_zone = tree.node(zone.output_node).storage.as_ref();
        // Zones with other types have to be unrolled.
        let kept = [SOCK_INT, SOCK_FLOAT, SOCK_BOOLEAN, SOCK_RGBA, SOCK_VECTOR];
        self.params.allow_preserving_repeat_zones
            && !self.repeat_zones_to_force_inline.contains(&(outer, zone.output_node))
            && of_zone.is_some_and(|s| s.item_types.iter().all(|t| kept.contains(t)))
    }

    fn handle_repeat_output(&mut self, tree: &NodeTree, here: NodeIn, at: Sock) {
        let Some(zone) = tree.zones().and_then(|z| z.zone(z.zone_by_node(here.node)?)) else {
            self.values.insert(at, Value::Fallback);
            return;
        };
        let inputs = &tree.node(zone.input_node).inputs;
        let index = tree.socket_index(at.socket);
        let Some(&iterations) = inputs.first() else { return };
        let iterations_at = Sock { socket: iterations, ..at };
        let Some(value) = self.values.get(&iterations_at).cloned() else {
            self.scheduled.push(iterations_at);
            return;
        };
        let count = match self.to_primitive(&value, tree.socket(iterations).ty) {
            Some(Primitive::Int(count)) => count,
            _ => {
                self.iterations_error(NodeIn { node: zone.input_node, ..here });
                0
            }
        };
        let origin = if count <= 0 {
            inputs.get(1 + index).map(|&socket| Sock { socket, ..at })
        } else {
            let kind = ContextKind::Repeat { output: here.node, iteration: count - 1 };
            let context = self.context(at.context, kind);
            self.parent_zone_contexts.entry(context).or_insert(at.context);
            tree.node(here.node).inputs.get(index).map(|&socket| Sock { context, socket, ..at })
        };
        match origin {
            Some(origin) => self.forward_or_schedule(at, origin),
            None => {
                self.values.insert(at, Value::Fallback);
            }
        }
    }

    fn iterations_error(&mut self, node: NodeIn) {
        self.report_error(node, "Iterations input has to be a constant value", NodeWarningType::Error);
    }

    fn handle_repeat_input(&mut self, tree: &NodeTree, at: Sock, output: NodeId, iteration: i32) {
        let index = tree.socket_index(at.socket);
        if index == 0 {
            self.values.insert(at, Value::Primitive(Primitive::Int(iteration)));
            return;
        }
        let parent = self.context_of(at.context).parent;
        let origin = if iteration == 0 {
            let inputs = tree.sockets_of(tree.socket(at.socket).node, InOut::In);
            inputs.get(index).map(|&socket| Sock { context: parent, socket, ..at })
        } else {
            let context = self.context(parent, ContextKind::Repeat { output, iteration: iteration - 1 });
            self.parent_zone_contexts.entry(context).or_insert(parent);
            tree.node(output).inputs.get(index - 1).map(|&socket| Sock { context, socket, ..at })
        };
        match origin {
            Some(origin) => self.forward_or_schedule(at, origin),
            None => {
                self.values.insert(at, Value::Fallback);
            }
        }
    }

    fn handle_preserved_repeat_output(&mut self, tree: &NodeTree, here: NodeIn) {
        let Some(zone) = tree.zones().and_then(|z| z.zone(z.zone_by_node(here.node)?)) else { return };
        let kind = ContextKind::Repeat { output: here.node, iteration: PRESERVED_ITERATION };
        let inside = self.context(here.context, kind);
        self.parent_zone_contexts.entry(inside).or_insert(here.context);
        if self.ensure_node_inputs(tree, NodeIn { context: inside, ..here }).has_missing {
            return;
        }
        let copy = self.eval_copy_node(tree, NodeIn { context: inside, ..here }, here.context);
        self.copied_zones.entry(here).or_default().output = Some(copy);
        // The zone's input node has to be there too.
        if let Some(&socket) = tree.node(zone.input_node).outputs.first() {
            self.scheduled.push(Sock { context: inside, tree: here.tree, socket });
        }
    }

    fn handle_preserved_repeat_input(&mut self, tree: &NodeTree, here: NodeIn) {
        let outside = self.context_of(here.context).parent;
        if self.ensure_node_inputs(tree, NodeIn { context: outside, ..here }).has_missing {
            return;
        }
        let copy = self.eval_copy_node(tree, NodeIn { context: outside, ..here }, here.context);
        let output = node_tree_zones::corresponding_output_identifier(tree, here.node);
        if let Some(node) = output.and_then(|o| tree.node_by_identifier(o)) {
            self.copied_zones.entry(NodeIn { context: outside, tree: here.tree, node }).or_default().input = Some(copy);
        }
    }

    /// `handle_output_socket__eval`.
    fn handle_eval(&mut self, tree: &NodeTree, node: &Node, here: NodeIn, at: Sock) {
        let inputs = self.ensure_node_inputs(tree, here);
        if inputs.has_missing {
            return;
        }
        if inputs.all_primitive {
            let used = node.inputs.iter().filter(|s| !is_ignored(tree.socket(**s)));
            let values: Vec<_> = used
                .filter_map(|&socket| {
                    let value = self.values.get(&Sock { socket, ..at })?;
                    Some((&*tree.socket(socket).identifier, self.to_primitive(value, tree.socket(socket).ty)?))
                })
                .collect();
            match fold(tree, node, &values) {
                Folded::Values(results) => {
                    let outputs = node.outputs.iter().filter(|s| !is_ignored(tree.socket(**s)));
                    for (&socket, value) in outputs.zip(results) {
                        self.values.insert(Sock { socket, ..at }, Value::Primitive(value));
                    }
                    // A node with more outputs than it gave values for would be asked for ever.
                    self.values.entry(at).or_insert(Value::Fallback);
                    return;
                }
                Folded::NotPorted => {
                    self.not_ported(tree, at);
                    return;
                }
                Folded::Never => {}
            }
        }
        if is_inliner_evaluation_node(node) {
            self.required_constant_or_backtrack(here, "Node requires constant input values");
            self.values.insert(at, Value::Fallback);
            return;
        }
        if !self.try_short_circuit(tree, node, at) {
            self.eval_copy_node(tree, here, here.context);
        }
    }

    /// `report_required_constant_input_or_backtrack`.
    fn required_constant_or_backtrack(&mut self, node: NodeIn, message: &str) {
        let mut id = node.context;
        while id != ROOT {
            let context = self.context_of(id);
            if let ContextKind::Repeat { output, iteration: PRESERVED_ITERATION } = context.kind {
                self.repeat_zones_to_force_inline.insert((context.parent, output));
                return;
            }
            id = context.parent;
        }
        self.report_error(node, message, NodeWarningType::Error);
    }

    /// `ensure_node_inputs`.
    fn ensure_node_inputs(&mut self, tree: &NodeTree, node: NodeIn) -> Inputs {
        let mut result = Inputs { has_missing: false, all_primitive: true };
        for &id in &tree.node(node.node).inputs {
            let socket = tree.socket(id);
            if is_ignored(socket) {
                continue;
            }
            let at = Sock { context: node.context, tree: node.tree, socket: id };
            match self.values.get(&at) {
                None => {
                    self.scheduled.push(at);
                    result.has_missing = true;
                }
                Some(value) => result.all_primitive &= self.to_primitive(value, socket.ty).is_some(),
            }
        }
        result
    }

    /// `handle_output_socket__eval_copy_node`: the inputs' values are `node.context`'s.
    fn eval_copy_node(&mut self, tree: &NodeTree, node: NodeIn, out_context: ContextId) -> NodeId {
        let copy = self.copy_node(tree, node.node);
        let source = tree.node(node.node);
        for (&from, to) in source.inputs.iter().zip(self.dst.node(copy).inputs.clone()) {
            let at = Sock { context: node.context, tree: node.tree, socket: from };
            if !is_ignored(tree.socket(from))
                && let Some(value) = self.values.get(&at).cloned()
            {
                self.set_input_socket_value(node, to, &value);
            }
        }
        for (&from, to) in source.outputs.iter().zip(self.dst.node(copy).outputs.clone()) {
            if !is_ignored(tree.socket(from)) {
                let at = Sock { context: out_context, tree: node.tree, socket: from };
                self.values.entry(at).or_insert(Value::Linked(to));
            }
        }
        copy
    }

    fn input(&self, tree: &NodeTree, node: &Node, at: Sock, identifier: &str) -> Option<(Value, Option<Primitive>)> {
        let &socket = node.inputs.iter().find(|s| &*tree.socket(**s).identifier == identifier)?;
        let value = self.values.get(&Sock { socket, ..at })?.clone();
        let primitive = self.to_primitive(&value, tree.socket(socket).ty);
        Some((value, primitive))
    }

    /// `try_short_circuit`: where one constant input already tells the result.
    fn try_short_circuit(&mut self, tree: &NodeTree, node: &Node, at: Sock) -> bool {
        let value = |id: &str| self.input(tree, node, at, id);
        let constant = |id: &str| value(id).and_then(|v| v.1);
        let output = |id: &str| node.outputs.iter().copied().find(|s| &*tree.socket(*s).identifier == id);
        let first = node.outputs.first().copied();
        let is_zero = |id: &str| match constant(id) {
            Some(Primitive::Float(v)) => v == 0.0,
            Some(Primitive::Int(v)) => v == 0,
            Some(Primitive::Vector(v)) => v.iter().all(|c| *c == 0.0),
            _ => false,
        };
        let (socket, result) = match (&*node.idname, node.custom1) {
            // `NODE_MATH_MULTIPLY`, `NODE_MATH_DIVIDE`.
            ("ShaderNodeMath", 2 | 3) if is_zero("Value") || is_zero("Value_001") => {
                (first, Value::Primitive(Primitive::Float(0.0)))
            }
            // `NODE_INTEGER_MATH_MULTIPLY`, `NODE_INTEGER_MATH_DIVIDE`.
            ("FunctionNodeIntegerMath", 2 | 3) if is_zero("Value") || is_zero("Value_001") => {
                (first, Value::Primitive(Primitive::Int(0)))
            }
            // `NODE_VECTOR_MATH_MULTIPLY`, `_DIVIDE`, `_CROSS_PRODUCT`.
            ("ShaderNodeVectorMath", 2..=4) if is_zero("Vector") || is_zero("Vector_001") => {
                (output("Vector"), Value::Primitive(Primitive::Vector([0.0; 3])))
            }
            // `NODE_VECTOR_MATH_DOT_PRODUCT`.
            ("ShaderNodeVectorMath", 7) if is_zero("Vector") || is_zero("Vector_001") => {
                (output("Value"), Value::Primitive(Primitive::Float(0.0)))
            }
            // `NODE_VECTOR_MATH_SCALE`.
            ("ShaderNodeVectorMath", 10) if is_zero("Vector") || is_zero("Scale") => {
                (output("Vector"), Value::Primitive(Primitive::Vector([0.0; 3])))
            }
            ("ShaderNodeMixShader", _) => {
                let from = match constant("Fac") {
                    Some(Primitive::Float(0.0)) => "Shader",
                    Some(Primitive::Float(1.0)) => "Shader_001",
                    _ => return false,
                };
                (first, value(from).map_or(Value::Fallback, |v| v.0))
            }
            ("FunctionNodeBooleanMath", operation) => {
                let bool_of = |id: &str| match constant(id) {
                    Some(Primitive::Bool(v)) => Some(v),
                    _ => None,
                };
                let (a, b) = (bool_of("Boolean"), bool_of("Boolean_001"));
                match boolean_short_circuit(operation, a, b) {
                    None => return false,
                    Some(ShortCircuit::Is(v)) => (first, Value::Primitive(Primitive::Bool(v))),
                    Some(ShortCircuit::Input { second, inverted }) => {
                        let id = if second { "Boolean_001" } else { "Boolean" };
                        let value = value(id).map_or(Value::Fallback, |v| v.0);
                        (first, if inverted { self.invert_bool(at, tree, &value) } else { value })
                    }
                }
            }
            _ => return false,
        };
        let Some(socket) = socket else { return false };
        self.values.insert(Sock { socket, ..at }, result);
        // (The original leaves a further output it was asked for without a value.)
        self.values.entry(at).or_insert(Value::Fallback);
        true
    }

    fn invert_bool(&mut self, at: Sock, tree: &NodeTree, value: &Value) -> Value {
        if let Some(Primitive::Bool(v)) = self.to_primitive(value, SOCK_BOOLEAN) {
            return Value::Primitive(Primitive::Bool(!v));
        }
        let node = self.add_node("FunctionNodeBooleanMath", 1200);
        // `NODE_BOOLEAN_MATH_NOT`.
        self.dst.with_node(node, |n| n.custom1 = 2);
        let original = NodeIn { context: at.context, tree: at.tree, node: tree.socket(at.socket).node };
        let (input, output) = (self.dst.node(node).inputs.first().copied(), self.dst.node(node).outputs.first());
        let output = output.copied();
        if let Some(input) = input {
            self.set_input_socket_value(original, input, value);
        }
        output.map_or(Value::Fallback, Value::Linked)
    }

    /// `to_primitive`: the value where it is a constant.
    fn to_primitive(&self, value: &Value, ty: i16) -> Option<Primitive> {
        match value {
            Value::Primitive(primitive) => Some(primitive.clone()),
            Value::Fallback => Primitive::zero(ty),
            Value::Input(tree, socket) => {
                let socket = self.trees.get(*tree as usize)?.socket(*socket);
                if !socket.default_is_value {
                    return None;
                }
                Some(match &socket.value {
                    Default_::Float(v) => Primitive::Float(*v),
                    Default_::Int(v) => Primitive::Int(*v),
                    Default_::Bool(v) => Primitive::Bool(*v),
                    Default_::Vector { value: [x, y, z, _], .. } => Primitive::Vector([*x, *y, *z]),
                    Default_::Rgba(v) => Primitive::Color(*v),
                    Default_::Menu(v) => Primitive::Menu(*v),
                    Default_::String(v) => Primitive::String(v.clone()),
                    Default_::None | Default_::Rotation(_) => return None,
                })
            }
            Value::Dangling | Value::Linked(_) => None,
        }
    }

    /// `handle_implicit_conversion`.
    fn implicit_conversion(&mut self, value: &Value, from: i16, to: i16) -> Value {
        if from == to {
            return value.clone();
        }
        match value {
            Value::Linked(_) => {
                return match (to, from) {
                    (SOCK_BOOLEAN, SOCK_FLOAT | SOCK_INT | SOCK_RGBA) => self.insert_float_to_bool(value),
                    (SOCK_BOOLEAN, SOCK_VECTOR) => self.insert_vector_to_bool(value),
                    _ => value.clone(),
                };
            }
            Value::Dangling => return Value::Dangling,
            _ => {}
        }
        let Some(primitive) = self.to_primitive(value, from) else { return Value::Fallback };
        if to == SOCK_SHADER {
            // A colour made into a shader comes from a node.
            let Some(Primitive::Color([r, g, b, _])) = primitive.converted(SOCK_RGBA) else { return Value::Fallback };
            return self.add_color_node([r, g, b]);
        }
        primitive.converted(to).map_or(Value::Fallback, Value::Primitive)
    }

    fn add_color_node(&mut self, [r, g, b]: [f32; 3]) -> Value {
        let node = self.add_node("ShaderNodeRGB", 101);
        self.with_output(node, Default_::Rgba([r, g, b, 1.0]))
    }

    /// Sets the value of a node's first output and links it.
    fn with_output(&mut self, node: NodeId, value: Default_) -> Value {
        let Some(output) = self.dst.node(node).outputs.first().copied() else { return Value::Fallback };
        self.dst.with_socket(output, |s| s.value = value);
        Value::Linked(output)
    }

    /// `insert_float_to_bool_conversion`.
    fn insert_float_to_bool(&mut self, value: &Value) -> Value {
        let node = self.add_node("ShaderNodeMath", 115);
        // `NODE_MATH_GREATER_THAN`.
        self.dst.with_node(node, |n| n.custom1 = 16);
        let (inputs, output) = (self.dst.node(node).inputs.clone(), self.dst.node(node).outputs.first().copied());
        if let [value_in, threshold_in, ..] = inputs.as_slice() {
            self.set_input_socket_value(NodeIn { context: ROOT, tree: 0, node: NodeId(u32::MAX) }, *value_in, value);
            self.dst.with_socket(*threshold_in, |s| s.value = Default_::Float(0.0));
        }
        output.map_or(Value::Fallback, Value::Linked)
    }

    /// `insert_vector_to_bool_conversion`.
    fn insert_vector_to_bool(&mut self, value: &Value) -> Value {
        let node = self.add_node("ShaderNodeVectorMath", 116);
        // `NODE_VECTOR_MATH_LENGTH`, and its update of the sockets.
        self.dst.with_node(node, |n| n.custom1 = 9);
        crate::shader::nodes::update_vector_math(&mut self.dst, node);
        let input = self.dst.node(node).inputs.first().copied();
        let Some(length) = self.dst.find_socket(node, InOut::Out, "Value") else { return Value::Fallback };
        if let Some(input) = input {
            self.set_input_socket_value(NodeIn { context: ROOT, tree: 0, node: NodeId(u32::MAX) }, input, value);
        }
        self.insert_float_to_bool(&Value::Linked(length))
    }

    /// `set_input_socket_value`.
    fn set_input_socket_value(&mut self, original: NodeIn, to: SocketId, value: &Value) {
        let socket = self.dst.socket(to);
        let (ty, hides_value) = (socket.ty, socket.flag & SOCK_HIDE_VALUE != 0);
        if hides_value
            && let Value::Input(tree, from) = value
            && self.tree(*tree).socket(*from).flag & SOCK_HIDE_VALUE != 0
        {
            // Neither shows a value.
            return;
        }
        if let Some(primitive) = self.to_primitive(value, ty) {
            // A socket that hides its value gets it from a node.
            let from = if hides_value { self.primitive_to_output(&primitive) } else { None };
            match from {
                Some(from) if shader_validate_link(self.dst.socket(from).ty, ty) => {
                    self.dst.add_link(from, to);
                }
                Some(_) => {}
                None => self.set_primitive_on_socket(to, &primitive),
            }
            return;
        }
        if !self.params.allow_preserving_repeat_zones {
            let node = self.dst.node(self.dst.socket(to).node);
            if node.is_type("GeometryNodeRepeatInput") && node.inputs.first() == Some(&to) {
                self.iterations_error(original);
                self.set_primitive_on_socket(to, &Primitive::Int(0));
                return;
            }
        }
        if let Value::Linked(from) = value
            && shader_validate_link(self.dst.socket(*from).ty, ty)
        {
            self.dst.add_link(*from, to);
        }
    }

    /// `try_primitive_value_to_output_socket`.
    fn primitive_to_output(&mut self, value: &Primitive) -> Option<SocketId> {
        let result = match value {
            Primitive::Float(v) => {
                let node = self.add_node("ShaderNodeValue", 102);
                self.with_output(node, Default_::Float(*v))
            }
            Primitive::Int(v) => {
                let node = self.add_node("FunctionNodeInputInt", 1220);
                self.dst.with_node(node, |n| n.set_storage(&dna::NodeInputInt { integer: *v }));
                self.dst.node(node).outputs.first().copied().map_or(Value::Fallback, Value::Linked)
            }
            Primitive::Bool(v) => {
                let node = self.add_node("FunctionNodeInputBool", 1219);
                let mut storage: dna::NodeInputBool = bytemuck::Zeroable::zeroed();
                storage.boolean = u8::from(*v);
                self.dst.with_node(node, |n| n.set_storage(&storage));
                self.dst.node(node).outputs.first().copied().map_or(Value::Fallback, Value::Linked)
            }
            Primitive::Vector([x, y, z]) => {
                let node = self.add_node("FunctionNodeInputVector", 1207);
                let mut storage: dna::NodeInputVector = bytemuck::Zeroable::zeroed();
                for (to, from) in storage.vector.iter_mut().zip([x, y, z]) {
                    *to = *from;
                }
                storage.dimensions = 3;
                self.dst.with_node(node, |n| n.set_storage(&storage));
                self.dst.node(node).outputs.first().copied().map_or(Value::Fallback, Value::Linked)
            }
            Primitive::Color([r, g, b, _]) => self.add_color_node([*r, *g, *b]),
            Primitive::String(_) | Primitive::Menu(_) => return None,
        };
        if let Value::Linked(socket) = result { Some(socket) } else { None }
    }

    /// `set_primitive_value_on_socket`.
    fn set_primitive_on_socket(&mut self, to: SocketId, value: &Primitive) {
        self.dst.with_socket(to, |socket| match (&mut socket.value, value) {
            (Default_::Float(to), Primitive::Float(v)) => *to = *v,
            (Default_::Int(to), Primitive::Int(v)) => *to = *v,
            (Default_::Bool(to), Primitive::Bool(v)) => *to = *v,
            (Default_::Vector { value: to, .. }, Primitive::Vector(v)) => {
                to.iter_mut().zip(v).for_each(|(to, v)| *to = *v);
            }
            (Default_::Rgba(to), Primitive::Color(v)) => *to = *v,
            (Default_::Menu(to), Primitive::Menu(v)) => *to = *v,
            (Default_::String(to), Primitive::String(v)) => *to = v.clone(),
            (_, value) => log::error!("a socket of type {} can't take {value:?}", socket.ty),
        });
    }

    /// `forward_value_or_schedule`.
    fn forward_or_schedule(&mut self, at: Sock, origin: Sock) {
        let Some(value) = self.values.get(&origin).cloned() else {
            self.scheduled.push(origin);
            return;
        };
        let types = [origin, at].map(|s| self.trees.get(s.tree as usize).map_or(0, |t| t.socket(s.socket).ty));
        let value = self.implicit_conversion(&value, types[0], types[1]);
        self.values.insert(at, value);
    }
}

/// `is_inliner_evaluation_node`: nodes no engine has, which must be worked out here.
fn is_inliner_evaluation_node(node: &Node) -> bool {
    matches!(
        &*node.idname,
        "FunctionNodeFindInString"
            | "FunctionNodeFormatString"
            | "FunctionNodeInputSpecialCharacters"
            | "FunctionNodeInputString"
            | "FunctionNodeMatchString"
            | "FunctionNodeReplaceString"
            | "FunctionNodeReverseString"
            | "FunctionNodeSetStringCase"
            | "FunctionNodeSliceString"
            | "FunctionNodeStringLength"
            | "FunctionNodeStringToValue"
            | "FunctionNodeTrimString"
            | "FunctionNodeValueToString"
    )
}

enum ShortCircuit {
    Is(bool),
    Input { second: bool, inverted: bool },
}

/// `try_short_circuit__boolean_math`: AND, OR, NAND, NOR, IMPLY and NIMPLY of `NodeBooleanMathOperation`.
fn boolean_short_circuit(operation: i16, a: Option<bool>, b: Option<bool>) -> Option<ShortCircuit> {
    // For each operation: the value of a that decides, that of b, the result then, and whether the
    // other input is inverted when a, or b, does not decide.
    let (decides_a, decides_b, result, invert_b, invert_a) = match operation {
        0 => (false, false, false, false, false),
        1 => (true, true, true, false, false),
        3 => (false, false, true, true, true),
        4 => (true, true, false, true, true),
        7 => (false, true, true, false, true),
        8 => (false, true, false, true, false),
        _ => return None,
    };
    if a == Some(decides_a) || b == Some(decides_b) {
        return Some(ShortCircuit::Is(result));
    }
    if a.is_some() {
        return Some(ShortCircuit::Input { second: true, inverted: invert_b });
    }
    b.map(|_| ShortCircuit::Input { second: false, inverted: invert_a })
}

/// `inline_shader_node_tree`: the new tree; an empty one for a tree whose links go round.
pub fn inline_shader_node_tree(source: &Arc<NodeTree>, params: &mut InlineShaderNodeTreeParams) -> NodeTree {
    let mut dst = NodeTree::default();
    dst.name = format!("{} Inlined", source.name);
    let mut inliner = Inliner {
        trees: vec![Arc::clone(source)],
        dst,
        params,
        contexts: vec![Context { parent: ROOT, kind: ContextKind::Root, depth: 0 }],
        context_ids: FxHashMap::default(),
        parent_zone_contexts: FxHashMap::default(),
        values: FxHashMap::default(),
        copied_zones: FxHashMap::default(),
        scheduled: Vec::new(),
        counter: 0,
        repeat_zones_to_force_inline: FxHashSet::default(),
    };
    if !inliner.do_inline() {
        return NodeTree::default();
    }
    let mut tree = inliner.dst;
    // `NTREE_IS_GPU_SHADER_INTERNAL`: in such a tree the declarations have these inputs too.
    for id in tree.node_ids() {
        for socket in tree.sockets_of(id, InOut::In).to_vec() {
            if matches!(&*tree.socket(socket).identifier, "Weight" | "LightIndex") {
                tree.with_socket(socket, |s| s.flag &= !blenkernel::node::SOCK_UNAVAIL);
            }
        }
    }
    for id in tree.link_ids() {
        tree.with_link(id, |l| l.flag |= blenkernel::node::NODE_LINK_VALID);
        if let Some(to) = tree.link(id).map(|l| l.tosock) {
            tree.with_socket(to, |s| s.link = Some(id));
        }
    }
    tree
}

/// The zones of a tree, for callers that only have this crate.
#[must_use]
pub fn zones_of(tree: &NodeTree) -> Option<&NodeTreeZones> {
    tree.zones()
}
