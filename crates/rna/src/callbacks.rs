// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the callback types of source/blender/makesrna/RNA_types.hh and
// source/blender/makesrna/intern/rna_internal_types.hh (v5.3.1).

//! The callbacks of properties, structs and functions, by the names the definitions give them.
//!
//! Definitions name callbacks as the original's do (`"rna_Object_active_shape_key_get"`). When
//! they are finished, each name is looked up in a [`Registry`] of what is ported. A name that
//! isn't there stays a **seam**: using the property answers [`RnaError::NotPorted`] with that
//! name, never a guess, and [`crate::BlenderRna::seams`] lists them all.

use crate::context::{CollectionPropertyIterator, ParameterList, PointerRna, PropRef, Rna};
use crate::data::DataPtr;
use crate::internal_types::{PropId, StructId};
use crate::types::{EnumPropertyItem, Str};
use rustc_hash::FxHashMap;
use std::borrow::Cow;

/// Why a value could not be read or written.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum RnaError {
    /// The callback of this name isn't ported yet.
    NotPorted(Str),
    /// The property's struct exists only while the original runs (it isn't in DNA) and has no
    /// Rust counterpart yet: `struct.member`.
    NotInDna(String),
    /// The pointer's data isn't there.
    NoData,
    /// The property isn't of the type asked for.
    WrongType,
    /// The property or the data can't be written.
    ReadOnly,
}

impl std::fmt::Display for RnaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RnaError::NotPorted(name) => write!(f, "{name} is not ported yet"),
            RnaError::NotInDna(name) => write!(f, "{name} is not stored in files and has no counterpart yet"),
            RnaError::NoData => f.write_str("the data is not there"),
            RnaError::WrongType => f.write_str("the property is of another type"),
            RnaError::ReadOnly => f.write_str("read-only"),
        }
    }
}

impl std::error::Error for RnaError {}

pub type Res<T> = Result<T, RnaError>;

/// The limits of a number: hard, then soft.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Range<T> {
    pub min: T,
    pub max: T,
    pub softmin: T,
    pub softmax: T,
}

