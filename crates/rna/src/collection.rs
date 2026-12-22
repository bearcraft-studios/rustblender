// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_access.cc (v5.3.1): creating and refining
// pointers, pointer properties, collections, reading many values at once, updates; and the
// collection functions makesrna.cc writes.

//! Pointers to data, and properties that are pointers or collections.

use crate::callbacks::{Registry, Res, RnaError};
use crate::context::{
    AncestorPointerRna, CollectionPropertyIterator, Data, IterState, PointerRna, PropRef, ReportType, Rna, UpdateEvent,
};
use crate::data::DataPtr;
use crate::idprop::{IDP_FLAG_STATIC_TYPE, IDP_GROUP, IDP_ID, IdProp, IdValue, idp_free_from_group, idp_set};
use crate::internal_types::{CollectionPropertyRna, PointerPropertyRna, PropId, PropertyKind, PropertyRna, StructId};
use crate::native::Number;
use crate::types::*;
use dna::{ID, Ptr};

/// `ID_code_to_RNA_type`: the struct of each kind of ID, by its two letters.
const ID_TYPES: &[(&[u8; 2], &str)] = &[
    (b"AC", "Action"),
    (b"AR", "Armature"),
    (b"BR", "Brush"),
    (b"CA", "Camera"),
    (b"CF", "CacheFile"),
    (b"CU", "Curve"),
    (b"GD", "Annotation"),
    (b"GP", "GreasePencil"),
    (b"GR", "Collection"),
    (b"CV", "Curves"),
    (b"IM", "Image"),
    (b"KE", "Key"),
    (b"LA", "Light"),
    (b"LI", "Library"),
    (b"LS", "FreestyleLineStyle"),
    (b"LT", "Lattice"),
    (b"MA", "Material"),
    (b"MB", "MetaBall"),
    (b"MC", "MovieClip"),
    (b"ME", "Mesh"),
    (b"MS", "Mask"),
    (b"NT", "NodeTree"),
    (b"OB", "Object"),
    (b"PA", "ParticleSettings"),
    (b"PL", "Palette"),
    (b"PC", "PaintCurve"),
    (b"PT", "PointCloud"),
    (b"LP", "LightProbe"),
    (b"SC", "Scene"),
    (b"SR", "Screen"),
    (b"SO", "Sound"),
    (b"SK", "Speaker"),
    (b"TE", "Texture"),
    (b"TX", "Text"),
    (b"VF", "VectorFont"),
    (b"VO", "Volume"),
    (b"WM", "WindowManager"),
    (b"WO", "World"),
    (b"WS", "WorkSpace"),
];

/// The name of the struct for an ID, from the two letters its name begins with.
#[must_use]
pub fn rna_id_type_name(id_name: &[u8]) -> Option<&'static str> {
    let code = id_name.get(..2)?;
    ID_TYPES.iter().find(|(c, _)| c.as_slice() == code).map(|(_, n)| *n)
}

const ID_FLAG_FAKEUSER: i16 = 1 << 9;
const ID_FLAG_INDIRECT_WEAK_LINK: i16 = 1 << 11;
const ID_FLAG_EMBEDDED_DATA: i16 = 1 << 10;
const ID_TAG_EXTERN: i32 = 1 << 0;
const ID_TAG_INDIRECT: i32 = 1 << 1;
const ID_TAG_EXTRAUSER: i32 = 1 << 4;
const ID_TAG_EXTRAUSER_SET: i32 = 1 << 5;
const ID_TAG_NO_MAIN: i32 = 1 << 21;

