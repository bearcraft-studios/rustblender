// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_subdivide.cc (v5.3.1). Waiting for slots that hold
// the caller's own patterns (`custom_patterns`), which only C code of the original fills.

//! Subdividing edges, with the faces between them.

use crate::array::Array;
use crate::bmesh_class::{
    BM_ALL_NOLOOP, BM_EDGE, BM_ELEM_SELECT, BM_VERT, BMesh, EdgeId, Elem, ElemId, FaceId, LoopId, VertId,
};
use crate::bmesh_operators::{BMOperator, SlotMap};
use crate::customdata::CdType;
use crate::math_extra::{Float3, shell_v3v3_mid_normalized_to_dist};
use crate::noise_perlin::new_perlin_turbulence;
use blenlib::math_base::interpf;
use blenlib::math_geom::{isect_plane_plane_plane_v3, plane_from_point_normal_v3};
use blenlib::math_vector::{
    add_v3, cross_v3, dot_v3, interp_v3, interp_v3_slerp, len_squared_v3v3, len_v3v3, madd_v3_fl, mid, mul_v3_fl,
    normalize_v3, normalize_v3_length, ortho_basis_v3, project_v3_plane, reflect_v3, sub_v3,
};
use blenlib::rand::RandomNumberGenerator;

const SUBD_SPLIT: i16 = 1;
const EDGE_PERCENT: i16 = 2;
const ELE_INNER: i16 = 8;
const ELE_SPLIT: i16 = 16;

/// `SUBD_CORNER_*`: how a quad with two neighbouring edges cut is filled.
pub const SUBD_CORNER_INNERVERT: i32 = 0;
pub const SUBD_CORNER_PATH: i32 = 1;
pub const SUBD_CORNER_FAN: i32 = 2;

/// `SUBD_FALLOFF_LIN`.
const SUBD_FALLOFF_LIN: i32 = 4;

/// `SUBDIV_SELECT_*`: what is selected after a cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubdivSelect {
    None,
    /// What was cut, with the new parts.
    Orig,
    /// The new parts inside.
    Inner,
    /// The new loop of edges.
    LoopCut,
}

/// `bmesh_subd_falloff_calc`.
#[must_use]
pub fn subd_falloff_calc(falloff: i32, val: f32) -> f32 {
    match falloff {
        // Smooth, sphere, root, sharp, inverse square.
        0 => 3.0 * val * val - 2.0 * val * val * val,
        1 => (2.0 * val - val * val).sqrt(),
        2 => val.sqrt(),
        3 => val * val,
        7 => val * (2.0 - val),
        _ => val,
    }
}

/// `SubDParams`.
#[derive(Clone, Debug, Default)]
struct Params {
    numcuts: usize,
    smooth: f32,
    smooth_falloff: i32,
    fractal: f32,
    along_normal: f32,
    use_smooth_even: bool,
    use_sphere: bool,
    edge_percents: SlotMap,
    fractal_ofs: Float3,
    /// The first shape key layer, and the one new positions are kept in until all edges are cut.
    shape_first: usize,
    shape_tmp: usize,
}

/// A vertex new ones lie between: where it was and its normal.
#[derive(Clone, Copy)]
struct End {
    co: Float3,
    no: Float3,
}

impl End {
    fn of(bm: &BMesh, v: VertId) -> Self {
        Self { co: bm.verts[v].co, no: bm.verts[v].no }
    }
}

/// `bmo_subd_init_shape_info`, with the layer it needs.
fn init_shape_info(bm: &mut BMesh, params: &mut Params) {
    bm.data_layer_add(BM_VERT, CdType::ShapeKey);
    params.shape_first = bm.vdata.layer_index(CdType::ShapeKey).unwrap_or(0);
    params.shape_tmp = params.shape_first + bm.vdata.number_of_layers(CdType::ShapeKey) - 1;
}

fn free_shape_info(bm: &mut BMesh, params: &Params) {
    bm.vdata.free_layer(params.shape_tmp);
}

/// `connect_smallest_face`: cuts the smallest face that has both vertices between them.
fn connect_smallest_face(bm: &mut BMesh, v_a: VertId, v_b: VertId) -> Option<(EdgeId, FaceId)> {
    let (l_a, l_b) = bm.vert_pair_share_face_by_len(v_a, v_b, true)?;
    let (f_new, l_new) = bm.face_split(bm.loops[l_a].f, l_a, l_b, None, false)?;
    Some((bm.loops[l_new].e, f_new))
}

