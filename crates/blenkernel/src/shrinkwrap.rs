// SPDX-FileCopyrightText: 2008-2009 Blender Authors, Andre Pinto. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/shrinkwrap.cc (v5.3.1): finding and keeping to a
// surface, and `shrinkwrap_get_tarmat` of constraint.cc. The modifier is not ported yet. The
// callbacks of the search tree are from bvhutils.cc.

//! Points brought onto the surface of a mesh: the nearest place, along a direction, or where the
//! smooth normals of the surface lead back to the point.

use crate::constraint::{ConstraintOb, damptrack};
use crate::mesh::Mesh;
use crate::mesh_normals::{self, NormalsDomain};
use crate::mesh_tessellate::corner_tris;
use crate::object_eval::EvalObject;
use crate::rig_enums::*;
use blenlib::kdopbvh::{BVH_RAYCAST_DIST_MAX, BVHTree, BVHTreeNearest, BVHTreeRayHit};
use blenlib::math_base::{max_ff, signf};
use blenlib::math_geom::{
    closest_on_tri_to_point_v3, interp_weights_tri_v3, isect_ray_tri_watertight_v3, normal_tri_v3,
};
use blenlib::math_matrix::SpaceTransform;
use blenlib::math_solvers::newton3d_solve;
use blenlib::math_vector::{
    cross_v3, dot_v3, interp_v3, interp3, len_manhattan_v3, len_squared_v3v3, len_v2, len_v3v3, madd_v3_fl, mul_v3_fl,
    negate_v3, normalize_v3,
};
use blenlib::{Float3, Float3x3, Float4x4, add_v3, len_v3, sub_v3};
use std::f32::consts::SQRT_2;

/// `ShrinkwrapBoundaryVertData`: the direction of the edge of a surface at a vertex, and the plane
/// perpendicular to it.
#[derive(Clone, Copy, Default)]
struct BoundaryVert {
    direction: Float3,
    normal_plane: Float3,
}

/// `ShrinkwrapBoundaryData`: the open edges of a mesh.
#[derive(Default)]
struct Boundary {
    edge_is_boundary: Vec<bool>,
    tri_has_boundary: Vec<bool>,
    verts: Vec<Option<BoundaryVert>>,
}

/// The triangles of a mesh made ready for searching (the parts of `ShrinkwrapTreeData` that only
/// depend on the mesh).
pub struct Surface {
    tris: Vec<[u32; 3]>,
    tri_faces: Vec<u32>,
    /// The mesh has normals that differ between the corners of a vertex.
    corner_normals: Vec<Float3>,
    face_normals: Vec<Float3>,
    bvh: BVHTree,
    boundary: Boundary,
}

/// The vertices of a mesh in a search tree (`Mesh::bvh_verts`).
#[must_use]
pub fn vert_tree(mesh: &Mesh<'_>) -> BVHTree {
    let mut bvh = BVHTree::new(mesh.positions.len(), 0.0, 2);
    for (i, co) in mesh.positions.iter().enumerate() {
        bvh.insert(i32::try_from(i).unwrap_or(-1), &[*co]);
    }
    bvh.balance();
    bvh
}

impl Surface {
    #[must_use]
    pub fn new(mesh: &Mesh<'_>, vert_normals: &[Float3]) -> Surface {
        let face_normals = mesh_normals::face_normals(mesh);
        let tris = corner_tris(mesh, &face_normals);
        let mut tri_faces = Vec::with_capacity(tris.len());
        for f in 0..mesh.faces_num() {
            let n = mesh.face(f).len().saturating_sub(2);
            tri_faces.extend(std::iter::repeat_n(u32::try_from(f).unwrap_or(0), n));
        }
        let mut bvh = BVHTree::new(tris.len(), 0.0, 2);
        for (i, t) in tris.iter().enumerate() {
            bvh.insert(i32::try_from(i).unwrap_or(-1), &tri_positions(mesh, *t));
        }
        bvh.balance();
        let corner_normals = match mesh_normals::normals_domain(mesh) {
            NormalsDomain::Corner => mesh_normals::corner_normals(mesh, &face_normals),
            _ => Vec::new(),
        };
        let boundary = build_boundary(mesh, &tris, vert_normals);
        Surface { tris, tri_faces, corner_normals, face_normals, bvh, boundary }
    }

