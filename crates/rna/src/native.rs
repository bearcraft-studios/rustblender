// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/makesrna.cc (v5.3.1): what the C++ written by
// rna_def_property_get_func, rna_def_property_set_func, rna_def_property_length_func and
// rna_def_property_begin_func does.

//! Properties that are a DNA member: reading and writing it, with the original's conversions,
//! bits and limits.

use crate::callbacks::{Range, Res, RnaError};
use crate::context::{CollectionPropertyIterator, Data, IterState, PointerRna, PropRef, Rna};
use crate::data::DataPtr;
use crate::internal_types::{DnaAccess, PropId, PropertyKind, PropertyRna};
use crate::types::*;
use dna::Ptr;
use makesdna::Prim;

/// A number as DNA has it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Raw {
    I(i64),
    F(f64),
}

pub(crate) fn raw_read(prim: Prim, b: &[u8]) -> Option<Raw> {
    fn le<const N: usize>(b: &[u8]) -> Option<[u8; N]> {
        b.get(..N)?.try_into().ok()
    }
    Some(match prim {
        Prim::I8 => Raw::I(i64::from(i8::from_le_bytes(le(b)?))),
        Prim::U8 => Raw::I(i64::from(u8::from_le_bytes(le(b)?))),
        Prim::I16 => Raw::I(i64::from(i16::from_le_bytes(le(b)?))),
        Prim::U16 => Raw::I(i64::from(u16::from_le_bytes(le(b)?))),
        Prim::I32 => Raw::I(i64::from(i32::from_le_bytes(le(b)?))),
        Prim::U32 => Raw::I(i64::from(u32::from_le_bytes(le(b)?))),
        Prim::I64 => Raw::I(i64::from_le_bytes(le(b)?)),
        Prim::U64 => Raw::I(u64::from_le_bytes(le(b)?) as i64),
        Prim::F32 => Raw::F(f64::from(f32::from_le_bytes(le(b)?))),
        Prim::F64 => Raw::F(f64::from_le_bytes(le(b)?)),
        Prim::Other => return None,
    })
}

/// Writes a number as C's casts do: cut to the member's width.
fn raw_size(prim: Prim) -> usize {
    match prim {
        Prim::I8 | Prim::U8 => 1,
        Prim::I16 | Prim::U16 => 2,
        Prim::I32 | Prim::U32 | Prim::F32 => 4,
        Prim::I64 | Prim::U64 | Prim::F64 => 8,
        Prim::Other => 0,
    }
}

fn raw_write(prim: Prim, b: &mut [u8], v: Raw) -> Option<()> {
    let i = match v {
        Raw::I(i) => i,
        Raw::F(f) => f as i64,
    };
    let f = match v {
        Raw::I(i) => i as f64,
        Raw::F(f) => f,
    };
    let mut put = |v: &[u8]| b.get_mut(..v.len()).map(|d| d.copy_from_slice(v));
    match prim {
        Prim::I8 | Prim::U8 => put(&(i as u8).to_le_bytes()),
        Prim::I16 | Prim::U16 => put(&(i as u16).to_le_bytes()),
        Prim::I32 | Prim::U32 => put(&(i as u32).to_le_bytes()),
        Prim::I64 | Prim::U64 => put(&(i as u64).to_le_bytes()),
        Prim::F32 => put(&(f as f32).to_le_bytes()),
        Prim::F64 => put(&f.to_le_bytes()),
        Prim::Other => None,
    }
}

/// A value of a number property.
pub(crate) trait Number: Copy + Default + PartialEq + 'static {
    fn from_raw(v: Raw) -> Self;
    fn to_raw(self) -> Raw;
}

impl Number for bool {
    fn from_raw(v: Raw) -> bool {
        match v {
            Raw::I(i) => i != 0,
            Raw::F(f) => f != 0.0,
        }
    }
    fn to_raw(self) -> Raw {
        Raw::I(i64::from(self))
    }
}

impl Number for i32 {
    fn from_raw(v: Raw) -> i32 {
        match v {
            Raw::I(i) => i as i32,
            Raw::F(f) => f as i32,
        }
    }
    fn to_raw(self) -> Raw {
        Raw::I(i64::from(self))
    }
}

