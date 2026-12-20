// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/constraint.cc (v5.3.1): spaces, targets and every
// constraint except those that need movie clips (Follow Track, Camera Solver, Object Solver) or
// cache files (Transform Cache). The two matrix products at the end are from
// blenlib/intern/math_matrix_c.cc.

//! Constraints: what limits or copies the transforms of objects and bones.
//!
//! A stack of constraints works on a matrix in the world. Each one takes it into the space it is
//! set to, changes it there with the matrices of its targets in their space, and takes it back;
//! then it is mixed with what was there by the constraint's influence. Nothing but the matrix and
//! the few numbers a constraint stores at its first use are changed, so that one can be solved
//! while others are read.

use crate::action::Actions;
use crate::anim_enums::ROT_MODE_EUL;
use crate::anim_sys::{
    AnimCache, AnimatedData, MixMode, PropId, PropInfo, PropKind, PropSubType, evaluate_and_apply_action, resolve_path,
    write_to_prop,
};
use crate::armature::{
    Bone, PoseChannel, bbone_clamp_segment_index, bbone_deform_segment_index, inverted, normalized_ex,
};
use crate::armature_deform::distfactor_to_bone;
use crate::attribute_math::{Kind, Matrix, Quaternion};
use crate::attribute_storage::{AttrData, AttrDomain, AttrValues, Attribute, AttributeStorage};
use crate::fcurve::{calculate_fcurve, fcurve_is_empty};
use crate::fcurve_driver::{DriverContext, target_matrix_to_rot_channels};
use crate::id_read::IdReader;
use crate::mesh::Mesh;
use crate::mesh_attributes::{adapt_domain, domain_size, for_each_pair};
use crate::nla::is_eqf;
use crate::object::Object;
use crate::object_eval::{EvalMesh, EvalObject, EvalObjects, defvert_find};
use crate::rig_enums::*;
use blenlib::math_base::{clamp_f, interpf, max_ff, min_ff, safe_divide};
use blenlib::math_rotation::{
    DualQuat, axis_angle_normalized_to_mat3, compatible_eul, eulo_to_mat3, eulo_to_quat, mat3_normalized_to_quat,
    mat3_to_compatible_eulo, mat3_to_eulo, mat4_to_dquat, mat4_to_eulo, mat4_to_quat, normalize_qt, quat_apply_track,
    quat_to_axis_angle, quat_to_eulo, quat_to_mat3, rotate_eulo,
};
use blenlib::math_vector::{
    cross_v3, dot_v3, interp_v3, len_squared_v3, len_v3v3, madd_v3_fl, mul_v3_fl, mul_v3_v3, negate_v3, normalize_v3,
    project_v3,
};
use blenlib::math_vector_types::cross_high_precision;
use blenlib::{Float3, Float3x3, Float4x4, add_v3, sub_v3};
use dna::{DnaStruct, ListBase, Ptr, str_of};
use std::borrow::Cow;
use std::f64::consts::PI;

/// `bSplineIKConstraint` with the places of the joints along the curve.
#[derive(Clone)]
pub struct SplineIk {
    pub dna: dna::bSplineIKConstraint,
    pub points: Vec<f32>,
}

/// `bArmatureConstraint`.
#[derive(Clone)]
pub struct ArmatureConstraint {
    /// `eArmature_Flags`.
    pub flag: i32,
    pub targets: Vec<dna::bConstraintTarget>,
}

/// `bGeometryAttributeConstraint`.
#[derive(Clone)]
pub struct GeometryAttribute {
    pub dna: dna::bGeometryAttributeConstraint,
    pub attribute_name: String,
}

/// The settings of each type of constraint: the file's structs, or what is made from them.
#[derive(Clone)]
pub enum ConstraintData {
    ChildOf(Box<dna::bChildOfConstraint>),
    TrackTo(Box<dna::bTrackToConstraint>),
    Kinematic(Box<dna::bKinematicConstraint>),
    FollowPath(dna::bFollowPathConstraint),
    RotLimit(dna::bRotLimitConstraint),
    LocLimit(dna::bLocLimitConstraint),
    SizeLimit(dna::bSizeLimitConstraint),
    RotLike(Box<dna::bRotateLikeConstraint>),
    LocLike(Box<dna::bLocateLikeConstraint>),
    SizeLike(Box<dna::bSizeLikeConstraint>),
    Action(Box<dna::bActionConstraint>),
    LockTrack(Box<dna::bLockTrackConstraint>),
    DistLimit(Box<dna::bDistLimitConstraint>),
    StretchTo(Box<dna::bStretchToConstraint>),
    /// Floor.
    MinMax(Box<dna::bMinMaxConstraint>),
    ClampTo(dna::bClampToConstraint),
    Transform(Box<dna::bTransformConstraint>),
    Shrinkwrap(dna::bShrinkwrapConstraint),
    DampTrack(Box<dna::bDampTrackConstraint>),
    SplineIk(Box<SplineIk>),
    TransLike(Box<dna::bTransLikeConstraint>),
    SameVolume(dna::bSameVolumeConstraint),
    Pivot(Box<dna::bPivotConstraint>),
    Armature(Box<ArmatureConstraint>),
    GeometryAttribute(Box<GeometryAttribute>),
    /// One that isn't ported, with its type: it does nothing. **Seam:** movie clips and caches.
    Other(i16),
}

/// `bConstraint`.
#[derive(Clone)]
pub struct Constraint {
    pub name: String,
    /// `eBConstraint_Flags`.
    pub flag: i16,
    /// `eBConstraint_SpaceTypes`.
    pub ownspace: i8,
    pub tarspace: i8,
    /// What `CONSTRAINT_SPACE_CUSTOM` means.
    pub space_object: Ptr,
    pub space_subtarget: String,
    /// The influence.
    pub enforce: f32,
    /// The place along a target bone.
    pub headtail: f32,
    pub data: ConstraintData,
}

/// `BKE_constraint_blend_read_data`.
#[must_use]
pub fn constraints_read(r: &IdReader<'_>, list: ListBase) -> Vec<Constraint> {
    r.list::<dna::bConstraint>(list).iter().map(|(_, c)| Constraint::read(r, c)).collect()
}

impl Constraint {
    fn read(r: &IdReader<'_>, c: &dna::bConstraint) -> Constraint {
        fn boxed<T: DnaStruct>(
            r: &IdReader<'_>,
            p: Ptr,
            make: impl Fn(Box<T>) -> ConstraintData,
        ) -> Option<ConstraintData> {
            r.one::<T>(p).map(|d| make(Box::new(d)))
        }
        use ConstraintData as C;
        let p = c.data;
        let data = match c.r#type {
            CONSTRAINT_TYPE_CHILDOF => boxed(r, p, C::ChildOf),
            CONSTRAINT_TYPE_TRACKTO => boxed(r, p, C::TrackTo),
            CONSTRAINT_TYPE_KINEMATIC => r.one::<dna::bKinematicConstraint>(p).map(|mut d| {
                d.flag &= !CONSTRAINT_IK_AUTO;
                C::Kinematic(Box::new(d))
            }),
            CONSTRAINT_TYPE_FOLLOWPATH => r.one(p).map(C::FollowPath),
            CONSTRAINT_TYPE_ROTLIMIT => r.one(p).map(C::RotLimit),
            CONSTRAINT_TYPE_LOCLIMIT => r.one(p).map(C::LocLimit),
            CONSTRAINT_TYPE_SIZELIMIT => r.one(p).map(C::SizeLimit),
            CONSTRAINT_TYPE_ROTLIKE => boxed(r, p, C::RotLike),
            CONSTRAINT_TYPE_LOCLIKE => boxed(r, p, C::LocLike),
            CONSTRAINT_TYPE_SIZELIKE => boxed(r, p, C::SizeLike),
            CONSTRAINT_TYPE_ACTION => boxed(r, p, C::Action),
            CONSTRAINT_TYPE_LOCKTRACK => boxed(r, p, C::LockTrack),
            CONSTRAINT_TYPE_DISTLIMIT => boxed(r, p, C::DistLimit),
            CONSTRAINT_TYPE_STRETCHTO => boxed(r, p, C::StretchTo),
            CONSTRAINT_TYPE_MINMAX => boxed(r, p, C::MinMax),
            CONSTRAINT_TYPE_CLAMPTO => r.one(p).map(C::ClampTo),
            CONSTRAINT_TYPE_TRANSFORM => boxed(r, p, C::Transform),
            CONSTRAINT_TYPE_SHRINKWRAP => r.one(p).map(C::Shrinkwrap),
            CONSTRAINT_TYPE_DAMPTRACK => boxed(r, p, C::DampTrack),
            CONSTRAINT_TYPE_SPLINEIK => r.one::<dna::bSplineIKConstraint>(p).map(|mut d| {
                let points = r.array(d.points, i32::from(d.numpoints));
                d.chainlen = d.chainlen.clamp(0, 255);
                C::SplineIk(Box::new(SplineIk { dna: d, points }))
            }),
            CONSTRAINT_TYPE_TRANSLIKE => boxed(r, p, C::TransLike),
            CONSTRAINT_TYPE_SAMEVOL => r.one(p).map(C::SameVolume),
            CONSTRAINT_TYPE_PIVOT => boxed(r, p, C::Pivot),
            CONSTRAINT_TYPE_ARMATURE => r.one::<dna::bArmatureConstraint>(p).map(|d| {
                let targets = r.list::<dna::bConstraintTarget>(d.targets).into_iter().map(|(_, t)| t).collect();
                C::Armature(Box::new(ArmatureConstraint { flag: d.flag, targets }))
            }),
            CONSTRAINT_TYPE_GEOMETRY_ATTRIBUTE => r.one::<dna::bGeometryAttributeConstraint>(p).map(|d| {
                C::GeometryAttribute(Box::new(GeometryAttribute { attribute_name: r.string(d.attribute_name), dna: d }))
            }),
            _ => None,
        };
        Constraint {
            name: str_of(&c.name).into_owned(),
            flag: c.flag,
            ownspace: c.ownspace,
            tarspace: c.tarspace,
            space_object: c.space_object,
            space_subtarget: str_of(&c.space_subtarget).into_owned(),
            enforce: c.enforce,
            headtail: c.headtail,
            data: data.unwrap_or(C::Other(c.r#type)),
        }
    }

    /// `BKE_constraint_has_influence`.
    #[must_use]
    pub fn has_influence(&self) -> bool {
        if self.flag & CONSTRAINT_OFF != 0 || self.enforce == 0.0 {
            return false;
        }
        if self.flag & CONSTRAINT_DISABLE != 0 {
            // Only the kind of inverse kinematics that is made while moving bones goes on.
            return matches!(&self.data, ConstraintData::Kinematic(d)
                if d.flag & (CONSTRAINT_IK_AUTO | CONSTRAINT_IK_TEMP) != 0);
        }
        true
    }

    /// `is_custom_space_needed`.
    fn uses_custom_space(&self) -> bool {
        self.ownspace == CONSTRAINT_SPACE_CUSTOM || self.tarspace == CONSTRAINT_SPACE_CUSTOM
    }

    /// `BKE_constraint_targets_get`: what the constraint reads from, with the object of its custom
    /// space last.
    #[must_use]
    pub fn targets(&self) -> Vec<Target<'_>> {
        use ConstraintData as C;
        let space = self.tarspace;
        let one = |tar: Ptr, subtarget: &'_ [u8; 64]| vec![Target::new(tar, str_of(subtarget).into_owned(), space)];
        let no_sub = |tar: Ptr| vec![Target::new(tar, String::new(), space)];
        let mut targets: Vec<Target<'_>> = match &self.data {
            C::ChildOf(d) => one(d.tar, &d.subtarget),
            C::TrackTo(d) => one(d.tar, &d.subtarget),
            C::Kinematic(d) => {
                let mut t = one(d.tar, &d.subtarget);
                t.extend(one(d.poletar, &d.polesubtarget));
                t
            }
            C::FollowPath(d) => no_sub(d.tar),
            C::RotLike(d) => one(d.tar, &d.subtarget),
            C::LocLike(d) => one(d.tar, &d.subtarget),
            C::SizeLike(d) => one(d.tar, &d.subtarget),
            C::Action(d) => one(d.tar, &d.subtarget),
            C::LockTrack(d) => one(d.tar, &d.subtarget),
            C::DistLimit(d) => one(d.tar, &d.subtarget),
            C::StretchTo(d) => one(d.tar, &d.subtarget),
            C::MinMax(d) => one(d.tar, &d.subtarget),
            C::ClampTo(d) => no_sub(d.tar),
            C::Transform(d) => one(d.tar, &d.subtarget),
            C::Shrinkwrap(d) => no_sub(d.target),
            C::DampTrack(d) => one(d.tar, &d.subtarget),
            C::SplineIk(d) => no_sub(d.dna.tar),
            C::TransLike(d) => one(d.tar, &d.subtarget),
            C::Pivot(d) => one(d.tar, &d.subtarget),
            C::Armature(d) => d
                .targets
                .iter()
                .map(|t| Target { weight: t.weight, ..Target::new(t.tar, str_of(&t.subtarget).into_owned(), t.space) })
                .collect(),
            C::GeometryAttribute(d) => no_sub(d.dna.target),
            C::RotLimit(_) | C::LocLimit(_) | C::SizeLimit(_) | C::SameVolume(_) | C::Other(_) => Vec::new(),
        };
        if self.uses_custom_space() {
            let mut t = Target::new(self.space_object, self.space_subtarget.clone(), CONSTRAINT_SPACE_WORLD);
            t.is_custom_space = true;
            targets.push(t);
        }
        targets
    }

    /// `BKE_constraint_target_uses_bbone`: whether the segments of a bendy target bone matter.
    #[must_use]
    pub fn target_uses_bbone(&self, target: &Target<'_>) -> bool {
        !target.is_custom_space
            && (self.flag & CONSTRAINT_BBONE_SHAPE != 0 || matches!(self.data, ConstraintData::Armature(_)))
    }
}

