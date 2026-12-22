// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/armature/meshlaplacian.cc (v5.3.1): the harmonic coordinates Mesh Deform is
// bound with. It is here because modifiers bind themselves while they are evaluated, where the original calls back
// into the editors (`MeshDeformModifierData::bindfunc`). Not ported: the bone heat weighting of the same file
// (`heat_bone_weighting` with its Laplacian system) and the progress bar.

//! Harmonic coordinates: how much every vertex of a cage counts at every place inside it.
//!
//! From "Harmonic Coordinates for Character Articulation", Pushkar Joshi, Mark Meyer, Tony DeRose, Brian Green and
//! Tom Sanocki, SIGGRAPH 2007. The room around the cage is cut into cells; rays from cell to cell find where the
//! cage's faces are, and for every vertex of the cage a linear system over the cells in it spreads its weight from
//! the faces inwards. The original solves for one vertex of the cage after the other; the systems have their matrix
//! in common, so here they are solved side by side.

use crate::mesh_build::at;
use crate::mod_meshdeform::{MDefCell, MDefInfluence, MeshDeformBind, MeshDeformBound, MeshDeformGrid};
use blenkernel::mesh_normals::face_normals;
use blenkernel::mesh_tessellate::corner_tris;
use blenkernel::object_bounds::minmax_v3;
use blenlib::kdopbvh::{BVHTree, BVHTreeRayHit};
use blenlib::math_base::max_ff;
use blenlib::math_geom::{interp_weights_poly_v3, isect_ray_tri_watertight_v3};
use blenlib::math_matrix::Float4x4;
use blenlib::math_vector::{dot_v3, len_v3v3, madd_v3_fl, normalize_v3, sub_v3};
use blenlib::sparse_lu::{SparseLu, SparseMatrix};
use bmesh::bmesh_mesh_convert::MeshData;
use rayon::prelude::*;
use std::sync::Arc;

type Float3 = [f32; 3];

/// `MESHDEFORM_TAG_*`.
#[derive(Clone, Copy, PartialEq)]
enum Tag {
    Untyped,
    Boundary,
    Interior,
    Exterior,
}

/// `MESHDEFORM_LEN_THRESHOLD`: minimum of [`BoundIsect::len`].
const LEN_THRESHOLD: f32 = 1e-6;
/// `MESHDEFORM_MIN_INFLUENCE` of a dynamic bind.
const MIN_INFLUENCE_DYNAMIC: f32 = 0.0005;
/// `MESHDEFORM_MIN_INFLUENCE` of `BKE_modifier_mdef_compact_influences`.
const MIN_INFLUENCE: f32 = 0.00001;

