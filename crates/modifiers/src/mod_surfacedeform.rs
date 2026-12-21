// SPDX-FileCopyrightText: 2017 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_surfacedeform.cc (v5.3.1).

//! Moves a mesh with the surface of another one, the target, that it was bound to.
//!
//! A bind gives every vertex a few places on the faces of the target around the target's nearest vertex: each a point
//! in the face made of weights of its corners, a distance along its normal, and how much that place counts. The
//! original writes it into the modifier of the original object while it evaluates; here it is a [`SurfaceBound`]
//! that whoever evaluates copies there (`ModifierEvalContext::take_bound`). The bind of a stored modifier is
//! given by its address (`ModifierEvalContext::surface_binds`), and the bind flag that a failed bind takes off the
//! evaluated modifier is kept in [`SurfaceDeformCache`]. Not ported: `blend_write`'s part for library overrides and
//! the panel.

use crate::bvh::TrisTree;
use crate::deform::VertexGroup;
use crate::dna_modifier_types::*;
use crate::mesh_build::at;
use crate::modifier::{Bound, ModifierEvalContext};
use blenkernel::mesh_normals::face_normals;
use blenkernel::mesh_tessellate::corner_tris;
use blenlib::math_base::{interpf, max_ff, min_ff, signf};
use blenlib::math_geom::{
    area_tri_v2, closest_to_line_v2, dist_squared_to_line_segment_v3, interp_weights_poly_v2, interp_weights_tri_v3,
    is_poly_convex_v2, isect_line_plane_v3, isect_point_poly_v2, normal_poly_v3, normal_tri_v3,
};
use blenlib::math_matrix::Float4x4;
use blenlib::math_vector::{
    add_v3, angle_normalized_v2v2, angle_normalized_v3v3, angle_signed_v2v2, cross_v3, dot_v2, dot_v3,
    len_squared_v2v2, len_squared_v3v3, len_v2v2, len_v3, len_v3v3, madd_v2_fl, madd_v3_fl, mid, mid_v3_array, mid3,
    normalize_v2, normalize_v3, rotate_normalized_v3, sub_v2, sub_v3,
};
use bmesh::bmesh_mesh_convert::MeshData;
use dna::{SurfaceDeformModifierData, str_of};
use rayon::prelude::*;
use std::f64::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

type Float2 = [f32; 2];
type Float3 = [f32; 3];

/// `SDefBind`: a place on a face of the target.
#[derive(Clone, Debug, PartialEq)]
pub struct SDefBind {
    /// `MOD_SDEF_MODE_*`: what `vert_weights` are of.
    pub mode: i32,
    /// The face's vertices; the first two or three are those with weights when it isn't all of them.
    pub vert_inds: Vec<u32>,
    pub vert_weights: Vec<f32>,
    pub normal_dist: f32,
    pub influence: f32,
}

/// `SDefVert`: what a vertex is bound to.
#[derive(Clone, Debug, PartialEq)]
pub struct SDefVert {
    pub binds: Vec<SDefBind>,
    pub vertex_idx: u32,
}

/// What an evaluation writes into the original modifier; `None` where it leaves what is there.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SurfaceBound {
    /// `mat`: from the target's space to the object's.
    pub mat: Option<[[f32; 4]; 4]>,
    pub counts: Option<SurfaceBoundCounts>,
    /// `verts`, which are always written: `None` for no bind.
    pub verts: Option<Arc<[SDefVert]>>,
}

/// The counts beside a bind; a mesh or a target with others isn't what was bound.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SurfaceBoundCounts {
    pub mesh_verts_num: u32,
    pub bind_verts_num: u32,
    pub target_verts_num: u32,
    pub target_polys_num: u32,
}

/// What the evaluated modifier keeps until it is copied from the original again.
#[derive(Debug, Default)]
pub struct SurfaceDeformCache {
    /// A bind failed: the bind flag is off.
    pub is_unbound: bool,
    /// The bind as it was read from the original, with its address there.
    pub verts: Option<(dna::Ptr, Arc<[SDefVert]>)>,
}

/// `MOD_SDEF_BIND_RESULT_*`, those that aren't a success (nor out of memory).
#[derive(Clone, Copy, Debug, PartialEq)]
enum BindError {
    Generic,
    NonMany,
    Concave,
    Overlap,
}

impl BindError {
    fn message(self) -> &'static str {
        match self {
            Self::Generic => "Target contains invalid polygons",
            Self::NonMany => "Target has edges with more than two polygons",
            Self::Concave => "Target contains concave polygons",
            Self::Overlap => "Target contains overlapping vertices",
        }
    }
}

/// Infinite weight flags (`MOD_SDEF_INFINITE_WEIGHT_*`).
const INFINITE_WEIGHT_ANGULAR: u32 = 1 << 0;
const INFINITE_WEIGHT_DIST_PROJ: u32 = 1 << 1;
const INFINITE_WEIGHT_DIST: u32 = 1 << 2;

