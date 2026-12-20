// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/RNA_types.hh and the flags of
// source/blender/makesrna/intern/rna_internal_types.hh (v5.3.1).

//! The kinds, subtypes, units and flags of RNA properties, and the items of enums.
//!
//! Flags and subtypes are plain integers under the original's names, because definitions combine
//! them with `|` and node sockets write subtypes into files.

use std::borrow::Cow;

/// A string of a definition (`'static`) or of something registered at run time (owned).
pub type Str = Cow<'static, str>;

/// `RNA_MAX_ARRAY_DIMENSION`.
pub const RNA_MAX_ARRAY_DIMENSION: usize = 3;
/// `RNA_TRANSLATION_PREC_DEFAULT`.
pub const RNA_TRANSLATION_PREC_DEFAULT: i32 = 5;
/// `RNA_MAX_ARRAY_LENGTH`.
pub const RNA_MAX_ARRAY_LENGTH: i32 = 64;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum PropertyType {
    Boolean = 0,
    Int = 1,
    Float = 2,
    String = 3,
    Enum = 4,
    Pointer = 5,
    Collection = 6,
}

pub const PROP_BOOLEAN: PropertyType = PropertyType::Boolean;
pub const PROP_INT: PropertyType = PropertyType::Int;
pub const PROP_FLOAT: PropertyType = PropertyType::Float;
pub const PROP_STRING: PropertyType = PropertyType::String;
pub const PROP_ENUM: PropertyType = PropertyType::Enum;
pub const PROP_POINTER: PropertyType = PropertyType::Pointer;
pub const PROP_COLLECTION: PropertyType = PropertyType::Collection;

pub type PropertyUnit = i32;
pub const PROP_UNIT_NONE: PropertyUnit = 0 << 16;
pub const PROP_UNIT_LENGTH: PropertyUnit = 1 << 16;
pub const PROP_UNIT_AREA: PropertyUnit = 2 << 16;
pub const PROP_UNIT_VOLUME: PropertyUnit = 3 << 16;
pub const PROP_UNIT_MASS: PropertyUnit = 4 << 16;
pub const PROP_UNIT_ROTATION: PropertyUnit = 5 << 16;
pub const PROP_UNIT_TIME: PropertyUnit = 6 << 16;
pub const PROP_UNIT_TIME_ABSOLUTE: PropertyUnit = 7 << 16;
pub const PROP_UNIT_VELOCITY: PropertyUnit = 8 << 16;
pub const PROP_UNIT_ACCELERATION: PropertyUnit = 9 << 16;
pub const PROP_UNIT_CAMERA: PropertyUnit = 10 << 16;
pub const PROP_UNIT_POWER: PropertyUnit = 11 << 16;
pub const PROP_UNIT_TEMPERATURE: PropertyUnit = 12 << 16;
pub const PROP_UNIT_WAVELENGTH: PropertyUnit = 13 << 16;
pub const PROP_UNIT_COLOR_TEMPERATURE: PropertyUnit = 14 << 16;
pub const PROP_UNIT_FREQUENCY: PropertyUnit = 15 << 16;

/// `RNA_SUBTYPE_UNIT`.
#[must_use]
pub const fn rna_subtype_unit(subtype: PropertySubType) -> PropertyUnit {
    subtype & 0x00FF_0000
}

/// How dragging a slider maps to its value.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum PropertyScaleType {
    #[default]
    Linear = 0,
    /// `0 <= x < inf`.
    Log = 1,
    Cubic = 2,
}
pub const PROP_SCALE_LINEAR: PropertyScaleType = PropertyScaleType::Linear;
pub const PROP_SCALE_LOG: PropertyScaleType = PropertyScaleType::Log;
pub const PROP_SCALE_CUBIC: PropertyScaleType = PropertyScaleType::Cubic;

