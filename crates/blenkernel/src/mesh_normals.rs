// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/mesh_normals.cc (v5.3.1): face normals by
// Newell's method and vertex normals as the corner-angle weighted sum of face normals, gathered
// per vertex so the summation order (and so the result) is the same as the original's; the
// normal domain (`Mesh::normals_domain`) and corner normals with sharp edges, flat faces and
// custom normals (`normals_calc_corners`, `corner_fan_space_define`,
// `corner_space_custom_data_to_normal`).

use crate::Mesh;
use crate::mesh_geometry::quad_normal;
use crate::mesh_tessellate::split_by_face_blocks;
use crate::threading::{parallel_blocks, parallel_for, parallel_map};
use blenlib::math_geom::{normal_poly_newell, safe_acos_approx};
use blenlib::math_vector_types::normalize;
use blenlib::{Float3, add_v3, cross_v3, dot_v3, mul_v3_fl, sub_v3};
use std::sync::atomic::{AtomicU32, Ordering};

/// Faces per parallel task, as the original's grain size.
const GRAIN: usize = 1024;

/// `normals_calc_faces`.
#[must_use]
pub fn face_normals(mesh: &Mesh<'_>) -> Vec<[f32; 3]> {
    let (positions, corner_verts) = (&mesh.positions[..], &mesh.corner_verts[..]);
    let at = |v: i32| positions.get(v.cast_unsigned() as usize).copied().unwrap_or([0.0; 3]);
    let mut normals = vec![[0.0; 3]; mesh.faces_num()];
    parallel_blocks(normals.chunks_mut(GRAIN).enumerate().collect(), |(block, normals)| {
        let first = block * GRAIN;
        let ends = mesh.face_offsets.get(first..).unwrap_or(&[]).windows(2);
        for (i, (normal, ends)) in normals.iter_mut().zip(ends).enumerate() {
            let corners = match *ends {
                [start, end] => corner_verts.get(start.cast_unsigned() as usize..end.cast_unsigned() as usize),
                _ => None,
            };
            // A broken face has what corners there are.
            let cv = corners.unwrap_or_else(|| corner_verts.get(mesh.face(first + i)).unwrap_or(&[]));
            *normal = if let &[a, b, c, d] = cv {
                quad_normal([at(a), at(b), at(c), at(d)])
            } else {
                let last = cv.last().map_or([0.0; 3], |&v| at(v));
                normal_poly_newell(cv.iter().map(|&v| at(v)), last)
            };
        }
    });
    normals
}

/// For each corner, its face (filled in parallel, a block of faces per task).
#[must_use]
pub fn corner_to_face(mesh: &Mesh<'_>) -> Vec<u32> {
    let mut out = vec![0u32; mesh.corners_num()];
    let start = |f: usize| if f >= mesh.faces_num() { mesh.corners_num() } else { mesh.face(f).start };
    parallel_blocks(split_by_face_blocks(&mut out, mesh.faces_num(), start), |(faces, dst)| {
        let base = start(faces.start);
        for f in faces {
            let r = mesh.face(f);
            if let (Some(a), Some(b)) = (r.start.checked_sub(base), r.end.checked_sub(base))
                && let Some(s) = dst.get_mut(a..b)
            {
                s.fill(f as u32);
            }
        }
    });
    out
}