/// `SDefAdjacency`: an edge at a vertex and the next one, by their places in the list of all.
#[derive(Clone, Copy)]
struct Adjacency {
    next: usize,
    index: usize,
}

/// `SDefAdjacencyArray`: the first edge at a vertex, and twice the number of its faces.
#[derive(Clone, Copy)]
struct AdjacencyArray {
    first: usize,
    num: usize,
}

/// The end of a list of [`Adjacency`], and no face.
const END: usize = usize::MAX;

/// `SDefEdgePolys`: the faces of an edge, two at most.
#[derive(Clone, Copy)]
struct EdgePolys {
    polys: [usize; 2],
    num: usize,
}

/// `SDefBindCalcData`.
struct BindCalcData<'a> {
    tree: TrisTree<'a>,
    target: &'a MeshData,
    tri_faces: Vec<usize>,
    vert_edges: Vec<AdjacencyArray>,
    adjacency: Vec<Adjacency>,
    edge_polys: Vec<EdgePolys>,
    /// The target's points in the space of `vertex_cos`.
    target_cos: Vec<Float3>,
    /// The points to bind.
    vertex_cos: &'a [Float3],
    imat: Float4x4,
    falloff: f32,
    group: Option<VertexGroup<'a>>,
    invert_vgroup: bool,
    sparse_bind: bool,
}

/// `SDefBindPoly`: how a point lies to a face of the target.
#[derive(Clone, Debug, Default)]
struct BindPoly {
    coords: Vec<Float3>,
    /// The same turned into the plane of `normal`.
    coords_v2: Vec<Float2>,
    point_v2: Float2,
    weight_angular: f32,
    weight_dist_proj: f32,
    weight_dist: f32,
    weight: f32,
    /// From the centroid to the two edges at the corner: small or long and narrow faces count less.
    scales: [f32; 2],
    /// From the corner to the line between its neighbours: corners that are nearly straight count less.
    scale_mid: f32,
    centroid: Float3,
    centroid_v2: Float2,
    normal: Float3,
    /// The angle between the lines from the centroid to the middles of the two edges at the corner.
    edgemid_angle: f32,
    /// The angles from those lines to the point, towards the corner, and to the corner.
    point_edgemid_angles: [f32; 2],
    corner_edgemid_angles: [f32; 2],
    /// How much the corner with its neighbours counts against the centroid with the dominant edge.
    dominant_angle_weight: f32,
    index: usize,
    loopstart: usize,
    edge_inds: [usize; 2],
    edge_vert_inds: [usize; 2],
    corner_ind: usize,
    /// The second of the two edges is the closer one.
    dominant_edge: bool,
    /// The point lies over the face.
    inside: bool,
}

fn get<T: Copy + Default>(v: &[T], i: usize) -> T {
    v.get(i).copied().unwrap_or_default()
}

/// `[v[i], v[!i]]`.
fn first_of<T>(v: [T; 2], i: bool) -> [T; 2] {
    let [a, b] = v;
    if i { [b, a] } else { [a, b] }
}

/// The edges at each vertex, the list they are in, and the faces of each edge.
type AdjacencyMap = (Vec<AdjacencyArray>, Vec<Adjacency>, Vec<EdgePolys>);

/// `buildAdjacencyMap`.
fn build_adjacency_map(target: &MeshData) -> Result<AdjacencyMap, BindError> {
    let mut edge_polys = vec![EdgePolys { polys: [END; 2], num: 0 }; target.edges.len()];
    for f in 0..target.faces_num() {
        for &edge in target.corner_edges.get(target.face(f)).unwrap_or_default() {
            let Some(edge) = edge_polys.get_mut(at(edge)) else { continue };
            match edge.num {
                0 => edge.polys = [f, END],
                1 => edge.polys[1] = f,
                _ => return Err(BindError::NonMany),
            }
            edge.num += 1;
        }
    }
    // Each vertex has its edges from the last one to the first.
    let mut vert_edges = vec![AdjacencyArray { first: END, num: 0 }; target.positions.len()];
    let mut adjacency = Vec::with_capacity(2 * target.edges.len());
    for (index, (edge, polys)) in target.edges.iter().zip(&edge_polys).enumerate() {
        for v in edge {
            let Some(vert) = vert_edges.get_mut(at(*v)) else { continue };
            adjacency.push(Adjacency { next: vert.first, index });
            vert.first = adjacency.len() - 1;
            vert.num += polys.num;
        }
    }
    Ok((vert_edges, adjacency, edge_polys))
}

