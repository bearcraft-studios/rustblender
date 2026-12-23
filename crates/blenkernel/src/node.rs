// SPDX-FileCopyrightText: 2005 Blender Authors. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/node.cc, BKE_node.hh and BKE_node_runtime.hh
// (v5.3.1): the tree as code that evaluates it works with it.

//! Node trees to work on: a copy of a tree's nodes, sockets and links in lists, made from its DNA
//! by [`NodeTree::read`]. Nodes, sockets and links are named by their number, which never changes;
//! one that is taken out leaves a hole. The original only ever adds to the end of its lists, so
//! the numbers are the lists' order too.
//!
//! What follows from the links (`ensure_topology_cache`) is in `node_runtime`, zones are in
//! `node_tree_zones`, and what an update of the tree does is in `node_tree_update`.

use crate::id_read::IdReader;
use crate::node_runtime::Topology;
use crate::node_tree_zones::{self, NodeTreeZones};
use dna::{DnaStruct, Ptr, str_of};
use std::sync::{Arc, LazyLock, OnceLock};

pub const SOCK_CUSTOM: i16 = -1;
pub const SOCK_FLOAT: i16 = 0;
pub const SOCK_VECTOR: i16 = 1;
pub const SOCK_RGBA: i16 = 2;
pub const SOCK_SHADER: i16 = 3;
pub const SOCK_BOOLEAN: i16 = 4;
pub const SOCK_INT: i16 = 6;
pub const SOCK_STRING: i16 = 7;
pub const SOCK_ROTATION: i16 = 14;
pub const SOCK_MENU: i16 = 15;
pub const SOCK_BUNDLE: i16 = 17;
pub const SOCK_CLOSURE: i16 = 18;

pub const SOCK_UNAVAIL: i16 = 1 << 3;
pub const SOCK_HIDE_VALUE: i16 = 1 << 7;
pub const SOCK_MULTI_INPUT: i16 = 1 << 11;

pub const NODE_ACTIVE: i32 = 1 << 4;
pub const NODE_DO_OUTPUT: i32 = 1 << 6;
pub const NODE_MUTED: i32 = 1 << 9;

pub const NODE_LINK_VALID: i32 = 1 << 1;
pub const NODE_LINK_MUTED: i32 = 1 << 4;

/// A node's number in its tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct NodeId(pub u32);
/// A socket's number in its tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SocketId(pub u32);
/// A link's number in its tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct LinkId(pub u32);

/// `eNodeSocketInOut`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum InOut {
    #[default]
    In,
    Out,
}

/// A socket's `default_value` (`bNodeSocketValueFloat` and the others).
#[derive(Clone, Debug, PartialEq, Default)]
pub enum SocketValue {
    /// Shaders and the types whose values nothing here reads.
    #[default]
    None,
    Float(f32),
    Int(i32),
    Bool(bool),
    Vector {
        value: [f32; 4],
        dimensions: i32,
    },
    Rgba([f32; 4]),
    /// Euler angles.
    Rotation([f32; 3]),
    Menu(i32),
    String(Arc<str>),
}

/// `bNodeSocket` with its runtime data.
#[derive(Clone, Debug, Default)]
pub struct Socket {
    pub identifier: Arc<str>,
    pub name: Arc<str>,
    pub idname: Arc<str>,
    pub ty: i16,
    pub flag: i16,
    pub in_out: InOut,
    /// `owner_node`.
    pub node: NodeId,
    pub value: SocketValue,
    /// The declaration's `default_input_type` is `NODE_DEFAULT_INPUT_VALUE`: unlinked, it is its
    /// own value (not the texture coordinate or another field).
    pub default_is_value: bool,
    /// `link`: the link into an input.
    pub link: Option<LinkId>,
    /// `internal_link_input`: what an output of a muted node passes on.
    pub internal_link_input: Option<SocketId>,
    pub stack_index: i32,
}