    /// How many triangles it has.
    #[must_use]
    pub fn tris_num(&self) -> usize {
        self.tris.len()
    }
}

/// `ShrinkwrapTreeData`: a mesh with what is searched for.
#[derive(Clone, Copy)]
pub struct ShrinkwrapTree<'m> {
    pub mesh: &'m Mesh<'m>,
    pub vert_normals: &'m [Float3],
    pub surface: &'m Surface,
}

/// `corner_tri_get_real_edges`: the edges of a triangle that are in the mesh too.
fn real_edges(mesh: &Mesh<'_>, tri: [u32; 3]) -> [Option<usize>; 3] {
    let edge = |a: u32, b: u32| {
        let (v1, v2) = (mesh.corner_verts.get(a as usize)?, mesh.corner_verts.get(b as usize)?);
        let e = usize::try_from(*mesh.corner_edges.get(a as usize)?).ok()?;
        let [x, y] = mesh.edges.get(e)?;
        ((v1 == x && v2 == y) || (v1 == y && v2 == x)).then_some(e)
    };
    // In the original's order: the edge after each corner, the last one first.
    let [a, b, c] = tri;
    [edge(a, b), edge(b, c), edge(c, a)]
}

/// `shrinkwrap_build_boundary_data`.
fn build_boundary(mesh: &Mesh<'_>, tris: &[[u32; 3]], vert_normals: &[Float3]) -> Boundary {
    // Edges that belong to one face only.
    let mut uses = vec![0u8; mesh.edges.len()];
    for &e in mesh.corner_edges.iter() {
        if let Some(n) = usize::try_from(e).ok().and_then(|e| uses.get_mut(e)) {
            *n = n.saturating_add(1);
        }
    }
    let edge_is_boundary: Vec<bool> = uses.iter().map(|n| *n == 1).collect();
    if !edge_is_boundary.contains(&true) {
        return Boundary::default();
    }
    let is_boundary = |e: &Option<usize>| e.is_some_and(|e| edge_is_boundary.get(e) == Some(&true));
    let tri_has_boundary = tris.iter().map(|t| real_edges(mesh, *t).iter().any(is_boundary)).collect();

    // The directions of the two open edges at each vertex, added up. The flag tells on which end of
    // its edge the first one was, or that there were more.
    let mut verts: Vec<Option<(BoundaryVert, i8)>> = vec![None; mesh.positions.len()];
    for (edge, _) in mesh.edges.iter().zip(&edge_is_boundary).filter(|(_, b)| **b) {
        let [a, b] = *edge;
        let dir = normalize_v3(sub_v3(mesh.position(b), mesh.position(a))).0;
        for (v, side) in [(a, 1), (b, 2)] {
            let Some(slot) = usize::try_from(v).ok().and_then(|v| verts.get_mut(v)) else { continue };
            // `merge_vert_dir`.
            let (vert, status) = slot.get_or_insert((BoundaryVert::default(), 0));
            let against = if *status >= 0 { *status == side } else { dot_v3(vert.direction, dir) < 0.0 };
            vert.direction = if against { sub_v3(vert.direction, dir) } else { add_v3(vert.direction, dir) };
            *status = if *status == 0 { side } else { -1 };
        }
    }
    let finish = |(v, no): (Option<(BoundaryVert, i8)>, &Float3)| {
        v.map(|(v, _)| {
            let direction = normalize_v3(v.direction).0;
            let normal_plane = normalize_v3(cross_v3(cross_v3(*no, direction), *no)).0;
            BoundaryVert { direction, normal_plane }
        })
    };
    Boundary { edge_is_boundary, tri_has_boundary, verts: verts.into_iter().zip(vert_normals).map(finish).collect() }
}

/// A place on a surface.
#[derive(Clone, Copy, Debug)]
pub struct SurfaceHit {
    /// The triangle.
    pub index: usize,
    pub co: Float3,
    pub no: Float3,
}

