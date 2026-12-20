// SPDX-FileCopyrightText: 2009-2010 Sony Pictures Imageworks Inc., et al. All Rights Reserved. (BSD-3-Clause).
// SPDX-FileCopyrightText: 2011 Blender Authors (GPL-2.0-or-later).
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later AND BSD-3-Clause
//
// Ported from source/blender/blenlib/intern/noise.cc (v5.3.1).

//! `blender::noise` in the original: hashes of numbers to numbers, and the noise, Voronoi and Gabor
//! textures of node trees made of them, in one to four dimensions.
//!
//! The original writes each function out for every number of dimensions; here they share one, with
//! the steps in the same order, so that the results have the same bits.

use crate::math_base::{clamp_f, compatible_signf, smoothstep, std_max, std_min};
use crate::math_vector::zip2;
use crate::math_vector_types::{VecBase, distance, dot, length, length_squared, normalize};

/// `hash_bit_mix`.
fn mix([mut a, mut b, mut c]: [u32; 3]) -> [u32; 3] {
    let round = |x: u32, y: u32, r: u32| x.wrapping_sub(y) ^ y.rotate_left(r);
    a = round(a, c, 4);
    c = c.wrapping_add(b);
    b = round(b, a, 6);
    a = a.wrapping_add(c);
    c = round(c, b, 8);
    b = b.wrapping_add(a);
    a = round(a, c, 16);
    c = c.wrapping_add(b);
    b = round(b, a, 19);
    a = a.wrapping_add(c);
    c = round(c, b, 4);
    b = b.wrapping_add(a);
    [a, b, c]
}

/// `hash_bit_final`.
fn finish([mut a, mut b, mut c]: [u32; 3]) -> u32 {
    let round = |x: u32, y: u32, r: u32| (x ^ y).wrapping_sub(y.rotate_left(r));
    c = round(c, b, 14);
    a = round(a, c, 11);
    b = round(b, a, 25);
    c = round(c, b, 16);
    a = round(a, c, 4);
    b = round(b, a, 14);
    round(c, b, 24)
}

/// `hash`: of one to four numbers. (More than four are not hashed by the original; they are folded
/// into the last one.)
#[must_use]
pub fn hash<const N: usize>(k: [u32; N]) -> u32 {
    let s = 0xDEAD_BEEF_u32.wrapping_add(((N as u32) << 2) + 13);
    let mut k = k.into_iter();
    let mut next = || s.wrapping_add(k.next().unwrap_or(0));
    let mut abc = [next(), next(), next()];
    if N > 3 {
        abc = mix(abc);
        abc[0] = k.fold(abc[0], u32::wrapping_add);
    }
    finish(abc)
}

/// `hash_float`.
#[must_use]
pub fn hash_float<const N: usize>(k: [f32; N]) -> u32 {
    hash(k.map(f32::to_bits))
}

/// `uint_to_float_01`.
fn to_01(k: u32) -> f32 {
    k as f32 / u32::MAX as f32
}

/// `hash_to_float`: 0 to 1.
#[must_use]
pub fn hash_to_float<const N: usize>(k: [u32; N]) -> f32 {
    to_01(hash(k))
}

/// `hash_float_to_float`: 0 to 1.
#[must_use]
pub fn hash_float_to_float<const N: usize>(k: [f32; N]) -> f32 {
    to_01(hash_float(k))
}

/// `hash_float` of a matrix.
#[must_use]
pub fn hash_float4x4(m: &[[f32; 4]; 4]) -> u32 {
    hash(m.map(hash_float))
}

/// The first four numbers, with zeros after the last.
fn four<T: Copy + Default, const N: usize>(a: [T; N]) -> [T; 4] {
    let mut a = a.into_iter();
    std::array::from_fn(|_| a.next().unwrap_or_default())
}

/// `hash_float_to_float2`.
#[must_use]
pub fn hash_float_to_float2<const N: usize>(k: [f32; N]) -> [f32; 2] {
    let [x, y, z, w] = four(k);
    let second = match N {
        2 => hash_float_to_float([x, y, 1.0]),
        3 => hash_float_to_float([z, x, y]),
        _ => hash_float_to_float([z, x, w, y]),
    };
    [hash_float_to_float(k), second]
}

/// `hash_float_to_float3`.
#[must_use]
pub fn hash_float_to_float3<const N: usize>(k: [f32; N]) -> [f32; 3] {
    let [x, y, z, w] = four(k);
    let [b, c] = match N {
        1 => [1.0, 2.0].map(|i| hash_float_to_float([x, i])),
        2 => [1.0, 2.0].map(|i| hash_float_to_float([x, y, i])),
        3 => [1.0, 2.0].map(|i| hash_float_to_float([x, y, z, i])),
        _ => [[z, x, w, y], [w, z, y, x]].map(hash_float_to_float),
    };
    [hash_float_to_float(k), b, c]
}

