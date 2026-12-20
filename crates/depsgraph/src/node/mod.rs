// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/depsgraph/intern/node/deg_node.hh, deg_node_id.hh,
// deg_node_component.hh, deg_node_component.cc, deg_node_operation.hh and the hash map order of
// source/blender/blenlib/BLI_map.hh (v5.3.1).

//! The nodes of the graph: IDs, their components and the operations in those.
//!
//! The original's nodes are objects with pointers to each other. Here each kind is in a list of its
//! own in the graph and nodes are numbers; what an operation does is a value ([`EvalOp`]) instead of a
//! function object.

mod types;

pub use types::*;

use blenkernel::bmain::IdRef;
use std::borrow::Cow;
use std::sync::atomic::AtomicBool;

/// No node, no relation.
pub const NONE: u32 = u32::MAX;

/// A name in the graph ([`super::Names`]); 0 is the empty one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct NameId(pub u32);

/// `eDepsNode_LinkedState_Type`: how an ID came into the graph. The later ones win.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LinkedState {
    /// By something that uses it.
    Indirectly,
    /// By a background scene (`Scene.set`).
    ViaSet,
    /// By the view layer.
    Directly,
}

/// `DEGCustomDataMeshMasks`: the custom data that others need of an evaluated mesh, by domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CustomDataMasks {
    pub vert: u64,
    pub edge: u64,
    pub face: u64,
    pub loop_: u64,
    pub poly: u64,
}

impl std::ops::BitOrAssign for CustomDataMasks {
    fn bitor_assign(&mut self, o: CustomDataMasks) {
        self.vert |= o.vert;
        self.edge |= o.edge;
        self.face |= o.face;
        self.loop_ |= o.loop_;
        self.poly |= o.poly;
    }
}

/// `IDNode`.
#[derive(Debug)]
pub struct IdNode {
    pub id: IdRef,
    pub session_uid: u32,
    /// The two letters of its type.
    pub code: [u8; 2],
    /// Its components, in the order they were added.
    pub components: Vec<u32>,
    /// Those without a name, by type.
    pub(crate) unnamed: [u32; NUM_NODE_TYPES],
    /// `DAG_EVAL_NEED_*`: what others need of its evaluation.
    pub eval_flags: u32,
    pub previous_eval_flags: u32,
    pub customdata_masks: CustomDataMasks,
    pub previous_customdata_masks: CustomDataMasks,
    pub linked_state: LinkedState,
    /// It may be seen, as far as that was known when the graph was built.
    pub is_visible_on_build: bool,
    /// It is seen at the present time: hiding can be animated.
    pub is_enabled_on_eval: AtomicBool,
    /// Evaluated after all others, on one thread: metaballs, and what simulates between frames.
    pub is_single_threaded: bool,
    pub is_collection_fully_expanded: bool,
    pub has_base: bool,
    pub is_user_modified: bool,
    /// The copy was asked for, not only what needs one before it is updated.
    pub is_cow_explicitly_tagged: bool,
    /// The types of components (one bit each) that something visible needs.
    pub visible_components_mask: u64,
    pub previously_visible_components_mask: u64,
    /// `id_cow->recalc`: what changed in the evaluated ID since somebody looked.
    pub recalc: u32,
    pub recalc_backup: u32,
    pub(crate) is_modified: bool,
}

impl IdNode {
    /// `IDNode::init`.
    pub(crate) fn new(id: IdRef, session_uid: u32, code: [u8; 2]) -> IdNode {
        IdNode {
            id,
            session_uid,
            code,
            components: Vec::new(),
            unnamed: [NONE; NUM_NODE_TYPES],
            eval_flags: 0,
            previous_eval_flags: 0,
            customdata_masks: CustomDataMasks::default(),
            previous_customdata_masks: CustomDataMasks::default(),
            linked_state: LinkedState::Indirectly,
            is_visible_on_build: true,
            is_enabled_on_eval: AtomicBool::new(true),
            is_single_threaded: false,
            is_collection_fully_expanded: false,
            has_base: false,
            is_user_modified: false,
            is_cow_explicitly_tagged: false,
            visible_components_mask: 0,
            previously_visible_components_mask: 0,
            recalc: 0,
            recalc_backup: 0,
            is_modified: false,
        }
    }
}

