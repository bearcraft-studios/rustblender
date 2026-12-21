// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_boolean.cc (v5.3.1): `BMD_error_messages`,
// `non_float_boolean_mesh` for the `Exact` solver, and the `Float` solver (`get_quick_mesh`, `BMD_mesh_bm_create`,
// `BMD_mesh_intersection` on `BM_mesh_intersect`). Not ported (they answer with an error at the modifier,
// "not ported: ..."): the `Manifold` solver, the error messages of the manifold solver
// (`BooleanErrorType::NonManifold` and the others, which only that solver makes). Not read: the debug options of
// the float solver (`bm_flag`), which the original reads only when Blender runs with `--debug`
// (`G.debug & G_DEBUG`); here it always runs as without.

//! The Boolean modifier: the volume of the mesh with that of another object, or of the objects of a
//! collection, added, taken away or cut to what they share.

use crate::dna_modifier_types::*;
use crate::mesh_boolean::{BooleanOperand, mesh_boolean_mesh_arr};
use crate::modifier::{ModifierEvalContext, Object};
use blenlib::math_matrix::Float4x4;
use blenlib::math_vector::normalize_v3;
use blenlib::mesh_boolean::BoolOpType;
use bmesh::bmesh_class::BMesh;
use bmesh::bmesh_intersect::BM_FACE_TAG;
use bmesh::bmesh_mesh_convert::{FromMeshParams, MeshData};
use dna::BooleanModifierData;

/// `is_disabled`.
#[must_use]
pub fn is_disabled(bmd: &BooleanModifierData, ctx: &ModifierEvalContext<'_>) -> bool {
    if bmd.flag & eBooleanModifierFlag_Object != 0 {
        return ctx.object_at(bmd.object).is_none_or(|o| o.mesh.is_none());
    }
    if bmd.flag & eBooleanModifierFlag_Collection != 0 {
        // The exact solver tolerates an empty collection.
        return bmd.collection.0 == 0 && bmd.solver != eBooleanModifierSolver_Mesh_Arr;
    }
    false
}

/// The objects of the collection of the modifier.
fn collection_objects<'a>(bmd: &BooleanModifierData, ctx: &'a ModifierEvalContext<'_>) -> &'a [dna::Ptr] {
    ctx.collections.get(&bmd.collection).map_or(&[], Vec::as_slice)
}

/// `BMD_error_messages`: whether the modifier gives back its input.
fn error_messages(bmd: &BooleanModifierData, ctx: &ModifierEvalContext<'_>) -> bool {
    let mut error_returns_result = false;
    let operand_collection = bmd.flag & eBooleanModifierFlag_Collection != 0;
    let use_exact = bmd.solver == eBooleanModifierSolver_Mesh_Arr;
    let use_manifold = bmd.solver == eBooleanModifierSolver_Manifold;
    if operand_collection && bmd.operation == eBooleanModifierOp_Intersect && !(use_exact || use_manifold) {
        ctx.set_error("Cannot execute, intersect only available using exact solver");
        error_returns_result = true;
    }
    if operand_collection {
        let objects = collection_objects(bmd, ctx);
        if !use_exact && objects.is_empty() {
            ctx.set_error("Cannot execute, non-exact solver and empty collection");
            error_returns_result = true;
        }
        if objects.iter().any(|&o| ctx.object_at(o).is_none_or(|o| o.mesh.is_none())) {
            ctx.set_error("Cannot execute, the selected collection contains non mesh objects");
            error_returns_result = true;
        }
    }
    error_returns_result
}

/// `BKE_object_material_remap_calc`: for each slot of `src` the slot of `dst` with the same material.
fn material_remap_calc(dst: &Object, src: &Object) -> Vec<i16> {
    let slot = |ob: &Object, i: usize| ob.materials.get(i).copied().flatten();
    let (dst_num, src_num) = (usize::try_from(dst.totcol).unwrap_or(0), usize::try_from(src.totcol).unwrap_or(0));
    // The first slot of each material.
    let mut by_material: Vec<(Option<u32>, usize)> = Vec::new();
    for i in 0..dst_num {
        if !by_material.iter().any(|(m, _)| *m == slot(dst, i)) {
            by_material.push((slot(dst, i), i));
        }
    }
    let mut remap: Vec<i16> = (0..src_num).map(|i| if i < dst_num { i as i16 } else { 0 }).collect();
    for i in 0..src_num {
        if i < dst_num && slot(src, i) == slot(dst, i) {
            continue;
        }
        if let Some(&(_, to)) = by_material.iter().find(|(m, _)| *m == slot(src, i))
            && let Some(r) = remap.get_mut(i)
        {
            *r = to as i16;
        }
    }
    remap
}

