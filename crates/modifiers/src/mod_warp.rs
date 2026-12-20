// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_warp.cc (v5.3.1). Waiting for `CurveMapping` (a falloff by
// curve), textures and bones: with one of them it does nothing yet.

//! Moves a part of a mesh as one object is to another.

use crate::deform::VertexGroup;
use crate::dna_modifier_types::*;
use crate::modifier::ModifierEvalContext;
use blenlib::math_matrix::Float4x4;
use blenlib::math_vector::{interp_v3, len_squared_v3v3, negate_v3};
use bmesh::bmesh_mesh_convert::MeshData;
use dna::{WarpModifierData, str_of};
use rayon::prelude::*;

#[must_use]
pub fn is_disabled(wmd: &WarpModifierData) -> bool {
    wmd.object_from.is_null() || wmd.object_to.is_null()
}

pub fn deform_verts(
    wmd: &WarpModifierData,
    ctx: &ModifierEvalContext<'_>,
    mesh: &MeshData,
    positions: &mut [[f32; 3]],
) {
    const ZERO: Float4x4 = Float4x4([[0.0; 4]; 4]);
    let (Some(from), Some(to)) = (ctx.object_at(wmd.object_from), ctx.object_at(wmd.object_to)) else { return };
    let has_bone = [&wmd.bone_from, &wmd.bone_to].into_iter().any(|b| b.first() != Some(&0));
    if wmd.falloff_type == eWarp_Falloff_Curve || !wmd.texture.is_null() || has_bone {
        return;
    }
    let group = VertexGroup::find(mesh, &str_of(&wmd.defgrp_name), wmd.flag & MOD_WARP_INVERT_VGROUP != 0);
    let obinv = ctx.object.object_to_world.inverted().unwrap_or(ZERO);
    let mat_from = obinv.mul(&from.object_to_world);
    let mat_from_inv = mat_from.inverted().unwrap_or(ZERO);
    let mut mat_final = mat_from_inv.mul(&obinv.mul(&to.object_to_world));
    let mut strength = wmd.strength;
    if strength < 0.0 {
        strength = -strength;
        let loc = mat_final.location();
        mat_final = mat_final.inverted().unwrap_or(ZERO).with_location(negate_v3(loc));
    }
    let unit = Float4x4::from_scale([1.0; 3]);
    let radius = wmd.falloff_radius;
    positions.par_iter_mut().with_min_len(1024).enumerate().for_each(|(i, position)| {
        let mut fac = 1.0;
        if wmd.falloff_type != eWarp_Falloff_None {
            let dist_sq = len_squared_v3v3(*position, mat_from.location());
            fac = (radius - dist_sq.sqrt()) / radius;
            if !(dist_sq < radius * radius) || fac == 0.0 {
                return;
            }
        }
        let mut weight = strength;
        if let Some(g) = &group {
            weight = g.weight(i) * strength;
            if weight <= 0.0 {
                return;
            }
        }
        fac = match wmd.falloff_type {
            eWarp_Falloff_Sharp => fac * fac,
            eWarp_Falloff_Smooth => 3.0 * fac * fac - 2.0 * fac * fac * fac,
            eWarp_Falloff_Root => fac.sqrt(),
            eWarp_Falloff_Linear => fac,
            eWarp_Falloff_Sphere => (2.0 * fac - fac * fac).sqrt(),
            eWarp_Falloff_InvSquare => fac * (2.0 - fac),
            _ => 1.0,
        };
        fac *= weight;
        if fac == 0.0 {
            return;
        }
        let co = mat_from_inv.transform_point(*position);
        let co = if fac == 1.0 {
            mat_final.transform_point(co)
        } else if wmd.flag & MOD_WARP_VOLUME_PRESERVE != 0 {
            Float4x4::blend(&unit, &mat_final, fac).transform_point(co)
        } else {
            interp_v3(co, mat_final.transform_point(co), fac)
        };
        *position = mat_from.transform_point(co);
    });
}
