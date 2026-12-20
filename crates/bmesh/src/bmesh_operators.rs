// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/intern/bmesh_operators.cc, bmesh_operator_api.hh,
// bmesh_operator_api_inline.hh and the edit functions of bmesh_mesh.cc (v5.3.1). The original's
// format strings (`BMO_op_callf`) are ordinary calls here.

//! Operators: edits with named inputs and outputs (*slots*) that can call each other, as scripts and
//! tools use them. While one runs it has flags of its own on every element.
//!
//! A mapping is gone through in the order it was filled. The original goes by memory addresses there,
//! so where one of its operators builds geometry from a mapping its order changes from run to run.

use crate::bmesh_class::{
    BM_ALL_NOLOOP, BM_EDGE, BM_ELEM_HIDDEN, BM_ELEM_SELECT, BM_FACE, BM_VERT, BMesh, EdgeId, Elem, ElemId, FaceId,
    ToolFlags, VertId,
};
use crate::bmesh_error::{BMOpError, ErrorLevel};
use crate::bmesh_opdefines::OP_DEFINES;
use blenlib::math_matrix::{Float3x3, Float4x4};
use rustc_hash::FxHashMap;

/// `BMO_OPTYPE_FLAG_*`: what happens after an operator that a tool called.
pub const OPTYPE_UNTAN_MULTIRES: u8 = 1 << 0;
pub const OPTYPE_NORMALS_CALC: u8 = 1 << 1;
pub const OPTYPE_SELECT_FLUSH: u8 = 1 << 2;
pub const OPTYPE_SELECT_VALIDATE: u8 = 1 << 3;
pub const OPTYPE_INVALIDATE_CLNOR_ALL: u8 = 1 << 4;

/// Names and values of a setting.
pub type EnumItems = &'static [(&'static str, i32)];

/// `eBMOpSlotSubType_Map`: what elements are mapped to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapKind {
    /// A set of elements.
    Empty,
    Elem,
    Float,
    Int,
    Bool,
    /// Something only the original's C code reads.
    Internal,
}

/// `eBMOpSlotType` with its subtype.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotKind {
    Bool,
    Int,
    Enum(EnumItems),
    /// Several of the items at once.
    Flags(EnumItems),
    Float,
    /// An object, mesh or other data of the original's. Waiting for those.
    Ptr,
    Mat,
    Vec,
    /// Elements of some kinds.
    Elems(u8),
    /// One element.
    Elem(u8),
    Map(MapKind),
}

/// `BMOSlotType`.
#[derive(Clone, Copy, Debug)]
pub struct SlotType {
    pub name: &'static str,
    pub kind: SlotKind,
}

/// `BMOpDefine`.
pub struct OpDefine {
    pub name: &'static str,
    pub slots_in: &'static [SlotType],
    pub slots_out: &'static [SlotType],
    /// `None` for what isn't ported yet.
    pub exec: Option<fn(&mut BMesh, &mut BMOperator)>,
    /// Sets inputs that don't start at zero.
    pub init: Option<fn(&mut BMOperator)>,
    pub type_flag: u8,
}

/// A value in a mapping.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MapValue {
    Empty,
    Elem(Elem),
    Float(f32),
    Int(i32),
    Bool(bool),
}

/// A mapping from elements, in the order it was filled.
#[derive(Clone, Debug, Default)]
pub struct SlotMap {
    places: FxHashMap<Elem, usize>,
    items: Vec<(Elem, MapValue)>,
}

impl SlotMap {
    /// `BMO_slot_map_insert`.
    pub fn insert(&mut self, key: impl Into<Elem>, value: MapValue) {
        let key = key.into();
        match self.places.get(&key) {
            Some(&i) => {
                if let Some(item) = self.items.get_mut(i) {
                    item.1 = value;
                }
            }
            None => {
                self.places.insert(key, self.items.len());
                self.items.push((key, value));
            }
        }
    }

    /// `BMO_slot_map_elem_insert`.
    pub fn insert_elem(&mut self, key: impl Into<Elem>, value: impl Into<Elem>) {
        self.insert(key, MapValue::Elem(value.into()));
    }

    /// `BMO_slot_map_data_get`.
    #[must_use]
    pub fn get(&self, key: impl Into<Elem>) -> Option<MapValue> {
        self.places.get(&key.into()).and_then(|&i| self.items.get(i)).map(|i| i.1)
    }

    /// `BMO_slot_map_contains`.
    #[must_use]
    pub fn contains(&self, key: impl Into<Elem>) -> bool {
        self.places.contains_key(&key.into())
    }

