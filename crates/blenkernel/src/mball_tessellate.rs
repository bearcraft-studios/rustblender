// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/mball_tessellate.cc (v5.3.1).
//
// Based at code (but mostly rewritten): C code from the article "An Implicit Surface Polygonizer"
// by Jules Bloomenthal <jbloom@beauty.gmu.edu>, in "Graphics Gems IV", Academic Press, 1994.
// Authored by Jules Bloomenthal, Xerox PARC.
// Copyright (c) Xerox Corporation, 1991.  All rights reserved.
// Permission is granted to reproduce, use and distribute this code for
// any and all purposes, provided that this notice appears in all copies.

//! The surface of metaballs as a mesh (`BKE_mball_polygonize`): the field of all elements of a family is sampled on
//! a lattice of cubes, starting from cubes the surface goes through near each element and spreading to the
//! neighbours the surface leaves through; each cube gives polygons from a table of the 256 ways its corners can lie
//! inside or outside. The order of everything (hash chains, the stack of cubes, the tree of boxes the field is
//! summed through) is the original's, so the vertices, faces and their numbers come out the same.
//!
//! Which elements take part (`init_meta`) is the caller's: [`MetaElement::new`] is what it does with each.

use crate::mesh_calc_edges::calc_edges;
use crate::mesh_data::MeshData;
use blenlib::math_geom::{normal_quad_v3, normal_tri_v3, safe_acos_approx};
use blenlib::math_rotation::quat_to_mat3;
use blenlib::math_vector::{dot_v3, interp_v3, normalize_v3};
use blenlib::offset_indices::OffsetIndices;
use blenlib::{Float3, Float4x4, sub_v3};
use std::sync::OnceLock;

/// `MB_BALL` and the other kinds of elements (`DNA_meta_types.h`).
pub const MB_BALL: i16 = 0;
pub const MB_TUBEX: i16 = 1;
pub const MB_TUBEY: i16 = 2;
pub const MB_TUBEZ: i16 = 3;
pub const MB_TUBE: i16 = 4;
pub const MB_PLANE: i16 = 5;
pub const MB_ELLIPSOID: i16 = 6;
pub const MB_CUBE: i16 = 7;
/// `MetaElem.flag`.
pub const MB_SELECT: i16 = 1 << 0;
pub const MB_NEGATIVE: i16 = 1 << 1;
pub const MB_HIDE: i16 = 1 << 3;
pub const MB_SCALE_RAD: i16 = 1 << 4;
/// `MetaBall.flag`: when the surface is made again.
pub const MB_UPDATE_ALWAYS: u8 = 0;
pub const MB_UPDATE_HALFRES: u8 = 1;
pub const MB_UPDATE_FAST: u8 = 2;
pub const MB_UPDATE_NEVER: u8 = 3;

/// `MBALL_ARRAY_LEN_INIT`.
const MBALL_ARRAY_LEN_INIT: usize = 4096;
/// `HASHBIT`, `HASHSIZE`: the hash tables of corners and cube centres have 32768 chains, that of edges twice as
/// many.
const HASHBIT: u32 = 5;
const HASHSIZE: usize = 1 << (3 * HASHBIT);
/// The end of a chain.
const NONE: u32 = u32::MAX;

/// `HASH`.
fn hash(i: i32, j: i32, k: i32) -> usize {
    (((((i & 31) << 5) | (j & 31)) << 5) | (k & 31)) as usize
}

/// `MB_BIT`.
fn bit(i: usize, bit: u32) -> i32 {
    ((i >> bit) & 1) as i32
}

/// A meta-element as `init_meta` copies it into the family: where it lies against the basis object, its stiffness
/// (at most 10, negative for a negative element) and the box it reaches.
#[derive(Clone, Copy, Debug)]
pub struct MetaElement {
    pub kind: i16,
    pub s: f32,
    /// The inverse of the squared radius.
    pub rad2: f32,
    pub expx: f32,
    pub expy: f32,
    pub expz: f32,
    /// `len` of the old tube kinds.
    pub len: f32,
    /// The basis object's space to the element's own.
    pub imat: Float4x4,
    /// `bb->vec[0]` and `bb->vec[6]`: the box it reaches, in the basis object's space.
    pub min: Float3,
    pub max: Float3,
}

