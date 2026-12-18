// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Putting every block's data at an aligned place in one buffer, the copy split over all cores.
//!
//! From 4.5 on, strings are written unpadded and 5.0 has a 17-byte header, so blocks sit at any
//! byte offset in the file. The original copies every block into its own allocation as it reads
//! (one thread). Here one parallel pass copies the blocks straight from the mapped file (or the
//! decompressed buffer) to 16-byte aligned places in one buffer; from then on arrays and structs
//! in blocks are borrowed in place.

use crate::BHead;
use rayon::prelude::*;

/// Block data alignment in buffers made by [`copy_blocks_aligned`].
pub const BLOCK_ALIGN: usize = 16;

/// Pieces of about this many bytes are copied per task.
const CHUNK: usize = 1 << 20;

/// Whether any non-empty block's data is not `align`-aligned in memory, given the address of the
/// buffer the offsets point into.
#[must_use]
pub fn misaligned(buffer_addr: usize, blocks: &[BHead], align: usize) -> bool {
    blocks.iter().any(|b| b.len > 0 && !(buffer_addr + b.data_offset).is_multiple_of(align))
}

/// Copies the header (`header_len` bytes at `header_at` in `src`) and every block's data from
/// `src` into a new buffer, each block [`BLOCK_ALIGN`]-aligned, and points the blocks'
/// `data_offset` at their new places. Returns the buffer and the header's offset in it.
#[must_use]
pub fn copy_blocks_aligned(src: &[u8], header_at: usize, header_len: usize, blocks: &mut [BHead]) -> (Vec<u8>, usize) {
    let upper = header_len + BLOCK_ALIGN + blocks.iter().map(|b| b.len.saturating_add(BLOCK_ALIGN)).sum::<usize>();
    // Zeroed allocation: the system hands out zero pages lazily, so nothing is written twice.
    let mut out = vec![0u8; upper];
    let addr = out.as_ptr() as usize;
    let pad = |at: usize| (BLOCK_ALIGN - (addr + at) % BLOCK_ALIGN) % BLOCK_ALIGN;
    let base = pad(0);
    let mut at = base + header_len;
    let mut plan = Vec::with_capacity(blocks.len());
    for b in blocks.iter_mut() {
        let dst = at + pad(at);
        plan.push((b.data_offset, dst, b.len));
        b.data_offset = dst;
        at = dst + b.len;
    }
    out.truncate(at);
    if let (Some(d), Some(s)) = (out.get_mut(base..base + header_len), src.get(header_at..header_at + header_len)) {
        d.copy_from_slice(s);
    }

    // Disjoint destination slices, grouped into tasks of about CHUNK bytes; big blocks are split.
    let mut tasks: Vec<Vec<(&mut [u8], &[u8])>> = Vec::new();
    let mut cur: Vec<(&mut [u8], &[u8])> = Vec::new();
    let mut cur_len = 0usize;
    let mut pos = base + header_len;
    let mut rest: &mut [u8] = out.get_mut(pos..).unwrap_or_default();
    for &(src_off, dst, len) in &plan {
        let Some((_, tail)) = std::mem::take(&mut rest).split_at_mut_checked(dst - pos) else { break };
        let Some((mut d, tail)) = tail.split_at_mut_checked(len) else { break };
        rest = tail;
        pos = dst + len;
        let Some(mut s) = src.get(src_off..src_off.saturating_add(len)) else { continue };
        while !d.is_empty() {
            let n = d.len().min(CHUNK);
            let Some((dh, dt)) = std::mem::take(&mut d).split_at_mut_checked(n) else { break };
            let Some((sh, st)) = s.split_at_checked(n) else { break };
            cur.push((dh, sh));
            cur_len += n;
            d = dt;
            s = st;
            if cur_len >= CHUNK {
                tasks.push(std::mem::take(&mut cur));
                cur_len = 0;
            }
        }
    }
    if !cur.is_empty() {
        tasks.push(cur);
    }
    tasks.into_par_iter().for_each(|task| {
        for (d, s) in task {
            d.copy_from_slice(s);
        }
    });
    (out, base)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_misaligned_blocks_to_aligned_places() {
        // A 5-byte "header", then blocks at odd offsets, one bigger than a copy chunk.
        let big: Vec<u8> = (0..(CHUNK * 2 + 77)).map(|i| (i % 251) as u8).collect();
        let mut src = b"HEADR".to_vec();
        let mut blocks = Vec::new();
        for data in [vec![1u8, 2, 3], vec![], big.clone(), vec![9, 8, 7, 6, 5]] {
            src.extend_from_slice(&[0xEE; 3]);
            blocks.push(BHead {
                code: *b"DATA",
                sdna_index: 0,
                old: 0,
                len: data.len(),
                nr: 1,
                data_offset: src.len(),
            });
            src.extend_from_slice(&data);
        }
        let want: Vec<Vec<u8>> = blocks.iter().map(|b| src[b.data_offset..][..b.len].to_vec()).collect();
        let (out, base) = copy_blocks_aligned(&src, 0, 5, &mut blocks);
        assert_eq!(&out[base..base + 5], b"HEADR");
        assert!(!misaligned(out.as_ptr() as usize, &blocks, BLOCK_ALIGN));
        for (b, w) in blocks.iter().zip(&want) {
            assert_eq!(&out[b.data_offset..][..b.len], w.as_slice());
        }
        assert_eq!(&out[blocks[2].data_offset..][..big.len()], big.as_slice());
    }
}
