// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After source/blender/blenlib/BLI_index_mask.hh and intern/index_mask.cc (v5.3.1): the same
// segments of up to 16384 indices stored in 16 bits each, and the same operations. The original keeps
// its segments in a memory arena the caller passes around; here the mask owns them, shared when it is
// copied or sliced.

//! `IndexMask`: which items something applies to. A sorted list of unique indices that costs next to
//! nothing when it is a range, and two bytes per item when it isn't.

use crate::bits::BitVector;
use crate::threading::{parallel_for, parallel_map};
use std::ops::Range;
use std::sync::Arc;

/// `max_segment_size`.
const SEGMENT: usize = 1 << 14;

/// Indices `offset + x`.
#[derive(Clone, Debug)]
enum Segment {
    Range(Range<usize>),
    List { offset: usize, items: Arc<[u16]>, part: Range<usize> },
}

impl Segment {
    fn len(&self) -> usize {
        match self {
            Self::Range(r) => r.len(),
            Self::List { part, .. } => part.len(),
        }
    }

    fn items(&self) -> &[u16] {
        match self {
            Self::Range(_) => &[],
            Self::List { items, part, .. } => items.get(part.clone()).unwrap_or(&[]),
        }
    }

    #[inline]
    fn get(&self, i: usize) -> Option<usize> {
        match self {
            Self::Range(r) => (i < r.len()).then(|| r.start + i),
            Self::List { offset, .. } => self.items().get(i).map(|&x| offset + usize::from(x)),
        }
    }

    /// Positions `r` of this segment.
    fn slice(&self, r: Range<usize>) -> Self {
        match self {
            Self::Range(all) => Self::Range(all.start + r.start..all.start + r.end),
            Self::List { offset, items, part } => {
                Self::List { offset: *offset, items: items.clone(), part: part.start + r.start..part.start + r.end }
            }
        }
    }

    #[inline]
    fn for_each(&self, mut f: impl FnMut(usize)) {
        match self {
            Self::Range(r) => r.clone().for_each(f),
            Self::List { offset, .. } => self.items().iter().for_each(|&x| f(offset + usize::from(x))),
        }
    }
}

/// `IndexMask`.
#[derive(Clone, Debug, Default)]
pub struct IndexMask {
    segments: Vec<Segment>,
    /// The position of each segment's first item, then the number of all items.
    starts: Vec<usize>,
}

impl From<Range<usize>> for IndexMask {
    fn from(r: Range<usize>) -> Self {
        Self::from_segments(if r.is_empty() { Vec::new() } else { vec![Segment::Range(r)] })
    }
}

impl PartialEq for IndexMask {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.ranges() == other.ranges()
    }
}

/// `a` as a segment: a range when nothing is missing inside.
fn segment_of(offset: usize, items: Vec<u16>) -> Option<Segment> {
    let (&first, &last) = (items.first()?, items.last()?);
    let (first, last) = (usize::from(first), usize::from(last));
    Some(if last - first + 1 == items.len() {
        Segment::Range(offset + first..offset + last + 1)
    } else {
        let part = 0..items.len();
        Segment::List { offset, items: items.into(), part }
    })
}

impl IndexMask {
    /// Ranges that touch are joined.
    fn from_segments(segments: impl IntoIterator<Item = Segment>) -> Self {
        let mut out: Vec<Segment> = Vec::new();
        for s in segments {
            if let (Some(Segment::Range(a)), Segment::Range(b)) = (out.last_mut(), &s)
                && a.end == b.start
            {
                a.end = b.end;
            } else if s.len() > 0 {
                out.push(s);
            }
        }
        let mut starts = Vec::with_capacity(out.len() + 1);
        let mut at = 0;
        starts.push(0);
        starts.extend(out.iter().map(|s| {
            at += s.len();
            at
        }));
        Self { segments: out, starts }
    }