/// `MESHDEFORM_OFFSET` without the first, which is the cell itself: the six cells beside one.
const OFFSETS: [[i32; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

/// No intersection, in [`Bind::boundisect`].
const NONE: u32 = u32::MAX;

/// `MDefBoundIsect`: where the way from a cell to the next meets the cage.
struct BoundIsect {
    face_index: usize,
    /// Distance from the cell (clamped to avoid zero division).
    len: f32,
    /// Weights aligned with the face's corners.
    poly_weights: Vec<f32>,
}

/// What a ray meets first.
struct RayHit {
    face_index: usize,
    /// How far along the ray, 1 at its end.
    lambda: f32,
    /// Hits from behind are considered interior.
    facing: bool,
}

/// `MeshDeformBind`.
struct Bind<'a> {
    // Grid dimensions.
    min: Float3,
    max: Float3,
    width: Float3,
    halfwidth: Float3,
    size: i32,
    // Meshes.
    cage: &'a MeshData,
    /// `None` for a cage without faces.
    tree: Option<BVHTree<6>>,
    /// The vertices of each triangle of the cage, and its face.
    tris: Vec<([usize; 3], usize)>,
    face_normals: Vec<Float3>,
    // Grids.
    /// For each cell, by [`OFFSETS`], the numbers of its intersections in `isects`.
    boundisect: Vec<[u32; 6]>,
    isects: Vec<BoundIsect>,
    semibound: Vec<bool>,
    tag: Vec<Tag>,
}

/// The numbers a cell has in the three directions.
type Cell = [i32; 3];

impl Bind<'_> {
    fn size3(&self) -> usize {
        at(self.size).pow(3)
    }

    fn cage_co(&self, v: usize) -> Float3 {
        self.cage.positions.get(v).copied().unwrap_or_default()
    }

    /// `meshdeform_ray_tree_intersect` and `harmonic_ray_callback`: the hit from `co1` to `co2`.
    fn ray_tree_intersect(&self, co1: Float3, co2: Float3) -> Option<RayHit> {
        let tree = self.tree.as_ref()?;
        let (vec_normal, vec_length) = normalize_v3(sub_v3(co2, co1));
        let mut hit = BVHTreeRayHit::default();
        let mut found = None;
        tree.ray_cast(co1, vec_normal, 0.0, &mut hit, |index, ray, hit| {
            let Some(&(tri, face_index)) = self.tris.get(at(index)) else { return };
            let [a, b, c] = tri.map(|v| self.cage_co(v));
            let isect = isect_ray_tri_watertight_v3(ray.origin, &ray.isect_precalc, a, b, c);
            let Some((dist, _)) = isect.filter(|&(dist, _)| !(dist > vec_length)) else { return };
            // The distance the tree leaves out boxes by is a part of the ray's length then, as in the original.
            let dist = dist / vec_length;
            if dist < hit.dist {
                (hit.index, hit.dist) = (index, dist);
                let no = self.face_normals.get(face_index).copied().unwrap_or_default();
                found = Some(RayHit { face_index, lambda: dist, facing: dot_v3(no, ray.direction) <= 0.0 });
            }
        });
        found
    }

    /// The second half of `meshdeform_ray_tree_intersect`: the `MDefBoundIsect` of a hit.
    fn bound_isect(&self, co1: Float3, co2: Float3, hit: &RayHit) -> BoundIsect {
        // The intersection coordinate.
        let co = madd_v3_fl(co1, sub_v3(co2, co1), hit.lambda);
        // Mean value coordinates for interpolation.
        let cagecos: Vec<Float3> = self.face_verts(hit.face_index).map(|v| self.cage_co(v)).collect();
        BoundIsect {
            face_index: hit.face_index,
            len: max_ff(len_v3v3(co1, co), LEN_THRESHOLD),
            poly_weights: interp_weights_poly_v3(&cagecos, co),
        }
    }

    fn face_verts(&self, face: usize) -> impl Iterator<Item = usize> + '_ {
        self.cage.corner_verts.get(self.cage.face(face)).unwrap_or_default().iter().map(|&v| at(v))
    }

    /// `meshdeform_boundary_phi` for all vertices of the cage: those of the face an intersection is on, with what
    /// it has of each times a weight.
    fn boundary_phi<'b>(&'b self, isect: &'b BoundIsect, weight: f32) -> impl Iterator<Item = (usize, f32)> + 'b {
        self.face_verts(isect.face_index).zip(&isect.poly_weights).map(move |(v, phi)| (v, weight * phi))
    }

    /// `meshdeform_inside_cage`.
    fn inside_cage(&self, co: Float3) -> bool {
        OFFSETS.iter().any(|offset| {
            let [x, y, z] = [0, 1, 2].map(|i| {
                let get = |v: &Float3| v.get(i).copied().unwrap_or_default();
                let step = offset.get(i).copied().unwrap_or_default() as f32;
                get(&co) + (get(&self.max) - get(&self.min) + 1.0) * step
            });
            self.ray_tree_intersect(co, [x, y, z]).is_some_and(|isect| !isect.facing)
        })
    }

    /// `meshdeform_index`: `None` outside the grid.
    fn index(&self, [x, y, z]: Cell) -> Option<usize> {
        let size = self.size;
        let is_in = |x: i32| x >= 0 && x < size;
        (is_in(x) && is_in(y) && is_in(z)).then(|| at(x + y * size + z * size * size))
    }

    /// `meshdeform_cell_center`.
    fn cell_center(&self, [x, y, z]: Cell) -> Float3 {
        [
            self.min[0] + x as f32 * self.width[0] + self.halfwidth[0],
            self.min[1] + y as f32 * self.width[1] + self.halfwidth[1],
            self.min[2] + z as f32 * self.width[2] + self.halfwidth[2],
        ]
    }

    /// The cells in the order of their indices.
    fn cells(&self) -> impl Iterator<Item = (usize, Cell)> + use<> {
        let size = self.size;
        let rows = (0..size).flat_map(move |z| (0..size).map(move |y| (y, z)));
        rows.flat_map(move |(y, z)| (0..size).map(move |x| [x, y, z])).enumerate()
    }

    fn tag_of(&self, a: usize) -> Tag {
        self.tag.get(a).copied().unwrap_or(Tag::Exterior)
    }

    fn is_semibound(&self, a: usize) -> bool {
        self.semibound.get(a).copied().unwrap_or(false)
    }

    /// The six ways out of a cell: the cell there, if it is in the grid, and what is between.
    fn ways(&self, a: usize, cell: Cell) -> [(Option<usize>, Option<&BoundIsect>); 6] {
        let isects = self.boundisect.get(a).copied().unwrap_or([NONE; 6]);
        let mut isects = isects.iter().map(|&i| self.isects.get(usize::try_from(i).ok()?));
        OFFSETS.map(|offset| (self.index(beside(cell, offset)), isects.next().flatten()))
    }

    /// `meshdeform_add_intersections` for all cells: detects intersections and tags boundary cells.
    fn add_intersections(&mut self) {
        let size = self.size;
        let slab = |z: i32| {
            let mut found = Vec::new();
            for cell in (0..size).flat_map(|y| (0..size).map(move |x| [x, y, z])) {
                let Some(a) = self.index(cell) else { continue };
                let center = self.cell_center(cell);
                // Check each outgoing edge for intersection.
                for (i, offset) in OFFSETS.into_iter().enumerate() {
                    let next = beside(cell, offset);
                    if self.index(next).is_none() {
                        continue;
                    }
                    let ncenter = self.cell_center(next);
                    if let Some(hit) = self.ray_tree_intersect(center, ncenter) {
                        found.push((a, i, self.bound_isect(center, ncenter, &hit)));
                    }
                }
            }
            found
        };
        let found: Vec<Vec<(usize, usize, BoundIsect)>> = (0..size).into_par_iter().map(slab).collect();
        for (a, i, isect) in found.into_iter().flatten() {
            if let Some(slot) = self.boundisect.get_mut(a).and_then(|s| s.get_mut(i)) {
                *slot = u32::try_from(self.isects.len()).unwrap_or(NONE);
            }
            if let Some(tag) = self.tag.get_mut(a) {
                *tag = Tag::Boundary;
            }
            self.isects.push(isect);
        }
    }

    /// `meshdeform_bind_floodfill`: computes exterior and interior tags.
    fn floodfill(&mut self) {
        // We know the lower left corner is exterior because of padding.
        let mut stack = vec![[0, 0, 0]];
        if let Some(tag) = self.tag.first_mut() {
            *tag = Tag::Exterior;
        }
        while let Some(cell) = stack.pop() {
            let ways = self.index(cell).map(|a| self.ways(a, cell).map(|(b, isect)| (b, isect.is_some())));
            for ((b, is_blocked), offset) in ways.into_iter().flatten().zip(OFFSETS) {
                let Some(tag) = b.and_then(|b| self.tag.get_mut(b)) else { continue };
                if *tag == Tag::Untyped || (*tag == Tag::Boundary && !is_blocked) {
                    *tag = Tag::Exterior;
                    stack.push(beside(cell, offset));
                }
            }
        }
        // Other cells are interior.
        for tag in self.tag.iter_mut().filter(|tag| **tag == Tag::Untyped) {
            *tag = Tag::Interior;
        }
    }

    /// `meshdeform_check_semibound` for all cells: exterior ones beside a face.
    fn check_semibound(&mut self) {
        let beside_face = |(isects, tag): (&[u32; 6], &Tag)| *tag == Tag::Exterior && isects.iter().any(|&i| i != NONE);
        self.semibound = self.boundisect.iter().zip(&self.tag).map(beside_face).collect();
    }

    /// `meshdeform_boundary_total_weight`.
    fn boundary_total_weight(&self, a: usize, cell: Cell) -> f32 {
        // Count weight for neighbor cells.
        self.ways(a, cell).iter().filter(|(b, _)| b.is_some()).fold(0.0, |totweight, (_, isect)| {
            totweight
                + match isect {
                    Some(isect) => 1.0 / isect.len,
                    None if !self.is_semibound(a) => 1.0 / self.width[0],
                    None => 0.0,
                }
        })
    }
}