/// `hash_float_to_float4`.
#[must_use]
pub fn hash_float_to_float4([x, y, z, w]: [f32; 4]) -> [f32; 4] {
    [[x, y, z, w], [w, x, y, z], [z, w, x, y], [y, z, w, x]].map(hash_float_to_float)
}

/// `hash_pcg2d_i`, `hash_pcg3d_i` and `hash_pcg4d_i`, by how many of the numbers count, then
/// `int_to_float_01`: 0 to 1.
fn hash_ints_01(n: usize, v: [i32; 4]) -> [f32; 4] {
    let [mut x, mut y, mut z, mut w] = v.map(|v| v.wrapping_mul(1_664_525).wrapping_add(1_013_904_223));
    let add = |a: i32, b: i32, c: i32| a.wrapping_add(b.wrapping_mul(c));
    for last in [false, true] {
        match n {
            2 => {
                x = add(x, y, 1_664_525);
                y = add(y, x, 1_664_525);
            }
            3 => {
                x = add(x, y, z);
                y = add(y, z, x);
                z = add(z, x, y);
            }
            _ => {
                x = add(x, y, w);
                y = add(y, z, x);
                z = add(z, x, y);
                w = add(w, y, z);
            }
        }
        if !last {
            [x, y, z, w] = [x, y, z, w].map(|v| v ^ (v >> 16));
        }
    }
    [x, y, z, w].map(|k| (k & 0x7fff_ffff) as f32 * (1.0 / 0x7fff_ffff as f32))
}

/// A whole number as the processor makes it: the smallest one when it doesn't fit.
fn to_int(x: f32) -> i32 {
    if (-2_147_483_648.0..2_147_483_648.0).contains(&x) { x as i32 } else { i32::MIN }
}

/// `mix`: from the first to the second.
fn mix2(v0: f32, v1: f32, x: f32) -> f32 {
    (1.0 - x) * v0 + x * v1
}

/// `mix` of the eight corners of a cube.
fn mix8([v0, v1, v2, v3, v4, v5, v6, v7]: [f32; 8], [x, y, z]: [f32; 3]) -> f32 {
    let (x1, y1, z1) = (1.0 - x, 1.0 - y, 1.0 - z);
    z1 * (y1 * (v0 * x1 + v1 * x) + y * (v2 * x1 + v3 * x)) + z * (y1 * (v4 * x1 + v5 * x) + y * (v6 * x1 + v7 * x))
}

/// `fade`, with the original's steps in double precision.
fn fade(t: f32) -> f32 {
    let d = f64::from(t);
    (f64::from(t * t * t) * (d * (d * 6.0 - 15.0) + 10.0)) as f32
}

/// `noise_grad`.
fn noise_grad<const N: usize>(hash: u32, f: [f32; N]) -> f32 {
    let negate_if = |value: f32, condition: u32| if condition != 0 { -value } else { value };
    let [x, y, z, w] = four(f);
    match N {
        1 => negate_if((1 + (hash & 7)) as f32, hash & 8) * x,
        2 => {
            let (u, v) = if hash & 7 < 4 { (x, y) } else { (y, x) };
            negate_if(u, hash & 1) + negate_if(2.0 * v, hash & 2)
        }
        3 => {
            let h = hash & 15;
            let u = if h < 8 { x } else { y };
            let vt = if h == 12 || h == 14 { x } else { z };
            let v = if h < 4 { y } else { vt };
            negate_if(u, h & 1) + negate_if(v, h & 2)
        }
        _ => {
            let h = hash & 31;
            let u = if h < 24 { x } else { y };
            let v = if h < 16 { y } else { z };
            let s = if h < 8 { z } else { w };
            negate_if(u, h & 1) + negate_if(v, h & 2) + negate_if(s, h & 4)
        }
    }
}

/// `perlin_noise`.
fn perlin_noise<const N: usize>(position: [f32; N]) -> f32 {
    let floor = position.map(f32::floor);
    let cell = floor.map(to_int);
    let f = zip2(position, floor, |p: f32, i: f32| p - i);
    // The corners of the cell: the first component changes the fastest.
    let corners: [f32; 16] = std::array::from_fn(|c| {
        if c >> N != 0 {
            return 0.0;
        }
        let mut bits = c;
        let mut bit = || {
            let b = bits & 1;
            bits >>= 1;
            b == 1
        };
        let corner: [bool; N] = [(); N].map(|()| bit());
        let k = zip2(cell, corner, |i: i32, up: bool| i.wrapping_add(i32::from(up)));
        noise_grad(hash(k.map(i32::cast_unsigned)), zip2(f, corner, |f: f32, up: bool| if up { f - 1.0 } else { f }))
    });
    let [x, y, z, w] = four(f.map(fade));
    let [v0, v1, v2, v3, v4, v5, v6, v7, rest @ ..] = corners;
    match N {
        1 => mix2(v0, v1, x),
        2 => {
            let x1 = 1.0 - x;
            let (near, far) = (v0 * x1 + v1 * x, v2 * x1 + v3 * x);
            ((1.0 - f64::from(y)) * f64::from(near) + f64::from(y * far)) as f32
        }
        3 => mix8([v0, v1, v2, v3, v4, v5, v6, v7], [x, y, z]),
        _ => mix2(mix8([v0, v1, v2, v3, v4, v5, v6, v7], [x, y, z]), mix8(rest, [x, y, z]), w),
    }
}