/// `nearestVert`: of the face closest to a point the closest edge, and of that the closer vertex.
fn nearest_vert(data: &BindCalcData<'_>, point_co: Float3) -> Option<usize> {
    let tri = data.tree.closest_tri(data.imat.transform_point(point_co))?;
    let face = data.target.face(*data.tri_faces.get(tri)?);
    let ends = |edge: usize| data.target.edges.get(edge).map(|e| e.map(at));
    let mut max_dist = f32::MAX;
    let mut index = 0;
    for &edge in data.target.corner_edges.get(face)? {
        let [a, b] = ends(at(edge))?.map(|v| get(&data.target_cos, v));
        let dist = dist_squared_to_line_segment_v3(point_co, a, b);
        if dist < max_dist {
            max_dist = dist;
            index = at(edge);
        }
    }
    let [a, b] = ends(index)?;
    let dist = |v: usize| len_squared_v3v3(point_co, get(&data.target_cos, v));
    Some(if dist(a) < dist(b) { a } else { b })
}

/// `isPolyValid`.
fn is_poly_valid(coords: &[Float2]) -> Result<(), BindError> {
    if !is_poly_convex_v2(coords) {
        return Err(BindError::Concave);
    }
    let [.., mut prev_prev_co, mut prev_co] = *coords else { return Err(BindError::Concave) };
    let mut prev_vec = normalize_v2(sub_v2(prev_co, prev_prev_co)).0;
    for &co in coords {
        let (curr_vec, curr_len) = normalize_v2(sub_v2(co, prev_co));
        // Vertices next to each other, and those with one between them, at the same place.
        if curr_len < f32::EPSILON || len_squared_v2v2(prev_prev_co, co) < f32::EPSILON * f32::EPSILON {
            return Err(BindError::Overlap);
        }
        // Edges that go straight on.
        let along = 1.0 - dot_v2(prev_vec, curr_vec);
        if along < f32::EPSILON {
            return Err(BindError::Concave);
        }
        prev_prev_co = prev_co;
        prev_co = co;
        prev_vec = curr_vec;
    }
    Ok(())
}

/// `sinf(x * M_PI_2)`, the product in double precision.
fn sin_of_quarters(x: f32) -> f32 {
    ((f64::from(x) * FRAC_PI_2) as f32).sin()
}

/// `computeAngularWeight`.
fn compute_angular_weight(point_angle: f32, edgemid_angle: f32) -> f32 {
    sin_of_quarters(min_ff(point_angle / edgemid_angle, 1.0))
}

/// `dist_to_line_v2`.
fn dist_to_line_v2(p: Float2, l1: Float2, l2: Float2) -> f32 {
    len_squared_v2v2(closest_to_line_v2(p, l1, l2).0, p).sqrt()
}

/// `map_to_plane_axis_angle_v2_v3v3fl`.
fn map_to_plane(co: Float3, axis: Float3, angle: f32) -> Float2 {
    let [x, y, _] = rotate_normalized_v3(co, axis, angle);
    [x, y]
}

