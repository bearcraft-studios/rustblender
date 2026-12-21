// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! What the Outliner's restriction switches do on top of their own value: shift sets the children
//! (objects) or what is inside (collections), ctrl isolates a collection.
//!
//! Ported from space_outliner/outliner_draw.cc 260-735 (v5.3.1): the functions the switches carry
//! as `UI_but_func_set` (`outliner__object_set_flag_recursive_fn` and the others), which run after
//! the button's value was applied and its RNA update ran; the original keeps the pointer and the
//! property's name in the button (`poin`, `poin2`), here a [`Callback`].
//!
//! What they need of Blender's kernel is next to them, working on the file's data until
//! blenkernel does: `BKE_object_is_child_recursive`, `BKE_view_layer_base_find`,
//! `BKE_collection_has_collection`, `BKE_layer_collection_has_layer_collection` and the first of a
//! collection's parents.
//!
//! Not ported: `animrig::autokeyframe_property` for data that has animation (it answers in the
//! `missing` list given), the functions of bones and Grease Pencil layers
//! (`restrictbutton_bone_visibility_fn` and the like), whose lines the tree doesn't have yet, the switches of the Scenes display (it isn't drawn here yet; its
//! functions are all here).

use dna::{Base, Collection, CollectionChild, CollectionObject, LayerCollection, Object, Ptr, Scene, ViewLayer};
use rna::{Data, DataPtr, PointerRna, PropId, Res, Rna, RnaData, RnaError, UpdateEvent};
use std::collections::{HashMap, HashSet};
use std::mem::offset_of;
use windowmanager::event_types::{KM_CTRL, KM_SHIFT};

/// `ID_RECALC_SYNC_TO_EVAL`, `ID_RECALC_BASE_FLAGS`.
const ID_RECALC_SYNC_TO_EVAL: i32 = 1 << 13;
const ID_RECALC_BASE_FLAGS: i32 = 1 << 10;
/// `LAYER_COLLECTION_EXCLUDE`, `COLLECTION_IS_MASTER`.
const LAYER_COLLECTION_EXCLUDE: i16 = 1 << 4;
const COLLECTION_IS_MASTER: u8 = 1 << 5;

/// Which of the functions a button carries.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Func {
    /// `outliner__object_set_flag_recursive_fn`: `poin` is the object.
    Object,
    /// `outliner__base_set_flag_recursive_fn`: `poin` is the base.
    Base,
    /// `view_layer__layer_collection_set_flag_recursive_fn`: `poin` is the layer collection.
    ViewLayerLayerCollection,
    /// `view_layer__collection_set_flag_recursive_fn`: `poin` is the layer collection.
    ViewLayerCollection,
    /// `scenes__collection_set_flag_recursive_fn`: `poin` is the collection.
    ScenesCollection,
}

/// A button's function with what it was set with (`UI_but_func_set (but, func, poin, poin2)`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Callback {
    pub func: Func,
    pub poin: DataPtr,
    /// `poin2`: the property's name.
    pub propname: &'static str,
}

impl Callback {
    /// Runs it. `modifier` is the window's event state (`win->runtime->eventstate->modifier`).
    /// What is left out is added to `missing`.
    pub fn call(&self, r: &mut Rna, modifier: u8, missing: &mut Vec<&'static str>) -> Res<()> {
        let c = Cx::new(r, modifier)?;
        match self.func {
            Func::Object => object_set_flag_recursive_fn(r, &c, None, Some(self.poin), self.propname, missing),
            Func::Base => object_set_flag_recursive_fn(r, &c, Some(self.poin), None, self.propname, missing),
            Func::ViewLayerLayerCollection => {
                collection_set_flag_recursive_fn(r, &c, Some(self.poin), None, self.propname)
            }
            Func::ViewLayerCollection => {
                let collection = collection_of(r, self.poin)?;
                collection_set_flag_recursive_fn(r, &c, Some(self.poin), Some(collection), self.propname)
            }
            Func::ScenesCollection => collection_set_flag_recursive_fn(r, &c, None, Some(self.poin), self.propname),
        }
    }
}

