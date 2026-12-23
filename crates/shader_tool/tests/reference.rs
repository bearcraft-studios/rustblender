// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The referee. A release build of the original carries every shader source its build lowered, as plain text
//! (each begins with `#line 1 "<file>"`, the newer compiler's after a `#define BSL_530` line). This test lowers the
//! same files of the original's source tree with our port and compares the texts to the letter.
//!
//! - `BC_SHADER_REF`: the reference build's executable. `BC_SHADER_SRC`: the original's source tree (the folder
//!   that holds `source/`). Without both the test is skipped.
//! - `BC_SHADER_REPORT`: a file to write the whole table to (one line per source: equal, or the first difference).
//! - `tests/data/reference_equal.txt` lists the sources that were equal when it was last written: one of them
//!   differing fails the test. `BC_SHADER_BLESS=1` rewrites the list from this run (it may only grow by that).
#![allow(clippy::indexing_slicing, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs};

/// The lowered sources in the reference build, by file name. A name found twice with different texts keeps both.
fn reference_sources(exe: &[u8]) -> BTreeMap<String, Vec<String>> {
    let mut found: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for chunk in exe.split(|b| *b == 0) {
        if chunk.len() < 12 || chunk[0] != b'#' {
            continue;
        }
        let rest = chunk.strip_prefix(b"#define BSL_530\n").unwrap_or(chunk);
        let Some(rest) = rest.strip_prefix(b"#line 1 \"") else { continue };
        let Some(end) = rest.iter().position(|b| *b == b'"') else { continue };
        let (Ok(name), Ok(text)) = (std::str::from_utf8(&rest[..end]), std::str::from_utf8(chunk)) else { continue };
        let texts = found.entry(name.to_owned()).or_default();
        if !texts.iter().any(|t| t == text) {
            texts.push(text.to_owned());
        }
    }
    found
}

/// Every shader source file under `root`, by file name (the tool is given files by name, as the build does).
fn source_files(root: &Path, into: &mut BTreeMap<String, Vec<PathBuf>>) {
    let Ok(entries) = fs::read_dir(root) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            source_files(&path, into);
        } else if name.ends_with(".glsl") || name.ends_with(".hh") || name.ends_with(".msl") {
            into.entry(name).or_default().push(path);
        }
    }
}

/// The include folders the original's build gives the tool for the sources of each of its shader targets, in its
/// order, as folders under `source/blender` (the `GLSL_INC` lists of gpu, draw, compositor and imbuf/opencolorio).
const GPU_INC: &[&str] = &[
    "gpu",
    "gpu/intern",
    "gpu/shaders",
    "gpu/shaders/common",
    "gpu/shaders/compat",
    "gpu/shaders/infos",
    "gpu/shaders/material",
    "gpu/shaders/nodes",
    "gpu/shaders/python",
    "gpu/vulkan/shaders",
];
const DRAW_INC: &[&str] = &[
    "gpu",
    "gpu/intern",
    "gpu/shaders",
    "gpu/shaders/common",
    "gpu/shaders/compat",
    "gpu/shaders/infos",
    "gpu/shaders/nodes",
    "draw/engines/gpencil",
    "draw/engines/gpencil/shaders",
    "draw/engines/gpencil/shaders/infos",
    "draw/engines/workbench",
    "draw/engines/workbench/shaders",
    "draw/engines/workbench/shaders/infos",
    "draw/engines/eevee",
    "draw/engines/eevee/shaders",
    "draw/engines/overlay",
    "draw/engines/overlay/shaders",
    "draw/engines/overlay/shaders/infos",
    "draw/engines/select",
    "draw/engines/select/shaders",
    "draw/engines/select/shaders/infos",
    "draw/engines/image",
    "draw/engines/image/shaders",
    "draw/engines/image/shaders/infos",
    "draw/intern",
    "draw/intern/shaders",
];
const COMPOSITOR_INC: &[&str] = &[
    "gpu",
    "gpu/intern",
    "gpu/shaders",
    "gpu/shaders/common",
    "gpu/shaders/compat",
    "gpu/shaders/nodes",
    "compositor/shaders",
    "compositor/shaders/infos",
    "compositor/shaders/library",
];
const OCIO_INC: &[&str] = &[
    "gpu",
    "gpu/shaders",
    "gpu/shaders/common",
    "gpu/shaders/compat",
    "imbuf/opencolorio/intern",
    "imbuf/opencolorio/shaders",
];

