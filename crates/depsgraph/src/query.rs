// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/depsgraph/intern/depsgraph_query.cc, the ID iterator of
// depsgraph_query_iter.cc and the updates of source/blender/makesrna/intern/rna_depsgraph.cc (v5.3.1).

//! Asking a graph about its evaluated IDs and what changed in them.

use crate::depsgraph::Depsgraph;
use crate::node::{IdNode, NodeType};
use blenkernel::bmain::{IdRef, Main};
use blenkernel::dna_enums::*;
use dna::Object;

/// `DepsgraphUpdate`: an ID that changed since [`Depsgraph::ids_clear_recalc`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Update {
    pub id: IdRef,
    pub is_updated_transform: bool,
    pub is_updated_geometry: bool,
    pub is_updated_shading: bool,
}

impl Depsgraph {
    /// `DEG_id_type_updated`: whether an ID of a type changed.
    #[must_use]
    pub fn id_type_updated(&self, code: [u8; 2]) -> bool {
        self.id_type_updated.contains(&code)
    }

    fn node(&self, id: IdRef) -> Option<&IdNode> {
        self.id_nodes.get(self.find_id_node(id)? as usize)
    }

    /// `IDRecalcFlag`s of an evaluated ID: what changed in it.
    #[must_use]
    pub fn id_recalc(&self, id: IdRef) -> u32 {
        self.node(id).map_or(0, |n| n.recalc)
    }

    /// `DEG_get_eval_flags_for_id`: what others need of an ID's evaluation.
    #[must_use]
    pub fn eval_flags(&self, id: IdRef) -> u32 {
        self.node(id).map_or(0, |n| n.eval_flags)
    }

    /// `DEG_get_customdata_mask_for_object`.
    #[must_use]
    pub fn customdata_masks(&self, id: IdRef) -> crate::node::CustomDataMasks {
        self.node(id).map(|n| n.customdata_masks).unwrap_or_default()
    }

    /// `DEG_is_fully_evaluated`: nothing waits to be evaluated.
    #[must_use]
    pub fn is_fully_evaluated(&self) -> bool {
        !self.need_update_relations && self.entry_tags.is_empty()
    }

    /// `DEG_id_is_fully_evaluated`, for all of an ID or one component.
    #[must_use]
    pub fn id_is_evaluated(&self, id: IdRef, kind: Option<NodeType>) -> bool {
        let Some(node) = self.node(id) else { return false };
        let comps = node.components.iter().filter_map(|c| self.component(*c));
        comps
            .filter(|c| kind.is_none_or(|k| c.kind == k))
            .all(|c| c.operations.iter().all(|op| self.op_flag(*op) & crate::node::op_flag::NEEDS_UPDATE == 0))
    }

    /// `Depsgraph.ids` in Python, `DEG_iterator_ids_*`: the IDs in the graph that may be seen.
    pub fn visible_ids(&self) -> impl Iterator<Item = IdRef> + '_ {
        self.id_nodes.iter().filter(|n| n.is_visible_on_build).map(|n| n.id)
    }

    /// `Depsgraph.updates` in Python: the IDs that changed, in the order of the graph.
    #[must_use]
    pub fn updates(&self, main: &Main) -> Vec<Update> {
        let mut out = Vec::new();
        if self.id_type_updated.is_empty() {
            return out;
        }
        for node in &self.id_nodes {
            // Embedded node trees have their changes shown by what they are in.
            let tree = || {
                let orig = &main.id(node.id)?.data;
                let tree = match &node.code {
                    b"MA" => orig.own::<dna::Material>()?.nodetree,
                    b"WO" => orig.own::<dna::World>()?.nodetree,
                    b"LA" => orig.own::<dna::Light>()?.nodetree,
                    b"TE" => orig.own::<dna::Tex>()?.nodetree,
                    b"LS" => orig.own::<dna::FreestyleLineStyle>()?.nodetree,
                    _ => return None,
                };
                self.node(main.find(tree)?)
            };
            if node.recalc == 0 && tree().is_none_or(|t| t.recalc & ID_RECALC_NTREE_OUTPUT == 0) {
                continue;
            }
            let data_changed = || {
                let ob = main.own::<Object>(node.id).filter(|_| &node.code == b"OB")?;
                Some(self.node(main.find(ob.data)?)?.recalc != 0)
            };
            out.push(Update {
                id: node.id,
                is_updated_transform: node.recalc & ID_RECALC_TRANSFORM != 0,
                is_updated_geometry: node.recalc & ID_RECALC_GEOMETRY != 0 || data_changed().unwrap_or(false),
                // Any animated property may change the look.
                is_updated_shading: node.recalc & (ID_RECALC_SHADING | ID_RECALC_ANIMATION) != 0,
            });
        }
        out
    }
}