impl Socket {
    #[must_use]
    pub fn is_available(&self) -> bool {
        self.flag & SOCK_UNAVAIL == 0
    }

    #[must_use]
    pub fn is_multi_input(&self) -> bool {
        self.flag & SOCK_MULTI_INPUT != 0
    }
}

/// `bNodeLink`.
#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub fromnode: NodeId,
    pub fromsock: SocketId,
    pub tonode: NodeId,
    pub tosock: SocketId,
    pub flag: i32,
    pub multi_input_sort_id: i32,
}

impl Link {
    #[must_use]
    pub fn is_muted(&self) -> bool {
        self.flag & NODE_LINK_MUTED != 0
    }

    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.flag & NODE_LINK_VALID != 0
    }
}

/// A node's `storage`: a DNA struct's bytes, and the arrays it points at that a node reads.
#[derive(Clone, Default)]
pub struct Storage {
    /// The struct's place in the SDNA.
    pub sdna_index: usize,
    pub bytes: Arc<[u8]>,
    /// The points of a `CurveMapping`'s four curves.
    pub curves: Option<Arc<[Vec<dna::CurveMapPoint>; 4]>>,
    /// The socket types of the items of a zone's output node or a like list.
    pub item_types: Arc<[i16]>,
    /// The identifiers and data types of the attributes a Raycast node reads.
    pub raycast_items: Arc<[(i32, i32)]>,
}

impl std::fmt::Debug for Storage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Storage")
            .field("sdna_index", &self.sdna_index)
            .field("bytes", &self.bytes)
            .finish_non_exhaustive()
    }
}

impl Storage {
    pub fn new<T: DnaStruct>(value: &T) -> Self {
        Self { sdna_index: T::SDNA_INDEX, bytes: bytemuck::bytes_of(value).into(), ..Default::default() }
    }

    #[must_use]
    pub fn get<T: DnaStruct>(&self) -> Option<T> {
        if self.sdna_index != T::SDNA_INDEX {
            return None;
        }
        bytemuck::try_pod_read_unaligned(&self.bytes).ok()
    }
}

/// `bNode` with its runtime data.
#[derive(Clone, Debug, Default)]
pub struct Node {
    pub name: Arc<str>,
    pub idname: Arc<str>,
    pub type_legacy: i32,
    pub identifier: i32,
    pub flag: i32,
    pub custom1: i16,
    pub custom2: i16,
    pub custom3: f32,
    pub custom4: f32,
    pub warning_propagation: i8,
    pub storage: Option<Storage>,
    /// `id`, where it was when the tree was read.
    pub id: Ptr,
    /// The group tree of a group node.
    pub group: Option<Arc<NodeTree>>,
    pub inputs: Vec<SocketId>,
    pub outputs: Vec<SocketId>,
    pub internal_links: Vec<(SocketId, SocketId)>,
    pub tmp_flag: i16,
    pub iter_flag: u8,
    pub need_exec: bool,
}

impl Node {
    #[must_use]
    pub fn is_muted(&self) -> bool {
        self.flag & NODE_MUTED != 0
    }

    #[must_use]
    pub fn is_type(&self, idname: &str) -> bool {
        &*self.idname == idname
    }

    #[must_use]
    pub fn is_reroute(&self) -> bool {
        self.is_type("NodeReroute")
    }

    /// `is_group`: the group nodes of the four kinds of tree.
    #[must_use]
    pub fn is_group(&self) -> bool {
        matches!(&*self.idname, "ShaderNodeGroup" | "GeometryNodeGroup" | "CompositorNodeGroup" | "TextureNodeGroup")
            || self.idname.ends_with("NodeCustomGroup")
    }

    /// The storage as the struct the node's type has, zeros where it has none.
    #[must_use]
    pub fn storage<T: DnaStruct>(&self) -> T {
        self.storage.as_ref().and_then(Storage::get).unwrap_or_else(T::zeroed)
    }

