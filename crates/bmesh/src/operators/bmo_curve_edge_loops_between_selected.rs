// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_curve_edge_loops_between_selected.cc (v5.3.1).

//! Bending loops of edges into curves through the selected vertices.

use crate::array::Array;
use crate::bmesh_class::{BM_ELEM_HIDDEN, BM_ELEM_TAG, BM_VERT, BMesh, EdgeId, VertId};
use crate::bmesh_operators::BMOperator;
use crate::math_extra::Float3;
use crate::operators::edge_loop_splines::{EPSILON, Splines, coords, lock_axes, segment_index};
use blenlib::length_parameterize::{accumulate_lengths, interpolate, sample_at_lengths};
use blenlib::math_vector::{dot_v3, interp_v3, len_squared_v3, sub_v3};
use rustc_hash::FxHashSet;

/// `CURVE_CLAMP_ELEVATION_*`: only move vertices outwards, or inwards.
const CLAMP_RAISE: i32 = 1;
const CLAMP_LOWER: i32 = 2;
/// `CURVE_INTERP_*`.
const INTERP_CUBIC: i32 = 0;

/// `CurveChainData`.
#[derive(Clone, Debug, Default)]
struct Chain {
    verts: Vec<VertId>,
    is_closed: bool,
}

fn is_tagged(bm: &BMesh, v: VertId) -> bool {
    bm.verts[v].test(BM_ELEM_TAG)
}

fn is_hidden(bm: &BMesh, e: EdgeId) -> bool {
    bm.edges[e].test(BM_ELEM_HIDDEN)
}

/// `traverse_edge_loop`: goes on from an edge across quads, or along wire. The vertices, and whether it
/// came back.
fn traverse_edge_loop(
    bm: &BMesh,
    v_start: VertId,
    e_start: EdgeId,
    visited: &mut FxHashSet<EdgeId>,
) -> (Vec<VertId>, bool) {
    let (mut v, mut e) = (v_start, e_start);
    let mut verts = Vec::new();
    visited.insert(e);
    loop {
        let v_next = bm.edges[e].other_vert(v);
        if v_next == v_start {
            return (verts, true);
        }
        verts.push(v_next);
        let is_wire = bm.edge_is_wire(e);
        let around: Vec<EdgeId> =
            bm.edges_of_vert(v_next).filter(|&e| bm.edge_is_wire(e) == is_wire && !is_hidden(bm, e)).collect();
        let ok = if is_wire { around.len() == 2 } else { (3..=4).contains(&around.len()) };
        let next = around
            .into_iter()
            .find(|&o| o != e && !visited.contains(&o) && !bm.edge_share_quad_check(e, o))
            .filter(|_| ok);
        let Some(e_next) = next else { return (verts, false) };
        (v, e) = (v_next, e_next);
        visited.insert(e);
    }
}

/// `build_curve_chain_from_edge`.
fn chain_from_edge(bm: &BMesh, e: EdgeId, visited: &mut FxHashSet<EdgeId>) -> Chain {
    let [v1, v2] = bm.verts_of_edge(e);
    let (forward, is_closed) = traverse_edge_loop(bm, v1, e, visited);
    let mut verts = if is_closed {
        vec![v1]
    } else {
        let (mut backward, _) = traverse_edge_loop(bm, v2, e, visited);
        backward.reverse();
        backward
    };
    verts.extend(forward);
    Chain { verts, is_closed }
}

/// `calc_curve_input_chains_from_bm`: the loops through tagged vertices; where a whole loop is tagged,
/// those across it.
fn input_chains(bm: &BMesh) -> Vec<Chain> {
    let mut chains = Vec::new();
    let mut visited: FxHashSet<EdgeId> = FxHashSet::default();
    for v_start in bm.verts.ids().filter(|&v| is_tagged(bm, v)) {
        for e_start in bm.edges_of_vert(v_start) {
            if is_hidden(bm, e_start) || visited.contains(&e_start) {
                continue;
            }
            let chain = chain_from_edge(bm, e_start, &mut visited);
            if chain.verts.len() < 3 {
                continue;
            }
            let count = chain.verts.iter().filter(|&&v| is_tagged(bm, v)).count();
            if count == chain.verts.len() {
                // `get_perpendicular_chains`.
                for e in chain.verts.iter().flat_map(|&v| bm.edges_of_vert(v)) {
                    if !is_hidden(bm, e) && !visited.contains(&e) {
                        chains.push(chain_from_edge(bm, e, &mut visited));
                    }
                }
            } else if count >= 1 {
                chains.push(chain);
            }
        }
    }
    chains
}

