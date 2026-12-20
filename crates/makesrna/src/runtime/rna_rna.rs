// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_rna.cc (v5.3.1), the RNA_RUNTIME half up to the
// comparison of overrides.

//! RNA seen through RNA: the structs, properties, functions and enum items `bl_rna` gives.

use super::{gathered, items_get, items_next};
use rna::*;
use std::sync::Arc;

fn srna<'a>(r: &Rna<'a>, p: &PointerRna) -> Res<&'a StructRna> {
    if let Data::Struct(s) = p.data { Ok(r.brna.srna(s)) } else { Err(RnaError::NoData) }
}

fn prop<'a>(r: &Rna<'a>, p: &PointerRna) -> Res<&'a PropertyRna> {
    if let Data::Prop(s) = p.data { Ok(r.brna.prop(s)) } else { Err(RnaError::NoData) }
}

fn func<'a>(r: &Rna<'a>, p: &PointerRna) -> Res<&'a FunctionRna> {
    if let Data::Func(s) = p.data { Ok(r.brna.func(s)) } else { Err(RnaError::NoData) }
}

fn item(p: &PointerRna) -> Res<&EnumPropertyItem> {
    if let Data::EnumItem(i) = &p.data { Ok(i) } else { Err(RnaError::NoData) }
}

fn text(s: &str) -> Res<Vec<u8>> {
    Ok(s.as_bytes().to_vec())
}

/// A pointer to a definition, or null.
fn definition(r: &Rna, type_name: &str, data: Option<Data>) -> Res<PointerRna> {
    let Some(data) = data else { return Ok(PointerRna::default()) };
    r.pointer_create(None, r.brna.struct_find(type_name).ok_or(RnaError::WrongType)?, data)
}

/// The properties of a struct, those of its bases first; not the built-in list itself.
fn properties_of(r: &Rna, s: StructId) -> Res<Vec<PointerRna>> {
    r.brna
        .struct_properties(s)
        .into_iter()
        .filter(|&p| r.brna.prop(p).flag_internal & PROP_INTERN_BUILTIN == 0)
        .map(|p| definition(r, "Property", Some(Data::Prop(p))))
        .collect()
}

fn rna_struct_properties_begin(r: &Rna, iter: &mut CollectionPropertyIterator, ptr: &PointerRna) -> Res<()> {
    let Data::Struct(s) = ptr.data else { return Err(RnaError::NoData) };
    gathered(iter, properties_of(r, s)?);
    Ok(())
}

/// The properties of some data: those of its type, then the custom ones its type has no
/// definition for.
fn rna_builtin_properties_begin(r: &Rna, iter: &mut CollectionPropertyIterator, ptr: &PointerRna) -> Res<()> {
    gathered(iter, ptr.type_.map_or_else(|| Ok(Vec::new()), |t| properties_of(r, t))?);
    Ok(())
}

fn rna_builtin_properties_lookup_string(r: &Rna, ptr: &PointerRna, key: &str) -> Res<Option<PointerRna>> {
    match ptr.type_.and_then(|t| r.brna.struct_find_property(t, key)) {
        Some(p) => definition(r, "Property", Some(Data::Prop(p))).map(Some),
        None => Ok(None),
    }
}

fn rna_struct_functions_begin(r: &Rna, iter: &mut CollectionPropertyIterator, ptr: &PointerRna) -> Res<()> {
    let mut chain = Vec::new();
    let mut s = if let Data::Struct(s) = ptr.data { Some(s) } else { None };
    while let Some(id) = s {
        chain.push(id);
        s = r.brna.srna(id).base;
    }
    let functions = chain.iter().rev().flat_map(|&s| &r.brna.srna(s).functions);
    let shown = functions.filter(|&&f| r.brna.func(f).flag & FUNC_BUILTIN == 0);
    let items: Res<Vec<_>> = shown.map(|&f| definition(r, "Function", Some(Data::Func(f)))).collect();
    gathered(iter, items?);
    Ok(())
}

