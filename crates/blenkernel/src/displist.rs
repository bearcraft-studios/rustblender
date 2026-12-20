// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/displist.cc (v5.3.1), without the modifiers
// (`BKE_curve_calc_modifiers_pre` and most of `curve_calc_modifiers_post`), which are the object's: the splines
// given are those after shape keys and the modifiers on points, and the mesh is the one before the rest.

//! Curve, surface and text objects as lines, grids and triangles (display lists), and from them their mesh.

use crate::anim_enums::HD_VECT;
use crate::curve::forward_diff_bezier;
use crate::curve_bevel::{BevelObject, curve_bevel_make};
use crate::curve_bevlist::{BevList, BevPoint, Curve, Nurb, bevel_lists_make_ex, make_nurbs_curve, make_nurbs_faces};
use crate::curve_legacy_convert::curve_legacy_to_curves;
use crate::curve_to_mesh_convert::curve_to_wire_mesh;
use crate::curves_geometry::CurvesGeometry;
use crate::mesh_convert::displist_to_mesh;
use crate::mesh_data::MeshData;
use crate::rig_enums::*;
use blenlib::Float3;
use blenlib::delaunay_2d::{CDT_ORIG_EDGES, CDT_ORIG_VERTS, CdtInput, CdtOutput, CdtResult, delaunay_2d_calc};
use blenlib::hash_tables::{hash_pair, map_order};
use blenlib::math_rotation::{interp_qt, mul_qt_v3};
use blenlib::math_vector::{interp_v3, len_squared_v3, minmax, negate_v3};
use blenlib::offset_indices::OffsetIndices;
use blenlib::scanfill::{SCANFILL_CALC_HOLES, SCANFILL_CALC_POLYS, SCANFILL_CALC_REMOVE_DOUBLES, ScanFillContext};
use dna::BezTriple;
use rayon::prelude::*;
use std::collections::{BTreeMap, VecDeque};

// `DispList.flag`.
/// The rows of a grid are closed, and the first row follows on the last.
pub const DL_CYCL_U: i16 = 1 << 0;
pub const DL_CYCL_V: i16 = 1 << 1;
/// The first or last line along the spline is one to fill.
pub const DL_FRONT_CURVE: i16 = 1 << 2;
pub const DL_BACK_CURVE: i16 = 1 << 3;
/// The points are in the opposite order of the spline's, as those of holes are.
pub const DL_REVERSED: i16 = 1 << 4;

/// `DispList.type`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DispKind {
    /// `DL_POLY`: a closed line.
    Poly,
    /// `DL_SEGM`: an open line.
    Segm,
    /// `DL_SURF`: a grid of `parts` rows of `nr` points.
    Surf,
    /// `DL_INDEX3`: `parts` triangles.
    Index3,
}

/// `DispList`.
#[derive(Clone, Debug)]
pub struct DispList {
    pub kind: DispKind,
    /// `DL_*`.
    pub flag: i16,
    pub parts: usize,
    pub nr: usize,
    /// The material's number.
    pub col: i16,
    /// The letter it is of, in text.
    pub charidx: i32,
    /// `rt & CU_SMOOTH`.
    pub is_smooth: bool,
    pub verts: Vec<Float3>,
    /// The triangles; [`Self::surf_indices`] has the faces of a grid.
    pub index: Vec<i32>,
}

impl DispList {
    /// One line.
    #[must_use]
    pub fn line(kind: DispKind, flag: i16, verts: Vec<Float3>) -> DispList {
        let nr = verts.len();
        DispList { kind, flag, parts: 1, nr, col: 0, charidx: 0, is_smooth: false, verts, index: Vec::new() }
    }

    /// With the material and letter of a spline.
    fn of(self, nu: &Nurb) -> DispList {
        DispList { col: nu.mat_nr, charidx: nu.charidx, ..self }
    }

    /// `displist_surf_indices`: the faces of a grid (`BKE_displist_surfindex_get` for all its rows).
    #[must_use]
    pub fn surf_indices(&self) -> Vec<[i32; 4]> {
        let (nr, parts) = (self.nr as i32, self.parts as i32);
        let (cyclic_u, cyclic_v) = (self.flag & DL_CYCL_U != 0, self.flag & DL_CYCL_V != 0);
        let mut index = Vec::with_capacity(self.verts.len());
        for a in 0..if cyclic_v { parts } else { parts - 1 } {
            let row = nr * a;
            let next = if a == parts - 1 { 0 } else { row + nr };
            let mut before = if cyclic_u { nr - 1 } else { 0 };
            for b in i32::from(!cyclic_u)..nr {
                index.push([row + b, row + before, next + before, next + b]);
                before = b;
            }
        }
        index
    }
}

