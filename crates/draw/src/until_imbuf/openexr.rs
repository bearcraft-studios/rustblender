// SPDX-FileCopyrightText: Contributors to the OpenEXR Project
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: BSD-3-Clause
//
// Ported from OpenEXR 3.4's src/lib/OpenEXRCore (internal_dwa*.h, internal_huf.c, internal_rle.c,
// internal_zip.c; https://github.com/AcademySoftwareFoundation/openexr): reading single-part
// scanline files, uncompressed or with ZIP, ZIPS, DWAA or DWAB compression. The original reads its
// EXR files with that library; its matcaps are DWAA and DWAB.

use super::half::{float_to_half, half_to_float};
use std::io::Read;

const PIXEL_UINT: u32 = 0;
const PIXEL_HALF: u32 = 1;
const PIXEL_FLOAT: u32 = 2;

/// A channel with its full name ("diffuse.R") and its values, top row first.
#[derive(Debug, Clone, PartialEq)]
pub struct Channel {
    pub name: String,
    pub values: Vec<f32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExrImage {
    pub width: usize,
    pub height: usize,
    pub channels: Vec<Channel>,
}

impl ExrImage {
    /// The R, G, B and A channels of a layer ("" for none) as RGBA pixels, bottom row first as the
    /// original keeps images. Missing alpha is 1. `None` without all three colours.
    #[must_use]
    pub fn layer_rgba(&self, layer: &str) -> Option<Vec<[f32; 4]>> {
        let find = |c: &str| {
            let name = if layer.is_empty() { c.to_owned() } else { format!("{layer}.{c}") };
            self.channels.iter().find(|ch| ch.name == name).map(|ch| &ch.values[..])
        };
        let (r, g, b, a) = (find("R")?, find("G")?, find("B")?, find("A"));
        let mut out = Vec::with_capacity(self.width * self.height);
        for y in (0..self.height).rev() {
            for i in y * self.width..(y + 1) * self.width {
                let alpha = a.map_or(1.0, |a| a.get(i).copied().unwrap_or(1.0));
                out.push([*r.get(i)?, *g.get(i)?, *b.get(i)?, alpha]);
            }
        }
        Some(out)
    }
}

type Res<T> = Result<T, String>;

fn bad(what: &str) -> String {
    format!("EXR: {what}")
}

/// Reads little-endian values off the front of a slice.
struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Res<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n).ok_or_else(|| bad("file ends early"))?;
        self.0 = b;
        Ok(a)
    }

    fn u32(&mut self) -> Res<u32> {
        self.take(4)?.first_chunk().map(|b| u32::from_le_bytes(*b)).ok_or_else(|| bad("file ends early"))
    }

    fn u64(&mut self) -> Res<u64> {
        self.take(8)?.first_chunk().map(|b| u64::from_le_bytes(*b)).ok_or_else(|| bad("file ends early"))
    }

    fn string(&mut self) -> Res<String> {
        let end = self.0.iter().position(|b| *b == 0).ok_or_else(|| bad("name without an end"))?;
        let s = String::from_utf8_lossy(self.take(end)?).into_owned();
        self.take(1)?;
        Ok(s)
    }
}

struct ChannelInfo {
    name: String,
    kind: u32,
}

impl ChannelInfo {
    fn bytes(&self) -> usize {
        if self.kind == PIXEL_HALF { 2 } else { 4 }
    }
}

