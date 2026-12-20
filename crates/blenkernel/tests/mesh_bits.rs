// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Normals and triangles of every test mesh, bit for bit what Blender 5.3.1 computes
//! (`tests/data/v503_*_bits.json`, made by `tools/blenlib_reference.py ... mesh`).

// `clippy.toml` lets tests unwrap and index; these are their helpers.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use blenkernel::Mesh;
use blenkernel::attribute_storage::{AttrDomain, AttrValues};
use blenkernel::mesh_attributes::{adapt_domain, domain_size};
use blenkernel::mesh_calc_edges::calc_edges;
use blenkernel::mesh_geometry::mesh_geometry;
use blenkernel::mesh_normals::vert_normals_gathered;
use blenkernel::mesh_tessellate::corner_tris;
use blenlib::offset_indices::OffsetIndices;
use blenlib::polyfill::{polyfill_2d, project_to_plane};
use blenlib::polyfill_beautify::polyfill_beautify;
use blenloader::BlendFile;
use serde_json::Value;
use std::collections::HashSet;

fn data(name: &str) -> String {
    format!("{}/../../tests/data/{name}", env!("CARGO_MANIFEST_DIR"))
}

/// Numbers of 32 bits written as hexadecimal bytes, in threes.
fn threes(v: &Value) -> Vec<[u32; 3]> {
    let digit = |c: u8| (c as char).to_digit(16).unwrap();
    let hex = v.as_str().unwrap().as_bytes();
    let word = |w: &[u8]| (0..4).fold(0, |x, i| x | (digit(w[2 * i]) << 4 | digit(w[2 * i + 1])) << (8 * i));
    hex.chunks(24).map(|c| [word(&c[..8]), word(&c[8..16]), word(&c[16..])]).collect()
}

fn bits(v: &[[f32; 3]]) -> Vec<[u32; 3]> {
    v.iter().map(|n| n.map(f32::to_bits)).collect()
}

struct Parity {
    total: usize,
    differing: usize,
}

impl Parity {
    fn compare(&mut self, what: &str, got: &[[u32; 3]], want: &[[u32; 3]]) {
        assert_eq!(got.len(), want.len(), "{what}");
        let off: Vec<usize> = (0..got.len()).filter(|&i| got[i] != want[i]).collect();
        self.total += got.len();
        self.differing += off.len();
        if let Some(&i) = off.first() {
            let f = |v: [u32; 3]| v.map(f32::from_bits);
            println!("{what}: {} of {} differ, first {i}: {:?} want {:?}", off.len(), got.len(), f(got[i]), f(want[i]));
        }
    }
}

fn domain(name: &str) -> AttrDomain {
    match name {
        "POINT" => AttrDomain::Point,
        "EDGE" => AttrDomain::Edge,
        "FACE" => AttrDomain::Face,
        _ => AttrDomain::Corner,
    }
}

/// What `domain_checks` of `tools/blenlib_reference.py` stores on a domain.
fn stored_values(kind: &str, size: usize) -> AttrValues<'static> {
    let each = 0..size as i64;
    match kind {
        "INT" => AttrValues::Int32(each.map(|i| (i * i % 17 - 5) as i32).collect::<Vec<_>>().into()),
        "BOOLEAN" => AttrValues::Bool(each.map(|i| u8::from(i * 5 % 7 < 4)).collect::<Vec<_>>().into()),
        _ => {
            let v = |i: i64| [((i * 7 % 11) as f64 / 3.0) as f32, (i as f64 * 0.37) as f32, -i as f32];
            AttrValues::Float3(each.map(v).collect::<Vec<_>>().into())
        }
    }
}

