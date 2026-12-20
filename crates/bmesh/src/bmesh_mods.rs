// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/intern/bmesh_mods.cc (v5.3.1). Waiting for multires: splitting
// faces and edges doesn't interpolate displacement grids (`BM_face_interp_multires_ex`).

//! The edits tools are written with: dissolving, joining and splitting faces, splitting, collapsing
//! and rotating edges.

use crate::bmesh_class::{BMesh, EdgeId, ElemId, FaceId, LoopId, VertId};
use crate::bmesh_core::{NO_DOUBLE, NOP};
use crate::bmesh_iterators::{Cursor, LoopsOfEdge};
use blenlib::math_vector::{cross_v3, dot_v3, len_squared_v3v3, madd_v3_fl, negate_v3, normalize_v3, sub_v3};

/// `BM_EDGEROT_CHECK_*`: what keeps [`BMesh::edge_rotate`] from turning an edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EdgeRotateCheck {
    /// An edge is already there.
    pub exists: bool,
    /// Use the edge that is already there.
    pub splice: bool,
    /// The faces would fold over.
    pub degenerate: bool,
    /// The edge would get longer.
    pub beauty: bool,
}

impl BMesh {
    /// `BM_vert_dissolve`: removes a vertex, joining what it is between.
    pub fn vert_dissolve(&mut self, v: VertId) -> bool {
        let len = self.disk_count_at_most(v, 3);
        if len == 1 {
            self.vert_kill(v);
            return true;
        }
        let Some(e) = self.verts[v].e.opt() else {
            self.vert_kill(v);
            return true;
        };
        if !self.vert_is_manifold(v) {
            return self.edge_is_wire(e) && len == 2 && self.vert_collapse_edge(e, v, true, true, true).is_some();
        }
        if len == 2 && self.vert_face_count_is_equal(v, 1) {
            return self.vert_collapse_edge(e, v, true, true, true).is_some();
        }
        self.disk_dissolve(v)
    }

    /// Joins the two faces on an edge, a face that exists already staying beside the new one.
    fn faces_join_pair_on(&mut self, e: EdgeId) -> bool {
        let l = self.edges[e].l;
        let mut double = None;
        self.faces_join_pair(l, self.loops[l].radial_next, true, Some(&mut double)).is_some()
    }

    /// `BM_disk_dissolve`: joins the faces around a vertex into one, the vertex going with them.
    pub fn disk_dissolve(&mut self, v: VertId) -> bool {
        if !self.vert_is_manifold(v) {
            return false;
        }
        // An edge across from the first one stays until last, so that the disk isn't cut in two.
        let (mut keepedge, mut len) = (None, 0);
        let v_e = self.verts[v].e;
        let mut e = v_e;
        if e.is_some() {
            loop {
                e = self.disk_edge_next(e, v);
                if !self.edge_share_face_check(e, v_e) {
                    keepedge = Some(e);
                    break;
                }
                len += 1;
                if e == v_e {
                    break;
                }
            }
        }
        let Some(keepedge) = keepedge else {
            if len == 3 {
                return self.faces_join_pair_on(e)
                    && self.vert_collapse_faces(self.verts[v].e, v, 1.0, true, false, true, true).is_some();
            }
            if len == 2 {
                let Some(e) = self.vert_collapse_faces(v_e, v, 1.0, true, true, true, true) else { return false };
                let l = self.edges[e].l;
                return self.loops[l].radial_next == l || self.faces_join_pair_on(e);
            }
            return true;
        };
        let baseedge = v_e;
        loop {
            let between = self.edges_of_vert(v).find(|&e| self.edge_is_manifold(e) && e != baseedge && e != keepedge);
            match between {
                Some(e) => {
                    if !self.faces_join_pair_on(e) {
                        return false;
                    }
                }
                None => break,
            }
        }
        let join = !self.edge_is_boundary(baseedge);
        let Some(e) = self.vert_collapse_faces(baseedge, v, 1.0, true, join, true, true) else { return false };
        match self.edges[e].l.opt() {
            Some(l) if self.loops[l].radial_next != l => self.faces_join_pair_on(e),
            _ => true,
        }
    }