/// `perlin_signed`: about -1 to 1, in one to four dimensions. It repeats every 100,000.
#[must_use]
pub fn perlin_signed<const N: usize>(position: [f32; N]) -> f32 {
    let position = position.map(|p| p % 100_000.0 + 0.5 * f32::from(u8::from(p.abs() >= 1_000_000.0)));
    let scale = match N {
        1 => 0.25,
        2 => 0.6616,
        3 => 0.982,
        _ => 0.8344,
    };
    perlin_noise(position) * scale
}

/// `perlin`: about 0 to 1.
#[must_use]
pub fn perlin<const N: usize>(position: [f32; N]) -> f32 {
    perlin_signed(position) / 2.0 + 0.5
}

/// How [`perlin_fractal_distorted`] adds the octaves (`NOISE_SHD_PERLIN_*`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PerlinType {
    Multifractal = 0,
    #[default]
    Fbm = 1,
    HybridMultifractal = 2,
    RidgedMultifractal = 3,
    HeteroTerrain = 4,
}

/// The settings of the noise texture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PerlinParams {
    /// How many octaves come after the first; the fraction is the part of the last one.
    pub detail: f32,
    pub roughness: f32,
    pub lacunarity: f32,
    pub offset: f32,
    pub gain: f32,
    pub distortion: f32,
    pub kind: PerlinType,
    pub normalize: bool,
}

/// `perlin_fbm`.
#[must_use]
pub fn perlin_fbm<const N: usize>(p: [f32; N], detail: f32, roughness: f32, lacunarity: f32, normalize: bool) -> f32 {
    let (mut fscale, mut amp, mut maxamp, mut sum) = (1.0, 1.0, 0.0, 0.0);
    for _ in 0..=detail as i32 {
        sum += perlin_signed(p.map(|x| fscale * x)) * amp;
        maxamp += amp;
        amp *= roughness;
        fscale *= lacunarity;
    }
    let rmd = detail - detail.floor();
    let normalized = |sum: f32, maxamp: f32| 0.5 * sum / maxamp + 0.5;
    if rmd != 0.0 {
        let sum2 = sum + perlin_signed(p.map(|x| fscale * x)) * amp;
        return if normalize {
            mix2(normalized(sum, maxamp), normalized(sum2, maxamp + amp), rmd)
        } else {
            mix2(sum, sum2, rmd)
        };
    }
    if normalize { normalized(sum, maxamp) } else { sum }
}

/// `perlin_select`: the octaves added the way `kind` says, without the distortion.
#[must_use]
pub fn perlin_select<const N: usize>(p: [f32; N], params: &PerlinParams) -> f32 {
    let &PerlinParams { detail, roughness, lacunarity, offset, gain, kind, normalize, .. } = params;
    let mut p = VecBase(p);
    let octaves = detail as i32;
    let rmd = detail - detail.floor();
    match kind {
        PerlinType::Fbm => perlin_fbm(p.0, detail, roughness, lacunarity, normalize),
        // `perlin_multi_fractal`.
        PerlinType::Multifractal => {
            let (mut value, mut pwr) = (1.0, 1.0);
            for _ in 0..=octaves {
                value *= pwr * perlin_signed(p.0) + 1.0;
                pwr *= roughness;
                p *= lacunarity;
            }
            if rmd != 0.0 {
                value *= rmd * pwr * perlin_signed(p.0) + 1.0;
            }
            value
        }
        // `perlin_hetero_terrain`.
        PerlinType::HeteroTerrain => {
            let mut pwr = roughness;
            let mut value = offset + perlin_signed(p.0);
            p *= lacunarity;
            for _ in 1..=octaves {
                let increment = (perlin_signed(p.0) + offset) * pwr * value;
                value += increment;
                pwr *= roughness;
                p *= lacunarity;
            }
            if rmd != 0.0 {
                let increment = (perlin_signed(p.0) + offset) * pwr * value;
                value += rmd * increment;
            }
            value
        }
        // `perlin_hybrid_multi_fractal`.
        PerlinType::HybridMultifractal => {
            let (mut pwr, mut value, mut weight) = (1.0, 0.0, 1.0);
            for _ in 0..=octaves {
                if !(weight > 0.001) {
                    break;
                }
                weight = std_min(weight, 1.0);
                let signal = (perlin_signed(p.0) + offset) * pwr;
                pwr *= roughness;
                value += weight * signal;
                weight *= gain * signal;
                p *= lacunarity;
            }
            if rmd != 0.0 && weight > 0.001 {
                weight = std_min(weight, 1.0);
                let signal = (perlin_signed(p.0) + offset) * pwr;
                value += rmd * weight * signal;
            }
            value
        }
        // `perlin_ridged_multi_fractal`.
        PerlinType::RidgedMultifractal => {
            let mut pwr = roughness;
            let squared = |p: VecBase<f32, N>| {
                let signal = offset - perlin_signed(p.0).abs();
                signal * signal
            };
            let mut signal = squared(p);
            let mut value = signal;
            for _ in 1..=octaves {
                p *= lacunarity;
                let weight = clamp_f(signal * gain, 0.0, 1.0);
                signal = squared(p) * weight;
                value += signal * pwr;
                pwr *= roughness;
            }
            value
        }
    }
}