/// `interp_slerp_co_no_v3`: a point on the arc between two positions with normals.
fn interp_slerp_co_no(a: End, b: End, no_dir: Float3, fac: f32) -> Float3 {
    let no_mid = normalize_v3(add_v3(a.no, b.no)).0;
    let (no_ortho, len) = normalize_v3(cross_v3(no_mid, no_dir));
    let center = if len == 0.0 {
        None
    } else {
        // The arc's middle is where the planes across both normals meet.
        let across = |no: Float3| {
            let v = cross_v3(no_ortho, no);
            project_v3_plane(v, no_ortho, v)
        };
        isect_plane_plane_plane_v3(
            plane_from_point_normal_v3(a.co, across(a.no)),
            plane_from_point_normal_v3(b.co, across(b.no)),
            plane_from_point_normal_v3(b.co, no_ortho),
        )
    };
    let center = center.unwrap_or_else(|| mid(a.co, b.co));
    let (ofs_a, dist_a) = normalize_v3(sub_v3(a.co, center));
    let (ofs_b, dist_b) = normalize_v3(sub_v3(b.co, center));
    match interp_v3_slerp(ofs_a, ofs_b, fac) {
        Some(ofs) => madd_v3_fl(center, ofs, interpf(dist_b, dist_a, fac)),
        None => interp_v3(a.co, b.co, fac),
    }
}

/// `alter_co`: works out where a new vertex goes and keeps it in the spare shape key layer; `perc` is
/// its place between `a` and `b`.
fn alter_co(bm: &mut BMesh, v: VertId, params: &Params, perc: f32, a: End, b: End) {
    const EPS_UNIT_VEC: f32 = 1e-5;
    let v_co = bm.verts[v].co;
    let mut co = v_co;
    if params.use_sphere {
        co = normalize_v3_length(co, params.smooth).0;
    } else if params.smooth != 0.0 {
        // Two arcs, one for each end's normal, blended.
        let no_dir = normalize_v3(sub_v3(a.co, b.co)).0;
        let arc = |no: Float3, reflected_end: bool| {
            let no_reflect = reflect_v3(no, no_dir);
            if len_squared_v3v3(no, no_reflect) < EPS_UNIT_VEC {
                interp_v3(a.co, b.co, perc)
            } else if reflected_end {
                interp_slerp_co_no(a, End { co: b.co, no: no_reflect }, no_dir, perc)
            } else {
                interp_slerp_co_no(End { co: a.co, no: no_reflect }, b, no_dir, perc)
            }
        };
        co = interp_v3(arc(a.no, true), arc(b.no, false), perc);
        let mut smooth = if params.smooth_falloff == SUBD_FALLOFF_LIN {
            1.0
        } else {
            1.0 + subd_falloff_calc(params.smooth_falloff, (1.0 - 2.0 * (0.5 - perc).abs()).abs())
        };
        if params.use_smooth_even {
            smooth *= shell_v3v3_mid_normalized_to_dist(a.no, b.no);
        }
        smooth *= params.smooth;
        if smooth != 1.0 {
            co = interp_v3(interp_v3(a.co, b.co, perc), co, smooth);
        }
    }
    if params.fractal != 0.0 {
        let fac = params.fractal * len_v3v3(a.co, b.co);
        let normal = mid(a.no, b.no);
        let (base1, base2) = ortho_basis_v3(normal);
        let [x, y, z] = mul_v3_fl(add_v3(v_co, params.fractal_ofs), 10.0);
        let turbulence = |x: f32, y: f32, z: f32| fac * (new_perlin_turbulence(x, y, z, 15) - 0.5);
        let tvec = [turbulence(x, y, z), turbulence(y, x, z), turbulence(y, z, x)];
        co = madd_v3_fl(co, normal, tvec[0]);
        co = madd_v3_fl(co, base1, tvec[1] * (1.0 - params.along_normal));
        co = madd_v3_fl(co, base2, tvec[2] * (1.0 - params.along_normal));
    }
    bm.vdata.set_shape_key(params.shape_tmp, v.slot(), co);
    if params.shape_tmp > params.shape_first {
        // Shape keys move along. As in the original, all but the first, the spare layer included.
        let tvec = sub_v3(v_co, co);
        for layer in params.shape_first + 1..=params.shape_tmp {
            let key = bm.vdata.get_shape_key(layer, v.slot());
            bm.vdata.set_shape_key(layer, v.slot(), sub_v3(key, tvec));
        }
    }
}

