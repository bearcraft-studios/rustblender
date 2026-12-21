// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_screw.cc (v5.3.1). Not ported: the `CD_ORIGINDEX` layer of the
// faces (no stage here reads it, see `modifier.rs`); the panel, `update_depsgraph` and `foreach_ID_link` (the
// dependency graph builds those from `ob_axis` in `depsgraph/src/builder/modifiers.rs`).

//! Revolves the edges of a mesh about an axis.

use crate::dna_modifier_types::*;
use crate::mesh_build::{
    DOMAINS, bool_attribute, edit_int_attribute, gather_domain, new_for_eval, set_attribute, uv_map_mut, uv_map_names,
};
use crate::mesh_merge_verts::mesh_merge_verts;
use crate::modifier::ModifierEvalContext;
use blenkernel::attribute_storage::{AttrDomain, AttrValues};
use blenlib::Float3;
use blenlib::math_geom::{Plane, closest_to_line_v3, plane_from_point_normal_v3, plane_point_side_v3};
use blenlib::math_matrix::Float4x4;
use blenlib::math_rotation::{axis_angle_normalized_to_mat3, axis_angle_single_to_mat3};
use blenlib::math_vector::{
    add_v3, len_squared_v3, len_squared_v3v3, len_v3, madd_v3_fl, normalize_v3, project_v3_normalized, sub_v3,
};
use bmesh::array::Array;
use bmesh::bmesh_mesh_convert::MeshData;
use dna::ScrewModifierData;
use std::borrow::Cow;

const NONE: usize = usize::MAX;

/// `SV_UNUSED`.
const SV_UNUSED: u32 = u32::MAX;
/// `SV_INVALID`.
const SV_INVALID: u32 = u32::MAX - 1;

/// `SV_IS_VALID`.
fn sv_is_valid(v: u32) -> bool {
    v < SV_INVALID
}

/// `ScrewVertConnect`: used for gathering edge connectivity. The edges are numbers of the first slice of edges
/// (the original has pointers to them).
#[derive(Clone, Copy, Debug, Default)]
struct ScrewVertConnect {
    /// Distance from the center axis.
    dist_sq: f32,
    /// Location relative to the transformed axis.
    co: Float3,
    /// 2 verts on either side of this one.
    v: [u32; 2],
    /// Edges on either side, a bit of a waste since each edge ref's 2 edges.
    e: [Option<usize>; 2],
    flag: u8,
}

/// `ScrewVertIter`: walks along a chain of vertices. `v_poin` is the number of the vertex that `v` names, while it
/// is valid.
#[derive(Clone, Copy, Debug, Default)]
struct ScrewVertIter {
    v_poin: Option<usize>,
    v: u32,
    v_other: u32,
    e: Option<usize>,
}

/// `screwvert_iter_init`.
fn screwvert_iter_init(array: &Array<ScrewVertConnect>, v_init: u32, dir: usize) -> ScrewVertIter {
    let mut iter = ScrewVertIter { v: v_init, ..ScrewVertIter::default() };
    if sv_is_valid(v_init) {
        let at = v_init as usize;
        iter.v_poin = Some(at);
        let ([v0, v1], [e0, e1]) = (array[at].v, array[at].e);
        (iter.v_other, iter.e) = if dir == 0 { (v0, e1) } else { (v1, e0) };
    }
    iter
}

/// `screwvert_iter_step`.
fn screwvert_iter_step(array: &Array<ScrewVertConnect>, iter: &mut ScrewVertIter) {
    let Some(current) = iter.v_poin else { return };
    let current = array[current];
    if current.v[0] == iter.v_other {
        iter.v_other = iter.v;
        iter.v = current.v[1];
    } else if current.v[1] == iter.v_other {
        iter.v_other = iter.v;
        iter.v = current.v[0];
    }
    if sv_is_valid(iter.v) {
        let at = iter.v as usize;
        iter.v_poin = Some(at);
        let [e0, e1] = array[at].e;
        iter.e = if e0 == iter.e { e1 } else { e0 };
    } else {
        iter.e = None;
        iter.v_poin = None;
    }
}

