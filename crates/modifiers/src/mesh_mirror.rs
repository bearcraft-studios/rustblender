// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/mesh_mirror.cc and blenkernel/intern/mesh_flip_faces.cc (v5.3.1). Waiting for corner normals: custom normals are copied, not mirrored.

//! The two halves of a mirrored mesh.

use crate::deform::{defgroup_flip_map, deform_verts_mut, defvert_flip, defvert_flip_merged};
use crate::dna_modifier_types::*;
use crate::mesh_build::{
    DOMAINS, at, domain_size, gather_domain_runs, has_data, mesh_from_bmesh_for_eval, mesh_to_bmesh, new_for_eval,
    uv_map_mut, uv_map_names,
};
use crate::modifier::ModifierEvalContext;
use crate::runs::{GRAIN, Runs};
use blenkernel::attribute_storage::AttrDomain;
use blenlib::math_geom::{plane_from_point_normal_v3, plane_point_side_v3};
use blenlib::math_matrix::Float4x4;
use blenlib::math_vector::{len_squared_v3, len_squared_v3v3, mid, negate_v3};
use bmesh::bmesh_mesh_convert::MeshData;
use dna::MirrorModifierData;
use rayon::prelude::*;

/// The bits of a setting for one axis.
fn axis_flag(flag: i16, x: i16, axis: usize) -> bool {
    flag & (x << axis) != 0
}

/// `BKE_mesh_mirror_bisect_on_mirror_plane_for_modifier`: cuts away what is behind the mirror.
fn bisect_on_mirror_plane(
    mmd: &MirrorModifierData,
    mesh: &MeshData,
    axis: usize,
    plane_co: [f32; 3],
    mut plane_no: [f32; 3],
) -> MeshData {
    if !axis_flag(mmd.flag, MOD_MIR_BISECT_FLIP_AXIS_X, axis) {
        plane_no = negate_v3(plane_no);
    }
    let mut bm = mesh_to_bmesh(mesh, true, true);
    let plane = plane_from_point_normal_v3(plane_co, plane_no);
    bm.bisect_plane(plane, true, false, 0, 0, mmd.bisect_threshold);
    let [a, b, c, d] = plane;
    let plane_offset = [a, b, c, d - mmd.bisect_threshold];
    let mut at = 0;
    while let Some(v) = bm.verts.step(&mut at) {
        if plane_point_side_v3(plane_offset, bm.verts[v].co) > 0.0 {
            bm.vert_kill(v);
        }
    }
    mesh_from_bmesh_for_eval(&mut bm, mesh)
}

/// The mirror's transform along an axis, and the plane the mesh is cut at.
fn mirror_transform(
    mmd: &MirrorModifierData,
    ctx: &ModifierEvalContext<'_>,
    axis: usize,
) -> (Float4x4, [f32; 3], [f32; 3]) {
    let mut scale = [1.0; 3];
    if let Some(s) = scale.get_mut(axis) {
        *s = -1.0;
    }
    let mirror = Float4x4::from_scale(scale);
    let axis_of = |m: &Float4x4| m.0.get(axis).map_or([0.0; 3], |c| [c[0], c[1], c[2]]);
    let Some(mirror_ob) = ctx.object_at(mmd.mirror_ob) else {
        return (mirror, mirror.location(), negate_v3(axis_of(&mirror)));
    };
    // In the space of the mirror object, and back.
    let world = ctx.object.object_to_world;
    let to_mirror = mirror_ob.object_to_world.inverted().unwrap_or(Float4x4([[0.0; 4]; 4])).mul(&world);
    let back = to_mirror.inverted().unwrap_or(Float4x4([[0.0; 4]; 4]));
    let mtx = back.mul(&mirror).mul(&to_mirror);
    // A scaled object turns the plane.
    let mut plane_no = axis_of(&back);
    let ob_scale = [0, 1, 2].map(|i| world.0.get(i).map_or(0.0, |c| len_squared_v3([c[0], c[1], c[2]])));
    let max = ob_scale.into_iter().fold(0.0, f32::max);
    if max != 0.0 {
        for (no, s) in plane_no.iter_mut().zip(ob_scale) {
            *no *= s * (1.0 / max);
        }
    }
    (mtx, back.location(), plane_no)
}

