// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/sort.cc (v5.3.1).

//! The original's quick sorts: its own, and on Windows, where the values the tests compare with are from, the C
//! library's `qsort`, the C++ library's `std::sort` and TBB's `parallel_sort`. None keeps the order of equal values,
//! and some results depend on where they leave them.

use std::cmp::Ordering;

/// Straight insertion.
fn insertion<T>(a: &mut [T], cmp: &mut impl FnMut(&T, &T) -> Ordering) {
    for m in 1..a.len() {
        let mut l = m;
        while l > 0 && at(a, l - 1, l, cmp) == Ordering::Greater {
            a.swap(l, l - 1);
            l -= 1;
        }
    }
}

/// Compares the values at `i` and `j`.
fn at<T>(a: &[T], i: usize, j: usize, cmp: &mut impl FnMut(&T, &T) -> Ordering) -> Ordering {
    match (a.get(i), a.get(j)) {
        (Some(x), Some(y)) => cmp(x, y),
        _ => Ordering::Equal,
    }
}

/// `med3`: the place of the middle one of three.
fn med3<T>(v: &[T], a: usize, b: usize, c: usize, cmp: &mut impl FnMut(&T, &T) -> Ordering) -> usize {
    if at(v, a, b, cmp) == Ordering::Less {
        if at(v, b, c, cmp) == Ordering::Less {
            b
        } else if at(v, a, c, cmp) == Ordering::Less {
            c
        } else {
            a
        }
    } else if at(v, b, c, cmp) == Ordering::Greater {
        b
    } else if at(v, a, c, cmp) == Ordering::Less {
        a
    } else {
        c
    }
}

/// `BLI_qsort_r` (Bentley and McIlroy's, as in the BSD C library).
pub fn qsort_r<T>(mut a: &mut [T], cmp: &mut impl FnMut(&T, &T) -> Ordering) {
    loop {
        let n = a.len();
        if n < 7 {
            return insertion(a, cmp);
        }
        let mut m = n / 2;
        if n > 7 {
            let (mut l, mut h) = (0, n - 1);
            if n > 40 {
                let d = n / 8;
                l = med3(a, l, l + d, l + 2 * d, cmp);
                m = med3(a, m - d, m, m + d, cmp);
                h = med3(a, h - 2 * d, h - d, h, cmp);
            }
            m = med3(a, l, m, h, cmp);
        }
        a.swap(0, m);
        // Equal ones go to both ends: `..pa` and `pd + 1..`.
        let (mut pa, mut pb, mut pc, mut pd) = (1, 1, n - 1, n - 1);
        let mut swapped = false;
        loop {
            while pb <= pc {
                match at(a, pb, 0, cmp) {
                    Ordering::Greater => break,
                    Ordering::Equal => {
                        swapped = true;
                        a.swap(pa, pb);
                        pa += 1;
                    }
                    Ordering::Less => {}
                }
                pb += 1;
            }
            while pb <= pc {
                match at(a, pc, 0, cmp) {
                    Ordering::Less => break,
                    Ordering::Equal => {
                        swapped = true;
                        a.swap(pc, pd);
                        pd -= 1;
                    }
                    Ordering::Greater => {}
                }
                pc -= 1;
            }
            if pb > pc {
                break;
            }
            a.swap(pb, pc);
            swapped = true;
            pb += 1;
            pc -= 1;
        }
        if !swapped {
            return insertion(a, cmp);
        }
        // The equal ones to the middle.
        let r = pa.min(pb - pa);
        (0..r).for_each(|i| a.swap(i, pb - r + i));
        let r = (pd - pc).min(n - 1 - pd);
        (0..r).for_each(|i| a.swap(pb + i, n - r + i));
        let (below, above) = (pb - pa, pd - pc);
        if below > 1
            && let Some(part) = a.get_mut(..below)
        {
            qsort_r(part, cmp);
        }
        if above <= 1 {
            return;
        }
        a = a.get_mut(n - above..).unwrap_or_default();
    }
}