/// `random_float_offset` to `random_float4_offset`: far enough away to look unrelated.
fn random_offset<const N: usize>(seed: f32) -> VecBase<f32, N> {
    let mut i = 0.0;
    VecBase([(); N].map(|()| {
        let hash = if N == 1 { hash_float_to_float([seed]) } else { hash_float_to_float([seed, i]) };
        i += 1.0;
        100.0 + hash * 100.0
    }))
}

/// `position` moved by noise (`perlin_distortion`).
fn distorted<const N: usize>(position: [f32; N], strength: f32) -> VecBase<f32, N> {
    let p = VecBase(position);
    let mut seed = 0.0;
    let moved = [(); N].map(|()| {
        let by = perlin_signed((p + random_offset(seed)).0) * strength;
        seed += 1.0;
        by
    });
    p + VecBase(moved)
}

/// `perlin_fractal_distorted`: the noise texture's value.
#[must_use]
pub fn perlin_fractal_distorted<const N: usize>(position: [f32; N], params: &PerlinParams) -> f32 {
    perlin_select(distorted(position, params.distortion).0, params)
}

/// `perlin_float3_fractal_distorted`: the noise texture's colour, the value first.
#[must_use]
pub fn perlin_float3_fractal_distorted<const N: usize>(position: [f32; N], params: &PerlinParams) -> [f32; 3] {
    let p = distorted(position, params.distortion);
    let at = |seed: f32| perlin_select((p + random_offset(seed)).0, params);
    [perlin_select(p.0, params), at(N as f32), at(N as f32 + 1.0)]
}

/// `NOISE_SHD_VORONOI_F1` and on: what of the points around is looked at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VoronoiFeature {
    /// The nearest point.
    #[default]
    F1 = 0,
    /// The next one.
    F2 = 1,
    /// The nearest, without edges.
    SmoothF1 = 2,
    DistanceToEdge = 3,
    NSphereRadius = 4,
}

/// `NOISE_SHD_VORONOI_EUCLIDEAN` and on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VoronoiMetric {
    #[default]
    Euclidean = 0,
    Manhattan = 1,
    Chebychev = 2,
    Minkowski = 3,
}

/// `VoronoiParams`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VoronoiParams {
    pub scale: f32,
    pub detail: f32,
    pub roughness: f32,
    pub lacunarity: f32,
    pub smoothness: f32,
    pub exponent: f32,
    /// 0 to 1: how far from a grid the points are.
    pub randomness: f32,
    pub max_distance: f32,
    pub normalize: bool,
    pub feature: VoronoiFeature,
    pub metric: VoronoiMetric,
}

/// `VoronoiOutput`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VoronoiOutput {
    pub distance: f32,
    pub color: [f32; 3],
    /// The point: in one dimension the last number, else the first ones.
    pub position: [f32; 4],
}

/// `voronoi_distance`.
#[must_use]
pub fn voronoi_distance<const N: usize>(a: [f32; N], b: [f32; N], params: &VoronoiParams) -> f32 {
    let parts = zip2(a, b, |a: f32, b: f32| (a - b).abs());
    if N == 1 {
        return parts.iter().sum();
    }
    let sum = |parts: [f32; N]| parts.into_iter().reduce(|s, x| s + x).unwrap_or(0.0);
    match params.metric {
        VoronoiMetric::Euclidean => distance(a, b),
        VoronoiMetric::Manhattan => sum(parts),
        VoronoiMetric::Chebychev => parts.into_iter().reduce(std_max).unwrap_or(0.0),
        VoronoiMetric::Minkowski => sum(parts.map(|x| x.powf(params.exponent))).powf(1.0 / params.exponent),
    }
}

