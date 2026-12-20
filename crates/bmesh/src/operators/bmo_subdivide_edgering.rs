// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_subdivide_edgering.cc (v5.3.1).

//! Cutting rings of edges, with the new loops shaped between the old.

use crate::array::Array;
use crate::bmesh_class::{BM_EDGE, BM_ELEM_TAG, BM_FACE, BM_VERT, BMesh, EdgeId, FaceId, LoopId, VertId};
use crate::bmesh_edgeloop::EdgeLoop;
use crate::bmesh_error::ErrorLevel;
use crate::bmesh_operators::BMOperator;
use crate::math_extra::Float3;
use crate::operators::bmo_subdivide::subd_falloff_calc;
use blenlib::math_geom::{closest_to_line_v3, transform_point_by_tri_v3};
use blenlib::math_rotation::{axis_angle_to_quat, mul_qt, mul_qt_v3, normalize_qt, vec_to_quat};
use blenlib::math_vector::{
    add_v3, angle_normalized_v3v3, bisect_v3, cross_v3, dot_v3, interp_v3, len_squared_v3, len_v3v3, madd_v3_fl,
    negate_v3, normalize_v3, sub_v3,
};
use rustc_hash::FxHashMap;

const VERT_SHARED: i16 = 1 << 0;

const EDGE_RING: i16 = 1 << 0;
const EDGE_RIM: i16 = 1 << 1;
const EDGE_IN_STACK: i16 = 1 << 2;

const FACE_OUT: i16 = 1 << 0;
const FACE_SHARED: i16 = 1 << 1;
const FACE_IN_STACK: i16 = 1 << 2;

/// `SUBD_RING_INTERP_*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Interp {
    Linear,
    /// The loops go along a curve from the middle of one rim to the middle of the other.
    Path,
    /// Every edge becomes a curve that goes on from the faces beside the rims.
    Surface,
}

/// `BKE_curve_forward_diff_bezier`: `it + 1` points on a curve, one coordinate.
pub(crate) fn forward_diff_bezier(q: [f32; 4], it: usize) -> Vec<f32> {
    let [q0, q1, q2, q3] = q;
    let mut f = it as f32;
    let rt1 = 3.0 * (q1 - q0) / f;
    f *= f;
    let rt2 = 3.0 * (q0 - 2.0 * q1 + q2) / f;
    f *= it as f32;
    let rt3 = (q3 - q0 + 3.0 * (q1 - q2)) / f;
    let (mut q0, mut q1, mut q2, q3) = (q0, rt1 + rt2 + rt3, 2.0 * rt2 + 6.0 * rt3, 6.0 * rt3);
    (0..=it)
        .map(|_| {
            let p = q0;
            q0 += q1;
            q1 += q2;
            q2 += q3;
            p
        })
        .collect()
}

/// Points on a curve between two positions with the directions it leaves them in.
fn bezier_points(co_a: Float3, no_a: Float3, co_b: Float3, no_b: Float3, smooth: f32, it: usize) -> Array<Float3> {
    let handle_len = bezier_handle_calc_length(co_a, no_a, co_b, no_b) * smooth;
    let (handle_a, handle_b) = (madd_v3_fl(co_a, no_a, handle_len), madd_v3_fl(co_b, no_b, handle_len));
    let [x, y, z] = [0, 1, 2].map(|i| {
        let at = |v: Float3| v.get(i).copied().unwrap_or(0.0);
        forward_diff_bezier([at(co_a), at(handle_a), at(handle_b), at(co_b)], it)
    });
    x.into_iter().zip(y).zip(z).map(|((x, y), z)| [x, y, z]).collect()
}

