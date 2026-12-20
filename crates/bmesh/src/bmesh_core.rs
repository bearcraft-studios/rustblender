// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/intern/bmesh_core.cc (v5.3.1). Waiting for multires: joining
// faces doesn't interpolate displacement grids (`BM_loop_interp_multires_ex`).

//! Making and removing elements, and the small steps every edit of a mesh is made of: splitting and
//! joining edges and faces, merging and separating vertices. The structure is whole after each.

use crate::array::Array;
use crate::bmesh_class::{
    BM_EDGE, BM_ELEM_INTERNAL_TAG, BM_ELEM_SELECT, BM_FACE, BM_LOOP, BM_VERT, BMEdge, BMFace, BMLoop, BMVert, BMesh,
    EdgeId, Elem, ElemId, FLAG_JF, FLAG_WALK, FaceId, LoopId, VertId,
};
use crate::bmesh_iterators::{Cursor, EdgesOfVert, LoopsOfEdge, LoopsOfFace};
use crate::customdata::{CdType, LayerData, MDisps};

/// `eBMCreateFlag`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CreateFlag {
    /// `BM_CREATE_NO_DOUBLE`, for edges and faces: one that exists already is returned instead.
    pub no_double: bool,
    /// `BM_CREATE_SKIP_CD`: the caller writes the custom data.
    pub skip_cd: bool,
}

/// `BM_CREATE_NOP`.
pub const NOP: CreateFlag = CreateFlag { no_double: false, skip_cd: false };
/// `BM_CREATE_NO_DOUBLE`.
pub const NO_DOUBLE: CreateFlag = CreateFlag { no_double: true, skip_cd: false };
/// `BM_CREATE_SKIP_CD`.
pub const SKIP_CD: CreateFlag = CreateFlag { no_double: false, skip_cd: true };

/// Sets a tool flag to zero in a layer.
fn clear_flag(flags: &mut Vec<i16>, place: usize) {
    if flags.len() <= place {
        flags.resize(place + 1, 0);
    } else if let Some(f) = flags.get_mut(place) {
        *f = 0;
    }
}

impl BMesh {
    /// `BM_face_pair_overlap_check_subset_same_winding`: the loops from `l_a` to `l_a_end` have the
    /// vertices of those from `l_b` on, in the same order.
    pub(crate) fn face_pair_overlap_same_winding(&self, l_a: LoopId, l_a_end: LoopId, l_b: LoopId) -> bool {
        let (mut a, mut b) = (l_a, l_b);
        loop {
            if self.loops[a].v != self.loops[b].v {
                return false;
            }
            if a == l_a_end {
                return true;
            }
            a = self.loops[a].next;
            b = self.loops[b].next;
        }
    }

    /// `BM_face_pair_overlap_check_subset_swap_winding`: as the same winding, going backwards from
    /// `l_b`.
    pub(crate) fn face_pair_overlap_swap_winding(&self, l_a: LoopId, l_a_end: LoopId, l_b: LoopId) -> bool {
        let (mut a, mut b) = (l_a, l_b);
        loop {
            if self.loops[a].v != self.loops[b].v {
                return false;
            }
            if a == l_a_end {
                return true;
            }
            a = self.loops[a].next;
            b = self.loops[b].prev;
        }
    }

    /// `BM_vert_create`.
    pub fn vert_create(&mut self, co: [f32; 3], example: Option<VertId>, flag: CreateFlag) -> VertId {
        debug_assert!(!flag.no_double);
        let v = self.verts.alloc(BMVert { co, ..BMVert::NEW });
        self.clear_tool_flags(Elem::Vert(v));
        self.elem_index_dirty |= BM_VERT;
        self.elem_table_dirty |= BM_VERT;
        match (flag.skip_cd, example) {
            (false, Some(ex)) => {
                self.vert_attrs_copy(ex, v);
                // Not a copy of the shape key's point.
                if let Some(layer) = self.vdata.layer_index(CdType::ShapeKeyIndex) {
                    self.vdata.set_shape_key_index(layer, v.slot(), -1);
                }
            }
            (false, None) => self.vdata.set_default(v.slot()),
            (true, Some(ex)) => self.verts[v].no = self.verts[ex].no,
            (true, None) => {}
        }
        v
    }

    /// `BM_edge_create`.
    pub fn edge_create(&mut self, v1: VertId, v2: VertId, example: Option<EdgeId>, flag: CreateFlag) -> EdgeId {
        debug_assert!(v1 != v2);
        if flag.no_double
            && let Some(e) = self.edge_exists(v1, v2)
        {
            return e;
        }
        let e = self.edges.alloc(BMEdge { v1, v2, ..BMEdge::NEW });
        self.clear_tool_flags(Elem::Edge(e));
        self.disk_edge_append(e, v1);
        self.disk_edge_append(e, v2);
        self.elem_index_dirty |= BM_EDGE;
        self.elem_table_dirty |= BM_EDGE;
        if !flag.skip_cd {
            match example {
                Some(ex) => self.edge_attrs_copy(ex, e),
                None => self.edata.set_default(e.slot()),
            }
        }
        e
    }

    /// `bm_loop_create`.
    fn loop_create(&mut self, v: VertId, e: EdgeId, f: FaceId, example: Option<LoopId>, skip_cd: bool) -> LoopId {
        let l = self.loops.alloc(BMLoop { v, e, f, ..BMLoop::NEW });
        self.elem_index_dirty |= BM_LOOP;
        if !skip_cd {
            match example {
                Some(ex) => self.ldata.copy_block(ex.slot(), l.slot()),
                None => self.ldata.set_default(l.slot()),
            }
        }
        l
    }

    /// `bm_face_create__internal`: a face without loops.
    fn face_create_empty(&mut self) -> FaceId {
        let f = self.faces.alloc(BMFace::NEW);
        self.clear_tool_flags(Elem::Face(f));
        self.elem_index_dirty |= BM_FACE;
        self.elem_table_dirty |= BM_FACE;
        f
    }

