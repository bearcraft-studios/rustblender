// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_rigidbody.cc and rna_object_force.cc (caches), v5.3.1.

//! Settings of rigid bodies, and of the caches of physics. There is no Bullet world here to tell of a
//! setting.

use super::strncpy;
use crate::consts::{ID_RECALC_GEOMETRY, NC_OBJECT, ND_POINTCACHE};
use dna::{DnaStruct, PointCache, RigidBodyCon, RigidBodyOb, RigidBodyWorld, RigidBodyWorld_Shared, Scene};
use rna::{DataPtr, Func, PointerRna, Registry, Res, Rna, RnaError};
use std::mem::offset_of;

// DNA_pointcache_types.h, DNA_rigidbody_types.h.
const PTCACHE_OUTDATED: i32 = 1 << 1;
const PTCACHE_EXTERNAL: i32 = 1 << 9;
const RBO_FLAG_DISABLED: i32 = 1 << 5;
const RBO_FLAG_NEEDS_VALIDATE: i32 = 1 << 1;
const RBC_FLAG_USE_BREAKING: i32 = 1 << 3;
const RBC_FLAG_OVERRIDE_SOLVER_ITERATIONS: i32 = 1 << 4;

fn set<T: DnaStruct>(r: &mut Rna, p: &PointerRna, f: impl FnOnce(&mut T)) -> Res<()> {
    f(r.main_mut()?.dna_mut(p.dna()?)?);
    Ok(())
}

/// `SET_FLAG_FROM_TEST`.
fn flag(flags: &mut i32, value: bool, flag: i32) {
    *flags = if value { *flags | flag } else { *flags & !flag };
}

/// `BKE_rigidbody_cache_reset`.
fn cache_reset(r: &mut Rna, world: DataPtr) -> Res<()> {
    let main = r.main()?;
    let shared = main.follow(world.offset(offset_of!(RigidBodyWorld, shared)))?;
    let Some(shared) = shared else { return Ok(()) };
    let Some(cache) = main.follow(shared.offset(offset_of!(RigidBodyWorld_Shared, pointcache)))? else {
        return Ok(());
    };
    r.main_mut()?.dna_mut::<PointCache>(cache)?.flag |= PTCACHE_OUTDATED;
    Ok(())
}

/// `rna_RigidBodyOb_reset`.
fn object_reset(r: &mut Rna) -> Res<()> {
    let Some(scene) = r.context.and_then(|c| c.scene) else { return Ok(()) };
    match r.main()?.follow(scene.offset(offset_of!(Scene, rigidbody_world)))? {
        Some(world) => cache_reset(r, world),
        None => Ok(()),
    }
}

/// `rna_Cache_idname_change`. The names of the object's other caches are not compared, no file is renamed
/// or read.
fn cache_idname_change(r: &mut Rna, p: &PointerRna) -> Res<()> {
    let owner = p.owner_id.ok_or(RnaError::NoData)?;
    let is_object = r.main()?.dna::<dna::ID>(owner)?.name.starts_with(b"OB");
    let cache: &mut PointCache = r.main_mut()?.dna_mut(p.dna()?)?;
    if cache.flag & PTCACHE_EXTERNAL != 0 {
        // The cache of a rigid body world is a scene's.
        let ob = is_object.then_some(owner);
        if let Some(ob) = ob {
            r.id_tag_update(ob, ID_RECALC_GEOMETRY);
        }
        r.add_notifier(NC_OBJECT | ND_POINTCACHE, ob);
        return Err(RnaError::NotPorted("rna_Cache_idname_change: BKE_ptcache_load_external".into()));
    }
    let name = super::chars(&cache.name);
    if name.is_empty() {
        strncpy(&mut cache.prev_name, &name);
        return Ok(());
    }
    Err(RnaError::NotPorted("rna_Cache_idname_change: BKE_ptcache_ids_from_object".into()))
}

