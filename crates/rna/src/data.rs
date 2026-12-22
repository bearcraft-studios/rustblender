// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The data properties read and write: DNA structs in memory, reached by address.
//!
//! The original's `PointerRNA` holds C pointers. Ours holds a [`DataPtr`]: an address and the
//! block it falls in. Data stays in the blocks files have (an ID and the `DATA` blocks it owns),
//! and following a pointer looks for its address in the blocks of the same ID, then among the
//! IDs, as the file reader does. A stale pointer is found out instead of read.
//!
//! [`RnaData`] is the seam to whatever holds the data: [`FileData`] is a file's blocks in the
//! current DNA; the running program's Main will be another.

use crate::callbacks::{Res, RnaError};
use blenloader::BlendFile;
use blenloader::writefile::BlockOut;
use dna::{DnaStruct, Ptr};
use rustc_hash::FxHashMap;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Where some data is: its address and the block holding it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DataPtr {
    pub addr: Ptr,
    pub block: u32,
}

impl DataPtr {
    /// The data `offset` bytes further in the same block.
    #[must_use]
    pub fn offset(self, offset: usize) -> DataPtr {
        DataPtr { addr: Ptr(self.addr.0.wrapping_add(offset as u64)), block: self.block }
    }
}

/// Storage of DNA data by address.
pub trait RnaData: Send + Sync {
    /// The block `addr` falls in, seen from `from` (a pointer read there): the blocks of the same
    /// ID first, then the IDs.
    fn find(&self, from: DataPtr, addr: Ptr) -> Option<DataPtr>;
    /// The bytes from `at` to the end of its block.
    fn bytes(&self, at: DataPtr) -> Option<&[u8]>;
    /// `len` bytes from `at` on, to write to.
    fn bytes_mut(&mut self, at: DataPtr, len: usize) -> Option<&mut [u8]>;
    /// The SDNA struct of the block (0 for raw data).
    fn sdna_index(&self, at: DataPtr) -> usize;
    /// The ID that owns the block.
    fn owner(&self, at: DataPtr) -> Option<DataPtr>;
    /// The IDs with a two-letter code, in order.
    fn ids(&self, code: [u8; 2]) -> Vec<DataPtr>;
    /// Puts an ID before another one of its type, or at the end.
    fn move_id(&mut self, id: DataPtr, before: Option<DataPtr>);
    /// New data in the same ID as `owner`; its address.
    fn alloc(&mut self, owner: DataPtr, sdna_index: usize, bytes: &[u8]) -> DataPtr;
    /// Frees a whole block.
    fn free(&mut self, at: DataPtr);
}

/// Reading data by type.
impl dyn RnaData + '_ {
    /// `len` bytes at `at`.
    pub fn slice(&self, at: DataPtr, len: usize) -> Res<&[u8]> {
        self.bytes(at).and_then(|b| b.get(..len)).ok_or(RnaError::NoData)
    }

    pub fn read<T: bytemuck::AnyBitPattern>(&self, at: DataPtr) -> Res<T> {
        self.slice(at, size_of::<T>()).map(bytemuck::pod_read_unaligned)
    }

    pub fn write<T: bytemuck::NoUninit>(&mut self, at: DataPtr, value: T) -> Res<()> {
        let d = self.bytes_mut(at, size_of::<T>()).ok_or(RnaError::NoData)?;
        d.copy_from_slice(bytemuck::bytes_of(&value));
        Ok(())
    }

    /// The pointer stored at `at`, followed. `None` for a null pointer or one to data that isn't
    /// there.
    pub fn follow(&self, at: DataPtr) -> Res<Option<DataPtr>> {
        let p: Ptr = self.read(at)?;
        Ok(if p.is_null() { None } else { self.find(at, p) })
    }

    /// The struct at `at`.
    pub fn dna<T: DnaStruct>(&self, at: DataPtr) -> Res<&T> {
        bytemuck::try_from_bytes(self.slice(at, size_of::<T>())?).map_err(|_| RnaError::NoData)
    }

    pub fn dna_mut<T: DnaStruct>(&mut self, at: DataPtr) -> Res<&mut T> {
        let b = self.bytes_mut(at, size_of::<T>()).ok_or(RnaError::NoData)?;
        bytemuck::try_from_bytes_mut(b).map_err(|_| RnaError::NoData)
    }

    /// The bytes of a string at `at`, up to its terminator.
    pub fn c_str(&self, at: DataPtr) -> Res<&[u8]> {
        let b = self.bytes(at).ok_or(RnaError::NoData)?;
        let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
        b.get(..end).ok_or(RnaError::NoData)
    }
}

