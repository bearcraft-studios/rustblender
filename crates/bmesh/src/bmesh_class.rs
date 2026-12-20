// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/bmesh_class.hh, intern/bmesh_inline.hh, the element pools of
// intern/bmesh_mesh.cc and the order of blenlib/intern/BLI_mempool.cc (v5.3.1).

//! The structure of a mesh being edited: vertices, edges, loops (a face's corners) and faces that
//! know each other. The original links them with pointers into memory pools; here every kind lives in
//! one arena and links are indices into it, which stay the same while the element lives.
//!
//! Three kinds of circular lists hold a mesh together: the edges around a vertex (its *disk*), the
//! loops of all faces that use an edge (its *radial* list) and the loops of a face in order.

use crate::bmesh_error::BMOpError;
use crate::customdata::CustomData;
use std::ops::{Index, IndexMut};

/// `BMHeader.htype`: element kinds, also used as a set of them.
pub const BM_VERT: u8 = 1;
pub const BM_EDGE: u8 = 2;
pub const BM_LOOP: u8 = 4;
pub const BM_FACE: u8 = 8;
pub const BM_ALL: u8 = BM_VERT | BM_EDGE | BM_LOOP | BM_FACE;
pub const BM_ALL_NOLOOP: u8 = BM_VERT | BM_EDGE | BM_FACE;

/// `BMHeader.hflag`.
pub const BM_ELEM_SELECT: u8 = 1 << 0;
pub const BM_ELEM_HIDDEN: u8 = 1 << 1;
pub const BM_ELEM_SEAM: u8 = 1 << 2;
/// Faces and edges; an edge without it is sharp.
pub const BM_ELEM_SMOOTH: u8 = 1 << 3;
/// Free for tools; assume it is dirty.
pub const BM_ELEM_TAG: u8 = 1 << 4;
/// A loop's vertex, or a face, selected in the UV editor.
pub const BM_ELEM_SELECT_UV: u8 = 1 << 5;
pub const BM_ELEM_TAG_ALT: u8 = 1 << 6;
/// For the low level functions, which leave it clear.
pub const BM_ELEM_INTERNAL_TAG: u8 = 1 << 7;
/// A loop's edge selected in the UV editor (loops have no seam).
pub const BM_ELEM_SELECT_UV_EDGE: u8 = BM_ELEM_SEAM;

/// `BMHeader.api_flag`: marks of the structure's own functions, clean between calls.
pub(crate) const FLAG_JF: u8 = 1 << 0;
pub(crate) const FLAG_MF: u8 = 1 << 1;
pub(crate) const FLAG_MV: u8 = 1 << 1;
pub(crate) const FLAG_OVERLAP: u8 = 1 << 2;
pub(crate) const FLAG_WALK: u8 = 1 << 3;
pub(crate) const FLAG_WALK_ALT: u8 = 1 << 4;

/// `BMesh.selectmode`.
pub const SCE_SELECT_VERTEX: i16 = 1 << 0;
pub const SCE_SELECT_EDGE: i16 = 1 << 1;
pub const SCE_SELECT_FACE: i16 = 1 << 2;

/// `BM_NGON_MAX`.
pub const BM_NGON_MAX: usize = 100_000;
/// `BM_THREAD_LIMIT`: fewer elements than this stay on one thread.
pub const BM_THREAD_LIMIT: usize = 10_000;

/// The index of an element in its arena.
pub trait ElemId: Copy + Eq + std::fmt::Debug {
    const NONE: Self;
    fn from_slot(slot: usize) -> Self;
    fn slot(self) -> usize;
}