/// `bezier_handle_calc_length_v3`.
fn bezier_handle_calc_length(co_a: Float3, no_a: Float3, co_b: Float3, no_b: Float3) -> f32 {
    let dot = dot_v3(no_a, no_b);
    let mut fac = 1.333_333;
    if dot < 0.0 {
        // The nearer to a straight line, the shorter.
        let t = 1.0 + dot;
        fac = fac * t + 0.75 * (1.0 - t);
    }
    let cross = cross_v3(no_a, no_b);
    let co_a_ofs =
        if len_squared_v3(cross) > f32::EPSILON { closest_to_line_v3(co_b, co_a, add_v3(cross, co_a)).0 } else { co_a };
    len_v3v3(co_a_ofs, co_b) * 0.5 * fac
}

/// `bm_edgeloop_vert_tag`.
fn edgeloop_vert_tag(bm: &mut BMesh, l: &EdgeLoop, tag: bool) {
    for &v in &l.verts {
        bm.verts[v].set(BM_ELEM_TAG, tag);
    }
}

/// `bm_vert_is_tag_edge_connect`.
fn vert_is_tag_edge_connect(bm: &BMesh, v: VertId) -> bool {
    bm.edges_of_vert(v).any(|e| bm.oflag_test(e, EDGE_RING) && bm.verts[bm.edges[e].other_vert(v)].test(BM_ELEM_TAG))
}

/// `bm_edgeloop_check_overlap_all`: every vertex of both has an edge of the ring to the other.
fn check_overlap_all(bm: &mut BMesh, a: &EdgeLoop, b: &EdgeLoop) -> bool {
    let mut ok = true;
    for (from, to) in [(a, b), (b, a)] {
        edgeloop_vert_tag(bm, from, false);
        edgeloop_vert_tag(bm, to, true);
        ok = ok && from.verts.iter().all(|&v| vert_is_tag_edge_connect(bm, v));
    }
    edgeloop_vert_tag(bm, a, false);
    edgeloop_vert_tag(bm, b, false);
    ok
}

/// `bm_edgering_pair_calc`: which rims are connected. Where a pair comes from a set of addresses in the
/// original, the rim that was found first comes first here.
fn edgering_pair_calc(bm: &BMesh, rims: &[EdgeLoop]) -> Vec<[usize; 2]> {
    let mut rim_of_vert: FxHashMap<VertId, usize> = FxHashMap::default();
    for (i, l) in rims.iter().enumerate() {
        for &v in &l.verts {
            rim_of_vert.entry(v).or_insert(i);
        }
    }
    let mut pairs = Vec::new();
    for (i, l) in rims.iter().enumerate() {
        let Some(&v) = l.verts.first() else { continue };
        for e in bm.edges_of_vert(v).filter(|&e| bm.oflag_test(e, EDGE_RING)) {
            if let Some(&other) = rim_of_vert.get(&bm.edges[e].other_vert(v)) {
                let pair = [i.min(other), i.max(other)];
                if !pairs.contains(&pair) {
                    pairs.push(pair);
                }
            }
        }
    }
    pairs
}

/// `bm_edge_subdiv_as_loop`: cuts an edge; its vertices from `v_a`'s far end.
fn edge_subdiv_as_loop(bm: &mut BMesh, e: EdgeId, v_a: VertId, cuts: usize) -> EdgeLoop {
    let [v1, v2] = bm.verts_of_edge(e);
    let mut verts = vec![v1];
    verts.extend(bm.edge_split_n(e, cuts));
    verts.push(v2);
    let mut l = EdgeLoop::from_verts(verts, false);
    if v_a == v1 {
        l.flip();
    }
    l
}

/// `bm_vert_calc_surface_tangent`: the way the surface goes on from a vertex of a rim.
fn vert_calc_surface_tangent(bm: &BMesh, v: VertId) -> Float3 {
    // Of the faces between the rims, and of the others.
    let (mut no_inner, mut no_outer) = ([0.0; 3], [0.0; 3]);
    let (mut found_inner, mut found_outer, mut found_outer_tag) = (false, false, false);
    for e in bm.edges_of_vert(v).filter(|&e| !bm.edge_is_wire(e) && bm.oflag_test(e, EDGE_RIM)) {
        for l in bm.loops_of_edge(e) {
            let no = bm.edge_calc_face_tangent(l);
            let f = bm.loops[l].f;
            if bm.oflag_test(f, FACE_SHARED) {
                no_inner = add_v3(no_inner, no);
                found_inner = true;
            } else {
                no_outer = add_v3(no_outer, no);
                found_outer = true;
                found_outer_tag |= bm.oflag_test(f, FACE_OUT);
            }
        }
    }
    let no = if found_inner && found_outer_tag {
        // Between two rings: the mean of both.
        add_v3(normalize_v3(negate_v3(no_outer)).0, normalize_v3(no_inner).0)
    } else if found_outer {
        negate_v3(no_outer)
    } else {
        no_inner
    };
    normalize_v3(no).0
}