    /// `BM_face_create`: a face from its vertices and edges in order, `edges[i]` between `verts[i]` and
    /// the next.
    pub fn face_create(
        &mut self,
        verts: &[VertId],
        edges: &[EdgeId],
        example: Option<FaceId>,
        flag: CreateFlag,
    ) -> FaceId {
        debug_assert!(verts.len() == edges.len());
        if verts.is_empty() {
            return FaceId::NONE;
        }
        if flag.no_double
            && let Some(f) = self.face_exists(verts)
        {
            return f;
        }
        let f = self.face_create_empty();
        let (mut first, mut last) = (LoopId::NONE, LoopId::NONE);
        for (&v, &e) in verts.iter().zip(edges) {
            let l = self.loop_create(v, e, f, None, flag.skip_cd);
            self.radial_loop_append(e, l);
            if last.is_some() {
                self.loops[l].prev = last;
                self.loops[last].next = l;
            } else {
                first = l;
            }
            last = l;
        }
        self.loops[first].prev = last;
        self.loops[last].next = first;
        self.faces[f].l_first = first;
        self.faces[f].len = verts.len();
        match (flag.skip_cd, example) {
            (false, Some(ex)) => self.face_attrs_copy(ex, f),
            (false, None) => self.pdata.set_default(f.slot()),
            (true, Some(ex)) => self.faces[f].no = self.faces[ex].no,
            (true, None) => {}
        }
        f
    }

    /// `BM_face_create_verts`: a face from its vertices; without `create_edges` only when all its edges
    /// exist.
    pub fn face_create_verts(
        &mut self,
        verts: &[VertId],
        example: Option<FaceId>,
        flag: CreateFlag,
        create_edges: bool,
    ) -> Option<FaceId> {
        let edges = if create_edges { self.edges_from_verts_ensure(verts) } else { self.edges_from_verts(verts)? };
        self.face_create(verts, &edges, example, flag).opt()
    }

    /// `BM_face_copy`: a copy of a face, with new vertices and edges if asked.
    pub fn face_copy(&mut self, f: FaceId, copy_verts: bool, copy_edges: bool) -> FaceId {
        let loops: Vec<LoopId> = self.loops_of_face(f).collect();
        let len = loops.len();
        let mut verts: Array<VertId> = loops.iter().map(|&l| self.loops[l].v).collect();
        if copy_verts {
            for v in verts.iter_mut() {
                *v = self.vert_create(self.verts[*v].co, Some(*v), NOP);
            }
        }
        let mut edges: Vec<EdgeId> = Vec::with_capacity(len);
        for (i, &l) in loops.iter().enumerate() {
            let e = self.loops[l].e;
            edges.push(if copy_edges {
                // As the original, which compares with the new vertex (so a copied one never matches).
                let (a, b) = (verts[i], verts[(i + 1) % len]);
                let (v1, v2) = if self.edges[e].v1 == a { (a, b) } else { (b, a) };
                self.edge_create(v1, v2, Some(e), NOP)
            } else {
                e
            });
        }
        let copy = self.face_create(verts.as_slice(), &edges, None, SKIP_CD);
        self.face_attrs_copy(f, copy);
        let mut l_copy = self.faces[copy].l_first;
        for l in loops {
            self.loop_attrs_copy(l, l_copy);
            l_copy = self.loops[l_copy].next;
        }
        copy
    }

    /// `bm_kill_only_vert`.
    fn kill_only_vert(&mut self, v: VertId) {
        self.elem_index_dirty |= BM_VERT;
        self.elem_table_dirty |= BM_VERT;
        self.select_history_remove(Elem::Vert(v));
        self.verts.free(v);
    }

    /// `bm_kill_only_edge`.
    fn kill_only_edge(&mut self, e: EdgeId) {
        self.elem_index_dirty |= BM_EDGE;
        self.elem_table_dirty |= BM_EDGE;
        self.select_history_remove(Elem::Edge(e));
        self.edges.free(e);
    }

    /// `bm_kill_only_face`.
    fn kill_only_face(&mut self, f: FaceId) {
        if self.act_face == f {
            self.act_face = FaceId::NONE;
        }
        self.elem_index_dirty |= BM_FACE;
        self.elem_table_dirty |= BM_FACE;
        self.select_history_remove(Elem::Face(f));
        self.faces.free(f);
    }

    /// `bm_kill_only_loop`.
    fn kill_only_loop(&mut self, l: LoopId) {
        self.elem_index_dirty |= BM_LOOP;
        self.loops.free(l);
    }

    /// `BM_face_edges_kill`.
    pub fn face_edges_kill(&mut self, f: FaceId) {
        let edges: Vec<EdgeId> = self.edges_of_face(f).collect();
        edges.into_iter().for_each(|e| self.edge_kill(e));
    }

    /// `BM_face_verts_kill`.
    pub fn face_verts_kill(&mut self, f: FaceId) {
        let verts: Vec<VertId> = self.verts_of_face(f).collect();
        verts.into_iter().for_each(|v| self.vert_kill(v));
    }

    /// `BM_face_kill`: removes a face; its edges and vertices stay.
    pub fn face_kill(&mut self, f: FaceId) {
        let mut loops = LoopsOfFace::new(self, f);
        while let Some(l) = loops.step(self) {
            self.radial_loop_remove(self.loops[l].e, l);
            self.kill_only_loop(l);
        }
        self.kill_only_face(f);
    }

    /// `BM_face_kill_loose`: removes a face and the edges and vertices only it used.
    pub fn face_kill_loose(&mut self, f: FaceId) {
        let mut loops = LoopsOfFace::new(self, f);
        while let Some(l) = loops.step(self) {
            let e = self.loops[l].e;
            self.radial_loop_remove(e, l);
            self.kill_only_loop(l);
            if self.edges[e].l.is_none() {
                let [v1, v2] = self.verts_of_edge(e);
                self.disk_edge_remove(e, v1);
                self.disk_edge_remove(e, v2);
                self.kill_only_edge(e);
                for v in [v1, v2] {
                    if self.verts[v].e.is_none() {
                        self.kill_only_vert(v);
                    }
                }
            }
        }
        self.kill_only_face(f);
    }

    /// `BM_edge_kill`: removes an edge and the faces on it.
    pub fn edge_kill(&mut self, e: EdgeId) {
        while let Some(l) = self.edges[e].l.opt() {
            self.face_kill(self.loops[l].f);
        }
        let [v1, v2] = self.verts_of_edge(e);
        self.disk_edge_remove(e, v1);
        self.disk_edge_remove(e, v2);
        self.kill_only_edge(e);
    }

    /// `BM_vert_kill`: removes a vertex and the edges and faces that use it.
    pub fn vert_kill(&mut self, v: VertId) {
        while let Some(e) = self.verts[v].e.opt() {
            self.edge_kill(e);
        }
        self.kill_only_vert(v);
    }

