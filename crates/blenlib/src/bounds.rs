// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/BLI_bounds.hh (v5.3.1).

//! The box around points.

use crate::math_vector::{minmax, zip2};
use rayon::prelude::*;

/// The grain size of `bounds::min_max`.
const GRAIN: usize = 1024;

/// `bounds::min_max`: the smallest and biggest value of each component; `None` without points.
#[must_use]
pub fn min_max<const N: usize>(values: &[[f32; N]]) -> Option<([f32; N], [f32; N])> {
    let first = *values.first()?;
    let of = |part: &[[f32; N]]| {
        let (mut min, mut max) = (first, first);
        part.iter().for_each(|&v| minmax(&mut min, &mut max, v));
        (min, max)
    };
    if values.len() <= GRAIN {
        return Some(of(values));
    }
    // Bigger parts than the original's grain: the work on one point is tiny.
    Some(values.par_chunks(16 * GRAIN).map(of).reduce(|| (first, first), merge))
}

/// `bounds::merge`.
#[must_use]
pub fn merge<const N: usize>(a: ([f32; N], [f32; N]), b: ([f32; N], [f32; N])) -> ([f32; N], [f32; N]) {
    let (mut min, mut max) = a;
    minmax(&mut min, &mut max, b.0);
    minmax(&mut min, &mut max, b.1);
    (min, max)
}

/// `bounds::intersect`: `None` when they don't overlap.
#[must_use]
pub fn intersect<const N: usize>(a: ([f32; N], [f32; N]), b: ([f32; N], [f32; N])) -> Option<([f32; N], [f32; N])> {
    let min = zip2(a.0, b.0, crate::math_base::std_max);
    let max = zip2(a.1, b.1, crate::math_base::std_min);
    min.iter().zip(&max).all(|(a, b)| a <= b).then_some((min, max))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_points_on_many_threads() {
        let at = |i: usize| [(i as f32 * 0.7).sin(), i as f32, -(i as f32)];
        for n in [1, 5, 1024, 100_000] {
            let points: Vec<[f32; 3]> = (0..n).map(at).collect();
            let (min, max) = min_max(&points).unwrap();
            assert_eq!((min[1], max[1], min[2], max[2]), (0.0, (n - 1) as f32, -((n - 1) as f32), 0.0));
            assert_eq!(min[0], points.iter().map(|p| p[0]).fold(f32::MAX, f32::min));
        }
        assert!(min_max::<3>(&[]).is_none());
        assert!(intersect(([0.0], [1.0]), ([2.0], [3.0])).is_none());
        assert_eq!(intersect(([0.0], [2.0]), ([1.0], [3.0])), Some(([1.0], [2.0])));
        assert_eq!(merge(([0.0], [2.0]), ([1.0], [3.0])), ([0.0], [3.0]));
    }
}