/// `BKE_displist_minmax`: nothing without any points.
#[must_use]
pub fn displist_minmax(lists: &[DispList]) -> Option<[Float3; 2]> {
    let mut bounds: Option<[Float3; 2]> = None;
    for &v in lists.iter().flat_map(|dl| &dl.verts) {
        let [min, max] = bounds.get_or_insert([v, v]);
        minmax(min, max, v);
    }
    bounds
}

/// The points of a Bezier spline, without tilts and radiuses (a part of `curve_to_displist`).
fn bezier_verts(bezt: &[BezTriple], resolution: usize, is_cyclic: bool) -> Vec<Float3> {
    let mut verts = Vec::with_capacity(bezt.len() * resolution + 1);
    let part = |verts: &mut Vec<Float3>, a: &BezTriple, b: &BezTriple| {
        if a.h2 == HD_VECT && b.h1 == HD_VECT {
            verts.push(a.vec[1]);
        } else {
            let points = forward_diff_bezier(&[a.vec[1], a.vec[2], b.vec[0], b.vec[1]], resolution);
            verts.extend(points.into_iter().take(resolution));
        }
    };
    for pair in bezt.windows(2) {
        if let [a, b] = pair {
            part(&mut verts, a, b);
        }
    }
    if let (Some(first), Some(last)) = (bezt.first(), bezt.last()) {
        if is_cyclic { part(&mut verts, last, first) } else { verts.push(last.vec[1]) }
    }
    verts
}

/// `curve_to_displist`: each spline as a line.
fn curve_to_displist(cu: &Curve, for_render: bool) -> VecDeque<DispList> {
    let mut lists = VecDeque::with_capacity(cu.nurbs.len());
    for nu in cu.nurbs.iter().filter(|nu| nu.is_valid_u()) {
        let [resolution, _] = cu.resolution(nu, for_render);
        let is_cyclic = nu.is_cyclic();
        let (verts, is_closed) = match nu.kind {
            CU_BEZIER => {
                let verts = bezier_verts(&nu.bezt, resolution, is_cyclic);
                let is_closed = is_cyclic && verts.len() != 2;
                (verts, is_closed)
            }
            CU_NURBS => (make_nurbs_curve(nu, resolution).iter().map(|p| p.vec).collect(), is_cyclic),
            CU_POLY => {
                let verts: Vec<Float3> = nu.bp.iter().take(nu.pntsu).map(|p| [p.vec[0], p.vec[1], p.vec[2]]).collect();
                let is_closed = is_cyclic && verts.len() != 2;
                (verts, is_closed)
            }
            _ => continue,
        };
        lists.push_back(DispList::line(if is_closed { DispKind::Poly } else { DispKind::Segm }, 0, verts).of(nu));
    }
    lists
}

/// `displist_fill_scanfill`, for the outlines of one letter and material.
fn fill_scanfill_group(group: &[&DispList], normal: Float3, flip_normal: bool) -> Option<DispList> {
    let mut fill = ScanFillContext::new();
    let mut total = 0;
    for dl in group {
        fill.poly_nr = fill.poly_nr.wrapping_add(1);
        let first = total;
        for &co in &dl.verts {
            let v = fill.vert_add(co);
            if v > first {
                fill.edge_add(v - 1, v);
            }
            total += 1;
        }
        if total > first {
            fill.edge_add(total - 1, first);
        }
    }
    let flags = SCANFILL_CALC_REMOVE_DOUBLES | SCANFILL_CALC_POLYS | SCANFILL_CALC_HOLES;
    let triangles = fill.calc_ex(flags, Some(normal));
    if total == 0 || triangles == 0 {
        return None;
    }
    // The filling leaves the points in an order of its own.
    let mut place = vec![0_i32; total];
    let mut verts = Vec::with_capacity(total);
    for (i, &v) in fill.vert_order().iter().enumerate() {
        verts.push(fill.vert_co(v)?);
        *place.get_mut(v)? = i as i32;
    }
    let mut index = Vec::with_capacity(3 * triangles);
    for &[a, b, c] in &fill.faces {
        let [b, c] = if flip_normal { [c, b] } else { [b, c] };
        for v in [a, b, c] {
            index.push(*place.get(v)?);
        }
    }
    Some(filled(group, verts, index))
}

