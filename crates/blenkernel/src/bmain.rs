// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After source/blender/blenkernel/BKE_main.hh, intern/main.cc, intern/lib_id.cc and the linking of
// read data in source/blender/blenloader/intern/readfile.cc (v5.3.1).

//! The data of the running program: its IDs (`Main`), each with the DNA data it owns.
//!
//! **Design, where it is not the original's:** the original holds every struct in an allocation of
//! its own, with pointers between them, and copies an ID struct by struct. Here an ID is the list of
//! the blocks it owns ([`IdData`]), as files have them: current DNA structs, pointers as addresses. A
//! pointer to data is looked up among the blocks of its ID, a pointer to an ID among the IDs of the
//! [`Main`]. A block is shared ([`Arc`]) until somebody writes to it, also with the file it was read
//! from, so a copy of an ID costs one reference count, whatever the size of its arrays (the original
//! shares only some arrays). Addresses stay what they are in a copy: an evaluated copy points at the
//! same IDs, and the dependency graph finds their evaluated copies.

use crate::layer::Layers;
use crate::object_runtime::ObjectRuntime;
use blenloader::writefile::BlockOut;
use blenloader::{BlendError, BlendFile, upgrade, versioning};
use bytemuck::{AnyBitPattern, NoUninit, Pod, Zeroable};
use dna::{DnaStruct, ListBase, Ptr, str_of};
use rustc_hash::FxHashMap;
use std::borrow::Cow;
use std::path::Path;
use std::sync::Arc;

/// An ID of a [`Main`]: its place in it, which it keeps while it is there.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct IdRef(pub u32);

/// Sixteen bytes aligned as the strictest DNA struct needs.
#[repr(C, align(16))]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Chunk([u8; 16]);

/// Bytes that every DNA struct can be read in place from.
#[derive(Clone)]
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

/// Where the bytes of a block are.
#[derive(Clone)]
enum BlockData {
    /// Still in the file they were read from.
    File(Arc<BlendFile>, u32),
    Owned(Arc<AlignedBytes>),
}

/// Some data of an ID: structs of one type in a row, or raw numbers.
#[derive(Clone)]
pub struct Block {
    /// The address it has.
    pub addr: u64,
    /// The struct in the current SDNA, 0 for raw data.
    pub sdna_index: u32,
    data: BlockData,
}

