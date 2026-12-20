// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_weld.cc (v5.3.1).

//! Merges vertices that are near each other.

use crate::deform::VertexGroup;
use crate::dna_modifier_types::*;
use crate::mesh_merge_verts::{mesh_merge_by_distance_all, mesh_merge_by_distance_connected};
use bmesh::array::Array;
use bmesh::bmesh_mesh_convert::MeshData;
use dna::{WeldModifierData, str_of};

/// `selected_indices_from_vertex_group`.
fn selection(wmd: &WeldModifierData, mesh: &MeshData) -> Option<Array<bool>> {
    let group = VertexGroup::find(mesh, &str_of(&wmd.defgrp_name), false)?;
    let invert = wmd.flag & MOD_WELD_INVERT_VGROUP != 0;
    Some((0..mesh.positions.len()).map(|v| (group.weight(v) > 0.0) != invert).collect())
}

#[must_use]
pub fn modify_mesh(wmd: &WeldModifierData, mesh: MeshData) -> MeshData {
    let selection = selection(wmd, &mesh);
    let result = if wmd.mode == MOD_WELD_MODE_CONNECTED {
        let only_loose_edges = wmd.flag & MOD_WELD_LOOSE_EDGES != 0;
        mesh_merge_by_distance_connected(&mesh, selection.as_ref(), wmd.merge_dist, only_loose_edges)
    } else {
        mesh_merge_by_distance_all(&mesh, selection.as_ref(), wmd.merge_dist)
    };
    result.unwrap_or(mesh)
}
