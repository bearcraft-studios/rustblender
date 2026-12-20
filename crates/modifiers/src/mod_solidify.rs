// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_solidify.cc and modifiers/intern/MOD_solidify_extrude.cc (v5.3.1). Waiting to be ported: the mode for faces that meet in more than twos (`MOD_solidify_nonmanifold.cc`).

//! Gives a surface a thickness.

use crate::deform::{VertexGroup, defgroup_name_index, deform_verts_mut, ensure_deform_verts};
use crate::dna_modifier_types::*;
use crate::mesh_build::{at, edit_float_attribute, edit_int_attribute, float_attribute, gather_domain, new_for_eval};
use crate::modifier::ModifierEvalContext;
use blenkernel::attribute_storage::AttrDomain;
use blenlib::math_vector::{
    add_v3, angle_normalized_v3v3, angle_signed_on_axis_v3v3_v3, len_squared_v3v3, madd_v3_fl, mid_v3_angle_weighted,
    normalize_v3, sub_v3,
};
use bmesh::array::Array;
use bmesh::bmesh_mesh_convert::MeshData;
use bmesh::customdata::DeformWeight;
use bmesh::math_extra::shell_v3v3_normalized_to_dist;
use dna::{SolidifyModifierData, str_of};
use std::f64::consts::PI;

const NONE: usize = usize::MAX;

/// Which faces use an edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Users {
    #[default]
    Unused,
    /// One: the face, and whether the edge runs the other way there.
    One(usize, bool),
    /// More than one.
    Pair,
}

/// The open edges, which get faces between the two sides.
#[derive(Clone, Debug, Default)]
struct Rim {
    verts: Vec<usize>,
    edges: Vec<usize>,
    /// For each vertex its place in `verts`.
    vert_index: Array<usize>,
    users: Array<Users>,
    /// Which corner of its face each edge ends at.
    order: Array<usize>,
}

fn find_rim(mesh: &MeshData) -> Rim {
    let mut rim = Rim {
        vert_index: Array::filled(mesh.positions.len(), NONE),
        users: Array::new(mesh.edges.len()),
        order: Array::new(mesh.edges.len()),
        ..Rim::default()
    };
    for f in 0..mesh.faces_num() {
        for_face_edges(mesh, f, |j, e, v_prev, v| {
            let [v1, v2] = mesh.edges.get(e).copied().unwrap_or_default();
            if rim.users[e] == Users::Unused {
                rim.users[e] = Users::One(f, (v_prev > v) != (v1 < v2));
                rim.order[e] = j;
            } else {
                rim.users[e] = Users::Pair;
            }
        });
    }
    let mut is_at_rim = Array::filled(mesh.positions.len(), false);
    for (e, edge) in mesh.edges.iter().enumerate() {
        if matches!(rim.users[e], Users::One(..)) {
            rim.edges.push(e);
            for v in edge {
                is_at_rim[at(*v)] = true;
            }
        }
    }
    for (v, _) in is_at_rim.iter().enumerate().filter(|x| *x.1) {
        rim.vert_index[v] = rim.verts.len();
        rim.verts.push(v);
    }
    rim
}

/// Each edge of a face with the number of the corner it ends at and its vertices, from the last on.
fn for_face_edges(mesh: &MeshData, f: usize, mut each: impl FnMut(usize, usize, i32, i32)) {
    let face = mesh.face(f);
    let corner = |c: usize| {
        let v = mesh.corner_verts.get(c).copied().unwrap_or(-1);
        (v, mesh.corner_edges.get(c).map_or(NONE, |&e| at(e)))
    };
    let mut prev = corner(face.end.saturating_sub(1));
    for (j, c) in face.enumerate() {
        let this = corner(c);
        each(j, prev.1, prev.0, this.0);
        prev = this;
    }
}

