// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/math_base_inline.cc and BLI_utildefines.hh (v5.3.1).

//! Two small functions of the basic library that the animation code needs and `blenlib` does not
//! have yet. **Until blenlib:** this file goes when they are in its `math_base`.

/// `sqrt3d`: the cube root.
pub fn sqrt3d(d: f64) -> f64 {
    if d == 0.0 {
        0.0
    } else if d < 0.0 {
        -((-d).ln() / 3.0).exp()
    } else {
        (d.ln() / 3.0).exp()
    }
}

/// `IS_EQT`.
#[inline]
pub fn is_eqt(a: f32, b: f32, limit: f32) -> bool {
    if a > b { a - b <= limit } else { b - a <= limit }
}
