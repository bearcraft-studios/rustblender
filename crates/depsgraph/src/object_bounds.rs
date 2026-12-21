// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/object.cc (v5.3.1): `BKE_object_boundbox_get`,
// `BKE_object_minmax_dupli`; from armature.cc: `BKE_armature_min_max`, `BKE_pose_minmax`,
// `BKE_pchan_minmax`; from animrig/ANIM_armature.hh and bone_collections.cc: `bone_is_visible`,
// `bone_is_selected`, `ANIM_bone_in_visible_collection`.

//! The boxes around evaluated objects, read from the evaluated data the graph keeps for them;
//! `blenkernel::object_bounds` turns them into the world's.
//!
//! What has no evaluated data here yet is answered "not ported: <name>" in `missing`: metaballs'
//! evaluated geometry, curves (hair) objects, point clouds, volumes, grease pencil, the layout of
//! text objects, custom bone shapes (`BKE_pchan_minmax` takes the bone's head and tail for them),
//! and instances of parts of geometry.

use crate::depsgraph::{Depsgraph, EvalId};
use crate::geometry::positions;
use crate::mesh_data_update::EvaluatedMesh;
use crate::object_dupli::{DupliCache, object_duplilist};
use crate::parts::OriginalGeometry;
use crate::rig::EvalPose;
use blenkernel::bmain::{IdData, IdRef, Main};
use blenkernel::curve_bevlist::Curve;
use blenkernel::dna_enums::{
    OB_ARMATURE, OB_CURVES, OB_CURVES_LEGACY, OB_DUPLI, OB_FONT, OB_GREASE_PENCIL, OB_LATTICE, OB_LIGHTPROBE, OB_MBALL,
    OB_MESH, OB_POINTCLOUD, OB_SURF, OB_VOLUME,
};
use blenkernel::id_read::IdReader;
use blenkernel::object_bounds::{self as bounds, Bounds, init_minmax, minmax_v3, transform_bounds};
use blenkernel::object_runtime::EvalData;
use blenkernel::rig_enums::{ARM_BCOLL_SOLO_ACTIVE, ARM_NO_CUSTOM, POSE_SELECTED};
use blenlib::Float3;
use dna::{Ptr, str_of};
use rustc_hash::FxHashSet;
use std::sync::Arc;

/// `PCHAN_DRAW_HIDDEN` of `bPoseChannel.drawflag`.
const PCHAN_DRAW_HIDDEN: u8 = 1 << 1;
/// `BONE_COLLECTION_VISIBLE`, `BONE_COLLECTION_SOLO` of `BoneCollection.flags`.
const BONE_COLLECTION_VISIBLE: u8 = 1 << 0;
const BONE_COLLECTION_SOLO: u8 = 1 << 4;

/// The evaluated copy of an object's data (`ob_eval->data`).
fn data_of<'g>(graph: &'g Depsgraph, main: &Main, ob: &dna::Object) -> Option<crate::depsgraph::EvalRead<'g>> {
    graph.evaluated(main.find(ob.data)?)
}

/// `Mesh::bounds_min_max` of a mesh as the file has it.
fn original_mesh_bounds(data: &IdData) -> Option<Bounds> {
    let me = data.own::<dna::Mesh>().filter(|_| &data.code == b"ME")?;
    blenlib::bounds::min_max(positions(data, me))
}

/// `Mesh::bounds_min_max` of the evaluated mesh: after the modifiers, or the original's when they
/// changed nothing.
fn mesh_bounds(
    graph: &Depsgraph,
    main: &Main,
    ob: &dna::Object,
    data_eval: Option<&Arc<dyn EvalData>>,
) -> Option<Bounds> {
    if let Some(mesh) = EvaluatedMesh::of(data_eval) {
        return match mesh.changed() {
            Some(changed) => blenlib::bounds::min_max(&changed.positions),
            None => original_mesh_bounds(&mesh.original.data),
        };
    }
    if let Some(original) = data_eval.and_then(|d| d.as_any().downcast_ref::<OriginalGeometry>()) {
        return original_mesh_bounds(&original.data);
    }
    original_mesh_bounds(&data_of(graph, main, ob)?.data)
}

/// `BKE_curve_minmax` of the evaluated curve, with the radius.
fn curve_bounds(graph: &Depsgraph, main: &Main, ob: &dna::Object, missing: &mut Vec<String>) -> Option<Bounds> {
    let data = data_of(graph, main, ob)?;
    let cu = data.data.own::<dna::Curve>()?;
    let curve = Curve::read(&IdReader::of(&data.data), cu);
    bounds::curve_minmax(&curve, cu.len, true).unwrap_or_else(|what| {
        missing.push(what.to_owned());
        None
    })
}