impl Number for f32 {
    fn from_raw(v: Raw) -> f32 {
        match v {
            Raw::I(i) => i as f32,
            Raw::F(f) => f as f32,
        }
    }
    fn to_raw(self) -> Raw {
        Raw::F(f64::from(self))
    }
}

/// `unit_float_to_uchar_clamp`.
fn unit_float_to_uchar_clamp(v: f32) -> u8 {
    if v <= 0.0 {
        0
    } else if v > 1.0 - 0.5 / 255.0 {
        255
    } else {
        (255.0 * v + 0.5) as u8
    }
}

/// `rna_enum_bitmask`: the bits an enum's items use.
fn enum_bitmask(p: &PropertyRna) -> i64 {
    let PropertyKind::Enum(e) = &p.kind else { return 0 };
    i64::from(e.items().iter().filter(|i| !i.identifier.is_empty()).fold(0, |a, i| a | i.value))
}

/// `BLI_strncpy_utf8`: as much of `s` as fits without cutting a character.
fn utf8_prefix(s: &[u8], max: usize) -> &[u8] {
    let mut n = s.len().min(max);
    while n > 0 && n < s.len() && s.get(n).is_some_and(|b| b & 0xC0 == 0x80) {
        n -= 1;
    }
    s.get(..n).unwrap_or(s)
}