/// `bm_subdivide_edge_addvert`.
fn edge_addvert(
    bm: &mut BMesh,
    edge: EdgeId,
    params: &Params,
    factor_edge_split: f32,
    factor_subd: f32,
    v_a: VertId,
    v_b: VertId,
) -> (VertId, EdgeId) {
    let (v_new, e_new) = bm.edge_split(edge, bm.edges[edge].v1, factor_edge_split);
    bm.oflag_enable(v_new, ELE_INNER);
    let (a, b) = (End::of(bm, v_a), End::of(bm, v_b));
    alter_co(bm, v_new, params, factor_subd, a, b);
    bm.verts[v_new].no = normalize_v3(interp_v3(a.no, b.no, factor_subd)).0;
    (v_new, e_new)
}

/// `subdivide_edge_num`.
fn subdivide_edge_num(
    bm: &mut BMesh,
    edge: EdgeId,
    curpoint: usize,
    totpoint: usize,
    params: &Params,
    v_a: VertId,
    v_b: VertId,
) -> (VertId, EdgeId) {
    let (factor_edge_split, factor_subd) = if bm.oflag_test(edge, EDGE_PERCENT) && totpoint == 1 {
        (params.edge_percents.float(edge), 0.0)
    } else {
        (1.0 / (totpoint + 1 - curpoint) as f32, (curpoint + 1) as f32 / (totpoint + 1) as f32)
    };
    edge_addvert(bm, edge, params, factor_edge_split, factor_subd, v_a, v_b)
}

/// `bm_subdivide_multicut`.
fn subdivide_multicut(bm: &mut BMesh, edge: EdgeId, params: &Params) {
    let [v1, v2] = bm.verts_of_edge(edge);
    let (end1, end2) = (End::of(bm, v1), End::of(bm, v2));
    for i in 0..params.numcuts {
        let (v, e_new) = subdivide_edge_num(bm, edge, i, params.numcuts, params, v1, v2);
        for ele in [Elem::Vert(v), Elem::Edge(edge), Elem::Edge(e_new)] {
            bm.oflag_enable(ele, SUBD_SPLIT | ELE_SPLIT);
        }
    }
    alter_co(bm, v1, params, 0.0, end1, end2);
    alter_co(bm, v2, params, 1.0, end1, end2);
}

/// Fills a face whose edges were cut; `verts` are its vertices from the first cut edge on.
type Fill = fn(&mut BMesh, &Array<VertId>, &Params);

/// `SubDPattern`: which edges of a face are cut, and what fills it then.
struct Pattern {
    seledges: &'static [bool],
    fill: Fill,
}

fn quad_1edge_split(bm: &mut BMesh, verts: &Array<VertId>, params: &Params) {
    let numcuts = params.numcuts;
    let mut add = 2;
    for i in 0..numcuts {
        if numcuts.is_multiple_of(2) {
            if i == numcuts / 2 {
                add -= 1;
            }
            connect_smallest_face(bm, verts[i], verts[numcuts + add]);
        } else {
            connect_smallest_face(bm, verts[i], verts[numcuts + add]);
            if i == numcuts / 2 {
                add -= 1;
                connect_smallest_face(bm, verts[i], verts[numcuts + add]);
            }
        }
    }
}

const QUAD_1EDGE: Pattern = Pattern { seledges: &[true, false, false, false], fill: quad_1edge_split };

fn quad_2edge_split_path(bm: &mut BMesh, verts: &Array<VertId>, params: &Params) {
    let numcuts = params.numcuts;
    for i in 0..numcuts {
        connect_smallest_face(bm, verts[i], verts[numcuts + (numcuts - i)]);
    }
    connect_smallest_face(bm, verts[numcuts * 2 + 3], verts[numcuts * 2 + 1]);
}

const QUAD_2EDGE_PATH: Pattern = Pattern { seledges: &[true, true, false, false], fill: quad_2edge_split_path };