/// `dist_signed_squared_to_plane_v3` (until blenlib has it).
fn dist_signed_squared_to_plane_v3(p: Float3, plane: Plane) -> f32 {
    let len_sq = len_squared_v3([plane[0], plane[1], plane[2]]);
    let side = plane_point_side_v3(plane, p);
    let fac = side / len_sq;
    (len_sq * (fac * fac)).copysign(side)
}

/// `mesh_remove_doubles_on_axis`: the vertices near the axis are moved onto it and merged over all the steps.
fn mesh_remove_doubles_on_axis(
    mut result: MeshData,
    totvert: usize,
    step_tot: usize,
    axis_vec: Float3,
    axis_offset: Option<Float3>,
    merge_threshold: f32,
) -> MeshData {
    let mut vert_tag = vec![false; totvert];
    let merge_threshold_sq = merge_threshold * merge_threshold;
    let mut tot_doubles = 0usize;
    for i in 0..totvert {
        let Some(&position) = result.positions.get(i) else { break };
        let axis_co = match axis_offset {
            Some(offset) => {
                let offset_co = sub_v3(position, offset);
                add_v3(project_v3_normalized(offset_co, axis_vec), offset)
            }
            None => project_v3_normalized(position, axis_vec),
        };
        let dist_sq = len_squared_v3v3(axis_co, position);
        if dist_sq <= merge_threshold_sq {
            if let Some(tag) = vert_tag.get_mut(i) {
                *tag = true;
            }
            tot_doubles += 1;
            if let Some(p) = result.positions.get_mut(i) {
                *p = axis_co;
            }
        }
    }
    if tot_doubles == 0 {
        return result;
    }
    let tot = totvert * step_tot;
    // Vertices that aren't merged point at themselves, as `mesh_merge_verts` expects.
    let mut full_doubles_map: Vec<i32> = (0..tot).map(|i| i32::try_from(i).unwrap_or(-1)).collect();
    let mut tot_doubles_left = tot_doubles;
    for i in 0..totvert {
        if vert_tag.get(i).copied().unwrap_or(false) {
            let mut at = totvert + i;
            for _ in 1..step_tot {
                if let Some(target) = full_doubles_map.get_mut(at) {
                    *target = i32::try_from(i).unwrap_or(-1);
                }
                at += totvert;
            }
            tot_doubles_left -= 1;
            if tot_doubles_left == 0 {
                break;
            }
        }
    }
    // TODO(mano-wii) in the original: polygons with all vertices merged are the ones that form duplicates, so the
    // duplicate face test could be skipped.
    mesh_merge_verts(&result, &full_doubles_map, false)
}

