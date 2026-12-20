// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/makesrna.cc (v5.3.1): rna_auto_types,
// rna_set_raw_property, rna_def_property_funcs and what rna_generate_property adds. Where the
// original writes C++ that reads and writes DNA members, the place of the member is worked out.

//! Finishing the definitions: types found by name, DNA members by offset, callbacks by name.

use crate::callbacks::{FindFunc, Registry, RnaError, tags};
use crate::define_sdna::{is_dnatype_boolean_compat, is_dnatype_float_compat, is_dnatype_int_compat};
use crate::dna_info::DnaInfo;
use crate::internal_types::{BlenderRna, Cont, DnaAccess, PropId, PropertyDef, PropertyKind, PropertyRna, StructId};
use crate::types::*;
use makesdna::Prim;
use rustc_hash::FxHashMap;
use std::borrow::Cow;

/// Screens and collections have another name in DNA.
fn dna_name_of(name: &mut Str) {
    let dna = match &**name {
        "Screen" => "bScreen",
        "Group" => "Collection",
        "GroupObject" => "CollectionObject",
        _ => return,
    };
    *name = Cow::Borrowed(dna);
}

/// `rna_set_raw_property`: the numbers behind a property that is just a DNA member.
fn raw_type(def: &PropertyDef, type_: PropertyType) -> Option<RawPropertyType> {
    if def.dnapointerlevel != 0 || def.dnaname.is_empty() || def.dnastructname.is_empty() {
        return None;
    }
    let boolean = type_ == PROP_BOOLEAN;
    Some(match &*def.dnatype {
        "char" | "int8_t" | "uchar" if boolean => RawPropertyType::Boolean,
        "char" => RawPropertyType::Char,
        "int8_t" => RawPropertyType::Int8,
        "uchar" => RawPropertyType::UInt8,
        "short" => RawPropertyType::Short,
        "ushort" => RawPropertyType::UInt16,
        "int" => RawPropertyType::Int,
        "float" => RawPropertyType::Float,
        "double" => RawPropertyType::Double,
        "int64_t" => RawPropertyType::Int64,
        "uint64_t" => RawPropertyType::UInt64,
        _ => return None,
    })
}

/// Where the member `path` of `structname` is, from the struct's address.
fn dna_access(info: &'static DnaInfo, structname: &str, path: &str) -> Option<DnaAccess> {
    let mut out = DnaAccess {
        offset: 0,
        derefs: Vec::new(),
        prim: Prim::Other,
        elem_size: 0,
        size: 0,
        sdna_struct: None,
        pointer_level: 0,
        array_length: 0,
        length: None,
    };
    let mut structname = structname;
    let mut rest = path;
    loop {
        let end = rest.find(['.', '-']).unwrap_or(rest.len());
        let (part, after) = rest.split_at(end);
        let (name, index) = part.split_once('[').map_or((part, None), |(n, i)| (n, Some(i)));
        let found = info.find_member(structname, name, None).ok()?;
        let m = found.member;
        let mut offset = m.offset;
        let mut size = m.size;
        if let Some(index) = index {
            // One element, or one row when the array has more dimensions.
            let i: usize = index.strip_suffix(']')?.parse().ok()?;
            let dims = m.full_name.matches('[').count();
            let first: usize = m.full_name.split_once('[')?.1.split(']').next()?.parse().ok()?;
            let row = if dims > 1 { m.size / first.max(1) } else { m.elem_size };
            offset += i * row;
            size = row;
        }
        match out.derefs.last_mut() {
            Some(d) => *d += offset as u32,
            None => out.offset += offset as u32,
        }
        if after.is_empty() {
            out.prim = match info.type_name(m) {
                _ if m.is_pointer => Prim::Other,
                // `char` is unsigned in the original (see `dnatype_primitive_info`).
                "char" => Prim::U8,
                _ => m.prim,
            };
            out.elem_size = m.elem_size as u32;
            out.size = size as u32;
            out.sdna_struct = info.member_struct(m).map(|i| i as u32);
            out.pointer_level = found.pointer_level as u8;
            out.array_length = if index.is_some() { 0 } else { m.array_len as u32 };
            return Some(out);
        }
        structname = info.type_name(m);
        rest = if let Some(r) = after.strip_prefix("->") {
            out.derefs.push(0);
            r
        } else {
            after.strip_prefix('.')?
        };
    }
}

