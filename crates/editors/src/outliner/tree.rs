// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! What the Outliner lists: collections, objects and what is inside them.
//!
//! Ported from space_outliner/outliner_tree.cc, outliner_sync.cc, tree/tree_display_view_layer.cc and
//! the tree elements of objects and their data (v5.3.1). Only the View Layer display; animation data,
//! poses, vertex groups, shape keys, Grease Pencil layers, instanced collections and searching wait.

use crate::context::{Context, Reader, list_items};
use blenfont::Icon;
use blenlib::string_utils::strcasecmp_natural;
use dna::{Ptr, TreeStoreElem};
use rna::{Data, DataPtr, RnaData};
use std::cmp::Ordering;
use std::collections::HashMap;

/// `eTreeStoreElemType`.
pub mod kind {
    pub const SOME_ID: i16 = 0;
    pub const CONSTRAINT_BASE: i16 = 7;
    pub const CONSTRAINT: i16 = 8;
    pub const MODIFIER_BASE: i16 = 9;
    pub const MODIFIER: i16 = 10;
    pub const R_LAYER: i16 = 20;
    pub const LAYER_COLLECTION: i16 = 38;
    pub const VIEW_COLLECTION_BASE: i16 = 40;
}

/// The flags a file keeps for an element (`TSE_*`).
pub mod store_flag {
    pub const CLOSED: i16 = 1 << 0;
    pub const SELECTED: i16 = 1 << 1;
    pub const HIGHLIGHTED: i16 = 1 << 5;
    pub const DRAG_ANY: i16 = (1 << 6) | (1 << 7) | (1 << 8);
    pub const ACTIVE: i16 = 1 << 9;
    pub const HIGHLIGHTED_ICON: i16 = 1 << 11;
    pub const HIGHLIGHTED_ANY: i16 = HIGHLIGHTED | HIGHLIGHTED_ICON;
}

/// `eSpaceOutliner_Filter`.
pub mod filter {
    pub const NO_OBJECT: i32 = 1 << 2;
    pub const NO_OB_CONTENT: i32 = 1 << 3;
    pub const NO_CHILDREN: i32 = 1 << 4;
    pub const NO_COLLECTION: i32 = 1 << 17;
    pub const NO_VIEW_LAYERS: i32 = 1 << 18;
    pub const NO_OB_DATA: i32 = 1 << 21;
    pub const NO_OB_CONSTRAINTS: i32 = 1 << 23;
    pub const NO_OB_MATERIAL: i32 = 1 << 25;
    pub const NO_OB_MODIFIERS: i32 = 1 << 27;
}

/// `LAYER_COLLECTION_*` and `COLLECTION_IS_MASTER`.
pub(super) const EXCLUDE: i16 = 1 << 4;
pub(super) const VISIBLE_IN_LAYER: i16 = 1 << 4;

/// The `SO_RESTRICT_ENABLE` column.
const RESTRICT_ENABLE: u8 = 1 << 0;

pub const OBJECT: [u8; 2] = *b"OB";

/// What a file remembers of the Outliner's elements: which are open.
#[derive(Clone, Default)]
pub struct Store {
    all: Vec<TreeStoreElem>,
    places: HashMap<(i16, i16, Ptr), Vec<usize>>,
    /// The marks of objects' lines follow the scene's selection (`sync_select_dirty` without
    /// `WM_OUTLINER_SYNC_SELECT_FROM_OBJECT`). A new Outliner is not synced; one read from a file
    /// is as its file says, and the marks it kept stand until the selection changes elsewhere.
    pub synced: bool,
}

impl Store {
    /// The store of an Outliner in a file.
    #[must_use]
    pub fn read(main: &dyn RnaData, space: DataPtr) -> Store {
        const SYNC_SELECT_FROM_OBJECT: u8 = 1 << 0;
        let dirty = main.dna::<dna::SpaceOutliner>(space).map_or(SYNC_SELECT_FROM_OBJECT, |o| o.sync_select_dirty);
        let mut s = Store { synced: dirty & SYNC_SELECT_FROM_OBJECT == 0, ..Store::default() };
        let at = main.dna::<dna::SpaceOutliner>(space).ok().and_then(|o| main.find(space, o.treestore));
        let Some((at, head)) = at.and_then(|a| Some((a, *main.dna::<dna::TreeStore>(a).ok()?))) else { return s };
        let Some(first) = main.find(at, head.data) else { return s };
        let size = size_of::<TreeStoreElem>();
        for i in 0..usize::try_from(head.usedelem).unwrap_or(0) {
            let Ok(e) = main.read::<TreeStoreElem>(first.offset(i * size)) else { break };
            s.add(e);
        }
        s
    }

