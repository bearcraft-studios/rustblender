// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_dissolve.cc (v5.3.1).

//! Dissolving: removing vertices, edges or faces so that what is around them closes up.

use crate::bmesh_class::{
    BM_EDGE, BM_ELEM_HIDDEN, BM_ELEM_SELECT, BM_ELEM_TAG, BM_FACE, BMesh, EdgeId, FaceId, LoopId, VertId,
};
use crate::bmesh_decimate_dissolve::{Delimit, decimate_dissolve};
use crate::bmesh_delete::DeleteContext;
use crate::bmesh_iterators::{Cursor, EdgesOfVert, LoopsOfFace, LoopsOfVert};
use crate::bmesh_operators::BMOperator;
use crate::bmesh_walkers::{IslandWalker, WalkMask};
use blenlib::math_base::interpf;
use blenlib::math_vector::{angle_on_axis_v3v3_v3, angle_v3v3v3, dot_v3, len_v3v3, normalize_v3, sub_v3};
use std::f32::consts::{FRAC_PI_2, PI};
use std::f64::consts::PI as PI_64;

const FACE_MARK: i16 = 1;
const FACE_ORIG: i16 = 2;
const FACE_NEW: i16 = 4;
const FACE_TAG: i16 = 8;

const EDGE_TAG: i16 = 2;
const EDGE_ISGC: i16 = 8;
const EDGE_CHAIN: i16 = 16;

const VERT_MARK: i16 = 1;
const VERT_TAG: i16 = 2;
const VERT_MARK_PAIR: i16 = 4;
const VERT_ISGC: i16 = 8;
const VERT_MARK_TEAR: i16 = 16;

/// `bmo_vert_calc_edge_angle_blended`: how much the line bends at a vertex with two edges. Where the
/// faces beside it are folded over, what counts is the angle seen along the vertex's normal.
fn vert_calc_edge_angle_blended(bm: &BMesh, v: VertId) -> f32 {
    let Some((e_a, e_b)) = bm.vert_edge_pair(v) else { return 0.0 };
    let co = bm.verts[v].co;
    let [co_a, co_b] = [e_a, e_b].map(|e| bm.verts[bm.edges[e].other_vert(v)].co);
    let angle = (PI_64 - f64::from(angle_v3v3v3(co_a, co, co_b))) as f32;
    let Some((f_a, f_b)) = bm.edge_face_pair(bm.verts[v].e) else { return angle };
    let raw_factor = (-dot_v3(bm.face_calc_normal(f_a), bm.face_calc_normal(f_b))).clamp(0.0, 1.0);
    let on_axis = angle_on_axis_v3v3_v3(sub_v3(co_a, co), sub_v3(co_b, co), bm.verts[v].no);
    let normal_angle = (PI_64 - f64::from(on_axis)) as f32;
    interpf(angle, normal_angle, raw_factor)
}

/// `bm_vert_collapse_edge_and_merge`: removes a vertex between two edges, which become one that is
/// hidden only if both were.
fn vert_collapse_edge_and_merge(bm: &mut BMesh, v: VertId, do_del: bool) {
    if let Some((e_a, e_b)) = bm.vert_edge_pair(v) {
        bm.edge_flag_merge_ex(e_a, e_b, BM_ELEM_HIDDEN);
    }
    let Some(e_new) = bm.vert_collapse_edge(bm.verts[v].e, v, do_del, true, true) else { return };
    // A visible edge can't have a hidden vertex.
    if !bm.edges[e_new].test(BM_ELEM_HIDDEN) && bm.edge_is_any_vert_flag_test(e_new, BM_ELEM_HIDDEN) {
        if bm.edges[e_new].test(BM_ELEM_SELECT) {
            bm.edge_select_set_noflush(e_new, false);
        }
        bm.edges[e_new].enable(BM_ELEM_HIDDEN);
    }
}

