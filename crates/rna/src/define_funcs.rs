// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_define.cc (v5.3.1): the functions that name
// the callbacks of structs and properties (RNA_def_struct_*_func, RNA_def_property_*_funcs).

//! Callbacks of structs and properties, by name.

use crate::callbacks::{Cb, RuntimeCallbacks, cb};
use crate::internal_types::{BlenderRna, PropId, PropertyKind, StructId};
use crate::types::*;
use std::sync::Arc;

type Name = Option<&'static str>;

/// Sets a callback by name, keeping the one there when there is no new one.
fn set<F: Copy>(slot: &mut Cb<F>, name: Name) {
    if name.is_some() {
        *slot = cb(name);
    }
}

impl BlenderRna {
    pub fn def_struct_refine_func(&mut self, srna: StructId, refine: Name) {
        set(&mut self.srna_mut(srna).refine, refine);
    }

    pub fn def_struct_idprops_func(&mut self, srna: StructId, idproperties: Name) {
        set(&mut self.srna_mut(srna).idproperties, idproperties);
    }

    /// `RNA_def_struct_system_idprops_func`.
    pub fn def_struct_system_idprops_func(&mut self, srna: StructId, system_idproperties: Name) {
        if system_idproperties.is_none() {
            return;
        }
        self.srna_mut(srna).system_idproperties = cb(system_idproperties);
        let func = self.def_function(srna, "bl_system_properties_get", Some("rna_struct_system_properties_get_func"));
        self.def_function_ui_description(
            func,
            "DEBUG ONLY. Internal access to runtime-defined RNA data storage, intended solely for \
             testing and debugging purposes. Do not access it in regular scripting work, and in \
             particular, do not assume that it contains writable data",
        );
        self.def_function_flag(func, FUNC_SELF_AS_RNA);
        self.def_boolean(
            func,
            "do_create",
            false,
            "",
            "Ensure that system properties are created if they do not exist yet",
        );
        let parm = self.def_pointer(
            func,
            "system_properties",
            "PropertyGroup",
            "",
            "The system properties root container, or None if there are no system properties stored in \
             this data yet, and its creation was not requested",
        );
        self.def_function_return(func, parm);
    }

    pub fn def_struct_register_funcs(&mut self, srna: StructId, reg: Name, unreg: Name, instance: Name) {
        let s = self.srna_mut(srna);
        set(&mut s.reg, reg);
        set(&mut s.unreg, unreg);
        set(&mut s.instance, instance);
    }

    pub fn def_struct_path_func(&mut self, srna: StructId, path: Name) {
        set(&mut self.srna_mut(srna).path, path);
    }

    pub fn def_property_editable_func(&mut self, prop: PropId, editable: Name) {
        set(&mut self.prop_mut(prop).funcs.editable, editable);
    }

    pub fn def_property_editable_array_func(&mut self, prop: PropId, editable: Name) {
        set(&mut self.prop_mut(prop).funcs.itemeditable, editable);
    }

    pub fn def_property_override_funcs(&mut self, prop: PropId, diff: Name, store: Name, apply: Name) {
        let f = &mut self.prop_mut(prop).funcs;
        set(&mut f.override_diff, diff);
        set(&mut f.override_store, store);
        set(&mut f.override_apply, apply);
    }

    pub fn def_property_ui_name_func(&mut self, prop: PropId, name_func: Name) {
        set(&mut self.prop_mut(prop).funcs.ui_name_func, name_func);
    }

    pub fn def_property_ui_description_func(&mut self, prop: PropId, description_func: Name) {
        set(&mut self.prop_mut(prop).funcs.ui_description_func, description_func);
    }

    pub fn def_property_dynamic_array_funcs(&mut self, prop: PropId, getlength: Name) {
        if self.prop(prop).flag & PROP_DYNAMIC == 0 {
            return self.prop_error(prop, "property is a not dynamic array.");
        }
        set(&mut self.prop_mut(prop).funcs.getlength, getlength);
    }

    pub fn def_property_boolean_funcs(&mut self, prop: PropId, get: Name, set_: Name) {
        let p = self.prop_mut(prop);
        let array = p.arraydimension != 0;
        match &mut p.kind {
            PropertyKind::Bool(k) if array => {
                set(&mut k.getarray, get);
                set(&mut k.setarray, set_);
            }
            PropertyKind::Bool(k) => {
                set(&mut k.get, get);
                set(&mut k.set, set_);
            }
            _ => self.prop_error(prop, "type is not boolean."),
        }
    }

    pub fn def_property_int_funcs(&mut self, prop: PropId, get: Name, set_: Name, range: Name) {
        let p = self.prop_mut(prop);
        let array = p.arraydimension != 0;
        let PropertyKind::Int(k) = &mut p.kind else { return self.prop_error(prop, "type is not int.") };
        if array {
            set(&mut k.getarray, get);
            set(&mut k.setarray, set_);
        } else {
            set(&mut k.get, get);
            set(&mut k.set, set_);
        }
        set(&mut k.range, range);
    }