impl MetaElement {
    /// `init_meta`'s copy of one element `ml` of the object at `bob_world`, for the basis object whose inverse world
    /// matrix is `obinv`.
    #[must_use]
    pub fn new(ml: &dna::MetaElem, obinv: &Float4x4, bob_world: &Float4x4) -> MetaElement {
        // Too big a stiffness only looks ugly through the linear interpolation.
        let mut s = if ml.s > 10.0 { 10.0 } else { ml.s };
        if ml.flag & MB_NEGATIVE != 0 {
            s = -s;
        }
        let pos = Float4x4::IDENTITY.with_location([ml.x, ml.y, ml.z]);
        let rot = quat_to_mat3(ml.quat).to_4x4();
        // Basis object space -> world -> the element's object -> its position -> its rotation.
        let mat = obinv.mul(bob_world).mul(&pos).mul(&rot);
        // `invert_m4_m4` leaves zeros where there is no inverse.
        let imat = mat.inverted().unwrap_or(Float4x4([[0.0; 4]; 4]));
        let (mut expx, mut expy, mut expz) = (ml.rad, ml.rad, ml.rad);
        match ml.r#type {
            MB_CUBE => {
                expz += ml.expz;
                expy += ml.expy;
                expx += ml.expx;
            }
            MB_PLANE => {
                expy += ml.expy;
                expx += ml.expx;
            }
            MB_TUBE => expx += ml.expx,
            MB_ELLIPSOID => {
                expx *= ml.expx;
                expy *= ml.expy;
                expz *= ml.expz;
            }
            _ => {}
        }
        let corners = [
            [-expx, -expy, -expz],
            [expx, -expy, -expz],
            [expx, expy, -expz],
            [-expx, expy, -expz],
            [-expx, -expy, expz],
            [expx, -expy, expz],
            [expx, expy, expz],
            [-expx, expy, expz],
        ];
        let (mut min, mut max) = ([f32::MAX; 3], [-f32::MAX; 3]);
        for c in corners {
            let c = mat.transform_point(c);
            for a in 0..3 {
                let v = c.get(a).copied().unwrap_or(0.0);
                if let (Some(lo), Some(hi)) = (min.get_mut(a), max.get_mut(a)) {
                    *lo = if v < *lo { v } else { *lo };
                    *hi = if v > *hi { v } else { *hi };
                }
            }
        }
        MetaElement {
            kind: ml.r#type,
            s,
            rad2: 1.0 / (ml.rad * ml.rad),
            expx: ml.expx,
            expy: ml.expy,
            expz: ml.expz,
            len: ml.len,
            imat,
            min,
            max,
        }
    }

    /// `densfunc`: `(1 - r^2 / R^2)^3 * s`, nothing beyond the radius.
    fn density(&self, x: f32, y: f32, z: f32) -> f32 {
        let [mut dx, mut dy, mut dz] = self.imat.transform_point([x, y, z]);
        // How far a point is outside a segment, a rectangle or a box of half sizes `e`.
        let outside = |d: f32, e: f32| {
            if d > e {
                d - e
            } else if d < -e {
                d + e
            } else {
                0.0
            }
        };
        match self.kind {
            MB_CUBE => {
                dz = outside(dz, self.expz);
                dy = outside(dy, self.expy);
                dx = outside(dx, self.expx);
            }
            MB_PLANE => {
                dy = outside(dy, self.expy);
                dx = outside(dx, self.expx);
            }
            MB_TUBE => dx = outside(dx, self.expx),
            MB_ELLIPSOID => {
                dx /= self.expx;
                dy /= self.expy;
                dz /= self.expz;
            }
            // The old tube kinds (versioned to the others, but still read).
            MB_TUBEX => dx = outside(dx, self.len),
            MB_TUBEY => dy = outside(dy, self.len),
            MB_TUBEZ => dz = outside(dz, self.len),
            _ => {}
        }
        let dist2 = 1.0 - (dot_v3([dx, dy, dz], [dx, dy, dz]) * self.rad2);
        if dist2 < 0.0 { 0.0 } else { self.s * dist2 * dist2 * dist2 }
    }
}

/// `Box`: an axis-aligned box and the element it holds when it is a leaf.
#[derive(Clone, Copy, Debug)]
struct Bounds {
    min: Float3,
    max: Float3,
    ml: usize,
}

impl Bounds {
    /// `make_box_from_metaelem`.
    fn of(elems: &[MetaElement], ml: usize) -> Bounds {
        let e = elems.get(ml);
        Bounds { min: e.map_or([0.0; 3], |e| e.min), max: e.map_or([0.0; 3], |e| e.max), ml }
    }

    /// `make_box_union` of an element's box and this one.
    fn union(self, e: Option<&MetaElement>) -> Bounds {
        let Some(e) = e else { return self };
        let lo = |a: f32, b: f32| if a < b { a } else { b };
        let hi = |a: f32, b: f32| if a > b { a } else { b };
        Bounds {
            min: [lo(e.min[0], self.min[0]), lo(e.min[1], self.min[1]), lo(e.min[2], self.min[2])],
            max: [hi(e.max[0], self.max[0]), hi(e.max[1], self.max[1]), hi(e.max[2], self.max[2])],
            ml: self.ml,
        }
    }

    fn contains(&self, x: f32, y: f32, z: f32) -> bool {
        self.min[0] <= x
            && self.max[0] >= x
            && self.min[1] <= y
            && self.max[1] >= y
            && self.min[2] <= z
            && self.max[2] >= z
    }
}

