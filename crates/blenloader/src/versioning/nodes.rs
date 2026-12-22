// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_common.cc (`version_node_*`), with the
// parts of source/blender/blenkernel/intern/node.cc they use (`node_unique_id`,
// `node_unique_name`, `node_remove_link`, `node_unlink_node`, `socket_value_new`,
// `node_tree_add_tree_embedded`) and `RandomNumberGenerator` of blenlib/BLI_rand.hh (v5.3.1).

//! Editing node trees in a file's blocks: what the `version_node_*` helpers do to linked memory.
//!
//! A tree is an ID's block (a node group) or data of another ID (a material's tree); nodes,
//! sockets and links are blocks in that ID's scope, found by [`Main::resolve`]. Nodes that steps
//! add whole ([`Tree::add_node`]) are copied from `nodes.blend`, nodes the original itself made
//! (tools/make_node_templates.py): node types and their declarations are not ported yet.

use super::attributes::unique_name_with;
use super::enums as e;
use crate::BlendFile;
use crate::bmain::{ListAt, Main};
use core::mem::offset_of;
use dna::{DnaStruct, Ptr, bNode, bNodeLink, bNodeSocket, bNodeTree};
use rustc_hash::FxHashMap;
use std::sync::OnceLock;

/// `eNodeSocketInOut`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum InOut {
    In,
    Out,
}
use InOut::{In, Out};

/// A node tree being versioned: the ID whose scope holds its data, and its own block.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Tree {
    pub owner: usize,
    pub block: usize,
}

/// A node and one of its sockets (an end of a link).
pub(super) type End = (usize, usize);

/// The subtypes of one kind of socket: the end of the idname and the RNA subtype.
type Subtypes = &'static [(&'static str, i32)];

const FLOAT_SUBTYPES: Subtypes = &[
    ("", e::PROP_NONE),
    ("Unsigned", e::PROP_UNSIGNED),
    ("Percentage", e::PROP_PERCENTAGE),
    ("Factor", e::PROP_FACTOR),
    ("Angle", e::PROP_ANGLE),
    ("Time", e::PROP_TIME),
    ("TimeAbsolute", e::PROP_TIME_ABSOLUTE),
    ("Distance", e::PROP_DISTANCE),
    ("ColorTemperature", e::PROP_COLOR_TEMPERATURE),
];
const VECTOR_SUBTYPES: Subtypes = &[
    ("", e::PROP_NONE),
    ("Translation", e::PROP_TRANSLATION),
    ("Direction", e::PROP_DIRECTION),
    ("Velocity", e::PROP_VELOCITY),
    ("Acceleration", e::PROP_ACCELERATION),
    ("Euler", e::PROP_EULER),
    ("XYZ", e::PROP_XYZ),
    ("Factor", e::PROP_FACTOR),
];
const INT_SUBTYPES: Subtypes = &[
    ("", e::PROP_NONE),
    ("Unsigned", e::PROP_UNSIGNED),
    ("Percentage", e::PROP_PERCENTAGE),
    ("Factor", e::PROP_FACTOR),
];
const STRING_SUBTYPES: Subtypes = &[("", e::PROP_NONE), ("FilePath", e::PROP_FILEPATH)];

/// `bNodeSocketType::type` and `::subtype` by idname.
pub(super) fn socket_type(idname: &str) -> Option<(i32, i32)> {
    let kind = idname.strip_prefix("NodeSocket")?;
    for (name, ty, subtypes) in [
        ("Float", e::SOCK_FLOAT, FLOAT_SUBTYPES),
        ("Vector", e::SOCK_VECTOR, VECTOR_SUBTYPES),
        ("Int", e::SOCK_INT, INT_SUBTYPES),
        ("String", e::SOCK_STRING, STRING_SUBTYPES),
    ] {
        if let Some(sub) = kind.strip_prefix(name)
            && let Some(&(_, subtype)) = subtypes.iter().find(|(n, _)| *n == sub)
        {
            return Some((ty, subtype));
        }
    }
    let ty = match kind {
        "Color" => e::SOCK_RGBA,
        "Shader" => e::SOCK_SHADER,
        "Bool" => e::SOCK_BOOLEAN,
        "Object" => e::SOCK_OBJECT,
        "Image" => e::SOCK_IMAGE,
        "Geometry" => e::SOCK_GEOMETRY,
        "Collection" => e::SOCK_COLLECTION,
        "Texture" => e::SOCK_TEXTURE,
        "Material" => e::SOCK_MATERIAL,
        "Rotation" => e::SOCK_ROTATION,
        "Matrix" => e::SOCK_MATRIX,
        "Menu" => e::SOCK_MENU,
        "Font" => e::SOCK_FONT,
        "Bundle" => e::SOCK_BUNDLE,
        "Closure" => e::SOCK_CLOSURE,
        _ => return None,
    };
    Some((ty, e::PROP_NONE))
}

