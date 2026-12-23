// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from `node_verify_sockets` and what it calls in
// source/blender/nodes/intern/node_socket.cc, the `build`, `matches` and `update_or_build` of
// source/blender/nodes/intern/node_socket_declarations.cc and
// source/blender/nodes/intern/node_declaration.cc, and `ntree_blend_read_after_liblink` of
// source/blender/blenkernel/intern/node.cc (v5.3.1).

//! Every node gets the sockets and panels its type declares, as the original does on reading.
//!
//! The declarations themselves come with the node types, which are not ported yet. Until then they
//! are read from `node_declarations.txt.zst`, taken from new nodes of the original
//! (tools/make_node_declarations.py). Types whose sockets depend on the node (its options, items,
//! group or data-block) have none there and are left as the file has them ([`declared`] says which);
//! nodes of textures (`verify_socket_template_list`) are left too.
//!
//! Where only which sockets are available depends on the node's options, the original takes that
//! from the node; here a socket keeps what the file says and a new one has what a new node has.

use super::anim::{IdAt, animdata, escape, path_block, set_string, tree_id};
use super::anim_convertor::{action_fcurves_remove, has_slot};
use super::enums as e;
use super::nodes::{InOut, Tree, all_trees, socket_dimensions, socket_type, socket_value_new};
use crate::bmain::{ListAt, Main};
use InOut::{In, Out};
use core::mem::offset_of;
use dna::{AnimData, Ptr, bNode, bNodeLink, bNodePanelState, bNodeSocket};
use rustc_hash::FxHashMap;
use std::sync::OnceLock;

/// `SocketDeclaration`, with what a socket built from it holds.
#[derive(Debug, Clone)]
struct SocketDeclaration {
    io: InOut,
    identifier: String,
    name: String,
    idname: String,
    hide_value: bool,
    is_multi_input: bool,
    is_available: bool,
    /// The bytes of the soft limits (floats or integers), for the types that have them.
    limits: Option<([u8; 4], [u8; 4])>,
    /// The bytes of the default value, for the types that have one.
    value: Vec<u8>,
}

/// `PanelDeclaration`.
#[derive(Debug, Clone, Copy)]
struct PanelDeclaration {
    identifier: i32,
    default_collapsed: bool,
}

/// `NodeDeclaration` of a type whose sockets don't depend on the node.
#[derive(Debug, Default)]
struct NodeDeclaration {
    sockets: Vec<SocketDeclaration>,
    panels: Vec<PanelDeclaration>,
    /// Which sockets are available depends on the node's options.
    availability_varies: bool,
    /// The declaration is made with the node or its tree at hand.
    is_context_dependent: bool,
}

/// What is known of a node type's declaration.
#[derive(Debug)]
enum Declared {
    Always(NodeDeclaration),
    ByNode,
}

/// A node type: its declaration and whether it has storage.
#[derive(Debug)]
struct NodeType {
    declared: Declared,
    has_storage: bool,
}

/// By idname and the letter of the kind of tree.
type Declarations = FxHashMap<(String, char), std::sync::Arc<NodeType>>;

fn hex(text: &str) -> Vec<u8> {
    let digit = |c: u8| char::from(c).to_digit(16).unwrap_or(0) as u8;
    text.as_bytes().as_chunks::<2>().0.iter().map(|c| c.iter().fold(0, |v, &c| v << 4 | digit(c))).collect()
}

