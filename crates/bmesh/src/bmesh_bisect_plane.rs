// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/tools/bmesh_bisect_plane.cc (v5.3.1).

//! Cuts a mesh along a plane.

use crate::array::Array;
use crate::bmesh_class::{BM_ELEM_TAG, BM_VERT, BMesh, EdgeId, ElemId, FaceId, LoopId, VertId};
use crate::math_extra::Float3;
use crate::sort::std_sort;
use blenlib::math_geom::{Plane, closest_to_plane_v3, plane_point_side_v3};
use blenlib::math_vector::{cross_v3, dot_v3, normalize_v3};
use rustc_hash::FxHashSet;

/// What is known of a vertex while cutting. The original keeps it in the index and the normal, which
/// callers have to work out again.
#[derive(Clone, Copy, Debug, Default)]
struct VertInfo {
    /// Which side of the plane: -1, 0 or 1.
    dir: i8,
    skip: bool,
    dist: f32,
    sortval: f32,
    loop_index: usize,
}

struct Bisect<'a> {
    bm: &'a mut BMesh,
    info: Array<VertInfo>,
    plane: Plane,
    oflag_center: i16,
    oflag_new: i16,
}

impl Bisect<'_> {
    fn info(&mut self, v: VertId) -> &mut VertInfo {
        if v.slot() >= self.info.len() {
            self.info.resize(v.slot() + 1, VertInfo::default());
        }
        &mut self.info[v.slot()]
    }

    fn vert_is_center(&self, v: VertId) -> bool {
        self.bm.verts[v].test(BM_ELEM_TAG)
    }

    fn is_center(&self, l: LoopId) -> bool {
        self.vert_is_center(self.bm.loops[l].v)
    }

    fn dir(&self, l: LoopId) -> i8 {
        self.info[self.bm.loops[l].v.slot()].dir
    }

    /// Marks what a split of a face made.
    fn mark_split(&mut self, l_new: LoopId) {
        let l = self.bm.loops[l_new];
        self.bm.oflag_enable(l.e, self.oflag_center | self.oflag_new);
        self.bm.oflag_enable(l.f, self.oflag_new);
    }

    /// `bm_face_bisect_verts`: cuts a face between its vertices on the plane.
    fn face_bisect_verts(&mut self, f: FaceId) {
        let loops: Array<LoopId> = self.bm.loops_of_face(f).collect();
        let f_len_orig = loops.len();
        let mut verts: Vec<VertId> = Vec::new();
        let mut use_dirs = [false; 2];
        let mut has_center_edge = false;
        for &l in loops.iter() {
            let this = self.bm.loops[l];
            if self.vert_is_center(this.v) {
                // The face only touches the plane here.
                let skip = self.dir(this.prev) == self.dir(this.next);
                self.info(this.v).skip = skip;
                verts.push(this.v);
                has_center_edge |= self.is_center(this.prev);
            }
            match self.dir(l) {
                -1 => use_dirs[0] = true,
                1 => use_dirs[1] = true,
                _ => {}
            }
        }
        if verts.len() < 2 || use_dirs != [true; 2] {
            return;
        }
        if let &[v_a, v_b] = verts.as_slice() {
            let pair = self.bm.face_vert_share_loop(f, v_a).zip(self.bm.face_vert_share_loop(f, v_b));
            if let Some((_, l_new)) = pair.and_then(|(l_a, l_b)| self.bm.face_split(f, l_a, l_b, None, true)) {
                self.mark_split(l_new);
            }
            return;
        }

        // A concave face can cross the plane many times.
        if has_center_edge {
            for (i, &l) in loops.iter().enumerate() {
                let v = self.bm.loops[l].v;
                self.info(v).loop_index = i;
            }
            self.skip_center_edges(&loops);
        }
        let [x, y, z, _] = self.plane;
        let (sort_dir, len) = normalize_v3(cross_v3(self.bm.faces[f].no, [x, y, z]));
        if len == 0.0 {
            // The face lies in the plane. The original looks for another direction then, but gives up even
            // when it has one.
            return;
        }
        for &v in &verts {
            self.info(v).sortval = dot_v3(sort_dir, self.bm.verts[v].co);
        }
        std_sort(&mut verts, |a, b| self.info[a.slot()].sortval < self.info[b.slot()].sortval);

        let mut faces = vec![f];
        let mut is_inside = false;
        for pair in verts.windows(2) {
            let &[v_a, v_b] = pair else { continue };
            let (a, b) = (self.info[v_a.slot()], self.info[v_b.slot()]);
            if has_center_edge {
                // Next to each other in the face as it was.
                let delta = a.loop_index.abs_diff(b.loop_index);
                if delta == 1 || delta == f_len_orig - 1 {
                    continue;
                }
            }
            if !a.skip {
                is_inside = !is_inside;
            }
            if !is_inside {
                continue;
            }
            let found = faces.iter().find_map(|&f| {
                let pair = self.bm.face_vert_share_loop(f, v_a).zip(self.bm.face_vert_share_loop(f, v_b));
                pair.map(|(l_a, l_b)| (f, l_a, l_b))
            });
            let Some((f_split, l_a, l_b)) = found.filter(|s| !self.bm.loop_is_adjacent(s.1, s.2)) else { continue };
            if let Some((f_new, l_new)) = self.bm.face_split(f_split, l_a, l_b, None, true) {
                self.mark_split(l_new);
                if f_new != f_split {
                    faces.push(f_new);
                }
            }
        }
    }

    /// Where a face runs along the plane and comes back to the same side, its vertices don't cross it.
    fn skip_center_edges(&mut self, loops: &Array<LoopId>) {
        let Some(first) = loops.iter().position(|&l| !self.is_center(l)) else { return };
        let l_first = loops[first];
        let mut l = l_first;
        // At most as many steps as the face has corners.
        for _ in 0..loops.len() {
            let this = self.bm.loops[l];
            if !self.info[this.v.slot()].skip && self.vert_is_center(this.v) && self.is_center(this.next) {
                let mut l_next = self.bm.loops[this.next].next;
                while self.is_center(l_next) {
                    l_next = self.bm.loops[l_next].next;
                }
                if self.dir(this.prev) == self.dir(l_next) {
                    let mut at = l;
                    while at != l_next {
                        let v = self.bm.loops[at].v;
                        self.info(v).skip = true;
                        at = self.bm.loops[at].next;
                    }
                }
                l = self.bm.loops[l_next].prev;
            }
            l = self.bm.loops[l].next;
            if l == l_first {
                return;
            }
        }
    }

    /// Puts a corner's face on the stack. Tagged faces aren't on it yet.
    fn push_face(&mut self, stack: &mut Vec<FaceId>, l: LoopId) {
        let f = self.bm.loops[l].f;
        if self.bm.faces[f].test(BM_ELEM_TAG) {
            self.bm.faces[f].disable(BM_ELEM_TAG);
            stack.push(f);
        }
    }
}

