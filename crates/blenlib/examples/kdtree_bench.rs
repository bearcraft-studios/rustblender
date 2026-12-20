// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How long the two kd-trees take to build and to search: `cargo run --release --example kdtree_bench`. The original's
//! side is `tools/kdtree_bench.py`.

use blenlib::kdtree::KDTree;
use blenlib::kdtree_new::KDTreeNew;
use rayon::prelude::*;
use std::hint::black_box;
use std::time::Instant;

/// The best of a few runs, in milliseconds.
fn time<T>(what: &str, mut f: impl FnMut() -> T) {
    let one = |_| {
        let start = Instant::now();
        black_box(f());
        start.elapsed().as_secs_f64() * 1e3
    };
    let best = (0..4).map(one).fold(f64::MAX, f64::min);
    println!("{what}: {best:.1} ms");
}

fn main() {
    for side in [100_i32, 1000, 2000] {
        // A bumpy square, like a mesh.
        let co = |i: i32| {
            let (x, y) = ((i % side) as f32, (i / side) as f32);
            [x, y, (x * 0.1).sin() * (y * 0.13).cos()]
        };
        let points: Vec<[f32; 3]> = (0..side * side).into_par_iter().map(co).collect();
        let order: Vec<i32> = (0..side * side).collect();
        println!("{} points", points.len());
        time("  build", || KDTreeNew::new(&points));
        let tree = KDTreeNew::new(&points);
        // As "Merge by Distance" does it: the points as the tree has them, which is faster.
        let near_order: Vec<i32> = tree.tree_indices().collect();
        for (what, distance) in [("nothing to merge, near", 0.001), ("nothing to merge, wide", 0.99), ("merging", 1.5)]
        {
            time(&format!("  {what}"), || tree.calc_duplicates(distance, &order, &mut vec![-1; points.len()]));
        }
        time("  merging, in the tree's order", || tree.calc_duplicates(1.5, &near_order, &mut vec![-1; points.len()]));
        // Points near each other ask one after another, which finds more of the tree in the caches.
        time("  nearest other of each", || {
            let near = |&i: &i32| {
                let position = points.get(i as usize)?;
                tree.find_nearest_filtered(position, |other| other != i).map(|n| n.index)
            };
            near_order.par_iter().map(near).collect::<Vec<Option<i32>>>()
        });
        if side <= 1000 {
            time("  the older tree, built", || {
                let mut tree = KDTree::<3>::new(points.len());
                order.iter().zip(&points).for_each(|(&i, &co)| tree.insert(i, co));
                tree.balance();
                tree
            });
        }
    }
}