impl ShrinkwrapTree<'_> {
    fn tri(&self, i: i32) -> Option<[u32; 3]> {
        usize::try_from(i).ok().and_then(|i| self.surface.tris.get(i)).copied()
    }

    /// The vertices of a triangle.
    fn tri_verts(&self, tri: [u32; 3]) -> [i32; 3] {
        tri.map(|c| self.mesh.corner_verts.get(c as usize).copied().unwrap_or(0))
    }

    fn vert_normal(&self, v: i32) -> Float3 {
        usize::try_from(v).ok().and_then(|v| self.vert_normals.get(v)).copied().unwrap_or_default()
    }

    /// `BKE_shrinkwrap_project_normal`: the first hit in a direction, if it is nearer than `limit`.
    /// Returns the hit in the space of the point, and the distance in that of the mesh.
    #[must_use]
    pub fn project_normal(
        &self,
        options: u8,
        vert: Float3,
        dir: Float3,
        transform: &SpaceTransform,
        limit: f32,
    ) -> Option<(SurfaceHit, f32)> {
        let (co, no) = (transform.apply(vert), transform.apply_normal(dir));
        let mut hit = BVHTreeRayHit { dist: limit, ..BVHTreeRayHit::default() };
        self.surface.bvh.ray_cast(co, no, 0.0, &mut hit, |i, ray, hit| {
            let Some(tri) = self.tri(i) else { return };
            let [a, b, c] = tri_positions(self.mesh, tri);
            if let Some((dist, _)) = isect_ray_tri_watertight_v3(ray.origin, &ray.isect_precalc, a, b, c)
                && dist >= 0.0
                && dist < hit.dist
            {
                *hit = BVHTreeRayHit {
                    index: i,
                    dist,
                    co: madd_v3_fl(ray.origin, ray.direction, dist),
                    no: normal_tri_v3(a, b, c),
                };
            }
        });
        let index = usize::try_from(hit.index).ok()?;
        // Inverting the normal: back to the space of the point.
        let no = transform.invert_normal(hit.no);
        let side = dot_v3(dir, no);
        if options & CON_SHRINKWRAP_PROJECT_CULL_FRONTFACE != 0 && side <= 0.0
            || options & CON_SHRINKWRAP_PROJECT_CULL_BACKFACE != 0 && side >= 0.0
        {
            return None;
        }
        Some((SurfaceHit { index, co: transform.invert(hit.co), no }, hit.dist))
    }

    /// `BKE_shrinkwrap_find_nearest_surface`, for surfaces.
    #[must_use]
    pub fn find_nearest(&self, co: Float3, shrink_type: i16) -> Option<SurfaceHit> {
        let mut nearest = BVHTreeNearest::default();
        if shrink_type == MOD_SHRINKWRAP_TARGET_PROJECT {
            self.surface.bvh.find_nearest_optimal_order(co, &mut nearest, |i, co, n| self.target_project(i, co, n));
        }
        // Also when no place on the surface leads back to the point.
        if nearest.index < 0 {
            self.surface.bvh.find_nearest(co, &mut nearest, |i, co, nearest| {
                // `mesh_corner_tris_nearest_point`.
                let Some(tri) = self.tri(i) else { return };
                let [a, b, c] = tri_positions(self.mesh, tri);
                let (at, _) = closest_on_tri_to_point_v3(co, a, b, c);
                let dist_sq = len_squared_v3v3(co, at);
                if dist_sq < nearest.dist_sq {
                    *nearest = BVHTreeNearest { index: i, dist_sq, co: at, no: normal_tri_v3(a, b, c) };
                }
            });
        }
        Some(SurfaceHit { index: usize::try_from(nearest.index).ok()?, co: nearest.co, no: nearest.no })
    }

    /// `mesh_corner_tris_target_project`.
    fn target_project(&self, index: i32, co: Float3, nearest: &mut BVHTreeNearest) {
        let Some(tri) = self.tri(index) else { return };
        let vtri_co = tri_positions(self.mesh, tri);
        let (raw_hit_co, _) = closest_on_tri_to_point_v3(co, vtri_co[0], vtri_co[1], vtri_co[2]);
        let dist_sq = len_squared_v3v3(co, raw_hit_co);
        if dist_sq >= nearest.dist_sq {
            return;
        }
        let vtri_no = self.tri_verts(tri).map(|v| self.vert_normal(v));
        if let Some((hit_co, hit_no)) = solve_point_tri(&vtri_co, &vtri_no, co, raw_hit_co, dist_sq) {
            update_hit(nearest, index, co, hit_co, hit_no);
            return;
        }
        let boundary = &self.surface.boundary;
        if usize::try_from(index).ok().and_then(|i| boundary.tri_has_boundary.get(i)) == Some(&true) {
            let [a, b, c] = real_edges(self.mesh, tri);
            for e in [a, b, c].into_iter().flatten() {
                if boundary.edge_is_boundary.get(e) == Some(&true) {
                    self.target_project_edge(boundary, index, co, nearest, e);
                }
            }
        }
    }

    /// `target_project_edge`: projects onto the open edge of a surface, between the planes at its
    /// ends.
    fn target_project_edge(
        &self,
        boundary: &Boundary,
        index: i32,
        co: Float3,
        nearest: &mut BVHTreeNearest,
        e: usize,
    ) -> Option<()> {
        let [v0, v1] = *self.mesh.edges.get(e)?;
        let (co0, co1) = (self.mesh.position(v0), self.mesh.position(v1));
        let vert = |v: i32| usize::try_from(v).ok().and_then(|v| *boundary.verts.get(v)?);
        let dir = sub_v3(co1, co0);
        // The planes have to face the same way along the edge.
        let plane = |b: BoundaryVert| {
            if dot_v3(b.direction, dir) < 0.0 { negate_v3(b.normal_plane) } else { b.normal_plane }
        };
        let (d0, d1) = (plane(vert(v0)?), plane(vert(v1)?));
        // Solve a quadratic equation: lerp(d0, d1, x) * (co - lerp(v0, v1, x)) = 0.
        let (d0v0, d0v1) = (dot_v3(d0, co0), dot_v3(d0, co1));
        let (d1v0, d1v1) = (dot_v3(d1, co0), dot_v3(d1, co1));
        let d0co = dot_v3(d0, co);
        let a = d0v1 - d0v0 + d1v0 - d1v1;
        if a == 0.0 {
            return None;
        }
        let b = 2.0 * d0v0 - d0v1 - d0co - d1v0 + dot_v3(d1, co);
        let c = d0co - d0v0;
        let det = b * b - 4.0 * a * c;
        if det >= 0.0 {
            let sdet = det.sqrt();
            let signs: &[f32] = if det > 0.0 { &[1.0, -1.0] } else { &[-1.0] };
            for sign in signs {
                let x = (-b + sign * sdet) / (2.0 * a);
                if (-1e-6..=1.0 + 1e-6).contains(&x) {
                    let x = x.clamp(0.0, 1.0);
                    let no = interp_v3(self.vert_normal(v0), self.vert_normal(v1), x);
                    update_hit(nearest, index, co, interp_v3(co0, co1, x), no);
                }
            }
        }
        Some(())
    }

    /// `BKE_shrinkwrap_compute_smooth_normal`. `transform`: the hit is in the space of the point
    /// that was projected, and the normal is wanted there.
    #[must_use]
    pub fn smooth_normal(&self, transform: Option<&SpaceTransform>, hit: &SurfaceHit) -> Float3 {
        let (Some(tri), Some(&face)) = (self.surface.tris.get(hit.index), self.surface.tri_faces.get(hit.index)) else {
            return hit.no;
        };
        let sharp = self.mesh.sharp_faces.as_ref().map(|s| s.get(face as usize) == Some(&true));
        // As the original has it: flat faces are the ones that are interpolated.
        let no = if sharp.unwrap_or(true) {
            let verts = self.tri_verts(*tri);
            let no = if self.surface.corner_normals.is_empty() {
                verts.map(|v| self.vert_normal(v))
            } else {
                tri.map(|c| self.surface.corner_normals.get(c as usize).copied().unwrap_or_default())
            };
            let co = transform.map_or(hit.co, |t| t.apply(hit.co));
            let [a, b, c] = tri_positions(self.mesh, *tri);
            let no = interp3(no[0], no[1], no[2], interp_weights_tri_v3(a, b, c, co));
            match transform {
                Some(_) => no,
                None => return normalize_v3(no).0,
            }
        } else {
            match self.surface.face_normals.get(face as usize) {
                Some(no) => *no,
                None => return hit.no,
            }
        };
        transform.map_or(no, |t| t.invert_normal(no))
    }

    /// `BKE_shrinkwrap_snap_point_to_surface`.
    #[must_use]
    pub fn snap_point(
        &self,
        transform: Option<&SpaceTransform>,
        mode: u8,
        hit: &SurfaceHit,
        goal_dist: f32,
        point: Float3,
    ) -> Float3 {
        match mode {
            // Offsets along the line between point_co and hit_co.
            MOD_SHRINKWRAP_ON_SURFACE if goal_dist != 0.0 => snap_with_side(point, hit, goal_dist, 0.0, true),
            MOD_SHRINKWRAP_INSIDE => snap_with_side(point, hit, goal_dist, -1.0, false),
            MOD_SHRINKWRAP_OUTSIDE => snap_with_side(point, hit, goal_dist, 1.0, false),
            MOD_SHRINKWRAP_OUTSIDE_SURFACE if goal_dist != 0.0 => snap_with_side(point, hit, goal_dist, 1.0, true),
            // Offsets along the normal.
            MOD_SHRINKWRAP_ABOVE_SURFACE if goal_dist != 0.0 => {
                madd_v3_fl(hit.co, self.smooth_normal(transform, hit), goal_dist)
            }
            _ => hit.co,
        }
    }
}