    /// `bmesh_kernel_loop_reverse`: turns a face round. `flip_multires` also turns the heights of its
    /// multires displacements.
    pub(crate) fn kernel_loop_reverse(&mut self, f: FaceId, flip_multires: bool) {
        let l_first = self.faces[f].l_first;
        let mdisps = self.ldata.layer_index(CdType::MDisps);

        // The edge and the radial neighbours of the loop before, which the loop takes over.
        let state = |bm: &Self, l: LoopId| {
            let l = bm.loops[l];
            (l.e, l.radial_next, l.radial_prev, l.radial_next == bm.loops[l.radial_next].radial_next)
        };
        let (mut e_prev, mut prev_next, mut prev_prev, mut prev_boundary) = state(self, self.loops[l_first].prev);
        let mut l_iter = l_first;
        loop {
            let (e_iter, iter_next, iter_prev, iter_boundary) = state(self, l_iter);
            if prev_boundary {
                self.loops[l_iter].radial_next = l_iter;
                self.loops[l_iter].radial_prev = l_iter;
            } else {
                self.loops[l_iter].radial_next = prev_next;
                self.loops[l_iter].radial_prev = prev_prev;
                self.loops[prev_next].radial_prev = l_iter;
                self.loops[prev_prev].radial_next = l_iter;
            }
            if self.edges[e_iter].l == l_iter {
                self.edges[e_iter].l = self.loops[l_iter].next;
            }
            let this = &mut self.loops[l_iter];
            this.e = e_prev;
            std::mem::swap(&mut this.next, &mut this.prev);
            // Now swapped: this steps on.
            let step = this.prev;
            if let Some(LayerData::MDisps(v)) = mdisps.and_then(|i| self.ldata.layers.get_mut(i)).map(|l| &mut l.data)
                && let Some(md) = v.get_mut(l_iter.slot())
            {
                mdisp_flip(md, flip_multires);
            }
            (e_prev, prev_next, prev_prev, prev_boundary) = (e_iter, iter_next, iter_prev, iter_boundary);
            l_iter = step;
            if l_iter == l_first {
                break;
            }
        }
        self.elem_index_dirty |= BM_LOOP;
    }

    /// `bm_loop_systag_count_radial`.
    fn loop_count_radial_flagged(&self, l: LoopId, api_flag: u8) -> usize {
        self.radial(l).filter(|&l| self.faces[self.loops[l].f].api_test(api_flag)).count()
    }

    /// `bm_vert_is_manifold_flagged`: every edge of the vertex is between faces that all have the flag.
    fn vert_is_manifold_flagged(&self, v: VertId, api_flag: u8) -> bool {
        self.verts[v].e.is_some()
            && self.edges_of_vert(v).all(|e| {
                self.edges[e].l.is_some()
                    && !self.edge_is_boundary(e)
                    && self.faces_of_edge(e).all(|f| self.faces[f].api_test(api_flag))
            })
    }

    /// `BM_faces_join`: makes one face of several that touch. With `do_del` the edges and vertices
    /// inside go too, else only the joined faces. `None` when the outline isn't one ring. A face that
    /// exists already with the same vertices is used instead; with `r_double` the new face is kept and
    /// the old one reported there.
    pub fn faces_join(
        &mut self,
        faces: &[FaceId],
        do_del: bool,
        r_double: Option<&mut Option<FaceId>>,
    ) -> Option<FaceId> {
        let had_active_face = self.act_face.is_some();
        let &first = faces.first()?;
        if faces.len() == 1 {
            return Some(first);
        }
        let tag = |bm: &mut Self, on: bool| {
            for &f in faces {
                if on {
                    bm.faces[f].api_enable(FLAG_JF);
                } else {
                    bm.faces[f].api_disable(FLAG_JF);
                }
            }
        };
        tag(self, true);

        let (mut edges, mut deledges, mut delverts) = (Vec::new(), Vec::new(), Vec::new());
        let mut ends = None;
        for &f in faces {
            let mut loops = LoopsOfFace::new(self, f);
            while let Some(l) = loops.step(self) {
                let BMLoop { v, e, .. } = self.loops[l];
                match self.loop_count_radial_flagged(l, FLAG_JF) {
                    1 => {
                        edges.push(e);
                        if ends.is_none() {
                            ends = Some((v, self.edges[e].other_vert(v)));
                        }
                    }
                    2 => {
                        let [v1, v2] = self.verts_of_edge(e);
                        let d1 = self.vert_is_manifold_flagged(v1, FLAG_JF);
                        let d2 = self.vert_is_manifold_flagged(v2, FLAG_JF);
                        if !d1 && !d2 && !self.edges[e].api_test(FLAG_JF) {
                            // An edge other faces use as well stays.
                            if !self.edge_face_count_is_over(e, 2) {
                                if do_del {
                                    deledges.push(e);
                                }
                                self.edges[e].api_enable(FLAG_JF);
                            }
                        } else {
                            for (d, v) in [(d1, v1), (d2, v2)] {
                                if d && !self.verts[v].api_test(FLAG_JF) {
                                    if do_del {
                                        delverts.push(v);
                                    }
                                    self.verts[v].api_enable(FLAG_JF);
                                }
                            }
                        }
                    }
                    n if n > 2 => {
                        // The faces aren't one manifold region. As the original, marks of edges and
                        // vertices met so far stay.
                        tag(self, false);
                        self.api_flag_dirty = true;
                        return None;
                    }
                    _ => {}
                }
            }
        }

        let f_new = ends.and_then(|(v1, v2)| self.face_create_ngon(v1, v2, &edges, Some(first), NOP));
        let Some(mut f_new) = f_new else {
            tag(self, false);
            self.api_flag_dirty = true;
            return None;
        };

        let mut reusing_face = false;
        let existing = self.face_find_double(f_new);
        match r_double {
            Some(double) => *double = existing,
            None => {
                if let Some(f_existing) = existing {
                    self.face_kill(f_new);
                    f_new = f_existing;
                    reusing_face = true;
                }
            }
        }
        if !reusing_face {
            // The corners take the values of the faces they came from.
            let mut loops = LoopsOfFace::new(self, f_new);
            while let Some(l) = loops.step(self) {
                let from = self.loops_of_loop(l).find(|&o| self.faces[self.loops[o].f].api_test(FLAG_JF));
                if let Some(mut l2) = from {
                    if self.loops[l2].v != self.loops[l].v {
                        l2 = self.loops[l2].next;
                    }
                    self.loop_attrs_copy(l2, l);
                }
            }
        }

        tag(self, false);
        self.faces[f_new].api_disable(FLAG_JF);
        if do_del {
            deledges.into_iter().for_each(|e| self.edge_kill(e));
            delverts.into_iter().for_each(|v| self.vert_kill(v));
        } else {
            for &f in faces {
                self.face_kill(f);
            }
        }
        // The active face was among those joined.
        if had_active_face && self.act_face.is_none() {
            self.act_face = f_new;
        }
        Some(f_new)
    }