    /// `BMO_slot_map_elem_get`.
    #[must_use]
    pub fn elem(&self, key: impl Into<Elem>) -> Option<Elem> {
        match self.get(key) {
            Some(MapValue::Elem(e)) => Some(e),
            _ => None,
        }
    }

    /// `BMO_slot_map_float_get`: 0 for an element that isn't there.
    #[must_use]
    pub fn float(&self, key: impl Into<Elem>) -> f32 {
        match self.get(key) {
            Some(MapValue::Float(f)) => f,
            _ => 0.0,
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (Elem, MapValue)> + '_ {
        self.items.iter().copied()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

/// A slot's value.
#[derive(Clone, Debug)]
pub enum SlotValue {
    Bool(bool),
    Int(i32),
    Float(f32),
    Ptr,
    /// The unit matrix when it isn't set.
    Mat(Option<Float4x4>),
    Vec([f32; 3]),
    Elems(Vec<Elem>),
    Map(SlotMap),
}

impl SlotValue {
    /// What a slot holds before anything is set (`bmo_op_slots_init`).
    fn new(kind: SlotKind) -> Self {
        match kind {
            SlotKind::Bool => Self::Bool(false),
            SlotKind::Int => Self::Int(0),
            // The first item is the default.
            SlotKind::Enum(items) | SlotKind::Flags(items) => Self::Int(items.first().map_or(0, |i| i.1)),
            SlotKind::Float => Self::Float(0.0),
            SlotKind::Ptr => Self::Ptr,
            SlotKind::Mat => Self::Mat(None),
            SlotKind::Vec => Self::Vec([0.0; 3]),
            SlotKind::Elems(_) | SlotKind::Elem(_) => Self::Elems(Vec::new()),
            SlotKind::Map(_) => Self::Map(SlotMap::default()),
        }
    }
}

/// The inputs or outputs of an operator.
#[derive(Clone, Debug)]
pub struct Slots {
    types: &'static [SlotType],
    values: Vec<SlotValue>,
}

/// Reads a slot's value, with a default for a wrong name or type (a bug, so an assertion).
macro_rules! slot_get {
    ($slots:expr, $name:expr, $variant:ident, $default:expr) => {
        match $slots.value($name) {
            Some(SlotValue::$variant(v)) => v.clone(),
            other => {
                debug_assert!(false, "slot {:?} isn't a {} but {other:?}", $name, stringify!($variant));
                $default
            }
        }
    };
}

macro_rules! slot_set {
    ($slots:expr, $name:expr, $variant:ident, $value:expr) => {
        match $slots.value_mut($name) {
            Some(SlotValue::$variant(v)) => *v = $value,
            _ => debug_assert!(false, "slot {:?} isn't a {}", $name, stringify!($variant)),
        }
    };
}

impl Slots {
    fn new(types: &'static [SlotType]) -> Self {
        Self { types, values: types.iter().map(|t| SlotValue::new(t.kind)).collect() }
    }

    /// The slots' names and kinds.
    #[must_use]
    pub fn types(&self) -> &'static [SlotType] {
        self.types
    }

    fn place(&self, name: &str) -> Option<usize> {
        self.types.iter().position(|t| t.name == name)
    }

    /// `BMO_slot_get`.
    #[must_use]
    pub fn value(&self, name: &str) -> Option<&SlotValue> {
        self.values.get(self.place(name)?)
    }

    pub fn value_mut(&mut self, name: &str) -> Option<&mut SlotValue> {
        let i = self.place(name)?;
        self.values.get_mut(i)
    }

    /// `BMO_slot_exists`.
    #[must_use]
    pub fn exists(&self, name: &str) -> bool {
        self.place(name).is_some()
    }

    /// `BMO_slot_bool_get`.
    #[must_use]
    pub fn bool(&self, name: &str) -> bool {
        slot_get!(self, name, Bool, false)
    }

    pub fn set_bool(&mut self, name: &str, value: bool) {
        slot_set!(self, name, Bool, value);
    }

    /// `BMO_slot_int_get`.
    #[must_use]
    pub fn int(&self, name: &str) -> i32 {
        slot_get!(self, name, Int, 0)
    }

    pub fn set_int(&mut self, name: &str, value: i32) {
        slot_set!(self, name, Int, value);
    }

    /// Sets a setting by the name of one of its items; `false` for a name it doesn't have.
    pub fn set_enum(&mut self, name: &str, item: &str) -> bool {
        let Some(SlotKind::Enum(items) | SlotKind::Flags(items)) =
            self.place(name).and_then(|i| self.types.get(i)).map(|t| t.kind)
        else {
            return false;
        };
        let value = items.iter().find(|i| i.0 == item).map(|i| i.1);
        value.inspect(|&v| self.set_int(name, v)).is_some()
    }

    /// `BMO_slot_float_get`.
    #[must_use]
    pub fn float(&self, name: &str) -> f32 {
        slot_get!(self, name, Float, 0.0)
    }

    pub fn set_float(&mut self, name: &str, value: f32) {
        slot_set!(self, name, Float, value);
    }

    /// `BMO_slot_vec_get`.
    #[must_use]
    pub fn vec(&self, name: &str) -> [f32; 3] {
        slot_get!(self, name, Vec, [0.0; 3])
    }

    pub fn set_vec(&mut self, name: &str, value: [f32; 3]) {
        slot_set!(self, name, Vec, value);
    }

    /// `BMO_slot_mat4_get`.
    #[must_use]
    pub fn mat4(&self, name: &str) -> Float4x4 {
        slot_get!(self, name, Mat, None).unwrap_or_default()
    }

    /// `BMO_slot_mat3_get`.
    #[must_use]
    pub fn mat3(&self, name: &str) -> Float3x3 {
        self.mat4(name).to_3x3()
    }

    pub fn set_mat4(&mut self, name: &str, value: Float4x4) {
        slot_set!(self, name, Mat, Some(value));
    }

    /// The elements of a slot.
    #[must_use]
    pub fn elems(&self, name: &str) -> &[Elem] {
        match self.value(name) {
            Some(SlotValue::Elems(v)) => v,
            other => {
                debug_assert!(false, "slot {name:?} holds no elements but {other:?}");
                &[]
            }
        }
    }

    /// The vertices of a slot.
    #[must_use]
    pub fn verts(&self, name: &str) -> Vec<VertId> {
        self.elems(name).iter().filter_map(|e| e.vert()).collect()
    }

    /// The edges of a slot.
    #[must_use]
    pub fn edges(&self, name: &str) -> Vec<EdgeId> {
        self.elems(name).iter().filter_map(|e| e.edge()).collect()
    }

    /// The faces of a slot.
    #[must_use]
    pub fn faces(&self, name: &str) -> Vec<FaceId> {
        self.elems(name).iter().filter_map(|e| e.face()).collect()
    }

    pub fn set_elems(&mut self, name: &str, value: Vec<Elem>) {
        slot_set!(self, name, Elems, value);
    }

    /// [`Self::set_elems`] for elements of one kind.
    pub fn set_ids<T: Into<Elem>>(&mut self, name: &str, value: impl IntoIterator<Item = T>) {
        self.set_elems(name, value.into_iter().map(Into::into).collect());
    }

    /// `_bmo_slot_buffer_append`.
    pub fn append_elems(&mut self, name: &str, value: &[Elem]) {
        let mask = self.elem_mask(name);
        if let Some(SlotValue::Elems(v)) = self.value_mut(name) {
            v.extend(value.iter().copied().filter(|e| e.htype() & mask != 0));
        }
    }

    fn elem_mask(&self, name: &str) -> u8 {
        match self.place(name).and_then(|i| self.types.get(i)).map(|t| t.kind) {
            Some(SlotKind::Elems(m) | SlotKind::Elem(m)) => m & BM_ALL_NOLOOP,
            _ => BM_ALL_NOLOOP,
        }
    }

    /// `BMO_slot_copy`: copies a slot of another operator; elements of kinds this one doesn't take are
    /// left out.
    pub fn copy_from(&mut self, name: &str, src: &Self, src_name: &str) {
        let mask = self.elem_mask(name);
        let Some(value) = src.value(src_name) else {
            debug_assert!(false, "no slot {src_name:?}");
            return;
        };
        let value = match value {
            SlotValue::Elems(v) => SlotValue::Elems(v.iter().copied().filter(|e| e.htype() & mask != 0).collect()),
            other => other.clone(),
        };
        if let Some(dst) = self.value_mut(name) {
            debug_assert!(std::mem::discriminant(dst) == std::mem::discriminant(&value), "{name:?} {src_name:?}");
            *dst = value;
        }
    }

    /// The mapping of a slot.
    #[must_use]
    pub fn map(&self, name: &str) -> &SlotMap {
        static EMPTY: std::sync::OnceLock<SlotMap> = std::sync::OnceLock::new();
        match self.value(name) {
            Some(SlotValue::Map(m)) => m,
            other => {
                debug_assert!(false, "slot {name:?} is no mapping but {other:?}");
                EMPTY.get_or_init(SlotMap::default)
            }
        }
    }

    pub fn map_mut(&mut self, name: &str) -> Option<&mut SlotMap> {
        match self.value_mut(name) {
            Some(SlotValue::Map(m)) => Some(m),
            _ => {
                debug_assert!(false, "slot {name:?} is no mapping");
                None
            }
        }
    }

    pub fn set_map(&mut self, name: &str, value: SlotMap) {
        slot_set!(self, name, Map, value);
    }
}

/// `BMOperator`: an operator with its inputs and outputs.
#[derive(Clone)]
pub struct BMOperator {
    def: &'static OpDefine,
    pub slots_in: Slots,
    pub slots_out: Slots,
    /// `BMO_FLAG_RESPECT_HIDE`: hidden elements are left out where inputs are gathered by a flag.
    pub respect_hide: bool,
}

impl std::fmt::Debug for BMOperator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct(self.def.name).field("in", &self.slots_in).field("out", &self.slots_out).finish()
    }
}

