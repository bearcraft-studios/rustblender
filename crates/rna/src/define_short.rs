// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_define.cc (v5.3.1): the short forms
// (RNA_def_boolean, RNA_def_int, ...) and functions (RNA_def_function...).

//! Properties in one call, and functions with their parameters.
//!
//! Where the original takes an array's default as a pointer that may be null, here it is a slice
//! that may be empty.

use crate::callbacks::cb;
use crate::define::validate_identifier;
use crate::internal_types::{BlenderRna, Cont, FuncId, FunctionRna, PropId, StructId};
use crate::types::*;
use std::borrow::Cow;

/// An array's default, empty for none.
type Array<T> = Cow<'static, [T]>;

impl BlenderRna {
    pub fn def_boolean(
        &mut self,
        cont: impl Into<Cont>,
        identifier: impl Into<Str>,
        default_value: bool,
        ui_name: impl Into<Str>,
        ui_description: impl Into<Str>,
    ) -> PropId {
        let prop = self.def_property(cont, identifier, PROP_BOOLEAN, PROP_NONE);
        self.def_property_boolean_default(prop, default_value);
        self.def_property_ui_text(prop, ui_name, ui_description);
        prop
    }

    fn def_booleans(
        &mut self,
        cont: Cont,
        identifier: Str,
        subtype: PropertySubType,
        len: i32,
        default_value: Array<bool>,
        ui: (Str, Str),
    ) -> PropId {
        let prop = self.def_property(cont, identifier, PROP_BOOLEAN, subtype);
        if len != 0 {
            self.def_property_array(prop, len);
        }
        if !default_value.is_empty() {
            self.def_property_boolean_array_default(prop, default_value);
        }
        self.def_property_ui_text(prop, ui.0, ui.1);
        prop
    }

    pub fn def_boolean_array(
        &mut self,
        cont: impl Into<Cont>,
        identifier: impl Into<Str>,
        len: i32,
        default_value: impl Into<Array<bool>>,
        ui_name: impl Into<Str>,
        ui_description: impl Into<Str>,
    ) -> PropId {
        let ui = (ui_name.into(), ui_description.into());
        self.def_booleans(cont.into(), identifier.into(), PROP_NONE, len, default_value.into(), ui)
    }

    pub fn def_boolean_layer(
        &mut self,
        cont: impl Into<Cont>,
        identifier: impl Into<Str>,
        len: i32,
        default_value: impl Into<Array<bool>>,
        ui_name: impl Into<Str>,
        ui_description: impl Into<Str>,
    ) -> PropId {
        let ui = (ui_name.into(), ui_description.into());
        self.def_booleans(cont.into(), identifier.into(), PROP_LAYER, len, default_value.into(), ui)
    }

    pub fn def_boolean_layer_member(
        &mut self,
        cont: impl Into<Cont>,
        identifier: impl Into<Str>,
        len: i32,
        default_value: impl Into<Array<bool>>,
        ui_name: impl Into<Str>,
        ui_description: impl Into<Str>,
    ) -> PropId {
        let ui = (ui_name.into(), ui_description.into());
        self.def_booleans(cont.into(), identifier.into(), PROP_LAYER_MEMBER, len, default_value.into(), ui)
    }

    pub fn def_boolean_vector(
        &mut self,
        cont: impl Into<Cont>,
        identifier: impl Into<Str>,
        len: i32,
        default_value: impl Into<Array<bool>>,
        ui_name: impl Into<Str>,
        ui_description: impl Into<Str>,
    ) -> PropId {
        let ui = (ui_name.into(), ui_description.into());
        self.def_booleans(cont.into(), identifier.into(), PROP_XYZ, len, default_value.into(), ui)
    }

    pub fn def_int(
        &mut self,
        cont: impl Into<Cont>,
        identifier: impl Into<Str>,
        default_value: i32,
        hardmin: i32,
        hardmax: i32,
        ui_name: impl Into<Str>,
        ui_description: impl Into<Str>,
        softmin: i32,
        softmax: i32,
    ) -> PropId {
        let prop = self.def_property(cont, identifier, PROP_INT, PROP_NONE);
        self.def_property_int_default(prop, default_value);
        self.def_int_ui(prop, (hardmin, hardmax), (ui_name.into(), ui_description.into()), (softmin, softmax));
        prop
    }

