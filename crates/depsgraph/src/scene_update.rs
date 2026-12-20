// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/scene.cc (v5.3.1): `scene_graph_update_tagged` and
// `BKE_scene_graph_update_for_newframe_ex`.

//! Bringing a scene up to date after edits and for a new frame, as the main loop does.

use crate::depsgraph::Depsgraph;
use crate::query::Update;
use blenkernel::bmain::Main;

impl Depsgraph {
    /// `BKE_scene_graph_update_tagged`: evaluates what edits have tagged. Gives what changed, as
    /// `depsgraph_update_post` handlers see it; then that is forgotten.
    pub fn update_tagged(&mut self, main: &mut Main) -> Vec<Update> {
        let is_seen = !self.id_type_updated.is_empty();
        let mut updates = Vec::new();
        let mut used_multiple_passes = false;
        for pass in 0..2 {
            self.evaluate_on_refresh(main);
            if pass == 0 && is_seen {
                updates = self.updates(main);
            }
            // Evaluation itself may have tagged something.
            if self.is_fully_evaluated() {
                break;
            }
            self.ids_clear_recalc(main, true);
            used_multiple_passes = true;
        }
        if used_multiple_passes {
            self.ids_restore_recalc();
        }
        self.ids_clear_recalc(main, false);
        updates
    }

    /// `BKE_scene_graph_update_for_newframe`: evaluates the scene at its present frame, set by
    /// [`Main::scene_frame_set`]. Gives what changed, as `frame_change_post` handlers see it.
    pub fn update_for_newframe(&mut self, main: &mut Main) -> Vec<Update> {
        let mut updates = Vec::new();
        let mut used_multiple_passes = false;
        for pass in 0..2 {
            if pass == 0 {
                let scene = main.own::<dna::Scene>(self.scene);
                let frame = scene.map_or(self.frame, blenkernel::scene_time::scene_frame_get);
                self.evaluate_on_framechange(main, frame);
                updates = self.updates(main);
            } else {
                self.evaluate_on_refresh(main);
            }
            if self.is_fully_evaluated() {
                break;
            }
            self.ids_clear_recalc(main, true);
            used_multiple_passes = true;
        }
        if used_multiple_passes {
            self.ids_restore_recalc();
        }
        self.ids_clear_recalc(main, false);
        updates
    }
}
