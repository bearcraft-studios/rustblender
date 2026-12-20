// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_define.cc (v5.3.1): structs, properties, their
// looks, limits and defaults. DNA members are in define_sdna.rs, callbacks in define_funcs.rs,
// the short forms and functions in define_short.rs.

//! Defining structs and their properties (`RNA_def_*`), as methods of [`BlenderRna`].
//!
//! Until [`BlenderRna::finish`] the definitions are the program's own (what the original's
//! `makesrna` runs while it is built); after it, they are added while the program runs, by Python.
//! Mistakes the original stops its build for are kept in `def.errors`.

use crate::callbacks::cb;
use crate::dna_info::DnaInfo;
use crate::internal_types::{
    BlenderRna, CollectionPropertyRna, Cont, EnumPropertyRna, PointerPropertyRna, PropId, PropertyKind, PropertyRna,
    StringPropertyRna, StructId, StructRna,
};
use crate::types::*;
use std::borrow::Cow;

/// The translation context of everything without one of its own.
pub const BLT_I18NCONTEXT_DEFAULT_BPYRNA: &str = "*";
/// `ICON_DOT`, the icon of structs without one of their own.
pub const ICON_DOT: i32 = 69;

/// The size of a DNA number and, for whole numbers, its limits (`rna_dnatype_primitive_info`).
pub(crate) fn dnatype_primitive_info(dnatype: &str) -> (usize, Option<(i32, i32)>) {
    match dnatype {
        "int8_t" => (1, Some((i32::from(i8::MIN), i32::from(i8::MAX)))),
        // The original is compiled with unsigned `char`s (`/J`, `-funsigned-char`).
        "char" | "uchar" | "uint8_t" => (1, Some((0, i32::from(u8::MAX)))),
        "short" => (2, Some((i32::from(i16::MIN), i32::from(i16::MAX)))),
        "ushort" => (2, Some((0, i32::from(u16::MAX)))),
        "int" => (4, Some((i32::MIN, i32::MAX))),
        "float" => (4, None),
        "int64_t" | "uint64_t" | "double" => (8, None),
        _ => (0, None),
    }
}

const PYTHON_KEYWORDS: &[&str] = &[
    "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif", "else", "except",
    "finally", "for", "from", "global", "if", "import", "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise",
    "return", "try", "while", "with", "yield",
];
const PYTHON_KEYWORDS_PROPERTIES: &[&str] = &["keys", "values", "items", "get"];

/// `RNA_validate_identifier`. `definition`: for the program's own definitions, whose property
/// names must be lower case.
pub fn validate_identifier(identifier: &str, is_property: bool, definition: bool) -> Result<(), &'static str> {
    let first = identifier.bytes().next().unwrap_or(0);
    if !first.is_ascii_alphabetic() && first != b'_' {
        return Err("first character failed isalpha() check");
    }
    for c in identifier.bytes() {
        if definition && is_property && c.is_ascii_uppercase() {
            return Err("property names must contain lower case characters only");
        }
        if c == b' ' {
            return Err("spaces are not okay in identifier names");
        }
        if c != b'_' && !c.is_ascii_alphanumeric() {
            return Err("one of the characters failed an isalnum() check and is not an underscore");
        }
    }
    if PYTHON_KEYWORDS.contains(&identifier) || (is_property && PYTHON_KEYWORDS_PROPERTIES.contains(&identifier)) {
        return Err("this keyword is reserved by Python");
    }
    Ok(())
}

/// `RNA_identifier_sanitize`: the nearest identifier [`validate_identifier`] accepts.
#[must_use]
pub fn identifier_sanitize(identifier: &str, is_property: bool) -> String {
    let mut out: Vec<u8> = identifier
        .bytes()
        .enumerate()
        .map(|(i, c)| {
            let bad = if i == 0 { !c.is_ascii_alphabetic() } else { !c.is_ascii_alphanumeric() };
            if bad && c != b'_' { b'_' } else { c }
        })
        .collect();
    let reserved = PYTHON_KEYWORDS.iter().any(|k| k.as_bytes() == out)
        || (is_property && PYTHON_KEYWORDS_PROPERTIES.iter().any(|k| k.as_bytes() == out));
    if reserved && let Some(last) = out.last_mut() {
        *last = b'_';
    }
    String::from_utf8(out).unwrap_or_default()
}