    pub fn def_property_float_funcs(&mut self, prop: PropId, get: Name, set_: Name, range: Name) {
        let p = self.prop_mut(prop);
        let array = p.arraydimension != 0;
        let PropertyKind::Float(k) = &mut p.kind else { return self.prop_error(prop, "type is not float.") };
        if array {
            set(&mut k.getarray, get);
            set(&mut k.setarray, set_);
        } else {
            set(&mut k.get, get);
            set(&mut k.set, set_);
        }
        set(&mut k.range, range);
    }

    pub fn def_property_enum_funcs(&mut self, prop: PropId, get: Name, set_: Name, item: Name) {
        let Some(k) = self.enum_mut(prop) else { return };
        set(&mut k.get, get);
        set(&mut k.set, set_);
        set(&mut k.item_fn, item);
    }

    pub fn def_property_string_funcs(&mut self, prop: PropId, get: Name, length: Name, set_: Name) {
        let Some(k) = self.string_mut(prop) else { return };
        set(&mut k.get, get);
        set(&mut k.length, length);
        set(&mut k.set, set_);
    }

    /// `RNA_def_property_string_search_func`.
    pub fn def_property_string_search_func(&mut self, prop: PropId, search: Name, flag: StringPropertySearchFlag) {
        let Some(k) = self.string_mut(prop) else { return };
        k.search = cb(search);
        if search.is_some() {
            k.search_flag = flag | PROP_STRING_SEARCH_SUPPORTED;
        }
    }

    pub fn def_property_string_filepath_filter_func(&mut self, prop: PropId, filter: Name) {
        if let Some(k) = self.string_mut(prop) {
            k.path_filter = cb(filter);
        }
    }

    pub fn def_property_pointer_funcs(&mut self, prop: PropId, get: Name, set_: Name, type_fn: Name, poll: Name) {
        let Some(k) = self.pointer_mut(prop) else { return };
        set(&mut k.get, get);
        set(&mut k.set, set_);
        set(&mut k.type_fn, type_fn);
        set(&mut k.poll, poll);
    }

    pub fn def_property_collection_funcs(
        &mut self,
        prop: PropId,
        begin: Name,
        next: Name,
        end: Name,
        get: Name,
        length: Name,
        lookupint: Name,
        lookupstring: Name,
        assignint: Name,
    ) {
        let Some(k) = self.collection_mut(prop) else { return };
        set(&mut k.begin, begin);
        set(&mut k.next, next);
        set(&mut k.end, end);
        set(&mut k.get, get);
        set(&mut k.length, length);
        set(&mut k.lookupint, lookupint);
        set(&mut k.lookupstring, lookupstring);
        set(&mut k.assignint, assignint);
    }

    pub fn def_property_float_default_func(&mut self, prop: PropId, get_default: Name) {
        let p = self.prop_mut(prop);
        let array = p.arraydimension != 0;
        match &mut p.kind {
            PropertyKind::Float(k) if array => set(&mut k.get_default_array, get_default),
            PropertyKind::Float(k) => set(&mut k.get_default, get_default),
            _ => self.prop_error(prop, "type is not float."),
        }
    }

    pub fn def_property_int_default_func(&mut self, prop: PropId, get_default: Name) {
        let p = self.prop_mut(prop);
        let array = p.arraydimension != 0;
        match &mut p.kind {
            PropertyKind::Int(k) if array => set(&mut k.get_default_array, get_default),
            PropertyKind::Int(k) => set(&mut k.get_default, get_default),
            _ => self.prop_error(prop, "type is not int."),
        }
    }

    pub fn def_property_boolean_default_func(&mut self, prop: PropId, get_default: Name) {
        let p = self.prop_mut(prop);
        let array = p.arraydimension != 0;
        match &mut p.kind {
            PropertyKind::Bool(k) if array => set(&mut k.get_default_array, get_default),
            PropertyKind::Bool(k) => set(&mut k.get_default, get_default),
            _ => self.prop_error(prop, "type is not boolean."),
        }
    }

    pub fn def_property_enum_default_func(&mut self, prop: PropId, get_default: Name) {
        if let Some(k) = self.enum_mut(prop) {
            k.get_default = cb(get_default);
        }
    }

    pub fn def_property_string_default_func(&mut self, prop: PropId, get_default: Name) {
        if let Some(k) = self.string_mut(prop) {
            k.get_default = cb(get_default);
        }
    }

    /// `RNA_def_property_*_funcs_runtime`: the callbacks of a property Python defines. With a
    /// getter or setter the value isn't stored, and without a setter it can't be changed.
    pub fn def_property_funcs_runtime(&mut self, prop: PropId, funcs: Arc<dyn RuntimeCallbacks>, has_setter: bool) {
        let p = self.prop_mut(prop);
        if funcs.has_accessors() {
            p.flag &= !PROP_IDPROPERTY;
            if !has_setter {
                p.flag &= !PROP_EDITABLE;
            }
        }
        p.ex = Some(funcs);
    }
}
