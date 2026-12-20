// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_fill_grid.cc (v5.3.1).

//! Filling the space between two chains of edges with a grid of faces.

use crate::array::Array;
use crate::bmesh_class::{
    BM_EDGE, BM_ELEM_HIDDEN, BM_ELEM_SMOOTH, BM_FACE, BMesh, EdgeId, ElemId, FaceId, LoopId, VertId,
};
use crate::bmesh_core::NOP;
use crate::bmesh_edgeloop::{EdgeLoop, edgeloop_overlap_check};
use crate::bmesh_error::ErrorLevel;
use crate::bmesh_operators::BMOperator;
use crate::customdata::CustomData;
use crate::math_extra::Float3;
use blenlib::math_geom::{barycentric_weights_v2_quad, transform_point_by_tri_v3};
use blenlib::math_vector::{add_v3, interp_v3, len_v3v3, madd_v3_fl, mid, mul_v3_fl, negate_v3, normalize_v3, sub_v3};

const EDGE_MARK: i16 = 4;
const FACE_OUT: i16 = 16;

type Tri = [Float3; 3];

/// `quad_edges_to_normal`: the mean direction of two edges.
fn quad_edges_to_normal(a1: Float3, a2: Float3, b1: Float3, b2: Float3) -> Float3 {
    let dir = |v1: Float3, v2: Float3| normalize_v3(sub_v3(v2, v1)).0;
    normalize_v3(add_v3(dir(a1, a2), dir(b1, b2))).0
}

/// `quad_verts_to_barycentric_tri`: a triangle over the line between two vertices that points the way the
/// grid goes there.
fn quad_to_tri(co: [Float3; 2], next: [Float3; 2], prev: Option<[Float3; 2]>, is_flip: bool) -> Tri {
    let ([a, b], [a_next, b_next]) = (co, next);
    let mut no = quad_edges_to_normal(a, a_next, b, b_next);
    if let Some([a_prev, b_prev]) = prev {
        no = normalize_v3(add_v3(no, quad_edges_to_normal(a_prev, a, b_prev, b))).0;
    }
    if is_flip {
        no = negate_v3(no);
    }
    [a, b, add_v3(mid(a, b), mul_v3_fl(no, len_v3v3(a, b)))]
}

/// Corners at both ends of a border edge, if it has a face.
type Pair = Option<[LoopId; 2]>;

/// `bm_loop_pair_from_verts`.
fn loop_pair_from_verts(bm: &BMesh, v_a: VertId, v_b: VertId) -> Pair {
    let l = bm.edges[bm.edge_exists(v_a, v_b)?].l.opt()?;
    let l_next = bm.loops[l].next;
    Some(if bm.loops[l].v == v_a { [l, l_next] } else { [l_next, l] })
}

/// `bm_loop_pair_test_copy`: a border without faces takes the data of the one across.
fn loop_pair_test_copy(a: &mut Pair, b: &mut Pair) {
    if b.is_none() {
        *b = a.map(|[l1, l2]| [l2, l1]);
    } else if a.is_none() {
        *a = b.map(|[l1, l2]| [l2, l1]);
    }
}

struct Grid {
    verts: Array<VertId>,
    xtot: usize,
    ytot: usize,
}

impl Grid {
    fn at(&self, x: usize, y: usize) -> VertId {
        self.verts[x + y * self.xtot]
    }

    /// How much each border counts at a place.
    fn weights(&self, x: usize, y: usize) -> [f32; 4] {
        let (x_step, y_step) = (1.0 / (self.xtot - 1) as f32, 1.0 / (self.ytot - 1) as f32);
        let (x, y) = (x_step * x as f32, y_step * y as f32);
        barycentric_weights_v2_quad([x, 0.0], [0.0, y], [x, 1.0], [1.0, y], [x, y])
    }

    /// The vertices on the borders beside a place.
    fn borders(&self, x: usize, y: usize) -> [VertId; 4] {
        [self.at(x, 0), self.at(0, y), self.at(x, self.ytot - 1), self.at(self.xtot - 1, y)]
    }
}

