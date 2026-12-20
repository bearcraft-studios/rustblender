// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_mirror.cc (v5.3.1).

//! Mirrors a mesh along axes of its own or of another object.

use crate::dna_modifier_types::*;
use crate::mesh_merge_verts::mesh_merge_verts;
use crate::mesh_mirror::mirror_on_axis;
use crate::modifier::ModifierEvalContext;
use bmesh::bmesh_mesh_convert::MeshData;
use dna::MirrorModifierData;

pub fn modify_mesh(mmd: &MirrorModifierData, ctx: &ModifierEvalContext<'_>, mut mesh: MeshData) -> MeshData {
    for (axis, flag) in [MOD_MIR_AXIS_X, MOD_MIR_AXIS_Y, MOD_MIR_AXIS_Z].into_iter().enumerate() {
        if mmd.flag & flag != 0 {
            let (result, merge_map) = mirror_on_axis(mmd, ctx, &mesh, axis);
            mesh = match merge_map {
                Some(map) => mesh_merge_verts(&result, &map, false),
                None => result,
            };
        }
    }
    mesh
}
