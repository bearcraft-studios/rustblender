// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/mesh_intersect.cc and BLI_mesh_intersect.hh (v5.3.1), with
// the tests of tests/BLI_mesh_intersect_test.cc. The map whose order shows in the result is
// after BLI_map.hh and BLI_probing_strategies.hh.

//! Cuts a mesh of triangles where they cross, exactly: afterwards triangles only meet at vertices and
//! edges. The exact booleans start with this.

use crate::delaunay_2d::{
    CDT_ORIG_EDGES, CDT_ORIG_FACES, CDT_ORIG_VERTS, CdtInput, CdtOutput, CdtResult, delaunay_2d_calc,
};
use crate::fraction::{Fraction, Fraction2, Fraction3, cross3, dot3, fractions, sub3};
use crate::kdopbvh::BVHTree;
use crate::math_geom::axis_dominant_v3_to_m3_negate;
use crate::math_vector::normalize_v3;
use crate::offset_indices::OffsetIndices;
use crate::polyfill::polyfill_calc;
use crate::threading::parallel_map;
use rustc_hash::{FxHashMap, FxHashSet};
use std::cmp::Ordering;

/// `NO_INDEX`.
pub const NO_INDEX: i32 = -1;

type Double3 = [f64; 3];

/// `meshintersect::Vert`.
#[derive(Clone, Debug)]
pub struct Vert {
    pub co_exact: Fraction3,
    pub co: Double3,
    /// The vertex of the input it is, or [`NO_INDEX`].
    pub orig: i32,
}

/// `meshintersect::Plane`: the points `p` with `norm . p + d = 0`.
#[derive(Clone, Debug)]
pub struct Plane {
    /// `norm_exact` and `d_exact`, once they are needed.
    pub exact: Option<(Fraction3, Fraction)>,
    pub norm: Double3,
    pub d: f64,
}

/// `meshintersect::Face`. Edge `i` goes from vertex `i` to the next one.
#[derive(Clone, Debug)]
pub struct Face {
    /// Numbers of the arena's vertices.
    pub verts: Vec<usize>,
    /// The edge of the input each edge is on, or [`NO_INDEX`].
    pub edge_orig: Vec<i32>,
    /// Whether each edge is where two faces cross.
    pub is_intersect: Vec<bool>,
    pub plane: Option<Plane>,
    /// The face of the input it is part of, or [`NO_INDEX`].
    pub orig: i32,
}

/// Where a vertex is, exactly and as floats: worked out on many threads before it is looked for.
#[derive(Clone, Debug, Default)]
pub(crate) struct Place {
    exact: Fraction3,
    approx: Double3,
}

impl Place {
    fn new(exact: Fraction3) -> Self {
        Place { approx: exact.each_ref().map(Fraction::to_f64), exact }
    }
}

impl From<Double3> for Place {
    fn from(co: Double3) -> Self {
        // (A fraction's zero has no sign.)
        Place { exact: fractions(co), approx: co.map(|x| x + 0.0) }
    }
}

/// `IMeshArena`: the vertices and faces of meshes that share them. Each place has one vertex.
#[derive(Clone, Debug, Default)]
pub struct IMeshArena {
    verts: Vec<Vert>,
    faces: Vec<Face>,
    /// The last vertex with the bits of a place as floats, and for each vertex the one before it with the same.
    by_co: FxHashMap<[u64; 3], usize>,
    same_co: Vec<usize>,
}

const NO_VERT: usize = usize::MAX;

impl IMeshArena {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn verts(&self) -> &[Vert] {
        &self.verts
    }

    #[must_use]
    pub fn faces(&self) -> &[Face] {
        &self.faces
    }

    #[must_use]
    pub fn vert(&self, v: usize) -> Option<&Vert> {
        self.verts.get(v)
    }

    #[must_use]
    pub fn face(&self, f: usize) -> Option<&Face> {
        self.faces.get(f)
    }

    /// The vertices of a triangle.
    fn tri(&self, f: usize) -> Option<[&Vert; 3]> {
        let &[a, b, c, ..] = self.faces.get(f)?.verts.as_slice() else { return None };
        Some([self.verts.get(a)?, self.verts.get(b)?, self.verts.get(c)?])
    }

    /// `IMeshArena::find_vert`.
    #[must_use]
    pub fn find_vert(&self, co: &Fraction3) -> Option<usize> {
        self.find_place(&Place { approx: co.each_ref().map(Fraction::to_f64), exact: co.clone() })
    }

    fn find_place(&self, place: &Place) -> Option<usize> {
        let mut v = *self.by_co.get(&place.approx.map(f64::to_bits))?;
        loop {
            if self.verts.get(v)?.co_exact == place.exact {
                return Some(v);
            }
            v = *self.same_co.get(v)?;
        }
    }

    /// `IMeshArena::add_or_find_vert`: a vertex that is there already keeps its `orig`.
    pub fn add_or_find_vert(&mut self, co: Fraction3, orig: i32) -> usize {
        self.add_or_find_place(&Place::new(co), orig)
    }

    pub(crate) fn add_or_find_place(&mut self, place: &Place, orig: i32) -> usize {
        if let Some(v) = self.find_place(place) {
            return v;
        }
        let v = self.verts.len();
        self.same_co.push(self.by_co.insert(place.approx.map(f64::to_bits), v).unwrap_or(NO_VERT));
        self.verts.push(Vert { co_exact: place.exact.clone(), co: place.approx, orig });
        v
    }

    /// The same for a place in floats.
    pub fn add_or_find_vert_f64(&mut self, co: Double3, orig: i32) -> usize {
        self.add_or_find_place(&Place::from(co), orig)
    }

    /// `IMeshArena::add_face`.
    pub fn add_face(&mut self, verts: Vec<usize>, orig: i32, edge_orig: Vec<i32>, is_intersect: Vec<bool>) -> usize {
        self.faces.push(Face { verts, edge_orig, is_intersect, plane: None, orig });
        self.faces.len() - 1
    }

    /// `Face::populate_plane`.
    pub fn populate_plane(&mut self, f: usize, need_exact: bool) {
        let plane = self.missing_plane(f, need_exact);
        if let (Some(plane), Some(face)) = (plane, self.faces.get_mut(f)) {
            face.plane = Some(plane);
        }
    }

    /// The plane of a face that doesn't have it yet.
    fn missing_plane(&self, f: usize, need_exact: bool) -> Option<Plane> {
        let face = self.faces.get(f)?;
        if face.plane.as_ref().is_some_and(|p| !need_exact || p.exact.is_some()) {
            return None;
        }
        let verts: Vec<&Vert> = face.verts.iter().filter_map(|&v| self.verts.get(v)).collect();
        let first = verts.first()?;
        Some(if need_exact {
            let norm = match *verts {
                [a, b, c] => cross3(&sub3(&a.co_exact, &c.co_exact), &sub3(&b.co_exact, &c.co_exact)),
                _ => cross_poly_exact(&verts),
            };
            let d = -&dot3(&norm, &first.co_exact);
            let (approx, approx_d) = (norm.each_ref().map(Fraction::to_f64), d.to_f64());
            Plane { exact: Some((norm, d)), norm: approx, d: approx_d }
        } else {
            let norm = match *verts {
                [a, b, c] => cross(sub(a.co, c.co), sub(b.co, c.co)),
                _ => cross_poly(&verts),
            };
            Plane { exact: None, norm, d: -dot(norm, first.co) }
        })
    }

    /// A face's normal, worked out when it isn't yet.
    fn normal(&mut self, f: usize) -> Double3 {
        self.populate_plane(f, false);
        self.faces.get(f).and_then(|f| f.plane.as_ref()).map_or([0.0; 3], |p| p.norm)
    }

    /// The exact plane of a face, which must have been worked out.
    fn exact_plane(&self, f: usize) -> Option<&(Fraction3, Fraction)> {
        self.faces.get(f)?.plane.as_ref()?.exact.as_ref()
    }
}

fn sub([ax, ay, az]: Double3, [bx, by, bz]: Double3) -> Double3 {
    [ax - bx, ay - by, az - bz]
}

fn dot([ax, ay, az]: Double3, [bx, by, bz]: Double3) -> f64 {
    ax * bx + ay * by + az * bz
}

