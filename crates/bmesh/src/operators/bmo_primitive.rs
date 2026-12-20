// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_primitive.cc (v5.3.1).

//! Grids, spheres, cones, circles, cubes and the monkey head, with their UV maps.

use super::bmo_dupe::m4_from_m3;
use super::bmo_primitive_data::{ICOFACE, ICOUVS, ICOVERT, MONKEYF, MONKEYUVS, MONKEYV};
use crate::array::Array;
use crate::bmesh_class::{BM_EDGE, BM_FACE, BM_VERT, BMesh, ElemId, FaceId, LoopId, VertId};
use crate::bmesh_core::NOP;
use crate::bmesh_operators::{BMOperator, Slots};
use crate::customdata::CdType;
use crate::math_extra::{Float2, Float3};
use blenlib::math_base::safe_acosf;
use blenlib::math_matrix::Float4x4;
use blenlib::math_rotation::{axis_angle_to_mat3, sin_cos_from_fraction};
use blenlib::math_vector::{dot_v3, len_v3, len_v3v3, normalize_v3, normalize_v3_length};
use std::f32::consts::{FRAC_PI_4, PI};

const VERT_MARK: i16 = 1;
const EDGE_ORIG: i16 = 1;
const EDGE_MARK: i16 = 2;
const FACE_MARK: i16 = 1;
const FACE_NEW: i16 = 2;

/// The active UV map, when the operator is to fill it.
fn uv_layer(bm: &BMesh, op: &BMOperator) -> Option<usize> {
    bm.ldata.layer_index(CdType::Float2).filter(|_| op.slots_in.bool("calc_uvs"))
}

/// A number of segments: at least one.
fn segments(slots: &Slots, name: &str) -> usize {
    usize::try_from(slots.int(name)).unwrap_or(0).max(1)
}

fn set_uv(bm: &mut BMesh, layer: usize, l: LoopId, uv: Float2) {
    bm.ldata.set_float2(layer, l.slot(), uv);
}

/// Gives the corners of a face UVs in order.
fn set_face_uvs(bm: &mut BMesh, layer: usize, f: FaceId, uvs: impl IntoIterator<Item = Float2>) {
    let loops: Vec<LoopId> = bm.loops_of_face(f).collect();
    for (l, uv) in loops.into_iter().zip(uvs) {
        set_uv(bm, layer, l, uv);
    }
}

/// A new vertex that is part of the result.
fn add_vert(bm: &mut BMesh, co: Float3) -> VertId {
    let v = bm.vert_create(co, None, NOP);
    bm.oflag_enable(v, VERT_MARK);
    v
}

fn add_face(bm: &mut BMesh, verts: &[VertId], oflag: i16) -> FaceId {
    let f = bm.face_create_quad_tri(verts, None, NOP);
    bm.oflag_enable(f, oflag);
    f
}

fn faces_marked(bm: &BMesh, oflag: i16) -> Vec<FaceId> {
    bm.faces.ids().filter(|&f| bm.oflag_test(f, oflag)).collect()
}

fn set_verts_out(bm: &BMesh, op: &mut BMOperator) {
    op.slots_out.set_elems("verts.out", bm.elems_with_oflag(BM_VERT, VERT_MARK));
}

/// Joins the triangles of a cap into one face.
fn dissolve_caps(bm: &mut BMesh) {
    let faces = bm.elems_with_oflag(BM_FACE, FACE_NEW);
    bm.op_call("dissolve_faces", |s| s.set_elems("faces", faces));
}