/// The first loop of `computeBindWeights`: how the point lies to one of the faces around the target's vertex
/// `nearest`.
fn bind_poly(
    data: &BindCalcData<'_>,
    index: usize,
    nearest: usize,
    point_co: Float3,
    inf_weight_flags: &mut u32,
) -> Result<BindPoly, BindError> {
    let face = data.target.face(index);
    let size = face.len();
    let mut bpoly = BindPoly { index, loopstart: face.start, ..BindPoly::default() };
    let verts = data.target.corner_verts.get(face.clone()).unwrap_or_default();
    let edges = data.target.corner_edges.get(face).unwrap_or_default();
    for (j, (&vert, &edge)) in verts.iter().zip(edges).enumerate() {
        bpoly.coords.push(get(&data.target_cos, at(vert)));
        if at(vert) == nearest {
            let before = if j == 0 { size - 1 } else { j - 1 };
            bpoly.corner_ind = j;
            bpoly.edge_vert_inds = [before, if j == size - 1 { 0 } else { j + 1 }];
            bpoly.edge_inds = [at(get(edges, before)), at(edge)];
        }
    }
    bpoly.centroid = mid_v3_array(&bpoly.coords);
    bpoly.normal = normal_poly_v3(&bpoly.coords);

    // The turn that lays the face flat.
    let world = [0.0, 0.0, 1.0];
    let angle = angle_normalized_v3v3(bpoly.normal, world);
    let axis = normalize_v3(cross_v3(bpoly.normal, world)).0;
    bpoly.point_v2 = map_to_plane(point_co, axis, angle);
    let factor = 1.0 / size as f32;
    for &co in &bpoly.coords {
        let co = map_to_plane(co, axis, angle);
        bpoly.coords_v2.push(co);
        bpoly.centroid_v2 = madd_v2_fl(bpoly.centroid_v2, co, factor);
    }
    is_poly_valid(&bpoly.coords_v2)?;
    bpoly.inside = isect_point_poly_v2(bpoly.point_v2, &bpoly.coords_v2);

    bpoly.weight_angular = 1.0;
    bpoly.weight_dist_proj = len_v2v2(bpoly.centroid_v2, bpoly.point_v2);
    bpoly.weight_dist = len_v3v3(bpoly.centroid, point_co);

    let [vert0_v2, vert1_v2] = bpoly.edge_vert_inds.map(|i| get(&bpoly.coords_v2, i));
    let corner_v2 = get(&bpoly.coords_v2, bpoly.corner_ind);
    let centroid_v2 = bpoly.centroid_v2;
    // From the centroid to the middles of the two edges.
    let edgemids = [vert0_v2, vert1_v2].map(|v| normalize_v2(sub_v2(mid(v, corner_v2), centroid_v2)).0);
    bpoly.scales = [vert0_v2, vert1_v2].map(|v| dist_to_line_v2(centroid_v2, v, corner_v2));
    bpoly.edgemid_angle = angle_normalized_v2v2(edgemids[0], edgemids[1]);

    // Signed, to clamp the point's angles rightly below.
    let to_corner = normalize_v2(sub_v2(corner_v2, centroid_v2)).0;
    let corner_angles = edgemids.map(|v| angle_signed_v2v2(to_corner, v));
    bpoly.corner_edgemid_angles = corner_angles.map(f32::abs);

    // The face may still be degenerate.
    let is_tiny = |x: f32| x < f32::EPSILON;
    if bpoly.scales.into_iter().any(is_tiny)
        || is_tiny(bpoly.edgemid_angle)
        || bpoly.corner_edgemid_angles.into_iter().any(is_tiny)
    {
        return Err(BindError::Generic);
    }

    if is_tiny(bpoly.weight_dist) {
        *inf_weight_flags |= INFINITE_WEIGHT_DIST_PROJ | INFINITE_WEIGHT_DIST;
    } else if is_tiny(bpoly.weight_dist_proj) {
        *inf_weight_flags |= INFINITE_WEIGHT_DIST_PROJ;
    } else {
        let to_point = normalize_v2(sub_v2(bpoly.point_v2, centroid_v2)).0;
        let mut point_angles = [
            angle_signed_v2v2(to_point, edgemids[0]) * signf(corner_angles[0]),
            angle_signed_v2v2(to_point, edgemids[1]) * signf(corner_angles[1]),
        ];
        if point_angles[0] <= 0.0 && point_angles[1] <= 0.0 {
            // Outside the corner between the two edges' middles: the closest side is clamped, the other one
            // flipped.
            if point_angles[0] < point_angles[1] {
                point_angles[0] = bpoly.edgemid_angle - point_angles[1];
            } else {
                point_angles[1] = bpoly.edgemid_angle - point_angles[0];
            }
        }
        bpoly.point_edgemid_angles = point_angles.map(|a| max_ff(0.0, a));

        // Of the corner to the line between its neighbours, times `sqrt(2)`: what a square grid had before.
        bpoly.scale_mid = area_tri_v2(vert0_v2, corner_v2, vert1_v2) / len_v2v2(vert0_v2, vert1_v2) * 2.0f32.sqrt();
        if bpoly.inside {
            // Close to the centre it goes over to the scale by the centroid.
            let min_dist = min_ff(bpoly.scales[0], bpoly.scales[1]);
            bpoly.scale_mid = interpf(
                bpoly.scale_mid,
                (bpoly.scales[0] + bpoly.scales[1]) / 2.0,
                min_ff(bpoly.weight_dist_proj / min_dist, 1.0),
            );
        }
        if is_tiny(bpoly.scale_mid) || is_tiny(bpoly.point_edgemid_angles[0] + bpoly.point_edgemid_angles[1]) {
            return Err(BindError::Generic);
        }
    }
    Ok(bpoly)
}

/// The weights by the angles, of the faces on both sides of each edge at the vertex: needs all faces.
fn add_angular_weights(bind_polys: &mut [BindPoly], edges: &[(usize, EdgePolys)]) {
    for &(edge_ind, epolys) in edges {
        // The bind polys of the edge's faces.
        let mut found = [END; 2];
        let mut num = 0;
        for (i, bpoly) in bind_polys.iter().enumerate() {
            if num < epolys.num
                && epolys.polys.contains(&bpoly.index)
                && let Some(slot) = found.get_mut(num)
            {
                *slot = i;
                num += 1;
            }
        }
        let weight = |i: usize| {
            let bpoly = bind_polys.get(i)?;
            let [angle, _] = first_of(bpoly.point_edgemid_angles, bpoly.edge_inds[0] != edge_ind);
            Some(compute_angular_weight(angle, bpoly.edgemid_angle))
        };
        let Some(first) = weight(found[0]) else { continue };
        let second = if epolys.num == 1 { Some(first) } else { weight(found[1]) };
        let Some(product) = second.map(|second| first * second) else { continue };
        for i in found.into_iter().take(epolys.num) {
            if let Some(bpoly) = bind_polys.get_mut(i) {
                bpoly.weight_angular *= product;
            }
        }
    }
}

