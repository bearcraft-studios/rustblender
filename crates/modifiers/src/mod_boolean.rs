// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_boolean.cc (v5.3.1): `BMD_error_messages` and
// `non_float_boolean_mesh` for the `Exact` solver. Not ported (they answer with an error at the modifier,
// "not ported: ..."): the `Float` solver (`BMD_mesh_bm_create`, `BMD_mesh_intersection`, `get_quick_mesh`,
// on `BM_mesh_intersect`), the `Manifold` solver, the error messages of the manifold solver
// (`BooleanErrorType::NonManifold` and the others, which only that solver makes).

//! The Boolean modifier: the volume of the mesh with that of another object, or of the objects of a
//! collection, added, taken away or cut to what they share.

use crate::dna_modifier_types::*;
use crate::mesh_boolean::{BooleanOperand, mesh_boolean_mesh_arr};
use crate::modifier::{ModifierEvalContext, Object};
use blenlib::mesh_boolean::BoolOpType;
use bmesh::bmesh_mesh_convert::MeshData;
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
    ctx.set_error("not ported: the float solver of the boolean modifier (BM_mesh_intersect)");
    mesh
}