/// `MetaballBVHNode`: two boxes, each a leaf or another node.
#[derive(Clone, Copy, Debug)]
struct Node {
    bb: [Bounds; 2],
    child: [Option<usize>; 2],
}

const EMPTY: Bounds = Bounds { min: [0.0; 3], max: [0.0; 3], ml: 0 };

/// The field: the elements and the tree of their boxes (node 0 is the root).
struct Field {
    thresh: f32,
    elems: Vec<MetaElement>,
    nodes: Vec<Node>,
}

impl Field {
    /// `metaball`: the threshold less the density of all elements whose boxes hold the point, summed in the order a
    /// queue goes through the tree.
    fn value(&self, queue: &mut Vec<usize>, x: f32, y: f32, z: f32) -> f32 {
        let mut dens = 0.0;
        queue.clear();
        queue.push(0);
        let mut back = 0;
        while let Some(node) = queue.get(back).and_then(|&n| self.nodes.get(n)).copied() {
            back += 1;
            for (bb, child) in node.bb.iter().zip(node.child) {
                if bb.contains(x, y, z) {
                    match child {
                        Some(c) => queue.push(c),
                        None => dens += self.elems.get(bb.ml).map_or(0.0, |e| e.density(x, y, z)),
                    }
                }
            }
        }
        self.thresh - dens
    }
}

/// `partition_mainb`: splits `mainb[start..end]` along axis `s` at `div`; returns where the second part starts (never
/// at `start`).
fn partition_mainb(mainb: &mut [usize], elems: &[MetaElement], start: usize, end: usize, s: usize, div: f32) -> usize {
    let centre2 = |mainb: &[usize], i: usize| {
        let e = mainb.get(i).and_then(|&m| elems.get(m));
        e.map_or(0.0, |e| e.max.get(s).copied().unwrap_or(0.0) + e.min.get(s).copied().unwrap_or(0.0))
    };
    let (mut i, mut j) = (start, end - 1);
    let div = div * 2.0;
    loop {
        while i < j && div > centre2(mainb, i) {
            i += 1;
        }
        while j > i && div < centre2(mainb, j) {
            j -= 1;
        }
        if i >= j {
            break;
        }
        mainb.swap(i, j);
        i += 1;
        j -= 1;
    }
    if i == start {
        i += 1;
    }
    i
}

/// Corner of a cube (`CORNER`): its place in the lattice, where that is, and the field's value there.
#[derive(Clone, Copy, Debug)]
struct Corner {
    ijk: [i32; 3],
    co: Float3,
    value: f32,
    next: u32,
}

/// A cube waiting to be polygonised (`CUBE`).
#[derive(Clone, Copy, Debug)]
struct Cube {
    i: i32,
    j: i32,
    k: i32,
    corners: [u32; 8],
}

/// `CENTERLIST`.
#[derive(Clone, Copy, Debug)]
struct Center {
    ijk: [i32; 3],
    next: u32,
}

/// `EDGELIST`: the vertex made on the edge between two corners.
#[derive(Clone, Copy, Debug)]
struct EdgeEntry {
    a: [i32; 3],
    b: [i32; 3],
    vid: i32,
    next: u32,
}

/// Directions of the faces of a cube: left, right, bottom, top, near, far (-x, +x, -y, +y, -z, +z).
const L: usize = 0;
const R: usize = 1;
const B: usize = 2;
const T: usize = 3;
const N: usize = 4;
const F: usize = 5;
/// Corners: left/right, bottom/top, near/far.
const LBN: usize = 0;
const LBF: usize = 1;
const LTN: usize = 2;
const LTF: usize = 3;
const RBN: usize = 4;
const RBF: usize = 5;
const RTN: usize = 6;
const RTF: usize = 7;
/// Edges.
const LB: usize = 0;
const LT: usize = 1;
const LN: usize = 2;
const LF: usize = 3;
const RB: usize = 4;
const RT: usize = 5;
const RN: usize = 6;
const RF: usize = 7;
const BN: usize = 8;
const BF: usize = 9;
const TN: usize = 10;
const TF: usize = 11;

/// The corners at the ends of each edge.
const CORNER1: [usize; 12] = [LBN, LTN, LBN, LBF, RBN, RTN, RBN, RBF, LBN, LBF, LTN, LTF];
const CORNER2: [usize; 12] = [LBF, LTF, LTN, LTF, RBF, RTF, RTN, RTF, RBN, RBF, RTN, RTF];
/// The face on the left and on the right going from the first corner to the second.
const LEFTFACE: [usize; 12] = [B, L, L, F, R, T, N, R, N, B, T, F];
const RIGHTFACE: [usize; 12] = [L, T, N, L, B, R, R, F, B, F, N, T];

fn at(table: &[usize; 12], e: usize) -> usize {
    table.get(e).copied().unwrap_or(0)
}

