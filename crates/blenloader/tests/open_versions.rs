// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Opens the test scene as saved by every original release from 2.80 to 5.3 and checks the
//! header form, the compression, the SDNA and the block list.

#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use blenloader::{BlendFile, Compression};
use std::path::PathBuf;

fn path(tag: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../tests/data/{tag}_scene.blend"))
}

#[test]
fn headers_compression_and_blocks() {
    for (tag, version) in
        [("v280", 280), ("v293", 293), ("v306", 306), ("v402", 402), ("v405", 405), ("v500", 500), ("v503", 503)]
    {
        let f = BlendFile::open(path(tag)).unwrap_or_else(|e| panic!("{tag}: {e}"));
        assert_eq!(f.header.version, version, "{tag}");
        assert_eq!(f.header.pointer_size, 8, "{tag}");
        // 5.0 introduced the 17-byte header with 64-bit block lengths.
        assert_eq!(f.header.format_version, u32::from(version >= 500), "{tag}");
        match f.compression {
            Compression::Gzip => assert!(version < 300, "{tag}: gzip"),
            Compression::Zstd { frames } => {
                assert!(version >= 300, "{tag}: zstd");
                assert!(frames > 0, "{tag}: written with a seek table");
            }
            Compression::None => panic!("{tag}: test files are saved compressed"),
        }
        for name in ["Mesh", "Object", "Scene", "CustomDataLayer", "View3D", "RegionView3D"] {
            assert!(f.sdna.struct_by_name(name).is_some(), "{tag}: no {name}");
        }
        // Every block's struct index is in range and every ID has a name.
        for (i, b) in f.blocks().iter().enumerate() {
            assert!((b.sdna_index as usize) < f.sdna.structs.len(), "{tag}: block {i}");
            if b.is_id() && &b.code != b"ID\0\0" {
                let r = f.block(i as u32).unwrap();
                assert!(!r.id_name().is_empty(), "{tag}: unnamed {}", b.code_str());
            }
        }
        let meshes = f.ids(*b"ME").count();
        assert_eq!(meshes, 5, "{tag}: Cube, SphereMesh, Cone, Circle, Suzanne");
        assert_eq!(f.ids(*b"OB").count(), 9, "{tag}: 7 meshes objects + camera + light");
    }
}

/// The original's own block-header test files (`tests/files/io_tests/blend_parsing` in its
/// source tree; not ours to commit, so read from the read-only clone beside the repo and skipped
/// when it is absent).
#[test]
fn original_block_header_files() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../blender-src/tests/files/io_tests/blend_parsing");
    if !dir.exists() {
        eprintln!("skipped: {} not present", dir.display());
        return;
    }
    for (name, pointer_size, format) in [("BHead4", 4, 0), ("SmallBHead8", 8, 0), ("LargeBHead8", 8, 1)] {
        let f = BlendFile::open(dir.join(format!("{name}.blend"))).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!((f.header.pointer_size, f.header.format_version), (pointer_size, format), "{name}");
        assert!(f.blocks().len() > 10, "{name}: {} blocks", f.blocks().len());
        assert!(f.ids(*b"OB").count() > 0, "{name}: no objects");
        for b in f.ids(*b"ME") {
            assert!(!b.id_name().is_empty(), "{name}: unnamed mesh");
        }
    }
    // Big-endian files are refused cleanly, not misread.
    match BlendFile::open(dir.join("BHead4_big_endian.blend")) {
        Err(blenloader::BlendError::Unsupported(_)) => {}
        Err(e) => panic!("big-endian: unexpected error {e}"),
        Ok(_) => panic!("big-endian file opened"),
    }
}

/// The test files are public: they must not carry a user's folder names. The original stores the
/// save path, its file browser's default folder and paths to its own install in each file, so
/// they are made from neutral folders (see `tools/make_test_blends.py`).
#[test]
fn test_files_carry_no_user_paths() {
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/data");
    let mut files = vec![data.join("../../crates/blenloader/src/versioning/nodes.blend")];
    for dir in [data.clone(), data.join("versions")] {
        let blends = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path());
        files.extend(blends.filter(|p| p.extension().is_some_and(|e| e == "blend")));
    }
    assert!(files.len() > 90, "{} files", files.len());
    for file in files {
        let tag = file.file_stem().unwrap().to_string_lossy().into_owned();
        let f = BlendFile::open(&file).unwrap();
        let d = f.bytes();
        let needle = b"\\Users\\";
        let mut at = 0;
        while let Some(i) = d[at..].windows(needle.len()).position(|w| w == needle) {
            let rest = &d[at + i + needle.len()..];
            assert!(rest.starts_with(b"Public"), "{tag}: a user folder at byte {}", at + i);
            at += i + 1;
        }
    }
}

