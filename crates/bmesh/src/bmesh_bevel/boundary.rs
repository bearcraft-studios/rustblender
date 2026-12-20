// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/tools/bmesh_bevel.cc (v5.3.1): the border round a bevelled vertex, and
// making the widths of edges fit at both ends.

//! The border round each bevelled vertex.

use crate::array::Array;
use crate::bmesh_bevel::offset::AngleKind;
use crate::bmesh_bevel::types::{
    Affect, BevVert, Bevel, BoundVert, EPSILON_ANG, EPSILON_BIG, MeshKind, Miter, VMeshMethod,
};
use crate::bmesh_class::{BM_ELEM_SEAM, BM_ELEM_SMOOTH, BM_ELEM_TAG, FaceId, VertId};
use blenlib::math_geom::isect_line_plane_v3;
use blenlib::math_vector::{angle_normalized_v3v3, dot_v3, madd_v3_fl, normalize_v3, sub_v3};

/// `BEVEL_MATCH_SPEC_WEIGHT`: how much the widths that were asked for count against widths that fit.
const MATCH_SPEC_WEIGHT: f64 = 0.2;

/// A border vertex: the place of its corner, and its own on the border.
type BoundRef = (usize, usize);

impl Bevel<'_> {
    /// `check_edge_data_seam_sharp_edges`: how far seams or sharp edges that end here go on round the
    /// border.
    fn check_edge_data_seam_sharp_edges(&self, bv: &mut BevVert, flag: u8) {
        let hasnot = |bv: &BevVert, e: usize| {
            let edge = &self.bm.edges[bv.edges[e].e];
            if flag == BM_ELEM_SEAM { !edge.test(BM_ELEM_SEAM) } else { edge.test(BM_ELEM_SMOOTH) }
        };
        // The first edge that has it.
        let mut first = 0;
        while hasnot(bv, first) {
            first = bv.edges[first].next;
            if first == 0 {
                return;
            }
        }
        let mut e = first;
        loop {
            let mut count = 0;
            let mut ne = bv.edges[e].next;
            while hasnot(bv, ne) && ne != first {
                count += usize::from(bv.edges[ne].is_bev);
                ne = bv.edges[ne].next;
            }
            if ne == e {
                return;
            }
            let bound = &mut bv.vmesh.bounds[bv.edges[e].rightv];
            if flag == BM_ELEM_SEAM {
                bound.seam_len = count;
            } else {
                bound.sharp_len = count;
            }
            e = ne;
            if e == first {
                return;
            }
        }
    }

    /// `set_bound_vert_seams`.
    fn set_bound_vert_seams(&self, bv: &mut BevVert) {
        bv.any_seam = false;
        for i in 0..bv.vmesh.bounds.len() {
            let v = &bv.vmesh.bounds[i];
            let mut any_seam = false;
            if let (Some(mut e), Some(elast)) = (v.efirst, v.elast) {
                loop {
                    any_seam |= bv.edges[e].is_seam;
                    if e == elast {
                        break;
                    }
                    e = bv.edges[e].next;
                }
            }
            bv.vmesh.bounds[i].any_seam = any_seam;
            bv.any_seam |= any_seam;
        }
        if self.s.mark_seam {
            self.check_edge_data_seam_sharp_edges(bv, BM_ELEM_SEAM);
        }
        if self.s.mark_sharp {
            self.check_edge_data_seam_sharp_edges(bv, BM_ELEM_SMOOTH);
        }
    }

    /// `build_boundary_vertex_only`: one border vertex on every edge.
    fn build_boundary_vertex_only(&self, bv: &mut BevVert, construct: bool) {
        for i in 0..bv.edges.len() {
            let e = bv.edges[i];
            let co = self.slide_dist(e.e, bv.v, e.offset_l);
            if construct {
                let v = bv.vmesh.add_bound_vert(co);
                (bv.vmesh.bounds[v].efirst, bv.vmesh.bounds[v].elast) = (Some(i), Some(i));
                (bv.edges[i].leftv, bv.edges[i].rightv) = (v, v);
            } else {
                bv.vmesh.bounds[e.leftv].nv.co = co;
            }
        }
        if construct {
            self.set_bound_vert_seams(bv);
            if self.affect_vertices_odd && !bv.any_seam && !self.contig_ldata_around_vert(bv.v) {
                bv.any_seam = true;
            }
            bv.vmesh.kind = if bv.vmesh.count() == 2 {
                MeshKind::None
            } else if self.seg == 1 {
                MeshKind::Poly
            } else {
                MeshKind::Adj
            };
        }
    }

    /// `build_boundary_terminal_edge`: where a bevelled edge ends: two border vertices beside it, and
    /// others on the edges away from it.
    fn build_boundary_terminal_edge(&self, bv: &mut BevVert, efirst: usize, construct: bool) {
        // Adds a border vertex from one edge to another, or moves the one that is there.
        let place = |bv: &mut BevVert, co, at: usize, from: usize, to: usize| {
            if construct {
                let v = bv.vmesh.add_bound_vert(co);
                (bv.vmesh.bounds[v].efirst, bv.vmesh.bounds[v].elast) = (Some(from), Some(to));
                v
            } else {
                bv.vmesh.bounds[at].nv.co = co;
                at
            }
        };
        let e = bv.edges[efirst];
        if bv.edgecount() == 2 {
            // Only one other edge: at right angles to this one, and back on that.
            let co = self.offset_in_plane(&e, self.face_no(e.fprev).or_else(|| self.face_no(e.fnext)), true);
            let v = place(bv, co, e.leftv, efirst, efirst);
            bv.edges[efirst].leftv = v;
            bv.vmesh.bounds[v].ebev = Some(efirst);
            let co = self.offset_in_plane(&e, self.face_no(e.fnext).or_else(|| self.face_no(e.fprev)), false);
            bv.edges[efirst].rightv = place(bv, co, e.rightv, efirst, efirst);
            let other = bv.edges[e.next];
            let co = self.slide_dist(other.e, bv.v, e.offset_l);
            let v = place(bv, co, other.leftv, e.next, e.next);
            (bv.edges[e.next].leftv, bv.edges[e.next].rightv) = (v, v);
            if construct {
                self.set_bound_vert_seams(bv);
            }
        } else {
            let leg_slide = self.is_along_edges();
            let co = if leg_slide {
                self.slide_dist(bv.edges[e.prev].e, bv.v, e.offset_l)
            } else {
                self.offset_meet(bv, e.prev, efirst, e.fprev, false, None)
            };
            let v = place(bv, co, e.leftv, e.prev, efirst);
            bv.edges[efirst].leftv = v;
            if construct {
                bv.vmesh.bounds[v].ebev = Some(efirst);
                (bv.edges[e.prev].leftv, bv.edges[e.prev].rightv) = (v, v);
            }
            let next = bv.edges[e.next];
            let co = if leg_slide {
                self.slide_dist(next.e, bv.v, e.offset_r)
            } else {
                self.offset_meet(bv, efirst, e.next, next.fprev, false, None)
            };
            let v = place(bv, co, next.leftv, efirst, e.next);
            if construct {
                (bv.edges[e.next].leftv, bv.edges[e.next].rightv) = (v, v);
                bv.edges[efirst].rightv = v;
            }
            // The others, as far away as the profile needs.
            let mut d = e.offset_l_spec;
            if self.s.profile < 0.25 {
                d *= 2.0_f32.sqrt();
            }
            let mut i = next.next;
            while bv.edges[i].next != efirst {
                let other = bv.edges[i];
                let co = self.slide_dist(other.e, bv.v, d);
                let v = place(bv, co, other.leftv, i, i);
                (bv.edges[i].leftv, bv.edges[i].rightv) = (v, v);
                i = other.next;
            }
        }
        if bv.edgecount() >= 3 {
            // The profile goes over the old vertex.
            self.set_profile_params(bv, 0);
            self.move_profile_plane(bv, 0);
        }
        if construct {
            self.set_bound_vert_seams(bv);
            bv.vmesh.kind = match bv.vmesh.count() {
                2 if bv.edgecount() == 3 => MeshKind::None,
                3 => MeshKind::TriFan,
                _ => MeshKind::Poly,
            };
        }
    }

    /// `adjust_miter_coords`: moves the ends of an outer miter apart.
    fn adjust_miter_coords(&self, bv: &mut BevVert, emiter: usize) {
        let v1 = bv.edges[emiter].rightv;
        let mut v3 = bv.vmesh.bounds[v1].next;
        if self.s.miter_outer == Miter::Patch {
            v3 = bv.vmesh.bounds[v3].next;
        }
        let co2 = bv.vmesh.bounds[v1].nv.co;
        if bv.vmesh.bounds[v1].is_arc_start {
            bv.vmesh.bounds[v1].profile.middle = co2;
        }
        let d = self.s.offset / (self.seg as f32 / 2.0);
        // Along the edge as far as the border vertex beside.
        let slide = |bv: &BevVert, e: usize, beside: usize| {
            let dir = normalize_v3(sub_v3(self.co(bv.v), self.other_co(bv.edges[e].e, bv.v))).0;
            let line_p = madd_v3_fl(co2, dir, d);
            isect_line_plane_v3(co2, line_p, bv.vmesh.bounds[beside].nv.co, dir).unwrap_or(line_p)
        };
        let co1 = slide(bv, emiter, bv.vmesh.bounds[v1].prev);
        bv.vmesh.bounds[v1].nv.co = co1;
        if let Some(e) = bv.vmesh.bounds[v3].elast {
            let co3 = slide(bv, e, bv.vmesh.bounds[v3].next);
            bv.vmesh.bounds[v3].nv.co = co3;
        }
    }

    /// `adjust_miter_inner_coords`: moves the ends of inner arcs apart, by `spread`.
    fn adjust_miter_inner_coords(&self, bv: &mut BevVert, emiter: Option<usize>) {
        let mut v = 0;
        loop {
            let bound = &bv.vmesh.bounds[v];
            if bound.is_arc_start {
                let v3 = bound.next;
                if let (Some(e), Some(e3)) = (bound.efirst, bv.vmesh.bounds[v3].elast)
                    && Some(e) != emiter
                {
                    let co = bound.nv.co;
                    let slide = |bv: &BevVert, e: usize| {
                        let dir = normalize_v3(sub_v3(self.other_co(bv.edges[e].e, bv.v), self.co(bv.v))).0;
                        madd_v3_fl(co, dir, self.s.spread)
                    };
                    let (co1, co3) = (slide(bv, e), slide(bv, e3));
                    bv.vmesh.bounds[v].nv.co = co1;
                    bv.vmesh.bounds[v3].nv.co = co3;
                }
                v = bv.vmesh.bounds[v3].next;
            } else {
                v = bound.next;
            }
            // An arc may go over the first one.
            if v == 0 {
                return;
            }
        }
    }

    /// `build_boundary`: works out the border; with `construct` it is made, otherwise its vertices are
    /// moved to where the widths, which changed, put them.
    pub fn build_boundary(&self, bv: &mut BevVert, construct: bool) {
        if bv.edgecount() <= 1 {
            return;
        }
        if self.s.affect == Affect::Vertices {
            self.build_boundary_vertex_only(bv, construct);
            return;
        }
        let Some(efirst) = bv.next_bev(None) else { return };
        if bv.selcount == 1 {
            self.build_boundary_terminal_edge(bv, efirst, construct);
            return;
        }
        let miter_outer = if bv.selcount >= 3 { self.s.miter_outer } else { Miter::Sharp };
        let miter_inner = self.s.miter_inner;
        let mut emiter = None;
        // A border vertex, or more with a miter, between each two bevelled edges.
        let mut e = efirst;
        loop {
            // Edges between them in the plane of their faces, and others.
            let (mut in_plane, mut not_in_plane) = (Vec::new(), Vec::new());
            let mut e2 = bv.edges[e].next;
            while !bv.edges[e2].is_bev {
                if self.eh_on_plane(&bv.edges[e2]) {
                    in_plane.push(e2);
                } else {
                    not_in_plane.push(e2);
                }
                e2 = bv.edges[e2].next;
            }
            let (mut eon, mut sinratio) = (None, None);
            let fnext = bv.edges[e].fnext;
            let between = if not_in_plane.is_empty() { &in_plane } else { &not_in_plane };
            let slide_on = match between.as_slice() {
                &[emid] if self.s.loop_slide => Some(emid).filter(|&emid| {
                    self.good_offset_on_edge_between(&bv.edges[e], &bv.edges[e2], &bv.edges[emid], bv.v)
                }),
                _ => None,
            };
            let co = if let Some(emid) = slide_on {
                let (co, ratio, ok) = self.offset_on_edge_between(&bv.edges[e], &bv.edges[e2], &bv.edges[emid], bv.v);
                if ok {
                    (eon, sinratio) = (Some(emid), ratio);
                }
                co
            } else if not_in_plane.is_empty() {
                self.offset_meet(bv, e, e2, fnext, false, None)
            } else {
                self.offset_meet(bv, e, e2, FaceId::NONE, true, in_plane.last().copied())
            };

            let ang_kind = self.edges_angle_kind(&bv.edges[e], &bv.edges[e2], bv.v);
            let is_outer = miter_outer != Miter::Sharp && emiter.is_none() && ang_kind == AngleKind::Larger;
            let is_miter = is_outer || (miter_inner != Miter::Sharp && ang_kind == AngleKind::Smaller);
            let is_patch = is_outer && miter_outer == Miter::Patch;
            if is_miter && ang_kind == AngleKind::Larger {
                emiter = Some(e);
            }
            if construct {
                let v1 = bv.vmesh.add_bound_vert(co);
                let bound = &mut bv.vmesh.bounds[v1];
                (bound.efirst, bound.elast, bound.ebev, bound.eon) = (Some(e), Some(e2), Some(e2), eon);
                if let Some(r) = sinratio {
                    bound.sinratio = r;
                }
                bv.edges[e].rightv = v1;
                bv.edges[e2].leftv = v1;
                let middle: Vec<usize> = {
                    let mut all = Vec::with_capacity(in_plane.len() + not_in_plane.len());
                    let mut i = bv.edges[e].next;
                    while i != e2 {
                        all.push(i);
                        i = bv.edges[i].next;
                    }
                    all
                };
                for &i in &middle {
                    (bv.edges[i].leftv, bv.edges[i].rightv) = (v1, v1);
                }
                if is_miter {
                    self.build_miter(bv, (e, e2), v1, &middle, is_patch);
                }
            } else {
                let mut v = bv.edges[e].rightv;
                bv.vmesh.bounds[v].nv.co = co;
                let more = if is_patch { 2 } else { usize::from(is_miter) };
                for _ in 0..more {
                    v = bv.vmesh.bounds[v].next;
                    bv.vmesh.bounds[v].nv.co = co;
                }
            }
            e = e2;
            if e == efirst {
                break;
            }
        }
        if miter_inner != Miter::Sharp {
            self.adjust_miter_inner_coords(bv, emiter);
        }
        if let Some(emiter) = emiter {
            self.adjust_miter_coords(bv, emiter);
        }
        if construct {
            self.set_bound_vert_seams(bv);
            bv.vmesh.kind = if bv.vmesh.count() == 2 {
                MeshKind::None
            } else if bv.edges[efirst].seg == 1 {
                MeshKind::Poly
            } else if self.s.vmesh_method == VMeshMethod::Cutoff {
                MeshKind::Cutoff
            } else {
                MeshKind::Adj
            };
        }
    }

    /// The other border vertices of a miter after the first, `v1`; `middle` are the edges between the two
    /// bevelled ones.
    fn build_miter(&self, bv: &mut BevVert, (e, e2): (usize, usize), v1: usize, middle: &[usize], is_patch: bool) {
        let co = bv.vmesh.bounds[v1].nv.co;
        bv.vmesh.bounds[v1].ebev = None;
        let v2 = is_patch.then(|| bv.vmesh.add_bound_vert(co));
        let v3 = bv.vmesh.add_bound_vert(co);
        let bound = &mut bv.vmesh.bounds[v3];
        (bound.ebev, bound.efirst, bound.elast) = (Some(e2), Some(e2), Some(e2));
        bv.edges[e2].leftv = v3;
        if let Some(v2) = v2 {
            // The edges between go to the one in the middle.
            let first = &mut bv.vmesh.bounds[v1];
            let (eon, sinratio) = (first.eon.take(), first.sinratio);
            first.is_patch_start = true;
            first.sinratio = 1.0;
            first.elast = Some(e);
            let second = &mut bv.vmesh.bounds[v2];
            (second.eon, second.sinratio, second.ebev) = (eon, sinratio, None);
            (second.efirst, second.elast) = (middle.first().copied(), middle.last().copied());
            for &i in middle {
                (bv.edges[i].leftv, bv.edges[i].rightv) = (v2, v2);
            }
        } else {
            // Half of them go to one end of the arc, half to the other; one in the middle to the middle.
            let first = &mut bv.vmesh.bounds[v1];
            first.is_arc_start = true;
            first.profile.middle = co;
            first.elast = middle.last().copied().or(first.efirst);
            for (i, &edge) in middle.iter().enumerate() {
                bv.edges[edge].profile_index = if i < middle.len() / 2 {
                    0
                } else if middle.len() % 2 == 1 && i == middle.len() / 2 {
                    self.seg / 2
                } else {
                    self.seg
                };
            }
        }
    }

    fn bound(&mut self, (b, i): BoundRef) -> &mut BoundVert {
        &mut self.verts[b].vmesh.bounds[i]
    }

    /// `adjust_the_cycle_or_chain`: finds widths for edges whose border vertices slide on others, so that
    /// each gets the same on both sides of every vertex, as near to what was asked for as that goes.
    fn adjust_the_cycle_or_chain(&mut self, vstart: BoundRef, is_cycle: bool) {
        let mut chain = Vec::new();
        let mut at = Some(vstart);
        while let Some(v) = at {
            chain.push(v);
            at = self.bound(v).adjchain.filter(|&v| v != vstart);
        }
        let np = chain.len();
        let sinratio: Vec<f64> = chain.iter().map(|&v| f64::from(self.bound(v).sinratio)).collect();
        // The edges on the right and on the left of each.
        let edges: Vec<(usize, usize)> =
            chain.iter().map(|&v| (self.bound(v).efirst.unwrap_or(0), self.bound(v).elast.unwrap_or(0))).collect();

        // Least squares: rows of one or two numbers, with what they should add up to.
        let mut normal = NormalEquations::new(np);
        let rows = if is_cycle { np } else { np - 1 };
        for (i, ((&(b, _), &(eright, _)), next)) in
            chain.iter().zip(&edges).zip((1..np).chain([0])).enumerate().take(rows)
        {
            let next_ratio = sinratio.get(next).copied().unwrap_or(1.0);
            let (Some(&(b_next, _)), Some(&(_, eleft_next))) = (chain.get(next), edges.get(next)) else { break };
            // The width on the right of this is that on the left of the next: its ratio times its own. The
            // last of a chain is its left width itself.
            let is_end = !is_cycle && next == np - 1;
            normal.add_row(&[(i, 1.0), (next, if is_end { -1.0 } else { -next_ratio })], 0.0);
            let spec_r = f64::from(self.verts[b].edges[eright].offset_r);
            normal.add_row(&[(i, MATCH_SPEC_WEIGHT)], MATCH_SPEC_WEIGHT * spec_r);
            let spec_l = f64::from(self.verts[b_next].edges[eleft_next].offset_l);
            normal.add_row(&[(next, MATCH_SPEC_WEIGHT * next_ratio)], MATCH_SPEC_WEIGHT * spec_l);
        }
        let solution = normal.solve();

        for (i, ((&(b, _), &(eright, eleft)), (&ratio, &val))) in
            chain.iter().zip(&edges).zip(sinratio.iter().zip(&solution)).enumerate()
        {
            let edges = &mut self.verts[b].edges;
            if is_cycle || i < np - 1 {
                edges[eright].offset_r = val as f32;
                if is_cycle || i > 0 {
                    edges[eleft].offset_l = (ratio * val) as f32;
                }
            } else {
                edges[eleft].offset_l = val as f32;
            }
        }
    }

    /// `adjust_offsets`: where border vertices slide on an edge, the widths of the edges depend on each
    /// other from vertex to vertex.
    pub fn adjust_offsets(&mut self, bmverts: &[VertId]) {
        for &bmv in bmverts {
            let Some(b) = self.find_bevvert(bmv).filter(|_| self.bm.verts[bmv].test(BM_ELEM_TAG)) else { continue };
            for anchor in 0..self.verts[b].vmesh.bounds.len() {
                let vanchor = (b, anchor);
                if self.bound(vanchor).visited || self.bound(vanchor).eon.is_none() {
                    continue;
                }
                // To the right as far as it goes, perhaps all the way round.
                let (mut v, mut chainstart, mut chainend) = (vanchor, vanchor, vanchor);
                let (mut is_cycle, mut chainlen) = (false, 1);
                while self.bound(v).eon.is_some() && !self.bound(v).visited && !is_cycle {
                    self.bound(v).visited = true;
                    let Some(efirst) = self.bound(v).efirst else { break };
                    let edge = self.verts[v.0].edges[efirst];
                    let Some((b_next, e_next)) = self.find_other_end_edge_half(&edge) else { break };
                    let vnext = (b_next, self.verts[b_next].edges[e_next].leftv);
                    self.bound(v).adjchain = Some(vnext);
                    chainend = vnext;
                    chainlen += 1;
                    if self.bound(vnext).visited {
                        if vnext != chainstart {
                            break;
                        }
                        self.adjust_the_cycle_or_chain(chainstart, true);
                        is_cycle = true;
                    }
                    v = vnext;
                }
                if is_cycle {
                    continue;
                }
                // Then to the left.
                self.bound(v).adjchain = None;
                v = chainstart;
                loop {
                    self.bound(v).visited = true;
                    let Some(elast) = self.bound(v).elast else { break };
                    let edge = self.verts[v.0].edges[elast];
                    let Some((b_next, e_next)) = self.find_other_end_edge_half(&edge) else { break };
                    let vnext = (b_next, self.verts[b_next].edges[e_next].rightv);
                    self.bound(vnext).adjchain = Some(v);
                    chainlen += 1;
                    chainstart = vnext;
                    v = vnext;
                    if self.bound(v).visited || self.bound(v).eon.is_none() {
                        break;
                    }
                }
                if chainlen >= 3 && self.bound(chainstart).eon.is_none() && self.bound(chainend).eon.is_none() {
                    self.adjust_the_cycle_or_chain(chainstart, false);
                }
            }
        }
        for &bmv in bmverts {
            if let Some(b) = self.find_bevvert(bmv).filter(|_| self.bm.verts[bmv].test(BM_ELEM_TAG)) {
                let mut bv = std::mem::take(&mut self.verts[b]);
                self.build_boundary(&mut bv, false);
                self.verts[b] = bv;
            }
        }
    }

    /// `pipe_test`: whether a corner is where a side edge meets one that goes straight on, with all faces
    /// along it: the border vertex before that one.
    pub fn pipe_test(&self, bv: &BevVert) -> Option<usize> {
        let count = bv.vmesh.count();
        if !(3..=4).contains(&count) || !(3..=4).contains(&bv.selcount) {
            return None;
        }
        let dir = |e: usize| sub_v3(self.co(bv.v), self.other_co(bv.edges[e].e, bv.v));
        let (v1, dir1) = (0..count).find_map(|v1| {
            let v2 = bv.vmesh.bounds[v1].next;
            let v3 = bv.vmesh.bounds[v2].next;
            let (e1, _, e3) = (bv.vmesh.bounds[v1].ebev?, bv.vmesh.bounds[v2].ebev?, bv.vmesh.bounds[v3].ebev?);
            let dir1 = normalize_v3(dir(e1)).0;
            let dir3 = normalize_v3(sub_v3(self.other_co(bv.edges[e3].e, bv.v), self.co(bv.v))).0;
            (angle_normalized_v3v3(dir1, dir3) < EPSILON_ANG).then_some((v1, dir1))
        })?;
        let is_along = |no| dot_v3(dir1, no).abs() <= EPSILON_BIG;
        bv.edges.iter().filter_map(|e| self.face_no(e.fnext)).all(is_along).then_some(v1)
    }
}

