// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/idprop.cc and idprop_create.cc (the parts
// versioning uses), and the `version_cycles_*` helpers of
// source/blender/blenloader/intern/versioning_common.cc (v5.3.1).

//! Custom properties (`IDProperty`) in a file's blocks: groups, values, copies.

use super::enums as e;
use crate::bmain::{ListAt, Main};
use core::mem::offset_of;
use dna::{IDProperty, IDPropertyData, Ptr};

const GROUP: usize = offset_of!(IDProperty, data) + offset_of!(IDPropertyData, group);

/// The list of a group's properties.
fn group_at(group: usize) -> ListAt {
    ListAt { block: group, offset: GROUP }
}

/// The properties in a group, in order.
pub(super) fn items(main: &Main<'_>, group: usize) -> Vec<usize> {
    if main.get::<IDProperty>(group, 0).is_none_or(|p| i32::from(p.r#type) != e::IDP_GROUP) {
        return Vec::new();
    }
    main.list(group, main.list_base(group_at(group)).first_)
}

/// `IDP_GetPropertyFromGroup`.
pub(super) fn find(main: &Main<'_>, group: usize, name: &str) -> Option<usize> {
    items(main, group).into_iter().find(|&p| main.get::<IDProperty>(p, 0).is_some_and(|p| dna::str_of(&p.name) == name))
}

/// `IDP_GetPropertyTypeFromGroup`.
pub(super) fn find_type(main: &Main<'_>, group: usize, name: &str, ty: i32) -> Option<usize> {
    find(main, group, name).filter(|&p| main.get::<IDProperty>(p, 0).is_some_and(|p| i32::from(p.r#type) == ty))
}

fn new(main: &mut Main<'_>, owner: usize, name: &str, ty: i32, f: impl FnOnce(&mut IDProperty)) -> usize {
    let mut p: IDProperty = bytemuck::Zeroable::zeroed();
    p.r#type = ty as i8;
    dna::set_str(&mut p.name, name);
    f(&mut p);
    main.add_struct(owner, &p)
}

/// `bke::idprop::create_group`.
pub(super) fn new_group(main: &mut Main<'_>, owner: usize, name: &str) -> usize {
    new(main, owner, name, e::IDP_GROUP, |_| {})
}

/// `bke::idprop::create(name, int)`.
pub(super) fn new_int(main: &mut Main<'_>, owner: usize, name: &str, value: i32) -> usize {
    new(main, owner, name, e::IDP_INT, |p| p.data.val = value)
}

/// `bke::idprop::create(name, float)`.
pub(super) fn new_float(main: &mut Main<'_>, owner: usize, name: &str, value: f32) -> usize {
    new(main, owner, name, e::IDP_FLOAT, |p| p.data.val = value.to_bits() as i32)
}

/// `bke::idprop::create(name, string)`.
pub(super) fn new_string(main: &mut Main<'_>, owner: usize, name: &str, value: &str) -> usize {
    let text = main.add_str(owner, value);
    new(main, owner, name, e::IDP_STRING, |p| {
        p.data.pointer = text;
        p.len = value.len() as i32 + 1;
        p.totallen = p.len;
    })
}

/// `IDP_AddToGroup` (the group has no property of that name).
pub(super) fn add(main: &mut Main<'_>, group: usize, item: usize) {
    main.addtail(group_at(group), item);
    main.modify::<IDProperty>(group, 0, |g| g.len += 1);
}

/// `IDP_CopyProperty`: a property and all in it copied into `owner`'s scope, in no list.
pub(super) fn copy(main: &mut Main<'_>, item: usize, owner: usize) -> usize {
    // Its neighbours are not part of it.
    let (next, prev) = (main.pointer_at(item, 0), main.pointer_at(item, 8));
    main.set_pointer(item, 0, Ptr::NULL);
    main.set_pointer(item, 8, Ptr::NULL);
    let c = main.copy_deep(item, owner);
    main.set_pointer(item, 0, next);
    main.set_pointer(item, 8, prev);
    c
}

/// `IDP_FreeProperty`: frees a property in no list, with all in it.
pub(super) fn free(main: &mut Main<'_>, item: usize) {
    main.set_pointer(item, 0, Ptr::NULL);
    main.set_pointer(item, 8, Ptr::NULL);
    main.remove_deep(item, &[]);
}

/// Takes a property out of its group and frees it (`IDP_FreeFromGroup`).
pub(super) fn free_from_group(main: &mut Main<'_>, group: usize, item: usize) {
    main.remlink(group_at(group), item);
    main.modify::<IDProperty>(group, 0, |g| g.len -= 1);
    free(main, item);
}

/// `IDP_string_get`.
pub(super) fn string(main: &Main<'_>, item: usize) -> Option<String> {
    let p = main.get::<IDProperty>(item, 0).filter(|p| i32::from(p.r#type) == e::IDP_STRING)?;
    main.string(item, p.data.pointer)
}

/// The number in an int or bool property.
pub(super) fn int(main: &Main<'_>, item: usize) -> Option<i32> {
    main.get::<IDProperty>(item, 0)
        .filter(|p| matches!(i32::from(p.r#type), e::IDP_INT | e::IDP_BOOLEAN))
        .map(|p| p.data.val)
}

/// The number in a float property (`IDP_float_get`).
pub(super) fn float(main: &Main<'_>, item: usize) -> Option<f32> {
    main.get::<IDProperty>(item, 0)
        .filter(|p| i32::from(p.r#type) == e::IDP_FLOAT)
        .map(|p| f32::from_bits(p.data.val as u32))
}

/// `IDP_ID_system_properties_get` and the group `name` in it, of the type `IDP_GROUP`: where an
/// engine or add-on keeps its settings of an ID (`version_cycles_properties_from_ID`).
pub(super) fn engine_group(main: &Main<'_>, owner: usize, system_properties: Ptr, name: &str) -> Option<usize> {
    find_type(main, main.resolve(owner, system_properties)?, name, e::IDP_GROUP)
}

/// `version_cycles_properties_from_ID` for an ID block.
pub(super) fn cycles(main: &Main<'_>, id: usize) -> Option<usize> {
    engine_group(main, id, main.pointer_at(id, offset_of!(dna::ID, system_properties)), "cycles")
}

/// `version_cycles_visibility_properties_from_ID`.
pub(super) fn cycles_visibility(main: &Main<'_>, id: usize) -> Option<usize> {
    engine_group(main, id, main.pointer_at(id, offset_of!(dna::ID, system_properties)), "cycles_visibility")
}

/// `version_cycles_property_float`.
pub(super) fn float_or(main: &Main<'_>, group: usize, name: &str, default: f32) -> f32 {
    find(main, group, name).and_then(|p| float(main, p)).unwrap_or(default)
}

/// `version_cycles_property_int`.
pub(super) fn int_or(main: &Main<'_>, group: usize, name: &str, default: i32) -> i32 {
    find_type(main, group, name, e::IDP_INT).and_then(|p| int(main, p)).unwrap_or(default)
}

/// `version_cycles_property_boolean`.
pub(super) fn bool_or(main: &Main<'_>, group: usize, name: &str, default: bool) -> bool {
    int_or(main, group, name, i32::from(default)) != 0
}

/// `version_cycles_property_int_set`.
pub(super) fn set_int(main: &mut Main<'_>, group: usize, name: &str, value: i32) {
    match find_type(main, group, name, e::IDP_INT) {
        Some(p) => {
            main.modify::<IDProperty>(p, 0, |p| p.data.val = value);
        }
        None => {
            let p = new_int(main, group, name, value);
            add(main, group, p);
        }
    }
}
