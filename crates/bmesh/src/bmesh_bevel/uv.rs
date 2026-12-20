// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/tools/bmesh_bevel.cc (v5.3.1): which faces new ones take after, and
// keeping UV maps connected.

//! The data of new faces: which old face each corner takes after, and UVs that stay together.

use crate::array::Array;
use crate::bmesh_bevel::types::{BevVert, Bevel};
use crate::bmesh_class::{BM_ELEM_SELECT, BM_ELEM_TAG, BM_FACE, BMesh, EdgeId, ElemId, FaceId, LoopId, VertId};
use crate::bmesh_core::NOP;
use crate::bmesh_iterators::{Cursor, LoopsOfFace};
use crate::customdata::CdType;
use blenlib::math_geom::closest_to_line_segment_v3;
use blenlib::math_vector::{add_v2, compare, mul_v2_fl};
use rustc_hash::FxHashMap;
use std::collections::hash_map::Entry;

/// `STD_UV_CONNECT_LIMIT`.
const UV_CONNECT_LIMIT: f32 = 0.0001;

/// The corners at each vertex, in groups with the same UV.
type UvVertMap = FxHashMap<VertId, Vec<Vec<LoopId>>>;

/// What is known of UV maps and other data of corners.
#[derive(Clone, Debug, Default)]
pub(super) struct UvState {
    /// `uv_face_hash`: for each new face the old one it takes after.
    attached: FxHashMap<FaceId, Option<FaceId>>,
    /// `uv_vert_maps`, one for each UV map.
    vert_maps: Vec<UvVertMap>,
    /// `MathLayerInfo`: which part of the UV maps each face is in, if that is needed to choose.
    has_math_layers: bool,
    face_component: Option<Array<i32>>,
}

/// How to make a new face: [`Bevel::create_ngon`].
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct NgonData<'a> {
    /// For each corner the face it gets its data from.
    pub face_arr: Option<&'a [FaceId]>,
    /// The face all get it from otherwise.
    pub facerep: Option<FaceId>,
    /// For each corner an edge it is moved to while its data is worked out.
    pub snap_edge_arr: Option<&'a [EdgeId]>,
    /// The old vertex the new ones stand for, or for each its own.
    pub bv: VertId,
    pub nv_bv_map: Option<&'a FxHashMap<VertId, VertId>>,
    pub mat_nr: i32,
    pub do_interp: bool,
}

/// The places of the UV layers.
fn uv_layers(bm: &BMesh) -> Vec<usize> {
    (0..bm.ldata.number_of_layers(CdType::Float2)).filter_map(|n| bm.ldata.layer_index_n(CdType::Float2, n)).collect()
}

/// `contig_ldata_across_loops`, for all layers it matters for.
fn contig_ldata_across_loops(bm: &BMesh, l1: LoopId, l2: LoopId) -> bool {
    bm.ldata.layers.iter().filter(|l| l.data.has_math()).all(|l| l.data.equals(l1.slot(), l2.slot()))
}

/// `swap_face_components`.
fn swap_face_components(component: &mut Array<i32>, c1: i32, c2: i32) {
    for c in component.iter_mut() {
        if *c == c1 {
            *c = c2;
        } else if *c == c2 {
            *c = c1;
        }
    }
}

/// `contig_ldata_across_edge`: UVs and colours go on from one face to the other.
fn contig_ldata_across_edge(bm: &BMesh, e: EdgeId, f1: FaceId, f2: FaceId) -> bool {
    if bm.ldata.is_empty() {
        return true;
    }
    let Some((mut lef1, mut lef2)) = bm.edge_loop_pair(e) else { return false };
    if bm.loops[lef1].f == f2 {
        (lef1, lef2) = (lef2, lef1);
    }
    let (l1, l2) = (bm.loops[lef1], bm.loops[lef2]);
    if l1.f != f1 || l2.f != f2 || l1.v == l2.v {
        return false;
    }
    contig_ldata_across_loops(bm, lef1, l2.next) && contig_ldata_across_loops(bm, l1.next, lef2)
}

