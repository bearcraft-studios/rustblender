// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_correctivesmooth.cc (v5.3.1).

//! Smooths the deformation of a mesh and puts back the detail the smoothing took (the "delta mush").
//!
//! Not ported, and answered where it happens: `blend_write` / `blend_read` (the file side), the panel, and the
//! delta cache (`delta_cache`, `store_cache_settings`, `cache_settings_equal`): the deltas are worked out at every
//! evaluation, which is what the original does whenever its cache is stale, so the result is the same. In edit
//! mode `ob->data` is read as the object's own positions (`ModifierEvalContext::original_positions`).

use crate::deform::VertexGroup;
use crate::dna_modifier_types::*;
use crate::mesh_build::at;
use crate::modifier::ModifierEvalContext;
use blenlib::math_geom::safe_acos_approx;
use blenlib::math_matrix::Float3x3;
use blenlib::math_vector::{compare, cross_v3, dot_v3, len_v3, madd_v3_fl, mul_v3_fl, normalize_v3, sub_v3};
use bmesh::bmesh_mesh_convert::MeshData;
use dna::{CorrectiveSmoothModifierData, str_of};

type Float3 = [f32; 3];

/// `mesh_get_weights`: the weights of the group, turned round if asked.
fn mesh_get_weights(group: &VertexGroup<'_>, verts_num: usize) -> Vec<f32> {
    // `VertexGroup::weight` turns the weight round for `use_invert_vgroup`: `1.0f - w`.
    (0..verts_num).map(|i| group.weight(i)).collect()
}

/// `mesh_get_boundaries`: vertices of edges that belong to one face only get weight 0.
fn mesh_get_boundaries(mesh: &MeshData, smooth_weights: &mut [f32]) {
    // Flag boundary edges so only boundaries are set to 1.
    let mut boundaries = vec![0u8; mesh.edges.len()];
    for i in 0..mesh.faces_num() {
        let face = mesh.face(i);
        for corner in face.start..face.end {
            let edge = mesh.corner_edges.get(corner).map_or(usize::MAX, |&e| at(e));
            if let Some(e_value) = boundaries.get_mut(edge) {
                // `*e_value |= uint8_t((*e_value) + 1)`.
                *e_value |= e_value.wrapping_add(1);
            }
        }
    }
    for (i, &[a, b]) in mesh.edges.iter().enumerate() {
        if boundaries.get(i) == Some(&1) {
            for v in [a, b] {
                if let Some(w) = smooth_weights.get_mut(at(v)) {
                    *w = 0.0;
                }
            }
        }
    }
}

/// How many edges each vertex has, as floats (`vertex_edge_count_div` before it is turned into a factor).
fn vertex_edge_counts(mesh: &MeshData, verts_num: usize) -> Vec<f32> {
    let mut count = vec![0.0f32; verts_num];
    for &[a, b] in &mesh.edges {
        for v in [a, b] {
            if let Some(c) = count.get_mut(at(v)) {
                *c += 1.0;
            }
        }
    }
    count
}