/// `LoopPairStore`: the surface's direction at the vertices of two rims, from before anything is cut.
type Tangents = FxHashMap<VertId, Float3>;

/// `bm_edgering_pair_store_create`.
fn pair_store_create(bm: &mut BMesh, a: &EdgeLoop, b: &EdgeLoop, interp: Interp) -> Tangents {
    let mut tangents = Tangents::default();
    if interp != Interp::Surface {
        return tangents;
    }
    for &v in a.verts.iter().chain(&b.verts) {
        bm.oflag_enable(v, VERT_SHARED);
    }
    let edges: Vec<EdgeId> = a.edges(bm).into_iter().chain(b.edges(bm)).collect();
    let faces: Vec<FaceId> = edges.iter().flat_map(|&e| bm.faces_of_edge(e)).collect();
    for &f in &faces {
        if bm.verts_of_face(f).all(|v| bm.oflag_test(v, VERT_SHARED)) {
            bm.oflag_enable(f, FACE_SHARED);
        }
    }
    for &v in a.verts.iter().chain(&b.verts) {
        tangents.insert(v, vert_calc_surface_tangent(bm, v));
    }
    for &v in a.verts.iter().chain(&b.verts) {
        bm.oflag_disable(v, VERT_SHARED);
    }
    for f in faces {
        bm.oflag_disable(f, FACE_SHARED);
    }
    tangents
}

/// The settings.
struct Params {
    interp: Interp,
    cuts: usize,
    smooth: f32,
    /// How wide every loop is.
    falloff: Option<Array<f32>>,
}

/// Triangles that stand for a place along the path: where it is, which way it goes and how wide it is.
fn path_triangles(
    path: &Array<Float3>,
    no_a: Float3,
    no_b: Float3,
    falloff: Option<&Array<f32>>,
) -> Array<[Float3; 3]> {
    let resolu = path.len();
    let mut directions: Array<Float3> = Array::new(resolu);
    directions[0] = no_a;
    directions[resolu - 1] = negate_v3(no_b);
    for i in 1..resolu - 1 {
        directions[i] = bisect_v3(path[i - 1], path[i], path[i + 1]);
    }
    let mut quat = normalize_qt(vec_to_quat(directions[0], 5, 1));
    let mut tris = Array::with_capacity(resolu);
    for i in 0..resolu {
        if i > 0 {
            // Turned as little as the path needs.
            let angle = angle_normalized_v3v3(directions[i - 1], directions[i]);
            if angle > 0.0 {
                let q = axis_angle_to_quat(cross_v3(directions[i - 1], directions[i]), angle);
                quat = normalize_qt(mul_qt(q, quat));
            }
        }
        let size = falloff.map_or(1.0, |f| f[i]);
        let corners = [[0.0; 3], [size, 0.0, 0.0], [0.0, size, 0.0]];
        tris.push(corners.map(|co| add_v3(mul_qt_v3(quat, co), path[i])));
    }
    tris
}

