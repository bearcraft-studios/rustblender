// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_laplaciansmooth.cc (v5.3.1).

//! Smooths a mesh with the Laplacian operator, solving a sparse least squares system for each repetition.

use crate::deform::VertexGroup;
use crate::dna_modifier_types::*;
use crate::mesh_build::at;
use blenlib::linear_solver::LinearSolver;
use blenlib::math_geom::{area_tri_v3, cotangent_tri_weight_v3, volume_tetrahedron_signed_v3};
use blenlib::math_vector::len_v3v3;
use bmesh::bmesh_mesh_convert::MeshData;
use dna::{LaplacianSmoothModifierData, str_of};

/// `LaplacianSystem`; the arrays hold what the original's pointers do (`edges`, `faces` and `corner_verts` are the mesh's).
struct LaplacianSystem<'a> {
    /// Length weights per edge.
    eweights: Vec<f32>,
    /// Cotangent weights per corner.
    fweights: Vec<[f32; 3]>,
    /// Total area per ring.
    ring_areas: Vec<f32>,
    /// Total sum of lengths (edges) per vertex.
    vlengths: Vec<f32>,
    /// Total sum of weights per vertex.
    vweights: Vec<f32>,
    verts_num: usize,
    /// Number of neighbor faces around a vertex.
    ne_fa_num: Vec<i16>,
    /// Number of neighbor edges around a vertex.
    ne_ed_num: Vec<i16>,
    /// Is zero area or length.
    zerola: Vec<bool>,
    vertex_cos: &'a mut [[f32; 3]],
    mesh: &'a MeshData,
    context: LinearSolver,
    min_area: f32,
    vert_centroid: [f32; 3],
}

/// `init_laplacian_system` (and `memset_laplacian_system(sys, 0)`, the arrays being zero already), with the context
/// of `laplaciansmoothModifier_do`: `EIG_linear_least_squares_solver_new(verts_num, verts_num, 3)`.
fn init_laplacian_system<'a>(mesh: &'a MeshData, vertex_cos: &'a mut [[f32; 3]]) -> LaplacianSystem<'a> {
    let verts_num = vertex_cos.len();
    LaplacianSystem {
        eweights: vec![0.0; mesh.edges.len()],
        fweights: vec![[0.0; 3]; mesh.corner_verts.len()],
        ring_areas: vec![0.0; verts_num],
        vlengths: vec![0.0; verts_num],
        vweights: vec![0.0; verts_num],
        verts_num,
        ne_fa_num: vec![0; verts_num],
        ne_ed_num: vec![0; verts_num],
        zerola: vec![false; verts_num],
        vertex_cos,
        mesh,
        context: LinearSolver::new_least_squares(verts_num, verts_num, 3),
        min_area: 0.00001,
        vert_centroid: [0.0; 3],
    }
}

/// The corners of face `i` as the three loop variables of the original's face loops start: `(next, term)`.
fn corner_range(mesh: &MeshData, i: usize) -> (usize, usize) {
    let face = mesh.face(i);
    (face.start, face.end)
}

/// `compute_volume`.
fn compute_volume(center: [f32; 3], vertex_cos: &[[f32; 3]], mesh: &MeshData) -> f32 {
    let co = |corner: usize| {
        let vert = mesh.corner_verts.get(corner).map_or(0, |&v| at(v));
        vertex_cos.get(vert).copied().unwrap_or_default()
    };
    let mut vol = 0.0f32;
    for i in 0..mesh.faces_num() {
        let (corner_first, corner_term) = corner_range(mesh, i);
        let mut corner_prev = corner_first + 1;
        let mut corner_curr = corner_first + 2;
        // `!=` as the original: a face of fewer than three corners never reaches its end (here it ends the loop).
        while corner_curr < corner_term {
            vol += volume_tetrahedron_signed_v3(center, co(corner_first), co(corner_prev), co(corner_curr));
            corner_prev = corner_curr;
            corner_curr += 1;
        }
    }
    vol.abs()
}

/// `volume_preservation`.
fn volume_preservation(sys: &mut LaplacianSystem<'_>, vini: f32, vend: f32, flag: i16) {
    if vend != 0.0 {
        let beta = (vini / vend).powf(1.0 / 3.0);
        for co in sys.vertex_cos.iter_mut().take(sys.verts_num) {
            for (axis, bit) in
                [MOD_LAPLACIANSMOOTH_X, MOD_LAPLACIANSMOOTH_Y, MOD_LAPLACIANSMOOTH_Z].into_iter().enumerate()
            {
                if flag & bit != 0
                    && let (Some(x), Some(c)) = (co.get_mut(axis), sys.vert_centroid.get(axis))
                {
                    *x = (*x - c) * beta + c;
                }
            }
        }
    }
}

