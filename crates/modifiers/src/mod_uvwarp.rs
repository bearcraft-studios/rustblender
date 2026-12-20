// SPDX-FileCopyrightText: 2012 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_uvwarp.cc (v5.3.1). Waiting for bones: they are left out.

//! Moves a UV map as one object is to another.

use crate::deform::VertexGroup;
use crate::dna_modifier_types::*;
use crate::mesh_build::{at, uv_map_mut, uv_map_names};
use crate::modifier::ModifierEvalContext;
use blenlib::math_matrix::Float4x4;
use blenlib::math_vector::interp;
use bmesh::bmesh_mesh_convert::MeshData;
use dna::{UVWarpModifierData, str_of};

#[must_use]
pub fn modify_mesh(umd: &UVWarpModifierData, ctx: &ModifierEvalContext<'_>, mut mesh: MeshData) -> MeshData {
    const ZERO: Float4x4 = Float4x4([[0.0; 4]; 4]);
    let names = uv_map_names(&mesh);
    if names.is_empty() {
        return mesh;
    }
    let unit = Float4x4::from_scale([1.0; 3]);
    let mut warp = unit;
    if let (Some(src), Some(dst)) = (ctx.object_at(umd.object_src), ctx.object_at(umd.object_dst)) {
        warp = dst.object_to_world.inverted().unwrap_or(ZERO).mul(&src.object_to_world);
        let (u, v) = (usize::try_from(umd.axis_u).unwrap_or(0), usize::try_from(umd.axis_v).unwrap_or(0));
        if umd.center != [0.0; 2] {
            let mut center = [0.0; 3];
            for (axis, x) in [u, v].into_iter().zip(umd.center) {
                if let Some(c) = center.get_mut(axis) {
                    *c = x;
                }
            }
            let mat = unit.with_location(center);
            warp = warp.mul(&mat.inverted().unwrap_or(ZERO));
            warp = mat.mul(&warp);
        }
        // `shuffle_m4`: the two axes the UVs lie along.
        let mut shuffle = [[0.0; 4]; 4];
        for (row, axis) in [(0, u), (1, v), (3, 3)] {
            if let Some(x) = shuffle.get_mut(axis).and_then(|c| c.get_mut(row)) {
                *x = 1.0;
            }
        }
        let shuffle = Float4x4(shuffle);
        warp = shuffle.mul(&warp).mul(&shuffle.transposed());
    }
    let [cu, cv] = umd.center;
    let [ou, ov] = umd.offset;
    warp = warp.translated([cu, cv, 0.0]).rescaled([umd.scale[0], umd.scale[1], 1.0]).rotated('Z', umd.rotation);
    warp = warp.translated([ou, ov, 0.0]).translated([-cu, -cv, 0.0]);

    let name = str_of(&umd.uvlayer_name).into_owned();
    let name = if names.contains(&name) { name } else { mesh.active_uv_map.clone().unwrap_or_default() };
    let group = VertexGroup::find(&mesh, &str_of(&umd.vgroup_name), umd.flag & MOD_UVWARP_INVERT_VGROUP != 0);
    let weights: Option<Vec<f32>> = group.map(|g| mesh.corner_verts.iter().map(|&v| g.weight(at(v))).collect());
    let Some(uv_map) = uv_map_mut(&mut mesh, &name) else { return mesh };
    for (i, uv) in uv_map.iter_mut().enumerate() {
        let [u, v, _] = warp.transform_point([uv[0], uv[1], 0.0]);
        *uv = match weights.as_ref().and_then(|w| w.get(i)) {
            Some(&w) => interp(*uv, [u, v], w),
            None => [u, v],
        };
    }
    mesh
}