    /// `from_indices`: the indices must ascend; those that don't are left out, as are negative ones.
    #[must_use]
    pub fn from_indices(indices: &[i32]) -> Self {
        let mut segments = Vec::new();
        let (mut offset, mut items) = (0, Vec::new());
        let mut next = 0;
        for i in indices.iter().filter_map(|&i| usize::try_from(i).ok()) {
            if i < next {
                continue;
            }
            next = i + 1;
            if i - offset >= SEGMENT {
                segments.extend(segment_of(offset, std::mem::take(&mut items)));
                offset = i / SEGMENT * SEGMENT;
            }
            items.push((i - offset) as u16);
        }
        segments.extend(segment_of(offset, items));
        Self::from_segments(segments)
    }

    /// `from_predicate`: the indices of `universe` for which `predicate` holds; on many threads when
    /// there are more than `grain`.
    #[must_use]
    pub fn from_predicate(universe: &Self, grain: usize, predicate: impl Fn(usize) -> bool + Sync + Send) -> Self {
        let pieces: Vec<Segment> = universe.pieces().collect();
        let grain_pieces = if universe.len() <= grain { pieces.len().max(1) } else { 1 };
        Self::from_segments(
            parallel_map(pieces.len(), grain_pieces, |i| {
                let piece = pieces.get(i)?;
                let offset = match piece {
                    Segment::Range(r) => r.start,
                    Segment::List { offset, .. } => *offset,
                };
                let mut items = Vec::with_capacity(piece.len());
                piece.for_each(|i| {
                    if predicate(i) {
                        items.push((i - offset) as u16);
                    }
                });
                segment_of(offset, items)
            })
            .into_iter()
            .flatten(),
        )
    }

    /// `from_bools`.
    #[must_use]
    pub fn from_bools(bools: &[bool]) -> Self {
        Self::from_predicate(&(0..bools.len()).into(), 4096, |i| bools.get(i).copied().unwrap_or(false))
    }

    /// `from_bits`.
    #[must_use]
    pub fn from_bits(bits: &BitVector) -> Self {
        Self::from_predicate(&(0..bits.len()).into(), 4096, |i| bits.get(i))
    }