/// `smooth_iter__simple`: simple weighted smoothing (average of surrounding vertices).
fn smooth_iter_simple(
    csmd: &CorrectiveSmoothModifierData,
    mesh: &MeshData,
    vertex_cos: &mut [Float3],
    smooth_weights: Option<&[f32]>,
    mut iterations: u32,
) {
    let lambda = csmd.lambda;
    let verts_num = vertex_cos.len();
    let mut smooth_data = vec![[0.0f32; 3]; verts_num];
    let mut vertex_edge_count_div = vertex_edge_counts(mesh, verts_num);

    // A little confusing, but we can include 'lambda' and smoothing weight here to avoid multiplying for
    // every iteration.
    for (i, div) in vertex_edge_count_div.iter_mut().enumerate() {
        let inverse = if *div != 0.0 { 1.0 / *div } else { 1.0 };
        *div = match smooth_weights {
            None => lambda * inverse,
            Some(w) => w.get(i).copied().unwrap_or(0.0) * lambda * inverse,
        };
    }

    // Main smoothing loop.
    while iterations > 0 {
        iterations -= 1;
        for &[a, b] in &mesh.edges {
            let (a, b) = (at(a), at(b));
            let (Some(&co_a), Some(&co_b)) = (vertex_cos.get(a), vertex_cos.get(b)) else { continue };
            let edge_dir = sub_v3(co_b, co_a);
            if let Some(d) = smooth_data.get_mut(a) {
                *d = [d[0] + edge_dir[0], d[1] + edge_dir[1], d[2] + edge_dir[2]];
            }
            if let Some(d) = smooth_data.get_mut(b) {
                *d = [d[0] - edge_dir[0], d[1] - edge_dir[1], d[2] - edge_dir[2]];
            }
        }
        for ((co, sd), &div) in vertex_cos.iter_mut().zip(&mut smooth_data).zip(&vertex_edge_count_div) {
            *co = madd_v3_fl(*co, *sd, div);
            // Zero for the next iteration (saves memset on entire array).
            *sd = [0.0; 3];
        }
    }
}

/// `smooth_iter__length_weight`: edge-length weighted smoothing.
fn smooth_iter_length_weight(
    csmd: &CorrectiveSmoothModifierData,
    mesh: &MeshData,
    vertex_cos: &mut [Float3],
    smooth_weights: Option<&[f32]>,
    mut iterations: u32,
) {
    let eps = f32::EPSILON * 10.0;
    // NOTE: the way this smoothing method works, its approx half as strong as the simple-smooth, and 2.0
    // rarely spikes, double the value for consistent behavior.
    let lambda = csmd.lambda * 2.0;
    let verts_num = vertex_cos.len();
    // The delta and the sum of the lengths of the edges, per vertex.
    let mut smooth_data = vec![([0.0f32; 3], 0.0f32); verts_num];
    let vertex_edge_count = vertex_edge_counts(mesh, verts_num);

    // Main smoothing loop.
    while iterations > 0 {
        iterations -= 1;
        for &[a, b] in &mesh.edges {
            let (a, b) = (at(a), at(b));
            let (Some(&co_a), Some(&co_b)) = (vertex_cos.get(a), vertex_cos.get(b)) else { continue };
            let edge_dir = sub_v3(co_b, co_a);
            let edge_dist = len_v3(edge_dir);
            // Weight by distance.
            let edge_dir = mul_v3_fl(edge_dir, edge_dist);
            if let Some((d, sum)) = smooth_data.get_mut(a) {
                *d = [d[0] + edge_dir[0], d[1] + edge_dir[1], d[2] + edge_dir[2]];
                *sum += edge_dist;
            }
            if let Some((d, sum)) = smooth_data.get_mut(b) {
                *d = [d[0] - edge_dir[0], d[1] - edge_dir[1], d[2] - edge_dir[2]];
                *sum += edge_dist;
            }
        }
        for (i, ((co, (delta, length_sum)), &count)) in
            vertex_cos.iter_mut().zip(&mut smooth_data).zip(&vertex_edge_count).enumerate()
        {
            // Divide by sum of all neighbor distances (weighted) and amount of neighbors, (mean average).
            let div = *length_sum * count;
            if div > eps {
                // The fast path without weights does this in one step: `madd_v3_v3fl(co, delta, lambda / div)`.
                let lambda = match smooth_weights {
                    None => lambda,
                    Some(w) => lambda * w.get(i).copied().unwrap_or(0.0),
                };
                *co = madd_v3_fl(*co, *delta, lambda / div);
            }
            // Zero for the next iteration (saves memset on entire array).
            *delta = [0.0; 3];
            *length_sum = 0.0;
        }
    }
}