/// `nextcwedge`: the next edge clockwise around a face.
fn nextcwedge(edge: usize, face: usize) -> usize {
    match edge {
        LB => {
            if face == L {
                LF
            } else {
                BN
            }
        }
        LT => {
            if face == L {
                LN
            } else {
                TF
            }
        }
        LN => {
            if face == L {
                LB
            } else {
                TN
            }
        }
        LF => {
            if face == L {
                LT
            } else {
                BF
            }
        }
        RB => {
            if face == R {
                RN
            } else {
                BF
            }
        }
        RT => {
            if face == R {
                RF
            } else {
                TN
            }
        }
        RN => {
            if face == R {
                RT
            } else {
                BN
            }
        }
        RF => {
            if face == R {
                RB
            } else {
                TF
            }
        }
        BN => {
            if face == B {
                RB
            } else {
                LN
            }
        }
        BF => {
            if face == B {
                LB
            } else {
                RF
            }
        }
        TN => {
            if face == T {
                LT
            } else {
                RN
            }
        }
        TF => {
            if face == T {
                RT
            } else {
                LF
            }
        }
        _ => 0,
    }
}

/// `otherface`: the face beside an edge that isn't `face`.
fn otherface(edge: usize, face: usize) -> usize {
    let other = at(&LEFTFACE, edge);
    if face == other { at(&RIGHTFACE, edge) } else { other }
}

/// `cubetable` and `faces`: for each of the 256 cases, the polygons as lists of edges, and the faces of the cube the
/// surface goes through.
struct CubeTable {
    polys: Vec<Vec<Vec<usize>>>,
    faces: Vec<u8>,
}

/// `makecubetable`. The original prepends to its lists; the lists here are in the order it reads them back.
fn cube_table() -> &'static CubeTable {
    static TABLE: OnceLock<CubeTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut polys = Vec::with_capacity(256);
        let mut faces = Vec::with_capacity(256);
        for i in 0..256usize {
            let pos: [bool; 8] = std::array::from_fn(|c| (i >> c) & 1 == 1);
            let positive = |c: usize| pos.get(c).copied().unwrap_or(false);
            let crosses = |e: usize| positive(at(&CORNER1, e)) != positive(at(&CORNER2, e));
            let mut done = [false; 12];
            let mut lists: Vec<Vec<usize>> = Vec::new();
            for e in 0..12 {
                if done.get(e).copied().unwrap_or(true) || !crosses(e) {
                    continue;
                }
                let mut ints = Vec::new();
                let (start, mut edge) = (e, e);
                // The face to the right of the edge from the positive corner to the negative one.
                let mut face = if positive(at(&CORNER1, e)) { at(&RIGHTFACE, e) } else { at(&LEFTFACE, e) };
                loop {
                    edge = nextcwedge(edge, face);
                    if let Some(d) = done.get_mut(edge) {
                        *d = true;
                    }
                    if crosses(edge) {
                        ints.push(edge);
                        if edge == start {
                            break;
                        }
                        face = otherface(edge, face);
                    }
                }
                ints.reverse();
                lists.push(ints);
            }
            lists.reverse();
            let mut f = 0u8;
            for &e in lists.iter().flatten() {
                for (face, edges) in [
                    (L, [LB, LT, LN, LF]),
                    (R, [RB, RT, RN, RF]),
                    (B, [LB, RB, BN, BF]),
                    (T, [LT, RT, TN, TF]),
                    (N, [LN, RN, BN, TN]),
                    (F, [LF, RF, BF, TF]),
                ] {
                    if edges.contains(&e) {
                        f |= 1 << face;
                    }
                }
            }
            polys.push(lists);
            faces.push(f);
        }
        CubeTable { polys, faces }
    })
}

/// `PROCESS`: the field, the hash tables and what is made.
struct Process {
    field: Field,
    size: f32,
    converge_res: u32,
    /// `bvh_queue`.
    queue: Vec<usize>,
    /// `mainb`: the elements in the order the tree was built in.
    mainb: Vec<usize>,
    cubes: Vec<Cube>,
    center_heads: Vec<u32>,
    centers: Vec<Center>,
    corner_heads: Vec<u32>,
    corners: Vec<Corner>,
    edge_heads: Vec<u32>,
    edges: Vec<EdgeEntry>,
    /// `indices`: a triangle repeats its last corner.
    indices: Vec<[i32; 4]>,
    co: Vec<Float3>,
    no: Vec<Float3>,
}

