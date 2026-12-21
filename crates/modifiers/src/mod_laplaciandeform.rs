// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_laplaciandeform.cc (v5.3.1).

//! Moves a mesh by a few of its vertices, the anchors, and keeps the details of the rest (Laplacian surface editing).
//!
//! What the original keeps in the evaluated modifier (`cache_system`, `vertexco`, `verts_num`, the bind flag it
//! takes off) is a [`LaplacianDeformCache`] here, which lives as long as that copy of the modifier does
//! (`ModifierEvalContext::caches`). Not ported: `blend_write` / `blend_read` (the file side) and the panel; the
//! operator that binds copies the points to the original modifier itself (`laplaciandeform_bind_exec`), and finds
//! them in `ModifierEvalContext::take_bound_coords`.

use crate::deform::VertexGroup;
use crate::dna_modifier_types::*;
use crate::mesh_build::at;
use crate::modifier::ModifierEvalContext;
use blenkernel::mesh_normals::face_normals;
use blenkernel::mesh_tessellate::corner_tris;
use blenlib::linear_solver::LinearSolver;
use blenlib::math_geom::{cotangent_tri_weight_v3, normal_tri_v3};
use blenlib::math_vector::{cross_v3, dot_v3, len_squared_v3, mul_v3_fl, normalize_v3, sub_v3};
use bmesh::bmesh_mesh_convert::MeshData;
use dna::{LaplacianDeformModifierData, str_of};

type Float3 = [f32; 3];

/// What `isSystemDifferent` finds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SystemChange {
    /// `LAPDEFORM_SYSTEM_NOT_CHANGE`
    NotChange,
    /// `LAPDEFORM_SYSTEM_ONLY_CHANGE_ANCHORS`
    OnlyChangeAnchors,
    /// `LAPDEFORM_SYSTEM_ONLY_CHANGE_GROUP`
    OnlyChangeGroup,
    /// `LAPDEFORM_SYSTEM_CHANGE_VERTEXES`
    ChangeVertexes,
    /// `LAPDEFORM_SYSTEM_CHANGE_EDGES`
    ChangeEdges,
    /// `LAPDEFORM_SYSTEM_CHANGE_NOT_VALID_GROUP`
    ChangeNotValidGroup,
}

/// `MeshElemMap` for every vertex: the numbers of the elements around it.
#[derive(Clone, Debug, Default)]
struct RingMap {
    offsets: Vec<usize>,
    indices: Vec<usize>,
}

impl RingMap {
    /// From (vertex, element) pairs, in their order at each vertex.
    fn new(verts_num: usize, pairs: impl Iterator<Item = (usize, usize)> + Clone) -> Self {
        let pairs = pairs.filter(|(vert, _)| *vert < verts_num);
        let mut offsets = vec![0usize; verts_num + 1];
        for (vert, _) in pairs.clone() {
            if let Some(count) = offsets.get_mut(vert + 1) {
                *count += 1;
            }
        }
        let mut sum = 0;
        for offset in &mut offsets {
            sum += *offset;
            *offset = sum;
        }
        let mut next = offsets.clone();
        let mut indices = vec![0usize; sum];
        for (vert, element) in pairs {
            if let Some(place) = next.get_mut(vert) {
                if let Some(slot) = indices.get_mut(*place) {
                    *slot = element;
                }
                *place += 1;
            }
        }
        Self { offsets, indices }
    }

    fn of(&self, vert: usize) -> &[usize] {
        let offset = |i: usize| self.offsets.get(i).copied().unwrap_or(0);
        self.indices.get(offset(vert)..offset(vert + 1)).unwrap_or(&[])
    }
}

