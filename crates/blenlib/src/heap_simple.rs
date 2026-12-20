// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/BLI_heap_simple.cc (v5.3.1).

//! A min-heap of values with a payload. The standard library's heap would do the same, but items
//! of equal value would come out in another order than the original's.

#[derive(Clone, Debug)]
pub struct HeapSimple<T> {
    tree: Vec<(f32, T)>,
}

impl<T: Copy> Default for HeapSimple<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Copy> HeapSimple<T> {
    /// `BLI_heapsimple_new`.
    #[must_use]
    pub fn new() -> Self {
        Self { tree: Vec::new() }
    }

    #[inline]
    fn value(&self, i: usize) -> f32 {
        self.tree.get(i).map_or(f32::INFINITY, |n| n.0)
    }

    /// `BLI_heapsimple_insert`.
    pub fn insert(&mut self, value: f32, item: T) {
        // `heapsimple_up`.
        let mut i = self.tree.len();
        self.tree.push((value, item));
        while i > 0 {
            let parent = (i - 1) >> 1;
            if value >= self.value(parent) {
                break;
            }
            self.tree.swap(i, parent);
            i = parent;
        }
    }

    /// `BLI_heapsimple_len`.
    #[must_use]
    pub fn len(&self) -> usize {
        self.tree.len()
    }

    /// `BLI_heapsimple_is_empty`.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.tree.is_empty()
    }

    /// `BLI_heapsimple_top_value`.
    #[must_use]
    pub fn top_value(&self) -> Option<f32> {
        self.tree.first().map(|n| n.0)
    }

    /// `BLI_heapsimple_pop_min`.
    pub fn pop_min(&mut self) -> Option<T> {
        if self.tree.is_empty() {
            return None;
        }
        // `heapsimple_down`, the last item starting at the top.
        let (_, item) = self.tree.swap_remove(0);
        let mut i = 0;
        loop {
            let (left, right) = (2 * i + 1, 2 * i + 2);
            let mut smallest = i;
            if left < self.tree.len() && self.value(left) < self.value(i) {
                smallest = left;
            }
            if right < self.tree.len() && self.value(right) < self.value(smallest) {
                smallest = right;
            }
            if smallest == i {
                return Some(item);
            }
            self.tree.swap(i, smallest);
            i = smallest;
        }
    }
}

#[cfg(test)]
mod tests {
    // After source/blender/blenlib/tests/BLI_heap_simple_test.cc (v5.3.1),
    // SPDX-FileCopyrightText: 2023 Blender Authors, SPDX-License-Identifier: Apache-2.0.
    use super::*;

    #[test]
    fn items_come_out_by_value() {
        for n in [0u32, 1, 2, 7, 100, 999] {
            let mut heap = HeapSimple::new();
            // Every number once, in a mixed-up order.
            let step = (0..).map(|k| 611 + 2 * k).find(|s| n == 0 || num_gcd(*s, n) == 1).unwrap();
            (0..n).map(|i| i * step % n.max(1)).for_each(|v| heap.insert(v as f32, v));
            assert_eq!(heap.len(), n as usize);
            for want in 0..n {
                assert_eq!(heap.top_value(), Some(want as f32));
                assert_eq!(heap.pop_min(), Some(want));
            }
            assert!(heap.is_empty() && heap.pop_min().is_none());
        }
    }

    fn num_gcd(a: u32, b: u32) -> u32 {
        if b == 0 { a } else { num_gcd(b, a % b) }
    }
}