pub(crate) fn bmo_create_grid_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let dia = op.slots_in.float("size");
    let (xtot, ytot) = (segments(&op.slots_in, "x_segments"), segments(&op.slots_in, "y_segments"));
    let (xtot_inv2, ytot_inv2) = (2.0 / xtot as f32, 2.0 / ytot as f32);
    let uv = uv_layer(bm, op);
    let mat = op.slots_in.mat4("matrix");
    let mut varr: Array<VertId> = Array::with_capacity((xtot + 1) * (ytot + 1));
    for y in 0..=ytot {
        let co_y = (y as f32 * ytot_inv2 - 1.0) * dia;
        for x in 0..=xtot {
            let co = [(x as f32 * xtot_inv2 - 1.0) * dia, co_y, 0.0];
            varr.push(add_vert(bm, mat.transform_point(co)));
        }
    }
    op.slots_out.set_ids("verts.out", varr.iter().copied());
    let xy = |x: usize, y: usize| varr[x + y * (xtot + 1)];
    for y in 1..=ytot {
        for x in 1..=xtot {
            let quad = [xy(x - 1, y - 1), xy(x, y - 1), xy(x, y), xy(x - 1, y)];
            add_face(bm, &quad, if uv.is_some() { FACE_MARK } else { 0 });
        }
    }
    if let Some(uv) = uv {
        calc_uvs_grid(bm, xtot, ytot, FACE_MARK, uv);
    }
}

/// `BM_mesh_calc_uvs_grid`.
fn calc_uvs_grid(bm: &mut BMesh, x_segments: usize, y_segments: usize, oflag: i16, uv: usize) {
    let (dx, dy) = (1.0 / x_segments as f32, 1.0 / y_segments as f32);
    for (i, f) in faces_marked(bm, oflag).into_iter().enumerate() {
        let (ix, iy) = (i % x_segments, i / x_segments);
        let at = |x: usize, y: usize| [(ix + x) as f32 * dx, (iy + y) as f32 * dy];
        set_face_uvs(bm, uv, f, [at(0, 0), at(1, 0), at(1, 1), at(0, 1)]);
    }
}

/// The cube's faces: corners are three bits, X the highest.
const CUBE_FACES: [[usize; 4]; 6] =
    [[0, 1, 3, 2], [2, 3, 7, 6], [6, 7, 5, 4], [4, 5, 1, 0], [2, 6, 4, 0], [7, 3, 1, 5]];
const CUBE_FACES_UV: [Float2; 6] =
    [[0.375, 0.0], [0.375, 0.25], [0.375, 0.5], [0.375, 0.75], [0.125, 0.5], [0.625, 0.5]];

/// `quadsphere_co_from_cube` for one coordinate: a place on the side of a cube, spread so that the
/// faces of the sphere come out even by area (`method` 0) or by angle.
fn quadsphere_co_from_cube(co: f32, on_face: bool, method: i32) -> f32 {
    let (angle, scale) = if method == 0 { (0.8687, 0.845_878_2) } else { (FRAC_PI_4, 1.0) };
    if on_face { co } else { (co * angle).tan() * scale }
}

