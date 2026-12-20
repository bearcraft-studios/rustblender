// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_array.cc (v5.3.1). Waiting for curve objects: as many copies as fit a curve (`MOD_ARR_FITCURVE`).

//! Copies of a mesh in a row, with others at the ends.

use crate::deform::{defgroup_index_map, defgroup_index_map_apply, deform_verts_mut};
use crate::dna_modifier_types::*;
use crate::mesh_build::{
    DOMAINS, domain_size, gather_domain_runs, has_data, layers, layers_mut, new_for_eval, set_attribute, uv_map_mut,
    uv_map_names,
};
use crate::mesh_merge_verts::mesh_merge_verts;
use crate::modifier::ModifierEvalContext;
use crate::runs::{GRAIN, Runs};
use blenkernel::attribute_storage::{AttrData, AttrDomain, AttrValues};
use blenlib::math_matrix::Float4x4;
use blenlib::math_vector::{compare_len_v3v3, len_squared_v3v3, len_v3};
use bmesh::array::Array;
use bmesh::bmesh_mesh_convert::MeshData;
use bmesh::sort::qsort;
use dna::ArrayModifierData;
use rayon::prelude::*;
use std::cmp::Ordering;
use std::ops::Range;

const NONE: usize = usize::MAX;

/// `SortVertsElem`.
#[derive(Clone, Copy, Debug, Default)]
struct SortVert {
    vert: usize,
    co: [f32; 3],
    sum: f32,
}

/// `dm_mvert_map_doubles`: for the vertices of `source` the nearest one of `target` within `dist`.
fn map_doubles(map: &mut Array<usize>, positions: &[[f32; 3]], target: Range<usize>, source: Range<usize>, dist: f32) {
    // Vertices this near have sums this near.
    let dist3 = (3.0f32.sqrt() + 0.00005) * dist;
    let sorted = |range: Range<usize>| {
        let start = range.start;
        let verts = positions.get(range).unwrap_or(&[]).iter().enumerate();
        let mut verts: Vec<SortVert> =
            verts.map(|(i, &co)| SortVert { vert: start + i, co, sum: co[0] + co[1] + co[2] }).collect();
        qsort(&mut verts, |a, b| a.sum.partial_cmp(&b.sum).unwrap_or(Ordering::Equal));
        verts
    };
    let (targets, sources) = (sorted(target), sorted(source));
    let mut low = 0;
    for s in sources {
        if map[s.vert] != NONE {
            continue;
        }
        while targets.get(low).is_some_and(|t| t.sum < s.sum - dist3) {
            low += 1;
        }
        let mut best = NONE;
        let mut best_sq = dist * dist;
        for t in targets.iter().skip(low).take_while(|t| t.sum <= s.sum + dist3) {
            let dist_sq = len_squared_v3v3(s.co, t.co);
            if dist_sq > best_sq {
                continue;
            }
            best_sq = dist_sq;
            best = t.vert;
            // The target may be a double itself.
            while best != NONE && map[best] != NONE && map[best] != best {
                let next = map[best];
                let is_near = positions.get(next).is_some_and(|&co| compare_len_v3v3(s.co, co, dist));
                best = if is_near { next } else { NONE };
            }
        }
        map[s.vert] = best;
    }
}

/// Where the elements of a copy start: vertices, edges, faces, corners.
type Starts = [usize; 4];

fn sizes(mesh: &MeshData) -> Starts {
    DOMAINS.map(|d| domain_size(mesh, d))
}

/// Adds the shape of a mesh, moved by `mat` if there is one.
fn append_shape(result: &mut MeshData, mesh: &MeshData, mat: Option<&Float4x4>) {
    let shift = |n: usize| i32::try_from(n).unwrap_or(0);
    let (verts, edges) = (shift(result.positions.len()), shift(result.edges.len()));
    let corners = shift(result.corner_verts.len());
    let positions = mesh.positions.par_iter().with_min_len(GRAIN);
    match mat {
        Some(mat) => result.positions.par_extend(positions.map(|&co| mat.transform_point(co))),
        None => result.positions.par_extend(positions.copied()),
    }
    result.edges.par_extend(mesh.edges.par_iter().with_min_len(GRAIN).map(|e| e.map(|v| v + verts)));
    result.corner_verts.par_extend(mesh.corner_verts.par_iter().with_min_len(GRAIN).map(|v| v + verts));
    result.corner_edges.par_extend(mesh.corner_edges.par_iter().with_min_len(GRAIN).map(|e| e + edges));
    if result.face_offsets.is_empty() {
        result.face_offsets.push(0);
    }
    result.face_offsets.extend(mesh.face_offsets.iter().skip(1).map(|o| o + corners));
}