/// `smooth_iter`.
fn smooth_iter(
    csmd: &CorrectiveSmoothModifierData,
    mesh: &MeshData,
    vertex_cos: &mut [Float3],
    smooth_weights: Option<&[f32]>,
    iterations: u32,
) {
    match csmd.smooth_type {
        MOD_CORRECTIVESMOOTH_SMOOTH_LENGTH_WEIGHT => {
            smooth_iter_length_weight(csmd, mesh, vertex_cos, smooth_weights, iterations);
        }
        // `MOD_CORRECTIVESMOOTH_SMOOTH_SIMPLE`
        _ => smooth_iter_simple(csmd, mesh, vertex_cos, smooth_weights, iterations),
    }
}

/// `smooth_verts`.
fn smooth_verts(
    csmd: &CorrectiveSmoothModifierData,
    mesh: &MeshData,
    group: Option<&VertexGroup<'_>>,
    vertex_cos: &mut [Float3],
) {
    let mut smooth_weights = None;
    if group.is_some() || csmd.flag & MOD_CORRECTIVESMOOTH_PIN_BOUNDARY != 0 {
        let mut weights = match group {
            Some(group) => mesh_get_weights(group, vertex_cos.len()),
            None => vec![1.0; vertex_cos.len()],
        };
        if csmd.flag & MOD_CORRECTIVESMOOTH_PIN_BOUNDARY != 0 {
            mesh_get_boundaries(mesh, &mut weights);
        }
        smooth_weights = Some(weights);
    }
    // `uint(csmd->repeat)`: a negative count is a huge one in the original; the setting's range stops at 0.
    smooth_iter(csmd, mesh, vertex_cos, smooth_weights.as_deref(), u32::try_from(csmd.repeat.max(0)).unwrap_or(0));
}

/// `calc_tangent_loop`: an orthogonal 3x3 matrix from 2 edge vectors; `None` if this loop should be ignored (have
/// zero influence), where the original leaves the identity in the matrix.
fn calc_tangent_loop(v_dir_prev: Float3, v_dir_next: Float3) -> Option<Float3x3> {
    if compare(v_dir_prev, v_dir_next, f32::EPSILON * 10.0) {
        return None;
    }
    let mut x = v_dir_prev;
    let mut y = v_dir_next;
    let (z, _) = normalize_v3(cross_v3(v_dir_prev, v_dir_next));
    // Make orthogonal using `z` as a basis.
    x = [x[0] + y[0], x[1] + y[1], x[2] + y[2]];
    (x, _) = normalize_v3(x);
    y = cross_v3(z, x);
    Some(Float3x3([x, y, z]))
}

/// What `calc_tangent_spaces` fills: per corner the matrix and, when asked, the weight, and per vertex the sum of
/// the weights of its corners.
struct TangentSpaces {
    spaces: Vec<Float3x3>,
    weights: Vec<f32>,
    weights_per_vertex: Vec<f32>,
}

