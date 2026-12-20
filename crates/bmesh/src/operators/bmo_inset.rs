// SPDX-FileCopyrightText: 2012 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_inset.cc (v5.3.1).

//! Insetting faces one by one or as a region.

use crate::array::Array;
use crate::bmesh_class::{
    BM_EDGE, BM_ELEM_TAG, BM_FACE, BM_LOOP, BM_VERT, BMesh, EdgeId, ElemId, FaceId, LoopId, VertId,
};
use crate::bmesh_core::{NO_DOUBLE, NOP};
use crate::bmesh_iterators::{Cursor, LoopsOfFace};
use crate::bmesh_operators::BMOperator;
use crate::customdata::CustomData;
use crate::math_extra::{
    Float2, Float3, mul_v2_m3v3, shell_v3v3_mid_normalized_to_dist, shell_v3v3_normalized_to_dist,
};
use blenlib::math_geom::{axis_dominant_v3_to_m3, interp_weights_poly_v2};
use blenlib::math_matrix::Float3x3;
use blenlib::math_vector::{add_v3, len_squared_v3, len_squared_v3v3, madd_v3_fl, mul_v3_fl, normalize_v3, sub_v3};
use rustc_hash::FxHashMap;

const ELE_NEW: i16 = 1;

/// `InterpFace`: a face as it was, with its custom data.
#[derive(Clone)]
struct InterpFace {
    f: FaceId,
    /// Where its corners and vertices start in the store, and how many it has.
    start: usize,
    len: usize,
    cos_2d: Vec<Float2>,
    axis_mat: Float3x3,
}

/// The custom data of faces before they changed.
struct InterpStore {
    ldata: CustomData,
    vdata: CustomData,
    lmap: Vec<Option<usize>>,
    vmap: Vec<Option<usize>>,
    len: usize,
}

impl InterpStore {
    fn new(bm: &BMesh) -> Self {
        let same = |cd: &CustomData| (0..cd.layers.len()).map(Some).collect();
        Self {
            ldata: bm.ldata.empty_copy(),
            vdata: bm.vdata.empty_copy(),
            lmap: same(&bm.ldata),
            vmap: same(&bm.vdata),
            len: 0,
        }
    }

    /// `bm_interp_face_store`. Numbers the face's corners.
    fn store(&mut self, bm: &mut BMesh, f: FaceId) -> InterpFace {
        let axis_mat = axis_dominant_v3_to_m3(bm.faces[f].no);
        let cos_2d: Vec<Float2> = bm.face_cos(f).map(|co| mul_v2_m3v3(&axis_mat, co)).collect();
        let face = InterpFace { f, start: self.len, len: bm.faces[f].len, cos_2d, axis_mat };
        let loops: Vec<LoopId> = bm.loops_of_face(f).collect();
        for (i, l) in loops.into_iter().enumerate() {
            self.ldata.copy_block_from(&bm.ldata, &self.lmap, l.slot(), self.len);
            self.vdata.copy_block_from(&bm.vdata, &self.vmap, bm.loops[l].v.slot(), self.len);
            self.len += 1;
            bm.loops[l].set_index(i);
        }
        bm.elem_index_dirty |= BM_LOOP;
        face
    }

    /// `BM_face_interp_from_face_ex`: gives a face that moved the data it had where its corners are now.
    fn interp(&mut self, bm: &mut BMesh, face: &InterpFace) {
        let blocks: Vec<usize> = (face.start..face.start + face.len).collect();
        let mut loops = LoopsOfFace::new(bm, face.f);
        while let Some(l) = loops.step(bm) {
            let v = bm.loops[l].v;
            let w = interp_weights_poly_v2(&face.cos_2d, mul_v2_m3v3(&face.axis_mat, bm.verts[v].co));
            self.ldata.interp(&blocks, Some(&w), self.len);
            bm.ldata.copy_block_from(&self.ldata, &self.lmap, self.len, l.slot());
            self.vdata.interp(&blocks, Some(&w), self.len);
            bm.vdata.copy_block_from(&self.vdata, &self.vmap, self.len, v.slot());
        }
    }