/// `LaplacianSystem`.
#[derive(Clone, Debug)]
struct LaplacianSystem {
    is_matrix_computed: bool,
    has_solution: bool,
    verts_num: usize,
    edges_num: usize,
    repeat: i32,
    /// Vertex Group name.
    anchor_grp_name: String,
    /// Original vertex coordinates.
    co: Vec<Float3>,
    /// Original vertex normal.
    no: Vec<Float3>,
    /// Differential Coordinates.
    delta: Vec<Float3>,
    /// The vertices of the triangles (`Mesh::corner_tris()`).
    tris: Vec<[usize; 3]>,
    /// Static vertex index list.
    index_anchors: Vec<usize>,
    /// Unit vectors of projected edges onto the plane orthogonal to n.
    unit_verts: Vec<usize>,
    /// System for solve general implicit rotations: `n + na` rows for `n` vertices and `na` anchors.
    context: LinearSolver,
    /// Map of faces per vertex.
    ringf_map: RingMap,
    /// Map of vertex per vertex.
    ringv_map: RingMap,
}

/// What stays in the evaluated modifier between two evaluations.
#[derive(Clone, Debug, Default)]
pub struct LaplacianDeformCache {
    /// `cache_system`
    system: Option<LaplacianSystem>,
    /// `vertexco`: the points it is bound to; `None` for no pointer.
    vertexco: Option<Vec<Float3>>,
    verts_num: i32,
    /// `flag &= ~MOD_LAPLACIANDEFORM_BIND`: a group that isn't there takes the evaluated modifier's flag off.
    is_unbound: bool,
}

fn get(co: &[Float3], i: usize) -> Float3 {
    co.get(i).copied().unwrap_or_default()
}

/// `createFaceRingMap`.
fn create_face_ring_map(verts_num: usize, tris: &[[usize; 3]]) -> RingMap {
    RingMap::new(verts_num, tris.iter().enumerate().flat_map(|(i, tri)| tri.iter().map(move |&v| (v, i))))
}

/// `createVertRingMap`.
fn create_vert_ring_map(verts_num: usize, edges: &[[i32; 2]]) -> RingMap {
    RingMap::new(verts_num, edges.iter().flat_map(|&[a, b]| [(at(a), at(b)), (at(b), at(a))]))
}

/// `initLaplacianMatrix`: the Laplacian matrix with cotangent weights and the differential coordinates of all
/// vertices of the mesh (`LV = d`): `Lij = sum(Wij)` for `i == j`, else `-Wij`; `di = Vi * sum(Wij) - sum(Wij * Vj)`.
fn init_laplacian_matrix(sys: &mut LaplacianSystem) {
    for &vidt in &sys.tris {
        let [a, b, c] = vidt;
        let no = normal_tri_v3(get(&sys.co, a), get(&sys.co, b), get(&sys.co, c));
        for v in vidt {
            if let Some(n) = sys.no.get_mut(v) {
                *n = [n[0] + no[0], n[1] + no[1], n[2] + no[2]];
            }
        }
        for idv in [[a, b, c], [b, c, a], [c, a, b]] {
            let [v1, v2, v3] = idv.map(|v| get(&sys.co, v));
            let w2 = cotangent_tri_weight_v3(v3, v1, v2);
            let w3 = cotangent_tri_weight_v3(v2, v3, v1);
            let [i0, i1, i2] = idv;
            if let Some(delta) = sys.delta.get_mut(i0) {
                for (((d, x1), x2), x3) in delta.iter_mut().zip(v1).zip(v2).zip(v3) {
                    *d += x1 * (w2 + w3);
                    *d -= x2 * w2;
                    *d -= x3 * w3;
                }
            }
            sys.context.matrix_add(i0, i1, f64::from(-w2));
            sys.context.matrix_add(i0, i2, f64::from(-w3));
            sys.context.matrix_add(i0, i0, f64::from(w2 + w3));
        }
    }
}

/// `computeImplictRotations`: for each vertex the neighbour whose edge is the flattest against its normal.
fn compute_implicit_rotations(sys: &mut LaplacianSystem) {
    for (i, (no, unit_vert)) in sys.no.iter_mut().zip(&mut sys.unit_verts).enumerate() {
        (*no, _) = normalize_v3(*no);
        let mut minj = 1_000_000.0f32;
        for &vid in sys.ringv_map.of(i) {
            let (vj, _) = normalize_v3(sub_v3(get(&sys.co, vid), get(&sys.co, i)));
            let mjt = dot_v3(vj, *no).abs();
            if mjt < minj {
                minj = mjt;
                *unit_vert = vid;
            }
        }
    }
}

