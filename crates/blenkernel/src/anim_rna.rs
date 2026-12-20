// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After `nlaevalchan_detect_mix_mode`, `nlaevalchan_get_default_values`,
// `BKE_animsys_read_from_rna_path` and `BKE_animsys_write_to_rna_path` of
// source/blender/blenkernel/intern/anim_sys.cc (v5.3.1).

//! The properties of an ID that animation and drivers work on, through RNA.
//!
//! A path is looked up once. Numbers that are just members of a DNA struct are from then on read and
//! written where they are; the others go through RNA's callbacks each time.

use crate::anim_sys::{AnimatedData, MixMode, PropId, PropInfo, PropKind, PropSubType};
use dna::IDProperty;
use rna::{
    DataPtr, DnaAccess, IDP_ARRAY, IDP_BOOLEAN, IDP_DOUBLE, IDP_FLOAT, IDP_INT, PROP_ANIMATABLE, PROP_AXISANGLE,
    PROP_COLOR, PROP_COLOR_GAMMA, PROP_COORDS, PROP_EULER, PROP_PROPORTIONAL, PROP_QUATERNION, PROP_TRANSLATION,
    PROP_XYZ, PathItem, PathResolved, PointerRna, PropRef, PropertyKind, PropertyRna, RawPropertyType, Rna, RnaData,
    RnaError, path_parse, path_to_string,
};
use rustc_hash::FxHashMap;
use std::collections::BTreeSet;

/// What a number that leads to no property says.
const NO_PROP: PropInfo =
    PropInfo { kind: PropKind::Float, subtype: PropSubType::Other, array_length: 0, mix_mode: MixMode::Add };

/// The numbers a member of a struct can be made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Number {
    F32,
    F64,
    I32,
    I16,
    U16,
    I8,
    U8,
}

impl Number {
    fn size(self) -> usize {
        match self {
            Number::F64 => 8,
            Number::F32 | Number::I32 => 4,
            Number::I16 | Number::U16 => 2,
            Number::I8 | Number::U8 => 1,
        }
    }

    fn of_raw(raw: RawPropertyType) -> Option<Number> {
        Some(match raw {
            RawPropertyType::Float => Number::F32,
            RawPropertyType::Double => Number::F64,
            RawPropertyType::Int => Number::I32,
            RawPropertyType::Short => Number::I16,
            RawPropertyType::UInt16 => Number::U16,
            RawPropertyType::Int8 => Number::I8,
            RawPropertyType::UInt8 | RawPropertyType::Boolean => Number::U8,
            _ => return None,
        })
    }

    fn of_idprop(kind: i8) -> Option<Number> {
        Some(match kind {
            IDP_FLOAT => Number::F32,
            IDP_DOUBLE => Number::F64,
            IDP_INT => Number::I32,
            IDP_BOOLEAN => Number::I8,
            _ => return None,
        })
    }

    fn get(self, b: &[u8]) -> Option<f32> {
        fn le<const N: usize>(b: &[u8]) -> Option<[u8; N]> {
            b.first_chunk::<N>().copied()
        }
        Some(match self {
            Number::F32 => f32::from_le_bytes(le(b)?),
            Number::F64 => f64::from_le_bytes(le(b)?) as f32,
            Number::I32 => i32::from_le_bytes(le(b)?) as f32,
            Number::I16 => f32::from(i16::from_le_bytes(le(b)?)),
            Number::U16 => f32::from(u16::from_le_bytes(le(b)?)),
            Number::I8 => f32::from(i8::from_le_bytes(le(b)?)),
            Number::U8 => f32::from(u8::from_le_bytes(le(b)?)),
        })
    }

    fn put(self, b: &mut [u8], v: f32) {
        let mut put = |from: &[u8]| {
            if let Some(to) = b.get_mut(..from.len()) {
                to.copy_from_slice(from);
            }
        };
        match self {
            Number::F32 => put(&v.to_le_bytes()),
            Number::F64 => put(&f64::from(v).to_le_bytes()),
            Number::I32 => put(&(v as i32).to_le_bytes()),
            Number::I16 => put(&(v as i32 as i16).to_le_bytes()),
            Number::U16 => put(&(v as i32 as u16).to_le_bytes()),
            Number::I8 => put(&(v as i32 as i8).to_le_bytes()),
            Number::U8 => put(&(v as i32 as u8).to_le_bytes()),
        }
    }
}

