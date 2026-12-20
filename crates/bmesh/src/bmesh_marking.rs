// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/intern/bmesh_marking.cc (v5.3.1).

//! Selecting and hiding: single elements with what belongs to them, carrying the selection over
//! between vertices, edges and faces by the select mode, and the selection history.

use crate::bmesh_class::{
    BM_EDGE, BM_ELEM_HIDDEN, BM_ELEM_SELECT, BM_FACE, BM_THREAD_LIMIT, BM_VERT, BMEdge, BMFace, BMesh, EdgeId, Elem,
    Element, FLAG_OVERLAP, FaceId, LoopId, Pool, SCE_SELECT_EDGE, SCE_SELECT_FACE, SCE_SELECT_VERTEX, VertId,
};
use crate::bmesh_iterators::{Cursor, LoopsOfFace};
use blenlib::math_vector::{add_v3, cross_v3, mid, normalize_v3, sub_v3};
use rayon::prelude::*;
use rustc_hash::FxHashMap;

fn count_selected<T: Element>(pool: &Pool<T>) -> i32 {
    let selected = |e: &&T| e.head().htype != 0 && e.head().hflag & BM_ELEM_SELECT != 0;
    let n = if pool.len() < BM_THREAD_LIMIT {
        pool.items().iter().filter(selected).count()
    } else {
        pool.items().par_iter().filter(selected).count()
    };
    i32::try_from(n).unwrap_or(i32::MAX)
}

/// Runs `f`, which gives the change of a count, over all places of an arena.
fn flush<T: Element>(items: &mut [T], len: usize, f: impl Fn(&mut T) -> i32 + Sync + Send) -> i32 {
    let used = |e: &mut T| if e.head().htype == 0 { 0 } else { f(e) };
    if len < BM_THREAD_LIMIT { items.iter_mut().map(used).sum() } else { items.par_iter_mut().map(used).sum() }
}

impl BMesh {
    /// `recount_totvertsel`.
    fn recount_totvertsel(&mut self) {
        self.totvertsel = count_selected(&self.verts);
    }

    fn recount_totedgesel(&mut self) {
        self.totedgesel = count_selected(&self.edges);
    }

    fn recount_totfacesel(&mut self) {
        self.totfacesel = count_selected(&self.faces);
    }

    /// `bm_vert_is_edge_select_any_other`.
    fn vert_is_edge_select_any_other(&self, v: VertId, e_first: EdgeId) -> bool {
        self.edges_of_vert(v).any(|e| e != e_first && self.edges[e].test(BM_ELEM_SELECT))
    }

    /// `bm_edge_is_face_select_any_other`.
    fn edge_is_face_select_any_other(&self, l_first: LoopId) -> bool {
        self.loops_of_loop(l_first).any(|l| self.faces[self.loops[l].f].test(BM_ELEM_SELECT))
    }

    /// `BM_mesh_select_mode_clean_ex`: leaves only what the select mode selects, and what belongs to it.
    pub fn select_mode_clean_ex(&mut self, selectmode: i16) {
        if selectmode & SCE_SELECT_VERTEX != 0 {
            return;
        }
        if self.totvertsel != 0 {
            self.verts.iter_mut().for_each(|v| v.disable(BM_ELEM_SELECT));
            self.totvertsel = 0;
        }
        if selectmode & SCE_SELECT_EDGE != 0 {
            if self.totedgesel != 0 {
                let selected: Vec<EdgeId> = self.edges.ids().filter(|&e| self.edges[e].test(BM_ELEM_SELECT)).collect();
                for e in selected {
                    self.verts_of_edge(e).into_iter().for_each(|v| self.vert_select_set(v, true));
                }
            }
        } else if selectmode & SCE_SELECT_FACE != 0 {
            if self.totedgesel != 0 {
                self.edges.iter_mut().for_each(|e| e.disable(BM_ELEM_SELECT));
                self.totedgesel = 0;
            }
            if self.totfacesel != 0 {
                let selected: Vec<FaceId> = self.faces.ids().filter(|&f| self.faces[f].test(BM_ELEM_SELECT)).collect();
                for f in selected {
                    let mut loops = LoopsOfFace::new(self, f);
                    while let Some(l) = loops.step(self) {
                        self.edge_select_set(self.loops[l].e, true);
                    }
                }
            }
        }
    }

