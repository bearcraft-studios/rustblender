// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Text and icons against Blender's own: `tools/dump_text.py` has Blender 5.3.1 measure and draw
//! strings in many scripts, sizes and weights and every icon; here the same comes from our side,
//! and every number and every pixel is compared.
//!
//! `BC_TEXT=file.jsonl` compares another dump (with `--pixels` in it, the differences of pixels are
//! counted one by one), and `BC_TEXT_REPORT=1` prints what differs.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use blenfont::text::{Run, Wrap};
use blenfont::{Fonts, Icon, Style, flag};
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

fn lines() -> Vec<Value> {
    let text = match std::env::var("BC_TEXT") {
        Ok(path) => std::fs::read_to_string(path).unwrap(),
        Err(_) => {
            let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/text.jsonl.gz");
            let mut text = String::new();
            flate2::read::GzDecoder::new(std::fs::File::open(path).unwrap()).read_to_string(&mut text).unwrap();
            text
        }
    };
    text.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn int(v: &Value) -> i32 {
    v.as_f64().unwrap() as i32
}

/// The coverage of a run as Blender's `BLF_draw_buffer` puts it into a picture, rows from below.
fn draw(fonts: &Fonts, run: &Run, w: i32, h: i32, dx: i32, dy: i32) -> Vec<u8> {
    let mut out = vec![0u8; (w * h) as usize];
    for p in &run.glyphs {
        let g = fonts.glyph_by_id(p.glyph).unwrap();
        let (left, top) = (p.x + dx + g.pos[0], p.y + dy + g.pos[1]);
        for y in 0..g.size[1] {
            for x in 0..g.size[0] {
                let v = g.bitmap[(y * g.size[0] + x) as usize * g.channels as usize];
                let (px, py) = (left + x, top - 1 - y);
                if v != 0 && (0..w).contains(&px) && (0..h).contains(&py) {
                    out[(py * w + px) as usize] = v;
                }
            }
        }
    }
    out
}

fn crc(data: &[u8]) -> u64 {
    let mut c = flate2::Crc::new();
    c.update(data);
    u64::from(c.sum())
}

fn base64(s: &str) -> Vec<u8> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        _ => 63,
    };
    let mut out = Vec::new();
    for chunk in s.trim_end_matches('=').as_bytes().chunks(4) {
        let v = chunk.iter().fold(0u32, |a, c| a << 6 | u32::from(value(*c))) << (6 * (4 - chunk.len()));
        out.extend(v.to_be_bytes()[1..].iter().take(chunk.len() - 1));
    }
    out
}

/// How many pixels differ and by how much at most, if the dump has the pixels.
fn pixel_difference(row: &Value, at: usize, ours: &[u8]) -> Option<(usize, u8)> {
    let mut theirs = Vec::new();
    flate2::read::ZlibDecoder::new(base64(row[at].as_str()?).as_slice()).read_to_end(&mut theirs).unwrap();
    if theirs.len() != ours.len() {
        return Some((usize::MAX, 255));
    }
    let d = theirs.iter().zip(ours).map(|(a, b)| a.abs_diff(*b));
    Some((d.clone().filter(|d| *d > 0).count(), d.max().unwrap_or(0)))
}

/// Prints a text's pixels, ours and theirs (`BC_TEXT_SHOW=texts`).
fn show(state: &str, text: &str, w: usize, ours: &[u8], row: &Value) {
    let mut theirs = Vec::new();
    let packed = base64(row[8].as_str().unwrap_or_default());
    flate2::read::ZlibDecoder::new(packed.as_slice()).read_to_end(&mut theirs).unwrap();
    println!("{state} {text}: ours, theirs {:?}", &row.as_array().unwrap()[1..7]);
    for (a, b) in ours.chunks(w).zip(theirs.chunks(w)).rev() {
        let line = |p: &[u8]| p.iter().map(|v| format!("{v:4}")).collect::<String>();
        println!("{} |{}", line(a), line(b));
    }
}

/// Full hinting runs the fonts' own programs; nobody has it on unless he asks, and it isn't ported.
const FULL_HINTING: &str = "\"ui\" 11 w0 f40400";
const FULL_HINTING_DIFFERS: [(&str, usize); 5] =
    [("bounds", 398), ("cuts", 5), ("facts", 0), ("pixels", 399), ("wraps", 12)];

