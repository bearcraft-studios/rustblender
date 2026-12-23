// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_collection.cc and rna_layer.cc, and what they use
// of source/blender/blenkernel/intern/collection.cc, layer.cc and scene.cc and of
// source/blender/editors/object/object_select.cc (v5.3.1).

//! Collections, the objects of a scene, and view layers.

use super::{chars, gathered, items_get, items_next, pointed_id, rna_screen::links};
use crate::consts::{
    COLLECTION_HIDE_RENDER, COLLECTION_HIDE_SELECT, COLLECTION_HIDE_VIEWPORT, ID_RECALC_ANIMATION,
    ID_RECALC_SYNC_TO_EVAL, LAYER_COLLECTION_EXCLUDE, LAYER_COLLECTION_HIDE, LAYER_COLLECTION_HOLDOUT,
    LAYER_COLLECTION_INDIRECT_ONLY, NC_IMAGE, NC_SCENE, ND_LAYER_CONTENT, ND_OB_ACTIVE,
};
use dna::{Base, Collection, CollectionChild, CollectionObject, ID, LayerCollection, Ptr, Scene, ViewLayer, wmWindow};
use rna::{
    CollectionPropertyIterator, DataPtr, Func, PointerRna, PropRef, Registry, ReportType, Res, Rna, RnaError,
    UpdateEvent,
};
use std::mem::offset_of;

/// The IDs a list's links point at, with the pointer `member` into them.
fn linked(r: &Rna, list: DataPtr, member: usize) -> Res<Vec<DataPtr>> {
    let main = r.main()?;
    let mut out = Vec::new();
    for link in links(r, list)? {
        out.extend(main.follow(link.offset(member))?);
    }
    Ok(out)
}

/// `collection_object_cache_fill`: the objects of a collection and of those in it, each once.
pub(super) fn all_objects(r: &Rna, collection: DataPtr, out: &mut Vec<DataPtr>) -> Res<()> {
    for ob in linked(r, collection.offset(offset_of!(Collection, gobject)), offset_of!(CollectionObject, ob))? {
        if !out.contains(&ob) {
            out.push(ob);
        }
    }
    for child in children(r, collection)? {
        all_objects(r, child, out)?;
    }
    Ok(())
}

fn children(r: &Rna, collection: DataPtr) -> Res<Vec<DataPtr>> {
    linked(r, collection.offset(offset_of!(Collection, children)), offset_of!(CollectionChild, collection))
}

/// The item a list's link points at.
fn link_id(r: &Rna, iter: &CollectionPropertyIterator, member: usize) -> Res<PointerRna> {
    let link = r.iterator_get(iter, false)?.ok_or(RnaError::NoData)?;
    pointed_id(r, link.offset(member))
}

/// `BKE_scene_objects_iterator_begin`: the objects of the scene's collections, each once, in the
/// order of `scene_collection_callback`: a collection before those in it.
fn scene_objects(r: &Rna, iter: &mut CollectionPropertyIterator, p: &PointerRna) -> Res<()> {
    let master = r.main()?.follow(p.dna()?.offset(offset_of!(Scene, master_collection)))?;
    gather_objects(r, iter, master)
}

fn gather_objects(r: &Rna, iter: &mut CollectionPropertyIterator, collection: Option<DataPtr>) -> Res<()> {
    let mut objects = Vec::new();
    if let Some(collection) = collection {
        all_objects(r, collection, &mut objects)?;
    }
    let items: Res<Vec<PointerRna>> = objects.into_iter().map(|ob| r.id_pointer_create(ob)).collect();
    gathered(iter, items?);
    Ok(())
}

/// `WM_window_get_active_view_layer`: the one the window names, or the scene's first.
fn window_view_layer(r: &Rna, p: &PointerRna) -> Res<PointerRna> {
    let main = r.main()?;
    let at = p.dna()?;
    let name = chars(&main.dna::<wmWindow>(at)?.view_layer_name);
    let Some(scene) = main.follow(at.offset(offset_of!(wmWindow, scene)))? else { return Ok(PointerRna::default()) };
    let layers = links(r, scene.offset(offset_of!(Scene, view_layers)))?;
    let mut found = layers.first().copied();
    for &layer in &layers {
        if chars(&main.dna::<ViewLayer>(layer)?.name) == name {
            found = Some(layer);
            break;
        }
    }
    let Some(layer) = found else { return Ok(PointerRna::default()) };
    r.pointer_create_with_parent(&r.id_pointer_create(scene)?, super::of_name(r, "ViewLayer")?, rna::Data::Dna(layer))
}