/// The triangles that fill some outlines.
fn filled(group: &[&DispList], verts: Vec<Float3>, index: Vec<i32>) -> DispList {
    let flag = group.iter().fold(0, |flag, dl| flag | dl.flag) & (DL_BACK_CURVE | DL_FRONT_CURVE);
    DispList {
        is_smooth: group.iter().any(|dl| dl.is_smooth),
        col: group.first().map_or(0, |dl| dl.col),
        parts: index.len() / 3,
        index,
        ..DispList::line(DispKind::Index3, flag, verts)
    }
}

/// `isect_vert_calc_z`: the height where outlines cross, from the first of them that the edge is of. `starts` has
/// where the points of each outline begin.
fn crossing_height(
    co: [f64; 2],
    edge: Option<usize>,
    result: &CdtResult<f64>,
    group: &[&DispList],
    starts: &[i32],
    verts: &[[f64; 2]],
) -> f32 {
    let offset = result.face_edge_offset;
    for &id in edge.and_then(|e| result.edge_orig.get(e)).map_or(&[][..], Vec::as_slice) {
        if id < offset || offset == 0 {
            continue;
        }
        let (face, corner) = ((id / offset) as usize - 1, (id % offset) as usize);
        let (Some(dl), Some(&start)) = (group.get(face), starts.get(face)) else { continue };
        if corner >= dl.nr {
            continue;
        }
        let ends = [corner, (corner + 1) % dl.nr];
        let [p0, p1] = ends.map(|v| verts.get(start as usize + v).copied().unwrap_or_default());
        let [z0, z1] = ends.map(|v| dl.verts.get(v).map_or(0.0, |v| v[2]));
        let along = [p1[0] - p0[0], p1[1] - p0[1]];
        let length_squared = along[0] * along[0] + along[1] * along[1];
        let t = if length_squared < 1e-16 {
            0.5
        } else {
            let to = [co[0] - p0[0], co[1] - p0[1]];
            ((to[0] * along[0] + to[1] * along[1]) / length_squared).clamp(0.0, 1.0)
        };
        return z0 + (t as f32 * (z1 - z0));
    }
    0.0
}

/// `displist_fill_cdt_process_group`.
fn fill_cdt_group(group: &[&DispList], flip_normal: bool, output: CdtOutput) -> Option<DispList> {
    let mut starts = vec![0_i32];
    let mut corners: Vec<i32> = Vec::new();
    for dl in group {
        let start = corners.len() as i32;
        let range = start..start + dl.nr as i32;
        // Holes go around the other way for the faces along them; here the turns count.
        if dl.flag & DL_REVERSED != 0 {
            corners.extend(range.rev())
        } else {
            corners.extend(range)
        }
        starts.push(corners.len() as i32);
    }
    let points: Vec<Float3> = group.iter().flat_map(|dl| &dl.verts).copied().collect();
    let verts: Vec<[f64; 2]> = points.iter().map(|v| [f64::from(v[0]), f64::from(v[1])]).collect();
    let input = CdtInput {
        verts: &verts,
        edges: &[],
        faces: OffsetIndices::new(&starts),
        face_verts: &corners,
        epsilon: 1e-8,
        needed_ids: CDT_ORIG_VERTS | CDT_ORIG_EDGES,
    };
    let result = delaunay_2d_calc(&input, output);
    if result.faces.is_empty() {
        return None;
    }
    let first_z = points.first().map_or(0.0, |v| v[2]);
    let is_level = points.iter().all(|v| v[2] == first_z);
    // For each place where outlines cross an edge there that is from one.
    let mut edge_of: Vec<Option<usize>> = vec![None; if is_level { 0 } else { result.verts.len() }];
    if !is_level {
        for (e, edge) in result.edges.iter().enumerate() {
            if result.edge_orig.get(e).is_none_or(Vec::is_empty) {
                continue;
            }
            for v in edge.iter().filter_map(|&v| usize::try_from(v).ok()) {
                if let (Some(of), Some(true)) = (edge_of.get_mut(v), result.vert_orig.get(v).map(Vec::is_empty)) {
                    *of = Some(e);
                }
            }
        }
    }
    let out = result.verts.iter().enumerate().map(|(i, &co)| {
        let orig = result.vert_orig.get(i).and_then(|v| v.first());
        if let Some(&orig) = orig {
            return points.get(orig as usize).copied().unwrap_or_default();
        }
        let height = || crossing_height(co, edge_of.get(i).copied().flatten(), &result, group, &starts, &verts);
        [co[0] as f32, co[1] as f32, if is_level { first_z } else { height() }]
    });
    let mut index = Vec::with_capacity(3 * result.faces.len());
    for face in &result.faces {
        if let &[a, b, c] = face.as_slice() {
            index.extend(if flip_normal { [a, b, c] } else { [a, c, b] });
        }
    }
    Some(filled(group, out.collect(), index))
}

