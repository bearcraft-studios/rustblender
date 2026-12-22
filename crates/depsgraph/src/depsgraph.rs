// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/depsgraph/intern/depsgraph.hh, depsgraph.cc and
// node/deg_node_id.cc, deg_node_component.cc, deg_node_operation.cc (v5.3.1).

//! The graph itself: its nodes and relations, how they are added and found, and the evaluated
//! copies of the IDs in it.

use crate::node::*;
use crate::parts::Parts;
use blenkernel::bmain::{IdData, IdRef, Main};
use blenkernel::object_runtime::ObjectRuntime;
use dna::Ptr;
use rustc_hash::FxHashMap;
use std::any::Any;
use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, AtomicU32};
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

/// `eEvaluationMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvalMode {
    /// `DAG_EVAL_VIEWPORT`.
    Viewport,
    /// `DAG_EVAL_RENDER`.
    Render,
}

/// The names in a graph, each once.
#[derive(Debug, Default)]
pub struct Names {
    names: Vec<Arc<str>>,
    ids: FxHashMap<Arc<str>, NameId>,
}

impl Names {
    pub fn add(&mut self, name: &str) -> NameId {
        if name.is_empty() {
            return NameId(0);
        }
        if let Some(id) = self.ids.get(name) {
            return *id;
        }
        let name: Arc<str> = name.into();
        self.names.push(Arc::clone(&name));
        let id = NameId(self.names.len() as u32);
        self.ids.insert(name, id);
        id
    }

    /// The number of a name that is there.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<NameId> {
        if name.is_empty() { Some(NameId(0)) } else { self.ids.get(name).copied() }
    }

    #[must_use]
    pub fn get(&self, id: NameId) -> &str {
        (id.0 as usize).checked_sub(1).and_then(|i| self.names.get(i)).map_or("", |n| n)
    }

    fn clear(&mut self) {
        self.names.clear();
        self.ids.clear();
    }
}

/// The evaluated copy of an ID (`id_cow`).
pub struct EvalId {
    /// Its data: the original's until something writes to it.
    pub data: IdData,
    /// Made from the original at all (`deg_eval_copy_is_expanded`).
    pub is_expanded: bool,
    /// The count of the evaluation that copied it from the original last.
    pub copied_at: u64,
    /// Of objects.
    pub object: ObjectRuntime,
    /// What another part of the program keeps for an ID of its kind, until it is copied again.
    pub runtime: Option<Box<dyn Any + Send + Sync>>,
    /// The same for its animation.
    pub anim: Option<Box<dyn Any + Send + Sync>>,
}

impl EvalId {
    pub(crate) fn new(data: IdData) -> EvalId {
        EvalId { data, is_expanded: false, copied_at: 0, object: ObjectRuntime::default(), runtime: None, anim: None }
    }

    /// As it is now, to work with after the lock is given back; without what other parts keep in it. The
    /// data is shared.
    fn snapshot(&self) -> EvalId {
        let (data, object) = (self.data.clone(), self.object.clone());
        EvalId { data, is_expanded: self.is_expanded, copied_at: self.copied_at, object, runtime: None, anim: None }
    }
}

/// An evaluated ID while it is read.
pub type EvalRead<'g> = RwLockReadGuard<'g, EvalId>;

/// The dependency graph of a view layer.
pub struct Depsgraph {
    pub(crate) names: Names,
    pub id_nodes: Vec<IdNode>,
    pub components: Vec<ComponentNode>,
    /// In the order they were added.
    pub operations: Vec<OperationNode>,
    pub relations: Vec<Relation>,
    /// `OperationFlag`s by operation.
    pub(crate) op_flags: Vec<AtomicU32>,
    /// The evaluated copies by ID node.
    pub(crate) eval: Vec<RwLock<EvalId>>,
    /// The ID node by the place of the ID in the Main.
    node_of: Vec<u32>,
    /// Components with names by their ID node: bones, and the solvers of chains of them.
    named: FxHashMap<(u32, NodeType, NameId), u32>,
    /// Operations with names, and those past the first ones of their component.
    named_ops: FxHashMap<(u32, OperationCode, NameId, i32), u32>,
    /// The relations from the time source.
    pub(crate) first_time_out: u32,
    last_time_out: u32,
    pub(crate) is_time_tagged: bool,
    /// Relations that couldn't be added because one side isn't there. The original prints these.
    pub failed_relations: Vec<String>,