/// Our lowering of one file: the text the tool writes to its output file.
fn lower(path: &Path, lists: &mut BTreeMap<*const &str, Vec<String>>) -> Result<String, String> {
    // Forward slashes, as the original's build names files on every system.
    let path = path.to_string_lossy().replace('\\', "/");
    let marker = "/source/blender/";
    let root = &path[..path.find(marker).ok_or("not under source/blender")? + marker.len() - 1];
    let list = if path.contains("/blender/draw/") {
        DRAW_INC
    } else if path.contains("/blender/compositor/") {
        COMPOSITOR_INC
    } else if path.contains("/imbuf/opencolorio/") {
        OCIO_INC
    } else {
        GPU_INC
    };
    let files = lists.entry(list.as_ptr()).or_insert_with(|| {
        let include_dirs: Vec<String> = list.iter().map(|dir| format!("{root}/{dir}")).collect();
        shader_tool::shader_tool::list_include_files(&include_dirs)
    });
    let lowered = shader_tool::shader_tool::lower_file_with(&path, files)?;
    match lowered.error {
        Some(report) => Err(report),
        None => Ok(lowered.result),
    }
}

enum Row {
    Equal,
    Differs { line: usize, ours: String, theirs: String },
    NotLowered(String),
    NoSource,
}

fn first_difference(ours: &str, theirs: &str) -> Row {
    if ours == theirs {
        return Row::Equal;
    }
    let (mut a, mut b) = (ours.split('\n'), theirs.split('\n'));
    let mut line = 1;
    loop {
        match (a.next(), b.next()) {
            (Some(x), Some(y)) if x == y => line += 1,
            (x, y) => {
                let cut = |s: Option<&str>| s.map_or("<end>".to_owned(), |s| s.chars().take(110).collect());
                return Row::Differs { line, ours: cut(x), theirs: cut(y) };
            }
        }
    }
}

#[test]
fn lowered_sources_equal_the_reference_builds() {
    let (Some(exe), Some(src)) = (env::var_os("BC_SHADER_REF"), env::var_os("BC_SHADER_SRC")) else {
        eprintln!("skipped: BC_SHADER_REF and BC_SHADER_SRC are not set");
        return;
    };
    let exe = fs::read(&exe).expect("the reference build");
    let reference = reference_sources(&exe);
    drop(exe);
    let mut files = BTreeMap::new();
    source_files(&Path::new(&src).join("source").join("blender"), &mut files);

    // The files each target may include, by its list of folders.
    let mut include_lists = BTreeMap::new();
    let mut table = String::new();
    let (mut equal, mut differ, mut not_lowered, mut no_source) = (BTreeSet::new(), 0, 0, 0);
    let mut reasons: BTreeMap<String, usize> = BTreeMap::new();
    for (name, texts) in &reference {
        let row = match files.get(name).and_then(|paths| paths.first()) {
            None => Row::NoSource,
            Some(path) => match lower(path, &mut include_lists) {
                Err(why) => Row::NotLowered(why),
                // A name the build carries twice is equal when ours is one of its texts.
                Ok(ours) if texts.contains(&ours) => Row::Equal,
                Ok(ours) => first_difference(&ours, &texts[0]),
            },
        };
        match row {
            Row::Equal => {
                equal.insert(name.clone());
                writeln!(table, "equal    {name}").unwrap();
            }
            Row::Differs { line, ours, theirs } => {
                differ += 1;
                writeln!(table, "DIFFERS  {name} line {line}\n    ours   |{ours}\n    theirs |{theirs}").unwrap();
            }
            Row::NotLowered(why) => {
                not_lowered += 1;
                let first = why.lines().next().unwrap_or("").chars().take(80).collect::<String>();
                *reasons.entry(first).or_default() += 1;
                writeln!(table, "NOT LOWERED {name}: {}", why.replace('\n', " / ")).unwrap();
            }
            Row::NoSource => {
                no_source += 1;
                writeln!(table, "no source {name}").unwrap();
            }
        }
    }
    let is_node = |n: &String| n.starts_with("gpu_shader_material_");
    let summary = format!(
        "reference sources {}: equal {}, differing {}, not lowered {}, without a source file {}; node files equal {} of {}",
        reference.len(),
        equal.len(),
        differ,
        not_lowered,
        no_source,
        equal.iter().filter(|n| is_node(n)).count(),
        reference.keys().filter(|n| is_node(n)).count(),
    );
    println!("{summary}");
    for (why, count) in &reasons {
        println!("  not lowered, {count}: {why}");
    }
    if let Some(report) = env::var_os("BC_SHADER_REPORT") {
        fs::write(report, format!("{summary}\n{table}")).expect("the report file");
    }

    // The ratchet: what was equal stays equal.
    let list = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("data").join("reference_equal.txt");
    let known: BTreeSet<String> =
        fs::read_to_string(&list).unwrap_or_default().lines().map(str::to_owned).filter(|l| !l.is_empty()).collect();
    let lost: Vec<&String> = known.difference(&equal).collect();
    if env::var_os("BC_SHADER_BLESS").is_some() && lost.is_empty() {
        fs::create_dir_all(list.parent().unwrap()).unwrap();
        fs::write(&list, equal.iter().map(|n| format!("{n}\n")).collect::<String>()).unwrap();
    }
    assert!(lost.is_empty(), "sources that were equal to the reference build's and no longer are: {lost:?}");
}