pub type BoolGet = fn(&Rna, &PointerRna) -> Res<bool>;
pub type BoolSet = fn(&mut Rna, &PointerRna, bool) -> Res<()>;
pub type BoolArrayGet = fn(&Rna, &PointerRna, &mut [bool]) -> Res<()>;
pub type BoolArraySet = fn(&mut Rna, &PointerRna, &[bool]) -> Res<()>;
pub type BoolGetDefault = fn(&Rna, &PointerRna, PropId) -> Res<bool>;
pub type BoolArrayGetDefault = fn(&Rna, &PointerRna, PropId, &mut [bool]) -> Res<()>;
pub type IntGet = fn(&Rna, &PointerRna) -> Res<i32>;
pub type IntSet = fn(&mut Rna, &PointerRna, i32) -> Res<()>;
pub type IntArrayGet = fn(&Rna, &PointerRna, &mut [i32]) -> Res<()>;
pub type IntArraySet = fn(&mut Rna, &PointerRna, &[i32]) -> Res<()>;
pub type IntRange = fn(&Rna, &PointerRna, &mut Range<i32>) -> Res<()>;
pub type IntGetDefault = fn(&Rna, &PointerRna, PropId) -> Res<i32>;
pub type IntArrayGetDefault = fn(&Rna, &PointerRna, PropId, &mut [i32]) -> Res<()>;
pub type FloatGet = fn(&Rna, &PointerRna) -> Res<f32>;
pub type FloatSet = fn(&mut Rna, &PointerRna, f32) -> Res<()>;
pub type FloatArrayGet = fn(&Rna, &PointerRna, &mut [f32]) -> Res<()>;
pub type FloatArraySet = fn(&mut Rna, &PointerRna, &[f32]) -> Res<()>;
pub type FloatRange = fn(&Rna, &PointerRna, &mut Range<f32>) -> Res<()>;
pub type FloatGetDefault = fn(&Rna, &PointerRna, PropId) -> Res<f32>;
pub type FloatArrayGetDefault = fn(&Rna, &PointerRna, PropId, &mut [f32]) -> Res<()>;
/// Strings are bytes: most are UTF-8, paths and [`crate::PROP_BYTESTRING`] need not be.
pub type StringGet = fn(&Rna, &PointerRna) -> Res<Vec<u8>>;
pub type StringLength = fn(&Rna, &PointerRna) -> Res<usize>;
pub type StringSet = fn(&mut Rna, &PointerRna, &[u8]) -> Res<()>;
pub type StringGetDefault = fn(&Rna, &PointerRna, PropId) -> Res<Vec<u8>>;
/// One suggestion of a string's search.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct StringSearchItem {
    pub text: String,
    pub info: Option<String>,
    pub icon_id: Option<i32>,
}
pub type StringSearch = fn(&Rna, &PointerRna, PropId, &str) -> Res<Vec<StringSearchItem>>;
pub type StringPathFilter = fn(&Rna, &PointerRna, PropId) -> Res<Option<String>>;
pub type EnumGet = fn(&Rna, &PointerRna) -> Res<i32>;
pub type EnumSet = fn(&mut Rna, &PointerRna, i32) -> Res<()>;
pub type EnumItems = fn(&Rna, &PointerRna, PropId) -> Res<Cow<'static, [EnumPropertyItem]>>;
pub type EnumGetDefault = fn(&Rna, &PointerRna, PropId) -> Res<i32>;
pub type PointerGet = fn(&Rna, &PointerRna) -> Res<PointerRna>;
pub type PointerSet = fn(&mut Rna, &PointerRna, &PointerRna) -> Res<()>;
pub type PointerType = fn(&Rna, &PointerRna) -> Res<Option<StructId>>;
pub type PointerPoll = fn(&Rna, &PointerRna, &PointerRna) -> Res<bool>;
pub type CollectionBegin = fn(&Rna, &mut CollectionPropertyIterator, &PointerRna) -> Res<()>;
pub type CollectionNext = fn(&Rna, &mut CollectionPropertyIterator) -> Res<()>;
pub type CollectionEnd = fn(&Rna, &mut CollectionPropertyIterator) -> Res<()>;
pub type CollectionGet = fn(&Rna, &CollectionPropertyIterator) -> Res<PointerRna>;
pub type CollectionLength = fn(&Rna, &PointerRna) -> Res<i32>;
pub type CollectionLookupInt = fn(&Rna, &PointerRna, i32) -> Res<Option<PointerRna>>;
pub type CollectionLookupString = fn(&Rna, &PointerRna, &str) -> Res<Option<PointerRna>>;
pub type CollectionAssignInt = fn(&mut Rna, &PointerRna, i32, &PointerRna) -> Res<bool>;
pub type ArrayLengthGet = fn(&Rna, &PointerRna, &mut [i32; 3]) -> Res<i32>;
pub type Update = fn(&mut Rna, &PointerRna, PropRef) -> Res<()>;
/// The flag ([`crate::PROP_EDITABLE`] or not) and why not.
pub type Editable = fn(&Rna, &PointerRna) -> Res<(u32, Option<&'static str>)>;
pub type ItemEditable = fn(&Rna, &PointerRna, i32) -> Res<u32>;
pub type UiName = fn(&Rna, &PointerRna, PropId, bool) -> Res<Str>;
pub type StructRefine = fn(&Rna, &PointerRna) -> Res<StructId>;
pub type StructPath = fn(&Rna, &PointerRna) -> Res<Option<String>>;
/// Where a struct's root group of ID properties is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IdPropsAt {
    /// Behind the pointer at this place, null until there is one.
    Pointer(DataPtr),
    /// The data is itself the group (groups Python defines).
    Group(DataPtr),
}
pub type IdProperties = fn(&Rna, &PointerRna) -> Res<IdPropsAt>;
pub type CallFn = fn(&mut Rna, &PointerRna, &mut ParameterList) -> Res<()>;

