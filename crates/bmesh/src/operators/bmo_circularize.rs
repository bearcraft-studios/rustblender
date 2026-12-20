// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_circularize.cc (v5.3.1).

//! Moving loops of edges onto circles.

use crate::array::Array;
use crate::bmesh_class::{BM_EDGE, BM_ELEM_HIDDEN, BM_ELEM_TAG, BM_FACE, BM_VERT, BMesh, EdgeId, FaceId, VertId};
use crate::bmesh_error::ErrorLevel;
use crate::bmesh_operators::BMOperator;
use crate::math_extra::{Float2, Float3, add_newell_cross_v3};
use blenlib::kdopbvh::{BVHTree, BVHTreeNearest};
use blenlib::math_geom::{closest_on_tri_to_point_v3, closest_to_line_v3, line_point_factor_v3};
use blenlib::math_matrix::Float3x3;
use blenlib::math_vector::{
    add_v2, add_v3, angle_normalized_v3v3, angle_signed_v2v2, cross_v3, dot_v3, interp_v3, len_squared_v2v2,
    len_squared_v3v3, len_v2, len_v2v2, len_v3, madd_v3_fl, mid, mul_v2_fl, sub_v2, sub_v3,
};
use blenlib::math_vector_types::{normalize, normalize_and_get_length};
use rustc_hash::FxHashMap;

const MAX_ITERATIONS: usize = 500;
/// How near the mirror plane counts as on it.
const MIRROR_LIMIT: f32 = 0.001;
const EPSILON: f32 = 1e-6;
/// `FIT_METHOD_CONTRACT`: the largest circle inside, not the one that fits best.
const FIT_METHOD_CONTRACT: i32 = 1;
const PI: f32 = std::f32::consts::PI;

/// `VertChain`.
struct Chain {
    verts: Vec<VertId>,
    is_closed: bool,
    is_wire: bool,
}

/// The middle of a chain, and the axes of the plane it is in.
#[derive(Clone, Copy)]
struct Frame {
    center: Float3,
    x: Float3,
    y: Float3,
    z: Float3,
}

/// `is_valid_boundary_edge`: an edge at the border of the selected faces, or selected wire.
fn is_boundary_edge(bm: &BMesh, e: EdgeId, check_axis: [bool; 3], wire: bool) -> bool {
    let edge = &bm.edges[e];
    if !edge.test(BM_ELEM_TAG) || edge.test(BM_ELEM_HIDDEN) || edge.l.is_none() != wire {
        return false;
    }
    let is_selected = |f: &FaceId| !bm.faces[*f].test(BM_ELEM_HIDDEN) && bm.faces[*f].test(BM_ELEM_TAG);
    if bm.faces_of_edge(e).filter(is_selected).count() > 1 {
        return false;
    }
    // Not along a mirror plane.
    let [a, b] = bm.verts_of_edge(e).map(|v| bm.verts[v].co);
    !check_axis
        .into_iter()
        .zip(a)
        .zip(b)
        .any(|((check, a), b)| check && a.abs() < MIRROR_LIMIT && b.abs() < MIRROR_LIMIT)
}

/// `bm_vert_chain_extract_from_boundary_edges`.
fn extract_chains(bm: &mut BMesh, chains: &mut Vec<Chain>, check_axis: [bool; 3], wire: bool) {
    for l in bm.edgeloops_find(|bm, e| is_boundary_edge(bm, e, check_axis, wire), true) {
        let touches_faces =
            |v: &VertId| bm.edges_of_vert(*v).any(|e| bm.edges[e].test(BM_ELEM_TAG) && bm.edges[e].l.is_some());
        if l.len() >= 3 && !(wire && l.verts.iter().any(touches_faces)) {
            chains.push(Chain { verts: l.verts, is_closed: l.is_closed, is_wire: wire });
        }
    }
}

/// `bm_vert_chain_orientation_matrix_calc`; `None` when the vertices are in a line.
fn chain_frame(bm: &BMesh, verts: &[VertId]) -> Option<Frame> {
    let co = |v: &VertId| bm.verts[*v].co;
    let sum = verts.iter().fold([0.0; 3], |sum, v| add_v3(sum, co(v)));
    let center = sum.map(|x: f32| x / verts.len() as f32);
    let mut prev = co(verts.last()?);
    let mut no = [0.0; 3];
    for v in verts {
        no = add_newell_cross_v3(no, prev, co(v));
        prev = co(v);
    }
    if len_v3(no) < EPSILON {
        return None;
    }
    // `from_up_axis` (Duff and others, "Building an orthonormal basis, revisited").
    let up = normalize(no);
    let sign = if up[2] >= 0.0 { 1.0 } else { -1.0 };
    let a = -1.0 / (sign + up[2]);
    let b = up[0] * up[1] * a;
    Some(Frame {
        center,
        x: [1.0 + sign * (up[0] * up[0]) * a, sign * b, -sign * up[0]],
        y: [b, sign + (up[1] * up[1]) * a, -up[1]],
        z: up,
    })
}