/// `calc_tangent_spaces`. `with_weights` stands for the original's non-null `r_tangent_weights`.
fn calc_tangent_spaces(mesh: &MeshData, vertex_cos: &[Float3], with_weights: bool) -> TangentSpaces {
    let corners = mesh.corner_verts.len();
    let mut out = TangentSpaces {
        spaces: vec![Float3x3::IDENTITY; corners],
        weights: if with_weights { vec![0.0; corners] } else { Vec::new() },
        weights_per_vertex: if with_weights { vec![0.0; vertex_cos.len()] } else { Vec::new() },
    };
    let co = |corner: usize| {
        let v = mesh.corner_verts.get(corner).map_or(usize::MAX, |&v| at(v));
        vertex_cos.get(v).copied().unwrap_or_default()
    };
    for i in 0..mesh.faces_num() {
        let face = mesh.face(i);
        let (mut next_corner, term_corner) = (face.start, face.end);
        // A face of fewer than two corners has no previous corner: the original reads outside its face there.
        if term_corner < next_corner + 2 {
            continue;
        }
        let mut prev_corner = term_corner - 2;
        let mut curr_corner = term_corner - 1;

        // Needed entering the loop.
        let (mut v_dir_prev, _) = normalize_v3(sub_v3(co(prev_corner), co(curr_corner)));

        while next_corner != term_corner {
            // Re-use the previous value for `v_dir_prev`.
            let (v_dir_next, _) = normalize_v3(sub_v3(co(curr_corner), co(next_corner)));
            let v = mesh.corner_verts.get(curr_corner).map_or(usize::MAX, |&v| at(v));
            match calc_tangent_loop(v_dir_prev, v_dir_next) {
                Some(ts) => {
                    if let Some(s) = out.spaces.get_mut(curr_corner) {
                        *s = ts;
                    }
                    if with_weights {
                        let weight = safe_acos_approx(dot_v3(v_dir_next, v_dir_prev)).abs();
                        if let Some(w) = out.weights.get_mut(curr_corner) {
                            *w = weight;
                        }
                        if let Some(w) = out.weights_per_vertex.get_mut(v) {
                            *w += weight;
                        }
                    }
                }
                None => {
                    // `unit_m3(r_tspace)`: as made above.
                    if with_weights && let Some(w) = out.weights.get_mut(curr_corner) {
                        *w = 0.0;
                    }
                }
            }
            v_dir_prev = v_dir_next;
            prev_corner = curr_corner;
            curr_corner = next_corner;
            next_corner += 1;
        }
        let _ = prev_corner;
    }
    out
}

/// `calc_deltas`: the detail the smoothing takes from the rest shape, in the tangent space of each corner.
fn calc_deltas(
    csmd: &CorrectiveSmoothModifierData,
    mesh: &MeshData,
    group: Option<&VertexGroup<'_>>,
    rest_coords: &[Float3],
) -> Vec<Float3> {
    let mut smooth_vertex_coords = rest_coords.to_vec();
    smooth_verts(csmd, mesh, group, &mut smooth_vertex_coords);
    let tangent = calc_tangent_spaces(mesh, &smooth_vertex_coords, false);

    let mut deltas = vec![[0.0f32; 3]; mesh.corner_verts.len()];
    for (l_index, out) in deltas.iter_mut().enumerate() {
        let v_index = mesh.corner_verts.get(l_index).map_or(usize::MAX, |&v| at(v));
        let (Some(&rest), Some(&smooth)) = (rest_coords.get(v_index), smooth_vertex_coords.get(v_index)) else {
            continue;
        };
        let delta = sub_v3(rest, smooth);
        let ts = tangent.spaces.get(l_index).copied().unwrap_or(Float3x3::IDENTITY);
        // `invert_m3_m3`, else (a matrix that can't be inverted) `transpose_m3_m3`.
        let imat = ts.inverted().unwrap_or_else(|| ts.transposed());
        *out = imat.mul_v3(delta);
    }
    deltas
}

