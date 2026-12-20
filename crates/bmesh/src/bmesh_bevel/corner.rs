// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/tools/bmesh_bevel.cc (v5.3.1): making the faces of a corner.

//! The faces that take the place of a vertex.

use crate::array::Array;
use crate::bmesh_bevel::offset::AngleKind;
use crate::bmesh_bevel::types::{
    Affect, BevVert, Bevel, EPSILON, EPSILON_BIG, EdgeHalf, FKind, Grid, MeshKind, PRO_LINE_R, PRO_SQUARE_IN_R,
    PRO_SQUARE_R,
};
use crate::bmesh_bevel::uv::NgonData;
use crate::bmesh_class::{EdgeId, FaceId, LoopId, VertId};
use crate::bmesh_core::NO_DOUBLE;
use crate::math_extra::{Float2, Float3, mul_v2_m3v3};
use blenlib::math_geom::{
    area_poly_v2, axis_dominant_v3_to_m3, closest_to_line_segment_v3, dist_squared_to_line_segment_v3,
    isect_line_line_v3,
};
use blenlib::math_vector::{add_v3, cross_v3, dot_v3, interp_v3, len_squared_v3v3, madd_v3_fl, mid, negate_v3, sub_v3};

/// An old face that stands for a whole corner, its edges at the vertex, and the border vertices inside
/// it, which needn't be moved to the edges to get its data.
struct CenterFace {
    f: FaceId,
    edges: [EdgeId; 2],
    unsnapped: Vec<usize>,
}

