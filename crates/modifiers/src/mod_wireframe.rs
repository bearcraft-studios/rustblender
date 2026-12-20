// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_wireframe.cc (v5.3.1).

//! Turns the edges of faces into bars.

use crate::deform::defgroup_name_index;
use crate::dna_modifier_types::*;
use crate::mesh_build::{mesh_from_bmesh_for_eval, mesh_to_bmesh};
use crate::modifier::ModifierEvalContext;
use bmesh::bmesh_mesh_convert::MeshData;
use bmesh::bmesh_wireframe::WireframeParams;
use dna::{WireframeModifierData, str_of};

#[must_use]
pub fn modify_mesh(wmd: &WireframeModifierData, ctx: &ModifierEvalContext<'_>, mesh: MeshData) -> MeshData {
    let mut bm = mesh_to_bmesh(&mesh, true, true);
    let is = |flag| wmd.flag & flag != 0;
    bm.wireframe(&WireframeParams {
        offset: wmd.offset,
        offset_fac: wmd.offset_fac,
        offset_fac_vg: wmd.offset_fac_vg,
        use_replace: is(MOD_WIREFRAME_REPLACE),
        use_boundary: is(MOD_WIREFRAME_BOUNDARY),
        use_even_offset: is(MOD_WIREFRAME_OFS_EVEN),
        use_relative_offset: is(MOD_WIREFRAME_OFS_RELATIVE),
        use_crease: is(MOD_WIREFRAME_CREASE),
        crease_weight: wmd.crease_weight,
        defgrp_index: defgroup_name_index(&mesh, &str_of(&wmd.defgrp_name)),
        defgrp_invert: is(MOD_WIREFRAME_INVERT_VGROUP),
        mat_offset: wmd.mat_ofs,
        mat_max: i16::try_from((ctx.object.totcol - 1).max(0)).unwrap_or(i16::MAX),
        use_tag: false,
    });
    mesh_from_bmesh_for_eval(&mut bm, &mesh)
}