/// Library overrides (`rna_access_compare_override.cc`) and the registration of Python classes
/// aren't ported: their callbacks are kept by name only until their types exist.
#[derive(Clone, Copy, Debug)]
pub enum NotYet {}
pub type OverrideDiff = NotYet;
pub type OverrideStore = NotYet;
pub type OverrideApply = NotYet;
pub type StructRegister = NotYet;
pub type StructUnregister = NotYet;
pub type StructInstance = NotYet;

/// A callback as a definition names it, with the function once it is found.
#[derive(Debug)]
pub struct Cb<F> {
    pub name: Option<&'static str>,
    pub func: Option<F>,
}

impl<F: Copy> Clone for Cb<F> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<F: Copy> Copy for Cb<F> {}

impl<F> Default for Cb<F> {
    fn default() -> Self {
        Cb { name: None, func: None }
    }
}

/// A callback by name, or none.
#[must_use]
pub const fn cb<F: Copy>(name: Option<&'static str>) -> Cb<F> {
    Cb { name, func: None }
}

impl<F: Copy> Cb<F> {
    /// Whether the definition has this callback (ported or not).
    #[must_use]
    pub fn is_some(&self) -> bool {
        self.name.is_some()
    }

    /// The function; `Ok(None)` without a callback, [`RnaError::NotPorted`] for a seam.
    pub fn get(&self) -> Res<Option<F>> {
        match (self.name, self.func) {
            (None, _) => Ok(None),
            (_, Some(f)) => Ok(Some(f)),
            (Some(name), None) => Err(RnaError::NotPorted(Cow::Borrowed(name))),
        }
    }
}

/// Callbacks of properties defined at run time (by Python): the getters, setters, transforms,
/// updates and polls `bpy.props` stores with a property (`BPyPropStore`). Each answers `None` for
/// what it doesn't define.
#[allow(unused_variables)]
pub trait RuntimeCallbacks: Send + Sync {
    fn bool_get(&self, rna: &Rna, ptr: &PointerRna, prop: PropId) -> Option<bool> {
        None
    }
    fn bool_set(&self, rna: &mut Rna, ptr: &PointerRna, prop: PropId, value: bool) -> Option<()> {
        None
    }
    fn bool_array_get(&self, rna: &Rna, ptr: &PointerRna, prop: PropId, values: &mut [bool]) -> Option<()> {
        None
    }
    fn bool_array_set(&self, rna: &mut Rna, ptr: &PointerRna, prop: PropId, values: &[bool]) -> Option<()> {
        None
    }
    fn int_get(&self, rna: &Rna, ptr: &PointerRna, prop: PropId) -> Option<i32> {
        None
    }
    fn int_set(&self, rna: &mut Rna, ptr: &PointerRna, prop: PropId, value: i32) -> Option<()> {
        None
    }
    fn int_array_get(&self, rna: &Rna, ptr: &PointerRna, prop: PropId, values: &mut [i32]) -> Option<()> {
        None
    }
    fn int_array_set(&self, rna: &mut Rna, ptr: &PointerRna, prop: PropId, values: &[i32]) -> Option<()> {
        None
    }
    fn float_get(&self, rna: &Rna, ptr: &PointerRna, prop: PropId) -> Option<f32> {
        None
    }
    fn float_set(&self, rna: &mut Rna, ptr: &PointerRna, prop: PropId, value: f32) -> Option<()> {
        None
    }
    fn float_array_get(&self, rna: &Rna, ptr: &PointerRna, prop: PropId, values: &mut [f32]) -> Option<()> {
        None
    }
    fn float_array_set(&self, rna: &mut Rna, ptr: &PointerRna, prop: PropId, values: &[f32]) -> Option<()> {
        None
    }
    fn string_get(&self, rna: &Rna, ptr: &PointerRna, prop: PropId) -> Option<Vec<u8>> {
        None
    }
    fn string_set(&self, rna: &mut Rna, ptr: &PointerRna, prop: PropId, value: &[u8]) -> Option<()> {
        None
    }
    fn enum_get(&self, rna: &Rna, ptr: &PointerRna, prop: PropId) -> Option<i32> {
        None
    }
    fn enum_set(&self, rna: &mut Rna, ptr: &PointerRna, prop: PropId, value: i32) -> Option<()> {
        None
    }
    fn enum_items(&self, rna: &Rna, ptr: &PointerRna, prop: PropId) -> Option<Vec<EnumPropertyItem>> {
        None
    }
    /// Whether the property has a getter or setter of its own; it isn't stored then.
    fn has_accessors(&self) -> bool {
        false
    }
    fn update(&self, rna: &mut Rna, ptr: &PointerRna, prop: PropId) {}
    fn pointer_poll(&self, rna: &Rna, ptr: &PointerRna, value: &PointerRna, prop: PropId) -> Option<bool> {
        None
    }
}