    /// `bm_mesh_select_mode_flush_vert_to_edge`.
    fn select_flush_vert_to_edge(&mut self) {
        let (verts, len) = (&self.verts, self.edges.len());
        self.totedgesel += flush(self.edges.items_mut(), len, |e: &mut BMEdge| {
            let was = e.test(BM_ELEM_SELECT);
            let is = !e.test(BM_ELEM_HIDDEN) && verts[e.v1].test(BM_ELEM_SELECT) && verts[e.v2].test(BM_ELEM_SELECT);
            e.set(BM_ELEM_SELECT, is);
            i32::from(is) - i32::from(was)
        });
    }

    /// `bm_mesh_select_mode_flush_edge_to_face`.
    fn select_flush_edge_to_face(&mut self) {
        let (edges, loops, len) = (&self.edges, &self.loops, self.faces.len());
        self.totfacesel += flush(self.faces.items_mut(), len, |f: &mut BMFace| {
            let was = f.test(BM_ELEM_SELECT);
            let all = || {
                let mut l = f.l_first;
                loop {
                    if !edges[loops[l].e].test(BM_ELEM_SELECT) {
                        return false;
                    }
                    l = loops[l].next;
                    if l == f.l_first || l.is_none() {
                        return true;
                    }
                }
            };
            let is = !f.test(BM_ELEM_HIDDEN) && all();
            f.set(BM_ELEM_SELECT, is);
            i32::from(is) - i32::from(was)
        });
    }

    /// `bm_mesh_select_mode_flush_edge_to_vert`.
    fn select_flush_edge_to_vert(&mut self) {
        let visible: Vec<(EdgeId, bool)> = self
            .edges
            .ids()
            .filter(|&e| !self.edges[e].test(BM_ELEM_HIDDEN))
            .map(|e| (e, self.edges[e].test(BM_ELEM_SELECT)))
            .collect();
        for select in [false, true] {
            for &(e, _) in visible.iter().filter(|x| x.1 == select) {
                self.verts_of_edge(e).into_iter().for_each(|v| self.vert_select_set(v, select));
            }
        }
    }

    /// `bm_mesh_select_mode_flush_face_to_vert_and_edge`.
    fn select_flush_face_to_vert_and_edge(&mut self) {
        let visible: Vec<(FaceId, bool)> = self
            .faces
            .ids()
            .filter(|&f| !self.faces[f].test(BM_ELEM_HIDDEN))
            .map(|f| (f, self.faces[f].test(BM_ELEM_SELECT)))
            .collect();
        for select in [false, true] {
            for &(f, _) in visible.iter().filter(|x| x.1 == select) {
                let mut loops = LoopsOfFace::new(self, f);
                while let Some(l) = loops.step(self) {
                    self.vert_select_set(self.loops[l].v, select);
                    self.edge_select_set_noflush(self.loops[l].e, select);
                }
            }
        }
    }

    /// `BM_mesh_select_mode_flush_ex`: selects edges and faces by what the select mode selects; with
    /// `flush_down` first vertices and edges by the edges or faces.
    pub fn select_mode_flush_ex(&mut self, selectmode: i16, flush_down: bool) {
        if flush_down && selectmode & SCE_SELECT_VERTEX == 0 {
            if selectmode & SCE_SELECT_EDGE != 0 {
                self.select_flush_edge_to_vert();
            } else if selectmode & SCE_SELECT_FACE != 0 {
                self.select_flush_face_to_vert_and_edge();
            }
        }
        if selectmode & SCE_SELECT_VERTEX != 0 {
            self.select_flush_vert_to_edge();
        }
        if selectmode & (SCE_SELECT_VERTEX | SCE_SELECT_EDGE) != 0 {
            self.select_flush_edge_to_face();
        }
        self.select_history_validate();
        self.recount_totvertsel();
        self.recount_totedgesel();
        self.recount_totfacesel();
    }

    /// `BM_mesh_select_mode_flush`.
    pub fn select_mode_flush(&mut self) {
        self.select_mode_flush_ex(self.selectmode, false);
    }