macro_rules! elem_ids {
    ($($(#[$doc:meta])* $name:ident),+) => {$(
        $(#[$doc])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[repr(transparent)]
        pub struct $name(u32);

        impl $name {
            /// No element: the original's null pointer.
            pub const NONE: Self = Self(u32::MAX);

            #[inline]
            #[must_use]
            pub fn is_none(self) -> bool {
                self.0 == u32::MAX
            }

            #[inline]
            #[must_use]
            pub fn is_some(self) -> bool {
                self.0 != u32::MAX
            }

            /// `None` for [`Self::NONE`].
            #[inline]
            #[must_use]
            pub fn opt(self) -> Option<Self> {
                self.is_some().then_some(self)
            }
        }

        impl ElemId for $name {
            const NONE: Self = Self(u32::MAX);

            #[inline]
            fn from_slot(slot: usize) -> Self {
                Self(u32::try_from(slot).unwrap_or(u32::MAX))
            }

            #[inline]
            fn slot(self) -> usize {
                self.0 as usize
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::NONE
            }
        }

        impl From<Option<$name>> for $name {
            fn from(id: Option<Self>) -> Self {
                id.unwrap_or(Self::NONE)
            }
        }

        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self.opt() {
                    Some(id) => write!(f, concat!(stringify!($name), "({})"), id.0),
                    None => f.write_str(concat!(stringify!($name), "(none)")),
                }
            }
        }
    )+};
}

elem_ids! {
    /// A vertex (`BMVert *`).
    VertId,
    /// An edge (`BMEdge *`).
    EdgeId,
    /// A loop: a face's corner with the edge after it (`BMLoop *`).
    LoopId,
    /// A face (`BMFace *`).
    FaceId
}

/// Any element (`BMElem *`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum Elem {
    Vert(VertId),
    Edge(EdgeId),
    Loop(LoopId),
    Face(FaceId),
}

impl Elem {
    /// `BM_VERT`, `BM_EDGE`, `BM_LOOP` or `BM_FACE`.
    #[must_use]
    pub fn htype(self) -> u8 {
        match self {
            Self::Vert(_) => BM_VERT,
            Self::Edge(_) => BM_EDGE,
            Self::Loop(_) => BM_LOOP,
            Self::Face(_) => BM_FACE,
        }
    }

    #[must_use]
    pub fn vert(self) -> Option<VertId> {
        if let Self::Vert(v) = self { Some(v) } else { None }
    }

    #[must_use]
    pub fn edge(self) -> Option<EdgeId> {
        if let Self::Edge(e) = self { Some(e) } else { None }
    }

    #[must_use]
    pub fn face(self) -> Option<FaceId> {
        if let Self::Face(f) = self { Some(f) } else { None }
    }
}

impl From<VertId> for Elem {
    fn from(v: VertId) -> Self {
        Self::Vert(v)
    }
}

impl From<EdgeId> for Elem {
    fn from(e: EdgeId) -> Self {
        Self::Edge(e)
    }
}

impl From<LoopId> for Elem {
    fn from(l: LoopId) -> Self {
        Self::Loop(l)
    }
}

impl From<FaceId> for Elem {
    fn from(f: FaceId) -> Self {
        Self::Face(f)
    }
}

/// `BMHeader` without the pointer to custom data: that is found by the element's place in the arena.
#[derive(Clone, Copy, Debug)]
pub struct Head {
    /// The element's place in the mesh's order, when `BMesh::elem_index_dirty` doesn't say otherwise;
    /// tools use it for numbers of their own too.
    pub index: i32,
    /// 0 for an unused place.
    pub(crate) htype: u8,
    pub hflag: u8,
    pub(crate) api_flag: u8,
}

const fn head(htype: u8, hflag: u8) -> Head {
    Head { index: -1, htype, hflag, api_flag: 0 }
}

/// What every kind of element has.
pub trait Element: Copy + Send + Sync {
    type Id: ElemId;
    const NULL: Self;
    fn head(&self) -> &Head;
    fn head_mut(&mut self) -> &mut Head;
}