impl Bevel<'_> {
    /// `get_incident_edges`.
    fn incident_edges(&self, f: FaceId, v: VertId) -> [EdgeId; 2] {
        let mut edges = self.bm.edges_of_face(f).filter(|&e| self.bm.edges[e].has_vert(v));
        [edges.next().unwrap_or_default(), edges.next().unwrap_or_default()]
    }

    /// `find_closer_edge`.
    fn find_closer_edge(&self, co: Float3, edges: [EdgeId; 2]) -> EdgeId {
        let [a, b] = edges.map(|e| {
            let [v1, v2] = self.bm.verts_of_edge(e).map(|v| self.co(v));
            dist_squared_to_line_segment_v3(co, v1, v2)
        });
        if a < b { edges[0] } else { edges[1] }
    }

    /// `find_face_internal_boundverts`: at most three border vertices inside a face.
    fn face_internal_boundverts(&self, bv: &BevVert, f: FaceId) -> Vec<usize> {
        let inside = |&i: &usize| self.bm.face_point_inside_test(f, bv.vmesh.bounds[i].nv.co);
        bv.bound_order().filter(inside).take(3).collect()
    }

    /// `projected_boundary_area`: how large the border is on a face, with the vertices outside moved to
    /// its edges.
    fn projected_boundary_area(&self, bv: &BevVert, f: FaceId) -> f32 {
        let axis_mat = axis_dominant_v3_to_m3(self.bm.faces[f].no);
        let edges = self.incident_edges(f, bv.v);
        let unsnapped = self.face_internal_boundverts(bv, f);
        let proj: Vec<Float2> = bv
            .bound_order()
            .map(|i| {
                let co = self.co(bv.vmesh.bounds[i].nv.v);
                if unsnapped.contains(&i) {
                    return mul_v2_m3v3(&axis_mat, co);
                }
                let [snap1, snap2] = edges.map(|e| {
                    let [v1, v2] = self.bm.verts_of_edge(e).map(|v| self.co(v));
                    closest_to_line_segment_v3(co, v1, v2).0
                });
                let is_first = len_squared_v3v3(snap1, co) <= len_squared_v3v3(snap2, co);
                mul_v2_m3v3(&axis_mat, if is_first { snap1 } else { snap2 })
            })
            .collect();
        area_poly_v2(&proj)
    }

    /// `frep_for_center_poly`: the face the middle of a corner takes after.
    fn frep_for_center_poly(&self, bv: &BevVert) -> Option<FaceId> {
        let consider_all = bv.selcount == 1 || self.affect_vertices_odd;
        let mut any = None;
        let mut choices: Vec<FaceId> = Vec::new();
        for e in bv.edges.iter().filter(|e| e.is_bev || consider_all) {
            let Some(f) = self.choose_rep_face(&[e.fprev, e.fnext]) else { continue };
            any = any.or(Some(f));
            if choices.contains(&f) {
                continue;
            }
            // Not one on which the corner has no area: its UVs would be in a line.
            if self.has_math_layers() && self.projected_boundary_area(bv, f) < EPSILON_BIG {
                continue;
            }
            choices.push(f);
        }
        if choices.is_empty() { any } else { self.choose_rep_face(&choices) }
    }

    /// The face for the middle, if there are seams so that there can't be one for each side.
    fn center_face(&self, bv: &BevVert) -> Option<CenterFace> {
        let f = self.frep_for_center_poly(bv).filter(|_| bv.any_seam)?;
        Some(CenterFace { f, edges: self.incident_edges(f, bv.v), unsnapped: self.face_internal_boundverts(bv, f) })
    }

    /// Makes a face of the corner.
    fn corner_ngon(&mut self, bv: &BevVert, verts: &[VertId], d: NgonData<'_>) -> Option<FaceId> {
        let f = self.create_ngon(verts, NgonData { bv: bv.v, mat_nr: self.s.mat, do_interp: true, ..d });
        self.record_face_kind(f, FKind::Vert);
        f
    }

    /// `build_center_ngon`: the polygon in the middle when the number of segments is odd.
    fn build_center_ngon(&mut self, bv: &BevVert) {
        let ns2 = self.seg / 2;
        let center = self.center_face(bv);
        let (mut vv, mut vf, mut ve) = (Vec::new(), Vec::new(), Vec::new());
        for i in bv.bound_order() {
            let v = bv.vmesh.grid.at(i, ns2, ns2).v;
            vv.push(v);
            if let Some(c) = &center {
                vf.push(c.f);
                let snapped = !c.unsnapped.contains(&i);
                ve.push(if snapped { self.find_closer_edge(self.co(v), c.edges) } else { EdgeId::NONE });
            } else {
                vf.push(self.boundvert_rep_face(bv, i).0.unwrap_or_default());
                ve.push(EdgeId::NONE);
            }
        }
        let facerep = center.map(|c| c.f);
        let d = NgonData { face_arr: Some(&vf), facerep, snap_edge_arr: Some(&ve), ..NgonData::default() };
        self.corner_ngon(bv, &vv, d);
    }

    /// `build_square_in_vmesh`: the corner of a cube with a square profile turned inwards: its sides meet.
    fn build_square_in_vmesh(&mut self, bv: &mut BevVert, grid: &Grid) {
        let (n, ns) = (bv.vmesh.count(), self.seg);
        let ns2 = ns / 2;
        for i in 0..n {
            for k in 1..ns {
                let vm = &mut bv.vmesh.grid;
                vm.set_co(i, 0, k, grid.co(i, 0, k));
                if i > 0 && k <= ns2 {
                    vm.at_mut(i, 0, k).v = vm.at(i - 1, 0, ns - k).v;
                } else if i == n - 1 && k > ns2 {
                    vm.at_mut(i, 0, k).v = vm.at(0, 0, ns - k).v;
                } else {
                    self.create_mesh_bmvert(vm, i, 0, k, bv.v);
                }
            }
        }
        if ns % 2 == 1 {
            for i in 0..n {
                let v = bv.vmesh.grid.at(i, 0, ns2).v;
                bv.vmesh.grid.at_mut(i, ns2, ns2).v = v;
            }
            self.build_center_ngon(bv);
        }
    }

    /// `square_out_adj_vmesh`: the grid for a square profile: every side goes on straight to the edges and
    /// from there to the old vertex. Only for even numbers of segments, as in the original.
    fn square_out_adj_vmesh(&self, bv: &BevVert) -> Grid {
        let bounds = &bv.vmesh.bounds;
        let (n, ns) = (bounds.len(), self.seg);
        let ns2 = ns / 2;
        let ns2inv = 1.0 / ns2 as f32;
        let bv_co = self.co(bv.v);
        let line = |e: &EdgeHalf| self.bm.verts_of_edge(e.e).map(|v| self.co(v));

        // Where the line from each border vertex to the next crosses the edge between them.
        let mut on_edge: Array<Option<Float3>> = Array::new(n);
        let mut i = 0;
        while i < n {
            let bndv = &bounds[i];
            let co = bndv.nv.co;
            let edges = bndv.efirst.zip(bndv.elast).map(|(e1, e2)| (bv.edges[e1], bv.edges[e2]));
            if bndv.is_patch_start {
                for _ in 0..2 {
                    on_edge[i] = Some(mid(bounds[i].nv.co, bounds[bounds[i].next].nv.co));
                    i += 1;
                }
            } else if bndv.is_arc_start {
                on_edge[i] = Some(bndv.profile.middle);
                i += 1;
            } else if let Some((e1, e2)) = edges
                && self.edges_angle_kind(&e1, &e2, bv.v) == AngleKind::Smaller
            {
                let ([a1, a2], [b1, b2]) = (line(&e1), line(&e2));
                let (dir1, dir2) = (sub_v3(a1, a2), sub_v3(b1, b2));
                let v1co = isect_line_line_v3(a1, a2, co, add_v3(co, dir2)).map(|m| m.0);
                let v2co = isect_line_line_v3(b1, b2, co, add_v3(co, dir1)).map(|m| m.0);
                let iprev = if i == 0 { n - 1 } else { i - 1 };
                for (at, co) in [(i, v2co), (iprev, v1co)] {
                    let Some(co) = co else { continue };
                    // The one nearer to the vertex, if there are two.
                    let keep = on_edge[at].filter(|&c| len_squared_v3v3(c, bv_co) <= len_squared_v3v3(co, bv_co));
                    on_edge[at] = Some(keep.unwrap_or(co));
                }
            }
            i += 1;
        }
        // Where that didn't give any, something near.
        for i in 0..n {
            if on_edge[i].is_some() {
                continue;
            }
            let bndv = &bounds[i];
            let next = &bounds[bndv.next];
            let (co1, co2) = (bndv.nv.co, next.nv.co);
            let prev_is_arc = bounds[bndv.prev].is_arc_start;
            let found = next.efirst.and_then(|e| {
                let [v1, v2] = line(&bv.edges[e]);
                if prev_is_arc && next.is_arc_start {
                    return isect_line_line_v3(v1, v2, co1, co2).map(|m| m.0);
                }
                Some(closest_to_line_segment_v3(if prev_is_arc { co1 } else { co2 }, v1, v2).0)
            });
            on_edge[i] = Some(found.unwrap_or_else(|| mid(co1, co2)));
        }
        // From there to the vertex.
        let centerline = |i: usize, j: usize| {
            interp_v3(on_edge[i].unwrap_or(bv_co), bv_co, if j == 0 { 0.0 } else { j as f32 * ns2inv })
        };
        let start = |i: usize| on_edge[i].unwrap_or(bv_co);

        let mut grid = Grid::new(n, ns);
        for i in 0..n {
            let iprev = if i == 0 { n - 1 } else { i - 1 };
            let co1 = bounds[i].nv.co;
            for j in 0..ns2 {
                grid.set_co(i, j, 0, interp_v3(co1, start(iprev), j as f32 * ns2inv));
            }
            for k in 1..=ns2 {
                grid.set_co(i, 0, k, interp_v3(co1, start(i), k as f32 * ns2inv));
            }
        }
        grid.set_co(0, ns2, ns2, bv_co);
        grid.copy_equiv_verts();
        // Inside, where the lines from side to side cross.
        for i in 0..n {
            let iprev = if i == 0 { n - 1 } else { i - 1 };
            let at = |i: usize, j: usize| if j == 0 { start(i) } else { centerline(i, j) };
            for j in 1..ns2 {
                for k in 1..=ns2 {
                    let (side_k, side_j) = (grid.co(i, 0, k), grid.co(i, j, 0));
                    let co = match isect_line_line_v3(side_k, at(iprev, k), side_j, at(i, j)) {
                        None => interp_v3(side_k, at(iprev, k), j as f32 * ns2inv),
                        Some((a, b)) => mid(a, b),
                    };
                    grid.set_co(i, j, k, co);
                }
            }
        }
        grid.copy_equiv_verts();
        grid
    }

    /// `snap_edge_for_center_vmesh_vert`.
    fn snap_edge_for_center_vert(
        i: usize,
        (eprev, enext): (EdgeId, EdgeId),
        rep_faces: &Array<FaceId>,
        center_frep: FaceId,
        frep_beats_next: &Array<bool>,
    ) -> EdgeId {
        let n = rep_faces.len();
        let (previ, nexti) = ((i + n - 1) % n, (i + 1) % n);
        if frep_beats_next[previ] && rep_faces[previ] == center_frep {
            eprev
        } else if !frep_beats_next[i] && rep_faces[nexti] == center_frep {
            enext
        } else {
            EdgeId::NONE
        }
    }

    /// `snap_edges_for_vmesh_vert`: for the corners of a face of the grid, the edges they are moved to so
    /// that the data of a face beside them fits. Only for odd numbers of segments.
    fn snap_edges_for_vert(
        &self,
        (i, j, k): (usize, usize, usize),
        [eprev, enext, enextnext]: [EdgeId; 3],
        rep_faces: &Array<FaceId>,
        center_frep: FaceId,
        frep_beats_next: &Array<bool>,
    ) -> [EdgeId; 4] {
        let ns2 = self.seg / 2;
        let n = rep_faces.len();
        let previ = (i + n - 1) % n;
        [(j, k), (j, k + 1), (j + 1, k + 1), (j + 1, k)].map(|(jj, kk)| {
            let on = |ok: bool, e: EdgeId| if ok { e } else { EdgeId::NONE };
            if jj < ns2 && kk == ns2 {
                on(!frep_beats_next[i], enext)
            } else if jj < ns2 && kk == ns2 + 1 {
                on(frep_beats_next[i], enext)
            } else if jj == ns2 && kk < ns2 {
                on(frep_beats_next[previ], eprev)
            } else if jj == ns2 && kk == ns2 {
                Self::snap_edge_for_center_vert(i, (eprev, enext), rep_faces, center_frep, frep_beats_next)
            } else if jj == ns2 && kk == ns2 + 1 {
                let edges = (enext, enextnext);
                Self::snap_edge_for_center_vert((i + 1) % n, edges, rep_faces, center_frep, frep_beats_next)
            } else {
                EdgeId::NONE
            }
        })
    }

    /// `bevel_build_rings`: a grid of quads, with a polygon in the middle when the number of segments is
    /// odd.
    fn build_rings(&mut self, bv: &mut BevVert, vpipe: Option<usize>) {
        let (n, ns) = (bv.vmesh.count(), self.seg);
        let (ns2, odd) = (ns / 2, ns % 2 == 1);
        let grid = if self.pro_super_r == PRO_SQUARE_R && bv.selcount >= 3 && !odd {
            self.square_out_adj_vmesh(bv)
        } else if let Some(vpipe) = vpipe {
            self.pipe_adj_vmesh(bv, vpipe)
        } else {
            let is_cube = self.tri_corner_test(bv) == 1;
            let grid = if is_cube { self.tri_corner_adj_vmesh(bv) } else { self.adj_vmesh(bv) };
            if is_cube && self.pro_super_r == PRO_SQUARE_IN_R {
                self.build_square_in_vmesh(bv, &grid);
                return;
            }
            grid
        };
        for (i, j, k) in grid.places() {
            if !(j == 0 && (k == 0 || k == ns)) && grid.is_canon(i, j, k) {
                bv.vmesh.grid.set_co(i, j, k, grid.co(i, j, k));
                self.create_mesh_bmvert(&mut bv.vmesh.grid, i, j, k, bv.v);
            }
        }
        bv.vmesh.grid.copy_equiv_verts();
        let bv = &*bv;

        let rep_faces: Array<FaceId> =
            bv.bound_order().map(|i| self.boundvert_rep_face(bv, i).0.unwrap_or_default()).collect();
        let is_edges = self.s.affect == Affect::Edges;
        // With an odd number of segments the faces in the middle of a side take after one of two.
        let (mut center_frep, mut frep_beats_next) = (FaceId::NONE, Array::<bool>::new(n));
        let mut center: (Array<VertId>, Array<FaceId>, Array<EdgeId>) = (Array::new(n), Array::new(n), Array::new(n));
        if odd && is_edges {
            center_frep = self.frep_for_center_poly(bv).unwrap_or_default();
            for i in 0..n {
                let winner = self.choose_rep_face(&[rep_faces[i], rep_faces[(i + 1) % n]]);
                frep_beats_next[i] = winner.unwrap_or_default() == rep_faces[i];
            }
        }
        for i in 0..n {
            let bndv = &bv.vmesh.bounds[i];
            let (f, f2) = (rep_faces[i], rep_faces[bndv.next]);
            let fc = if frep_beats_next[i] { f } else { f2 };
            let edge_of = |at: usize| {
                let b = &bv.vmesh.bounds[at];
                let e = if is_edges { b.ebev } else { b.efirst };
                e.map(|e| bv.edges[e])
            };
            let (e, eprev, enext) = (edge_of(i), edge_of(bndv.prev), edge_of(bndv.next));
            let id = |e: Option<EdgeHalf>| e.map_or(EdgeId::NONE, |e| e.e);
            let seam_id = |e: Option<EdgeHalf>| id(e.filter(|e| e.is_seam));
            let is_seam = e.is_none_or(|e| e.is_seam);
            for j in 0..ns2 {
                for k in 0..ns2 + usize::from(odd) {
                    let vm = &bv.vmesh.grid;
                    let verts =
                        [vm.at(i, j, k), vm.at(i, j, k + 1), vm.at(i, j + 1, k + 1), vm.at(i, j + 1, k)].map(|nv| nv.v);
                    let mut fr = [f; 4];
                    let mut se = [EdgeId::NONE; 4];
                    if !is_edges {
                        fr = [f2; 4];
                        if j < k {
                            if k == ns2 && j == ns2 - 1 {
                                (se[2], se[3]) = (id(enext), id(e));
                            }
                        } else if j == k {
                            (se[0], se[2]) = (id(e), id(e));
                            if !is_seam {
                                fr[3] = f;
                            }
                        }
                    } else if odd {
                        let edges = [seam_id(eprev), seam_id(e), seam_id(enext)];
                        se = self.snap_edges_for_vert((i, j, k), edges, &rep_faces, center_frep, &frep_beats_next);
                        if k == ns2 {
                            fr = if is_seam { [fc; 4] } else { [f, f2, f2, f] };
                            if j == ns2 - 1 {
                                center.0[i] = verts[3];
                                center.1[i] = if bv.any_seam { center_frep } else { f };
                                center.2[i] = se[3];
                            }
                        }
                    } else {
                        if k == ns2 - 1 {
                            se[1] = id(e);
                        }
                        if j == ns2 - 1 && eprev.is_some() {
                            se[3] = id(eprev);
                        }
                        se[2] = if se[1].is_some() { se[1] } else { se[3] };
                    }
                    let d = NgonData { face_arr: Some(&fr), snap_edge_arr: Some(&se), ..NgonData::default() };
                    self.corner_ngon(bv, &verts, d);
                }
            }
        }
        if odd && is_edges {
            let facerep = self.frep_for_center_poly(bv).filter(|_| bv.any_seam);
            let d = NgonData {
                face_arr: Some(center.1.as_slice()),
                facerep,
                snap_edge_arr: Some(center.2.as_slice()),
                ..NgonData::default()
            };
            self.corner_ngon(bv, center.0.as_slice(), d);
        } else if odd {
            self.build_center_ngon(bv);
        }
    }

    /// `bevel_build_cutoff`: a polygon over each profile, and one in the middle.
    fn build_cutoff(&mut self, bv: &mut BevVert) {
        let (n, ns) = (bv.vmesh.count(), self.seg);
        for i in 0..n {
            let bndv = &bv.vmesh.bounds[i];
            let prev = bndv.prev;
            let prev_pro = &bv.vmesh.bounds[prev].profile;
            let mut down = cross_v3(bndv.profile.plane_no, prev_pro.plane_no);
            if dot_v3(down, self.bm.verts[bv.v].no) > 0.0 {
                down = negate_v3(down);
            }
            let sqrt2 = 2.0_f32.sqrt();
            let length = (bndv.profile.height / sqrt2 + prev_pro.height / sqrt2) / 2.0;
            let co = madd_v3_fl(bndv.nv.co, down, length);
            bv.vmesh.grid.set_co(i, 1, 0, co);
            bv.vmesh.grid.set_co(prev, 1, 1, co);
        }
        // The three may come together.
        let co = |i: usize| bv.vmesh.grid.co(i, 1, 0);
        let is_apart = |a: usize, b: usize| len_squared_v3v3(co(a), co(b)) > EPSILON;
        let build_center = n != 3 || (is_apart(0, 1) && is_apart(0, 2) && is_apart(1, 2));
        let v = bv.v;
        for i in 0..n {
            let vm = &mut bv.vmesh;
            if build_center {
                self.create_mesh_bmvert(&mut vm.grid, i, 1, 0, v);
                vm.grid.at_mut(vm.bounds[i].prev, 1, 1).v = vm.grid.at(i, 1, 0).v;
            } else if i == 0 {
                self.create_mesh_bmvert(&mut vm.grid, 0, 1, 0, v);
            } else {
                vm.grid.at_mut(i, 1, 0).v = vm.grid.at(0, 1, 0).v;
            }
        }
        let bv = &*bv;
        let d = NgonData { bv: v, mat_nr: self.s.mat, do_interp: true, ..NgonData::default() };
        for i in 0..n {
            let vm = &bv.vmesh.grid;
            let mut verts = vec![vm.at(i, 1, 0).v];
            verts.extend((0..=ns).map(|k| vm.at(i, 0, k).v));
            if build_center {
                verts.push(vm.at(i, 1, 1).v);
            }
            self.create_ngon(&verts, d);
        }
        if build_center {
            let verts: Vec<VertId> = (0..n).map(|i| bv.vmesh.grid.at(i, 1, 0).v).collect();
            self.create_ngon(&verts, d);
        }
    }

    /// `bevel_build_poly`: one polygon.
    fn build_poly(&mut self, bv: &BevVert) -> Option<FaceId> {
        let center = self.center_face(bv);
        let (mut verts, mut faces, mut edges) = (Vec::new(), Vec::new(), Vec::new());
        for i in bv.bound_order() {
            let bndv = &bv.vmesh.bounds[i];
            let seg = bndv.ebev.map_or(1, |e| bv.edges[e].seg).max(1);
            let rep = self.boundvert_rep_face(bv, i).0.unwrap_or_default();
            for k in 0..seg {
                let v = if k == 0 { bndv.nv.v } else { bv.vmesh.grid.at(i, 0, k).v };
                verts.push(v);
                let Some(c) = &center else {
                    faces.push(rep);
                    edges.push(EdgeId::NONE);
                    continue;
                };
                faces.push(c.f);
                let is_free = if k == 0 { c.unsnapped.contains(&i) } else { k < seg / 2 };
                edges.push(if is_free { EdgeId::NONE } else { self.find_closer_edge(self.co(v), c.edges) });
            }
        }
        if verts.len() <= 2 {
            return None;
        }
        let facerep = center.map(|c| c.f);
        let d = NgonData { face_arr: Some(&faces), facerep, snap_edge_arr: Some(&edges), ..NgonData::default() };
        self.corner_ngon(bv, &verts, d)
    }

    /// `bevel_build_trifan`: the polygon split into triangles from its last vertex.
    fn build_trifan(&mut self, bv: &BevVert) {
        let Some(mut f) = self.build_poly(bv) else { return };
        let mut l_fan = self.bm.loops[self.bm.faces[f].l_first].prev;
        let v_fan = self.bm.loops[l_fan].v;
        while self.bm.faces[f].len > 3 {
            let l_other = self.bm.loops[self.bm.loops[l_fan].next].next;
            let Some((f_new, l_new)) = self.bm.face_split(f, l_fan, l_other, None, false) else { break };
            self.flag_out_edge(self.bm.loops[l_new].e);
            let near: LoopId = if self.bm.faces[f_new].len > self.bm.faces[f].len {
                f = f_new;
                l_new
            } else {
                l_fan
            };
            let l = self.bm.loops[near];
            let around = [near, l.next, l.prev];
            l_fan = around.into_iter().find(|&l| self.bm.loops[l].v == v_fan).unwrap_or(near);
            self.record_face_kind(Some(f_new), FKind::Vert);
        }
    }

    /// `bevel_vert_two_edges`: a vertex between two edges becomes a curve.
    fn build_two_edges(&mut self, bv: &mut BevVert) {
        let ns = self.seg;
        let vm = &mut bv.vmesh;
        if ns > 1 {
            // As the original, which makes the points with the profile as it was before this.
            let pro = &mut vm.bounds[0].profile;
            let [start, end] = [0, 1].map(|i| self.co(vm.grid.at(i, 0, 0).v));
            pro.super_r = self.pro_super_r;
            (pro.start, pro.end, pro.middle) = (start, end, self.co(bv.v));
            (pro.plane_co, pro.plane_no, pro.proj_dir) = ([0.0; 3], [0.0; 3], [0.0; 3]);
            for k in 1..ns {
                let co = self.profile_point(&vm.bounds[0].profile, k, ns);
                vm.grid.set_co(0, 0, k, co);
                self.create_mesh_bmvert(&mut vm.grid, 0, 0, k, bv.v);
            }
            vm.grid.set_co(0, 0, ns, end);
            for k in 1..ns {
                vm.grid.copy((1, 0, ns - k), (0, 0, k));
            }
        }
        if !self.bm.vert_face_check(bv.v) {
            // Without faces nothing else makes the edges.
            let example = bv.edges[0].e;
            for k in 0..ns {
                let (v1, v2) = (vm.grid.at(0, 0, k).v, vm.grid.at(0, 0, k + 1).v);
                let e = self.bm.edge_create(v1, v2, Some(example), NO_DOUBLE);
                self.flag_out_edge(e);
            }
        }
    }

    /// `build_vmesh`: makes the vertices and faces of a corner.
    pub fn build_vmesh(&mut self, bv: &mut BevVert) {
        let (n, ns) = (bv.vmesh.count(), self.seg);
        bv.vmesh.grid = Grid::new(n, ns);
        // Two edges that go on into each other share their vertices.
        let weld = bv.selcount == 2 && n == 2;
        let mut welds = Vec::new();
        for i in 0..n {
            let co = bv.vmesh.bounds[i].nv.co;
            bv.vmesh.grid.set_co(i, 0, 0, co);
            self.create_mesh_bmvert(&mut bv.vmesh.grid, i, 0, 0, bv.v);
            bv.vmesh.bounds[i].nv.v = bv.vmesh.grid.at(i, 0, 0).v;
            if weld && bv.vmesh.bounds[i].ebev.is_some() {
                welds.push(i);
            }
        }
        if let &[weld1, weld2] = welds.as_slice() {
            self.set_profile_params(bv, weld1);
            self.set_profile_params(bv, weld2);
            self.move_weld_profile_planes(bv, weld1, weld2);
        }
        self.calculate_vm_profiles(bv);

        // The border.
        for i in 0..n {
            let next = bv.vmesh.bounds[i].next;
            bv.vmesh.grid.copy((i, 0, ns), (next, 0, 0));
            if bv.vmesh.kind == MeshKind::Adj {
                continue;
            }
            for k in 1..ns {
                if bv.vmesh.bounds[i].ebev.is_some() {
                    let co = self.profile_point(&bv.vmesh.bounds[i].profile, k, ns);
                    bv.vmesh.grid.set_co(i, 0, k, co);
                    if !weld {
                        self.create_mesh_bmvert(&mut bv.vmesh.grid, i, 0, k, bv.v);
                    }
                } else if n == 2 {
                    bv.vmesh.grid.copy((i, 0, k), (1 - i, 0, ns - k));
                }
            }
        }
        if let &[weld1, weld2] = welds.as_slice() {
            bv.vmesh.kind = MeshKind::None;
            let [line1, line2] = [weld1, weld2].map(|i| bv.vmesh.bounds[i].profile.super_r == PRO_LINE_R);
            for k in 1..ns {
                let (co1, co2) = (bv.vmesh.grid.co(weld1, 0, k), bv.vmesh.grid.co(weld2, 0, ns - k));
                let co = match (line1, line2) {
                    (true, false) => co2,
                    (false, true) => co1,
                    _ => mid(co1, co2),
                };
                bv.vmesh.grid.set_co(weld1, 0, k, co);
                self.create_mesh_bmvert(&mut bv.vmesh.grid, weld1, 0, k, bv.v);
            }
            for k in 1..ns {
                bv.vmesh.grid.copy((weld2, 0, ns - k), (weld1, 0, k));
            }
        }

        let mut vpipe = None;
        if (n == 3 || n == 4) && ns > 1 {
            vpipe = self.pipe_test(bv);
            if vpipe.is_some() {
                bv.vmesh.kind = MeshKind::Adj;
            }
        }
        match bv.vmesh.kind {
            MeshKind::None if n == 2 && self.s.affect == Affect::Vertices => self.build_two_edges(bv),
            MeshKind::None => {}
            MeshKind::Poly => {
                self.build_poly(bv);
            }
            MeshKind::Adj => self.build_rings(bv, vpipe),
            MeshKind::TriFan => self.build_trifan(bv),
            MeshKind::Cutoff => self.build_cutoff(bv),
        }
    }
}
