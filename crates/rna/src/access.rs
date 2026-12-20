// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_access.cc (v5.3.1): the property a pointer
// means, numbers, strings and enums. Pointers and collections are in collection.rs.

//! Reading and writing properties of any data (`RNA_property_*`), as methods of [`Rna`].
//!
//! Each works the same whether the value is a DNA member, behind a callback, or an ID property
//! (a custom property, or one Python defined).

use crate::callbacks::{
    BoolArrayGet, BoolArrayGetDefault, BoolArraySet, BoolGet, BoolGetDefault, BoolSet, Cb, FloatArrayGet,
    FloatArrayGetDefault, FloatArraySet, FloatGet, FloatGetDefault, FloatSet, IdPropsAt, IntArrayGet,
    IntArrayGetDefault, IntArraySet, IntGet, IntGetDefault, IntSet, Range, Res, RnaError,
};
use crate::context::{PointerRna, PropRef, Rna};
use crate::data::DataPtr;
use crate::idprop::*;
use crate::internal_types::{EnumPropertyRna, PropId, PropertyKind, PropertyRna, StringPropertyRna};
use crate::native::Number;
use crate::types::*;
use std::borrow::Cow;

/// What a property is for some data (`PropertyRNAOrID`).
#[derive(Clone, Debug)]
pub struct PropOrId {
    /// The definition: for an ID property, the one of its type.
    pub prop: PropId,
    /// The ID property with the value; none when the value isn't stored in one, or isn't set.
    pub idprop: Option<DataPtr>,
    /// A custom property, without a definition of its own.
    pub is_idprop: bool,
    /// Defined at run time, its value stored as an ID property.
    pub is_rna_storage_idprop: bool,
    pub is_set: bool,
    /// The number of elements; `None` when it isn't an array.
    pub array_len: Option<u32>,
}

/// The kinds of number property seen the same way.
pub(crate) struct NumberRna<'p, T: Number, G, S, AG, AS, D, AD> {
    get: &'p Cb<G>,
    set: &'p Cb<S>,
    getarray: &'p Cb<AG>,
    setarray: &'p Cb<AS>,
    get_default: &'p Cb<D>,
    get_default_array: &'p Cb<AD>,
    defaultvalue: T,
    defaultarray: &'p [T],
}

