// SPDX-FileCopyrightText: 2006 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/attribute_legacy_convert.cc with
// `CustomData_update_typemap` (customdata.cc) and `BLI_uniquename_cb` (blenlib/intern/
// string_utils.cc) (v5.3.1).

//! Attributes of geometry: their move from `CustomData` to `AttributeStorage`, and their names.

use super::enums as e;
use crate::bmain::Main;
use core::mem::offset_of;
use dna::Ptr;

/// The names of the attributes in an `AttributeStorage` (in `owner`'s scope), in order, with
/// the block of the attribute array.
pub(super) fn attribute_names(
    main: &Main<'_>,
    owner: usize,
    storage: &dna::AttributeStorage,
) -> (Option<usize>, Vec<String>) {
    let Some(block) = main.resolve(owner, storage.dna_attributes) else { return (None, Vec::new()) };
    let attrs = main.get_all::<dna::Attribute>(block);
    let n = usize::try_from(storage.dna_attributes_num).unwrap_or(0).min(attrs.len());
    let names = attrs
        .iter()
        .take(n)
        .map(|a| main.resolve(owner, a.name).map(|b| dna::str_of(main.data(b)).into_owned()).unwrap_or_default())
        .collect();
    (Some(block), names)
}

/// `MutableAttributeAccessor::rename` without overwriting: `from` becomes `to` unless `to` is
/// taken.
pub(super) fn rename_attribute(
    main: &mut Main<'_>,
    owner: usize,
    storage: &dna::AttributeStorage,
    from: &str,
    to: &str,
) {
    let (Some(block), names) = attribute_names(main, owner, storage) else { return };
    if names.iter().any(|n| n == to) {
        return;
    }
    let Some(k) = names.iter().position(|n| n == from) else { return };
    let mut bytes = to.as_bytes().to_vec();
    bytes.push(0);
    let name = main.add_raw(owner, bytes);
    let mut attrs = main.get_all::<dna::Attribute>(block);
    if let Some(a) = attrs.get_mut(k) {
        a.name = name;
    }
    main.set_array(block, &attrs);
}

/// `custom_data_type_to_attr_type`: the generic attribute type (`AttrType`) of a `CustomData`
/// layer type (`eCustomDataType`), for the types that are generic attributes.
pub(super) fn attr_type_of(cd_type: i32) -> Option<i16> {
    Some(match cd_type {
        10 => 5,  // CD_PROP_FLOAT: Float
        11 => 3,  // CD_PROP_INT32: Int32
        12 => 12, // CD_PROP_STRING: String
        17 => 9,  // CD_PROP_BYTE_COLOR: ColorByte
        20 => 8,  // CD_PROP_FLOAT4X4: Float4x4
        22 => 2,  // CD_PROP_INT16_2D: Int16_2D
        24 => 13, // CD_PROP_FLOAT4: Float4
        45 => 1,  // CD_PROP_INT8: Int8
        46 => 4,  // CD_PROP_INT32_2D: Int32_2D
        47 => 10, // CD_PROP_COLOR: ColorFloat
        48 => 7,  // CD_PROP_FLOAT3: Float3
        49 => 6,  // CD_PROP_FLOAT2: Float2
        50 => 0,  // CD_PROP_BOOL: Bool
        52 => 11, // CD_PROP_QUATERNION: Quaternion
        _ => return None,
    })
}

/// `custom_data_type_to_socket_type`, for the types a Viewer node showed.
pub(super) fn cd_type_to_socket_type(cd_type: i32) -> Option<i32> {
    Some(match cd_type {
        e::CD_PROP_FLOAT => e::SOCK_FLOAT,
        e::CD_PROP_INT32 => e::SOCK_INT,
        e::CD_PROP_FLOAT2 | e::CD_PROP_FLOAT3 => e::SOCK_VECTOR,
        e::CD_PROP_BOOL => e::SOCK_BOOLEAN,
        e::CD_PROP_COLOR | e::CD_PROP_BYTE_COLOR => e::SOCK_RGBA,
        e::CD_PROP_STRING => e::SOCK_STRING,
        e::CD_PROP_QUATERNION => e::SOCK_ROTATION,
        e::CD_PROP_FLOAT4X4 => e::SOCK_MATRIX,
        _ => return None,
    })
}

/// `BLI_string_split_name_number`: `("name", 1)` for `"name.001"`, `("name", 0)` for `"name"`.
pub(super) fn split_name_number(name: &str, delim: char) -> (&str, i32) {
    if let Some((left, digits)) = name.rsplit_once(delim)
        && !digits.is_empty()
        && digits.bytes().all(|c| c.is_ascii_digit())
        && let Ok(n) = digits.parse::<i32>()
    {
        return (left, n);
    }
    (name, 0)
}

