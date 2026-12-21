// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/layer.cc (v5.3.1): finding view layers,
// `BKE_layer_collection_sync` with what it calls, `BKE_base_eval_flags`.

//! View layers: the objects of a scene as one layer shows them, with their flags ([`Base`]).
//!
//! A view layer mirrors the tree of the scene's collections with its own settings for each, and has
//! one base per object. Both follow from the collections and are made again when those change
//! ([`layer_collection_sync`]); selection and hiding stay with the bases. [`Main::layer_bases`] has
//! them up to date, as `BKE_view_layer_synced_ensure` does.

use crate::bmain::{IdRef, Main};
use crate::dna_enums::*;
use dna::{Ptr, ViewLayer, str_of};
use rustc_hash::FxHashMap;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

/// `g_base_collection_flags`: the flags of bases that come from their collections.
pub const BASE_COLLECTION_FLAGS: i32 = BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT
    | BASE_ENABLED_AND_VISIBLE_IN_DEFAULT_VIEWPORT
    | BASE_SELECTABLE
    | BASE_ENABLED_VIEWPORT
    | BASE_ENABLED_RENDER
    | BASE_HOLDOUT
    | BASE_INDIRECT_ONLY;

/// An object in a view layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Base {
    pub object: IdRef,
    /// `eBase_Flag`.
    pub flag: i32,
    pub flag_from_collection: i32,
    /// The local views (one bit each) it is in.
    pub local_view_bits: u16,
    pub local_collections_bits: u16,
}

/// A collection in a view layer, with the layer's settings for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerCollection {
    /// Its address in the scene's data, null for one that isn't there yet.
    pub addr: Ptr,
    pub collection: IdRef,
    /// `eLayerCollection_Flag`.
    pub flag: i32,
    pub runtime_flag: i32,
    pub local_collections_bits: u16,
    pub children: Vec<LayerCollection>,
}

/// What a view layer shows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayerBases {
    pub bases: Vec<Base>,
    /// The first level: one, for the scene's own collection.
    pub collections: Vec<LayerCollection>,
    /// The active object.
    pub active: Option<IdRef>,
}

impl LayerBases {
    /// `BKE_view_layer_base_find`.
    #[must_use]
    pub fn base(&self, ob: IdRef) -> Option<&Base> {
        self.bases.iter().find(|b| b.object == ob)
    }
}

/// The view layers of a Main that were brought up to date.
#[derive(Default)]
pub(crate) struct Layers {
    /// By the address of the view layer; kept when out of date, for what their bases remember.
    by_addr: Mutex<FxHashMap<u64, Arc<LayerBases>>>,
    /// Those that are up to date.
    synced: Mutex<Vec<u64>>,
    is_synced: AtomicBool,
}

impl Layers {
    /// `BKE_view_layer_need_resync_tag`, for all of them.
    pub(crate) fn need_resync(&self) {
        self.is_synced.store(false, Ordering::Relaxed);
    }

    pub(crate) fn is_synced(&self) -> bool {
        self.is_synced.load(Ordering::Relaxed)
    }

    pub(crate) fn set_synced(&self, synced: bool) {
        self.is_synced.store(synced, Ordering::Relaxed);
    }
}

/// The view layers of a scene with their addresses.
pub fn view_layers(main: &Main, scene: IdRef) -> impl Iterator<Item = (Ptr, &ViewLayer)> {
    let data = main.id(scene).map(|id| &id.data);
    let list = data.and_then(|d| Some((d, d.own::<dna::Scene>()?.view_layers)));
    list.into_iter().flat_map(|(d, list)| d.list::<ViewLayer>(list))
}

/// `BKE_view_layer_default_render`: the first one that is rendered, else the first one.
#[must_use]
pub fn view_layer_default_render(main: &Main, scene: IdRef) -> Option<Ptr> {
    let rendered = view_layers(main, scene).find(|(_, v)| i32::from(v.flag) & VIEW_LAYER_RENDER != 0);
    rendered.or_else(|| view_layers(main, scene).next()).map(|(p, _)| p)
}