    /// `bmesh_kernel_split_face_make_edge`: splits a face by an edge between the vertices of two of its
    /// loops. The new face and its loop on the new edge.
    pub(crate) fn kernel_split_face_make_edge(
        &mut self,
        f: FaceId,
        l_v1: LoopId,
        l_v2: LoopId,
        e_example: Option<EdgeId>,
        no_double: bool,
    ) -> (FaceId, LoopId) {
        debug_assert!(f == self.loops[l_v1].f && f == self.loops[l_v2].f);
        let (v1, v2) = (self.loops[l_v1].v, self.loops[l_v2].v);
        let e = self.edge_create(v1, v2, e_example, if no_double { NO_DOUBLE } else { NOP });
        let f2 = self.face_create_empty();
        self.face_attrs_copy(f, f2);
        let l_f1 = self.loop_create(v2, EdgeId::NONE, f, Some(l_v2), false);
        let l_f2 = self.loop_create(v1, EdgeId::NONE, f2, Some(l_v1), false);

        let (prev1, prev2) = (self.loops[l_v1].prev, self.loops[l_v2].prev);
        self.loops[l_f1].prev = prev2;
        self.loops[l_f2].prev = prev1;
        self.loops[prev2].next = l_f1;
        self.loops[prev1].next = l_f2;
        self.loops[l_f1].next = l_v1;
        self.loops[l_f2].next = l_v2;
        self.loops[l_v1].prev = l_f1;
        self.loops[l_v2].prev = l_f2;

        // Both faces start at a corner as much like the old start as possible.
        let l_first = self.faces[f].l_first;
        let near = |bm: &Self, same: LoopId, other: LoopId| {
            let first = bm.loops[l_first];
            if first.prev == same {
                bm.loops[other].prev
            } else if first.next == same {
                bm.loops[other].next
            } else {
                other
            }
        };
        if self.loops_from(l_f1).any(|l| l == l_first) {
            self.faces[f2].l_first = near(self, l_f1, l_f2);
        } else {
            self.faces[f2].l_first = l_first;
            self.faces[f].l_first = near(self, l_f2, l_f1);
        }

        let mut f2len = 0;
        let mut loops = LoopsOfFace::new(self, f2);
        while let Some(l) = loops.step(self) {
            self.loops[l].f = f2;
            f2len += 1;
        }
        self.radial_loop_append(e, l_f1);
        self.radial_loop_append(e, l_f2);
        self.faces[f2].len = f2len;
        self.faces[f].len = self.loops_of_face(f).count();
        (f2, l_f2)
    }

    /// `bmesh_kernel_split_edge_make_vert`: puts a vertex into an edge at `tv`, one of its ends. The new
    /// vertex, and the new edge from `tv` to it.
    pub(crate) fn kernel_split_edge_make_vert(&mut self, tv: VertId, e: EdgeId) -> (VertId, EdgeId) {
        debug_assert!(self.edges[e].has_vert(tv));
        // The new edge points the way the old one does, so extruded faces don't flip.
        let v_new = self.vert_create(self.verts[tv].co, Some(tv), NOP);
        let e_new = self.edge_create(tv, v_new, Some(e), NOP);
        self.disk_edge_remove(e_new, tv);
        self.disk_edge_remove(e_new, v_new);
        self.disk_vert_replace(e, v_new, tv);
        self.disk_edge_append(e_new, v_new);
        self.disk_edge_append(e_new, tv);

        let mut l_next = std::mem::take(&mut self.edges[e].l);
        while l_next.is_some() {
            let l = l_next;
            let after = self.loops[l].radial_next;
            l_next = if after == l { LoopId::NONE } else { after };
            let f = self.loops[l].f;
            self.faces[f].len += 1;
            self.radial_loop_unlink(l);

            let l_new = self.loop_create(v_new, EdgeId::NONE, f, Some(l), false);
            let next = self.loops[l].next;
            self.loops[l_new].prev = l;
            self.loops[l_new].next = next;
            self.loops[l].next = l_new;
            self.loops[next].prev = l_new;

            // Which half is on which edge depends on the way the face goes round.
            let (on_new, on_old) =
                if self.edges[e].has_verts(v_new, self.loops[next].v) { (e, e_new) } else { (e_new, e) };
            self.radial_loop_append(on_new, l_new);
            self.radial_loop_append(on_old, l);
        }
        (v_new, e_new)
    }

    /// `bmesh_kernel_join_edge_kill_vert`: removes a vertex between exactly two edges and one of the
    /// edges; the other is returned. `None` when it can't be done.
    pub(crate) fn kernel_join_edge_kill_vert(
        &mut self,
        e_kill: EdgeId,
        v_kill: VertId,
        do_del: bool,
        check_edge_exists: bool,
        kill_degenerate_faces: bool,
        kill_duplicate_faces: bool,
    ) -> Option<EdgeId> {
        if !self.edges[e_kill].has_vert(v_kill) || self.disk_count_at_most(v_kill, 3) != 2 {
            return None;
        }
        let e_old = self.disk_edge_next(e_kill, v_kill);
        let v_target = self.edges[e_kill].other_vert(v_kill);
        let v_old = self.edges[e_old].other_vert(v_kill);
        if self.edges[e_old].has_verts(v_kill, v_target) {
            // Two edges between the same vertices.
            return None;
        }
        let e_splice = if check_edge_exists { self.edge_exists(v_target, v_old) } else { None };
        self.disk_vert_replace(e_old, v_target, v_kill);
        self.disk_edge_remove(e_kill, v_target);

        let (mut degenerate, mut duplicate_candidates) = (Vec::new(), Vec::new());
        let mut radial = LoopsOfEdge::new(self, e_kill);
        while let Some(l_kill) = radial.step(self) {
            let f = self.loop_kill_relink(l_kill, v_kill, v_target);
            if kill_degenerate_faces && self.faces[f].len < 3 {
                degenerate.push(f);
            } else if kill_duplicate_faces {
                duplicate_candidates.push(f);
            }
        }
        self.kill_only_edge(e_kill);
        if do_del {
            self.kill_only_vert(v_kill);
        } else {
            self.verts[v_kill].e = EdgeId::NONE;
        }
        if let Some(e_splice) = e_splice {
            self.edge_splice(e_old, e_splice);
        }
        while let Some(f) = degenerate.pop() {
            self.face_kill(f);
        }
        while let Some(f) = duplicate_candidates.pop() {
            if self.face_find_double(f).is_some() {
                self.face_kill(f);
            }
        }
        Some(e_old)
    }

