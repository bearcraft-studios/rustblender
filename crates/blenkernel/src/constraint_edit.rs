// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/constraint.cc (v5.3.1): the settings new constraints
// start with, stacks of them, and `BKE_constraint_apply_for_object` and `_for_pose`.

//! Adding constraints to stacks, taking them away and applying them.

use crate::action::Actions;
use crate::armature::PoseChannel;
use crate::constraint::{ArmatureConstraint, Constraint, ConstraintData, ConstraintOb, GeometryAttribute, SplineIk};
use crate::object_eval::EvalObjects;
use crate::rig_enums::*;
use blenlib::Float4x4;
use blenlib::string_utils::uniquename;
use bytemuck::Zeroable;
use dna::Ptr;

/// The name a type of constraint has for people (`bConstraintTypeInfo::name`); nothing for types
/// that aren't ported.
#[must_use]
pub fn type_name(kind: i16) -> Option<&'static str> {
    Some(match kind {
        CONSTRAINT_TYPE_CHILDOF => "Child Of",
        CONSTRAINT_TYPE_TRACKTO => "Track To",
        CONSTRAINT_TYPE_KINEMATIC => "IK",
        CONSTRAINT_TYPE_FOLLOWPATH => "Follow Path",
        CONSTRAINT_TYPE_ROTLIMIT => "Limit Rotation",
        CONSTRAINT_TYPE_LOCLIMIT => "Limit Location",
        CONSTRAINT_TYPE_SIZELIMIT => "Limit Scale",
        CONSTRAINT_TYPE_ROTLIKE => "Copy Rotation",
        CONSTRAINT_TYPE_LOCLIKE => "Copy Location",
        CONSTRAINT_TYPE_SIZELIKE => "Copy Scale",
        CONSTRAINT_TYPE_ACTION => "Action",
        CONSTRAINT_TYPE_LOCKTRACK => "Locked Track",
        CONSTRAINT_TYPE_DISTLIMIT => "Limit Distance",
        CONSTRAINT_TYPE_STRETCHTO => "Stretch To",
        CONSTRAINT_TYPE_MINMAX => "Floor",
        CONSTRAINT_TYPE_CLAMPTO => "Clamp To",
        CONSTRAINT_TYPE_TRANSFORM => "Transformation",
        CONSTRAINT_TYPE_SHRINKWRAP => "Shrinkwrap",
        CONSTRAINT_TYPE_DAMPTRACK => "Damped Track",
        CONSTRAINT_TYPE_SPLINEIK => "Spline IK",
        CONSTRAINT_TYPE_TRANSLIKE => "Copy Transforms",
        CONSTRAINT_TYPE_SAMEVOL => "Maintain Volume",
        CONSTRAINT_TYPE_PIVOT => "Pivot",
        CONSTRAINT_TYPE_ARMATURE => "Armature",
        CONSTRAINT_TYPE_GEOMETRY_ATTRIBUTE => "Geometry Attribute",
        _ => return None,
    })
}

