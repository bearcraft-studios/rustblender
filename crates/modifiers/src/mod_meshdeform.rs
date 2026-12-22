// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_meshdeform.cc (v5.3.1).

//! Moves a mesh with a cage around it, another mesh, that it was bound to.
//!
//! A bind gives every vertex how much it follows each vertex of the cage, or with a dynamic bind every cell of a grid
//! around the cage, so that the mesh may move inside. The original binds while the modifier is evaluated with
//! `bindfunc` set and writes into the modifier of the original object; here any `bindfunc` that isn't null asks for a
//! bind ([`crate::meshlaplacian`]), and it is a [`MeshDeformBound`] that whoever evaluates copies there
//! (`ModifierEvalContext::take_bound`). The bind of a stored modifier is given by the address of its `bindcagecos`
//! (`ModifierEvalContext::mesh_binds`). `BKE_modifier_mdef_compact_influences` is part of the bind. Not ported:
//! `blend_write`'s part for library overrides, the panel, and the weights of files from before 2.50
//! (`bindweights`, `bindcos`).

use crate::deform::VertexGroup;
use crate::dna_modifier_types::*;
use crate::mesh_build::at;
use crate::meshlaplacian::{cells_around, mesh_deform_bind};
use crate::modifier::{Bound, ModifierEvalContext};
use blenlib::math_matrix::{Float3x3, Float4x4};
use blenlib::math_vector::{add_v3, madd_v3_fl, mul_v3_fl, sub_v3};
use bmesh::bmesh_mesh_convert::MeshData;
pub use dna::{MDefCell, MDefInfluence};
use dna::{MeshDeformModifierData, str_of};
use rayon::prelude::*;
use std::sync::Arc;

type Float3 = [f32; 3];

/// The arrays of a bound modifier.
#[derive(Clone, Default)]
pub struct MeshDeformBind {
    /// `bindcagecos`: the cage when it was bound, in the world.
    pub cagecos: Vec<Float3>,
    /// `bindoffsets`: where the influences of each vertex start, and the end; empty for a dynamic bind.
    pub offsets: Vec<i32>,
    /// `bindinfluences`.
    pub influences: Vec<MDefInfluence>,
    /// `dyngrid`: the cells of a dynamic bind.
    pub dyngrid: Vec<MDefCell>,
    pub dyninfluences: Vec<MDefInfluence>,
    /// `dynverts`: which vertices were inside the cage.
    pub dynverts: Vec<i32>,
}

impl std::fmt::Debug for MeshDeformBind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let influences = self.influences.len() + self.dyninfluences.len();
        write!(f, "MeshDeformBind({} cage vertices, {influences} influences)", self.cagecos.len())
    }
}

/// The grid of a dynamic bind (`dyngridsize`, `dyncellmin`, `dyncellwidth`).
#[derive(Clone, Copy, Debug)]
pub struct MeshDeformGrid {
    pub size: i32,
    pub cellmin: Float3,
    pub cellwidth: f32,
}

/// What a bind writes into the original modifier.
#[derive(Clone, Debug)]
pub struct MeshDeformBound {
    pub bind: Arc<MeshDeformBind>,
    pub verts_num: usize,
    /// From the cage's space to the world.
    pub bindmat: [[f32; 4]; 4],
    /// `None` for a static bind, which leaves what is there.
    pub grid: Option<MeshDeformGrid>,
}

/// What the evaluated modifier keeps until it is copied from the original again.
#[derive(Debug, Default)]
pub struct MeshDeformCache {
    /// It was bound: the original takes `bindfunc` away after the evaluation it was set for.
    pub is_done: bool,
    /// The bind as it was read from the original, with its address there.
    pub bind: Option<(dna::Ptr, Arc<MeshDeformBind>)>,
}

/// `meshdeform_dynamic_bind`: where a point of the cage's space goes, and the weight that found.
fn dynamic_deform(mmd: &MeshDeformModifierData, bind: &MeshDeformBind, dco: &[Float3], vec: Float3) -> (Float3, f32) {
    let size = mmd.dyngridsize;
    let half = mmd.dyncellwidth * 0.5;
    let grid = |vec: f32, min: f32| (vec - min - half) / mmd.dyncellwidth;
    let [x, y, z] = vec;
    let [min_x, min_y, min_z] = mmd.dyncellmin;
    let gridvec = [grid(x, min_x), grid(y, min_y), grid(z, min_z)];
    let ivec = gridvec.map(|x| x as i32 as f32);
    let (mut co, mut totweight) = ([0.0f32; 3], 0.0f32);
    for ([x, y, z], weight) in cells_around(ivec, sub_v3(gridvec, ivec), size) {
        let a = i64::from(x) + i64::from(y) * i64::from(size) + i64::from(z) * i64::from(size) * i64::from(size);
        let Some(cell) = usize::try_from(a).ok().and_then(|a| bind.dyngrid.get(a)) else { continue };
        for inf in bind.dyninfluences.iter().skip(at(cell.offset)).take(at(cell.influences_num)) {
            let cageweight = weight * inf.weight;
            co = madd_v3_fl(co, dco.get(at(inf.vertex)).copied().unwrap_or_default(), cageweight);
            totweight += cageweight;
        }
    }
    (co, totweight)
}

