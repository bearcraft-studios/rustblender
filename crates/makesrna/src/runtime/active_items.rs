// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the `*_index_get` and `*_index_set` callbacks of source/blender/makesrna/intern/rna_annotations.cc,
// rna_armature.cc, rna_boid.cc, rna_image.cc, rna_node_tree_interface.cc, rna_object.cc,
// rna_object_force.cc, rna_particle.cc, rna_scene.cc, rna_text.cc and rna_tracking.cc, and what they use
// of source/blender/animrig/intern/bone_collections.cc, blenkernel/intern/annotations.cc, freestyle.cc,
// layer.cc, node_tree_interface.cc, particle.cc and pointcache.cc and blenlib/intern/string_utf8.cc
// (v5.3.1).

//! Which item of a list is the active one, set by its number, and the names of what such lists show.

use super::anim_paths::{Rename, animdata_fix_paths, pointers};
use super::rna_modifier::{set_name, set_name_with};
use super::{chars, rna_layer, rna_screen::links};
use crate::consts::*;
use dna::*;
use rna::{Data, DataPtr, Func, PointerRna, Registry, Res, Rna, RnaError};
use std::mem::offset_of;

const BOIDRULE_CURRENT: i32 = 1 << 0;
const BOIDSTATE_CURRENT: i32 = 1;
const GP_DATA_AUTOLOCK_LAYERS: i32 = 1 << 20;
const GP_LAYER_ACTIVE: i16 = 1 << 2;
const GP_LAYER_LOCKED: i16 = 1 << 1;
const NODE_INTERFACE_PANEL_SELECT: i32 = 1 << 4;
const NODE_INTERFACE_SOCKET_SELECT: i32 = 1 << 11;
/// `NodeTreeInterfaceItemType::Panel`.
const INTERFACE_PANEL: u8 = 0;
const PART_DUPLIW_CURRENT: i16 = 1;
const PTARGET_CURRENT: i16 = 1;
/// `COLOR_SETS_MAX_THEMED_INDEX`.
const MAX_THEMED_INDEX: i32 = 20;

fn owner(p: &PointerRna) -> Res<DataPtr> {
    p.owner_id.ok_or(RnaError::NoData)
}

/// Item number `index` of a list (`BLI_findlink`).
fn find_link(r: &Rna, list: DataPtr, index: i32) -> Res<Option<DataPtr>> {
    let items = links(r, list)?;
    Ok(usize::try_from(index).ok().and_then(|i| items.get(i).copied()))
}

fn addr(at: Option<DataPtr>) -> Ptr {
    at.map_or(Ptr::NULL, |a| a.addr)
}

/// Gives item number `$value` of a list a flag, and takes it from all others.
macro_rules! set_current {
    ($r:expr, $list:expr, $value:expr, $type:ty, $member:ident, $flag:expr) => {{
        for (i, at) in (0..).zip(links($r, $list)?) {
            let item: &mut $type = $r.main_mut()?.dna_mut(at)?;
            if i == $value {
                item.$member |= $flag;
            } else {
                item.$member &= !$flag;
            }
        }
        Ok(())
    }};
}

/// The number of the first item of a list with a flag, or 0.
macro_rules! current {
    ($r:expr, $list:expr, $type:ty, $member:ident, $flag:expr) => {{
        for (i, at) in (0..).zip(links($r, $list)?) {
            if $r.main()?.dna::<$type>(at)?.$member & $flag != 0 {
                return Ok(i);
            }
        }
        Ok(0)
    }};
}

/// `ANIM_armature_bonecoll_active_set`; the collection's number and pointer follow from the name here.
fn active_collection_set(r: &mut Rna, arm: DataPtr, collection: Option<DataPtr>) -> Res<()> {
    let name = match collection {
        Some(c) => r.main()?.dna::<BoneCollection>(c)?.name,
        None => [0; 64],
    };
    r.main_mut()?.dna_mut::<bArmature>(arm)?.active_collection_name = name;
    Ok(())
}