impl Block {
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        match &self.data {
            BlockData::File(file, index) => file.block(*index).map_or(&[], |b| b.data()),
            BlockData::Owned(b) => b.get(),
        }
    }

    /// The bytes to write to: a copy of its own when others have the block too.
    fn bytes_mut(&mut self) -> &mut [u8] {
        if let BlockData::File(..) = &self.data {
            self.data = BlockData::Owned(Arc::new(AlignedBytes::new(self.bytes())));
        }
        match &mut self.data {
            BlockData::Owned(b) => Arc::make_mut(b).get_mut(),
            BlockData::File(..) => &mut [],
        }
    }

    /// The structs in the block, when it holds `T`s.
    #[must_use]
    pub fn structs<T: DnaStruct>(&self) -> &[T] {
        if self.sdna_index as usize != T::SDNA_INDEX {
            return &[];
        }
        self.raw()
    }

    /// The bytes as plain values.
    #[must_use]
    pub fn raw<T: AnyBitPattern>(&self) -> &[T] {
        let b = self.bytes();
        let n = b.len().checked_div(size_of::<T>()).unwrap_or(0);
        b.get(..n * size_of::<T>()).and_then(|b| bytemuck::try_cast_slice(b).ok()).unwrap_or(&[])
    }

    /// Whether both have the same bytes in memory.
    #[must_use]
    pub fn is_shared_with(&self, other: &Block) -> bool {
        match (&self.data, &other.data) {
            (BlockData::File(a, i), BlockData::File(b, k)) => Arc::ptr_eq(a, b) && i == k,
            (BlockData::Owned(a), BlockData::Owned(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }

    /// The file and the block in it that this one still is.
    #[must_use]
    pub fn in_file(&self) -> Option<(&Arc<BlendFile>, u32)> {
        match &self.data {
            BlockData::File(f, i) => Some((f, *i)),
            BlockData::Owned(_) => None,
        }
    }
}

/// A place in a block of an ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Place {
    /// The address of the block.
    pub block: Ptr,
    /// How many bytes into it.
    pub offset: u32,
}

impl Place {
    #[must_use]
    pub fn new(block: Ptr, offset: usize) -> Place {
        Place { block, offset: u32::try_from(offset).unwrap_or(u32::MAX) }
    }
}

/// An ID's own struct with the data it owns. A copy shares all of it until one of them is written to.
#[derive(Clone)]
pub struct IdData {
    /// The address of the ID's struct.
    pub addr: Ptr,
    /// The two letters of its type (`GS(id->name)`).
    pub code: [u8; 2],
    /// Sorted by address. Two can have the same one (memory used again while a file was written):
    /// the later one counts, as when reading.
    blocks: Arc<Vec<Block>>,
}

impl IdData {
    /// The block with an address. Addresses in files since 5.0 are only names for blocks: there is no
    /// address for what is inside one, see [`Place`].
    fn find(&self, ptr: Ptr) -> Option<usize> {
        if ptr.is_null() {
            return None;
        }
        let i = self.blocks.partition_point(|b| b.addr <= ptr.0).checked_sub(1)?;
        self.blocks.get(i).filter(|b| b.addr == ptr.0).map(|_| i)
    }

    #[must_use]
    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    #[must_use]
    pub fn block(&self, ptr: Ptr) -> Option<&Block> {
        self.blocks.get(self.find(ptr)?)
    }

    /// The place in [`IdData::blocks`] of the block at an address.
    #[must_use]
    pub fn block_index(&self, ptr: Ptr) -> Option<usize> {
        self.find(ptr)
    }

    /// The bytes of the block at an address.
    #[must_use]
    pub fn bytes_at(&self, ptr: Ptr) -> Option<&[u8]> {
        Some(self.block(ptr)?.bytes())
    }

    /// The bytes of the block at an address, to write to.
    pub fn bytes_at_mut(&mut self, ptr: Ptr) -> Option<&mut [u8]> {
        let i = self.find(ptr)?;
        Some(Arc::make_mut(&mut self.blocks).get_mut(i)?.bytes_mut())
    }

    /// The bytes from a place to the end of its block.
    #[must_use]
    pub fn bytes_in(&self, place: Place) -> Option<&[u8]> {
        self.bytes_at(place.block)?.get(place.offset as usize..)
    }

    /// The value at a place.
    #[must_use]
    pub fn read<T: AnyBitPattern>(&self, place: Place) -> Option<T> {
        self.bytes_in(place)?.get(..size_of::<T>()).map(bytemuck::pod_read_unaligned)
    }

    /// Writes a value at a place.
    pub fn write<T: NoUninit>(&mut self, place: Place, value: &T) -> bool {
        self.write_bytes(place, bytemuck::bytes_of(value))
    }

    /// Writes bytes at a place.
    pub fn write_bytes(&mut self, place: Place, bytes: &[u8]) -> bool {
        let block = self.bytes_at_mut(place.block).and_then(|b| b.get_mut(place.offset as usize..));
        match block.and_then(|b| b.get_mut(..bytes.len())) {
            Some(d) => {
                d.copy_from_slice(bytes);
                true
            }
            None => false,
        }
    }

    /// The `T`s in the block at an address.
    #[must_use]
    pub fn all<T: DnaStruct>(&self, ptr: Ptr) -> &[T] {
        self.block(ptr).map_or(&[], |b| b.structs::<T>())
    }

    /// The struct at an address.
    #[must_use]
    pub fn one<T: DnaStruct>(&self, ptr: Ptr) -> Option<&T> {
        self.all(ptr).first()
    }

    /// The struct at an address whose block is of another type or of none: a base struct of it.
    #[must_use]
    pub fn cast<T: DnaStruct>(&self, ptr: Ptr) -> Option<&T> {
        bytemuck::try_from_bytes(self.bytes_at(ptr)?.get(..size_of::<T>())?).ok()
    }

    /// The ID's own struct.
    #[must_use]
    pub fn own<T: DnaStruct>(&self) -> Option<&T> {
        self.one(self.addr)
    }

    /// `n` structs from an address on, as many of them as there are.
    #[must_use]
    pub fn structs<T: DnaStruct>(&self, ptr: Ptr, n: i32) -> &[T] {
        let all = self.all::<T>(ptr);
        all.get(..usize::try_from(n).unwrap_or(0).min(all.len())).unwrap_or(&[])
    }

    /// `n` plain values from an address on, as many of them as there are.
    #[must_use]
    pub fn array<T: AnyBitPattern>(&self, ptr: Ptr, n: i32) -> &[T] {
        let Some(b) = self.bytes_at(ptr) else { return &[] };
        let n = usize::try_from(n).unwrap_or(0).min(b.len().checked_div(size_of::<T>()).unwrap_or(0));
        b.get(..n * size_of::<T>()).and_then(|b| bytemuck::try_cast_slice(b).ok()).unwrap_or(&[])
    }

    /// The structs of a `ListBase` with their addresses. Items of a list may be bigger structs that
    /// start with a `T`.
    pub fn list<T: DnaStruct>(&self, list: ListBase) -> impl Iterator<Item = (Ptr, &T)> {
        let mut next = list.first_;
        // Bounded against cycles in damaged files.
        let mut left = self.blocks.len();
        std::iter::from_fn(move || {
            left = left.checked_sub(1)?;
            let item = self.cast::<T>(next)?;
            let this = next;
            // `next` is the first member of every struct that can be in a list.
            next = self.array::<u64>(this, 1).first().map_or(Ptr::NULL, |p| Ptr(*p));
            Some((this, item))
        })
    }

    /// The string at an address, empty for none.
    #[must_use]
    pub fn string(&self, ptr: Ptr) -> Cow<'_, str> {
        str_of(self.bytes_at(ptr).unwrap_or(&[]))
    }

    /// Changes the struct at an address.
    pub fn modify<T: DnaStruct>(&mut self, ptr: Ptr, f: impl FnOnce(&mut T)) -> bool {
        if self.one::<T>(ptr).is_none() {
            return false;
        }
        let bytes = self.bytes_at_mut(ptr).and_then(|b| b.get_mut(..size_of::<T>()));
        match bytes.and_then(|b| bytemuck::try_from_bytes_mut::<T>(b).ok()) {
            Some(v) => {
                f(v);
                true
            }
            None => false,
        }
    }

    /// Adds a block, at an address that no other block has.
    fn add(&mut self, addr: u64, sdna_index: u32, bytes: &[u8]) {
        let blocks = Arc::make_mut(&mut self.blocks);
        let at = blocks.partition_point(|b| b.addr <= addr);
        let data = BlockData::Owned(Arc::new(AlignedBytes::new(bytes)));
        blocks.insert(at, Block { addr, sdna_index, data });
    }

    /// Adds a block another copy of this data got, at the address it has there.
    pub fn add_block(&mut self, addr: Ptr, sdna_index: u32, bytes: &[u8]) {
        self.add(addr.0, sdna_index, bytes);
    }

    /// Takes a block out. Pointers to it must be gone.
    pub fn remove_block(&mut self, addr: Ptr) {
        self.remove_blocks(&[addr]);
    }

    /// Takes many blocks out at once.
    pub fn remove_blocks(&mut self, addrs: &[Ptr]) {
        let mut gone: Vec<u64> = addrs.iter().map(|a| a.0).collect();
        gone.sort_unstable();
        Arc::make_mut(&mut self.blocks).retain(|b| gone.binary_search(&b.addr).is_err());
    }

    /// Whether both have all blocks in common.
    #[must_use]
    pub fn is_shared_with(&self, other: &IdData) -> bool {
        Arc::ptr_eq(&self.blocks, &other.blocks)
    }

    /// The ID struct that every ID's own struct starts with.
    #[must_use]
    pub fn id(&self) -> Option<&dna::ID> {
        self.cast(self.addr)
    }
}