/// Decodes a file.
pub fn read(file: &[u8]) -> Res<ExrImage> {
    let mut r = Reader(file);
    if r.u32()? != 20_000_630 {
        return Err(bad("not an OpenEXR file"));
    }
    let version = r.u32()?;
    if version & 0xff != 2 || version & !0x4ff != 0 {
        return Err(bad("tiled, deep and multi-part files are not read yet"));
    }
    let mut channels: Vec<ChannelInfo> = Vec::new();
    let mut compression = 0;
    let mut window = [0i32; 4];
    loop {
        let name = r.string()?;
        if name.is_empty() {
            break;
        }
        let _kind = r.string()?;
        let size = r.u32()? as usize;
        let mut v = Reader(r.take(size)?);
        match name.as_str() {
            "compression" => compression = v.take(1)?.first().copied().unwrap_or(0),
            "dataWindow" => {
                for w in &mut window {
                    *w = v.u32()? as i32;
                }
            }
            "channels" => loop {
                let name = v.string()?;
                if name.is_empty() {
                    break;
                }
                let kind = v.u32()?;
                v.u32()?; // Linear flag and padding.
                if (v.u32()?, v.u32()?) != (1, 1) || kind > PIXEL_FLOAT {
                    return Err(bad("subsampled channels are not read"));
                }
                channels.push(ChannelInfo { name, kind });
            },
            _ => {}
        }
    }
    let [x0, y0, x1, y1] = window.map(i64::from);
    let (width, height) = (x1 - x0 + 1, y1 - y0 + 1);
    if width <= 0 || height <= 0 || width > 1 << 16 || height > 1 << 16 || channels.is_empty() {
        return Err(bad("bad size"));
    }
    let (width, height) = (width as usize, height as usize);
    let lines_per_chunk = match compression {
        0 | 2 => 1,
        3 => 16,
        8 => 32,
        9 => 256,
        c => return Err(bad(&format!("compression {c} is not read yet"))),
    };
    let row_bytes: usize = channels.iter().map(|c| c.bytes() * width).sum();
    let mut planes: Vec<Vec<f32>> = channels.iter().map(|_| vec![0.0; width * height]).collect();
    let chunks = height.div_ceil(lines_per_chunk);
    let offsets: Vec<u64> = (0..chunks).map(|_| r.u64()).collect::<Res<_>>()?;
    for at in offsets {
        let mut c = Reader(usize::try_from(at).ok().and_then(|a| file.get(a..)).ok_or_else(|| bad("bad offset"))?);
        let first = i64::from(c.u32()? as i32) - y0;
        let size = c.u32()? as usize;
        let data = c.take(size)?;
        let first = usize::try_from(first).map_err(|_| bad("bad line number"))?;
        let lines = height.checked_sub(first).ok_or_else(|| bad("bad line number"))?.min(lines_per_chunk);
        // A chunk that did not get smaller is stored as it is.
        let raw = if size == row_bytes * lines {
            data.to_vec()
        } else {
            match compression {
                2 | 3 => reconstruct(inflate(data, row_bytes * lines)?),
                _ => dwa_decompress(data, &channels, width, lines)?,
            }
        };
        let mut rows = Reader(&raw);
        for y in first..first + lines {
            for (ch, plane) in channels.iter().zip(&mut planes) {
                let src = rows.take(width * ch.bytes())?;
                let dst = plane.get_mut(y * width..(y + 1) * width).ok_or_else(|| bad("bad line number"))?;
                if ch.kind == PIXEL_HALF {
                    for (d, s) in dst.iter_mut().zip(src.as_chunks::<2>().0) {
                        *d = half_to_float(u16::from_le_bytes(*s));
                    }
                    continue;
                }
                for (d, s) in dst.iter_mut().zip(src.as_chunks::<4>().0) {
                    *d = if ch.kind == PIXEL_UINT { u32::from_le_bytes(*s) as f32 } else { f32::from_le_bytes(*s) };
                }
            }
        }
    }
    Ok(ExrImage {
        width,
        height,
        channels: channels.into_iter().zip(planes).map(|(c, values)| Channel { name: c.name, values }).collect(),
    })
}

fn inflate(data: &[u8], size: usize) -> Res<Vec<u8>> {
    let mut out = Vec::with_capacity(size);
    flate2::read::ZlibDecoder::new(data).take(size as u64).read_to_end(&mut out).map_err(|e| bad(&e.to_string()))?;
    if out.len() == size { Ok(out) } else { Err(bad("compressed data ends early")) }
}