macro_rules! element {
    ($name:ident, $id:ty, $null:expr) => {
        impl Element for $name {
            type Id = $id;
            const NULL: Self = $null;

            fn head(&self) -> &Head {
                &self.head
            }

            fn head_mut(&mut self) -> &mut Head {
                &mut self.head
            }
        }

        impl $name {
            /// `BM_elem_flag_test`: any of `hflag` is set.
            #[inline]
            #[must_use]
            pub fn test(&self, hflag: u8) -> bool {
                self.head.hflag & hflag != 0
            }

            /// `BM_elem_flag_enable`.
            #[inline]
            pub fn enable(&mut self, hflag: u8) {
                self.head.hflag |= hflag;
            }

            /// `BM_elem_flag_disable`.
            #[inline]
            pub fn disable(&mut self, hflag: u8) {
                self.head.hflag &= !hflag;
            }

            /// `BM_elem_flag_set`.
            #[inline]
            pub fn set(&mut self, hflag: u8, value: bool) {
                if value {
                    self.enable(hflag);
                } else {
                    self.disable(hflag);
                }
            }

            /// `BM_elem_index_get`.
            #[inline]
            #[must_use]
            pub fn index(&self) -> i32 {
                self.head.index
            }

            /// [`Self::index`] for use in an array; a huge number when it is not set.
            #[inline]
            #[must_use]
            pub fn uindex(&self) -> usize {
                usize::try_from(self.head.index).unwrap_or(usize::MAX)
            }

            /// `BM_elem_index_set`.
            #[inline]
            pub fn set_index(&mut self, index: usize) {
                self.head.index = i32::try_from(index).unwrap_or(-1);
            }

            #[inline]
            pub(crate) fn api_test(&self, flag: u8) -> bool {
                self.head.api_flag & flag != 0
            }

            #[inline]
            pub(crate) fn api_enable(&mut self, flag: u8) {
                self.head.api_flag |= flag;
            }

            #[inline]
            pub(crate) fn api_disable(&mut self, flag: u8) {
                self.head.api_flag &= !flag;
            }
        }
    };
}

/// `BMVert`.
#[derive(Clone, Copy, Debug)]
pub struct BMVert {
    pub head: Head,
    pub co: [f32; 3],
    pub no: [f32; 3],
    /// Any edge of the vertex, the start of its disk list; none for a loose vertex.
    pub e: EdgeId,
}

element!(BMVert, VertId, BMVert { head: head(0, 0), co: [0.0; 3], no: [0.0; 3], e: EdgeId::NONE });

/// `BMDiskLink`: an edge's neighbours in the disk list of one of its vertices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiskLink {
    pub next: EdgeId,
    pub prev: EdgeId,
}

impl DiskLink {
    pub const NONE: Self = Self { next: EdgeId::NONE, prev: EdgeId::NONE };
}

/// `BMEdge`.
#[derive(Clone, Copy, Debug)]
pub struct BMEdge {
    pub head: Head,
    pub v1: VertId,
    pub v2: VertId,
    /// Any loop on the edge, the start of its radial list; none for a wire edge.
    pub l: LoopId,
    pub v1_disk_link: DiskLink,
    pub v2_disk_link: DiskLink,
}

element!(
    BMEdge,
    EdgeId,
    BMEdge {
        head: head(0, 0),
        v1: VertId::NONE,
        v2: VertId::NONE,
        l: LoopId::NONE,
        v1_disk_link: DiskLink::NONE,
        v2_disk_link: DiskLink::NONE,
    }
);

impl BMEdge {
    /// `BM_vert_in_edge`.
    #[inline]
    #[must_use]
    pub fn has_vert(&self, v: VertId) -> bool {
        self.v1 == v || self.v2 == v
    }

    /// `BM_verts_in_edge`.
    #[inline]
    #[must_use]
    pub fn has_verts(&self, v1: VertId, v2: VertId) -> bool {
        (self.v1 == v1 && self.v2 == v2) || (self.v1 == v2 && self.v2 == v1)
    }

    /// `BM_edge_other_vert`: the vertex that isn't `v`; none when `v` isn't in the edge.
    #[inline]
    #[must_use]
    pub fn other_vert(&self, v: VertId) -> VertId {
        if self.v1 == v {
            self.v2
        } else if self.v2 == v {
            self.v1
        } else {
            VertId::NONE
        }
    }

    /// `bmesh_disk_edge_link_from_vert`.
    #[inline]
    pub(crate) fn disk_link(&self, v: VertId) -> &DiskLink {
        if v == self.v2 { &self.v2_disk_link } else { &self.v1_disk_link }
    }

    #[inline]
    pub(crate) fn disk_link_mut(&mut self, v: VertId) -> &mut DiskLink {
        if v == self.v2 { &mut self.v2_disk_link } else { &mut self.v1_disk_link }
    }
}

/// `BMLoop`.
#[derive(Clone, Copy, Debug)]
pub struct BMLoop {
    pub head: Head,
    /// The corner's vertex.
    pub v: VertId,
    /// The edge from this vertex to the next loop's.
    pub e: EdgeId,
    pub f: FaceId,
    /// The other loops on `e`; their faces may wind the other way.
    pub radial_next: LoopId,
    pub radial_prev: LoopId,
    /// The other loops of the face in winding order.
    pub next: LoopId,
    pub prev: LoopId,
}