/// How outlines are filled.
#[derive(Clone, Copy)]
struct Filling {
    solver: u8,
    rule: u8,
}

impl Filling {
    /// `BKE_displist_fill`: triangles for the closed lines of `outlines`, those of each letter and material by
    /// themselves. The original puts each at the front of a list, so the last is first there.
    fn fill(self, outlines: &[&DispList], normal: Float3, flip_normal: bool) -> Vec<DispList> {
        let lines = outlines.iter().copied().filter(|dl| dl.kind == DispKind::Poly);
        if self.solver != CU_FILL_SOLVER_CDT {
            // Letter after letter, material after material.
            let mut groups: BTreeMap<(i32, i16), Vec<&DispList>> = BTreeMap::new();
            for dl in lines.filter(|dl| dl.charidx >= 0 && dl.col >= 0) {
                groups.entry((dl.charidx, dl.col)).or_default().push(dl);
            }
            let groups: Vec<_> = groups.into_values().collect();
            return groups.par_iter().filter_map(|g| fill_scanfill_group(g, normal, flip_normal)).collect();
        }
        let output = match self.rule {
            CU_FILL_RULE_NONZERO => CdtOutput::InsideWithHolesNonzero,
            _ => CdtOutput::InsideWithHoles,
        };
        // In the order of the original's hash table.
        let mut found: BTreeMap<(i32, i16), usize> = BTreeMap::new();
        let mut groups: Vec<Vec<&DispList>> = Vec::new();
        let mut hashes = Vec::new();
        for dl in lines {
            let i = *found.entry((dl.charidx, dl.col)).or_insert_with(|| {
                hashes.push(hash_pair(dl.charidx, i32::from(dl.col)));
                groups.push(Vec::new());
                groups.len() - 1
            });
            if let Some(group) = groups.get_mut(i) {
                group.push(dl);
            }
        }
        let order = map_order(&hashes, 1);
        order.par_iter().filter_map(|&i| fill_cdt_group(groups.get(i)?, flip_normal, output)).collect()
    }
}

/// Puts each at the front, as the original does: the last one ends up first.
fn push_front(lists: &mut VecDeque<DispList>, new: Vec<DispList>) {
    new.into_iter().for_each(|dl| lists.push_front(dl));
}

/// `bevels_to_filledpoly`: fills the front and back of flat curves with a bevel.
fn bevels_to_filledpoly(cu: &Curve, filling: Filling, lists: &mut VecDeque<DispList>) {
    let (mut front, mut back) = (Vec::new(), Vec::new());
    let is_open_tube =
        |dl: &&DispList| dl.kind == DispKind::Surf && dl.flag & (DL_CYCL_U | DL_CYCL_V) == DL_CYCL_V && dl.nr > 0;
    for dl in lists.iter().filter(is_open_tube) {
        let side = |of: &mut Vec<DispList>, which: i16, at: usize| {
            let verts = dl.verts.iter().skip(at).step_by(dl.nr).copied().collect();
            let line = DispList::line(DispKind::Poly, which | (dl.flag & DL_REVERSED), verts);
            of.push(DispList { col: dl.col, charidx: dl.charidx, ..line });
        };
        if cu.flag & CU_BACK != 0 && dl.flag & DL_BACK_CURVE != 0 {
            side(&mut front, DL_BACK_CURVE, 0);
        }
        if cu.flag & CU_FRONT != 0 && dl.flag & DL_FRONT_CURVE != 0 {
            side(&mut back, DL_FRONT_CURVE, dl.nr - 1);
        }
    }
    for (side, flip_normal) in [(front, true), (back, false)] {
        let side: Vec<&DispList> = side.iter().collect();
        push_front(lists, filling.fill(&side, [0.0, 0.0, -1.0], flip_normal));
    }
}

/// `CU_DO_2DFILL`.
fn is_filled(cu: &Curve) -> bool {
    cu.flag & CU_3D == 0 && cu.flag & (CU_FRONT | CU_BACK) != 0
}

/// `curve_to_filledpoly`.
fn curve_to_filledpoly(cu: &Curve, lists: &mut VecDeque<DispList>) {
    if !is_filled(cu) {
        return;
    }
    let filling = Filling { solver: cu.shape.fill_solver, rule: cu.shape.fill_rule };
    if lists.front().is_some_and(|dl| dl.kind == DispKind::Surf) {
        bevels_to_filledpoly(cu, filling, lists);
    }
    let outlines: Vec<&DispList> = lists.iter().collect();
    let new = filling.fill(&outlines, [0.0, 0.0, -1.0], false);
    push_front(lists, new);
}

