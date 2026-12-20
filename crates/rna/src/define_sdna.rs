// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_define.cc (v5.3.1): rna_def_property_sdna and
// the RNA_def_property_*_sdna functions.

//! Tying properties to DNA members, whose limits and default values they take over.

use crate::callbacks::cb;
use crate::define::dnatype_primitive_info;
use crate::dna_info::DnaInfo;
use crate::internal_types::{BlenderRna, Cont, PropId, PropertyKind};
use crate::types::*;
use std::borrow::Cow;

type Name = Option<&'static str>;

pub(crate) fn is_dnatype_float_compat(t: &str) -> bool {
    matches!(t, "float" | "double")
}

pub(crate) fn is_dnatype_int_compat(t: &str) -> bool {
    matches!(t, "int" | "short" | "char" | "uchar" | "ushort" | "int8_t")
}

pub(crate) fn is_dnatype_boolean_compat(t: &str) -> bool {
    is_dnatype_int_compat(t) || matches!(t, "int64_t" | "uint64_t")
}

/// `is_dnatype_boolean_bitshift_fullrange_compat`: types whose top bit can be part of a bit set.
fn is_dnatype_boolean_bitshift_fullrange_compat(t: &str) -> bool {
    matches!(t, "char" | "uchar" | "ushort" | "uint" | "uint8_t" | "uint16_t" | "uint32_t")
}

/// A `char`, `short` or `int` default; other types have none.
fn read_int(dnatype: &str, unsigned: bool, b: &[u8]) -> Option<i32> {
    match (dnatype, b) {
        ("char", [a, ..]) => Some(i32::from(*a)),
        ("short", [a, b, ..]) if unsigned => Some(i32::from(u16::from_le_bytes([*a, *b]))),
        ("short", [a, b, ..]) => Some(i32::from(i16::from_le_bytes([*a, *b]))),
        ("int", [a, b, c, d, ..]) => Some(i32::from_le_bytes([*a, *b, *c, *d])),
        _ => None,
    }
}

impl BlenderRna {
    /// Every new property is tied to the DNA member of its own name, when there is one.
    pub(crate) fn def_property_sdna_by_name(&mut self, prop: PropId) {
        let silent = std::mem::replace(&mut self.def.silent, true);
        match self.prop(prop).type_ {
            PROP_BOOLEAN => self.def_boolean_sdna(prop, None, None, 0, false, 1),
            PROP_INT => self.def_property_int_sdna(prop, None, None),
            PROP_FLOAT => self.def_property_float_sdna(prop, None, None),
            PROP_STRING => self.def_property_string_sdna(prop, None, None),
            PROP_ENUM => self.def_property_enum_sdna(prop, None, None),
            PROP_POINTER => self.def_property_pointer_sdna(prop, None, None),
            PROP_COLLECTION => self.def_property_collection_sdna(prop, None, None, None),
        }
        self.def.silent = silent;
    }

    /// `rna_def_property_sdna`: ties a property to a DNA member. False when there is none.
    fn def_property_sdna(&mut self, prop: PropId, structname: Name, propname: Name) -> bool {
        // Only properties of structs are looked up (parameters have no DNA).
        let Cont::Struct(srna) = self.prop(prop).cont else { return false };
        let s = self.srna(srna);
        let structname: Str = structname.map_or_else(|| s.dnaname.clone(), Cow::Borrowed);
        let propname: Str = propname.map_or_else(|| self.prop(prop).identifier.clone(), Cow::Borrowed);
        let (fromname, fromprop) = (s.dnafromname.clone(), s.dnafromprop.clone());
        let (silent, verify) = (self.def.silent, self.def.verify);
        let found = DnaInfo::get().map_or(Err(false), |d| d.find_member(&structname, &propname, None));
        let p = self.prop_mut(prop);
        match found {
            Err(false) if silent => return false,
            Err(false) if !verify => {
                p.def.dnaarraylength = i32::from(p.type_ == PROP_BOOLEAN);
                p.def.dnapointerlevel = i32::from(p.type_ == PROP_POINTER);
                p.def.dnastructname = structname;
                p.def.dnaname = propname;
                return true;
            }
            Err(false) => {
                self.error(format!("\"{structname}.{propname}\" not found. Struct must be in DNA."));
                return false;
            }
            // The last struct of the path isn't in DNA or has no such member: the rest stays.
            Err(true) => {}
            Ok(m) => {
                p.def.dnatype = Cow::Borrowed(DnaInfo::get().map_or("", |d| d.type_name(m.member)));
                p.def.dnaarraylength = m.array_length;
                p.def.dnapointerlevel = m.pointer_level;
                p.def.dnadefault = Some(m.default);
            }
        }
        if p.def.dnaarraylength > 1 {
            p.set_array(p.def.dnaarraylength as u32);
        } else {
            p.clear_array();
        }
        p.def.dnastructname = structname;
        if !fromname.is_empty() {
            p.def.dnastructfromname = fromname;
        }
        if !fromprop.is_empty() {
            p.def.dnastructfromprop = fromprop;
        }
        p.def.dnaname = propname;
        true
    }