fn quad_2edge_split_innervert(bm: &mut BMesh, verts: &Array<VertId>, params: &Params) {
    let numcuts = params.numcuts;
    let mut v_last = verts[numcuts];
    for i in (0..numcuts).rev() {
        let Some((e, _)) = connect_smallest_face(bm, verts[i], verts[numcuts + (numcuts - i)]) else { return };
        let [v1, v2] = bm.verts_of_edge(e);
        let (v, _) = edge_addvert(bm, e, params, 0.5, 0.5, v1, v2);
        if i != numcuts - 1 {
            connect_smallest_face(bm, v_last, v);
        }
        v_last = v;
    }
    connect_smallest_face(bm, v_last, verts[numcuts * 2 + 2]);
}

const QUAD_2EDGE_INNERVERT: Pattern =
    Pattern { seledges: &[true, true, false, false], fill: quad_2edge_split_innervert };

fn quad_2edge_split_fan(bm: &mut BMesh, verts: &Array<VertId>, params: &Params) {
    let numcuts = params.numcuts;
    for i in 0..numcuts {
        connect_smallest_face(bm, verts[i], verts[numcuts * 2 + 2]);
        connect_smallest_face(bm, verts[numcuts + (numcuts - i)], verts[numcuts * 2 + 2]);
    }
}

const QUAD_2EDGE_FAN: Pattern = Pattern { seledges: &[true, true, false, false], fill: quad_2edge_split_fan };

fn quad_3edge_split(bm: &mut BMesh, verts: &Array<VertId>, params: &Params) {
    let numcuts = params.numcuts;
    let mut add = 0;
    for i in 0..numcuts {
        if i == numcuts / 2 {
            if !numcuts.is_multiple_of(2) {
                connect_smallest_face(bm, verts[numcuts - i - 1 + add], verts[i + numcuts + 1]);
            }
            add = numcuts * 2 + 2;
        }
        connect_smallest_face(bm, verts[numcuts - i - 1 + add], verts[i + numcuts + 1]);
    }
    for i in 0..numcuts / 2 + 1 {
        connect_smallest_face(bm, verts[i], verts[(numcuts - i) + numcuts * 2 + 1]);
    }
}

const QUAD_3EDGE: Pattern = Pattern { seledges: &[true, true, true, false], fill: quad_3edge_split };

/// Marks an edge and a face inside a grid.
fn mark_inner(bm: &mut BMesh, (e, f): (EdgeId, FaceId)) {
    bm.oflag_enable(e, ELE_INNER);
    bm.oflag_enable(f, ELE_INNER);
}

fn quad_4edge_subdivide(bm: &mut BMesh, verts: &Array<VertId>, params: &Params) {
    let numcuts = params.numcuts;
    let s = numcuts + 2;
    // The grid, row by row.
    let mut lines: Array<VertId> = Array::new(s * s);
    for i in 0..s {
        lines[i] = verts[numcuts * 3 + 2 + (numcuts + 1 - i)];
        lines[(s - 1) * s + i] = verts[numcuts + i];
    }
    for i in 0..numcuts {
        let (v1, v2) = (verts[i], verts[numcuts * 2 + 2 + (numcuts - i - 1)]);
        let Some((e, f_new)) = connect_smallest_face(bm, v1, v2) else { continue };
        mark_inner(bm, (e, f_new));
        lines[(i + 1) * s] = v1;
        lines[(i + 1) * s + s - 1] = v2;
        for a in 0..numcuts {
            let (v, e_new) = subdivide_edge_num(bm, e, a, numcuts, params, v1, v2);
            bm.oflag_enable(e_new, ELE_INNER);
            lines[(i + 1) * s + a + 1] = v;
        }
    }
    for i in 1..s {
        for j in 1..=numcuts {
            if let Some(new) = connect_smallest_face(bm, lines[i * s + j], lines[(i - 1) * s + j]) {
                mark_inner(bm, new);
            }
        }
    }
}

const QUAD_4EDGE: Pattern = Pattern { seledges: &[true, true, true, true], fill: quad_4edge_subdivide };

fn tri_1edge_split(bm: &mut BMesh, verts: &Array<VertId>, params: &Params) {
    for i in 0..params.numcuts {
        connect_smallest_face(bm, verts[i], verts[params.numcuts + 1]);
    }
}

const TRI_1EDGE: Pattern = Pattern { seledges: &[true, false, false], fill: tri_1edge_split };