/// What a value means; the unit is part of it (bits 16-23). Written to files as part of node
/// sockets.
pub type PropertySubType = i32;
pub const PROP_NONE: PropertySubType = 0;
pub const PROP_FILEPATH: PropertySubType = 1;
pub const PROP_DIRPATH: PropertySubType = 2;
pub const PROP_FILENAME: PropertySubType = 3;
/// Bytes, not text: no UTF-8 is assumed.
pub const PROP_BYTESTRING: PropertySubType = 4;
/// Not displayed in the interface.
pub const PROP_PASSWORD: PropertySubType = 6;
pub const PROP_PIXEL: PropertySubType = 12;
pub const PROP_UNSIGNED: PropertySubType = 13;
pub const PROP_PERCENTAGE: PropertySubType = 14;
pub const PROP_FACTOR: PropertySubType = 15;
pub const PROP_ANGLE: PropertySubType = 16 | PROP_UNIT_ROTATION;
pub const PROP_TIME: PropertySubType = 17 | PROP_UNIT_TIME;
pub const PROP_TIME_ABSOLUTE: PropertySubType = 17 | PROP_UNIT_TIME_ABSOLUTE;
pub const PROP_DISTANCE: PropertySubType = 18 | PROP_UNIT_LENGTH;
pub const PROP_DISTANCE_CAMERA: PropertySubType = 19 | PROP_UNIT_CAMERA;
pub const PROP_COLOR: PropertySubType = 20;
pub const PROP_TRANSLATION: PropertySubType = 21 | PROP_UNIT_LENGTH;
pub const PROP_DIRECTION: PropertySubType = 22;
pub const PROP_VELOCITY: PropertySubType = 23 | PROP_UNIT_VELOCITY;
pub const PROP_ACCELERATION: PropertySubType = 24 | PROP_UNIT_ACCELERATION;
pub const PROP_MATRIX: PropertySubType = 25;
pub const PROP_EULER: PropertySubType = 26 | PROP_UNIT_ROTATION;
pub const PROP_QUATERNION: PropertySubType = 27;
pub const PROP_AXISANGLE: PropertySubType = 28;
pub const PROP_XYZ: PropertySubType = 29;
pub const PROP_XYZ_LENGTH: PropertySubType = 29 | PROP_UNIT_LENGTH;
pub const PROP_COLOR_GAMMA: PropertySubType = 30;
pub const PROP_COORDS: PropertySubType = 31;
pub const PROP_LAYER: PropertySubType = 40;
pub const PROP_LAYER_MEMBER: PropertySubType = 41;
pub const PROP_POWER: PropertySubType = 42 | PROP_UNIT_POWER;
pub const PROP_TEMPERATURE: PropertySubType = 43 | PROP_UNIT_TEMPERATURE;
pub const PROP_WAVELENGTH: PropertySubType = 44 | PROP_UNIT_WAVELENGTH;
pub const PROP_COLOR_TEMPERATURE: PropertySubType = 45 | PROP_UNIT_COLOR_TEMPERATURE;
pub const PROP_FREQUENCY: PropertySubType = 46 | PROP_UNIT_FREQUENCY;
pub const PROP_PIXEL_DIAMETER: PropertySubType = 47;
pub const PROP_DISTANCE_DIAMETER: PropertySubType = 48 | PROP_UNIT_LENGTH;
pub const PROP_MASS: PropertySubType = 49 | PROP_UNIT_MASS;

pub type PropertyFlag = u32;
/// Editable in the interface (the default, except for pointers and collections).
pub const PROP_EDITABLE: PropertyFlag = 1 << 0;
pub const PROP_ANIMATABLE: PropertyFlag = 1 << 1;
pub const PROP_PATH_OUTPUT: PropertyFlag = 1 << 2;
pub const PROP_FORCE_GEOMETRY_EVAL: PropertyFlag = 1 << 3;
pub const PROP_REGISTER: PropertyFlag = 1 << 4;
pub const PROP_REGISTER_OPTIONAL: PropertyFlag = PROP_REGISTER | (1 << 5);
/// Setting the pointer counts users of the ID.
pub const PROP_ID_REFCOUNT: PropertyFlag = 1 << 6;
/// The struct doesn't own what the pointer points at.
pub const PROP_PTR_NO_OWNERSHIP: PropertyFlag = 1 << 7;
pub const PROP_ICONS_REVERSE: PropertyFlag = 1 << 8;
pub const PROP_DEG_SYNC_ONLY: PropertyFlag = 1 << 9;
/// Stored as an ID property, not in a DNA member.
pub const PROP_IDPROPERTY: PropertyFlag = 1 << 10;
pub const PROP_SKIP_PRESET: PropertyFlag = 1 << 11;
pub const PROP_ICONS_CONSECUTIVE: PropertyFlag = 1 << 12;
pub const PROP_FORCE_UNDO: PropertyFlag = 1 << 13;
pub const PROP_PATH_SUPPORTS_TEMPLATES: PropertyFlag = 1 << 14;
pub const PROP_PATH_SUPPORTS_BLEND_RELATIVE: PropertyFlag = 1 << 15;
/// Editable even when linked from a library.
pub const PROP_LIB_EXCEPTION: PropertyFlag = 1 << 16;
pub const PROP_DYNAMIC: PropertyFlag = 1 << 17;
pub const PROP_NEVER_NULL: PropertyFlag = 1 << 18;
pub const PROP_HIDDEN: PropertyFlag = 1 << 19;
pub const PROP_ID_SELF_CHECK: PropertyFlag = 1 << 20;
/// Several enum items can be on at once.
pub const PROP_ENUM_FLAG: PropertyFlag = 1 << 21;
pub const PROP_CONTEXT_UPDATE: PropertyFlag = 1 << 22;
pub const PROP_THICK_WRAP: PropertyFlag = 1 << 23;
pub const PROP_ENUM_NO_CONTEXT: PropertyFlag = 1 << 24;
pub const PROP_NEVER_UNLINK: PropertyFlag = 1 << 25;
pub const PROP_PROPORTIONAL: PropertyFlag = 1 << 26;
pub const PROP_CONTEXT_PROPERTY_UPDATE: PropertyFlag = PROP_CONTEXT_UPDATE | (1 << 27);
pub const PROP_SKIP_SAVE: PropertyFlag = 1 << 28;
pub const PROP_ENUM_NO_TRANSLATE: PropertyFlag = 1 << 29;
pub const PROP_NO_DEG_UPDATE: PropertyFlag = 1 << 30;
pub const PROP_TEXTEDIT_UPDATE: PropertyFlag = 1 << 31;