/// How the value of a property is got at.
#[derive(Clone, Copy, Debug)]
enum Access {
    /// Numbers one after the other.
    Direct(DataPtr, Number),
    /// Through RNA.
    Rna,
}

/// The limits of a number.
#[derive(Clone, Copy, Debug)]
enum Limits {
    Fixed([f32; 2]),
    /// They depend on other values (`RNA_property_float_range` with a callback).
    Ask,
}

/// A property that a path led to.
#[derive(Clone, Debug)]
struct Bound {
    info: PropInfo,
    default: Vec<f32>,
    ptr: PointerRna,
    prop: PropRef,
    access: Access,
    limits: Limits,
    /// Where its bytes are, or those of its struct when only a callback knows.
    at: Option<(DataPtr, usize)>,
    /// The element that the path itself names (`location.x`, `["prop"][1]`).
    element: Option<usize>,
    /// Animation may set it, and what sets it is ported.
    is_writable: bool,
}

/// The properties of an ID that were looked up.
#[derive(Default, Clone, Debug)]
pub struct RnaProps {
    by_path: FxHashMap<String, Option<PropId>>,
    props: Vec<Bound>,
    /// The bones of an object's pose by name, once one was asked for (`bPose::chanhash`).
    bones: Option<FxHashMap<Vec<u8>, PointerRna>>,
    /// Callbacks that properties in use need and that aren't ported yet.
    pub missing: BTreeSet<String>,
}

/// The address of a member of the struct at `ptr`.
fn member_at(main: &dyn RnaData, a: &DnaAccess, ptr: &PointerRna) -> Option<DataPtr> {
    let mut at = ptr.dna().ok()?.offset(a.offset as usize);
    for offset in &a.derefs {
        at = main.follow(at).ok()??.offset(*offset as usize);
    }
    Some(at)
}

/// The bones of the pose of the object at `id`, by name. Of two with one name it is the first, as in
/// `BKE_pose_channel_find_name`.
fn bones_by_name(rna: &Rna<'_>, id: &PointerRna) -> Result<FxHashMap<Vec<u8>, PointerRna>, RnaError> {
    let mut by_name = FxHashMap::default();
    let Some(pose) = rna.path_resolve(id, "pose")?.map(|r| r.ptr) else { return Ok(by_name) };
    let Some(bones) = rna.struct_find_property(&pose, "bones")? else { return Ok(by_name) };
    for bone in rna.collection_items(&pose, bones)? {
        if let Some(name) = rna.struct_find_property(&bone, "name")? {
            by_name.entry(rna.string_get_bytes(&bone, name)?).or_insert(bone);
        }
    }
    Ok(by_name)
}

/// What a property is for an animated value.
fn kind_of(p: &PropertyRna) -> Option<PropKind> {
    Some(match p.kind {
        PropertyKind::Bool(_) => PropKind::Boolean,
        PropertyKind::Int(_) => PropKind::Int,
        PropertyKind::Float(_) => PropKind::Float,
        PropertyKind::Enum(_) => PropKind::Enum,
        _ => return None,
    })
}

impl RnaProps {
    /// What RNA can't answer yet is kept by name.
    fn note<T>(&mut self, result: Result<T, RnaError>) -> Option<T> {
        match result {
            Ok(v) => Some(v),
            Err(RnaError::NotPorted(name)) => {
                self.missing.insert(name.into_owned());
                None
            }
            Err(_) => None,
        }
    }

    /// Looks a path up from the ID at `id`, unless it was before. Nothing for what isn't there.
    pub fn bind(&mut self, rna: &Rna<'_>, id: &PointerRna, path: &str) -> Option<PropId> {
        if let Some(known) = self.by_path.get(path) {
            return *known;
        }
        let found = self.look_up(rna, id, path).and_then(|b| {
            self.props.push(b);
            PropId::try_from(self.props.len() - 1).ok()
        });
        self.by_path.insert(path.to_owned(), found);
        found
    }