    pub fn set_storage<T: DnaStruct>(&mut self, value: &T) {
        match &mut self.storage {
            Some(storage) if storage.sdna_index == T::SDNA_INDEX => storage.bytes = bytemuck::bytes_of(value).into(),
            other => *other = Some(Storage::new(value)),
        }
    }
}

static NO_NODE: LazyLock<Node> = LazyLock::new(Node::default);
static NO_SOCKET: LazyLock<Socket> = LazyLock::new(Socket::default);

/// `bNodeTree` with its runtime data.
#[derive(Clone, Debug, Default)]
pub struct NodeTree {
    pub name: String,
    nodes: Vec<Option<Node>>,
    sockets: Vec<Socket>,
    links: Vec<Option<Link>>,
    topology: OnceLock<Topology>,
    zones: OnceLock<Option<NodeTreeZones>>,
}

/// What a new node is made of: its type's declared sockets and storage.
#[derive(Clone, Debug, Default)]
pub struct NodeTemplate {
    pub node: Node,
    pub inputs: Vec<Socket>,
    pub outputs: Vec<Socket>,
}

fn next_id(len: usize) -> u32 {
    u32::try_from(len).unwrap_or(u32::MAX)
}

impl NodeTree {
    /// The node; one of no type where there is none by that number.
    #[must_use]
    pub fn node(&self, id: NodeId) -> &Node {
        self.nodes.get(id.0 as usize).and_then(Option::as_ref).unwrap_or(&NO_NODE)
    }

    /// The socket; one of no name where there is none by that number.
    #[must_use]
    pub fn socket(&self, id: SocketId) -> &Socket {
        self.sockets.get(id.0 as usize).unwrap_or(&NO_SOCKET)
    }

    #[must_use]
    pub fn link(&self, id: LinkId) -> Option<&Link> {
        self.links.get(id.0 as usize)?.as_ref()
    }

    /// Changes a node. What the links say stays as it is, so its type and sockets must too.
    pub fn with_node<R>(&mut self, id: NodeId, f: impl FnOnce(&mut Node) -> R) -> Option<R> {
        self.nodes.get_mut(id.0 as usize)?.as_mut().map(f)
    }

    pub fn with_socket<R>(&mut self, id: SocketId, f: impl FnOnce(&mut Socket) -> R) -> Option<R> {
        self.sockets.get_mut(id.0 as usize).map(f)
    }

    pub fn with_link<R>(&mut self, id: LinkId, f: impl FnOnce(&mut Link) -> R) -> Option<R> {
        self.links.get_mut(id.0 as usize)?.as_mut().map(f)
    }

    /// The nodes in the tree's order.
    pub fn nodes(&self) -> impl DoubleEndedIterator<Item = (NodeId, &Node)> {
        self.nodes.iter().enumerate().filter_map(|(i, node)| Some((NodeId(next_id(i)), node.as_ref()?)))
    }

    #[must_use]
    pub fn node_ids(&self) -> Vec<NodeId> {
        self.nodes().map(|(id, _)| id).collect()
    }

    /// `nodes_by_type`.
    pub fn nodes_by_type<'a>(&'a self, idname: &'a str) -> impl Iterator<Item = NodeId> + 'a {
        self.nodes().filter(move |(_, node)| node.is_type(idname)).map(|(id, _)| id)
    }

    /// `node_by_id`: the node with this lasting identifier.
    #[must_use]
    pub fn node_by_identifier(&self, identifier: i32) -> Option<NodeId> {
        self.topology().node_by_identifier.get(&identifier).copied()
    }

    pub fn links(&self) -> impl DoubleEndedIterator<Item = (LinkId, &Link)> {
        self.links.iter().enumerate().filter_map(|(i, link)| Some((LinkId(next_id(i)), link.as_ref()?)))
    }