fn tri_3edge_subdivide(bm: &mut BMesh, verts: &Array<VertId>, params: &Params) {
    let numcuts = params.numcuts;
    // The rows of the triangle, from its tip.
    let mut lines: Array<Array<VertId>> = (0..numcuts + 2).map(|i| Array::new(i + 1)).collect();
    lines[0][0] = verts[numcuts * 2 + 1];
    let last = numcuts + 1;
    for i in 0..numcuts {
        lines[last][i + 1] = verts[i];
    }
    lines[last][0] = verts[numcuts * 3 + 2];
    lines[last][numcuts + 1] = verts[numcuts];

    for i in 0..numcuts {
        let (v_a, v_b) = (verts[numcuts * 2 + 2 + i], verts[numcuts + numcuts - i]);
        let Some((e, f_new)) = connect_smallest_face(bm, v_a, v_b) else { return };
        mark_inner(bm, (e, f_new));
        lines[i + 1][0] = v_a;
        lines[i + 1][i + 1] = v_b;
        for j in 0..i {
            let (v, e_new) = subdivide_edge_num(bm, e, j, i, params, v_a, v_b);
            lines[i + 1][j + 1] = v;
            bm.oflag_enable(e_new, ELE_INNER);
        }
    }
    for i in 1..=numcuts {
        for j in 0..i {
            for k in [j, j + 1] {
                let (v_a, v_b) = (lines[i][k], lines[i + 1][j + 1]);
                if let Some(new) = connect_smallest_face(bm, v_a, v_b) {
                    mark_inner(bm, new);
                }
            }
        }
    }
}

const TRI_3EDGE: Pattern = Pattern { seledges: &[true, true, true], fill: tri_3edge_subdivide };

/// `SubDFaceData`: a face to fill after its edges are cut.
struct FaceData {
    face: FaceId,
    totedgesel: usize,
    /// The pattern, and the vertex it starts at.
    pattern: Option<(Fill, VertId)>,
}

/// Finds how a face is to be filled; `None` if none of its edges is cut.
fn match_face(bm: &BMesh, face: FaceId, patterns: &[Pattern]) -> Option<FaceData> {
    let loops: Array<LoopId> = bm.loops_of_face(face).collect();
    let len = loops.len();
    let is_split = |i: usize| bm.oflag_test(bm.loops[loops[i % len]].e, SUBD_SPLIT);
    let split: Vec<EdgeId> = (0..len).filter(|&i| is_split(i)).map(|i| bm.loops[loops[i]].e).collect();
    let mut totedgesel = split.len();
    // Two edges in line make no corner to cut.
    if let [e1, e2] = split.as_slice()
        && bm.edge_share_vert(*e1, *e2).is_some()
    {
        let dir = |e: EdgeId| {
            let [v1, v2] = bm.verts_of_edge(e);
            normalize_v3(sub_v3(bm.verts[v2].co, bm.verts[v1].co)).0
        };
        if dot_v3(dir(*e1), dir(*e2)).abs() > 1.0 - 0.00005 {
            totedgesel = 0;
        }
    }
    for pattern in patterns.iter().filter(|p| p.seledges.len() == len) {
        let start = (0..len).find(|&a| pattern.seledges.iter().enumerate().all(|(b, &sel)| is_split(a + b) == sel));
        if let Some(a) = start {
            return Some(FaceData { face, totedgesel, pattern: Some((pattern.fill, bm.loops[loops[a]].v)) });
        }
    }
    (totedgesel != 0).then_some(FaceData { face, totedgesel, pattern: None })
}

/// Connects the cuts of two edges of a face straight across it.
fn fill_straight(bm: &mut BMesh, face: FaceId, numcuts: usize) {
    let loops: Array<LoopId> = bm.loops_of_face(face).collect();
    let vlen = loops.len();
    let is_inner = |i: usize| bm.oflag_test(bm.loops[loops[i % vlen]].v, ELE_INNER);
    let starts = |i: usize| !is_inner(i + vlen - 1) && is_inner(i);
    // The first cut of one edge, and the last of the other.
    let mut a = (0..vlen).find(|&a| starts(a)).unwrap_or(vlen);
    let after = (a + numcuts + 1) % vlen;
    let mut b = if is_inner(after) {
        after
    } else {
        // As the original, which keeps the last place it looked at.
        let place = |j: usize| (j + a + numcuts + 1) % vlen;
        (0..vlen).map(place).find(|&b| starts(b)).unwrap_or_else(|| place(vlen - 1))
    };
    b += numcuts - 1;
    let mut splits = Vec::with_capacity(numcuts);
    for _ in 0..numcuts {
        let (l_a, l_b) = (loops[a % vlen], loops[b % vlen]);
        // Not where another face has both vertices.
        let v_b = bm.loops[l_b].v;
        let shared =
            bm.loops_of_vert(bm.loops[l_a].v).any(|l| bm.loops[l].f != face && bm.vert_in_face(v_b, bm.loops[l].f));
        if !shared {
            splits.push((l_a, l_b));
        }
        b = (b + vlen - 1) % vlen;
        a = (a + 1) % vlen;
    }
    for (l_a, l_b) in splits {
        if let Some((_, l_new)) = bm.face_split(face, l_a, l_b, None, false) {
            bm.oflag_enable(bm.loops[l_new].e, ELE_INNER);
        }
    }
}

