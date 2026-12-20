// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! New arrays put together from stretches of old ones, as most elements keep their neighbors when a few go.

use rayon::prelude::*;
use std::ops::Range;

/// How many elements a thread takes at a time.
pub const GRAIN: usize = 16384;

/// What `f` makes of the numbers from 0 on, but for those it makes nothing of.
#[must_use]
pub fn filter_map<T: Clone + Send>(len: usize, f: impl Fn(usize) -> Option<T> + Sync) -> Vec<T> {
    let some = |chunk: usize| (chunk * GRAIN..((chunk + 1) * GRAIN).min(len)).filter_map(&f).collect::<Vec<T>>();
    (0..len.div_ceil(GRAIN)).into_par_iter().map(some).collect::<Vec<_>>().concat()
}

/// `build_groups_from_indices`: where the elements of each group start, one more than groups, and the
/// elements group by group, in order within each.
#[must_use]
pub fn group_by(groups: impl Iterator<Item = i32> + Clone, groups_num: usize) -> (Vec<u32>, Vec<u32>) {
    let group_of = |g: i32| usize::try_from(g).unwrap_or(usize::MAX);
    // Counted one place further on, so that filling them moves each start to where it belongs.
    let mut starts = vec![0u32; groups_num + 2];
    for group in groups.clone() {
        if let Some(n) = starts.get_mut(group_of(group).saturating_add(2)) {
            *n += 1;
        }
    }
    let mut sum = 0;
    for n in &mut starts {
        sum += *n;
        *n = sum;
    }
    let mut elements = vec![0; sum as usize];
    for (group, i) in groups.zip(0..) {
        let Some(place) = starts.get_mut(group_of(group).saturating_add(1)) else { continue };
        if let Some(e) = elements.get_mut(*place as usize) {
            *e = i;
        }
        *place += 1;
    }
    starts.pop();
    (starts, elements)
}

/// Where a run of new elements comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    /// Old ones next to each other, from this one on.
    Old(usize),
    /// Old ones that `Runs::list` names, from this place in it on.
    Listed(usize),
    /// They are new.
    New,
}

/// For each element of a new array the old one it comes from.
#[derive(Clone, Debug)]
pub struct Runs {
    /// Where each run starts; one more than runs.
    starts: Vec<usize>,
    sources: Vec<Source>,
    pub list: Vec<i32>,
}

impl Default for Runs {
    fn default() -> Self {
        Self::with_list(Vec::new())
    }
}

impl Runs {
    /// No runs yet, with the elements [`Self::push_listed`] takes.
    #[must_use]
    pub fn with_list(list: Vec<i32>) -> Self {
        Self { starts: vec![0], sources: Vec::new(), list }
    }

    /// All elements, several times over.
    #[must_use]
    pub fn repeated(len: usize, times: usize) -> Self {
        let mut runs = Self::default();
        (0..times).for_each(|_| runs.push(Source::Old(0), len));
        runs
    }