impl Process {
    /// `build_bvh_spatial`: splits the elements in the middle of the longest axis of `allbox`.
    fn build_bvh_spatial(&mut self, node: usize, start: usize, end: usize, allbox: Bounds) {
        let dim = sub_v3(allbox.max, allbox.min);
        let mut s = 0;
        if dim[1] > dim[0] && dim[1] > dim[2] {
            s = 1;
        } else if dim[2] > dim[1] && dim[2] > dim[0] {
            s = 2;
        }
        let div = allbox.min.get(s).copied().unwrap_or(0.0) + (dim.get(s).copied().unwrap_or(0.0) / 2.0);
        let part = partition_mainb(&mut self.mainb, &self.field.elems, start, end, s, div);
        let (bb0, bb1) = {
            let elems = &self.field.elems;
            let elem = |j: usize| self.mainb.get(j).and_then(|&m| elems.get(m));
            let first = |j: usize| Bounds::of(elems, self.mainb.get(j).copied().unwrap_or(0));
            let mut bb0 = first(start);
            if part > start + 1 {
                for j in start..part {
                    bb0 = bb0.union(elem(j));
                }
            }
            let mut bb1 = Bounds { min: [f32::MAX; 3], max: [-f32::MAX; 3], ml: 0 };
            if part < end {
                bb1 = first(part);
                if part < end - 1 {
                    for j in part..end {
                        bb1 = bb1.union(elem(j));
                    }
                }
            }
            (bb0, bb1)
        };
        let child0 = (part > start + 1).then(|| self.new_node());
        let child1 = (part < end && part < end - 1).then(|| self.new_node());
        if let Some(n) = self.field.nodes.get_mut(node) {
            *n = Node { bb: [bb0, bb1], child: [child0, child1] };
        }
        if let Some(c) = child0 {
            self.build_bvh_spatial(c, start, part, bb0);
        }
        if let Some(c) = child1 {
            self.build_bvh_spatial(c, part, end, bb1);
        }
    }

    fn new_node(&mut self) -> usize {
        self.field.nodes.push(Node { bb: [EMPTY; 2], child: [None; 2] });
        self.field.nodes.len() - 1
    }

    fn metaball(&mut self, [x, y, z]: Float3) -> f32 {
        self.field.value(&mut self.queue, x, y, z)
    }

    fn corner(&self, c: u32) -> Corner {
        self.corners.get(c as usize).copied().unwrap_or(Corner { ijk: [0; 3], co: [0.0; 3], value: 0.0, next: NONE })
    }

    /// `setcorner`: the corner at a place of the lattice, its value worked out the first time.
    fn setcorner(&mut self, i: i32, j: i32, k: i32) -> u32 {
        let index = hash(i, j, k);
        let head = self.corner_heads.get(index).copied().unwrap_or(NONE);
        let mut c = head;
        while let Some(corner) = self.corners.get(c as usize) {
            if corner.ijk == [i, j, k] {
                return c;
            }
            c = corner.next;
        }
        let co = [(i as f32 - 0.5) * self.size, (j as f32 - 0.5) * self.size, (k as f32 - 0.5) * self.size];
        let value = self.metaball(co);
        let id = self.corners.len() as u32;
        self.corners.push(Corner { ijk: [i, j, k], co, value, next: head });
        if let Some(h) = self.corner_heads.get_mut(index) {
            *h = id;
        }
        id
    }

    /// `setcenter`: marks a cube as found; whether it was before.
    fn setcenter(&mut self, i: i32, j: i32, k: i32) -> bool {
        let index = hash(i, j, k);
        let head = self.center_heads.get(index).copied().unwrap_or(NONE);
        let mut l = head;
        while let Some(c) = self.centers.get(l as usize) {
            if c.ijk == [i, j, k] {
                return true;
            }
            l = c.next;
        }
        let id = self.centers.len() as u32;
        self.centers.push(Center { ijk: [i, j, k], next: head });
        if let Some(h) = self.center_heads.get_mut(index) {
            *h = id;
        }
        false
    }

    /// The two ends of an edge, the lower first (`setedge`, `getedge`), and their chain.
    fn edge_key(a: [i32; 3], b: [i32; 3]) -> ([i32; 3], [i32; 3], usize) {
        let swap = a[0] > b[0] || (a[0] == b[0] && (a[1] > b[1] || (a[1] == b[1] && a[2] > b[2])));
        let (a, b) = if swap { (b, a) } else { (a, b) };
        (a, b, hash(a[0], a[1], a[2]) + hash(b[0], b[1], b[2]))
    }

    /// `getedge`.
    fn getedge(&self, a: [i32; 3], b: [i32; 3]) -> Option<i32> {
        let (a, b, index) = Self::edge_key(a, b);
        let mut q = self.edge_heads.get(index).copied().unwrap_or(NONE);
        while let Some(e) = self.edges.get(q as usize) {
            if e.a == a && e.b == b {
                return Some(e.vid);
            }
            q = e.next;
        }
        None
    }

    /// `setedge`.
    fn setedge(&mut self, a: [i32; 3], b: [i32; 3], vid: i32) {
        let (a, b, index) = Self::edge_key(a, b);
        let head = self.edge_heads.get(index).copied().unwrap_or(NONE);
        let id = self.edges.len() as u32;
        self.edges.push(EdgeEntry { a, b, vid, next: head });
        if let Some(h) = self.edge_heads.get_mut(index) {
            *h = id;
        }
    }

