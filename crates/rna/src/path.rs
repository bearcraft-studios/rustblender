// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_path.cc (v5.3.1).

//! Paths of properties (`location[0]`, `modifiers["Bevel"].width`), both ways: what a path names
//! from some data, and the path from an ID to some of its data. F-curves, drivers and library
//! overrides keep them in files.

use crate::callbacks::{Res, RnaError};
use crate::context::{Data, PointerRna, PropRef, Rna};
use crate::data::DataPtr;
use crate::idprop::{IDP_GROUP, IDP_IDPARRAY, IdProp};
use crate::internal_types::{PropId, StructId};
use crate::types::*;
use dna::ID;
use std::fmt::Write as _;

/// One step of a path.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum PathItem {
    /// `.name`
    Member(String),
    /// `["name"]`
    LookupKey(String),
    /// `[3]`
    LookupIndex(i64),
}

/// What a path names (`PathResolvedRNA`).
#[derive(Clone, Debug)]
pub struct PathResolved {
    pub ptr: PointerRna,
    /// None when the path ends at a struct.
    pub prop: Option<PropRef>,
    /// The element of an array, all dimensions in one; none for the whole.
    pub index: Option<usize>,
    /// What a pointer property points at, or the item of a collection, when asked for.
    pub item: PointerRna,
}

/// `BLI_str_escape`: for a name between quotes.
#[must_use]
pub fn str_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' | '"' => out.extend(['\\', c]),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\u{7}' => out.push_str("\\a"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            _ => out.push(c),
        }
    }
    out
}

/// `BLI_str_unescape`: what the escapes it knows stand for; a backslash before anything else
/// stays.
#[must_use]
pub fn str_unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        let to = match (c, chars.peek()) {
            ('\\', Some('"')) => '"',
            ('\\', Some('\\')) => '\\',
            ('\\', Some('t')) => '\t',
            ('\\', Some('n')) => '\n',
            ('\\', Some('r')) => '\r',
            ('\\', Some('a')) => '\u{7}',
            ('\\', Some('b')) => '\u{8}',
            ('\\', Some('f')) => '\u{c}',
            _ => {
                out.push(c);
                continue;
            }
        };
        chars.next();
        out.push(to);
    }
    out
}

/// `atoi`: the number a string begins with.
fn atoi(s: &str) -> i64 {
    let t = s.trim_start();
    let (sign, t) = match t.strip_prefix('-') {
        Some(r) => (-1, r),
        None => (1, t.strip_prefix('+').unwrap_or(t)),
    };
    let digits = t.bytes().take_while(u8::is_ascii_digit).count();
    sign * t.get(..digits).and_then(|d| d.parse::<i64>().ok()).unwrap_or(0)
}

/// `ParsedRNAPath::from_string`. `None` for a path that isn't one, and for an empty one.
#[must_use]
pub fn path_parse(path: &str) -> Option<Vec<PathItem>> {
    let mut rest = path;
    let mut out = Vec::new();
    while !rest.is_empty() {
        if let Some(inner) = rest.strip_prefix('[') {
            let after;
            if let Some(quoted) = inner.strip_prefix('"') {
                // The next quote that isn't escaped.
                let mut escaped = false;
                let end = quoted.bytes().position(|b| {
                    let is_end = b == b'"' && !escaped;
                    escaped = b == b'\\' && !escaped;
                    is_end
                })?;
                out.push(PathItem::LookupKey(str_unescape(quoted.get(..end)?)));
                after = quoted.get(end + 1..)?.strip_prefix(']')?;
            } else {
                let end = inner.find(']')?;
                let token = inner.get(..end).filter(|t| !t.is_empty())?;
                let index = atoi(token);
                // Not a number: `atoi` gives 0 for those.
                if index == 0 && token != "0" {
                    return None;
                }
                out.push(PathItem::LookupIndex(index));
                after = inner.get(end + 1..)?;
            }
            rest = after.strip_prefix('.').unwrap_or(after);
        } else {
            let end = rest.find(['.', '[']).unwrap_or(rest.len());
            let token = rest.get(..end).filter(|t| !t.is_empty())?;
            out.push(PathItem::Member(token.to_owned()));
            let after = rest.get(end..)?;
            rest = after.strip_prefix('.').unwrap_or(after);
        }
    }
    if out.is_empty() { None } else { Some(out) }
}