/// The member a property is, seen from the struct its pointers are at.
fn property_access(info: &'static DnaInfo, def: &PropertyDef) -> Option<DnaAccess> {
    if def.dnatype.is_empty() || def.dnaname.is_empty() {
        return None;
    }
    let from = if def.dnastructfromname.is_empty() || def.dnastructfromprop.is_empty() {
        None
    } else {
        // A derived struct's data hangs off a pointer of its base's.
        Some(dna_access(info, &def.dnastructfromname, &def.dnastructfromprop)?)
    };
    let through = |a: DnaAccess| match &from {
        None => a,
        Some(f) => {
            let mut derefs = f.derefs.clone();
            derefs.push(a.offset);
            derefs.extend(&a.derefs);
            DnaAccess { offset: f.offset, derefs, ..a }
        }
    };
    let mut access = through(dna_access(info, &def.dnastructname, &def.dnaname)?);
    if !def.dnalengthname.is_empty() {
        access.length = Some(Box::new(through(dna_access(info, &def.dnastructname, &def.dnalengthname)?)));
    }
    Some(access)
}

/// `rna_float_print`: the original writes its definitions as C++ with ten decimals, so numbers
/// that need more are a little off in the program.
fn printed(v: &mut f32) {
    let whole = v.abs() < i64::MAX as f32 && v.trunc() == *v;
    if !whole && v.is_finite() && v.abs() != f32::MAX {
        *v = format!("{v:.10}").parse().unwrap_or(*v);
    }
}

fn print_floats(p: &mut PropertyRna) {
    let PropertyKind::Float(f) = &mut p.kind else { return };
    for v in [&mut f.softmin, &mut f.softmax, &mut f.hardmin, &mut f.hardmax, &mut f.step, &mut f.defaultvalue] {
        printed(v);
    }
    let off = |v: &f32| {
        let mut w = *v;
        printed(&mut w);
        w.to_bits() != v.to_bits()
    };
    if f.defaultarray.iter().any(off) {
        f.defaultarray.to_mut().iter_mut().for_each(printed);
    }
}

fn resolve<T: FindFunc<F>, F: Copy>(
    registry: &Registry,
    errors: &mut Vec<String>,
    callback: &mut crate::callbacks::Cb<F>,
) {
    if let Err(name) = registry.resolve::<T, F>(callback) {
        errors.push(format!("{name} is registered as another kind of callback"));
    }
}

macro_rules! resolve_all {
    ($registry:expr, $errors:expr; $($field:expr => $tag:ident),* $(,)?) => {{
        $(resolve::<tags::$tag, _>($registry, $errors, &mut $field);)*
    }};
}

fn resolve_property(p: &mut PropertyRna, r: &Registry, e: &mut Vec<String>) {
    resolve_all!(r, e;
        p.funcs.getlength => ArrayLengthGet,
        p.funcs.update => Update,
        p.funcs.editable => Editable,
        p.funcs.itemeditable => ItemEditable,
        p.funcs.ui_name_func => UiName,
        p.funcs.ui_description_func => UiName,
    );
    match &mut p.kind {
        PropertyKind::Bool(k) => resolve_all!(r, e;
            k.get => BoolGet,
            k.set => BoolSet,
            k.getarray => BoolArrayGet,
            k.setarray => BoolArraySet,
            k.get_default => BoolGetDefault,
            k.get_default_array => BoolArrayGetDefault,
        ),
        PropertyKind::Int(k) => resolve_all!(r, e;
            k.get => IntGet,
            k.set => IntSet,
            k.getarray => IntArrayGet,
            k.setarray => IntArraySet,
            k.range => IntRange,
            k.get_default => IntGetDefault,
            k.get_default_array => IntArrayGetDefault,
        ),
        PropertyKind::Float(k) => resolve_all!(r, e;
            k.get => FloatGet,
            k.set => FloatSet,
            k.getarray => FloatArrayGet,
            k.setarray => FloatArraySet,
            k.range => FloatRange,
            k.get_default => FloatGetDefault,
            k.get_default_array => FloatArrayGetDefault,
        ),
        PropertyKind::String(k) => resolve_all!(r, e;
            k.get => StringGet,
            k.length => StringLength,
            k.set => StringSet,
            k.get_default => StringGetDefault,
            k.search => StringSearch,
            k.path_filter => StringPathFilter,
        ),
        PropertyKind::Enum(k) => resolve_all!(r, e;
            k.get => EnumGet,
            k.set => EnumSet,
            k.item_fn => EnumItems,
            k.get_default => EnumGetDefault,
        ),
        PropertyKind::Pointer(k) => resolve_all!(r, e;
            k.get => PointerGet,
            k.set => PointerSet,
            k.type_fn => PointerType,
            k.poll => PointerPoll,
        ),
        PropertyKind::Collection(k) => resolve_all!(r, e;
            k.begin => CollectionBegin,
            k.next => CollectionNext,
            k.end => CollectionEnd,
            k.get => CollectionGet,
            k.length => CollectionLength,
            k.lookupint => CollectionLookupInt,
            k.lookupstring => CollectionLookupString,
            k.assignint => CollectionAssignInt,
        ),
    }
}

