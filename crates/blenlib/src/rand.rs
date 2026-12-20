// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/rand.cc, BLI_rand.hh and the permutation table of
// intern/noise_c.cc (v5.3.1).

//! Random numbers: the same seed gives the original's sequence, bit for bit (files rely on it:
//! a particle system stores its seed, not its particles).

use crate::Float3;
use crate::math_base::fractf;
use std::f64::consts::PI;

/// The first half of `BLI_noise_hash_uchar_512`; the second half repeats it.
#[rustfmt::skip]
const HASH_UCHAR: [u8; 256] = [
    0xA2, 0xA0, 0x19, 0x3B, 0xF8, 0xEB, 0xAA, 0xEE, 0xF3, 0x1C, 0x67, 0x28, 0x1D, 0xED, 0x00, 0xDE,
    0x95, 0x2E, 0xDC, 0x3F, 0x3A, 0x82, 0x35, 0x4D, 0x6C, 0xBA, 0x36, 0xD0, 0xF6, 0x0C, 0x79, 0x32,
    0xD1, 0x59, 0xF4, 0x08, 0x8B, 0x63, 0x89, 0x2F, 0xB8, 0xB4, 0x97, 0x83, 0xF2, 0x8F, 0x18, 0xC7,
    0x51, 0x14, 0x65, 0x87, 0x48, 0x20, 0x42, 0xA8, 0x80, 0xB5, 0x40, 0x13, 0xB2, 0x22, 0x7E, 0x57,
    0xBC, 0x7F, 0x6B, 0x9D, 0x86, 0x4C, 0xC8, 0xDB, 0x7C, 0xD5, 0x25, 0x4E, 0x5A, 0x55, 0x74, 0x50,
    0xCD, 0xB3, 0x7A, 0xBB, 0xC3, 0xCB, 0xB6, 0xE2, 0xE4, 0xEC, 0xFD, 0x98, 0x0B, 0x96, 0xD3, 0x9E,
    0x5C, 0xA1, 0x64, 0xF1, 0x81, 0x61, 0xE1, 0xC4, 0x24, 0x72, 0x49, 0x8C, 0x90, 0x4B, 0x84, 0x34,
    0x38, 0xAB, 0x78, 0xCA, 0x1F, 0x01, 0xD7, 0x93, 0x11, 0xC1, 0x58, 0xA9, 0x31, 0xF9, 0x44, 0x6D,
    0xBF, 0x33, 0x9C, 0x5F, 0x09, 0x94, 0xA3, 0x85, 0x06, 0xC6, 0x9A, 0x1E, 0x7B, 0x46, 0x15, 0x30,
    0x27, 0x2B, 0x1B, 0x71, 0x3C, 0x5B, 0xD6, 0x6F, 0x62, 0xAC, 0x4F, 0xC2, 0xC0, 0x0E, 0xB1, 0x23,
    0xA7, 0xDF, 0x47, 0xB0, 0x77, 0x69, 0x05, 0xE9, 0xE6, 0xE7, 0x76, 0x73, 0x0F, 0xFE, 0x6E, 0x9B,
    0x56, 0xEF, 0x12, 0xA5, 0x37, 0xFC, 0xAE, 0xD9, 0x03, 0x8E, 0xDD, 0x10, 0xB9, 0xCE, 0xC9, 0x8D,
    0xDA, 0x2A, 0xBD, 0x68, 0x17, 0x9F, 0xBE, 0xD4, 0x0A, 0xCC, 0xD2, 0xE8, 0x43, 0x3D, 0x70, 0xB7,
    0x02, 0x7D, 0x99, 0xD8, 0x0D, 0x60, 0x8A, 0x04, 0x2C, 0x3E, 0x92, 0xE5, 0xAF, 0x53, 0x07, 0xE0,
    0x29, 0xA6, 0xC5, 0xE3, 0xF5, 0xF7, 0x4A, 0x41, 0x26, 0x6A, 0x16, 0x5E, 0x52, 0x2D, 0x21, 0xAD,
    0xF0, 0x91, 0xFF, 0xEA, 0x54, 0xFA, 0x66, 0x1A, 0x45, 0x39, 0xCF, 0x75, 0xA4, 0x88, 0xFB, 0x5D,
];

/// `RandomNumberGenerator`: the linear congruential generator of `drand48`. The C side's `RNG` is
/// the same one.
#[derive(Clone, Copy, Debug)]
pub struct RandomNumberGenerator {
    x: u64,
}