/// `internal_zip_reconstruct_bytes`: undoes the differences, then joins the two halves.
fn reconstruct(mut data: Vec<u8>) -> Vec<u8> {
    let mut last: Option<u8> = None;
    for b in &mut data {
        if let Some(l) = last {
            *b = l.wrapping_add(*b).wrapping_sub(128);
        }
        last = Some(*b);
    }
    let (a, b) = data.split_at(data.len().div_ceil(2));
    let mut out = Vec::with_capacity(data.len());
    for (i, x) in a.iter().enumerate() {
        out.push(*x);
        out.extend(b.get(i));
    }
    out
}

/// `internal_rle_decompress`.
fn rle_decompress(src: &[u8], size: usize) -> Res<Vec<u8>> {
    let mut out = Vec::with_capacity(size);
    let mut r = Reader(src);
    while let Some((&n, rest)) = r.0.split_first() {
        r.0 = rest;
        let n = n as i8;
        if n < 0 {
            out.extend_from_slice(r.take(usize::from(n.unsigned_abs()))?);
        } else {
            let v = r.take(1)?.first().copied().unwrap_or(0);
            out.extend(std::iter::repeat_n(v, n as usize + 1));
        }
        if out.len() > size {
            return Err(bad("run-length data too long"));
        }
    }
    if out.len() == size { Ok(out) } else { Err(bad("run-length data too short")) }
}

const HUF_ENCSIZE: usize = (1 << 16) + 1;
const HUF_DECBITS: u32 = 14;

/// What the first 14 bits of a code lead to: a whole short code, or the long ones starting so.
#[derive(Clone, Default)]
struct HufDec {
    len: u32,
    lit: u32,
    long: Vec<u32>,
}

/// Bits from the most significant down.
struct Bits<'a> {
    data: &'a [u8],
    c: u64,
    lc: u32,
}

impl Bits<'_> {
    fn byte(&mut self) -> bool {
        let Some((b, rest)) = self.data.split_first() else { return false };
        self.c = (self.c << 8) | u64::from(*b);
        self.lc += 8;
        self.data = rest;
        true
    }

    fn get(&mut self, n: u32) -> Res<u64> {
        while self.lc < n {
            if !self.byte() {
                return Err(bad("Huffman table ends early"));
            }
        }
        self.lc -= n;
        Ok((self.c >> self.lc) & ((1 << n) - 1))
    }
}

/// The code lengths, with their runs of zeros (`hufUnpackEncTable`), and what follows them.
fn huf_lengths(data: &[u8], low: usize, high: usize) -> Res<(Vec<u64>, &[u8])> {
    let mut lengths = vec![0u64; HUF_ENCSIZE];
    let mut b = Bits { data, c: 0, lc: 0 };
    let mut im = low;
    while im <= high {
        let l = b.get(6)?;
        let zeros = match l {
            63 => b.get(8)? as usize + 6,
            59.. => l as usize - 59 + 2,
            _ => 0,
        };
        if zeros > 0 {
            im += zeros;
            if im > high + 1 {
                return Err(bad("bad Huffman table"));
            }
        } else {
            if let Some(v) = lengths.get_mut(im) {
                *v = l;
            }
            im += 1;
        }
    }
    let used = data.len() - b.data.len();
    Ok((lengths, data.get(used..).unwrap_or(&[])))
}