/// `find_longest_unselected_gap`: how many vertices there are between two tagged ones at most, and where
/// they start.
fn longest_gap(bm: &BMesh, verts: &[VertId]) -> (usize, usize) {
    let n = verts.len();
    let tagged: Vec<usize> = (0..n).filter(|&i| verts.get(i).is_some_and(|&v| is_tagged(bm, v))).collect();
    let mut best: Option<(usize, usize)> = None;
    for (&at, &next) in tagged.iter().zip(tagged.iter().cycle().skip(1)) {
        let gap = (next + 2 * n - at - 1) % n;
        if best.is_none_or(|b| gap > b.0) {
            best = Some((gap, (at + 1) % n));
        }
    }
    best.unwrap_or((n, 0))
}

/// `trim_chains_to_boundaries`: from the first tagged vertex to the last.
fn trim_chain(bm: &BMesh, chain: &mut Chain) {
    if chain.is_closed {
        let (gap, start) = longest_gap(bm, &chain.verts);
        if gap > 0 {
            let n = chain.verts.len();
            chain.verts.rotate_left((start + gap) % n);
        }
        chain.is_closed = false;
    }
    let first = chain.verts.iter().position(|&v| is_tagged(bm, v)).unwrap_or(0);
    let last = chain.verts.iter().rposition(|&v| is_tagged(bm, v)).unwrap_or(0);
    chain.verts.truncate(last + 1);
    chain.verts.drain(..first);
}

/// `execute_curve_chain`.
fn execute_chain(bm: &mut BMesh, op: &BMOperator, chain: &Chain) {
    let s = &op.slots_in;
    let total = chain.verts.len();
    let mut is_closed = chain.is_closed;
    let (mut n, mut start) = (total, 0);
    if is_closed {
        let (gap, gap_start) = longest_gap(bm, &chain.verts);
        let offset = total / 4;
        if gap > 2 * offset {
            // Most of it stays as it is.
            is_closed = false;
            start = (gap_start + gap + total - offset) % total;
            let end = (gap_start + total - 1 + offset) % total;
            n = (end + total - start) % total + 1;
        } else {
            start = chain.verts.iter().position(|&v| is_tagged(bm, v)).unwrap_or(0);
        }
    }
    let verts: Array<VertId> = chain.verts.iter().cycle().skip(start).take(n).copied().collect();
    let is_knot: Vec<bool> =
        (0..n).map(|i| is_tagged(bm, verts[i]) || (!is_closed && (i == 0 || i == n - 1))).collect();
    let knots: Vec<usize> = (0..n).filter(|&i| is_knot.get(i) == Some(&true)).collect();
    let points: Vec<usize> = (0..n).filter(|&i| is_knot.get(i) == Some(&false)).collect();
    if points.is_empty() {
        return;
    }

    // `calculate_curve_distances`.
    let cos: Array<Float3> = coords(bm, verts.as_slice()).into();
    let mut along: Array<f32> = std::iter::once(0.0).chain(accumulate_lengths(cos.as_slice(), is_closed)).collect();
    let length = along.last().copied().unwrap_or(0.0);
    if s.bool("regular") && length > EPSILON {
        let spacing = length / if is_closed { n } else { n - 1 } as f32;
        for i in 0..n {
            along[i] = i as f32 * spacing;
        }
    }
    let mut knot_distances: Vec<f32> = knots.iter().map(|&i| along[i]).collect();
    if is_closed {
        knot_distances.push(length);
    }
    let point_distances: Vec<f32> = points.iter().map(|&i| along[i]).collect();

    let knot_cos: Vec<Float3> = knots.iter().map(|&i| cos[i]).collect();
    let samples = sample_at_lengths(knot_distances.get(1..).unwrap_or(&[]), &point_distances);
    let new: Vec<Float3> = if s.int("interpolation") == INTERP_CUBIC {
        let splines = Splines::new(&knot_distances, &knot_cos, is_closed);
        samples.iter().zip(&point_distances).map(|(s, &at)| splines.at(segment_index(s.segment), at)).collect()
    } else {
        interpolate(&knot_cos, &samples)
    };
    let clamp = s.int("clamp_elevation");
    for (&i, new) in points.iter().zip(new) {
        let v = verts[i];
        let delta = sub_v3(new, cos[i]);
        if clamp != 0 && !bm.vert_is_wire(v) && len_squared_v3(delta) > EPSILON * EPSILON {
            let height = dot_v3(delta, bm.verts[v].no);
            if (clamp == CLAMP_RAISE && height < -EPSILON) || (clamp == CLAMP_LOWER && height > EPSILON) {
                continue;
            }
        }
        bm.verts[v].co = interp_v3(cos[i], lock_axes(op, new, cos[i]), s.float("factor"));
    }
}

pub(crate) fn bmo_curve_edge_loops_between_selected_exec(bm: &mut BMesh, op: &mut BMOperator) {
    // As in the original, vertices tagged before count too.
    bm.elems_hflag_enable(op.slots_in.elems("geom"), BM_VERT, BM_ELEM_TAG, false);
    let mut chains = input_chains(bm);
    if !op.slots_in.bool("extend_loop") {
        for chain in &mut chains {
            trim_chain(bm, chain);
        }
    }
    for chain in &chains {
        execute_chain(bm, op, chain);
    }
}