/// The three corners of the original's face loops, as `(prev, curr, next)` corner indices of `face` in the order the
/// loops visit them: `next` runs over the face, `curr` is the corner before it, `prev` the one before that.
fn face_corners(start: usize, term: usize) -> impl Iterator<Item = (usize, usize, usize)> {
    let size = term - start;
    (0..size).map(move |n| {
        let next = start + n;
        let curr = start + (n + size - 1) % size;
        let prev = start + (n + size - 2) % size;
        (prev, curr, next)
    })
}

/// `init_laplacian_matrix`.
fn init_laplacian_matrix(sys: &mut LaplacianSystem<'_>) {
    let mesh = sys.mesh;
    let verts = |c: usize| mesh.corner_verts.get(c).map_or(0, |&v| at(v));
    for (i, &[a, b]) in mesh.edges.iter().enumerate() {
        let (idv1, idv2) = (at(a), at(b));
        let v1 = sys.vertex_cos.get(idv1).copied().unwrap_or_default();
        let v2 = sys.vertex_cos.get(idv2).copied().unwrap_or_default();
        for idv in [idv1, idv2] {
            if let Some(n) = sys.ne_ed_num.get_mut(idv) {
                *n = n.wrapping_add(1);
            }
        }
        let mut w1 = len_v3v3(v1, v2);
        if w1 < sys.min_area {
            for idv in [idv1, idv2] {
                if let Some(z) = sys.zerola.get_mut(idv) {
                    *z = true;
                }
            }
        } else {
            w1 = 1.0 / w1;
        }
        if let Some(w) = sys.eweights.get_mut(i) {
            *w = w1;
        }
    }
    for i in 0..mesh.faces_num() {
        let (start, term) = corner_range(mesh, i);
        // Not ported: a face of one corner (invalid; the original's `corner_prev` is the corner before the face, in
        // another face or off the array). Two corners loop within the face as the original does.
        if term - start < 2 {
            continue;
        }
        for (corner_prev, corner_curr, corner_next) in face_corners(start, term) {
            let (vp, vc, vn) = (verts(corner_prev), verts(corner_curr), verts(corner_next));
            let co = |v: usize| sys.vertex_cos.get(v).copied().unwrap_or_default();
            let (v_prev, v_curr, v_next) = (co(vp), co(vc), co(vn));
            if let Some(n) = sys.ne_fa_num.get_mut(vc) {
                *n = n.wrapping_add(1);
            }
            let areaf = area_tri_v3(v_prev, v_curr, v_next);
            if areaf < sys.min_area
                && let Some(z) = sys.zerola.get_mut(vc)
            {
                *z = true;
            }
            for v in [vp, vc, vn] {
                if let Some(a) = sys.ring_areas.get_mut(v) {
                    *a += areaf;
                }
            }
            let w1 = cotangent_tri_weight_v3(v_curr, v_next, v_prev) / 2.0;
            let w2 = cotangent_tri_weight_v3(v_next, v_prev, v_curr) / 2.0;
            let w3 = cotangent_tri_weight_v3(v_prev, v_curr, v_next) / 2.0;
            if let Some(f) = sys.fweights.get_mut(corner_curr) {
                f[0] += w1;
                f[1] += w2;
                f[2] += w3;
            }
            for (v, w) in [(vc, w2 + w3), (vn, w1 + w3), (vp, w1 + w2)] {
                if let Some(a) = sys.vweights.get_mut(v) {
                    *a += w;
                }
            }
        }
    }
    for (i, &[a, b]) in mesh.edges.iter().enumerate() {
        let (idv1, idv2) = (at(a), at(b));
        // If it is a boundary, apply the scale-dependent umbrella operator only with neighbors in the boundary.
        if is_boundary(sys, idv1) && is_boundary(sys, idv2) {
            let w = sys.eweights.get(i).copied().unwrap_or(0.0);
            for idv in [idv1, idv2] {
                if let Some(l) = sys.vlengths.get_mut(idv) {
                    *l += w;
                }
            }
        }
    }
}

/// `ne_ed_num[v] != ne_fa_num[v]`: the vertex is on a boundary (a ring if its faces are as many as its edges).
fn is_boundary(sys: &LaplacianSystem<'_>, v: usize) -> bool {
    sys.ne_ed_num.get(v) != sys.ne_fa_num.get(v)
}