/// `rna_path::to_string`.
#[must_use]
pub fn path_to_string(items: &[PathItem]) -> String {
    let mut out = String::new();
    for i in items {
        match i {
            PathItem::Member(m) => {
                if !out.is_empty() {
                    out.push('.');
                }
                out.push_str(m);
            }
            PathItem::LookupIndex(i) => {
                let _ = write!(out, "[{i}]");
            }
            PathItem::LookupKey(k) => {
                let _ = write!(out, "[\"{}\"]", k.replace('\\', "\\\\").replace('"', "\\\""));
            }
        }
    }
    out
}

/// `RNA_property_array_item_index`: the element a letter names (`x`, `r`, `w`...).
fn array_item_index(subtype: PropertySubType, name: u8) -> Option<usize> {
    let letters: &[u8] = match subtype {
        PROP_QUATERNION | PROP_AXISANGLE => b"wxyz",
        PROP_COLOR | PROP_COLOR_GAMMA => b"rgba",
        PROP_TRANSLATION | PROP_DIRECTION | PROP_XYZ | PROP_XYZ_LENGTH | PROP_EULER | PROP_VELOCITY
        | PROP_ACCELERATION | PROP_PIXEL => b"xyzw",
        _ => return None,
    };
    letters.iter().position(|&l| l == name)
}

