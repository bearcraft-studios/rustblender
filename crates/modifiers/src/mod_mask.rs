// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_mask.cc (v5.3.1). Waiting for armatures: by selected bones (`MOD_MASK_MODE_ARM`).

//! Keeps only the vertices of a vertex group.

use crate::attribute_math::Groups;
use crate::deform::VertexGroup;
use crate::dna_modifier_types::*;
use crate::mesh_build::{DOMAINS, at, gather_domain, gather_mixed, new_for_eval};
use blenkernel::attribute_storage::{AttrDomain, AttrValues};
use bmesh::array::Array;
use bmesh::bmesh_mesh_convert::MeshData;
use dna::{MaskModifierData, str_of};

const NONE: usize = usize::MAX;

/// Where the parts of cut faces come from.
#[derive(Default)]
struct Corners {
    from: Vec<usize>,
    mixed: Groups,
}

impl Corners {
    fn copy(&mut self, corner: usize) {
        self.from.push(corner);
    }

    fn mix(&mut self, a: usize, b: usize, fac: f32) {
        self.mixed.push_pair(self.from.len(), [a, b], [1.0 - fac, fac]);
        self.from.push(a);
    }
}

#[must_use]
pub fn modify_mesh(mmd: &MaskModifierData, mesh: MeshData) -> MeshData {
    let invert = mmd.flag & MOD_MASK_INV != 0;
    if crate::deform::deform_verts(&mesh).is_none_or(<[_]>::is_empty) {
        if invert {
            return mesh;
        }
        let mut result = new_for_eval(&mesh);
        for domain in DOMAINS {
            gather_domain(&mesh, &mut result, domain, &[]);
        }
        return result;
    }
    if mmd.mode != MOD_MASK_MODE_VGROUP {
        return mesh;
    }
    let Some(group) = VertexGroup::find(&mesh, &str_of(&mmd.vgroup), false) else { return mesh };
    let is_smooth = mmd.flag & MOD_MASK_SMOOTH != 0;
    let mask: Array<bool> = (0..mesh.positions.len()).map(|v| (group.weight(v) > mmd.threshold) != invert).collect();
    // Where the threshold is between two vertices.
    let cut_factor = |a: usize, b: usize| {
        let (a, b) = (group.weight(a), group.weight(b));
        (mmd.threshold - a) / (b - a)
    };
    let to_i32 = |n: usize| i32::try_from(n).unwrap_or(0);

    let mut verts_from: Vec<usize> = (0..mask.len()).filter(|&v| mask[v]).collect();
    let mut verts_mixed = Groups::new();
    let mut vert_map = Array::filled(mask.len(), NONE);
    for (new, &old) in verts_from.iter().enumerate() {
        vert_map[old] = new;
    }

    // Whole edges, then those that are cut.
    let mut edge_map = Array::filled(mesh.edges.len(), NONE);
    let (mut edges_from, mut cut) = (Vec::new(), Vec::new());
    for (e, &[a, b]) in mesh.edges.iter().enumerate() {
        match (mask[at(a)], mask[at(b)]) {
            (true, true) => {
                edge_map[e] = edges_from.len();
                edges_from.push(e);
            }
            (false, false) => {}
            _ if is_smooth => cut.push(e),
            _ => {}
        }
    }
    let mut new_edges: Vec<[i32; 2]> = edges_from
        .iter()
        .map(|&e| mesh.edges.get(e).copied().unwrap_or_default().map(|v| to_i32(vert_map[at(v)])))
        .collect();
    for e in cut {
        let [a, b] = mesh.edges.get(e).copied().unwrap_or_default().map(at);
        edge_map[e] = edges_from.len();
        edges_from.push(e);
        let fac = cut_factor(a, b);
        verts_mixed.push_pair(verts_from.len(), [a, b], [1.0 - fac, fac]);
        let inside = if mask[a] { a } else { b };
        new_edges.push([to_i32(verts_from.len()), to_i32(vert_map[inside])]);
        verts_from.push(a);
    }

    let vert_at = |c: usize| mesh.corner_verts.get(c).map_or(NONE, |&v| at(v));
    let edge_at = |c: usize| mesh.corner_edges.get(c).map_or(NONE, |&e| edge_map[at(e)]);
    let mut result = new_for_eval(&mesh);
    let mut corners = Corners { mixed: Groups::new(), ..Corners::default() };
    let mut faces_from = Vec::new();
    result.face_offsets.push(0);
    for f in 0..mesh.faces_num() {
        if mesh.face(f).all(|c| mask[vert_at(c)]) {
            for c in mesh.face(f) {
                corners.copy(c);
                result.corner_verts.push(to_i32(vert_map[vert_at(c)]));
                result.corner_edges.push(to_i32(edge_at(c)));
            }
            faces_from.push(f);
            result.face_offsets.push(to_i32(corners.from.len()));
        }
    }
    for f in (0..mesh.faces_num()).filter(|_| is_smooth) {
        let face = mesh.face(f);
        let Some(start) = face.clone().find(|&c| !mask[vert_at(c)]) else { continue };
        // From a vertex outside on: each run of vertices inside is a face.
        let next = |c: usize| if c + 1 == face.end { face.start } else { c + 1 };
        let mut last = start;
        let mut first_vert = 0;
        for _ in face.clone() {
            let c = next(last);
            let (is_in, was_in) = (mask[vert_at(c)], mask[vert_at(last)]);
            let cut_vert = || new_edges.get(edge_at(last)).map_or(0, |e| e[0]);
            if is_in != was_in {
                corners.mix(last, c, cut_factor(vert_at(last), vert_at(c)));
            }
            if is_in {
                if !was_in {
                    first_vert = cut_vert();
                    result.corner_verts.push(first_vert);
                    result.corner_edges.push(to_i32(edge_at(last)));
                }
                corners.copy(c);
                result.corner_verts.push(to_i32(vert_map[vert_at(c)]));
                result.corner_edges.push(to_i32(edge_at(c)));
            } else if was_in {
                let end_vert = cut_vert();
                result.corner_verts.push(end_vert);
                result.corner_edges.push(to_i32(new_edges.len()));
                new_edges.push([first_vert, end_vert]);
                edges_from.push(NONE);
                faces_from.push(f);
                result.face_offsets.push(to_i32(corners.from.len()));
            }
            last = c;
        }
    }
    result.edges = new_edges;

    let src = AttrValues::Float3(mesh.positions.as_slice().into());
    let mut positions = crate::attribute_math::gather(&src, &verts_from);
    crate::attribute_math::mix_groups(&src, &verts_mixed, &mut positions);
    if let AttrValues::Float3(p) = positions {
        result.positions = p.into_owned();
    }
    gather_mixed(&mesh, &mut result, AttrDomain::Point, &verts_from, &verts_mixed);
    gather_domain(&mesh, &mut result, AttrDomain::Edge, &edges_from);
    gather_domain(&mesh, &mut result, AttrDomain::Face, &faces_from);
    gather_mixed(&mesh, &mut result, AttrDomain::Corner, &corners.from, &corners.mixed);
    result
}