    /// Ranges cut so that none is longer than a segment.
    fn pieces(&self) -> impl Iterator<Item = Segment> + '_ {
        self.segments.iter().flat_map(|s| {
            let n = s.len();
            (0..n.div_ceil(SEGMENT)).map(move |i| s.slice(i * SEGMENT..((i + 1) * SEGMENT).min(n)))
        })
    }

    /// `size`.
    #[must_use]
    pub fn len(&self) -> usize {
        self.starts.last().copied().unwrap_or(0)
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// `operator[]`: the index at a position.
    #[must_use]
    pub fn get(&self, position: usize) -> Option<usize> {
        let s = self.starts.partition_point(|&p| p <= position).checked_sub(1)?;
        self.segments.get(s)?.get(position - self.starts.get(s)?)
    }

    #[must_use]
    pub fn first(&self) -> Option<usize> {
        self.segments.first().and_then(|s| s.get(0))
    }

    #[must_use]
    pub fn last(&self) -> Option<usize> {
        self.segments.last().and_then(|s| s.get(s.len() - 1))
    }

    /// `min_array_size`.
    #[must_use]
    pub fn min_array_size(&self) -> usize {
        self.last().map_or(0, |l| l + 1)
    }

    /// The position of the first index that is not smaller.
    fn position_of(&self, index: usize) -> usize {
        let s = self.segments.partition_point(|s| s.get(s.len() - 1).is_some_and(|last| last < index));
        let start = self.starts.get(s).copied().unwrap_or(0);
        start
            + match self.segments.get(s) {
                Some(Segment::Range(r)) => index.saturating_sub(r.start),
                Some(list @ Segment::List { offset, .. }) => {
                    list.items().partition_point(|&x| offset + usize::from(x) < index)
                }
                None => 0,
            }
    }

    /// `find` and `contains`: the position of an index.
    #[must_use]
    pub fn find(&self, index: usize) -> Option<usize> {
        let p = self.position_of(index);
        (self.get(p) == Some(index)).then_some(p)
    }

    #[must_use]
    pub fn contains(&self, index: usize) -> bool {
        self.find(index).is_some()
    }

    /// `slice`: the indices at a range of positions.
    #[must_use]
    pub fn slice(&self, positions: Range<usize>) -> Self {
        let parts = self.segments.iter().zip(&self.starts).map(|(s, &start)| {
            let clip = |p: usize| p.clamp(start, start + s.len()) - start;
            let (a, b) = (clip(positions.start), clip(positions.end));
            s.slice(a..b.max(a))
        });
        Self::from_segments(parts.collect::<Vec<_>>())
    }

    /// `slice_content`: the indices that lie in a range.
    #[must_use]
    pub fn slice_content(&self, indices: Range<usize>) -> Self {
        self.slice(self.position_of(indices.start)..self.position_of(indices.end))
    }

    /// `foreach_index` on this thread: calls `f` with each index and its position.
    #[inline]
    pub fn for_each(&self, mut f: impl FnMut(usize, usize)) {
        let mut position = 0;
        for s in &self.segments {
            s.for_each(|i| {
                f(i, position);
                position += 1;
            });
        }
    }

    /// `foreach_index` on many threads when there are more than `grain`.
    pub fn par_for_each(&self, grain: usize, f: impl Fn(usize, usize) + Sync + Send) {
        if self.len() <= grain {
            self.for_each(f);
            return;
        }
        let grain = grain.max(1);
        parallel_for(self.len().div_ceil(grain), 1, |i| {
            let from = i * grain;
            self.slice(from..from + grain).for_each(|index, p| f(index, from + p));
        });
    }

    pub fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        self.segments.iter().flat_map(|s| (0..s.len()).filter_map(move |i| s.get(i)))
    }

    /// `foreach_range`, `to_ranges`: as runs of indices that follow each other.
    #[must_use]
    pub fn ranges(&self) -> Vec<Range<usize>> {
        let mut out: Vec<Range<usize>> = Vec::new();
        let mut add = |r: Range<usize>| {
            if let Some(last) = out.last_mut()
                && last.end == r.start
            {
                last.end = r.end;
            } else {
                out.push(r);
            }
        };
        for s in &self.segments {
            match s {
                Segment::Range(r) => add(r.clone()),
                Segment::List { .. } => s.for_each(|i| add(i..i + 1)),
            }
        }
        out
    }

    /// `to_range`: when nothing is missing inside.
    #[must_use]
    pub fn to_range(&self) -> Option<Range<usize>> {
        let (first, last) = self.first().zip(self.last()).unwrap_or((0, usize::MAX));
        if self.is_empty() { Some(0..0) } else { (last - first + 1 == self.len()).then_some(first..last + 1) }
    }

    /// `to_indices`.
    #[must_use]
    pub fn to_indices(&self) -> Vec<i32> {
        self.iter().map(|i| i as i32).collect()
    }

    /// `to_bits`, with room for at least `len` items.
    #[must_use]
    pub fn to_bits(&self, len: usize) -> BitVector {
        let mut bits = BitVector::new(len.max(self.min_array_size()), false);
        self.for_each(|i, _| bits.set(i, true));
        bits
    }

    /// `to_bools`.
    #[must_use]
    pub fn to_bools(&self, len: usize) -> Vec<bool> {
        let mut out = vec![false; len];
        self.for_each(|i, _| {
            if let Some(b) = out.get_mut(i) {
                *b = true;
            }
        });
        out
    }

    /// `complement`: the indices of `universe` that are not in here.
    #[must_use]
    pub fn complement(&self, universe: &Self) -> Self {
        Self::from_difference(universe, self)
    }

    /// Two masks joined through bits.
    fn combine(a: &Self, b: &Self, f: impl Fn(&mut BitVector, &BitVector)) -> Self {
        let n = a.min_array_size().max(b.min_array_size());
        let mut bits = a.to_bits(n);
        f(&mut bits, &b.to_bits(n));
        Self::from_bits(&bits)
    }

    /// `from_union`.
    #[must_use]
    pub fn from_union(a: &Self, b: &Self) -> Self {
        Self::combine(a, b, BitVector::union)
    }

    /// `from_difference`: `a` without `b`.
    #[must_use]
    pub fn from_difference(a: &Self, b: &Self) -> Self {
        Self::combine(a, b, BitVector::subtract)
    }

    /// `from_intersection`.
    #[must_use]
    pub fn from_intersection(a: &Self, b: &Self) -> Self {
        Self::combine(a, b, BitVector::intersect)
    }
}