impl BMOperator {
    /// `BMO_op_init` with `BMO_FLAG_DEFAULTS`; `None` for a name that is no operator's.
    #[must_use]
    pub fn new(name: &str) -> Option<Self> {
        let def = OP_DEFINES.iter().find(|d| d.name == name)?;
        let (slots_in, slots_out) = (Slots::new(def.slots_in), Slots::new(def.slots_out));
        let mut op = Self { def, slots_in, slots_out, respect_hide: true };
        if let Some(init) = def.init {
            init(&mut op);
        }
        Some(op)
    }

    #[must_use]
    pub fn name(&self) -> &'static str {
        self.def.name
    }

    /// Whether it is ported.
    #[must_use]
    pub fn is_ported(&self) -> bool {
        self.def.exec.is_some()
    }
}

fn flag_of(flags: &[i16], place: usize) -> i16 {
    flags.get(place).copied().unwrap_or(0)
}

impl BMesh {
    /// `BMO_op_exec`: runs an operator.
    pub fn op_exec(&mut self, op: &mut BMOperator) {
        let Some(exec) = op.def.exec else {
            self.error_raise(op, ErrorLevel::Fatal, "this operator isn't ported yet");
            return;
        };
        // `BMO_push`: new flags, and every element gets its index.
        let below = std::mem::replace(
            &mut self.toolflags,
            ToolFlags {
                verts: vec![0; self.verts.places()],
                edges: vec![0; self.edges.places()],
                faces: vec![0; self.faces.places()],
            },
        );
        self.toolflags_below.push(below);
        self.flag_layers_reindex();
        let outermost = self.toolflags_below.len() == 1;

        exec(self, op);

        if outermost {
            self.edit_end(op.def.type_flag);
        }
        self.toolflags = self.toolflags_below.pop().unwrap_or_default();
        self.flag_layers_reindex();
    }