/// The cell a place is in and the points of the cells around it.
struct Cells<const N: usize> {
    /// The cell, as floats and as whole numbers.
    cell: VecBase<f32, N>,
    cell_i: [i32; N],
    /// The place within the cell.
    local: VecBase<f32, N>,
    randomness: f32,
}

impl<const N: usize> Cells<N> {
    fn new(coord: VecBase<f32, N>, params: &VoronoiParams) -> Self {
        let cell = coord.map(f32::floor);
        Cells { cell, cell_i: cell.0.map(to_int), local: coord - cell, randomness: params.randomness }
    }

    /// The cells up to `reach` away: the first component changes the fastest.
    fn around(reach: i32) -> impl Iterator<Item = [i32; N]> {
        let width = 2 * reach + 1;
        (0..width.pow(N as u32)).map(move |mut n| {
            [(); N].map(|()| {
                let i = n % width - reach;
                n /= width;
                i
            })
        })
    }

    fn cell_at(&self, offset: [i32; N]) -> [i32; N] {
        zip2(self.cell_i, offset, i32::wrapping_add)
    }

    fn cell_1d(&self, offset: [i32; N]) -> f32 {
        let [cell, ..] = four(self.cell.0);
        let [offset, ..] = four(offset);
        cell + offset as f32
    }

    /// The point of the cell at `offset`, counted from the place's cell.
    fn point(&self, offset: [i32; N]) -> VecBase<f32, N> {
        let random = if N == 1 {
            [hash_float_to_float([self.cell_1d(offset)]); N]
        } else {
            let mut hash = hash_ints_01(N, four(self.cell_at(offset))).into_iter();
            [(); N].map(|()| hash.next().unwrap_or(0.0))
        };
        VecBase(offset.map(|i| i as f32)) + VecBase(random) * self.randomness
    }

    /// The colour of that cell.
    fn color(&self, offset: [i32; N]) -> [f32; 3] {
        if N == 1 {
            return hash_float_to_float3([self.cell_1d(offset)]);
        }
        let [r, g, b, _] = hash_ints_01(N.max(3), four(self.cell_at(offset)));
        [r, g, b]
    }

    /// `voronoi_position` of a point counted from the cell.
    fn position(&self, point: VecBase<f32, N>) -> [f32; 4] {
        let [x, y, z, w] = four((self.cell + point).0);
        if N == 1 { [0.0, 0.0, 0.0, x] } else { [x, y, z, w] }
    }
}

/// `voronoi_f1`.
fn voronoi_f1<const N: usize>(params: &VoronoiParams, coord: VecBase<f32, N>) -> VoronoiOutput {
    let cells = Cells::new(coord, params);
    let local = cells.local.0;
    let mut best = (f32::MAX, [0; N], VecBase([0.0; N]));
    for offset in Cells::around(1) {
        let point = cells.point(offset);
        // `voronoi_distance_bound`.
        let distance = if N > 1 && params.metric == VoronoiMetric::Euclidean {
            length_squared((point - cells.local).0)
        } else {
            voronoi_distance(point.0, local, params)
        };
        if distance < best.0 {
            best = (distance, offset, point);
        }
    }
    let (_, offset, point) = best;
    VoronoiOutput {
        distance: voronoi_distance(point.0, local, params),
        color: cells.color(offset),
        position: cells.position(point),
    }
}

/// `voronoi_smooth_f1`.
fn voronoi_smooth_f1<const N: usize>(
    params: &VoronoiParams,
    coord: VecBase<f32, N>,
    calc_color: bool,
) -> VoronoiOutput {
    let cells = Cells::new(coord, params);
    let smoothness = params.smoothness;
    let (mut distance, mut color, mut position) = (0.0, [0.0; 3], [0.0; N]);
    let mut first = true;
    for offset in Cells::around(2) {
        let point = cells.point(offset);
        let to_point = voronoi_distance(point.0, cells.local.0, params);
        let h = if first { 1.0 } else { smoothstep(0.0, 1.0, 0.5 + 0.5 * (distance - to_point) / smoothness) };
        first = false;
        let mut correction = smoothness * h * (1.0 - h);
        distance = mix2(distance, to_point, h) - correction;
        correction /= 1.0 + 3.0 * smoothness;
        if calc_color {
            color = zip2(color, cells.color(offset), |a: f32, b: f32| mix2(a, b, h) - correction);
        }
        position = zip2(position, point.0, |a: f32, b: f32| mix2(a, b, h) - correction);
    }
    VoronoiOutput { distance, color, position: cells.position(VecBase(position)) }
}

