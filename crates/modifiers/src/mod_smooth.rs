// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_smooth.cc (v5.3.1).

//! Moves vertices towards the middle of their neighbours.

use crate::deform::VertexGroup;
use crate::dna_modifier_types::*;
use crate::mesh_build::at;
use blenlib::math_vector::{add_v3, mid, mul_v3_fl};
use bmesh::array::Array;
use bmesh::bmesh_mesh_convert::MeshData;
use dna::{SmoothModifierData, str_of};

#[must_use]
pub fn is_disabled(smd: &SmoothModifierData) -> bool {
    smd.flag & (MOD_SMOOTH_X | MOD_SMOOTH_Y | MOD_SMOOTH_Z) == 0 || smd.fac == 0.0
}

pub fn deform_verts(smd: &SmoothModifierData, mesh: &MeshData, positions: &mut [[f32; 3]]) {
    let group = VertexGroup::find(mesh, &str_of(&smd.defgrp_name), smd.flag & MOD_SMOOTH_INVERT_VGROUP != 0);
    for _ in 0..smd.repeat {
        let mut sums: Array<([f32; 3], u32)> = Array::new(positions.len());
        for &[a, b] in &mesh.edges {
            let (a, b) = (at(a), at(b));
            let co = |i: usize| positions.get(i).copied().unwrap_or_default();
            let middle = mid(co(a), co(b));
            for i in [a, b] {
                let (sum, count) = sums[i];
                sums[i] = (add_v3(sum, middle), count + 1);
            }
        }
        for (i, (position, &(sum, count))) in positions.iter_mut().zip(sums.iter()).enumerate() {
            let new = if count > 0 { mul_v3_fl(sum, 1.0 / count as f32) } else { sum };
            let fac = match &group {
                Some(g) => {
                    let weight = g.weight(i);
                    if weight <= 0.0 {
                        continue;
                    }
                    weight * smd.fac
                }
                None => smd.fac,
            };
            for ((x, new), axis) in position.iter_mut().zip(new).zip([MOD_SMOOTH_X, MOD_SMOOTH_Y, MOD_SMOOTH_Z]) {
                if smd.flag & axis != 0 {
                    *x = (1.0 - fac) * *x + fac * new;
                }
            }
        }
    }
}