/// `get_material_remap_index_based`.
fn material_remap_index_based(dst: &Object, src: &Object) -> Vec<i16> {
    if src.totcol <= 0 { vec![0] } else { material_remap_calc(dst, src) }
}

/// `get_material_remap_transfer`: slots of the result, the material added if it isn't in it yet.
fn material_remap_transfer(object: &Object, mesh: &MeshData, materials: &mut Vec<Option<u32>>) -> Vec<i16> {
    (0..mesh.materials.len())
        .map(|i| {
            // `BKE_object_material_get_eval`: out of range counts as the last slot.
            let last = object.materials.len().checked_sub(1);
            let material = last.and_then(|last| object.materials.get(i.min(last)).copied().flatten());
            match material {
                Some(m) => {
                    let at = materials.iter().position(|x| *x == Some(m)).unwrap_or_else(|| {
                        materials.push(Some(m));
                        materials.len() - 1
                    });
                    at as i16
                }
                None => -1,
            }
        })
        .collect()
}

/// `non_float_boolean_mesh`.
fn non_float_boolean_mesh(bmd: &BooleanModifierData, ctx: &ModifierEvalContext<'_>, mesh: MeshData) -> MeshData {
    if bmd.flag & eBooleanModifierFlag_Object != 0 && bmd.object.0 == 0 {
        return mesh;
    }
    if bmd.solver != eBooleanModifierSolver_Mesh_Arr {
        ctx.set_error("not ported: the manifold solver of the boolean modifier");
        return mesh;
    }
    let world_to_object = ctx.object.object_to_world.inverted_safe();
    let transfer = bmd.material_mode == eBooleanModifierMaterialMode_Transfer;
    // The slots of the result, when the materials are transferred.
    let mut materials: Vec<Option<u32>> = Vec::new();
    if transfer {
        if mesh.materials.is_empty() {
            materials.push(None);
        } else {
            for m in &mesh.materials {
                if !materials.contains(m) {
                    materials.push(*m);
                }
            }
        }
    }
    let mut others: Vec<(&Object, std::sync::Arc<MeshData>)> = Vec::new();
    if bmd.flag & eBooleanModifierFlag_Object != 0 {
        let Some(ob) = ctx.object_at(bmd.object) else { return mesh };
        let Some(operand) = ob.mesh.clone() else { return mesh };
        others.push((ob, operand));
    } else if bmd.flag & eBooleanModifierFlag_Collection != 0 {
        for &ptr in collection_objects(bmd, ctx) {
            // The object itself is left out where it is in the collection.
            if let Some(ob) = ctx.object_at(ptr).filter(|&ob| !std::ptr::eq(ob, ctx.object))
                && let Some(operand) = ob.mesh.clone()
            {
                others.push((ob, operand));
            }
        }
    }
    let mut operands = vec![BooleanOperand {
        mesh: &mesh,
        transform: blenlib::math_matrix::Float4x4::IDENTITY,
        material_remap: Vec::new(),
    }];
    for (ob, operand) in &others {
        let material_remap = if transfer {
            material_remap_transfer(ob, operand, &mut materials)
        } else {
            material_remap_index_based(ctx.object, ob)
        };
        operands.push(BooleanOperand {
            mesh: operand,
            transform: world_to_object.mul(&ob.object_to_world),
            material_remap,
        });
    }
    let op = match bmd.operation {
        eBooleanModifierOp_Intersect => BoolOpType::Intersect,
        eBooleanModifierOp_Union => BoolOpType::Union,
        _ => BoolOpType::Difference,
    };
    let use_self = bmd.flag & eBooleanModifierFlag_Self != 0;
    let hole_tolerant = bmd.flag & eBooleanModifierFlag_HoleTolerant != 0;
    match mesh_boolean_mesh_arr(&operands, op, use_self, hole_tolerant) {
        Ok(Some(mut result)) => {
            if transfer {
                result.materials = materials;
            }
            result
        }
        // No mesh: the modifier stack goes on with an empty one (`modifier_modify_mesh_and_geometry_set`).
        Ok(None) => crate::mesh_build::new_for_eval(&mesh),
        Err(unported) => {
            ctx.set_error(unported);
            mesh.clone()
        }
    }
}