/// Writes the functions for one type of number; they are the same but for the types.
macro_rules! numbers {
    ($ty:ty, $kind:ident, $view:ident, [$($cb:ident),*], $id_value:ident, $id_array:ident,
     $get:ident, $set:ident, $get_array:ident, $set_array:ident, $get_index:ident, $set_index:ident,
     $get_default:ident, $get_default_array:ident,
     $ex_get:ident, $ex_set:ident, $ex_get_array:ident, $ex_set_array:ident) => {
        fn $view(p: &PropertyRna) -> Res<NumberRna<'_, $ty, $($cb),*>> {
            let PropertyKind::$kind(k) = &p.kind else { return Err(RnaError::WrongType) };
            Ok(NumberRna {
                get: &k.get,
                set: &k.set,
                getarray: &k.getarray,
                setarray: &k.setarray,
                get_default: &k.get_default,
                get_default_array: &k.get_default_array,
                defaultvalue: k.defaultvalue,
                defaultarray: &k.defaultarray,
            })
        }

        impl Rna<'_> {
            #[doc = concat!("`RNA_property_", stringify!($get), "`.")]
            pub fn $get(&self, ptr: &PointerRna, prop: impl Into<PropRef>) -> Res<$ty> {
                let r = self.rna_or_id(ptr, prop.into())?;
                let p = self.brna.prop(r.prop);
                let k = $view(p)?;
                if let Some(at) = r.idprop {
                    return self.idprop_number(at);
                }
                if let Some(get) = k.get.get()? {
                    return get(self, ptr);
                }
                if let Some(v) = p.ex.as_ref().and_then(|e| e.$ex_get(self, ptr, r.prop)) {
                    return Ok(v);
                }
                if self.is_native(p) {
                    return self.native_get(r.prop, ptr);
                }
                match k.get_default.get()? {
                    Some(d) => d(self, ptr, r.prop),
                    None => Ok(k.defaultvalue),
                }
            }

            #[doc = concat!("`RNA_property_", stringify!($set), "`.")]
            pub fn $set(&mut self, ptr: &PointerRna, prop: impl Into<PropRef>, value: $ty) -> Res<()> {
                let r = self.rna_or_id(ptr, prop.into())?;
                let p = self.brna.prop(r.prop);
                let k = $view(p)?;
                if let Some(at) = r.idprop {
                    return self.idprop_set_number(at, value.to_raw());
                }
                if let Some(set) = k.set.get()? {
                    return set(self, ptr, value);
                }
                if p.ex.clone().and_then(|e| e.$ex_set(self, ptr, r.prop, value)).is_some() {
                    return Ok(());
                }
                if p.flag & PROP_EDITABLE == 0 {
                    return Err(RnaError::ReadOnly);
                }
                if self.is_native(p) {
                    return self.native_set(r.prop, ptr, value);
                }
                self.system_idprop_add(ptr, &p.identifier, &IdValue::$id_value(value.into()))
            }

            #[doc = concat!("`RNA_property_", stringify!($get_array), "`.")]
            pub fn $get_array(&self, ptr: &PointerRna, prop: impl Into<PropRef>) -> Res<Vec<$ty>> {
                let r = self.rna_or_id(ptr, prop.into())?;
                let p = self.brna.prop(r.prop);
                let k = $view(p)?;
                let mut values = vec![<$ty>::default(); r.array_len.unwrap_or(1) as usize];
                if let Some(at) = r.idprop {
                    if r.array_len.is_none() {
                        return Ok(vec![self.idprop_number(at)?]);
                    }
                    return self.idprop_numbers(at);
                }
                if r.array_len.is_none() {
                    return Ok(vec![self.$get(ptr, r.prop)?]);
                }
                if let Some(get) = k.getarray.get()? {
                    get(self, ptr, &mut values)?;
                } else if p.ex.as_ref().and_then(|e| e.$ex_get_array(self, ptr, r.prop, &mut values)).is_some() {
                } else if self.is_native(p) {
                    self.native_get_array(r.prop, ptr, &mut values)?;
                } else {
                    values = self.$get_default_array(ptr, r.prop)?;
                }
                Ok(values)
            }

            #[doc = concat!("`RNA_property_", stringify!($set_array), "`: as many values as the array has.")]
            pub fn $set_array(&mut self, ptr: &PointerRna, prop: impl Into<PropRef>, values: &[$ty]) -> Res<()> {
                let r = self.rna_or_id(ptr, prop.into())?;
                let p = self.brna.prop(r.prop);
                let k = $view(p)?;
                let Some(len) = r.array_len else {
                    let first = values.first().copied().ok_or(RnaError::WrongType)?;
                    return self.$set(ptr, r.prop, first);
                };
                let values = values.get(..len as usize).ok_or(RnaError::WrongType)?;
                if let Some(at) = r.idprop {
                    return self.idprop_set_numbers(at, &values.iter().map(|v| v.to_raw()).collect::<Vec<_>>());
                }
                if let Some(set) = k.setarray.get()? {
                    return set(self, ptr, values);
                }
                if p.ex.clone().and_then(|e| e.$ex_set_array(self, ptr, r.prop, values)).is_some() {
                    return Ok(());
                }
                if p.flag & PROP_EDITABLE == 0 {
                    return Err(RnaError::ReadOnly);
                }
                if self.is_native(p) {
                    return self.native_set_array(r.prop, ptr, values);
                }
                let values = values.iter().map(|&v| v.into()).collect();
                self.system_idprop_add(ptr, &p.identifier, &IdValue::$id_array(values))
            }

            #[doc = concat!("`RNA_property_", stringify!($get_index), "`.")]
            pub fn $get_index(&self, ptr: &PointerRna, prop: impl Into<PropRef>, index: usize) -> Res<$ty> {
                self.$get_array(ptr, prop)?.get(index).copied().ok_or(RnaError::WrongType)
            }

            #[doc = concat!("`RNA_property_", stringify!($set_index), "`.")]
            pub fn $set_index(
                &mut self,
                ptr: &PointerRna,
                prop: impl Into<PropRef>,
                index: usize,
                value: $ty,
            ) -> Res<()> {
                let prop = prop.into();
                let mut values = self.$get_array(ptr, prop)?;
                *values.get_mut(index).ok_or(RnaError::WrongType)? = value;
                self.$set_array(ptr, prop, &values)
            }

            #[doc = concat!("`RNA_property_", stringify!($get_default), "`.")]
            pub fn $get_default(&self, ptr: &PointerRna, prop: PropId) -> Res<$ty> {
                let k = $view(self.brna.prop(prop))?;
                match k.get_default.get()? {
                    Some(d) => d(self, ptr, prop),
                    None => Ok(k.defaultvalue),
                }
            }

            #[doc = concat!("`RNA_property_", stringify!($get_default_array), "`.")]
            pub fn $get_default_array(&self, ptr: &PointerRna, prop: PropId) -> Res<Vec<$ty>> {
                let p = self.brna.prop(prop);
                let k = $view(p)?;
                let n = self.property_array_length(ptr, prop)?.unwrap_or(1) as usize;
                let mut values = vec![k.defaultvalue; n];
                if let (Some(d), false) = (k.get_default_array.get()?, ptr.is_null()) {
                    d(self, ptr, prop, &mut values)?;
                } else {
                    for (v, d) in values.iter_mut().zip(k.defaultarray) {
                        *v = *d;
                    }
                }
                Ok(values)
            }
        }
    };
}