/// `voronoi_f2`.
fn voronoi_f2<const N: usize>(params: &VoronoiParams, coord: VecBase<f32, N>) -> VoronoiOutput {
    let cells = Cells::new(coord, params);
    let nothing = (f32::MAX, [0; N], VecBase([0.0; N]));
    let (mut first, mut second) = (nothing, nothing);
    for offset in Cells::around(1) {
        let point = cells.point(offset);
        let found = (voronoi_distance(point.0, cells.local.0, params), offset, point);
        if found.0 < first.0 {
            second = std::mem::replace(&mut first, found);
        } else if found.0 < second.0 {
            second = found;
        }
    }
    let (distance, offset, point) = second;
    VoronoiOutput { distance, color: cells.color(offset), position: cells.position(point) }
}

/// `voronoi_distance_to_edge`.
#[must_use]
pub fn voronoi_distance_to_edge<const N: usize>(params: &VoronoiParams, coord: [f32; N]) -> f32 {
    let cells = Cells::new(VecBase(coord), params);
    if N == 1 {
        let point = |i: i32| four(cells.point([i; N]).0)[0];
        let local = four(cells.local.0)[0];
        let [left, right] = [-1, 1].map(|i| ((point(0) + point(i)) / 2.0 - local).abs());
        return std_min(left, right);
    }
    let mut closest = (f32::MAX, VecBase([0.0; N]));
    for offset in Cells::around(1) {
        let to_point = cells.point(offset) - cells.local;
        let distance = length_squared(to_point.0);
        if distance < closest.0 {
            closest = (distance, to_point);
        }
    }
    let mut min_distance = f32::MAX;
    for offset in Cells::around(1) {
        let to_point = cells.point(offset) - cells.local;
        let perpendicular = to_point - closest.1;
        if length_squared(perpendicular.0) > 0.0001 {
            let to_edge = dot(((closest.1 + to_point) / 2.0).0, normalize(perpendicular.0));
            min_distance = std_min(min_distance, to_edge);
        }
    }
    min_distance
}

/// `voronoi_n_sphere_radius`: half the way from the nearest point to the one nearest to that.
#[must_use]
pub fn voronoi_n_sphere_radius<const N: usize>(params: &VoronoiParams, coord: [f32; N]) -> f32 {
    let cells = Cells::new(VecBase(coord), params);
    let measure = |v: VecBase<f32, N>| if N == 1 { four(v.0)[0].abs() } else { length_squared(v.0) };
    let mut closest = (f32::MAX, [0; N], VecBase([0.0; N]));
    for offset in Cells::around(1) {
        let point = cells.point(offset);
        let distance = measure(point - cells.local);
        if distance < closest.0 {
            closest = (distance, offset, point);
        }
    }
    let (_, closest_offset, closest) = closest;
    let mut next = (f32::MAX, VecBase([0.0; N]));
    for offset in Cells::around(1) {
        if offset == [0; N] {
            continue;
        }
        let point = cells.point(zip2(offset, closest_offset, |a: i32, b: i32| a + b));
        let distance = measure(closest - point);
        if distance < next.0 {
            next = (distance, point);
        }
    }
    if N == 1 { four((next.1 - closest).0)[0].abs() / 2.0 } else { distance(next.1.0, closest.0) / 2.0 }
}

/// `fractal_voronoi_x_fx`: octaves of the nearest point, the next one, or the nearest without edges.
#[must_use]
pub fn fractal_voronoi_x_fx<const N: usize>(
    params: &VoronoiParams,
    coord: [f32; N],
    calc_color: bool,
) -> VoronoiOutput {
    let (mut amplitude, mut max_amplitude, mut scale) = (1.0, 0.0, 1.0);
    let mut output = VoronoiOutput::default();
    let zero_input = params.detail == 0.0 || params.roughness == 0.0;
    let mut i = 0.0;
    while i <= params.detail.ceil() {
        let coord = VecBase(coord) * scale;
        let octave = match params.feature {
            VoronoiFeature::F2 => voronoi_f2(params, coord),
            VoronoiFeature::SmoothF1 if params.smoothness != 0.0 => voronoi_smooth_f1(params, coord, calc_color),
            _ => voronoi_f1(params, coord),
        };
        if zero_input {
            max_amplitude = 1.0;
            output = octave;
            break;
        }
        let distance = output.distance + octave.distance * amplitude;
        let color = zip2(output.color, octave.color, |sum: f32, c: f32| sum + c * amplitude);
        let position = zip2(output.position, octave.position, |p: f32, o: f32| mix2(p, o / scale, amplitude));
        if i <= params.detail {
            max_amplitude += amplitude;
            output = VoronoiOutput { distance, color, position };
            scale *= params.lacunarity;
            amplitude *= params.roughness;
        } else {
            let remainder = params.detail - params.detail.floor();
            if remainder != 0.0 {
                let mix = |a: f32, b: f32| mix2(a, b, remainder);
                max_amplitude = mix(max_amplitude, max_amplitude + amplitude);
                output = VoronoiOutput {
                    distance: mix(output.distance, distance),
                    color: zip2(output.color, color, mix),
                    position: zip2(output.position, position, mix),
                };
            }
        }
        i += 1.0;
    }
    if params.normalize {
        output.distance /= max_amplitude * params.max_distance;
        output.color = output.color.map(|c| c / max_amplitude);
    }
    output.position = if params.scale == 0.0 { [0.0; 4] } else { output.position.map(|p| p / params.scale) };
    output
}