fn cross([ax, ay, az]: Double3, [bx, by, bz]: Double3) -> Double3 {
    [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx]
}

/// `math::cross_poly`: Newell's method.
fn cross_poly(verts: &[&Vert]) -> Double3 {
    let before = verts.last().into_iter().chain(verts);
    before.zip(verts).fold([0.0; 3], |[x, y, z], (prev, curr)| {
        let ([px, py, pz], [cx, cy, cz]) = (prev.co, curr.co);
        [x + (py - cy) * (pz + cz), y + (pz - cz) * (px + cx), z + (px - cx) * (py + cy)]
    })
}

fn cross_poly_exact(verts: &[&Vert]) -> Fraction3 {
    let before = verts.last().into_iter().chain(verts);
    before.zip(verts).fold(Fraction3::default(), |[x, y, z], (prev, curr)| {
        let ([px, py, pz], [cx, cy, cz]) = (&prev.co_exact, &curr.co_exact);
        let part = |a: &Fraction, b: &Fraction, c: &Fraction, d: &Fraction| &(a - b) * &(c + d);
        [&x + &part(py, cy, pz, cz), &y + &part(pz, cz, px, cx), &z + &part(px, cx, py, cy)]
    })
}

/// `math::dominant_axis`.
pub(crate) fn dominant_axis<T: PartialOrd>([x, y, z]: [T; 3]) -> usize {
    if x > y {
        if x > z { 0 } else { 2 }
    } else if y > z {
        1
    } else {
        2
    }
}

/// `IMesh`: faces of an arena.
#[derive(Clone, Debug, Default)]
pub struct IMesh {
    /// Numbers of the arena's faces.
    pub faces: Vec<usize>,
    /// The vertices they use, once [`Self::populate_vert`] looked for them.
    verts: Vec<usize>,
    vert_to_index: FxHashMap<usize, usize>,
}

impl IMesh {
    #[must_use]
    pub fn new(faces: Vec<usize>) -> Self {
        IMesh { faces, ..Self::default() }
    }

    /// `IMesh::populate_vert`: those of the input first, in their order, then the new ones. (Where several
    /// have one `orig`, as they do from several meshes, they stay in the order the faces have them; what
    /// the original does there hangs on its library's sorting.)
    pub fn populate_vert(&mut self, arena: &IMeshArena) {
        if !self.verts.is_empty() {
            return;
        }
        let faces = self.faces.iter().filter_map(|&f| arena.face(f));
        let mut known = FxHashSet::default();
        let mut verts: Vec<usize> = faces.flat_map(|f| f.verts.iter().copied()).filter(|&v| known.insert(v)).collect();
        verts.sort_by_key(|&v| match arena.vert(v).map_or(NO_INDEX, |v| v.orig) {
            NO_INDEX => (true, 0, v),
            orig => (false, orig, 0),
        });
        self.vert_to_index = verts.iter().enumerate().map(|(i, &v)| (v, i)).collect();
        self.verts = verts;
    }

    /// The vertices, as numbers of the arena's.
    #[must_use]
    pub fn verts(&self) -> &[usize] {
        &self.verts
    }

    /// `IMesh::lookup_vert`: where a vertex of the arena is in [`Self::verts`].
    #[must_use]
    pub fn lookup_vert(&self, v: usize) -> Option<usize> {
        self.vert_to_index.get(&v).copied()
    }

    /// `IMesh::erase_face_positions`: takes some vertices out of face `f_index`. A face with fewer than
    /// three left becomes `None` here and gives `true`.
    pub fn erase_face_positions(
        faces: &mut [Option<usize>],
        f_index: usize,
        erase: &[bool],
        arena: &mut IMeshArena,
    ) -> bool {
        let Some(slot) = faces.get_mut(f_index) else { return false };
        let Some(face) = slot.and_then(|f| arena.face(f)) else { return false };
        let keep: Vec<usize> = (0..face.verts.len()).filter(|&i| erase.get(i) != Some(&true)).collect();
        if keep.len() == face.verts.len() {
            return false;
        }
        if keep.len() < 3 {
            *slot = None;
            return true;
        }
        let verts = keep.iter().filter_map(|&i| face.verts.get(i).copied()).collect();
        let edge_orig = keep.iter().filter_map(|&i| face.edge_orig.get(i).copied()).collect();
        let is_intersect = keep.iter().filter_map(|&i| face.is_intersect.get(i).copied()).collect();
        let orig = face.orig;
        *slot = Some(arena.add_face(verts, orig, edge_orig, is_intersect));
        false
    }
}

/// `BoundingBox`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BoundingBox {
    pub(crate) min: [f32; 3],
    pub(crate) max: [f32; 3],
}

impl BoundingBox {
    pub(crate) const EMPTY: Self = BoundingBox { min: [f32::MAX; 3], max: [-f32::MAX; 3] };

    pub(crate) fn combine(&mut self, other: &Self) {
        for (a, &b) in self.min.iter_mut().zip(&other.min) {
            *a = if b < *a { b } else { *a };
        }
        for (a, &b) in self.max.iter_mut().zip(&other.max) {
            *a = if *a < b { b } else { *a };
        }
    }

    /// How much bigger to make boxes around places with numbers up to `max_abs`.
    pub(crate) fn pad_for(max_abs: f64) -> f32 {
        let pad = if max_abs == 0.0 { f32::EPSILON } else { (f64::from(2.0 * f32::EPSILON) * max_abs) as f32 };
        pad * 10.0
    }

    pub(crate) fn expand(&mut self, pad: f32) {
        self.min = self.min.map(|x| x - pad);
        self.max = self.max.map(|x| x + pad);
    }

    /// `bbs_might_intersect`.
    pub(crate) fn might_intersect(&self, other: &Self) -> bool {
        let below = |a: &[f32; 3], b: &[f32; 3]| a.iter().zip(b).all(|(a, b)| a < b);
        below(&self.min, &other.max) && below(&other.min, &self.max)
    }
}

/// `calc_face_bounding_boxes`: a little bigger than the faces, as the floats are rounded.
pub(crate) fn calc_face_bounding_boxes(mesh: &IMesh, arena: &IMeshArena) -> Vec<BoundingBox> {
    let of_face = |i: usize| {
        let (mut bb, mut max_abs) = (BoundingBox::EMPTY, 0.0_f64);
        let face = mesh.faces.get(i).and_then(|&f| arena.face(f));
        for v in face.iter().flat_map(|f| &f.verts).filter_map(|&v| arena.vert(v)) {
            let co = v.co.map(|x| x as f32);
            bb.combine(&BoundingBox { min: co, max: co });
            max_abs = v.co.iter().fold(max_abs, |m, x| m.max(x.abs()));
        }
        (bb, max_abs)
    };
    let boxes = parallel_map(mesh.faces.len(), 1000, of_face);
    let max_abs = boxes.iter().fold(0.0_f64, |m, (_, x)| m.max(*x));
    let pad = BoundingBox::pad_for(max_abs);
    let padded = |(mut bb, _): (BoundingBox, f64)| {
        bb.expand(pad);
        bb
    };
    boxes.into_iter().map(padded).collect()
}

/// `ITT_value`: where two triangles meet.
#[derive(Clone, Debug)]
enum Itt {
    None,
    Point(Fraction3),
    Segment(Fraction3, Fraction3),
    /// In the same plane as this other triangle.
    Coplanar(usize),
}

// How many roundings a result can have gone through (`index_*` in the original).
const INDEX_DOT_PLANE_COORDS: f64 = 15.0;
const INDEX_DOT_CROSS: f64 = 11.0;
const INDEX_PLANE_SIDE: f64 = 3.0 + 2.0 * INDEX_DOT_PLANE_COORDS;

fn abs(a: Double3) -> Double3 {
    a.map(f64::abs)
}

/// `filter_plane_side`: which side of a plane `p` is on, or on none when floats can't tell.
fn filter_plane_side(p: Double3, plane_p: Double3, plane_no: Double3) -> Ordering {
    let d = dot(sub(p, plane_p), plane_no);
    let [[px, py, pz], [qx, qy, qz]] = [p, plane_p].map(abs);
    let supremum = dot([px + qx, py + qy, pz + qz], abs(plane_no));
    if d.abs() > supremum * INDEX_PLANE_SIDE * f64::EPSILON {
        d.partial_cmp(&0.0).unwrap_or(Ordering::Equal)
    } else {
        Ordering::Equal
    }
}

