// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_utils.cc (v5.3.1).

//! Operators without a home of their own: transforming, smoothing and turning round, growing a
//! region, turning UVs and colours.

use crate::bmesh_class::{
    BM_ALL_NOLOOP, BM_ELEM_HIDDEN, BM_LOOP, BM_VERT, BMesh, EdgeId, ElemId, FaceId, LoopId, VertId,
};
use crate::bmesh_core::NOP;
use crate::bmesh_error::ErrorLevel;
use crate::bmesh_operators::{BMOperator, Slots};
use crate::customdata::{CdType, LayerData};
use blenlib::math_matrix::Float4x4;
use blenlib::math_vector::{add_v3, interp_v3, mul_v3_fl};

const ELE_NEW: i16 = 1;

pub(crate) fn bmo_create_vert_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let v = bm.vert_create(op.slots_in.vec("co"), None, NOP);
    bm.oflag_enable(v, ELE_NEW);
    op.slots_out.set_elems("vert.out", bm.elems_with_oflag(BM_VERT, ELE_NEW));
}

pub(crate) fn bmo_transform_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let shape_keys: Vec<usize> = if op.slots_in.bool("use_shapekey") {
        (0..).map_while(|n| bm.vdata.layer_index_n(CdType::ShapeKey, n)).collect()
    } else {
        Vec::new()
    };
    let mut mat = op.slots_in.mat4("matrix");
    let mat_space = op.slots_in.mat4("space");
    if !mat_space.is_zero() {
        mat = mat_space.inverted().unwrap_or(Float4x4([[0.0; 4]; 4])).mul(&mat).mul(&mat_space);
    }
    for v in op.slots_in.verts("verts") {
        bm.verts[v].co = mat.transform_point(bm.verts[v].co);
        for &layer in &shape_keys {
            let co = bm.vdata.get_shape_key(layer, v.slot());
            bm.vdata.set_shape_key(layer, v.slot(), mat.transform_point(co));
        }
    }
}

/// Runs the transform operator with a matrix and the other inputs of `op`.
fn transform(bm: &mut BMesh, op: &BMOperator, mat: Float4x4) {
    let from = &op.slots_in;
    bm.op_call("transform", |s: &mut Slots| {
        s.set_mat4("matrix", mat);
        for name in ["space", "verts", "use_shapekey"] {
            s.copy_from(name, from, name);
        }
    });
}

pub(crate) fn bmo_translate_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let mat = Float4x4::default().with_location(op.slots_in.vec("vec"));
    transform(bm, op, mat);
}

pub(crate) fn bmo_scale_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let vec = op.slots_in.vec("vec");
    let mat =
        Float4x4([[vec[0], 0.0, 0.0, 0.0], [0.0, vec[1], 0.0, 0.0], [0.0, 0.0, vec[2], 0.0], [0.0, 0.0, 0.0, 1.0]]);
    transform(bm, op, mat);
}

pub(crate) fn bmo_rotate_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let mat = op.slots_in.mat4("matrix").around_pivot(op.slots_in.vec("cent"));
    transform(bm, op, mat);
}

pub(crate) fn bmo_reverse_faces_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let flip_multires = op.slots_in.bool("flip_multires");
    for f in op.slots_in.faces("faces") {
        bm.face_normal_flip_ex(f, flip_multires);
    }
}

pub(crate) fn bmo_flip_quad_tessellation_exec(bm: &mut BMesh, op: &mut BMOperator) {
    for f in op.slots_in.faces("faces") {
        if bm.faces[f].len == 4 {
            bm.faces[f].l_first = bm.loops[bm.faces[f].l_first].next;
            bm.elem_index_dirty |= BM_LOOP;
        }
    }
}

const SEL_FLAG: i16 = 1;
const SEL_ORIG: i16 = 2;

/// Marks an edge of `v` that isn't hidden, with its other vertex.
fn extend_over_edge(bm: &mut BMesh, v: VertId, e: EdgeId) {
    if !bm.oflag_test(e, SEL_FLAG) && !bm.edges[e].test(BM_ELEM_HIDDEN) {
        bm.oflag_enable(e, SEL_FLAG);
        bm.oflag_enable(bm.edges[e].other_vert(v), SEL_FLAG);
    }
}