/// The edge direction `uij` flattened against the normal `ni`, and the third axis `cross(ni, uij)`.
fn frame(ni: Float3, uij: Float3) -> (Float3, Float3) {
    let dun = mul_v3_fl(ni, dot_v3(uij, ni));
    let (uij, _) = normalize_v3(sub_v3(uij, dun));
    (uij, cross_v3(ni, uij))
}

/// The solver's place of a vertex.
fn variable(context: &LinearSolver, v: usize) -> Float3 {
    [0, 1, 2].map(|rhs| context.variable_get(rhs, v) as f32)
}

fn right_hand_side_add(context: &mut LinearSolver, row: usize, value: Float3) {
    for (rhs, x) in value.into_iter().enumerate() {
        context.right_hand_side_add(rhs, row, f64::from(x));
    }
}

/// `rotateDifferentialCoordinates`: the differential coordinates turned with the surface around each vertex.
fn rotate_differential_coordinates(sys: &mut LaplacianSystem) {
    for i in 0..sys.verts_num {
        let ni = get(&sys.no, i);
        let k = sys.unit_verts.get(i).copied().unwrap_or(0);
        let mut pj = get(&sys.co, k);
        let (uij, e2) = frame(ni, sub_v3(pj, get(&sys.co, i)));
        let di = get(&sys.delta, i);
        let alpha = dot_v3(ni, di);
        let beta = dot_v3(uij, di);
        let gamma = dot_v3(e2, di);

        let pi = variable(&sys.context, i);
        let mut ni = [0.0f32; 3];
        for &fi in sys.ringf_map.of(i) {
            let Some(&vin) = sys.tris.get(fi) else { continue };
            let vn = vin.map(|v| variable(&sys.context, v));
            for (v, co) in vin.into_iter().zip(vn) {
                if v == k {
                    pj = co;
                }
            }
            let [a, b, c] = vn;
            let fni = normal_tri_v3(a, b, c);
            ni = [ni[0] + fni[0], ni[1] + fni[1], ni[2] + fni[2]];
        }
        (ni, _) = normalize_v3(ni);
        let (uij, e2) = frame(ni, sub_v3(pj, pi));
        let fni = [
            alpha * ni[0] + beta * uij[0] + gamma * e2[0],
            alpha * ni[1] + beta * uij[1] + gamma * e2[1],
            alpha * ni[2] + beta * uij[2] + gamma * e2[2],
        ];
        right_hand_side_add(&mut sys.context, i, if len_squared_v3(fni) > f32::EPSILON { fni } else { di });
    }
}

/// The rows of the anchors on the right-hand side: where the modifiers before this one moved them.
fn add_anchors(sys: &mut LaplacianSystem, vertex_cos: &[Float3]) {
    for (i, &vid) in sys.index_anchors.iter().enumerate() {
        right_hand_side_add(&mut sys.context, sys.verts_num + i, get(vertex_cos, vid));
    }
}