/// `mesh_merge_transform`: the attributes of a cap, for those the result has.
fn copy_cap_data(result: &mut MeshData, cap: &MeshData, starts: Starts, group_map: &[Option<u32>]) {
    let names: Vec<String> = result.attributes.iter().map(|a| a.name.clone()).collect();
    for (domain, start) in DOMAINS.into_iter().zip(starts) {
        let n = domain_size(cap, domain);
        for name in &names {
            let Some(from) = cap.attributes.lookup(name).filter(|a| a.domain == domain) else { continue };
            let Some(to) = result.attributes.lookup_mut(name).filter(|a| a.domain == domain) else { continue };
            let AttrData::Array(values) = &mut to.data else { continue };
            copy_values(values, from.data.values(), start..start + n, matches!(from.data, AttrData::Single(_)));
        }
        let other = layers(cap, domain).clone();
        for layer in &mut layers_mut(result, domain).layers {
            if let Some(from) = other.layers.iter().find(|l| l.kind() == layer.kind() && l.name == layer.name) {
                for i in 0..n {
                    layer.data.copy_from(&from.data, i, start + i);
                }
            }
        }
    }
    let [verts, ..] = starts;
    if let Some(dverts) = deform_verts_mut(result) {
        for dvert in dverts.iter_mut().skip(verts).take(cap.positions.len()) {
            defgroup_index_map_apply(dvert, group_map);
        }
    }
    // Materials always come along.
    if let Some(from) = cap.attributes.lookup("material_index").filter(|a| a.domain == AttrDomain::Face)
        && result.attributes.lookup("material_index").is_none()
        && let AttrValues::Int32(values) = from.data.values()
    {
        let [_, _, faces, _] = starts;
        let mut all = vec![0; result.faces_num()];
        for (i, x) in all.iter_mut().skip(faces).take(cap.faces_num()).enumerate() {
            let i = if matches!(from.data, AttrData::Single(_)) { 0 } else { i };
            *x = values.get(i).copied().unwrap_or(0);
        }
        set_attribute(result, "material_index", AttrDomain::Face, AttrValues::Int32(all.into()));
    }
}

/// Copies values into a range of others of the same type.
fn copy_values(to: &mut AttrValues<'static>, from: &AttrValues<'_>, range: Range<usize>, is_single: bool) {
    macro_rules! copy {
        ($($name:ident)+) => {
            match (to, from) {
                $((AttrValues::$name(to), AttrValues::$name(from)) => {
                    for (i, x) in to.to_mut().iter_mut().skip(range.start).take(range.len()).enumerate() {
                        *x = from.get(if is_single { 0 } else { i }).copied().unwrap_or_default();
                    }
                })+
                _ => {}
            }
        };
    }
    copy!(Bool Int8 Int16_2D Int32 Int32_2D Float Float2 Float3 Float4x4 ColorByte ColorFloat Quaternion Float4);
}

/// How far each copy is from the one before (`MOD_ARR_OFF_*`).
fn copy_offset(amd: &ArrayModifierData, ctx: &ModifierEvalContext<'_>, mesh: &MeshData) -> Float4x4 {
    let mut offset = Float4x4::from_scale([1.0; 3]);
    let mut location = [0.0; 3];
    if amd.offset_type & MOD_ARR_OFF_CONST != 0 {
        for (l, o) in location.iter_mut().zip(amd.offset) {
            *l += o;
        }
    }
    if amd.offset_type & MOD_ARR_OFF_RELATIVE != 0
        && let Some((min, max)) = blenlib::bounds::min_max(&mesh.positions)
    {
        for (((l, scale), min), max) in location.iter_mut().zip(amd.scale).zip(min).zip(max) {
            *l += scale * (max - min);
        }
    }
    offset = offset.with_location(location);
    if amd.offset_type & MOD_ARR_OFF_OBJ != 0
        && let Some(ob) = ctx.object_at(amd.offset_ob)
    {
        let inverse = ctx.object.object_to_world.inverted().unwrap_or(Float4x4([[0.0; 4]; 4]));
        offset = offset.mul(&inverse).mul(&ob.object_to_world);
    }
    offset
}