    /// Gives a corner what corner `i` of a stored face had.
    fn copy_loop(&self, bm: &mut BMesh, face: &InterpFace, i: i32, l: LoopId) {
        let place = face.start + usize::try_from(i).unwrap_or(0);
        bm.ldata.copy_block_from(&self.ldata, &self.lmap, place, l.slot());
    }
}

/// `bm_loop_customdata_merge`: where the outer corners on both sides of an edge have the same value,
/// the inner ones get one value too. (The original takes the mean of both and then overwrites it with the
/// first one's.)
fn loop_customdata_merge(bm: &mut BMesh, l_a_outer: LoopId, l_b_outer: LoopId, l_a_inner: LoopId, l_b_inner: LoopId) {
    let is_flip = bm.loops[l_a_inner].next == l_a_outer;
    let edge_of = |l: LoopId| bm.loops[l].e;
    let prev_edge_of = |l: LoopId| bm.loops[bm.loops[l].prev].e;
    let (e_a, e_b) = if is_flip {
        (prev_edge_of(l_a_inner), edge_of(l_b_inner))
    } else {
        (edge_of(l_a_inner), prev_edge_of(l_b_inner))
    };
    if !bm.edge_is_manifold(e_a) || !bm.edge_is_manifold(e_b) {
        return;
    }
    // The corners inside the inset face: one merged value for all that had one of the two before.
    let l_a_inset = bm.edge_other_loop(e_a, l_a_inner);
    let l_b_inset = bm.edge_other_loop(e_b, l_b_inner);
    if bm.loops[l_a_inset].f == bm.loops[l_b_inset].f {
        return;
    }
    let (edge_a, prev_a) = (bm.loops[l_a_inset].e, bm.loops[bm.loops[l_a_inset].prev].e);
    let (edge_b, prev_b) = (bm.loops[l_b_inset].e, bm.loops[bm.loops[l_b_inset].prev].e);
    let connected = if is_flip { edge_b == prev_a } else { edge_a == prev_b };
    let fan: Vec<usize> = if connected {
        // No face between the two.
        Vec::new()
    } else {
        bm.loops_of_vert(bm.loops[l_a_inset].v)
            .filter(|&l| bm.faces[bm.loops[l].f].test(BM_ELEM_TAG))
            .filter(|l| ![l_a_inner, l_b_inner, l_a_inset, l_b_inset].contains(l))
            .map(ElemId::slot)
            .collect()
    };
    let (a_outer, b_outer) = (l_a_outer.slot(), l_b_outer.slot());
    let (a_inner, b_inner, a_inset, b_inset) = (l_a_inner.slot(), l_b_inner.slot(), l_a_inset.slot(), l_b_inset.slot());
    for layer in &mut bm.ldata.layers {
        if !layer.data.has_math() || !layer.data.equals(a_outer, b_outer) {
            continue;
        }
        layer.data.copy(a_inset, b_inset);
        for &l in &fan {
            if layer.data.equals(l, b_inner) || layer.data.equals(l, a_inner) {
                layer.data.copy(a_inset, l);
            }
        }
        layer.data.copy(a_inset, b_inner);
        layer.data.copy(a_inset, a_inner);
    }
}