/// The lines of node_declarations.txt (described in tools/make_node_declarations.py).
fn parse(text: &str) -> Declarations {
    let mut out = Declarations::default();
    let mut types: Vec<(String, &str, NodeType)> = Vec::new();
    for line in text.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        match (fields.as_slice(), types.last_mut()) {
            (["N", idname, trees, state], _) => {
                let declared = if state.starts_with('!') {
                    Declared::ByNode
                } else {
                    Declared::Always(NodeDeclaration {
                        availability_varies: state.starts_with('~'),
                        is_context_dependent: state.contains('c'),
                        ..Default::default()
                    })
                };
                types.push(((*idname).to_owned(), trees, NodeType { declared, has_storage: state.contains('s') }));
            }
            (
                [io, identifier, name, idname, flags, low, high, value],
                Some((_, _, NodeType { declared: Declared::Always(d), .. })),
            ) => {
                let limit = |s: &str| <[u8; 4]>::try_from(hex(s)).ok();
                d.sockets.push(SocketDeclaration {
                    io: if *io == "I" { In } else { Out },
                    identifier: (*identifier).to_owned(),
                    name: (*name).to_owned(),
                    idname: (*idname).to_owned(),
                    hide_value: flags.contains('h'),
                    is_multi_input: flags.contains('m'),
                    is_available: !flags.contains('u'),
                    limits: limit(low).zip(limit(high)),
                    value: hex(value),
                });
            }
            (["P", identifier, collapsed], Some((_, _, NodeType { declared: Declared::Always(d), .. }))) => {
                d.panels.push(PanelDeclaration {
                    identifier: identifier.parse().unwrap_or(0),
                    default_collapsed: *collapsed == "1",
                })
            }
            _ => {}
        }
    }
    for (idname, trees, node_type) in types {
        let node_type = std::sync::Arc::new(node_type);
        out.extend(trees.chars().map(|t| ((idname.clone(), t), std::sync::Arc::clone(&node_type))));
    }
    out
}

fn declarations() -> &'static Declarations {
    static ALL: OnceLock<Declarations> = OnceLock::new();
    ALL.get_or_init(|| {
        let text = zstd::decode_all(include_bytes!("node_declarations.txt.zst").as_slice()).unwrap_or_default();
        parse(&String::from_utf8_lossy(&text))
    })
}

/// A node type in a kind of tree.
fn node_type(tree_type: i32, idname: &str) -> Option<&'static NodeType> {
    let letter = match tree_type {
        e::NTREE_SHADER => 'S',
        e::NTREE_GEOMETRY => 'G',
        e::NTREE_COMPOSIT => 'C',
        _ => return None,
    };
    declarations().get(&(idname.to_owned(), letter)).map(|d| &**d)
}

/// A socket of a node just made: its DNA (without the pointers) and the bytes of its value's struct.
#[derive(Clone)]
pub struct NewSocket {
    pub is_input: bool,
    pub socket: bNodeSocket,
    pub value: Vec<u8>,
}

/// The sockets a new node of a shader tree starts with, where its declaration does not depend on
/// the node.
#[must_use]
pub fn new_shader_node_sockets(idname: &str) -> Option<Vec<NewSocket>> {
    let Declared::Always(declaration) = &node_type(e::NTREE_SHADER, idname)?.declared else { return None };
    let new = |d: &SocketDeclaration| NewSocket { is_input: d.io == In, socket: d.new_socket(), value: d.new_value() };
    Some(declaration.sockets.iter().map(new).collect())
}

/// How many node types (one per kind of tree) have a declaration here, and how many are left alone
/// because theirs depends on the node.
#[cfg(test)]
pub(super) fn declared() -> (usize, usize) {
    let by_node = declarations().values().filter(|t| matches!(t.declared, Declared::ByNode)).count();
    (declarations().len() - by_node, by_node)
}

fn set_flag(flag: &mut i16, on: bool, bit: i32) {
    if on { *flag |= bit as i16 } else { *flag &= !(bit as i16) }
}

/// Where the limits and the default value stand in the values of a socket type, and its dimensions
/// (`bNodeSocketValueFloat` and the others).
fn value_layout(ty: i32) -> (usize, Option<(usize, usize)>, Option<usize>) {
    use dna::{
        bNodeSocketValueFloat as F, bNodeSocketValueInt as I, bNodeSocketValueIntVector as IV,
        bNodeSocketValueString as S, bNodeSocketValueVector as V,
    };
    match ty {
        e::SOCK_FLOAT => (offset_of!(F, value), Some((offset_of!(F, min), offset_of!(F, max))), None),
        e::SOCK_INT => (offset_of!(I, value), Some((offset_of!(I, min), offset_of!(I, max))), None),
        e::SOCK_VECTOR => {
            (offset_of!(V, value), Some((offset_of!(V, min), offset_of!(V, max))), Some(offset_of!(V, dimensions)))
        }
        e::SOCK_INT_VECTOR => {
            (offset_of!(IV, value), Some((offset_of!(IV, min), offset_of!(IV, max))), Some(offset_of!(IV, dimensions)))
        }
        e::SOCK_STRING => (offset_of!(S, value), None, None),
        _ => (0, None, None),
    }
}

