// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The blocks of a file being versioned: what the original's `Main` is to its `versioning_*`
//! code, over blocks instead of linked memory.
//!
//! Every block is in the current DNA (see [`crate::upgrade`]). An ID block is followed by the
//! `DATA` blocks it owns (its scope); pointers are the addresses blocks were written at, so
//! following one is finding the block with that address in the scope, as the reader does.
//! Versioning steps read and change typed structs ([`Main::get`], [`Main::modify`]), walk
//! `ListBase`s ([`Main::list`]) and add data ([`Main::add_data`]); writing the blocks out
//! ([`Main::into_blocks`]) gives a current file.
//!
//! Block indices never change while versioning: added blocks go at the end, remember their
//! owner, and take their place after the owner's scope only in [`Main::into_blocks`], so a step
//! may add data while it walks indices it collected before.

use crate::writefile::BlockOut;
use dna::{DnaStruct, Ptr};
use std::borrow::Cow;
use std::collections::HashSet;

/// A file's blocks, open for versioning.
pub struct Main<'a> {
    /// The version and subversion the file was written with (what the steps test).
    pub versionfile: u32,
    pub subversionfile: i32,
    pub blocks: Vec<BlockOut<'a>>,
    /// The number of blocks read from the file; blocks from here on were added.
    read: usize,
    /// The owner (ID block) of each added block, in order.
    added_owner: Vec<usize>,
    /// Blocks whose data was freed: not written (their indices stay taken).
    removed: HashSet<usize>,
    /// Next address handed to new data (above every address in the file).
    next_address: u64,
}

impl<'a> Main<'a> {
    #[must_use]
    pub fn new(versionfile: u32, subversionfile: i32, blocks: Vec<BlockOut<'a>>) -> Main<'a> {
        let top = blocks.iter().map(|b| b.old).max().unwrap_or(0);
        let read = blocks.len();
        Main {
            versionfile,
            subversionfile,
            blocks,
            read,
            added_owner: Vec::new(),
            removed: HashSet::new(),
            next_address: (top | 0xF) + 1,
        }
    }

    /// The blocks in file order: each added block after its owner's scope, in the order added.
    #[must_use]
    pub fn into_blocks(self) -> Vec<BlockOut<'a>> {
        let Main { blocks, read, added_owner, removed, .. } = self;
        let mut added: Vec<Vec<BlockOut<'a>>> = Vec::new();
        added.resize_with(read, Vec::new);
        let mut blocks = blocks.into_iter();
        let mut out: Vec<BlockOut<'a>> = blocks.by_ref().take(read).collect();
        for (k, (b, owner)) in blocks.zip(added_owner).enumerate() {
            if removed.contains(&(read + k)) {
                continue;
            }
            if let Some(list) = added.get_mut(owner) {
                list.push(b);
            }
        }
        // Each owner's scope ends before the next block that is not `DATA`.
        let mut result = Vec::with_capacity(out.len() + added.iter().map(Vec::len).sum::<usize>());
        let mut current: Option<usize> = None;
        for (i, b) in out.drain(..).enumerate() {
            if &b.code != b"DATA" {
                if let Some(list) = current.and_then(|o| added.get_mut(o)) {
                    result.append(list);
                }
                current = Some(i);
            }
            if removed.contains(&i) {
                continue;
            }
            result.push(b);
        }
        if let Some(list) = current.and_then(|o| added.get_mut(o)) {
            result.append(list);
        }
        result
    }

    /// `MAIN_VERSION_FILE_ATLEAST`.
    #[must_use]
    pub fn version_file_atleast(&self, ver: u32, subver: i32) -> bool {
        self.versionfile > ver || (self.versionfile == ver && self.subversionfile >= subver)
    }

    /// Indices of the ID blocks with a two-letter code (`*b"SC"`), in file order.
    #[must_use]
    pub fn ids(&self, code: [u8; 2]) -> Vec<usize> {
        let want = [code[0], code[1], 0, 0];
        self.blocks.iter().enumerate().filter(|(_, b)| b.code == want).map(|(i, _)| i).collect()
    }

    /// The ID block owning block `i` (itself for an ID or other top-level block).
    #[must_use]
    pub fn owner(&self, i: usize) -> usize {
        if let Some(&o) = i.checked_sub(self.read).and_then(|k| self.added_owner.get(k)) {
            return o;
        }
        (0..=i.min(self.read.saturating_sub(1)))
            .rev()
            .find(|&k| self.blocks.get(k).is_some_and(|b| &b.code != b"DATA"))
            .unwrap_or(0)
    }

    /// The block range of an ID's scope as read: the ID block and the `DATA` blocks after it
    /// (blocks added to it are at the end, see [`Main::added_to`]).
    fn scope(&self, owner: usize) -> std::ops::Range<usize> {
        let end = self
            .blocks
            .iter()
            .take(self.read)
            .enumerate()
            .skip(owner + 1)
            .find(|(_, b)| &b.code != b"DATA")
            .map_or(self.read, |(k, _)| k);
        owner..end
    }