/// `bmo_face_inset_individual`.
fn face_inset_individual(bm: &mut BMesh, f: FaceId, mut store: Option<&mut InterpStore>, p: &Params) {
    let len = bm.faces[f].len;
    let l_first = bm.faces[f].l_first;
    let mut verts: Array<VertId> = Array::with_capacity(len);
    let mut edge_nors: Array<Float3> = Array::with_capacity(len);
    // The face gets vertices of its own.
    let mut loops = LoopsOfFace::from_loop(l_first);
    while let Some(l) = loops.step(bm) {
        let v = bm.loops[l].v;
        let v_sep = bm.face_loop_separate(l);
        verts.push(if v_sep == v { bm.vert_create(bm.verts[v].co, Some(v), NOP) } else { v });
        edge_nors.push(bm.edge_calc_face_tangent(l));
    }
    let mut loops = LoopsOfFace::from_loop(l_first);
    for i in 0..len {
        let Some(l) = loops.step(bm) else { break };
        let (v_other, v_other_next) = (verts[i], verts[(i + 1) % len]);
        let l_next = bm.loops[l].next;
        bm.edge_create(v_other, v_other_next, Some(bm.loops[l].e), NO_DOUBLE);
        let quad = [v_other, v_other_next, bm.loops[l_next].v, bm.loops[l].v];
        let f_new = bm.face_create_quad_tri(&quad, Some(f), NOP);
        bm.oflag_enable(f_new, ELE_NEW);
        let l_other = bm.loops[l].radial_next;
        bm.loop_attrs_copy(l_next, bm.loops[l_other].prev);
        bm.loop_attrs_copy(l, bm.loops[bm.loops[l_other].next].next);
        if store.is_none() {
            bm.loop_attrs_copy(l_next, l_other);
            bm.loop_attrs_copy(l, bm.loops[l_other].next);
        }
    }
    let stored = store.as_deref_mut().map(|s| s.store(bm, f));

    // Moves every corner along the mean of its edges' directions.
    let f_no = bm.faces[f].no;
    let mut e_length_prev = 0.0;
    if p.depth != 0.0 {
        e_length_prev = bm.edge_calc_length(bm.loops[bm.loops[l_first].prev].e);
    }
    let mut coords: Array<Float3> = Array::with_capacity(len);
    let mut loops = LoopsOfFace::from_loop(l_first);
    for i in 0..len {
        let Some(l) = loops.step(bm) else { break };
        let this = bm.loops[l];
        let (eno_prev, eno_next) = (edge_nors[if i == 0 { len - 1 } else { i - 1 }], edge_nors[i]);
        let mut tvec = normalize_v3(add_v3(eno_prev, eno_next)).0;
        if p.use_even_offset {
            tvec = mul_v3_fl(tvec, shell_v3v3_mid_normalized_to_dist(eno_prev, eno_next));
        }
        if p.use_relative_offset {
            let lengths = bm.edge_calc_length(this.e) + bm.edge_calc_length(bm.loops[this.prev].e);
            tvec = mul_v3_fl(tvec, lengths / 2.0);
        }
        let mut co = madd_v3_fl(bm.verts[this.v].co, tvec, p.thickness);
        bm.verts[this.v].no = f_no;
        if p.depth != 0.0 {
            let e_length = bm.edge_calc_length(this.e);
            let fac = p.depth * if p.use_relative_offset { (e_length_prev + e_length) * 0.5 } else { 1.0 };
            e_length_prev = e_length;
            co = madd_v3_fl(co, f_no, fac);
        }
        coords.push(co);
    }
    let mut loops = LoopsOfFace::from_loop(l_first);
    for i in 0..coords.len() {
        let Some(l) = loops.step(bm) else { break };
        let v = bm.loops[l].v;
        bm.verts[v].co = coords[i];
    }
    if let (Some(store), Some(face)) = (store, stored) {
        store.interp(bm, &face);
        let mut loops = LoopsOfFace::from_loop(l_first);
        while let Some(l) = loops.step(bm) {
            let l_other = bm.loops[l].radial_next;
            bm.loop_attrs_copy(bm.loops[l].next, l_other);
            bm.loop_attrs_copy(l, bm.loops[l_other].next);
        }
    }
}

/// The settings both operators have.
struct Params {
    thickness: f32,
    depth: f32,
    use_even_offset: bool,
    use_relative_offset: bool,
}

impl Params {
    fn of(op: &BMOperator) -> Self {
        let s = &op.slots_in;
        Self {
            thickness: s.float("thickness"),
            depth: s.float("depth"),
            use_even_offset: s.bool("use_even_offset"),
            use_relative_offset: s.bool("use_relative_offset"),
        }
    }
}

pub(crate) fn bmo_inset_individual_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let p = Params::of(op);
    let use_interpolate = op.slots_in.bool("use_interpolate");
    bm.elem_hflag_disable_all(BM_FACE, BM_ELEM_TAG, false);
    bm.elems_hflag_enable(op.slots_in.elems("faces"), BM_FACE, BM_ELEM_TAG, false);
    for f in op.slots_in.faces("faces") {
        let mut store = use_interpolate.then(|| InterpStore::new(bm));
        face_inset_individual(bm, f, store.as_mut(), &p);
    }
    op.slots_out.set_elems("faces.out", bm.elems_with_oflag(BM_FACE, ELE_NEW));
}

