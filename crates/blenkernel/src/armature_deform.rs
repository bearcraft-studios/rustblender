// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/armature_deform.cc (v5.3.1). Meshes being edited are
// deformed with the same function once their weights are in a list.

//! Points deformed by the bones of a posed armature: by vertex groups with the names of bones, by
//! the distance to bones, with linear mixing or dual quaternions.

use crate::armature::{Armature, BBoneCache, Bone, Pose, PoseChannel, bbone_deform_segment_index};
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

/// The two ways to mix the transforms of several bones. With `FULL` the turn of each point is mixed
/// too, not only its place.
trait Mixer {
    fn new() -> Self;
    /// Adds a transform, given both as a matrix and a dual quaternion.
    fn accumulate(&mut self, mat: &Float4x4, dq: &DualQuat, co: Float3, weight: f32);
    /// The movement of the point, and the matrix of it.
    fn finalize(self, co: Float3, total: f32, armature_weight: f32) -> (Float3, Float3x3);
}

const ZERO: Float3x3 = Float3x3([[0.0; 3]; 3]);

/// `BoneDeformLinearMixer`. The fourth number of `delta` only fills the lane.
struct Linear<const FULL: bool> {
    delta: [f32; 4],
    deform: Float3x3,
}

impl<const FULL: bool> Mixer for Linear<FULL> {
    fn new() -> Self {
        Linear { delta: [0.0; 4], deform: ZERO }
    }

    #[inline]
    fn accumulate(&mut self, mat: &Float4x4, _dq: &DualQuat, [x, y, z]: Float3, weight: f32) {
        let Float4x4([a, b, c, d]) = mat;
        let moved = [
            x * a[0] + y * b[0] + c[0] * z + d[0],
            x * a[1] + y * b[1] + c[1] * z + d[1],
            x * a[2] + y * b[2] + c[2] * z + d[2],
            x * a[3] + y * b[3] + c[3] * z + d[3],
        ];
        let s = self.delta;
        self.delta = [
            s[0] + (moved[0] - x) * weight,
            s[1] + (moved[1] - y) * weight,
            s[2] + (moved[2] - z) * weight,
            s[3] + (moved[3] - 0.0) * weight,
        ];
        if FULL {
            self.deform = self.deform.add(&mat.to_3x3().mul_fl(weight));
        }
    }

    fn finalize(self, _co: Float3, total: f32, armature_weight: f32) -> (Float3, Float3x3) {
        let scale = armature_weight / total;
        let [x, y, z, _] = self.delta;
        (mul_v3_fl([x, y, z], scale), if FULL { self.deform.mul_fl(scale) } else { ZERO })
    }
}

/// `BoneDeformDualQuaternionMixer`.
struct Dual<const FULL: bool>(DualQuat);

impl<const FULL: bool> Mixer for Dual<FULL> {
    fn new() -> Self {
        Dual(DualQuat::default())
    }

    #[inline]
    fn accumulate(&mut self, _mat: &Float4x4, dq: &DualQuat, co: Float3, weight: f32) {
        self.0.add_weighted_pivot(dq, co, weight, FULL);
    }

    fn finalize(mut self, co: Float3, total: f32, armature_weight: f32) -> (Float3, Float3x3) {
        self.0.normalize(total);
        let (dco, dmat) = self.0.transform_point(co);
        (mul_v3_fl(sub_v3(dco, co), armature_weight), dmat)
    }
}

/// What the loop over the points needs of a bone, close together.
struct DeformBone<'a> {
    mat: Float4x4,
    dual_quat: &'a DualQuat,
    bone: &'a Bone,
    /// Of a bendy bone.
    bendy: Option<&'a BBoneCache>,
    is_weight_times_envelope: bool,
}

impl<'a> DeformBone<'a> {
    fn new(bone: &'a Bone, c: &'a PoseChannel) -> DeformBone<'a> {
        DeformBone {
            mat: c.chan_mat,
            dual_quat: &c.deform_dual_quat,
            bone,
            bendy: c.bbone.as_deref().filter(|b| bone.segments() > 1 && b.segments() == bone.segments()),
            is_weight_times_envelope: bone.flag & BONE_MULT_VG_ENV != 0,
        }
    }

    /// The bone, or the two joints of a bendy bone next to the point. Returns the weight
    /// (`pchan_bone_deform`).
    #[inline]
    fn add_to(&self, mixer: &mut impl Mixer, co: Float3, weight: f32) -> f32 {
        if weight == 0.0 {
            return 0.0;
        }
        match self.bendy {
            Some(cache) => {
                let (index, blend) = bbone_deform_segment_index(self.bone, cache, co);
                for (i, w) in [(index, weight * (1.0 - blend)), (index + 1, weight * blend)] {
                    if let (Some(mat), Some(dq)) = (cache.deform_mats.get(i + 1), cache.dual_quats.get(i)) {
                        mixer.accumulate(mat, dq, co, w);
                    }
                }
            }
            None => mixer.accumulate(&self.mat, self.dual_quat, co, weight),
        }
        weight
    }
}

