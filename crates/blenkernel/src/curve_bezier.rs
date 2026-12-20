// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/curve_bezier.cc (v5.3.1).

//! Bezier curves: points with a handle on each side.

use crate::attribute_math::Kind;
use crate::curve_poly::segments_num;
use blenlib::Float3;
use blenlib::math_vector::{add_v3, sub_v3};
use blenlib::math_vector_types::{distance, dot, interpolate, length, normalize};
use std::ops::Range;

/// `HandleType`, with the numbers files have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleType {
    /// Stays where it is put.
    Free = 0,
    /// Follows from the points beside it.
    Auto = 1,
    /// Points at the next point, which makes the piece between two of them straight.
    Vector = 2,
    /// In line with the other handle.
    Align = 3,
}

impl HandleType {
    #[must_use]
    pub fn from_dna(v: i8) -> Self {
        match v {
            1 => Self::Auto,
            2 => Self::Vector,
            3 => Self::Align,
            _ => Self::Free,
        }
    }
}

fn handle_is_vector(types: &[i8], i: usize) -> bool {
    types.get(i).is_some_and(|&t| HandleType::from_dna(t) == HandleType::Vector)
}

/// `calculate_evaluated_offsets`: where each piece starts among the evaluated points, and how many there
/// are. A straight piece only has its first one.
#[must_use]
pub fn calculate_evaluated_offsets(types_left: &[i8], types_right: &[i8], cyclic: bool, resolution: i32) -> Vec<i32> {
    let size = types_left.len();
    let mut offsets = Vec::with_capacity(size + 1);
    offsets.push(0);
    if size == 1 {
        offsets.push(1);
        return offsets;
    }
    let mut offset = 0;
    for i in 0..size {
        let next = (i + 1) % size;
        let is_segment = next > 0 || cyclic;
        let straight = handle_is_vector(types_right, i) && handle_is_vector(types_left, next);
        offset += if straight || !is_segment { 1 } else { resolution.max(1) };
        offsets.push(offset);
    }
    offsets
}

/// `Insertion`: what a point put into a piece is, and what it makes of the handles beside it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Insertion {
    pub handle_prev: Float3,
    pub left_handle: Float3,
    pub position: Float3,
    pub right_handle: Float3,
    pub handle_next: Float3,
}

/// `insert`: splits a piece at `parameter` without changing its shape.
#[must_use]
pub fn insert(
    point_prev: Float3,
    handle_prev: Float3,
    handle_next: Float3,
    point_next: Float3,
    parameter: f32,
) -> Insertion {
    let between = |a, b| interpolate(a, b, parameter);
    let center = between(handle_prev, handle_next);
    let (handle_prev, handle_next) = (between(point_prev, handle_prev), between(handle_next, point_next));
    let (left_handle, right_handle) = (between(handle_prev, center), between(center, handle_next));
    Insertion { handle_prev, left_handle, position: between(left_handle, right_handle), right_handle, handle_next }
}

fn scaled(v: Float3, by: f32) -> Float3 {
    v.map(|x| x * by)
}

/// `calculate_vector_handle`.
#[must_use]
pub fn calculate_vector_handle(point: Float3, next_point: Float3) -> Float3 {
    interpolate(point, next_point, 1.0 / 3.0)
}

/// `calculate_aligned_handle`: as long as it was, opposite the other one.
#[must_use]
pub fn calculate_aligned_handle(position: Float3, other_handle: Float3, aligned_handle: Float3) -> Float3 {
    let len = distance(aligned_handle, position);
    let dir = normalize(sub_v3(other_handle, position));
    if dir == [0.0; 3] { aligned_handle } else { sub_v3(position, scaled(dir, len)) }
}

/// `calculate_align_both_handles`: both turned to the mean of their directions.
#[must_use]
pub fn calculate_align_both_handles(position: Float3, left: Float3, right: Float3) -> (Float3, Float3) {
    let (left_dir, right_dir) = (sub_v3(left, position), sub_v3(right, position));
    let (left_length, right_length) = (length(left_dir), length(right_dir));
    match (left_length == 0.0, right_length == 0.0) {
        (true, true) => return (left, right),
        (true, false) => return (sub_v3(position, right_dir), right),
        (false, true) => return (left, sub_v3(position, left_dir)),
        (false, false) => {}
    }
    let align_dir = add_v3(normalize(left_dir), normalize(right_dir));
    let align_length = length(align_dir);
    if align_length <= 0.0001 * (left_length + right_length) {
        // They are in line.
        return (left, right);
    }
    let align_dir = align_dir.map(|x| x / align_length);
    let aligned = |dir: Float3, len: f32| {
        let across = sub_v3(dir, scaled(align_dir, dot(dir, align_dir)));
        add_v3(position, normalize(across).map(|x| len * x))
    };
    (aligned(left_dir, left_length), aligned(right_dir, right_length))
}