    /// `BM_mesh_select_flush_from_verts`.
    pub fn select_flush_from_verts(&mut self, select: bool) {
        let edges: Vec<EdgeId> = self.edges.ids().filter(|&e| !self.edges[e].test(BM_ELEM_HIDDEN)).collect();
        if select {
            for e in edges {
                if self.verts_of_edge(e).into_iter().all(|v| self.verts[v].test(BM_ELEM_SELECT)) {
                    self.edges[e].enable(BM_ELEM_SELECT);
                }
            }
            let faces: Vec<FaceId> = self
                .faces
                .ids()
                .filter(|&f| !self.faces[f].test(BM_ELEM_HIDDEN))
                .filter(|&f| self.verts_of_face(f).all(|v| self.verts[v].test(BM_ELEM_SELECT)))
                .collect();
            for f in faces {
                self.faces[f].enable(BM_ELEM_SELECT);
            }
        } else {
            for e in edges {
                if !self.verts_of_edge(e).into_iter().all(|v| self.verts[v].test(BM_ELEM_SELECT)) {
                    self.edges[e].disable(BM_ELEM_SELECT);
                }
                if !self.edges[e].test(BM_ELEM_SELECT) {
                    let faces: Vec<FaceId> = self.faces_of_edge(e).collect();
                    for f in faces {
                        self.faces[f].disable(BM_ELEM_SELECT);
                    }
                }
            }
            self.select_history_validate();
        }
        self.recount_totvertsel();
        self.recount_totedgesel();
        self.recount_totfacesel();
    }

    /// `BM_vert_select_set`.
    pub fn vert_select_set(&mut self, v: VertId, select: bool) {
        let vert = &mut self.verts[v];
        if !vert.test(BM_ELEM_HIDDEN) && vert.test(BM_ELEM_SELECT) != select {
            vert.set(BM_ELEM_SELECT, select);
            self.totvertsel += if select { 1 } else { -1 };
        }
    }

    /// `BM_edge_select_set`: selects an edge and its vertices, or deselects it and those no other
    /// selected edge has (all of them in vertex select mode).
    pub fn edge_select_set(&mut self, e: EdgeId, select: bool) {
        if self.edges[e].test(BM_ELEM_HIDDEN) {
            return;
        }
        self.edge_select_set_noflush(e, select);
        for v in self.verts_of_edge(e) {
            if select || self.selectmode & SCE_SELECT_VERTEX != 0 || !self.vert_is_edge_select_any_other(v, e) {
                self.vert_select_set(v, select);
            }
        }
    }

    /// `BM_face_select_set`: selects a face with its edges and vertices, or deselects it and what no
    /// other selected element needs.
    pub fn face_select_set(&mut self, f: FaceId, select: bool) {
        if self.faces[f].test(BM_ELEM_HIDDEN) {
            return;
        }
        self.face_select_set_noflush(f, select);
        let loops: Vec<(LoopId, VertId, EdgeId)> =
            self.loops_of_face(f).map(|l| (l, self.loops[l].v, self.loops[l].e)).collect();
        if select {
            for (_, v, e) in loops {
                self.vert_select_set(v, true);
                self.edge_select_set(e, true);
            }
        } else if self.selectmode & SCE_SELECT_VERTEX != 0 {
            for (_, v, e) in loops {
                self.vert_select_set(v, false);
                self.edge_select_set_noflush(e, false);
            }
        } else {
            for &(l, _, e) in &loops {
                if self.selectmode & SCE_SELECT_EDGE != 0 || !self.edge_is_face_select_any_other(l) {
                    self.edge_select_set_noflush(e, false);
                }
            }
            for (_, v, e) in loops {
                if !self.vert_is_edge_select_any_other(v, e) {
                    self.vert_select_set(v, false);
                }
            }
        }
    }

    /// `BM_edge_select_set_noflush`.
    pub fn edge_select_set_noflush(&mut self, e: EdgeId, select: bool) {
        let edge = &mut self.edges[e];
        if !edge.test(BM_ELEM_HIDDEN) && edge.test(BM_ELEM_SELECT) != select {
            edge.set(BM_ELEM_SELECT, select);
            self.totedgesel += if select { 1 } else { -1 };
        }
    }

    /// `BM_face_select_set_noflush`.
    pub fn face_select_set_noflush(&mut self, f: FaceId, select: bool) {
        let face = &mut self.faces[f];
        if !face.test(BM_ELEM_HIDDEN) && face.test(BM_ELEM_SELECT) != select {
            face.set(BM_ELEM_SELECT, select);
            self.totfacesel += if select { 1 } else { -1 };
        }
    }

    /// `BM_elem_select_set`.
    pub fn elem_select_set(&mut self, ele: Elem, select: bool) {
        match ele {
            Elem::Vert(v) => self.vert_select_set(v, select),
            Elem::Edge(e) => self.edge_select_set(e, select),
            Elem::Face(f) => self.face_select_set(f, select),
            Elem::Loop(_) => debug_assert!(false, "loops aren't selected"),
        }
    }