impl Rna<'_> {
    /// `rna_pointer_refine`: the most specific type for the data, as its struct's callbacks see it.
    fn refine(&self, mut ptr: PointerRna) -> Res<PointerRna> {
        while let Some(t) = ptr.type_ {
            let Some(refine) = self.brna.srna(t).refine.get()? else { break };
            let to = refine(self, &ptr)?;
            if to == t {
                break;
            }
            ptr.type_ = Some(to);
        }
        Ok(ptr)
    }

    /// `RNA_pointer_create_discrete`.
    pub fn pointer_create(&self, owner_id: Option<DataPtr>, type_: StructId, data: Data) -> Res<PointerRna> {
        let ptr = PointerRna::new(owner_id, type_, data);
        if ptr.is_null() { Ok(ptr) } else { self.refine(ptr) }
    }

    /// `RNA_pointer_create_with_parent`: data reached through `parent`, whose owner it has
    /// unless it is an ID itself. Null without data.
    pub fn pointer_create_with_parent(&self, parent: &PointerRna, type_: StructId, data: Data) -> Res<PointerRna> {
        if data == Data::Null {
            return Ok(PointerRna::default());
        }
        if let (true, Data::Dna(at)) = (self.brna.struct_is_id(type_), &data) {
            return self.refine(PointerRna::new(Some(*at), type_, data));
        }
        let mut ancestors = Vec::with_capacity(parent.ancestors.len() + 1);
        ancestors.extend_from_slice(&parent.ancestors);
        if let Some(t) = parent.type_ {
            ancestors.push(AncestorPointerRna { type_: t, data: parent.data.clone() });
        }
        self.refine(PointerRna { owner_id: parent.owner_id, type_: Some(type_), data, ancestors })
    }

    /// `RNA_id_pointer_create`.
    pub fn id_pointer_create(&self, id: DataPtr) -> Res<PointerRna> {
        let name = self.main()?.dna::<ID>(id)?.name;
        let type_ = rna_id_type_name(&name).and_then(|n| self.brna.struct_find(n));
        self.refine(PointerRna::new(Some(id), type_.ok_or(RnaError::WrongType)?, Data::Dna(id)))
    }

    /// `RNA_main_pointer_create`: `bpy.data`.
    pub fn main_pointer_create(&self) -> Res<PointerRna> {
        let t = self.brna.struct_find("BlendData").ok_or(RnaError::WrongType)?;
        Ok(PointerRna::new(None, t, Data::Main))
    }

    fn pointer_kind(p: &PropertyRna) -> Res<&PointerPropertyRna> {
        if let PropertyKind::Pointer(k) = &p.kind { Ok(k) } else { Err(RnaError::WrongType) }
    }

    /// `RNA_property_pointer_type`: what the pointer may point at, or a collection's items.
    pub fn property_pointer_type(&self, ptr: &PointerRna, prop: PropId) -> Res<Option<StructId>> {
        match &self.brna.prop(prop).kind {
            PropertyKind::Pointer(k) => match k.type_fn.get()? {
                Some(f) => f(self, ptr),
                None => Ok(k.pointer_type),
            },
            PropertyKind::Collection(k) => Ok(k.item_type),
            _ => Err(RnaError::WrongType),
        }
    }

    /// `RNA_property_pointer_get_never_create`. A group Python defined that has no values yet is
    /// null, where `RNA_property_pointer_get` makes it ([`Rna::pointer_get_ensure`]).
    pub fn pointer_get(&self, ptr: &PointerRna, prop: impl Into<PropRef>) -> Res<PointerRna> {
        let r = self.rna_or_id(ptr, prop.into())?;
        let p = self.brna.prop(r.prop);
        let k = Self::pointer_kind(p)?;
        if let Some(at) = r.idprop {
            let Some(t) = self.property_pointer_type(ptr, r.prop)? else { return Ok(PointerRna::default()) };
            if self.brna.struct_is_id(t) {
                let i = IdProp::new(self.main()?, at)?;
                let id = if i.type_() == IDP_GROUP { None } else { i.pointee()? };
                return id.map_or(Ok(PointerRna::default()), |id| self.id_pointer_create(id));
            }
            return self.pointer_create_with_parent(ptr, t, Data::Dna(at));
        }
        if let Some(get) = k.get.get()? {
            return get(self, ptr);
        }
        if !self.is_native(p) {
            return Ok(PointerRna::default());
        }
        let data = self.native_pointer(r.prop, ptr)?.map_or(Data::Null, Data::Dna);
        self.pointer_create_with_parent(ptr, k.pointer_type.ok_or(RnaError::WrongType)?, data)
    }

    /// `RNA_property_pointer_get`.
    pub fn pointer_get_ensure(&mut self, ptr: &PointerRna, prop: PropId) -> Res<PointerRna> {
        let found = self.pointer_get(ptr, prop)?;
        let p = self.brna.prop(prop);
        if found.is_null() && p.flag & PROP_IDPROPERTY != 0 && self.rna_or_id(ptr, prop.into())?.idprop.is_none() {
            self.system_idprop_add(ptr, &p.identifier, &IdValue::Group)?;
            return self.pointer_get(ptr, prop);
        }
        Ok(found)
    }

    /// `BKE_id_can_use_id`: local data can't be used by linked data, nor data outside of the file.
    fn id_can_use_id(&self, from: DataPtr, to: DataPtr) -> Res<bool> {
        let main = self.main()?;
        let (from, to) = (main.dna::<ID>(from)?, main.dna::<ID>(to)?);
        Ok((from.lib.is_null() || !to.lib.is_null())
            && (from.tag & ID_TAG_NO_MAIN != 0 || to.tag & ID_TAG_NO_MAIN == 0))
    }

    /// `id_lib_extern`: a linked ID used directly by this file.
    pub fn id_lib_extern(&mut self, id: DataPtr) -> Res<()> {
        let i: &mut ID = self.main_mut()?.dna_mut(id)?;
        if !i.lib.is_null() && i.tag & ID_TAG_INDIRECT != 0 {
            i.tag = (i.tag & !ID_TAG_INDIRECT) | ID_TAG_EXTERN;
            i.flag &= !ID_FLAG_INDIRECT_WEAK_LINK;
        }
        Ok(())
    }

    /// `id_us_plus`.
    pub fn id_us_plus(&mut self, id: DataPtr) -> Res<()> {
        let i: &mut ID = self.main_mut()?.dna_mut(id)?;
        if i.tag & ID_TAG_EXTRAUSER != 0 && i.tag & ID_TAG_EXTRAUSER_SET != 0 {
            i.tag &= !ID_TAG_EXTRAUSER_SET;
        } else {
            i.us += 1;
        }
        self.id_lib_extern(id)
    }

    /// `id_us_min`.
    pub fn id_us_min(&mut self, id: DataPtr) -> Res<()> {
        let i: &mut ID = self.main_mut()?.dna_mut(id)?;
        let limit = i32::from(i.flag & ID_FLAG_FAKEUSER != 0);
        i.us = (i.us - 1).max(limit);
        if i.us == limit && i.tag & ID_TAG_EXTRAUSER != 0 && i.tag & ID_TAG_EXTRAUSER_SET == 0 {
            // `id_us_ensure_real`.
            i.us += 1;
            i.tag |= ID_TAG_EXTRAUSER_SET;
        }
        Ok(())
    }

    /// `RNA_property_pointer_set`.
    pub fn pointer_set(&mut self, ptr: &PointerRna, prop: impl Into<PropRef>, value: &PointerRna) -> Res<()> {
        let r = self.rna_or_id(ptr, prop.into())?;
        let p = self.brna.prop(r.prop);
        let k = Self::pointer_kind(p)?;
        if p.flag & PROP_IDPROPERTY == 0 && r.idprop.is_none() {
            if let (Some(v), Some(t)) = (value.type_, k.pointer_type)
                && !self.brna.struct_is_a(v, t)
            {
                let name = |s| self.brna.srna(s).identifier.clone();
                let text = format!("RNA_property_pointer_set: expected {} type, not {}", name(t), name(v));
                self.report(ReportType::Error, text);
                return Err(RnaError::WrongType);
            }
            let refused = (p.flag & PROP_NEVER_NULL != 0 && value.is_null())
                || (p.flag & PROP_ID_SELF_CHECK != 0 && ptr.owner_id == value.owner_id);
            if refused {
                return Ok(());
            }
            if let Some(set) = k.set.get()? {
                return set(self, ptr, value);
            }
            if p.flag & PROP_EDITABLE == 0 {
                return Err(RnaError::ReadOnly);
            }
            return self.native_pointer_set(r.prop, ptr, value);
        }
        // Stored as an ID property: only IDs can be assigned.
        let id = if value.is_null() { None } else { Some(value.dna()?) };
        if let Some(id) = id {
            let embedded = self.main()?.dna::<ID>(id)?.flag & ID_FLAG_EMBEDDED_DATA != 0;
            if !value.type_.is_some_and(|t| self.brna.struct_is_id(t)) || embedded {
                self.report(ReportType::Error, "RNA_property_pointer_set: cannot assign this to an IDProperty");
                return Err(RnaError::WrongType);
            }
        }
        let new = IdValue::Id(id.map_or(Ptr::NULL, |i| i.addr));
        if let Some(at) = r.idprop {
            let i = IdProp::new(self.main()?, at)?;
            let old = if i.type_() == IDP_ID { i.pointee()? } else { None };
            if i.type_() == IDP_GROUP {
                return Err(RnaError::WrongType);
            }
            idp_set(self.main_mut()?, at, &new)?;
            if let Some(old) = old {
                self.id_us_min(old)?;
            }
        } else {
            if p.flag & PROP_EDITABLE == 0 {
                return Err(RnaError::ReadOnly);
            }
            self.system_idprop_add(ptr, &p.identifier, &new)?;
        }
        id.map_or(Ok(()), |id| self.id_us_plus(id))
    }

    /// The setter `makesrna` writes for a pointer member.
    fn native_pointer_set(&mut self, prop: PropId, ptr: &PointerRna, value: &PointerRna) -> Res<()> {
        let p = self.brna.prop(prop);
        let is_id = Self::pointer_kind(p)?.pointer_type.is_some_and(|t| self.brna.struct_is_id(t));
        let new = if value.is_null() { None } else { Some(value.dna()?) };
        if p.flag & PROP_ID_SELF_CHECK != 0 && new.is_some() && new == ptr.owner_id {
            return Ok(());
        }
        if let (true, Some(_), Some(from), Some(to)) = (is_id, new, ptr.owner_id, value.owner_id)
            && !self.id_can_use_id(from, to)?
        {
            return Ok(());
        }
        let at = self.native_pointer_at(prop, ptr)?;
        if p.flag & PROP_ID_REFCOUNT != 0 {
            if let Some(old) = self.main()?.follow(at)? {
                self.id_us_min(old)?;
            }
            if let Some(new) = new {
                self.id_us_plus(new)?;
            }
        } else if let (true, Some(new)) = (is_id, new) {
            self.id_lib_extern(new)?;
        }
        self.main_mut()?.write(at, new.map_or(Ptr::NULL, |n| n.addr))
    }

    /// `RNA_property_pointer_remove`: frees the values of a group Python defined.
    pub fn pointer_remove(&mut self, ptr: &PointerRna, prop: PropId) -> Res<()> {
        let (Some(at), Some(group)) = (self.rna_or_id(ptr, prop.into())?.idprop, self.struct_idprops(ptr, true)?)
        else {
            return Ok(());
        };
        idp_free_from_group(self.main_mut()?, group, at)
    }

    fn collection_kind(p: &PropertyRna) -> Res<&CollectionPropertyRna> {
        if let PropertyKind::Collection(k) = &p.kind { Ok(k) } else { Err(RnaError::WrongType) }
    }

    /// `RNA_property_collection_begin`.
    pub fn collection_begin(&self, ptr: &PointerRna, prop: impl Into<PropRef>) -> Res<CollectionPropertyIterator> {
        let prop = prop.into();
        let r = self.rna_or_id(ptr, prop)?;
        let p = self.brna.prop(r.prop);
        let k = Self::collection_kind(p)?;
        let mut iter = self.iterator(ptr, r.prop);
        if r.idprop.is_some() || p.flag & PROP_IDPROPERTY != 0 {
            iter.idprop = true;
            if let Some(at) = r.idprop {
                let i = IdProp::new(self.main()?, at)?;
                let (data, len) = (i.pointee()?, i.len() as i32);
                self.iterator_array_begin(&mut iter, data, len, size_of::<dna::IDProperty>() as u32, None)?;
            }
        } else if let Some(begin) = k.begin.get()? {
            begin(self, &mut iter, ptr)?;
        } else {
            self.native_begin(r.prop, &mut iter, ptr)?;
        }
        self.collection_item(&mut iter)?;
        Ok(iter)
    }

    /// Makes the pointer to the item the iterator is at.
    fn collection_item(&self, iter: &mut CollectionPropertyIterator) -> Res<()> {
        if !iter.valid {
            iter.ptr = PointerRna::default();
            return Ok(());
        }
        let PropRef::Rna(prop) = iter.prop else { return Err(RnaError::WrongType) };
        let k = Self::collection_kind(self.brna.prop(prop))?;
        iter.ptr = match k.get.get()? {
            Some(get) if !iter.idprop => get(self, iter)?,
            _ => iterator_item(self, iter, false)?,
        };
        Ok(())
    }

    /// `RNA_property_collection_next`.
    pub fn collection_next(&self, iter: &mut CollectionPropertyIterator) -> Res<()> {
        let PropRef::Rna(prop) = iter.prop else { return Err(RnaError::WrongType) };
        let k = Self::collection_kind(self.brna.prop(prop))?;
        if let IterState::Items { items, index } = &mut iter.internal {
            *index += 1;
            iter.valid = *index < items.len();
        } else {
            match k.next.get()? {
                Some(next) if !iter.idprop => next(self, iter)?,
                _ => self.iterator_array_next(iter)?,
            }
        }
        self.collection_item(iter)
    }

    /// Every item, in order. Items can be null (an empty slot).
    pub fn collection_items(&self, ptr: &PointerRna, prop: impl Into<PropRef>) -> Res<Vec<PointerRna>> {
        let mut iter = self.collection_begin(ptr, prop)?;
        let mut out = Vec::new();
        while iter.valid {
            out.push(std::mem::take(&mut iter.ptr));
            self.collection_next(&mut iter)?;
        }
        Ok(out)
    }

    /// `RNA_property_collection_length`.
    pub fn collection_length(&self, ptr: &PointerRna, prop: impl Into<PropRef>) -> Res<usize> {
        let prop = prop.into();
        let r = self.rna_or_id(ptr, prop)?;
        let p = self.brna.prop(r.prop);
        let k = Self::collection_kind(p)?;
        if let Some(at) = r.idprop {
            return Ok(IdProp::new(self.main()?, at)?.len());
        }
        if let Some(f) = k.length.get()? {
            return Ok(f(self, ptr)?.max(0) as usize);
        }
        if self.is_native(p)
            && !k.begin.is_some()
            && let Some(n) = self.native_length(r.prop, ptr)?
        {
            return Ok(n.max(0) as usize);
        }
        let mut iter = self.collection_begin(ptr, prop)?;
        let mut n = 0;
        while iter.valid {
            n += 1;
            self.collection_next(&mut iter)?;
        }
        Ok(n)
    }

    /// `RNA_property_collection_lookup_int`.
    pub fn collection_lookup_int(
        &self,
        ptr: &PointerRna,
        prop: impl Into<PropRef>,
        key: i32,
    ) -> Res<Option<PointerRna>> {
        let prop = prop.into();
        let r = self.rna_or_id(ptr, prop)?;
        if let (Some(f), None) = (Self::collection_kind(self.brna.prop(r.prop))?.lookupint.get()?, r.idprop) {
            return f(self, ptr, key);
        }
        let mut iter = self.collection_begin(ptr, prop)?;
        if key < 0 || !iter.valid {
            return Ok(None);
        }
        if let IterState::Array { at, index, length, itemsize, skip: None } = &mut iter.internal {
            if key >= *length {
                return Ok(None);
            }
            *index = key;
            *at = at.offset(key as usize * *itemsize as usize);
            self.collection_item(&mut iter)?;
            return Ok(Some(iter.ptr));
        }
        for _ in 0..key {
            self.collection_next(&mut iter)?;
            if !iter.valid {
                return Ok(None);
            }
        }
        Ok(Some(iter.ptr))
    }

    /// `RNA_property_collection_lookup_string`: the item whose name property has this value.
    pub fn collection_lookup_string(
        &self,
        ptr: &PointerRna,
        prop: impl Into<PropRef>,
        key: &str,
    ) -> Res<Option<PointerRna>> {
        let prop = prop.into();
        let r = self.rna_or_id(ptr, prop)?;
        // One that isn't ported yet is only a quicker way to the same item.
        let lookup = match Self::collection_kind(self.brna.prop(r.prop))?.lookupstring.get() {
            Err(RnaError::NotPorted(_)) => None,
            lookup => lookup?,
        };
        if let (Some(f), None) = (lookup, r.idprop) {
            return f(self, ptr, key);
        }
        let mut iter = self.collection_begin(ptr, prop)?;
        while iter.valid {
            let name = iter.ptr.type_.and_then(|t| self.brna.srna(t).nameproperty);
            if let Some(n) = name.filter(|_| !iter.ptr.is_null())
                && self.string_get_bytes(&iter.ptr, n)? == key.as_bytes()
            {
                return Ok(Some(iter.ptr));
            }
            self.collection_next(&mut iter)?;
        }
        Ok(None)
    }

    /// `RNA_property_collection_type_get`: the collection seen as data of its own type, for its
    /// functions and properties (`bpy.data.objects.new`).
    #[must_use]
    pub fn collection_type_get(&self, ptr: &PointerRna, prop: PropId) -> Option<PointerRna> {
        let t = self.brna.prop(prop).srna?;
        Some(PointerRna { type_: Some(t), ..ptr.clone() })
    }

    /// `RNA_property_collection_raw_get` (`foreach_get`): one number property of every item, the
    /// items one after another. Members of a plain array are read without making the items.
    pub fn collection_raw_get_float(&self, ptr: &PointerRna, prop: PropId, name: &str) -> Res<Vec<f32>> {
        self.raw_get(ptr, prop, name, |r, p, i| match r.brna.prop(i).type_ {
            PROP_FLOAT => r.float_get_array(p, i),
            PROP_INT => Ok(r.int_get_array(p, i)?.into_iter().map(|v| v as f32).collect()),
            PROP_BOOLEAN => Ok(r.boolean_get_array(p, i)?.into_iter().map(|v| f32::from(u8::from(v))).collect()),
            PROP_ENUM => Ok(vec![r.enum_get(p, i)? as f32]),
            _ => Err(RnaError::WrongType),
        })
    }

    pub fn collection_raw_get_int(&self, ptr: &PointerRna, prop: PropId, name: &str) -> Res<Vec<i32>> {
        self.raw_get(ptr, prop, name, |r, p, i| match r.brna.prop(i).type_ {
            PROP_FLOAT => Ok(r.float_get_array(p, i)?.into_iter().map(|v| v as i32).collect()),
            PROP_INT => r.int_get_array(p, i),
            PROP_BOOLEAN => Ok(r.boolean_get_array(p, i)?.into_iter().map(i32::from).collect()),
            PROP_ENUM => Ok(vec![r.enum_get(p, i)?]),
            _ => Err(RnaError::WrongType),
        })
    }

    fn raw_get<T: Number>(
        &self,
        ptr: &PointerRna,
        prop: PropId,
        name: &str,
        one: impl Fn(&Self, &PointerRna, PropId) -> Res<Vec<T>>,
    ) -> Res<Vec<T>> {
        let p = self.brna.prop(prop);
        let item = Self::collection_kind(p)?.item_type.ok_or(RnaError::WrongType)?;
        let member = self.brna.struct_find_property(item, name);
        let mut iter = self.collection_begin(ptr, prop)?;
        if let (Some(m), IterState::Array { at, length, itemsize, skip: None, .. }) = (member, &iter.internal)
            && p.flag_internal & PROP_INTERN_RAW_ARRAY != 0
        {
            let q = self.brna.prop(m);
            let raw = q.flag_internal & PROP_INTERN_RAW_ACCESS != 0 && self.is_native(q);
            if let (true, Some(a)) = (raw, q.dna.as_ref().filter(|a| a.derefs.is_empty())) {
                let n = q.totarraylength.max(1) as usize;
                let (size, stride) = (a.elem_size as usize, *itemsize as usize);
                let bytes = self.main()?.slice(*at, *length as usize * stride)?;
                let mut out = Vec::with_capacity(*length as usize * n);
                for b in bytes.chunks_exact(stride.max(1)) {
                    let b = b.get(a.offset as usize..a.offset as usize + n * size).ok_or(RnaError::NoData)?;
                    for e in b.chunks_exact(size.max(1)) {
                        out.push(T::from_raw(crate::native::raw_read(a.prim, e).ok_or(RnaError::WrongType)?));
                    }
                }
                return Ok(out);
            }
        }
        let mut out = Vec::new();
        while iter.valid {
            if !iter.ptr.is_null() {
                let t = iter.ptr.type_.ok_or(RnaError::WrongType)?;
                let m = self.brna.struct_find_property(t, name).ok_or(RnaError::WrongType)?;
                out.extend(one(self, &iter.ptr, m)?);
            }
            self.collection_next(&mut iter)?;
        }
        Ok(out)
    }

    /// `RNA_property_collection_clear`, for collections Python defined.
    pub fn collection_clear(&mut self, ptr: &PointerRna, prop: PropId) -> Res<()> {
        match self.rna_or_id(ptr, prop.into())?.idprop {
            Some(at) => idp_set(self.main_mut()?, at, &IdValue::GroupArray),
            None => Ok(()),
        }
    }

    /// `RNA_property_collection_add`, for collections Python defined: a new item at the end.
    pub fn collection_add(&mut self, ptr: &PointerRna, prop: PropId) -> Res<PointerRna> {
        let p = self.brna.prop(prop);
        if p.flag & PROP_IDPROPERTY == 0 {
            return Err(RnaError::ReadOnly);
        }
        let at = match self.rna_or_id(ptr, prop.into())?.idprop {
            Some(at) => at,
            None => {
                self.system_idprop_add(ptr, &p.identifier, &IdValue::GroupArray)?;
                self.rna_or_id(ptr, prop.into())?.idprop.ok_or(RnaError::NoData)?
            }
        };
        let mut items = IdProp::new(self.main()?, at)?.array::<dna::IDProperty>()?;
        let mut item: dna::IDProperty = bytemuck::Zeroable::zeroed();
        (item.r#type, item.flag) = (IDP_GROUP, IDP_FLAG_STATIC_TYPE);
        items.push(item);
        self.idp_array_write(at, &items)?;
        let last = self.collection_lookup_int(ptr, prop, items.len() as i32 - 1)?;
        last.ok_or(RnaError::NoData)
    }

    /// Puts the items of an array of groups in a new block.
    fn idp_array_write(&mut self, at: DataPtr, items: &[dna::IDProperty]) -> Res<()> {
        use dna::DnaStruct;
        let old = IdProp::new(self.main()?, at)?.pointee()?;
        let main = self.main_mut()?;
        if let Some(old) = old {
            main.free(old);
        }
        let new = if items.is_empty() {
            Ptr::NULL
        } else {
            main.alloc(at, dna::IDProperty::SDNA_INDEX, bytemuck::cast_slice(items)).addr
        };
        let p: &mut dna::IDProperty = main.dna_mut(at)?;
        (p.data.pointer, p.len, p.totallen) = (new, items.len() as i32, items.len() as i32);
        Ok(())
    }

    /// `RNA_property_collection_remove`, for collections Python defined.
    pub fn collection_remove(&mut self, ptr: &PointerRna, prop: PropId, key: usize) -> Res<bool> {
        let Some(at) = self.rna_or_id(ptr, prop.into())?.idprop else { return Ok(false) };
        let i = IdProp::new(self.main()?, at)?;
        let mut items = i.array::<dna::IDProperty>()?;
        let Some(first) = i.pointee()?.filter(|_| key < items.len()) else { return Ok(false) };
        let item = first.offset(key * size_of::<dna::IDProperty>());
        for c in IdProp::new(self.main()?, item)?.children()? {
            crate::idprop::idp_free(self.main_mut()?, c)?;
        }
        items.remove(key);
        self.idp_array_write(at, &items)?;
        Ok(true)
    }

    /// `RNA_property_collection_move`, for collections Python defined.
    pub fn collection_move(&mut self, ptr: &PointerRna, prop: PropId, key: usize, pos: usize) -> Res<bool> {
        let Some(at) = self.rna_or_id(ptr, prop.into())?.idprop else { return Ok(false) };
        let mut items = IdProp::new(self.main()?, at)?.array::<dna::IDProperty>()?;
        if key >= items.len() || pos >= items.len() {
            return Ok(false);
        }
        let item = items.remove(key);
        items.insert(pos, item);
        self.idp_array_write(at, &items)?;
        Ok(true)
    }

    /// Whether a change of the property asks for an update (`RNA_property_update_check`). A script's
    /// assignment only updates then; a button always does.
    pub fn property_update_check(&self, ptr: &PointerRna, prop: impl Into<PropRef>) -> Res<bool> {
        let r = self.rna_or_id(ptr, prop.into())?;
        let p = self.brna.prop(r.prop);
        Ok(r.is_idprop || p.noteflag != 0 || p.ex.is_some() || !matches!(p.funcs.update.get(), Ok(None)))
    }

    /// `RNA_property_update`: calls the property's update callback and asks for what its change
    /// needs ([`Rna::events`]).
    pub fn property_update(&mut self, ptr: &PointerRna, prop: impl Into<PropRef>) -> Res<()> {
        let prop = prop.into();
        let r = self.rna_or_id(ptr, prop)?;
        let p = self.brna.prop(r.prop);
        let use_deg_update = p.flag & PROP_NO_DEG_UPDATE == 0;
        let id_code = match ptr.owner_id {
            Some(id) => self.main()?.dna::<ID>(id)?.name.get(..2).and_then(|c| <[u8; 2]>::try_from(c).ok()),
            None => None,
        };
        // An update that isn't ported or fails is told in the end: what follows a change is still done.
        let mut updated = Ok(());
        if !r.is_idprop {
            updated = match p.funcs.update.get() {
                Ok(Some(update)) => update(self, ptr, prop),
                Ok(None) => Ok(()),
                Err(e) => Err(e),
            };
            if let Some(e) = p.ex.clone() {
                e.update(self, ptr, r.prop);
            }
            if p.noteflag != 0 {
                self.add_notifier(p.noteflag, ptr.owner_id);
            }
            let data = match ptr.data {
                Data::Dna(at) => Some(at),
                _ => None,
            };
            self.events.push(UpdateEvent::MsgPublishRna {
                owner: ptr.owner_id,
                data,
                type_: ptr.type_,
                prop: Some(r.prop),
            });
            if let (Some(id), Some(code), true) = (ptr.owner_id, id_code, use_deg_update)
                && !ID_TYPES_WITHOUT_COPY_ON_EVAL.contains(&&code)
            {
                let sync = p.flag & PROP_DEG_SYNC_ONLY != 0;
                self.id_tag_update(id, ID_RECALC_SYNC_TO_EVAL | if sync { 0 } else { ID_RECALC_PARAMETERS });
            }
        }
        let is_a = |name| matches!((ptr.type_, self.brna.struct_find(name)), (Some(t), Some(o)) if self.brna.struct_is_a(t, o));
        let is_stored = p.flag & PROP_IDPROPERTY != 0;
        if r.is_idprop || (is_stored && use_deg_update && !is_a("OperatorProperties")) {
            // Custom properties may be read by drivers.
            if let Some(id) = ptr.owner_id {
                self.id_tag_update(id, ID_RECALC_TRANSFORM | ID_RECALC_GEOMETRY | ID_RECALC_PARAMETERS);
            }
            if p.type_ == PROP_POINTER
                && self.property_pointer_type(ptr, r.prop)?.is_some_and(|t| self.brna.struct_is_id(t))
            {
                self.relations_tag_update();
            }
            self.add_notifier(NC_WINDOW, None);
            if ptr.owner_id.is_some() {
                self.add_notifier(NC_ID | NA_EDITED, None);
            }
            // Nodes with such properties show in the shading.
            if is_stored && id_code == Some(*b"NT") {
                self.add_notifier(NC_MATERIAL | ND_SHADING, None);
            }
        }
        updated
    }
}