impl Rna<'_> {
    /// `RNA_property_array_dimension`: the length of each dimension.
    pub fn property_array_dimensions(&self, ptr: &PointerRna, prop: PropRef) -> Res<Vec<u32>> {
        let PropRef::Rna(id) = prop else {
            return Ok(self.rna_or_id(ptr, prop)?.array_len.into_iter().collect());
        };
        let p = self.brna.prop(id);
        let mut length = p.arraylength.map(|l| l as i32);
        if let Some(f) = p.funcs.getlength.get()? {
            f(self, ptr, &mut length)?;
        }
        Ok(length.iter().take(p.arraydimension as usize).map(|&l| l.max(0) as u32).collect())
    }

    /// `rna_path_parse`. With `eval_pointer` a path ending at a pointer names what it points at;
    /// otherwise it names the property.
    fn path_eval(&self, ptr: &PointerRna, path: &[PathItem], eval_pointer: bool) -> Res<Option<PathResolved>> {
        let mut cur = ptr.clone();
        let mut prop = None;
        let mut index = None;
        let mut item = PointerRna::default();
        let mut steps = path.iter().peekable();
        if path.is_empty() {
            return Ok(None);
        }
        while let Some(step) = steps.next() {
            item = PointerRna::default();
            if cur.is_null() {
                return Ok(None);
            }
            let found = match step {
                PathItem::Member(m) => cur.type_.and_then(|t| self.brna.struct_find_property(t, m)).map(PropRef::Rna),
                PathItem::LookupKey(k) => match self.struct_idprops(&cur, false)? {
                    Some(group) => IdProp::new(self.main()?, group)?.find(k)?.map(PropRef::Id),
                    None => None,
                },
                PathItem::LookupIndex(_) => None,
            };
            let Some(found) = found else { return Ok(None) };
            prop = Some(found);
            let def = match found {
                PropRef::Rna(id) => id,
                PropRef::Id(at) => self.idprop_definition(at)?,
            };
            let p = self.brna.prop(def);
            match p.type_ {
                PROP_POINTER => {
                    item = self.pointer_get(&cur, found)?;
                    if eval_pointer || steps.peek().is_some() {
                        cur = std::mem::take(&mut item);
                        prop = None;
                    }
                }
                PROP_COLLECTION => {
                    let next = match steps.peek() {
                        None => continue,
                        Some(PathItem::LookupKey(k)) => self.collection_lookup_string(&cur, found, k)?,
                        Some(PathItem::LookupIndex(i)) => {
                            self.collection_lookup_int(&cur, found, i32::try_from(*i).unwrap_or(-1))?
                        }
                        Some(PathItem::Member(_)) => self.collection_type_get(&cur, def),
                    };
                    let Some(next) = next else { return Ok(None) };
                    if !matches!(steps.peek(), Some(PathItem::Member(_))) {
                        steps.next();
                    }
                    item = next;
                    if eval_pointer || steps.peek().is_some() {
                        cur = std::mem::take(&mut item);
                        prop = None;
                    }
                }
                _ => {
                    if steps.peek().is_none() {
                        continue;
                    }
                    let dims = self.property_array_dimensions(&cur, found)?;
                    let mut flat = 0;
                    for &size in &dims {
                        let i = match steps.next() {
                            Some(PathItem::LookupIndex(i)) => usize::try_from(*i).ok(),
                            Some(PathItem::LookupKey(s)) => array_item_index(p.subtype, s.bytes().next().unwrap_or(0)),
                            Some(PathItem::Member(s)) if dims.len() == 1 => {
                                array_item_index(p.subtype, s.bytes().next().unwrap_or(0))
                            }
                            _ => None,
                        };
                        let Some(i) = i.filter(|&i| i < size as usize) else { return Ok(None) };
                        flat = flat * size as usize + i;
                    }
                    if steps.peek().is_some() {
                        return Ok(None);
                    }
                    index = Some(flat);
                }
            }
        }
        Ok(Some(PathResolved { ptr: cur, prop, index, item }))
    }

    /// `RNA_path_resolve_full`: pointers and items at the end of the path are followed.
    pub fn path_resolve(&self, ptr: &PointerRna, path: &str) -> Res<Option<PathResolved>> {
        let Some(items) = path_parse(path) else { return Ok(None) };
        Ok(self.path_eval(ptr, &items, true)?.filter(|r| !r.ptr.is_null()))
    }

    /// `RNA_path_resolve_property_and_item_pointer_full`: the path must name a property.
    pub fn path_resolve_property(&self, ptr: &PointerRna, path: &str) -> Res<Option<PathResolved>> {
        let Some(items) = path_parse(path) else { return Ok(None) };
        Ok(self.path_eval(ptr, &items, false)?.filter(|r| !r.ptr.is_null() && r.prop.is_some()))
    }

    /// `rna_struct_find_nested`: the property a struct is grouped behind.
    fn struct_find_nested(&self, ptr: &PointerRna, srna: StructId) -> Option<PropId> {
        self.brna.struct_properties(ptr.type_?).into_iter().find(
            |&p| matches!(&self.brna.prop(p).kind, crate::PropertyKind::Pointer(k) if k.pointer_type == Some(srna)),
        )
    }

    /// `RNA_path_from_ID_to_struct`. `None` when there is none, for IDs among others.
    pub fn path_from_id_to_struct(&self, ptr: &PointerRna) -> Res<Option<String>> {
        let (Some(id), Some(t), false) = (ptr.owner_id, ptr.type_, ptr.is_null()) else { return Ok(None) };
        if self.brna.struct_is_id(t) {
            return Ok(None);
        }
        let s = self.brna.srna(t);
        if let Some(path) = s.path.get()? {
            return path(self, ptr);
        }
        if s.nested.is_some_and(|n| self.brna.struct_is_id(n)) {
            let parent = self.id_pointer_create(id)?;
            return Ok(self.struct_find_nested(&parent, t).map(|p| self.brna.prop(p).identifier.to_string()));
        }
        if self.brna.struct_find("PropertyGroup").is_some_and(|g| self.brna.struct_is_a(t, g)) {
            let parent = self.id_pointer_create(id)?;
            return self.path_from_struct_to_idproperty(&parent, ptr.dna()?);
        }
        Ok(None)
    }

    /// `RNA_path_from_struct_to_idproperty`: to a group Python defined, through the groups and
    /// collections it is in.
    pub fn path_from_struct_to_idproperty(&self, ptr: &PointerRna, needle: DataPtr) -> Res<Option<String>> {
        let Some(haystack) = self.struct_idprops(ptr, true)? else { return Ok(None) };
        self.idp_path(ptr, haystack, needle, "")
    }

    fn idp_path(&self, ptr: &PointerRna, haystack: DataPtr, needle: DataPtr, path: &str) -> Res<Option<String>> {
        let main = self.main()?;
        let join = |name: &str| if path.is_empty() { name.to_owned() } else { format!("{path}.{name}") };
        for at in IdProp::new(main, haystack)?.children()? {
            let i = IdProp::new(main, at)?;
            let name = i.name();
            if at == needle {
                return Ok(Some(join(&name)));
            }
            let Some(prop) = ptr.type_.and_then(|t| self.brna.struct_find_property(t, &name)) else { continue };
            let p = self.brna.prop(prop);
            if p.flag & PROP_IDPROPERTY == 0 {
                continue;
            }
            if i.type_() == IDP_GROUP && p.type_ == PROP_POINTER {
                let child = self.pointer_get(ptr, prop)?;
                if !child.is_null()
                    && let Some(found) = self.idp_path(&child, at, needle, &join(&name))?
                {
                    return Ok(Some(found));
                }
            } else if i.type_() == IDP_IDPARRAY && p.type_ == PROP_COLLECTION {
                for (k, child) in self.collection_items(ptr, prop)?.into_iter().enumerate() {
                    let Data::Dna(item) = child.data else { continue };
                    let here = format!("{}[{k}]", join(&name));
                    if item == needle {
                        return Ok(Some(here));
                    }
                    if let Some(found) = self.idp_path(&child, item, needle, &here)? {
                        return Ok(Some(found));
                    }
                }
            }
        }
        Ok(None)
    }

    /// `RNA_path_from_ID_to_property_index`; without an index the whole property.
    pub fn path_from_id_to_property(
        &self,
        ptr: &PointerRna,
        prop: PropRef,
        index: Option<usize>,
    ) -> Res<Option<String>> {
        let (Some(_), Some(t), false) = (ptr.owner_id, ptr.type_, ptr.is_null()) else { return Ok(None) };
        let base = self.path_from_id_to_struct(ptr)?;
        if base.is_none() && !self.brna.struct_is_id(t) {
            return Ok(None);
        }
        let mut out = base.unwrap_or_default();
        match prop {
            PropRef::Rna(p) => {
                if !out.is_empty() {
                    out.push('.');
                }
                out.push_str(&self.brna.prop(p).identifier);
            }
            PropRef::Id(at) => {
                let _ = write!(out, "[\"{}\"]", str_escape(&IdProp::new(self.main()?, at)?.name()));
            }
        }
        if let Some(mut i) = index {
            let dims = self.property_array_dimensions(ptr, prop)?;
            let mut each = Vec::with_capacity(dims.len());
            for &d in dims.iter().rev() {
                let d = d.max(1) as usize;
                each.push(i % d);
                i /= d;
            }
            for i in each.iter().rev() {
                let _ = write!(out, "[{i}]");
            }
        }
        Ok(Some(out))
    }

    /// `RNA_path_full_ID_py`: how Python names an ID.
    pub fn path_full_id_py(&self, id: DataPtr) -> Res<String> {
        let i: &ID = self.main()?.dna(id)?;
        let code = i.name.get(..2).unwrap_or(&[]);
        let plural = ID_PLURALS.iter().find(|(c, _)| c.as_slice() == code).ok_or(RnaError::WrongType)?.1;
        let name = dna::str_of(i.name.get(2..).unwrap_or(&[])).into_owned();
        Ok(format!("bpy.data.{plural}[\"{}\"]", str_escape(&name)))
    }
}