    /// A path that was looked up before.
    #[must_use]
    pub fn find(&self, path: &str) -> Option<PropId> {
        *self.by_path.get(path)?
    }

    /// Whether animation and drivers may set a property.
    #[must_use]
    pub fn is_writable(&self, prop: PropId) -> bool {
        self.props.get(prop as usize).is_some_and(|b| b.is_writable)
    }

    /// The element that the path of a property names itself.
    #[must_use]
    pub fn element(&self, prop: PropId) -> Option<usize> {
        self.props.get(prop as usize)?.element
    }

    /// Where the bytes of a property are, or those of the struct that its callback writes to.
    #[must_use]
    pub fn place(&self, prop: PropId) -> Option<(DataPtr, usize)> {
        self.props.get(prop as usize)?.at
    }

    /// How many properties were found.
    #[must_use]
    pub fn len(&self) -> usize {
        self.props.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.props.is_empty()
    }

    /// `RNA_path_resolve_property`. A rig has thousands of paths through the bones of one pose, so those
    /// are found in a table; the rest of the path goes on from the bone.
    fn resolve(&mut self, rna: &Rna<'_>, id: &PointerRna, path: &str) -> Result<Option<PathResolved>, RnaError> {
        let items = path_parse(path);
        let Some([PathItem::Member(pose), PathItem::Member(bones), PathItem::LookupKey(name), rest @ ..]) =
            items.as_deref()
        else {
            return rna.path_resolve_property(id, path);
        };
        if pose != "pose" || bones != "bones" || rest.is_empty() {
            return rna.path_resolve_property(id, path);
        }
        if self.bones.is_none() {
            self.bones = Some(bones_by_name(rna, id)?);
        }
        match self.bones.as_ref().and_then(|b| b.get(name.as_bytes())) {
            Some(bone) => rna.path_resolve_property(bone, &path_to_string(rest)),
            None => Ok(None),
        }
    }

    fn look_up(&mut self, rna: &Rna<'_>, id: &PointerRna, path: &str) -> Option<Bound> {
        let found = self.resolve(rna, id, path);
        let r = self.note(found)??;
        let main = rna.main().ok()?;
        match r.prop? {
            PropRef::Id(at) => custom(main, r.ptr, at),
            prop @ PropRef::Rna(def) => {
                let p = rna.brna.prop(def);
                let kind = kind_of(p)?;
                let array_length = self.note(rna.property_array_length(&r.ptr, def))?.unwrap_or(0) as usize;
                let subtype = p.subtype;
                let info = PropInfo {
                    kind,
                    subtype: match subtype {
                        PROP_TRANSLATION | PROP_XYZ | PROP_EULER | PROP_COLOR | PROP_COORDS => PropSubType::Xyz,
                        PROP_QUATERNION => PropSubType::Quaternion,
                        _ => PropSubType::Other,
                    },
                    array_length,
                    mix_mode: match subtype {
                        PROP_QUATERNION if array_length == 4 => MixMode::Quaternion,
                        PROP_AXISANGLE if array_length == 4 => MixMode::AxisAngle,
                        _ if p.flag & PROP_PROPORTIONAL != 0 => MixMode::Multiply,
                        _ => MixMode::Add,
                    },
                };
                let (set, limits) = self.callbacks(p)?;
                let default = self.defaults(rna, &r.ptr, def, info)?;
                let member = p.dna.as_ref().filter(|_| set == Some(false)).and_then(|a| member_at(main, a, &r.ptr));
                let is_quantized = kind == PropKind::Float && matches!(subtype, PROP_COLOR | PROP_COLOR_GAMMA);
                let number = Number::of_raw(p.rawtype).filter(|n| match kind {
                    PropKind::Float => matches!(n, Number::F32 | Number::F64) || !is_quantized,
                    PropKind::Boolean => !p.def.booleannegative && p.def.booleanbit == 0,
                    PropKind::Int => true,
                    PropKind::Enum => !p.def.enumbitflags,
                });
                let count = array_length.max(1);
                Some(Bound {
                    info,
                    default,
                    access: match (member, number) {
                        (Some(at), Some(number)) => Access::Direct(at, number),
                        _ => Access::Rna,
                    },
                    limits,
                    at: match (&p.dna, member) {
                        (Some(a), Some(at)) => Some((at, a.elem_size as usize * count)),
                        _ => r.ptr.dna().ok().map(|at| (at, usize::MAX)),
                    },
                    prop,
                    ptr: r.ptr,
                    element: r.index,
                    is_writable: set.is_some() && p.flag & PROP_ANIMATABLE != 0,
                })
            }
        }
        .map(|b| Bound { element: r.index, ..b })
    }