/// The static part of `meshdeform_vert_task`.
fn static_deform(bind: &MeshDeformBind, dco: &[Float3], vertex: usize) -> (Float3, f32) {
    let offset = |i: usize| bind.offsets.get(i).map_or(0, |&o| at(o));
    let influences = bind.influences.get(offset(vertex)..offset(vertex + 1)).unwrap_or_default();
    influences.iter().fold(([0.0; 3], 0.0), |(co, totweight), inf| {
        let vert = dco.get(at(inf.vertex)).copied().unwrap_or_default();
        (madd_v3_fl(co, vert, inf.weight), totweight + inf.weight)
    })
}

/// `meshdeformModifier_do`.
fn mesh_deform_modifier_do(
    mmd: &MeshDeformModifierData,
    ctx: &ModifierEvalContext<'_>,
    mesh: &MeshData,
    vertex_cos: &mut [Float3],
) {
    let uid = mmd.modifier.persistent_uid;
    let is_done = || ctx.caches.borrow().mesh_deform.get(&uid).is_some_and(|c| c.is_done);
    if mmd.object.is_null() || (mmd.bindcagecos.is_null() && (mmd.bindfunc.is_null() || is_done())) {
        return;
    }
    let ob_target = ctx.object_at(mmd.object);
    let Some((ob_target, cage)) = ob_target.and_then(|ob| Some((ob, ob.mesh.as_deref()?))) else {
        return ctx.set_error("Cannot get mesh from cage object");
    };

    // Compute matrices to go in and out of cage object space.
    let imat = ob_target.object_to_world.inverted().unwrap_or(Float4x4::ZERO);
    let cagemat = imat.mul(&ctx.object.object_to_world);
    let cmat = Float4x4(mmd.bindmat).mul(&cagemat);
    let icagemat: Float3x3 = cmat.inverted().unwrap_or(Float4x4::ZERO).to_3x3();

    // Bind weights if needed.
    if mmd.bindcagecos.is_null() {
        if !ctx.graph_is_active {
            return ctx.set_error("Attempt to bind from inactive dependency graph");
        }
        let is_dynamic = mmd.flag & MOD_MDEF_DYNAMIC_BIND != 0;
        let world = &ob_target.object_to_world;
        let (bound, error) = mesh_deform_bind(mmd.gridsize, is_dynamic, cage, vertex_cos, &cagemat, world);
        if let Some(error) = error {
            ctx.set_error(error);
        }
        ctx.caches.borrow_mut().mesh_deform.entry(uid).or_default().is_done = true;
        // Nothing moves in the evaluation that binds.
        return ctx.set_bound(uid, Bound::Cage(bound));
    }
    let Some(bind) = ctx.mesh_binds.get(&mmd.bindcagecos) else {
        return ctx.set_error("not ported: the bind of the file is not given to the modifier");
    };

    // Verify we have compatible weights.
    let (verts_num, cage_verts_num) = (vertex_cos.len(), cage.positions.len());
    if usize::try_from(mmd.verts_num) != Ok(verts_num) {
        return ctx.set_error(format!("Vertices changed from {} to {verts_num}", mmd.verts_num));
    }
    if usize::try_from(mmd.cage_verts_num) != Ok(cage_verts_num) {
        return ctx.set_error(format!("Cage vertices changed from {} to {cage_verts_num}", mmd.cage_verts_num));
    }
    let is_dynamic = mmd.flag & MOD_MDEF_DYNAMIC_BIND != 0;
    // Arrays that are missing, as in a broken file, or after the kind of bind was changed by a script: the original
    // reads them all the same.
    let is_whole = if is_dynamic { bind.dynverts.len() == verts_num } else { bind.offsets.len() == verts_num + 1 };
    if !is_whole && verts_num != 0 {
        return ctx.set_error("Bind data missing");
    }

    // Setup deformation data: the difference of each cage vertex, with the binding transform, with its place in the
    // world when it was bound.
    let bindmat = Float4x4(mmd.bindmat);
    let dco: Vec<Float3> =
        cage.positions.iter().zip(&bind.cagecos).map(|(&co, &was)| sub_v3(bindmat.transform_point(co), was)).collect();
    let group = VertexGroup::find(mesh, &str_of(&mmd.defgrp_name), mmd.flag & MOD_MDEF_INVERT_VGROUP != 0);

    // Do deformation: `meshdeform_vert_task`.
    vertex_cos.par_iter_mut().enumerate().with_min_len(256).for_each(|(i, vertex_co)| {
        if is_dynamic && bind.dynverts.get(i).is_none_or(|&inside| inside == 0) {
            return;
        }
        let fac = group.map_or(1.0, |group| group.weight(i));
        if group.is_some() && fac <= 0.0 {
            return;
        }
        let (co, totweight) = if is_dynamic {
            // Transform coordinate into cage's local space.
            dynamic_deform(mmd, bind, &dco, cagemat.transform_point(*vertex_co))
        } else {
            static_deform(bind, &dco, i)
        };
        if totweight > 0.0 {
            *vertex_co = add_v3(*vertex_co, icagemat.mul_v3(mul_v3_fl(co, fac / totweight)));
        }
    });
}

/// `is_disabled`: without a cage that is a mesh.
#[must_use]
pub fn is_disabled(mmd: &MeshDeformModifierData, ctx: &ModifierEvalContext<'_>) -> bool {
    ctx.object_at(mmd.object).is_none_or(|ob| ob.mesh.is_none())
}

/// `deform_verts`.
pub fn deform_verts(
    mmd: &MeshDeformModifierData,
    ctx: &ModifierEvalContext<'_>,
    mesh: &MeshData,
    positions: &mut [Float3],
) {
    mesh_deform_modifier_do(mmd, ctx, mesh, positions);
}