    fn add(&mut self, e: TreeStoreElem) -> usize {
        let at = self.all.len();
        self.places.entry((e.r#type, e.nr, e.id)).or_default().push(at);
        self.all.push(TreeStoreElem { used: 0, ..e });
        at
    }

    /// `check_persistent`: the entry of an element, and whether there was one.
    fn entry(&mut self, kind: i16, nr: i16, id: Ptr) -> (usize, bool) {
        let nr = if kind == kind::SOME_ID { 0 } else { nr };
        let free = self
            .places
            .get(&(kind, nr, id))
            .and_then(|all| all.iter().copied().find(|i| self.all.get(*i).is_some_and(|e| e.used == 0)));
        if let Some(i) = free {
            if let Some(e) = self.all.get_mut(i) {
                e.used = 1;
            }
            return (i, true);
        }
        let mut e: TreeStoreElem = bytemuck::Zeroable::zeroed();
        (e.r#type, e.nr, e.id, e.flag) = (kind, nr, id, store_flag::CLOSED);
        let at = self.add(e);
        if let Some(e) = self.all.get_mut(at) {
            e.used = 1;
        }
        (at, false)
    }

    #[must_use]
    pub fn flag(&self, at: usize) -> i16 {
        self.all.get(at).map_or(0, |e| e.flag)
    }

    pub fn set(&mut self, at: usize, flag: i16, on: bool) {
        if let Some(e) = self.all.get_mut(at) {
            e.flag = if on { e.flag | flag } else { e.flag & !flag };
        }
    }

    /// `ED_outliner_select_sync_from_object_tag` and the others: the scene's selection changed
    /// elsewhere, so the lines are marked anew as they are built.
    pub fn tag_sync(&mut self) {
        self.synced = false;
    }
}

/// One line of the tree.
#[derive(Clone, Debug)]
pub struct Element {
    pub name: String,
    pub kind: i16,
    /// The code of the ID, for `kind::SOME_ID`.
    pub code: [u8; 2],
    /// What it stands for: an ID, or what owns `direct`.
    pub id: Option<DataPtr>,
    /// The base of an object, the layer's collection, a modifier and so on.
    pub direct: Option<DataPtr>,
    pub index: i16,
    /// Its entry in the store.
    pub store: usize,
    pub icon: Icon,
    /// An object's type, to count those of a kind together.
    pub object_type: i16,
    /// A child of an object that isn't in the collection itself (`TE_CHILD_NOT_IN_COLLECTION`).
    pub outside: bool,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
}

/// `SpaceOutliner::sort_method`.
mod sort_method {
    pub const ALPHA: i16 = 1;
    pub const CUSTOM: i16 = 2;
}

/// The numbers objects and collections are sorted by (`OutlinerSortMaps`): by the collection they
/// are in; objects also wherever they are last. Two numbers each: plain, and under their parent.
#[derive(Default)]
struct SortPlaces {
    objects: HashMap<(Ptr, Ptr), [i32; 2]>,
    anywhere: HashMap<Ptr, [i32; 2]>,
    collections: HashMap<(Ptr, Ptr), i32>,
}

/// What a tree shows of what is active (`TreeViewContext`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Active {
    pub scene: Option<DataPtr>,
    pub view_layer: Option<DataPtr>,
    pub object: Option<DataPtr>,
    /// The active collection of the view layer.
    pub collection: Option<DataPtr>,
    pub camera: Option<DataPtr>,
}

#[derive(Clone, Debug, Default)]
pub struct Tree {
    pub elements: Vec<Element>,
    pub roots: Vec<usize>,
    pub active: Active,
}

/// `OB_*` whose icon follows from their number alone (`icon_from_object_type`).
fn object_icon(main: &dyn RnaData, at: DataPtr, o: &dna::Object) -> Icon {
    const DUPLI_COLLECTION: i16 = 1 << 8;
    const EMPTY_IMAGE: u8 = 8;
    match o.r#type {
        0 => {
            let field = || {
                let pd = main.find(at, o.pd).filter(|_| !o.pd.is_null())?;
                Some(main.dna::<dna::PartDeflect>(pd).ok()?.forcefield != 0)
            };
            if !o.instance_collection.is_null() && o.transflag & DUPLI_COLLECTION != 0 {
                Icon::OUTLINER_OB_GROUP_INSTANCE
            } else if o.empty_drawtype == EMPTY_IMAGE {
                Icon::OUTLINER_OB_IMAGE
            } else if field() == Some(true) {
                Icon::OUTLINER_OB_FORCE_FIELD
            } else {
                Icon::OUTLINER_OB_EMPTY
            }
        }
        1 => Icon::OUTLINER_OB_MESH,
        2 => Icon::OUTLINER_OB_CURVE,
        3 => Icon::OUTLINER_OB_SURFACE,
        4 => Icon::OUTLINER_OB_FONT,
        5 => Icon::OUTLINER_OB_META,
        10 => Icon::OUTLINER_OB_LIGHT,
        11 => Icon::OUTLINER_OB_CAMERA,
        12 => Icon::OUTLINER_OB_SPEAKER,
        13 => Icon::OUTLINER_OB_LIGHTPROBE,
        22 => Icon::OUTLINER_OB_LATTICE,
        25 => Icon::OUTLINER_OB_ARMATURE,
        27 => Icon::OUTLINER_OB_CURVES,
        28 => Icon::OUTLINER_OB_POINTCLOUD,
        29 => Icon::OUTLINER_OB_VOLUME,
        30 => Icon::OUTLINER_OB_GREASEPENCIL,
        _ => Icon::NONE,
    }
}

/// `tree_element_get_icon_from_id` for what objects point at.
fn id_icon(main: &dyn RnaData, code: [u8; 2], at: DataPtr) -> Icon {
    match &code {
        b"OB" => main.dna::<dna::Object>(at).map_or(Icon::NONE, |o| object_icon(main, at, o)),
        b"SC" => Icon::SCENE_DATA,
        b"ME" => Icon::OUTLINER_DATA_MESH,
        b"CU" => match main.dna::<dna::Curve>(at).map_or(0, |c| c.ob_type) {
            4 => Icon::OUTLINER_DATA_FONT,
            3 => Icon::OUTLINER_DATA_SURFACE,
            _ => Icon::OUTLINER_DATA_CURVE,
        },
        b"MB" => Icon::OUTLINER_DATA_META,
        b"LT" => Icon::OUTLINER_DATA_LATTICE,
        b"LA" => match main.dna::<dna::Light>(at).map_or(-1, |l| l.r#type) {
            0 => Icon::LIGHT_POINT,
            1 => Icon::LIGHT_SUN,
            2 => Icon::LIGHT_SPOT,
            4 => Icon::LIGHT_AREA,
            _ => Icon::OUTLINER_DATA_LIGHT,
        },
        b"MA" => Icon::MATERIAL_DATA,
        b"TE" => Icon::TEXTURE_DATA,
        b"IM" => Icon::IMAGE_DATA,
        b"SK" | b"SO" => Icon::OUTLINER_DATA_SPEAKER,
        b"AR" => Icon::OUTLINER_DATA_ARMATURE,
        b"CA" => Icon::OUTLINER_DATA_CAMERA,
        b"KE" => Icon::SHAPEKEY_DATA,
        b"WO" => Icon::WORLD_DATA,
        b"GR" => Icon::OUTLINER_COLLECTION,
        b"CV" => Icon::OUTLINER_DATA_CURVES,
        b"PT" => Icon::OUTLINER_DATA_POINTCLOUD,
        b"VO" => Icon::OUTLINER_DATA_VOLUME,
        b"LP" => Icon::OUTLINER_DATA_LIGHTPROBE,
        b"GP" => Icon::OUTLINER_DATA_GREASEPENCIL,
        b"NT" => Icon::NODETREE,
        _ => Icon::NONE,
    }
}

/// Where a tree is being built.
struct Build<'r, 'a> {
    main: &'r dyn RnaData,
    reader: &'r Reader<'r, 'a>,
    store: &'r mut Store,
    tree: Tree,
    /// The bases of the view layer's objects, by object.
    bases: HashMap<Ptr, DataPtr>,
    filter: i32,
    restrict: u8,
}

impl Build<'_, '_> {
    fn follow(&self, from: DataPtr, to: Ptr) -> Option<DataPtr> {
        if to.is_null() { None } else { self.main.find(from, to) }
    }