/// How many texts of each other state have pixels that differ, every size and place being the same.
/// - 16.5 and 22: the design size of the variable font has 14 bits here and 16 in FreeType, so a
///   stroke may be fitted to the next row of pixels.
/// - `w300`, `w900`, `f40800` (bold) and `f41000` (slanted): outlines of fonts without such a style
///   are made bolder and slanted with other rounding.
/// - the rest: marks above and below letters, and a few letters, by one to four levels of 255.
const PIXELS_DIFFER: [(&str, usize); 23] = [
    ("\"mono\" 10 w0 f40000", 4),
    ("\"mono\" 11 w0 f40000", 5),
    ("\"mono\" 11 w0 f40800", 22),
    ("\"mono\" 11 w0 f41000", 63),
    ("\"mono\" 12 w0 f40000", 1),
    ("\"mono\" 22 w0 f40000", 2),
    ("\"ui\" 10 w0 f40000", 1),
    ("\"ui\" 11 w0 f0", 2),
    ("\"ui\" 11 w0 f40000", 2),
    ("\"ui\" 11 w0 f40100", 18),
    ("\"ui\" 11 w0 f41000", 42),
    ("\"ui\" 11 w100 f40000", 2),
    ("\"ui\" 11 w300 f40000", 8),
    ("\"ui\" 11 w900 f40000", 1),
    ("\"ui\" 14 w0 f40000", 1),
    ("\"ui\" 16.5 w0 f40000", 20),
    ("\"ui\" 22 w0 f40000", 2),
    ("\"ui\" 22 w0 f40100", 2),
    ("\"ui\" 22 w0 f40800", 27),
    ("\"ui\" 27.5 w0 f40000", 1),
    ("\"ui\" 33 w0 f40000", 2),
    ("\"ui\" 44 w0 f40000", 1),
    ("\"ui\" 5 w0 f40000", 2),
];

/// Icons with arcs of ellipses, each with one part of one pixel one level off: the original's
/// `sinf` and `cosf` are the C library's.
const ICONS_DIFFER: usize = 14;

#[derive(Default)]
struct Count {
    checks: usize,
    differing: usize,
    first: Vec<String>,
    /// How many differ in each state, by what stands before the colon.
    by_state: BTreeMap<String, usize>,
}

impl Count {
    fn check(&mut self, same: bool, what: impl FnOnce() -> String) {
        self.checks += 1;
        if !same {
            self.differing += 1;
            let what = what();
            let state = self.by_state.entry(what.split(": ").next().unwrap_or_default().to_owned()).or_default();
            *state += 1;
            if *state <= 8 && self.first.len() < 200 {
                self.first.push(what);
            }
        }
    }
}

fn report(counts: &BTreeMap<String, Count>) {
    if std::env::var_os("BC_TEXT_REPORT").is_none() {
        return;
    }
    for (name, c) in counts {
        println!("{name}: {} of {} differ", c.differing, c.checks);
        c.first.iter().for_each(|f| println!("    {f}"));
        if c.by_state.len() < 40 {
            println!("    {:?}", c.by_state);
        }
    }
}

fn style_of(fonts: &Fonts, entry: &Value) -> Style {
    let font = if entry["font"] == "ui" { Fonts::UI } else { Fonts::MONO };
    let mut style = fonts.style(font, entry["size"].as_f64().unwrap() as f32);
    let flags = entry["flags"].as_u64().unwrap() as u32;
    style.flags = style.flags & !flag::SUBPIXEL_AA | flags;
    if int(&entry["weight"]) != 0 {
        style.weight = int(&entry["weight"]);
    }
    style
}