/// `fractal_voronoi_distance_to_edge`.
#[must_use]
pub fn fractal_voronoi_distance_to_edge<const N: usize>(params: &VoronoiParams, coord: [f32; N]) -> f32 {
    let (mut amplitude, mut max_amplitude, mut scale, mut distance) = (1.0, params.max_distance, 1.0, 8.0);
    let zero_input = params.detail == 0.0 || params.roughness == 0.0;
    let mut i = 0.0;
    while i <= params.detail.ceil() {
        let octave = voronoi_distance_to_edge(params, coord.map(|x| x * scale));
        if zero_input {
            distance = octave;
            break;
        }
        let lerp_amplitude = mix2(max_amplitude, params.max_distance / scale, amplitude);
        let lerp_distance = mix2(distance, std_min(distance, octave / scale), amplitude);
        if i <= params.detail {
            (max_amplitude, distance) = (lerp_amplitude, lerp_distance);
            scale *= params.lacunarity;
            amplitude *= params.roughness;
        } else {
            let remainder = params.detail - params.detail.floor();
            if remainder != 0.0 {
                max_amplitude = mix2(max_amplitude, lerp_amplitude, remainder);
                distance = mix2(distance, std_min(distance, lerp_distance), remainder);
            }
        }
        i += 1.0;
    }
    if params.normalize { distance / max_amplitude } else { distance }
}

/// `gabor_impulses_count`.
const GABOR_IMPULSES: u8 = 8;

/// `compute_2d_gabor_kernel` and `compute_3d_gabor_kernel`: a wave within a bump.
fn gabor_kernel<const N: usize>(position: [f32; N], frequency: f32, orientation: [f32; N]) -> VecBase<f32, 2> {
    use std::f64::consts::PI;
    let distance_squared = f64::from(length_squared(position));
    let hann_window = (0.5 + 0.5 * (PI * distance_squared).cos()) as f32;
    let gaussian = (-PI * distance_squared).exp() as f32;
    let frequency_vector = orientation.map(|x| frequency * x);
    let angle = (2.0 * PI * f64::from(dot(position, frequency_vector))) as f32;
    VecBase([angle.cos(), angle.sin()]) * (gaussian * hann_window)
}

/// `compute_2d_gabor_noise` and `compute_3d_gabor_noise`. `seed` hashes a cell and a number: the
/// direction there, where the bump is and how much it counts.
fn gabor_noise<const N: usize>(
    coordinates: [f32; N],
    frequency: f32,
    seed: impl Fn([f32; N], [f32; 3]) -> ([f32; N], [f32; N], f32),
) -> VecBase<f32, 2> {
    let coordinates = VecBase(coordinates);
    let cell = coordinates.map(f32::floor);
    let local = coordinates - cell;
    let mut sum = VecBase([0.0; 2]);
    for offset in Cells::<N>::around(1) {
        let offset = VecBase(offset.map(|i| i as f32));
        let (at, position) = (cell + offset, local - offset);
        let mut noise = VecBase([0.0; 2]);
        for i in 0..GABOR_IMPULSES {
            let seeds = [0, 1, 2].map(|k| f32::from(i * 3 + k));
            let (orientation, center, random) = seed(at.0, seeds);
            let in_kernel = (position - VecBase(center)).0;
            if length_squared(in_kernel) >= 1.0 {
                continue;
            }
            let weight = if random < 0.5 { -1.0 } else { 1.0 };
            noise += gabor_kernel(in_kernel, frequency, orientation) * weight;
        }
        sum += noise;
    }
    sum
}

/// What the Gabor texture gives.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GaborOutput {
    pub value: f32,
    pub phase: f32,
    pub intensity: f32,
}

/// The end of `gabor`.
fn gabor_output(VecBase([x, y]): VecBase<f32, 2>, standard_deviation: f32) -> GaborOutput {
    use std::f64::consts::PI;
    let normalization = 6.0 * standard_deviation;
    GaborOutput {
        value: (y / normalization) * 0.5 + 0.5,
        phase: ((f64::from(y.atan2(x)) + PI) / (2.0 * PI)) as f32,
        intensity: length([x, y]) / normalization,
    }
}