/// What `CTX_data_scene`, `CTX_data_view_layer` and the window's event state give.
struct Cx {
    scene: DataPtr,
    view_layer: DataPtr,
    modifier: u8,
    /// The view layer's bases by their object (`ViewLayer::object_bases_hash`).
    bases: HashMap<Ptr, DataPtr>,
}

impl Cx {
    fn new(r: &Rna, modifier: u8) -> Res<Cx> {
        let c = r.context.ok_or(RnaError::NoData)?;
        let (scene, view_layer) = (c.scene.ok_or(RnaError::NoData)?, c.view_layer.ok_or(RnaError::NoData)?);
        let mut bases = HashMap::new();
        // Without ctrl and shift the functions do nothing.
        if modifier & (KM_CTRL | KM_SHIFT) != 0 {
            let main = r.main()?;
            for base in links(main, view_layer.offset(offset_of!(ViewLayer, object_bases)))? {
                bases.entry(main.dna::<Base>(base)?.object).or_insert(base);
            }
        }
        Ok(Cx { scene, view_layer, modifier, bases })
    }
}

// The kernel's functions, on the file's data.

/// The structs of the list that starts at `list`.
fn links(main: &dyn RnaData, list: DataPtr) -> Res<Vec<DataPtr>> {
    let mut out = Vec::new();
    let mut at = main.follow(list)?;
    while let Some(l) = at {
        // A broken file may go in circles.
        if out.len() > 1_000_000 {
            break;
        }
        out.push(l);
        at = main.follow(l)?;
    }
    Ok(out)
}

/// `LayerCollection::collection`.
fn collection_of(r: &Rna, layer_collection: DataPtr) -> Res<DataPtr> {
    r.main()?.follow(layer_collection.offset(offset_of!(LayerCollection, collection)))?.ok_or(RnaError::NoData)
}

/// The layer collections in a layer collection (`LayerCollection::layer_collections`).
fn layer_collections_of(r: &Rna, layer_collection: DataPtr) -> Res<Vec<DataPtr>> {
    links(r.main()?, layer_collection.offset(offset_of!(LayerCollection, layer_collections)))
}

fn layer_collection_flag(r: &Rna, layer_collection: DataPtr) -> Res<i16> {
    Ok(r.main()?.dna::<LayerCollection>(layer_collection)?.flag)
}

fn collection_flag(r: &Rna, collection: DataPtr) -> Res<u8> {
    Ok(r.main()?.dna::<Collection>(collection)?.flag)
}

/// `BKE_object_is_child_recursive`.
fn object_is_child_recursive(r: &Rna, ob_parent: DataPtr, ob_child: DataPtr) -> Res<bool> {
    let main = r.main()?;
    let mut at = ob_child;
    // The chain may go in circles in a broken file.
    for _ in 0..100_000 {
        let Some(parent) = main.follow(at.offset(offset_of!(Object, parent)))? else { return Ok(false) };
        if parent.addr == ob_parent.addr {
            return Ok(true);
        }
        at = parent;
    }
    Ok(false)
}

/// `BKE_view_layer_base_find`: the view layer is synced here, as nothing in these functions tags
/// it out of sync before the program's update.
fn view_layer_base_find(c: &Cx, ob: DataPtr) -> Option<DataPtr> {
    c.bases.get(&ob.addr).copied()
}

