// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_bridge.cc (v5.3.1).

//! Connecting loops of edges with faces.

use crate::bmesh_class::{BM_EDGE, BM_ELEM_TAG, BM_FACE, BMesh, EdgeId, FaceId, LoopId, VertId};
use crate::bmesh_core::NOP;
use crate::bmesh_edgeloop::{EdgeLoop, edgeloops_calc_order};
use crate::bmesh_error::ErrorLevel;
use crate::bmesh_operators::{BMOperator, SlotMap};
use crate::math_extra::Float3;
use blenlib::math_base::mod_i;
use blenlib::math_vector::{
    add_v3, cross_v3, dot_v3, interp_v3, is_zero, len_squared_v3, len_v3v3, normalize_v3, sub_v3,
};

const EDGE_MARK: i16 = 4;
const EDGE_OUT: i16 = 8;
const FACE_OUT: i16 = 16;

/// The settings.
#[derive(Clone, Copy, Debug)]
struct Params {
    use_merge: bool,
    merge_factor: f32,
    twist_offset: i32,
}

/// `bm_bridge_splice_loops`: merges each vertex of one loop with one of the other.
fn bridge_splice_loops(bm: &mut BMesh, a: &EdgeLoop, b: &EdgeLoop, merge_factor: f32) {
    let mut targetmap = SlotMap::default();
    for (&v_a, &v_b) in a.verts.iter().zip(&b.verts) {
        bm.data_interp_from_verts(v_a, v_b, v_b, merge_factor);
        bm.verts[v_b].co = interp_v3(bm.verts[v_a].co, bm.verts[v_b].co, merge_factor);
        targetmap.insert_elem(v_a, v_b);
    }
    bm.op_call("weld_verts", |s| s.set_map("targetmap", targetmap));
}

fn first_loop_of_vert(bm: &BMesh, v: VertId) -> Option<LoopId> {
    bm.loops_of_vert(v).next()
}

/// `bm_vert_loop_pair`: corners at both ends of an edge, to copy the data of.
fn vert_loop_pair(bm: &BMesh, v1: VertId, v2: VertId) -> (Option<LoopId>, Option<LoopId>) {
    match bm.edge_exists(v1, v2).and_then(|e| bm.edges[e].l.opt()) {
        Some(l) if bm.loops[l].v == v1 => (Some(l), Some(bm.loops[l].next)),
        Some(l) => (Some(bm.loops[l].next), Some(l)),
        None => (first_loop_of_vert(bm, v1), first_loop_of_vert(bm, v2)),
    }
}

/// `bm_edgeloop_offset_length`: how long the edges between two loops are when `b` starts at `from`.
fn offset_length(bm: &BMesh, a: &EdgeLoop, b: &EdgeLoop, from: usize, len_max: f32) -> f32 {
    let mut len = 0.0;
    for (v_a, v_b) in a.verts.iter().zip(b.verts.iter().cycle().skip(from)) {
        if !(len < len_max) {
            break;
        }
        len += len_v3v3(bm.verts[*v_a].co, bm.verts[*v_b].co);
    }
    len
}

/// `bm_bridge_best_rotation`.
fn best_rotation(bm: &BMesh, a: &EdgeLoop, b: &mut EdgeLoop) {
    let (mut best, mut len_best) = (0, f32::MAX);
    for from in 0..b.len() {
        let len = offset_length(bm, a, b, from, len_best);
        if len < len_best {
            (best, len_best) = (from, len);
        }
    }
    b.verts.rotate_left(best);
}

/// `bm_face_edges_tag_out`.
fn face_edges_tag_out(bm: &mut BMesh, f: FaceId) {
    let edges: Vec<EdgeId> = bm.edges_of_face(f).collect();
    for e in edges {
        bm.oflag_enable(e, EDGE_OUT);
    }
}

