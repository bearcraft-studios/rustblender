// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The properties animation and drivers write to and read from, found by RNA once and then read and
//! written where they are in the DNA of evaluated IDs, without asking RNA again.
//!
//! Those with callbacks of their own go through RNA each time.

use crate::rna_data::{MainData, OneId};
use blenkernel::anim_sys::{AnimatedData, MixMode, PropId, PropInfo, PropKind, PropSubType};
use blenkernel::bmain::{IdData, IdRef, Place};
use bytemuck::Zeroable;
use dna::{IDProperty, Ptr};
use makesdna::Prim;
use makesrna::blender_rna;
use rna::RnaError;
use rna::{
    DataPtr, PROP_ANIMATABLE, PROP_AXISANGLE, PROP_COLOR, PROP_COLOR_GAMMA, PROP_PROPORTIONAL, PROP_QUATERNION,
    PathResolved, PointerRna, PropRef, PropertyKind, PropertyRna, PropertySubType, Rna,
};
use rustc_hash::FxHashMap;
use std::collections::BTreeSet;
use std::mem::offset_of;

/// The range of a property without limits.
const EVERYTHING: [f32; 2] = [f32::MIN, f32::MAX];

/// How an element is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Store {
    Number(Prim),
    /// A bit of a number, and whether it being set means off.
    Bit(Prim, i64, bool),
    /// An enum in some bits of a number.
    Bits(Prim, i64),
    /// Off when it isn't 0.
    Not(Prim),
    /// A byte for 0 to 1.
    ColorByte,
}

/// A property: where its numbers are, and what the animation system has to know.
#[derive(Debug, Clone)]
pub(crate) struct DnaProp {
    pub info: PropInfo,
    elements: Vec<(Place, Store)>,
    default: Vec<f32>,
    range: [f32; 2],
    /// Read and written by RNA.
    callbacks: Option<Box<(PointerRna, rna::PropId)>>,
    /// The range depends on other values: RNA is asked at each write.
    asks: Option<Box<(PointerRna, rna::PropId)>>,
    /// Callbacks of it that aren't ported.
    missing: Vec<String>,
}

/// A number as DNA has it.
#[derive(Clone, Copy)]
enum Number {
    Int(i64),
    Float(f64),
}

impl Number {
    fn float(self) -> f32 {
        match self {
            Number::Int(i) => i as f32,
            Number::Float(f) => f as f32,
        }
    }

    fn int(self) -> i64 {
        match self {
            Number::Int(i) => i,
            Number::Float(f) => f as i64,
        }
    }
}

fn read_number(data: &IdData, at: Place, prim: Prim) -> Option<Number> {
    Some(match prim {
        Prim::I8 => Number::Int(data.read::<i8>(at)?.into()),
        Prim::U8 => Number::Int(data.read::<u8>(at)?.into()),
        Prim::I16 => Number::Int(data.read::<i16>(at)?.into()),
        Prim::U16 => Number::Int(data.read::<u16>(at)?.into()),
        Prim::I32 => Number::Int(data.read::<i32>(at)?.into()),
        Prim::U32 => Number::Int(data.read::<u32>(at)?.into()),
        Prim::I64 => Number::Int(data.read::<i64>(at)?),
        Prim::U64 => Number::Int(data.read::<u64>(at)?.cast_signed()),
        Prim::F32 => Number::Float(data.read::<f32>(at)?.into()),
        Prim::F64 => Number::Float(data.read::<f64>(at)?),
        Prim::Other => return None,
    })
}

fn write_number(data: &mut IdData, at: Place, prim: Prim, value: Number) {
    let i = value.int();
    match prim {
        Prim::I8 | Prim::U8 => data.write(at, &(i as u8)),
        Prim::I16 | Prim::U16 => data.write(at, &(i as u16)),
        Prim::I32 | Prim::U32 => data.write(at, &(i as u32)),
        Prim::I64 | Prim::U64 => data.write(at, &i),
        Prim::F32 => data.write(at, &value.float()),
        Prim::F64 => {
            let f = if let Number::Float(f) = value { f } else { i as f64 };
            data.write(at, &f)
        }
        Prim::Other => false,
    };
}

