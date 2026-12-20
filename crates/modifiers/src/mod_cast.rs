// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_cast.cc (v5.3.1).

//! Pulls a mesh towards a sphere, a cylinder or a box.

use crate::deform::VertexGroup;
use crate::dna_modifier_types::*;
use crate::modifier::ModifierEvalContext;
use blenlib::math_matrix::Float4x4;
use blenlib::math_vector::{add_v3, len_v3, len_v3v3, minmax, normalize_v3, sub_v3};
use bmesh::bmesh_mesh_convert::MeshData;
use dna::{CastModifierData, str_of};
use rayon::prelude::*;

const AXES: [i16; 3] = [MOD_CAST_X, MOD_CAST_Y, MOD_CAST_Z];

#[must_use]
pub fn is_disabled(cmd: &CastModifierData) -> bool {
    cmd.flag & (MOD_CAST_X | MOD_CAST_Y | MOD_CAST_Z) == 0 || cmd.fac == 0.0
}

/// Into the space of the controlling object, and back.
enum Space {
    Own,
    Centre([f32; 3]),
    Object(Float4x4, Float4x4),
}

impl Space {
    fn to(&self, co: [f32; 3]) -> [f32; 3] {
        match self {
            Self::Own => co,
            Self::Centre(center) => sub_v3(co, *center),
            Self::Object(mat, _) => mat.transform_point(co),
        }
    }

    fn back(&self, co: [f32; 3]) -> [f32; 3] {
        match self {
            Self::Own => co,
            Self::Centre(center) => add_v3(co, *center),
            Self::Object(_, inverse) => inverse.transform_point(co),
        }
    }
}

pub fn deform_verts(
    cmd: &CastModifierData,
    ctx: &ModifierEvalContext<'_>,
    mesh: &MeshData,
    positions: &mut [[f32; 3]],
) {
    const ZERO: Float4x4 = Float4x4([[0.0; 4]; 4]);
    let group = VertexGroup::find(mesh, &str_of(&cmd.defgrp_name), cmd.flag & MOD_CAST_INVERT_VGROUP != 0);
    let world = ctx.object.object_to_world;
    let (mut space, mut center) = (Space::Own, [0.0; 3]);
    if let Some(ctrl_ob) = ctx.object_at(cmd.object) {
        center = world.inverted().unwrap_or(ZERO).transform_point(ctrl_ob.object_to_world.location());
        space = Space::Centre(center);
        if cmd.flag & MOD_CAST_USE_OB_TRANSFORM != 0 {
            let mat = ctrl_ob.object_to_world.inverted().unwrap_or(ZERO).mul(&world);
            space = Space::Object(mat, mat.inverted().unwrap_or(ZERO));
        }
    }
    let has_radius = cmd.radius > f32::EPSILON;
    let from_radius = cmd.flag & MOD_CAST_SIZE_FROM_RADIUS != 0;
    let fac_of =
        |i: usize| group.map_or(Some(cmd.fac), |g| Some(g.weight(i)).filter(|&w| w != 0.0).map(|w| cmd.fac * w));

    if cmd.r#type == MOD_CAST_TYPE_CUBOID {
        let size = if from_radius { cmd.radius } else { cmd.size };
        let max = if (from_radius && has_radius) || (!from_radius && size > 0.0) {
            [size; 3]
        } else {
            let (mut min, mut max) = ([f32::MAX; 3], [-f32::MAX; 3]);
            if !matches!(space, Space::Own) {
                // A quirk of the original's: the centre itself, not the middle of the box.
                minmax(&mut min, &mut max, center);
            }
            for &co in positions.iter() {
                minmax(&mut min, &mut max, sub_v3(co, center));
            }
            let mut size = max;
            for (max, min) in size.iter_mut().zip(min) {
                if min.abs() > max.abs() {
                    *max = min.abs();
                }
            }
            size
        };
        positions.par_iter_mut().with_min_len(1024).enumerate().for_each(|(i, position)| {
            let mut co = space.to(*position);
            if has_radius && co.iter().any(|x| x.abs() > cmd.radius) {
                return;
            }
            let Some(fac) = fac_of(i) else { return };
            // The corner of the box on this side, and which of its faces is hit first.
            let mut at = (0.0, 0.0);
            let mut dmax = f32::NEG_INFINITY;
            for (axis, (&x, max)) in co.iter().zip(max).enumerate() {
                let apex = if x > 0.0 { max } else { -max };
                let d = x / apex;
                if axis == 0 || d > dmax {
                    dmax = d;
                    at = (apex, x);
                }
            }
            let (apex, x) = at;
            if x.abs() < f32::EPSILON {
                return;
            }
            let fbb = apex / x;
            for (x, flag) in co.iter_mut().zip(AXES) {
                if cmd.flag & flag != 0 {
                    *x = (1.0 - fac) * *x + fac * *x * fbb;
                }
            }
            *position = space.back(co);
        });
        return;
    }

    let is_cylinder = cmd.r#type == MOD_CAST_TYPE_CYLINDER;
    let flag = if is_cylinder { cmd.flag & !MOD_CAST_Z } else { cmd.flag };
    let mut len = if from_radius { cmd.radius } else { cmd.size };
    if len <= 0.0 {
        // Starts from the size that was set, as the original does.
        for &co in positions.iter() {
            len += len_v3v3(center, co);
        }
        len /= positions.len() as f32;
        if len == 0.0 {
            len = 10.0;
        }
    }
    positions.par_iter_mut().with_min_len(1024).enumerate().for_each(|(i, position)| {
        let mut co = space.to(*position);
        let mut vec = co;
        if is_cylinder {
            vec[2] = 0.0;
        }
        if has_radius && len_v3(vec) > cmd.radius {
            return;
        }
        let Some(fac) = fac_of(i) else { return };
        for ((x, v), axis) in co.iter_mut().zip(normalize_v3(vec).0).zip(AXES) {
            if flag & axis != 0 {
                *x = fac * v * len + (1.0 - fac) * *x;
            }
        }
        *position = space.back(co);
    });
}