fn rna_function_parameters_begin(r: &Rna, iter: &mut CollectionPropertyIterator, ptr: &PointerRna) -> Res<()> {
    let p = &func(r, ptr)?.properties;
    let items: Res<Vec<_>> = p.iter().map(|&p| definition(r, "Property", Some(Data::Prop(p)))).collect();
    gathered(iter, items?);
    Ok(())
}

fn enum_items_begin(r: &Rna, iter: &mut CollectionPropertyIterator, i: &[EnumPropertyItem]) -> Res<()> {
    let one = |i: &EnumPropertyItem| definition(r, "EnumPropertyItem", Some(Data::EnumItem(Arc::new(i.clone()))));
    let items: Res<Vec<_>> = i.iter().map(one).collect();
    gathered(iter, items?);
    Ok(())
}

fn rna_struct_property_tags_begin(r: &Rna, iter: &mut CollectionPropertyIterator, ptr: &PointerRna) -> Res<()> {
    enum_items_begin(r, iter, srna(r, ptr)?.prop_tag_defines.unwrap_or(&[]))
}

/// The items of an enum: the static ones for `enum_items_static`, else those its callback gives
/// without any data.
fn enum_items_of(r: &Rna, iter: &CollectionPropertyIterator, ptr: &PointerRna) -> Res<Vec<EnumPropertyItem>> {
    let Data::Prop(id) = ptr.data else { return Err(RnaError::NoData) };
    let PropertyKind::Enum(k) = &r.brna.prop(id).kind else { return Err(RnaError::WrongType) };
    let is_static = matches!(iter.prop, PropRef::Rna(p) if r.brna.prop(p).identifier == "enum_items_static");
    if is_static { Ok(k.items().to_vec()) } else { Ok(r.enum_items(ptr, id)?.into_owned()) }
}

fn rna_enum_property_items_begin(r: &Rna, iter: &mut CollectionPropertyIterator, ptr: &PointerRna) -> Res<()> {
    let mut items = enum_items_of(r, iter, ptr)?;
    items.retain(|i| !i.identifier.is_empty());
    enum_items_begin(r, iter, &items)
}

fn rna_enum_property_items_ui_begin(r: &Rna, iter: &mut CollectionPropertyIterator, ptr: &PointerRna) -> Res<()> {
    let items = enum_items_of(r, iter, ptr)?;
    enum_items_begin(r, iter, &items)
}

/// An enum's default has the enum's items; as one value or as flags, whichever the enum is.
fn rna_enum_property_default_itemf(r: &Rna, ptr: &PointerRna, parent: PropId) -> Res<Cow<'static, [EnumPropertyItem]>> {
    let p = prop(r, ptr)?;
    let PropertyKind::Enum(k) = &p.kind else { return Err(RnaError::WrongType) };
    if r.brna.prop(parent).flag & PROP_ENUM_FLAG != p.flag & PROP_ENUM_FLAG {
        return Ok(Cow::Borrowed(&[]));
    }
    Ok(Cow::Owned(k.items().to_vec()))
}

fn rna_property_refine(r: &Rna, ptr: &PointerRna) -> Res<StructId> {
    let name = match prop(r, ptr)?.type_ {
        PROP_BOOLEAN => "BoolProperty",
        PROP_INT => "IntProperty",
        PROP_FLOAT => "FloatProperty",
        PROP_STRING => "StringProperty",
        PROP_ENUM => "EnumProperty",
        PROP_POINTER => "PointerProperty",
        PROP_COLLECTION => "CollectionProperty",
    };
    r.brna.struct_find(name).ok_or(RnaError::WrongType)
}

fn rna_property_tags_itemf(r: &Rna, ptr: &PointerRna, _prop: PropId) -> Res<Cow<'static, [EnumPropertyItem]>> {
    let Cont::Struct(s) = prop(r, ptr)?.cont else { return Ok(Cow::Borrowed(&[])) };
    Ok(Cow::Borrowed(r.brna.srna(s).prop_tag_defines.unwrap_or(&[])))
}