pub(crate) fn bmo_create_quadsphere_exec(bm: &mut BMesh, op: &mut BMOperator) {
    type Grid = [usize; 3];
    let rad = op.slots_in.float("radius");
    let seg = segments(&op.slots_in, "segments");
    let seg_vert = seg + 1;
    let method = op.slots_in.int("method");
    let uv = uv_layer(bm, op);
    let mat = op.slots_in.mat4("matrix");

    // The vertices go layer by layer: the first and the last are full, the others only a ring.
    let layer_full = seg_vert * seg_vert;
    let layer_ring = seg * 4;
    let vert_index = |[x, y, z]: Grid| {
        if z == 0 {
            y * seg_vert + x
        } else if z == seg {
            layer_full + layer_ring * (seg - 1) + y * seg_vert + x
        } else {
            let ring = if y == 0 {
                x
            } else if x == seg {
                seg + y
            } else if y == seg {
                seg * 3 - x
            } else {
                seg * 4 - y
            };
            layer_full + layer_ring * (z - 1) + ring
        }
    };
    let cube_co = |i: usize| (2 * i as i64 - seg as i64) as f32 / seg as f32;
    let wrap_table: Array<f32> =
        (0..=seg).map(|i| quadsphere_co_from_cube(cube_co(i), i == 0 || i == seg, method)).collect();
    let on_side = |i: usize| i == 0 || i == seg;
    let sphere_co = |[x, y, z]: Grid| {
        let (a, b, c) = (wrap_table[x], wrap_table[y], wrap_table[z]);
        if on_side(x) {
            [cube_co(x), b, c]
        } else if on_side(y) {
            [a, cube_co(y), c]
        } else {
            [a, b, cube_co(z)]
        }
    };
    let mut grid: Vec<Grid> = Vec::with_capacity(layer_full * 2 + layer_ring * (seg - 1));
    for z in 0..=seg {
        if on_side(z) {
            grid.extend((0..=seg).flat_map(|y| (0..=seg).map(move |x| [x, y, z])));
        } else {
            grid.extend((0..=seg).map(|x| [x, 0, z]));
            grid.extend((1..=seg).map(|y| [seg, y, z]));
            grid.extend((0..seg).rev().map(|x| [x, seg, z]));
            grid.extend((1..seg).rev().map(|y| [0, y, z]));
        }
    }
    let varr: Array<VertId> = grid
        .into_iter()
        .map(|g| {
            let co = normalize_v3_length(sphere_co(g), rad).0;
            bm.vert_create(mat.transform_point(co), None, NOP)
        })
        .collect();
    op.slots_out.set_ids("verts.out", varr.iter().copied());

    let corner = |v: usize| [(v >> 2) & 1, (v >> 1) & 1, v & 1];
    let uv_step = 0.25 / seg as f32;
    for (face, uv_min) in CUBE_FACES.iter().zip(CUBE_FACES_UV) {
        let start = corner(face[0]);
        let (end_u, end_v) = (corner(face[1]), corner(face[3]));
        // A step along an axis goes up from 0 or down from `seg`.
        let place = |u: usize, v: usize| -> Grid {
            let axis = |s: usize, eu: usize, ev: usize| {
                let n = if eu != s {
                    u
                } else if ev != s {
                    v
                } else {
                    0
                };
                if s == 1 { seg - n } else { n }
            };
            [axis(start[0], end_u[0], end_v[0]), axis(start[1], end_u[1], end_v[1]), axis(start[2], end_u[2], end_v[2])]
        };
        for v in 0..seg {
            for u in 0..seg {
                // Quads are split towards the middle of the side.
                let flip = (u * 2 + 1 < seg) != (v * 2 + 1 < seg);
                let mut quad = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(a, b)| varr[vert_index(place(u + a, v + b))]);
                if flip {
                    quad.rotate_left(1);
                }
                let f = bm.face_create_quad_tri(&quad, None, NOP);
                if let Some(layer) = uv {
                    let at = |a: usize, b: usize| {
                        [uv_min[0] + uv_step * (u + a) as f32, uv_min[1] + uv_step * (v + b) as f32]
                    };
                    let mut uvs = [at(0, 0), at(1, 0), at(1, 1), at(0, 1)];
                    if flip {
                        uvs.rotate_left(1);
                    }
                    set_face_uvs(bm, layer, f, uvs);
                }
            }
        }
    }
}

pub(crate) fn bmo_create_uvsphere_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let rad = op.slots_in.float("radius");
    let (seg, tot) = (segments(&op.slots_in, "u_segments"), segments(&op.slots_in, "v_segments"));
    let uv = uv_layer(bm, op);
    let mat = op.slots_in.mat4("matrix");

    // One segment from pole to pole, then turned around the axis step by step.
    let phid = PI / tot as f32;
    let (mut vec, mut v_prev) = ([0.0; 3], None);
    for a in 0..=tot {
        let (sin_phi, cos_phi) = sin_cos_from_fraction(a as i32, 2 * tot as i32);
        vec = [0.0, rad * sin_phi, rad * cos_phi];
        let v = add_vert(bm, vec);
        if let Some(v_prev) = v_prev {
            let e = bm.edge_create(v_prev, v, None, NOP);
            bm.oflag_enable(e, EDGE_ORIG);
        }
        v_prev = Some(v);
    }
    let angle = -(std::f64::consts::PI * 2.0) / seg as f64;
    let cmat = axis_angle_to_mat3([0.0, 0.0, 1.0], angle as f32);
    let mut prev: Option<BMOperator> = None;
    for _ in 0..seg {
        let first = bm.elems_with_oflag(BM_EDGE, EDGE_ORIG);
        let extruded = bm.op_call("extrude_edge_only", |s| match &prev {
            Some(prev) => s.copy_from("edges", &prev.slots_out, "geom.out"),
            None => s.set_elems("edges", first),
        });
        let Some(extruded) = extruded else { return };
        bm.oflag_enable_all(extruded.slots_out.elems("geom.out"), BM_VERT, VERT_MARK);
        bm.op_call("rotate", |s| {
            s.set_vec("cent", vec);
            s.set_mat4("matrix", m4_from_m3(&cmat));
            s.copy_from("verts", &extruded.slots_out, "geom.out");
        });
        prev = Some(extruded);
    }

    // The poles and the seam are merged; the limit is a third of the shortest edge.
    let len = 2.0 * rad * (phid / 2.0).sin();
    let co = [rad * phid.sin(), 0.0, rad * phid.cos()];
    let len2 = len_v3v3(co, cmat.mul_v3(co));
    let verts = bm.elems_with_oflag(BM_VERT, VERT_MARK);
    bm.op_call("remove_doubles", |s| {
        s.set_elems("verts", verts);
        s.set_float("dist", if len < len2 { len } else { len2 } / 3.0);
    });

    if let Some(uv) = uv {
        let faces: Vec<FaceId> =
            bm.faces.ids().filter(|&f| bm.verts_of_face(f).all(|v| bm.oflag_test(v, VERT_MARK))).collect();
        faces.into_iter().for_each(|f| bm.oflag_enable(f, FACE_MARK));
        calc_uvs_sphere(bm, FACE_MARK, uv);
    }
    transform_marked(bm, &mat);
    set_verts_out(bm, op);
}

