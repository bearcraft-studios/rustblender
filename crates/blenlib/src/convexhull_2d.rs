// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2001 softSurfer (http://www.softsurfer.com)
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/convexhull_2d.cc (v5.3.1).

//! The convex hull of points in the plane, and the turn that fits them into the smallest upright
//! box.

use crate::math_vector_types::normalize_and_get_length;
use std::cmp::Ordering;
use std::ops::RangeInclusive;

type Float2 = [f32; 2];

/// `a` turned clockwise by the angle of `sincos`, its x.
fn sincos_rotate_cw_x([s, c]: Float2, [x, y]: Float2) -> f32 {
    s * x + c * y
}

/// Likewise, its y.
fn sincos_rotate_cw_y([s, c]: Float2, [x, y]: Float2) -> f32 {
    c * x - s * y
}

/// Above zero when `p2` is left of the line from `p0` to `p1`, below when right of it.
fn is_left(p0: Float2, p1: Float2, p2: Float2) -> f32 {
    (p1[0] - p0[0]) * (p2[1] - p0[1]) - (p2[0] - p0[0]) * (p1[1] - p0[1])
}

/// The hull while it is made: the points in order, and the numbers of those on it.
struct Hull<'a> {
    points: &'a [Float2],
    stack: Vec<usize>,
}

impl Hull<'_> {
    fn point(&self, i: usize) -> Float2 {
        self.points.get(i).copied().unwrap_or_default()
    }

    /// The hull's point `i`, counted from the bottom.
    fn at(&self, i: usize) -> Float2 {
        self.stack.get(i).map_or([0.0; 2], |&i| self.point(i))
    }

    /// The points of the hull's last two.
    fn last_two(&self) -> Option<(Float2, Float2)> {
        match self.stack.as_slice() {
            [.., a, b] => Some((self.point(*a), self.point(*b))),
            _ => None,
        }
    }

    /// Puts a point on the hull, first taking away those that rounding left bent inwards.
    fn push(&mut self, index: usize) {
        while let Some((a, b)) = self.last_two()
            && is_left(a, self.point(index), b) >= 0.0
        {
            self.stack.pop();
        }
        self.stack.push(index);
    }

    /// Takes away the points that point `i` goes past; `keep` stay.
    fn pop_until_left(&mut self, i: usize, keep: usize) {
        while self.stack.len() > keep
            && let Some((a, b)) = self.last_two()
            && !(is_left(a, b, self.point(i)) > 0.0)
        {
            self.stack.pop();
        }
    }
}

/// `convexhull_2d_sorted` (Andrew's monotone chain): the hull's points, as numbers of `points`, which
/// are in order of their x, then y.
fn convexhull_2d_sorted(points: &[Float2]) -> (Vec<usize>, RangeInclusive<usize>) {
    let mut h = Hull { points, stack: Vec::with_capacity(points.len().min(64)) };
    let maxmax = points.len().saturating_sub(1);
    let x = |i: usize| points.get(i).map_or(0.0, |p| p[0]);
    // The last point at the smallest x, and the first at the largest.
    let minmax = (1..=maxmax).find(|&i| x(i) != x(0)).map_or(maxmax, |i| i - 1);
    if minmax == maxmax {
        // All at the same x.
        h.push(0);
        if h.point(minmax)[1] != h.point(0)[1] {
            h.push(minmax);
        }
        return finalize(h);
    }
    let maxmin = (0..maxmax).rev().find(|&i| x(i) != x(maxmax)).map_or(0, |i| i + 1);

    // The lower hull.
    h.push(0);
    for i in minmax + 1..=maxmin {
        if i < maxmin && is_left(h.point(0), h.point(maxmin), h.point(i)) >= 0.0 {
            continue;
        }
        h.pop_until_left(i, 1);
        h.push(i);
    }
    // The upper hull, on top of it.
    if maxmax != maxmin {
        h.push(maxmax);
    }
    let bottom = h.stack.len();
    for i in (minmax..maxmin).rev() {
        if i > minmax && is_left(h.point(maxmax), h.point(minmax), h.point(i)) >= 0.0 {
            continue;
        }
        h.pop_until_left(i, bottom);
        if h.point(i) == h.at(0) {
            return finalize(h);
        }
        h.push(i);
    }
    if minmax != 0 && h.stack.first() != Some(&0) {
        h.push(0);
    }
    finalize(h)
}