/// `BKE_idtype_idcode_to_name_plural`: the list of `bpy.data` each kind of ID is in.
pub const ID_PLURALS: &[(&[u8; 2], &str)] = &[
    (b"AC", "actions"),
    (b"AR", "armatures"),
    (b"BR", "brushes"),
    (b"CA", "cameras"),
    (b"CF", "cache_files"),
    (b"CU", "curves"),
    (b"CV", "hair_curves"),
    (b"GD", "annotations"),
    (b"GP", "grease_pencils"),
    (b"GR", "collections"),
    (b"IM", "images"),
    (b"KE", "shape_keys"),
    (b"LA", "lights"),
    (b"LI", "libraries"),
    (b"LP", "lightprobes"),
    (b"LS", "linestyles"),
    (b"LT", "lattices"),
    (b"MA", "materials"),
    (b"MB", "metaballs"),
    (b"MC", "movieclips"),
    (b"ME", "meshes"),
    (b"MS", "masks"),
    (b"NT", "node_groups"),
    (b"OB", "objects"),
    (b"PA", "particles"),
    (b"PC", "paint_curves"),
    (b"PL", "palettes"),
    (b"PT", "pointclouds"),
    (b"SC", "scenes"),
    (b"SK", "speakers"),
    (b"SO", "sounds"),
    (b"SR", "screens"),
    (b"TE", "textures"),
    (b"TX", "texts"),
    (b"VF", "fonts"),
    (b"VO", "volumes"),
    (b"WM", "window_managers"),
    (b"WO", "worlds"),
    (b"WS", "workspaces"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use PathItem::{LookupIndex, LookupKey, Member};

    #[test]
    fn paths_in_their_parts() {
        let m = |s: &str| Member(s.to_owned());
        let k = |s: &str| LookupKey(s.to_owned());
        let i = LookupIndex;
        let ok = [
            ("foo", vec![m("foo")]),
            ("foo.bar", vec![m("foo"), m("bar")]),
            ("foo[0]", vec![m("foo"), i(0)]),
            ("foo[0].bar", vec![m("foo"), i(0), m("bar")]),
            ("foo[\"bar\"].fum", vec![m("foo"), k("bar"), m("fum")]),
            ("[\"foo\"]", vec![k("foo")]),
            ("foo[\"a]b.c\"][12]", vec![m("foo"), k("a]b.c"), i(12)]),
            ("foo[\"a\\\"b\\\\\"]", vec![m("foo"), k("a\"b\\")]),
            ("foo[\"\"]", vec![m("foo"), k("")]),
        ];
        for (text, items) in ok {
            assert_eq!(path_parse(text).as_ref(), Some(&items), "{text}");
            assert_eq!(path_to_string(&items), text);
        }
        for bad in ["", ".foo", "foo[", "foo[]", "foo[abc]", "foo[\"bar]", "foo[\"bar\"", "foo..bar"] {
            assert_eq!(path_parse(bad), None, "{bad}");
        }
        assert_eq!(path_parse("foo[0]bar"), Some(vec![m("foo"), i(0), m("bar")]));
    }

    #[test]
    fn letters_of_arrays() {
        assert_eq!(array_item_index(PROP_TRANSLATION, b'y'), Some(1));
        assert_eq!(array_item_index(PROP_QUATERNION, b'w'), Some(0));
        assert_eq!(array_item_index(PROP_COLOR, b'x'), None);
        assert_eq!(array_item_index(PROP_NONE, b'x'), None);
    }
}
