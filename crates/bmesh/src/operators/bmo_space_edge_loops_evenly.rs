// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_space_edge_loops_evenly.cc (v5.3.1).

//! Moving the vertices of loops of edges the same distance apart.

use crate::bmesh_class::BMesh;
use crate::bmesh_operators::BMOperator;
use crate::math_extra::Float3;
use crate::operators::edge_loop_splines::{Splines, coords, input_chains, lock_axes, segment_index};
use blenlib::length_parameterize::{accumulate_lengths, interpolate, sample_uniform};
use blenlib::math_vector::{interp_v3, len_squared_v3v3};

/// `SPACE_EDGE_LOOPS_EVENLY_INTERP_LINEAR`.
const INTERP_LINEAR: i32 = 1;

pub(crate) fn bmo_space_edge_loops_evenly_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let factor = op.slots_in.float("factor");
    let interpolation = op.slots_in.int("interpolation");
    let mut chains = input_chains(bm, op);
    // Not where all vertices are in one place.
    chains.retain(|c| {
        coords(bm, &c.verts).windows(2).any(|w| matches!(w, &[a, b] if len_squared_v3v3(a, b) > 1e-6 * 1e-6))
    });
    for chain in chains {
        let cos = coords(bm, &chain.verts);
        let lengths = accumulate_lengths(&cos, chain.is_closed);
        let samples = sample_uniform(&lengths, !chain.is_closed, cos.len());
        let new: Vec<Float3> = if interpolation == INTERP_LINEAR {
            interpolate(&cos, &samples)
        } else {
            let distances: Vec<f32> = std::iter::once(0.0).chain(lengths).collect();
            let splines = Splines::new(&distances, &cos, chain.is_closed);
            let at = |i: usize| distances.get(i).copied().unwrap_or(0.0);
            samples
                .iter()
                .map(|s| {
                    let i = segment_index(s.segment);
                    let target = at(i) * (1.0 - s.factor) + at(i + 1) * s.factor;
                    // `calc_spline_segment`: the last point that isn't beyond it.
                    let after = distances.partition_point(|&d| d <= target);
                    splines.at(after.saturating_sub(1).min(distances.len().saturating_sub(2)), target)
                })
                .collect()
        };
        let last = chain.verts.len() - 1;
        for (i, ((&v, old), new)) in chain.verts.iter().zip(cos).zip(new).enumerate() {
            // The ends stay.
            if chain.is_closed || (i != 0 && i != last) {
                bm.verts[v].co = interp_v3(old, lock_axes(op, new, old), factor);
            }
        }
    }
}
