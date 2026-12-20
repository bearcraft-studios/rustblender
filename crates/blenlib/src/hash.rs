// SPDX-FileCopyrightText: 2014 Blender Authors
// SPDX-FileCopyrightText: 2018 Blender Authors
// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/BLI_hash_c.hh, intern/hash_mm2a.cc and intern/hash_mm3.cc
// (v5.3.1).

//! Hashes whose values matter: they end up in files, in names and in what random functions give.

/// `final` of Jenkins' lookup3, as `BLI_hash_int_2d` uses it.
fn jenkins_final(mut a: u32, mut b: u32, mut c: u32) -> u32 {
    c = (c ^ b).wrapping_sub(b.rotate_left(14));
    a = (a ^ c).wrapping_sub(c.rotate_left(11));
    b = (b ^ a).wrapping_sub(a.rotate_left(25));
    c = (c ^ b).wrapping_sub(b.rotate_left(16));
    a = (a ^ c).wrapping_sub(c.rotate_left(4));
    b = (b ^ a).wrapping_sub(a.rotate_left(14));
    (c ^ b).wrapping_sub(b.rotate_left(24))
}

/// `BLI_hash_int_3d`.
#[must_use]
pub fn hash_int_3d(kx: u32, ky: u32, kz: u32) -> u32 {
    let s = 0xDEAD_BEEF_u32.wrapping_add((3 << 2) + 13);
    jenkins_final(s.wrapping_add(kx), s.wrapping_add(ky), s.wrapping_add(kz))
}

/// `BLI_hash_int_2d`.
#[must_use]
pub fn hash_int_2d(kx: u32, ky: u32) -> u32 {
    let s = 0xDEAD_BEEF_u32.wrapping_add((2 << 2) + 13);
    jenkins_final(s.wrapping_add(kx), s.wrapping_add(ky), s)
}

/// `BLI_hash_int`.
#[must_use]
pub fn hash_int(k: u32) -> u32 {
    hash_int_2d(k, 0)
}

/// `BLI_hash_string`.
#[must_use]
pub fn hash_string(s: &[u8]) -> u32 {
    s.iter().fold(0u32, |i, &c| i.wrapping_mul(37).wrapping_add(u32::from(c)))
}

/// `BLI_ghashutil_strhash`: what the original makes a seed from a name with. Bytes over 127 count as
/// negative.
#[must_use]
pub fn strhash(s: &[u8]) -> u32 {
    s.iter().fold(5381u32, |h, &c| h.wrapping_mul(33).wrapping_add(i32::from(c.cast_signed()).cast_unsigned()))
}

/// `BLI_hash_int_2d_to_float`: 0 to 1.
#[must_use]
pub fn hash_int_2d_to_float(kx: u32, ky: u32) -> f32 {
    hash_int_2d(kx, ky) as f32 / u32::MAX as f32
}

/// `BLI_hash_int_3d_to_float`: 0 to 1.
#[must_use]
pub fn hash_int_3d_to_float(kx: u32, ky: u32, kz: u32) -> f32 {
    hash_int_3d(kx, ky, kz) as f32 / u32::MAX as f32
}

/// `BLI_hash_int_01`: 0 to 1.
#[must_use]
pub fn hash_int_01(k: u32) -> f32 {
    hash_int(k) as f32 * (1.0 / u32::MAX as f32)
}

/// `BLI_HashMurmur2A`: fed piece by piece.
#[derive(Clone, Copy, Debug)]
pub struct HashMurmur2A {
    hash: u32,
    tail: u32,
    count: u32,
    size: u32,
}

const MM2A_M: u32 = 0x5BD1_E995;

/// `MM2A_MIX`.
fn mm2a_mix(h: u32, k: u32) -> u32 {
    let k = k.wrapping_mul(MM2A_M);
    let k = (k ^ (k >> 24)).wrapping_mul(MM2A_M);
    h.wrapping_mul(MM2A_M) ^ k
}

/// `MM2A_MIX_FINALIZE`.
fn mm2a_finalize(h: u32) -> u32 {
    let h = (h ^ (h >> 13)).wrapping_mul(MM2A_M);
    h ^ (h >> 15)
}