/// `convexhull_2d_stack_finalize`: takes away points at the ends that rounding left bent inwards
/// where the hull closes. Gives the stack, and from where to where in it the hull is.
fn finalize(h: Hull<'_>) -> (Vec<usize>, RangeInclusive<usize>) {
    let mut bot = 0;
    let mut top = h.stack.len().saturating_sub(1);
    while top - bot >= 2 {
        if is_left(h.at(top - 1), h.at(bot), h.at(top)) >= 0.0 {
            top -= 1;
        } else if is_left(h.at(top), h.at(bot + 1), h.at(bot)) >= 0.0 {
            bot += 1;
        } else {
            break;
        }
    }
    (h.stack, bot..=top)
}

/// `BLI_convexhull_2d`: the numbers of the points on the convex hull, counter-clockwise, from the
/// lowest (the leftmost of those).
pub fn convexhull_2d(points: &[Float2]) -> Vec<usize> {
    if points.len() < 2 {
        return (0..points.len()).collect();
    }
    let mut map: Vec<usize> = (0..points.len()).collect();
    let key = |i: usize| points.get(i).copied().unwrap_or_default();
    let order = |a: f32, b: f32| a.partial_cmp(&b).unwrap_or(Ordering::Equal);
    map.sort_by(|&a, &b| {
        let (a, b) = (key(a), key(b));
        order(a[1], b[1]).then(order(a[0], b[0]))
    });
    let sorted: Vec<Float2> = map.iter().map(|&i| key(i)).collect();
    let (stack, hull) = convexhull_2d_sorted(&sorted);
    // Where taking away points moved the bottom, the original gives as many as there are, but from the
    // start of the stack, and without giving those below their own numbers back. That is wrong, but
    // rare (nearly straight lines), and what its callers work with.
    let given = stack.iter().take(hull.clone().count()).enumerate();
    given.filter_map(|(at, &i)| if hull.contains(&at) { map.get(i).copied() } else { Some(i) }).collect()
}

/// `sincos_canonical`: the same direction within the first quarter turn, as a box has four alike.
fn sincos_canonical([s, c]: Float2) -> Float2 {
    if s < 0.0 {
        if c < 0.0 || (s == -1.0 && c == 0.0) { [-s, if c < 0.0 { -c } else { c }] } else { [c, -s] }
    } else if c < 0.0 {
        [-c, s]
    } else if s == 0.0 && c == 1.0 {
        [c, s]
    } else {
        [s, c]
    }
}

/// The direction of a side of the hull.
#[derive(Clone, Copy, Default)]
struct AngleCanonical {
    sincos: Float2,
    sincos_canonical: Float2,
    /// The side's first point.
    index: usize,
}

/// `hull_angle_canonical_cmp`.
fn hull_angle_canonical_cmp(a: &AngleCanonical, b: &AngleCanonical) -> Ordering {
    let order = |a: f32, b: f32| a.partial_cmp(&b).unwrap_or(Ordering::Equal);
    let ([sa, ca], [sb, cb]) = (a.sincos_canonical, b.sincos_canonical);
    order(sa, sb).then(order(cb, ca)).then(b.index.cmp(&a.index))
}

/// One of the four sides of the box, walking along the hull up to where the next one began.
#[derive(Clone, Copy, Default)]
struct HullAngleStep {
    angle: AngleCanonical,
    index: usize,
    index_max: usize,
}

/// The sides of the hull in order of their angle, whichever side of the box they lie on.
struct HullAngleIter<'a> {
    hull: &'a [Float2],
    /// The first points: at the largest x, the smallest x, the largest y and the smallest y.
    start: [usize; 4],
    /// The walks that go on, the next angle first.
    ordered: Vec<HullAngleStep>,
}

