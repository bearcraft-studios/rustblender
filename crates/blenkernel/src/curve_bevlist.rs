// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/curve.cc (v5.3.1): `BKE_curve_bevelList_make`,
// `BKE_nurb_makeCurve`, `BKE_nurb_makeFaces`, `BKE_curve_minmax` and what they need.

//! Legacy curves made into points with a direction, tilt and radius: what bevels are swept along
//! and paths are measured on.

use crate::anim_enums::HD_VECT;
use crate::curve::{forward_diff_bezier, nurb_handle_calc_ex};
use crate::id_read::IdReader;
use crate::key::curve_position_weights;
use crate::rig_enums::*;
use blenlib::Float3;
use blenlib::math_base::safe_acosf;
use blenlib::math_rotation::{
    Quat, axis_angle_to_quat, interp_qt, mul_qt, mul_qt_v3, normalize_qt, tri_to_quat, vec_to_quat,
};
use blenlib::math_vector::{
    angle_normalized_v3v3, bisect_v3, compare, cross_v3, interp4_v3, is_zero, len_v3v3, madd_v3_fl, minmax, negate_v3,
    normalize_v3, sub_v3,
};
use dna::{BPoint, BezTriple, Ptr};
use rayon::prelude::*;

/// `KEY_CU_EASE`: the tilt or radius goes smoothly from one point to the next.
const KEY_CU_EASE: i16 = 3;
/// Points nearer than this to the one before are left out.
const THRESHOLD: f32 = 0.00001;

/// `Nurb`: one spline of a legacy curve.
#[derive(Clone, Default)]
pub struct Nurb {
    /// `eNurbType`.
    pub kind: i16,
    /// `flag & CU_SMOOTH`.
    pub is_smooth: bool,
    pub mat_nr: i16,
    /// `eNurbKnotFlag`.
    pub flagu: i16,
    pub flagv: i16,
    pub pntsu: usize,
    pub pntsv: usize,
    pub resolu: usize,
    pub resolv: usize,
    pub orderu: usize,
    pub orderv: usize,
    pub tilt_interp: i16,
    pub radius_interp: i16,
    /// The letter it is of, in text.
    pub charidx: i32,
    pub bezt: Vec<BezTriple>,
    pub bp: Vec<BPoint>,
    pub knotsu: Vec<f32>,
    pub knotsv: Vec<f32>,
}

/// What shapes the mesh of a curve beside its splines.
#[derive(Clone, Debug)]
pub struct CurveShape {
    /// `offset - 1`: how far the outline goes out to the side.
    pub widfac: f32,
    pub extrude: f32,
    pub bevel_radius: f32,
    /// `bevresol`, and the mode: `CU_BEV_MODE_*`.
    pub bevel_resolution: usize,
    pub bevel_mode: u8,
    /// There is a bevel object (of any kind).
    pub has_bevel_object: bool,
    /// The places of the bevel's own profile (`bevel_profile->segments`), for `CU_BEV_MODE_CURVE_PROFILE`.
    pub profile: Vec<[f32; 2]>,
    /// `CU_TAPER_RADIUS_*`.
    pub taper_radius_mode: u8,
    /// Where the bevel starts and ends, and what that counts: `CU_BEVFAC_MAP_*`.
    pub factors: [f32; 2],
    pub factor_mappings: [u8; 2],
    /// `CU_FILL_SOLVER_*`, `CU_FILL_RULE_*`.
    pub fill_solver: u8,
    pub fill_rule: u8,
    /// The resolutions for rendering; nothing for the splines' own.
    pub render_resolution: [usize; 2],
}

impl Default for CurveShape {
    fn default() -> Self {
        CurveShape {
            widfac: 0.0,
            extrude: 0.0,
            bevel_radius: 0.0,
            bevel_resolution: 0,
            bevel_mode: CU_BEV_MODE_ROUND,
            has_bevel_object: false,
            profile: Vec::new(),
            taper_radius_mode: CU_TAPER_RADIUS_OVERRIDE,
            factors: [0.0, 1.0],
            factor_mappings: [CU_BEVFAC_MAP_RESOLU; 2],
            fill_solver: CU_FILL_SOLVER_SWEEP_LINE,
            fill_rule: CU_FILL_RULE_EVEN_ODD,
            render_resolution: [0; 2],
        }
    }
}

/// `Curve`: a legacy curve, as far as its splines go.
#[derive(Clone, Default)]
pub struct Curve {
    /// `eCurveFlag`.
    pub flag: i32,
    /// How many frames its path takes, and where on it things are.
    pub pathlen: i32,
    pub ctime: f32,
    pub twist_mode: i16,
    pub twist_smooth: f32,
    pub shape: CurveShape,
    pub nurbs: Vec<Nurb>,
}

fn size(n: i32) -> usize {
    usize::try_from(n).unwrap_or(0)
}

impl Nurb {
    #[must_use]
    pub fn is_cyclic(&self) -> bool {
        self.flagu & CU_NURB_CYCLIC != 0
    }

    /// `SEGMENTSU`.
    #[must_use]
    pub fn segments(&self) -> usize {
        if self.is_cyclic() { self.pntsu } else { self.pntsu.saturating_sub(1) }
    }

    /// `KNOTSU`.
    fn knot_count(&self) -> usize {
        self.orderu + self.pntsu + if self.is_cyclic() { self.orderu.saturating_sub(1) } else { 0 }
    }

    /// `KNOTSV`.
    fn knot_count_v(&self) -> usize {
        self.orderv + self.pntsv + if self.is_cyclic_v() { self.orderv.saturating_sub(1) } else { 0 }
    }

    #[must_use]
    pub fn is_cyclic_v(&self) -> bool {
        self.flagv & CU_NURB_CYCLIC != 0
    }

    /// `nurb_check_valid`.
    fn check_valid(&self, pnts: usize, order: usize, flag: i16) -> bool {
        if pnts <= 1 {
            return false;
        }
        if self.kind == CU_NURBS {
            if pnts < order {
                return false;
            }
            if flag & CU_NURB_BEZIER != 0 {
                if flag & CU_NURB_CYCLIC != 0 {
                    return pnts.checked_rem(order.saturating_sub(1)) == Some(0);
                }
                return flag & CU_NURB_ENDPOINT != 0 || pnts > order;
            }
        }
        true
    }

