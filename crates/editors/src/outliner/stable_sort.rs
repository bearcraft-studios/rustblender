// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! The order `std::stable_sort` gives in Blender's Windows build, step for step.
//!
//! The Outliner's custom sort compares with a test that isn't an order (what is neither an object
//! nor a collection is "not before" anything, nor is anything before it), so where such lines
//! stand among sorted ones the result is whatever the library's steps make of it: insertion sort up
//! to 32 elements; above that, halves sorted by chunks of 32 merged pairwise, then the halves merged
//! in place after trimming what already stands.

const ISORT_MAX: usize = 32;

type Less<'a> = &'a dyn Fn(usize, usize) -> bool;

fn at(s: &[usize], i: usize) -> usize {
    s.get(i).copied().unwrap_or_default()
}

/// Sorts `v` by `less`, keeping the order of what doesn't come before the other.
pub(super) fn stable_sort(v: &mut [usize], less: Less<'_>) {
    let n = v.len();
    if n <= ISORT_MAX {
        insertion(v, less);
        return;
    }
    let half = n - n / 2;
    let (a, b) = v.split_at_mut(half);
    merge_sort(a, less);
    merge_sort(b, less);
    inplace_merge(v, half, less);
}

/// `_Insertion_sort_unchecked`: what comes before the first goes to the front; anything else
/// moves back past what it comes before.
fn insertion(v: &mut [usize], less: Less<'_>) {
    for mid in 1..v.len() {
        let val = at(v, mid);
        let mut hole = mid;
        if less(val, at(v, 0)) {
            hole = 0;
        } else {
            while hole > 0 && less(val, at(v, hole - 1)) {
                hole -= 1;
            }
        }
        if let Some(s) = v.get_mut(hole..=mid) {
            s.rotate_right(1);
        }
    }
}

/// Two sorted runs into one: from the right only what comes before the left's next.
fn merge(left: &[usize], right: &[usize], out: &mut Vec<usize>, less: Less<'_>) {
    let (mut l, mut r) = (0, 0);
    while l < left.len() && r < right.len() {
        if less(at(right, r), at(left, l)) {
            out.push(at(right, r));
            r += 1;
        } else {
            out.push(at(left, l));
            l += 1;
        }
    }
    out.extend_from_slice(left.get(l..).unwrap_or_default());
    out.extend_from_slice(right.get(r..).unwrap_or_default());
}

/// `_Buffered_merge_sort_unchecked`: chunks of 32 by insertion, then pairs of runs merged while
/// a run is shorter than the whole.
fn merge_sort(v: &mut [usize], less: Less<'_>) {
    for chunk in v.chunks_mut(ISORT_MAX) {
        insertion(chunk, less);
    }
    let mut run = ISORT_MAX;
    while run < v.len() {
        let mut out = Vec::with_capacity(v.len());
        for pair in v.chunks(2 * run) {
            let (a, b) = pair.split_at(run.min(pair.len()));
            merge(a, b, &mut out, less);
        }
        v.copy_from_slice(&out);
        run *= 2;
    }
}

/// `_Buffered_inplace_merge_unchecked` with the buffer as big as the left half.
fn inplace_merge(v: &mut [usize], mid: usize, less: Less<'_>) {
    let mut last = v.len();
    if mid == last {
        return;
    }
    // What stands before the right's first stays.
    let mut first = 0;
    while first < mid && !less(at(v, mid), at(v, first)) {
        first += 1;
    }
    if first == mid {
        return;
    }
    // What comes after the left's highest stays.
    let highest = at(v, mid - 1);
    loop {
        last -= 1;
        if last == mid {
            if let Some(s) = v.get_mut(first..=mid) {
                s.rotate_right(1);
            }
            return;
        }
        if less(at(v, last), highest) {
            break;
        }
    }
    last += 1;
    if mid - first == 1 {
        if let Some(s) = v.get_mut(first..last) {
            s.rotate_left(1);
        }
        return;
    }
    let left = v.get(first..mid).unwrap_or_default().to_vec();
    let right = v.get(mid..last).unwrap_or_default().to_vec();
    let out = if left.len() <= right.len() {
        merge_buffer_left(&left, &right, less)
    } else {
        merge_buffer_right(&left, &right, less)
    };
    if let Some(s) = v.get_mut(first..last) {
        s.copy_from_slice(&out);
    }
}

/// `_Inplace_merge_buffer_left`: forwards, the right's first leading, the left's highest never
/// compared.
fn merge_buffer_left(left: &[usize], right: &[usize], less: Less<'_>) -> Vec<usize> {
    let mut out = vec![at(right, 0)];
    let (high, mut l, mut r) = (left.len() - 1, 0, 1);
    loop {
        if less(at(right, r), at(left, l)) {
            out.push(at(right, r));
            r += 1;
            if r == right.len() {
                out.extend_from_slice(left.get(l..).unwrap_or_default());
                return out;
            }
        } else {
            out.push(at(left, l));
            l += 1;
            if l == high {
                out.extend_from_slice(right.get(r..).unwrap_or_default());
                out.push(at(left, high));
                return out;
            }
        }
    }
}

/// `_Inplace_merge_buffer_right`: backwards, the left's highest last, the right's first never
/// compared.
fn merge_buffer_right(left: &[usize], right: &[usize], less: Less<'_>) -> Vec<usize> {
    let mut rev = vec![at(left, left.len() - 1)];
    let (mut m, mut r) = (left.len() - 2, right.len() - 1);
    loop {
        if less(at(right, r), at(left, m)) {
            rev.push(at(left, m));
            if m == 0 {
                rev.extend(right.get(..=r).unwrap_or_default().iter().rev());
                break;
            }
            m -= 1;
        } else {
            rev.push(at(right, r));
            r -= 1;
            if r == 0 {
                rev.extend(left.get(..=m).unwrap_or_default().iter().rev());
                rev.push(at(right, 0));
                break;
            }
        }
    }
    rev.reverse();
    rev
}

#[cfg(test)]
mod tests {
    use super::stable_sort;

    /// A total order comes out as any stable sort gives it, at every length the steps change at.
    #[test]
    fn orders_like_a_stable_sort() {
        for n in [0, 1, 2, 31, 32, 33, 64, 65, 100, 257] {
            let keys: Vec<usize> = (0..n).map(|i| (i * 7919 + 13) % 17).collect();
            let mut v: Vec<usize> = (0..n).collect();
            stable_sort(&mut v, &|a, b| keys.get(a) < keys.get(b));
            let mut want: Vec<usize> = (0..n).collect();
            want.sort_by_key(|&i| keys.get(i).copied());
            assert_eq!(v, want, "{n} elements");
        }
    }

    /// What doesn't sort stops what sorts from passing it, except where it would go to the front.
    #[test]
    fn unsorted_elements_block_as_insertion_sort_does() {
        // 0 and 2 sort by value, 1 doesn't.
        let sorts = |i: usize| i != 1;
        let mut v = vec![2, 1, 0];
        stable_sort(&mut v, &|a, b| sorts(a) && sorts(b) && a < b);
        assert_eq!(v, [0, 2, 1], "0 comes before the first, so it goes to the front");
        let mut v = vec![1, 2, 0];
        stable_sort(&mut v, &|a, b| sorts(a) && sorts(b) && a < b);
        assert_eq!(v, [1, 0, 2], "0 moves back past 2 and stops at 1");
    }
}
