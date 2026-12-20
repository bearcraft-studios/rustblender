// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_hook.cc (v5.3.1). Waiting for the settings' own data: the vertices a hook was made for
// (`indexar`), so it works on a vertex group only. Waiting for `CurveMapping` and bones.

//! Vertices that follow an object.

use crate::deform::VertexGroup;
use crate::dna_modifier_types::*;
use crate::modifier::ModifierEvalContext;
use blenlib::math_matrix::Float4x4;
use blenlib::math_vector::{interp_v3, len_squared_v3v3};
use bmesh::bmesh_mesh_convert::MeshData;
use dna::{HookModifierData, str_of};
use rayon::prelude::*;

#[must_use]
pub fn is_disabled(hmd: &HookModifierData) -> bool {
    hmd.object.is_null()
}

/// `hook_falloff`.
fn falloff(hmd: &HookModifierData, radius: f32, len_sq: f32) -> f32 {
    if len_sq > radius * radius {
        return 0.0;
    }
    if !(len_sq > 0.0) {
        return hmd.force;
    }
    let fac = 1.0 - len_sq.sqrt() / radius;
    hmd.force
        * match hmd.falloff_type {
            eHook_Falloff_Const => 1.0,
            eHook_Falloff_InvSquare => 1.0 - len_sq / (radius * radius),
            eHook_Falloff_Sharp => fac * fac,
            eHook_Falloff_Smooth => 3.0 * fac * fac - 2.0 * fac * fac * fac,
            eHook_Falloff_Root => fac.sqrt(),
            eHook_Falloff_Sphere => (2.0 * fac - fac * fac).sqrt(),
            _ => fac,
        }
}

pub fn deform_verts(
    hmd: &HookModifierData,
    ctx: &ModifierEvalContext<'_>,
    mesh: &MeshData,
    positions: &mut [[f32; 3]],
) {
    let Some(target) = ctx.object_at(hmd.object) else { return };
    let group = VertexGroup::find(mesh, &str_of(&hmd.name), hmd.flag & MOD_HOOK_INVERT_VGROUP != 0);
    let Some(group) = group.filter(|_| hmd.indexar.is_null() && hmd.force != 0.0) else { return };
    if hmd.falloff_type == eHook_Falloff_Curve || hmd.subtarget.first() != Some(&0) {
        return;
    }
    let radius = if hmd.falloff_type == eHook_Falloff_None { 0.0 } else { hmd.falloff };
    let parentinv = Float4x4(hmd.parentinv);
    let uniform = (hmd.flag & MOD_HOOK_UNIFORM_SPACE != 0).then(|| parentinv.to_3x3());
    let center = uniform.map_or(hmd.cent, |m| m.mul_v3(hmd.cent));
    let world_to_object = ctx.object.object_to_world.inverted().unwrap_or(Float4x4([[0.0; 4]; 4]));
    let mat = world_to_object.mul(&target.object_to_world).mul(&parentinv);
    positions.par_iter_mut().with_min_len(1024).enumerate().for_each(|(i, position)| {
        let mut fac = hmd.force;
        if radius * radius != 0.0 {
            let co = uniform.map_or(*position, |m| m.mul_v3(*position));
            fac = falloff(hmd, radius, len_squared_v3v3(center, co));
        }
        fac *= group.weight(i);
        if fac != 0.0 {
            *position = interp_v3(*position, mat.transform_point(*position), fac);
        }
    });
}
