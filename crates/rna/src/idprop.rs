// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/idprop.cc (v5.3.1): finding, making, changing and
// freeing ID properties. Until blenkernel has it.

//! ID properties: values stored by name with an ID or one of its structs. Custom properties, and
//! the values of properties Python defines.

use crate::callbacks::{Res, RnaError};
use crate::data::{DataPtr, RnaData};
use dna::{DnaStruct, IDProperty, IDPropertyData, Ptr, str_of};
use std::mem::offset_of;

pub const IDP_STRING: i8 = 0;
pub const IDP_INT: i8 = 1;
pub const IDP_FLOAT: i8 = 2;
pub const IDP_ARRAY: i8 = 5;
pub const IDP_GROUP: i8 = 6;
pub const IDP_ID: i8 = 7;
pub const IDP_DOUBLE: i8 = 8;
pub const IDP_IDPARRAY: i8 = 9;
pub const IDP_BOOLEAN: i8 = 10;

pub const IDP_STRING_SUB_UTF8: i8 = 0;
/// Bytes, without a terminator counted.
pub const IDP_STRING_SUB_BYTE: i8 = 1;

pub const IDP_FLAG_OVERRIDABLE_LIBRARY: i16 = 1 << 0;
/// The type can't be changed by assigning another (values of defined properties).
pub const IDP_FLAG_STATIC_TYPE: i16 = 1 << 4;
/// The value is the default one, not set by anyone.
pub const IDP_FLAG_GHOST: i16 = 1 << 7;

const MAX_IDPROP_NAME: usize = 64;
/// Where a group's children, and the pointer and number of other types, are.
const DATA: usize = offset_of!(IDProperty, data);

/// The value of an ID property.
#[derive(Clone, Debug, PartialEq)]
pub enum IdValue {
    Int(i32),
    Bool(bool),
    Float(f32),
    Double(f64),
    String(Vec<u8>),
    /// A string that need not be text.
    Bytes(Vec<u8>),
    /// A group without children.
    Group,
    /// The address of an ID, or null.
    Id(Ptr),
    IntArray(Vec<i32>),
    FloatArray(Vec<f32>),
    DoubleArray(Vec<f64>),
    BoolArray(Vec<bool>),
    /// An array of groups, empty.
    GroupArray,
}

/// One ID property in some data.
#[derive(Clone, Copy)]
pub struct IdProp<'a> {
    main: &'a dyn RnaData,
    pub at: DataPtr,
    pub p: &'a IDProperty,
}

impl<'a> IdProp<'a> {
    pub fn new(main: &'a dyn RnaData, at: DataPtr) -> Res<IdProp<'a>> {
        Ok(IdProp { main, at, p: main.dna(at)? })
    }

    #[must_use]
    pub fn type_(&self) -> i8 {
        self.p.r#type
    }

    #[must_use]
    pub fn name(&self) -> String {
        str_of(&self.p.name).into_owned()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.p.len.max(0) as usize
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[must_use]
    pub fn int(&self) -> i32 {
        self.p.data.val
    }

    #[must_use]
    pub fn float(&self) -> f32 {
        f32::from_bits(self.p.data.val as u32)
    }

    #[must_use]
    pub fn double(&self) -> f64 {
        f64::from_bits(u64::from(self.p.data.val as u32) | u64::from(self.p.data.val2 as u32) << 32)
    }

    /// What its pointer points at: an array, a string or an ID.
    pub fn pointee(&self) -> Res<Option<DataPtr>> {
        self.main.follow(self.at.offset(DATA + offset_of!(IDPropertyData, pointer)))
    }

    fn array_bytes(&self, size: usize) -> Res<&'a [u8]> {
        match self.pointee()? {
            Some(at) => self.main.slice(at, self.len() * size),
            None => Ok(&[]),
        }
    }

    /// The elements of an array of `T`.
    pub fn array<T: bytemuck::AnyBitPattern>(&self) -> Res<Vec<T>> {
        let size = size_of::<T>().max(1);
        Ok(self.array_bytes(size)?.chunks_exact(size).map(bytemuck::pod_read_unaligned).collect())
    }

    /// The text or bytes of a string, without its terminator.
    pub fn string(&self) -> Res<&'a [u8]> {
        let b = self.array_bytes(1)?;
        Ok(if self.p.subtype == IDP_STRING_SUB_BYTE { b } else { b.split(|&c| c == 0).next().unwrap_or(b) })
    }