/// The attributes in the `AttributeStorage` at byte `at` of a block: name, domain, type and values.
fn attributes_at(main: &blenloader::bmain::Main<'_>, block: usize, at: usize) -> Vec<(String, i8, i16, Vec<f32>)> {
    let storage: dna::AttributeStorage =
        bytemuck::pod_read_unaligned(&main.data(block)[at..at + size_of::<dna::AttributeStorage>()]);
    let attributes = main.resolve(block, storage.dna_attributes).map(|b| main.get_all::<dna::Attribute>(b));
    let values = |a: &dna::Attribute| -> Vec<f32> {
        let array = main.get::<dna::AttributeArray>(main.resolve(block, a.data).unwrap(), 0).unwrap();
        let Some(data) = main.resolve(block, array.data) else { return Vec::new() };
        let data = main.data(data);
        match a.data_type {
            0 | 1 => data.iter().map(|&b| f32::from(b as i8)).collect(),
            3 => data.as_chunks::<4>().0.iter().map(|&b| i32::from_le_bytes(b) as f32).collect(),
            _ => data.as_chunks::<4>().0.iter().map(|&b| f32::from_le_bytes(b)).collect(),
        }
    };
    attributes
        .unwrap_or_default()
        .iter()
        .map(|a| (main.string(block, a.name).unwrap(), a.domain, a.data_type, values(a)))
        .collect()
}