/// The scale of a face and its falloff, where no weight is infinite.
fn scale_weights(
    bpoly: &mut BindPoly,
    avg_point_dist: f32,
    falloff: f32,
    inf_weight_flags: &mut u32,
) -> Result<(), BindError> {
    let corner_angle_weights = [
        bpoly.point_edgemid_angles[0] / bpoly.corner_edgemid_angles[0],
        bpoly.point_edgemid_angles[1] / bpoly.corner_edgemid_angles[1],
    ];
    if corner_angle_weights.into_iter().any(f32::is_nan) {
        return Err(BindError::Generic);
    }
    bpoly.dominant_edge = corner_angle_weights[0] >= corner_angle_weights[1];
    let [dominant_angle_weight, _] = first_of(corner_angle_weights, bpoly.dominant_edge);
    if !(0.0..=1.0).contains(&dominant_angle_weight) {
        return Err(BindError::Generic);
    }
    bpoly.dominant_angle_weight = sin_of_quarters(dominant_angle_weight);

    // The angles are clamped, so that thin faces with an `edgemid_angle` close to zero make no trouble.
    let [edge_angle_a, edge_angle_b] = first_of(bpoly.point_edgemid_angles, bpoly.dominant_edge);
    let mut scale_weight = edge_angle_a / max_ff(edge_angle_a, bpoly.edgemid_angle);
    scale_weight /= scale_weight + (edge_angle_b / max_ff(edge_angle_b, bpoly.edgemid_angle));
    let sqr = scale_weight * scale_weight;
    let inv_sqr = (1.0 - scale_weight) * (1.0 - scale_weight);
    scale_weight = sqr / (sqr + inv_sqr);

    let [dominant, other] = first_of(bpoly.scales, bpoly.dominant_edge);
    let scale = interpf(bpoly.scale_mid, interpf(other, dominant, scale_weight), bpoly.dominant_angle_weight);
    bpoly.weight_dist_proj = (bpoly.weight_dist_proj / scale).powf(falloff);
    bpoly.weight_dist = (bpoly.weight_dist / avg_point_dist).powf(falloff);

    if bpoly.weight_dist < f32::EPSILON {
        *inf_weight_flags |= INFINITE_WEIGHT_DIST_PROJ | INFINITE_WEIGHT_DIST;
    } else if bpoly.weight_dist_proj < f32::EPSILON {
        *inf_weight_flags |= INFINITE_WEIGHT_DIST_PROJ;
    } else if bpoly.weight_angular < f32::EPSILON {
        *inf_weight_flags |= INFINITE_WEIGHT_ANGULAR;
    }
    Ok(())
}

/// `computeBindWeights`: the faces around the target's vertex nearest to a point, with their weights.
fn compute_bind_weights(data: &BindCalcData<'_>, point_co: Float3) -> Result<Vec<BindPoly>, BindError> {
    let nearest = nearest_vert(data, point_co).ok_or(BindError::Generic)?;
    let array = data.vert_edges.get(nearest).ok_or(BindError::Generic)?;
    let mut edges: Vec<(usize, EdgePolys)> = Vec::new();
    let mut next = array.first;
    while let Some(vedge) = data.adjacency.get(next) {
        edges.extend(data.edge_polys.get(vedge.index).map(|polys| (vedge.index, *polys)));
        next = vedge.next;
    }

    let faces_num = array.num / 2;
    let mut bind_polys: Vec<BindPoly> = Vec::with_capacity(faces_num);
    let mut avg_point_dist = 0.0f32;
    let mut inf_weight_flags = 0;
    for (_, polys) in &edges {
        for &index in polys.polys.iter().take(polys.num) {
            if !bind_polys.iter().any(|b| b.index == index) {
                let bpoly = bind_poly(data, index, nearest, point_co, &mut inf_weight_flags)?;
                avg_point_dist += bpoly.weight_dist;
                bind_polys.push(bpoly);
            }
        }
    }
    // A face that goes through the vertex twice is counted twice; the second one stays empty.
    bind_polys.resize_with(faces_num.max(bind_polys.len()), BindPoly::default);
    avg_point_dist /= faces_num as f32;

    // Scaled are all weights if none is infinite, only those that aren't projected if the projected ones are, and
    // none if both are.
    if inf_weight_flags == 0 {
        add_angular_weights(&mut bind_polys, &edges);
        for bpoly in &mut bind_polys {
            scale_weights(bpoly, avg_point_dist, data.falloff, &mut inf_weight_flags)?;
        }
    } else if inf_weight_flags & INFINITE_WEIGHT_DIST == 0 {
        for bpoly in &mut bind_polys {
            bpoly.weight_dist = (bpoly.weight_dist / avg_point_dist).powf(data.falloff);
            if bpoly.weight_dist < f32::EPSILON {
                inf_weight_flags |= INFINITE_WEIGHT_DIST;
            }
        }
    }

    let mut tot_weight = 0.0f32;
    for bpoly in &mut bind_polys {
        let only = |is_infinite: bool, weight: f32| if is_infinite { weight } else { 0.0 };
        bpoly.weight = if inf_weight_flags & INFINITE_WEIGHT_DIST != 0 {
            only(bpoly.weight_dist < f32::EPSILON, 1.0)
        } else if inf_weight_flags & INFINITE_WEIGHT_DIST_PROJ != 0 {
            only(bpoly.weight_dist_proj < f32::EPSILON, 1.0 / bpoly.weight_dist)
        } else if inf_weight_flags & INFINITE_WEIGHT_ANGULAR != 0 {
            only(bpoly.weight_angular < f32::EPSILON, 1.0 / bpoly.weight_dist_proj / bpoly.weight_dist)
        } else {
            1.0 / bpoly.weight_angular / bpoly.weight_dist_proj / bpoly.weight_dist
        };
        // By the angle at the corner after all else, so that fans of many triangles don't pull to their side.
        bpoly.weight = (f64::from(bpoly.weight) * (f64::from(bpoly.edgemid_angle) / PI)) as f32;
        tot_weight += bpoly.weight;
    }
    for bpoly in &mut bind_polys {
        bpoly.weight /= tot_weight;
    }
    Ok(bind_polys)
}

