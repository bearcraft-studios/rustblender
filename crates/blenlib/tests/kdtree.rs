// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The newer kd-tree against geometry nodes of Blender 5.3.1 (`tests/data/v503_neighbors.json`, made by
//! `tools/blenlib_reference.py ... neighbors`): which of equally near points is found, and which of merged points
//! stays, follow from how the tree is built.

// `clippy.toml` lets tests unwrap and index; these are their helpers.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use blenlib::kdtree_new::KDTreeNew;
use rayon::prelude::*;
use serde_json::{Value, json};

/// What `neighbor_checks` makes.
fn points(name: &str) -> Vec<[f32; 3]> {
    let (count, place): (i64, fn(i64, i64) -> f64) = match name {
        "scattered" => (20000, |i, k| ((i * 7919 + k * k * 31 + k * i * 104_729) % 20011) as f64 / 997.0),
        "grid" => (32000, |i, k| [i % 40, i / 40 % 40, i / 1600][k as usize] as f64 * 0.25),
        "heaps" => (12000, |i, k| (i * (k + 3) % 60) as f64 * 1.5 + (i * i * (k + 7) % 977) as f64 / 1954.0),
        "line" => (9000, |i, k| if k > 0 { 0.5 } else { (i * 37 % 4500) as f64 / 100.0 }),
        "one place" => (300, |_, _| 2.0),
        "few" => (40, |i, k| ((i * i * 13 + k * 29) % 41) as f64 / 4.0),
        "many" => (600_000, |i, k| match k {
            0 => (i % 1000) as f64 * 0.25,
            1 => (i / 1000) as f64 * 0.25,
            _ => (i * 7919 % 11) as f64 / 40.0,
        }),
        _ => panic!("{name}"),
    };
    (0..count).map(|i| [0, 1, 2].map(|k| place(i, k) as f32)).collect()
}

fn digest(values: &[i32]) -> Value {
    let mix = |h: u64, n: &i32| (h ^ u64::from(n.cast_unsigned())).wrapping_mul(0x100_0000_01b3);
    json!([values.len(), format!("{:016x}", values.iter().fold(0xcbf2_9ce4_8422_2325, mix))])
}

#[test]
fn neighbors_are_the_originals() {
    let path = format!("{}/../../tests/data/v503_neighbors.json", env!("CARGO_MANIFEST_DIR"));
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let (mut total, mut differing) = (0, 0);
    for (name, want) in file["points"].as_object().unwrap() {
        let points = points(name);
        let tree = KDTreeNew::new(&points);
        let distance = want["distance"].as_f64().unwrap() as f32;
        // "Index of Nearest".
        let near = |(i, p): (usize, &[f32; 3])| tree.find_nearest_filtered(p, |other| other != i as i32).unwrap().index;
        let nearest: Vec<i32> = points.par_iter().enumerate().map(near).collect();
        // "Cluster by Distance", which visits the points by their numbers, and "Merge by Distance" of points, which
        // visits them as the tree has them.
        let merged = |order: Vec<i32>| {
            let mut into = vec![-1; points.len()];
            tree.calc_duplicates(distance, &order, &mut into);
            into.iter().enumerate().map(|(i, &t)| if t == -1 { i as i32 } else { t }).collect::<Vec<i32>>()
        };
        let cluster = merged((0..points.len() as i32).collect());
        // The first of the points that become one gives its number.
        let mut left = vec![i32::MAX; points.len()];
        for (i, &into) in merged(tree.tree_indices().collect()).iter().enumerate() {
            let first = &mut left[into as usize];
            *first = (*first).min(i as i32);
        }
        left.retain(|&i| i != i32::MAX);
        left.sort_unstable();
        for (what, got) in [("nearest", nearest), ("cluster", cluster), ("left", left)] {
            total += 1;
            if digest(&got) != want[what] {
                differing += 1;
                println!("{name} {what}: {}, want {}", digest(&got), want[what]);
            }
        }
    }
    println!("neighbors: {differing} of {total} arrays differ");
    assert_eq!((total, differing), (21, 0));
}
