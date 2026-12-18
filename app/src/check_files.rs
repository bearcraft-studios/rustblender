// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! `check-files DIR|LIST.txt [--out TSV]`: every .blend file read, typed, written again and read
//! back, as the original's own tests open, save and reopen every file of its test-data folder
//! (`tests/python/bl_blendfile_versioning.py`). For each file:
//!
//! - opened, refused (a form we don't read: big-endian), or damaged (refused cleanly);
//! - every mesh read, tessellated (polyfill for n-gons) and given its normals (corner normals
//!   where the mesh needs them); every object read as the current DNA struct;
//! - written again as it was: the same blocks read back;
//! - written in the current DNA: every struct read back with the current layout.
//!
//! A panic is a bug and is counted as one. Results go to a table (`--out`) and a summary.

use crate::Args;
use blenkernel::Mesh;
use blenkernel::mesh_normals::{NormalsDomain, corner_normals, face_normals, normals_domain};
use blenkernel::mesh_tessellate::corner_tris;
use blenloader::writefile::{self, file_blocks, write_blocks};
use blenloader::{BlendError, BlendFile, Compare, upgrade};
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Default)]
struct Row {
    status: &'static str,
    detail: String,
    version: u32,
    blocks: usize,
    meshes: usize,
    meshes_failed: usize,
    corner_normal_meshes: usize,
    objects: usize,
    objects_untyped: usize,
    rewrite_ok: bool,
    upgrade_ok: bool,
    ms: f64,
}

fn collect(target: &Path) -> Result<Vec<PathBuf>, String> {
    if target.is_dir() {
        let mut out = Vec::new();
        let mut stack = vec![target.to_path_buf()];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).map_err(|e| e.to_string())?.flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("blend")) {
                    out.push(p);
                }
            }
        }
        out.sort();
        return Ok(out);
    }
    let text = std::fs::read_to_string(target).map_err(|e| e.to_string())?;
    Ok(text.lines().filter_map(|l| l.split('\t').next()).filter(|l| !l.trim().is_empty()).map(PathBuf::from).collect())
}

/// The same blocks (code, struct, address, count, bytes) in both files.
fn same_blocks(a: &BlendFile, b: &BlendFile) -> bool {
    a.blocks().len() == b.blocks().len()
        && (0..a.blocks().len() as u32).all(|i| match (a.block(i), b.block(i)) {
            (Some(x), Some(y)) => {
                let (hx, hy) = (x.bhead(), y.bhead());
                (hx.code, hx.sdna_index, hx.old, hx.nr) == (hy.code, hy.sdna_index, hy.old, hy.nr)
                    && x.data() == y.data()
            }
            _ => false,
        })
}

fn check_one(path: &Path) -> Row {
    let t = Instant::now();
    let mut row = Row::default();
    let file = match BlendFile::open(path) {
        Ok(f) => f,
        Err(e) => {
            row.status = match e {
                BlendError::Unsupported(_) => "refused",
                BlendError::Corrupt(_) | BlendError::NotBlend => "damaged",
                BlendError::Io(_) => "io",
            };
            row.detail = e.to_string();
            row.ms = t.elapsed().as_secs_f64() * 1e3;
            return row;
        }
    };
    row.status = "opened";
    row.version = file.header.version;
    row.blocks = file.blocks().len();
    for me in file.ids(*b"ME") {
        row.meshes += 1;
        match Mesh::read(me) {
            Ok(mesh) => {
                let fnor = face_normals(&mesh);
                let tris = corner_tris(&mesh, &fnor);
                let expected: usize = (0..mesh.faces_num()).map(|f| mesh.face(f).len().saturating_sub(2)).sum();
                if tris.len() != expected {
                    row.meshes_failed += 1;
                }
                if normals_domain(&mesh) == NormalsDomain::Corner {
                    row.corner_normal_meshes += 1;
                    if corner_normals(&mesh, &fnor).len() != mesh.corners_num() {
                        row.meshes_failed += 1;
                    }
                }
            }
            Err(_) => row.meshes_failed += 1,
        }
    }
    for ob in file.ids(*b"OB") {
        row.objects += 1;
        if ob.typed_first::<dna::Object>().is_none() {
            row.objects_untyped += 1;
        }
    }
    let mut plain = Vec::new();
    let pieces = write_blocks(&file.header, file_blocks(&file, &|_| None));
    row.rewrite_ok = writefile::encode(&pieces, false, &mut plain).is_ok()
        && BlendFile::from_bytes(plain).is_ok_and(|back| same_blocks(&file, &back));
    drop(pieces);
    row.upgrade_ok = upgrade::upgraded_blocks(&file).is_ok_and(|(blocks, _)| {
        let pieces = write_blocks(&upgrade::current_header(), blocks);
        let mut out = Vec::new();
        writefile::encode(&pieces, false, &mut out).is_ok()
            && BlendFile::from_bytes(out)
                .is_ok_and(|g| g.reconstruct().is_some_and(|plan| plan.compare.iter().all(|c| *c == Compare::Equal)))
    });
    row.ms = t.elapsed().as_secs_f64() * 1e3;
    row
}