element!(
    BMLoop,
    LoopId,
    BMLoop {
        head: head(0, 0),
        v: VertId::NONE,
        e: EdgeId::NONE,
        f: FaceId::NONE,
        radial_next: LoopId::NONE,
        radial_prev: LoopId::NONE,
        next: LoopId::NONE,
        prev: LoopId::NONE,
    }
);

/// `BMFace`.
#[derive(Clone, Copy, Debug)]
pub struct BMFace {
    pub head: Head,
    pub l_first: LoopId,
    /// The number of loops.
    pub len: usize,
    pub no: [f32; 3],
    /// The material slot.
    pub mat_nr: i16,
}

element!(BMFace, FaceId, BMFace { head: head(0, 0), l_first: LoopId::NONE, len: 0, no: [0.0; 3], mat_nr: 0 });

impl BMVert {
    pub(crate) const NEW: Self = Self { head: head(BM_VERT, 0), ..Self::NULL };
}

impl BMEdge {
    pub(crate) const NEW: Self = Self { head: head(BM_EDGE, BM_ELEM_SMOOTH), ..Self::NULL };
}

impl BMLoop {
    pub(crate) const NEW: Self = Self { head: head(BM_LOOP, 0), ..Self::NULL };
}

impl BMFace {
    pub(crate) const NEW: Self = Self { head: head(BM_FACE, 0), ..Self::NULL };
}

/// How many elements a pool of the original holds per chunk of memory (`BLI_mempool_create`), which
/// decides when freeing the last element starts the order of new ones over.
const fn chunk_len(elem_size: usize, wanted: usize) -> usize {
    const CHUNK_OVERHEAD: usize = 16;
    ((wanted * elem_size).next_power_of_two() - CHUNK_OVERHEAD) / elem_size
}

/// The arena of one kind of element. New elements take places in the order the original's
/// `BLI_mempool` hands out memory: the place freed last first, then the next unused one. The order of
/// a mesh's elements is the order of their places, so results come out in the original's order.
#[derive(Clone, Debug)]
pub struct Pool<T: Element> {
    items: Vec<T>,
    /// Freed places, the last one is used first.
    free: Vec<T::Id>,
    used: usize,
    chunk_len: usize,
    chunks: usize,
    null: T,
    /// What a bad index writes to.
    spare: T,
}

impl<T: Element> Pool<T> {
    /// `elem_size` is the size of the original's struct in bytes.
    fn new(elem_size: usize, elem_num: usize, per_chunk: usize) -> Self {
        let chunks = match elem_num {
            0 => 0,
            n if n <= per_chunk => 1,
            n => n / per_chunk + 1,
        };
        Self {
            items: Vec::with_capacity(elem_num),
            free: Vec::new(),
            used: 0,
            chunk_len: chunk_len(elem_size, per_chunk),
            chunks,
            null: T::NULL,
            spare: T::NULL,
        }
    }

