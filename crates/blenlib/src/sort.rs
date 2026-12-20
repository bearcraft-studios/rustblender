// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/sort.cc (v5.3.1).

//! The original's quick sorts: its own, and the C library's on Windows, where the values the tests compare with
//! are from. Neither keeps the order of equal values, and some results depend on where they leave them.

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
}