/// Every callback name of a property, with whether it is ported. The callbacks for a string's
/// length and for ending an iteration have nothing to do here: strings know their length and
/// iterators free themselves.
fn property_callbacks(p: &PropertyRna) -> Vec<(&'static str, bool)> {
    let mut out = Vec::new();
    macro_rules! list {
        ($($field:expr),* $(,)?) => {{
            $(if let Some(name) = $field.name {
                out.push((name, $field.func.is_some()));
            })*
        }};
    }
    let f = &p.funcs;
    list!(
        f.getlength,
        f.update,
        f.editable,
        f.itemeditable,
        f.ui_name_func,
        f.ui_description_func,
        f.override_diff,
        f.override_store,
        f.override_apply,
    );
    match &p.kind {
        PropertyKind::Bool(k) => {
            list!(k.get, k.set, k.getarray, k.setarray, k.get_default, k.get_default_array);
        }
        PropertyKind::Int(k) => {
            list!(k.get, k.set, k.getarray, k.setarray, k.range, k.get_default, k.get_default_array);
        }
        PropertyKind::Float(k) => {
            list!(k.get, k.set, k.getarray, k.setarray, k.range, k.get_default, k.get_default_array);
        }
        PropertyKind::String(k) => list!(k.get, k.set, k.get_default, k.search, k.path_filter),
        PropertyKind::Enum(k) => list!(k.get, k.set, k.item_fn, k.get_default),
        PropertyKind::Pointer(k) => list!(k.get, k.set, k.type_fn, k.poll),
        PropertyKind::Collection(k) => {
            list!(k.begin, k.next, k.get, k.length, k.lookupint, k.lookupstring, k.assignint);
        }
    }
    out
}

impl BlenderRna {
    /// Ends the definitions (what `rna_preprocess` does after running them all): properties get
    /// their types, their place in DNA and their callbacks from `registry`. Properties defined
    /// later are run time ones.
    pub fn finish(&mut self, registry: &Registry) {
        for s in &mut self.structs {
            dna_name_of(&mut s.dnaname);
            // `makesrna` doesn't write a struct's tags: only types registered later have them.
            s.prop_tag_defines = None;
        }
        // `rna_find_type`: the first struct defined for a DNA struct.
        let mut by_dna: FxHashMap<Str, StructId> = FxHashMap::default();
        for (i, s) in self.structs.iter().enumerate() {
            by_dna.entry(s.dnaname.clone()).or_insert(StructId(i as u32));
        }
        let mut errors = Vec::new();
        let mut props = std::mem::take(&mut self.props);
        for p in &mut props {
            self.finish_property(p, &by_dna, registry, &mut errors);
        }
        self.props = props;
        for i in 0..self.structs.len() as u32 {
            let s = self.srna_mut(StructId(i));
            resolve_all!(registry, &mut errors;
                s.refine => StructRefine,
                s.path => StructPath,
                s.idproperties => IdProperties,
                s.system_idproperties => IdProperties,
            );
        }
        for f in &mut self.funcs {
            resolve_all!(registry, &mut errors; f.call => CallFn);
        }
        self.def.errors.append(&mut errors);
        self.def.preprocess = false;
    }