/// `tti_interp`: where the line from `a` to `b` goes through the plane through `c` with normal `n`.
fn tti_interp(a: &Fraction3, b: &Fraction3, c: &Fraction3, n: &Fraction3) -> Fraction3 {
    let ab = sub3(a, b);
    let alpha = &dot3(&sub3(a, c), n) / &dot3(&ab, n);
    let [ax, ay, az] = a;
    let [x, y, z] = &ab;
    [ax - &(&alpha * x), ay - &(&alpha * y), az - &(&alpha * z)]
}

/// `tti_above`: on which side of the triangle `a`, `b`, `c` the point at `ad` from `a` is.
fn tti_above(a: &Fraction3, b: &Fraction3, c: &Fraction3, ad: &Fraction3) -> Ordering {
    dot3(ad, &cross3(&sub3(b, a), &sub3(c, a))).sign()
}

/// `itt_canon2`: both triangles with their first vertex alone on its side of the other's plane.
fn itt_canon2([p1, q1, r1]: [&Fraction3; 3], [p2, q2, r2]: [&Fraction3; 3], n1: &Fraction3, n2: &Fraction3) -> Itt {
    use Ordering::{Greater, Less};
    let p1p2 = sub3(p2, p1);
    let above = |b: &Fraction3, c: &Fraction3| tti_above(p1, b, c, &p1p2);
    let (first, second) = if above(q1, r2) == Greater {
        if above(r1, r2) == Greater {
            return Itt::None;
        }
        let first = if above(r1, q2) == Greater { tti_interp(p1, r1, p2, n2) } else { tti_interp(p2, q2, p1, n1) };
        (first, tti_interp(p2, r2, p1, n1))
    } else {
        if above(q1, q2) == Less {
            return Itt::None;
        }
        let first = if above(r1, q2) == Less { tti_interp(p2, q2, p1, n1) } else { tti_interp(p1, r1, p2, n2) };
        (first, tti_interp(p1, q1, p2, n2))
    };
    if first == second { Itt::Point(first) } else { Itt::Segment(first, second) }
}

/// `itt_canon1`: the first triangle turned so that its first vertex is alone; now the second one, by the sides
/// its vertices are on. `None` when both are in one plane.
fn itt_canon1(
    [p1, q1, r1]: [&Fraction3; 3],
    [p2, q2, r2]: [&Fraction3; 3],
    n1: &Fraction3,
    n2: &Fraction3,
    sides: [Ordering; 3],
) -> Option<Itt> {
    use Ordering::{Equal, Greater, Less};
    let (same, turned) = ([p1, q1, r1], [p1, r1, q1]);
    let (p, q, r) = ([p2, q2, r2], [q2, r2, p2], [r2, p2, q2]);
    let (one, two) = match sides {
        [Greater, Greater, _] => (turned, r),
        [Greater, _, Greater] => (turned, q),
        [Greater, ..] => (same, p),
        [Less, Less, _] => (same, r),
        [Less, _, Less] => (same, q),
        [Less, ..] => (turned, p),
        [Equal, Less, Less] => (same, p),
        [Equal, Less, _] => (turned, q),
        [Equal, Greater, Greater] => (turned, p),
        [Equal, Greater, _] => (same, q),
        [Equal, Equal, Greater] => (same, r),
        [Equal, Equal, Less] => (turned, r),
        [Equal, Equal, Equal] => return None,
    };
    Some(itt_canon2(one, two, n1, n2))
}

/// `intersect_tri_tri` (Guigue and Devillers): where two triangles meet. Their exact planes must be there.
fn intersect_tri_tri(arena: &IMeshArena, t1: usize, t2: usize) -> Itt {
    use Ordering::{Equal, Greater, Less};
    let planes = arena.exact_plane(t1).zip(arena.exact_plane(t2));
    let floats = |f: usize| arena.face(f)?.plane.as_ref().map(|p| p.norm);
    let (Some(tri1), Some(tri2), Some(((n1, _), (n2, _))), Some((d_n1, d_n2))) =
        (arena.tri(t1), arena.tri(t2), planes, floats(t1).zip(floats(t2)))
    else {
        return Itt::None;
    };
    // The sides of one triangle's vertices of the other's plane: in floats, then exactly if need be.
    let all_on_one = |s: [Ordering; 3]| s == [Greater; 3] || s == [Less; 3];
    let filtered = |tri: [&Vert; 3], [_, _, r]: [&Vert; 3], n: Double3| tri.map(|v| filter_plane_side(v.co, r.co, n));
    let exactly = |mut sides: [Ordering; 3], tri: [&Vert; 3], [_, _, r]: [&Vert; 3], n: &Fraction3| {
        for (side, v) in sides.iter_mut().zip(tri).filter(|(s, _)| **s == Equal) {
            *side = dot3(&sub3(&v.co_exact, &r.co_exact), n).sign();
        }
        sides
    };
    let sides1 = filtered(tri1, tri2, d_n2);
    if all_on_one(sides1) {
        return Itt::None;
    }
    let sides2 = filtered(tri2, tri1, d_n1);
    if all_on_one(sides2) {
        return Itt::None;
    }
    let sides1 = exactly(sides1, tri1, tri2, n2);
    if all_on_one(sides1) {
        return Itt::None;
    }
    let sides2 = exactly(sides2, tri2, tri1, n1);
    if all_on_one(sides2) {
        return Itt::None;
    }

    let ([p1, q1, r1], [p2, q2, r2]) = (tri1.map(|v| &v.co_exact), tri2.map(|v| &v.co_exact));
    let [sp2, sq2, sr2] = sides2;
    let (p, q, r) = ([p1, q1, r1], [q1, r1, p1], [r1, p1, q1]);
    // The triangle turned until its first vertex is alone, and whether the other is turned around.
    let (one, turn) = match sides1 {
        [Greater, Greater, _] => (r, true),
        [Greater, _, Greater] => (q, true),
        [Greater, ..] => (p, false),
        [Less, Less, _] => (r, false),
        [Less, _, Less] => (q, false),
        [Less, ..] => (p, true),
        [Equal, Less, Less] => (p, false),
        [Equal, Less, _] => (q, true),
        [Equal, Greater, Greater] => (p, true),
        [Equal, Greater, _] => (q, false),
        [Equal, Equal, Greater] => (r, false),
        [Equal, Equal, Less] => (r, true),
        [Equal, Equal, Equal] => return Itt::Coplanar(t2),
    };
    let (two, sides) = if turn { ([p2, r2, q2], [sp2, sr2, sq2]) } else { ([p2, q2, r2], sides2) };
    itt_canon1(one, two, n1, n2, sides).unwrap_or(Itt::Coplanar(t2))
}

/// `CDT_data`: a plane with the triangles in it and where others cross it, to be triangulated anew.
struct CdtData {
    /// A triangle that has the plane.
    t_plane: usize,
    proj_axis: usize,
    verts: Vec<Fraction2>,
    edges: Vec<[i32; 2]>,
    face_offsets: Vec<i32>,
    face_verts: Vec<i32>,
    /// The triangle each face is.
    input_face: Vec<usize>,
    /// Whether it was turned around to go counter-clockwise.
    is_reversed: Vec<bool>,
    out: CdtResult<Fraction>,
    /// The vertices of the result back in space.
    places: Vec<Place>,
    verts_to_edge: FxHashMap<[i32; 2], usize>,
}

impl CdtData {
    fn new(arena: &IMeshArena, t_plane: usize) -> Self {
        let axis = arena.exact_plane(t_plane).map_or(2, |(n, _)| dominant_axis(n.each_ref().map(Fraction::abs)));
        CdtData {
            t_plane,
            proj_axis: axis,
            verts: Vec::new(),
            edges: Vec::new(),
            face_offsets: vec![0],
            face_verts: Vec::new(),
            input_face: Vec::new(),
            is_reversed: Vec::new(),
            out: CdtResult::default(),
            places: Vec::new(),
            verts_to_edge: FxHashMap::default(),
        }
    }

    /// `prepare_need_vert`.
    fn need_vert(&mut self, co: &Fraction3) -> i32 {
        self.verts.push(project_3d_to_2d(co, self.proj_axis));
        self.verts.len() as i32 - 1
    }