    /// `BKE_nurb_check_valid_u`.
    #[must_use]
    pub fn is_valid_u(&self) -> bool {
        self.check_valid(self.pntsu, self.orderu, self.flagu)
    }

    /// `BKE_nurb_check_valid_uv`.
    #[must_use]
    pub fn is_valid_uv(&self) -> bool {
        self.is_valid_u() && (self.pntsv <= 1 || self.check_valid(self.pntsv, self.orderv, self.flagv))
    }

    /// `calchandlesNurb_intern`: recalculates the handles of a Bézier spline that follow from the
    /// points beside them.
    pub fn handles_calc(&mut self, handle_sel_flag: u8, skip_align: bool) {
        let points: Vec<Float3> = self.bezt.iter().map(|b| b.vec[1]).collect();
        let (n, cyclic) = (points.len(), self.is_cyclic());
        if self.kind != CU_BEZIER || n < 2 {
            return;
        }
        for (i, b) in self.bezt.iter_mut().enumerate() {
            let prev = if i == 0 { if cyclic { points.last() } else { None } } else { points.get(i - 1) };
            let next = if i + 1 == n { if cyclic { points.first() } else { None } } else { points.get(i + 1) };
            nurb_handle_calc_ex(b, prev.copied(), next.copied(), handle_sel_flag, false, skip_align, 0);
        }
    }

    /// `BKE_nurb_knot_calc_u`, and for surfaces `BKE_nurb_knot_calc_v`.
    pub fn knots_calc(&mut self) {
        self.knotsu = calcknots(self.pntsu, self.orderu, self.flagu, self.knot_count());
        if self.pntsv > 1 {
            self.knotsv = calcknots(self.pntsv, self.orderv, self.flagv, self.knot_count_v());
        }
    }

    fn read(r: &IdReader<'_>, nu: &dna::Nurb) -> Nurb {
        let n = nu.pntsu.saturating_mul(nu.pntsv);
        let mut nurb = Nurb {
            kind: nu.r#type,
            is_smooth: nu.flag & CU_SMOOTH != 0,
            mat_nr: nu.mat_nr,
            flagu: nu.flagu,
            flagv: nu.flagv,
            pntsu: size(nu.pntsu),
            pntsv: size(nu.pntsv),
            resolu: size(i32::from(nu.resolu)),
            resolv: size(i32::from(nu.resolv)),
            orderu: size(i32::from(nu.orderu)),
            orderv: size(i32::from(nu.orderv)),
            tilt_interp: nu.tilt_interp,
            radius_interp: nu.radius_interp,
            charidx: nu.charidx,
            bezt: r.structs(nu.bezt, nu.pntsu),
            bp: r.structs(nu.bp, n),
            knotsu: Vec::new(),
            knotsv: Vec::new(),
        };
        if nurb.kind == CU_NURBS && nurb.is_valid_u() {
            let count = nurb.knot_count();
            nurb.knotsu = r.array(nu.knotsu, i32::try_from(count).unwrap_or(0));
            if nurb.knotsu.len() != count {
                nurb.knots_calc();
            }
        }
        if nurb.kind == CU_NURBS && nurb.pntsv > 1 && nurb.is_valid_uv() {
            let count = nurb.knot_count_v();
            nurb.knotsv = r.array(nu.knotsv, i32::try_from(count).unwrap_or(0));
            if nurb.knotsv.len() != count {
                nurb.knotsv = calcknots(nurb.pntsv, nurb.orderv, nurb.flagv, count);
            }
        }
        // Never more points than there are.
        nurb.pntsu = if nurb.kind == CU_BEZIER { nurb.bezt.len() } else { nurb.pntsu.min(nurb.bp.len()) };
        nurb
    }
}

impl Curve {
    /// Reads a legacy curve.
    #[must_use]
    pub fn read(r: &IdReader<'_>, cu: &dna::Curve) -> Curve {
        let nurbs = r.list::<dna::Nurb>(cu.nurb).iter().map(|(_, nu)| Nurb::read(r, nu)).collect();
        Curve { nurbs, ..Curve::settings(cu) }
    }

    /// A legacy curve without splines: for text, which makes its own.
    #[must_use]
    pub fn settings(cu: &dna::Curve) -> Curve {
        Curve {
            flag: cu.flag,
            pathlen: cu.pathlen,
            ctime: cu.ctime,
            twist_mode: cu.twist_mode,
            twist_smooth: cu.twist_smooth,
            shape: CurveShape {
                widfac: cu.offset - 1.0,
                extrude: cu.extrude,
                bevel_radius: cu.bevel_radius,
                bevel_resolution: size(i32::from(cu.bevresol)),
                bevel_mode: cu.bevel_mode,
                has_bevel_object: cu.bevobj != Ptr::NULL,
                profile: Vec::new(),
                taper_radius_mode: cu.taper_radius_mode,
                factors: [cu.bevfac1, cu.bevfac2],
                factor_mappings: [cu.bevfac1_mapping, cu.bevfac2_mapping],
                fill_solver: cu.fill_solver,
                fill_rule: cu.fill_rule,
                render_resolution: [size(i32::from(cu.resolu_ren)), size(i32::from(cu.resolv_ren))],
            },
            nurbs: Vec::new(),
        }
    }

    /// `CU_DO_RADIUS`.
    fn do_radius(&self) -> bool {
        let shape = &self.shape;
        let has_bevel = shape.has_bevel_object || shape.extrude != 0.0 || shape.bevel_radius != 0.0;
        self.flag & (CU_PATH_RADIUS | CU_3D) != 0 || has_bevel
    }

