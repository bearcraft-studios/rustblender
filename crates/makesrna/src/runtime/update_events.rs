// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the update callbacks of source/blender/makesrna/intern/rna_*.cc, from
// constraint_tag_update (editors/object/object_constraint.cc) and send_notifiers_after_node_tree_change
// (blenkernel/intern/main_invariants.cc), v5.3.1.

//! What changing a property evaluates again and has drawn again, where the callback also does something
//! that isn't there yet. The tags and notifiers are done all the same, and the name of what is missing is
//! the callback's error. Caches the original frees and this program doesn't have are not named.

use rna::{Data, DataPtr, Func, PointerRna, PropRef, Registry, Res, Rna, RnaError};

/// The definitions' constants, and those only updates use.
mod consts {
    pub use crate::consts::*;
    pub const ARM_HAS_VIZ_DEPS: i32 = 1 << 14;
    pub const ID_RECALC_AUDIO_FPS: i32 = 1 << 16;
    pub const ID_RECALC_BASE_FLAGS: i32 = 1 << 10;
    pub const ID_RECALC_NTREE_OUTPUT: i32 = 1 << 25;
    pub const ID_RECALC_PARAMETERS: i32 = 1 << 21;
    pub const ID_RECALC_PSYS_CHILD: i32 = 1 << 5;
    pub const ID_RECALC_PSYS_PHYS: i32 = 1 << 6;
    pub const ID_RECALC_PSYS_REDO: i32 = 1 << 3;
    pub const NC_UI: i32 = 29 << 24;
    pub const ND_NODE_ASSET_DATA: i32 = 1 << 16;
    pub const ND_PARTICLE: i32 = 27 << 16;
    pub const ND_PROJECT_CHANGED: i32 = 9 << 16;
    pub const ND_UI_FONT: i32 = 1 << 16;
    pub const ND_VERTEX_GROUP: i32 = 92 << 16;
}

fn tag(r: &mut Rna, p: &PointerRna, flags: i32) -> Res<()> {
    r.id_tag_update(p.owner_id.ok_or(RnaError::NoData)?, flags);
    Ok(())
}

/// Told after all else was done.
fn not_ported(what: &'static str) -> Res<()> {
    Err(RnaError::NotPorted(what.into()))
}

fn scene(r: &Rna) -> Option<DataPtr> {
    r.context.and_then(|c| c.scene)
}

fn code(r: &Rna, id: DataPtr) -> Res<[u8; 2]> {
    let name = r.main()?.dna::<dna::ID>(id)?.name;
    Ok([name[0], name[1]])
}

fn owner_code(r: &Rna, p: &PointerRna) -> Res<[u8; 2]> {
    code(r, p.owner_id.ok_or(RnaError::NoData)?)
}