/// Sixteen bytes aligned as the strictest DNA struct needs.
#[repr(C, align(16))]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Chunk([u8; 16]);

/// Bytes every DNA struct can be read in place from.
struct AlignedBytes {
    chunks: Vec<Chunk>,
    len: usize,
}

impl AlignedBytes {
    fn new(bytes: &[u8]) -> AlignedBytes {
        let mut chunks = vec![Chunk([0; 16]); bytes.len().div_ceil(16)];
        if let Some(d) = bytemuck::cast_slice_mut::<Chunk, u8>(&mut chunks).get_mut(..bytes.len()) {
            d.copy_from_slice(bytes);
        }
        AlignedBytes { chunks, len: bytes.len() }
    }

    fn get(&self) -> &[u8] {
        bytemuck::cast_slice::<Chunk, u8>(&self.chunks).get(..self.len).unwrap_or(&[])
    }

    fn get_mut(&mut self) -> &mut [u8] {
        bytemuck::cast_slice_mut::<Chunk, u8>(&mut self.chunks).get_mut(..self.len).unwrap_or(&mut [])
    }
}

/// Where the bytes of a block are: still in the file, until they are written to.
enum BlockData {
    File(Arc<BlendFile>, u32),
    Owned(AlignedBytes),
}

impl BlockData {
    fn get(&self) -> &[u8] {
        match self {
            BlockData::File(f, i) => f.block(*i).map_or(&[], |b| b.data()),
            BlockData::Owned(b) => b.get(),
        }
    }

    fn get_mut(&mut self) -> &mut [u8] {
        if let BlockData::File(..) = self {
            *self = BlockData::Owned(AlignedBytes::new(self.get()));
        }
        match self {
            BlockData::Owned(b) => b.get_mut(),
            BlockData::File(..) => &mut [],
        }
    }
}

/// What is written is kept in pieces of this many bytes, so that a change to a big array costs no copy of
/// it.
const PAGE: usize = 4096;

struct Block {
    code: [u8; 4],
    sdna_index: u32,
    base: u64,
    /// The ID block it belongs to.
    owner: u32,
    data: BlockData,
}

/// The blocks of a file in the current DNA, as data properties can be read from.
#[derive(Default)]
pub struct FileData {
    blocks: Vec<Block>,
    /// Per owner block: its blocks by address.
    scopes: FxHashMap<u32, Vec<(u64, u32)>>,
    /// The IDs by address.
    ids: Vec<(u64, u32)>,
    /// The IDs of the types whose order isn't the file's any more.
    order: FxHashMap<[u8; 2], Vec<DataPtr>>,
    next_address: u64,
    /// What was written, for [`FileData::take_changes`]; `None` while nobody asks for it.
    changes: Option<Written>,
}

/// The blocks written to since the changes were taken.
#[derive(Default)]
struct Written {
    /// The bytes each had before, by its place and the piece ([`PAGE`]) that was written to.
    before: BTreeMap<(u32, usize), Box<[u8]>>,
    added: BTreeSet<u32>,
    freed: Vec<Change>,
    moved: Vec<Change>,
}

/// Something written to a [`FileData`], for another copy of the same file's data.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Change {
    /// The addresses of the ID the block is in, and of the block.
    pub id: Ptr,
    pub block: Ptr,
    pub sdna_index: u32,
    pub what: ChangeKind,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ChangeKind {
    /// Bytes at an offset.
    Bytes(usize, Vec<u8>),
    /// A new block.
    Added(Vec<u8>),
    Freed,
    /// The ID now stands before this one in the list of its type, or at the end.
    Moved(Option<Ptr>),
}

fn is_id_code(code: [u8; 4]) -> bool {
    matches!(code, [a, b, 0, 0] if a != 0 && b != 0)
}

