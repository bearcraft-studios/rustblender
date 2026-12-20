// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! A stack that keeps its first `N` items on the call stack, as the original's `Stack` with an
//! inline buffer: a tree search allocates nothing.

#[derive(Debug)]
pub struct Stack<T, const N: usize> {
    inline: [T; N],
    /// Items in `inline`.
    len: usize,
    spill: Vec<T>,
}

impl<T: Copy + Default, const N: usize> Default for Stack<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Copy + Default, const N: usize> Stack<T, N> {
    #[inline]
    #[must_use]
    pub fn new() -> Self {
        Self { inline: [T::default(); N], len: 0, spill: Vec::new() }
    }

    #[inline]
    pub fn push(&mut self, value: T) {
        if let Some(slot) = self.inline.get_mut(self.len) {
            *slot = value;
            self.len += 1;
        } else {
            self.spill.push(value);
        }
    }

    #[inline]
    pub fn pop(&mut self) -> Option<T> {
        if self.len == N
            && let Some(v) = self.spill.pop()
        {
            return Some(v);
        }
        self.len = self.len.checked_sub(1)?;
        self.inline.get(self.len).copied()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_in_first_out_past_the_inline_part() {
        let mut s = Stack::<u32, 4>::new();
        for round in 0..3 {
            (0..10 + round).for_each(|i| s.push(i));
            assert!((0..10 + round).rev().all(|i| s.pop() == Some(i)));
            assert!(s.is_empty() && s.pop().is_none());
        }
    }
}