    /// The resolutions of a spline, which rendering may have its own for.
    pub(crate) fn resolution(&self, nu: &Nurb, for_render: bool) -> [usize; 2] {
        let [u, v] = self.shape.render_resolution.map(|r| if for_render { r } else { 0 });
        [if u != 0 { u } else { nu.resolu }, if v != 0 { v } else { nu.resolv }]
    }

    /// `BKE_curve_minmax` with the radius of the points.
    #[must_use]
    pub fn bounds(&self) -> Option<[Float3; 2]> {
        if self.nurbs.is_empty() {
            return None;
        }
        let (mut min, mut max) = ([f32::MAX; 3], [f32::MIN; 3]);
        for nu in &self.nurbs {
            if nu.kind == CU_BEZIER {
                for b in &nu.bezt {
                    let [left, p, right] = b.vec;
                    for p in [p.map(|v| v + b.radius), p.map(|v| v - b.radius), left, right] {
                        minmax(&mut min, &mut max, p);
                    }
                }
            } else {
                for b in &nu.bp {
                    let [x, y, z, _] = b.vec;
                    let radius = if nu.pntsv == 1 { b.radius } else { 0.0 };
                    minmax(&mut min, &mut max, [x + radius, y + radius, z + radius]);
                    minmax(&mut min, &mut max, [x - radius, y - radius, z - radius]);
                }
            }
        }
        Some([min, max])
    }
}

/// `calcknots`.
#[must_use]
pub fn calcknots(pnts: usize, order: usize, flag: i16, knot_count: usize) -> Vec<f32> {
    let (cyclic, bezier) = (flag & CU_NURB_CYCLIC != 0, flag & CU_NURB_BEZIER != 0);
    let end_point = flag & CU_NURB_ENDPOINT != 0;
    if pnts == 0 || order == 0 {
        return Vec::new();
    }
    let repeat_inner = if bezier { order - 1 } else { 1 };
    let head = if end_point {
        order - usize::from(cyclic)
    } else if bezier {
        repeat_inner.min(2)
    } else {
        1
    };
    let tail = if cyclic {
        2 * order - 1
    } else if end_point {
        order
    } else {
        0
    };
    let mut knots = Vec::with_capacity(knot_count);
    let (mut current, mut r) = (0.0, head);
    if end_point && cyclic {
        knots.push(current);
        current += 1.0;
    }
    while knots.len() < knot_count.saturating_sub(tail) {
        knots.push(current);
        r = r.saturating_sub(1);
        if r == 0 {
            current += 1.0;
            r = repeat_inner;
        }
    }
    let first = knots.first().copied().unwrap_or(0.0);
    for i in 0..tail {
        let knot = knots.get(i).copied().unwrap_or(0.0);
        knots.push(current + (knot - first));
    }
    knots
}

/// `basisNurb`: the weight of each point at a place, and the first and last that have one.
fn basis_nurb(t: f32, order: usize, pnts: usize, knots: &[f32], basis: &mut [f32]) -> Option<(usize, usize)> {
    let knot = |i: usize| knots.get(i).copied().unwrap_or(0.0);
    let opp2 = order + pnts - 1;
    let t = if t < knot(0) { knot(0) } else { t.min(knot(opp2)) };
    basis.fill(0.0);
    // The first non-empty interval the place is in.
    let at = (0..opp2).find(|&i| knot(i) != knot(i + 1) && t >= knot(i) && t <= knot(i + 1));
    let (i1, mut i2) = match at {
        Some(i) => {
            *basis.get_mut(i)? = 1.0;
            (i.saturating_sub(order + 1), i)
        }
        None => (0, 0),
    };
    for j in 2..=order {
        if i2 + j >= order + pnts {
            i2 = opp2 - j;
        }
        for i in i1..=i2 {
            let (b, next) = (*basis.get(i)?, *basis.get(i + 1)?);
            let d = if b != 0.0 { ((t - knot(i)) * b) / (knot(i + j - 1) - knot(i)) } else { 0.0 };
            let e = if next != 0.0 { ((knot(i + j) - t) * next) / (knot(i + j) - knot(i + 1)) } else { 0.0 };
            *basis.get_mut(i)? = d + e;
        }
    }
    let used = |i: &usize| basis.get(*i).is_some_and(|b| *b > 0.0);
    Some(((i1..=i2).find(used)?, (i1..=i2).rev().find(used)?))
}

/// `BevPoint`: a point of a curve after its resolution is applied.
#[derive(Clone, Copy, Debug, Default)]
pub struct BevPoint {
    pub vec: Float3,
    pub tilt: f32,
    pub radius: f32,
    pub weight: f32,
    /// The distance to the point before, when lengths are asked for.
    pub offset: f32,
    /// The direction, and the side that the tilt is measured from.
    pub dir: Float3,
    pub tan: Float3,
    pub quat: Quat,
    /// Of flat curves: the sideways direction, longer in corners so that the sides stay as far out.
    pub sina: f32,
    pub cosa: f32,
    /// It is at the same place as the next one.
    dupe_tag: bool,
}

/// `BevList`: the points of one spline.
#[derive(Clone, Debug, Default)]
pub struct BevList {
    pub points: Vec<BevPoint>,
    /// `poly` isn't -1: it is closed.
    pub is_cyclic: bool,
    /// The places it goes around count as a hole (an odd number of splines around it).
    pub hole: bool,
    /// The points are in the opposite order of the spline's.
    pub reversed: bool,
    /// `seglen`, `segbevcount`: the length of the spline from one of its points to the next, and how many
    /// points of the list that is. Only when the bevel's start or end counts lengths.
    pub segments: Vec<(f32, i32)>,
    charidx: i32,
}