impl DnaProp {
    /// Whether it can be read by [`DnaProp::read`] again and again.
    pub(crate) fn is_direct(&self) -> bool {
        self.callbacks.is_none()
    }

    /// An element as a number (`RNA_property_float_get_index` and those of the other types).
    pub(crate) fn read(&self, data: &IdData, index: usize) -> Option<f32> {
        if let Some(c) = &self.callbacks {
            return read_by_rna(&Rna::new(blender_rna(), &OneId::Ref(data)), &c.0, c.1, &self.info, index);
        }
        let (at, store) = *self.elements.get(index)?;
        Some(match store {
            Store::Number(prim) => read_number(data, at, prim)?.float(),
            Store::Bit(prim, mask, is_off) => f32::from((read_number(data, at, prim)?.int() & mask != 0) != is_off),
            Store::Bits(prim, mask) => (read_number(data, at, prim)?.int() & mask) as f32,
            Store::Not(prim) => f32::from(read_number(data, at, prim)?.float() == 0.0),
            Store::ColorByte => f32::from(data.read::<u8>(at)?) * (1.0 / 255.0),
        })
    }

    /// Sets an element, within the limits.
    pub(crate) fn write(&self, data: &mut IdData, index: usize, value: f32) {
        if let Some(c) = &self.callbacks {
            let mut one = OneId::Mut(data);
            let mut rna = Rna::new_mut(blender_rna(), &mut one);
            if let Err(e) = write_by_rna(&mut rna, &c.0, c.1, &self.info, index, value) {
                log::debug!("an animated value isn't written: {e}");
            }
            return;
        }
        let Some(&(at, store)) = self.elements.get(index) else { return };
        let asked = self.asks.as_ref().and_then(|c| {
            let one = OneId::Ref(&*data);
            range_by_rna(&Rna::new(blender_rna(), &one), &c.0, c.1, self.info.kind)
        });
        let [min, max] = asked.unwrap_or(self.range);
        let limited = if value < min {
            min
        } else if value > max {
            max
        } else {
            value
        };
        let number = |v: f32| match self.info.kind {
            PropKind::Float => Number::Float(v.into()),
            _ => Number::Int((v as i32).into()),
        };
        match store {
            Store::Number(prim) => write_number(data, at, prim, number(limited)),
            Store::Bit(prim, mask, is_off) => {
                let Some(old) = read_number(data, at, prim).map(Number::int) else { return };
                let new = if (value != 0.0) != is_off { old | mask } else { old & !mask };
                write_number(data, at, prim, Number::Int(new));
            }
            Store::Bits(prim, mask) => {
                let Some(old) = read_number(data, at, prim).map(Number::int) else { return };
                write_number(data, at, prim, Number::Int((old & !mask) | i64::from(value as i32)));
            }
            Store::Not(prim) => write_number(data, at, prim, Number::Int((value == 0.0).into())),
            Store::ColorByte => {
                // `unit_float_to_uchar_clamp`.
                let byte = if value <= 0.0 {
                    0
                } else if value > 1.0 - 0.5 / 255.0 {
                    255
                } else {
                    (255.0 * value + 0.5) as u8
                };
                data.write(at, &byte);
            }
        }
    }
}

/// The range of a number now.
fn range_by_rna(rna: &Rna<'_>, ptr: &PointerRna, prop: rna::PropId, kind: PropKind) -> Option<[f32; 2]> {
    if kind == PropKind::Float {
        rna.float_range(ptr, prop).ok().map(|r| [r.min, r.max])
    } else {
        rna.int_range(ptr, prop).ok().map(|r| [r.min as f32, r.max as f32])
    }
}

/// The callbacks of a property that aren't ported, and whether one gives its range.
fn callbacks_of(p: &PropertyRna) -> (Vec<String>, bool) {
    let (mut missing, mut asks) = (Vec::new(), false);
    macro_rules! note {
        ($($slot:expr),+) => {
            $(if let Err(RnaError::NotPorted(name)) = $slot.get() {
                missing.push(name.into_owned());
            })+
        };
    }
    match &p.kind {
        PropertyKind::Float(k) => {
            note!(k.get, k.set, k.getarray, k.setarray, k.range);
            asks = matches!(k.range.get(), Ok(Some(_)));
        }
        PropertyKind::Int(k) => {
            note!(k.get, k.set, k.getarray, k.setarray, k.range);
            asks = matches!(k.range.get(), Ok(Some(_)));
        }
        PropertyKind::Bool(k) => {
            note!(k.get, k.set, k.getarray, k.setarray);
        }
        PropertyKind::Enum(k) => {
            note!(k.get, k.set);
        }
        _ => {}
    }
    (missing, asks)
}