/// The corners of a triangle.
fn tri_positions(mesh: &Mesh<'_>, tri: [u32; 3]) -> [Float3; 3] {
    tri.map(|c| mesh.position(mesh.corner_verts.get(c as usize).copied().unwrap_or(0)))
}

/// `update_hit`.
fn update_hit(nearest: &mut BVHTreeNearest, index: i32, co: Float3, hit_co: Float3, hit_no: Float3) {
    let dist_sq = len_squared_v3v3(hit_co, co);
    if dist_sq < nearest.dist_sq {
        *nearest = BVHTreeNearest { index, dist_sq, co: hit_co, no: normalize_v3(hit_no).0 };
    }
}

/// `target_project_tri_clamp`.
fn tri_clamp([x, y, z]: Float3) -> Float3 {
    let (mut x, mut y) = (max_ff(x, 0.0), max_ff(y, 0.0));
    if x + y > 1.0 {
        x /= x + y;
        y = 1.0 - x;
    }
    [x, y, z]
}

/// `target_project_tri_correct`: keeps the search inside the triangle.
fn tri_correct(x: Float3, step: &mut Float3, x_next: Float3) -> Option<Float3> {
    // Insignificant correction threshold, and how much of a step has to go outwards to stop.
    const EPSILON: f32 = 1e-5;
    const DIR_EPSILON: f32 = 0.5;
    let (mut fixed, mut locked) = (false, false);
    // The weight of the third corner must not be below zero.
    let sum = x[0] + x[1];
    let sstep = -(step[0] + step[1]);
    if sum + sstep > 1.0 {
        let ldist = 1.0 - sum;
        // If already at the boundary, slide along it.
        if ldist < EPSILON * SQRT_2 {
            let step_len = len_v2([step[0], step[1]]);
            // Abort if the solution is clearly outside the domain.
            if step_len > EPSILON && sstep > step_len * DIR_EPSILON * SQRT_2 {
                return None;
            }
            let back = (sum + sstep - 1.0) * 0.5;
            step[0] += back;
            step[1] += back;
            (fixed, locked) = (true, true);
        } else {
            // Scale a significant step down to arrive at the boundary.
            *step = mul_v3_fl(*step, ldist / sstep);
            fixed = true;
        }
    }
    // Nor those of the other two.
    for i in 0..2 {
        let (Some(&xi), Some(&si)) = (x.get(i), step.get(i)) else { continue };
        if si > xi {
            if xi < EPSILON {
                let step_len = len_v2([step[0], step[1]]);
                if step_len > EPSILON && (locked || si > step_len * DIR_EPSILON) {
                    return None;
                }
                if let Some(s) = step.get_mut(i) {
                    *s = xi;
                }
            } else {
                *step = mul_v3_fl(*step, xi / si);
            }
            fixed = true;
        }
    }
    Some(if fixed { tri_clamp(sub_v3(x, *step)) } else { x_next })
}