/// Whether sockets of this type compare the subtype of their idname (`typeinfo->subtype`).
fn has_subtype(ty: i32) -> bool {
    matches!(ty, e::SOCK_FLOAT | e::SOCK_INT | e::SOCK_VECTOR | e::SOCK_INT_VECTOR | e::SOCK_STRING)
}

/// `IDSocketDeclaration`: sockets that hold a data-block compare their idname only.
fn is_id_socket(ty: i32) -> bool {
    matches!(
        ty,
        e::SOCK_OBJECT
            | e::SOCK_IMAGE
            | e::SOCK_COLLECTION
            | e::SOCK_MATERIAL
            | e::SOCK_TEXTURE
            | e::SOCK_FONT
            | e::SOCK_SCENE
            | e::SOCK_TEXT_ID
            | e::SOCK_MASK
            | e::SOCK_SOUND
    )
}

impl SocketDeclaration {
    /// `set_common_flags`; an available socket stays as it is where that depends on the node.
    fn set_common_flags(&self, s: &mut bNodeSocket, varies: bool) {
        set_flag(&mut s.flag, self.hide_value, e::SOCK_HIDE_VALUE);
        set_flag(&mut s.flag, self.is_multi_input, e::SOCK_MULTI_INPUT);
        if !varies {
            set_flag(&mut s.flag, !self.is_available, e::SOCK_UNAVAIL);
        }
    }

    /// The type and subtype of the sockets it builds; `None` for `Extend` (`NodeSocketVirtual`).
    fn kind(&self) -> Option<(i32, i32)> {
        socket_type(&self.idname)
    }

    /// `matches`.
    fn matches(&self, main: &Main<'_>, tree: Tree, sock: usize, varies: bool) -> bool {
        let Some(s) = main.get::<bNodeSocket>(sock, 0) else { return false };
        if dna::str_of(&s.identifier) != self.identifier {
            return false;
        }
        let Some((ty, subtype)) = self.kind() else { return true };
        let is = |bit: i32| i32::from(s.flag) & bit != 0;
        if dna::str_of(&s.name) != self.name
            || is(e::SOCK_HIDE_VALUE) != self.hide_value
            || is(e::SOCK_MULTI_INPUT) != self.is_multi_input
            || (!varies && is(e::SOCK_UNAVAIL) == self.is_available)
        {
            return false;
        }
        let idname = dna::str_of(&s.idname);
        if is_id_socket(ty) {
            return idname == self.idname;
        }
        if i32::from(s.r#type) != ty {
            return false;
        }
        if has_subtype(ty) && socket_type(&idname).map(|k| k.1) != Some(subtype) {
            return false;
        }
        let value = main.resolve(tree.owner, s.default_value).map(|b| main.data(b));
        let at =
            |offset: usize| value.and_then(|v| v.get(offset..offset + 4)).and_then(|v| <[u8; 4]>::try_from(v).ok());
        let (_, limits, dimensions) = value_layout(ty);
        if let (Some((min, max)), Some((low, high))) = (limits, self.limits) {
            let same = |a: Option<[u8; 4]>, b: [u8; 4]| {
                a.is_some_and(|a| match ty {
                    // As floats: the two zeros are the same.
                    e::SOCK_FLOAT | e::SOCK_VECTOR => f32::from_le_bytes(a) == f32::from_le_bytes(b),
                    _ => a == b,
                })
            };
            if !same(at(min), low) || !same(at(max), high) {
                return false;
            }
        }
        dimensions.is_none_or(|d| at(d) == Some(socket_dimensions(&self.idname).to_le_bytes()))
    }