/// `socket_value_new`: the DNA struct and the bytes of a new value of a socket type; `None` for
/// types without one.
pub(super) fn socket_value_new(ty: i32, subtype: i32) -> Option<(usize, Vec<u8>)> {
    fn of<T: DnaStruct>(v: &T) -> Option<(usize, Vec<u8>)> {
        Some((T::SDNA_INDEX, bytemuck::bytes_of(v).to_vec()))
    }
    fn zeroed<T: DnaStruct>() -> Option<(usize, Vec<u8>)> {
        of(&<T as bytemuck::Zeroable>::zeroed())
    }
    match ty {
        e::SOCK_FLOAT => of(&dna::bNodeSocketValueFloat { subtype, value: 0.0, min: -f32::MAX, max: f32::MAX }),
        e::SOCK_INT => of(&dna::bNodeSocketValueInt { subtype, value: 0, min: i32::MIN, max: i32::MAX }),
        e::SOCK_VECTOR => {
            let mut v: dna::bNodeSocketValueVector = bytemuck::Zeroable::zeroed();
            (v.subtype, v.dimensions, v.min, v.max) = (subtype, 3, -f32::MAX, f32::MAX);
            of(&v)
        }
        e::SOCK_RGBA => of(&dna::bNodeSocketValueRGBA { value: [0.0, 0.0, 0.0, 1.0] }),
        e::SOCK_BOOLEAN => zeroed::<dna::bNodeSocketValueBoolean>(),
        e::SOCK_ROTATION => zeroed::<dna::bNodeSocketValueRotation>(),
        e::SOCK_STRING => {
            let mut v: dna::bNodeSocketValueString = bytemuck::Zeroable::zeroed();
            v.subtype = subtype;
            of(&v)
        }
        e::SOCK_OBJECT => zeroed::<dna::bNodeSocketValueObject>(),
        e::SOCK_IMAGE => zeroed::<dna::bNodeSocketValueImage>(),
        e::SOCK_COLLECTION => zeroed::<dna::bNodeSocketValueCollection>(),
        e::SOCK_TEXTURE => zeroed::<dna::bNodeSocketValueTexture>(),
        e::SOCK_MATERIAL => zeroed::<dna::bNodeSocketValueMaterial>(),
        e::SOCK_FONT => zeroed::<dna::bNodeSocketValueFont>(),
        e::SOCK_MENU => of(&dna::bNodeSocketValueMenu { value: -1, runtime_flag: 0, enum_items: Ptr::NULL }),
        _ => None,
    }
}

/// `nodes.blend`, open for copying nodes from.
struct Templates {
    main: Main<'static>,
    nodes: FxHashMap<String, usize>,
}

fn templates() -> Option<&'static Templates> {
    static TEMPLATES: OnceLock<Option<Templates>> = OnceLock::new();
    TEMPLATES
        .get_or_init(|| {
            // Reading a file is parallel, and other files that are opened wait for this one.
            let main = blenlib::threading::isolate_task(|| {
                let file = BlendFile::from_bytes(include_bytes!("nodes.blend").to_vec()).ok()?;
                let (blocks, _) = crate::upgrade::upgraded_blocks(&file).ok()?;
                let owned = blocks.into_iter().map(crate::writefile::BlockOut::into_owned).collect();
                Some(Main::new(file.header.version, file.subversion(), owned))
            })?;
            let mut nodes = FxHashMap::default();
            // The other groups are whole ones (`add_group`).
            let kinds = ["NTShader", "NTGeometry", "NTCompositor"];
            let name = |nt: usize| main.get::<bNodeTree>(nt, 0).map(|t| dna::str_of(&t.id.name).into_owned());
            for nt in main.ids(*b"NT").into_iter().filter(|&nt| name(nt).is_some_and(|n| kinds.contains(&&*n))) {
                for node in (Tree { owner: nt, block: nt }).nodes(&main) {
                    if let Some(n) = main.get::<bNode>(node, 0) {
                        nodes.insert(dna::str_of(&n.idname).into_owned(), node);
                    }
                }
            }
            Some(Templates { main, nodes })
        })
        .as_ref()
}

/// The template of a node type.
fn template(idname: &str) -> Option<(&'static Templates, usize, bNode)> {
    let t = templates()?;
    let &node = t.nodes.get(idname)?;
    Some((t, node, t.main.get::<bNode>(node, 0)?))
}

#[cfg(test)]
pub(super) fn has_template(idname: &str) -> bool {
    template(idname).is_some()
}

/// Adds a whole node group of the templates to the file.
pub(super) fn add_group(main: &mut Main<'_>, name: &str) -> Option<usize> {
    let t = templates()?;
    let named = |m: &Main<'_>, nt: usize| m.get::<bNodeTree>(nt, 0).map(|t| dna::str_of(&t.id.name).into_owned());
    let source = t
        .main
        .ids(*b"NT")
        .into_iter()
        .find(|&nt| named(&t.main, nt).as_deref().is_some_and(|n| n.get(2..) == Some(name)))?;
    let taken: Vec<String> = main.ids(*b"NT").into_iter().filter_map(|nt| named(main, nt)).collect();
    let mut tree = t.main.get::<bNodeTree>(source, 0)?;
    let name = unique_name_with('.', name, |n| taken.iter().any(|t| t.get(2..) == Some(n)));
    dna::set_str(&mut tree.id.name, &format!("NT{name}"));
    let nt = main.add_id(*b"NT", &tree);
    let mut moved: FxHashMap<u64, Ptr> = FxHashMap::default();
    let mut copies = vec![nt];
    for k in t.main.reachable(source) {
        let Some(b) = t.main.blocks.get(k) else { continue };
        if k != source {
            copies.push(main.add_bytes(nt, b.sdna_index, b.nr, b.data.to_vec()));
        }
        if let Some(&c) = copies.last() {
            moved.insert(b.old, main.address(c));
        }
    }
    for c in copies {
        main.relocate_pointers(c, &moved);
    }
    Some(nt)
}

