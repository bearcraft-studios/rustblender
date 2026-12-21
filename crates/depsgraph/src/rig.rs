// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After source/blender/blenkernel/intern/armature_update.cc, constraint.cc and object_update.cc (v5.3.1).

//! Poses and constraints as operations of the graph, each bone and each chain one of its own.
//!
//! A step takes the poses and transforms it reads from as they are ([`Arc`]s), lets go of every lock,
//! solves, and publishes what it found.

use crate::anim::DnaAnimation;
use crate::depsgraph::EvalId;
use crate::mesh_data_update::EvaluatedMesh;
use crate::node::EvalOp;
use crate::parts::{EvalContext, OriginalGeometry, Rig};
use blenkernel::action::Actions;
use blenkernel::armature::{Armature, Pose};
use blenkernel::armature_shared::SharedPose;
use blenkernel::armature_update as update;
use blenkernel::bmain::{IdData, IdRef, Main};
use blenkernel::constraint::{Constraint, ConstraintData, ConstraintOb, constraints_read, constraints_store};
use blenkernel::curve_bevel::BevelObject;
use blenkernel::displist::{
    CurveGeometry, CurveObjects, DispList, curve_displists, curve_geometry, is_converted_to_mesh, surface_displists,
};
use blenkernel::dna_enums::{OB_FONT, OB_SURF};
use blenkernel::id_read::IdReader;
use blenkernel::key::Key;
use blenkernel::mesh_data::MeshData;
use blenkernel::object_eval::{EvalCurve, EvalMesh, EvalObject, EvalObjects, bone_parent_matrix};
use blenkernel::object_runtime::EvalData;
use blenkernel::rig_enums::CU_BEV_MODE_OBJECT;
use modifiers::dna_modifier_types as mt;

use blenlib::{Float3, Float4x4};
use dna::{Object, Ptr, str_of};
use std::any::Any;
use std::sync::{Arc, LazyLock};

/// The evaluated data of an armature object: its pose.
pub struct EvalPose {
    pub pose: Arc<SharedPose>,
    /// The evaluation it was made in, and the copies of the object and the armature it was read from.
    made: u64,
    copies: [u64; 2],
}

impl EvalPose {
    /// The pose of an evaluated object.
    #[must_use]
    pub fn of(data: Option<&Arc<dyn EvalData>>) -> Option<&EvalPose> {
        data?.as_any().downcast_ref()
    }
}

impl EvalData for EvalPose {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn parent_bone(&self, child: &Object) -> Option<Float4x4> {
        let name = str_of(&child.parsubstr);
        let factor = child.parent_bone_head_tail_factor;
        Some(bone_parent_matrix(&self.pose.armature, &self.pose.view(), &name, factor))
    }
}

/// The evaluated data of a legacy curve or surface object: the curve with its path, its display lists and the
/// mesh made of them (`BKE_displist_make_curveTypes`).
/// **Waits for** modifiers on curves (`BKE_curve_calc_modifiers_pre`/`_post`), text (`BKE_vfont_to_curve_nubase`
/// needs a font reader) and edit mode's splines (`editnurb`): each answers "not ported" in `not_ported`.
pub struct EvalCurveData {
    pub curve: EvalCurve,
    /// `CurveCache.disp`: what bevel and taper objects give the curves that use them.
    pub lists: Vec<DispList>,
    /// The mesh the Workbench engine draws (`geometry_set_eval`'s mesh): a curve with a bevel, an extrusion
    /// or a fill, and every surface. A curve of lines alone becomes curves, which only the overlays draw.
    pub mesh: Option<Arc<MeshData>>,
    pub not_ported: Vec<String>,
    original: OriginalGeometry,
}