/// The settings a new constraint has (the `new_data` functions).
fn new_data(kind: i16, for_bone: bool) -> Option<ConstraintData> {
    use ConstraintData as C;
    let unit = Float4x4::IDENTITY.0;
    Some(match kind {
        CONSTRAINT_TYPE_CHILDOF => {
            let flag = CHILDOF_ALL | CHILDOF_SET_INVERSE;
            C::ChildOf(Box::new(dna::bChildOfConstraint { flag, invmat: unit, ..Zeroable::zeroed() }))
        }
        CONSTRAINT_TYPE_TRACKTO => C::TrackTo(Box::new(dna::bTrackToConstraint {
            reserved1: TRACK_N_Z,
            reserved2: UP_Y,
            ..Zeroable::zeroed()
        })),
        CONSTRAINT_TYPE_KINEMATIC => C::Kinematic(Box::new(dna::bKinematicConstraint {
            weight: 1.0,
            orientweight: 1.0,
            iterations: 500,
            dist: 1.0,
            flag: CONSTRAINT_IK_TIP | CONSTRAINT_IK_STRETCH | CONSTRAINT_IK_POS,
            ..Zeroable::zeroed()
        })),
        CONSTRAINT_TYPE_FOLLOWPATH => {
            C::FollowPath(dna::bFollowPathConstraint { trackflag: 1, upflag: 2, ..Zeroable::zeroed() })
        }
        CONSTRAINT_TYPE_ROTLIMIT => C::RotLimit(Zeroable::zeroed()),
        CONSTRAINT_TYPE_LOCLIMIT => C::LocLimit(Zeroable::zeroed()),
        CONSTRAINT_TYPE_SIZELIMIT => C::SizeLimit(Zeroable::zeroed()),
        CONSTRAINT_TYPE_ROTLIKE => C::RotLike(Box::new(dna::bRotateLikeConstraint {
            flag: ROTLIKE_X | ROTLIKE_Y | ROTLIKE_Z,
            ..Zeroable::zeroed()
        })),
        CONSTRAINT_TYPE_LOCLIKE => C::LocLike(Box::new(dna::bLocateLikeConstraint {
            flag: LOCLIKE_X | LOCLIKE_Y | LOCLIKE_Z,
            ..Zeroable::zeroed()
        })),
        CONSTRAINT_TYPE_SIZELIKE => C::SizeLike(Box::new(dna::bSizeLikeConstraint {
            flag: SIZELIKE_X | SIZELIKE_Y | SIZELIKE_Z | SIZELIKE_MULTIPLY,
            power: 1.0,
            ..Zeroable::zeroed()
        })),
        CONSTRAINT_TYPE_ACTION => C::Action(Box::new(dna::bActionConstraint {
            r#type: 20,
            mix_mode: if for_bone { ACTCON_MIX_BEFORE_SPLIT } else { ACTCON_MIX_AFTER },
            ..Zeroable::zeroed()
        })),
        CONSTRAINT_TYPE_LOCKTRACK => C::LockTrack(Box::new(dna::bLockTrackConstraint {
            trackflag: TRACK_Y,
            lockflag: LOCK_Z,
            ..Zeroable::zeroed()
        })),
        CONSTRAINT_TYPE_DISTLIMIT => C::DistLimit(Box::new(Zeroable::zeroed())),
        CONSTRAINT_TYPE_STRETCHTO => C::StretchTo(Box::new(dna::bStretchToConstraint {
            plane: SWING_Y,
            bulge: 1.0,
            bulge_max: 1.0,
            bulge_min: 1.0,
            ..Zeroable::zeroed()
        })),
        CONSTRAINT_TYPE_MINMAX => {
            C::MinMax(Box::new(dna::bMinMaxConstraint { minmaxflag: TRACK_Z, ..Zeroable::zeroed() }))
        }
        CONSTRAINT_TYPE_CLAMPTO => C::ClampTo(Zeroable::zeroed()),
        CONSTRAINT_TYPE_TRANSFORM => C::Transform(Box::new(dna::bTransformConstraint {
            map: [0, 1, 2],
            from_min_scale: [1.0; 3],
            from_max_scale: [1.0; 3],
            to_min_scale: [1.0; 3],
            to_max_scale: [1.0; 3],
            ..Zeroable::zeroed()
        })),
        CONSTRAINT_TYPE_SHRINKWRAP => C::Shrinkwrap(dna::bShrinkwrapConstraint {
            projAxis: 2,
            projAxisSpace: CONSTRAINT_SPACE_LOCAL,
            ..Zeroable::zeroed()
        }),
        CONSTRAINT_TYPE_DAMPTRACK => {
            C::DampTrack(Box::new(dna::bDampTrackConstraint { trackflag: TRACK_Y, ..Zeroable::zeroed() }))
        }
        CONSTRAINT_TYPE_SPLINEIK => C::SplineIk(Box::new(SplineIk {
            dna: dna::bSplineIKConstraint {
                chainlen: 1,
                bulge: 1.0,
                bulge_max: 1.0,
                bulge_min: 1.0,
                yScaleMode: CONSTRAINT_SPLINEIK_YS_FIT_CURVE,
                flag: CONSTRAINT_SPLINEIK_USE_ORIGINAL_SCALE,
                ..Zeroable::zeroed()
            },
            points: Vec::new(),
        })),
        CONSTRAINT_TYPE_TRANSLIKE => C::TransLike(Box::new(Zeroable::zeroed())),
        CONSTRAINT_TYPE_SAMEVOL => {
            C::SameVolume(dna::bSameVolumeConstraint { free_axis: SAMEVOL_Y, volume: 1.0, ..Zeroable::zeroed() })
        }
        CONSTRAINT_TYPE_PIVOT => C::Pivot(Box::new(Zeroable::zeroed())),
        CONSTRAINT_TYPE_ARMATURE => C::Armature(Box::new(ArmatureConstraint { flag: 0, targets: Vec::new() })),
        CONSTRAINT_TYPE_GEOMETRY_ATTRIBUTE => C::GeometryAttribute(Box::new(GeometryAttribute {
            dna: dna::bGeometryAttributeConstraint { flags: MIX_LOC | MIX_ROT | MIX_SCALE, ..Zeroable::zeroed() },
            attribute_name: "position".to_owned(),
        })),
        _ => return None,
    })
}