/// `internal_huf_decompress`.
fn huf_decompress(data: &[u8], count: usize) -> Res<Vec<u16>> {
    if data.len() < 20 {
        return if count == 0 { Ok(Vec::new()) } else { Err(bad("no Huffman data")) };
    }
    let mut r = Reader(data);
    let (low, high) = (r.u32()? as usize, r.u32()? as usize);
    r.u32()?;
    let bits = r.u32()? as usize;
    r.u32()?;
    if low >= HUF_ENCSIZE || high >= HUF_ENCSIZE {
        return Err(bad("bad Huffman table"));
    }
    let (lengths, payload) = huf_lengths(r.0, low, high)?;
    // `hufCanonicalCodeTable`: the first code of each length.
    let mut n = [0u64; 59];
    for l in &lengths {
        if let Some(x) = n.get_mut(*l as usize) {
            *x += 1;
        }
    }
    let mut c = 0;
    for x in n.iter_mut().skip(1).rev() {
        let next = (c + *x) >> 1;
        *x = c;
        c = next;
    }
    // `hufBuildDecTable`.
    let mut codes = vec![0u64; HUF_ENCSIZE];
    let mut table = vec![HufDec::default(); 1 << HUF_DECBITS];
    for (i, (l, code)) in lengths.iter().zip(&mut codes).enumerate() {
        if *l == 0 {
            continue;
        }
        let next = n.get_mut(*l as usize).ok_or_else(|| bad("bad Huffman code"))?;
        *code = *next;
        *next += 1;
        let len = *l as u32;
        if *code >> len != 0 {
            return Err(bad("bad Huffman code"));
        }
        if len > HUF_DECBITS {
            let at = (*code >> (len - HUF_DECBITS)) as usize;
            table.get_mut(at).ok_or_else(|| bad("bad Huffman code"))?.long.push(i as u32);
        } else {
            let at = (*code << (HUF_DECBITS - len)) as usize;
            let range = at..at + (1 << (HUF_DECBITS - len));
            for e in table.get_mut(range).ok_or_else(|| bad("bad Huffman code"))? {
                e.len = len;
                e.lit = i as u32;
            }
        }
    }
    huf_decode(&lengths, &codes, &table, payload, bits, high as u32, count)
}

/// `hufDecode`; `rlc` is the code that repeats the last value.
fn huf_decode(
    lengths: &[u64],
    codes: &[u64],
    table: &[HufDec],
    data: &[u8],
    bits: usize,
    rlc: u32,
    count: usize,
) -> Res<Vec<u16>> {
    let data = data.get(..bits.div_ceil(8)).ok_or_else(|| bad("Huffman data ends early"))?;
    let mut b = Bits { data, c: 0, lc: 0 };
    let mut out: Vec<u16> = Vec::with_capacity(count);
    let mut emit = |lit: u32, b: &mut Bits<'_>| -> Res<()> {
        if lit == rlc {
            if b.lc < 8 && !b.byte() {
                return Err(bad("Huffman data ends early"));
            }
            b.lc -= 8;
            let n = usize::from((b.c >> b.lc) as u8);
            let last = *out.last().ok_or_else(|| bad("Huffman run without a value"))?;
            out.extend(std::iter::repeat_n(last, n));
        } else {
            out.push(lit as u16);
        }
        if out.len() > count { Err(bad("too much Huffman data")) } else { Ok(()) }
    };
    let mask = (1u64 << HUF_DECBITS) - 1;
    while b.byte() {
        while b.lc >= HUF_DECBITS {
            let e =
                table.get(((b.c >> (b.lc - HUF_DECBITS)) & mask) as usize).ok_or_else(|| bad("bad Huffman code"))?;
            if e.len > 0 {
                b.lc -= e.len;
                emit(e.lit, &mut b)?;
                continue;
            }
            let mut found = false;
            for &lit in &e.long {
                let i = lit as usize;
                let (Some(&len), Some(&code)) = (lengths.get(i), codes.get(i)) else { continue };
                let len = len as u32;
                while b.lc < len && b.byte() {}
                if b.lc >= len && (b.c >> (b.lc - len)) & ((1 << len) - 1) == code {
                    b.lc -= len;
                    emit(lit, &mut b)?;
                    found = true;
                    break;
                }
            }
            if !found {
                return Err(bad("bad Huffman code"));
            }
        }
    }
    let unused = (8 - bits % 8) as u32 % 8;
    b.c >>= unused;
    b.lc = b.lc.saturating_sub(unused);
    while b.lc > 0 {
        let e = table.get(((b.c << (HUF_DECBITS - b.lc)) & mask) as usize).ok_or_else(|| bad("bad Huffman code"))?;
        if e.len == 0 || e.len > b.lc {
            return Err(bad("bad Huffman code"));
        }
        b.lc -= e.len;
        emit(e.lit, &mut b)?;
    }
    if out.len() == count { Ok(out) } else { Err(bad("too little Huffman data")) }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scheme {
    Unknown,
    LossyDct,
    Rle,
}

