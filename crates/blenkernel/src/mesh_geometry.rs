// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// The formulas are those of source/blender/blenkernel/intern/mesh_normals.cc and mesh_tessellate.cc
// (v5.3.1); the way through the mesh is ours.

//! Face normals, vertex normals and triangles in one pass over the faces.
//!
//! The original first lists the faces around every vertex, then visits each vertex and looks its
//! faces up again, and goes over all faces two more times for their normals and triangles. Here a
//! face adds its part to its vertices while its corners are at hand, and the direction along each
//! side is computed once for the two corners it ends at. No list of faces is made.
//!
//! Sums of floats depend on their order. The original adds a vertex's faces from the lowest number
//! up, and a pass over the faces does the same. On many threads each block of faces writes straight
//! to the vertices no other block uses; what it has for shared ones is kept aside and added block by
//! block afterwards. So the bits are the original's on any number of threads.

use crate::Mesh;
use blenlib::Float3;
use blenlib::math_geom::{is_quad_flip_first_third, normal_poly_newell, safe_acos_approx};
use blenlib::math_vector::{add_v3, dot_v3, mul_v3_fl, normalize_v3, sub_v3};
use blenlib::math_vector_types::normalize;
use blenlib::polyfill::{polyfill_2d, project_to_plane};
use rayon::prelude::*;
use std::ops::Range;

/// Vertices are given to blocks of faces in pieces of this many.
const CHUNK_BITS: u32 = 10;
const CHUNK: usize = 1 << CHUNK_BITS;

/// A block of faces smaller than this isn't worth a thread.
const MIN_BLOCK: usize = 4096;

/// What drawing a mesh needs besides its arrays.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MeshGeometry {
    /// `Mesh::face_normals`.
    pub face_normals: Vec<Float3>,
    /// `Mesh::vert_normals`.
    pub vert_normals: Vec<Float3>,
    /// `Mesh::corner_tris`, as corner indices (empty when not asked for).
    pub corner_tris: Vec<[u32; 3]>,
}

/// `normals_calc_faces`, `normals_calc_verts` and `corner_tris_calc_with_normals` at once; without
/// the triangles when `with_tris` is false.
#[must_use]
pub fn mesh_geometry(mesh: &Mesh<'_>, with_tris: bool) -> MeshGeometry {
    let blocks = (mesh.faces_num() / MIN_BLOCK).clamp(1, rayon::current_num_threads() * 2);
    geometry_in_blocks(mesh, with_tris, blocks).unwrap_or_else(|| {
        // Faces next to each other share no vertices with their neighbours in memory: the
        // original's way is faster then.
        let face_normals = crate::mesh_normals::face_normals(mesh);
        MeshGeometry {
            vert_normals: crate::mesh_normals::vert_normals_gathered(mesh, &face_normals),
            corner_tris: if with_tris { crate::mesh_tessellate::corner_tris(mesh, &face_normals) } else { Vec::new() },
            face_normals,
        }
    })
}

/// A block of faces and the parts of the output it owns.
struct Block<'a> {
    faces: Range<usize>,
    face_normals: &'a mut [Float3],
    tris: &'a mut [[u32; 3]],
    /// By piece of [`CHUNK`] vertices: the piece, when this block alone uses it.
    verts: Vec<Option<&'a mut [Float3]>>,
}

/// Where the triangles of face `f` start when every face has three corners or more
/// (`poly_to_tri_count`).
fn tri_start(mesh: &Mesh<'_>, f: usize) -> usize {
    let corner = mesh.face_offsets.get(f).map_or(0, |&o| usize::try_from(o).unwrap_or(0));
    corner.saturating_sub(2 * f)
}