/// `SplitEdgeInfo`: an edge of the region's border.
#[derive(Clone, Copy, Debug, Default)]
struct SplitEdge {
    no: Float3,
    length: f32,
    /// The one that stays, and the one the region moves with.
    e_old: EdgeId,
    e_new: EdgeId,
    l: LoopId,
}

/// `bm_edge_is_mixed_face_tag`: the corner in the tagged face, if an edge has just one and others too.
fn edge_is_mixed_face_tag(bm: &BMesh, e: EdgeId) -> Option<LoopId> {
    let l = bm.edges[e].l.opt()?;
    let (mut l_tag, mut untagged) = (None, false);
    for l in bm.radial(l) {
        if bm.faces[bm.loops[l].f].test(BM_ELEM_TAG) {
            if l_tag.is_some() {
                return None;
            }
            l_tag = Some(l);
        } else {
            untagged = true;
        }
    }
    l_tag.filter(|_| untagged)
}

/// `bm_edge_info_average_length`: the mean length of the border's edges at a vertex.
fn average_length(bm: &BMesh, v: VertId, edge_info: &Array<SplitEdge>) -> Option<f32> {
    let (mut len, mut tot) = (0.0, 0);
    for i in bm.edges_of_vert(v).filter_map(|e| usize::try_from(bm.edges[e].index()).ok()) {
        len += edge_info[i].length;
        tot += 1;
    }
    (tot != 0).then(|| len / tot as f32)
}

/// `bm_edge_info_average_length_fallback`: for vertices away from the border, spread inwards from it.
fn spread_lengths(bm: &mut BMesh, edge_info: &Array<SplitEdge>) -> Array<f32> {
    let mut stack: Vec<VertId> = Vec::new();
    // The sum of lengths and how many there are; -1 when a vertex is done.
    let mut lengths: Array<(f32, i32)> = Array::new(bm.totvert());
    bm.elem_index_ensure(BM_VERT);
    for e in bm.edges.ids().filter(|&e| bm.edges[e].index() != -1) {
        for v in bm.verts_of_edge(e) {
            let i = bm.verts[v].uindex();
            if bm.verts[v].test(BM_ELEM_TAG) && lengths[i].1 == 0 {
                stack.push(v);
                lengths[i] = (average_length(bm, v, edge_info).unwrap_or(-1.0), 1);
            }
        }
    }
    while !stack.is_empty() {
        for at in (0..stack.len()).rev() {
            let v = stack.swap_remove(at);
            let i = bm.verts[v].uindex();
            lengths[i].0 /= lengths[i].1 as f32;
            lengths[i].1 = -1;
            for e in bm.edges_of_vert(v).filter(|&e| bm.edges[e].test(BM_ELEM_TAG)) {
                let v_other = bm.edges[e].other_vert(v);
                let j = bm.verts[v_other].uindex();
                if !bm.verts[v_other].test(BM_ELEM_TAG) || lengths[j].1 < 0 {
                    continue;
                }
                if lengths[j].1 == 0 {
                    stack.push(v_other);
                }
                lengths[j].1 += 1;
                lengths[j].0 += lengths[i].0;
            }
        }
    }
    (0..lengths.len()).map(|i| lengths[i].0).collect()
}

/// The settings of a region's inset that decide which way a vertex goes.
struct RegionParams {
    p: Params,
    use_edge_rail: bool,
}