/// `bConstraintTarget`: something a constraint reads from.
#[derive(Clone, Debug)]
pub struct Target<'c> {
    pub tar: Ptr,
    /// A bone or vertex group.
    pub subtarget: Cow<'c, str>,
    pub space: i8,
    pub weight: f32,
    /// It is the object of the custom space.
    pub is_custom_space: bool,
}

impl Target<'_> {
    fn new(tar: Ptr, subtarget: String, space: i8) -> Self {
        Target { tar, subtarget: Cow::Owned(subtarget), space, weight: 0.0, is_custom_space: false }
    }
}

/// `bConstraintOb`: what constraints work on.
pub struct ConstraintOb<'a> {
    pub objects: &'a EvalObjects<'a>,
    pub actions: &'a Actions,
    /// The object, or the armature of the bone.
    pub ob: &'a EvalObject<'a>,
    pub pchan: Option<usize>,
    /// The order its angles are in.
    pub rot_order: i32,
    /// The matrix in the world, or in the space of the constraint at work.
    pub matrix: Float4x4,
    startmat: Float4x4,
    space_obj_world_matrix: Float4x4,
}

/// `EULER_ORDER_DEFAULT`.
const EULER_ORDER_DEFAULT: i32 = 1;

fn order_or_default(rotmode: i32) -> i32 {
    if rotmode > 0 { rotmode } else { EULER_ORDER_DEFAULT }
}

/// What a solved stack leaves: the new matrix, and the inverse of the change.
#[derive(Clone, Copy, Debug)]
pub struct Solved {
    /// `object_to_world` of an object, the pose matrix of a bone.
    pub matrix: Float4x4,
    pub constinv: Float4x4,
}

impl<'a> ConstraintOb<'a> {
    /// `BKE_constraints_make_evalob` for an object (without `pchan`) or a bone of one.
    #[must_use]
    pub fn new(
        objects: &'a EvalObjects<'a>,
        actions: &'a Actions,
        ob: &'a EvalObject<'a>,
        pchan: Option<usize>,
    ) -> Self {
        let (rotmode, matrix) = match (pchan, ob.posed()) {
            (Some(i), Some((_, pose))) => {
                let c = pose.at(i);
                (i32::from(c.rotmode), ob.object_to_world.mul(&c.pose_mat))
            }
            _ => (i32::try_from(ob.ob.rotmode).unwrap_or(0), ob.object_to_world),
        };
        ConstraintOb {
            objects,
            actions,
            ob,
            pchan,
            rot_order: order_or_default(rotmode),
            matrix,
            startmat: matrix,
            space_obj_world_matrix: Float4x4::IDENTITY,
        }
    }

    /// `BKE_constraints_clear_evalob`: the result.
    #[must_use]
    pub fn finish(self) -> Solved {
        let delta = self.matrix.mul(&inverted(&self.startmat));
        let matrix = match self.pchan {
            Some(_) => self.ob.world_to_object.mul(&self.matrix),
            None => self.matrix,
        };
        Solved { matrix, constinv: inverted(&delta) }
    }

    /// The bone it is for.
    fn bone(&self) -> Option<&'a Bone> {
        Some(self.ob.posed()?.0.bone(self.pchan?))
    }

    /// `BKE_constraint_mat_convertspace` for the matrix of an object, or of a bone in its pose.
    #[must_use]
    pub fn convert_space(
        &self,
        ob: &EvalObject<'_>,
        pchan: Option<usize>,
        mat: &Float4x4,
        from: i8,
        to: i8,
        keep_scale: bool,
    ) -> Float4x4 {
        let custom = Custom { space: &self.space_obj_world_matrix, owner: self.bone() };
        convert_space(self.objects, ob, pchan, Some(&custom), mat, from, to, keep_scale)
    }

    /// `BKE_constraint_custom_object_space_init`.
    fn custom_space_init(&mut self, con: &Constraint) {
        self.space_obj_world_matrix = match self.objects.get(con.space_object).filter(|_| con.uses_custom_space()) {
            Some(ob) => target_to_mat4(self.objects, None, ob, &con.space_subtarget, CONSTRAINT_SPACE_WORLD, 0, 0.0),
            None => Float4x4::IDENTITY,
        };
    }

    /// The matrix of a target in its space (`constraint_target_to_mat4`).
    fn target_matrix(&self, con: &Constraint, t: &Target<'_>, extra_flag: i16) -> Option<Float4x4> {
        let ob = self.objects.get(t.tar)?;
        let custom = Custom { space: &self.space_obj_world_matrix, owner: self.bone() };
        Some(target_to_mat4(
            self.objects,
            Some(&custom),
            ob,
            &t.subtarget,
            t.space,
            con.flag | extra_flag,
            con.headtail,
        ))
    }

    /// `BKE_constraint_target_matrix_get`: the matrix of one target of a constraint, for something
    /// that belongs to the whole object.
    #[must_use]
    pub fn target_matrix_get(
        objects: &'a EvalObjects<'a>,
        actions: &'a Actions,
        ob: &'a EvalObject<'a>,
        con: &Constraint,
        index: usize,
    ) -> Float4x4 {
        let mut cob = ConstraintOb::new(objects, actions, ob, None);
        cob.custom_space_init(con);
        let targets = con.targets();
        let Some(t) = targets.get(index).filter(|t| !t.is_custom_space) else { return Float4x4::IDENTITY };
        if let Some(m) = cob.target_matrix(con, t, 0) {
            return m;
        }
        // `kinematic_get_tarmat`: the place that bones are pulled to by hand.
        match &con.data {
            ConstraintData::Kinematic(d) if d.flag & CONSTRAINT_IK_AUTO != 0 => {
                ob.object_to_world.with_location(ob.object_to_world.transform_point(d.grabtarget))
            }
            _ => Float4x4::IDENTITY,
        }
    }

    /// `BKE_constraints_solve`: works through a stack.
    pub fn solve(&mut self, constraints: &mut [Constraint]) {
        for con in constraints {
            if !con.has_influence() || !con.is_evaluated() {
                continue;
            }
            self.custom_space_init(con);
            let old = self.matrix;
            self.matrix = self.convert_space(self.ob, self.pchan, &old, CONSTRAINT_SPACE_WORLD, con.ownspace, false);
            evaluate(self, con);
            // Child Of takes the matrix back by itself.
            if con.flag & CONSTRAINT_SPACEONCE == 0 {
                let m = self.matrix;
                self.matrix = self.convert_space(self.ob, self.pchan, &m, con.ownspace, CONSTRAINT_SPACE_WORLD, false);
            }
            if con.enforce < 1.0 {
                self.matrix = Float4x4::interp(&old, &self.matrix, con.enforce);
            }
        }
    }
}

impl Constraint {
    /// It has a function in the stack. Those for chains of bones are solved for the whole chain.
    fn is_evaluated(&self) -> bool {
        use ConstraintData as C;
        !matches!(self.data, C::Kinematic(_) | C::SplineIk(_) | C::Other(_))
    }
}

/// What the custom and the owner's local space mean.
struct Custom<'a> {
    space: &'a Float4x4,
    owner: Option<&'a Bone>,
}