/// The cell one step on.
fn beside(cell: Cell, offset: [i32; 3]) -> Cell {
    let ([x, y, z], [dx, dy, dz]) = (cell, offset);
    [x + dx, y + dy, z + dz]
}

/// The linear systems of a bind, one for each vertex of the cage: what is the same in all of them, and by vertex of
/// the cage what `meshdeform_matrix_add_rhs` and `meshdeform_matrix_add_semibound_phi` find going through all
/// cells.
struct Systems {
    lu: SparseLu,
    /// The cells that have a variable, in the variables' order.
    cells: Vec<usize>,
    /// `EIG_linear_solver_right_hand_side_add`: variable and value.
    rhs: Vec<Vec<(usize, f64)>>,
    semibound: Vec<usize>,
    /// Cell and what comes to its value.
    semibound_phi: Vec<Vec<(usize, f32)>>,
    /// Exterior cells beside semibound ones, with those.
    exterior: Vec<(usize, Vec<usize>)>,
    size3: usize,
}

impl Systems {
    /// The first half of `meshdeform_matrix_solve`: `Ok(None)` if there is nothing to solve, `Err` if the matrix
    /// can't be.
    fn new(mdb: &Bind<'_>, cage_verts_num: usize) -> Result<Option<Self>, ()> {
        // Setup variable indices.
        let mut varidx = vec![usize::MAX; mdb.size3()];
        let mut cells = Vec::new();
        for (a, var) in varidx.iter_mut().enumerate() {
            if mdb.tag_of(a) != Tag::Exterior {
                *var = cells.len();
                cells.push(a);
            }
        }
        if cells.is_empty() {
            return Ok(None);
        }
        let var_of = |a: usize| varidx.get(a).copied().unwrap_or(usize::MAX);

        let mut triplets = Vec::with_capacity(cells.len() * 7);
        let mut rhs = vec![Vec::new(); cage_verts_num];
        let mut semibound_phi = vec![Vec::new(); cage_verts_num];
        let (mut semibound, mut exterior) = (Vec::new(), Vec::new());
        for (acenter, cell) in mdb.cells() {
            let ways = mdb.ways(acenter, cell);
            if mdb.tag_of(acenter) != Tag::Exterior {
                // `meshdeform_matrix_add_cell` and `meshdeform_matrix_add_rhs`.
                let var = var_of(acenter);
                triplets.push((var, var, 1.0));
                let totweight = mdb.boundary_total_weight(acenter, cell);
                for (a, isect) in ways {
                    if let Some(isect) = isect {
                        for (v, value) in mdb.boundary_phi(isect, (1.0 / isect.len) / totweight) {
                            if let Some(rhs) = rhs.get_mut(v) {
                                rhs.push((var, f64::from(value)));
                            }
                        }
                    } else if let Some(a) = a.filter(|&a| mdb.tag_of(a) != Tag::Exterior) {
                        let weight = (1.0 / mdb.width[0]) / totweight;
                        triplets.push((var, var_of(a), f64::from(-weight)));
                    }
                }
            } else if mdb.is_semibound(acenter) {
                // `meshdeform_matrix_add_semibound_phi`.
                semibound.push(acenter);
                let totweight = mdb.boundary_total_weight(acenter, cell);
                for isect in ways.iter().filter_map(|(_, isect)| *isect) {
                    for (v, value) in mdb.boundary_phi(isect, (1.0 / isect.len) / totweight) {
                        if let Some(phi) = semibound_phi.get_mut(v) {
                            phi.push((acenter, value));
                        }
                    }
                }
            } else {
                // `meshdeform_matrix_add_exterior_phi`.
                let from: Vec<usize> = ways.iter().filter_map(|(a, _)| *a).filter(|&a| mdb.is_semibound(a)).collect();
                if !from.is_empty() {
                    exterior.push((acenter, from));
                }
            }
        }
        // `EIG_linear_solver_solve` factorizes the first time.
        let matrix = SparseMatrix::from_triplets(cells.len(), cells.len(), &triplets);
        drop(triplets);
        let lu = SparseLu::compute(&matrix).map_err(|_| ())?;
        Ok(Some(Self { lu, cells, rhs, semibound, semibound_phi, exterior, size3: mdb.size3() }))
    }

