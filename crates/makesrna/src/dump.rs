// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The definitions as text, a line per struct, property, function and parameter, as
//! `tools/dump_rna.py` writes those of the original: a path and tab separated `key=value`s.

use crate::define::rna_rna::{
    rna_enum_property_subtype_items, rna_enum_property_type_items, rna_enum_property_unit_items,
};
use crate::define::rna_ui_api::rna_enum_icon_items;
use rna::*;
use std::fmt::Write as _;

/// What the original answers by running code that isn't a definition.
pub const UNKNOWN: &str = "?";

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n")
}

fn bits(x: f32) -> String {
    format!("{:08x}", x.to_bits())
}

fn identifier_of(items: &[EnumPropertyItem], value: i32) -> &str {
    items.iter().find(|i| i.value == value && !i.identifier.is_empty()).map_or("", |i| &i.identifier)
}

fn items_text<'a>(items: impl Iterator<Item = &'a EnumPropertyItem>) -> String {
    let one = |i: &EnumPropertyItem| {
        let text = |s: &Option<Str>| esc(s.as_deref().unwrap_or(""));
        let icon = identifier_of(rna_enum_icon_items, i.icon);
        format!("{}|{}|{}|{icon}|{}", esc(&i.identifier), text(&i.name), text(&i.description), i.value)
    };
    items.map(one).collect::<Vec<_>>().join("\u{1f}")
}

fn joined<T: ToString>(v: impl Iterator<Item = T>) -> String {
    v.map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}

/// The default of each element: the array's, or the number's where there is none.
fn elements<T: Copy>(array: &[T], value: T, n: u32) -> Vec<T> {
    if array.is_empty() { vec![value; n as usize] } else { array.iter().copied().take(n as usize).collect() }
}

struct Dump<'a> {
    brna: &'a BlenderRna,
    out: Vec<String>,
}