/// `BKE_constraint_add_for_object` and `BKE_constraint_add_for_pose`: a new constraint at the end of
/// a stack, which becomes the active one; its place. Nothing for types that aren't ported.
pub fn constraint_add(list: &mut Vec<Constraint>, name: Option<&str>, kind: i16, for_bone: bool) -> Option<usize> {
    let data = new_data(kind, for_bone)?;
    let name = name.filter(|n| !n.is_empty()).or(type_name(kind))?;
    let ownspace = match kind {
        // A bone moves with the armature already.
        CONSTRAINT_TYPE_CHILDOF if for_bone => CONSTRAINT_SPACE_POSE,
        CONSTRAINT_TYPE_ACTION if for_bone => CONSTRAINT_SPACE_LOCAL,
        _ => CONSTRAINT_SPACE_WORLD,
    };
    list.push(Constraint {
        name: uniquename(name, '.', |n| list.iter().any(|c| c.name == n)),
        flag: CONSTRAINT_OVERRIDE_LIBRARY_LOCAL,
        ownspace,
        tarspace: CONSTRAINT_SPACE_WORLD,
        space_object: Ptr::NULL,
        space_subtarget: String::new(),
        enforce: 1.0,
        headtail: 0.0,
        data,
    });
    let i = list.len() - 1;
    constraints_active_set(list, Some(i));
    Some(i)
}

/// `BKE_constraint_copy_for_object` and `_for_pose`: a copy at the end of a stack.
pub fn constraint_copy(list: &mut Vec<Constraint>, from: &Constraint) -> usize {
    let name = uniquename(&from.name, '.', |n| list.iter().any(|c| c.name == n));
    list.push(Constraint { name, ..from.clone() });
    let i = list.len() - 1;
    constraints_active_set(list, Some(i));
    i
}

/// `BKE_constraints_active_set`.
pub fn constraints_active_set(list: &mut [Constraint], active: Option<usize>) {
    for (i, con) in list.iter_mut().enumerate() {
        con.flag = if Some(i) == active { con.flag | CONSTRAINT_ACTIVE } else { con.flag & !CONSTRAINT_ACTIVE };
    }
}

/// `BKE_constraints_active_get`.
#[must_use]
pub fn constraints_active_get(list: &[Constraint]) -> Option<usize> {
    list.iter().position(|c| c.flag & CONSTRAINT_ACTIVE != 0)
}

/// `BKE_constraint_apply_for_object`: what one constraint does to an object at its present place,
/// as a matrix in the world for `BKE_object_apply_mat4`.
#[must_use]
pub fn constraint_apply_for_object(
    objects: &EvalObjects<'_>,
    actions: &Actions,
    ob: Ptr,
    constraint: usize,
) -> Option<Float4x4> {
    let ob = objects.get(ob)?;
    let mut single = [ob.constraints.get(constraint)?.clone()];
    let mut cob = ConstraintOb::new(objects, actions, ob, None);
    // Undo the effect of the current constraint stack evaluation.
    cob.matrix = ob.constinv.mul(&cob.matrix);
    cob.solve(&mut single);
    Some(cob.finish().matrix)
}

/// `BKE_constraint_apply_for_pose`: the same for a bone; its channel with its own transform changed so
/// that it stays where the constraint puts it.
#[must_use]
pub fn constraint_apply_for_pose(
    objects: &EvalObjects<'_>,
    actions: &Actions,
    ob: Ptr,
    channel: usize,
    constraint: usize,
) -> Option<PoseChannel> {
    let ob = objects.get(ob)?;
    let (arm, pose) = ob.posed()?;
    let mut pchan = pose.channels.get(channel)?.clone();
    let mut single = [pchan.constraints.get(constraint)?.clone()];
    let mut cob = ConstraintOb::new(objects, actions, ob, Some(channel));
    cob.matrix = pchan.constinv.mul(&cob.matrix);
    cob.solve(&mut single);
    let mut mat = cob.finish().matrix;
    // Prevent constraints breaking a chain.
    if arm.bone(channel).flag & BONE_CONNECTED != 0 {
        mat = mat.with_location(pchan.pose_mat.location());
    }
    pchan.apply_mat4(&pose.mat_pose_to_bone(arm, channel, &mat), true);
    Some(pchan)
}
