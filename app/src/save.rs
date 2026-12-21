// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! `save IN OUT`: opens a .blend file and writes it again.
//!
//! - As it is (default): the same blocks, in the file's own form and version; compressed when
//!   the file was (`--compress` / `--plain` choose).
//! - `--upgrade`: every struct in the current DNA layout, the ported versioning steps applied, and
//!   the current SDNA and version numbers (`--no-versioning`: without the steps, to measure them).
//!   A file with data that Blender could crash on, as its step is not ported yet, is refused unless
//!   `--force` is given.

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

/// How a file is written again.
#[derive(Clone, Copy, Default)]
pub struct Options {
    /// Compressed or not; as the file was when not set.
    pub compress: Option<bool>,
    pub upgrade: bool,
    pub no_versioning: bool,
    /// Write an upgraded file that Blender could crash on too.
    pub force: bool,
}

/// Why an upgraded file is not written: it needs steps that are not ported and without which Blender
/// can crash on it.
fn refusal(input: &Path, main: &Main<'_>) -> Option<String> {
    let steps: Vec<&str> = main.dangerous.iter().map(String::as_str).collect();
    (!steps.is_empty()).then(|| {
        format!(
            "nothing written: {} needs steps that are not ported yet ({}), and Blender can crash on the upgraded file \
             without them. Save it without --upgrade, or add --force to write it all the same",
            input.display(),
            steps.join("; ")
        )
    })
}

/// Opens `input` and writes `output`.
pub fn save_file(input: &Path, output: &Path, how: Options) -> Result<Saved, String> {
    let t0 = Instant::now();
    let file = BlendFile::open(input).map_err(|e| e.to_string())?;
    let open_ms = t0.elapsed().as_secs_f64() * 1e3;
    let compress = how.compress.unwrap_or(file.compression != Compression::None);
    let t1 = Instant::now();
    let mut missed = Vec::new();
    let (header, blocks, note) = if how.upgrade {
        let (blocks, s) = upgrade::upgraded_blocks(&file).map_err(|e| e.to_string())?;
        // The ported versioning steps, then written as a current file.
        let mut main = Main::new(file.header.version, file.subversion(), blocks).with_sdna(&file.sdna);
        // What reading an old file does before versioning, so the file reads as a current one.
        versioning::read_legacy_data(&mut main);
        if !how.no_versioning {
            versioning::do_versions(&mut main);
            if !how.force
                && let Some(why) = refusal(input, &main)
            {
                return Err(why);
            }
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
            if how.no_versioning { "not versioned" } else { "versioned" }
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
    let how = Options {
        compress,
        upgrade: args.flag("upgrade"),
        no_versioning: args.flag("no-versioning"),
        force: args.flag("force"),
    };
    let s = save_file(input, output, how)?;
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

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// A step without which Blender can crash refuses the file, one that only loses something is told.
    #[test]
    fn a_dangerous_upgrade_is_refused() {
        let mut main = Main::new(293, 0, Vec::new());
        main.miss("a part that is only lost");
        assert_eq!(refusal(Path::new("a.blend"), &main), None);
        main.miss_dangerous("a step Blender needs");
        let why = refusal(Path::new("a.blend"), &main).unwrap();
        assert!(why.contains("nothing written") && why.contains("a step Blender needs"), "{why}");
        assert!(!why.contains("only lost"), "{why}");
    }

    /// Old grease pencil is written as the new kind; what isn't converted yet is named.
    #[test]
    fn old_grease_pencil_is_upgraded() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/data/versions");
        let out = std::env::temp_dir().join(format!("rustblender-save-{}.blend", std::process::id()));
        let upgrade = Options { upgrade: true, ..Options::default() };
        let file = data.join("v293_gpencil.blend");
        let missed = save_file(&file, &out, upgrade).unwrap().missed;
        // Layer tint and thickness and the thickness factor are modifiers now.
        assert!(!missed.iter().any(|m| m.contains("modifiers now") || m.contains("a modifier now")), "{missed:?}");
        assert!(save_file(&file, &out, Options::default()).unwrap().missed.is_empty());
        assert!(save_file(&data.join("v293_rig.blend"), &out, upgrade).is_ok());
        std::fs::remove_file(&out).unwrap();
    }
}
