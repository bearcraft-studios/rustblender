// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/object_update.cc and object.cc (v5.3.1): the
// transforms of objects, alone and under their parents.

//! Where objects are: their own location, rotation and scale as a matrix, the space their parent
//! puts them in, and the steps of evaluating both.

use crate::dna_enums::*;
use crate::object_runtime::{EvalData, ObjectRuntime};
use blenlib::math_rotation::{axis_angle_to_mat3, eulo_to_mat3, normalize_qt, quat_to_mat3, tri_to_quat};
use blenlib::math_vector::mid3;
use blenlib::{Float3x3, Float4x4, add_v3, mul_v3_v3};

/// `ROT_MODE_AXISANGLE`.
const ROT_MODE_AXISANGLE: i16 = -1;

/// `BKE_object_rot_to_mat3`, with the delta rotation.
#[must_use]
pub fn object_rot_to_mat3(ob: &dna::Object) -> Float3x3 {
    let (rmat, dmat) = if ob.rotmode > 0 {
        // Euler rotations, with the order.
        let order = i32::from(ob.rotmode);
        (eulo_to_mat3(ob.rot, order), eulo_to_mat3(ob.drot, order))
    } else if ob.rotmode == ROT_MODE_AXISANGLE {
        (axis_angle_to_mat3(ob.rotAxis, ob.rotAngle), axis_angle_to_mat3(ob.drotAxis, ob.drotAngle))
    } else {
        // Quaternions are normalised, or they scale and shear.
        (quat_to_mat3(normalize_qt(ob.quat)), quat_to_mat3(normalize_qt(ob.dquat)))
    };
    dmat.mul(&rmat)
}

/// `BKE_object_to_mat4`: the transform without the parent.
#[must_use]
pub fn object_to_mat4(ob: &dna::Object) -> Float4x4 {
    let smat = Float3x3::from_scale(mul_v3_v3(ob.scale, ob.dscale));
    object_rot_to_mat3(ob).mul(&smat).to_4x4().with_location(add_v3(ob.loc, ob.dloc))
}

/// `ob_parvert3`: the space of the triangle between three vertices.
fn parent_triangle(ob: &dna::Object, data: Option<&dyn EvalData>, use_evaluated_indices: bool) -> Float4x4 {
    let [a, b, c] = [ob.par1, ob.par2, ob.par3]
        .map(|nr| data.and_then(|d| d.parent_vertex(nr, use_evaluated_indices)).unwrap_or_default());
    quat_to_mat3(tri_to_quat(a, b, c)).to_4x4().with_location(mid3(a, b, c))
}

/// `BKE_object_get_parent_matrix`: the space that the parent `par` puts `ob` in.
#[must_use]
pub fn object_get_parent_matrix(ob: &dna::Object, par: &dna::Object, par_runtime: &ObjectRuntime) -> Float4x4 {
    let use_evaluated_indices = i32::from(ob.transflag) & OB_PARENT_USE_FINAL_INDICES == 0;
    let world = &par_runtime.object_to_world;
    let data = par_runtime.data_eval.as_deref();
    match i32::from(ob.partype) & PARTYPE {
        PAROBJECT => {
            let on_curve =
                if i32::from(par.r#type) == OB_CURVES_LEGACY { data.and_then(|d| d.parent_curve(ob)) } else { None };
            on_curve.map_or(*world, |m| world.mul(&m))
        }
        PARBONE => {
            let bone = if i32::from(par.r#type) == OB_ARMATURE { data.and_then(|d| d.parent_bone(ob)) } else { None };
            world.mul(&bone.unwrap_or(Float4x4::IDENTITY))
        }
        PARVERT1 => {
            let vec = data.and_then(|d| d.parent_vertex(ob.par1, use_evaluated_indices)).unwrap_or_default();
            Float4x4::IDENTITY.with_location(world.transform_point(vec))
        }
        PARVERT3 => {
            // `OB_TYPE_SUPPORT_PARVERT`.
            let has_verts = matches!(i32::from(par.r#type), OB_MESH | OB_SURF | OB_CURVES_LEGACY | OB_LATTICE);
            let tmat = if has_verts { parent_triangle(ob, data, use_evaluated_indices) } else { Float4x4::IDENTITY };
            world.mul(&tmat)
        }
        // `PARSKEL`.
        _ => *world,
    }
}

/// `BKE_object_eval_local_transform`.
pub fn object_eval_local_transform(ob: &dna::Object, runtime: &mut ObjectRuntime) {
    runtime.object_to_world = object_to_mat4(ob);
}

/// `BKE_object_eval_parent`: puts the object, at its own transform now, under its parent.
pub fn object_eval_parent(
    ob: &dna::Object,
    runtime: &mut ObjectRuntime,
    par: &dna::Object,
    par_runtime: &ObjectRuntime,
) {
    let totmat = object_get_parent_matrix(ob, par, par_runtime);
    let tmat = totmat.mul(&Float4x4(ob.parentinv));
    runtime.object_to_world = tmat.mul(&runtime.object_to_world);
    // Where the line to the parent starts.
    let origin = if i32::from(ob.partype) & PARTYPE == PARSKEL { &par_runtime.object_to_world } else { &totmat };
    runtime.parent_display_origin = origin.location();
}

/// `BKE_object_eval_transform_final`.
pub fn object_eval_transform_final(runtime: &mut ObjectRuntime, update_count: u64) {
    runtime.world_to_object = runtime.object_to_world.inverted_safe();
    runtime.is_negative_scale = runtime.object_to_world.is_negative();
    runtime.last_update_transform = update_count;
}

/// `BKE_object_sync_to_original`: what the active dependency graph found out, for the original.
pub fn object_sync_to_original(eval: &ObjectRuntime, orig: &mut ObjectRuntime) {
    orig.base_flag = eval.base_flag;
    orig.base_local_view_bits = eval.base_local_view_bits;
    orig.object_to_world = eval.object_to_world;
    orig.world_to_object = eval.world_to_object;
    orig.constinv = eval.constinv;
    orig.is_negative_scale = eval.is_negative_scale;
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::Zeroable;

    fn object() -> dna::Object {
        let mut ob = dna::Object::zeroed();
        ob.rotmode = 1;
        ob.scale = [1.0; 3];
        ob.dscale = [1.0; 3];
        ob.parentinv = Float4x4::IDENTITY.0;
        ob
    }

    #[test]
    fn children_follow_their_parent() {
        let mut par = object();
        par.loc = [1.0, 2.0, 3.0];
        par.rot = [0.0, 0.0, std::f32::consts::FRAC_PI_2];
        let mut par_rt = ObjectRuntime::default();
        object_eval_local_transform(&par, &mut par_rt);
        let mut ob = object();
        ob.loc = [1.0, 0.0, 0.0];
        let mut rt = ObjectRuntime::default();
        object_eval_local_transform(&ob, &mut rt);
        object_eval_parent(&ob, &mut rt, &par, &par_rt);
        object_eval_transform_final(&mut rt, 7);
        let at = rt.object_to_world.location();
        for (a, b) in at.iter().zip([1.0, 3.0, 3.0]) {
            assert!((a - b).abs() < 1e-6, "{at:?}");
        }
        assert_eq!(rt.parent_display_origin, [1.0, 2.0, 3.0]);
        assert!(!rt.is_negative_scale && rt.last_update_transform == 7);
        ob.scale[1] = -1.0;
        object_eval_local_transform(&ob, &mut rt);
        object_eval_transform_final(&mut rt, 8);
        assert!(rt.is_negative_scale);
    }
}