    pub scene: IdRef,
    pub view_layer: Ptr,
    pub mode: EvalMode,
    /// The scene's frame, and the time after its stretching.
    pub frame: f32,
    pub ctime: f32,
    /// Visibility of something in it is animated or driven.
    pub(crate) has_animated_visibility: bool,
    pub need_update_relations: bool,
    pub(crate) need_update_nodes_visibility: AtomicBool,
    pub(crate) need_tag_id_on_graph_visibility_update: bool,
    pub(crate) need_tag_id_on_graph_visibility_time_update: bool,
    /// The types of IDs with changes nobody looked at yet.
    pub(crate) id_type_updated: Vec<[u8; 2]>,
    pub(crate) id_type_updated_backup: Vec<[u8; 2]>,
    /// Operations that were tagged (`entry_tags`), each once.
    pub(crate) entry_tags: Vec<u32>,
    /// Every operation whose flag says that it needs an update, some more than once.
    pub(crate) dirty: Vec<u32>,
    /// What evaluates the copies is written back to the originals.
    pub is_active: bool,
    /// Hidden objects and modifiers aren't evaluated.
    pub use_visibility_optimization: bool,
    /// For the compositor and the sequencer: without bases.
    pub is_render_pipeline_depsgraph: bool,
    pub(crate) is_evaluating: bool,
    /// How often a graph was evaluated (`update_count`), the same counter for all graphs.
    pub update_count: u64,
    /// How many times it was built.
    pub build_count: u64,
    pub parts: Parts,
}

/// How many operations of a component are looked through before asking the table.
const PLAIN_OPS: usize = 16;

/// Adds to a list through relations.
fn link(first: &mut u32, last: &mut u32, relation: u32) -> u32 {
    if *first == NONE {
        *first = relation;
    }
    std::mem::replace(last, relation)
}

impl Depsgraph {
    /// `DEG_get_update_count`: another number once something was evaluated.
    #[must_use]
    pub fn update_count(&self) -> u64 {
        self.update_count
    }

    /// `DEG_graph_new`: an empty graph for a view layer. Its data comes with [`Depsgraph::build`].
    #[must_use]
    pub fn new(main: &Main, scene: IdRef, view_layer: Ptr, mode: EvalMode, parts: Parts) -> Depsgraph {
        let sc = main.own::<dna::Scene>(scene);
        Depsgraph {
            names: Names::default(),
            id_nodes: Vec::new(),
            components: Vec::new(),
            operations: Vec::new(),
            relations: Vec::new(),
            op_flags: Vec::new(),
            eval: Vec::new(),
            node_of: Vec::new(),
            named: FxHashMap::default(),
            named_ops: FxHashMap::default(),
            first_time_out: NONE,
            last_time_out: NONE,
            is_time_tagged: false,
            failed_relations: Vec::new(),
            scene,
            view_layer,
            mode,
            frame: sc.map_or(0.0, blenkernel::scene_time::scene_frame_get),
            ctime: sc.map_or(0.0, blenkernel::scene_time::scene_ctime_get),
            has_animated_visibility: false,
            need_update_relations: true,
            need_update_nodes_visibility: AtomicBool::new(true),
            need_tag_id_on_graph_visibility_update: true,
            need_tag_id_on_graph_visibility_time_update: false,
            id_type_updated: Vec::new(),
            id_type_updated_backup: Vec::new(),
            entry_tags: Vec::new(),
            dirty: Vec::new(),
            is_active: false,
            use_visibility_optimization: true,
            is_render_pipeline_depsgraph: false,
            is_evaluating: false,
            update_count: 0,
            build_count: 0,
            parts,
        }
    }

    /// `clear_all_nodes`. The evaluated copies are given back, by ID node.
    pub(crate) fn clear(&mut self) -> (Vec<IdNode>, Vec<RwLock<EvalId>>) {
        self.names.clear();
        self.components.clear();
        self.operations.clear();
        self.relations.clear();
        self.op_flags.clear();
        self.node_of.clear();
        self.named.clear();
        self.named_ops.clear();
        self.entry_tags.clear();
        self.dirty.clear();
        self.failed_relations.clear();
        (self.first_time_out, self.last_time_out) = (NONE, NONE);
        (std::mem::take(&mut self.id_nodes), std::mem::take(&mut self.eval))
    }

    /// `find_id_node`: the node of an original ID.
    #[must_use]
    pub fn find_id_node(&self, id: IdRef) -> Option<u32> {
        self.node_of.get(id.0 as usize).copied().filter(|n| *n != NONE)
    }

    /// Adds the node of an ID that has none, with its evaluated copy.
    pub(crate) fn push_id_node(&mut self, node: IdNode, eval: EvalId) -> u32 {
        let i = self.id_nodes.len() as u32;
        let at = node.id.0 as usize;
        if self.node_of.len() <= at {
            self.node_of.resize(at + 1, NONE);
        }
        if let Some(n) = self.node_of.get_mut(at) {
            *n = i;
        }
        self.id_nodes.push(node);
        self.eval.push(RwLock::new(eval));
        i
    }

