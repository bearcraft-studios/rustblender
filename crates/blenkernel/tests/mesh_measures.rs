// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Areas, centres, smooth groups and turned faces of every test mesh, bit for bit what Blender 5.3.1
//! gives (`tests/data/v503_*_measures.json`, made by `tools/blenlib_reference.py ... measures`), and
//! broken meshes repaired the same way (`v503_validate.json`, `... validate`). What uses what in them,
//! and what hiding passes on (`v503_topology.json`, `... topology`).

// `clippy.toml` lets tests unwrap and index; these are their helpers.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use blenkernel::Mesh;
use blenkernel::attribute_storage::{AttrData, AttrDomain, AttrValues, Attribute, AttributeStorage};
use blenkernel::mesh::MeshFormat;
use blenkernel::mesh_evaluate::{hide_face_flush, hide_vert_flush, select_face_flush, select_vert_flush};
use blenkernel::mesh_flip_faces::flip_faces;
use blenkernel::mesh_mapping::{calc_smoothgroups, calc_smoothgroups_bitflags};
use blenkernel::mesh_validate::{is_valid, validate};
use blenlib::index_mask::IndexMask;
use blenloader::BlendFile;
use serde_json::Value;

fn data(name: &str) -> String {
    format!("{}/../../tests/data/{name}", env!("CARGO_MANIFEST_DIR"))
}

/// Numbers of 32 bits written as hexadecimal bytes.
fn words(v: &Value) -> Vec<u32> {
    let digit = |c: u8| (c as char).to_digit(16).unwrap();
    let word = |w: &[u8]| (0..4).fold(0, |x, i| x | (digit(w[2 * i]) << 4 | digit(w[2 * i + 1])) << (8 * i));
    v.as_str().unwrap().as_bytes().chunks(8).map(word).collect()
}

#[test]
fn measures_have_the_originals_bits() {
    let (mut total, mut differing, mut meshes) = (0, 0, 0);
    let mut compare = |what: String, got: Vec<u32>, want: Vec<u32>| {
        assert_eq!(got.len(), want.len(), "{what}");
        let off: Vec<usize> = (0..got.len()).filter(|&i| got[i] != want[i]).collect();
        (total, differing) = (total + got.len(), differing + off.len());
        if let Some(&i) = off.first() {
            let (g, w) = (got[i], want[i]);
            let (a, b) = (f32::from_bits(g), f32::from_bits(w));
            println!("{what}: {} of {} differ, first {i}: {g} ({a}) want {w} ({b})", off.len(), got.len());
        }
    };
    for name in ["v503_ngons", "v503_scene", "v503_normals"] {
        let file = BlendFile::open(data(&format!("{name}.blend"))).unwrap();
        let expect: Value =
            serde_json::from_str(&std::fs::read_to_string(data(&format!("{name}_measures.json"))).unwrap()).unwrap();
        for b in file.ids(*b"ME") {
            meshes += 1;
            let mut mesh = Mesh::read(b).unwrap();
            let want = &expect["meshes"][&mesh.name];
            let called = mesh.name.clone();
            let ctx = |what: &str| format!("{name} {called} {what}");
            let faces = 0..mesh.faces_num();
            let areas = faces.clone().map(|f| mesh.face_area(f).to_bits()).collect();
            compare(ctx("areas"), areas, words(&want["area"]));
            let centers = faces.flat_map(|f| mesh.face_center(f).map(f32::to_bits)).collect();
            compare(ctx("face centres"), centers, words(&want["center"]));

            let groups = [
                calc_smoothgroups(&mesh),
                calc_smoothgroups_bitflags(&mesh, false),
                calc_smoothgroups_bitflags(&mesh, true),
            ];
            for ((got, count), want) in groups.into_iter().zip(want["smooth_groups"].as_array().unwrap()) {
                let want: (Vec<i32>, i32) = serde_json::from_value(want.clone()).unwrap();
                let bits = |v: Vec<i32>, n: i32| v.into_iter().chain([n]).map(i32::cast_unsigned).collect();
                compare(ctx("smooth groups"), bits(got, count), bits(want.0, want.1));
            }
            for (what, got) in [
                ("median", mesh.center_median()),
                ("surface", mesh.center_of_surface()),
                ("volume", mesh.center_of_volume()),
            ] {
                let want = want["centers"][what].as_array().unwrap();
                // The file doesn't tell minus zero from zero.
                let got = got.unwrap().map(|x| (x + 0.0).to_bits()).to_vec();
                compare(ctx(what), got, want.iter().map(|x| (x.as_f64().unwrap() as f32).to_bits()).collect());
            }

            let mut attributes = AttributeStorage::default();
            let numbers: Vec<i32> = (0..mesh.corners_num() as i32).collect();
            let values = AttrData::Array(AttrValues::Int32(numbers.into()));
            attributes.add(Attribute { name: "number".into(), domain: AttrDomain::Corner, data: values });
            let all = IndexMask::from_bools(&vec![true; mesh.faces_num()]);
            flip_faces(&mut mesh, &mut attributes, &all);
            let Some(AttrValues::Int32(numbers)) = attributes.lookup("number").map(|a| a.data.values()) else {
                panic!("the numbers are gone")
            };
            for (i, got) in [&mesh.corner_verts[..], &mesh.corner_edges, numbers].into_iter().enumerate() {
                let got = got.iter().map(|&v| v.cast_unsigned()).collect();
                compare(ctx("turned faces"), got, words(&want["flipped"][i]));
            }
        }
    }
    println!("measures: {differing} of {total} answers differ from the original's bits");
    assert!(meshes >= 12 && total > 20_000, "{meshes} {total}");
    assert_eq!(differing, 0);
}