/// `build_vert_to_face_map`: the faces around each vertex, as offsets and items. Filled in
/// parallel with atomics, so the order inside a vertex's group is arbitrary; [`vert_normals`]
/// sorts each group.
fn vert_to_face_map(mesh: &Mesh<'_>) -> (Vec<u32>, Vec<AtomicU32>) {
    let n = mesh.verts_num();
    let index = |v: &i32| usize::try_from(*v).ok();
    // First each vertex's number of corners, then where its next face goes.
    let cursor: Vec<AtomicU32> = parallel_map(n, GRAIN, |_| AtomicU32::new(0));
    parallel_for(mesh.corners_num(), 4 * GRAIN, |c| {
        if let Some(count) = mesh.corner_verts.get(c).and_then(index).and_then(|v| cursor.get(v)) {
            count.fetch_add(1, Ordering::Relaxed);
        }
    });
    let mut offsets = Vec::with_capacity(n + 1);
    let mut at = 0u32;
    for c in &cursor {
        offsets.push(at);
        at += c.swap(at, Ordering::Relaxed);
    }
    offsets.push(at);
    let items: Vec<AtomicU32> = parallel_map(at as usize, 4 * GRAIN, |_| AtomicU32::new(0));
    parallel_for(mesh.faces_num(), GRAIN, |f| {
        for v in mesh.corner_verts.get(mesh.face(f)).unwrap_or(&[]) {
            if let Some(cur) = index(v).and_then(|v| cursor.get(v))
                && let Some(item) = items.get(cur.fetch_add(1, Ordering::Relaxed) as usize)
            {
                item.store(f as u32, Ordering::Relaxed);
            }
        }
    });
    (offsets, items)
}

/// `normals_calc_verts`: each vertex's normal is the sum of its faces' normals weighted by the
/// face's angle at the vertex; a vertex with no faces points away from the origin.
#[must_use]
pub fn vert_normals(mesh: &Mesh<'_>) -> Vec<[f32; 3]> {
    crate::mesh_geometry::mesh_geometry(mesh, false).vert_normals
}

/// [`vert_normals`] the original's way, vertex by vertex through a list of each one's faces. Good
/// for meshes whose faces are in no order; [`crate::mesh_geometry`] turns to it for them.
#[must_use]
pub fn vert_normals_gathered(mesh: &Mesh<'_>, face_normals: &[[f32; 3]]) -> Vec<[f32; 3]> {
    gather_to_verts(mesh, |face, _| face_normals.get(face).copied().unwrap_or([0.0, 0.0, 1.0]))
}

/// The loop of `normals_calc_verts`, over the normal each of a vertex's faces (or that face's corner
/// on the vertex) gives.
fn gather_to_verts(mesh: &Mesh<'_>, normal_of: impl Fn(usize, usize) -> Float3 + Sync + Send) -> Vec<[f32; 3]> {
    let (offsets, items) = vert_to_face_map(mesh);
    parallel_map(mesh.verts_num(), GRAIN, |v| {
        let pos = mesh.positions.get(v).copied().unwrap_or([0.0; 3]);
        let a = offsets.get(v).copied().unwrap_or(0) as usize;
        let b = offsets.get(v + 1).copied().unwrap_or(0) as usize;
        let faces = items.get(a..b).unwrap_or(&[]);
        if faces.is_empty() {
            return normalize(pos);
        }
        // Sum in face order, as the original's sorted map gives.
        let mut small = [0u32; 16];
        let mut big = Vec::new();
        let sorted: &mut [u32] = if let Some(buf) = small.get_mut(..faces.len()) {
            buf
        } else {
            big.resize(faces.len(), 0);
            &mut big
        };
        for (s, f) in sorted.iter_mut().zip(faces) {
            *s = f.load(Ordering::Relaxed);
        }
        sorted.sort_unstable();
        let mut sum = [0.0f32; 3];
        for &f in &*sorted {
            // `face_find_adjacent_verts`: the neighbours of the vertex's first corner in the face.
            let face = mesh.face(f as usize);
            let cv = mesh.corner_verts.get(face.clone()).unwrap_or(&[]);
            let Some(c) = cv.iter().position(|&x| usize::try_from(x) == Ok(v)) else { continue };
            let prev = if c == 0 { cv.last() } else { cv.get(c - 1) };
            let next = cv.get(c + 1).or_else(|| cv.first());
            let at = |x: Option<&i32>| x.map_or(pos, |&x| mesh.position(x));
            let dir_prev = normalize(sub_v3(at(prev), pos));
            let dir_next = normalize(sub_v3(at(next), pos));
            let factor = safe_acos_approx(dot_v3(dir_prev, dir_next));
            sum = add_v3(sum, mul_v3_fl(normal_of(f as usize, face.start + c), factor));
        }
        normalize(sum)
    })
}