impl<'a> HullAngleIter<'a> {
    fn new(hull: &'a [Float2]) -> Self {
        let n = hull.len();
        let at = |i: usize| hull.get(i).copied().unwrap_or_default();
        let dir = |from: usize, to: usize| normalize_and_get_length(sub(at(to), at(from)));
        let along = |p: Float2, axis: usize| if axis == 0 { p[0] } else { p[1] };
        let start = [(0, 1.0_f32), (0, -1.0), (1, 1.0), (1, -1.0)].map(|(axis, sign)| {
            let mut best = 0;
            for i in 1..n {
                if along(at(best), axis) * sign < along(at(i), axis) * sign {
                    best = i;
                }
            }
            // Back over the sides that run along the box's.
            let mut curr = best;
            loop {
                let prev = (curr + n - 1) % n;
                if prev == best {
                    break;
                }
                let (sincos, len) = dir(prev, curr);
                if len != 0.0 && (along(sincos, axis).abs() > 0.5 || sincos_canonical(sincos)[0] != 1.0) {
                    break;
                }
                curr = prev;
            }
            curr
        });
        let [x_max, x_min, y_max, y_min] = start;
        let mut iter = HullAngleIter { hull, start, ordered: Vec::with_capacity(4) };
        for (walk, (index, index_max)) in
            [(x_max, y_max), (x_min, y_min), (y_max, x_min), (y_min, x_max)].into_iter().enumerate()
        {
            let mut step = HullAngleStep { angle: AngleCanonical { index, ..Default::default() }, index, index_max };
            let more = iter.step_on_axis(&mut step);
            if let Some(s) = iter.start.get_mut(walk) {
                *s = step.angle.index;
            }
            if more {
                iter.insert(step);
            }
        }
        iter
    }

    /// `convexhull_2d_angle_iter_step_on_axis`: to the walk's next side that has a length.
    fn step_on_axis(&self, step: &mut HullAngleStep) -> bool {
        let at = |i: usize| self.hull.get(i).copied().unwrap_or_default();
        while step.index != step.index_max {
            let curr = step.index;
            step.index = (curr + 1) % self.hull.len();
            let (sincos, len) = normalize_and_get_length(sub(at(step.index), at(curr)));
            if len != 0.0 {
                step.angle = AngleCanonical { sincos, sincos_canonical: sincos_canonical(sincos), index: curr };
                return true;
            }
        }
        false
    }

    /// `hull_angle_insert_ordered`.
    fn insert(&mut self, step: HullAngleStep) {
        let after = |s: &HullAngleStep| hull_angle_canonical_cmp(&s.angle, &step.angle) == Ordering::Greater;
        let at = self.ordered.iter().position(|s| !after(s)).unwrap_or(self.ordered.len());
        self.ordered.insert(at, step);
    }
}

impl Iterator for HullAngleIter<'_> {
    type Item = AngleCanonical;

    fn next(&mut self) -> Option<AngleCanonical> {
        if self.ordered.is_empty() {
            return None;
        }
        let mut step = self.ordered.remove(0);
        let angle = step.angle;
        if self.step_on_axis(&mut step) {
            self.insert(step);
        }
        Some(angle)
    }
}

fn sub(a: Float2, b: Float2) -> Float2 {
    [a[0] - b[0], a[1] - b[1]]
}

/// `convexhull_2d_compute_extent_on_axis`: walks on from point `index` while `value` grows.
fn extent_on_axis(hull: &[Float2], index: &mut usize, value: impl Fn(Float2) -> f32) -> f32 {
    let n = hull.len();
    let at = |i: usize| value(hull.get(i).copied().unwrap_or_default());
    let from = *index;
    let mut best = at(from);
    for count in 1..n {
        let i = (from + count) % n;
        let test = at(i);
        if test < best {
            break;
        }
        (best, *index) = (test, i);
    }
    best
}