#[must_use]
pub fn modify_mesh(amd: &ArrayModifierData, ctx: &ModifierEvalContext<'_>, mesh: MeshData) -> MeshData {
    const MAX_VERTS: usize = 1 << 26;
    let use_merge = amd.flags & MOD_ARR_MERGE != 0;
    let chunk = sizes(&mesh);
    let [chunk_verts, _, _, chunk_corners] = chunk;
    let cap = |ob| ctx.object_at(ob).and_then(|ob| ob.mesh.as_deref());
    let (start_cap, end_cap) = (cap(amd.start_cap), cap(amd.end_cap));
    let caps_verts: usize = [start_cap, end_cap].into_iter().flatten().map(|m| m.positions.len()).sum();

    let offset = copy_offset(amd, ctx, &mesh);
    let offset_has_scale = offset.to_size() != [1.0; 3];

    let mut count = usize::try_from(amd.count).unwrap_or(0);
    let is_too_much = |count: usize| count.saturating_mul(chunk_verts).saturating_add(caps_verts) > MAX_VERTS;
    if amd.fit_type == MOD_ARR_FITLENGTH || amd.fit_type == MOD_ARR_FITCURVE {
        const EPSILON: f32 = 1e-6;
        let dist = len_v3(offset.location());
        count = if dist > EPSILON { ((amd.length + EPSILON) / dist + 1.0) as usize } else { 1 };
        if dist <= EPSILON || is_too_much(count) {
            count = 1;
            ctx.set_error("The offset is too small, we cannot generate the amount of geometry it would require");
        }
    } else if is_too_much(count) {
        count = 1;
        ctx.set_error("The amount of copies is too high, we cannot generate the amount of geometry it would require");
    }
    let count = count.max(1);

    let mut result = new_for_eval(&mesh);
    for (domain, n) in DOMAINS.into_iter().zip(chunk) {
        if !has_data(&mesh, domain) {
            continue;
        }
        let caps: usize = [start_cap, end_cap].into_iter().flatten().map(|m| domain_size(m, domain)).sum();
        let mut from = Runs::repeated(n, count);
        from.push_new(caps);
        gather_domain_runs(&mesh, &mut result, domain, &from);
    }
    let mut map: Array<usize> = Array::default();
    if use_merge {
        map = Array::filled(chunk_verts * count + caps_verts, NONE);
    }
    let mut current = Float4x4::from_scale([1.0; 3]);
    let room = |of: fn(&MeshData) -> usize| {
        of(&mesh) * count + [start_cap, end_cap].into_iter().flatten().map(of).sum::<usize>()
    };
    result.positions.reserve_exact(room(|m| m.positions.len()));
    result.edges.reserve_exact(room(|m| m.edges.len()));
    result.corner_verts.reserve_exact(room(|m| m.corner_verts.len()));
    result.corner_edges.reserve_exact(room(|m| m.corner_edges.len()));
    result.face_offsets.reserve_exact(room(MeshData::faces_num) + 1);
    append_shape(&mut result, &mesh, None);
    for c in 1..count {
        current = current.mul(&offset);
        append_shape(&mut result, &mesh, Some(&current));
        if !use_merge {
            continue;
        }
        let (this, prev) = (c * chunk_verts, (c - 1) * chunk_verts);
        if offset_has_scale || c < 2 {
            map_doubles(&mut map, &result.positions, prev..this, this..this + chunk_verts, amd.merge_dist);
            continue;
        }
        // The same vertices as between the copies before.
        for k in 0..chunk_verts {
            let mut target = map[prev + k];
            if target != NONE {
                target += chunk_verts;
                while target != NONE && map[target] != NONE && map[target] != target {
                    let co = |v: usize| result.positions.get(v).copied().unwrap_or_default();
                    let is_near = compare_len_v3v3(co(this + k), co(map[target]), amd.merge_dist);
                    target = if is_near { map[target] } else { NONE };
                }
            }
            map[this + k] = target;
        }
    }

    if chunk_corners > 0 && amd.uv_offset != [0.0; 2] {
        for name in uv_map_names(&result) {
            let Some(uv_map) = uv_map_mut(&mut result, &name) else { continue };
            for (c, copy) in uv_map.chunks_mut(chunk_corners).enumerate().take(count).skip(1) {
                let by = amd.uv_offset.map(|x| x * c as f32);
                for uv in copy {
                    uv[0] += by[0];
                    uv[1] += by[1];
                }
            }
        }
    }

    let (first, last) = (0..chunk_verts, (count - 1) * chunk_verts..count * chunk_verts);
    if use_merge && amd.flags & MOD_ARR_MERGEFINAL != 0 && count > 1 {
        map_doubles(&mut map, &result.positions, last.clone(), first.clone(), amd.merge_dist);
    }
    let caps = [
        (start_cap, offset.inverted().unwrap_or(Float4x4([[0.0; 4]; 4])), first),
        (end_cap, current.mul(&offset), last),
    ];
    for (cap, mat, target) in caps {
        let Some(cap) = cap else { continue };
        let starts = sizes(&result);
        let [verts, ..] = starts;
        append_shape(&mut result, cap, Some(&mat));
        let groups = defgroup_index_map(&cap.vertex_group_names, &mesh.vertex_group_names);
        copy_cap_data(&mut result, cap, starts, &groups);
        if use_merge {
            map_doubles(&mut map, &result.positions, target, verts..verts + cap.positions.len(), amd.merge_dist);
        }
    }

    if use_merge {
        let mut doubles = 0;
        for i in 0..map.len() {
            let mut new = map[i];
            if new == NONE {
                map[i] = i;
                continue;
            }
            while map[new] != NONE && map[new] != new {
                new = map[new];
            }
            map[i] = new;
            doubles += usize::from(new != i);
        }
        if doubles > 0 {
            let map: Vec<i32> = map.iter().map(|&i| i32::try_from(i).unwrap_or(-1)).collect();
            return mesh_merge_verts(&result, &map, false);
        }
    }
    result
}

/// `is_disabled`: a cap has to be a mesh.
#[must_use]
pub fn is_disabled(amd: &ArrayModifierData, ctx: &ModifierEvalContext<'_>) -> bool {
    let is_other = |ob| ctx.object_at(ob).is_some_and(|ob| ob.mesh.is_none());
    is_other(amd.start_cap) || is_other(amd.end_cap)
}