/// `bArmature::collections_span`.
fn collections(r: &Rna, arm: DataPtr) -> Res<Vec<DataPtr>> {
    let n = r.main()?.dna::<bArmature>(arm)?.collection_array_num;
    pointers(r, arm, offset_of!(bArmature, collection_array), n)
}

fn collection_named(r: &Rna, arm: DataPtr, name: &[u8]) -> Res<Option<usize>> {
    for (i, c) in collections(r, arm)?.into_iter().enumerate() {
        if chars(&r.main()?.dna::<BoneCollection>(c)?.name) == name {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

/// `ANIM_armature_bonecoll_name_set`.
fn collection_name_set(r: &mut Rna, p: &PointerRna, value: &[u8]) -> Res<()> {
    let (arm, at) = (owner(p)?, p.dna()?);
    let all = collections(r, arm)?;
    let value = if value.is_empty() { b"Bones" } else { value };
    let active = chars(&r.main()?.dna::<bArmature>(arm)?.active_collection_name);
    let [old, new] = set_name(r, &all, at, offset_of!(BoneCollection, name), value, "Bones")?;
    if active == old.as_bytes() {
        active_collection_set(r, arm, Some(at))?;
    }
    animdata_fix_paths(r, arm, &Rename::new("collections", &old, &new))?;
    animdata_fix_paths(r, arm, &Rename::new("collections_all", &old, &new))
}

/// `BKE_annotations_layer_active_set`.
fn annotation_layer_active_set(r: &mut Rna, gpd: DataPtr, index: i32) -> Res<()> {
    let list = gpd.offset(offset_of!(bGPdata, layers));
    let Some(active) = find_link(r, list, index)? else { return Ok(()) };
    let locks = r.main()?.dna::<bGPdata>(gpd)?.flag & GP_DATA_AUTOLOCK_LAYERS != 0;
    for at in links(r, list)? {
        let layer: &mut bGPDlayer = r.main_mut()?.dna_mut(at)?;
        layer.flag &= !GP_LAYER_ACTIVE;
        if locks {
            layer.flag |= GP_LAYER_LOCKED;
        }
        if at == active {
            layer.flag |= GP_LAYER_ACTIVE;
            if locks {
                layer.flag &= !GP_LAYER_LOCKED;
            }
        }
    }
    Ok(())
}

/// `bNodeTreeInterfacePanel::foreach_item`: what is in a panel, each panel followed by what is in it.
fn interface_items(r: &Rna, panel: DataPtr, out: &mut Vec<(DataPtr, bool)>) -> Res<()> {
    let n = r.main()?.dna::<bNodeTreeInterfacePanel>(panel)?.items_num;
    for item in pointers(r, panel, offset_of!(bNodeTreeInterfacePanel, items_array), n)? {
        let is_panel = r.main()?.dna::<bNodeTreeInterfaceItem>(item)?.item_type == INTERFACE_PANEL;
        out.push((item, is_panel));
        if is_panel {
            interface_items(r, item, out)?;
        }
    }
    Ok(())
}

/// `rna_NodeTreeInterfaceItems_active_index_set`: the active item is the selected one.
fn interface_active_index_set(r: &mut Rna, p: &PointerRna, value: i32) -> Res<()> {
    let at = p.dna()?;
    let mut items = Vec::new();
    interface_items(r, at.offset(offset_of!(bNodeTreeInterface, root_panel)), &mut items)?;
    let old = std::mem::replace(&mut r.main_mut()?.dna_mut::<bNodeTreeInterface>(at)?.active_index, value);
    for (index, select) in [(old, false), (value, true)] {
        let Some(&(item, is_panel)) = usize::try_from(index).ok().and_then(|i| items.get(i)) else { continue };
        let main = r.main_mut()?;
        let (flags, flag) = if is_panel {
            (&mut main.dna_mut::<bNodeTreeInterfacePanel>(item)?.flag, NODE_INTERFACE_PANEL_SELECT)
        } else {
            (&mut main.dna_mut::<bNodeTreeInterfaceSocket>(item)?.flag, NODE_INTERFACE_SOCKET_SELECT)
        };
        *flags = if select { *flags | flag } else { *flags & !flag };
    }
    Ok(())
}

/// `BKE_ptcache_ids_from_object` with an object, or a scene and no object: where the caches in use are
/// pointed at, and the lists they are in.
fn caches_of(r: &Rna, id: DataPtr) -> Res<Vec<(DataPtr, DataPtr)>> {
    let main = r.main()?;
    let mut out = Vec::new();
    if main.dna::<ID>(id)?.name.starts_with(b"SC") {
        if let Some(world) = main.follow(id.offset(offset_of!(Scene, rigidbody_world)))?
            && let Some(shared) = main.follow(world.offset(offset_of!(RigidBodyWorld, shared)))?
        {
            let members = (offset_of!(RigidBodyWorld_Shared, pointcache), offset_of!(RigidBodyWorld_Shared, ptcaches));
            out.push((shared.offset(members.0), shared.offset(members.1)));
        }
        return Ok(out);
    }
    if let Some(soft) = main.follow(id.offset(offset_of!(Object, soft)))?
        && let Some(shared) = main.follow(soft.offset(offset_of!(SoftBody, shared)))?
    {
        let members = (offset_of!(SoftBody_Shared, pointcache), offset_of!(SoftBody_Shared, ptcaches));
        out.push((shared.offset(members.0), shared.offset(members.1)));
    }
    for psys in links(r, id.offset(offset_of!(Object, particlesystem)))? {
        let Some(part) = main.follow(psys.offset(offset_of!(ParticleSystem, part)))? else { continue };
        let part: &ParticleSettings = main.dna(part)?;
        let is_simulated = ![PART_PHYS_NO, PART_PHYS_KEYED].contains(&i32::from(part.phystype));
        if is_simulated && i32::from(part.r#type) != PART_FLUID {
            let members = (offset_of!(ParticleSystem, pointcache), offset_of!(ParticleSystem, ptcaches));
            out.push((psys.offset(members.0), psys.offset(members.1)));
        }
    }
    for md in links(r, id.offset(offset_of!(Object, modifiers)))? {
        match main.dna::<ModifierData>(md)?.r#type {
            t if t == eModifierType_Cloth => {
                let members = (offset_of!(ClothModifierData, point_cache), offset_of!(ClothModifierData, ptcaches));
                out.push((md.offset(members.0), md.offset(members.1)));
            }
            t if t == eModifierType_Fluid => {
                let fmd: &FluidModifierData = main.dna(md)?;
                if fmd.r#type & MOD_FLUID_TYPE_DOMAIN != 0
                    && let Some(domain) = main.follow(md.offset(offset_of!(FluidModifierData, domain)))?
                {
                    let members =
                        (offset_of!(FluidDomainSettings, point_cache), offset_of!(FluidDomainSettings, ptcaches));
                    out.push((domain.offset(members.0), domain.offset(members.1)));
                }
            }
            t if t == eModifierType_DynamicPaint => {
                let Some(canvas) = main.follow(md.offset(offset_of!(DynamicPaintModifierData, canvas)))? else {
                    continue;
                };
                for surface in links(r, canvas.offset(offset_of!(DynamicPaintCanvasSettings, surfaces)))? {
                    let members =
                        (offset_of!(DynamicPaintSurface, pointcache), offset_of!(DynamicPaintSurface, ptcaches));
                    out.push((surface.offset(members.0), surface.offset(members.1)));
                }
            }
            _ => {}
        }
    }
    Ok(out)
}

/// `rna_Cache_active_point_cache_index_set`. Those of the objects an object shows from a collection
/// belong to these objects, and aren't looked through.
fn active_point_cache_index_set(r: &mut Rna, p: &PointerRna, value: i32) -> Res<()> {
    let cache = p.dna()?;
    for (pointer, list) in caches_of(r, owner(p)?)? {
        if r.main()?.follow(pointer)? == Some(cache) {
            let new = addr(find_link(r, list, value)?);
            return r.main_mut()?.write(pointer, new);
        }
    }
    Ok(())
}

/// `rna_ViewLayerLightgroup_name_set` (`BKE_view_layer_rename_lightgroup`): objects and the world of the
/// scene keep to it.
fn lightgroup_name_set(r: &mut Rna, p: &PointerRna, value: &[u8]) -> Res<()> {
    let (scene, at) = (owner(p)?, p.dna()?);
    let mut all = Vec::new();
    for layer in links(r, scene.offset(offset_of!(Scene, view_layers)))? {
        let groups = links(r, layer.offset(offset_of!(ViewLayer, lightgroups)))?;
        if groups.contains(&at) {
            all = groups;
            break;
        }
    }
    let old_name = chars(&r.main()?.dna::<ViewLayerLightgroup>(at)?.name);
    // Dots would be taken for those between a layer, a pass and a channel.
    let value: Vec<u8> = value.iter().map(|&c| if c == b'.' { b'_' } else { c }).collect();
    set_name_with(r, &all, at, offset_of!(ViewLayerLightgroup, name), &value, "Lightgroup", '_')?;
    let new = r.main()?.dna::<ViewLayerLightgroup>(at)?.name;
    let mut users = Vec::new();
    let mut objects = Vec::new();
    if let Some(master) = r.main()?.follow(scene.offset(offset_of!(Scene, master_collection)))? {
        rna_layer::all_objects(r, master, &mut objects)?;
    }
    users.extend(objects.into_iter().map(|ob| (ob, offset_of!(Object, lightgroup))));
    let world = r.main()?.follow(scene.offset(offset_of!(Scene, world)))?;
    users.extend(world.map(|w| (w, offset_of!(World, lightgroup))));
    for (id, member) in users {
        // `ID_IS_EDITABLE`: linked data stays as it is.
        if !r.main()?.dna::<ID>(id)?.lib.is_null() {
            continue;
        }
        let Some(member) = r.main()?.follow(id.offset(member))? else { continue };
        let of: &mut LightgroupMembership = r.main_mut()?.dna_mut(member)?;
        if chars(&of.name) == old_name {
            of.name = new;
        }
    }
    Ok(())
}

/// `rna_ShapeKey_name_set` (`BKE_keyblock_rename`).
fn shape_key_name_set(r: &mut Rna, p: &PointerRna, value: &[u8]) -> Res<()> {
    let id = owner(p)?;
    // `rna_ShapeKey_find_key`: the owner is the key itself, or data that has one.
    let key = if r.main()?.dna::<ID>(id)?.name.starts_with(b"KE") {
        id
    } else {
        super::rna_armature::key_of(r, id)?.ok_or(RnaError::NoData)?
    };
    let blocks = links(r, key.offset(offset_of!(Key, block)))?;
    let [old, new] = set_name(r, &blocks, p.dna()?, offset_of!(KeyBlock, name), value, "Key")?;
    animdata_fix_paths(r, key, &Rename::new("key_blocks", &old, &new))
}

/// A line of a text by its number, or the last (`rna_Text_*_line_index_set`).
fn line(r: &Rna, p: &PointerRna, value: i32) -> Res<Ptr> {
    let lines = links(r, p.dna()?.offset(offset_of!(Text, lines)))?;
    let found = usize::try_from(value).ok().and_then(|i| lines.get(i));
    Ok(addr(found.or(lines.last()).copied()))
}

/// The number of the line that is pointed at, or -1 (`BLI_findindex`).
fn line_index(r: &Rna, p: &PointerRna, line: Ptr) -> Res<i32> {
    let lines = links(r, p.dna()?.offset(offset_of!(Text, lines)))?;
    Ok(lines.iter().position(|l| l.addr == line).map_or(-1, |i| i as i32))
}

/// `BLI_str_utf8_offset_to_index` in the line pointed at from `member`: a byte that is no text counts as
/// a character.
fn character(r: &Rna, p: &PointerRna, member: usize, offset: i32) -> Res<i32> {
    let Some(line) = r.main()?.follow(p.dna()?.offset(member))? else { return Ok(0) };
    let text = super::pointed_text(r, line.offset(offset_of!(TextLine, line)))?;
    let sizes = text
        .utf8_chunks()
        .flat_map(|c| c.valid().chars().map(char::len_utf8).chain(std::iter::repeat_n(1, c.invalid().len())));
    let starts = sizes.scan(0, |at, size| Some(std::mem::replace(at, *at + size)));
    Ok(starts.take_while(|&at| (at as i64) < i64::from(offset)).count() as i32)
}

/// Points a view layer at an item of one of its lists.
fn view_layer_item_set(r: &mut Rna, p: &PointerRna, value: i32, list: usize, member: usize) -> Res<()> {
    let at = p.dna()?;
    let item = addr(find_link(r, at.offset(list), value)?);
    r.main_mut()?.write(at.offset(member), item)
}

static FUNCS: &[(&str, Func)] = &[
    (
        "rna_BoneCollections_active_index_get",
        Func::IntGet(|r, p| {
            let name = chars(&r.dna::<bArmature>(p)?.active_collection_name);
            let found = if name.is_empty() { None } else { collection_named(r, p.dna()?, &name)? };
            Ok(found.map_or(-1, |i| i as i32))
        }),
    ),
    (
        "rna_BoneCollections_active_index_set",
        Func::IntSet(|r, p, v| {
            let arm = p.dna()?;
            let found = usize::try_from(v).ok().and_then(|i| collections(r, arm).ok()?.get(i).copied());
            active_collection_set(r, arm, found)?;
            r.add_notifier(NC_OBJECT | ND_BONE_COLLECTION, Some(arm));
            Ok(())
        }),
    ),
    (
        "rna_BoneCollections_active_set",
        Func::PointerSet(|r, p, v| {
            let arm = p.dna()?;
            let new = if let Data::Dna(c) = v.data { Some(c) } else { None };
            // One of another armature is none.
            let new = new.filter(|c| collections(r, arm).is_ok_and(|all| all.contains(c)));
            active_collection_set(r, arm, new)
        }),
    ),
    (
        "rna_BoneCollections_active_name_set",
        Func::StringSet(|r, p, v| {
            let arm = p.dna()?;
            let found = collection_named(r, arm, v)?.and_then(|i| collections(r, arm).ok()?.get(i).copied());
            active_collection_set(r, arm, found)
        }),
    ),
    ("rna_BoneCollection_name_set", Func::StringSet(collection_name_set)),
    (
        "rna_BoneColor_palette_index_set",
        Func::EnumSet(|r, p, v| {
            if !(-1..=MAX_THEMED_INDEX).contains(&v) {
                r.report(rna::ReportType::Error, format!("Invalid color palette index: {v}"));
                return Ok(());
            }
            r.dna_mut::<BoneColor>(p)?.palette_index = v as i8;
            let id = owner(p)?;
            r.id_tag_update(id, ID_RECALC_SYNC_TO_EVAL);
            r.add_notifier(NC_GEOM | ND_DATA, Some(id));
            Ok(())
        }),
    ),
    (
        "rna_annotation_active_layer_index_get",
        Func::IntGet(|r, p| {
            for (i, at) in (0..).zip(links(r, owner(p)?.offset(offset_of!(bGPdata, layers)))?) {
                if r.main()?.dna::<bGPDlayer>(at)?.flag & GP_LAYER_ACTIVE != 0 {
                    return Ok(i);
                }
            }
            Ok(-1)
        }),
    ),
    (
        "rna_annotation_active_layer_index_range",
        Func::IntRange(|r, p, v| {
            let n = super::count(r, owner(p)?.offset(offset_of!(bGPdata, layers)))?;
            (v.min, v.max) = (0, (n - 1).max(0));
            (v.softmin, v.softmax) = (v.min, v.max);
            Ok(())
        }),
    ),
    (
        "rna_annotation_active_layer_index_set",
        Func::IntSet(|r, p, v| {
            let gpd = owner(p)?;
            annotation_layer_active_set(r, gpd, v)?;
            r.id_tag_update(gpd, ID_RECALC_GEOMETRY);
            r.add_notifier(NC_GPENCIL | ND_DATA | NA_EDITED | ND_SPACE_PROPERTIES, None);
            Ok(())
        }),
    ),
    (
        "rna_BoidState_active_boid_rule_index_get",
        Func::IntGet(|r, p| {
            current!(r, p.dna()?.offset(offset_of!(BoidState, rules)), BoidRule, flag, BOIDRULE_CURRENT)
        }),
    ),
    (
        "rna_BoidState_active_boid_rule_index_set",
        Func::IntSet(|r, p, v| {
            set_current!(r, p.dna()?.offset(offset_of!(BoidState, rules)), v, BoidRule, flag, BOIDRULE_CURRENT)
        }),
    ),
    (
        "rna_BoidSettings_active_boid_state_index_get",
        Func::IntGet(|r, p| {
            current!(r, p.dna()?.offset(offset_of!(BoidSettings, states)), BoidState, flag, BOIDSTATE_CURRENT)
        }),
    ),
    (
        "rna_BoidSettings_active_boid_state_index_set",
        Func::IntSet(|r, p, v| {
            set_current!(r, p.dna()?.offset(offset_of!(BoidSettings, states)), v, BoidState, flag, BOIDSTATE_CURRENT)
        }),
    ),
    (
        "rna_render_slots_active_get",
        Func::PointerGet(|r, p| {
            let slots = owner(p)?.offset(offset_of!(Image, renderslots));
            super::nth(r, p, slots, i32::from(r.id::<Image>(p)?.render_slot), "RenderSlot")
        }),
    ),
    (
        "rna_render_slots_active_index_set",
        Func::IntSet(|r, p, v| {
            let n = super::count(r, owner(p)?.offset(offset_of!(Image, renderslots)))?;
            r.id_mut::<Image>(p)?.render_slot = v.min(n - 1).max(0) as i16;
            Ok(())
        }),
    ),
    (
        "rna_Image_active_tile_index_range",
        Func::IntRange(|r, p, v| {
            let n = super::count(r, p.dna()?.offset(offset_of!(Image, tiles)))?;
            (v.min, v.max) = (0, (n - 1).max(0));
            Ok(())
        }),
    ),
    (
        "rna_Image_active_tile_index_set",
        Func::IntSet(|r, p, v| {
            let n = super::count(r, p.dna()?.offset(offset_of!(Image, tiles)))?;
            r.dna_mut::<Image>(p)?.active_tile_index = v.min(n - 1);
            Ok(())
        }),
    ),
    (
        "rna_NodeTreeInterfaceItems_active_get",
        Func::PointerGet(|r, p| {
            let mut items = Vec::new();
            interface_items(r, p.dna()?.offset(offset_of!(bNodeTreeInterface, root_panel)), &mut items)?;
            let index = usize::try_from(r.dna::<bNodeTreeInterface>(p)?.active_index).ok();
            let item = index.and_then(|i| items.get(i)).map_or(Data::Null, |i| Data::Dna(i.0));
            r.pointer_create_with_parent(p, super::of_name(r, "NodeTreeInterfaceItem")?, item)
        }),
    ),
    ("rna_NodeTreeInterfaceItems_active_index_set", Func::IntSet(interface_active_index_set)),
    (
        // `psys_set_current_num`
        "rna_Object_active_particle_system_index_set",
        Func::IntSet(|r, p, v| {
            set_current!(r, owner(p)?.offset(offset_of!(Object, particlesystem)), v, ParticleSystem, flag, PSYS_CURRENT)
        }),
    ),
    ("rna_Cache_active_point_cache_index_set", Func::IntSet(active_point_cache_index_set)),
    (
        "rna_particle_settings_get",
        Func::PointerGet(|r, p| super::pointed_id(r, p.dna()?.offset(offset_of!(ParticleSystem, part)))),
    ),
    (
        "rna_ParticleDupliWeight_active_index_get",
        Func::IntGet(|r, p| {
            let list = owner(p)?.offset(offset_of!(ParticleSettings, instance_weights));
            current!(r, list, ParticleDupliWeight, flag, PART_DUPLIW_CURRENT)
        }),
    ),
    (
        "rna_ParticleDupliWeight_active_index_set",
        Func::IntSet(|r, p, v| {
            let list = owner(p)?.offset(offset_of!(ParticleSettings, instance_weights));
            set_current!(r, list, v, ParticleDupliWeight, flag, PART_DUPLIW_CURRENT)
        }),
    ),
    (
        "rna_ParticleSystem_active_particle_target_index_get",
        Func::IntGet(|r, p| {
            let list = p.dna()?.offset(offset_of!(ParticleSystem, targets));
            current!(r, list, ParticleTarget, flag, PTARGET_CURRENT)
        }),
    ),
    (
        "rna_ParticleSystem_active_particle_target_index_set",
        Func::IntSet(|r, p, v| {
            set_current!(
                r,
                p.dna()?.offset(offset_of!(ParticleSystem, targets)),
                v,
                ParticleTarget,
                flag,
                PTARGET_CURRENT
            )
        }),
    ),
    (
        "rna_ViewLayer_active_aov_index_set",
        Func::IntSet(|r, p, v| {
            view_layer_item_set(r, p, v, offset_of!(ViewLayer, aovs), offset_of!(ViewLayer, active_aov))
        }),
    ),
    (
        "rna_ViewLayer_active_lightgroup_index_set",
        Func::IntSet(|r, p, v| {
            view_layer_item_set(r, p, v, offset_of!(ViewLayer, lightgroups), offset_of!(ViewLayer, active_lightgroup))
        }),
    ),
    ("rna_ViewLayerLightgroup_name_set", Func::StringSet(lightgroup_name_set)),
    (
        // `BKE_freestyle_lineset_set_active_index`
        "rna_FreestyleSettings_active_lineset_index_set",
        Func::IntSet(|r, p, v| {
            let list = p.dna()?.offset(offset_of!(FreestyleConfig, linesets));
            set_current!(r, list, v, FreestyleLineSet, flags, FREESTYLE_LINESET_CURRENT)
        }),
    ),
    ("rna_ShapeKey_name_set", Func::StringSet(shape_key_name_set)),
    ("rna_Text_current_line_index_get", Func::IntGet(|r, p| line_index(r, p, r.dna::<Text>(p)?.curl))),
    ("rna_Text_select_end_line_index_get", Func::IntGet(|r, p| line_index(r, p, r.dna::<Text>(p)?.sell))),
    (
        "rna_Text_current_character_get",
        Func::IntGet(|r, p| character(r, p, offset_of!(Text, curl), r.dna::<Text>(p)?.curc)),
    ),
    (
        "rna_Text_select_end_character_get",
        Func::IntGet(|r, p| character(r, p, offset_of!(Text, sell), r.dna::<Text>(p)?.selc)),
    ),
    (
        "rna_Text_current_line_index_set",
        Func::IntSet(|r, p, v| {
            let line = line(r, p, v)?;
            let text: &mut Text = r.dna_mut(p)?;
            (text.curl, text.curc) = (line, 0);
            Ok(())
        }),
    ),
    (
        "rna_Text_select_end_line_index_set",
        Func::IntSet(|r, p, v| {
            let line = line(r, p, v)?;
            let text: &mut Text = r.dna_mut(p)?;
            (text.sell, text.selc) = (line, 0);
            Ok(())
        }),
    ),
    (
        "rna_tracking_active_object_index_set",
        Func::IntSet(|r, p, v| {
            let clip: &mut MovieClip = r.id_mut(p)?;
            clip.tracking.objectnr = v;
            // `BKE_tracking_dopesheet_tag_update`
            clip.tracking.dopesheet.ok = 0;
            Ok(())
        }),
    ),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
