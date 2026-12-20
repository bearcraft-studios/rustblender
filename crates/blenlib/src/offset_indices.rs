// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/BLI_offset_indices.hh and intern/offset_indices.cc (v5.3.1).

//! Many ranges side by side, stored as where each one starts: faces as ranges of corners, curves as
//! ranges of points. `n` groups take `n + 1` numbers.

use crate::threading::{parallel_for, parallel_map};
use std::ops::Range;
use std::sync::atomic::{AtomicI32, Ordering};

/// `OffsetIndices<int>`. Broken input (from a file) gives empty or clipped ranges, never a panic.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OffsetIndices<'a> {
    offsets: &'a [i32],
}

impl<'a> OffsetIndices<'a> {
    #[must_use]
    pub fn new(offsets: &'a [i32]) -> Self {
        Self { offsets }
    }

    /// `size`: the number of groups.
    #[must_use]
    pub fn len(&self) -> usize {
        self.offsets.len().saturating_sub(1)
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// `total_size`: how much all groups hold together.
    #[must_use]
    pub fn total_size(&self) -> usize {
        self.offsets.first().zip(self.offsets.last()).map_or(0, |(a, b)| usize::try_from(b - a).unwrap_or(0))
    }

    #[inline]
    fn at(&self, i: usize) -> usize {
        self.offsets.get(i).map_or(0, |&o| usize::try_from(o).unwrap_or(0))
    }

    /// Group `i`.
    #[inline]
    #[must_use]
    pub fn group(&self, i: usize) -> Range<usize> {
        let (a, b) = (self.at(i), self.at(i + 1));
        a..b.max(a)
    }

    /// What the groups of a range hold together.
    #[must_use]
    pub fn groups(&self, range: Range<usize>) -> Range<usize> {
        let (a, b) = (self.at(range.start), self.at(range.end));
        a..b.max(a)
    }

    /// `slice`.
    #[must_use]
    pub fn slice(&self, range: Range<usize>) -> Self {
        Self { offsets: self.offsets.get(range.start..=range.end).unwrap_or(&[]) }
    }

    /// `data`.
    #[must_use]
    pub fn data(&self) -> &'a [i32] {
        self.offsets
    }

    pub fn iter(&self) -> impl Iterator<Item = Range<usize>> + use<'a> {
        let s = *self;
        (0..s.len()).map(move |i| s.group(i))
    }
}

/// `GroupedSpan<T>`: items in groups.
#[derive(Clone, Copy, Debug)]
pub struct GroupedSpan<'a, T> {
    pub offsets: OffsetIndices<'a>,
    pub data: &'a [T],
}

impl<'a, T> GroupedSpan<'a, T> {
    /// The items of group `i`.
    #[inline]
    #[must_use]
    pub fn group(&self, i: usize) -> &'a [T] {
        self.data.get(self.offsets.group(i)).unwrap_or(&[])
    }

    /// The number of groups.
    #[must_use]
    pub fn len(&self) -> usize {
        self.offsets.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

/// `accumulate_counts_to_offsets_with_overflow_check`: turns the size of each group into where it
/// starts; the last number (whatever it is) becomes the end. `None` past the biggest `i32`.
pub fn accumulate_counts_to_offsets(counts: &mut [i32], start_offset: i32) -> Option<OffsetIndices<'_>> {
    let mut at = start_offset;
    if let Some((last, counts)) = counts.split_last_mut() {
        for c in counts {
            let next = at.checked_add(*c)?;
            *c = at;
            at = next;
        }
        *last = at;
    }
    Some(OffsetIndices::new(counts))
}

/// `fill_constant_group_size`.
pub fn fill_constant_group_size(size: i32, start_offset: i32, offsets: &mut [i32]) {
    for (i, o) in (0i32..).zip(offsets) {
        *o = size.wrapping_mul(i).wrapping_add(start_offset);
    }
}