impl BlenderRna {
    pub(crate) fn error(&mut self, message: String) {
        self.def.errors.push(message);
    }

    /// `"Struct.property", message`.
    pub(crate) fn prop_error(&mut self, prop: PropId, message: &str) {
        let name = &self.srna(self.def.laststruct).identifier;
        let text = format!("\"{name}.{}\", {message}", self.prop(prop).identifier);
        self.error(text);
    }

    /// `RNA_def_struct`.
    pub fn def_struct(&mut self, identifier: &'static str, from: Option<&str>) -> StructId {
        let srnafrom = from.and_then(|f| self.struct_find(f));
        if let (Some(from), None) = (from, srnafrom) {
            self.error(format!("struct {from} not found to define {identifier}."));
        }
        self.def_struct_ptr(Cow::Borrowed(identifier), srnafrom)
    }

    /// `RNA_def_struct_ptr`.
    pub fn def_struct_ptr(&mut self, identifier: Str, srnafrom: Option<StructId>) -> StructId {
        let preprocess = self.def.preprocess;
        if preprocess && let Err(e) = validate_identifier(&identifier, false, true) {
            self.error(format!("struct identifier \"{identifier}\" error - {e}"));
        }
        let mut srna = StructRna {
            name: identifier.clone(),
            identifier,
            translation_context: Cow::Borrowed(BLT_I18NCONTEXT_DEFAULT_BPYRNA),
            icon: ICON_DOT,
            flag: STRUCT_UNDO,
            ..StructRna::default()
        };
        if let Some(from) = srnafrom {
            let f = self.srna(from);
            srna.flag = f.flag;
            srna.prop_tag_defines = f.prop_tag_defines;
            srna.icon = f.icon;
            srna.nested = f.nested;
            srna.refine = f.refine;
            srna.path = f.path;
            srna.reg = f.reg;
            srna.unreg = f.unreg;
            srna.instance = f.instance;
            srna.idproperties = f.idproperties;
            srna.system_idproperties = f.system_idproperties;
            srna.base = srnafrom;
            srna.nameproperty = f.nameproperty;
            srna.iteratorproperty = f.iteratorproperty;
            srna.dnafromname = f.dnaname.clone();
            if !preprocess {
                srna.flag &= !STRUCT_PUBLIC_NAMESPACE;
                if f.flag & STRUCT_PUBLIC_NAMESPACE_INHERIT != 0 {
                    srna.flag |= STRUCT_PUBLIC_NAMESPACE;
                }
            }
        }
        if preprocess {
            srna.flag |= STRUCT_PUBLIC_NAMESPACE;
            srna.dnaname = srna.identifier.clone();
        } else {
            srna.flag |= STRUCT_RUNTIME;
        }
        let id = StructId(self.structs.len() as u32);
        if srna.flag & STRUCT_PUBLIC_NAMESPACE != 0 && !srna.identifier.is_empty() {
            self.structs_map.entry(srna.identifier.clone()).or_insert(id);
        }
        self.structs.push(srna);
        self.def.laststruct = id;
        if srnafrom.is_none() {
            self.def_builtin_properties(id);
        }
        id
    }

    /// The properties every struct has: the list of its properties and its type.
    fn def_builtin_properties(&mut self, srna: StructId) {
        let prop = self.def_property(srna, "rna_properties", PROP_COLLECTION, PROP_NONE);
        self.prop_mut(prop).flag_internal |= PROP_INTERN_BUILTIN;
        self.lookup_remove(srna, prop);
        self.def_property_ui_text(prop, "Properties", "RNA property collection");
        self.def_property_struct_type(prop, "Property");
        self.def_property_collection_funcs(
            prop,
            Some("rna_builtin_properties_begin"),
            Some("rna_builtin_properties_next"),
            Some("rna_iterator_listbase_end"),
            Some("rna_builtin_properties_get"),
            None,
            None,
            Some("rna_builtin_properties_lookup_string"),
            None,
        );
        let prop = self.def_property(srna, "rna_type", PROP_POINTER, PROP_NONE);
        self.def_property_flag(prop, PROP_HIDDEN);
        self.prop_mut(prop).flag_internal |= PROP_INTERN_RNA_DEFINITION;
        self.def_property_ui_text(prop, "RNA", "RNA type definition");
        self.def_property_struct_type(prop, "Struct");
        self.def_property_pointer_funcs(prop, Some("rna_builtin_type_get"), None, None, None);
    }