/// `gabor` in the plane, with its waves' direction as an angle.
#[must_use]
pub fn gabor_2d(coordinates: [f32; 2], scale: f32, frequency: f32, anisotropy: f32, orientation: f32) -> GaborOutput {
    let isotropy = 1.0 - clamp_f(anisotropy, 0.0, 1.0);
    let seed = |[x, y]: [f32; 2], [a, b, c]: [f32; 3]| {
        let random = (f64::from(hash_float_to_float([x, y, a]) - 0.5) * std::f64::consts::PI) as f32;
        let angle = orientation + random * isotropy;
        ([angle.cos(), angle.sin()], hash_float_to_float2([x, y, b]), hash_float_to_float([x, y, c]))
    };
    let phasor = gabor_noise(coordinates.map(|x| x * scale), std_max(0.001, frequency), seed);
    // `compute_2d_gabor_standard_deviation`.
    gabor_output(phasor, (f32::from(GABOR_IMPULSES) * 0.5 * 0.25).sqrt())
}

/// `gabor` in space.
#[must_use]
pub fn gabor_3d(
    coordinates: [f32; 3],
    scale: f32,
    frequency: f32,
    anisotropy: f32,
    orientation: [f32; 3],
) -> GaborOutput {
    let isotropy = 1.0 - clamp_f(anisotropy, 0.0, 1.0);
    let base = normalize(orientation);
    // `compute_3d_orientation`.
    let direction = |seed: [f32; 4]| {
        let [x, y, z] = base;
        if isotropy == 0.0 {
            return base;
        }
        let [a, b] = hash_float_to_float2(seed).map(|r| (f64::from(r) * std::f64::consts::PI) as f32);
        let inclination = z.acos() + a * isotropy;
        let azimuth = compatible_signf(y) * (x / length([x, y])).acos() + b * isotropy;
        [inclination.sin() * azimuth.cos(), inclination.sin() * azimuth.sin(), inclination.cos()]
    };
    let seed = |[x, y, z]: [f32; 3], [a, b, c]: [f32; 3]| {
        (direction([x, y, z, a]), hash_float_to_float3([x, y, z, b]), hash_float_to_float([x, y, z, c]))
    };
    let phasor = gabor_noise(coordinates.map(|x| x * scale), std_max(0.001, frequency), seed);
    // `compute_3d_gabor_standard_deviation`.
    let integral_of_gabor_squared = (1.0 / (4.0 * std::f64::consts::SQRT_2)) as f32;
    gabor_output(phasor, (f32::from(GABOR_IMPULSES) * 0.5 * integral_of_gabor_squared).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two and three numbers hash as `BLI_hash_int_2d` and `_3d`.
    #[test]
    fn the_same_hash_as_the_c_side() {
        for i in 0..100u32 {
            let (a, b, c) = (i.wrapping_mul(77_777), i * 3, !i);
            assert_eq!(hash([a, b]), crate::hash::hash_int_2d(a, b));
            assert_eq!(hash([a, b, c]), crate::hash::hash_int_3d(a, b, c));
            assert!((0.0..=1.0).contains(&hash_float_to_float([a as f32, 0.5, -1.0, b as f32])));
        }
    }

    /// Whatever comes in, something comes out: no endless loops, no overflow.
    #[test]
    fn strange_places_are_survived() {
        for x in [0.0, -0.0, 1e9, -3e9, 1e30, f32::MAX, f32::INFINITY, f32::NAN, 1e-40] {
            let p = [x, -x, x * 0.5, 1.0];
            let _ = perlin_float3_fractal_distorted(p, &PerlinParams { detail: 2.5, ..Default::default() });
            for feature in [VoronoiFeature::F1, VoronoiFeature::F2, VoronoiFeature::SmoothF1] {
                let params =
                    VoronoiParams { feature, detail: 1.5, roughness: 0.5, smoothness: 0.5, ..Default::default() };
                let _ = fractal_voronoi_x_fx(&params, p, true);
            }
            let _ = (fractal_voronoi_distance_to_edge(&Default::default(), p), gabor_3d([x; 3], 1.0, x, 0.5, [x; 3]));
        }
    }

    /// The noise has no steps between cells, and is where it should be.
    #[test]
    fn noise_is_smooth_and_in_range() {
        let (mut low, mut high, mut last) = (1.0_f32, 0.0_f32, None::<f32>);
        for i in 0..20_000 {
            let v = perlin([i as f32 * 0.01, 3.7, -1.2]);
            assert!(last.is_none_or(|l| (l - v).abs() < 0.03), "{i}");
            (low, high, last) = (low.min(v), high.max(v), Some(v));
        }
        assert!(low > 0.0 && low < 0.2 && high < 1.0 && high > 0.8, "{low} {high}");
    }
}