/// `math::invert` of a 3 by 3 matrix, rounded in the same places.
fn inverted(m: [[f32; 3]; 3]) -> Option<Float3x3> {
    let [a, b, c] = m;
    // The cofactors are those of the cross products of two columns each.
    let cofactors = [cross_v3(b, c), cross_v3(c, a), cross_v3(a, b)];
    let [col0, _, _] = cofactors;
    let det = col0[0] * a[0] + (col0[1] * a[1] + col0[2] * a[2]);
    if det == 0.0 || det.is_nan() {
        return None;
    }
    let scale = 1.0 / det;
    Some(Float3x3(cofactors.map(|c| c.map(|x| x * scale))).transposed())
}

fn mean_length(points: &[Float2]) -> f32 {
    points.iter().map(|&p| len_v2(p)).sum::<f32>() / points.len() as f32
}

/// `calculate_circle_best_fit`: the circle with the least squares of the distances from it, by Gauss and
/// Newton's method.
fn circle_best_fit(points: &[Float2], fixed_center: Option<Float2>) -> (Float2, f32) {
    if let Some(center) = fixed_center {
        return (center, mean_length(points));
    }
    let (mut center, mut radius) = ([0.0_f32; 2], 1.0_f32);
    for _ in 0..MAX_ITERATIONS {
        let (mut normal, mut rhs) = ([[0.0_f32; 3]; 3], [0.0_f32; 3]);
        for &p in points {
            let dir = sub_v2(center, p);
            let distance = len_v2(dir);
            if distance < EPSILON {
                continue;
            }
            let row = [dir[0] / distance, dir[1] / distance, -1.0];
            let residual = radius - distance;
            for (a, (col, rhs)) in row.into_iter().zip(normal.iter_mut().zip(&mut rhs)) {
                for (b, x) in row.into_iter().zip(col) {
                    *x += a * b;
                }
                *rhs += a * residual;
            }
        }
        let Some(inverse) = inverted(normal) else { break };
        let [x, y, r] = inverse.mul_v3(rhs);
        center = add_v2(center, [x, y]);
        radius += r;
        if [x, y, r].iter().all(|d| d.abs() < EPSILON) {
            return (center, radius);
        }
    }
    ([0.0; 2], mean_length(points))
}

/// `calculate_circle_inside_fit`.
fn circle_inside_fit(points: &[Float2], fixed_center: Option<Float2>) -> (Float2, f32) {
    let center = fixed_center.unwrap_or_else(|| {
        // The middle of the edges.
        let (mut sum, mut total) = ([0.0; 2], 0.0);
        let mut prev = points.last().copied().unwrap_or_default();
        for &p in points {
            let length = len_v2v2(prev, p);
            sum = add_v2(sum, mul_v2_fl(add_v2(prev, p), length));
            total += length;
            prev = p;
        }
        if total == 0.0 { sum } else { mul_v2_fl(sum, 0.5 / total) }
    });
    let radius_sq = points.iter().map(|&p| len_squared_v2v2(center, p)).fold(f32::MAX, f32::min);
    (center, radius_sq.sqrt())
}

/// `calculate_target_locations`.
fn target_locations(
    points: &[Float2],
    center: Float2,
    radius: f32,
    regular: bool,
    is_closed: bool,
    turn: f32,
) -> Vec<Float2> {
    let n = points.len();
    let (mut step, mut start_angle) = (0.0, 0.0);
    if regular {
        let (mut total, mut divisions) = (2.0 * PI, n);
        if !is_closed && n > 1 {
            // An arc: as far round as the chain goes.
            divisions = n - 1;
            let dirs: Vec<Float2> = points.iter().map(|&p| normalize(sub_v2(p, center))).collect();
            let turned: f32 =
                dirs.windows(2).fold(0.0, |sum, w| if let &[a, b] = w { sum - angle_signed_v2v2(a, b) } else { sum });
            total = turned.clamp(-2.0 * PI, 2.0 * PI);
        }
        step = total / divisions as f32;
        // Turned so that the vertices move as little as possible.
        let (mut sum_sin, mut sum_cos) = (0.0, 0.0);
        for (i, &p) in points.iter().enumerate() {
            let [x, y] = sub_v2(p, center);
            let diff = y.atan2(x) - step * i as f32;
            sum_sin += diff.sin();
            sum_cos += diff.cos();
        }
        start_angle = sum_sin.atan2(sum_cos);
    }
    let angle = |i: usize, p: Float2| {
        if regular {
            return start_angle + step * i as f32 - turn;
        }
        let [x, y] = sub_v2(p, center);
        y.atan2(x) - turn
    };
    points
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let angle = angle(i, p);
            [center[0] + angle.cos() * radius, center[1] + angle.sin() * radius]
        })
        .collect()
}

