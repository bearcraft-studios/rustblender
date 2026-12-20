// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/length_parameterize.cc and BLI_length_parameterize.hh
// (v5.3.1).

//! Places along a line of points by how far along they are: for spreading points out evenly.

use crate::math_base::{std_max, std_min};
use crate::math_vector_types::{distance, interpolate as mix};
use crate::threading::parallel_map;

/// `segments_num`.
#[must_use]
pub fn segments_num(points_num: usize, cyclic: bool) -> usize {
    if cyclic { points_num } else { points_num.saturating_sub(1) }
}

/// `accumulate_lengths`: how far along the end of each segment is.
#[must_use]
pub fn accumulate_lengths<const N: usize>(values: &[[f32; N]], cyclic: bool) -> Vec<f32> {
    let mut length = 0.0;
    let mut along = |a: &[f32; N], b: &[f32; N]| {
        length += distance(*a, *b);
        length
    };
    let mut lengths: Vec<f32> = values.windows(2).filter_map(|w| Some(along(w.first()?, w.last()?))).collect();
    if let ([first, .., last], true) = (values, cyclic) {
        lengths.push(along(last, first));
    }
    lengths
}

/// A place on a line of points: the segment, and how far along it (0 to 1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sample {
    pub segment: i32,
    pub factor: f32,
}

/// `SampleSegmentHint`: the segment found last, which is likely the next one too.
#[derive(Clone, Copy, Debug)]
pub struct SampleSegmentHint {
    segment: i32,
    start: f32,
    length_inv: f32,
}

/// `sample_at_length`: the place `sample_length` along.
#[must_use]
pub fn sample_at_length(lengths: &[f32], sample_length: f32, hint: &mut Option<SampleSegmentHint>) -> Sample {
    if let Some(h) = hint {
        let factor = (sample_length - h.start) * h.length_inv;
        if (0.0..1.0).contains(&factor) {
            return Sample { segment: h.segment, factor };
        }
    }
    let Some(&total_length) = lengths.last() else { return Sample::default() };
    if sample_length >= total_length {
        return Sample { segment: lengths.len() as i32 - 1, factor: 1.0 };
    }
    let i = lengths.partition_point(|&end| end <= sample_length);
    let start = i.checked_sub(1).and_then(|i| lengths.get(i)).copied().unwrap_or(0.0);
    let length = lengths.get(i).copied().unwrap_or(start) - start;
    let length_inv = if length == 0.0 { 0.0 } else { 1.0 / length };
    let segment = i as i32;
    *hint = Some(SampleSegmentHint { segment, start, length_inv });
    Sample { segment, factor: (sample_length - start) * length_inv }
}

/// The places at the lengths `at` gives, in parts of 512 for the threads.
fn sample(lengths: &[f32], count: usize, at: impl Fn(usize) -> f32 + Sync + Send) -> Vec<Sample> {
    const GRAIN: usize = 512;
    let part = |p: usize| {
        let mut hint = None;
        let range = p * GRAIN..((p + 1) * GRAIN).min(count);
        range.map(|i| sample_at_length(lengths, at(i), &mut hint)).collect::<Vec<_>>()
    };
    parallel_map(count.div_ceil(GRAIN), 1, part).concat()
}

/// `sample_uniform`: `count` places evenly from the start on; the last one is at the end with
/// `include_last_point`, else one step before it.
#[must_use]
pub fn sample_uniform(lengths: &[f32], include_last_point: bool, count: usize) -> Vec<Sample> {
    if count == 1 {
        return vec![Sample::default()];
    }
    let total_length = lengths.last().copied().unwrap_or(0.0);
    let step = total_length / count.saturating_sub(usize::from(include_last_point)) as f32;
    sample(lengths, count, |i| std_min(total_length, i as f32 * step))
}

/// `sample_uniform_reverse`: the same from the end back.
#[must_use]
pub fn sample_uniform_reverse(lengths: &[f32], include_first_point: bool, count: usize) -> Vec<Sample> {
    if count == 1 {
        return vec![Sample { segment: lengths.len() as i32 - 1, factor: 1.0 }];
    }
    let total_length = lengths.last().copied().unwrap_or(0.0);
    let step = total_length / count.saturating_sub(usize::from(include_first_point)) as f32;
    sample(lengths, count, |i| std_max(0.0, total_length - i as f32 * step))
}

/// `sample_at_lengths`.
#[must_use]
pub fn sample_at_lengths(lengths: &[f32], sample_lengths: &[f32]) -> Vec<Sample> {
    sample(lengths, sample_lengths.len(), |i| sample_lengths.get(i).copied().unwrap_or(0.0))
}

/// `interpolate`: the points' values at the places; the segment after the last point leads back to the
/// first.
#[must_use]
pub fn interpolate<const N: usize>(src: &[[f32; N]], samples: &[Sample]) -> Vec<[f32; N]> {
    let at = |s: &Sample| {
        let i = usize::try_from(s.segment).ok()?;
        Some(mix(*src.get(i)?, *src.get(i + 1).or_else(|| src.first())?, s.factor))
    };
    samples.iter().map(|s| at(s).unwrap_or([0.0; N])).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SQUARE: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

    #[test]
    fn points_are_spread_evenly() {
        let open = accumulate_lengths(&SQUARE, false);
        assert_eq!(open, [1.0, 2.0, 3.0]);
        assert_eq!(accumulate_lengths(&SQUARE, true), [1.0, 2.0, 3.0, 4.0]);
        assert_eq!((segments_num(4, false), segments_num(4, true), segments_num(0, false)), (3, 4, 0));
        assert!(accumulate_lengths::<2>(&[], true).is_empty());
        assert!(accumulate_lengths(&SQUARE[..1], true).is_empty());

        let at = interpolate(&SQUARE, &sample_uniform(&open, true, 7));
        let want = [[0.0, 0.0], [0.5, 0.0], [1.0, 0.0], [1.0, 0.5], [1.0, 1.0], [0.5, 1.0], [0.0, 1.0]];
        assert_eq!(at, want);
        let mut back = interpolate(&SQUARE, &sample_uniform_reverse(&open, true, 7));
        back.reverse();
        assert_eq!(back, want);
        // Around, without the first point again.
        let closed = accumulate_lengths(&SQUARE, true);
        let at = interpolate(&SQUARE, &sample_uniform(&closed, false, 8));
        assert_eq!((at.len(), at[7]), (8, [0.0, 0.5]));
        assert_eq!(sample_uniform(&open, true, 1), [Sample::default()]);
        assert_eq!(sample_uniform_reverse(&open, true, 1), [Sample { segment: 2, factor: 1.0 }]);
    }

    /// Segments without a length don't get in the way, nor does the number of places.
    #[test]
    fn doubled_points_and_many_places() {
        let points = [[0.0], [0.0], [1.0], [1.0], [1.0], [3.0]];
        let lengths = accumulate_lengths(&points, false);
        let at = interpolate(&points, &sample_uniform(&lengths, true, 3001));
        for (i, [x]) in at.iter().enumerate() {
            assert!((x - i as f32 * 0.001).abs() < 1e-5, "{i} {x}");
        }
        let some = sample_at_lengths(&lengths, &[0.0, 1.0, 3.0, 9.0]);
        assert_eq!(interpolate(&points, &some), [[0.0], [1.0], [3.0], [3.0]]);
        assert_eq!(sample_at_lengths(&[0.0], &[0.0]), [Sample { segment: 0, factor: 1.0 }]);
    }
}