/// `BKE_nurb_makeCurve`: the points of a NURBS curve.
pub(crate) fn make_nurbs_curve(nu: &Nurb, resolu: usize) -> Vec<BevPoint> {
    let count = resolu * nu.segments();
    let cyclic = nu.is_cyclic();
    let mut points = vec![BevPoint::default(); count];
    if nu.knotsu.is_empty() || nu.orderu > nu.pntsu || nu.orderu == 0 {
        return points;
    }
    let knot = |i: usize| nu.knotsu.get(i).copied().unwrap_or(0.0);
    let ustart = knot(nu.orderu - 1);
    let uend = knot(if cyclic { nu.pntsu + nu.orderu - 1 } else { nu.pntsu });
    let ustep = (uend - ustart) / (count as i32 - i32::from(!cyclic)) as f32;
    let cycl = if cyclic { nu.orderu - 1 } else { 0 };
    let mut basis = vec![0.0; nu.knot_count() + 1];
    let mut u = ustart;
    for point in &mut points {
        if let Some((start, end)) = basis_nurb(u, nu.orderu, nu.pntsu + cycl, &nu.knotsu, &mut basis) {
            let bp = |i: usize| nu.bp.get(if i >= nu.pntsu { i - nu.pntsu } else { i });
            let mut weights: Vec<f32> =
                (start..=end).map(|i| basis.get(i).copied().unwrap_or(0.0) * bp(i).map_or(0.0, |p| p.vec[3])).collect();
            let sumdiv = weights.iter().fold(0.0f32, |s, w| s + w);
            if sumdiv != 0.0 && !(1.0 - 1e-6..=1.0 + 1e-6).contains(&sumdiv) {
                weights.iter_mut().for_each(|w| *w /= sumdiv);
            }
            for (i, w) in (start..=end).zip(weights) {
                if let Some(p) = bp(i).filter(|_| w != 0.0) {
                    let [x, y, z, _] = p.vec;
                    point.vec = madd_v3_fl(point.vec, [x, y, z], w);
                    point.tilt += w * p.tilt;
                    point.radius += w * p.radius;
                    point.weight += w * p.weight;
                }
            }
        }
        u += ustep;
    }
    points
}

/// The places from the start to the end of a direction of a surface, and for each the first and last point
/// that has a weight and the weights.
fn surface_basis(knots: &[f32], order: usize, pnts: usize, cyclic: bool, total: usize) -> Vec<(usize, Vec<f32>)> {
    let knot = |i: usize| knots.get(i).copied().unwrap_or(0.0);
    let start = knot(order - 1);
    let end = knot(if cyclic { pnts + order - 1 } else { pnts });
    let step = (end - start) / (total as i32 - i32::from(!cyclic)) as f32;
    let cycl = if cyclic { order - 1 } else { 0 };
    let mut basis = vec![0.0; knots.len() + 1];
    let mut place = start;
    (0..total)
        .map(|_| {
            let used = basis_nurb(place, order, pnts + cycl, knots, &mut basis);
            place += step;
            let (first, last) = used.unwrap_or((1, 0));
            (first, basis.get(first..=last).unwrap_or(&[]).to_vec())
        })
        .collect()
}

/// `BKE_nurb_makeFaces`: the points of a NURBS surface, `pntsv * resolv` in each of `pntsu * resolu` rows.
#[must_use]
pub fn make_nurbs_faces(nu: &Nurb, resolu: usize, resolv: usize) -> Vec<Float3> {
    let (totu, totv) = (nu.pntsu * resolu, nu.pntsv * resolv);
    let mut points = vec![[0.0; 3]; totu * totv];
    let is_short = |order: usize, pnts: usize| order == 0 || order > pnts;
    if nu.knotsu.is_empty()
        || nu.knotsv.is_empty()
        || is_short(nu.orderu, nu.pntsu)
        || is_short(nu.orderv, nu.pntsv)
        || points.is_empty()
    {
        return points;
    }
    let is_rational = nu.bp.iter().any(|p| p.vec[3] != 1.0);
    let basis_u = surface_basis(&nu.knotsu, nu.orderu, nu.pntsu, nu.is_cyclic(), totu);
    let basis_v = surface_basis(&nu.knotsv, nu.orderv, nu.pntsv, nu.is_cyclic_v(), totv);
    let wrap = |i: usize, n: usize| if i >= n { i - n } else { i };
    points.par_chunks_mut(totv).zip(&basis_u).with_min_len(64_usize.div_ceil(totv)).for_each(|(row, (istart, bu))| {
        let mut weights = Vec::new();
        for (point, (jstart, bv)) in row.iter_mut().zip(&basis_v) {
            weights.clear();
            let mut sumdiv = 0.0f32;
            for (j, v) in (*jstart..).zip(bv) {
                for (i, u) in (*istart..).zip(bu) {
                    let Some(bp) = nu.bp.get(nu.pntsu * wrap(j, nu.pntsv) + wrap(i, nu.pntsu)) else { continue };
                    let [x, y, z, w] = bp.vec;
                    let weight = if is_rational { u * v * w } else { u * v };
                    sumdiv += weight;
                    weights.push((weight, [x, y, z]));
                }
            }
            for &(weight, co) in &weights {
                let weight = if is_rational { weight / sumdiv } else { weight };
                if weight != 0.0 {
                    *point = madd_v3_fl(*point, co, weight);
                }
            }
        }
    });
    points
}

/// `tilt_bezpart`: tilt, radius and weight between two points of a Bézier curve. `tilt` and
/// `radius` tell which of those the curve has.
fn tilt_bezpart(nu: &Nurb, [prev, next]: [usize; 2], resolu: usize, [tilt, radius]: [bool; 2], out: &mut [BevPoint]) {
    if !tilt && !radius {
        return;
    }
    let last = nu.bezt.len().saturating_sub(1);
    let cyclic = nu.is_cyclic();
    let before = if prev == 0 { if cyclic { last } else { prev } } else { prev - 1 };
    let after = if next == last { if cyclic { 0 } else { next } } else { next + 1 };
    let (Some(p0), Some(p1), Some(p2), Some(p3)) =
        (nu.bezt.get(before), nu.bezt.get(prev), nu.bezt.get(next), nu.bezt.get(after))
    else {
        return;
    };
    let between = |kind: i16, fac: f32, v: [f32; 4]| {
        if kind == KEY_CU_EASE {
            return v[1] + (v[2] - v[1]) * (3.0 * fac * fac - 2.0 * fac * fac * fac);
        }
        let t = curve_position_weights(fac, kind);
        t[0] * v[0] + t[1] * v[1] + t[2] * v[2] + t[3] * v[3]
    };
    let dfac = 1.0 / resolu as f32;
    let mut fac = 0.0f32;
    for point in out.iter_mut().take(resolu) {
        if tilt {
            point.tilt = between(nu.tilt_interp, fac, [p0.tilt, p1.tilt, p2.tilt, p3.tilt]);
        }
        if radius {
            point.radius = between(nu.radius_interp, fac, [p0.radius, p1.radius, p2.radius, p3.radius]);
        }
        point.weight = between(KEY_CU_EASE, fac, [0.0, p1.weight, p2.weight, 0.0]);
        fac += dfac;
    }
}

