// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the `main` of source/blender/makesdna/intern/makesdna.cc (v5.3.1).

//! `makesdna BLENDER_SOURCE OUT_DIR [TAG]`: reads the DNA headers of a Blender source tree (in
//! the order of `SRC_DNA_INC` in `source/blender/CMakeLists.txt`) and `dna_rename_defs.h`, and
//! writes `OUT_DIR/generated.rs` (the structs) and `OUT_DIR/sdna.bin` (the SDNA saved files
//! carry). `TAG` names the source version in the generated header (default `v5.3.1`).

use makesdna::generate::{dna_header_list, emit_rust, make_struct_dna};
use std::path::PathBuf;
use std::process::ExitCode;

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let (Some(src), Some(out)) = (args.next(), args.next()) else {
        return Err("usage: makesdna BLENDER_SOURCE OUT_DIR [TAG]".into());
    };
    let tag = args.next().unwrap_or_else(|| "v5.3.1".to_owned());
    let src = PathBuf::from(src);
    let out = PathBuf::from(out);
    let read = |p: PathBuf| std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()));
    let blender = src.join("source").join("blender");
    let headers = dna_header_list(&read(blender.join("CMakeLists.txt"))?);
    if headers.is_empty() {
        return Err("no SRC_DNA_INC list found".into());
    }
    let dna_dir = blender.join("makesdna");
    let texts = headers.iter().map(|h| Ok((h.clone(), read(dna_dir.join(h))?))).collect::<Result<Vec<_>, String>>()?;
    let renames = read(dna_dir.join("intern").join("dna_rename_defs.h"))?;
    let dna = make_struct_dna(&texts, &renames).map_err(|e| e.join("\n"))?;
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    std::fs::write(out.join("sdna.bin"), &dna.sdna).map_err(|e| e.to_string())?;
    std::fs::write(out.join("generated.rs"), emit_rust(&dna, &tag)).map_err(|e| e.to_string())?;
    println!(
        "makesdna: {} headers, {} structs, {} types, SDNA {} bytes -> {}",
        headers.len(),
        dna.structs.len() + 1,
        dna.table.types.len(),
        dna.sdna.len(),
        out.display()
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("makesdna: {e}");
            ExitCode::FAILURE
        }
    }
}