/// An ID of the Main.
pub struct Id {
    pub data: IdData,
    /// The name with the two letters of the type.
    pub name: String,
    /// The same as long as the program runs, and never given to another ID.
    pub session_uid: u32,
    /// The ID that this one is a part of: node trees of materials and the like, and the first
    /// collections of scenes (`ID_FLAG_EMBEDDED_DATA`). Its data is in the owner's blocks.
    pub owner: Option<IdRef>,
    /// `ID.recalc`: what was changed and not looked at yet (`IDRecalcFlag`).
    pub recalc: u32,
    /// `ID.recalc_after_undo_push`.
    pub recalc_after_undo_push: u32,
    /// `Object.runtime` of an object: what the active dependency graph found out last.
    pub runtime: Option<Box<ObjectRuntime>>,
}

/// The IDs of the program.
#[derive(Default)]
pub struct Main {
    ids: Vec<Option<Id>>,
    by_addr: FxHashMap<u64, IdRef>,
    /// Per type, in the order of the Main's lists. Embedded IDs aren't in them.
    lists: FxHashMap<[u8; 2], Vec<IdRef>>,
    /// The last address given to new data.
    last_address: u64,
    /// The scene that was open in the window.
    pub curscene: Option<IdRef>,
    /// The view layers with their bases, by address (see [`crate::layer`]).
    pub(crate) layers: Layers,
}