impl HashMurmur2A {
    /// `BLI_hash_mm2a_init`.
    #[must_use]
    pub fn new(seed: u32) -> Self {
        Self { hash: seed, tail: 0, count: 0, size: 0 }
    }

    /// `BLI_hash_mm2a_add`.
    pub fn add(&mut self, data: &[u8]) {
        self.size = self.size.wrapping_add(data.len() as u32);
        for &b in data {
            self.tail |= u32::from(b) << (self.count * 8);
            self.count += 1;
            if self.count == 4 {
                self.hash = mm2a_mix(self.hash, self.tail);
                (self.tail, self.count) = (0, 0);
            }
        }
    }

    /// `BLI_hash_mm2a_add_int`.
    pub fn add_int(&mut self, data: i32) {
        self.add(&data.to_le_bytes());
    }

    /// `BLI_hash_mm2a_end`.
    #[must_use]
    pub fn end(&self) -> u32 {
        mm2a_finalize(mm2a_mix(mm2a_mix(self.hash, self.tail), self.size))
    }
}

/// `BLI_hash_mm2`: MurmurHash2 (not the same as feeding [`HashMurmur2A`]).
#[must_use]
pub fn hash_mm2(data: &[u8], seed: u32) -> u32 {
    let (words, tail) = data.as_chunks::<4>();
    let mut h = words.iter().fold(seed ^ data.len() as u32, |h, w| mm2a_mix(h, u32::from_le_bytes(*w)));
    if !tail.is_empty() {
        h = tail.iter().enumerate().fold(h, |h, (i, &b)| h ^ (u32::from(b) << (8 * i))).wrapping_mul(MM2A_M);
    }
    mm2a_finalize(h)
}

/// `BLI_hash_mm3`: MurmurHash3, 32 bits.
#[must_use]
pub fn hash_mm3(data: &[u8], seed: u32) -> u32 {
    let mix = |k: u32| k.wrapping_mul(0xCC9E_2D51).rotate_left(15).wrapping_mul(0x1B87_3593);
    let (words, tail) = data.as_chunks::<4>();
    let mut h = words
        .iter()
        .fold(seed, |h, w| (h ^ mix(u32::from_le_bytes(*w))).rotate_left(13).wrapping_mul(5).wrapping_add(0xE654_6B64));
    if !tail.is_empty() {
        h ^= mix(tail.iter().enumerate().fold(0, |k, (i, &b)| k ^ (u32::from(b) << (8 * i))));
    }
    h ^= data.len() as u32;
    h = (h ^ (h >> 16)).wrapping_mul(0x85EB_CA6B);
    h = (h ^ (h >> 13)).wrapping_mul(0xC2B2_AE35);
    h ^ (h >> 16)
}

#[cfg(test)]
mod tests {
    // Values from source/blender/blenlib/tests/BLI_hash_mm2a_test.cc (v5.3.1),
    // SPDX-FileCopyrightText: 2023 Blender Authors, SPDX-License-Identifier: Apache-2.0.
    use super::*;

    #[test]
    fn murmur_2a() {
        let of = |parts: &[&[u8]]| {
            let mut h = HashMurmur2A::new(0);
            parts.iter().for_each(|p| h.add(p));
            h.end()
        };
        assert_eq!(of(&[b"Blender"]), 1_633_988_145);
        assert_eq!(of(&[b"Blender", b" is ", b"FaNtAsTiC"]), 1_545_105_348);
        assert_eq!(of(&[b"Blender is FaNtAsTiC"]), 1_545_105_348);
        let mut h = HashMurmur2A::new(0);
        (1..=4).for_each(|i| h.add_int(i));
        assert_eq!(h.end(), 405_493_096);
    }

    /// Reference values of MurmurHash3_x86_32.
    #[test]
    fn murmur_3() {
        assert_eq!((hash_mm3(b"", 0), hash_mm3(b"", 1)), (0, 0x514E_28B7));
        assert_eq!(hash_mm3(b"test", 0), 0xBA6B_D213);
        assert_eq!(hash_mm3(b"Hello, world!", 0), 0xC036_3E43);
    }
}