fn tsv_row(p: &Path, r: &Row) -> String {
    format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.1}\t{}\n",
        p.display(),
        r.status,
        r.version,
        r.blocks,
        r.meshes,
        r.meshes_failed,
        r.corner_normal_meshes,
        r.objects,
        r.objects_untyped,
        r.rewrite_ok,
        r.upgrade_ok,
        r.ms,
        r.detail.replace(['\t', '\n'], " ")
    )
}

pub fn run(target: &Path, args: &Args) -> Result<(), String> {
    use std::io::Write;
    let files = collect(target)?;
    let t0 = Instant::now();
    // Rows are written as each file is done, so a file that stops the process is the one after
    // the last row.
    let mut out = match args.value("out") {
        Some(o) => Some(std::fs::File::create(o).map_err(|e| e.to_string())?),
        None => None,
    };
    if let Some(f) = &mut out {
        f.write_all(
            b"file\tstatus\tversion\tblocks\tmeshes\tmeshes_failed\tcorner_normal_meshes\tobjects\tobjects_untyped\trewrite_ok\tupgrade_ok\tms\tdetail\n",
        )
        .map_err(|e| e.to_string())?;
    }
    let mut rows = Vec::with_capacity(files.len());
    for path in &files {
        let row = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| check_one(path)))
            .unwrap_or_else(|_| Row { status: "panic", ..Default::default() });
        if let Some(f) = &mut out {
            f.write_all(tsv_row(path, &row).as_bytes()).map_err(|e| e.to_string())?;
            f.flush().map_err(|e| e.to_string())?;
        }
        rows.push((path, row));
    }
    let count = |f: &dyn Fn(&Row) -> bool| rows.iter().filter(|(_, r)| f(r)).count();
    let opened = count(&|r| r.status == "opened");
    println!(
        "{} files in {:.1} s: {} opened, {} refused (big-endian or other unsupported forms), {} refused as damaged, {} read errors, {} panics",
        rows.len(),
        t0.elapsed().as_secs_f64(),
        opened,
        count(&|r| r.status == "refused"),
        count(&|r| r.status == "damaged"),
        count(&|r| r.status == "io"),
        count(&|r| r.status == "panic"),
    );
    println!(
        "of the opened: meshes not read (or not tessellated / given normals) in {} files; {} meshes needing corner normals; objects not typed in {} files; written again with other blocks in {}; not all current after upgrade in {}",
        count(&|r| r.meshes_failed > 0),
        rows.iter().map(|(_, r)| r.corner_normal_meshes).sum::<usize>(),
        count(&|r| r.objects_untyped > 0),
        count(&|r| r.status == "opened" && !r.rewrite_ok),
        count(&|r| r.status == "opened" && !r.upgrade_ok),
    );
    Ok(())
}