/// `mesh_calc_hq_normal`: normals of vertices from their edges', and the edges with more than two faces.
fn calc_hq_normals(
    mesh: &MeshData,
    face_normals: &Array<[f32; 3]>,
    vert_normals: &Array<[f32; 3]>,
) -> (Array<[f32; 3]>, Array<bool>) {
    let mut faces: Array<(u8, usize, usize)> = Array::new(mesh.edges.len());
    let mut is_nonmanifold = Array::filled(mesh.edges.len(), false);
    for f in 0..mesh.faces_num() {
        for e in mesh.corner_edges.get(mesh.face(f)).unwrap_or(&[]) {
            let e = at(*e);
            let (count, a, b) = faces[e];
            faces[e] = match count {
                0 => (1, f, b),
                1 => (2, a, f),
                _ => {
                    is_nonmanifold[e] = true;
                    (3, a, b)
                }
            };
        }
    }
    let mut normals: Array<[f32; 3]> = Array::new(mesh.positions.len());
    for (e, &[v1, v2]) in mesh.edges.iter().enumerate() {
        let (count, a, b) = faces[e];
        let no = match count {
            1 => face_normals[a],
            2 => mid_v3_angle_weighted(face_normals[a], face_normals[b]),
            _ => continue,
        };
        for v in [at(v1), at(v2)] {
            normals[v] = add_v3(normals[v], no);
        }
    }
    for (v, no) in normals.iter_mut().enumerate() {
        let (new, len) = normalize_v3(*no);
        *no = if len == 0.0 { vert_normals[v] } else { new };
    }
    (normals, is_nonmanifold)
}

/// For each edge its two faces, one each way round; `None` for all others.
fn edge_face_pairs(mesh: &MeshData) -> Array<Option<[usize; 2]>> {
    let mut sides: Array<([usize; 2], bool)> = Array::filled(mesh.edges.len(), ([NONE; 2], false));
    for f in 0..mesh.faces_num() {
        for_face_edges(mesh, f, |_, e, v_prev, v| {
            let [v1, v2] = mesh.edges.get(e).copied().unwrap_or_default();
            let flip = usize::from((v_prev > v) == (v1 < v2));
            let (faces, is_bad) = &mut sides[e];
            match faces.get_mut(flip) {
                Some(side) if *side == NONE => *side = f,
                _ => *is_bad = true,
            }
        });
    }
    sides.iter().map(|&(faces, is_bad)| (!is_bad && !faces.contains(&NONE)).then_some(faces)).collect()
}

/// The shortest edge at each vertex, squared.
fn shortest_edges(mesh: &MeshData) -> Array<f32> {
    let mut lens = Array::filled(mesh.positions.len(), f32::MAX);
    for &[a, b] in &mesh.edges {
        let (a, b) = (at(a), at(b));
        let co = |v: usize| mesh.positions.get(v).copied().unwrap_or_default();
        let len = len_squared_v3v3(co(a), co(b));
        lens[a] = lens[a].min(len);
        lens[b] = lens[b].min(len);
    }
    lens
}

/// What every vertex's way is worked out from.
struct Offsets<'a> {
    smd: &'a SolidifyModifierData,
    mesh: &'a MeshData,
    group: Option<VertexGroup<'a>>,
    normals: Array<[f32; 3]>,
    /// How much longer the way is so that the thickness is even.
    even: Option<Array<f32>>,
    lens: Array<f32>,
    angles: Option<Array<f32>>,
}

impl Offsets<'_> {
    fn group_factor(&self, v: usize) -> Option<f32> {
        let group = self.group.as_ref()?;
        Some(self.smd.offset_fac_vg + group.weight(v) * (1.0 - self.smd.offset_fac_vg))
    }

    /// The way of vertex `v`; `is_new` for the new side, `i` its place among those that move.
    fn of(&self, v: usize, i: usize, offset: f32, is_new: bool) -> f32 {
        if let Some(even) = &self.even {
            return offset * even[v];
        }
        let mut way = self.group_factor(v).map_or(offset, |f| f * offset);
        let clamp = self.smd.offset.abs() * self.smd.offset_clamp;
        if self.smd.offset_clamp != 0.0 && clamp > f32::EPSILON {
            if let Some(angles) = &self.angles {
                let angle = if is_new { ((2.0 * PI - f64::from(angles[v])) * 0.5) as f32 } else { angles[i] * 0.5 };
                way *= angle_clamp(angle, self.lens[v], clamp);
            } else if self.lens[v] < clamp * clamp {
                way *= self.lens[v].sqrt() / clamp;
            }
        }
        way
    }
}