/// `BKE_constraint_mat_convertspace`.
#[allow(clippy::too_many_arguments)]
fn convert_space(
    objects: &EvalObjects<'_>,
    ob: &EvalObject<'_>,
    pchan: Option<usize>,
    cob: Option<&Custom<'_>>,
    mat: &Float4x4,
    from: i8,
    to: i8,
    keep_scale: bool,
) -> Float4x4 {
    if from == to {
        return *mat;
    }
    let again = |mat: &Float4x4, from: i8| convert_space(objects, ob, pchan, cob, mat, from, to, keep_scale);
    let custom = cob.map_or(&Float4x4::IDENTITY, |c| c.space);
    if let (Some(i), Some((arm, pose))) = (pchan, ob.posed()) {
        let bone = arm.bone(i);
        // The rest of the target bone seen from the owner's, without a location.
        let own_diff = || {
            let diff = match cob.and_then(|c| c.owner) {
                Some(owner) => inverted(&owner.arm_mat).mul(&bone.arm_mat),
                None => bone.arm_mat,
            };
            diff.with_location([0.0; 3])
        };
        return match from {
            CONSTRAINT_SPACE_WORLD if to == CONSTRAINT_SPACE_CUSTOM => inverted(custom).mul(mat),
            CONSTRAINT_SPACE_WORLD => {
                let m = inverted(&ob.object_to_world).mul(mat);
                if matches!(to, CONSTRAINT_SPACE_LOCAL | CONSTRAINT_SPACE_PARLOCAL | CONSTRAINT_SPACE_OWNLOCAL) {
                    again(&m, CONSTRAINT_SPACE_POSE)
                } else {
                    m
                }
            }
            CONSTRAINT_SPACE_POSE => match to {
                CONSTRAINT_SPACE_LOCAL => pose.mat_pose_to_bone(arm, i, mat),
                CONSTRAINT_SPACE_OWNLOCAL => again(&pose.mat_pose_to_bone(arm, i, mat), CONSTRAINT_SPACE_LOCAL),
                CONSTRAINT_SPACE_PARLOCAL => inverted(&bone.arm_mat).mul(mat),
                // Anything else goes by the world.
                _ => again(&ob.object_to_world.mul(mat), CONSTRAINT_SPACE_WORLD),
            },
            CONSTRAINT_SPACE_LOCAL if to == CONSTRAINT_SPACE_OWNLOCAL => {
                let diff = own_diff();
                diff.mul(mat).mul(&inverted(&diff))
            }
            CONSTRAINT_SPACE_LOCAL => {
                let m = pose.mat_bone_to_pose(arm, i, mat);
                if matches!(to, CONSTRAINT_SPACE_WORLD | CONSTRAINT_SPACE_PARLOCAL | CONSTRAINT_SPACE_CUSTOM) {
                    again(&m, CONSTRAINT_SPACE_POSE)
                } else {
                    m
                }
            }
            CONSTRAINT_SPACE_OWNLOCAL => {
                let diff = own_diff();
                again(&inverted(&diff).mul(mat).mul(&diff), CONSTRAINT_SPACE_LOCAL)
            }
            CONSTRAINT_SPACE_PARLOCAL => {
                let m = bone.arm_mat.mul(mat);
                let further = [
                    CONSTRAINT_SPACE_WORLD,
                    CONSTRAINT_SPACE_LOCAL,
                    CONSTRAINT_SPACE_OWNLOCAL,
                    CONSTRAINT_SPACE_CUSTOM,
                ];
                if further.contains(&to) { again(&m, CONSTRAINT_SPACE_POSE) } else { m }
            }
            CONSTRAINT_SPACE_CUSTOM => again(&custom.mul(mat), CONSTRAINT_SPACE_WORLD),
            _ => *mat,
        };
    }
    // Objects have fewer spaces: the space of the parent, or of their own transform.
    let local_space = || match objects.get(ob.parent) {
        Some(parent) => parent.object_to_world.mul(&ob.ob.parentinv),
        None => {
            let m = ob.ob.to_mat4();
            let m = if keep_scale { m } else { m.normalized_axes() };
            m.with_location([0.0; 3])
        }
    };
    match (from, to) {
        (CONSTRAINT_SPACE_WORLD, CONSTRAINT_SPACE_LOCAL) => local_space().inverted_safe().mul(mat),
        (CONSTRAINT_SPACE_WORLD, CONSTRAINT_SPACE_CUSTOM) => custom.inverted_safe().mul(mat),
        (CONSTRAINT_SPACE_LOCAL, _) => {
            let m = local_space().mul(mat);
            if to == CONSTRAINT_SPACE_CUSTOM { custom.inverted_safe().mul(&m) } else { m }
        }
        (CONSTRAINT_SPACE_CUSTOM, _) => again(&custom.mul(mat), CONSTRAINT_SPACE_WORLD),
        _ => *mat,
    }
}

/// The matrix of an object in its own space, seen from the world (`BKE_constraint_mat_convertspace`
/// from world to local space), for drivers.
#[must_use]
pub fn world_to_local(objects: &EvalObjects<'_>, ob: &EvalObject<'_>, pchan: Option<usize>) -> Float4x4 {
    match (pchan, ob.posed()) {
        (Some(i), Some((_, pose))) => convert_space(
            objects,
            ob,
            pchan,
            None,
            &pose.at(i).pose_mat,
            CONSTRAINT_SPACE_POSE,
            CONSTRAINT_SPACE_LOCAL,
            false,
        ),
        _ => convert_space(
            objects,
            ob,
            None,
            None,
            &ob.object_to_world,
            CONSTRAINT_SPACE_WORLD,
            CONSTRAINT_SPACE_LOCAL,
            false,
        ),
    }
}

/// `constraint_target_to_mat4` (always from the world).
fn target_to_mat4(
    objects: &EvalObjects<'_>,
    cob: Option<&Custom<'_>>,
    ob: &EvalObject<'_>,
    substring: &str,
    to: i8,
    flag: i16,
    headtail: f32,
) -> Float4x4 {
    let convert =
        |pchan, mat: &Float4x4| convert_space(objects, ob, pchan, cob, mat, CONSTRAINT_SPACE_WORLD, to, false);
    if substring.is_empty() {
        return convert(None, &ob.object_to_world);
    }
    if ob.kind == OB_MESH {
        return convert(None, &mesh_group_mat(ob, substring));
    }
    // Seam: the vertex groups of lattices (`contarget_get_lattice_mat`).
    let Some((arm, pose)) = ob.posed() else { return convert(None, &ob.object_to_world) };
    let Some(i) = arm.find(substring) else { return convert(None, &ob.object_to_world) };
    let (bone, c) = (arm.bone(i), pose.at(i));
    let is_bbone = bone.segments() > 1 && flag & CONSTRAINT_BBONE_SHAPE != 0;
    let full_bbone = flag & CONSTRAINT_BBONE_SHAPE_FULL != 0;
    let mat = if headtail < 0.000_001 && !(is_bbone && full_bbone) {
        c.pose_mat
    } else if let Some(cache) = c.bbone.as_ref().filter(|b| is_bbone && b.segments() == bone.segments()) {
        // Use point along the bendy bone.
        let (index, fac) = bbone_clamp_segment_index(bone.segments(), headtail);
        let at = |i: usize| cache.pose_mats.get(i).copied().unwrap_or(Float4x4::IDENTITY);
        let (a, b) = (at(index), at(index + 1));
        if full_bbone {
            c.pose_mat.mul(&Float4x4::interp(&a, &b, fac))
        } else {
            let loc = interp_v3(a.location(), b.location(), fac);
            c.pose_mat.with_location(c.pose_mat.transform_point(loc))
        }
    } else {
        c.pose_mat.with_location(interp_v3(c.pose_head, c.pose_tail, headtail))
    };
    convert(Some(i), &ob.object_to_world.mul(&mat))
}

/// `contarget_get_mesh_mat`: the middle of a vertex group, with its mean normal as Z.
fn mesh_group_mat(ob: &EvalObject<'_>, group: &str) -> Float4x4 {
    let world = &ob.object_to_world;
    let Some(m) = &ob.mesh else { return *world };
    let Some(group) = m.vertex_group(group) else { return *world };
    let (mut vec, mut normal, mut weightsum) = ([0.0; 3], [0.0; 3], 0.0f32);
    if !m.deform_verts.is_empty() {
        for (i, (co, no)) in m.mesh.positions.iter().zip(m.vert_normals()).enumerate() {
            if let Some(w) = defvert_find(m.deform_verts.vert(i), group).filter(|w| *w > 0.0) {
                vec = madd_v3_fl(vec, *co, w);
                normal = madd_v3_fl(normal, *no, w);
                weightsum += w;
            }
        }
    }
    if weightsum > 0.0 {
        vec = mul_v3_fl(vec, 1.0 / weightsum);
        normal = mul_v3_fl(normal, 1.0 / weightsum);
    }
    // The normal in the world, and the object's Y axis as the plane.
    let tmat = inverted3(&world.to_3x3()).transposed();
    let normal = normalize_v3(tmat.mul_v3(normal)).0;
    let mut x = cross_v3(normal, tmat.0[1]);
    if len_squared_v3(x) < 1e-3 * 1e-3 {
        x = cross_v3(normal, tmat.0[0]);
    }
    let y = cross_v3(normal, x);
    let axis = |v: Float3| {
        let [x, y, z] = normalize_v3(v).0;
        [x, y, z, 0.0]
    };
    Float4x4([axis(x), axis(y), axis(normal), world.0[3]]).with_location(world.transform_point(vec))
}

/// `invert_m3_m3`: the adjoint for a matrix without an inverse.
fn inverted3(m: &Float3x3) -> Float3x3 {
    m.inverted().unwrap_or_else(|| m.adjoint())
}

/// `mul_m4_m3m4`: turns the 3x3 part.
pub(crate) fn turned(rot: &Float3x3, m: &Float4x4) -> Float4x4 {
    let [a, b, c] = rot.mul(&m.to_3x3()).0;
    let row3 = |from: [f32; 4], v: Float3| [v[0], v[1], v[2], from[3]];
    Float4x4([row3(m.0[0], a), row3(m.0[1], b), row3(m.0[2], c), m.0[3]])
}

// The constraints.

/// What a constraint gets of its first target.
struct Tar {
    matrix: Float4x4,
    rot_order: i32,
}

/// The first target, when there is one.
fn first_target(cob: &ConstraintOb<'_>, con: &Constraint, extra_flag: i16) -> Option<Tar> {
    let targets = con.targets();
    let t = targets.first().filter(|t| !t.is_custom_space)?;
    let ob = cob.objects.get(t.tar)?;
    let rot_order = match ob.posed().filter(|_| !t.subtarget.is_empty()) {
        Some((arm, pose)) => arm.find(&t.subtarget).map_or(EULER_ORDER_DEFAULT, |i| i32::from(pose.at(i).rotmode)),
        None if !t.subtarget.is_empty() && matches!(ob.kind, OB_MESH | OB_LATTICE) => EULER_ORDER_DEFAULT,
        None => i32::try_from(ob.ob.rotmode).unwrap_or(0),
    };
    Some(Tar { matrix: cob.target_matrix(con, t, extra_flag)?, rot_order })
}

