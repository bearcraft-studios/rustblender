// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/intern/bmesh_interp.cc (v5.3.1). Waiting for multires: the
// interpolation of displacement grids (`BM_loop_interp_multires`, `BM_face_multires_bounds_smooth`).

//! Interpolating custom data between elements, adding and removing layers, and averaging the corners
//! of a vertex without breaking its UV islands.

use crate::array::Array;
use crate::bmesh_class::{
    BM_EDGE, BM_ELEM_INTERNAL_TAG, BM_FACE, BM_LOOP, BM_VERT, BMesh, EdgeId, ElemId, FaceId, LoopId, VertId,
};
use crate::bmesh_iterators::{Cursor, LoopsOfEdge, LoopsOfFace, LoopsOfVert};
use crate::customdata::{CdType, CustomData, uv_map_pin_name};
use crate::math_extra::{Float2, mul_v2_m3v3};
use blenlib::math_geom::{axis_dominant_v3_to_m3, interp_weights_poly_v2};
use blenlib::math_vector::{is_zero, normalize_v3, ortho_v3};

/// `bm_data_interp_from_elem`.
fn data_interp(cd: &mut CustomData, src_1: usize, src_2: usize, dst: usize, fac: f32) {
    if fac <= 0.0 {
        if src_1 != dst {
            cd.copy_block(src_1, dst);
        }
    } else if fac >= 1.0 {
        if src_2 != dst {
            cd.copy_block(src_2, dst);
        }
    } else {
        cd.interp(&[src_1, src_2], Some(&[1.0 - fac, fac]), dst);
    }
}

/// `LoopGroupCD`: corners of a vertex that have the same value of a layer and are next to each other.
#[derive(Clone, Debug, Default)]
pub struct LoopGroup {
    loops: Vec<LoopId>,
    /// Each corner's place among those of the vertex.
    index: Vec<usize>,
    weights: Vec<f32>,
}

impl BMesh {
    /// `BM_data_interp_from_verts`: the custom data of `v_dst` between that of two vertices.
    pub fn data_interp_from_verts(&mut self, v_src_1: VertId, v_src_2: VertId, v_dst: VertId, fac: f32) {
        data_interp(&mut self.vdata, v_src_1.slot(), v_src_2.slot(), v_dst.slot(), fac);
    }

    /// `BM_data_interp_from_edges`.
    pub fn data_interp_from_edges(&mut self, e_src_1: EdgeId, e_src_2: EdgeId, e_dst: EdgeId, fac: f32) {
        data_interp(&mut self.edata, e_src_1.slot(), e_src_2.slot(), e_dst.slot(), fac);
    }

    /// `BM_data_interp_face_vert_edge`: after splitting an edge at `v`, gives the new corners custom data
    /// between those beside them. `e` is the half from `v_src_1`.
    pub fn data_interp_face_vert_edge(&mut self, v_src_1: VertId, v: VertId, e: EdgeId, fac: f32) {
        let w = [fac, 1.0 - fac];
        let mut found: Option<(LoopId, LoopId, LoopId)> = None;
        let mut radial = LoopsOfEdge::new(self, e);
        while let Some(l) = radial.step(self) {
            let this = self.loops[l];
            if this.v == v_src_1 {
                found = Some((l, this.next, self.loops[this.next].next));
            } else if this.v == v {
                found = Some((this.next, l, this.prev));
            }
            let Some((l_v1, l_v, l_v2)) = found else { return };
            self.ldata.interp(&[l_v1.slot(), l_v2.slot()], Some(&w), l_v.slot());
        }
    }

    /// `BM_face_interp_from_face`: gives the corners of one face the custom data another has there;
    /// with `do_vertex` its vertices too.
    pub fn face_interp_from_face(&mut self, f_dst: FaceId, f_src: FaceId, do_vertex: bool) {
        let axis_mat = axis_dominant_v3_to_m3(self.faces[f_src].no);
        let cos_2d: Vec<Float2> = self.face_cos(f_src).map(|co| mul_v2_m3v3(&axis_mat, co)).collect();
        let blocks_l: Vec<usize> = self.loops_of_face(f_src).map(|l| l.slot()).collect();
        let blocks_v: Vec<usize> = self.verts_of_face(f_src).map(|v| v.slot()).collect();
        let mut loops = LoopsOfFace::new(self, f_dst);
        while let Some(l) = loops.step(self) {
            let w = interp_weights_poly_v2(&cos_2d, mul_v2_m3v3(&axis_mat, self.loop_co(l)));
            self.ldata.interp(&blocks_l, Some(&w), l.slot());
            if do_vertex {
                self.vdata.interp(&blocks_v, Some(&w), self.loops[l].v.slot());
            }
        }
    }

