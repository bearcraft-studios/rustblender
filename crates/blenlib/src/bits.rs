// SPDX-FileCopyrightText: 2022 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/BLI_bit_vector.hh, BLI_bit_span_ops.hh and
// BLI_bit_span_to_index_ranges.hh (v5.3.1).

//! `BitVector`: one bit per item, in words of 64.

use std::ops::Range;

const BITS: usize = 64;

/// `BitVector`. Bits past the end of the last word are always zero.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct BitVector {
    words: Vec<u64>,
    len: usize,
}

impl BitVector {
    #[must_use]
    pub fn new(len: usize, value: bool) -> Self {
        let mut v = Self { words: vec![if value { u64::MAX } else { 0 }; len.div_ceil(BITS)], len };
        v.trim();
        v
    }

    /// From anything that gives bits in order.
    #[must_use]
    pub fn from_bools(values: impl IntoIterator<Item = bool>) -> Self {
        let mut v = Self::default();
        values.into_iter().for_each(|b| v.push(b));
        v
    }

    /// Clears what is past the end.
    fn trim(&mut self) {
        let used = self.len % BITS;
        if used != 0
            && let Some(w) = self.words.last_mut()
        {
            *w &= (1 << used) - 1;
        }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Bit `i`; `false` past the end.
    #[inline]
    #[must_use]
    pub fn get(&self, i: usize) -> bool {
        self.words.get(i / BITS).is_some_and(|w| (w >> (i % BITS)) & 1 != 0)
    }

    /// Sets bit `i` (nothing happens past the end).
    #[inline]
    pub fn set(&mut self, i: usize, value: bool) {
        if i < self.len
            && let Some(w) = self.words.get_mut(i / BITS)
        {
            let mask = 1 << (i % BITS);
            *w = if value { *w | mask } else { *w & !mask };
        }
    }

    /// `append`.
    pub fn push(&mut self, value: bool) {
        if self.len.is_multiple_of(BITS) {
            self.words.push(0);
        }
        self.len += 1;
        self.set(self.len - 1, value);
    }

    pub fn fill(&mut self, value: bool) {
        self.words.fill(if value { u64::MAX } else { 0 });
        self.trim();
    }

    /// `resize`.
    pub fn resize(&mut self, len: usize, value: bool) {
        let old = self.len;
        if value && len > old {
            self.words.resize(len.div_ceil(BITS), u64::MAX);
            if !old.is_multiple_of(BITS)
                && let Some(w) = self.words.get_mut(old / BITS)
            {
                *w |= u64::MAX << (old % BITS);
            }
        } else {
            self.words.resize(len.div_ceil(BITS), 0);
        }
        self.len = len;
        self.trim();
    }

    /// `any_bit_set`.
    #[must_use]
    pub fn any(&self) -> bool {
        self.words.iter().any(|&w| w != 0)
    }

    /// Whether every bit is set (also when there are none).
    #[must_use]
    pub fn all(&self) -> bool {
        self.count_ones() == self.len
    }

    #[must_use]
    pub fn count_ones(&self) -> usize {
        self.words.iter().map(|w| w.count_ones() as usize).sum()
    }

    /// Words of both, `f` applied; the shorter one counts as zeros past its end.
    fn combine(&mut self, other: &Self, f: impl Fn(u64, u64) -> u64) {
        for (i, w) in self.words.iter_mut().enumerate() {
            *w = f(*w, other.words.get(i).copied().unwrap_or(0));
        }
        self.trim();
    }

    /// `a |= b`.
    pub fn union(&mut self, other: &Self) {
        self.combine(other, |a, b| a | b);
    }

    /// `a &= b`.
    pub fn intersect(&mut self, other: &Self) {
        self.combine(other, |a, b| a & b);
    }

    /// `a &= !b`.
    pub fn subtract(&mut self, other: &Self) {
        self.combine(other, |a, b| a & !b);
    }

    pub fn invert(&mut self) {
        self.words.iter_mut().for_each(|w| *w = !*w);
        self.trim();
    }

    /// `foreach_1_index`: the places of the set bits, ascending.
    pub fn ones(&self) -> impl Iterator<Item = usize> + '_ {
        self.words.iter().enumerate().flat_map(|(i, &word)| {
            let mut w = word;
            std::iter::from_fn(move || {
                let bit = w.trailing_zeros() as usize;
                (w != 0).then(|| {
                    w &= w - 1;
                    i * BITS + bit
                })
            })
        })
    }

    /// `bits_to_index_ranges`: the runs of set bits.
    pub fn ranges(&self) -> impl Iterator<Item = Range<usize>> + '_ {
        let mut at = 0;
        std::iter::from_fn(move || {
            let start = self.find(at, true)?;
            at = self.find(start, false).unwrap_or(self.len);
            Some(start..at)
        })
    }

    /// `find_first_1_index` and its opposite, from `from` on.
    #[must_use]
    pub fn find(&self, from: usize, value: bool) -> Option<usize> {
        let mut mask = u64::MAX << (from % BITS);
        for (i, &w) in self.words.iter().enumerate().skip(from / BITS) {
            let w = if value { w } else { !w } & mask;
            mask = u64::MAX;
            if w != 0 {
                return Some(i * BITS + w.trailing_zeros() as usize).filter(|&i| i < self.len);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    // After source/blender/blenlib/tests/BLI_bit_vector_test.cc and BLI_bit_span_test.cc (v5.3.1),
    // SPDX-FileCopyrightText: 2022 Blender Authors, SPDX-License-Identifier: Apache-2.0.
    use super::*;

    #[test]
    fn behaves_like_a_list_of_bools() {
        for n in [0usize, 1, 63, 64, 65, 200, 1000] {
            let bools: Vec<bool> = (0..n).map(|i| i % 7 < 3 || (300..500).contains(&i)).collect();
            let v = BitVector::from_bools(bools.iter().copied());
            assert_eq!(v.len(), n);
            assert!((0..n + 70).all(|i| v.get(i) == bools.get(i).copied().unwrap_or(false)));
            assert!(v.ones().eq((0..n).filter(|&i| bools[i])));
            assert_eq!(v.count_ones(), v.ones().count());
            assert!(v.ranges().flatten().eq(v.ones()));
            assert!(v.ranges().zip(v.ranges().skip(1)).all(|(a, b)| a.end < b.start));
            let mut inv = v.clone();
            inv.invert();
            assert!((0..n).all(|i| inv.get(i) != v.get(i)));
            let mut all = inv.clone();
            all.union(&v);
            assert!(all.all() && all == BitVector::new(n, true));
            all.subtract(&v);
            assert_eq!(all, inv);
            inv.intersect(&v);
            assert!(!inv.any());
        }
    }

    #[test]
    fn resizing() {
        let mut v = BitVector::new(10, false);
        v.resize(100, true);
        assert!(v.ones().eq(10..100));
        v.resize(70, false);
        v.resize(130, false);
        assert!(v.ones().eq(10..70) && v.find(70, true).is_none() && v.find(10, false) == Some(70));
        v.set(129, true);
        v.set(500, true);
        assert_eq!((v.find(70, true), v.count_ones()), (Some(129), 61));
        v.fill(true);
        assert!(v.all());
    }
}