/// The part of `modify_mesh` that orders the edges so the faces come out flipped the right way
/// (`MOD_SCREW_NORMAL_CALC`): `edges` are the first slice of edges, with their vertices in the order of the faces.
fn order_edges_by_loops(
    positions: &[[f32; 3]],
    edges: &mut Array<[i32; 2]>,
    axis: usize,
    other_axes: (usize, usize),
    mtx_tx: Option<&Float4x4>,
    angle: f32,
) {
    let totvert = positions.len();
    let totedge = edges.len();
    let component = |co: Float3, i: usize| co.get(i).copied().unwrap_or(0.0);
    let mut vert_connect: Array<ScrewVertConnect> = Array::new(totvert);
    if totedge == 0 {
        return;
    }
    for (i, &position) in positions.iter().enumerate() {
        // Location relative to the axis object, if there is one.
        let co = mtx_tx.map_or(position, |m| m.transform_point(position));
        let vc = &mut vert_connect[i];
        vc.co = co;
        vc.flag = 0;
        vc.e = [None, None];
        vc.v = [SV_UNUSED, SV_UNUSED];
        // Length in 2D, don't `sqrt` because this is only for comparison.
        vc.dist_sq = component(co, other_axes.0) * component(co, other_axes.0)
            + component(co, other_axes.1) * component(co, other_axes.1);
    }

    // This loop builds connectivity info for verts.
    for i in 0..totedge {
        let [a, b] = edges[i];
        let (Ok(a), Ok(b)) = (usize::try_from(a), usize::try_from(b)) else { continue };
        if a >= totvert || b >= totvert {
            continue;
        }
        for (this, other) in [(a, b), (b, a)] {
            let vc = &mut vert_connect[this];
            if vc.v[0] == SV_UNUSED {
                vc.v[0] = other as u32;
                vc.e[0] = Some(i);
            } else if vc.v[1] == SV_UNUSED {
                vc.v[1] = other as u32;
                vc.e[1] = Some(i);
            } else {
                // Error value, don't use: 3 edges on a vert.
                vc.v = [SV_INVALID, SV_INVALID];
            }
        }
    }

    // Find the first vert.
    for i in 0..totvert {
        // Now do search for connected verts, order all edges and flip them so resulting faces are flipped the right way.
        let mut vc_tot_linked = 0u32;
        if vert_connect[i].flag != 0 {
            continue;
        }
        let (mut v_best, mut ed_loop_closed) = (SV_UNUSED, 0usize);
        let mut fl = -1.0f32;
        let mut ed_loop_flip = false;

        for j in 0..2 {
            let mut lt_iter = screwvert_iter_init(&vert_connect, i as u32, j);
            if j == 1 {
                screwvert_iter_step(&vert_connect, &mut lt_iter);
            }
            while let Some(at) = lt_iter.v_poin {
                if vert_connect[at].flag != 0 {
                    ed_loop_closed = 1; // circle
                    break;
                }
                vert_connect[at].flag = 1;
                vc_tot_linked += 1;
                if fl <= vert_connect[at].dist_sq {
                    fl = vert_connect[at].dist_sq;
                    v_best = lt_iter.v;
                }
                screwvert_iter_step(&vert_connect, &mut lt_iter);
                if lt_iter.v_poin.is_none() {
                    break;
                }
            }
        }

        // Now we have a collection of used edges. Flip their edges the right way.
        if vc_tot_linked <= 1 {
            continue;
        }
        // No best vertex when the distances are NaN: the original reads outside its array then.
        let Some(&vc_tmp) = vert_connect.at(v_best as usize) else { continue };
        let co_of = |v: u32| vert_connect[v as usize].co;

        if sv_is_valid(vc_tmp.v[0]) && sv_is_valid(vc_tmp.v[1]) {
            // Edge connects on each side! Find out which is higher.
            let (tmpf1, tmpf2) = (co_of(vc_tmp.v[0]), co_of(vc_tmp.v[1]));
            let vf_1 = component(tmpf1, axis);
            let vf_2 = component(tmpf2, axis);
            let vf_best = component(vc_tmp.co, axis);
            if vf_1 < vf_best && vf_best < vf_2 {
                ed_loop_flip = false;
            } else if vf_1 > vf_best && vf_best > vf_2 {
                ed_loop_flip = true;
            } else {
                // Not so simple to work out which edge is higher.
                let tmp_vec1 = normalize_v3(sub_v3(tmpf1, vc_tmp.co)).0;
                let tmp_vec2 = normalize_v3(sub_v3(tmpf2, vc_tmp.co)).0;
                ed_loop_flip = component(tmp_vec1, axis) < component(tmp_vec2, axis);
            }
        } else if sv_is_valid(vc_tmp.v[0]) {
            // Vertex only connected on 1 side.
            // Best is above; below or even: in the even case we can't know what to do.
            ed_loop_flip = component(co_of(vc_tmp.v[0]), axis) < component(vc_tmp.co, axis);
        }

        // The flip option of the modifier is done at face level so copying group slices is easier.
        if angle < 0.0 {
            ed_loop_flip = !ed_loop_flip;
        }

        // If it's closed, we only need 1 loop.
        for j in ed_loop_closed..2 {
            let mut lt_iter = screwvert_iter_init(&vert_connect, v_best, j);
            if let Some(at) = lt_iter.v_poin {
                // So a non loop will traverse the other side.
                vert_connect[at].flag = 1;
            }
            // If this is the vert off the best vert and the best vert has 2 edges connected to it then swap the
            // flip direction.
            if j == 1 && sv_is_valid(vc_tmp.v[0]) && sv_is_valid(vc_tmp.v[1]) {
                ed_loop_flip = !ed_loop_flip;
            }
            while let Some(at) = lt_iter.v_poin {
                if vert_connect[at].flag == 2 {
                    break;
                }
                vert_connect[at].flag = 2;
                if let Some(e) = lt_iter.e {
                    let edge = &mut edges[e];
                    let flip_when = if i64::from(lt_iter.v) == i64::from(edge[0]) {
                        Some(false)
                    } else if i64::from(lt_iter.v) == i64::from(edge[1]) {
                        Some(true)
                    } else {
                        None
                    };
                    if flip_when == Some(ed_loop_flip) {
                        edge.swap(0, 1);
                    }
                }
                screwvert_iter_step(&vert_connect, &mut lt_iter);
            }
        }
    }
}