    /// Takes a loop out of its face, `v_target` taking the place of `v_kill`. The face.
    fn loop_kill_relink(&mut self, l_kill: LoopId, v_kill: VertId, v_target: VertId) -> FaceId {
        let BMLoop { f, next, prev, .. } = self.loops[l_kill];
        if self.loops[next].v == v_kill {
            self.loops[next].v = v_target;
        }
        self.loops[next].prev = prev;
        self.loops[prev].next = next;
        if self.faces[f].l_first == l_kill {
            self.faces[f].l_first = next;
        }
        self.faces[f].len -= 1;
        self.kill_only_loop(l_kill);
        f
    }

    /// `bmesh_kernel_join_vert_kill_edge`: removes an edge by merging one end into the other, which is
    /// returned.
    pub(crate) fn kernel_join_vert_kill_edge(
        &mut self,
        e_kill: EdgeId,
        v_kill: VertId,
        do_del: bool,
        check_edge_exists: bool,
        kill_degenerate_faces: bool,
    ) -> VertId {
        let v_target = self.edges[e_kill].other_vert(v_kill);
        let mut degenerate = Vec::new();
        let mut radial = LoopsOfEdge::new(self, e_kill);
        while let Some(l_kill) = radial.step(self) {
            let f = self.loop_kill_relink(l_kill, v_kill, v_target);
            if kill_degenerate_faces && self.faces[f].len < 3 {
                degenerate.push(f);
            }
        }
        self.edges[e_kill].l = LoopId::NONE;
        self.edge_kill(e_kill);

        if self.verts[v_target].e.is_some() {
            while let Some(e) = self.verts[v_kill].e.opt() {
                let e_target =
                    if check_edge_exists { self.edge_exists(v_target, self.edges[e].other_vert(v_kill)) } else { None };
                self.edge_vert_swap(e, v_target, v_kill);
                if let Some(e_target) = e_target {
                    self.edge_splice(e_target, e);
                }
            }
        }
        while let Some(f) = degenerate.pop() {
            self.face_kill(f);
        }
        if do_del {
            debug_assert!(self.verts[v_kill].e.is_none());
            self.kill_only_vert(v_kill);
        }
        v_target
    }

    /// `bmesh_kernel_join_face_kill_edge`: joins two faces over their one shared edge; the first one
    /// stays. `None` when the result wouldn't be a plain ring.
    pub(crate) fn kernel_join_face_kill_edge(&mut self, f1: FaceId, f2: FaceId, e: EdgeId) -> Option<FaceId> {
        if f1 == f2 || !self.edge_is_manifold(e) {
            return None;
        }
        let l_f1 = self.face_edge_share_loop(f1, e)?;
        let l_f2 = self.face_edge_share_loop(f2, e)?;
        let (a, b) = (self.loops[l_f1], self.loops[l_f2]);
        if a.v == b.v {
            // They wind against each other.
            return None;
        }
        let edge_of = |l: LoopId| self.loops[l].e;
        if self.edge_in_face(edge_of(a.next), f2)
            || self.edge_in_face(edge_of(a.prev), f2)
            || self.edge_in_face(edge_of(b.next), f1)
            || self.edge_in_face(edge_of(b.prev), f1)
            || self.face_share_edge_count(f1, f2) > 1
        {
            return None;
        }

        // No other vertex may be in both faces.
        let (verts1, verts2): (Vec<_>, Vec<_>) = (
            self.loops_of_face(f1).map(|l| (l, self.loops[l].v)).collect(),
            self.loops_of_face(f2).map(|l| (l, self.loops[l].v)).collect(),
        );
        for &(_, v) in &verts2 {
            self.verts[v].disable(BM_ELEM_INTERNAL_TAG);
        }
        for &(l, v) in &verts1 {
            self.verts[v].set(BM_ELEM_INTERNAL_TAG, l != l_f1);
        }
        let is_dupe = verts2.iter().any(|&(l, v)| l != l_f2 && self.verts[v].test(BM_ELEM_INTERNAL_TAG));
        for &(_, v) in &verts1 {
            self.verts[v].disable(BM_ELEM_INTERNAL_TAG);
        }
        if is_dupe {
            return None;
        }

        self.loops[a.prev].next = b.next;
        self.loops[b.next].prev = a.prev;
        self.loops[a.next].prev = b.prev;
        self.loops[b.prev].next = a.next;
        if self.faces[f1].l_first == l_f1 {
            self.faces[f1].l_first = a.next;
        }
        self.faces[f1].len += self.faces[f2].len - 2;
        let mut loops = LoopsOfFace::new(self, f1);
        while let Some(l) = loops.step(self) {
            self.loops[l].f = f1;
        }

        let [v1, v2] = self.verts_of_edge(e);
        self.disk_edge_remove(e, v1);
        self.disk_edge_remove(e, v2);
        // As the original, the selection history and the active face aren't told, and tables stay.
        self.edges.free(e);
        self.loops.free(l_f1);
        self.loops.free(l_f2);
        self.faces.free(f2);
        self.elem_index_dirty |= BM_EDGE | BM_LOOP | BM_FACE;
        Some(f1)
    }

    /// `BM_vert_splice_check_double_edge`: merging the vertices would leave two edges between the same
    /// vertices.
    pub fn vert_splice_check_double_edge(&mut self, v_a: VertId, v_b: VertId) -> bool {
        if self.verts[v_a].e.is_none() || self.verts[v_b].e.is_none() {
            return false;
        }
        let mark = |bm: &mut Self, on: bool| {
            let mut edges = EdgesOfVert::new(bm, v_a);
            while let Some(e) = edges.step(bm) {
                let other = bm.edges[e].other_vert(v_a);
                if on {
                    bm.verts[other].api_enable(FLAG_WALK);
                } else {
                    bm.verts[other].api_disable(FLAG_WALK);
                }
            }
        };
        mark(self, true);
        let is_double = self.edges_of_vert(v_b).any(|e| self.verts[self.edges[e].other_vert(v_b)].api_test(FLAG_WALK));
        mark(self, false);
        is_double
    }

