// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/tools/bmesh_bevel.cc (v5.3.1): the curves between the new vertices.
// Waiting for curve profiles (`BKE_curveprofile`): `BEVEL_PROFILE_CUSTOM`.

//! The profile of a bevel: a superellipse between two border vertices.

use crate::array::Array;
use crate::bmesh_bevel::types::{
    Affect, BevVert, Bevel, EPSILON, EPSILON_ANG, EPSILON_BIG, PRO_CIRCLE_R, PRO_LINE_R, PRO_SQUARE_IN_R, PRO_SQUARE_R,
    Profile, ProfileSpacing, VMeshMethod, nearly_parallel,
};
use crate::math_extra::Float3;
use blenlib::math_base::power_of_2_max_i;
use blenlib::math_geom::{isect_line_line_v3, isect_line_plane_v3};
use blenlib::math_matrix::Float4x4;
use blenlib::math_vector::{
    add_v3, angle_v3v3, cross_v3, dot_v3, interp_v3, is_zero, len_v3v3, mid, mul_v3_fl, normalize_v3, sub_v3,
};
use std::f64::consts::{FRAC_PI_2, SQRT_2};

/// `superellipse_co`: y for x on `|x|^r + |y|^r = 1`, or that curve turned round for small exponents.
fn superellipse_co(x: f64, r: f32, rbig: bool) -> f64 {
    let r = f64::from(r);
    if rbig { (1.0 - x.powf(r)).powf(1.0 / r) } else { 1.0 - (1.0 - (1.0 - x).powf(r)).powf(1.0 / r) }
}

fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (a.0 - b.0, a.1 - b.1);
    (dx * dx + dy * dy).sqrt()
}

/// `find_superellipse_chord_endpoint`: the x of the point on the curve that is `dtarget` from that at
/// `x0`.
fn find_superellipse_chord_endpoint(x0: f64, dtarget: f64, r: f32, rbig: bool) -> f64 {
    const TOL: f64 = 1e-13;
    let start = (x0, superellipse_co(x0, r, rbig));
    let error = |x: f64| dist((x, superellipse_co(x, r, rbig)), start) - dtarget;
    let (mut xmin, mut xmax) = ((x0 + SQRT_2 / 2.0 * dtarget).min(1.0), (x0 + dtarget).min(1.0));
    let (mut dminerr, mut dmaxerr) = (error(xmin), error(xmax));
    // Regula falsi with the Illinois correction.
    let mut xnew = xmax - dmaxerr * (xmax - xmin) / (dmaxerr - dminerr);
    let mut last_was_upper = true;
    for _ in 0..10 {
        let dnewerr = error(xnew);
        if dnewerr.abs() < TOL {
            break;
        }
        let is_upper = dnewerr >= 0.0;
        if is_upper {
            (xmax, dmaxerr) = (xnew, dnewerr);
        } else {
            (xmin, dminerr) = (xnew, dnewerr);
        }
        xnew = match (is_upper, last_was_upper) {
            (false, false) => (dmaxerr / 2.0 * xmin - dminerr * xmax) / (dmaxerr / 2.0 - dminerr),
            (true, true) => (dmaxerr * xmin - dminerr / 2.0 * xmax) / (dmaxerr - dminerr / 2.0),
            _ => xmax - dmaxerr * (xmax - xmin) / (dmaxerr - dminerr),
        };
        last_was_upper = is_upper;
    }
    xnew
}

