// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! **Until blenlib has them**: the few functions of the original's blenlib that the draw code
//! needs and our `blenlib` crate does not have yet. Ported from source/blender/blenlib (v5.3.1):
//! `intern/math_geom.cc` (`window_translate_m4`, `projmat_dimensions`) and `intern/jitter_2d.cc`.

use blenlib::len_v3;
use blenlib::rand::RandomNumberGenerator;

type Mat4 = [[f32; 4]; 4];

/// `window_translate_m4`: moves a projection by a part of the view, for jittered samples.
pub fn window_translate_m4(winmat: &mut Mat4, persmat: &Mat4, x: f32, y: f32) {
    let [w0, w1, w2, w3] = winmat;
    if w2[3] == -1.0 {
        // A perspective matrix.
        let [p0, p1, p2, _] = persmat;
        let len1 = 1.0 / len_v3([p0[0], p1[0], p2[0]]);
        let len2 = 1.0 / len_v3([p0[1], p1[1], p2[1]]);
        w2[0] -= len1 * w0[0] * x;
        w2[1] -= len2 * w1[1] * y;
    } else {
        w3[0] += x;
        w3[1] += y;
    }
}

/// `projmat_dimensions`: left, right, bottom, top, near, far of a projection.
#[must_use]
pub fn projmat_dimensions(m: &Mat4) -> [f32; 6] {
    let [x, y, z, w] = m;
    if w[3] == 0.0 {
        let near = w[2] / (z[2] - 1.0);
        let far = if z[2] == -1.0 { near + 1e9 } else { w[2] / (z[2] + 1.0) };
        [
            near * ((z[0] - 1.0) / x[0]),
            near * ((z[0] + 1.0) / x[0]),
            near * ((z[1] - 1.0) / y[1]),
            near * ((z[1] + 1.0) / y[1]),
            near,
            far,
        ]
    } else {
        [
            (-w[0] - 1.0) / x[0],
            (-w[0] + 1.0) / x[0],
            (-w[1] - 1.0) / y[1],
            (-w[1] + 1.0) / y[1],
            (w[2] + 1.0) / z[2],
            (w[2] - 1.0) / z[2],
        ]
    }
}

/// `BLI_jitterate1`: pushes points closer than `radius` apart, in both axes at once.
fn jitterate1(jit1: &mut [[f32; 2]], radius: f32) {
    let push = |v: [f32; 2], d: &mut [f32; 2]| {
        if v[0].abs() < radius && v[1].abs() < radius {
            let len = (v[0] * v[0] + v[1] * v[1]).sqrt();
            if len > 0.0 && len < radius {
                let len = len / radius;
                d[0] += v[0] / len;
                d[1] += v[1] / len;
            }
        }
    };
    let moved: Vec<[f32; 2]> = jit1
        .iter()
        .enumerate()
        .map(|(i, &[x, y])| {
            let mut d = [0.0f32; 2];
            for (j, other) in jit1.iter().enumerate().rev() {
                if i == j {
                    continue;
                }
                let mut v = [other[0] - x - 1.0, other[1] - y - 1.0];
                // The point and its eight copies around the unit square.
                for _ in 0..3 {
                    push(v, &mut d);
                    v[0] += 1.0;
                    push(v, &mut d);
                    v[0] += 1.0;
                    push(v, &mut d);
                    v[0] -= 2.0;
                    v[1] += 1.0;
                }
            }
            let (x, y) = (x - d[0] / 18.0, y - d[1] / 18.0);
            [x - x.floor(), y - y.floor()]
        })
        .collect();
    jit1.copy_from_slice(&moved);
}

/// `BLI_jitterate2`: the same for each axis on its own.
fn jitterate2(jit1: &mut [[f32; 2]], radius: f32) {
    let moved: Vec<[f32; 2]> = jit1
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let mut d = [0.0f32; 2];
            for (j, other) in jit1.iter().enumerate().rev() {
                if i == j {
                    continue;
                }
                for ((d, o), p) in d.iter_mut().zip(other).zip(p) {
                    let mut v = o - p - 1.0;
                    for _ in 0..3 {
                        if v.abs() < radius {
                            *d += v * radius;
                        }
                        v += 1.0;
                    }
                }
            }
            let (x, y) = (p[0] - d[0] / 2.0, p[1] - d[1] / 2.0);
            [x - x.floor(), y - y.floor()]
        })
        .collect();
    jit1.copy_from_slice(&moved);
}

/// `BLI_jitter_init`: `num` well spread points, -0.5..0.5.
#[must_use]
pub fn jitter_init(num: usize) -> Vec<[f32; 2]> {
    let number = num as f32;
    let root = number.sqrt();
    let (rad1, rad2, rad3) = (1.0 / root, 1.0 / number, root / number);
    let mut rng = RandomNumberGenerator::new(31_415_926 + num as u32);
    let mut x = 0.0f32;
    let mut jit: Vec<[f32; 2]> = (0..num)
        .map(|i| {
            let p = [x + rad1 * (0.5 - rng.get_f64()) as f32, i as f32 / number + rad1 * (0.5 - rng.get_f64()) as f32];
            x += rad3;
            x -= x.floor();
            p
        })
        .collect();
    for _ in 0..24 {
        jitterate1(&mut jit, rad1);
        jitterate1(&mut jit, rad1);
        jitterate2(&mut jit, rad2);
    }
    jit.iter().map(|p| [p[0] - 0.5, p[1] - 0.5]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jitter_stays_in_the_square_and_spreads() {
        let j = jitter_init(16);
        assert!(j.iter().flatten().all(|v| (-0.5..=0.5).contains(v)), "{j:?}");
        for (i, a) in j.iter().enumerate() {
            for b in &j[..i] {
                let d = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
                assert!(d > 0.1, "{a:?} and {b:?} are {d} apart");
            }
        }
    }

    #[test]
    fn projection_sizes() {
        // 90 degrees, near 1, far 3.
        let m = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, -2.0, -1.0], [0.0, 0.0, -3.0, 0.0]];
        let [l, r, b, t, n, f] = projmat_dimensions(&m);
        assert_eq!([l, r, b, t, n, f], [-1.0, 1.0, -1.0, 1.0, 1.0, 3.0]);
    }
}
