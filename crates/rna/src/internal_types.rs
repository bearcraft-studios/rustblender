// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_internal_types.hh (v5.3.1), and the struct
// lookups of rna_access.cc.

//! What the property system is made of: structs, their properties and functions.
//!
//! The original links all of it with pointers; here everything lives in the arenas of one
//! [`BlenderRna`] and refers to the rest by index ([`StructId`], [`PropId`], [`FuncId`]). What
//! the original generates as C++ (reading and writing DNA members) is a [`DnaAccess`] worked out
//! once when the definitions are finished.

use crate::callbacks as f;
use crate::callbacks::{CallFn, Cb, RuntimeCallbacks, cb};
use crate::types::*;
use makesdna::Prim;
use rustc_hash::{FxHashMap, FxHasher};
use std::borrow::Cow;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, LazyLock};

/// A struct type (`StructRNA *`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct StructId(pub u32);

/// A property or a function's parameter (`PropertyRNA *`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct PropId(pub u32);

/// A function (`FunctionRNA *`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct FuncId(pub u32);

/// What holds properties: a struct, or a function its parameters (`StructOrFunctionRNA *`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Cont {
    Struct(StructId),
    Func(FuncId),
}

impl From<StructId> for Cont {
    fn from(s: StructId) -> Cont {
        Cont::Struct(s)
    }
}

impl From<FuncId> for Cont {
    fn from(s: FuncId) -> Cont {
        Cont::Func(s)
    }
}

/// Where a property's value is in DNA: the code `makesrna` generates for it, as data.
///
/// The address is the struct's plus `offset`; for each of `derefs` the pointer there is
/// followed and the number added.
#[derive(Clone, Debug, PartialEq)]
pub struct DnaAccess {
    pub offset: u32,
    pub derefs: Vec<u32>,
    /// The member's type in the current DNA and its size (of one array element).
    pub prim: Prim,
    pub elem_size: u32,
    /// Bytes from the member's start to the end of the member (all its elements).
    pub size: u32,
    /// The index of the member's struct type in the SDNA, for pointers, lists and arrays.
    pub sdna_struct: Option<u32>,
    /// Stars before the member's name.
    pub pointer_level: u8,
    /// `dnaarraylength`: 0 when the path names one element of an array.
    pub array_length: u32,
    /// Where an array collection's length is.
    pub length: Option<Box<DnaAccess>>,
}

/// What a property's definition says about its DNA (`PropertyDefRNA`), kept for finishing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PropertyDef {
    pub dnastructname: Str,
    pub dnastructfromname: Str,
    pub dnastructfromprop: Str,
    pub dnaname: Str,
    /// Empty when the struct isn't in DNA (types that exist only while running).
    pub dnatype: Str,
    pub dnaarraylength: i32,
    pub dnapointerlevel: i32,
    /// The member's default: its SDNA struct index and the offset in that struct's defaults.
    pub dnadefault: Option<(u32, u32)>,
    pub dnalengthname: Str,
    pub dnalengthfixed: i32,
    pub booleanbit: i64,
    pub booleannegative: bool,
    pub enumbitflags: bool,
}

pub struct BoolPropertyRna {
    pub get: Cb<f::BoolGet>,
    pub set: Cb<f::BoolSet>,
    pub getarray: Cb<f::BoolArrayGet>,
    pub setarray: Cb<f::BoolArraySet>,
    pub get_default: Cb<f::BoolGetDefault>,
    pub get_default_array: Cb<f::BoolArrayGetDefault>,
    pub defaultvalue: bool,
    /// Empty when the property has none.
    pub defaultarray: Cow<'static, [bool]>,
}