/// Turns the loops so that they run the same way and the new faces fit those beside them.
fn align_loops(bm: &BMesh, a: &mut EdgeLoop, b: &mut EdgeLoop, is_closed: bool, use_merge: bool) {
    const EPS: f32 = 0.00001;
    let el_dir = sub_v3(a.co, b.co);
    if is_closed {
        a.calc_normal(bm);
        b.calc_normal(bm);
    } else {
        let ends = |l: &EdgeLoop| {
            let co = |v: Option<&VertId>| v.map_or([0.0; 3], |&v| bm.verts[v].co);
            sub_v3(co(l.verts.first()), co(l.verts.last()))
        };
        // The direction of both as seen along the gap.
        let flat = |dir: Float3| cross_v3(cross_v3(dir, el_dir), el_dir);
        let (dir_a_orig, dir_b_orig) = (ends(a), ends(b));
        let (dir_a, dir_b) = (flat(dir_a_orig), flat(dir_b_orig));
        let dot = if is_zero(dir_a) || is_zero(dir_b) { dot_v3(dir_a_orig, dir_b_orig) } else { dot_v3(dir_a, dir_b) };
        if dot < 0.0 {
            b.flip();
        }
        let no = normalize_v3(el_dir).0;
        a.calc_normal_aligned(bm, no);
        b.calc_normal_aligned(bm, no);
    }
    let (dot_a, dot_b) = (dot_v3(a.no, el_dir), dot_v3(b.no, el_dir));
    if len_squared_v3(el_dir) < EPS || (dot_a.abs() < EPS && dot_b.abs() < EPS) {
        // Side by side.
        if dot_v3(a.no, b.no) < 0.0 {
            b.flip();
        }
    } else if (dot_a < 0.0) != (dot_b < 0.0) {
        b.flip();
    }
    if use_merge {
        return;
    }
    if dot_v3(add_v3(a.no, b.no), el_dir) < 0.0 {
        a.flip();
        b.flip();
    }
    if bm.totface() == 0 {
        return;
    }
    let votes = |l: &EdgeLoop, dir: i32| -> i32 {
        l.pairs()
            .filter_map(|(v, v_next)| Some((v, bm.edge_exists(v, v_next)?)))
            .filter(|&(_, e)| bm.edge_is_boundary(e))
            .map(|(v, e)| if bm.loops[bm.edges[e].l].v == v { dir } else { -dir })
            .sum()
    };
    let mut winding = [votes(a, 1), votes(b, -1)];
    if winding == [0, 0] {
        return;
    }
    let mut flip = [false; 2];
    for ((votes, flip), dot) in winding.iter_mut().zip(&mut flip).zip([dot_a, dot_b]) {
        if dot.abs() < EPS && *votes < 0 {
            *flip = true;
            *votes *= -1;
        }
    }
    let all = winding.iter().sum::<i32>() < 0;
    for (l, flip) in [a, b].into_iter().zip(flip) {
        if flip != all {
            l.flip();
        }
    }
}

/// Makes a face between two vertices of each loop; a triangle where `b` has the same one twice.
fn bridge_face(bm: &mut BMesh, (v_a, v_a_next): (VertId, VertId), (v_b, v_b_next): (VertId, VertId)) {
    let is_quad = v_b != v_b_next;
    let (l_a, l_a_next) = vert_loop_pair(bm, v_a, v_a_next);
    let (l_b, l_b_next) = if is_quad {
        vert_loop_pair(bm, v_b, v_b_next)
    } else {
        let l = first_loop_of_vert(bm, v_b);
        (l, l)
    };
    let (l_a, l_a_next) = (l_a.or(l_a_next), l_a_next.or(l_a));
    let (l_b, l_b_next) = (l_b.or(l_b_next), l_b_next.or(l_b));
    let f_example = l_a.or(l_b).map(|l| bm.loops[l].f);
    // Loops that touch can have a vertex twice.
    if [v_b, v_b_next].iter().any(|v| [v_a, v_a_next].contains(v)) {
        return;
    }
    let (verts, data) = if is_quad {
        (vec![v_b, v_b_next, v_a_next, v_a], vec![l_b, l_b_next, l_a_next, l_a])
    } else {
        (vec![v_b, v_a_next, v_a], vec![l_b, l_a_next, l_a])
    };
    let f = match bm.face_exists(&verts) {
        Some(f) => f,
        None => {
            let Some(f) = bm.face_create_verts(&verts, None, NOP, true) else { return };
            let loops: Vec<LoopId> = bm.loops_of_face(f).collect();
            for (l, from) in loops.into_iter().zip(data) {
                if let Some(from) = from {
                    bm.loop_attrs_copy(from, l);
                }
            }
            f
        }
    };
    if let Some(f_example) = f_example.filter(|&e| e != f) {
        bm.face_attrs_copy(f_example, f);
    }
    bm.oflag_enable(f, FACE_OUT);
    bm.faces[f].enable(BM_ELEM_TAG);
    face_edges_tag_out(bm, f);
}

/// Triangles between loops of different lengths, evened out.
fn bridge_triangulate(bm: &mut BMesh, a: &EdgeLoop, b: &EdgeLoop) {
    let faces = bm.elems_with_hflag(BM_FACE, BM_ELEM_TAG, false);
    for f in faces.iter().filter_map(|f| f.face()) {
        bm.face_normal_update(f);
    }
    if let Some(tris) = bm.op_call("triangulate", |s| s.set_elems("faces", faces)) {
        let faces = tris.slots_out.elems("faces.out");
        bm.oflag_enable_all(faces, BM_FACE, FACE_OUT);
        bm.elems_hflag_enable(faces, BM_FACE, BM_ELEM_TAG, false);
    }
    // Only edges from one loop to the other are turned.
    for (l, tag) in [(a, false), (b, true)] {
        for &v in &l.verts {
            bm.verts[v].set(BM_ELEM_TAG, tag);
        }
    }
    let faces = bm.elems_with_hflag(BM_FACE, BM_ELEM_TAG, false);
    let edges = bm.elems_all(BM_EDGE);
    let tag_out = |bm: &mut BMesh, faces: Vec<FaceId>| {
        for f in faces {
            bm.oflag_enable(f, FACE_OUT);
            face_edges_tag_out(bm, f);
        }
    };
    tag_out(bm, faces.iter().filter_map(|f| f.face()).collect());
    let beauty = bm.op_call("beautify_fill", |s| {
        s.set_elems("faces", faces);
        s.set_elems("edges", edges);
        s.set_bool("use_restrict_tag", true);
        s.set_int("method", 1);
    });
    if let Some(beauty) = beauty {
        tag_out(bm, beauty.slots_out.faces("geom.out"));
    }
}

