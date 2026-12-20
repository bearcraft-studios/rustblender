// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_particle.cc, rna_object_force.cc, rna_fluid.cc,
// rna_cloth.cc, rna_rigidbody.cc, rna_modifier.cc, rna_sculpt_paint.cc, rna_curve.cc, rna_lattice.cc
// and rna_meta.cc, and what they use of source/blender/blenkernel/intern/particle.cc, pointcache.cc,
// customdata.cc and data_transfer.cc (v5.3.1).

//! Physics and particles with their caches, modifiers that point elsewhere, and curves.

use super::items as tables;
use super::{chars, nth, of_name, pointed, pointed_id, rna_screen::links};
use crate::consts::*;
use crate::define::rna_modifier;
use dna::{
    ClothSimSettings, ColorManagedViewSettings, Curve, DataTransferModifierData, FluidDomainSettings,
    FluidFlowSettings, Lattice, MetaBall, Object, PartDeflect, ParticleEditSettings, ParticleInstanceModifierData,
    ParticleSettings, ParticleSystem, PointCache, RigidBodyWorld, SoftBody,
};
use rna::{
    CollectionPropertyIterator, Data, DataPtr, EnumPropertyItem, Func, PROP_EDITABLE, PointerRna, PropId, Registry,
    Res, Rna, RnaError, item,
};
use std::borrow::Cow;
use std::mem::{offset_of, size_of};

type Items = Cow<'static, [EnumPropertyItem]>;

fn owner(p: &PointerRna) -> Res<DataPtr> {
    p.owner_id.ok_or(RnaError::NoData)
}

/// `psys_get_current`: the active particle system and its number.
pub(super) fn active_particles(r: &Rna, object: DataPtr) -> Res<Option<(usize, DataPtr)>> {
    let systems = links(r, object.offset(offset_of!(Object, particlesystem)))?;
    for (i, at) in systems.into_iter().enumerate() {
        if r.main()?.dna::<ParticleSystem>(at)?.flag & PSYS_CURRENT != 0 {
            return Ok(Some((i, at)));
        }
    }
    Ok(None)
}

/// `psys_vg_name_get__internal` and its setter, for one use of a vertex group.
macro_rules! group_name {
    ($get:literal, $set:literal, $index:literal) => {
        [
            (
                $get,
                Func::StringGet(|r, p| {
                    let group = r.dna::<ParticleSystem>(p)?.vgroup.get($index).copied().unwrap_or(0);
                    super::vertex_groups::name_of(r, p, i32::from(group))
                }),
            ),
            (
                $set,
                Func::StringSet(|r, p, name| {
                    let group = super::vertex_groups::index_of(r, p, name)?.max(0);
                    if let Some(g) = r.dna_mut::<ParticleSystem>(p)?.vgroup.get_mut($index) {
                        *g = group as i16;
                    }
                    Ok(())
                }),
            ),
        ]
    };
}

static VERTEX_GROUPS: &[[(&str, Func); 2]] = &[
    group_name!("rna_ParticleVGroup_name_get_0", "rna_ParticleVGroup_name_set_0", 0),
    group_name!("rna_ParticleVGroup_name_get_1", "rna_ParticleVGroup_name_set_1", 1),
    group_name!("rna_ParticleVGroup_name_get_2", "rna_ParticleVGroup_name_set_2", 2),
    group_name!("rna_ParticleVGroup_name_get_3", "rna_ParticleVGroup_name_set_3", 3),
    group_name!("rna_ParticleVGroup_name_get_4", "rna_ParticleVGroup_name_set_4", 4),
    group_name!("rna_ParticleVGroup_name_get_5", "rna_ParticleVGroup_name_set_5", 5),
    group_name!("rna_ParticleVGroup_name_get_6", "rna_ParticleVGroup_name_set_6", 6),
    group_name!("rna_ParticleVGroup_name_get_7", "rna_ParticleVGroup_name_set_7", 7),
    group_name!("rna_ParticleVGroup_name_get_8", "rna_ParticleVGroup_name_set_8", 8),
    group_name!("rna_ParticleVGroup_name_get_9", "rna_ParticleVGroup_name_set_9", 9),
    group_name!("rna_ParticleVGroup_name_get_10", "rna_ParticleVGroup_name_set_10", 10),
    group_name!("rna_ParticleVGroup_name_get_11", "rna_ParticleVGroup_name_set_11", 11),
    group_name!("rna_ParticleVGroup_name_get_12", "rna_ParticleVGroup_name_set_12", 12),
];

