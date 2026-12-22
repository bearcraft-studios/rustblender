// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/rct.cc and BLI_rect.hh (v5.3.1): the part the
// interface uses.

//! Rectangles (`BLI_rect`). Both ends belong to a pixel rectangle: a region 10 pixels wide from 0
//! has `xmax` 9 and a [`size_x`] of 9.

pub use dna::{rctf, rcti};

/// `rcti{}`.
pub const ZERO: rcti = rcti { xmin: 0, xmax: 0, ymin: 0, ymax: 0 };

/// All four numbers are 0 (how the original marks a rectangle that is not known).
#[must_use]
pub fn is_zero(r: &rcti) -> bool {
    (r.xmin, r.xmax, r.ymin, r.ymax) == (0, 0, 0, 0)
}

/// `BLI_rcti_init`.
#[must_use]
pub fn init(xmin: i32, xmax: i32, ymin: i32, ymax: i32) -> rcti {
    let mut r = rcti { xmin, xmax, ymin, ymax };
    sanitize(&mut r);
    r
}

/// `BLI_rcti_sanitize`.
pub fn sanitize(r: &mut rcti) {
    if r.xmin > r.xmax {
        std::mem::swap(&mut r.xmin, &mut r.xmax);
    }
    if r.ymin > r.ymax {
        std::mem::swap(&mut r.ymin, &mut r.ymax);
    }
}

/// `BLI_rcti_size_x`.
#[must_use]
pub fn size_x(r: &rcti) -> i32 {
    r.xmax - r.xmin
}

/// `BLI_rcti_size_y`.
#[must_use]
pub fn size_y(r: &rcti) -> i32 {
    r.ymax - r.ymin
}

/// `BLI_rcti_cent_x`.
#[must_use]
pub fn cent_x(r: &rcti) -> i32 {
    (r.xmin + r.xmax) / 2
}

/// `BLI_rcti_cent_y`.
#[must_use]
pub fn cent_y(r: &rcti) -> i32 {
    (r.ymin + r.ymax) / 2
}

/// `BLI_rcti_translate`.
pub fn translate(r: &mut rcti, x: i32, y: i32) {
    r.xmin += x;
    r.ymin += y;
    r.xmax += x;
    r.ymax += y;
}

/// `BLI_rcti_resize`: a new size around the middle.
pub fn resize(r: &mut rcti, x: i32, y: i32) {
    r.xmin = cent_x(r) - x / 2;
    r.ymin = cent_y(r) - y / 2;
    r.xmax = r.xmin + x;
    r.ymax = r.ymin + y;
}

/// `BLI_rcti_isect`: what two rectangles share (touching counts).
#[must_use]
pub fn isect(a: &rcti, b: &rcti) -> Option<rcti> {
    let r =
        rcti { xmin: a.xmin.max(b.xmin), xmax: a.xmax.min(b.xmax), ymin: a.ymin.max(b.ymin), ymax: a.ymax.min(b.ymax) };
    (r.xmax >= r.xmin && r.ymax >= r.ymin).then_some(r)
}

/// `BLI_rcti_isect_pt_v`.
#[must_use]
pub fn isect_pt(r: &rcti, xy: [i32; 2]) -> bool {
    (r.xmin..=r.xmax).contains(&xy[0]) && (r.ymin..=r.ymax).contains(&xy[1])
}

/// `BLI_rcti_union`.
pub fn union(a: &mut rcti, b: &rcti) {
    a.xmin = a.xmin.min(b.xmin);
    a.xmax = a.xmax.max(b.xmax);
    a.ymin = a.ymin.min(b.ymin);
    a.ymax = a.ymax.max(b.ymax);
}

/// `BLI_rcti_length_x`: how far `x` is from the rectangle (0 inside).
#[must_use]
pub fn length_x(r: &rcti, x: i32) -> i32 {
    if x < r.xmin { r.xmin - x } else { (x - r.xmax).max(0) }
}

/// `BLI_rcti_length_y`.
#[must_use]
pub fn length_y(r: &rcti, y: i32) -> i32 {
    if y < r.ymin { r.ymin - y } else { (y - r.ymax).max(0) }
}

/// `BLI_rctf_size_x`.
#[must_use]
pub fn size_xf(r: &rctf) -> f32 {
    r.xmax - r.xmin
}

/// `BLI_rctf_size_y`.
#[must_use]
pub fn size_yf(r: &rctf) -> f32 {
    r.ymax - r.ymin
}

/// `BLI_rctf_cent_x`.
#[must_use]
pub fn cent_xf(r: &rctf) -> f32 {
    (r.xmin + r.xmax) / 2.0
}

/// `BLI_rctf_cent_y`.
#[must_use]
pub fn cent_yf(r: &rctf) -> f32 {
    (r.ymin + r.ymax) / 2.0
}

/// `BLI_rctf_isect_pt`: the edges belong to it.
#[must_use]
pub fn isect_ptf(r: &rctf, [x, y]: [f32; 2]) -> bool {
    x >= r.xmin && x <= r.xmax && y >= r.ymin && y <= r.ymax
}

/// `isect_segments_fl`: lines in the same direction count as crossing.
fn isect_segments(v1: [f32; 2], v2: [f32; 2], v3: [f32; 2], v4: [f32; 2]) -> bool {
    let div = f64::from((v2[0] - v1[0]) * (v4[1] - v3[1]) - (v2[1] - v1[1]) * (v4[0] - v3[0]));
    if div == 0.0 {
        return true;
    }
    let lambda = f64::from((v1[1] - v3[1]) * (v4[0] - v3[0]) - (v1[0] - v3[0]) * (v4[1] - v3[1])) / div;
    let mu = f64::from((v1[1] - v3[1]) * (v2[0] - v1[0]) - (v1[0] - v3[0]) * (v2[1] - v1[1])) / div;
    (0.0..=1.0).contains(&lambda) && (0.0..=1.0).contains(&mu)
}

/// `BLI_rctf_isect_segment`: a line from `s1` to `s2` passes through it.
#[must_use]
pub fn isect_segmentf(r: &rctf, s1: [f32; 2], s2: [f32; 2]) -> bool {
    if (s1[0] < r.xmin && s2[0] < r.xmin)
        || (s1[0] > r.xmax && s2[0] > r.xmax)
        || (s1[1] < r.ymin && s2[1] < r.ymin)
        || (s1[1] > r.ymax && s2[1] > r.ymax)
    {
        return false;
    }
    // Both ends outside: it passes through if it crosses a diagonal.
    isect_ptf(r, s1)
        || isect_ptf(r, s2)
        || isect_segments(s1, s2, [r.xmin, r.ymin], [r.xmax, r.ymax])
        || isect_segments(s1, s2, [r.xmin, r.ymax], [r.xmax, r.ymin])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rectangles_share_their_edges() {
        let (a, b) = (init(0, 10, 0, 10), init(10, 20, 5, 30));
        let both = isect(&a, &b).unwrap();
        assert_eq!((both.xmin, both.xmax, both.ymin, both.ymax), (10, 10, 5, 10));
        assert!(isect(&a, &init(11, 20, 0, 10)).is_none());
        assert!(isect_pt(&a, [10, 0]) && !isect_pt(&a, [11, 0]));
        assert_eq!((length_x(&a, -3), length_x(&a, 4), length_x(&a, 14)), (3, 0, 4));
        // Swapped ends are put right.
        assert_eq!(size_x(&init(10, 0, 0, 1)), 10);
    }
}