    /// Whether a property has a callback that writes it (nothing when that isn't ported), and its
    /// limits. Nothing at all when it can't be read.
    fn callbacks(&mut self, p: &PropertyRna) -> Option<(Option<bool>, Limits)> {
        // The limits are only for writing.
        fn both(set: Option<bool>, array: Option<bool>, asks: Option<bool>, fixed: [f32; 2]) -> (Option<bool>, Limits) {
            let limits = if asks == Some(true) { Limits::Ask } else { Limits::Fixed(fixed) };
            (set.zip(array).zip(asks).map(|((a, b), _)| a || b), limits)
        }
        Some(match &p.kind {
            PropertyKind::Float(k) => {
                self.note(k.get.get())?;
                self.note(k.getarray.get())?;
                let set = self.note(k.set.get()).map(|f| f.is_some());
                let array = self.note(k.setarray.get()).map(|f| f.is_some());
                let asks = self.note(k.range.get()).map(|f| f.is_some());
                both(set, array, asks, [k.hardmin, k.hardmax])
            }
            PropertyKind::Int(k) => {
                self.note(k.get.get())?;
                self.note(k.getarray.get())?;
                let set = self.note(k.set.get()).map(|f| f.is_some());
                let array = self.note(k.setarray.get()).map(|f| f.is_some());
                let asks = self.note(k.range.get()).map(|f| f.is_some());
                both(set, array, asks, [k.hardmin as f32, k.hardmax as f32])
            }
            PropertyKind::Bool(k) => {
                self.note(k.get.get())?;
                self.note(k.getarray.get())?;
                let set = self.note(k.set.get()).map(|f| f.is_some());
                let array = self.note(k.setarray.get()).map(|f| f.is_some());
                both(set, array, Some(false), [0.0, 1.0])
            }
            PropertyKind::Enum(k) => {
                self.note(k.get.get())?;
                let set = self.note(k.set.get()).map(|f| f.is_some());
                both(set, Some(false), Some(false), [f32::MIN, f32::MAX])
            }
            _ => return None,
        })
    }

    fn defaults(&mut self, rna: &Rna<'_>, ptr: &PointerRna, def: rna::PropId, info: PropInfo) -> Option<Vec<f32>> {
        let is_array = info.array_length > 0;
        let bit = |on: bool| f32::from(u8::from(on));
        Some(match (info.kind, is_array) {
            (PropKind::Float, true) => self.note(rna.float_get_default_array(ptr, def))?,
            (PropKind::Float, false) => vec![self.note(rna.float_get_default(ptr, def))?],
            (PropKind::Int, true) => {
                self.note(rna.int_get_default_array(ptr, def))?.into_iter().map(|v| v as f32).collect()
            }
            (PropKind::Int, false) => vec![self.note(rna.int_get_default(ptr, def))? as f32],
            (PropKind::Boolean, true) => {
                self.note(rna.boolean_get_default_array(ptr, def))?.into_iter().map(bit).collect()
            }
            (PropKind::Boolean, false) => vec![bit(self.note(rna.boolean_get_default(ptr, def))?)],
            (PropKind::Enum, _) => vec![self.note(rna.enum_get_default(ptr, def))? as f32],
        })
    }