    /// `vertid`: the vertex between two corners, made the first time.
    fn vertid(&mut self, c1: u32, c2: u32) -> i32 {
        let (c1, c2) = (self.corner(c1), self.corner(c2));
        if let Some(vid) = self.getedge(c1.ijk, c2.ijk) {
            return vid;
        }
        let v = self.converge(&c1, &c2);
        // The normals are summed from the faces as they come (`USE_ACCUM_NORMAL`).
        self.co.push(v);
        self.no.push([0.0; 3]);
        let vid = self.co.len() as i32 - 1;
        self.setedge(c1.ijk, c2.ijk, vid);
        vid
    }

    /// `converge`: where the surface crosses between two corners, by halving a few times and then linearly.
    fn converge(&mut self, c1: &Corner, c2: &Corner) -> Float3 {
        let (mut c1_value, mut c1_co, mut c2_value, mut c2_co) =
            if c1.value < c2.value { (c2.value, c2.co, c1.value, c1.co) } else { (c1.value, c1.co, c2.value, c2.co) };
        for _ in 0..self.converge_res {
            let p = interp_v3(c1_co, c2_co, 0.5);
            let dens = self.metaball(p);
            if dens > 0.0 {
                (c1_value, c1_co) = (dens, p);
            } else {
                (c2_value, c2_co) = (dens, p);
            }
        }
        let tmp = -c1_value / (c2_value - c1_value);
        interp_v3(c1_co, c2_co, tmp)
    }

    /// `add_cube`: puts a cube not found before on the stack.
    fn add_cube(&mut self, i: i32, j: i32, k: i32) {
        if self.setcenter(i, j, k) {
            return;
        }
        let mut corners = [0; 8];
        for (n, c) in corners.iter_mut().enumerate() {
            *c = self.setcorner(i + bit(n, 2), j + bit(n, 1), k + bit(n, 0));
        }
        self.cubes.push(Cube { i, j, k, corners });
    }

    /// `make_face`, with the normals summed into its vertices.
    fn make_face(&mut self, i1: i32, i2: i32, i3: i32, i4: i32) {
        self.indices.push([i1, i2, i3, i4]);
        let co = |v: i32| self.co.get(v as usize).copied().unwrap_or([0.0; 3]);
        if i4 == i3 {
            let (a, b, c) = (co(i1), co(i2), co(i3));
            let n = normal_tri_v3(a, b, c);
            accumulate_vertex_normals(&mut self.no, &[i1, i2, i3], n, &[a, b, c]);
        } else {
            let (a, b, c, d) = (co(i1), co(i2), co(i3), co(i4));
            let n = normal_quad_v3(a, b, c, d);
            accumulate_vertex_normals(&mut self.no, &[i1, i2, i3, i4], n, &[a, b, c, d]);
        }
    }

    /// `docube`: adds the neighbours the surface goes on into and the polygons of a cube.
    fn docube(&mut self, cube: &Cube) {
        let table = cube_table();
        let mut index = 0;
        for (i, &c) in cube.corners.iter().enumerate() {
            if self.corner(c).value > 0.0 {
                index += 1 << i;
            }
        }
        let faces = usize::from(table.faces.get(index).copied().unwrap_or(0));
        let (i, j, k) = (cube.i, cube.j, cube.k);
        for (b, [di, dj, dk]) in
            [[-1, 0, 0], [1, 0, 0], [0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1]].into_iter().enumerate()
        {
            if bit(faces, b as u32) == 1 {
                self.add_cube(i + di, j + dj, k + dk);
            }
        }
        for poly in table.polys.get(index).into_iter().flatten() {
            let mut indexar = [0; 8];
            let mut count = 0;
            for &e in poly {
                let c1 = cube.corners.get(at(&CORNER1, e)).copied().unwrap_or(0);
                let c2 = cube.corners.get(at(&CORNER2, e)).copied().unwrap_or(0);
                let vid = self.vertid(c1, c2);
                if let Some(slot) = indexar.get_mut(count) {
                    *slot = vid;
                }
                count += 1;
            }
            let [a0, a1, a2, a3, a4, a5, a6, _] = indexar;
            match count {
                3 => self.make_face(a2, a1, a0, a0),
                4 => self.make_face(a3, a2, a1, a0),
                5 => {
                    self.make_face(a3, a2, a1, a0);
                    self.make_face(a4, a3, a0, a0);
                }
                6 => {
                    self.make_face(a3, a2, a1, a0);
                    self.make_face(a5, a4, a3, a0);
                }
                7 => {
                    self.make_face(a3, a2, a1, a0);
                    self.make_face(a5, a4, a3, a0);
                    self.make_face(a6, a5, a0, a0);
                }
                _ => {}
            }
        }
    }

