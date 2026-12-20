// SPDX-FileCopyrightText: 2012 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/tools/bmesh_decimate_unsubdivide.cc (v5.3.1).

//! Removes every other vertex of a grid: the opposite of subdividing.

use crate::bmesh_class::{BM_ELEM_TAG, BM_VERT, BMesh, EdgeId, LoopId, VertId};

/// Vertices with more edges are left alone.
const VERT_DISSOLVE_MAX: usize = 4;

/// `VertDissolveMethod`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Method {
    /// Between faces on all sides: their corners at the vertex are cut off and joined.
    Fan,
    /// Between two edges.
    Chain,
}

/// `bm_vert_loops_from_vert_edges`: the corners at a vertex, by its edges; never more than four.
fn loops_from_vert_edges(bm: &BMesh, v: VertId, edges: &[EdgeId]) -> Vec<LoopId> {
    let corners = edges.iter().flat_map(|&e| bm.loops_of_edge(e)).filter(|&l| bm.loops[l].v == v);
    corners.take(VERT_DISSOLVE_MAX).collect()
}

fn ear(bm: &BMesh, l: LoopId) -> (VertId, VertId) {
    let this = bm.loops[l];
    (bm.loops[this.prev].v, bm.loops[this.next].v)
}

/// `bm_vert_dissolve_fan_makes_double_whole_face`: the edges across the corners have a face already.
fn makes_double_whole_face(bm: &mut BMesh, corners: &[LoopId]) -> bool {
    let mut edges = Vec::new();
    for &l in corners {
        if bm.faces[bm.loops[l].f].len > 3 {
            let (v_a, v_b) = ear(bm, l);
            let Some(e) = bm.edge_exists(v_a, v_b) else { return false };
            edges.push(e);
        } else {
            edges.push(bm.loops[bm.loops[l].next].e);
        }
    }
    edges.len() >= 3 && bm.face_exists_multi_edge(&edges)
}

/// `bm_vert_dissolve_fan_makes_double_with_existing`: what cutting off a corner leaves exists already.
fn makes_double_with_existing(bm: &BMesh, corners: &[LoopId]) -> bool {
    corners.iter().any(|&l| {
        let this = bm.loops[l];
        bm.faces[this.f].len > 3 && bm.face_split_check_double_face(this.prev, this.next, 3)
    })
}

/// `bm_vert_dissolve_fan_makes_double_with_self`: two of the faces would be left with the same vertices.
fn makes_double_with_self(bm: &BMesh, corners: &[LoopId]) -> bool {
    // The vertices without this one, from the lowest on, towards the lower neighbour.
    let canonical = |l: LoopId| -> Vec<VertId> {
        let mut verts: Vec<VertId> = bm.loops_from(l).skip(1).map(|l| bm.loops[l].v).collect();
        let first = verts.iter().enumerate().min_by_key(|v| *v.1).map_or(0, |v| v.0);
        verts.rotate_left(first);
        if verts.get(1) >= verts.last()
            && let Some(rest) = verts.get_mut(1..)
        {
            rest.reverse();
        }
        verts
    };
    let left: Vec<Vec<VertId>> =
        corners.iter().filter(|&&l| bm.faces[bm.loops[l].f].len > 3).map(|&l| canonical(l)).collect();
    left.iter().enumerate().any(|(i, a)| left.iter().skip(i + 1).any(|b| a == b))
}