    /// `IDP_GetPropertyFromGroup`: the child of this name.
    pub fn find(&self, name: &str) -> Res<Option<DataPtr>> {
        for at in self.children()? {
            if str_of(&self.main.dna::<IDProperty>(at)?.name) == name {
                return Ok(Some(at));
            }
        }
        Ok(None)
    }

    /// The children of a group, in order.
    pub fn children(&self) -> Res<Vec<DataPtr>> {
        let mut out = Vec::new();
        if self.type_() != IDP_GROUP {
            return Ok(out);
        }
        let mut at = self.main.follow(self.at.offset(DATA + offset_of!(IDPropertyData, group)))?;
        while let Some(p) = at {
            // A damaged file can link a list into a ring.
            if out.len() > 1_000_000 {
                return Err(RnaError::NoData);
            }
            out.push(p);
            at = self.main.follow(p)?;
        }
        Ok(out)
    }
}

/// `IDP_New`: a property that isn't in a group yet, in the ID `owner` belongs to.
pub fn idp_new(main: &mut dyn RnaData, owner: DataPtr, name: &str, value: &IdValue, flag: i16) -> Res<DataPtr> {
    let mut p: IDProperty = bytemuck::Zeroable::zeroed();
    dna::set_str(&mut p.name, name);
    if name.len() >= MAX_IDPROP_NAME && p.name.first() == Some(&0) {
        return Err(RnaError::WrongType);
    }
    p.flag = flag;
    let at = main.alloc(owner, IDProperty::SDNA_INDEX, bytemuck::bytes_of(&p));
    idp_set(main, at, value)?;
    Ok(at)
}

fn le_bytes<T, const N: usize>(v: &[T], f: fn(&T) -> [u8; N]) -> Vec<u8> {
    v.iter().flat_map(f).collect()
}