    /// The loop of `meshdeform_matrix_solve`: the value of every cell for one vertex of the cage. `phi` is used again
    /// from call to call: the cells that nothing is written to here are 0 for every vertex.
    fn solve(&self, cagevert: usize, phi: &mut Vec<f32>) {
        phi.resize(self.size3, 0.0);
        let mut b = vec![0.0f64; self.cells.len()];
        for &(var, value) in self.rhs.get(cagevert).into_iter().flatten() {
            if let Some(b) = b.get_mut(var) {
                *b += value;
            }
        }
        let x = self.lu.solve(&b);
        let mut set = |a: usize, value: f32| {
            if let Some(phi) = phi.get_mut(a) {
                *phi = value;
            }
        };
        for (&a, &x) in self.cells.iter().zip(&x) {
            set(a, x as f32);
        }
        for &a in &self.semibound {
            set(a, 0.0);
        }
        for &(a, value) in self.semibound_phi.get(cagevert).into_iter().flatten() {
            if let Some(phi) = phi.get_mut(a) {
                *phi += value;
            }
        }
        for (acenter, from) in &self.exterior {
            let (value, totweight) = from.iter().fold((0.0f32, 0.0f32), |(value, totweight), &a| {
                (value + phi.get(a).copied().unwrap_or_default(), totweight + 1.0)
            });
            if let Some(phi) = phi.get_mut(*acenter) {
                *phi = value / totweight;
            }
        }
    }
}