/// `build_reverse_map`: the group each item is in.
#[must_use]
pub fn build_reverse_map(offsets: OffsetIndices<'_>) -> Vec<i32> {
    let mut map = Vec::with_capacity(offsets.total_size());
    for (i, group) in (0i32..).zip(offsets.iter()) {
        map.extend(std::iter::repeat_n(i, group.len()));
    }
    map
}

/// `sum_group_sizes`.
#[must_use]
pub fn sum_group_sizes(offsets: OffsetIndices<'_>, indices: &[i32]) -> usize {
    indices.iter().map(|&i| usize::try_from(i).map_or(0, |i| offsets.group(i).len())).sum()
}

/// `gather_selected_offsets`: the offsets of the chosen groups packed together.
#[must_use]
pub fn gather_selected_offsets(src: OffsetIndices<'_>, selection: &[i32], start_offset: i32) -> Vec<i32> {
    let mut out = Vec::with_capacity(selection.len() + 1);
    let mut at = start_offset;
    for &i in selection {
        out.push(at);
        at = at.wrapping_add(usize::try_from(i).map_or(0, |i| src.group(i).len()) as i32);
    }
    out.push(at);
    out
}

/// `build_groups_from_indices` (`build_reverse_offsets` and `reverse_indices_in_groups`): the other
/// way around of a list that says which group each item is in: the items of each of `groups_num`
/// groups, ascending. Items whose group doesn't exist are left out.
#[must_use]
pub fn build_groups_from_indices(group_indices: &[i32], groups_num: usize) -> (Vec<i32>, Vec<i32>) {
    let group_of = |v: i32| usize::try_from(v).ok().filter(|&v| v < groups_num);
    let mut offsets = vec![0i32; groups_num + 1];
    let n = group_indices.len();
    if n < 1 << 16 || rayon::current_num_threads() < 4 {
        for g in group_indices.iter().filter_map(|&v| group_of(v)) {
            if let Some(c) = offsets.get_mut(g) {
                *c += 1;
            }
        }
        // One thread meets the items in order.
        let total = accumulate_counts_to_offsets(&mut offsets, 0).map_or(0, |o| o.total_size());
        let mut cursor = offsets.clone();
        let mut items = vec![0i32; total];
        for (i, &v) in (0i32..).zip(group_indices) {
            if let Some(at) = group_of(v).and_then(|g| cursor.get_mut(g)) {
                if let Some(item) = items.get_mut(at.cast_unsigned() as usize) {
                    *item = i;
                }
                *at += 1;
            }
        }
        return (offsets, items);
    }
    // Many threads: counted and filled with atomics, then each group sorted.
    const GRAIN: usize = 4096;
    let cursor: Vec<AtomicI32> = parallel_map(groups_num, GRAIN, |_| AtomicI32::new(0));
    let cursor_of = |i: usize| group_indices.get(i).and_then(|&v| group_of(v)).and_then(|g| cursor.get(g));
    parallel_for(n, GRAIN, |i| {
        if let Some(c) = cursor_of(i) {
            c.fetch_add(1, Ordering::Relaxed);
        }
    });
    for (o, c) in offsets.iter_mut().zip(&cursor) {
        *o = c.load(Ordering::Relaxed);
    }
    let total = accumulate_counts_to_offsets(&mut offsets, 0).map_or(0, |o| o.total_size());
    for (o, c) in offsets.iter().zip(&cursor) {
        c.store(*o, Ordering::Relaxed);
    }
    let items: Vec<AtomicI32> = parallel_map(total, GRAIN, |_| AtomicI32::new(0));
    parallel_for(n, GRAIN, |i| {
        if let Some(at) = cursor_of(i).map(|c| c.fetch_add(1, Ordering::Relaxed))
            && let Some(item) = items.get(at.cast_unsigned() as usize)
        {
            item.store(i as i32, Ordering::Relaxed);
        }
    });
    let mut items: Vec<i32> = items.into_iter().map(AtomicI32::into_inner).collect();
    sort_groups(OffsetIndices::new(&offsets), &mut items);
    (offsets, items)
}

