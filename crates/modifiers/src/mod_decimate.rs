// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_decimate.cc (v5.3.1).

//! Fewer faces for about the same shape.

use crate::deform::VertexGroup;
use crate::dna_modifier_types::*;
use crate::mesh_build::{mesh_from_bmesh_for_eval, mesh_to_bmesh};
use crate::modifier::ModifierEvalContext;
use bmesh::bmesh_decimate_collapse::CollapseParams;
use bmesh::bmesh_decimate_dissolve::Delimit;
use bmesh::bmesh_mesh_convert::MeshData;
use dna::{DecimateModifierData, str_of};

#[must_use]
pub fn modify_mesh(dmd: &DecimateModifierData, ctx: &ModifierEvalContext<'_>, mesh: MeshData) -> MeshData {
    let does_nothing = match dmd.mode {
        MOD_DECIM_MODE_COLLAPSE => dmd.percent == 1.0,
        MOD_DECIM_MODE_UNSUBDIV => dmd.iter == 0,
        MOD_DECIM_MODE_DISSOLVE => dmd.angle == 0.0,
        _ => true,
    };
    if does_nothing {
        return mesh;
    }
    if mesh.faces_num() <= 3 {
        ctx.set_error("Modifier requires more than 3 input faces");
        return mesh;
    }
    let is = |flag| dmd.flag & flag != 0;
    let is_collapse = dmd.mode == MOD_DECIM_MODE_COLLAPSE;
    let mut bm = mesh_to_bmesh(&mesh, dmd.mode != MOD_DECIM_MODE_UNSUBDIV, is_collapse);
    match dmd.mode {
        MOD_DECIM_MODE_COLLAPSE => {
            let group = VertexGroup::find(&mesh, &str_of(&dmd.defgrp_name), is(MOD_DECIM_FLAG_INVERT_VGROUP));
            let group = group.filter(|_| dmd.defgrp_factor > 0.0);
            bm.decimate_collapse(&CollapseParams {
                factor: dmd.percent,
                vweights: group.map(|g| (0..mesh.positions.len()).map(|v| g.weight(v)).collect()),
                vweight_factor: dmd.defgrp_factor,
                do_triangulate: is(MOD_DECIM_FLAG_TRIANGULATE),
                symmetry_axis: usize::try_from(dmd.symmetry_axis).ok().filter(|_| is(MOD_DECIM_FLAG_SYMMETRY)),
                symmetry_eps: 0.00002,
            });
        }
        MOD_DECIM_MODE_UNSUBDIV => bm.decimate_unsubdivide(i32::from(dmd.iter), false),
        _ => {
            let all_boundaries = is(MOD_DECIM_FLAG_ALL_BOUNDARY_VERTS);
            bm.decimate_dissolve(dmd.angle, all_boundaries, Delimit::from_bits(i32::from(dmd.delimit)));
        }
    }
    mesh_from_bmesh_for_eval(&mut bm, &mesh)
}
