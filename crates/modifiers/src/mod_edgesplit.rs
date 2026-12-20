// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_edgesplit.cc (v5.3.1).

//! Splits a mesh at sharp edges.

use crate::dna_modifier_types::*;
use crate::mesh_build::{mesh_from_bmesh_for_eval, mesh_to_bmesh};
use blenlib::math_vector::dot_v3;
use bmesh::bmesh_class::{BM_ELEM_SMOOTH, BM_ELEM_TAG, EdgeId};
use bmesh::bmesh_mesh_convert::MeshData;
use dna::EdgeSplitModifierData;
use std::f32::consts::PI;

#[must_use]
pub fn modify_mesh(emd: &EdgeSplitModifierData, mesh: MeshData) -> MeshData {
    if emd.flags & (MOD_EDGESPLIT_FROMANGLE | MOD_EDGESPLIT_FROMFLAG) == 0 {
        return mesh;
    }
    let threshold = (emd.split_angle + 0.000_000_175).cos();
    let do_split_angle = emd.flags & MOD_EDGESPLIT_FROMANGLE != 0 && emd.split_angle < PI;
    let do_split_all = do_split_angle && emd.split_angle < f32::EPSILON;
    let mut bm = mesh_to_bmesh(&mesh, do_split_angle && !do_split_all, false);
    let edges: Vec<EdgeId> = bm.edges.ids().collect();
    for e in edges {
        let Some(l1) = bm.edges[e].l.opt() else { continue };
        let l2 = bm.loops[l1].radial_next;
        let mut split = emd.flags & MOD_EDGESPLIT_FROMFLAG != 0 && !bm.edges[e].test(BM_ELEM_SMOOTH);
        if do_split_angle && l2 != l1 {
            let no = [l1, l2].map(|l| bm.faces[bm.loops[l].f].no);
            split |= bm.loops[l2].radial_next != l1 || do_split_all || dot_v3(no[0], no[1]) < threshold;
        }
        if split {
            bm.edges[e].enable(BM_ELEM_TAG);
        }
    }
    bm.edgesplit(false, true, false);
    mesh_from_bmesh_for_eval(&mut bm, &mesh)
}
