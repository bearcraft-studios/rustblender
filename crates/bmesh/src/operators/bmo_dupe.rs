// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_dupe.cc (v5.3.1). Waiting for slots that hold a mesh:
// duplicating into another one (the `dest` input).

//! Duplicate, split, delete and spin.

use crate::array::Array;
use crate::bmesh_class::{BM_ALL_NOLOOP, BM_VERT, BMesh, EdgeId, Elem, ElemId, FaceId, VertId};
use crate::bmesh_core::SKIP_CD;
use crate::bmesh_delete::{DeleteContext, Mark};
use crate::bmesh_iterators::{Cursor, LoopsOfFace};
use crate::bmesh_operators::{BMOperator, SlotMap};
use blenlib::math_matrix::{Float3x3, Float4x4};
use blenlib::math_rotation::axis_angle_normalized_to_mat3;
use blenlib::math_vector::{is_zero, mul_v3_fl, normalize_v3};

const DUPE_INPUT: i16 = 1;
const DUPE_NEW: i16 = 2;
const DUPE_DONE: i16 = 4;

/// The copies of vertices and edges by the place of the original, and the maps the operator gives.
struct Copies {
    verts: Array<VertId>,
    edges: Array<EdgeId>,
    vert_map: SlotMap,
    edge_map: SlotMap,
    face_map: SlotMap,
    boundary_map: SlotMap,
    isovert_map: SlotMap,
    use_edge_flip_from_face: bool,
}

impl Copies {
    /// `bmo_vert_copy`, if it isn't done.
    fn vert(&mut self, bm: &mut BMesh, v: VertId) -> Option<VertId> {
        if bm.oflag_test(v, DUPE_DONE) {
            return None;
        }
        let v_dst = bm.vert_create(bm.verts[v].co, None, SKIP_CD);
        self.vert_map.insert_elem(v, v_dst);
        self.vert_map.insert_elem(v_dst, v);
        self.verts[v.slot()] = v_dst;
        bm.vert_attrs_copy(v, v_dst);
        bm.oflag_enable(v_dst, DUPE_NEW);
        bm.oflag_enable(v, DUPE_DONE);
        Some(v_dst)
    }

    /// `bmo_edge_copy`, if it isn't done.
    fn edge(&mut self, bm: &mut BMesh, e: EdgeId) {
        if bm.oflag_test(e, DUPE_DONE) {
            return;
        }
        // An edge with fewer than two of the copied faces is at their border.
        let rlen = bm.faces_of_edge(e).filter(|&f| bm.oflag_test(f, DUPE_INPUT)).count();
        let [v1, v2] = bm.verts_of_edge(e);
        let e_dst = bm.edge_create(self.verts[v1.slot()], self.verts[v2.slot()], None, SKIP_CD);
        self.edge_map.insert_elem(e, e_dst);
        self.edge_map.insert_elem(e_dst, e);
        if rlen < 2 {
            self.boundary_map.insert_elem(e, e_dst);
        }
        self.edges[e.slot()] = e_dst;
        bm.edge_attrs_copy(e, e_dst);
        bm.oflag_enable(e_dst, DUPE_NEW);
        // So that extruding the copy gives faces the right way round.
        if self.use_edge_flip_from_face && bm.edge_is_boundary(e) && bm.edge_ordered_verts(e).0 == v1 {
            bm.edge_verts_swap(e_dst);
        }
        bm.oflag_enable(e, DUPE_DONE);
    }

    /// `bmo_face_copy`.
    fn face(&mut self, bm: &mut BMesh, f: FaceId) {
        let verts: Vec<VertId> = bm.verts_of_face(f).map(|v| self.verts[v.slot()]).collect();
        let edges: Vec<EdgeId> = bm.edges_of_face(f).map(|e| self.edges[e.slot()]).collect();
        let f_dst = bm.face_create(&verts, &edges, None, SKIP_CD);
        self.face_map.insert_elem(f, f_dst);
        self.face_map.insert_elem(f_dst, f);
        bm.face_attrs_copy(f, f_dst);
        let (mut src, mut dst) = (LoopsOfFace::new(bm, f), LoopsOfFace::new(bm, f_dst));
        while let (Some(a), Some(b)) = (src.step(bm), dst.step(bm)) {
            bm.loop_attrs_copy(a, b);
        }
        bm.oflag_enable(f_dst, DUPE_NEW);
    }
}

