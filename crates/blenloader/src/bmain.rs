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
//! `ListBase`s ([`Main::list`]) and add data ([`Main::add_data`]); writing the blocks out gives a
//! current file.

use crate::writefile::BlockOut;
use dna::{DnaStruct, Ptr};
use std::borrow::Cow;

/// A file's blocks, open for versioning.
pub struct Main<'a> {
    /// The version and subversion the file was written with (what the steps test).
    pub versionfile: u32,
    pub subversionfile: i32,
    pub blocks: Vec<BlockOut<'a>>,
    /// Next address handed to new data (above every address in the file).
    next_address: u64,
}

impl<'a> Main<'a> {
    #[must_use]
    pub fn new(versionfile: u32, subversionfile: i32, blocks: Vec<BlockOut<'a>>) -> Main<'a> {
        let top = blocks.iter().map(|b| b.old).max().unwrap_or(0);
        Main { versionfile, subversionfile, blocks, next_address: (top | 0xF) + 1 }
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
        (0..=i.min(self.blocks.len().saturating_sub(1)))
            .rev()
            .find(|&k| self.blocks.get(k).is_some_and(|b| &b.code != b"DATA"))
            .unwrap_or(0)
    }

    /// The block range of an ID's scope: the ID block and the `DATA` blocks after it.
    fn scope(&self, owner: usize) -> std::ops::Range<usize> {
        let end = self
            .blocks
            .iter()
            .enumerate()
            .skip(owner + 1)
            .find(|(_, b)| &b.code != b"DATA")
            .map_or(self.blocks.len(), |(k, _)| k);
        owner..end
    }

    /// The block a pointer written in `owner`'s scope points at: in the scope first, then among
    /// the IDs (as the reader looks it up).
    #[must_use]
    pub fn resolve(&self, owner: usize, ptr: Ptr) -> Option<usize> {
        if ptr.is_null() {
            return None;
        }
        self.scope(owner).rev().find(|&k| self.blocks.get(k).is_some_and(|b| b.old == ptr.0)).or_else(|| {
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
        let at = self.scope(owner).end;
        let old = self.next_address;
        self.next_address += 16 * (data.len() as u64 / 16 + 1);
        self.blocks.insert(at, BlockOut { code: *b"DATA", sdna_index, old, nr, data: Cow::Owned(data) });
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