    /// `BM_faces_join_pair`: joins the faces of two loops on one edge; the second one is turned round
    /// first if it winds the other way. See [`Self::faces_join`].
    pub fn faces_join_pair(
        &mut self,
        l_a: LoopId,
        l_b: LoopId,
        do_del: bool,
        r_double: Option<&mut Option<FaceId>>,
    ) -> Option<FaceId> {
        let (a, b) = (self.loops[l_a], self.loops[l_b]);
        if a.v == b.v {
            self.kernel_loop_reverse(b.f, true);
        }
        self.faces_join(&[a.f, b.f], do_del, r_double)
    }

    /// `BM_face_split`: splits a face between two of its loops that aren't neighbours. The new face and
    /// its loop on the new edge.
    pub fn face_split(
        &mut self,
        f: FaceId,
        l_a: LoopId,
        l_b: LoopId,
        example: Option<EdgeId>,
        no_double: bool,
    ) -> Option<(FaceId, LoopId)> {
        if self.loop_is_adjacent(l_a, l_b) || f != self.loops[l_a].f || f != self.loops[l_b].f {
            return None;
        }
        Some(self.kernel_split_face_make_edge(f, l_a, l_b, example, no_double))
    }

    /// `BM_face_split_n`: [`Self::face_split`] with vertices on the new edge at `cos`.
    pub fn face_split_n(
        &mut self,
        f: FaceId,
        l_a: LoopId,
        l_b: LoopId,
        cos: &[[f32; 3]],
        example: Option<EdgeId>,
    ) -> Option<(FaceId, LoopId)> {
        if (cos.is_empty() && self.loop_is_adjacent(l_a, l_b)) || self.loops[l_a].f != self.loops[l_b].f {
            return None;
        }
        let v_b = self.loops[l_b].v;
        let f_tmp = self.face_copy(f, true, true);
        let (f_new, l_new) = self.kernel_split_face_make_edge(f, l_a, l_b, example, false);
        let mut e = self.loops[l_new].e;
        for &co in cos {
            let (v_new, e_new) = self.kernel_split_edge_make_vert(v_b, e);
            self.verts[v_new].co = co;
            for e_iter in [e, e_new] {
                let mut radial = LoopsOfEdge::new(self, e_iter);
                while let Some(l) = radial.step(self) {
                    if self.loops[l].v == v_new {
                        self.loop_interp_from_face(l, f_tmp, true, true);
                    }
                }
            }
            e = e_new;
        }
        self.face_verts_kill(f_tmp);
        Some((f_new, l_new))
    }

    /// `BM_vert_collapse_faces`: removes a vertex, sliding it along `e_kill` to the other end (as far as
    /// `fac`, for the custom data). With `join_faces` all its faces become one first. The edge left.
    pub fn vert_collapse_faces(
        &mut self,
        e_kill: EdgeId,
        v_kill: VertId,
        fac: f32,
        do_del: bool,
        join_faces: bool,
        kill_degenerate_faces: bool,
        kill_duplicate_faces: bool,
    ) -> Option<EdgeId> {
        let tv = self.edges[e_kill].other_vert(v_kill);
        let w = [1.0 - fac, fac];
        let mut radial = LoopsOfEdge::new(self, e_kill);
        while let Some(tvloop) = radial.step(self) {
            let kvloop = self.loops[tvloop].next;
            if self.loops[tvloop].v == tv && self.loops[kvloop].v == v_kill {
                self.ldata.interp(&[kvloop.slot(), tvloop.slot()], Some(&w), kvloop.slot());
            }
        }
        self.data_interp_from_verts(v_kill, tv, v_kill, fac);

        let e2 = self.disk_edge_next(e_kill, v_kill);
        let tv2 = self.edges[e2].other_vert(v_kill);
        if !join_faces {
            return self.kernel_join_edge_kill_vert(
                e_kill,
                v_kill,
                do_del,
                true,
                kill_degenerate_faces,
                kill_duplicate_faces,
            );
        }
        let faces: Vec<FaceId> = self.faces_of_vert(v_kill).collect();
        if faces.len() < 2 {
            return None;
        }
        let mut double = None;
        let f2 = self.faces_join(&faces, true, Some(&mut double))?;
        if kill_duplicate_faces && let Some(f) = double {
            self.face_kill(f);
        }
        let l_a = self.face_vert_share_loop(f2, tv)?;
        let l_b = self.face_vert_share_loop(f2, tv2)?;
        self.face_split(f2, l_a, l_b, None, false).map(|(_, l)| self.loops[l].e)
    }

