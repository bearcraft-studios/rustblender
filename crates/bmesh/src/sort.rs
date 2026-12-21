// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sorting that leaves equal values where the original's does on Windows, whose results the tests
//! compare with.

use std::cmp::Ordering;

/// `std::sort` with `less`, as the C++ library of Windows has it (`blenlib::sort::std_sort`): up to 32 values
/// the order of equal ones is kept, past that they end where its quick sort leaves them.
pub fn std_sort<T>(values: &mut [T], less: impl FnMut(&T, &T) -> bool) {
    blenlib::sort::std_sort(values, less);
}

/// `qsort`: up to 8 values by moving the greatest to the end again and again, which doesn't keep the
/// order of equal ones.
pub fn qsort<T>(values: &mut [T], mut cmp: impl FnMut(&T, &T) -> Ordering) {
    if values.len() > 8 {
        values.sort_by(cmp);
        return;
    }
    for end in (1..values.len()).rev() {
        let mut max = 0;
        for i in 1..=end {
            if let (Some(v), Some(m)) = (values.get(i), values.get(max))
                && cmp(v, m) == Ordering::Greater
            {
                max = i;
            }
        }
        values.swap(max, end);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_values_stay_where_the_original_leaves_them() {
        let mut v = [(2, 'a'), (1, 'b'), (2, 'c'), (1, 'd'), (0, 'e')];
        let mut w = v;
        std_sort(&mut v, |a, b| a.0 < b.0);
        assert_eq!(v, [(0, 'e'), (1, 'b'), (1, 'd'), (2, 'a'), (2, 'c')]);
        qsort(&mut w, |a, b| a.0.cmp(&b.0));
        assert_eq!(w, [(0, 'e'), (1, 'd'), (1, 'b'), (2, 'c'), (2, 'a')]);
        let mut long: Vec<i32> = (0..100).map(|i| i * 37 % 100).collect();
        std_sort(&mut long, |a, b| a < b);
        assert!(long.is_sorted());
    }
}