    /// What exchanging the layers of flags does besides in the original: indices are set, and marks a
    /// function left are cleared.
    fn flag_layers_reindex(&mut self) {
        self.elem_index_ensure(BM_ALL_NOLOOP);
        if std::mem::take(&mut self.api_flag_dirty) {
            self.verts.iter_mut().for_each(|v| v.head.api_flag = 0);
            self.edges.iter_mut().for_each(|e| e.head.api_flag = 0);
            self.faces.iter_mut().for_each(|f| f.head.api_flag = 0);
        }
    }

    /// `BMO_op_callf`: runs an operator by name; `set` fills its inputs. The operator with its outputs.
    pub fn op_call(&mut self, name: &str, set: impl FnOnce(&mut Slots)) -> Option<BMOperator> {
        let Some(mut op) = BMOperator::new(name) else {
            debug_assert!(false, "no operator is called {name:?}");
            return None;
        };
        set(&mut op.slots_in);
        self.op_exec(&mut op);
        Some(op)
    }

    /// `bmesh_edit_end`: normals and selection after an operator that a tool called.
    fn edit_end(&mut self, type_flag: u8) {
        if type_flag & OPTYPE_NORMALS_CALC != 0 {
            self.normals_update();
        }
        if type_flag & OPTYPE_SELECT_FLUSH != 0 {
            let keep = type_flag & OPTYPE_SELECT_VALIDATE == 0;
            let history = if keep { std::mem::take(&mut self.selected) } else { Vec::new() };
            self.select_mode_flush();
            if keep {
                self.selected = history;
            }
        }
    }

