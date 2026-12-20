// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reading the data an ID block of a file owns, as the current DNA structs: what the original's
//! `BLO_read_struct`, `BLO_read_array_and_validate_size` and `BLO_read_struct_list` do when they
//! link an ID's data again.

use crate::bmain::IdData;
use blenloader::{BlendFile, BlockRef, cast_slice};
use dna::{DnaStruct, ListBase, Ptr, str_of};

/// Follows pointers written in one ID's data.
#[derive(Clone, Copy)]
pub struct IdReader<'a> {
    from: Origin<'a>,
}

/// Where the data is.
#[derive(Clone, Copy)]
enum Origin<'a> {
    File {
        file: &'a BlendFile,
        scope: u32,
    },
    /// An ID of the running program.
    Main(&'a IdData),
}

impl<'a> IdReader<'a> {
    /// A reader for the ID that `block` is (or belongs to).
    #[must_use]
    pub fn new(block: BlockRef<'a>) -> Self {
        IdReader { from: Origin::File { file: block.file, scope: block.scope() } }
    }

    /// A reader for an ID of the running program.
    #[must_use]
    pub fn of(data: &'a IdData) -> Self {
        IdReader { from: Origin::Main(data) }
    }

    /// The block of the file a pointer points at; nothing for data of the running program.
    #[must_use]
    pub fn block(&self, ptr: Ptr) -> Option<BlockRef<'a>> {
        match self.from {
            Origin::File { file, scope } => file.resolve(scope, ptr.0),
            Origin::Main(_) => None,
        }
    }

    /// The struct a pointer points at.
    #[must_use]
    pub fn one<T: DnaStruct>(&self, ptr: Ptr) -> Option<T> {
        if let Origin::Main(data) = self.from {
            return data.one::<T>(ptr).copied();
        }
        self.block(ptr)?.typed_first()
    }

    /// `n` structs a pointer points at, as many of them as the file has.
    #[must_use]
    pub fn structs<T: DnaStruct>(&self, ptr: Ptr, n: i32) -> Vec<T> {
        if let Origin::Main(data) = self.from {
            return data.structs::<T>(ptr, n).to_vec();
        }
        let Some(all) = self.block(ptr).and_then(|b| b.typed::<T>()) else { return Vec::new() };
        let n = usize::try_from(n).unwrap_or(0).min(all.len());
        all.get(..n).unwrap_or(&[]).to_vec()
    }

    /// `n` plain values (floats, integers) a pointer points at, as many of them as the file has.
    #[must_use]
    pub fn array<T: bytemuck::Pod>(&self, ptr: Ptr, n: i32) -> Vec<T> {
        if let Origin::Main(data) = self.from {
            return data.array::<T>(ptr, n).to_vec();
        }
        let Some(b) = self.block(ptr) else { return Vec::new() };
        let all = cast_slice::<T>(b.data());
        let n = usize::try_from(n).unwrap_or(0).min(all.len());
        all.get(..n).unwrap_or(&[]).to_vec()
    }

    /// `n` pointers a pointer points at (`BLO_read_pointer_array`).
    #[must_use]
    pub fn pointers(&self, ptr: Ptr, n: i32) -> Vec<Ptr> {
        let pointer_size = match self.from {
            Origin::File { file, .. } => file.header.pointer_size,
            Origin::Main(_) => 8,
        };
        if pointer_size == 8 {
            self.array::<u64>(ptr, n).into_iter().map(Ptr).collect()
        } else {
            self.array::<u32>(ptr, n).into_iter().map(|p| Ptr(u64::from(p))).collect()
        }
    }

    /// The structs of a list, each with the address it had.
    #[must_use]
    pub fn list<T: DnaStruct>(&self, list: ListBase) -> Vec<(Ptr, T)> {
        let mut out = Vec::new();
        let mut next = list.first_;
        // Bounded against cycles in damaged files.
        let most = match self.from {
            Origin::File { file, .. } => file.blocks().len(),
            Origin::Main(data) => data.blocks().len(),
        };
        while !next.is_null() && out.len() < most {
            let Some(item) = self.one::<T>(next) else { break };
            let this = next;
            // `next` is the first member of every struct that can be in a list.
            next = bytemuck::bytes_of(&item)
                .get(..8)
                .and_then(|b| b.try_into().ok())
                .map_or(Ptr::NULL, |b| Ptr(u64::from_le_bytes(b)));
            out.push((this, item));
        }
        out
    }

    /// The string a pointer points at, empty for none.
    #[must_use]
    pub fn string(&self, ptr: Ptr) -> String {
        if let Origin::Main(data) = self.from {
            return data.string(ptr).into_owned();
        }
        self.block(ptr).map(|b| str_of(b.data()).into_owned()).unwrap_or_default()
    }
}
