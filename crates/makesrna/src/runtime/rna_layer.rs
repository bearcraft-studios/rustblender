// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_collection.cc and rna_layer.cc, and what they use
// of source/blender/blenkernel/intern/collection.cc and scene.cc (v5.3.1).

//! Collections, the objects of a scene, and view layers.

use super::{chars, gathered, items_get, items_next, pointed_id, rna_screen::links};
use dna::{Base, Collection, CollectionChild, CollectionObject, ID, LayerCollection, Scene, ViewLayer, wmWindow};
use rna::{CollectionPropertyIterator, DataPtr, Func, PointerRna, Registry, Res, Rna, RnaError};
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
fn all_objects(r: &Rna, collection: DataPtr, out: &mut Vec<DataPtr>) -> Res<()> {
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

static FUNCS: &[(&str, Func)] = &[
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
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