/// Moves the vertices of the result to where they belong.
fn transform_marked(bm: &mut BMesh, mat: &Float4x4) {
    let verts: Vec<VertId> = bm.verts.ids().filter(|&v| bm.oflag_test(v, VERT_MARK)).collect();
    for v in verts {
        bm.verts[v].co = mat.transform_point(bm.verts[v].co);
    }
}

pub(crate) fn bmo_create_icosphere_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let rad = op.slots_in.float("radius");
    let rad_div = rad / 200.0;
    let subdiv = op.slots_in.int("subdivisions");
    let uv = uv_layer(bm, op);
    let mat = op.slots_in.mat4("matrix");
    let eva: Array<VertId> = ICOVERT.iter().map(|co| add_vert(bm, co.map(|x| rad_div * x))).collect();
    let mut uvs = ICOUVS.iter().copied();
    for tri in ICOFACE {
        let f = bm.face_create_quad_tri(&tri.map(|i| eva[i]), None, NOP);
        let edges: Vec<_> = bm.edges_of_face(f).collect();
        edges.into_iter().for_each(|e| bm.oflag_enable(e, EDGE_MARK));
        if let Some(layer) = uv {
            set_face_uvs(bm, layer, f, uvs.by_ref().take(3));
        }
    }
    if subdiv > 1 {
        let edges = bm.elems_with_oflag(BM_EDGE, EDGE_MARK);
        let sub = bm.op_call("subdivide_edges", |s| {
            s.set_elems("edges", edges);
            s.set_float("smooth", rad);
            s.set_int("cuts", (1i32 << (subdiv - 1).min(30)) - 1);
            s.set_bool("use_grid_fill", true);
            s.set_bool("use_sphere", true);
        });
        if let Some(sub) = sub {
            bm.oflag_enable_all(sub.slots_out.elems("geom.out"), BM_VERT, VERT_MARK);
            bm.oflag_enable_all(sub.slots_out.elems("geom.out"), BM_EDGE, EDGE_MARK);
        }
    }
    transform_marked(bm, &mat);
    set_verts_out(bm, op);
}

