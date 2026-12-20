// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After source/blender/blenlib/BLI_vector_set.hh and BLI_disjoint_set.hh (v5.3.1).
//
// The original's `Vector` is our `Vec`, its `Map` and `Set` are hash tables whose order nothing may
// rely on: use `HashMap` and `HashSet` with `rustc_hash`. `VectorSet` has an order, so it is here.

//! [`VectorSet`]: a set that remembers the order things were added in. [`DisjointSet`]: which items
//! hang together.

use std::collections::HashMap;
use std::hash::{BuildHasher, Hash, RandomState};

/// `VectorSet<Key>`.
#[derive(Clone, Debug, Default)]
pub struct VectorSet<K, S = RandomState> {
    keys: Vec<K>,
    places: HashMap<K, usize, S>,
}

impl<K: Hash + Eq + Clone, S: BuildHasher + Default> VectorSet<K, S> {
    #[must_use]
    pub fn new() -> Self {
        Self { keys: Vec::new(), places: HashMap::default() }
    }

    /// `add`: whether it is new.
    pub fn add(&mut self, key: K) -> bool {
        let n = self.keys.len();
        self.index_of_or_add(key) == n
    }

    /// `index_of_or_add`.
    pub fn index_of_or_add(&mut self, key: K) -> usize {
        let next = self.keys.len();
        let at = *self.places.entry(key.clone()).or_insert(next);
        if at == next {
            self.keys.push(key);
        }
        at
    }

    /// `index_of_try`.
    #[must_use]
    pub fn index_of(&self, key: &K) -> Option<usize> {
        self.places.get(key).copied()
    }

    #[must_use]
    pub fn contains(&self, key: &K) -> bool {
        self.places.contains_key(key)
    }

    /// `remove`: the last key takes the place of the removed one.
    pub fn remove(&mut self, key: &K) -> bool {
        let Some(at) = self.places.remove(key) else { return false };
        self.keys.swap_remove(at);
        if let Some(place) = self.keys.get(at).and_then(|moved| self.places.get_mut(moved)) {
            *place = at;
        }
        true
    }

    /// `pop`: the key added last.
    pub fn pop(&mut self) -> Option<K> {
        let key = self.keys.pop()?;
        self.places.remove(&key);
        Some(key)
    }

    /// `as_span`.
    #[must_use]
    pub fn as_slice(&self) -> &[K] {
        &self.keys
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.keys.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }
}

/// `DisjointSet`: union-find with the original's choice of roots.
#[derive(Clone, Debug)]
pub struct DisjointSet {
    parents: Vec<u32>,
    ranks: Vec<u32>,
}

impl DisjointSet {
    /// Every item by itself.
    #[must_use]
    pub fn new(size: usize) -> Self {
        Self { parents: (0..size as u32).collect(), ranks: vec![0; size] }
    }

    fn parent(&self, x: usize) -> usize {
        self.parents.get(x).map_or(x, |&p| p as usize)
    }

    /// `find_root`.
    pub fn find_root(&mut self, x: usize) -> usize {
        let mut root = x;
        while self.parent(root) != root {
            root = self.parent(root);
        }
        // The way there gets shorter for the next time.
        let mut at = x;
        while self.parent(at) != root {
            let next = self.parent(at);
            if let Some(p) = self.parents.get_mut(at) {
                *p = root as u32;
            }
            at = next;
        }
        root
    }

    /// `join`.
    pub fn join(&mut self, x: usize, y: usize) {
        let (mut r1, mut r2) = (self.find_root(x), self.find_root(y));
        if r1 == r2 {
            return;
        }
        let rank = |s: &Self, i: usize| s.ranks.get(i).copied().unwrap_or(0);
        if rank(self, r1) < rank(self, r2) {
            (r1, r2) = (r2, r1);
        }
        if let Some(p) = self.parents.get_mut(r2) {
            *p = r1 as u32;
        }
        if rank(self, r1) == rank(self, r2)
            && let Some(r) = self.ranks.get_mut(r1)
        {
            *r += 1;
        }
    }

    /// `in_same_set`.
    pub fn in_same_set(&mut self, x: usize, y: usize) -> bool {
        self.find_root(x) == self.find_root(y)
    }

    /// The set of each item, numbered in the order of their first items; and how many there are.
    pub fn calc_reduced_ids(&mut self) -> (Vec<u32>, usize) {
        let mut ids = vec![u32::MAX; self.parents.len()];
        let mut count = 0;
        let out = (0..self.parents.len())
            .map(|x| {
                let root = self.find_root(x);
                let Some(id) = ids.get_mut(root) else { return 0 };
                if *id == u32::MAX {
                    *id = count;
                    count += 1;
                }
                *id
            })
            .collect();
        (out, count as usize)
    }
}

#[cfg(test)]
mod tests {
    // After source/blender/blenlib/tests/BLI_vector_set_test.cc and BLI_disjoint_set_test.cc (v5.3.1),
    // SPDX-FileCopyrightText: 2023 Blender Authors, SPDX-License-Identifier: Apache-2.0.
    use super::*;

    #[test]
    fn the_order_of_adding() {
        let mut s: VectorSet<i32> = VectorSet::new();
        assert!(s.add(5) && s.add(3) && !s.add(5) && s.add(9) && s.add(1));
        assert_eq!((s.as_slice(), s.index_of(&9), s.index_of(&7)), (&[5, 3, 9, 1][..], Some(2), None));
        assert!(s.remove(&5) && !s.remove(&5));
        assert_eq!((s.as_slice(), s.index_of(&1)), (&[1, 3, 9][..], Some(0)));
        assert_eq!((s.index_of_or_add(3), s.index_of_or_add(4), s.pop(), s.len()), (1, 3, Some(4), 3));
        assert!(!s.contains(&4) && !s.is_empty());
    }

    #[test]
    fn joining_sets() {
        let mut d = DisjointSet::new(6);
        assert!(!d.in_same_set(1, 2));
        d.join(1, 2);
        d.join(3, 4);
        assert!(d.in_same_set(1, 2) && !d.in_same_set(1, 4));
        d.join(1, 4);
        assert!(d.in_same_set(2, 3) && !d.in_same_set(0, 5));
        assert_eq!(d.calc_reduced_ids(), (vec![0, 1, 1, 1, 1, 2], 3));
    }
}