/// The points of a Bézier spline (the middle part of `BKE_curve_bevelList_make`).
fn make_bezier_curve(nu: &Nurb, resolu: usize, has: [bool; 2], tangents: bool, by_length: bool) -> Vec<BevPoint> {
    let last = nu.bezt.len().saturating_sub(1);
    let mut points: Vec<BevPoint> = Vec::with_capacity(nu.segments() * resolu + 1);
    let at = |b: &BezTriple| BevPoint {
        vec: b.vec[1],
        tilt: b.tilt,
        radius: b.radius,
        weight: b.weight,
        ..Default::default()
    };
    let (mut prev, first) = if nu.is_cyclic() { (last, 0) } else { (0, 1) };
    // What the part before left for the first point of the next one.
    let mut offset = 0.0;
    let mut tan = [0.0; 3];
    for next in first..=last {
        let (Some(a), Some(b)) = (nu.bezt.get(prev), nu.bezt.get(next)) else { break };
        if a.h2 == HD_VECT && b.h1 == HD_VECT {
            points.push(BevPoint { offset, tan, ..at(a) });
            offset = len_v3v3(a.vec[1], b.vec[1]);
            tan = [0.0; 3];
        } else {
            let control = [a.vec[1], a.vec[2], b.vec[0], b.vec[1]];
            let start = points.len();
            let vecs = forward_diff_bezier(&control, resolu);
            points.extend(vecs.iter().take(resolu).map(|&vec| BevPoint { vec, ..Default::default() }));
            let part = points.get_mut(start..).unwrap_or(&mut []);
            tilt_bezpart(nu, [prev, next], resolu, has, part);
            if tangents {
                // `forward_diff_bezier_cotangent`.
                let cotangent = |t: f32| {
                    let w = [-6.0 * t + 6.0, 18.0 * t - 12.0, -18.0 * t + 6.0, 6.0 * t];
                    normalize_v3(interp4_v3(control[0], control[1], control[2], control[3], w)).0
                };
                for (a, p) in part.iter_mut().enumerate() {
                    p.tan = cotangent(a as f32 / resolu as f32);
                }
                tan = cotangent(1.0);
            }
            if let Some(p) = part.first_mut() {
                p.offset = offset;
            }
            for (p, pair) in part.iter_mut().skip(1).zip(vecs.windows(2)) {
                if let [a, b] = pair {
                    p.offset = len_v3v3(*a, *b);
                }
            }
            offset = match vecs.as_slice() {
                [.., a, b] => len_v3v3(*a, *b),
                _ => 0.0,
            };
        }
        prev = next;
    }
    let dir = |a: Float3, b: Float3| normalize_v3(sub_v3(a, b)).0;
    if !nu.is_cyclic()
        && let Some(b) = nu.bezt.last()
    {
        points.push(BevPoint { offset, tan, dir: dir(b.vec[1], b.vec[0]), ..at(b) });
    }
    let before = if nu.is_cyclic() { nu.bezt.last() } else { nu.bezt.first() };
    if let (Some(p), Some(b)) = (points.first_mut(), before) {
        p.dir = dir(b.vec[2], b.vec[1]);
    }
    if !by_length {
        points.iter_mut().for_each(|p| p.offset = 0.0);
    }
    points
}

/// `bevlist_firstlast_direction_calc_from_bpoint`.
fn first_last_direction(nu: &Nurb, points: &mut [BevPoint]) {
    let co = |p: &BPoint| [p.vec[0], p.vec[1], p.vec[2]];
    let dir = |a: &BPoint, b: &BPoint| normalize_v3(sub_v3(co(a), co(b))).0;
    if let [a, b, ..] = nu.bp.as_slice()
        && let Some(p) = points.first_mut()
    {
        p.dir = dir(b, a);
    }
    if let [.., a, b] = nu.bp.get(..nu.pntsu).unwrap_or(&[])
        && let Some(p) = points.last_mut()
    {
        p.dir = dir(b, a);
    }
}

/// `BKE_curve_bevelList_make`: the points of each spline, in the order of the splines. One that is
/// not valid has no points.
#[must_use]
pub fn bevel_lists_make(cu: &Curve) -> Vec<BevList> {
    bevel_lists_make_ex(cu, false)
}

/// The lengths between a spline's points, from its list with the distances between all points.
fn segments(nu: &Nurb, points: &[BevPoint], resolu: usize) -> Vec<(f32, i32)> {
    let mut offsets = points.iter().skip(1).map(|p| p.offset);
    let is_straight = |i: usize| {
        nu.kind == CU_POLY
            || matches!(nu.bezt.get(i..i + 2), Some([a, b]) if nu.kind == CU_BEZIER && a.h2 == HD_VECT && b.h1 == HD_VECT)
    };
    (0..nu.segments())
        .map(|i| {
            if is_straight(i) {
                let len = offsets.next().unwrap_or(0.0);
                return (len, i32::from(len > THRESHOLD));
            }
            let far = offsets.by_ref().take(resolu).filter(|&o| o > THRESHOLD);
            far.fold((0.0, 0), |(len, count), o| (len + o, count + 1))
        })
        .collect()
}