/// Moves the vertices to the positions kept in the spare layer.
fn apply_positions(bm: &mut BMesh, params: &Params) {
    let verts: Vec<VertId> = bm.verts.ids().collect();
    for v in verts {
        bm.verts[v].co = bm.vdata.get_shape_key(params.shape_tmp, v.slot());
    }
}

pub(crate) fn bmo_subdivide_edges_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let s = &op.slots_in;
    bm.oflag_enable_all(s.elems("edges"), BM_EDGE, SUBD_SPLIT);
    let mut patterns = Vec::new();
    if s.bool("use_single_edge") {
        patterns.push(QUAD_1EDGE);
    }
    match s.int("quad_corner_type") {
        SUBD_CORNER_PATH => patterns.push(QUAD_2EDGE_PATH),
        SUBD_CORNER_INNERVERT => patterns.push(QUAD_2EDGE_INNERVERT),
        SUBD_CORNER_FAN => patterns.push(QUAD_2EDGE_FAN),
        _ => {}
    }
    if s.bool("use_single_edge") {
        patterns.push(TRI_1EDGE);
    }
    if s.bool("use_grid_fill") {
        patterns.push(QUAD_4EDGE);
    }
    patterns.push(QUAD_3EDGE);
    if s.bool("use_grid_fill") {
        patterns.push(TRI_3EDGE);
    }
    let mut params = Params {
        numcuts: usize::try_from(s.int("cuts")).unwrap_or(0),
        smooth: s.float("smooth"),
        smooth_falloff: s.int("smooth_falloff"),
        fractal: s.float("fractal"),
        along_normal: s.float("along_normal"),
        use_smooth_even: s.bool("use_smooth_even"),
        use_sphere: s.bool("use_sphere"),
        edge_percents: s.map("edge_percents").clone(),
        ..Params::default()
    };
    let use_only_quads = s.bool("use_only_quads");

    // New positions are worked out from the old ones, so they wait until every edge is cut.
    init_shape_info(bm, &mut params);
    let verts: Vec<VertId> = bm.verts.ids().collect();
    for v in verts {
        bm.vdata.set_shape_key(params.shape_tmp, v.slot(), bm.verts[v].co);
    }
    let edges: Vec<Elem> = bm.elems_with_oflag(BM_EDGE, SUBD_SPLIT);
    if params.fractal != 0.0 {
        let mut rng = RandomNumberGenerator::new_srandom(s.int("seed").cast_unsigned());
        params.fractal_ofs = [0; 3].map(|_| rng.get_f32() * 200.0);
    }
    for (key, _) in params.edge_percents.iter() {
        bm.oflag_enable(key, EDGE_PERCENT);
    }

    let mut facedata: Vec<FaceData> = Vec::new();
    let faces: Vec<FaceId> = bm.faces.ids().collect();
    for face in faces {
        if use_only_quads && bm.faces[face].len != 4 {
            continue;
        }
        if let Some(data) = match_face(bm, face, &patterns) {
            bm.oflag_enable(face, SUBD_SPLIT);
            facedata.push(data);
        }
    }

    for e in edges.iter().filter_map(|e| e.edge()) {
        subdivide_multicut(bm, e, &params);
    }
    op.slots_in.set_elems("edges", edges);
    apply_positions(bm, &params);

    while let Some(data) = facedata.pop() {
        match data.pattern {
            None if data.totedgesel == 2 && params.numcuts > 0 => fill_straight(bm, data.face, params.numcuts),
            None => {}
            Some((fill, start)) => {
                let mut verts: Array<VertId> = bm.verts_of_face(data.face).collect();
                // From the vertex after the pattern's first.
                let a = verts.iter().position(|&v| v == start).map_or(0, |j| j + 1);
                let n = verts.len();
                verts.as_mut_slice().rotate_left(a % n.max(1));
                fill(bm, &verts, &params);
            }
        }
    }
    apply_positions(bm, &params);
    free_shape_info(bm, &params);

    // Creased corners don't spread to new vertices.
    if let Some(layer) = bm.vdata.named_layer_index(CdType::Float, "crease_vert") {
        let verts: Vec<VertId> = bm.verts.ids().filter(|&v| bm.oflag_test(v, ELE_INNER)).collect();
        for v in verts {
            bm.vdata.set_float(layer, v.slot(), 0.0);
        }
    }
    op.slots_out.set_elems("geom_inner.out", bm.elems_with_oflag(BM_ALL_NOLOOP, ELE_INNER));
    op.slots_out.set_elems("geom_split.out", bm.elems_with_oflag(BM_ALL_NOLOOP, ELE_SPLIT));
    op.slots_out.set_elems("geom.out", bm.elems_with_oflag(BM_ALL_NOLOOP, ELE_INNER | ELE_SPLIT | SUBD_SPLIT));
}

