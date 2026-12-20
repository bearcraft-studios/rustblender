// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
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