/// `BKE_view_layer_find`.
#[must_use]
pub fn view_layer_find(main: &Main, scene: IdRef, name: &str) -> Option<Ptr> {
    view_layers(main, scene).find(|(_, v)| str_of(&v.name) == name).map(|(p, _)| p)
}

impl Main {
    /// The bases of a view layer, brought up to date first when collections changed
    /// (`BKE_view_layer_synced_ensure`, `BKE_view_layer_object_bases_get`).
    #[must_use]
    pub fn layer_bases(&self, scene: IdRef, view_layer: Ptr) -> Arc<LayerBases> {
        let mut by_addr = self.layers.by_addr.lock().unwrap_or_else(PoisonError::into_inner);
        let mut synced = self.layers.synced.lock().unwrap_or_else(PoisonError::into_inner);
        if !self.layers.is_synced() {
            synced.clear();
            self.layers.set_synced(true);
        }
        let old = by_addr.get(&view_layer.0);
        if let Some(bases) = old.filter(|_| synced.contains(&view_layer.0)) {
            return Arc::clone(bases);
        }
        let bases = Arc::new(layer_collection_sync(self, scene, view_layer, old.map(|o| &**o)));
        synced.push(view_layer.0);
        by_addr.insert(view_layer.0, Arc::clone(&bases));
        bases
    }

    /// `BKE_view_layer_need_resync_tag`: the bases of one view layer are made again when they are
    /// next asked for.
    pub fn view_layer_need_resync(&self, view_layer: Ptr) {
        let mut synced = self.layers.synced.lock().unwrap_or_else(PoisonError::into_inner);
        synced.retain(|v| *v != view_layer.0);
    }

    /// The bases of the view layer in the scene's data were written: they are read again.
    pub fn view_layer_bases_written(&self, view_layer: Ptr) {
        self.view_layer_need_resync(view_layer);
        self.layers.by_addr.lock().unwrap_or_else(PoisonError::into_inner).remove(&view_layer.0);
    }

    /// Changes the bases of a view layer: selecting, hiding.
    pub fn modify_layer_bases<R>(
        &self,
        scene: IdRef,
        view_layer: Ptr,
        f: impl FnOnce(&mut LayerBases) -> R,
    ) -> Option<R> {
        drop(self.layer_bases(scene, view_layer));
        let mut by_addr = self.layers.by_addr.lock().unwrap_or_else(PoisonError::into_inner);
        by_addr.get_mut(&view_layer.0).map(|b| f(Arc::make_mut(b)))
    }
}

/// `LayerCollectionResync`: a collection of the old tree, and whether it can be kept.
struct Resync {
    layer: LayerCollection,
    collection: Option<IdRef>,
    parent: Option<usize>,
    children: Vec<usize>,
    is_usable: bool,
    is_valid_as_child: bool,
    is_used: bool,
}

/// The new list of bases while it is put together.
struct NewBases {
    bases: Vec<Base>,
    /// The place of each in the order: an object met again moves to the end.
    order: Vec<u32>,
    next: u32,
    by_object: FxHashMap<IdRef, usize>,
    last: usize,
}

struct SyncState<'m> {
    main: &'m Main,
    tree: Vec<Resync>,
    /// What the old bases remember.
    old: FxHashMap<IdRef, Base>,
    new: NewBases,
}

fn collection_children(main: &Main, collection: IdRef) -> impl Iterator<Item = IdRef> {
    let data = main.id(collection).map(|id| &id.data);
    let list = data.and_then(|d| Some((d, d.own::<dna::Collection>()?.children)));
    list.into_iter()
        .flat_map(|(d, list)| d.list::<dna::CollectionChild>(list))
        .filter_map(|(_, c)| main.find(c.collection))
}

/// The objects directly in a collection.
pub fn collection_objects(main: &Main, collection: IdRef) -> impl Iterator<Item = IdRef> {
    let data = main.id(collection).map(|id| &id.data);
    let list = data.and_then(|d| Some((d, d.own::<dna::Collection>()?.gobject)));
    list.into_iter().flat_map(|(d, list)| d.list::<dna::CollectionObject>(list)).filter_map(|(_, c)| main.find(c.ob))
}