/// `computeNormalDisplacement`.
fn compute_normal_displacement(point_co: Float3, point_co_proj: Float3, normal: Float3) -> f32 {
    let disp_vec = sub_v3(point_co, point_co_proj);
    let normal_dist = len_v3(disp_vec);
    if dot_v3(disp_vec, normal) < 0.0 { -normal_dist } else { normal_dist }
}

/// `bindVert`.
fn bind_vert(data: &BindCalcData<'_>, index: usize) -> Result<SDefVert, BindError> {
    let mut sdvert = SDefVert { binds: Vec::new(), vertex_idx: count(index) };
    if data.sparse_bind {
        // Without the group every weight is 0, before it is turned round.
        let without = if data.invert_vgroup { 1.0 } else { 0.0 };
        if data.group.map_or(without, |group| group.weight(index)) <= 0.0 {
            return Ok(sdvert);
        }
    }
    let point_co = get(data.vertex_cos, index);
    let mut point_co_proj = [0.0; 3];
    for bpoly in compute_bind_weights(data, point_co)? {
        if bpoly.weight.is_nan() || bpoly.weight < f32::EPSILON {
            continue;
        }
        let corners = bpoly.loopstart..bpoly.loopstart + bpoly.coords.len();
        let corner_verts = data.target.corner_verts.get(corners.clone()).unwrap_or_default();
        // The face's vertices from one of its corners on.
        let verts_from = |corner: usize| -> Vec<u32> {
            let (before, after) = corner_verts.split_at_checked(corner).unwrap_or((&[], corner_verts));
            after.iter().chain(before).map(|v| v.cast_unsigned()).collect()
        };
        if bpoly.inside {
            let vert_weights = interp_weights_poly_v2(&bpoly.coords_v2, bpoly.point_v2);
            // Not the point in the plane but in the face as it is, which needn't be flat.
            point_co_proj = bpoly.coords.iter().zip(&vert_weights).fold([0.0; 3], |co, (&v, &w)| madd_v3_fl(co, v, w));
            sdvert.binds.push(SDefBind {
                mode: MOD_SDEF_MODE_NGONS,
                vert_inds: verts_from(0),
                vert_weights,
                normal_dist: compute_normal_displacement(point_co, point_co_proj, bpoly.normal),
                influence: bpoly.weight,
            });
            continue;
        }
        // On the triangle of three points, along the face's normal.
        let mut on_tri = |mode: i32, vert_inds: Vec<u32>, [v1, v2, v3]: [Float3; 3], influence: f32| {
            let along = add_v3(point_co, bpoly.normal);
            // The line is never parallel to the plane.
            if let Some(co) = isect_line_plane_v3(point_co, along, mid3(v1, v2, v3), normal_tri_v3(v1, v2, v3)) {
                point_co_proj = co;
            }
            sdvert.binds.push(SDefBind {
                mode,
                vert_inds,
                vert_weights: interp_weights_tri_v3(v1, v2, v3, point_co_proj).to_vec(),
                normal_dist: compute_normal_displacement(point_co, point_co_proj, bpoly.normal),
                influence,
            });
        };
        let target_co = |v: Option<&u32>| v.map_or([0.0; 3], |&v| get(&data.target_cos, v as usize));
        let dominant = bpoly.dominant_angle_weight;
        if 1.0 - dominant >= f32::EPSILON {
            // `sortPolyVertsEdge`
            let [edge, _] = first_of(bpoly.edge_inds, bpoly.dominant_edge);
            let corner_edges = data.target.corner_edges.get(corners).unwrap_or_default();
            let inds = verts_from(corner_edges.iter().position(|&e| at(e) == edge).unwrap_or(0));
            let v = [target_co(inds.first()), target_co(inds.get(1)), bpoly.centroid];
            on_tri(MOD_SDEF_MODE_CENTROID, inds, v, bpoly.weight * (1.0 - dominant));
        }
        if dominant >= f32::EPSILON {
            // `sortPolyVertsTri`
            let inds = verts_from(bpoly.edge_vert_inds[0]);
            let v = [target_co(inds.first()), target_co(inds.get(1)), target_co(inds.get(2))];
            on_tri(MOD_SDEF_MODE_CORNER_TRIS, inds, v, bpoly.weight * dominant);
        }
    }
    Ok(sdvert)
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// `surfacedeformBind`: `bound.verts` stays empty where it fails; `bound.mat` is given.
fn surface_deform_bind(
    smd: &SurfaceDeformModifierData,
    mat: &Float4x4,
    target: &MeshData,
    mesh: &MeshData,
    vertex_cos: &[Float3],
    bound: &mut SurfaceBound,
) -> Result<(), &'static str> {
    if target.faces_num() == 0 {
        return Err("Target has no faces");
    }
    let (vert_edges, adjacency, edge_polys) = build_adjacency_map(target).map_err(BindError::message)?;
    let counts = bound.counts.insert(SurfaceBoundCounts {
        mesh_verts_num: count(vertex_cos.len()),
        bind_verts_num: count(vertex_cos.len()),
        target_verts_num: count(target.positions.len()),
        target_polys_num: count(target.faces_num()),
    });

    let view = target.as_mesh();
    let corner_vert = |corner: u32| target.corner_verts.get(corner as usize).map_or(usize::MAX, |&v| at(v));
    let tris: Vec<[usize; 3]> =
        corner_tris(&view, &face_normals(&view)).into_iter().map(|tri| tri.map(corner_vert)).collect();
    let tris_of = |f: usize| std::iter::repeat_n(f, target.face(f).len().saturating_sub(2));
    let invert_vgroup = smd.flags & MOD_SDEF_INVERT_VGROUP != 0;
    let sparse_bind = smd.flags & MOD_SDEF_SPARSE_BIND != 0;
    let data = BindCalcData {
        tree: TrisTree::new(&target.positions, tris),
        target,
        tri_faces: (0..target.faces_num()).flat_map(tris_of).collect(),
        vert_edges,
        adjacency,
        edge_polys,
        target_cos: target.positions.iter().map(|&co| mat.transform_point(co)).collect(),
        vertex_cos,
        imat: mat.inverted().unwrap_or(Float4x4::ZERO),
        falloff: smd.falloff,
        group: VertexGroup::find(mesh, &str_of(&smd.defgrp_name), invert_vgroup),
        invert_vgroup,
        sparse_bind,
    };
    let verts: Vec<Result<SDefVert, BindError>> =
        (0..vertex_cos.len()).into_par_iter().with_min_len(256).map(|i| bind_vert(&data, i)).collect();
    // The error of the first vertex that has one: the original does no more after it.
    let first_error = verts.iter().find_map(|v| v.as_ref().err().copied());
    let mut verts: Vec<SDefVert> = verts.into_iter().flatten().collect();
    if sparse_bind {
        // `compactSparseBinds`: of those before an error too.
        verts.retain(|v| !v.binds.is_empty());
        counts.bind_verts_num = count(verts.len());
    }
    if let Some(error) = first_error {
        return Err(error.message());
    }
    if verts.is_empty() {
        return Err("No vertices were bound");
    }
    bound.verts = Some(verts.into());
    Ok(())
}

