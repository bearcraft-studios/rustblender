// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/curve_poly.cc (v5.3.1).

//! The directions along and across lines of straight pieces, which every curve is once it is evaluated.

use blenlib::Float3;
use blenlib::math_vector::{add_v3, angle_normalized_v3v3, angle_signed_on_axis_v3v3_v3, cross_v3, sub_v3};
use blenlib::math_vector_types::{dot, length, normalize};

/// `curves::segments_num`: how many pieces there are between the points; none for a single one.
#[must_use]
pub fn segments_num(points_num: usize, cyclic: bool) -> usize {
    if cyclic && points_num > 1 { points_num } else { points_num.saturating_sub(1) }
}

const Z_UP: Float3 = [0.0, 0.0, 1.0];
const EPSILON: f32 = 1.0e-9;

/// `delta_dir`: the direction from one point to the next, unless they are in one place.
fn delta_dir(pos: Float3, next: Float3) -> Option<Float3> {
    let delta = sub_v3(next, pos);
    let norm = length(delta);
    if norm < EPSILON { None } else { Some(delta.map(|x| x / norm)) }
}

/// `direction_bisect`: the direction at a point, half way between that of the piece before it (`dir`,
/// which becomes that of the next one) and that of the next one.
fn direction_bisect(pos: Float3, next: Float3, dir: &mut Float3, is_equal: &mut bool) -> Float3 {
    let prev_equal = *is_equal;
    let next_dir = delta_dir(pos, next);
    *is_equal = next_dir.is_none();
    let Some(next_dir) = next_dir else { return *dir };
    let prev_dir = std::mem::replace(dir, next_dir);
    if prev_equal {
        return next_dir;
    }
    let tangent = add_v3(prev_dir, next_dir);
    let norm = length(tangent);
    if norm < 0.662_761_9 {
        // The sum of directions that are nearly opposite says little, and nothing if they are.
        if f64::from(norm) < 2e-7 {
            return next_dir;
        }
        let binormal = cross_v3(next_dir, prev_dir);
        return normalize(cross_v3(binormal, sub_v3(next_dir, prev_dir)));
    }
    tangent.map(|x| x / norm)
}

/// `calculate_tangents`.
pub fn calculate_tangents(positions: &[Float3], is_cyclic: bool, tangents: &mut [Float3]) {
    let (Some(&last), Some(&second)) = (positions.last(), positions.get(1)) else {
        tangents.fill(Z_UP);
        return;
    };
    // Points in one place at the start have the first direction there is.
    let pairs = || positions.iter().zip(positions.iter().skip(1));
    let first = pairs().enumerate().find_map(|(i, (&a, &b))| Some((i, delta_dir(a, b)?)));
    let Some((first_valid, first_dir)) = first else {
        tangents.fill(Z_UP);
        return;
    };
    tangents.iter_mut().take(first_valid + 1).for_each(|t| *t = first_dir);

    let mut dir = first_dir;
    let mut is_equal = false;
    for ((&pos, &next), tangent) in pairs().zip(&mut *tangents).skip(first_valid + 1) {
        *tangent = direction_bisect(pos, next, &mut dir, &mut is_equal);
    }
    let Some(&start) = positions.first() else { return };
    if is_cyclic {
        let last_tangent = direction_bisect(last, start, &mut dir, &mut is_equal);
        let first_tangent = direction_bisect(start, second, &mut dir, &mut is_equal);
        if let Some(t) = tangents.last_mut() {
            *t = last_tangent;
        }
        if let Some(t) = tangents.first_mut() {
            *t = first_tangent;
        }
    } else if let (Some(t), Some(&before)) = (tangents.last_mut(), positions.iter().rev().nth(1)) {
        *t = delta_dir(before, last).unwrap_or(dir);
    }
}

/// The level direction across a tangent.
fn normal_z_up([x, y, _]: Float3) -> Float3 {
    if x.abs() + y.abs() < 1e-4 { [1.0, 0.0, 0.0] } else { normalize([y, -x, 0.0]) }
}

/// `calculate_normals_z_up`.
pub fn calculate_normals_z_up(tangents: &[Float3], normals: &mut [Float3]) {
    normals.iter_mut().zip(tangents).for_each(|(n, &t)| *n = normal_z_up(t));
}