/// `BKE_collection_has_collection`: whether `collection` is a child of `parent`, however deep.
fn collection_has_collection(r: &Rna, parent: DataPtr, collection: DataPtr) -> Res<bool> {
    let main = r.main()?;
    for child in links(main, parent.offset(offset_of!(Collection, children)))? {
        let Some(c) = main.follow(child.offset(offset_of!(CollectionChild, collection)))? else { continue };
        if c.addr == collection.addr || collection_has_collection(r, c, collection)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `BKE_layer_collection_has_layer_collection`.
fn layer_collection_has_layer_collection(r: &Rna, lc_parent: DataPtr, lc_child: DataPtr) -> Res<bool> {
    if lc_parent.addr == lc_child.addr {
        return Ok(true);
    }
    for lc_iter in layer_collections_of(r, lc_parent)? {
        if layer_collection_has_layer_collection(r, lc_iter, lc_child)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `child->runtime->parents.first()`: the first collection that took it as a child when
/// `BKE_main_collections_parent_relations_rebuild` went through the scenes' own collections and
/// then the rest.
fn first_parent(r: &Rna, child: DataPtr) -> Res<Option<DataPtr>> {
    fn visit(r: &Rna, of: DataPtr, child: DataPtr, seen: &mut HashSet<u64>) -> Res<Option<DataPtr>> {
        if !seen.insert(of.addr.0) {
            return Ok(None);
        }
        let main = r.main()?;
        let mut children = Vec::new();
        for c in links(main, of.offset(offset_of!(Collection, children)))? {
            children.extend(main.follow(c.offset(offset_of!(CollectionChild, collection)))?);
        }
        // `BKE_collection_parent_relations_rebuild` adds `of` to each child, then the recursion.
        if children.iter().any(|c| c.addr == child.addr) {
            return Ok(Some(of));
        }
        for c in children {
            if let Some(p) = visit(r, c, child, seen)? {
                return Ok(Some(p));
            }
        }
        Ok(None)
    }
    let main = r.main()?;
    let mut roots = Vec::new();
    for scene in main.ids(*b"SC") {
        roots.extend(main.follow(scene.offset(offset_of!(Scene, master_collection)))?);
    }
    roots.extend(main.ids(*b"GR"));
    let mut seen = HashSet::new();
    for root in roots {
        if let Some(p) = visit(r, root, child, &mut seen)? {
            return Ok(Some(p));
        }
    }
    Ok(None)
}

// RNA.

fn struct_of(r: &Rna, name: &str) -> Res<rna::StructId> {
    r.brna.struct_find(name).ok_or(RnaError::WrongType)
}

/// `RNA_struct_type_find_property`.
fn find_prop(r: &Rna, struct_name: &str, propname: &str) -> Res<Option<PropId>> {
    Ok(r.brna.struct_find_property(struct_of(r, struct_name)?, propname))
}

/// `outliner_layer_or_collection_pointer_create`.
fn layer_or_collection_pointer_create(
    r: &Rna,
    scene: DataPtr,
    layer_collection: Option<DataPtr>,
    collection: Option<DataPtr>,
) -> Res<PointerRna> {
    match collection {
        Some(c) => r.id_pointer_create(c),
        None => {
            let at = layer_collection.ok_or(RnaError::NoData)?;
            r.pointer_create(Some(scene), struct_of(r, "LayerCollection")?, Data::Dna(at))
        }
    }
}

/// `outliner_base_or_object_pointer_create`.
fn base_or_object_pointer_create(r: &Rna, c: &Cx, collection: Option<DataPtr>, ob: DataPtr) -> Res<PointerRna> {
    if collection.is_some() {
        return r.id_pointer_create(ob);
    }
    let base = view_layer_base_find(c, ob).ok_or(RnaError::NoData)?;
    r.pointer_create(Some(c.scene), struct_of(r, "ObjectBase")?, Data::Dna(base))
}

/// The part of `animrig::autokeyframe_property` (with `only_if_property_keyed`) that doesn't need
/// the animation system: data without animation data has no F-curve for the property, which ends
/// it. For the rest it says what is left out.
fn autokeyframe_property(r: &Rna, ptr: &PointerRna, missing: &mut Vec<&'static str>) -> Res<()> {
    let Some(id) = ptr.owner_id else { return Ok(()) };
    let main = r.main()?;
    let adt = main.dna::<dna::IdAdtTemplate>(id).map(|t| t.adt).ok();
    if adt.is_some_and(|a| !a.is_null()) && !missing.contains(&"autokeyframe_property (data with animation)") {
        missing.push("autokeyframe_property (data with animation)");
    }
    Ok(())
}

/// `outliner_object_set_flag_recursive_fn`.
fn object_set_flag_recursive_fn(
    r: &mut Rna,
    c: &Cx,
    base: Option<DataPtr>,
    ob: Option<DataPtr>,
    propname: &str,
    missing: &mut Vec<&'static str>,
) -> Res<()> {
    let extend = c.modifier & KM_SHIFT != 0;
    if !extend {
        return Ok(());
    }
    // A pointer to either an Object or a Base.
    let (id, struct_name, data) = match (ob, base) {
        (Some(ob), _) => (ob, "Object", ob),
        (None, Some(base)) => (c.scene, "ObjectBase", base),
        (None, None) => return Err(RnaError::NoData),
    };
    let ptr = r.pointer_create(Some(id), struct_of(r, struct_name)?, Data::Dna(data))?;
    let prop = find_prop(r, struct_name, propname)?.ok_or(RnaError::WrongType)?;
    let value = r.boolean_get(&ptr, prop)?;

    let ob_parent = match ob {
        Some(ob) => ob,
        None => r.main()?.follow(data.offset(offset_of!(Base, object)))?.ok_or(RnaError::NoData)?,
    };
    for ob_iter in r.main()?.ids(*b"OB") {
        if !object_is_child_recursive(r, ob_parent, ob_iter)? {
            continue;
        }
        let ptr = if ob.is_some() {
            r.id_tag_update(ob_iter, ID_RECALC_SYNC_TO_EVAL);
            r.id_pointer_create(ob_iter)?
        } else {
            // `BKE_view_layer_synced_ensure`, then: "Child can be in a collection excluded from
            // view-layer."
            let Some(base_iter) = view_layer_base_find(c, ob_iter) else { continue };
            r.pointer_create(Some(c.scene), struct_of(r, "ObjectBase")?, Data::Dna(base_iter))?
        };
        r.boolean_set(&ptr, prop, value)?;
        autokeyframe_property(r, &ptr, missing)?;
    }

    // "We don't call RNA_property_update() due to performance, so we batch update them."
    if ob.is_some() {
        r.events.push(UpdateEvent::MainCollectionSync { remap: true });
        r.relations_tag_update();
    } else {
        r.events.push(UpdateEvent::ViewLayerNeedResync { view_layer: c.view_layer });
        r.id_tag_update(c.scene, ID_RECALC_BASE_FLAGS);
    }
    Ok(())
}

/// `outliner_collection_set_flag_recursive`: "Collection is only valid when we want to change the
/// collection data, otherwise we get it from layer collection."
fn collection_set_flag_recursive(
    r: &mut Rna,
    c: &Cx,
    layer_collection: Option<DataPtr>,
    collection: Option<DataPtr>,
    layer_or_collection_prop: PropId,
    base_or_object_prop: Option<PropId>,
    value: bool,
) -> Res<()> {
    // The original's recursion over a collection's children, for when there is no layer
    // collection, is behind this return and never runs.
    let Some(layer_collection) = layer_collection else { return Ok(()) };

    let ptr = layer_or_collection_pointer_create(r, c.scene, Some(layer_collection), collection)?;
    if !r.property_editable(&ptr, layer_or_collection_prop)? {
        return Ok(());
    }
    r.boolean_set(&ptr, layer_or_collection_prop, value)?;

    // Set the same flag for the nested objects as well.
    if let Some(prop) = base_or_object_prop
        && layer_collection_flag(r, layer_collection)? & LAYER_COLLECTION_EXCLUDE == 0
    {
        // "We can't use BKE_collection_object_cache_get() otherwise we would not take collection
        // exclusion into account."
        let own = collection_of(r, layer_collection)?;
        for cob in links(r.main()?, own.offset(offset_of!(Collection, gobject)))? {
            let Some(ob) = r.main()?.follow(cob.offset(offset_of!(CollectionObject, ob)))? else { continue };
            let ptr = base_or_object_pointer_create(r, c, collection, ob)?;
            if !r.property_editable(&ptr, prop)? {
                continue;
            }
            r.boolean_set(&ptr, prop, value)?;
            if collection.is_some() {
                r.id_tag_update(ob, ID_RECALC_SYNC_TO_EVAL);
            }
        }
    }

    // Keep going recursively.
    for iter in layer_collections_of(r, layer_collection)? {
        let child = match collection {
            Some(_) => Some(collection_of(r, iter)?),
            None => None,
        };
        collection_set_flag_recursive(r, c, Some(iter), child, layer_or_collection_prop, base_or_object_prop, value)?;
    }

    if let Some(collection) = collection {
        r.id_tag_update(collection, ID_RECALC_SYNC_TO_EVAL);
    }
    Ok(())
}

/// `outliner_collection_is_isolated`: "A collection is isolated if all its parents and children are
/// 'visible'. All the other collections must be 'invisible'."
#[allow(clippy::too_many_arguments)]
fn collection_is_isolated(
    r: &Rna,
    c: &Cx,
    layer_collection_cmp: Option<DataPtr>,
    collection_cmp: Option<DataPtr>,
    value_cmp: bool,
    layer_or_collection_prop: PropId,
    layer_collection: Option<DataPtr>,
    collection: Option<DataPtr>,
) -> Res<bool> {
    let ptr = layer_or_collection_pointer_create(r, c.scene, layer_collection, collection)?;
    let value = r.boolean_get(&ptr, layer_or_collection_prop)?;
    let collection_ensure = match (collection, layer_collection) {
        (Some(own), _) => own,
        (None, Some(lc)) => collection_of(r, lc)?,
        (None, None) => return Err(RnaError::NoData),
    };
    let collection_ensure_cmp = match (collection_cmp, layer_collection_cmp) {
        (Some(own), _) => own,
        (None, Some(lc)) => collection_of(r, lc)?,
        (None, None) => return Err(RnaError::NoData),
    };

    // "Exclude linked collections, otherwise toggling property won't reset the visibility for
    // editable collections, see: #130579."
    if !r.property_editable(&ptr, layer_or_collection_prop)? {
        return Ok(true);
    }

    if collection_flag(r, collection_ensure)? & COLLECTION_IS_MASTER != 0
        || collection_ensure.addr == collection_ensure_cmp.addr
    {
        // The scene's own collection and the one asked about may be either.
    } else if collection_has_collection(r, collection_ensure, collection_ensure_cmp)?
        || collection_has_collection(r, collection_ensure_cmp, collection_ensure)?
    {
        // "This collection is either a parent or a child of the collection. We expect it to be set
        // 'visible' already."
        if value != value_cmp {
            return Ok(false);
        }
    } else if value == value_cmp {
        // "This collection is neither a parent nor a child of the collection. We expect it to be
        // 'invisible'."
        return Ok(false);
    }

    // Keep going recursively.
    if let Some(lc) = layer_collection {
        for iter in layer_collections_of(r, lc)? {
            if layer_collection_flag(r, iter)? & LAYER_COLLECTION_EXCLUDE != 0 {
                continue;
            }
            let child = match collection {
                Some(_) => Some(collection_of(r, iter)?),
                None => None,
            };
            let isolated = collection_is_isolated(
                r,
                c,
                layer_collection_cmp,
                collection_cmp,
                value_cmp,
                layer_or_collection_prop,
                Some(iter),
                child,
            )?;
            if !isolated {
                return Ok(false);
            }
        }
    } else if let Some(collection) = collection {
        let main = r.main()?;
        for child in links(main, collection.offset(offset_of!(Collection, children)))? {
            let Some(child) = main.follow(child.offset(offset_of!(CollectionChild, collection)))? else { continue };
            let isolated = collection_is_isolated(
                r,
                c,
                layer_collection_cmp,
                collection_cmp,
                value_cmp,
                layer_or_collection_prop,
                None,
                Some(child),
            )?;
            if !isolated {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// `outliner_collection_isolate_flag`.
fn collection_isolate_flag(
    r: &mut Rna,
    c: &Cx,
    layer_collection: Option<DataPtr>,
    collection: Option<DataPtr>,
    layer_or_collection_prop: PropId,
    propname: &str,
    value: bool,
) -> Res<()> {
    let is_hide = propname.contains("hide_") || propname == "exclude";

    let top_layer_collection = match layer_collection {
        Some(_) => r.main()?.follow(c.view_layer.offset(offset_of!(ViewLayer, layer_collections)))?,
        None => None,
    };
    let top_collection = match collection {
        Some(_) => r.main()?.follow(c.scene.offset(offset_of!(Scene, master_collection)))?,
        None => None,
    };

    let mut was_isolated = value == is_hide;
    was_isolated &= collection_is_isolated(
        r,
        c,
        layer_collection,
        collection,
        !is_hide,
        layer_or_collection_prop,
        top_layer_collection,
        top_collection,
    )?;

    if was_isolated {
        let default_value = r.boolean_get_default(&PointerRna::default(), layer_or_collection_prop)?;
        // "Make every collection go back to its default 'visibility' state."
        return collection_set_flag_recursive(
            r,
            c,
            top_layer_collection,
            top_collection,
            layer_or_collection_prop,
            None,
            default_value,
        );
    }

    // "Make every collection 'invisible'."
    collection_set_flag_recursive(r, c, top_layer_collection, top_collection, layer_or_collection_prop, None, is_hide)?;

    // "Make this collection and its children collections the only 'visible'."
    collection_set_flag_recursive(r, c, layer_collection, collection, layer_or_collection_prop, None, !is_hide)?;

    // "Make this collection direct parents also 'visible'."
    if let Some(layer_collection) = layer_collection {
        let top = top_layer_collection.ok_or(RnaError::NoData)?;
        let mut lc_parent = layer_collection;
        for lc_iter in layer_collections_of(r, top)? {
            if layer_collection_has_layer_collection(r, lc_iter, layer_collection)? {
                lc_parent = lc_iter;
                break;
            }
        }
        while lc_parent.addr != layer_collection.addr {
            let own = match collection {
                Some(_) => Some(collection_of(r, lc_parent)?),
                None => None,
            };
            let ptr = layer_or_collection_pointer_create(r, c.scene, Some(lc_parent), own)?;
            r.boolean_set(&ptr, layer_or_collection_prop, !is_hide)?;

            for lc_iter in layer_collections_of(r, lc_parent)? {
                if layer_collection_has_layer_collection(r, lc_iter, layer_collection)? {
                    lc_parent = lc_iter;
                    break;
                }
            }
        }
    } else if let Some(mut child) = collection {
        while let Some(parent) = first_parent(r, child)? {
            if collection_flag(r, parent)? & COLLECTION_IS_MASTER != 0 {
                break;
            }
            let ptr = r.id_pointer_create(parent)?;
            r.boolean_set(&ptr, layer_or_collection_prop, !is_hide)?;
            child = parent;
        }
    }
    Ok(())
}

/// `outliner_collection_set_flag_recursive_fn`.
fn collection_set_flag_recursive_fn(
    r: &mut Rna,
    c: &Cx,
    layer_collection: Option<DataPtr>,
    collection: Option<DataPtr>,
    propname: &str,
) -> Res<()> {
    let do_isolate = c.modifier & KM_CTRL != 0;
    let extend = c.modifier & KM_SHIFT != 0;
    if !(do_isolate || extend) {
        return Ok(());
    }

    // A pointer for either a Collection or a LayerCollection.
    let struct_name = if collection.is_some() { "Collection" } else { "LayerCollection" };
    let ptr = layer_or_collection_pointer_create(r, c.scene, layer_collection, collection)?;
    let layer_or_collection_prop = find_prop(r, struct_name, propname)?.ok_or(RnaError::WrongType)?;
    let value = r.boolean_get(&ptr, layer_or_collection_prop)?;

    let mut base_or_object_prop = None;
    if layer_collection.is_some() {
        // "If we are toggling Layer collections we still want to change the properties of the base
        // or the objects. If we have a matching property, toggle it as well, it can be nullptr."
        let struct_name = if collection.is_some() { "Object" } else { "ObjectBase" };
        base_or_object_prop = find_prop(r, struct_name, propname)?;
    }

    if extend {
        collection_set_flag_recursive(
            r,
            c,
            layer_collection,
            collection,
            layer_or_collection_prop,
            base_or_object_prop,
            value,
        )?;
    } else {
        collection_isolate_flag(r, c, layer_collection, collection, layer_or_collection_prop, propname, value)?;
    }

    // "We don't call RNA_property_update() due to performance, so we batch update them."
    r.events.push(UpdateEvent::MainCollectionSync { remap: true });
    r.relations_tag_update();
    Ok(())
}
