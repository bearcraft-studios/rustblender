// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/tools/bmesh_edgenet.cc (v5.3.1).

//! Fills a net of edges with faces: the shortest way round from every edge.

use crate::array::Array;
use crate::bmesh_class::{BM_ELEM_TAG, BM_FACE, BM_LOOP, BM_VERT, BMesh, EdgeId, FaceId, VertId};
use crate::bmesh_core::NOP;

/// `VertNetInfo`: how the search reached a vertex.
#[derive(Clone, Copy, Debug, Default)]
struct VertNetInfo {
    prev: VertId,
    /// The search; negative when it came from the edge's second vertex.
    pass: i32,
    /// The face beside the last edge, -1 without one.
    face: i32,
    /// The way goes along more than one face.
    is_mixface: bool,
}

struct EdgeNet {
    info: Array<VertNetInfo>,
}

impl EdgeNet {
    fn of(&self, bm: &BMesh, v: VertId) -> VertNetInfo {
        self.info[bm.verts[v].uindex()]
    }

    /// `bm_edgenet_path_from_pass`: a vertex and those the search came through, back to its edge.
    fn path_from_pass(&self, bm: &BMesh, mut v: VertId) -> Vec<VertId> {
        let mut path = Vec::new();
        let mut vn = self.of(bm, v);
        let pass = vn.pass;
        loop {
            path.push(v);
            v = vn.prev;
            vn = self.of(bm, v);
            if vn.pass != pass {
                return path;
            }
        }
    }

    /// `bm_edgenet_path_check_overlap`: whether a face already covers the way round through both.
    fn path_check_overlap(&self, bm: &mut BMesh, v1: VertId, v2: VertId) -> bool {
        let mut verts = self.path_from_pass(bm, v1);
        verts.extend(self.path_from_pass(bm, v2));
        verts.reverse();
        bm.face_exists_overlap_subset(&verts)
    }

    /// `bm_edgenet_path_step`: goes one step on from a vertex. The edge that closes the way, if found.
    fn path_step(&mut self, bm: &mut BMesh, mut v_curr: VertId, v_ls: &mut Vec<VertId>) -> Option<EdgeId> {
        loop {
            let (mut tot, mut v_ls_tot) = (0, 0);
            let vn_curr = self.of(bm, v_curr);
            let edges: Vec<EdgeId> = bm.edges_of_vert(v_curr).collect();
            for e in edges {
                let v_next = bm.edges[e].other_vert(v_curr);
                if v_next == vn_curr.prev {
                    continue;
                }
                tot += 1;
                let vn_next = self.of(bm, v_next);
                if !edge_step_ok(bm, e) || vn_curr.pass == vn_next.pass {
                    continue;
                }
                if vn_curr.pass == -vn_next.pass {
                    // The two ends meet. Not round a face that is there.
                    if (vn_curr.is_mixface || vn_next.is_mixface) && !self.path_check_overlap(bm, v_curr, v_next) {
                        return Some(e);
                    }
                } else {
                    let face = edge_face(bm, e);
                    self.info[bm.verts[v_next].uindex()] = VertNetInfo {
                        prev: v_curr,
                        pass: vn_curr.pass,
                        face,
                        is_mixface: vn_curr.is_mixface || face == -1 || face != vn_curr.face,
                    };
                    v_ls.push(v_next);
                    v_ls_tot += 1;
                }
            }
            // Only one way to go: go it at once, which costs nothing.
            if v_ls_tot == 1
                && tot == 1
                && let Some(v) = v_ls.pop()
            {
                v_curr = v;
                continue;
            }
            return None;
        }
    }