/// Which variables a path's template may use.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum PropertyPathTemplateType {
    #[default]
    None = 0,
    RenderOutput = 1,
    Project = 2,
}
pub const PROP_VARIABLES_NONE: PropertyPathTemplateType = PropertyPathTemplateType::None;
pub const PROP_VARIABLES_RENDER_OUTPUT: PropertyPathTemplateType = PropertyPathTemplateType::RenderOutput;
pub const PROP_VARIABLES_PROJECT: PropertyPathTemplateType = PropertyPathTemplateType::Project;

pub type PropertyOverrideFlag = i32;
pub const PROPOVERRIDE_OVERRIDABLE_LIBRARY: PropertyOverrideFlag = 1 << 0;
pub const PROPOVERRIDE_NO_COMPARISON: PropertyOverrideFlag = 1 << 1;
pub const PROPOVERRIDE_IGNORE: PropertyOverrideFlag = 1 << 2;
pub const PROPOVERRIDE_LIBRARY_INSERTION: PropertyOverrideFlag = 1 << 10;
pub const PROPOVERRIDE_NO_PROP_NAME: PropertyOverrideFlag = 1 << 11;

pub type ParameterFlag = i16;
pub const PARM_REQUIRED: ParameterFlag = 1 << 0;
pub const PARM_OUTPUT: ParameterFlag = 1 << 1;
pub const PARM_RNAPTR: ParameterFlag = 1 << 2;
pub const PARM_PYFUNC_REGISTER_OPTIONAL: ParameterFlag = 1 << 3;

/// Flags for the property system itself (`PropertyFlagIntern`).
pub type PropertyFlagIntern = i16;
pub const PROP_INTERN_BUILTIN: PropertyFlagIntern = 1 << 0;
pub const PROP_INTERN_RUNTIME: PropertyFlagIntern = 1 << 1;
pub const PROP_INTERN_RAW_ACCESS: PropertyFlagIntern = 1 << 2;
pub const PROP_INTERN_RAW_ARRAY: PropertyFlagIntern = 1 << 3;
pub const PROP_INTERN_FREE_POINTERS: PropertyFlagIntern = 1 << 4;
pub const PROP_INTERN_PTR_OWNERSHIP_FORCED: PropertyFlagIntern = 1 << 5;
pub const PROP_INTERN_PTR_ID_REFCOUNT_FORCED: PropertyFlagIntern = 1 << 6;
pub const PROP_INTERN_RNA_DEFINITION: PropertyFlagIntern = 1 << 7;

/// The type of the numbers behind a property, for reading many at once.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i8)]
pub enum RawPropertyType {
    #[default]
    Unset = -1,
    Int = 0,
    Short = 1,
    Char = 2,
    Boolean = 3,
    Double = 4,
    Float = 5,
    UInt8 = 6,
    UInt16 = 7,
    Int64 = 8,
    UInt64 = 9,
    Int8 = 10,
}

