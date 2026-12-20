// SPDX-FileCopyrightText: 2022-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/curve_nurbs.cc, curve_bezier.cc,
// curve_catmull_rom.cc and curves_geometry.cc (v5.3.1): how many points each kind of curve is
// evaluated to, and the weights of NURBS curves.

//! What drawing curves needs from the kernel's curves until `blenkernel` has them.

use std::ops::Range;

/// `CurveType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum CurveType {
    CatmullRom = 0,
    Poly = 1,
    Bezier = 2,
    Nurbs = 3,
}

impl CurveType {
    #[must_use]
    pub fn from_dna(v: i8) -> Self {
        match v {
            1 => Self::Poly,
            2 => Self::Bezier,
            3 => Self::Nurbs,
            _ => Self::CatmullRom,
        }
    }
}

/// `BEZIER_HANDLE_VECTOR`.
const BEZIER_HANDLE_VECTOR: i8 = 2;

/// `KnotsMode`.
pub mod knots_mode {
    pub const ENDPOINT: i8 = 1;
    pub const BEZIER: i8 = 2;
    pub const ENDPOINT_BEZIER: i8 = 3;
    pub const CUSTOM: i8 = 4;
}

fn segments_num(points_num: usize, cyclic: bool) -> usize {
    if cyclic && points_num > 1 { points_num } else { points_num.saturating_sub(1) }
}

/// `curves::catmull_rom::calculate_evaluated_num`.
#[must_use]
pub fn catmull_rom_evaluated_num(points_num: usize, cyclic: bool, resolution: usize) -> usize {
    let n = resolution.max(1) * segments_num(points_num, cyclic);
    if cyclic { n.max(1) } else { n + 1 }
}

/// `curves::bezier::calculate_evaluated_offsets`: where each control point's segment starts, with
/// the end as one more value. Segments between two vector handles are straight: one point.
pub fn bezier_evaluated_offsets(left: &[i8], right: &[i8], cyclic: bool, resolution: usize, out: &mut Vec<i32>) {
    let size = left.len().min(right.len());
    out.push(0);
    if size <= 1 {
        out.push(1);
        return;
    }
    let is_vector = |from: usize, to: usize| {
        right.get(from) == Some(&BEZIER_HANDLE_VECTOR) && left.get(to) == Some(&BEZIER_HANDLE_VECTOR)
    };
    let per_segment = resolution.max(1) as i32;
    let mut offset = 0;
    for i in 0..size - 1 {
        offset += if is_vector(i, i + 1) { 1 } else { per_segment };
        out.push(offset);
    }
    offset += if !cyclic || is_vector(size - 1, 0) { 1 } else { per_segment };
    out.push(offset);
}

/// `curves::nurbs::check_valid_eval_params`.
#[must_use]
pub fn nurbs_is_valid(points_num: usize, order: usize, cyclic: bool, mode: i8, resolution: usize) -> bool {
    if points_num < order || order < 2 || resolution < 1 {
        return false;
    }
    if matches!(mode, knots_mode::BEZIER | knots_mode::ENDPOINT_BEZIER) {
        if mode == knots_mode::BEZIER && points_num <= order {
            return false;
        }
        return !cyclic || points_num.is_multiple_of(order - 1);
    }
    true
}

fn knots_num(points_num: usize, order: usize, cyclic: bool) -> usize {
    points_num + order + if cyclic { order - 1 } else { 0 }
}

/// Control points with the ones a closed curve repeats.
fn control_points_num(points_num: usize, order: usize, cyclic: bool) -> usize {
    points_num + if cyclic { order - 1 } else { 0 }
}

/// `curves::nurbs::load_curve_knots`. `custom` are the curve's own knots in custom mode.
#[must_use]
pub fn nurbs_knots(points_num: usize, mode: i8, order: usize, cyclic: bool, custom: &[f32]) -> Vec<f32> {
    let total = knots_num(points_num, order, cyclic);
    let mut knots = vec![0.0f32; total];
    let at = |k: &[f32], i: usize| k.get(i).copied().unwrap_or(0.0);
    if mode == knots_mode::CUSTOM && !custom.is_empty() {
        for (k, c) in knots.iter_mut().zip(custom) {
            *k = *c;
        }
        if cyclic {
            let shift = custom.last().copied().unwrap_or(0.0) - at(&knots, order - 1);
            for i in 0..order - 1 {
                let v = at(&knots, order + i) + shift;
                if let Some(k) = knots.get_mut(total - (order - 1) + i) {
                    *k = v;
                }
            }
        }
        return knots;
    }
    let is_bezier = matches!(mode, knots_mode::BEZIER | knots_mode::ENDPOINT_BEZIER);
    let is_end_point = matches!(mode, knots_mode::ENDPOINT | knots_mode::ENDPOINT_BEZIER);
    // Inner knots are repeated only in the Bezier modes.
    let repeat_inner = if is_bezier { order - 1 } else { 1 };
    // How often the first knot is repeated.
    let head = if is_end_point {
        order - usize::from(cyclic)
    } else if is_bezier {
        repeat_inner.min(2)
    } else {
        1
    };
    // Knots at the end that repeat the widths of the first ones.
    let tail = if cyclic {
        2 * order - 1
    } else if is_end_point {
        order
    } else {
        0
    };
    let mut left = head;
    let offset = usize::from(is_end_point && cyclic);
    let mut current = offset as f32;
    let tail_index = total - tail;
    for k in knots.iter_mut().take(tail_index).skip(offset) {
        *k = current;
        left -= 1;
        if left == 0 {
            current += 1.0;
            left = repeat_inner;
        }
    }
    for i in 0..tail {
        let v = current + (at(&knots, i) - at(&knots, 0));
        if let Some(k) = knots.get_mut(tail_index + i) {
            *k = v;
        }
    }
    knots
}