    /// `prepare_need_tri`.
    fn need_tri(&mut self, arena: &IMeshArena, t: usize) {
        let Some(tri) = arena.tri(t) else { return };
        let [v0, v1, v2] = tri.map(|v| self.need_vert(&v.co_exact));
        let normal = arena.exact_plane(t).and_then(|(n, _)| n.get(self.proj_axis));
        let up = normal.is_none_or(|n| n.sign() != Ordering::Less);
        let reversed = up == (self.proj_axis == 1);
        self.face_verts.extend(if reversed { [v0, v2, v1] } else { [v0, v1, v2] });
        self.face_offsets.push(self.face_verts.len() as i32);
        self.input_face.push(t);
        self.is_reversed.push(reversed);
    }

    /// What another triangle leaves in the plane; one in the same plane only with `coplanar`.
    fn need_itt(&mut self, arena: &IMeshArena, itt: &Itt, coplanar: bool) {
        match itt {
            Itt::Point(p) => {
                self.need_vert(p);
            }
            Itt::Segment(p1, p2) => {
                let edge = [self.need_vert(p1), self.need_vert(p2)];
                self.edges.push(edge);
            }
            Itt::Coplanar(t) if coplanar => self.need_tri(arena, *t),
            Itt::Coplanar(_) | Itt::None => {}
        }
    }

    /// `do_cdt`.
    fn triangulate(mut self, arena: &IMeshArena) -> Self {
        let input = CdtInput {
            verts: &self.verts,
            edges: &self.edges,
            faces: OffsetIndices::new(&self.face_offsets),
            face_verts: &self.face_verts,
            epsilon: Fraction::default(),
            needed_ids: CDT_ORIG_VERTS | CDT_ORIG_EDGES | CDT_ORIG_FACES,
        };
        self.out = delaunay_2d_calc(&input, CdtOutput::Inside);
        self.verts_to_edge = edge_map(&self.out);
        self.places = self.out.verts.iter().map(|co| Place::new(self.unproject(arena, co))).collect();
        self
    }

    /// `unproject_cdt_vert`: a vertex of the result back in the plane.
    fn unproject(&self, arena: &IMeshArena, co: &Fraction2) -> Fraction3 {
        let [x, y] = co.clone();
        let Some(([nx, ny, nz], d)) = arena.exact_plane(self.t_plane) else { return Fraction3::default() };
        let third = |a: &Fraction, b: &Fraction, n: &Fraction| &-&(&(&(a * &x) + &(b * &y)) + d) / n;
        match self.proj_axis {
            0 => [third(ny, nz, nx), x, y],
            1 => {
                let third = third(nx, nz, ny);
                [x, third, y]
            }
            _ => {
                let third = third(nx, ny, nz);
                [x, y, third]
            }
        }
    }

    /// `get_cdt_edge_orig`: the edge of the input an edge of the result is on, and whether it is only there
    /// because triangles cross.
    fn edge_orig(&self, arena: &IMeshArena, a: i32, b: i32) -> (i32, bool) {
        let edge = self.verts_to_edge.get(&[a.min(b), a.max(b)]);
        let Some(ids) = edge.and_then(|&e| self.out.edge_orig.get(e)) else { return (NO_INDEX, false) };
        let offset = self.out.face_edge_offset;
        let of_face = |&id: &u32| {
            let in_face = id.checked_div(offset)?.checked_sub(1)? as usize;
            let pos = (id % offset) as usize;
            let face = arena.face(*self.input_face.get(in_face)?)?;
            let pos = if self.is_reversed.get(in_face) == Some(&true) { 2_usize.checked_sub(pos)? } else { pos };
            face.edge_orig.get(pos).copied().filter(|&e| e != NO_INDEX)
        };
        match ids.iter().find_map(of_face) {
            Some(orig) => (orig, false),
            None => (NO_INDEX, ids.iter().any(|&id| id < offset)),
        }
    }

    /// `cdt_tri_as_imesh_face`: a triangle of the result as part of one of the input. `known` has the arena's
    /// vertices that this result's are, as far as they were needed.
    fn add_tri(&self, arena: &mut IMeshArena, known: &mut Vec<usize>, out_t: usize, in_t: usize) -> Option<usize> {
        known.resize(self.places.len(), NO_VERT);
        let &[i0, i1, i2] = self.out.faces.get(out_t)?.as_slice() else { return None };
        let orig = self.input_face.get(in_t).and_then(|&t| arena.face(t)).map_or(NO_INDEX, |f| f.orig);
        let mut vert = |i: i32| {
            let i = usize::try_from(i).ok()?;
            let known = known.get_mut(i)?;
            if *known == NO_VERT {
                *known = arena.add_or_find_place(self.places.get(i)?, NO_INDEX);
            }
            Some(*known)
        };
        let (v0, v1, v2) = (vert(i0)?, vert(i1)?, vert(i2)?);
        let (verts, sides) = if self.is_reversed.get(in_t) == Some(&true) {
            (vec![v0, v2, v1], [(i0, i2), (i2, i1), (i1, i0)])
        } else {
            (vec![v0, v1, v2], [(i0, i1), (i1, i2), (i2, i0)])
        };
        let (edge_orig, is_intersect) = sides.iter().map(|&(a, b)| self.edge_orig(arena, a, b)).unzip();
        let f = arena.add_face(verts, orig, edge_orig, is_intersect);
        arena.populate_plane(f, false);
        Some(f)
    }
}

/// `project_3d_to_2d`.
fn project_3d_to_2d([x, y, z]: &Fraction3, axis: usize) -> Fraction2 {
    match axis {
        0 => [y.clone(), z.clone()],
        1 => [x.clone(), z.clone()],
        _ => [x.clone(), y.clone()],
    }
}

/// `populate_cdt_edge_map`.
fn edge_map(out: &CdtResult<Fraction>) -> FxHashMap<[i32; 2], usize> {
    let mut map = FxHashMap::with_capacity_and_hasher(out.edges.len(), Default::default());
    for (e, &[a, b]) in out.edges.iter().enumerate() {
        map.entry([a.min(b), a.max(b)]).or_insert(e);
    }
    map
}

/// `is_quad_flip_first_third`.
fn is_quad_flip_first_third([v1, v2, v3, v4]: [Double3; 4]) -> bool {
    let d_13 = sub(v3, v1);
    dot(cross(sub(v2, v1), d_13), cross(sub(v4, v1), d_13)) > 0.0
}

/// Adds triangles of a face, each given by the numbers of its corners; edges of the face keep their `orig`.
fn add_tris(arena: &mut IMeshArena, f: usize, tris: &[[usize; 3]]) -> Vec<usize> {
    let Some(face) = arena.face(f).cloned() else { return Vec::new() };
    let n = face.verts.len();
    let corner = |i: usize| face.verts.get(i).copied().unwrap_or(NO_VERT);
    let mut add = |&[a, b, c]: &[usize; 3]| {
        let edge = |(from, to): (usize, usize)| {
            let orig = face.edge_orig.get(from).copied();
            orig.filter(|_| (from + 1) % n == to).unwrap_or(NO_INDEX)
        };
        let edge_orig = [(a, b), (b, c), (c, a)].map(edge).to_vec();
        arena.add_face([a, b, c].map(corner).to_vec(), face.orig, edge_orig, vec![false; 3])
    };
    tris.iter().map(&mut add).collect()
}

/// `polyfill_triangulate_poly`.
fn polyfill_triangulate_poly(arena: &mut IMeshArena, f: usize) -> Vec<usize> {
    let (no, _) = normalize_v3(arena.normal(f).map(|x| x as f32));
    let Some(face) = arena.face(f) else { return Vec::new() };
    let coords: Vec<Double3> = face.verts.iter().map(|&v| arena.vert(v).map_or([0.0; 3], |v| v.co)).collect();
    if let &[a, b, c, d] = coords.as_slice() {
        let flip = is_quad_flip_first_third([a, b, c, d]);
        return add_tris(arena, f, if flip { &[[0, 1, 3], [1, 2, 3]] } else { &[[0, 1, 2], [0, 2, 3]] });
    }
    let axis_mat = axis_dominant_v3_to_m3_negate(no);
    let flat = |co: &Double3| {
        let [x, y, _] = axis_mat.mul_v3(co.map(|x| x as f32));
        [x, y]
    };
    let flat: Vec<[f32; 2]> = coords.iter().map(flat).collect();
    let mut tris = Vec::new();
    polyfill_calc(&flat, 1, &mut tris);
    let tris: Vec<[usize; 3]> = tris.iter().map(|t| t.map(|i| i as usize)).collect();
    add_tris(arena, f, &tris)
}