    #[must_use]
    pub fn link_ids(&self) -> Vec<LinkId> {
        self.links().map(|(id, _)| id).collect()
    }

    /// One past the greatest numbers in use, for lists by number.
    #[must_use]
    pub fn places(&self) -> (usize, usize) {
        (self.nodes.len(), self.sockets.len())
    }

    /// A node's sockets of one side.
    #[must_use]
    pub fn sockets_of(&self, node: NodeId, in_out: InOut) -> &[SocketId] {
        let node = self.node(node);
        if in_out == InOut::In { &node.inputs } else { &node.outputs }
    }

    /// `node_find_socket`: the socket with this identifier.
    #[must_use]
    pub fn find_socket(&self, node: NodeId, in_out: InOut, identifier: &str) -> Option<SocketId> {
        self.sockets_of(node, in_out).iter().copied().find(|s| &*self.socket(*s).identifier == identifier)
    }

    /// The socket's place among its node's of the same side.
    #[must_use]
    pub fn socket_index(&self, id: SocketId) -> usize {
        let socket = self.socket(id);
        self.sockets_of(socket.node, socket.in_out).iter().position(|s| *s == id).unwrap_or(usize::MAX)
    }

    /// `bNodeLink::is_available`.
    #[must_use]
    pub fn link_is_available(&self, link: &Link) -> bool {
        self.socket(link.fromsock).is_available() && self.socket(link.tosock).is_available()
    }

    /// `bNodeLink::is_used`.
    #[must_use]
    pub fn link_is_used(&self, link: &Link) -> bool {
        !link.is_muted() && self.link_is_available(link)
    }

    /// `ensure_topology_cache`.
    pub fn topology(&self) -> &Topology {
        self.topology.get_or_init(|| Topology::new(self))
    }

    /// `zones()`: none when the zones are not valid.
    pub fn zones(&self) -> Option<&NodeTreeZones> {
        self.zones.get_or_init(|| node_tree_zones::discover_tree_zones(self)).as_ref()
    }

    fn changed(&mut self) {
        self.topology = OnceLock::new();
        self.zones = OnceLock::new();
    }

    /// Adds a node with new sockets.
    pub fn add_node(&mut self, template: &NodeTemplate) -> NodeId {
        let id = NodeId(next_id(self.nodes.len()));
        self.nodes.push(Some(Node { inputs: Vec::new(), outputs: Vec::new(), ..template.node.clone() }));
        for (in_out, sockets) in [(InOut::In, &template.inputs), (InOut::Out, &template.outputs)] {
            for socket in sockets {
                self.add_socket(id, in_out, socket.clone());
            }
        }
        self.changed();
        id
    }

    /// Adds a socket after the node's others of its side.
    pub fn add_socket(&mut self, node: NodeId, in_out: InOut, socket: Socket) -> SocketId {
        let id = SocketId(next_id(self.sockets.len()));
        self.sockets.push(Socket { node, in_out, link: None, internal_link_input: None, ..socket });
        self.with_node(node, |n| if in_out == InOut::In { n.inputs.push(id) } else { n.outputs.push(id) });
        self.changed();
        id
    }

    /// `node_copy_with_mapping`: a copy of `from`'s node here. Its sockets have the places of those
    /// they are copies of.
    pub fn copy_node(&mut self, from: &NodeTree, node: NodeId) -> NodeId {
        let sockets = |ids: &[SocketId]| ids.iter().map(|s| from.socket(*s).clone()).collect();
        let source = from.node(node);
        self.add_node(&NodeTemplate {
            node: Node { internal_links: Vec::new(), ..source.clone() },
            inputs: sockets(&source.inputs),
            outputs: sockets(&source.outputs),
        })
    }

