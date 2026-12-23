// SPDX-FileCopyrightText: 2026 RustBlender authors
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
use rustc_hash::{FxHashMap, FxHashSet};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

/// A `ListBase` inside a block: the block holding it and its byte offset there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ListAt {
    pub block: usize,
    pub offset: usize,
}

/// Where new IDs stand in the file: before or after one of its own, or after all of them.
#[derive(Default)]
struct NewIds {
    before: FxHashMap<usize, Vec<usize>>,
    after: FxHashMap<usize, Vec<usize>>,
    last: Vec<usize>,
}

/// A file's blocks, open for versioning.
pub struct Main<'a> {
    /// The version and subversion the file was written with (what the steps test).
    pub versionfile: u32,
    pub subversionfile: i32,
    pub blocks: Vec<BlockOut<'a>>,
    /// The number of blocks read from the file; blocks from here on were added.
    read: usize,
    /// The owner of every block: itself for an ID or other top-level block, else the ID block
    /// whose scope it is in. Added IDs own themselves.
    owner_of: Vec<usize>,
    /// The blocks of each scope by address, and the top-level ID blocks by address.
    in_scope: FxHashMap<(usize, u64), usize>,
    ids_at: FxHashMap<u64, usize>,
    /// Blocks whose data was freed: not written (their indices stay taken).
    removed: FxHashSet<usize>,
    /// The IDs added, made of data of another ID or renamed, in that order: sorted in by name.
    placed_ids: Vec<usize>,
    /// Next address handed to new data (above every address in the file).
    next_address: u64,
    /// Steps (or parts of them) this file has data for that are not ported: said to the user
    /// after an upgrade, each once.
    pub missed: BTreeSet<String>,
    /// Those of `missed` without which the original can crash on the upgraded file.
    pub dangerous: BTreeSet<String>,
    /// The SDNA the file was written with, for steps that ask what it had.
    sdna: Option<&'a makesdna::Sdna>,
}