    /// `BM_vert_splice_check_double_face`: merging the vertices would leave two faces on the same
    /// vertices.
    #[must_use]
    pub fn vert_splice_check_double_face(&self, v_a: VertId, v_b: VertId) -> bool {
        let corners = |v: VertId| -> Vec<(usize, LoopId)> {
            let mut loops: Vec<(usize, LoopId)> = self
                .edges_of_vert(v)
                .flat_map(|e| self.loops_of_edge(e))
                .filter(|&l| self.loops[l].v == v)
                .map(|l| (self.faces[self.loops[l].f].len, l))
                .collect();
            loops.sort_by_key(|&(len, _)| len);
            loops
        };
        let (a, b) = (corners(v_a), corners(v_b));
        let vert = |l: LoopId| self.loops[l].v;
        // Faces of the same length only: both lists are sorted by it.
        a.chunk_by(|x, y| x.0 == y.0).any(|same| {
            let Some(&(len, _)) = same.first() else { return false };
            let from = b.partition_point(|x| x.0 < len);
            let to = b.partition_point(|x| x.0 <= len);
            let others = b.get(from..to).unwrap_or(&[]);
            same.iter().any(|&(_, l_a)| {
                others.iter().any(|&(_, l_b)| {
                    let (la, lb) = (self.loops[l_a], self.loops[l_b]);
                    let (beg, end) = (self.loops[la.next].next, self.loops[la.prev].prev);
                    if vert(la.next) == vert(lb.next) && vert(la.prev) == vert(lb.prev) {
                        self.face_pair_overlap_same_winding(beg, end, self.loops[lb.next].next)
                    } else if vert(la.next) == vert(lb.prev) && vert(la.prev) == vert(lb.next) {
                        self.face_pair_overlap_swap_winding(beg, end, self.loops[lb.prev].prev)
                    } else {
                        false
                    }
                })
            })
        })
    }

    /// `BM_vert_collapse_check_double_face`: removing a vertex between two edges would turn a face into
    /// one that exists.
    #[must_use]
    pub fn vert_collapse_check_double_face(&self, v_collapse: VertId) -> bool {
        let e_a = self.verts[v_collapse].e;
        let Some(l_first) = self.edges[e_a].l.opt() else { return false };
        let first = self.loops[l_first];
        let e_b = self.loops[if first.v == v_collapse { first.prev } else { first.next }].e;
        let v_a = self.edges[e_a].other_vert(v_collapse);
        let v_b = self.edges[e_b].other_vert(v_collapse);
        let Some(e_exists) = self.edge_exists(v_a, v_b) else { return false };
        self.radial(l_first).any(|l| {
            let len = self.faces[self.loops[l].f].len;
            if len <= 3 {
                return false;
            }
            let this = self.loops[l];
            let l_collapse =
                [l, this.next, this.prev].into_iter().find(|&l| self.loops[l].v == v_collapse).unwrap_or(l);
            let (beg, end) = (self.loops[l_collapse].next, self.loops[l_collapse].prev);
            self.loops_of_edge(e_exists).any(|other| {
                let o = self.loops[other];
                if len - 1 != self.faces[o.f].len {
                    return false;
                }
                let (beg_next, end_prev) = (self.loops[beg].next, self.loops[end].prev);
                if self.loops[beg].v == o.v {
                    self.face_pair_overlap_swap_winding(beg_next, end_prev, o.prev)
                } else {
                    self.face_pair_overlap_same_winding(beg_next, end_prev, self.loops[o.next].next)
                }
            })
        })
    }

    /// `BM_face_split_check_double_face`: splitting a face between two loops would make one that
    /// exists; `f_len` is the length of the side from `l_a` to `l_b`.
    #[must_use]
    pub fn face_split_check_double_face(&self, l_a: LoopId, l_b: LoopId, f_len: usize) -> bool {
        let side_b_len = self.faces[self.loops[l_a].f].len - f_len + 2;
        self.face_exists_subset_from_face(l_a, l_b, f_len).is_some()
            || self.face_exists_subset_from_face(l_b, l_a, side_b_len).is_some()
    }

    /// `BM_vert_splice`: merges `v_src` into `v_dst`, which must not share a face.
    pub fn vert_splice(&mut self, v_dst: VertId, v_src: VertId) -> bool {
        if v_src == v_dst {
            return false;
        }
        while let Some(e) = self.verts[v_src].e.opt() {
            self.edge_vert_swap(e, v_dst, v_src);
        }
        self.vert_kill(v_src);
        true
    }

    /// `bm_edge_supports_separate`: more than one face is on the edge.
    fn edge_supports_separate(&self, e: EdgeId) -> bool {
        self.edges[e].l.opt().is_some_and(|l| self.loops[l].radial_next != l)
    }

    /// `bmesh_kernel_vert_separate`: gives every fan of faces (and every wire edge) around a vertex a
    /// vertex of its own. The vertices, the old one first.
    pub(crate) fn kernel_vert_separate(&mut self, v: VertId, copy_select: bool) -> Vec<VertId> {
        let mut verts_new = Vec::new();
        let all: Vec<EdgeId> = self.edges_of_vert(v).collect();
        for &e in &all {
            self.edges[e].api_enable(FLAG_WALK);
        }
        let mut edges_found = 0;
        while !all.is_empty() {
            // The edges reached from the first one through faces.
            let mut edges = Vec::new();
            let first = self.verts[v].e;
            self.edges[first].api_disable(FLAG_WALK);
            let mut search = vec![first];
            while let Some(e) = search.pop() {
                edges.push(e);
                edges_found += 1;
                let mut radial = LoopsOfEdge::new(self, e);
                while let Some(l) = radial.step(self) {
                    let this = self.loops[l];
                    let e_adjacent = self.loops[if this.v == v { this.prev } else { this.next }].e;
                    if self.edges[e_adjacent].api_test(FLAG_WALK) {
                        self.edges[e_adjacent].api_disable(FLAG_WALK);
                        search.push(e_adjacent);
                    }
                }
            }
            if edges_found >= all.len() {
                // What is left is the last fan, which keeps the vertex.
                break;
            }
            let v_new = self.vert_create(self.verts[v].co, Some(v), NOP);
            if copy_select {
                self.elem_select_copy(Elem::Vert(v_new), Elem::Vert(v));
            }
            while let Some(e) = edges.pop() {
                self.edge_vert_swap(e, v_new, v);
            }
            verts_new.push(v_new);
        }
        // The original's stack hands them back last first.
        std::iter::once(v).chain(verts_new.into_iter().rev()).collect()
    }