/// An element through RNA.
pub(crate) fn read_by_rna(
    rna: &Rna<'_>,
    ptr: &PointerRna,
    prop: rna::PropId,
    info: &PropInfo,
    index: usize,
) -> Option<f32> {
    let is_array = info.array_length > 0;
    let value = match (info.kind, is_array) {
        (PropKind::Float, true) => rna.float_get_index(ptr, prop, index),
        (PropKind::Float, false) => rna.float_get(ptr, prop),
        (PropKind::Int, true) => rna.int_get_index(ptr, prop, index).map(|v| v as f32),
        (PropKind::Int, false) => rna.int_get(ptr, prop).map(|v| v as f32),
        (PropKind::Boolean, true) => rna.boolean_get_index(ptr, prop, index).map(f32::from),
        (PropKind::Boolean, false) => rna.boolean_get(ptr, prop).map(f32::from),
        (PropKind::Enum, _) => rna.enum_get(ptr, prop).map(|v| v as f32),
    };
    value.map_err(|e| log::debug!("a property isn't read: {e}")).ok()
}

fn write_by_rna(
    rna: &mut Rna<'_>,
    ptr: &PointerRna,
    prop: rna::PropId,
    info: &PropInfo,
    index: usize,
    value: f32,
) -> rna::Res<()> {
    let is_array = info.array_length > 0;
    match (info.kind, is_array) {
        (PropKind::Float, _) => {
            // `animsys_write_rna_setting` keeps it in the limits before.
            let range = rna.float_range(ptr, prop)?;
            let value = value.max(range.min).min(range.max);
            if is_array { rna.float_set_index(ptr, prop, index, value) } else { rna.float_set(ptr, prop, value) }
        }
        (PropKind::Int, _) => {
            let range = rna.int_range(ptr, prop)?;
            let value = (value as i32).max(range.min).min(range.max);
            if is_array { rna.int_set_index(ptr, prop, index, value) } else { rna.int_set(ptr, prop, value) }
        }
        (PropKind::Boolean, true) => rna.boolean_set_index(ptr, prop, index, value != 0.0),
        (PropKind::Boolean, false) => rna.boolean_set(ptr, prop, value != 0.0),
        (PropKind::Enum, _) => rna.enum_set(ptr, prop, value as i32),
    }
}

fn prop_subtype(subtype: PropertySubType) -> PropSubType {
    use rna::*;
    match subtype {
        PROP_TRANSLATION | PROP_XYZ | PROP_EULER | PROP_COLOR | PROP_COORDS => PropSubType::Xyz,
        PROP_QUATERNION => PropSubType::Quaternion,
        _ => PropSubType::Other,
    }
}

/// `nlaevalchan_detect_mix_mode`.
fn mix_mode(p: &PropertyRna, length: usize) -> MixMode {
    match p.subtype {
        PROP_QUATERNION if length == 4 => MixMode::Quaternion,
        PROP_AXISANGLE if length == 4 => MixMode::AxisAngle,
        _ if p.flag & PROP_PROPORTIONAL != 0 => MixMode::Multiply,
        _ => MixMode::Add,
    }
}