    fn read(&self, rna: &Rna<'_>, prop: PropId, index: usize) -> f32 {
        let Some(b) = self.props.get(prop as usize) else { return 0.0 };
        if let Access::Direct(at, number) = b.access {
            let bytes = rna.main().ok().and_then(|m| m.bytes(at));
            return bytes.and_then(|d| number.get(d.get(index * number.size()..)?)).unwrap_or(0.0);
        }
        let is_array = b.info.array_length > 0;
        let bit = |on: bool| f32::from(u8::from(on));
        let value = match (b.info.kind, is_array) {
            (PropKind::Float, true) => rna.float_get_index(&b.ptr, b.prop, index),
            (PropKind::Float, false) => rna.float_get(&b.ptr, b.prop),
            (PropKind::Int, true) => rna.int_get_index(&b.ptr, b.prop, index).map(|v| v as f32),
            (PropKind::Int, false) => rna.int_get(&b.ptr, b.prop).map(|v| v as f32),
            (PropKind::Boolean, true) => rna.boolean_get_index(&b.ptr, b.prop, index).map(bit),
            (PropKind::Boolean, false) => rna.boolean_get(&b.ptr, b.prop).map(bit),
            (PropKind::Enum, _) => rna.enum_get(&b.ptr, b.prop).map(|v| v as f32),
        };
        value.unwrap_or(0.0)
    }

    /// The limits of a property now.
    fn limits(&self, rna: &Rna<'_>, b: &Bound) -> [f32; 2] {
        match (b.limits, b.prop, b.info.kind) {
            (Limits::Fixed(limits), ..) => limits,
            (Limits::Ask, PropRef::Rna(def), PropKind::Float) => {
                rna.float_range(&b.ptr, def).map_or([f32::MIN, f32::MAX], |r| [r.min, r.max])
            }
            (Limits::Ask, PropRef::Rna(def), _) => {
                rna.int_range(&b.ptr, def).map_or([f32::MIN, f32::MAX], |r| [r.min as f32, r.max as f32])
            }
            (Limits::Ask, ..) => [f32::MIN, f32::MAX],
        }
    }

    fn write(&self, rna: &mut Rna<'_>, prop: PropId, index: usize, value: f32) {
        let Some(b) = self.props.get(prop as usize) else { return };
        // `RNA_property_float_clamp`.
        let [min, max] = self.limits(rna, b);
        let value = if value < min {
            min
        } else if value > max {
            max
        } else {
            value
        };
        if let Access::Direct(at, number) = b.access {
            let bytes = rna.main_mut().ok().and_then(|m| m.bytes_mut(at));
            if let Some(d) = bytes.and_then(|d| d.get_mut(index * number.size()..)) {
                number.put(d, value);
            }
            return;
        }
        let is_array = b.info.array_length > 0;
        // Callbacks were all there when the path was looked up; what else can fail is nothing to do here.
        let _ = match (b.info.kind, is_array) {
            (PropKind::Float, true) => rna.float_set_index(&b.ptr, b.prop, index, value),
            (PropKind::Float, false) => rna.float_set(&b.ptr, b.prop, value),
            (PropKind::Int, true) => rna.int_set_index(&b.ptr, b.prop, index, value as i32),
            (PropKind::Int, false) => rna.int_set(&b.ptr, b.prop, value as i32),
            (PropKind::Boolean, true) => rna.boolean_set_index(&b.ptr, b.prop, index, value != 0.0),
            (PropKind::Boolean, false) => rna.boolean_set(&b.ptr, b.prop, value != 0.0),
            (PropKind::Enum, _) => rna.enum_set(&b.ptr, b.prop, value as i32),
        };
    }
}