/// `meshdeform_interp_w`: the value between the cells around a place.
fn interp_w(mdb: &Bind<'_>, phi: &[f32], gridvec: Float3) -> f32 {
    let ivec = gridvec.map(|x| x as i32 as f32);
    let dvec = sub_v3(gridvec, ivec);
    let (mut result, mut totweight) = (0.0f32, 0.0f32);
    for (cell, weight) in cells_around(ivec, dvec, mdb.size) {
        let a = mdb.index(cell).unwrap_or(usize::MAX);
        result += weight * phi.get(a).copied().unwrap_or_default();
        totweight += weight;
    }
    if totweight > 0.0 {
        result /= totweight;
    }
    result
}

/// The eight cells around a place, inside the grid, and how much each counts there.
pub(crate) fn cells_around(ivec: Float3, dvec: Float3, size: i32) -> impl Iterator<Item = (Cell, f32)> {
    (0..8).map(move |i| {
        let side = |bit: i32, at: f32, d: f32| {
            let (x, w) = if i & bit != 0 { (at + 1.0, d) } else { (at, 1.0 - d) };
            // `CLAMP`, which has no order of its limits to insist on.
            ((x as i32).min(size - 1).max(0), w)
        };
        let (x, wx) = side(1, ivec[0], dvec[0]);
        let (y, wy) = side(2, ivec[1], dvec[1]);
        let (z, wz) = side(4, ivec[2], dvec[2]);
        ([x, y, z], wx * wy * wz)
    })
}