    /// The default bytes of the property's DNA member.
    fn default_bytes(&self, prop: PropId, len: usize) -> Option<Vec<u8>> {
        Some(DnaInfo::get()?.default_at(self.prop(prop).def.dnadefault?, len))
    }

    fn check_dnatype(&mut self, prop: PropId, ok: fn(&str) -> bool) -> bool {
        let p = self.prop(prop);
        let t = &p.def.dnatype;
        if self.def.silent || t.is_empty() || ok(t) {
            return true;
        }
        let message = format!("is a '{t}' but wrapped as type '{:?}'.", p.type_);
        self.prop_error(prop, &message);
        false
    }

    pub fn def_property_boolean_sdna(&mut self, prop: PropId, structname: Name, propname: Name, booleanbit: i64) {
        self.def_boolean_sdna(prop, structname, propname, booleanbit, false, 1);
    }

    /// `RNA_def_property_boolean_negative_sdna`: true when the bit (or the number) is not set.
    pub fn def_property_boolean_negative_sdna(
        &mut self,
        prop: PropId,
        structname: Name,
        propname: Name,
        booleanbit: i64,
    ) {
        self.def_boolean_sdna(prop, structname, propname, booleanbit, true, 1);
    }

    /// `RNA_def_property_boolean_bitset_array_sdna`: an array of bits from `booleanbit` up.
    pub fn def_property_boolean_bitset_array_sdna(
        &mut self,
        prop: PropId,
        structname: Name,
        propname: Name,
        booleanbit: i64,
        length: i32,
    ) {
        self.def_boolean_sdna(prop, structname, propname, booleanbit, false, length);
    }

    fn def_boolean_sdna(
        &mut self,
        prop: PropId,
        structname: Name,
        propname: Name,
        booleanbit: i64,
        negative: bool,
        length: i32,
    ) {
        if self.prop(prop).type_ != PROP_BOOLEAN {
            return self.prop_error(prop, "type is not boolean.");
        }
        let bit_index = booleanbit.trailing_zeros() as i32;
        if length > 1 && (booleanbit <= 0 || booleanbit.count_ones() != 1) {
            return self.prop_error(prop, "invalid 'booleanbit' for a 'bitset array' boolean property.");
        }
        if !self.def_property_sdna(prop, structname, propname) || !self.check_dnatype(prop, is_dnatype_boolean_compat) {
            return;
        }
        if length > 1 {
            let d = &self.prop(prop).def;
            let bits = dnatype_primitive_info(&d.dnatype).0 as i32 * d.dnaarraylength.max(1) * 8
                - i32::from(!is_dnatype_boolean_bitshift_fullrange_compat(&d.dnatype));
            if self.def.verify && bit_index + length > bits {
                return self.prop_error(prop, "'bitset array' is longer than its DNA member.");
            }
            self.def_property_array(prop, length);
        }
        let bytes = self.default_bytes(prop, 4);
        let p = self.prop_mut(prop);
        p.def.booleanbit = booleanbit;
        p.def.booleannegative = negative;
        if p.totarraylength == 0
            && let Some(v) = bytes.and_then(|b| read_int(&p.def.dnatype, false, &b))
            && let PropertyKind::Bool(b) = &mut p.kind
        {
            b.defaultvalue = (i64::from(v) & booleanbit != 0) != negative;
        }
    }