pub static FUNCS: &[(&str, Func)] = &[
    ("rna_RigidBodyOb_reset", Func::Update(|r, _, _| object_reset(r))),
    ("rna_RigidBodyWorld_reset", Func::Update(|r, p, _| cache_reset(r, p.dna()?))),
    ("rna_Cache_idname_change", Func::Update(|r, p, _| cache_idname_change(r, p))),
    ("rna_RigidBodyOb_mass_set", Func::FloatSet(|r, p, v| set::<RigidBodyOb>(r, p, |d| d.mass = v))),
    ("rna_RigidBodyOb_friction_set", Func::FloatSet(|r, p, v| set::<RigidBodyOb>(r, p, |d| d.friction = v))),
    ("rna_RigidBodyOb_restitution_set", Func::FloatSet(|r, p, v| set::<RigidBodyOb>(r, p, |d| d.restitution = v))),
    ("rna_RigidBodyOb_collision_margin_set", Func::FloatSet(|r, p, v| set::<RigidBodyOb>(r, p, |d| d.margin = v))),
    // RBO_FLAG_KINEMATIC
    (
        "rna_RigidBodyOb_kinematic_state_set",
        Func::BoolSet(|r, p, v| set::<RigidBodyOb>(r, p, |d| flag(&mut d.flag, v, 1 << 0))),
    ),
    // RBO_FLAG_USE_DEACTIVATION
    (
        "rna_RigidBodyOb_activation_state_set",
        Func::BoolSet(|r, p, v| set::<RigidBodyOb>(r, p, |d| flag(&mut d.flag, v, 1 << 3))),
    ),
    (
        "rna_RigidBodyOb_linear_sleepThresh_set",
        Func::FloatSet(|r, p, v| set::<RigidBodyOb>(r, p, |d| d.lin_sleep_thresh = v)),
    ),
    (
        "rna_RigidBodyOb_angular_sleepThresh_set",
        Func::FloatSet(|r, p, v| set::<RigidBodyOb>(r, p, |d| d.ang_sleep_thresh = v)),
    ),
    ("rna_RigidBodyOb_linear_damping_set", Func::FloatSet(|r, p, v| set::<RigidBodyOb>(r, p, |d| d.lin_damping = v))),
    ("rna_RigidBodyOb_angular_damping_set", Func::FloatSet(|r, p, v| set::<RigidBodyOb>(r, p, |d| d.ang_damping = v))),
    // RBC_FLAG_ENABLED
    (
        "rna_RigidBodyCon_enabled_set",
        Func::BoolSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| flag(&mut d.flag, v, 1 << 0))),
    ),
    (
        "rna_RigidBodyCon_breaking_threshold_set",
        Func::FloatSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| d.breaking_threshold = v)),
    ),
    (
        "rna_RigidBodyCon_spring_stiffness_x_set",
        Func::FloatSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| d.spring_stiffness_x = v)),
    ),
    (
        "rna_RigidBodyCon_spring_stiffness_y_set",
        Func::FloatSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| d.spring_stiffness_y = v)),
    ),
    (
        "rna_RigidBodyCon_spring_stiffness_z_set",
        Func::FloatSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| d.spring_stiffness_z = v)),
    ),
    (
        "rna_RigidBodyCon_spring_stiffness_ang_x_set",
        Func::FloatSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| d.spring_stiffness_ang_x = v)),
    ),
    (
        "rna_RigidBodyCon_spring_stiffness_ang_y_set",
        Func::FloatSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| d.spring_stiffness_ang_y = v)),
    ),
    (
        "rna_RigidBodyCon_spring_stiffness_ang_z_set",
        Func::FloatSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| d.spring_stiffness_ang_z = v)),
    ),
    (
        "rna_RigidBodyCon_spring_damping_x_set",
        Func::FloatSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| d.spring_damping_x = v)),
    ),
    (
        "rna_RigidBodyCon_spring_damping_y_set",
        Func::FloatSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| d.spring_damping_y = v)),
    ),
    (
        "rna_RigidBodyCon_spring_damping_z_set",
        Func::FloatSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| d.spring_damping_z = v)),
    ),
    (
        "rna_RigidBodyCon_spring_damping_ang_x_set",
        Func::FloatSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| d.spring_damping_ang_x = v)),
    ),
    (
        "rna_RigidBodyCon_spring_damping_ang_y_set",
        Func::FloatSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| d.spring_damping_ang_y = v)),
    ),
    (
        "rna_RigidBodyCon_spring_damping_ang_z_set",
        Func::FloatSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| d.spring_damping_ang_z = v)),
    ),
    (
        "rna_RigidBodyCon_motor_lin_max_impulse_set",
        Func::FloatSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| d.motor_lin_max_impulse = v)),
    ),
    // RBC_FLAG_USE_MOTOR_LIN
    (
        "rna_RigidBodyCon_use_motor_lin_set",
        Func::BoolSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| flag(&mut d.flag, v, 1 << 14))),
    ),
    // RBC_FLAG_USE_MOTOR_ANG
    (
        "rna_RigidBodyCon_use_motor_ang_set",
        Func::BoolSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| flag(&mut d.flag, v, 1 << 15))),
    ),
    (
        "rna_RigidBodyCon_motor_lin_target_velocity_set",
        Func::FloatSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| d.motor_lin_target_velocity = v)),
    ),
    (
        "rna_RigidBodyCon_motor_ang_max_impulse_set",
        Func::FloatSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| d.motor_ang_max_impulse = v)),
    ),
    (
        "rna_RigidBodyCon_motor_ang_target_velocity_set",
        Func::FloatSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| d.motor_ang_target_velocity = v)),
    ),
    (
        "rna_RigidBodyOb_shape_set",
        Func::EnumSet(|r, p, v| {
            set::<RigidBodyOb>(r, p, |d| (d.shape, d.flag) = (v as _, d.flag | RBO_FLAG_NEEDS_VALIDATE))
        }),
    ),
    (
        "rna_RigidBodyOb_disabled_set",
        Func::BoolSet(|r, p, v| set::<RigidBodyOb>(r, p, |d| flag(&mut d.flag, !v, RBO_FLAG_DISABLED))),
    ),
    (
        "rna_RigidBodyCon_use_breaking_set",
        Func::BoolSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| flag(&mut d.flag, v, RBC_FLAG_USE_BREAKING))),
    ),
    (
        "rna_RigidBodyCon_override_solver_iterations_set",
        Func::BoolSet(|r, p, v| {
            set::<RigidBodyCon>(r, p, |d| flag(&mut d.flag, v, RBC_FLAG_OVERRIDE_SOLVER_ITERATIONS))
        }),
    ),
    (
        "rna_RigidBodyCon_num_solver_iterations_set",
        Func::IntSet(|r, p, v| set::<RigidBodyCon>(r, p, |d| d.num_solver_iterations = v as _)),
    ),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