pub type FunctionFlag = i32;
pub const FUNC_NO_SELF: FunctionFlag = 1 << 0;
pub const FUNC_USE_SELF_TYPE: FunctionFlag = 1 << 1;
pub const FUNC_USE_MAIN: FunctionFlag = 1 << 2;
pub const FUNC_USE_CONTEXT: FunctionFlag = 1 << 3;
pub const FUNC_USE_REPORTS: FunctionFlag = 1 << 4;
pub const FUNC_REGISTER: FunctionFlag = 1 << 5;
pub const FUNC_REGISTER_OPTIONAL: FunctionFlag = FUNC_REGISTER | (1 << 6);
pub const FUNC_BUILTIN: FunctionFlag = 1 << 7;
pub const FUNC_EXPORT: FunctionFlag = 1 << 8;
pub const FUNC_RUNTIME: FunctionFlag = 1 << 9;
pub const FUNC_FREE_POINTERS: FunctionFlag = 1 << 10;
pub const FUNC_USE_SELF_ID: FunctionFlag = 1 << 11;
pub const FUNC_ALLOW_WRITE: FunctionFlag = 1 << 12;
pub const FUNC_SELF_AS_RNA: FunctionFlag = 1 << 13;

pub type StructFlag = i32;
pub const STRUCT_ID: StructFlag = 1 << 0;
pub const STRUCT_ID_REFCOUNT: StructFlag = 1 << 1;
/// Changes in the struct make undo steps (on by default).
pub const STRUCT_UNDO: StructFlag = 1 << 2;
pub const STRUCT_RUNTIME: StructFlag = 1 << 3;
pub const STRUCT_FREE_POINTERS: StructFlag = 1 << 5;
pub const STRUCT_NO_IDPROPERTIES: StructFlag = 1 << 6;
pub const STRUCT_NO_DATABLOCK_IDPROPERTIES: StructFlag = 1 << 7;
pub const STRUCT_CONTAINS_DATABLOCK_IDPROPERTIES: StructFlag = 1 << 8;
/// Found by name ([`crate::BlenderRna::struct_find`]).
pub const STRUCT_PUBLIC_NAMESPACE: StructFlag = 1 << 9;
pub const STRUCT_PUBLIC_NAMESPACE_INHERIT: StructFlag = 1 << 10;
pub const STRUCT_NO_CONTEXT_WITHOUT_OWNER_ID: StructFlag = 1 << 11;
pub const STRUCT_RNA_DEFINITION: StructFlag = 1 << 12;

/// `eStringPropertySearchFlag`.
pub type StringPropertySearchFlag = i32;
pub const PROP_STRING_SEARCH_SUPPORTED: StringPropertySearchFlag = 1 << 0;
pub const PROP_STRING_SEARCH_SORT: StringPropertySearchFlag = 1 << 1;
pub const PROP_STRING_SEARCH_SUGGESTION: StringPropertySearchFlag = 1 << 2;

/// One item of an enum. An empty identifier is a separator, or a heading when it has a name.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct EnumPropertyItem {
    pub value: i32,
    pub identifier: Str,
    pub icon: i32,
    /// `None` only for separators.
    pub name: Option<Str>,
    pub description: Option<Str>,
}

/// An enum item of a definition.
#[must_use]
pub const fn item(
    value: i32,
    identifier: &'static str,
    icon: i32,
    name: &'static str,
    description: &'static str,
) -> EnumPropertyItem {
    EnumPropertyItem {
        value,
        identifier: Cow::Borrowed(identifier),
        icon,
        name: Some(Cow::Borrowed(name)),
        description: Some(Cow::Borrowed(description)),
    }
}

/// An enum item whose name or description the original leaves null.
#[must_use]
pub const fn item_opt(
    value: i32,
    identifier: &'static str,
    icon: i32,
    name: Option<&'static str>,
    description: Option<&'static str>,
) -> EnumPropertyItem {
    EnumPropertyItem {
        value,
        identifier: Cow::Borrowed(identifier),
        icon,
        name: match name {
            Some(s) => Some(Cow::Borrowed(s)),
            None => None,
        },
        description: match description {
            Some(s) => Some(Cow::Borrowed(s)),
            None => None,
        },
    }
}

/// Information about a deprecated property. Versions are as `Main::versionfile` (502 for 5.2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DeprecatedRna {
    pub note: &'static str,
    pub version: i16,
    pub removal_version: i16,
}