/// `convexhull_aabb_fit_hull_2d`: the side of the hull whose box is the smallest.
fn convexhull_aabb_fit_hull_2d(hull: &[Float2]) -> Float2 {
    let mut best = (f32::MAX, usize::MAX, [0.0, 1.0]);
    let angles = HullAngleIter::new(hull);
    let [mut x_max, mut x_min, mut y_max, mut y_min] = angles.start;
    for angle in angles {
        let turn = angle.sincos_canonical;
        // A turned box's lower y is where the walk started at the largest one, and the other way round.
        let x0 = -extent_on_axis(hull, &mut x_min, |p| -sincos_rotate_cw_x(turn, p));
        let x1 = extent_on_axis(hull, &mut x_max, |p| sincos_rotate_cw_x(turn, p));
        let y0 = -extent_on_axis(hull, &mut y_max, |p| -sincos_rotate_cw_y(turn, p));
        let y1 = extent_on_axis(hull, &mut y_min, |p| sincos_rotate_cw_y(turn, p));
        let area = (x1 - x0) * (y1 - y0);
        if area < best.0 || (area == best.0 && angle.index < best.1) {
            best = (area, angle.index, angle.sincos);
        }
    }
    best.2
}

/// `BLI_convexhull_aabb_fit_points_2d_as_sincos`: the sine and cosine of
/// [`convexhull_aabb_fit_points_2d`].
pub fn convexhull_aabb_fit_points_2d_as_sincos(points: &[Float2]) -> Float2 {
    let hull: Vec<Float2> = convexhull_2d(points).iter().filter_map(|&i| points.get(i).copied()).collect();
    if hull.len() > 1 { convexhull_aabb_fit_hull_2d(&hull) } else { [0.0, 1.0] }
}

/// `BLI_convexhull_aabb_fit_points_2d`: the angle to turn the points by for their smallest upright
/// box.
pub fn convexhull_aabb_fit_points_2d(points: &[Float2]) -> f32 {
    let [s, c] = convexhull_aabb_fit_points_2d_as_sincos(points);
    s.atan2(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_with_points_in_and_on_it() {
        let points = [[0.0, 0.0], [0.5, 0.5], [1.0, 0.0], [0.5, 0.0], [1.0, 1.0], [0.0, 1.0], [0.0, 0.5], [1.0, 1.0]];
        let mut hull = convexhull_2d(&points);
        // Either of the two points in the same place.
        hull.iter_mut().for_each(|i| *i = if *i == 7 { 4 } else { *i });
        assert_eq!(hull, [0, 2, 4, 5]);
        assert_eq!(convexhull_2d(&[]), [0; 0]);
        assert_eq!(convexhull_2d(&[[1.0, 2.0]]), [0]);
        assert_eq!(convexhull_2d(&[[1.0, 2.0]; 5]).len(), 1);
        assert_eq!(convexhull_2d(&[[0.0, 2.0], [0.0, 1.0], [0.0, 3.0]]), [1, 2]);
    }

    #[test]
    fn a_turned_box_is_found() {
        for degrees in [0.0_f32, 10.0, 45.0, 80.0, 100.0, 200.0, 359.0] {
            let (s, c) = degrees.to_radians().sin_cos();
            let points: Vec<[f32; 2]> = [[0.0, 0.0], [3.0, 0.0], [3.0, 1.0], [0.0, 1.0], [1.0, 0.5]]
                .map(|[x, y]| [x * c - y * s, x * s + y * c])
                .to_vec();
            let sincos = convexhull_aabb_fit_points_2d_as_sincos(&points);
            let turned = |f: fn(Float2, Float2) -> f32| {
                let v: Vec<f32> = points.iter().map(|&p| f(sincos, p)).collect();
                v.iter().copied().fold(f32::MIN, f32::max) - v.iter().copied().fold(f32::MAX, f32::min)
            };
            let area = turned(sincos_rotate_cw_x) * turned(sincos_rotate_cw_y);
            assert!((area - 3.0).abs() < 1e-5, "{degrees}: {area}");
        }
    }
}