/// `laplacianDeformPreview`. The original has its second half twice, for a matrix just made and for one that was
/// there; only the matrix differs, and the solver leaves out what is added to one that is solved.
fn laplacian_deform_preview(sys: &mut LaplacianSystem, vertex_cos: &mut [Float3]) {
    let n = sys.verts_num;
    if !sys.is_matrix_computed {
        sys.is_matrix_computed = true;
        for (i, co) in sys.co.iter().enumerate() {
            for (rhs, &x) in co.iter().enumerate() {
                sys.context.variable_set(rhs, i, f64::from(x));
            }
        }
        for &vid in &sys.index_anchors {
            for (rhs, x) in get(vertex_cos, vid).into_iter().enumerate() {
                sys.context.variable_set(rhs, vid, f64::from(x));
            }
        }
        init_laplacian_matrix(sys);
        compute_implicit_rotations(sys);
    } else if !sys.has_solution {
        return;
    }

    for (i, &delta) in sys.delta.iter().enumerate() {
        right_hand_side_add(&mut sys.context, i, delta);
    }
    add_anchors(sys, vertex_cos);
    for (i, &vid) in sys.index_anchors.iter().enumerate() {
        sys.context.matrix_add(n + i, vid, 1.0);
    }
    sys.has_solution = sys.context.solve();
    // `for (j = 1; j <= sys->repeat; j++)`
    for _ in 0..sys.repeat {
        if !sys.has_solution {
            break;
        }
        rotate_differential_coordinates(sys);
        add_anchors(sys, vertex_cos);
        sys.has_solution = sys.context.solve();
    }
    if sys.has_solution {
        for (vid, co) in vertex_cos.iter_mut().enumerate() {
            *co = variable(&sys.context, vid);
        }
    }
}

/// The group of the anchors; `None` where `isValidVertexGroup` is false.
fn anchor_group<'a>(lmd: &LaplacianDeformModifierData, mesh: &'a MeshData) -> Option<VertexGroup<'a>> {
    VertexGroup::find(mesh, &str_of(&lmd.anchor_grp_name), lmd.flag & MOD_LAPLACIANDEFORM_INVERT_VGROUP != 0)
}

/// `initSystem`: binds to `vertex_cos`. Nothing happens without the group.
fn init_system(
    lmd: &LaplacianDeformModifierData,
    cache: &mut LaplacianDeformCache,
    mesh: &MeshData,
    vertex_cos: &[Float3],
) {
    let Some(group) = anchor_group(lmd, mesh) else { return };
    let verts_num = vertex_cos.len();
    let index_anchors: Vec<usize> = (0..verts_num).filter(|&i| group.weight(i) > 0.0).collect();
    let view = mesh.as_mesh();
    let corner_vert = |corner: u32| mesh.corner_verts.get(corner as usize).map_or(usize::MAX, |&v| at(v));
    let tris: Vec<[usize; 3]> =
        corner_tris(&view, &face_normals(&view)).into_iter().map(|tri| tri.map(corner_vert)).collect();
    cache.vertexco = Some(vertex_cos.to_vec());
    cache.verts_num = i32::try_from(verts_num).unwrap_or(i32::MAX);
    cache.system = Some(LaplacianSystem {
        is_matrix_computed: false,
        has_solution: false,
        verts_num,
        edges_num: mesh.edges.len(),
        repeat: lmd.repeat,
        anchor_grp_name: str_of(&lmd.anchor_grp_name).into_owned(),
        co: vertex_cos.to_vec(),
        no: vec![[0.0; 3]; verts_num],
        delta: vec![[0.0; 3]; verts_num],
        unit_verts: vec![0; verts_num],
        context: LinearSolver::new_least_squares(verts_num + index_anchors.len(), verts_num, 3),
        ringf_map: create_face_ring_map(verts_num, &tris),
        ringv_map: create_vert_ring_map(verts_num, &mesh.edges),
        tris,
        index_anchors,
    });
}

/// `isSystemDifferent`.
fn is_system_different(
    lmd: &LaplacianDeformModifierData,
    sys: &LaplacianSystem,
    mesh: &MeshData,
    verts_num: usize,
) -> SystemChange {
    if sys.verts_num != verts_num {
        return SystemChange::ChangeVertexes;
    }
    if sys.edges_num != mesh.edges.len() {
        return SystemChange::ChangeEdges;
    }
    if str_of(&lmd.anchor_grp_name) != sys.anchor_grp_name {
        return SystemChange::OnlyChangeGroup;
    }
    let Some(group) = anchor_group(lmd, mesh) else { return SystemChange::ChangeNotValidGroup };
    if sys.index_anchors.len() != (0..verts_num).filter(|&i| group.weight(i) > 0.0).count() {
        return SystemChange::OnlyChangeAnchors;
    }
    SystemChange::NotChange
}