/// [`mesh_geometry`] in the given number of blocks; `None` when more than half of what the blocks
/// touch would be shared, or a face is broken.
fn geometry_in_blocks(mesh: &Mesh<'_>, with_tris: bool, blocks_num: usize) -> Option<MeshGeometry> {
    let (faces_num, verts_num) = (mesh.faces_num(), mesh.verts_num());
    let range = |b: usize| b * faces_num / blocks_num..(b + 1) * faces_num / blocks_num;
    let pieces_num = verts_num.div_ceil(CHUNK);
    // Which pieces of the vertices each block uses (nothing to ask when there is one block).
    let uses: Vec<Option<Vec<bool>>> = if blocks_num == 1 {
        vec![faces_valid(mesh, range(0)).then(Vec::new)]
    } else {
        (0..blocks_num).into_par_iter().map(|b| pieces_used(mesh, range(b), pieces_num)).collect()
    };
    let uses: Vec<Vec<bool>> = uses.into_iter().collect::<Option<_>>()?;
    let mut owner = vec![Owner::Nobody; pieces_num];
    for (b, used) in uses.iter().enumerate() {
        for (o, _) in owner.iter_mut().zip(used).filter(|(_, used)| **used) {
            *o = if *o == Owner::Nobody { Owner::Block(b) } else { Owner::Shared };
        }
    }
    if blocks_num > 1 {
        let touched: usize = uses.iter().map(|u| u.iter().filter(|&&u| u).count()).sum();
        let owned = owner.iter().filter(|o| matches!(o, Owner::Block(_))).count();
        if owned * 2 < touched {
            return None;
        }
    }

    let mut out = MeshGeometry {
        face_normals: vec![[0.0; 3]; faces_num],
        vert_normals: vec![[0.0; 3]; verts_num],
        corner_tris: vec![[0; 3]; if with_tris { tri_start(mesh, faces_num) } else { 0 }],
    };
    if blocks_num == 1 {
        let mut scratch = Scratch::default();
        calc_block(
            mesh,
            0..faces_num,
            &mut out.face_normals,
            &mut out.corner_tris,
            &mut Whole(&mut out.vert_normals),
            &mut scratch,
        );
    } else {
        let mut blocks = Vec::with_capacity(blocks_num);
        let (mut face_normals, mut tris) = (out.face_normals.as_mut_slice(), out.corner_tris.as_mut_slice());
        for b in 0..blocks_num {
            let faces = range(b);
            let tris_num = if with_tris { tri_start(mesh, faces.end) - tri_start(mesh, faces.start) } else { 0 };
            let (own_normals, rest) = std::mem::take(&mut face_normals).split_at_mut(faces.len());
            let (own_tris, rest_tris) = std::mem::take(&mut tris).split_at_mut_checked(tris_num)?;
            (face_normals, tris) = (rest, rest_tris);
            let mut verts = Vec::new();
            verts.resize_with(pieces_num, || None);
            blocks.push(Block { faces, face_normals: own_normals, tris: own_tris, verts });
        }
        for ((i, piece), o) in out.vert_normals.chunks_mut(CHUNK).enumerate().zip(&owner) {
            if let Owner::Block(b) = o
                && let Some(slot) = blocks.get_mut(*b).and_then(|b| b.verts.get_mut(i))
            {
                *slot = Some(piece);
            }
        }
        let aside: Vec<Vec<(u32, Float3)>> = blocks
            .into_par_iter()
            .with_max_len(1)
            .map(|b| {
                let mut sink = Pieces { own: b.verts, aside: Vec::new() };
                calc_block(mesh, b.faces, b.face_normals, b.tris, &mut sink, &mut Scratch::default());
                sink.aside
            })
            .collect();
        for &(v, part) in aside.iter().flatten() {
            if let Some(n) = out.vert_normals.get_mut(v as usize) {
                *n = add_v3(*n, part);
            }
        }
    }
    finish_vert_normals(mesh, &mut out.vert_normals);
    Some(out)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Owner {
    Nobody,
    Block(usize),
    Shared,
}

/// Whether the corners of these faces follow each other, three or more per face.
fn faces_valid(mesh: &Mesh<'_>, faces: Range<usize>) -> bool {
    let offsets = mesh.face_offsets.get(faces.start..=faces.end).unwrap_or(&[]);
    let corners = mesh.corners_num();
    let ends = [offsets.first(), offsets.last()];
    ends.iter().all(|o| o.is_some_and(|&o| usize::try_from(o).is_ok_and(|o| o <= corners)))
        // No early way out, so that the compiler can compare many at once.
        && offsets.iter().zip(offsets.iter().skip(1)).fold(true, |ok, (a, b)| ok & (b.wrapping_sub(*a) >= 3))
}

/// The pieces of the vertices a block uses; `None` when a face of it is broken.
fn pieces_used(mesh: &Mesh<'_>, faces: Range<usize>, pieces_num: usize) -> Option<Vec<bool>> {
    if !faces_valid(mesh, faces.clone()) {
        return None;
    }
    let corner = |f: usize| mesh.face_offsets.get(f).map_or(0, |&o| o as usize);
    let mut used = vec![false; pieces_num];
    let mut last = usize::MAX;
    for &v in mesh.corner_verts.get(corner(faces.start)..corner(faces.end))? {
        let piece = v.cast_unsigned() as usize >> CHUNK_BITS;
        if piece != last {
            last = piece;
            if let Some(u) = used.get_mut(piece) {
                *u = true;
            }
        }
    }
    Some(used)
}

/// Where the parts of the vertex normals go.
trait Sink {
    fn add(&mut self, vert: i32, part: Float3);
}

/// All vertices, for the only block.
struct Whole<'a>(&'a mut [Float3]);

