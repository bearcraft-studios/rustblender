// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/windowmanager/intern/wm_event_system.cc (wm_event_do_notifiers,
// wm_event_do_refresh_wm_and_depsgraph) and the parts of source/blender/blenkernel/intern/layer.cc
// that write to the view layer (BKE_layer_collection_sync, BKE_layer_collection_activate_parent),
// v5.3.1.

//! What follows a change: the updates RNA asked for ([`rna::UpdateEvent`]) act on the scene the
//! 3D view shows and on the view layers the interface reads.
//!
//! Blender has one Main. Here the interface's scripts read and write [`FileData`], and the depsgraph
//! evaluates a [`Main`] of its own with the same blocks at the same addresses. So a change is first
//! carried over ([`carry`]); then every event does what Blender's function of its name does, and the
//! bases and layer collections made again are written back ([`write_layers`]).
//!
//! What is drawn again is for the listeners ([`super::listen`]). Not ported: the tool system a
//! message about the active object refreshes, `VIEW_LAYER_HAS_EXPORT_COLLECTIONS`, the local
//! collections of 3D views (`BKE_layer_collection_local_sync_all`), and what `ED_update_for_newframe`
//! does besides the depsgraph (cameras bound to markers, movie clips).

use super::Program;
use blenkernel::bmain::{IdRef, Main};
use blenkernel::dna_enums::{COLLECTION_HIDE_VIEWPORT, LAYER_COLLECTION_EXCLUDE, LAYER_COLLECTION_HIDE};
use blenkernel::layer::{LayerBases, LayerCollection};
use depsgraph::{collection_sync_remap, id_tag_update};
use dna::{DnaStruct, ListBase, Ptr};
use editors::context::list_items;
use rna::{Change, ChangeKind, Data, DataPtr, FileData, PointerRna, RnaData, UpdateEvent};
use std::collections::{HashMap, HashSet};
use windowmanager::notifier::{NC_SCENE, NC_SCREEN, ND_FRAME, Notifier};

/// Takes over what was written to the interface's copy of the data.
pub(super) fn carry(main: &mut Main, changes: &[Change]) {
    for of_id in changes.chunk_by(|a, b| a.id == b.id) {
        let Some(id) = of_id.first().and_then(|c| main.find(c.id)) else { continue };
        main.edit_values(id, |data| {
            for c in of_id {
                match &c.what {
                    ChangeKind::Bytes(at, bytes) => {
                        let same = data.block(c.block).is_some_and(|b| b.sdna_index == c.sdna_index);
                        let there = data.bytes_at_mut(c.block).filter(|_| same);
                        match there.and_then(|b| b.get_mut(*at..at + bytes.len())) {
                            Some(d) => d.copy_from_slice(bytes),
                            None => log::warn!("a change of the block at {:#x} has no place in the scene", c.block.0),
                        }
                    }
                    ChangeKind::Added(bytes) => data.add_block(c.block, c.sdna_index, bytes),
                    ChangeKind::Freed => data.remove_block(c.block),
                    ChangeKind::Moved(_) => {}
                }
            }
        });
        for c in of_id {
            if let ChangeKind::Moved(before) = c.what {
                main.move_id(id, before.and_then(|b| main.find(b)));
            }
        }
        // The bases are kept apart from the scene's data.
        let of_layers = [dna::Base::SDNA_INDEX, dna::ViewLayer::SDNA_INDEX].map(|i| i as u32);
        if of_id.iter().any(|c| of_layers.contains(&c.sdna_index)) {
            let layers: Vec<Ptr> = blenkernel::layer::view_layers(main, id).map(|(at, _)| at).collect();
            for at in layers {
                main.view_layer_bases_written(at);
            }
        }
    }
}

/// The bases and layer collections of every view layer as `main` has them, written to the
/// interface's data where they differ.
pub(super) fn write_layers(data: &mut FileData, main: &Main) {
    let data: &mut dyn RnaData = data;
    for scene in data.ids(*b"SC") {
        let (Some(id), Ok(layers)) = (main.find(scene.addr), data.dna::<dna::Scene>(scene).map(|s| s.view_layers))
        else {
            continue;
        };
        for vl in list_items(data, scene, &layers) {
            if let Err(e) = write_layer(data, main, vl, &main.layer_bases(id, vl.addr)) {
                log::warn!("a view layer's bases: {e}");
            }
        }
    }
}

