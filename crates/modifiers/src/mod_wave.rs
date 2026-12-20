// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_wave.cc (v5.3.1). Waiting for textures: with one it does nothing yet.
// Waiting for corner normals: their averages at vertices with custom normals.

//! Waves that run over a mesh.

use crate::deform::VertexGroup;
use crate::dna_modifier_types::*;
use crate::modifier::ModifierEvalContext;
use blenlib::math_matrix::Float4x4;
use bmesh::bmesh_mesh_convert::MeshData;
use dna::{WaveModifierData, str_of};
use rayon::prelude::*;

pub fn deform_verts(
    wmd: &WaveModifierData,
    ctx: &ModifierEvalContext<'_>,
    mesh: &MeshData,
    positions: &mut [[f32; 3]],
) {
    if !wmd.texture.is_null() {
        return;
    }
    let is = |flag: i16| wmd.flag & flag != 0;
    let minfac = (1.0 / f64::from(wmd.width * wmd.narrow * wmd.width * wmd.narrow).exp()) as f32;
    let normals = if is(MOD_WAVE_NORM) { blenkernel::mesh_normals::vert_normals(&mesh.as_mesh()) } else { Vec::new() };
    let (mut startx, mut starty) = (wmd.startx, wmd.starty);
    if let Some(center) = ctx.object_at(wmd.objectcenter) {
        let inverse = ctx.object.object_to_world.inverted().unwrap_or(Float4x4([[0.0; 4]; 4]));
        [startx, starty, _] = inverse.mul(&center.object_to_world).location();
    }
    let group = VertexGroup::find(mesh, &str_of(&wmd.defgrp_name), is(MOD_WAVE_INVERT_VGROUP));
    let damp = if wmd.damp == 0.0 { 10.0 } else { wmd.damp };
    let mut lifefac = wmd.height;
    if wmd.lifetime != 0.0 {
        let x = ctx.ctime - wmd.timeoffs;
        if x > wmd.lifetime {
            let after = x - wmd.lifetime;
            lifefac = if after > damp { 0.0 } else { wmd.height * (1.0 - (after / damp).sqrt()) };
        }
    }
    if lifefac == 0.0 {
        return;
    }
    let ctime = ctx.ctime;
    let falloff_inv = if wmd.falloff == 0.0 { 1.0 } else { 1.0 / wmd.falloff };
    let (along_x, along_y) = (is(MOD_WAVE_X), is(MOD_WAVE_Y));
    positions.par_iter_mut().with_min_len(1024).enumerate().for_each(|(i, position)| {
        let (x, y) = (position[0] - startx, position[1] - starty);
        let weight = group.map_or(1.0, |g| g.weight(i));
        if weight == 0.0 {
            return;
        }
        let mut amplit = match (along_x, along_y) {
            (true, true) => (x * x + y * y).sqrt(),
            (true, false) => x,
            (false, true) => y,
            (false, false) => 0.0,
        };
        let mut falloff_fac = 1.0;
        if wmd.falloff != 0.0 {
            falloff_fac = (1.0 - amplit.abs() * falloff_inv).clamp(0.0, 1.0);
        }
        // This makes it run.
        amplit -= (ctime - wmd.timeoffs) * wmd.speed;
        if is(MOD_WAVE_CYCL) {
            amplit = (amplit - wmd.width) % (2.0 * wmd.width) + wmd.width;
        }
        if falloff_fac == 0.0 || !(amplit > -wmd.width && amplit < wmd.width) {
            return;
        }
        amplit *= wmd.narrow;
        amplit = 1.0 / (amplit * amplit).exp() - minfac;
        amplit *= weight * falloff_fac;
        if let Some(no) = normals.get(i) {
            let axes = [MOD_WAVE_NORM_X, MOD_WAVE_NORM_Y, MOD_WAVE_NORM_Z];
            for ((x, no), axis) in position.iter_mut().zip(no).zip(axes) {
                if is(axis) {
                    *x += (lifefac * amplit) * no;
                }
            }
        } else {
            position[2] += lifefac * amplit;
        }
    });
}
