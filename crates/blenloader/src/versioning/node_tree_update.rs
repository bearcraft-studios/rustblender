// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from `NodeTreeMainUpdater::update_tree` of
// source/blender/blenkernel/intern/node_tree_update.cc (the parts whose results are stored in the
// tree), the topological sort of source/blender/blenkernel/intern/node_runtime.cc, and the
// `validate_link` of node_shader_tree.cc, node_geometry_tree.cc and node_composite_tree.cc in
// source/blender/nodes (v5.3.1).

//! What the original updates in every node tree once a file is read (`node_tree_update_all_new`):
//! nodes added while versioning get the sockets of their types, inputs remember their first link,
//! sockets whether they are linked, and links whether they are valid.
//!
//! Not ported, as they need the node types: links that are invalid because of a conflict of menus,
//! of zones, of structure types (fields, grids) or of lighting nodes. In trees that can have those,
//! a link the file calls invalid stays so.

use super::enums as e;
use super::node_socket::update_individual_nodes;
use super::nodes::{InOut, Tree, all_trees};
use crate::bmain::Main;
use dna::{Ptr, bNodeLink, bNodeSocket};
use rustc_hash::{FxHashMap, FxHashSet};

/// The two nodes of each kind of zone (`bNodeZoneType`).
const ZONES: [(&str, &str); 4] = [
    ("GeometryNodeSimulationInput", "GeometryNodeSimulationOutput"),
    ("GeometryNodeRepeatInput", "GeometryNodeRepeatOutput"),
    ("GeometryNodeForeachGeometryElementInput", "GeometryNodeForeachGeometryElementOutput"),
    ("NodeClosureInput", "NodeClosureOutput"),
];

/// Links of nodes that need more than the types of their sockets to be valid (`is_lighting_node`).
const LIGHTING: [i32; 6] = [
    e::SH_NODE_LIGHT_ACCUMULATION,
    e::SH_NODE_LIGHT_INFO,
    e::SH_NODE_LIGHT_EVALUATION,
    e::SH_NODE_SHADOW_RAYCAST,
    e::SH_NODE_ATTRIBUTE,
    e::SH_NODE_VECT_TRANSFORM,
];

/// A link of the topology cache: its block, the nodes it joins by index, and whether both its
/// sockets are available.
struct Link {
    block: usize,
    from: usize,
    to: usize,
    from_sock: usize,
    to_sock: usize,
    available: bool,
}

/// `bNodeTreeRuntime`'s topology cache, as far as it is needed.
struct Topology {
    links: Vec<Link>,
    /// Of each node, its inputs, and of each input its links (as indices), those into one that takes
    /// many in the order of the node.
    inputs: Vec<Vec<(usize, Vec<usize>)>>,
    outputs: Vec<Vec<usize>>,
    /// The node a zone's output waits for without a link (`get_implicit_origin_nodes`).
    implicit_origins: Vec<Vec<usize>>,
}

impl Topology {
    fn new(main: &Main<'_>, tree: Tree) -> Topology {
        let nodes = tree.nodes(main);
        let node_at: FxHashMap<usize, usize> = nodes.iter().enumerate().map(|(i, &n)| (n, i)).collect();
        let mut into: FxHashMap<usize, Vec<usize>> = FxHashMap::default();
        let mut links = Vec::new();
        let available =
            |s: usize| main.get::<bNodeSocket>(s, 0).is_some_and(|s| i32::from(s.flag) & e::SOCK_UNAVAIL == 0);
        for block in tree.links(main) {
            let Some((from, to)) = tree.link_from(main, block).zip(tree.link_to(main, block)) else { continue };
            let (Some(&f), Some(&t)) = (node_at.get(&from.0), node_at.get(&to.0)) else { continue };
            into.entry(to.1).or_default().push(links.len());
            links.push(Link {
                block,
                from: f,
                to: t,
                from_sock: from.1,
                to_sock: to.1,
                available: available(from.1) && available(to.1),
            });
        }
        let mut inputs = Vec::with_capacity(nodes.len());
        let mut outputs = Vec::with_capacity(nodes.len());
        for &node in &nodes {
            let mut list = Vec::new();
            for s in tree.sockets(main, node, InOut::In) {
                let mut own = into.remove(&s).unwrap_or_default();
                if main.get::<bNodeSocket>(s, 0).is_some_and(|s| i32::from(s.flag) & e::SOCK_MULTI_INPUT != 0) {
                    let sort_id = |&l: &usize| {
                        let link = links.get(l).and_then(|l| main.get::<bNodeLink>(l.block, 0));
                        core::cmp::Reverse(link.map_or(0, |l| l.multi_input_sort_id))
                    };
                    own.sort_by_key(sort_id);
                }
                list.push((s, own));
            }
            inputs.push(list);
            outputs.push(tree.sockets(main, node, InOut::Out));
        }
        let read: Vec<Option<dna::bNode>> = nodes.iter().map(|&n| tree.node(main, n)).collect();
        let is = |n: &Option<dna::bNode>, idname: &str| n.as_ref().is_some_and(|n| dna::str_of(&n.idname) == idname);
        let implicit_origins = read
            .iter()
            .map(|n| {
                let Some((input, _)) = ZONES.iter().find(|(_, output)| is(n, output)) else { return Vec::new() };
                let identifier = n.as_ref().map(|n| n.identifier);
                let pairs = |other: &Option<dna::bNode>| {
                    // The storage of every zone's input starts with the identifier of its output.
                    let storage = other.as_ref().and_then(|o| main.resolve(tree.owner, o.storage));
                    let id = storage.and_then(|b| <[u8; 4]>::try_from(main.data(b).get(..4)?).ok());
                    is(other, input) && id.map(i32::from_le_bytes) == identifier
                };
                read.iter().enumerate().filter(|(_, o)| pairs(o)).map(|(i, _)| i).collect()
            })
            .collect();
        Topology { links, inputs, outputs, implicit_origins }
    }

