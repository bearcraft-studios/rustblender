// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The data of the program for RNA to read: originals, evaluated copies, or one evaluated ID to
//! write to.
//!
//! RNA's addresses are a block's and how far into it; what block is said by a number. These are numbers
//! of blocks as they were asked for, so that nothing has to be counted before.

use crate::depsgraph::Depsgraph;
use blenkernel::bmain::{IdData, IdRef, Main, Place};
use dna::Ptr;
use rna::{DataPtr, RnaData};
use std::sync::{Mutex, OnceLock, PoisonError};

/// Evaluated IDs that were looked at, each kept as it was then.
#[derive(Default)]
struct Held {
    first: OnceLock<Box<HeldId>>,
}

struct HeldId {
    id: IdRef,
    data: IdData,
    next: Held,
}

impl Held {
    /// The data of an ID, from `make` the first time.
    fn get(&self, id: IdRef, make: impl Fn() -> Option<IdData>) -> Option<&IdData> {
        let mut list = self;
        loop {
            let held = match list.first.get() {
                Some(held) => held,
                None => {
                    let held = Box::new(HeldId { id, data: make()?, next: Held::default() });
                    // Another thread may have put another one here first.
                    list.first.get_or_init(|| held)
                }
            };
            if held.id == id {
                return Some(&held.data);
            }
            list = &held.next;
        }
    }
}

/// All IDs, to read: the originals, or with a graph its evaluated copies of those it has.
pub(crate) struct MainData<'m> {
    main: &'m Main,
    graph: Option<&'m Depsgraph>,
    held: Held,
    blocks: Mutex<Vec<(IdRef, u32)>>,
}

impl<'m> MainData<'m> {
    pub(crate) fn new(main: &'m Main, graph: Option<&'m Depsgraph>) -> MainData<'m> {
        MainData { main, graph, held: Held::default(), blocks: Mutex::default() }
    }

    /// The data of an ID as this reads it.
    pub(crate) fn id_data(&self, id: IdRef) -> Option<&IdData> {
        let original = &self.main.id(id)?.data;
        let Some(graph) = self.graph.filter(|g| g.find_id_node(id).is_some()) else { return Some(original) };
        self.held.get(id, || graph.evaluated(id).map(|e| e.data.clone()))
    }

    /// A block by its place in its ID.
    fn at(&self, id: IdRef, block: usize, addr: Ptr) -> Option<DataPtr> {
        let mut blocks = self.blocks.lock().unwrap_or_else(PoisonError::into_inner);
        blocks.push((id, u32::try_from(block).ok()?));
        Some(DataPtr { addr, block: u32::try_from(blocks.len()).ok()? - 1 })
    }

    /// Some data of an ID by its address.
    pub(crate) fn data_ptr(&self, id: IdRef, addr: Ptr) -> Option<DataPtr> {
        self.at(id, self.id_data(id)?.block_index(addr)?, addr)
    }

    /// The ID that some data is in, and the address of its block with how far into it it is.
    pub(crate) fn place(&self, at: DataPtr) -> Option<(IdRef, Place)> {
        let (id, block) = *self.blocks.lock().unwrap_or_else(PoisonError::into_inner).get(at.block as usize)?;
        let addr = self.id_data(id)?.blocks().get(block as usize)?.addr;
        Some((id, Place::new(Ptr(addr), usize::try_from(at.addr.0.checked_sub(addr)?).ok()?)))
    }
}

impl RnaData for MainData<'_> {
    fn find(&self, from: DataPtr, addr: Ptr) -> Option<DataPtr> {
        let (id, _) = *self.blocks.lock().unwrap_or_else(PoisonError::into_inner).get(from.block as usize)?;
        let to_id = self.main.find(addr);
        match self.id_data(id).and_then(|d| d.block_index(addr)) {
            // Embedded IDs are in the blocks of what they are in, but IDs themselves.
            Some(block) => self.at(to_id.unwrap_or(id), block, addr),
            None => self.data_ptr(to_id?, addr),
        }
    }

    fn bytes(&self, at: DataPtr) -> Option<&[u8]> {
        let (id, block) = *self.blocks.lock().unwrap_or_else(PoisonError::into_inner).get(at.block as usize)?;
        let block = self.id_data(id)?.blocks().get(block as usize)?;
        block.bytes().get(usize::try_from(at.addr.0.checked_sub(block.addr)?).ok()?..)
    }

    fn bytes_mut(&mut self, _: DataPtr, _: usize) -> Option<&mut [u8]> {
        None
    }

    fn sdna_index(&self, at: DataPtr) -> usize {
        let place = self.place(at).and_then(|(id, p)| self.id_data(id)?.block(p.block));
        place.map_or(0, |b| b.sdna_index as usize)
    }

    fn owner(&self, at: DataPtr) -> Option<DataPtr> {
        let (id, _) = self.place(at)?;
        self.data_ptr(id, self.main.id(id)?.data.addr)
    }

    fn ids(&self, code: [u8; 2]) -> Vec<DataPtr> {
        let ids = self.main.ids(code).iter();
        ids.filter_map(|id| self.data_ptr(*id, self.main.id(*id)?.data.addr)).collect()
    }

    fn move_id(&mut self, _: DataPtr, _: Option<DataPtr>) {}

    fn alloc(&mut self, owner: DataPtr, _: usize, _: &[u8]) -> DataPtr {
        owner
    }

    fn free(&mut self, _: DataPtr) {}
}

/// One ID, to read or to write to. The numbers of its blocks are their places, the same as long as none is
/// added.
pub(crate) enum OneId<'d> {
    Ref(&'d IdData),
    Mut(&'d mut IdData),
}

impl OneId<'_> {
    fn data(&self) -> &IdData {
        match self {
            OneId::Ref(d) => d,
            OneId::Mut(d) => d,
        }
    }

    pub(crate) fn data_ptr(data: &IdData, addr: Ptr) -> Option<DataPtr> {
        Some(DataPtr { addr, block: u32::try_from(data.block_index(addr)?).ok()? })
    }
}

impl RnaData for OneId<'_> {
    fn find(&self, _: DataPtr, addr: Ptr) -> Option<DataPtr> {
        OneId::data_ptr(self.data(), addr)
    }

    fn bytes(&self, at: DataPtr) -> Option<&[u8]> {
        let block = self.data().blocks().get(at.block as usize)?;
        block.bytes().get(usize::try_from(at.addr.0.checked_sub(block.addr)?).ok()?..)
    }

    fn bytes_mut(&mut self, at: DataPtr, len: usize) -> Option<&mut [u8]> {
        let OneId::Mut(data) = self else { return None };
        let addr = data.blocks().get(at.block as usize)?.addr;
        let start = usize::try_from(at.addr.0.checked_sub(addr)?).ok()?;
        data.bytes_at_mut(Ptr(addr))?.get_mut(start..start.checked_add(len)?)
    }

    fn sdna_index(&self, at: DataPtr) -> usize {
        self.data().blocks().get(at.block as usize).map_or(0, |b| b.sdna_index as usize)
    }

    fn owner(&self, _: DataPtr) -> Option<DataPtr> {
        OneId::data_ptr(self.data(), self.data().addr)
    }

    fn ids(&self, _: [u8; 2]) -> Vec<DataPtr> {
        Vec::new()
    }

    fn move_id(&mut self, _: DataPtr, _: Option<DataPtr>) {}

    fn alloc(&mut self, owner: DataPtr, _: usize, _: &[u8]) -> DataPtr {
        owner
    }

    fn free(&mut self, _: DataPtr) {}
}