/// `bm_grid_fill_array`: the vertices inside the grid, then its faces.
fn grid_fill_array(bm: &mut BMesh, grid: &mut Grid, use_flip: bool, op: &BMOperator) {
    let (mat_nr, use_smooth) = (op.slots_in.int("mat_nr") as i16, op.slots_in.bool("use_smooth"));
    let use_interp_simple = op.slots_in.bool("use_interp_simple");
    let has_interp = |cd: &CustomData| cd.layers.iter().any(|l| l.data.has_interp());
    let (use_vert_interp, use_loop_interp) = (has_interp(&bm.vdata), has_interp(&bm.ldata));
    let (xtot, ytot) = (grid.xtot, grid.ytot);
    let row = |bm: &BMesh, grid: &Grid, y: usize| [grid.at(0, y), grid.at(xtot - 1, y)].map(|v| bm.verts[v].co);
    let tri_a = quad_to_tri(row(bm, grid, 0), row(bm, grid, 1), None, false);
    let tri_b = quad_to_tri(row(bm, grid, ytot - 1), row(bm, grid, ytot - 2), None, true);

    let (mut x_a, mut x_b) = (Array::<Pair>::new(xtot - 1), Array::<Pair>::new(xtot - 1));
    let (mut y_a, mut y_b) = (Array::<Pair>::new(ytot - 1), Array::<Pair>::new(ytot - 1));
    if use_loop_interp {
        for x in 0..xtot - 1 {
            x_a[x] = loop_pair_from_verts(bm, grid.at(x, 0), grid.at(x + 1, 0));
            x_b[x] = loop_pair_from_verts(bm, grid.at(x, ytot - 1), grid.at(x + 1, ytot - 1));
            loop_pair_test_copy(&mut x_a[x], &mut x_b[x]);
        }
        for y in 0..ytot - 1 {
            y_a[y] = loop_pair_from_verts(bm, grid.at(0, y), grid.at(0, y + 1));
            y_b[y] = loop_pair_from_verts(bm, grid.at(xtot - 1, y), grid.at(xtot - 1, y + 1));
            loop_pair_test_copy(&mut y_a[y], &mut y_b[y]);
        }
    }

    for y in 1..ytot - 1 {
        let tri = quad_to_tri(row(bm, grid, y), row(bm, grid, y + 1), Some(row(bm, grid, y - 1)), false);
        for x in 1..xtot - 1 {
            let w = grid.weights(x, y);
            let borders = grid.borders(x, y);
            let [bottom, _, top, _] = borders.map(|v| bm.verts[v].co);
            let co = if use_interp_simple {
                borders.iter().zip(w).fold([0.0; 3], |co, (&v, w)| madd_v3_fl(co, bm.verts[v].co, w))
            } else {
                // As the first and the last row, moved to this one, the nearer the more.
                let co_a = transform_point_by_tri_v3(bottom, tri, tri_a);
                let co_b = transform_point_by_tri_v3(top, tri, tri_b);
                interp_v3(co_a, co_b, y as f32 / (ytot as f32 - 1.0))
            };
            let v = bm.vert_create(co, None, NOP);
            grid.verts[x + y * xtot] = v;
            if use_vert_interp {
                bm.vdata.interp(&borders.map(|v| v.slot()), Some(&w), v.slot());
            }
        }
    }

    for x in 0..xtot - 1 {
        for y in 0..ytot - 1 {
            let mut quad = [grid.at(x + 1, y), grid.at(x + 1, y + 1), grid.at(x, y + 1), grid.at(x, y)];
            if use_flip {
                quad.reverse();
            }
            let f = bm.face_create_quad_tri(&quad, None, NOP);
            if use_loop_interp {
                let borders = [x_a[x], y_a[y], x_b[x], y_b[y]];
                face_interp_from_borders(bm, f, grid, (x, y), borders, use_flip);
            }
            bm.oflag_enable(f, FACE_OUT);
            bm.faces[f].mat_nr = mat_nr;
            if use_smooth {
                bm.faces[f].enable(BM_ELEM_SMOOTH);
            }
        }
    }
}

/// Gives the corners of a face of the grid the data of the faces around it.
fn face_interp_from_borders(
    bm: &mut BMesh,
    f: FaceId,
    grid: &Grid,
    (x, y): (usize, usize),
    [x_a, y_a, x_b, y_b]: [Pair; 4],
    use_flip: bool,
) {
    let Some([l_example, _]) = x_a.or(y_a) else { return };
    bm.face_attrs_copy(bm.loops[l_example].f, f);
    let loops: Vec<LoopId> = bm.loops_of_face(f).collect();
    let &[l1, l2, l3, l4] = loops.as_slice() else { return };
    // Left bottom, left top, right bottom, right top.
    let corners = if use_flip { [l1, l2, l4, l3] } else { [l4, l3, l1, l2] };
    for (i, l) in corners.into_iter().enumerate() {
        let (x_side, y_side) = (i / 2, i % 2);
        let at = |pair: Pair, side: usize| {
            pair.map_or(0, |[first, second]| if side == 0 { first.slot() } else { second.slot() })
        };
        match (x_a, y_a) {
            (Some(_), Some(_)) => {
                let src = [at(x_a, x_side), at(y_a, y_side), at(x_b, x_side), at(y_b, y_side)];
                bm.ldata.interp(&src, Some(&grid.weights(x + x_side, y + y_side)), l.slot());
            }
            (Some(_), None) => {
                let t = (y + y_side) as f32 / (grid.ytot - 1) as f32;
                bm.ldata.interp(&[at(x_a, x_side), at(x_b, x_side)], Some(&[1.0 - t, t]), l.slot());
            }
            _ => {
                let t = (x + x_side) as f32 / (grid.xtot - 1) as f32;
                bm.ldata.interp(&[at(y_a, y_side), at(y_b, y_side)], Some(&[1.0 - t, t]), l.slot());
            }
        }
    }
}