/// The members that hold embedded IDs, by type: their place in the struct and the embedded type.
fn embedded_members(code: [u8; 2]) -> &'static [(usize, [u8; 2])] {
    macro_rules! at {
        ($t:ident.$m:ident, $c:expr) => {
            const { &[(std::mem::offset_of!(dna::$t, $m), *$c)] }
        };
    }
    match &code {
        b"MA" => at!(Material.nodetree, b"NT"),
        b"WO" => at!(World.nodetree, b"NT"),
        b"LA" => at!(Light.nodetree, b"NT"),
        b"TE" => at!(Tex.nodetree, b"NT"),
        b"LS" => at!(FreestyleLineStyle.nodetree, b"NT"),
        b"SC" => {
            const SC: &[(usize, [u8; 2])] = &[
                (std::mem::offset_of!(dna::Scene, nodetree), *b"NT"),
                (std::mem::offset_of!(dna::Scene, master_collection), *b"GR"),
            ];
            SC
        }
        _ => &[],
    }
}

impl Main {
    /// Opens a file as the program does: read, brought to the current version, its view layers made
    /// to match its collections.
    pub fn open(path: &Path) -> Result<Main, BlendError> {
        Main::from_file(&Arc::new(BlendFile::open(path)?))
    }

    /// The IDs of a file.
    pub fn from_file(file: &Arc<BlendFile>) -> Result<Main, BlendError> {
        let (blocks, _) = upgrade::upgraded_blocks(file)?;
        let mut old = blenloader::bmain::Main::new(file.header.version, file.subversion(), blocks);
        versioning::read_legacy_data(&mut old);
        versioning::do_versions(&mut old);
        let blocks = old.into_blocks();
        let mut main = Main::default();
        main.add_blocks(file, &blocks);
        Ok(main)
    }

