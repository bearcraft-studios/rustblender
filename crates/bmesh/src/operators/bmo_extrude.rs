// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_extrude.cc (v5.3.1).

//! Extruding faces one by one, regions, edges and vertices, and giving a region thickness.

use crate::array::Array;
use crate::bmesh_class::{
    BM_ALL_NOLOOP, BM_EDGE, BM_ELEM_HIDDEN, BM_ELEM_SEAM, BM_ELEM_SMOOTH, BM_ELEM_TAG, BM_FACE, BM_VERT, BMesh, EdgeId,
    Elem, ElemId, FaceId, LoopId, VertId,
};
use crate::bmesh_core::{NO_DOUBLE, NOP};
use crate::bmesh_delete::DeleteContext;
use crate::bmesh_operators::BMOperator;
use crate::customdata::CdType;
use crate::math_extra::{Float3, shell_v3v3_normalized_to_dist};
use blenlib::math_vector::{
    add_v3, angle_normalized_v3v3, dot_v3, madd_v3_fl, mul_v3_fl, normalize_v3, normalize_v3_length, sub_v3,
};
use std::f32::consts::{FRAC_PI_2, PI};

const EXT_INPUT: i16 = 1;
const EXT_KEEP: i16 = 2;
const EXT_DEL: i16 = 4;
const EXT_TAG: i16 = 8;

/// Puts `new` in the place of `old` in the selection history.
fn history_replace(bm: &mut BMesh, use_select_history: bool, old: impl Into<Elem>, new: impl Into<Elem>) {
    if use_select_history {
        let old = old.into();
        if let Some(ele) = bm.selected.iter_mut().find(|e| **e == old) {
            *ele = new.into();
        }
    }
}

pub(crate) fn bmo_extrude_discrete_faces_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let history = op.slots_in.bool("use_select_history");
    for f_org in op.slots_in.faces("faces") {
        bm.oflag_enable(f_org, EXT_DEL);
        let f_new = bm.face_copy(f_org, true, true);
        bm.oflag_enable(f_new, EXT_KEEP);
        history_replace(bm, history, f_org, f_new);

        let l_org_first = bm.faces[f_org].l_first;
        let (mut l_org, mut l_new) = (l_org_first, bm.faces[f_new].l_first);
        loop {
            bm.loop_attrs_copy(l_org, l_new);
            let (org_next, new_next) = (bm.loops[l_org].next, bm.loops[l_new].next);
            let verts = [org_next, new_next, l_new, l_org].map(|l| bm.loops[l].v);
            let f_side = bm.face_create_quad_tri(&verts, Some(f_org), NOP);
            let mut l_side = bm.faces[f_side].l_first;
            for from in [org_next, org_next, l_org, l_org] {
                bm.loop_attrs_copy(from, l_side);
                l_side = bm.loops[l_side].next;
            }
            let (org, new) = (bm.loops[l_org], bm.loops[l_new]);
            history_replace(bm, history, org.v, new.v);
            history_replace(bm, history, org.e, new.e);
            (l_org, l_new) = (org_next, new_next);
            if l_org == l_org_first {
                break;
            }
        }
    }
    let geom = bm.elems_with_oflag(BM_FACE, EXT_DEL);
    bm.op_call("delete", |s| {
        s.set_elems("geom", geom);
        s.set_int("context", DeleteContext::OnlyFaces as i32);
    });
    op.slots_out.set_elems("faces.out", bm.elems_with_oflag(BM_FACE, EXT_KEEP));
}

/// `bm_extrude_copy_face_loop_attributes`: a new side takes the attributes of the face beside its first
/// edge.
fn copy_face_loop_attributes(bm: &mut BMesh, f: FaceId) {
    let l_0 = bm.faces[f].l_first;
    if bm.loops[l_0].radial_next == l_0 {
        return;
    }
    let l_1 = bm.loops[l_0].next;
    let l_2 = bm.loops[l_1].next;
    let l_3 = bm.loops[l_2].next;
    let e = bm.loops[l_0].e;
    let (other_0, other_1) = (bm.edge_other_loop(e, l_0), bm.edge_other_loop(e, l_1));
    bm.face_attrs_copy(bm.loops[other_0].f, f);
    bm.faces[f].disable(BM_ELEM_HIDDEN);
    for (from, to) in [(other_0, l_0), (other_0, l_3), (other_1, l_1), (other_1, l_2)] {
        bm.loop_attrs_copy(from, to);
    }
}