/// `mix_normals_corner_to_vert`: vertex normals from given corner normals, weighted as
/// [`vert_normals`].
#[must_use]
pub fn mix_normals_corner_to_vert(mesh: &Mesh<'_>, corner_normals: &[[f32; 3]]) -> Vec<[f32; 3]> {
    gather_to_verts(mesh, |_, corner| corner_normals.get(corner).copied().unwrap_or([0.0; 3]))
}

/// `mix_normals_corner_to_face`.
fn mix_normals_corner_to_face(mesh: &Mesh<'_>, corner_normals: &[[f32; 3]]) -> Vec<[f32; 3]> {
    parallel_map(mesh.faces_num(), GRAIN, |f| {
        let corners = corner_normals.get(mesh.face(f)).unwrap_or(&[]);
        normalize(corners.iter().fold([0.0; 3], |sum, &n| add_v3(sum, n)))
    })
}

impl Mesh<'_> {
    /// `Mesh::face_normals`: from the custom normals when there are some, else
    /// [`face_normals`] (`Mesh::face_normals_true`).
    #[must_use]
    pub fn face_normals(&self) -> Vec<[f32; 3]> {
        if self.custom_normals.is_none() {
            return face_normals(self);
        }
        mix_normals_corner_to_face(self, &self.corner_normals())
    }

    /// `Mesh::vert_normals`: from the custom normals when there are some, else
    /// [`vert_normals`] (`Mesh::vert_normals_true`).
    #[must_use]
    pub fn vert_normals(&self) -> Vec<[f32; 3]> {
        if self.custom_normals.is_none() {
            return vert_normals(self);
        }
        mix_normals_corner_to_vert(self, &self.corner_normals())
    }

    /// `Mesh::corner_normals`: each corner's normal, of its vertex, its face or its own, by the
    /// mesh's normal domain.
    #[must_use]
    pub fn corner_normals(&self) -> Vec<[f32; 3]> {
        match normals_domain(self) {
            NormalsDomain::Point => {
                let verts = self.vert_normals();
                let of = |c: usize| {
                    let v = self.corner_verts.get(c).and_then(|&v| usize::try_from(v).ok());
                    v.and_then(|v| verts.get(v)).copied().unwrap_or([0.0; 3])
                };
                parallel_map(self.corners_num(), 4 * GRAIN, of)
            }
            NormalsDomain::Face => {
                let (faces, of_corner) = (self.face_normals(), corner_to_face(self));
                let of = |c: usize| of_corner.get(c).and_then(|&f| faces.get(f as usize)).copied().unwrap_or([0.0; 3]);
                parallel_map(self.corners_num(), 4 * GRAIN, of)
            }
            NormalsDomain::Corner => corner_normals(self, &face_normals(self)),
        }
    }
}

/// `MeshNormalDomain`: where a mesh's normals vary (and so which normals the viewport draws).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NormalsDomain {
    /// One normal per vertex (everything smooth).
    Point,
    /// One normal per face (everything flat).
    Face,
    /// Per face corner: smooth fans split at sharp edges and flat faces, or custom normals.
    Corner,
}

/// `array_utils::BooleanMix`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BooleanMix {
    None,
    AllTrue,
    AllFalse,
    Mixed,
}

/// `booleans_mix_calc` over `n` values, `None` standing for `n` false values (an attribute
/// looked up with a default).
fn booleans_mix(values: Option<&[bool]>, n: usize) -> BooleanMix {
    if n == 0 {
        return BooleanMix::None;
    }
    let Some(v) = values else { return BooleanMix::AllFalse };
    let any_true = v.iter().any(|&b| b);
    let any_false = v.iter().any(|&b| !b) || v.len() < n;
    match (any_true, any_false) {
        (true, true) => BooleanMix::Mixed,
        (true, false) => BooleanMix::AllTrue,
        _ => BooleanMix::AllFalse,
    }
}