/// The tree of layer collections as the scene has it.
fn read_tree(main: &Main, scene: IdRef, list: dna::ListBase, depth: usize) -> Vec<(Option<IdRef>, LayerCollection)> {
    let Some(data) = main.id(scene).map(|id| &id.data).filter(|_| depth < 256) else { return Vec::new() };
    data.list::<dna::LayerCollection>(list)
        .map(|(addr, lc)| {
            let collection = main.find(lc.collection);
            let children = read_tree(main, scene, lc.layer_collections, depth + 1);
            let children = children.into_iter().map(|(_, c)| c).collect();
            let lc = LayerCollection {
                addr,
                collection: collection.unwrap_or(IdRef(u32::MAX)),
                flag: i32::from(lc.flag),
                runtime_flag: 0,
                local_collections_bits: lc.local_collections_bits,
                children,
            };
            (collection, lc)
        })
        .collect()
}

/// `BKE_base_eval_flags`: the flags of a base with its object's own restrictions.
pub fn base_eval_flags(base: &mut Base, visibility_flag: i32) {
    base.flag &= !BASE_COLLECTION_FLAGS;
    base.flag |= base.flag_from_collection & BASE_COLLECTION_FLAGS;
    if visibility_flag & OB_HIDE_VIEWPORT != 0 {
        base.flag &= !BASE_ENABLED_VIEWPORT;
    }
    if visibility_flag & OB_HIDE_RENDER != 0 {
        base.flag &= !BASE_ENABLED_RENDER;
    }
    if visibility_flag & OB_HIDE_SELECT != 0 {
        base.flag &= !BASE_SELECTABLE;
    }
    // Enabled in the viewport and not hidden there.
    if base.flag & BASE_ENABLED_VIEWPORT == 0 || base.flag & BASE_HIDDEN != 0 {
        base.flag &= !(BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT
            | BASE_ENABLED_AND_VISIBLE_IN_DEFAULT_VIEWPORT
            | BASE_SELECTABLE);
    }
    // What can't be selected isn't.
    if base.flag & BASE_SELECTABLE == 0 {
        base.flag &= !BASE_SELECTED;
    }
}

/// `BKE_layer_collection_sync`: the layer's collections and bases after the scene's collections.
/// `known` is what the layer was before, when it was brought up to date once; otherwise the file's
/// bases are asked for what they remember.
#[must_use]
pub fn layer_collection_sync(main: &Main, scene: IdRef, view_layer: Ptr, known: Option<&LayerBases>) -> LayerBases {
    let Some((data, sc)) = main.id(scene).and_then(|id| Some((&id.data, id.data.own::<dna::Scene>()?))) else {
        return LayerBases::default();
    };
    let Some(layer) = data.one::<ViewLayer>(view_layer) else { return LayerBases::default() };
    let Some(master) = main.find(sc.master_collection) else { return LayerBases::default() };

    let mut active = None;
    let mut old = FxHashMap::default();
    match known {
        Some(known) => {
            active = known.active;
            old.extend(known.bases.iter().map(|b| (b.object, *b)));
        }
        None => {
            for (addr, b) in data.list::<dna::Base>(layer.object_bases) {
                let Some(object) = main.find(b.object) else { continue };
                if addr == layer.basact {
                    active = Some(object);
                }
                old.entry(object).or_insert(Base {
                    object,
                    flag: i32::from(b.flag),
                    flag_from_collection: i32::from(b.flag_from_collection),
                    local_view_bits: b.local_view_bits,
                    local_collections_bits: b.local_collections_bits,
                });
            }
        }
    }
    for base in old.values_mut() {
        base.flag &= !BASE_COLLECTION_FLAGS;
        base.flag_from_collection &= !BASE_COLLECTION_FLAGS;
    }

    let mut first = read_tree(main, scene, layer.layer_collections, 0);
    // Layers of 2.80's first files have the scene's collections at the first level
    // (`BKE_layer_collection_doversion_2_80`).
    if first.len() != 1 || first.first().is_some_and(|(c, _)| *c != Some(master)) {
        let mut lc = new_layer_collection(master);
        lc.children = first.into_iter().map(|(_, c)| c).collect();
        first = vec![(Some(master), lc)];
    }
    let mut sync = SyncState {
        main,
        tree: Vec::new(),
        new: NewBases {
            bases: Vec::with_capacity(old.len()),
            order: Vec::with_capacity(old.len()),
            next: 0,
            by_object: FxHashMap::default(),
            last: 0,
        },
        old,
    };
    let Some((_, first)) = first.pop() else { return LayerBases::default() };
    sync.add_tree(first, None);
    let top = sync.sync(0, 0, 0, 0, u16::MAX);

    let NewBases { bases, order, .. } = sync.new;
    let mut bases: Vec<(u32, Base)> = order.into_iter().zip(bases).collect();
    bases.sort_by_key(|(order, _)| *order);
    let mut bases: Vec<Base> = bases.into_iter().map(|(_, b)| b).collect();
    for base in &mut bases {
        let visibility = main.own::<dna::Object>(base.object).map_or(0, |ob| ob.visibility_flag);
        base_eval_flags(base, visibility);
    }
    let active = active.filter(|ob| bases.iter().any(|b| b.object == *ob));
    LayerBases { bases, collections: top.into_iter().collect(), active }
}