    /// `RNA_def_struct_sdna`.
    pub fn def_struct_sdna(&mut self, srna: StructId, structname: &'static str) {
        self.srna_mut(srna).dnaname = Cow::Borrowed(structname);
    }

    /// `RNA_def_struct_sdna_from`.
    pub fn def_struct_sdna_from(&mut self, srna: StructId, structname: &'static str, propname: Option<&'static str>) {
        if self.srna(srna).dnaname.is_empty() {
            return self.error(format!("{structname} base struct must know DNA already."));
        }
        if DnaInfo::get().and_then(|d| d.struct_index(structname)).is_none() {
            if !self.def.silent {
                self.error(format!("{structname} not found."));
            }
            return;
        }
        let s = self.srna_mut(srna);
        if let Some(p) = propname {
            s.dnafromprop = Cow::Borrowed(p);
        }
        s.dnaname = Cow::Borrowed(structname);
    }

    /// `RNA_def_struct_name_property`.
    pub fn def_struct_name_property(&mut self, srna: StructId, prop: PropId) {
        if self.prop(prop).type_ != PROP_STRING {
            self.prop_error(prop, "must be a string property.");
        } else if self.srna(srna).nameproperty.is_some() {
            self.prop_error(prop, "name property is already set.");
        } else {
            self.srna_mut(srna).nameproperty = Some(prop);
        }
    }

    /// `RNA_def_struct_name_property` with `allow_replace`.
    pub fn def_struct_name_property_replace(&mut self, srna: StructId, prop: PropId) {
        self.srna_mut(srna).nameproperty = Some(prop);
    }

    /// `RNA_def_struct_nested`.
    pub fn def_struct_nested(&mut self, srna: StructId, structname: &str) {
        let from = self.struct_find(structname);
        if from.is_none() {
            self.error(format!("struct {structname} not found for {}.", self.srna(srna).identifier));
        }
        self.srna_mut(srna).nested = from;
    }

    pub fn def_struct_flag(&mut self, srna: StructId, flag: StructFlag) {
        self.srna_mut(srna).flag |= flag;
    }

    pub fn def_struct_clear_flag(&mut self, srna: StructId, flag: StructFlag) {
        self.srna_mut(srna).flag &= !flag;
    }

    pub fn def_struct_property_tags(&mut self, srna: StructId, prop_tag_defines: &'static [EnumPropertyItem]) {
        self.srna_mut(srna).prop_tag_defines = Some(prop_tag_defines);
    }

    pub fn def_struct_ui_text(&mut self, srna: StructId, name: &'static str, description: &'static str) {
        let s = self.srna_mut(srna);
        s.name = Cow::Borrowed(name);
        s.description = Cow::Borrowed(description);
    }

    pub fn def_struct_ui_icon(&mut self, srna: StructId, icon: i32) {
        self.srna_mut(srna).icon = icon;
    }

    /// `RNA_def_struct_translation_context`; `None` is the default context.
    pub fn def_struct_translation_context(&mut self, srna: StructId, context: Option<&'static str>) {
        self.srna_mut(srna).translation_context = Cow::Borrowed(context.unwrap_or(BLT_I18NCONTEXT_DEFAULT_BPYRNA));
    }

    /// `RNA_define_verify_sdna`: off for structs that aren't in DNA.
    pub fn define_verify_sdna(&mut self, verify: bool) {
        self.def.verify = verify;
    }

    /// `RNA_define_lib_overridable`.
    pub fn define_lib_overridable(&mut self, make_overridable: bool) {
        self.def.make_overridable = make_overridable;
    }

    /// `RNA_define_animate_sdna`.
    pub fn define_animate_sdna(&mut self, animate: bool) {
        self.def.animate = animate;
    }

    /// `RNA_define_fallback_property_update`.
    pub fn define_fallback_property_update(&mut self, noteflag: i32, updatefunc: Option<&'static str>) {
        self.def.fallback_update = (noteflag, updatefunc);
    }

    /// `RNA_def_property`.
    pub fn def_property(
        &mut self,
        cont: impl Into<Cont>,
        identifier: impl Into<Str>,
        type_: PropertyType,
        subtype: PropertySubType,
    ) -> PropId {
        self.def_property_(cont.into(), identifier.into(), type_, subtype)
    }

