// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from PointerRNA, CollectionPropertyIterator and ParameterList of
// source/blender/makesrna/RNA_types.hh (v5.3.1) and the pointer functions of
// source/blender/makesrna/intern/rna_access.cc.

//! Pointers to data with their type, and the context properties are read and written in.

use crate::callbacks::{Res, RnaError};
use crate::data::{DataPtr, RnaData};
use crate::internal_types::{BlenderRna, FuncId, PropId, StructId};
use crate::types::EnumPropertyItem;
use dna::DnaStruct;
use rustc_hash::FxHashMap;
use std::sync::{Arc, Mutex, PoisonError};

/// What a [`PointerRna`] points at.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Data {
    #[default]
    Null,
    /// A DNA struct (or an ID property).
    Dna(DataPtr),
    /// All the data (`Main *`).
    Main,
    /// A struct type, property or function: what `bl_rna` gives.
    Struct(StructId),
    Prop(PropId),
    Func(FuncId),
    EnumItem(Arc<EnumPropertyItem>),
    /// The RNA itself (`BlenderRNA *`).
    BlenderRna,
    /// Something the program has a table of and files don't, by its number: a studio light.
    Number(i32),
}

/// A property of a struct, or an ID property used as one (`PropertyRNA *`, which the original
/// tells apart by a magic number).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PropRef {
    Rna(PropId),
    /// The address of an `IDProperty`.
    Id(DataPtr),
}

impl From<PropId> for PropRef {
    fn from(p: PropId) -> PropRef {
        PropRef::Rna(p)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AncestorPointerRna {
    pub type_: StructId,
    pub data: Data,
}

/// Some data, its type and the ID owning it (`PointerRNA`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PointerRna {
    pub owner_id: Option<DataPtr>,
    pub type_: Option<StructId>,
    pub data: Data,
    /// The data it was reached through, the closest last.
    pub ancestors: Vec<AncestorPointerRna>,
}

impl PointerRna {
    /// `RNA_pointer_create_discrete`, without refining the type ([`Rna::pointer_create`] does).
    #[must_use]
    pub fn new(owner_id: Option<DataPtr>, type_: StructId, data: Data) -> PointerRna {
        PointerRna { owner_id, type_: Some(type_), data, ancestors: Vec::new() }
    }

    #[must_use]
    pub fn is_null(&self) -> bool {
        self.data == Data::Null
    }

    /// The DNA data pointed at.
    pub fn dna(&self) -> Res<DataPtr> {
        if let Data::Dna(at) = self.data { Ok(at) } else { Err(RnaError::NoData) }
    }

    /// `PointerRNA::parent`.
    #[must_use]
    pub fn parent(&self) -> PointerRna {
        match self.ancestors.last() {
            Some(a) => PointerRna::new(self.owner_id, a.type_, a.data.clone()),
            None => PointerRna::default(),
        }
    }
}

/// Decides whether an item of a collection is left out (`IteratorSkipFunc`).
pub type IteratorSkip = fn(&Rna, &CollectionPropertyIterator, DataPtr) -> bool;

/// The state of going through a collection.
#[derive(Clone, Debug, Default)]
pub enum IterState {
    #[default]
    None,
    /// `rna_iterator_array_*`: `at` is the current element.
    Array { at: DataPtr, index: i32, length: i32, itemsize: u32, skip: Option<IteratorSkip> },
    /// `rna_iterator_listbase_*`.
    ListBase { link: Option<DataPtr>, flag: i32, skip: Option<IteratorSkip> },
    /// `CountIterator`.
    Count { item: i32 },
    /// Items gathered beforehand.
    Items { items: Arc<[PointerRna]>, index: usize },
}

/// A collection's current item (`CollectionPropertyIterator`).
#[derive(Clone, Debug)]
pub struct CollectionPropertyIterator {
    pub parent: PointerRna,
    pub prop: PropRef,
    pub internal: IterState,
    pub idprop: bool,
    /// The level of the struct whose properties are listed, for properties of properties.
    pub level: i32,
    pub ptr: PointerRna,
    pub valid: bool,
}

/// The value of a parameter of a function call.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum Value {
    #[default]
    None,
    Bool(bool),
    Int(i32),
    Float(f32),
    String(Vec<u8>),
    Pointer(PointerRna),
    Collection(Vec<PointerRna>),
    BoolArray(Vec<bool>),
    IntArray(Vec<i32>),
    FloatArray(Vec<f32>),
}