/// `ComponentNode`.
#[derive(Debug)]
pub struct ComponentNode {
    /// The ID node.
    pub owner: u32,
    pub kind: NodeType,
    /// The bone, for bones; the first bone of the chains, for solvers.
    pub name: NameId,
    /// In the order they were added.
    pub operations: Vec<u32>,
    pub entry_operation: u32,
    pub exit_operation: u32,
    /// Something that may be visible depends on it.
    pub possibly_affects_visible_id: bool,
    /// Something visible depends on it now.
    pub affects_visible_id: bool,
    pub is_user_modified: bool,
    pub(crate) state: ComponentState,
}

/// What flushing did with a component.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ComponentState {
    None,
    Scheduled,
    Done,
}

impl ComponentNode {
    /// `get_entry_operation`.
    #[must_use]
    pub fn entry(&self) -> Option<u32> {
        match (self.entry_operation, self.operations.as_slice()) {
            (NONE, [one]) => Some(*one),
            (NONE, _) => None,
            (op, _) => Some(op),
        }
    }

    /// `get_exit_operation`.
    #[must_use]
    pub fn exit(&self) -> Option<u32> {
        match (self.exit_operation, self.operations.as_slice()) {
            (NONE, [one]) => Some(*one),
            (NONE, _) => None,
            (op, _) => Some(op),
        }
    }
}

/// `OperationFlag`.
pub mod op_flag {
    /// Needs to be evaluated.
    pub const NEEDS_UPDATE: u32 = 1 << 0;
    /// Was tagged itself.
    pub const DIRECTLY_MODIFIED: u32 = 1 << 1;
    /// Is to be evaluated because of something the user did.
    pub const USER_MODIFIED: u32 = 1 << 2;
    /// Stays, though it does nothing and nothing needs it.
    pub const PINNED: u32 = 1 << 3;
    /// Visibility depends on it.
    pub const AFFECTS_VISIBILITY: u32 = 1 << 4;
    /// Isn't evaluated for now.
    pub const MUTE: u32 = 1 << 5;
    /// It is in the graph's list of tagged operations.
    pub(crate) const IN_ENTRY_TAGS: u32 = 1 << 8;
    /// What is passed on along the relations.
    pub const FLUSH: u32 = USER_MODIFIED;
    /// What an evaluation clears.
    pub const CLEAR_ON_EVAL: u32 = DIRECTLY_MODIFIED | NEEDS_UPDATE | USER_MODIFIED;
}

/// What an operation does when it is evaluated, after the callbacks of `deg_builder_nodes*.cc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvalOp {
    /// Nothing: it only ties others together.
    Noop,
    /// A callback that has nothing to do in the original either.
    Nothing,
    CreateEvalCopy,
    ObjectNodeVisibility,
    ObjectModifiersModeVisibility,
    /// Tells a nodes modifier, by its place in the stack, whether the user changed something.
    NodesModifierUserModified(u32),
    ObjectLocalTransform,
    /// With the parent.
    ObjectParent(IdRef),
    ObjectConstraints,
    ObjectTransformFinal,
    ObjectPointCacheReset,
    ObjectLightLinking,
    ObjectShading,
    /// With the place of the base among those in the graph.
    ObjectBaseFlags {
        scene: IdRef,
        base: u32,
        from_set: bool,
    },
    ObjectSyncToOriginal,
    ObjectGeometry,
    ObjectSelectUpdate,
    ObjectDataSelectUpdate,
    /// `BKE_animsys_eval_animdata`.
    Animdata,
    DriverUnshare,
    /// A driver by its place in the list.
    Driver(u32),
    ImageAnimation,
    PropertiesCopy,
    World,
    Light,
    Material,
    Texture,
    NodeTreeGeometryPreprocess,
    ViewLayer,
    RigidBodyRebuild,
    RigidBodySimulation,
    RigidBodySyncTransforms,
    ParticleSystemInit,
    ParticleSettingsReset,
    MeshGeometry,
    CurveGeometry,
    LatticeGeometry,
    VolumeGeometry,
    GreasePencilGeometry,
    CacheFile,
    MaskAnimation,
    MaskUpdate,
    MovieClip,
    Sound,
    AudioVolume,
    SequencerStrips,
    PoseInit,
    PoseInitIk,
    PoseCleanup,
    PoseDone,
    /// With the first bone of the chains.
    PoseIk(u32),
    PoseSplineIk(u32),
    /// With the bone's place in the pose, as the ones below.
    PoseBone(u32),
    PoseBoneDone(u32),
    PoseBoneConstraints(u32),
    PoseBoneSegments(u32),
}