/// `bmo_region_extend_expand`.
fn region_extend_expand(bm: &mut BMesh, op: &BMOperator, use_faces: bool, use_faces_step: bool) {
    if use_faces {
        for f in op.slots_in.faces("geom") {
            let others: Vec<FaceId> = bm
                .loops_of_face(f)
                .flat_map(|l| region_neighbours(bm, l, use_faces_step))
                .filter(|&o| !bm.oflag_test(o, SEL_ORIG) && !bm.faces[o].test(BM_ELEM_HIDDEN))
                .collect();
            others.into_iter().for_each(|f| bm.oflag_enable(f, SEL_FLAG));
        }
        return;
    }
    for v in op.slots_in.verts("geom") {
        let edges: Vec<EdgeId> = bm.edges_of_vert(v).collect();
        if !edges.iter().any(|&e| !bm.oflag_test(e, SEL_ORIG) && !bm.edges[e].test(BM_ELEM_HIDDEN)) {
            continue;
        }
        if !use_faces_step {
            edges.into_iter().for_each(|e| extend_over_edge(bm, v, e));
            continue;
        }
        let faces: Vec<FaceId> = bm.faces_of_vert(v).collect();
        for f in faces {
            if !bm.oflag_test(f, SEL_FLAG) && !bm.faces[f].test(BM_ELEM_HIDDEN) {
                bm.oflag_enable(f, SEL_FLAG);
                let parts: Vec<(VertId, EdgeId)> =
                    bm.loops_of_face(f).map(|l| (bm.loops[l].v, bm.loops[l].e)).collect();
                for (v, e) in parts {
                    bm.oflag_enable(e, SEL_FLAG);
                    bm.oflag_enable(v, SEL_FLAG);
                }
            }
        }
        for e in edges {
            if bm.edge_is_wire(e) {
                extend_over_edge(bm, v, e);
            }
        }
    }
}

/// The faces a region grows to over a corner: across its edge, or all at its vertex.
fn region_neighbours(bm: &BMesh, l: LoopId, use_faces_step: bool) -> Vec<FaceId> {
    if use_faces_step { bm.faces_of_vert(bm.loops[l].v).collect() } else { bm.faces_of_edge(bm.loops[l].e).collect() }
}

/// `bmo_region_extend_contract`.
fn region_extend_contract(bm: &mut BMesh, op: &BMOperator, use_faces: bool, use_faces_step: bool) {
    if use_faces {
        for f in op.slots_in.faces("geom") {
            let at_border = bm
                .loops_of_face(f)
                .any(|l| region_neighbours(bm, l, use_faces_step).into_iter().any(|o| !bm.oflag_test(o, SEL_ORIG)));
            if at_border {
                bm.oflag_enable(f, SEL_FLAG);
            }
        }
        return;
    }
    for v in op.slots_in.verts("geom") {
        let found = if use_faces_step {
            bm.faces_of_vert(v).any(|f| !bm.oflag_test(f, SEL_ORIG))
                || bm.edges_of_vert(v).any(|e| bm.edge_is_wire(e) && !bm.oflag_test(e, SEL_ORIG))
        } else {
            bm.edges_of_vert(v).any(|e| !bm.oflag_test(e, SEL_ORIG))
        };
        if found {
            bm.oflag_enable(v, SEL_FLAG);
            let edges: Vec<EdgeId> = bm.edges_of_vert(v).collect();
            edges.into_iter().for_each(|e| bm.oflag_enable(e, SEL_FLAG));
        }
    }
}

pub(crate) fn bmo_region_extend_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let use_faces = op.slots_in.bool("use_faces");
    let use_face_step = op.slots_in.bool("use_face_step");
    bm.oflag_enable_all(op.slots_in.elems("geom"), BM_ALL_NOLOOP, SEL_ORIG);
    if op.slots_in.bool("use_contract") {
        region_extend_contract(bm, op, use_faces, use_face_step);
    } else {
        region_extend_expand(bm, op, use_faces, use_face_step);
    }
    op.slots_out.set_elems("geom.out", bm.elems_with_oflag(BM_ALL_NOLOOP, SEL_FLAG));
}