/// `find_even_superellipse_chords_general`: points on the curve the same distance from each other.
fn find_even_superellipse_chords_general(seg: usize, r: f32) -> (Array<f64>, Array<f64>) {
    const ERROR_TOL: f64 = 1e-7;
    let (mut xvals, mut yvals): (Array<f64>, Array<f64>) = (Array::new(seg + 1), Array::new(seg + 1));
    // One half; the other is its mirror image.
    let imax = seg.div_ceil(2) - 1;
    let seg_odd = !seg.is_multiple_of(2);
    let rbig = r > 1.0;
    let half = 0.5_f64.powf(1.0 / f64::from(r));
    let mx = if rbig { half } else { 1.0 - half };
    for i in 0..=imax {
        xvals[i] = i as f64 * mx / seg as f64 * 2.0;
        yvals[i] = superellipse_co(xvals[i], r, rbig);
    }
    yvals[0] = 1.0;
    for _ in 0..10 {
        let (mut sum, mut dmin, mut dmax) = (0.0, 2.0_f64, 0.0_f64);
        for i in 0..imax {
            let d = dist((xvals[i + 1], yvals[i + 1]), (xvals[i], yvals[i]));
            sum += d;
            dmax = d.max(dmax);
            dmin = d.min(dmin);
        }
        // The middle segment crosses the diagonal, or the last ends on it.
        let davg = if seg_odd {
            sum += SQRT_2 / 2.0 * (yvals[imax] - xvals[imax]);
            sum / (imax as f64 + 0.5)
        } else {
            sum += dist((xvals[imax], yvals[imax]), (mx, mx));
            sum / (imax as f64 + 1.0)
        };
        if dmax - davg <= ERROR_TOL && dmin - davg >= ERROR_TOL {
            break;
        }
        for i in 1..=imax {
            xvals[i] = find_superellipse_chord_endpoint(xvals[i - 1], davg, r, rbig);
            yvals[i] = superellipse_co(xvals[i], r, rbig);
        }
    }
    if !seg_odd {
        xvals[imax + 1] = mx;
        yvals[imax + 1] = mx;
    }
    for i in imax + 1..=seg {
        yvals[i] = xvals[seg - i];
        xvals[i] = yvals[seg - i];
    }
    if !rbig {
        for i in 0..=seg {
            (xvals[i], yvals[i]) = (1.0 - yvals[i], 1.0 - xvals[i]);
        }
    }
    (xvals, yvals)
}

/// `find_even_superellipse_chords`.
fn find_even_superellipse_chords(n: usize, r: f32) -> (Array<f64>, Array<f64>) {
    let (mut xvals, mut yvals): (Array<f64>, Array<f64>) = (Array::new(n + 1), Array::new(n + 1));
    let n2 = n / 2;
    if r == PRO_LINE_R {
        for i in 0..=n {
            xvals[i] = i as f64 / n as f64;
            yvals[i] = 1.0 - i as f64 / n as f64;
        }
    } else if r == PRO_CIRCLE_R {
        let step = FRAC_PI_2 / n as f64;
        for i in 0..=n {
            xvals[i] = (i as f64 * step).sin();
            yvals[i] = (i as f64 * step).cos();
        }
    } else if r == PRO_SQUARE_IN_R || r == PRO_SQUARE_R {
        // Along the sides of a square; an odd number of segments cuts the corner.
        let odd_step = 1.0 / (n2 as f64 + SQRT_2 / 2.0);
        for i in 0..=n2 {
            let along = if n.is_multiple_of(2) { i as f64 / n2 as f64 } else { i as f64 * odd_step };
            (xvals[i], yvals[i]) = if r == PRO_SQUARE_R { (along, 1.0) } else { (0.0, 1.0 - along) };
            xvals[n - i] = yvals[i];
            yvals[n - i] = xvals[i];
        }
    } else {
        return find_even_superellipse_chords_general(n, r);
    }
    (xvals, yvals)
}

/// `make_unit_square_map`: maps the unit square to the parallelogram in which three places are the corners
/// (0, 1), (1, 1) and (1, 0). `None` when they are in a line.
pub(super) fn make_unit_square_map(va: Float3, vmid: Float3, vb: Float3) -> Option<Float4x4> {
    let (va_vmid, vb_vmid) = (sub_v3(vmid, va), sub_v3(vmid, vb));
    if is_zero(va_vmid) || is_zero(vb_vmid) {
        return None;
    }
    if (angle_v3v3(va_vmid, vb_vmid) - std::f32::consts::PI).abs() <= EPSILON_ANG {
        return None;
    }
    let vo = sub_v3(va, vb_vmid);
    let vd = add_v3(vo, normalize_v3(cross_v3(vb_vmid, va_vmid)).0);
    let col = |v: Float3, w: f32| [v[0], v[1], v[2], w];
    Some(Float4x4([
        col(sub_v3(vmid, va), 0.0),
        col(sub_v3(vmid, vb), 0.0),
        col(sub_v3(sub_v3(add_v3(vmid, vd), va), vb), 0.0),
        col(sub_v3(add_v3(va, vb), vmid), 1.0),
    ]))
}

/// `make_unit_cube_map`: maps the cube from -1 to 1 so that (1, 0, 0), (0, 1, 0), (0, 0, 1) and (1, 1, 1)
/// go to four places.
pub(super) fn make_unit_cube_map(va: Float3, vb: Float3, vc: Float3, vd: Float3) -> Float4x4 {
    let half = |v: Float3, w: f32| {
        let [x, y, z] = mul_v3_fl(v, 0.5);
        [x, y, z, w]
    };
    let axis = |a: Float3, b: Float3, c: Float3| half(add_v3(sub_v3(sub_v3(a, b), c), vd), 0.0);
    Float4x4([axis(va, vb, vc), axis(vb, va, vc), axis(vc, va, vb), half(sub_v3(add_v3(add_v3(va, vb), vc), vd), 1.0)])
}