/// [`bevel_lists_make`], with the resolution for rendering when that is asked for.
#[must_use]
pub fn bevel_lists_make_ex(cu: &Curve, for_render: bool) -> Vec<BevList> {
    let by_length = cu.shape.factor_mappings.iter().any(|&m| m != CU_BEVFAC_MAP_RESOLU);
    let do_tilt = cu.flag & CU_3D != 0;
    let do_radius = cu.do_radius();
    let mut lists = Vec::with_capacity(cu.nurbs.len());
    let mut resolu = 0;
    let mut by_offset = false;
    for nu in &cu.nurbs {
        let mut list = BevList { charidx: nu.charidx, ..Default::default() };
        if nu.is_valid_u() {
            [resolu, _] = cu.resolution(nu, for_render);
            list.is_cyclic = nu.is_cyclic();
            // Lengths are only looked at in open splines, and then the last one decides.
            by_offset = by_length && !list.is_cyclic;
            match nu.kind {
                CU_POLY => {
                    list.points = nu
                        .bp
                        .iter()
                        .take(nu.pntsu)
                        .map(|p| BevPoint {
                            vec: [p.vec[0], p.vec[1], p.vec[2]],
                            tilt: p.tilt,
                            radius: p.radius,
                            weight: p.weight,
                            ..Default::default()
                        })
                        .collect();
                }
                CU_BEZIER => {
                    let tangents = cu.twist_mode == CU_TWIST_TANGENT;
                    list.points = make_bezier_curve(nu, resolu, [do_tilt, do_radius], tangents, by_offset);
                }
                CU_NURBS if nu.pntsv == 1 => {
                    list.points = make_nurbs_curve(nu, resolu);
                    for p in &mut list.points {
                        p.tilt = if do_tilt { p.tilt } else { 0.0 };
                        p.radius = if do_radius { p.radius } else { 0.0 };
                    }
                }
                _ => {}
            }
            if nu.kind != CU_BEZIER {
                if by_offset {
                    let mut before = list.points.first().map(|p| p.vec);
                    for p in &mut list.points {
                        p.offset = before.map_or(0.0, |b| len_v3v3(b, p.vec));
                        before = Some(p.vec);
                    }
                }
                if !list.is_cyclic {
                    first_last_direction(nu, &mut list.points);
                }
            }
            if by_offset {
                list.segments = segments(nu, &list.points, resolu);
            }
        }
        lists.push(list);
    }
    for list in &mut lists {
        remove_doubles(list, resolu, by_offset);
    }
    sort_polygons(&mut lists, cu.flag & CU_3D == 0);
    for list in &mut lists {
        match list.points.as_mut_slice() {
            [] => {}
            [p] => p.quat = [1.0, 0.0, 0.0, 0.0],
            [a, b] => {
                if cu.flag & CU_3D == 0 {
                    let [x, y] = [b.vec[0] - a.vec[0], b.vec[1] - a.vec[1]];
                    let side = calc_bevel_sin_cos([x, y], [-x, -y]);
                    ([a.sina, a.cosa], [b.sina, b.cosa]) = (side, side);
                }
                make_segment_3d(a, b);
            }
            _ if cu.flag & CU_3D == 0 => make_list_2d(list),
            _ => make_list_3d(list, (resolu as f32 * cu.twist_smooth) as i32, cu.twist_mode),
        }
    }
    lists
}

/// Points at the same place as the next one go.
fn remove_doubles(list: &mut BevList, resolu: usize, by_offset: bool) {
    let n = list.points.len();
    if n == 0 {
        return;
    }
    let threshold = THRESHOLD / resolu as f32;
    let same = |a: &BevPoint, b: &BevPoint| {
        if by_offset { b.offset.abs() < THRESHOLD } else { compare(a.vec, b.vec, threshold) }
    };
    let mut tags: Vec<bool> = list.points.windows(2).map(|p| matches!(p, [a, b] if same(a, b))).collect();
    // The last one of a closed spline, against the first.
    let last = match (list.points.last(), list.points.first()) {
        (Some(a), Some(b)) if list.is_cyclic => same(a, b),
        _ => false,
    };
    tags.push(last);
    // A closed spline's pairs are one less than its points: the last pair isn't looked at.
    if let Some(tag) = tags.iter_mut().rev().nth(1).filter(|_| list.is_cyclic) {
        *tag = false;
    }
    for (p, tag) in list.points.iter_mut().zip(tags) {
        p.dupe_tag = tag;
    }
    list.points.retain(|p| !p.dupe_tag);
}

/// Finds which closed splines are holes in others, and lets the outlines and holes of flat curves
/// go around in opposite directions.
fn sort_polygons(lists: &mut [BevList], flat: bool) {
    /// `BevelSort`.
    struct Sort {
        list: usize,
        left: f32,
        dir: bool,
    }
    let mut sort: Vec<Sort> = Vec::new();
    for (i, list) in lists.iter().enumerate().filter(|(_, l)| l.is_cyclic && !l.points.is_empty()) {
        let n = list.points.len();
        let x = |i: usize| list.points.get(i % n).map_or([0.0; 3], |p| p.vec);
        let mut leftmost = 0;
        for k in 0..n {
            if x(leftmost)[0] > x(k)[0] {
                leftmost = k;
            }
        }
        // The turn at the leftmost point.
        let (p0, p1, p2) = (x(leftmost + n - 1), x(leftmost), x(leftmost + 1));
        let inp = (p1[0] - p0[0]) * (p0[1] - p2[1]) + (p0[1] - p1[1]) * (p0[0] - p2[0]);
        sort.push(Sort { list: i, left: p1[0], dir: inp > 0.0 });
    }
    blenlib::sort::qsort(&mut sort, &mut |a, b| a.left.partial_cmp(&b.left).unwrap_or(std::cmp::Ordering::Equal));
    for a in 1..sort.len() {
        let (before, rest) = sort.split_at(a);
        let Some(this) = rest.first().and_then(|s| lists.get(s.list)) else { continue };
        let around = before
            .iter()
            .rev()
            .filter_map(|s| lists.get(s.list))
            .find(|outer| outer.charidx == this.charidx && is_inside(outer, this));
        let hole = around.map(|outer| !outer.hole);
        if let (Some(hole), Some(list)) = (hole, rest.first().and_then(|s| lists.get_mut(s.list))) {
            list.hole = hole;
        }
    }
    if flat {
        for s in &sort {
            if let Some(list) = lists.get_mut(s.list).filter(|l| l.hole == s.dir) {
                list.points.reverse();
                list.reversed = true;
            }
        }
    }
}