impl Dump<'_> {
    fn type_name(&self, s: Option<StructId>) -> &str {
        s.map_or("", |s| &self.brna.srna(s).identifier)
    }

    fn line(&mut self, path: &str, values: &[(&str, String)]) {
        let mut s = path.to_owned();
        for (k, v) in values {
            let _ = write!(s, "\t{k}={v}");
        }
        self.out.push(s);
    }

    fn property(&mut self, id: PropId, path: &str, tags: &[EnumPropertyItem]) {
        let p = self.brna.prop(id);
        let flag = |f: u32| p.flag & f != 0;
        let parm = |f: i16| p.flag_parameter & f != 0;
        let flags = [
            ("readonly", !flag(PROP_EDITABLE)),
            ("animatable", flag(PROP_ANIMATABLE)),
            ("overridable", p.flag_override & PROPOVERRIDE_OVERRIDABLE_LIBRARY != 0),
            ("required", parm(PARM_REQUIRED)),
            ("argument_optional", parm(PARM_PYFUNC_REGISTER_OPTIONAL)),
            ("never_none", flag(PROP_NEVER_NULL)),
            ("hidden", flag(PROP_HIDDEN)),
            ("skip_save", flag(PROP_SKIP_SAVE)),
            ("skip_preset", flag(PROP_SKIP_SAVE | PROP_HIDDEN | PROP_SKIP_PRESET)),
            ("output", parm(PARM_OUTPUT)),
            ("registered", flag(PROP_REGISTER)),
            ("registered_optional", flag(PROP_REGISTER_OPTIONAL)),
            ("enum_flag", flag(PROP_ENUM_FLAG)),
            ("library_editable", flag(PROP_LIB_EXCEPTION)),
            ("path_output", flag(PROP_PATH_OUTPUT)),
            ("path_supports_blend_relative", flag(PROP_PATH_SUPPORTS_BLEND_RELATIVE)),
            ("path_supports_templates", flag(PROP_PATH_SUPPORTS_TEMPLATES)),
            ("deprecated", p.deprecated.is_some()),
        ];
        let mut own_tags: Vec<&str> =
            tags.iter().filter(|t| i32::from(p.tags) & t.value != 0).map(|t| &*t.identifier).collect();
        own_tags.sort_unstable();
        let mut v = vec![
            ("type", identifier_of(rna_enum_property_type_items, p.type_ as i32).to_owned()),
            ("subtype", identifier_of(rna_enum_property_subtype_items, p.subtype).to_owned()),
            ("unit", identifier_of(rna_enum_property_unit_items, rna_subtype_unit(p.subtype)).to_owned()),
            ("name", esc(&p.name)),
            ("description", esc(&p.description)),
            ("context", esc(&p.translation_context)),
            ("icon", identifier_of(rna_enum_icon_items, p.icon).to_owned()),
            ("srna", self.type_name(p.srna).to_owned()),
            ("flags", joined(flags.iter().filter(|f| f.1).map(|f| f.0))),
            ("tags", own_tags.join(",")),
        ];
        if let Some(d) = p.deprecated {
            let version = |v: i16| format!("({}, {}, 0)", v / 100, v % 100);
            v.push(("deprecated", format!("{}|{}|{}", esc(d.note), version(d.version), version(d.removal_version))));
        }
        let n = p.totarraylength;
        if matches!(p.type_, PROP_BOOLEAN | PROP_INT | PROP_FLOAT) && p.is_array() {
            let [a, b, c] = if p.arraydimension > 1 { p.arraylength } else { [n, 0, 0] };
            v.push(("array", format!("{n} ({a}, {b}, {c})")));
        }
        let is_array = p.is_array();
        match &p.kind {
            PropertyKind::Bool(k) => {
                v.push(("default", i32::from(k.defaultvalue).to_string()));
                if is_array {
                    let d = elements(&k.defaultarray, k.defaultvalue, n);
                    v.push(("default_array", joined(d.into_iter().map(i32::from))));
                }
            }
            PropertyKind::Int(k) => {
                v.push(("default", k.defaultvalue.to_string()));
                if is_array {
                    v.push(("default_array", joined(elements(&k.defaultarray, k.defaultvalue, n).into_iter())));
                }
                v.push(("range", format!("{} {} {} {}", k.hardmin, k.hardmax, k.softmin, k.softmax)));
                v.push(("step", k.step.to_string()));
            }
            PropertyKind::Float(k) => {
                v.push(("default", bits(k.defaultvalue)));
                if is_array {
                    let d = elements(&k.defaultarray, k.defaultvalue, n);
                    v.push(("default_array", joined(d.into_iter().map(bits))));
                }
                let range = [k.hardmin, k.hardmax, k.softmin, k.softmax].map(bits);
                v.push(("range", range.join(" ")));
                v.push(("step", bits(k.step)));
                v.push(("precision", k.precision.to_string()));
            }
            PropertyKind::String(k) => {
                v.push(("default", esc(&k.defaultvalue)));
                v.push(("length_max", k.maxlength.to_string()));
            }
            PropertyKind::Enum(k) => {
                let items = k.items();
                v.push(("items", items_text(items.iter().filter(|i| !i.identifier.is_empty()))));
                if flag(PROP_ENUM_FLAG) {
                    let mut on: Vec<&str> = items
                        .iter()
                        .filter(|i| !i.identifier.is_empty() && i.value & k.defaultvalue != 0)
                        .map(|i| &*i.identifier)
                        .collect();
                    on.sort_unstable();
                    v.push(("default", on.join(",")));
                } else {
                    v.push(("default", identifier_of(items, k.defaultvalue).to_owned()));
                }
                if k.item_fn.is_some() {
                    v.push(("ui", UNKNOWN.to_owned()));
                } else if items.iter().any(|i| i.identifier.is_empty()) {
                    v.push(("ui", items_text(items.iter())));
                }
            }
            PropertyKind::Pointer(k) => v.push(("fixed_type", self.type_name(k.pointer_type).to_owned())),
            PropertyKind::Collection(k) => v.push(("fixed_type", self.type_name(k.item_type).to_owned())),
        }
        self.line(path, &v);
    }

    fn function(&mut self, id: FuncId, path: &str) {
        let f = self.brna.func(id);
        let flags = [
            ("is_registered", f.flag & FUNC_REGISTER != 0),
            ("is_registered_optional", f.flag & (FUNC_REGISTER_OPTIONAL & !FUNC_REGISTER) != 0),
            ("use_self", f.flag & FUNC_NO_SELF == 0),
            ("use_self_type", f.flag & FUNC_USE_SELF_TYPE != 0),
        ];
        let name = |p: &PropId| self.brna.prop(*p).identifier.to_string();
        let v = [
            ("description", esc(&f.description)),
            ("parameters", joined(f.properties.iter().map(name))),
            ("flags", joined(flags.iter().filter(|f| f.1).map(|f| f.0))),
        ];
        let parameters = f.properties.clone();
        self.line(path, &v);
        for p in parameters {
            let path = format!("{path}.{}", self.brna.prop(p).identifier);
            self.property(p, &path, &[]);
        }
    }

    fn srna(&mut self, id: StructId) {
        let s = self.brna.srna(id);
        let tags = s.prop_tag_defines.unwrap_or(&[]);
        let own: Vec<PropId> = s
            .properties
            .iter()
            .copied()
            .filter(|&p| self.brna.prop(p).flag_internal & PROP_INTERN_BUILTIN == 0)
            .collect();
        let name = |p: PropId| self.brna.prop(p).identifier.to_string();
        let v = [
            ("name", esc(&s.name)),
            ("description", esc(&s.description)),
            ("context", esc(&s.translation_context)),
            ("base", self.type_name(s.base).to_owned()),
            ("nested", self.type_name(s.nested).to_owned()),
            ("name_property", s.nameproperty.map(name).unwrap_or_default()),
            ("tags", joined(tags.iter().map(|t| &t.identifier))),
            ("properties", joined(own.iter().map(|&p| name(p)))),
            ("functions", joined(s.functions.iter().map(|&f| &self.brna.func(f).identifier))),
        ];
        let (identifier, functions) = (s.identifier.clone(), s.functions.clone());
        self.line(&identifier, &v);
        for p in own {
            self.property(p, &format!("{identifier}.{}", self.brna.prop(p).identifier), tags);
        }
        for f in functions {
            self.function(f, &format!("{identifier}.{}()", self.brna.func(f).identifier));
        }
    }
}

/// The lines of every struct in the public namespace, by name.
#[must_use]
pub fn dump(brna: &BlenderRna) -> Vec<String> {
    let mut names: Vec<_> = brna.structs_map.iter().map(|(n, &i)| (n.clone(), i)).collect();
    names.sort_unstable();
    let mut d = Dump { brna, out: Vec::new() };
    for (_, id) in names {
        d.srna(id);
    }
    d.out
}