impl Sink for Whole<'_> {
    #[inline(always)]
    fn add(&mut self, vert: i32, part: Float3) {
        if let Some(n) = self.0.get_mut(vert.cast_unsigned() as usize) {
            *n = add_v3(*n, part);
        }
    }
}

/// The pieces a block owns; the rest is put aside.
struct Pieces<'a> {
    own: Vec<Option<&'a mut [Float3]>>,
    aside: Vec<(u32, Float3)>,
}

impl Sink for Pieces<'_> {
    #[inline(always)]
    fn add(&mut self, vert: i32, part: Float3) {
        let v = vert.cast_unsigned();
        if let Some(Some(piece)) = self.own.get_mut((v >> CHUNK_BITS) as usize) {
            if let Some(n) = piece.get_mut(v as usize & (CHUNK - 1)) {
                *n = add_v3(*n, part);
            }
        } else {
            self.aside.push((v, part));
        }
    }
}

/// Lists kept from one n-gon to the next.
#[derive(Default)]
struct Scratch {
    positions: Vec<Float3>,
    verts: Vec<i32>,
    tris: Vec<[u32; 3]>,
}

/// The faces of one block.
fn calc_block(
    mesh: &Mesh<'_>,
    faces: Range<usize>,
    face_normals: &mut [Float3],
    mut tris: &mut [[u32; 3]],
    sink: &mut impl Sink,
    scratch: &mut Scratch,
) {
    let positions: &[Float3] = &mesh.positions;
    let corner_verts: &[i32] = &mesh.corner_verts;
    let at = |v: i32| positions.get(v.cast_unsigned() as usize).copied().unwrap_or([0.0; 3]);
    let offsets = mesh.face_offsets.get(faces.start..=faces.end).unwrap_or(&[]);
    for (offset, normal) in offsets.windows(2).zip(face_normals) {
        let [start, end] = *offset else { return };
        let start = start.cast_unsigned();
        let cv = corner_verts.get(start as usize..end.cast_unsigned() as usize).unwrap_or(&[]);
        let tris_num = if tris.is_empty() { 0 } else { cv.len().saturating_sub(2) };
        let Some((own, rest)) = std::mem::take(&mut tris).split_at_mut_checked(tris_num) else { return };
        tris = rest;
        if let &[v0, v1, v2, v3] = cv
            && v0 != v1
            && v0 != v2
            && v0 != v3
            && v1 != v2
            && v1 != v3
            && v2 != v3
        {
            let p = [at(v0), at(v1), at(v2), at(v3)];
            let (n, w) = quad(p);
            *normal = n;
            sink.add(v0, mul_v3_fl(n, w[0]));
            sink.add(v1, mul_v3_fl(n, w[1]));
            sink.add(v2, mul_v3_fl(n, w[2]));
            sink.add(v3, mul_v3_fl(n, w[3]));
            if let [a, b] = own {
                let flip = is_quad_flip_first_third(p[0], p[1], p[2], p[3]);
                (*a, *b) = quad_tris(start, flip);
            }
        } else {
            *normal = polygon(cv, start, at, own, sink, scratch);
        }
    }
}