/// `LaplacianDeformModifier_do`.
fn laplacian_deform_modifier_do(
    lmd: &LaplacianDeformModifierData,
    cache: &mut LaplacianDeformCache,
    ctx: &ModifierEvalContext<'_>,
    mesh: &MeshData,
    vertex_cos: &mut [Float3],
) {
    let verts_num = vertex_cos.len();
    if lmd.flag & MOD_LAPLACIANDEFORM_BIND == 0 || cache.is_unbound {
        *cache = LaplacianDeformCache { is_unbound: cache.is_unbound, ..LaplacianDeformCache::default() };
        return;
    }
    let not_valid = |name: &str| ctx.set_error(format!("Vertex group '{name}' is not valid, or maybe empty"));

    if let Some(sys) = &mut cache.system {
        match is_system_different(lmd, sys, mesh, verts_num) {
            SystemChange::NotChange => {
                sys.repeat = lmd.repeat;
                laplacian_deform_preview(sys, vertex_cos);
            }
            SystemChange::OnlyChangeAnchors | SystemChange::OnlyChangeGroup => {
                let file_vertex_cos = cache.vertexco.take().unwrap_or_default();
                *cache = LaplacianDeformCache::default();
                init_system(lmd, cache, mesh, &file_vertex_cos);
                if let Some(sys) = &mut cache.system {
                    laplacian_deform_preview(sys, vertex_cos);
                }
            }
            SystemChange::ChangeVertexes => {
                ctx.set_error(format!("Vertices changed from {} to {verts_num}", cache.verts_num));
            }
            SystemChange::ChangeEdges => {
                ctx.set_error(format!("Edges changed from {} to {}", sys.edges_num, mesh.edges.len()));
            }
            SystemChange::ChangeNotValidGroup => not_valid(&sys.anchor_grp_name),
        }
    } else if anchor_group(lmd, mesh).is_none() {
        not_valid(&str_of(&lmd.anchor_grp_name));
        cache.is_unbound = true;
    } else {
        if cache.verts_num > 0 && at(cache.verts_num) == verts_num {
            let Some(file_vertex_cos) = cache.vertexco.take() else {
                ctx.set_error("not ported: bind data of the file is not given to the modifier");
                return;
            };
            init_system(lmd, cache, mesh, &file_vertex_cos);
        } else {
            init_system(lmd, cache, mesh, vertex_cos);
            // For the operator, which gives them to the original modifier.
            ctx.set_bound_coords(lmd.modifier.persistent_uid, vertex_cos.to_vec());
        }
        if let Some(sys) = &mut cache.system {
            laplacian_deform_preview(sys, vertex_cos);
        }
    }
    if cache.system.as_ref().is_some_and(|sys| sys.is_matrix_computed && !sys.has_solution) {
        ctx.set_error("The system did not find a solution");
    }
}

/// `is_disabled`.
pub fn is_disabled(lmd: &LaplacianDeformModifierData) -> bool {
    lmd.anchor_grp_name[0] == 0
}

/// `deform_verts`.
pub fn deform_verts(
    lmd: &LaplacianDeformModifierData,
    ctx: &ModifierEvalContext<'_>,
    mesh: &MeshData,
    positions: &mut [[f32; 3]],
) {
    let uid = lmd.modifier.persistent_uid;
    let kept = ctx.caches.borrow_mut().laplacian_deform.remove(&uid);
    let mut cache = kept.unwrap_or_else(|| LaplacianDeformCache {
        vertexco: ctx.bind_coords.get(&lmd.vertexco).cloned(),
        verts_num: lmd.verts_num,
        ..LaplacianDeformCache::default()
    });
    laplacian_deform_modifier_do(lmd, &mut cache, ctx, mesh, positions);
    ctx.caches.borrow_mut().laplacian_deform.insert(uid, cache);
}