/// `bm_edgering_pair_interpolate`: puts the new vertices in their places.
fn pair_interpolate(
    bm: &mut BMesh,
    tangents: &Tangents,
    a: &mut EdgeLoop,
    b: &mut EdgeLoop,
    ring: &[EdgeLoop],
    p: &Params,
) {
    let it = p.cuts + 1;
    a.calc_center(bm);
    b.calc_center(bm);
    let (is_a_valid, is_b_valid) = (a.calc_normal(bm), b.calc_normal(bm));
    let el_dir = sub_v3(a.co, b.co);
    let no = normalize_v3(el_dir).0;
    // An open rim in a line has no normal of its own.
    if !is_a_valid {
        a.calc_normal_aligned(bm, no);
    }
    if !is_b_valid {
        b.calc_normal_aligned(bm, no);
    }
    let no_a = if dot_v3(a.no, el_dir) > 0.0 { negate_v3(a.no) } else { a.no };
    let no_b = if dot_v3(b.no, el_dir) < 0.0 { negate_v3(b.no) } else { b.no };
    let path = || bezier_points(a.co, no_a, b.co, no_b, p.smooth, it);

    /// Where a vertex goes: by its number along the way, its place now and the ends of its loop.
    type Place<'a> = dyn Fn(usize, Float3, (VertId, VertId), &BMesh) -> Float3 + 'a;
    let mut place = |f: &Place<'_>| {
        for l in ring {
            let (Some(&v_a), Some(&v_b)) = (l.verts.first(), l.verts.last()) else { continue };
            for (i, &v) in l.verts.iter().enumerate().take(it).skip(1) {
                let co = f(i, bm.verts[v].co, (v_a, v_b), bm);
                bm.verts[v].co = co;
            }
        }
    };
    match p.interp {
        Interp::Linear => {
            let Some(falloff) = &p.falloff else { return };
            place(&|i, co, _, _| interp_v3(interp_v3(a.co, b.co, i as f32 / it as f32), co, falloff[i]));
        }
        Interp::Path => {
            let tris = path_triangles(&path(), no_a, no_b, p.falloff.as_ref());
            let (tri_sta, tri_end) = (tris[0], tris[it]);
            place(&|i, _, (v_a, v_b), bm| {
                let co_a = transform_point_by_tri_v3(bm.verts[v_a].co, tris[i], tri_sta);
                let co_b = transform_point_by_tri_v3(bm.verts[v_b].co, tris[i], tri_end);
                interp_v3(co_a, co_b, i as f32 / it as f32)
            });
        }
        Interp::Surface => {
            let path = p.falloff.as_ref().map(|falloff| (path(), falloff));
            for l in ring {
                let (Some(&v_a), Some(&v_b)) = (l.verts.first(), l.verts.last()) else { continue };
                let tangent = |v: VertId| tangents.get(&v).copied().unwrap_or_default();
                let (co_a, co_b) = (bm.verts[v_a].co, bm.verts[v_b].co);
                let points = bezier_points(co_a, tangent(v_a), co_b, tangent(v_b), p.smooth, it);
                for (i, &v) in l.verts.iter().enumerate().take(it).skip(1) {
                    let co = points[i];
                    bm.verts[v].co = path.as_ref().map_or(co, |(path, f)| interp_v3(path[i], co, f[i]));
                }
            }
        }
    }
}

/// `bm_face_slice`: cuts a face of the ring along its rim, between the cuts of its other edges.
fn face_slice(bm: &mut BMesh, l: LoopId, cuts: usize) {
    let mut l_new = l;
    for _ in 0..cuts {
        let this = bm.loops[l_new];
        let Some((_, l)) = bm.face_split(this.f, this.prev, bm.loops[this.next].next, None, false) else { break };
        let this = bm.loops[l];
        let other = bm.loops[this.radial_next];
        l_new = if bm.faces[this.f].len < bm.faces[other.f].len { this.radial_next } else { l };
        bm.oflag_enable(this.f, FACE_OUT);
        bm.oflag_enable(other.f, FACE_OUT);
    }
}