/// `mesh_flip_faces`: the values of the corners the other way round, with `by` added.
fn turn_faces(offsets: &[i32], from: &[i32], to: &mut [i32], by: i32, first_stays: bool) {
    let corners = to.len();
    let mut rest = to;
    let mut parts = Vec::with_capacity(corners / GRAIN + 1);
    // Each thread gets whole faces.
    while !rest.is_empty() {
        let start = corners - rest.len();
        let next = offsets.partition_point(|&o| at(o) < start + GRAIN);
        let end = offsets.get(next).map_or(corners, |&o| at(o));
        let Some((part, after)) = std::mem::take(&mut rest).split_at_mut_checked(end - start) else { return };
        parts.push((start, part));
        rest = after;
    }
    parts.into_par_iter().for_each(|(start, part)| {
        let first = offsets.partition_point(|&o| at(o) <= start).saturating_sub(1);
        let mut rest = part;
        for face in offsets.get(first..).unwrap_or(&[]).windows(2) {
            let &[start, end] = face else { continue };
            let old = from.get(at(start)..at(end)).unwrap_or(&[]);
            let Some((new, after)) = std::mem::take(&mut rest).split_at_mut_checked(old.len()) else { return };
            rest = after;
            new.iter_mut().zip(old.iter().rev()).for_each(|(n, &x)| *n = x + by);
            if first_stays && !new.is_empty() {
                new.rotate_right(1);
            }
        }
    });
}