/// `bm_face_split`: cuts the corners of marked vertices off the faces around them.
fn face_split(bm: &mut BMesh, oflag: i16, use_edge_delete: bool) {
    let mut edge_delete_verts = Vec::new();
    let mut at = 0;
    while let Some(v) = bm.verts.step(&mut at) {
        if !bm.oflag_test(v, oflag) || bm.vert_is_edge_pair(v) {
            continue;
        }
        let mut loops = LoopsOfVert::new(bm, v);
        while let Some(l) = loops.step(bm) {
            let this = bm.loops[l];
            if bm.faces[this.f].len > 3
                && !bm.oflag_test(bm.loops[this.next].v, oflag)
                && !bm.oflag_test(bm.loops[this.prev].v, oflag)
            {
                bm.face_split(this.f, this.next, this.prev, None, true);
            }
        }
        if use_edge_delete {
            edge_delete_verts.push(v);
        }
    }
    while let Some(v) = edge_delete_verts.pop() {
        while let Some(e) = bm.verts[v].e.opt() {
            bm.edge_kill(e);
        }
    }
}

pub(crate) fn bmo_dissolve_faces_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let use_verts = op.slots_in.bool("use_verts");
    if use_verts {
        let verts: Vec<VertId> = bm.verts.ids().collect();
        for v in verts {
            bm.oflag_set(v, VERT_MARK, !bm.vert_is_edge_pair(v));
        }
    }
    bm.oflag_enable_all(op.slots_in.elems("faces"), BM_FACE, FACE_MARK | FACE_TAG);

    // Faces that are connected become one.
    let mut regions: Vec<Vec<FaceId>> = Vec::new();
    for f in op.slots_in.faces("faces") {
        if !bm.oflag_test(f, FACE_TAG) {
            continue;
        }
        let faces = IslandWalker::new(WalkMask { face: FACE_MARK, ..WalkMask::default() }, true).walk(bm, f);
        if faces.len() >= 2 {
            for &f in &faces {
                bm.oflag_disable(f, FACE_TAG);
                bm.oflag_enable(f, FACE_ORIG);
            }
            regions.push(faces);
        }
    }

    let mut totface_target = bm.totface();
    for faces in regions {
        let mut double = None;
        match bm.faces_join(&faces, true, Some(&mut double)) {
            Some(mut f_new) => {
                totface_target -= faces.len() - 1;
                if let Some(f_double) = double {
                    bm.face_kill(f_new);
                    totface_target -= 1;
                    f_new = f_double;
                }
                // It took the flags of the first face.
                bm.oflag_disable(f_new, FACE_ORIG);
                bm.oflag_enable(f_new, FACE_NEW);
            }
            None => faces.into_iter().for_each(|f| bm.oflag_disable(f, FACE_ORIG)),
        }
    }
    // Joining removes the faces, but not always what was between them.
    if totface_target != bm.totface() {
        let geom = bm.elems_with_oflag(BM_FACE, FACE_ORIG);
        bm.op_call("delete", |s| {
            s.set_elems("geom", geom);
            s.set_int("context", DeleteContext::Faces as i32);
        });
    }

    if use_verts {
        let mut it = bm.verts.iter_mutable();
        while let Some(v) = it.step(&bm.verts) {
            if bm.oflag_test(v, VERT_MARK) && bm.vert_is_edge_pair(v) {
                vert_collapse_edge_and_merge(bm, v, true);
            }
        }
    }
    op.slots_out.set_elems("region.out", bm.elems_with_oflag(BM_FACE, FACE_NEW));
}

/// `bmo_find_end_of_chain`: follows vertices with two edges from `e` on, marking the edges with
/// `edge_oflag`; `None` when the chain comes round or meets a marked edge.
fn find_end_of_chain(bm: &mut BMesh, mut e: EdgeId, mut v: VertId, edge_oflag: i16) -> Option<VertId> {
    let v_init = v;
    while bm.vert_is_edge_pair(v) {
        e = bm.disk_edge_next(e, v);
        v = bm.edges[e].other_vert(v);
        if bm.oflag_test(e, edge_oflag) {
            return None;
        }
        bm.oflag_enable(e, edge_oflag);
        if v == v_init {
            return None;
        }
    }
    Some(v)
}

/// `bmo_vert_touches_unselected_face`: a corner at the vertex has no edge that is dissolved.
fn vert_touches_unselected_face(bm: &BMesh, v: VertId) -> bool {
    !bm.oflag_test(v, VERT_MARK)
        && bm.loops_of_vert(v).any(|l_a| {
            let l_b = bm.loop_other_edge_loop(l_a, v);
            !bm.oflag_test(bm.loops[l_a].e, EDGE_TAG) && !bm.oflag_test(bm.loops[l_b].e, EDGE_TAG)
        })
}