/// `BLI_findindex` of what one of the view layer's pointers points at in one of its lists.
fn active_index(r: &Rna, p: &PointerRna, list: usize, active: usize) -> Res<i32> {
    let at = p.dna()?;
    let active = r.main()?.follow(at.offset(active))?;
    let index = links(r, at.offset(list))?.iter().position(|l| Some(*l) == active);
    Ok(index.map_or(-1, |i| i as i32))
}

/// The layer collection of one name or number among those in another.
fn child(r: &Rna, p: &PointerRna, found: Option<DataPtr>) -> Res<Option<PointerRna>> {
    let Some(at) = found else { return Ok(None) };
    r.pointer_create_with_parent(p, super::of_name(r, "LayerCollection")?, rna::Data::Dna(at)).map(Some)
}

// What DNA_layer_types.h, DNA_collection_types.h, DNA_ID.h and WM_types.hh define that the
// generated constants don't have yet.
const LAYER_COLLECTION_PREVIOUSLY_EXCLUDED: i32 = 1 << 8;
const COLLECTION_IS_MASTER: i32 = 1 << 5;
const ID_RECALC_SELECT: i32 = 1 << 9;
const ID_RECALC_BASE_FLAGS: i32 = 1 << 10;
const ND_OB_SELECT: i32 = 8 << 16;

/// The collection a layer collection shows.
fn layer_collection_collection(r: &Rna, lc: DataPtr) -> Res<DataPtr> {
    r.main()?.follow(lc.offset(offset_of!(LayerCollection, collection)))?.ok_or(RnaError::NoData)
}

/// `rna_LayerCollection_flag_set`: never on the scene's own collection.
fn layer_collection_flag_set(r: &mut Rna, p: &PointerRna, value: bool, flag: i32) -> Res<()> {
    let at = p.dna()?;
    let collection = layer_collection_collection(r, at)?;
    if i32::from(r.main()?.dna::<Collection>(collection)?.flag) & COLLECTION_IS_MASTER != 0 {
        return Ok(());
    }
    let lc = r.main_mut()?.dna_mut::<LayerCollection>(at)?;
    lc.flag = set_flag(lc.flag, value, flag);
    Ok(())
}

/// `SET_FLAG_FROM_TEST` on a 16 bit flag.
fn set_flag(flags: i16, value: bool, flag: i32) -> i16 {
    let flag = flag as i16;
    if value { flags | flag } else { flags & !flag }
}

/// `rna_Collection_flag_set`: never on a scene's own collection.
fn collection_flag_set(r: &mut Rna, p: &PointerRna, value: bool, flag: i32) -> Res<()> {
    let collection = r.main_mut()?.dna_mut::<Collection>(p.dna()?)?;
    if i32::from(collection.flag) & COLLECTION_IS_MASTER != 0 {
        return Ok(());
    }
    let flag = flag as u8;
    collection.flag = if value { collection.flag | flag } else { collection.flag & !flag };
    Ok(())
}