/// `displist_calc_taper`: the radius `fac` of the way along the first line of the taper object. It goes from the
/// left to the right, and is 1 if there is nothing to go by.
#[must_use]
pub fn displist_calc_taper(taper: &[DispList], fac: f32) -> f32 {
    let line = taper.first().and_then(|dl| dl.verts.get(..dl.nr)).unwrap_or(&[]);
    let (Some(first), Some(last)) = (line.first(), line.last()) else { return 1.0 };
    let (minx, dx) = (first[0], last[0] - first[0]);
    if dx > 0.0 {
        let mut before: Option<&Float3> = None;
        for p in line {
            let fac2 = (p[0] - minx) / dx;
            if fac2 >= fac {
                if let Some(q) = before {
                    let fac1 = (q[0] - minx) / dx;
                    if fac1 != fac2 {
                        return p[1] * (fac1 - fac) / (fac1 - fac2) + q[1] * (fac - fac2) / (fac1 - fac2);
                    }
                }
                return p[1];
            }
            before = Some(p);
        }
        return last[1];
    }
    1.0
}

/// `rotateBevelPiece`: the bevel's shape at a point, or between it and the next.
fn bevel_piece(
    cu: &Curve,
    point: &BevPoint,
    next: Option<(&BevPoint, f32)>,
    shape: &DispList,
    radius_factor: f32,
    out: &mut Vec<Float3>,
) {
    let widfac = cu.shape.widfac;
    let at = next.map_or(point.vec, |(next, blend)| interp_v3(point.vec, next.vec, blend));
    if cu.flag & CU_3D != 0 {
        let quat = next.map_or(point.quat, |(next, blend)| interp_qt(point.quat, next.quat, blend));
        out.extend(shape.verts.iter().map(|fp| {
            let vec = mul_qt_v3(quat, [fp[1] + widfac, fp[2], 0.0]);
            [at[0] + radius_factor * vec[0], at[1] + radius_factor * vec[1], at[2] + radius_factor * vec[2]]
        }));
        return;
    }
    let (sina, cosa) = next.map_or((point.sina, point.cosa), |(next, blend)| {
        let between = |a: f32, b: f32| b * blend + a * (1.0 - blend);
        (between(point.sina, next.sina), between(point.cosa, next.cosa))
    });
    out.extend(shape.verts.iter().map(|fp| {
        let side = radius_factor * (widfac + fp[1]);
        [at[0] + side * sina, at[1] + side * cosa, at[2] + radius_factor * fp[2]]
    }));
}

/// The part of a spline that has a bevel: from which point, how many, and how far the first and last one are moved
/// towards those beside them (1 is not at all).
#[derive(Clone, Copy, Debug, PartialEq)]
struct BevelRange {
    start: i32,
    steps: i32,
    first_blend: f32,
    last_blend: f32,
}

/// `calc_bevfac_segment_mapping`: `bevfac` counts the pieces between the spline's points, weighed by their lengths.
fn segment_mapping(list: &BevList, bevfac: f32, length: f32) -> (i32, f32) {
    let last = list.points.len() as i32 - 1;
    let mut normsum = 0.0f32;
    let mut count = 0;
    let mut segments = list.segments.iter();
    while count < last {
        let Some(&(len, points)) = segments.next() else { break };
        let normlen = len / length;
        if normsum + normlen > bevfac {
            let at = count as f32 + (bevfac - normsum) / normlen * points as f32;
            return (at as i32, at - (at as i32) as f32);
        }
        normsum += normlen;
        count += points;
    }
    ((bevfac * last as f32) as i32, 0.0)
}

/// `calc_bevfac_spline_mapping`: `bevfac` is a part of the spline's length.
fn spline_mapping(list: &BevList, bevfac: f32, length: f32) -> (i32, f32) {
    let target = bevfac * length;
    let mut len = 0.0f32;
    let mut at = 0;
    let mut offset = 0.0;
    for next in 1..=list.points.len() {
        // The original looks at the place after the last point as well; there is nothing.
        offset = list.points.get(next).map_or(0.0, |p| p.offset);
        if len + offset > target {
            break;
        }
        len += offset;
        at += 1;
    }
    (at, (target - len) / offset)
}