impl Rna<'_> {
    /// The address of a member from its struct's.
    pub(crate) fn member_at(&self, a: &DnaAccess, ptr: &PointerRna) -> Res<DataPtr> {
        let main = self.main()?;
        let mut at = ptr.dna()?.offset(a.offset as usize);
        for &offset in &a.derefs {
            at = main.follow(at)?.ok_or(RnaError::NoData)?.offset(offset as usize);
        }
        Ok(at)
    }

    fn native<'p>(&self, prop: PropId, p: &'p PropertyRna) -> Res<&'p DnaAccess> {
        p.dna.as_ref().ok_or_else(|| self.brna.not_in_dna(prop))
    }

    fn raw_at(&self, a: &DnaAccess, at: DataPtr) -> Res<Raw> {
        raw_read(a.prim, self.main()?.bytes(at).ok_or(RnaError::NoData)?).ok_or(RnaError::WrongType)
    }

    fn write_raw(&mut self, prim: Prim, at: DataPtr, v: Raw) -> Res<()> {
        let b = self.main_mut()?.bytes_mut(at, raw_size(prim)).ok_or(RnaError::NoData)?;
        raw_write(prim, b, v).ok_or(RnaError::WrongType)
    }

    /// The number a property's member holds.
    pub(crate) fn native_get<T: Number>(&self, prop: PropId, ptr: &PointerRna) -> Res<T> {
        let p = self.brna.prop(prop);
        let a = self.native(prop, p)?;
        let v = self.raw_at(a, self.member_at(a, ptr)?)?;
        if p.type_ == PROP_BOOLEAN && p.def.booleanbit != 0 {
            let Raw::I(i) = v else { return Err(RnaError::WrongType) };
            return Ok(T::from_raw(Raw::I(i64::from((i & p.def.booleanbit != 0) != p.def.booleannegative))));
        }
        if p.type_ == PROP_ENUM && p.def.enumbitflags {
            let Raw::I(i) = v else { return Err(RnaError::WrongType) };
            return Ok(T::from_raw(Raw::I(i & enum_bitmask(p))));
        }
        if p.def.booleannegative {
            return Ok(T::from_raw(Raw::I(i64::from(!bool::from_raw(v)))));
        }
        Ok(T::from_raw(v))
    }

    /// The limits a number is kept in: its range callback's, or its hard limits.
    pub(crate) fn int_limits(&self, p: &PropertyRna, ptr: &PointerRna) -> Res<(i32, i32)> {
        let PropertyKind::Int(k) = &p.kind else { return Ok((i32::MIN, i32::MAX)) };
        let Some(range) = k.range.get()? else { return Ok((k.hardmin, k.hardmax)) };
        let mut r = Range { min: i32::MIN, max: i32::MAX, softmin: k.softmin, softmax: k.softmax };
        range(self, ptr, &mut r)?;
        Ok((r.min, r.max))
    }

    pub(crate) fn float_limits(&self, p: &PropertyRna, ptr: &PointerRna) -> Res<(f32, f32)> {
        let PropertyKind::Float(k) = &p.kind else { return Ok((-f32::MAX, f32::MAX)) };
        let Some(range) = k.range.get()? else { return Ok((k.hardmin, k.hardmax)) };
        let mut r = Range { min: -f32::MAX, max: f32::MAX, softmin: k.softmin, softmax: k.softmax };
        range(self, ptr, &mut r)?;
        Ok((r.min, r.max))
    }

    /// `rna_clamp_value`, as `std::clamp`: the upper limit first when they are the wrong way.
    fn clamp(&self, p: &PropertyRna, ptr: &PointerRna, v: Raw) -> Res<Raw> {
        Ok(match (p.type_, v) {
            (PROP_INT, Raw::I(i)) => {
                let (min, max) = self.int_limits(p, ptr)?;
                let (min, max) = (i64::from(min), i64::from(max));
                Raw::I(if i < min {
                    min
                } else if i > max {
                    max
                } else {
                    i
                })
            }
            (PROP_FLOAT, Raw::F(f)) => {
                let (min, max) = self.float_limits(p, ptr)?;
                let (min, max) = (f64::from(min), f64::from(max));
                Raw::F(if f < min {
                    min
                } else if f > max {
                    max
                } else {
                    f
                })
            }
            _ => v,
        })
    }

    pub(crate) fn native_set<T: Number>(&mut self, prop: PropId, ptr: &PointerRna, value: T) -> Res<()> {
        let p = self.brna.prop(prop);
        let a = self.native(prop, p)?;
        let at = self.member_at(a, ptr)?;
        let bits = |v: Raw| if let Raw::I(i) = v { Ok(i) } else { Err(RnaError::WrongType) };
        let v = if p.type_ == PROP_BOOLEAN && p.def.booleanbit != 0 {
            let i = bits(self.raw_at(a, at)?)?;
            let on = bool::from_raw(value.to_raw()) != p.def.booleannegative;
            Raw::I(if on { i | p.def.booleanbit } else { i & !p.def.booleanbit })
        } else if p.type_ == PROP_ENUM && p.def.enumbitflags {
            let i = bits(self.raw_at(a, at)?)?;
            Raw::I((i & !enum_bitmask(p)) | bits(value.to_raw())?)
        } else if p.def.booleannegative {
            Raw::I(i64::from(!bool::from_raw(value.to_raw())))
        } else {
            self.clamp(p, ptr, value.to_raw())?
        };
        self.write_raw(a.prim, at, v)
    }

    /// Whether the elements of a member of one number are its bits.
    fn bits_of_one(p: &PropertyRna, a: &DnaAccess) -> bool {
        a.array_length == 1 && p.def.booleanbit != 0
    }

    fn color_quantize(p: &PropertyRna) -> bool {
        p.type_ == PROP_FLOAT
            && matches!(p.subtype, PROP_COLOR | PROP_COLOR_GAMMA)
            && !matches!(&*p.def.dnatype, "float" | "double")
    }

    pub(crate) fn native_get_array<T: Number>(&self, prop: PropId, ptr: &PointerRna, values: &mut [T]) -> Res<()> {
        let p = self.brna.prop(prop);
        let a = self.native(prop, p)?;
        let at = self.member_at(a, ptr)?;
        let (bit, negative) = (p.def.booleanbit, p.def.booleannegative);
        let quantize = Self::color_quantize(p);
        if Self::bits_of_one(p, a) {
            let Raw::I(i) = self.raw_at(a, at)? else { return Err(RnaError::WrongType) };
            for (k, v) in values.iter_mut().enumerate() {
                let on = i & bit.checked_shl(k as u32).unwrap_or(0) != 0;
                *v = T::from_raw(Raw::I(i64::from(on != negative)));
            }
            return Ok(());
        }
        let size = a.elem_size as usize;
        let bytes = self.main()?.slice(at, size * values.len())?;
        for (v, b) in values.iter_mut().zip(bytes.chunks_exact(size.max(1))) {
            let raw = raw_read(a.prim, b).ok_or(RnaError::WrongType)?;
            *v = T::from_raw(match raw {
                Raw::I(i) if bit != 0 => Raw::I(i64::from((i & bit != 0) != negative)),
                Raw::I(i) if quantize => Raw::F(f64::from(i as f32 * (1.0 / 255.0))),
                _ if negative => Raw::I(i64::from(!bool::from_raw(raw))),
                _ => raw,
            });
        }
        Ok(())
    }

    pub(crate) fn native_set_array<T: Number>(&mut self, prop: PropId, ptr: &PointerRna, values: &[T]) -> Res<()> {
        let p = self.brna.prop(prop);
        let a = self.native(prop, p)?;
        let at = self.member_at(a, ptr)?;
        let (bit, negative) = (p.def.booleanbit, p.def.booleannegative);
        let on = |v: T| bool::from_raw(v.to_raw()) != negative;
        if Self::bits_of_one(p, a) {
            let Raw::I(mut i) = self.raw_at(a, at)? else { return Err(RnaError::WrongType) };
            for (k, &v) in values.iter().enumerate() {
                let b = bit.checked_shl(k as u32).unwrap_or(0);
                i = if on(v) { i | b } else { i & !b };
            }
            return self.write_raw(a.prim, at, Raw::I(i));
        }
        let quantize = Self::color_quantize(p);
        for (k, &v) in values.iter().enumerate() {
            let at = at.offset(k * a.elem_size as usize);
            let raw = if bit != 0 {
                let Raw::I(i) = self.raw_at(a, at)? else { return Err(RnaError::WrongType) };
                Raw::I(if on(v) { i | bit } else { i & !bit })
            } else if quantize {
                Raw::I(i64::from(unit_float_to_uchar_clamp(f32::from_raw(v.to_raw()))))
            } else if negative {
                Raw::I(i64::from(on(v)))
            } else {
                self.clamp(p, ptr, v.to_raw())?
            };
            self.write_raw(a.prim, at, raw)?;
        }
        Ok(())
    }

    /// A string member: a `char` array, or a pointer to a string of its own.
    pub(crate) fn native_string(&self, prop: PropId, ptr: &PointerRna) -> Res<&[u8]> {
        let p = self.brna.prop(prop);
        let a = self.native(prop, p)?;
        let at = self.member_at(a, ptr)?;
        let main = self.main()?;
        if a.pointer_level == 1 {
            return Ok(match main.follow(at)? {
                Some(s) => main.c_str(s)?,
                None => &[],
            });
        }
        let b = main.slice(at, a.size as usize)?;
        Ok(b.split(|&c| c == 0).next().unwrap_or(&[]))
    }

    pub(crate) fn native_set_string(&mut self, prop: PropId, ptr: &PointerRna, value: &[u8]) -> Res<()> {
        let p = self.brna.prop(prop);
        let a = self.native(prop, p)?;
        let at = self.member_at(a, ptr)?;
        let value = value.split(|&c| c == 0).next().unwrap_or(&[]);
        if a.pointer_level == 1 {
            let old = self.main()?.follow(at)?;
            let main = self.main_mut()?;
            if let Some(old) = old {
                main.free(old);
            }
            let new = if value.is_empty() {
                Ptr::NULL
            } else {
                let mut text = value.to_vec();
                text.push(0);
                main.alloc(at, 0, &text).addr
            };
            return main.write(at, new);
        }
        let maxlength = if let PropertyKind::String(s) = &p.kind { s.maxlength.max(0) as usize } else { 0 };
        let size = if maxlength == 0 { a.size as usize } else { maxlength.min(a.size as usize) };
        let room = size.saturating_sub(1);
        // Paths and bytes are cut anywhere, text between characters.
        let bytes = matches!(p.subtype, PROP_FILEPATH | PROP_DIRPATH | PROP_FILENAME | PROP_BYTESTRING);
        let value = if bytes { value.get(..room).unwrap_or(value) } else { utf8_prefix(value, room) };
        let d = self.main_mut()?.bytes_mut(at, size).ok_or(RnaError::NoData)?;
        for (i, b) in d.iter_mut().enumerate().take(value.len() + 1) {
            *b = value.get(i).copied().unwrap_or(0);
        }
        Ok(())
    }

    /// What a pointer member points at, or the struct member itself.
    pub(crate) fn native_pointer(&self, prop: PropId, ptr: &PointerRna) -> Res<Option<DataPtr>> {
        let a = self.native(prop, self.brna.prop(prop))?;
        let at = self.member_at(a, ptr)?;
        if a.pointer_level == 0 { Ok(Some(at)) } else { self.main()?.follow(at) }
    }

    /// Where a pointer member is, to write it.
    pub(crate) fn native_pointer_at(&self, prop: PropId, ptr: &PointerRna) -> Res<DataPtr> {
        let a = self.native(prop, self.brna.prop(prop))?;
        self.member_at(a, ptr)
    }

    /// The length of an array collection, when it is a member or fixed. `None` for lists.
    pub(crate) fn native_length(&self, prop: PropId, ptr: &PointerRna) -> Res<Option<i32>> {
        let p = self.brna.prop(prop);
        if p.def.dnalengthname.is_empty() && p.def.dnalengthfixed == 0 {
            return Ok(None);
        }
        let a = self.native(prop, p)?;
        if a.pointer_level > 0 && self.main()?.follow(self.member_at(a, ptr)?)?.is_none() {
            return Ok(Some(0));
        }
        Ok(Some(match &a.length {
            Some(l) => i32::from_raw(self.raw_at(l, self.member_at(l, ptr)?)?),
            None => p.def.dnalengthfixed,
        }))
    }

    /// Starts going through a list or array member (`rna_iterator_listbase_begin`,
    /// `rna_iterator_array_begin`).
    pub(crate) fn native_begin(
        &self,
        prop: PropId,
        iter: &mut CollectionPropertyIterator,
        ptr: &PointerRna,
    ) -> Res<()> {
        let p = self.brna.prop(prop);
        let a = self.native(prop, p)?;
        let at = self.member_at(a, ptr)?;
        let main = self.main()?;
        if let Some(length) = self.native_length(prop, ptr)? {
            let data = if a.pointer_level == 0 { Some(at) } else { main.follow(at)? };
            let itemsize = match (a.pointer_level, a.sdna_struct) {
                (0 | 1, Some(s)) => dna::current().and_then(|d| d.structs.get(s as usize)).map_or(0, |s| s.size),
                (0, None) => a.elem_size as usize,
                _ => 8,
            };
            return self.iterator_array_begin(iter, data, length, itemsize as u32, None);
        }
        let list = if a.pointer_level == 0 { Some(at) } else { main.follow(at)? };
        self.iterator_listbase_begin(iter, list, None)
    }

    pub fn iterator_listbase_begin(
        &self,
        iter: &mut CollectionPropertyIterator,
        list: Option<DataPtr>,
        skip: Option<crate::context::IteratorSkip>,
    ) -> Res<()> {
        let link = match list {
            Some(l) => self.main()?.follow(l)?,
            None => None,
        };
        iter.internal = IterState::ListBase { link, flag: 0, skip };
        iter.valid = link.is_some();
        match (skip, link) {
            (Some(skip), Some(l)) if skip(self, iter, l) => self.iterator_listbase_next(iter),
            _ => Ok(()),
        }
    }

    /// `rna_iterator_listbase_next`. Every list's links begin with `next`. A list the original
    /// makes for the iterator alone is gathered items here.
    pub fn iterator_listbase_next(&self, iter: &mut CollectionPropertyIterator) -> Res<()> {
        if let IterState::Items { items, index } = &mut iter.internal {
            *index += 1;
            iter.valid = *index < items.len();
            return Ok(());
        }
        let main = self.main()?;
        loop {
            let IterState::ListBase { link, skip, .. } = &mut iter.internal else { return Err(RnaError::WrongType) };
            if let Some(l) = *link {
                *link = main.follow(l)?;
            }
            let (now, skip) = (*link, *skip);
            iter.valid = now.is_some();
            match (skip, now) {
                (Some(skip), Some(l)) if skip(self, iter, l) => {}
                _ => return Ok(()),
            }
        }
    }

    pub fn iterator_array_begin(
        &self,
        iter: &mut CollectionPropertyIterator,
        data: Option<DataPtr>,
        length: i32,
        itemsize: u32,
        skip: Option<crate::context::IteratorSkip>,
    ) -> Res<()> {
        let (Some(at), true) = (data, length > 0) else {
            iter.internal = IterState::None;
            iter.valid = false;
            return Ok(());
        };
        iter.internal = IterState::Array { at, index: 0, length, itemsize, skip };
        iter.valid = true;
        if skip.is_some_and(|s| s(self, iter, at)) { self.iterator_array_next(iter) } else { Ok(()) }
    }

    /// `rna_iterator_array_next`.
    pub fn iterator_array_next(&self, iter: &mut CollectionPropertyIterator) -> Res<()> {
        loop {
            let IterState::Array { at, index, length, itemsize, skip } = &mut iter.internal else {
                return Err(RnaError::WrongType);
            };
            *index += 1;
            *at = at.offset(*itemsize as usize);
            let (now, valid, skip) = (*at, index < length, *skip);
            iter.valid = valid;
            if !valid || !skip.is_some_and(|s| s(self, iter, now)) {
                return Ok(());
            }
        }
    }

    /// The data an iterator is at: `rna_iterator_listbase_get`, `rna_iterator_array_get`, and
    /// with `deref` `rna_iterator_array_dereference_get`.
    pub fn iterator_get(&self, iter: &CollectionPropertyIterator, deref: bool) -> Res<Option<DataPtr>> {
        match &iter.internal {
            IterState::ListBase { link, .. } => Ok(*link),
            IterState::Array { at, .. } if deref => self.main()?.follow(*at),
            IterState::Array { at, .. } => Ok(Some(*at)),
            _ => Err(RnaError::WrongType),
        }
    }

    /// A new iterator over `prop` of `ptr`, at nothing yet.
    #[must_use]
    pub fn iterator(&self, ptr: &PointerRna, prop: impl Into<PropRef>) -> CollectionPropertyIterator {
        CollectionPropertyIterator {
            parent: ptr.clone(),
            prop: prop.into(),
            internal: IterState::None,
            idprop: false,
            level: 0,
            ptr: PointerRna::default(),
            valid: false,
        }
    }
}

