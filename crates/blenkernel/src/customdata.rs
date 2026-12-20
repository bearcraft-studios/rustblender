// SPDX-FileCopyrightText: 2006 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesdna/DNA_customdata_types.h and DNA_attribute_types.h
// (v5.3.1): the layer type numbers stored in files, and finding a layer by type and name.

use blenloader::{BlendFile, BlockRef, Compare, StructRef};
use dna::DnaStruct;

/// `eCustomDataType` values as stored in files. These numbers never change.
pub mod cd {
    pub const MVERT: i64 = 0;
    pub const MEDGE: i64 = 3;
    pub const PROP_FLOAT: i64 = 10;
    pub const PROP_INT32: i64 = 11;
    pub const PROP_BYTE_COLOR: i64 = 17;
    pub const PROP_FLOAT4X4: i64 = 20;
    pub const PROP_INT16_2D: i64 = 22;
    pub const PROP_FLOAT4: i64 = 24;
    pub const CUSTOMLOOPNORMAL: i64 = 41;
    pub const MPOLY: i64 = 25;
    pub const MLOOP: i64 = 26;
    pub const PROP_INT8: i64 = 45;
    pub const PROP_INT32_2D: i64 = 46;
    pub const PROP_COLOR: i64 = 47;
    pub const PROP_FLOAT3: i64 = 48;
    pub const PROP_FLOAT2: i64 = 49;
    pub const PROP_BOOL: i64 = 50;
    pub const PROP_QUATERNION: i64 = 52;
}

/// One layer of a `CustomData` (a mesh's per-vertex, per-edge, per-face or per-corner data).
#[derive(Clone, Copy)]
pub struct Layer<'a> {
    pub kind: i64,
    pub block: BlockRef<'a>,
}

/// Finds a layer by type and (when given) name in the `CustomData` member `cd_member` of
/// `owner`. A named layer not found there is looked up in the `AttributeStorage` too, where 5.0
/// files keep mesh attributes.
#[must_use]
pub fn find_layer<'a>(owner: &StructRef<'a>, cd_member: &str, kind: i64, name: Option<&str>) -> Option<Layer<'a>> {
    find_custom_data_layer(owner, cd_member, kind, name)
        .or_else(|| name.and_then(|n| find_attribute(owner, n)).map(|block| Layer { kind, block }))
}

/// Whether the file stores `T` exactly as the current DNA does (then it is read typed, in place).
fn current_layout<T: DnaStruct>(file: &BlendFile) -> bool {
    let (Some(plan), Some(i)) = (file.reconstruct(), file.sdna.struct_index_by_name(T::NAME)) else { return false };
    plan.compare.get(i) == Some(&Compare::Equal) && plan.new_index.get(i) == Some(&Some(T::SDNA_INDEX))
}

/// A `char[]` name equals `s`.
fn name_eq(chars: &[u8], s: &str) -> bool {
    let end = chars.iter().position(|&c| c == 0).unwrap_or(chars.len());
    chars.get(..end) == Some(s.as_bytes())
}

/// The embedded struct member `member` of `owner`, as the current DNA's `T` (when the file stores
/// both in the current layout).
fn member_typed<T: DnaStruct>(owner: &StructRef<'_>, member: &str) -> Option<T> {
    let m = owner.st.member(member)?;
    if m.size != size_of::<T>() || !current_layout::<T>(owner.file) {
        return None;
    }
    Some(bytemuck::pod_read_unaligned(owner.bytes.get(m.offset..m.offset + m.size)?))
}

/// The layer lookup on typed structs, for files with the current `CustomData` layout: no member
/// lookups by name, no strings made. `None` when the file has another layout.
fn find_custom_data_layer_typed<'a>(
    owner: &StructRef<'a>,
    cd_member: &str,
    kind: i64,
    name: Option<&str>,
) -> Option<Option<Layer<'a>>> {
    let cd: dna::CustomData = member_typed(owner, cd_member)?;
    if !current_layout::<dna::CustomDataLayer>(owner.file) {
        return None;
    }
    let file = owner.file;
    let Some(layers) = file.resolve(owner.scope, cd.layers.0) else { return Some(None) };
    let list = layers.typed::<dna::CustomDataLayer>()?;
    let total = usize::try_from(cd.totlayer).unwrap_or(0);
    // As the lookup by name: the first matching layer whose data is found.
    Some(list.iter().take(total).find_map(|l| {
        if i64::from(l.r#type) != kind || name.is_some_and(|n| !name_eq(&l.name, n)) {
            return None;
        }
        file.resolve(owner.scope, l.data.0).map(|block| Layer { kind, block })
    }))
}