/// `exact_triangulate_poly`: `None` when the face crosses itself, so that it would need new vertices.
fn exact_triangulate_poly(arena: &mut IMeshArena, f: usize) -> Option<Vec<usize>> {
    let normal = arena.normal(f);
    let axis = dominant_axis(abs(normal));
    let down = normal.get(axis).is_some_and(|&x| x < 0.0);
    let reversed = (axis == 1) != down;
    let face = arena.face(f)?;
    let n = face.verts.len();
    let verts: Vec<Fraction2> =
        face.verts.iter().filter_map(|&v| Some(project_3d_to_2d(&arena.vert(v)?.co_exact, axis))).collect();
    let face_verts: Vec<i32> = (0..n as i32).collect();
    let offsets = [0, n as i32];
    let input = CdtInput {
        verts: &verts,
        edges: &[],
        faces: OffsetIndices::new(&offsets),
        face_verts: &face_verts,
        epsilon: Fraction::default(),
        needed_ids: CDT_ORIG_VERTS | CDT_ORIG_EDGES | CDT_ORIG_FACES,
    };
    let out = delaunay_2d_calc(&input, CdtOutput::Inside);
    let edges = edge_map(&out);
    let (face_verts, face_edges, orig) = (face.verts.clone(), face.edge_orig.clone(), face.orig);
    let mut tris = Vec::with_capacity(out.faces.len());
    for tri in &out.faces {
        let &[a, b, c] = tri.as_slice() else { return None };
        let corner = |v: i32| out.vert_orig.get(usize::try_from(v).ok()?)?.first().copied();
        let vert = |v: i32| face_verts.get(corner(v)? as usize).copied();
        let (v0, v1, v2) = (vert(a)?, vert(b)?, vert(c)?);
        let edge = |(a, b): (i32, i32)| {
            let ids = edges.get(&[a.min(b), a.max(b)]).and_then(|&e| out.edge_orig.get(e));
            let id = ids.and_then(|ids| ids.iter().copied().find(|&id| id >= out.face_edge_offset));
            let pos = id.and_then(|id| id.checked_rem(out.face_edge_offset));
            pos.and_then(|pos| face_edges.get(pos as usize)).copied().unwrap_or(NO_INDEX)
        };
        let [e0, e1, e2] = [(a, b), (b, c), (c, a)].map(edge);
        tris.push(if reversed { ([v0, v2, v1], [e2, e1, e0]) } else { ([v0, v1, v2], [e0, e1, e2]) });
    }
    Some(tris.into_iter().map(|(v, e)| arena.add_face(v.to_vec(), orig, e.to_vec(), vec![false; 3])).collect())
}

/// `face_is_degenerate`: whether a triangle has no area.
fn face_is_degenerate(arena: &IMeshArena, f: usize) -> bool {
    let (Some(face), Some([v0, v1, v2])) = (arena.face(f), arena.tri(f)) else { return true };
    if matches!(*face.verts, [a, b, c, ..] if a == b || a == c || b == c) {
        return true;
    }
    let dab = cross(sub(v2.co, v0.co), sub(v2.co, v1.co));
    // `supremum_dot_cross`.
    let [x, y, z] = abs(dab);
    let c = [y * z + z * y, z * x + x * z, x * y + y * x];
    if dot(dab, dab) > dot(c, c) * INDEX_DOT_CROSS * f64::EPSILON {
        return false;
    }
    let ab = cross3(&sub3(&v2.co_exact, &v0.co_exact), &sub3(&v2.co_exact, &v1.co_exact));
    ab.iter().all(Fraction::is_zero)
}

/// `any_degenerate_tris_fast`: whether a triangle is very thin.
fn any_degenerate_tris_fast(arena: &IMeshArena, tris: &[usize]) -> bool {
    tris.iter().any(|&f| {
        let (Some(face), Some([v0, v1, v2])) = (arena.face(f), arena.tri(f)) else { return true };
        if matches!(*face.verts, [a, b, c, ..] if a == b || a == c || b == c) {
            return true;
        }
        let (da, db) = (sub(v2.co, v0.co), sub(v2.co, v1.co));
        let (da_sq, db_sq) = (dot(da, da), dot(db, db));
        let dab = cross(da, db);
        da_sq == 0.0 || db_sq == 0.0 || dot(dab, dab) / (da_sq * db_sq) < 1e-8
    })
}

/// `triangulate_polymesh`.
pub fn triangulate_polymesh(mesh: &IMesh, arena: &mut IMeshArena) -> IMesh {
    let mut tris = Vec::with_capacity(3 * mesh.faces.len());
    for &f in &mesh.faces {
        if arena.face(f).is_some_and(|face| face.verts.len() == 3) {
            tris.push(f);
            continue;
        }
        let made = polyfill_triangulate_poly(arena, f);
        let exact = any_degenerate_tris_fast(arena, &made).then(|| exact_triangulate_poly(arena, f)).flatten();
        tris.extend(exact.unwrap_or(made));
    }
    IMesh::new(tris)
}

/// The order the original's `Map` and `Set` give their keys back in: for each place in the table the number
/// of the key there. `hashes` are the keys' in the order they were added, after room for
/// `reserved` was made.
pub(crate) fn map_order(hashes: &[u64], reserved: usize) -> Vec<usize> {
    const EMPTY: usize = usize::MAX;
    let mut table = vec![EMPTY; (2 * reserved).next_power_of_two()];
    let insert = |table: &mut [usize], i: usize| {
        let Some(&hash) = hashes.get(i) else { return };
        let mask = table.len() as u64 - 1;
        // `PythonProbingStrategy`.
        let (mut at, mut perturb) = (hash, hash);
        loop {
            if let Some(slot @ &mut EMPTY) = table.get_mut((at & mask) as usize) {
                *slot = i;
                return;
            }
            perturb >>= 5;
            at = at.wrapping_mul(5).wrapping_add(1).wrapping_add(perturb);
        }
    };
    for i in 0..hashes.len() {
        // Half full it grows, and the keys go into the new table in the order of the old one.
        if 2 * i >= table.len() {
            let old = std::mem::take(&mut table);
            table = vec![EMPTY; 2 * old.len()];
            old.into_iter().filter(|&i| i != EMPTY).for_each(|i| insert(&mut table, i));
        }
        insert(&mut table, i);
    }
    table.retain(|&i| i != EMPTY);
    table
}

/// `get_default_hash` of two numbers.
pub(crate) fn hash_pair(a: i32, b: i32) -> u64 {
    i64::from(a).cast_unsigned() ^ 19_349_669_u64.wrapping_mul(i64::from(b).cast_unsigned())
}

/// `CoplanarCluster`: triangles in one plane that are near each other.
#[derive(Clone, Debug)]
struct Cluster {
    tris: Vec<usize>,
    bb: BoundingBox,
}