    /// `BM_loop_interp_from_face`: gives a corner the custom data a face has there.
    pub fn loop_interp_from_face(&mut self, l_dst: LoopId, f_src: FaceId, do_vertex: bool, _do_multires: bool) {
        let no = self.faces[f_src].no;
        // A face without area still has a direction.
        let axis = if is_zero(no) { normalize_v3(ortho_v3(self.face_calc_tangent_auto(f_src))).0 } else { no };
        let axis_mat = axis_dominant_v3_to_m3(axis);
        let cos_2d: Vec<Float2> = self.face_cos(f_src).map(|co| mul_v2_m3v3(&axis_mat, co)).collect();
        let w = interp_weights_poly_v2(&cos_2d, mul_v2_m3v3(&axis_mat, self.loop_co(l_dst)));
        let blocks: Vec<usize> = self.loops_of_face(f_src).map(|l| l.slot()).collect();
        self.ldata.interp(&blocks, Some(&w), l_dst.slot());
        if do_vertex {
            let vblocks: Vec<usize> = self.verts_of_face(f_src).map(|v| v.slot()).collect();
            self.vdata.interp(&vblocks, Some(&w), self.loops[l_dst].v.slot());
        }
    }

    /// `BM_vert_interp_from_face`.
    pub fn vert_interp_from_face(&mut self, v_dst: VertId, f_src: FaceId) {
        let axis_mat = axis_dominant_v3_to_m3(self.faces[f_src].no);
        let cos_2d: Vec<Float2> = self.face_cos(f_src).map(|co| mul_v2_m3v3(&axis_mat, co)).collect();
        let blocks: Vec<usize> = self.verts_of_face(f_src).map(|v| v.slot()).collect();
        let w = interp_weights_poly_v2(&cos_2d, mul_v2_m3v3(&axis_mat, self.verts[v_dst].co));
        self.vdata.interp(&blocks, Some(&w), v_dst.slot());
    }

    /// The layers of one kind of element, and the places in its arena.
    pub fn customdata_mut(&mut self, htype: u8) -> Option<(&mut CustomData, usize)> {
        match htype {
            BM_VERT => Some((&mut self.vdata, self.verts.places())),
            BM_EDGE => Some((&mut self.edata, self.edges.places())),
            BM_LOOP => Some((&mut self.ldata, self.loops.places())),
            BM_FACE => Some((&mut self.pdata, self.faces.places())),
            _ => None,
        }
    }

    /// `BM_data_layer_add_named`: its index. Others of the same or a higher type move on by one.
    pub fn data_layer_add_named(&mut self, htype: u8, kind: CdType, name: &str) -> usize {
        self.customdata_mut(htype).map_or(0, |(cd, places)| cd.add_layer(kind, name, places))
    }

    /// `BM_data_layer_add`.
    pub fn data_layer_add(&mut self, htype: u8, kind: CdType) -> usize {
        self.data_layer_add_named(htype, kind, "")
    }

    /// `BM_data_layer_ensure_named`.
    pub fn data_layer_ensure_named(&mut self, htype: u8, kind: CdType, name: &str) -> usize {
        let found = self.customdata_mut(htype).and_then(|(cd, _)| cd.named_layer_index(kind, name));
        found.unwrap_or_else(|| self.data_layer_add_named(htype, kind, name))
    }

    /// `BM_data_layer_free_named`.
    pub fn data_layer_free_named(&mut self, htype: u8, name: &str) -> bool {
        let Some((cd, _)) = self.customdata_mut(htype) else { return false };
        let at = cd.layers.iter().position(|l| l.name == name);
        at.is_some_and(|i| cd.free_layer(i))
    }

    /// `BM_data_layer_free_n`.
    pub fn data_layer_free_n(&mut self, htype: u8, kind: CdType, n: usize) -> bool {
        let Some((cd, _)) = self.customdata_mut(htype) else { return false };
        let at = cd.layer_index_n(kind, n);
        at.is_some_and(|i| cd.free_layer(i))
    }

