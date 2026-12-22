// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Following pointers between blocks: which block was written at an address.
//!
//! The original rebuilds hash maps from old addresses to new allocations as it reads
//! (`oldnewmap_insert`, one per ID's data). Here the blocks never move, so a lookup only has to
//! find the block written at an address. A block's data pointers are looked up in its own ID's
//! scope first (the `DATA` blocks right after the ID block), then among the IDs, then across the
//! whole file (older files, whose addresses were unique file wide).
//!
//! No hash maps: every scope's `DATA` blocks sit next to each other in one array sorted by
//! address within the scope (scopes are small, so each sort is tiny and they run in parallel), the
//! IDs in one sorted array, and the file-wide array is only built when first needed. Lookups are
//! binary searches.

use crate::BHead;
use blenlib::threading::{isolate_task, parallel_sort};
use rayon::prelude::*;
use std::sync::OnceLock;

/// The scope of blocks before the first ID (or other top-level) block.
pub const NO_SCOPE: u32 = u32::MAX;

pub(crate) struct AddressMap {
    /// Per block: the block index of the ID (or other top-level block) owning it.
    pub scope: Vec<u32>,
    /// `(address, block)` of every ID block, sorted.
    ids: Vec<(u64, u32)>,
    /// `(address, block)` of every `DATA` block, in scope order, sorted by address in each scope.
    scoped: Vec<(u64, u32)>,
    /// Per block: for owner blocks, the range of their `DATA` blocks in `scoped`.
    ranges: Vec<[u32; 2]>,
    /// The range of the `DATA` blocks before any owner.
    orphan: [u32; 2],
    /// `(address, block)` of every `DATA` block in the file, sorted, built on first use.
    all: OnceLock<Vec<(u64, u32)>>,
}

/// The last entry for `ptr` in a sorted array (the original's maps keep the last insert).
fn find_last(v: &[(u64, u32)], ptr: u64) -> Option<u32> {
    let end = v.partition_point(|&(old, _)| old <= ptr);
    let &(old, index) = v.get(end.checked_sub(1)?)?;
    (old == ptr).then_some(index)
}

/// The first entry for `ptr` in a sorted array.
fn find_first(v: &[(u64, u32)], ptr: u64) -> Option<u32> {
    let start = v.partition_point(|&(old, _)| old < ptr);
    let &(old, index) = v.get(start)?;
    (old == ptr).then_some(index)
}

impl AddressMap {
    pub fn new(blocks: &[BHead]) -> AddressMap {
        let n = blocks.len();
        let mut scope = Vec::with_capacity(n);
        let mut ids = Vec::new();
        let mut scoped = Vec::with_capacity(n);
        let mut ranges = vec![[0u32; 2]; n];
        let mut orphan = [0u32; 2];
        let mut segments: Vec<[u32; 2]> = Vec::new();
        let mut owner = NO_SCOPE;
        let mut start = 0u32;
        let mut close = |owner: u32, start: u32, end: u32, ranges: &mut [[u32; 2]], orphan: &mut [u32; 2]| {
            let range = [start, end];
            if owner == NO_SCOPE {
                *orphan = range;
            } else if let Some(r) = ranges.get_mut(owner as usize) {
                *r = range;
            }
            if end > start + 1 {
                segments.push(range);
            }
        };
        for (i, b) in blocks.iter().enumerate() {
            let i = i as u32;
            if &b.code == b"DATA" {
                scope.push(owner);
                scoped.push((b.old, i));
            } else {
                close(owner, start, scoped.len() as u32, &mut ranges, &mut orphan);
                owner = i;
                start = scoped.len() as u32;
                scope.push(i);
                if b.is_id() {
                    ids.push((b.old, i));
                }
            }
        }
        close(owner, start, scoped.len() as u32, &mut ranges, &mut orphan);
        ids.par_sort_unstable();

        // Sort each scope's run in place, in parallel.
        let mut slices = Vec::with_capacity(segments.len());
        let mut rest = scoped.as_mut_slice();
        let mut pos = 0usize;
        for [s, e] in segments {
            let (s, e) = (s as usize, e as usize);
            let Some((_, tail)) = rest.split_at_mut_checked(s.saturating_sub(pos)) else { break };
            let Some((seg, tail)) = tail.split_at_mut_checked(e.saturating_sub(s)) else { break };
            slices.push(seg);
            rest = tail;
            pos = e;
        }
        slices.into_par_iter().with_min_len(64).for_each(|s| s.sort_unstable());

        AddressMap { scope, ids, scoped, ranges, orphan, all: OnceLock::new() }
    }

    /// The block written at `ptr`, looked up from a struct in scope `scope`.
    pub fn resolve(&self, scope: u32, ptr: u64) -> Option<u32> {
        if ptr == 0 {
            return None;
        }
        let [s, e] = if scope == NO_SCOPE { self.orphan } else { *self.ranges.get(scope as usize)? };
        self.scoped
            .get(s as usize..e as usize)
            .and_then(|run| find_last(run, ptr))
            .or_else(|| find_last(&self.ids, ptr))
            .or_else(|| find_first(self.all(), ptr))
    }

    fn all(&self) -> &[(u64, u32)] {
        self.all.get_or_init(|| {
            let mut v = self.scoped.clone();
            // Threads that read the file wait for it.
            if v.len() <= 4096 {
                v.sort_unstable()
            } else {
                isolate_task(|| parallel_sort(&mut v))
            }
            v
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(code: &[u8; 4], old: u64) -> BHead {
        BHead { code: *code, sdna_index: 0, old, len: 0, nr: 1, data_offset: 0 }
    }

    #[test]
    fn scoped_lookups_match_the_map_rules() {
        let blocks = vec![
            block(b"DATA", 7),     // 0: before any owner
            block(b"OB\0\0", 100), // 1
            block(b"DATA", 30),    // 2
            block(b"DATA", 10),    // 3
            block(b"DATA", 30),    // 4: same address again in the scope: the last one wins
            block(b"ME\0\0", 200), // 5
            block(b"DATA", 10),    // 6: same address as 3 in another scope
            block(b"GLOB", 300),   // 7: a top-level block that is not an ID
            block(b"DATA", 40),    // 8
        ];
        let m = AddressMap::new(&blocks);
        assert_eq!(m.scope, vec![NO_SCOPE, 1, 1, 1, 1, 5, 5, 7, 7]);
        assert_eq!(m.resolve(1, 10), Some(3));
        assert_eq!(m.resolve(5, 10), Some(6));
        assert_eq!(m.resolve(1, 30), Some(4));
        assert_eq!(m.resolve(NO_SCOPE, 7), Some(0));
        // IDs from anywhere.
        assert_eq!(m.resolve(5, 100), Some(1));
        assert_eq!(m.resolve(7, 200), Some(5));
        // Not an ID: only reachable through its scope or the file-wide fallback.
        assert_eq!(m.resolve(1, 300), None);
        // Fallback across scopes: the first block written at the address.
        assert_eq!(m.resolve(7, 10), Some(3));
        assert_eq!(m.resolve(1, 40), Some(8));
        assert_eq!(m.resolve(1, 0), None);
        assert_eq!(m.resolve(1, 12345), None);
    }
}