    /// The number of elements.
    #[inline]
    #[must_use]
    pub fn len(&self) -> usize {
        self.used
    }

    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.used == 0
    }

    /// One more than the highest place in the arena: the size of arrays by place.
    #[inline]
    #[must_use]
    pub fn places(&self) -> usize {
        self.items.len()
    }

    /// `BLI_mempool_alloc`.
    pub(crate) fn alloc(&mut self, item: T) -> T::Id {
        self.used += 1;
        if let Some(id) = self.free.pop() {
            self[id] = item;
            return id;
        }
        let slot = self.items.len();
        if slot >= self.chunks * self.chunk_len {
            self.chunks += 1;
        }
        self.items.push(item);
        T::Id::from_slot(slot)
    }

    /// Puts many elements into an empty arena at once, as if they were allocated one by one.
    pub(crate) fn fill(&mut self, items: Vec<T>) {
        debug_assert!(self.items.is_empty());
        self.used = items.len();
        self.chunks = self.chunks.max(items.len().div_ceil(self.chunk_len));
        self.items = items;
    }

    /// `BLI_mempool_free`. The element's contents stay readable until its place is used again.
    pub(crate) fn free(&mut self, id: T::Id) {
        let Some(item) = self.items.get_mut(id.slot()).filter(|i| i.head().htype != 0) else {
            debug_assert!(false, "{id:?} is freed twice");
            return;
        };
        item.head_mut().htype = 0;
        self.used -= 1;
        self.free.push(id);
        if self.used == 0 && self.chunks > 1 {
            // Nothing is in use: the original keeps the first chunk and starts over.
            self.chunks = 1;
            self.free.clear();
            self.items.clear();
        }
    }

    /// The element exists (its place is in use).
    #[must_use]
    pub fn contains(&self, id: T::Id) -> bool {
        self.items.get(id.slot()).is_some_and(|i| i.head().htype != 0)
    }

    /// Every element in the mesh's order.
    pub fn ids(&self) -> impl Iterator<Item = T::Id> + '_ {
        self.items.iter().enumerate().filter(|(_, i)| i.head().htype != 0).map(|(slot, _)| T::Id::from_slot(slot))
    }

    /// Every element in the mesh's order.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.items.iter().filter(|i| i.head().htype != 0)
    }

    /// Every element in the mesh's order, to change it.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.items.iter_mut().filter(|i| i.head().htype != 0)
    }

    /// All places, unused ones (`htype` 0) included, for work on many threads.
    pub(crate) fn items(&self) -> &[T] {
        &self.items
    }

    pub(crate) fn items_mut(&mut self) -> &mut [T] {
        &mut self.items
    }

    /// `BM_iter_step` over the whole mesh: the next element in use from `*at` on, which starts at 0.
    /// The mesh may change between steps; elements added after the last one given are still met.
    #[inline]
    pub fn step(&self, at: &mut usize) -> Option<T::Id> {
        while let Some(item) = self.items.get(*at) {
            let slot = *at;
            *at += 1;
            if item.head().htype != 0 {
                return Some(T::Id::from_slot(slot));
            }
        }
        None
    }

    /// `BM_ITER_MESH_MUTABLE`.
    pub(crate) fn iter_mutable(&self) -> IterMutable<T> {
        let mut at = 0;
        IterMutable { next: self.step(&mut at), at }
    }
}

/// A walk over the mesh that finds the next element before the one it gives is looked at, so that one
/// may be removed.
pub(crate) struct IterMutable<T: Element> {
    next: Option<T::Id>,
    at: usize,
}

impl<T: Element> IterMutable<T> {
    pub(crate) fn step(&mut self, pool: &Pool<T>) -> Option<T::Id> {
        let this = self.next?;
        self.next = pool.step(&mut self.at);
        Some(this)
    }
}

impl<T: Element> Index<T::Id> for Pool<T> {
    type Output = T;

    #[inline]
    fn index(&self, id: T::Id) -> &T {
        debug_assert!(id.slot() < self.items.len(), "{id:?} of {}", self.items.len());
        self.items.get(id.slot()).unwrap_or(&self.null)
    }
}

impl<T: Element> IndexMut<T::Id> for Pool<T> {
    #[inline]
    fn index_mut(&mut self, id: T::Id) -> &mut T {
        debug_assert!(id.slot() < self.items.len(), "{id:?} of {}", self.items.len());
        match self.items.get_mut(id.slot()) {
            Some(item) => item,
            None => {
                self.spare = T::NULL;
                &mut self.spare
            }
        }
    }
}

/// `BMAllocTemplate`: how many elements to make room for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AllocTemplate {
    pub totvert: usize,
    pub totedge: usize,
    pub totloop: usize,
    pub totface: usize,
}

/// `bm_mesh_allocsize_default`.
pub const ALLOCSIZE_DEFAULT: AllocTemplate = AllocTemplate { totvert: 512, totedge: 1024, totloop: 2048, totface: 512 };

/// One layer of the operators' own flags (`BMFlagLayer`), by place in each arena.
#[derive(Clone, Debug, Default)]
pub(crate) struct ToolFlags {
    pub(crate) verts: Vec<i16>,
    pub(crate) edges: Vec<i16>,
    pub(crate) faces: Vec<i16>,
}

/// A mesh being edited (`BMesh`).
#[derive(Clone, Debug)]
pub struct BMesh {
    pub verts: Pool<BMVert>,
    pub edges: Pool<BMEdge>,
    pub loops: Pool<BMLoop>,
    pub faces: Pool<BMFace>,