/// `OperationNode`. The relations are lists through [`Relation::next_in`] and [`Relation::next_out`].
#[derive(Debug)]
pub struct OperationNode {
    /// The component node.
    pub owner: u32,
    pub opcode: OperationCode,
    pub name: NameId,
    /// Tells operations with one name apart: an index in an array property; -1 for none.
    pub name_tag: i32,
    pub evaluate: EvalOp,
    pub(crate) first_in: u32,
    pub(crate) last_in: u32,
    pub(crate) first_out: u32,
    pub(crate) last_out: u32,
}

/// `RelationFlag`.
pub mod relation_flag {
    /// Would close a cycle; doesn't count when evaluating.
    pub const CYCLIC: u32 = 1 << 0;
    /// Updates don't go along it.
    pub const NO_FLUSH: u32 = 1 << 1;
    /// Only updates by the user go along it.
    pub const FLUSH_USER_EDIT_ONLY: u32 = 1 << 2;
    /// Stays when cycles are broken.
    pub const GODMODE: u32 = 1 << 4;
    /// Isn't added when there is one with the same name.
    pub const CHECK_BEFORE_ADD: u32 = 1 << 5;
    /// Says nothing about visibility.
    pub const NO_VISIBILITY_CHANGE: u32 = 1 << 6;
}

/// `Relation`: `to` is evaluated after `from`.
#[derive(Debug)]
pub struct Relation {
    /// [`NONE`] for the time.
    pub from: u32,
    pub to: u32,
    pub name: Cow<'static, str>,
    pub flag: u32,
    pub(crate) next_out: u32,
    pub(crate) next_in: u32,
    pub(crate) is_removed: bool,
}

/// `hash_string`, as `BLI_hash.hh` hashes strings (`char` is unsigned there).
fn hash_string(s: &str) -> u64 {
    s.bytes().fold(5381u64, |h, c| h.wrapping_mul(33).wrapping_add(u64::from(c)))
}

/// The hash of `ComponentIDKey`.
pub(crate) fn component_hash(kind: NodeType, name: &str) -> u64 {
    kind as u64 ^ hash_string(name).wrapping_mul(19_349_669)
}

/// The hash of `OperationIDKey`.
pub(crate) fn operation_hash(opcode: OperationCode, name_tag: i32, name: &str) -> u64 {
    opcode as u64 ^ (i64::from(name_tag) as u64).wrapping_mul(19_349_669) ^ hash_string(name).wrapping_mul(83_492_791)
}

/// The order in which the original's `Map` gives its values back, for keys with these hashes, added
/// in this order. It decides which relation is dropped when things depend on each other in a circle.
pub(crate) fn map_order(hashes: &[u64]) -> Vec<u32> {
    // Four slots at first, doubled when half of them are taken; moved in the order of the slots.
    let mut slots: Vec<u32> = Vec::new();
    let put = |slots: &mut Vec<u32>, i: u32, hash: u64| {
        let mask = (slots.len() as u64).wrapping_sub(1);
        let (mut h, mut perturb) = (hash, hash);
        // Every slot is tried in the end, and half of them are free.
        loop {
            match slots.get_mut((h & mask) as usize) {
                Some(slot) if *slot == NONE => {
                    *slot = i;
                    return;
                }
                Some(_) => {}
                None => return,
            }
            perturb >>= 5;
            h = h.wrapping_mul(5).wrapping_add(1).wrapping_add(perturb);
        }
    };
    for (i, hash) in hashes.iter().enumerate() {
        if i >= slots.len() / 2 {
            let total = ((i + 1).max(i * 2) * 2).next_power_of_two().max(4);
            let old = std::mem::replace(&mut slots, vec![NONE; total]);
            for k in old.into_iter().filter(|k| *k != NONE) {
                put(&mut slots, k, hashes.get(k as usize).copied().unwrap_or(0));
            }
        }
        put(&mut slots, i as u32, *hash);
    }
    slots.retain(|k| *k != NONE);
    slots
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_give_back_every_value_once() {
        for n in [0usize, 1, 2, 3, 4, 5, 9, 40, 1000] {
            let hashes: Vec<u64> = (0..n).map(|i| hash_string(&format!("Bone.{i}"))).collect();
            let mut order = map_order(&hashes);
            order.sort_unstable();
            assert_eq!(order, (0..n as u32).collect::<Vec<_>>());
        }
        // Small numbers are their own hashes: slots 0 to 3 for two of them, 0 to 7 for four.
        assert_eq!(map_order(&[2, 1]), [1, 0]);
        assert_eq!(map_order(&[6, 1, 3]), [1, 2, 0]);
    }

    #[test]
    fn characters_above_127_count_as_positive() {
        assert_eq!(hash_string("\u{e9}"), (5381 * 33 + 0xc3) * 33 + 0xa9);
    }
}