impl EvalCurveData {
    /// `BKE_displist_make_curveTypes`: `evaluate_surface_object` and `evaluate_curve_type_object`.
    #[must_use]
    pub fn new(cx: &EvalContext<'_>, ob_data: &IdData, data: &IdData) -> Option<EvalCurveData> {
        let ob = ob_data.own::<Object>()?;
        let dna_cu = data.own::<dna::Curve>()?;
        let key = dna_cu.key;
        let key = cx.main.find(key).and_then(|id| cx.graph.evaluated(id)).map(|e| e.data.clone());
        let key = key.and_then(|k| Some(Key::read(&IdReader::of(&k), k.own::<dna::Key>()?)));
        let only = EvalObject::of(ob, &Default::default()).shape_only;
        let curve = EvalCurve::of(data, key.as_ref(), only)?;
        let for_render = cx.graph.mode == crate::depsgraph::EvalMode::Render;
        let required_mode = if for_render { mt::eModifierMode_Render } else { mt::eModifierMode_Realtime };
        let mut not_ported = Vec::new();
        let on = |md: &dna::ModifierData| {
            md.mode & required_mode == required_mode && md.mode & mt::eModifierMode_DisableTemporary == 0
        };
        if ob_data.list::<dna::ModifierData>(ob.modifiers).any(|(_, md)| on(md)) {
            not_ported.push("BKE_curve_calc_modifiers_pre/post (modifiers on curves)".to_owned());
        }
        let cu = &curve.deformed;
        let (lists, mesh) = match i32::from(ob.r#type) {
            OB_SURF => {
                let lists = surface_displists(cu, for_render);
                let mesh = curve_geometry(cu, &lists, true, true).and_then(CurveGeometry::into_mesh);
                (lists, mesh)
            }
            OB_FONT => {
                not_ported.push("BKE_vfont_to_curve_nubase (text objects)".to_owned());
                (Vec::new(), None)
            }
            _ => {
                // The bevel and taper objects were evaluated first (`build_object_data_geometry`'s relations).
                let other = |p: Ptr| {
                    let e = cx.graph.evaluated(cx.main.find(p)?)?;
                    let scale = e.data.own::<dna::Object>()?.scale;
                    let data = Arc::clone(e.object.data_eval.as_ref()?);
                    data.as_any().downcast_ref::<EvalCurveData>()?;
                    Some((data, [scale[0], scale[1]]))
                };
                let of = |d: &Arc<dyn EvalData>| {
                    d.as_any().downcast_ref::<EvalCurveData>().map(|c| {
                        (
                            c.lists.clone(),
                            c.curve.deformed.shape.extrude != 0.0 || c.curve.deformed.shape.bevel_radius != 0.0,
                        )
                    })
                };
                let bevel = other(dna_cu.bevobj).and_then(|(d, scale)| Some((of(&d)?, scale)));
                let taper = other(dna_cu.taperobj).and_then(|(d, _)| of(&d)).map(|(lists, _)| lists);
                let bevel = bevel.as_ref().filter(|_| cu.shape.bevel_mode == CU_BEV_MODE_OBJECT).map(
                    |((lists, has_own_bevel), scale)| BevelObject {
                        lists,
                        scale: *scale,
                        has_own_bevel: *has_own_bevel,
                    },
                );
                let lists = curve_displists(cu, &CurveObjects { bevel, taper: taper.as_deref() }, for_render);
                let mesh = is_converted_to_mesh(cu, false, false)
                    .then(|| curve_geometry(cu, &lists, false, true).and_then(CurveGeometry::into_mesh))
                    .flatten();
                (lists, mesh)
            }
        };
        Some(EvalCurveData {
            curve,
            lists,
            mesh: mesh.map(Arc::new),
            not_ported,
            original: OriginalGeometry { data: data.clone() },
        })
    }
}

impl EvalData for EvalCurveData {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn parent_curve(&self, child: &Object) -> Option<Float4x4> {
        self.curve.parent_matrix(child.trackflag, child.upflag)
    }

    fn parent_vertex(&self, nr: i32, use_evaluated_indices: bool) -> Option<Float3> {
        self.original.parent_vertex(nr, use_evaluated_indices)
    }
}