    fn def_property_(&mut self, cont: Cont, identifier: Str, type_: PropertyType, subtype: PropertySubType) -> PropId {
        let preprocess = self.def.preprocess;
        if let Err(e) = validate_identifier(&identifier, true, preprocess) {
            self.error(format!("property identifier \"{}.{identifier}\" - {e}", self.cont_identifier(cont)));
        }
        if preprocess {
            let duplicate = match cont {
                Cont::Struct(s) => self.struct_find_property_no_base(s, &identifier).is_some(),
                Cont::Func(f) => self.func(f).properties.iter().any(|&p| self.prop(p).identifier == identifier),
            };
            if duplicate {
                self.error(format!("duplicate identifier \"{}.{identifier}\"", self.cont_identifier(cont)));
            }
            let bad = match type_ {
                PROP_BOOLEAN => subtype & !PROP_LAYER_MEMBER != PROP_NONE,
                PROP_INT => subtype == PROP_DISTANCE,
                _ => false,
            };
            if bad {
                self.error(format!("subtype does not apply to \"{}.{identifier}\"", self.cont_identifier(cont)));
            }
        }
        let mut p = PropertyRna::new(identifier, type_, subtype, cont);
        match &mut p.kind {
            PropertyKind::Int(i) => {
                i.hardmin = if subtype == PROP_UNSIGNED { 0 } else { i32::MIN };
                i.hardmax = i32::MAX;
                i.softmin = if subtype == PROP_UNSIGNED { 0 } else { -10000 };
                i.softmax = 10000;
                i.step = 1;
            }
            PropertyKind::Float(f) => {
                (f.hardmin, f.hardmax) = (if subtype == PROP_UNSIGNED { 0.0 } else { -f32::MAX }, f32::MAX);
                (f.softmin, f.softmax) = match subtype {
                    PROP_COLOR | PROP_COLOR_GAMMA => {
                        f.hardmin = 0.0;
                        (0.0, 1.0)
                    }
                    PROP_FACTOR => {
                        (f.hardmin, f.hardmax) = (0.0, 1.0);
                        (0.0, 1.0)
                    }
                    PROP_UNSIGNED => (0.0, 10000.0),
                    _ => (-10000.0, 10000.0),
                };
                f.step = 10.0;
                f.precision = 3;
            }
            PropertyKind::String(_) => p.flag |= PROP_NEVER_NULL,
            PropertyKind::Pointer(_) => p.flag |= PROP_THICK_WRAP,
            _ => {}
        }
        if !matches!(type_, PROP_COLLECTION | PROP_POINTER) {
            p.flag |= PROP_EDITABLE;
            if type_ != PROP_STRING && (!preprocess || self.def.animate) {
                p.flag |= PROP_ANIMATABLE;
            }
        }
        if preprocess {
            if self.def.make_overridable {
                p.flag_override |= PROPOVERRIDE_OVERRIDABLE_LIBRARY;
            }
            if self.srna(self.def.laststruct).flag & STRUCT_RNA_DEFINITION != 0 {
                p.flag_internal |= PROP_INTERN_RNA_DEFINITION;
            }
        } else {
            p.flag |= PROP_IDPROPERTY;
            p.flag_internal |= PROP_INTERN_RUNTIME;
        }
        let id = PropId(self.props.len() as u32);
        self.props.push(p);
        match cont {
            Cont::Struct(s) => {
                self.srna_mut(s).properties.push(id);
                self.lookup_add(s, id);
            }
            Cont::Func(f) => self.func_mut(f).properties.push(id),
        }
        if preprocess {
            self.def_property_sdna_by_name(id);
            let (noteflag, func) = self.def.fallback_update;
            self.def_property_update(id, noteflag, func);
        }
        id
    }

    /// `RNA_def_property_flag`.
    pub fn def_property_flag(&mut self, prop: PropId, flag: PropertyFlag) {
        let p = self.prop(prop);
        if flag & PROP_ENUM_FLAG != 0
            && p.flag & PROP_ENUM_FLAG == 0
            && matches!(&p.kind, PropertyKind::Enum(e) if e.item.is_some())
        {
            self.prop_error(prop, "PROP_ENUM_FLAG must be set before setting items");
        }
        let p = self.prop_mut(prop);
        p.flag |= flag;
        if flag & PROP_ID_REFCOUNT != 0 {
            p.flag_internal |= PROP_INTERN_PTR_ID_REFCOUNT_FORCED;
        }
    }