/// `fill_laplacian_matrix`.
fn fill_laplacian_matrix(sys: &mut LaplacianSystem<'_>) {
    let mesh = sys.mesh;
    let verts = |c: usize| mesh.corner_verts.get(c).map_or(0, |&v| at(v));
    for i in 0..mesh.faces_num() {
        let (start, term) = corner_range(mesh, i);
        // As in `init_laplacian_matrix`.
        if term - start < 2 {
            continue;
        }
        for (corner_prev, corner_curr, corner_next) in face_corners(start, term) {
            let (vp, vc, vn) = (verts(corner_prev), verts(corner_curr), verts(corner_next));
            let fweights = sys.fweights.get(corner_curr).copied().unwrap_or_default();
            let vweight = |sys: &LaplacianSystem<'_>, v: usize| sys.vweights.get(v).copied().unwrap_or(0.0);
            // Is ring if number of faces == number of edges around the vertex.
            let usable = |sys: &LaplacianSystem<'_>, v: usize| {
                !is_boundary(sys, v) && !sys.zerola.get(v).copied().unwrap_or(false)
            };
            if usable(sys, vc) {
                let w = vweight(sys, vc);
                sys.context.matrix_add(vc, vn, f64::from(fweights[2] * w));
                sys.context.matrix_add(vc, vp, f64::from(fweights[1] * w));
            }
            if usable(sys, vn) {
                let w = vweight(sys, vn);
                sys.context.matrix_add(vn, vc, f64::from(fweights[2] * w));
                sys.context.matrix_add(vn, vp, f64::from(fweights[0] * w));
            }
            if usable(sys, vp) {
                let w = vweight(sys, vp);
                sys.context.matrix_add(vp, vc, f64::from(fweights[1] * w));
                sys.context.matrix_add(vp, vn, f64::from(fweights[0] * w));
            }
        }
    }
    for (i, &[a, b]) in mesh.edges.iter().enumerate() {
        let (idv1, idv2) = (at(a), at(b));
        let zero = |v: usize| sys.zerola.get(v).copied().unwrap_or(false);
        // Is boundary.
        if is_boundary(sys, idv1) && is_boundary(sys, idv2) && !zero(idv1) && !zero(idv2) {
            let e = sys.eweights.get(i).copied().unwrap_or(0.0);
            let l1 = sys.vlengths.get(idv1).copied().unwrap_or(0.0);
            let l2 = sys.vlengths.get(idv2).copied().unwrap_or(0.0);
            sys.context.matrix_add(idv1, idv2, f64::from(e * l1));
            sys.context.matrix_add(idv2, idv1, f64::from(e * l2));
        }
    }
}

/// `validate_solution`: moves the vertices to the solution (towards it by `lam`, which is only the sign of lambda).
fn validate_solution(sys: &mut LaplacianSystem<'_>, flag: i16, lambda: f32, lambda_border: f32) {
    let mut vini = 0.0f32;
    if flag & MOD_LAPLACIANSMOOTH_PRESERVE_VOLUME != 0 {
        vini = compute_volume(sys.vert_centroid, sys.vertex_cos, sys.mesh);
    }
    for i in 0..sys.verts_num {
        if sys.zerola.get(i).copied().unwrap_or(false) {
            continue;
        }
        let ring = !is_boundary(sys, i);
        let lam = if ring {
            if lambda >= 0.0 { 1.0f32 } else { -1.0 }
        } else if lambda_border >= 0.0 {
            1.0
        } else {
            -1.0
        };
        for (axis, bit) in [MOD_LAPLACIANSMOOTH_X, MOD_LAPLACIANSMOOTH_Y, MOD_LAPLACIANSMOOTH_Z].into_iter().enumerate()
        {
            if flag & bit != 0 {
                let solved = sys.context.variable_get(axis, i) as f32;
                if let Some(x) = sys.vertex_cos.get_mut(i).and_then(|co| co.get_mut(axis)) {
                    *x += lam * (solved - *x);
                }
            }
        }
    }
    if flag & MOD_LAPLACIANSMOOTH_PRESERVE_VOLUME != 0 {
        let vend = compute_volume(sys.vert_centroid, sys.vertex_cos, sys.mesh);
        volume_preservation(sys, vini, vend, flag);
    }
}