/// The way a vertex of the border moves for a thickness of 1.
fn vert_direction(
    bm: &BMesh,
    v_split: VertId,
    edge_info: &Array<SplitEdge>,
    r: &RegionParams,
    vert_coords: &FxHashMap<VertId, Float3>,
) -> Float3 {
    let p = &r.p;
    let is_moving = |e: EdgeId| {
        let edge = &bm.edges[e];
        edge.test(BM_ELEM_TAG) && edge.l.opt().is_some_and(|l| bm.faces[bm.loops[l].f].test(BM_ELEM_TAG))
    };
    let tagged: Vec<usize> =
        bm.edges_of_vert(v_split).filter(|&e| is_moving(e)).map(|e| bm.edges[e].uindex()).collect();
    match tagged.as_slice() {
        [] => [0.0; 3],
        &[a] => {
            let info = &edge_info[a];
            let mut tvec = info.no;
            // Along the next edge, so the border stays straight.
            let l = bm.edges[bm.verts[v_split].e].l;
            if p.use_even_offset && !l.is_none() {
                let this = bm.loops[l];
                let l = if bm.loops[this.prev].v == v_split {
                    this.prev
                } else if bm.loops[this.next].v == v_split {
                    this.next
                } else {
                    l
                };
                let around = [bm.loops[l].e, bm.loops[bm.loops[l].prev].e];
                if let Some(&e_other) = around.iter().find(|&&e| !bm.edges[e].test(BM_ELEM_TAG)) {
                    let v_other = bm.edges[e_other].other_vert(v_split);
                    tvec = normalize_v3(sub_v3(bm.verts[v_other].co, bm.verts[v_split].co)).0;
                    tvec = mul_v3_fl(tvec, shell_v3v3_normalized_to_dist(info.no, tvec));
                }
            }
            if p.use_relative_offset { mul_v3_fl(tvec, info.length) } else { tvec }
        }
        &[a, b, ..] => {
            let (a, b) = (&edge_info[a], &edge_info[b]);
            let mut tvec = add_v3(a.no, b.no);
            let mut is_mid = true;
            if r.use_edge_rail && bm.loops[a.l].f != bm.loops[b.l].f {
                let l_other_a = bm.loop_other_vert_loop(a.l, v_split);
                let l_other_b = bm.loop_other_vert_loop(b.l, v_split);
                let v_other = bm.loops[l_other_a].v;
                if v_other == bm.loops[l_other_b].v {
                    let co = vert_coords.get(&v_other).copied().unwrap_or(bm.verts[v_other].co);
                    tvec = sub_v3(co, bm.verts[v_split].co);
                    is_mid = false;
                }
            }
            tvec = normalize_v3(tvec).0;
            if p.use_even_offset {
                let dist = if is_mid {
                    shell_v3v3_mid_normalized_to_dist(a.no, b.no)
                } else {
                    let farther = len_squared_v3v3(tvec, a.no) > len_squared_v3v3(tvec, b.no);
                    shell_v3v3_normalized_to_dist(tvec, if farther { a.no } else { b.no })
                };
                tvec = mul_v3_fl(tvec, dist);
            }
            if p.use_relative_offset { mul_v3_fl(tvec, (a.length + b.length) / 2.0) } else { tvec }
        }
    }
}