impl BMesh {
    /// `BM_mesh_bisect_plane`: cuts edges and faces along a plane; with `use_tag` only tagged ones.
    /// Vertices within `eps` count as on the plane, and move there with `use_snap_center`. New elements
    /// get `oflag_new`, those on the plane `oflag_center`.
    pub fn bisect_plane(
        &mut self,
        plane: Plane,
        use_snap_center: bool,
        use_tag: bool,
        oflag_center: i16,
        oflag_new: i16,
        eps: f32,
    ) {
        let mut edges: Vec<EdgeId> = self.edges.ids().collect();
        if use_tag {
            edges.retain(|&e| self.edges[e].test(BM_ELEM_TAG));
            for &e in &edges {
                for v in self.verts_of_edge(e) {
                    self.verts[v].enable(BM_ELEM_TAG);
                }
            }
        } else {
            for &e in &edges {
                self.edges[e].enable(BM_ELEM_TAG);
            }
            for f in self.faces.iter_mut() {
                f.enable(BM_ELEM_TAG);
            }
        }

        // Which side every vertex is on.
        let mut info: Array<VertInfo> = Array::new(self.verts.places());
        let mut moved: FxHashSet<FaceId> = FxHashSet::default();
        let verts: Vec<VertId> = self.verts.ids().collect();
        for v in verts {
            let is_used = !use_tag || self.verts[v].test(BM_ELEM_TAG);
            self.verts[v].disable(BM_ELEM_TAG);
            if !is_used {
                continue;
            }
            let co: Float3 = self.verts[v].co;
            let dist = plane_point_side_v3(plane, co);
            let dir = if dist <= -eps { -1 } else { i8::from(dist >= eps) };
            info[v.slot()] = VertInfo { dir, dist, ..VertInfo::default() };
            if dir == 0 {
                self.oflag_enable(v, oflag_center);
                let co_center = closest_to_plane_v3(plane, co);
                if use_snap_center && co_center != co {
                    self.verts[v].co = co_center;
                    moved.extend(self.faces_of_vert(v));
                }
            }
        }
        for f in moved {
            self.face_normal_update(f);
        }

        let mut b = Bisect { bm: self, info, plane, oflag_center, oflag_new };
        let mut stack: Vec<FaceId> = Vec::new();
        for e in edges {
            let [v1, v2] = b.bm.verts_of_edge(e);
            let (a1, a2) = (b.info[v1.slot()], b.info[v2.slot()]);
            if a1.dir != 0 && a2.dir != 0 && a1.dir != a2.dir {
                let around: Vec<LoopId> = b.bm.loops_of_edge(e).collect();
                for l in around {
                    b.push_face(&mut stack, l);
                }
                let (v_new, e_new) = b.bm.edge_split(e, v1, a1.dist / (a1.dist - a2.dist));
                b.bm.oflag_enable(e_new, oflag_new);
                b.bm.verts[v_new].enable(BM_ELEM_TAG);
                b.bm.oflag_enable(v_new, oflag_new | oflag_center);
                *b.info(v_new) = VertInfo::default();
            } else {
                for (v, a) in [(v1, a1), (v2, a2)] {
                    if a.dir == 0 && !b.vert_is_center(v) {
                        b.bm.verts[v].enable(BM_ELEM_TAG);
                        let around: Vec<LoopId> = b.bm.loops_of_vert(v).collect();
                        for l in around {
                            b.push_face(&mut stack, l);
                        }
                    }
                }
                if a1.dir == 0 && a2.dir == 0 {
                    b.bm.oflag_enable(e, oflag_center);
                }
            }
        }
        while let Some(f) = stack.pop() {
            b.face_bisect_verts(f);
        }
        self.elem_index_dirty |= BM_VERT;
    }
}
