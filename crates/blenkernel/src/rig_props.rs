// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The properties of objects, bones and constraints that are animated, between their RNA paths and
//! the structs that evaluation reads. **Until bc-rna:** the common ones.

use crate::armature::PoseChannel;
use crate::constraint::{Constraint, ConstraintData};
use crate::key::Key;
use crate::object_eval::EvalObject;
use crate::rig_enums::{CONSTRAINT_OFF, KEYBLOCK_MUTE};

/// A property of an object or of a bone in a pose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Location,
    Euler,
    Quaternion,
    AxisAngle,
    Scale,
    DeltaLocation,
    DeltaEuler,
    DeltaQuaternion,
    DeltaScale,
    Roll1,
    Roll2,
    Ease1,
    Ease2,
    CurveInX,
    CurveInZ,
    CurveOutX,
    CurveOutZ,
    ScaleIn,
    ScaleOut,
    IkStretch,
    /// A constraint, by its place in the stack.
    Constraint(usize, ConstraintField),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstraintField {
    Influence,
    /// Both are the flag `CONSTRAINT_OFF`.
    Mute,
    Enabled,
    HeadTail,
    Offset,
    OffsetFactor,
    EvalTime,
    PoleAngle,
    Distance,
    RestLength,
    Bulge,
}

/// What of an object a property belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Object(Field),
    Bone(usize, Field),
    /// `eval_time` and `path_duration` of a legacy curve.
    CurveTime,
    PathDuration,
    /// `eval_time` of shape keys, and the settings of one of them.
    KeyTime,
    KeyValue(usize),
    KeyMute(usize),
}

/// `["Name"]` at the start of a path, without the escapes of quotes and backslashes.
pub(crate) fn quoted_name(path: &str) -> Option<(String, &str)> {
    let rest = path.strip_prefix("[\"")?;
    let mut name = String::new();
    let mut chars = rest.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return rest.get(i + 1..)?.strip_prefix(']').map(|rest| (name, rest)),
            '\\' => name.push(match chars.next()?.1 {
                't' => '\t',
                'n' => '\n',
                'r' => '\r',
                'a' => '\x07',
                'b' => '\x08',
                'f' => '\x0C',
                c => c,
            }),
            c => name.push(c),
        }
    }
    None
}

/// `constraints["Name"].influence` and the like.
fn constraint_field(path: &str, constraints: &[Constraint]) -> Option<Field> {
    let (name, rest) = quoted_name(path.strip_prefix("constraints")?)?;
    let at = constraints.iter().position(|c| c.name == name)?;
    let field = match rest {
        ".influence" => ConstraintField::Influence,
        ".mute" => ConstraintField::Mute,
        ".enabled" => ConstraintField::Enabled,
        ".head_tail" => ConstraintField::HeadTail,
        ".offset" => ConstraintField::Offset,
        ".offset_factor" => ConstraintField::OffsetFactor,
        ".eval_time" => ConstraintField::EvalTime,
        ".pole_angle" => ConstraintField::PoleAngle,
        ".distance" => ConstraintField::Distance,
        ".rest_length" => ConstraintField::RestLength,
        ".bulge" => ConstraintField::Bulge,
        _ => return None,
    };
    constraint_value(constraints.get(at)?, field).map(|_| Field::Constraint(at, field))
}

impl Field {
    /// The property of a bone with an RNA name.
    #[must_use]
    pub fn of_bone(path: &str, constraints: &[Constraint]) -> Option<Field> {
        Some(match path {
            "location" => Field::Location,
            "rotation_euler" => Field::Euler,
            "rotation_quaternion" => Field::Quaternion,
            "rotation_axis_angle" => Field::AxisAngle,
            "scale" => Field::Scale,
            "bbone_rollin" => Field::Roll1,
            "bbone_rollout" => Field::Roll2,
            "bbone_easein" => Field::Ease1,
            "bbone_easeout" => Field::Ease2,
            "bbone_curveinx" => Field::CurveInX,
            "bbone_curveinz" => Field::CurveInZ,
            "bbone_curveoutx" => Field::CurveOutX,
            "bbone_curveoutz" => Field::CurveOutZ,
            "bbone_scalein" => Field::ScaleIn,
            "bbone_scaleout" => Field::ScaleOut,
            "ik_stretch" => Field::IkStretch,
            _ => return constraint_field(path, constraints),
        })
    }

    /// The property of an object with an RNA name.
    fn of_object(path: &str, constraints: &[Constraint]) -> Option<Field> {
        Some(match path {
            "location" => Field::Location,
            "rotation_euler" => Field::Euler,
            "rotation_quaternion" => Field::Quaternion,
            "rotation_axis_angle" => Field::AxisAngle,
            "scale" => Field::Scale,
            "delta_location" => Field::DeltaLocation,
            "delta_rotation_euler" => Field::DeltaEuler,
            "delta_rotation_quaternion" => Field::DeltaQuaternion,
            "delta_scale" => Field::DeltaScale,
            _ => return constraint_field(path, constraints),
        })
    }
}