#[test]
fn normals_and_triangles_have_the_originals_bits() {
    let mut p = Parity { total: 0, differing: 0 };
    let (mut beautified, mut domains) = (0, 0);
    for name in ["v503_ngons", "v503_scene", "v503_normals"] {
        let file = BlendFile::open(data(&format!("{name}.blend"))).unwrap();
        let expect: Value =
            serde_json::from_str(&std::fs::read_to_string(data(&format!("{name}_bits.json"))).unwrap()).unwrap();
        for b in file.ids(*b"ME") {
            let mesh = Mesh::read(b).unwrap();
            let want = &expect["meshes"][&mesh.name];
            let ctx = |what: &str| format!("{name} {} {what}", mesh.name);
            let g = mesh_geometry(&mesh, true);
            p.compare(&ctx("face normals"), &bits(&mesh.face_normals()), &threes(&want["face_normals"]));
            let verts = threes(&want["vert_normals"]);
            p.compare(&ctx("vertex normals"), &bits(&mesh.vert_normals()), &verts);
            // Without custom normals these are the true ones, however they are computed.
            if mesh.custom_normals.is_none() {
                p.compare(&ctx("vertex normals, one pass"), &bits(&g.vert_normals), &verts);
                let gathered = vert_normals_gathered(&mesh, &g.face_normals);
                p.compare(&ctx("vertex normals, gathered"), &bits(&gathered), &verts);
            }
            let tris = threes(&want["corner_tris"]);
            p.compare(&ctx("triangles"), &g.corner_tris, &tris);
            p.compare(&ctx("triangles, apart"), &corner_tris(&mesh, &g.face_normals), &tris);
            p.compare(&ctx("corner normals"), &bits(&mesh.corner_normals()), &threes(&want["corner_normals"]));
            // Meshes made from lists of faces: the edges came from them, in this order. (More than 1000
            // faces are done in as many groups as the machine has threads, 8 at most; the file's had 8.)
            let grouped = std::thread::available_parallelism().is_ok_and(|n| n.get() >= 8);
            if ["ngons", "odd"].contains(&mesh.name.as_str()) || (mesh.name == "shuffled" && grouped) {
                let faces = OffsetIndices::new(&mesh.face_offsets);
                let old: &[[i32; 2]] = if mesh.name == "odd" { &[[0, 4]] } else { &[] };
                let e = calc_edges(faces, &mesh.corner_verts, old, true);
                let wide = |v: &[[i32; 2]]| v.iter().map(|&[a, b]| [a as u32, b as u32, 0]).collect::<Vec<_>>();
                p.compare(&ctx("edges"), &wide(&e.edges), &wide(&mesh.edges));
                let one = |v: &[i32]| v.iter().map(|&c| [c as u32, 0, 0]).collect::<Vec<_>>();
                p.compare(&ctx("corner edges"), &one(&e.corner_edges), &one(&mesh.corner_edges));
            }
            for (what, want) in want["domains"].as_object().into_iter().flatten() {
                domains += 1;
                let [kind, from, to] = what.split(' ').collect::<Vec<_>>().try_into().unwrap();
                let (from, to) = (domain(from), domain(to));
                let stored = stored_values(kind, domain_size(&mesh, from));
                let got = adapt_domain(&mesh, &stored, from, to).unwrap();
                let want: Vec<f32> = want.as_array().unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect();
                let got: Vec<f32> = match got {
                    AttrValues::Float3(v) => v.concat(),
                    AttrValues::Int32(v) => v.iter().map(|&i| i as f32).collect(),
                    AttrValues::Bool(v) => v.iter().map(|&b| f32::from(b)).collect(),
                    _ => panic!("{what}"),
                };
                assert_eq!(got.len(), want.len(), "{what}");
                p.total += want.len();
                let off = (0..want.len()).filter(|&i| got[i] != want[i]).count();
                p.differing += off;
                if off > 0 {
                    println!("{} {what}: {off} of {} differ", mesh.name, want.len());
                }
            }
            for item in want["beauty"].as_array().unwrap() {
                beautified += 1;
                let f = item[0].as_u64().unwrap() as usize;
                let cv = &mesh.corner_verts[mesh.face(f)];
                let points: Vec<[f32; 3]> = cv.iter().map(|&v| mesh.position(v)).collect();
                let flat = project_to_plane(&points, g.face_normals[f]);
                let mut tris = Vec::new();
                polyfill_2d(&flat, &mut tris);
                polyfill_beautify(&flat, &mut tris);
                // Which corner a triangle starts at and their order are the mesh code's doing.
                let sorted = |t: [i32; 3]| {
                    let mut t = t;
                    t.sort_unstable();
                    t
                };
                let got: HashSet<[i32; 3]> = tris.iter().map(|t| sorted(t.map(|i| cv[i as usize]))).collect();
                let want: HashSet<[i32; 3]> =
                    serde_json::from_value::<Vec<[i32; 3]>>(item[1].clone()).unwrap().into_iter().map(sorted).collect();
                p.total += 1;
                if got != want {
                    p.differing += 1;
                    println!("{}: face {f} of {} corners beautified to other triangles", mesh.name, cv.len());
                }
            }
        }
    }
    println!("meshes: {} of {} answers differ from the original's bits", p.differing, p.total);
    assert!(beautified > 100 && domains == 2 * 3 * 12);
    assert_eq!(p.differing, 0);
}

/// The original stores folders in every file it saves; this one was saved from a neutral one.
#[test]
fn the_polygon_file_carries_no_user_path() {
    let file = BlendFile::open(data("v503_ngons.blend")).unwrap();
    let needle = b"\\Users\\";
    for (i, _) in file.bytes().windows(needle.len()).enumerate().filter(|(_, w)| w == needle) {
        assert!(file.bytes()[i + needle.len()..].starts_with(b"Public"), "a user folder at byte {i}");
    }
}