fn address(main: &Main, id: IdRef) -> Ptr {
    main.id(id).map_or(Ptr::NULL, |i| i.data.addr)
}

/// A list of the structs at `places`, whose own links are set by [`links`].
fn list_of(places: &[DataPtr]) -> ListBase {
    let end = |p: Option<&DataPtr>| p.map_or(Ptr::NULL, |p| p.addr);
    ListBase { first_: end(places.first()), last_: end(places.last()) }
}

/// The next and the previous one of the struct at `i` of a list.
fn links(places: &[DataPtr], i: usize) -> (Ptr, Ptr) {
    let at = |i: Option<usize>| i.and_then(|i| places.get(i)).map_or(Ptr::NULL, |p| p.addr);
    (at(Some(i + 1)), at(i.checked_sub(1)))
}

fn set<T: DnaStruct>(data: &mut dyn RnaData, at: DataPtr, value: &T) -> rna::Res<()> {
    if bytemuck::bytes_of(data.dna::<T>(at)?) != bytemuck::bytes_of(value) {
        *data.dna_mut::<T>(at)? = *value;
    }
    Ok(())
}

/// What `BKE_layer_collection_sync` leaves in a view layer.
fn write_layer(data: &mut dyn RnaData, main: &Main, vl: DataPtr, to: &LayerBases) -> rna::Res<()> {
    let mut layer = *data.dna::<dna::ViewLayer>(vl)?;
    let old = list_items(data, vl, &layer.object_bases);
    let mut known = HashMap::new();
    for b in &old {
        known.entry(data.dna::<dna::Base>(*b)?.object.0).or_insert(*b);
    }
    let mut places = Vec::with_capacity(to.bases.len());
    for b in &to.bases {
        let object = address(main, b.object);
        places.push(known.get(&object.0).copied().unwrap_or_else(|| {
            let new = dna::Base { object, ..bytemuck::Zeroable::zeroed() };
            data.alloc(vl, dna::Base::SDNA_INDEX, bytemuck::bytes_of(&new))
        }));
    }
    layer.basact = Ptr::NULL;
    for (i, (b, at)) in to.bases.iter().zip(&places).enumerate() {
        let mut d = *data.dna::<dna::Base>(*at)?;
        (d.next, d.prev) = links(&places, i);
        (d.flag, d.flag_from_collection) = (b.flag as i16, b.flag_from_collection as i16);
        (d.local_view_bits, d.local_collections_bits) = (b.local_view_bits, b.local_collections_bits);
        set(data, *at, &d)?;
        if to.active == Some(b.object) {
            layer.basact = at.addr;
        }
    }
    layer.object_bases = list_of(&places);
    let kept: HashSet<u32> = places.iter().map(|p| p.block).collect();
    for b in old.into_iter().filter(|b| !kept.contains(&b.block)) {
        data.free(b);
    }

    let mut old = Vec::new();
    let mut lists = vec![layer.layer_collections];
    while let Some(list) = lists.pop() {
        for lc in list_items(data, vl, &list) {
            lists.push(data.dna::<dna::LayerCollection>(lc)?.layer_collections);
            old.push(lc);
        }
    }
    let mut tree = Vec::new();
    layer.layer_collections = write_layer_collections(data, main, vl, &to.collections, &mut tree)?;
    for lc in old.into_iter().filter(|o| !tree.iter().any(|(at, _)| at == o)) {
        if layer.active_collection == lc.addr {
            layer.active_collection = Ptr::NULL;
        }
        data.free(lc);
    }
    // Always a valid active collection.
    let active = tree.iter().find(|(at, _)| at.addr == layer.active_collection).map(|(_, lc)| *lc);
    let active = match active {
        Some(lc) => {
            let parents = first_parents(main);
            let hidden = layer_collection_hidden(main, &tree, &parents, lc);
            if hidden { activate_parent(main, &tree, &parents, lc) } else { Some(lc) }
        }
        None => to.collections.first(),
    };
    let at = active.and_then(|a| tree.iter().find(|(_, lc)| std::ptr::eq(*lc, a)));
    layer.active_collection = at.map_or(Ptr::NULL, |(at, _)| at.addr);
    set(data, vl, &layer)
}

/// The layer collections of a view layer with where each is, a parent before its children.
type LayerTree<'a> = Vec<(DataPtr, &'a LayerCollection)>;