/// `rna_Particle_Material_itemf`: the slots of the object the particles are on, the context's
/// first.
fn material_items(r: &Rna, p: &PointerRna, _: PropId) -> Res<Items> {
    let main = r.main()?;
    let settings = owner(p)?;
    let has = |ob: DataPtr| -> Res<bool> {
        for system in links(r, ob.offset(offset_of!(Object, particlesystem)))? {
            if main.follow(system.offset(offset_of!(ParticleSystem, part)))? == Some(settings) {
                return Ok(true);
            }
        }
        Ok(false)
    };
    let mut found = None;
    for ob in r.context.and_then(|c| c.object).into_iter().chain(main.ids(*b"OB")) {
        if has(ob)? {
            found = Some(ob);
            break;
        }
    }
    let slot = |value: i32, name: String| EnumPropertyItem {
        value,
        identifier: Cow::Owned(name.clone()),
        icon: ICON_MATERIAL_DATA,
        name: Some(Cow::Owned(name)),
        description: Some(Cow::Borrowed("")),
    };
    let nameless = || "Default Material".to_owned();
    let n = found.map(|ob| main.dna::<Object>(ob).map(|o| o.totcol)).transpose()?.unwrap_or(0);
    let mut out = Vec::new();
    for i in 0..n.max(0) {
        let Some(ob) = found else { break };
        let name = match super::rna_object::object_material(r, ob, i as usize)? {
            Some(m) => dna::str_of(main.dna::<dna::ID>(m)?.name.get(2..).unwrap_or_default()).into_owned(),
            None => nameless(),
        };
        out.push(slot(i + 1, name));
    }
    if out.is_empty() {
        out.push(slot(1, nameless()));
    }
    Ok(Cow::Owned(out))
}

