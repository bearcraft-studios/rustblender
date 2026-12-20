// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/tools/bmesh_bevel.cc (v5.3.1): where the edges beside a bevelled one
// meet.

//! Where the new vertices around a bevelled one go.

use crate::bmesh_bevel::types::{
    BevVert, Bevel, EPSILON_ANG, EPSILON_BIG, EPSILON_D, EdgeHalf, OffsetType, SMALL_ANG, nearly_parallel_normalized,
};
use crate::bmesh_class::{EdgeId, FaceId, VertId};
use crate::math_extra::Float3;
use blenlib::math_geom::{closest_to_plane_normalized_v3, isect_line_line_v3, plane_from_point_normal_v3};
use blenlib::math_vector::{
    add_v3, angle_normalized_v3v3, angle_v3v3, cross_v3, dot_v3, interp_v3, madd_v3_fl, mid, mul_v3_fl, negate_v3,
    normalize_v3, sub_v3,
};

const PI: f32 = std::f32::consts::PI;
/// `BEVEL_GOOD_ANGLE`.
const GOOD_ANGLE: f32 = 0.1;

/// `AngleKind`: how the angle between two edges compares with a straight line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AngleKind {
    Smaller,
    Straight,
    Larger,
}

impl Bevel<'_> {
    /// `slide_dist`: a place on an edge some way from a vertex, but not at the other end.
    pub fn slide_dist(&self, e: EdgeId, v: VertId, mut d: f32) -> Float3 {
        let (dir, len) = normalize_v3(sub_v3(self.co(v), self.other_co(e, v)));
        if d > len {
            d = len - (50.0 * EPSILON_D) as f32;
        }
        madd_v3_fl(self.co(v), dir, -d)
    }

    /// `is_outside_edge`: the nearer end, if a place is beyond the ends of an edge.
    fn is_outside_edge(&self, e: EdgeId, co: Float3) -> Option<VertId> {
        let [v1, v2] = self.bm.verts_of_edge(e);
        let l1 = self.co(v1);
        let (u, lenu) = normalize_v3(sub_v3(self.co(v2), l1));
        let lambda = dot_v3(u, sub_v3(co, l1));
        if lambda <= -EPSILON_BIG * lenu {
            Some(v1)
        } else if lambda >= (1.0 + EPSILON_BIG) * lenu {
            Some(v2)
        } else {
            None
        }
    }

    /// `edges_angle_kind`: of the angle from one edge to the next, round the vertex.
    pub fn edges_angle_kind(&self, e1: &EdgeHalf, e2: &EdgeHalf, v: VertId) -> AngleKind {
        let dir = |e: &EdgeHalf| normalize_v3(sub_v3(self.co(v), self.other_co(e.e, v))).0;
        let (dir1, dir2) = (dir(e1), dir(e2));
        if nearly_parallel_normalized(dir1, dir2) {
            return AngleKind::Straight;
        }
        let cross = normalize_v3(cross_v3(dir1, dir2)).0;
        let no = self.face_no(e1.fnext).or_else(|| self.face_no(e2.fprev)).unwrap_or(self.bm.verts[v].no);
        if dot_v3(cross, no) < 0.0 { AngleKind::Larger } else { AngleKind::Smaller }
    }

    /// `point_between_edges`: whether a place is within the corner of a face between two edges.
    fn point_between_edges(&self, co: Float3, v: VertId, f: FaceId, e1: &EdgeHalf, e2: &EdgeHalf) -> bool {
        let dir = |co: Float3| normalize_v3(sub_v3(self.co(v), co)).0;
        let (dir1, dir2, dirco) = (dir(self.other_co(e1.e, v)), dir(self.other_co(e2.e, v)), dir(co));
        let angle = |to: Float3| {
            let ang = angle_normalized_v3v3(dir1, to);
            if dot_v3(cross_v3(dir1, to), self.bm.faces[f].no) < 0.0 {
                (std::f64::consts::PI * 2.0) as f32 - ang
            } else {
                ang
            }
        };
        angle(dir2) - angle(dirco) > -EPSILON_ANG
    }

    /// `edge_edge_angle_less_than_180`: the corner of a face between two edges bends outwards.
    fn edge_edge_angle_less_than_180(&self, e1: EdgeId, e2: EdgeId, f: FaceId) -> bool {
        let Some(v) = self.bm.edge_share_vert(e1, e2) else { return false };
        let dir = |e: EdgeId| sub_v3(self.other_co(e, v), self.co(v));
        dot_v3(cross_v3(dir(e1), dir(e2)), self.bm.faces[f].no) > 0.0
    }

    /// `offset_meet_lines_percent_or_absolute`: the lines beside two edges, when the width is measured
    /// along the edges next to them.
    fn offset_meet_lines_along_edges(&self, e1: &EdgeHalf, e2: &EdgeHalf, v: VertId) -> [Float3; 4] {
        let (v1, v2) = (self.bm.edges[e1.e].other_vert(v), self.bm.edges[e2.e].other_vert(v));
        let along = || {
            let (f1, f2) = (e1.fnext.opt()?, e2.fprev.opt()?);
            let corner = |f: FaceId, v: VertId| self.bm.face_vert_share_loop(f, v).map(|l| self.bm.loops[l]);
            let e0 = corner(f1, v1)?.e;
            let e3 = self.bm.loops[corner(f2, v2)?.prev].e;
            let e4 = self.bm.loops[corner(f1, v)?.prev].e;
            let e5 = corner(f2, v)?.e;
            // As in the original, the last is tested against the first face.
            let ok = self.edge_edge_angle_less_than_180(e0, e1.e, f1)
                && self.edge_edge_angle_less_than_180(e1.e, e4, f1)
                && self.edge_edge_angle_less_than_180(e2.e, e3, f2)
                && self.edge_edge_angle_less_than_180(e5, e2.e, f1);
            if !ok {
                return None;
            }
            let d = |e: EdgeId| {
                if self.s.offset_type == OffsetType::Absolute {
                    self.s.offset
                } else {
                    self.s.offset * self.bm.edge_calc_length(e) / 100.0
                }
            };
            let weight = |e: &EdgeHalf| if self.s.use_weights { self.edge_weight(e.e) } else { 1.0 };
            let (w1, w2) = (weight(e1), weight(e2));
            Some([
                self.slide_dist(e4, v, d(e4) * w1),
                self.slide_dist(e0, v1, d(e0) * w1),
                self.slide_dist(e5, v, d(e5) * w2),
                self.slide_dist(e3, v2, d(e3) * w2),
            ])
        };
        along().unwrap_or_else(|| [v, v1, v, v2].map(|v| self.co(v)))
    }

    /// `offset_meet`: where the lines beside two edges meet, which are next to each other at the vertex
    /// or have others between them (`edges_between`). `f` is the face between them if there is one.
    pub fn offset_meet(
        &self,
        bv: &BevVert,
        i1: usize,
        i2: usize,
        f: FaceId,
        edges_between: bool,
        e_in_plane: Option<usize>,
    ) -> Float3 {
        let v = bv.v;
        let v_co = self.co(v);
        let (e1, e2) = (&bv.edges[i1], &bv.edges[i2]);
        let mut dir1 = sub_v3(v_co, self.other_co(e1.e, v));
        let dir2 = sub_v3(self.other_co(e2.e, v), v_co);
        let no_or_v = |f: FaceId| self.face_no(f).unwrap_or(self.bm.verts[v].no);
        let ang = angle_v3v3(dir1, dir2);
        if ang < EPSILON_ANG {
            // Parallel, towards each other: straight across.
            let norm_v = self.face_no(f).unwrap_or_else(|| {
                let (mut sum, mut count, mut i) = ([0.0; 3], 0, i1);
                while i != i2 {
                    if let Some(no) = self.face_no(bv.edges[i].fnext) {
                        sum = add_v3(sum, no);
                        count += 1;
                    }
                    i = bv.edges[i].next;
                }
                if count == 0 { self.bm.verts[v].no } else { mul_v3_fl(sum, 1.0 / count as f32) }
            });
            dir1 = add_v3(dir1, dir2);
            let norm_perp = normalize_v3(cross_v3(dir1, norm_v)).0;
            return madd_v3_fl(v_co, norm_perp, e1.offset_r.max(e2.offset_l) / (ang / 2.0).cos());
        }
        if (ang - PI).abs() < EPSILON_ANG {
            // On top of each other.
            return self.slide_dist(e2.e, v, e1.offset_r.max(e2.offset_l));
        }

        // The normals of the planes the offsets are in.
        let facing = |no: Float3, to: Float3| {
            let no = normalize_v3(no).0;
            if dot_v3(no, to) < 0.0 { negate_v3(no) } else { no }
        };
        let (norm_v1, norm_v2) = match self.face_no(f) {
            Some(no) if ang < SMALL_ANG => (no, no),
            _ if !edges_between => {
                let no = facing(cross_v3(dir2, dir1), no_or_v(f));
                (no, no)
            }
            _ => {
                let dir1n = sub_v3(self.other_co(bv.edges[e1.next].e, v), v_co);
                let dir2p = sub_v3(v_co, self.other_co(bv.edges[e2.prev].e, v));
                (facing(cross_v3(dir1n, dir1), no_or_v(e1.fnext)), facing(cross_v3(dir2, dir2p), no_or_v(e2.fprev)))
            }
        };
        let norm_perp1 = normalize_v3(cross_v3(dir1, norm_v1)).0;
        let norm_perp2 = normalize_v3(cross_v3(dir2, norm_v2)).0;
        let [off1a, off1b, off2a, off2b] = if self.is_along_edges() {
            self.offset_meet_lines_along_edges(e1, e2, v)
        } else {
            let off1a = madd_v3_fl(v_co, norm_perp1, e1.offset_r);
            let off2a = madd_v3_fl(v_co, norm_perp2, e2.offset_l);
            [off1a, add_v3(off1a, dir1), off2a, add_v3(off2a, dir2)]
        };
        let Some((mut meetco, isect2)) = isect_line_line_v3(off1a, off1b, off2a, off2b) else { return off1a };
        // A line that is an edge doesn't go on beyond its ends.
        if e1.offset_r == 0.0
            && let Some(v) = self.is_outside_edge(e1.e, meetco)
        {
            meetco = self.co(v);
        }
        if e2.offset_l == 0.0
            && let Some(v) = self.is_outside_edge(e2.e, meetco)
        {
            meetco = self.co(v);
        }
        if edges_between && e1.offset_r > 0.0 && e2.offset_l > 0.0 {
            // Lines that pass each other: in the middle, then on one of the faces between.
            meetco = mid(meetco, isect2);
            let mut i = i1;
            while i != i2 {
                let e = &bv.edges[i];
                i = e.next;
                let Some(fnext) = e.fnext.opt() else { continue };
                let no = self.bm.faces[fnext].no;
                let dropco = closest_to_plane_normalized_v3(plane_from_point_normal_v3(v_co, no), meetco);
                if let Some(no_in_plane) = e_in_plane.and_then(|i| self.face_no(bv.edges[i].fnext)) {
                    // The face with that edge doesn't count.
                    let ang = angle_v3v3(no, no_in_plane);
                    if ang.abs() < SMALL_ANG || (ang - PI).abs() < SMALL_ANG {
                        continue;
                    }
                }
                if self.point_between_edges(dropco, v, fnext, e, &bv.edges[e.next]) {
                    return dropco;
                }
            }
        }
        meetco
    }

    /// `offset_meet_edge`: where the line beside one of two edges meets the other, of which one has no
    /// width. `None` when they are nearly parallel or bend inwards; and the angle between them.
    pub fn offset_meet_edge(&self, e1: &EdgeHalf, e2: &EdgeHalf, v: VertId) -> (Option<Float3>, f32) {
        let dir = |e: &EdgeHalf| normalize_v3(sub_v3(self.other_co(e.e, v), self.co(v))).0;
        let (dir1, dir2) = (dir(e1), dir(e2));
        let ang = angle_normalized_v3v3(dir1, dir2);
        if ang.abs() < GOOD_ANGLE {
            return (None, 0.0);
        }
        if dot_v3(cross_v3(dir1, dir2), self.bm.verts[v].no) < 0.0 {
            return (None, 2.0 * PI - ang);
        }
        if (ang - PI).abs() < GOOD_ANGLE {
            return (None, ang);
        }
        let sinang = ang.sin();
        let co = if e1.offset_r == 0.0 {
            madd_v3_fl(self.co(v), dir1, e2.offset_l / sinang)
        } else {
            madd_v3_fl(self.co(v), dir2, e1.offset_r / sinang)
        };
        (Some(co), ang)
    }

    /// `good_offset_on_edge_between`: both lines meet an edge between two others well.
    pub fn good_offset_on_edge_between(&self, e1: &EdgeHalf, e2: &EdgeHalf, emid: &EdgeHalf, v: VertId) -> bool {
        self.offset_meet_edge(e1, emid, v).0.is_some() && self.offset_meet_edge(emid, e2, v).0.is_some()
    }

    /// `offset_on_edge_between`: a place on an edge between two bevelled ones, where the lines beside them
    /// meet it. The ratio of the sines of the angles on both sides, if it could be worked out; and whether
    /// the place is good for both.
    pub fn offset_on_edge_between(
        &self,
        e1: &EdgeHalf,
        e2: &EdgeHalf,
        emid: &EdgeHalf,
        v: VertId,
    ) -> (Float3, Option<f32>, bool) {
        let (meet1, ang1) = self.offset_meet_edge(e1, emid, v);
        let (meet2, ang2) = self.offset_meet_edge(emid, e2, v);
        let sinratio = if ang1 == 0.0 { 1.0 } else { ang2.sin() / ang1.sin() };
        if self.is_along_edges() {
            let (v_co, v2_co) = (self.co(v), self.other_co(emid.e, v));
            let co = if self.s.offset_type == OffsetType::Percent {
                let wt = if self.s.use_weights && self.s.bweight_edge.is_some() {
                    0.5 * (self.edge_weight(e1.e) + self.edge_weight(e2.e))
                } else if self.s.use_weights {
                    0.0
                } else {
                    1.0
                };
                interp_v3(v_co, v2_co, wt * self.s.offset / 100.0)
            } else {
                madd_v3_fl(v_co, normalize_v3(sub_v3(v2_co, v_co)).0, self.s.offset)
            };
            return (co, Some(sinratio), true);
        }
        match (meet1, meet2) {
            (Some(a), Some(b)) => (mid(a, b), Some(sinratio), true),
            (Some(co), None) | (None, Some(co)) => (co, None, false),
            (None, None) => (self.slide_dist(emid.e, v, e1.offset_r), None, false),
        }
    }

    /// `offset_in_plane`: a place beside an edge at the vertex, at a right angle to it.
    pub fn offset_in_plane(&self, e: &EdgeHalf, plane_no: Option<Float3>, left: bool) -> Float3 {
        let edge = &self.bm.edges[e.e];
        let v = if e.is_rev { edge.v2 } else { edge.v1 };
        let dir = normalize_v3(sub_v3(self.other_co(e.e, v), self.co(v))).0;
        // Some direction that isn't the edge's without a plane.
        let no = plane_no.unwrap_or(if dir[0].abs() < dir[1].abs() { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] });
        let fdir = if left { cross_v3(dir, no) } else { cross_v3(no, dir) };
        madd_v3_fl(self.co(v), normalize_v3(fdir).0, if left { e.offset_l } else { e.offset_r })
    }

    /// `project_to_edge`: the place on an edge's line that is nearest to the line through two others.
    pub fn project_to_edge(&self, e: EdgeId, co_a: Float3, co_b: Float3) -> Float3 {
        let [v1, v2] = self.bm.verts_of_edge(e).map(|v| self.co(v));
        isect_line_line_v3(v1, v2, co_a, co_b).map_or(v1, |i| i.0)
    }

    /// `eh_on_plane`: the faces on both sides of an edge are in one plane.
    pub fn eh_on_plane(&self, e: &EdgeHalf) -> bool {
        match (self.face_no(e.fprev), self.face_no(e.fnext)) {
            (Some(a), Some(b)) => {
                let dot = dot_v3(a, b);
                (dot + 1.0).abs() <= EPSILON_BIG || (dot - 1.0).abs() <= EPSILON_BIG
            }
            _ => false,
        }
    }
}