    fn id_name(&self, id: DataPtr) -> (String, [u8; 2]) {
        let name = self.main.dna::<dna::ID>(id).map(|i| dna::str_of(&i.name).into_owned()).unwrap_or_default();
        let b = name.as_bytes();
        let code = [b.first().copied().unwrap_or(0), b.get(1).copied().unwrap_or(0)];
        (name.get(2..).unwrap_or_default().to_owned(), code)
    }

    /// `add_element`; also says whether the file knew the element.
    fn add(
        &mut self,
        parent: Option<usize>,
        kind: i16,
        id: DataPtr,
        index: i16,
        name: String,
        icon: Icon,
        direct: Option<DataPtr>,
    ) -> (usize, bool) {
        let (store, known) = self.store.entry(kind, index, id.addr);
        let at = self.tree.elements.len();
        self.tree.elements.push(Element {
            name,
            kind,
            code: [0; 2],
            id: Some(id),
            direct,
            index,
            store,
            icon,
            object_type: 0,
            outside: false,
            parent,
            children: Vec::new(),
        });
        match parent.and_then(|p| self.tree.elements.get_mut(p)) {
            Some(p) => p.children.push(at),
            None => self.tree.roots.push(at),
        }
        (at, known)
    }

    /// `add_id_element`, with what is inside.
    fn add_id(&mut self, parent: Option<usize>, id: DataPtr, index: i16) -> usize {
        self.add_id_ex(parent, id, index, true)
    }

