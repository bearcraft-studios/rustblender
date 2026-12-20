// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/collection.cc (v5.3.1):
// `collection_object_cache_fill`.

//! The objects in a collection and the ones below it.

use crate::bmain::{IdRef, Main};
use crate::dna_enums::*;
use dna::{Collection, CollectionChild, CollectionObject};
use rustc_hash::FxHashMap;

/// An object of a collection, with where it can be seen (`BASE_ENABLED_VIEWPORT`,
/// `BASE_ENABLED_RENDER`): in a collection that isn't hidden there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollectionBase {
    pub object: IdRef,
    pub flag: i32,
}

struct Fill<'m> {
    main: &'m Main,
    bases: Vec<CollectionBase>,
    // The original looks through the whole list for every object.
    places: FxHashMap<IdRef, usize>,
}

impl Fill<'_> {
    fn fill(&mut self, collection: IdRef, parent_restrict: i32, with_instances: bool, depth: usize) {
        let main = self.main;
        // Collections can't hold themselves, but a damaged file can say so.
        let Some(data) = main.id(collection).map(|id| &id.data).filter(|_| depth < 256) else { return };
        let Some(c) = data.own::<Collection>() else { return };
        let restrict = i32::from(c.flag) | parent_restrict;
        for (_, cob) in data.list::<CollectionObject>(c.gobject) {
            let Some(object) = main.find(cob.ob) else { continue };
            let at = match self.places.get(&object) {
                Some(at) => *at,
                None => {
                    let at = self.bases.len();
                    self.places.insert(object, at);
                    self.bases.push(CollectionBase { object, flag: 0 });
                    if with_instances
                        && let Some(instanced) =
                            main.own::<dna::Object>(object).and_then(|ob| main.find(ob.instance_collection))
                    {
                        self.fill(instanced, restrict, with_instances, depth + 1);
                    }
                    at
                }
            };
            let Some(base) = self.bases.get_mut(at) else { continue };
            if restrict & COLLECTION_HIDE_VIEWPORT == 0 {
                base.flag |= BASE_ENABLED_VIEWPORT;
            }
            if restrict & COLLECTION_HIDE_RENDER == 0 {
                base.flag |= BASE_ENABLED_RENDER;
            }
        }
        for (_, child) in data.list::<CollectionChild>(c.children) {
            if let Some(child) = main.find(child.collection) {
                self.fill(child, restrict, with_instances, depth + 1);
            }
        }
    }
}

/// `BKE_collection_object_cache_get`: the objects in a collection and the ones below it, each once.
#[must_use]
pub fn collection_object_cache(main: &Main, collection: IdRef) -> Vec<CollectionBase> {
    let mut f = Fill { main, bases: Vec::new(), places: FxHashMap::default() };
    f.fill(collection, 0, false, 0);
    f.bases
}

/// `BKE_collection_object_cache_instanced_get`: with the objects of collections that objects in
/// them show instances of.
#[must_use]
pub fn collection_object_cache_instanced(main: &Main, collection: IdRef) -> Vec<CollectionBase> {
    let mut f = Fill { main, bases: Vec::new(), places: FxHashMap::default() };
    f.fill(collection, 0, true, 0);
    f.bases
}