/// Gives a property a value, of another type too. A group's children are freed by the caller.
pub fn idp_set(main: &mut dyn RnaData, at: DataPtr, value: &IdValue) -> Res<()> {
    let old = IdProp::new(main, at)?;
    let owned = matches!(old.type_(), IDP_STRING | IDP_ARRAY | IDP_IDPARRAY);
    let old = if owned { old.pointee()? } else { None };
    if let Some(old) = old {
        main.free(old);
    }
    // A type, a subtype, the data behind its pointer and the number of elements.
    let (type_, subtype, data, len) = match value {
        IdValue::Int(_) => (IDP_INT, 0, None, 0),
        IdValue::Bool(_) => (IDP_BOOLEAN, 0, None, 0),
        IdValue::Float(_) => (IDP_FLOAT, 0, None, 0),
        IdValue::Double(_) => (IDP_DOUBLE, 0, None, 0),
        IdValue::Group => (IDP_GROUP, 0, None, 0),
        IdValue::Id(_) => (IDP_ID, 0, None, 0),
        IdValue::GroupArray => (IDP_IDPARRAY, 0, None, 0),
        IdValue::String(s) => {
            let mut b: Vec<u8> = s.split(|&c| c == 0).next().unwrap_or(&[]).to_vec();
            b.push(0);
            let n = b.len();
            (IDP_STRING, IDP_STRING_SUB_UTF8, Some(b), n)
        }
        IdValue::Bytes(s) => (IDP_STRING, IDP_STRING_SUB_BYTE, Some(s.clone()), s.len()),
        IdValue::IntArray(v) => (IDP_ARRAY, IDP_INT, Some(le_bytes(v, |x| x.to_le_bytes())), v.len()),
        IdValue::FloatArray(v) => (IDP_ARRAY, IDP_FLOAT, Some(le_bytes(v, |x| x.to_le_bytes())), v.len()),
        IdValue::DoubleArray(v) => (IDP_ARRAY, IDP_DOUBLE, Some(le_bytes(v, |x| x.to_le_bytes())), v.len()),
        IdValue::BoolArray(v) => (IDP_ARRAY, IDP_BOOLEAN, Some(le_bytes(v, |x| [u8::from(*x)])), v.len()),
    };
    let data = data.filter(|d| !d.is_empty()).map(|d| main.alloc(at, 0, &d).addr);
    let p: &mut IDProperty = main.dna_mut(at)?;
    (p.r#type, p.subtype, p.len, p.totallen) = (type_, subtype, len as i32, len as i32);
    p.data = bytemuck::Zeroable::zeroed();
    p.data.pointer = data.unwrap_or(Ptr::NULL);
    match value {
        IdValue::Int(v) => p.data.val = *v,
        IdValue::Bool(v) => p.data.val = i32::from(*v),
        IdValue::Float(v) => p.data.val = v.to_bits() as i32,
        IdValue::Double(v) => (p.data.val, p.data.val2) = (v.to_bits() as i32, (v.to_bits() >> 32) as i32),
        IdValue::Id(id) => p.data.pointer = *id,
        _ => {}
    }
    Ok(())
}

/// `IDP_AddToGroup`: puts a property at the end of a group.
pub fn idp_add_to_group(main: &mut dyn RnaData, group: DataPtr, prop: DataPtr) -> Res<()> {
    let last = main.follow(group.offset(DATA + offset_of!(IDPropertyData, group) + 8))?;
    let p: &mut IDProperty = main.dna_mut(prop)?;
    (p.next, p.prev) = (Ptr::NULL, last.map_or(Ptr::NULL, |l| l.addr));
    if let Some(last) = last {
        main.dna_mut::<IDProperty>(last)?.next = prop.addr;
    }
    let g: &mut IDProperty = main.dna_mut(group)?;
    if last.is_none() {
        g.data.group.first_ = prop.addr;
    }
    g.data.group.last_ = prop.addr;
    g.len += 1;
    Ok(())
}

/// `IDP_FreeFromGroup`.
pub fn idp_free_from_group(main: &mut dyn RnaData, group: DataPtr, prop: DataPtr) -> Res<()> {
    let p: &IDProperty = main.dna(prop)?;
    let (next, prev) = (p.next, p.prev);
    for (link, value, first) in [(prev, next, true), (next, prev, false)] {
        let other = if link.is_null() { None } else { main.find(group, link) };
        if let Some(o) = other {
            let o: &mut IDProperty = main.dna_mut(o)?;
            *(if first { &mut o.next } else { &mut o.prev }) = value;
        } else {
            let l = &mut main.dna_mut::<IDProperty>(group)?.data.group;
            *(if first { &mut l.first_ } else { &mut l.last_ }) = value;
        }
    }
    main.dna_mut::<IDProperty>(group)?.len -= 1;
    idp_free(main, prop)
}

/// `IDP_FreeProperty`: the property with all it owns.
pub fn idp_free(main: &mut dyn RnaData, prop: DataPtr) -> Res<()> {
    let p = IdProp::new(main, prop)?;
    let children = p.children()?;
    let data = if matches!(p.type_(), IDP_STRING | IDP_ARRAY | IDP_IDPARRAY) { p.pointee()? } else { None };
    for c in children {
        idp_free(main, c)?;
    }
    if let Some(d) = data {
        main.free(d);
    }
    main.free(prop);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::FileData;
    use blenloader::writefile::BlockOut;
    use std::borrow::Cow;

    #[test]
    fn values_by_name_in_a_group() {
        let id = BlockOut { code: *b"OB\0\0", sdna_index: 1, old: 0x100, nr: 1, data: Cow::Owned(vec![0; 64]) };
        let mut data = FileData::new(&[id]);
        let d: &mut dyn RnaData = &mut data;
        let owner = d.find(DataPtr { addr: Ptr(0x100), block: 0 }, Ptr(0x100)).unwrap();
        let group = idp_new(d, owner, "user_properties", &IdValue::Group, 0).unwrap();
        let values = [
            ("int", IdValue::Int(-7)),
            ("float", IdValue::Float(1.5)),
            ("double", IdValue::Double(-2.25e100)),
            ("text", IdValue::String("héllo".into())),
            ("list", IdValue::IntArray(vec![1, 2, 3])),
        ];
        for (name, v) in &values {
            let p = idp_new(d, owner, name, v, 0).unwrap();
            idp_add_to_group(d, group, p).unwrap();
        }
        let get = |d: &mut dyn RnaData, n: &str| IdProp::new(d, group).unwrap().find(n).unwrap();
        let at = get(d, "double").unwrap();
        assert_eq!(IdProp::new(d, at).unwrap().double(), -2.25e100);
        let at = get(d, "text").unwrap();
        assert_eq!(IdProp::new(d, at).unwrap().string().unwrap(), "héllo".as_bytes());
        idp_set(d, at, &IdValue::Float(0.5)).unwrap();
        assert_eq!(IdProp::new(d, at).unwrap().float(), 0.5);
        for (n, left) in [("int", 4), ("list", 3), ("float", 2)] {
            let at = get(d, n).unwrap();
            idp_free_from_group(d, group, at).unwrap();
            assert!(get(d, n).is_none());
            let g = IdProp::new(d, group).unwrap();
            assert_eq!((g.len(), g.children().unwrap().len()), (left, left));
        }
    }
}