    /// `build`: a new socket (`node_add_socket`), in no list yet.
    fn build(&self, main: &mut Main<'_>, tree: Tree) -> usize {
        let mut s = self.new_socket();
        let (ty, subtype) = self.kind().unwrap_or((e::SOCK_CUSTOM, e::PROP_NONE));
        if let Some((sdna, _)) = socket_value_new(ty, subtype) {
            let b = main.add_bytes(tree.owner, sdna as u32, 1, self.new_value());
            s.default_value = main.address(b);
        }
        main.add_struct(tree.owner, &s)
    }

    /// The socket itself, without its value.
    fn new_socket(&self) -> bNodeSocket {
        let mut s: bNodeSocket = bytemuck::Zeroable::zeroed();
        (s.in_out, s.limit) = if self.io == In { (e::SOCK_IN as i16, 1) } else { (e::SOCK_OUT as i16, 0xFFF) };
        s.flag = e::SOCK_COLLAPSED as i16;
        s.r#type = self.kind().map_or(e::SOCK_CUSTOM, |(ty, _)| ty) as i16;
        dna::set_str(&mut s.idname, &self.idname);
        dna::set_str(&mut s.identifier, &self.identifier);
        dna::set_str(&mut s.name, &self.name);
        if self.kind().is_some() {
            self.set_common_flags(&mut s, false);
        }
        s
    }

    /// The bytes of the socket's value struct; none for the types without one.
    fn new_value(&self) -> Vec<u8> {
        let (ty, subtype) = self.kind().unwrap_or((e::SOCK_CUSTOM, e::PROP_NONE));
        let Some((_, mut bytes)) = socket_value_new(ty, subtype) else { return Vec::new() };
        let (value, ..) = value_layout(ty);
        if let Some(d) = bytes.get_mut(value..value + self.value.len()) {
            d.copy_from_slice(&self.value);
        }
        self.put_limits(ty, &mut bytes);
        bytes
    }

    /// The limits and the dimensions in the bytes of a value.
    fn put_limits(&self, ty: i32, bytes: &mut [u8]) {
        let mut put = |offset: usize, v: [u8; 4]| {
            if let Some(d) = bytes.get_mut(offset..offset + 4) {
                d.copy_from_slice(&v);
            }
        };
        let (_, limits, dimensions) = value_layout(ty);
        if let (Some((min, max)), Some((low, high))) = (limits, self.limits) {
            put(min, low);
            put(max, high);
        }
        if let Some(d) = dimensions {
            put(d, socket_dimensions(&self.idname).to_le_bytes());
        }
    }