/// Sixty meshes with numbers broken at random: what is left after the repair, and its attributes.
#[test]
fn broken_meshes_are_repaired_the_same() {
    let expect: Value = serde_json::from_str(&std::fs::read_to_string(data("v503_validate.json")).unwrap()).unwrap();
    let ints = |v: &Value| serde_json::from_value::<Vec<i32>>(v.clone()).unwrap();
    let domains = [AttrDomain::Edge, AttrDomain::Face, AttrDomain::Corner];
    let (mut differing, mut total) = (0, 0);
    for (n, case) in expect["cases"].as_array().unwrap().iter().enumerate() {
        let before = &case["before"];
        let mut mesh = Mesh {
            name: String::new(),
            block: 0,
            positions: vec![[0.0; 3]; case["verts"].as_u64().unwrap() as usize].into(),
            edges: ints(&before["edges"]).as_chunks().0.to_vec().into(),
            face_offsets: ints(&before["faces"]).into(),
            corner_verts: ints(&before["corner_verts"]).into(),
            corner_edges: ints(&before["corner_edges"]).into(),
            sharp_faces: None,
            material_indices: None,
            materials: Vec::new(),
            sharp_edges: None,
            custom_normals: None,
            format: MeshFormat::Attributes,
        };
        let mut attributes = AttributeStorage::default();
        for (i, domain) in domains.into_iter().enumerate() {
            let data = AttrData::Array(AttrValues::Int32(ints(&before["number"][i]).into()));
            attributes.add(Attribute { name: format!("{domain:?}"), domain, data });
        }
        let errors = validate(&mut mesh, &mut attributes, false);
        let after = &case["after"];
        let mut got = vec![
            ("edges", mesh.edges.as_flattened().to_vec(), &after["edges"]),
            ("faces", mesh.face_offsets.to_vec(), &after["faces"]),
            ("corners' vertices", mesh.corner_verts.to_vec(), &after["corner_verts"]),
            ("corners' edges", mesh.corner_edges.to_vec(), &after["corner_edges"]),
            ("result", vec![i32::from(!errors.is_empty())], &case["changed"]),
        ];
        for (i, domain) in domains.into_iter().enumerate() {
            let Some(AttrValues::Int32(v)) = attributes.lookup(&format!("{domain:?}")).map(|a| a.data.values()) else {
                panic!("the numbers are gone")
            };
            got.push(("attributes", v.to_vec(), &after["number"][i]));
        }
        for (what, got, want) in got {
            let want = want.as_bool().map_or_else(|| ints(want), |b| vec![i32::from(b)]);
            total += 1;
            if got != want {
                differing += 1;
                println!("mesh {n}: other {what}: {got:?} want {want:?}; {errors:?}");
            }
        }
        assert!(is_valid(&mesh), "{n}");
    }
    println!("repairs: {differing} of {total} answers differ from the original's");
    assert_eq!((differing, total), (0, 480));
}

/// What uses what, as the topology nodes say it.
#[test]
fn maps_are_the_originals() {
    let expect: Value = serde_json::from_str(&std::fs::read_to_string(data("v503_topology.json")).unwrap()).unwrap();
    let fnv = |numbers: &mut dyn Iterator<Item = i32>| {
        let mix = |h: u64, n: i32| (h ^ u64::from(n.cast_unsigned())).wrapping_mul(0x100_0000_01b3);
        format!("{:016x}", numbers.fold(0xcbf2_9ce4_8422_2325, mix))
    };
    let (mut meshes, mut total, mut differing) = (0, 0, 0);
    for name in ["v503_ngons", "v503_scene", "v503_normals"] {
        let file = BlendFile::open(data(&format!("{name}.blend"))).unwrap();
        for b in file.ids(*b"ME") {
            let mesh = Mesh::read(b).unwrap();
            let called = format!("{name}/{}", mesh.name);
            let want = &expect["meshes"][&called];
            let faces = mesh.corner_to_face_map();
            let mut answers =
                vec![("corner_to_face", serde_json::json!([faces.len(), fnv(&mut faces.iter().copied())]))];
            for (what, map, count) in [
                ("vert_to_corner", mesh.vert_to_corner_map(), mesh.positions.len()),
                ("vert_to_edge", mesh.vert_to_edge_map(), mesh.positions.len()),
                ("edge_to_corner", mesh.edge_to_corner_map(), mesh.edges.len()),
            ] {
                let all = (0..count).map(|i| map.group(i));
                let size = all.clone().map(<[i32]>::len).sum::<usize>();
                let counts = fnv(&mut all.clone().map(|g| g.len() as i32));
                answers.push((what, serde_json::json!([size, fnv(&mut all.flatten().copied()), counts])));
            }
            meshes += 1;
            for (what, got) in answers {
                total += 1;
                if got != want[what] {
                    differing += 1;
                    println!("{called} {what}: {got}, want {}", want[what]);
                }
            }
        }
    }
    println!("maps: {differing} of {total} differ in {meshes} meshes");
    assert!(total >= 40, "{total}");
    assert_eq!(differing, 0);
}