impl Place {
    /// What a path from an object leads to.
    #[must_use]
    pub fn in_object(path: &str, ob: &EvalObject<'_>) -> Option<Place> {
        let Some(rest) = path.strip_prefix("pose.bones") else {
            return Field::of_object(path, &ob.constraints).map(Place::Object);
        };
        let (name, rest) = quoted_name(rest)?;
        let (arm, pose) = ob.posed()?;
        let i = arm.find(&name)?;
        Some(Place::Bone(i, Field::of_bone(rest.strip_prefix('.')?, &pose.at(i).constraints)?))
    }

    /// What a path from a curve leads to.
    #[must_use]
    pub fn in_curve(path: &str) -> Option<Place> {
        match path {
            "eval_time" => Some(Place::CurveTime),
            "path_duration" => Some(Place::PathDuration),
            _ => None,
        }
    }
}

impl Key {
    /// What a path from shape keys leads to.
    pub(crate) fn place(&self, path: &str) -> Option<Place> {
        if path == "eval_time" {
            return Some(Place::KeyTime);
        }
        let (name, rest) = quoted_name(path.strip_prefix("key_blocks")?)?;
        let i = self.find(&name)?;
        match rest {
            ".value" => Some(Place::KeyValue(i)),
            ".mute" => Some(Place::KeyMute(i)),
            _ => None,
        }
    }

    /// Sets an animated property.
    pub(crate) fn set_animated(&mut self, place: Place, v: &[f32]) {
        let v = v.first().copied().unwrap_or(0.0);
        match place {
            Place::KeyTime => self.ctime = v,
            Place::KeyValue(i) => {
                if let Some(kb) = self.blocks.get_mut(i) {
                    kb.curval = v;
                }
            }
            Place::KeyMute(i) => {
                if let Some(kb) = self.blocks.get_mut(i) {
                    kb.flag = if v == 0.0 { kb.flag & !KEYBLOCK_MUTE } else { kb.flag | KEYBLOCK_MUTE };
                }
            }
            _ => {}
        }
    }
}

/// A number of a constraint; nothing when its type doesn't have it.
fn constraint_value(con: &Constraint, field: ConstraintField) -> Option<f32> {
    use ConstraintData as C;
    let on = con.flag & CONSTRAINT_OFF == 0;
    Some(match (field, &con.data) {
        (ConstraintField::Influence, _) => con.enforce,
        (ConstraintField::Mute, _) => f32::from(u8::from(!on)),
        (ConstraintField::Enabled, _) => f32::from(u8::from(on)),
        (ConstraintField::HeadTail, _) => con.headtail,
        (ConstraintField::Offset, C::FollowPath(d)) => d.offset,
        (ConstraintField::OffsetFactor, C::FollowPath(d)) => d.offset_fac,
        (ConstraintField::EvalTime, C::Action(d)) => d.eval_time,
        (ConstraintField::PoleAngle, C::Kinematic(d)) => d.poleangle,
        (ConstraintField::Distance, C::DistLimit(d)) => d.dist,
        (ConstraintField::Distance, C::Shrinkwrap(d)) => d.dist,
        (ConstraintField::RestLength, C::StretchTo(d)) => d.orglength,
        (ConstraintField::Bulge, C::StretchTo(d)) => d.bulge,
        (ConstraintField::Bulge, C::SplineIk(d)) => d.dna.bulge,
        _ => return None,
    })
}

fn constraint_set(constraints: &mut [Constraint], at: usize, field: ConstraintField, v: f32) {
    use ConstraintData as C;
    let Some(con) = constraints.get_mut(at) else { return };
    let off = |flag: &mut i16, off: bool| {
        *flag = if off { *flag | CONSTRAINT_OFF } else { *flag & !CONSTRAINT_OFF };
    };
    match (field, &mut con.data) {
        (ConstraintField::Influence, _) => con.enforce = v,
        (ConstraintField::Mute, _) => off(&mut con.flag, v != 0.0),
        (ConstraintField::Enabled, _) => off(&mut con.flag, v == 0.0),
        (ConstraintField::HeadTail, _) => con.headtail = v,
        (ConstraintField::Offset, C::FollowPath(d)) => d.offset = v,
        (ConstraintField::OffsetFactor, C::FollowPath(d)) => d.offset_fac = v,
        (ConstraintField::EvalTime, C::Action(d)) => d.eval_time = v,
        (ConstraintField::PoleAngle, C::Kinematic(d)) => d.poleangle = v,
        (ConstraintField::Distance, C::DistLimit(d)) => d.dist = v,
        (ConstraintField::Distance, C::Shrinkwrap(d)) => d.dist = v,
        (ConstraintField::RestLength, C::StretchTo(d)) => d.orglength = v,
        (ConstraintField::Bulge, C::StretchTo(d)) => d.bulge = v,
        (ConstraintField::Bulge, C::SplineIk(d)) => d.dna.bulge = v,
        _ => {}
    }
}