/// `bm_extrude_disable_skin_root`, for some vertices: the skin modifier's root stays with the new ones.
fn disable_skin_root(bm: &mut BMesh, verts: impl IntoIterator<Item = VertId>) {
    if let Some(layer) = bm.vdata.named_layer_index(CdType::Bool, "skin_modifier_root") {
        for v in verts {
            bm.vdata.set_bool(layer, v.slot(), false);
        }
    }
}

/// The corners of the side between an edge and its copy.
fn side_verts(bm: &BMesh, e: EdgeId, e_new: EdgeId, flip: bool) -> [VertId; 4] {
    let ([v1, v2], [n1, n2]) = (bm.verts_of_edge(e), bm.verts_of_edge(e_new));
    if flip { [v2, v1, n1, n2] } else { [v1, v2, n2, n1] }
}

pub(crate) fn bmo_extrude_edge_only_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let use_normal_flip = op.slots_in.bool("use_normal_flip");
    let edges = op.slots_in.edges("edges");
    for &e in &edges {
        bm.oflag_enable(e, EXT_INPUT);
        bm.verts_of_edge(e).into_iter().for_each(|v| bm.oflag_enable(v, EXT_INPUT));
    }
    let geom = bm.elems_with_oflag(BM_VERT | BM_EDGE, EXT_INPUT);
    let Some(dupeop) = bm.op_call("duplicate", |s| {
        s.set_elems("geom", geom);
        s.set_bool("use_select_history", op.slots_in.bool("use_select_history"));
    }) else {
        return;
    };
    let ends: Vec<VertId> = edges.iter().flat_map(|&e| bm.verts_of_edge(e)).collect();
    disable_skin_root(bm, ends);

    let map = dupeop.slots_out.map("boundary_map.out");
    for (key, _) in map.iter() {
        let (Some(e), Some(e_new)) = (key.edge(), map.elem(key).and_then(Elem::edge)) else { continue };
        let edge_normal_flip = bm.edge_is_wire(e) || bm.edges[e].v1 == bm.edge_ordered_verts(e).0;
        let verts = side_verts(bm, e, e_new, edge_normal_flip != use_normal_flip);
        let f = bm.face_create_quad_tri(&verts, None, NOP);
        copy_face_loop_attributes(bm, f);
        let e = if bm.oflag_test(e, EXT_INPUT) { e_new } else { e };
        bm.oflag_enable(f, EXT_KEEP);
        bm.oflag_enable(e, EXT_KEEP);
        bm.verts_of_edge(e).into_iter().for_each(|v| bm.oflag_enable(v, EXT_KEEP));
    }
    op.slots_out.set_elems("geom.out", bm.elems_with_oflag(BM_ALL_NOLOOP, EXT_KEEP));
}

/// An edge from a vertex to its copy, pointing on from the wire the vertex may end.
fn edge_to_copy(bm: &BMesh, v: VertId, dupev: VertId) -> (VertId, VertId) {
    if bm.vert_is_wire_endpoint(v) && bm.edges[bm.verts[v].e].v1 == v { (dupev, v) } else { (v, dupev) }
}

pub(crate) fn bmo_extrude_vert_indiv_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let history = op.slots_in.bool("use_select_history");
    for v in op.slots_in.verts("verts") {
        let dupev = bm.vert_create(bm.verts[v].co, Some(v), NOP);
        bm.oflag_enable(dupev, EXT_KEEP);
        disable_skin_root(bm, [v]);
        history_replace(bm, history, v, dupev);
        let (v1, v2) = edge_to_copy(bm, v, dupev);
        let e = bm.edge_create(v1, v2, None, NOP);
        bm.oflag_enable(e, EXT_KEEP);
    }
    op.slots_out.set_elems("verts.out", bm.elems_with_oflag(BM_VERT, EXT_KEEP));
    op.slots_out.set_elems("edges.out", bm.elems_with_oflag(BM_EDGE, EXT_KEEP));
}

/// `bm_extrude_region_edge_flag`: what flags an edge made at `v` gets and loses from those there.
fn region_edge_flag(bm: &BMesh, v: VertId) -> Option<(u8, u8)> {
    let (mut any, mut all, mut ok) = (0x0, 0xff, false);
    for e in bm.edges_of_vert(v) {
        if !bm.edge_is_wire(e) && !bm.edge_is_boundary(e) {
            any |= bm.edges[e].head.hflag;
            all &= bm.edges[e].head.hflag;
            ok = true;
        }
    }
    ok.then_some((any & BM_ELEM_SEAM, BM_ELEM_SMOOTH & !all))
}