/// How much shorter a way gets where faces meet at an angle.
fn angle_clamp(angle: f32, len_sq: f32, offset: f32) -> f32 {
    let cos_ang = angle.cos();
    if cos_ang > 0.0 {
        let max_off = len_sq.sqrt() * 0.5 / cos_ang;
        if max_off < offset * 0.5 {
            return max_off / offset * 2.0;
        }
    }
    1.0
}

/// The factors for an even thickness.
fn even_factors(
    offsets: &Offsets<'_>,
    face_normals: &Array<[f32; 3]>,
    is_nonmanifold: Option<&Array<bool>>,
) -> Array<f32> {
    let (smd, mesh) = (offsets.smd, offsets.mesh);
    let mut factors: Array<(f32, f32)> = Array::new(mesh.positions.len());
    let corner = |c: usize| {
        let v = mesh.corner_verts.get(c).map_or(NONE, |&v| at(v));
        (v, mesh.positions.get(v).copied().unwrap_or_default(), mesh.corner_edges.get(c).map_or(NONE, |&e| at(e)))
    };
    for f in 0..mesh.faces_num() {
        let face = mesh.face(f);
        if face.len() < 2 {
            continue;
        }
        let mut curr = corner(face.end - 1);
        let mut no_prev = normalize_v3(sub_v3(corner(face.end - 2).1, curr.1)).0;
        for c in face {
            let next = corner(c);
            let no_next = normalize_v3(sub_v3(curr.1, next.1)).0;
            let angle = angle_normalized_v3v3(no_prev, no_next).max(f32::EPSILON);
            let (sum, accum) = &mut factors[curr.0];
            *accum += angle;
            *sum += if is_nonmanifold.is_some_and(|m| m[curr.2] || m[next.2]) {
                angle
            } else {
                shell_v3v3_normalized_to_dist(offsets.normals[curr.0], face_normals[f]) * angle
            };
            no_prev = no_next;
            curr = next;
        }
    }
    let clamp_fac = 1.0 + if offsets.angles.is_some() { smd.offset_fac.abs() } else { 0.0 };
    let clamp = smd.offset.abs() * smd.offset_clamp * clamp_fac;
    let is_clamped = smd.offset_clamp != 0.0 && clamp > f32::EPSILON;
    factors
        .iter()
        .enumerate()
        .map(|(v, &(mut sum, accum))| {
            if let Some(f) = offsets.group_factor(v) {
                sum *= f;
            }
            if is_clamped {
                if let Some(angles) = &offsets.angles {
                    sum *= angle_clamp(angles[v] * 0.5, offsets.lens[v], clamp);
                } else if offsets.lens[v] < clamp * clamp {
                    sum *= offsets.lens[v].sqrt() / clamp;
                }
            }
            if accum == 0.0 { 0.0 } else { sum / accum }
        })
        .collect()
}

#[must_use]
pub fn modify_mesh(smd: &SolidifyModifierData, ctx: &ModifierEvalContext<'_>, mesh: MeshData) -> MeshData {
    if smd.mode == MOD_SOLIDIFY_MODE_EXTRUDE { extrude(smd, ctx, &mesh) } else { mesh }
}

