// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_armature.cc (v5.3.1): `is_disabled`, `deform_verts`,
// and `MOD_previous_vcos_store` of `MOD_util.cc` (in `mesh_calc_modifiers`). Not ported: `deform_matrices`
// (the matrices that deform normals: waits for the modifiers that ask for them), `deform_verts_EM` and
// `deform_matrices_EM` (edit meshes).

//! The Armature modifier: points deformed by the bones of a posed armature.

use crate::deform::deform_verts as mesh_deform_verts;
use crate::modifier::ModifierEvalContext;
use blenkernel::armature_deform::ArmatureDeform;
use blenkernel::object_eval::DeformVerts;
use bmesh::bmesh_mesh_convert::MeshData;
use dna::{ArmatureModifierData, MDeformWeight};

/// `is_disabled`: no armature to deform by.
#[must_use]
pub fn is_disabled(amd: &ArmatureModifierData, ctx: &ModifierEvalContext<'_>) -> bool {
    ctx.object_at(amd.object).is_none_or(|o| o.armature.is_none())
}

/// `deform_verts`: moves the points of a mesh. `prev` is where they were before the modifiers this one is
/// mixed with (`vert_coords_prev`).
pub fn deform_verts(
    amd: &ArmatureModifierData,
    ctx: &ModifierEvalContext<'_>,
    mesh: &MeshData,
    positions: &mut [[f32; 3]],
    prev: Option<&[[f32; 3]]>,
) {
    let Some(arm_ob) = ctx.object_at(amd.object) else { return };
    let Some(posed) = arm_ob.armature.as_ref() else { return };
    let world_to_target = ctx.object.object_to_world.inverted_safe();
    let deform = ArmatureDeform::new(
        (posed.armature.as_ref(), &posed.pose),
        &arm_ob.object_to_world,
        &world_to_target,
        &mesh.vertex_group_names,
        amd.deformflag,
        &dna::str_of(&amd.defgrp_name),
    );
    let dverts = mesh_deform_verts(mesh).map(|d| {
        DeformVerts::new(
            d.iter().map(|v| v.iter().map(|w| MDeformWeight { def_nr: w.def_nr, weight: w.weight }).collect()),
        )
    });
    deform.deform_coords(positions, prev, None, dverts.as_ref());
}