/// A custom property (`IDProperty`): its default and limits are with the settings of its button.
fn custom(main: &dyn RnaData, ptr: PointerRna, at: DataPtr) -> Option<Bound> {
    let p: IDProperty = *main.dna::<IDProperty>(at).ok()?;
    let is_array = p.r#type == IDP_ARRAY;
    let kind = if is_array { p.subtype } else { p.r#type };
    let number = Number::of_idprop(kind)?;
    let data = std::mem::offset_of!(IDProperty, data);
    let first = if is_array {
        main.follow(at.offset(data + std::mem::offset_of!(dna::IDPropertyData, pointer))).ok()??
    } else {
        at.offset(data + std::mem::offset_of!(dna::IDPropertyData, val))
    };
    let length = if is_array { usize::try_from(p.len).ok()? } else { 0 };
    let count = length.max(1);
    let ui = main.follow(at.offset(std::mem::offset_of!(IDProperty, ui_data))).ok().flatten();
    // The array with the defaults, as far as there is one.
    let array = |offset: usize, n: i32, number: Number| -> Vec<f32> {
        let values = ui.and_then(|ui| main.follow(ui.offset(offset)).ok()?).and_then(|a| main.bytes(a));
        let n = usize::try_from(n).unwrap_or(0).min(count);
        values.map_or_else(Vec::new, |b| b.chunks(number.size()).take(n).filter_map(|c| number.get(c)).collect())
    };
    let mut limits = [f32::MIN, f32::MAX];
    let (kind, single, list) = match number {
        Number::I32 => {
            let d = ui.and_then(|ui| main.dna::<dna::IDPropertyUIDataInt>(ui).ok());
            if let Some(d) = d.filter(|d| d.min < d.max) {
                limits = [d.min as f32, d.max as f32];
            }
            let list = d.map(|d| {
                let offset = std::mem::offset_of!(dna::IDPropertyUIDataInt, default_array);
                array(offset, d.default_array_len, Number::I32)
            });
            (PropKind::Int, d.map_or(0.0, |d| d.default_value as f32), list)
        }
        Number::I8 => {
            let d = ui.and_then(|ui| main.dna::<dna::IDPropertyUIDataBool>(ui).ok());
            let list = d.map(|d| {
                let offset = std::mem::offset_of!(dna::IDPropertyUIDataBool, default_array);
                array(offset, d.default_array_len, Number::I8)
            });
            (PropKind::Boolean, d.map_or(0.0, |d| f32::from(d.default_value)), list)
        }
        _ => {
            let d = ui.and_then(|ui| main.dna::<dna::IDPropertyUIDataFloat>(ui).ok());
            if let Some(d) = d.filter(|d| d.min < d.max) {
                limits = [d.min as f32, d.max as f32];
            }
            let list = d.map(|d| {
                let offset = std::mem::offset_of!(dna::IDPropertyUIDataFloat, default_array);
                array(offset, d.default_array_len, Number::F64)
            });
            (PropKind::Float, d.map_or(0.0, |d| d.default_value as f32), list)
        }
    };
    let mut default = vec![single; count];
    default.iter_mut().zip(list.unwrap_or_default()).for_each(|(d, v)| *d = v);
    Some(Bound {
        info: PropInfo { kind, subtype: PropSubType::Other, array_length: length, mix_mode: MixMode::Add },
        default,
        ptr,
        prop: PropRef::Id(at),
        access: Access::Direct(first, number),
        limits: Limits::Fixed(limits),
        at: Some((first, count * number.size())),
        element: None,
        is_writable: true,
    })
}

/// An ID with the properties looked up so far, as the animation system works on it.
pub struct RnaId<'p, 'r> {
    pub props: &'p mut RnaProps,
    pub rna: Rna<'r>,
    /// The ID.
    pub ptr: PointerRna,
}

impl AnimatedData for RnaId<'_, '_> {
    fn resolve(&mut self, rna_path: &str) -> Option<PropId> {
        self.props.bind(&self.rna, &self.ptr, rna_path).filter(|p| self.props.is_writable(*p))
    }

    fn info(&self, prop: PropId) -> PropInfo {
        self.props.info(prop)
    }

    fn default_value(&self, prop: PropId, index: usize) -> f32 {
        self.props.default_value(prop, index)
    }

    fn read(&self, prop: PropId, index: usize) -> f32 {
        self.props.read(&self.rna, prop, index)
    }

    fn write(&mut self, prop: PropId, index: usize, value: f32) {
        self.props.write(&mut self.rna, prop, index, value);
    }
}

impl RnaProps {
    /// What the animation system has to know of a property.
    #[must_use]
    pub fn info(&self, prop: PropId) -> PropInfo {
        self.props.get(prop as usize).map_or(NO_PROP, |b| b.info)
    }

    /// The default of an element.
    #[must_use]
    pub fn default_value(&self, prop: PropId, index: usize) -> f32 {
        self.props.get(prop as usize).and_then(|b| b.default.get(index)).copied().unwrap_or(0.0)
    }

    /// An element as it is now.
    #[must_use]
    pub fn value(&self, rna: &Rna<'_>, prop: PropId, index: usize) -> f32 {
        self.read(rna, prop, index)
    }
}