#[test]
fn text_is_blenders() {
    let fonts = Fonts::bundled();
    let mut counts: BTreeMap<String, Count> = BTreeMap::new();
    for entry in lines().iter().filter(|l| l.get("rows").is_some() && l.get("font").is_some()) {
        let style = style_of(&fonts, entry);
        let state =
            format!("{} {} w{} f{:x}", entry["font"], entry["size"], entry["weight"], entry["flags"].as_u64().unwrap());
        let mut check = |kind: &str, same: bool, what: String| {
            counts.entry(kind.to_owned()).or_default().check(same, || format!("{state}: {what}"));
        };
        let facts = [
            fonts.height_max(&style),
            fonts.width_max(&style),
            fonts.ascender(&style),
            fonts.descender(&style),
            fonts.fixed_width(&style),
        ];
        let theirs: Vec<i32> = entry["facts"].as_array().unwrap().iter().map(int).collect();
        check("facts", facts.as_slice() == theirs, format!("{facts:?} for {theirs:?}"));
        for row in entry["rows"].as_array().unwrap() {
            let text = row[0].as_str().unwrap();
            let (b, info) = fonts.bounds(&style, text);
            let ours = [b.width(), info.width, b.xmin, b.xmax, b.ymin, b.ymax];
            let theirs: Vec<i32> = (1..7).map(|i| int(&row[i])).collect();
            check("bounds", ours.as_slice() == theirs, format!("{text:?} {ours:?} for {theirs:?}"));
            let pixels = draw(&fonts, &fonts.run(&style, text), b.width() + 4, b.height() + 4, 2 - b.xmin, 2 - b.ymin);
            let same = row[7].as_u64() == Some(crc(&pixels));
            if std::env::var("BC_TEXT_SHOW").is_ok_and(|t| !text.is_empty() && t.contains(text)) && !same {
                show(&state, text, b.width() as usize + 4, &pixels, row);
            }
            check("pixels", same, format!("{text:?} {:?}", pixel_difference(row, 8, &pixels)));
        }
        let long = entry["long"].as_str().unwrap();
        for w in entry["wraps"].as_array().unwrap() {
            let mode =
                [Wrap::Minimal, Wrap::Typographical, Wrap::Path, Wrap::Minimal, Wrap::HardLimit][int(&w[1]) as usize];
            let (b, info) = fonts.bounds_wrapped(&style, long, int(&w[0]), mode);
            let ours = [info.lines, info.width, b.xmin, b.xmax, b.ymin, b.ymax];
            let theirs: Vec<i32> = (2..8).map(|i| int(&w[i])).collect();
            check("wraps", ours.as_slice() == theirs, format!("{mode:?} {} {ours:?} for {theirs:?}", w[0]));
        }
        for c in entry["cuts"].as_array().unwrap() {
            let width = int(&c[0]);
            let (a, aw) = fonts.fit(&style, long, width);
            let (b, bw) = fonts.fit_end(&style, long, width);
            let at = fonts.offset_at(&style, long, width);
            let cursor = fonts.cursor_at(&style, long, (width as usize).min(long.len()), 1);
            let ours = [a as i32, aw, b as i32, bw, at as i32, cursor];
            let theirs: Vec<i32> = (1..7).map(|i| int(&c[i])).collect();
            check("cuts", ours.as_slice() == theirs, format!("{width} {ours:?} for {theirs:?}"));
        }
    }
    report(&counts);
    let full = |c: &Count| c.by_state.get(FULL_HINTING).copied().unwrap_or(0);
    let differing: Vec<_> = counts.iter().map(|(k, c)| (k.as_str(), full(c))).collect();
    assert_eq!(differing, FULL_HINTING_DIFFERS);
    let differing: Vec<_> =
        counts.iter().filter(|c| c.0 != "pixels").map(|(k, c)| (k.as_str(), c.differing - full(c))).collect();
    assert_eq!(differing, [("bounds", 0), ("cuts", 0), ("facts", 0), ("wraps", 0)]);
    let pixels: Vec<_> = counts["pixels"].by_state.iter().map(|(k, n)| (k.as_str(), *n)).collect();
    let pixels: Vec<_> = pixels.into_iter().filter(|p| p.0 != FULL_HINTING).collect();
    assert_eq!(pixels, PIXELS_DIFFER);
}

#[test]
fn icons_are_blenders() {
    let fonts = Fonts::bundled();
    let mut counts: BTreeMap<String, Count> = BTreeMap::new();
    for entry in lines().iter().filter(|l| l.get("icons").is_some()) {
        let (size, color) = (entry["icons"].as_f64().unwrap() as f32, entry["color"].as_bool().unwrap());
        for row in entry["rows"].as_array().unwrap() {
            let name = row[0].as_str().unwrap().to_uppercase();
            // The logo is ours, not Blender's.
            if name == "BLENDER" || name == "BLENDER_LOGO_LARGE" {
                continue;
            }
            let icon = Icon::named(&name).unwrap_or_else(|| panic!("no icon {name}"));
            let g = fonts.icon(icon, size, color).unwrap();
            let pixels: Vec<u8> =
                if color { g.bitmap.clone() } else { g.bitmap.iter().flat_map(|p| [*p; 4]).collect() };
            let same = g.size == [int(&row[1]), int(&row[2])] && row[3].as_u64() == Some(crc(&pixels));
            let count = counts.entry(format!("{size} {color}")).or_default();
            count.check(same, || {
                format!("{name} {:?} for {} {}: {:?}", g.size, row[1], row[2], pixel_difference(row, 4, &pixels))
            });
        }
    }
    report(&counts);
    assert_eq!(counts.values().map(|c| c.differing).sum::<usize>(), ICONS_DIFFER);
}