pub(crate) fn bmo_inset_region_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let s = &op.slots_in;
    let use_outset = s.bool("use_outset");
    let use_boundary = s.bool("use_boundary") && !use_outset;
    let use_interpolate = s.bool("use_interpolate");
    let r = RegionParams { p: Params::of(op), use_edge_rail: s.bool("use_edge_rail") };
    // The faces that move are tagged.
    let faces = s.elems("faces");
    if use_outset {
        bm.elem_hflag_enable_all(BM_FACE, BM_ELEM_TAG, false);
        bm.elems_hflag_disable(faces, BM_FACE, BM_ELEM_TAG, false);
        bm.elems_hflag_disable(s.elems("faces_exclude"), BM_FACE, BM_ELEM_TAG, false);
    } else {
        bm.elem_hflag_disable_all(BM_FACE, BM_ELEM_TAG, false);
        bm.elems_hflag_enable(faces, BM_FACE, BM_ELEM_TAG, false);
    }
    let has_math_ldata = use_interpolate && bm.ldata.has_math();
    let mut store = use_interpolate.then(|| InterpStore::new(bm));
    bm.elem_index_ensure(BM_FACE);
    let mut stored: Array<Option<InterpFace>> = (0..bm.totface()).map(|_| None).collect();

    // Numbers the border's edges; everything else is -1. Vertices are tagged by their last edge, as in
    // the original.
    let mut edge_info: Array<SplitEdge> = Array::default();
    let edges: Vec<EdgeId> = bm.edges.ids().collect();
    for e in edges {
        let of_boundary =
            use_boundary && bm.edge_is_boundary(e) && bm.faces[bm.loops[bm.edges[e].l].f].test(BM_ELEM_TAG);
        let is_border = of_boundary || edge_is_mixed_face_tag(bm, e).is_some();
        for v in bm.verts_of_edge(e) {
            bm.verts[v].set(BM_ELEM_TAG, is_border);
        }
        bm.edges[e].set(BM_ELEM_TAG, is_border);
        if is_border {
            bm.edges[e].set_index(edge_info.len());
            edge_info.push(SplitEdge { length: bm.edge_calc_length(e), e_old: e, ..SplitEdge::default() });
        } else {
            bm.edges[e].head.index = -1;
        }
    }
    bm.elem_index_dirty |= BM_EDGE;

    // Takes the region off the rest along these edges.
    for i in 0..edge_info.len() {
        let e_old = edge_info[i].e_old;
        let l = edge_is_mixed_face_tag(bm, e_old).unwrap_or(bm.edges[e_old].l);
        if !bm.edge_is_boundary(e_old) {
            bm.kernel_edge_separate(e_old, l, false);
        }
        let e_new = bm.loops[l].e;
        let es = &mut edge_info[i];
        (es.l, es.e_new) = (l, e_new);
        es.no = bm.edge_calc_face_tangent(l);
        let [v1, v2] = bm.verts_of_edge(e_new);
        if e_new == e_old {
            es.e_old = bm.edge_create(v1, v2, Some(e_new), NOP);
        }
        bm.edges[e_new].set_index(i);
        bm.edges[e_new].enable(BM_ELEM_TAG);
        for v in [v1, v2] {
            bm.verts[v].enable(BM_ELEM_TAG);
        }
        if let Some(store) = &mut store {
            for v in [v1, v2] {
                let around: Vec<FaceId> = bm.faces_of_vert(v).collect();
                for f in around {
                    let j = bm.faces[f].uindex();
                    if stored[j].is_none() {
                        stored[j] = Some(store.store(bm, f));
                    }
                }
            }
        }
    }

    // Splits the vertices and moves the region's.
    let mut vert_coords: FxHashMap<VertId, Float3> = FxHashMap::default();
    for i in 0..edge_info.len() {
        for j in 0..2 {
            let edge = bm.edges[edge_info[i].e_new];
            let v = if j == 0 { edge.v1 } else { edge.v2 };
            if !bm.verts[v].test(BM_ELEM_TAG) {
                continue;
            }
            bm.verts[v].disable(BM_ELEM_TAG);
            let vout = bm.kernel_vert_separate(v, false);
            if let [v] = vout.as_slice() {
                if r.use_edge_rail {
                    vert_coords.entry(*v).or_insert(bm.verts[*v].co);
                }
                continue;
            }
            let mut v_glue = None;
            for &v_split in &vout {
                if r.use_edge_rail {
                    vert_coords.entry(v_split).or_insert(bm.verts[v_split].co);
                }
                let tvec = vert_direction(bm, v_split, &edge_info, &r, &vert_coords);
                let vert = &mut bm.verts[v_split];
                vert.co = madd_v3_fl(vert.co, tvec, r.p.thickness);
                // The parts outside the region stay together.
                if vout.len() > 2 && !bm.faces_of_vert(v_split).any(|f| bm.faces[f].test(BM_ELEM_TAG)) {
                    match v_glue {
                        None => v_glue = Some(v_split),
                        Some(v_glue) => {
                            if bm.vert_splice(v_glue, v_split) {
                                vert_coords.remove(&v_split);
                            }
                        }
                    }
                }
            }
        }
    }
    if let Some(store) = &mut store {
        for i in 0..stored.len() {
            if let Some(face) = &stored[i] {
                store.interp(bm, face);
            }
        }
    }

    // Fills the gap with faces.
    for i in 0..edge_info.len() {
        let es = edge_info[i];
        let (e_old, e_new) = (bm.edges[es.e_old], bm.edges[es.e_new]);
        let (v_b, v_a) = bm.loop_edge_verts(es.l);
        let mut varr = vec![v_a, v_b];
        let mut ends = [(e_old.v2, e_new.v2), (e_old.v1, e_new.v1)];
        if v_a != e_new.v1 {
            ends.reverse();
        }
        varr.extend(ends.iter().filter(|(old, new)| old != new).map(|&(old, _)| old));
        if varr.len() == 2 {
            continue;
        }
        // Filled at the side of the region.
        let f_region = bm.loops[es.l].f;
        let Some(f) = bm.face_create_verts(&varr, Some(f_region), NOP, true) else { continue };
        bm.oflag_enable(f, ELE_NEW);
        let l_a = bm.faces[f].l_first;
        let l_b = bm.loops[l_a].next;
        let l_a_other = bm.edge_other_loop(bm.loops[l_a].e, l_a);
        let l_b_other = bm.edge_other_loop(bm.loops[l_a].e, l_b);
        bm.loop_attrs_copy(l_a_other, l_a);
        bm.loop_attrs_copy(l_b_other, l_b);
        // The other side.
        let l_a = bm.loops[l_b].next;
        let l_b = bm.loops[l_a].next;
        let Some(store) = &store else {
            bm.loop_attrs_copy(l_a_other, l_b);
            bm.loop_attrs_copy(l_b_other, l_a);
            continue;
        };
        if let Some(face) = &stored[bm.faces[f_region].uindex()] {
            let (i_a, i_b) = (bm.loops[l_a_other].index(), bm.loops[l_b_other].index());
            store.copy_loop(bm, face, i_a, l_b);
            store.copy_loop(bm, face, i_b, l_a);
        }
        if has_math_ldata {
            let l_prev = bm.loops[l_a].prev;
            let e_connect = bm.loops[l_prev].e;
            if bm.edge_is_manifold(e_connect) {
                let others = (bm.edge_other_loop(e_connect, l_a), bm.edge_other_loop(e_connect, l_prev));
                loop_customdata_merge(bm, l_a, others.0, l_prev, others.1);
            }
            let l_next = bm.loops[l_b].next;
            let e_connect = bm.loops[l_b].e;
            if bm.edge_is_manifold(e_connect) {
                let others = (bm.edge_other_loop(e_connect, l_b), bm.edge_other_loop(e_connect, l_next));
                loop_customdata_merge(bm, l_b, others.0, l_next, others.1);
            }
        }
    }
    op.slots_out.set_elems("faces.out", bm.elems_with_oflag(BM_FACE, ELE_NEW));
    if r.p.depth != 0.0 {
        region_depth(bm, op, &edge_info, &r.p);
    }
}