/// Runs the function of a constraint on the matrix of `cob`.
fn evaluate(cob: &mut ConstraintOb<'_>, con: &mut Constraint) {
    use ConstraintData as C;
    if let C::Action(d) = &con.data {
        cob.matrix = action(cob, con, d, &cob.matrix);
        return;
    }
    // Targets that are read in another way than most.
    let tar = match &con.data {
        C::Armature(_) | C::ClampTo(_) | C::FollowPath(_) | C::Shrinkwrap(_) | C::GeometryAttribute(_) => None,
        C::RotLimit(_) | C::LocLimit(_) | C::SizeLimit(_) | C::SameVolume(_) => None,
        C::TransLike(_) => first_target(cob, con, CONSTRAINT_BBONE_SHAPE_FULL),
        _ => first_target(cob, con, 0),
    };
    let m = cob.matrix;
    let order = cob.rot_order;
    cob.matrix = match (&mut con.data, tar) {
        (C::ChildOf(d), Some(t)) => {
            con.flag |= CONSTRAINT_SPACEONCE;
            childof(d, &t, cob)
        }
        (C::ChildOf(_), None) => {
            con.flag &= !CONSTRAINT_SPACEONCE;
            m
        }
        (C::TrackTo(d), Some(t)) => trackto(d, &t.matrix, &m),
        (C::RotLimit(d), _) => rotlimit(d, &m, order),
        (C::LocLimit(d), _) => loclimit(d, &m),
        (C::SizeLimit(d), _) => sizelimit(d, &m),
        (C::LocLike(d), Some(t)) => loclike(d, &t.matrix, &m),
        (C::RotLike(d), Some(t)) => rotlike(d, &t.matrix, &m, order),
        (C::SizeLike(d), Some(t)) => sizelike(d, &t.matrix, &m),
        (C::TransLike(d), Some(t)) => {
            let t = if d.flag & TRANSLIKE_REMOVE_TARGET_SHEAR != 0 {
                t.matrix.orthogonalized_stable(1, false)
            } else {
                t.matrix
            };
            match d.mix_mode {
                TRANSLIKE_MIX_REPLACE => t,
                TRANSLIKE_MIX_BEFORE_FULL => t.mul(&m),
                TRANSLIKE_MIX_AFTER_FULL => m.mul(&t),
                TRANSLIKE_MIX_BEFORE => mul_aligned_scale(&t, &m),
                TRANSLIKE_MIX_AFTER => mul_aligned_scale(&m, &t),
                TRANSLIKE_MIX_BEFORE_SPLIT => mul_split_channels(&t, &m),
                TRANSLIKE_MIX_AFTER_SPLIT => mul_split_channels(&m, &t),
                _ => m,
            }
        }
        (C::SameVolume(d), _) => samevolume(d, &m),
        (C::LockTrack(d), Some(t)) => locktrack(d, &t.matrix, &m),
        (C::DistLimit(d), Some(t)) => distlimit(d, &t.matrix, &m),
        (C::StretchTo(d), Some(t)) => stretchto(d, &t.matrix, &m),
        (C::MinMax(d), Some(t)) => floor(d, &t.matrix, &m),
        (C::Transform(d), Some(t)) => transform(d, &t.matrix, &m, order),
        (C::DampTrack(d), Some(t)) => damptrack(&m, sub_v3(t.matrix.location(), m.location()), d.trackflag),
        (C::Pivot(d), t) => pivot(d, t.map(|t| t.matrix), &m, order),
        (C::FollowPath(d), _) => {
            let t = cob.objects.get(d.tar).and_then(|t| followpath_target(d, t));
            // Without a path the matrix of the target is nothing.
            let valid = cob.objects.get(d.tar).is_some();
            if valid { followpath(d, &t.unwrap_or(Float4x4::IDENTITY), &m) } else { m }
        }
        (C::ClampTo(d), _) => match cob.objects.get(d.tar) {
            Some(t) if t.kind == OB_CURVES_LEGACY => clampto(d, t, &m),
            _ => m,
        },
        (C::Armature(d), _) => armature(cob, d, &m).unwrap_or(m),
        (C::Shrinkwrap(d), _) => match cob.objects.get(d.target) {
            Some(t) if t.kind == OB_MESH => crate::shrinkwrap::constraint_matrix(cob, d, t).unwrap_or(m),
            _ => m,
        },
        (C::GeometryAttribute(d), _) => match cob.objects.get(d.dna.target) {
            Some(t) => geometry_attribute(d, t, &m),
            None => m,
        },
        _ => m,
    };
}

/// `childof_evaluate`.
fn childof(d: &mut dna::bChildOfConstraint, t: &Tar, cob: &ConstraintOb<'_>) -> Float4x4 {
    let (parmat, mut inverse) = if d.flag & CHILDOF_ALL == CHILDOF_ALL {
        (t.matrix, Float4x4(d.invmat))
    } else {
        // Only some channels: the others are taken out of both matrices.
        let invmat = Float4x4(d.invmat);
        let part = |m: &Float4x4, order: i32| {
            let (mut loc, mut eul, mut size) = (m.location(), mat4_to_eulo(order, m), m.to_size());
            let keep = |v: &mut Float3, flags: [i32; 3], none: f32| {
                for (v, flag) in v.iter_mut().zip(flags) {
                    if d.flag & flag == 0 {
                        *v = none;
                    }
                }
            };
            keep(&mut loc, [CHILDOF_LOCX, CHILDOF_LOCY, CHILDOF_LOCZ], 0.0);
            keep(&mut eul, [CHILDOF_ROTX, CHILDOF_ROTY, CHILDOF_ROTZ], 0.0);
            keep(&mut size, [CHILDOF_SIZEX, CHILDOF_SIZEY, CHILDOF_SIZEZ], 1.0);
            Float4x4::from_loc_eulo_size(loc, eul, size, order)
        };
        (part(&t.matrix, t.rot_order), part(&invmat, cob.rot_order))
    };
    // Set at the first use: the parent is where it is now without moving the child.
    if d.flag & CHILDOF_SET_INVERSE != 0 {
        inverse = inverted(&parmat);
        if cob.pchan.is_some() {
            inverse = inverse.mul(&cob.ob.object_to_world);
        }
        d.invmat = inverse.0;
        d.flag &= !CHILDOF_SET_INVERSE;
    }
    let old = cob.matrix;
    let mut m = parmat.mul(&inverse).mul(&old);
    // Without this the location changes with the rotation of the parent.
    if d.flag & CHILDOF_LOCX == 0 {
        m.0[3][0] = old.0[3][0];
    }
    if d.flag & CHILDOF_LOCY == 0 {
        m.0[3][1] = old.0[3][1];
    }
    if d.flag & CHILDOF_LOCZ == 0 {
        m.0[3][2] = old.0[3][2];
    }
    m
}

/// `vectomat`: a rotation that points an axis along a vector, with another one up.
fn vectomat(vec: Float3, target_up: Float3, axis: i32, upflag: i32, target_z_up: bool) -> Float3x3 {
    let (mut n, len) = normalize_v3(vec);
    if len == 0.0 {
        n = [0.0, 0.0, 1.0];
    }
    // `n` points backwards.
    let axis = if axis > 2 {
        axis - 3
    } else {
        n = negate_v3(n);
        axis
    };
    let u = if target_z_up { target_up } else { [0.0, 0.0, 1.0] };
    // The up vector on the plane perpendicular to it.
    let (mut proj, len) = normalize_v3(sub_v3(u, project_v3(u, n)));
    if len == 0.0 {
        proj = [0.0, 1.0, 0.0];
    }
    let right = normalize_v3(cross_v3(proj, n)).0;
    if axis == upflag {
        return Float3x3::IDENTITY;
    }
    // `basis_cross`.
    let neg = if matches!(axis - upflag, 1 | -2) { 1.0 } else { -1.0 };
    let right = mul_v3_fl(right, neg);
    let column = |i: i32| {
        if i == axis {
            n
        } else if i == upflag {
            proj
        } else {
            right
        }
    };
    Float3x3([column(0), column(1), column(2)])
}

/// `trackto_evaluate`.
fn trackto(d: &dna::bTrackToConstraint, target: &Float4x4, m: &Float4x4) -> Float4x4 {
    // The scale without a rotation.
    let [x, y, z] = m.to_size();
    let col = |i: usize, v: Float3| [v[0], v[1], v[2], m.0.get(i).map_or(0.0, |c| c[3])];
    let sized = Float4x4([col(0, [x, 0.0, 0.0]), col(1, [0.0, y, 0.0]), col(2, [0.0, 0.0, z]), m.0[3]]);
    let up = [target.0[2][0], target.0[2][1], target.0[2][2]];
    let rot = vectomat(
        sub_v3(m.location(), target.location()),
        up,
        d.reserved1.clamp(0, 5),
        d.reserved2.clamp(0, 2),
        d.flags & TARGET_Z_UP != 0,
    );
    turned(&rot, &sized)
}

/// `followpath_get_tarmat`.
fn followpath_target(d: &dna::bFollowPathConstraint, t: &EvalObject<'_>) -> Option<Float4x4> {
    let c = t.curve.as_ref()?;
    let path = c.path.as_ref()?;
    let curvetime = if d.followflag & FOLLOWPATH_STATIC != 0 {
        // Offset is a fixed position along the curve.
        d.offset_fac
    } else {
        let time = (c.curve.ctime - d.offset) / c.curve.pathlen as f32;
        let cyclic = c.curve.nurbs.first().is_some_and(|nu| nu.is_cyclic());
        if !cyclic && c.curve.flag & CU_PATH_CLAMP != 0 { clamp(time, 0.0, 1.0) } else { time }
    };
    let p = path.where_is(curvetime)?;
    let mut mat = Float4x4::IDENTITY;
    if d.followflag & FOLLOWPATH_FOLLOW != 0 {
        mat = quat_to_mat3(quat_apply_track(p.quat, d.trackflag.clamp(0, 5), d.upflag.clamp(0, 2))).to_4x4();
    }
    if d.followflag & FOLLOWPATH_RADIUS != 0 {
        mat = Float4x4::from_scale([p.radius; 3]).mul(&mat);
    }
    Some(t.object_to_world.mul(&mat.with_location(p.vec)))
}

/// The axes of a matrix made `size / obsize` times as long, where they have a length.
fn resized(m: &Float4x4, size: Float3, obsize: Float3) -> Float4x4 {
    let by = |i: usize| match (size.get(i), obsize.get(i)) {
        (Some(s), Some(o)) if *o != 0.0 => s / o,
        _ => 1.0,
    };
    m.rescaled([by(0), by(1), by(2)])
}

/// `followpath_evaluate`.
fn followpath(d: &dna::bFollowPathConstraint, target: &Float4x4, m: &Float4x4) -> Float4x4 {
    let result = target.mul(m);
    if d.followflag & FOLLOWPATH_RADIUS != 0 {
        return result;
    }
    // Without the scale of the curve's object.
    resized(&result, m.to_size(), result.to_size())
}

/// `CLAMP`.
fn clamp(v: f32, min: f32, max: f32) -> f32 {
    if v < min {
        min
    } else if v > max {
        max
    } else {
        v
    }
}

/// Three minimums and maximums, each when its flag is set.
fn limited(v: Float3, flag: i16, min: Float3, max: Float3) -> Float3 {
    let flags = [(LIMIT_XMIN, LIMIT_XMAX), (LIMIT_YMIN, LIMIT_YMAX), (LIMIT_ZMIN, LIMIT_ZMAX)];
    let mut out = v;
    for (((v, (has_min, has_max)), min), max) in out.iter_mut().zip(flags).zip(min).zip(max) {
        if flag & has_min != 0 {
            *v = max_ff(*v, min);
        }
        if flag & has_max != 0 {
            *v = min_ff(*v, max);
        }
    }
    out
}

/// `loclimit_evaluate`.
fn loclimit(d: &dna::bLocLimitConstraint, m: &Float4x4) -> Float4x4 {
    m.with_location(limited(m.location(), d.flag, [d.xmin, d.ymin, d.zmin], [d.xmax, d.ymax, d.zmax]))
}

/// `sizelimit_evaluate`.
fn sizelimit(d: &dna::bSizeLimitConstraint, m: &Float4x4) -> Float4x4 {
    let obsize = m.to_size();
    resized(m, limited(obsize, d.flag, [d.xmin, d.ymin, d.zmin], [d.xmax, d.ymax, d.zmax]), obsize)
}

/// `wrap_rad_angle`: an angle between -pi and pi.
fn wrap_rad_angle(angle: f32) -> f32 {
    let b = (f64::from(angle) * (0.5 / PI) + 0.5) as f32;
    ((f64::from(b - b.floor()) - 0.5) * (2.0 * PI)) as f32
}