    /// `RNA_def_property_int_sdna`.
    pub fn def_property_int_sdna(&mut self, prop: PropId, structname: Name, propname: Name) {
        if self.prop(prop).type_ != PROP_INT {
            return self.prop_error(prop, "type is not int.");
        }
        if !self.def_property_sdna(prop, structname, propname) || !self.check_dnatype(prop, is_dnatype_int_compat) {
            return;
        }
        let d = &self.prop(prop).def;
        let (size, limits) = dnatype_primitive_info(&d.dnatype);
        if !d.dnatype.is_empty() && limits.is_none() {
            let message = format!("type \"{}\" range not known.", d.dnatype);
            self.prop_error(prop, &message);
        }
        let n = self.prop(prop).totarraylength as usize;
        let bytes = self.default_bytes(prop, n.max(1) * size);
        let p = self.prop_mut(prop);
        let unsigned = p.subtype == PROP_UNSIGNED;
        let dna_n = p.def.dnaarraylength.max(1) as usize;
        let PropertyKind::Int(i) = &mut p.kind else { return };
        if let Some((min, max)) = limits {
            (i.hardmin, i.softmin, i.hardmax, i.softmax) = (min, min, max, max);
            if p.def.dnatype == "int" {
                (i.softmin, i.softmax) = (-10000, 10000);
            }
        }
        if matches!(p.subtype, PROP_UNSIGNED | PROP_PERCENTAGE | PROP_FACTOR) {
            (i.hardmin, i.softmin) = (0, 0);
        }
        let Some(bytes) = bytes else { return };
        let value = |k: usize| read_int(&p.def.dnatype, unsigned, bytes.get(k * size..).unwrap_or(&[]));
        let Some(first) = value(0) else { return };
        if n > 0 {
            i.defaultarray = (0..n).map(|k| value(k).filter(|_| k < dna_n).unwrap_or(0)).collect();
        } else {
            i.defaultvalue = first;
        }
    }

    /// `RNA_def_property_float_sdna`.
    pub fn def_property_float_sdna(&mut self, prop: PropId, structname: Name, propname: Name) {
        if self.prop(prop).type_ != PROP_FLOAT {
            return self.prop_error(prop, "type is not float.");
        }
        if !self.def_property_sdna(prop, structname, propname) {
            return;
        }
        // Colours are special cased: 8 bit ones are read as floats from 0 to 1.
        if self.prop(prop).subtype != PROP_COLOR_GAMMA && !self.check_dnatype(prop, is_dnatype_float_compat) {
            return;
        }
        let n = self.prop(prop).totarraylength as usize;
        let bytes = self.default_bytes(prop, n.max(1) * 4);
        let p = self.prop_mut(prop);
        let dna_n = p.def.dnaarraylength.max(1) as usize;
        let PropertyKind::Float(f) = &mut p.kind else { return };
        if p.def.dnatype == "char" {
            (f.hardmin, f.softmin, f.hardmax, f.softmax) = (0.0, 0.0, 1.0, 1.0);
        }
        let Some(bytes) = bytes else { return };
        let value = |k: usize| {
            let b = bytes.get(k * 4..k * 4 + 4).and_then(|b| b.try_into().ok());
            f32::from_le_bytes(b.unwrap_or([0; 4]))
        };
        match &*p.def.dnatype {
            "float" if n > 0 => {
                f.defaultarray = (0..n).map(|k| if k < dna_n { value(k) } else { 0.0 }).collect();
            }
            "float" => f.defaultvalue = value(0),
            "char" if n == 0 => {
                f.defaultvalue = f32::from(bytes.first().copied().unwrap_or(0)) * (1.0 / 255.0);
            }
            _ => {}
        }
    }

    /// `RNA_def_property_enum_sdna`.
    pub fn def_property_enum_sdna(&mut self, prop: PropId, structname: Name, propname: Name) {
        if self.prop(prop).type_ != PROP_ENUM {
            return self.prop_error(prop, "type is not enum.");
        }
        if !self.def_property_sdna(prop, structname, propname) {
            return;
        }
        self.no_array(prop, "array not supported for enum type.");
        let bytes = self.default_bytes(prop, 4);
        let p = self.prop_mut(prop);
        if let Some(v) = bytes.and_then(|b| read_int(&p.def.dnatype, false, &b))
            && let PropertyKind::Enum(e) = &mut p.kind
        {
            e.defaultvalue = v;
        }
    }