/// `BLI_uniquename_cb`: `name`, with a number after `delim` when it is taken.
pub(super) fn unique_name_with(delim: char, name: &str, taken: impl Fn(&str) -> bool) -> String {
    if !taken(name) {
        return name.to_owned();
    }
    let (left, mut number) = split_name_number(name, delim);
    loop {
        number += 1;
        let candidate = format!("{left}{delim}{number:03}");
        if !taken(&candidate) {
            return candidate;
        }
    }
}

/// `AttributeStorage::unique_name_calc`.
pub(super) fn unique_name(taken: &[String], name: &str) -> String {
    unique_name_with('.', if name.is_empty() { "Attribute" } else { name }, |n| taken.iter().any(|t| t == n))
}

/// `CustomData_update_typemap`.
pub(super) fn update_typemap(cd: &mut dna::CustomData, layers: &[dna::CustomDataLayer]) {
    cd.typemap.fill(-1);
    let mut last = -1;
    for (i, l) in layers.iter().enumerate() {
        if l.r#type != last {
            if let Some(slot) = cd.typemap.get_mut(usize::try_from(l.r#type).unwrap_or(usize::MAX)) {
                *slot = i as i32;
            }
            last = l.r#type;
        }
    }
}

/// A struct's `CustomData` to convert: the domain of its layers (`AttrDomain`), and the byte
/// offsets in the struct's block of the `CustomData` and of the number of elements.
pub(super) type Layers = (i8, usize, usize);

/// The 32-bit number at byte `offset` of a block.
fn word(main: &Main<'_>, block: usize, offset: usize) -> i32 {
    main.data(block).get(offset..offset + 4).and_then(|b| b.try_into().ok()).map_or(0, i32::from_le_bytes)
}

/// The struct at byte `offset` of a block.
pub(super) fn member<T: dna::DnaStruct>(main: &Main<'_>, block: usize, offset: usize) -> Option<T> {
    main.data(block).get(offset..offset + size_of::<T>()).map(bytemuck::pod_read_unaligned)
}

/// The attributes in the `AttributeStorage` at byte `storage` of block `at`.
pub(super) fn attributes(main: &Main<'_>, at: usize, storage: usize) -> Vec<dna::Attribute> {
    let Some(s) = member::<dna::AttributeStorage>(main, at, storage) else { return Vec::new() };
    let n = usize::try_from(s.dna_attributes_num).unwrap_or(0);
    main.resolve(at, s.dna_attributes).map(|b| main.get_all(b).into_iter().take(n).collect()).unwrap_or_default()
}

/// Writes the attributes of the `AttributeStorage` at byte `storage` of block `at` anew.
fn set_attributes(main: &mut Main<'_>, at: usize, storage: usize, attrs: &[dna::Attribute]) {
    let Some(mut s) = member::<dna::AttributeStorage>(main, at, storage) else { return };
    s.dna_attributes_num = attrs.len() as i32;
    s.dna_attributes = match main.resolve(at, s.dna_attributes) {
        _ if attrs.is_empty() => Ptr::NULL,
        Some(b) => {
            main.set_array(b, attrs);
            s.dna_attributes
        }
        None => main.add_data(at, attrs),
    };
    main.set_bytes(at, storage, bytemuck::bytes_of(&s));
}

/// The name of an attribute of block `at`'s ID.
pub(super) fn attribute_name(main: &Main<'_>, at: usize, a: &dna::Attribute) -> String {
    main.string(at, a.name).unwrap_or_default()
}

/// `AttributeStorage::add`: an array attribute of `size` elements at `data`, replacing one of the
/// same name.
pub(super) fn add_attribute(
    main: &mut Main<'_>,
    at: usize,
    storage: usize,
    name: &str,
    domain: i8,
    data_type: i16,
    data: Ptr,
    size: i64,
) {
    let mut attrs = attributes(main, at, storage);
    attrs.retain(|a| attribute_name(main, at, a) != name);
    let names: Vec<String> = attrs.iter().map(|a| attribute_name(main, at, a)).collect();
    let name = unique_name(&names, name);
    let mut attr: dna::Attribute = bytemuck::Zeroable::zeroed();
    attr.name = main.add_str(at, &name);
    attr.data_type = data_type;
    attr.domain = domain;
    let mut array: dna::AttributeArray = bytemuck::Zeroable::zeroed();
    array.data = data;
    array.size = size;
    attr.data = main.add_data(at, &[array]);
    attrs.push(attr);
    set_attributes(main, at, storage, &attrs);
}