/// `clamp_angle`: the angle in a range that is closest the short way around.
fn clamp_angle(angle: f32, min: f32, max: f32) -> f32 {
    // If the allowed range exceeds 360 degrees no clamping can occur.
    if f64::from(max - min) >= 2.0 * PI {
        return angle;
    }
    if max <= min {
        return min;
    }
    // Both limits as seen from the angle.
    let (min_wrapped, max_wrapped) = (wrap_rad_angle(min - angle), wrap_rad_angle(max - angle));
    if min_wrapped < max_wrapped {
        return angle + 0.0f32.clamp(min_wrapped, max_wrapped);
    }
    // The range goes over the opposite of the angle.
    if max_wrapped >= 0.0 || min_wrapped <= 0.0 {
        return angle;
    }
    if max_wrapped.abs() < min_wrapped.abs() { angle + max_wrapped } else { angle + min_wrapped }
}

/// `rotlimit_evaluate`.
fn rotlimit(d: &dna::bRotLimitConstraint, m: &Float4x4, cob_order: i32) -> Float4x4 {
    // Shear would make the angles jump.
    let m = m.orthogonalized_stable(1, false);
    if d.flag & (LIMIT_XROT | LIMIT_YROT | LIMIT_ZROT) == 0 {
        return m;
    }
    let order = chosen_order(d.euler_order, cob_order);
    let mut eul = mat4_to_eulo(order, &m);
    let limits = [(LIMIT_XROT, d.xmin, d.xmax), (LIMIT_YROT, d.ymin, d.ymax), (LIMIT_ZROT, d.zmin, d.zmax)];
    for (e, (flag, min, max)) in eul.iter_mut().zip(limits) {
        if d.flag & flag != 0 {
            *e =
                if d.flag & LIMIT_ROT_LEGACY_BEHAVIOR != 0 { clamp_f(*e, min, max) } else { clamp_angle(*e, min, max) };
        }
    }
    Float4x4::from_loc_eulo_size(m.location(), eul, m.to_size(), order)
}

/// The order of angles set in a constraint, else that of the owner.
fn chosen_order(euler_order: i8, cob_order: i32) -> i32 {
    if euler_order == CONSTRAINT_EULER_AUTO { cob_order } else { i32::from(euler_order) }
}

/// `loclike_evaluate`.
fn loclike(d: &dna::bLocateLikeConstraint, target: &Float4x4, m: &Float4x4) -> Float4x4 {
    let axes = [(LOCLIKE_X, LOCLIKE_X_INVERT), (LOCLIKE_Y, LOCLIKE_Y_INVERT), (LOCLIKE_Z, LOCLIKE_Z_INVERT)];
    let mut loc = m.location();
    for ((v, t), (flag, invert)) in loc.iter_mut().zip(target.location()).zip(axes) {
        if d.flag & flag != 0 {
            let offset = if d.flag & LOCLIKE_OFFSET != 0 { *v } else { 0.0 };
            *v = if d.flag & invert != 0 { -t } else { t } + offset;
        }
    }
    m.with_location(loc)
}

/// `rotlike_evaluate`.
fn rotlike(d: &dna::bRotateLikeConstraint, target: &Float4x4, m: &Float4x4, cob_order: i32) -> Float4x4 {
    let (loc, oldrot, size) = m.to_loc_rot_size();
    let order = chosen_order(d.euler_order, cob_order);
    let obeul = mat4_to_eulo(order, m);
    // Shear must be gone before the angles are taken.
    let target = target.orthogonalized_stable(1, true);
    let mut eul = mat3_to_compatible_eulo(obeul, order, &target.to_3x3());
    let legacy_offset = d.mix_mode == ROTLIKE_MIX_OFFSET;
    let defeul = if matches!(d.mix_mode, ROTLIKE_MIX_OFFSET | ROTLIKE_MIX_REPLACE) { obeul } else { [0.0; 3] };
    let axes = [
        (ROTLIKE_X, ROTLIKE_X_INVERT, 'X', obeul[0], defeul[0]),
        (ROTLIKE_Y, ROTLIKE_Y_INVERT, 'Y', obeul[1], defeul[1]),
        (ROTLIKE_Z, ROTLIKE_Z_INVERT, 'Z', obeul[2], defeul[2]),
    ];
    for (i, (flag, invert, axis, ob, def)) in axes.into_iter().enumerate() {
        if d.flag & flag == 0 {
            if let Some(e) = eul.get_mut(i) {
                *e = def;
            }
            continue;
        }
        if legacy_offset {
            eul = rotate_eulo(eul, order, axis, ob);
        }
        if let Some(e) = eul.get_mut(i).filter(|_| d.flag & invert != 0) {
            *e *= -1.0;
        }
    }
    if d.mix_mode == ROTLIKE_MIX_ADD {
        eul = add_v3(eul, obeul);
    }
    // Good to make the angles compatible again, since the copied ones may have changed.
    let newrot = eulo_to_mat3(compatible_eul(eul, obeul), order);
    let newrot = match d.mix_mode {
        ROTLIKE_MIX_BEFORE => newrot.mul(&oldrot),
        ROTLIKE_MIX_AFTER => oldrot.mul(&newrot),
        _ => newrot,
    };
    Float4x4::from_loc_rot_size(loc, &newrot, size)
}

/// `sizelike_evaluate`.
fn sizelike(d: &dna::bSizeLikeConstraint, target: &Float4x4, m: &Float4x4) -> Float4x4 {
    let obsize = m.to_size();
    let uniform = d.flag & SIZELIKE_UNIFORM != 0;
    let all_axes = SIZELIKE_X | SIZELIKE_Y | SIZELIKE_Z;
    let mut size = target.to_size();
    if uniform {
        let mut total = 1.0;
        if d.flag & all_axes == all_axes {
            total = target.volume_scale().abs();
        } else {
            for (s, flag) in size.iter().zip([SIZELIKE_X, SIZELIKE_Y, SIZELIKE_Z]) {
                if d.flag & flag != 0 {
                    total *= s;
                }
            }
        }
        size = [total.cbrt(); 3];
    }
    size = size.map(|s| s.powf(d.power));
    if d.flag & SIZELIKE_OFFSET != 0 {
        size = if d.flag & SIZELIKE_MULTIPLY != 0 {
            mul_v3_v3(size, obsize)
        } else {
            // 2.7 compatibility mode: adding when using addition, subtract one.
            add_v3(size, obsize).map(|s| s - 1.0)
        };
    }
    let by = |s: f32, o: f32, flag: i32| if o != 0.0 && d.flag & (flag | SIZELIKE_UNIFORM) != 0 { s / o } else { 1.0 };
    m.rescaled([
        by(size[0], obsize[0], SIZELIKE_X),
        by(size[1], obsize[1], SIZELIKE_Y),
        by(size[2], obsize[2], SIZELIKE_Z),
    ])
}

/// `samevolume_evaluate`.
fn samevolume(d: &dna::bSameVolumeConstraint, m: &Float4x4) -> Float4x4 {
    let obsize = m.to_size();
    let free = usize::try_from(d.free_axis).ok().and_then(|i| obsize.get(i)).copied().unwrap_or(1.0);
    let total_scale = match d.mode {
        SAMEVOL_STRICT => obsize[0] * obsize[1] * obsize[2],
        SAMEVOL_UNIFORM => free * free * free,
        SAMEVOL_SINGLE_AXIS => free,
        _ => 1.0,
    };
    let fac = if total_scale == 0.0 { 1.0 } else { (d.volume / total_scale).sqrt() };
    m.rescaled(match d.free_axis {
        SAMEVOL_X => [1.0, fac, fac],
        SAMEVOL_Y => [fac, 1.0, fac],
        SAMEVOL_Z => [fac, fac, 1.0],
        _ => [1.0; 3],
    })
}

/// `locktrack_evaluate`: turns around one axis until another points at the target as well as it can.
fn locktrack(d: &dna::bLockTrackConstraint, target: &Float4x4, m: &Float4x4) -> Float4x4 {
    let vec = sub_v3(target.location(), m.location());
    let (lock, track) = (d.lockflag, d.trackflag);
    let totmat = if !(0..3).contains(&lock) || !(0..6).contains(&track) || track % 3 == lock {
        Float3x3::IDENTITY
    } else {
        let lock_axis = m.to_3x3().0.get(usize::try_from(lock).unwrap_or(0)).copied().unwrap_or_default();
        // The direction to the target, perpendicular to the locked axis.
        let towards = normalize_v3(sub_v3(vec, project_v3(vec, lock_axis))).0;
        let towards = if track > 2 { negate_v3(towards) } else { towards };
        let locked = normalize_v3(lock_axis).0;
        let column = |i: i32| if i == lock { locked } else { towards };
        // The third axis makes it right-handed.
        let other = 3 - lock - track % 3;
        let third = cross_v3(column((other + 1) % 3), column((other + 2) % 3));
        let column = |i: i32| if i == other { third } else { column(i) };
        Float3x3([column(0), column(1), column(2)])
    };
    // The change from the present rotation.
    let totmat = totmat.mul(&inverted3(&m.to_3x3().normalized()));
    let totmat = if totmat.determinant() == 0.0 { Float3x3::IDENTITY } else { totmat };
    turned(&totmat, m)
}

/// `distlimit_evaluate`.
fn distlimit(d: &mut dna::bDistLimitConstraint, target: &Float4x4, m: &Float4x4) -> Float4x4 {
    let dist = len_v3v3(m.location(), target.location());
    // The distance is taken at the first use.
    if d.dist == 0.0 {
        d.dist = dist;
    }
    let exact = if dist == 0.0 { 1.0 } else { d.dist / dist };
    let sfac = match d.mode {
        LIMITDIST_OUTSIDE => (dist <= d.dist).then_some(exact),
        LIMITDIST_INSIDE if dist >= d.dist => Some(exact),
        LIMITDIST_INSIDE if d.flag & LIMITDIST_USESOFT != 0 && dist >= d.dist - d.soft => {
            // Coming near, it slows down.
            let sfac = d.soft * (1.0 - (-(dist - d.dist) / d.soft).exp()) + d.dist;
            Some(if dist == 0.0 { sfac } else { sfac / dist })
        }
        LIMITDIST_INSIDE => None,
        _ => (!is_eqf(dist, d.dist)).then_some(exact),
    };
    match sfac {
        Some(sfac) => m.with_location(interp_v3(target.location(), m.location(), sfac)),
        None => *m,
    }
}

/// How much thicker something gets that is shortened: limited, softly or hard (the same in
/// `stretchto_evaluate` and the spline IK).
pub(crate) fn limit_bulge(mut bulge: f32, max: Option<f32>, min: Option<f32>, smooth: f32) -> f32 {
    const FRAC_PI_2: f32 = std::f32::consts::FRAC_PI_2;
    if bulge > 1.0
        && let Some(max) = max
    {
        let bulge_max = max_ff(max, 1.0);
        let hard = min_ff(bulge, bulge_max);
        let range = bulge_max - 1.0;
        let scale = if range > 0.0 { 1.0 / range } else { 0.0 };
        let soft = 1.0 + range * ((bulge - 1.0) * scale).atan() / FRAC_PI_2;
        bulge = interpf(soft, hard, smooth);
    }
    if bulge < 1.0
        && let Some(min) = min
    {
        let bulge_min = min.clamp(0.0, 1.0);
        let hard = max_ff(bulge, bulge_min);
        let range = 1.0 - bulge_min;
        let scale = if range > 0.0 { 1.0 / range } else { 0.0 };
        let soft = 1.0 - range * ((1.0 - bulge) * scale).atan() / FRAC_PI_2;
        bulge = interpf(soft, hard, smooth);
    }
    bulge
}