/// A found property that holds numbers. `place` is where some data is: its ID's data and the place there.
fn describe<'d>(
    rna: &Rna<'_>,
    found: &PathResolved,
    place: impl Fn(DataPtr) -> Option<(&'d IdData, Place)>,
) -> Option<DnaProp> {
    let id = match found.prop? {
        PropRef::Id(at) => {
            let (data, at) = place(at)?;
            return custom(data, at.block);
        }
        PropRef::Rna(id) => id,
    };
    let (p, ptr) = (rna.brna.prop(id), &found.ptr);
    let length = rna.property_array_length(ptr, id).ok()?.map(|n| n as usize);
    let n = length.unwrap_or(1);
    let ints = |v: Vec<i32>| v.into_iter().map(|v| v as f32).collect::<Vec<f32>>();
    let (kind, default, range, has_callbacks) = match &p.kind {
        PropertyKind::Float(k) => {
            let default = match length {
                Some(_) => rna.float_get_default_array(ptr, id),
                None => rna.float_get_default(ptr, id).map(|v| vec![v]),
            };
            let range = rna.float_range(ptr, id).map_or(EVERYTHING, |r| [r.min, r.max]);
            let has = k.get.is_some() || k.set.is_some() || k.getarray.is_some() || k.setarray.is_some();
            (PropKind::Float, default, range, has)
        }
        PropertyKind::Int(k) => {
            let default = match length {
                Some(_) => rna.int_get_default_array(ptr, id).map(ints),
                None => rna.int_get_default(ptr, id).map(|v| vec![v as f32]),
            };
            let range = rna.int_range(ptr, id).map_or(EVERYTHING, |r| [r.min as f32, r.max as f32]);
            let has = k.get.is_some() || k.set.is_some() || k.getarray.is_some() || k.setarray.is_some();
            (PropKind::Int, default, range, has)
        }
        PropertyKind::Bool(k) => {
            let default = match length {
                Some(_) => {
                    let all = rna.boolean_get_default_array(ptr, id);
                    all.map(|v| v.into_iter().map(f32::from).collect())
                }
                None => rna.boolean_get_default(ptr, id).map(|v| vec![f32::from(v)]),
            };
            let has = k.get.is_some() || k.set.is_some() || k.getarray.is_some() || k.setarray.is_some();
            (PropKind::Boolean, default, EVERYTHING, has)
        }
        PropertyKind::Enum(k) => {
            let default = rna.enum_get_default(ptr, id).map(|v| vec![v as f32]);
            (PropKind::Enum, default, EVERYTHING, k.get.is_some() || k.set.is_some())
        }
        _ => return None,
    };
    let info = PropInfo {
        kind,
        subtype: prop_subtype(p.subtype),
        array_length: length.unwrap_or(0),
        mix_mode: mix_mode(p, n),
    };
    let (missing, asks) = callbacks_of(p);
    let asks = asks.then(|| Box::new((ptr.clone(), id)));
    let default = default.unwrap_or_default();
    let mut prop = DnaProp { info, elements: Vec::new(), default, range, callbacks: None, asks, missing };
    prop.default.resize(n, 0.0);
    match direct(rna, p, ptr, n, place).filter(|_| !has_callbacks) {
        Some(elements) => prop.elements = elements,
        None => prop.callbacks = Some(Box::new((ptr.clone(), id))),
    }
    Some(prop)
}

/// Where the elements of a property that is a member of its struct are.
fn direct<'d>(
    rna: &Rna<'_>,
    p: &PropertyRna,
    ptr: &PointerRna,
    n: usize,
    place: impl Fn(DataPtr) -> Option<(&'d IdData, Place)>,
) -> Option<Vec<(Place, Store)>> {
    let a = p.dna.as_ref().filter(|a| a.prim != Prim::Other)?;
    let mut at = ptr.dna().ok()?.offset(a.offset as usize);
    for offset in &a.derefs {
        at = rna.main().ok()?.follow(at).ok()??.offset(*offset as usize);
    }
    let owner = ptr.owner_id.and_then(&place).map(|(data, _)| data.addr);
    let (data, at) = place(at)?;
    // Another ID's, or past the end.
    if owner.is_some_and(|o| o != data.addr) || data.bytes_in(at)?.len() < n.min(a.array_length.max(1) as usize) {
        return None;
    }
    let (bit, is_off) = (p.def.booleanbit, p.def.booleannegative);
    if a.array_length == 1 && bit != 0 && n > 1 {
        let mask = |i: usize| bit.checked_shl(u32::try_from(i).unwrap_or(64)).unwrap_or(0);
        return Some((0..n).map(|i| (at, Store::Bit(a.prim, mask(i), is_off))).collect());
    }
    let is_color = matches!(p.subtype, PROP_COLOR | PROP_COLOR_GAMMA);
    let store = match &p.kind {
        _ if bit != 0 => Store::Bit(a.prim, bit, is_off),
        PropertyKind::Enum(e) if p.def.enumbitflags => {
            let used = e.items().iter().filter(|i| !i.identifier.is_empty());
            Store::Bits(a.prim, used.fold(0, |all, i| all | i64::from(i.value)))
        }
        PropertyKind::Float(_) if is_color && a.prim == Prim::U8 => Store::ColorByte,
        _ if is_off => Store::Not(a.prim),
        _ => Store::Number(a.prim),
    };
    let size = a.elem_size as usize;
    Some((0..n).map(|i| (Place::new(at.block, at.offset as usize + i * size), store)).collect())
}

