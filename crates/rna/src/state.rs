// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_access.cc (v5.3.1): RNA_property_editable and its
// kin, RNA_property_is_set, RNA_property_unset, RNA_property_ui_name, RNA_property_ui_description,
// RNA_struct_name_get_alloc and RNA_function_call.

//! What the interface asks of a property beside its value: whether it can be changed and why not,
//! whether it is set, and its name for this data; and calling functions.

use crate::callbacks::{Res, RnaError};
use crate::context::{ParameterList, PointerRna, PropRef, Rna, Value};
use crate::data::DataPtr;
use crate::internal_types::{FuncId, PropId};
use crate::types::*;
use dna::{ID, IDOverrideLibrary};
use std::borrow::Cow;
use std::mem::offset_of;

const ID_FLAG_EMBEDDED_DATA_LIB_OVERRIDE: i32 = 1 << 12;

impl Rna<'_> {
    /// `RNA_property_editable_info`: whether a property can be changed now, and what to tell when
    /// it can't.
    pub fn property_editable_info(
        &self,
        ptr: &PointerRna,
        prop: impl Into<PropRef>,
        index: Option<i32>,
    ) -> Res<(bool, Option<&'static str>)> {
        let prop = self.rna_or_id(ptr, prop.into())?.prop;
        let p = self.brna.prop(prop);
        let item = match index {
            Some(i) => p.funcs.itemeditable.get()?.map(|f| f(self, ptr, i)).transpose()?,
            None => None,
        };
        let (flag, info) = match (item, p.funcs.editable.get()?) {
            (Some(flag), _) => (flag, None),
            (None, Some(f)) => f(self, ptr)?,
            (None, None) => (p.flag, None),
        };
        if flag & PROP_EDITABLE == 0 {
            return Ok((false, info));
        }
        if flag & PROP_REGISTER != 0 {
            return Ok((false, info.or(Some("This property is for internal use only and cannot be edited"))));
        }
        let Some(id) = ptr.owner_id else { return Ok((true, info)) };
        let exception = p.flag & PROP_LIB_EXCEPTION != 0;
        if self.id_is_linked(id)? {
            let why = info.or(Some("Cannot edit this property from a linked data-block"));
            return Ok((exception, if exception { info } else { why }));
        }
        if self.id_is_override(id)? {
            // Which properties of an override may change is in what rna_access_compare_override.cc
            // does, which isn't here yet.
            return Err(RnaError::NotPorted("RNA_property_overridable_get".into()));
        }
        Ok((true, info))
    }

    /// `RNA_property_editable_flag`: whether a property is one that can be changed, whatever its data is.
    pub fn property_editable_flag(&self, ptr: &PointerRna, prop: impl Into<PropRef>) -> Res<bool> {
        let p = self.brna.prop(self.rna_or_id(ptr, prop.into())?.prop);
        let flag = p.funcs.editable.get()?.map_or(Ok(p.flag), |f| Ok(f(self, ptr)?.0))?;
        Ok(flag & PROP_EDITABLE != 0)
    }

    /// `RNA_property_editable`.
    pub fn property_editable(&self, ptr: &PointerRna, prop: impl Into<PropRef>) -> Res<bool> {
        Ok(self.property_editable_info(ptr, prop, None)?.0)
    }

    /// `RNA_property_is_set`: whether a value is stored, for properties that are only then.
    pub fn property_is_set(&self, ptr: &PointerRna, prop: impl Into<PropRef>) -> Res<bool> {
        let r = self.rna_or_id(ptr, prop.into())?;
        Ok(self.brna.prop(r.prop).flag & PROP_IDPROPERTY == 0 || r.is_set)
    }

    /// `RNA_property_ui_name`: the property's name for this data, not translated.
    pub fn property_ui_name(&self, ptr: &PointerRna, prop: impl Into<PropRef>) -> Res<Cow<'_, str>> {
        let r = self.rna_or_id(ptr, prop.into())?;
        let p = self.brna.prop(r.prop);
        if let Some(f) = p.funcs.ui_name_func.get()? {
            let name = f(self, ptr, r.prop, false)?;
            if !name.is_empty() {
                return Ok(Cow::Owned(name.to_string()));
            }
        }
        self.own_text(&r, &p.name)
    }

    /// `RNA_property_ui_description`: what the property does, not translated.
    pub fn property_ui_description(&self, ptr: &PointerRna, prop: impl Into<PropRef>) -> Res<Cow<'_, str>> {
        let r = self.rna_or_id(ptr, prop.into())?;
        let p = self.brna.prop(r.prop);
        if let Some(f) = p.funcs.ui_description_func.get()? {
            let text = f(self, ptr, r.prop, false)?;
            if !text.is_empty() {
                return Ok(Cow::Owned(text.to_string()));
            }
        }
        // A custom property's own description is in its interface data.
        Ok(if r.is_idprop { Cow::Borrowed("") } else { Cow::Borrowed(&*p.description) })
    }

    /// A custom property is called what it is stored as (`rna_ensure_property_name`).
    fn own_text<'a>(&'a self, r: &crate::access::PropOrId, name: &'a str) -> Res<Cow<'a, str>> {
        match r.idprop {
            Some(at) if r.is_idprop => {
                let p: &dna::IDProperty = self.main()?.dna(at)?;
                Ok(Cow::Owned(dna::str_of(&p.name).into_owned()))
            }
            _ => Ok(Cow::Borrowed(name)),
        }
    }

    /// `RNA_struct_name_get_alloc`: the name of the data, when its struct has one.
    pub fn struct_name(&self, ptr: &PointerRna) -> Res<Option<String>> {
        let Some(t) = ptr.type_.filter(|_| !ptr.is_null()) else { return Ok(None) };
        let mut at = Some(self.brna.srna(t));
        while let Some(s) = at {
            if let Some(prop) = s.nameproperty {
                return self.string_get(ptr, prop).map(Some);
            }
            at = s.base.map(|b| self.brna.srna(b));
        }
        Ok(None)
    }

    /// `RNA_struct_ui_icon`: the icon of the data's type.
    #[must_use]
    pub fn struct_ui_icon(&self, ptr: &PointerRna) -> i32 {
        ptr.type_.map_or(0, |t| self.brna.srna(t).icon)
    }

    /// The parameters of a function with their defaults (`RNA_parameter_list_create`).
    #[must_use]
    pub fn parameter_list(&self, func: FuncId) -> ParameterList {
        let default = |&id: &PropId| {
            use crate::internal_types::PropertyKind as K;
            let p = self.brna.prop(id);
            let value = match &p.kind {
                _ if p.is_array() => Value::None,
                K::Bool(k) => Value::Bool(k.defaultvalue),
                K::Int(k) => Value::Int(k.defaultvalue),
                K::Float(k) => Value::Float(k.defaultvalue),
                K::String(k) => Value::String(k.defaultvalue.as_bytes().to_vec()),
                K::Enum(k) => Value::Int(k.defaultvalue),
                K::Pointer(_) | K::Collection(_) => Value::None,
            };
            (id, value)
        };
        ParameterList { func, values: self.brna.func(func).properties.iter().map(default).collect() }
    }

    /// `RNA_function_call`: calls a function of the data with its parameters; the outputs are in
    /// them afterwards.
    pub fn function_call(&mut self, ptr: &PointerRna, parameters: &mut ParameterList) -> Res<()> {
        let call = self.brna.func(parameters.func).call.get()?.ok_or(RnaError::WrongType)?;
        call(self, ptr, parameters)
    }

    /// `ID_IS_OVERRIDE_LIBRARY`: an override of a linked ID, or data inside of one. A template for
    /// overrides, which refers to no ID, isn't one.
    fn id_is_override(&self, at: DataPtr) -> Res<bool> {
        let main = self.main()?;
        if i32::from(main.dna::<ID>(at)?.flag) & ID_FLAG_EMBEDDED_DATA_LIB_OVERRIDE != 0 {
            return Ok(true);
        }
        let of = main.follow(at.offset(offset_of!(ID, override_library)))?;
        of.map_or(Ok(false), |o| Ok(!main.dna::<IDOverrideLibrary>(o)?.reference.is_null()))
    }

    /// `ID_IS_LINKED`.
    pub fn id_is_linked(&self, id: DataPtr) -> Res<bool> {
        Ok(!self.main()?.dna::<ID>(id)?.lib.is_null())
    }
}