/// A quad's triangles: cut from the first corner to the third, or the other way when that would
/// fold it.
#[inline(always)]
pub(crate) fn quad_tris(s: u32, flip: bool) -> ([u32; 3], [u32; 3]) {
    if flip { ([s, s + 1, s + 3], [s + 1, s + 2, s + 3]) } else { ([s, s + 1, s + 2], [s, s + 2, s + 3]) }
}

/// One number per corner (or side) of a quad.
type Lanes = [f32; 4];

#[inline(always)]
fn add4(a: Lanes, b: Lanes) -> Lanes {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

#[inline(always)]
fn sub4(a: Lanes, b: Lanes) -> Lanes {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

#[inline(always)]
fn mul4(a: Lanes, b: Lanes) -> Lanes {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

#[inline(always)]
fn next4(a: Lanes) -> Lanes {
    [a[1], a[2], a[3], a[0]]
}

#[inline(always)]
fn prev4(a: Lanes) -> Lanes {
    [a[3], a[0], a[1], a[2]]
}

/// One component of Newell's method: each corner with the one before it, added from the first
/// corner on. `e` is the component along each side, `c` the other component at each corner.
#[inline(always)]
fn newell4(e: Lanes, c: Lanes) -> f32 {
    // `prev - curr` is the side before the corner the other way around, so the products are taken
    // off, from zero: a sum of zeros stays plus zero.
    let t = mul4(prev4(e), add4(prev4(c), c));
    (((0.0 - t[0]) - t[1]) - t[2]) - t[3]
}

/// A quad's normal (`normal_calc_ngon`) and its sides, each from its corner to the next.
#[inline(always)]
fn quad_sides(p: [Float3; 4]) -> (Float3, [Lanes; 3]) {
    let x = [p[0][0], p[1][0], p[2][0], p[3][0]];
    let y = [p[0][1], p[1][1], p[2][1], p[3][1]];
    let z = [p[0][2], p[1][2], p[2][2], p[3][2]];
    let (ex, ey, ez) = (sub4(next4(x), x), sub4(next4(y), y), sub4(next4(z), z));
    let (n, len) = normalize_v3([newell4(ey, z), newell4(ez, x), newell4(ex, y)]);
    (if len == 0.0 { [0.0, 0.0, 1.0] } else { n }, [ex, ey, ez])
}

/// A quad's normal by itself.
#[inline(always)]
pub(crate) fn quad_normal(p: [Float3; 4]) -> Float3 {
    quad_sides(p).0
}

/// A quad's normal and the angles at its corners, all four sides at once.
#[inline(always)]
fn quad(p: [Float3; 4]) -> (Float3, Lanes) {
    let (n, [ex, ey, ez]) = quad_sides(p);

    let len_sq = add4(add4(mul4(ex, ex), mul4(ey, ey)), mul4(ez, ez));
    let len = [len_sq[0].sqrt(), len_sq[1].sqrt(), len_sq[2].sqrt(), len_sq[3].sqrt()];
    let unit = |e: Lanes| -> Lanes {
        let one = |e: f32, len: f32, sq: f32| if sq > NORMALIZE_LIMIT { e / len } else { 0.0 };
        [
            one(e[0], len[0], len_sq[0]),
            one(e[1], len[1], len_sq[1]),
            one(e[2], len[2], len_sq[2]),
            one(e[3], len[3], len_sq[3]),
        ]
    };
    let (dx, dy, dz) = (unit(ex), unit(ey), unit(ez));
    // At a corner: the side before it, the other way around, against the side after it.
    let dot = add4(add4(mul4(prev4(dx), dx), mul4(prev4(dy), dy)), mul4(prev4(dz), dz));
    (n, [safe_acos_approx(-dot[0]), safe_acos_approx(-dot[1]), safe_acos_approx(-dot[2]), safe_acos_approx(-dot[3])])
}

/// The squared length under which `math::normalize` makes a vector zero.
const NORMALIZE_LIMIT: f32 = 1.0e-35;

/// Any other face: its normal, its triangles into `tris`, its parts of the vertex normals.
fn polygon(
    cv: &[i32],
    start: u32,
    at: impl Fn(i32) -> Float3,
    tris: &mut [[u32; 3]],
    sink: &mut impl Sink,
    scratch: &mut Scratch,
) -> Float3 {
    let Scratch { positions: p, verts, tris: filled } = scratch;
    p.clear();
    p.extend(cv.iter().map(|&v| at(v)));
    let last = p.last().copied().unwrap_or([0.0; 3]);
    let normal = normal_poly_newell(p.iter().copied(), last);
    match tris {
        [] => {}
        [t] => *t = [start, start + 1, start + 2],
        // A quad with a corner twice on one vertex.
        [a, b] => {
            let flip = matches!(**p, [p0, p1, p2, p3] if is_quad_flip_first_third(p0, p1, p2, p3));
            (*a, *b) = quad_tris(start, flip);
        }
        _ => {
            let flat = project_to_plane(p, normal);
            filled.clear();
            polyfill_2d(&flat, filled);
            for (t, f) in tris.iter_mut().zip(filled.iter()) {
                *t = f.map(|i| start + i);
            }
        }
    }
    verts.clear();
    verts.extend_from_slice(cv);
    verts.sort_unstable();
    let twice = verts.windows(2).any(|w| matches!(w, [a, b] if a == b));
    let dir = |from: usize, to: usize| {
        let get = |i: usize| p.get(i).copied().unwrap_or([0.0; 3]);
        normalize(sub_v3(get(to), get(from)))
    };
    let n = cv.len();
    let mut before = dir(n.saturating_sub(1), 0);
    for (i, &v) in cv.iter().enumerate() {
        let after = dir(i, if i + 1 == n { 0 } else { i + 1 });
        let mut angle = safe_acos_approx(-dot_v3(before, after));
        before = after;
        if twice {
            // `face_find_adjacent_verts` takes the first corner on the vertex.
            let c = cv.iter().position(|&x| x == v).unwrap_or(i);
            let (prev, next) = (if c == 0 { n - 1 } else { c - 1 }, if c + 1 == n { 0 } else { c + 1 });
            angle = safe_acos_approx(dot_v3(dir(c, prev), dir(c, next)));
        }
        sink.add(v, mul_v3_fl(normal, angle));
    }
    normal
}

/// The sums scaled to unit length; a vertex in no face points away from the origin.
fn finish_vert_normals(mesh: &Mesh<'_>, normals: &mut [Float3]) {
    let finish = |part: &mut [Float3]| {
        let mut zero = false;
        for n in part {
            zero |= *n == [0.0; 3];
            *n = normalize(*n);
        }
        zero
    };
    let any_zero = if normals.len() <= 4 * CHUNK {
        finish(normals)
    } else {
        // `reduce` looks at every piece, `any` would stop early.
        normals.par_chunks_mut(4 * CHUNK).map(finish).reduce(|| false, |a, b| a | b)
    };
    if !any_zero {
        return;
    }
    // A sum can also be zero because faces back to back cancel out: those stay zero.
    let mut used = vec![false; normals.len()];
    for &v in mesh.corner_verts.iter() {
        if let Some(u) = used.get_mut(v.cast_unsigned() as usize) {
            *u = true;
        }
    }
    for ((n, &p), _) in normals.iter_mut().zip(mesh.positions.iter()).zip(&used).filter(|(_, used)| !**used) {
        *n = normalize(p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::mesh_of;
    use crate::{mesh_normals, mesh_tessellate};

    /// A bumpy grid of `n` by `n` quads, every third cut in two and every seventh joined with the
    /// next to a hexagon, its faces listed backwards, with two vertices in no face.
    fn grid(n: i32) -> Mesh<'static> {
        let at = |x: i32, y: i32| y * (n + 1) + x;
        let mut positions: Vec<Float3> = (0..=n)
            .flat_map(|y| (0..=n).map(move |x| (x as f32, y as f32)))
            .map(|(x, y)| [x * 0.37, y * 0.21, (x * 0.9).sin() * (y * 0.7).cos()])
            .collect();
        positions.push([3.0, -4.0, 12.0]);
        positions.push([0.0; 3]);
        let mut faces: Vec<Vec<i32>> = Vec::new();
        let mut i = n * n - 1;
        while i >= 0 {
            let (x, y) = (i % n, i / n);
            let q = [at(x, y), at(x + 1, y), at(x + 1, y + 1), at(x, y + 1)];
            if i % 7 == 0 && x > 0 {
                faces.push(vec![at(x - 1, y), q[0], q[1], q[2], q[3], at(x - 1, y + 1)]);
                i -= 1;
            } else if i % 3 == 0 {
                faces.push(vec![q[0], q[1], q[2]]);
                faces.push(vec![q[0], q[2], q[3]]);
            } else {
                faces.push(q.to_vec());
            }
            i -= 1;
        }
        mesh_of(positions, &faces)
    }

    fn bits(v: &[Float3]) -> Vec<[u32; 3]> {
        v.iter().map(|n| n.map(f32::to_bits)).collect()
    }

    /// The one pass gives the bits of the original's three, in any number of blocks.
    #[test]
    fn one_pass_is_the_same_as_three() {
        for n in [1, 3, 150] {
            let mesh = grid(n);
            let faces = mesh_normals::face_normals(&mesh);
            let verts = mesh_normals::vert_normals_gathered(&mesh, &faces);
            let tris = mesh_tessellate::corner_tris(&mesh, &faces);
            for blocks in [1, 2, 3, 7] {
                let Some(g) = geometry_in_blocks(&mesh, true, blocks) else {
                    assert!(n < 100 && blocks > 1, "{n} {blocks}");
                    continue;
                };
                assert_eq!(bits(&g.face_normals), bits(&faces), "{n} {blocks}");
                assert_eq!(bits(&g.vert_normals), bits(&verts), "{n} {blocks}");
                assert_eq!(g.corner_tris, tris, "{n} {blocks}");
            }
            let g = mesh_geometry(&mesh, false);
            assert!(g.corner_tris.is_empty());
            assert_eq!(bits(&g.vert_normals), bits(&verts));
            assert!((g.vert_normals[mesh.verts_num() - 2][2] - 12.0 / 13.0).abs() < 1e-6);
            assert_eq!(g.vert_normals[mesh.verts_num() - 1], [0.0; 3]);
        }
    }

    /// Faces back to back, a face that uses a vertex twice, and sides of no length.
    #[test]
    fn odd_faces() {
        let p = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.1], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]];
        for faces in [
            vec![vec![0, 1, 2, 3], vec![3, 2, 1, 0]],
            vec![vec![0, 1, 2, 1], vec![0, 1, 2, 3, 1]],
            vec![vec![0, 1, 4, 2], vec![0, 1, 4], vec![0, 1, 4, 2, 3]],
            vec![vec![0, 0, 0, 0]],
        ] {
            let mesh = mesh_of(p.clone(), &faces);
            let normals = mesh_normals::face_normals(&mesh);
            let g = mesh_geometry(&mesh, true);
            assert_eq!(bits(&g.face_normals), bits(&normals), "{faces:?}");
            assert_eq!(bits(&g.vert_normals), bits(&mesh_normals::vert_normals_gathered(&mesh, &normals)), "{faces:?}");
            assert_eq!(g.corner_tris, mesh_tessellate::corner_tris(&mesh, &normals), "{faces:?}");
        }
    }

    /// Broken input is answered, not crashed on.
    #[test]
    fn broken_meshes() {
        let p = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]];
        for faces in [vec![vec![0, 1]], vec![vec![0, 1, -7]], vec![vec![0, 1, 900]], vec![vec![], vec![0, 1, 2]]] {
            let g = mesh_geometry(&mesh_of(p.clone(), &faces), true);
            assert_eq!((g.face_normals.len(), g.vert_normals.len()), (faces.len(), 3));
        }
        let mut mesh = mesh_of(p, &[vec![0, 1, 2], vec![2, 1, 0]]);
        for offsets in [vec![0, 5, 3], vec![-3, 0, 3], vec![0, 3, 900], vec![4, 1, -2]] {
            mesh.face_offsets = offsets.into();
            assert_eq!(mesh_geometry(&mesh, true).vert_normals.len(), 3);
        }
    }
}