/// `bmo_mesh_copy`: copies what is marked, with the edges and vertices it needs.
fn mesh_copy(bm: &mut BMesh, op: &mut BMOperator) {
    let mut copies = Copies {
        verts: Array::new(bm.verts.places()),
        edges: Array::new(bm.edges.places()),
        vert_map: SlotMap::default(),
        edge_map: SlotMap::default(),
        face_map: SlotMap::default(),
        boundary_map: SlotMap::default(),
        isovert_map: SlotMap::default(),
        use_edge_flip_from_face: op.slots_in.bool("use_edge_flip_from_face"),
    };
    let mut at = 0;
    while let Some(v) = bm.verts.step(&mut at) {
        if !bm.oflag_test(v, DUPE_INPUT) {
            continue;
        }
        let Some(v_dst) = copies.vert(bm, v) else { continue };
        let isolated = !bm.faces_of_vert(v).any(|f| bm.oflag_test(f, DUPE_INPUT))
            && !bm.edges_of_vert(v).any(|e| bm.oflag_test(e, DUPE_INPUT));
        if isolated {
            copies.isovert_map.insert_elem(v, v_dst);
        }
    }
    let mut at = 0;
    while let Some(e) = bm.edges.step(&mut at) {
        if bm.oflag_test(e, DUPE_INPUT) && !bm.oflag_test(e, DUPE_DONE) {
            for v in bm.verts_of_edge(e) {
                copies.vert(bm, v);
            }
            copies.edge(bm, e);
        }
    }
    let mut at = 0;
    while let Some(f) = bm.faces.step(&mut at) {
        if bm.oflag_test(f, DUPE_INPUT) {
            let mut loops = LoopsOfFace::new(bm, f);
            while let Some(l) = loops.step(bm) {
                copies.vert(bm, bm.loops[l].v);
            }
            let mut loops = LoopsOfFace::new(bm, f);
            while let Some(l) = loops.step(bm) {
                copies.edge(bm, bm.loops[l].e);
            }
            copies.face(bm, f);
            bm.oflag_enable(f, DUPE_DONE);
        }
    }
    if op.slots_in.bool("use_select_history") {
        bm.selected_remap(&copies.vert_map, &copies.edge_map, &copies.face_map, false);
    }
    for (name, map) in [
        ("vert_map.out", copies.vert_map),
        ("edge_map.out", copies.edge_map),
        ("face_map.out", copies.face_map),
        ("boundary_map.out", copies.boundary_map),
        ("isovert_map.out", copies.isovert_map),
    ] {
        op.slots_out.set_map(name, map);
    }
}

pub(crate) fn bmo_duplicate_exec(bm: &mut BMesh, op: &mut BMOperator) {
    bm.oflag_enable_all(op.slots_in.elems("geom"), BM_ALL_NOLOOP, DUPE_INPUT);
    mesh_copy(bm, op);
    op.slots_out.copy_from("geom_orig.out", &op.slots_in, "geom");
    op.slots_out.set_elems("geom.out", bm.elems_with_oflag(BM_ALL_NOLOOP, DUPE_NEW));
}

pub(crate) fn bmo_split_exec(bm: &mut BMesh, op: &mut BMOperator) {
    const SPLIT_INPUT: i16 = 1;
    let Some(dupeop) = bm.op_call("duplicate", |s| s.copy_from("geom", &op.slots_in, "geom")) else { return };
    if let Some(f) = bm.act_face.opt().and_then(|f| dupeop.slots_out.map("face_map.out").elem(f)).and_then(Elem::face) {
        bm.act_face = f;
    }
    bm.oflag_enable_all(op.slots_in.elems("geom"), BM_ALL_NOLOOP, SPLIT_INPUT);
    if op.slots_in.bool("use_only_faces") {
        // Edges and vertices only the faces used go with them.
        let edges: Vec<EdgeId> =
            bm.edges.ids().filter(|&e| bm.faces_of_edge(e).all(|f| bm.oflag_test(f, SPLIT_INPUT))).collect();
        edges.into_iter().for_each(|e| bm.oflag_enable(e, SPLIT_INPUT));
        let verts: Vec<VertId> =
            bm.verts.ids().filter(|&v| bm.edges_of_vert(v).all(|e| bm.oflag_test(e, SPLIT_INPUT))).collect();
        verts.into_iter().for_each(|v| bm.oflag_enable(v, SPLIT_INPUT));
    }
    op.slots_out.copy_from("geom.out", &dupeop.slots_out, "geom.out");
    op.slots_out.copy_from("isovert_map.out", &dupeop.slots_out, "isovert_map.out");
    let slots_out = &mut op.slots_out;
    bm.delete_context_prepare(Mark::Tool(SPLIT_INPUT), DeleteContext::Faces, |bm| {
        // What is deleted can't be a key: its copy takes its place.
        let Some(map) = slots_out.map_mut("boundary_map.out") else { return };
        for (key, _) in dupeop.slots_out.map("boundary_map.out").iter() {
            if let Some(val) = dupeop.slots_out.map("boundary_map.out").elem(key) {
                map.insert_elem(if bm.oflag_test(key, SPLIT_INPUT) { val } else { key }, val);
            }
        }
    });
}

pub(crate) fn bmo_delete_exec(bm: &mut BMesh, op: &mut BMOperator) {
    const DEL_INPUT: i16 = 1;
    bm.oflag_enable_all(op.slots_in.elems("geom"), BM_ALL_NOLOOP, DEL_INPUT);
    if let Some(context) = DeleteContext::from_int(op.slots_in.int("context")) {
        bm.delete_context(Mark::Tool(DEL_INPUT), context);
    }
}