impl From<DataPtr> for Data {
    fn from(d: DataPtr) -> Data {
        Data::Dna(d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_cut_as_c_cuts_them() {
        let mut b = [0u8; 8];
        raw_write(Prim::I16, &mut b, Raw::I(70000)).unwrap();
        assert_eq!(raw_read(Prim::I16, &b), Some(Raw::I(4464)));
        assert_eq!(raw_read(Prim::U16, &b), Some(Raw::I(4464)));
        raw_write(Prim::U8, &mut b, Raw::I(200)).unwrap();
        assert_eq!(raw_read(Prim::I8, &b), Some(Raw::I(-56)));
        assert_eq!(raw_read(Prim::U8, &b), Some(Raw::I(200)));
        assert_eq!(f32::from_raw(Raw::I(16_777_217)), 16_777_216.0);
        assert_eq!([0.0, 0.5, 1.0, 2.0, -1.0].map(unit_float_to_uchar_clamp), [0, 128, 255, 255, 0]);
    }

    #[test]
    fn text_is_cut_between_characters() {
        assert_eq!(utf8_prefix("aé".as_bytes(), 2), b"a");
        assert_eq!(utf8_prefix("aé".as_bytes(), 3), "aé".as_bytes());
        assert_eq!(utf8_prefix(b"abc", 2), b"ab");
    }
}
