// SPDX-FileCopyrightText: 2005-2026 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/nodes/NOD_rna_define.hh and nodes/intern/node_rna_define.cc (v5.3.1).

//! How node types define properties for a member of the node or of its storage.

pub use super::prelude::*;

/// Where a node's property is.
pub enum NodeMember {
    /// `NOD_inline_enum_accessors`: a member of `bNode`.
    Inline(&'static str),
    /// `NOD_storage_enum_accessors`: a member of the struct behind `bNode.storage`.
    Storage(&'static str, &'static str),
}

/// A property defined while the program runs, as registering a node type does, whose value is a
/// DNA member (the original's accessors read and write it).
fn def_node_property(
    brna: &mut BlenderRna,
    srna: StructId,
    identifier: &'static str,
    type_: PropertyType,
    member: NodeMember,
) -> PropId {
    let preprocess = std::mem::replace(&mut brna.def.preprocess, false);
    let prop = brna.def_property(srna, identifier, type_, PROP_NONE);
    brna.def.preprocess = preprocess;
    brna.def_property_clear_flag(prop, PROP_IDPROPERTY);
    let (structname, path) = match member {
        NodeMember::Inline(path) => ("bNode", path),
        NodeMember::Storage(name, path) => (name, path),
    };
    let Some(found) = DnaInfo::get().and_then(|d| d.find_member(structname, path, None).ok()) else {
        brna.def.errors.push(format!("{structname}.{path} not found for a node's property."));
        return prop;
    };
    let def = &mut brna.prop_mut(prop).def;
    def.dnastructname = structname.into();
    def.dnaname = path.into();
    def.dnatype = DnaInfo::get().map_or("", |d| d.type_name(found.member)).into();
    def.dnaarraylength = found.array_length;
    if structname != "bNode" {
        def.dnastructfromname = "bNode".into();
        def.dnastructfromprop = "storage".into();
    }
    prop
}

/// What follows a change: the node's links, or only its tree.
fn def_node_update(brna: &mut BlenderRna, prop: PropId, update: &'static str, allow_animation: bool) {
    if !allow_animation {
        brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    }
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some(update));
}

/// `RNA_def_node_enum`.
#[allow(clippy::too_many_arguments)]
pub fn def_node_enum(
    brna: &mut BlenderRna,
    srna: StructId,
    identifier: &'static str,
    ui_name: &'static str,
    ui_description: &'static str,
    static_items: impl Into<std::borrow::Cow<'static, [EnumPropertyItem]>>,
    member: NodeMember,
    default_value: Option<i32>,
    item_func: Option<&'static str>,
    allow_animation: bool,
) -> PropId {
    let prop = def_node_property(brna, srna, identifier, PROP_ENUM, member);
    brna.def_property_enum_funcs(prop, None, None, item_func);
    brna.def_property_enum_items(prop, static_items);
    if let Some(value) = default_value {
        brna.def_property_enum_default(prop, value);
    }
    brna.def_property_ui_text(prop, ui_name, ui_description);
    let update = if allow_animation { "rna_Node_update" } else { "rna_Node_socket_update" };
    def_node_update(brna, prop, update, allow_animation);
    prop
}

/// `RNA_def_node_boolean`.
#[allow(clippy::too_many_arguments)]
pub fn def_node_boolean(
    brna: &mut BlenderRna,
    srna: StructId,
    identifier: &'static str,
    ui_name: &'static str,
    ui_description: &'static str,
    member: NodeMember,
    flag: i64,
    default_value: bool,
    allow_animation: bool,
) -> PropId {
    let prop = def_node_property(brna, srna, identifier, PROP_BOOLEAN, member);
    brna.prop_mut(prop).def.booleanbit = flag;
    brna.def_property_boolean_default(prop, default_value);
    brna.def_property_ui_text(prop, ui_name, ui_description);
    def_node_update(brna, prop, "rna_Node_socket_update", allow_animation);
    prop
}

/// `enum_items_filter` with a list: the items with one of these values, or (`keep` false) those
/// without.
pub fn only(items: &[EnumPropertyItem], values: &[i32], keep: bool) -> std::borrow::Cow<'static, [EnumPropertyItem]> {
    let is = |i: &&EnumPropertyItem| values.contains(&i.value) == keep;
    std::borrow::Cow::Owned(items.iter().filter(is).cloned().collect())
}

/// `node_rna` of node_geo_sort_elements.cc, whose items are picked while the program runs.
fn sort_elements(brna: &mut BlenderRna, srna: StructId) {
    use bke::AttrDomain::{Curve, Edge, Face, Instance, Point};
    let items = only(rna_enum_attribute_domain_items, &[Point, Edge, Face, Curve, Instance], true);
    let member = NodeMember::Inline("custom1");
    def_node_enum(brna, srna, "domain", "Domain", "", items, member, Some(Point), None, false);
}

/// Defines them all.
pub fn register_node_rna(brna: &mut BlenderRna) {
    if let Some(srna) = brna.struct_find("GeometryNodeSortElements") {
        sort_elements(brna, srna);
    }
    for (idname, define) in super::node_rna::NODE_RNA {
        match brna.struct_find(idname) {
            Some(srna) => define(brna, srna),
            None => brna.def.errors.push(format!("no struct for the node type {idname}")),
        }
    }
}
