// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/curve_catmull_rom.cc (v5.3.1).

//! Catmull-Rom curves: smooth ones through all their points.

use crate::attribute_math::Kind;
use crate::curve_poly::segments_num;
use std::ops::Range;

/// `calculate_evaluated_num`.
#[must_use]
pub fn calculate_evaluated_num(points_num: usize, cyclic: bool, resolution: i32) -> usize {
    let eval_num = points_per_segment(resolution) * segments_num(points_num, cyclic);
    if cyclic { eval_num.max(1) } else { eval_num + 1 }
}

fn points_per_segment(resolution: i32) -> usize {
    usize::try_from(resolution).unwrap_or(1).max(1)
}

/// `calculate_basis`: twice how much each of the four points around has at a place between the middle two.
#[must_use]
pub fn calculate_basis(parameter: f32) -> [f32; 4] {
    let t = parameter;
    let s = 1.0 - parameter;
    [-t * s * s, 2.0 + t * t * (3.0 * t - 5.0), 2.0 + s * s * (3.0 * s - 5.0), -s * t * t]
}

/// `interpolate`.
#[must_use]
pub fn interpolate<K: Kind>(points: [K::Value; 4], parameter: f32) -> K::Value {
    K::half_mix4(calculate_basis(parameter), points)
}

/// `interpolate_to_evaluated`: values of points at the evaluated ones, where `segment` gives those of each
/// piece.
fn interpolate_segments<K: Kind>(
    src: &[K::Value],
    cyclic: bool,
    segment: impl Fn(usize) -> Range<usize>,
    dst: &mut [K::Value],
) {
    let n = src.len();
    let at = |i: usize| src.get(i).copied().unwrap_or(K::DEFAULT);
    for i in 0..segments_num(n, cyclic) {
        // The ends of a curve that isn't cyclic count twice, as does each of only two points.
        let round = cyclic && n > 2;
        let before = if i > 0 && n > 2 {
            i - 1
        } else if round {
            n - 1
        } else {
            i
        };
        let next = (i + 1) % n;
        let after = if next + 1 < n && n > 2 {
            next + 1
        } else if round {
            0
        } else {
            next
        };
        let points = [at(before), at(i), at(next), at(after)];
        let Some(dst) = dst.get_mut(segment(i)) else { continue };
        let step = 1.0 / dst.len() as f32;
        for (k, out) in dst.iter_mut().enumerate() {
            *out = if k == 0 { at(i) } else { interpolate::<K>(points, k as f32 * step) };
        }
    }
    if (!cyclic || n == 1)
        && let (Some(out), Some(&last)) = (dst.last_mut(), src.last())
    {
        *out = last;
    }
}

/// `interpolate_to_evaluated` for an even number of points in each piece.
pub fn interpolate_to_evaluated<K: Kind>(src: &[K::Value], cyclic: bool, resolution: i32, dst: &mut [K::Value]) {
    let size = points_per_segment(resolution);
    interpolate_segments::<K>(src, cyclic, |i| i * size..(i + 1) * size, dst);
}

/// `interpolate_to_evaluated` for pieces that end where `offsets` says.
pub fn interpolate_to_evaluated_offsets<K: Kind>(
    src: &[K::Value],
    cyclic: bool,
    offsets: &[i32],
    dst: &mut [K::Value],
) {
    let at = |i: usize| offsets.get(i).and_then(|&o| usize::try_from(o).ok()).unwrap_or(0);
    interpolate_segments::<K>(src, cyclic, |i| at(i)..at(i + 1), dst);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attribute_math::{Float, Int32};

    #[test]
    fn curves_go_through_their_points() {
        for (points, cyclic, want) in [(1, false, 1), (1, true, 1), (2, false, 5), (2, true, 8), (4, false, 13)] {
            assert_eq!(calculate_evaluated_num(points, cyclic, 4), want);
            let src: Vec<f32> = (0..points).map(|i| (i * i) as f32 - 1.0).collect();
            let mut dst = vec![9.0; want];
            interpolate_to_evaluated::<Float>(&src, cyclic, 4, &mut dst);
            for (i, &v) in src.iter().enumerate() {
                assert_eq!(dst[i * 4], v);
            }
        }
        // Between points in line it stays on the line, and whole numbers stay whole.
        let mut dst = [0; 9];
        interpolate_to_evaluated::<Int32>(&[0, 4, 8, 12, 16], false, 2, &mut dst);
        assert_eq!(dst, [0, 2, 4, 6, 8, 10, 12, 14, 16]);
    }
}