    /// `BMO_error_raise`.
    pub fn error_raise(&mut self, op: &BMOperator, level: ErrorLevel, msg: &str) {
        self.errorstack.insert(0, BMOpError { op: op.name(), level, msg: msg.to_owned() });
    }

    /// `BMO_error_occurred_at_level`.
    #[must_use]
    pub fn error_occurred_at_level(&self, level: ErrorLevel) -> bool {
        self.errorstack.iter().any(|e| e.level == level)
    }

    /// `BMO_error_pop`.
    pub fn error_pop(&mut self) -> Option<BMOpError> {
        (!self.errorstack.is_empty()).then(|| self.errorstack.remove(0))
    }

    /// The running operator's flags of an element.
    #[inline]
    #[must_use]
    pub fn oflags(&self, ele: impl Into<Elem>) -> i16 {
        match ele.into() {
            Elem::Vert(v) => flag_of(&self.toolflags.verts, v.slot()),
            Elem::Edge(e) => flag_of(&self.toolflags.edges, e.slot()),
            Elem::Face(f) => flag_of(&self.toolflags.faces, f.slot()),
            Elem::Loop(_) => 0,
        }
    }

    #[inline]
    fn oflags_mut(&mut self, ele: Elem) -> Option<&mut i16> {
        match ele {
            Elem::Vert(v) => self.toolflags.verts.get_mut(v.slot()),
            Elem::Edge(e) => self.toolflags.edges.get_mut(e.slot()),
            Elem::Face(f) => self.toolflags.faces.get_mut(f.slot()),
            Elem::Loop(_) => None,
        }
    }

    /// `BMO_elem_flag_test`: any of `oflag` is set.
    #[inline]
    #[must_use]
    pub fn oflag_test(&self, ele: impl Into<Elem>, oflag: i16) -> bool {
        self.oflags(ele) & oflag != 0
    }

    /// `BMO_elem_flag_enable`.
    #[inline]
    pub fn oflag_enable(&mut self, ele: impl Into<Elem>, oflag: i16) {
        if let Some(f) = self.oflags_mut(ele.into()) {
            *f |= oflag;
        }
    }

    /// `BMO_elem_flag_disable`.
    #[inline]
    pub fn oflag_disable(&mut self, ele: impl Into<Elem>, oflag: i16) {
        if let Some(f) = self.oflags_mut(ele.into()) {
            *f &= !oflag;
        }
    }

    /// `BMO_elem_flag_set`.
    #[inline]
    pub fn oflag_set(&mut self, ele: impl Into<Elem>, oflag: i16, value: bool) {
        if value {
            self.oflag_enable(ele, oflag);
        } else {
            self.oflag_disable(ele, oflag);
        }
    }

    /// `BMO_slot_buffer_flag_enable`: sets a flag on elements of some kinds.
    pub fn oflag_enable_all(&mut self, elems: &[Elem], htype: u8, oflag: i16) {
        for &ele in elems.iter().filter(|e| e.htype() & htype != 0) {
            self.oflag_enable(ele, oflag);
        }
    }

    /// `BMO_slot_buffer_flag_disable`.
    pub fn oflag_disable_all(&mut self, elems: &[Elem], htype: u8, oflag: i16) {
        for &ele in elems.iter().filter(|e| e.htype() & htype != 0) {
            self.oflag_disable(ele, oflag);
        }
    }

    /// The elements of some kinds that pass a test: vertices, then edges, then faces.
    fn elems_by(&self, htype: u8, test: impl Fn(Elem) -> bool) -> Vec<Elem> {
        let verts = self.verts.ids().filter(|_| htype & BM_VERT != 0).map(Elem::Vert);
        let edges = self.edges.ids().filter(|_| htype & BM_EDGE != 0).map(Elem::Edge);
        let faces = self.faces.ids().filter(|_| htype & BM_FACE != 0).map(Elem::Face);
        verts.chain(edges).chain(faces).filter(|&e| test(e)).collect()
    }

    /// `BMO_slot_buffer_from_enabled_flag`: the elements with a flag of the running operator.
    #[must_use]
    pub fn elems_with_oflag(&self, htype: u8, oflag: i16) -> Vec<Elem> {
        self.elems_by(htype, |e| self.oflag_test(e, oflag))
    }

