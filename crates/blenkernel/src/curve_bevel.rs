// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/curve_bevel.cc (v5.3.1).

//! The shape that is swept along a legacy curve: round, of its own profile, only extruded, or another curve.

use crate::curve_bevlist::{Curve, CurveShape};
use crate::displist::{DL_BACK_CURVE, DL_FRONT_CURVE, DispKind, DispList};
use crate::rig_enums::{CU_BACK, CU_BEV_MODE_OBJECT, CU_BEV_MODE_ROUND, CU_FRONT};
use blenlib::Float3;

/// The object whose curve is the bevel of another: its display lists, the first two of its scale, and whether its
/// curve has a bevel of its own, which keeps it from being one.
#[derive(Clone, Copy, Debug)]
pub struct BevelObject<'a> {
    pub lists: &'a [DispList],
    pub scale: [f32; 2],
    pub has_own_bevel: bool,
}

/// `CurveBevelFillType`: which of the sides there are.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FillType {
    Back,
    Front,
    Half,
    Full,
}

/// `curve_bevel_get_fill_type`.
fn fill_type(flag: i32) -> FillType {
    match (flag & CU_FRONT != 0, flag & CU_BACK != 0) {
        (false, false) => FillType::Full,
        (true, true) => FillType::Half,
        (true, false) => FillType::Front,
        (false, true) => FillType::Back,
    }
}

/// `bevel_quarter_fill`: a quarter of the way around.
fn quarter(shape: &CurveShape) -> Vec<[f32; 2]> {
    let count = shape.bevel_resolution + 1;
    let radius = shape.bevel_radius;
    if shape.bevel_mode == CU_BEV_MODE_ROUND {
        let step = std::f32::consts::FRAC_PI_2 / count as f32;
        let mut angle = 0.0f32;
        return (0..count)
            .map(|_| {
                let at = [angle.cos() * radius, angle.sin() * radius];
                angle += step;
                at
            })
            .collect();
    }
    // The profile may not have the start, which is known anyway.
    let place = |i: usize| shape.profile.get(i).map_or([0.0; 2], |&[x, y]| [x * radius, y * radius]);
    (0..count).map(|i| if i == 0 { [radius, 0.0] } else { place(i) }).collect()
}

/// `curve_bevel_make_extrude_and_fill`.
fn extrude_and_fill(shape: &CurveShape, use_extrude: bool, fill: FillType) -> DispList {
    let quarter = quarter(shape);
    let (extrude, radius) = (shape.extrude, shape.bevel_radius);
    let mut verts: Vec<Float3> = Vec::with_capacity(4 * quarter.len() + 2);
    if fill != FillType::Front {
        verts.push([0.0, 0.0, -extrude - radius]);
        verts.extend(quarter.iter().rev().map(|&[x, y]| [0.0, x, -y - extrude]));
    }
    // The extrusion, if it is only the back or the front.
    match fill {
        FillType::Front if use_extrude => verts.push([0.0, radius, -extrude]),
        FillType::Back if use_extrude => verts.push([0.0, radius, extrude]),
        _ => {}
    }
    if fill != FillType::Back {
        // The last point of the back isn't made again.
        let skip = usize::from(!use_extrude && fill != FillType::Front);
        verts.extend(quarter.iter().skip(skip).map(|&[x, y]| [0.0, x, y + extrude]));
        verts.push([0.0, 0.0, extrude + radius]);
    }
    if fill == FillType::Full {
        verts.extend(quarter.iter().skip(1).rev().map(|&[x, y]| [0.0, -x, y + extrude]));
        if use_extrude {
            verts.push([0.0, -radius, extrude]);
        }
        verts.extend(quarter.iter().map(|&[x, y]| [0.0, -x, -y - extrude]));
    }
    let (kind, flag) = match fill {
        FillType::Full => (DispKind::Poly, DL_FRONT_CURVE | DL_BACK_CURVE),
        FillType::Half => (DispKind::Segm, DL_FRONT_CURVE | DL_BACK_CURVE),
        FillType::Front => (DispKind::Segm, DL_FRONT_CURVE),
        FillType::Back => (DispKind::Segm, DL_BACK_CURVE),
    };
    DispList::line(kind, flag, verts)
}