/// `qsort` as the C library of Windows has it: quick sort around the middle one of three, and up to eight values by
/// moving the greatest to the end again and again.
pub fn qsort<T>(mut a: &mut [T], cmp: &mut impl FnMut(&T, &T) -> Ordering) {
    while a.len() > 8 {
        let hi = a.len() - 1;
        let mut mid = a.len() / 2;
        for (i, j) in [(0, mid), (0, hi), (mid, hi)] {
            if at(a, i, j, cmp) == Ordering::Greater {
                a.swap(i, j);
            }
        }
        // From both ends, what is on the wrong side of the middle one changes places.
        let (mut low, mut high) = (0, hi);
        loop {
            if mid > low {
                low += 1;
                while low < mid && at(a, low, mid, cmp) != Ordering::Greater {
                    low += 1;
                }
            }
            if mid <= low {
                low += 1;
                while low <= hi && at(a, low, mid, cmp) != Ordering::Greater {
                    low += 1;
                }
            }
            high -= 1;
            while high > mid && at(a, high, mid, cmp) == Ordering::Greater {
                high -= 1;
            }
            if high < low {
                break;
            }
            a.swap(low, high);
            if mid == high {
                mid = low;
            }
        }
        // Values equal to the middle one are in their place.
        high += 1;
        if mid < high {
            high -= 1;
            while high > mid && at(a, high, mid, cmp) == Ordering::Equal {
                high -= 1;
            }
        }
        if mid >= high {
            high = high.saturating_sub(1);
            while high > 0 && at(a, high, mid, cmp) == Ordering::Equal {
                high -= 1;
            }
        }
        // The smaller part by a call of its own, so that those don't get deep.
        let (below, above) = std::mem::take(&mut a).split_at_mut(low.min(hi + 1));
        let below = below.get_mut(..=high).unwrap_or_default();
        let (small, large) = if below.len() > above.len() { (above, below) } else { (below, above) };
        qsort(small, cmp);
        a = large;
    }
    for end in (1..a.len()).rev() {
        let greatest = (1..=end).fold(0, |max, i| if at(a, i, max, cmp) == Ordering::Greater { i } else { max });
        a.swap(greatest, end);
    }
}

/// `bsearch` as the C library of Windows has it: the place of a value that `cmp` finds the key equal to. Of several
/// equal ones it finds another than Rust's own search. `cmp` has the key on its left side.
pub fn bsearch<T>(a: &[T], mut cmp: impl FnMut(&T) -> Ordering) -> Option<usize> {
    let (mut low, mut count) = (0, a.len());
    while count > 1 {
        let half = count / 2;
        // The middle one, or the one before the middle.
        let before = if count % 2 == 1 { half } else { half - 1 };
        match cmp(a.get(low + before)?) {
            Ordering::Equal => return Some(low + before),
            Ordering::Less => count = before,
            Ordering::Greater => (low, count) = (low + before + 1, half),
        }
    }
    a.get(low).filter(|v| count == 1 && cmp(v) == Ordering::Equal).map(|_| low)
}

/// Whether the value at `i` is less than the one at `j`.
fn lt<T>(a: &[T], i: usize, j: usize, less: &mut impl FnMut(&T, &T) -> bool) -> bool {
    match (a.get(i), a.get(j)) {
        (Some(x), Some(y)) => less(x, y),
        _ => false,
    }
}

/// Puts the middle one of three in the middle place, the least first.
fn sort_three<T>(a: &mut [T], first: usize, mid: usize, last: usize, less: &mut impl FnMut(&T, &T) -> bool) {
    if lt(a, mid, first, less) {
        a.swap(mid, first);
    }
    if lt(a, last, mid, less) {
        a.swap(last, mid);
        if lt(a, mid, first, less) {
            a.swap(mid, first);
        }
    }
}

