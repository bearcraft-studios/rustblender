// SPDX-FileCopyrightText: 2009-2010 Sony Pictures Imageworks Inc., et al. All Rights Reserved. (BSD-3-Clause).
// SPDX-FileCopyrightText: 2011 Blender Authors (GPL-2.0-or-later).
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later AND BSD-3-Clause
//
// Ported from source/blender/blenlib/intern/noise.cc (v5.3.1): the hashes the noise textures and
// the random functions of node trees are made of. The textures themselves are not ported yet.

//! Hashes of numbers to numbers, `blender::noise` in the original.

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

/// `hash_float_to_float3`.
#[must_use]
pub fn hash_float3_to_float3([x, y, z]: [f32; 3]) -> [f32; 3] {
    [hash_float_to_float([x, y, z]), hash_float_to_float([x, y, z, 1.0]), hash_float_to_float([x, y, z, 2.0])]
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
}