    /// `RNA_def_property_flag_hide_from_ui_workaround`.
    pub fn def_property_flag_hide_from_ui_workaround(&mut self, prop: PropId) {
        self.def_property_flag(prop, PROP_HIDDEN);
    }

    /// `RNA_def_property_clear_flag`.
    pub fn def_property_clear_flag(&mut self, prop: PropId, flag: PropertyFlag) {
        let p = self.prop_mut(prop);
        p.flag &= !flag;
        if flag & PROP_PTR_NO_OWNERSHIP != 0 {
            p.flag_internal |= PROP_INTERN_PTR_OWNERSHIP_FORCED;
        }
        if flag & PROP_ID_REFCOUNT != 0 {
            p.flag_internal |= PROP_INTERN_PTR_ID_REFCOUNT_FORCED;
        }
    }

    pub fn def_property_override_flag(&mut self, prop: PropId, flag: PropertyOverrideFlag) {
        self.prop_mut(prop).flag_override |= flag;
    }

    pub fn def_property_override_clear_flag(&mut self, prop: PropId, flag: PropertyOverrideFlag) {
        self.prop_mut(prop).flag_override &= !flag;
    }

    pub fn def_property_tags(&mut self, prop: PropId, tags: i32) {
        self.prop_mut(prop).tags |= tags as i16;
    }

    pub fn def_parameter_flags(&mut self, prop: PropId, flag: PropertyFlag, flag_parameter: ParameterFlag) {
        let p = self.prop_mut(prop);
        p.flag |= flag;
        p.flag_parameter |= flag_parameter;
    }

    pub fn def_parameter_clear_flags(&mut self, prop: PropId, flag: PropertyFlag, flag_parameter: ParameterFlag) {
        let p = self.prop_mut(prop);
        p.flag &= !flag;
        p.flag_parameter &= !flag_parameter;
    }

    pub fn def_property_path_template_type(&mut self, prop: PropId, path_template_type: PropertyPathTemplateType) {
        self.prop_mut(prop).path_template_type = path_template_type;
    }

    pub fn def_property_subtype(&mut self, prop: PropId, subtype: PropertySubType) {
        self.prop_mut(prop).subtype = subtype;
    }

    /// `RNA_def_property_array`.
    pub fn def_property_array(&mut self, prop: PropId, length: i32) {
        if length < 0 {
            return self.prop_error(prop, "array length must be zero of greater.");
        }
        if length > RNA_MAX_ARRAY_LENGTH {
            return self.prop_error(prop, "array length must be smaller than 64.");
        }
        let p = self.prop(prop);
        if p.arraydimension > 1 {
            return self.prop_error(prop, "array dimensions has been set but would be overwritten as 1.");
        }
        let bits = p.type_ == PROP_BOOLEAN && p.def.booleanbit != 0 && p.def.dnaarraylength < length;
        if bits && self.def.preprocess && self.def.verify {
            return self.prop_error(prop, "cannot define a bitflags boolean array wrapping a scalar DNA member.");
        }
        if !matches!(p.type_, PROP_BOOLEAN | PROP_INT | PROP_FLOAT) {
            return self.prop_error(prop, "only boolean/int/float can be array.");
        }
        let p = self.prop_mut(prop);
        p.set_array(length as u32);
    }

    /// `RNA_def_property_multi_array`. Without lengths the array's size is only known later.
    pub fn def_property_multi_array(&mut self, prop: PropId, dimension: i32, length: &[i32]) {
        let d = dimension as usize;
        if !(1..=RNA_MAX_ARRAY_DIMENSION).contains(&d) {
            return self.prop_error(prop, "array dimension must be between 1 and 3.");
        }
        if !matches!(self.prop(prop).type_, PROP_BOOLEAN | PROP_INT | PROP_FLOAT) {
            self.prop_error(prop, "only boolean/int/float can be array.");
        }
        let p = self.prop_mut(prop);
        p.arraydimension = dimension as u32;
        if length.is_empty() {
            p.arraylength = [0; RNA_MAX_ARRAY_DIMENSION];
            p.totarraylength = 0;
        } else {
            for (a, &l) in p.arraylength.iter_mut().zip(length.iter().take(d)) {
                *a = l as u32;
            }
            p.totarraylength = p.arraylength.iter().take(d).product();
        }
    }

