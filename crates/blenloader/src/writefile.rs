// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/writefile.cc (v5.3.1): the file header
// (`get_blend_file_header`), block headers (`write_bhead`), the buffered writing that cuts the
// output into pieces (`mywrite`, `mywrite_flush`), the zstd frames and their seek table
// (`ZstdWriteWrap`), the end block, and saving through a temporary file (`BLO_write_file`).

//! Writing .blend files.
//!
//! The original serialises its in-memory data block by block into a buffer, and compresses
//! each 1-2 MiB piece of it as its own zstd frame on worker threads. Here the blocks of an open
//! file are already in one buffer, so writing borrows them (only block headers and small blocks
//! are copied into the pieces), then every frame is compressed in parallel at once. The pieces
//! are cut exactly where the original cuts them, so the frames are the same.

use crate::{BlendError, BlendFile, Header};
use rayon::prelude::*;
use std::borrow::Cow;
use std::io::Write;
use std::path::{Path, PathBuf};

/// `ZSTD_BUFFER_SIZE`: the write buffer.
const BUFFER_SIZE: usize = 1 << 21;
/// `ZSTD_CHUNK_SIZE`: writes bigger than this are cut into pieces of this size.
const CHUNK_SIZE: usize = 1 << 20;
/// `ZSTD_COMPRESSION_LEVEL`.
const ZSTD_LEVEL: i32 = 3;

/// The form of block headers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BHeadForm {
    /// 32-bit pointers, 20 bytes.
    BHead4,
    /// 64-bit pointers, 32-bit lengths, 24 bytes (before 5.0).
    SmallBHead8,
    /// 64-bit pointers and lengths, 32 bytes (5.0 on, with the 17-byte file header).
    LargeBHead8,
}

impl BHeadForm {
    /// The block headers a file with this header has.
    #[must_use]
    pub fn of(header: &Header) -> BHeadForm {
        match (header.pointer_size, header.format_version) {
            (8, 1) => BHeadForm::LargeBHead8,
            (8, _) => BHeadForm::SmallBHead8,
            _ => BHeadForm::BHead4,
        }
    }
}

/// `get_blend_file_header`: `BLENDER17-01v0503` (format 1), or the 12-byte form
/// `BLENDER-v405` (`-` for 64-bit pointers, `_` for 32-bit, `v` for little-endian).
#[must_use]
pub fn header_bytes(header: &Header) -> Vec<u8> {
    if header.format_version >= 1 {
        format!("BLENDER17-{:02}v{:04}", header.format_version, header.version).into_bytes()
    } else {
        let p = if header.pointer_size == 8 { '-' } else { '_' };
        format!("BLENDER{p}v{}", header.version).into_bytes()
    }
}

/// One block to write.
#[derive(Debug, Clone)]
pub struct BlockOut<'a> {
    pub code: [u8; 4],
    pub sdna_index: u32,
    /// The address identifier written in the header (`BHead.old`).
    pub old: u64,
    pub nr: usize,
    pub data: Cow<'a, [u8]>,
}

impl BlockOut<'_> {
    /// The same block with its own copy of the data.
    #[must_use]
    pub fn into_owned(self) -> BlockOut<'static> {
        BlockOut { data: Cow::Owned(self.data.into_owned()), ..self }
    }
}

/// `WriteData` with `mywrite`: the output as the pieces the original hands its writer (each
/// becomes one zstd frame when compressing).
pub struct Writer<'a> {
    form: BHeadForm,
    pieces: Vec<Cow<'a, [u8]>>,
    buf: Vec<u8>,
}