macro_rules! func_enum {
    ($($name:ident),* $(,)?) => {
        /// A ported callback, for the [`Registry`].
        #[derive(Clone, Copy)]
        pub enum Func {
            $($name($name)),*
        }

        $(
            #[doc(hidden)]
            impl FindFunc<$name> for tags::$name {
                fn find(func: Func) -> Option<$name> {
                    if let Func::$name(f) = func { Some(f) } else { None }
                }
            }
        )*

        /// The kinds of [`Func`] as types, to look one up by.
        pub mod tags {
            $(pub enum $name {})*
        }
    };
}

/// Takes the function of one kind out of a [`Func`].
pub trait FindFunc<F> {
    fn find(func: Func) -> Option<F>;
}

func_enum!(
    BoolGet,
    BoolSet,
    BoolArrayGet,
    BoolArraySet,
    BoolGetDefault,
    BoolArrayGetDefault,
    IntGet,
    IntSet,
    IntArrayGet,
    IntArraySet,
    IntRange,
    IntGetDefault,
    IntArrayGetDefault,
    FloatGet,
    FloatSet,
    FloatArrayGet,
    FloatArraySet,
    FloatRange,
    FloatGetDefault,
    FloatArrayGetDefault,
    StringGet,
    StringLength,
    StringSet,
    StringGetDefault,
    StringSearch,
    StringPathFilter,
    EnumGet,
    EnumSet,
    EnumItems,
    EnumGetDefault,
    PointerGet,
    PointerSet,
    PointerType,
    PointerPoll,
    CollectionBegin,
    CollectionNext,
    CollectionEnd,
    CollectionGet,
    CollectionLength,
    CollectionLookupInt,
    CollectionLookupString,
    CollectionAssignInt,
    ArrayLengthGet,
    Update,
    Editable,
    ItemEditable,
    UiName,
    StructRefine,
    StructPath,
    IdProperties,
    CallFn,
);

/// What is ported of the callbacks, by name.
#[derive(Default)]
pub struct Registry {
    map: FxHashMap<&'static str, Func>,
}

impl Registry {
    #[must_use]
    pub fn new() -> Registry {
        Registry::default()
    }

    pub fn add(&mut self, funcs: &[(&'static str, Func)]) {
        self.map.extend(funcs.iter().copied());
    }

    #[must_use]
    pub fn get(&self, name: &str) -> Option<Func> {
        self.map.get(name).copied()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.map.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Looks a definition's callback up. `Err` names a callback of another kind.
    pub fn resolve<T: FindFunc<F>, F: Copy>(&self, cb: &mut Cb<F>) -> Result<(), &'static str> {
        let Some(name) = cb.name else { return Ok(()) };
        let Some(func) = self.map.get(name) else { return Ok(()) };
        // An enum may share its functions with a number.
        cb.func = T::find(*func).or_else(|| match *func {
            Func::IntGet(f) => T::find(Func::EnumGet(f)),
            Func::IntSet(f) => T::find(Func::EnumSet(f)),
            _ => None,
        });
        if cb.func.is_some() { Ok(()) } else { Err(name) }
    }
}

/// Registers functions under the names the definitions use: `funcs!(BoolGet: rna_a_get, ...)`.
#[macro_export]
macro_rules! funcs {
    ($($kind:ident: $($name:ident),+);* $(;)?) => {
        &[$($((stringify!($name), $crate::Func::$kind($name))),+),*]
    };
}