pub(crate) fn bmo_bisect_edges_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let mut params = Params {
        numcuts: usize::try_from(op.slots_in.int("cuts")).unwrap_or(0),
        edge_percents: op.slots_in.map("edge_percents").clone(),
        ..Params::default()
    };
    init_shape_info(bm, &mut params);
    for (key, _) in params.edge_percents.iter() {
        bm.oflag_enable(key, EDGE_PERCENT);
    }
    for e in op.slots_in.edges("edges") {
        subdivide_multicut(bm, e, &params);
    }
    op.slots_out.set_elems("geom_split.out", bm.elems_with_oflag(BM_ALL_NOLOOP, ELE_SPLIT));
    free_shape_info(bm, &params);
}

/// The settings of [`BMesh::esubdivide`].
#[derive(Clone, Copy, Debug, Default)]
pub struct SubdivideParams {
    pub smooth: f32,
    pub smooth_falloff: i32,
    pub use_smooth_even: bool,
    pub fractal: f32,
    pub along_normal: f32,
    pub numcuts: i32,
    pub corner_type: i32,
    pub use_single_edge: bool,
    pub use_grid_fill: bool,
    pub use_only_quads: bool,
    pub seed: i32,
}

impl BMesh {
    /// `BM_mesh_esubdivide`: subdivides the edges with a flag, as the subdivide and loop cut tools do.
    /// Waiting for the UV selection: it doesn't follow the cut yet.
    pub fn esubdivide(&mut self, edge_hflag: u8, p: &SubdivideParams, select: SubdivSelect) {
        let edges = self.elems_with_hflag(BM_EDGE, edge_hflag, true);
        let op = self.op_call("subdivide_edges", |s| {
            s.set_elems("edges", edges);
            s.set_float("smooth", p.smooth);
            s.set_int("smooth_falloff", p.smooth_falloff);
            s.set_bool("use_smooth_even", p.use_smooth_even);
            s.set_float("fractal", p.fractal);
            s.set_float("along_normal", p.along_normal);
            s.set_int("cuts", p.numcuts);
            s.set_int("quad_corner_type", p.corner_type);
            s.set_bool("use_single_edge", p.use_single_edge);
            s.set_bool("use_grid_fill", p.use_grid_fill);
            s.set_bool("use_only_quads", p.use_only_quads);
            s.set_int("seed", p.seed);
        });
        let Some(op) = op else { return };
        if edge_hflag & BM_ELEM_SELECT == 0 {
            return;
        }
        let inner = op.slots_out.elems("geom_inner.out");
        match select {
            SubdivSelect::None => {}
            SubdivSelect::Orig => {
                self.elems_hflag_enable(inner, BM_ALL_NOLOOP, BM_ELEM_SELECT, true);
                self.select_flush_from_verts(true);
            }
            SubdivSelect::Inner => self.elems_hflag_enable(inner, BM_EDGE | BM_VERT, BM_ELEM_SELECT, true),
            SubdivSelect::LoopCut => {
                self.elem_hflag_disable_all(BM_ALL_NOLOOP, BM_ELEM_SELECT, false);
                self.elems_hflag_enable(inner, BM_EDGE, BM_ELEM_SELECT, true);
            }
        }
    }
}