/// `calc_bevfac_mapping`.
fn bevel_range(cu: &Curve, list: &BevList, nu: &Nurb) -> BevelRange {
    let nr = list.points.len() as i32;
    let [fac1, fac2] = cu.shape.factors;
    if nu.is_cyclic() || (fac1.min(fac2) == 0.0 && fac1.max(fac2) == 1.0) {
        return BevelRange { start: 0, steps: nr, first_blend: 1.0, last_blend: 1.0 };
    }
    let length = list.segments.iter().fold(0.0f32, |sum, s| sum + s.0);
    let place = |fac: f32, mapping: u8| match mapping {
        CU_BEVFAC_MAP_SEGMENT => segment_mapping(list, fac, length),
        CU_BEVFAC_MAP_SPLINE => spline_mapping(list, fac, length),
        _ => {
            let at = fac * (nr - 1) as f32;
            (at as i32, at - (at as i32) as f32)
        }
    };
    let [mapping1, mapping2] = cu.shape.factor_mappings;
    let (start, blend) = place(fac1, mapping1);
    let (end, last_blend) = place(fac2, mapping2);
    let first_blend = 1.0 - blend;
    let mut range = BevelRange { start, steps: end - start + 2, first_blend, last_blend };
    if end < start || (end == start && last_blend < 1.0 - first_blend) {
        range = BevelRange {
            start: end,
            steps: start - end + 2,
            first_blend: 1.0 - last_blend,
            last_blend: 1.0 - first_blend,
        };
    }
    if range.start + range.steps > nr {
        range.steps = nr - range.start;
        range.last_blend = 1.0;
    }
    range
}

/// The objects that shape a curve's bevel.
#[derive(Clone, Copy, Debug, Default)]
pub struct CurveObjects<'a> {
    /// The bevel object, if it is a curve.
    pub bevel: Option<BevelObject<'a>>,
    /// The display lists of the taper object, if there is one: empty for one that is not a curve.
    pub taper: Option<&'a [DispList]>,
}

/// The radius at step `a` of a bevel, which is point `i` of the list of `nr`.
fn radius_at(cu: &Curve, taper: Option<&[DispList]>, range: &BevelRange, [a, i, nr]: [i32; 3], radius: f32) -> f32 {
    let Some(taper) = taper else { return radius };
    let BevelRange { steps, first_blend, last_blend, .. } = *range;
    let fac = if cu.flag & CU_MAP_TAPER != 0 {
        let len = (steps - 3) as f32 + first_blend + last_blend;
        match a {
            0 => 0.0,
            _ if a == steps - 1 => 1.0,
            _ => (a as f32 - (1.0 - first_blend)) / len,
        }
    } else {
        let len = (nr - 1) as f32;
        let fac = i as f32 / len;
        match a {
            0 => fac + (1.0 - first_blend) / len,
            _ if a == steps - 1 => fac - (1.0 - last_blend) / len,
            _ => fac,
        }
    };
    let factor = displist_calc_taper(taper, fac);
    match cu.shape.taper_radius_mode {
        CU_TAPER_RADIUS_MULTIPLY => factor * radius,
        CU_TAPER_RADIUS_ADD => factor + radius,
        _ => factor,
    }
}