    /// `find_first_points`: from the middle of an element's box outwards in 26 directions, the first cube the surface
    /// goes through in each.
    fn find_first_points(&mut self, em: usize) {
        let Some(ml) = self.mainb.get(em).and_then(|&m| self.field.elems.get(m)).copied() else { return };
        let size = self.size;
        let mid = [0.5 * (ml.min[0] + ml.max[0]), 0.5 * (ml.min[1] + ml.max[1]), 0.5 * (ml.min[2] + ml.max[2])];
        let center = mid.map(|p| (p / size + 1.0).floor() as i32);
        let next_lattice = |p: Float3| p.map(|p| ((p / size) + 0.5).ceil() as i32);
        let lbn = next_lattice(ml.min).map(|v| v - 1);
        let rtf = next_lattice(ml.max);
        for d0 in -1..=1 {
            for d1 in -1..=1 {
                for d2 in -1..=1 {
                    if d0 == 0 && d1 == 0 && d2 == 0 {
                        continue;
                    }
                    let mut it = center;
                    let c = self.setcorner(it[0], it[1], it[2]);
                    let mut b = self.corner(c).value;
                    loop {
                        it = [it[0] + d0, it[1] + d1, it[2] + d2];
                        let a = b;
                        let c = self.setcorner(it[0], it[1], it[2]);
                        b = self.corner(c).value;
                        if a * b < 0.0 {
                            let add = [it[0] - d0, it[1] - d1, it[2] - d2];
                            let add = [add[0].min(it[0]), add[1].min(it[1]), add[2].min(it[2])];
                            self.add_cube(add[0], add[1], add[2]);
                            break;
                        }
                        let inside = it[0] > lbn[0]
                            && it[1] > lbn[1]
                            && it[2] > lbn[2]
                            && it[0] < rtf[0]
                            && it[1] < rtf[1]
                            && it[2] < rtf[2];
                        if !inside {
                            break;
                        }
                    }
                }
            }
        }
    }

    /// `polygonize`: the first cubes near every element, then cubes off the stack until there are none.
    fn polygonize(&mut self) {
        self.center_heads = vec![NONE; HASHSIZE];
        self.corner_heads = vec![NONE; HASHSIZE];
        self.edge_heads = vec![NONE; 2 * HASHSIZE];
        for i in 0..self.mainb.len() {
            self.find_first_points(i);
        }
        while let Some(c) = self.cubes.pop() {
            self.docube(&c);
        }
    }
}

/// `accumulate_vertex_normals_v3` (until blenlib): a face's normal added to each of its corners' vertices, weighed by
/// the corner's angle.
fn accumulate_vertex_normals(no: &mut [Float3], verts: &[i32], f_no: Float3, co: &[Float3]) {
    let n = co.len();
    let edge = |i: usize| {
        let a = co.get(i).copied().unwrap_or([0.0; 3]);
        let b = co.get((i + 1) % n).copied().unwrap_or([0.0; 3]);
        normalize_v3(sub_v3(b, a)).0
    };
    let vdiffs: Vec<Float3> = (0..n).map(edge).collect();
    let mut prev = vdiffs.last().copied().unwrap_or([0.0; 3]);
    for (&cur, &v) in vdiffs.iter().zip(verts) {
        let fac = safe_acos_approx(-dot_v3(cur, prev));
        if let Some(vn) = no.get_mut(v as usize) {
            vn[0] += f_no[0] * fac;
            vn[1] += f_no[1] * fac;
            vn[2] += f_no[2] * fac;
        }
        prev = cur;
    }
}

/// A metaball family's surface: vertices, faces (a triangle repeats its last corner) and the vertices' normals the
/// tessellation summed (`mesh_vert_normals_assign`).
#[derive(Clone, Debug, Default)]
pub struct Polygonized {
    pub positions: Vec<Float3>,
    pub faces: Vec<[i32; 4]>,
    pub vert_normals: Vec<Float3>,
}

/// `BKE_mball_polygonize` after `init_meta`: the surface of `elems` for the basis object at `object_to_world`, whose
/// metaball is `mb`; `None` where the original makes no mesh (never updated in the viewport, no elements, a basis
/// object too small for its family, no faces). Transforms in progress (`G.moving`) are not known here: the full
/// resolution is used.
#[must_use]
pub fn polygonize(
    mb: &dna::MetaBall,
    is_render: bool,
    object_to_world: &Float4x4,
    elems: Vec<MetaElement>,
) -> Option<Polygonized> {
    let thresh = mb.thresh;
    let converge_res = if thresh < 0.001 {
        16
    } else if thresh < 0.01 {
        8
    } else if thresh < 0.1 {
        4
    } else {
        2
    };
    if !is_render && mb.flag == MB_UPDATE_NEVER {
        return None;
    }
    let size = if is_render { mb.rendersize } else { mb.wiresize };
    let first = elems.first()?;
    let mut allbb = Bounds { min: first.min, max: first.max, ml: 0 };
    for e in elems.iter().skip(1) {
        allbb = allbb.union(Some(e));
    }
    let count = elems.len();
    let mut process = Process {
        field: Field { thresh, elems, nodes: vec![Node { bb: [EMPTY; 2], child: [None; 2] }] },
        size,
        converge_res,
        queue: Vec::new(),
        mainb: (0..count).collect(),
        cubes: Vec::new(),
        center_heads: Vec::new(),
        centers: Vec::new(),
        corner_heads: Vec::new(),
        corners: Vec::new(),
        edge_heads: Vec::new(),
        edges: Vec::new(),
        indices: Vec::with_capacity(MBALL_ARRAY_LEN_INIT),
        co: Vec::with_capacity(MBALL_ARRAY_LEN_INIT),
        no: Vec::with_capacity(MBALL_ARRAY_LEN_INIT),
    };
    process.build_bvh_spatial(0, 0, count, allbb);
    // No surface for a basis object too small against its family (the resolution would be far too high).
    let eps = 0.00001f32;
    for (axis, (lo, hi)) in object_to_world.0.iter().zip(allbb.min.iter().zip(&allbb.max)).take(3) {
        let length_squared = axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2];
        let side = eps * (hi - lo);
        if length_squared < side * side {
            return None;
        }
    }
    process.polygonize();
    if process.indices.is_empty() {
        return None;
    }
    let vert_normals = process.no.into_iter().map(|n| normalize_v3(n).0).collect();
    Some(Polygonized { positions: process.co, faces: process.indices, vert_normals })
}