/// `bmo_vert_tagged_edges_count_at_most`.
fn vert_tagged_edges_count_at_most(bm: &BMesh, v: VertId, edge_oflag: i16, max: usize) -> usize {
    bm.edges_of_vert(v).filter(|&e| bm.oflag_test(e, edge_oflag)).take(max).count()
}

/// Removes edges without faces and vertices without edges that were part of the dissolved faces.
fn remove_loose_edges(bm: &mut BMesh) {
    let mut it = bm.edges.iter_mutable();
    while let Some(e) = it.step(&bm.edges) {
        if bm.edge_is_wire(e) && bm.oflag_test(e, EDGE_ISGC) {
            bm.edge_kill(e);
        }
    }
}

fn remove_loose_verts(bm: &mut BMesh) {
    let mut it = bm.verts.iter_mutable();
    while let Some(v) = it.step(&bm.verts) {
        if bm.verts[v].e.is_none() && bm.oflag_test(v, VERT_ISGC) {
            bm.vert_kill(v);
        }
    }
}

/// `bmo_dissolve_edges_init`: the angle limit starts at half a turn, which leaves no vertex out.
pub(crate) fn bmo_dissolve_edges_init(op: &mut BMOperator) {
    op.slots_in.set_float("angle_threshold", PI);
}

pub(crate) fn bmo_dissolve_edges_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let angle_epsilon = (0.0001f64 * (180.0 / PI_64)) as f32;
    let angle_threshold = op.slots_in.float("angle_threshold");
    let use_verts = op.slots_in.bool("use_verts") && angle_threshold > angle_epsilon;
    let dissolve_all = f64::from(angle_threshold) > PI_64 - f64::from(angle_epsilon);
    let use_face_split = op.slots_in.bool("use_face_split");
    let use_preserve_quads = op.slots_in.bool("use_preserve_quads");
    let edges = op.slots_in.edges("edges");

    if use_face_split || use_verts {
        bm.oflag_enable_all(op.slots_in.elems("edges"), BM_EDGE, EDGE_TAG);
    }
    for &e in &edges {
        let [v1, v2] = bm.verts_of_edge(e);
        if bm.vert_is_edge_pair(v1) || bm.vert_is_edge_pair(v2) {
            bm.oflag_enable(e, EDGE_CHAIN);
        }
        let Some((f_a, f_b)) = bm.edge_face_pair(e) else { continue };
        for f in [f_a, f_b] {
            let mut loops = LoopsOfFace::new(bm, f);
            while let Some(l) = loops.step(bm) {
                bm.oflag_enable(bm.loops[l].v, VERT_ISGC);
                bm.oflag_enable(bm.loops[l].e, EDGE_ISGC);
            }
        }
        // All of a chain is dissolved with one of its edges.
        if use_verts && bm.oflag_test(e, EDGE_CHAIN) {
            find_end_of_chain(bm, e, v1, EDGE_TAG);
            find_end_of_chain(bm, e, v2, EDGE_TAG);
        }
    }

    if use_verts {
        for &e in &edges {
            let Some((f_a, f_b)) = bm.edge_face_pair(e) else { continue };
            for v_edge in bm.verts_of_edge(e) {
                // Two triangles become a quad.
                if use_preserve_quads
                    && bm.faces[f_a].len == 3
                    && bm.faces[f_b].len == 3
                    && vert_tagged_edges_count_at_most(bm, v_edge, EDGE_TAG, 2) == 1
                {
                    continue;
                }
                let end = if bm.vert_is_edge_pair(v_edge) {
                    find_end_of_chain(bm, e, v_edge, EDGE_CHAIN)
                } else {
                    Some(v_edge)
                };
                let Some(v_edge) = end else { continue };
                if vert_touches_unselected_face(bm, v_edge)
                    && vert_tagged_edges_count_at_most(bm, v_edge, EDGE_TAG, 2) != 1
                {
                    continue;
                }
                bm.oflag_enable(v_edge, VERT_MARK);
            }
        }
    }

    if use_face_split {
        let verts: Vec<VertId> = bm
            .verts
            .ids()
            .filter(|&v| bm.edges_of_vert(v).filter(|&e| !bm.oflag_test(e, EDGE_TAG)).take(3).count() <= 2)
            .collect();
        verts.into_iter().for_each(|v| bm.oflag_enable(v, VERT_TAG));
        face_split(bm, VERT_TAG, false);
    }

    for &e in &edges {
        if let Some((l_a, l_b)) = bm.edge_loop_pair(e) {
            bm.faces_join_pair(l_a, l_b, false, None);
        }
    }
    remove_loose_edges(bm);
    remove_loose_verts(bm);

    if use_verts {
        // Judged all at once, as removing one changes the angle at the next.
        let marked: Vec<VertId> = bm.verts.ids().filter(|&v| bm.oflag_test(v, VERT_MARK)).collect();
        for v in marked {
            let keep = match bm.vert_edge_pair(v) {
                None => true,
                Some(_) if dissolve_all => false,
                Some((e_a, e_b)) if bm.oflag_test(e_a, EDGE_CHAIN) || bm.oflag_test(e_b, EDGE_CHAIN) => false,
                Some(_) => vert_calc_edge_angle_blended(bm, v) > angle_threshold - angle_epsilon,
            };
            if keep {
                bm.oflag_disable(v, VERT_MARK);
            }
        }
        let mut it = bm.verts.iter_mutable();
        while let Some(v) = it.step(&bm.verts) {
            if bm.oflag_test(v, VERT_MARK) && bm.vert_is_edge_pair(v) {
                vert_collapse_edge_and_merge(bm, v, true);
            }
        }
    }
}

