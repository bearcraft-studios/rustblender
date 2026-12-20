// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/tools/bmesh_bevel.cc (v5.3.1): the faces along the edges, and the old
// ones with their new corners.

//! Everything between the corners.

use crate::array::Array;
use crate::bmesh_bevel::types::{BevVert, Bevel, ELEM_LONG_TAG, FKind, MeshKind};
use crate::bmesh_bevel::uv::NgonData;
use crate::bmesh_class::{BM_ELEM_SEAM, BM_ELEM_SMOOTH, BM_ELEM_TAG, EdgeId, FaceId, VertId};
use crate::bmesh_core::NO_DOUBLE;
use blenlib::math_vector::len_squared_v3v3;
use rustc_hash::FxHashMap;

/// `bevvert_is_weld_cross`: two bevelled edges go straight through, with one other on each side.
fn is_weld_cross(bv: &BevVert) -> bool {
    let is_bev = |i: usize| bv.edges[i].is_bev;
    bv.edgecount() == 4 && bv.selcount == 2 && ((is_bev(0) && is_bev(2)) || (is_bev(1) && is_bev(3)))
}

impl Bevel<'_> {
    /// `bevel_extend_edge_data_ex`.
    fn extend_edge_data_flag(&mut self, b: usize, flag: u8) {
        let n = self.verts[b].vmesh.count();
        let (mut at, mut start) = (0, 0);
        // Round the border once; extents can't be longer than that.
        for _ in 0..4 * n {
            let vm = &self.verts[b].vmesh;
            let bound = &vm.bounds[at];
            let extend = if flag == BM_ELEM_SEAM { bound.seam_len } else { bound.sharp_len };
            if extend == 0 {
                at = bound.next;
            } else {
                if vm.bounds[0].seam_len == 0 && start == 0 {
                    start = at;
                }
                let mut verts: Vec<VertId> = Vec::new();
                for i in at..at + extend {
                    verts.extend((0..self.seg.max(1)).map(|k| vm.grid.at(i % n, 0, k).v));
                }
                verts.push(vm.grid.at((at + extend) % n, 0, 0).v);
                for pair in verts.windows(2) {
                    let &[v1, v2] = pair else { continue };
                    if let Some(e) = self.bm.edge_exists(v1, v2) {
                        self.bm.edges[e].set(flag, flag == BM_ELEM_SEAM);
                    }
                }
                at = (at + extend) % n;
            }
            if at == start {
                return;
            }
        }
    }

    /// `bevel_extend_edge_data`: seams and sharp edges go on across corners.
    pub fn extend_edge_data(&mut self, b: usize) {
        let bv = &self.verts[b];
        if bv.vmesh.kind == MeshKind::TriFan || bv.selcount < 2 {
            return;
        }
        self.extend_edge_data_flag(b, BM_ELEM_SEAM);
        self.extend_edge_data_flag(b, BM_ELEM_SMOOTH);
    }

    /// The vertices that take the place of one in a face between two of its edges: along the border from
    /// one to the other, the way that is on the face's side.
    fn corner_verts(&self, bv: &BevVert, f: FaceId, e_prev: EdgeId, e_next: EdgeId) -> Vec<VertId> {
        let (Some(ie), Some(iprev)) = (bv.find_edge_half(e_next), bv.find_edge_half(e_prev)) else {
            return Vec::new();
        };
        let (e, eprev) = (&bv.edges[ie], &bv.edges[iprev]);
        let go_ccw = if e.prev == iprev {
            eprev.prev != ie || e.fnext != f
        } else if eprev.prev == ie {
            false
        } else {
            bv.count_ccw_edges_between(iprev, ie) < bv.count_ccw_edges_between(ie, iprev)
        };
        let bounds = &bv.vmesh.bounds;
        let (mut v, vend, start_at) = if go_ccw {
            (eprev.rightv, e.leftv, e.profile_index)
        } else {
            (eprev.leftv, e.rightv, eprev.profile_index)
        };
        // An edge in an arc: from a point of the arc on.
        let mut on_profile_start = start_at > 0;
        let mut verts = Vec::new();
        if on_profile_start {
            v = if go_ccw { bounds[v].prev } else { bounds[v].next };
        } else {
            verts.push(bounds[v].nv.v);
        }
        for _ in 0..bounds.len() + 1 {
            if v == vend {
                break;
            }
            let at = if go_ccw { v } else { bounds[v].prev };
            let ks: Vec<usize> = if go_ccw {
                let first = if std::mem::take(&mut on_profile_start) { e.profile_index } else { 1 };
                let last = if eprev.rightv == v && eprev.profile_index > 0 { eprev.profile_index } else { self.seg };
                (first..=last).collect()
            } else {
                let first = if std::mem::take(&mut on_profile_start) { eprev.profile_index } else { self.seg - 1 };
                let last = if e.rightv == at && e.profile_index > 0 { e.profile_index } else { 0 };
                (last..=first).rev().collect()
            };
            verts.extend(ks.into_iter().filter_map(|k| bv.vmesh.grid.at(at, 0, k).v.opt()));
            v = if go_ccw { bounds[v].next } else { at };
        }
        verts
    }

    /// `bev_rebuild_polygon`: makes a face again with new vertices for the bevelled ones; `false` when it
    /// has none.
    fn rebuild_polygon(&mut self, f: FaceId) -> bool {
        let (mut vv, mut ee): (Array<VertId>, Array<EdgeId>) = (Array::default(), Array::default());
        let mut nv_bv_map: FxHashMap<VertId, VertId> = FxHashMap::default();
        let mut do_rebuild = false;
        for l in self.bm.loops_of_face(f).map(|l| self.bm.loops[l]) {
            let verts = if self.bm.verts[l.v].test(BM_ELEM_TAG) {
                do_rebuild = true;
                let Some(b) = self.find_bevvert(l.v) else { continue };
                self.corner_verts(&self.verts[b], f, self.bm.loops[l.prev].e, l.e)
            } else {
                vec![l.v]
            };
            for v in verts {
                vv.push(v);
                ee.push(l.e);
                nv_bv_map.entry(v).or_insert(l.v);
            }
        }
        if !do_rebuild {
            return false;
        }
        let n = vv.len();
        let d = NgonData {
            facerep: Some(f),
            nv_bv_map: Some(&nv_bv_map),
            mat_nr: -1,
            do_interp: true,
            ..NgonData::default()
        };
        let f_new = self.create_ngon(vv.as_slice(), d);

        // The edges are like the old ones they are along. A corner's edges take after the next one, but
        // are seams or sharp only where both are.
        let mut e_prev = ee[n - 1];
        for k in 0..n {
            let Some(e_new) = self.bm.edge_exists(vv[k], vv[(k + 1) % n]) else { continue };
            let e = ee[k];
            if e == e_new {
                continue;
            }
            self.bm.edge_attrs_copy(e, e_new);
            if k < n - 1 && e == ee[k + 1] {
                let (edge, prev) = (self.bm.edges[e], self.bm.edges[e_prev]);
                let new = &mut self.bm.edges[e_new];
                if edge.test(BM_ELEM_SEAM) && !prev.test(BM_ELEM_SEAM) {
                    new.disable(BM_ELEM_SEAM);
                }
                if !edge.test(BM_ELEM_SMOOTH) && prev.test(BM_ELEM_SMOOTH) {
                    new.enable(BM_ELEM_SMOOTH);
                }
            } else {
                e_prev = e;
            }
        }
        if let Some(f_new) = f_new {
            self.record_face_kind(Some(f_new), FKind::Recon);
            // Not a new face for the caller, nor are its edges unless another face beside them is.
            self.bm.faces[f_new].disable(BM_ELEM_TAG);
            let edges: Vec<EdgeId> = self.bm.edges_of_face(f_new).collect();
            for e in edges {
                if !self.bm.faces_of_edge(e).any(|f| self.bm.faces[f].test(BM_ELEM_TAG)) {
                    self.disable_flag_out_edge(e);
                }
            }
        }
        true
    }

    /// `bevel_rebuild_existing_polygons`: the faces around a vertex. Adds the old ones to `done`.
    pub fn rebuild_existing_polygons(&mut self, v: VertId, done: &mut Vec<FaceId>, seen: &mut FxHashMap<FaceId, ()>) {
        use crate::bmesh_iterators::{Cursor, LoopsOfVert};
        let mut loops = LoopsOfVert::new(self.bm, v);
        while let Some(l) = loops.step(self.bm) {
            let f = self.bm.loops[l].f;
            if !seen.contains_key(&f) && self.rebuild_polygon(f) {
                seen.insert(f, ());
                done.push(f);
            }
        }
    }

    /// `bevel_reattach_wires`: loose edges at a bevelled vertex go to the nearest new one.
    pub fn reattach_wires(&mut self, v: VertId) {
        let Some(b) = self.find_bevvert(v) else { return };
        for i in 0..self.verts[b].wire_edges.len() {
            let bv = &self.verts[b];
            let Some(&e) = bv.wire_edges.get(i) else { return };
            let vother = self.bm.edges[e].other_vert(v);
            let others: Vec<VertId> = if self.bm.verts[vother].test(BM_ELEM_TAG) {
                let Some(b) = self.find_bevvert(vother) else { return };
                self.verts[b].vmesh.bounds.iter().map(|b| b.nv.v).collect()
            } else {
                vec![vother]
            };
            let mut closest: Option<(VertId, VertId, f32)> = None;
            for bndv in bv.vmesh.bounds.iter() {
                for &other in &others {
                    let d = len_squared_v3v3(self.co(other), bndv.nv.co);
                    if closest.is_none_or(|c| d < c.2) {
                        closest = Some((bndv.nv.v, other, d));
                    }
                }
            }
            if let Some((v1, v2, _)) = closest {
                self.bm.edge_create(v1, v2, Some(e), NO_DOUBLE);
            }
        }
    }

    /// `weld_cross_attrs_copy`: the edges across a bevel that goes straight through take after the edge
    /// that crossed it.
    fn weld_cross_attrs_copy(&mut self, b: usize, bound: usize, e: usize) {
        let bv = &self.verts[b];
        let (e_prev, e_next) = (bv.edges[(e + 3) % 4].e, bv.edges[(e + 1) % 4].e);
        let verts: Vec<VertId> = (0..=bv.edges[e].seg).map(|k| bv.vmesh.grid.at(bound, 0, k).v).collect();
        let differs = |flag: u8| self.bm.edges[e_prev].test(flag) != self.bm.edges[e_next].test(flag);
        let (disable_seam, enable_smooth) = (differs(BM_ELEM_SEAM), differs(BM_ELEM_SMOOTH));
        for pair in verts.windows(2) {
            let &[v1, v2] = pair else { continue };
            let Some(e) = self.bm.edge_exists(v1, v2) else { continue };
            self.bm.edge_attrs_copy(e_prev, e);
            let edge = &mut self.bm.edges[e];
            if disable_seam {
                edge.disable(BM_ELEM_SEAM);
            }
            if enable_smooth {
                edge.enable(BM_ELEM_SMOOTH);
            }
        }
    }

    /// `bevel_build_edge_polygons`: the faces that take the place of an edge, one for each segment.
    pub fn build_edge_polygons(&mut self, e: EdgeId) {
        if !self.bm.edge_is_manifold(e) {
            return;
        }
        let [v1, v2] = self.bm.verts_of_edge(e);
        let (Some(b1), Some(b2)) = (self.find_bevvert(v1), self.find_bevvert(v2)) else { return };
        let halves = self.verts[b1].find_edge_half(e).zip(self.verts[b2].find_edge_half(e));
        let Some((i_e1, i_e2)) = halves else { return };
        let (e1, e2) = (self.verts[b1].edges[i_e1], self.verts[b2].edges[i_e2]);
        let nseg = e1.seg;
        let (i1, i2) = (e1.leftv, e2.leftv);
        // The vertices across both ends, from the left of the first.
        let side1: Array<VertId> = (0..=nseg).map(|k| self.verts[b1].vmesh.grid.at(i1, 0, k).v).collect();
        let side2: Array<VertId> = (0..=nseg).map(|k| self.verts[b2].vmesh.grid.at(i2, 0, nseg - k).v).collect();
        let bound = |b: usize, i: usize| self.verts[b].vmesh.bounds[i].nv.v;
        let (bmv1, bmv4) = (bound(b1, e1.leftv), bound(b1, e1.rightv));
        let (bmv2, bmv3) = (bound(b2, e2.rightv), bound(b2, e2.leftv));
        let (f1, f2) = (e1.fprev, e1.fnext);
        let faces = [f1, f1, f2, f2];

        let mut nv_bv_map: FxHashMap<VertId, VertId> = FxHashMap::default();
        nv_bv_map.insert(bmv1, v1);
        nv_bv_map.entry(bmv2).or_insert(v2);
        let (odd, mid) = (nseg % 2 == 1, nseg / 2);
        // With a seam the middle face takes after one side, and the next to it is moved to the edge.
        let (mut f_choice, mut center_adj_k) = (None, None);
        if odd && e1.is_seam {
            f_choice = self.choose_rep_face(&[f1, f2]);
            if nseg > 1 {
                center_adj_k = Some(if f_choice == f1.opt() { mid + 2 } else { mid });
            }
        }
        let none = EdgeId::NONE;
        let (far, near) = ([none, none, e, e], [e, e, none, none]);
        let (mut v_a, mut v_b) = (bmv1, bmv2);
        for k in 1..=nseg {
            let (v_c, v_d) = (side2[k], side1[k]);
            nv_bv_map.entry(v_d).or_insert(v1);
            nv_bv_map.entry(v_c).or_insert(v2);
            let mut d = NgonData { mat_nr: self.s.mat, do_interp: true, ..NgonData::default() };
            let edges;
            if odd && k == mid + 1 {
                d.facerep = f_choice;
                if e1.is_seam {
                    edges = if f_choice == f1.opt() { far } else { near };
                    d.snap_edge_arr = Some(&edges);
                } else {
                    d.face_arr = Some(&faces);
                }
            } else if odd && Some(k) == center_adj_k {
                (edges, d.facerep) = if k == mid { (far, f1.opt()) } else { (near, f2.opt()) };
                d.snap_edge_arr = Some(&edges);
            } else if !odd && k == mid {
                (edges, d.facerep) = (far, f1.opt());
                d.snap_edge_arr = Some(&edges);
            } else if !odd && k == mid + 1 {
                (edges, d.facerep) = (near, f2.opt());
                d.snap_edge_arr = Some(&edges);
            } else {
                d.facerep = if k <= mid { f1.opt() } else { f2.opt() };
            }
            d.nv_bv_map = Some(&nv_bv_map);
            let f = self.create_ngon(&[v_a, v_b, v_c, v_d], d);
            self.record_face_kind(f, FKind::Edge);
            if let Some(f) = f {
                // Hardened normals look at these corners.
                let loops: Vec<_> = self.bm.loops_of_face(f).collect();
                for l in loops {
                    if [v_a, v_c].contains(&self.bm.loops[l].v) {
                        self.bm.loops[l].enable(ELEM_LONG_TAG);
                    }
                }
            }
            (v_a, v_b) = (v_d, v_c);
        }
        for (a, b) in [(bmv1, bmv2), (bmv3, bmv4)] {
            if let Some(e_new) = self.bm.edge_exists(a, b) {
                self.bm.edge_attrs_copy(e, e_new);
            }
        }
        for (b, bound, e) in [(b1, i1, i_e1), (b2, i2, i_e2)] {
            if is_weld_cross(&self.verts[b]) {
                self.weld_cross_attrs_copy(b, bound, e);
            }
        }
    }
}