/// `find_clusters`: the clusters of more than one triangle.
fn find_clusters(
    tris: &[usize],
    arena: &IMeshArena,
    tri_bb: &[BoundingBox],
    pairs: &[(i32, i32)],
    itts: &FxHashMap<(i32, i32), Itt>,
    reserved: usize,
) -> Vec<Cluster> {
    let hashes: Vec<u64> = pairs.iter().map(|&(a, b)| hash_pair(a, b)).collect();
    let mut coplanar = Vec::new();
    let mut seen = vec![false; tris.len()];
    for &(a, b) in map_order(&hashes, reserved).iter().filter_map(|&i| pairs.get(i)) {
        if !matches!(itts.get(&(a, b)), Some(Itt::Coplanar(_))) {
            continue;
        }
        for t in [a, b].into_iter().filter_map(|t| usize::try_from(t).ok()) {
            if let Some(seen @ false) = seen.get_mut(t) {
                *seen = true;
                coplanar.push(t);
            }
        }
    }

    // By plane, in the order they come up.
    let mut planes: Vec<([Fraction; 4], Vec<Cluster>)> = Vec::new();
    let mut by_hash: FxHashMap<u64, Vec<usize>> = FxHashMap::default();
    let mut plane_hashes = Vec::new();
    for &t in &coplanar {
        let (Some(plane), Some(bb)) = (tris.get(t).and_then(|&f| arena.exact_plane(f)), tri_bb.get(t)) else {
            continue;
        };
        let key = canonical_plane(plane);
        let hash = plane_hash(&key);
        let known = by_hash.entry(hash).or_default();
        let own = Cluster { tris: vec![t], bb: *bb };
        let Some(&at) = known.iter().find(|&&i| planes.get(i).is_some_and(|(k, _)| *k == key)) else {
            known.push(planes.len());
            plane_hashes.push(hash);
            planes.push((key, vec![own]));
            continue;
        };
        let Some((_, clusters)) = planes.get_mut(at) else { continue };
        let near = |c: &Cluster| bb.might_intersect(&c.bb);
        match clusters.iter().filter(|c| near(c)).count() {
            0 => clusters.push(own),
            1 => {
                if let Some(c) = clusters.iter_mut().find(|c| near(c)) {
                    c.tris.push(t);
                    c.bb.combine(bb);
                }
            }
            _ => {
                // It joins some: they become one, in front of the others.
                let (joined, apart): (Vec<Cluster>, Vec<Cluster>) = clusters.drain(..).partition(near);
                let mut merged = own;
                for c in joined {
                    merged.tris.extend(c.tris);
                    merged.bb.combine(&c.bb);
                }
                clusters.push(merged);
                clusters.extend(apart);
            }
        }
    }
    let in_order = map_order(&plane_hashes, coplanar.len());
    let clusters = in_order.iter().filter_map(|&i| planes.get(i)).flat_map(|(_, clusters)| clusters);
    clusters.filter(|c| c.tris.len() > 1).cloned().collect()
}

/// `Plane::make_canonical`: the normal and distance scaled so that the first that isn't zero is one.
fn canonical_plane(([x, y, z], d): &(Fraction3, Fraction)) -> [Fraction; 4] {
    let (zero, one) = (Fraction::default, || Fraction::from(1));
    if !x.is_zero() {
        [one(), y / x, z / x, d / x]
    } else if !y.is_zero() {
        [zero(), one(), z / y, d / y]
    } else if !z.is_zero() {
        [zero(), zero(), one(), d / z]
    } else {
        [zero(), zero(), zero(), zero()]
    }
}

/// `Plane::hash`.
fn plane_hash(plane: &[Fraction; 4]) -> u64 {
    let shifts = [(56, 46), (55, 45), (54, 44), (53, 43)];
    plane.iter().zip(shifts).fold(0, |hash, (x, (a, b))| {
        let bits = x.to_f64().to_bits();
        hash ^ (bits >> a) ^ (bits >> b) ^ bits
    })
}

/// `TriOverlaps`: the pairs of triangles whose boxes overlap, both ways around and in order.
fn tri_overlaps(
    tris: &[usize],
    arena: &IMeshArena,
    tri_bb: &[BoundingBox],
    nshapes: i32,
    shape_fn: &(dyn Fn(i32) -> i32 + Sync),
    use_self: bool,
) -> Vec<(i32, i32)> {
    let orig = |t: i32| {
        let face = usize::try_from(t).ok().and_then(|t| tris.get(t)).and_then(|&f| arena.face(f));
        face.map_or(NO_INDEX, |f| f.orig)
    };
    let two_trees_no_self = nshapes == 2 && !use_self;
    let mut trees = [BVHTree::<6>::new(tris.len(), f32::EPSILON, 8), BVHTree::<6>::new(0, f32::EPSILON, 8)];
    for (t, bb) in (0..).zip(tri_bb) {
        let shape = shape_fn(orig(t));
        let tree = if two_trees_no_self { shape } else { shape.min(0) };
        if let Some(tree) = usize::try_from(tree).ok().and_then(|i| trees.get_mut(i)) {
            tree.insert(t, &[bb.min, bb.max]);
        }
    }
    trees.iter_mut().for_each(BVHTree::balance);
    let [tree, tree_b] = &trees;
    let mut overlap = if two_trees_no_self {
        let mut pairs = tree.overlap(tree_b, |_, _| true);
        pairs.extend_from_within(..);
        let half = pairs.len() / 2;
        pairs.iter_mut().skip(half).for_each(|(a, b)| std::mem::swap(a, b));
        pairs
    } else if nshapes == 1 {
        tree.overlap(tree, |_, _| true)
    } else {
        // `only_different_shapes`.
        tree.overlap(tree, |a, b| orig(a) != orig(b))
    };
    overlap.sort_unstable();
    overlap
}

/// `trimesh_self_intersect`.
pub fn trimesh_self_intersect(mesh: &IMesh, arena: &mut IMeshArena) -> IMesh {
    trimesh_nary_intersect(mesh, 1, &|_| 0, true, arena)
}