/// `math::rotate_direction_around_axis`: both of length one.
#[must_use]
pub fn rotate_direction_around_axis(direction: Float3, axis: Float3, angle: f32) -> Float3 {
    if angle == 0.0 || !direction.iter().any(|x| x.abs() > f32::EPSILON) {
        return direction;
    }
    let along = dot(direction, axis);
    let axis_scaled = axis.map(|x| x * along);
    let diff = sub_v3(direction, axis_scaled);
    let cross = cross_v3(axis, diff);
    let (sin, cos) = (angle.sin(), angle.cos());
    add_v3(add_v3(axis_scaled, diff.map(|x| x * cos)), cross.map(|x| x * sin))
}

fn is_zero(v: Float3) -> bool {
    v == [0.0; 3]
}

/// `calculate_next_normal`: turned as the tangent turns, and no further.
fn calculate_next_normal(last_normal: Float3, last_tangent: Float3, current_tangent: Float3) -> Float3 {
    if is_zero(last_tangent) || is_zero(current_tangent) {
        return last_normal;
    }
    let angle = angle_normalized_v3v3(last_tangent, current_tangent);
    let axis = normalize(cross_v3(last_tangent, current_tangent));
    if angle == 0.0 || is_zero(axis) {
        return last_normal;
    }
    normalize(rotate_direction_around_axis(last_normal, axis, angle))
}

/// `calculate_normals_minimum`: from point to point with as little twist as possible.
pub fn calculate_normals_minimum(tangents: &[Float3], cyclic: bool, normals: &mut [Float3]) {
    let (Some(&first_tangent), Some(&last_tangent)) = (tangents.first(), tangents.last()) else { return };
    let first = normal_z_up(first_tangent);
    let (mut normal, mut before) = (first, first_tangent);
    for (i, (n, &tangent)) in normals.iter_mut().zip(tangents).enumerate() {
        if i > 0 {
            normal = calculate_next_normal(normal, before, tangent);
        }
        (*n, before) = (normal, tangent);
    }
    if !cyclic {
        return;
    }
    // What is missing to the first one after a round, spread over all points.
    let uncorrected = calculate_next_normal(normal, last_tangent, first_tangent);
    let mut correction = angle_signed_on_axis_v3v3_v3(first, uncorrected, first_tangent);
    if f64::from(correction) > std::f64::consts::PI {
        correction = (f64::from(correction) - 2.0 * std::f64::consts::PI) as f32;
    }
    let step = correction / normals.len() as f32;
    for (i, (n, &axis)) in normals.iter_mut().zip(tangents).enumerate() {
        if !is_zero(axis) {
            *n = rotate_direction_around_axis(*n, axis, step * i as f32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tangents_of_points_in_one_place() {
        let mut t = [[9.0; 3]; 3];
        calculate_tangents(&[[1.0; 3]; 3], false, &mut t);
        assert_eq!(t, [Z_UP; 3]);
        calculate_tangents(&[[0.0; 3], [0.0; 3], [2.0, 0.0, 0.0]], false, &mut t);
        assert_eq!(t, [[1.0, 0.0, 0.0]; 3]);
        calculate_tangents(&[[0.0; 3], [2.0, 0.0, 0.0], [2.0, 0.0, 0.0]], false, &mut t);
        assert_eq!(t, [[1.0, 0.0, 0.0]; 3]);
        let mut one = [[9.0; 3]];
        calculate_tangents(&[[1.0; 3]], true, &mut one);
        assert_eq!(one, [Z_UP]);
    }

    #[test]
    fn a_flat_ring_keeps_level_normals() {
        let ring: Vec<Float3> =
            (0..8).map(|i| (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos()).map(|(s, c)| [c, s, 0.0]).collect();
        let (mut tangents, mut normals) = (vec![[0.0; 3]; 8], vec![[0.0; 3]; 8]);
        calculate_tangents(&ring, true, &mut tangents);
        calculate_normals_minimum(&tangents, true, &mut normals);
        for ((p, t), n) in ring.iter().zip(&tangents).zip(&normals) {
            assert!(dot(*p, *t).abs() < 1e-6 && (dot(*p, *n) - 1.0).abs() < 1e-5, "{p:?} {t:?} {n:?}");
        }
    }
}