/// `snap_to_superellipsoid`: moves a place onto `|x|^r + |y|^r + |z|^r = 1`, along the line from the
/// middle. `midline` keeps places on the edge of a square ones in the corner.
pub(super) fn snap_to_superellipsoid(co: Float3, r: f32, midline: bool) -> Float3 {
    if r == PRO_CIRCLE_R {
        return normalize_v3(co).0;
    }
    let [a, b, c] = co.map(|x| 0.0_f32.max(x));
    if r == PRO_SQUARE_R || r == PRO_SQUARE_IN_R {
        // The curves in the plane z = 0.
        let (x, y) = (a.min(1.0), b.min(1.0));
        let to = if r == PRO_SQUARE_R { 1.0 } else { 0.0 };
        let is_x_nearer = if r == PRO_SQUARE_R { 1.0 - x < 1.0 - y } else { x < y };
        return if is_x_nearer {
            [to, if midline { to } else { y }, 0.0]
        } else {
            [if midline { to } else { x }, to, 0.0]
        };
    }
    let rinv = 1.0 / r;
    if a == 0.0 {
        if b == 0.0 {
            return [0.0, 0.0, c.powf(rinv)];
        }
        let y = (1.0 / (1.0 + (c / b).powf(r))).powf(rinv);
        return [0.0, y, c * y / b];
    }
    let x = (1.0 / (1.0 + (b / a).powf(r) + (c / a).powf(r))).powf(rinv);
    [x, b * x / a, c * x / a]
}

/// `calculate_profile_segments`: the points of a profile.
fn calculate_profile_segments(
    pro: &Profile,
    map: Option<&Float4x4>,
    ns: usize,
    xvals: &Array<f64>,
    yvals: &Array<f64>,
) -> Array<Float3> {
    (0..=ns)
        .map(|k| {
            let co = if k == 0 {
                pro.start
            } else if k == ns {
                pro.end
            } else if let Some(map) = map {
                map.transform_point([xvals[k] as f32, yvals[k] as f32, 0.0])
            } else {
                interp_v3(pro.start, pro.end, k as f32 / ns as f32)
            };
            // Onto the plane the profile is in.
            if is_zero(pro.proj_dir) {
                return co;
            }
            isect_line_plane_v3(co, add_v3(co, pro.proj_dir), pro.plane_co, pro.plane_no).unwrap_or(co)
        })
        .collect()
}