/// `trimesh_nary_intersect`: cuts triangles where they cross. `shape_fn` says which of `nshapes` shapes a face of the
/// input belongs to (-1 for none, which isn't cut); without `use_self` those of one shape don't
/// cut each other.
pub fn trimesh_nary_intersect(
    mesh: &IMesh,
    nshapes: i32,
    shape_fn: &(dyn Fn(i32) -> i32 + Sync),
    use_self: bool,
    arena: &mut IMeshArena,
) -> IMesh {
    let sound =
        parallel_map(mesh.faces.len(), 1000, |i| mesh.faces.get(i).copied().filter(|&f| !face_is_degenerate(arena, f)));
    let mesh = IMesh::new(sound.into_iter().flatten().collect());
    let tris = &mesh.faces;
    let tri_bb = calc_face_bounding_boxes(&mesh, arena);
    let overlap = tri_overlaps(tris, arena, &tri_bb, nshapes, shape_fn, use_self);
    let groups: Vec<&[(i32, i32)]> = overlap.chunk_by(|a, b| a.0 == b.0).collect();
    let tri = |t: i32| usize::try_from(t).ok().and_then(|t| tris.get(t)).copied();
    let crossed: Vec<usize> = groups.iter().filter_map(|g| tri(g.first()?.0)).collect();
    let shared: &IMeshArena = arena;
    let planes = parallel_map(crossed.len(), 32, |i| shared.missing_plane(*crossed.get(i)?, true));
    for (&f, plane) in crossed.iter().zip(planes) {
        if let (Some(plane), Some(face)) = (plane, arena.faces.get_mut(f)) {
            face.plane = Some(plane);
        }
    }

    // `calc_overlap_itts`: where each pair meets.
    let mut known = FxHashSet::default();
    let pairs: Vec<(i32, i32)> =
        overlap.iter().map(|&(a, b)| (a.min(b), a.max(b))).filter(|&pair| known.insert(pair)).collect();
    let shared: &IMeshArena = arena;
    let meet = |i: usize| {
        let Some((a, b)) = pairs.get(i).and_then(|&(a, b)| Some((tri(a)?, tri(b)?))) else { return Itt::None };
        intersect_tri_tri(shared, a, b)
    };
    let itts: FxHashMap<(i32, i32), Itt> = pairs.iter().copied().zip(parallel_map(pairs.len(), 64, meet)).collect();
    let itt_of = |&(a, b): &(i32, i32)| itts.get(&(a.min(b), a.max(b)));

    let clusters = find_clusters(tris, arena, &tri_bb, &pairs, &itts, overlap.len());
    let mut cluster_of = vec![None; tris.len()];
    for (c, cluster) in clusters.iter().enumerate() {
        for &t in &cluster.tris {
            if let Some(of) = cluster_of.get_mut(t) {
                *of = Some(c);
            }
        }
    }
    let cluster_at = |t: i32| usize::try_from(t).ok().and_then(|t| cluster_of.get(t)).copied().flatten();

    // `calc_subdivided_non_cluster_tris`: each triangle with what others leave in its plane. (Also where the boxes
    // only overlap: the triangle then comes out as it was.)
    let single = |g: &&[(i32, i32)]| {
        let &[(a, b), ..] = *g else { return false };
        cluster_at(a).is_none() && !(g.len() == 1 && a == b)
    };
    let alone: Vec<&[(i32, i32)]> = groups.iter().copied().filter(single).collect();
    let shared: &IMeshArena = arena;
    let cut = parallel_map(alone.len(), 16, |i| {
        let group = alone.get(i)?;
        let t = group.first()?.0;
        let mut data = CdtData::new(shared, tri(t)?);
        data.need_tri(shared, tri(t)?);
        for itt in group.iter().filter_map(itt_of) {
            data.need_itt(shared, itt, true);
        }
        Some((t, data.triangulate(shared)))
    });
    let mut subdivided: Vec<Vec<usize>> = vec![Vec::new(); tris.len()];
    for (t, data) in cut.into_iter().flatten() {
        // `extract_subdivided_tri`: the last time it is in there, if its own plane's triangles hold it twice.
        let f = tri(t);
        let Some(in_t) = data.input_face.iter().rposition(|&g| Some(g) == f) else { continue };
        let inside = |ids: &Vec<u32>| ids.contains(&(in_t as u32));
        let parts: Vec<usize> =
            data.out.face_orig.iter().enumerate().filter(|(_, ids)| inside(ids)).map(|(i, _)| i).collect();
        let mut known = Vec::new();
        let made = parts.iter().filter_map(|&out_t| data.add_tri(arena, &mut known, out_t, in_t)).collect();
        if let Some(s) = usize::try_from(t).ok().and_then(|t| subdivided.get_mut(t)) {
            *s = made;
        }
    }
    for ((s, &f), cluster) in subdivided.iter_mut().zip(tris).zip(&cluster_of) {
        if s.is_empty() && cluster.is_none() {
            s.push(f);
        }
    }

    // `calc_cluster_subdivided` and `calc_cluster_tris`: the triangles of a cluster together.
    let shared: &IMeshArena = arena;
    let first_of: FxHashMap<i32, &[(i32, i32)]> = groups.iter().filter_map(|g| Some((g.first()?.0, *g))).collect();
    let cut = parallel_map(clusters.len(), 1, |c| {
        let cluster = clusters.get(c)?;
        let faces: Vec<usize> = cluster.tris.iter().filter_map(|&t| tris.get(t).copied()).collect();
        let mut data = CdtData::new(shared, *faces.first()?);
        for &f in &faces {
            data.need_tri(shared, f);
        }
        for &t in &cluster.tris {
            for pair in first_of.get(&(t as i32)).copied().unwrap_or(&[]) {
                if cluster_at(pair.1) != Some(c)
                    && let Some(itt) = itt_of(pair)
                {
                    data.need_itt(shared, itt, false);
                }
            }
        }
        Some(data.triangulate(shared))
    });
    for (cluster, data) in clusters.iter().zip(cut) {
        let Some(data) = data else { continue };
        let mut made: Vec<Vec<usize>> = vec![Vec::new(); cluster.tris.len()];
        let mut known = Vec::new();
        for (out_t, ids) in data.out.face_orig.iter().enumerate() {
            for in_t in ids.iter().map(|&id| id as usize) {
                if let (Some(f), Some(made)) = (data.add_tri(arena, &mut known, out_t, in_t), made.get_mut(in_t)) {
                    made.push(f);
                }
            }
        }
        for (&t, made) in cluster.tris.iter().zip(made) {
            if let Some(s) = subdivided.get_mut(t) {
                *s = made;
            }
        }
    }
    IMesh::new(subdivided.concat())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The most corners a face of a test can have: edges are numbered `face * MAX_FACE_LEN + corner`.
    const MAX_FACE_LEN: i32 = 1000;

    /// `IMeshBuilder`: the number of vertices and faces, the vertices, the faces.
    pub(crate) fn build(spec: &str) -> (IMesh, IMeshArena) {
        let mut lines = spec.lines().map(str::trim).filter(|l| !l.is_empty());
        let counts: Vec<usize> = lines.next().unwrap().split(' ').map(|n| n.parse().unwrap()).collect();
        let mut arena = IMeshArena::new();
        let number = |s: &str| {
            let (a, b) = s.split_once('/').unwrap_or((s, "1"));
            &Fraction::from(a.parse::<i32>().unwrap()) / &Fraction::from(b.parse::<i32>().unwrap())
        };
        let verts: Vec<usize> = (0..counts[0])
            .map(|i| {
                let co: Vec<Fraction> = lines.next().unwrap().split(' ').map(number).collect();
                arena.add_or_find_vert(co.try_into().unwrap(), i as i32)
            })
            .collect();
        let faces = (0..counts[1]).map(|f| {
            let face: Vec<usize> =
                lines.next().unwrap().split(' ').map(|v| verts[v.parse::<usize>().unwrap()]).collect();
            let edges = (0..face.len() as i32).map(|i| f as i32 * MAX_FACE_LEN + i).collect();
            let n = face.len();
            arena.add_face(face, f as i32, edges, vec![false; n])
        });
        (IMesh::new(faces.collect()), arena)
    }

    /// Vertices and faces after cutting.
    fn cut(spec: &str) -> (usize, usize) {
        let (mesh, mut arena) = build(spec);
        let mut out = trimesh_self_intersect(&mesh, &mut arena);
        out.populate_vert(&arena);
        (out.verts().len(), out.faces.len())
    }

    #[test]
    fn polygons_become_triangles() {
        for (spec, want) in [
            ("3 1\n0 0 0\n1 0 0\n1/2 1 0\n0 1 2", 1),
            ("4 1\n0 0 0\n1 0 0\n1 1 0\n0 1 0\n0 1 2 3", 2),
            ("5 1\n0 0 0\n1 0 0\n1 1 0\n1/2 2 0\n0 1 0\n0 1 2 3 4", 3),
            (
                "7 2\n461/250 -343/125 103/1000\n-3/40 -453/200 -97/500\n237/100 -321/200 -727/500
                451/1000 -563/500 -1751/1000\n12/125 -2297/1000 -181/1000\n12/125 -411/200 -493/1000
                1959/1000 -2297/1000 -493/1000\n1 3 2 0 6 5 4\n6 0 1 4",
                7,
            ),
        ] {
            let (mesh, mut arena) = build(spec);
            assert_eq!(triangulate_polymesh(&mesh, &mut arena).faces.len(), want, "{spec}");
        }
    }

    #[test]
    fn shapes_are_cut() {
        assert_eq!(cut("3 1\n0 0 0\n1 0 0\n1/2 1 0\n0 1 2"), (3, 1));
        // A chain of five triangles in one plane, which makes two clusters that the last one joins.
        let chain = "15 5\n0 0 0\n1 0 0\n1/2 1 0\n1/2 0 0\n3/2 0 0\n1 1 0\n1 0 0\n2 0 0\n3/2 1 0\n3/2 0 0\n5/2 0 0
            2 1 0\n2 0 0\n3 0 0\n5/2 1 0\n0 1 2\n3 4 5\n9 10 11\n12 13 14\n6 7 8";
        assert_eq!(cut(chain), (16, 18));
        let corner = "12 4\n0 0 0\n1 0 0\n0 0 1\n0 0 0\n0 1 0\n0 0 1\n0 0 0\n1 0 0\n0 1 0\n";
        let faces = "\n0 1 2\n3 4 5\n6 7 8\n9 10 11";
        for (plane, want) in [
            ("1 1 1/2\n1 -2 1/2\n-2 1 1/2", (10, 14)),
            ("1 1 0\n1 -2 0\n-2 1 0", (7, 8)),
            ("3/2 -1/2 -1/4\n-1/2 3/2 -1/4\n-1/2 -1/2 3/4", (10, 16)),
        ] {
            assert_eq!(cut(&format!("{corner}{plane}{faces}")), want);
        }
        let cross =
            "8 4\n3/2 0 1\n-3/2 0 1\n-3/2 0 -1\n3/2 0 -1\n1 0 -5\n-1 0 -5\n1 0 5\n-1 0 5\n1 0 3\n1 3 2\n5 4 6\n5 6 7";
        assert_eq!(cut(cross), (17, 28));
    }

    #[test]
    fn two_tetrahedra() {
        let spec = "8 8\n0 0 0\n2 0 0\n1 2 0\n1 1 2\n0 0 1\n2 0 1\n1 2 1\n1 1 3\n0 1 2\n0 3 1\n1 3 2\n2 3 0\n4 5 6\n4 7 5\n5 7 6\n6 7 4";
        assert_eq!(cut(spec), (11, 20));
        let (mesh, mut arena) = build(spec);
        let out = trimesh_self_intersect(&mesh, &mut arena);
        let half = || &Fraction::from(1) / &Fraction::from(2);
        let v1 = arena.find_vert(&[2.into(), 0.into(), 0.into()]).unwrap();
        let v8 = arena.find_vert(&[half(), half(), 1.into()]).unwrap();
        let v9 = arena.find_vert(&[&Fraction::from(1) + &half(), half(), 1.into()]).unwrap();
        let f = out.faces.iter().map(|&f| &arena.faces()[f]).find(|f| f.verts.iter().all(|v| [v1, v8, v9].contains(v)));
        let f = f.unwrap();
        let at = f.verts.iter().position(|&v| v == v1).unwrap();
        let from_v1 = |i: usize| (f.verts[(at + i) % 3], f.edge_orig[(at + i) % 3], f.is_intersect[(at + i) % 3]);
        assert_eq!((f.orig, from_v1(0)), (1, (v1, NO_INDEX, false)));
        assert_eq!((from_v1(1), from_v1(2)), ((v8, NO_INDEX, true), (v9, 1001, false)));
    }

    #[test]
    fn two_cubes() {
        let spec = "16 24\n0 -1 0\n0 -1 2\n0 1 0\n0 1 2\n2 -1 0\n2 -1 2\n2 1 0\n2 1 2\n-1 -1 -1\n-1 -1 1\n-1 1 -1\n-1 1 1
            1 -1 -1\n1 -1 1\n1 1 -1\n1 1 1\n0 1 3\n0 3 2\n2 3 7\n2 7 6\n6 7 5\n6 5 4\n4 5 1\n4 1 0\n2 6 4\n2 4 0\n7 3 1\n7 1 5
            8 9 11\n8 11 10\n10 11 15\n10 15 14\n14 15 13\n14 13 12\n12 13 9\n12 9 8\n10 14 12\n10 12 8\n15 11 9\n15 9 13";
        assert_eq!(cut(spec), (22, 56));
        let (mesh, mut arena) = build(spec);
        let mut out = trimesh_nary_intersect(&mesh, 2, &|t| i32::from(t >= 12), false, &mut arena);
        out.populate_vert(&arena);
        assert_eq!((out.verts().len(), out.faces.len()), (22, 56));
    }

    /// Pairs of triangles in every way two can lie to each other, from any of their vertices on.
    #[test]
    fn two_triangles() {
        const TRIS: [[Double3; 3]; 26] = [
            [[1.0, 1.0, 1.0], [1.0, 4.0, 1.0], [1.0, 1.0, 4.0]],
            [[2.0, 2.0, 2.0], [-3.0, 3.0, 2.0], [-4.0, 1.0, 3.0]],
            [[2.0, 2.0, 2.0], [-3.0, 3.0, 2.0], [0.0, 3.0, 5.0]],
            [[2.0, 2.0, 2.0], [-3.0, 3.0, 2.0], [0.0, 3.0, 3.0]],
            [[1.0, 0.0, 0.0], [2.0, 4.0, 1.0], [-3.0, 2.0, 2.0]],
            [[0.0, 2.0, 1.0], [-2.0, 3.0, 3.0], [0.0, 1.0, 3.0]],
            [[1.5, 2.0, 0.5], [-2.0, 3.0, 3.0], [0.0, 1.0, 3.0]],
            [[1.0, 0.0, 0.0], [-2.0, 3.0, 3.0], [0.0, 1.0, 3.0]],
            [[1.0, 0.0, 0.0], [-3.0, 2.0, 2.0], [0.0, 1.0, 3.0]],
            [[1.0, 0.0, 0.0], [-1.0, 1.0, 1.0], [0.0, 1.0, 3.0]],
            [[3.0, -1.0, -1.0], [-1.0, 1.0, 1.0], [0.0, 1.0, 3.0]],
            [[0.0, 0.5, 0.5], [-1.0, 1.0, 1.0], [0.0, 1.0, 3.0]],
            [[2.0, 1.0, 1.0], [3.0, 5.0, 2.0], [-2.0, 3.0, 3.0]],
            [[2.0, 1.0, 1.0], [3.0, 5.0, 2.0], [-2.0, 3.0, 4.0]],
            [[2.0, 2.0, 5.0], [-3.0, 3.0, 5.0], [0.0, 3.0, 10.0]],
            [[0.0, 0.0, 0.0], [4.0, 4.0, 0.0], [-4.0, 2.0, 4.0]],
            [[0.0, 1.5, 1.0], [1.0, 2.5, 1.0], [-1.0, 2.0, 2.0]],
            [[3.0, 0.0, -2.0], [7.0, 4.0, -2.0], [-1.0, 2.0, 2.0]],
            [[3.0, 0.0, -2.0], [3.0, 6.0, 2.0], [-1.0, 2.0, 2.0]],
            [[7.0, 4.0, -2.0], [3.0, 6.0, 2.0], [-1.0, 2.0, 2.0]],
            [[5.0, 2.0, -2.0], [1.0, 4.0, 2.0], [-3.0, 0.0, 2.0]],
            [[2.0, 2.0, 0.0], [1.0, 4.0, 2.0], [-3.0, 0.0, 2.0]],
            [[0.0, 0.0, 0.0], [4.0, 4.0, 0.0], [-3.0, 0.0, 2.0]],
            [[0.0, 0.0, 0.0], [4.0, 4.0, 0.0], [-1.0, 2.0, 2.0]],
            [[2.0, 2.0, 0.0], [4.0, 4.0, 0.0], [0.0, 3.0, 2.0]],
            [[0.0, 0.0, 0.0], [-4.0, 2.0, 4.0], [4.0, 4.0, 0.0]],
        ];
        // Which two, and how many vertices and faces come out.
        for (a, b, verts, faces) in [
            (0, 1, 8, 8),
            (0, 2, 8, 8),
            (0, 3, 8, 7),
            (4, 5, 6, 4),
            (4, 6, 6, 3),
            (4, 7, 5, 2),
            (4, 8, 4, 2),
            (4, 9, 5, 3),
            (4, 10, 6, 4),
            (4, 11, 6, 4),
            (4, 12, 6, 2),
            (4, 13, 6, 2),
            (0, 14, 6, 2),
            // In the same plane.
            (15, 16, 6, 8),
            (15, 17, 8, 8),
            (15, 18, 10, 12),
            (15, 19, 8, 10),
            (15, 20, 12, 14),
            (15, 21, 10, 11),
            (15, 22, 5, 4),
            (15, 23, 4, 4),
            (15, 24, 5, 4),
            (15, 25, 3, 2),
        ] {
            for (i, j) in (0..9).map(|n| (n / 3, n % 3)) {
                let mut arena = IMeshArena::new();
                let mut add = |tri: [Double3; 3], turn: usize, f: i32| {
                    let verts = (0..3).map(|k| {
                        let co = tri[[[0, 1, 2], [0, 2, 1], [1, 0, 2]][turn][k]];
                        arena.add_or_find_vert_f64(co, k as i32 + 3 * f)
                    });
                    let verts = verts.collect();
                    arena.add_face(verts, f, (3 * f..3 * f + 3).collect(), vec![false; 3])
                };
                let mesh = IMesh::new(vec![add(TRIS[a], i, 0), add(TRIS[b], j, 1)]);
                let mut out = trimesh_self_intersect(&mesh, &mut arena);
                out.populate_vert(&arena);
                assert_eq!((out.verts().len(), out.faces.len()), (verts, faces), "T{a} T{b}, {i} {j}");
            }
        }
    }

    /// Every key comes back once, and where the table has room in the order of the hashes.
    #[test]
    fn keys_in_the_originals_order() {
        assert_eq!(map_order(&[3, 1, 2], 3), [1, 2, 0]);
        // 8 places: 8 goes where 0 is, then on by 5 * 8 + 1.
        assert_eq!(map_order(&[0, 8, 2], 4), [0, 1, 2]);
        let hashes: Vec<u64> = (0..500).map(|i| hash_pair(i / 20, i % 20) % 64).collect();
        let mut order = map_order(&hashes, 10);
        order.sort_unstable();
        assert!(order.into_iter().eq(0..500));
    }
}
