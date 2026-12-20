// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How long curve and surface objects take to become meshes: `cargo run --release --example displist_bench`. The
//! original's side is `tools/displist_bench.py`.

use blenkernel::curve_bevlist::{Curve, CurveShape, Nurb};
use blenkernel::displist::{
    CurveGeometry, CurveObjects, curve_displists, curve_geometry, is_converted_to_mesh, surface_displists,
};
use blenkernel::rig_enums::*;
use bytemuck::Zeroable;
use dna::{BPoint, BezTriple};
use std::hint::black_box;
use std::time::Instant;

fn run(what: &str, cu: &Curve, is_surface: bool) {
    let mut best = f64::MAX;
    let mut sizes = (0, 0);
    for _ in 0..5 {
        let start = Instant::now();
        let lists = if is_surface {
            surface_displists(cu, false)
        } else {
            curve_displists(cu, &CurveObjects::default(), false)
        };
        let geometry = curve_geometry(cu, &lists, is_surface, is_converted_to_mesh(cu, false, false));
        best = best.min(start.elapsed().as_secs_f64() * 1e3);
        if let Some(CurveGeometry::Mesh(mesh)) = black_box(&geometry) {
            sizes = (mesh.positions.len(), mesh.face_offsets.len() - 1);
        }
    }
    println!("{what}: {best:.1} ms, {} vertices, {} faces", sizes.0, sizes.1);
}

fn point(x: f32, y: f32, z: f32) -> BPoint {
    BPoint { vec: [x, y, z, 1.0], radius: 1.0, ..Zeroable::zeroed() }
}

fn main() {
    // Waves beside each other.
    let wave = |k: usize| {
        let bezt = (0..8).map(|i| {
            let (x, y, z) = (i as f32, k as f32 * 0.3, if i % 2 == 0 { 0.5 } else { -0.5 });
            BezTriple { vec: [[x - 0.4, y, z], [x, y, z], [x + 0.4, y, z]], radius: 1.0, ..Zeroable::zeroed() }
        });
        Nurb { kind: CU_BEZIER, pntsu: 8, pntsv: 1, resolu: 12, bezt: bezt.collect(), ..Default::default() }
    };
    let nurbs: Vec<Nurb> = (0..2000).map(wave).collect();
    let mut cu = Curve { flag: CU_3D, twist_mode: CU_TWIST_MINIMUM, nurbs, ..Default::default() };
    run("2,000 splines as curves", &cu, false);
    cu.shape = CurveShape { bevel_radius: 0.05, bevel_resolution: 4, ..Default::default() };
    run("2,000 splines with a round bevel", &cu, false);

    // Stars in rows, each with a hole.
    let star = |k: usize| {
        let (x, y, size) =
            ((k / 2 % 40) as f32 * 2.5, (k / 80) as f32 * 2.5, if k.is_multiple_of(2) { 1.0 } else { 0.4 });
        let bp = (0..64).map(|i| {
            let angle = i as f32 * std::f32::consts::PI / 32.0;
            let r = if i % 2 == 0 { size } else { size * 0.8 };
            point(x + r * angle.cos(), y + r * angle.sin(), 0.0)
        });
        Nurb {
            kind: CU_POLY,
            flagu: CU_NURB_CYCLIC,
            pntsu: 64,
            pntsv: 1,
            resolu: 1,
            bp: bp.collect(),
            ..Default::default()
        }
    };
    let nurbs: Vec<Nurb> = (0..2000).map(star).collect();
    let mut cu = Curve { flag: CU_FRONT | CU_BACK, nurbs, ..Default::default() };
    for (what, solver) in [("sweep line", CU_FILL_SOLVER_SWEEP_LINE), ("triangulation", CU_FILL_SOLVER_CDT)] {
        cu.shape = CurveShape { fill_solver: solver, ..Default::default() };
        run(&format!("2,000 outlines filled by {what}"), &cu, false);
    }
    cu.shape.extrude = 0.2;
    run("the same, extruded", &cu, false);

    let mut nu = Nurb {
        kind: CU_NURBS,
        flagu: CU_NURB_ENDPOINT,
        flagv: CU_NURB_ENDPOINT,
        pntsu: 4,
        pntsv: 4,
        resolu: 250,
        resolv: 250,
        orderu: 4,
        orderv: 4,
        bp: (0..16).map(|i| point((i % 4) as f32, (i / 4) as f32, if i % 3 == 0 { 1.0 } else { 0.0 })).collect(),
        ..Default::default()
    };
    nu.knots_calc();
    run("a surface of 1,000 by 1,000", &Curve { flag: CU_3D, nurbs: vec![nu], ..Default::default() }, true);
}