numbers!(
    bool,
    Bool,
    bool_view,
    [BoolGet, BoolSet, BoolArrayGet, BoolArraySet, BoolGetDefault, BoolArrayGetDefault],
    Int,
    IntArray,
    boolean_get,
    boolean_set,
    boolean_get_array,
    boolean_set_array,
    boolean_get_index,
    boolean_set_index,
    boolean_get_default,
    boolean_get_default_array,
    bool_get,
    bool_set,
    bool_array_get,
    bool_array_set
);
numbers!(
    i32,
    Int,
    int_view,
    [IntGet, IntSet, IntArrayGet, IntArraySet, IntGetDefault, IntArrayGetDefault],
    Int,
    IntArray,
    int_get,
    int_set,
    int_get_array,
    int_set_array,
    int_get_index,
    int_set_index,
    int_get_default,
    int_get_default_array,
    int_get,
    int_set,
    int_array_get,
    int_array_set
);
numbers!(
    f32,
    Float,
    float_view,
    [FloatGet, FloatSet, FloatArrayGet, FloatArraySet, FloatGetDefault, FloatArrayGetDefault],
    Float,
    FloatArray,
    float_get,
    float_set,
    float_get_array,
    float_set_array,
    float_get_index,
    float_set_index,
    float_get_default,
    float_get_default_array,
    float_get,
    float_set,
    float_array_get,
    float_array_set
);

use crate::native::Raw;