/// Splits `a[first..last]` into what is less than a guessed median, what is equal to it and what is greater, moving
/// values as the Windows C++ library does (a median of three, of nine past 40 values). Gives where the equal ones
/// start and end.
fn partition_by_median_guess<T>(
    a: &mut [T],
    first: usize,
    last: usize,
    less: &mut impl FnMut(&T, &T) -> bool,
) -> (usize, usize) {
    let mid = first + ((last - first) >> 1);
    let end = last - 1;
    if end - first > 40 {
        let step = (end - first + 1) >> 3;
        let two_steps = step << 1;
        sort_three(a, first, first + step, first + two_steps, less);
        sort_three(a, mid - step, mid, mid + step, less);
        sort_three(a, end - two_steps, end - step, end, less);
        sort_three(a, first + step, mid, end - step, less);
    } else {
        sort_three(a, first, mid, end, less);
    }
    let (mut pivot_first, mut pivot_last) = (mid, mid + 1);
    while first < pivot_first
        && !lt(a, pivot_first - 1, pivot_first, less)
        && !lt(a, pivot_first, pivot_first - 1, less)
    {
        pivot_first -= 1;
    }
    while pivot_last < last && !lt(a, pivot_last, pivot_first, less) && !lt(a, pivot_first, pivot_last, less) {
        pivot_last += 1;
    }
    let (mut greater_first, mut greater_last) = (pivot_last, pivot_first);
    loop {
        while greater_first < last {
            if lt(a, pivot_first, greater_first, less) {
            } else if lt(a, greater_first, pivot_first, less) {
                break;
            } else {
                if pivot_last != greater_first {
                    a.swap(pivot_last, greater_first);
                }
                pivot_last += 1;
            }
            greater_first += 1;
        }
        while first < greater_last {
            let before = greater_last - 1;
            if lt(a, before, pivot_first, less) {
            } else if lt(a, pivot_first, before, less) {
                break;
            } else {
                pivot_first -= 1;
                if pivot_first != before {
                    a.swap(pivot_first, before);
                }
            }
            greater_last -= 1;
        }
        if greater_last == first && greater_first == last {
            return (pivot_first, pivot_last);
        }
        if greater_last == first {
            // No room below: the equal ones move up.
            if pivot_last != greater_first {
                a.swap(pivot_first, pivot_last);
            }
            pivot_last += 1;
            a.swap(pivot_first, greater_first);
            pivot_first += 1;
            greater_first += 1;
        } else if greater_first == last {
            // No room above: the equal ones move down.
            greater_last -= 1;
            pivot_first -= 1;
            if greater_last != pivot_first {
                a.swap(greater_last, pivot_first);
            }
            pivot_last -= 1;
            a.swap(pivot_first, pivot_last);
        } else {
            greater_last -= 1;
            a.swap(greater_first, greater_last);
            greater_first += 1;
        }
    }
}

/// Lets the value at `hole` sink in the heap `a[..bottom]` to where it belongs: down along the greater children to
/// the bottom, then up again while its parent is less (the Windows C++ library's way, which moves equal ones so).
fn heap_sink<T>(a: &mut [T], mut hole: usize, bottom: usize, less: &mut impl FnMut(&T, &T) -> bool) {
    let top = hole;
    let mut at = hole;
    let last_parent = bottom.saturating_sub(1) >> 1;
    while at < last_parent {
        at = 2 * at + 2;
        if lt(a, at, at - 1, less) {
            at -= 1;
        }
        a.swap(hole, at);
        hole = at;
    }
    if at == last_parent && bottom.is_multiple_of(2) && bottom > 0 {
        a.swap(hole, bottom - 1);
        hole = bottom - 1;
    }
    while top < hole {
        let parent = (hole - 1) >> 1;
        if !lt(a, parent, hole, less) {
            break;
        }
        a.swap(parent, hole);
        hole = parent;
    }
}

/// Heap sort, where the quick sort has split too often.
fn heap_sort<T>(a: &mut [T], less: &mut impl FnMut(&T, &T) -> bool) {
    let n = a.len();
    for hole in (0..n >> 1).rev() {
        heap_sink(a, hole, n, less);
    }
    for end in (2..=n).rev() {
        a.swap(0, end - 1);
        heap_sink(a, 0, end - 1, less);
    }
}

/// `std::sort` as the C++ library of Windows, where the values the tests compare with are from, has it: a quick sort
/// that splits into less, equal and greater around a guessed median, insertion for 32 values or fewer and a heap sort
/// past 1.5 log2(n) splits. Equal values end where it leaves them: in their order in short lists, not in long ones.
pub fn std_sort<T>(values: &mut [T], mut less: impl FnMut(&T, &T) -> bool) {
    let n = values.len();
    std_sort_part(values, 0, n, n, &mut less);
}