    /// `update_toposort` from left to right: the place of each node in the order.
    fn toposort(&self) -> Vec<usize> {
        let count = self.inputs.len();
        let mut sort = Toposort { of: self, done: vec![false; count], stacked: vec![false; count], order: Vec::new() };
        let mut has_linked_output = vec![false; count];
        for l in self.links.iter().filter(|l| l.available) {
            if let Some(h) = has_linked_output.get_mut(l.from) {
                *h = true;
            }
        }
        for (node, linked) in has_linked_output.iter().enumerate() {
            if !linked {
                sort.sort_from(node);
            }
        }
        // What is left stands in a loop.
        for node in 0..count {
            sort.sort_from(node);
        }
        let mut place = vec![0; count];
        for (i, &node) in sort.order.iter().enumerate() {
            if let Some(p) = place.get_mut(node) {
                *p = i;
            }
        }
        place
    }

    /// The nodes linked into a node, in the order the sort looks at them.
    fn origins(&self, node: usize) -> Vec<usize> {
        let links = self.inputs.get(node).into_iter().flatten().flat_map(|(_, links)| links);
        links.filter_map(|&l| self.links.get(l)).filter(|l| l.available).map(|l| l.from).collect()
    }
}

/// A node on the stack of the sort: the nodes linked into it and those of its zone, each with how
/// far it was looked at.
struct Item {
    node: usize,
    linked: (Vec<usize>, usize),
    implicit: (Vec<usize>, usize),
}

struct Toposort<'t> {
    of: &'t Topology,
    done: Vec<bool>,
    stacked: Vec<bool>,
    order: Vec<usize>,
}

impl Toposort<'_> {
    fn item(&mut self, node: usize) -> Item {
        if let Some(s) = self.stacked.get_mut(node) {
            *s = true;
        }
        let implicit = self.of.implicit_origins.get(node).cloned().unwrap_or_default();
        Item { node, linked: (self.of.origins(node), 0), implicit: (implicit, 0) }
    }

    /// The first node of a list that is not done, unless it is on the stack: that is a loop, and as
    /// in the original the nodes after it are not looked at.
    fn next(&self, (nodes, at): &mut (Vec<usize>, usize)) -> Option<usize> {
        let is = |list: &[bool], n: usize| list.get(n).copied().unwrap_or(true);
        while let Some(&n) = nodes.get(*at) {
            if !is(&self.done, n) {
                return (!is(&self.stacked, n)).then_some(n);
            }
            *at += 1;
        }
        None
    }

    /// `toposort_from_start_node`.
    fn sort_from(&mut self, start: usize) {
        if self.done.get(start).copied().unwrap_or(true) {
            return;
        }
        let mut stack = vec![self.item(start)];
        while let Some(mut item) = stack.pop() {
            let next = self.next(&mut item.linked).or_else(|| self.next(&mut item.implicit));
            if let Some(n) = next {
                let pushed = self.item(n);
                stack.extend([item, pushed]);
                continue;
            }
            if let (Some(d), Some(s)) = (self.done.get_mut(item.node), self.stacked.get_mut(item.node)) {
                (*d, *s) = (true, false);
            }
            self.order.push(item.node);
        }
    }
}

