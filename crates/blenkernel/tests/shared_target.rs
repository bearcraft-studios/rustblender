// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! A mesh that many objects read from (the target of their Shrinkwrap constraints) on the threads of one pool: what it
//! works out at the first use is worked out once, and nobody waits for it for ever.

// `clippy.toml` lets tests unwrap and index; these are their helpers.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use blenkernel::mesh::MeshFormat;
use blenkernel::object_eval::EvalMesh;
use blenkernel::{Mesh, mesh_normals};
use blenlib::threading::isolate_task;
use rayon::ThreadPoolBuilder;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

/// Fails when `f` isn't done in a minute.
fn in_time(f: impl FnOnce() + Send + 'static) {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        f();
        tx.send(()).unwrap();
    });
    rx.recv_timeout(Duration::from_secs(60)).expect("it hangs");
}

/// A wavy grid of `n` times `n` quads.
fn grid(n: i32) -> Mesh<'static> {
    let vert = |x: i32, y: i32| y * (n + 1) + x;
    let along = |x: i32, y: i32| y * n + x;
    let up = |x: i32, y: i32| (n + 1) * n + y * (n + 1) + x;
    let points = (0..=n)
        .flat_map(|y| (0..=n).map(move |x| [x as f32, y as f32, (x as f32 * 0.7).sin() + (y * y) as f32 * 0.01]));
    let mut edges: Vec<[i32; 2]> = Vec::new();
    edges.extend((0..=n).flat_map(|y| (0..n).map(move |x| [vert(x, y), vert(x + 1, y)])));
    edges.extend((0..n).flat_map(|y| (0..=n).map(move |x| [vert(x, y), vert(x, y + 1)])));
    let quads = || (0..n).flat_map(|y| (0..n).map(move |x| (x, y)));
    let verts = quads().flat_map(|(x, y)| [vert(x, y), vert(x + 1, y), vert(x + 1, y + 1), vert(x, y + 1)]);
    let sides = quads().flat_map(|(x, y)| [along(x, y), up(x + 1, y), along(x, y + 1), up(x, y)]);
    Mesh {
        name: String::new(),
        block: 0,
        positions: points.collect::<Vec<_>>().into(),
        edges: edges.into(),
        face_offsets: (0..=n * n).map(|f| f * 4).collect::<Vec<_>>().into(),
        corner_verts: verts.collect::<Vec<_>>().into(),
        corner_edges: sides.collect::<Vec<_>>().into(),
        sharp_faces: None,
        material_indices: None,
        materials: Vec::new(),
        sharp_edges: None,
        custom_normals: None,
        format: MeshFormat::Attributes,
    }
}

/// What a Shrinkwrap constraint asks its target for.
fn ask(mesh: &EvalMesh<'_>) -> (usize, i32) {
    (mesh.surface().tris_num(), mesh.vert_tree().find_nearest_box([1.0, 1.0, 0.0]).index)
}

#[test]
fn objects_share_a_target() {
    in_time(|| {
        let mesh = grid(70);
        let normals = mesh_normals::vert_normals(&mesh);
        let alone = ask(&EvalMesh::new(mesh.clone()));
        for threads in [2, 4, 8] {
            let pool = ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
            for _ in 0..100 {
                let shared = EvalMesh::new(mesh.clone());
                pool.scope(|s| {
                    for _ in 0..64 {
                        s.spawn(|_| assert_eq!(ask(&shared), alone));
                    }
                });
                assert_eq!(shared.vert_normals(), normals);
            }
        }
    });
}

/// With every thread of the common pool at a standstill, as when all wait for the value: a small mesh needs none of
/// them, a big one gets along with the isolated ones.
#[test]
fn values_need_no_thread_of_the_pool() {
    ThreadPoolBuilder::new().num_threads(1).build_global().unwrap();
    let (stop, wait) = channel::<()>();
    rayon::spawn(move || assert!(wait.recv().is_err()));
    in_time(|| {
        // 16 * 16 * 4 corners are the most that stay on this thread.
        for n in [1, 5, 16, 17, 70, 200] {
            let tris = usize::try_from(n * n * 2).unwrap();
            assert_eq!(ask(&EvalMesh::new(grid(n))).0, tris);
        }
    });
    drop(stop);
}

/// What the isolation costs: `cargo test --release ... -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement"]
fn cost_of_a_big_shared_target() {
    let pool = ThreadPoolBuilder::new().build().unwrap();
    let ms = |t: Instant| t.elapsed().as_secs_f64() * 1e3;
    let best = |f: &dyn Fn() -> f64| (0..7).map(|_| f()).fold(f64::MAX, f64::min);
    let empty = best(&|| {
        let t = Instant::now();
        (0..200).for_each(|_| isolate_task(|| ()));
        ms(t) / 200.0
    });
    println!("an empty isolated task: {:.1} us", empty * 1e3);
    for n in [20, 70, 300, 1000] {
        let mesh = grid(n);
        let one = best(&|| {
            let shared = EvalMesh::new(mesh.clone());
            let t = Instant::now();
            pool.install(|| ask(&shared));
            ms(t)
        });
        println!("{n} x {n} quads, one object: {one:.3} ms");
        let many = best(&|| {
            let shared = EvalMesh::new(mesh.clone());
            let t = Instant::now();
            pool.scope(|s| (0..1000).for_each(|_| s.spawn(|_| assert!(ask(&shared).0 > 0))));
            ms(t)
        });
        println!("{n} x {n} quads, 1000 objects: {many:.3} ms");
    }
}