fn rna_property_array_dimensions_get(r: &Rna, ptr: &PointerRna, values: &mut [i32]) -> Res<()> {
    let p = prop(r, ptr)?;
    let d = if p.arraydimension > 1 { p.arraylength } else { [p.totarraylength, 0, 0] };
    for (v, (i, d)) in values.iter_mut().zip(d.into_iter().enumerate()) {
        *v = if i >= p.arraydimension.max(1) as usize { 0 } else { d as i32 };
    }
    Ok(())
}

/// A version of `Main::versionfile`'s kind as major, minor and patch.
fn version(values: &mut [i32], version: Option<i16>) {
    let v = i32::from(version.unwrap_or(0));
    for (to, from) in values.iter_mut().zip([v / 100, v % 100, 0]) {
        *to = from;
    }
}

fn default_array_length(r: &Rna, ptr: &PointerRna, length: &mut [i32; 3]) -> Res<i32> {
    let n = prop(r, ptr)?.totarraylength as i32;
    *length = [n, 0, 0];
    Ok(n)
}

fn copy<T: Copy>(to: &mut [T], from: &[T]) -> Res<()> {
    for (t, f) in to.iter_mut().zip(from) {
        *t = *f;
    }
    Ok(())
}

/// A property's defaults are asked for without any data.
fn defaults<T: Copy>(
    r: &Rna,
    ptr: &PointerRna,
    to: &mut [T],
    get: fn(&Rna, &PointerRna, PropId) -> Res<Vec<T>>,
) -> Res<()> {
    let Data::Prop(id) = ptr.data else { return Err(RnaError::NoData) };
    if r.brna.prop(id).totarraylength > 0 { copy(to, &get(r, &PointerRna::default(), id)?) } else { Ok(()) }
}

fn int_kind<'a>(r: &Rna<'a>, p: &PointerRna) -> Res<&'a IntPropertyRna> {
    if let PropertyKind::Int(k) = &prop(r, p)?.kind { Ok(k) } else { Err(RnaError::WrongType) }
}

fn float_kind<'a>(r: &Rna<'a>, p: &PointerRna) -> Res<&'a FloatPropertyRna> {
    if let PropertyKind::Float(k) = &prop(r, p)?.kind { Ok(k) } else { Err(RnaError::WrongType) }
}

fn string_kind<'a>(r: &Rna<'a>, p: &PointerRna) -> Res<&'a StringPropertyRna> {
    if let PropertyKind::String(k) = &prop(r, p)?.kind { Ok(k) } else { Err(RnaError::WrongType) }
}

macro_rules! flags {
    ($($name:literal: $member:ident & $flag:expr;)*) => {
        &[$(($name, Func::BoolGet(|r, p| Ok(prop(r, p)?.$member & ($flag) != 0)))),*]
    };
}

use std::borrow::Cow;

static PROPERTY_FLAGS: &[(&str, Func)] = flags![
    "rna_Property_animatable_get": flag & PROP_ANIMATABLE;
    "rna_Property_overridable_get": flag_override & PROPOVERRIDE_OVERRIDABLE_LIBRARY;
    "rna_Property_use_output_get": flag_parameter & PARM_OUTPUT;
    "rna_Property_is_required_get": flag_parameter & PARM_REQUIRED;
    "rna_Property_is_argument_optional_get": flag_parameter & PARM_PYFUNC_REGISTER_OPTIONAL;
    "rna_Property_is_never_none_get": flag & PROP_NEVER_NULL;
    "rna_Property_is_hidden_get": flag & PROP_HIDDEN;
    "rna_Property_is_skip_save_get": flag & PROP_SKIP_SAVE;
    "rna_Property_is_skip_preset_get": flag & (PROP_SKIP_SAVE | PROP_HIDDEN | PROP_SKIP_PRESET);
    "rna_Property_is_enum_flag_get": flag & PROP_ENUM_FLAG;
    "rna_Property_is_library_editable_flag_get": flag & PROP_LIB_EXCEPTION;
    "rna_Property_is_path_output_flag_get": flag & PROP_PATH_OUTPUT;
    "rna_Property_is_path_supports_blend_relative_flag_get": flag & PROP_PATH_SUPPORTS_BLEND_RELATIVE;
    "rna_Property_is_path_supports_templates_flag_get": flag & PROP_PATH_SUPPORTS_TEMPLATES;
    "rna_Property_is_registered_get": flag & PROP_REGISTER;
    "rna_Property_is_registered_optional_get": flag & PROP_REGISTER_OPTIONAL;
    "rna_Property_is_runtime_get": flag_internal & PROP_INTERN_RUNTIME;
];