/// `target_project_solve_point_tri`: the place in a triangle whose interpolated normal goes through
/// a point: `x`, `y` its weights, `z` the distance along the normal.
fn solve_point_tri(
    co: &[Float3; 3],
    no: &[Float3; 3],
    point: Float3,
    hit_co: Float3,
    hit_dist_sq: f32,
) -> Option<(Float3, Float3)> {
    let dist = hit_dist_sq.sqrt();
    let magnitude = dist + len_manhattan_v3(co[0]) + len_manhattan_v3(co[1]) + len_manhattan_v3(co[2]);
    let epsilon = magnitude * 1e-6;
    // Initial solution vector: barycentric weights plus distance along normal.
    let w = interp_weights_tri_v3(co[0], co[1], co[2], hit_co);
    let hit_no = interp3(no[0], no[1], no[2], w);
    let side = if dot_v3(sub_v3(point, hit_co), hit_no) < 0.0 { -dist } else { dist };
    let x = tri_clamp([w[0], w[1], side]);
    let (n0, n1) = (sub_v3(no[0], no[2]), sub_v3(no[1], no[2]));
    let (c0, c1) = (sub_v3(co[0], co[2]), sub_v3(co[1], co[2]));
    // What the last place tried is.
    let mut interpolated = (co[0], no[0]);
    newton3d_solve(
        |x| {
            let w = [x[0], x[1], 1.0 - x[0] - x[1]];
            interpolated = (interp3(co[0], co[1], co[2], w), interp3(no[0], no[1], no[2], w));
            sub_v3(madd_v3_fl(interpolated.0, interpolated.1, x[2]), point)
        },
        |x| {
            let last = madd_v3_fl(madd_v3_fl(no[2], n0, x[0]), n1, x[1]);
            Float3x3([madd_v3_fl(c0, n0, x[2]), madd_v3_fl(c1, n1, x[2]), last])
        },
        tri_correct,
        epsilon,
        20,
        x,
    )?;
    Some(interpolated)
}