/// How the channels with a name are compressed, and which part of a colour they are.
struct Rule {
    suffix: String,
    scheme: Scheme,
    kind: u32,
    csc: Option<usize>,
    ignore_case: bool,
}

/// `DwaCompressor_readChannelRules`.
fn read_rules(r: &mut Reader<'_>) -> Res<Vec<Rule>> {
    let size = r.take(2)?.first_chunk().map_or(0, |b| usize::from(u16::from_le_bytes(*b)));
    let mut d = Reader(r.take(size.checked_sub(2).ok_or_else(|| bad("bad DWA rules"))?)?);
    let mut rules = Vec::new();
    while !d.0.is_empty() {
        let suffix = d.string()?;
        let &[value, kind] = d.take(2)? else { return Err(bad("bad DWA rules")) };
        let scheme = match (value >> 2) & 3 {
            0 => Scheme::Unknown,
            1 => Scheme::LossyDct,
            2 => Scheme::Rle,
            _ => return Err(bad("bad DWA rules")),
        };
        let csc = (value >> 4).checked_sub(1).map(usize::from);
        rules.push(Rule { suffix, scheme, kind: u32::from(kind), csc, ignore_case: value & 1 != 0 });
    }
    Ok(rules)
}

/// The rules of files from before they were stored in the file (`sLegacyChannelRules`).
fn legacy_rules() -> Vec<Rule> {
    let mut rules = Vec::new();
    for (names, scheme, csc) in [
        (&["r", "red"][..], Scheme::LossyDct, Some(0)),
        (&["g", "grn", "green"], Scheme::LossyDct, Some(1)),
        (&["b", "blu", "blue"], Scheme::LossyDct, Some(2)),
        (&["y", "by", "ry"], Scheme::LossyDct, None),
        (&["a"], Scheme::Rle, None),
    ] {
        for suffix in names {
            for kind in [PIXEL_UINT, PIXEL_HALF, PIXEL_FLOAT] {
                if kind != PIXEL_UINT || scheme == Scheme::Rle {
                    rules.push(Rule { suffix: (*suffix).to_owned(), scheme, kind, csc, ignore_case: true });
                }
            }
        }
    }
    rules
}

/// Values of one channel of a chunk.
enum Plane {
    Half(Vec<u16>),
    Bytes(Vec<u8>),
}

/// `DwaCompressor_classifyChannels`: each channel's compression, and the channels of each colour.
fn classify(channels: &[ChannelInfo], rules: &[Rule]) -> (Vec<Scheme>, Vec<[usize; 3]>) {
    let mut schemes = vec![Scheme::Unknown; channels.len()];
    let mut sets: Vec<(&str, [Option<usize>; 3])> = Vec::new();
    for ((i, ch), scheme) in channels.iter().enumerate().zip(&mut schemes) {
        let (prefix, suffix) = ch.name.split_at(ch.name.rfind('.').map_or(0, |p| p + 1));
        let set = sets.iter().position(|(p, _)| *p == prefix).unwrap_or_else(|| {
            sets.push((prefix, [None; 3]));
            sets.len() - 1
        });
        for rule in rules {
            let same = if rule.ignore_case { rule.suffix.eq_ignore_ascii_case(suffix) } else { rule.suffix == suffix };
            if same && rule.kind == ch.kind {
                *scheme = rule.scheme;
                if let Some(slot) = rule.csc.and_then(|c| sets.get_mut(set).and_then(|s| s.1.get_mut(c))) {
                    *slot = Some(i);
                }
            }
        }
    }
    let whole = sets.iter().filter_map(|(_, s)| match s {
        [Some(r), Some(g), Some(b)] => Some([*r, *g, *b]),
        _ => None,
    });
    (schemes, whole.collect())
}