/// `Mesh::normals_domain`.
#[must_use]
pub fn normals_domain(mesh: &Mesh<'_>) -> NormalsDomain {
    if mesh.faces_num() == 0 {
        return NormalsDomain::Point;
    }
    if mesh.custom_normals.is_some() {
        return NormalsDomain::Corner;
    }
    let face_mix = booleans_mix(mesh.sharp_faces.as_deref(), mesh.faces_num());
    if face_mix == BooleanMix::AllTrue {
        return NormalsDomain::Face;
    }
    let edge_mix = booleans_mix(mesh.sharp_edges.as_deref(), mesh.edges.len());
    if edge_mix == BooleanMix::AllTrue {
        return NormalsDomain::Face;
    }
    if edge_mix == BooleanMix::AllFalse && face_mix == BooleanMix::AllFalse {
        return NormalsDomain::Point;
    }
    NormalsDomain::Corner
}

/// `VertCornerInfo`: one face corner around a vertex.
#[derive(Clone, Copy, Default)]
struct VertCornerInfo {
    face: usize,
    corner: usize,
    corner_prev: usize,
    corner_next: usize,
    vert_prev: i32,
    vert_next: i32,
    local_edge_prev: usize,
    local_edge_next: usize,
}

/// `VertEdgeInfo`: how an edge around a vertex joins its corners.
#[derive(Clone, Copy, PartialEq, Eq)]
enum VertEdgeInfo {
    Uninitialized,
    /// One corner so far, and whether its face winds towards the vertex along the edge.
    OneCorner {
        local_corner: usize,
        winding_towards_vert: bool,
    },
    /// Manifold: two corners.
    TwoCorners(usize, usize),
    /// Breaks the fan: marked sharp, used by a flat face, opposite windings, or non-manifold.
    Sharp,
}

/// `add_corner_to_edge`.
fn add_corner_to_edge(
    corner_edges: &[i32],
    sharp_edges: Option<&[bool]>,
    local_corner: usize,
    corner: usize,
    other_corner: usize,
    winding_towards_vert: bool,
    info: &mut VertEdgeInfo,
) {
    *info = match *info {
        VertEdgeInfo::Uninitialized => {
            // The first time the edge is met: stop at it when it is marked sharp. The edge is the
            // one of `other_corner` when winding towards the vertex, else this corner's.
            let edge_corner = if winding_towards_vert { other_corner } else { corner };
            let sharp = sharp_edges.is_some_and(|s| {
                corner_edges
                    .get(edge_corner)
                    .and_then(|&e| usize::try_from(e).ok())
                    .and_then(|e| s.get(e))
                    .copied()
                    .unwrap_or(false)
            });
            if sharp { VertEdgeInfo::Sharp } else { VertEdgeInfo::OneCorner { local_corner, winding_towards_vert } }
        }
        // Faces winding opposite ways don't share smooth normals.
        VertEdgeInfo::OneCorner { local_corner: first, winding_towards_vert: w } => {
            if w == winding_towards_vert {
                VertEdgeInfo::Sharp
            } else {
                VertEdgeInfo::TwoCorners(first, local_corner)
            }
        }
        // Already sharp, or a third corner.
        _ => VertEdgeInfo::Sharp,
    };
}

