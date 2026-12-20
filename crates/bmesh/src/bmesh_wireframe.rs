// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/tools/bmesh_wireframe.cc (v5.3.1).

//! Turns the edges of faces into bars.

use crate::array::Array;
use crate::bmesh_class::{
    BM_EDGE, BM_ELEM_TAG, BM_FACE, BM_LOOP, BM_VERT, BMesh, EdgeId, ElemId, FaceId, LoopId, VertId,
};
use crate::bmesh_core::NOP;
use crate::bmesh_iterators::{Cursor, LoopsOfFace};
use crate::customdata::{CdType, LayerData};
use crate::math_extra::{Float3, shell_angle_to_dist};
use blenlib::math_vector::{
    add_v3, angle_on_axis_v3v3_v3, cross_v3, dot_v3, madd_v3_fl, negate_v3, normalize_v3, sub_v3,
};

/// The settings of [`BMesh::wireframe`].
#[derive(Clone, Copy, Debug)]
pub struct WireframeParams {
    /// How thick the bars are.
    pub offset: f32,
    /// Where they are: -1 inside, 1 outside.
    pub offset_fac: f32,
    /// The least a vertex group leaves of the thickness.
    pub offset_fac_vg: f32,
    /// Removes the faces.
    pub use_replace: bool,
    /// Bars along open edges too.
    pub use_boundary: bool,
    pub use_even_offset: bool,
    pub use_relative_offset: bool,
    pub use_crease: bool,
    pub crease_weight: f32,
    /// The vertex group that scales the thickness.
    pub defgrp_index: Option<u32>,
    pub defgrp_invert: bool,
    pub mat_offset: i16,
    pub mat_max: i16,
    /// Only faces with `BM_ELEM_TAG`.
    pub use_tag: bool,
}

/// `bm_edge_tag_faceloop`.
fn edge_tag_faceloop(bm: &BMesh, e: EdgeId) -> Option<LoopId> {
    bm.loops_of_edge(e).find(|&l| bm.faces[bm.loops[l].f].test(BM_ELEM_TAG))
}

/// `bm_vert_boundary_tangent`: the way into the face from a vertex on an open edge, the face's normal
/// there, and the next vertices along the open edges if there are two.
fn vert_boundary_tangent(bm: &BMesh, v: VertId) -> (Float3, Float3, Option<(VertId, VertId)>) {
    let co = |v: VertId| bm.verts[v].co;
    let mut open = bm.edges_of_vert(v).filter(|&e| bm.edges[e].test(BM_ELEM_TAG));
    let (e_a, e_b) = (open.next(), open.next());
    let Some((e_a, l_a)) = e_a.and_then(|e| Some((e, edge_tag_faceloop(bm, e)?))) else {
        return ([0.0; 3], [0.0; 3], None);
    };
    let v_a = bm.edges[e_a].other_vert(v);
    let f_no = |l: LoopId| bm.faces[bm.loops[l].f].no;
    let mut tangent = bm.edge_calc_face_tangent(l_a);
    let (no_face, no_edge, others);
    if let Some((e_b, l_b)) = e_b.and_then(|e| Some((e, edge_tag_faceloop(bm, e)?))) {
        let v_b = bm.edges[e_b].other_vert(v);
        no_face = normalize_v3(add_v3(f_no(l_a), f_no(l_b))).0;
        let (dir_a, dir_b) = (normalize_v3(sub_v3(co(v), co(v_a))).0, normalize_v3(sub_v3(co(v_b), co(v))).0);
        no_edge = add_v3(dir_a, dir_b);
        tangent = add_v3(tangent, bm.edge_calc_face_tangent(l_b));
        others = Some((v_a, v_b));
    } else {
        no_face = f_no(l_a);
        no_edge = sub_v3(co(v), co(v_a));
        others = None;
    }
    let no = normalize_v3(cross_v3(no_edge, no_face)).0;
    (if dot_v3(no, tangent) > 0.0 { negate_v3(no) } else { no }, no_face, others)
}

/// `bm_loop_is_radial_boundary`: no other tagged face is at the edge.
fn loop_is_radial_boundary(bm: &BMesh, l: LoopId) -> bool {
    bm.radial(l).skip(1).all(|l| !bm.faces[bm.loops[l].f].test(BM_ELEM_TAG))
}

/// What a vertex turned into.
#[derive(Clone, Copy, Debug, Default)]
struct VertSides {
    neg: VertId,
    pos: VertId,
    boundary: VertId,
}

impl BMesh {
    /// `BKE_defvert_find_weight`: how much a vertex belongs to a vertex group.
    pub(crate) fn defvert_find_weight(&self, layer: usize, v: VertId, group: u32) -> f32 {
        let Some(LayerData::DeformVert(values)) = self.vdata.layers.get(layer).map(|l| &l.data) else { return 0.0 };
        let weights = values.get(v.slot()).map_or(&[][..], |w| w);
        weights.iter().find(|w| w.def_nr == group).map_or(0.0, |w| w.weight)
    }