/// `DwaCompressor_uncompress`: the chunk as uncompressed lines.
fn dwa_decompress(data: &[u8], channels: &[ChannelInfo], width: usize, height: usize) -> Res<Vec<u8>> {
    let mut r = Reader(data);
    let mut sizes = [0usize; 11];
    for s in &mut sizes {
        *s = usize::try_from(r.u64()?).map_err(|_| bad("bad DWA sizes"))?;
    }
    let [
        version,
        unknown_size,
        unknown_comp,
        ac_comp,
        dc_comp,
        rle_comp,
        rle_size,
        rle_raw,
        ac_count,
        dc_count,
        ac_kind,
    ] = sizes;
    let limit = channels.len() * (width + 8) * (height + 8) * 4;
    if [unknown_size, rle_size / 2, rle_raw, ac_count, dc_count].iter().any(|s| *s > limit) {
        return Err(bad("bad DWA sizes"));
    }
    let rules = match version {
        0 | 1 => legacy_rules(),
        2 => read_rules(&mut r)?,
        _ => return Err(bad("unknown DWA version")),
    };
    let (unknown, ac, dc, rle) = (r.take(unknown_comp)?, r.take(ac_comp)?, r.take(dc_comp)?, r.take(rle_comp)?);
    let words = |b: Vec<u8>| b.as_chunks::<2>().0.iter().map(|w| u16::from_le_bytes(*w)).collect::<Vec<u16>>();
    let unknown = if unknown.is_empty() { Vec::new() } else { inflate(unknown, unknown_size)? };
    let ac = match ac_kind {
        _ if ac.is_empty() => Vec::new(),
        0 => huf_decompress(ac, ac_count)?,
        1 => words(inflate(ac, ac_count * 2)?),
        _ => return Err(bad("unknown DWA AC compression")),
    };
    let dc = if dc.is_empty() { Vec::new() } else { words(reconstruct(inflate(dc, dc_count * 2)?)) };
    let rle = if rle_raw == 0 { Vec::new() } else { rle_decompress(&inflate(rle, rle_size)?, rle_raw)? };

    let (schemes, colors) = classify(channels, &rules);
    let mut planes: Vec<Option<Plane>> = channels.iter().map(|_| None).collect();
    let (mut ac_left, mut dc_left) = (&ac[..], &dc[..]);
    for set in colors {
        let decoded = lossy_dct_decode::<3>(&mut ac_left, &mut dc_left, width, height)?;
        for (i, plane) in set.into_iter().zip(decoded) {
            if let Some(p) = planes.get_mut(i) {
                *p = Some(Plane::Half(plane));
            }
        }
    }
    let (mut unknown_left, mut rle_left) = (Reader(&unknown), Reader(&rle));
    let pixels = width * height;
    for ((ch, scheme), plane) in channels.iter().zip(&schemes).zip(&mut planes) {
        if plane.is_some() {
            continue;
        }
        *plane = Some(match scheme {
            Scheme::LossyDct => {
                let [p] = lossy_dct_decode::<1>(&mut ac_left, &mut dc_left, width, height)?;
                Plane::Half(p)
            }
            Scheme::Unknown => Plane::Bytes(unknown_left.take(pixels * ch.bytes())?.to_vec()),
            Scheme::Rle => {
                // Each byte of the values on its own.
                let parts: Vec<&[u8]> = (0..ch.bytes()).map(|_| rle_left.take(pixels)).collect::<Res<_>>()?;
                Plane::Bytes((0..pixels).flat_map(|i| parts.iter().filter_map(move |p| p.get(i).copied())).collect())
            }
        });
    }
    let mut out = Vec::with_capacity(channels.iter().map(|c| c.bytes() * pixels).sum());
    for y in 0..height {
        for (ch, plane) in channels.iter().zip(&planes) {
            match plane {
                Some(Plane::Half(v)) => {
                    for h in v.get(y * width..(y + 1) * width).unwrap_or(&[]) {
                        if ch.kind == PIXEL_FLOAT {
                            out.extend_from_slice(&half_to_float(*h).to_le_bytes());
                        } else {
                            out.extend_from_slice(&h.to_le_bytes());
                        }
                    }
                }
                Some(Plane::Bytes(b)) => {
                    let row = width * ch.bytes();
                    out.extend_from_slice(b.get(y * row..(y + 1) * row).unwrap_or(&[]));
                }
                None => return Err(bad("a channel was not decoded")),
            }
        }
    }
    Ok(out)
}