    /// `node_add_link`; none when both sockets are on the same side.
    pub fn add_link(&mut self, a: SocketId, b: SocketId) -> Option<LinkId> {
        let (from, to) = match (self.socket(a).in_out, self.socket(b).in_out) {
            (InOut::Out, InOut::In) => (a, b),
            (InOut::In, InOut::Out) => (b, a),
            _ => return None,
        };
        // `node_count_links(&ntree, link->tosock) - 1`, before this one is there.
        let sort_id =
            if self.socket(to).is_multi_input() { self.links().filter(|(_, l)| l.tosock == to).count() } else { 0 };
        let id = LinkId(next_id(self.links.len()));
        self.links.push(Some(Link {
            fromnode: self.socket(from).node,
            fromsock: from,
            tonode: self.socket(to).node,
            tosock: to,
            flag: 0,
            multi_input_sort_id: i32::try_from(sort_id).unwrap_or(0),
        }));
        self.changed();
        Some(id)
    }

    /// `node_remove_link`.
    pub fn remove_link(&mut self, id: LinkId) {
        if let Some(link) = self.links.get_mut(id.0 as usize).and_then(Option::take) {
            self.with_socket(link.tosock, |s| s.link = None);
            self.changed();
        }
    }

    /// `node_unlink_node` and `node_free_node` of many nodes at once.
    pub fn remove_nodes(&mut self, gone: impl Fn(NodeId) -> bool) {
        for id in self.link_ids() {
            if self.link(id).is_some_and(|l| gone(l.fromnode) || gone(l.tonode)) {
                self.remove_link(id);
            }
        }
        for (i, node) in self.nodes.iter_mut().enumerate() {
            if gone(NodeId(next_id(i))) {
                *node = None;
            }
        }
        self.changed();
    }

    /// `node_chain_iterator_backwards`: `callback(from, to)` for every link that leads to a node,
    /// from the node on backwards; where it answers false, that input's node is not gone into.
    pub fn chain_iterator_backwards(
        &mut self,
        start: NodeId,
        recursion_lvl: u32,
        mut callback: impl FnMut(&mut Self, NodeId, NodeId) -> bool,
    ) {
        let mask = 1u8 << recursion_lvl;
        for node in self.nodes.iter_mut().flatten() {
            node.iter_flag &= !mask;
        }
        let (mut stack, mut zone_stack) = (vec![start], Vec::new());
        while let Some(id) = stack.pop().or_else(|| zone_stack.pop()) {
            for socket in self.node(id).inputs.clone() {
                let Some(link) = self.socket(socket).link.and_then(|l| self.link(l)).copied() else { continue };
                if !link.is_valid() || self.node(link.fromnode).iter_flag & mask != 0 {
                    continue;
                }
                self.with_node(link.fromnode, |n| n.iter_flag |= mask);
                if !callback(self, link.fromnode, link.tonode) {
                    break;
                }
                stack.push(link.fromnode);
            }
            if let Some(input) = node_tree_zones::corresponding_input(self, id)
                && callback(self, input, id)
            {
                zone_stack.push(input);
            }
        }
    }

    /// `node_tree_set_output`: one active output of each type (`is_output` tells the output nodes
    /// by their class).
    pub fn set_output(&mut self, is_output: impl Fn(&Node) -> bool) {
        let ids = self.node_ids();
        for &id in &ids {
            let (type_legacy, output) = (self.node(id).type_legacy, is_output(self.node(id)));
            if !output && !self.node(id).is_type("NodeGroupOutput") {
                continue;
            }
            let mut found = false;
            for &other in &ids {
                let node = self.node(other);
                if node.type_legacy == type_legacy && node.flag & NODE_DO_OUTPUT != 0 {
                    if found {
                        self.with_node(other, |n| n.flag &= !NODE_DO_OUTPUT);
                    }
                    found = true;
                }
            }
            if !found {
                self.with_node(id, |n| n.flag |= NODE_DO_OUTPUT);
            }
        }
    }