    fn finish_property(
        &self,
        p: &mut PropertyRna,
        by_dna: &FxHashMap<Str, StructId>,
        registry: &Registry,
        errors: &mut Vec<String>,
    ) {
        dna_name_of(&mut p.def.dnastructname);
        let name = || format!("{}.{}", self.cont_identifier(p.cont), p.identifier);
        let find = |type_name: &'static str, errors: &mut Vec<String>| {
            let found = self.struct_find(type_name);
            if found.is_none() {
                errors.push(format!("{}: struct type \"{type_name}\" not found", name()));
            }
            found
        };
        let editable = p.flag & PROP_EDITABLE != 0;
        let mut item_type = None;
        match &mut p.kind {
            PropertyKind::Pointer(k) => {
                k.pointer_type = match k.pointer_type_name {
                    Some(t) => find(t, errors),
                    None if k.get.is_some() || p.def.dnatype.is_empty() => None,
                    None => by_dna.get(&p.def.dnatype).copied(),
                };
                item_type = k.pointer_type;
                if item_type.is_none() {
                    errors.push(format!("{}, pointer must have a struct type.", name()));
                }
                if !editable && k.set.is_some() {
                    errors.push(format!("{}, is read-only but has defines a \"set\" callback.", name()));
                }
            }
            PropertyKind::Collection(k) => {
                k.item_type = match k.item_type_name {
                    Some(t) => find(t, errors),
                    None if k.get.is_some() || p.def.dnatype != "ListBase" => None,
                    None => by_dna.get(&p.def.dnatype).copied(),
                };
                item_type = k.item_type;
                if item_type.is_none() {
                    errors.push(format!("{}, collection must have a struct type.", name()));
                }
                if k.next.name == Some("rna_iterator_array_next") && k.get.name == Some("rna_iterator_array_get") {
                    p.flag_internal |= PROP_INTERN_RAW_ARRAY;
                }
            }
            _ => {}
        }
        if let Some(t) = item_type {
            let flag = self.srna(t).flag;
            let forced = |f| p.flag_internal & f != 0;
            if p.type_ == PROP_POINTER
                && flag & STRUCT_ID_REFCOUNT != 0
                && !p.def.dnatype.is_empty()
                && !forced(PROP_INTERN_PTR_ID_REFCOUNT_FORCED)
            {
                p.flag |= PROP_ID_REFCOUNT;
            }
            if flag & STRUCT_ID != 0 && !forced(PROP_INTERN_PTR_OWNERSHIP_FORCED) {
                p.flag |= PROP_PTR_NO_OWNERSHIP;
            }
        }
        if let Some(t) = p.srna_name {
            p.srna = find(t, errors);
        }
        if matches!(p.cont, Cont::Struct(_)) {
            self.finish_dna(p, errors);
        }
        print_floats(p);
        resolve_property(p, registry, errors);
    }

    /// The member behind a struct's property, and the checks of `rna_def_property_get_func`.
    fn finish_dna(&self, p: &mut PropertyRna, errors: &mut Vec<String>) {
        let name = || format!("{}.{}", self.cont_identifier(p.cont), p.identifier);
        let array = p.arraydimension != 0;
        let (own_get, own_set) = match &p.kind {
            PropertyKind::Bool(k) if array => (k.getarray.is_some(), k.setarray.is_some()),
            PropertyKind::Bool(k) => (k.get.is_some(), k.set.is_some()),
            PropertyKind::Int(k) if array => (k.getarray.is_some(), k.setarray.is_some()),
            PropertyKind::Int(k) => (k.get.is_some(), k.set.is_some()),
            PropertyKind::Float(k) if array => (k.getarray.is_some(), k.setarray.is_some()),
            PropertyKind::Float(k) => (k.get.is_some(), k.set.is_some()),
            PropertyKind::String(k) => (k.get.is_some() && k.length.is_some(), k.set.is_some()),
            PropertyKind::Enum(k) => (k.get.is_some(), k.set.is_some()),
            PropertyKind::Pointer(k) => (k.get.is_some(), k.set.is_some()),
            PropertyKind::Collection(k) => (k.begin.is_some(), true),
        };
        let editable = p.flag & PROP_EDITABLE != 0;
        if own_set && !editable && p.type_ != PROP_COLLECTION {
            errors.push(format!("{}, is read-only but has defines a \"set\" callback.", name()));
        }
        let needs_dna = !own_get || (editable && !own_set && p.type_ != PROP_COLLECTION);
        // Values stored as ID properties have no member.
        let needs_dna = needs_dna && p.flag & PROP_IDPROPERTY == 0;
        if needs_dna && (p.def.dnastructname.is_empty() || p.def.dnaname.is_empty()) {
            errors.push(format!("{} has no valid dna info.", name()));
        }
        if !own_get && !p.def.dnatype.is_empty() {
            let t = &p.def.dnatype;
            let ok = match p.type_ {
                PROP_FLOAT => is_dnatype_float_compat(t) || p.subtype == PROP_COLOR_GAMMA,
                PROP_BOOLEAN => is_dnatype_boolean_compat(t),
                PROP_INT | PROP_ENUM => is_dnatype_int_compat(t),
                _ => true,
            };
            if !ok {
                errors.push(format!("{} is a '{t}' but wrapped as type '{:?}'.", name(), p.type_));
            }
        }
        let raw = match p.type_ {
            PROP_BOOLEAN => !array && p.def.booleanbit == 0,
            PROP_INT | PROP_FLOAT | PROP_ENUM => true,
            _ => false,
        };
        if raw
            && !own_get
            && !own_set
            && let Some(r) = raw_type(&p.def, p.type_)
        {
            p.rawtype = r;
            p.flag_internal |= PROP_INTERN_RAW_ACCESS;
        }
        p.dna = DnaInfo::get().and_then(|d| property_access(d, &p.def));
        // DNA doesn't keep the sign of a `short`: an unsigned property is the `unsigned short` of
        // the original's C struct (the line style's dashes read 65535, not -1).
        if p.type_ == PROP_INT
            && p.subtype == PROP_UNSIGNED
            && let Some(d) = p.dna.as_mut()
            && d.prim == Prim::I16
        {
            d.prim = Prim::U16;
        }
    }

    /// The callbacks the definitions name that aren't ported, each with how many properties,
    /// structs or functions name it.
    #[must_use]
    pub fn seams(&self) -> Vec<(&'static str, usize)> {
        self.callbacks().into_iter().filter(|&(_, ported, _)| !ported).map(|(n, _, uses)| (n, uses)).collect()
    }

    /// Every callback name, whether it is ported, and how often it is named; sorted.
    #[must_use]
    pub fn callbacks(&self) -> Vec<(&'static str, bool, usize)> {
        let mut all: FxHashMap<&'static str, (bool, usize)> = FxHashMap::default();
        let mut add = |name: &'static str, ported: bool| {
            let e = all.entry(name).or_insert((ported, 0));
            e.1 += 1;
        };
        for p in &self.props {
            for (name, ported) in property_callbacks(p) {
                add(name, ported);
            }
        }
        for s in &self.structs {
            // A derived struct has its base's callbacks: they are counted once, at the base.
            let base = s.base.map(|b| self.srna(b));
            macro_rules! list {
                ($($f:ident),*) => {
                    $(if let Some(name) = s.$f.name && base.is_none_or(|b| b.$f.name != Some(name)) {
                        add(name, s.$f.func.is_some());
                    })*
                };
            }
            list!(refine, path, reg, unreg, instance, idproperties, system_idproperties);
        }
        for f in &self.funcs {
            if let Some(name) = f.call.name {
                add(name, f.call.func.is_some());
            }
        }
        let mut out: Vec<_> = all.into_iter().map(|(n, (p, u))| (n, p, u)).collect();
        out.sort_unstable();
        out
    }

    /// Why a property without a callback can't be read: its struct isn't in DNA.
    pub(crate) fn not_in_dna(&self, prop: PropId) -> RnaError {
        let p = self.prop(prop);
        RnaError::NotInDna(format!("{}.{}", p.def.dnastructname, p.def.dnaname))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn members_by_offset() {
        let info = DnaInfo::get().unwrap();
        let a = dna_access(info, "Object", "loc[1]").unwrap();
        let whole = dna_access(info, "Object", "loc").unwrap();
        assert_eq!((a.offset, a.size, a.array_length), (whole.offset + 4, 4, 0));
        assert_eq!((whole.size, whole.array_length, whole.prim), (12, 3, Prim::F32));
        // Through a pointer: the offset of `ed`, then of the list in what it points at.
        let a = dna_access(info, "Scene", "ed->seqbase").unwrap();
        assert_eq!(a.offset as usize, std::mem::offset_of!(dna::Scene, ed));
        assert_eq!(a.derefs, [std::mem::offset_of!(dna::Editing, seqbase) as u32]);
        assert!(dna_access(info, "Scene", "ed->nothing").is_none());
    }
}