/// Where each coefficient of a block sits in the zig-zag order.
const ZIG_ZAG: [u8; 64] = [
    0, 1, 5, 6, 14, 15, 27, 28, 2, 4, 7, 13, 16, 26, 29, 42, 3, 8, 12, 17, 25, 30, 41, 43, 9, 11, 18, 24, 31, 40, 44,
    53, 10, 19, 23, 32, 39, 45, 52, 54, 20, 22, 33, 38, 46, 51, 55, 60, 21, 34, 37, 47, 50, 56, 59, 61, 35, 36, 48, 49,
    57, 58, 62, 63,
];

/// `dwa_convertToLinear`: values are stored with a power curve below 1 and a logarithm above.
fn to_linear(h: u16) -> u16 {
    if h == 0 || h & 0x7c00 == 0x7c00 {
        return 0;
    }
    let f = half_to_float(h);
    let (px, py) = if f.abs() <= 1.0 { (f.abs(), 2.2f32) } else { (9.025_013_f32, f.abs() - 1.0) };
    float_to_half(px.powf(py).copysign(f))
}

fn linear_table() -> &'static [u16] {
    static TABLE: std::sync::OnceLock<Vec<u16>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| (0..=u16::MAX).map(to_linear).collect())
}

/// `dctInverse8x8_scalar` in one dimension.
fn idct_1d(v: [f32; 8]) -> [f32; 8] {
    // The original's shortened pi: its cosines are what files were written for.
    #[allow(clippy::approx_constant)]
    const PI: f32 = 3.14159;
    let cos = |x: f32| 0.5 * x.cos();
    let (a, b, c) = (cos(PI / 4.0), cos(PI / 16.0), cos(PI / 8.0));
    let (d, e) = (cos(3.0 * PI / 16.0), cos(5.0 * PI / 16.0));
    let (f, g) = (cos(3.0 * PI / 8.0), cos(7.0 * PI / 16.0));
    let alpha = [c * v[2], f * v[2], c * v[6], f * v[6]];
    let beta = [
        b * v[1] + d * v[3] + e * v[5] + g * v[7],
        d * v[1] - g * v[3] - b * v[5] - e * v[7],
        e * v[1] - b * v[3] + g * v[5] + d * v[7],
        g * v[1] - e * v[3] + d * v[5] - b * v[7],
    ];
    let theta = [a * (v[0] + v[4]), alpha[0] + alpha[3], alpha[1] - alpha[2], a * (v[0] - v[4])];
    let gamma = [theta[0] + theta[1], theta[3] + theta[2], theta[3] - theta[2], theta[0] - theta[1]];
    [
        gamma[0] + beta[0],
        gamma[1] + beta[1],
        gamma[2] + beta[2],
        gamma[3] + beta[3],
        gamma[3] - beta[3],
        gamma[2] - beta[2],
        gamma[1] - beta[1],
        gamma[0] - beta[0],
    ]
}

fn transposed(m: &[[f32; 8]; 8]) -> [[f32; 8]; 8] {
    std::array::from_fn(|y| std::array::from_fn(|x| m.get(x).and_then(|r| r.get(y)).copied().unwrap_or(0.0)))
}

fn idct_8x8(block: &[[f32; 8]; 8]) -> [[f32; 8]; 8] {
    transposed(&transposed(&block.map(idct_1d)).map(idct_1d))
}