    /// Adds the IDs in a file's blocks (in file order, in the current DNA).
    fn add_blocks(&mut self, file: &Arc<BlendFile>, blocks: &[BlockOut<'_>]) {
        // Blocks that still are the file's are shared with it. They come in the order of the file.
        let mut places = file.blocks().iter().enumerate().filter(|(_, b)| b.len > 0).map(|(i, _)| i as u32);
        let mut place_of = |data: &[u8]| {
            let (start, len) = (data.as_ptr() as usize, data.len());
            let mut look = places.clone();
            let i = look.find(|i| {
                file.block(*i).is_some_and(|b| b.data().as_ptr() as usize == start && b.data().len() == len)
            })?;
            places = look;
            Some(i)
        };
        let mut curscene = Ptr::NULL;
        let mut in_id = false;
        let mut ids: Vec<(Ptr, [u8; 2], Vec<Block>)> = Vec::new();
        for b in blocks {
            if b.code == *b"DATA" {
                if let Some((_, _, blocks)) = ids.last_mut().filter(|_| in_id) {
                    blocks.push(new_block(file, b, &mut place_of));
                }
                continue;
            }
            in_id = false;
            if b.code == *b"GLOB"
                && let Some(g) = read_struct::<dna::FileGlobal>(b)
            {
                curscene = g.curscene;
            }
            let [c0, c1, 0, 0] = b.code else { continue };
            // By the ID's own name: the block codes of some types are others.
            let name = std::mem::offset_of!(dna::ID, name);
            let code = b.data.get(name..name + 2).and_then(|n| n.try_into().ok()).unwrap_or([c0, c1]);
            // `ID` blocks stand for IDs of other files.
            if b.sdna_index == 0 || b.data.len() <= size_of::<dna::ID>() || code == [0, 0] {
                continue;
            }
            in_id = true;
            ids.push((Ptr(b.old), code, vec![new_block(file, b, &mut place_of)]));
        }
        for (addr, code, mut blocks) in ids {
            // Stable, so that of two blocks at one address the later one is found.
            blocks.sort_by_key(|b| b.addr);
            self.add_id(IdData { addr, code, blocks: Arc::new(blocks) });
        }
        self.curscene = self.find(curscene).or_else(|| self.ids(*b"SC").first().copied());
        self.forget_embedded_targets();
    }

    /// Whether there is an embedded ID at an address.
    fn is_embedded(&self, ptr: Ptr) -> bool {
        self.find(ptr).and_then(|id| self.id(id)).is_some_and(|id| id.owner.is_some())
    }

    /// Reading a file doesn't find embedded IDs for pointers from elsewhere: drivers that read from node trees
    /// of materials have no target after it.
    fn forget_embedded_targets(&mut self) {
        let mut found = Vec::new();
        for (id, i) in self.all_ids().filter(|(_, i)| i.owner.is_none()) {
            for b in i.data.blocks() {
                if b.structs::<dna::DriverVar>().iter().any(|v| v.targets.iter().any(|t| self.is_embedded(t.id))) {
                    found.push((id, Ptr(b.addr)));
                }
            }
        }
        for (id, var) in found {
            let Some(mut v) = self.id(id).and_then(|i| i.data.one::<dna::DriverVar>(var)).copied() else { continue };
            for t in v.targets.iter_mut().filter(|t| self.is_embedded(t.id)) {
                t.id = Ptr::NULL;
            }
            self.edit(id, |data| data.modify::<dna::DriverVar>(var, |old| *old = v));
        }
    }

    /// Adds an ID with the ones embedded in it.
    fn add_id(&mut self, data: IdData) -> IdRef {
        let code = data.code;
        let embedded: Vec<(Ptr, [u8; 2])> = embedded_members(code)
            .iter()
            .filter_map(|(at, code)| {
                let ptr = data.bytes_at(data.addr)?.get(*at..at + 8)?;
                let ptr = Ptr(bytemuck::pod_read_unaligned(ptr));
                data.block(ptr)?;
                Some((ptr, *code))
            })
            .collect();
        let blocks = Arc::clone(&data.blocks);
        let id = self.push_id(data, None);
        self.lists.entry(code).or_default().push(id);
        for (addr, code) in embedded {
            self.push_id(IdData { addr, code, blocks: Arc::clone(&blocks) }, Some(id));
        }
        id
    }

    fn push_id(&mut self, data: IdData, owner: Option<IdRef>) -> IdRef {
        let r = IdRef(u32::try_from(self.ids.len()).unwrap_or(u32::MAX));
        self.by_addr.insert(data.addr.0, r);
        let id = data.id();
        let name = id.map(|id| str_of(&id.name).into_owned()).unwrap_or_default();
        // What was saved isn't what is to be done now.
        let runtime = (&data.code == b"OB").then(Box::default);
        let session_uid = r.0 + 1;
        self.ids.push(Some(Id { data, name, session_uid, owner, recalc: 0, recalc_after_undo_push: 0, runtime }));
        r
    }

    /// How many places there are for IDs: every [`IdRef`] is below.
    #[must_use]
    pub fn len(&self) -> usize {
        self.ids.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    #[must_use]
    pub fn id(&self, r: IdRef) -> Option<&Id> {
        self.ids.get(r.0 as usize)?.as_ref()
    }

    pub fn id_mut(&mut self, r: IdRef) -> Option<&mut Id> {
        self.ids.get_mut(r.0 as usize)?.as_mut()
    }

    /// All IDs with their places, embedded ones too.
    pub fn all_ids(&self) -> impl Iterator<Item = (IdRef, &Id)> {
        self.ids.iter().enumerate().filter_map(|(i, id)| Some((IdRef(u32::try_from(i).ok()?), id.as_ref()?)))
    }

    /// The places of all IDs, for work on several at once.
    pub fn all_ids_mut(&mut self) -> &mut [Option<Id>] {
        &mut self.ids
    }

    /// The ID at an address.
    #[must_use]
    pub fn find(&self, ptr: Ptr) -> Option<IdRef> {
        if ptr.is_null() { None } else { self.by_addr.get(&ptr.0).copied() }
    }

    /// The IDs of a type in the order of the Main's list, without embedded ones.
    #[must_use]
    pub fn ids(&self, code: [u8; 2]) -> &[IdRef] {
        self.lists.get(&code).map_or(&[], Vec::as_slice)
    }

    /// Puts an ID before another one in the list of its type, or at the end (as `id_sort_by_name` asks for).
    pub fn move_id(&mut self, id: IdRef, before: Option<IdRef>) {
        let Some(code) = self.id(id).map(|i| i.data.code) else { return };
        let Some(list) = self.lists.get_mut(&code) else { return };
        list.retain(|i| *i != id);
        let at = before.and_then(|b| list.iter().position(|i| *i == b)).unwrap_or(list.len());
        list.insert(at, id);
    }

    /// The ID with a name, with the two letters of the type.
    #[must_use]
    pub fn find_name(&self, name: &str) -> Option<IdRef> {
        let code = name.as_bytes().get(..2)?.try_into().ok()?;
        self.ids(code).iter().copied().find(|r| self.id(*r).is_some_and(|id| id.name == name))
    }

    /// The struct of an ID.
    #[must_use]
    pub fn own<T: DnaStruct>(&self, r: IdRef) -> Option<&T> {
        self.id(r)?.data.own()
    }

    /// Changes the data of an ID: also what it shares with the IDs embedded in it, or the one it is
    /// embedded in. Changes to scenes and collections bring the view layers up to date again
    /// (`BKE_view_layer_need_resync_tag`).
    pub fn edit<R>(&mut self, r: IdRef, f: impl FnOnce(&mut IdData) -> R) -> Option<R> {
        let root = self.id(r)?.owner.unwrap_or(r);
        // Those embedded in an ID come right after it.
        let parts: Vec<IdRef> = (root.0..)
            .map(IdRef)
            .take_while(|i| *i == root || self.id(*i).is_some_and(|id| id.owner == Some(root)))
            .collect();
        // Nobody else may have the blocks, or writing copies them.
        let mut blocks = Arc::default();
        for part in &parts {
            if let Some(id) = self.id_mut(*part) {
                blocks = std::mem::take(&mut id.data.blocks);
            }
        }
        let id = &mut self.id_mut(r)?.data;
        id.blocks = blocks;
        let result = f(id);
        let blocks = Arc::clone(&id.blocks);
        let mut has_layers = false;
        for part in parts {
            let Some(id) = self.id_mut(part) else { continue };
            id.data.blocks = Arc::clone(&blocks);
            let name = id.data.id().map(|dna| str_of(&dna.name));
            if let Some(name) = name.filter(|n| *n != id.name).map(std::borrow::Cow::into_owned) {
                id.name = name;
            }
            has_layers |= matches!(&id.data.code, b"SC" | b"GR");
        }
        if has_layers {
            self.layers.need_resync();
        }
        Some(result)
    }

    /// Changes the struct of an ID.
    pub fn modify<T: DnaStruct>(&mut self, r: IdRef, f: impl FnOnce(&mut T)) -> bool {
        self.edit(r, |id| id.modify(id.addr, f)).unwrap_or(false)
    }

    /// Says that view layers have to be made to match the collections and objects again
    /// (`BKE_view_layer_need_resync_tag` for all of them).
    pub fn view_layers_need_resync(&mut self) {
        self.layers.need_resync();
    }

    /// [`Main::edit`] for values that have no part in what view layers show: time, animation.
    pub fn edit_values<R>(&mut self, r: IdRef, f: impl FnOnce(&mut IdData) -> R) -> Option<R> {
        let is_synced = self.layers.is_synced();
        let result = self.edit(r, f);
        self.layers.set_synced(is_synced);
        result
    }

    /// Sets the scene's current frame (`BKE_scene_frame_set`).
    pub fn scene_frame_set(&mut self, scene: IdRef, frame: f32) {
        self.edit_values(scene, |id| {
            id.modify::<dna::Scene>(id.addr, |s| crate::scene_time::scene_frame_set(s, frame));
        });
    }

    /// The end of the data at the highest address.
    #[must_use]
    pub fn highest_address(&self) -> u64 {
        let ends = self.all_ids().flat_map(|(_, i)| i.data.blocks()).map(|b| b.addr + b.bytes().len() as u64);
        ends.max().unwrap_or(0).max(self.last_address)
    }

    /// An address that no ID has, and no block of one.
    fn new_address(&mut self, of: Option<IdRef>) -> u64 {
        loop {
            self.last_address += 16;
            let addr = self.last_address;
            let is_used = |id: &Id| id.data.block(Ptr(addr)).is_some();
            if !self.by_addr.contains_key(&addr) && !of.and_then(|r| self.id(r)).is_some_and(is_used) {
                return addr;
            }
        }
    }

    /// Adds structs to the data of an ID; their address.
    pub fn alloc<T: DnaStruct>(&mut self, r: IdRef, items: &[T]) -> Ptr {
        self.alloc_bytes(r, T::SDNA_INDEX as u32, bytemuck::cast_slice(items))
    }

    pub fn alloc_bytes(&mut self, r: IdRef, sdna_index: u32, bytes: &[u8]) -> Ptr {
        let addr = self.new_address(Some(r));
        self.edit(r, |id| id.add(addr, sdna_index, bytes));
        Ptr(addr)
    }

    /// Adds an ID with only its own struct, named as `name` with the two letters of the type.
    pub fn new_id<T: DnaStruct>(&mut self, name: &str, mut value: T) -> Option<IdRef> {
        let code: [u8; 2] = name.as_bytes().get(..2)?.try_into().ok()?;
        let at = std::mem::offset_of!(dna::ID, name);
        dna::set_str(bytemuck::bytes_of_mut(&mut value).get_mut(at..at + 258)?, name);
        let addr = self.new_address(None);
        let mut data = IdData { addr: Ptr(addr), code, blocks: Arc::default() };
        data.add(addr, T::SDNA_INDEX as u32, bytemuck::bytes_of(&value));
        Some(self.add_id(data))
    }

    /// Takes an ID out, with the ones embedded in it. Pointers to it must be gone.
    pub fn remove_id(&mut self, r: IdRef) {
        let parts: Vec<IdRef> =
            self.all_ids().filter(|(i, id)| *i == r || id.owner == Some(r)).map(|(i, _)| i).collect();
        for part in parts {
            let Some(id) = self.ids.get_mut(part.0 as usize).and_then(Option::take) else { continue };
            self.by_addr.remove(&id.data.addr.0);
            if let Some(list) = self.lists.get_mut(&id.data.code) {
                list.retain(|i| *i != part);
            }
        }
        self.layers.need_resync();
    }
}

fn read_struct<T: DnaStruct>(b: &BlockOut<'_>) -> Option<T> {
    (b.sdna_index as usize == T::SDNA_INDEX)
        .then(|| b.data.get(..size_of::<T>()).map(bytemuck::pod_read_unaligned))
        .flatten()
}

/// A block of a file, shared with the file where that has it as it is needed here.
fn new_block(file: &Arc<BlendFile>, b: &BlockOut<'_>, place_of: &mut impl FnMut(&[u8]) -> Option<u32>) -> Block {
    let shared = match &b.data {
        Cow::Borrowed(d) if !d.is_empty() && (d.as_ptr() as usize).is_multiple_of(16) => place_of(d),
        _ => None,
    };
    let data = match shared {
        Some(i) => BlockData::File(Arc::clone(file), i),
        None => BlockData::Owned(Arc::new(AlignedBytes::new(&b.data))),
    };
    Block { addr: b.old, sdna_index: b.sdna_index, data }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object(name: &str, at: f32) -> (String, dna::Object) {
        let mut ob = dna::Object::zeroed();
        ob.loc = [at; 3];
        (name.to_owned(), ob)
    }

    #[test]
    fn copies_share_until_written() {
        let mut main = Main::default();
        let (name, ob) = object("OBa", 1.0);
        let a = main.new_id(&name, ob).unwrap();
        let big = main.alloc_bytes(a, 0, &vec![7; 1 << 20]);
        let copy = main.id(a).unwrap().data.clone();
        assert!(copy.is_shared_with(&main.id(a).unwrap().data));

        // Writing to one block leaves the others shared, and the copy as it was.
        assert!(main.modify::<dna::Object>(a, |ob| ob.loc[0] = 5.0));
        let now = &main.id(a).unwrap().data;
        assert_eq!(now.own::<dna::Object>().unwrap().loc, [5.0, 1.0, 1.0]);
        assert_eq!(copy.own::<dna::Object>().unwrap().loc, [1.0; 3]);
        assert!(now.block(big).unwrap().is_shared_with(copy.block(big).unwrap()));
        assert!(!now.block(now.addr).unwrap().is_shared_with(copy.block(copy.addr).unwrap()));
    }

    #[test]
    fn lists_arrays_and_strings() {
        let mut main = Main::default();
        let (name, ob) = object("OBa", 0.0);
        let a = main.new_id(&name, ob).unwrap();
        let groups: Vec<Ptr> = (0..3)
            .map(|i| {
                let mut g = dna::bDeformGroup::zeroed();
                dna::set_str(&mut g.name, &format!("g{i}"));
                main.alloc(a, &[g])
            })
            .collect();
        let (at, last) = (groups[0], groups[1]);
        main.edit(a, |id| {
            id.modify::<dna::bDeformGroup>(at, |g| g.next = groups[2]);
            id.modify::<dna::bDeformGroup>(groups[2], |g| g.next = last);
        });
        let id = &main.id(a).unwrap().data;
        let names: Vec<String> = id
            .list::<dna::bDeformGroup>(ListBase { first_: at, last_: last })
            .map(|(_, g)| str_of(&g.name).into_owned())
            .collect();
        assert_eq!(names, ["g0", "g2", "g1"]);
        assert!(id.one::<dna::bDeformGroup>(Ptr(at.0 + 4)).is_none(), "addresses are of whole blocks");
        assert!(id.one::<dna::Object>(at).is_none(), "another type");
        let s = main.alloc_bytes(a, 0, b"text\0");
        assert_eq!(main.id(a).unwrap().data.string(s), "text");
    }

    #[test]
    fn values_have_places_in_blocks() {
        let mut main = Main::default();
        let a = main.new_id("OBa", object("", 0.0).1).unwrap();
        let place = |at: Ptr| Place::new(at, std::mem::offset_of!(dna::Object, loc) + 4);
        main.edit(a, |id| assert!(id.write(place(id.addr), &2.5f32)));
        assert_eq!(main.own::<dna::Object>(a).unwrap().loc, [0.0, 2.5, 0.0]);
        let id = &main.id(a).unwrap().data;
        assert_eq!(id.read::<f32>(place(id.addr)), Some(2.5));
        assert_eq!(id.read::<f32>(Place::new(id.addr, size_of::<dna::Object>())), None);
    }

    #[test]
    fn ids_go_and_come() {
        let mut main = Main::default();
        let refs: Vec<IdRef> = ["OBa", "OBb", "OBc"].iter().filter_map(|n| main.new_id(n, object(n, 0.0).1)).collect();
        assert_eq!(main.find_name("OBb"), Some(refs[1]));
        let addr = main.id(refs[1]).unwrap().data.addr;
        assert_eq!(main.find(addr), Some(refs[1]));
        main.remove_id(refs[1]);
        assert_eq!(main.ids(*b"OB"), [refs[0], refs[2]]);
        assert_eq!(main.find(addr), None);
        let d = main.new_id("OBd", object("", 0.0).1).unwrap();
        assert_ne!(d, refs[1], "places aren't used again");
    }
}