/// `bm_mesh_calc_uvs_sphere_face`.
fn calc_uvs_sphere_face(bm: &BMesh, f: FaceId) -> Vec<Float2> {
    let cos: Vec<Float3> = bm.face_cos(f).collect();
    // A triangle at a pole takes the pole's angle from its middle.
    let avg = cos.iter().fold([0.0f32; 2], |a, c| [a[0] + c[0], a[1] + c[1]]).map(|x| x / 3.0);
    let mut uvs: Array<Float2> = cos
        .iter()
        .map(|&co| {
            let [x, y, z] = co;
            let at_pole = cos.len() == 3 && x.abs() < 0.0001 && y.abs() < 0.0001;
            let mut theta = if at_pole { avg[1].atan2(avg[0]) } else { y.atan2(x) };
            // One side of the seam.
            if (theta - PI).abs() < 0.0001 {
                theta = -PI;
            }
            let phi = safe_acosf(z / len_v3(co));
            [0.5 + theta / (PI * 2.0), 1.0 - phi / PI]
        })
        .collect();
    // Faces across the seam are continued to the right.
    let max_x = (1..uvs.len()).fold(0, |m, i| if uvs[i][0] > uvs[m][0] { i } else { m });
    for i in (0..uvs.len()).filter(|&i| i != max_x) {
        if uvs[max_x][0] - uvs[i][0] > 0.5 {
            uvs[i][0] += 1.0;
        }
    }
    uvs.into_vec()
}

/// `BM_mesh_calc_uvs_sphere`.
fn calc_uvs_sphere(bm: &mut BMesh, oflag: i16, uv: usize) {
    let faces = faces_marked(bm, oflag);
    let uvs: Vec<Vec<Float2>> = faces.iter().map(|&f| calc_uvs_sphere_face(bm, f)).collect();
    // Moved to start at 0.
    let minx = uvs.iter().flatten().fold(1.0f32, |m, uv| if uv[0] < m { uv[0] } else { m });
    for (f, uvs) in faces.into_iter().zip(uvs) {
        set_face_uvs(bm, uv, f, uvs.into_iter().map(|[u, v]| [u - minx, v]));
    }
}

pub(crate) fn bmo_create_monkey_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let mat = op.slots_in.mat4("matrix");
    let uv = uv_layer(bm, op);
    let (mut left, mut right): (Array<VertId>, Array<VertId>) = (Array::default(), Array::default());
    for co in MONKEYV {
        let [x, z, y] = co.map(f32::from);
        let co = [(x + 127.0) / 128.0, y / -128.0, z / 128.0];
        let v = add_vert(bm, co);
        left.push(v);
        // The middle is shared by both halves.
        right.push(if co[0].abs() < 0.001 {
            v
        } else {
            let mirrored = add_vert(bm, [-co[0], co[1], co[2]]);
            bm.verts[mirrored].co = mat.transform_point(bm.verts[mirrored].co);
            mirrored
        });
        bm.verts[v].co = mat.transform_point(co);
    }
    let mut uvs = MONKEYUVS.iter().copied();
    for (i, face) in MONKEYF.iter().enumerate() {
        let [a, b, c, d] = face.map(|n| usize::try_from(n + i as i32 - 4).unwrap_or(usize::MAX));
        let len = if c == d { 3 } else { 4 };
        for verts in [[left[a], left[b], left[c], left[d]], [right[c], right[b], right[a], right[d]]] {
            let f = bm.face_create_quad_tri(verts.get(..len).unwrap_or(&verts), None, NOP);
            if let Some(layer) = uv {
                set_face_uvs(bm, layer, f, uvs.by_ref().take(len));
            }
        }
    }
    set_verts_out(bm, op);
}

pub(crate) fn bmo_create_circle_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let radius = op.slots_in.float("radius");
    let segs = op.slots_in.int("segments");
    let cap_ends = op.slots_in.bool("cap_ends");
    let uv = uv_layer(bm, op);
    if segs <= 0 {
        return;
    }
    let mat = op.slots_in.mat4("matrix");
    let cent = cap_ends.then(|| add_vert(bm, mat.transform_point([0.0; 3])));
    let (mut first, mut last) = (None, None);
    for a in 0..segs {
        let (sin, cos) = sin_cos_from_fraction(a, segs);
        let v = add_vert(bm, mat.transform_point([sin * -radius, cos * radius, 0.0]));
        if let Some(last) = last {
            bm.edge_create(v, last, None, NOP);
            if let Some(cent) = cent {
                add_face(bm, &[cent, last, v], FACE_NEW);
            }
        }
        first = first.or(Some(v));
        last = Some(v);
    }
    let (Some(first), Some(last)) = (first, last) else { return };
    if first != last {
        bm.edge_create(first, last, None, NOP);
    }
    if let Some(cent) = cent {
        add_face(bm, &[cent, last, first], FACE_NEW);
        if let Some(uv) = uv {
            calc_uvs_circle(bm, &mat, radius, FACE_NEW, uv);
        }
    }
    if !op.slots_in.bool("cap_tris") {
        dissolve_caps(bm);
    }
    set_verts_out(bm, op);
}