fn write_layer_collections<'a>(
    data: &mut dyn RnaData,
    main: &Main,
    vl: DataPtr,
    list: &'a [LayerCollection],
    tree: &mut LayerTree<'a>,
) -> rna::Res<ListBase> {
    let mut places = Vec::with_capacity(list.len());
    for lc in list {
        let there = if lc.addr.is_null() { None } else { data.find(vl, lc.addr) };
        let there = there.filter(|at| data.sdna_index(*at) == dna::LayerCollection::SDNA_INDEX);
        places.push(there.unwrap_or_else(|| {
            let new: dna::LayerCollection = bytemuck::Zeroable::zeroed();
            data.alloc(vl, dna::LayerCollection::SDNA_INDEX, bytemuck::bytes_of(&new))
        }));
    }
    for (i, (lc, at)) in list.iter().zip(&places).enumerate() {
        tree.push((*at, lc));
        let children = write_layer_collections(data, main, vl, &lc.children, tree)?;
        let mut d = *data.dna::<dna::LayerCollection>(*at)?;
        (d.next, d.prev) = links(&places, i);
        d.collection = address(main, lc.collection);
        (d.flag, d.runtime_flag) = (lc.flag as i16, lc.runtime_flag as i16);
        d.local_collections_bits = lc.local_collections_bits;
        d.layer_collections = children;
        set(data, *at, &d)?;
    }
    Ok(list_of(&places))
}

/// The first of the parents each collection has (`CollectionRuntime::parents`, as
/// `BKE_main_collections_parent_relations_rebuild` puts them together).
fn first_parents(main: &Main) -> HashMap<IdRef, IdRef> {
    fn visit(main: &Main, of: IdRef, seen: &mut HashSet<IdRef>, parents: &mut HashMap<IdRef, IdRef>) {
        if !seen.insert(of) {
            return;
        }
        let Some(data) = main.id(of).map(|i| &i.data) else { return };
        let Some(list) = data.own::<dna::Collection>().map(|c| c.children) else { return };
        let children: Vec<IdRef> =
            data.list::<dna::CollectionChild>(list).filter_map(|(_, c)| main.find(c.collection)).collect();
        for c in &children {
            parents.entry(*c).or_insert(of);
        }
        for c in children {
            visit(main, c, seen, parents);
        }
    }
    let masters = main.ids(*b"SC").iter().filter_map(|s| main.find(main.own::<dna::Scene>(*s)?.master_collection));
    let (mut seen, mut parents) = (HashSet::new(), HashMap::new());
    for c in masters.chain(main.ids(*b"GR").iter().copied()) {
        visit(main, c, &mut seen, &mut parents);
    }
    parents
}

/// The parent's layer collection (`BKE_layer_collection_first_from_scene_collection`).
fn parent_of<'a>(
    tree: &LayerTree<'a>,
    parents: &HashMap<IdRef, IdRef>,
    lc: &LayerCollection,
) -> Option<&'a LayerCollection> {
    let parent = parents.get(&lc.collection)?;
    tree.iter().find(|(_, l)| l.collection == *parent).map(|(_, l)| *l)
}

fn layer_collection_hidden(
    main: &Main,
    tree: &LayerTree<'_>,
    parents: &HashMap<IdRef, IdRef>,
    lc: &LayerCollection,
) -> bool {
    let of_collection = main.own::<dna::Collection>(lc.collection).map_or(0, |c| i32::from(c.flag));
    lc.flag & (LAYER_COLLECTION_EXCLUDE | LAYER_COLLECTION_HIDE) != 0
        || of_collection & COLLECTION_HIDE_VIEWPORT != 0
        || parent_of(tree, parents, lc).is_some_and(|p| layer_collection_hidden(main, tree, parents, p))
}

/// `BKE_layer_collection_activate_parent`.
fn activate_parent<'a>(
    main: &Main,
    tree: &LayerTree<'a>,
    parents: &HashMap<IdRef, IdRef>,
    lc: &LayerCollection,
) -> Option<&'a LayerCollection> {
    match parent_of(tree, parents, lc) {
        Some(p) if layer_collection_hidden(main, tree, parents, p) => activate_parent(main, tree, parents, p),
        Some(p) => Some(p),
        None => tree.first().map(|(_, l)| *l),
    }
}