/// The normal equations of a least squares problem in which each row has at most two numbers, in places
/// next to each other or the first and the last (`EIG_linear_least_squares_solver_*`, for what bevel
/// asks of it).
struct NormalEquations {
    diag: Array<f64>,
    /// Between each and the next; the last with the first.
    off: Array<f64>,
    rhs: Array<f64>,
}

impl NormalEquations {
    fn new(n: usize) -> Self {
        Self { diag: Array::new(n), off: Array::new(n), rhs: Array::new(n) }
    }

    fn add_row(&mut self, row: &[(usize, f64)], b: f64) {
        let n = self.diag.len();
        if let &[(i, x), (j, y)] = row
            && i == j
        {
            return self.add_row(&[(i, x + y)], b);
        }
        for &(i, x) in row {
            self.diag[i] += x * x;
            self.rhs[i] += x * b;
        }
        if let &[(i, x), (j, y)] = row {
            let (low, high) = (i.min(j), i.max(j));
            // Two unknowns are next to each other either way: both go to the same place.
            let at = if high == low + 1 { low } else { n - 1 };
            self.off[at] += x * y;
        }
    }

    /// Solves them: they are symmetric and positive, so no order of elimination is better than another.
    fn solve(&self) -> Vec<f64> {
        let n = self.diag.len();
        let corner = if n > 2 { self.off[n - 1] } else { 0.0 };
        if corner == 0.0 {
            return self.solve_tridiagonal(&self.diag, &self.rhs);
        }
        // With the first and last connected: one more solution corrects for it (Sherman and Morrison).
        let gamma = -self.diag[0];
        let mut diag = self.diag.clone();
        diag[0] -= gamma;
        diag[n - 1] -= corner * corner / gamma;
        let mut u: Array<f64> = Array::new(n);
        (u[0], u[n - 1]) = (gamma, corner);
        let x: Array<f64> = self.solve_tridiagonal(&diag, &self.rhs).into();
        let z: Array<f64> = self.solve_tridiagonal(&diag, &u).into();
        let fact = (x[0] + corner * x[n - 1] / gamma) / (1.0 + z[0] + corner * z[n - 1] / gamma);
        x.iter().zip(z.iter()).map(|(x, z)| x - fact * z).collect()
    }