/// `modify_mesh`.
#[must_use]
pub fn modify_mesh(bmd: &BooleanModifierData, ctx: &ModifierEvalContext<'_>, mesh: MeshData) -> MeshData {
    if error_messages(bmd, ctx) {
        return mesh;
    }
    if bmd.solver != eBooleanModifierSolver_Float {
        return non_float_boolean_mesh(bmd, ctx, mesh);
    }
    let operation = bmd.operation;
    if bmd.flag & eBooleanModifierFlag_Object != 0 {
        let Some(operand_ob) = ctx.object_at(bmd.object) else { return mesh };
        let Some(mesh_operand) = operand_ob.mesh.clone() else { return mesh };
        if let Some(result) = get_quick_mesh(ctx.object, &mesh, operand_ob, &mesh_operand, operation) {
            return result;
        }
        let made = bmd_mesh_bm_create(&mesh, ctx.object, &mesh_operand, operand_ob).and_then(|(mut bm, is_flip)| {
            bmd_mesh_intersection(&mut bm, bmd, ctx, &mesh_operand, operand_ob, is_flip)?;
            Ok(crate::mesh_build::mesh_from_bmesh_for_eval(&mut bm, &mesh))
        });
        return match made {
            Ok(result) => result,
            Err(error) => {
                ctx.set_error(error);
                mesh
            }
        };
    }
    // The operands of the collection one after another, each on the result of those before.
    let mut result: Option<MeshData> = None;
    for &ptr in collection_objects(bmd, ctx) {
        let Some(operand_ob) = ctx.object_at(ptr).filter(|&ob| !std::ptr::eq(ob, ctx.object)) else { continue };
        let Some(mesh_operand) = operand_ob.mesh.clone() else { continue };
        let current = result.as_ref().unwrap_or(&mesh);
        let made = bmd_mesh_bm_create(current, ctx.object, &mesh_operand, operand_ob).and_then(|(mut bm, is_flip)| {
            bmd_mesh_intersection(&mut bm, bmd, ctx, &mesh_operand, operand_ob, is_flip)?;
            // The first result has the evaluated mesh's settings; the later ones are written into the result
            // (`BM_mesh_bm_to_me`), which keeps its own.
            Ok(crate::mesh_build::mesh_from_bmesh_for_eval(&mut bm, current))
        });
        match made {
            Ok(next) => result = Some(next),
            Err(error) => {
                ctx.set_error(error);
                return mesh;
            }
        }
    }
    result.unwrap_or(mesh)
}

/// `get_quick_mesh`: the result without a boolean when one of the meshes has no faces.
fn get_quick_mesh(
    ob_self: &Object,
    mesh_self: &MeshData,
    ob_operand: &Object,
    mesh_operand: &MeshData,
    operation: u8,
) -> Option<MeshData> {
    if mesh_self.faces_num() != 0 && mesh_operand.faces_num() != 0 {
        return None;
    }
    match operation {
        eBooleanModifierOp_Intersect => Some(MeshData::default()),
        eBooleanModifierOp_Union if mesh_self.faces_num() != 0 => Some(mesh_self.clone()),
        eBooleanModifierOp_Union => {
            // The operand in the space of this object.
            let mut result = mesh_operand.clone();
            let imat = ob_self.object_to_world.inverted().unwrap_or(Float4x4::ZERO);
            let omat = imat.mul(&ob_operand.object_to_world);
            for co in &mut result.positions {
                *co = omat.transform_point(*co);
            }
            Some(result)
        }
        eBooleanModifierOp_Difference => Some(mesh_self.clone()),
        _ => None,
    }
}