    pub totvertsel: i32,
    pub totedgesel: i32,
    pub totfacesel: i32,

    /// Kinds whose indices may not be their places in the order (`BM_VERT` and so on).
    pub elem_index_dirty: u8,
    /// Kinds whose table is missing or out of date.
    pub(crate) elem_table_dirty: u8,
    pub(crate) vtable: Vec<VertId>,
    pub(crate) etable: Vec<EdgeId>,
    pub(crate) ftable: Vec<FaceId>,

    /// The flags of the running operator, and those of the operators that called it.
    pub(crate) toolflags: ToolFlags,
    pub(crate) toolflags_below: Vec<ToolFlags>,
    /// A function left marks in `api_flag` when it failed.
    pub(crate) api_flag_dirty: bool,

    /// The loops' and faces' UV selection is in use.
    pub uv_select_sync_valid: bool,

    pub vdata: CustomData,
    pub edata: CustomData,
    pub ldata: CustomData,
    pub pdata: CustomData,

    /// A copy of the scene's select mode (`SCE_SELECT_VERTEX` and so on).
    pub selectmode: i16,
    /// The shape key the mesh shows, counted from 1.
    pub shapenr: i32,
    /// The selection history (`BMEditSelection`), the active element last.
    pub selected: Vec<Elem>,
    /// The active face, kept when it isn't selected; none without.
    pub act_face: FaceId,
    /// The errors of operators that failed.
    pub errorstack: Vec<BMOpError>,
}

impl Default for BMesh {
    fn default() -> Self {
        Self::new(&ALLOCSIZE_DEFAULT)
    }
}

impl BMesh {
    /// `BM_mesh_create`, with room for the operators' flags as everything that edits has it.
    #[must_use]
    pub fn new(size: &AllocTemplate) -> Self {
        Self {
            // The sizes of the original's structs with their flag pointers.
            verts: Pool::new(56, size.totvert, 512),
            edges: Pool::new(80, size.totedge, 1024),
            loops: Pool::new(72, size.totloop, 2048),
            faces: Pool::new(56, size.totface, 512),
            totvertsel: 0,
            totedgesel: 0,
            totfacesel: 0,
            elem_index_dirty: 0,
            elem_table_dirty: BM_ALL_NOLOOP,
            vtable: Vec::new(),
            etable: Vec::new(),
            ftable: Vec::new(),
            toolflags: ToolFlags::default(),
            toolflags_below: Vec::new(),
            api_flag_dirty: false,
            uv_select_sync_valid: false,
            vdata: CustomData::default(),
            edata: CustomData::default(),
            ldata: CustomData::default(),
            pdata: CustomData::default(),
            selectmode: 0,
            shapenr: 0,
            selected: Vec::new(),
            act_face: FaceId::NONE,
            errorstack: Vec::new(),
        }
    }

    /// `BM_mesh_clear`.
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    #[inline]
    #[must_use]
    pub fn totvert(&self) -> usize {
        self.verts.len()
    }

    #[inline]
    #[must_use]
    pub fn totedge(&self) -> usize {
        self.edges.len()
    }

    #[inline]
    #[must_use]
    pub fn totloop(&self) -> usize {
        self.loops.len()
    }

    #[inline]
    #[must_use]
    pub fn totface(&self) -> usize {
        self.faces.len()
    }

    /// The header of any element.
    #[must_use]
    pub fn head(&self, ele: Elem) -> &Head {
        match ele {
            Elem::Vert(v) => &self.verts[v].head,
            Elem::Edge(e) => &self.edges[e].head,
            Elem::Loop(l) => &self.loops[l].head,
            Elem::Face(f) => &self.faces[f].head,
        }
    }

    pub fn head_mut(&mut self, ele: Elem) -> &mut Head {
        match ele {
            Elem::Vert(v) => &mut self.verts[v].head,
            Elem::Edge(e) => &mut self.edges[e].head,
            Elem::Loop(l) => &mut self.loops[l].head,
            Elem::Face(f) => &mut self.faces[f].head,
        }
    }

