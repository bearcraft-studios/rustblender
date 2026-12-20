// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/armature_deform.cc (v5.3.1). Meshes being edited are
// deformed with the same function once their weights are in a list.

//! Points deformed by the bones of a posed armature: by vertex groups with the names of bones, by
//! the distance to bones, with linear mixing or dual quaternions.

use crate::armature::{Armature, Bone, Pose, PoseChannel, bbone_deform_segment_index};
use crate::object_eval::{DeformVerts, defvert_find};
use crate::rig_enums::{
    ARM_DEF_ENVELOPE, ARM_DEF_INVERT_VGROUP, ARM_DEF_QUATERNION, ARM_DEF_VGROUP, BONE_MULT_VG_ENV, BONE_NO_DEFORM,
};
use blenlib::math_rotation::DualQuat;
use blenlib::math_vector::mul_v3_fl;
use blenlib::math_vector_types::{dot, interpolate, length_squared, normalize_and_get_length};
use blenlib::{Float3, Float3x3, Float4x4, add_v3, sub_v3};
use dna::MDeformWeight;
use rayon::prelude::*;

/// `bone_envelope_falloff`.
fn envelope_falloff(distance_squared: f32, closest_radius: f32, falloff_distance: f32) -> f32 {
    if distance_squared < closest_radius * closest_radius {
        return 1.0;
    }
    // Zero influence beyond the falloff distance.
    let reach = closest_radius + falloff_distance;
    if falloff_distance == 0.0 || distance_squared >= reach * reach {
        return 0.0;
    }
    let dist_envelope = distance_squared.sqrt() - closest_radius;
    1.0 - (dist_envelope * dist_envelope) / (falloff_distance * falloff_distance)
}

/// `distfactor_to_bone`: how much of the envelope of a bone at rest reaches a point.
#[must_use]
pub fn distfactor_to_bone(position: Float3, bone: &Bone) -> f32 {
    let (head, tail) = (bone.arm_head, bone.arm_tail);
    let (bone_axis, bone_length) = normalize_and_get_length(sub_v3(tail, head));
    let height = dot(sub_v3(position, head), bone_axis);
    let from_head = length_squared(sub_v3(position, head));
    if height < 0.0 {
        return envelope_falloff(from_head, bone.rad_head, bone.dist);
    }
    if height > bone_length {
        return envelope_falloff(length_squared(sub_v3(tail, position)), bone.rad_tail, bone.dist);
    }
    let closest_radius = if bone_length == 0.0 {
        bone.rad_head
    } else {
        interpolate([bone.rad_head], [bone.rad_tail], height / bone_length)[0]
    };
    envelope_falloff(from_head - height * height, closest_radius, bone.dist)
}

/// The two ways to mix the transforms of several bones (`BoneDeformLinearMixer`,
/// `BoneDeformDualQuaternionMixer`).
enum Mixer {
    Linear { delta: Float3, deform: Float3x3 },
    DualQuaternion(DualQuat),
}

const ZERO: Float3x3 = Float3x3([[0.0; 3]; 3]);

impl Mixer {
    fn new(quaternion: bool) -> Mixer {
        if quaternion {
            Mixer::DualQuaternion(DualQuat::default())
        } else {
            Mixer::Linear { delta: [0.0; 3], deform: ZERO }
        }
    }

    /// Adds a transform, given both as a matrix and a dual quaternion.
    fn accumulate(&mut self, mat: &Float4x4, dq: &DualQuat, co: Float3, weight: f32, full: bool) {
        match self {
            Mixer::Linear { delta, deform } => {
                *delta = add_v3(*delta, mul_v3_fl(sub_v3(mat.transform_point(co), co), weight));
                if full {
                    *deform = deform.add(&mat.to_3x3().mul_fl(weight));
                }
            }
            Mixer::DualQuaternion(sum) => sum.add_weighted_pivot(dq, co, weight, full),
        }
    }

    /// The bone, or the two joints of a bendy bone next to the point. Returns the weight.
    fn add_bone(&mut self, bone: &Bone, c: &PoseChannel, co: Float3, weight: f32, full: bool) -> f32 {
        if weight == 0.0 {
            return 0.0;
        }
        match c.bbone.as_ref().filter(|b| bone.segments() > 1 && b.segments() == bone.segments()) {
            Some(cache) => {
                let (index, blend) = bbone_deform_segment_index(bone, cache, co);
                for (i, w) in [(index, weight * (1.0 - blend)), (index + 1, weight * blend)] {
                    if let (Some(mat), Some(dq)) = (cache.deform_mats.get(i + 1), cache.dual_quats.get(i)) {
                        self.accumulate(mat, dq, co, w, full);
                    }
                }
            }
            None => self.accumulate(&c.chan_mat, &c.deform_dual_quat, co, weight, full),
        }
        weight
    }

    /// The movement of the point, and the matrix of it.
    fn finalize(self, co: Float3, total: f32, armature_weight: f32) -> (Float3, Float3x3) {
        match self {
            Mixer::Linear { delta, deform } => {
                let scale = armature_weight / total;
                (mul_v3_fl(delta, scale), deform.mul_fl(scale))
            }
            Mixer::DualQuaternion(mut dq) => {
                dq.normalize(total);
                let (dco, dmat) = dq.transform_point(co);
                (mul_v3_fl(sub_v3(dco, co), armature_weight), dmat)
            }
        }
    }
}