/// `find_scene_collection_in_scene_collections`: whether a layer collection is in a list or in
/// those in it.
fn layer_collections_contain(r: &Rna, list: DataPtr, lc: DataPtr) -> Res<bool> {
    for lcn in links(r, list)? {
        if lcn == lc || layer_collections_contain(r, lcn.offset(offset_of!(LayerCollection, layer_collections)), lc)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `BKE_view_layer_find_from_collection`: the view layer of the scene a layer collection is in.
/// The original goes on with none, and fails at the first use of it.
fn view_layer_find_from_collection(r: &Rna, scene: DataPtr, lc: DataPtr) -> Res<DataPtr> {
    for layer in links(r, scene.offset(offset_of!(Scene, view_layers)))? {
        if layer_collections_contain(r, layer.offset(offset_of!(ViewLayer, layer_collections)), lc)? {
            return Ok(layer);
        }
    }
    Err(RnaError::NoData)
}

/// `layer_collection_flag_recursive_set` (blenkernel/intern/layer.cc): excluding remembers which of
/// those inside were excluded already, and including again leaves them so.
fn layer_collection_flag_recursive_set(
    r: &mut Rna,
    lc: DataPtr,
    flag: i32,
    value: bool,
    restore_flag: bool,
) -> Res<()> {
    let l = r.main_mut()?.dna_mut::<LayerCollection>(lc)?;
    if flag == LAYER_COLLECTION_EXCLUDE {
        if value {
            l.flag = if restore_flag {
                let was = i32::from(l.flag) & LAYER_COLLECTION_EXCLUDE != 0;
                set_flag(l.flag, was, LAYER_COLLECTION_PREVIOUSLY_EXCLUDED)
            } else {
                set_flag(l.flag, false, LAYER_COLLECTION_PREVIOUSLY_EXCLUDED)
            };
            l.flag = set_flag(l.flag, true, flag);
        } else if i32::from(l.flag) & LAYER_COLLECTION_PREVIOUSLY_EXCLUDED == 0 {
            l.flag = set_flag(l.flag, false, flag);
        }
    } else {
        l.flag = set_flag(l.flag, value, flag);
    }
    for child in links(r, lc.offset(offset_of!(LayerCollection, layer_collections)))? {
        layer_collection_flag_recursive_set(r, child, flag, value, true)?;
    }
    Ok(())
}

/// `blender::ed::object::base_active_refresh` (editors/object/object_select.cc).
fn base_active_refresh(r: &mut Rna, scene: DataPtr, view_layer: DataPtr) {
    r.add_notifier(NC_SCENE | ND_OB_ACTIVE, Some(scene));
    r.id_tag_update(scene, ID_RECALC_SELECT);
    r.events.push(UpdateEvent::MsgPublishRnaProp {
        owner: scene,
        data: view_layer,
        type_: "LayerObjects",
        prop: "active",
    });
}

/// `rna_LayerObjects_active_object_set`.
fn active_object_set(r: &mut Rna, p: &PointerRna, value: &PointerRna) -> Res<()> {
    let view_layer = p.dna()?;
    let mut basact = Ptr::NULL;
    if !value.is_null() {
        let ob = value.dna()?;
        let bases = links(r, view_layer.offset(offset_of!(ViewLayer, object_bases)))?;
        let main = r.main()?;
        let base = bases.into_iter().find(|b| main.dna::<Base>(*b).is_ok_and(|b| b.object == ob.addr));
        let Some(base) = base else {
            let layer = dna::str_of(&main.dna::<ViewLayer>(view_layer)?.name).into_owned();
            let object = dna::str_of(&main.dna::<ID>(ob)?.name).chars().skip(2).collect::<String>();
            r.report(ReportType::Error, format!("ViewLayer '{layer}' does not contain object '{object}'"));
            return Ok(());
        };
        basact = base.addr;
    }
    r.main_mut()?.dna_mut::<ViewLayer>(view_layer)?.basact = basact;
    Ok(())
}

/// `rna_LayerCollection_exclude_update`: excluding or including again goes for those inside too,
/// as the menu and the shortcuts do it.
fn layer_collection_exclude_update(r: &mut Rna, p: &PointerRna, _: PropRef) -> Res<()> {
    let (scene, lc) = (p.owner_id.ok_or(RnaError::NoData)?, p.dna()?);
    let view_layer = view_layer_find_from_collection(r, scene, lc)?;
    let exclude = i32::from(r.main()?.dna::<LayerCollection>(lc)?.flag) & LAYER_COLLECTION_EXCLUDE != 0;
    layer_collection_flag_recursive_set(r, lc, LAYER_COLLECTION_EXCLUDE, exclude, false)?;
    r.events.push(UpdateEvent::ViewLayerNeedResync { view_layer });
    r.id_tag_update(scene, ID_RECALC_BASE_FLAGS);
    if !exclude {
        // The animation of the objects back in the scene.
        r.events.push(UpdateEvent::ViewLayerObjectsTagUpdate { scene, view_layer, flags: ID_RECALC_ANIMATION });
    }
    r.relations_tag_update();
    r.add_notifier(NC_SCENE | ND_LAYER_CONTENT, None);
    if exclude {
        base_active_refresh(r, scene, view_layer);
    }
    Ok(())
}

/// `rna_LayerCollection_update`.
fn layer_collection_update(r: &mut Rna, p: &PointerRna, _: PropRef) -> Res<()> {
    let scene = p.owner_id.ok_or(RnaError::NoData)?;
    let view_layer = view_layer_find_from_collection(r, scene, p.dna()?)?;
    r.events.push(UpdateEvent::ViewLayerNeedResync { view_layer });
    r.id_tag_update(scene, ID_RECALC_BASE_FLAGS);
    r.add_notifier(NC_SCENE | ND_LAYER_CONTENT, None);
    r.add_notifier(NC_IMAGE | ND_LAYER_CONTENT, None);
    Ok(())
}

/// `rna_Collection_flag_update`; the scene is the context's, as `RNA_property_update` gives it.
fn collection_flag_update(r: &mut Rna, p: &PointerRna, _: PropRef) -> Res<()> {
    let collection = p.dna()?;
    r.events.push(UpdateEvent::CollectionObjectCacheFree { collection });
    r.events.push(UpdateEvent::MainCollectionSync { remap: false });
    r.id_tag_update(collection, ID_RECALC_SYNC_TO_EVAL);
    r.relations_tag_update();
    r.add_notifier(NC_SCENE | ND_OB_SELECT, r.context.and_then(|c| c.scene));
    Ok(())
}

/// `rna_ObjectBase_hide_viewport_update`, with the context's scene and view layer.
fn object_base_hide_viewport_update(r: &mut Rna, _: &PointerRna, _: PropRef) -> Res<()> {
    let c = r.context.ok_or(RnaError::NoData)?;
    let (scene, view_layer) = (c.scene.ok_or(RnaError::NoData)?, c.view_layer.ok_or(RnaError::NoData)?);
    r.events.push(UpdateEvent::ViewLayerNeedResync { view_layer });
    r.id_tag_update(scene, ID_RECALC_BASE_FLAGS);
    r.add_notifier(NC_SCENE | ND_OB_SELECT, Some(scene));
    Ok(())
}

static FUNCS: &[(&str, Func)] = &[
    ("rna_LayerObjects_active_object_set", Func::PointerSet(active_object_set)),
    (
        "rna_LayerCollection_children_lookupint",
        Func::CollectionLookupInt(|r, p, key| {
            let all = links(r, p.dna()?.offset(offset_of!(LayerCollection, layer_collections)))?;
            child(r, p, usize::try_from(key).ok().and_then(|i| all.get(i)).copied())
        }),
    ),
    (
        "rna_LayerCollection_children_lookupstring",
        Func::CollectionLookupString(|r, p, key| {
            let main = r.main()?;
            for at in links(r, p.dna()?.offset(offset_of!(LayerCollection, layer_collections)))? {
                let Some(c) = main.follow(at.offset(offset_of!(LayerCollection, collection)))? else { continue };
                if chars(&main.dna::<ID>(c)?.name).get(2..) == Some(key.as_bytes()) {
                    return child(r, p, Some(at));
                }
            }
            Ok(None)
        }),
    ),
    (
        "rna_ViewLayer_active_layer_collection_get",
        Func::PointerGet(|r, p| {
            super::pointed(r, p, p.dna()?.offset(offset_of!(ViewLayer, active_collection)), "LayerCollection")
        }),
    ),
    (
        "rna_LayerObjects_active_object_get",
        Func::PointerGet(|r, p| match r.main()?.follow(p.dna()?.offset(offset_of!(ViewLayer, basact)))? {
            Some(base) => pointed_id(r, base.offset(offset_of!(Base, object))),
            None => Ok(PointerRna::default()),
        }),
    ),
    (
        "rna_ViewLayer_active_aov_index_get",
        Func::IntGet(|r, p| active_index(r, p, offset_of!(ViewLayer, aovs), offset_of!(ViewLayer, active_aov))),
    ),
    (
        "rna_ViewLayer_active_lightgroup_index_get",
        Func::IntGet(|r, p| {
            active_index(r, p, offset_of!(ViewLayer, lightgroups), offset_of!(ViewLayer, active_lightgroup))
        }),
    ),
    (
        "rna_Collection_objects_begin",
        Func::CollectionBegin(|r, iter, p| {
            r.iterator_listbase_begin(iter, Some(p.dna()?.offset(offset_of!(Collection, gobject))), None)
        }),
    ),
    ("rna_Collection_objects_get", Func::CollectionGet(|r, iter| link_id(r, iter, offset_of!(CollectionObject, ob)))),
    (
        "rna_Collection_children_begin",
        Func::CollectionBegin(|r, iter, p| {
            r.iterator_listbase_begin(iter, Some(p.dna()?.offset(offset_of!(Collection, children))), None)
        }),
    ),
    (
        "rna_Collection_children_get",
        Func::CollectionGet(|r, iter| link_id(r, iter, offset_of!(CollectionChild, collection))),
    ),
    ("rna_Collection_all_objects_begin", Func::CollectionBegin(|r, iter, p| gather_objects(r, iter, Some(p.dna()?)))),
    ("rna_Collection_all_objects_get", Func::CollectionGet(items_get)),
    ("rna_ViewLayer_objects_get", Func::CollectionGet(|r, iter| link_id(r, iter, offset_of!(Base, object)))),
    ("rna_Scene_objects_begin", Func::CollectionBegin(scene_objects)),
    ("rna_Scene_objects_next", Func::CollectionNext(items_next)),
    ("rna_Scene_objects_end", Func::CollectionEnd(|_, _| Ok(()))),
    ("rna_Scene_objects_get", Func::CollectionGet(items_get)),
    (
        "rna_LayerCollection_name_get",
        Func::StringGet(|r, p| {
            let main = r.main()?;
            let at = main.follow(p.dna()?.offset(offset_of!(LayerCollection, collection)))?;
            let name = chars(&main.dna::<ID>(at.ok_or(RnaError::NoData)?)?.name);
            Ok(name.get(2..).unwrap_or_default().to_vec())
        }),
    ),
    (
        // The layer's collections are those of the file: nothing has changed since it was saved.
        "rna_LayerCollection_children_begin",
        Func::CollectionBegin(|r, iter, p| {
            r.iterator_listbase_begin(iter, Some(p.dna()?.offset(offset_of!(LayerCollection, layer_collections))), None)
        }),
    ),
    ("rna_Window_view_layer_get", Func::PointerGet(window_view_layer)),
    (
        "rna_LayerCollection_exclude_set",
        Func::BoolSet(|r, p, v| layer_collection_flag_set(r, p, v, LAYER_COLLECTION_EXCLUDE)),
    ),
    (
        "rna_LayerCollection_holdout_set",
        Func::BoolSet(|r, p, v| layer_collection_flag_set(r, p, v, LAYER_COLLECTION_HOLDOUT)),
    ),
    (
        "rna_LayerCollection_indirect_only_set",
        Func::BoolSet(|r, p, v| layer_collection_flag_set(r, p, v, LAYER_COLLECTION_INDIRECT_ONLY)),
    ),
    (
        "rna_LayerCollection_hide_viewport_set",
        Func::BoolSet(|r, p, v| layer_collection_flag_set(r, p, v, LAYER_COLLECTION_HIDE)),
    ),
    ("rna_LayerCollection_exclude_update", Func::Update(layer_collection_exclude_update)),
    ("rna_LayerCollection_update", Func::Update(layer_collection_update)),
    ("rna_Collection_hide_select_set", Func::BoolSet(|r, p, v| collection_flag_set(r, p, v, COLLECTION_HIDE_SELECT))),
    (
        "rna_Collection_hide_viewport_set",
        Func::BoolSet(|r, p, v| collection_flag_set(r, p, v, COLLECTION_HIDE_VIEWPORT)),
    ),
    ("rna_Collection_hide_render_set", Func::BoolSet(|r, p, v| collection_flag_set(r, p, v, COLLECTION_HIDE_RENDER))),
    ("rna_Collection_flag_update", Func::Update(collection_flag_update)),
    ("rna_ObjectBase_hide_viewport_update", Func::Update(object_base_hide_viewport_update)),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