/// Hiding what is or isn't selected in the paint modes, three times in a row.
#[test]
fn hiding_is_passed_on_as_the_original_does() {
    const LAYERS: [(&str, AttrDomain); 6] = [
        (".hide_vert", AttrDomain::Point),
        (".hide_edge", AttrDomain::Edge),
        (".hide_poly", AttrDomain::Face),
        (".select_vert", AttrDomain::Point),
        (".select_edge", AttrDomain::Edge),
        (".select_poly", AttrDomain::Face),
    ];
    let expect: Value = serde_json::from_str(&std::fs::read_to_string(data("v503_topology.json")).unwrap()).unwrap();
    let flags = |v: &Value| v.as_str().map(|s| s.bytes().map(|b| u8::from(b == b'1')).collect::<Vec<u8>>());
    let (mut total, mut differing) = (0, 0);
    for (n, case) in expect["hiding"].as_array().unwrap().iter().enumerate() {
        let faces: Vec<Vec<i32>> = serde_json::from_value(case["faces"].clone()).unwrap();
        let mut offsets = vec![0];
        faces.iter().for_each(|f| offsets.push(offsets[offsets.len() - 1] + f.len() as i32));
        let edges: Vec<[i32; 2]> = serde_json::from_value(case["edges"].clone()).unwrap();
        let corner_edges: Vec<i32> = serde_json::from_value(case["corner_edges"].clone()).unwrap();
        let mesh = Mesh {
            name: String::new(),
            block: 0,
            positions: vec![[0.0; 3]; case["verts"].as_u64().unwrap() as usize].into(),
            edges: edges.into(),
            face_offsets: offsets.into(),
            corner_verts: faces.concat().into(),
            corner_edges: corner_edges.into(),
            sharp_faces: None,
            material_indices: None,
            materials: Vec::new(),
            sharp_edges: None,
            custom_normals: None,
            format: MeshFormat::Attributes,
        };
        let by_vertex = case["by_vertex"].as_bool().unwrap();
        for (k, step) in case["steps"].as_array().unwrap().iter().enumerate() {
            let before = &step["before"];
            let mut attributes = AttributeStorage::default();
            let set = |attributes: &mut AttributeStorage<'_>, name: &str, domain, values: Vec<u8>| {
                attributes.remove(name);
                let data = AttrData::Array(AttrValues::Bool(values.into()));
                attributes.add(Attribute { name: name.into(), domain, data });
            };
            for (name, domain) in LAYERS {
                if let Some(values) = flags(&before[name]) {
                    set(&mut attributes, name, domain, values);
                }
            }
            // `paintvert_hide` and `paintface_hide`.
            let ((hide_name, domain), (select_name, _)) =
                if by_vertex { (LAYERS[0], LAYERS[3]) } else { (LAYERS[2], LAYERS[5]) };
            let mut select = flags(&before[select_name]).unwrap();
            let mut hide = flags(&before[hide_name]).unwrap_or(vec![0; select.len()]);
            let unselected = step["unselected"].as_bool().unwrap();
            for (hide, select) in hide.iter_mut().zip(&mut select) {
                if (*select == 0) == unselected {
                    *hide = 1;
                }
                if *hide == 1 {
                    *select = 0;
                }
            }
            set(&mut attributes, hide_name, domain, hide);
            set(&mut attributes, select_name, domain, select);
            if by_vertex {
                hide_vert_flush(&mesh, &mut attributes);
                select_vert_flush(&mesh, &mut attributes);
            } else {
                hide_face_flush(&mesh, &mut attributes);
                select_face_flush(&mesh, &mut attributes);
            }
            for (i, (name, _)) in LAYERS.into_iter().enumerate() {
                let got = attributes.lookup(name).map(|a| match a.data.values() {
                    AttrValues::Bool(v) => v.to_vec(),
                    _ => panic!("{name} isn't of booleans"),
                });
                let mut want = flags(&step["after"][name]);
                // Hidden edges and faces of a selection it just made have whatever was in memory.
                if by_vertex
                    && i > 3
                    && before[name].is_null()
                    && let (Some(want), Some(got)) = (&mut want, &got)
                    && let Some(hidden) = flags(&step["after"][LAYERS[i - 3].0])
                {
                    (0..want.len()).filter(|&i| hidden[i] == 1).for_each(|i| want[i] = got[i]);
                }
                total += 1;
                if got != want {
                    differing += 1;
                    println!("mesh {n} step {k} {name}: {got:?}, want {want:?}");
                }
            }
        }
    }
    println!("hiding: {differing} of {total} layers differ");
    assert_eq!((differing, total), (0, 864));
}
