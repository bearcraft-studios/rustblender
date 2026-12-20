// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2009-2010 Sony Pictures Imageworks Inc., et al. All Rights Reserved. (BSD-3-Clause).
// SPDX-FileCopyrightText: 2011 Blender Authors (GPL-2.0-or-later).
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later AND BSD-3-Clause
//
// Ported from source/blender/blenlib/intern/math_base_inline.cc and noise.cc (v5.3.1).

//! Small maths of the basic library that the animation code needs and `blenlib` does not have yet.
//! **Until blenlib:** this file goes when the Perlin part of `noise` is there.

use blenlib::noise::hash;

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

// Perlin noise in two dimensions.

fn fade(t: f32) -> f32 {
    let d = f64::from(t);
    (f64::from(t * t * t) * (d * (d * 6.0 - 15.0) + 10.0)) as f32
}

fn noise_grad(hash: u32, x: f32, y: f32) -> f32 {
    let h = hash & 7;
    let (u, v) = if h < 4 { (x, y) } else { (y, x) };
    let v = 2.0 * v;
    let negate_if = |v: f32, yes: u32| if yes != 0 { -v } else { v };
    negate_if(u, h & 1) + negate_if(v, h & 2)
}

/// `perlin_noise(float2)`.
fn perlin_noise([x, y]: [f32; 2]) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let (ix, iy) = (x0 as i32 as u32, y0 as i32 as u32);
    let (fx, fy) = (x - x0, y - y0);
    let (u, v) = (fade(fx), fade(fy));
    let corner =
        |dx: u32, dy: u32| noise_grad(hash([ix.wrapping_add(dx), iy.wrapping_add(dy)]), fx - dx as f32, fy - dy as f32);
    // `mix`: the first half in double precision, as the original's constants make it.
    let u1 = 1.0 - u;
    let low = f64::from(corner(0, 0) * u1 + corner(1, 0) * u);
    let high = v * (corner(0, 1) * u1 + corner(1, 1) * u);
    ((1.0 - f64::from(v)) * low + f64::from(high)) as f32
}

/// `perlin_signed(float2)`: -1 to 1.
fn perlin_signed(p: [f32; 2]) -> f32 {
    // Repeats every 100000 units, against float precision problems.
    let p = p.map(|v| v % 100_000.0 + if v.abs() >= 1_000_000.0 { 0.5 } else { 0.0 });
    perlin_noise(p) * 0.6616
}

/// `perlin_fbm<float2>`.
pub fn perlin_fbm(p: [f32; 2], detail: f32, roughness: f32, lacunarity: f32, normalize: bool) -> f32 {
    let (mut fscale, mut amp, mut maxamp, mut sum) = (1.0f32, 1.0f32, 0.0f32, 0.0f32);
    for _ in 0..=(detail as i32) {
        sum += perlin_signed(p.map(|v| fscale * v)) * amp;
        maxamp += amp;
        amp *= roughness;
        fscale *= lacunarity;
    }
    let rmd = detail - detail.floor();
    if rmd != 0.0 {
        let sum2 = sum + perlin_signed(p.map(|v| fscale * v)) * amp;
        let mix = |a: f32, b: f32| (1.0 - rmd) * a + rmd * b;
        return if normalize {
            mix(0.5 * sum / maxamp + 0.5, 0.5 * sum2 / (maxamp + amp) + 0.5)
        } else {
            mix(sum, sum2)
        };
    }
    if normalize { 0.5 * sum / maxamp + 0.5 } else { sum }
}