/// `BMD_mesh_bm_create`: a BMesh of the operand's elements and then the mesh's, with the operand turned inside out
/// when one of the two objects is mirrored; and whether it was.
fn bmd_mesh_bm_create(
    mesh: &MeshData,
    object: &Object,
    mesh_operand: &MeshData,
    operand_ob: &Object,
) -> Result<(BMesh, bool), &'static str> {
    let is_flip = object.object_to_world.is_negative() != operand_ob.object_to_world.is_negative();
    let mut bm = BMesh::default();
    // Keep the operand first, so its elements are at the start and can be told apart (`BMD_mesh_intersection`
    // counts them off).
    bm.copy_init_customdata_from_mesh_array(&[mesh, mesh_operand])?;
    let params = FromMeshParams { calc_face_normal: true, calc_vert_normal: true, add_key_index: false };
    // `BM_mesh_bm_from_me` takes any mesh; here a mesh whose arrays don't fit each other is refused.
    let refused = |_| "Cannot execute boolean operation";
    bm.from_mesh(mesh_operand, &params).map_err(refused)?;
    if is_flip {
        let faces: Vec<_> = bm.faces.ids().collect();
        for f in faces {
            bm.face_normal_flip_ex(f, true);
        }
    }
    bm.from_mesh(mesh, &params).map_err(refused)?;
    Ok((bm, is_flip))
}

/// `BMD_mesh_intersection`: moves the operand's elements into this object's space, tags its faces and gives them
/// this object's material slots, then cuts and keeps by `BM_mesh_intersect`.
fn bmd_mesh_intersection(
    bm: &mut BMesh,
    bmd: &BooleanModifierData,
    ctx: &ModifierEvalContext<'_>,
    mesh_operand: &MeshData,
    operand_ob: &Object,
    is_flip: bool,
) -> Result<(), &'static str> {
    let looptris = bm.calc_tessellation_beauty();
    // The operand's elements are the first of the BMesh; the original counts them off with `++i == end`, so an
    // operand without any would take all of them.
    let first_n = |n: usize| if n == 0 { usize::MAX } else { n };
    let imat = ctx.object.object_to_world.inverted().unwrap_or(Float4x4::ZERO);
    let omat = imat.mul(&operand_ob.object_to_world);
    let verts: Vec<_> = bm.verts.ids().take(first_n(mesh_operand.verts_num())).collect();
    for v in verts {
        bm.verts[v].co = omat.transform_point(bm.verts[v].co);
    }
    // We need face normals because of `BM_face_split_edgenet` (the operand's are in its own space).
    let nmat3 = omat.to_3x3();
    // `invert_m3` leaves the adjoint where the determinant is zero.
    let mut nmat = nmat3.inverted().unwrap_or_else(|| nmat3.adjoint());
    if is_flip {
        nmat = nmat.negated();
    }
    let totcol = operand_ob.totcol;
    let material_remap = material_remap_calc(ctx.object, operand_ob);
    let faces: Vec<_> = bm.faces.ids().take(first_n(mesh_operand.faces_num())).collect();
    for f in faces {
        let face = &mut bm.faces[f];
        face.no = normalize_v3(nmat.mul_transposed_v3(face.no)).0;
        face.enable(BM_FACE_TAG);
        face.mat_nr = if i32::from(face.mat_nr) < totcol {
            usize::try_from(face.mat_nr).ok().and_then(|i| material_remap.get(i)).copied().unwrap_or(0)
        } else {
            0
        };
    }
    // `use_separate`, `use_dissolve` and `use_island_connect` as without `--debug`.
    let (use_separate, use_dissolve, use_island_connect) = (false, true, true);
    // `bm_face_isect_pair`.
    let test_fn = |bm: &BMesh, f| i32::from(bm.faces[f].test(BM_FACE_TAG));
    bm.mesh_intersect(
        &looptris,
        &test_fn,
        false,
        use_separate,
        use_dissolve,
        use_island_connect,
        false,
        false,
        i32::from(bmd.operation),
        bmd.double_threshold,
    )?;
    Ok(())
}