/// What deforms: the bones of an armature with their pose, and how (`ArmatureDeformParams`).
pub struct ArmatureDeform<'a> {
    /// `eArmature_DeformFlag`.
    deformflag: i16,
    /// The bone for each vertex group.
    by_group: Vec<Option<DeformBone<'a>>>,
    /// Those whose envelopes reach points without a group of a bone.
    envelopes: Vec<DeformBone<'a>>,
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
        let does_deform = |b: &Bone| b.flag & BONE_NO_DEFORM == 0;
        let of_group = |g: &String| {
            let i = arm.find(g).filter(|&i| does_deform(arm.bone(i)))?;
            Some(DeformBone::new(arm.bone(i), pose.at(i)))
        };
        let envelopes = arm
            .bones
            .iter()
            .enumerate()
            .map(|(i, b)| (b, pose.at(i)))
            .filter(|(b, _)| does_deform(b) && b.weight != 0.0);
        let uses = |flag| deformflag & flag != 0;
        ArmatureDeform {
            deformflag,
            by_group: if uses(ARM_DEF_VGROUP) { groups.iter().map(of_group).collect() } else { Vec::new() },
            envelopes: if uses(ARM_DEF_ENVELOPE) {
                envelopes.map(|(b, c)| DeformBone::new(b, c)).collect()
            } else {
                Vec::new()
            },
            mask: groups.iter().position(|g| g == mask_group).and_then(|i| i32::try_from(i).ok()),
            target_to_armature: armature_to_target.inverted().unwrap_or(Float4x4::ZERO),
            armature_to_target,
        }
    }

    /// `armature_vert_task_with_mixer`: one point. `prev` is where it was before the modifiers that
    /// this one is mixed with (`vert_coords_prev`), `weights` its weights in a mesh that has any.
    #[inline]
    fn vertex<M: Mixer>(
        &self,
        co: &mut Float3,
        prev: Option<Float3>,
        mat: Option<&mut Float3x3>,
        weights: Option<&[MDeformWeight]>,
    ) {
        let (mut armature_weight, mut prevco_weight) = (1.0, 0.0);
        if let (Some(group), Some(weights)) = (self.mask, weights) {
            let invert = self.deformflag & ARM_DEF_INVERT_VGROUP != 0;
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
        let mut mixer = M::new();
        // In the space of the armature.
        let mut p = self.target_to_armature.transform_point(prev.unwrap_or(*co));
        let (mut contrib, mut deformed) = (0.0f32, false);
        for dw in weights.unwrap_or(&[]) {
            let Some(Some(b)) = usize::try_from(dw.def_nr).ok().and_then(|g| self.by_group.get(g)) else { continue };
            let mut weight = dw.weight;
            if b.is_weight_times_envelope {
                weight *= distfactor_to_bone(p, b.bone);
            }
            contrib += b.add_to(&mut mixer, p, weight);
            deformed = true;
        }
        // Envelopes are only for points without any group of a bone.
        if !deformed {
            for b in &self.envelopes {
                // `dist_bone_deform`.
                let weight = distfactor_to_bone(p, b.bone) * b.bone.weight;
                contrib += b.add_to(&mut mixer, p, weight);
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
        match (mats, self.deformflag & ARM_DEF_QUATERNION != 0) {
            (Some(mats), false) => self.points::<Linear<true>>(coords, prev, Some(mats), deform_verts),
            (Some(mats), true) => self.points::<Dual<true>>(coords, prev, Some(mats), deform_verts),
            (None, false) => self.points::<Linear<false>>(coords, prev, None, deform_verts),
            (None, true) => self.points::<Dual<false>>(coords, prev, None, deform_verts),
        }
    }

    /// Points in pieces, on all threads (`armature_vert_task_with_dvert`).
    fn points<M: Mixer>(
        &self,
        coords: &mut [Float3],
        prev: Option<&[Float3]>,
        mats: Option<&mut [Float3x3]>,
        deform_verts: Option<&DeformVerts>,
    ) {
        const GRAIN: usize = 512;
        let piece = |n: usize, coords: &mut [Float3], mats: Option<&mut [Float3x3]>| {
            let start = n * GRAIN;
            let prev = |i: usize| prev.and_then(|p| p.get(start + i)).copied();
            let weights = |i: usize| deform_verts.filter(|d| start + i < d.len()).map(|d| d.vert(start + i));
            match mats {
                Some(mats) => coords
                    .iter_mut()
                    .zip(mats)
                    .enumerate()
                    .for_each(|(i, (co, mat))| self.vertex::<M>(co, prev(i), Some(mat), weights(i))),
                None => {
                    coords.iter_mut().enumerate().for_each(|(i, co)| self.vertex::<M>(co, prev(i), None, weights(i)));
                }
            }
        };
        let pieces = coords.par_chunks_mut(GRAIN);
        match mats {
            Some(mats) => {
                let mats = mats.par_chunks_mut(GRAIN);
                pieces.zip(mats).enumerate().for_each(|(n, (co, mats))| piece(n, co, Some(mats)));
            }
            None => pieces.enumerate().for_each(|(n, co)| piece(n, co, None)),
        }
    }
}
