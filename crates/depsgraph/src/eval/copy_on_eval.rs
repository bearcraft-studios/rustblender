// SPDX-FileCopyrightText: 2017 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After source/blender/depsgraph/intern/eval/deg_eval_copy_on_write.cc and
// deg_eval_runtime_backup*.cc (v5.3.1).

//! The evaluated copies of IDs.
//!
//! The original copies an ID struct by struct, makes its pointers lead to other copies, and carries
//! what was evaluated over from the copy before. Here a copy is a reference to the original's blocks
//! ([`blenkernel::bmain::IdData`]): whoever writes to one of them gets that one for itself. Pointers
//! stay; the graph leads from an original to its copy.

use crate::depsgraph::Depsgraph;
use crate::node::LinkedState;
use blenkernel::bmain::{IdRef, Main};
use blenkernel::dna_enums::*;
use blenkernel::layer::{Base, view_layer_default_render};
use blenkernel::scene_time::{scene_frame_get, scene_frame_set};

/// What the graph keeps for an evaluated scene.
pub struct SceneRuntime {
    /// The bases of the view layer that are in the graph, in the layer's order.
    pub bases: Vec<Base>,
}

impl Depsgraph {
    /// `deg_update_eval_copy_datablock`: makes the copy of an ID again.
    pub(crate) fn update_eval_copy(&self, main: &Main, id_node: u32) {
        let Some(node) = self.id_nodes.get(id_node as usize) else { return };
        let Some(orig) = main.id(node.id) else { return };
        let mut runtime: Option<SceneRuntime> = None;
        if &node.code == b"SC" && !self.is_render_pipeline_depsgraph {
            runtime = Some(SceneRuntime { bases: self.bases_in_graph(main, node.id, node.linked_state) });
        }
        let Some(mut eval) = self.eval_mut(id_node) else { return };
        eval.data = orig.data.clone();
        eval.is_expanded = true;
        eval.copied_at = self.update_count;
        eval.anim = None;
        match &node.code {
            b"SC" => {
                eval.runtime = runtime.map(|r| Box::new(r) as _);
                let addr = eval.data.addr;
                let frame = self.frame;
                // The graph can be at another frame than the scene.
                if eval.data.own::<dna::Scene>().is_some_and(|s| scene_frame_get(s) != frame) {
                    eval.data.modify::<dna::Scene>(addr, |s| scene_frame_set(s, frame));
                }
            }
            // What was evaluated stays (`ObjectRuntimeBackup`), but geometry that will be made again.
            b"OB" => {
                if node.recalc & ID_RECALC_GEOMETRY != 0 {
                    eval.object.data_eval = None;
                }
            }
            // Made from the data as it was.
            _ => eval.runtime = None,
        }
    }

    /// `scene_setup_view_layers_after_remap`: the bases of the view layer that this graph shows, without
    /// those of objects that aren't in it.
    fn bases_in_graph(&self, main: &Main, scene: IdRef, linked_state: LinkedState) -> Vec<Base> {
        let layer = match linked_state {
            LinkedState::Directly => Some(self.view_layer),
            LinkedState::ViaSet => view_layer_default_render(main, scene),
            LinkedState::Indirectly => None,
        };
        let Some(layer) = layer else { return Vec::new() };
        let has_base = |ob: IdRef| {
            let node = self.find_id_node(ob).and_then(|n| self.id_nodes.get(n as usize));
            node.is_some_and(|n| n.has_base)
        };
        main.layer_bases(scene, layer).bases.iter().filter(|b| has_base(b.object)).copied().collect()
    }

    /// `depsgraph_ensure_view_layer`: the scene is copied before anything else is evaluated, as everything
    /// may look at it.
    pub(super) fn ensure_view_layer(&mut self, main: &Main) {
        let Some(node) = self.find_id_node(self.scene) else { return };
        let is_tagged = self.id_nodes.get(node as usize).is_some_and(|n| n.recalc & ID_RECALC_SYNC_TO_EVAL != 0);
        if !self.is_expanded(node) || is_tagged {
            self.update_eval_copy(main, node);
        }
    }

    /// The evaluated scene is at the graph's frame.
    pub(super) fn set_evaluated_frame(&mut self) {
        let Some(node) = self.find_id_node(self.scene) else { return };
        let frame = self.frame;
        let Some(mut eval) = self.eval_mut(node) else { return };
        let addr = eval.data.addr;
        if eval.is_expanded && eval.data.own::<dna::Scene>().is_some_and(|s| scene_frame_get(s) != frame) {
            eval.data.modify::<dna::Scene>(addr, |s| scene_frame_set(s, frame));
        }
    }
}