    pub fn def_property_ui_text(&mut self, prop: PropId, name: impl Into<Str>, description: impl Into<Str>) {
        let p = self.prop_mut(prop);
        p.name = name.into();
        p.description = description.into();
    }

    pub fn def_property_deprecated(&mut self, prop: PropId, note: &'static str, version: i32, removal_version: i32) {
        self.prop_mut(prop).deprecated =
            Some(DeprecatedRna { note, version: version as i16, removal_version: removal_version as i16 });
    }

    /// `RNA_def_property_ui_icon`: `consecutive` for an icon per value, negative for the pair
    /// the other way round.
    pub fn def_property_ui_icon(&mut self, prop: PropId, icon: i32, consecutive: i32) {
        self.prop_mut(prop).icon = icon;
        if consecutive != 0 {
            self.def_property_flag(prop, PROP_ICONS_CONSECUTIVE);
        }
        if consecutive < 0 {
            self.def_property_flag(prop, PROP_ICONS_REVERSE);
        }
    }

    /// `RNA_def_property_ui_range`.
    pub fn def_property_ui_range(&mut self, prop: PropId, min: f64, max: f64, step: f64, precision: i32) {
        match &mut self.prop_mut(prop).kind {
            PropertyKind::Int(i) => (i.softmin, i.softmax, i.step) = (min as i32, max as i32, step as i32),
            PropertyKind::Float(f) => {
                (f.softmin, f.softmax, f.step, f.precision) = (min as f32, max as f32, step as f32, precision);
            }
            _ => self.prop_error(prop, "invalid type for ui range."),
        }
    }

    pub fn def_property_ui_scale_type(&mut self, prop: PropId, ui_scale_type: PropertyScaleType) {
        match &mut self.prop_mut(prop).kind {
            PropertyKind::Int(i) => i.ui_scale_type = ui_scale_type,
            PropertyKind::Float(f) => f.ui_scale_type = ui_scale_type,
            _ => self.prop_error(prop, "invalid type for scale."),
        }
    }

    /// `RNA_def_property_range`: the hard limits; the soft ones become the same.
    pub fn def_property_range(&mut self, prop: PropId, min: f64, max: f64) {
        match &mut self.prop_mut(prop).kind {
            PropertyKind::Int(i) => {
                (i.hardmin, i.hardmax) = (min as i32, max as i32);
                (i.softmin, i.softmax) = (i.hardmin, i.hardmax);
            }
            PropertyKind::Float(f) => {
                (f.hardmin, f.hardmax) = (min as f32, max as f32);
                (f.softmin, f.softmax) = (f.hardmin, f.hardmax);
            }
            _ => self.prop_error(prop, "invalid type for range."),
        }
    }

    /// `RNA_def_property_struct_type`: by name; the struct may be defined later.
    pub fn def_property_struct_type(&mut self, prop: PropId, type_: &'static str) {
        let found = if self.def.preprocess { None } else { self.struct_find(type_) };
        match &mut self.prop_mut(prop).kind {
            PropertyKind::Pointer(p) => (p.pointer_type_name, p.pointer_type) = (Some(type_), found),
            PropertyKind::Collection(c) => (c.item_type_name, c.item_type) = (Some(type_), found),
            _ => self.prop_error(prop, "invalid type for struct type."),
        }
    }

    /// `RNA_def_property_struct_runtime`.
    pub fn def_property_struct_runtime(&mut self, prop: PropId, type_: StructId) {
        let type_flag = self.srna(type_).flag;
        let is_id = type_flag & STRUCT_ID != 0;
        let cont = self.prop(prop).cont;
        let no_ids = matches!(cont, Cont::Struct(s) if self.srna(s).flag & STRUCT_NO_DATABLOCK_IDPROPERTIES != 0);
        let p = self.prop_mut(prop);
        match &mut p.kind {
            PropertyKind::Pointer(k) => {
                k.pointer_type = Some(type_);
                if p.flag_internal & PROP_INTERN_PTR_ID_REFCOUNT_FORCED == 0 && type_flag & STRUCT_ID_REFCOUNT != 0 {
                    p.flag |= PROP_ID_REFCOUNT;
                }
                if no_ids && is_id {
                    return self.prop_error(prop, "this struct type does not accept ID pointer properties.");
                }
            }
            PropertyKind::Collection(c) => c.item_type = Some(type_),
            _ => return self.prop_error(prop, "invalid type for struct type."),
        }
        if is_id {
            self.def_property_flag(prop, PROP_PTR_NO_OWNERSHIP);
        }
    }