/// What the UVs of one quad need: its corners are the copies of the edge's two corners, or all new.
#[derive(Clone, Copy)]
struct QuadUv {
    /// `has_mloop_orig`.
    copied: bool,
    uv_u_offset_a: f32,
    uv_u_offset_b: f32,
    uv_v_offset_a: f32,
    uv_v_offset_b: f32,
}

/// `modify_mesh`.
#[must_use]
pub fn modify_mesh(ltmd: &ScrewModifierData, ctx: &ModifierEvalContext<'_>, mesh: MeshData) -> MeshData {
    use std::f32::consts::PI;
    let use_render_params = ctx.use_render;
    let mut step_tot: u32 = if use_render_params { ltmd.render_steps } else { ltmd.steps };
    let do_flip = ltmd.flag & MOD_SCREW_NORMAL_FLIP != 0;
    let quad_ord = [
        if do_flip { 3 } else { 0 },
        if do_flip { 2 } else { 1 },
        if do_flip { 1 } else { 2 },
        if do_flip { 0 } else { 3 },
    ];
    let quad_ord_ofs = [if do_flip { 2 } else { 0 }, 1, if do_flip { 0 } else { 2 }, 3];

    let totvert = mesh.positions.len();
    let totedge = mesh.edges.len();
    let faces_num = mesh.faces_num();

    // Don't do anything?
    if totvert == 0 {
        let mut result = new_for_eval(&mesh);
        for domain in DOMAINS {
            gather_domain(&mesh, &mut result, domain, &[]);
        }
        return result;
    }

    // The original reads outside the vectors for an axis above 2 (the settings only allow 0 to 2).
    let axis = usize::from(ltmd.axis).min(2);
    let other_axes = match axis {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    };
    let unit_axis = [0, 1, 2].map(|i| if i == axis { 1.0f32 } else { 0.0 });
    let mut axis_vec = unit_axis;

    let mut angle = ltmd.angle;
    let mut screw_ofs = ltmd.screw_ofs;
    let mut axis_char = 'X';
    // Transform the coords by an object relative to this object's transformation.
    let ob_axis = ctx.object_at(ltmd.ob_axis);
    let mtx_tx: Option<Float4x4> = ob_axis.map(|ob| {
        // Calculate the matrix relative to the axis object.
        let inverse = ctx.object.object_to_world.inverted().unwrap_or(Float4x4::ZERO);
        inverse.mul(&ob.object_to_world)
    });

    if let Some(mtx_tx) = &mtx_tx {
        // Calculate the axis vector: only the rotation component.
        axis_vec = normalize_v3(mtx_tx.transform_direction(axis_vec)).0;
        // Screw.
        if ltmd.flag & MOD_SCREW_OBJECT_OFFSET != 0 {
            // Find the offset along this axis relative to this object's matrix.
            let totlen = len_v3(mtx_tx.location());
            screw_ofs = if totlen != 0.0 {
                // A zero axis (the axis object scaled to nothing along it) gives 0 here, not 0 / 0.
                closest_to_line_v3(mtx_tx.location(), [0.0; 3], axis_vec).1
            } else {
                0.0
            };
        }
    } else {
        // 'X' + axis. Useful to be able to use the axis vector in some cases still.
        axis_char = char::from(b'X'.wrapping_add(ltmd.axis));
        axis_vec = unit_axis;
    }

    // Apply the multiplier.
    angle *= ltmd.iter as f32;
    screw_ofs *= ltmd.iter as f32;
    let mut uv_u_scale = 1.0 / step_tot as f32;

    // Multiplying the steps is a bit tricky, this works best.
    step_tot = (step_tot.wrapping_add(1)).wrapping_mul(ltmd.iter).wrapping_sub(ltmd.iter.wrapping_sub(1));

    // Will the screw be closed? Smaller than `FLT_EPSILON * 100` gives problems with float precision so it's never
    // closed.
    let close;
    if screw_ofs.abs() <= f32::EPSILON * 100.0
        && ((angle.abs()) - PI * 2.0).abs() <= f32::EPSILON * 100.0
        && step_tot > 3
    {
        close = true;
        step_tot -= 1;
        screw_ofs = 0.0;
    } else {
        close = false;
        step_tot = step_tot.max(2);
    }
    let step_tot = step_tot as usize;

    // The count of vertices and edges the original gets from the sizes.
    let max_verts = totvert * step_tot;
    let max_polys = if close { totedge * step_tot } else { totedge * (step_tot - 1) };
    // The original counts in `uint` and makes a mesh of `int` sizes: past `INT_MAX` elements its counts wrap and it
    // writes outside what it allocated. Here the modifier says so and leaves the mesh as it is.
    let max_edges = totvert * (step_tot - usize::from(!close)) + totedge * step_tot;
    let fits = |n: usize| i32::try_from(n).is_ok();
    if !(fits(max_verts) && fits(max_edges) && max_polys.checked_mul(4).is_some_and(fits)) {
        ctx.set_error("the screw would make more elements than a mesh can hold");
        return mesh;
    }

    if ltmd.flag & MOD_SCREW_UV_STRETCH_U == 0 {
        uv_u_scale = (uv_u_scale / ltmd.iter as f32) * (angle / (PI * 2.0));
    }

    // The `screw_ofs` cannot change from now on.
    let do_remove_doubles = ltmd.flag & MOD_SCREW_MERGE != 0 && screw_ofs == 0.0;

    let uv_names = uv_map_names(&mesh);
    let use_uvs = !uv_names.is_empty();
    let use_flat_shading = ltmd.flag & MOD_SCREW_SMOOTH_SHADING == 0;

    // UV coords.
    let mut uv_v_minmax = [f32::MAX, -f32::MAX];
    let mut uv_axis_plane: Plane = [0.0; 4];
    let mut uv_v_range_inv = 0.0f32;
    if use_uvs {
        uv_axis_plane = plane_from_point_normal_v3([0.0; 3], axis_vec);
        if ltmd.flag & MOD_SCREW_UV_STRETCH_V != 0 {
            for &co in &mesh.positions {
                let v = dist_signed_squared_to_plane_v3(co, uv_axis_plane);
                uv_v_minmax[0] = v.min(uv_v_minmax[0]);
                uv_v_minmax[1] = v.max(uv_v_minmax[1]);
            }
            uv_v_minmax[0] = blenlib::math_base::sqrtf_signed(uv_v_minmax[0]);
            uv_v_minmax[1] = blenlib::math_base::sqrtf_signed(uv_v_minmax[1]);
        }
        uv_v_range_inv = uv_v_minmax[1] - uv_v_minmax[0];
        uv_v_range_inv = if uv_v_range_inv != 0.0 { 1.0 / uv_v_range_inv } else { 0.0 };
    }

    // The first set of verts, and of edges.
    let mut positions = mesh.positions.clone();
    positions.resize(max_verts, [0.0; 3]);
    let mut edges: Array<[i32; 2]> = Array::with_capacity(totedge * step_tot + totvert * step_tot);
    mesh.edges.iter().for_each(|&e| edges.push(e));

    // Build face -> edge map.
    let mut edge_face_map: Option<Vec<usize>> = None; // orig edge to orig face
    let mut vert_loop_map: Option<Vec<usize>> = None; // orig vert to orig loop
    if faces_num != 0 {
        let mut edge_face = vec![NONE; totedge];
        let mut vert_loop = vec![NONE; totvert];
        for i in 0..faces_num {
            for corner in mesh.face(i) {
                let vert_i = mesh.corner_verts.get(corner).copied().unwrap_or(0);
                let edge_i = mesh.corner_edges.get(corner).copied().unwrap_or(0);
                if let Some(f) = edge_face.get_mut(edge_i as usize) {
                    *f = i;
                }
                if let Some(l) = vert_loop.get_mut(vert_i as usize) {
                    *l = corner;
                }
                // Also order edges based on faces.
                if edges[edge_i as usize][0] != vert_i {
                    edges[edge_i as usize].swap(0, 1);
                }
            }
        }
        edge_face_map = Some(edge_face);
        vert_loop_map = Some(vert_loop);
    }

    if ltmd.flag & MOD_SCREW_NORMAL_CALC != 0 {
        // Normal calculation (for face flipping): sort edge verts for correct face flipping. Not really needed but
        // face flipping is nice.
        order_edges_by_loops(&mesh.positions, &mut edges, axis, other_axes, mtx_tx.as_ref(), angle);
    }
    // Done with edge connectivity based normal flipping.

    // Add the slices of verts, and the edges between them.
    for step in 1..step_tot {
        let varray_stride = totvert * step;
        // Rotation matrix.
        let step_angle = (angle / (step_tot - usize::from(!close)) as f32) * step as f32;
        let mat3 = if mtx_tx.is_some() {
            axis_angle_normalized_to_mat3(axis_vec, step_angle.sin(), step_angle.cos())
        } else {
            axis_angle_single_to_mat3(axis_char, step_angle)
        };
        let mut mat = mat3.to_4x4();
        if screw_ofs != 0.0 {
            let offset = madd_v3_fl([0.0; 3], axis_vec, screw_ofs * (step as f32 / (step_tot - 1) as f32));
            mat = mat.with_location(offset);
        }
        // Set location.
        for j in 0..totvert {
            let mut co = positions.get(j).copied().unwrap_or_default();
            if let Some(mtx_tx) = &mtx_tx {
                co = sub_v3(co, mtx_tx.location());
                co = mat.transform_point(co);
                co = add_v3(co, mtx_tx.location());
            } else {
                co = mat.transform_point(co);
            }
            if let Some(p) = positions.get_mut(varray_stride + j) {
                *p = co;
            }
            // Add the new edge.
            let first = varray_stride + j;
            edges.push([idx(first), idx(first) - idx(totvert)]);
        }
    }

    if close {
        // Last loop of edges, previous loop doesn't account for the last set of edges.
        let varray_stride = (step_tot - 1) * totvert;
        for i in 0..totvert {
            edges.push([idx(i), idx(varray_stride + i)]);
        }
    }

    // More of an offset in this case.
    let edge_offset = totedge + totvert * (step_tot - usize::from(!close));

    let mut corner_verts = Array::<i32>::filled(max_polys * 4, 0);
    let mut corner_edges = Array::<i32>::filled(max_polys * 4, 0);
    let mut face_from = vec![NONE; max_polys];
    let mut corner_from = vec![NONE; max_polys * 4];
    let mut quad_uvs: Vec<QuadUv> = Vec::with_capacity(if use_uvs { max_polys } else { 0 });
    let mut face_index = 0usize;
    let mut new_loop_index = 0usize;

    for i in 0..totedge {
        let step_last = step_tot - if close { 1 } else { 2 };
        let face_index_orig = edge_face_map.as_ref().map_or(NONE, |m| m.get(i).copied().unwrap_or(NONE));
        let has_mpoly_orig = face_index_orig != NONE;
        let first_edge = edges[i];
        let mloop_index_orig =
            first_edge.map(|k| vert_loop_map.as_ref().map_or(NONE, |m| m.get(k as usize).copied().unwrap_or(NONE)));
        let has_mloop_orig =
            edge_face_map.as_ref().is_some_and(|m| m.get(i).copied() != Some(NONE)) && mloop_index_orig[0] != NONE;

        // For each edge, make a cylinder of quads.
        let mut i1 = first_edge[0] as usize;
        let mut i2 = first_edge[1] as usize;

        let (mut uv_v_offset_a, mut uv_v_offset_b) = (0.0f32, 0.0f32);
        if !has_mloop_orig && use_uvs {
            let pos = |v: i32| positions.get(v as usize).copied().unwrap_or_default();
            uv_v_offset_a = blenlib::math_geom::dist_signed_to_plane_v3(pos(first_edge[0]), uv_axis_plane);
            uv_v_offset_b = blenlib::math_geom::dist_signed_to_plane_v3(pos(first_edge[1]), uv_axis_plane);
            if ltmd.flag & MOD_SCREW_UV_STRETCH_V != 0 {
                uv_v_offset_a = (uv_v_offset_a - uv_v_minmax[0]) * uv_v_range_inv;
                uv_v_offset_b = (uv_v_offset_b - uv_v_minmax[0]) * uv_v_range_inv;
            }
        }

        for step in 0..=step_last {
            // Polygon.
            if has_mpoly_orig && let Some(f) = face_from.get_mut(face_index) {
                *f = face_index_orig;
            }

            // Loop custom data.
            if has_mloop_orig {
                let k = new_loop_index;
                for (slot, from) in [mloop_index_orig[0], mloop_index_orig[1], mloop_index_orig[1], mloop_index_orig[0]]
                    .into_iter()
                    .enumerate()
                {
                    if let Some(c) = corner_from.get_mut(k + slot) {
                        *c = from;
                    }
                }
            }
            if use_uvs {
                quad_uvs.push(QuadUv {
                    copied: has_mloop_orig,
                    uv_u_offset_a: step as f32 * uv_u_scale,
                    uv_u_offset_b: (step + 1) as f32 * uv_u_scale,
                    uv_v_offset_a,
                    uv_v_offset_b,
                });
            }

            // Loop data.
            let at = new_loop_index;
            let set = |verts: &mut Array<i32>, edges_of: &mut Array<i32>, v: [usize; 4], e: [usize; 4]| {
                for (&slot, v) in quad_ord.iter().zip(v) {
                    verts[at + slot] = idx(v);
                }
                for (&slot, e) in quad_ord_ofs.iter().zip(e) {
                    edges_of[at + slot] = idx(e);
                }
            };
            let ring = edge_offset + step + i * (step_tot - 1);
            if !(close && step == step_last) {
                // Regular segments.
                set(
                    &mut corner_verts,
                    &mut corner_edges,
                    [i1, i2, i2 + totvert, i1 + totvert],
                    [if step == 0 { i } else { ring - 1 }, totedge + i2, ring, totedge + i1],
                );
                // New vertical edge.
                if step != 0 {
                    // The first set is already done.
                    edges.push([idx(i1), idx(i2)]);
                }
                i1 += totvert;
                i2 += totvert;
            } else {
                // Last segment.
                set(
                    &mut corner_verts,
                    &mut corner_edges,
                    [i1, i2, first_edge[1] as usize, first_edge[0] as usize],
                    [ring - 1, totedge + i2, i, totedge + i1],
                );
            }

            new_loop_index += 4;
            face_index += 1;
        }

        // New vertical edge.
        edges.push([idx(i1), idx(i2)]);
    }

    let mut result = new_for_eval(&mesh);
    result.positions = positions;
    result.edges = edges.into_vec();
    result.face_offsets = (0..=max_polys).map(|f| idx(f * 4)).collect();
    result.corner_verts = corner_verts.into_vec();
    result.corner_edges = corner_edges.into_vec();
    // `vert_interp.copy(0, stride, totvert)` for each slice.
    let vert_from: Vec<usize> = (0..max_verts).map(|v| v % totvert).collect();
    gather_domain(&mesh, &mut result, AttrDomain::Point, &vert_from);
    // `edge_interp` is never used to copy.
    let edge_from = vec![NONE; result.edges.len()];
    gather_domain(&mesh, &mut result, AttrDomain::Edge, &edge_from);
    gather_domain(&mesh, &mut result, AttrDomain::Face, &face_from);
    gather_domain(&mesh, &mut result, AttrDomain::Corner, &corner_from);

    // The new faces have no original to copy: `sharp_face` from the setting, `material_index` 0. Both are always
    // there.
    let mut sharp = bool_attribute(&result, "sharp_face", AttrDomain::Face);
    for (f, &from) in face_from.iter().enumerate() {
        if from == NONE {
            sharp[f] = use_flat_shading;
        }
    }
    let sharp: Vec<u8> = sharp.iter().map(|&b| u8::from(b)).collect();
    set_attribute(&mut result, "sharp_face", AttrDomain::Face, AttrValues::Bool(Cow::Owned(sharp)));
    edit_int_attribute(&mut result, "material_index", AttrDomain::Face, |_| {});

    // The UVs of each quad.
    if use_uvs {
        for name in &uv_names {
            let Some(uv_map) = uv_map_mut(&mut result, name) else { continue };
            for (f, quad) in quad_uvs.iter().enumerate() {
                let corners = f * 4;
                let (ua, ub, va, vb) = (quad.uv_u_offset_a, quad.uv_u_offset_b, quad.uv_v_offset_a, quad.uv_v_offset_b);
                if quad.copied {
                    for (&slot, offset) in quad_ord.iter().zip([ua, ua, ub, ub]) {
                        if let Some(uv) = uv_map.get_mut(corners + slot) {
                            uv[0] += offset;
                        }
                    }
                } else {
                    for (&slot, value) in quad_ord.iter().zip([[ua, va], [ua, vb], [ub, vb], [ub, va]]) {
                        if let Some(uv) = uv_map.get_mut(corners + slot) {
                            *uv = value;
                        }
                    }
                }
            }
        }
    }

    if do_remove_doubles {
        return mesh_remove_doubles_on_axis(
            result,
            totvert,
            step_tot,
            axis_vec,
            mtx_tx.as_ref().map(Float4x4::location),
            ltmd.merge_dist,
        );
    }
    result
}

