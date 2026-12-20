// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/tools/bmesh_edgesplit.cc (v5.3.1).

//! Splits a mesh along its tagged edges.

use crate::bmesh_class::{BM_EDGE, BM_ELEM_TAG, BM_VERT, BMesh, EdgeId, Elem};

impl BMesh {
    /// `BM_mesh_edgesplit`: splits along tagged edges, or with `tag_only` off along all. With
    /// `use_verts` only tagged vertices are split. With `copy_select` new vertices join the selection
    /// and its history as the old ones do.
    pub fn edgesplit(&mut self, use_verts: bool, tag_only: bool, copy_select: bool) {
        let use_history = copy_select && !self.selected.is_empty();
        if !tag_only {
            let htype = BM_EDGE | if use_verts { BM_VERT } else { 0 };
            self.elem_hflag_enable_all(htype, BM_ELEM_TAG, false);
        }
        let tagged: Vec<EdgeId> = self.edges.ids().filter(|&e| self.edges[e].test(BM_ELEM_TAG)).collect();
        for e in tagged {
            let ends = self.verts_of_edge(e);
            // At least one end of every edge is split.
            if !use_verts || ends.iter().all(|&v| !self.verts[v].test(BM_ELEM_TAG)) {
                for v in ends {
                    self.verts[v].enable(BM_ELEM_TAG);
                }
            }
        }
        // Splitting adds edges, which are visited too.
        let mut at = 0;
        while let Some(e) = self.edges.step(&mut at) {
            if !self.edges[e].test(BM_ELEM_TAG) {
                continue;
            }
            for i in 0..2 {
                let edge = &self.edges[e];
                let v = if i == 0 { edge.v1 } else { edge.v2 };
                if !self.verts[v].test(BM_ELEM_TAG) {
                    continue;
                }
                self.verts[v].disable(BM_ELEM_TAG);
                let parts = self.vert_separate_hflag(v, BM_ELEM_TAG, copy_select);
                if use_history && let Some(at) = self.selected.iter().position(|&s| s == Elem::Vert(v)) {
                    for &part in parts.iter().skip(1) {
                        self.selected.insert(at + 1, part.into());
                    }
                }
            }
        }
    }
}