    /// The tree of `tree`'s DNA. `group` gives the tree of a group node's `id`.
    pub fn read(
        reader: &IdReader<'_>,
        tree: &dna::bNodeTree,
        group: &mut dyn FnMut(Ptr) -> Option<Arc<NodeTree>>,
    ) -> Self {
        let mut out = Self { name: str_of(tree.id.name.get(2..).unwrap_or(&[])).into_owned(), ..Default::default() };
        let mut nodes = std::collections::HashMap::new();
        let mut sockets = std::collections::HashMap::new();
        for (ptr, node) in reader.list::<dna::bNode>(tree.nodes) {
            let idname: Arc<str> = str_of(&node.idname).into();
            let mut template = NodeTemplate {
                node: Node {
                    name: str_of(&node.name).into(),
                    type_legacy: i32::from(node.type_legacy),
                    identifier: node.identifier,
                    flag: node.flag,
                    custom1: node.custom1,
                    custom2: node.custom2,
                    custom3: node.custom3,
                    custom4: node.custom4,
                    warning_propagation: node.warning_propagation,
                    storage: read_storage(reader, &idname, node.storage),
                    id: node.id,
                    ..Default::default()
                },
                ..Default::default()
            };
            template.node.idname = idname;
            if template.node.is_group() && !node.id.is_null() {
                template.node.group = group(node.id);
            }
            let id = out.add_node(&template);
            nodes.insert(ptr, id);
            for (in_out, list) in [(InOut::In, node.inputs), (InOut::Out, node.outputs)] {
                for (ptr, socket) in reader.list::<dna::bNodeSocket>(list) {
                    let socket = read_socket(reader, out.node(id), in_out, &socket);
                    sockets.insert(ptr, out.add_socket(id, in_out, socket));
                }
            }
        }
        for (_, link) in reader.list::<dna::bNodeLink>(tree.links) {
            let (Some(&from), Some(&to)) = (sockets.get(&link.fromsock), sockets.get(&link.tosock)) else { continue };
            out.links.push(Some(Link {
                fromnode: nodes.get(&link.fromnode).copied().unwrap_or(out.socket(from).node),
                fromsock: from,
                tonode: nodes.get(&link.tonode).copied().unwrap_or(out.socket(to).node),
                tosock: to,
                flag: link.flag,
                multi_input_sort_id: link.multi_input_sort_id,
            }));
        }
        out.changed();
        crate::node_tree_update::update_internal_links(&mut out);
        out
    }
}

/// Whether an unlinked input is its own value. The shader nodes whose declaration says otherwise
/// (`default_input_type`): the textures' coordinates and Random Value's ID.
fn default_is_value(node: &Node, in_out: InOut, identifier: &str) -> bool {
    let texture = matches!(
        &*node.idname,
        "ShaderNodeTexBrick"
            | "ShaderNodeTexChecker"
            | "ShaderNodeTexGabor"
            | "ShaderNodeTexGradient"
            | "ShaderNodeTexImage"
            | "ShaderNodeTexMagic"
            | "ShaderNodeTexNoise"
            | "ShaderNodeTexVoronoi"
            | "ShaderNodeTexWave"
            | "ShaderNodeTexWhiteNoise"
    );
    let field = (texture && identifier == "Vector") || (node.is_type("FunctionNodeRandomValue") && identifier == "ID");
    in_out == InOut::Out || !field
}

fn read_socket(reader: &IdReader<'_>, node: &Node, in_out: InOut, socket: &dna::bNodeSocket) -> Socket {
    fn bytes<T: DnaStruct>(reader: &IdReader<'_>, at: Ptr) -> Vec<u8> {
        reader.one::<T>(at).map_or_else(Vec::new, |v| bytemuck::bytes_of(&v).to_vec())
    }
    let at = socket.default_value;
    let value = match socket.r#type {
        SOCK_FLOAT => bytes::<dna::bNodeSocketValueFloat>(reader, at),
        SOCK_INT => bytes::<dna::bNodeSocketValueInt>(reader, at),
        SOCK_BOOLEAN => bytes::<dna::bNodeSocketValueBoolean>(reader, at),
        SOCK_VECTOR => bytes::<dna::bNodeSocketValueVector>(reader, at),
        SOCK_RGBA => bytes::<dna::bNodeSocketValueRGBA>(reader, at),
        SOCK_ROTATION => bytes::<dna::bNodeSocketValueRotation>(reader, at),
        SOCK_MENU => bytes::<dna::bNodeSocketValueMenu>(reader, at),
        SOCK_STRING => bytes::<dna::bNodeSocketValueString>(reader, at),
        _ => Vec::new(),
    };
    Socket::of_dna(node, in_out, socket, &value)
}