pub struct IntPropertyRna {
    pub get: Cb<f::IntGet>,
    pub set: Cb<f::IntSet>,
    pub getarray: Cb<f::IntArrayGet>,
    pub setarray: Cb<f::IntArraySet>,
    pub range: Cb<f::IntRange>,
    pub ui_scale_type: PropertyScaleType,
    pub softmin: i32,
    pub softmax: i32,
    pub hardmin: i32,
    pub hardmax: i32,
    pub step: i32,
    pub get_default: Cb<f::IntGetDefault>,
    pub get_default_array: Cb<f::IntArrayGetDefault>,
    pub defaultvalue: i32,
    pub defaultarray: Cow<'static, [i32]>,
}

pub struct FloatPropertyRna {
    pub get: Cb<f::FloatGet>,
    pub set: Cb<f::FloatSet>,
    pub getarray: Cb<f::FloatArrayGet>,
    pub setarray: Cb<f::FloatArraySet>,
    pub range: Cb<f::FloatRange>,
    pub ui_scale_type: PropertyScaleType,
    pub softmin: f32,
    pub softmax: f32,
    pub hardmin: f32,
    pub hardmax: f32,
    pub step: f32,
    pub precision: i32,
    pub get_default: Cb<f::FloatGetDefault>,
    pub get_default_array: Cb<f::FloatArrayGetDefault>,
    pub defaultvalue: f32,
    pub defaultarray: Cow<'static, [f32]>,
}

pub struct StringPropertyRna {
    pub get: Cb<f::StringGet>,
    pub length: Cb<f::StringLength>,
    pub set: Cb<f::StringSet>,
    pub get_default: Cb<f::StringGetDefault>,
    pub search: Cb<f::StringSearch>,
    pub search_flag: StringPropertySearchFlag,
    pub path_filter: Cb<f::StringPathFilter>,
    /// With the string's terminator; 0 for no limit.
    pub maxlength: i32,
    pub defaultvalue: Str,
}

pub struct EnumPropertyRna {
    pub get: Cb<f::EnumGet>,
    pub set: Cb<f::EnumSet>,
    pub item_fn: Cb<f::EnumItems>,
    pub get_default: Cb<f::EnumGetDefault>,
    /// `None` until items are defined.
    pub item: Option<Cow<'static, [EnumPropertyItem]>>,
    pub defaultvalue: i32,
    pub native_enum_type: Option<Str>,
}

impl EnumPropertyRna {
    #[must_use]
    pub fn items(&self) -> &[EnumPropertyItem] {
        self.item.as_deref().unwrap_or(&[])
    }
}

pub struct PointerPropertyRna {
    pub get: Cb<f::PointerGet>,
    pub set: Cb<f::PointerSet>,
    pub type_fn: Cb<f::PointerType>,
    /// Filters what is shown; setting may still succeed when it fails.
    pub poll: Cb<f::PointerPoll>,
    pub id_default_session_uid: u32,
    pub pointer_type: Option<StructId>,
    /// The type's name until the definitions are finished.
    pub pointer_type_name: Option<&'static str>,
}

pub struct CollectionPropertyRna {
    pub begin: Cb<f::CollectionBegin>,
    pub next: Cb<f::CollectionNext>,
    pub end: Cb<f::CollectionEnd>,
    pub get: Cb<f::CollectionGet>,
    pub length: Cb<f::CollectionLength>,
    pub lookupint: Cb<f::CollectionLookupInt>,
    pub lookupstring: Cb<f::CollectionLookupString>,
    pub assignint: Cb<f::CollectionAssignInt>,
    pub item_type: Option<StructId>,
    pub item_type_name: Option<&'static str>,
}

/// What belongs to a property of one type only.
pub enum PropertyKind {
    Bool(BoolPropertyRna),
    Int(IntPropertyRna),
    Float(FloatPropertyRna),
    String(StringPropertyRna),
    Enum(EnumPropertyRna),
    Pointer(PointerPropertyRna),
    Collection(CollectionPropertyRna),
}