impl<'a> Main<'a> {
    #[must_use]
    pub fn new(versionfile: u32, subversionfile: i32, blocks: Vec<BlockOut<'a>>) -> Main<'a> {
        let top = blocks.iter().map(|b| b.old).max().unwrap_or(0);
        let read = blocks.len();
        let mut main = Main {
            versionfile,
            subversionfile,
            blocks: Vec::new(),
            read,
            owner_of: Vec::with_capacity(read),
            in_scope: FxHashMap::default(),
            ids_at: FxHashMap::default(),
            removed: FxHashSet::default(),
            placed_ids: Vec::new(),
            // Well above the file's: pointers to what isn't written have the numbers right after its data's.
            next_address: (top | 0xFFFF_FFFF) + 1,
            missed: BTreeSet::new(),
            dangerous: BTreeSet::new(),
            sdna: None,
        };
        let mut owner = 0;
        for (i, b) in blocks.iter().enumerate() {
            if &b.code != b"DATA" {
                owner = i;
            }
            main.index(i, owner, b);
        }
        main.blocks = blocks;
        main
    }

    /// With the SDNA the file was written with.
    #[must_use]
    pub fn with_sdna(mut self, sdna: &'a makesdna::Sdna) -> Main<'a> {
        self.sdna = Some(sdna);
        self
    }

    /// `DNA_struct_member_exists(fd->filesdna, ...)`: whether the file's struct had a member, both by
    /// their names in files.
    #[must_use]
    pub fn file_has(&self, structure: &str, member: &str) -> bool {
        self.sdna.and_then(|s| s.struct_by_name(structure)).is_some_and(|s| s.member(member).is_some())
    }

    /// `DNA_struct_exists(fd->filesdna, ...)`.
    #[must_use]
    pub fn file_has_struct(&self, structure: &str) -> bool {
        self.sdna.is_some_and(|s| s.struct_by_name(structure).is_some())
    }

    /// Remembers where block `i` is: in `owner`'s scope, and among the IDs when it is one. Within
    /// a scope the last block written at an address wins, among the IDs the first.
    fn index(&mut self, i: usize, owner: usize, b: &BlockOut<'_>) {
        self.owner_of.push(owner);
        self.in_scope.insert((owner, b.old), i);
        if b.code[2] == 0 && b.code[3] == 0 && b.code[0] != 0 {
            self.ids_at.entry(b.old).or_insert(i);
        }
    }

    /// Whether a block was added after reading.
    #[must_use]
    pub fn is_added(&self, i: usize) -> bool {
        i >= self.read
    }

    /// The name (without the code of its type) of an ID of this file, `None` for one of a library
    /// packed into it.
    #[must_use]
    pub fn local_id_name(&self, i: usize) -> Option<String> {
        let id = self.id(i).filter(|id| id.lib.is_null())?;
        Some(dna::str_of(id.name.get(2..)?).into_owned())
    }

    /// The `ID` an ID block starts with.
    fn id(&self, i: usize) -> Option<dna::ID> {
        bytemuck::try_pod_read_unaligned(self.data(i).get(..size_of::<dna::ID>())?).ok()
    }

    /// `id_sort_by_name`: where in `ids`, the other IDs of its type in the order of the file, a new
    /// one is put: by name, whatever the case, before the first that comes after it. The original
    /// looks from the end in steps of 512, which matters where the file's own are not in order.
    fn place_by_name(&self, ids: &[usize], new: usize) -> Option<usize> {
        const STEP: usize = 512;
        let key = |i: usize| self.id(i).map(|id| (dna::str_of(&id.name).to_ascii_lowercase(), id.lib));
        let (name, lib) = key(new)?;
        let same: Vec<(usize, String)> =
            ids.iter().enumerate().filter_map(|(at, &i)| key(i).filter(|k| k.1 == lib).map(|k| (at, k.0))).collect();
        let mut end = same.len();
        while end > STEP && same.get(end - STEP).is_some_and(|(_, n)| *n > name) {
            end -= STEP;
        }
        let window = same.get(end.saturating_sub(STEP)..end)?;
        let after = window.iter().find(|(_, n)| *n > name).map(|(at, _)| *at);
        after.or_else(|| window.last().map(|(at, _)| at + 1))
    }

    /// Where the new and renamed IDs go, sorted in as each was made.
    fn places_of_new_ids(&self) -> NewIds {
        let mut of_type: BTreeMap<[u8; 4], Vec<usize>> = BTreeMap::new();
        let added: FxHashSet<usize> = self.placed_ids.iter().copied().collect();
        for &new in self.placed_ids.iter().filter(|i| !self.removed.contains(i)) {
            let Some(code) = self.blocks.get(new).map(|b| b.code) else { continue };
            let ids = of_type
                .entry(code)
                .or_insert_with(|| self.ids([code[0], code[1]]).into_iter().filter(|i| !added.contains(i)).collect());
            let at = self.place_by_name(ids, new).unwrap_or(ids.len());
            ids.insert(at.min(ids.len()), new);
        }
        let mut out = NewIds::default();
        for ids in of_type.into_values() {
            let mut first = Vec::new();
            let mut last_of_file = None;
            for i in ids {
                if !added.contains(&i) {
                    out.before.entry(i).or_default().append(&mut first);
                    last_of_file = Some(i);
                } else if let Some(file) = last_of_file {
                    out.after.entry(file).or_default().push(i);
                } else {
                    first.push(i);
                }
            }
            out.last.append(&mut first);
        }
        out
    }

    /// The blocks in file order: each added block after its owner's scope, in the order added;
    /// added IDs (each with its data) among those of their type by name, or after the last block
    /// read before the DNA when there are none.
    #[must_use]
    pub fn into_blocks(self) -> Vec<BlockOut<'a>> {
        let new = self.places_of_new_ids();
        let new_ids: FxHashSet<usize> = self.placed_ids.iter().copied().collect();
        let Main { blocks, read, owner_of, removed, .. } = self;
        let mut scopes: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (i, &owner) in owner_of.iter().enumerate() {
            if !removed.contains(&i) && !(i != owner && removed.contains(&owner)) {
                let scope = scopes.entry(owner).or_default();
                // Blocks read keep their order; the ID comes first in any case.
                if i == owner { scope.insert(0, i) } else { scope.push(i) }
            }
        }
        // `DNA1` and what follows it stay last.
        let dna = (0..read).find(|&i| blocks.get(i).is_some_and(|b| &b.code == b"DNA1")).unwrap_or(read);
        let mut order = Vec::with_capacity(blocks.len());
        let mut write = |id: usize| order.extend(scopes.remove(&id).unwrap_or_default());
        for id in (0..dna).filter(|i| blocks.get(*i).is_some_and(|b| &b.code != b"DATA")) {
            if !new_ids.contains(&id) {
                new.before.get(&id).into_iter().flatten().for_each(|&n| write(n));
                write(id);
                new.after.get(&id).into_iter().flatten().for_each(|&n| write(n));
            }
        }
        new.last.iter().for_each(|&n| write(n));
        // What has no place above: nothing in a whole file, but no data is dropped unsaid.
        let rest = scopes.split_off(&dna);
        order.extend(scopes.into_values().chain(rest.into_values()).flatten());
        let mut blocks: Vec<Option<BlockOut<'a>>> = blocks.into_iter().map(Some).collect();
        order.into_iter().filter_map(|i| blocks.get_mut(i).and_then(Option::take)).collect()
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
        self.blocks
            .iter()
            .enumerate()
            .filter(|(i, b)| b.code == want && !self.removed.contains(i))
            .map(|(i, _)| i)
            .collect()
    }

    /// Indices of every ID block of the file itself (not the placeholders of linked data).
    #[must_use]
    pub fn all_ids(&self) -> Vec<usize> {
        self.blocks
            .iter()
            .enumerate()
            .filter(|(i, b)| {
                b.code[0].is_ascii_uppercase()
                    && b.code[1].is_ascii_uppercase()
                    && b.code[2] == 0
                    && b.code[3] == 0
                    && &b.code != b"ID\0\0"
                    && !self.removed.contains(i)
            })
            .map(|(i, _)| i)
            .collect()
    }

    /// The ID block owning block `i` (itself for an ID or other top-level block).
    #[must_use]
    pub fn owner(&self, i: usize) -> usize {
        self.owner_of.get(i).copied().unwrap_or(0)
    }

    /// The blocks in `owner`'s scope (without the ID block itself), those read first.
    #[must_use]
    pub fn scope(&self, owner: usize) -> Vec<usize> {
        self.owner_of
            .iter()
            .enumerate()
            .filter(|&(i, &o)| o == owner && i != owner && !self.removed.contains(&i))
            .map(|(i, _)| i)
            .collect()
    }

    /// The block a pointer written in `owner`'s scope points at: in the scope first, then among
    /// the IDs (as the reader looks it up).
    #[must_use]
    pub fn resolve(&self, owner: usize, ptr: Ptr) -> Option<usize> {
        if ptr.is_null() {
            return None;
        }
        let owner = self.owner(owner);
        self.in_scope
            .get(&(owner, ptr.0))
            .or_else(|| self.ids_at.get(&ptr.0))
            .copied()
            .filter(|i| !self.removed.contains(i))
    }

    /// The address block `i` is written at: what pointers to it hold.
    #[must_use]
    pub fn address(&self, i: usize) -> Ptr {
        Ptr(self.blocks.get(i).map_or(0, |b| b.old))
    }

    /// Says once that this file has data for a step (or part of one) that is not ported.
    pub fn miss(&mut self, what: &str) {
        if !self.missed.contains(what) {
            self.missed.insert(what.to_owned());
        }
    }

    /// [`Main::miss`] for a step without which the original can crash on the upgraded file.
    pub fn miss_dangerous(&mut self, what: &str) {
        self.miss(what);
        self.dangerous.insert(what.to_owned());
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
        let mut seen = FxHashSet::default();
        let mut next = first;
        while let Some(k) = self.resolve(owner, next) {
            if !seen.insert(k) {
                break;
            }
            out.push(k);
            next = self.pointer_at(k, 0);
        }
        out
    }

    /// The pointer at byte `offset` of block `i`.
    #[must_use]
    pub fn pointer_at(&self, i: usize, offset: usize) -> Ptr {
        self.data(i)
            .get(offset..offset + 8)
            .and_then(|d| <[u8; 8]>::try_from(d).ok())
            .map_or(Ptr::NULL, |a| Ptr(u64::from_le_bytes(a)))
    }

    /// The `ListBase` at `at`.
    #[must_use]
    pub fn list_base(&self, at: ListAt) -> dna::ListBase {
        dna::ListBase { first_: self.pointer_at(at.block, at.offset), last_: self.pointer_at(at.block, at.offset + 8) }
    }

    /// The blocks in the list at `at`.
    #[must_use]
    pub fn list_at(&self, at: ListAt) -> Vec<usize> {
        self.list(at.block, self.pointer_at(at.block, at.offset))
    }

    /// Sets the pointer at byte `offset` of block `i`.
    pub fn set_pointer(&mut self, i: usize, offset: usize, ptr: Ptr) {
        self.set_bytes(i, offset, &ptr.0.to_le_bytes());
    }

    /// `BLI_addtail`: `item` (a block starting with `next` and `prev`) at the end of the list.
    pub fn addtail(&mut self, at: ListAt, item: usize) {
        let last = self.pointer_at(at.block, at.offset + 8);
        self.insert_after(at, self.resolve(at.block, last), item);
    }

    /// `BLI_insertlinkafter`: `item` after `after`, at the head for `None`.
    pub fn insert_after(&mut self, at: ListAt, after: Option<usize>, item: usize) {
        let ptr = self.address(item);
        let (prev, next) = match after {
            Some(a) => (self.address(a), self.pointer_at(a, 0)),
            None => (Ptr::NULL, self.pointer_at(at.block, at.offset)),
        };
        self.set_pointer(item, 0, next);
        self.set_pointer(item, 8, prev);
        match after {
            Some(a) => self.set_pointer(a, 0, ptr),
            None => self.set_pointer(at.block, at.offset, ptr),
        }
        match self.resolve(at.block, next) {
            Some(n) => self.set_pointer(n, 8, ptr),
            None => self.set_pointer(at.block, at.offset + 8, ptr),
        }
    }

    /// `BLI_remlink`: takes `item` out of the list (its data stays).
    pub fn remlink(&mut self, at: ListAt, item: usize) {
        let (next, prev) = (self.pointer_at(item, 0), self.pointer_at(item, 8));
        match self.resolve(at.block, prev) {
            Some(p) => self.set_pointer(p, 0, next),
            None => self.set_pointer(at.block, at.offset, next),
        }
        match self.resolve(at.block, next) {
            Some(n) => self.set_pointer(n, 8, prev),
            None => self.set_pointer(at.block, at.offset + 8, prev),
        }
        self.set_pointer(item, 0, Ptr::NULL);
        self.set_pointer(item, 8, Ptr::NULL);
    }

    /// Writes the list at `at` anew with `items` in this order.
    pub fn set_list(&mut self, at: ListAt, items: &[usize]) {
        let ptrs: Vec<Ptr> = items.iter().map(|&i| self.address(i)).collect();
        self.set_pointer(at.block, at.offset, ptrs.first().copied().unwrap_or(Ptr::NULL));
        self.set_pointer(at.block, at.offset + 8, ptrs.last().copied().unwrap_or(Ptr::NULL));
        for (k, &i) in items.iter().enumerate() {
            self.set_pointer(i, 0, ptrs.get(k + 1).copied().unwrap_or(Ptr::NULL));
            let prev = k.checked_sub(1).and_then(|p| ptrs.get(p)).copied().unwrap_or(Ptr::NULL);
            self.set_pointer(i, 8, prev);
        }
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
        let i = self.push(*b"DATA", Some(owner), sdna_index, nr, data);
        self.address(i)
    }

    /// Adds a block at a new address: in `owner`'s scope, or an ID of its own for `None`.
    fn push(&mut self, code: [u8; 4], owner: Option<usize>, sdna_index: u32, nr: usize, data: Vec<u8>) -> usize {
        let old = self.next_address;
        self.next_address += 16 * (data.len() as u64 / 16 + 1);
        let i = self.blocks.len();
        let block = BlockOut { code, sdna_index, old, nr, data: Cow::Owned(data) };
        self.index(i, owner.unwrap_or(i), &block);
        self.blocks.push(block);
        i
    }

    /// [`Main::add_data`] for one struct, returning the new block.
    pub fn add_struct<T: DnaStruct>(&mut self, owner: usize, item: &T) -> usize {
        let owner = self.owner(owner);
        self.push(*b"DATA", Some(owner), T::SDNA_INDEX as u32, 1, bytemuck::bytes_of(item).to_vec())
    }

    /// Adds a block of DNA struct `sdna_index` with these bytes to `owner`'s scope; returns the
    /// new block.
    pub fn add_bytes(&mut self, owner: usize, sdna_index: u32, nr: usize, data: Vec<u8>) -> usize {
        let owner = self.owner(owner);
        self.push(*b"DATA", Some(owner), sdna_index, nr, data)
    }

    /// Adds a string with its NUL (`BLI_strdup`) to `owner`'s scope; returns its address.
    pub fn add_str(&mut self, owner: usize, s: &str) -> Ptr {
        let mut bytes = s.as_bytes().to_vec();
        bytes.push(0);
        self.add_raw(owner, bytes)
    }

    /// The string a pointer in `owner`'s scope points at.
    #[must_use]
    pub fn string(&self, owner: usize, ptr: Ptr) -> Option<String> {
        self.resolve(owner, ptr).map(|b| dna::str_of(self.data(b)).into_owned())
    }

    /// Adds a new ID (`BKE_libblock_alloc`), its struct starting with an `ID` whose name is set by
    /// the caller; returns the new block.
    pub fn add_id<T: DnaStruct>(&mut self, code: [u8; 2], item: &T) -> usize {
        let code = [code[0], code[1], 0, 0];
        let i = self.push(code, None, T::SDNA_INDEX as u32, 1, bytemuck::bytes_of(item).to_vec());
        self.placed_ids.push(i);
        i
    }

    /// `BKE_libblock_rename`: the ID gets the name, which must be free, and its place by it.
    pub fn rename_id(&mut self, i: usize, name: &str) {
        let Some(mut id) = self.id(i) else { return };
        let full = format!("{}{name}", id.name.get(..2).map(dna::str_of).unwrap_or_default());
        dna::set_str(&mut id.name, &full);
        self.set_bytes(i, 0, bytemuck::bytes_of(&id));
        self.placed_ids.retain(|&k| k != i);
        self.placed_ids.push(i);
    }

    /// Makes block `i`, data of some ID, an ID of its own with code `code`: everything it points at
    /// in its owner's scope (directly or through other data) goes with it.
    pub fn split_off_id(&mut self, i: usize, code: [u8; 2]) {
        let owner = self.owner(i);
        let reached = self.reachable(i);
        for &k in &reached {
            let old = self.address(k).0;
            self.in_scope.remove(&(owner, old));
            self.in_scope.insert((i, old), k);
            if let Some(o) = self.owner_of.get_mut(k) {
                *o = i;
            }
        }
        if let Some(b) = self.blocks.get_mut(i) {
            b.code = [code[0], code[1], 0, 0];
            self.ids_at.entry(b.old).or_insert(i);
            self.placed_ids.push(i);
        }
    }

    /// Block `i` and the data of its owner it points at, directly or through other data.
    #[must_use]
    pub fn reachable(&self, i: usize) -> Vec<usize> {
        let owner = self.owner(i);
        let mut out = vec![i];
        let mut seen: FxHashSet<usize> = out.iter().copied().collect();
        let mut at = 0;
        while let Some(&k) = out.get(at) {
            at += 1;
            for ptr in self.pointers_in(k) {
                if let Some(t) = self.resolve(owner, ptr)
                    && t != owner
                    && self.owner(t) == owner
                    && seen.insert(t)
                {
                    out.push(t);
                }
            }
        }
        out
    }

    /// Every pointer in the structs of block `i` (raw data blocks: every aligned word, which may
    /// be an array of pointers).
    fn pointers_in(&self, i: usize) -> Vec<Ptr> {
        let Some(b) = self.blocks.get(i) else { return Vec::new() };
        if b.sdna_index == 0 {
            return (0..b.data.len() / 8).map(|k| self.pointer_at(i, k * 8)).filter(|p| !p.is_null()).collect();
        }
        let offsets = pointer_offsets(b.sdna_index as usize);
        let size = b.data.len().checked_div(b.nr).unwrap_or(0);
        (0..b.nr).flat_map(|n| offsets.iter().map(move |o| n * size + o)).map(|o| self.pointer_at(i, o)).collect()
    }

    /// The blocks with pointers to data that steps made and that is gone or in another ID's scope:
    /// with [`Main::new_addresses`], what a step must not leave.
    #[cfg(test)]
    pub fn dangling(&self, first_new: u64) -> Vec<(usize, u32, Ptr)> {
        let mut out = Vec::new();
        for i in (0..self.blocks.len()).filter(|i| !self.removed.contains(i)) {
            let index = self.blocks.get(i).map_or(0, |b| b.sdna_index);
            if index == 0 {
                // Raw data: an array of numbers may look like pointers.
                continue;
            }
            let lost =
                |p: &Ptr| p.0 >= first_new && p.0 < self.next_address && self.resolve(self.owner(i), *p).is_none();
            out.extend(self.pointers_in(i).into_iter().filter(lost).map(|p| (i, index, p)));
        }
        out
    }

    /// The first address that new data gets from here on.
    #[cfg(test)]
    pub fn new_addresses(&self) -> u64 {
        self.next_address
    }

    /// Whether some pointer of block `i` holds this address.
    #[must_use]
    pub fn points_at(&self, i: usize, address: Ptr) -> bool {
        self.pointers_in(i).contains(&address)
    }

    /// Every pointer of block `i` to an address in `moved` made to hold the new one.
    pub fn relocate_pointers(&mut self, i: usize, moved: &FxHashMap<u64, Ptr>) {
        let Some(b) = self.blocks.get(i) else { return };
        let offsets: Vec<usize> = if b.sdna_index == 0 {
            (0..b.data.len() / 8).map(|k| k * 8).collect()
        } else {
            let size = b.data.len().checked_div(b.nr).unwrap_or(0);
            let in_struct = pointer_offsets(b.sdna_index as usize);
            (0..b.nr).flat_map(|n| in_struct.iter().map(move |o| n * size + o)).collect()
        };
        for o in offsets {
            if let Some(&new) = moved.get(&self.pointer_at(i, o).0) {
                self.set_pointer(i, o, new);
            }
        }
    }

    /// A copy of block `i` and of all data of its owner it points at, added to `owner`'s scope,
    /// with the pointers among the copies kept; returns the copy of `i`.
    pub fn copy_deep(&mut self, i: usize, owner: usize) -> usize {
        let from = self.reachable(i);
        let mut moved: FxHashMap<u64, Ptr> = FxHashMap::default();
        let mut copies = Vec::new();
        for &k in &from {
            let Some(b) = self.blocks.get(k) else { continue };
            let (old, sdna, nr, data) = (b.old, b.sdna_index, b.nr, b.data.to_vec());
            let c = self.add_bytes(owner, sdna, nr, data);
            moved.insert(old, self.address(c));
            copies.push(c);
        }
        for &c in &copies {
            self.relocate_pointers(c, &moved);
        }
        copies.first().copied().unwrap_or(i)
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

    /// Frees block `i` and the data it alone points at (`MEM_delete` of a struct with what it
    /// owns, for data nothing else in the scope uses: `keep` names pointers to leave alone).
    pub fn remove_deep(&mut self, i: usize, keep: &[Ptr]) {
        let kept: Vec<usize> = keep.iter().filter_map(|&p| self.resolve(i, p)).collect();
        let mut stop: FxHashSet<usize> = FxHashSet::default();
        for k in kept {
            stop.extend(self.reachable(k));
        }
        for k in self.reachable(i) {
            if !stop.contains(&k) {
                self.removed.insert(k);
            }
        }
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

/// The byte offsets of every pointer in a DNA struct, members of members and arrays included.
fn pointer_offsets(sdna_index: usize) -> &'static [usize] {
    static OFFSETS: OnceLock<Vec<Vec<usize>>> = OnceLock::new();
    fn walk(by_type: &FxHashMap<usize, &makesdna::Struct>, st: &makesdna::Struct, base: usize, out: &mut Vec<usize>) {
        for m in &st.members {
            for k in 0..m.array_len.max(1) {
                let at = base + m.offset + k * m.elem_size;
                if m.is_pointer {
                    out.push(at);
                } else if let Some(inner) = by_type.get(&m.type_index) {
                    walk(by_type, inner, at, out);
                }
            }
        }
    }
    OFFSETS
        .get_or_init(|| {
            let Some(sdna) = dna::current() else { return Vec::new() };
            let by_type = sdna.structs.iter().map(|st| (st.type_index, st)).collect();
            sdna.structs
                .iter()
                .map(|st| {
                    let mut out = Vec::new();
                    walk(&by_type, st, 0, &mut out);
                    out
                })
                .collect()
        })
        .get(sdna_index)
        .map_or(&[], Vec::as_slice)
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