impl Bevel<'_> {
    /// `contig_ldata_around_vert`.
    pub fn contig_ldata_around_vert(&self, v: VertId) -> bool {
        let mut loops = self.bm.loops_of_vert(v);
        let Some(l_first) = loops.next() else { return true };
        loops.all(|l| contig_ldata_across_loops(self.bm, l_first, l))
    }

    /// `contig_ldata_across_edge`.
    pub fn contig_ldata_across(&self, e: EdgeId, f1: FaceId, f2: FaceId) -> bool {
        contig_ldata_across_edge(self.bm, e, f1, f2)
    }

    pub fn has_math_layers(&self) -> bool {
        self.uv.has_math_layers
    }

    /// `uv_vert_map_init`.
    pub fn uv_vert_map_init(&mut self) {
        self.uv.vert_maps = vec![UvVertMap::default(); self.bm.ldata.number_of_layers(CdType::Float2)];
    }

    /// `uv_vert_map_pop`.
    pub fn uv_vert_map_pop(&mut self, v: VertId) {
        for map in &mut self.uv.vert_maps {
            map.remove(&v);
        }
    }

    /// `determine_uv_vert_connectivity`: groups a vertex's corners by their UVs, before anything changes.
    pub fn determine_uv_vert_connectivity(&mut self, v: VertId) {
        let layers = uv_layers(self.bm);
        let loops: Vec<LoopId> = self.bm.loops_of_vert(v).collect();
        for (layer, map) in layers.into_iter().zip(&mut self.uv.vert_maps) {
            let uv = |l: &LoopId| self.bm.ldata.get_float2(layer, l.slot());
            let mut buckets: Vec<Vec<LoopId>> = Vec::new();
            for &l in &loops {
                let found = buckets.iter_mut().find(|b| b.iter().any(|l2| compare(uv(&l), uv(l2), UV_CONNECT_LIMIT)));
                match found {
                    Some(bucket) => bucket.push(l),
                    None => buckets.push(vec![l]),
                }
            }
            map.entry(v).or_insert(buckets);
        }
    }

    /// `register_uv_face`.
    pub fn register_uv_face(&mut self, f: FaceId, frep: Option<FaceId>, frep_arr: Option<&[FaceId]>) {
        let attached = frep_arr.and_then(|a| a.first()).and_then(|f| f.opt()).or(frep);
        self.uv.attached.entry(f).or_insert(attached);
    }

    /// `update_uv_vert_map`: puts a new face's corners into the groups of those they belong with.
    /// `bv_of` gives the old vertex a new one stands for.
    pub fn update_uv_vert_map(&mut self, f: FaceId, bv_of: impl Fn(VertId) -> Option<VertId>) {
        let Some(Some(frep)) = self.uv.attached.get(&f).copied() else { return };
        let bm = &*self.bm;
        for map in &mut self.uv.vert_maps {
            for l in bm.loops_of_face(f) {
                let v = bm.loops[l].v;
                if let Entry::Vacant(new) = map.entry(v) {
                    new.insert(vec![vec![l]]);
                    continue;
                }
                let orig_v = bv_of(v);
                let orig_l = orig_v.and_then(|v| bm.face_vert_share_loop(frep, v));
                // With another face's corner here, if they came from the same face or were connected.
                let mut found = None;
                for l2 in bm.loops_of_vert(v).filter(|&l2| l2 != l) {
                    let Some(Some(frep2)) = self.uv.attached.get(&bm.loops[l2].f).copied() else { continue };
                    let orig_l2 = orig_v.and_then(|v| bm.face_vert_share_loop(frep2, v));
                    let connected = || {
                        let (Some(orig_v), Some(a), Some(b)) = (orig_v, orig_l, orig_l2) else { return false };
                        map.get(&orig_v).is_some_and(|m| m.iter().any(|g| g.contains(&a) && g.contains(&b)))
                    };
                    if frep == frep2 || connected() {
                        found = map.get(&v).and_then(|m| m.iter().position(|g| g.contains(&l2)));
                        if found.is_some() {
                            break;
                        }
                    }
                }
                let Some(buckets) = map.get_mut(&v) else { continue };
                match found.and_then(|i| buckets.get_mut(i)) {
                    Some(bucket) => bucket.push(l),
                    None => buckets.push(vec![l]),
                }
            }
        }
    }

    /// `bevel_merge_uvs`: corners that belong together get the mean of their UVs.
    pub fn merge_uvs(&mut self) {
        for (layer, map) in uv_layers(self.bm).into_iter().zip(&self.uv.vert_maps) {
            for bucket in map.values().flatten().filter(|b| b.len() > 1) {
                let uvs = bucket.iter().map(|l| self.bm.ldata.get_float2(layer, l.slot()));
                let uv = mul_v2_fl(uvs.fold([0.0; 2], add_v2), 1.0 / bucket.len() as f32);
                for l in bucket {
                    self.bm.ldata.set_float2(layer, l.slot(), uv);
                }
            }
        }
    }

    /// `boundvert_rep_face`: the face that stands for a border vertex, and another if there is one.
    pub fn boundvert_rep_face(&self, bv: &BevVert, i: usize) -> (Option<FaceId>, Option<FaceId>) {
        let v = &bv.vmesh.bounds[i];
        let edge = |e: Option<usize>| e.map(|e| bv.edges[e]);
        let (frep, frep2);
        if let Some(ebev) = edge(v.ebev) {
            frep = ebev.fprev;
            let other = edge(v.efirst).map_or(FaceId::NONE, |e| e.fprev);
            frep2 = if other == frep { FaceId::NONE } else { other };
        } else if let Some(efirst) = edge(v.efirst) {
            let elast = edge(v.elast).unwrap_or(efirst);
            if efirst.fprev.is_some() {
                frep = efirst.fprev;
                frep2 = if elast.fnext != frep {
                    elast.fnext
                } else if efirst.fnext != frep {
                    efirst.fnext
                } else if elast.fprev != frep {
                    efirst.fprev
                } else {
                    FaceId::NONE
                };
            } else if efirst.fnext.is_some() {
                frep = efirst.fnext;
                frep2 = if elast.fnext == frep { FaceId::NONE } else { elast.fnext };
            } else {
                (frep, frep2) = (elast.fprev, FaceId::NONE);
            }
        } else if let Some(prev_last) = edge(bv.vmesh.bounds[v.prev].elast) {
            let next_first = edge(bv.vmesh.bounds[v.next].efirst).map_or(FaceId::NONE, |e| e.fprev);
            (frep, frep2) =
                if prev_last.fnext.is_some() { (prev_last.fnext, next_first) } else { (next_first, FaceId::NONE) };
        } else {
            (frep, frep2) = (FaceId::NONE, FaceId::NONE);
        }
        (frep.opt(), frep2.opt())
    }

    /// `bev_create_ngon`: makes a face and gives it the data of the old ones.
    pub fn create_ngon(&mut self, verts: &[VertId], d: NgonData<'_>) -> Option<FaceId> {
        let f = self.bm.face_create_verts(verts, d.facerep, NOP, true)?;
        let first = d.face_arr.and_then(|a| a.first()).and_then(|f| f.opt());
        if let Some(example) = d.facerep.or(first) {
            self.bm.face_attrs_copy(example, f);
            if d.do_interp {
                let mut loops = LoopsOfFace::new(self.bm, f);
                let mut i = 0;
                while let Some(l) = loops.step(self.bm) {
                    let interp_f = match d.face_arr {
                        Some(faces) => faces.get(i).and_then(|f| f.opt()),
                        None => d.facerep,
                    };
                    let snap = d.snap_edge_arr.and_then(|a| a.get(i)).and_then(|e| e.opt());
                    i += 1;
                    let Some(interp_f) = interp_f else { continue };
                    let v = self.bm.loops[l].v;
                    let save_co = self.co(v);
                    if let Some(e) = snap {
                        let [co1, co2] = self.bm.verts_of_edge(e).map(|v| self.co(v));
                        self.bm.verts[v].co = closest_to_line_segment_v3(save_co, co1, co2).0;
                    }
                    self.bm.loop_interp_from_face(l, interp_f, true, true);
                    self.bm.verts[v].co = save_co;
                }
            }
        }
        // Not a vertex or edge of the input any more: what the caller gets back.
        self.bm.faces[f].enable(BM_ELEM_TAG);
        let edges: Vec<EdgeId> = self.bm.edges_of_face(f).collect();
        for e in edges {
            self.flag_out_edge(e);
        }
        if d.mat_nr >= 0 {
            self.bm.faces[f].mat_nr = d.mat_nr as i16;
        }
        self.register_uv_face(f, d.facerep, d.face_arr);
        self.update_uv_vert_map(f, |v| d.nv_bv_map.map_or(Some(d.bv), |m| m.get(&v).copied()));
        Some(f)
    }

    /// `math_layer_info_init`: numbers the parts of the UV maps. The part with the uppermost face is 0 and
    /// that with the lowest 1, so that the choice doesn't depend on the order of faces.
    pub fn math_layer_info_init(&mut self) {
        self.uv.has_math_layers = self.bm.ldata.has_layer(CdType::Float2);
        self.uv.face_component = None;
        if !self.uv.has_math_layers || self.seg.is_multiple_of(2) {
            return;
        }
        let bm = &mut *self.bm;
        bm.elem_index_ensure(BM_FACE);
        let faces: Array<FaceId> = bm.faces.ids().collect();
        let mut component: Array<i32> = Array::filled(faces.len(), -1);
        let mut in_stack: Array<bool> = Array::new(faces.len());
        let mut current = -1;
        for start in 0..faces.len() {
            if component[start] != -1 || in_stack[start] {
                continue;
            }
            current += 1;
            let mut stack = vec![faces[start]];
            in_stack[start] = true;
            while let Some(f) = stack.pop() {
                let i = bm.faces[f].uindex();
                in_stack[i] = false;
                if component[i] != -1 {
                    continue;
                }
                component[i] = current;
                for e in bm.edges_of_face(f) {
                    for other in bm.faces_of_edge(e).filter(|&o| o != f) {
                        let j = bm.faces[other].uindex();
                        if component[j] == -1 && !in_stack[j] && contig_ldata_across_edge(bm, e, f, other) {
                            stack.push(other);
                            in_stack[j] = true;
                        }
                    }
                }
            }
        }
        if current > 0 {
            let (mut top, mut bottom) = ((-1e30_f32, -1), (1e30_f32, -1));
            for (i, &f) in faces.iter().enumerate() {
                let z = bm.face_calc_center_bounds(f)[2];
                if z > top.0 {
                    top = (z, component[i]);
                }
                if z < bottom.0 {
                    bottom = (z, component[i]);
                }
            }
            let first = component[0];
            swap_face_components(&mut component, first, top.1);
            if bottom.1 != top.1 {
                // The part that was 0 has another number now. As the original, which makes the part of
                // the second face that with the lowest, not part 1.
                let second = component[1];
                swap_face_components(&mut component, second, if bottom.1 == 0 { top.1 } else { bottom.1 });
            }
        }
        self.uv.face_component = Some(component);
    }

    /// `choose_rep_face`: of some faces the one a corner in the middle takes after, chosen so that the
    /// result doesn't depend on their order.
    pub fn choose_rep_face(&self, faces: &[FaceId]) -> Option<FaceId> {
        let mut viable: Vec<(usize, [f32; 6])> = Vec::new();
        for (i, &f) in faces.iter().enumerate().filter(|f| f.1.is_some()) {
            let face = &self.bm.faces[f];
            let component = self.uv.face_component.as_ref();
            let component = component.and_then(|c| c.at(face.uindex())).map_or(0.0, |&c| c as f32);
            let selected = if face.test(BM_ELEM_SELECT) { 0.0 } else { 1.0 };
            let [x, y, z] = self.bm.face_calc_center_bounds(f);
            viable.push((i, [component, selected, f32::from(face.mat_nr.max(0)), z, x, y]));
        }
        if viable.len() <= 1 {
            // As the original, which doesn't look when there is nothing to choose.
            return faces.first().and_then(|f| f.opt());
        }
        let mut best: Option<usize> = None;
        for at in 0..6 {
            if viable.len() <= 1 {
                break;
            }
            let value = |v: &(usize, [f32; 6])| v.1.get(at).copied().unwrap_or(0.0);
            let mut keep: Vec<(usize, [f32; 6])> = Vec::new();
            let mut best_value = best.and_then(|b| viable.iter().find(|v| v.0 == b)).map(value);
            for v in &viable {
                if Some(v.0) == best {
                    keep.push(*v);
                    continue;
                }
                match best_value {
                    None => {
                        (best, best_value) = (Some(v.0), Some(value(v)));
                        keep.push(*v);
                    }
                    Some(b) if value(v) < b => {
                        // All before it are out, also the one that was the best.
                        (best, best_value) = (Some(v.0), Some(value(v)));
                        keep.clear();
                        keep.push(*v);
                    }
                    Some(b) if value(v) > b => {}
                    Some(_) => keep.push(*v),
                }
            }
            viable = keep;
        }
        best.and_then(|i| faces.get(i)).and_then(|f| f.opt())
    }
}