impl FileData {
    /// Takes blocks in the current DNA, in file order (`blenloader::upgrade::upgraded_blocks`, or
    /// the Main of versioning's `into_blocks`).
    #[must_use]
    pub fn new(blocks: &[BlockOut<'_>]) -> FileData {
        FileData::of_files(blocks, &[])
    }

    /// As [`FileData::new`]; blocks whose data still is in one of `files` are shared with it and not
    /// copied until they are written to.
    #[must_use]
    pub fn of_files(blocks: &[BlockOut<'_>], files: &[&Arc<BlendFile>]) -> FileData {
        let mut in_files: FxHashMap<(usize, usize), (&Arc<BlendFile>, u32)> = FxHashMap::default();
        for f in files {
            let all = (0..f.blocks().len() as u32).filter_map(|i| Some((i, f.block(i)?.data())));
            // Structs are read in place, raw numbers from anywhere.
            let is_read = |(i, d): &(u32, &[u8])| {
                let is_raw = f.blocks().get(*i as usize).is_some_and(|b| b.sdna_index == 0);
                !d.is_empty() && (is_raw || (d.as_ptr() as usize).is_multiple_of(align_of::<u64>()))
            };
            let all = all.filter(is_read);
            in_files.extend(all.map(|(i, d)| ((d.as_ptr() as usize, d.len()), (*f, i))));
        }
        let data_of = |d: &[u8]| match in_files.get(&(d.as_ptr() as usize, d.len())) {
            Some((f, i)) => BlockData::File(Arc::clone(f), *i),
            None => BlockData::Owned(AlignedBytes::new(d)),
        };
        let mut out = FileData::default();
        let mut owner = 0;
        for b in blocks {
            let i = out.blocks.len() as u32;
            if &b.code != b"DATA" {
                owner = i;
            }
            if is_id_code(b.code) {
                out.ids.push((b.old, i));
            }
            out.next_address = out.next_address.max(b.old.saturating_add(b.data.len() as u64));
            out.scopes.entry(owner).or_default().push((b.old, i));
            out.blocks.push(Block {
                code: b.code,
                sdna_index: b.sdna_index,
                base: b.old,
                owner,
                data: data_of(&b.data),
            });
        }
        out.ids.sort_unstable();
        for s in out.scopes.values_mut() {
            s.sort_unstable();
        }
        out.next_address = (out.next_address | 0xFFF) + 1;
        out
    }

    /// Has [`FileData::take_changes`] tell what is written from now on. New blocks get addresses
    /// above `highest`, the last one another copy of the data uses.
    pub fn keep_changes(&mut self, highest: u64) {
        self.changes = Some(Written::default());
        self.next_address = self.next_address.max((highest | 0xFFF) + 1);
    }

    /// What was written to the IDs since the last time, in words of 4 bytes. Not that of windows,
    /// workspaces and screens, which only the interface reads.
    pub fn take_changes(&mut self) -> Vec<Change> {
        let Some(written) = self.changes.as_mut().map(std::mem::take) else { return Vec::new() };
        let mut out = Vec::new();
        let change = |i: u32, what| {
            let b = self.blocks.get(i as usize)?;
            let id = Ptr(self.blocks.get(b.owner as usize)?.base);
            Some(Change { id, block: Ptr(b.base), sdna_index: b.sdna_index, what })
        };
        for i in written.added {
            let bytes = self.blocks.get(i as usize).map(|b| b.data.get().to_vec());
            out.extend(bytes.and_then(|b| change(i, ChangeKind::Added(b))));
        }
        for ((i, page), before) in written.before {
            let now = self.blocks.get(i as usize).and_then(|b| b.data.get().get(page * PAGE..));
            let Some(now) = now else { continue };
            let mut run: Option<(usize, Vec<u8>)> = None;
            for (n, (old, new)) in before.chunks(4).zip(now.chunks(4)).enumerate() {
                if old != new {
                    run.get_or_insert_with(|| (page * PAGE + n * 4, Vec::new())).1.extend(new);
                } else if let Some((at, bytes)) = run.take() {
                    out.extend(change(i, ChangeKind::Bytes(at, bytes)));
                }
            }
            if let Some((at, bytes)) = run {
                out.extend(change(i, ChangeKind::Bytes(at, bytes)));
            }
        }
        out.extend(written.freed);
        out.extend(written.moved);
        out
    }

    /// All blocks of an ID, its own included.
    pub(crate) fn blocks_of(&self, id: DataPtr) -> Vec<DataPtr> {
        let all = self.scopes.get(&id.block).map_or(&[][..], Vec::as_slice);
        all.iter().map(|&(base, block)| DataPtr { addr: Ptr(base), block }).collect()
    }

    /// Whether what is written to a block is kept for [`FileData::take_changes`].
    fn is_followed(&self, block: u32) -> bool {
        let owner = self.blocks.get(block as usize).and_then(|b| self.blocks.get(b.owner as usize));
        self.changes.is_some()
            && owner.is_some_and(|o| {
                is_id_code(o.code) && !matches!(&o.code, b"WM\0\0" | b"WS\0\0" | b"SN\0\0" | b"SR\0\0")
            })
    }

    /// The block of sorted `list` that `addr` falls in. Two blocks can have one address (freed
    /// memory used again while writing); the later one is taken, as reading does.
    fn find_in(&self, list: &[(u64, u32)], addr: u64) -> Option<u32> {
        let end = list.partition_point(|&(base, _)| base <= addr);
        let &(base, i) = list.get(end.checked_sub(1)?)?;
        let len = self.blocks.get(i as usize)?.data.get().len() as u64;
        // An empty block is still found by its own address.
        (addr == base || addr - base < len).then_some(i)
    }
}

impl RnaData for FileData {
    fn find(&self, from: DataPtr, addr: Ptr) -> Option<DataPtr> {
        let owner = self.blocks.get(from.block as usize)?.owner;
        self.scopes
            .get(&owner)
            .and_then(|s| self.find_in(s, addr.0))
            .or_else(|| self.find_in(&self.ids, addr.0))
            .map(|block| DataPtr { addr, block })
    }

    fn bytes(&self, at: DataPtr) -> Option<&[u8]> {
        let b = self.blocks.get(at.block as usize)?;
        b.data.get().get(usize::try_from(at.addr.0.checked_sub(b.base)?).ok()?..)
    }

    fn bytes_mut(&mut self, at: DataPtr, len: usize) -> Option<&mut [u8]> {
        let base = self.blocks.get(at.block as usize)?.base;
        let start = usize::try_from(at.addr.0.checked_sub(base)?).ok()?;
        let end = start.checked_add(len)?;
        if self.is_followed(at.block)
            && let (Some(c), Some(b)) = (&mut self.changes, self.blocks.get(at.block as usize))
            && !c.added.contains(&at.block)
        {
            let pages = b.data.get().chunks(PAGE).enumerate().skip(start / PAGE);
            for (page, bytes) in pages.take(end.div_ceil(PAGE) - start / PAGE) {
                c.before.entry((at.block, page)).or_insert_with(|| bytes.into());
            }
        }
        self.blocks.get_mut(at.block as usize)?.data.get_mut().get_mut(start..end)
    }

    fn sdna_index(&self, at: DataPtr) -> usize {
        self.blocks.get(at.block as usize).map_or(0, |b| b.sdna_index as usize)
    }

    fn owner(&self, at: DataPtr) -> Option<DataPtr> {
        let owner = self.blocks.get(at.block as usize)?.owner;
        let b = self.blocks.get(owner as usize)?;
        is_id_code(b.code).then_some(DataPtr { addr: Ptr(b.base), block: owner })
    }

    fn ids(&self, code: [u8; 2]) -> Vec<DataPtr> {
        if let Some(order) = self.order.get(&code) {
            return order.clone();
        }
        // By the ID's own name: the block codes of some are others (`SN` for screens).
        let name = std::mem::offset_of!(dna::ID, name);
        let is = |b: &Block| is_id_code(b.code) && b.data.get().get(name..name + 2) == Some(&code);
        let at = |(i, b): (usize, &Block)| DataPtr { addr: Ptr(b.base), block: i as u32 };
        self.blocks.iter().enumerate().filter(|(_, b)| is(b)).map(at).collect()
    }

    fn move_id(&mut self, id: DataPtr, before: Option<DataPtr>) {
        let name = std::mem::offset_of!(dna::ID, name);
        let Some(&[a, b]) = self.bytes(id.offset(name)).and_then(|n| n.first_chunk()) else { return };
        let mut order = self.ids([a, b]);
        order.retain(|o| *o != id);
        let at = before.and_then(|b| order.iter().position(|o| *o == b)).unwrap_or(order.len());
        order.insert(at, id);
        self.order.insert([a, b], order);
        if self.is_followed(id.block)
            && let Some(c) = &mut self.changes
        {
            let what = ChangeKind::Moved(before.map(|b| b.addr));
            c.moved.push(Change { id: id.addr, block: id.addr, sdna_index: 0, what });
        }
    }

    fn alloc(&mut self, owner: DataPtr, sdna_index: usize, bytes: &[u8]) -> DataPtr {
        let i = self.blocks.len() as u32;
        let owner = self.blocks.get(owner.block as usize).map_or(i, |b| b.owner);
        let base = self.next_address;
        self.next_address += 16 * (bytes.len() as u64 / 16 + 1);
        // Addresses only grow, so the scope stays sorted.
        self.scopes.entry(owner).or_default().push((base, i));
        self.blocks.push(Block {
            code: *b"DATA",
            sdna_index: sdna_index as u32,
            base,
            owner,
            data: BlockData::Owned(AlignedBytes::new(bytes)),
        });
        if self.is_followed(i)
            && let Some(c) = &mut self.changes
        {
            c.added.insert(i);
        }
        DataPtr { addr: Ptr(base), block: i }
    }

    fn free(&mut self, at: DataPtr) {
        if self.is_followed(at.block)
            && let (Some(c), Some(b)) = (&mut self.changes, self.blocks.get(at.block as usize))
        {
            c.before.retain(|(i, _), _| *i != at.block);
            if !c.added.remove(&at.block) {
                let id = self.blocks.get(b.owner as usize).map_or(Ptr::NULL, |o| Ptr(o.base));
                c.freed.push(Change { id, block: Ptr(b.base), sdna_index: b.sdna_index, what: ChangeKind::Freed });
            }
        }
        let Some(b) = self.blocks.get_mut(at.block as usize) else { return };
        b.data = BlockData::Owned(AlignedBytes::new(&[]));
        b.code = [0; 4];
        let owner = b.owner;
        if let Some(s) = self.scopes.get_mut(&owner) {
            s.retain(|&(_, i)| i != at.block);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::borrow::Cow;

    fn block(code: &[u8; 4], old: u64, data: &[u8]) -> BlockOut<'static> {
        BlockOut { code: *code, sdna_index: 0, old, nr: 1, data: Cow::Owned(data.to_vec()) }
    }

    /// A write to a big array keeps and tells only what is around it, and an array of a file is the
    /// file's until then.
    #[test]
    fn a_big_array_is_copied_when_it_is_written_to() {
        let name = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/data/v503_grid.blend");
        let file = Arc::new(BlendFile::open(name).unwrap());
        let (blocks, _) = blenloader::upgrade::upgraded_blocks(&file).unwrap();
        let mut d = FileData::of_files(&blocks, &[&file]);
        d.keep_changes(0);
        let big = |b: &Block| &b.code == b"DATA" && b.data.get().len() > 1 << 16;
        let shared = |d: &FileData| d.blocks.iter().filter(|b| matches!(b.data, BlockData::File(..))).count();
        let i = d.blocks.iter().position(big).unwrap();
        assert!(d.blocks.iter().filter(|b| big(b)).all(|b| matches!(b.data, BlockData::File(..))));
        let before = shared(&d);
        let block = DataPtr { addr: Ptr(d.blocks[i].base), block: i as u32 };
        let new = !d.blocks[i].data.get()[PAGE];
        let data: &mut dyn RnaData = &mut d;
        data.write::<u8>(block.offset(PAGE), new).unwrap();
        assert_eq!(shared(&d), before - 1);
        let kept: usize = d.changes.as_ref().unwrap().before.values().map(|b| b.len()).sum();
        assert_eq!(kept, PAGE);
        let written = d.take_changes();
        let [Change { what: ChangeKind::Bytes(at, bytes), .. }] = written.as_slice() else { panic!("{written:?}") };
        assert_eq!((*at, bytes.len(), bytes[0]), (PAGE, 4, new));
        assert_eq!(d.bytes(block.offset(PAGE)).unwrap()[0], new);
        assert!(d.take_changes().is_empty());
    }

    /// Pointers are looked up in their own ID first: two IDs may use one address for their data.
    #[test]
    fn pointers_stay_in_their_id() {
        let id = |name: &[u8; 4]| {
            let mut b = vec![0; 64];
            b[..8].copy_from_slice(&0x500u64.to_le_bytes());
            b[std::mem::offset_of!(dna::ID, name)..][..4].copy_from_slice(name);
            b
        };
        let mut d = FileData::new(&[
            block(b"CA\0\0", 0x100, &id(b"CAon")),
            block(b"DATA", 0x500, b"first"),
            block(b"CA\0\0", 0x200, &id(b"CAtw")),
            block(b"DATA", 0x500, b"other"),
        ]);
        let ids = d.ids(*b"CA");
        assert_eq!(ids.len(), 2);
        let texts: Vec<Vec<u8>> = ids
            .iter()
            .map(|&id| {
                let d: &dyn RnaData = &d;
                d.c_str(d.follow(id).unwrap().unwrap()).unwrap().to_vec()
            })
            .collect();
        assert_eq!(texts, [b"first", b"other"]);
        // Into the middle of a block, and to an ID from another ID's data.
        let data = d.find(ids[0], Ptr(0x502)).unwrap();
        assert_eq!(d.bytes(data).unwrap(), b"rst");
        assert_eq!(d.find(data, Ptr(0x200)), Some(ids[1]));
        assert_eq!(d.find(data, Ptr(0x505)), None, "past the end");
        assert_eq!(d.owner(data), Some(ids[0]));
        let new = d.alloc(data, 0, b"new data");
        assert_eq!(d.find(ids[0], new.addr), Some(new));
        assert_eq!(d.find(ids[1], new.addr), None);
        d.free(new);
        assert_eq!(d.find(ids[0], new.addr), None);
    }
}
