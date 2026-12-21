// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/object.cc (v5.3.1), the Object Bounding Box API
// as far as it reads no evaluated data (`BKE_object_minmax`,
// `BKE_object_empty_image_frame_is_visible_in_view3d`), with curve.cc's `BKE_curve_minmax` and
// lattice.cc's `BKE_lattice_minmax`.

//! The boxes around objects that the 3D view frames. Which box an evaluated object has
//! (`BKE_object_boundbox_get`) is read where its evaluated data is, in the dependency graph's
//! `object_bounds`; this module turns such a box into the world's.

use crate::curve_bevlist::Curve;
use crate::rig_enums::CU_BEZIER;
use blenlib::{Float3, Float4x4};

/// `Bounds<float3>`: the smallest and the largest corner.
pub type Bounds = (Float3, Float3);

/// `OB_EMPTY` (`ObjectType`).
const OB_EMPTY: i16 = 0;
/// `OB_EMPTY_IMAGE_HIDE_PERSPECTIVE`, `OB_EMPTY_IMAGE_HIDE_ORTHOGRAPHIC`.
const OB_EMPTY_IMAGE_HIDE_PERSPECTIVE: u8 = 1 << 0;
const OB_EMPTY_IMAGE_HIDE_ORTHOGRAPHIC: u8 = 1 << 1;

/// `minmax_v3v3_v3`: widens `min` and `max` to take in `p`.
pub fn minmax_v3(min: &mut Float3, max: &mut Float3, p: Float3) {
    for ((lo, hi), v) in min.iter_mut().zip(max.iter_mut()).zip(p) {
        *lo = lo.min(v);
        *hi = hi.max(v);
    }
}

/// `INIT_MINMAX`: a box that every point widens.
#[must_use]
pub fn init_minmax() -> Bounds {
    ([f32::MAX; 3], [f32::MIN; 3])
}

/// `bounds::transform_bounds`: the box around the eight corners of `b` moved by `m`.
/// Until blenlib has `BLI_bounds.hh`'s `transform_bounds`.
#[must_use]
pub fn transform_bounds(m: &Float4x4, b: Bounds) -> Bounds {
    let (mut min, mut max) = init_minmax();
    for i in 0..8 {
        let corner = [
            if i & 1 == 0 { b.0[0] } else { b.1[0] },
            if i & 2 == 0 { b.0[1] } else { b.1[1] },
            if i & 4 == 0 { b.0[2] } else { b.1[2] },
        ];
        minmax_v3(&mut min, &mut max, m.transform_point(corner));
    }
    (min, max)
}

/// `BKE_object_minmax`: widens `min`/`max` by the object's box (`bounds`, what
/// `BKE_object_boundbox_get` gave) in the world. Only the box's two corners are moved, as Blender
/// does. Without a box, the object's own scale around its place stands for it (times the display
/// size for empties).
pub fn object_minmax(
    ob: &dna::Object,
    object_to_world: &Float4x4,
    bounds: Option<Bounds>,
    min: &mut Float3,
    max: &mut Float3,
) {
    if let Some((lo, hi)) = bounds {
        minmax_v3(min, max, object_to_world.transform_point(lo));
        minmax_v3(min, max, object_to_world.transform_point(hi));
        return;
    }
    let mut size = ob.scale;
    if ob.r#type == OB_EMPTY {
        size = size.map(|s| s * ob.empty_drawsize);
    }
    let loc = object_to_world.location();
    minmax_v3(min, max, [loc[0] + size[0], loc[1] + size[1], loc[2] + size[2]]);
    minmax_v3(min, max, [loc[0] - size[0], loc[1] - size[1], loc[2] - size[2]]);
}

/// `BKE_object_empty_image_frame_is_visible_in_view3d`: whether an image empty's frame is shown
/// in a perspective (`is_persp`) or orthographic view.
#[must_use]
pub fn empty_image_frame_is_visible_in_view3d(ob: &dna::Object, is_persp: bool) -> bool {
    let flag = ob.empty_image_visibility_flag;
    if is_persp { flag & OB_EMPTY_IMAGE_HIDE_PERSPECTIVE == 0 } else { flag & OB_EMPTY_IMAGE_HIDE_ORTHOGRAPHIC == 0 }
}

