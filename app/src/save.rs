// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! `save IN OUT`: opens a .blend file and writes it again.
//!
//! - As it is (default): the same blocks, in the file's own form and version; compressed when
//!   the file was (`--compress` / `--plain` choose).
//! - `--upgrade`: every struct in the current DNA layout, the ported versioning steps applied, and
//!   the current SDNA and version numbers (`--no-versioning`: without the steps, to measure them).

use crate::Args;
use blenloader::bmain::Main;
use blenloader::writefile::{self, file_blocks, write_blocks};
use blenloader::{BlendFile, Compression, upgrade, versioning};
use std::path::Path;
use std::time::Instant;

/// What a save did and how long each part took.
pub struct Saved {
    pub open_ms: f64,
    pub gather_ms: f64,
    pub write_ms: f64,
    pub stats: writefile::SaveStats,
    /// The versioning steps an upgraded file needed and did not get, as they are not ported yet.
    pub missed: Vec<String>,
    pub note: String,
}

/// Opens `input` and writes `output`.
pub fn save_file(
    input: &Path,
    output: &Path,
    compress: Option<bool>,
    do_upgrade: bool,
    do_versioning: bool,
) -> Result<Saved, String> {
    let t0 = Instant::now();
    let file = BlendFile::open(input).map_err(|e| e.to_string())?;
    let open_ms = t0.elapsed().as_secs_f64() * 1e3;
    let compress = compress.unwrap_or(file.compression != Compression::None);
    let t1 = Instant::now();
    let mut missed = Vec::new();
    let (header, blocks, note) = if do_upgrade {
        let (blocks, s) = upgrade::upgraded_blocks(&file).map_err(|e| e.to_string())?;
        // The ported versioning steps, then written as a current file.
        let mut main = Main::new(file.header.version, file.subversion(), blocks).with_sdna(&file.sdna);
        // What reading an old file does before versioning, so the file reads as a current one.
        versioning::read_legacy_data(&mut main);
        if do_versioning {
            versioning::do_versions(&mut main);
            missed.extend(main.missed.iter().cloned());
        }
        let note = format!(
            "upgraded from {}.{}: {} blocks as they were, {} rebuilt, {} dropped, {} raw; {}",
            file.header.version,
            file.subversion(),
            s.equal,
            s.rebuilt,
            s.removed,
            s.raw,
            if do_versioning { "versioned" } else { "not versioned" }
        );
        (upgrade::current_header(), main.into_blocks(), note)
    } else {
        (file.header, file_blocks(&file, &|_| None), String::from("as it was"))
    };
    let pieces = write_blocks(&header, blocks);
    let gather_ms = t1.elapsed().as_secs_f64() * 1e3;
    let t2 = Instant::now();
    let stats = writefile::save(&pieces, output, compress).map_err(|e| e.to_string())?;
    let write_ms = t2.elapsed().as_secs_f64() * 1e3;
    Ok(Saved { open_ms, gather_ms, write_ms, stats, note, missed })
}

pub fn run(input: &Path, output: &Path, args: &Args) -> Result<(), String> {
    let compress = if args.flag("compress") {
        Some(true)
    } else if args.flag("plain") {
        Some(false)
    } else {
        None
    };
    let s = save_file(input, output, compress, args.flag("upgrade"), !args.flag("no-versioning"))?;
    if !s.missed.is_empty() {
        println!("Steps for older files that this one needed and that are not ported yet:");
        for m in &s.missed {
            println!("  {m}");
        }
        println!("These parts of the new file differ from what Blender would make of it. Keep the original.");
    }
    println!(
        "{} -> {}: {} ({} bytes{}, {} on disk); open {:.1} ms, blocks {:.1} ms, write {:.1} ms",
        input.display(),
        output.display(),
        s.note,
        s.stats.size,
        if s.stats.frames > 0 { format!(", {} zstd frames", s.stats.frames) } else { String::new() },
        s.stats.written,
        s.open_ms,
        s.gather_ms,
        s.write_ms
    );
    Ok(())
}