impl Socket {
    /// The socket of this DNA, whose value's struct has these bytes.
    fn of_dna(node: &Node, in_out: InOut, socket: &dna::bNodeSocket, value: &[u8]) -> Self {
        fn get<T: DnaStruct>(bytes: &[u8]) -> Option<T> {
            bytemuck::try_pod_read_unaligned(bytes).ok()
        }
        let value = match socket.r#type {
            SOCK_FLOAT => get::<dna::bNodeSocketValueFloat>(value).map(|v| SocketValue::Float(v.value)),
            SOCK_INT => get::<dna::bNodeSocketValueInt>(value).map(|v| SocketValue::Int(v.value)),
            SOCK_BOOLEAN => get::<dna::bNodeSocketValueBoolean>(value).map(|v| SocketValue::Bool(v.value != 0)),
            SOCK_VECTOR => get::<dna::bNodeSocketValueVector>(value)
                .map(|v| SocketValue::Vector { value: v.value, dimensions: v.dimensions }),
            SOCK_RGBA => get::<dna::bNodeSocketValueRGBA>(value).map(|v| SocketValue::Rgba(v.value)),
            SOCK_ROTATION => get::<dna::bNodeSocketValueRotation>(value).map(|v| SocketValue::Rotation(v.value_euler)),
            SOCK_MENU => get::<dna::bNodeSocketValueMenu>(value).map(|v| SocketValue::Menu(v.value)),
            SOCK_STRING => {
                get::<dna::bNodeSocketValueString>(value).map(|v| SocketValue::String(str_of(&v.value).into()))
            }
            _ => None,
        };
        let identifier: Arc<str> = str_of(&socket.identifier).into();
        Self {
            default_is_value: default_is_value(node, in_out, &identifier),
            identifier,
            name: str_of(&socket.name).into(),
            idname: str_of(&socket.idname).into(),
            ty: socket.r#type,
            flag: socket.flag,
            value: value.unwrap_or_default(),
            stack_index: -1,
            ..Default::default()
        }
    }
}

impl NodeTemplate {
    /// A new node of a shader tree (`node_add_node`), its sockets as its type declares them.
    #[must_use]
    pub fn new_shader_node(idname: &str, type_legacy: i32) -> Self {
        let node = Node { idname: idname.into(), name: idname.into(), type_legacy, ..Default::default() };
        let Some(sockets) = blenloader::versioning::node_socket::new_shader_node_sockets(idname) else {
            log::error!("no declaration of the node type {idname}");
            return Self { node, ..Default::default() };
        };
        let of = |is_input: bool, in_out| {
            (sockets.iter().filter(|s| s.is_input == is_input))
                .map(|s| Socket::of_dna(&node, in_out, &s.socket, &s.value))
                .collect()
        };
        Self { inputs: of(true, InOut::In), outputs: of(false, InOut::Out), node }
    }
}