const ID_RECALC_TRANSFORM: i32 = 1 << 0;
const ID_RECALC_GEOMETRY: i32 = 1 << 1;
const ID_RECALC_SYNC_TO_EVAL: i32 = 1 << 13;
const ID_RECALC_PARAMETERS: i32 = 1 << 21;
const NC_WINDOW: i32 = 2 << 24;
const NC_ID: i32 = 19 << 24;
const NC_MATERIAL: i32 = 7 << 24;
const ND_SHADING: i32 = 30 << 16;
const NA_EDITED: i32 = 1;
/// The kinds of ID that are not copied to be evaluated (not `ID_TYPE_USE_COPY_ON_EVAL`).
const ID_TYPES_WITHOUT_COPY_ON_EVAL: &[&[u8; 2]] = &[b"LI", b"SR", b"VF", b"BR", b"WM", b"PL", b"PC", b"WS", b"IM"];

/// The item an iterator is at, of the collection's item type and with the parent's owner.
fn iterator_item(rna: &Rna, iter: &CollectionPropertyIterator, deref: bool) -> Res<PointerRna> {
    if let IterState::Items { items, index } = &iter.internal {
        return Ok(items.get(*index).cloned().unwrap_or_default());
    }
    let PropRef::Rna(prop) = iter.prop else { return Err(RnaError::WrongType) };
    let type_ = Rna::collection_kind(rna.brna.prop(prop))?.item_type.ok_or(RnaError::WrongType)?;
    let data = rna.iterator_get(iter, deref)?.map_or(Data::Null, Data::Dna);
    rna.pointer_create_with_parent(&iter.parent, type_, data)
}