/// `bNodeTreeType::validate_link`: whether a value of one type can go into an input of another.
fn validate_link(tree_type: i32, from: i32, to: i32) -> bool {
    use e::{
        SOCK_BOOLEAN as BOOLEAN, SOCK_BUNDLE as BUNDLE, SOCK_CLOSURE as CLOSURE, SOCK_FLOAT as FLOAT, SOCK_INT as INT,
        SOCK_INT_VECTOR as INT_VECTOR, SOCK_MATRIX as MATRIX, SOCK_MENU as MENU, SOCK_RGBA as RGBA,
        SOCK_ROTATION as ROTATION, SOCK_SHADER as SHADER, SOCK_STRING as STRING, SOCK_VECTOR as VECTOR,
    };
    let converts = |basic: &[i32]| {
        from == to
            || basic.contains(&from) && basic.contains(&to)
            || matches!((from, to), (FLOAT | VECTOR | MATRIX, ROTATION) | (ROTATION, MATRIX | VECTOR))
    };
    match tree_type {
        e::NTREE_SHADER => {
            // Shaders go into nothing else; the other way around is an emission.
            let own = |t: i32| matches!(t, SHADER | BUNDLE | CLOSURE | MENU | STRING);
            from == to || !own(from) && (to == SHADER || !own(to))
        }
        e::NTREE_GEOMETRY => converts(&[FLOAT, VECTOR, RGBA, BOOLEAN, INT]),
        e::NTREE_COMPOSIT => converts(&[FLOAT, VECTOR, INT_VECTOR, RGBA, BOOLEAN, INT]),
        _ => true,
    }
}

/// `update_socket_link_and_use`: every input remembers its first link, every socket whether it is
/// linked.
fn update_socket_link_and_use(main: &mut Main<'_>, topology: &Topology) {
    let linked: FxHashSet<usize> = topology.links.iter().flat_map(|l| [l.from_sock, l.to_sock]).collect();
    let set = |main: &mut Main<'_>, sock: usize, link: Option<Ptr>| {
        let Some(old) = main.get::<bNodeSocket>(sock, 0) else { return };
        let mut new = old;
        new.flag &= !(e::SOCK_IS_LINKED as i16);
        if linked.contains(&sock) {
            new.flag |= e::SOCK_IS_LINKED as i16;
        }
        if let Some(link) = link {
            new.link = link;
        }
        // Only what changes is written: most trees are as they should be.
        if new.flag != old.flag || new.link != old.link {
            main.modify::<bNodeSocket>(sock, 0, |s| *s = new);
        }
    };
    for (sock, links) in topology.inputs.iter().flatten() {
        let first = links.first().and_then(|&l| topology.links.get(l));
        let link = first.map_or(Ptr::NULL, |l| main.address(l.block));
        set(main, *sock, Some(link));
    }
    for &sock in topology.outputs.iter().flatten() {
        set(main, sock, None);
    }
}

/// `update_link_validation`.
fn update_link_validation(main: &mut Main<'_>, tree: Tree, topology: &Topology) {
    let place = topology.toposort();
    let at = |node: usize| place.get(node).copied().unwrap_or(0);
    let kind = tree.kind(main);
    let nodes = tree.nodes(main);
    for l in &topology.links {
        let Some(link) = main.get::<bNodeLink>(l.block, 0) else { continue };
        let ty = |s: usize| main.get::<bNodeSocket>(s, 0).map_or(e::SOCK_CUSTOM, |s| i32::from(s.r#type));
        let valid = l.available && at(l.from) <= at(l.to) && validate_link(kind, ty(l.from_sock), ty(l.to_sock));
        // What the file says stands where it can have reasons that are not looked for here.
        let was = link.flag & e::NODE_LINK_VALID != 0;
        let other_reasons = matches!(kind, e::NTREE_GEOMETRY | e::NTREE_COMPOSIT)
            || nodes.get(l.from).is_some_and(|&n| LIGHTING.contains(&tree.node_type(main, n)));
        let valid = valid && (was || !other_reasons || main.is_added(l.block));
        if valid != was {
            main.modify::<bNodeLink>(l.block, 0, |l| l.flag ^= e::NODE_LINK_VALID);
        }
    }
}

/// `node_tree_update_all_new`, as every tree of a file just read is new.
pub(super) fn node_tree_update_all_new(main: &mut Main<'_>) {
    for tree in all_trees(main) {
        update_individual_nodes(main, tree);
        let topology = Topology::new(main, tree);
        update_socket_link_and_use(main, &topology);
        update_link_validation(main, tree, &topology);
    }
}