pub(crate) fn bmo_dissolve_verts_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let verts = op.slots_in.verts("verts");
    for &v in &verts {
        bm.oflag_enable(v, VERT_MARK | VERT_ISGC);
    }
    if op.slots_in.bool("use_face_split") {
        face_split(bm, VERT_MARK, false);
    }
    if op.slots_in.bool("use_boundary_tear") {
        for &v in &verts {
            if !bm.vert_is_edge_pair(v) && bm.vert_is_boundary(v) {
                bm.oflag_enable(v, VERT_MARK_TEAR);
            }
        }
        face_split(bm, VERT_MARK_TEAR, true);
    }

    for &v in &verts {
        let loops: Vec<LoopId> = bm.loops_of_vert(v).collect();
        for &l_first in &loops {
            let mut walk = LoopsOfFace::from_loop(l_first);
            while let Some(l) = walk.step(bm) {
                bm.oflag_enable(bm.loops[l].v, VERT_ISGC);
                bm.oflag_enable(bm.loops[l].e, EDGE_ISGC);
            }
        }
        // Wire edges at a vertex with faces go.
        if let Some(&l) = loops.last() {
            let e_first = bm.loops[l].e;
            let mut e = e_first;
            loop {
                let e_next = bm.disk_edge_next(e, v);
                if bm.edge_is_wire(e) {
                    bm.edge_kill(e);
                }
                e = e_next;
                if e == e_first {
                    break;
                }
            }
        }
    }
    for &v in &verts {
        if bm.vert_is_edge_pair(v) {
            bm.oflag_enable(v, VERT_MARK_PAIR);
        }
    }
    for &v in &verts {
        if bm.oflag_test(v, VERT_MARK_PAIR) {
            continue;
        }
        let mut disk = EdgesOfVert::new(bm, v);
        while let Some(e) = disk.step(bm) {
            if let Some((l_a, l_b)) = bm.edge_loop_pair(e) {
                bm.faces_join_pair(l_a, l_b, false, None);
            }
        }
    }
    remove_loose_edges(bm);
    for &v in &verts {
        if bm.vert_is_edge_pair(v) {
            // The vertex stays for now, as it may be in the list again.
            vert_collapse_edge_and_merge(bm, v, false);
        }
    }
    remove_loose_verts(bm);
}

pub(crate) fn bmo_dissolve_limit_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let angle_limit = op.slots_in.float("angle_limit");
    decimate_dissolve(
        bm,
        if angle_limit < FRAC_PI_2 { angle_limit } else { FRAC_PI_2 },
        op.slots_in.bool("use_dissolve_boundaries"),
        Delimit::from_bits(op.slots_in.int("delimit")),
        &op.slots_in.verts("verts"),
        &op.slots_in.edges("edges"),
        FACE_NEW,
    );
    op.slots_out.set_elems("region.out", bm.elems_with_oflag(BM_FACE, FACE_NEW));
}