/// `bevelinside`: whether the first point of `inner` is inside of `outer`, seen from above.
fn is_inside(outer: &BevList, inner: &BevList) -> bool {
    let Some([x, y, _]) = inner.points.first().map(|p| p.vec) else { return false };
    let far = x + 1000.0;
    let (mut left, mut right) = (0, 0);
    let Some(mut prev) = outer.points.last().map(|p| p.vec) else { return false };
    for p in outer.points.iter().map(|p| p.vec) {
        let (min, max) = if p[1] < prev[1] { (p[1], prev[1]) } else { (prev[1], p[1]) };
        if min != max && min <= y && max >= y {
            // `cu_isectLL` with a level line to the right.
            let deler = -((x - far) * (prev[1] - p[1]));
            if deler != 0.0 {
                let lambda = -(((prev[1] - y) * (x - far)) / deler);
                if lambda != 0.0 {
                    if lambda * (p[0] - prev[0]) + prev[0] < x { left += 1 } else { right += 1 }
                }
            }
        }
        prev = p;
    }
    left & 1 != 0 && right & 1 != 0
}

/// `vec_to_quat` with Z backwards along the curve and Y up.
fn along(dir: Float3) -> Quat {
    vec_to_quat(dir, 5, 1)
}

/// `make_bevel_list_segment_3D`.
fn make_segment_3d(a: &mut BevPoint, b: &mut BevPoint) {
    let dir = normalize_v3(sub_v3(b.vec, a.vec)).0;
    for p in [a, b] {
        p.dir = dir;
        p.quat = normalize_qt(mul_qt(axis_angle_to_quat(dir, p.tilt), along(dir)));
    }
}

impl BevList {
    /// Each point with the ones before and after it; the last one first for a closed spline, as the
    /// original goes around.
    fn around(&self) -> Vec<[usize; 3]> {
        let n = self.points.len();
        if self.is_cyclic {
            (0..n).map(|i| [(i + n - 2) % n, (i + n - 1) % n, i]).collect()
        } else {
            (1..n.saturating_sub(1)).map(|i| [i - 1, i, i + 1]).collect()
        }
    }

    fn at(&self, i: usize) -> BevPoint {
        self.points.get(i).copied().unwrap_or_default()
    }

    fn set(&mut self, i: usize, change: impl FnOnce(&mut BevPoint)) {
        if let Some(p) = self.points.get_mut(i) {
            change(p);
        }
    }

    /// `bevel_list_calc_bisect`: the direction at each point, between those to the points beside it.
    fn calc_bisect(&mut self) {
        for [a, b, c] in self.around() {
            let dir = bisect_v3(self.at(a).vec, self.at(b).vec, self.at(c).vec);
            self.set(b, |p| p.dir = dir);
        }
        // The ends have theirs from the handles, except when those have no length.
        if !self.is_cyclic {
            let n = self.points.len();
            for (end, other, from, to) in [(0, 1, 0, 1), (n - 1, n - 2, n - 2, n - 1)] {
                if is_zero(self.at(end).dir) {
                    let (dir, len) = normalize_v3(sub_v3(self.at(to).vec, self.at(from).vec));
                    let dir = if len == 0.0 { self.at(other).dir } else { dir };
                    self.set(end, |p| p.dir = dir);
                }
            }
        }
    }

    /// The same order as the original's loops over all points: the last one first.
    fn last_first(&self) -> impl Iterator<Item = (usize, usize)> + use<> {
        let n = self.points.len();
        (0..n).map(move |i| ((i + n - 2) % n, (i + n - 1) % n))
    }

    /// `minimum_twist_between_two_points`.
    fn minimum_twist(&mut self, i: usize, prev: usize) {
        let (cur, before) = (self.at(i), self.at(prev));
        let angle = angle_normalized_v3v3(before.dir, cur.dir);
        let quat = if angle > 0.0 {
            mul_qt(axis_angle_to_quat(cross_v3(before.dir, cur.dir), angle), before.quat)
        } else {
            before.quat
        };
        self.set(i, |p| p.quat = quat);
    }

    /// `make_bevel_list_3D_minimum_twist`.
    fn twist_minimum(&mut self) {
        self.calc_bisect();
        let n = self.points.len();
        let fresh = if self.is_cyclic { 1 } else { 2 };
        for (k, (before, i)) in self.last_first().enumerate() {
            if k < fresh {
                let quat = along(self.at(i).dir);
                self.set(i, |p| p.quat = quat);
            } else {
                self.minimum_twist(i, before);
            }
        }
        if !self.is_cyclic {
            // The ends from the points beside them.
            self.minimum_twist(0, 1);
            self.minimum_twist(n - 1, n - 2);
            return;
        }
        // The twist that is left where the ends meet is spread over the whole.
        let (first, last) = (self.at(n - 1), self.at(n - 2));
        let vec_1 = normalize_v3(mul_qt_v3(first.quat, [0.0, 1.0, 0.0])).0;
        let vec_2 = normalize_v3(mul_qt_v3(last.quat, [0.0, 1.0, 0.0])).0;
        let angle = angle_normalized_v3v3(first.dir, last.dir);
        let vec_2 = mul_qt_v3(axis_angle_to_quat(cross_v3(last.dir, first.dir), angle), vec_2);
        let mut angle = angle_normalized_v3v3(vec_1, vec_2);
        let cross = normalize_v3(cross_v3(vec_1, vec_2)).0;
        if angle_normalized_v3v3(first.dir, cross) < 90.0f32.to_radians() {
            angle = -angle;
        }
        for (k, (_, i)) in self.last_first().enumerate() {
            let nr = n - 1 - k;
            let fac = angle * (1.0 - (nr as f32 / n as f32));
            let p = self.at(i);
            let quat = mul_qt(axis_angle_to_quat(p.dir, fac), p.quat);
            self.set(i, |p| p.quat = quat);
        }
    }