static FUNCS: &[(&str, Func)] = &[
    ("rna_Struct_identifier_get", Func::StringGet(|r, p| text(&srna(r, p)?.identifier))),
    ("rna_Struct_description_get", Func::StringGet(|r, p| text(&srna(r, p)?.description))),
    ("rna_Struct_name_get", Func::StringGet(|r, p| text(&srna(r, p)?.name))),
    ("rna_Struct_translation_context_get", Func::StringGet(|r, p| text(&srna(r, p)?.translation_context))),
    ("rna_Struct_base_get", Func::PointerGet(|r, p| definition(r, "Struct", srna(r, p)?.base.map(Data::Struct)))),
    ("rna_Struct_nested_get", Func::PointerGet(|r, p| definition(r, "Struct", srna(r, p)?.nested.map(Data::Struct)))),
    (
        "rna_Struct_name_property_get",
        Func::PointerGet(|r, p| definition(r, "Property", srna(r, p)?.nameproperty.map(Data::Prop))),
    ),
    ("rna_Struct_properties_begin", Func::CollectionBegin(rna_struct_properties_begin)),
    ("rna_Struct_properties_next", Func::CollectionNext(items_next)),
    ("rna_Struct_properties_get", Func::CollectionGet(items_get)),
    ("rna_Struct_functions_begin", Func::CollectionBegin(rna_struct_functions_begin)),
    ("rna_Struct_functions_get", Func::CollectionGet(items_get)),
    ("rna_Struct_property_tags_begin", Func::CollectionBegin(rna_struct_property_tags_begin)),
    ("rna_builtin_properties_begin", Func::CollectionBegin(rna_builtin_properties_begin)),
    ("rna_builtin_properties_next", Func::CollectionNext(items_next)),
    ("rna_builtin_properties_get", Func::CollectionGet(items_get)),
    ("rna_builtin_properties_lookup_string", Func::CollectionLookupString(rna_builtin_properties_lookup_string)),
    ("rna_builtin_type_get", Func::PointerGet(|r, p| definition(r, "Struct", p.type_.map(Data::Struct)))),
    ("rna_Property_refine", Func::StructRefine(rna_property_refine)),
    ("rna_Property_identifier_get", Func::StringGet(|r, p| text(&prop(r, p)?.identifier))),
    ("rna_Property_name_get", Func::StringGet(|r, p| text(&prop(r, p)?.name))),
    ("rna_Property_description_get", Func::StringGet(|r, p| text(&prop(r, p)?.description))),
    ("rna_Property_translation_context_get", Func::StringGet(|r, p| text(&prop(r, p)?.translation_context))),
    ("rna_Property_type_get", Func::EnumGet(|r, p| Ok(prop(r, p)?.type_ as i32))),
    ("rna_Property_subtype_get", Func::EnumGet(|r, p| Ok(prop(r, p)?.subtype))),
    ("rna_Property_srna_get", Func::PointerGet(|r, p| definition(r, "Struct", prop(r, p)?.srna.map(Data::Struct)))),
    ("rna_Property_unit_get", Func::EnumGet(|r, p| Ok(rna_subtype_unit(prop(r, p)?.subtype)))),
    ("rna_Property_icon_get", Func::EnumGet(|r, p| Ok(prop(r, p)?.icon))),
    ("rna_Property_readonly_get", Func::BoolGet(|r, p| Ok(prop(r, p)?.flag & PROP_EDITABLE == 0))),
    ("rna_Property_tags_get", Func::EnumGet(|r, p| Ok(i32::from(prop(r, p)?.tags)))),
    ("rna_Property_tags_itemf", Func::EnumItems(rna_property_tags_itemf)),
    ("rna_Property_array_length_get", Func::IntGet(|r, p| Ok(prop(r, p)?.totarraylength as i32))),
    ("rna_Property_array_dimensions_get", Func::IntArrayGet(rna_property_array_dimensions_get)),
    ("rna_Property_is_deprecated_get", Func::BoolGet(|r, p| Ok(prop(r, p)?.deprecated.is_some()))),
    ("rna_Property_deprecated_note_get", Func::StringGet(|r, p| text(prop(r, p)?.deprecated.map_or("", |d| d.note)))),
    (
        "rna_Property_deprecated_version_get",
        Func::IntArrayGet(|r, p, v| {
            version(v, prop(r, p)?.deprecated.map(|d| d.version));
            Ok(())
        }),
    ),
    (
        "rna_Property_deprecated_removal_version_get",
        Func::IntArrayGet(|r, p, v| {
            version(v, prop(r, p)?.deprecated.map(|d| d.removal_version));
            Ok(())
        }),
    ),
    (
        "rna_BoolProperty_default_get",
        Func::BoolGet(|r, p| match &prop(r, p)?.kind {
            PropertyKind::Bool(k) => Ok(k.defaultvalue),
            _ => Err(RnaError::WrongType),
        }),
    ),
    ("rna_NumberProperty_default_array_get_length", Func::ArrayLengthGet(default_array_length)),
    ("rna_NumberProperty_is_array_get", Func::BoolGet(|r, p| Ok(prop(r, p)?.is_array()))),
    (
        "rna_BoolProperty_default_array_get",
        Func::BoolArrayGet(|r, p, v| defaults(r, p, v, |r, p, id| r.boolean_get_default_array(p, id))),
    ),
    (
        "rna_IntProperty_default_array_get",
        Func::IntArrayGet(|r, p, v| defaults(r, p, v, |r, p, id| r.int_get_default_array(p, id))),
    ),
    (
        "rna_FloatProperty_default_array_get",
        Func::FloatArrayGet(|r, p, v| defaults(r, p, v, |r, p, id| r.float_get_default_array(p, id))),
    ),
    ("rna_IntProperty_default_get", Func::IntGet(|r, p| Ok(int_kind(r, p)?.defaultvalue))),
    ("rna_IntProperty_hard_min_get", Func::IntGet(|r, p| Ok(int_kind(r, p)?.hardmin))),
    ("rna_IntProperty_hard_max_get", Func::IntGet(|r, p| Ok(int_kind(r, p)?.hardmax))),
    ("rna_IntProperty_soft_min_get", Func::IntGet(|r, p| Ok(int_kind(r, p)?.softmin))),
    ("rna_IntProperty_soft_max_get", Func::IntGet(|r, p| Ok(int_kind(r, p)?.softmax))),
    ("rna_IntProperty_step_get", Func::IntGet(|r, p| Ok(int_kind(r, p)?.step))),
    ("rna_FloatProperty_default_get", Func::FloatGet(|r, p| Ok(float_kind(r, p)?.defaultvalue))),
    ("rna_FloatProperty_hard_min_get", Func::FloatGet(|r, p| Ok(float_kind(r, p)?.hardmin))),
    ("rna_FloatProperty_hard_max_get", Func::FloatGet(|r, p| Ok(float_kind(r, p)?.hardmax))),
    ("rna_FloatProperty_soft_min_get", Func::FloatGet(|r, p| Ok(float_kind(r, p)?.softmin))),
    ("rna_FloatProperty_soft_max_get", Func::FloatGet(|r, p| Ok(float_kind(r, p)?.softmax))),
    ("rna_FloatProperty_step_get", Func::FloatGet(|r, p| Ok(float_kind(r, p)?.step))),
    ("rna_FloatProperty_precision_get", Func::IntGet(|r, p| Ok(float_kind(r, p)?.precision))),
    ("rna_StringProperty_default_get", Func::StringGet(|r, p| text(&string_kind(r, p)?.defaultvalue))),
    ("rna_StringProperty_max_length_get", Func::IntGet(|r, p| Ok(string_kind(r, p)?.maxlength))),
    (
        "rna_EnumProperty_default_get",
        Func::EnumGet(|r, p| match &prop(r, p)?.kind {
            PropertyKind::Enum(k) => Ok(k.defaultvalue),
            _ => Err(RnaError::WrongType),
        }),
    ),
    ("rna_EnumProperty_default_itemf", Func::EnumItems(rna_enum_property_default_itemf)),
    ("rna_EnumProperty_items_begin", Func::CollectionBegin(rna_enum_property_items_begin)),
    ("rna_EnumProperty_items_ui_begin", Func::CollectionBegin(rna_enum_property_items_ui_begin)),
    ("rna_EnumPropertyItem_identifier_get", Func::StringGet(|_, p| text(&item(p)?.identifier))),
    ("rna_EnumPropertyItem_name_get", Func::StringGet(|_, p| text(item(p)?.name.as_deref().unwrap_or("")))),
    (
        "rna_EnumPropertyItem_description_get",
        Func::StringGet(|_, p| text(item(p)?.description.as_deref().unwrap_or(""))),
    ),
    ("rna_EnumPropertyItem_value_get", Func::IntGet(|_, p| Ok(item(p)?.value))),
    ("rna_EnumPropertyItem_icon_get", Func::EnumGet(|_, p| Ok(item(p)?.icon))),
    (
        "rna_PointerProperty_fixed_type_get",
        Func::PointerGet(|r, p| match &prop(r, p)?.kind {
            PropertyKind::Pointer(k) => definition(r, "Struct", k.pointer_type.map(Data::Struct)),
            _ => Err(RnaError::WrongType),
        }),
    ),
    (
        "rna_CollectionProperty_fixed_type_get",
        Func::PointerGet(|r, p| match &prop(r, p)?.kind {
            PropertyKind::Collection(k) => definition(r, "Struct", k.item_type.map(Data::Struct)),
            _ => Err(RnaError::WrongType),
        }),
    ),
    ("rna_Function_identifier_get", Func::StringGet(|r, p| text(&func(r, p)?.identifier))),
    ("rna_Function_description_get", Func::StringGet(|r, p| text(&func(r, p)?.description))),
    ("rna_Function_parameters_begin", Func::CollectionBegin(rna_function_parameters_begin)),
    ("rna_Function_registered_get", Func::BoolGet(|r, p| Ok(func(r, p)?.flag & FUNC_REGISTER != 0))),
    (
        "rna_Function_registered_optional_get",
        Func::BoolGet(|r, p| Ok(func(r, p)?.flag & (FUNC_REGISTER_OPTIONAL & !FUNC_REGISTER) != 0)),
    ),
    ("rna_Function_no_self_get", Func::BoolGet(|r, p| Ok(func(r, p)?.flag & FUNC_NO_SELF == 0))),
    ("rna_Function_use_self_type_get", Func::BoolGet(|r, p| Ok(func(r, p)?.flag & FUNC_USE_SELF_TYPE != 0))),
    (
        "rna_BlenderRNA_structs_begin",
        Func::CollectionBegin(|r, iter, _| {
            let all = (0..r.brna.structs.len() as u32).map(StructId);
            let public = all.filter(|&s| r.brna.srna(s).flag & STRUCT_PUBLIC_NAMESPACE != 0);
            let items: Res<Vec<_>> = public.map(|s| definition(r, "Struct", Some(Data::Struct(s)))).collect();
            gathered(iter, items?);
            Ok(())
        }),
    ),
    ("rna_BlenderRNA_structs_length", Func::CollectionLength(|r, _| Ok(r.brna.structs.len() as i32))),
    (
        "rna_BlenderRNA_structs_lookup_int",
        Func::CollectionLookupInt(|r, _, i| match u32::try_from(i) {
            Ok(i) if (i as usize) < r.brna.structs.len() => {
                definition(r, "Struct", Some(Data::Struct(StructId(i)))).map(Some)
            }
            _ => Ok(None),
        }),
    ),
    (
        "rna_BlenderRNA_structs_lookup_string",
        Func::CollectionLookupString(|r, _, key| match r.brna.struct_find(key) {
            Some(s) => definition(r, "Struct", Some(Data::Struct(s))).map(Some),
            None => Ok(None),
        }),
    ),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
    r.add(PROPERTY_FLAGS);
}