/// The bevel along one spline: the grids, and the filled ends.
fn sweep(
    cu: &Curve,
    (list, nu): (&BevList, &Nurb),
    shapes: &[DispList],
    taper: Option<&[DispList]>,
    filling: Filling,
) -> [Vec<DispList>; 2] {
    let nr = list.points.len() as i32;
    if nr == 0 {
        return Default::default();
    }
    let line = |kind: DispKind, flag: i16, verts: Vec<Float3>| DispList {
        is_smooth: nu.is_smooth,
        ..DispList::line(kind, flag, verts).of(nu)
    };
    let reversed = if list.reversed { DL_REVERSED } else { 0 };
    if shapes.is_empty() {
        // Only moved to the side.
        let widfac = cu.shape.widfac;
        let (kind, flag) =
            if list.is_cyclic { (DispKind::Poly, 0) } else { (DispKind::Segm, DL_FRONT_CURVE | DL_BACK_CURVE) };
        let moved = |p: &BevPoint| [p.vec[0] + widfac * p.sina, p.vec[1] + widfac * p.cosa, p.vec[2]];
        return [vec![line(kind, flag | reversed, list.points.iter().map(moved).collect())], Vec::new()];
    }
    let [fac1, fac2] = cu.shape.factors;
    if !nu.is_cyclic() && (fac2 - fac1).abs() < f32::EPSILON {
        return Default::default();
    }
    let range = bevel_range(cu, list, nu);
    let BevelRange { start, steps, first_blend, last_blend } = range;
    let point = |i: i32| usize::try_from(i).ok().and_then(|i| list.points.get(i)).copied().unwrap_or_default();
    let has_caps = cu.flag & CU_FILL_CAPS != 0 && !nu.is_cyclic();
    let mut grids = Vec::with_capacity(shapes.len());
    let (mut bottom, mut top) = (Vec::new(), Vec::new());
    let (mut bottom_no, mut top_no) = ([0.0; 3], [0.0; 3]);
    for shape in shapes {
        let mut verts: Vec<Float3> = Vec::with_capacity(shape.nr * usize::try_from(steps).unwrap_or(0));
        for (a, i) in (0..steps).zip(start..) {
            let p = point(i);
            let radius = radius_at(cu, taper, &range, [a, i, nr], p.radius);
            let beside;
            let towards = if a == 0 && i != nr - 1 {
                beside = point(i + 1);
                Some((&beside, 1.0 - first_blend))
            } else if a == steps - 1 && i != 0 {
                beside = point(i - 1);
                Some((&beside, 1.0 - last_blend))
            } else {
                None
            };
            let before = verts.len();
            bevel_piece(cu, &p, towards, shape, radius, &mut verts);
            // Points that aren't numbers have no direction.
            if has_caps && (a == 1 || a == steps - 1) && len_squared_v3(p.dir) > 0.0 {
                // `fillBevelCap`.
                let cap = |from: usize| {
                    let piece = verts.get(from..from + shape.nr).unwrap_or(&[]);
                    line(DispKind::Poly, 0, piece.to_vec())
                };
                if a == 1 {
                    bottom.push(cap(before - shape.nr));
                    bottom_no = p.dir;
                }
                if a == steps - 1 {
                    top.push(cap(before));
                    top_no = negate_v3(p.dir);
                }
            }
        }
        let mut flag = shape.flag & (DL_FRONT_CURVE | DL_BACK_CURVE) | reversed;
        if shape.kind == DispKind::Poly {
            flag |= DL_CYCL_U;
        }
        if list.is_cyclic && steps > 2 {
            flag |= DL_CYCL_V;
        }
        let parts = usize::try_from(steps).unwrap_or(0);
        grids.push(DispList { parts, nr: shape.nr, ..line(DispKind::Surf, flag, verts) });
    }
    let mut caps = Vec::new();
    for (cap, normal) in [(bottom, bottom_no), (top, top_no)] {
        let cap: Vec<&DispList> = cap.iter().collect();
        caps.extend(filling.fill(&cap, normal, false));
    }
    [grids, caps]
}

/// `evaluate_curve_type_object`: the display lists of a curve or text object. Its splines are those after shape keys
/// and the modifiers on points, without the hidden ones in edit mode.
#[must_use]
pub fn curve_displists(cu: &Curve, objects: &CurveObjects<'_>, for_render: bool) -> Vec<DispList> {
    let shapes = curve_bevel_make(cu, objects.bevel.as_ref());
    let mut lists;
    if shapes.is_empty() && cu.shape.widfac == 0.0 {
        lists = curve_to_displist(cu, for_render);
    } else {
        let filling = Filling { solver: cu.shape.fill_solver, rule: cu.shape.fill_rule };
        let along = bevel_lists_make_ex(cu, for_render);
        let swept: Vec<[Vec<DispList>; 2]> =
            along.par_iter().zip(&cu.nurbs).map(|spline| sweep(cu, spline, &shapes, objects.taper, filling)).collect();
        lists = VecDeque::new();
        for [grids, caps] in swept {
            lists.extend(grids);
            push_front(&mut lists, caps);
        }
    }
    curve_to_filledpoly(cu, &mut lists);
    lists.into()
}

/// `evaluate_surface_object`: the display lists of a surface object.
#[must_use]
pub fn surface_displists(cu: &Curve, for_render: bool) -> Vec<DispList> {
    let mut lists = VecDeque::new();
    for nu in cu.nurbs.iter().filter(|nu| nu.is_valid_uv()) {
        let [resolu, resolv] = cu.resolution(nu, for_render);
        let mut dl = if nu.pntsv == 1 {
            let kind = if nu.is_cyclic() { DispKind::Poly } else { DispKind::Segm };
            DispList::line(kind, 0, make_nurbs_curve(nu, resolu).iter().map(|p| p.vec).collect())
        } else {
            // The other way around than in the spline.
            let u = if nu.is_cyclic_v() { DL_CYCL_U } else { 0 };
            let v = if nu.is_cyclic() { DL_CYCL_V } else { 0 };
            let verts = make_nurbs_faces(nu, resolu, resolv);
            let (parts, nr) = (nu.pntsu * resolu, nu.pntsv * resolv);
            DispList { parts, nr, ..DispList::line(DispKind::Surf, u | v, verts) }
        };
        dl.is_smooth = nu.is_smooth;
        lists.push_back(dl.of(nu));
    }
    curve_to_filledpoly(cu, &mut lists);
    lists.into()
}

