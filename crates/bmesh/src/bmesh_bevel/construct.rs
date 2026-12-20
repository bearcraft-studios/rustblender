// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/tools/bmesh_bevel.cc (v5.3.1): finding out about the vertices to
// bevel, and how wide they can be.

//! The edges around each bevelled vertex, in order, with their widths.

use crate::array::Array;
use crate::bmesh_bevel::types::{
    Affect, BevVert, Bevel, EPSILON, EdgeHalf, OffsetType, VMesh, edges_face_connected_at_vert,
};
use crate::bmesh_class::{BM_ELEM_TAG, EdgeId, ElemId, FaceId, VertId};
use blenlib::math_base::safe_divide;
use blenlib::math_vector::{add_v3, angle_normalized_v3v3, angle_v3v3, angle_v3v3v3, len_v3v3, normalize_v3, sub_v3};
use rustc_hash::FxHashSet;

const PI: f32 = std::f32::consts::PI;

/// The edges around a vertex while their order is being found; those that have a place are tagged
/// (`BM_BEVEL_EDGE_TAG_ENABLE`).
struct EdgeOrder {
    v: VertId,
    edges: Array<EdgeId>,
    tagged: FxHashSet<EdgeId>,
}

impl Bevel<'_> {
    /// `edge_face_angle`.
    fn edge_face_angle(&self, e: &EdgeHalf) -> f32 {
        match (self.face_no(e.fprev), self.face_no(e.fnext)) {
            (Some(a), Some(b)) => PI - angle_normalized_v3v3(a, b),
            _ => 0.0,
        }
    }

    /// `bevel_edge_order_extend`: goes on from edge to edge through their faces as far as possible. The
    /// place of the last one.
    fn edge_order_extend(&self, o: &mut EdgeOrder, i: usize) -> usize {
        let loops = self.bm.loops_of_edge(o.edges[i]).map(|l| self.bm.loops[l]);
        let next = loops.map(|l| self.bm.loops[if l.v == o.v { l.prev } else { l.next }].e);
        let sucs: Vec<EdgeId> = next.filter(|e| !o.tagged.contains(e)).collect();
        let mut best = i;
        let mut save_path: Vec<EdgeId> = Vec::new();
        for e in sucs {
            if i + 1 >= o.edges.len() {
                break;
            }
            o.edges[i + 1] = e;
            o.tagged.insert(e);
            let tried = self.edge_order_extend(o, i + 1);
            if tried > best || (tried == best && edges_face_connected_at_vert(self.bm, o.edges[tried], o.edges[0])) {
                best = tried;
                save_path = o.edges.as_slice().get(i + 1..=best).unwrap_or(&[]).to_vec();
            }
            for k in i + 1..=tried {
                o.tagged.remove(&o.edges[k]);
                o.edges[k] = EdgeId::NONE;
            }
        }
        for (k, e) in (i + 1..).zip(save_path) {
            o.edges[k] = e;
            o.tagged.insert(e);
        }
        best
    }

    /// `fast_bevel_edge_order`: for vertices where every edge has just one that comes next.
    fn fast_edge_order(&self, o: &mut EdgeOrder) -> bool {
        let mut e = o.edges[0];
        if self.bm.edges[e].l.is_none() {
            return false;
        }
        for i in 1..o.edges.len() {
            let (mut shared, mut first) = (0, None);
            for e2 in self.bm.edges_of_vert(o.v).filter(|e2| !o.tagged.contains(e2)) {
                for f in self.bm.faces_of_edge(e2) {
                    if self.bm.face_edge_share_loop(f, e).is_some() {
                        shared += 1;
                        first = first.or(Some(e2));
                    }
                }
                if shared >= 3 {
                    break;
                }
            }
            match first.filter(|_| shared == 1 || (i == 1 && shared == 2)) {
                Some(next) => {
                    e = next;
                    o.edges[i] = e;
                    o.tagged.insert(e);
                }
                None => {
                    for k in 1..i {
                        o.tagged.remove(&o.edges[k]);
                        o.edges[k] = EdgeId::NONE;
                    }
                    return false;
                }
            }
        }
        true
    }

    /// `find_bevel_edge_order`: the edges around a vertex in the order its faces connect them.
    fn find_edge_order(&self, o: &mut EdgeOrder, first: EdgeId) {
        let (mut first, mut i) = (first, 0);
        loop {
            o.edges[i] = first;
            o.tagged.insert(first);
            if i == 0 && self.fast_edge_order(o) {
                return;
            }
            i = self.edge_order_extend(o, i) + 1;
            if i >= o.edges.len() {
                return;
            }
            // Not connected to those: another part, from an open edge if it has one.
            let rest: Vec<EdgeId> = self.bm.edges_of_vert(o.v).filter(|e| !o.tagged.contains(e)).collect();
            let open = rest.iter().find(|&&e| self.bm.edge_face_count(e) == 1);
            let Some(&next) = open.or(rest.first()) else { return };
            first = next;
        }
    }

    /// `bev_ccw_test`: 1 when a face goes round from one edge to the other.
    fn ccw_test(&self, a: EdgeId, b: EdgeId, f: FaceId) -> i32 {
        let Some(f) = f.opt() else { return 0 };
        match (self.bm.face_edge_share_loop(f, a), self.bm.face_edge_share_loop(f, b)) {
            (Some(la), Some(lb)) => {
                if self.bm.loops[lb].next == la {
                    1
                } else {
                    -1
                }
            }
            _ => 0,
        }
    }

    /// `bevel_vert_construct`: gathers what is needed of a vertex; `None` when nothing is bevelled there.
    pub fn vert_construct(&mut self, v: VertId) -> Option<BevVert> {
        let is_verts = self.s.affect == Affect::Vertices;
        let (mut nsel, mut tot_edges) = (0, 0);
        let (mut first, mut tagged, mut wire_edges) = (None, FxHashSet::default(), Vec::new());
        for e in self.bm.edges_of_vert(v) {
            let face_count = self.bm.edge_face_count(e);
            if self.bm.edges[e].test(BM_ELEM_TAG) && !is_verts {
                nsel += 1;
                first = first.or(Some(e));
            }
            if face_count == 1 {
                // Good to start from.
                first = Some(e);
            }
            if face_count > 0 || is_verts {
                tot_edges += 1;
            }
            if self.bm.edge_is_wire(e) {
                wire_edges.push(e);
                if !is_verts {
                    tagged.insert(e);
                }
            }
        }
        if (nsel == 0 && !is_verts) || (tot_edges < 2 && is_verts) {
            self.bm.verts[v].disable(BM_ELEM_TAG);
            return None;
        }
        let mut order = EdgeOrder { v, edges: Array::new(tot_edges), tagged };
        self.find_edge_order(&mut order, first.unwrap_or(self.bm.verts[v].e));
        let mut edges: Array<EdgeHalf> = order.edges.iter().map(|&e| EdgeHalf { e, ..EdgeHalf::default() }).collect();
        // The face between each two.
        for i in 0..tot_edges {
            let next = (i + 1) % tot_edges;
            if edges[i].fnext.is_some() || edges[next].fprev.is_some() {
                continue;
            }
            let e2 = edges[next].e;
            let mut best = FaceId::NONE;
            for l in self.bm.loops_of_edge(edges[i].e).map(|l| self.bm.loops[l]) {
                let is_beside = self.bm.loops[l.prev].e == e2 || self.bm.loops[l.next].e == e2;
                if is_beside && (best.is_none() || l.v == v) {
                    best = l.f;
                }
            }
            edges[i].fnext = best;
            edges[next].fprev = best;
        }
        // Counterclockwise as most faces see it.
        if tot_edges > 1 {
            let test = |i: usize| self.ccw_test(edges[i].e, edges[(i + 1) % tot_edges].e, edges[i].fnext);
            if (0..tot_edges).map(test).sum::<i32>() < 0 {
                edges.reverse();
                for e in edges.iter_mut() {
                    std::mem::swap(&mut e.fprev, &mut e.fnext);
                }
            }
        }

        let mut offset = self.s.offset;
        let mut vert_axis = [0.0; 3];
        if is_verts {
            if let Some((layer, group)) = self.s.vertex_group {
                offset *= self.bm.defvert_find_weight(layer, v, group);
            } else if self.s.use_weights {
                offset *= self.s.bweight_vert.map_or(0.0, |layer| self.bm.vdata.get_float(layer, v.slot()));
            }
            if matches!(self.s.offset_type, OffsetType::Width | OffsetType::Depth) {
                for e in edges.iter() {
                    vert_axis = add_v3(vert_axis, normalize_v3(sub_v3(self.co(v), self.other_co(e.e, v))).0);
                }
            }
        }
        for i in 0..tot_edges {
            let (next, prev) = ((i + 1) % tot_edges, (i + tot_edges - 1) % tot_edges);
            let mut e = edges[i];
            (e.next, e.prev) = (next, prev);
            e.is_rev = self.bm.edges[e.e].v2 == v;
            e.is_bev = self.bm.edges[e.e].test(BM_ELEM_TAG) && !is_verts;
            e.seg = if e.is_bev { self.seg } else { 0 };
            // Width and depth are measured across the new face.
            let across = |z: f32| if z < EPSILON { 0.01 * self.s.offset } else { self.s.offset / z };
            if e.is_bev {
                let length = |i: usize| self.bm.edge_calc_length(edges[i].e) * self.s.offset / 100.0;
                let half = || self.edge_face_angle(&e) / 2.0;
                (e.offset_l_spec, e.offset_r_spec) = match self.s.offset_type {
                    OffsetType::Offset | OffsetType::Absolute => (self.s.offset, self.s.offset),
                    OffsetType::Width => {
                        let d = across((2.0 * half().sin()).abs());
                        (d, d)
                    }
                    OffsetType::Depth => {
                        let d = across(half().cos().abs());
                        (d, d)
                    }
                    OffsetType::Percent => (length(prev), length(next)),
                };
                if self.s.use_weights {
                    let weight = self.edge_weight(e.e);
                    e.offset_l_spec *= weight;
                    e.offset_r_spec *= weight;
                }
            } else if is_verts {
                let angle = || angle_v3v3(vert_axis, sub_v3(self.co(v), self.other_co(e.e, v)));
                let d = match self.s.offset_type {
                    OffsetType::Offset | OffsetType::Absolute => offset,
                    OffsetType::Width => across((2.0 * angle().sin()).abs()),
                    OffsetType::Depth => across(angle().cos().abs()),
                    OffsetType::Percent => self.bm.edge_calc_length(e.e) * offset / 100.0,
                };
                (e.offset_l_spec, e.offset_r_spec) = (d, d);
            }
            (e.offset_l, e.offset_r) = (e.offset_l_spec, e.offset_r_spec);
            e.is_seam = e.fprev.is_none() || e.fnext.is_none() || !self.contig_ldata_across(e.e, e.fprev, e.fnext);
            edges[i] = e;
        }
        Some(BevVert { v, selcount: nsel, edges, wire_edges, vmesh: VMesh::default(), ..BevVert::default() })
    }

    /// `geometry_collide_offset`: the width at which the faces on one side of an edge have no room left.
    fn geometry_collide_offset(&self, bv: &BevVert, i: usize) -> f32 {
        let no_collide = (f64::from(self.s.offset) + 1e6) as f32;
        if self.s.offset == 0.0 {
            return no_collide;
        }
        // From edge a over this one, b, to c.
        let eb = bv.edges[i];
        let ea = bv.edges[eb.next];
        let (ka, mut kb) = (ea.offset_r_spec, eb.offset_l_spec);
        let ends = |e: &EdgeHalf| {
            let [v1, v2] = self.bm.verts_of_edge(e.e);
            if e.is_rev { (v2, v1) } else { (v1, v2) }
        };
        let (vb, mut vc) = ends(&eb);
        let va = ends(&ea).1;
        let other = self.find_other_end_edge_half(&eb);
        let before_other = other.map(|(b, e)| {
            let edges = &self.verts[b].edges;
            (self.verts[b].v, edges[edges[e].prev])
        });
        if self.is_along_edges() {
            return if ea.is_bev && before_other.is_some_and(|o| o.1.is_bev) {
                if self.s.offset_type == OffsetType::Percent {
                    return 50.0;
                }
                let blen = self.bm.edge_calc_length(eb.e);
                // As the original: the whole length while the width is below half of it.
                if self.s.offset > blen / 2.0 { blen / 2.0 } else { blen }
            } else {
                no_collide
            };
        }
        let (kc, vd, ec);
        if let Some((v, e)) = before_other {
            vc = v;
            (kc, vd, ec) = (e.offset_l_spec, ends(&e).1, Some(e.e));
        } else {
            (kc, ec) = (0.0, None);
            let Some(lb) = eb.fnext.opt().and_then(|f| self.bm.face_edge_share_loop(f, eb.e)) else {
                return no_collide;
            };
            let l = self.bm.loops[lb];
            let l_next = self.bm.loops[l.next];
            vd = if l_next.v == vc {
                self.bm.loops[l_next.next].v
            } else if l.v == vc {
                self.bm.loops[l.prev].v
            } else {
                return no_collide;
            };
        }
        if ea.e == eb.e || ec == Some(eb.e) {
            return no_collide;
        }
        let [a, b, c, d] = [va, vb, vc, vd].map(|v| self.co(v));
        let (th1, th2) = (angle_v3v3v3(a, b, c), angle_v3v3v3(b, c, d));
        // First: the widths of a and c meet on b.
        let mut limit = no_collide;
        let projected = safe_divide(ka + th1.cos() * kb, th1.sin()) + safe_divide(kc + th2.cos() * kb, th2.sin());
        if projected > EPSILON {
            let projected = self.s.offset * (len_v3v3(b, c) / projected);
            if projected > EPSILON {
                limit = projected;
            }
        }
        // Second: b slides along an edge without a width of its own, as far as that and those in line
        // with it go.
        if kb > f32::EPSILON && (ka == 0.0 || kc == 0.0) {
            kb = self.s.offset / kb;
            let Some(f) = eb.fnext.opt() else { return limit };
            let steps = self.bm.faces[f].len;
            let slide = |mut l: crate::bmesh_class::LoopId, th: f32, forward: bool| {
                let (mut side, mut exterior) = (0.0, PI - th);
                for _ in 0..steps {
                    side += self.bm.edge_calc_length(self.bm.loops[l].e) * exterior.sin();
                    if exterior >= 0.0001 {
                        break;
                    }
                    let this = self.bm.loops[l];
                    l = if forward { this.next } else { this.prev };
                    let this = self.bm.loops[l];
                    let next = self.bm.loops[this.next];
                    let corners = if forward {
                        [self.bm.loops[this.prev].v, this.v, next.v]
                    } else {
                        [this.v, next.v, self.bm.loops[next.next].v]
                    };
                    let [a, b, c] = corners.map(|v| self.co(v));
                    exterior += PI - angle_v3v3v3(a, b, c);
                }
                side
            };
            if ka == 0.0
                && let Some(la) = self.bm.face_edge_share_loop(f, ea.e)
            {
                limit = limit.min(slide(la, th1, false) * kb);
            }
            if kc == 0.0
                && let Some(lb) = self.bm.face_edge_share_loop(f, eb.e)
            {
                limit = limit.min(slide(self.bm.loops[lb].next, th2, true) * kb);
            }
        }
        limit
    }

    /// `vertex_collide_offset`: the width at which the two ends of an edge meet.
    fn vertex_collide_offset(&self, ea: &EdgeHalf) -> f32 {
        let no_collide = (f64::from(self.s.offset) + 1e6) as f32;
        if self.s.offset == 0.0 {
            return no_collide;
        }
        let ka = ea.offset_l_spec / self.s.offset;
        let eb = self.find_other_end_edge_half(ea).map(|(b, e)| self.verts[b].edges[e]);
        let kab = ka + eb.map_or(0.0, |e| e.offset_l_spec / self.s.offset);
        if kab <= 0.0 { no_collide } else { self.bm.edge_calc_length(ea.e) / kab }
    }

    /// `bevel_limit_offset`: makes the width small enough that nothing overlaps.
    pub fn limit_offset(&mut self) {
        let mut limited = self.s.offset;
        for bv in self.verts.iter() {
            for i in 0..bv.edges.len() {
                let collision = if self.s.affect == Affect::Vertices {
                    self.vertex_collide_offset(&bv.edges[i])
                } else {
                    self.geometry_collide_offset(bv, i)
                };
                limited = collision.min(limited);
            }
        }
        if limited < self.s.offset {
            let factor = limited / self.s.offset;
            for e in self.verts.iter_mut().flat_map(|bv| bv.edges.iter_mut()) {
                for d in [&mut e.offset_l_spec, &mut e.offset_r_spec, &mut e.offset_l, &mut e.offset_r] {
                    *d *= factor;
                }
            }
            self.s.offset = limited;
        }
    }
}