/// An object's type and data.
fn object(r: &Rna, ob: DataPtr) -> Res<(i32, Option<DataPtr>)> {
    let main = r.main()?;
    let o = main.dna::<dna::Object>(ob)?;
    Ok((i32::from(o.r#type), main.find(ob, o.data).filter(|_| !o.data.is_null())))
}

fn object_data(r: &Rna, p: &PointerRna) -> Res<Option<DataPtr>> {
    Ok(object(r, p.owner_id.ok_or(RnaError::NoData)?)?.1)
}

/// The view layer's active object, when it is of the type (any with -1).
fn active(r: &Rna, type_: i32) -> Res<Option<DataPtr>> {
    let Some(ob) = r.context.and_then(|c| c.object) else { return Ok(None) };
    Ok((type_ < 0 || object(r, ob)?.0 == type_).then_some(ob))
}

/// The objects of some types. Those of all scenes where the original takes one scene's: more is
/// evaluated again than needed, never less.
fn objects(r: &Rna, types: &[i32]) -> Res<Vec<DataPtr>> {
    let mut out = Vec::new();
    for ob in r.main()?.ids(*b"OB") {
        if types.contains(&object(r, ob)?.0) {
            out.push(ob);
        }
    }
    Ok(out)
}

/// Another update callback, called from one.
fn call(r: &mut Rna, p: &PointerRna, v: PropRef, name: &'static str) -> Res<()> {
    let all = [FUNCS, super::update::FUNCS, super::rna_space::FUNCS, super::rna_rigidbody::FUNCS];
    match all.iter().flat_map(|f| f.iter()).find(|f| f.0 == name) {
        Some((_, Func::Update(f))) => f(r, p, v),
        _ => not_ported(name),
    }
}

fn users(r: &Rna, p: &PointerRna) -> Res<bool> {
    Ok(r.id::<dna::ID>(p)?.us > 0)
}

/// `rna_tag_animation_update`.
fn tag_animation(r: &mut Rna, p: &PointerRna) -> Res<()> {
    let id = p.owner_id.ok_or(RnaError::NoData)?;
    if let Some(ptr) = r.id_pointer_create(id).ok()
        && let Some(prop) = ptr.type_.and_then(|t| r.brna.struct_find_property(t, "animation_data"))
        && let Some(adt) = r.pointer_get(&ptr, prop)?.dna().ok()
    {
        let main = r.main()?;
        let action = main.dna::<dna::AnimData>(adt)?.action;
        if let Some(action) = main.find(adt, action).filter(|_| !action.is_null()) {
            r.id_tag_update(action, consts::ID_RECALC_ANIMATION);
        }
    }
    r.id_tag_update(id, consts::ID_RECALC_ANIMATION);
    Ok(())
}

/// `constraint_tag_update`, but for the tests of the constraint (`object_test_constraint`), which only
/// mark it as impossible.
fn constraint_tag_update(r: &mut Rna, p: &PointerRna) -> Res<()> {
    let ob = p.owner_id.ok_or(RnaError::NoData)?;
    let bones = if object(r, ob)?.0 == consts::OB_ARMATURE { consts::ID_RECALC_GEOMETRY } else { 0 };
    tag(r, p, bones | consts::ID_RECALC_TRANSFORM)?;
    tag(r, p, consts::ID_RECALC_SYNC_TO_EVAL)
}

/// What `BKE_main_ensure_invariants` leads to for a changed node tree: its notifiers and tags. Whether
/// the tree's output changed isn't asked: it always counts as changed.
fn node_tree_changed(r: &mut Rna, p: &PointerRna) -> Res<()> {
    let tree = p.owner_id.ok_or(RnaError::NoData)?;
    let id = r.main()?.owner(tree).unwrap_or(tree);
    let kind = r.main()?.dna::<dna::bNodeTree>(tree)?.r#type;
    r.add_notifier(consts::NC_NODE | consts::NA_EDITED, Some(id));
    match kind {
        consts::NTREE_SHADER => match &code(r, id)? {
            b"MA" => r.add_notifier(consts::NC_MATERIAL | consts::ND_SHADING, Some(id)),
            b"LA" => r.add_notifier(consts::NC_LAMP | consts::ND_LIGHTING, Some(id)),
            b"WO" => r.add_notifier(consts::NC_WORLD | consts::ND_WORLD, Some(id)),
            _ => {}
        },
        consts::NTREE_COMPOSIT => {
            r.add_notifier(consts::NC_SCENE | consts::ND_NODES, None);
            r.add_notifier(consts::NC_SCENE | consts::ND_COMPO_RESULT, None);
        }
        consts::NTREE_TEXTURE => r.add_notifier(consts::NC_TEXTURE | consts::ND_NODES, Some(id)),
        consts::NTREE_GEOMETRY => r.add_notifier(consts::NC_OBJECT | consts::ND_MODIFIER, Some(id)),
        _ => {}
    }
    r.id_tag_update(tree, consts::ID_RECALC_SYNC_TO_EVAL | consts::ID_RECALC_NTREE_OUTPUT);
    if id != tree {
        r.id_tag_update(id, consts::ID_RECALC_SYNC_TO_EVAL | consts::ID_RECALC_NTREE_OUTPUT);
    }
    Ok(())
}

/// `rna_Curves_update_data`, `rna_Mesh_update_data_legacy_deg_tag_all` and the like.
fn geometry(r: &mut Rna, p: &PointerRna, flags: i32) -> Res<()> {
    if users(r, p)? {
        tag(r, p, flags)?;
        r.add_notifier(consts::NC_GEOM | consts::ND_DATA, p.owner_id);
    }
    Ok(())
}

/// `particle_recalc`.
fn particle_recalc(r: &mut Rna, p: &PointerRna, flag: i32) -> Res<()> {
    let flag = if &owner_code(r, p)? == b"OB" {
        r.main_mut()?.dna_mut::<dna::ParticleSystem>(p.dna()?)?.recalc = flag;
        0
    } else {
        flag
    };
    tag(r, p, consts::ID_RECALC_GEOMETRY | flag)?;
    r.add_notifier(consts::NC_OBJECT | consts::ND_PARTICLE | consts::NA_EDITED, None);
    Ok(())
}

/// `rna_Key_update_data`: the objects whose data has the shape keys.
fn key_update_data(r: &mut Rna, p: &PointerRna) -> Res<()> {
    let from = r.id::<dna::Key>(p)?.from;
    for ob in r.main()?.ids(*b"OB") {
        if r.main()?.dna::<dna::Object>(ob)?.data == from {
            r.id_tag_update(ob, consts::ID_RECALC_GEOMETRY);
            r.add_notifier(consts::NC_OBJECT | consts::ND_MODIFIER, Some(ob));
        }
    }
    Ok(())
}

/// `rna_TextureSlot_update`.
fn texture_slot_update(r: &mut Rna, p: &PointerRna) -> Res<()> {
    use consts::*;
    let id = p.owner_id;
    tag(r, p, 0)?;
    match &owner_code(r, p)? {
        b"MA" => {
            r.add_notifier(NC_MATERIAL | ND_SHADING, id);
            r.add_notifier(NC_MATERIAL | ND_SHADING_DRAW, id);
        }
        b"WO" => r.add_notifier(NC_WORLD, id),
        b"LA" => {
            r.add_notifier(NC_LAMP | ND_LIGHTING, id);
            r.add_notifier(NC_LAMP | ND_LIGHTING_DRAW, id);
        }
        b"BR" => r.add_notifier(NC_BRUSH, id),
        b"LS" => r.add_notifier(NC_LINESTYLE, id),
        b"PA" => {
            // Which of the particles are made again depends on what the texture is for: all here.
            tag(r, p, ID_RECALC_GEOMETRY | ID_RECALC_PSYS_RESET | ID_RECALC_PSYS_CHILD)?;
            r.add_notifier(NC_OBJECT | ND_PARTICLE | NA_EDITED, None);
        }
        _ => {}
    }
    Ok(())
}

/// `rna_Texture_update`.
fn texture_update(r: &mut Rna, p: &PointerRna) -> Res<()> {
    match &owner_code(r, p)? {
        b"TE" => {
            tag(r, p, 0)?;
            tag(r, p, consts::ID_RECALC_EDITORS)?;
            r.add_notifier(consts::NC_TEXTURE, p.owner_id);
            r.add_notifier(consts::NC_MATERIAL | consts::ND_SHADING_DRAW, None);
            Ok(())
        }
        b"NT" => node_tree_changed(r, p),
        _ => Ok(()),
    }
}

/// `rna_SpaceProperties_context_update`: these tabs have previews.
fn properties_context_update(r: &mut Rna, p: &PointerRna) -> Res<()> {
    let at = p.dna()?;
    let space = r.main_mut()?.dna_mut::<dna::SpaceProperties>(at)?;
    let previews = [consts::BCONTEXT_WORLD, consts::BCONTEXT_MATERIAL, consts::BCONTEXT_TEXTURE, consts::BCONTEXT_DATA];
    if previews.contains(&i32::from(space.mainb)) {
        space.preview = 1;
    }
    Ok(())
}

/// `rna_SpaceProperties_pin_id_update`.
fn properties_pin_id_update(r: &mut Rna, p: &PointerRna) -> Res<()> {
    let at = p.dna()?;
    let pin = r.main()?.dna::<dna::SpaceProperties>(at)?.pinid;
    let Some(id) = r.main()?.find(at, pin).filter(|_| !pin.is_null()) else {
        r.main_mut()?.dna_mut::<dna::SpaceProperties>(at)?.flag &= !(consts::SB_PIN_CONTEXT as u8);
        return Ok(());
    };
    let type_ = match &code(r, id)? {
        b"MA" => consts::NC_MATERIAL | consts::ND_SHADING,
        b"TE" => consts::NC_TEXTURE,
        b"WO" => consts::NC_WORLD,
        b"LA" => consts::NC_LAMP,
        _ => return Ok(()),
    };
    r.add_notifier(type_, None);
    Ok(())
}

/// `rna_Object_active_shape_update` out of edit mode.
fn active_shape_update(r: &mut Rna, p: &PointerRna) -> Res<()> {
    r.add_notifier(consts::NC_OBJECT | consts::ND_TRANSFORM, p.owner_id);
    tag(r, p, consts::ID_RECALC_GEOMETRY)?;
    r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, p.owner_id);
    Ok(())
}

/// `rna_ImageUser_update`.
fn image_user_update(r: &mut Rna, p: &PointerRna) -> Res<()> {
    let Some(id) = p.owner_id else { return Ok(()) };
    if &code(r, id)? == b"NT" {
        return node_tree_changed(r, p);
    }
    tag(r, p, 0)?;
    tag(r, p, consts::ID_RECALC_EDITORS)
}

/// `rna_FieldSettings_update`.
fn field_update(r: &mut Rna, p: &PointerRna) -> Res<()> {
    use consts::*;
    let particles = &owner_code(r, p)? == b"PA";
    let reset = if particles { ID_RECALC_GEOMETRY | ID_RECALC_PSYS_RESET } else { 0 };
    tag(r, p, ID_RECALC_TRANSFORM | ID_RECALC_ANIMATION | reset)?;
    if !particles {
        let at = p.dna()?;
        let field = r.main()?.dna::<dna::PartDeflect>(at)?;
        let shapes = [PFIELD_SHAPE_SURFACE, PFIELD_SHAPE_POINTS];
        if shapes.contains(&i32::from(field.shape)) || i32::from(field.forcefield) == PFIELD_GUIDE {
            tag(r, p, ID_RECALC_GEOMETRY)?;
        }
    }
    r.add_notifier(NC_OBJECT | ND_DRAW, if particles { None } else { p.owner_id });
    Ok(())
}

/// `rna_FieldSettings_shape_update`, `rna_FieldSettings_dependency_update`: an object's field.
fn field_shape_update(r: &mut Rna, p: &PointerRna) -> Res<()> {
    use consts::*;
    if &owner_code(r, p)? == b"PA" {
        return Ok(());
    }
    tag(r, p, ID_RECALC_TRANSFORM)?;
    r.add_notifier(NC_OBJECT | ND_DRAW, p.owner_id);
    r.add_notifier(NC_OBJECT | ND_MODIFIER, p.owner_id);
    not_ported("rna_FieldSettings_shape_update: check_force_modifiers")
}

/// `rna_Scene_simplify_update_impl`: what a simplified scene may show in another way.
fn simplify(r: &mut Rna, p: &PointerRna, always: bool) -> Res<()> {
    use consts::*;
    let Some(at) = p.owner_id else { return Ok(()) };
    if always || r.main()?.dna::<dna::Scene>(at)?.r.mode & R_SIMPLIFY != 0 {
        for ob in objects(r, &[OB_MESH, OB_CURVES_LEGACY, OB_SURF, OB_FONT, OB_MBALL, OB_VOLUME, OB_GREASE_PENCIL])? {
            r.id_tag_update(ob, ID_RECALC_GEOMETRY);
        }
        r.add_notifier(NC_GEOM | ND_DATA, None);
        r.add_notifier(NC_OBJECT | ND_DRAW, None);
        r.id_tag_update(at, ID_RECALC_SYNC_TO_EVAL);
    }
    Ok(())
}

/// `rna_Mesh_...`-like tags of the active object with a notifier (`rna_Paint_update`, `rna_Sculpt_update`).
fn active_object(r: &mut Rna, type_: i32, flags: i32, note: i32) -> Res<()> {
    if let Some(ob) = active(r, type_)? {
        r.id_tag_update(ob, flags);
        r.add_notifier(note, Some(ob));
    }
    Ok(())
}

/// `rna_grease_pencil_update`, of an object or its data.
fn grease_pencil_update(r: &mut Rna, p: &PointerRna) -> Res<()> {
    let id = p.owner_id.ok_or(RnaError::NoData)?;
    let data = match &code(r, id)? {
        b"OB" => match object(r, id)? {
            (consts::OB_GREASE_PENCIL, Some(data)) => data,
            _ => return Ok(()),
        },
        _ => id,
    };
    r.id_tag_update(data, consts::ID_RECALC_GEOMETRY);
    r.add_notifier(consts::NC_GPENCIL | consts::NA_EDITED, None);
    Ok(())
}

/// `rna_SceneEEVEE_clamp_surface_indirect_update`: the light probes and the world.
fn clamp_surface_indirect_update(r: &mut Rna) -> Res<()> {
    for ob in objects(r, &[consts::OB_LIGHTPROBE])? {
        r.id_tag_update(ob, consts::ID_RECALC_TRANSFORM);
    }
    if let Some(scene) = scene(r) {
        let main = r.main()?;
        let world = main.dna::<dna::Scene>(scene)?.world;
        if let Some(world) = main.find(scene, world).filter(|_| !world.is_null()) {
            r.id_tag_update(world, consts::ID_RECALC_SHADING);
        }
    }
    Ok(())
}

/// `rna_Boids_reset`.
fn boids_reset(r: &mut Rna, p: &PointerRna) -> Res<()> {
    let flag = if p.type_.is_some() && p.type_ == r.brna.struct_find("ParticleSystem") {
        r.main_mut()?.dna_mut::<dna::ParticleSystem>(p.dna()?)?.recalc = consts::ID_RECALC_PSYS_RESET;
        0
    } else {
        consts::ID_RECALC_PSYS_RESET
    };
    tag(r, p, consts::ID_RECALC_GEOMETRY | flag)?;
    r.add_notifier(consts::NC_OBJECT | consts::ND_PARTICLE | consts::NA_EDITED, None);
    Ok(())
}

/// `rna_Particle_hair_dynamics_update`.
fn hair_dynamics_update(r: &mut Rna, p: &PointerRna) -> Res<()> {
    let has_cloth = !r.main()?.dna::<dna::ParticleSystem>(p.dna()?)?.clmd.is_null();
    if has_cloth {
        r.add_notifier(consts::NC_OBJECT | consts::ND_PARTICLE | consts::NA_EDITED, None);
    } else {
        particle_recalc(r, p, consts::ID_RECALC_PSYS_REDO)?;
    }
    tag(r, p, consts::ID_RECALC_GEOMETRY)?;
    r.relations_tag_update();
    if has_cloth { Ok(()) } else { not_ported("rna_Particle_hair_dynamics_update: BKE_modifier_new") }
}

/// `rna_Particle_abspathtime_update`.
fn abspathtime_update(r: &mut Rna, p: &PointerRna) -> Res<()> {
    let s = r.main_mut()?.dna_mut::<dna::ParticleSettings>(p.dna()?)?;
    let delta = s.end + s.lifetime - s.sta;
    if s.draw & consts::PART_ABS_PATH_TIME != 0 {
        s.path_start = s.sta + s.path_start * delta;
        s.path_end = s.sta + s.path_end * delta;
    } else {
        s.path_start = (s.path_start - s.sta) / delta;
        s.path_end = (s.path_end - s.sta) / delta;
    }
    particle_recalc(r, p, consts::ID_RECALC_PSYS_REDO)
}

/// `rna_ChannelDriver_update_data`.
fn driver_update(r: &mut Rna, p: &PointerRna) -> Res<()> {
    r.main_mut()?.dna_mut::<dna::ChannelDriver>(p.dna()?)?.flag &= !consts::DRIVER_FLAG_INVALID;
    r.relations_tag_update();
    tag(r, p, consts::ID_RECALC_TRANSFORM | consts::ID_RECALC_GEOMETRY)?;
    let scene = scene(r);
    r.add_notifier(consts::NC_SCENE | consts::ND_FRAME, scene);
    Ok(())
}

/// `rna_SceneEEVEE_shadow_resolution_update`.
fn shadow_resolution_update(r: &mut Rna) -> Res<()> {
    for ob in objects(r, &[consts::OB_LAMP])? {
        r.id_tag_update(ob, consts::ID_RECALC_SHADING);
    }
    r.add_notifier(consts::NC_GEOM | consts::ND_DATA, None);
    r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, None);
    if let Some(scene) = scene(r) {
        r.id_tag_update(scene, consts::ID_RECALC_SYNC_TO_EVAL);
    }
    Ok(())
}

/// `rna_ColorRamp_update`.
fn color_ramp_update(r: &mut Rna, p: &PointerRna) -> Res<()> {
    use consts::*;
    if p.owner_id.is_none() || matches!(p.data, Data::Null) {
        return Ok(());
    }
    match &owner_code(r, p)? {
        b"MA" => {
            tag(r, p, 0)?;
            r.add_notifier(NC_MATERIAL | ND_SHADING_DRAW, p.owner_id);
        }
        b"NT" => node_tree_changed(r, p)?,
        b"TE" => {
            tag(r, p, 0)?;
            r.add_notifier(NC_TEXTURE, p.owner_id);
        }
        b"LS" => r.add_notifier(NC_LINESTYLE, p.owner_id),
        b"OB" | b"PA" => r.add_notifier(NC_OBJECT | ND_PARTICLE | NA_EDITED, p.owner_id),
        _ => {}
    }
    Ok(())
}

#[rustfmt::skip]
#[allow(clippy::unnecessary_wraps)]
static FUNCS: &[(&str, Func)] = &[
    ("rna_AnimData_dependency_update", Func::Update(|r, p, v| { r.relations_tag_update(); call(r, p, v, "rna_AnimData_update") })),
    ("rna_Boids_reset", Func::Update(|r, p, _| boids_reset(r, p))),
    ("rna_Boids_reset_deps", Func::Update(|r, p, _| { r.relations_tag_update(); boids_reset(r, p) })),
    ("rna_Particle_hair_dynamics_update", Func::Update(|r, p, _| hair_dynamics_update(r, p))),
    ("rna_Particle_abspathtime_update", Func::Update(|r, p, _| abspathtime_update(r, p))),
    ("rna_ChannelDriver_update_data", Func::Update(|r, p, _| driver_update(r, p))),
    ("rna_Scene_update_active_object_data", Func::Update(|r, _, _| {
        if let Some(ob) = active(r, -1)? {
            r.id_tag_update(ob, consts::ID_RECALC_GEOMETRY);
            r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, Some(ob));
        }
        Ok(())
    })),
    ("rna_all_grease_pencil_update", Func::Update(|r, _, _| {
        for pencil in r.main()?.ids(*b"GP") {
            r.id_tag_update(pencil, consts::ID_RECALC_GEOMETRY);
        }
        r.add_notifier(consts::NC_GPENCIL | consts::NA_EDITED, None);
        Ok(())
    })),
    ("rna_Curves_update_draw", Func::Update(|r, p, _| {
        if users(r, p)? {
            r.add_notifier(consts::NC_GEOM | consts::ND_DATA, p.owner_id);
        }
        Ok(())
    })),
    ("rna_FModifier_update", Func::Update(|r, p, _| tag_animation(r, p))),
    ("rna_FCurve_update_data", Func::Update(|r, p, _| { tag_animation(r, p)?; not_ported("rna_FCurve_update_data: BKE_fcurve_handles_recalc") })),
    ("rna_Curves_update_data", Func::Update(|r, p, _| geometry(r, p, 0))),
    ("rna_PointCloud_update_data", Func::Update(|r, p, _| geometry(r, p, 0))),
    ("rna_Mesh_update_data_legacy_deg_tag_all", Func::Update(|r, p, _| geometry(r, p, 0))),
    ("rna_Mesh_update_geom_and_params", Func::Update(|r, p, _| geometry(r, p, consts::ID_RECALC_GEOMETRY | consts::ID_RECALC_PARAMETERS))),
    ("rna_Curve_resolution_u_update_data", Func::Update(|r, p, _| { geometry(r, p, 0)?; not_ported("rna_Curve_resolution_u_update_data: Nurb::resolu") })),
    ("rna_Curve_resolution_v_update_data", Func::Update(|r, p, _| { geometry(r, p, 0)?; not_ported("rna_Curve_resolution_v_update_data: Nurb::resolv") })),
    ("rna_Curve_update_points", Func::Update(|r, p, _| { geometry(r, p, 0)?; not_ported("rna_Curve_update_points: BKE_nurb_handles_calc") })),
    ("rna_Curve_bevel_resolution_update", Func::Update(|r, p, _| { geometry(r, p, 0)?; not_ported("rna_Curve_bevel_resolution_update: BKE_curveprofile_init") })),
    ("rna_Nurb_update_cyclic_u", Func::Update(|r, p, _| { geometry(r, p, 0)?; not_ported("rna_Nurb_update_cyclic_u: BKE_nurb_knot_calc_u") })),
    ("rna_Curve_texspace_set", Func::Update(|_, _, _| not_ported("rna_Curve_texspace_set: BKE_curve_texspace_calc"))),
    ("rna_Lattice_update_data_editlatt", Func::Update(|r, p, _| { tag(r, p, 0)?; r.add_notifier(consts::NC_GEOM | consts::ND_DATA, p.owner_id); Ok(()) })),
    ("rna_Lattice_update_size", Func::Update(|r, p, _| { tag(r, p, 0)?; r.add_notifier(consts::NC_GEOM | consts::ND_DATA, p.owner_id); not_ported("rna_Lattice_update_size: BKE_lattice_resize") })),
    ("rna_Key_update_data", Func::Update(|r, p, _| key_update_data(r, p))),
    ("rna_ShapeKey_update_minmax", Func::Update(|r, p, _| {
        let at = p.dna()?;
        let k = r.main_mut()?.dna_mut::<dna::KeyBlock>(at)?;
        if k.curval >= k.slidermin && k.curval <= k.slidermax { return Ok(()); }
        k.curval = k.curval.max(k.slidermin).min(k.slidermax);
        key_update_data(r, p)
    })),
    ("rna_SpaceView3D_show_overlay_update", Func::Update(|r, p, v| {
        let at = p.dna()?;
        let edit = r.main()?.dna::<dna::View3D>(at)?.overlay.edit_flag;
        if edit & consts::V3D_OVERLAY_EDIT_RETOPOLOGY != 0 { call(r, p, v, "rna_SpaceView3D_retopology_update") } else { Ok(()) }
    })),
    ("rna_SpaceView3D_retopology_update", Func::Update(|r, _, _| { if let Some(scene) = scene(r) { r.id_tag_update(scene, consts::ID_RECALC_BASE_FLAGS); } Ok(()) })),
    ("rna_SpaceProperties_context_update", Func::Update(|r, p, _| properties_context_update(r, p))),
    ("rna_SpaceProperties_pin_id_update", Func::Update(|r, p, _| properties_pin_id_update(r, p))),
    ("rna_Object_data_update", Func::Update(|r, p, v| call(r, p, v, "rna_Object_internal_update_data_dependency"))),
    ("rna_Object_active_shape_update", Func::Update(|r, p, _| active_shape_update(r, p))),
    ("rna_BevelModifier_update_segments", Func::Update(|r, p, v| { call(r, p, v, "rna_Modifier_update")?; not_ported("rna_BevelModifier_update_segments: BKE_curveprofile_init") })),
    ("rna_CurveModifier_dependency_update", Func::Update(|r, p, v| { r.relations_tag_update(); call(r, p, v, "rna_Modifier_update") })),
    ("rna_ArrayModifier_dependency_update", Func::Update(|r, p, v| { r.relations_tag_update(); call(r, p, v, "rna_Modifier_update") })),
    ("rna_CorrectiveSmoothModifier_rest_source_update", Func::Update(|r, p, v| { call(r, p, v, "rna_Modifier_update")?; not_ported("rna_CorrectiveSmoothModifier_rest_source_update: bind_coords") })),
    ("rna_DataTransferModifier_use_data_update", Func::Update(|r, p, v| { call(r, p, v, "rna_Modifier_dependency_update")?; not_ported("rna_DataTransferModifier_use_data_update: data_types") })),
    ("rna_DataTransferModifier_data_types_update", Func::Update(|r, p, v| { call(r, p, v, "rna_Modifier_dependency_update")?; not_ported("rna_DataTransferModifier_data_types_update: flags") })),
    ("rna_ImageUser_update", Func::Update(|r, p, _| image_user_update(r, p))),
    ("rna_ImageUser_relations_update", Func::Update(|r, p, _| { image_user_update(r, p)?; r.relations_tag_update(); Ok(()) })),
    ("rna_FieldSettings_update", Func::Update(|r, p, _| field_update(r, p))),
    ("rna_FieldSettings_shape_update", Func::Update(|r, p, _| field_shape_update(r, p))),
    ("rna_FieldSettings_dependency_update", Func::Update(|r, p, _| {
        r.relations_tag_update();
        if &owner_code(r, p)? == b"PA" { tag(r, p, consts::ID_RECALC_TRANSFORM | consts::ID_RECALC_GEOMETRY | consts::ID_RECALC_ANIMATION | consts::ID_RECALC_PSYS_RESET)?; }
        field_shape_update(r, p)
    })),
    ("rna_CollisionSettings_dependency_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_TRANSFORM | consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, p.owner_id); not_ported("rna_CollisionSettings_dependency_update: modifier_add") })),
    ("rna_EffectorWeight_update", Func::Update(|r, p, _| {
        if &owner_code(r, p)? == b"SC" { return not_ported("rna_EffectorWeight_update: BKE_ptcache_object_reset"); }
        tag(r, p, consts::ID_RECALC_GEOMETRY | consts::ID_RECALC_PSYS_RESET)?;
        r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, None);
        Ok(())
    })),
    ("rna_TextureSlot_update", Func::Update(|r, p, _| texture_slot_update(r, p))),
    ("rna_Texture_update", Func::Update(|r, p, _| texture_update(r, p))),
    ("rna_Texture_mapping_update", Func::Update(|r, p, _| { texture_update(r, p)?; not_ported("rna_Texture_mapping_update: BKE_texture_mapping_init") })),
    ("rna_ColorRamp_update", Func::Update(|r, p, _| color_ramp_update(r, p))),
    ("rna_CurveMapping_tone_update", Func::Update(|r, p, _| {
        let at = p.dna()?;
        let curve = r.main_mut()?.dna_mut::<dna::CurveMapping>(at)?;
        if i32::from(curve.tone) == consts::CURVE_TONE_FILMLIKE { curve.cur = 3; }
        r.add_notifier(consts::NC_NODE | consts::NA_EDITED, None);
        r.add_notifier(consts::NC_SCENE | consts::ND_SEQUENCER, None);
        Ok(())
    })),
    ("rna_ColorManagement_update", Func::Update(|r, p, _| {
        if p.owner_id.is_none() { return Ok(()); }
        if &owner_code(r, p)? != b"SC" { return not_ported("rna_ColorManagement_update: rna_display_and_view_settings_node_update"); }
        r.add_notifier(consts::NC_SCENE | consts::ND_SEQUENCER, None);
        Ok(())
    })),
    ("rna_MaterialGpencil_update", Func::Update(|r, p, v| {
        call(r, p, v, "rna_Material_update")?;
        for ob in objects(r, &[consts::OB_GREASE_PENCIL])? {
            if let Some(data) = object(r, ob)?.1 { r.id_tag_update(data, consts::ID_RECALC_GEOMETRY); }
        }
        r.add_notifier(consts::NC_GPENCIL | consts::ND_DATA, p.owner_id);
        Ok(())
    })),
    ("rna_LineStyle_use_nodes_update", Func::Update(|r, p, v| { call(r, p, v, "rna_LineStyle_update")?; not_ported("rna_LineStyle_use_nodes_update: BKE_linestyle_default_shader") })),
    ("rna_Paint_update", Func::Update(|r, _, _| active_object(r, -1, consts::ID_RECALC_SHADING, consts::NC_OBJECT | consts::ND_OB_SHADING))),
    ("rna_Sculpt_update", Func::Update(|r, _, _| active_object(r, -1, consts::ID_RECALC_GEOMETRY, consts::NC_OBJECT | consts::ND_MODIFIER))),
    ("rna_PaintModeSettings_canvas_source_update", Func::Update(|r, _, _| { active_object(r, consts::OB_MESH, 0, consts::NC_GEOM | consts::ND_DATA)?; not_ported("rna_PaintModeSettings_canvas_source_update: BKE_texpaint_slots_refresh_object") })),
    ("rna_ImaPaint_canvas_update", Func::Update(|r, _, _| { if active(r, consts::OB_MESH)?.is_some() { r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, None); } not_ported("rna_ImaPaint_canvas_update: ED_space_image_sync") })),
    ("rna_ImaPaint_stencil_update", Func::Update(|r, _, _| { if active(r, consts::OB_MESH)?.is_some() { r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, None); } not_ported("rna_ImaPaint_stencil_update: ED_paint_proj_mesh_data_check") })),
    ("rna_ImaPaint_mode_update", Func::Update(|r, _, _| { if active(r, consts::OB_MESH)?.is_some() { r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, None); } not_ported("rna_ImaPaint_mode_update: BKE_texpaint_slots_refresh_object") })),
    ("rna_MeshAutomaskingSettings_update", Func::Update(|r, p, _| {
        let scene = scene(r);
        match &owner_code(r, p)? { b"BR" => r.add_notifier(consts::NC_BRUSH | consts::NA_EDITED, None), _ => r.add_notifier(consts::NC_SCENE | consts::ND_TOOLSETTINGS, scene) }
        Ok(())
    })),
    ("rna_grease_pencil_update", Func::Update(|r, p, _| grease_pencil_update(r, p))),
    ("rna_grease_pencil_dependency_update", Func::Update(|r, p, _| { grease_pencil_update(r, p)?; r.relations_tag_update(); Ok(()) })),
    ("rna_grease_pencil_autolock", Func::Update(|r, p, _| { grease_pencil_update(r, p)?; not_ported("rna_grease_pencil_autolock: autolock_inactive_layers") })),
    ("rna_Collection_sort_index_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SYNC_TO_EVAL | consts::ID_RECALC_HIERARCHY)?; r.relations_tag_update(); r.add_notifier(consts::NC_SCENE | consts::ND_LAYER, None); Ok(()) })),
    ("rna_Bone_hide_update", Func::Update(|r, p, _| {
        let at = p.dna()?;
        let bone = r.main_mut()?.dna_mut::<dna::Bone>(at)?;
        if bone.flag & (consts::BONE_HIDDEN_A | consts::BONE_UNSELECTABLE) != 0 { bone.flag &= !(consts::BONE_SELECTED | consts::BONE_TIPSEL | consts::BONE_ROOTSEL); }
        r.add_notifier(consts::NC_OBJECT | consts::ND_BONE_SELECT, p.owner_id);
        tag(r, p, consts::ID_RECALC_SYNC_TO_EVAL)
    })),
    ("rna_Bone_bbone_handle_update", Func::Update(|r, p, v| { call(r, p, v, "rna_Armature_dependency_update")?; not_ported("rna_Bone_bbone_handle_update: BKE_pchan_rebuild_bbone_handles") })),
    ("rna_Pose_select_update", Func::Update(|r, p, _| {
        if let Some(arm) = object_data(r, p)? {
            if r.main()?.dna::<dna::bArmature>(arm)?.flag & consts::ARM_HAS_VIZ_DEPS != 0 { tag(r, p, consts::ID_RECALC_GEOMETRY)?; }
            r.id_tag_update(arm, consts::ID_RECALC_SYNC_TO_EVAL);
        }
        r.add_notifier(consts::NC_GEOM | consts::ND_DATA, p.owner_id);
        r.add_notifier(consts::NC_ANIMATION | consts::ND_ANIMCHAN, p.owner_id);
        Ok(())
    })),
    ("rna_NlaStrip_transform_update", Func::Update(|r, p, v| { call(r, p, v, "rna_NlaStrip_update")?; not_ported("rna_NlaStrip_transform_update: BKE_nlameta_flush_transforms") })),
    ("rna_Camera_custom_update", Func::Update(|r, p, _| { tag(r, p, 0)?; not_ported("rna_Camera_custom_update: update_custom_camera") })),
    ("rna_Scene_set_update", Func::Update(|r, p, _| {
        r.relations_tag_update();
        tag(r, p, consts::ID_RECALC_BASE_FLAGS)?;
        let at = p.owner_id.ok_or(RnaError::NoData)?;
        let set = r.id::<dna::Scene>(p)?.set;
        if let Some(set) = r.main()?.find(at, set).filter(|_| !set.is_null()) { r.id_tag_update(set, consts::ID_RECALC_BASE_FLAGS); }
        Ok(())
    })),
    ("rna_Scene_use_simplify_update", Func::Update(|r, p, _| simplify(r, p, true))),
    ("rna_Scene_simplify_update", Func::Update(|r, p, _| simplify(r, p, false))),
    ("rna_Scene_simplify_volume_update", Func::Update(|r, p, _| simplify(r, p, false))),
    ("rna_Scene_use_simplify_normals_update", Func::Update(|r, p, _| simplify(r, p, false))),
    ("rna_Scene_mesh_quality_update", Func::Update(|r, p, v| {
        for ob in objects(r, &[consts::OB_MESH, consts::OB_CURVES_LEGACY, consts::OB_VOLUME, consts::OB_MBALL])? { r.id_tag_update(ob, consts::ID_RECALC_GEOMETRY); }
        call(r, p, v, "rna_Scene_render_update")
    })),
    ("rna_SceneEEVEE_shadow_resolution_update", Func::Update(|r, _, _| shadow_resolution_update(r))),
    ("rna_SceneEEVEE_clamp_surface_indirect_update", Func::Update(|r, _, _| clamp_surface_indirect_update(r))),
    ("rna_Scene_compositing_node_group_update", Func::Update(|r, p, _| { r.relations_tag_update(); tag(r, p, consts::ID_RECALC_COMPOSITOR)?; r.add_notifier(consts::NC_SCENE | consts::ND_COMPO_RESULT, p.owner_id); not_ported("rna_Scene_compositing_node_group_update: update_effect_node_group_interface") })),
    ("rna_Physics_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SYNC_TO_EVAL)?; not_ported("rna_Physics_update: BKE_ptcache_object_reset") })),
    ("rna_Cache_change", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; not_ported("rna_Cache_change: BKE_ptcache_id_find") })),
    ("rna_Particle_redo", Func::Update(|r, p, _| particle_recalc(r, p, consts::ID_RECALC_PSYS_REDO))),
    ("rna_Particle_redo_dependency", Func::Update(|r, p, _| { r.relations_tag_update(); particle_recalc(r, p, consts::ID_RECALC_PSYS_REDO) })),
    ("rna_Particle_redo_count", Func::Update(|r, p, _| { particle_recalc(r, p, consts::ID_RECALC_PSYS_REDO)?; not_ported("rna_Particle_redo_count: psys_check_group_weights") })),
    ("rna_Particle_reset", Func::Update(|r, p, _| particle_recalc(r, p, consts::ID_RECALC_PSYS_RESET))),
    ("rna_Particle_reset_dependency", Func::Update(|r, p, _| { r.relations_tag_update(); particle_recalc(r, p, consts::ID_RECALC_PSYS_RESET) })),
    ("rna_Particle_redo_child", Func::Update(|r, p, _| particle_recalc(r, p, consts::ID_RECALC_PSYS_CHILD))),
    ("rna_ParticleSettings_use_clump_curve_update", Func::Update(|r, p, _| { particle_recalc(r, p, consts::ID_RECALC_PSYS_CHILD)?; not_ported("rna_ParticleSettings_use_clump_curve_update: BKE_particlesettings_clump_curve_init") })),
    ("rna_ParticleSettings_use_roughness_curve_update", Func::Update(|r, p, _| { particle_recalc(r, p, consts::ID_RECALC_PSYS_CHILD)?; not_ported("rna_ParticleSettings_use_roughness_curve_update: BKE_particlesettings_rough_curve_init") })),
    ("rna_ParticleSettings_use_twist_curve_update", Func::Update(|r, p, _| { particle_recalc(r, p, consts::ID_RECALC_PSYS_CHILD)?; not_ported("rna_ParticleSettings_use_twist_curve_update: BKE_particlesettings_twist_curve_init") })),
    ("rna_Particle_change_type", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY | consts::ID_RECALC_PSYS_RESET)?; r.add_notifier(consts::NC_OBJECT | consts::ND_PARTICLE | consts::NA_EDITED, None); r.relations_tag_update(); not_ported("rna_Particle_change_type: psys_changed_type") })),
    ("rna_Particle_change_physics_type", Func::Update(|r, p, _| { particle_recalc(r, p, consts::ID_RECALC_PSYS_RESET | consts::ID_RECALC_PSYS_PHYS)?; not_ported("rna_Particle_change_physics_type: BoidSettings") })),
    ("rna_Particle_target_redo", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_PARTICLE | consts::NA_EDITED, None); not_ported("rna_Particle_target_redo: rna_particle_system_for_target") })),
    ("rna_Fluid_datacache_reset", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; not_ported("rna_Fluid_datacache_reset: BKE_fluid_cache_free") })),
    ("rna_fluid_set_type", Func::Update(|r, p, v| { call(r, p, v, "rna_Modifier_dependency_update")?; not_ported("rna_fluid_set_type: BKE_fluid_modifier_create_type_data") })),
    ("rna_AnimData_action_slot_update", Func::Update(|r, p, v| { call(r, p, v, "rna_AnimData_dependency_update")?; not_ported("rna_AnimData_action_slot_update: animrig::Slot::users_invalidate") })),
    ("rna_AnimData_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_TRANSFORM | consts::ID_RECALC_GEOMETRY | consts::ID_RECALC_ANIMATION)?; Ok(()) })),
    ("rna_Area_ui_type_update", Func::Update(|r, p, v| { call(r, p, v, "rna_Area_type_update")?; not_ported("rna_Area_ui_type_update: ED_area_tag_refresh") })),
    ("rna_Attribute_update_data", Func::Update(|r, p, _| geometry(r, p, 0))),
    ("rna_AttributeGroup_update_active", Func::Update(|r, p, v| { call(r, p, v, "rna_Attribute_update_data")?; Ok(()) })),
    ("rna_AttributeGroup_update_active_color", Func::Update(|r, p, _| { if users(r, p)? { tag(r, p, 0)?; r.add_notifier(consts::NC_GEOM | consts::ND_DATA, p.owner_id); } Ok(()) })),
    // Nothing is left of it in the original.
    ("rna_Object_particle_update", Func::Update(|_, _, _| Ok(()))),
    ("rna_BlenderProject_name_update", Func::Update(|r, p, v| { call(r, p, v, "rna_BlenderProject_update")?; r.add_notifier(consts::NC_WM | consts::ND_PROJECT_CHANGED, None); Ok(()) })),
    ("rna_BlenderProject_update", Func::Update(|r, _, _| { r.add_notifier(consts::NC_WINDOW, None); not_ported("rna_BlenderProject_update: project_mark_dirty") })),
    ("rna_BoneColor_update", Func::Update(|r, _, _| { r.add_notifier(consts::NC_OBJECT | consts::ND_BONE_SELECT, None); Ok(()) })),
    ("rna_BrushCurvesSculptSettings_update", Func::Update(|_, _, _| {  Ok(()) })),
    ("rna_Brush_color_update", Func::Update(|r, p, v| { call(r, p, v, "rna_Brush_update")?; not_ported("rna_Brush_color_update: BKE_brush_color_sync_legacy") })),
    ("rna_Brush_main_tex_update", Func::Update(|r, p, v| { call(r, p, v, "rna_Brush_update")?; Ok(()) })),
    ("rna_Brush_material_update", Func::Update(|r, _, _| { r.add_notifier(consts::NC_SPACE | consts::ND_SPACE_PROPERTIES, None); Ok(()) })),
    ("rna_Brush_secondary_tex_update", Func::Update(|r, p, v| { call(r, p, v, "rna_Brush_update")?; Ok(()) })),
    ("rna_Brush_size_update", Func::Update(|r, p, v| { call(r, p, v, "rna_Brush_update")?; Ok(()) })),
    ("rna_Brush_stroke_update", Func::Update(|r, p, v| { let of = scene(r); r.add_notifier(consts::NC_SCENE | consts::ND_TOOLSETTINGS, of); call(r, p, v, "rna_Brush_update")?; Ok(()) })),
    ("rna_Brush_update", Func::Update(|r, p, _| { r.add_notifier(consts::NC_BRUSH | consts::NA_EDITED, p.owner_id); Ok(()) })),
    ("rna_CacheFile_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SYNC_TO_EVAL)?; r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, None); Ok(()) })),
    ("rna_Camera_dof_update", Func::Update(|r, _, _| { let of = scene(r); r.add_notifier(consts::NC_SCENE | consts::ND_SEQUENCER, of); Ok(()) })),
    ("rna_ChannelDriver_update_expr", Func::Update(|r, p, v| { call(r, p, v, "rna_ChannelDriver_update_data")?; not_ported("rna_ChannelDriver_update_expr: BKE_driver_invalidate_expression") })),
    ("rna_Collection_instance_offset_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; Ok(()) })),
    ("rna_ConstraintTarget_dependency_update", Func::Update(|r, p, _| { constraint_tag_update(r, p)?; r.relations_tag_update(); Ok(()) })),
    ("rna_ConstraintTarget_update", Func::Update(|r, p, _| { constraint_tag_update(r, p)?; Ok(()) })),
    ("rna_Constraint_childof_inverse_matrix_update", Func::Update(|r, p, v| { call(r, p, v, "rna_Constraint_update")?; not_ported("rna_Constraint_childof_inverse_matrix_update: data flag CHILDOF_SET_INVERSE") })),
    ("rna_Constraint_dependency_update", Func::Update(|r, p, _| { constraint_tag_update(r, p)?; r.relations_tag_update(); Ok(()) })),
    ("rna_Constraint_update", Func::Update(|r, p, _| { constraint_tag_update(r, p)?; Ok(()) })),
    ("rna_CorrectiveSmoothModifier_update", Func::Update(|r, p, v| { call(r, p, v, "rna_Modifier_update")?; not_ported("rna_CorrectiveSmoothModifier_update: MEM_SAFE_DELETE") })),
    ("rna_DynamicPaintSurface_changeType", Func::Update(|r, p, v| { call(r, p, v, "rna_DynamicPaintSurface_reset")?; not_ported("rna_DynamicPaintSurface_changeType: dynamicPaintSurface_updateType") })),
    ("rna_DynamicPaintSurface_initialcolortype", Func::Update(|r, p, v| { call(r, p, v, "rna_DynamicPaint_redoModifier")?; not_ported("rna_DynamicPaintSurface_initialcolortype: surface init_layername 0 0 ") })),
    ("rna_DynamicPaintSurface_reset", Func::Update(|r, p, v| { call(r, p, v, "rna_DynamicPaint_redoModifier")?; not_ported("rna_DynamicPaintSurface_reset: dynamicPaint_resetSurface") })),
    ("rna_DynamicPaintSurface_reset_dependency", Func::Update(|r, p, v| { call(r, p, v, "rna_DynamicPaintSurface_reset")?; call(r, p, v, "rna_DynamicPaint_reset_dependency")?; Ok(()) })),
    ("rna_FCurve_update_eval", Func::Update(|r, p, _| { tag_animation(r, p)?; Ok(()) })),
    ("rna_Fluid_domain_data_reset", Func::Update(|r, p, v| { call(r, p, v, "rna_Fluid_datacache_reset")?; call(r, p, v, "rna_Fluid_update")?; not_ported("rna_Fluid_domain_data_reset: BKE_fluid_modifier_reset") })),
    ("rna_Fluid_domain_mesh_reset", Func::Update(|r, p, v| { call(r, p, v, "rna_Fluid_meshcache_reset")?; call(r, p, v, "rna_Fluid_update")?; not_ported("rna_Fluid_domain_mesh_reset: BKE_fluid_modifier_reset") })),
    ("rna_Fluid_domain_noise_reset", Func::Update(|r, p, v| { call(r, p, v, "rna_Fluid_noisecache_reset")?; call(r, p, v, "rna_Fluid_update")?; not_ported("rna_Fluid_domain_noise_reset: BKE_fluid_modifier_reset") })),
    ("rna_Fluid_domain_particles_reset", Func::Update(|r, p, v| { call(r, p, v, "rna_Fluid_particlescache_reset")?; call(r, p, v, "rna_Fluid_update")?; not_ported("rna_Fluid_domain_particles_reset: BKE_fluid_modifier_reset") })),
    ("rna_Fluid_effector_reset", Func::Update(|r, p, v| { call(r, p, v, "rna_Fluid_update")?; not_ported("rna_Fluid_effector_reset: settings flags FLUID_EFFECTOR_NEEDS_UPDA") })),
    ("rna_Fluid_flow_reset", Func::Update(|r, p, v| { call(r, p, v, "rna_Fluid_update")?; not_ported("rna_Fluid_flow_reset: settings flags FLUID_FLOW_NEEDS_UPDATE") })),
    ("rna_FrameNode_label_size_update", Func::Update(|r, p, v| { call(r, p, v, "rna_Node_update")?; Ok(()) })),
    ("rna_Image_Node_update_id", Func::Update(|r, p, v| { call(r, p, v, "rna_Node_update_relations")?; Ok(()) })),
    ("rna_Image_generated_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_EDITORS | consts::ID_RECALC_SOURCE)?; not_ported("rna_Image_generated_update: BKE_image_signal") })),
    ("rna_Image_gpu_texture_update", Func::Update(|r, p, _| { r.add_notifier(consts::NC_IMAGE | consts::ND_DISPLAY, p.owner_id); Ok(()) })),
    ("rna_Image_reload_update", Func::Update(|r, p, _| { r.add_notifier(consts::NC_IMAGE | consts::NA_EDITED, p.owner_id); tag(r, p, 0)?; tag(r, p, consts::ID_RECALC_EDITORS | consts::ID_RECALC_SOURCE)?; not_ported("rna_Image_reload_update: BKE_image_signal") })),
    ("rna_Itasc_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; not_ported("rna_Itasc_update: std::max") })),
    ("rna_Itasc_update_rebuild", Func::Update(|r, p, v| { call(r, p, v, "rna_Itasc_update")?; not_ported("rna_Itasc_update_rebuild: BKE_pose_tag_recalc") })),
    ("rna_Keyframe_update", Func::Update(|r, p, _| { tag_animation(r, p)?; Ok(()) })),
    ("rna_Mesh_update_data_edit_active_color", Func::Update(|r, p, v| { call(r, p, v, "rna_Mesh_update_data_legacy_deg_tag_all")?; Ok(()) })),
    ("rna_Mesh_update_data_edit_weight", Func::Update(|r, p, v| { call(r, p, v, "rna_Mesh_update_data_legacy_deg_tag_all")?; Ok(()) })),
    ("rna_Mesh_update_positions_tag", Func::Update(|r, p, v| { call(r, p, v, "rna_Mesh_update_data_legacy_deg_tag_all")?; Ok(()) })),
    ("rna_NlaStrip_dependency_update", Func::Update(|r, p, v| { r.relations_tag_update(); call(r, p, v, "rna_NlaStrip_update")?; Ok(()) })),
    ("rna_NlaStrip_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_TRANSFORM | consts::ID_RECALC_GEOMETRY | consts::ID_RECALC_ANIMATION)?; Ok(()) })),
    ("rna_NodeCryptomatte_update_add", Func::Update(|r, p, v| { call(r, p, v, "rna_Node_update")?; not_ported("rna_NodeCryptomatte_update_add: ntreeCompositCryptomatteSyncFromAdd") })),
    ("rna_NodeCryptomatte_update_remove", Func::Update(|r, p, v| { call(r, p, v, "rna_Node_update")?; not_ported("rna_NodeCryptomatte_update_remove: ntreeCompositCryptomatteSyncFromRemove") })),
    ("rna_NodeGroup_update", Func::Update(|r, p, _| { node_tree_changed(r, p)?; r.relations_tag_update(); Ok(()) })),
    ("rna_NodeSocketStandard_value_and_relation_update", Func::Update(|r, p, v| { call(r, p, v, "rna_NodeSocketStandard_value_update")?; r.relations_tag_update(); Ok(()) })),
    ("rna_NodeSocketStandard_value_update", Func::Update(|r, p, v| { call(r, p, v, "rna_NodeSocket_update")?; Ok(()) })),
    ("rna_NodeSocket_enabled_update", Func::Update(|r, p, _| { node_tree_changed(r, p)?; Ok(()) })),
    ("rna_NodeSocket_update", Func::Update(|r, p, _| { node_tree_changed(r, p)?; Ok(()) })),
    ("rna_NodeTreeInterfaceItem_subtype_update", Func::Update(|r, p, v| { call(r, p, v, "rna_NodeTreeInterfaceItem_update")?; not_ported("rna_NodeTreeInterfaceItem_subtype_update: update_socket_type") })),
    ("rna_NodeTree_update", Func::Update(|r, p, _| { r.add_notifier(consts::NC_NODE | consts::NA_EDITED, p.owner_id); r.add_notifier(consts::NC_SCENE | consts::ND_NODES, p.owner_id); node_tree_changed(r, p)?; Ok(()) })),
    ("rna_NodeTree_update_asset", Func::Update(|r, p, v| { call(r, p, v, "rna_NodeTree_update")?; r.add_notifier(consts::NC_NODE | consts::ND_NODE_ASSET_DATA, None); not_ported("rna_NodeTree_update_asset: bke::node_update_asset_metadata") })),
    ("rna_Node_tex_image_update", Func::Update(|r, p, _| { node_tree_changed(r, p)?; r.relations_tag_update(); r.add_notifier(consts::NC_IMAGE, None); Ok(()) })),
    ("rna_Node_update", Func::Update(|r, p, _| { node_tree_changed(r, p)?; Ok(()) })),
    ("rna_Node_update_relations", Func::Update(|r, p, v| { call(r, p, v, "rna_Node_update")?; r.relations_tag_update(); Ok(()) })),
    ("rna_NodesModifier_node_group_update", Func::Update(|r, p, v| { call(r, p, v, "rna_Modifier_dependency_update")?; not_ported("rna_NodesModifier_node_group_update: MOD_nodes_update_interface") })),
    ("rna_Nurb_update_cyclic_v", Func::Update(|r, p, _| { geometry(r, p, 0)?; not_ported("rna_Nurb_update_cyclic_v: BKE_nurb_knot_calc_v") })),
    ("rna_Object_internal_update_data", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, p.owner_id); Ok(()) })),
    ("rna_Object_internal_update_data_dependency", Func::Update(|r, p, _| { r.relations_tag_update(); tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, p.owner_id); Ok(()) })),
    ("rna_Object_matrix_world_update", Func::Update(|r, p, v| { call(r, p, v, "rna_Object_internal_update")?; not_ported("rna_Object_matrix_world_update: BKE_object_apply_mat4") })),
    ("rna_Object_vertex_groups_update", Func::Update(|r, p, _| { let of = object_data(r, p)?; r.add_notifier(consts::NC_GEOM | consts::ND_VERTEX_GROUP, of); tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, p.owner_id); Ok(()) })),
    ("rna_OceanModifier_init_update", Func::Update(|r, p, v| { call(r, p, v, "rna_Modifier_update")?; not_ported("rna_OceanModifier_init_update: BKE_ocean_free_modifier_cache") })),
    ("rna_Pose_IK_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_POSE, p.owner_id); Ok(()) })),
    ("rna_Pose_ik_solver_update", Func::Update(|r, p, _| { r.relations_tag_update(); tag(r, p, consts::ID_RECALC_GEOMETRY | consts::ID_RECALC_TRANSFORM)?; not_ported("rna_Pose_ik_solver_update: BKE_pose_tag_recalc") })),
    ("rna_ProjectVariable_update", Func::Update(|r, _, _| { r.add_notifier(consts::NC_WINDOW, None); not_ported("rna_ProjectVariable_update: project_mark_dirty") })),
    ("rna_RigidBodyOb_mesh_source_update", Func::Update(|r, p, v| { call(r, p, v, "rna_RigidBodyOb_reset")?; r.relations_tag_update(); r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, p.owner_id); Ok(()) })),
    ("rna_RigidBodyOb_shape_update", Func::Update(|r, p, v| { call(r, p, v, "rna_RigidBodyOb_reset")?; r.relations_tag_update(); r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, p.owner_id); Ok(()) })),
    ("rna_RigidBodyWorld_constraints_collection_update", Func::Update(|r, p, v| { call(r, p, v, "rna_RigidBodyWorld_reset")?; not_ported("rna_RigidBodyWorld_constraints_collection_update: BKE_rigidbody_constraints_collection_validate") })),
    ("rna_RigidBodyWorld_objects_collection_update", Func::Update(|r, p, v| { call(r, p, v, "rna_RigidBodyWorld_reset")?; not_ported("rna_RigidBodyWorld_objects_collection_update: BKE_rigidbody_objects_collection_validate") })),
    ("rna_SceneCompositorEffect_node_group_update", Func::Update(|r, p, _| { r.relations_tag_update(); tag(r, p, consts::ID_RECALC_COMPOSITOR)?; r.add_notifier(consts::NC_SCENE | consts::ND_COMPO_RESULT, p.owner_id); not_ported("rna_SceneCompositorEffect_node_group_update: bke::compositor::update_effect_node_group_interface") })),
    ("rna_SceneSequencer_update", Func::Update(|_, _, _| {  Ok(()) })),
    ("rna_Scene_camera_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SYNC_TO_EVAL)?; r.relations_tag_update(); Ok(()) })),
    ("rna_Scene_fps_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_AUDIO_FPS | consts::ID_RECALC_SEQUENCER_STRIPS)?; Ok(()) })),
    ("rna_Scene_frame_range_update", Func::Update(|r, p, _| { r.add_notifier(consts::NC_SCENE | consts::ND_SEQUENCER, p.owner_id); Ok(()) })),
    ("rna_Scene_use_freestyle_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SYNC_TO_EVAL)?; not_ported("rna_Scene_use_freestyle_update: BKE_ntree_update_tag_id_changed") })),
    ("rna_SequenceEditor_cache_settings_changed", Func::Update(|_, _, _| {  Ok(()) })),
    ("rna_ShaderNode_socket_update", Func::Update(|r, p, v| { call(r, p, v, "rna_Node_update")?; Ok(()) })),
    ("rna_Sound_caching_update", Func::Update(|r, p, v| { call(r, p, v, "rna_Sound_update")?; if let Some(scene) = scene(r) { r.id_tag_update(scene, consts::ID_RECALC_SEQUENCER_STRIPS); } Ok(()) })),
    ("rna_Sound_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_AUDIO)?; Ok(()) })),
    ("rna_SpaceConsole_rect_update", Func::Update(|r, _, _| { r.add_notifier(consts::NC_SPACE | consts::ND_SPACE_CONSOLE | consts::NA_EDITED, None); Ok(()) })),
    ("rna_SpaceNodeEditor_show_backdrop_update", Func::Update(|r, _, _| { if let Some(scene) = scene(r) { r.id_tag_update(scene, consts::ID_RECALC_COMPOSITOR); } r.add_notifier(consts::NC_NODE | consts::NA_EDITED, None); r.add_notifier(consts::NC_SCENE | consts::ND_NODES, None); Ok(()) })),
    ("rna_StripModifier_EQCurveMapping_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SEQUENCER_STRIPS | consts::ID_RECALC_AUDIO)?; r.relations_tag_update(); r.add_notifier(consts::NC_SCENE | consts::ND_SEQUENCER, None); Ok(()) })),
    ("rna_Strip_filepath_update", Func::Update(|r, p, v| { call(r, p, v, "rna_Strip_invalidate_raw_update")?; Ok(()) })),
    ("rna_Strip_mute_update", Func::Update(|r, p, v| { call(r, p, v, "rna_Strip_invalidate_raw_update")?; not_ported("rna_Strip_mute_update: ed::vse::sync_active_scene_and_time_with_scene_strip") })),
    ("rna_Strip_scene_sync_update", Func::Update(|r, p, v| { call(r, p, v, "rna_Strip_invalidate_raw_update")?; if let Some(scene) = scene(r) { r.id_tag_update(scene, consts::ID_RECALC_AUDIO | consts::ID_RECALC_SEQUENCER_STRIPS); } r.relations_tag_update(); not_ported("rna_Strip_scene_sync_update: ed::vse::sync_active_scene_and_time_with_scene_strip") })),
    ("rna_TextureSlotTexture_update", Func::Update(|r, p, v| { r.relations_tag_update(); call(r, p, v, "rna_TextureSlot_update")?; Ok(()) })),
    ("rna_TimelineMarker_camera_update", Func::Update(|r, p, _| { r.relations_tag_update(); r.add_notifier(consts::NC_SCENE | consts::ND_MARKERS, None); r.add_notifier(consts::NC_ANIMATION | consts::ND_MARKERS, None); r.add_notifier(consts::NC_SCENE | consts::NA_EDITED, p.owner_id); not_ported("rna_TimelineMarker_camera_update: BKE_scene_camera_switch_update") })),
    ("rna_UnifiedPaintSettings_color_update", Func::Update(|r, p, v| { call(r, p, v, "rna_UnifiedPaintSettings_update")?; not_ported("rna_UnifiedPaintSettings_color_update: BKE_brush_color_sync_legacy") })),
    ("rna_UnifiedPaintSettings_size_update", Func::Update(|r, p, v| { call(r, p, v, "rna_UnifiedPaintSettings_update")?; Ok(()) })),
    ("rna_UnifiedPaintSettings_update", Func::Update(|r, _, _| { r.add_notifier(consts::NC_BRUSH | consts::NA_EDITED, None); let of = scene(r); r.add_notifier(consts::NC_SCENE | consts::ND_TOOLSETTINGS, of); not_ported("rna_UnifiedPaintSettings_update: BKE_paint_brush") })),
    ("rna_VectorFont_reload_update", Func::Update(|r, p, _| { r.add_notifier(consts::NC_GEOM | consts::ND_DATA, None); tag(r, p, consts::ID_RECALC_TRANSFORM | consts::ID_RECALC_GEOMETRY)?; not_ported("rna_VectorFont_reload_update: BKE_vfont_data_free") })),
    ("rna_Volume_update_filepath", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SYNC_TO_EVAL)?; r.add_notifier(consts::NC_GEOM | consts::ND_DATA, p.owner_id); Ok(()) })),
    ("rna_Volume_update_is_sequence", Func::Update(|r, p, v| { call(r, p, v, "rna_Volume_update_filepath")?; r.relations_tag_update(); Ok(()) })),
    ("rna_cloth_pinning_changed", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_MODIFIER, p.owner_id); not_ported("rna_cloth_pinning_changed: cloth_free_modifier") })),
    ("rna_experimental_no_data_block_packing_update", Func::Update(|r, p, v| { call(r, p, v, "rna_userdef_update")?; call(r, p, v, "rna_userdef_asset_libraries_refresh")?; not_ported("rna_experimental_no_data_block_packing_update: AS_asset_library_import_method_ensure_valid") })),
    ("rna_tracking_flushUpdate", Func::Update(|r, p, _| { r.add_notifier(consts::NC_SCENE | consts::ND_NODES, None); r.add_notifier(consts::NC_SCENE, None); tag(r, p, 0)?; not_ported("rna_tracking_flushUpdate: BKE_ntree_update_tag_id_changed") })),
    ("rna_userdef_anim_update", Func::Update(|r, _, _| { r.add_notifier(consts::NC_SPACE | consts::ND_SPACE_GRAPH, None); r.add_notifier(consts::NC_SPACE | consts::ND_SPACE_DOPESHEET, None); Ok(()) })),
    ("rna_userdef_asset_libraries_use_online_essentials_update", Func::Update(|r, p, v| { call(r, p, v, "rna_userdef_update")?; not_ported("rna_userdef_asset_libraries_use_online_essentials_update: asset_system::essentials_library_reference") })),
    ("rna_userdef_asset_library_remote_url_update", Func::Update(|r, p, v| { call(r, p, v, "rna_userdef_asset_libraries_refresh")?; not_ported("rna_userdef_asset_library_remote_url_update: blender::ed::asset::user_library_to_library_ref") })),
    ("rna_userdef_extension_sync_update", Func::Update(|r, _, _| { r.add_notifier(consts::NC_WINDOW, None); not_ported("rna_userdef_extension_sync_update: BKE_callback_exec") })),
    ("rna_userdef_gizmo_update", Func::Update(|r, p, v| { call(r, p, v, "rna_userdef_update")?; not_ported("rna_userdef_gizmo_update: WM_reinit_gizmomap_all") })),
    ("rna_userdef_gl_texture_limit_update", Func::Update(|r, p, v| { call(r, p, v, "rna_userdef_update")?; not_ported("rna_userdef_gl_texture_limit_update: BKE_image_free_all_gpu_texture_caches") })),
    ("rna_userdef_gpu_and_text_update", Func::Update(|r, p, v| { call(r, p, v, "rna_userdef_gpu_update")?; r.add_notifier(consts::NC_UI | consts::ND_UI_FONT, None); Ok(()) })),
    ("rna_userdef_gpu_update", Func::Update(|r, _, _| { r.add_notifier(consts::NC_WINDOW, None); r.add_notifier(consts::NC_SCREEN | consts::NA_EDITED, None); Ok(()) })),
    ("rna_userdef_screen_update", Func::Update(|r, _, _| { r.add_notifier(consts::NC_WINDOW, None); r.add_notifier(consts::NC_SCREEN | consts::NA_EDITED, None); Ok(()) })),
    ("rna_userdef_text_update", Func::Update(|r, _, _| { r.add_notifier(consts::NC_WINDOW, None); r.add_notifier(consts::NC_UI | consts::ND_UI_FONT, None); not_ported("rna_userdef_text_update: ui::reinit_font") })),
    ("rna_userdef_theme_text_style_update", Func::Update(|r, p, v| { call(r, p, v, "rna_userdef_update")?; not_ported("rna_userdef_theme_text_style_update: ui::style_get") })),
    ("rna_userdef_theme_update", Func::Update(|r, p, v| { call(r, p, v, "rna_userdef_update")?; not_ported("rna_userdef_theme_update: WM_reinit_gizmomap_all") })),
    ("rna_userdef_theme_update_icons", Func::Update(|r, p, v| { call(r, p, v, "rna_userdef_theme_update")?; Ok(()) })),
    ("rna_userdef_translation_update", Func::Update(|r, _, _| { r.add_notifier(consts::NC_WINDOW, None); not_ported("rna_userdef_translation_update: BKE_callback_exec_null") })),
    ("rna_userdef_update", Func::Update(|r, _, _| { r.add_notifier(consts::NC_WINDOW, None); Ok(()) })),
    ("rna_userdef_window_csd_params_update", Func::Update(|r, p, v| { call(r, p, v, "rna_userdef_update")?; not_ported("rna_userdef_window_csd_params_update: WM_window_csd_params_update") })),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
