// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_relax_edge_loops.cc (v5.3.1).

//! Smoothing loops of edges along themselves.

use crate::array::Array;
use crate::bmesh_class::{BMesh, VertId};
use crate::bmesh_operators::BMOperator;
use crate::math_extra::Float3;
use crate::operators::edge_loop_splines::{Splines, coords, input_chains, segment_index};
use blenlib::length_parameterize::{accumulate_lengths, interpolate, sample_at_lengths};

/// `RELAX_EDGE_LOOPS_INTERP_LINEAR`.
const INTERP_LINEAR: i32 = 1;

/// `RelaxPhase`: the vertices a curve goes through, and those between that move towards it.
#[derive(Clone, Debug, Default)]
struct Phase {
    knots: Array<usize>,
    points: Array<usize>,
}

/// `build_relax_phases`: every other vertex, then the rest.
fn build_phases(n: usize, is_closed: bool) -> Vec<Phase> {
    if !is_closed {
        return (0..2)
            .map(|phase| Phase {
                knots: (0..n).filter(|i| i % 2 == phase).collect(),
                // The ends stay.
                points: (1..n - 1).filter(|i| i % 2 != phase).collect(),
            })
            .collect();
    }
    let mut phases = Vec::new();
    let mut indices: Vec<usize> = (0..n).collect();
    for j in 0..2 {
        let extend = if n % 2 == 1 { j == 1 } else { j == 0 };
        let is_late = !extend && j == 1;
        if extend && let (Some(&first), Some(&last)) = (indices.first(), indices.last()) {
            indices.insert(0, last);
            indices.push(first);
        }
        let mut phase = Phase {
            knots: indices.iter().copied().skip(usize::from(is_late)).step_by(2).collect(),
            points: Array::default(),
        };
        for &i in indices.iter().skip(if is_late { 2 } else { 1 }).step_by(2) {
            if phase.points.first() != Some(&i) {
                phase.points.push(i);
            }
        }
        // Back to the first.
        if phase.knots.first() != phase.knots.last() {
            let first = phase.knots[0];
            phase.knots.push(first);
        }
        if !phase.points.is_empty() {
            phases.push(phase);
        }
    }
    phases
}

/// `calculate_phase_distances`: how far along the knots and the points between are.
fn phase_distances(verts: &[Float3], phase: &Phase, regular: bool) -> (Array<f32>, Array<f32>) {
    let total = phase.knots.len() + phase.points.len();
    let is_knot = |i: usize| i.is_multiple_of(2) || i == total - 1;
    let last = phase.knots.last().copied().unwrap_or(0);
    let positions: Vec<Float3> = (0..total)
        .map(|i| {
            let v = if i.is_multiple_of(2) {
                phase.knots[i / 2]
            } else if is_knot(i) {
                last
            } else {
                phase.points[i / 2]
            };
            verts.get(v).copied().unwrap_or_default()
        })
        .collect();
    let lengths: Vec<f32> = std::iter::once(0.0).chain(accumulate_lengths(&positions, false)).collect();
    let (mut knots, mut points) = (Array::default(), Array::default());
    for (i, &length) in lengths.iter().enumerate() {
        if is_knot(i) {
            knots.push(length);
        } else {
            points.push(length);
        }
    }
    if regular {
        points = (0..phase.points.len()).map(|p| (knots[p] + knots[p + 1]) / 2.0).collect();
    }
    (knots, points)
}

/// `execute_relax_phase`.
fn execute_phase(bm: &mut BMesh, verts: &[VertId], phase: &Phase, is_closed: bool, interpolation: i32, regular: bool) {
    if phase.points.is_empty() {
        return;
    }
    let cos = coords(bm, verts);
    let (knots, points) = phase_distances(&cos, phase, regular);
    let samples = sample_at_lengths(knots.as_slice().get(1..).unwrap_or(&[]), points.as_slice());
    let knot_cos: Vec<Float3> = phase.knots.iter().map(|&i| cos.get(i).copied().unwrap_or_default()).collect();
    let sampled = if interpolation == INTERP_LINEAR {
        interpolate(&knot_cos, &samples)
    } else {
        let n = if is_closed { knot_cos.len() - 1 } else { knot_cos.len() };
        let splines = Splines::new(knots.as_slice(), knot_cos.get(..n).unwrap_or(&[]), is_closed);
        samples.iter().zip(points.iter()).map(|(s, &at)| splines.at(segment_index(s.segment), at)).collect()
    };
    for (&i, to) in phase.points.iter().zip(sampled) {
        if let (Some(&v), Some(co)) = (verts.get(i), cos.get(i)) {
            bm.verts[v].co = [0, 1, 2].map(|a| match (co.get(a), to.get(a)) {
                (Some(a), Some(b)) => (a + b) / 2.0,
                _ => 0.0,
            });
        }
    }
}

pub(crate) fn bmo_relax_edge_loops_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let interpolation = op.slots_in.int("interpolation");
    let even_spacing = op.slots_in.bool("even_spacing");
    let mut chains = input_chains(bm, op);
    chains.retain(|c| c.len() >= 3);
    let phases: Vec<Vec<Phase>> = chains.iter().map(|c| build_phases(c.len(), c.is_closed)).collect();
    for _ in 0..op.slots_in.int("iterations") {
        for (chain, phases) in chains.iter().zip(&phases) {
            for phase in phases {
                execute_phase(bm, &chain.verts, phase, chain.is_closed, interpolation, even_spacing);
            }
        }
    }
}