/// `layer_collection_add`.
fn new_layer_collection(collection: IdRef) -> LayerCollection {
    LayerCollection {
        addr: Ptr::NULL,
        collection,
        flag: 0,
        runtime_flag: 0,
        local_collections_bits: u16::MAX,
        children: Vec::new(),
    }
}

impl SyncState<'_> {
    /// `layer_collection_resync_create_recurse`.
    fn add_tree(&mut self, mut layer: LayerCollection, parent: Option<usize>) -> usize {
        let children = std::mem::take(&mut layer.children);
        let collection = self.main.id(layer.collection).map(|_| layer.collection);
        let is_usable = collection.is_some();
        let above = parent.and_then(|p| self.tree.get(p));
        let is_valid_as_child = is_usable
            && match (parent, above) {
                (Some(_), Some(above)) => {
                    above.collection.is_some_and(|p| collection_children(self.main, p).any(|c| Some(c) == collection))
                }
                _ => true,
            };
        let is_used = is_valid_as_child && above.is_none_or(|above| above.is_used);
        let i = self.tree.len();
        let children_of = Vec::with_capacity(children.len());
        self.tree.push(Resync {
            layer,
            collection,
            parent,
            children: children_of,
            is_usable,
            is_valid_as_child,
            is_used,
        });
        for child in children {
            let c = self.add_tree(child, Some(i));
            if let Some(r) = self.tree.get_mut(i) {
                r.children.push(c);
            }
        }
        i
    }

    /// `layer_collection_resync_find`: the old layer collection to use for a child: the one that is
    /// there, or one near it that has lost its place, the children first, then up the tree.
    fn find(&self, from: usize, child: IdRef) -> Option<usize> {
        let mut root = from;
        let mut queue = VecDeque::from([from]);
        while let Some(i) = queue.pop_front() {
            let r = self.tree.get(i)?;
            if r.collection == Some(child) && (r.parent == Some(from) || (!r.is_used && !r.is_valid_as_child)) {
                return Some(i);
            }
            queue.extend(&r.children);
            if queue.is_empty()
                && let Some(up) = self.tree.get(root).and_then(|r| r.parent)
            {
                queue.extend(self.tree.get(up)?.children.iter().filter(|s| **s != root));
                root = up;
            }
        }
        None
    }

    /// `layer_collection_sync`: the layer collection with the ones below it, the bases on the way.
    fn sync(
        &mut self,
        at: usize,
        parent_flag: i32,
        collection_restrict: i32,
        layer_restrict: i32,
        local_collections_bits: u16,
    ) -> Option<LayerCollection> {
        let collection = self.tree.get(at)?.collection?;
        let mut children = Vec::new();
        for child in collection_children(self.main, collection).collect::<Vec<_>>() {
            let c = match self.find(at, child) {
                Some(c) => {
                    if let Some(r) = self.tree.get_mut(c) {
                        r.is_used = true;
                    }
                    c
                }
                None => {
                    let mut layer = new_layer_collection(child);
                    layer.flag = parent_flag;
                    self.tree.push(Resync {
                        layer,
                        collection: Some(child),
                        parent: Some(at),
                        children: Vec::new(),
                        is_usable: true,
                        is_valid_as_child: true,
                        is_used: true,
                    });
                    let c = self.tree.len() - 1;
                    if let Some(r) = self.tree.get_mut(at) {
                        r.children.push(c);
                    }
                    c
                }
            };
            let Some(r) = self.tree.get(c).filter(|r| r.is_usable) else { continue };
            let (flag, bits) = (r.layer.flag, local_collections_bits & r.layer.local_collections_bits);
            let child_flag = self.main.own::<dna::Collection>(child).map_or(0, |c| i32::from(c.flag));
            let (mut child_restrict, mut child_layer_restrict) = (collection_restrict, layer_restrict);
            if child_flag & COLLECTION_IS_MASTER == 0 {
                child_restrict |= child_flag;
                child_layer_restrict |= flag;
            }
            let Some(mut layer) = self.sync(c, flag, child_restrict, child_layer_restrict, bits) else { continue };
            layer.runtime_flag = 0;
            if flag & LAYER_COLLECTION_EXCLUDE == 0 {
                if child_restrict & COLLECTION_HIDE_VIEWPORT != 0 {
                    layer.runtime_flag |= LAYER_COLLECTION_HIDE_VIEWPORT;
                } else if child_layer_restrict & LAYER_COLLECTION_HIDE == 0 {
                    layer.runtime_flag |= LAYER_COLLECTION_VISIBLE_VIEW_LAYER;
                }
            }
            children.push(layer);
        }
        let mut layer = self.tree.get(at)?.layer.clone();
        layer.children = children;
        self.objects(&mut layer, collection_restrict, layer_restrict, local_collections_bits);
        Some(layer)
    }

    /// `layer_collection_objects_sync`.
    fn objects(&mut self, layer: &mut LayerCollection, collection_restrict: i32, layer_restrict: i32, bits: u16) {
        if layer.flag & LAYER_COLLECTION_EXCLUDE != 0 {
            return;
        }
        for object in collection_objects(self.main, layer.collection) {
            let new = &mut self.new;
            let at = match new.by_object.get(&object) {
                Some(&at) => {
                    // The first and the last one stay where they are.
                    if at != 0 && at != new.last {
                        if let Some(o) = new.order.get_mut(at) {
                            *o = new.next;
                        }
                        new.next += 1;
                        new.last = at;
                    }
                    at
                }
                None => {
                    let at = new.bases.len();
                    // `object_base_new`.
                    let selected = || {
                        let runtime = self.main.id(object).and_then(|id| id.runtime.as_deref());
                        runtime.map_or(0, |r| r.base_flag & BASE_SELECTED)
                    };
                    new.bases.push(self.old.get(&object).copied().unwrap_or_else(|| Base {
                        object,
                        flag: selected(),
                        flag_from_collection: 0,
                        local_view_bits: u16::MAX,
                        local_collections_bits: bits,
                    }));
                    new.order.push(new.next);
                    new.next += 1;
                    new.by_object.insert(object, at);
                    new.last = at;
                    at
                }
            };
            let Some(base) = new.bases.get_mut(at) else { continue };
            let flag = &mut base.flag_from_collection;
            if collection_restrict & COLLECTION_HIDE_VIEWPORT == 0 {
                *flag |= BASE_ENABLED_VIEWPORT | BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT;
                if layer_restrict & LAYER_COLLECTION_HIDE == 0 {
                    *flag |= BASE_ENABLED_AND_VISIBLE_IN_DEFAULT_VIEWPORT;
                }
                if collection_restrict & COLLECTION_HIDE_SELECT == 0 {
                    *flag |= BASE_SELECTABLE;
                }
            }
            if collection_restrict & COLLECTION_HIDE_RENDER == 0 {
                *flag |= BASE_ENABLED_RENDER;
            }
            if layer.flag & LAYER_COLLECTION_HOLDOUT != 0 {
                *flag |= BASE_HOLDOUT;
            }
            if layer.flag & LAYER_COLLECTION_INDIRECT_ONLY != 0 {
                *flag |= BASE_INDIRECT_ONLY;
            }
            layer.runtime_flag |= LAYER_COLLECTION_HAS_OBJECTS;
        }
    }
}