/// `isect_line_tri_v3`: the factor along an endless line.
fn isect_line_tri(p1: Float3, p2: Float3, [v0, v1, v2]: [Float3; 3]) -> Option<f32> {
    let (e1, e2, d) = (sub_v3(v1, v0), sub_v3(v2, v0), sub_v3(p2, p1));
    let p = cross_v3(d, e2);
    let a = dot_v3(e1, p);
    if a == 0.0 {
        return None;
    }
    let f = 1.0 / a;
    let s = sub_v3(p1, v0);
    let u = f * dot_v3(s, p);
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = cross_v3(s, e1);
    let v = f * dot_v3(d, q);
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    Some(f * dot_v3(e2, q))
}

/// The triangles of a mesh, to find the place nearest to another; and those of faces that were looked at.
struct Surface {
    tree: BVHTree,
    tris: Array<[Float3; 3]>,
    of_face: FxHashMap<FaceId, Vec<[VertId; 3]>>,
}

impl Surface {
    fn new(bm: &BMesh) -> Self {
        let tris: Array<[Float3; 3]> = bm
            .faces
            .ids()
            .flat_map(|f| {
                let (loops, index) = bm.face_calc_tessellation(f, false);
                let co = move |i: u32| {
                    let l = loops.get(i as usize).copied().unwrap_or_default();
                    bm.verts[bm.loops[l].v].co
                };
                index.into_iter().map(move |t| t.map(&co)).collect::<Vec<_>>()
            })
            .collect();
        let mut tree = BVHTree::new(tris.len(), 0.0, 8);
        for (i, tri) in tris.iter().enumerate() {
            tree.insert(i as i32, tri);
        }
        tree.balance();
        Self { tree, tris, of_face: FxHashMap::default() }
    }

    /// `project_on_mesh`: where the line through a place in the direction of the circle's axis meets the
    /// faces around a vertex; else its edges, else the nearest place of the mesh.
    fn project(&mut self, bm: &BMesh, v: VertId, co: Float3, no: Float3) -> Float3 {
        let (dir, length) = normalize_and_get_length(sub_v3(co, bm.verts[v].co));
        if length == 0.0 {
            return co;
        }
        let angle = angle_normalized_v3v3(dir, no);
        if angle.abs() < EPSILON || (PI - angle).abs() < EPSILON {
            return bm.verts[v].co;
        }
        let mut best: Option<(f32, Float3)> = None;
        let mut offer = |at: Float3| {
            let dist = len_squared_v3v3(co, at);
            if best.is_none_or(|b| dist < b.0) {
                best = Some((dist, at));
            }
        };
        for f in bm.faces_of_vert(v).filter(|&f| bm.faces[f].len >= 3 && !bm.faces[f].test(BM_ELEM_HIDDEN)) {
            let tris = self.of_face.entry(f).or_insert_with(|| {
                let verts: Array<VertId> = bm.verts_of_face(f).collect();
                match verts.len() {
                    3 | 4 => {
                        // From the corner before the first.
                        let last = verts[verts.len() - 1];
                        let mut tris = vec![[last, verts[0], verts[1]]];
                        if verts.len() == 4 {
                            tris.push([last, verts[1], verts[2]]);
                        }
                        tris
                    }
                    _ => {
                        let (loops, index) = bm.face_calc_tessellation(f, false);
                        let vert = |i: u32| loops.get(i as usize).map_or(VertId::NONE, |&l| bm.loops[l].v);
                        index.into_iter().map(|t| t.map(vert)).collect()
                    }
                }
            });
            for tri in tris {
                if let Some(lambda) = isect_line_tri(co, add_v3(co, no), tri.map(|v| bm.verts[v].co)) {
                    offer(madd_v3_fl(co, no, lambda));
                }
            }
        }
        if let Some((_, at)) = best {
            return at;
        }
        let mut offer = |at: Float3| {
            let dist = len_squared_v3v3(co, at);
            if best.is_none_or(|b| dist < b.0) {
                best = Some((dist, at));
            }
        };
        for e in bm.edges_of_vert(v) {
            let [a, b] = bm.verts_of_edge(e).map(|v| bm.verts[v].co);
            let closest = closest_to_line_v3(co, a, b).0;
            let fac = line_point_factor_v3(closest, a, b);
            if fac > EPSILON && fac < 1.0 - EPSILON {
                offer(closest);
            }
        }
        if let Some((_, at)) = best {
            return at;
        }
        let mut nearest = BVHTreeNearest { index: -1, dist_sq: f32::MAX, ..BVHTreeNearest::default() };
        let index = self.tree.find_nearest(co, &mut nearest, |i, co, nearest| {
            let Some(&[a, b, c]) = usize::try_from(i).ok().and_then(|i| self.tris.at(i)) else { return };
            let closest = closest_on_tri_to_point_v3(co, a, b, c).0;
            let dist = len_squared_v3v3(co, closest);
            if dist < nearest.dist_sq {
                (nearest.index, nearest.dist_sq, nearest.co) = (i, dist, closest);
            }
        });
        if index == -1 { co } else { nearest.co }
    }
}