    /// `BM_elem_flag_test` for any element.
    #[must_use]
    pub fn elem_flag_test(&self, ele: Elem, hflag: u8) -> bool {
        self.head(ele).hflag & hflag != 0
    }

    /// `BM_elem_flag_set` for any element.
    pub fn elem_flag_set(&mut self, ele: Elem, hflag: u8, value: bool) {
        let h = self.head_mut(ele);
        if value {
            h.hflag |= hflag;
        } else {
            h.hflag &= !hflag;
        }
    }

    /// The element still exists.
    #[must_use]
    pub fn contains(&self, ele: Elem) -> bool {
        match ele {
            Elem::Vert(v) => self.verts.contains(v),
            Elem::Edge(e) => self.edges.contains(e),
            Elem::Loop(l) => self.loops.contains(l),
            Elem::Face(f) => self.faces.contains(f),
        }
    }

    /// The position of a loop's vertex.
    #[inline]
    #[must_use]
    pub fn loop_co(&self, l: LoopId) -> [f32; 3] {
        self.verts[self.loops[l].v].co
    }

    /// `BM_elem_flag_merge` of two vertices: each gets the flags of both.
    pub fn vert_flag_merge(&mut self, a: VertId, b: VertId) {
        let flags = self.verts[a].head.hflag | self.verts[b].head.hflag;
        self.verts[a].head.hflag = flags;
        self.verts[b].head.hflag = flags;
    }

    /// `BM_elem_flag_merge` of two edges.
    pub fn edge_flag_merge(&mut self, a: EdgeId, b: EdgeId) {
        let flags = self.edges[a].head.hflag | self.edges[b].head.hflag;
        self.edges[a].head.hflag = flags;
        self.edges[b].head.hflag = flags;
    }

    /// `BM_elem_flag_merge_ex` of two edges: of `hflag_and` only what both have.
    pub fn edge_flag_merge_ex(&mut self, a: EdgeId, b: EdgeId, hflag_and: u8) {
        if self.edges[a].head.hflag & self.edges[b].head.hflag & hflag_and == 0 {
            self.edges[a].head.hflag &= !hflag_and;
            self.edges[b].head.hflag &= !hflag_and;
        }
        self.edge_flag_merge(a, b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Places are handed out as the original's memory pool does, which decides every result's order.
    #[test]
    fn places_are_reused_last_freed_first() {
        let mut p: Pool<BMVert> = Pool::new(56, 4, 512);
        let v: Vec<VertId> = (0..5).map(|_| p.alloc(BMVert::NEW)).collect();
        p.free(v[1]);
        p.free(v[3]);
        assert_eq!(p.ids().collect::<Vec<_>>(), [v[0], v[2], v[4]]);
        assert_eq!((p.alloc(BMVert::NEW), p.alloc(BMVert::NEW), p.alloc(BMVert::NEW)), (v[3], v[1], VertId(5)));
        assert!(p.contains(v[3]) && p.len() == 6);
    }

    #[test]
    fn an_empty_pool_starts_over_when_it_had_more_than_one_chunk() {
        // 512 vertices of 56 bytes fill up to 32 KiB, less 16 bytes.
        assert_eq!(chunk_len(56, 512), 584);
        let mut small: Pool<BMVert> = Pool::new(56, 512, 512);
        let v: Vec<VertId> = (0..3).map(|_| small.alloc(BMVert::NEW)).collect();
        v.iter().for_each(|&v| small.free(v));
        assert_eq!(small.alloc(BMVert::NEW), v[2]);

        let mut big: Pool<BMVert> = Pool::new(56, 512, 512);
        let v: Vec<VertId> = (0..585).map(|_| big.alloc(BMVert::NEW)).collect();
        v.iter().for_each(|&v| big.free(v));
        assert_eq!(big.alloc(BMVert::NEW), v[0]);
    }

    #[test]
    fn removing_while_walking_the_mesh() {
        let mut p: Pool<BMVert> = Pool::new(56, 4, 512);
        (0..4).for_each(|_| {
            p.alloc(BMVert::NEW);
        });
        let (mut it, mut seen) = (p.iter_mutable(), Vec::new());
        while let Some(v) = it.step(&p) {
            seen.push(v.0);
            p.free(v);
        }
        assert_eq!(seen, [0, 1, 2, 3]);
        assert!(p.is_empty());
    }
}