    /// `IDNode::find_component`.
    #[must_use]
    pub fn find_component(&self, id_node: u32, kind: NodeType, name: &str) -> Option<u32> {
        if name.is_empty() {
            let unnamed = &self.id_nodes.get(id_node as usize)?.unnamed;
            return unnamed.get(kind as usize).copied().filter(|c| *c != NONE);
        }
        self.named.get(&(id_node, kind, self.names.find(name)?)).copied()
    }

    /// `IDNode::add_component`: the component, added if it isn't there.
    pub(crate) fn add_component(&mut self, id_node: u32, kind: NodeType, name: &str) -> u32 {
        if let Some(c) = self.find_component(id_node, kind, name) {
            return c;
        }
        let name = self.names.add(name);
        let c = self.components.len() as u32;
        self.components.push(ComponentNode {
            owner: id_node,
            kind,
            name,
            operations: Vec::new(),
            entry_operation: NONE,
            exit_operation: NONE,
            possibly_affects_visible_id: false,
            affects_visible_id: false,
            is_user_modified: false,
            state: ComponentState::None,
        });
        if let Some(node) = self.id_nodes.get_mut(id_node as usize) {
            node.components.push(c);
            if name == NameId(0)
                && let Some(slot) = node.unnamed.get_mut(kind as usize)
            {
                *slot = c;
            }
        }
        if name != NameId(0) {
            self.named.insert((id_node, kind, name), c);
        }
        c
    }

    /// `ComponentNode::find_operation`.
    #[must_use]
    pub fn find_operation(&self, component: u32, opcode: OperationCode, name: &str, name_tag: i32) -> Option<u32> {
        let ops = &self.components.get(component as usize)?.operations;
        if name.is_empty() && name_tag == -1 {
            let found = ops.iter().take(PLAIN_OPS).find(|op| {
                self.operations
                    .get(**op as usize)
                    .is_some_and(|o| o.opcode == opcode && o.name == NameId(0) && o.name_tag == -1)
            });
            if found.is_some() || ops.len() <= PLAIN_OPS {
                return found.copied();
            }
        }
        self.named_ops.get(&(component, opcode, self.names.find(name)?, name_tag)).copied()
    }

    /// `ComponentNode::add_operation`.
    pub(crate) fn add_operation(
        &mut self,
        component: u32,
        opcode: OperationCode,
        evaluate: EvalOp,
        name: &str,
        name_tag: i32,
    ) -> u32 {
        let name = self.names.add(name);
        let i = self.operations.len() as u32;
        self.operations.push(OperationNode {
            owner: component,
            opcode,
            name,
            name_tag,
            evaluate,
            first_in: NONE,
            last_in: NONE,
            first_out: NONE,
            last_out: NONE,
        });
        self.op_flags.push(AtomicU32::new(0));
        if let Some(c) = self.components.get_mut(component as usize) {
            if name != NameId(0) || name_tag != -1 || c.operations.len() >= PLAIN_OPS {
                self.named_ops.insert((component, opcode, name, name_tag), i);
            }
            c.operations.push(i);
        }
        i
    }

    /// `add_new_relation`. `from` is [`NONE`] for the time source.
    pub(crate) fn add_new_relation(&mut self, from: u32, to: u32, name: Cow<'static, str>, flag: u32) -> u32 {
        if flag & relation_flag::CHECK_BEFORE_ADD != 0
            && let Some(r) = self.check_nodes_connected(from, to, &name)
        {
            if let Some(r) = self.relations.get_mut(r as usize) {
                r.flag |= flag;
            }
            return r;
        }
        let i = self.relations.len() as u32;
        self.relations.push(Relation { from, to, name, flag, next_out: NONE, next_in: NONE, is_removed: false });
        let before = match self.operations.get_mut(from as usize) {
            Some(op) => link(&mut op.first_out, &mut op.last_out, i),
            None => link(&mut self.first_time_out, &mut self.last_time_out, i),
        };
        if let Some(r) = self.relations.get_mut(before as usize) {
            r.next_out = i;
        }
        if let Some(op) = self.operations.get_mut(to as usize) {
            let before = link(&mut op.first_in, &mut op.last_in, i);
            if let Some(r) = self.relations.get_mut(before as usize) {
                r.next_in = i;
            }
        }
        i
    }

    /// `check_nodes_connected`.
    fn check_nodes_connected(&self, from: u32, to: u32, name: &str) -> Option<u32> {
        // The shorter list of the two would do, but the first one found counts.
        self.outlinks(from).find(|(_, r)| r.to == to && r.name == name).map(|(i, _)| i)
    }

    fn links(&self, first: u32, next: impl Fn(&Relation) -> u32) -> impl Iterator<Item = (u32, &Relation)> {
        let mut i = first;
        std::iter::from_fn(move || {
            let r = self.relations.get(i as usize)?;
            let this = i;
            i = next(r);
            Some((this, r))
        })
        .filter(|(_, r)| !r.is_removed)
    }

