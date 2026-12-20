// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Timings of the base library and the mesh groundwork, beside `tools/blenlib_bench.py`, which times
//! the same work in the original:
//!
//! `cargo run --release -p blendercraft-blenkernel --example base_bench -- FILE.blend [RUNS] [OUT_DIR]`
//!
//! Times are medians in milliseconds, on all threads and on one. With `OUT_DIR` the biggest mesh's
//! normals and triangles are written there as raw numbers, to compare with the original's.

use blenkernel::mesh_geometry::mesh_geometry;
use blenkernel::mesh_normals::{face_normals, vert_normals_gathered};
use blenkernel::mesh_tessellate::corner_tris;
use blenkernel::{Mesh, mesh_normals};
use blenlib::kdopbvh::{BVHTree, BVHTreeNearest, BVHTreeRayHit};
use blenlib::kdtree::KDTree;
use blenlib::math_geom::{closest_on_tri_to_point_v3, isect_ray_tri_watertight_v3};
use blenlib::math_vector::{len_squared_v3v3, normalize_v3, sub_v3};
use blenloader::BlendFile;
use std::hint::black_box;
use std::time::Instant;

fn median(runs: usize, mut f: impl FnMut()) -> f64 {
    let mut t: Vec<f64> = (0..runs)
        .map(|_| {
            let start = Instant::now();
            f();
            start.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    t.sort_by(f64::total_cmp);
    t.get(t.len() / 2).copied().unwrap_or(f64::NAN)
}

fn row(name: &str, runs: usize, one: &rayon::ThreadPool, f: impl Fn() + Sync) {
    let all = median(runs, &f);
    let single = one.install(|| median(runs, &f));
    println!("BASE {name}: {all:.2} {single:.2}");
}

/// The points the original's side uses too.
struct Lcg(u32);

impl Lcg {
    fn point(&mut self) -> [f32; 3] {
        std::array::from_fn(|_| {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((self.0 >> 8) % (1 << 20)) as f32 / (1 << 20) as f32
        })
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).ok_or("usage: base_bench FILE.blend [RUNS] [OUT_DIR]")?;
    let runs = args.get(2).and_then(|r| r.parse().ok()).unwrap_or(5);
    let one = rayon::ThreadPoolBuilder::new().num_threads(1).build()?;
    let file = BlendFile::open(path)?;
    let meshes: Vec<Mesh<'_>> = file.ids(*b"ME").filter_map(|b| Mesh::read(b).ok()).collect();
    println!("{path}: {} meshes, {} threads", meshes.len(), rayon::current_num_threads());

    row("normals + triangles", runs, &one, || meshes.iter().for_each(|m| drop(black_box(mesh_geometry(m, true)))));
    row("normals + triangles, vertex by vertex", runs, &one, || {
        for m in &meshes {
            let faces = face_normals(m);
            black_box(vert_normals_gathered(m, &faces));
            black_box(corner_tris(m, &faces));
        }
    });
    row("face normals", runs, &one, || meshes.iter().for_each(|m| drop(black_box(face_normals(m)))));
    row("vertex normals", runs, &one, || {
        meshes.iter().for_each(|m| drop(black_box(mesh_normals::vert_normals(m))));
    });
    row("bounds", runs, &one, || meshes.iter().for_each(|m| assert!(black_box(m.bounds_min_max()).is_some())));
    let Some(big) = meshes.iter().max_by_key(|m| m.faces_num()) else { return Ok(()) };
    let g = mesh_geometry(big, true);
    if let Some(dir) = args.get(3) {
        std::fs::write(format!("{dir}/face_normals.ours"), bytemuck::cast_slice(&g.face_normals))?;
        std::fs::write(format!("{dir}/vert_normals.ours"), bytemuck::cast_slice(&g.vert_normals))?;
        std::fs::write(format!("{dir}/corner_tris.ours"), bytemuck::cast_slice(&g.corner_tris))?;
    }

    let at = |c: u32| {
        let v = big.corner_verts.get(c as usize).copied().unwrap_or(0);
        big.position(v)
    };
    let tris: Vec<[[f32; 3]; 3]> = g.corner_tris.iter().map(|t| t.map(at)).collect();
    let build = || {
        let mut tree = BVHTree::<6>::new(tris.len(), 0.0, 4);
        tris.iter().enumerate().for_each(|(i, t)| tree.insert(i as i32, t));
        tree.balance();
        tree
    };
    row("BVH tree of the biggest mesh", runs.min(3), &one, || drop(black_box(build())));
    let tree = build();
    let (min, max) = tree.bounding_box();
    let inside = |p: [f32; 3]| {
        [0, 1, 2].map(|k: usize| {
            let (a, b) = (min.get(k).copied().unwrap_or(0.0), max.get(k).copied().unwrap_or(0.0));
            a + (b - a) * p.get(k).copied().unwrap_or(0.0)
        })
    };
    let mut lcg = Lcg(9);
    let queries: Vec<([f32; 3], [f32; 3])> = (0..100_000).map(|_| (inside(lcg.point()), inside(lcg.point()))).collect();
    type Query = ([f32; 3], [f32; 3]);
    let each = |f: &(dyn Fn(&Query) -> i32 + Sync)| {
        use rayon::prelude::*;
        black_box(queries.par_iter().map(f).filter(|&i| i != -1).count());
    };
    row("100,000 rays", runs, &one, || {
        each(&|&(a, b)| {
            let mut hit = BVHTreeRayHit::default();
            tree.ray_cast(a, normalize_v3(sub_v3(b, a)).0, 0.0, &mut hit, |i, ray, hit| {
                let Some(&[a, b, c]) = tris.get(i as usize) else { return };
                if let Some((dist, _)) = isect_ray_tri_watertight_v3(ray.origin, &ray.isect_precalc, a, b, c)
                    && dist < hit.dist
                {
                    (hit.index, hit.dist) = (i, dist);
                }
            })
        });
    });
    row("100,000 nearest points", runs, &one, || {
        each(&|&(a, _)| {
            let mut nearest = BVHTreeNearest::default();
            tree.find_nearest(a, &mut nearest, |i, co, near| {
                let Some(&[a, b, c]) = tris.get(i as usize) else { return };
                let dist_sq = len_squared_v3v3(co, closest_on_tri_to_point_v3(co, a, b, c).0);
                if dist_sq < near.dist_sq {
                    (near.index, near.dist_sq) = (i, dist_sq);
                }
            })
        });
    });

    let mut lcg = Lcg(5);
    let points: Vec<[f32; 3]> = (0..1_000_000).map(|_| lcg.point()).collect();
    let mut unsorted = KDTree::new(points.len());
    points.iter().enumerate().for_each(|(i, &p)| unsorted.insert(i as i32, p));
    let copy = median(runs, || drop(black_box(unsorted.clone())));
    row("kd-tree balance, 1,000,000 points (and a copy)", runs, &one, || {
        let mut t = unsorted.clone();
        t.balance();
        black_box(t);
    });
    println!("BASE (the copy): {copy:.2} {copy:.2}");
    let kd = KDTree::from_points(&points);
    let spots: Vec<[f32; 3]> = (0..100_000).map(|_| lcg.point()).collect();
    row("kd-tree, 100,000 nearest", runs, &one, || {
        use rayon::prelude::*;
        black_box(spots.par_iter().filter_map(|&s| kd.find_nearest(s)).map(|n| i64::from(n.index)).sum::<i64>());
    });
    Ok(())
}