    /// `bmesh_kernel_vert_separate__cleanup`: merges edges that were split but still have the same
    /// vertices. Each list holds an edge and those split from it.
    fn kernel_vert_separate_cleanup(&mut self, edges_separate: Vec<Vec<EdgeId>>) {
        for mut edges in edges_separate.into_iter().rev() {
            let mut i = 0;
            while i + 1 < edges.len() {
                let Some(&e_orig) = edges.get(i) else { break };
                let mut k = i + 1;
                while let Some(&e) = edges.get(k) {
                    let (a, b) = (self.edges[e], self.edges[e_orig]);
                    if a.v1 == b.v1 && a.v2 == b.v2 && self.edge_splice(e_orig, e) {
                        edges.remove(k);
                    } else {
                        k += 1;
                    }
                }
                i += 1;
            }
        }
    }

    /// Splits an edge into one per face; the edge itself comes first in the list, then the others, the
    /// last made first.
    fn edge_separate_all(&mut self, e: EdgeId, copy_select: bool) -> Vec<EdgeId> {
        let mut edges = Vec::new();
        while self.edge_supports_separate(e) {
            edges.push(self.kernel_edge_separate(e, self.edges[e].l, copy_select));
        }
        edges.push(e);
        edges.reverse();
        edges
    }

    /// `BM_vert_separate`: splits a vertex along some of its edges. The vertices, the old one first.
    pub fn vert_separate(&mut self, v: VertId, e_in: &[EdgeId], copy_select: bool) -> Vec<VertId> {
        let mut edges_separate = Vec::new();
        for &e in e_in {
            if self.edge_supports_separate(e) {
                edges_separate.push(self.edge_separate_all(e, copy_select));
            }
        }
        let verts = self.kernel_vert_separate(v, copy_select);
        self.kernel_vert_separate_cleanup(edges_separate);
        verts
    }

    /// `BM_vert_separate_hflag`: splits a vertex along its edges with a flag.
    pub fn vert_separate_hflag(&mut self, v: VertId, hflag: u8, copy_select: bool) -> Vec<VertId> {
        let mut edges_separate: Vec<Vec<EdgeId>> = Vec::new();
        let mut e_first = self.verts[v].e;
        let mut e_iter = e_first;
        while e_iter.is_some() {
            if self.edges[e_iter].test(hflag) && self.edge_supports_separate(e_iter) {
                let is_first = edges_separate.is_empty();
                let edges = self.edge_separate_all(e_iter, copy_select);
                // So that the edges just made aren't visited.
                if is_first && let Some(&e) = edges.last() {
                    e_first = e;
                }
                edges_separate.push(edges);
            }
            e_iter = self.disk_edge_next(e_iter, v);
            if e_iter == e_first {
                break;
            }
        }
        let verts = self.kernel_vert_separate(v, copy_select);
        self.kernel_vert_separate_cleanup(edges_separate);
        verts
    }

    /// `BM_vert_separate_tested_edges`: moves the edges that pass `test` from `v_src` to `v_dst`.
    pub fn vert_separate_tested_edges(&mut self, v_dst: VertId, v_src: VertId, test: impl Fn(&Self, EdgeId) -> bool) {
        let edges: Vec<EdgeId> = self.edges_of_vert(v_src).filter(|&e| test(self, e)).collect();
        for e in edges.into_iter().rev() {
            self.disk_vert_replace(e, v_dst, v_src);
        }
    }

    /// `BM_edge_splice`: moves the faces of `e_src` to `e_dst`, which has the same vertices, and removes
    /// it.
    pub fn edge_splice(&mut self, e_dst: EdgeId, e_src: EdgeId) -> bool {
        let [v1, v2] = self.verts_of_edge(e_dst);
        if !self.edges[e_src].has_vert(v1) || !self.edges[e_src].has_vert(v2) {
            debug_assert!(false, "{e_dst:?} and {e_src:?} have different vertices");
            return false;
        }
        while let Some(l) = self.edges[e_src].l.opt() {
            self.radial_loop_remove(e_src, l);
            self.radial_loop_append(e_dst, l);
        }
        self.edge_kill(e_src);
        true
    }

    /// `bmesh_kernel_edge_separate`: gives a loop an edge of its own, which is returned.
    pub(crate) fn kernel_edge_separate(&mut self, e: EdgeId, l_sep: LoopId, copy_select: bool) -> EdgeId {
        if self.edge_is_boundary(e) {
            debug_assert!(false, "no cut is needed");
            return e;
        }
        if l_sep == self.edges[e].l {
            self.edges[e].l = self.loops[l_sep].radial_next;
        }
        let [v1, v2] = self.verts_of_edge(e);
        let e_new = self.edge_create(v1, v2, Some(e), NOP);
        self.radial_loop_remove(e, l_sep);
        self.radial_loop_append(e_new, l_sep);
        if copy_select {
            self.elem_select_copy(Elem::Edge(e_new), Elem::Edge(e));
        }
        e_new
    }

    /// `bmesh_kernel_unglue_region_make_vert`: cuts a face's corner loose from the rest. The corner's
    /// vertex, a new one if it was shared.
    pub(crate) fn kernel_unglue_region_make_vert(&mut self, l_sep: LoopId) -> VertId {
        let v_sep = self.loops[l_sep].v;
        let l_prev = self.loops[l_sep].prev;
        for l in [l_sep, l_prev] {
            let e = self.loops[l].e;
            if !self.edge_is_boundary(e) {
                self.kernel_edge_separate(e, l, false);
            }
        }
        let edges = [self.loops[l_sep].e, self.loops[l_prev].e];
        // As the original: it stops at the first edge that is one of the corner's own, which the disk
        // list always has.
        let mut e_iter = self.verts[v_sep].e;
        while !edges.contains(&e_iter) {
            e_iter = self.disk_edge_next(e_iter, v_sep);
            if e_iter == self.verts[v_sep].e {
                return v_sep;
            }
        }
        self.verts[v_sep].e = edges[0];
        let v_new = self.vert_create(self.verts[v_sep].co, Some(v_sep), NOP);
        for e in edges {
            self.edge_vert_swap(e, v_new, v_sep);
        }
        v_new
    }