/// `sort_groups`.
pub fn sort_groups(groups: OffsetIndices<'_>, items: &mut [i32]) {
    const GROUPS: usize = 4096;
    let mut blocks = Vec::with_capacity(groups.len().div_ceil(GROUPS));
    let mut rest = items;
    let mut at = groups.groups(0..0).start;
    for first in (0..groups.len()).step_by(GROUPS) {
        let last = (first + GROUPS).min(groups.len());
        let end = groups.groups(first..last).end;
        let Some((own, tail)) = std::mem::take(&mut rest).split_at_mut_checked(end.saturating_sub(at)) else { return };
        blocks.push((first..last, at, own));
        (rest, at) = (tail, end);
    }
    crate::threading::parallel_blocks(blocks, |(range, start, own)| {
        for r in range.map(|i| groups.group(i)) {
            if let (Some(a), Some(b)) = (r.start.checked_sub(start), r.end.checked_sub(start))
                && let Some(group) = own.get_mut(a..b)
            {
                group.sort_unstable();
            }
        }
    });
}

#[cfg(test)]
mod tests {
    // After source/blender/blenlib/tests/BLI_offset_indices_test.cc (v5.3.1),
    // SPDX-FileCopyrightText: 2023 Blender Authors, SPDX-License-Identifier: Apache-2.0.
    use super::*;

    #[test]
    fn groups() {
        let offsets = [0, 2, 2, 5];
        let o = OffsetIndices::new(&offsets);
        assert_eq!((o.len(), o.total_size()), (3, 5));
        assert!(o.iter().eq([0..2, 2..2, 2..5]));
        assert_eq!((o.groups(1..3), o.slice(1..3).group(1)), (2..5, 2..5));
        assert_eq!(build_reverse_map(o), [0, 0, 2, 2, 2]);
        assert_eq!(
            (sum_group_sizes(o, &[2, 0, 2]), gather_selected_offsets(o, &[2, 1, 0], 10)),
            (8, vec![10, 13, 13, 15])
        );
        let g = GroupedSpan { offsets: o, data: &['a', 'b', 'c', 'd', 'e'] };
        assert_eq!(
            (g.group(0), g.group(1), g.group(2), g.group(3)),
            (&['a', 'b'][..], &[][..], &['c', 'd', 'e'][..], &[][..])
        );
        assert!(OffsetIndices::default().is_empty());
        // From a broken file.
        assert_eq!(OffsetIndices::new(&[3, -1, 2]).group(0), 3..3);
    }

    #[test]
    fn counts_become_offsets() {
        let mut counts = [3, 0, 2, 999];
        assert_eq!(accumulate_counts_to_offsets(&mut counts, 1).unwrap().data(), [1, 4, 4, 6]);
        assert!(accumulate_counts_to_offsets(&mut [i32::MAX, 1, 0], 0).is_none());
        let mut offsets = [0; 4];
        fill_constant_group_size(4, 2, &mut offsets);
        assert_eq!(offsets, [2, 6, 10, 14]);
    }

    #[test]
    fn the_other_way_around() {
        for n in [0usize, 10, 1000, 200_000] {
            let groups = n / 3 + 1;
            let indices: Vec<i32> = (0..n).map(|i| ((i * 7919) % (groups + 1)) as i32 - i32::from(i == 5)).collect();
            let (offsets, items) = build_groups_from_indices(&indices, groups);
            let o = OffsetIndices::new(&offsets);
            assert_eq!(o.len(), groups);
            let mut want = vec![Vec::new(); groups];
            for (i, &g) in indices.iter().enumerate() {
                if let Ok(g) = usize::try_from(g)
                    && g < groups
                {
                    want[g].push(i as i32);
                }
            }
            for (g, want) in want.iter().enumerate() {
                assert_eq!(&items[o.group(g)], want, "{n} {g}");
            }
        }
    }
}