/// An evaluated object as constraints read it, kept until it changes.
struct RigObject {
    key: [u64; 5],
    ob: Arc<EvalObject<'static>>,
}

/// An armature read from its evaluated data.
struct RigArmature(Arc<Armature>);

static NO_ACTIONS: LazyLock<Actions> = LazyLock::new(Actions::default);

/// `BKE_pose_eval_*` and `BKE_object_eval_constraints`.
pub struct DnaRig {
    pub(crate) animation: Arc<DnaAnimation>,
}

impl Rig for DnaRig {
    fn object_constraints(&self, cx: &EvalContext<'_>, id_node: u32) {
        let Some((data, runtime)) = cx.graph.eval(id_node).map(|e| (e.data.clone(), e.object.clone())) else { return };
        let Some(d) = data.own::<Object>().filter(|d| !d.constraints.first_.is_null()) else { return };
        let mut constraints = constraints_read(&IdReader::of(&data), d.constraints);
        // Not as a target of others, but as it is right now.
        let mut ob = EvalObject::of(d, &runtime);
        ob.constraints.clone_from(&constraints);
        let mut objects = EvalObjects::default();
        gather(cx, &mut objects, data.addr, d.parent, &constraints);
        objects.map.insert(data.addr, ob);
        let actions = self.actions_for(cx, &constraints);
        let Some(ob) = objects.get(data.addr) else { return };
        let mut cob = ConstraintOb::new(&objects, &actions, ob, None);
        cob.solve(&mut constraints);
        let solved = cob.finish();
        if let Some(mut e) = cx.graph.eval_mut(id_node) {
            e.object.object_to_world = solved.matrix;
            e.object.constinv = solved.constinv;
            constraints_store(&constraints, &mut e.data, d.constraints);
        }
    }

    fn pose(&self, cx: &EvalContext<'_>, id_node: u32, op: EvalOp) {
        if op == EvalOp::PoseInit {
            init_pose(cx, id_node);
            return;
        }
        // A bone is published as it is when it is done.
        if matches!(op, EvalOp::PoseCleanup | EvalOp::PoseDone | EvalOp::PoseBoneDone(_)) {
            return;
        }
        let found = cx.graph.eval(id_node).and_then(|e| {
            let pose = Arc::clone(&EvalPose::of(e.object.data_eval.as_ref())?.pose);
            Some((e.data.clone(), pose))
        });
        let Some((data, shared)) = found else { return };
        match op {
            EvalOp::PoseInitIk => shared.init_chains(&data, |p| object_kind(cx, p)),
            EvalOp::PoseBone(i) => {
                // Those with constraints have a step for that; at rest there are no chains either.
                let has_other_step = |i: &usize| shared.has_constraints(*i) || shared.is_chain_root(*i);
                let Some(i) = shared.bone_of(i).filter(|i| shared.is_at_rest() || !has_other_step(i)) else { return };
                let mut pose = shared.view_of_bone(&data, i);
                update::pose_bone_without_constraints(&mut pose, &shared.armature, i);
                shared.publish(pose);
            }
            EvalOp::PoseBoneConstraints(i) => {
                let is_here = |i: &usize| !shared.is_at_rest() && !shared.is_chain_root(*i);
                let Some(i) = shared.bone_of(i).filter(is_here) else { return };
                let pose = shared.view_of_bone(&data, i);
                self.solve(cx, id_node, &data, &shared, pose, &[i], |o, a, p| update::pose_eval_bone(o, a, p, i));
            }
            EvalOp::PoseIk(root) => {
                let Some(i) = shared.bone_of(root) else { return };
                let (pose, bones) = (shared.view_of_chains(&data, i), shared.chain_channels(i));
                self.solve(cx, id_node, &data, &shared, pose, &bones, |o, a, p| {
                    update::pose_iktree_evaluate(o, a, p, i);
                });
            }
            EvalOp::PoseSplineIk(root) => {
                let Some(i) = shared.bone_of(root) else { return };
                let (pose, bones) = (shared.view_of_chains(&data, i), shared.chain_channels(i));
                self.solve(cx, id_node, &data, &shared, pose, &bones, |o, a, p| {
                    update::pose_splineik_evaluate(o, a, p, i);
                });
            }
            EvalOp::PoseBoneSegments(i) => {
                let Some(i) = shared.bone_of(i) else { return };
                let mut pose = shared.view();
                if shared.armature.bone(i).segments() > 1 {
                    pose.bbone_segments_compute(&shared.armature, i);
                }
                shared.publish(pose);
            }
            _ => {}
        }
    }
}

