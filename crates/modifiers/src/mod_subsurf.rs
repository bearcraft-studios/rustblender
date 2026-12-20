// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_subsurf.cc and blenkernel/intern/subdiv_modifier.cc (v5.3.1). The original makes the mesh only when someone
// asks for it if this is the last modifier, so that the GPU can do it instead; here it is made at once.
// Waiting for corner normals: custom normals (`eSubsurfModifierFlag_UseCustomNormals`). Waiting for scenes: the
// limit of Simplify.

//! Smooths a mesh by subdividing it.

use crate::dna_modifier_types::*;
use crate::modifier::ModifierEvalContext;
use crate::subdiv::mesh::subdiv_to_mesh;
use crate::subdiv::{Settings, UvSmooth};
use bmesh::bmesh_mesh_convert::MeshData;
use dna::SubsurfModifierData;

fn levels(smd: &SubsurfModifierData, ctx: &ModifierEvalContext<'_>) -> usize {
    usize::try_from(if ctx.use_render { smd.renderLevels } else { smd.levels }).unwrap_or(0)
}

#[must_use]
pub fn is_disabled(smd: &SubsurfModifierData, ctx: &ModifierEvalContext<'_>) -> bool {
    levels(smd, ctx) == 0
}

#[must_use]
pub fn modify_mesh(smd: &SubsurfModifierData, ctx: &ModifierEvalContext<'_>, mesh: MeshData) -> MeshData {
    let levels = levels(smd, ctx);
    // `BKE_subsurf_modifier_settings_init`.
    let is_simple = smd.subdivType == SUBSURF_TYPE_SIMPLE;
    let is_adaptive = smd.flags & eSubsurfModifierFlag_UseRecursiveSubdivision == 0;
    let level = match (is_simple, is_adaptive) {
        (true, _) => 1,
        (_, true) => usize::try_from(smd.quality).unwrap_or(0),
        _ => levels,
    };
    if level == 0 || levels == 0 || mesh.positions.is_empty() {
        return mesh;
    }
    let settings = Settings {
        is_simple,
        is_adaptive,
        level,
        use_creases: smd.flags & eSubsurfModifierFlag_UseCrease != 0,
        sharp_corners: smd.boundary_smooth == SUBSURF_BOUNDARY_SMOOTH_PRESERVE_CORNERS,
        uv_smooth: match smd.uv_smooth {
            SUBSURF_UV_SMOOTH_PRESERVE_CORNERS => UvSmooth::PreserveCorners,
            SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_AND_JUNCTIONS => UvSmooth::PreserveCornersAndJunctions,
            SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_JUNCTIONS_AND_CONCAVE => UvSmooth::PreserveCornersJunctionsAndConcave,
            SUBSURF_UV_SMOOTH_PRESERVE_BOUNDARIES => UvSmooth::PreserveBoundaries,
            SUBSURF_UV_SMOOTH_ALL => UvSmooth::All,
            _ => UvSmooth::None,
        },
    };
    subdiv_to_mesh(&mesh, &settings, (1 << levels.min(11)) + 1)
}