pub(crate) fn bmo_circularize_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let s = &op.slots_in;
    let axes = |names: [&str; 3]| names.map(|n| s.bool(n));
    let check_axis = axes(["mirror_x", "mirror_y", "mirror_z"]);
    let lock = axes(["lock_x", "lock_y", "lock_z"]);
    let (factor, flatten) = (s.float("factor"), s.float("flatten"));
    let all = BM_VERT | BM_EDGE | BM_FACE;
    bm.elem_hflag_disable_all(all, BM_ELEM_TAG, false);
    bm.elems_hflag_enable(s.elems("geom"), all, BM_ELEM_TAG, false);
    let mut chains = Vec::new();
    if bm.totface() != 0 {
        extract_chains(bm, &mut chains, check_axis, false);
    }
    extract_chains(bm, &mut chains, check_axis, true);
    let mut surface = (flatten < 1.0 && bm.totface() > 0).then(|| Surface::new(bm));

    for mut chain in chains {
        // Counterclockwise as the vertices' normals see it.
        let normal = chain.verts.iter().fold([0.0; 3], |sum, &v| add_v3(sum, bm.verts[v].no));
        let mut frame = chain_frame(bm, &chain.verts);
        if frame.is_some_and(|f| dot_v3(f.z, normal) < 0.0) {
            chain.verts.reverse();
            frame = chain_frame(bm, &chain.verts);
        }
        let (Some(mut frame), Some(&first), Some(&last)) = (frame, chain.verts.first(), chain.verts.last()) else {
            bm.error_raise(op, ErrorLevel::Cancel, "Selection requires at least 3 non-collinear vertices");
            return;
        };
        // Half a circle that ends at a mirror plane.
        let mut mirror_axis = None;
        if !chain.is_closed {
            let (a, b) = (bm.verts[first].co, bm.verts[last].co);
            let on_plane = check_axis.into_iter().zip(a).zip(b);
            let is_on = |((check, a), b): ((bool, f32), f32)| check && a.abs() < MIRROR_LIMIT && b.abs() < MIRROR_LIMIT;
            mirror_axis = on_plane.enumerate().filter(|&(_, x)| is_on(x)).map(|x| x.0).max();
            if mirror_axis.is_some() {
                frame.center = mid(a, b);
                frame.x = normalize(sub_v3(a, frame.center));
                frame.y = normalize(cross_v3(frame.z, frame.x));
            }
        }
        let points: Vec<Float2> = chain
            .verts
            .iter()
            .map(|&v| {
                let vec = sub_v3(bm.verts[v].co, frame.center);
                [dot_v3(vec, frame.x), dot_v3(vec, frame.y)]
            })
            .collect();
        let fixed_center = mirror_axis.map(|_| [0.0; 2]);
        let (center, mut radius) = if s.int("fit_method") == FIT_METHOD_CONTRACT {
            circle_inside_fit(&points, fixed_center)
        } else {
            circle_best_fit(&points, fixed_center)
        };
        if s.float("custom_radius") > 0.0 {
            radius = s.float("custom_radius");
        }
        let targets = target_locations(&points, center, radius, s.bool("regular"), chain.is_closed, s.float("angle"));
        for (&v, [x, y]) in chain.verts.iter().zip(targets) {
            // `mat * target`, with a target in the plane.
            let offset = madd_v3_fl(madd_v3_fl([0.0; 3], frame.x, x), frame.y, y);
            let mut co = add_v3(frame.center, offset);
            if let Some(surface) = surface.as_mut().filter(|_| !chain.is_wire) {
                co = interp_v3(surface.project(bm, v, co, frame.z), co, flatten);
            }
            if (v == first || v == last)
                && let Some(x) = mirror_axis.and_then(|a| co.get_mut(a))
            {
                *x = 0.0;
            }
            let old = bm.verts[v].co;
            for ((x, old), lock) in co.iter_mut().zip(old).zip(lock) {
                if lock {
                    *x = old;
                }
            }
            bm.verts[v].co = interp_v3(old, co, factor);
        }
    }
}