    /// `update_or_build`: the socket itself, changed to fit and keeping its value, or a new one when
    /// it is of another type.
    fn update_or_build(&self, main: &mut Main<'_>, tree: Tree, sock: usize, varies: bool) -> usize {
        let Some((s, (ty, subtype))) = main.get::<bNodeSocket>(sock, 0).zip(self.kind()) else { return sock };
        let idname = dna::str_of(&s.idname).into_owned();
        if is_id_socket(ty) && idname != self.idname
            || i32::from(s.r#type) != ty
            // `Geometry` and `Shader` have no `update_or_build` of their own.
            || matches!(ty, e::SOCK_GEOMETRY | e::SOCK_SHADER)
        {
            return self.build(main, tree);
        }
        main.modify::<bNodeSocket>(sock, 0, |s| {
            if has_subtype(ty) {
                dna::set_str(&mut s.idname, &self.idname);
            }
            self.set_common_flags(s, varies);
        });
        if has_subtype(ty)
            && let Some(b) = main.resolve(tree.owner, s.default_value)
        {
            let mut bytes = main.data(b).to_vec();
            // The subtype is the first member of these values.
            if let Some(d) = bytes.get_mut(..4) {
                d.copy_from_slice(&subtype.to_le_bytes());
            }
            self.put_limits(ty, &mut bytes);
            main.set_bytes(b, 0, &bytes);
        }
        sock
    }
}

impl NodeDeclaration {
    /// `NodeDeclaration::matches`: the node has exactly these sockets and panels, in this order.
    fn matches(&self, main: &Main<'_>, tree: Tree, node: usize) -> bool {
        for io in [In, Out] {
            let sockets = tree.sockets(main, node, io);
            let mut declared = self.sockets.iter().filter(|d| d.io == io);
            if !sockets
                .iter()
                .all(|&s| declared.next().is_some_and(|d| d.matches(main, tree, s, self.availability_varies)))
                || declared.next().is_some()
            {
                return false;
            }
        }
        let panels = panel_states(main, tree, node);
        panels.len() == self.panels.len() && panels.iter().zip(&self.panels).all(|(p, d)| p.identifier == d.identifier)
    }
}

/// `bNode::panel_states`.
fn panel_states(main: &Main<'_>, tree: Tree, node: usize) -> Vec<bNodePanelState> {
    let Some(n) = tree.node(main, node) else { return Vec::new() };
    let mut panels = main.resolve(tree.owner, n.panel_states_array).map_or(Vec::new(), |b| main.get_all(b));
    panels.truncate(usize::try_from(n.num_panel_states).unwrap_or(0));
    panels
}

/// `get_current_socket_identifier_for_future_socket`.
fn current_identifier(node_type: i32, s: &bNodeSocket, declared: &[&SocketDeclaration]) -> Option<String> {
    let identifier = dna::str_of(&s.identifier);
    match node_type {
        e::SH_NODE_MIX => ["A", "B", "Result"].iter().filter(|p| identifier.starts_with(**p)).find_map(|p| {
            let same = |d: &&&SocketDeclaration| {
                d.identifier.starts_with(p) && d.kind().is_some_and(|k| k.0 == i32::from(s.r#type))
            };
            declared.iter().find(same).map(|d| d.identifier.clone())
        }),
        e::SH_NODE_MAP_RANGE if i32::from(s.r#type) == e::SOCK_VECTOR => {
            let new = match &*identifier {
                "Value" | "Result" => "Vector",
                "From Min" => "From_Min_FLOAT3",
                "From Max" => "From_Max_FLOAT3",
                "To Min" => "To_Min_FLOAT3",
                "To Max" => "To_Max_FLOAT3",
                "Steps" => "Steps_FLOAT3",
                _ => return None,
            };
            Some(new.to_owned())
        }
        _ => None,
    }
}

/// `do_forward_compat_versioning`: sockets of a file from a later version get the identifiers they
/// have now.
fn do_forward_compat_versioning(main: &mut Main<'_>, tree: Tree, node: usize, decl: &NodeDeclaration) {
    let node_type = tree.node_type(main, node);
    for io in [In, Out] {
        let declared: Vec<&SocketDeclaration> = decl.sockets.iter().filter(|d| d.io == io).collect();
        for sock in tree.sockets(main, node, io) {
            let Some(s) = main.get::<bNodeSocket>(sock, 0) else { continue };
            if i32::from(s.flag) & e::SOCK_UNAVAIL == 0
                && let Some(new) = current_identifier(node_type, &s, &declared)
            {
                main.modify::<bNodeSocket>(sock, 0, |s| dna::set_str(&mut s.identifier, &new));
            }
        }
    }
}

/// `refresh_node_socket`: the socket for a declaration, one of `old` where the identifiers are the
/// same.
fn refresh_node_socket(
    main: &mut Main<'_>,
    tree: Tree,
    decl: &SocketDeclaration,
    varies: bool,
    old: &mut Vec<usize>,
) -> usize {
    let same =
        |&s: &usize| main.get::<bNodeSocket>(s, 0).is_some_and(|s| dna::str_of(&s.identifier) == decl.identifier);
    let Some(i) = old.iter().position(same) else { return decl.build(main, tree) };
    let sock = old.swap_remove(i);
    main.modify::<bNodeSocket>(sock, 0, |s| dna::set_str(&mut s.name, &decl.name));
    if decl.matches(main, tree, sock, varies) {
        return sock;
    }
    let before = main.get::<bNodeSocket>(sock, 0).map_or(0, |s| i32::from(s.flag));
    let new = decl.update_or_build(main, tree, sock, varies);
    if new != sock {
        // The links move to the new socket.
        let (from, to) = (main.address(sock), main.address(new));
        for link in tree.links(main) {
            let Some(l) = main.get::<bNodeLink>(link, 0) else { continue };
            if l.fromsock == from {
                main.modify::<bNodeLink>(link, 0, |l| l.fromsock = to);
            } else if l.tosock == from {
                main.modify::<bNodeLink>(link, 0, |l| l.tosock = to);
            }
        }
    }
    main.modify::<bNodeSocket>(new, 0, |s| set_flag(&mut s.flag, before & e::SOCK_HIDDEN != 0, e::SOCK_HIDDEN));
    new
}

/// `refresh_node_panel`: the old panel with the same identifier, else a new one.
fn refresh_node_panel(decl: PanelDeclaration, old: &mut Vec<bNodePanelState>) -> bNodePanelState {
    if let Some(i) = old.iter().position(|p| p.identifier == decl.identifier) {
        return old.swap_remove(i);
    }
    let mut p: bNodePanelState = bytemuck::Zeroable::zeroed();
    p.identifier = decl.identifier;
    if decl.default_collapsed {
        p.flag |= e::NODE_PANEL_COLLAPSED as u8;
    }
    p
}

/// `refresh_node_sockets_animation_inout`: the paths of the tree's animation hold the numbers of
/// sockets, which follow them; that of sockets that are gone goes. As in the original only where the
/// tree has an action with slots assigned, drivers too.
fn refresh_node_sockets_animation(
    main: &mut Main<'_>,
    id: IdAt,
    node_name: &str,
    io: InOut,
    old: &[String],
    new: &[String],
) {
    let adt = animdata(main, id);
    let Some((adt, a)) = adt.and_then(|b| Some((b, main.get::<AnimData>(b, 0)?))) else { return };
    let Some(action) = main.resolve(id.0, a.action).filter(|&action| has_slot(main, action, a.slot_handle)) else {
        return;
    };
    let mut moved = Vec::new();
    let mut removed = Vec::new();
    for (i, identifier) in old.iter().enumerate() {
        match new.iter().position(|n| n == identifier) {
            None => removed.push(i),
            Some(k) if k != i => moved.push((i, k)),
            Some(_) => {}
        }
    }
    let node_path = format!("nodes[\"{}\"]", escape(node_name));
    let list = if io == In { "inputs" } else { "outputs" };
    let drivers = ListAt { block: adt, offset: offset_of!(AnimData, drivers) };
    for i in removed {
        // `BKE_animdata_fix_paths_remove`.
        let prefix = format!("{node_path}.{list}[{i}]");
        action_fcurves_remove(main, action, a.slot_handle, &prefix);
        if !a.tmpact.is_null() {
            // The slot of the other action is looked for in this one, as in the original.
            action_fcurves_remove(main, action, a.tmp_slot_handle, &prefix);
        }
        for f in main.list_at(drivers) {
            let path = path_block(main, id.0, f).map(|b| dna::str_of(main.data(b)).into_owned());
            if path.is_some_and(|p| p.starts_with(&prefix)) {
                super::anim::remove_fcurve(main, drivers, f);
            }
        }
        for strip in super::anim::all_nla_strips(main, id) {
            let Some(s) = main.get::<dna::NlaStrip>(strip, 0) else { continue };
            if let Some(act) = main.resolve(id.0, s.act) {
                action_fcurves_remove(main, act, s.action_slot_handle, &prefix);
            }
        }
    }
    if moved.is_empty() {
        return;
    }
    let mut paths: Vec<usize> = super::anim::fcurves(main, action, a.slot_handle)
        .into_iter()
        .filter_map(|f| path_block(main, action, f))
        .collect();
    paths.extend(main.list_at(drivers).into_iter().filter_map(|f| path_block(main, id.0, f)));
    for block in paths {
        let path = dna::str_of(main.data(block)).into_owned();
        // In one go: sockets can change places.
        let new = moved.iter().find_map(|(i, k)| {
            let rest = path.strip_prefix(&format!("{node_path}.{list}[{i}]"))?;
            Some(format!("{node_path}.{list}[{k}]{rest}"))
        });
        if let Some(p) = new {
            set_string(main, block, &p);
        }
    }
}

/// `refresh_node_sockets_and_panels`.
fn refresh_node_sockets_and_panels(main: &mut Main<'_>, tree: Tree, node: usize, decl: &NodeDeclaration) {
    do_forward_compat_versioning(main, tree, node, decl);

    let mut old_panels = panel_states(main, tree, node);
    let panels: Vec<bNodePanelState> = decl.panels.iter().map(|&d| refresh_node_panel(d, &mut old_panels)).collect();
    if let Some(b) = tree.node(main, node).and_then(|n| main.resolve(tree.owner, n.panel_states_array)) {
        main.remove(b);
    }
    let array = if panels.is_empty() { Ptr::NULL } else { main.add_data(tree.owner, &panels) };
    main.modify::<bNode>(node, 0, |n| (n.panel_states_array, n.num_panel_states) = (array, panels.len() as i32));

    let node_name = tree.node(main, node).map(|n| dna::str_of(&n.name).into_owned()).unwrap_or_default();
    let identifiers = |main: &Main<'_>, socks: &[usize]| -> Vec<String> {
        let one = |&s: &usize| main.get::<bNodeSocket>(s, 0).map(|s| dna::str_of(&s.identifier).into_owned());
        socks.iter().map(|s| one(s).unwrap_or_default()).collect()
    };
    for io in [In, Out] {
        let old = tree.sockets(main, node, io);
        let old_identifiers = identifiers(main, &old);
        let mut remaining = old.clone();
        let new: Vec<usize> = decl
            .sockets
            .iter()
            .filter(|d| d.io == io)
            .map(|d| refresh_node_socket(main, tree, d, decl.availability_varies, &mut remaining))
            .collect();
        let new_identifiers = identifiers(main, &new);
        // Declarations made with the node at hand are first made, and followed, without a `Main`
        // (`node_declaration_ensure_on_outdated_node`), which leaves the animation to the steps.
        if !decl.is_context_dependent {
            refresh_node_sockets_animation(main, tree_id(tree), &node_name, io, &old_identifiers, &new_identifiers);
        }
        // Those left go, with their links.
        for s in old.into_iter().filter(|s| !new.contains(s)) {
            tree.remove_socket(main, node, io, s);
        }
        main.set_list(Tree::sockets_at(node, io), &new);
    }
}

/// `refresh_node`: the node gets the sockets and panels of its declaration.
fn refresh_node(main: &mut Main<'_>, tree: Tree, node: usize, decl: &NodeDeclaration) {
    if !decl.matches(main, tree, node) {
        refresh_node_sockets_and_panels(main, tree, node, decl);
    }
}

/// The declaration of a node, where it is known. One without the storage of its type is of an undefined
/// type in the original (`node_set_typeinfo`), and has none.
fn declaration_of(main: &Main<'_>, tree: Tree, node: &bNode) -> Option<&'static NodeDeclaration> {
    let ty = node_type(tree.kind(main), &dna::str_of(&node.idname))?;
    if ty.has_storage && node.storage.is_null() && node.flag & e::NODE_INIT != 0 {
        return None;
    }
    match &ty.declared {
        Declared::Always(decl) => Some(decl),
        Declared::ByNode => None,
    }
}

/// `ntree_blend_read_after_liblink` for every tree: nodes of all versions get the sockets their
/// types declare (`node_verify_sockets`), but for those of a data-block whose declaration can look
/// at it, which wait until everything is read.
pub(super) fn verify_sockets(main: &mut Main<'_>) {
    for tree in all_trees(main) {
        for node in tree.nodes(main) {
            let Some(n) = tree.node(main, node) else { continue };
            if let Some(decl) = declaration_of(main, tree, &n)
                && !(decl.is_context_dependent && !n.id.is_null())
            {
                refresh_node(main, tree, node, decl);
            }
        }
    }
}

/// `update_individual_nodes` of node_tree_update.cc: once all is read, declarations that look at
/// the node or its tree are made again. Nodes of the others, added by steps, stay as they are.
pub(super) fn update_individual_nodes(main: &mut Main<'_>, tree: Tree) {
    for node in tree.nodes(main) {
        let decl = tree.node(main, node).and_then(|n| declaration_of(main, tree, &n));
        if let Some(decl) = decl.filter(|d| d.is_context_dependent) {
            refresh_node(main, tree, node, decl);
        }
    }
}