/// `attribute_legacy_convert_customdata_to_storage`: every generic attribute layer of a struct's
/// `CustomData` moves to its `AttributeStorage` (same data, an `Attribute` with its name and an
/// `AttributeArray` pointing at it); the other layers stay.
pub(super) fn customdata_to_storage(main: &mut Main<'_>, at: usize, domains: &[Layers], storage: usize) {
    for &(domain, cd_at, size_at) in domains {
        let Some(mut cd) = member::<dna::CustomData>(main, at, cd_at) else { continue };
        let Some(block) = main.resolve(at, cd.layers) else { continue };
        let size = i64::from(word(main, at, size_at));
        let n = usize::try_from(cd.totlayer).unwrap_or(0);
        let layers: Vec<dna::CustomDataLayer> = main.get_all(block).into_iter().take(n).collect();
        let (generic, keep): (Vec<_>, Vec<_>) = layers.into_iter().partition(|l| attr_type_of(l.r#type).is_some());
        for l in &generic {
            if let Some(data_type) = attr_type_of(l.r#type) {
                add_attribute(main, at, storage, &dna::str_of(&l.name), domain, data_type, l.data, size);
            }
        }
        if keep.is_empty() {
            main.remove(block);
            cd.layers = Ptr::NULL;
        } else {
            main.set_array(block, &keep);
        }
        cd.totlayer = keep.len() as i32;
        cd.maxlayer = cd.totlayer;
        update_typemap(&mut cd, &keep);
        main.set_bytes(at, cd_at, bytemuck::bytes_of(&cd));
    }
}

/// `mesh_convert_customdata_to_storage` (5.1.19).
pub(super) fn mesh_convert_customdata_to_storage(main: &mut Main<'_>, me: usize) {
    use dna::Mesh;
    customdata_to_storage(
        main,
        me,
        &[
            (0, offset_of!(Mesh, vert_data), offset_of!(Mesh, verts_num)),
            (1, offset_of!(Mesh, edge_data), offset_of!(Mesh, edges_num)),
            (2, offset_of!(Mesh, face_data), offset_of!(Mesh, faces_num)),
            (3, offset_of!(Mesh, corner_data), offset_of!(Mesh, corners_num)),
        ],
        offset_of!(Mesh, attribute_storage),
    );
}

/// `curves_convert_customdata_to_storage` for the `CurvesGeometry` at byte `geometry` of a block.
pub(super) fn curves_customdata_to_storage(main: &mut Main<'_>, at: usize, geometry: usize) {
    use dna::CurvesGeometry;
    customdata_to_storage(
        main,
        at,
        &[
            (0, geometry + offset_of!(CurvesGeometry, point_data), geometry + offset_of!(CurvesGeometry, point_num)),
            (
                4,
                geometry + offset_of!(CurvesGeometry, curve_data_legacy),
                geometry + offset_of!(CurvesGeometry, curve_num),
            ),
        ],
        geometry + offset_of!(CurvesGeometry, attribute_storage),
    );
}

/// `grease_pencil_convert_customdata_to_storage`, and the same for its drawings' strokes.
pub(super) fn grease_pencil_customdata_to_storage(main: &mut Main<'_>, gp: usize) {
    let Some(pencil) = main.get::<dna::GreasePencil>(gp, 0) else { return };
    // The number of layers is nowhere in the struct: it is put where the conversion reads it.
    let layers = super::grease_pencil::layers(main, gp).len() as i32;
    let spare = offset_of!(dna::GreasePencil, _pad2);
    main.set_bytes(gp, spare, &layers.to_le_bytes());
    customdata_to_storage(
        main,
        gp,
        &[(6, offset_of!(dna::GreasePencil, layers_data_legacy), spare)],
        offset_of!(dna::GreasePencil, attribute_storage),
    );
    main.set_bytes(gp, spare, &[0; 4]);
    for d in super::common::pointer_array(main, gp, pencil.drawing_array, pencil.drawing_array_num) {
        if main.get::<dna::GreasePencilDrawing>(d, 0).is_some() {
            curves_customdata_to_storage(main, d, offset_of!(dna::GreasePencilDrawing, geometry));
        }
    }
}

/// Marks an array attribute as one value for all elements (`AttributeArray::is_single`), as
/// `Attribute::SingleData` is written.
pub(super) fn set_single(main: &mut Main<'_>, at: usize, storage: usize, name: &str) {
    let attrs = attributes(main, at, storage);
    if let Some(a) = attrs.iter().find(|a| attribute_name(main, at, a) == name)
        && let Some(b) = main.resolve(at, a.data)
    {
        main.modify::<dna::AttributeArray>(b, 0, |a| a.is_single = 1);
    }
}