/// `calculate_point_handles`: where the handles of a point go that aren't free.
fn calculate_point_handles(
    types: [HandleType; 2],
    position: Float3,
    prev_position: Float3,
    next_position: Float3,
    [left, right]: [&mut Float3; 2],
) {
    let [type_left, type_right] = types;
    if types.contains(&HandleType::Auto) {
        let prev_diff = sub_v3(position, prev_position);
        let next_diff = sub_v3(next_position, position);
        let or_one = |len: f32| if len == 0.0 { 1.0 } else { len };
        let (prev_len, next_len) = (or_one(length(prev_diff)), or_one(length(next_diff)));
        let dir = add_v3(next_diff.map(|x| x / next_len), prev_diff.map(|x| x / prev_len));
        // Nearly a circle, for points as far apart as these.
        let len = length(dir) * 2.5614;
        if len != 0.0 {
            if type_left == HandleType::Auto {
                *left = add_v3(position, scaled(dir, -(prev_len.min(next_len * 5.0) / len)));
            }
            if type_right == HandleType::Auto {
                *right = add_v3(position, scaled(dir, next_len.min(prev_len * 5.0) / len));
            }
        }
    }
    if type_left == HandleType::Vector {
        *left = calculate_vector_handle(position, prev_position);
    }
    if type_right == HandleType::Vector {
        *right = calculate_vector_handle(position, next_position);
    }
    match types.map(|t| t == HandleType::Align) {
        [true, false] => *left = calculate_aligned_handle(position, *right, *left),
        [false, true] => *right = calculate_aligned_handle(position, *left, *right),
        _ => {}
    }
}

/// `calculate_auto_handles`.
pub fn calculate_auto_handles(
    cyclic: bool,
    types: [&[i8]; 2],
    positions: &[Float3],
    positions_left: &mut [Float3],
    positions_right: &mut [Float3],
) {
    let n = positions.len();
    if n < 2 {
        return;
    }
    let at = |i: usize| positions.get(i).copied().unwrap_or_default();
    // Ends go on as they would if the curve went straight on.
    let mirrored = |end: Float3, beside: Float3| sub_v3(end.map(|x| 2.0 * x), beside);
    for (i, (left, right)) in positions_left.iter_mut().zip(positions_right).enumerate() {
        let position = at(i);
        let prev = match i.checked_sub(1) {
            Some(prev) => at(prev),
            None if cyclic => at(n - 1),
            None => mirrored(position, at(1)),
        };
        let next = match i + 1 {
            next if next < n => at(next),
            _ if cyclic => at(0),
            _ => mirrored(position, at(n - 2)),
        };
        let types = types.map(|t| HandleType::from_dna(t.get(i).copied().unwrap_or(0)));
        calculate_point_handles(types, position, prev, next, [left, right]);
    }
}

/// `evaluate_segment`: points at even steps of the piece between points 0 and 3, without the last one.
pub fn evaluate_segment<const N: usize>(points: [[f32; N]; 4], result: &mut [[f32; N]]) {
    let [p0, p1, p2, p3] = points;
    let inv_len = 1.0 / result.len() as f32;
    let inv_len_squared = inv_len * inv_len;
    let inv_len_cubed = inv_len_squared * inv_len;
    for (axis, (((p0, p1), p2), p3)) in p0.into_iter().zip(p1).zip(p2).zip(p3).enumerate() {
        let rt1 = 3.0 * (p1 - p0) * inv_len;
        let rt2 = 3.0 * (p0 - 2.0 * p1 + p2) * inv_len_squared;
        let rt3 = (p3 - p0 + 3.0 * (p1 - p2)) * inv_len_cubed;
        let mut q0 = p0;
        let mut q1 = rt1 + rt2 + rt3;
        let mut q2 = 2.0 * rt2 + 6.0 * rt3;
        let q3 = 6.0 * rt3;
        for out in result.iter_mut().filter_map(|r| r.get_mut(axis)) {
            *out = q0;
            q0 += q1;
            q1 += q2;
            q2 += q3;
        }
    }
}

fn segment(offsets: &[i32], i: usize) -> Range<usize> {
    let at = |i: usize| offsets.get(i).and_then(|&o| usize::try_from(o).ok()).unwrap_or(0);
    at(i)..at(i + 1)
}