/// Callbacks any property may have but few do.
#[derive(Default)]
pub struct CommonFuncs {
    pub getlength: Cb<f::ArrayLengthGet>,
    pub update: Cb<f::Update>,
    pub editable: Cb<f::Editable>,
    pub itemeditable: Cb<f::ItemEditable>,
    pub ui_name_func: Cb<f::UiName>,
    pub ui_description_func: Cb<f::UiName>,
    pub override_diff: Cb<f::OverrideDiff>,
    pub override_store: Cb<f::OverrideStore>,
    pub override_apply: Cb<f::OverrideApply>,
}

/// A property (`PropertyRNA` with its type's part).
pub struct PropertyRna {
    pub identifier: Str,
    pub flag: PropertyFlag,
    pub flag_override: PropertyOverrideFlag,
    pub flag_parameter: ParameterFlag,
    pub flag_internal: PropertyFlagIntern,
    /// Which of [`StructRna::prop_tag_defines`] apply.
    pub tags: i16,
    pub path_template_type: PropertyPathTemplateType,
    pub name: Str,
    pub description: Str,
    pub icon: i32,
    pub translation_context: Str,
    pub deprecated: Option<DeprecatedRna>,
    pub type_: PropertyType,
    pub subtype: PropertySubType,
    pub arraydimension: u32,
    pub arraylength: [u32; RNA_MAX_ARRAY_DIMENSION],
    pub totarraylength: u32,
    pub noteflag: i32,
    pub rawtype: RawPropertyType,
    /// The type of the collection itself (its functions and properties, as `bpy.data.objects`).
    pub srna: Option<StructId>,
    pub srna_name: Option<&'static str>,
    /// The struct or function it was defined in.
    pub cont: Cont,
    pub funcs: CommonFuncs,
    pub kind: PropertyKind,
    pub def: PropertyDef,
    /// Reads and writes of the DNA member, when the property has one.
    pub dna: Option<DnaAccess>,
    /// Callbacks of properties registered at run time (Python's).
    pub ex: Option<Arc<dyn RuntimeCallbacks>>,
}

/// A struct type.
#[derive(Default)]
pub struct StructRna {
    pub identifier: Str,
    pub flag: StructFlag,
    pub prop_tag_defines: Option<&'static [EnumPropertyItem]>,
    pub name: Str,
    pub description: Str,
    pub translation_context: Str,
    pub icon: i32,
    pub nameproperty: Option<PropId>,
    pub iteratorproperty: Option<PropId>,
    pub base: Option<StructId>,
    /// Groups properties of the struct it is nested in: both are the same data.
    pub nested: Option<StructId>,
    pub refine: Cb<f::StructRefine>,
    pub path: Cb<f::StructPath>,
    pub reg: Cb<f::StructRegister>,
    pub unreg: Cb<f::StructUnregister>,
    pub instance: Cb<f::StructInstance>,
    pub idproperties: Cb<f::IdProperties>,
    pub system_idproperties: Cb<f::IdProperties>,
    pub properties: Vec<PropId>,
    pub functions: Vec<FuncId>,
    /// `StructDefRNA`: the DNA struct, and where a derived struct's data is in its base's.
    pub dnaname: Str,
    pub dnafromname: Str,
    pub dnafromprop: Str,
}

/// A function.
#[derive(Default)]
pub struct FunctionRna {
    pub identifier: Str,
    pub flag: FunctionFlag,
    pub description: Str,
    /// The parameters, outputs and the return value among them.
    pub properties: Vec<PropId>,
    pub c_ret: Option<PropId>,
    /// The original's C++ function, and ours once ported.
    pub call: Cb<CallFn>,
    pub srna: Option<StructId>,
}