const EDGE_MARK: i16 = 1;
const EDGE_COLLAPSE: i16 = 2;

/// `bm_mesh_edge_collapse_flagged`.
fn edge_collapse_flagged(bm: &mut BMesh, oflag: i16) {
    let edges = bm.elems_with_oflag(BM_EDGE, oflag);
    bm.op_call("collapse", |s| {
        s.set_elems("edges", edges);
        s.set_bool("uvs", true);
    });
}

pub(crate) fn bmo_dissolve_degenerate_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let dist = op.slots_in.float("dist");
    let dist_sq = dist * dist;
    bm.oflag_enable_all(op.slots_in.elems("edges"), BM_EDGE, EDGE_MARK);

    // Edges without length.
    let short: Vec<EdgeId> =
        bm.edges.ids().filter(|&e| bm.oflag_test(e, EDGE_MARK) && bm.edge_calc_length_squared(e) < dist_sq).collect();
    bm.loops_flag_disable(BM_ELEM_TAG);
    if !short.is_empty() {
        short.into_iter().for_each(|e| bm.oflag_enable(e, EDGE_COLLAPSE));
        edge_collapse_flagged(bm, EDGE_COLLAPSE);
    }

    // Corners folded back on themselves: they are cut off and collapsed.
    let mut found = false;
    let mut at = 0;
    while let Some(e) = bm.edges.step(&mut at) {
        if bm.edge_is_wire(e) || !bm.oflag_test(e, EDGE_MARK) {
            continue;
        }
        let mut l_first = bm.edges[e].l;
        let mut l_iter = l_first;
        loop {
            if !bm.loops[l_iter].test(BM_ELEM_TAG) {
                bm.loops[l_iter].enable(BM_ELEM_TAG);
                let this = bm.loops[l_iter];
                let e_prev = bm.loops[this.prev].e;
                if bm.oflag_test(e_prev, EDGE_MARK)
                    && !bm.oflag_test(this.e, EDGE_COLLAPSE)
                    && !bm.oflag_test(e_prev, EDGE_COLLAPSE)
                {
                    let co = bm.loop_co(l_iter);
                    let (dir_prev, len_prev) = normalize_v3(sub_v3(bm.loop_co(this.prev), co));
                    let (dir_next, len_next) = normalize_v3(sub_v3(bm.loop_co(this.next), co));
                    let len_min = if len_prev < len_next { len_prev } else { len_next };
                    if len_v3v3(dir_prev, dir_next) * len_min <= dist {
                        let (split, reset) = collapse_corner(bm, l_iter, len_prev, len_next, dist);
                        found |= split;
                        if reset {
                            // The loops on the edge may have changed.
                            l_first = l_iter;
                        }
                    }
                }
            }
            l_iter = bm.loops[l_iter].radial_next;
            if l_iter == l_first {
                break;
            }
        }
    }
    if found {
        edge_collapse_flagged(bm, EDGE_COLLAPSE);
    }
}

/// Cuts a corner whose edges lie on each other off its face and marks the cut to be collapsed. Whether
/// anything was marked, and whether the face was changed.
fn collapse_corner(bm: &mut BMesh, l: LoopId, len_prev: f32, len_next: f32, dist: f32) -> (bool, bool) {
    let cut = |bm: &mut BMesh| {
        let this = bm.loops[l];
        let split = bm.face_split(this.f, this.prev, this.next, None, true);
        if let Some((_, l_split)) = split {
            bm.oflag_enable(bm.loops[l_split].e, EDGE_COLLAPSE);
        }
        split.is_some()
    };
    let this = bm.loops[l];
    if (len_prev - len_next).abs() <= dist {
        // Both ends meet.
        if bm.faces[this.f].len == 3 {
            bm.oflag_enable(bm.loops[this.next].e, EDGE_COLLAPSE);
            return (true, false);
        }
        let split = cut(bm);
        return (split, split);
    }
    if len_prev < len_next {
        bm.edge_split(this.e, this.v, len_prev / len_next);
        return (cut(bm), true);
    }
    if len_next < len_prev {
        bm.edge_split(bm.loops[this.prev].e, this.v, len_next / len_prev);
        return (cut(bm), true);
    }
    (false, false)
}