/// `stretchto_evaluate`.
fn stretchto(d: &mut dna::bStretchToConstraint, target: &Float4x4, m: &Float4x4) -> Float4x4 {
    let m = if d.plane == SWING_Y { m.orthogonalized_stable(1, false) } else { *m };
    let (mut m, size) = normalized_ex(&m);
    let column = |c: [f32; 4]| [c[0], c[1], c[2]];
    let (xx, zz) = (column(m.0[0]), column(m.0[2]));
    let (vec, dist) = normalize_v3(sub_v3(target.location(), m.location()));
    // Only Y is used as the length.
    let dist = safe_divide(dist, size[1]);
    // The length is taken at the first use.
    if d.orglength == 0.0 {
        d.orglength = dist;
    }
    let length = dist / d.orglength;
    let bulge = limit_bulge(
        (d.orglength / dist).powf(d.bulge),
        (d.flag & STRETCHTOCON_USE_BULGE_MAX != 0).then_some(d.bulge_max),
        (d.flag & STRETCHTOCON_USE_BULGE_MIN != 0).then_some(d.bulge_min),
        d.bulge_smooth,
    );
    let (x, z) = match d.volmode {
        VOLUME_XZ => (bulge.sqrt(), bulge.sqrt()),
        VOLUME_X => (bulge, 1.0),
        VOLUME_Z => (1.0, bulge),
        NO_VOLUME => (1.0, 1.0),
        _ => return m,
    };
    let size = mul_v3_v3(size, [x, length, z]);
    let mut set = |i: usize, v: Float3| {
        if let Some(c) = m.0.get_mut(i) {
            (c[0], c[1], c[2]) = (v[0], v[1], v[2]);
        }
    };
    match d.plane {
        SWING_Y => m = damptrack(&m, vec, TRACK_Y),
        PLANE_X => {
            let orth = normalize_v3(cross_v3(xx, vec)).0;
            set(1, vec);
            set(2, orth);
            set(0, normalize_v3(cross_v3(vec, orth)).0);
        }
        PLANE_Z => {
            let orth = normalize_v3(cross_v3(zz, vec)).0;
            set(1, vec);
            set(0, negate_v3(orth));
            set(2, normalize_v3(cross_v3(vec, orth)).0);
        }
        _ => {}
    }
    m.rescaled(size)
}

/// `minmax_evaluate`: the Floor constraint.
fn floor(d: &dna::bMinMaxConstraint, target: &Float4x4, m: &Float4x4) -> Float4x4 {
    let use_rotation = d.flag & MINMAX_USEROT != 0;
    let (mut obmat, tarmat) = if use_rotation { (inverted(target).mul(m), Float4x4::IDENTITY) } else { (*m, *target) };
    if !(0..6).contains(&d.minmaxflag) {
        return *m;
    }
    let axis = usize::try_from(d.minmaxflag % 3).unwrap_or(0);
    let at = |m: &Float4x4| m.0[3].get(axis).copied().unwrap_or(0.0);
    let (floor, own) = (at(&tarmat), at(&obmat) - d.offset);
    let is_below = if d.minmaxflag < 3 { floor > own } else { own > floor };
    if !is_below {
        return *m;
    }
    if let Some(v) = obmat.0[3].get_mut(axis) {
        *v = floor + d.offset;
    }
    if use_rotation { target.mul(&obmat) } else { m.with_location(obmat.location()) }
}

/// `clampto_evaluate`.
fn clampto(d: &dna::bClampToConstraint, t: &EvalObject<'_>, m: &Float4x4) -> Float4x4 {
    let own = m.location();
    let nowhere = m.with_location([0.0; 3]);
    let Some(c) = &t.curve else { return nowhere };
    let Some(path) = &c.path else { return nowhere };
    let [min, max] = c.curve.bounds().unwrap_or([[1e30; 3], [-1e30; 3]]);
    // The main axis: the longest side of the curve.
    let axis = if d.flag == CLAMPTO_AUTO {
        let size = sub_v3(max, min);
        if size[2] > size[0] && size[2] > size[1] {
            2
        } else if size[1] > size[0] && size[1] > size[2] {
            1
        } else {
            0
        }
    } else {
        usize::try_from(d.flag - 1).unwrap_or(0)
    };
    let at = |v: Float3| v.get(axis).copied().unwrap_or(0.0);
    let (own, min, max) = (at(own), at(min), at(max));
    let len = max - min;
    let curvetime = if d.flag2 & CLAMPTO_CYCLIC != 0 {
        // The curve goes on and on.
        if is_eqf(len, 0.0) {
            0.0
        } else if own < min {
            (own - (min - ((min - own) / len).ceil() * len)) / len
        } else if own > max {
            (own - (max + ((own - max) / len).trunc() * len)) / len
        } else {
            (own - min) / len
        }
    } else if own <= min {
        0.0
    } else if own >= max {
        1.0
    } else if is_eqf(len, 0.0) {
        0.0
    } else {
        (own - min) / len
    };
    match path.where_is(curvetime) {
        Some(p) => m.with_location(t.object_to_world.mul(&Float4x4::IDENTITY.with_location(p.vec)).location()),
        None => nowhere,
    }
}

/// `transform_evaluate`: the Transformation constraint.
fn transform(d: &dna::bTransformConstraint, target: &Float4x4, m: &Float4x4, cob_order: i32) -> Float4x4 {
    let (mut dvec, from_min, from_max) = match d.from {
        TRANS_SCALE => {
            let size = target.to_size();
            // Negative scales are only seen when all are.
            let size = if target.is_negative() { negate_v3(size) } else { size };
            (size, d.from_min_scale, d.from_max_scale)
        }
        TRANS_ROTATION => {
            let [_, x, y, z] = target_matrix_to_rot_channels(target, cob_order, d.from_rotation_mode, None, true);
            ([x, y, z], d.from_min_rot, d.from_max_rot)
        }
        _ => (target.location(), d.from_min, d.from_max),
    };
    let order = if d.to == TRANS_ROTATION { chosen_order(d.to_euler_order, cob_order) } else { cob_order };
    let (mut loc, mut rot, mut size) = m.to_loc_rot_size();
    // Where the target is in the range, 0 to 1 except when it is extrapolated.
    for ((v, min), max) in dvec.iter_mut().zip(from_min).zip(from_max) {
        if d.expo == 0 {
            *v = clamp(*v, min, max);
        }
        *v = if max - min == 0.0 { 0.0 } else { (*v - min) / (max - min) };
    }
    let to = |min: Float3, max: Float3| {
        let mut out = [0.0; 3];
        for ((o, map), (min, max)) in out.iter_mut().zip(d.map).zip(min.into_iter().zip(max)) {
            *o = min + (dvec.get(usize::from(map)).copied().unwrap_or(0.0) * (max - min));
        }
        out
    };
    match d.to {
        TRANS_SCALE => {
            let newsize = to(d.to_min_scale, d.to_max_scale);
            size = if d.mix_mode_scale == TRANS_MIXSCALE_MULTIPLY { mul_v3_v3(size, newsize) } else { newsize };
        }
        TRANS_ROTATION => {
            let neweul = to(d.to_min_rot, d.to_max_rot);
            rot = match d.mix_mode_rot {
                TRANS_MIXROT_REPLACE => eulo_to_mat3(neweul, order),
                TRANS_MIXROT_BEFORE => eulo_to_mat3(neweul, order).mul(&rot),
                TRANS_MIXROT_AFTER => rot.mul(&eulo_to_mat3(neweul, order)),
                _ => eulo_to_mat3(add_v3(neweul, mat3_to_eulo(order, &rot)), order),
            };
        }
        _ => {
            let newloc = to(d.to_min, d.to_max);
            loc = if d.mix_mode_loc == TRANS_MIXLOC_REPLACE { newloc } else { add_v3(loc, newloc) };
        }
    }
    Float4x4::from_loc_rot_size(loc, &rot, size)
}

/// `track_dir_vecs`.
fn track_dir(axis: i32) -> Float3 {
    match axis {
        TRACK_X => [1.0, 0.0, 0.0],
        TRACK_Y => [0.0, 1.0, 0.0],
        TRACK_Z => [0.0, 0.0, 1.0],
        TRACK_N_X => [-1.0, 0.0, 0.0],
        TRACK_N_Y => [0.0, -1.0, 0.0],
        _ => [0.0, 0.0, -1.0],
    }
}

/// `damptrack_do_transform`: turns a matrix the shortest way until an axis points along a vector.
pub(crate) fn damptrack(m: &Float4x4, tarvec: Float3, track_axis: i32) -> Float4x4 {
    let (tarvec, len) = normalize_v3(tarvec);
    if len == 0.0 {
        return *m;
    }
    let dir = track_dir(track_axis);
    let (mut obvec, len) = normalize_v3(m.transform_direction(dir));
    if len == 0.0 {
        obvec = dir;
    }
    let mut rangle = dot_v3(obvec, tarvec).clamp(-1.0, 1.0).acos();
    let (mut raxis, norm) = normalize_v3(cross_high_precision(obvec, tarvec));
    if norm < f32::EPSILON {
        // The same direction, or the opposite one: turn half around then.
        if f64::from(rangle.abs()) < PI - f64::from(0.01f32) {
            return *m;
        }
        rangle = PI as f32;
        let (axis, len) = normalize_v3(cross_v3(obvec, m.transform_direction(track_dir((track_axis + 1) % 6))));
        if len == 0.0 {
            return *m;
        }
        raxis = axis;
    } else if norm < 0.1 {
        // Near 0 and 180 degrees the sine is more precise.
        rangle = if f64::from(rangle) > PI / 2.0 { (PI - f64::from(norm.asin())) as f32 } else { norm.asin() };
    }
    let rmat = axis_angle_normalized_to_mat3(raxis, rangle.sin(), rangle.cos());
    rmat.mul(&m.to_3x3()).to_4x4().with_location(m.location())
}

/// `pivotcon_evaluate`.
fn pivot(d: &dna::bPivotConstraint, target: Option<Float4x4>, m: &Float4x4, order: i32) -> Float4x4 {
    let rot_axis = d.rotAxis.clamp(PIVOTCON_AXIS_NONE, PIVOTCON_AXIS_Z);
    // It can be for one direction of one angle only.
    if rot_axis != PIVOTCON_AXIS_NONE {
        let rot = mat4_to_eulo(order, m);
        let angle = usize::try_from(rot_axis % 3).ok().and_then(|i| rot.get(i)).copied().unwrap_or(0.0);
        if if rot_axis < PIVOTCON_AXIS_X { angle > 0.0 } else { angle < 0.0 } {
            return *m;
        }
    }
    let loc = m.location();
    let mut pivot = match target {
        Some(t) => add_v3(t.location(), d.offset),
        None if d.flag & PIVOTCON_FLAG_OFFSET_ABS == 0 => add_v3(loc, d.offset),
        None => d.offset,
    };
    // The rotation is done around the pivot too.
    let rot = m.to_3x3().normalized();
    let (axis, angle) = quat_to_axis_angle(mat3_normalized_to_quat(&rot));
    if angle != 0.0 {
        pivot = sub_v3(pivot, project_v3(sub_v3(pivot, loc), axis));
    }
    m.with_location(add_v3(pivot, rot.mul_v3(sub_v3(loc, pivot))))
}