    /// `BM_mesh_select_mode_set`.
    pub fn select_mode_set(&mut self, selectmode: i16) {
        self.selectmode = selectmode;
        if selectmode & SCE_SELECT_VERTEX != 0 {
        } else if selectmode & SCE_SELECT_EDGE != 0 {
            let edges: Vec<EdgeId> = self.edges.ids().filter(|&e| self.edges[e].test(BM_ELEM_SELECT)).collect();
            edges.into_iter().for_each(|e| self.edge_select_set(e, true));
        } else if selectmode & SCE_SELECT_FACE != 0 {
            let faces: Vec<FaceId> = self.faces.ids().filter(|&f| self.faces[f].test(BM_ELEM_SELECT)).collect();
            faces.into_iter().for_each(|f| self.face_select_set(f, true));
        } else {
            return;
        }
        self.select_mode_flush();
    }

    /// `BM_editselection_center`.
    #[must_use]
    pub fn editselection_center(&self, ele: Elem) -> [f32; 3] {
        match ele {
            Elem::Vert(v) => self.verts[v].co,
            Elem::Edge(e) => mid(self.verts[self.edges[e].v1].co, self.verts[self.edges[e].v2].co),
            Elem::Face(f) => self.face_calc_center_median(f),
            Elem::Loop(l) => self.loop_co(l),
        }
    }

    /// `BM_editselection_normal`.
    #[must_use]
    pub fn editselection_normal(&self, ele: Elem) -> [f32; 3] {
        match ele {
            Elem::Vert(v) => self.verts[v].no,
            Elem::Edge(e) => {
                let (v1, v2) = (self.verts[self.edges[e].v1], self.verts[self.edges[e].v2]);
                let plane = sub_v3(v2.co, v1.co);
                normalize_v3(cross_v3(plane, cross_v3(add_v3(v1.no, v2.no), plane))).0
            }
            Elem::Face(f) => self.faces[f].no,
            Elem::Loop(_) => [0.0; 3],
        }
    }

    /// `BM_editselection_plane`: an axis across the entry of the selection history at `i`.
    #[must_use]
    pub fn editselection_plane(&self, i: usize) -> [f32; 3] {
        let plane = match self.selected.get(i).copied() {
            Some(Elem::Vert(v)) => {
                let vert = self.verts[v];
                match i.checked_sub(1).and_then(|i| self.selected.get(i)) {
                    Some(&prev) => sub_v3(self.editselection_center(prev), vert.co),
                    None => {
                        // Any axis that isn't the normal.
                        let vec = if vert.no[0] < 0.5 {
                            [1.0, 0.0, 0.0]
                        } else if vert.no[1] < 0.5 {
                            [0.0, 1.0, 0.0]
                        } else {
                            [0.0, 0.0, 1.0]
                        };
                        cross_v3(vert.no, vec)
                    }
                }
            }
            Some(Elem::Edge(e)) => {
                let edge = self.edges[e];
                if self.edge_is_boundary(e) {
                    let (v1, v2) = self.edge_ordered_verts(e);
                    sub_v3(self.verts[v1].co, self.verts[v2].co)
                } else {
                    let (co1, co2) = (self.verts[edge.v1].co, self.verts[edge.v2].co);
                    if co2[1] > co1[1] { sub_v3(co2, co1) } else { sub_v3(co1, co2) }
                }
            }
            Some(Elem::Face(f)) => return self.face_calc_tangent_auto(f),
            _ => return [0.0; 3],
        };
        normalize_v3(plane).0
    }

    /// `BM_select_history_check`.
    #[must_use]
    pub fn select_history_check(&self, ele: Elem) -> bool {
        self.selected.contains(&ele)
    }

    /// `BM_select_history_remove`.
    pub fn select_history_remove(&mut self, ele: Elem) -> bool {
        if self.selected.is_empty() {
            return false;
        }
        let at = self.selected.iter().position(|&s| s == ele);
        at.map(|i| self.selected.remove(i)).is_some()
    }

    /// `BM_select_history_store`.
    pub fn select_history_store(&mut self, ele: Elem) {
        if !self.select_history_check(ele) {
            self.selected.push(ele);
        }
    }

    /// `BM_select_history_clear`.
    pub fn select_history_clear(&mut self) {
        self.selected.clear();
    }