/// `do_curve_implicit_mesh_conversion`: whether a curve or text object is a mesh from here on, or stays curves.
/// `has_mesh_modifier` is whether a modifier that isn't of geometry nodes comes next, `is_text_edited` whether it is
/// in edit mode, where fast text editing (`CU_FAST`) goes without.
#[must_use]
pub fn is_converted_to_mesh(cu: &Curve, has_mesh_modifier: bool, is_text_edited: bool) -> bool {
    let shape = &cu.shape;
    if cu.flag & CU_FAST != 0 && is_text_edited {
        return false;
    }
    (shape.bevel_mode == CU_BEV_MODE_OBJECT && shape.has_bevel_object)
        || is_filled(cu)
        || shape.extrude != 0.0
        || shape.bevel_radius != 0.0
        || has_mesh_modifier
}

/// What a curve, surface or text object is before its modifiers.
#[derive(Clone, Debug)]
pub enum CurveGeometry {
    Mesh(MeshData),
    Curves(CurvesGeometry<'static>),
}

/// The first part of `curve_calc_modifiers_post`: a mesh from the display lists, always for surfaces, or the splines as
/// curves.
#[must_use]
pub fn curve_geometry(cu: &Curve, lists: &[DispList], is_surface: bool, to_mesh: bool) -> Option<CurveGeometry> {
    if is_surface || to_mesh {
        return Some(CurveGeometry::Mesh(displist_to_mesh(lists, is_filled(cu) && !is_surface)));
    }
    curve_legacy_to_curves(cu).map(CurveGeometry::Curves)
}

impl CurveGeometry {
    /// `mesh_new_from_evaluated_curve_type_object`: curves become edges.
    #[must_use]
    pub fn into_mesh(self) -> Option<MeshData> {
        match self {
            CurveGeometry::Mesh(mesh) => Some(mesh),
            CurveGeometry::Curves(curves) => curve_to_wire_mesh(&curves),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curve_bevlist::CurveShape;
    use bytemuck::Zeroable;
    use dna::BPoint;

    fn square(size: f32, flag: i32) -> Curve {
        let corners = [[0.0, 0.0], [size, 0.0], [size, size], [0.0, size]];
        let point = |&[x, y]: &[f32; 2]| BPoint { vec: [x, y, 0.0, 1.0], radius: 1.0, ..Zeroable::zeroed() };
        let nu = Nurb {
            kind: CU_POLY,
            flagu: CU_NURB_CYCLIC,
            pntsu: 4,
            pntsv: 1,
            resolu: 1,
            bp: corners.iter().map(point).collect(),
            ..Default::default()
        };
        Curve { flag, nurbs: vec![nu], ..Default::default() }
    }

    #[test]
    fn a_square_is_filled_and_extruded() {
        let mut cu = square(2.0, CU_FRONT | CU_BACK);
        for solver in [CU_FILL_SOLVER_SWEEP_LINE, CU_FILL_SOLVER_CDT] {
            cu.shape = CurveShape { fill_solver: solver, ..Default::default() };
            let lists = curve_displists(&cu, &CurveObjects::default(), false);
            assert_eq!(lists.iter().map(|dl| dl.kind).collect::<Vec<_>>(), [DispKind::Index3, DispKind::Poly]);
            assert_eq!((lists[0].parts, lists[0].nr), (2, 4));
            cu.shape.extrude = 0.5;
            let lists = curve_displists(&cu, &CurveObjects::default(), false);
            let mesh = curve_geometry(&cu, &lists, false, true).and_then(CurveGeometry::into_mesh).unwrap();
            // The front, the back and four sides; they don't share their points.
            assert_eq!((mesh.positions.len(), mesh.face_offsets.len() - 1), (16, 8));
            assert_eq!(displist_minmax(&lists), Some([[0.0, 0.0, -0.5], [2.0, 2.0, 0.5]]));
        }
    }

    #[test]
    fn a_taper_goes_from_left_to_right() {
        let taper = DispList::line(DispKind::Segm, 0, vec![[1.0, 0.5, 0.0], [2.0, 1.0, 0.0], [3.0, 2.0, 0.0]]);
        let at = |fac: f32| displist_calc_taper(std::slice::from_ref(&taper), fac);
        assert_eq!([at(0.0), at(0.25), at(0.5), at(1.0), at(2.0)], [0.5, 0.75, 1.0, 2.0, 2.0]);
        assert_eq!(displist_calc_taper(&[], 0.5), 1.0);
    }
}