/// An index as the arrays of a mesh hold it.
fn idx(i: usize) -> i32 {
    i32::try_from(i).unwrap_or(i32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dna_modifier_types::DnaDefault;
    use crate::modifier::Object;
    use std::collections::HashMap;

    fn edge() -> MeshData {
        MeshData { positions: vec![[1.0, 0.0, 0.0], [1.0, 0.0, 1.0]], edges: vec![[0, 1]], ..MeshData::default() }
    }

    /// An axis object scaled to nothing along the axis: `closest_to_ray_v3` answers 0 for the zero axis, so the
    /// offset is 0 and no position is NaN.
    #[test]
    fn object_offset_on_a_zero_axis() {
        let own = Object::default();
        let axis = Object {
            object_to_world: Float4x4::from_scale([1.0, 1.0, 0.0]).with_location([1.0, 2.0, 3.0]),
            ..Object::default()
        };
        let objects = HashMap::from([(dna::Ptr(8), axis)]);
        let ctx = ModifierEvalContext::new(&own, &objects);
        let mut md = ScrewModifierData::new();
        md.ob_axis = dna::Ptr(8);
        md.flag |= MOD_SCREW_OBJECT_OFFSET;
        let result = modify_mesh(&md, &ctx, edge());
        assert_eq!(result.positions.len(), 2 * 16);
        assert!(result.positions.iter().flatten().all(|x| x.is_finite()), "{:?}", &result.positions[..4]);
    }

    /// More elements than a mesh's `int` counts hold: the mesh stays as it is, with a message.
    #[test]
    fn too_many_steps() {
        let own = Object::default();
        let objects = HashMap::new();
        let ctx = ModifierEvalContext::new(&own, &objects);
        let mut md = ScrewModifierData::new();
        md.steps = 1 << 31;
        let result = modify_mesh(&md, &ctx, edge());
        assert_eq!(result.positions.len(), 2);
        assert!(ctx.error().is_some());
        md.steps = 1 << 20;
        let result = modify_mesh(&md, &ctx, edge());
        assert_eq!(result.positions.len(), 2 << 20);
    }
}