/// `correctivesmooth_modifier_do`. Where the original leaves by its `error` label the points stay as they were.
fn correctivesmooth_modifier_do(
    csmd: &CorrectiveSmoothModifierData,
    ctx: &ModifierEvalContext<'_>,
    mesh: &MeshData,
    vertex_cos: &mut [Float3],
) {
    let use_only_smooth = csmd.flag & MOD_CORRECTIVESMOOTH_ONLY_SMOOTH != 0;
    let group =
        VertexGroup::find(mesh, &str_of(&csmd.defgrp_name), csmd.flag & MOD_CORRECTIVESMOOTH_INVERT_VGROUP != 0);
    let from_bind = csmd.rest_source == MOD_CORRECTIVESMOOTH_RESTSOURCE_BIND;

    // If rest bind_coords are not defined, set them (only run during bind). The original keeps them in the
    // modifier and copies them to the one of the original object; here the caller gets them from the context.
    // A modifier that isn't copied again keeps them for its next evaluations.
    let uid = csmd.modifier.persistent_uid;
    let mut bound: Option<Vec<Float3>> = None;
    if from_bind && csmd.bind_coords_num == u32::MAX {
        bound = ctx.caches.borrow().corrective_smooth.get(&uid).cloned();
    }
    if from_bind && csmd.bind_coords_num == u32::MAX && bound.is_none() {
        // `DEG_is_active(depsgraph)`.
        if ctx.graph_is_active {
            bound = Some(vertex_cos.to_vec());
            ctx.caches.borrow_mut().corrective_smooth.insert(uid, vertex_cos.to_vec());
            ctx.set_bound_coords(uid, vertex_cos.to_vec());
        } else {
            ctx.set_error("Attempt to bind from inactive dependency graph");
        }
    }

    if use_only_smooth {
        smooth_verts(csmd, mesh, group.as_ref(), vertex_cos);
        return;
    }

    let rest_coords: &[Float3] = if from_bind {
        // `csmd->bind_coords` (the one just made, or what the file has).
        let stored = bound.as_deref().or_else(|| ctx.bind_coords.get(&csmd.bind_coords).map(Vec::as_slice));
        let Some(rest) = stored else {
            if csmd.bind_coords.is_null() {
                ctx.set_error("Bind data required");
            } else {
                ctx.set_error("not ported: bind data of the file is not given to the modifier");
            }
            return;
        };
        // If the number of verts has changed, the bind is invalid, so we do nothing. One made here has its
        // points' count (`csmd->bind_coords_num = vertexCos.size()`), a stored one its own.
        let count = bound.as_ref().map_or(csmd.bind_coords_num as usize, Vec::len);
        if count != vertex_cos.len() {
            ctx.set_error(format!("Bind vertex count mismatch: {count} to {}", vertex_cos.len()));
            return;
        }
        let Some(rest) = rest.get(..count) else {
            ctx.set_error("not ported: bind data shorter than its count");
            return;
        };
        rest
    } else {
        // `MOD_CORRECTIVESMOOTH_RESTSOURCE_ORCO`
        let Some(original) = ctx.original_positions.as_deref() else {
            ctx.set_error("Object is not a mesh");
            return;
        };
        if original.len() != vertex_cos.len() {
            ctx.set_error(format!("Original vertex count mismatch: {} to {}", original.len(), vertex_cos.len()));
            return;
        }
        original
    };

    let deltas = calc_deltas(csmd, mesh, group.as_ref(), rest_coords);

    // Do the actual delta mush.
    smooth_verts(csmd, mesh, group.as_ref(), vertex_cos);

    let scale = csmd.scale;
    let tangent = calc_tangent_spaces(mesh, vertex_cos, true);
    for l_index in 0..mesh.corner_verts.len() {
        let v_index = mesh.corner_verts.get(l_index).map_or(usize::MAX, |&v| at(v));
        let weight = tangent.weights.get(l_index).copied().unwrap_or(0.0)
            / tangent.weights_per_vertex.get(v_index).copied().unwrap_or(0.0);
        if weight.is_nan() || weight <= 0.0 {
            // Catches zero & divide by zero.
            continue;
        }
        let ts = tangent.spaces.get(l_index).copied().unwrap_or(Float3x3::IDENTITY);
        let delta = ts.mul_v3(deltas.get(l_index).copied().unwrap_or_default());
        let delta = mul_v3_fl(delta, weight);
        if let Some(co) = vertex_cos.get_mut(v_index) {
            *co = madd_v3_fl(*co, delta, scale);
        }
    }
}

/// `deform_verts`.
pub fn deform_verts(
    csmd: &CorrectiveSmoothModifierData,
    ctx: &ModifierEvalContext<'_>,
    mesh: &MeshData,
    positions: &mut [[f32; 3]],
) {
    correctivesmooth_modifier_do(csmd, ctx, mesh, positions);
}