/// `traverse_fan_local_corners`: the corners of the smooth fan holding `start`, in order.
fn traverse_fan(infos: &[VertCornerInfo], edges: &[VertEdgeInfo], start: usize, fan: &mut Vec<usize>) {
    let edge = |e: usize| edges.get(e).copied().unwrap_or(VertEdgeInfo::Sharp);
    let info = |c: usize| infos.get(c).copied().unwrap_or_default();
    fan.push(start);
    let mut current = start;
    let mut local_edge = info(current).local_edge_next;
    let mut cyclic = false;
    while let VertEdgeInfo::TwoCorners(a, b) = edge(local_edge) {
        current = if a == current { b } else { a };
        if current == start {
            cyclic = true;
            break;
        }
        if fan.len() > infos.len() {
            break;
        }
        fan.push(current);
        local_edge = info(current).local_edge_next;
    }
    fan.reverse();
    if cyclic {
        // Rotated so the smallest face corner comes first, as the previous implementation.
        let mut first = 0;
        for (i, &c) in fan.iter().enumerate() {
            if info(c).corner < fan.get(first).map_or(usize::MAX, |&f| info(f).corner) {
                first = i;
            }
        }
        fan.rotate_left(first);
        return;
    }
    let mut current = start;
    let mut local_edge = info(current).local_edge_prev;
    while let VertEdgeInfo::TwoCorners(a, b) = edge(local_edge) {
        current = if current == a { b } else { a };
        if fan.len() > infos.len() {
            break;
        }
        fan.push(current);
        local_edge = info(current).local_edge_prev;
    }
}

/// `CornerNormalSpace`.
#[derive(Clone, Copy, Default)]
struct CornerNormalSpace {
    vec_lnor: Float3,
    vec_ref: Float3,
    vec_ortho: Float3,
    ref_alpha: f32,
    ref_beta: f32,
}

/// `LNOR_SPACE_TRIGO_THRESHOLD`.
const LNOR_SPACE_TRIGO_THRESHOLD: f32 = 1.0 - 1e-4;

/// `corner_fan_space_define`.
fn corner_fan_space_define(
    lnor: Float3,
    vec_ref: Float3,
    vec_other: Float3,
    edge_vectors: &[Float3],
) -> CornerNormalSpace {
    let mut space = CornerNormalSpace::default();
    let pi2 = std::f32::consts::PI * 2.0;
    let dtp_ref = dot_v3(vec_ref, lnor);
    let dtp_other = dot_v3(vec_other, lnor);
    if dtp_ref.abs() >= LNOR_SPACE_TRIGO_THRESHOLD || dtp_other.abs() >= LNOR_SPACE_TRIGO_THRESHOLD {
        // Too aligned with the normal to make a space: tagged invalid.
        return space;
    }
    space.vec_lnor = lnor;
    space.ref_alpha = if edge_vectors.is_empty() {
        (safe_acos_approx(dot_v3(vec_ref, lnor)) + safe_acos_approx(dot_v3(vec_other, lnor))) / 2.0
    } else {
        let mut alpha = 0.0f32;
        for &v in edge_vectors {
            alpha += safe_acos_approx(dot_v3(v, lnor));
        }
        alpha / edge_vectors.len() as f32
    };
    space.vec_ref = normalize(sub_v3(vec_ref, mul_v3_fl(lnor, dtp_ref)));
    space.vec_ortho = normalize(cross_v3(lnor, space.vec_ref));
    let vec_other_proj = normalize(sub_v3(vec_other, mul_v3_fl(lnor, dtp_other)));
    let dtp = dot_v3(space.vec_ref, vec_other_proj);
    space.ref_beta = if dtp < LNOR_SPACE_TRIGO_THRESHOLD {
        let beta = safe_acos_approx(dtp);
        if dot_v3(space.vec_ortho, vec_other_proj) < 0.0 { pi2 - beta } else { beta }
    } else {
        pi2
    };
    space
}

/// `corner_space_custom_data_to_normal`.
fn custom_data_to_normal(space: &CornerNormalSpace, data: [i16; 2]) -> Float3 {
    if data[0] == 0 || space.ref_alpha == 0.0 || space.ref_beta == 0.0 {
        return space.vec_lnor;
    }
    let pi2 = (std::f64::consts::PI * 2.0) as f32;
    let unit = |v: i16| f32::from(v) / f32::from(i16::MAX);
    let alphafac = unit(data[0]);
    let alpha = (if alphafac > 0.0 { space.ref_alpha } else { pi2 - space.ref_alpha }) * alphafac;
    let betafac = unit(data[1]);
    let mut n = mul_v3_fl(space.vec_lnor, alpha.cos());
    if betafac == 0.0 {
        n = add_v3(n, mul_v3_fl(space.vec_ref, alpha.sin()));
    } else {
        let sinalpha = alpha.sin();
        let beta = (if betafac > 0.0 { space.ref_beta } else { pi2 - space.ref_beta }) * betafac;
        n = add_v3(n, mul_v3_fl(space.vec_ref, sinalpha * beta.cos()));
        n = add_v3(n, mul_v3_fl(space.vec_ortho, sinalpha * beta.sin()));
    }
    n
}

