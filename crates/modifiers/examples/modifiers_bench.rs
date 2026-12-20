// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How long the modifiers take, on the same sheets as `tools/modifiers_reference.py ... times`:
//!
//!     cargo run --release -p rustblender-modifiers --example modifiers_bench -- 100000 4000000
//!
//! With `RAYON_NUM_THREADS=1` on one thread, with `MOD_TYPES=NAME,NAME` only some. The best of three, in
//! milliseconds.

// A tool, not a part of the program: it may stop when something is wrong.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use blenkernel::mesh_calc_edges::calc_edges;
use blenlib::offset_indices::OffsetIndices;
use blenlib::rand::RandomNumberGenerator;
use bmesh::MeshData;
use modifiers::dna_modifier_types::*;
use modifiers::{Modifier, ModifierEvalContext, Object};
use std::collections::HashMap;
use std::time::Instant;

/// A sheet of `n` by `n` quads, not quite flat.
fn sheet(n: usize) -> MeshData {
    let mut rng = RandomNumberGenerator::new(1);
    let mut jitter = |scale: f32| (rng.get_f32() * 2.0 - 1.0) * 0.1 * scale;
    let w = n + 1;
    let mut mesh = MeshData::default();
    for y in 0..w {
        for x in 0..w {
            let co = [x as f32 + jitter(1.0), y as f32 + jitter(1.0), jitter(2.0)];
            // The first column is exactly where a mirror merges it.
            mesh.positions.push(if x == 0 { [0.0, co[1], co[2]] } else { co });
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

/// The same with vertices of their own for each face, as many files have it.
fn split_sheet(n: usize) -> MeshData {
    let whole = sheet(n);
    let mut mesh = MeshData {
        positions: whole.corner_verts.iter().map(|&v| whole.positions[v as usize]).collect(),
        corner_verts: (0..whole.corner_verts.len() as i32).collect(),
        face_offsets: whole.face_offsets,
        ..MeshData::default()
    };
    let edges = calc_edges(OffsetIndices::new(&mesh.face_offsets), &mesh.corner_verts, &[], false);
    mesh.edges = edges.edges;
    mesh.corner_edges = edges.corner_edges;
    mesh
}

/// A modifier by its name, its type and what is set.
type Case = (&'static str, i32, fn(&mut Modifier));

fn main() {
    let stack: [Case; 16] = [
        ("MIRROR", eModifierType_Mirror, |_| {}),
        ("ARRAY", eModifierType_Array, |_| {}),
        ("ARRAY use_merge_vertices=True", eModifierType_Array, |m| {
            if let Modifier::Array(m) = m {
                m.flags |= MOD_ARR_MERGE;
            }
        }),
        ("WELD", eModifierType_Weld, |_| {}),
        ("WELD merge_threshold=0.5", eModifierType_Weld, |m| {
            if let Modifier::Weld(m) = m {
                m.merge_dist = 0.5;
            }
        }),
        ("WELD of split faces", eModifierType_Weld, |_| {}),
        ("TRIANGULATE", eModifierType_Triangulate, |_| {}),
        ("SMOOTH iterations=5", eModifierType_Smooth, |m| {
            if let Modifier::Smooth(m) = m {
                m.repeat = 5;
            }
        }),
        ("CAST", eModifierType_Cast, |_| {}),
        ("SIMPLE_DEFORM", eModifierType_SimpleDeform, |_| {}),
        ("DISPLACE", eModifierType_Displace, |_| {}),
        ("EDGE_SPLIT", eModifierType_EdgeSplit, |_| {}),
        ("BEVEL limit_method=NONE", eModifierType_Bevel, |m| {
            if let Modifier::Bevel(m) = m {
                m.lim_flags = 0;
            }
        }),
        ("SUBSURF levels=1", eModifierType_Subsurf, |_| {}),
        ("SUBSURF levels=2", eModifierType_Subsurf, |m| {
            if let Modifier::Subsurf(m) = m {
                m.levels = 2;
            }
        }),
        ("SUBSURF levels=1 use_limit_surface=False", eModifierType_Subsurf, |m| {
            if let Modifier::Subsurf(m) = m {
                m.flags |= eSubsurfModifierFlag_UseRecursiveSubdivision;
            }
        }),
    ];
    let only = std::env::var("MOD_TYPES").unwrap_or_default();
    let sizes: Vec<usize> = std::env::args().skip(1).map(|a| a.parse().unwrap()).collect();
    let (object, objects) = (Object::default(), HashMap::new());
    let ctx = ModifierEvalContext::new(&object, &objects);
    for verts in if sizes.is_empty() { vec![100_000] } else { sizes } {
        let mesh = sheet((verts as f64).sqrt() as usize - 1);
        println!("{} vertices, {} threads", mesh.positions.len(), rayon::current_num_threads());
        for (name, kind, set) in &stack {
            // These go through an edit mesh, which is timed by itself.
            if verts > 1_000_000
                && ([eModifierType_Triangulate, eModifierType_EdgeSplit, eModifierType_Bevel].contains(kind)
                    || name.contains("levels=2"))
            {
                continue;
            }
            if !only.is_empty() && !only.split(',').any(|o| name.split(' ').next() == Some(o)) {
                continue;
            }
            let mut md = Modifier::new(*kind).unwrap();
            set(&mut md);
            let split = name.ends_with("split faces").then(|| split_sheet((verts as f64 / 4.0).sqrt() as usize - 1));
            let mesh = split.as_ref().unwrap_or(&mesh);
            let mut best = f64::MAX;
            for _ in 0..3 {
                let input = mesh.clone();
                let start = Instant::now();
                let out = md.apply(&ctx, input);
                best = best.min(start.elapsed().as_secs_f64());
                drop(out);
            }
            println!("  {name}: {:.1} ms", best * 1000.0);
        }
    }
}
