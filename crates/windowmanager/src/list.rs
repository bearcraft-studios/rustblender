// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! An ordered list whose items keep their handle while the list changes: what a `ListBase` with
//! pointers to its items is in the original. A handle never means another item later.

use std::fmt;
use std::marker::PhantomData;

/// A handle to a `T` in an [`IdList`].
pub struct Id<T> {
    raw: u32,
    of: PhantomData<fn() -> T>,
}

impl<T> Id<T> {
    /// The handle's number, for logs and tests.
    #[must_use]
    pub fn raw(self) -> u32 {
        self.raw
    }
}

impl<T> Clone for Id<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Id<T> {}

impl<T> PartialEq for Id<T> {
    fn eq(&self, other: &Self) -> bool {
        self.raw == other.raw
    }
}

impl<T> Eq for Id<T> {}

impl<T> std::hash::Hash for Id<T> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.raw.hash(state);
    }
}

impl<T> fmt::Debug for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{}", self.raw)
    }
}

/// An item with its handle's number.
pub type Entry<T> = (u32, T);

/// The list. Interface lists hold tens of items at most, so looking one up walks the list.
#[derive(Clone, Debug)]
pub struct IdList<T> {
    items: Vec<(u32, T)>,
    next: u32,
}

impl<T> Default for IdList<T> {
    fn default() -> Self {
        IdList { items: Vec::new(), next: 1 }
    }
}

impl<T> IdList<T> {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn fresh(&mut self) -> u32 {
        let raw = self.next;
        self.next = self.next.wrapping_add(1).max(1);
        raw
    }

    /// `BLI_addtail`.
    pub fn push(&mut self, item: T) -> Id<T> {
        let raw = self.fresh();
        self.items.push((raw, item));
        Id { raw, of: PhantomData }
    }

    /// `BLI_addhead`.
    pub fn push_front(&mut self, item: T) -> Id<T> {
        let raw = self.fresh();
        self.items.insert(0, (raw, item));
        Id { raw, of: PhantomData }
    }

    /// `BLI_remlink`: takes the item out.
    pub fn remove(&mut self, id: Id<T>) -> Option<T> {
        let at = self.position(id)?;
        Some(self.items.remove(at).1)
    }

    /// `BLI_remlink` and `BLI_addhead`: moves an item to the front, its handle kept.
    pub fn move_to_front(&mut self, id: Id<T>) {
        if let Some(at) = self.position(id) {
            let item = self.items.remove(at);
            self.items.insert(0, item);
        }
    }

    /// `BLI_findindex`.
    #[must_use]
    pub fn position(&self, id: Id<T>) -> Option<usize> {
        self.items.iter().position(|(raw, _)| *raw == id.raw)
    }

    /// `BLI_findlink`: the handle of the `n`-th item.
    #[must_use]
    pub fn id_at(&self, n: usize) -> Option<Id<T>> {
        self.items.get(n).map(|(raw, _)| Id { raw: *raw, of: PhantomData })
    }

    #[must_use]
    pub fn at(&self, n: usize) -> Option<&T> {
        self.items.get(n).map(|(_, t)| t)
    }

    pub fn at_mut(&mut self, n: usize) -> Option<&mut T> {
        self.items.get_mut(n).map(|(_, t)| t)
    }

    /// The items before and from `n` on, to read one while another changes.
    pub fn split_at_mut(&mut self, n: usize) -> (&mut [Entry<T>], &mut [Entry<T>]) {
        let n = n.min(self.items.len());
        self.items.split_at_mut(n)
    }

    #[must_use]
    pub fn get(&self, id: Id<T>) -> Option<&T> {
        self.items.iter().find(|(raw, _)| *raw == id.raw).map(|(_, t)| t)
    }

    pub fn get_mut(&mut self, id: Id<T>) -> Option<&mut T> {
        self.items.iter_mut().find(|(raw, _)| *raw == id.raw).map(|(_, t)| t)
    }

    #[must_use]
    pub fn contains(&self, id: Id<T>) -> bool {
        self.position(id).is_some()
    }

    #[must_use]
    pub fn first(&self) -> Option<&T> {
        self.items.first().map(|(_, t)| t)
    }

    pub fn first_mut(&mut self) -> Option<&mut T> {
        self.items.first_mut().map(|(_, t)| t)
    }

    #[must_use]
    pub fn first_id(&self) -> Option<Id<T>> {
        self.id_at(0)
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &T> + ExactSizeIterator {
        self.items.iter().map(|(_, t)| t)
    }

    pub fn iter_mut(&mut self) -> impl DoubleEndedIterator<Item = &mut T> + ExactSizeIterator {
        self.items.iter_mut().map(|(_, t)| t)
    }

    pub fn iter_ids(&self) -> impl DoubleEndedIterator<Item = (Id<T>, &T)> + ExactSizeIterator {
        self.items.iter().map(|(raw, t)| (Id { raw: *raw, of: PhantomData }, t))
    }

    pub fn iter_ids_mut(&mut self) -> impl DoubleEndedIterator<Item = (Id<T>, &mut T)> + ExactSizeIterator {
        self.items.iter_mut().map(|(raw, t)| (Id { raw: *raw, of: PhantomData }, t))
    }

    /// The handles in order, to walk a list that changes meanwhile.
    #[must_use]
    pub fn ids(&self) -> Vec<Id<T>> {
        self.iter_ids().map(|(id, _)| id).collect()
    }

    pub fn retain(&mut self, mut keep: impl FnMut(Id<T>, &mut T) -> bool) {
        self.items.retain_mut(|(raw, t)| keep(Id { raw: *raw, of: PhantomData }, t));
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// `BLI_listbase_is_single`.
    #[must_use]
    pub fn is_single(&self) -> bool {
        self.items.len() == 1
    }
}

#[cfg(test)]
mod tests {
    use super::IdList;

    #[test]
    fn handles_outlive_changes_around_them() {
        let mut l = IdList::new();
        let (a, b, c) = (l.push('a'), l.push('b'), l.push('c'));
        assert_eq!(l.remove(a), Some('a'));
        let d = l.push_front('d');
        assert_eq!(l.iter().collect::<String>(), "dbc");
        assert_eq!((l.get(b), l.get(c), l.get(a), l.get(d)), (Some(&'b'), Some(&'c'), None, Some(&'d')));
        l.move_to_front(c);
        assert_eq!(l.iter().collect::<String>(), "cdb");
        assert_eq!(l.position(c), Some(0));
        // A new item never takes a removed one's handle.
        assert_ne!(l.push('e').raw(), a.raw());
    }
}