/// The edge along the side from `v_at`, the copy's vertex, to `v_other`.
fn region_side_edge(bm: &mut BMesh, v1: VertId, v2: VertId, v_at: VertId) -> EdgeId {
    if let Some(e) = bm.edge_exists(v1, v2) {
        return e;
    }
    let flags = region_edge_flag(bm, v_at);
    let e = bm.edge_create(v1, v2, None, NOP);
    if let Some((enable, disable)) = flags {
        bm.edges[e].enable(enable);
        bm.edges[e].disable(disable);
    }
    e
}

pub(crate) fn bmo_extrude_face_region_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let use_normal_flip = op.slots_in.bool("use_normal_flip");
    let use_normal_from_adjacent = op.slots_in.bool("use_normal_from_adjacent");
    let use_dissolve_ortho_edges = op.slots_in.bool("use_dissolve_ortho_edges");
    let mut delorig = false;

    bm.oflag_enable_all(op.slots_in.elems("geom"), BM_EDGE | BM_FACE, EXT_INPUT);

    // Edges inside the region go; if a face outside is on any, so does the region itself.
    if !op.slots_in.bool("use_keep_orig") {
        let mut at = 0;
        while let Some(e) = bm.edges.step(&mut at) {
            if !bm.oflag_test(e, EXT_INPUT) {
                continue;
            }
            if bm.faces_of_edge(e).any(|f| !bm.oflag_test(f, EXT_INPUT)) {
                delorig = true;
            } else if bm.edge_face_count_is_over(e, 1) {
                bm.oflag_enable(e, EXT_DEL);
            }
        }
    }
    let mut at = 0;
    while let Some(v) = bm.verts.step(&mut at) {
        let inside = bm.verts[v].e.is_some()
            && bm.edges_of_vert(v).all(|e| bm.oflag_test(e, EXT_INPUT) && bm.oflag_test(e, EXT_DEL))
            && bm.faces_of_vert(v).all(|f| bm.oflag_test(f, EXT_INPUT));
        if inside {
            bm.oflag_enable(v, EXT_DEL);
        }
    }
    let mut at = 0;
    while let Some(f) = bm.faces.step(&mut at) {
        if bm.oflag_test(f, EXT_INPUT) {
            bm.oflag_enable(f, EXT_DEL);
        }
    }
    let geom_del = if delorig { bm.elems_with_oflag(BM_ALL_NOLOOP, EXT_DEL) } else { Vec::new() };

    let Some(dupeop) = bm.op_call("duplicate", |s| {
        s.copy_from("geom", &op.slots_in, "geom");
        s.set_bool("use_select_history", op.slots_in.bool("use_select_history"));
    }) else {
        return;
    };
    let ends = op.slots_in.edges("geom").into_iter().flat_map(|e| bm.verts_of_edge(e));
    let roots: Vec<VertId> = ends.chain(op.slots_in.verts("geom")).collect();
    disable_skin_root(bm, roots);

    if let Some(f) = bm.act_face.opt()
        && bm.oflag_test(f, EXT_INPUT)
    {
        bm.act_face = dupeop.slots_out.map("face_map.out").elem(f).and_then(Elem::face).into();
    }
    if delorig {
        bm.op_call("delete", |s| {
            s.set_elems("geom", geom_del);
            s.set_int("context", DeleteContext::OnlyTagged as i32);
        });
    } else if !op.slots_in.bool("skip_input_flip") {
        // The faces left behind look the other way.
        let faces: Vec<FaceId> = bm.faces.ids().filter(|&f| bm.oflag_test(f, EXT_INPUT)).collect();
        faces.into_iter().for_each(|f| bm.face_normal_flip(f));
    }

    let mut dissolve_verts: Vec<VertId> = Vec::new();
    let mut average_normal = [0.0; 3];
    if use_dissolve_ortho_edges {
        for f in dupeop.slots_out.faces("geom.out") {
            average_normal = add_v3(average_normal, bm.faces[f].no);
        }
        let (no, len) = normalize_v3(average_normal);
        average_normal = if len == 0.0 { [no[0], no[1], 1.0] } else { no };
    }

    op.slots_out.copy_from("geom.out", &dupeop.slots_out, "geom.out");

    // The sides, along the region's border.
    let map = dupeop.slots_out.map("boundary_map.out");
    for (key, _) in map.iter() {
        let Some(e) = key.edge() else { continue };
        // The original may look at an edge the deletion took; what it finds there is the edge as it was.
        if op.slots_in.map("edges_exclude").contains(e) {
            if bm.edge_is_wire(e) {
                let ends = bm.verts_of_edge(e);
                bm.edge_kill(e);
                for v in ends {
                    if bm.verts[v].e.is_none() {
                        bm.vert_kill(v);
                    }
                }
            }
            continue;
        }
        let Some(e_new) = map.elem(key).and_then(Elem::edge) else { continue };

        // A side square to the region joins the face it continues.
        let join_face = (use_dissolve_ortho_edges && bm.edge_is_boundary(e))
            .then(|| bm.loops[bm.edges[e].l].f)
            .filter(|&f| dot_v3(average_normal, bm.faces[f].no).abs() <= 0.0001);

        let first_vert = |bm: &BMesh, e: EdgeId| bm.edges[e].l.opt().map(|l| bm.loops[l].v);
        let edge_normal_flip = if use_normal_from_adjacent {
            first_vert(bm, e).is_none_or(|v| v == bm.edges[e].v1)
        } else {
            match first_vert(bm, e_new) {
                Some(v) => v != bm.edges[e_new].v1,
                None => first_vert(bm, e) == Some(bm.edges[e].v1),
            }
        };
        let f_verts = side_verts(bm, e, e_new, edge_normal_flip != use_normal_flip);
        let side_1 = region_side_edge(bm, f_verts[1], f_verts[2], f_verts[2]);
        let side_3 = region_side_edge(bm, f_verts[3], f_verts[0], f_verts[3]);
        let f_edges = [e, side_1, e_new, side_3];
        let f = bm.face_create(&f_verts, &f_edges, None, NOP);
        copy_face_loop_attributes(bm, f);

        if let Some(join_face) = join_face {
            for v in bm.verts_of_edge(e) {
                if !bm.oflag_test(v, EXT_TAG) {
                    bm.oflag_enable(v, EXT_TAG);
                    dissolve_verts.push(v);
                }
            }
            // Tagged, so that the right edge is collapsed below.
            bm.oflag_enable(f_edges[0], EXT_TAG);
            bm.oflag_enable(f_edges[1], EXT_TAG);
            bm.kernel_join_face_kill_edge(join_face, f, e);
        }
    }

    // Loose vertices are joined to their copies by edges.
    let map = dupeop.slots_out.map("isovert_map.out");
    for (key, _) in map.iter() {
        if let (Some(v), Some(v2)) = (key.vert(), map.elem(key).and_then(Elem::vert)) {
            let (v1, v2) = edge_to_copy(bm, v, v2);
            bm.edge_create(v1, v2, None, NO_DOUBLE);
        }
    }

    for v in dissolve_verts {
        let e = bm.verts[v].e;
        let e_other = bm.disk_edge_next(e, v);
        if e_other == e || bm.disk_edge_next(e_other, v) == e {
            bm.edge_collapse(if bm.oflag_test(e, EXT_TAG) { e } else { e_other }, v, true, true);
        }
    }
}