/// `bm_edgering_pair_order_is_flipped`: the rims run in opposite directions.
fn pair_order_is_flipped(bm: &BMesh, a: &EdgeLoop, b: &EdgeLoop) -> bool {
    let (&[a1, a2, ..], &[b1, b2, ..]) = (a.verts.as_slice(), b.verts.as_slice()) else { return false };
    let has_edge = |v1: VertId, v2: VertId| bm.edge_exists(v1, v2).is_some();
    // The last one that is still connected to the other rim's first edge.
    let step = |l: &EdgeLoop, first: VertId, v1: VertId, v2: VertId| {
        let rest = l.verts.iter().skip(1).copied();
        rest.take_while(|&v| has_edge(v, v1) || has_edge(v, v2)).last().unwrap_or(first)
    };
    let (a_step, b_step) = (step(a, a1, b1, b2), step(b, b1, a1, a2));
    !(has_edge(a_step, b_step) || has_edge(a2, b_step) || has_edge(b2, a_step))
}

/// `bm_edgering_pair_order`: makes both rims start at the same edge and run the same way.
fn pair_order(bm: &mut BMesh, a: &EdgeLoop, b: &mut EdgeLoop) {
    let (Some(&a_first), Some(&b_first)) = (a.verts.first(), b.verts.first()) else { return };
    edgeloop_vert_tag(bm, a, false);
    edgeloop_vert_tag(bm, b, true);
    let is_ring = |e: EdgeId| bm.oflag_test(e, EDGE_RING);
    if a.is_closed && b.is_closed {
        let mut others = bm.edges_of_vert(a_first).filter(|&e| is_ring(e)).map(|e| bm.edges[e].other_vert(a_first));
        let v_other = others.find(|&v| bm.verts[v].test(BM_ELEM_TAG));
        let rotate = |b: &mut EdgeLoop| {
            let at = b.verts.iter().position(|&v| Some(v) == v_other);
            b.verts.rotate_left(at.unwrap_or(0));
        };
        rotate(b);
        if pair_order_is_flipped(bm, a, b) {
            b.flip();
            rotate(b);
        }
    } else if !bm.edge_exists(a_first, b_first).is_some_and(is_ring) {
        // Already begins at the same end otherwise.
        b.flip();
    }
    edgeloop_vert_tag(bm, b, false);
}

/// `bm_edgering_pair_subdiv`: cuts the edges between two rims, then the faces.
fn pair_subdiv(bm: &mut BMesh, a: &EdgeLoop, b: &EdgeLoop, cuts: usize) -> Vec<EdgeLoop> {
    edgeloop_vert_tag(bm, a, false);
    edgeloop_vert_tag(bm, b, true);
    let (mut edges, mut faces): (Vec<EdgeId>, Vec<FaceId>) = (Vec::new(), Vec::new());
    for &v in &a.verts {
        let around: Vec<EdgeId> = bm.edges_of_vert(v).collect();
        for e in around {
            if bm.oflag_test(e, EDGE_IN_STACK) || !bm.verts[bm.edges[e].other_vert(v)].test(BM_ELEM_TAG) {
                continue;
            }
            bm.oflag_enable(e, EDGE_IN_STACK);
            edges.push(e);
            let around: Vec<FaceId> = bm.faces_of_edge(e).collect();
            for f in around {
                if bm.oflag_test(f, FACE_OUT) && !bm.oflag_test(f, FACE_IN_STACK) {
                    bm.oflag_enable(f, FACE_IN_STACK);
                    faces.push(f);
                }
            }
        }
    }
    let mut ring = Vec::with_capacity(edges.len());
    while let Some(e) = edges.pop() {
        bm.oflag_disable(e, EDGE_IN_STACK);
        bm.oflag_disable(e, EDGE_RING);
        let [v1, v2] = bm.verts_of_edge(e);
        let v_other = if bm.verts[v1].test(BM_ELEM_TAG) { v1 } else { v2 };
        ring.push(edge_subdiv_as_loop(bm, e, v_other, cuts));
    }
    while let Some(f) = faces.pop() {
        bm.oflag_disable(f, FACE_IN_STACK);
        let l_rim = bm.loops_of_face(f).find(|&l| bm.oflag_test(bm.loops[l].e, EDGE_RIM));
        if let Some(l) = l_rim {
            face_slice(bm, l, cuts);
        }
    }
    for l in &ring {
        edgeloop_vert_tag(bm, l, false);
    }
    edgeloop_vert_tag(bm, b, false);
    ring
}

