// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_simpledeform.cc (v5.3.1).

//! Twists, bends, tapers or stretches a mesh.

use crate::deform::{defgroup_name_index, find_weight_safe};
use crate::dna_modifier_types::*;
use crate::modifier::ModifierEvalContext;
use blenlib::math_matrix::SpaceTransform;
use blenlib::math_vector::{add_v3, interp_v3};
use bmesh::bmesh_mesh_convert::MeshData;
use dna::{SimpleDeformModifierData, str_of};
use rayon::prelude::*;

type Float3 = [f32; 3];

/// Below this a bend is none.
const BEND_EPS: f32 = 0.000001;

/// `axis_limit`: cuts off what is past the limits; `cut` gets how much.
fn axis_limit(axis: usize, limits: [f32; 2], co: &mut Float3, cut: &mut Float3) {
    if let (Some(co), Some(cut)) = (co.get_mut(axis), cut.get_mut(axis)) {
        let [low, high] = limits;
        let mut val = *co;
        val = if low < val { val } else { low };
        val = if val < high { val } else { high };
        *cut = *co - val;
        *co = val;
    }
}

fn taper(factor: f32, cut: Float3, [x, y, z]: Float3) -> Float3 {
    let scale = z * factor;
    add_v3([x + x * scale, y + y * scale, z], cut)
}

fn stretch(factor: f32, cut: Float3, [x, y, z]: Float3) -> Float3 {
    let scale = z * z * factor - factor + 1.0;
    add_v3([x * scale, y * scale, z * (1.0 + factor)], cut)
}

fn twist(factor: f32, cut: Float3, [x, y, z]: Float3) -> Float3 {
    let (sint, cost) = (z * factor).sin_cos();
    add_v3([x * cost - y * sint, x * sint + y * cost, z], cut)
}

fn bend(factor: f32, axis: usize, cut: Float3, [x, y, z]: Float3) -> Float3 {
    let theta = if axis < 2 { z * factor } else { x * factor };
    let (sint, cost) = (theta.sin(), theta.cos());
    match axis {
        0 => [x + cut[0], y * cost + (1.0 - cost) / factor + sint * cut[2], -(y - 1.0 / factor) * sint + cost * cut[2]],
        1 => [x * cost + (1.0 - cost) / factor + sint * cut[2], y + cut[1], -(x - 1.0 / factor) * sint + cost * cut[2]],
        _ => [-(y - 1.0 / factor) * sint + cost * cut[0], y * cost + (1.0 - cost) / factor + sint * cut[0], z + cut[2]],
    }
}

/// `copy_v3_v3_map`: the axes turned so that the one it works along is the last.
fn turn([x, y, z]: Float3, axis: usize) -> Float3 {
    match axis {
        0 => [y, z, x],
        1 => [z, x, y],
        _ => [x, y, z],
    }
}

/// `copy_v3_v3_unmap`.
fn turn_back([x, y, z]: Float3, axis: usize) -> Float3 {
    match axis {
        0 => [z, x, y],
        1 => [y, z, x],
        _ => [x, y, z],
    }
}

pub fn deform_verts(
    smd: &SimpleDeformModifierData,
    ctx: &ModifierEvalContext<'_>,
    mesh: &MeshData,
    positions: &mut [Float3],
) {
    let is_bend = smd.mode == MOD_SIMPLEDEFORM_MODE_BEND;
    let axis = usize::try_from(smd.deform_axis.clamp(0, 2)).unwrap_or(0);
    let is_locked = [MOD_SIMPLEDEFORM_LOCK_AXIS_X, MOD_SIMPLEDEFORM_LOCK_AXIS_Y, MOD_SIMPLEDEFORM_LOCK_AXIS_Z];
    let lock = [0, 1, 2].map(|i| !is_bend && i != axis && is_locked.get(i).is_some_and(|&f| smd.axis & f != 0));
    let [low, high] = smd.limit;
    let low = low.clamp(0.0, 1.0).min(high);
    let origin = ctx.object_at(smd.origin).filter(|ob| !std::ptr::eq(*ob, ctx.object));
    let transf = origin.map(|ob| SpaceTransform::from_matrices(&ctx.object.object_to_world, &ob.object_to_world));
    let limit_axis = match (is_bend, axis) {
        (false, _) => axis,
        (true, 2) => 0,
        (true, _) => 2,
    };
    let (mut lower, mut upper) = (f32::MAX, -f32::MAX);
    for &co in positions.iter() {
        let co = transf.as_ref().map_or(co, |t| t.apply(co));
        let x = co.get(limit_axis).copied().unwrap_or(0.0);
        lower = lower.min(x);
        upper = upper.max(x);
    }
    let limits = [lower + (upper - lower) * low, lower + (upper - lower) * high];
    let factor = smd.factor / f32::EPSILON.max(limits[1] - limits[0]);
    if is_bend && factor.abs() < BEND_EPS {
        return;
    }
    let group = defgroup_name_index(mesh, &str_of(&smd.vgroup_name));
    let invert = smd.flag & MOD_SIMPLEDEFORM_FLAG_INVERT_VGROUP != 0;
    let map_axis = if is_bend { 2 } else { axis };
    positions.par_iter_mut().with_min_len(1024).enumerate().for_each(|(i, position)| {
        let weight = find_weight_safe(mesh, group, i32::try_from(i).unwrap_or(-1), invert);
        if weight == 0.0 {
            return;
        }
        let start = transf.as_ref().map_or(*position, |t| t.apply(*position));
        let (mut co, mut cut) = (start, [0.0; 3]);
        for (i, lock) in lock.into_iter().enumerate() {
            if lock {
                axis_limit(i, [0.0; 2], &mut co, &mut cut);
            }
        }
        axis_limit(limit_axis, limits, &mut co, &mut cut);
        let (co, cut) = (turn(co, map_axis), turn(cut, map_axis));
        let co = match smd.mode {
            MOD_SIMPLEDEFORM_MODE_TWIST => twist(factor, cut, co),
            MOD_SIMPLEDEFORM_MODE_BEND => bend(factor, axis, cut, co),
            MOD_SIMPLEDEFORM_MODE_TAPER => taper(factor, cut, co),
            MOD_SIMPLEDEFORM_MODE_STRETCH => stretch(factor, cut, co),
            _ => return,
        };
        let co = interp_v3(start, turn_back(co, map_axis), weight);
        *position = transf.as_ref().map_or(co, |t| t.invert(co));
    });
}