/// `calculate_evaluated_positions`; `offsets` are those of [`calculate_evaluated_offsets`].
pub fn calculate_evaluated_positions(
    positions: &[Float3],
    handles_left: &[Float3],
    handles_right: &[Float3],
    offsets: &[i32],
    evaluated: &mut [Float3],
) {
    let n = positions.len();
    let at = |from: &[Float3], i: usize| from.get(i).copied().unwrap_or_default();
    for (i, &position) in positions.iter().enumerate() {
        let next = (i + 1) % n;
        match evaluated.get_mut(segment(offsets, i)) {
            Some([one]) if i > 0 || n == 1 => *one = position,
            Some(dst) => {
                let points = [position, at(handles_right, i), at(handles_left, next), at(positions, next)];
                evaluate_segment(points, dst);
            }
            None => {}
        }
    }
}

/// `interpolate_to_evaluated`: other values go evenly from point to point.
pub fn interpolate_to_evaluated<K: Kind>(src: &[K::Value], offsets: &[i32], dst: &mut [K::Value]) {
    let nexts = src.iter().skip(1).chain(src.first());
    for (i, (&a, &b)) in src.iter().zip(nexts).enumerate() {
        let Some(dst) = dst.get_mut(segment(offsets, i)) else { continue };
        let step = 1.0 / dst.len() as f32;
        for (k, out) in dst.iter_mut().enumerate() {
            *out = if k == 0 { a } else { K::mix2(k as f32 * step, a, b) };
        }
    }
}

/// `has_vector_handles`: whether some pieces have fewer points than others.
#[must_use]
pub fn has_vector_handles(points_num: usize, evaluated_size: usize, cyclic: bool, resolution: i32) -> bool {
    let even = segments_num(points_num, cyclic) as i64 * i64::from(resolution);
    evaluated_size as i64 - i64::from(!cyclic) != even
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn straight_pieces_have_one_point() {
        let (vector, free) = (2, 0);
        let left = [free, vector, free];
        let right = [vector, free, free];
        assert_eq!(calculate_evaluated_offsets(&left, &right, false, 4), [0, 1, 5, 6]);
        assert_eq!(calculate_evaluated_offsets(&left, &right, true, 4), [0, 1, 5, 9]);
        assert_eq!(calculate_evaluated_offsets(&[vector], &[vector], true, 4), [0, 1]);
        assert!(has_vector_handles(3, 6, false, 4) && !has_vector_handles(3, 9, false, 4));
    }

    #[test]
    fn a_point_put_in_keeps_the_shape() {
        let [a, b, c, d] = [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [2.0, 1.0, 1.0], [2.0, 0.0, 0.0]];
        let new = insert(a, b, c, d, 0.5);
        let mut whole = [[0.0; 3]; 8];
        evaluate_segment([a, b, c, d], &mut whole);
        let mut half = [[0.0; 3]; 4];
        evaluate_segment([a, new.handle_prev, new.left_handle, new.position], &mut half);
        for (w, h) in whole.iter().zip(&half) {
            assert!(distance(*w, *h) < 1e-6, "{w:?} {h:?}");
        }
        assert!(distance(whole[4], new.position) < 1e-6);
    }

    #[test]
    fn handles_follow_their_type() {
        let positions = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
        let mut left = [[0.0, 5.0, 0.0]; 3];
        let mut right = [[0.0, 1.0, 0.0]; 3];
        let (auto, vector, align, free) = (1, 2, 3, 0);
        calculate_auto_handles(false, [&[auto, vector, align], &[auto, auto, free]], &positions, &mut left, &mut right);
        assert!(left[0][0] < -0.3 && left[0][1] == 0.0, "{left:?}");
        assert!((left[1][0] - 2.0 / 3.0).abs() < 1e-6, "{left:?}");
        // Opposite the free one, as far as it was.
        let len = distance([0.0, 5.0, 0.0], positions[2]);
        assert!((distance(left[2], positions[2]) - len).abs() < 1e-5 && left[2][1] < 0.0, "{left:?}");
        assert_eq!(right[2], [0.0, 1.0, 0.0]);
        let (l, r) = calculate_align_both_handles([0.0; 3], [-1.0, 0.0, 0.0], [0.0, 2.0, 0.0]);
        assert!(dot(normalize(l), normalize(r)) < -0.999_999 && (length(r) - 2.0).abs() < 1e-5, "{l:?} {r:?}");
    }
}