    /// `bm_edgenet_path_calc`: the shortest way round from an edge and how many steps it took; `None`
    /// when there is none or it costs `cost_max`.
    fn path_calc(&mut self, bm: &mut BMesh, e: EdgeId, pass: i32, cost_max: u32) -> Option<(Vec<VertId>, u32)> {
        let face = edge_face(bm, e);
        let [v1, v2] = bm.verts_of_edge(e);
        for (v, pass, prev) in [(v1, pass, v2), (v2, -pass, v1)] {
            self.info[bm.verts[v].uindex()] = VertNetInfo { prev, pass, face, is_mixface: face == -1 };
        }
        let mut v_ls_prev = vec![v1, v2];
        let mut cost = 0;
        loop {
            if cost >= cost_max {
                return None;
            }
            let mut v_ls_next = Vec::new();
            while let Some(v) = v_ls_prev.pop() {
                if let Some(e_found) = self.path_step(bm, v, &mut v_ls_next) {
                    let [v1, v2] = bm.verts_of_edge(e_found);
                    let mut path = self.path_from_pass(bm, v2);
                    path.reverse();
                    path.extend(self.path_from_pass(bm, v1));
                    return Some((path, cost));
                }
            }
            cost += 1;
            if v_ls_next.is_empty() {
                bm.edges[e].disable(BM_ELEM_TAG);
                return None;
            }
            v_ls_prev = v_ls_next;
        }
    }

    /// `bm_edgenet_path_calc_best`: looks from every edge of the way for a shorter one.
    fn path_calc_best(&mut self, bm: &mut BMesh, e: EdgeId, pass_nr: &mut i32) -> Option<Vec<VertId>> {
        let first = self.path_calc(bm, e, *pass_nr, u32::MAX);
        *pass_nr += 1;
        let (mut path, mut cost) = first?;
        if cost < 1 {
            return Some(path);
        }
        let verts = path.clone();
        let mut v_prev = verts.last().copied().unwrap_or_default();
        for v in verts {
            if let Some(e_other) = bm.edge_exists(v, v_prev).filter(|&o| o != e) {
                if let Some(shorter) = self.path_calc(bm, e_other, *pass_nr, cost) {
                    (path, cost) = shorter;
                }
                *pass_nr += 1;
            }
            v_prev = v;
        }
        Some(path)
    }
}

/// `bm_edge_step_ok`: a tagged edge with room for a face.
fn edge_step_ok(bm: &BMesh, e: EdgeId) -> bool {
    let edge = &bm.edges[e];
    edge.test(BM_ELEM_TAG) && edge.l.opt().is_none_or(|l| bm.loops[l].radial_next == l)
}

/// `bm_edge_face`.
fn edge_face(bm: &BMesh, e: EdgeId) -> i32 {
    bm.edges[e].l.opt().map_or(-1, |l| bm.faces[bm.loops[l].f].index())
}

impl BMesh {
    /// `BM_mesh_edgenet`: fills the tagged edges. With `use_edge_tag` the caller chose them; otherwise
    /// those without room for a face are left out first. With `use_new_face_tag` new faces are tagged.
    pub fn edgenet(&mut self, use_edge_tag: bool, use_new_face_tag: bool) {
        let mut net = EdgeNet { info: Array::new(self.totvert()) };
        let edges: Vec<EdgeId> = self.edges.ids().collect();
        if !use_edge_tag {
            for &e in &edges {
                let room = edge_step_ok(self, e);
                self.edges[e].set(BM_ELEM_TAG, room);
            }
        }
        self.elem_index_ensure(BM_VERT | BM_FACE);
        let mut pass_nr = 1;
        let mut queue: Vec<EdgeId> = Vec::new();
        // An edge that has no room or isn't tagged stays so: the search goes on where it was.
        let mut rest = edges.into_iter().peekable();
        loop {
            let e = match queue.pop() {
                Some(e) if edge_step_ok(self, e) => e,
                Some(_) => continue,
                None => match rest.peek() {
                    Some(&e) if edge_step_ok(self, e) => e,
                    Some(_) => {
                        rest.next();
                        continue;
                    }
                    None => break,
                },
            };
            let Some(path) = net.path_calc_best(self, e, &mut pass_nr) else { continue };
            let Some(edges) = self.edges_from_verts(&path) else { continue };
            let f: FaceId = self.face_create(&path, &edges, None, NOP);
            let around: Vec<EdgeId> = self.edges_of_face(f).collect();
            queue.extend(around.into_iter().filter(|&e| edge_step_ok(self, e)));
            if use_new_face_tag {
                self.faces[f].enable(BM_ELEM_TAG);
            }
            // The search tells faces apart by their index.
            let n = self.totface() - 1;
            self.faces[f].set_index(n);
        }
        self.elem_index_dirty |= BM_FACE | BM_LOOP;
    }
}