impl<'a> Writer<'a> {
    /// Starts a file with `header` (`write_blend_file_header`).
    #[must_use]
    pub fn new(header: &Header) -> Writer<'a> {
        let mut w = Writer { form: BHeadForm::of(header), pieces: Vec::new(), buf: Vec::with_capacity(BUFFER_SIZE) };
        w.write(Cow::Owned(header_bytes(header)));
        w
    }

    /// `writedata_do_write`: one piece.
    fn emit(&mut self, piece: Cow<'a, [u8]>) {
        if !piece.is_empty() {
            self.pieces.push(piece);
        }
    }

    /// `mywrite_flush`.
    pub fn flush(&mut self) {
        if !self.buf.is_empty() {
            let full = std::mem::replace(&mut self.buf, Vec::with_capacity(BUFFER_SIZE));
            self.emit(Cow::Owned(full));
        }
    }

    /// `mywrite`: small writes gather in the buffer; a write bigger than a chunk flushes the
    /// buffer and goes out in chunk-sized pieces (borrowed, not copied, when it is borrowed).
    pub fn write(&mut self, data: Cow<'a, [u8]>) {
        let len = data.len();
        if len > CHUNK_SIZE {
            self.flush();
            match data {
                Cow::Borrowed(d) => {
                    for piece in d.chunks(CHUNK_SIZE) {
                        self.emit(Cow::Borrowed(piece));
                    }
                }
                Cow::Owned(d) => {
                    for piece in d.chunks(CHUNK_SIZE) {
                        self.emit(Cow::Owned(piece.to_vec()));
                    }
                }
            }
            return;
        }
        if len + self.buf.len() > BUFFER_SIZE - 1 {
            self.flush();
        }
        self.buf.extend_from_slice(&data);
    }

    /// `write_bhead`.
    fn bhead(&mut self, code: [u8; 4], sdna_index: u32, old: u64, len: usize, nr: usize) {
        let mut h = Vec::with_capacity(32);
        h.extend_from_slice(&code);
        match self.form {
            BHeadForm::LargeBHead8 => {
                h.extend_from_slice(&sdna_index.to_le_bytes());
                h.extend_from_slice(&old.to_le_bytes());
                h.extend_from_slice(&(len as i64).to_le_bytes());
                h.extend_from_slice(&(nr as i64).to_le_bytes());
            }
            BHeadForm::SmallBHead8 => {
                h.extend_from_slice(&(len as i32).to_le_bytes());
                h.extend_from_slice(&old.to_le_bytes());
                h.extend_from_slice(&sdna_index.to_le_bytes());
                h.extend_from_slice(&(nr as i32).to_le_bytes());
            }
            BHeadForm::BHead4 => {
                h.extend_from_slice(&(len as i32).to_le_bytes());
                h.extend_from_slice(&(old as u32).to_le_bytes());
                h.extend_from_slice(&sdna_index.to_le_bytes());
                h.extend_from_slice(&(nr as i32).to_le_bytes());
            }
        }
        self.write(Cow::Owned(h));
    }

    /// One block: its header, then its data (`writestruct_at_address_nr` / `writedata`). Empty
    /// blocks are written too (the original never makes one, but a file being written again keeps
    /// whatever it holds).
    pub fn block(&mut self, b: BlockOut<'a>) {
        self.bhead(b.code, b.sdna_index, b.old, b.data.len(), b.nr);
        self.write(b.data);
    }

    /// The end block, then the last buffered bytes (`mywrite_end`). Returns the pieces.
    #[must_use]
    pub fn finish(mut self) -> Vec<Cow<'a, [u8]>> {
        self.bhead(*b"ENDB", 0, 0, 0, 0);
        self.flush();
        self.pieces
    }
}

/// How a save went.
#[derive(Debug, Clone, Copy, Default)]
pub struct SaveStats {
    /// Uncompressed size.
    pub size: usize,
    /// Size on disk.
    pub written: usize,
    /// zstd frames written (0 when not compressed).
    pub frames: usize,
    /// The part of [`save`] spent waiting for the disk to hold the file (the original does not
    /// wait). It depends on what else is writing to the disk.
    pub sync: std::time::Duration,
}