/// `harmonic_coordinates_bind` up to the solve: the grid, and which vertices are inside.
fn setup<'a>(gridsize: i16, cage: &'a MeshData, vertexcos: &[Float3]) -> (Bind<'a>, Vec<bool>) {
    // Compute bounding box of the cage mesh.
    let (mut min, mut max) = ([1.0e30f32; 3], [-1.0e30f32; 3]);
    for &co in &cage.positions {
        minmax_v3(&mut min, &mut max, co);
    }
    let size = (2i32 << (i32::from(gridsize) - 1).clamp(0, 9)) + 2;
    // Make bounding box equal size in all directions, add padding, and compute width of the cells.
    let maxwidth = max.iter().zip(&min).fold(-1.0f32, |maxwidth, (max, min)| max_ff(max - min, maxwidth));
    let (mut width, mut halfwidth) = ([0.0; 3], [0.0; 3]);
    for (((min, max), width), halfwidth) in min.iter_mut().zip(&mut max).zip(&mut width).zip(&mut halfwidth) {
        let center = (*min + *max) * 0.5;
        *min = center - maxwidth * 0.5;
        *max = center + maxwidth * 0.5;
        *width = (*max - *min) / (size - 4) as f32;
        *min -= 2.1 * *width;
        *max += 2.1 * *width;
        *width = (*max - *min) / size as f32;
        *halfwidth = *width * 0.5;
    }

    let view = cage.as_mesh();
    let normals = face_normals(&view);
    let corner_vert = |corner: u32| cage.corner_verts.get(corner as usize).map_or(usize::MAX, |&v| at(v));
    let faces = (0..cage.faces_num()).flat_map(|f| std::iter::repeat_n(f, cage.face(f).len().saturating_sub(2)));
    let tris: Vec<([usize; 3], usize)> =
        corner_tris(&view, &normals).into_iter().map(|tri| tri.map(corner_vert)).zip(faces).collect();
    // `Mesh::bvh_corner_tris`: none without triangles.
    let tree = (!tris.is_empty()).then(|| {
        let mut tree = BVHTree::new(tris.len(), 0.0, 2);
        for (i, (tri, _)) in tris.iter().enumerate() {
            let cos = tri.map(|v| cage.positions.get(v).copied().unwrap_or_default());
            tree.insert(i32::try_from(i).unwrap_or(-1), &cos);
        }
        tree.balance();
        tree
    });
    let size3 = at(size).pow(3);
    let mut mdb = Bind {
        min,
        max,
        width,
        halfwidth,
        size,
        cage,
        tree,
        tris,
        face_normals: normals,
        boundisect: vec![[NONE; 6]; size3],
        isects: Vec::new(),
        semibound: Vec::new(),
        tag: vec![Tag::Untyped; size3],
    };
    let inside = vertexcos.par_iter().with_min_len(256).map(|&co| mdb.inside_cage(co)).collect();
    mdb.add_intersections();
    mdb.floodfill();
    mdb.check_semibound();
    (mdb, inside)
}

/// A static bind: the weights each vertex has, and `BKE_modifier_mdef_compact_influences`.
fn static_bind(
    mdb: &Bind<'_>,
    systems: Option<&Systems>,
    vertexcos: &[Float3],
    inside: &[bool],
) -> (Vec<i32>, Vec<MDefInfluence>) {
    if vertexcos.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let grid_of = |co: &Float3| {
        [
            (co[0] - mdb.min[0] - mdb.halfwidth[0]) / mdb.width[0],
            (co[1] - mdb.min[1] - mdb.halfwidth[1]) / mdb.width[1],
            (co[2] - mdb.min[2] - mdb.halfwidth[2]) / mdb.width[2],
        ]
    };
    let gridvecs: Vec<Float3> =
        vertexcos.iter().zip(inside).filter(|(_, inside)| **inside).map(|(co, _)| grid_of(co)).collect();
    // By vertex of the cage, then by vertex inside.
    let weights: Vec<Vec<f32>> = systems.map_or_else(Vec::new, |systems| {
        let one = |phi: &mut Vec<f32>, a: usize| {
            systems.solve(a, phi);
            gridvecs.iter().map(|&gridvec| interp_w(mdb, phi, gridvec)).collect()
        };
        (0..mdb.cage.positions.len()).into_par_iter().map_init(Vec::new, one).collect()
    });
    let mut offsets = Vec::with_capacity(vertexcos.len() + 1);
    let mut influences: Vec<MDefInfluence> = Vec::new();
    let mut number = 0;
    for is_inside in inside {
        offsets.push(i32::try_from(influences.len()).unwrap_or(i32::MAX));
        if !is_inside {
            continue;
        }
        let of_vert = || {
            let weights = weights.iter().zip(0i32..).filter_map(|(w, a)| Some((a, *w.get(number)?)));
            weights.filter(|&(_, weight)| weight > MIN_INFLUENCE)
        };
        // Sum total weight, assign weights normalized.
        let totweight = of_vert().fold(0.0f32, |totweight, (_, weight)| totweight + weight);
        influences.extend(of_vert().map(|(vertex, weight)| MDefInfluence { vertex, weight: weight / totweight }));
        number += 1;
    }
    offsets.push(i32::try_from(influences.len()).unwrap_or(i32::MAX));
    (offsets, influences)
}