/// `normals_calc_corners`: every face corner's normal. Around each vertex the corners are split
/// into smooth fans at sharp edges, flat faces, changes of winding and non-manifold edges; each
/// fan gets its faces' normals weighted by the corner angles, or the custom normal stored for it
/// (decoded in the fan's own space).
#[must_use]
pub fn corner_normals(mesh: &Mesh<'_>, face_normals: &[[f32; 3]]) -> Vec<[f32; 3]> {
    /// Vertices per task, as the original's grain size.
    const VERTS: usize = 256;
    if mesh.corners_num() == 0 {
        return Vec::new();
    }
    let (offsets, items) = vert_to_face_map(mesh);
    // The corners of a vertex are anywhere in the array, so any thread may write anywhere.
    let out: Vec<[AtomicU32; 3]> = parallel_map(mesh.corners_num(), 16 * GRAIN, |_| [const { AtomicU32::new(0) }; 3]);
    parallel_for(mesh.verts_num().div_ceil(VERTS), 1, |block| {
        let mut fans = Fans::default();
        for vert in block * VERTS..((block + 1) * VERTS).min(mesh.verts_num()) {
            let a = offsets.get(vert).copied().unwrap_or(0) as usize;
            let b = offsets.get(vert + 1).copied().unwrap_or(0) as usize;
            fans.faces.clear();
            fans.faces.extend(items.get(a..b).unwrap_or(&[]).iter().map(|f| f.load(Ordering::Relaxed)));
            if fans.faces.is_empty() {
                continue;
            }
            // The original's map lists a vertex's faces in order.
            fans.faces.sort_unstable();
            fans.calc_vert(mesh, vert, face_normals, |corner, n| {
                if let Some(o) = out.get(corner) {
                    for (o, n) in o.iter().zip(n) {
                        o.store(n.to_bits(), Ordering::Relaxed);
                    }
                }
            });
        }
    });
    parallel_map(out.len(), 16 * GRAIN, |i| {
        out.get(i).map_or([0.0; 3], |[x, y, z]| [x, y, z].map(|c| f32::from_bits(c.load(Ordering::Relaxed))))
    })
}

/// The smooth fans around one vertex, in lists that are kept for the next one.
#[derive(Default)]
struct Fans {
    /// The faces on the vertex, ascending.
    faces: Vec<u32>,
    infos: Vec<VertCornerInfo>,
    local_edge_by_vert: Vec<i32>,
    edge_infos: Vec<VertEdgeInfo>,
    edge_dirs: Vec<Float3>,
    visited: Vec<bool>,
    fan: Vec<usize>,
    fan_edge_dirs: Vec<Float3>,
}