/// `ZstdWriteWrap`: every piece compressed as one frame, all frames at once on all cores, then
/// written in order with the seek table after them.
fn compress_frames(pieces: &[Cow<'_, [u8]>]) -> std::io::Result<Vec<Vec<u8>>> {
    pieces.par_iter().map(|p| zstd::bulk::compress(p, ZSTD_LEVEL)).collect()
}

/// The pieces as file bytes: plain, or zstd frames with the seekable-format seek table.
pub fn encode(pieces: &[Cow<'_, [u8]>], compress: bool, out: &mut impl Write) -> std::io::Result<SaveStats> {
    let size = pieces.iter().map(|p| p.len()).sum();
    if !compress {
        for p in pieces {
            out.write_all(p)?;
        }
        return Ok(SaveStats { size, written: size, ..Default::default() });
    }
    let frames = compress_frames(pieces)?;
    let mut written = 0;
    for f in &frames {
        out.write_all(f)?;
        written += f.len();
    }
    // `write_seekable_frames`.
    let n = frames.len() as u32;
    let mut table = Vec::with_capacity(frames.len() * 8 + 17);
    table.extend_from_slice(&0x184D_2A5E_u32.to_le_bytes());
    table.extend_from_slice(&(n * 8 + 9).to_le_bytes());
    for (f, p) in frames.iter().zip(pieces) {
        table.extend_from_slice(&(f.len() as u32).to_le_bytes());
        table.extend_from_slice(&(p.len() as u32).to_le_bytes());
    }
    table.extend_from_slice(&n.to_le_bytes());
    table.push(0);
    table.extend_from_slice(&0x8F92_EAB1_u32.to_le_bytes());
    out.write_all(&table)?;
    written += table.len();
    Ok(SaveStats { size, written, frames: frames.len(), ..Default::default() })
}

/// Saves the pieces to `path` as the original does: into `path@` first, then renamed over
/// `path`, so a failed save never leaves a broken file in its place. Unlike the original it waits
/// for the disk before the rename, so a power cut right after cannot leave an empty file either.
pub fn save(pieces: &[Cow<'_, [u8]>], path: &Path, compress: bool) -> Result<SaveStats, BlendError> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push("@");
    let tmp = PathBuf::from(tmp);
    let stats = {
        let mut f = std::io::BufWriter::with_capacity(1 << 20, std::fs::File::create(&tmp)?);
        let mut stats = encode(pieces, compress, &mut f)?;
        f.flush()?;
        let f = f.into_inner().map_err(|e| BlendError::Io(e.into_error()))?;
        let t = std::time::Instant::now();
        f.sync_all()?;
        stats.sync = t.elapsed();
        stats
    };
    std::fs::rename(&tmp, path)?;
    Ok(stats)
}

/// The blocks of an open file, as they are, in their order, with `replace(index)` giving new
/// contents for some of them.
#[must_use]
pub fn file_blocks<'a>(file: &'a BlendFile, replace: &dyn Fn(u32) -> Option<Vec<u8>>) -> Vec<BlockOut<'a>> {
    file.blocks()
        .iter()
        .enumerate()
        .filter_map(|(i, b)| {
            let r = file.block(i as u32)?;
            let data = match replace(i as u32) {
                Some(v) => Cow::Owned(v),
                None => Cow::Borrowed(r.data()),
            };
            Some(BlockOut { code: b.code, sdna_index: b.sdna_index, old: b.old, nr: b.nr, data })
        })
        .collect()
}

/// Writes blocks in the original's order with its flushes: after `GLOB`
/// (`write_global`), and before the user preferences or the SDNA (`write_file_handle`), so the
/// pieces, and the compressed frames, fall where the original's do.
#[must_use]
pub fn write_blocks<'a>(header: &Header, blocks: Vec<BlockOut<'a>>) -> Vec<Cow<'a, [u8]>> {
    let mut w = Writer::new(header);
    let mut flushed_tail = false;
    for b in blocks {
        if !flushed_tail && (&b.code == b"USER" || &b.code == b"DNA1") {
            w.flush();
            flushed_tail = true;
        }
        let glob = &b.code == b"GLOB";
        w.block(b);
        if glob {
            w.flush();
        }
    }
    w.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headers_of_both_forms() {
        let h = |pointer_size, version, format_version| Header { pointer_size, version, format_version, size: 0 };
        assert_eq!(header_bytes(&h(8, 503, 1)), b"BLENDER17-01v0503");
        assert_eq!(header_bytes(&h(8, 405, 0)), b"BLENDER-v405");
        assert_eq!(header_bytes(&h(4, 279, 0)), b"BLENDER_v279");
    }

    #[test]
    fn pieces_fall_where_the_original_cuts() {
        let h = Header { pointer_size: 8, version: 503, format_version: 1, size: 17 };
        let big = vec![7u8; CHUNK_SIZE * 2 + 10];
        let small = vec![1u8; 100];
        let sdna = makesdna::generate::make_struct_dna(
            &[("DNA_listBase.h".to_owned(), "struct ListBase { void *first, *last; };".to_owned())],
            "",
        )
        .unwrap()
        .sdna;
        let blocks = vec![
            BlockOut { code: *b"GLOB", sdna_index: 1, old: 1, nr: 1, data: Cow::Borrowed(&small) },
            BlockOut { code: *b"DATA", sdna_index: 0, old: 2, nr: 1, data: Cow::Borrowed(&big) },
            BlockOut { code: *b"DNA1", sdna_index: 0, old: 3, nr: 1, data: Cow::Borrowed(&sdna) },
        ];
        let pieces = write_blocks(&h, blocks);
        let lens: Vec<usize> = pieces.iter().map(|p| p.len()).collect();
        // Header + GLOB (flushed after GLOB), then the big block's header alone (flushed before a
        // big write), its three pieces, then DNA1 + ENDB.
        assert_eq!(lens, vec![17 + 32 + 100, 32, CHUNK_SIZE, CHUNK_SIZE, 10, 32 + sdna.len() + 32]);
        assert!(matches!(pieces[2], Cow::Borrowed(_)), "big data is not copied");
        // Compressed and read back.
        let mut out = Vec::new();
        let stats = encode(&pieces, true, &mut out).unwrap();
        assert_eq!(stats.frames, 6);
        let f = BlendFile::from_bytes(out).unwrap();
        assert_eq!(f.blocks().len(), 3);
        assert_eq!(f.block(1).unwrap().data(), big.as_slice());
    }
}