/// `bm_grid_fill`: two opposite borders and the two rails between them.
fn grid_fill(bm: &mut BMesh, [a, b, rail_a, rail_b]: [&EdgeLoop; 4], op: &BMOperator) {
    let (xtot, ytot) = (a.len(), rail_a.len());
    if xtot < 2 || ytot < 2 || b.len() != xtot || rail_b.len() != ytot {
        return;
    }
    let mut grid = Grid { verts: Array::new(xtot * ytot), xtot, ytot };
    for (i, (&v_a, &v_b)) in a.verts.iter().zip(&b.verts).enumerate() {
        grid.verts[i] = v_a;
        grid.verts[(ytot - 1) * xtot + i] = v_b;
    }
    for (i, (&v_a, &v_b)) in rail_a.verts.iter().zip(&rail_b.verts).enumerate() {
        grid.verts[xtot * i] = v_a;
        grid.verts[xtot * i + xtot - 1] = v_b;
    }
    // The faces around say which way the new ones wind.
    let votes = |l: &EdgeLoop, dir: i32| -> i32 {
        l.pairs()
            .filter_map(|(v, v_next)| Some((v, bm.edge_exists(v, v_next)?)))
            .filter(|&(_, e)| bm.edge_is_boundary(e))
            .map(|(v, e)| if bm.loops[bm.edges[e].l].v == v { dir } else { -dir })
            .sum()
    };
    let use_flip = votes(a, -1) + votes(b, 1) + votes(rail_a, 1) + votes(rail_b, -1) < 0;
    grid_fill_array(bm, &mut grid, use_flip, op);
}

/// `bm_edgeloop_flag_set`.
fn edgeloop_flag_set(bm: &mut BMesh, l: &EdgeLoop, hflag: u8, value: bool) {
    for e in l.edges(bm) {
        bm.edges[e].set(hflag, value);
    }
}

pub(crate) fn bmo_grid_fill_exec(bm: &mut BMesh, op: &mut BMOperator) {
    bm.oflag_enable_all(op.slots_in.elems("edges"), BM_EDGE, EDGE_MARK);
    let eloops = bm.edgeloops_find(|bm, e| bm.oflag_test(e, EDGE_MARK), false);
    let Ok([mut a, mut b]) = <[EdgeLoop; 2]>::try_from(eloops) else {
        let msg = "Select two edge loops or a single closed edge loop from which two edge loops can be calculated";
        bm.error_raise(op, ErrorLevel::Cancel, msg);
        return;
    };
    let ends = |l: &EdgeLoop| Some((*l.verts.first()?, *l.verts.last()?));
    let (Some((a_first, a_last)), Some((b_first, b_last))) = (ends(&a), ends(&b)) else { return };
    if a.is_closed || b.is_closed {
        bm.error_raise(op, ErrorLevel::Cancel, "Closed loops unsupported");
        return;
    }
    // The rails run along open edges, but not along the two loops.
    edgeloop_flag_set(bm, &a, BM_ELEM_HIDDEN, true);
    edgeloop_flag_set(bm, &b, BM_ELEM_HIDDEN, true);
    let test =
        |bm: &BMesh, e: EdgeId| !bm.edges[e].test(BM_ELEM_HIDDEN) && (bm.edge_is_wire(e) || bm.edge_is_boundary(e));
    let find_rails = |bm: &mut BMesh, to_first: VertId, to_last: VertId| {
        let rail_a = bm.edgeloops_find_path(test, a_first, to_first)?;
        Some((rail_a, bm.edgeloops_find_path(test, a_last, to_last)?))
    };
    let mut rails = find_rails(bm, b_first, b_last);
    if rails.is_none() {
        rails = find_rails(bm, b_last, b_first);
        if rails.is_some() {
            b.flip();
        }
    }
    edgeloop_flag_set(bm, &a, BM_ELEM_HIDDEN, false);
    edgeloop_flag_set(bm, &b, BM_ELEM_HIDDEN, false);
    let Some((mut rail_a, mut rail_b)) = rails else {
        bm.error_raise(op, ErrorLevel::Cancel, "Loops are not connected by wire/boundary edges");
        return;
    };
    if edgeloop_overlap_check(&rail_a, &rail_b) {
        bm.error_raise(op, ErrorLevel::Cancel, "Connecting edge loops overlap");
        return;
    }
    // Sides of different lengths get more vertices, which are removed again at the end.
    let mut split_edges = Vec::new();
    for (l_a, l_b) in [(&mut a, &mut b), (&mut rail_a, &mut rail_b)] {
        let (len_a, len_b) = (l_a.len(), l_b.len());
        if len_a < len_b {
            l_a.expand(bm, len_b, Some(&mut split_edges));
        } else if len_b < len_a {
            l_b.expand(bm, len_a, Some(&mut split_edges));
        }
    }
    grid_fill(bm, [&a, &b, &rail_a, &rail_b], op);
    for e in split_edges {
        bm.edge_collapse(e, bm.edges[e].v2, true, true);
    }
    op.slots_out.set_elems("faces.out", bm.elems_with_oflag(BM_FACE, FACE_OUT));
}