    fn def_int_ui(&mut self, prop: PropId, hard: (i32, i32), ui: (Str, Str), soft: (i32, i32)) {
        if hard.0 != hard.1 {
            self.def_property_range(prop, f64::from(hard.0), f64::from(hard.1));
        }
        self.def_property_ui_text(prop, ui.0, ui.1);
        self.def_property_ui_range(prop, f64::from(soft.0), f64::from(soft.1), 1.0, 3);
    }

    pub fn def_int_vector(
        &mut self,
        cont: impl Into<Cont>,
        identifier: impl Into<Str>,
        len: i32,
        default_value: impl Into<Array<i32>>,
        hardmin: i32,
        hardmax: i32,
        ui_name: impl Into<Str>,
        ui_description: impl Into<Str>,
        softmin: i32,
        softmax: i32,
    ) -> PropId {
        let prop = self.def_property(cont, identifier, PROP_INT, PROP_XYZ);
        self.def_ints(prop, len, default_value.into());
        self.def_int_ui(prop, (hardmin, hardmax), (ui_name.into(), ui_description.into()), (softmin, softmax));
        prop
    }

    pub fn def_int_array(
        &mut self,
        cont: impl Into<Cont>,
        identifier: impl Into<Str>,
        len: i32,
        default_value: impl Into<Array<i32>>,
        hardmin: i32,
        hardmax: i32,
        ui_name: impl Into<Str>,
        ui_description: impl Into<Str>,
        softmin: i32,
        softmax: i32,
    ) -> PropId {
        let prop = self.def_property(cont, identifier, PROP_INT, PROP_NONE);
        self.def_ints(prop, len, default_value.into());
        self.def_int_ui(prop, (hardmin, hardmax), (ui_name.into(), ui_description.into()), (softmin, softmax));
        prop
    }

    fn def_ints(&mut self, prop: PropId, len: i32, default_value: Array<i32>) {
        if len != 0 {
            self.def_property_array(prop, len);
        }
        if !default_value.is_empty() {
            self.def_property_int_array_default(prop, default_value);
        }
    }

    fn def_strings(
        &mut self,
        cont: Cont,
        identifier: Str,
        subtype: PropertySubType,
        default_value: Option<&'static str>,
        maxlen: i32,
        ui: (Str, Str),
    ) -> PropId {
        let prop = self.def_property(cont, identifier, PROP_STRING, subtype);
        if maxlen != 0 {
            self.def_property_string_maxlength(prop, maxlen);
        }
        if let Some(d) = default_value {
            self.def_property_string_default(prop, d);
        }
        self.def_property_ui_text(prop, ui.0, ui.1);
        prop
    }

    pub fn def_string(
        &mut self,
        cont: impl Into<Cont>,
        identifier: impl Into<Str>,
        default_value: Option<&'static str>,
        maxlen: i32,
        ui_name: impl Into<Str>,
        ui_description: impl Into<Str>,
    ) -> PropId {
        let ui = (ui_name.into(), ui_description.into());
        self.def_strings(cont.into(), identifier.into(), PROP_NONE, default_value, maxlen, ui)
    }

    pub fn def_string_file_path(
        &mut self,
        cont: impl Into<Cont>,
        identifier: impl Into<Str>,
        default_value: Option<&'static str>,
        maxlen: i32,
        ui_name: impl Into<Str>,
        ui_description: impl Into<Str>,
    ) -> PropId {
        let ui = (ui_name.into(), ui_description.into());
        self.def_strings(cont.into(), identifier.into(), PROP_FILEPATH, default_value, maxlen, ui)
    }

    pub fn def_string_dir_path(
        &mut self,
        cont: impl Into<Cont>,
        identifier: impl Into<Str>,
        default_value: Option<&'static str>,
        maxlen: i32,
        ui_name: impl Into<Str>,
        ui_description: impl Into<Str>,
    ) -> PropId {
        let ui = (ui_name.into(), ui_description.into());
        self.def_strings(cont.into(), identifier.into(), PROP_DIRPATH, default_value, maxlen, ui)
    }