/// The animated property a path from an ID leads to.
pub(crate) fn find_animated(data: &IdData, path: &str, missing: &mut BTreeSet<String>) -> Option<DnaProp> {
    let one = OneId::Ref(data);
    let rna = Rna::new(blender_rna(), &one);
    let start = rna.id_pointer_create(OneId::data_ptr(data, data.addr)?).ok()?;
    let found = rna.path_resolve_property(&start, path).map_err(|e| {
        log::debug!("the path {path}: {e}");
        if let RnaError::NotPorted(name) = e {
            missing.insert(name.into_owned());
        }
    });
    let found = found.ok()??;
    // `BKE_animsys_rna_path_resolve`.
    if matches!(found.prop, Some(PropRef::Rna(p)) if rna.brna.prop(p).flag & PROP_ANIMATABLE == 0) {
        return None;
    }
    describe(&rna, &found, |at| {
        let block = data.blocks().get(at.block as usize)?.addr;
        Some((data, Place::new(Ptr(block), usize::try_from(at.addr.0.checked_sub(block)?).ok()?)))
    })
}

/// A property found for a driver: the ID it is in, and the element when the path says one.
pub(crate) struct Found {
    pub id: IdRef,
    pub prop: DnaProp,
    pub index: Option<usize>,
}

/// Describes what a path led to in all data.
pub(crate) fn describe_found(rna: &Rna<'_>, data: &MainData<'_>, found: &PathResolved) -> Option<Found> {
    let at = match found.prop? {
        PropRef::Id(at) => at,
        PropRef::Rna(_) => found.ptr.owner_id?,
    };
    let (id, _) = data.place(at)?;
    let prop = describe(rna, found, |at| {
        let (id, place) = data.place(at)?;
        Some((data.id_data(id)?, place))
    })?;
    Some(Found { id, prop, index: found.index })
}