    /// `BM_select_history_validate`: forgets what isn't selected.
    pub fn select_history_validate(&mut self) {
        let mut selected = std::mem::take(&mut self.selected);
        selected.retain(|&ele| self.elem_flag_test(ele, BM_ELEM_SELECT));
        self.selected = selected;
    }

    /// `BM_select_history_active_get`: the active element.
    #[must_use]
    pub fn select_history_active_get(&self) -> Option<Elem> {
        let face = self.active_face_get(false, true).map(Elem::Face);
        match self.selected.last() {
            Some(&Elem::Face(f)) => face.or(Some(Elem::Face(f))),
            Some(&ele) => Some(ele),
            None => face,
        }
    }

    /// `BM_mesh_active_face_get`: the active face, else with `sloppy` the one selected last
    /// or any selected one.
    #[must_use]
    pub fn active_face_get(&self, sloppy: bool, selected: bool) -> Option<FaceId> {
        let test = |f: FaceId| !selected || self.faces[f].test(BM_ELEM_SELECT);
        if let Some(f) = self.act_face.opt()
            && test(f)
        {
            return Some(f);
        }
        if !sloppy {
            return None;
        }
        let in_history = self
            .selected
            .iter()
            .rev()
            .filter_map(|s| s.face())
            .find(|&f| !self.faces[f].test(BM_ELEM_HIDDEN) && test(f));
        in_history.or_else(|| self.faces.ids().find(|&f| self.faces[f].test(BM_ELEM_SELECT)))
    }

    /// `BM_select_history_merge_from_targetmap`: the history follows elements that are merged into
    /// others.
    pub fn select_history_merge_from_targetmap(&mut self, map: &FxHashMap<Elem, Elem>, use_chain: bool) {
        for i in 0..self.selected.len() {
            let Some(&ele) = self.selected.get(i) else { break };
            self.head_mut(ele).api_flag |= FLAG_OVERLAP;
            let mut dst = ele;
            while let Some(&next) = map.get(&dst) {
                dst = next;
                if dst == ele || !use_chain {
                    break;
                }
            }
            if let Some(s) = self.selected.get_mut(i) {
                *s = dst;
            }
        }
        // Once each.
        let mut selected = std::mem::take(&mut self.selected);
        selected.retain(|&ele| {
            let head = self.head_mut(ele);
            let first = head.api_flag & FLAG_OVERLAP != 0;
            head.api_flag &= !FLAG_OVERLAP;
            first
        });
        self.selected = selected;
    }

    /// Every element of some kinds.
    fn elems_of(&self, htype: u8) -> Vec<Elem> {
        let mut out = Vec::new();
        if htype & BM_VERT != 0 {
            out.extend(self.verts.ids().map(Elem::Vert));
        }
        if htype & BM_EDGE != 0 {
            out.extend(self.edges.ids().map(Elem::Edge));
        }
        if htype & BM_FACE != 0 {
            out.extend(self.faces.ids().map(Elem::Face));
        }
        out
    }

    /// `BM_mesh_elem_hflag_disable_test`.
    pub fn elem_hflag_disable_test(
        &mut self,
        htype: u8,
        hflag: u8,
        respecthide: bool,
        overwrite: bool,
        hflag_test: u8,
    ) {
        if hflag & BM_ELEM_SELECT != 0 {
            self.select_history_clear();
        }
        if htype == BM_VERT | BM_EDGE | BM_FACE && hflag == BM_ELEM_SELECT && !respecthide && hflag_test == 0 {
            self.verts.iter_mut().for_each(|v| v.disable(BM_ELEM_SELECT));
            self.edges.iter_mut().for_each(|e| e.disable(BM_ELEM_SELECT));
            self.faces.iter_mut().for_each(|f| f.disable(BM_ELEM_SELECT));
            (self.totvertsel, self.totedgesel, self.totfacesel) = (0, 0, 0);
            return;
        }
        self.elem_hflag_set_test(htype, hflag, respecthide, overwrite, hflag_test, false);
    }

    /// `BM_mesh_elem_hflag_enable_test`.
    pub fn elem_hflag_enable_test(&mut self, htype: u8, hflag: u8, respecthide: bool, overwrite: bool, hflag_test: u8) {
        self.elem_hflag_set_test(htype, hflag, respecthide, overwrite, hflag_test, true);
    }