/// `laplaciansmoothModifier_do`.
fn laplaciansmooth_modifier_do(smd: &LaplacianSmoothModifierData, mesh: &MeshData, vertex_cos: &mut [[f32; 3]]) {
    let verts_num = vertex_cos.len();
    let invert_vgroup = smd.flag & MOD_LAPLACIANSMOOTH_INVERT_VGROUP != 0;
    let group = VertexGroup::find(mesh, &str_of(&smd.defgrp_name), invert_vgroup);
    let mut sys = init_laplacian_system(mesh, vertex_cos);
    init_laplacian_matrix(&mut sys);
    let (lambda, lambda_border) = (smd.lambda, smd.lambda_border);
    for iter in 0..smd.repeat.max(0) {
        for i in 0..verts_num {
            let co = sys.vertex_cos.get(i).copied().unwrap_or_default();
            for (axis, &x) in co.iter().enumerate() {
                sys.context.variable_set(axis, i, f64::from(x));
            }
            if iter == 0 {
                for (c, x) in sys.vert_centroid.iter_mut().zip(co) {
                    *c += x;
                }
            }
        }
        if iter == 0 && verts_num > 0 {
            let scale = 1.0 / verts_num as f32;
            for c in &mut sys.vert_centroid {
                *c *= scale;
            }
        }
        for i in 0..verts_num {
            let co = sys.vertex_cos.get(i).copied().unwrap_or_default();
            for (axis, &x) in co.iter().enumerate() {
                sys.context.right_hand_side_add(axis, i, f64::from(x));
            }
            if iter == 0 {
                let wpaint = group.as_ref().map_or(1.0, |g| g.weight(i));
                if !sys.zerola.get(i).copied().unwrap_or(false) {
                    let ring = !is_boundary(&sys, i);
                    let at_i = |values: &[f32]| values.get(i).copied().unwrap_or(0.0);
                    let (vweight, vlength, ring_area) =
                        (at_i(&sys.vweights), at_i(&sys.vlengths), at_i(&sys.ring_areas));
                    let (new_vweight, new_vlength);
                    if smd.flag & MOD_LAPLACIANSMOOTH_NORMALIZED != 0 {
                        let w = vweight;
                        new_vweight = if w == 0.0 { 0.0 } else { -lambda.abs() * wpaint / w };
                        let w = vlength;
                        new_vlength = if w == 0.0 { 0.0 } else { -lambda_border.abs() * wpaint * 2.0 / w };
                        if ring {
                            sys.context.matrix_add(i, i, f64::from(1.0 + lambda.abs() * wpaint));
                        } else {
                            sys.context.matrix_add(i, i, f64::from(1.0 + lambda_border.abs() * wpaint * 2.0));
                        }
                    } else {
                        let w = vweight * ring_area;
                        new_vweight = if w == 0.0 { 0.0 } else { -lambda.abs() * wpaint / (4.0 * w) };
                        let w = vlength;
                        new_vlength = if w == 0.0 { 0.0 } else { -lambda_border.abs() * wpaint * 2.0 / w };
                        if ring {
                            sys.context.matrix_add(i, i, f64::from(1.0 + lambda.abs() * wpaint / (4.0 * ring_area)));
                        } else {
                            sys.context.matrix_add(i, i, f64::from(1.0 + lambda_border.abs() * wpaint * 2.0));
                        }
                    }
                    if let Some(w) = sys.vweights.get_mut(i) {
                        *w = new_vweight;
                    }
                    if let Some(l) = sys.vlengths.get_mut(i) {
                        *l = new_vlength;
                    }
                } else {
                    sys.context.matrix_add(i, i, 1.0);
                }
            }
        }
        if iter == 0 {
            fill_laplacian_matrix(&mut sys);
        }
        if sys.context.solve() {
            validate_solution(&mut sys, smd.flag, lambda, lambda_border);
        }
    }
}

/// `is_disabled`: the modifier is off for X, Y and Z.
#[must_use]
pub fn is_disabled(smd: &LaplacianSmoothModifierData) -> bool {
    smd.flag & (MOD_LAPLACIANSMOOTH_X | MOD_LAPLACIANSMOOTH_Y | MOD_LAPLACIANSMOOTH_Z) == 0
}

/// `deform_verts`.
pub fn deform_verts(smd: &LaplacianSmoothModifierData, mesh: &MeshData, positions: &mut [[f32; 3]]) {
    if positions.is_empty() {
        return;
    }
    laplaciansmooth_modifier_do(smd, mesh, positions);
}