impl Polygonized {
    /// The mesh: the faces' corners in order, edges made from them (`mesh_calc_edges`).
    #[must_use]
    pub fn to_mesh(&self) -> MeshData {
        let mut mesh = MeshData { positions: self.positions.clone(), face_offsets: vec![0], ..MeshData::default() };
        for &[a, b, c, d] in &self.faces {
            mesh.corner_verts.extend_from_slice(&[a, b, c]);
            if c != d {
                mesh.corner_verts.push(d);
            }
            mesh.face_offsets.push(mesh.corner_verts.len() as i32);
        }
        let edges = calc_edges(OffsetIndices::new(&mesh.face_offsets), &mesh.corner_verts, &[], false);
        (mesh.edges, mesh.corner_edges) = (edges.edges, edges.corner_edges);
        mesh
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::Zeroable;

    fn ball(x: f32, rad: f32) -> dna::MetaElem {
        dna::MetaElem { x, rad, s: 2.0, quat: [1.0, 0.0, 0.0, 0.0], r#type: MB_BALL, ..Zeroable::zeroed() }
    }

    fn metaball() -> dna::MetaBall {
        dna::MetaBall { thresh: 0.6, wiresize: 0.4, rendersize: 0.2, ..Zeroable::zeroed() }
    }

    #[test]
    fn every_case_of_the_cube_table_closes_its_polygons() {
        let table = cube_table();
        assert_eq!(table.polys.len(), 256);
        // No corner inside, or all: nothing crosses.
        assert!(table.polys[0].is_empty() && table.polys[255].is_empty());
        // One corner inside: one triangle, through the three faces at that corner.
        assert_eq!(table.polys[1].iter().map(Vec::len).collect::<Vec<_>>(), [3]);
        assert_eq!(table.faces[1].count_ones(), 3);
        for (i, lists) in table.polys.iter().enumerate() {
            // Each edge between an inside and an outside corner is in exactly one polygon.
            let crossing = (0..12).filter(|&e| ((i >> CORNER1[e]) & 1) != ((i >> CORNER2[e]) & 1)).count();
            assert_eq!(lists.iter().map(Vec::len).sum::<usize>(), crossing, "case {i}");
        }
    }

    #[test]
    fn a_ball_is_a_closed_surface_at_its_threshold() {
        let id = Float4x4::IDENTITY;
        let elems = vec![MetaElement::new(&ball(0.0, 2.0), &id, &id)];
        let p = polygonize(&metaball(), false, &id, elems.clone()).unwrap();
        let mesh = p.to_mesh();
        // A closed surface: every edge has two faces.
        let mut uses = vec![0; mesh.edges.len()];
        for &e in &mesh.corner_edges {
            uses[e as usize] += 1;
        }
        assert!(uses.iter().all(|&u| u == 2));
        // Where s (1 - r^2 / R^2)^3 = thresh: r = R sqrt(1 - (thresh / s)^(1/3)).
        let r = 2.0 * (1.0 - (0.6f32 / 2.0).cbrt()).sqrt();
        for v in &p.positions {
            let d = dot_v3(*v, *v).sqrt();
            assert!((d - r).abs() < 0.02, "{d} not {r}");
        }
        // Normals point outwards.
        assert!(p.positions.iter().zip(&p.vert_normals).all(|(v, n)| dot_v3(*v, *n) > 0.0));
        // Never in the viewport; a negative ball alone has no surface.
        assert!(polygonize(&dna::MetaBall { flag: MB_UPDATE_NEVER, ..metaball() }, false, &id, elems).is_none());
        let negative = dna::MetaElem { flag: MB_NEGATIVE, ..ball(0.0, 2.0) };
        assert!(polygonize(&metaball(), false, &id, vec![MetaElement::new(&negative, &id, &id)]).is_none());
    }
}