/// A dynamic bind: the vertices of the cage that count in each cell.
fn dynamic_bind(mdb: &Bind<'_>, systems: Option<&Systems>) -> (Vec<MDefCell>, Vec<MDefInfluence>) {
    let mut grid = vec![MDefCell { offset: 0, influences_num: 0 }; mdb.size3()];
    let by_vert: Vec<Vec<(usize, f32)>> = systems.map_or_else(Vec::new, |systems| {
        let one = |phi: &mut Vec<f32>, a: usize| {
            systems.solve(a, phi);
            phi.iter().copied().enumerate().filter(|&(_, phi)| phi >= MIN_INFLUENCE_DYNAMIC).collect()
        };
        (0..mdb.cage.positions.len()).into_par_iter().map_init(Vec::new, one).collect()
    });
    for &(a, _) in by_vert.iter().flatten() {
        if let Some(cell) = grid.get_mut(a) {
            cell.influences_num += 1;
        }
    }
    let mut total = 0;
    for cell in &mut grid {
        cell.offset = total;
        total += cell.influences_num;
    }
    let mut influences = vec![MDefInfluence { vertex: 0, weight: 0.0 }; at(total)];
    // The original puts each at the head of its cell's list, so the last vertex of the cage comes first.
    let mut next: Vec<usize> = grid.iter().map(|cell| at(cell.offset)).collect();
    for (vertex, of_vert) in by_vert.iter().enumerate().rev() {
        let vertex = i32::try_from(vertex).unwrap_or(-1);
        for &(a, weight) in of_vert {
            let Some(next) = next.get_mut(a) else { continue };
            if let Some(slot) = influences.get_mut(*next) {
                *slot = MDefInfluence { vertex, weight };
            }
            *next += 1;
        }
    }
    for cell in &grid {
        let start = at(cell.offset);
        let of_cell = influences.get_mut(start..start + at(cell.influences_num)).unwrap_or_default();
        let totweight = of_cell.iter().fold(0.0f32, |totweight, inf| totweight + inf.weight);
        if totweight > 0.0 {
            of_cell.iter_mut().for_each(|inf| inf.weight /= totweight);
        }
    }
    (grid, influences)
}

/// `ED_mesh_deform_bind_callback`: binds points to a cage. `cagemat` goes from the space of the points to the
/// cage's, `cage_to_world` from the cage's to the world. With what went wrong: a cage without a solution is bound
/// all the same, with nothing that moves.
#[must_use]
pub fn mesh_deform_bind(
    gridsize: i16,
    is_dynamic: bool,
    cage: &MeshData,
    vertexcos: &[Float3],
    cagemat: &Float4x4,
    cage_to_world: &Float4x4,
) -> (MeshDeformBound, Option<&'static str>) {
    let vertexcos: Vec<Float3> = vertexcos.iter().map(|&co| cagemat.transform_point(co)).collect();
    let (mdb, inside) = setup(gridsize, cage, &vertexcos);
    let (systems, error) = match Systems::new(&mdb, cage.positions.len()) {
        Ok(systems) => (systems, None),
        Err(()) => (None, Some("Failed to find bind solution (increase precision?)")),
    };
    let mut bind = MeshDeformBind {
        // Bound in world space.
        cagecos: cage.positions.iter().map(|&co| cage_to_world.transform_point(co)).collect(),
        ..MeshDeformBind::default()
    };
    let mut grid = None;
    if is_dynamic {
        (bind.dyngrid, bind.dyninfluences) = dynamic_bind(&mdb, systems.as_ref());
        bind.dynverts = inside.into_iter().map(i32::from).collect();
        grid = Some(MeshDeformGrid { size: mdb.size, cellmin: mdb.min, cellwidth: mdb.width[0] });
    } else {
        (bind.offsets, bind.influences) = static_bind(&mdb, systems.as_ref(), &vertexcos, &inside);
    }
    let bound = MeshDeformBound { bind: Arc::new(bind), verts_num: vertexcos.len(), bindmat: cage_to_world.0, grid };
    (bound, error)
}