/// `shrinkwrap_snap_with_side`: a point at a distance from the surface. `force_sign`: the side of
/// the surface, 0 for the one it is on.
fn snap_with_side(point: Float3, hit: &SurfaceHit, goal_dist: f32, force_sign: f32, force_snap: bool) -> Float3 {
    let delta = sub_v3(point, hit.co);
    let dist = len_v3(delta);
    // If exactly on the surface, push out along normal.
    if dist < f32::EPSILON {
        return if force_snap || goal_dist > 0.0 { madd_v3_fl(hit.co, hit.no, goal_dist * force_sign) } else { hit.co };
    }
    // Move to the correct side if needed.
    let dsign = signf(dot_v3(delta, hit.no));
    let sign = if force_sign == 0.0 { dsign } else { force_sign };
    // If on the wrong side or too close, move to correct.
    if !force_snap && dsign * dist * sign >= goal_dist {
        return point;
    }
    let mut delta = mul_v3_fl(delta, dsign / dist);
    // At very small distance, blend in the hit normal to stabilize math.
    let dist_epsilon = (goal_dist.abs() + len_manhattan_v3(hit.co)) * 1e-4;
    if dist < dist_epsilon {
        delta = interp_v3(hit.no, delta, dist / dist_epsilon);
    }
    madd_v3_fl(hit.co, delta, goal_dist * sign)
}