/// `calc_nurb_minmax`: the control points of a spline with their handles, widened by their radius
/// when asked (curves only: surfaces have no bevel).
fn calc_nurb_minmax(nu: &crate::curve_bevlist::Nurb, use_radius: bool, min: &mut Float3, max: &mut Float3) {
    if nu.kind == CU_BEZIER {
        for bezt in nu.bezt.iter().take(nu.pntsu) {
            let [h1, p, h2] = bezt.vec;
            if use_radius {
                let r = bezt.radius;
                minmax_v3(min, max, [p[0] + r, p[1] + r, p[2] + r]);
                minmax_v3(min, max, [p[0] - r, p[1] - r, p[2] - r]);
            } else {
                minmax_v3(min, max, p);
            }
            minmax_v3(min, max, h1);
            minmax_v3(min, max, h2);
        }
    } else {
        for bp in nu.bp.iter().take(nu.pntsu * nu.pntsv) {
            let p = [bp.vec[0], bp.vec[1], bp.vec[2]];
            if nu.pntsv == 1 && use_radius {
                let r = bp.radius;
                minmax_v3(min, max, [p[0] + r, p[1] + r, p[2] + r]);
                minmax_v3(min, max, [p[0] - r, p[1] - r, p[2] - r]);
            } else {
                minmax_v3(min, max, p);
            }
        }
    }
}

/// `BKE_curve_minmax`: the box around a legacy curve's splines. `text_len` is `Curve.len`: a text
/// object has no splines of its own, and its box needs the text laid out
/// (`BKE_vfont_to_curve_ex`), which is answered as not ported.
pub fn curve_minmax(cu: &Curve, text_len: i32, use_radius: bool) -> Result<Option<Bounds>, &'static str> {
    if cu.nurbs.is_empty() && text_len != 0 {
        return Err("BKE_vfont_to_curve_ex (the bounds of text objects)");
    }
    // `calc_nurblist_bounds`.
    if cu.nurbs.is_empty() {
        return Ok(None);
    }
    let (mut min, mut max) = init_minmax();
    for nu in &cu.nurbs {
        calc_nurb_minmax(nu, use_radius, &mut min, &mut max);
    }
    Ok(Some((min, max)))
}

/// `BKE_lattice_minmax`: the box around a lattice's points; `None` without any.
#[must_use]
pub fn lattice_minmax(points: &[dna::BPoint]) -> Option<Bounds> {
    let first = points.first()?;
    let mut min = [first.vec[0], first.vec[1], first.vec[2]];
    let mut max = min;
    for bp in points {
        minmax_v3(&mut min, &mut max, [bp.vec[0], bp.vec[1], bp.vec[2]]);
    }
    Some((min, max))
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;
    use bytemuck::Zeroable;

    #[test]
    fn object_minmax_moves_two_corners_or_uses_the_scale() {
        let mut ob = dna::Object::zeroed();
        ob.scale = [1.0, 2.0, 3.0];
        let mut m = Float4x4::IDENTITY;
        m.0[3] = [10.0, 0.0, 0.0, 1.0];
        let (mut min, mut max) = init_minmax();
        object_minmax(&ob, &m, Some(([-1.0; 3], [1.0; 3])), &mut min, &mut max);
        assert_eq!((min, max), ([9.0, -1.0, -1.0], [11.0, 1.0, 1.0]));
        // An empty without data: its scale times its display size.
        ob.empty_drawsize = 0.5;
        let (mut min, mut max) = init_minmax();
        object_minmax(&ob, &m, None, &mut min, &mut max);
        assert_eq!((min, max), ([9.5, -1.0, -1.5], [10.5, 1.0, 1.5]));
        // A turned box: only the two corners, where all eight make a larger one.
        let mut turn = Float4x4::IDENTITY;
        turn.0[0] = [1.0, -1.0, 0.0, 0.0];
        turn.0[1] = [1.0, 1.0, 0.0, 0.0];
        let (mut min, mut max) = init_minmax();
        object_minmax(&ob, &turn, Some(([0.0; 3], [1.0, 2.0, 0.0])), &mut min, &mut max);
        assert_eq!((min, max), ([0.0; 3], [3.0, 1.0, 0.0]));
        assert_eq!(transform_bounds(&turn, ([0.0; 3], [1.0, 2.0, 0.0])), ([0.0, -1.0, 0.0], [3.0, 2.0, 0.0]));
    }
}