impl Tree {
    pub fn get(self, main: &Main<'_>) -> Option<bNodeTree> {
        main.get::<bNodeTree>(self.block, 0)
    }

    /// `bNodeTree::type`.
    pub fn kind(self, main: &Main<'_>) -> i32 {
        self.get(main).map_or(-1, |t| t.r#type)
    }

    pub fn nodes_at(self) -> ListAt {
        ListAt { block: self.block, offset: offset_of!(bNodeTree, nodes) }
    }

    pub fn links_at(self) -> ListAt {
        ListAt { block: self.block, offset: offset_of!(bNodeTree, links) }
    }

    /// The nodes' blocks, in order.
    pub fn nodes(self, main: &Main<'_>) -> Vec<usize> {
        main.list_at(self.nodes_at())
    }

    /// The nodes of one type (`bNode::type_legacy`).
    pub fn nodes_of(self, main: &Main<'_>, type_legacy: i32) -> Vec<usize> {
        self.nodes(main).into_iter().filter(|&n| self.node_type(main, n) == type_legacy).collect()
    }

    pub fn node_type(self, main: &Main<'_>, node: usize) -> i32 {
        self.node(main, node).map_or(-1, |n| i32::from(n.type_legacy))
    }

    pub fn node(self, main: &Main<'_>, node: usize) -> Option<bNode> {
        main.get::<bNode>(node, 0)
    }

    /// The links' blocks, in order.
    pub fn links(self, main: &Main<'_>) -> Vec<usize> {
        main.list_at(self.links_at())
    }

    pub fn sockets_at(node: usize, io: InOut) -> ListAt {
        let offset = if io == In { offset_of!(bNode, inputs) } else { offset_of!(bNode, outputs) };
        ListAt { block: node, offset }
    }

    /// A node's inputs or outputs, in order.
    pub fn sockets(self, main: &Main<'_>, node: usize, io: InOut) -> Vec<usize> {
        main.list_at(Self::sockets_at(node, io))
    }

    /// `node_find_socket`: by identifier.
    pub fn find_socket(self, main: &Main<'_>, node: usize, io: InOut, identifier: &str) -> Option<usize> {
        self.sockets(main, node, io)
            .into_iter()
            .find(|&s| main.get::<bNodeSocket>(s, 0).is_some_and(|s| dna::str_of(&s.identifier) == identifier))
    }

    pub fn input(self, main: &Main<'_>, node: usize, identifier: &str) -> Option<usize> {
        self.find_socket(main, node, In, identifier)
    }

    pub fn output(self, main: &Main<'_>, node: usize, identifier: &str) -> Option<usize> {
        self.find_socket(main, node, Out, identifier)
    }

    /// A socket's value as `T`.
    pub fn value<T: DnaStruct>(self, main: &Main<'_>, sock: usize) -> Option<T> {
        let s = main.get::<bNodeSocket>(sock, 0)?;
        main.get::<T>(main.resolve(self.owner, s.default_value)?, 0)
    }

    /// Changes a socket's value, when it is a `T`.
    pub fn with_value<T: DnaStruct>(self, main: &mut Main<'_>, sock: usize, f: impl FnOnce(&mut T)) {
        let block = main.get::<bNodeSocket>(sock, 0).and_then(|s| main.resolve(self.owner, s.default_value));
        if let Some(b) = block {
            main.modify::<T>(b, 0, f);
        }
    }

    pub fn float(self, main: &Main<'_>, sock: usize) -> f32 {
        self.value::<dna::bNodeSocketValueFloat>(main, sock).map_or(0.0, |v| v.value)
    }

    pub fn set_float(self, main: &mut Main<'_>, sock: usize, value: f32) {
        self.with_value::<dna::bNodeSocketValueFloat>(main, sock, |v| v.value = value);
    }

    pub fn rgba(self, main: &Main<'_>, sock: usize) -> [f32; 4] {
        self.value::<dna::bNodeSocketValueRGBA>(main, sock).map_or([0.0; 4], |v| v.value)
    }

    pub fn set_rgba(self, main: &mut Main<'_>, sock: usize, value: [f32; 4]) {
        self.with_value::<dna::bNodeSocketValueRGBA>(main, sock, |v| v.value = value);
    }

    pub fn vector(self, main: &Main<'_>, sock: usize) -> [f32; 4] {
        self.value::<dna::bNodeSocketValueVector>(main, sock).map_or([0.0; 4], |v| v.value)
    }

    /// Sets the first `N` components of a vector socket's value.
    pub fn set_vector<const N: usize>(self, main: &mut Main<'_>, sock: usize, value: [f32; N]) {
        self.with_value::<dna::bNodeSocketValueVector>(main, sock, |v| {
            for (d, s) in v.value.iter_mut().zip(value) {
                *d = s;
            }
        });
    }

    pub fn set_menu(self, main: &mut Main<'_>, sock: usize, value: i32) {
        self.with_value::<dna::bNodeSocketValueMenu>(main, sock, |v| v.value = value);
    }

    pub fn set_bool(self, main: &mut Main<'_>, sock: usize, value: bool) {
        self.with_value::<dna::bNodeSocketValueBoolean>(main, sock, |v| v.value = u8::from(value));
    }

    pub fn set_int(self, main: &mut Main<'_>, sock: usize, value: i32) {
        self.with_value::<dna::bNodeSocketValueInt>(main, sock, |v| v.value = value);
    }

    /// `version_node_add_socket`: a socket at the end of the node's inputs or outputs, its name
    /// its identifier.
    pub fn add_socket(self, main: &mut Main<'_>, node: usize, io: InOut, idname: &str, identifier: &str) -> usize {
        self.add_named_socket(main, node, io, idname, identifier, identifier)
    }

    /// `node_add_static_socket` (for a socket type given by its idname).
    pub fn add_named_socket(
        self,
        main: &mut Main<'_>,
        node: usize,
        io: InOut,
        idname: &str,
        identifier: &str,
        name: &str,
    ) -> usize {
        let (ty, subtype) = socket_type(idname).unwrap_or((e::SOCK_CUSTOM, e::PROP_NONE));
        let mut s: bNodeSocket = bytemuck::Zeroable::zeroed();
        (s.in_out, s.limit) = if io == In { (e::SOCK_IN as i16, 1) } else { (e::SOCK_OUT as i16, 0xFFF) };
        s.r#type = ty as i16;
        dna::set_str(&mut s.idname, idname);
        dna::set_str(&mut s.identifier, identifier);
        dna::set_str(&mut s.name, name);
        if let Some((sdna, bytes)) = socket_value_new(ty, subtype) {
            let value = main.add_bytes(self.owner, sdna as u32, 1, bytes);
            s.default_value = main.address(value);
        }
        let sock = main.add_struct(self.owner, &s);
        main.addtail(Self::sockets_at(node, io), sock);
        sock
    }

    /// An input of type Menu holding `value`, unless the node has it already: what most options
    /// of nodes became.
    pub fn option_to_menu(self, main: &mut Main<'_>, node: usize, identifier: &str, value: i32) {
        if self.input(main, node, identifier).is_none() {
            self.add_menu(main, node, identifier, value);
        }
    }

    /// A new input of type Menu holding `value`.
    pub fn add_menu(self, main: &mut Main<'_>, node: usize, identifier: &str, value: i32) -> usize {
        let s = self.add_socket(main, node, In, "NodeSocketMenu", identifier);
        self.set_menu(main, s, value);
        s
    }

    /// `version_node_add_link`.
    pub fn add_link(self, main: &mut Main<'_>, a: End, b: End) -> usize {
        let a_is_input = main.get::<bNodeSocket>(a.1, 0).is_some_and(|s| i32::from(s.in_out) == e::SOCK_IN);
        let (from, to) = if a_is_input { (b, a) } else { (a, b) };
        let mut l: bNodeLink = bytemuck::Zeroable::zeroed();
        l.fromnode = main.address(from.0);
        l.fromsock = main.address(from.1);
        l.tonode = main.address(to.0);
        l.tosock = main.address(to.1);
        let link = main.add_struct(self.owner, &l);
        main.addtail(self.links_at(), link);
        link
    }

    /// `node_remove_link`.
    pub fn remove_link(self, main: &mut Main<'_>, link: usize) {
        if let Some(l) = main.get::<bNodeLink>(link, 0)
            && let Some(s) = main.resolve(self.owner, l.tosock)
        {
            main.modify::<bNodeSocket>(s, 0, |s| s.link = Ptr::NULL);
        }
        main.remlink(self.links_at(), link);
        main.remove(link);
    }

    /// The end a link comes from.
    pub fn link_from(self, main: &Main<'_>, link: usize) -> Option<End> {
        let l = main.get::<bNodeLink>(link, 0)?;
        Some((main.resolve(self.owner, l.fromnode)?, main.resolve(self.owner, l.fromsock)?))
    }

    /// The end a link goes to.
    pub fn link_to(self, main: &Main<'_>, link: usize) -> Option<End> {
        let l = main.get::<bNodeLink>(link, 0)?;
        Some((main.resolve(self.owner, l.tonode)?, main.resolve(self.owner, l.tosock)?))
    }

    /// The link an input remembers (`bNodeSocket::link`): the one it had in the file, until a link
    /// into it is removed. Links that steps add are not remembered, and steps that look here do not
    /// see them.
    pub fn socket_link(self, main: &Main<'_>, sock: usize) -> Option<usize> {
        let link = main.get::<bNodeSocket>(sock, 0).and_then(|s| main.resolve(self.owner, s.link))?;
        main.get::<bNodeLink>(link, 0).map(|_| link)
    }

    /// The last link into an input (as the loops of the steps find it).
    pub fn link_into(self, main: &Main<'_>, sock: usize) -> Option<usize> {
        let at = main.address(sock);
        self.links(main).into_iter().rev().find(|&l| main.get::<bNodeLink>(l, 0).is_some_and(|l| l.tosock == at))
    }

    /// The links out of an output, in order.
    pub fn links_out_of(self, main: &Main<'_>, sock: usize) -> Vec<usize> {
        let at = main.address(sock);
        self.links(main)
            .into_iter()
            .filter(|&l| main.get::<bNodeLink>(l, 0).is_some_and(|l| l.fromsock == at))
            .collect()
    }

    /// Moves every link out of `from` to come from `to` instead, as the steps do it: each link,
    /// last first, replaced by a new one at the end (leaving links into node `except`).
    pub fn relink_outputs(self, main: &mut Main<'_>, from: usize, to: End, except: Option<usize>) {
        for link in self.links_out_of(main, from).into_iter().rev() {
            let Some(end) = self.link_to(main, link) else { continue };
            if Some(end.0) == except {
                continue;
            }
            self.add_link(main, to, end);
            self.remove_link(main, link);
        }
    }

    /// Moves the link into input `from`, if any, to input `to` of another node. Returns whether
    /// there was one.
    pub fn relink_input(self, main: &mut Main<'_>, from: usize, to: End) -> bool {
        let Some(link) = self.link_into(main, from) else { return false };
        if let Some(source) = self.link_from(main, link) {
            self.add_link(main, source, to);
        }
        self.remove_link(main, link);
        true
    }

    /// `node_unique_id` and `node_unique_name` for a node just added to the tree, named `name`.
    fn name_new_node(self, main: &mut Main<'_>, node: usize, name: &str) {
        let (mut ids, mut names) = (Vec::new(), Vec::new());
        for other in self.nodes(main) {
            if other != node
                && let Some(n) = main.get::<bNode>(other, 0)
            {
                ids.push(n.identifier);
                names.push(dna::str_of(&n.name).into_owned());
            }
        }
        let mut seed = 0;
        main.modify::<bNodeTree>(self.block, 0, |t| {
            seed = t.next_node_identifier_seed;
            t.next_node_identifier_seed = seed.wrapping_add(1);
        });
        let identifier = random_id(seed, |id| ids.contains(&id));
        let name = unique_name_with('.', name, |n| names.iter().any(|t| t == n));
        main.modify::<bNode>(node, 0, |n| {
            n.identifier = identifier;
            dna::set_str(&mut n.name, &name);
        });
    }

    /// `version_node_add_empty`: a node without sockets or storage.
    pub fn add_empty(self, main: &mut Main<'_>, idname: &str) -> usize {
        let mut n: bNode = bytemuck::Zeroable::zeroed();
        let mut name = idname.to_owned();
        if let Some((_, _, t)) = template(idname) {
            name = dna::str_of(&t.name).into_owned();
            (n.width, n.height, n.type_legacy) = (t.width, t.height, t.type_legacy);
        }
        dna::set_str(&mut n.idname, idname);
        n.flag = e::NODE_SELECT | e::NODE_OPTIONS | e::NODE_INIT;
        n.color = [0.608; 3];
        let node = main.add_struct(self.owner, &n);
        main.addtail(self.nodes_at(), node);
        self.name_new_node(main, node, &name);
        node
    }

    /// `node_add_node`/`node_add_static_node`: a whole new node, its sockets, values and storage as
    /// its type makes them.
    pub fn add_node(self, main: &mut Main<'_>, idname: &str) -> usize {
        let Some((t, at, n)) = template(idname) else { return self.add_empty(main, idname) };
        let owner = t.main.owner(at);
        let source = Tree { owner, block: owner };
        // The template's blocks: the node, its storage with all it owns, its sockets and their
        // values.
        let mut blocks = vec![at];
        if let Some(storage) = t.main.resolve(owner, n.storage) {
            blocks.extend(t.main.reachable(storage));
        }
        let lists = [In, Out].map(|io| (io, source.sockets(&t.main, at, io)));
        for &s in lists.iter().flat_map(|(_, l)| l) {
            blocks.push(s);
            let value = t.main.get::<bNodeSocket>(s, 0).and_then(|s| t.main.resolve(owner, s.default_value));
            blocks.extend(value);
        }
        let mut moved: FxHashMap<u64, Ptr> = FxHashMap::default();
        let mut copies: FxHashMap<usize, usize> = FxHashMap::default();
        for k in blocks {
            let Some(b) = t.main.blocks.get(k) else { continue };
            let c = main.add_bytes(self.owner, b.sdna_index, b.nr, b.data.to_vec());
            moved.insert(b.old, main.address(c));
            copies.insert(k, c);
        }
        let Some(&node) = copies.get(&at) else { return self.add_empty(main, idname) };
        for (&k, &c) in &copies {
            if main.get::<bNode>(c, 0).is_some() {
                let storage = moved.get(&n.storage.0).copied().unwrap_or(Ptr::NULL);
                main.modify::<bNode>(c, 0, |m| {
                    (m.next, m.prev, m.parent, m.prop) = (Ptr::NULL, Ptr::NULL, Ptr::NULL, Ptr::NULL);
                    (m.system_properties, m.panel_states_array) = (Ptr::NULL, Ptr::NULL);
                    m.num_panel_states = 0;
                    m.location = [0.0; 2];
                    m.storage = storage;
                });
            } else if main.get::<bNodeSocket>(c, 0).is_some() {
                main.modify::<bNodeSocket>(c, 0, |s| {
                    s.default_value = moved.get(&s.default_value.0).copied().unwrap_or(Ptr::NULL);
                    (s.link, s.prop, s.storage, s.default_attribute_name) =
                        (Ptr::NULL, Ptr::NULL, Ptr::NULL, Ptr::NULL);
                });
            } else if k != at {
                main.relocate_pointers(c, &moved);
            }
        }
        for (io, socks) in lists {
            let socks: Vec<usize> = socks.iter().filter_map(|s| copies.get(s).copied()).collect();
            main.set_list(Self::sockets_at(node, io), &socks);
        }
        main.addtail(self.nodes_at(), node);
        self.name_new_node(main, node, &dna::str_of(&n.name));
        node
    }

    /// Adds the sockets a node of the templates has and this one does not, in the template's order
    /// (what `node_verify_sockets` does with a type's declaration, without taking sockets away).
    pub fn ensure_sockets(self, main: &mut Main<'_>, node: usize, idname: &str) {
        let Some((t, at, _)) = template(idname) else { return };
        let owner = t.main.owner(at);
        let source = Tree { owner, block: owner };
        for io in [In, Out] {
            let mut old = self.sockets(main, node, io);
            let mut order = Vec::new();
            for s in source.sockets(&t.main, at, io) {
                let Some(socket) = t.main.get::<bNodeSocket>(s, 0) else { continue };
                let same =
                    |&o: &usize| main.get::<bNodeSocket>(o, 0).is_some_and(|o| o.identifier == socket.identifier);
                if let Some(k) = old.iter().position(same) {
                    order.push(old.remove(k));
                    continue;
                }
                let value = t.main.resolve(owner, socket.default_value).and_then(|b| t.main.blocks.get(b));
                let value = value.map(|b| main.add_bytes(self.owner, b.sdna_index, b.nr, b.data.to_vec()));
                let mut new = socket;
                new.default_value = value.map_or(Ptr::NULL, |b| main.address(b));
                (new.next, new.prev, new.link) = (Ptr::NULL, Ptr::NULL, Ptr::NULL);
                (new.prop, new.storage, new.default_attribute_name) = (Ptr::NULL, Ptr::NULL, Ptr::NULL);
                order.push(main.add_struct(self.owner, &new));
            }
            order.extend(old);
            main.set_list(Self::sockets_at(node, io), &order);
        }
    }

    /// `version_node_remove`: frees a node with its sockets, the links to and from it, and lets go
    /// of the nodes it was the frame of.
    pub fn remove_node(self, main: &mut Main<'_>, node: usize) {
        let at = main.address(node);
        for link in self.links(main) {
            if main.get::<bNodeLink>(link, 0).is_some_and(|l| l.fromnode == at || l.tonode == at) {
                self.remove_link(main, link);
            }
        }
        for other in self.nodes(main) {
            if main.get::<bNode>(other, 0).is_some_and(|n| n.parent == at) {
                main.modify::<bNode>(other, 0, |n| n.parent = Ptr::NULL);
            }
        }
        for io in [In, Out] {
            for s in self.sockets(main, node, io) {
                self.free_socket(main, node, io, s);
            }
        }
        main.remlink(self.nodes_at(), node);
        self.free_storage(main, node);
        main.remove(node);
    }

    /// `node_add_socket` and `node_add_static_socket`: as [`Tree::add_socket`], but closed in lists.
    pub fn add_static_socket(
        self,
        main: &mut Main<'_>,
        node: usize,
        io: InOut,
        idname: &str,
        identifier: &str,
    ) -> usize {
        self.add_static_named_socket(main, node, io, idname, identifier, identifier)
    }

    /// [`Tree::add_static_socket`] with a name that is not the identifier.
    pub fn add_static_named_socket(
        self,
        main: &mut Main<'_>,
        node: usize,
        io: InOut,
        idname: &str,
        identifier: &str,
        name: &str,
    ) -> usize {
        let s = self.add_named_socket(main, node, io, idname, identifier, name);
        main.modify::<bNodeSocket>(s, 0, |s| s.flag |= e::SOCK_COLLAPSED as i16);
        s
    }

    /// `node_remove_socket` without its links.
    pub fn free_socket(self, main: &mut Main<'_>, node: usize, io: InOut, sock: usize) {
        main.remlink(Self::sockets_at(node, io), sock);
        if let Some(s) = main.get::<bNodeSocket>(sock, 0) {
            for p in [s.default_value, s.storage, s.prop] {
                if let Some(b) = main.resolve(self.owner, p) {
                    main.remove_deep(b, &[]);
                }
            }
        }
        main.remove(sock);
    }

    /// `node_remove_socket`: frees a socket and the links to or from it.
    pub fn remove_socket(self, main: &mut Main<'_>, node: usize, io: InOut, sock: usize) {
        let at = main.address(sock);
        for link in self.links(main) {
            if main.get::<bNodeLink>(link, 0).is_some_and(|l| l.fromsock == at || l.tosock == at) {
                self.remove_link(main, link);
            }
        }
        self.free_socket(main, node, io, sock);
    }

    /// Frees a node's storage and clears the pointer.
    pub fn free_storage(self, main: &mut Main<'_>, node: usize) {
        if let Some(b) = self.node(main, node).and_then(|n| main.resolve(self.owner, n.storage)) {
            main.remove_deep(b, &[]);
        }
        main.modify::<bNode>(node, 0, |n| n.storage = Ptr::NULL);
    }

    /// A node's storage, when it is a `T`.
    pub fn storage<T: DnaStruct>(self, main: &Main<'_>, node: usize) -> Option<T> {
        main.get::<T>(self.storage_block(main, node)?, 0)
    }

    pub fn storage_block(self, main: &Main<'_>, node: usize) -> Option<usize> {
        self.node(main, node).and_then(|n| main.resolve(self.owner, n.storage))
    }

    /// Changes a node's storage, when it is a `T`.
    pub fn with_storage<T: DnaStruct>(self, main: &mut Main<'_>, node: usize, f: impl FnOnce(&mut T)) -> bool {
        self.storage_block(main, node).is_some_and(|b| main.modify::<T>(b, 0, f))
    }

    /// Gives a node new storage (`node.storage = MEM_new<T>(...)`).
    pub fn set_storage<T: DnaStruct>(self, main: &mut Main<'_>, node: usize, storage: &T) {
        let ptr = main.add_data(self.owner, &[*storage]);
        main.modify::<bNode>(node, 0, |n| n.storage = ptr);
    }

    /// `version_node_ensure_storage_or_invalidate`: a node whose storage is missing becomes an
    /// undefined one. Returns whether it has storage.
    pub fn ensure_storage(self, main: &mut Main<'_>, node: usize) -> bool {
        if self.storage_block(main, node).is_some() {
            return true;
        }
        main.modify::<bNode>(node, 0, |n| {
            n.type_legacy = e::NODE_CUSTOM as i16;
            let old = dna::str_of(&n.idname).into_owned();
            dna::set_str(&mut n.idname, &format!("Undefined[{old}]"));
        });
        false
    }

    /// `change_node_socket_name` on the inputs and/or outputs of every node of a type.
    pub fn rename_sockets(self, main: &mut Main<'_>, type_legacy: i32, ios: &[InOut], renames: &[(&str, &str)]) {
        for node in self.nodes_of(main, type_legacy) {
            for &(old, new) in renames {
                for s in ios.iter().flat_map(|&io| self.sockets(main, node, io)).collect::<Vec<_>>() {
                    main.modify::<bNodeSocket>(s, 0, |s| {
                        if dna::str_of(&s.name) == old {
                            dna::set_str(&mut s.name, new);
                        }
                        if dna::str_of(&s.identifier) == old {
                            dna::set_str(&mut s.identifier, new);
                        }
                    });
                }
            }
        }
    }

    /// Gives a node another type.
    pub fn set_node_type(self, main: &mut Main<'_>, node: usize, type_legacy: i32, idname: &str) {
        main.modify::<bNode>(node, 0, |n| {
            n.type_legacy = type_legacy as i16;
            dna::set_str(&mut n.idname, idname);
        });
    }

    /// Gives one socket another identifier and name.
    pub fn rename_socket(self, main: &mut Main<'_>, sock: Option<usize>, identifier: &str, name: &str) {
        if let Some(s) = sock {
            main.modify::<bNodeSocket>(s, 0, |s| {
                dna::set_str(&mut s.identifier, identifier);
                dna::set_str(&mut s.name, name);
            });
        }
    }

    /// `node_modify_socket_type`: another type, with a new value when the old one's kind does not
    /// fit it.
    pub fn set_socket_type(self, main: &mut Main<'_>, sock: usize, idname: &str) {
        let (Some(s), Some((ty, subtype))) = (main.get::<bNodeSocket>(sock, 0), socket_type(idname)) else { return };
        let mut value = s.default_value;
        if i32::from(s.r#type) != ty {
            if let Some(b) = main.resolve(self.owner, value) {
                main.remove(b);
            }
            value = match socket_value_new(ty, subtype) {
                Some((sdna, bytes)) => {
                    let b = main.add_bytes(self.owner, sdna as u32, 1, bytes);
                    main.address(b)
                }
                None => Ptr::NULL,
            };
        } else if matches!(ty, e::SOCK_FLOAT | e::SOCK_VECTOR | e::SOCK_INT | e::SOCK_STRING)
            && let Some(b) = main.resolve(self.owner, value)
        {
            // The subtype is the first member of these values.
            main.set_bytes(b, 0, &subtype.to_le_bytes());
        }
        main.modify::<bNodeSocket>(sock, 0, |s| {
            s.r#type = ty as i16;
            dna::set_str(&mut s.idname, idname);
            s.default_value = value;
        });
    }

    /// `version_socket_update_is_used`.
    pub fn update_is_used(self, main: &mut Main<'_>) {
        for node in self.nodes(main) {
            for io in [In, Out] {
                for s in self.sockets(main, node, io) {
                    main.modify::<bNodeSocket>(s, 0, |s| s.flag &= !(e::SOCK_IS_LINKED as i16));
                }
            }
        }
        for link in self.links(main) {
            for end in [self.link_from(main, link), self.link_to(main, link)].into_iter().flatten() {
                main.modify::<bNodeSocket>(end.1, 0, |s| s.flag |= e::SOCK_IS_LINKED as i16);
            }
        }
    }

    /// Places a node the way files before 4.4 do: its position relative to its frame, in members
    /// that 4.4.12 turns into [`Tree::place`]'s.
    pub fn place_legacy(self, main: &mut Main<'_>, node: usize, near: &bNode, x: f32, y: f32) {
        main.modify::<bNode>(node, 0, |n| {
            n.parent = near.parent;
            (n.locx_legacy, n.locy_legacy) = (near.locx_legacy + x, near.locy_legacy + y);
        });
    }

    /// Places a node: its frame and its position.
    pub fn place(self, main: &mut Main<'_>, node: usize, parent: Ptr, location: [f32; 2]) {
        main.modify::<bNode>(node, 0, |n| {
            n.parent = parent;
            n.location = location;
        });
    }
}

/// `hash_string` (blenlib/BLI_hash.hh). The original adds each `char`, which is unsigned, so bytes
/// above 127 count as 128 to 255.
pub(super) fn hash_string(s: &str) -> u64 {
    s.bytes().fold(5381, |h, c| h.wrapping_mul(33).wrapping_add(u64::from(c)))
}

/// The first positive number of a `RandomNumberGenerator` seeded with `seed` (a 48-bit linear
/// congruential generator) that is not taken: how nodes and strip modifiers get their ids.
pub(super) fn random_id(seed: u32, taken: impl Fn(i32) -> bool) -> i32 {
    let mut x = (u64::from(seed) << 16) | 0x330E;
    loop {
        x = x.wrapping_mul(0x5_DEEC_E66D).wrapping_add(0xB) & 0xFFFF_FFFF_FFFF;
        let id = (x >> 17) as i32;
        if id > 0 && !taken(id) {
            return id;
        }
    }
}

/// `FOREACH_NODETREE` for trees of one type (`eNodeTreeType`).
pub(super) fn trees_of(main: &Main<'_>, kind: i32) -> Vec<Tree> {
    all_trees(main).into_iter().filter(|t| t.kind(main) == kind).collect()
}

/// `FOREACH_NODETREE`.
pub(super) fn all_trees(main: &Main<'_>) -> Vec<Tree> {
    super::common::node_trees(main).into_iter().map(|(owner, block)| Tree { owner, block }).collect()
}

/// `node_tree_add_tree_embedded` with the shader tree type: a new empty tree in `owner`'s scope
/// (the caller sets the owner's pointer to it).
pub(super) fn add_embedded_shader_tree(main: &mut Main<'_>, owner: usize, name: &str) -> Tree {
    let mut t: bNodeTree = bytemuck::Zeroable::zeroed();
    dna::set_str(&mut t.id.name, &format!("NT{name}"));
    t.id.flag = e::ID_FLAG_EMBEDDED_DATA as i16;
    t.owner_id = main.address(owner);
    dna::set_str(&mut t.idname, "ShaderNodeTree");
    t.r#type = e::NTREE_SHADER;
    // `NodeWidth::Default`.
    t.default_group_node_width = 140;
    let block = main.add_struct(owner, &t);
    Tree { owner, block }
}

/// The sockets and panels of a tree's interface, all levels, in order (`foreach_item`), each with
/// whether it is a panel.
pub(super) fn interface_items(main: &Main<'_>, tree: Tree) -> Vec<(usize, bool)> {
    fn walk(main: &Main<'_>, owner: usize, items: Ptr, num: i32, depth: usize, out: &mut Vec<(usize, bool)>) {
        for item in super::common::pointer_array(main, owner, items, num) {
            let panel = main.get::<dna::bNodeTreeInterfacePanel>(item, 0);
            out.push((item, panel.is_some()));
            if let Some(p) = panel.filter(|_| depth < 64) {
                walk(main, owner, p.items_array, p.items_num, depth + 1, out);
            }
        }
    }
    let mut out = Vec::new();
    if let Some(t) = tree.get(main) {
        let root = t.tree_interface.root_panel;
        walk(main, tree.owner, root.items_array, root.items_num, 0, &mut out);
    }
    out
}

/// The sockets of a tree's interface, all levels, in order.
pub(super) fn interface_sockets(main: &Main<'_>, tree: Tree) -> Vec<(usize, dna::bNodeTreeInterfaceSocket)> {
    interface_items(main, tree)
        .into_iter()
        .filter(|&(_, panel)| !panel)
        .filter_map(|(b, _)| main.get::<dna::bNodeTreeInterfaceSocket>(b, 0).map(|s| (b, s)))
        .collect()
}

/// The sockets of nodes whose types gained some, as the original gives them after linking
/// (`node_verify_sockets`): for the steps that set those.
pub(super) fn verify_sockets(main: &mut Main<'_>) {
    const TYPES: [(i32, i32, &str); 7] = [
        (e::NTREE_SHADER, e::SH_NODE_VECTOR_MATH, "ShaderNodeVectorMath"),
        (e::NTREE_SHADER, e::SH_NODE_MAPPING, "ShaderNodeMapping"),
        (e::NTREE_SHADER, e::SH_NODE_TEX_NOISE, "ShaderNodeTexNoise"),
        (e::NTREE_SHADER, e::SH_NODE_TEX_VORONOI, "ShaderNodeTexVoronoi"),
        (e::NTREE_SHADER, e::SH_NODE_TEX_WAVE, "ShaderNodeTexWave"),
        (e::NTREE_SHADER, e::SH_NODE_BUMP, "ShaderNodeBump"),
        (e::NTREE_COMPOSIT, e::CMP_NODE_GLARE, "CompositorNodeGlare"),
    ];
    for (kind, node_type, idname) in TYPES {
        for tree in trees_of(main, kind) {
            for node in tree.nodes_of(main, node_type) {
                tree.ensure_sockets(main, node, idname);
            }
        }
    }
}