    fn solve_tridiagonal(&self, diag: &Array<f64>, rhs: &Array<f64>) -> Vec<f64> {
        let n = diag.len();
        let (mut d, mut x) = (diag.clone(), rhs.clone());
        for i in 1..n {
            let w = self.off[i - 1] / d[i - 1];
            d[i] -= w * self.off[i - 1];
            x[i] -= w * x[i - 1];
        }
        for i in (0..n).rev() {
            let above = if i + 1 < n { self.off[i] * x[i + 1] } else { 0.0 };
            x[i] = (x[i] - above) / d[i];
        }
        x.into_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::NormalEquations;

    /// The gradient of the squares is zero at the solution, in chains and cycles of any length.
    #[test]
    fn least_squares() {
        for (n, cycle) in [(2, false), (3, false), (9, false), (1, true), (2, true), (3, true), (7, true)] {
            let mut eq = NormalEquations::new(n);
            let mut rows = Vec::new();
            for i in 0..if cycle { n } else { n - 1 } {
                let next = (i + 1) % n;
                let ratio = 0.8 + 0.1 * i as f64;
                rows.push((vec![(i, 1.0), (next, -ratio)], 0.0));
                rows.push((vec![(i, 0.2)], 0.2 * (1.0 + i as f64)));
                rows.push((vec![(next, 0.2 * ratio)], 0.3));
            }
            for (row, b) in &rows {
                eq.add_row(row, *b);
            }
            let x = eq.solve();
            let mut gradient = vec![0.0; n];
            for (row, b) in &rows {
                let r: f64 = row.iter().map(|&(i, a)| a * x[i]).sum::<f64>() - b;
                row.iter().for_each(|&(i, a)| gradient[i] += a * r);
            }
            assert!(gradient.iter().all(|g| g.abs() < 1e-10), "{n} {cycle} {gradient:?}");
        }
    }
}