    /// `BM_uv_map_attr_pin_ensure_for_all_layers`: every UV map has the layer that says which corners
    /// are pinned.
    pub fn uv_map_attr_pin_ensure_for_all_layers(&mut self) {
        let names: Vec<String> =
            self.ldata.layers.iter().filter(|l| l.kind() == CdType::Float2).map(|l| uv_map_pin_name(&l.name)).collect();
        for name in names {
            self.data_layer_ensure_named(BM_LOOP, CdType::Bool, &name);
        }
    }

    /// `BM_vert_loop_groups_data_layer_create`: the corners of a vertex in groups that share a value of a
    /// corner layer, with weights by `loop_weights` (one for each corner, in the order of
    /// `loops_of_vert`). The indices of the corners change.
    pub fn vert_loop_groups_data_layer_create(
        &mut self,
        v: VertId,
        layer: usize,
        loop_weights: &[f32],
    ) -> Vec<LoopGroup> {
        let loops: Vec<LoopId> = self.loops_of_vert(v).collect();
        for (i, &l) in loops.iter().enumerate() {
            self.loops[l].enable(BM_ELEM_INTERNAL_TAG);
            self.loops[l].set_index(i);
        }
        self.elem_index_dirty |= BM_LOOP;
        let mut groups = Vec::new();
        let mut walk = LoopsOfVert::new(self, v);
        while let Some(l) = walk.step(self) {
            if !self.loops[l].test(BM_ELEM_INTERNAL_TAG) {
                continue;
            }
            let mut group = LoopGroup::default();
            self.loop_walk_data(l, l, layer, loop_weights, &mut group);
            let sum = group.weights.iter().fold(0.0f32, |s, w| s + w);
            let len = group.weights.len() as f32;
            for w in &mut group.weights {
                *w = if sum == 0.0 { 1.0 / len } else { *w * (1.0 / sum) };
            }
            groups.push(group);
        }
        // The original's list grows at its front.
        groups.reverse();
        groups
    }

    /// `bm_loop_walk_data`: adds a corner and those connected to it with the value of `l_ref`.
    fn loop_walk_data(&mut self, l: LoopId, l_ref: LoopId, layer: usize, weights: &[f32], group: &mut LoopGroup) {
        let i = self.loops[l].uindex();
        self.loops[l].disable(BM_ELEM_INTERNAL_TAG);
        group.loops.push(l);
        group.index.push(i);
        group.weights.push(weights.get(i).copied().unwrap_or(0.0));
        let this = self.loops[l];
        for side in [l, this.prev] {
            let mut other = self.loops[side].radial_next;
            if self.loops[other].radial_next == other {
                continue;
            }
            if self.loops[other].v != this.v {
                other = self.loops[other].next;
            }
            if self.loops[other].test(BM_ELEM_INTERNAL_TAG)
                && self.ldata.layers.get(layer).is_some_and(|d| d.data.equals(l_ref.slot(), other.slot()))
            {
                self.loop_walk_data(other, l_ref, layer, weights, group);
            }
        }
    }

    /// `BM_vert_loop_groups_data_layer_merge`: gives the corners of each group their average.
    pub fn vert_loop_groups_data_layer_merge(&mut self, groups: &[LoopGroup], layer: usize) {
        for group in groups {
            self.loop_group_merge(group, layer, &group.weights);
        }
    }

    /// `BM_vert_loop_groups_data_layer_merge_weights`: as [`Self::vert_loop_groups_data_layer_merge`]
    /// with further weights.
    pub fn vert_loop_groups_data_layer_merge_weights(
        &mut self,
        groups: &[LoopGroup],
        layer: usize,
        loop_weights: &[f32],
    ) {
        for group in groups {
            let mut weights: Array<f32> = group
                .index
                .iter()
                .zip(&group.weights)
                .map(|(&i, w)| loop_weights.get(i).copied().unwrap_or(0.0) * w)
                .collect();
            let sum = weights.iter().fold(0.0f32, |s, w| s + w);
            if sum == 0.0 {
                self.loop_group_merge(group, layer, &group.weights);
            } else {
                weights.iter_mut().for_each(|w| *w *= 1.0 / sum);
                self.loop_group_merge(group, layer, weights.as_slice());
            }
        }
    }

    fn loop_group_merge(&mut self, group: &LoopGroup, layer: usize, weights: &[f32]) {
        let src: Vec<usize> = group.loops.iter().map(|l| l.slot()).collect();
        let Some(&first) = src.first() else { return };
        self.ldata.interp_n(layer, &src, weights, first);
        if let Some(l) = self.ldata.layers.get_mut(layer) {
            for &dst in src.iter().skip(1) {
                l.data.copy(first, dst);
            }
        }
    }
}
