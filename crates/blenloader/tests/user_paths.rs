// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The files of this repository are public: none may name a folder of a user. The original stores the save path, its
//! file browser's default folder and paths to its own install in each file, so test files are made from neutral
//! folders (see `tools/make_test_blends.py`), and this looks at all of them: inside compressed files, and at what
//! pictures say beside their pixels.

#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use rayon::prelude::*;
use std::borrow::Cow;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Where the first folder of a user is named: `\Users\name`, with any slashes, as often as they come (JSON doubles
/// them), in letters of one byte or two; `Public` is everybody's.
fn user_folder(d: &[u8]) -> Option<usize> {
    let is_slash = |b: u8| b == b'\\' || b == b'/';
    (0..d.len()).filter(|&i| is_slash(d[i])).find(|&at| {
        [1, 2].into_iter().any(|width| {
            // The letter `n` places on; of wide ones the second byte is 0.
            let letter = |n: usize| {
                let i = at + n * width;
                (width == 1 || d.get(i + 1) == Some(&0)).then(|| d.get(i).map(u8::to_ascii_lowercase)).flatten()
            };
            let reads = |from: usize, word: &[u8]| word.iter().zip(from..).all(|(&w, n)| letter(n) == Some(w));
            if !reads(1, b"users") {
                return false;
            }
            let name = (6..).find(|&n| !letter(n).is_some_and(is_slash)).unwrap_or(6);
            name > 6 && letter(name).is_some_and(|b| b.is_ascii_graphic()) && !reads(name, b"public")
        })
    })
}

/// What a file says: unpacked if it is compressed, a PNG without its pixels but with its compressed texts.
fn contents(d: &[u8]) -> Cow<'_, [u8]> {
    if d.starts_with(&[0x1f, 0x8b]) {
        // With the header, which may name the file it was made from.
        let mut out = d[..d.len().min(512)].to_vec();
        let mut inside = Vec::new();
        flate2::read::MultiGzDecoder::new(d).read_to_end(&mut inside).unwrap();
        out.extend_from_slice(&contents(&inside));
        return out.into();
    }
    if d.starts_with(&[0x28, 0xb5, 0x2f, 0xfd]) {
        return zstd::stream::decode_all(d).unwrap().into();
    }
    if d.starts_with(b"\x89PNG") {
        let (mut out, mut at) = (Vec::new(), 8);
        while at + 12 <= d.len() {
            let size = u32::from_be_bytes(d[at..at + 4].try_into().unwrap()) as usize;
            let (kind, chunk) = (&d[at + 4..at + 8], &d[at + 8..(at + 8 + size).min(d.len())]);
            if kind != b"IDAT" {
                out.extend_from_slice(chunk);
            }
            if matches!(kind, b"zTXt" | b"iCCP" | b"iTXt") {
                // The compressed text starts somewhere after the first 0: wherever it unpacks.
                for start in (0..chunk.len()).filter(|&i| i > 0 && chunk[i] == 0x78) {
                    // What is no text at all ends with an error, and leaves what it had until then.
                    let _ = flate2::read::ZlibDecoder::new(&chunk[start..]).read_to_end(&mut out);
                }
            }
            at += size + 12;
        }
        return out.into();
    }
    d.into()
}

fn files_in(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()) {
        if entry.is_dir() {
            files_in(&entry, out);
        } else {
            out.push(entry);
        }
    }
}

#[test]
fn no_file_names_a_users_folder() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    files_in(&root.join("tests/data"), &mut files);
    assert!(files.len() > 250, "{} files", files.len());
    // Elsewhere all but the programs, which have such paths as examples.
    let mut others = Vec::new();
    for dir in ["crates", "assets", "app"] {
        files_in(&root.join(dir), &mut others);
    }
    others.retain(|p| !p.extension().is_some_and(|e| ["rs", "py", "pyc", "toml"].iter().any(|x| e == *x)));
    assert!(others.iter().any(|p| p.ends_with("versioning/nodes.blend")));
    files.extend(others);
    // The big ones one by one, or a thread ends up with several of them.
    let found: Vec<(usize, Option<String>)> = files
        .par_iter()
        .with_max_len(1)
        .map(|path| {
            let d = std::fs::read(path).unwrap();
            let d = contents(&d);
            // Not the path itself: a test's output may be public too.
            let hit = user_folder(&d).map(|at| format!("{} at byte {at}", path.strip_prefix(&root).unwrap().display()));
            (d.len(), hit)
        })
        .collect();
    let bytes: usize = found.iter().map(|(n, _)| n).sum();
    println!("{} files, {} MB unpacked", files.len(), bytes / 1_000_000);
    let hits: Vec<String> = found.into_iter().filter_map(|(_, hit)| hit).collect();
    assert!(hits.is_empty(), "a user's folder in {hits:#?}");
}

/// The search finds a folder in each kind of file, and only a user's.
#[test]
fn the_search_finds_them() {
    use std::io::Write;
    let wide = |s: &str| s.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<u8>>();
    let gz = |d: &[u8]| {
        let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        e.write_all(d).unwrap();
        e.finish().unwrap()
    };
    let png = |kind: &[u8], data: &[u8]| {
        let size = (data.len() as u32).to_be_bytes();
        [b"\x89PNG\r\n\x1a\n", size.as_slice(), kind, data, &[0; 4]].concat()
    };
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    z.write_all(br"D:\Users\someone\a.blend").unwrap();
    let packed = [b"File\0\0", z.finish().unwrap().as_slice()].concat();
    let path = br"C:\Users\someone\x";
    let found = [
        path.to_vec(),
        br#"{"path": "c:\\users\\Someone\\x"}"#.to_vec(),
        b"/Users/someone/x".to_vec(),
        wide(r"C:\Users\someone"),
        [b"x".as_slice(), &wide(r"C:\Users\someone")].concat(),
        br"C:\Users\Public\ and C:\Users\someone".to_vec(),
        gz(path),
        gz(&gz(path)),
        zstd::stream::encode_all(path.as_slice(), 3).unwrap(),
        png(b"tEXt", b"File\0C:/Users/someone/x.blend"),
        png(b"zTXt", &packed),
    ];
    for (n, d) in found.iter().enumerate() {
        assert!(user_folder(&contents(d)).is_some(), "number {n}");
    }
    let fine = [
        br"C:\Users\Public\x".to_vec(),
        br"C:\\Users\\Public\\x".to_vec(),
        wide(r"C:\Users\Public"),
        b"/users".to_vec(),
        b"many /users/ and".to_vec(),
        png(b"IDAT", path),
    ];
    for (n, d) in fine.iter().enumerate() {
        assert_eq!(user_folder(&contents(d)), None, "number {n}");
    }
}