/// `LossyDctDecoder_unRleAc`: a block's coefficients in zig-zag order, and whether there are any
/// besides the first. 0xffNN skips NN of them, 0xff00 the rest.
fn read_block(first: u16, ac: &mut &[u16]) -> Res<([u16; 64], bool)> {
    let mut zig = [0u16; 64];
    let [dc, ..] = &mut zig;
    *dc = first;
    let (mut at, mut any) = (1usize, false);
    while at < 64 {
        let (&v, rest) = ac.split_first().ok_or_else(|| bad("DWA AC data ends early"))?;
        *ac = rest;
        if v & 0xff00 == 0xff00 {
            at += if v & 0xff == 0 { 64 } else { usize::from(v & 0xff) };
        } else {
            any = true;
            if let Some(z) = zig.get_mut(at) {
                *z = v;
            }
            at += 1;
        }
    }
    Ok((zig, any))
}

/// `LossyDctDecoder_execute`: `N` channels in 8x8 blocks, three of them being one colour stored as
/// luma and two differences.
fn lossy_dct_decode<const N: usize>(
    ac: &mut &[u16],
    dc: &mut &[u16],
    width: usize,
    height: usize,
) -> Res<[Vec<u16>; N]> {
    let (blocks_x, blocks_y) = (width.div_ceil(8), height.div_ceil(8));
    let blocks = blocks_x * blocks_y;
    let (mine, rest) = dc.split_at_checked(N * blocks).ok_or_else(|| bad("DWA DC data ends early"))?;
    *dc = rest;
    let table = linear_table();
    let mut out: [Vec<u16>; N] = std::array::from_fn(|_| vec![0u16; width * height]);
    for by in 0..blocks_y {
        for bx in 0..blocks_x {
            let mut data = [[[0.0f32; 8]; 8]; N];
            for (comp, block) in data.iter_mut().enumerate() {
                let first = mine.get(comp * blocks + by * blocks_x + bx).copied().unwrap_or(0);
                let (zig, any) = read_block(first, ac)?;
                if any {
                    for (d, z) in block.iter_mut().flatten().zip(ZIG_ZAG) {
                        *d = half_to_float(zig.get(usize::from(z)).copied().unwrap_or(0));
                    }
                    *block = idct_8x8(block);
                } else {
                    *block = [[half_to_float(first) * 3.535_536e-1 * 3.535_536e-1; 8]; 8];
                }
            }
            if let [y, cb, cr] = &mut data[..] {
                // `csc709Inverse`.
                for ((y, cb), cr) in y.iter_mut().flatten().zip(cb.iter_mut().flatten()).zip(cr.iter_mut().flatten()) {
                    let src = [*y, *cb, *cr];
                    *y = src[0] + 1.5747 * src[2];
                    *cb = src[0] - 0.1873 * src[1] - 0.4682 * src[2];
                    *cr = src[0] + 1.8556 * src[1];
                }
            }
            for (block, plane) in data.iter().zip(&mut out) {
                for (line, row) in (by * 8..height).zip(block) {
                    let start = line * width + bx * 8;
                    let end = (start + 8).min((line + 1) * width);
                    for (d, v) in plane.get_mut(start..end).unwrap_or(&mut []).iter_mut().zip(row) {
                        *d = table.get(usize::from(float_to_half(*v))).copied().unwrap_or(0);
                    }
                }
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_dct_of_a_constant_block() {
        let mut b = [[0.0f32; 8]; 8];
        b[0][0] = 8.0;
        for v in idct_8x8(&b).iter().flatten() {
            assert!((v - 1.0).abs() < 1e-5, "{v}");
        }
    }

    #[test]
    fn run_lengths() {
        // Three times 7, then two bytes as they are.
        assert_eq!(rle_decompress(&[2, 7, 0xfe, 1, 2], 5).unwrap(), vec![7, 7, 7, 1, 2]);
        assert!(rle_decompress(&[2, 7], 5).is_err());
    }

    #[test]
    fn damaged_files_are_errors() {
        assert!(read(&[]).is_err());
        assert!(read(&20_000_630u32.to_le_bytes()).is_err());
        let file = include_bytes!("../../../../assets/datafiles/studiolights/matcap/basic_dark.exr");
        for end in [100, 700, 5000, file.len() - 1] {
            assert!(read(&file[..end]).is_err(), "cut at {end}");
        }
    }
}