/// State of the definitions (`BlenderDefRNA`).
pub struct DefRna {
    pub laststruct: StructId,
    /// Errors the original reports and stops its build for.
    pub errors: Vec<String>,
    pub silent: bool,
    pub verify: bool,
    pub animate: bool,
    pub make_overridable: bool,
    pub fallback_update: (i32, Option<&'static str>),
    /// False once the definitions are finished; properties defined later are run time ones.
    pub preprocess: bool,
}

/// All of it: every struct type, property and function.
pub struct BlenderRna {
    pub structs: Vec<StructRna>,
    pub props: Vec<PropertyRna>,
    pub funcs: Vec<FunctionRna>,
    pub structs_map: FxHashMap<Str, StructId>,
    /// Properties by struct and identifier; the few hashes that collide are in `collisions`.
    lookup: FxHashMap<u64, PropId>,
    collisions: Vec<PropId>,
    pub def: DefRna,
    /// Given out for indices that don't exist, so that a stale index never stops the program.
    dummy: (StructRna, PropertyRna, FunctionRna),
}

impl PropertyKind {
    #[must_use]
    pub fn new(type_: PropertyType) -> PropertyKind {
        match type_ {
            PropertyType::Boolean => PropertyKind::Bool(BoolPropertyRna {
                get: cb(None),
                set: cb(None),
                getarray: cb(None),
                setarray: cb(None),
                get_default: cb(None),
                get_default_array: cb(None),
                defaultvalue: false,
                defaultarray: Cow::Borrowed(&[]),
            }),
            PropertyType::Int => PropertyKind::Int(IntPropertyRna {
                get: cb(None),
                set: cb(None),
                getarray: cb(None),
                setarray: cb(None),
                range: cb(None),
                ui_scale_type: PropertyScaleType::Linear,
                softmin: 0,
                softmax: 0,
                hardmin: 0,
                hardmax: 0,
                step: 0,
                get_default: cb(None),
                get_default_array: cb(None),
                defaultvalue: 0,
                defaultarray: Cow::Borrowed(&[]),
            }),
            PropertyType::Float => PropertyKind::Float(FloatPropertyRna {
                get: cb(None),
                set: cb(None),
                getarray: cb(None),
                setarray: cb(None),
                range: cb(None),
                ui_scale_type: PropertyScaleType::Linear,
                softmin: 0.0,
                softmax: 0.0,
                hardmin: 0.0,
                hardmax: 0.0,
                step: 0.0,
                precision: 0,
                get_default: cb(None),
                get_default_array: cb(None),
                defaultvalue: 0.0,
                defaultarray: Cow::Borrowed(&[]),
            }),
            PropertyType::String => PropertyKind::String(StringPropertyRna {
                get: cb(None),
                length: cb(None),
                set: cb(None),
                get_default: cb(None),
                search: cb(None),
                search_flag: 0,
                path_filter: cb(None),
                maxlength: 0,
                defaultvalue: Cow::Borrowed(""),
            }),
            PropertyType::Enum => PropertyKind::Enum(EnumPropertyRna {
                get: cb(None),
                set: cb(None),
                item_fn: cb(None),
                get_default: cb(None),
                item: None,
                defaultvalue: 0,
                native_enum_type: None,
            }),
            PropertyType::Pointer => PropertyKind::Pointer(PointerPropertyRna {
                get: cb(None),
                set: cb(None),
                type_fn: cb(None),
                poll: cb(None),
                id_default_session_uid: 0,
                pointer_type: None,
                pointer_type_name: None,
            }),
            PropertyType::Collection => PropertyKind::Collection(CollectionPropertyRna {
                begin: cb(None),
                next: cb(None),
                end: cb(None),
                get: cb(None),
                length: cb(None),
                lookupint: cb(None),
                lookupstring: cb(None),
                assignint: cb(None),
                item_type: None,
                item_type_name: None,
            }),
        }
    }
}

impl PropertyRna {
    #[must_use]
    pub fn new(identifier: Str, type_: PropertyType, subtype: PropertySubType, cont: Cont) -> PropertyRna {
        PropertyRna {
            name: identifier.clone(),
            identifier,
            flag: 0,
            flag_override: 0,
            flag_parameter: 0,
            flag_internal: 0,
            tags: 0,
            path_template_type: PropertyPathTemplateType::None,
            description: Cow::Borrowed(""),
            icon: 0,
            translation_context: Cow::Borrowed(crate::define::BLT_I18NCONTEXT_DEFAULT_BPYRNA),
            deprecated: None,
            type_,
            subtype,
            arraydimension: 0,
            arraylength: [0; RNA_MAX_ARRAY_DIMENSION],
            totarraylength: 0,
            noteflag: 0,
            rawtype: RawPropertyType::Unset,
            srna: None,
            srna_name: None,
            cont,
            funcs: CommonFuncs::default(),
            kind: PropertyKind::new(type_),
            def: PropertyDef::default(),
            dna: None,
            ex: None,
        }
    }