    /// `BMO_slot_buffer_from_enabled_hflag`: the elements with a flag in their header.
    #[must_use]
    pub fn elems_with_hflag(&self, htype: u8, hflag: u8, respect_hide: bool) -> Vec<Elem> {
        let respect_hide = respect_hide && hflag & BM_ELEM_HIDDEN == 0;
        self.elems_by(htype, |e| {
            self.elem_flag_test(e, hflag) && !(respect_hide && self.elem_flag_test(e, BM_ELEM_HIDDEN))
        })
    }

    /// `BMO_slot_buffer_from_all`.
    #[must_use]
    pub fn elems_all(&self, htype: u8) -> Vec<Elem> {
        self.elems_by(htype, |_| true)
    }

    /// `BMO_slot_buffer_hflag_enable`: sets a header flag on elements, selecting or hiding also what
    /// belongs to them with `do_flush`.
    pub fn elems_hflag_enable(&mut self, elems: &[Elem], htype: u8, hflag: u8, do_flush: bool) {
        // Hidden elements aren't selected.
        let hflag = if hflag & BM_ELEM_HIDDEN != 0 { hflag & !BM_ELEM_SELECT } else { hflag };
        for &ele in elems.iter().filter(|e| e.htype() & htype != 0) {
            if do_flush && hflag & BM_ELEM_SELECT != 0 {
                self.elem_select_set(ele, true);
            }
            if do_flush && hflag & BM_ELEM_HIDDEN != 0 {
                self.elem_hide_set(ele, true);
            }
            let hidden = hflag & BM_ELEM_SELECT != 0 && self.elem_flag_test(ele, BM_ELEM_HIDDEN);
            self.elem_flag_set(ele, if hidden { hflag & !BM_ELEM_SELECT } else { hflag }, true);
        }
    }

    /// `BMO_slot_buffer_hflag_disable`.
    pub fn elems_hflag_disable(&mut self, elems: &[Elem], htype: u8, hflag: u8, do_flush: bool) {
        for &ele in elems.iter().filter(|e| e.htype() & htype != 0) {
            if do_flush && hflag & BM_ELEM_SELECT != 0 {
                self.elem_select_set(ele, false);
            }
            if do_flush && hflag & BM_ELEM_HIDDEN != 0 {
                self.elem_hide_set(ele, false);
            }
            self.elem_flag_set(ele, hflag, false);
        }
    }

    /// `BMO_mesh_selected_remap`: the selection history and the active face follow a copy or a merge.
    pub fn selected_remap(&mut self, vert_map: &SlotMap, edge_map: &SlotMap, face_map: &SlotMap, check_select: bool) {
        let selected = std::mem::take(&mut self.selected);
        self.selected = selected
            .into_iter()
            .filter_map(|ele| match ele {
                Elem::Vert(_) => vert_map.elem(ele),
                Elem::Edge(_) => edge_map.elem(ele),
                _ => face_map.elem(ele),
            })
            .filter(|&ele| !check_select || self.elem_flag_test(ele, BM_ELEM_SELECT))
            .collect();
        if let Some(f) = self.act_face.opt().and_then(|f| face_map.elem(f)).and_then(Elem::face) {
            self.act_face = f;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_start_with_their_defaults() {
        let op = BMOperator::new("triangulate").unwrap();
        assert_eq!((op.slots_in.int("quad_method"), op.slots_in.elems("faces").len()), (0, 0));
        let mut op = BMOperator::new("inset_region").unwrap();
        op.slots_in.set_float("thickness", 0.5);
        assert!(op.slots_in.float("thickness") == 0.5 && !op.slots_in.bool("use_boundary"));
        assert!(BMOperator::new("no such thing").is_none());
        let mut op = BMOperator::new("delete").unwrap();
        assert!(op.slots_in.set_enum("context", "FACES") && !op.slots_in.set_enum("context", "NOTHING"));
        assert_eq!(op.slots_in.int("context"), 5);
    }

    #[test]
    fn mappings_keep_their_order() {
        let mut m = SlotMap::default();
        for i in [5, 3, 9, 3] {
            m.insert(VertId::from_slot(i), MapValue::Int(i as i32));
        }
        let keys: Vec<Elem> = m.iter().map(|i| i.0).collect();
        assert_eq!(keys, [5, 3, 9].map(|i| Elem::Vert(VertId::from_slot(i))));
        assert_eq!((m.len(), m.get(VertId::from_slot(9))), (3, Some(MapValue::Int(9))));
    }
}