/// The parameters of a function call, in order, with its outputs (`ParameterList`).
#[derive(Clone, Debug, PartialEq)]
pub struct ParameterList {
    pub func: FuncId,
    pub values: Vec<(PropId, Value)>,
}

/// What changing a property asks of the rest of the program; the window manager and the
/// dependency graph take these from [`Rna::events`].
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum UpdateEvent {
    /// `WM_main_add_notifier(type, id)`.
    Notifier { type_: i32, id: Option<DataPtr> },
    /// `DEG_id_tag_update(id, flags)`.
    IdTagUpdate { id: DataPtr, flags: i32 },
    /// `DEG_relations_tag_update(bmain)`.
    RelationsTagUpdate,
    /// `BKE_view_layer_need_resync_tag(view_layer)`: its bases are made again from its
    /// collections before they are next used.
    ViewLayerNeedResync { view_layer: DataPtr },
    /// `BKE_collection_object_cache_free(bmain, collection, 0)`.
    CollectionObjectCacheFree { collection: DataPtr },
    /// `BKE_main_collection_sync(bmain)`; with `remap`, `BKE_main_collection_sync_remap(bmain)`.
    MainCollectionSync { remap: bool },
    /// `FOREACH_OBJECT_BEGIN (bmain, scene, view_layer, ob)` with `DEG_id_tag_update(&ob->id,
    /// flags)`: each object of the view layer once it is synced again, which only the program can do.
    ViewLayerObjectsTagUpdate { scene: DataPtr, view_layer: DataPtr, flags: i32 },
    /// `WM_msg_publish_rna(mbus, ptr, prop)`; no `data` for what isn't the file's.
    MsgPublishRna { owner: Option<DataPtr>, data: Option<DataPtr>, type_: Option<StructId>, prop: Option<PropId> },
    /// `ED_view3d_stop_render_preview`, for the main regions of the editor's area.
    ViewStopRenderPreview { view: DataPtr },
    /// `WM_msg_publish_rna_prop(mbus, owner, data, type, prop)`.
    MsgPublishRnaProp { owner: DataPtr, data: DataPtr, type_: &'static str, prop: &'static str },
    /// `WM_msg_subscribe_rna_params` of a script: the owner `by` wants its function `subscriber` called.
    MsgSubscribeRna {
        owner: Option<DataPtr>,
        data: Option<DataPtr>,
        type_: Option<StructId>,
        prop: Option<PropId>,
        by: u32,
        subscriber: u32,
    },
    /// `WM_msgbus_clear_by_owner` for the owner `by` of a script.
    MsgClearByOwner { by: u32 },
    /// `ED_area_tag_redraw` or `ED_region_tag_redraw`.
    TagRedraw { at: DataPtr },
}

/// `eReportType`, for the messages callbacks leave.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReportType {
    Info,
    Warning,
    Error,
}

/// What callbacks read of `bContext`: where the pointer is and what is active there.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ContextPointers {
    pub window_manager: Option<DataPtr>,
    pub window: Option<DataPtr>,
    pub workspace: Option<DataPtr>,
    pub screen: Option<DataPtr>,
    /// The user's settings (`U`).
    pub preferences: Option<DataPtr>,
    pub area: Option<DataPtr>,
    pub region: Option<DataPtr>,
    /// The editor the area shows (`CTX_wm_space_data`).
    pub space: Option<DataPtr>,
    pub scene: Option<DataPtr>,
    pub view_layer: Option<DataPtr>,
    /// The active object.
    pub object: Option<DataPtr>,
}

enum MainRef<'a> {
    None,
    Shared(&'a dyn RnaData),
    Exclusive(&'a mut dyn RnaData),
}

/// The definitions and the data, for reading and writing properties.
///
/// What the original's callbacks take as `Main *`, `bContext *` and `ReportList *` is here.
/// A context made with [`Rna::new`] only reads: every write fails with [`RnaError::ReadOnly`].
pub struct Rna<'a> {
    pub brna: &'a BlenderRna,
    main: MainRef<'a>,
    /// What is active, for callbacks that ask `bContext`. `None` as the original's null context:
    /// menus then have every item they can have.
    pub context: Option<ContextPointers>,
    pub events: Vec<UpdateEvent>,
    pub reports: Vec<(ReportType, String)>,
    derived: Mutex<Derived>,
}