    pub fn def_string_file_name(
        &mut self,
        cont: impl Into<Cont>,
        identifier: impl Into<Str>,
        default_value: Option<&'static str>,
        maxlen: i32,
        ui_name: impl Into<Str>,
        ui_description: impl Into<Str>,
    ) -> PropId {
        let ui = (ui_name.into(), ui_description.into());
        self.def_strings(cont.into(), identifier.into(), PROP_FILENAME, default_value, maxlen, ui)
    }

    pub fn def_enum(
        &mut self,
        cont: impl Into<Cont>,
        identifier: impl Into<Str>,
        items: impl Into<Cow<'static, [EnumPropertyItem]>>,
        default_value: i32,
        ui_name: impl Into<Str>,
        ui_description: impl Into<Str>,
    ) -> PropId {
        let prop = self.def_property(cont, identifier, PROP_ENUM, PROP_NONE);
        self.def_property_enum_items(prop, items);
        self.def_property_enum_default(prop, default_value);
        self.def_property_ui_text(prop, ui_name, ui_description);
        prop
    }

    /// `RNA_def_enum_flag`: several items can be on at once.
    pub fn def_enum_flag(
        &mut self,
        cont: impl Into<Cont>,
        identifier: impl Into<Str>,
        items: impl Into<Cow<'static, [EnumPropertyItem]>>,
        default_value: i32,
        ui_name: impl Into<Str>,
        ui_description: impl Into<Str>,
    ) -> PropId {
        let prop = self.def_property(cont, identifier, PROP_ENUM, PROP_NONE);
        self.def_property_flag(prop, PROP_ENUM_FLAG);
        self.def_property_enum_items(prop, items);
        self.def_property_enum_default(prop, default_value);
        self.def_property_ui_text(prop, ui_name, ui_description);
        prop
    }

    fn def_float_(
        &mut self,
        (cont, identifier, subtype): (Cont, Str, PropertySubType),
        default_value: f32,
        hard: (f32, f32),
        ui: (Str, Str),
        soft: (f32, f32),
    ) -> PropId {
        let prop = self.def_property(cont, identifier, PROP_FLOAT, subtype);
        self.def_property_float_default(prop, default_value);
        self.def_float_ui(prop, hard, ui, soft, 1.0);
        prop
    }

    fn def_float_ui(&mut self, prop: PropId, hard: (f32, f32), ui: (Str, Str), soft: (f32, f32), step: f64) {
        if hard.0 != hard.1 {
            self.def_property_range(prop, f64::from(hard.0), f64::from(hard.1));
        }
        self.def_property_ui_text(prop, ui.0, ui.1);
        self.def_property_ui_range(prop, f64::from(soft.0), f64::from(soft.1), step, 3);
    }

    fn def_floats(
        &mut self,
        (cont, identifier, subtype): (Cont, Str, PropertySubType),
        len: i32,
        default_value: Array<f32>,
        hard: (f32, f32),
        ui: (Str, Str),
        soft: (f32, f32),
        step: f64,
    ) -> PropId {
        let prop = self.def_property(cont, identifier, PROP_FLOAT, subtype);
        if len != 0 {
            self.def_property_array(prop, len);
        }
        if !default_value.is_empty() {
            self.def_property_float_array_default(prop, default_value);
        }
        self.def_float_ui(prop, hard, ui, soft, step);
        prop
    }

    /// `RNA_def_float_matrix`.
    pub fn def_float_matrix(
        &mut self,
        cont: impl Into<Cont>,
        identifier: impl Into<Str>,
        rows: i32,
        columns: i32,
        default_value: impl Into<Array<f32>>,
        hardmin: f32,
        hardmax: f32,
        ui_name: impl Into<Str>,
        ui_description: impl Into<Str>,
        softmin: f32,
        softmax: f32,
    ) -> PropId {
        let default_value = default_value.into();
        let prop = self.def_property(cont, identifier, PROP_FLOAT, PROP_MATRIX);
        self.def_property_multi_array(prop, 2, &[rows, columns]);
        if !default_value.is_empty() {
            self.def_property_float_array_default(prop, default_value);
        }
        let ui = (ui_name.into(), ui_description.into());
        self.def_float_ui(prop, (hardmin, hardmax), ui, (softmin, softmax), 1.0);
        prop
    }

