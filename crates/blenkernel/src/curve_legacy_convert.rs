// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/curve_legacy_convert.cc (v5.3.1).

//! Legacy curves as the newer geometry of curves.

use crate::anim_enums::{HD_ALIGN, HD_ALIGN_DOUBLESIDE, HD_FREE, HD_VECT};
use crate::attribute_storage::AttrDomain;
use crate::curve_bevlist::{Curve, Nurb};
use crate::curve_bezier::HandleType;
use crate::curve_nurbs::KnotsMode;
use crate::curves_geometry::{CurveType, CurvesGeometry, NormalMode};
use crate::rig_enums::*;
use blenlib::Float3;

/// `handle_type_from_legacy`.
fn handle_type(legacy: u8) -> i8 {
    (match legacy {
        HD_FREE => HandleType::Free,
        HD_VECT => HandleType::Vector,
        HD_ALIGN | HD_ALIGN_DOUBLESIDE => HandleType::Align,
        _ => HandleType::Auto,
    }) as i8
}

/// `knots_mode_from_legacy`.
#[must_use]
pub fn knots_mode_from_legacy(flag: i16) -> KnotsMode {
    if flag & CU_NURB_CUSTOM != 0 {
        return KnotsMode::Custom;
    }
    match (flag & CU_NURB_ENDPOINT != 0, flag & CU_NURB_BEZIER != 0) {
        (true, false) => KnotsMode::Endpoint,
        (false, true) => KnotsMode::Bezier,
        (true, true) => KnotsMode::EndpointBezier,
        (false, false) => KnotsMode::Normal,
    }
}

/// `curve_legacy_to_curves`: nothing for a curve without splines.
#[must_use]
pub fn curve_legacy_to_curves(cu: &Curve) -> Option<CurvesGeometry<'static>> {
    if cu.nurbs.is_empty() {
        return None;
    }
    // `pntsu` of a Bezier spline is its number of points as well.
    let points = |nu: &Nurb| nu.pntsu;
    let mut offsets = vec![0_i32];
    let mut total = 0;
    for nu in &cu.nurbs {
        total += points(nu) as i32;
        offsets.push(total);
    }
    let mut curves = CurvesGeometry { curve_offsets: offsets.into(), ..CurvesGeometry::default() };
    let of_curves = |value: &dyn Fn(&Nurb) -> i8| cu.nurbs.iter().map(value).collect::<Vec<i8>>();
    let has = |kind: i16| cu.nurbs.iter().any(|nu| nu.kind == kind);

    let types = of_curves(&|nu| {
        (match nu.kind {
            CU_BEZIER => CurveType::Bezier,
            CU_NURBS => CurveType::Nurbs,
            _ => CurveType::Poly,
        }) as i8
    });
    curves.set("curve_type", AttrDomain::Curve, types);
    curves.set("cyclic", AttrDomain::Curve, cu.nurbs.iter().map(|nu| u8::from(nu.is_cyclic())).collect::<Vec<u8>>());

    /// What each point has, whatever its spline is made of; `[left, right]` for handles.
    #[derive(Clone, Copy, Default)]
    struct Point {
        position: Float3,
        handles: [Float3; 2],
        types: [i8; 2],
        radius: f32,
        tilt: f32,
        weight: f32,
    }
    let all: Vec<Point> = cu
        .nurbs
        .iter()
        .flat_map(|nu| {
            let bezier = nu.bezt.iter().filter(|_| nu.kind == CU_BEZIER).map(|b| Point {
                position: b.vec[1],
                handles: [b.vec[0], b.vec[2]],
                types: [handle_type(b.h1), handle_type(b.h2)],
                radius: b.radius,
                tilt: b.tilt,
                weight: 1.0,
            });
            let others = nu.bp.iter().take(nu.pntsu).filter(|_| nu.kind != CU_BEZIER).map(|p| Point {
                position: [p.vec[0], p.vec[1], p.vec[2]],
                radius: p.radius,
                tilt: p.tilt,
                weight: if nu.kind == CU_NURBS { p.vec[3] } else { 1.0 },
                ..Default::default()
            });
            bezier.chain(others)
        })
        .collect();
    let floats = |value: &dyn Fn(&Point) -> f32| all.iter().map(value).collect::<Vec<f32>>();
    curves.set("position", AttrDomain::Point, all.iter().map(|p| p.position).collect::<Vec<Float3>>());
    curves.set("radius", AttrDomain::Point, floats(&|p| p.radius));
    curves.set("tilt", AttrDomain::Point, floats(&|p| p.tilt));
    if has(CU_BEZIER) || has(CU_NURBS) {
        let resolution = |nu: &Nurb| if matches!(nu.kind, CU_BEZIER | CU_NURBS) { nu.resolu as i32 } else { 12 };
        curves.set("resolution", AttrDomain::Curve, cu.nurbs.iter().map(resolution).collect::<Vec<i32>>());
    }
    if has(CU_BEZIER) {
        let handles = |side: fn(&Point) -> Float3| all.iter().map(side).collect::<Vec<Float3>>();
        curves.set("handle_left", AttrDomain::Point, handles(|p| p.handles[0]));
        curves.set("handle_right", AttrDomain::Point, handles(|p| p.handles[1]));
        curves.set("handle_type_left", AttrDomain::Point, all.iter().map(|p| p.types[0]).collect::<Vec<i8>>());
        curves.set("handle_type_right", AttrDomain::Point, all.iter().map(|p| p.types[1]).collect::<Vec<i8>>());
    }
    if has(CU_NURBS) {
        curves.set("nurbs_weight", AttrDomain::Point, floats(&|p| p.weight));
        let orders = of_curves(&|nu| if nu.kind == CU_NURBS { nu.orderu as i8 } else { 4 });
        curves.set("nurbs_order", AttrDomain::Curve, orders);
        let mode = |nu: &Nurb| if nu.kind == CU_NURBS { knots_mode_from_legacy(nu.flagu) as i8 } else { 0 };
        curves.set("knots_mode", AttrDomain::Curve, of_curves(&mode));
        let knot_offsets = curves.custom_knots_offsets();
        let knots = cu.nurbs.iter().zip(knot_offsets.windows(2)).flat_map(|(nu, range)| {
            let count = if let [a, b] = range { (b - a).max(0) as usize } else { 0 };
            (0..count).map(|i| nu.knotsu.get(i).copied().unwrap_or(0.0))
        });
        let knots: Vec<f32> = knots.collect();
        curves.custom_knots = knots.into();
    }
    // `normal_mode_from_legacy`.
    let normals = if cu.twist_mode == CU_TWIST_MINIMUM { NormalMode::MinimumTwist } else { NormalMode::ZUp };
    curves.set("normal_mode", AttrDomain::Curve, vec![normals as i8; cu.nurbs.len()]);
    Some(curves)
}