    /// Whether the property is an array, of fixed or dynamic length.
    #[must_use]
    pub fn is_array(&self) -> bool {
        self.funcs.getlength.is_some() || self.totarraylength > 0
    }
}

fn lookup_key(srna: StructId, identifier: &str) -> u64 {
    let mut h = FxHasher::default();
    srna.0.hash(&mut h);
    identifier.hash(&mut h);
    h.finish()
}

static EMPTY_STRUCT: LazyLock<StructRna> = LazyLock::new(StructRna::default);
static EMPTY_FUNCTION: LazyLock<FunctionRna> = LazyLock::new(FunctionRna::default);

fn empty_property() -> PropertyRna {
    PropertyRna::new(Cow::Borrowed(""), PropertyType::Boolean, PROP_NONE, Cont::Struct(StructId(u32::MAX)))
}

impl Default for BlenderRna {
    fn default() -> BlenderRna {
        BlenderRna::new()
    }
}

impl BlenderRna {
    /// `RNA_create`.
    #[must_use]
    pub fn new() -> BlenderRna {
        BlenderRna {
            structs: Vec::with_capacity(1200),
            props: Vec::with_capacity(20_000),
            funcs: Vec::with_capacity(1600),
            structs_map: FxHashMap::with_capacity_and_hasher(2048, rustc_hash::FxBuildHasher),
            lookup: FxHashMap::default(),
            collisions: Vec::new(),
            def: DefRna {
                laststruct: StructId(u32::MAX),
                errors: Vec::new(),
                silent: false,
                verify: true,
                animate: true,
                make_overridable: false,
                fallback_update: (0, None),
                preprocess: true,
            },
            dummy: (StructRna::default(), empty_property(), FunctionRna::default()),
        }
    }

    #[must_use]
    pub fn srna(&self, id: StructId) -> &StructRna {
        self.structs.get(id.0 as usize).unwrap_or(&EMPTY_STRUCT)
    }

    pub fn srna_mut(&mut self, id: StructId) -> &mut StructRna {
        self.structs.get_mut(id.0 as usize).unwrap_or(&mut self.dummy.0)
    }

    #[must_use]
    pub fn prop(&self, id: PropId) -> &PropertyRna {
        self.props.get(id.0 as usize).unwrap_or(&self.dummy.1)
    }

    pub fn prop_mut(&mut self, id: PropId) -> &mut PropertyRna {
        self.props.get_mut(id.0 as usize).unwrap_or(&mut self.dummy.1)
    }

    #[must_use]
    pub fn func(&self, id: FuncId) -> &FunctionRna {
        self.funcs.get(id.0 as usize).unwrap_or(&EMPTY_FUNCTION)
    }

    pub fn func_mut(&mut self, id: FuncId) -> &mut FunctionRna {
        self.funcs.get_mut(id.0 as usize).unwrap_or(&mut self.dummy.2)
    }

    /// `RNA_struct_find`: a struct in the public namespace by name.
    #[must_use]
    pub fn struct_find(&self, identifier: &str) -> Option<StructId> {
        self.structs_map.get(identifier).copied()
    }

    /// The struct or function's identifier (`CONTAINER_RNA_ID`).
    #[must_use]
    pub fn cont_identifier(&self, cont: Cont) -> &str {
        match cont {
            Cont::Struct(s) => &self.srna(s).identifier,
            Cont::Func(f) => &self.func(f).identifier,
        }
    }