    pub(crate) fn enum_mut(&mut self, prop: PropId) -> Option<&mut EnumPropertyRna> {
        if self.prop(prop).type_ != PROP_ENUM {
            self.prop_error(prop, "type is not enum.");
        }
        if let PropertyKind::Enum(e) = &mut self.prop_mut(prop).kind { Some(e) } else { None }
    }

    pub(crate) fn string_mut(&mut self, prop: PropId) -> Option<&mut StringPropertyRna> {
        if self.prop(prop).type_ != PROP_STRING {
            self.prop_error(prop, "type is not string.");
        }
        if let PropertyKind::String(s) = &mut self.prop_mut(prop).kind { Some(s) } else { None }
    }

    pub(crate) fn pointer_mut(&mut self, prop: PropId) -> Option<&mut PointerPropertyRna> {
        if self.prop(prop).type_ != PROP_POINTER {
            self.prop_error(prop, "type is not pointer.");
        }
        if let PropertyKind::Pointer(s) = &mut self.prop_mut(prop).kind { Some(s) } else { None }
    }

    pub(crate) fn collection_mut(&mut self, prop: PropId) -> Option<&mut CollectionPropertyRna> {
        if self.prop(prop).type_ != PROP_COLLECTION {
            self.prop_error(prop, "type is not collection.");
        }
        if let PropertyKind::Collection(s) = &mut self.prop_mut(prop).kind { Some(s) } else { None }
    }

    pub fn def_property_enum_native_type(&mut self, prop: PropId, native_enum_type: &'static str) {
        if let Some(e) = self.enum_mut(prop) {
            e.native_enum_type = Some(Cow::Borrowed(native_enum_type));
        }
    }

    /// `RNA_def_property_enum_items`.
    pub fn def_property_enum_items(&mut self, prop: PropId, items: impl Into<Cow<'static, [EnumPropertyItem]>>) {
        self.def_property_enum_items_(prop, items.into());
    }

    fn def_property_enum_items_(&mut self, prop: PropId, items: Cow<'static, [EnumPropertyItem]>) {
        let p = self.prop(prop);
        let is_flag = p.flag & PROP_ENUM_FLAG != 0;
        if self.def.preprocess {
            let (size, limits) = dnatype_primitive_info(&p.def.dnatype);
            let is_array = p.def.dnaarraylength > 1;
            let fits = |v: i32| match (size, limits) {
                _ if is_array => true,
                (1, _) if is_flag => v as u32 & !0xff == 0,
                (2, _) if is_flag => v as u32 & !0xffff == 0,
                (1 | 2, Some((min, max))) => v >= min && v <= max,
                _ => true,
            };
            let mut named = items.iter().filter(|i| !i.identifier.is_empty());
            let space = named.clone().find(|i| i.identifier.contains(' ')).map(|i| i.identifier.clone());
            let big = named.find(|i| !fits(i.value)).map(|i| i.identifier.clone());
            if let Some(i) = space {
                self.prop_error(prop, &format!("enum identifiers must not contain spaces ({i})."));
            }
            if let Some(i) = big {
                self.prop_error(prop, &format!("enum value for '{i}' does not fit into its DNA member."));
            }
        }
        let Some(e) = self.enum_mut(prop) else { return };
        let mut named = items.iter().filter(|i| !i.identifier.is_empty());
        if is_flag {
            e.defaultvalue &= named.fold(0, |a, i| a | i.value);
        } else if !named.clone().any(|i| i.value == e.defaultvalue)
            && let Some(first) = named.next()
        {
            e.defaultvalue = first.value;
        }
        e.item = Some(items);
    }

    pub fn def_property_string_maxlength(&mut self, prop: PropId, maxlength: i32) {
        if let Some(s) = self.string_mut(prop) {
            s.maxlength = maxlength;
        }
    }

    pub fn def_property_boolean_default(&mut self, prop: PropId, value: bool) {
        match &mut self.prop_mut(prop).kind {
            PropertyKind::Bool(b) => b.defaultvalue = value,
            _ => self.prop_error(prop, "type is not boolean."),
        }
    }