/// A custom property: one number, or an array of them.
fn custom(data: &IdData, at: Ptr) -> Option<DnaProp> {
    // `eIDPropertyType`.
    const INT: u8 = 1;
    const FLOAT: u8 = 2;
    const ARRAY: u8 = 5;
    const DOUBLE: u8 = 8;
    const BOOLEAN: u8 = 10;
    let p = data.one::<IDProperty>(at)?;
    let is_array = p.r#type == ARRAY;
    let number = if is_array { p.subtype } else { p.r#type };
    let (kind, prim, size) = match number {
        INT => (PropKind::Int, Prim::I32, 4),
        FLOAT => (PropKind::Float, Prim::F32, 4),
        DOUBLE => (PropKind::Float, Prim::F64, 8),
        BOOLEAN => (PropKind::Boolean, Prim::I8, 1),
        _ => return None,
    };
    let store = Store::Number(prim);
    let elements = if is_array {
        let n = usize::try_from(p.len).unwrap_or(0);
        (0..n).map(|i| (Place::new(p.data.pointer, i * size), store)).collect()
    } else {
        vec![(Place::new(at, offset_of!(IDProperty, data.val)), store)]
    };
    let array_length = if is_array { elements.len() } else { 0 };
    let info = PropInfo { kind, subtype: PropSubType::Other, array_length, mix_mode: MixMode::Add };
    let default = vec![0.0; elements.len()];
    let mut prop =
        DnaProp { info, elements, default, range: EVERYTHING, callbacks: None, asks: None, missing: Vec::new() };
    // Defaults and range are with the settings for its button.
    let mut defaults = |single: f32, array: Vec<f32>| {
        prop.default.fill(single);
        prop.default.iter_mut().zip(array).for_each(|(d, v)| *d = v);
    };
    match number {
        INT => {
            let ui = data.one::<dna::IDPropertyUIDataInt>(p.ui_data).copied().unwrap_or(Zeroable::zeroed());
            let array = data.array::<i32>(ui.default_array, ui.default_array_len);
            defaults(ui.default_value as f32, array.iter().map(|v| *v as f32).collect());
            if ui.min < ui.max {
                prop.range = [ui.min as f32, ui.max as f32];
            }
        }
        BOOLEAN => {
            let ui = data.one::<dna::IDPropertyUIDataBool>(p.ui_data).copied().unwrap_or(Zeroable::zeroed());
            let array = data.array::<i8>(ui.default_array, ui.default_array_len);
            defaults(f32::from(ui.default_value), array.iter().map(|v| f32::from(*v)).collect());
        }
        _ => {
            let ui = data.one::<dna::IDPropertyUIDataFloat>(p.ui_data).copied().unwrap_or(Zeroable::zeroed());
            let array = data.array::<f64>(ui.default_array, ui.default_array_len);
            defaults(ui.default_value as f32, array.iter().map(|v| *v as f32).collect());
            if ui.min < ui.max {
                prop.range = [ui.min as f32, ui.max as f32];
            }
        }
    }
    Some(prop)
}

/// The properties of an ID that paths led to, each looked up once.
#[derive(Default)]
pub(crate) struct PropTable {
    props: Vec<DnaProp>,
    by_path: FxHashMap<String, Option<PropId>>,
    /// Callbacks that paths in use need and that aren't ported yet.
    pub(crate) missing: BTreeSet<String>,
}

impl PropTable {
    /// The table with the data it is for.
    pub(crate) fn on<'t>(&'t mut self, data: &'t mut IdData) -> PropsOf<'t> {
        PropsOf { table: self, data }
    }

    /// The elements that are others in `eval` than in `orig`, with their values.
    pub(crate) fn changes(&self, eval: &IdData, orig: &IdData) -> Vec<(&DnaProp, usize, f32)> {
        let mut out = Vec::new();
        for p in &self.props {
            for i in 0..p.info.array_length.max(1) {
                if let Some(now) = p.read(eval, i)
                    && p.read(orig, i).is_some_and(|was| was != now)
                {
                    out.push((p, i, now));
                }
            }
        }
        out
    }
}

/// Animated properties of an evaluated ID.
pub(crate) struct PropsOf<'t> {
    table: &'t mut PropTable,
    data: &'t mut IdData,
}

impl AnimatedData for PropsOf<'_> {
    fn resolve(&mut self, rna_path: &str) -> Option<PropId> {
        if let Some(id) = self.table.by_path.get(rna_path) {
            return *id;
        }
        let table = &mut *self.table;
        let id = find_animated(self.data, rna_path, &mut table.missing).and_then(|p| {
            table.missing.extend(p.missing.iter().cloned());
            table.props.push(p);
            PropId::try_from(table.props.len() - 1).ok()
        });
        self.table.by_path.insert(rna_path.to_owned(), id);
        id
    }

    fn info(&self, prop: PropId) -> PropInfo {
        const NONE: PropInfo =
            PropInfo { kind: PropKind::Float, subtype: PropSubType::Other, array_length: 0, mix_mode: MixMode::Add };
        self.table.props.get(prop as usize).map_or(NONE, |p| p.info)
    }

    fn default_value(&self, prop: PropId, index: usize) -> f32 {
        self.table.props.get(prop as usize).and_then(|p| p.default.get(index)).copied().unwrap_or(0.0)
    }

    fn read(&self, prop: PropId, index: usize) -> f32 {
        self.table.props.get(prop as usize).and_then(|p| p.read(self.data, index)).unwrap_or(0.0)
    }

    fn write(&mut self, prop: PropId, index: usize, value: f32) {
        if let Some(p) = self.table.props.get(prop as usize) {
            p.write(self.data, index, value);
        }
    }
}
