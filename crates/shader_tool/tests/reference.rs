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
//!
//! The metadata and the create infos are compiled into the build, not carried as text. Their referee is the
//! original's own tool, built from its source outside this repository and run once over the same files:
//!
//! - `tests/data/reference_metadata.txt` holds a hash of each of its texts; ours must give the same ones.
//! - `BC_SHADER_CREF`: the folder with its texts (`<path under the source tree, / as +>.meta` and `.info`): then the
//!   texts themselves are compared, the report shows where they differ, and `BC_SHADER_BLESS=1` rewrites the hashes
//!   from the original's texts.
#![allow(clippy::indexing_slicing, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs};

use shader_tool::shader_tool::Lowered;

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

/// The only list with folders outside `source/blender`: intern/opensubdiv's.
const OSD_INC: &[&str] = &[
    "draw/intern/shaders",
    "../../intern/opensubdiv/internal/evaluator/shaders",
    "../../intern/opensubdiv/internal/evaluator/shaders/infos",
];

/// Our lowering of one file: the texts the tool writes to its output files.
fn lower(root: &str, path: &str, lists: &mut BTreeMap<*const &str, Vec<String>>) -> Result<Lowered, String> {
    let list = if path.contains("/intern/opensubdiv/") {
        OSD_INC
    } else if path.contains("/blender/draw/") {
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
    let lowered = shader_tool::shader_tool::lower_file_with(path, files)?;
    match lowered.error {
        Some(report) => Err(report),
        None => Ok(lowered),
    }
}

/// FNV-1a, 64 bits: only to notice a text that changed.
fn text_hash(text: &str) -> String {
    let hash =
        text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, b| (hash ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    format!("{hash:016x}")
}

/// The texts beside the lowered source, against the original tool's.
struct MetadataReferee {
    /// The folder of the original's texts.
    texts: Option<PathBuf>,
    /// By path: the hashes of the original's metadata and create infos.
    hashes: BTreeMap<String, String>,
    equal: usize,
    missing: usize,
    different: Vec<String>,
}

impl MetadataReferee {
    fn list_path() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("data").join("reference_metadata.txt")
    }

    fn new() -> Self {
        let list = fs::read_to_string(Self::list_path()).unwrap_or_default();
        let hashes = list.lines().filter_map(|l| l.split_once(' ')).map(|(p, h)| (p.to_owned(), h.to_owned()));
        MetadataReferee {
            texts: env::var_os("BC_SHADER_CREF").map(PathBuf::from),
            hashes: hashes.collect(),
            equal: 0,
            missing: 0,
            different: Vec::new(),
        }
    }

    /// `path` is the file's under the source tree.
    fn compare(&mut self, path: &str, lowered: &Lowered, table: &mut String) {
        if let Some(texts) = &self.texts {
            let read = |ending: &str| fs::read_to_string(texts.join(path.replace('/', "+") + ending));
            let (Ok(metadata), Ok(infos)) = (read(".meta"), read(".info")) else {
                self.missing += 1;
                writeln!(table, "no metadata reference {path}").unwrap();
                return;
            };
            for (what, ours, theirs) in
                [("METADATA", &lowered.metadata_text, &metadata), ("INFOS", &lowered.infos_text, &infos)]
            {
                if let Row::Differs { line, ours, theirs } = first_difference(ours, theirs) {
                    writeln!(table, "{what} DIFFERS {path} line {line}\n    ours   |{ours}\n    theirs |{theirs}")
                        .unwrap();
                }
            }
            self.hashes.insert(path.to_owned(), format!("{} {}", text_hash(&metadata), text_hash(&infos)));
        }
        let ours = format!("{} {}", text_hash(&lowered.metadata_text), text_hash(&lowered.infos_text));
        match self.hashes.get(path) {
            None => self.missing += 1,
            Some(theirs) if *theirs == ours => self.equal += 1,
            Some(_) => self.different.push(path.to_owned()),
        }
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
    // Forward slashes, as the original's build names files on every system.
    let src = src.to_string_lossy().replace('\\', "/");
    let root = format!("{src}/source/blender");
    source_files(Path::new(&root), &mut files);
    source_files(Path::new(&format!("{src}/intern/opensubdiv/internal/evaluator/shaders")), &mut files);
    let mut metadata = MetadataReferee::new();

    // The files each target may include, by its list of folders.
    let mut include_lists = BTreeMap::new();
    let mut table = String::new();
    let (mut equal, mut differ, mut not_lowered, mut no_source) = (BTreeSet::new(), 0, 0, 0);
    let mut reasons: BTreeMap<String, usize> = BTreeMap::new();
    for (name, texts) in &reference {
        let row = match files.get(name).and_then(|paths| paths.first()) {
            None => Row::NoSource,
            Some(path) => {
                let path = path.to_string_lossy().replace('\\', "/");
                match lower(&root, &path, &mut include_lists) {
                    Err(why) => Row::NotLowered(why),
                    Ok(ours) => {
                        metadata.compare(&path[src.len() + 1..], &ours, &mut table);
                        // A name the build carries twice is equal when ours is one of its texts.
                        if texts.contains(&ours.result) {
                            Row::Equal
                        } else {
                            first_difference(&ours.result, &texts[0])
                        }
                    }
                }
            }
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
    let summary = format!(
        "{summary}\nmetadata and create infos: equal {}, differing {}, without a reference {}",
        metadata.equal,
        metadata.different.len(),
        metadata.missing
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
    if env::var_os("BC_SHADER_BLESS").is_some() && metadata.texts.is_some() {
        let hashes = metadata.hashes.iter().map(|(path, hashes)| format!("{path} {hashes}\n"));
        fs::write(MetadataReferee::list_path(), hashes.collect::<String>()).unwrap();
    }
    let different = &metadata.different;
    assert!(different.is_empty(), "sources whose metadata or create infos are not the original's: {different:?}");
    assert!(lost.is_empty(), "sources that were equal to the reference build's and no longer are: {lost:?}");
}