/// `armdef_evaluate`: the Armature constraint; nothing when a target with a weight is missing.
fn armature(cob: &ConstraintOb<'_>, d: &ArmatureConstraint, m: &Float4x4) -> Option<Float4x4> {
    let use_envelopes = d.flag & CONSTRAINT_ARMATURE_ENVELOPE != 0;
    let mut sum =
        Sum { mat: Float4x4::ZERO, dq: (d.flag & CONSTRAINT_ARMATURE_QUATERNION != 0).then(DualQuat::default) };
    let mut totweight = 0.0f32;
    // Deformed where the bone is at rest.
    let input_co = match cob.bone().filter(|_| d.flag & CONSTRAINT_ARMATURE_CUR_LOCATION == 0) {
        Some(bone) => cob.ob.object_to_world.transform_point(bone.arm_head),
        None => m.location(),
    };
    for ct in &d.targets {
        if ct.weight <= 0.0 {
            continue;
        }
        let tar = cob.objects.get(ct.tar)?;
        let (arm, pose) = tar.posed()?;
        let i = arm.find(&str_of(&ct.subtarget))?;
        let (bone, pchan) = (arm.bone(i), pose.at(i));
        // `armdef_accumulate_bone`.
        let obmat = &tar.object_to_world;
        let iobmat = inverted(obmat);
        let co = iobmat.transform_point(input_co);
        let mut weight = ct.weight;
        if use_envelopes || bone.flag & BONE_MULT_VG_ENV != 0 {
            weight *= distfactor_to_bone(co, bone);
        }
        match pchan.bbone.as_ref().filter(|b| bone.segments() > 1 && b.segments() == bone.segments()) {
            Some(cache) => {
                let (index, blend) = bbone_deform_segment_index(bone, cache, co);
                for (i, w) in [(index, weight * (1.0 - blend)), (index + 1, weight * blend)] {
                    let (Some(rest), Some(mat)) = (cache.rest_mats.get(i), cache.deform_mats.get(i + 1)) else {
                        continue;
                    };
                    sum.accumulate(obmat, &iobmat, || bone.arm_mat.mul(rest), mat, input_co, w);
                }
            }
            None => sum.accumulate(obmat, &iobmat, || bone.arm_mat, &pchan.chan_mat, input_co, weight),
        }
        totweight += weight;
    }
    if totweight <= 0.0 {
        return None;
    }
    let sum = match &mut sum.dq {
        Some(dq) => {
            dq.normalize(totweight);
            dq.to_mat4()
        }
        None => sum.mat.mul_fl(1.0 / totweight),
    };
    Some(sum.mul(m))
}

/// The weighted transforms of the bones of an Armature constraint.
struct Sum {
    mat: Float4x4,
    dq: Option<DualQuat>,
}

impl Sum {
    /// `armdef_accumulate_matrix`.
    fn accumulate(
        &mut self,
        obmat: &Float4x4,
        iobmat: &Float4x4,
        basemat: impl Fn() -> Float4x4,
        bonemat: &Float4x4,
        pivot: Float3,
        weight: f32,
    ) {
        if weight == 0.0 {
            return;
        }
        // The change in the world.
        let mat = obmat.mul(bonemat).mul(iobmat);
        match &mut self.dq {
            Some(dq) => {
                let base = obmat.mul(&basemat()).orthogonalized_stable(1, true);
                dq.add_weighted_pivot(&mat4_to_dquat(&base, &mat), pivot, weight, true);
            }
            None => self.mat = self.mat.add(&mat.mul_fl(weight)),
        }
    }
}

// The Action constraint.

/// The transform an Action gives to something that has none (`what_does_obaction`): the object's
/// own properties, or those of one bone.
struct WorkTransform<'a> {
    /// In front of the paths.
    prefix: Option<&'a str>,
    /// Location, angles, quaternion, angle and axis, scale, and the same as deltas.
    values: [[f32; 4]; 10],
}

const WORK_PATHS: [(&str, usize, MixMode); 10] = [
    ("location", 3, MixMode::Add),
    ("rotation_euler", 3, MixMode::Add),
    ("rotation_quaternion", 4, MixMode::Quaternion),
    ("rotation_axis_angle", 4, MixMode::AxisAngle),
    ("scale", 3, MixMode::Multiply),
    ("delta_location", 3, MixMode::Add),
    ("delta_rotation_euler", 3, MixMode::Add),
    ("delta_rotation_quaternion", 4, MixMode::Quaternion),
    ("delta_rotation_axis_angle", 4, MixMode::AxisAngle),
    ("delta_scale", 3, MixMode::Multiply),
];

impl AnimatedData for WorkTransform<'_> {
    fn resolve(&mut self, rna_path: &str) -> Option<PropId> {
        let name = match self.prefix {
            Some(prefix) => {
                let (bone, rest) = rna_path.strip_prefix("pose.bones[\"")?.split_once("\"].")?;
                (bone == prefix).then_some(rest)?
            }
            None => rna_path,
        };
        WORK_PATHS.iter().position(|(n, ..)| *n == name).and_then(|i| PropId::try_from(i).ok())
    }

    fn info(&self, prop: PropId) -> PropInfo {
        let (_, array_length, mix_mode) = WORK_PATHS.get(prop as usize).copied().unwrap_or(("", 0, MixMode::Add));
        PropInfo { kind: PropKind::Float, subtype: PropSubType::Other, array_length, mix_mode }
    }

    fn default_value(&self, _: PropId, _: usize) -> f32 {
        0.0
    }

    fn read(&self, prop: PropId, index: usize) -> f32 {
        self.values.get(prop as usize).and_then(|v| v.get(index)).copied().unwrap_or(0.0)
    }

    fn write(&mut self, prop: PropId, index: usize, value: f32) {
        if let Some(v) = self.values.get_mut(prop as usize).and_then(|v| v.get_mut(index)) {
            *v = value;
        }
    }
}

/// `actcon_get_tarmat` and `actcon_evaluate`.
fn action(cob: &ConstraintOb<'_>, con: &Constraint, d: &dna::bActionConstraint, m: &Float4x4) -> Float4x4 {
    let use_eval_time = d.flag & ACTCON_USE_EVAL_TIME != 0;
    let has_target = cob.objects.get(d.tar).is_some();
    if !has_target && !use_eval_time {
        return *m;
    }
    let t = action_target(cob, con, d, use_eval_time).unwrap_or(Float4x4::IDENTITY);
    match d.mix_mode {
        ACTCON_MIX_REPLACE => t,
        ACTCON_MIX_BEFORE_FULL => t.mul(m),
        ACTCON_MIX_AFTER_FULL => m.mul(&t),
        ACTCON_MIX_BEFORE => mul_aligned_scale(&t, m),
        ACTCON_MIX_AFTER => mul_aligned_scale(m, &t),
        ACTCON_MIX_BEFORE_SPLIT => mul_split_channels(&t, m),
        ACTCON_MIX_AFTER_SPLIT => mul_split_channels(m, &t),
        _ => *m,
    }
}

/// The transform the Action gives at the time the target asks for.
fn action_target(
    cob: &ConstraintOb<'_>,
    con: &Constraint,
    d: &dna::bActionConstraint,
    use_eval_time: bool,
) -> Option<Float4x4> {
    let act = cob.actions.get(d.act)?;
    let s = if use_eval_time {
        d.eval_time
    } else {
        let targets = con.targets();
        let t = cob.target_matrix(con, targets.first()?, 0)?;
        let vec = match d.r#type {
            ..10 => mat4_to_eulo(1, &t).map(|a| a * (180.0 / PI) as f32),
            10..20 => t.to_size(),
            _ => t.location(),
        };
        let range = d.max - d.min;
        match usize::try_from(d.r#type % 10).ok().and_then(|i| vec.get(i)).filter(|_| range != 0.0) {
            Some(v) => (v - d.min) / range,
            None => 0.0,
        }
    };
    let t = (clamp(s, 0.0, 1.0) * (d.end - d.start) as f32) + d.start as f32;

    let slot = d.action_slot_handle;
    let mut values = [[0.0; 4]; 10];
    values[4] = [1.0; 4];
    values[9] = [1.0; 4];
    let bone = cob.pchan.filter(|_| d.flag & ACTCON_BONE_USE_OBJECT_ACTION == 0);
    let Some((i, (arm, pose))) = bone.zip(cob.ob.posed()) else {
        let mut work = WorkTransform { prefix: None, values };
        evaluate_and_apply_action(&mut work, &mut AnimCache::new(), act, slot, t);
        return Some(work_object(&cob.ob.ob, &work.values).to_mat4());
    };
    // The bone's own values start from nothing.
    (values[2], values[3]) = ([1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]);
    let pchan = pose.at(i);
    let mut work = WorkTransform { prefix: Some(&pchan.name), values };
    let bag = act.channelbag_for_slot(slot);
    match bag.and_then(|b| Some((b, b.groups.get(b.channel_group_find(&pchan.name)?)?))) {
        Some((bag, group)) => {
            // `animsys_evaluate_action_group`.
            if group.flag & crate::anim_enums::AGRP_MUTED == 0 {
                let context = DriverContext::at(t);
                for fcu in bag.fcurves.get(group.range()).unwrap_or(&[]) {
                    if fcu.flag & crate::anim_enums::FCURVE_MUTED != 0 || fcurve_is_empty(fcu) {
                        continue;
                    }
                    if let Some((prop, index)) = resolve_path(&mut work, &fcu.rna_path, fcu.array_index) {
                        write_to_prop(&mut work, prop, index, calculate_fcurve(fcu, &context));
                    }
                }
            }
        }
        None => evaluate_and_apply_action(&mut work, &mut AnimCache::new(), act, slot, t),
    }
    let v = &work.values;
    let mut tchan: PoseChannel = pchan.clone();
    let three = |v: [f32; 4]| [v[0], v[1], v[2]];
    (tchan.loc, tchan.eul, tchan.quat, tchan.scale) = (three(v[0]), three(v[1]), v[2], three(v[4]));
    (tchan.rotAngle, tchan.rotAxis) = (v[3][0], [v[3][1], v[3][2], v[3][3]]);
    Some(tchan.to_mat4(arm.bone(i)))
}

/// An object with nothing but the values of an Action.
fn work_object(ob: &Object, v: &[[f32; 4]; 10]) -> Object {
    let three = |v: [f32; 4]| [v[0], v[1], v[2]];
    let axis = |v: [f32; 4]| [v[1], v[2], v[3]];
    Object {
        loc: three(v[0]),
        rot: three(v[1]),
        quat: v[2],
        rot_angle: v[3][0],
        rot_axis: axis(v[3]),
        scale: three(v[4]),
        dloc: three(v[5]),
        drot: three(v[6]),
        dquat: v[7],
        drot_angle: v[8][0],
        drot_axis: axis(v[8]),
        dscale: three(v[9]),
        rotmode: if ob.rotmode == 0 || ob.rotmode.abs() <= 6 { ob.rotmode } else { i64::from(ROT_MODE_EUL) },
        ..ob.clone()
    }
}

// The Geometry Attribute constraint.