/// `MOD_solidify_extrude_modifyMesh`.
fn extrude(smd: &SolidifyModifierData, ctx: &ModifierEvalContext<'_>, mesh: &MeshData) -> MeshData {
    let is = |flag| smd.flag & flag != 0;
    let (verts, edges) = (mesh.positions.len(), mesh.edges.len());
    let (faces, corners) = (mesh.faces_num(), mesh.corner_verts.len());
    let mat_max = (ctx.object.totcol - 1).max(0);
    let mat_ofs = if mat_max == 0 { 0 } else { i32::from(smd.mat_ofs) };
    let mat_ofs_rim = if mat_max == 0 { 0 } else { i32::from(smd.mat_ofs_rim) };
    let ofs_orig = -(((-smd.offset_fac + 1.0) * 0.5) * smd.offset);
    let ofs_new = smd.offset + ofs_orig;
    let do_rim = is(MOD_SOLIDIFY_RIM);
    let do_shell = !(do_rim && is(MOD_SOLIDIFY_NOSHELL));
    let do_angle_clamp = smd.offset_clamp != 0.0 && is(MOD_SOLIDIFY_OFFSET_ANGLE_CLAMP);
    let do_bevel_convex = smd.bevel_convex != 0.0;
    let rim = if do_rim { find_rim(mesh) } else { Rim::default() };
    // The new side has all elements, or only those at the rim.
    let (side_verts, side_edges) = if do_shell { (verts, edges) } else { (rim.verts.len(), rim.edges.len()) };

    let mut result = new_for_eval(mesh);
    let every = |n: usize| 0..n;
    let verts_from: Vec<usize> = if do_shell {
        every(verts).chain(every(verts)).collect()
    } else {
        every(verts).chain(rim.verts.iter().copied()).collect()
    };
    let no_edges = std::iter::repeat_n(NONE, rim.verts.len());
    let edges_from: Vec<usize> = if do_shell {
        every(edges).chain(every(edges)).chain(no_edges).collect()
    } else {
        every(edges).chain(rim.edges.iter().copied()).chain(no_edges).collect()
    };
    let mut faces_from: Vec<usize> = every(faces).collect();
    let mut corners_from: Vec<usize> = every(corners).collect();
    result.positions = verts_from.iter().map(|&v| mesh.positions.get(v).copied().unwrap_or_default()).collect();
    result.edges.clone_from(&mesh.edges);
    result.corner_verts.clone_from(&mesh.corner_verts);
    result.corner_edges.clone_from(&mesh.corner_edges);
    result.face_offsets.clone_from(&mesh.face_offsets);
    let to_i32 = |n: usize| i32::try_from(n).unwrap_or(0);
    // Where a vertex and an open edge are on the new side, and the edge between a vertex's two sides.
    let other_vert = |v: i32| to_i32(verts + if do_shell { at(v) } else { rim.vert_index[at(v)] });
    let side_edge = |v: i32| to_i32(edges + side_edges + rim.vert_index[at(v)]);
    if do_shell {
        result.edges.extend(mesh.edges.iter().map(|e| e.map(other_vert)));
        faces_from.extend(0..faces);
        for f in 0..faces {
            // Turned round, the first corner staying the first.
            let face = mesh.face(f);
            let turned = std::iter::once(face.start).chain((face.start + 1..face.end).rev());
            let start = corners_from.len();
            for c in turned {
                corners_from.push(c);
                result.corner_verts.push(mesh.corner_verts.get(c).map_or(0, |&v| other_vert(v)));
                result.corner_edges.push(mesh.corner_edges.get(c).map_or(0, |&e| e + to_i32(edges)));
            }
            if let Some(c) = result.corner_edges.get_mut(start..) {
                c.rotate_left(1);
            }
            result.face_offsets.push(to_i32(corners_from.len()));
        }
    } else {
        let edge = |&e: &usize| mesh.edges.get(e).copied().unwrap_or_default().map(other_vert);
        result.edges.extend(rim.edges.iter().map(edge));
    }
    for &v in &rim.verts {
        result.edges.push([to_i32(v), other_vert(to_i32(v))]);
    }
    for (i, &e) in rim.edges.iter().enumerate() {
        let Users::One(f, flip) = rim.users[e] else { continue };
        let face = mesh.face(f);
        let (k2, k1) = (rim.order[e], (rim.order[e] + face.len() - 1) % face.len().max(1));
        corners_from.extend([k2, k1, k1, k2].map(|k| face.start + k));
        faces_from.push(f);
        let [a, b] = mesh.edges.get(e).copied().unwrap_or_default();
        let (a, b) = if flip { (b, a) } else { (a, b) };
        result.corner_verts.extend([a, b, other_vert(b), other_vert(a)]);
        let other_edge = to_i32(edges + if do_shell { e } else { i });
        result.corner_edges.extend([to_i32(e), side_edge(b), other_edge, side_edge(a)]);
        result.face_offsets.push(to_i32(corners_from.len()));
    }
    for (domain, from) in [
        (AttrDomain::Point, &verts_from),
        (AttrDomain::Edge, &edges_from),
        (AttrDomain::Face, &faces_from),
        (AttrDomain::Corner, &corners_from),
    ] {
        gather_domain(mesh, &mut result, domain, from);
    }

    // The materials.
    let shell_faces = if do_shell { faces * 2 } else { faces };
    edit_int_attribute(&mut result, "material_index", AttrDomain::Face, |mats| {
        for (f, mat) in mats.iter_mut().enumerate() {
            let shift = if f >= shell_faces {
                mat_ofs_rim
            } else if f >= faces {
                mat_ofs
            } else {
                0
            };
            if shift != 0 {
                *mat = (*mat + shift).clamp(0, mat_max);
            }
        }
    });

    // How far every vertex goes.
    let face_normals: Array<[f32; 3]> = blenkernel::mesh_normals::face_normals(&mesh.as_mesh()).into();
    let vert_normals: Array<[f32; 3]> = blenkernel::mesh_normals::vert_normals(&mesh.as_mesh()).into();
    let hq = is(MOD_SOLIDIFY_NORMAL_CALC).then(|| calc_hq_normals(mesh, &face_normals, &vert_normals));
    let is_even = is(MOD_SOLIDIFY_EVEN);
    let (mut angles, mut edge_angles) = (None, Array::new(edges));
    if do_angle_clamp || do_bevel_convex {
        let mut vert_angles = Array::filled(verts, std::f32::consts::FRAC_PI_2);
        for (e, pair) in edge_face_pairs(mesh).iter().enumerate() {
            let Some([f0, f1]) = *pair else { continue };
            let [a, b] = mesh.edges.get(e).map_or([NONE; 2], |e| e.map(at));
            let co = |v: usize| mesh.positions.get(v).copied().unwrap_or_default();
            let (n0, n1) = (face_normals[f0], face_normals[f1]);
            let signed = angle_signed_on_axis_v3v3_v3(n0, n1, normalize_v3(sub_v3(co(a), co(b))).0);
            edge_angles[e] = do_bevel_convex.then_some(signed);
            let angle = if is_even { (PI - f64::from(angle_normalized_v3v3(n0, n1))) as f32 } else { signed };
            for v in [a, b] {
                vert_angles[v] = vert_angles[v].max(angle);
            }
        }
        angles = do_angle_clamp.then_some(vert_angles);
    }
    let mut offsets = Offsets {
        smd,
        mesh,
        group: VertexGroup::find(mesh, &str_of(&smd.defgrp_name), is(MOD_SOLIDIFY_VGROUP_INV)),
        normals: hq.as_ref().map_or_else(|| vert_normals.clone(), |hq| hq.0.clone()),
        even: None,
        lens: if smd.offset_clamp == 0.0 { Array::default() } else { shortest_edges(mesh) },
        angles,
    };
    if is_even {
        offsets.even = Some(even_factors(&offsets, &face_normals, hq.as_ref().map(|hq| &hq.1)));
    }
    let is_flipped = (ofs_new >= ofs_orig) == is(MOD_SOLIDIFY_FLIP);
    for (offset, is_new) in [(ofs_new, true), (ofs_orig, false)] {
        if offset == 0.0 {
            continue;
        }
        // Either the old vertices or the new ones.
        let moves_old = is_flipped != is_new;
        let (first, n) = if moves_old { (0, verts) } else { (verts, side_verts) };
        for i in 0..n {
            let v = if moves_old || do_shell { i } else { rim.verts.get(i).copied().unwrap_or(NONE) };
            let way = offsets.of(v, i, offset, is_new);
            if let Some(co) = result.positions.get_mut(first + i) {
                *co = madd_v3_fl(*co, offsets.normals[v], way);
            }
        }
    }

    // Bevel weights and creases.
    let vert_bweight = float_attribute(mesh, "bevel_weight_vert", AttrDomain::Point);
    let has_bweight = mesh.attributes.lookup("bevel_weight_edge").is_some();
    if has_bweight || do_bevel_convex || vert_bweight.is_some() {
        edit_float_attribute(&mut result, "bevel_weight_edge", AttrDomain::Edge, |weights| {
            let is_pair = |e: usize| if do_rim { rim.users[e] == Users::Pair } else { edge_angles[e].is_some() };
            let (convex, concave) = (smd.bevel_convex.clamp(0.0, 1.0), smd.bevel_convex.clamp(-1.0, 0.0));
            for e in (0..edges).filter(|&e| do_bevel_convex && is_pair(e)) {
                let angle = f64::from(edge_angles[e].unwrap_or(0.0));
                if let Some(w) = weights.get_mut(e) {
                    *w = (*w + if angle < PI { convex } else { concave }).clamp(0.0, 1.0);
                }
                if let Some(w) = weights.get_mut(edges + e).filter(|_| do_shell) {
                    *w = (*w + if angle > PI { convex } else { concave }).clamp(0.0, 1.0);
                }
            }
            if let Some(old) = vert_bweight {
                for (w, &v) in weights.iter_mut().skip(edges + side_edges).zip(&rim.verts) {
                    *w = old[v];
                }
            }
        });
    }
    if do_rim && [smd.crease_rim, smd.crease_outer, smd.crease_inner] != [0.0; 3] {
        edit_float_attribute(&mut result, "crease_edge", AttrDomain::Edge, |creases| {
            if smd.crease_rim != 0.0 {
                creases.iter_mut().skip(edges + side_edges).for_each(|c| *c = smd.crease_rim);
            }
            for (i, &e) in rim.edges.iter().enumerate() {
                let other = edges + if do_shell { e } else { i };
                for (at, crease) in [(e, smd.crease_outer), (other, smd.crease_inner)] {
                    if let Some(c) = creases.get_mut(at).filter(|_| crease != 0.0) {
                        *c = (*c + crease).min(1.0);
                    }
                }
            }
        });
    }

    // Vertex groups of the new parts.
    let shell_group = defgroup_name_index(mesh, &str_of(&smd.shell_defgrp_name));
    let rim_group = defgroup_name_index(mesh, &str_of(&smd.rim_defgrp_name));
    let rim_verts: Vec<usize> =
        rim.verts.iter().flat_map(|&v| [v, at(other_vert(to_i32(v)))]).filter(|_| rim_group.is_some()).collect();
    if shell_group.is_some() || rim_group.is_some() {
        ensure_deform_verts(&mut result);
    }
    if let Some(dverts) = deform_verts_mut(&mut result) {
        let mut set = |v: usize, group: u32| {
            let Some(dvert) = dverts.get_mut(v) else { return };
            match dvert.iter_mut().find(|dw| dw.def_nr == group) {
                Some(dw) => dw.weight = 1.0,
                None => dvert.push(DeformWeight { def_nr: group, weight: 1.0 }),
            }
        };
        if let Some(group) = rim_group {
            rim_verts.into_iter().for_each(|v| set(v, group));
        }
        if let Some(group) = shell_group {
            (verts..verts + side_verts).for_each(|v| set(v, group));
        }
    }
    result
}