impl Program {
    /// `wm_event_do_notifiers`: does what the changes since the last time ask for. Called after an
    /// event was handled and before the window is drawn.
    pub fn do_notifiers(&mut self) {
        // What a script changes as it is told of a change comes the next time round; one that always changes
        // something waits for the next event.
        const ROUNDS: usize = 4;
        for _ in 0..ROUNDS {
            let events = self.scripts.s.take_events();
            if events.is_empty() {
                return;
            }
            self.pull_spaces();
            self.do_events(events);
            let problems = self.scripts.s.problems.take();
            self.note(problems);
        }
    }

    fn do_events(&mut self, events: Vec<UpdateEvent>) {
        let mut notes: Vec<Notifier> = Vec::new();
        let mut published = Vec::new();
        let (mut is_tagged, mut resync) = (false, false);
        let changes = self.data.borrow_mut().take_changes();
        let mut evaluated = self.evaluated.as_mut();
        if let Some(e) = &mut evaluated {
            carry(&mut e.main, &changes);
        }
        // First what the callbacks did within the update itself.
        for event in events {
            match (event, &mut evaluated) {
                (UpdateEvent::Notifier { type_, id }, _) => {
                    // `notifier_queue_set`: the same one isn't added twice.
                    let note = Notifier::new(type_ as u32, id.map(|i| i.addr).unwrap_or_default());
                    if !notes.contains(&note) {
                        notes.push(note);
                    }
                }
                // In the order they came, once the notifiers were given out.
                (
                    e @ (UpdateEvent::MsgPublishRnaProp { .. }
                    | UpdateEvent::MsgPublishRna { .. }
                    | UpdateEvent::MsgSubscribeRna { .. }
                    | UpdateEvent::MsgClearByOwner { .. }
                    | UpdateEvent::TagRedraw { .. }),
                    _,
                ) => published.push(e),
                // No render engine draws a view of its own yet (`RegionView3D::view_render`).
                (UpdateEvent::ViewStopRenderPreview { .. }, _) => {}
                // Main keeps no lists of the objects in collections: they are gathered when needed.
                (UpdateEvent::CollectionObjectCacheFree { .. }, _) | (_, None) => {}
                (UpdateEvent::IdTagUpdate { id, flags }, Some(e)) => {
                    if let Some(id) = e.main.find(id.addr) {
                        id_tag_update(&mut e.main, [&mut e.graph], id, flags as u32);
                        is_tagged = true;
                    }
                }
                (UpdateEvent::RelationsTagUpdate, Some(e)) => {
                    e.graph.tag_relations_update(&mut e.main);
                    is_tagged = true;
                }
                (UpdateEvent::ViewLayerNeedResync { view_layer }, Some(e)) => {
                    e.main.view_layer_need_resync(view_layer.addr);
                    resync = true;
                }
                (UpdateEvent::MainCollectionSync { remap }, Some(e)) => {
                    if remap {
                        collection_sync_remap(&mut e.main, &mut [&mut e.graph]);
                    }
                    e.main.view_layers_need_resync();
                    resync = true;
                }
                (UpdateEvent::ViewLayerObjectsTagUpdate { scene, view_layer, flags }, Some(e)) => {
                    let Some(scene) = e.main.find(scene.addr) else { continue };
                    let bases = e.main.layer_bases(scene, view_layer.addr);
                    for b in &bases.bases {
                        id_tag_update(&mut e.main, [&mut e.graph], b.object, flags as u32);
                    }
                    is_tagged = true;
                }
            }
        }
        if let Some(e) = &mut evaluated {
            if resync {
                let mut data = self.data.borrow_mut();
                write_layers(&mut data, &e.main);
                carry(&mut e.main, &data.take_changes());
            }
            let scene = address(&e.main, e.graph.scene);
            let is_frame = |n: &Notifier| n.category == NC_SCENE && n.data == ND_FRAME;
            let is_new_frame = notes.iter().any(|n| is_frame(n) && (n.reference.is_null() || n.reference == scene));
            if is_new_frame {
                // `ED_update_for_newframe`.
                e.graph.update_for_newframe(&mut e.main);
                is_tagged = true;
            }
            if is_tagged || resync {
                // `wm_event_do_refresh_wm_and_depsgraph`.
                let before = e.graph.update_count();
                e.graph.relations_update(&mut e.main);
                e.graph.update_tagged(&mut e.main);
                // What didn't make the depsgraph evaluate anything leaves the picture's scene as it is.
                if resync || is_new_frame || e.graph.update_count() != before {
                    self.display = e.display_scene();
                    self.display_changed = true;
                }
            }
        }
        let evaluated = self.evaluated.as_ref().map(|e| address(&e.main, e.graph.scene));
        let window = || self.scripts.s.read(|r| Ok(r.context.and_then(|c| c.scene))).ok().flatten().map(|s| s.addr);
        let scene = evaluated.or_else(window).unwrap_or_default();
        // Those about another scene or screen are for windows that show it.
        let screen = self.ctx.active_screen(self.win).map(|s| s.address);
        let workspace = Some(self.workspace_address());
        notes.retain(|n| match n.category {
            _ if n.reference.is_null() => true,
            NC_SCENE => n.reference == scene,
            NC_SCREEN => [screen, workspace].contains(&Some(n.reference)),
            _ => true,
        });
        self.listen(&notes, scene);
        for event in published {
            match event {
                UpdateEvent::MsgPublishRna { owner, data, type_: Some(t), prop } => {
                    self.publish(&PointerRna::new(owner, t, data.map_or(Data::Null, Data::Dna)), prop);
                }
                UpdateEvent::MsgPublishRnaProp { owner, data, type_, prop } => {
                    self.publish_prop(owner, data, type_, prop);
                }
                e => self.script_event(e),
            }
        }
        self.msgbus_handle();
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
pub(super) mod tests {
    use super::super::outliner_ops::tests::open;
    use super::*;
    use blenkernel::object_runtime::OB_VISIBLE_SELF;
    use depsgraph::query_iter::ObjectIterSettings;
    use rna::PropRef;
    use serde_json::{Value, json};
    use std::path::Path;

    fn collections(data: &dyn RnaData, vl: DataPtr) -> Vec<DataPtr> {
        fn walk(data: &dyn RnaData, vl: DataPtr, list: &ListBase, out: &mut Vec<DataPtr>) {
            for lc in list_items(data, vl, list) {
                out.push(lc);
                walk(data, vl, &data.dna::<dna::LayerCollection>(lc).unwrap().layer_collections, out);
            }
        }
        let mut out = Vec::new();
        walk(data, vl, &data.dna::<dna::ViewLayer>(vl).unwrap().layer_collections, &mut out);
        out
    }

    fn name_of(data: &dyn RnaData, id: DataPtr) -> String {
        dna::str_of(&data.dna::<dna::ID>(id).unwrap().name[2..]).into_owned()
    }

    /// The state `tools/updates_reference.py` writes, as we have it.
    pub(in crate::program) fn state(p: &Program, vl: DataPtr) -> Value {
        let data = p.data.borrow();
        let data: &dyn RnaData = &*data;
        let layer = *data.dna::<dna::ViewLayer>(vl).unwrap();
        let (mut bases, mut active) = (Vec::new(), None);
        for b in list_items(data, vl, &layer.object_bases) {
            let d = data.dna::<dna::Base>(b).unwrap();
            let name = name_of(data, data.find(b, d.object).unwrap());
            if b.addr == layer.basact {
                active = Some(name.clone());
            }
            bases.push(json!([name, d.flag, d.flag_from_collection]));
        }
        let lcs = collections(data, vl);
        let runtime = |l: &DataPtr| data.dna::<dna::LayerCollection>(*l).unwrap().runtime_flag;
        // The switches: the layer collection's flag and its collection's.
        let flags = |l: &DataPtr| {
            let lc = data.dna::<dna::LayerCollection>(*l).unwrap();
            let c = data.find(*l, lc.collection).unwrap();
            json!([lc.flag, data.dna::<dna::Collection>(c).unwrap().flag])
        };
        let mut objects: Vec<Value> = data
            .ids(*b"OB")
            .into_iter()
            .map(|o| json!([name_of(data, o), i64::from(data.dna::<dna::Object>(o).unwrap().visibility_flag)]))
            .collect();
        objects.sort_by_key(Value::to_string);
        let e = p.evaluated.as_ref().unwrap();
        let all = e.graph.object_iter(&e.main, ObjectIterSettings::RENDER_ENGINE);
        let mut shown: Vec<_> = all
            .filter(|o| o.visibility & OB_VISIBLE_SELF != 0)
            .map(|o| {
                let at = o.object_to_world.0[3];
                let at: Vec<i64> = at[..3].iter().map(|v| (f64::from(*v) * 1000.0).round() as i64).collect();
                json!([e.main.id(o.ob).unwrap().name[2..], o.dupli.is_some(), at])
            })
            .collect();
        shown.sort_by_key(Value::to_string);
        json!({
            "bases": bases,
            "active": active,
            "runtime": lcs.iter().map(runtime).collect::<Vec<_>>(),
            "active_lc": lcs.iter().position(|l| l.addr == layer.active_collection),
            "shown": shown,
            "flags": lcs.iter().map(flags).collect::<Vec<_>>(),
            "objects": objects,
        })
    }

    /// Makes one of the reference's changes.
    fn change(p: &mut Program, scene: DataPtr, vl: DataPtr, step: &Value) -> rna::Res<()> {
        let (kind, target) = (step["kind"].as_str().unwrap(), &step["target"]);
        let (prop, value) = (step["prop"].as_str().unwrap(), &step["value"]);
        let (owner, at, type_) = {
            let data = p.data.borrow();
            let data: &dyn RnaData = &*data;
            let layer = || collections(data, vl)[target.as_u64().unwrap() as usize];
            match kind {
                "scene" => (scene, scene, "Scene"),
                "object" => {
                    let is = |o: &DataPtr| name_of(data, *o) == target.as_str().unwrap();
                    let ob = data.ids(*b"OB").into_iter().find(is).unwrap();
                    (ob, ob, "Object")
                }
                "collection" => {
                    let lc = layer();
                    let c = data.find(lc, data.dna::<dna::LayerCollection>(lc).unwrap().collection).unwrap();
                    // The scene's own is an ID of its own inside the scene.
                    (c, c, "Collection")
                }
                _ => (scene, layer(), "LayerCollection"),
            }
        };
        if prop == "activate" {
            // `BKE_layer_collection_activate`.
            let mut data = p.data.borrow_mut();
            let data: &mut dyn RnaData = &mut *data;
            if i32::from(data.dna::<dna::LayerCollection>(at)?.flag) & LAYER_COLLECTION_EXCLUDE == 0 {
                data.dna_mut::<dna::ViewLayer>(vl)?.active_collection = at.addr;
            }
            return Ok(());
        }
        p.scripts.s.write(|r| {
            let type_ = r.brna.struct_find(type_).unwrap();
            let ptr = r.pointer_create(Some(owner), type_, Data::Dna(at))?;
            let Some(PropRef::Rna(prop)) = r.struct_find_property(&ptr, prop)? else { panic!("{prop}") };
            match value {
                Value::Bool(v) => r.boolean_set(&ptr, prop, *v)?,
                Value::Array(v) => {
                    for (i, v) in v.iter().enumerate() {
                        r.float_set_index(&ptr, prop, i, v.as_f64().unwrap() as f32)?;
                    }
                }
                // `OB_DUPLICOLLECTION`.
                Value::String(v) => r.enum_set(&ptr, prop, if v == "COLLECTION" { 1 << 8 } else { 0 })?,
                v => r.int_set(&ptr, prop, v.as_i64().unwrap() as i32)?,
            }
            r.property_update(&ptr, prop)
        })
    }

    /// `tools/updates_reference.py`: changes one after the other, and after each what Blender's view
    /// layer and depsgraph have, against ours.
    #[test]
    fn changes_reach_the_scene_as_blenders() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let text = std::fs::read_to_string(root.join("tests/data/v503_updates.json")).unwrap();
        let steps: Vec<Value> = serde_json::from_str(&text).unwrap();
        let mut p = open(&root.join("tests/data/v503_updates.blend"));
        let (scene, vl) = {
            let data = p.data.borrow();
            let data: &dyn RnaData = &*data;
            let scene = data.ids(*b"SC")[0];
            (scene, list_items(data, scene, &data.dna::<dna::Scene>(scene).unwrap().view_layers)[0])
        };
        let (mut checks, mut wrong, mut seen) = (0, Vec::new(), HashSet::new());
        for (n, step) in steps.iter().enumerate() {
            let what = format!("{}.{}", step["kind"], step["prop"]);
            if let Err(e) = change(&mut p, scene, vl, step) {
                wrong.push(format!("step {n} {what}: {e}"));
            }
            p.do_notifiers();
            let ours = state(&p, vl);
            for key in ["bases", "active", "runtime", "active_lc", "shown"] {
                checks += 1;
                if ours[key] != step[key] {
                    let of = format!("step {n} {what} of {} = {}, {key}", step["target"], step["value"]);
                    wrong.push(format!("{of}:\n  ours {}\n  hers {}", ours[key], step[key]));
                }
            }
            seen.insert(what);
        }
        println!("{} changes of {} kinds: {checks} checks, {} differ", steps.len(), seen.len(), wrong.len());
        assert!(wrong.is_empty(), "{}", wrong.iter().take(4).cloned().collect::<Vec<_>>().join("\n"));
        assert_eq!(seen.len(), 15, "{seen:?}");
    }

    /// `tools/outliner_restrict_reference.py`: clicks on the Outliner's restriction columns, plain,
    /// with ctrl, with shift and with both, against what Blender's own functions of those buttons
    /// leave.
    #[test]
    fn restriction_clicks_match_blender() {
        use super::super::outliner_ops::tests::{click, lay_out};
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let want: Value =
            serde_json::from_str(&std::fs::read_to_string(root.join("tests/data/restrict.json")).unwrap()).unwrap();
        let mut p = open(&root.join(want["file"].as_str().unwrap()));
        lay_out(&mut p);
        let vl = {
            let data = p.data.borrow();
            let data: &dyn RnaData = &*data;
            let scene = data.ids(*b"SC")[0];
            list_items(data, scene, &data.dna::<dna::Scene>(scene).unwrap().view_layers)[0]
        };
        let (mut checks, mut wrong, mut seen) = (0, Vec::new(), HashSet::new());
        let steps = want["steps"].as_array().unwrap();
        for (n, step) in steps.iter().enumerate() {
            let xy = [step["xy"][0].as_i64().unwrap() as i32, step["xy"][1].as_i64().unwrap() as i32];
            seen.insert([&step["kind"], &step["part"], &step["mods"]].map(Value::to_string));
            click(&mut p, xy, step["mods"].as_str().unwrap(), n as u64 * 1000);
            lay_out(&mut p);
            let ours = state(&p, vl);
            for key in ["bases", "active", "runtime", "active_lc", "shown", "flags", "objects"] {
                checks += 1;
                if ours[key] != step["state"][key] {
                    let of = format!("click {n} {} {} {}, {key}", step["line"], step["part"], step["mods"]);
                    wrong.push(format!("{of}:\n  ours {}\n  hers {}", ours[key], step["state"][key]));
                }
            }
        }
        println!("restriction clicks: {} clicks, {checks} checks, {} differ", steps.len(), wrong.len());
        assert!(wrong.is_empty(), "{}", wrong.iter().take(4).cloned().collect::<Vec<_>>().join("\n"));
        // Six columns of objects and seven of collections, each plain, ctrl, shift and both.
        assert_eq!(seen.len(), 13 * 4);
    }

    /// A press on a collection's "Hide in Viewport" switch, from the mouse's event to the flag in
    /// the file's data, the other switches and what is drawn for them.
    #[test]
    fn a_pressed_restriction_switch_is_drawn() {
        use super::super::outliner_ops::tests::{click, lay_out};
        use super::super::{Content, window_paint};
        use editors::interface::button::flag;
        use editors::outliner::restrict::{Callback, Func};
        use interface::list::GlyphQuad;
        use windowmanager::event_types::{KM_NOTHING, MOUSEMOVE};

        /// A "Hide in Viewport" switch: of which layer collection or base, the middle of it in the
        /// window, whether it is on and pale, and the picture drawn there.
        #[derive(Debug)]
        struct Switch {
            of: Callback,
            xy: [i32; 2],
            on: bool,
            pale: bool,
            icon: GlyphQuad,
        }

        fn drawn(p: &mut Program) -> (Vec<Switch>, Vec<GlyphQuad>) {
            // The pointer elsewhere, for nothing to be lit by it.
            p.event(MOUSEMOVE, KM_NOTHING, [5, 5], "", 0);
            lay_out(p);
            let is_tree = |s: &super::super::Shown| matches!(s.content, Content::Tree(_));
            let key = *p.shown.iter().find(|(_, s)| is_tree(s)).unwrap().0;
            let paint = window_paint(&p.ctx, p.win);
            let r = paint.regions.iter().find(|r| (r.area, r.region) == key).unwrap();
            assert!(p.region_list(r));
            let glyphs = p.list.glyphs.clone();
            let win = p.ctx.region(p.win, key.0, key.1).unwrap().winrct;
            let shown = &p.shown[&key];
            let Content::Tree(t) = &shown.content else { panic!("no tree") };
            let mut out = Vec::new();
            for b in &t.block.buttons {
                let Some(of) = b.func.as_deref().copied().filter(|f| f.propname == "hide_viewport") else { continue };
                if !matches!(of.func, Func::Base | Func::ViewLayerLayerCollection) {
                    continue;
                }
                let r = t.block.pixel_rect(&b.rect, shown.offset);
                let [x, y] = [(r.xmin + r.xmax) / 2, (r.ymin + r.ymax) / 2];
                let covers = |g: &&GlyphQuad| {
                    let [left, a, right, b] = g.position;
                    (left..right).contains(&x) && (a.min(b)..a.max(b)).contains(&y)
                };
                let icon = *glyphs.iter().find(covers).unwrap();
                let xy = [win.xmin + x, win.ymin + y];
                out.push(Switch { of, xy, on: b.value != 0.0, pale: b.has(flag::INACTIVE), icon });
            }
            (out, glyphs)
        }

        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let mut p = open(&root.join("tests/data/v503_restrict.blend"));
        // The layer collections with their names and whether they are hidden, and Mesh G's base.
        let hidden = |p: &Program| -> Vec<(DataPtr, String, bool)> {
            let data = p.data.borrow();
            let data: &dyn RnaData = &*data;
            let scene = data.ids(*b"SC")[0];
            let vl = list_items(data, scene, &data.dna::<dna::Scene>(scene).unwrap().view_layers)[0];
            let of = |lc: DataPtr| {
                let l = data.dna::<dna::LayerCollection>(lc).unwrap();
                let name = name_of(data, data.find(lc, l.collection).unwrap());
                (lc, name, i32::from(l.flag) & LAYER_COLLECTION_HIDE != 0)
            };
            // Without the scene's own collection, which has no switches.
            collections(data, vl).into_iter().skip(1).map(of).collect()
        };
        let g = hidden(&p).into_iter().find(|(_, name, _)| name == "G").unwrap().0;
        let is_g = |s: &Switch| s.of.poin == g;
        // The two lines below G are its Mesh G and Lamp.
        let inside = |s: &[Switch]| {
            let at = s.iter().position(is_g).unwrap();
            [at + 1, at + 2]
        };

        let (before, all_before) = drawn(&mut p);
        let xy = before.iter().find(|s| is_g(s)).unwrap().xy;
        let same_as_data = |p: &Program, switches: &[Switch]| {
            let data = hidden(p);
            let of = |s: &Switch| data.iter().find(|(lc, ..)| *lc == s.of.poin).map(|d| (d.2, s.on));
            let pairs: Vec<_> = switches.iter().filter_map(of).collect();
            assert_eq!(pairs.len(), data.len());
            assert!(pairs.iter().all(|(flag, on)| flag == on), "{pairs:?}");
        };
        same_as_data(&p, &before);
        assert!(before.iter().all(|s| !s.on));

        // Plain: G alone is hidden, with the closed eye; what is in it has pale switches.
        click(&mut p, xy, "", 1000);
        let (after, _) = drawn(&mut p);
        same_as_data(&p, &after);
        assert_eq!(after.len(), before.len());
        for (b, a) in before.iter().zip(&after) {
            assert_eq!(a.on, is_g(a), "{a:?}");
            assert_eq!(a.icon.glyph != b.icon.glyph, is_g(a), "{b:?} {a:?}");
        }
        for at in inside(&after) {
            assert_eq!(after[at].of.func, Func::Base);
            assert!(!before[at].pale && after[at].pale);
            assert!(after[at].icon.color[3] < before[at].icon.color[3]);
        }

        // Once more: all as it was, to the last picture.
        click(&mut p, xy, "", 2000);
        let (_, all) = drawn(&mut p);
        assert!(all == all_before);

        // With ctrl every other collection is hidden and G shows.
        click(&mut p, xy, "ctrl", 3000);
        let (after, _) = drawn(&mut p);
        same_as_data(&p, &after);
        for (b, a) in before.iter().zip(&after) {
            let other = a.of.func == Func::ViewLayerLayerCollection && !is_g(a);
            assert_eq!(a.on, other, "{a:?}");
            assert_eq!(a.icon.glyph != b.icon.glyph, other, "{b:?} {a:?}");
        }
        assert!(inside(&after).into_iter().all(|at| !after[at].pale));

        // It is isolated now: with ctrl again every collection shows.
        click(&mut p, xy, "ctrl", 4000);
        let (after, all) = drawn(&mut p);
        same_as_data(&p, &after);
        assert!(all == all_before);
    }
}