/// `BM_mesh_calc_uvs_circle`.
fn calc_uvs_circle(bm: &mut BMesh, mat: &Float4x4, radius: f32, oflag: i16, uv: usize) {
    let uv_scale = 0.5 / radius;
    let inv_mat = mat.inverted().unwrap_or_default();
    for f in faces_marked(bm, oflag) {
        let uvs: Vec<Float2> = bm
            .face_cos(f)
            .map(|co| {
                let co = inv_mat.transform_point(co);
                [0.5 + uv_scale * co[0], 0.5 + uv_scale * co[1]]
            })
            .collect();
        set_face_uvs(bm, uv, f, uvs);
    }
}

pub(crate) fn bmo_create_cone_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let (rad1, rad2) = (op.slots_in.float("radius1"), op.slots_in.float("radius2"));
    let depth_half = 0.5 * op.slots_in.float("depth");
    let segs = op.slots_in.int("segments");
    let cap_ends = op.slots_in.bool("cap_ends");
    let uv = uv_layer(bm, op);
    if segs <= 0 {
        return;
    }
    let mat = op.slots_in.mat4("matrix");
    let at = |x: f32, y: f32, z: f32| mat.transform_point([x, y, z]);
    let mark = if uv.is_some() { FACE_MARK } else { 0 };
    let cents = cap_ends.then(|| [-depth_half, depth_half].map(|z| add_vert(bm, at(0.0, 0.0, z))));

    let mut side_faces: Vec<FaceId> = Vec::new();
    let (mut first, mut last): (Option<[VertId; 2]>, Option<[VertId; 2]>) = (None, None);
    for i in 0..segs {
        let (sin_phi, cos_phi) = sin_cos_from_fraction(i, segs);
        let v1 = bm.vert_create(at(rad1 * sin_phi, rad1 * cos_phi, -depth_half), None, NOP);
        let v2 = bm.vert_create(at(rad2 * sin_phi, rad2 * cos_phi, depth_half), None, NOP);
        bm.oflag_enable(v1, VERT_MARK);
        bm.oflag_enable(v2, VERT_MARK);
        if let Some([last1, last2]) = last {
            if let Some([cent1, cent2]) = cents {
                add_face(bm, &[cent1, last1, v1], mark | FACE_NEW);
                add_face(bm, &[cent2, v2, last2], mark | FACE_NEW);
            }
            side_faces.push(add_face(bm, &[last1, last2, v2, v1], mark));
        }
        first = first.or(Some([v1, v2]));
        last = Some([v1, v2]);
    }
    let (Some([first1, first2]), Some([v1, v2])) = (first, last) else { return };
    if let Some([cent1, cent2]) = cents {
        add_face(bm, &[cent1, v1, first1], mark | FACE_NEW);
        add_face(bm, &[cent2, first2, v2], mark | FACE_NEW);
    }
    add_face(bm, &[v1, v2, first2, first1], mark);
    if let Some(uv) = uv {
        calc_uvs_cone(bm, &mat, rad2, rad1, segs, cap_ends, FACE_MARK, uv);
    }

    // An end without radius becomes one vertex.
    for (is_point, cent, next) in [(rad1 == 0.0, cents.map(|c| c[0]), false), (rad2 == 0.0, cents.map(|c| c[1]), true)]
    {
        if !is_point {
            continue;
        }
        if let Some(cent) = cent {
            bm.vert_kill(cent);
        }
        for &f in &side_faces {
            let first = bm.loops[bm.faces[f].l_first];
            let l = bm.loops[if next { first.next } else { first.prev }];
            bm.edge_collapse(l.e, l.v, true, true);
        }
    }
    if !op.slots_in.bool("cap_tris") {
        dissolve_caps(bm);
    }
    set_verts_out(bm, op);
}