    /// `BM_vert_collapse_edge`.
    pub fn vert_collapse_edge(
        &mut self,
        e_kill: EdgeId,
        v_kill: VertId,
        do_del: bool,
        kill_degenerate_faces: bool,
        kill_duplicate_faces: bool,
    ) -> Option<EdgeId> {
        self.vert_collapse_faces(e_kill, v_kill, 1.0, do_del, false, kill_degenerate_faces, kill_duplicate_faces)
    }

    /// `BM_edge_collapse`: removes an edge by merging `v_kill` into the other end, which is returned.
    pub fn edge_collapse(
        &mut self,
        e_kill: EdgeId,
        v_kill: VertId,
        do_del: bool,
        kill_degenerate_faces: bool,
    ) -> VertId {
        self.kernel_join_vert_kill_edge(e_kill, v_kill, do_del, true, kill_degenerate_faces)
    }

    /// `BM_edge_split`: puts a vertex into an edge, `fac` of the way from `v` to the other end, with
    /// averaged custom data. The vertex, and the new edge from `v` to it.
    pub fn edge_split(&mut self, e: EdgeId, v: VertId, fac: f32) -> (VertId, EdgeId) {
        let v_other = self.edges[e].other_vert(v);
        let (v_new, e_new) = self.kernel_split_edge_make_vert(v, e);
        let co = self.verts[v].co;
        self.verts[v_new].co = madd_v3_fl(co, sub_v3(self.verts[v_other].co, co), fac);
        self.edges[e_new].head.hflag = self.edges[e].head.hflag;
        self.edge_attrs_copy(e, e_new);
        // The loops first, then the vertex.
        self.data_interp_face_vert_edge(v_other, v_new, e, fac);
        self.data_interp_from_verts(v, v_other, v_new, fac);
        (v_new, e_new)
    }

    /// `BM_edge_split_n`: cuts an edge `numcuts` times evenly. The new vertices from the edge's first to
    /// its second.
    pub fn edge_split_n(&mut self, e: EdgeId, numcuts: usize) -> Vec<VertId> {
        let mut verts: Vec<VertId> =
            (0..numcuts).map(|i| self.edge_split(e, self.edges[e].v2, 1.0 / (numcuts + 1 - i) as f32).0).collect();
        verts.reverse();
        verts
    }

    /// `BM_edge_verts_swap`.
    pub fn edge_verts_swap(&mut self, e: EdgeId) {
        let edge = &mut self.edges[e];
        std::mem::swap(&mut edge.v1, &mut edge.v2);
        std::mem::swap(&mut edge.v1_disk_link, &mut edge.v2_disk_link);
    }

    /// `BM_edge_calc_rotate`: the loops an edge would be between after it is turned.
    #[must_use]
    pub fn edge_calc_rotate(&self, e: EdgeId, ccw: bool) -> Option<(LoopId, LoopId)> {
        let (mut fa, mut fb) = self.edge_face_pair(e)?;
        let (v1, v2) = self.edge_ordered_verts(e);
        if !ccw {
            std::mem::swap(&mut fa, &mut fb);
        }
        let l1 = self.face_other_vert_loop(fb, v2, v1)?;
        let l2 = self.face_other_vert_loop(fa, v1, v2)?;
        (self.loops[l1].v != self.loops[l2].v).then_some((l1, l2))
    }

    /// `BM_edge_rotate_check`: the edge can be turned.
    #[must_use]
    pub fn edge_rotate_check(&self, e: EdgeId) -> bool {
        let Some((fa, fb)) = self.edge_face_pair(e) else { return false };
        let [v1, v2] = self.verts_of_edge(e);
        [(v2, v1), (v1, v2)].into_iter().all(|(a, b)| {
            let la = self.face_other_vert_loop(fa, a, b).map(|l| self.loops[l].v);
            la != self.face_other_vert_loop(fb, a, b).map(|l| self.loops[l].v)
        })
    }