/// `deformVert`: where a vertex goes; `None` for one whose weight is 0. `coords_buffer` is only room for the points
/// of a face.
fn deform_vert(
    sdvert: &SDefVert,
    target_cos: &[Float3],
    vertex_co: Float3,
    group: Option<VertexGroup<'_>>,
    strength: f32,
    coords_buffer: &mut Vec<Float3>,
) -> Option<Float3> {
    let weight = group.map_or(1.0, |group| group.weight(sdvert.vertex_idx as usize));
    if weight == 0.0 {
        return None;
    }
    let mut offset = [0.0; 3];
    for sdbind in &sdvert.binds {
        coords_buffer.clear();
        coords_buffer.extend(sdbind.vert_inds.iter().map(|&v| get(target_cos, v as usize)));
        let norm = normal_poly_v3(coords_buffer);
        let weighted = |n: usize| {
            let points = coords_buffer.iter().zip(&sdbind.vert_weights).take(n);
            points.fold([0.0; 3], |co, (&v, &w)| madd_v3_fl(co, v, w))
        };
        let mut temp = match sdbind.mode {
            MOD_SDEF_MODE_CORNER_TRIS => weighted(3),
            MOD_SDEF_MODE_NGONS => weighted(coords_buffer.len()),
            MOD_SDEF_MODE_CENTROID => {
                madd_v3_fl(weighted(2), mid_v3_array(coords_buffer), get(&sdbind.vert_weights, 2))
            }
            _ => [0.0; 3],
        };
        temp = madd_v3_fl(temp, norm, sdbind.normal_dist);
        offset = madd_v3_fl(offset, temp, sdbind.influence);
    }
    Some(madd_v3_fl(vertex_co, sub_v3(offset, vertex_co), strength * weight))
}