impl Bevel<'_> {
    /// `set_profile_spacing`.
    pub fn set_profile_spacing(&mut self) {
        self.pro_spacing = ProfileSpacing::default();
        if self.seg <= 1 {
            return;
        }
        let seg = i32::try_from(self.seg).unwrap_or(i32::MAX);
        let seg_2 = usize::try_from(power_of_2_max_i(seg).max(4)).unwrap_or(4);
        let (xvals, yvals) = find_even_superellipse_chords(self.seg, self.pro_super_r);
        let (xvals_2, yvals_2) = if seg_2 == self.seg {
            (xvals.clone(), yvals.clone())
        } else {
            find_even_superellipse_chords(seg_2, self.pro_super_r)
        };
        self.pro_spacing = ProfileSpacing { xvals, yvals, xvals_2, yvals_2, seg_2, fullness: 0.0 };
    }

    /// `find_profile_fullness`: how full a corner is. Found by trying, so that it is as round as the
    /// edges.
    pub fn find_profile_fullness(&self) -> f32 {
        const CIRCLE_FULLNESS: [f32; 11] = [0.0, 0.559, 0.642, 0.551, 0.646, 0.624, 0.646, 0.619, 0.647, 0.639, 0.647];
        if self.pro_super_r == PRO_LINE_R {
            return 0.0;
        }
        if self.pro_super_r == PRO_CIRCLE_R
            && let Some(&fullness) = self.seg.checked_sub(1).and_then(|i| CIRCLE_FULLNESS.get(i))
        {
            return fullness;
        }
        let (profile, seg) = (self.s.profile, self.seg as f32);
        if self.seg.is_multiple_of(2) {
            2.4506 * profile - 0.00000300 * seg - 0.6266
        } else {
            2.3635 * profile + 0.000152 * seg - 0.6060
        }
    }

    /// `set_profile_params`: the shape between a border vertex and the next: along a bevelled edge, round
    /// a bevelled vertex, or straight.
    pub fn set_profile_params(&self, bv: &mut BevVert, i: usize) {
        let bndv = &bv.vmesh.bounds[i];
        let (start, end) = (bndv.nv.co, bv.vmesh.bounds[bndv.next].nv.co);
        let bv_co = self.co(bv.v);
        let mut pro = bndv.profile.clone();
        (pro.start, pro.end) = (start, end);
        let mut do_linear_interp = false;
        if let Some(e) = bndv.ebev.map(|e| bv.edges[e]) {
            pro.super_r = self.pro_super_r;
            // Projected along the edge.
            let [v1, v2] = self.bm.verts_of_edge(e.e).map(|v| self.co(v));
            pro.proj_dir = normalize_v3(if e.is_rev { sub_v3(v2, v1) } else { sub_v3(v1, v2) }).0;
            pro.middle = self.project_to_edge(e.e, start, end);
            let dirs = |middle: Float3| (normalize_v3(sub_v3(middle, start)).0, normalize_v3(sub_v3(middle, end)).0);
            let (d1, d2) = dirs(pro.middle);
            pro.plane_no = normalize_v3(cross_v3(d1, d2)).0;
            if nearly_parallel(d1, d2) {
                // The edge is between its faces in a plane: go through the vertex instead.
                pro.middle = bv_co;
                let (e_prev, e_next) = (bv.edges[e.prev], bv.edges[e.next]);
                if e_prev.is_bev && e_next.is_bev && bv.selcount >= 3 {
                    // Or where the edges beside would meet.
                    let dir = |e: usize| {
                        let [v1, v2] = self.bm.verts_of_edge(bv.edges[e].e).map(|v| self.co(v));
                        normalize_v3(sub_v3(v1, v2)).0
                    };
                    let (d3, d4) = (dir(e.prev), dir(e.next));
                    let meet = if nearly_parallel(d3, d4) {
                        None
                    } else {
                        isect_line_line_v3(start, add_v3(start, d3), end, add_v3(end, d4))
                    };
                    if let Some((co, _)) = meet {
                        pro.middle = co;
                    } else {
                        pro.middle = mid(start, end);
                        do_linear_interp = true;
                    }
                }
                let (d1, d2) = dirs(pro.middle);
                pro.plane_no = normalize_v3(cross_v3(d1, d2)).0;
                if nearly_parallel(d1, d2) {
                    do_linear_interp = true;
                } else {
                    pro.proj_dir = pro.plane_no;
                }
            }
            pro.plane_co = start;
        } else if bndv.is_arc_start {
            // The middle is set by whoever made the arc.
            pro.super_r = PRO_CIRCLE_R;
            (pro.plane_co, pro.plane_no, pro.proj_dir) = ([0.0; 3], [0.0; 3], [0.0; 3]);
        } else if self.s.affect == Affect::Vertices {
            pro.middle = bv_co;
            pro.super_r = self.pro_super_r;
            (pro.plane_co, pro.plane_no, pro.proj_dir) = ([0.0; 3], [0.0; 3], [0.0; 3]);
        } else {
            do_linear_interp = true;
        }
        if do_linear_interp {
            pro.super_r = PRO_LINE_R;
            pro.middle = mid(start, end);
            (pro.plane_co, pro.plane_no, pro.proj_dir) = ([0.0; 3], [0.0; 3], [0.0; 3]);
        }
        bv.vmesh.bounds[i].profile = pro;
    }

    /// `move_profile_plane`: puts the profile of an edge that ends into the plane of its ends and the
    /// vertex.
    pub fn move_profile_plane(&self, bv: &mut BevVert, i: usize) {
        let co = self.co(bv.v);
        let pro = &mut bv.vmesh.bounds[i].profile;
        if is_zero(pro.proj_dir) {
            return;
        }
        let d1 = normalize_v3(sub_v3(co, pro.start)).0;
        let d2 = normalize_v3(sub_v3(co, pro.end)).0;
        let [no, no2, no3] =
            [cross_v3(d1, d2), cross_v3(d1, pro.proj_dir), cross_v3(d2, pro.proj_dir)].map(normalize_v3);
        if no.1 > EPSILON_BIG && no2.1 > EPSILON_BIG && no3.1 > EPSILON_BIG {
            // Not into a plane along the edge.
            let is_across = |other: Float3| dot_v3(no.0, other).abs() < 1.0 - EPSILON_BIG;
            if is_across(no2.0) && is_across(no3.0) {
                pro.plane_no = no.0;
            }
        }
        pro.special_params = true;
    }

    /// `move_weld_profile_planes`: the same for two edges that go on into each other.
    pub fn move_weld_profile_planes(&self, bv: &mut BevVert, i1: usize, i2: usize) {
        let co = self.co(bv.v);
        let (b1, b2) = (&bv.vmesh.bounds[i1], &bv.vmesh.bounds[i2]);
        if is_zero(b1.profile.proj_dir) || is_zero(b2.profile.proj_dir) {
            return;
        }
        let (d1, d2) = (sub_v3(co, b1.nv.co), sub_v3(co, b2.nv.co));
        let [no, no2, no3] =
            [cross_v3(d1, d2), cross_v3(d1, b1.profile.proj_dir), cross_v3(d2, b2.profile.proj_dir)].map(normalize_v3);
        let ok = no.1 != 0.0 && (no2.1 != 0.0 || no3.1 != 0.0);
        for (i, other) in [(i1, no2.0), (i2, no3.0)] {
            let pro = &mut bv.vmesh.bounds[i].profile;
            if ok && (dot_v3(no.0, other).abs() - 1.0).abs() > EPSILON {
                pro.plane_no = no.0;
            }
            pro.special_params = true;
        }
    }

    /// `get_profile_point`: point `i` of a profile with `nseg` segments, the number of the bevel or a
    /// power of two below.
    pub fn profile_point(&self, pro: &Profile, i: usize, nseg: usize) -> Float3 {
        if self.seg == 1 {
            return if i == 0 { pro.start } else { pro.end };
        }
        if nseg == self.seg {
            return pro.prof_co[i];
        }
        let points = if self.seg == self.pro_spacing.seg_2 { &pro.prof_co } else { &pro.prof_co_2 };
        points[i * (self.pro_spacing.seg_2 / nseg.max(1))]
    }

    /// `calculate_profile`.
    pub fn calculate_profile(&self, pro: &mut Profile) {
        if self.seg == 1 {
            return;
        }
        let map = if pro.super_r == PRO_LINE_R { None } else { make_unit_square_map(pro.start, pro.middle, pro.end) };
        if self.s.vmesh_method == VMeshMethod::Cutoff
            && let Some(map) = &map
        {
            let (bottom, top) = (map.transform_point([0.0; 3]), map.transform_point([1.0, 1.0, 0.0]));
            pro.height = len_v3v3(bottom, top);
        }
        let s = &self.pro_spacing;
        pro.prof_co = calculate_profile_segments(pro, map.as_ref(), self.seg, &s.xvals, &s.yvals);
        if self.seg != s.seg_2 {
            pro.prof_co_2 = calculate_profile_segments(pro, map.as_ref(), s.seg_2, &s.xvals_2, &s.yvals_2);
        }
    }

    /// `calculate_vm_profiles`: the profiles of a whole border.
    pub fn calculate_vm_profiles(&self, bv: &mut BevVert) {
        for i in 0..bv.vmesh.bounds.len() {
            if !bv.vmesh.bounds[i].profile.special_params {
                self.set_profile_params(bv, i);
            }
            self.calculate_profile(&mut bv.vmesh.bounds[i].profile);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Points on the curve, the same distance apart, the same from both ends.
    #[test]
    fn chords_are_even() {
        for r in [0.5_f32, 1.0, 1.5, 2.0, 4.0] {
            for n in 2..9 {
                let (x, y) = find_even_superellipse_chords(n, r);
                let lens: Vec<f64> = (0..n).map(|i| dist((x[i], y[i]), (x[i + 1], y[i + 1]))).collect();
                let mean = lens.iter().sum::<f64>() / n as f64;
                assert!(lens.iter().all(|l| (l - mean).abs() < 1e-5), "{r} {n} {lens:?}");
                assert!((0..=n).all(|i| (x[i] - y[n - i]).abs() < 1e-9), "{r} {n}");
                assert!(x[0].abs() < 1e-12 && (y[0] - 1.0).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn places_go_onto_the_surface() {
        for r in [1.0_f32, 1.5, 2.0, 4.0] {
            let co = snap_to_superellipsoid([0.3, 0.2, 0.4], r, false);
            let sum: f32 = co.iter().map(|x| x.powf(r)).sum();
            assert!((sum - 1.0).abs() < 1e-5, "{r} {co:?}");
        }
        assert_eq!(snap_to_superellipsoid([0.9, 0.2, 0.4], PRO_SQUARE_R, false), [1.0, 0.2, 0.0]);
        assert_eq!(snap_to_superellipsoid([0.9, 0.2, 0.4], PRO_SQUARE_IN_R, true), [0.0, 0.0, 0.0]);
    }
}