    /// Adds a side of a bar: its first edge is along `l` or the other way round; the corners get the
    /// data of `l`'s corner and the next one's.
    fn wireframe_quad(&mut self, verts: [VertId; 4], f_src: FaceId, from: [LoopId; 2], p: &WireframeParams) {
        let f_new = self.face_create_quad_tri(&verts, Some(f_src), NOP);
        let f = &mut self.faces[f_new];
        if p.mat_offset != 0 {
            f.mat_nr = f.mat_nr.saturating_add(p.mat_offset).clamp(0, p.mat_max);
        }
        f.enable(BM_ELEM_TAG);
        let l1 = f.l_first;
        let (l2, l4) = (self.loops[l1].next, self.loops[l1].prev);
        let [first, second] = from;
        self.loop_attrs_copy(first, l1);
        self.loop_attrs_copy(first, l4);
        self.loop_attrs_copy(second, l2);
        self.loop_attrs_copy(second, self.loops[l2].next);
    }

    /// `BM_mesh_wireframe`: gives every edge of the faces four sides. New faces are tagged.
    pub fn wireframe(&mut self, p: &WireframeParams) {
        let ofs_orig = -(((-p.offset_fac + 1.0) * 0.5) * p.offset);
        let ofs_new = p.offset + ofs_orig;
        let ofs_mid = (ofs_orig + ofs_new) / 2.0;
        let inset = p.offset / 2.0;
        let dvert = p.defgrp_index.and_then(|g| Some((self.vdata.layer_index(CdType::DeformVert)?, g)));
        let use_relfac = p.use_relative_offset || dvert.is_some();
        let crease = p.use_crease.then(|| self.data_layer_ensure_named(BM_EDGE, CdType::Float, "crease_edge"));

        let verts_src: Vec<VertId> = self.verts.ids().collect();
        for (i, &v) in verts_src.iter().enumerate() {
            self.verts[v].set_index(i);
            self.verts[v].disable(BM_ELEM_TAG);
        }
        self.elem_index_dirty &= !BM_VERT;
        let faces: Vec<FaceId> = self.faces.ids().collect();
        for (i, &f) in faces.iter().enumerate() {
            self.faces[f].set_index(i);
            if !p.use_tag {
                // One after another, as the open edges below see only the tags set so far.
                self.faces[f].enable(BM_ELEM_TAG);
            } else if !self.faces[f].test(BM_ELEM_TAG) {
                continue;
            }
            let mut loops = LoopsOfFace::new(self, f);
            while let Some(l) = loops.step(self) {
                let this = self.loops[l];
                self.verts[this.v].enable(BM_ELEM_TAG);
                let is_open = loop_is_radial_boundary(self, l);
                self.edges[this.e].set(BM_ELEM_TAG, is_open);
            }
        }
        self.elem_index_dirty &= !BM_FACE;

        // Two vertices over and under each.
        let mut sides: Array<VertSides> = Array::new(verts_src.len());
        let mut relfac: Array<f32> = Array::filled(verts_src.len(), 1.0);
        for (i, &v) in verts_src.iter().enumerate() {
            if self.verts[v].test(BM_ELEM_TAG) {
                if p.use_relative_offset {
                    relfac[i] = self.vert_calc_median_tagged_edge_length(v);
                }
                if let Some((layer, group)) = dvert {
                    let mut weight = self.defvert_find_weight(layer, v, group);
                    if p.defgrp_invert {
                        weight = 1.0 - weight;
                    }
                    if p.offset_fac_vg > 0.0 {
                        weight = p.offset_fac_vg + weight * (1.0 - p.offset_fac_vg);
                    }
                    relfac[i] *= weight;
                }
                let fac = relfac[i];
                let v_neg = self.vert_create([0.0; 3], Some(v), NOP);
                let v_pos = self.vert_create([0.0; 3], Some(v), NOP);
                let (co, no) = (self.verts[v].co, self.verts[v].no);
                let (co_neg, co_pos) = if p.offset == 0.0 {
                    (madd_v3_fl(co, no, ofs_orig * fac), madd_v3_fl(co, no, ofs_new * fac))
                } else {
                    // Through the middle, so that both sides are the same distance from it.
                    let mid = madd_v3_fl(co, no, ofs_mid * fac);
                    (madd_v3_fl(mid, no, (ofs_orig - ofs_mid) * fac), madd_v3_fl(mid, no, (ofs_new - ofs_mid) * fac))
                };
                self.verts[v_neg].co = co_neg;
                self.verts[v_pos].co = co_pos;
                sides[i] = VertSides { neg: v_neg, pos: v_pos, ..VertSides::default() };
            }
            if !p.use_relative_offset {
                self.verts[v].disable(BM_ELEM_TAG);
            }
        }
        if p.use_relative_offset {
            self.elem_hflag_disable_all(BM_VERT, BM_ELEM_TAG, false);
        }

        // One vertex inside the face at every corner, and one inside each open vertex.
        let mut verts_loop: Array<VertId> = Array::default();
        for &f in &faces {
            if p.use_tag && !self.faces[f].test(BM_ELEM_TAG) {
                continue;
            }
            let mut loops = LoopsOfFace::new(self, f);
            while let Some(l) = loops.step(self) {
                self.loops[l].set_index(verts_loop.len());
                let this = self.loops[l];
                let v = self.verts[this.v];
                let fac = if use_relfac { relfac[v.uindex()] } else { 1.0 };
                let mut fac_shell = fac;
                if p.use_even_offset {
                    let angle = self.loop_calc_face_angle(l);
                    fac_shell *= shell_angle_to_dist((std::f32::consts::PI - angle) * 0.5);
                }
                let mut co = madd_v3_fl(v.co, self.loop_calc_face_tangent(l), inset * fac_shell);
                if p.offset != 0.0 {
                    co = madd_v3_fl(co, v.no, ofs_mid * fac);
                }
                verts_loop.push(self.vert_create(co, Some(this.v), NOP));
                if !p.use_boundary || !self.edges[this.e].test(BM_ELEM_TAG) {
                    continue;
                }
                for v_boundary in [this.v, self.loops[this.next].v] {
                    if self.verts[v_boundary].test(BM_ELEM_TAG) {
                        continue;
                    }
                    self.verts[v_boundary].enable(BM_ELEM_TAG);
                    let i = self.verts[v_boundary].uindex();
                    let (tangent, no_face, others) = vert_boundary_tangent(self, v_boundary);
                    let vert = self.verts[v_boundary];
                    let fac = if use_relfac { relfac[i] } else { 1.0 };
                    let mut fac_shell = fac;
                    if let Some((v_a, v_b)) = others.filter(|_| p.use_even_offset) {
                        let dir = |v: VertId| sub_v3(self.verts[v].co, vert.co);
                        let angle = angle_on_axis_v3v3_v3(dir(v_a), dir(v_b), no_face);
                        fac_shell *= shell_angle_to_dist((std::f32::consts::PI - angle) * 0.5);
                    }
                    let mut co = madd_v3_fl(vert.co, tangent, inset * fac_shell);
                    if p.offset != 0.0 {
                        co = madd_v3_fl(co, vert.no, ofs_mid * fac);
                    }
                    sides[i].boundary = self.vert_create(co, Some(v_boundary), NOP);
                }
            }
        }
        self.elem_index_dirty |= BM_LOOP;

        // The sides.
        for &f in &faces {
            if p.use_tag && !self.faces[f].test(BM_ELEM_TAG) {
                continue;
            }
            self.faces[f].disable(BM_ELEM_TAG);
            let mut loops = LoopsOfFace::new(self, f);
            while let Some(l) = loops.step(self) {
                let this = self.loops[l];
                let l_next = this.next;
                let next = self.loops[l_next];
                let (v_l1, v_l2) = (verts_loop[this.uindex()], verts_loop[next.uindex()]);
                let (s1, s2) = (sides[self.verts[this.v].uindex()], sides[self.verts[next.v].uindex()]);
                self.wireframe_quad([v_l1, v_l2, s2.neg, s1.neg], f, [l, l_next], p);
                self.wireframe_quad([v_l2, v_l1, s1.pos, s2.pos], f, [l_next, l], p);
                let is_open = p.use_boundary && self.edges[this.e].test(BM_ELEM_TAG);
                if is_open {
                    let (v_b1, v_b2) = (s1.boundary, s2.boundary);
                    self.wireframe_quad([v_b2, v_b1, s1.neg, s2.neg], f, [l_next, l], p);
                    self.wireframe_quad([v_b1, v_b2, s2.pos, s1.pos], f, [l, l_next], p);
                }
                let Some(layer) = crease else { continue };
                let inner = [(v_l1, v_l2, true), (s1.boundary, s2.boundary, is_open)];
                for (v1, v2, _) in inner.into_iter().filter(|i| i.2) {
                    for (v_a, v_b) in [(s1.pos, v1), (s2.pos, v2), (s1.neg, v1), (s2.neg, v2)] {
                        if let Some(e) = self.edge_exists(v_a, v_b) {
                            self.edata.set_float(layer, e.slot(), p.crease_weight);
                        }
                    }
                }
            }
        }
        if !p.use_replace {
            return;
        }
        if p.use_tag {
            // Vertices that other faces need too stay.
            let mut keep = vec![false; verts_src.len()];
            for &f in &faces {
                let around: Vec<usize> = self.verts_of_face(f).map(|v| self.verts[v].uindex()).collect();
                let used = around.iter().filter(|&&i| sides[i].neg.is_some()).count();
                if used != 0 && used != around.len() {
                    for i in around {
                        if let Some(k) = keep.get_mut(i) {
                            *k = true;
                        }
                    }
                }
            }
            for ((i, &v), keep) in verts_src.iter().enumerate().zip(keep) {
                if sides[i].pos.is_some() && !keep {
                    self.vert_kill(v);
                }
            }
        } else {
            for &v in &verts_src {
                self.vert_kill(v);
            }
        }
    }
}