/// `surfacedeformModifier_do`.
fn surface_deform_modifier_do(
    smd: &SurfaceDeformModifierData,
    is_unbound: &mut bool,
    ctx: &ModifierEvalContext<'_>,
    mesh: &MeshData,
    vertex_cos: &mut [Float3],
) {
    let uid = smd.modifier.persistent_uid;
    let verts = ctx.surface_binds.get(&smd.verts);
    if !smd.verts.is_null() && verts.is_none() {
        return ctx.set_error("not ported: the bind of the file is not given to the modifier");
    }
    if smd.flags & MOD_SDEF_BIND == 0 || *is_unbound {
        if verts.is_some() {
            if !ctx.graph_is_active {
                return ctx.set_error("Attempt to bind from inactive dependency graph");
            }
            ctx.set_bound(uid, Bound::Surface(SurfaceBound::default()));
        }
        return;
    }
    let ob_target = ctx.object_at(smd.target);
    let Some((ob_target, target)) = ob_target.and_then(|ob| Some((ob, ob.mesh.as_deref()?))) else {
        return ctx.set_error("No valid target mesh");
    };
    let (verts_num, target_verts_num) = (count(vertex_cos.len()), count(target.positions.len()));
    let target_faces_num = count(target.faces_num());

    let Some(verts) = verts else {
        if !ctx.graph_is_active {
            return ctx.set_error("Attempt to unbind from inactive dependency graph");
        }
        let imat = ctx.object.object_to_world.inverted().unwrap_or(Float4x4::ZERO);
        let mat = imat.mul(&ob_target.object_to_world);
        let mut bound = SurfaceBound { mat: Some(mat.0), ..SurfaceBound::default() };
        if let Err(message) = surface_deform_bind(smd, &mat, target, mesh, vertex_cos, &mut bound) {
            ctx.set_error(message);
            *is_unbound = true;
        }
        // Nothing moves in the evaluation that binds.
        return ctx.set_bound(uid, Bound::Surface(bound));
    };

    if smd.mesh_verts_num != verts_num {
        return ctx.set_error(format!("Vertices changed from {} to {verts_num}", smd.mesh_verts_num));
    }
    let was = smd.target_verts_num;
    if smd.target_polys_num != target_faces_num && was == 0 {
        // Binds of old files don't have the number of vertices.
        let was = smd.target_polys_num;
        return ctx.set_error(format!("Target polygons changed from {was} to {target_faces_num}"));
    }
    if was > target_verts_num {
        return ctx.set_error(format!("Target vertices changed from {was} to {target_verts_num}"));
    }
    if was != 0 && was != target_verts_num {
        // The new ones are taken to come after those it was bound to, as when a subdivision level is added.
        ctx.set_error(format!("Target vertices changed from {was} to {target_verts_num}, continuing anyway"));
    }
    if smd.strength == 0.0 {
        return;
    }
    let group = VertexGroup::find(mesh, &str_of(&smd.defgrp_name), smd.flags & MOD_SDEF_INVERT_VGROUP != 0);
    let mat = Float4x4(smd.mat);
    let target_cos: Vec<Float3> = target.positions.iter().map(|&co| mat.transform_point(co)).collect();
    let moved: Vec<Option<Float3>> = verts
        .par_iter()
        .with_min_len(1024)
        .map_init(Vec::new, |buffer, sdvert| {
            let co = get(vertex_cos, sdvert.vertex_idx as usize);
            deform_vert(sdvert, &target_cos, co, group, smd.strength, buffer)
        })
        .collect();
    for (sdvert, moved) in verts.iter().zip(moved) {
        if let (Some(co), Some(moved)) = (vertex_cos.get_mut(sdvert.vertex_idx as usize), moved) {
            *co = moved;
        }
    }
}

/// `is_disabled`: without a target that is a mesh, unless there is a bind to free.
pub fn is_disabled(smd: &SurfaceDeformModifierData, ctx: &ModifierEvalContext<'_>) -> bool {
    ctx.object_at(smd.target).is_none_or(|ob| ob.mesh.is_none())
        && (smd.verts.is_null() || smd.flags & MOD_SDEF_BIND != 0)
}

/// `deform_verts`.
pub fn deform_verts(
    smd: &SurfaceDeformModifierData,
    ctx: &ModifierEvalContext<'_>,
    mesh: &MeshData,
    positions: &mut [Float3],
) {
    let uid = smd.modifier.persistent_uid;
    let mut is_unbound = ctx.caches.borrow().surface_deform.get(&uid).is_some_and(|c| c.is_unbound);
    surface_deform_modifier_do(smd, &mut is_unbound, ctx, mesh, positions);
    ctx.caches.borrow_mut().surface_deform.entry(uid).or_default().is_unbound = is_unbound;
}