    /// All but some, which are given in order.
    #[must_use]
    pub fn without(len: usize, gone: &[i32]) -> Self {
        let mut runs = Self::default();
        let mut start = 0;
        for &i in gone {
            let i = usize::try_from(i).unwrap_or(len);
            runs.push_old(start..i);
            start = i + 1;
        }
        runs.push_old(start..len);
        runs
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.starts.last().copied().unwrap_or(0)
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn push(&mut self, source: Source, len: usize) {
        if len > 0 {
            self.starts.push(self.len() + len);
            self.sources.push(source);
        }
    }

    pub fn push_old(&mut self, old: Range<usize>) {
        if let (Some(&Source::Old(first)), &[.., start, end]) = (self.sources.last(), self.starts.as_slice())
            && first + (end - start) == old.start
        {
            if let Some(end) = self.starts.last_mut() {
                *end += old.len();
            }
            return;
        }
        self.push(Source::Old(old.start), old.len());
    }

    /// Those in a part of the list.
    pub fn push_listed(&mut self, places: Range<usize>) {
        self.push(Source::Listed(places.start), places.len());
    }

    /// Elements that come from none.
    pub fn push_new(&mut self, len: usize) {
        self.push(Source::New, len);
    }

    /// The runs' parts within a range of new elements: each with its length.
    fn parts(&self, range: Range<usize>) -> impl Iterator<Item = (Source, usize)> {
        let first = self.starts.partition_point(|&s| s <= range.start).saturating_sub(1);
        let ends = self.starts.iter().skip(first).zip(self.starts.iter().skip(first + 1));
        let parts = self.sources.iter().skip(first).zip(ends);
        parts.take_while(move |(_, (start, _))| **start < range.end).map(move |(&source, (&start, &end))| {
            let (from, to) = (start.max(range.start), end.min(range.end));
            let skipped = from - start;
            let source = match source {
                Source::Old(i) => Source::Old(i + skipped),
                Source::Listed(i) => Source::Listed(i + skipped),
                Source::New => Source::New,
            };
            (source, to - from)
        })
    }

    /// The new array: what `map` makes of each old element, `default` for new ones.
    #[must_use]
    pub fn collect<A: Copy + Sync, B: Copy + Send + Sync>(
        &self,
        src: &[A],
        default: B,
        map: impl Fn(A) -> B + Sync,
    ) -> Vec<B> {
        let mut all = vec![default; self.len()];
        all.par_chunks_mut(GRAIN).enumerate().for_each(|(chunk, out)| {
            let start = chunk * GRAIN;
            let mut rest = out;
            let range = start..start + rest.len();
            for (source, len) in self.parts(range) {
                let Some((out, after)) = std::mem::take(&mut rest).split_at_mut_checked(len) else { return };
                rest = after;
                match source {
                    Source::Old(i) => {
                        let old = src.get(i..).unwrap_or(&[]);
                        out.iter_mut().zip(old).for_each(|(o, &x)| *o = map(x));
                    }
                    Source::Listed(i) => {
                        let list = self.list.get(i..).unwrap_or(&[]);
                        for (o, &i) in out.iter_mut().zip(list) {
                            let x = usize::try_from(i).ok().and_then(|i| src.get(i));
                            *o = x.map_or(default, |&x| map(x));
                        }
                    }
                    Source::New => {}
                }
            }
        });
        all
    }

    /// The old element of each new one, too large a number for those that come from none.
    #[must_use]
    pub fn to_indices(&self) -> Vec<usize> {
        let mut all = Vec::with_capacity(self.len());
        for (source, len) in self.parts(0..self.len()) {
            match source {
                Source::Old(i) => all.extend(i..i + len),
                Source::Listed(i) => {
                    let list = self.list.iter().skip(i).take(len);
                    all.extend(list.map(|&i| usize::try_from(i).unwrap_or(usize::MAX)));
                }
                Source::New => all.extend(std::iter::repeat_n(usize::MAX, len)),
            }
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_hold_their_elements_in_order() {
        let (starts, elements) = group_by([2, 0, 2, 3, 0, 2].into_iter(), 5);
        assert_eq!(starts, [0, 2, 2, 5, 6, 6]);
        assert_eq!(elements, [1, 4, 0, 2, 5, 3]);
        assert_eq!(group_by(std::iter::empty(), 2), (vec![0; 3], vec![]));
    }

    #[test]
    fn runs_give_what_their_indices_say() {
        let src: Vec<i32> = (0..50_000).map(|i| i * 3 + 1).collect();
        let gone: Vec<i32> = (0..50_000).filter(|i| i % 7 == 0 || (20_000..40_000).contains(i)).collect();
        let mut runs = Runs::without(src.len(), &gone);
        assert_eq!(runs.len(), src.len() - gone.len());
        runs.list = vec![9, 3, 49_999, 0];
        runs.push_listed(1..4);
        runs.push_new(2);
        runs.push_old(10..20_010);
        runs.push_old(20_010..20_020);
        let indices = runs.to_indices();
        assert_eq!(indices.len(), runs.len());
        let expected: Vec<i32> = indices.iter().map(|&i| src.get(i).map_or(-5, |x| x + 2)).collect();
        assert_eq!(runs.collect(&src, -5, |x| x + 2), expected);
        assert_eq!(expected.iter().filter(|&&x| x == -5).count(), 2);
        assert_eq!(Runs::repeated(3, 2).to_indices(), [0, 1, 2, 0, 1, 2]);
        assert!(Runs::repeated(0, 2).collect(&src, 0, |x| x).is_empty());
    }
}
