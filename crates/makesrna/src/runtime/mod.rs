// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The callbacks of the definitions, a module per file of the original (its `RNA_RUNTIME` half),
//! under the original's names.
//!
//! A name a definition uses that isn't registered here is a seam: the property answers with
//! [`rna::RnaError::NotPorted`] and that name.

#[rustfmt::skip]
// Written as the original has it; the types of members are not looked up twice.
#[allow(
    unused_parens,
    unused_variables,
    clippy::double_parens,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    clippy::possible_missing_else,
    clippy::assign_op_pattern,
    clippy::needless_bool,
    clippy::collapsible_if,
    clippy::manual_clamp,
    clippy::excessive_precision
)]
mod access;
#[rustfmt::skip]
mod color_names;
#[rustfmt::skip]
#[allow(non_upper_case_globals, unused_parens, unused_variables, clippy::double_parens)]
#[allow(clippy::unnecessary_cast, clippy::useless_conversion, clippy::manual_clamp, clippy::needless_bool)]
mod items;
#[rustfmt::skip]
#[allow(clippy::unnecessary_cast)]
mod refine;
mod anim_paths;
#[allow(non_snake_case)]
mod rna_ID;
mod rna_action;
mod rna_armature;
mod rna_attribute;
mod rna_brush;
mod rna_camera;
mod rna_color;
mod rna_curve;
mod rna_grease_pencil;
mod rna_image;
mod rna_layer;
mod rna_main;
mod rna_mesh;
mod rna_meta;
mod rna_modifier;
mod rna_nodetree;
mod rna_object;
mod rna_particle;
mod rna_rigidbody;
mod rna_rna;
mod rna_scene;
mod rna_screen;
mod rna_space;
mod rna_texture;
pub mod shape_keys;
mod types;
#[rustfmt::skip]
mod update;
mod active_items;
mod update_events;
mod vertex_groups;

use rna::{CollectionPropertyIterator, Data, DataPtr, IterState, PointerRna, Registry, Res, Rna, RnaError, StructId};

/// What is ported.
#[must_use]
pub fn registry() -> Registry {
    let mut r = Registry::new();
    rna::register_iterators(&mut r);
    r.add(crate::define::node_rna::NODE_ITEMS);
    access::register(&mut r);
    items::register(&mut r);
    refine::register(&mut r);
    types::register(&mut r);
    update::register(&mut r);
    update_events::register(&mut r);
    rna_ID::register(&mut r);
    rna_action::register(&mut r);
    rna_armature::register(&mut r);
    rna_attribute::register(&mut r);
    rna_brush::register(&mut r);
    rna_grease_pencil::register(&mut r);
    rna_particle::register(&mut r);
    rna_space::register(&mut r);
    rna_camera::register(&mut r);
    rna_color::register(&mut r);
    rna_image::register(&mut r);
    rna_layer::register(&mut r);
    rna_curve::register(&mut r);
    rna_main::register(&mut r);
    rna_mesh::register(&mut r);
    rna_meta::register(&mut r);
    rna_modifier::register(&mut r);
    vertex_groups::register(&mut r);
    active_items::register(&mut r);
    rna_texture::register(&mut r);
    rna_nodetree::register(&mut r);
    rna_object::register(&mut r);
    rna_rigidbody::register(&mut r);
    rna_rna::register(&mut r);
    rna_scene::register(&mut r);
    rna_screen::register(&mut r);
    r
}

/// A struct the definitions have, by name (`RNA_Camera`).
fn of_name(r: &Rna, name: &str) -> Res<StructId> {
    r.brna.struct_find(name).ok_or(RnaError::WrongType)
}

/// Goes through items gathered at once.
fn gathered(iter: &mut CollectionPropertyIterator, items: Vec<PointerRna>) {
    iter.valid = !items.is_empty();
    iter.internal = IterState::Items { items: items.into(), index: 0 };
}

fn items_next(_r: &Rna, iter: &mut CollectionPropertyIterator) -> Res<()> {
    if let IterState::Items { items, index } = &mut iter.internal {
        *index += 1;
        iter.valid = *index < items.len();
    }
    Ok(())
}

fn items_get(_r: &Rna, iter: &CollectionPropertyIterator) -> Res<PointerRna> {
    let IterState::Items { items, index } = &iter.internal else { return Err(RnaError::WrongType) };
    Ok(items.get(*index).cloned().unwrap_or_default())
}

/// `RNA_pointer_create_with_parent` with data inside the struct at `at`.
fn part(r: &Rna, p: &PointerRna, at: DataPtr, type_name: &str) -> Res<PointerRna> {
    r.pointer_create_with_parent(p, of_name(r, type_name)?, Data::Dna(at))
}

/// `RNA_pointer_create_with_parent` with what the pointer at `at` points at.
fn pointed(r: &Rna, p: &PointerRna, at: DataPtr, type_name: &str) -> Res<PointerRna> {
    let to = r.main()?.follow(at)?;
    r.pointer_create_with_parent(p, of_name(r, type_name)?, to.map_or(Data::Null, Data::Dna))
}

/// `RNA_pointer_create_with_parent` with an item of the list at `at` (`BLI_findlink`).
fn nth(r: &Rna, p: &PointerRna, at: DataPtr, index: i32, type_name: &str) -> Res<PointerRna> {
    let items = rna_screen::links(r, at)?;
    let item = usize::try_from(index).ok().and_then(|i| items.get(i));
    r.pointer_create_with_parent(p, of_name(r, type_name)?, item.map_or(Data::Null, |&i| Data::Dna(i)))
}

/// `RNA_id_pointer_create` with the ID the pointer at `at` points at.
fn pointed_id(r: &Rna, at: DataPtr) -> Res<PointerRna> {
    r.main()?.follow(at)?.map_or(Ok(PointerRna::default()), |id| r.id_pointer_create(id))
}

/// The number of links in the list at `at`.
fn count(r: &Rna, at: DataPtr) -> Res<i32> {
    Ok(rna_screen::links(r, at)?.len() as i32)
}

/// What the pointer at `at` points at, which must be there.
fn target(r: &Rna, at: DataPtr) -> Res<DataPtr> {
    r.main()?.follow(at)?.ok_or(RnaError::NoData)
}

/// The text the pointer at `at` points at.
fn pointed_text(r: &Rna, at: DataPtr) -> Res<Vec<u8>> {
    let main = r.main()?;
    main.follow(at)?.map_or(Ok(Vec::new()), |text| Ok(main.c_str(text)?.to_vec()))
}

/// `BLI_strncpy`: as much of the text as fits, ended by a 0.
fn strncpy(to: &mut [u8], from: &[u8]) {
    let n = from.len().min(to.len().saturating_sub(1));
    for (i, to) in to.iter_mut().enumerate() {
        match from.get(i) {
            Some(&c) if i < n => *to = c,
            _ => {
                *to = 0;
                break;
            }
        }
    }
}

/// Writes a matrix, a column after the other, with its last column's place.
fn set_matrix(v: &mut [f32], mut m: [[f32; 4]; 4], at: [f32; 3]) {
    let [x, y, z] = at;
    let [.., last] = &mut m;
    *last = [x, y, z, 1.0];
    for (to, from) in v.iter_mut().zip(m.iter().flatten()) {
        *to = *from;
    }
}

/// The text in a `char` array of DNA.
fn chars(text: &[u8]) -> Vec<u8> {
    text.split(|&c| c == 0).next().unwrap_or(text).to_vec()
}