    /// `BM_edge_rotate_check_degenerate`: the turned edge doesn't fold its faces over.
    #[must_use]
    pub fn edge_rotate_check_degenerate(&self, e: EdgeId, l1: LoopId, l2: LoopId) -> bool {
        let (v1_old, v2_old) = self.edge_ordered_verts(e);
        let (v1, v2) = (self.loops[l1].v, self.loops[l2].v);
        let alt = |l: LoopId, v_old: VertId, v: VertId| {
            self.face_other_vert_loop(self.loops[l].f, v_old, v).map(|l| self.loops[l].v)
        };
        let (Some(v1_alt), Some(v2_alt)) = (alt(l1, v1_old, v1), alt(l2, v2_old, v2)) else { return false };
        let dir = |a: VertId, b: VertId| normalize_v3(sub_v3(self.verts[a].co, self.verts[b].co)).0;
        let (dir_old, dir_new) = (dir(v1_old, v2_old), dir(v1, v2));
        let (dir_v1_new, dir_v2_new) = (dir(v1, v1_alt), dir(v2, v2_alt));
        let folds = |old: [f32; 3], new: [f32; 3]| dot_v3(cross_v3(dir_old, old), cross_v3(dir_new, new)) < 0.0;
        if folds(dir(v1_old, v1), dir_v1_new) || folds(dir(v2_old, v2), dir_v2_new) {
            return false;
        }
        !(dot_v3(dir_new, dir_v1_new) > 0.999 || dot_v3(negate_v3(dir_new), dir_v2_new) > 0.999)
    }

    /// `BM_edge_rotate_check_beauty`: the turned edge is shorter.
    #[must_use]
    pub fn edge_rotate_check_beauty(&self, e: EdgeId, l1: LoopId, l2: LoopId) -> bool {
        self.edge_calc_length_squared(e) > len_squared_v3v3(self.loop_co(l1), self.loop_co(l2))
    }

    /// `BM_edge_rotate`: turns the edge between two faces to their next vertices. The new edge.
    pub fn edge_rotate(&mut self, e: EdgeId, ccw: bool, check: EdgeRotateCheck) -> Option<EdgeId> {
        if !self.edge_rotate_check(e) {
            return None;
        }
        let (l1, l2) = self.edge_calc_rotate(e, ccw)?;
        let (v1, v2) = (self.loops[l1].v, self.loops[l2].v);
        if (check.beauty && !self.edge_rotate_check_beauty(e, l1, l2))
            || (check.exists && self.edge_exists(v1, v2).is_some())
            || (check.degenerate && !self.edge_rotate_check_degenerate(e, l1, l2))
        {
            return None;
        }
        // Made first, so it can take its custom data from the old edge.
        let e_new = self.edge_create(v1, v2, Some(e), if check.splice { NO_DOUBLE } else { NOP });
        let (f1, f2) = (self.loops[l1].f, self.loops[l2].f);
        let (hflag_1, hflag_2) = (self.faces[f1].head.hflag, self.faces[f2].head.hflag);
        let active = self.act_face;
        let is_flipped = !self.edge_is_contiguous(e);
        let mut double = None;
        let (l_a, l_b) = (self.face_edge_share_loop(f1, e)?, self.face_edge_share_loop(f2, e)?);
        let f = self.faces_join_pair(l_a, l_b, true, Some(&mut double))?;
        let (l1, l2) = (self.face_vert_share_loop(f, v1)?, self.face_vert_share_loop(f, v2)?);
        self.face_split(f, l1, l2, None, true)?;
        if let Some((fa, fb)) = self.edge_face_pair(e_new) {
            self.faces[fa].head.hflag = hflag_1;
            self.faces[fb].head.hflag = hflag_2;
            if active.is_some() {
                if active == f1 {
                    self.act_face = fa;
                } else if active == f2 {
                    self.act_face = fb;
                }
            }
            if is_flipped {
                self.face_normal_flip(fb);
                if ccw {
                    // Turning it again goes on the same way.
                    let l = self.edges[e_new].l;
                    self.edges[e_new].l = self.loops[l].radial_next;
                }
            }
        }
        Some(e_new)
    }

    /// `BM_face_loop_separate`: cuts a face's corner loose.
    pub fn face_loop_separate(&mut self, l_sep: LoopId) -> VertId {
        self.kernel_unglue_region_make_vert(l_sep)
    }

    /// `BM_face_loop_separate_multi_isolated`.
    pub fn face_loop_separate_multi_isolated(&mut self, l_sep: LoopId) -> VertId {
        self.kernel_unglue_region_make_vert_multi_isolated(l_sep)
    }

    /// `BM_face_loop_separate_multi`.
    pub fn face_loop_separate_multi(&mut self, loops: &[LoopId]) -> VertId {
        self.kernel_unglue_region_make_vert_multi(loops)
    }
}