fn rna_iterator_listbase_get(rna: &Rna, iter: &CollectionPropertyIterator) -> Res<PointerRna> {
    iterator_item(rna, iter, false)
}

fn rna_iterator_array_get(rna: &Rna, iter: &CollectionPropertyIterator) -> Res<PointerRna> {
    iterator_item(rna, iter, false)
}

fn rna_iterator_array_dereference_get(rna: &Rna, iter: &CollectionPropertyIterator) -> Res<PointerRna> {
    iterator_item(rna, iter, true)
}

fn rna_iterator_listbase_next(rna: &Rna, iter: &mut CollectionPropertyIterator) -> Res<()> {
    if let IterState::Items { items, index } = &mut iter.internal {
        *index += 1;
        iter.valid = *index < items.len();
        return Ok(());
    }
    rna.iterator_listbase_next(iter)
}

fn rna_iterator_array_next(rna: &Rna, iter: &mut CollectionPropertyIterator) -> Res<()> {
    rna.iterator_array_next(iter)
}

fn rna_iterator_listbase_end(_rna: &Rna, _iter: &mut CollectionPropertyIterator) -> Res<()> {
    Ok(())
}

fn rna_iterator_array_end(_rna: &Rna, _iter: &mut CollectionPropertyIterator) -> Res<()> {
    Ok(())
}

/// The iterators definitions use by name.
pub fn register(registry: &mut Registry) {
    registry.add(crate::funcs!(
        CollectionNext: rna_iterator_listbase_next, rna_iterator_array_next;
        CollectionEnd: rna_iterator_listbase_end, rna_iterator_array_end;
        CollectionGet: rna_iterator_listbase_get, rna_iterator_array_get, rna_iterator_array_dereference_get;
    ));
}