fn std_sort_part<T>(
    a: &mut [T],
    mut first: usize,
    mut last: usize,
    mut ideal: usize,
    less: &mut impl FnMut(&T, &T) -> bool,
) {
    loop {
        if last - first <= 32 {
            for m in first + 1..last {
                let mut hole = m;
                while hole > first && lt(a, hole, hole - 1, less) {
                    a.swap(hole, hole - 1);
                    hole -= 1;
                }
            }
            return;
        }
        if ideal == 0 {
            if let Some(part) = a.get_mut(first..last) {
                heap_sort(part, less);
            }
            return;
        }
        let (equal_first, equal_last) = partition_by_median_guess(a, first, last, less);
        ideal = (ideal >> 1) + (ideal >> 2);
        if equal_first - first < last - equal_last {
            std_sort_part(a, first, equal_first, ideal, less);
            first = equal_last;
        } else {
            std_sort_part(a, equal_last, last, ideal, less);
            last = equal_first;
        }
    }
}

/// The place of the middle one of three, as TBB picks it.
fn median_of_three<T>(a: &[T], l: usize, m: usize, r: usize, less: &mut impl FnMut(&T, &T) -> bool) -> usize {
    if lt(a, l, m, less) {
        if lt(a, m, r, less) {
            m
        } else if lt(a, l, r, less) {
            r
        } else {
            l
        }
    } else if lt(a, r, m, less) {
        m
    } else if lt(a, r, l, less) {
        r
    } else {
        l
    }
}

/// `parallel_sort` (`BLI_sort.hh`) as the original is built, with TBB: under 500 values [`std_sort`]; from 500 a list
/// already in order stays as it is, another is split around a pseudo-median of nine until the parts are under 500,
/// each then sorted by [`std_sort`]. It runs on one thread here and leaves equal values where the original does. (Past
/// about 16,000 values TBB stops splitting where its threads ask for work, which no run repeats; here it goes on.)
pub fn parallel_sort_by<T>(values: &mut [T], mut less: impl FnMut(&T, &T) -> bool) {
    if values.len() >= 500 && values.windows(2).all(|w| !matches!(w, [a, b] if less(b, a))) {
        return;
    }
    tbb_quick_sort(values, &mut less);
}