#[cfg(test)]
#[allow(clippy::indexing_slicing, clippy::needless_range_loop)]
mod tests {
    use super::*;

    /// A box of six faces around the middle, `half` in each direction.
    fn cage(half: f32) -> MeshData {
        let positions = (0..8).map(|i| [0, 1, 2].map(|k| if i >> k & 1 != 0 { half } else { -half })).collect();
        let mut mesh = MeshData { positions, face_offsets: vec![0, 4, 8, 12, 16, 20, 24], ..MeshData::default() };
        mesh.corner_verts = vec![0, 2, 3, 1, 4, 5, 7, 6, 0, 1, 5, 4, 2, 6, 7, 3, 0, 4, 6, 2, 1, 3, 7, 5];
        mesh
    }

    /// The weights of a point are 1 together and, times the cage's vertices, about the point itself; one outside has
    /// none.
    #[test]
    fn harmonic_coordinates_give_the_point_back() {
        let cage = cage(1.0);
        let points = [[0.1, -0.2, 0.3], [0.6, 0.5, -0.7], [1.4, 0.0, 0.0]];
        let unit = Float4x4::from_scale([1.0; 3]);
        let (bound, error) = mesh_deform_bind(4, false, &cage, &points, &unit, &unit);
        assert_eq!(error, None);
        let bind = &bound.bind;
        assert_eq!(bind.offsets, [0, 8, 16, 16]);
        for (point, all) in points.iter().zip(bind.influences.chunks(8)) {
            assert!((all.iter().map(|i| i.weight).sum::<f32>() - 1.0).abs() < 1e-5);
            for k in 0..3 {
                let co: f32 = all.iter().map(|i| i.weight * cage.positions[at(i.vertex)][k]).sum();
                assert!((co - point[k]).abs() < 0.05, "{co} instead of {}", point[k]);
            }
        }
    }

    /// How long a bind takes: a ring of 128 vertices around 10,000 points (`tools/meshdeform_times.py` has Blender's).
    /// `cargo test --release -p rustblender-modifiers --lib times_of -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement"]
    fn times_of_a_bind() {
        let (around, across) = (16i32, 8i32);
        let mut cage = MeshData { face_offsets: vec![0], ..MeshData::default() };
        for (i, j) in (0..around).flat_map(|i| (0..across).map(move |j| (i, j))) {
            let (a, b) = (i as f32 * std::f32::consts::TAU / 16.0, j as f32 * std::f32::consts::TAU / 8.0);
            let r = 2.0 + 0.8 * b.cos();
            cage.positions.push([r * a.cos(), r * a.sin(), 0.8 * b.sin()]);
            let vert = |i: i32, j: i32| (i % around) * across + j % across;
            cage.corner_verts.extend([vert(i, j), vert(i + 1, j), vert(i + 1, j + 1), vert(i, j + 1)]);
            cage.face_offsets.push(cage.corner_verts.len() as i32);
        }
        let points: Vec<Float3> =
            (0..10_000).map(|i| [i % 100, i / 100].map(|k| k as f32 * 0.056 - 2.8)).map(|[x, y]| [x, y, 0.1]).collect();
        let unit = Float4x4::from_scale([1.0; 3]);
        for (precision, is_dynamic) in [(4, false), (5, false), (5, true), (6, false)] {
            let start = std::time::Instant::now();
            let (bound, _) = mesh_deform_bind(precision, is_dynamic, &cage, &points, &unit, &unit);
            let influences = bound.bind.influences.len() + bound.bind.dyninfluences.len();
            println!(
                "precision {precision}, dynamic {is_dynamic}: {:.3} s, {influences}",
                start.elapsed().as_secs_f32()
            );
        }
    }
}