/// `geometry_attribute_get_tarmat` and `geometry_attribute_evaluate`, for meshes. **Seam:** other
/// geometry, and what modifiers make.
fn geometry_attribute(d: &GeometryAttribute, t: &EvalObject<'_>, m: &Float4x4) -> Float4x4 {
    let a = &d.dna;
    let target =
        t.mesh.as_ref().and_then(|mesh| sample_attribute(mesh, a, &d.attribute_name)).unwrap_or(Float4x4::IDENTITY);
    // What isn't copied stays when the matrix is replaced.
    let base = if a.mix_mode == CON_ATTRIBUTE_MIX_REPLACE { *m } else { Float4x4::IDENTITY };
    let (mut loc, mut rot, mut size) = base.to_loc_rot_size();
    let (next_loc, next_rot, next_size) = target.to_loc_rot_size();
    let result = match a.data_type {
        CON_ATTRIBUTE_VECTOR => Float4x4::from_loc_rot_size(next_loc, &rot, size),
        CON_ATTRIBUTE_QUATERNION => Float4x4::from_loc_rot_size(loc, &next_rot, size),
        CON_ATTRIBUTE_4X4MATRIX if a.flags & (MIX_LOC | MIX_ROT | MIX_SCALE) == MIX_LOC | MIX_ROT | MIX_SCALE => target,
        CON_ATTRIBUTE_4X4MATRIX => {
            if a.flags & MIX_LOC != 0 {
                loc = next_loc;
            }
            if a.flags & MIX_ROT != 0 {
                rot = next_rot;
            }
            if a.flags & MIX_SCALE != 0 {
                size = next_size;
            }
            Float4x4::from_loc_rot_size(loc, &rot, size)
        }
        _ => base,
    };
    let result = match a.mix_mode {
        CON_ATTRIBUTE_MIX_REPLACE => result,
        CON_ATTRIBUTE_MIX_BEFORE_FULL => result.mul(m),
        CON_ATTRIBUTE_MIX_AFTER_FULL => m.mul(&result),
        CON_ATTRIBUTE_MIX_BEFORE_SPLIT => mul_split_channels(&result, m),
        CON_ATTRIBUTE_MIX_AFTER_SPLIT => mul_split_channels(m, &result),
        _ => *m,
    };
    if a.apply_target_transform != 0 { t.object_to_world.mul(&result) } else { result }
}

/// Values of a type whose mean isn't the mean of its numbers, in another domain of a mesh
/// (`adapt_mesh_attribute_domain`). Corners have the value of their vertex or face, edges are between
/// their two vertices, and all others have the mean of what is on them.
fn mixed<K: Kind>(mesh: &Mesh<'_>, src: &[K::Value], from: AttrDomain, to: AttrDomain) -> Option<Vec<K::Value>> {
    use AttrDomain::{Corner, Edge, Face, Point};
    let at = |i: i32| src.get(usize::try_from(i).ok()?).copied();
    if (from, to) == (Point, Edge) {
        return mesh.edges.iter().map(|&[a, b]| Some(K::mix2(0.5, at(a)?, at(b)?))).collect();
    }
    let mut sums = vec![(K::ZERO, 0.0f32); domain_size(mesh, to)];
    let mut copies = vec![K::DEFAULT; if to == Corner { sums.len() } else { 0 }];
    for_each_pair(mesh, from, to, &mut |to, from| {
        let (Ok(to), Some(v)) = (usize::try_from(to), at(from)) else { return };
        if let Some(copy) = copies.get_mut(to) {
            *copy = v;
        }
        if let Some((sum, total)) = sums.get_mut(to) {
            (*sum, *total) = (K::add(*sum, v, 1.0), *total + 1.0);
        }
    })?;
    if to == Corner && matches!(from, Point | Face) {
        return Some(copies);
    }
    let mean = |(sum, total): (K::Sum, f32)| if total > 0.0 { K::finish(sum, 1.0 / total) } else { K::DEFAULT };
    Some(sums.into_iter().map(mean).collect())
}

/// The values of an attribute in a domain.
fn values_on(mesh: &Mesh<'_>, a: &Attribute<'_>, to: AttrDomain) -> Option<AttrValues<'static>> {
    let values = a.data.values();
    if a.domain != to && values.len() == domain_size(mesh, a.domain) {
        match values {
            AttrValues::Float4x4(v) => {
                return Some(AttrValues::Float4x4(mixed::<Matrix>(mesh, v, a.domain, to)?.into()));
            }
            AttrValues::Quaternion(v) => {
                return Some(AttrValues::Quaternion(mixed::<Quaternion>(mesh, v, a.domain, to)?.into()));
            }
            _ => {}
        }
    }
    adapt_domain(mesh, values, a.domain, to)
}

/// The matrix that an attribute of a mesh gives for one element, read as the type the constraint
/// wants (`value_attribute_to_matrix`). **Not yet:** colours in bytes.
fn sample_attribute(m: &EvalMesh<'_>, d: &dna::bGeometryAttributeConstraint, name: &str) -> Option<Float4x4> {
    let mesh = &m.mesh;
    let to = AttrDomain::from_dna(i64::from(d.domain))?;
    let last = domain_size(mesh, to).checked_sub(1)?;
    let mut i = usize::try_from(d.sample_index).unwrap_or(0).min(last);
    // Generic attributes, else a vertex group of that name.
    let sizes = [mesh.verts_num(), mesh.edges.len(), mesh.faces_num(), mesh.corners_num()];
    let storage = AttributeStorage::read_mesh(m.block, sizes);
    let values = match storage.lookup(name) {
        Some(Attribute { data: AttrData::Single(v), .. }) => {
            i = 0;
            v.clone().into_owned()
        }
        Some(a) => values_on(mesh, a, to)?,
        None => {
            let group = m.vertex_group(name)?;
            let weight = |i| defvert_find(m.deform_verts.vert(i), group).unwrap_or(0.0);
            let weights: Vec<f32> = (0..mesh.verts_num()).map(weight).collect();
            adapt_domain(mesh, &AttrValues::Float(weights.into()), AttrDomain::Point, to)?
        }
    };
    // `type_conversions.cc`, as far as it leads to the three types.
    let flat = |[x, y]: [f32; 2]| [x, y, 0.0];
    match (d.data_type, &values) {
        (CON_ATTRIBUTE_QUATERNION, AttrValues::Quaternion(v)) => Some(quat_to_mat3(normalize_qt(*v.get(i)?)).to_4x4()),
        (CON_ATTRIBUTE_QUATERNION, AttrValues::Float4x4(v)) => {
            Some(quat_to_mat3(normalize_qt(mat4_to_quat(&Float4x4(*v.get(i)?)))).to_4x4())
        }
        (CON_ATTRIBUTE_4X4MATRIX, AttrValues::Quaternion(v)) => Some(quat_to_mat3(*v.get(i)?).to_4x4()),
        (CON_ATTRIBUTE_4X4MATRIX, AttrValues::Float4x4(v)) => Some(Float4x4(*v.get(i)?)),
        (CON_ATTRIBUTE_4X4MATRIX, _) => None,
        (CON_ATTRIBUTE_QUATERNION, _) => {
            let angles = match &values {
                AttrValues::Float(v) => [*v.get(i)?; 3],
                AttrValues::Float2(v) => flat(*v.get(i)?),
                AttrValues::Float3(v) => *v.get(i)?,
                _ => return None,
            };
            Some(quat_to_mat3(normalize_qt(eulo_to_quat(angles, 1))).to_4x4())
        }
        _ => {
            let vec = match &values {
                AttrValues::Float(v) => [*v.get(i)?; 3],
                AttrValues::Int32(v) => [*v.get(i)? as f32; 3],
                AttrValues::Int8(v) => [f32::from(*v.get(i)?); 3],
                AttrValues::Bool(v) => [f32::from(u8::from(*v.get(i)? != 0)); 3],
                AttrValues::Float2(v) => flat(*v.get(i)?),
                AttrValues::Int32_2D(v) => flat(v.get(i)?.map(|x| x as f32)),
                AttrValues::Int16_2D(v) => flat(v.get(i)?.map(f32::from)),
                AttrValues::Float3(v) => *v.get(i)?,
                AttrValues::Float4(v) | AttrValues::ColorFloat(v) => {
                    let [x, y, z, _] = *v.get(i)?;
                    [x, y, z]
                }
                AttrValues::Quaternion(v) => quat_to_eulo(1, *v.get(i)?),
                _ => return None,
            };
            Some(Float4x4::IDENTITY.with_location(vec))
        }
    }
}

/// `mul_m4_m4m4_aligned_scale`: `a * b` without shear: the scales are multiplied apart.
fn mul_aligned_scale(a: &Float4x4, b: &Float4x4) -> Float4x4 {
    let ((_, rot_a, size_a), (loc_b, rot_b, size_b)) = (a.to_loc_rot_size(), b.to_loc_rot_size());
    Float4x4::from_loc_rot_size(a.transform_point(loc_b), &rot_a.mul(&rot_b), mul_v3_v3(size_a, size_b))
}

/// `mul_m4_m4m4_split_channels`: locations added, rotations and scales multiplied.
fn mul_split_channels(a: &Float4x4, b: &Float4x4) -> Float4x4 {
    let ((loc_a, rot_a, size_a), (loc_b, rot_b, size_b)) = (a.to_loc_rot_size(), b.to_loc_rot_size());
    Float4x4::from_loc_rot_size(add_v3(loc_a, loc_b), &rot_a.mul(&rot_b), mul_v3_v3(size_a, size_b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angles_are_limited_the_short_way_around() {
        let deg = |a: f32| a.to_radians();
        let near = |a: f32, b: f32| assert!((a - b).abs() < 1e-5, "{a} {b}");
        near(clamp_angle(deg(50.0), deg(-10.0), deg(40.0)), deg(40.0));
        near(clamp_angle(deg(20.0), deg(-10.0), deg(40.0)), deg(20.0));
        // A range over 180 degrees.
        near(clamp_angle(deg(-175.0), deg(170.0), deg(200.0)), deg(-175.0));
        near(clamp_angle(deg(100.0), deg(170.0), deg(200.0)), deg(170.0));
        near(clamp_angle(deg(100.0), deg(-200.0), deg(200.0)), deg(100.0));
        near(clamp_angle(deg(100.0), deg(30.0), deg(20.0)), deg(30.0));
    }

    #[test]
    fn damped_track_points_at_the_target() {
        let m = Float4x4::from_loc_eulo_size([1.0, 2.0, 3.0], [0.3, -0.7, 2.0], [1.0, 2.0, 0.5], 1);
        for axis in 0..6 {
            for v in [[1.0, 0.0, 0.0], [0.2, -3.0, 1.0], m.transform_direction(track_dir(axis))] {
                let r = damptrack(&m, v, axis);
                let d = normalize_v3(r.transform_direction(track_dir(axis))).0;
                assert!(len_v3v3(d, normalize_v3(v).0) < 1e-5, "{axis} {v:?}: {d:?}");
                assert_eq!(r.location(), m.location());
            }
            let back = negate_v3(m.transform_direction(track_dir(axis)));
            let d = normalize_v3(damptrack(&m, back, axis).transform_direction(track_dir(axis))).0;
            assert!(len_v3v3(d, normalize_v3(back).0) < 1e-5);
        }
    }
}