impl DnaRig {
    fn actions_for(&self, cx: &EvalContext<'_>, constraints: &[Constraint]) -> Arc<Actions> {
        static NONE: LazyLock<Arc<Actions>> = LazyLock::new(|| Arc::new(Actions::default()));
        let wants = |c: &Constraint| matches!(c.data, ConstraintData::Action(_));
        if constraints.iter().any(wants) { self.animation.actions(cx) } else { Arc::clone(&NONE) }
    }

    /// A step that reads other objects: `bones` are those whose constraints it solves.
    #[allow(clippy::too_many_arguments)]
    fn solve(
        &self,
        cx: &EvalContext<'_>,
        id_node: u32,
        data: &IdData,
        shared: &Arc<SharedPose>,
        pose: Pose,
        bones: &[usize],
        run: impl FnOnce(&mut EvalObjects<'_>, &Actions, Ptr),
    ) {
        let Some(d) = data.own::<Object>() else { return };
        let Some(runtime) = cx.graph.eval(id_node).map(|e| e.object.clone()) else { return };
        let mut objects = EvalObjects::default();
        let mut actions = None;
        for i in bones {
            let constraints = shared.constraints(*i);
            gather(cx, &mut objects, data.addr, d.parent, constraints);
            if actions.is_none() && constraints.iter().any(|c| matches!(c.data, ConstraintData::Action(_))) {
                actions = Some(self.animation.actions(cx));
            }
        }
        let mut ob = EvalObject::of(d, &runtime);
        (ob.armature, ob.pose) = (Some(Arc::clone(&shared.armature)), Some(pose));
        objects.map.insert(data.addr, ob);
        run(&mut objects, actions.as_deref().unwrap_or(&NO_ACTIONS), data.addr);
        let Some(pose) = objects.map.remove(&data.addr).and_then(|o| o.pose) else { return };
        self.store(cx, id_node, data, &pose, bones);
        shared.publish(pose);
    }

    /// What constraints found at their first use stays in the evaluated object.
    fn store(&self, cx: &EvalContext<'_>, id_node: u32, data: &IdData, pose: &Pose, bones: &[usize]) {
        use ConstraintData as C;
        let keeps = |c: &Constraint| matches!(c.data, C::ChildOf(_) | C::DistLimit(_) | C::StretchTo(_));
        for c in bones.iter().map(|i| pose.at(*i)).filter(|c| c.constraints.iter().any(keeps)) {
            let mut new = data.clone();
            constraints_store(&c.constraints, &mut new, c.dna_constraints());
            if !new.is_shared_with(data)
                && let Some(mut e) = cx.graph.eval_mut(id_node)
            {
                constraints_store(&c.constraints, &mut e.data, c.dna_constraints());
            }
        }
    }
}

/// `ObjectType` of an original.
fn object_kind(cx: &EvalContext<'_>, ob: Ptr) -> Option<i16> {
    cx.main.own::<Object>(cx.main.find(ob)?).map(|ob| ob.r#type)
}

/// `BKE_pose_eval_init`.
fn init_pose(cx: &EvalContext<'_>, id_node: u32) {
    let Some((data, last, copied)) =
        cx.graph.eval(id_node).map(|e| (e.data.clone(), e.object.data_eval.clone(), e.copied_at))
    else {
        return;
    };
    let Some(arm) = data.own::<Object>().and_then(|ob| cx.main.find(ob.data)) else { return };
    let Some((armature, arm_copied)) = armature(cx, arm) else { return };
    let copies = [copied, arm_copied];

    let last = EvalPose::of(last.as_ref()).filter(|l| l.copies == copies).map(|l| &*l.pose);

    let Some(pose) = SharedPose::new(&data, &armature, |p| object_kind(cx, p), last) else { return };
    let pose = EvalPose { pose: Arc::new(pose), made: cx.graph.update_count, copies };
    if let Some(mut e) = cx.graph.eval_mut(id_node) {
        e.object.data_eval = Some(Arc::new(pose));
        e.object.last_update_geometry = cx.graph.update_count;
    }
}

/// The bones of an armature at rest, and when its copy was made. Read once for each copy, or every time
/// when it is animated.
fn armature(cx: &EvalContext<'_>, id: IdRef) -> Option<(Arc<Armature>, u64)> {
    let node = cx.graph.find_id_node(id)?;
    let (data, copied) = {
        let e = cx.graph.eval(node)?;
        if let Some(a) = kept_armature(&e) {
            return Some((a, e.copied_at));
        }
        (e.data.clone(), e.copied_at)
    };
    let name = data.id().map(|id| str_of(&id.name).into_owned()).unwrap_or_default();
    let read = Arc::new(Armature::read(&IdReader::of(&data), &name, data.own::<dna::bArmature>()?));
    let mut e = cx.graph.eval_mut(node)?;
    // Another object with the same armature can have been quicker.
    if let Some(a) = kept_armature(&e) {
        return Some((a, e.copied_at));
    }
    e.runtime = Some(Box::new(RigArmature(Arc::clone(&read))));
    Some((read, copied))
}

fn kept_armature(e: &EvalId) -> Option<Arc<Armature>> {
    let kept = e.runtime.as_ref().filter(|_| e.anim.is_none())?.downcast_ref::<RigArmature>()?;
    Some(Arc::clone(&kept.0))
}

/// What the targets of constraints are, with the parents whose space they can be in.
fn gather(cx: &EvalContext<'_>, objects: &mut EvalObjects<'_>, own: Ptr, parent: Ptr, constraints: &[Constraint]) {
    let mut add = |ptr: Ptr, needs_mesh: bool| -> Option<Ptr> {
        if ptr.is_null() || ptr == own {
            return None;
        }
        if let Some((_, ob)) = objects.shared.iter().find(|(p, ob)| *p == ptr && (!needs_mesh || ob.mesh.is_some())) {
            return Some(ob.parent);
        }
        let ob = rig_object(cx, cx.main.find(ptr)?, needs_mesh)?;
        let parent = ob.parent;
        // In front of one without a mesh.
        objects.shared.insert(0, (ptr, ob));
        Some(parent)
    };
    if !constraints.is_empty() {
        add(parent, false);
    }
    for con in constraints {
        let on_mesh = matches!(con.data, ConstraintData::Shrinkwrap(_) | ConstraintData::GeometryAttribute(_));
        for t in con.targets() {
            if let Some(parent) = add(t.tar, on_mesh || !t.subtarget.is_empty()) {
                add(parent, false);
            }
        }
        if let Some(parent) = add(con.space_object, !con.space_subtarget.is_empty()) {
            add(parent, false);
        }
    }
}

/// An evaluated object for those who only read it.
pub(crate) fn rig_object(cx: &EvalContext<'_>, id: IdRef, needs_mesh: bool) -> Option<Arc<EvalObject<'static>>> {
    let node = cx.graph.find_id_node(id)?;
    let key_of = |e: &EvalId| {
        let made = EvalPose::of(e.object.data_eval.as_ref()).map_or(0, |p| p.made);
        let (r, mesh) = (&e.object, u64::from(needs_mesh));
        [e.copied_at, r.last_update_transform, r.last_update_geometry, made, mesh]
    };
    let (key, data, runtime) = {
        let e = cx.graph.eval(node)?;
        let key = key_of(&e);
        if let Some(r) = e.runtime.as_ref().and_then(|r| r.downcast_ref::<RigObject>()).filter(|r| r.key == key) {
            return Some(Arc::clone(&r.ob));
        }
        (key, e.data.clone(), e.object.clone())
    };
    let d = data.own::<Object>()?;
    let mut ob = EvalObject::of(d, &runtime);
    if let Some(eval) = &runtime.data_eval {
        if let Some(p) = EvalPose::of(Some(eval)) {
            (ob.armature, ob.pose) = (Some(Arc::clone(&p.pose.armature)), Some(p.pose.view()));
        } else if let Some(c) = eval.as_any().downcast_ref::<EvalCurveData>() {
            ob.curve = Some(c.curve.clone());
        } else if needs_mesh && let Some(mesh) = eval.mesh() {
            let original = cx.main.find(d.data).and_then(|m| cx.graph.evaluated(m)).map(|m| m.data.clone())?;
            let mut mesh = EvalMesh::of(mesh.into_owned(), &original);
            if let Some(changed) = EvaluatedMesh::of(Some(eval)).filter(|m| m.changed().is_some()) {
                mesh.attributes = changed.attributes();
                mesh.deform_verts = changed.deform_verts().unwrap_or_default();
            }
            ob.mesh = Some(Arc::new(mesh));
        }
    }
    let ob = Arc::new(ob);
    if let Some(mut e) = cx.graph.eval_mut(node)
        && key_of(&e) == key
    {
        e.runtime = Some(Box::new(RigObject { key, ob: Arc::clone(&ob) }));
    }
    Some(ob)
}

/// The points of an object after its Armature modifier, worked out from the evaluated pose.
///
/// **Waits for** the Armature modifier in the crate `modifiers`: until it is in the stack, a mesh whose
/// only modifier it is has [`EvaluatedMesh::not_ported`] `["Armature"]` and its original points, and this
/// is what the stack will give (`armature_deform_verts` with `ArmatureModifierData`'s settings).
#[must_use]
pub fn armature_deformed(graph: &crate::Depsgraph, main: &Main, ob: IdRef) -> Option<Vec<Float3>> {
    const MODIFIER_TYPE_ARMATURE: i32 = 8;
    let e = graph.evaluated(ob)?;
    let mesh = EvaluatedMesh::of(e.object.data_eval.as_ref())?;
    let original = main.id(ob)?;
    let modifiers = original.data.own::<Object>()?.modifiers;
    let (_, m) = original
        .data
        .list::<dna::ArmatureModifierData>(modifiers)
        .find(|(_, m)| m.modifier.r#type == MODIFIER_TYPE_ARMATURE)?;
    let arm = graph.evaluated(main.find(m.object)?)?;
    let pose = &EvalPose::of(arm.object.data_eval.as_ref())?.pose;
    let me = mesh.original.data.own::<dna::Mesh>()?;
    let groups: Vec<String> = mesh
        .original
        .data
        .list::<dna::bDeformGroup>(me.vertex_group_names)
        .map(|(_, g)| str_of(&g.name).into_owned())
        .collect();
    let view = pose.view();
    let deform = blenkernel::armature_deform::ArmatureDeform::new(
        (&*pose.armature, &view),
        &arm.object.object_to_world,
        &e.object.world_to_object,
        &groups,
        m.deformflag,
        &str_of(&m.defgrp_name),
    );
    let mut coords = mesh.mesh_data().positions.clone();
    deform.deform_coords(&mut coords, None, None, mesh.deform_verts().as_ref());
    Some(coords)
}