    fn add_id_ex(&mut self, parent: Option<usize>, id: DataPtr, index: i16, expand: bool) -> usize {
        let (name, code) = self.id_name(id);
        let icon = id_icon(self.main, code, id);
        let (at, _) = self.add(parent, kind::SOME_ID, id, index, name, icon, None);
        let object = if code == OBJECT { self.main.dna::<dna::Object>(id).ok().copied() } else { None };
        if let Some(e) = self.tree.elements.get_mut(at) {
            e.code = code;
            e.object_type = object.map_or(0, |o| o.r#type);
        }
        if !expand {
            return at;
        }
        if let Some(o) = object {
            self.expand_object(at, id, &o);
        } else {
            self.expand_materials(at, id, code);
        }
        at
    }

    /// `TreeElementIDObject::expand`.
    fn expand_object(&mut self, at: usize, id: DataPtr, o: &dna::Object) {
        if self.filter & filter::NO_OB_CONTENT != 0 {
            return;
        }
        let shows = |f: i32| self.filter & f == 0;
        let (data, materials) = (shows(filter::NO_OB_DATA), shows(filter::NO_OB_MATERIAL));
        let (constraints, modifiers) = (shows(filter::NO_OB_CONSTRAINTS), shows(filter::NO_OB_MODIFIERS));
        if let Some(d) = self.follow(id, o.data).filter(|_| data) {
            self.add_id(Some(at), d, 0);
        }
        if materials {
            self.materials(at, id, o.mat, o.totcol);
        }
        if constraints && !o.constraints.first_.is_null() {
            let (base, _) =
                self.add(Some(at), kind::CONSTRAINT_BASE, id, 0, "Constraints".to_owned(), Icon::CONSTRAINT, None);
            for (i, c) in list_items(self.main, id, &o.constraints).into_iter().enumerate() {
                let name = self.main.dna::<dna::bConstraint>(c).map(|c| dna::str_of(&c.name).into_owned());
                let icon = self.struct_icon(id, "Constraint", c);
                self.add(Some(base), kind::CONSTRAINT, id, i as i16, name.unwrap_or_default(), icon, Some(c));
            }
        }
        if modifiers && !o.modifiers.first_.is_null() {
            let (base, _) =
                self.add(Some(at), kind::MODIFIER_BASE, id, 0, "Modifiers".to_owned(), Icon::MODIFIER_DATA, None);
            for (i, m) in list_items(self.main, id, &o.modifiers).into_iter().enumerate() {
                let name = self.main.dna::<dna::ModifierData>(m).map(|m| dna::str_of(&m.name).into_owned());
                let icon = self.modifier_icon(id, m);
                self.add(Some(base), kind::MODIFIER, id, i as i16, name.unwrap_or_default(), icon, Some(m));
            }
        }
    }

    /// `RNA_struct_ui_icon` of data, by what it turns out to be.
    fn struct_icon(&self, owner: DataPtr, name: &str, at: DataPtr) -> Icon {
        let rna = self.reader.rna;
        let found = rna.brna.struct_find(name).and_then(|t| rna.pointer_create(Some(owner), t, Data::Dna(at)).ok());
        found.and_then(|p| p.type_).map_or(Icon::DOT, |t| Icon(rna.brna.srna(t).icon as u16))
    }

    /// The icon of a modifier's type, as the list of types has it.
    fn modifier_icon(&self, owner: DataPtr, at: DataPtr) -> Icon {
        let rna = self.reader.rna;
        let icon = || {
            let t = rna.brna.struct_find("Modifier")?;
            let ptr = rna.pointer_create(Some(owner), t, Data::Dna(at)).ok()?;
            let prop = rna.brna.struct_find_property(t, "type")?;
            let value = rna.enum_get(&ptr, prop).ok()?;
            let items = rna.enum_items(&ptr, prop).ok()?;
            items.get(rna::enum_from_value(&items, value)?).map(|i| Icon(i.icon as u16))
        };
        icon().unwrap_or(Icon::DOT)
    }

    fn materials(&mut self, at: usize, owner: DataPtr, list: Ptr, count: impl TryInto<usize>) {
        let Some(first) = self.follow(owner, list) else { return };
        for i in 0..count.try_into().unwrap_or(0) {
            let Ok(Some(m)) = self.main.follow(first.offset(i * size_of::<Ptr>())) else { continue };
            self.add_id(Some(at), m, i as i16);
        }
    }

    /// The materials of an object's data.
    fn expand_materials(&mut self, at: usize, id: DataPtr, code: [u8; 2]) {
        let list = match &code {
            b"ME" => self.main.dna::<dna::Mesh>(id).map(|m| (m.mat, i32::from(m.totcol))),
            b"CU" => self.main.dna::<dna::Curve>(id).map(|m| (m.mat, i32::from(m.totcol))),
            b"MB" => self.main.dna::<dna::MetaBall>(id).map(|m| (m.mat, i32::from(m.totcol))),
            _ => return,
        };
        if let Ok((list, count)) = list {
            self.materials(at, id, list, count);
        }
    }

    /// `add_layer_collections_recursive`.
    fn collections(&mut self, parent: usize, owner: DataPtr, list: &dna::ListBase) {
        for at in list_items(self.main, owner, list) {
            let Ok(lc) = self.main.dna::<dna::LayerCollection>(at).copied() else { continue };
            let Some(collection) = self.follow(at, lc.collection) else { continue };
            let excluded = lc.flag & EXCLUDE != 0;
            let into = if excluded && self.restrict & RESTRICT_ENABLE == 0 {
                parent
            } else {
                let (name, _) = self.id_name(collection);
                let (te, known) = self.add(
                    Some(parent),
                    kind::LAYER_COLLECTION,
                    collection,
                    0,
                    name,
                    Icon::OUTLINER_COLLECTION,
                    Some(at),
                );
                let linked = self.main.dna::<dna::ID>(collection).is_ok_and(|i| !i.lib.is_null());
                if !known && !linked {
                    self.open(te);
                }
                te
            };
            self.collections(into, at, &lc.layer_collections);
            if !excluded && self.filter & filter::NO_OBJECT == 0 {
                self.collection_objects(into, collection);
            }
        }
    }

    fn open(&mut self, at: usize) {
        if let Some(e) = self.tree.elements.get(at) {
            self.store.set(e.store, store_flag::CLOSED, false);
        }
    }

    /// `add_layer_collection_objects`.
    fn collection_objects(&mut self, parent: usize, collection: DataPtr) {
        let Ok(list) = self.main.dna::<dna::Collection>(collection).map(|c| c.gobject) else { return };
        for at in list_items(self.main, collection, &list) {
            let Ok(cob) = self.main.dna::<dna::CollectionObject>(at).copied() else { continue };
            let Some(ob) = self.follow(at, cob.ob) else { continue };
            let Some(base) = self.bases.get(&ob.addr).copied() else { continue };
            let te = self.add_id(Some(parent), ob, 0);
            if let Some(e) = self.tree.elements.get_mut(te) {
                e.direct = Some(base);
            }
        }
    }

    fn view_layer(&mut self, scene: DataPtr, layer: DataPtr, parent: Option<usize>) {
        let Ok(l) = self.main.dna::<dna::ViewLayer>(layer).copied() else { return };
        self.bases = list_items(self.main, layer, &l.object_bases)
            .into_iter()
            .filter_map(|b| Some((self.main.dna::<dna::Base>(b).ok()?.object, b)))
            .collect();
        let children = self.filter & filter::NO_CHILDREN == 0;
        if self.filter & filter::NO_COLLECTION != 0 {
            let start = self.tree.elements.len();
            for b in list_items(self.main, layer, &l.object_bases) {
                let Ok(object) = self.main.dna::<dna::Base>(b).map(|b| b.object) else { continue };
                let Some(ob) = self.follow(b, object) else { continue };
                let te = self.add_id(parent, ob, 0);
                if let Some(e) = self.tree.elements.get_mut(te) {
                    e.direct = Some(b);
                }
            }
            if children {
                self.put_under_parents(start, parent);
            }
            return;
        }
        let icon = Icon::OUTLINER_COLLECTION;
        let master = list_items(self.main, layer, &l.layer_collections).first().copied();
        let (root, _) =
            self.add(parent, kind::VIEW_COLLECTION_BASE, scene, 0, "Scene Collection".to_owned(), icon, master);
        self.open(root);
        let Some(master) = master else { return };
        let Ok(lc) = self.main.dna::<dna::LayerCollection>(master).copied() else { return };
        let start = self.tree.elements.len();
        self.collections(root, master, &lc.layer_collections);
        if self.filter & filter::NO_OBJECT == 0
            && let Some(c) = self.follow(master, lc.collection)
        {
            self.collection_objects(root, c);
        }
        if children {
            self.put_under_parents(start, Some(root));
        }
    }

    /// Puts objects under their parents (`ObjectsChildrenBuilder`, and for a plain list of objects
    /// `outliner_make_object_parent_hierarchy`): moved if both are in one collection, otherwise there
    /// once more.
    fn put_under_parents(&mut self, start: usize, top: Option<usize>) {
        let mut lines: HashMap<Ptr, Vec<usize>> = HashMap::new();
        let mut order: Vec<(DataPtr, Ptr)> = Vec::new();
        for (i, e) in self.tree.elements.iter().enumerate().skip(start) {
            let Some(id) = e.id.filter(|_| e.kind == kind::SOME_ID && e.code == OBJECT) else { continue };
            lines.entry(id.addr).or_default().push(i);
        }
        // Parents come before their children, so that what hangs under a child is there already.
        let mut seen = std::collections::HashSet::new();
        for e in self.tree.elements.iter().skip(start) {
            let Some(id) = e.id.filter(|_| e.kind == kind::SOME_ID && e.code == OBJECT) else { continue };
            let mut chain = Vec::new();
            let mut at = Some(id);
            while let Some(o) = at.filter(|o| seen.insert(o.addr)) {
                let parent = self.main.dna::<dna::Object>(o).map(|o| o.parent).unwrap_or_default();
                chain.push((o, parent));
                at = self.follow(o, parent);
            }
            order.extend(chain.into_iter().rev());
        }
        for (ob, parent) in order {
            let (Some(above), Some(below)) = (lines.get(&parent).cloned(), lines.get(&ob.addr).cloned()) else {
                continue;
            };
            if parent.is_null() {
                continue;
            }
            for p in above {
                let mut collection = self.tree.elements.get(p).and_then(|e| e.parent);
                while let Some(c) = collection
                    && let Some(e) = self.tree.elements.get(c)
                    && !matches!(e.kind, kind::VIEW_COLLECTION_BASE | kind::LAYER_COLLECTION)
                {
                    collection = e.parent;
                }
                let collection = collection.or(top);
                let here =
                    below.iter().copied().find(|c| self.tree.elements.get(*c).is_some_and(|e| e.parent == collection));
                if let Some(c) = here {
                    let list = match collection.and_then(|c| self.tree.elements.get_mut(c)) {
                        Some(e) => &mut e.children,
                        None => &mut self.tree.roots,
                    };
                    list.retain(|i| *i != c);
                    if let Some(e) = self.tree.elements.get_mut(c) {
                        e.parent = Some(p);
                    }
                    if let Some(e) = self.tree.elements.get_mut(p) {
                        e.children.push(c);
                    }
                } else {
                    // The child is elsewhere: it is shown here too, faded.
                    let te = self.add_id_ex(Some(p), ob, 0, false);
                    if let Some(e) = self.tree.elements.get_mut(te) {
                        (e.outside, e.direct) = (true, self.bases.get(&ob.addr).copied());
                    }
                    lines.entry(ob.addr).or_default().push(te);
                }
            }
        }
    }

    /// `outliner_sort`.
    fn sort(&mut self, parent: Option<usize>) {
        let of = |t: &Tree| match parent {
            Some(p) => t.elements.get(p).map(|e| e.children.clone()).unwrap_or_default(),
            None => t.roots.clone(),
        };
        let mut list = of(&self.tree);
        let code = |i: &usize| self.tree.elements.get(*i).filter(|e| e.kind == kind::SOME_ID).map(|e| e.code);
        let name = |i: &usize| self.tree.elements.get(*i).map_or("", |e| e.name.as_str());
        let outside = |i: &usize| self.tree.elements.get(*i).is_some_and(|e| e.outside);
        if list.last().and_then(code) == Some(OBJECT) {
            // What comes first and isn't an ID (collections) stays.
            let skip = list.iter().position(|i| code(i).is_some()).unwrap_or(list.len());
            let compare = |a: &usize, b: &usize| {
                let (x, y) = (code(a) == Some(OBJECT), code(b) == Some(OBJECT));
                match (x, y) {
                    (true, true) => outside(a).cmp(&outside(b)).then_with(|| strcasecmp_natural(name(a), name(b))),
                    // Objects come after what is in the object.
                    (true, false) => Ordering::Greater,
                    (false, true) => Ordering::Less,
                    (false, false) => Ordering::Equal,
                }
            };
            if let Some(rest) = list.get_mut(skip..) {
                rest.sort_by(compare);
            }
        }
        for c in list.clone() {
            self.sort(Some(c));
        }
        match parent.and_then(|p| self.tree.elements.get_mut(p)) {
            Some(e) => e.children = list,
            None => self.tree.roots = list,
        }
    }

    /// `map_all_objects_to_collection`, and what `BKE_collection_child_find` answers.
    fn sort_places(&self, scene: DataPtr) -> SortPlaces {
        let mut out = SortPlaces::default();
        let Ok(s) = self.main.dna::<dna::Scene>(scene) else { return out };
        let mut todo: Vec<DataPtr> = self.follow(scene, s.master_collection).into_iter().collect();
        let mut seen = std::collections::HashSet::new();
        while let Some(c) = todo.pop() {
            let Ok(collection) = self.main.dna::<dna::Collection>(c).copied() else { continue };
            if !seen.insert(c.addr) {
                continue;
            }
            for o in list_items(self.main, c, &collection.gobject) {
                let Ok(o) = self.main.dna::<dna::CollectionObject>(o) else { continue };
                out.objects.insert((c.addr, o.ob), [o.sort_index, o.parented_sort_index]);
                out.anywhere.insert(o.ob, [o.sort_index, o.parented_sort_index]);
            }
            for child in list_items(self.main, c, &collection.children) {
                let Ok(l) = self.main.dna::<dna::CollectionChild>(child) else { continue };
                out.collections.insert((c.addr, l.collection), l.sort_index);
                todo.extend(self.follow(child, l.collection));
            }
        }
        out
    }

    /// The collection an element stands for (`outliner_collection_from_tree_element`).
    fn collection_of(&self, at: usize) -> Option<Ptr> {
        let e = self.tree.elements.get(at)?;
        match e.kind {
            kind::LAYER_COLLECTION | kind::VIEW_COLLECTION_BASE => {
                self.main.dna::<dna::LayerCollection>(e.direct?).ok().map(|l| l.collection)
            }
            _ => None,
        }
    }

    /// `outliner_sort_custom`: by the numbers things got by being dragged, then by name. The
    /// original also numbers them anew here; ours do when something is dragged.
    fn sort_custom(&mut self, parent: Option<usize>, places: &SortPlaces) {
        let mut list = match parent {
            Some(p) => self.tree.elements.get(p).map(|e| e.children.clone()).unwrap_or_default(),
            None => self.tree.roots.clone(),
        };
        // The nearest collection above, and whether these hang under an object.
        let mut above = parent;
        let mut collection = None;
        while let Some(p) = above.filter(|_| collection.is_none()) {
            collection = self.collection_of(p);
            above = self.tree.elements.get(p).and_then(|e| e.parent);
        }
        let of_object =
            |i: usize| self.tree.elements.get(i).is_some_and(|e| e.kind == kind::SOME_ID && e.code == OBJECT);
        let parented = parent.is_some_and(|p| self.collection_of(p).is_none() && of_object(p));
        if let Some(collection) = collection {
            let place = |i: usize| -> i32 {
                let found = if of_object(i) {
                    self.tree.elements.get(i).and_then(|e| e.id).and_then(|ob| {
                        let at = places.objects.get(&(collection, ob.addr)).or_else(|| places.anywhere.get(&ob.addr));
                        at.map(|[plain, under]| if parented { *under } else { *plain })
                    })
                } else {
                    self.collection_of(i).and_then(|c| places.collections.get(&(collection, c)).copied())
                };
                found.filter(|n| *n >= 0).unwrap_or(i32::MAX)
            };
            let name = |i: usize| self.tree.elements.get(i).map_or("", |e| e.name.as_str());
            let outside = |i: usize| self.tree.elements.get(i).is_some_and(|e| e.outside);
            let sorts = |i: usize| of_object(i) || self.collection_of(i).is_some();
            list.sort_by(|&a, &b| {
                if !sorts(a) || !sorts(b) {
                    return Ordering::Equal;
                }
                place(a).cmp(&place(b)).then_with(|| match (of_object(a), of_object(b)) {
                    (true, true) => outside(a).cmp(&outside(b)).then_with(|| strcasecmp_natural(name(a), name(b))),
                    (true, false) => Ordering::Greater,
                    (false, true) => Ordering::Less,
                    (false, false) => strcasecmp_natural(name(a), name(b)),
                })
            });
        }
        for c in list.clone() {
            self.sort_custom(Some(c), places);
        }
        match parent.and_then(|p| self.tree.elements.get_mut(p)) {
            Some(e) => e.children = list,
            None => self.tree.roots = list,
        }
    }

    /// `outliner_sync_selection`: lines of selected objects are marked.
    fn sync_selection(&mut self) {
        let active = self.tree.active.object;
        for e in &self.tree.elements {
            let base = e.direct.filter(|_| e.kind == kind::SOME_ID && e.code == OBJECT);
            let selected = base.and_then(|b| self.main.dna::<dna::Base>(b).ok()).is_some_and(|b| b.flag & 1 != 0);
            self.store.set(e.store, store_flag::SELECTED, selected);
            self.store.set(e.store, store_flag::ACTIVE, base.is_some() && active.is_some() && e.id == active);
        }
    }
}

impl Tree {
    /// `outliner_build_tree` for the View Layer display.
    #[must_use]
    pub fn build(reader: &Reader<'_, '_>, c: &Context, store: &mut Store) -> Option<Tree> {
        let main = reader.rna.main().ok()?;
        let space = main.dna::<dna::SpaceOutliner>(c.space?).ok()?;
        for e in &mut store.all {
            e.used = 0;
        }
        let (scene, current) = (reader.scene()?, reader.view_layer()?);
        let layers = main.dna::<dna::Scene>(scene).ok()?;
        let follow = |from, to: Ptr| if to.is_null() { None } else { main.find(from, to) };
        let active = Active {
            scene: Some(scene),
            view_layer: Some(current),
            object: reader.active_object(),
            collection: follow(current, main.dna::<dna::ViewLayer>(current).ok()?.active_collection),
            camera: follow(scene, layers.camera),
        };
        let mut b = Build {
            main,
            reader,
            store,
            tree: Tree { active, ..Tree::default() },
            bases: HashMap::new(),
            filter: space.filter,
            restrict: space.show_restrict_flags,
        };
        for layer in list_items(main, scene, &layers.view_layers) {
            if space.filter & filter::NO_VIEW_LAYERS != 0 {
                if layer == current {
                    b.view_layer(scene, layer, None);
                }
                continue;
            }
            let name = main.dna::<dna::ViewLayer>(layer).map(|l| dna::str_of(&l.name).into_owned()).unwrap_or_default();
            let (te, known) = b.add(None, kind::R_LAYER, scene, 0, name, Icon::RENDER_RESULT, Some(layer));
            if !known {
                b.open(te);
            }
            b.view_layer(scene, layer, Some(te));
        }
        match space.sort_method {
            sort_method::ALPHA => b.sort(None),
            sort_method::CUSTOM => {
                let places = b.sort_places(scene);
                b.sort_custom(None, &places);
            }
            _ => {}
        }
        // `outliner_sync_selection`, as drawing runs it: only when something else changed the
        // selection; what the Outliner selected itself keeps its marks.
        if !b.store.synced {
            b.sync_selection();
            b.store.synced = true;
        }
        Some(b.tree)
    }

