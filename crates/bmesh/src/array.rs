// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The small arrays the original's code works in, safe to index.

use std::ops::{Index, IndexMut};

/// An array of values that can be indexed like the original's: a bad index (a bug, and an assertion
/// in debug builds) gives a spare element instead of a crash.
#[derive(Clone, Debug, Default)]
pub struct Array<T> {
    items: Vec<T>,
    spare: T,
}

impl<T: Clone + Default> Array<T> {
    /// `len` default values.
    #[must_use]
    pub fn new(len: usize) -> Self {
        Self { items: vec![T::default(); len], spare: T::default() }
    }

    /// `len` times `value`.
    #[must_use]
    pub fn filled(len: usize, value: T) -> Self {
        Self { items: vec![value; len], spare: T::default() }
    }

    /// An empty array with room for `n`.
    #[must_use]
    pub fn with_capacity(n: usize) -> Self {
        Self { items: Vec::with_capacity(n), spare: T::default() }
    }

    pub fn push(&mut self, value: T) {
        self.items.push(value);
    }

    pub fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }

    pub fn truncate(&mut self, len: usize) {
        self.items.truncate(len);
    }

    pub fn resize(&mut self, len: usize, value: T) {
        self.items.resize(len, value);
    }

    /// The values as a plain vector.
    #[must_use]
    pub fn into_vec(self) -> Vec<T> {
        self.items
    }
}

impl<T: Clone + Default> From<Vec<T>> for Array<T> {
    fn from(items: Vec<T>) -> Self {
        Self { items, spare: T::default() }
    }
}

impl<T: Clone + Default> FromIterator<T> for Array<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self { items: iter.into_iter().collect(), spare: T::default() }
    }
}

impl<T: Clone + Default> Extend<T> for Array<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        self.items.extend(iter);
    }
}

/// What slices have. It isn't one by itself: then indexing would be the kind that can panic.
impl<T> Array<T> {
    #[must_use]
    pub fn as_slice(&self) -> &[T] {
        &self.items
    }

    pub fn as_mut_slice(&mut self) -> &mut [T] {
        &mut self.items
    }

    #[inline]
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The value at `i`, if there is one.
    #[must_use]
    pub fn at(&self, i: usize) -> Option<&T> {
        self.items.get(i)
    }

    #[must_use]
    pub fn first(&self) -> Option<&T> {
        self.items.first()
    }

    #[must_use]
    pub fn last(&self) -> Option<&T> {
        self.items.last()
    }

    pub fn last_mut(&mut self) -> Option<&mut T> {
        self.items.last_mut()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.items.iter()
    }

    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, T> {
        self.items.iter_mut()
    }

    pub fn swap(&mut self, a: usize, b: usize) {
        if a < self.items.len() && b < self.items.len() {
            self.items.swap(a, b);
        }
    }

    pub fn reverse(&mut self) {
        self.items.reverse();
    }

    #[must_use]
    pub fn contains(&self, value: &T) -> bool
    where
        T: PartialEq,
    {
        self.items.contains(value)
    }

    #[must_use]
    pub fn to_vec(&self) -> Vec<T>
    where
        T: Clone,
    {
        self.items.clone()
    }
}

impl<T> Index<usize> for Array<T> {
    type Output = T;

    #[inline]
    fn index(&self, i: usize) -> &T {
        debug_assert!(i < self.items.len(), "index {i} of {}", self.items.len());
        self.items.get(i).unwrap_or(&self.spare)
    }
}

impl<T> IndexMut<usize> for Array<T> {
    #[inline]
    fn index_mut(&mut self, i: usize) -> &mut T {
        debug_assert!(i < self.items.len(), "index {i} of {}", self.items.len());
        match self.items.get_mut(i) {
            Some(v) => v,
            None => &mut self.spare,
        }
    }
}

impl<'a, T> IntoIterator for &'a Array<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut Array<T> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter_mut()
    }
}

impl<T> IntoIterator for Array<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(debug_assertions, should_panic(expected = "index 3 of 3"))]
    fn a_bad_index_is_harmless_in_release() {
        let mut a: Array<i32> = [1, 2, 3].into_iter().collect();
        a[1] = 5;
        assert_eq!((a[0], a[1], a.len()), (1, 5, 3));
        a[3] = 7;
        assert_eq!(a.into_vec(), [1, 5, 3]);
    }
}