#[cfg(test)]
mod tests {
    // After source/blender/blenlib/tests/BLI_index_mask_test.cc (v5.3.1), SPDX-FileCopyrightText:
    // 2023 Blender Authors, SPDX-License-Identifier: Apache-2.0.
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn check(mask: &IndexMask, want: &[i32]) {
        assert_eq!(mask.to_indices(), want);
        assert_eq!(mask.len(), want.len());
        assert_eq!(mask.is_empty(), want.is_empty());
        assert_eq!((mask.first(), mask.last()), (want.first().map(|&i| i as usize), want.last().map(|&i| i as usize)));
        for (p, &i) in want.iter().enumerate().step_by(want.len() / 50 + 1) {
            assert_eq!((mask.get(p), mask.find(i as usize)), (Some(i as usize), Some(p)));
            assert_eq!(mask.contains(i as usize + 1), want.binary_search(&(i + 1)).is_ok());
        }
        assert_eq!(mask.get(want.len()), None);
        assert!(mask.ranges().into_iter().flatten().eq(want.iter().map(|&i| i as usize)));
        let sum = AtomicUsize::new(0);
        mask.par_for_each(1000, |i, p| {
            assert_eq!(want[p] as usize, i);
            sum.fetch_add(i + 1, Ordering::Relaxed);
        });
        assert_eq!(sum.into_inner(), want.iter().map(|&i| i as usize + 1).sum::<usize>());
    }

    #[test]
    fn made_in_every_way() {
        for n in [0i32, 1, 5, 1000, 16384, 16385, 100_000] {
            for keep in
                [|_: i32| true, |i| i % 2 == 0, |i| i % 1000 < 700, |i| i > 40_000 && i < 60_000, |i| i % 33_000 == 7]
            {
                let want: Vec<i32> = (0..n).filter(|&i| keep(i)).collect();
                let universe = IndexMask::from(0..n as usize);
                check(&IndexMask::from_predicate(&universe, 1000, |i| keep(i as i32)), &want);
                let mask = IndexMask::from_indices(&want);
                check(&mask, &want);
                let bools: Vec<bool> = (0..n).map(keep).collect();
                assert_eq!(IndexMask::from_bools(&bools), mask);
                assert_eq!(mask.to_bools(n as usize), bools);
                assert_eq!(IndexMask::from_bits(&mask.to_bits(n as usize)), mask);
                let rest: Vec<i32> = (0..n).filter(|&i| !keep(i)).collect();
                let other = mask.complement(&universe);
                check(&other, &rest);
                assert_eq!(IndexMask::from_union(&mask, &other), universe);
                assert!(IndexMask::from_intersection(&mask, &other).is_empty());
                // Slices by position and by content.
                let (a, b) = (want.len() / 3, want.len() - want.len() / 4);
                check(&mask.slice(a..b), &want[a..b.max(a)]);
                let part: Vec<i32> = want.iter().copied().filter(|i| (n / 5..n / 2).contains(i)).collect();
                check(&mask.slice_content((n / 5) as usize..(n / 2) as usize), &part);
            }
        }
    }

    #[test]
    fn ranges_cost_nothing() {
        let mask = IndexMask::from(10..10_000_000);
        assert_eq!((mask.segments.len(), mask.len(), mask.to_range()), (1, 9_999_990, Some(10..10_000_000)));
        let all = IndexMask::from_indices(&(0..100_000).collect::<Vec<_>>());
        assert_eq!((all.segments.len(), all.to_range()), (1, Some(0..100_000)));
        assert_eq!(IndexMask::from_indices(&[1, 3]).to_range(), None);
        check(&IndexMask::from_indices(&[-4, 2, 2, 1, 5]), &[2, 5]);
    }
}
