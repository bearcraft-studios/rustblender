// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/BLI_heap.cc (v5.3.1). Where the original hands out
// pointers to its nodes, items here are known by a number the caller chooses.

//! A min-heap whose items can change their value or be taken out; items of equal value come out in
//! the original's order.

#[derive(Clone, Copy, Debug)]
struct Node<T> {
    value: f32,
    key: u32,
    item: T,
}

/// `Heap`. Keys are small numbers (a table of their places is kept).
#[derive(Clone, Debug, Default)]
pub struct Heap<T> {
    tree: Vec<Node<T>>,
    /// Where each key's node is in `tree`; `u32::MAX` when it isn't.
    place: Vec<u32>,
}

impl<T: Copy> Heap<T> {
    /// `BLI_heap_new`.
    #[must_use]
    pub fn new() -> Self {
        Self { tree: Vec::new(), place: Vec::new() }
    }

    fn value(&self, i: usize) -> f32 {
        self.tree.get(i).map_or(f32::INFINITY, |n| n.value)
    }

    fn set_place(&mut self, i: usize) {
        if let Some(n) = self.tree.get(i)
            && let Some(p) = self.place.get_mut(n.key as usize)
        {
            *p = i as u32;
        }
    }

    /// `heap_swap`.
    fn swap(&mut self, i: usize, j: usize) {
        self.tree.swap(i, j);
        self.set_place(i);
        self.set_place(j);
    }

    /// `heap_down`.
    fn down(&mut self, mut i: usize) {
        loop {
            let mut smallest = i;
            for child in [2 * i + 1, 2 * i + 2] {
                if child < self.tree.len() && self.value(child) < self.value(smallest) {
                    smallest = child;
                }
            }
            if smallest == i {
                return;
            }
            self.swap(i, smallest);
            i = smallest;
        }
    }

    /// `heap_up`: also past a parent of the same value.
    fn up(&mut self, mut i: usize) {
        while i > 0 {
            let parent = (i - 1) >> 1;
            if self.value(parent) < self.value(i) {
                return;
            }
            self.swap(parent, i);
            i = parent;
        }
    }

    fn find(&self, key: u32) -> Option<usize> {
        self.place.get(key as usize).filter(|&&p| p != u32::MAX).map(|&p| p as usize)
    }

    /// `BLI_heap_insert_or_update`.
    pub fn insert_or_update(&mut self, key: u32, value: f32, item: T) {
        if let Some(i) = self.find(key) {
            let Some(node) = self.tree.get_mut(i) else { return };
            let old = std::mem::replace(node, Node { value, key, item }).value;
            if value < old {
                self.up(i);
            } else if value > old {
                self.down(i);
            }
            return;
        }
        if self.place.len() <= key as usize {
            self.place.resize(key as usize + 1, u32::MAX);
        }
        let i = self.tree.len();
        self.tree.push(Node { value, key, item });
        self.set_place(i);
        self.up(i);
    }

    /// `BLI_heap_len`.
    #[must_use]
    pub fn len(&self) -> usize {
        self.tree.len()
    }

    /// `BLI_heap_is_empty`.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.tree.is_empty()
    }

    /// `BLI_heap_top_value`.
    #[must_use]
    pub fn top_value(&self) -> Option<f32> {
        self.tree.first().map(|n| n.value)
    }

    /// `BLI_heap_top`: the key and item with the smallest value.
    #[must_use]
    pub fn top(&self) -> Option<(u32, T)> {
        self.tree.first().map(|n| (n.key, n.item))
    }

    /// `BLI_heap_node_value`: the value a key has; `None` when it isn't in the heap.
    #[must_use]
    pub fn value_of(&self, key: u32) -> Option<f32> {
        self.find(key).map(|i| self.value(i))
    }

    /// `BLI_heap_node_ptr`: the item with a key, if it is in the heap.
    #[must_use]
    pub fn item_of(&self, key: u32) -> Option<T> {
        self.find(key).and_then(|i| self.tree.get(i)).map(|n| n.item)
    }

    /// `BLI_heap_pop_min`.
    pub fn pop_min(&mut self) -> Option<T> {
        let last = self.tree.len().checked_sub(1)?;
        self.swap(0, last);
        let node = self.tree.pop()?;
        if let Some(p) = self.place.get_mut(node.key as usize) {
            *p = u32::MAX;
        }
        self.down(0);
        Some(node.item)
    }

    /// `BLI_heap_remove` (nothing happens when the key isn't there).
    pub fn remove(&mut self, key: u32) {
        let Some(mut i) = self.find(key) else { return };
        while i > 0 {
            let parent = (i - 1) >> 1;
            self.swap(parent, i);
            i = parent;
        }
        self.pop_min();
    }
}

#[cfg(test)]
mod tests {
    // After source/blender/blenlib/tests/BLI_heap_test.cc (v5.3.1), SPDX-FileCopyrightText:
    // 2023 Blender Authors, SPDX-License-Identifier: Apache-2.0.
    use super::*;

    #[test]
    fn updates_and_removals_keep_the_order() {
        let n = 500u32;
        let mut heap = Heap::new();
        let value = |i: u32| ((i * 211) % n) as f32;
        (0..n).for_each(|i| heap.insert_or_update(i, 0.0, i));
        (0..n).for_each(|i| heap.insert_or_update(i, value(i), i));
        (0..n).step_by(3).for_each(|i| heap.remove(i));
        heap.remove(0);
        let mut want: Vec<u32> = (0..n).filter(|i| i % 3 != 0).collect();
        want.sort_by(|&a, &b| value(a).total_cmp(&value(b)));
        assert_eq!(heap.top_value(), want.first().map(|&i| value(i)));
        let got: Vec<u32> = std::iter::from_fn(|| heap.pop_min()).collect();
        assert_eq!(got, want);
        assert!(heap.is_empty());
    }
}
