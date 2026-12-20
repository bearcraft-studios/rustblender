// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_displace.cc (v5.3.1). Waiting for textures (`Tex`): with one it does
// nothing yet. Waiting for corner normals: their averages at vertices with custom normals.

//! Moves vertices along an axis or their normals.

use crate::deform::{VertexGroup, defgroup_name_index};
use crate::dna_modifier_types::*;
use crate::modifier::ModifierEvalContext;
use blenlib::math_vector::madd_v3_fl;
use bmesh::bmesh_mesh_convert::MeshData;
use dna::{DisplaceModifierData, str_of};
use rayon::prelude::*;

#[must_use]
pub fn is_disabled(dmd: &DisplaceModifierData) -> bool {
    (dmd.texture.is_null() && dmd.direction == MOD_DISP_DIR_RGB_XYZ) || dmd.strength == 0.0
}

pub fn deform_verts(
    dmd: &DisplaceModifierData,
    ctx: &ModifierEvalContext<'_>,
    mesh: &MeshData,
    positions: &mut [[f32; 3]],
) {
    let name = str_of(&dmd.defgrp_name);
    let group = VertexGroup::find(mesh, &name, dmd.flag & MOD_DISP_INVERT_VGROUP != 0);
    if is_disabled(dmd) || !dmd.texture.is_null() || (group.is_none() && defgroup_name_index(mesh, &name).is_some()) {
        return;
    }
    let normals = if matches!(dmd.direction, MOD_DISP_DIR_NOR | MOD_DISP_DIR_CLNOR) {
        blenkernel::mesh_normals::vert_normals(&mesh.as_mesh())
    } else {
        Vec::new()
    };
    let is_global = dmd.space == MOD_DISP_SPACE_GLOBAL;
    let axis = usize::try_from(dmd.direction).unwrap_or(0);
    // A direction of the world, or of the object.
    let direction = [0, 1, 2].map(|i| {
        let row = ctx.object.object_to_world.0.get(i);
        if is_global { row.and_then(|r| r.get(axis)).copied().unwrap_or(0.0) } else { f32::from(u8::from(i == axis)) }
    });
    positions.par_iter_mut().with_min_len(1024).enumerate().for_each(|(i, position)| {
        let weight = group.map_or(1.0, |g| g.weight(i));
        if weight == 0.0 {
            return;
        }
        let strength = if group.is_some() { dmd.strength * weight } else { dmd.strength };
        let delta = ((1.0 - dmd.midlevel) * strength).clamp(-10000.0, 10000.0);
        let along = normals.get(i).copied().unwrap_or(direction);
        if normals.is_empty() && !is_global {
            if let Some(x) = position.get_mut(axis) {
                *x += delta;
            }
        } else {
            *position = madd_v3_fl(*position, along, delta);
        }
    });
}