/// What deforms: the armature with its pose, and how (`ArmatureDeformParams`).
pub struct ArmatureDeform<'a> {
    pub arm: &'a Armature,
    pub pose: &'a Pose,
    /// `eArmature_DeformFlag`.
    pub deformflag: i16,
    /// The channel for each vertex group.
    by_group: Vec<Option<usize>>,
    /// The group that masks the armature, if any.
    mask: Option<i32>,
    target_to_armature: Float4x4,
    armature_to_target: Float4x4,
}

impl<'a> ArmatureDeform<'a> {
    /// `get_armature_deform_params`. The two matrices are `object_to_world` of the armature and
    /// `world_to_object` of what is deformed, the groups those of the latter.
    #[must_use]
    pub fn new(
        (arm, pose): (&'a Armature, &'a Pose),
        armature_to_world: &Float4x4,
        world_to_target: &Float4x4,
        groups: &[String],
        deformflag: i16,
        mask_group: &str,
    ) -> ArmatureDeform<'a> {
        let armature_to_target = world_to_target.mul(armature_to_world);
        let by_group = groups.iter().map(|g| arm.find(g).filter(|&i| arm.bone(i).flag & BONE_NO_DEFORM == 0)).collect();
        ArmatureDeform {
            arm,
            pose,
            deformflag,
            by_group: if deformflag & ARM_DEF_VGROUP != 0 { by_group } else { Vec::new() },
            mask: groups.iter().position(|g| g == mask_group).and_then(|i| i32::try_from(i).ok()),
            target_to_armature: armature_to_target.inverted().unwrap_or(Float4x4::ZERO),
            armature_to_target,
        }
    }

    /// `armature_vert_task_with_mixer`: one point. `prev` is where it was before the modifiers that
    /// this one is mixed with (`vert_coords_prev`), `weights` its weights when it has any.
    fn vertex(
        &self,
        co: &mut Float3,
        prev: Option<Float3>,
        mat: Option<&mut Float3x3>,
        weights: Option<&[MDeformWeight]>,
    ) {
        let invert = self.deformflag & ARM_DEF_INVERT_VGROUP != 0;
        let (mut armature_weight, mut prevco_weight) = (1.0, 0.0);
        if let (Some(group), Some(weights)) = (self.mask, weights) {
            let mask = defvert_find(weights, group).unwrap_or(0.0);
            if prev.is_some() {
                prevco_weight = if invert { mask } else { 1.0 - mask };
                if prevco_weight == 1.0 {
                    return;
                }
            } else {
                armature_weight = if invert { 1.0 - mask } else { mask };
                if armature_weight == 0.0 {
                    return;
                }
            }
        }
        let full = mat.is_some();
        let mut mixer = Mixer::new(self.deformflag & ARM_DEF_QUATERNION != 0);
        // In the space of the armature.
        let mut p = self.target_to_armature.transform_point(prev.unwrap_or(*co));
        let (mut contrib, mut deformed) = (0.0f32, false);
        for dw in weights.unwrap_or(&[]) {
            let Some(i) = usize::try_from(dw.def_nr).ok().and_then(|g| *self.by_group.get(g)?) else { continue };
            let bone = self.arm.bone(i);
            let mut weight = dw.weight;
            if bone.flag & BONE_MULT_VG_ENV != 0 {
                weight *= distfactor_to_bone(p, bone);
            }
            contrib += mixer.add_bone(bone, self.pose.at(i), p, weight, full);
            deformed = true;
        }
        // Envelopes are only for points without any group of a bone.
        if !deformed && self.deformflag & ARM_DEF_ENVELOPE != 0 {
            for (bone, c) in self.arm.bones.iter().zip(&self.pose.channels) {
                if bone.flag & BONE_NO_DEFORM == 0 && bone.weight != 0.0 {
                    // `dist_bone_deform`.
                    let weight = distfactor_to_bone(p, bone) * bone.weight;
                    contrib += mixer.add_bone(bone, c, p, weight, full);
                }
            }
        }
        if contrib > 0.0001 {
            let (delta, deform) = mixer.finalize(p, contrib, armature_weight);
            p = add_v3(p, delta);
            if let Some(mat) = mat {
                let (there, back) = (self.target_to_armature.to_3x3(), self.armature_to_target.to_3x3());
                *mat = back.mul(&deform).mul(&there).mul(mat);
            }
        }
        let p = self.armature_to_target.transform_point(p);
        *co = if prev.is_some() { interpolate(p, *co, prevco_weight) } else { p };
    }

    /// `BKE_armature_deform_coords_with_mesh`, `_with_curves` and `_with_editmesh`: moves points,
    /// and turns their matrices for the normals of shape keys and the like.
    pub fn deform_coords(
        &self,
        coords: &mut [Float3],
        prev: Option<&[Float3]>,
        mats: Option<&mut [Float3x3]>,
        deform_verts: Option<&DeformVerts>,
    ) {
        const GRAIN: usize = 32;
        let weights = |i: usize| deform_verts.filter(|d| !d.is_empty() && i < d.len()).map(|d| d.vert(i));
        let prev = |i: usize| prev.and_then(|p| p.get(i)).copied();
        match mats {
            Some(mats) => coords
                .par_iter_mut()
                .zip(mats.par_iter_mut())
                .with_min_len(GRAIN)
                .enumerate()
                .for_each(|(i, (co, mat))| self.vertex(co, prev(i), Some(mat), weights(i))),
            None => coords
                .par_iter_mut()
                .with_min_len(GRAIN)
                .enumerate()
                .for_each(|(i, co)| self.vertex(co, prev(i), None, weights(i))),
        }
    }
}
