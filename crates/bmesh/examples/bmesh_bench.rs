// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How long the big steps of mesh editing take, on the same sheets as
//! `tools/bmesh_reference.py ... times`:
//!
//!     cargo run --release -p rustblender-bmesh --example bmesh_bench -- 100000 4000000
//!
//! With `RAYON_NUM_THREADS=1` on one thread. The best of three, in milliseconds; over a million vertices
//! once, and only what fits memory.

// A tool, not a part of the program: it may stop when something is wrong.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use blenkernel::mesh_calc_edges::calc_edges;
use blenlib::offset_indices::OffsetIndices;
use blenlib::rand::RandomNumberGenerator;
use bmesh::bmesh_class::{BM_EDGE, BM_FACE, BM_VERT, BMesh};
use bmesh::bmesh_operators::Slots;
use bmesh::{FromMeshParams, MeshData};
use std::time::Instant;

/// A sheet of `n` by `n` quads, not quite flat.
fn sheet(n: usize) -> MeshData {
    let mut rng = RandomNumberGenerator::new(1);
    let mut jitter = |scale: f32| (rng.get_f32() * 2.0 - 1.0) * 0.1 * scale;
    let w = n + 1;
    let mut mesh = MeshData::default();
    for y in 0..w {
        for x in 0..w {
            mesh.positions.push([x as f32 + jitter(1.0), y as f32 + jitter(1.0), jitter(2.0)]);
        }
    }
    let id = |x: usize, y: usize| (y * w + x) as i32;
    for y in 0..n {
        for x in 0..n {
            mesh.corner_verts.extend([id(x, y), id(x + 1, y), id(x + 1, y + 1), id(x, y + 1)]);
        }
    }
    mesh.face_offsets = (0..=n * n).map(|f| (f * 4) as i32).collect();
    let edges = calc_edges(OffsetIndices::new(&mesh.face_offsets), &mesh.corner_verts, &[], false);
    mesh.edges = edges.edges;
    mesh.corner_edges = edges.corner_edges;
    mesh
}

fn best<T>(name: &str, runs: usize, mut setup: impl FnMut() -> T, mut work: impl FnMut(&mut T)) {
    let mut best = f64::MAX;
    for _ in 0..runs {
        let mut x = setup();
        let start = Instant::now();
        work(&mut x);
        best = best.min(start.elapsed().as_secs_f64());
    }
    println!("  {name}: {:.1} ms", best * 1000.0);
}

fn main() {
    let sizes: Vec<usize> = std::env::args().skip(1).map(|a| a.parse().unwrap()).collect();
    for verts in if sizes.is_empty() { vec![100_000] } else { sizes } {
        let n = (verts as f64).sqrt().round() as usize - 1;
        let mesh = sheet(n);
        println!("{} vertices, {} threads", mesh.positions.len(), rayon::current_num_threads());
        let is_big = verts > 1_000_000;
        // With BMESH_OPS=NAME,NAME only some.
        let only = std::env::var("BMESH_OPS").unwrap_or_default();
        let is_wanted = |name: &str| only.is_empty() || only.split(',').any(|o| o == name);
        let runs = if is_big { 1 } else { 3 };
        let loaded = || {
            let mut bm = BMesh::default();
            bm.selectmode = 1;
            bm.from_mesh(&mesh, &FromMeshParams::default()).unwrap();
            bm
        };
        if is_wanted("from_mesh") {
            best("from_mesh", runs, BMesh::default, |bm| bm.from_mesh(&mesh, &FromMeshParams::default()).unwrap());
        }
        if is_wanted("to_mesh") {
            best("to_mesh", runs, loaded, |bm| {
                bm.to_mesh();
            });
        }
        if is_wanted("copy") {
            best("copy", runs, loaded, |bm| {
                bm.copy();
            });
        }
        if is_wanted("normal_update") {
            best("normal_update", runs, loaded, BMesh::normals_update);
        }
        let op = |name: &str, slot: &str, htype: u8, set: &dyn Fn(&mut Slots, &BMesh)| {
            if !is_wanted(name) {
                return;
            }
            best(name, runs, loaded, |bm| {
                let elems = bm.elems_all(htype);
                let mut op = bmesh::BMOperator::new(name).unwrap();
                op.slots_in.set_elems(slot, elems);
                set(&mut op.slots_in, bm);
                bm.op_exec(&mut op);
            });
        };
        let all = BM_VERT | BM_EDGE | BM_FACE;
        op("triangulate", "faces", BM_FACE, &|_, _| {});
        op("remove_doubles", "verts", BM_VERT, &|s, _| s.set_float("dist", 0.0001));
        op("recalc_face_normals", "faces", BM_FACE, &|_, _| {});
        if is_big {
            continue;
        }
        op("duplicate", "geom", all, &|_, _| {});
        op("extrude_face_region", "geom", all, &|_, _| {});
        op("dissolve_limit", "verts", BM_VERT, &|s, bm| {
            s.set_elems("edges", bm.elems_all(BM_EDGE));
            s.set_float("angle_limit", 0.1);
        });
        op("subdivide_edges", "edges", BM_EDGE, &|s, _| {
            s.set_int("cuts", 1);
            s.set_bool("use_grid_fill", true);
        });
        op("inset_individual", "faces", BM_FACE, &|s, _| s.set_float("thickness", 0.1));
        op("bevel", "geom", BM_EDGE, &|s, _| {
            s.set_float("offset", 0.1);
            s.set_int("segments", 1);
            s.set_float("profile", 0.5);
            s.set_enum("affect", "EDGES");
            s.set_int("material", -1);
        });
    }
}