impl Fans {
    /// The body of the original's loop over the vertices: calls `emit` with each corner's normal.
    fn calc_vert(
        &mut self,
        mesh: &Mesh<'_>,
        vert: usize,
        face_normals: &[[f32; 3]],
        mut emit: impl FnMut(usize, Float3),
    ) {
        let Self { faces, infos, local_edge_by_vert, edge_infos, edge_dirs, visited, fan, fan_edge_dirs } = self;
        let vert_i = vert as i32;
        let vert_position = mesh.position(vert_i);
        let corner_vert = |c: usize| mesh.corner_verts.get(c).copied().unwrap_or(-1);
        // `collect_corner_info`: the first corner of each face on the vertex.
        infos.clear();
        infos.extend(faces.iter().filter_map(|&f| {
            let face = f as usize;
            let range = mesh.face(face);
            let corner = range.clone().find(|&k| corner_vert(k) == vert_i)?;
            let corner_prev = if corner == range.start { range.end - 1 } else { corner - 1 };
            let corner_next = if corner + 1 >= range.end { range.start } else { corner + 1 };
            Some(VertCornerInfo {
                face,
                corner,
                corner_prev,
                corner_next,
                vert_prev: corner_vert(corner_prev),
                vert_next: corner_vert(corner_next),
                local_edge_prev: 0,
                local_edge_next: 0,
            })
        }));
        // `calc_local_edge_indices`: the other vertex of each edge, in order of first use.
        local_edge_by_vert.clear();
        let mut index_of_or_add = |v: i32| {
            local_edge_by_vert.iter().position(|&x| x == v).unwrap_or_else(|| {
                local_edge_by_vert.push(v);
                local_edge_by_vert.len() - 1
            })
        };
        for info in infos.iter_mut() {
            info.local_edge_prev = index_of_or_add(info.vert_prev);
            info.local_edge_next = index_of_or_add(info.vert_next);
        }
        // `calc_connecting_edge_info`.
        let sharp_edges = mesh.sharp_edges.as_deref();
        edge_infos.clear();
        edge_infos.resize(local_edge_by_vert.len(), VertEdgeInfo::Uninitialized);
        for (local_corner, info) in infos.iter().enumerate() {
            if mesh.is_sharp(info.face) {
                // Flat faces make their edges sharp.
                for e in [info.local_edge_prev, info.local_edge_next] {
                    if let Some(x) = edge_infos.get_mut(e) {
                        *x = VertEdgeInfo::Sharp;
                    }
                }
                continue;
            }
            for (e, other, towards) in
                [(info.local_edge_prev, info.corner_prev, true), (info.local_edge_next, info.corner_next, false)]
            {
                if let Some(x) = edge_infos.get_mut(e) {
                    add_corner_to_edge(&mesh.corner_edges, sharp_edges, local_corner, info.corner, other, towards, x);
                }
            }
        }
        // `calc_edge_directions`.
        edge_dirs.clear();
        edge_dirs.extend(local_edge_by_vert.iter().map(|&v| normalize(sub_v3(mesh.position(v), vert_position))));
        let dir = |e: usize| edge_dirs.get(e).copied().unwrap_or([0.0; 3]);
        let face_normal = |f: usize| face_normals.get(f).copied().unwrap_or([0.0, 0.0, 1.0]);
        let info = |c: usize| infos.get(c).copied().unwrap_or_default();

        visited.clear();
        visited.resize(infos.len(), false);
        let mut visited_count = 0;
        let mut start = 0;
        while visited_count < infos.len() {
            fan.clear();
            traverse_fan(infos, edge_infos, start, fan);
            // `accumulate_fan_normal`.
            let mut fan_normal = if let [only] = fan.as_slice() {
                face_normal(info(*only).face)
            } else {
                let mut sum = [0.0f32; 3];
                for &lc in fan.iter() {
                    let i = info(lc);
                    let factor = safe_acos_approx(dot_v3(dir(i.local_edge_prev), dir(i.local_edge_next)));
                    sum = add_v3(sum, mul_v3_fl(face_normal(i.face), factor));
                }
                normalize(sum)
            };
            // `handle_fan_result_and_custom_normals`.
            if let Some(custom) = mesh.custom_normals.as_deref()
                && let (Some(&first), Some(&last)) = (fan.first(), fan.last())
            {
                let edge_first = info(first).local_edge_next;
                let edge_last = info(last).local_edge_prev;
                fan_edge_dirs.clear();
                if fan.len() > 1 {
                    fan_edge_dirs.extend(fan.iter().map(|&lc| dir(info(lc).local_edge_next)));
                    if edge_last != edge_first {
                        fan_edge_dirs.push(dir(edge_last));
                    }
                }
                let space = corner_fan_space_define(fan_normal, dir(edge_first), dir(edge_last), fan_edge_dirs);
                let mut sum = [0i32; 2];
                for &lc in fan.iter() {
                    let d = custom.get(info(lc).corner).copied().unwrap_or([0, 0]);
                    sum[0] += i32::from(d[0]);
                    sum[1] += i32::from(d[1]);
                }
                let n = fan.len() as i32;
                fan_normal = custom_data_to_normal(&space, [(sum[0] / n) as i16, (sum[1] / n) as i16]);
            }
            for &lc in fan.iter() {
                emit(info(lc).corner, fan_normal);
                if let Some(v) = visited.get_mut(lc) {
                    *v = true;
                }
            }
            visited_count += fan.len();
            // The next fan starts at the first corner not visited yet.
            match visited.iter().skip(start).position(|&v| !v) {
                Some(p) => start += p,
                None => break,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::mesh_of;

    /// A bumpy grid of `n` by `n` quads, its faces listed backwards so that a vertex's faces are
    /// not met in order, with one vertex in no face.
    fn grid(n: i32) -> Mesh<'static> {
        let at = |x: i32, y: i32| y * (n + 1) + x;
        let mut positions: Vec<[f32; 3]> = (0..=n)
            .flat_map(|y| (0..=n).map(move |x| (x as f32, y as f32)))
            .map(|(x, y)| [x * 0.37, y * 0.21, (x * 0.9).sin() * (y * 0.7).cos()])
            .collect();
        positions.push([3.0, -4.0, 12.0]);
        let faces: Vec<Vec<i32>> = (0..n * n)
            .rev()
            .map(|i| {
                let (x, y) = (i % n, i / n);
                vec![at(x, y), at(x + 1, y), at(x + 1, y + 1), at(x, y + 1)]
            })
            .collect();
        mesh_of(positions, &faces)
    }

    /// The definition, one corner after another on one thread: faces in order, so the sums round
    /// the same way.
    fn plain_vert_normals(mesh: &Mesh<'_>, face_normals: &[[f32; 3]]) -> Vec<[f32; 3]> {
        let mut sums = vec![[0.0f32; 3]; mesh.verts_num()];
        let mut used = vec![false; mesh.verts_num()];
        for (f, normal) in face_normals.iter().enumerate() {
            let cv = &mesh.corner_verts[mesh.face(f)];
            for (i, &v) in cv.iter().enumerate() {
                let side = |x: i32| normalize(sub_v3(mesh.position(x), mesh.position(v)));
                let (prev, next) = (side(cv[(i + cv.len() - 1) % cv.len()]), side(cv[(i + 1) % cv.len()]));
                let sum = &mut sums[v as usize];
                *sum = add_v3(*sum, mul_v3_fl(*normal, safe_acos_approx(dot_v3(prev, next))));
                used[v as usize] = true;
            }
        }
        let of = |v: usize| normalize(if used[v] { sums[v] } else { mesh.positions[v] });
        (0..mesh.verts_num()).map(of).collect()
    }

    #[test]
    fn vertex_normals_are_the_definitions_bits_on_any_number_of_threads() {
        // Below and well above the size that goes to the thread pool.
        for n in [3, 150] {
            let mesh = grid(n);
            let faces = face_normals(&mesh);
            let bits = |v: Vec<[f32; 3]>| v.into_iter().map(|n| n.map(f32::to_bits)).collect::<Vec<_>>();
            let plain = bits(plain_vert_normals(&mesh, &faces));
            assert_eq!(bits(vert_normals(&mesh)), plain, "{n} x {n}");
            assert_eq!(bits(vert_normals_gathered(&mesh, &faces)), plain, "{n} x {n}");
            let lonely = vert_normals(&mesh)[mesh.verts_num() - 1];
            assert!((lonely[2] - 12.0 / 13.0).abs() < 1e-6, "a vertex in no face: {lonely:?}");
        }
    }
}