impl Rna<'_> {
    /// Whether a property's value is in its struct (or behind callbacks), not in an ID property.
    pub(crate) fn is_native(&self, p: &PropertyRna) -> bool {
        p.flag & PROP_IDPROPERTY == 0 && p.ex.is_none()
    }

    /// `RNA_struct_idprops_p`, `RNA_struct_system_idprops_p`: where the root group is, of the
    /// user's own properties or (`system`) of the values of defined ones.
    fn idprops_at(&self, ptr: &PointerRna, system: bool) -> Res<Option<IdPropsAt>> {
        let Some(t) = ptr.type_ else { return Ok(None) };
        let s = self.brna.srna(t);
        let f = if system { s.system_idproperties } else { s.idproperties };
        match f.get()? {
            Some(f) if !ptr.is_null() => f(self, ptr).map(Some),
            _ => Ok(None),
        }
    }

    /// `RNA_struct_idprops`, `RNA_struct_system_idprops`, without making the group.
    pub fn struct_idprops(&self, ptr: &PointerRna, system: bool) -> Res<Option<DataPtr>> {
        match self.idprops_at(ptr, system)? {
            Some(IdPropsAt::Pointer(at)) => self.main()?.follow(at),
            Some(IdPropsAt::Group(at)) => Ok(Some(at)),
            None => Ok(None),
        }
    }

    /// The same, making the group when there is none yet.
    pub fn struct_idprops_ensure(&mut self, ptr: &PointerRna, system: bool) -> Res<DataPtr> {
        let at = match self.idprops_at(ptr, system)?.ok_or(RnaError::ReadOnly)? {
            IdPropsAt::Group(at) => return Ok(at),
            IdPropsAt::Pointer(at) => at,
        };
        if let Some(g) = self.main()?.follow(at)? {
            return Ok(g);
        }
        let name = if system { "system_properties" } else { "user_properties" };
        let main = self.main_mut()?;
        let group = idp_new(main, at, name, &IdValue::Group, IDP_FLAG_STATIC_TYPE)?;
        main.write(at, group.addr)?;
        Ok(group)
    }

    fn idprop_find(&self, ptr: &PointerRna, name: &str, system: bool) -> Res<Option<DataPtr>> {
        match self.struct_idprops(ptr, system)? {
            Some(group) => IdProp::new(self.main()?, group)?.find(name),
            None => Ok(None),
        }
    }

    /// Stores the value of a property Python defined for the first time.
    pub(crate) fn system_idprop_add(&mut self, ptr: &PointerRna, name: &str, value: &IdValue) -> Res<()> {
        let group = self.struct_idprops_ensure(ptr, true)?;
        let main = self.main_mut()?;
        let p = idp_new(main, group, name, value, IDP_FLAG_STATIC_TYPE)?;
        idp_add_to_group(main, group, p)
    }

    /// `rna_idproperty_touch`: from now on the value counts as set.
    fn idprop_touch(&mut self, at: DataPtr) -> Res<()> {
        self.main_mut()?.dna_mut::<dna::IDProperty>(at)?.flag &= !IDP_FLAG_GHOST;
        Ok(())
    }

    fn idprop_number<T: Number>(&self, at: DataPtr) -> Res<T> {
        let p = IdProp::new(self.main()?, at)?;
        Ok(T::from_raw(match p.type_() {
            IDP_INT | IDP_BOOLEAN => Raw::I(i64::from(p.int())),
            IDP_FLOAT => Raw::F(f64::from(p.float())),
            IDP_DOUBLE => Raw::F(p.double()),
            _ => return Err(RnaError::WrongType),
        }))
    }

    fn idprop_numbers<T: Number>(&self, at: DataPtr) -> Res<Vec<T>> {
        let p = IdProp::new(self.main()?, at)?;
        Ok(match p.p.subtype {
            IDP_INT => p.array::<i32>()?.into_iter().map(|v| T::from_raw(v.to_raw())).collect(),
            IDP_FLOAT => p.array::<f32>()?.into_iter().map(|v| T::from_raw(v.to_raw())).collect(),
            IDP_DOUBLE => p.array::<f64>()?.into_iter().map(|v| T::from_raw(Raw::F(v))).collect(),
            IDP_BOOLEAN => p.array::<u8>()?.into_iter().map(|v| T::from_raw(Raw::I(i64::from(v)))).collect(),
            _ => return Err(RnaError::WrongType),
        })
    }

    fn idprop_set_number(&mut self, at: DataPtr, v: Raw) -> Res<()> {
        let value = match IdProp::new(self.main()?, at)?.type_() {
            IDP_INT => IdValue::Int(i32::from_raw(v)),
            IDP_BOOLEAN => IdValue::Bool(bool::from_raw(v)),
            IDP_FLOAT => IdValue::Float(f32::from_raw(v)),
            IDP_DOUBLE => IdValue::Double(if let Raw::F(f) = v { f } else { f64::from(i32::from_raw(v)) }),
            _ => return Err(RnaError::WrongType),
        };
        idp_set(self.main_mut()?, at, &value)?;
        self.idprop_touch(at)
    }

    fn idprop_set_numbers(&mut self, at: DataPtr, v: &[Raw]) -> Res<()> {
        let value = match IdProp::new(self.main()?, at)?.p.subtype {
            IDP_INT => IdValue::IntArray(v.iter().map(|&v| i32::from_raw(v)).collect()),
            IDP_FLOAT => IdValue::FloatArray(v.iter().map(|&v| f32::from_raw(v)).collect()),
            IDP_BOOLEAN => IdValue::BoolArray(v.iter().map(|&v| bool::from_raw(v)).collect()),
            IDP_DOUBLE => IdValue::DoubleArray(v.iter().map(|&v| f64::from(f32::from_raw(v))).collect()),
            _ => return Err(RnaError::WrongType),
        };
        idp_set(self.main_mut()?, at, &value)?;
        self.idprop_touch(at)
    }

    /// The definition an ID property is read by: the property of `PropertyGroupItem` of its type
    /// (`typemap`, `arraytypemap`).
    pub fn idprop_definition(&self, at: DataPtr) -> Res<PropId> {
        let main = self.main()?;
        let p = IdProp::new(main, at)?;
        let name = match (p.type_(), p.p.subtype) {
            (IDP_ARRAY, IDP_INT) => "int_array",
            (IDP_ARRAY, IDP_FLOAT) => "float_array",
            (IDP_ARRAY, IDP_DOUBLE) => "double_array",
            (IDP_ARRAY, IDP_BOOLEAN) => "bool_array",
            (IDP_ARRAY, IDP_GROUP) => "collection",
            (IDP_STRING, _) => "string",
            (IDP_INT, _) if self.idprop_has_enum_items(at)? => "enum",
            (IDP_INT, _) => "int",
            (IDP_FLOAT, _) => "float",
            (IDP_GROUP, _) => "group",
            (IDP_ID, _) => "id",
            (IDP_DOUBLE, _) => "double",
            (IDP_IDPARRAY, _) => "idp_array",
            (IDP_BOOLEAN, _) => "bool",
            _ => return Err(RnaError::WrongType),
        };
        self.brna
            .struct_find("PropertyGroupItem")
            .and_then(|s| self.brna.struct_find_property_no_base(s, name))
            .ok_or(RnaError::WrongType)
    }

    fn idprop_has_enum_items(&self, at: DataPtr) -> Res<bool> {
        let main = self.main()?;
        Ok(match main.follow(at.offset(std::mem::offset_of!(dna::IDProperty, ui_data)))? {
            Some(ui) => main.dna::<dna::IDPropertyUIDataInt>(ui)?.enum_items_num > 0,
            None => false,
        })
    }

    /// `rna_idproperty_verify_valid`: whether a stored value still fits the definition.
    fn idprop_valid(&self, at: DataPtr, p: &PropertyRna, len: Option<u32>) -> Res<bool> {
        let i = IdProp::new(self.main()?, at)?;
        Ok(match i.type_() {
            IDP_IDPARRAY => p.type_ == PROP_COLLECTION,
            IDP_ARRAY => {
                len == Some(i.len() as u32)
                    && match i.p.subtype {
                        IDP_FLOAT => p.type_ == PROP_FLOAT,
                        IDP_BOOLEAN => p.type_ == PROP_BOOLEAN,
                        IDP_INT => matches!(p.type_, PROP_BOOLEAN | PROP_INT | PROP_ENUM),
                        _ => true,
                    }
            }
            IDP_INT => matches!(p.type_, PROP_BOOLEAN | PROP_INT | PROP_ENUM),
            IDP_BOOLEAN => p.type_ == PROP_BOOLEAN,
            IDP_FLOAT | IDP_DOUBLE => p.type_ == PROP_FLOAT,
            IDP_STRING => p.type_ == PROP_STRING,
            IDP_GROUP | IDP_ID => p.type_ == PROP_POINTER,
            _ => false,
        })
    }

    /// `rna_property_rna_or_id_get`. A stored value that no longer fits is treated as missing;
    /// the original also frees it.
    pub fn rna_or_id(&self, ptr: &PointerRna, prop: PropRef) -> Res<PropOrId> {
        match prop {
            PropRef::Rna(id) => {
                let p = self.brna.prop(id);
                let array_len = self.property_array_length(ptr, id)?;
                if p.flag & PROP_IDPROPERTY == 0 {
                    return Ok(PropOrId {
                        prop: id,
                        idprop: None,
                        is_idprop: false,
                        is_rna_storage_idprop: false,
                        is_set: true,
                        array_len,
                    });
                }
                let idprop = match self.idprop_find(ptr, &p.identifier, true)? {
                    Some(at) if self.idprop_valid(at, p, array_len)? => Some(at),
                    _ => None,
                };
                let ghost = match idprop {
                    Some(at) => IdProp::new(self.main()?, at)?.p.flag & IDP_FLAG_GHOST != 0,
                    None => true,
                };
                Ok(PropOrId {
                    prop: id,
                    idprop,
                    is_idprop: false,
                    is_rna_storage_idprop: true,
                    is_set: !ghost,
                    array_len,
                })
            }
            PropRef::Id(at) => {
                let p = IdProp::new(self.main()?, at)?;
                let array_len = (p.type_() == IDP_ARRAY).then_some(p.len() as u32);
                Ok(PropOrId {
                    prop: self.idprop_definition(at)?,
                    idprop: Some(at),
                    is_idprop: true,
                    is_rna_storage_idprop: false,
                    is_set: true,
                    array_len,
                })
            }
        }
    }

    /// `RNA_property_array_length`; `None` when the property isn't an array.
    pub fn property_array_length(&self, ptr: &PointerRna, prop: PropId) -> Res<Option<u32>> {
        let p = self.brna.prop(prop);
        if !p.is_array() {
            return Ok(None);
        }
        Ok(Some(match p.funcs.getlength.get()? {
            Some(f) if !ptr.is_null() => f(self, ptr, &mut [0; 3])?.max(0) as u32,
            _ => p.totarraylength,
        }))
    }

    /// `RNA_struct_find_property`: a property of the data's type, or a custom property by
    /// `["name"]` with `idprops`.
    pub fn struct_find_property(&self, ptr: &PointerRna, identifier: &str) -> Res<Option<PropRef>> {
        let Some(t) = ptr.type_ else { return Ok(None) };
        if let Some(name) = identifier.strip_prefix("[\"").and_then(|s| s.strip_suffix("\"]")) {
            return Ok(self.idprop_find(ptr, name, false)?.map(PropRef::Id));
        }
        Ok(self.brna.struct_find_property(t, identifier).map(PropRef::Rna))
    }

    /// The limits of a number: hard (of the property) and soft (of its slider), from its range
    /// callback when it has one (`RNA_property_int_range`, `RNA_property_int_ui_range`).
    pub fn int_range(&self, ptr: &PointerRna, prop: PropId) -> Res<Range<i32>> {
        let PropertyKind::Int(k) = &self.brna.prop(prop).kind else { return Err(RnaError::WrongType) };
        let Some(f) = k.range.get()? else {
            return Ok(Range { min: k.hardmin, max: k.hardmax, softmin: k.softmin, softmax: k.softmax });
        };
        let mut r = Range { min: i32::MIN, max: i32::MAX, softmin: k.softmin, softmax: k.softmax };
        f(self, ptr, &mut r)?;
        r.softmin = r.softmin.max(r.min);
        r.softmax = r.softmax.min(r.max);
        Ok(r)
    }

    pub fn float_range(&self, ptr: &PointerRna, prop: PropId) -> Res<Range<f32>> {
        let PropertyKind::Float(k) = &self.brna.prop(prop).kind else { return Err(RnaError::WrongType) };
        let Some(f) = k.range.get()? else {
            return Ok(Range { min: k.hardmin, max: k.hardmax, softmin: k.softmin, softmax: k.softmax });
        };
        let mut r = Range { min: -f32::MAX, max: f32::MAX, softmin: k.softmin, softmax: k.softmax };
        f(self, ptr, &mut r)?;
        r.softmin = r.softmin.max(r.min);
        r.softmax = r.softmax.min(r.max);
        Ok(r)
    }

    fn string_kind(p: &PropertyRna) -> Res<&StringPropertyRna> {
        if let PropertyKind::String(k) = &p.kind { Ok(k) } else { Err(RnaError::WrongType) }
    }

    /// `RNA_property_string_get`, as bytes: paths and byte strings need not be text.
    pub fn string_get_bytes(&self, ptr: &PointerRna, prop: impl Into<PropRef>) -> Res<Vec<u8>> {
        let r = self.rna_or_id(ptr, prop.into())?;
        let p = self.brna.prop(r.prop);
        let k = Self::string_kind(p)?;
        if let Some(at) = r.idprop {
            return Ok(IdProp::new(self.main()?, at)?.string()?.to_vec());
        }
        if let Some(get) = k.get.get()? {
            return get(self, ptr);
        }
        if let Some(v) = p.ex.as_ref().and_then(|e| e.string_get(self, ptr, r.prop)) {
            return Ok(v);
        }
        if self.is_native(p) {
            return self.native_string(r.prop, ptr).map(<[u8]>::to_vec);
        }
        match k.get_default.get()? {
            Some(d) => d(self, ptr, r.prop),
            None => Ok(k.defaultvalue.as_bytes().to_vec()),
        }
    }

    /// `RNA_property_string_get`; bytes that aren't text are replaced.
    pub fn string_get(&self, ptr: &PointerRna, prop: impl Into<PropRef>) -> Res<String> {
        let b = self.string_get_bytes(ptr, prop)?;
        Ok(String::from_utf8(b).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()))
    }

    /// `RNA_property_string_set`, `RNA_property_string_set_bytes`.
    pub fn string_set(&mut self, ptr: &PointerRna, prop: impl Into<PropRef>, value: &[u8]) -> Res<()> {
        let r = self.rna_or_id(ptr, prop.into())?;
        let p = self.brna.prop(r.prop);
        let k = Self::string_kind(p)?;
        let of_type = |v: &[u8]| {
            if p.subtype == PROP_BYTESTRING { IdValue::Bytes(v.to_vec()) } else { IdValue::String(v.to_vec()) }
        };
        if let Some(at) = r.idprop {
            idp_set(self.main_mut()?, at, &of_type(value))?;
            return self.idprop_touch(at);
        }
        if let Some(set) = k.set.get()? {
            return set(self, ptr, value);
        }
        if p.ex.clone().and_then(|e| e.string_set(self, ptr, r.prop, value)).is_some() {
            return Ok(());
        }
        if p.flag & PROP_EDITABLE == 0 {
            return Err(RnaError::ReadOnly);
        }
        if self.is_native(p) {
            return self.native_set_string(r.prop, ptr, value);
        }
        // `maxlength` counts the terminator.
        let max = if k.maxlength > 0 { k.maxlength as usize - 1 } else { value.len() };
        let mut n = value.len().min(max);
        while n > 0 && value.get(n).is_some_and(|b| b & 0xC0 == 0x80) {
            n -= 1;
        }
        self.system_idprop_add(ptr, &p.identifier, &of_type(value.get(..n).unwrap_or(value)))
    }

    fn enum_kind(p: &PropertyRna) -> Res<&EnumPropertyRna> {
        if let PropertyKind::Enum(k) = &p.kind { Ok(k) } else { Err(RnaError::WrongType) }
    }

    /// `RNA_property_enum_get`.
    pub fn enum_get(&self, ptr: &PointerRna, prop: impl Into<PropRef>) -> Res<i32> {
        let r = self.rna_or_id(ptr, prop.into())?;
        let p = self.brna.prop(r.prop);
        let k = Self::enum_kind(p)?;
        if let Some(at) = r.idprop {
            return self.idprop_number(at);
        }
        if let Some(get) = k.get.get()? {
            return get(self, ptr);
        }
        if let Some(v) = p.ex.as_ref().and_then(|e| e.enum_get(self, ptr, r.prop)) {
            return Ok(v);
        }
        if self.is_native(p) {
            return self.native_get(r.prop, ptr);
        }
        self.enum_get_default(ptr, r.prop)
    }

    /// `RNA_property_enum_set`.
    pub fn enum_set(&mut self, ptr: &PointerRna, prop: impl Into<PropRef>, value: i32) -> Res<()> {
        let r = self.rna_or_id(ptr, prop.into())?;
        let p = self.brna.prop(r.prop);
        let k = Self::enum_kind(p)?;
        if let Some(at) = r.idprop {
            return self.idprop_set_number(at, value.to_raw());
        }
        if let Some(set) = k.set.get()? {
            return set(self, ptr, value);
        }
        if p.ex.clone().and_then(|e| e.enum_set(self, ptr, r.prop, value)).is_some() {
            return Ok(());
        }
        if p.flag & PROP_EDITABLE == 0 {
            return Err(RnaError::ReadOnly);
        }
        if self.is_native(p) {
            return self.native_set(r.prop, ptr, value);
        }
        self.system_idprop_add(ptr, &p.identifier, &IdValue::Int(value))
    }

    /// `RNA_property_enum_get_default`.
    pub fn enum_get_default(&self, ptr: &PointerRna, prop: PropId) -> Res<i32> {
        let k = Self::enum_kind(self.brna.prop(prop))?;
        match k.get_default.get()? {
            Some(d) => d(self, ptr, prop),
            None => Ok(k.defaultvalue),
        }
    }

    /// `RNA_property_enum_items`: the items the property has for this data, those its callback
    /// gives when it has one.
    pub fn enum_items(&self, ptr: &PointerRna, prop: PropId) -> Res<Cow<'_, [EnumPropertyItem]>> {
        let p = self.brna.prop(prop);
        let k = Self::enum_kind(p)?;
        if let Some(f) = k.item_fn.get()? {
            return f(self, ptr, prop);
        }
        if let Some(v) = p.ex.as_ref().and_then(|e| e.enum_items(self, ptr, prop)) {
            return Ok(Cow::Owned(v));
        }
        Ok(Cow::Borrowed(k.items()))
    }
}

/// `RNA_enum_from_value`: the place of the item with a value (separators have none).
#[must_use]
pub fn enum_from_value(items: &[EnumPropertyItem], value: i32) -> Option<usize> {
    items.iter().position(|i| !i.identifier.is_empty() && i.value == value)
}

/// `RNA_enum_from_identifier`.
#[must_use]
pub fn enum_from_identifier(items: &[EnumPropertyItem], identifier: &str) -> Option<usize> {
    items.iter().position(|i| !i.identifier.is_empty() && i.identifier == identifier)
}

/// `RNA_enum_bitflag_identifiers`: the identifiers of the bits that are on.
#[must_use]
pub fn enum_bitflag_identifiers(items: &[EnumPropertyItem], value: i32) -> Vec<&str> {
    items.iter().filter(|i| !i.identifier.is_empty() && i.value & value != 0).map(|i| &*i.identifier).collect()
}