impl RandomNumberGenerator {
    /// `BLI_rng_new`.
    #[must_use]
    pub fn new(seed: u32) -> Self {
        Self { x: (u64::from(seed) << 16) | 0x330E }
    }

    /// `BLI_rng_new_srandom`, `seed_random`: for seeds that are close together.
    #[must_use]
    pub fn new_srandom(seed: u32) -> Self {
        let hash = |s: u32| HASH_UCHAR.get((s & 255) as usize).map_or(0, |&h| u32::from(h));
        let mut rng = Self::new(seed.wrapping_add(hash(seed)));
        for _ in 0..2 {
            let seed = rng.get_u32();
            rng = Self::new(seed.wrapping_add(hash(seed)));
        }
        rng
    }

    fn step(&mut self) {
        self.x = 0x5_DEEC_E66D_u64.wrapping_mul(self.x).wrapping_add(0xB) & 0xFFFF_FFFF_FFFF;
    }

    /// `get_uint32`: 31 random bits.
    pub fn get_u32(&mut self) -> u32 {
        self.step();
        (self.x >> 17) as u32
    }

    /// `get_int32`, `BLI_rng_get_int`: 0 and up.
    pub fn get_i32(&mut self) -> i32 {
        self.get_u32().cast_signed()
    }

    /// `get_uint64`.
    pub fn get_u64(&mut self) -> u64 {
        (u64::from(self.get_u32()) << 32) | u64::from(self.get_u32())
    }

    /// `get_int32(max_exclusive)` (0 when there is nothing to choose from).
    pub fn get_i32_below(&mut self, max_exclusive: i32) -> i32 {
        self.get_i32().checked_rem(max_exclusive).unwrap_or(0)
    }

    /// `get_double`: 0 to 1, without 1.
    pub fn get_f64(&mut self) -> f64 {
        f64::from(self.get_i32()) / f64::from(0x8000_0000_u32)
    }

    /// `get_float`: 0 to 1 (1 itself can come out, by rounding).
    pub fn get_f32(&mut self) -> f32 {
        self.get_i32() as f32 / 0x8000_0000_u32 as f32
    }

    /// `BLI_rng_shuffle_array`, the C side's way.
    pub fn shuffle_array<T>(&mut self, values: &mut [T]) {
        let n = values.len() as u32;
        if n <= 1 {
            return;
        }
        for i in (0..n).rev() {
            let j = self.get_u32() % n;
            values.swap(i as usize, j as usize);
        }
    }

    /// `shuffle`, the C++ side's way: other results than [`Self::shuffle_array`].
    pub fn shuffle<T>(&mut self, values: &mut [T]) {
        for i in (2..values.len()).rev() {
            let j = self.get_i32_below(i as i32);
            values.swap(i, j as usize);
        }
    }

    /// `get_barycentric_coordinates`: evenly spread over a triangle.
    pub fn get_barycentric_coordinates(&mut self) -> Float3 {
        let (mut rand1, mut rand2) = (self.get_f32(), self.get_f32());
        if rand1 + rand2 > 1.0 {
            (rand1, rand2) = (1.0 - rand1, 1.0 - rand2);
        }
        [rand1, rand2, 1.0 - rand1 - rand2]
    }

    /// `round_probabilistic`: up or down, so that the mean is right.
    pub fn round_probabilistic(&mut self, x: f32) -> i32 {
        let round_up = fractf(x) > self.get_f32();
        x as i32 + i32::from(round_up)
    }

    /// `get_unit_float2`.
    pub fn get_unit_float2(&mut self) -> [f32; 2] {
        let a = (PI * 2.0) as f32 * self.get_f32();
        [a.cos(), a.sin()]
    }

    /// `get_unit_float3`: evenly spread over the sphere.
    pub fn get_unit_float3(&mut self) -> Float3 {
        let z = (2.0 * self.get_f32()) - 1.0;
        let r = 1.0 - z * z;
        if r > 0.0 {
            let a = (PI * 2.0) as f32 * self.get_f32();
            let r = r.sqrt();
            [r * a.cos(), r * a.sin(), z]
        } else {
            [0.0, 0.0, 1.0]
        }
    }