    #[must_use]
    pub fn cont_properties(&self, cont: Cont) -> &[PropId] {
        match cont {
            Cont::Struct(s) => &self.srna(s).properties,
            Cont::Func(f) => &self.func(f).properties,
        }
    }

    /// Puts a property in the struct's lookup (`prop_lookup_set`).
    pub(crate) fn lookup_add(&mut self, srna: StructId, prop: PropId) {
        let key = lookup_key(srna, &self.prop(prop).identifier);
        match self.lookup.get(&key) {
            Some(&other) if other != prop => {
                let same = self.prop(other).cont == Cont::Struct(srna)
                    && self.prop(other).identifier == self.prop(prop).identifier;
                if same {
                    self.lookup.insert(key, prop);
                } else {
                    self.collisions.push(prop);
                }
            }
            _ => {
                self.lookup.insert(key, prop);
            }
        }
    }

    pub(crate) fn lookup_remove(&mut self, srna: StructId, prop: PropId) {
        let key = lookup_key(srna, &self.prop(prop).identifier);
        if self.lookup.get(&key) == Some(&prop) {
            self.lookup.remove(&key);
            // A property that collided with the one removed takes its place.
            let next = self.collisions.iter().position(|&p| {
                let q = self.prop(p);
                matches!(q.cont, Cont::Struct(s) if lookup_key(s, &q.identifier) == key)
            });
            if let Some(i) = next {
                let p = self.collisions.remove(i);
                self.lookup.insert(key, p);
            }
        }
        self.collisions.retain(|&p| p != prop);
    }

    /// `RNA_struct_type_find_property_no_base`.
    #[must_use]
    pub fn struct_find_property_no_base(&self, srna: StructId, identifier: &str) -> Option<PropId> {
        let is = |p: PropId| {
            let q = self.prop(p);
            q.cont == Cont::Struct(srna) && q.identifier == identifier
        };
        let found = self.lookup.get(&lookup_key(srna, identifier)).copied()?;
        if is(found) { Some(found) } else { self.collisions.iter().copied().find(|&p| is(p)) }
    }

    /// `RNA_struct_type_find_property`: in the struct or those it derives from.
    #[must_use]
    pub fn struct_find_property(&self, srna: StructId, identifier: &str) -> Option<PropId> {
        let mut s = Some(srna);
        while let Some(id) = s {
            if let Some(p) = self.struct_find_property_no_base(id, identifier) {
                return Some(p);
            }
            s = self.srna(id).base;
        }
        None
    }

    /// `RNA_struct_find_function`.
    #[must_use]
    pub fn struct_find_function(&self, srna: StructId, identifier: &str) -> Option<FuncId> {
        let mut s = Some(srna);
        while let Some(id) = s {
            let t = self.srna(id);
            if let Some(&f) = t.functions.iter().find(|&&f| self.func(f).identifier == identifier) {
                return Some(f);
            }
            s = t.base;
        }
        None
    }

    /// `RNA_struct_is_a`: whether `srna` is `base` or derives from it.
    #[must_use]
    pub fn struct_is_a(&self, srna: StructId, base: StructId) -> bool {
        let mut s = Some(srna);
        while let Some(id) = s {
            if id == base {
                return true;
            }
            s = self.srna(id).base;
        }
        false
    }

    /// `RNA_struct_is_ID`.
    #[must_use]
    pub fn struct_is_id(&self, srna: StructId) -> bool {
        self.srna(srna).flag & STRUCT_ID != 0
    }

    /// The properties of a struct and of those it derives from, the furthest base's first, as
    /// `bl_rna.properties` gives them.
    #[must_use]
    pub fn struct_properties(&self, srna: StructId) -> Vec<PropId> {
        let mut chain = Vec::new();
        let mut s = Some(srna);
        while let Some(id) = s {
            chain.push(id);
            s = self.srna(id).base;
        }
        chain.iter().rev().flat_map(|&id| self.srna(id).properties.iter().copied()).collect()
    }
}