/// `BKE_mesh_mirror_apply_mirror_on_axis_for_modifier`: a mesh and its mirror image. For each vertex the
/// one it is to be merged into, if any are.
#[must_use]
pub fn mirror_on_axis(
    mmd: &MirrorModifierData,
    ctx: &ModifierEvalContext<'_>,
    mesh: &MeshData,
    axis: usize,
) -> (MeshData, Option<Vec<i32>>) {
    let use_correct_order = mmd.use_correct_order_on_merge != 0;
    let do_merge = mmd.flag & MOD_MIR_NO_MERGE == 0;
    let (mtx, plane_co, plane_no) = mirror_transform(mmd, ctx, axis);
    let bisected;
    let mesh = if axis_flag(mmd.flag, MOD_MIR_BISECT_AXIS_X, axis) {
        bisected = bisect_on_mirror_plane(mmd, mesh, axis, plane_co, plane_no);
        &bisected
    } else {
        mesh
    };
    let (verts, edges) = (mesh.positions.len(), mesh.edges.len());
    let (corners, faces) = (mesh.corner_verts.len(), mesh.faces_num());

    let shift = |n: usize| i32::try_from(n).unwrap_or(0);
    let mut result = new_for_eval(mesh);
    for domain in DOMAINS.into_iter().filter(|&d| has_data(mesh, d)) {
        let n = domain_size(mesh, domain);
        let mut twice = Runs::repeated(n, if domain == AttrDomain::Corner { 1 } else { 2 });
        if domain == AttrDomain::Corner {
            let old: Vec<i32> = (0..shift(corners)).into_par_iter().with_min_len(GRAIN).collect();
            twice.list = vec![0; corners];
            turn_faces(&mesh.face_offsets, &old, &mut twice.list, 0, true);
            twice.push_listed(0..corners);
        }
        gather_domain_runs(mesh, &mut result, domain, &twice);
    }
    result.positions = vec![[0.0; 3]; verts * 2];
    let (first, second) = result.positions.split_at_mut_checked(verts).unwrap_or_default();
    let tolerance_sq = mmd.tolerance * mmd.tolerance;
    // Both halves at once, with what is to be merged.
    let halves = first.par_chunks_mut(GRAIN).zip(second.par_chunks_mut(GRAIN)).zip(mesh.positions.par_chunks(GRAIN));
    let merged = halves.enumerate().map(|(chunk, ((first, second), old))| {
        let mut merged = Vec::new();
        for (i, ((a, b), &co)) in first.iter_mut().zip(second).zip(old).enumerate() {
            (*a, *b) = (co, mtx.transform_point(co));
            if do_merge && len_squared_v3v3(*a, *b) < tolerance_sq {
                *b = mid(*a, *b);
                *a = *b;
                merged.push(shift(chunk * GRAIN + i));
            }
        }
        merged
    });
    let merged: Vec<i32> = merged.collect::<Vec<_>>().concat();
    let mut merge_map = None;
    if !merged.is_empty() {
        let mut map: Vec<i32> = (0..shift(verts * 2)).into_par_iter().with_min_len(GRAIN).collect();
        for &i in &merged {
            let target = if use_correct_order { i } else { shift(verts) + i };
            for v in [i, shift(verts) + i] {
                if let Some(m) = map.get_mut(at(v)) {
                    *m = target;
                }
            }
        }
        merge_map = Some(map);
    }
    result.edges = Vec::with_capacity(edges * 2);
    result.edges.par_extend(mesh.edges.par_iter().with_min_len(GRAIN).copied());
    result.edges.par_extend(mesh.edges.par_iter().with_min_len(GRAIN).map(|e| e.map(|v| v + shift(verts))));
    // An edge is that of its corner and the next, so these are one further round.
    for (to, from, by, first_stays) in [
        (&mut result.corner_verts, &mesh.corner_verts, shift(verts), true),
        (&mut result.corner_edges, &mesh.corner_edges, shift(edges), false),
    ] {
        *to = vec![0; corners * 2];
        let Some((first, second)) = to.split_at_mut_checked(corners) else { continue };
        first.par_chunks_mut(GRAIN).zip(from.par_chunks(GRAIN)).for_each(|(to, from)| {
            to.iter_mut().zip(from).for_each(|(to, &from)| *to = from);
        });
        turn_faces(&mesh.face_offsets, from, second, by, first_stays);
    }
    result.face_offsets = Vec::with_capacity(faces * 2 + 1);
    result.face_offsets.extend_from_slice(&mesh.face_offsets);
    let ends = mesh.face_offsets.par_iter().with_min_len(GRAIN).skip(1);
    result.face_offsets.par_extend(ends.map(|o| o + shift(corners)));

    let (mirror_u, mirror_v) = (mmd.flag & MOD_MIR_MIRROR_U != 0, mmd.flag & MOD_MIR_MIRROR_V != 0);
    if mirror_u || mirror_v || mmd.uv_offset_copy != [0.0; 2] {
        let by_tile = mmd.flag & MOD_MIR_MIRROR_UDIM != 0;
        let turn = |x: f32, offset: f32| if by_tile { x.ceil() - x % 1.0 + offset } else { 1.0 - x + offset };
        for name in uv_map_names(&result) {
            let Some(uv_map) = uv_map_mut(&mut result, &name) else { continue };
            for [u, v] in uv_map.iter_mut().skip(corners) {
                if mirror_u {
                    *u = turn(*u, mmd.uv_offset[0]);
                }
                if mirror_v {
                    *v = turn(*v, mmd.uv_offset[1]);
                }
                *u += mmd.uv_offset_copy[0];
                *v += mmd.uv_offset_copy[1];
            }
        }
    }

    if mmd.flag & MOD_MIR_VGROUP != 0 && !mesh.vertex_group_names.is_empty() {
        let flip_map = defgroup_flip_map(&mesh.vertex_group_names);
        if let Some(dverts) = deform_verts_mut(&mut result) {
            for i in 0..verts {
                let is_merged = merge_map.as_ref().is_some_and(|map| map.get(i) == map.get(verts + i));
                let at = if is_merged && use_correct_order { i } else { verts + i };
                let Some(dvert) = dverts.get_mut(at) else { continue };
                if is_merged {
                    defvert_flip_merged(dvert, &flip_map);
                } else {
                    defvert_flip(dvert, &flip_map);
                }
            }
        }
    }
    (result, merge_map)
}