/// `bm_vert_dissolve_fan_or_chain_test`: whether and how a vertex can be dissolved, with the corners to
/// cut off. `check_for_duplicates` looks whether that would make faces twice.
fn dissolve_test(bm: &mut BMesh, v: VertId, check_for_duplicates: bool) -> Option<(Method, Vec<LoopId>)> {
    let edges: Vec<EdgeId> = bm.edges_of_vert(v).take(VERT_DISSOLVE_MAX + 1).collect();
    let (mut boundary, mut manifold, mut wire) = (Vec::new(), 0, 0);
    for &e in &edges {
        if bm.edge_is_boundary(e) {
            boundary.push(e);
        } else if bm.edge_is_manifold(e) {
            manifold += 1;
        } else if bm.edge_is_wire(e) {
            wire += 1;
        } else {
            return None;
        }
    }
    match (edges.len(), boundary.as_slice(), manifold, wire) {
        (4, [], 4, _) | (3, [], 3, _) => {
            let mut corners = Vec::new();
            if check_for_duplicates {
                corners = loops_from_vert_edges(bm, v, &edges);
                if makes_double_whole_face(bm, &corners)
                    || makes_double_with_existing(bm, &corners)
                    || makes_double_with_self(bm, &corners)
                {
                    return None;
                }
            }
            Some((Method::Fan, corners))
        }
        (3, &[e_a, e_b], 1, _) => {
            let mut corners = Vec::new();
            if check_for_duplicates {
                let e_span = bm.edge_exists(bm.edges[e_a].other_vert(v), bm.edges[e_b].other_vert(v));
                if e_span.is_some_and(|e| bm.edges[e].l.is_some()) {
                    return None;
                }
                corners = loops_from_vert_edges(bm, v, &edges);
                if makes_double_with_existing(bm, &corners) || makes_double_with_self(bm, &corners) {
                    return None;
                }
            }
            Some((Method::Fan, corners))
        }
        (2, _, 0, 2) | (2, _, 2, 0) => Some((Method::Chain, Vec::new())),
        _ => None,
    }
}

/// `bm_vert_dissolve_fan_or_chain`.
fn dissolve_fan_or_chain(bm: &mut BMesh, v: VertId) -> bool {
    let Some((method, corners)) = dissolve_test(bm, v, true) else { return false };
    if method == Method::Chain {
        return bm.vert_collapse_edge(bm.verts[v].e, v, true, true, true).is_some();
    }
    for l in corners {
        let this = bm.loops[l];
        if bm.faces[this.f].len > 3
            && let Some((_, l_new)) = bm.face_split(this.f, this.prev, this.next, None, true)
        {
            let this = bm.loops[l];
            let hflag = bm.edges[this.e].head.hflag | bm.edges[bm.loops[this.prev].e].head.hflag;
            let e_new = bm.loops[l_new].e;
            bm.edges[e_new].head.hflag = hflag;
        }
    }
    bm.vert_dissolve(v)
}

// What becomes of a vertex, in its index.
const DO_COLLAPSE: i32 = -1;
const INIT: i32 = 0;
const IGNORE: i32 = 1;

/// `bm_tag_untagged_neighbors`: gives the neighbours that have none yet a tag, and returns them.
fn tag_untagged_neighbors(bm: &mut BMesh, verts: &[VertId], tag: i32) -> Vec<VertId> {
    let mut tagged = Vec::new();
    for &v in verts {
        let others: Vec<VertId> = bm.edges_of_vert(v).map(|e| bm.edges[e].other_vert(v)).collect();
        for v_other in others {
            let vert = &mut bm.verts[v_other];
            if vert.index() == INIT {
                vert.head.index = tag;
                tagged.push(v_other);
            }
        }
    }
    tagged
}

impl BMesh {
    /// `BM_mesh_decimate_unsubdivide_ex`: dissolves every other vertex, `iterations` times; with
    /// `tag_only` those with `BM_ELEM_TAG`.
    pub fn decimate_unsubdivide(&mut self, iterations: i32, tag_only: bool) {
        if !tag_only {
            for v in self.verts.iter_mut() {
                v.enable(BM_ELEM_TAG);
            }
        }
        for _ in 0..iterations {
            let mut marked = false;
            let verts: Vec<VertId> = self.verts.ids().collect();
            for &v in &verts {
                let ok = self.verts[v].test(BM_ELEM_TAG) && dissolve_test(self, v, false).is_some();
                self.verts[v].head.index = if ok { INIT } else { IGNORE };
            }
            for &v in &verts {
                if self.verts[v].index() != INIT {
                    continue;
                }
                // Outwards from here, one ring goes and the next stays.
                self.verts[v].head.index = IGNORE;
                let mut ignore = vec![v];
                while !ignore.is_empty() {
                    let collapse = tag_untagged_neighbors(self, &ignore, DO_COLLAPSE);
                    if collapse.is_empty() {
                        break;
                    }
                    marked = true;
                    ignore = tag_untagged_neighbors(self, &collapse, IGNORE);
                }
            }
            if !marked {
                break;
            }
            let mut walk = self.verts.iter_mutable();
            while let Some(v) = walk.step(&self.verts) {
                if self.verts[v].index() == DO_COLLAPSE {
                    dissolve_fan_or_chain(self, v);
                }
            }
        }
        self.elem_index_dirty |= BM_VERT;
    }
}