/// The value of a property of a bone.
#[must_use]
pub fn bone_value(c: &PoseChannel, field: Field) -> Option<Vec<f32>> {
    let one = |v: f32| vec![v];
    Some(match field {
        Field::Location => c.loc.to_vec(),
        Field::Euler => c.eul.to_vec(),
        Field::Quaternion => c.quat.to_vec(),
        Field::AxisAngle => vec![c.rotAngle, c.rotAxis[0], c.rotAxis[1], c.rotAxis[2]],
        Field::Scale => c.scale.to_vec(),
        Field::Roll1 => one(c.roll1),
        Field::Roll2 => one(c.roll2),
        Field::Ease1 => one(c.ease1),
        Field::Ease2 => one(c.ease2),
        Field::CurveInX => one(c.curve_in_x),
        Field::CurveInZ => one(c.curve_in_z),
        Field::CurveOutX => one(c.curve_out_x),
        Field::CurveOutZ => one(c.curve_out_z),
        Field::ScaleIn => c.scale_in.to_vec(),
        Field::ScaleOut => c.scale_out.to_vec(),
        Field::IkStretch => one(c.ikstretch),
        Field::Constraint(at, field) => one(constraint_value(c.constraints.get(at)?, field)?),
        _ => return None,
    })
}

/// The property of a constraint that a path leads to, with its value.
#[must_use]
pub fn constraint_prop(path: &str, constraints: &[Constraint]) -> Option<(ConstraintField, f32)> {
    let Field::Constraint(at, field) = constraint_field(path, constraints)? else { return None };
    Some((field, constraint_value(constraints.get(at)?, field)?))
}

fn copy<const N: usize>(to: &mut [f32; N], from: &[f32]) {
    to.iter_mut().zip(from).for_each(|(t, f)| *t = *f);
}

fn set_axis_angle(axis: &mut [f32; 3], angle: &mut f32, v: &[f32]) {
    if let [a, x, y, z] = v {
        (*angle, *axis) = (*a, [*x, *y, *z]);
    }
}

fn set_bone(c: &mut PoseChannel, field: Field, v: &[f32]) {
    let one = v.first().copied().unwrap_or(0.0);
    if let Field::Constraint(at, field) = field {
        constraint_set(&mut c.constraints, at, field, one);
        return;
    }
    let c: &mut dna::bPoseChannel = c;
    match field {
        Field::Location => copy(&mut c.loc, v),
        Field::Euler => copy(&mut c.eul, v),
        Field::Quaternion => copy(&mut c.quat, v),
        Field::AxisAngle => set_axis_angle(&mut c.rotAxis, &mut c.rotAngle, v),
        Field::Scale => copy(&mut c.scale, v),
        Field::Roll1 => c.roll1 = one,
        Field::Roll2 => c.roll2 = one,
        Field::Ease1 => c.ease1 = one,
        Field::Ease2 => c.ease2 = one,
        Field::CurveInX => c.curve_in_x = one,
        Field::CurveInZ => c.curve_in_z = one,
        Field::CurveOutX => c.curve_out_x = one,
        Field::CurveOutZ => c.curve_out_z = one,
        Field::ScaleIn => copy(&mut c.scale_in, v),
        Field::ScaleOut => copy(&mut c.scale_out, v),
        Field::IkStretch => c.ikstretch = one,
        _ => {}
    }
}

impl EvalObject<'_> {
    /// Sets an animated property.
    pub fn set_animated(&mut self, place: Place, v: &[f32]) {
        match place {
            Place::Bone(i, field) => {
                if let Some(pose) = &mut self.pose {
                    set_bone(pose.at_mut(i), field, v);
                }
            }
            Place::Object(Field::Constraint(at, field)) => {
                constraint_set(&mut self.constraints, at, field, v.first().copied().unwrap_or(0.0));
            }
            Place::Object(field) => {
                let ob = &mut self.ob;
                match field {
                    Field::Location => copy(&mut ob.loc, v),
                    Field::Euler => copy(&mut ob.rot, v),
                    Field::Quaternion => copy(&mut ob.quat, v),
                    Field::AxisAngle => set_axis_angle(&mut ob.rot_axis, &mut ob.rot_angle, v),
                    Field::Scale => copy(&mut ob.scale, v),
                    Field::DeltaLocation => copy(&mut ob.dloc, v),
                    Field::DeltaEuler => copy(&mut ob.drot, v),
                    Field::DeltaQuaternion => copy(&mut ob.dquat, v),
                    Field::DeltaScale => copy(&mut ob.dscale, v),
                    _ => {}
                }
            }
            Place::CurveTime | Place::PathDuration => {
                if let (Some(c), Some(v)) = (&mut self.curve, v.first()) {
                    match place {
                        Place::CurveTime => c.curve.ctime = *v,
                        _ => c.curve.pathlen = *v as i32,
                    }
                }
            }
            Place::KeyTime | Place::KeyValue(_) | Place::KeyMute(_) => {}
        }
    }
}