    /// `make_bevel_list_3D_tangent`.
    fn twist_tangent(&mut self) {
        self.calc_bisect();
        // `bevel_list_flip_tangents`.
        for (before, i) in self.last_first() {
            if angle_normalized_v3v3(self.at(before).tan, self.at(i).tan) > 90.0f32.to_radians() {
                self.set(i, |p| p.tan = negate_v3(p.tan));
            }
        }
        // Perpendicular to the direction.
        for p in &mut self.points {
            p.tan = normalize_v3(cross_v3(cross_v3(p.tan, p.dir), p.dir)).0;
            p.quat = tri_to_quat([0.0; 3], normalize_v3(cross_v3(p.tan, p.dir)).0, p.tan);
        }
    }

    /// `bevel_list_smooth`.
    fn smooth(&mut self, iterations: i32) {
        for _ in 0..iterations {
            let around = self.around();
            let Some(&[first, ..]) = around.first() else { return };
            let mut before = self.at(first).quat;
            for [_, i, next] in around {
                let p = self.at(i);
                let q = normalize_qt(interp_qt(before, self.at(next).quat, 0.5));
                let zaxis = mul_qt_v3(q, [0.0, 0.0, 1.0]);
                let cross = cross_v3(zaxis, p.dir);
                let q2 = normalize_qt(axis_angle_to_quat(cross, angle_normalized_v3v3(zaxis, p.dir)));
                before = p.quat;
                let quat = normalize_qt(interp_qt(p.quat, mul_qt(q2, q), 0.5));
                self.set(i, |p| p.quat = quat);
            }
        }
    }
}

/// `make_bevel_list_3D`.
fn make_list_3d(list: &mut BevList, smooth_iter: i32, twist_mode: i16) {
    match twist_mode {
        CU_TWIST_TANGENT => list.twist_tangent(),
        CU_TWIST_MINIMUM => list.twist_minimum(),
        _ => {
            // `make_bevel_list_3D_zup`.
            list.calc_bisect();
            list.points.iter_mut().for_each(|p| p.quat = along(p.dir));
        }
    }
    list.smooth(smooth_iter);
    // `bevel_list_apply_tilt`.
    for p in &mut list.points {
        p.quat = normalize_qt(mul_qt(axis_angle_to_quat(p.dir, p.tilt), p.quat));
    }
}

/// `calc_bevel_sin_cos`: the sideways direction between those to a point from the ones beside it.
fn calc_bevel_sin_cos([x1, y1]: [f32; 2], [x2, y2]: [f32; 2]) -> [f32; 2] {
    let length = |x: f32, y: f32| {
        let len = (x * x + y * y).sqrt();
        if len == 0.0 { 1.0 } else { len }
    };
    let (t01, t02) = (length(x1, y1), length(x2, y2));
    let (x1, y1, x2, y2) = (x1 / t01, y1 / t01, x2 / t02, y2 / t02);
    let cos = x1 * x2 + y1 * y2;
    let angle = if cos.abs() >= 1.0 { std::f32::consts::FRAC_PI_2 } else { safe_acosf(cos) / 2.0 };
    let sin = angle.sin();
    let sin = if sin == 0.0 { 1.0 } else { sin };
    let (x3, y3) = (x1 - x2, y1 - y2);
    let (x3, y3) = if x3 == 0.0 && y3 == 0.0 {
        (y1, -x1)
    } else {
        let len = (x3 * x3 + y3 * y3).sqrt();
        (x3 / len, y3 / len)
    };
    [-y3 / sin, x3 / sin]
}

/// `make_bevel_list_2D`.
fn make_list_2d(list: &mut BevList) {
    for [a, b, c] in list.around() {
        let [before, at, after] = [a, b, c].map(|i| list.at(i).vec);
        let to = |p: Float3| [at[0] - p[0], at[1] - p[1]];
        let side = calc_bevel_sin_cos(to(before), to(after));
        let dir = bisect_v3(before, at, after);
        list.set(b, |p| {
            [p.sina, p.cosa] = side;
            p.dir = dir;
        });
    }
    if !list.is_cyclic {
        for i in [0, list.points.len().saturating_sub(1)] {
            list.set(i, |p| {
                let angle = p.dir[0].atan2(p.dir[1]) - std::f32::consts::FRAC_PI_2;
                (p.sina, p.cosa) = (angle.sin(), angle.cos());
            });
        }
    }
    list.points.iter_mut().for_each(|p| p.quat = along(p.dir));
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::Zeroable;

    #[test]
    fn knots_and_points_of_a_nurbs_curve() {
        // With end points, the curve starts and ends on the first and last point.
        assert_eq!(calcknots(4, 4, CU_NURB_ENDPOINT, 8), [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0]);
        assert_eq!(calcknots(4, 3, 0, 7), [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert_eq!(calcknots(4, 3, CU_NURB_CYCLIC, 9).len(), 9);
        let point = |x: f32, y: f32| BPoint { vec: [x, y, 0.0, 1.0], radius: 1.0, ..Zeroable::zeroed() };
        let mut nu = Nurb {
            kind: CU_NURBS,
            flagu: CU_NURB_ENDPOINT,
            pntsu: 4,
            pntsv: 1,
            resolu: 4,
            orderu: 4,
            bp: vec![point(0.0, 0.0), point(1.0, 0.0), point(1.0, 1.0), point(2.0, 1.0)],
            ..Default::default()
        };
        nu.knots_calc();
        let lists = bevel_lists_make(&Curve { flag: CU_3D, nurbs: vec![nu], ..Default::default() });
        let points = &lists[0].points;
        assert_eq!(points.len(), 12);
        assert_eq!(points[0].vec, [0.0; 3]);
        assert!(len_v3v3(points[11].vec, [2.0, 1.0, 0.0]) < 1e-6);
        assert!(points.iter().all(|p| (p.radius - 1.0).abs() < 1e-6));
    }
}