    /// Sets flags of the elements with `hflag_test` to `value`, and with `overwrite` those of the others
    /// to the opposite.
    fn elem_hflag_set_test(
        &mut self,
        htype: u8,
        hflag: u8,
        respecthide: bool,
        overwrite: bool,
        hflag_test: u8,
        value: bool,
    ) {
        for ele in self.elems_of(htype) {
            if respecthide && self.elem_flag_test(ele, BM_ELEM_HIDDEN) {
                continue;
            }
            let on = if hflag_test == 0 || self.elem_flag_test(ele, hflag_test) {
                value
            } else if overwrite {
                !value
            } else {
                continue;
            };
            if hflag & BM_ELEM_SELECT != 0 {
                self.elem_select_set(ele, on);
            }
            // A hidden element can't be selected; deselecting it clears the flag all the same.
            self.elem_flag_set(ele, if on { hflag & !BM_ELEM_SELECT } else { hflag }, on);
        }
    }

    /// `BM_mesh_elem_hflag_disable_all`.
    pub fn elem_hflag_disable_all(&mut self, htype: u8, hflag: u8, respecthide: bool) {
        self.elem_hflag_disable_test(htype, hflag, respecthide, false, 0);
    }

    /// `BM_mesh_elem_hflag_enable_all`.
    pub fn elem_hflag_enable_all(&mut self, htype: u8, hflag: u8, respecthide: bool) {
        self.elem_hflag_enable_test(htype, hflag, respecthide, false, 0);
    }

    /// `vert_flush_hide_set`: a vertex without a visible edge is hidden.
    fn vert_flush_hide_set(&mut self, v: VertId) {
        let visible = self.edges_of_vert(v).any(|e| !self.edges[e].test(BM_ELEM_HIDDEN));
        self.verts[v].set(BM_ELEM_HIDDEN, !visible);
    }

    /// `edge_flush_hide_set`.
    fn edge_flush_hide_set(&mut self, e: EdgeId) {
        let visible = self.faces_of_edge(e).any(|f| !self.faces[f].test(BM_ELEM_HIDDEN));
        self.edges[e].set(BM_ELEM_HIDDEN, !visible);
    }

    /// `BM_vert_hide_set`: hides or shows a vertex with its edges and faces.
    pub fn vert_hide_set(&mut self, v: VertId, hide: bool) {
        self.verts[v].set(BM_ELEM_HIDDEN, hide);
        let edges: Vec<EdgeId> = self.edges_of_vert(v).collect();
        for e in edges {
            self.edges[e].set(BM_ELEM_HIDDEN, hide);
            let faces: Vec<FaceId> = self.faces_of_edge(e).collect();
            for f in faces {
                self.faces[f].set(BM_ELEM_HIDDEN, hide);
            }
        }
    }

    /// `BM_edge_hide_set`.
    pub fn edge_hide_set(&mut self, e: EdgeId, hide: bool) {
        let faces: Vec<FaceId> = self.faces_of_edge(e).collect();
        for f in faces {
            self.faces[f].set(BM_ELEM_HIDDEN, hide);
        }
        self.edges[e].set(BM_ELEM_HIDDEN, hide);
        for v in self.verts_of_edge(e) {
            if hide {
                self.vert_flush_hide_set(v);
            } else {
                self.verts[v].disable(BM_ELEM_HIDDEN);
            }
        }
    }

    /// `BM_face_hide_set`.
    pub fn face_hide_set(&mut self, f: FaceId, hide: bool) {
        self.faces[f].set(BM_ELEM_HIDDEN, hide);
        let loops: Vec<(VertId, EdgeId)> = self.loops_of_face(f).map(|l| (self.loops[l].v, self.loops[l].e)).collect();
        if hide {
            loops.iter().for_each(|&(_, e)| self.edge_flush_hide_set(e));
            loops.iter().for_each(|&(v, _)| self.vert_flush_hide_set(v));
        } else {
            for (v, e) in loops {
                self.edges[e].disable(BM_ELEM_HIDDEN);
                self.verts[v].disable(BM_ELEM_HIDDEN);
            }
        }
    }

    /// `BM_elem_hide_set`: hides or shows an element; what is hidden is deselected first.
    pub fn elem_hide_set(&mut self, ele: Elem, hide: bool) {
        if hide {
            self.elem_select_set(ele, false);
        }
        match ele {
            Elem::Vert(v) => self.vert_hide_set(v, hide),
            Elem::Edge(e) => self.edge_hide_set(e, hide),
            Elem::Face(f) => self.face_hide_set(f, hide),
            Elem::Loop(_) => {}
        }
    }
}