/// `BM_mesh_calc_uvs_cone`: the side unrolled, and the caps below it.
fn calc_uvs_cone(
    bm: &mut BMesh,
    mat: &Float4x4,
    radius_top: f32,
    radius_bottom: f32,
    segments: i32,
    cap_ends: bool,
    oflag: i16,
    uv: usize,
) {
    let uv_width = 1.0 / segments as f32;
    let (uv_height, uv_center_y, uv_center_x_top, uv_center_x_bottom, uv_radius) =
        if cap_ends { (0.5, 0.25, 0.25, 0.75, 0.24) } else { (1.0, 0.5, 0.5, 0.5, 0.5) };
    // A cone's point takes the size of its other end.
    let uv_scale_top = if radius_top != 0.0 {
        uv_radius / radius_top
    } else if radius_bottom != 0.0 {
        uv_radius / radius_bottom
    } else {
        uv_radius
    };
    let uv_scale_bottom = if radius_bottom == 0.0 { uv_scale_top } else { uv_radius / radius_bottom };
    let local_up = normalize_v3(mat.transform_direction([0.0, 0.0, 1.0])).0;
    let inv_mat = mat.inverted().unwrap_or_default();

    let (mut x, mut y) = (1.0, 1.0 - uv_height);
    for f in faces_marked(bm, oflag) {
        if bm.faces[f].len == 4 && radius_top != 0.0 && radius_bottom != 0.0 {
            let mut uvs = [[0.0; 2]; 4];
            for (i, uv) in uvs.iter_mut().enumerate() {
                match i {
                    1 => y += uv_height,
                    2 => x -= uv_width,
                    3 => y -= uv_height,
                    _ => {}
                }
                *uv = [x, y];
            }
            set_face_uvs(bm, uv, f, uvs);
        } else {
            bm.face_normal_update(f);
            let is_top = dot_v3(bm.faces[f].no, local_up) > 0.0;
            let (center_x, scale) =
                if is_top { (uv_center_x_top, uv_scale_top) } else { (uv_center_x_bottom, uv_scale_bottom) };
            let uvs: Vec<Float2> = bm
                .face_cos(f)
                .map(|co| {
                    let co = inv_mat.transform_point(co);
                    [center_x + co[0] * scale, uv_center_y + co[1] * scale]
                })
                .collect();
            set_face_uvs(bm, uv, f, uvs);
        }
    }
}

pub(crate) fn bmo_create_cube_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let mut off = op.slots_in.float("size") / 2.0;
    if off == 0.0 {
        off = 0.5;
    }
    let uv = uv_layer(bm, op);
    let mat = op.slots_in.mat4("matrix");
    let mut verts: Array<VertId> = Array::default();
    for x in [-1.0, 1.0] {
        for y in [-1.0, 1.0] {
            for z in [-1.0, 1.0] {
                verts.push(add_vert(bm, mat.transform_point([x * off, y * off, z * off])));
            }
        }
    }
    for face in CUBE_FACES {
        add_face(bm, &face.map(|i| verts[i]), if uv.is_some() { FACE_MARK } else { 0 });
    }
    if let Some(uv) = uv {
        calc_uvs_cube(bm, FACE_MARK, uv);
    }
    set_verts_out(bm, op);
}

/// `BM_mesh_calc_uvs_cube`: the cube unfolded to a cross.
fn calc_uvs_cube(bm: &mut BMesh, oflag: i16, uv: usize) {
    const WIDTH: f32 = 0.25;
    let (mut x, mut y) = (0.375, 0.0);
    for f in faces_marked(bm, oflag) {
        let mut uvs = [[0.0; 2]; 4];
        for (i, uv) in uvs.iter_mut().enumerate() {
            *uv = [x, y];
            match i {
                0 => x += WIDTH,
                1 => y += WIDTH,
                2 => x -= WIDTH,
                _ => y -= WIDTH,
            }
        }
        set_face_uvs(bm, uv, f, uvs);
        if y >= 0.75 && x > 0.125 {
            (x, y) = (0.125, 0.5);
        } else if x <= 0.125 {
            (x, y) = (0.625, 0.5);
        } else {
            y += 0.25;
        }
    }
}