    fn no_array(&mut self, prop: PropId, message: &str) {
        if self.prop(prop).arraydimension != 0 {
            self.prop_mut(prop).clear_array();
            if !self.def.silent {
                self.prop_error(prop, message);
            }
        }
    }

    /// `RNA_def_property_enum_bitflag_sdna`: the enum's items are some of a member's bits; the
    /// others are kept when it is set.
    pub fn def_property_enum_bitflag_sdna(&mut self, prop: PropId, structname: Name, propname: Name) {
        self.def_property_enum_sdna(prop, structname, propname);
        self.prop_mut(prop).def.enumbitflags = true;
    }

    /// `RNA_def_property_string_sdna`.
    pub fn def_property_string_sdna(&mut self, prop: PropId, structname: Name, propname: Name) {
        if self.prop(prop).type_ != PROP_STRING {
            return self.prop_error(prop, "type is not string.");
        }
        if !self.def_property_sdna(prop, structname, propname) {
            return;
        }
        let bytes = self.default_bytes(prop, self.prop(prop).totarraylength as usize);
        let p = self.prop_mut(prop);
        let PropertyKind::String(s) = &mut p.kind else { return };
        if p.arraydimension != 0 {
            s.maxlength = p.totarraylength as i32;
        }
        if let Some(b) = bytes {
            let text = b.split(|&c| c == 0).next().unwrap_or(&[]);
            s.defaultvalue = Cow::Owned(String::from_utf8_lossy(text).into_owned());
        }
        p.clear_array();
    }

    /// `RNA_def_property_pointer_sdna`.
    pub fn def_property_pointer_sdna(&mut self, prop: PropId, structname: Name, propname: Name) {
        if self.prop(prop).type_ != PROP_POINTER {
            return self.prop_error(prop, "type is not pointer.");
        }
        if self.def_property_sdna(prop, structname, propname) {
            self.no_array(prop, "array not supported for pointer type.");
        }
    }

    /// `RNA_def_property_collection_sdna`: a `ListBase`, or an array whose length is in the
    /// member `lengthpropname` (empty for an array of fixed length).
    pub fn def_property_collection_sdna(
        &mut self,
        prop: PropId,
        structname: Name,
        propname: Name,
        lengthpropname: Name,
    ) {
        if self.prop(prop).type_ != PROP_COLLECTION {
            return self.prop_error(prop, "type is not collection.");
        }
        let found = self.def_property_sdna(prop, structname, propname);
        if found {
            if lengthpropname.is_none() {
                self.no_array(prop, "array of collections not supported.");
            }
            let is_list = self.prop(prop).def.dnatype == "ListBase";
            if let Some(c) = self.collection_mut(prop).filter(|_| is_list) {
                c.next = cb(Some("rna_iterator_listbase_next"));
                c.get = cb(Some("rna_iterator_listbase_get"));
                c.end = cb(Some("rna_iterator_listbase_end"));
            }
        }
        let Some(length) = lengthpropname.filter(|_| found) else { return };
        let structname = self.prop(prop).def.dnastructname.clone();
        let known = DnaInfo::get().is_some_and(|d| !matches!(d.find_member(&structname, length, None), Err(false)));
        if !length.is_empty() && !known {
            if !self.def.silent {
                self.error(format!("\"{structname}.{length}\" not found."));
            }
            return;
        }
        let p = self.prop_mut(prop);
        if length.is_empty() {
            p.def.dnalengthfixed = p.totarraylength as i32;
            p.arraydimension = 0;
        } else {
            p.def.dnalengthname = Cow::Borrowed(length);
        }
        p.totarraylength = 0;
        let deref = p.def.dnapointerlevel >= 2;
        if let PropertyKind::Collection(c) = &mut p.kind {
            c.next = cb(Some("rna_iterator_array_next"));
            c.end = cb(Some("rna_iterator_array_end"));
            c.get = cb(Some(if deref { "rna_iterator_array_dereference_get" } else { "rna_iterator_array_get" }));
        }
    }
}
