// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After the type infos and `BKE_constraint_targets_get` of
// source/blender/blenkernel/intern/constraint.cc (v5.3.1).

//! What constraints look at.

use super::lookup;
use blenkernel::bmain::IdData;
use blenkernel::dna_enums::*;
use dna::{Ptr, bConstraint};

/// `bConstraintTypeInfo::name`; nothing for types that aren't evaluated.
pub(super) fn constraint_name(con_type: i32) -> Option<&'static str> {
    Some(match con_type {
        CONSTRAINT_TYPE_CHILDOF => "Child Of",
        CONSTRAINT_TYPE_TRACKTO => "Track To",
        CONSTRAINT_TYPE_KINEMATIC => "IK",
        CONSTRAINT_TYPE_FOLLOWPATH => "Follow Path",
        CONSTRAINT_TYPE_LOCLIMIT => "Limit Location",
        CONSTRAINT_TYPE_ROTLIMIT => "Limit Rotation",
        CONSTRAINT_TYPE_SIZELIMIT => "Limit Scale",
        CONSTRAINT_TYPE_LOCLIKE => "Copy Location",
        CONSTRAINT_TYPE_ROTLIKE => "Copy Rotation",
        CONSTRAINT_TYPE_SIZELIKE => "Copy Scale",
        CONSTRAINT_TYPE_TRANSLIKE => "Copy Transforms",
        CONSTRAINT_TYPE_SAMEVOL => "Maintain Volume",
        CONSTRAINT_TYPE_ARMATURE => "Armature",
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
        CONSTRAINT_TYPE_PIVOT => "Pivot",
        CONSTRAINT_TYPE_FOLLOWTRACK => "Follow Track",
        CONSTRAINT_TYPE_CAMERASOLVER => "Camera Solver",
        CONSTRAINT_TYPE_OBJECTSOLVER => "Object Solver",
        CONSTRAINT_TYPE_TRANSFORM_CACHE => "Transform Cache",
        CONSTRAINT_TYPE_GEOMETRY_ATTRIBUTE => "Geometry Attribute",
        _ => return None,
    })
}

/// `bConstraintTarget`, as far as the graph asks.
pub(super) struct Target {
    pub tar: Ptr,
    /// The bone or vertex group.
    pub subtarget: String,
    /// `eConstraintTargetFlag`.
    pub flag: i32,
}

/// `BKE_constraint_targets_get`: the targets a constraint has, with the object of a custom space.
pub(super) fn constraint_targets(data: &IdData, con: &bConstraint) -> Vec<Target> {
    /// `CONSTRAINT_SPACE_CUSTOM`.
    const CONSTRAINT_SPACE_CUSTOM: i8 = 5;
    let mut out = Vec::new();
    let mut add = |tar: Ptr, subtarget: &[u8], flag: i32| {
        out.push(Target { tar, subtarget: lookup::name(subtarget), flag });
    };
    if i32::from(con.r#type) == CONSTRAINT_TYPE_ARMATURE {
        if let Some(a) = data.one::<dna::bArmatureConstraint>(con.data) {
            let targets = data.list::<dna::bConstraintTarget>(a.targets);
            targets.for_each(|(_, t)| add(t.tar, &t.subtarget, i32::from(t.flag)));
        }
    } else if let Some((st, bytes)) = data
        .block(con.data)
        .and_then(|b| dna::current()?.structs.get(b.sdna_index as usize))
        .zip(data.bytes_at(con.data))
    {
        // All others have them in members of the same names.
        let get = |member: &str| st.member(member).and_then(|m| bytes.get(m.offset..m.offset + m.size));
        let ptr = |member: &str| get(member).filter(|b| b.len() == 8).map(|b| Ptr(bytemuck::pod_read_unaligned(b)));
        if let Some(tar) = ptr("tar").or_else(|| ptr("target")) {
            add(tar, get("subtarget").unwrap_or(&[]), 0);
        }
        if let Some(pole) = ptr("poletar") {
            add(pole, get("polesubtarget").unwrap_or(&[]), 0);
        }
    }
    if con.ownspace == CONSTRAINT_SPACE_CUSTOM || con.tarspace == CONSTRAINT_SPACE_CUSTOM {
        add(con.space_object, &con.space_subtarget, CONSTRAINT_TAR_CUSTOM_SPACE);
    }
    out
}