/// `bridge_loop_pair`. Loops are turned and rotated as it needs, which the next pair sees.
fn bridge_loop_pair<'a>(bm: &mut BMesh, a: &'a mut EdgeLoop, b: &'a mut EdgeLoop, p: Params) {
    let is_closed = a.is_closed && b.is_closed;
    let (a, b) = if a.len() < b.len() { (b, a) } else { (a, b) };
    let is_uneven = a.len() != b.len();
    if is_uneven {
        bm.elem_hflag_disable_all(BM_FACE | BM_EDGE, BM_ELEM_TAG, false);
    }
    align_loops(bm, a, b, is_closed, p.use_merge);
    let mut expanded = b.clone();
    let b = if is_uneven {
        expanded.expand(bm, a.len(), None);
        &mut expanded
    } else {
        b
    };
    if is_closed {
        best_rotation(bm, a, b);
        if p.twist_offset != 0 {
            let twist = mod_i(p.twist_offset, i32::try_from(b.len()).unwrap_or(1));
            b.verts.rotate_right(usize::try_from(twist).unwrap_or(0) + 1);
        }
    }
    if p.use_merge {
        bridge_splice_loops(bm, a, b, p.merge_factor);
    } else {
        // Both go round only when both are closed.
        let pairs = |l: &EdgeLoop| EdgeLoop::from_verts(l.verts.clone(), is_closed).pairs().collect::<Vec<_>>();
        for (pair_a, pair_b) in pairs(a).into_iter().zip(pairs(b)) {
            bridge_face(bm, pair_a, pair_b);
        }
    }
    if is_uneven {
        bridge_triangulate(bm, a, b);
    }
    if !p.use_merge {
        // The loops' own edges aren't new.
        for (v, v_next) in a.pairs().chain(b.pairs()).filter(|(v, v_next)| v != v_next) {
            if let Some(e) = bm.edge_exists(v, v_next) {
                bm.oflag_disable(e, EDGE_OUT);
            }
        }
    }
}

pub(crate) fn bmo_bridge_loops_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let s = &op.slots_in;
    let use_pairs = s.bool("use_pairs");
    let p = Params {
        use_merge: s.bool("use_merge"),
        merge_factor: s.float("merge_factor"),
        twist_offset: s.int("twist_offset"),
    };
    let use_cyclic = s.bool("use_cyclic") && !p.use_merge;
    bm.oflag_enable_all(s.elems("edges"), BM_EDGE, EDGE_MARK);
    let mut eloops = bm.edgeloops_find(|bm, e| bm.oflag_test(e, EDGE_MARK), false);
    for l in &mut eloops {
        l.calc_center(bm);
    }
    let count = eloops.len();
    let error = if count < 2 {
        Some("Select at least two edge loops")
    } else if use_pairs && !count.is_multiple_of(2) {
        Some("Select an even number of loops to bridge pairs")
    } else if p.use_merge && eloops.windows(2).any(|w| matches!(w, [a, b] if a.len() != b.len())) {
        Some("Selected loops must have equal edge counts")
    } else {
        None
    };
    if let Some(msg) = error {
        bm.error_raise(op, ErrorLevel::Cancel, msg);
        return;
    }
    if count > 2 {
        if use_pairs {
            for l in &mut eloops {
                l.calc_normal(bm);
            }
        }
        eloops = edgeloops_calc_order(eloops, use_pairs);
    }
    let step = if use_pairs { 2 } else { 1 };
    for i in (0..count).step_by(step) {
        let next = if i + 1 < count {
            i + 1
        } else if use_cyclic && count > 2 {
            0
        } else {
            break;
        };
        if let Ok([a, b]) = eloops.get_disjoint_mut([i, next]) {
            bridge_loop_pair(bm, a, b, p);
        }
    }
    if !p.use_merge {
        op.slots_out.set_elems("faces.out", bm.elems_with_oflag(BM_FACE, FACE_OUT));
        op.slots_out.set_elems("edges.out", bm.elems_with_oflag(BM_EDGE, EDGE_OUT));
    }
}