/// `%m3` of the original's format strings.
pub(crate) fn m4_from_m3(m: &Float3x3) -> Float4x4 {
    m.to_4x4()
}

pub(crate) fn bmo_spin_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let cent = op.slots_in.vec("cent");
    let axis = normalize_v3(op.slots_in.vec("axis")).0;
    let dvec = op.slots_in.vec("dvec");
    let use_dvec = !is_zero(dvec);
    let steps = op.slots_in.int("steps");
    let angle_total = op.slots_in.float("angle");
    let do_dupli = op.slots_in.bool("use_duplicate");
    let use_normal_flip = op.slots_in.bool("use_normal_flip");
    // Merging the ends needs at least three steps.
    let use_merge = op.slots_in.bool("use_merge") && steps >= 3 && !do_dupli;

    // Every step starts from the first positions, as turning the same ones again and again would add up
    // errors. The vertices carry their number in their normal, which copies keep.
    let vtable: Vec<VertId> = bm.verts.ids().collect();
    let vtable_coords = bm.vert_coords();
    if !do_dupli {
        for (i, v) in bm.verts.iter_mut().enumerate() {
            v.no[0] = f32::from_bits(i as u32);
        }
    }
    let number = |bm: &BMesh, v: VertId| bm.verts[v].no[0].to_bits() as usize;

    op.slots_out.copy_from("geom_last.out", &op.slots_in, "geom");
    for a in 0..steps {
        let step_angle = angle_total * ((a + 1) as f32 / steps as f32);
        let rmat = axis_angle_normalized_to_mat3(axis, step_angle.sin(), step_angle.cos());
        let turn = |bm: &mut BMesh, op: &mut BMOperator, from: &BMOperator| {
            bm.op_call("rotate", |s| {
                s.set_vec("cent", cent);
                s.set_mat4("matrix", m4_from_m3(&rmat));
                s.copy_from("space", &op.slots_in, "space");
                s.copy_from("verts", &from.slots_out, "geom.out");
            });
            op.slots_out.copy_from("geom_last.out", &from.slots_out, "geom.out");
        };
        if do_dupli {
            let Some(dupop) = bm.op_call("duplicate", |s| s.copy_from("geom", &op.slots_in, "geom")) else { return };
            turn(bm, op, &dupop);
        } else {
            let extop = bm.op_call("extrude_face_region", |s| {
                s.copy_from("geom", &op.slots_out, "geom_last.out");
                s.set_bool("use_keep_orig", use_merge);
                s.set_bool("use_normal_flip", use_normal_flip && a == 0);
                s.set_bool("use_normal_from_adjacent", a != 0);
                s.set_bool("skip_input_flip", true);
            });
            let Some(extop) = extop else { return };
            if use_merge && a == steps - 1 {
                spin_merge_last(bm, extop.slots_out.elems("geom.out").to_vec(), |bm, v| {
                    vtable.get(number(bm, v)).copied()
                });
            } else {
                if a != 0 {
                    for v in extop.slots_out.verts("geom.out") {
                        if let Some(&co) = vtable_coords.get(number(bm, v)) {
                            bm.verts[v].co = co;
                        }
                    }
                }
                turn(bm, op, &extop);
            }
        }
        if use_dvec {
            let dvec_step = mul_v3_fl(rmat.mul_v3(dvec), (a + 1) as f32);
            bm.op_call("translate", |s| {
                s.set_vec("vec", dvec_step);
                s.copy_from("space", &op.slots_in, "space");
                s.copy_from("verts", &op.slots_out, "geom_last.out");
            });
        }
    }
}

/// The last step of a full turn: what it made is merged into where it began.
fn spin_merge_last(bm: &mut BMesh, mut geom: Vec<Elem>, start: impl Fn(&BMesh, VertId) -> Option<VertId>) {
    // Each kind in turn; an element that is merged gives its place in the list to the last one.
    let mut each = |bm: &mut BMesh, htype: u8, merge: &dyn Fn(&mut BMesh, Elem) -> bool| {
        let mut i = 0;
        while let Some(&ele) = geom.get(i) {
            if ele.htype() == htype && merge(bm, ele) {
                geom.swap_remove(i);
            } else {
                i += 1;
            }
        }
    };
    each(bm, BM_VERT, &|bm, ele| {
        let Some(v_src) = ele.vert() else { return false };
        if let Some(v_dst) = start(bm, v_src) {
            bm.vert_splice(v_dst, v_src);
        }
        true
    });
    each(bm, crate::bmesh_class::BM_EDGE, &|bm, ele| {
        let Some(e_src) = ele.edge() else { return false };
        bm.edge_find_double(e_src).map(|e_dst| bm.edge_splice(e_dst, e_src)).is_some()
    });
    each(bm, crate::bmesh_class::BM_FACE, &|bm, ele| {
        let Some(f_src) = ele.face() else { return false };
        bm.face_find_double(f_src).map(|_| bm.face_kill(f_src)).is_some()
    });
}