    /// The indices of the blocks added to `owner`'s scope.
    fn added_to(&self, owner: usize) -> impl Iterator<Item = usize> + '_ {
        self.added_owner.iter().enumerate().filter(move |&(_, &o)| o == owner).map(|(k, _)| self.read + k)
    }

    /// The block a pointer written in `owner`'s scope points at: in the scope first, then among
    /// the IDs (as the reader looks it up).
    #[must_use]
    pub fn resolve(&self, owner: usize, ptr: Ptr) -> Option<usize> {
        if ptr.is_null() {
            return None;
        }
        let here = |k: &usize| self.blocks.get(*k).is_some_and(|b| b.old == ptr.0);
        self.scope(owner).rev().find(here).or_else(|| self.added_to(owner).find(here)).or_else(|| {
            self.blocks.iter().position(|b| b.old == ptr.0 && b.code[2] == 0 && b.code[3] == 0 && b.code[0] != 0)
        })
    }

    /// The `n`-th struct in block `i`, as `T` (a copy), when the block holds `T`s.
    #[must_use]
    pub fn get<T: DnaStruct>(&self, i: usize, n: usize) -> Option<T> {
        let b = self.blocks.get(i)?;
        if b.sdna_index as usize != T::SDNA_INDEX {
            return None;
        }
        let size = size_of::<T>();
        let bytes = b.data.get(n * size..(n + 1) * size)?;
        Some(bytemuck::pod_read_unaligned(bytes))
    }

    /// Changes the `n`-th struct in block `i` (when it holds `T`s). Returns whether it did.
    pub fn modify<T: DnaStruct>(&mut self, i: usize, n: usize, f: impl FnOnce(&mut T)) -> bool {
        let Some(mut v) = self.get::<T>(i, n) else { return false };
        f(&mut v);
        let size = size_of::<T>();
        let Some(b) = self.blocks.get_mut(i) else { return false };
        match b.data.to_mut().get_mut(n * size..(n + 1) * size) {
            Some(dst) => {
                dst.copy_from_slice(bytemuck::bytes_of(&v));
                true
            }
            None => false,
        }
    }

    /// The blocks of a `ListBase` whose first pointer is `first`, written in `owner`'s scope,
    /// following each struct's `next` (its first member, as in every DNA list).
    #[must_use]
    pub fn list(&self, owner: usize, first: Ptr) -> Vec<usize> {
        let mut out = Vec::new();
        let mut next = first;
        while let Some(k) = self.resolve(owner, next) {
            if out.contains(&k) || out.len() > self.blocks.len() {
                break;
            }
            out.push(k);
            next = self
                .blocks
                .get(k)
                .and_then(|b| b.data.get(..8))
                .and_then(|d| d.try_into().ok())
                .map_or(Ptr::NULL, |a: [u8; 8]| Ptr(u64::from_le_bytes(a)));
        }
        out
    }

    /// Adds `items` as one new `DATA` block at the end of `owner`'s scope; returns its address.
    pub fn add_data<T: DnaStruct>(&mut self, owner: usize, items: &[T]) -> Ptr {
        self.add_block(owner, T::SDNA_INDEX as u32, items.len(), bytemuck::cast_slice(items).to_vec())
    }

    /// Adds raw bytes (a string, an array of numbers) as a new `DATA` block at the end of
    /// `owner`'s scope, as `writedata` writes them (struct 0, one item); returns its address.
    pub fn add_raw(&mut self, owner: usize, bytes: Vec<u8>) -> Ptr {
        self.add_block(owner, 0, 1, bytes)
    }

    fn add_block(&mut self, owner: usize, sdna_index: u32, nr: usize, data: Vec<u8>) -> Ptr {
        // Data added to added data belongs to the same ID.
        let owner = self.owner(owner);
        let old = self.next_address;
        self.next_address += 16 * (data.len() as u64 / 16 + 1);
        self.blocks.push(BlockOut { code: *b"DATA", sdna_index, old, nr, data: Cow::Owned(data) });
        self.added_owner.push(owner);
        Ptr(old)
    }

    /// Replaces block `i`'s contents with `items` (same address).
    pub fn set_array<T: DnaStruct>(&mut self, i: usize, items: &[T]) {
        if let Some(b) = self.blocks.get_mut(i) {
            b.sdna_index = T::SDNA_INDEX as u32;
            b.nr = items.len();
            b.data = Cow::Owned(bytemuck::cast_slice(items).to_vec());
        }
    }

    /// Frees block `i`: it is not written. Pointers to it must be gone too.
    pub fn remove(&mut self, i: usize) {
        self.removed.insert(i);
    }

    /// Puts the elements of block `i` (as many as `order` has, of equal size) in a new order:
    /// element `order[k]` becomes element `k`.
    pub fn reorder(&mut self, i: usize, order: &[usize]) {
        let Some(b) = self.blocks.get_mut(i) else { return };
        let Some(size) = b.data.len().checked_div(order.len()).filter(|&s| s > 0 && s * order.len() == b.data.len())
        else {
            return;
        };
        let moved: Vec<u8> =
            order.iter().filter_map(|&k| b.data.get(k * size..(k + 1) * size)).flatten().copied().collect();
        if moved.len() == b.data.len() {
            b.data = Cow::Owned(moved);
        }
    }

    /// Overwrites `bytes.len()` bytes of block `i` at `offset` (a member of a struct whose type
    /// the caller knows only by its head).
    pub fn set_bytes(&mut self, i: usize, offset: usize, bytes: &[u8]) {
        if let Some(dst) = self.blocks.get_mut(i).and_then(|b| b.data.to_mut().get_mut(offset..offset + bytes.len())) {
            dst.copy_from_slice(bytes);
        }
    }

    /// Replaces block `i`'s contents with one struct of DNA struct `sdna_index`, as bytes (same
    /// address).
    pub fn set_raw(&mut self, i: usize, sdna_index: usize, bytes: Vec<u8>) {
        if let Some(b) = self.blocks.get_mut(i) {
            b.sdna_index = sdna_index as u32;
            b.nr = 1;
            b.data = Cow::Owned(bytes);
        }
    }

    /// The structs in block `i` as `T`s (copies), when it holds `T`s.
    #[must_use]
    pub fn get_all<T: DnaStruct>(&self, i: usize) -> Vec<T> {
        let Some(b) = self.blocks.get(i) else { return Vec::new() };
        if b.sdna_index as usize != T::SDNA_INDEX {
            return Vec::new();
        }
        let size = size_of::<T>().max(1);
        b.data.chunks_exact(size).take(b.nr).map(bytemuck::pod_read_unaligned).collect()
    }

    /// The bytes of block `i`.
    #[must_use]
    pub fn data(&self, i: usize) -> &[u8] {
        self.blocks.get(i).map_or(&[] as &[u8], |b| &*b.data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(code: &[u8; 4], old: u64) -> BlockOut<'static> {
        BlockOut { code: *code, sdna_index: 0, old, nr: 1, data: Cow::Owned(vec![0; 8]) }
    }

    /// Adding data to one ID leaves every index where it was; the written order puts the new
    /// blocks at the end of their owners' scopes.
    #[test]
    fn added_blocks_keep_indices_and_join_their_owners() {
        let blocks = vec![
            block(b"GLOB", 0x10),
            block(b"SC\0\0", 0x100),
            block(b"DATA", 0x110),
            block(b"SC\0\0", 0x200),
            block(b"DATA", 0x210),
            block(b"DNA1", 0),
        ];
        let mut main = Main::new(503, 0, blocks);
        let scenes = main.ids(*b"SC");
        assert_eq!(scenes, [1, 3]);
        let a = main.add_raw(1, vec![1; 4]);
        let b = main.add_raw(3, vec![2; 4]);
        let a2 = main.add_raw(1, vec![3; 4]);
        // Data added under added data goes to the same ID.
        let a3 = main.add_raw(main.resolve(1, a).unwrap(), vec![4; 4]);
        assert_eq!(main.ids(*b"SC"), scenes, "indices moved");
        assert_eq!(main.resolve(1, a).map(|i| main.owner(i)), Some(1));
        assert_eq!(main.resolve(3, b).map(|i| main.owner(i)), Some(3));
        assert!(main.resolve(1, b).is_none(), "another scope's data");
        let order: Vec<u64> = main.into_blocks().iter().map(|b| b.old).collect();
        assert_eq!(order, [0x10, 0x100, 0x110, a.0, a2.0, a3.0, 0x200, 0x210, b.0, 0]);
    }

    #[test]
    fn freed_blocks_are_not_written_and_elements_move() {
        let mut main = Main::new(503, 0, vec![block(b"ME\0\0", 0x100), block(b"DATA", 0x110), block(b"DATA", 0x120)]);
        let a = main.add_raw(0, vec![1, 1, 2, 2, 3, 3]);
        let b = main.add_raw(0, vec![9]);
        let i = main.resolve(0, a).unwrap();
        main.reorder(i, &[2, 0, 1]);
        assert_eq!(main.data(i), [3, 3, 1, 1, 2, 2]);
        // Not a whole number of elements: left alone.
        main.reorder(i, &[0, 1, 2, 3]);
        assert_eq!(main.data(i), [3, 3, 1, 1, 2, 2]);
        main.remove(1);
        main.remove(main.resolve(0, b).unwrap());
        let order: Vec<u64> = main.into_blocks().iter().map(|b| b.old).collect();
        assert_eq!(order, [0x100, 0x120, a.0]);
    }
}