/// `bm_edgering_pair_ringsubd`.
fn pair_ringsubd(bm: &mut BMesh, tangents: &Tangents, a: &mut EdgeLoop, b: &mut EdgeLoop, p: &Params) {
    pair_order(bm, a, b);
    let ring = pair_subdiv(bm, a, b, p.cuts);
    pair_interpolate(bm, tangents, a, b, &ring, p);
}

pub(crate) fn bmo_subdivide_edgering_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let s = &op.slots_in;
    let cuts = usize::try_from(s.int("cuts")).unwrap_or(0);
    let shape_factor = s.float("profile_shape_factor");
    let profile_shape = s.int("profile_shape");
    let falloff = (shape_factor != 0.0).then(|| {
        (0..cuts + 2)
            .map(|i| {
                let fac = i as f32 / (cuts + 1) as f32;
                let fac = (1.0 - 2.0 * (0.5 - fac).abs()).abs();
                1.0 + subd_falloff_calc(profile_shape, fac) * shape_factor
            })
            .collect()
    });
    let interp = match s.int("interp_mode") {
        0 => Interp::Linear,
        1 => Interp::Path,
        _ => Interp::Surface,
    };
    let p = Params { interp, cuts, smooth: s.float("smooth"), falloff };

    // Faces with two or more edges of the ring are cut; their other edges are the rims.
    bm.oflag_enable_all(s.elems("edges"), BM_EDGE, EDGE_RING);
    bm.elem_hflag_disable_all(BM_VERT, BM_ELEM_TAG, false);
    for e in s.edges("edges") {
        let faces: Vec<FaceId> = bm.faces_of_edge(e).collect();
        for f in faces {
            if bm.faces[f].len > 4 || bm.oflag_test(f, FACE_OUT) {
                continue;
            }
            let edges: Vec<EdgeId> = bm.edges_of_face(f).collect();
            if edges.iter().any(|&e2| e2 != e && bm.oflag_test(e2, EDGE_RING)) {
                bm.oflag_enable(f, FACE_OUT);
                for e in edges {
                    if !bm.oflag_test(e, EDGE_RING) {
                        bm.oflag_enable(e, EDGE_RIM);
                    }
                }
            }
        }
    }
    let mut rims = bm.edgeloops_find(|bm, e| bm.oflag_test(e, EDGE_RIM), false);
    let pairs = match rims.len() {
        0 | 1 => {
            bm.error_raise(op, ErrorLevel::Cancel, "No edge rings found");
            return;
        }
        2 => vec![[0, 1]],
        _ => edgering_pair_calc(bm, &rims),
    };
    if pairs.is_empty() {
        bm.error_raise(op, ErrorLevel::Cancel, "Edge-rings are not connected");
        return;
    }
    // All directions are worked out before anything is cut.
    let mut stores = Vec::with_capacity(pairs.len());
    for &[i, j] in &pairs {
        let (Some(a), Some(b)) = (rims.get(i), rims.get(j)) else { continue };
        let ok = check_overlap_all(bm, a, b);
        stores.push(if ok { Some(pair_store_create(bm, a, b, p.interp)) } else { None });
    }
    if let [None] = stores.as_slice()
        && rims.len() == 2
    {
        bm.error_raise(op, ErrorLevel::Cancel, "Edge-ring pair isn't connected");
        return;
    }
    let mut changed = false;
    for (pair, store) in pairs.into_iter().zip(stores) {
        let Some(tangents) = store else { continue };
        if let Ok([a, b]) = rims.get_disjoint_mut(pair) {
            pair_ringsubd(bm, &tangents, a, b, &p);
            changed = true;
        }
    }
    if changed {
        op.slots_out.set_elems("faces.out", bm.elems_with_oflag(BM_FACE, FACE_OUT));
    }
}