fn find_custom_data_layer<'a>(
    owner: &StructRef<'a>,
    cd_member: &str,
    kind: i64,
    name: Option<&str>,
) -> Option<Layer<'a>> {
    if let Some(found) = find_custom_data_layer_typed(owner, cd_member, kind, name) {
        return found;
    }
    let cdata = owner.sub(cd_member)?;
    let total = usize::try_from(cdata.int("totlayer")?).ok()?;
    let layers = cdata.deref("layers")?;
    let st = owner.file.sdna.struct_by_name("CustomDataLayer")?;
    (0..total).find_map(|i| {
        let layer = layers.get_as(st, i)?;
        if layer.int("type")? != kind {
            return None;
        }
        if let Some(want) = name
            && layer.string("name")?.as_ref() != want
        {
            return None;
        }
        let block = layer.deref("data")?;
        Some(Layer { kind, block })
    })
}

/// Finds a generic attribute stored in the newer `AttributeStorage` (5.0 on) by name.
/// Returns the block holding its data: the whole array, or one value when the attribute is
/// stored as a single value (`AttrStorageType::Single`, or an array flagged `is_single`), which
/// callers spread over the domain.
#[must_use]
pub fn find_attribute<'a>(owner: &StructRef<'a>, name: &str) -> Option<BlockRef<'a>> {
    /// `AttrStorageType` values.
    const STORAGE_ARRAY: i64 = 0;
    const STORAGE_SINGLE: i64 = 1;
    if let Some(found) = find_attribute_typed(owner, name) {
        return found;
    }
    let storage = owner.sub("attribute_storage")?;
    let total = usize::try_from(storage.int("dna_attributes_num")?).ok()?;
    let attrs = storage.deref("dna_attributes")?;
    let st = owner.file.sdna.struct_by_name("Attribute")?;
    let array_st = owner.file.sdna.struct_by_name("AttributeArray")?;
    let single_st = owner.file.sdna.struct_by_name("AttributeSingle");
    (0..total).find_map(|i| {
        let attr = attrs.get_as(st, i)?;
        let attr_name = owner.file.resolve(attr.scope, attr.ptr("name")?)?;
        let raw = attr_name.data();
        let end = raw.iter().position(|&c| c == 0).unwrap_or(raw.len());
        if raw.get(..end)? != name.as_bytes() {
            return None;
        }
        match attr.int("storage_type")? {
            STORAGE_ARRAY => attr.deref("data")?.get_as(array_st, 0)?.deref("data"),
            STORAGE_SINGLE => attr.deref("data")?.get_as(single_st?, 0)?.deref("data"),
            _ => None,
        }
    })
}

/// [`find_attribute`] on typed structs, for files with the current `AttributeStorage` layout.
fn find_attribute_typed<'a>(owner: &StructRef<'a>, name: &str) -> Option<Option<BlockRef<'a>>> {
    let storage: dna::AttributeStorage = member_typed(owner, "attribute_storage")?;
    let file = owner.file;
    if !current_layout::<dna::Attribute>(file)
        || !current_layout::<dna::AttributeArray>(file)
        || !current_layout::<dna::AttributeSingle>(file)
    {
        return None;
    }
    let scope = owner.scope;
    let Some(attrs) = file.resolve(scope, storage.dna_attributes.0) else { return Some(None) };
    let list = attrs.typed::<dna::Attribute>()?;
    let total = usize::try_from(storage.dna_attributes_num).unwrap_or(0);
    // As the lookup by name: the first attribute of that name whose data is found.
    Some(list.iter().take(total).find_map(|a| {
        if !file.resolve(scope, a.name.0).is_some_and(|n| name_eq(n.data(), name)) {
            return None;
        }
        let holder = file.resolve(scope, a.data.0)?;
        let data = match a.storage_type {
            0 => holder.typed_first::<dna::AttributeArray>()?.data,
            1 => holder.typed_first::<dna::AttributeSingle>()?.data,
            _ => return None,
        };
        file.resolve(scope, data.0)
    }))
}