/// What was computed of data, by the data and what it is.
type Derived = FxHashMap<(DataPtr, &'static str), Arc<Vec<[f32; 3]>>>;

impl<'a> Rna<'a> {
    /// For reading.
    #[must_use]
    pub fn new(brna: &'a BlenderRna, main: &'a dyn RnaData) -> Rna<'a> {
        Rna {
            brna,
            main: MainRef::Shared(main),
            context: None,
            events: Vec::new(),
            reports: Vec::new(),
            derived: Mutex::default(),
        }
    }

    /// For reading and writing.
    #[must_use]
    pub fn new_mut(brna: &'a BlenderRna, main: &'a mut dyn RnaData) -> Rna<'a> {
        Rna {
            brna,
            main: MainRef::Exclusive(main),
            context: None,
            events: Vec::new(),
            reports: Vec::new(),
            derived: Mutex::default(),
        }
    }

    /// Without any data: definitions only.
    #[must_use]
    pub fn definitions(brna: &'a BlenderRna) -> Rna<'a> {
        Rna {
            brna,
            main: MainRef::None,
            context: None,
            events: Vec::new(),
            reports: Vec::new(),
            derived: Mutex::default(),
        }
    }

    pub fn main(&self) -> Res<&dyn RnaData> {
        match &self.main {
            MainRef::None => Err(RnaError::NoData),
            MainRef::Shared(m) => Ok(*m),
            MainRef::Exclusive(m) => Ok(&**m),
        }
    }

    /// The data, to write. What [`Rna::derived`] keeps is forgotten, whatever is written.
    pub fn main_mut(&mut self) -> Res<&mut dyn RnaData> {
        self.derived.get_mut().unwrap_or_else(PoisonError::into_inner).clear();
        match &mut self.main {
            MainRef::None => Err(RnaError::NoData),
            MainRef::Shared(_) => Err(RnaError::ReadOnly),
            MainRef::Exclusive(m) => Ok(&mut **m),
        }
    }

    /// Vectors computed for a whole data-block at once, such as a mesh's normals: made when first
    /// asked for and kept until something is written (the caches of the original's `Mesh::runtime`).
    pub fn derived(
        &self,
        of: DataPtr,
        what: &'static str,
        make: impl FnOnce() -> Res<Vec<[f32; 3]>>,
    ) -> Res<Arc<Vec<[f32; 3]>>> {
        let kept = || self.derived.lock().unwrap_or_else(PoisonError::into_inner);
        let found = kept().get(&(of, what)).cloned();
        if let Some(found) = found {
            return Ok(found);
        }
        let made = Arc::new(make()?);
        kept().insert((of, what), Arc::clone(&made));
        Ok(made)
    }

    /// The DNA struct a pointer is at.
    pub fn dna<T: DnaStruct>(&self, ptr: &PointerRna) -> Res<&T> {
        self.main()?.dna(ptr.dna()?)
    }

    pub fn dna_mut<T: DnaStruct>(&mut self, ptr: &PointerRna) -> Res<&mut T> {
        let at = ptr.dna()?;
        self.main_mut()?.dna_mut(at)
    }

    /// The ID owning the pointer's data, as its DNA struct.
    pub fn id<T: DnaStruct>(&self, ptr: &PointerRna) -> Res<&T> {
        self.main()?.dna(ptr.owner_id.ok_or(RnaError::NoData)?)
    }

    pub fn id_mut<T: DnaStruct>(&mut self, ptr: &PointerRna) -> Res<&mut T> {
        let at = ptr.owner_id.ok_or(RnaError::NoData)?;
        self.main_mut()?.dna_mut(at)
    }

    pub fn report(&mut self, type_: ReportType, message: impl Into<String>) {
        self.reports.push((type_, message.into()));
    }

    /// `WM_main_add_notifier`.
    pub fn add_notifier(&mut self, type_: i32, id: Option<DataPtr>) {
        self.events.push(UpdateEvent::Notifier { type_, id });
    }

    /// `DEG_id_tag_update`.
    pub fn id_tag_update(&mut self, id: DataPtr, flags: i32) {
        self.events.push(UpdateEvent::IdTagUpdate { id, flags });
    }

    /// `DEG_relations_tag_update`.
    pub fn relations_tag_update(&mut self) {
        self.events.push(UpdateEvent::RelationsTagUpdate);
    }
}