/// The knot spans that have a length.
fn nurbs_spans(points_num: usize, order: usize, cyclic: bool, knots: &[f32]) -> Vec<usize> {
    let wrapped = control_points_num(points_num, order, cyclic);
    (order - 1..wrapped)
        .filter(|&i| matches!((knots.get(i), knots.get(i + 1)), (Some(a), Some(b)) if b - a > 0.0))
        .collect()
}

/// `curves::nurbs::BasisCache`: for each evaluated point the first control point that pulls at it,
/// and how strongly that and the next `order - 1` do.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BasisCache {
    pub start_indices: Vec<i32>,
    pub weights: Vec<f32>,
}

/// `curves::nurbs::calculate_basis_cache`, with as many points as `calculate_evaluated_num` gives.
/// `None` where the settings make no curve; its control points are drawn as they are then.
#[must_use]
pub fn nurbs_basis(
    points_num: usize,
    order: usize,
    cyclic: bool,
    mode: i8,
    resolution: usize,
    custom: &[f32],
) -> Option<BasisCache> {
    if !nurbs_is_valid(points_num, order, cyclic, mode, resolution) {
        return None;
    }
    let knots = nurbs_knots(points_num, mode, order, cyclic, custom);
    let knot = |i: usize| knots.get(i).copied().unwrap_or(0.0);
    let spans = nurbs_spans(points_num, order, cyclic, &knots);
    let last_span = *spans.last()?;
    let mut b = BasisCache::default();
    let mut weights = vec![0.0f32; order];
    let (mut left, mut right) = (vec![0.0f32; order], vec![0.0f32; order]);
    let degree = order - 1;
    // `calculate_basis_for_point`, after "The NURBS Book", p. 70.
    let mut point = |parameter: f32, span: usize| {
        let get = |v: &[f32], i: usize| v.get(i).copied().unwrap_or(0.0);
        let set = |v: &mut [f32], i: usize, x: f32| {
            if let Some(d) = v.get_mut(i) {
                *d = x;
            }
        };
        set(&mut weights, 0, 1.0);
        for j in 1..=degree {
            set(&mut left, j, parameter - knot(span + 1 - j));
            set(&mut right, j, knot(span + j) - parameter);
            let mut saved = 0.0;
            for r in 0..j {
                let temp = get(&weights, r) / (get(&right, r + 1) + get(&left, j - r));
                set(&mut weights, r, saved + get(&right, r + 1) * temp);
                saved = get(&left, j - r) * temp;
            }
            set(&mut weights, j, saved);
        }
        b.start_indices.push((span - degree) as i32);
        b.weights.extend_from_slice(&weights);
    };
    for &span in &spans {
        let step = (knot(span + 1) - knot(span)) / resolution as f32;
        for i in 0..resolution {
            point(knot(span) + i as f32 * step, span);
        }
    }
    if !cyclic {
        point(knot(control_points_num(points_num, order, cyclic)), last_span);
    }
    Some(b)
}

/// The control points of a Bezier curve that follows a Catmull-Rom segment; the segment lies in
/// their hull.
#[must_use]
pub fn catmull_rom_hull(p: [[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let [p0, p1, p2, p3] = p;
    let off = |a: [f32; 4], to: [f32; 4], from: [f32; 4], f: f32| {
        let mut out = a;
        for ((o, t), g) in out.iter_mut().zip(to).zip(from) {
            *o += (t - g) * f;
        }
        out
    };
    [p1, off(p1, p2, p0, 1.0 / 6.0), off(p2, p3, p1, -1.0 / 6.0), p2]
}

/// The points of each curve from the offsets a file stores.
#[must_use]
pub fn ranges(offsets: &[i32]) -> Vec<Range<usize>> {
    offsets
        .windows(2)
        .map(|w| if let [a, b] = *w { a.max(0) as usize..b.max(a).max(0) as usize } else { 0..0 })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_add_up_to_one_in_every_mode() {
        for mode in 0..4 {
            for cyclic in [false, true] {
                for order in 2..6 {
                    for points in 1..16 {
                        let Some(b) = nurbs_basis(points, order, cyclic, mode, 5, &[]) else { continue };
                        assert_eq!(b.weights.len(), b.start_indices.len() * order);
                        for (w, s) in b.weights.chunks(order).zip(&b.start_indices) {
                            let sum: f32 = w.iter().sum();
                            assert!((sum - 1.0).abs() < 1e-5, "{mode} {cyclic} {order} {points}: {sum}");
                            assert!(*s >= 0 && (*s as usize) < points + order);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn bezier_segments_between_vector_handles_are_one_point() {
        let mut out = Vec::new();
        bezier_evaluated_offsets(&[1, 2, 2], &[1, 2, 2], true, 12, &mut out);
        assert_eq!(out, [0, 12, 13, 25]);
        out.clear();
        bezier_evaluated_offsets(&[1], &[1], true, 12, &mut out);
        assert_eq!(out, [0, 1]);
    }
}