    /// `RNA_def_pointer`.
    pub fn def_pointer(
        &mut self,
        cont: impl Into<Cont>,
        identifier: impl Into<Str>,
        type_: &'static str,
        ui_name: impl Into<Str>,
        ui_description: impl Into<Str>,
    ) -> PropId {
        let prop = self.def_property(cont, identifier, PROP_POINTER, PROP_NONE);
        self.def_property_struct_type(prop, type_);
        self.def_property_ui_text(prop, ui_name, ui_description);
        prop
    }

    /// `RNA_def_pointer_runtime`.
    pub fn def_pointer_runtime(
        &mut self,
        cont: impl Into<Cont>,
        identifier: impl Into<Str>,
        type_: StructId,
        ui_name: impl Into<Str>,
        ui_description: impl Into<Str>,
    ) -> PropId {
        let prop = self.def_property(cont, identifier, PROP_POINTER, PROP_NONE);
        self.def_property_struct_runtime(prop, type_);
        if self.struct_is_id(type_) {
            self.def_property_flag(prop, PROP_EDITABLE);
        }
        self.def_property_ui_text(prop, ui_name, ui_description);
        prop
    }

    /// `RNA_def_collection`.
    pub fn def_collection(
        &mut self,
        cont: impl Into<Cont>,
        identifier: impl Into<Str>,
        type_: &'static str,
        ui_name: impl Into<Str>,
        ui_description: impl Into<Str>,
    ) -> PropId {
        let prop = self.def_property(cont, identifier, PROP_COLLECTION, PROP_NONE);
        self.def_property_struct_type(prop, type_);
        self.def_property_ui_text(prop, ui_name, ui_description);
        prop
    }

    /// `RNA_def_collection_runtime`.
    pub fn def_collection_runtime(
        &mut self,
        cont: impl Into<Cont>,
        identifier: impl Into<Str>,
        type_: StructId,
        ui_name: impl Into<Str>,
        ui_description: impl Into<Str>,
    ) -> PropId {
        let prop = self.def_property(cont, identifier, PROP_COLLECTION, PROP_NONE);
        self.def_property_struct_runtime(prop, type_);
        self.def_property_ui_text(prop, ui_name, ui_description);
        prop
    }

    /// `RNA_def_function`: a function of a struct, with the original's C++ name for `call`
    /// (`None` for functions Python classes define).
    pub fn def_function(&mut self, srna: StructId, identifier: &'static str, call: Option<&'static str>) -> FuncId {
        if self.srna(srna).functions.iter().any(|&f| self.func(f).identifier == identifier) {
            self.error(format!("{}.{identifier} already defined.", self.srna(srna).identifier));
        }
        self.def_function_(srna, Cow::Borrowed(identifier), call)
    }

    /// `RNA_def_function_runtime`, for the functions of Python classes.
    pub fn def_function_runtime(&mut self, srna: StructId, identifier: impl Into<Str>) -> FuncId {
        let func = self.def_function_(srna, identifier.into(), None);
        self.def_function_flag(func, FUNC_RUNTIME);
        func
    }

    fn def_function_(&mut self, srna: StructId, identifier: Str, call: Option<&'static str>) -> FuncId {
        if let Err(e) = validate_identifier(&identifier, false, true) {
            self.error(format!("function identifier \"{identifier}\" - {e}"));
        }
        let id = FuncId(self.funcs.len() as u32);
        self.funcs.push(FunctionRna {
            description: identifier.clone(),
            identifier,
            call: cb(call),
            srna: Some(srna),
            ..FunctionRna::default()
        });
        self.srna_mut(srna).functions.push(id);
        id
    }

    /// `RNA_def_function_return`.
    pub fn def_function_return(&mut self, func: FuncId, ret: PropId) {
        let p = self.prop(ret);
        if p.flag & PROP_DYNAMIC != 0 || p.arraydimension != 0 {
            let text = format!(
                "\"{}.{}\", dynamic values and arrays are not allowed as strict returns, \
                 use RNA_def_function_output instead.",
                self.func(func).identifier,
                p.identifier
            );
            return self.error(text);
        }
        self.func_mut(func).c_ret = Some(ret);
        self.def_function_output(func, ret);
    }

    /// `RNA_def_function_output`.
    pub fn def_function_output(&mut self, _func: FuncId, ret: PropId) {
        self.prop_mut(ret).flag_parameter |= PARM_OUTPUT;
    }