pub(crate) fn bmo_smooth_vert_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let s = &op.slots_in;
    let (clip_dist, fac) = (s.float("clip_dist"), s.float("factor"));
    let clip = ["mirror_clip_x", "mirror_clip_y", "mirror_clip_z"].map(|n| s.bool(n));
    let axes = ["use_axis_x", "use_axis_y", "use_axis_z"].map(|n| s.bool(n));
    let verts = s.verts("verts");
    let cos: Vec<[f32; 3]> = verts
        .iter()
        .map(|&v| {
            let v_co = bm.verts[v].co;
            let (sum, n) = bm
                .edges_of_vert(v)
                .fold(([0.0; 3], 0), |(sum, n), e| (add_v3(sum, bm.verts[bm.edges[e].other_vert(v)].co), n + 1));
            if n == 0 {
                return v_co;
            }
            let mut co = interp_v3(v_co, mul_v3_fl(sum, 1.0 / n as f32), fac);
            for ((co, old), clip) in co.iter_mut().zip(v_co).zip(clip) {
                if clip && old.abs() <= clip_dist {
                    *co = 0.0;
                }
            }
            co
        })
        .collect();
    for (v, co) in verts.into_iter().zip(cos) {
        for ((dst, new), axis) in bm.verts[v].co.iter_mut().zip(co).zip(axes) {
            if axis {
                *dst = new;
            }
        }
    }
}

/// Gives every corner of some faces the value of a layer that another corner of the face had: `from`
/// says which, by the corner's place in the face and the face's length.
fn loop_values_move(bm: &mut BMesh, layer: usize, faces: &[FaceId], from: impl Fn(usize, usize) -> usize) {
    for &f in faces {
        let places: Vec<usize> = bm.loops_of_face(f).map(|l| l.slot()).collect();
        let Some(cd) = bm.ldata.layers.get_mut(layer) else { return };
        let values = cd.data.gather(&places);
        for (i, &place) in places.iter().enumerate() {
            cd.data.copy_from(&values, from(i, places.len()), place);
        }
    }
}

/// To the next corner, or with `ccw` to the one before.
fn rotated(ccw: bool) -> impl Fn(usize, usize) -> usize {
    move |i, n| if ccw { (i + 1) % n } else { (i + n - 1) % n }
}

pub(crate) fn bmo_rotate_uvs_exec(bm: &mut BMesh, op: &mut BMOperator) {
    if let Some(layer) = bm.ldata.layer_index(CdType::Float2) {
        loop_values_move(bm, layer, &op.slots_in.faces("faces"), rotated(op.slots_in.bool("use_ccw")));
    }
}

pub(crate) fn bmo_reverse_uvs_exec(bm: &mut BMesh, op: &mut BMOperator) {
    if let Some(layer) = bm.ldata.layer_index(CdType::Float2) {
        loop_values_move(bm, layer, &op.slots_in.faces("faces"), |i, n| n - i - 1);
    }
}

/// `bmo_get_loop_color_ref`: the layer of the colour attribute an operator is about.
fn loop_color_layer(bm: &mut BMesh, op: &BMOperator) -> Option<usize> {
    let is_color = |d: &LayerData| matches!(d, LayerData::Color(_) | LayerData::ColorByte(_));
    let layers = bm.ldata.layers.iter().enumerate();
    let found = usize::try_from(op.slots_in.int("color_index"))
        .ok()
        .and_then(|n| layers.filter(|(_, l)| is_color(&l.data)).nth(n))
        .map(|(i, _)| i);
    if found.is_none() {
        bm.error_raise(op, ErrorLevel::Cancel, "color_index is invalid");
    }
    found
}

pub(crate) fn bmo_rotate_colors_exec(bm: &mut BMesh, op: &mut BMOperator) {
    if let Some(layer) = loop_color_layer(bm, op) {
        loop_values_move(bm, layer, &op.slots_in.faces("faces"), rotated(op.slots_in.bool("use_ccw")));
    }
}

pub(crate) fn bmo_reverse_colors_exec(bm: &mut BMesh, op: &mut BMOperator) {
    if let Some(layer) = loop_color_layer(bm, op) {
        loop_values_move(bm, layer, &op.slots_in.faces("faces"), |i, n| n - i - 1);
    }
}