    /// The lines that show, from the top, with how far in each is.
    #[must_use]
    pub fn lines(&self, store: &Store) -> Vec<(usize, i32)> {
        fn add(t: &Tree, store: &Store, list: &[usize], depth: i32, out: &mut Vec<(usize, i32)>) {
            for i in list {
                let Some(e) = t.elements.get(*i) else { continue };
                out.push((*i, depth));
                if store.flag(e.store) & store_flag::CLOSED == 0 {
                    add(t, store, &e.children, depth + 1, out);
                }
            }
        }
        let mut out = Vec::new();
        add(self, store, &self.roots, 0, &mut out);
        out
    }

    /// `outliner_flag_set` over the whole tree: whether any element changed.
    pub fn flag_set(&self, store: &mut Store, flag: i16, on: bool) -> bool {
        let mut changed = false;
        for e in &self.elements {
            let old = store.flag(e.store);
            store.set(e.store, flag, on);
            changed |= store.flag(e.store) != old;
        }
        changed
    }

    /// `outliner_is_element_visible`: every line above it is open.
    #[must_use]
    pub fn is_visible(&self, store: &Store, mut at: usize) -> bool {
        while let Some(p) = self.elements.get(at).and_then(|e| e.parent) {
            if self.elements.get(p).is_some_and(|e| store.flag(e.store) & store_flag::CLOSED != 0) {
                return false;
            }
            at = p;
        }
        true
    }

    /// The element above with an object (`outliner_search_back_te(te, ID_OB)`).
    #[must_use]
    pub fn object_element_above(&self, mut at: usize) -> Option<usize> {
        loop {
            at = self.elements.get(at)?.parent?;
            let e = self.elements.get(at)?;
            if e.kind == kind::SOME_ID && e.code == OBJECT {
                return Some(at);
            }
        }
    }

    /// The object an element is in (`outliner_search_back`).
    #[must_use]
    pub fn object_above(&self, mut at: usize) -> Option<DataPtr> {
        loop {
            at = self.elements.get(at)?.parent?;
            let e = self.elements.get(at)?;
            if e.kind == kind::SOME_ID && e.code == OBJECT {
                return e.id;
            }
        }
    }
}