    pub fn def_function_flag(&mut self, func: FuncId, flag: FunctionFlag) {
        self.func_mut(func).flag |= flag;
    }

    pub fn def_function_ui_description(&mut self, func: FuncId, description: impl Into<Str>) {
        self.func_mut(func).description = description.into();
    }
}

/// The short forms for floats: one number, or an array of them.
macro_rules! float_forms {
    ($($(#[$doc:meta])* $name:ident => $subtype:expr;)*) => {
        impl BlenderRna {
            $(
                $(#[$doc])*
                pub fn $name(
                    &mut self,
                    cont: impl Into<Cont>,
                    identifier: impl Into<Str>,
                    default_value: f32,
                    hardmin: f32,
                    hardmax: f32,
                    ui_name: impl Into<Str>,
                    ui_description: impl Into<Str>,
                    softmin: f32,
                    softmax: f32,
                ) -> PropId {
                    let what = (cont.into(), identifier.into(), $subtype);
                    let ui = (ui_name.into(), ui_description.into());
                    self.def_float_(what, default_value, (hardmin, hardmax), ui, (softmin, softmax))
                }
            )*
        }
    };
}

macro_rules! float_array_forms {
    ($($(#[$doc:meta])* $name:ident => ($len:ident) $subtype:expr, $step:expr, $after:expr;)*) => {
        impl BlenderRna {
            $(
                $(#[$doc])*
                pub fn $name(
                    &mut self,
                    cont: impl Into<Cont>,
                    identifier: impl Into<Str>,
                    $len: i32,
                    default_value: impl Into<Array<f32>>,
                    hardmin: f32,
                    hardmax: f32,
                    ui_name: impl Into<Str>,
                    ui_description: impl Into<Str>,
                    softmin: f32,
                    softmax: f32,
                ) -> PropId {
                    let what = (cont.into(), identifier.into(), $subtype);
                    let ui = (ui_name.into(), ui_description.into());
                    let soft = (softmin, softmax);
                    let prop = self.def_floats(what, $len, default_value.into(), (hardmin, hardmax), ui, soft, $step);
                    let after: Option<(PropertySubType, i32)> = $after;
                    if let Some((subtype, precision)) = after {
                        self.prop_mut(prop).subtype = subtype;
                        self.def_property_ui_range(prop, f64::from(softmin), f64::from(softmax), 1.0, precision);
                    }
                    prop
                }
            )*
        }
    };
}

float_forms! {
    /// `RNA_def_float`.
    def_float => PROP_NONE;
    /// `RNA_def_float_percentage`.
    def_float_percentage => PROP_PERCENTAGE;
    /// `RNA_def_float_factor`.
    def_float_factor => PROP_FACTOR;
}

impl BlenderRna {
    /// `RNA_def_float_distance`.
    pub fn def_float_distance(
        &mut self,
        cont: impl Into<Cont>,
        identifier: impl Into<Str>,
        default_value: f32,
        hardmin: f32,
        hardmax: f32,
        ui_name: impl Into<Str>,
        ui_description: impl Into<Str>,
        softmin: f32,
        softmax: f32,
    ) -> PropId {
        let ui = (ui_name.into(), ui_description.into());
        let prop = self.def_float(cont, identifier, default_value, hardmin, hardmax, ui.0, ui.1, softmin, softmax);
        self.def_property_subtype(prop, PROP_DISTANCE);
        prop
    }
}

float_array_forms! {
    /// `RNA_def_float_vector`.
    def_float_vector => (len) PROP_XYZ, 1.0, None;
    /// `RNA_def_float_vector_xyz`.
    def_float_vector_xyz => (len) PROP_XYZ, 1.0, Some((PROP_XYZ_LENGTH, 3));
    /// `RNA_def_float_color`.
    def_float_color => (len) PROP_COLOR, 1.0, None;
    /// `RNA_def_float_translation`.
    def_float_translation => (len) PROP_XYZ, 1.0, Some((PROP_TRANSLATION, crate::RNA_TRANSLATION_PREC_DEFAULT));
    /// `RNA_def_float_rotation`.
    def_float_rotation => (len) if len >= 3 { PROP_EULER } else { PROP_ANGLE }, 10.0, None;
    /// `RNA_def_float_array`.
    def_float_array => (len) PROP_NONE, 1.0, None;
}