/// `shrinkwrap_get_tarmat`: the matrix of the Shrinkwrap constraint; nothing when there is no
/// surface.
pub(crate) fn constraint_matrix(
    cob: &ConstraintOb<'_>,
    d: &dna::bShrinkwrapConstraint,
    target: &EvalObject<'_>,
) -> Option<Float4x4> {
    let mesh = target.mesh.as_ref()?;
    let m = &cob.matrix;
    let transform = SpaceTransform::from_matrices(m, &target.object_to_world);
    if d.shrinkType == MOD_SHRINKWRAP_NEAREST_VERTEX {
        let point = transform.apply([0.0; 3]);
        let nearest = mesh.vert_tree().find_nearest_box(point);
        let hit = mesh.mesh.positions.get(usize::try_from(nearest.index).ok()?)?;
        let dist = len_v3v3(point, *hit);
        let at = if dist == 0.0 { point } else { interp_v3(point, *hit, (dist - d.dist) / dist) };
        return Some(m.with_location(m.transform_point(transform.invert(at))));
    }
    let tree = ShrinkwrapTree { mesh: &mesh.mesh, vert_normals: mesh.vert_normals(), surface: mesh.surface() };
    if tree.surface.tris.is_empty() {
        return None;
    }
    // In the space of the owner, where it is at the origin.
    let mut co = [0.0; 3];
    let track = d.flag & CON_SHRINKWRAP_TRACK_NORMAL != 0;
    let mut track_no = None;
    match d.shrinkType {
        MOD_SHRINKWRAP_PROJECT => {
            let mut no = [0.0; 3];
            let axis = i16::from(d.projAxis);
            if let Some(v) = usize::try_from(axis % 3).ok().and_then(|i| no.get_mut(i)) {
                *v = if axis >= OB_NEGX { -1.0 } else { 1.0 };
            }
            // Transform normal into requested space.
            let space = cob.convert_space(
                cob.ob,
                cob.pchan,
                &Float4x4::IDENTITY,
                CONSTRAINT_SPACE_LOCAL,
                d.projAxisSpace,
                true,
            );
            let space = space.inverted().unwrap_or(Float4x4::ZERO);
            let (no, len) = normalize_v3(space.transform_direction(no));
            let mut hit = None;
            if len >= f32::EPSILON {
                const CULL_MASK: u8 = CON_SHRINKWRAP_PROJECT_CULL_FRONTFACE | CON_SHRINKWRAP_PROJECT_CULL_BACKFACE;
                let mut cull_mode = d.flag & CULL_MASK;
                let limit = if d.projLimit == 0.0 { BVH_RAYCAST_DIST_MAX } else { d.projLimit };
                hit = tree.project_normal(cull_mode, co, no, &transform, limit);
                if d.flag & CON_SHRINKWRAP_PROJECT_OPPOSITE != 0 {
                    if d.flag & CON_SHRINKWRAP_PROJECT_INVERT_CULL != 0 && cull_mode != 0 {
                        cull_mode ^= CULL_MASK;
                    }
                    // Only a nearer one counts.
                    let limit = hit.map_or(limit, |(_, dist)| dist);
                    hit = tree.project_normal(cull_mode, co, negate_v3(no), &transform, limit).or(hit);
                }
            }
            if let Some((hit, _)) = hit {
                track_no = track.then(|| tree.smooth_normal(Some(&transform), &hit));
                co = tree.snap_point(Some(&transform), d.shrinkMode, &hit, d.dist, co);
            }
        }
        MOD_SHRINKWRAP_NEAREST_SURFACE | MOD_SHRINKWRAP_TARGET_PROJECT => {
            // In the space of the mesh.
            let point = transform.apply(co);
            if let Some(hit) = tree.find_nearest(point, d.shrinkType) {
                track_no = track.then(|| transform.invert_normal(tree.smooth_normal(None, &hit)));
                co = transform.invert(tree.snap_point(None, d.shrinkMode, &hit, d.dist, point));
            }
        }
        _ => {}
    }
    let result = m.with_location(m.transform_point(co));
    Some(match track_no {
        Some(no) => damptrack(&result, m.transform_direction(no), i32::from(d.trackAxis)),
        None => result,
    })
}
