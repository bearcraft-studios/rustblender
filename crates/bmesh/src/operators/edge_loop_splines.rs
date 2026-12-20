// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_relax_edge_loops.cc, bmo_space_edge_loops_evenly.cc and
// bmo_curve_edge_loops_between_selected.cc (v5.3.1), which each have these functions.

//! Smooth curves through the vertices of a loop of edges.

use crate::array::Array;
use crate::bmesh_class::{BM_EDGE, BM_ELEM_TAG, BMesh, VertId};
use crate::bmesh_edgeloop::EdgeLoop;
use crate::bmesh_operators::BMOperator;
use crate::math_extra::Float3;
use blenlib::math_solvers::{tridiagonal_solve, tridiagonal_solve_cyclic};

/// For lengths that are zero.
pub(crate) const EPSILON: f32 = 1e-8;

/// `SplineCoeffs`: a piece of a curve, by how far it is along from `x`.
#[derive(Clone, Copy, Debug, Default)]
struct SplineCoeffs {
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    x: f32,
}

/// A curve through some points, one polynomial for each coordinate of each piece.
pub(crate) struct Splines([Array<SplineCoeffs>; 3]);

impl Splines {
    /// Through `points`, which are `distances` along; the last distance of a closed curve is back at the
    /// first point.
    pub fn new(distances: &[f32], points: &[Float3], is_closed: bool) -> Self {
        Self([0, 1, 2].map(|axis| {
            let coords = points.iter().map(|p| p.get(axis).copied().unwrap_or(0.0)).collect();
            splines_axis(&distances.to_vec().into(), &coords, is_closed)
        }))
    }

    /// The place `distance` along, which is on piece `segment`.
    pub fn at(&self, segment: usize, distance: f32) -> Float3 {
        let Self([x, y, z]) = self;
        let dt = distance - x[segment].x;
        [x, y, z].map(|axis| {
            let s = axis[segment];
            s.a + dt * (s.b + dt * (s.c + dt * s.d))
        })
    }
}

/// `calculate_splines_axis`: a cubic spline whose slope and bend go on at every point.
fn splines_axis(distances: &Array<f32>, coords: &Array<f32>, is_closed: bool) -> Array<SplineCoeffs> {
    let n = coords.len();
    if n < 2 {
        return Array::default();
    }
    let segments = if is_closed { n } else { n - 1 };
    let h: Array<f32> = (0..segments)
        .map(|i| {
            let length = distances[i + 1] - distances[i];
            if length > 0.0 { length } else { EPSILON }
        })
        .collect();
    // One equation for each point inside the curve.
    let row = |prev: usize, i: usize, next: usize, h_prev: f32, h_next: f32| {
        let slope = (coords[next] - coords[i]) / h_next - (coords[i] - coords[prev]) / h_prev;
        (h_prev, 2.0 * (h_prev + h_next), h_next, 3.0 * slope)
    };
    let rows: Vec<(f32, f32, f32, f32)> = if is_closed {
        (0..n)
            .map(|i| {
                let prev = (i + n - 1) % n;
                row(prev, i, (i + 1) % n, h[prev], h[i])
            })
            .collect()
    } else {
        (1..n - 1).map(|i| row(i - 1, i, i + 1, h[i - 1], h[i])).collect()
    };
    let column = |f: fn(&(f32, f32, f32, f32)) -> f32| rows.iter().map(f).collect::<Vec<f32>>();
    let (lower, diag, upper, rhs) = (column(|r| r.0), column(|r| r.1), column(|r| r.2), column(|r| r.3));
    let mut c: Array<f32> = Array::new(n);
    if is_closed {
        if let Some(solved) = tridiagonal_solve_cyclic(&lower, &diag, &upper, &rhs) {
            c = solved.into();
        }
    } else if let Some(solved) = tridiagonal_solve(&lower, &diag, &upper, &rhs) {
        for (i, value) in solved.into_iter().enumerate() {
            c[i + 1] = value;
        }
    }
    (0..segments)
        .map(|i| {
            let next = if is_closed { (i + 1) % n } else { i + 1 };
            SplineCoeffs {
                a: coords[i],
                b: (coords[next] - coords[i]) / h[i] - h[i] * (c[next] + 2.0 * c[i]) / 3.0,
                c: c[i],
                d: (c[next] - c[i]) / (3.0 * h[i]),
                x: distances[i],
            }
        })
        .collect()
}

/// The chains of edges an operator is given; they end where others meet them.
pub(crate) fn input_chains(bm: &mut BMesh, op: &BMOperator) -> Vec<EdgeLoop> {
    bm.elem_hflag_disable_all(BM_EDGE, BM_ELEM_TAG, false);
    bm.elems_hflag_enable(op.slots_in.elems("geom"), BM_EDGE, BM_ELEM_TAG, false);
    bm.edgeloops_find(|bm, e| bm.edges[e].test(BM_ELEM_TAG), true)
}

pub(crate) fn coords(bm: &BMesh, verts: &[VertId]) -> Vec<Float3> {
    verts.iter().map(|&v| bm.verts[v].co).collect()
}

/// The axes a setting keeps as they are.
pub(crate) fn lock_axes(op: &BMOperator, co: Float3, old: Float3) -> Float3 {
    let [x, y, z] = ["lock_x", "lock_y", "lock_z"].map(|n| op.slots_in.bool(n));
    [if x { old[0] } else { co[0] }, if y { old[1] } else { co[1] }, if z { old[2] } else { co[2] }]
}

/// A segment of `length_parameterize` as an index.
pub(crate) fn segment_index(segment: i32) -> usize {
    usize::try_from(segment).unwrap_or(0)
}