fn tbb_quick_sort<T>(a: &mut [T], less: &mut impl FnMut(&T, &T) -> bool) {
    let size = a.len();
    if size < 500 {
        std_sort_part(a, 0, size, size, less);
        return;
    }
    let offset = size / 8;
    let m1 = median_of_three(a, 0, offset, offset * 2, less);
    let m2 = median_of_three(a, offset * 3, offset * 4, offset * 5, less);
    let m3 = median_of_three(a, offset * 6, offset * 7, size - 1, less);
    let m = median_of_three(a, m1, m2, m3, less);
    a.swap(0, m);
    // The key stays first while the rest is split around it.
    let (mut i, mut j) = (0, size);
    'split: loop {
        j -= 1;
        while lt(a, 0, j, less) {
            j -= 1;
        }
        loop {
            if i == j {
                break 'split;
            }
            i += 1;
            if !lt(a, i, 0, less) {
                break;
            }
        }
        if i == j {
            break;
        }
        a.swap(i, j);
    }
    a.swap(j, 0);
    let (low, high) = a.split_at_mut(j);
    tbb_quick_sort(low, less);
    if let Some(high) = high.get_mut(1..) {
        tbb_quick_sort(high, less);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_values_are_found_like_in_the_c_library() {
        // The middle one of an odd number, the one before the middle of an even number.
        for (n, want) in [(1, 0), (2, 0), (3, 1), (4, 1), (7, 3), (8, 3)] {
            assert_eq!(bsearch(&vec![5; n], |v| 5.cmp(v)), Some(want), "{n}");
        }
        assert_eq!(bsearch(&[1, 2, 2, 2, 3, 4], |v| 2.cmp(v)), Some(2));
        for n in 0..40 {
            let values: Vec<i32> = (0..n).map(|i| 2 * i).collect();
            for key in -1..=2 * n {
                let want = values.iter().position(|&v| v == key);
                assert_eq!(bsearch(&values, |v| key.cmp(v)), want, "{n} {key}");
            }
        }
    }

    #[test]
    fn equal_values_move_like_in_the_c_library() {
        let mut v = [(2, 'a'), (1, 'b'), (2, 'c'), (1, 'd'), (0, 'e')];
        qsort(&mut v, &mut |a, b| a.0.cmp(&b.0));
        assert_eq!(v, [(0, 'e'), (1, 'd'), (1, 'b'), (2, 'c'), (2, 'a')]);
    }

    #[test]
    fn it_sorts() {
        let mut seed = 1_u32;
        for n in 0..300_usize {
            for spread in [3, 50, 1 << 20] {
                let mut v: Vec<(u32, usize)> = (0..n)
                    .map(|i| {
                        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        ((seed >> 8) % spread, i)
                    })
                    .collect();
                let mut want = v.clone();
                qsort_r(&mut v, &mut |a, b| a.0.cmp(&b.0));
                assert!(v.is_sorted_by_key(|x| x.0), "{n} {spread}");
                let mut w = want.clone();
                qsort(&mut w, &mut |a, b| a.0.cmp(&b.0));
                assert!(w.is_sorted_by_key(|x| x.0), "{n} {spread}");
                w.sort_unstable();
                want.sort_unstable();
                assert_eq!(w, want);
                v.sort_unstable();
                assert_eq!(v, want);
            }
        }
    }

    #[test]
    fn equal_values_move_like_in_the_cpp_library() {
        // Worked out by the same steps in another language, which give the original's order of the vertices of all 93
        // Boolean results of the modifiers' reference.
        let mut v: Vec<usize> = (0..40).collect();
        std_sort(&mut v, |&a, &b| (a * 7) % 5 < (b * 7) % 5);
        let want = [
            0, 35, 15, 10, 20, 5, 25, 30, 3, 8, 13, 18, 28, 33, 23, 38, 1, 6, 11, 16, 21, 26, 31, 36, 4, 9, 14, 19, 24,
            29, 34, 39, 2, 7, 12, 17, 27, 22, 32, 37,
        ];
        assert_eq!(v, want);
        let mut v: Vec<usize> = (0..600).collect();
        parallel_sort_by(&mut v, |&a, &b| (a * 13) % 11 < (b * 13) % 11);
        assert_eq!(v.get(..12), Some(&[352, 286, 110, 165, 396, 55, 495, 176, 517, 594, 440, 11][..]));
        assert_eq!(v.iter().enumerate().map(|(p, &x)| (p + 1) * x).sum::<usize>(), 54_100_917);
        // A sorted list from 500 values is left as it is.
        let mut v: Vec<(u8, usize)> = (0..700).map(|i| (u8::from(i >= 350), i)).collect();
        let want = v.clone();
        parallel_sort_by(&mut v, |a, b| a.0 < b.0);
        assert_eq!(v, want);
    }

    #[test]
    fn cpp_sorts_sort() {
        let mut seed = 7_u32;
        for n in (0..300_usize).chain([499, 500, 501, 1500, 5000]) {
            for spread in [1, 3, 50, 1 << 20] {
                let mut v: Vec<(u32, usize)> = (0..n)
                    .map(|i| {
                        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        ((seed >> 8) % spread, i)
                    })
                    .collect();
                let mut want = v.clone();
                want.sort_unstable();
                let mut w = v.clone();
                std_sort(&mut v, |a, b| a.0 < b.0);
                parallel_sort_by(&mut w, |a, b| a.0 < b.0);
                for got in [&mut v, &mut w] {
                    assert!(got.is_sorted_by_key(|x| x.0), "{n} {spread}");
                    got.sort_unstable();
                    assert_eq!(*got, want);
                }
            }
        }
        // Past 1.5 log2(n) splits the rest is sorted on a heap.
        let mut v: Vec<usize> = (0..100).rev().collect();
        heap_sort(&mut v, &mut |a, b| a < b);
        assert!(v.iter().copied().eq(0..100));
    }
}