/// The storage of the node types that evaluation reads.
fn read_storage(reader: &IdReader<'_>, idname: &str, at: Ptr) -> Option<Storage> {
    if at.is_null() {
        return None;
    }
    macro_rules! of {
        ($($t:ident: $($name:literal)|+;)*) => {
            match idname {
                $($($name)|+ => return reader.one::<dna::$t>(at).map(|v| Storage::new(&v)),)*
                _ => {}
            }
        };
    }
    of! {
        NodeShaderAttribute: "ShaderNodeAttribute";
        NodeShaderHairPrincipled: "ShaderNodeBsdfHairPrincipled";
        ColorBand: "ShaderNodeValToRGB";
        NodeMapRange: "ShaderNodeMapRange";
        NodeShaderMix: "ShaderNodeMix";
        NodeShaderNormalMap: "ShaderNodeNormalMap";
        NodeShaderOutputAOV: "ShaderNodeOutputAOV";
        NodeRadialTiling: "ShaderNodeRadialTiling";
        NodeCombSepColor: "ShaderNodeCombineColor" | "ShaderNodeSeparateColor";
        NodeShaderPrincipled: "ShaderNodeBsdfPrincipled";
        NodeShaderTangent: "ShaderNodeTangent";
        NodeTexBrick: "ShaderNodeTexBrick";
        NodeTexChecker: "ShaderNodeTexChecker";
        NodeTexEnvironment: "ShaderNodeTexEnvironment";
        NodeTexGabor: "ShaderNodeTexGabor";
        NodeTexGradient: "ShaderNodeTexGradient";
        NodeTexImage: "ShaderNodeTexImage";
        NodeTexMagic: "ShaderNodeTexMagic";
        NodeTexNoise: "ShaderNodeTexNoise";
        NodeTexSky: "ShaderNodeTexSky";
        NodeTexVoronoi: "ShaderNodeTexVoronoi";
        NodeTexWave: "ShaderNodeTexWave";
        NodeShaderUVMap: "ShaderNodeUVMap";
        NodeShaderVectTransform: "ShaderNodeVectorTransform";
        NodeShaderVertexColor: "ShaderNodeVertexColor";
        NodeInputBool: "FunctionNodeInputBool";
        NodeInputInt: "FunctionNodeInputInt";
        NodeInputVector: "FunctionNodeInputVector";
        NodeInputColor: "FunctionNodeInputColor";
        NodeInputRotation: "FunctionNodeInputRotation";
        NodeFunctionCompare: "FunctionNodeCompare";
        NodeRandomValue: "FunctionNodeRandomValue";
        NodeGeometryRepeatInput: "GeometryNodeRepeatInput";
        NodeClosureInput: "NodeClosureInput";
        NodeSwitch: "GeometryNodeSwitch";
        NodeIndexSwitch: "GeometryNodeIndexSwitch";
        NodeMenuSwitch: "GeometryNodeMenuSwitch";
    }
    match idname {
        "ShaderNodeRGBCurve" | "ShaderNodeVectorCurve" | "ShaderNodeFloatCurve" => {
            let mapping = reader.one::<dna::CurveMapping>(at)?;
            let points = mapping.cm.map(|c| reader.structs::<dna::CurveMapPoint>(c.curve, i32::from(c.totpoint)));
            Some(Storage { curves: Some(Arc::new(points)), ..Storage::new(&mapping) })
        }
        "ShaderNodeRaycast" => {
            let raycast = reader.one::<dna::NodeShaderRaycast>(at)?;
            let items = reader.structs::<dna::NodeRaycastSampleAttributeItem>(
                raycast.sample_attribute_items,
                raycast.sample_attribute_items_num,
            );
            Some(Storage {
                raycast_items: items.iter().map(|i| (i.identifier, i32::from(i.data_type))).collect(),
                ..Storage::new(&raycast)
            })
        }
        "GeometryNodeRepeatOutput" => {
            let output = reader.one::<dna::NodeGeometryRepeatOutput>(at)?;
            let items = reader.structs::<dna::NodeRepeatItem>(output.items, output.items_num);
            Some(Storage { item_types: items.iter().map(|i| i.socket_type).collect(), ..Storage::new(&output) })
        }
        _ => None,
    }
}