    pub fn def_property_boolean_array_default(&mut self, prop: PropId, array: impl Into<Cow<'static, [bool]>>) {
        match &mut self.prop_mut(prop).kind {
            PropertyKind::Bool(b) => b.defaultarray = array.into(),
            _ => self.prop_error(prop, "type is not boolean."),
        }
    }

    pub fn def_property_int_default(&mut self, prop: PropId, value: i32) {
        match &mut self.prop_mut(prop).kind {
            PropertyKind::Int(b) => b.defaultvalue = value,
            _ => self.prop_error(prop, "type is not int."),
        }
    }

    pub fn def_property_int_array_default(&mut self, prop: PropId, array: impl Into<Cow<'static, [i32]>>) {
        match &mut self.prop_mut(prop).kind {
            PropertyKind::Int(b) => b.defaultarray = array.into(),
            _ => self.prop_error(prop, "type is not int."),
        }
    }

    pub fn def_property_float_default(&mut self, prop: PropId, value: f32) {
        match &mut self.prop_mut(prop).kind {
            PropertyKind::Float(b) => b.defaultvalue = value,
            _ => self.prop_error(prop, "type is not float."),
        }
    }

    pub fn def_property_float_array_default(&mut self, prop: PropId, array: impl Into<Cow<'static, [f32]>>) {
        match &mut self.prop_mut(prop).kind {
            PropertyKind::Float(b) => b.defaultarray = array.into(),
            _ => self.prop_error(prop, "type is not float."),
        }
    }

    pub fn def_property_string_default(&mut self, prop: PropId, value: impl Into<Str>) {
        let value = value.into();
        if value.is_empty() {
            return self.prop_error(prop, "empty string passed (don't call in this case).");
        }
        if let Some(s) = self.string_mut(prop) {
            s.defaultvalue = value;
        }
    }

    /// `RNA_def_property_enum_default`.
    pub fn def_property_enum_default(&mut self, prop: PropId, value: i32) {
        let is_flag = self.prop(prop).flag & PROP_ENUM_FLAG != 0;
        let Some(e) = self.enum_mut(prop) else { return };
        e.defaultvalue = value;
        let items = e.items();
        let mut named = items.iter().filter(|i| !i.identifier.is_empty());
        if is_flag {
            if value & !named.fold(0, |a, i| a | i.value) != 0 {
                self.prop_error(prop, "default includes unused bits.");
            }
        } else if !items.is_empty() && !named.any(|i| i.value == value) {
            match items.first().map(|i| i.value) {
                Some(first) if value == 0 => e.defaultvalue = first,
                _ => self.prop_error(prop, "default is not in items."),
            }
        }
    }

    /// `RNA_def_property_srna`: the type of the collection itself, with functions of its own.
    pub fn def_property_srna(&mut self, prop: PropId, type_: &'static str) {
        if let Err(e) = validate_identifier(type_, false, true) {
            return self.prop_error(prop, &format!("struct identifier \"{type_}\" error - {e}"));
        }
        self.prop_mut(prop).srna_name = Some(type_);
    }

    pub fn def_property_translation_context(&mut self, prop: PropId, context: Option<&'static str>) {
        self.prop_mut(prop).translation_context = Cow::Borrowed(context.unwrap_or(BLT_I18NCONTEXT_DEFAULT_BPYRNA));
    }

    /// `RNA_def_property_update_notifier`.
    pub fn def_property_update_notifier(&mut self, prop: PropId, noteflag: i32) {
        self.prop_mut(prop).noteflag = noteflag;
    }

    /// `RNA_def_property_update`: what to notify and call after a change.
    pub fn def_property_update(&mut self, prop: PropId, noteflag: i32, func: Option<&'static str>) {
        let p = self.prop_mut(prop);
        p.noteflag = noteflag;
        p.funcs.update = cb(func);
    }
}

impl PropertyRna {
    pub(crate) fn set_array(&mut self, length: u32) {
        if let Some(a) = self.arraylength.first_mut() {
            *a = length;
        }
        self.totarraylength = length;
        self.arraydimension = 1;
    }

    pub(crate) fn clear_array(&mut self) {
        self.arraydimension = 0;
        self.totarraylength = 0;
    }
}