    /// The relations to what depends on an operation, or on the time ([`NONE`]).
    pub fn outlinks(&self, op: u32) -> impl Iterator<Item = (u32, &Relation)> {
        let first = self.operations.get(op as usize).map_or(self.first_time_out, |op| op.first_out);
        self.links(first, |r| r.next_out)
    }

    /// The relations from what an operation depends on.
    pub fn inlinks(&self, op: u32) -> impl Iterator<Item = (u32, &Relation)> {
        self.links(self.operations.get(op as usize).map_or(NONE, |op| op.first_in), |r| r.next_in)
    }

    /// The components of an ID in the order the original's table of them gives them back.
    pub(crate) fn components_in_map_order(&self, id_node: u32) -> Vec<u32> {
        let comps = self.id_nodes.get(id_node as usize).map_or(&[][..], |n| &n.components);
        let hashes: Vec<u64> = comps
            .iter()
            .map(|c| self.component(*c).map_or(0, |c| component_hash(c.kind, self.names.get(c.name))))
            .collect();
        map_order(&hashes).into_iter().filter_map(|i| comps.get(i as usize).copied()).collect()
    }

    /// The operations of a component, the same way.
    pub(crate) fn operations_in_map_order(&self, component: u32) -> Vec<u32> {
        let ops = self.component(component).map_or(&[][..], |c| &c.operations);
        if let [_] | [] = ops {
            return ops.to_vec();
        }
        let hashes: Vec<u64> = ops
            .iter()
            .map(|op| self.operation(*op).map_or(0, |o| operation_hash(o.opcode, o.name_tag, self.names.get(o.name))))
            .collect();
        map_order(&hashes).into_iter().filter_map(|i| ops.get(i as usize).copied()).collect()
    }

    #[must_use]
    pub fn operation(&self, op: u32) -> Option<&OperationNode> {
        self.operations.get(op as usize)
    }

    #[must_use]
    pub fn component(&self, component: u32) -> Option<&ComponentNode> {
        self.components.get(component as usize)
    }

    /// The component of an operation.
    #[must_use]
    pub fn component_of(&self, op: u32) -> Option<&ComponentNode> {
        self.component(self.operation(op)?.owner)
    }

    /// The ID node of an operation.
    #[must_use]
    pub fn id_node_of(&self, op: u32) -> Option<u32> {
        self.component_of(op).map(|c| c.owner)
    }

    #[must_use]
    pub fn name(&self, id: NameId) -> &str {
        self.names.get(id)
    }

    /// `OperationFlag`s of an operation.
    #[must_use]
    pub fn op_flag(&self, op: u32) -> u32 {
        self.op_flags.get(op as usize).map_or(0, |f| f.load(std::sync::atomic::Ordering::Relaxed))
    }

    pub(crate) fn set_op_flag(&self, op: u32, set: u32, clear: u32) {
        if let Some(f) = self.op_flags.get(op as usize) {
            use std::sync::atomic::Ordering::Relaxed;
            f.store((f.load(Relaxed) & !clear) | set, Relaxed);
        }
    }

    /// Marks an operation as to be updated.
    pub(crate) fn set_needs_update(&mut self, op: u32, more: u32) {
        if self.op_flag(op) & op_flag::NEEDS_UPDATE == 0 {
            self.dirty.push(op);
        }
        self.set_op_flag(op, op_flag::NEEDS_UPDATE | more, 0);
    }

    /// The evaluated copy of an ID node, for reading.
    #[must_use]
    pub fn eval(&self, id_node: u32) -> Option<EvalRead<'_>> {
        self.eval.get(id_node as usize).map(|e| e.read().unwrap_or_else(PoisonError::into_inner))
    }

    pub(crate) fn eval_mut(&self, id_node: u32) -> Option<RwLockWriteGuard<'_, EvalId>> {
        self.eval.get(id_node as usize).map(|e| e.write().unwrap_or_else(PoisonError::into_inner))
    }

    /// [`EvalId::snapshot`] of an ID node: what steps of the evaluation read that do more than look something
    /// up.
    pub(crate) fn eval_snapshot(&self, id_node: u32) -> Option<EvalId> {
        self.eval(id_node).map(|e| e.snapshot())
    }

    /// [`Self::eval_snapshot`] of an original ID.
    pub(crate) fn evaluated_snapshot(&self, id: IdRef) -> Option<EvalId> {
        self.eval_snapshot(self.find_id_node(id)?)
    }

    /// The evaluated copy of an original ID (`DEG_get_evaluated`).
    #[must_use]
    pub fn evaluated(&self, id: IdRef) -> Option<EvalRead<'_>> {
        self.eval(self.find_id_node(id)?)
    }
}
