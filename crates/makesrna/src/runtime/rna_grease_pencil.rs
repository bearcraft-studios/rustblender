// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_grease_pencil.cc and what it uses of
// source/blender/blenkernel/intern/grease_pencil.cc (v5.3.1).

//! Grease Pencil: its tree of layers and groups, and what layers keep as attributes.

use super::{of_name, pointed_text, rna_screen::links};
use crate::consts::{
    CD_PROP_COLOR, CD_PROP_FLOAT, CD_PROP_INT32, GP_LAYER_TREE_GROUP, GP_LAYER_TREE_LEAF, bke::AttrDomain,
};
use dna::{GreasePencil, GreasePencilLayerTreeGroup, GreasePencilLayerTreeNode};
use rna::{CollectionPropertyIterator, Data, DataPtr, Func, PointerRna, Registry, Res, Rna, RnaError};
use std::mem::offset_of;

/// The nodes of a group and of the groups in it, a group before what it holds
/// (`LayerGroup::ensure_nodes_cache`).
fn nodes(r: &Rna, group: DataPtr, kind: i32, out: &mut Vec<DataPtr>) -> Res<()> {
    for node in links(r, group.offset(offset_of!(GreasePencilLayerTreeGroup, children)))? {
        let type_ = i32::from(r.main()?.dna::<GreasePencilLayerTreeNode>(node)?.r#type);
        if type_ == kind {
            out.push(node);
        }
        if type_ == GP_LAYER_TREE_GROUP {
            nodes(r, node, kind, out)?;
        }
    }
    Ok(())
}

fn of_kind(r: &Rna, id: DataPtr, kind: i32) -> Res<Vec<DataPtr>> {
    let mut out = Vec::new();
    if let Some(root) = r.main()?.follow(id.offset(offset_of!(GreasePencil, root_group_ptr)))? {
        nodes(r, root, kind, &mut out)?;
    }
    Ok(out)
}

/// `GreasePencil::layers`: every layer, from the lowest.
pub(super) fn layers(r: &Rna, id: DataPtr) -> Res<Vec<DataPtr>> {
    of_kind(r, id, GP_LAYER_TREE_LEAF)
}

fn owner(p: &PointerRna) -> Res<DataPtr> {
    p.owner_id.ok_or(RnaError::NoData)
}

fn begin(r: &Rna, iter: &mut CollectionPropertyIterator, p: &PointerRna, kind: i32, name: &str) -> Res<()> {
    let type_ = of_name(r, name)?;
    let items: Res<Vec<_>> =
        of_kind(r, owner(p)?, kind)?.into_iter().map(|n| r.pointer_create(p.owner_id, type_, Data::Dna(n))).collect();
    super::gathered(iter, items?);
    Ok(())
}

/// The active node, when it is a layer or a group.
fn active(r: &Rna, p: &PointerRna, kind: i32, name: &str) -> Res<PointerRna> {
    let main = r.main()?;
    let Some(node) = main.follow(owner(p)?.offset(offset_of!(GreasePencil, active_node)))? else {
        return Ok(PointerRna::default());
    };
    if i32::from(main.dna::<GreasePencilLayerTreeNode>(node)?.r#type) != kind {
        return Ok(PointerRna::default());
    }
    r.pointer_create_with_parent(p, of_name(r, name)?, Data::Dna(node))
}

/// A value the layer at `p` has in an attribute of all layers.
fn layer_value<T: bytemuck::AnyBitPattern>(r: &Rna, p: &PointerRna, name: &[u8], type_: i32) -> Res<Option<T>> {
    let (id, at) = (owner(p)?, p.dna()?);
    let index = layers(r, id)?.iter().position(|l| *l == at).ok_or(RnaError::NoData)?;
    let storage = id.offset(offset_of!(GreasePencil, attribute_storage));
    super::rna_attribute::value_of(r, storage, name, AttrDomain::Layer, type_, index)
}

fn tint(r: &Rna, p: &PointerRna) -> Res<[f32; 4]> {
    Ok(layer_value(r, p, b"tint_color", CD_PROP_COLOR)?.unwrap_or_default())
}

static FUNCS: &[(&str, Func)] = &[
    (
        "rna_iterator_grease_pencil_layers_begin",
        Func::CollectionBegin(|r, i, p| begin(r, i, p, GP_LAYER_TREE_LEAF, "GreasePencilLayer")),
    ),
    (
        "rna_iterator_grease_pencil_layer_groups_begin",
        Func::CollectionBegin(|r, i, p| begin(r, i, p, GP_LAYER_TREE_GROUP, "GreasePencilLayerGroup")),
    ),
    ("rna_iterator_grease_pencil_layers_next", Func::CollectionNext(super::items_next)),
    ("rna_iterator_grease_pencil_layer_groups_next", Func::CollectionNext(super::items_next)),
    ("rna_iterator_grease_pencil_layers_get", Func::CollectionGet(super::items_get)),
    ("rna_iterator_grease_pencil_layer_groups_get", Func::CollectionGet(super::items_get)),
    ("rna_iterator_grease_pencil_layers_length", Func::CollectionLength(|r, p| Ok(layers(r, owner(p)?)?.len() as i32))),
    (
        "rna_iterator_grease_pencil_layer_groups_length",
        Func::CollectionLength(|r, p| Ok(of_kind(r, owner(p)?, GP_LAYER_TREE_GROUP)?.len() as i32)),
    ),
    (
        "rna_iterator_grease_pencil_root_nodes_begin",
        Func::CollectionBegin(|r, iter, p| {
            let root = r.main()?.follow(owner(p)?.offset(offset_of!(GreasePencil, root_group_ptr)))?;
            let list = root.map(|g| g.offset(offset_of!(GreasePencilLayerTreeGroup, children)));
            r.iterator_listbase_begin(iter, list, None)
        }),
    ),
    ("rna_iterator_grease_pencil_root_nodes_next", Func::CollectionNext(|r, iter| r.iterator_listbase_next(iter))),
    (
        "rna_iterator_grease_pencil_root_nodes_get",
        Func::CollectionGet(|r, iter| {
            let node = r.iterator_get(iter, false)?.ok_or(RnaError::NoData)?;
            r.pointer_create(iter.parent.owner_id, of_name(r, "GreasePencilTreeNode")?, Data::Dna(node))
        }),
    ),
    (
        "rna_iterator_grease_pencil_root_nodes_length",
        Func::CollectionLength(|r, p| {
            let root = r.main()?.follow(owner(p)?.offset(offset_of!(GreasePencil, root_group_ptr)))?;
            root.map_or(Ok(0), |g| super::count(r, g.offset(offset_of!(GreasePencilLayerTreeGroup, children))))
        }),
    ),
    (
        "rna_GreasePencil_active_layer_get",
        Func::PointerGet(|r, p| active(r, p, GP_LAYER_TREE_LEAF, "GreasePencilLayer")),
    ),
    (
        "rna_GreasePencil_active_group_get",
        Func::PointerGet(|r, p| active(r, p, GP_LAYER_TREE_GROUP, "GreasePencilLayerGroup")),
    ),
    (
        "rna_GreasePencilTreeNode_name_get",
        Func::StringGet(|r, p| pointed_text(r, p.dna()?.offset(offset_of!(GreasePencilLayerTreeNode, name)))),
    ),
    (
        "rna_GreasePencilLayer_pass_index_get",
        Func::IntGet(|r, p| Ok(layer_value(r, p, b"pass_index", CD_PROP_INT32)?.unwrap_or(0))),
    ),
    (
        "rna_GreasePencilLayer_radius_offset_get",
        Func::FloatGet(|r, p| Ok(layer_value(r, p, b"radius_offset", CD_PROP_FLOAT)?.unwrap_or(0.0))),
    ),
    (
        "rna_GreasePencilLayer_tint_color_get",
        Func::FloatArrayGet(|r, p, v| {
            for (to, from) in v.iter_mut().zip(tint(r, p)?).take(3) {
                *to = from;
            }
            Ok(())
        }),
    ),
    (
        "rna_GreasePencilLayer_tint_factor_get",
        Func::FloatGet(|r, p| {
            let [.., factor] = tint(r, p)?;
            Ok(factor)
        }),
    ),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