/// `rna_Effector_shape_itemf`.
fn effector_shapes(r: &Rna, p: &PointerRna, _: PropId) -> Res<Items> {
    let main = r.main()?;
    let id = owner(p)?;
    if main.dna::<dna::ID>(id)?.name.starts_with(b"PA") {
        return Ok(Cow::Borrowed(tables::empty_shape_items));
    }
    let vortex = i32::from(r.dna::<PartDeflect>(p)?.forcefield) == PFIELD_VORTEX;
    Ok(Cow::Borrowed(match (i32::from(main.dna::<Object>(id)?.r#type), vortex) {
        (OB_CURVES_LEGACY, true) => tables::curve_vortex_shape_items,
        (OB_CURVES_LEGACY, false) => tables::curve_shape_items,
        (OB_MESH | OB_SURF | OB_FONT, true) => tables::vortex_shape_items,
        (OB_MESH | OB_SURF | OB_FONT, false) => tables::effector_shape_items,
        (_, true) => tables::empty_vortex_shape_items,
        (_, false) => tables::empty_shape_items,
    }))
}

/// `rna_Fluid_cachetype_volume_itemf`.
fn fluid_formats(r: &Rna, p: &PointerRna, _: PropId) -> Res<Items> {
    let s: &FluidDomainSettings = r.dna(p)?;
    let mut out = vec![
        item(FLUID_DOMAIN_FILE_UNI, "UNI", 0, "Uni Cache", "Uni file format (.uni)"),
        item(FLUID_DOMAIN_FILE_OPENVDB, "OPENVDB", 0, "OpenVDB", "OpenVDB file format (.vdb)"),
    ];
    if [s.cache_data_format, s.cache_noise_format].iter().any(|f| i32::from(*f) == FLUID_DOMAIN_FILE_RAW) {
        out.push(item(FLUID_DOMAIN_FILE_RAW, "RAW", 0, "Raw Cache", "Raw file format (.raw)"));
    }
    Ok(Cow::Owned(out))
}

/// `rna_Fluid_cobafield_itemf`.
fn fluid_fields(r: &Rna, p: &PointerRna, _: PropId) -> Res<Items> {
    static ALL: &[EnumPropertyItem] = &[
        item(FLUID_DOMAIN_FIELD_FLAGS, "FLAGS", 0, "Flags", "Flag grid of the fluid domain"),
        item(FLUID_DOMAIN_FIELD_PRESSURE, "PRESSURE", 0, "Pressure", "Pressure field of the fluid domain"),
        item(FLUID_DOMAIN_FIELD_VELOCITY_X, "VELOCITY_X", 0, "X Velocity", "X component of the velocity field"),
        item(FLUID_DOMAIN_FIELD_VELOCITY_Y, "VELOCITY_Y", 0, "Y Velocity", "Y component of the velocity field"),
        item(FLUID_DOMAIN_FIELD_VELOCITY_Z, "VELOCITY_Z", 0, "Z Velocity", "Z component of the velocity field"),
        item(FLUID_DOMAIN_FIELD_FORCE_X, "FORCE_X", 0, "X Force", "X component of the force field"),
        item(FLUID_DOMAIN_FIELD_FORCE_Y, "FORCE_Y", 0, "Y Force", "Y component of the force field"),
        item(FLUID_DOMAIN_FIELD_FORCE_Z, "FORCE_Z", 0, "Z Force", "Z component of the force field"),
    ];
    static GAS: &[EnumPropertyItem] = &[
        item(FLUID_DOMAIN_FIELD_COLOR_R, "COLOR_R", 0, "Red", "Red component of the color field"),
        item(FLUID_DOMAIN_FIELD_COLOR_G, "COLOR_G", 0, "Green", "Green component of the color field"),
        item(FLUID_DOMAIN_FIELD_COLOR_B, "COLOR_B", 0, "Blue", "Blue component of the color field"),
        item(FLUID_DOMAIN_FIELD_DENSITY, "DENSITY", 0, "Density", "Quantity of soot in the fluid"),
        item(FLUID_DOMAIN_FIELD_FLAME, "FLAME", 0, "Flame", "Flame field"),
        item(FLUID_DOMAIN_FIELD_FUEL, "FUEL", 0, "Fuel", "Fuel field"),
        item(FLUID_DOMAIN_FIELD_HEAT, "HEAT", 0, "Heat", "Temperature of the fluid"),
    ];
    static LIQUID: &[EnumPropertyItem] = &[
        item(FLUID_DOMAIN_FIELD_PHI, "PHI", 0, "Fluid Level Set", "Level set representation of the fluid"),
        item(FLUID_DOMAIN_FIELD_PHI_IN, "PHI_IN", 0, "Inflow Level Set", "Level set representation of the inflow"),
        item(FLUID_DOMAIN_FIELD_PHI_OUT, "PHI_OUT", 0, "Outflow Level Set", "Level set representation of the outflow"),
        item(
            FLUID_DOMAIN_FIELD_PHI_OBSTACLE,
            "PHI_OBSTACLE",
            0,
            "Obstacle Level Set",
            "Level set representation of the obstacles",
        ),
    ];
    let more = match i32::from(r.dna::<FluidDomainSettings>(p)?.r#type) {
        FLUID_DOMAIN_TYPE_GAS => GAS,
        FLUID_DOMAIN_TYPE_LIQUID => LIQUID,
        _ => &[],
    };
    Ok(Cow::Owned(ALL.iter().chain(more).cloned().collect()))
}

/// `rna_Fluid_data_depth_itemf`.
fn fluid_depths(r: &Rna, p: &PointerRna, _: PropId) -> Res<Items> {
    static DEPTHS: &[EnumPropertyItem] = &[
        item(VDB_PRECISION_FULL_FLOAT, "32", 0, "Full", "Use 32-bit floating-point numbers for all data"),
        item(VDB_PRECISION_HALF_FLOAT, "16", 0, "Half", "Use 16-bit floating-point numbers for all data"),
        item(
            VDB_PRECISION_MINI_FLOAT,
            "8",
            0,
            "Mini",
            "Use 8-bit floating-point numbers where possible, otherwise use 16-bit",
        ),
    ];
    let liquid = i32::from(r.dna::<FluidDomainSettings>(p)?.r#type) == FLUID_DOMAIN_TYPE_LIQUID;
    Ok(Cow::Borrowed(DEPTHS.get(..if liquid { 3 } else { 2 }).unwrap_or(DEPTHS)))
}

/// `rna_Fluid_flowsource_itemf`.
fn flow_sources(r: &Rna, p: &PointerRna, _: PropId) -> Res<Items> {
    static SOURCES: &[EnumPropertyItem] = &[
        item(FLUID_FLOW_SOURCE_MESH, "MESH", ICON_META_CUBE, "Mesh", "Emit fluid from mesh surface or volume"),
        item(FLUID_FLOW_SOURCE_PARTICLES, "PARTICLES", ICON_PARTICLES, "Particle System", "Emit smoke from particles"),
    ];
    let liquid = i32::from(r.dna::<FluidFlowSettings>(p)?.r#type) == FLUID_FLOW_TYPE_LIQUID;
    Ok(Cow::Borrowed(SOURCES.get(..if liquid { 1 } else { 2 }).unwrap_or(SOURCES)))
}

/// The items with these values, in the order of the values.
fn picked(items: &[EnumPropertyItem], values: &[i32]) -> Vec<EnumPropertyItem> {
    values.iter().filter_map(|v| items.iter().find(|i| i.value == *v)).cloned().collect()
}

const SEPARATOR: EnumPropertyItem = rna::item_opt(0, "", 0, None, None);

/// `rna_DataTransferModifier_mix_mode_itemf`, with `BKE_object_data_transfer_get_dttypes_capacity`.
fn mix_modes(r: &Rna, p: &PointerRna, _: PropId) -> Res<Items> {
    let all = rna_modifier::rna_enum_dt_mix_mode_items;
    if r.context.is_none() {
        return Ok(Cow::Borrowed(all));
    }
    const COLORS: i32 = DT_TYPE_MPROPCOL_VERT | DT_TYPE_MLOOPCOL_VERT | DT_TYPE_MPROPCOL_LOOP | DT_TYPE_MLOOPCOL_LOOP;
    const ADVANCED: i32 = DT_TYPE_MDEFORMVERT | COLORS | DT_TYPE_LNOR;
    const THRESHOLD: i32 = DT_TYPE_MDEFORMVERT
        | COLORS
        | DT_TYPE_SKIN
        | DT_TYPE_SHARP_EDGE
        | DT_TYPE_SEAM
        | DT_TYPE_FREESTYLE_EDGE
        | DT_TYPE_SHARP_FACE
        | DT_TYPE_FREESTYLE_FACE;
    let types = r.dna::<DataTransferModifierData>(p)?.data_types;
    let mut out = picked(all, &[CDT_MIX_TRANSFER]);
    if types & THRESHOLD != 0 {
        out.extend(picked(all, &[CDT_MIX_REPLACE_ABOVE_THRESHOLD, CDT_MIX_REPLACE_BELOW_THRESHOLD]));
    }
    if types & ADVANCED != 0 {
        out.push(SEPARATOR);
        out.extend(picked(all, &[CDT_MIX_MIX, CDT_MIX_ADD, CDT_MIX_SUB, CDT_MIX_MUL]));
    }
    Ok(Cow::Owned(out))
}

fn group_items(r: &Rna, object: DataPtr) -> Res<Vec<EnumPropertyItem>> {
    let named = |(i, name): (usize, Vec<u8>)| {
        let name = String::from_utf8_lossy(&name).into_owned();
        EnumPropertyItem {
            value: i as i32,
            identifier: Cow::Owned(name.clone()),
            icon: 0,
            name: Some(Cow::Owned(name)),
            description: None,
        }
    };
    Ok(super::vertex_groups::names(r, object)?.into_iter().enumerate().map(named).collect())
}

/// `rna_DataTransferModifier_layers_select_src_itemf`: from which layers, with the vertex groups
/// of the source. UV maps and colours are those of its evaluated mesh.
fn source_layers(r: &Rna, p: &PointerRna, prop: PropId) -> Res<Items> {
    let all = rna_modifier::rna_enum_dt_layers_select_src_items;
    if r.context.is_none() {
        return Ok(Cow::Borrowed(all));
    }
    let mut out = picked(all, &[DT_LAYERS_ALL_SRC]);
    let source = r.main()?.follow(p.dna()?.offset(offset_of!(DataTransferModifierData, ob_source)))?;
    if let Some(source) = source {
        if r.brna.prop(prop).identifier != "layers_vgroup_select_src" {
            return Err(RnaError::NotPorted("BKE_object_get_evaluated_mesh".into()));
        }
        out.push(SEPARATOR);
        out.extend(group_items(r, source)?);
    }
    Ok(Cow::Owned(out))
}

/// `rna_DataTransferModifier_layers_select_dst_itemf`: to which layers, with those of the active
/// object once one source layer is chosen.
fn target_layers(r: &Rna, p: &PointerRna, prop: PropId) -> Res<Items> {
    let all = rna_modifier::rna_enum_dt_layers_select_dst_items;
    let Some(context) = r.context else { return Ok(Cow::Borrowed(all)) };
    let mut out = picked(all, &[DT_LAYERS_NAME_DST, DT_LAYERS_INDEX_DST]);
    let chosen = &r.dna::<DataTransferModifierData>(p)?.layers_select_src;
    let index = match &*r.brna.prop(prop).identifier {
        "layers_vgroup_select_dst" => DT_MULTILAYER_INDEX_MDEFORMVERT,
        "layers_uv_select_dst" => DT_MULTILAYER_INDEX_UV,
        "layers_vcol_vert_select_dst" => DT_MULTILAYER_INDEX_VCOL_VERT,
        _ => DT_MULTILAYER_INDEX_VCOL_LOOP,
    };
    if let (true, Some(ob)) = (chosen.get(index as usize).is_some_and(|c| *c >= 0), context.object) {
        if index != DT_MULTILAYER_INDEX_MDEFORMVERT {
            return Err(RnaError::NotPorted("the layers of the active object".into()));
        }
        out.push(SEPARATOR);
        out.extend(group_items(r, ob)?);
    }
    Ok(Cow::Owned(out))
}

/// The caches this one is among, from the first.
fn cache_list(r: &Rna, p: &PointerRna) -> Res<Vec<DataPtr>> {
    let main = r.main()?;
    let mut at = p.dna()?;
    while let Some(before) = main.follow(at.offset(offset_of!(PointCache, prev)))? {
        at = before;
    }
    let mut out = vec![at];
    while let Some(next) = main.follow(at)? {
        out.push(next);
        at = next;
    }
    Ok(out)
}

/// `rna_Cache_list_begin`.
fn caches(r: &Rna, iter: &mut CollectionPropertyIterator, p: &PointerRna) -> Res<()> {
    iter.internal = rna::IterState::ListBase { link: cache_list(r, p)?.first().copied(), flag: 0, skip: None };
    iter.valid = true;
    Ok(())
}

/// `shared->pointcache` of soft bodies and rigid body worlds.
fn shared_cache(r: &Rna, p: &PointerRna, shared: DataPtr, member: usize) -> Res<PointerRna> {
    match r.main()?.follow(shared)? {
        Some(shared) => pointed(r, p, shared.offset(member), "PointCache"),
        None => Ok(PointerRna::default()),
    }
}

/// Where the corners' displacements of a mesh are kept in a file of their own, and whether they
/// are in use there (`CustomData_external_test`).
fn external(r: &Rna, p: &PointerRna) -> Res<Option<(DataPtr, bool)>> {
    let main = r.main()?;
    let Some(mesh) = main.follow(owner(p)?.offset(offset_of!(Object, data)))? else { return Ok(None) };
    let corners = mesh.offset(offset_of!(dna::Mesh, corner_data));
    let Some(file) = main.follow(corners.offset(offset_of!(dna::CustomData, external)))? else { return Ok(None) };
    let n = main.dna::<dna::CustomData>(corners)?.totlayer.max(0) as usize;
    let Some(first) = main.follow(corners.offset(offset_of!(dna::CustomData, layers)))? else {
        return Ok(Some((file, false)));
    };
    for i in 0..n {
        let layer: &dna::CustomDataLayer = main.dna(first.offset(i * size_of::<dna::CustomDataLayer>()))?;
        if layer.r#type == CD_MDISPS {
            return Ok(Some((file, layer.flag & CD_FLAG_EXTERNAL != 0)));
        }
    }
    Ok(Some((file, false)))
}

fn editable(yes: bool) -> (u32, Option<&'static str>) {
    (if yes { PROP_EDITABLE } else { 0 }, None)
}

static FUNCS: &[(&str, Func)] = &[
    (
        // No one edits particles in data alone (`edit` is made for it).
        "rna_ParticleSystem_edited_get",
        Func::BoolGet(|r, p| {
            let part = r.main()?.follow(p.dna()?.offset(offset_of!(ParticleSystem, part)))?;
            let hair = part.map(|at| r.main()?.dna::<ParticleSettings>(at).map(|s| i32::from(s.r#type) == PART_HAIR));
            Ok(hair.transpose()? == Some(true) && r.dna::<ParticleSystem>(p)?.flag & PSYS_EDITED != 0)
        }),
    ),
    ("rna_Particle_Material_itemf", Func::EnumItems(material_items)),
    ("rna_Effector_shape_itemf", Func::EnumItems(effector_shapes)),
    ("rna_Fluid_cachetype_volume_itemf", Func::EnumItems(fluid_formats)),
    ("rna_Fluid_cobafield_itemf", Func::EnumItems(fluid_fields)),
    ("rna_Fluid_data_depth_itemf", Func::EnumItems(fluid_depths)),
    ("rna_Fluid_flowsource_itemf", Func::EnumItems(flow_sources)),
    ("rna_DataTransferModifier_mix_mode_itemf", Func::EnumItems(mix_modes)),
    ("rna_DataTransferModifier_layers_select_src_itemf", Func::EnumItems(source_layers)),
    ("rna_DataTransferModifier_layers_select_dst_itemf", Func::EnumItems(target_layers)),
    ("rna_Cache_list_begin", Func::CollectionBegin(caches)),
    (
        "rna_Cache_active_point_cache_index_get",
        Func::IntGet(|r, p| {
            let at = p.dna()?;
            Ok(cache_list(r, p)?.iter().position(|c| *c == at).unwrap_or(0) as i32)
        }),
    ),
    (
        "rna_Cache_active_point_cache_index_range",
        Func::IntRange(|r, p, v| {
            (v.min, v.max) = (0, cache_list(r, p)?.len() as i32 - 1);
            Ok(())
        }),
    ),
    (
        "rna_SoftBodyModifier_point_cache_get",
        Func::PointerGet(|r, p| {
            let Some(soft) = r.main()?.follow(owner(p)?.offset(offset_of!(Object, soft)))? else {
                return Ok(PointerRna::default());
            };
            let member = offset_of!(dna::SoftBody_Shared, pointcache);
            shared_cache(r, p, soft.offset(offset_of!(SoftBody, shared)), member)
        }),
    ),
    (
        "rna_RigidBodyWorld_PointCache_get",
        Func::PointerGet(|r, p| {
            let member = offset_of!(dna::RigidBodyWorld_Shared, pointcache);
            shared_cache(r, p, p.dna()?.offset(offset_of!(RigidBodyWorld, shared)), member)
        }),
    ),
    (
        "rna_ClothSettings_internal_editable",
        Func::Editable(|r, p| {
            let linear = i32::from(r.dna::<ClothSimSettings>(p)?.bending_model) == CLOTH_BENDING_LINEAR;
            Ok(if linear { (0, Some("Only available with angular bending springs.")) } else { editable(true) })
        }),
    ),
    (
        "rna_ClothSettings_rest_shape_key_get",
        Func::PointerGet(|r, p| {
            let index = i32::from(r.dna::<ClothSimSettings>(p)?.shapekey_rest);
            let data = r.main()?.follow(owner(p)?.offset(offset_of!(Object, data)))?;
            data.map_or(Ok(PointerRna::default()), |d| super::rna_armature::shape_key(r, d, index))
        }),
    ),
    (
        "rna_ParticleInstanceModifier_particle_system_get",
        Func::PointerGet(|r, p| {
            let number = i32::from(r.dna::<ParticleInstanceModifierData>(p)?.psys) - 1;
            let ob = r.main()?.follow(p.dna()?.offset(offset_of!(ParticleInstanceModifierData, ob)))?;
            let Some(ob) = ob else { return Ok(PointerRna::default()) };
            let from = r.id_pointer_create(ob)?;
            nth(r, &from, ob.offset(offset_of!(Object, particlesystem)), number, "ParticleSystem")
        }),
    ),
    (
        "rna_MeshDeformModifier_is_bound_get",
        Func::BoolGet(|r, p| Ok(!r.dna::<dna::MeshDeformModifierData>(p)?.bindcagecos.is_null())),
    ),
    (
        "rna_SurfaceDeformModifier_is_bound_get",
        Func::BoolGet(|r, p| Ok(!r.dna::<dna::SurfaceDeformModifierData>(p)?.verts.is_null())),
    ),
    ("rna_MultiresModifier_external_get", Func::BoolGet(|r, p| Ok(external(r, p)?.is_some_and(|e| e.1)))),
    (
        "rna_MultiresModifier_filepath_get",
        Func::StringGet(|r, p| match external(r, p)? {
            Some((at, _)) => Ok(chars(&r.main()?.dna::<dna::CustomDataExternal>(at)?.filepath)),
            None => Ok(Vec::new()),
        }),
    ),
    ("rna_Paint_brush_get", Func::PointerGet(|r, p| pointed_id(r, p.dna()?.offset(offset_of!(dna::Paint, brush))))),
    (
        "rna_ParticleEdit_brush_get",
        Func::PointerGet(|r, p| {
            let tool = r.dna::<ParticleEditSettings>(p)?.brushtype.max(0) as usize;
            let brushes = p.dna()?.offset(offset_of!(ParticleEditSettings, brush));
            let brush = brushes.offset(tool * size_of::<dna::ParticleBrushData>());
            r.pointer_create_with_parent(p, of_name(r, "ParticleBrush")?, Data::Dna(brush))
        }),
    ),
    ("rna_ParticleEdit_editable_get", Func::BoolGet(|_, _| Ok(false))),
    ("rna_ParticleEdit_hair_get", Func::BoolGet(|_, _| Ok(false))),
    (
        "rna_ParticleEdit_tool_itemf",
        Func::EnumItems(|r, _, _| {
            let active = r.context.and_then(|c| c.object).map(|o| active_particles(r, o)).transpose()?.flatten();
            Ok(Cow::Borrowed(match active {
                None => tables::particle_edit_cache_brush_items,
                Some((_, s)) if r.main()?.dna::<ParticleSystem>(s)?.flag & PSYS_GLOBAL_HAIR != 0 => {
                    tables::rna_enum_particle_edit_disconnected_hair_brush_items
                }
                Some(_) => tables::rna_enum_particle_edit_hair_brush_items,
            }))
        }),
    ),
    (
        // `BKE_curve_nurbs_get`: no edit mode in data alone.
        "rna_Curve_splines_begin",
        Func::CollectionBegin(|r, iter, p| {
            r.iterator_listbase_begin(iter, Some(owner(p)?.offset(offset_of!(Curve, nurb))), None)
        }),
    ),
    (
        "rna_Curve_active_spline_get",
        Func::PointerGet(|r, p| {
            nth(r, p, p.dna()?.offset(offset_of!(Curve, nurb)), r.dna::<Curve>(p)?.actnu, "Spline")
        }),
    ),
    (
        "rna_Curve_texspace_editable",
        Func::Editable(|r, p| Ok(editable(r.dna::<Curve>(p)?.texspace_flag as i32 & CU_TEXSPACE_FLAG_AUTO == 0))),
    ),
    (
        "rna_Meta_texspace_editable",
        Func::Editable(|r, p| Ok(editable(r.dna::<MetaBall>(p)?.texspace_flag as i32 & MB_TEXSPACE_FLAG_AUTO == 0))),
    ),
    ("rna_Lattice_size_editable", Func::Editable(|r, p| Ok(editable(r.dna::<Lattice>(p)?.key.is_null())))),
    (
        "rna_ViewSettings_only_view_look_editable",
        Func::Editable(|r, p| {
            let only = r.dna::<ColorManagedViewSettings>(p)?.flag & COLORMANAGE_VIEW_ONLY_VIEW_LOOK != 0;
            let why = "Only view transform and look can be edited for these settings";
            Ok(if only { (0, Some(why)) } else { editable(true) })
        }),
    ),
];

pub fn register(r: &mut Registry) {
    for pair in VERTEX_GROUPS {
        r.add(pair);
    }
    r.add(FUNCS);
}