/// Moves the region along its normals.
fn region_depth(bm: &mut BMesh, op: &BMOperator, edge_info: &Array<SplitEdge>, p: &Params) {
    // Normals of the border, from the region's side only.
    let ends: Vec<([VertId; 2], Float3)> =
        edge_info.iter().map(|es| (bm.verts_of_edge(es.e_new), bm.faces[bm.loops[es.l].f].no)).collect();
    for v in ends.iter().flat_map(|e| e.0) {
        bm.verts[v].no = [0.0; 3];
    }
    for (verts, no) in &ends {
        for &v in verts {
            bm.verts[v].no = add_v3(bm.verts[v].no, *no);
        }
    }
    for v in ends.iter().flat_map(|e| e.0) {
        if len_squared_v3(bm.verts[v].no) != 1.0 {
            bm.verts[v].no = normalize_v3(bm.verts[v].no).0;
        }
    }
    bm.elem_hflag_disable_all(BM_VERT, BM_ELEM_TAG, false);
    for f in op.slots_in.faces("faces") {
        let mut loops = LoopsOfFace::new(bm, f);
        while let Some(l) = loops.step(bm) {
            let this = bm.loops[l];
            bm.verts[this.v].enable(BM_ELEM_TAG);
            bm.edges[this.e].enable(BM_ELEM_TAG);
        }
    }
    let verts: Vec<VertId> = bm.verts.ids().filter(|&v| bm.verts[v].test(BM_ELEM_TAG)).collect();
    let mut lengths: Option<Array<f32>> = None;
    let mut moved = Vec::with_capacity(verts.len());
    for v in verts {
        let mut fac = p.depth;
        if p.use_relative_offset {
            fac *= match average_length(bm, v, edge_info) {
                Some(length) => length,
                None => {
                    if lengths.is_none() {
                        lengths = Some(spread_lengths(bm, edge_info));
                    }
                    lengths.as_ref().map_or(0.0, |l| l[bm.verts[v].uindex()])
                }
            };
        }
        if p.use_even_offset {
            fac *= bm.vert_calc_shell_factor(v);
        }
        moved.push((v, madd_v3_fl(bm.verts[v].co, bm.verts[v].no, fac)));
    }
    for (v, co) in moved {
        bm.verts[v].co = co;
    }
}