/// Grease pencil of before 4.3 becomes the new kind: no object of the old kind is left and no data
/// but annotations, and one file's attributes have the values the original 5.3.1 gives them
/// (`tools/dump_grease_pencil.py`), in its order.
#[test]
fn old_grease_pencil_becomes_the_new_kind() {
    use blenloader::{bmain::Main, upgrade, versioning};
    use core::mem::offset_of;
    use dna::{CurvesGeometry, GreasePencil, GreasePencilDrawing, GreasePencilLayer, GreasePencilLayerTreeGroup};
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/data/versions");
    let expected = std::fs::read_to_string(data.join("v293_gpencil.attributes.txt")).unwrap();
    for tag in ["v280", "v293", "v306", "v402"] {
        let old = BlendFile::open(data.join(format!("{tag}_gpencil.blend"))).unwrap();
        let (blocks, _) = upgrade::upgraded_blocks(&old).unwrap();
        let mut main = Main::new(old.header.version, old.subversion(), blocks).with_sdna(&old.sdna);
        versioning::read_legacy_data(&mut main);
        // Objects whose data is gone become empties when the original reads them.
        let kind = |main: &Main<'_>, ob: usize| {
            let o = main.get::<dna::Object>(ob, 0).unwrap();
            if main.resolve(ob, o.data).is_none() { 0 } else { o.r#type }
        };
        let pencils = main.ids(*b"OB").into_iter().filter(|&ob| kind(&main, ob) == 26).count();
        assert!(pencils >= 1, "{tag}: no old grease pencil");
        versioning::do_versions(&mut main);
        assert!(main.ids(*b"OB").iter().all(|&ob| kind(&main, ob) != 26), "{tag}: an object of the old kind");
        for gd in main.ids(*b"GD") {
            assert_ne!(main.get::<dna::bGPdata>(gd, 0).unwrap().flag & 1, 0, "{tag}: data of the old kind");
        }
        assert!(main.dangerous.is_empty(), "{tag}: {:?}", main.dangerous);
        let of_objects: Vec<usize> = main
            .ids(*b"OB")
            .into_iter()
            .filter(|&ob| kind(&main, ob) == 30)
            .filter_map(|ob| main.resolve(ob, main.get::<dna::Object>(ob, 0).unwrap().data))
            .collect();
        assert_eq!(of_objects.len(), pencils, "{tag}");

        for &gp in &of_objects {
            let g = main.get::<GreasePencil>(gp, 0).unwrap();
            assert_eq!(g.id.us, 1, "{tag}");
            let root = main.resolve(gp, g.root_group_ptr).unwrap();
            let root = main.get::<GreasePencilLayerTreeGroup>(root, 0).unwrap();
            let layers = main.list(gp, root.children.first_);
            assert_eq!(layers.len(), 3, "{tag}");
            assert!(layers.contains(&main.resolve(gp, g.active_node).unwrap()), "{tag}: the active layer");
            assert_eq!(g.material_array_num, 2, "{tag}");
            let name = dna::str_of(&g.id.name[2..]).into_owned();
            let compare = tag == "v293" && name == "Pencil1";
            let check = |layer: &str, frame: &str, ours: Vec<(String, i8, i16, Vec<f32>)>| {
                let head = format!("{name} {layer} {frame} ");
                let theirs: Vec<Vec<&str>> =
                    expected.lines().filter_map(|l| l.strip_prefix(&head)).map(|l| l.split(' ').collect()).collect();
                // The original does not list internal attributes.
                let ours: Vec<_> = ours.into_iter().filter(|(n, ..)| !n.starts_with('.')).collect();
                let names = |v: &[Vec<&str>]| v.iter().map(|l| l[0].to_owned()).collect::<Vec<_>>();
                let theirs: Vec<Vec<&str>> = theirs.into_iter().filter(|l| !l[0].starts_with('.')).collect();
                assert_eq!(ours.iter().map(|(n, ..)| n.clone()).collect::<Vec<_>>(), names(&theirs), "{head}");
                for ((n, domain, kind, values), line) in ours.iter().zip(&theirs) {
                    let domain = ["POINT", "", "", "", "CURVE", "", "LAYER"][usize::try_from(*domain).unwrap()];
                    let kind = match kind {
                        0 => "BOOLEAN",
                        1 => "INT8",
                        3 => "INT",
                        5 => "FLOAT",
                        6 => "FLOAT2",
                        7 => "FLOAT_VECTOR",
                        10 => "FLOAT_COLOR",
                        _ => "",
                    };
                    assert_eq!((domain, kind), (line[1], line[2]), "{head}{n}");
                    let theirs: Vec<f32> = line[3..].iter().map(|v| v.parse().unwrap()).collect();
                    assert_eq!(values.len(), theirs.len(), "{head}{n}");
                    for (i, (a, b)) in values.iter().zip(&theirs).enumerate() {
                        assert!((a - b).abs() <= 1e-6 * b.abs().max(1.0), "{head}{n} {i}: {a}, the original's {b}");
                    }
                }
            };
            if compare {
                check("-", "-", attributes_at(&main, gp, offset_of!(GreasePencil, attribute_storage)));
            }
            let drawings = main.data(main.resolve(gp, g.drawing_array).unwrap()).as_chunks::<8>().0.to_vec();
            assert_eq!(drawings.len(), 6, "{tag}: a drawing for each of the frames 1 and 10 of each layer");
            for (i, &layer) in layers.iter().enumerate() {
                let frames = main.get::<GreasePencilLayer>(layer, 0).unwrap().frames_storage;
                let keys = main.data(main.resolve(gp, frames.keys).unwrap()).as_chunks::<4>().0.to_vec();
                let keys: Vec<i32> = keys.into_iter().map(i32::from_le_bytes).collect();
                assert_eq!(keys, [1, 10], "{tag}");
                let values = main.get_all::<dna::GreasePencilFrame>(main.resolve(gp, frames.values).unwrap());
                for (key, frame) in keys.iter().zip(values) {
                    let d = u64::from_le_bytes(drawings[usize::try_from(frame.drawing_index).unwrap()]);
                    let d = main.resolve(gp, dna::Ptr(d)).unwrap();
                    let geometry = main.get::<GreasePencilDrawing>(d, 0).unwrap().geometry;
                    assert_eq!((geometry.curve_num, geometry.point_num), (3, 15), "{tag}");
                    if compare {
                        let at =
                            offset_of!(GreasePencilDrawing, geometry) + offset_of!(CurvesGeometry, attribute_storage);
                        check(&i.to_string(), &key.to_string(), attributes_at(&main, d, at));
                    }
                }
            }
        }
    }
}