const VERT_MARK: i16 = 1;
const EDGE_MARK: i16 = 1;
const FACE_MARK: i16 = 1;
const VERT_NONMAN: i16 = 2;
const EDGE_NONMAN: i16 = 2;

/// `calc_solidify_normals`: vertex normals of the marked faces that keep the thickness even.
fn calc_solidify_normals(bm: &mut BMesh) {
    bm.verts.iter_mut().for_each(|v| v.enable(BM_ELEM_TAG));
    bm.elem_index_ensure(BM_EDGE);
    let mut edge_face_count: Array<u32> = Array::new(bm.totedge());
    let marked: Vec<FaceId> = bm.faces.ids().filter(|&f| bm.oflag_test(f, FACE_MARK)).collect();
    for f in marked {
        let edges: Vec<EdgeId> = bm.edges_of_face(f).collect();
        for e in edges {
            bm.oflag_enable(e, EDGE_MARK);
            bm.verts_of_edge(e).into_iter().for_each(|v| bm.oflag_enable(v, VERT_MARK));
            edge_face_count[bm.edges[e].uindex()] += 1;
        }
    }
    let edges: Vec<EdgeId> = bm.edges.ids().filter(|&e| bm.oflag_test(e, EDGE_MARK)).collect();
    for &e in &edges {
        if edge_face_count[bm.edges[e].uindex()] > 2 {
            bm.oflag_enable(e, EDGE_NONMAN);
            bm.verts_of_edge(e).into_iter().for_each(|v| bm.oflag_enable(v, VERT_NONMAN));
        }
    }
    let verts: Vec<VertId> = bm.verts.ids().collect();
    for &v in &verts {
        if !bm.vert_is_manifold(v) {
            bm.oflag_enable(v, VERT_NONMAN);
        } else if bm.oflag_test(v, VERT_MARK) {
            bm.verts[v].no = [0.0; 3];
        }
    }
    for e in edges {
        if bm.oflag_test(e, EDGE_NONMAN) {
            continue;
        }
        let nos: Vec<Float3> =
            bm.faces_of_edge(e).filter(|&f| bm.oflag_test(f, FACE_MARK)).map(|f| bm.faces[f].no).collect();
        let edge_normal = match nos.as_slice() {
            [] => continue,
            [no] => mul_v3_fl(*no, FRAC_PI_2),
            [no1, .., no2] => {
                let angle = angle_normalized_v3v3(*no1, *no2);
                if angle > 0.0 {
                    normalize_v3_length(add_v3(*no1, *no2), angle).0
                } else {
                    // Flat: the normals of its faces will do.
                    bm.verts_of_edge(e).into_iter().for_each(|v| bm.verts[v].disable(BM_ELEM_TAG));
                    continue;
                }
            }
        };
        for v in bm.verts_of_edge(e) {
            bm.verts[v].no = add_v3(bm.verts[v].no, edge_normal);
        }
    }
    for v in verts {
        if !bm.oflag_test(v, VERT_MARK) {
            continue;
        }
        if bm.oflag_test(v, VERT_NONMAN) {
            bm.vert_normal_update(v);
            continue;
        }
        let (no, len) = normalize_v3(bm.verts[v].no);
        bm.verts[v].no = no;
        if len == 0.0 && !bm.verts[v].test(BM_ELEM_TAG) {
            let face = bm.faces_of_vert(v).find(|&f| bm.oflag_test(f, FACE_MARK));
            if let Some(f) = face {
                bm.verts[v].no = bm.faces[f].no;
            }
        }
    }
}

