// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_build.cc (v5.3.1).

//! Shows more and more of a mesh over time.

use crate::dna_modifier_types::*;
use crate::mesh_build::{at, gather_domain, new_for_eval};
use crate::modifier::ModifierEvalContext;
use blenkernel::attribute_storage::AttrDomain;
use blenlib::rand::array_randomize;
use bmesh::array::Array;
use bmesh::bmesh_mesh_convert::MeshData;
use dna::BuildModifierData;

const NONE: usize = usize::MAX;

/// The new numbers of some elements, in the order they come.
#[derive(Default)]
struct Renumbered {
    from: Vec<usize>,
    map: Array<usize>,
}

impl Renumbered {
    fn new(n: usize) -> Self {
        Self { from: Vec::new(), map: Array::filled(n, NONE) }
    }

    fn add(&mut self, old: usize) {
        if self.map[old] == NONE {
            self.map[old] = self.from.len();
            self.from.push(old);
        }
    }

    fn get(&self, old: i32) -> i32 {
        i32::try_from(self.map[at(old)]).unwrap_or(0)
    }
}

#[must_use]
pub fn modify_mesh(bmd: &BuildModifierData, ctx: &ModifierEvalContext<'_>, mesh: &MeshData) -> MeshData {
    let mut frac = ((ctx.ctime - bmd.start) / bmd.length).clamp(0.0, 1.0);
    if bmd.flag & MOD_BUILD_FLAG_REVERSE != 0 {
        frac = 1.0 - frac;
    }
    let part = |n: usize| (n as f32 * frac) as usize;
    let order = |n: usize| {
        let mut order: Vec<usize> = (0..n).collect();
        if bmd.flag & MOD_BUILD_FLAG_RANDOMIZE != 0 {
            array_randomize(&mut order, bmd.seed.cast_unsigned());
        }
        order
    };
    let (faces_num, edges_num) = (part(mesh.faces_num()), part(mesh.edges.len()));
    let mut verts = Renumbered::new(mesh.positions.len());
    let mut edges = Renumbered::new(mesh.edges.len());
    let mut faces = Vec::new();
    if faces_num > 0 {
        // Faces, and all edges between their vertices.
        faces = order(mesh.faces_num());
        faces.truncate(faces_num);
        for v in faces.iter().flat_map(|&f| mesh.corner_verts.get(mesh.face(f)).unwrap_or(&[])) {
            verts.add(at(*v));
        }
        for (e, edge) in mesh.edges.iter().enumerate() {
            if edge.iter().all(|&v| verts.map[at(v)] != NONE) {
                edges.add(e);
            }
        }
    } else if edges_num > 0 {
        for e in order(mesh.edges.len()).into_iter().take(edges_num) {
            edges.add(e);
            for v in mesh.edges.get(e).copied().unwrap_or_default() {
                verts.add(at(v));
            }
        }
    } else {
        let n = part(mesh.positions.len());
        order(mesh.positions.len()).into_iter().take(n).for_each(|v| verts.add(v));
    }

    let mut result = new_for_eval(mesh);
    result.positions = verts.from.iter().map(|&v| mesh.positions.get(v).copied().unwrap_or_default()).collect();
    let new_edge = |&e: &usize| mesh.edges.get(e).copied().unwrap_or_default().map(|v| verts.get(v));
    result.edges = edges.from.iter().map(new_edge).collect();
    let corners: Vec<usize> = faces.iter().flat_map(|&f| mesh.face(f)).collect();
    result.corner_verts = corners.iter().map(|&c| mesh.corner_verts.get(c).map_or(0, |&v| verts.get(v))).collect();
    result.corner_edges = corners.iter().map(|&c| mesh.corner_edges.get(c).map_or(0, |&e| edges.get(e))).collect();
    result.face_offsets = std::iter::once(0)
        .chain(faces.iter().scan(0, |at, &f| {
            *at += i32::try_from(mesh.face(f).len()).unwrap_or(0);
            Some(*at)
        }))
        .collect();
    gather_domain(mesh, &mut result, AttrDomain::Point, &verts.from);
    gather_domain(mesh, &mut result, AttrDomain::Edge, &edges.from);
    gather_domain(mesh, &mut result, AttrDomain::Face, &faces);
    gather_domain(mesh, &mut result, AttrDomain::Corner, &corners);
    result
}
