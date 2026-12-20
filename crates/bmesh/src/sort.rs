// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sorting that leaves equal values where the original's does on Windows, whose results the tests
//! compare with: short lists, which is what tools sort around a vertex or a face, go through a simple
//! sort there. Longer lists with equal values can come out in another order than the original's.

use std::cmp::Ordering;

/// `std::sort` with `less`: insertion up to 32 values, which keeps the order of equal ones.
pub fn std_sort<T>(values: &mut [T], mut less: impl FnMut(&T, &T) -> bool) {
    if values.len() > 32 {
        values.sort_by(|a, b| {
            if less(a, b) {
                Ordering::Less
            } else if less(b, a) {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        });
        return;
    }
    for i in 1..values.len() {
        let Some((sorted, [value, ..])) = values.split_at_mut_checked(i) else { return };
        let at = if sorted.first().is_some_and(|first| less(value, first)) {
            0
        } else {
            sorted.iter().rposition(|v| !less(value, v)).map_or(0, |k| k + 1)
        };
        if let Some(moved) = values.get_mut(at..=i) {
            moved.rotate_right(1);
        }
    }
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