    /// `bmesh_kernel_unglue_region_make_vert_multi`: as [`Self::kernel_unglue_region_make_vert`], for
    /// several corners at one vertex, which stay together.
    pub(crate) fn kernel_unglue_region_make_vert_multi(&mut self, loops: &[LoopId]) -> VertId {
        let Some(&first) = loops.first() else { return VertId::NONE };
        let v_sep = self.loops[first].v;
        for &l in loops {
            // The loops next to ours too: that makes finding edges to split simpler.
            let BMLoop { next, prev, .. } = self.loops[l];
            for l in [l, next, prev] {
                self.loops[l].api_enable(FLAG_WALK);
            }
            for l in [l, prev] {
                let e = self.loops[l].e;
                self.edges[e].api_enable(FLAG_WALK);
            }
        }

        let mut edges = Vec::new();
        let (mut is_mixed_edge_any, mut is_mixed_loop_any) = (false, false);
        let mut disk = EdgesOfVert::new(self, v_sep);
        while let Some(e) = disk.step(self) {
            if self.edges[e].api_test(FLAG_WALK) {
                let mixed = self.loops_of_edge(e).find(|&l| !self.loops[l].api_test(FLAG_WALK));
                if let Some(l) = mixed {
                    // A loop that isn't ours comes first, which says below that the edge is shared.
                    self.edges[e].l = l;
                    is_mixed_loop_any = true;
                }
                edges.push(e);
            } else {
                is_mixed_edge_any = true;
            }
        }

        let v_new = if is_mixed_loop_any || is_mixed_edge_any {
            let v_new = self.vert_create(self.verts[v_sep].co, Some(v_sep), NOP);
            for e in edges {
                self.edges[e].api_disable(FLAG_WALK);
                let edge = self.edges[e];
                if self.loops[edge.l].api_test(FLAG_WALK) {
                    self.disk_vert_replace(e, v_new, v_sep);
                } else {
                    let (v1, v2) = if edge.v1 == v_sep { (v_new, edge.v2) } else { (edge.v1, v_new) };
                    let e_new = self.edge_create(v1, v2, Some(e), NOP);
                    let mut radial = LoopsOfEdge::new(self, e);
                    while let Some(l) = radial.step(self) {
                        if self.loops[l].api_test(FLAG_WALK) {
                            self.radial_loop_remove(e, l);
                            self.radial_loop_append(e_new, l);
                        }
                    }
                }
            }
            v_new
        } else {
            v_sep
        };

        for &l in loops {
            self.loops[l].v = v_new;
            let BMLoop { next, prev, .. } = self.loops[l];
            for l in [l, prev, next] {
                self.loops[l].api_disable(FLAG_WALK);
            }
            for l in [prev, l] {
                let e = self.loops[l].e;
                self.edges[e].api_disable(FLAG_WALK);
            }
        }
        v_new
    }

    /// `bmesh_edge_vert_swap__recursive`.
    fn edge_vert_swap_recursive(&mut self, e: EdgeId, v_dst: VertId, v_src: VertId) {
        self.disk_vert_replace(e, v_dst, v_src);
        let mut radial = LoopsOfEdge::new(self, e);
        while let Some(l) = radial.step(self) {
            let BMLoop { v, next, prev, .. } = self.loops[l];
            if v == v_src {
                self.loops[l].v = v_dst;
                let e_prev = self.loops[prev].e;
                if self.edges[e_prev].has_vert(v_src) {
                    self.edge_vert_swap_recursive(e_prev, v_dst, v_src);
                }
            } else if self.loops[next].v == v_src {
                self.loops[next].v = v_dst;
                let e_next = self.loops[next].e;
                if self.edges[e_next].has_vert(v_src) {
                    self.edge_vert_swap_recursive(e_next, v_dst, v_src);
                }
            }
        }
    }

    /// `bmesh_kernel_unglue_region_make_vert_multi_isolated`: gives the fan of faces a loop is in a
    /// vertex of its own.
    pub(crate) fn kernel_unglue_region_make_vert_multi_isolated(&mut self, l_sep: LoopId) -> VertId {
        let BMLoop { v, e, .. } = self.loops[l_sep];
        let v_new = self.vert_create(self.verts[v].co, Some(v), NOP);
        self.edge_vert_swap_recursive(e, v_new, v);
        v_new
    }

    /// `bmesh_face_swap_data`: exchanges the loops and settings of two faces; custom data, indices
    /// and tool flags stay.
    pub(crate) fn face_swap_data(&mut self, f_a: FaceId, f_b: FaceId) {
        for (from, to) in [(f_a, f_b), (f_b, f_a)] {
            let loops: Vec<LoopId> = self.loops_of_face(from).collect();
            for l in loops {
                self.loops[l].f = to;
            }
        }
        let (a, b) = (self.faces[f_a], self.faces[f_b]);
        self.faces[f_a] = b;
        self.faces[f_b] = a;
        self.faces[f_a].head.index = a.head.index;
        self.faces[f_b].head.index = b.head.index;
    }

    /// A new element has no tool flags, in the running operator and those that called it.
    fn clear_tool_flags(&mut self, ele: Elem) {
        for layer in self.toolflags_below.iter_mut().chain(std::iter::once(&mut self.toolflags)) {
            match ele {
                Elem::Vert(v) => clear_flag(&mut layer.verts, v.slot()),
                Elem::Edge(e) => clear_flag(&mut layer.edges, e.slot()),
                Elem::Face(f) => clear_flag(&mut layer.faces, f.slot()),
                Elem::Loop(_) => {}
            }
        }
    }

    /// Exchanges the tool flags of two faces, also those of the operators that called the running one.
    pub(crate) fn faces_swap_oflags(&mut self, a: FaceId, b: FaceId) {
        let n = self.faces.places();
        for layer in self.toolflags_below.iter_mut().chain(std::iter::once(&mut self.toolflags)) {
            if layer.faces.len() < n {
                layer.faces.resize(n, 0);
            }
            if a.slot() < n && b.slot() < n {
                layer.faces.swap(a.slot(), b.slot());
            }
        }
    }

    /// `BM_elem_select_copy`: selects `dst` as `src` is.
    pub fn elem_select_copy(&mut self, dst: Elem, src: Elem) {
        let selected = self.elem_flag_test(src, BM_ELEM_SELECT);
        if selected != self.elem_flag_test(dst, BM_ELEM_SELECT) {
            self.elem_select_set(dst, selected);
        }
    }
}

/// `BKE_mesh_mdisp_flip`: turns a corner's displacement grid for a face that is turned round.
fn mdisp_flip(md: &mut MDisps, flip_heights: bool) {
    let sides = (md.disps.len() as f64).sqrt() as usize;
    let turn = |co: [f32; 3]| [co[1], co[0], if flip_heights { -co[2] } else { co[2] }];
    for x in 0..sides {
        for y in 0..x {
            let (i, k) = (y * sides + x, x * sides + y);
            if let (Some(&a), Some(&b)) = (md.disps.get(i), md.disps.get(k)) {
                for (at, co) in [(i, turn(b)), (k, turn(a))] {
                    if let Some(d) = md.disps.get_mut(at) {
                        *d = co;
                    }
                }
            }
        }
        if let Some(d) = md.disps.get_mut(x * sides + x) {
            *d = turn(*d);
        }
    }
}