/// `BKE_lattice_minmax` of the evaluated lattice.
fn lattice_bounds(graph: &Depsgraph, main: &Main, ob: &dna::Object) -> Option<Bounds> {
    let data = data_of(graph, main, ob)?;
    let lt = data.data.own::<dna::Lattice>()?;
    let n = i32::from(lt.pntsu) * i32::from(lt.pntsv) * i32::from(lt.pntsw);
    bounds::lattice_minmax(data.data.array::<dna::BPoint>(lt.def, n))
}

/// `BKE_object_boundbox_get`: the box around an evaluated object's data in its own space, `None`
/// for objects without one (empties, cameras, lights).
#[must_use]
pub fn object_boundbox_get(graph: &Depsgraph, main: &Main, e: &EvalId, missing: &mut Vec<String>) -> Option<Bounds> {
    let ob = e.data.own::<dna::Object>()?;
    let data_eval = e.object.data_eval.as_ref();
    let kind = i32::from(ob.r#type);
    match kind {
        OB_CURVES_LEGACY | OB_SURF | OB_FONT => return curve_bounds(graph, main, ob, missing),
        OB_ARMATURE => return pose_minmax(graph, main, e, false, missing),
        _ => {}
    }
    let mut not_ported = |what: &str| {
        missing.push(what.to_owned());
        None
    };
    match kind {
        OB_MESH => mesh_bounds(graph, main, ob, data_eval),
        OB_MBALL => not_ported("BKE_object_evaluated_geometry_bounds (metaballs)"),
        OB_LATTICE => lattice_bounds(graph, main, ob),
        OB_CURVES => not_ported("CurvesGeometry::bounds_min_max of curves objects"),
        OB_POINTCLOUD => not_ported("PointCloud::bounds_min_max"),
        OB_VOLUME => not_ported("BKE_volume_min_max"),
        OB_GREASE_PENCIL => not_ported("GreasePencil::bounds_min_max_eval"),
        // Lets the tools that need a box (the Scale Cage) work on light probes.
        OB_LIGHTPROBE => Some(([-1.0; 3], [1.0; 3])),
        _ => None,
    }
}

/// `BKE_object_minmax` of an evaluated object: its box in the world, or its scale around its place.
pub fn object_minmax(
    graph: &Depsgraph,
    main: &Main,
    e: &EvalId,
    min: &mut Float3,
    max: &mut Float3,
    missing: &mut Vec<String>,
) {
    let Some(ob) = e.data.own::<dna::Object>() else { return };
    let b = object_boundbox_get(graph, main, e, missing);
    bounds::object_minmax(ob, &e.object.object_to_world, b, min, max);
}

/// `BKE_object_minmax_dupli`: widens `min`/`max` by the boxes of the instances an object makes
/// (`use_hidden`: also those drawn as part of something else). False when it makes none with a box.
pub fn object_minmax_dupli(
    graph: &Depsgraph,
    main: &Main,
    ob: IdRef,
    min: &mut Float3,
    max: &mut Float3,
    use_hidden: bool,
    missing: &mut Vec<String>,
) -> bool {
    {
        let Some(e) = graph.evaluated(ob) else { return false };
        let Some(o) = e.data.own::<dna::Object>() else { return false };
        let has_geometry = e.object.data_eval.as_ref().is_some_and(|d| d.has_instances());
        if i32::from(o.transflag) & OB_DUPLI == 0 && !has_geometry {
            return false;
        }
    }
    let mut ok = false;
    for dob in object_duplilist(graph, main, ob, None, &mut DupliCache::default()) {
        let Some(ob_data) = dob.ob_data else { continue };
        if !use_hidden && dob.no_draw {
            continue;
        }
        let Some(e) = graph.evaluated(dob.ob) else { continue };
        // The box of the instanced object with the instance's data in place of its own.
        if e.data.own::<dna::Object>().and_then(|o| main.find(o.data)) != Some(ob_data) {
            missing.push("instances of parts of evaluated geometry (BKE_object_replace_data_on_shallow_copy)".into());
            continue;
        }
        if let Some(b) = object_boundbox_get(graph, main, &e, missing) {
            let (lo, hi) = transform_bounds(&dob.mat, b);
            for (m, v) in min.iter_mut().zip(lo) {
                *m = m.min(v);
            }
            for (m, v) in max.iter_mut().zip(hi) {
                *m = m.max(v);
            }
            ok = true;
        }
    }
    ok
}

/// The bones of an armature in a bone collection that is shown (`Bone.runtime.collections` with
/// `ANIM_armature_bonecoll_is_visible_effectively`, as `ANIM_armature_runtime_refresh` makes them
/// from the file's collections). Until animrig reads bone collections from files.
struct BoneCollectionsShown {
    /// Bones in some collection.
    in_any: FxHashSet<String>,
    /// Bones in a collection that is shown.
    shown: FxHashSet<String>,
    solo_active: bool,
}

impl BoneCollectionsShown {
    fn read(data: &IdData, arm: &dna::bArmature) -> BoneCollectionsShown {
        let solo_active = arm.flag & ARM_BCOLL_SOLO_ACTIVE != 0;
        let all: Vec<&dna::BoneCollection> = data
            .array::<Ptr>(arm.collection_array, arm.collection_array_num)
            .iter()
            .filter_map(|&p| data.one::<dna::BoneCollection>(p))
            .collect();
        // `ancestors_visible_update` from the roots: shown with its ancestors when they all are.
        let mut with_ancestors = vec![false; all.len()];
        let roots = usize::try_from(arm.collection_root_count).unwrap_or(0).min(all.len());
        let mut stack: Vec<(usize, bool)> = (0..roots).map(|i| (i, true)).collect();
        while let Some((i, ancestors_visible)) = stack.pop() {
            let Some(bcoll) = all.get(i) else { continue };
            let visible = ancestors_visible && bcoll.flags & BONE_COLLECTION_VISIBLE != 0;
            if let Some(w) = with_ancestors.get_mut(i) {
                *w = visible;
            }
            let first = usize::try_from(bcoll.child_index).unwrap_or(usize::MAX);
            let count = usize::try_from(bcoll.child_count).unwrap_or(0);
            stack.extend((first..first.saturating_add(count)).filter(|&c| c > i).map(|c| (c, visible)));
        }
        let mut out = BoneCollectionsShown { in_any: FxHashSet::default(), shown: FxHashSet::default(), solo_active };
        for (bcoll, with_ancestors) in all.iter().zip(with_ancestors) {
            let effectively = if solo_active { bcoll.flags & BONE_COLLECTION_SOLO != 0 } else { with_ancestors };
            for (_, member) in data.list::<dna::BoneCollectionMember>(bcoll.bones) {
                let Some(bone) = data.one::<dna::Bone>(member.bone) else { continue };
                let name = str_of(&bone.name).into_owned();
                if effectively {
                    out.shown.insert(name.clone());
                }
                out.in_any.insert(name);
            }
        }
        out
    }

    /// `ANIM_bone_in_visible_collection`: bones in no collection are shown unless one is solo.
    fn bone_in_visible_collection(&self, name: &str) -> bool {
        (!self.in_any.contains(name) && !self.solo_active) || self.shown.contains(name)
    }
}

/// `BKE_pose_minmax` (and `BKE_armature_min_max` with `use_select` off): the box around the
/// shown bones of an evaluated armature object, in its own space; only the selected ones with
/// `use_select`.
#[must_use]
pub fn pose_minmax(
    graph: &Depsgraph,
    main: &Main,
    e: &EvalId,
    use_select: bool,
    missing: &mut Vec<String>,
) -> Option<Bounds> {
    let ob = e.data.own::<dna::Object>()?;
    // An evaluated armature object always has its pose (`ob->pose`).
    let Some(pose) = EvalPose::of(e.object.data_eval.as_ref()) else {
        missing.push("the evaluated pose of an armature object (no EvalPose in its data_eval)".into());
        return None;
    };
    let arm_data = data_of(graph, main, ob)?;
    let arm = arm_data.data.own::<dna::bArmature>()?;
    let collections = BoneCollectionsShown::read(&arm_data.data, arm);
    let armature = &pose.pose.armature;
    let (mut min, mut max) = init_minmax();
    let mut found = false;
    // The evaluated channel of each bone (a channel without a bone has none to show).
    for i in 0..armature.bones.len() {
        let pchan = pose.pose.at(i);
        // `animrig::bone_is_visible`, `bone_is_selected`.
        let visible = pchan.drawflag & PCHAN_DRAW_HIDDEN == 0 && collections.bone_in_visible_collection(&pchan.name);
        if !visible || (use_select && pchan.flag & POSE_SELECTED == 0) {
            continue;
        }
        // `BKE_pchan_minmax` without the empties' draw types.
        if arm.flag & ARM_NO_CUSTOM == 0
            && let Some(custom) = main.find(pchan.custom)
            && main.own::<dna::Object>(custom).is_some_and(|c| i32::from(c.r#type) != OB_ARMATURE)
        {
            missing.push("custom bone shapes in BKE_pchan_minmax".into());
        }
        minmax_v3(&mut min, &mut max, pchan.pose_head);
        minmax_v3(&mut min, &mut max, pchan.pose_tail);
        found = true;
    }
    found.then_some((min, max))
}