/// `angle_poly_v3`: the angles at a polygon's corners.
fn angle_poly_v3(cos: &[Float3]) -> Vec<f32> {
    let (Some(&first), Some(&last)) = (cos.first(), cos.last()) else { return Vec::new() };
    let mut vec_prev = normalize_v3(sub_v3(last, first)).0;
    let next = cos.iter().skip(1).chain(std::iter::once(&first));
    cos.iter()
        .zip(next)
        .map(|(&co, &co_next)| {
            let vec = normalize_v3(sub_v3(co, co_next)).0;
            let angle = PI - angle_normalized_v3v3(vec_prev, vec);
            vec_prev = vec;
            angle
        })
        .collect()
}

/// `solidify_add_thickness`.
fn solidify_add_thickness(bm: &mut BMesh, dist: f32) {
    bm.elem_index_ensure(BM_VERT);
    // For each vertex the sum of its corners' angles, and that of how far to move weighted by them.
    let mut sums: Array<(f32, f32)> = Array::new(bm.totvert());
    for f in bm.faces.ids().filter(|&f| bm.oflag_test(f, FACE_MARK)) {
        let loops: Vec<LoopId> = bm.loops_of_face(f).collect();
        let cos: Vec<Float3> = loops.iter().map(|&l| bm.loop_co(l)).collect();
        for (l, angle) in loops.into_iter().zip(angle_poly_v3(&cos)) {
            let v = &bm.verts[bm.loops[l].v];
            let sum = &mut sums[v.uindex()];
            sum.0 += angle;
            sum.1 += shell_v3v3_normalized_to_dist(v.no, bm.faces[f].no) * angle;
        }
    }
    for (v, &(accum, angles)) in bm.verts.iter_mut().zip(&sums) {
        if accum != 0.0 {
            v.co = madd_v3_fl(v.co, v.no, dist * (angles / accum));
        }
    }
}

pub(crate) fn bmo_solidify_face_region_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let thickness = op.slots_in.float("thickness");
    bm.op_call("reverse_faces", |s| {
        s.set_bool("flip_multires", true);
        s.copy_from("faces", &op.slots_in, "geom");
    });
    let Some(extrudeop) = bm.op_call("extrude_face_region", |s| {
        s.set_bool("use_keep_orig", true);
        s.copy_from("geom", &op.slots_in, "geom");
    }) else {
        return;
    };
    bm.oflag_enable_all(extrudeop.slots_out.elems("geom.out"), BM_FACE, FACE_MARK);
    calc_solidify_normals(bm);
    solidify_add_thickness(bm, thickness);
    op.slots_out.copy_from("geom.out", &extrudeop.slots_out, "geom.out");
}