/// `curve_bevel_make_full_circle`.
fn full_circle(shape: &CurveShape) -> DispList {
    let count = 4 + 2 * shape.bevel_resolution;
    let step = 2.0 * std::f32::consts::PI / count as f32;
    let mut angle = -((count - 1) as f32) * step;
    let verts = (0..count)
        .map(|_| {
            let at = [0.0, angle.cos() * shape.bevel_radius, angle.sin() * shape.bevel_radius - shape.extrude];
            angle += step;
            at
        })
        .collect();
    DispList::line(DispKind::Poly, DL_BACK_CURVE, verts)
}

/// `curve_bevel_make_from_object`: the other curve's lines, seen along the one they are swept along.
fn from_object(object: &BevelObject<'_>) -> Vec<DispList> {
    if object.has_own_bevel {
        return Vec::new();
    }
    let [facx, facy] = object.scale;
    let is_line = |dl: &&DispList| matches!(dl.kind, DispKind::Poly | DispKind::Segm);
    object
        .lists
        .iter()
        .filter(is_line)
        .map(|dl| {
            let mut new = dl.clone();
            if dl.kind == DispKind::Segm {
                new.flag |= DL_FRONT_CURVE | DL_BACK_CURVE;
            }
            for v in &mut new.verts {
                *v = [0.0, -v[0] * facx, v[1] * facy];
            }
            new
        })
        .collect()
}

/// `BKE_curve_bevel_make`: the lines that are swept along the splines. `object` is the bevel object, if that is a
/// curve. Without any there is no bevel.
#[must_use]
pub fn curve_bevel_make(cu: &Curve, object: Option<&BevelObject<'_>>) -> Vec<DispList> {
    let shape = &cu.shape;
    if shape.bevel_mode == CU_BEV_MODE_OBJECT {
        return object.map(from_object).unwrap_or_default();
    }
    let (use_extrude, use_bevel) = (shape.extrude != 0.0, shape.bevel_radius != 0.0);
    if !use_extrude && !use_bevel {
        return Vec::new();
    }
    if !use_bevel {
        // `curve_bevel_make_only_extrude`.
        let verts = vec![[0.0, 0.0, -shape.extrude], [0.0, 0.0, shape.extrude]];
        return vec![DispList::line(DispKind::Segm, DL_FRONT_CURVE | DL_BACK_CURVE, verts)];
    }
    let fill = fill_type(cu.flag);
    if !use_extrude && fill == FillType::Full && shape.bevel_mode == CU_BEV_MODE_ROUND {
        return vec![full_circle(shape)];
    }
    vec![extrude_and_fill(shape, use_extrude, fill)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bevels_have_as_many_points_as_the_originals() {
        let points = |flag: i32, extrude: f32, resolution: usize| {
            let shape = CurveShape { extrude, bevel_radius: 0.5, bevel_resolution: resolution, ..Default::default() };
            let lists = curve_bevel_make(&Curve { flag, shape, ..Default::default() }, None);
            assert_eq!(lists.len(), 1);
            lists[0].verts.len()
        };
        for resolution in [0, 1, 5] {
            assert_eq!(points(0, 0.0, resolution), 4 + 2 * resolution);
            assert_eq!(points(0, 1.0, resolution), 4 * resolution + 6);
            assert_eq!(points(CU_FRONT | CU_BACK, 0.0, resolution), 2 * (resolution + 1) + 1);
            assert_eq!(points(CU_FRONT | CU_BACK, 1.0, resolution), 2 * (resolution + 1) + 2);
            assert_eq!(points(CU_FRONT, 0.0, resolution), resolution + 2);
            assert_eq!(points(CU_BACK, 1.0, resolution), resolution + 3);
        }
        assert!(curve_bevel_make(&Curve::default(), None).is_empty());
    }
}