    /// `get_triangle_sample`, `get_triangle_sample_3d`.
    pub fn get_triangle_sample<const N: usize>(&mut self, v1: [f32; N], v2: [f32; N], v3: [f32; N]) -> [f32; N] {
        let (mut u, mut v) = (self.get_f32(), self.get_f32());
        if u + v > 1.0 {
            (u, v) = (1.0 - u, 1.0 - v);
        }
        crate::math_vector::zip3(v1, v2, v3, |a, b, c| (a + (b - a) * u) + (c - a) * v)
    }

    /// `get_bytes`.
    pub fn get_bytes(&mut self, bytes: &mut [u8]) {
        // Whole steps of 6 bytes; the rest (or a short request) doesn't step on.
        let whole = if bytes.len() > 6 { bytes.len() / 6 * 6 } else { 0 };
        for (i, chunk) in bytes.chunks_mut(6).enumerate() {
            for (b, x) in chunk.iter_mut().zip(self.x.to_le_bytes()) {
                *b = x;
            }
            if i * 6 < whole {
                self.step();
            }
        }
    }

    /// `skip`.
    pub fn skip(&mut self, n: usize) {
        (0..n).for_each(|_| self.step());
    }
}

/// `BLI_hash_frand`.
#[must_use]
pub fn hash_frand(seed: u32) -> f32 {
    RandomNumberGenerator::new_srandom(seed).get_f32()
}

/// `BLI_array_randomize`.
pub fn array_randomize<T>(data: &mut [T], seed: u32) {
    RandomNumberGenerator::new(seed).shuffle_array(data);
}

/// `halton_ex`: the next number of a Halton sequence.
fn halton_ex(invprime: f64, offset: &mut f64) -> f64 {
    let e = ((1.0 - *offset) - 1e-10).abs();
    if invprime >= e {
        let mut h = invprime;
        let mut lasth;
        loop {
            lasth = h;
            h *= invprime;
            if h < e {
                break;
            }
        }
        *offset += (lasth + h) - 1.0;
    } else {
        *offset += invprime;
    }
    *offset
}

/// `BLI_halton_1d`, `BLI_halton_2d`, `BLI_halton_3d`: the `n`th point after `offset`.
#[must_use]
pub fn halton<const N: usize>(prime: [u32; N], offset: [f64; N], n: usize) -> [f64; N] {
    crate::math_vector::zip2(prime, offset, |p: u32, mut offset: f64| {
        (0..n).fold(0.0, |_, _| halton_ex(1.0 / f64::from(p), &mut offset))
    })
}

/// `BLI_hammersley_1d` (`radical_inverse`).
#[must_use]
pub fn hammersley_1d(n: u32) -> f64 {
    let (mut u, mut p, mut n) = (0.0, 0.5, n);
    while n != 0 {
        if n & 1 != 0 {
            u += p;
        }
        (p, n) = (p * 0.5, n >> 1);
    }
    u
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The generator is POSIX's `drand48`; these are `srand48(1)`'s and `srand48(0)`'s first numbers.
    #[test]
    fn the_sequence_is_drand48s() {
        let mut rng = RandomNumberGenerator::new(0);
        for want in [0.170_828_036_106_289_72, 0.749_901_980_484_964_8, 0.096_371_655_623_567_08] {
            assert!((rng.get_f64() - want).abs() < 1e-9);
        }
    }

    #[test]
    fn bytes_and_shuffles() {
        let mut rng = RandomNumberGenerator::new(5);
        let mut skipped = rng;
        let mut b = [0u8; 14];
        rng.get_bytes(&mut b);
        for part in b.chunks(6) {
            assert_eq!(part, &skipped.x.to_le_bytes()[..part.len()]);
            skipped.skip(1);
        }
        let mut v: Vec<u32> = (0..100).collect();
        RandomNumberGenerator::new(9).shuffle(&mut v);
        let mut w = v.clone();
        w.sort_unstable();
        assert!(v != w && w == (0..100).collect::<Vec<_>>());
    }

    #[test]
    fn low_discrepancy_sequences() {
        assert_eq!([1, 2, 3, 4].map(hammersley_1d), [0.5, 0.25, 0.75, 0.125]);
        let h: Vec<f64> = (1..5).map(|n| halton([2], [0.0], n)[0]).collect();
        assert!(h.iter().zip([0.5, 0.25, 0.75, 0.125]).all(|(a, b)| (a - b).abs() < 1e-9), "{h:?}");
    }
}
