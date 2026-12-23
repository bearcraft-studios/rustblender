// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_attribute.cc and what it uses of
// source/blender/blenkernel/intern/attribute.cc, attribute_access.cc and mesh.cc (v5.3.1). Edit
// meshes keep their attributes elsewhere and wait for BMesh.

//! Attributes: those of meshes, curves, point clouds and Grease Pencil, by name, domain and type,
//! and what is named among them: UV maps and colours.

use super::{anim_paths::set_text, of_name, pointed_text};
use crate::consts::{self, bke::AttrDomain, *};
use dna::{Attribute, AttributeArray, AttributeSingle, AttributeStorage, Curves, GreasePencil, ID, Mesh, PointCloud};
use rna::{
    CollectionPropertyIterator, Data, DataPtr, EnumPropertyItem, Func, PROP_EDITABLE, PointerRna, PropId, Registry,
    Res, Rna, RnaError, item,
};
use std::borrow::Cow;
use std::mem::{offset_of, size_of};

/// `AttributeOwnerType`.
#[derive(Clone, Copy, PartialEq)]
pub enum Owner {
    Mesh,
    PointCloud,
    Curves,
    GreasePencil,
    Drawing,
}

/// Where data keeps its attributes (`owner_from_pointer_rna`): the storage of a Grease Pencil
/// drawing, else that of the ID.
fn storage(r: &Rna, p: &PointerRna) -> Res<(Owner, DataPtr)> {
    // Data inside of a drawing, or the drawing itself.
    let drawing = of_name(r, "GreasePencilDrawing")?;
    let is_drawing = |t: rna::StructId| r.brna.struct_is_a(t, drawing);
    if p.type_.is_some_and(is_drawing) {
        return drawing_storage(p.dna()?);
    }
    if let Some(a) = p.ancestors.iter().rev().find(|a| is_drawing(a.type_))
        && let Data::Dna(at) = a.data
    {
        return drawing_storage(at);
    }
    let owner = p.owner_id.ok_or(RnaError::NoData)?;
    of_id(r, owner)
}

fn drawing_storage(at: DataPtr) -> Res<(Owner, DataPtr)> {
    Ok((Owner::Drawing, at.offset(offset_of!(dna::GreasePencilDrawing, geometry.attribute_storage))))
}

/// `AttributeOwner::from_id`.
fn of_id(r: &Rna, id: DataPtr) -> Res<(Owner, DataPtr)> {
    Ok(match r.main()?.dna::<ID>(id)?.name {
        [b'M', b'E', ..] => (Owner::Mesh, id.offset(offset_of!(Mesh, attribute_storage))),
        [b'P', b'T', ..] => (Owner::PointCloud, id.offset(offset_of!(PointCloud, attribute_storage))),
        [b'C', b'V', ..] => (Owner::Curves, id.offset(offset_of!(Curves, geometry.attribute_storage))),
        [b'G', b'P', ..] => (Owner::GreasePencil, id.offset(offset_of!(GreasePencil, attribute_storage))),
        _ => return Err(RnaError::WrongType),
    })
}

/// The attributes of a storage, in order.
fn all(r: &Rna, storage: DataPtr) -> Res<Vec<DataPtr>> {
    let main = r.main()?;
    let n = main.dna::<AttributeStorage>(storage)?.dna_attributes_num.max(0) as usize;
    let first = main.follow(storage.offset(offset_of!(AttributeStorage, dna_attributes)))?;
    Ok(first.map_or(Vec::new(), |a| (0..n).map(|i| a.offset(i * size_of::<Attribute>())).collect()))
}

/// `attr_type_to_custom_data_type`.
pub(super) fn custom_data_type(data_type: i16) -> Res<i32> {
    use consts::bke::AttrType as T;
    Ok(match i32::from(data_type) {
        T::Bool => CD_PROP_BOOL,
        T::Int8 => CD_PROP_INT8,
        T::Int16_2D => CD_PROP_INT16_2D,
        T::Int32 => CD_PROP_INT32,
        T::Int32_2D => CD_PROP_INT32_2D,
        T::Float => CD_PROP_FLOAT,
        T::Float2 => CD_PROP_FLOAT2,
        T::Float3 => CD_PROP_FLOAT3,
        T::Float4 => CD_PROP_FLOAT4,
        T::Float4x4 => CD_PROP_FLOAT4X4,
        T::ColorByte => CD_PROP_BYTE_COLOR,
        T::ColorFloat => CD_PROP_COLOR,
        T::Quaternion => CD_PROP_QUATERNION,
        T::String => CD_PROP_STRING,
        _ => return Err(RnaError::WrongType),
    })
}

/// `srna_by_custom_data_layer_type`.
fn struct_of_type(r: &Rna, type_: i32) -> Res<rna::StructId> {
    let name = match type_ {
        CD_PROP_FLOAT => "FloatAttribute",
        CD_PROP_INT32 => "IntAttribute",
        CD_PROP_FLOAT3 => "FloatVectorAttribute",
        CD_PROP_FLOAT4 => "Float4Attribute",
        CD_PROP_COLOR => "FloatColorAttribute",
        CD_PROP_BYTE_COLOR => "ByteColorAttribute",
        CD_PROP_STRING => "StringAttribute",
        CD_PROP_BOOL => "BoolAttribute",
        CD_PROP_FLOAT2 => "Float2Attribute",
        CD_PROP_INT8 => "ByteIntAttribute",
        CD_PROP_INT16_2D => "Short2Attribute",
        CD_PROP_INT32_2D => "Int2Attribute",
        CD_PROP_QUATERNION => "QuaternionAttribute",
        CD_PROP_FLOAT4X4 => "Float4x4Attribute",
        _ => return Err(RnaError::WrongType),
    };
    of_name(r, name)
}

/// Which attributes a list shows.
#[derive(Clone, Copy)]
struct Shown {
    domains: &'static [i32],
    types: &'static [i32],
    anonymous: bool,
}

const EVERY: Shown = Shown { domains: &[], types: &[], anonymous: true };
/// `ATTR_DOMAIN_MASK_COLOR` and `CD_MASK_COLOR_ALL`.
const COLORS: Shown = Shown {
    domains: &[AttrDomain::Point, AttrDomain::Corner],
    types: &[CD_PROP_COLOR, CD_PROP_BYTE_COLOR],
    anonymous: true,
};
const UV_MAPS: Shown = Shown { domains: &[AttrDomain::Corner], types: &[CD_PROP_FLOAT2], anonymous: false };
/// `Mesh::uv_map_names`.
const ALL_UV_MAPS: Shown = Shown { anonymous: true, ..UV_MAPS };

fn name_at(r: &Rna, attribute: DataPtr) -> Res<Vec<u8>> {
    pointed_text(r, attribute.offset(offset_of!(Attribute, name)))
}

/// `Mesh::uv_map_names`.
pub(super) fn uv_map_names(r: &Rna, mesh: DataPtr) -> Res<Vec<Vec<u8>>> {
    let maps = shown(r, mesh.offset(offset_of!(Mesh, attribute_storage)), ALL_UV_MAPS)?;
    maps.into_iter().map(|a| name_at(r, a)).collect()
}

fn is_shown(r: &Rna, attribute: DataPtr, shown: Shown) -> Res<bool> {
    let a: &Attribute = r.main()?.dna(attribute)?;
    let in_domains = shown.domains.is_empty() || shown.domains.contains(&i32::from(a.domain));
    let is_type = shown.types.is_empty() || shown.types.contains(&custom_data_type(a.data_type)?);
    // `attribute_name_is_anonymous`.
    Ok(in_domains && is_type && (shown.anonymous || !name_at(r, attribute)?.starts_with(b".a_")))
}

fn shown(r: &Rna, storage: DataPtr, which: Shown) -> Res<Vec<DataPtr>> {
    let mut out = Vec::new();
    for a in all(r, storage)? {
        if is_shown(r, a, which)? {
            out.push(a);
        }
    }
    Ok(out)
}

/// `AttributeStorage::lookup`.
pub(super) fn lookup(r: &Rna, storage: DataPtr, name: &[u8]) -> Res<Option<DataPtr>> {
    for a in all(r, storage)? {
        if name_at(r, a)? == name {
            return Ok(Some(a));
        }
    }
    Ok(None)
}

fn length(r: &Rna, p: &PointerRna, which: Shown) -> Res<i32> {
    Ok(shown(r, storage(r, p)?.1, which)?.len() as i32)
}

/// `rna_AttributeGroup_iterator_begin`, with `type_name` for lists whose items are of one struct.
fn begin(
    r: &Rna,
    iter: &mut CollectionPropertyIterator,
    p: &PointerRna,
    which: Shown,
    type_name: Option<&str>,
) -> Res<()> {
    let mut items = Vec::new();
    for a in shown(r, storage(r, p)?.1, which)? {
        let type_ = match type_name {
            Some(n) => of_name(r, n)?,
            None => struct_of_type(r, custom_data_type(r.main()?.dna::<Attribute>(a)?.data_type)?)?,
        };
        items.push(r.pointer_create_with_parent(p, type_, Data::Dna(a))?);
    }
    super::gathered(iter, items);
    Ok(())
}

/// `rna_AttributeGroup_lookup_string`, which finds anonymous ones too, also where the list leaves
/// them out.
fn by_name(r: &Rna, p: &PointerRna, name: &[u8], which: Shown, type_name: Option<&str>) -> Res<PointerRna> {
    let which = Shown { anonymous: true, ..which };
    match lookup(r, storage(r, p)?.1, name)? {
        Some(a) if is_shown(r, a, which)? => {
            let type_ = match type_name {
                Some(n) => of_name(r, n)?,
                None => struct_of_type(r, custom_data_type(r.main()?.dna::<Attribute>(a)?.data_type)?)?,
            };
            r.pointer_create_with_parent(p, type_, Data::Dna(a))
        }
        _ => Ok(PointerRna::default()),
    }
}

/// `BKE_attribute_to_index`: -1 without it.
fn index_of(r: &Rna, p: &PointerRna, name: &[u8], which: Shown) -> Res<i32> {
    for (i, a) in shown(r, storage(r, p)?.1, which)?.into_iter().enumerate() {
        if name_at(r, a)? == name {
            return Ok(i as i32);
        }
    }
    Ok(-1)
}

/// A name a mesh keeps of one of its attributes.
fn mesh_name(r: &Rna, p: &PointerRna, member: usize) -> Res<Vec<u8>> {
    pointed_text(r, p.owner_id.ok_or(RnaError::NoData)?.offset(member))
}

/// `BKE_attribute_from_index`, its name.
fn name_from_index(r: &Rna, p: &PointerRna, index: i32, which: Shown) -> Res<Option<Vec<u8>>> {
    let all = shown(r, storage(r, p)?.1, which)?;
    let found = usize::try_from(index).ok().and_then(|i| all.get(i));
    found.map(|&a| name_at(r, a)).transpose()
}

/// Has a mesh keep another name of one of its attributes, or none (`Mesh::uv_maps_active_set` and its like).
/// No mesh is being edited here, and none has the triangles and quads of old files
/// (`BKE_mesh_tessface_clear`) any more.
fn mesh_name_set(r: &mut Rna, p: &PointerRna, member: usize, name: &[u8]) -> Res<()> {
    let at = p.owner_id.ok_or(RnaError::NoData)?.offset(member);
    if name.is_empty() {
        let main = r.main_mut()?;
        if let Some(old) = main.follow(at)? {
            main.free(old);
        }
        return main.write(at, dna::Ptr::NULL);
    }
    set_text(r, at, &String::from_utf8_lossy(name))
}

/// The setters by number, which leave a mesh as it is when there is no such attribute.
fn mesh_index_set(r: &mut Rna, p: &PointerRna, index: i32, which: Shown, member: usize) -> Res<()> {
    match name_from_index(r, p, index, which)? {
        Some(name) => mesh_name_set(r, p, member, &name),
        None => Ok(()),
    }
}

/// The name of the attribute a pointer is to: nothing for no attribute.
fn pointer_name(r: &Rna, value: &PointerRna) -> Res<Vec<u8>> {
    if let Data::Dna(at) = value.data { name_at(r, at) } else { Ok(Vec::new()) }
}

/// Where [`active_index`] is.
fn active_index_at(r: &Rna, p: &PointerRna) -> Res<DataPtr> {
    let (owner, at) = storage(r, p)?;
    let id = p.owner_id.ok_or(RnaError::NoData)?;
    Ok(match owner {
        Owner::Mesh => id.offset(offset_of!(Mesh, attributes_active_index)),
        Owner::PointCloud => id.offset(offset_of!(PointCloud, attributes_active_index)),
        Owner::Curves => id.offset(offset_of!(Curves, geometry.attributes_active_index)),
        Owner::GreasePencil => id.offset(offset_of!(GreasePencil, attributes_active_index)),
        Owner::Drawing => {
            let geometry = at.offset(0usize.wrapping_sub(offset_of!(dna::CurvesGeometry, attribute_storage)));
            geometry.offset(offset_of!(dna::CurvesGeometry, attributes_active_index))
        }
    })
}

fn active_index_set(r: &mut Rna, p: &PointerRna, value: i32) -> Res<()> {
    let at = active_index_at(r, p)?;
    r.main_mut()?.write(at, value.max(-1))
}

/// `get_builtin_domain_and_type`: what an attribute of a name that has a meaning must be.
fn builtin(owner: Owner, name: &[u8]) -> Option<(i32, i32)> {
    use AttrDomain as D;
    Some(match (owner, name) {
        (Owner::Mesh | Owner::PointCloud | Owner::Curves, b"position") => (D::Point, CD_PROP_FLOAT3),
        (Owner::Mesh, b"material_index") => (D::Face, CD_PROP_INT32),
        (Owner::Mesh, b".edge_verts") => (D::Edge, CD_PROP_INT32_2D),
        (Owner::Mesh, b".corner_vert" | b".corner_edge") => (D::Corner, CD_PROP_INT32),
        (Owner::Mesh, b"sharp_face") => (D::Face, CD_PROP_BOOL),
        (Owner::Mesh, b"sharp_edge") => (D::Edge, CD_PROP_BOOL),
        (Owner::Curves, b"radius" | b"tilt" | b"nurbs_weight") => (D::Point, CD_PROP_FLOAT),
        (Owner::Curves, b"handle_left" | b"handle_right" | b"custom_normal") => (D::Point, CD_PROP_FLOAT3),
        (Owner::Curves, b"handle_type_left" | b"handle_type_right") => (D::Point, CD_PROP_INT8),
        (Owner::Curves, b"nurbs_order" | b"normal_mode" | b"knots_mode" | b"curve_type") => (D::Curve, CD_PROP_INT8),
        (Owner::Curves, b"resolution" | b"material_index") => (D::Curve, CD_PROP_INT32),
        (Owner::Curves, b"cyclic") => (D::Curve, CD_PROP_BOOL),
        _ => return None,
    })
}

/// `BKE_uv_map_pin_name_get`.
fn pin_name(name: &[u8]) -> Vec<u8> {
    const MAX_CUSTOMDATA_LAYER_NAME: usize = 68;
    let name = String::from_utf8_lossy(name);
    let mut end = name.len().min(MAX_CUSTOMDATA_LAYER_NAME - 4 - 1);
    while !name.is_char_boundary(end) {
        end -= 1;
    }
    [b".pn.", name.as_bytes().get(..end).unwrap_or(&[])].concat()
}

/// `BKE_attribute_rename`: an attribute that has the new name already is lost.
fn rename(r: &mut Rna, p: &PointerRna, old: &[u8], new: &[u8]) -> Res<()> {
    let (owner, storage) = storage(r, p)?;
    if is_required(owner, old) || new.is_empty() {
        return Ok(());
    }
    let Some(at) = lookup(r, storage, old)? else { return Ok(()) };
    let (domain, type_) = {
        let a: &Attribute = r.main()?.dna(at)?;
        (i32::from(a.domain), custom_data_type(a.data_type)?)
    };
    // Only meshes and curves are asked what a name stands for.
    if matches!(owner, Owner::Mesh | Owner::Curves) && builtin(owner, new).is_some_and(|b| b != (domain, type_)) {
        return Ok(());
    }
    if owner == Owner::Mesh {
        if type_ == CD_PROP_FLOAT2 {
            rename(r, p, &pin_name(old), &pin_name(new))?;
        }
        for member in [
            offset_of!(Mesh, active_color_attribute),
            offset_of!(Mesh, default_color_attribute),
            offset_of!(Mesh, active_uv_map_attribute),
            offset_of!(Mesh, default_uv_map_attribute),
        ] {
            if mesh_name(r, p, member)? == old {
                mesh_name_set(r, p, member, new)?;
            }
        }
    }
    // The pins' names may have moved it.
    let Some(at) = lookup(r, storage, old)? else { return Ok(()) };
    let lost = lookup(r, storage, new)?.filter(|a| *a != at);
    set_text(r, at.offset(offset_of!(Attribute, name)), &String::from_utf8_lossy(new))?;
    if let Some(lost) = lost {
        remove(r, storage, lost)?;
    }
    Ok(())
}

/// `Mesh::vert_positions_for_write`: where they begin.
pub(super) fn mesh_positions(r: &Rna, mesh: DataPtr) -> Res<Option<DataPtr>> {
    let Some(at) = lookup(r, mesh.offset(offset_of!(Mesh, attribute_storage)), b"position")? else { return Ok(None) };
    let main = r.main()?;
    let array = main.follow(at.offset(offset_of!(Attribute, data)))?;
    // `AttributeArray.data` is first.
    array.map_or(Ok(None), |a| main.follow(a))
}

/// Takes an attribute out of a storage.
fn remove(r: &mut Rna, storage: DataPtr, at: DataPtr) -> Res<()> {
    let all = all(r, storage)?;
    let data = at.offset(offset_of!(Attribute, data));
    if let Some(array) = r.main()?.follow(data)? {
        // `AttributeArray.data` and `AttributeSingle.data` are both first.
        let main = r.main_mut()?;
        if let Some(values) = main.follow(array)? {
            main.free(values);
        }
        main.free(array);
    }
    let main = r.main_mut()?;
    if let Some(name) = main.follow(at.offset(offset_of!(Attribute, name)))? {
        main.free(name);
    }
    for pair in all.windows(2).skip_while(|w| w.first() != Some(&at)) {
        if let &[to, from] = pair {
            let next = *main.dna::<Attribute>(from)?;
            *main.dna_mut::<Attribute>(to)? = next;
        }
    }
    main.dna_mut::<AttributeStorage>(storage)?.dna_attributes_num -= 1;
    Ok(())
}

/// The number `active_attribute_index` of the data (`BKE_attributes_active_index_p`).
fn active_index(r: &Rna, p: &PointerRna) -> Res<i32> {
    let (owner, at) = storage(r, p)?;
    let main = r.main()?;
    let id = p.owner_id.ok_or(RnaError::NoData)?;
    Ok(match owner {
        Owner::Mesh => main.dna::<Mesh>(id)?.attributes_active_index,
        Owner::PointCloud => main.dna::<PointCloud>(id)?.attributes_active_index,
        Owner::Curves => main.dna::<Curves>(id)?.geometry.attributes_active_index,
        Owner::GreasePencil => main.dna::<GreasePencil>(id)?.attributes_active_index,
        Owner::Drawing => {
            main.dna::<dna::CurvesGeometry>(
                at.offset(0usize.wrapping_sub(offset_of!(dna::CurvesGeometry, attribute_storage))),
            )?
            .attributes_active_index
        }
    })
}

/// The bytes of a value of an attribute's type.
fn size_of_type(type_: i32) -> usize {
    match type_ {
        CD_PROP_BOOL | CD_PROP_INT8 => 1,
        CD_PROP_INT16_2D | CD_PROP_FLOAT | CD_PROP_INT32 | CD_PROP_BYTE_COLOR => 4,
        CD_PROP_FLOAT2 | CD_PROP_INT32_2D => 8,
        CD_PROP_FLOAT3 => 12,
        CD_PROP_FLOAT4 | CD_PROP_COLOR | CD_PROP_QUATERNION => 16,
        CD_PROP_FLOAT4X4 => 64,
        // `MStringProperty`.
        _ => 256,
    }
}

/// The values of an attribute: where they are, how many, and whether one stands for all.
pub(super) fn values(r: &Rna, attribute: DataPtr) -> Res<Option<(DataPtr, usize, bool)>> {
    let main = r.main()?;
    let a: &Attribute = main.dna(attribute)?;
    let Some(data) = main.follow(attribute.offset(offset_of!(Attribute, data)))? else { return Ok(None) };
    if i32::from(a.storage_type) == consts::bke::AttrStorageType::Single {
        let at = main.follow(data.offset(offset_of!(AttributeSingle, data)))?;
        return Ok(at.map(|at| (at, 1, true)));
    }
    let array: &AttributeArray = main.dna(data)?;
    let at = main.follow(data.offset(offset_of!(AttributeArray, data)))?;
    Ok(at.map(|at| (at, array.size.max(0) as usize, array.is_single != 0)))
}

/// One value of an attribute found by name, as the bytes of `T`; `None` without the attribute. The
/// original converts one of another type or domain (`lookup_or_default`), which waits for the
/// attributes' accessor.
pub(super) fn value_of<T: bytemuck::AnyBitPattern>(
    r: &Rna,
    storage: DataPtr,
    name: &[u8],
    domain: i32,
    type_: i32,
    index: usize,
) -> Res<Option<T>> {
    let Some(a) = lookup(r, storage, name)? else { return Ok(None) };
    let found: &Attribute = r.main()?.dna(a)?;
    if i32::from(found.domain) != domain || custom_data_type(found.data_type)? != type_ {
        return Err(RnaError::NotPorted("AttributeAccessor::lookup of another type or domain".into()));
    }
    match values(r, a)? {
        Some((at, n, single)) if single || index < n => {
            let i = if single { 0 } else { index };
            r.main()?.read(at.offset(i * size_of::<T>())).map(Some)
        }
        _ => Ok(None),
    }
}

/// `rna_Attribute_data_begin`: the values. One kept for all elements is gone through as often as
/// there are elements (the original makes an array of it first).
fn data_begin(r: &Rna, iter: &mut CollectionPropertyIterator, p: &PointerRna) -> Res<()> {
    let at = p.dna()?;
    let type_ = custom_data_type(r.main()?.dna::<Attribute>(at)?.data_type)?;
    match values(r, at)? {
        Some((data, n, false)) => r.iterator_array_begin(iter, Some(data), n as i32, size_of_type(type_) as u32, None),
        Some((data, _, true)) => r.iterator_array_begin(iter, Some(data), data_length(r, p)?, 0, None),
        None => r.iterator_array_begin(iter, None, 0, 0, None),
    }
}

/// `rna_Attribute_data_lookup_int`.
fn data_at(r: &Rna, p: &PointerRna, index: i32) -> Res<Option<PointerRna>> {
    let at = p.dna()?;
    let type_ = custom_data_type(r.main()?.dna::<Attribute>(at)?.data_type)?;
    let Some((data, n, single)) = values(r, at)? else { return Ok(None) };
    let length = if single { data_length(r, p)? } else { n as i32 };
    let Some(i) = usize::try_from(index).ok().filter(|_| index < length) else { return Ok(None) };
    // `srna_value_by_custom_data_layer_type`.
    let value = format!("{}Value", r.brna.srna(struct_of_type(r, type_)?).identifier);
    let data = data.offset(if single { 0 } else { i * size_of_type(type_) });
    r.pointer_create_with_parent(p, of_name(r, &value)?, Data::Dna(data)).map(Some)
}

fn data_length(r: &Rna, p: &PointerRna) -> Res<i32> {
    domain_size(r, p, i32::from(r.dna::<Attribute>(p)?.domain))
}

/// `domain_size` of the data's accessor.
fn domain_size(r: &Rna, p: &PointerRna, domain: i32) -> Res<i32> {
    let (owner, at) = storage(r, p)?;
    let main = r.main()?;
    let id = p.owner_id.ok_or(RnaError::NoData)?;
    let geometry = |at: DataPtr| -> Res<(i32, i32)> {
        let g: &dna::CurvesGeometry =
            main.dna(at.offset(0usize.wrapping_sub(offset_of!(dna::CurvesGeometry, attribute_storage))))?;
        Ok((g.point_num, g.curve_num))
    };
    Ok(match (owner, domain) {
        (Owner::Mesh, AttrDomain::Point) => main.dna::<Mesh>(id)?.verts_num,
        (Owner::Mesh, AttrDomain::Edge) => main.dna::<Mesh>(id)?.edges_num,
        (Owner::Mesh, AttrDomain::Face) => main.dna::<Mesh>(id)?.faces_num,
        (Owner::Mesh, AttrDomain::Corner) => main.dna::<Mesh>(id)?.corners_num,
        (Owner::PointCloud, AttrDomain::Point) => main.dna::<PointCloud>(id)?.totpoint,
        (Owner::Curves | Owner::Drawing, AttrDomain::Point) => geometry(at)?.0,
        (Owner::Curves | Owner::Drawing, AttrDomain::Curve) => geometry(at)?.1,
        (Owner::GreasePencil, AttrDomain::Layer) => super::rna_grease_pencil::layers(r, id)?.len() as i32,
        _ => 0,
    })
}

/// `BKE_attribute_required`.
fn is_required(owner: Owner, name: &[u8]) -> bool {
    match owner {
        Owner::Mesh => matches!(name, b"position" | b".corner_vert" | b".corner_edge" | b".edge_verts"),
        Owner::PointCloud | Owner::Curves | Owner::Drawing => name == b"position",
        Owner::GreasePencil => false,
    }
}

/// `rna_enum_attribute_domain_itemf`.
fn domain_items(r: &Rna, p: &PointerRna, _: PropId) -> Res<Cow<'static, [EnumPropertyItem]>> {
    static VERTEX: EnumPropertyItem =
        item(AttrDomain::Point, "POINT", ICON_VERTEXSEL, "Vertex", "Attribute per point/vertex");
    use AttrDomain as D;
    let owner = storage(r, p)?.0;
    let has: &[i32] = match owner {
        Owner::PointCloud => &[D::Point],
        Owner::Curves => &[D::Point, D::Curve],
        Owner::Mesh => &[D::Point, D::Edge, D::Face, D::Corner],
        Owner::GreasePencil => &[D::Layer],
        Owner::Drawing => &[],
    };
    let items = crate::define::rna_attribute::rna_enum_attribute_domain_items.iter();
    let items = items.filter(|i| has.is_empty() || has.contains(&i.value));
    let own =
        |i: &EnumPropertyItem| if owner == Owner::Mesh && i.value == D::Point { VERTEX.clone() } else { i.clone() };
    Ok(Cow::Owned(items.map(own).collect()))
}

macro_rules! range_to {
    ($max:expr, $min:expr) => {
        Func::IntRange(|r, p, v| {
            let max: fn(&Rna, &PointerRna) -> Res<i32> = $max;
            (v.min, v.max) = ($min, max(r, p)?);
            (v.softmin, v.softmax) = (v.min, v.max);
            Ok(())
        })
    };
}

/// `find_attr_from_data_ptr`: the attribute one of whose values is at `at`, and which.
fn of_value(r: &Rna, id: DataPtr, which: Shown, at: DataPtr) -> Res<Option<(DataPtr, usize)>> {
    let which = Shown { anonymous: true, ..which };
    for a in shown(r, of_id(r, id)?.1, which)? {
        let size = size_of_type(custom_data_type(r.main()?.dna::<Attribute>(a)?.data_type)?);
        if let Some((first, n, _)) = values(r, a)?
            && first.block == at.block
            && let Some(bytes) = at.addr.0.checked_sub(first.addr.0)
            && (bytes as usize) < n * size
        {
            return Ok(Some((a, bytes as usize / size)));
        }
    }
    Ok(None)
}

/// `rna_LoopCustomData_data_path`.
fn value_path(r: &Rna, p: &PointerRna, which: Shown, list: &str) -> Res<Option<String>> {
    let Some((a, index)) = of_value(r, p.owner_id.ok_or(RnaError::NoData)?, which, p.dna()?)? else { return Ok(None) };
    let name = String::from_utf8_lossy(&name_at(r, a)?).into_owned();
    Ok(Some(format!("{list}[\"{}\"].data[{index}]", rna::str_escape(&name))))
}

const BYTE_COLORS: Shown = Shown { domains: &[AttrDomain::Corner], types: &[CD_PROP_BYTE_COLOR], anonymous: false };

static FUNCS: &[(&str, Func)] = &[
    (
        "rna_Attribute_refine",
        Func::StructRefine(|r, p| struct_of_type(r, custom_data_type(r.dna::<Attribute>(p)?.data_type)?)),
    ),
    ("rna_MeshUVLoop_path", Func::StructPath(|r, p| value_path(r, p, UV_MAPS, "uv_layers"))),
    (
        "rna_MeshUVLoop_uv_get",
        Func::FloatArrayGet(|r, p, v| {
            let uv: [f32; 2] = r.main()?.read(p.dna()?)?;
            v.iter_mut().zip(uv).for_each(|(to, from)| *to = from);
            Ok(())
        }),
    ),
    (
        // `ED_mesh_uv_map_pin_layer_get`: pins are an attribute named after the map.
        "rna_MeshUVLoop_pin_uv_get",
        Func::BoolGet(|r, p| {
            let id = p.owner_id.ok_or(RnaError::NoData)?;
            let Some((a, index)) = of_value(r, id, UV_MAPS, p.dna()?)? else { return Ok(false) };
            let name = [b".pn.", name_at(r, a)?.as_slice()].concat();
            let at = of_id(r, id)?.1;
            Ok(value_of::<u8>(r, at, &name, AttrDomain::Corner, CD_PROP_BOOL, index)?.is_some_and(|v| v != 0))
        }),
    ),
    (
        "rna_MeshUVLoopLayer_pin_begin",
        Func::CollectionBegin(|r, iter, p| {
            let id = p.owner_id.ok_or(RnaError::NoData)?;
            let name = [b".pn.", name_at(r, p.dna()?)?.as_slice()].concat();
            let pins = Shown { domains: &[AttrDomain::Corner], types: &[CD_PROP_BOOL], anonymous: true };
            let found = by_name(r, &r.id_pointer_create(id)?, &name, pins, None)?;
            if found.is_null() { r.iterator_array_begin(iter, None, 0, 0, None) } else { data_begin(r, iter, &found) }
        }),
    ),
    ("rna_Mesh_vertex_colors_length", Func::CollectionLength(|r, p| length(r, p, BYTE_COLORS))),
    (
        "rna_Mesh_vertex_colors_begin",
        Func::CollectionBegin(|r, i, p| begin(r, i, p, BYTE_COLORS, Some("MeshLoopColorLayer"))),
    ),
    ("rna_Mesh_vertex_colors_iterator_get", Func::CollectionGet(super::items_get)),
    (
        "rna_Mesh_vertex_color_active_get",
        Func::PointerGet(|r, p| {
            let name = mesh_name(r, p, offset_of!(Mesh, active_color_attribute))?;
            by_name(r, p, &name, BYTE_COLORS, Some("MeshLoopColorLayer"))
        }),
    ),
    (
        "rna_Mesh_vertex_color_active_index_get",
        Func::IntGet(|r, p| index_of(r, p, &mesh_name(r, p, offset_of!(Mesh, active_color_attribute))?, BYTE_COLORS)),
    ),
    (
        "rna_Mesh_vertex_color_index_range",
        Func::IntRange(|r, p, v| {
            (v.min, v.max) = (0, (length(r, p, BYTE_COLORS)? - 1).max(0));
            Ok(())
        }),
    ),
    (
        "rna_MeshLoopColorLayer_path",
        Func::StructPath(|r, p| {
            let name = String::from_utf8_lossy(&name_at(r, p.dna()?)?).into_owned();
            Ok(Some(format!("vertex_colors[\"{}\"]", rna::str_escape(&name))))
        }),
    ),
    ("rna_MeshColor_path", Func::StructPath(|r, p| value_path(r, p, BYTE_COLORS, "vertex_colors"))),
    (
        "rna_MeshLoopColor_color_get",
        Func::FloatArrayGet(|r, p, v| {
            let color: [u8; 4] = r.main()?.read(p.dna()?)?;
            v.iter_mut().zip(color).for_each(|(to, from)| *to = f32::from(from) / 255.0);
            Ok(())
        }),
    ),
    (
        "rna_Attribute_path",
        Func::StructPath(|r, p| {
            let name = String::from_utf8_lossy(&name_at(r, p.dna()?)?).into_owned();
            Ok(Some(format!("attributes[\"{}\"]", rna::str_escape(&name))))
        }),
    ),
    ("rna_AttributeGroup_length", Func::CollectionLength(|r, p| length(r, p, EVERY))),
    ("rna_AttributeGroup_iterator_begin", Func::CollectionBegin(|r, i, p| begin(r, i, p, EVERY, None))),
    ("rna_AttributeGroup_color_length", Func::CollectionLength(|r, p| length(r, p, COLORS))),
    ("rna_AttributeGroup_color_iterator_begin", Func::CollectionBegin(|r, i, p| begin(r, i, p, COLORS, None))),
    ("rna_AttributeGroup_iterator_next", Func::CollectionNext(super::items_next)),
    ("rna_AttributeGroup_iterator_get", Func::CollectionGet(super::items_get)),
    ("rna_Attribute_name_get", Func::StringGet(|r, p| name_at(r, p.dna()?))),
    ("rna_Attribute_domain_get", Func::EnumGet(|r, p| Ok(i32::from(r.dna::<Attribute>(p)?.domain)))),
    ("rna_Attribute_type_get", Func::EnumGet(|r, p| custom_data_type(r.dna::<Attribute>(p)?.data_type))),
    ("rna_Attribute_storage_type_get", Func::EnumGet(|r, p| Ok(i32::from(r.dna::<Attribute>(p)?.storage_type)))),
    ("rna_Attribute_domain_itemf", Func::EnumItems(domain_items)),
    (
        // `allow_procedural_attribute_access`.
        "rna_Attribute_is_internal_get",
        Func::BoolGet(|r, p| {
            let name = name_at(r, p.dna()?)?;
            let kinds: [&[u8]; 7] = [b".corner", b".edge", b".select", b".sculpt", b".hide", b".uv", b".pn."];
            Ok(kinds.iter().any(|k| name.starts_with(k)) || name == b".reference_index")
        }),
    ),
    ("rna_Attribute_is_required_get", Func::BoolGet(|r, p| Ok(is_required(storage(r, p)?.0, &name_at(r, p.dna()?)?)))),
    (
        "rna_Attribute_name_editable",
        Func::Editable(|r, p| {
            let required = is_required(storage(r, p)?.0, &name_at(r, p.dna()?)?);
            Ok(if required {
                (0, Some("Cannot modify name of required geometry attribute"))
            } else {
                (PROP_EDITABLE, None)
            })
        }),
    ),
    ("rna_Attribute_data_begin", Func::CollectionBegin(data_begin)),
    ("rna_Attribute_data_lookup_int", Func::CollectionLookupInt(data_at)),
    ("rna_Attribute_data_length", Func::CollectionLength(data_length)),
    ("rna_AttributeGroupID_active_index_get", Func::IntGet(active_index)),
    ("rna_AttributeGroupID_active_index_set", Func::IntSet(active_index_set)),
    ("rna_AttributeGroupGreasePencilDrawing_active_index_set", Func::IntSet(active_index_set)),
    (
        "rna_AttributeGroupID_active_set",
        Func::PointerSet(|r, p, v| {
            let name = pointer_name(r, v)?;
            let all = all(r, storage(r, p)?.1)?;
            let mut index = -1;
            for (i, a) in (0..).zip(all) {
                if !v.is_null() && name_at(r, a)? == name {
                    index = i;
                    break;
                }
            }
            active_index_set(r, p, index)
        }),
    ),
    (
        "rna_Attribute_name_set",
        Func::StringSet(|r, p, v| {
            let old = name_at(r, p.dna()?)?;
            rename(r, p, &old, v)
        }),
    ),
    (
        "rna_AttributeGroupMesh_active_color_set",
        Func::PointerSet(|r, p, v| {
            let name = pointer_name(r, v)?;
            mesh_name_set(r, p, offset_of!(Mesh, active_color_attribute), &name)
        }),
    ),
    (
        "rna_AttributeGroupMesh_active_color_index_set",
        Func::IntSet(|r, p, v| mesh_index_set(r, p, v, COLORS, offset_of!(Mesh, active_color_attribute))),
    ),
    (
        "rna_AttributeGroupMesh_render_color_index_set",
        Func::IntSet(|r, p, v| mesh_index_set(r, p, v, COLORS, offset_of!(Mesh, default_color_attribute))),
    ),
    (
        "rna_mesh_color_active_get",
        Func::BoolGet(|r, p| Ok(name_at(r, p.dna()?)? == mesh_name(r, p, offset_of!(Mesh, active_color_attribute))?)),
    ),
    (
        "rna_mesh_color_active_render_get",
        Func::BoolGet(|r, p| Ok(name_at(r, p.dna()?)? == mesh_name(r, p, offset_of!(Mesh, default_color_attribute))?)),
    ),
    (
        "rna_mesh_color_active_set",
        Func::BoolSet(|r, p, v| {
            let name = name_at(r, p.dna()?)?;
            if v { mesh_name_set(r, p, offset_of!(Mesh, active_color_attribute), &name) } else { Ok(()) }
        }),
    ),
    (
        "rna_mesh_color_active_render_set",
        Func::BoolSet(|r, p, v| {
            let name = name_at(r, p.dna()?)?;
            if v { mesh_name_set(r, p, offset_of!(Mesh, default_color_attribute), &name) } else { Ok(()) }
        }),
    ),
    (
        "rna_AttributeGroupMesh_active_color_name_set",
        Func::StringSet(|r, p, v| mesh_name_set(r, p, offset_of!(Mesh, active_color_attribute), v)),
    ),
    (
        "rna_AttributeGroupMesh_default_color_name_set",
        Func::StringSet(|r, p, v| mesh_name_set(r, p, offset_of!(Mesh, default_color_attribute), v)),
    ),
    (
        "rna_Mesh_vertex_color_active_index_set",
        Func::IntSet(|r, p, v| mesh_index_set(r, p, v, BYTE_COLORS, offset_of!(Mesh, active_color_attribute))),
    ),
    (
        "rna_Mesh_uv_layer_active_index_set",
        Func::IntSet(|r, p, v| mesh_index_set(r, p, v, UV_MAPS, offset_of!(Mesh, active_uv_map_attribute))),
    ),
    (
        "rna_Mesh_uv_layer_default_index_set",
        Func::IntSet(|r, p, v| mesh_index_set(r, p, v, UV_MAPS, offset_of!(Mesh, default_uv_map_attribute))),
    ),
    (
        "rna_Mesh_uv_layer_clone_index_set",
        Func::IntSet(|r, p, v| {
            let name = name_from_index(r, p, v, ALL_UV_MAPS)?.unwrap_or_default();
            mesh_name_set(r, p, offset_of!(Mesh, clone_uv_map_attribute), &name)
        }),
    ),
    (
        "rna_Mesh_uv_layer_stencil_index_set",
        Func::IntSet(|r, p, v| {
            let name = name_from_index(r, p, v, ALL_UV_MAPS)?.unwrap_or_default();
            mesh_name_set(r, p, offset_of!(Mesh, stencil_uv_map_attribute), &name)
        }),
    ),
    (
        "rna_Mesh_uv_layer_active_set",
        Func::PointerSet(|r, p, v| {
            let name = pointer_name(r, v)?;
            mesh_name_set(r, p, offset_of!(Mesh, active_uv_map_attribute), &name)
        }),
    ),
    (
        "rna_Mesh_uv_layer_clone_set",
        Func::PointerSet(|r, p, v| {
            let name = pointer_name(r, v)?;
            mesh_name_set(r, p, offset_of!(Mesh, clone_uv_map_attribute), &name)
        }),
    ),
    (
        "rna_Mesh_uv_layer_stencil_set",
        Func::PointerSet(|r, p, v| {
            let name = pointer_name(r, v)?;
            mesh_name_set(r, p, offset_of!(Mesh, stencil_uv_map_attribute), &name)
        }),
    ),
    (
        "rna_MeshUVLoopLayer_active_set",
        Func::BoolSet(|r, p, v| {
            let name = name_at(r, p.dna()?)?;
            if v { mesh_name_set(r, p, offset_of!(Mesh, active_uv_map_attribute), &name) } else { Ok(()) }
        }),
    ),
    (
        "rna_MeshUVLoopLayer_active_render_set",
        Func::BoolSet(|r, p, v| {
            let name = name_at(r, p.dna()?)?;
            if v { mesh_name_set(r, p, offset_of!(Mesh, default_uv_map_attribute), &name) } else { Ok(()) }
        }),
    ),
    (
        "rna_MeshUVLoopLayer_clone_set",
        Func::BoolSet(|r, p, v| {
            let name = name_at(r, p.dna()?)?;
            if v { mesh_name_set(r, p, offset_of!(Mesh, clone_uv_map_attribute), &name) } else { Ok(()) }
        }),
    ),
    ("rna_AttributeGroupGreasePencilDrawing_active_index_get", Func::IntGet(active_index)),
    (
        "rna_AttributeGroupID_active_get",
        Func::PointerGet(|r, p| {
            let (_, at) = storage(r, p)?;
            let index = usize::try_from(active_index(r, p)?).ok();
            let active = index.and_then(|i| all(r, at).ok()?.get(i).copied());
            let Some(active) = active else { return Ok(PointerRna::default()) };
            let type_ = struct_of_type(r, custom_data_type(r.main()?.dna::<Attribute>(active)?.data_type)?)?;
            r.pointer_create_with_parent(p, type_, Data::Dna(active))
        }),
    ),
    ("rna_AttributeGroupID_active_index_range", range_to!(|r, p| length(r, p, EVERY), -1)),
    ("rna_AttributeGroupGreasePencilDrawing_active_index_range", range_to!(|r, p| length(r, p, EVERY), -1)),
    ("rna_AttributeGroupMesh_active_color_index_range", range_to!(|r, p| length(r, p, COLORS), 0)),
    ("rna_AttributeGroupMesh_render_color_index_range", range_to!(|r, p| length(r, p, COLORS), 0)),
    (
        "rna_AttributeGroupMesh_active_color_get",
        Func::PointerGet(|r, p| {
            by_name(r, p, &mesh_name(r, p, offset_of!(Mesh, active_color_attribute))?, COLORS, None)
        }),
    ),
    (
        "rna_AttributeGroupMesh_active_color_index_get",
        Func::IntGet(|r, p| index_of(r, p, &mesh_name(r, p, offset_of!(Mesh, active_color_attribute))?, COLORS)),
    ),
    (
        "rna_AttributeGroupMesh_render_color_index_get",
        Func::IntGet(|r, p| index_of(r, p, &mesh_name(r, p, offset_of!(Mesh, default_color_attribute))?, COLORS)),
    ),
    (
        "rna_AttributeGroupMesh_active_color_name_get",
        Func::StringGet(|r, p| mesh_name(r, p, offset_of!(Mesh, active_color_attribute))),
    ),
    (
        "rna_AttributeGroupMesh_default_color_name_get",
        Func::StringGet(|r, p| mesh_name(r, p, offset_of!(Mesh, default_color_attribute))),
    ),
    ("rna_Mesh_uv_layers_length", Func::CollectionLength(|r, p| length(r, p, UV_MAPS))),
    ("rna_Mesh_uv_layers_begin", Func::CollectionBegin(|r, i, p| begin(r, i, p, UV_MAPS, Some("MeshUVLoopLayer")))),
    ("rna_Mesh_uv_layers_iterator_get", Func::CollectionGet(super::items_get)),
    (
        "rna_Mesh_uv_layer_index_range",
        Func::IntRange(|r, p, v| {
            (v.min, v.max) = (0, (length(r, p, UV_MAPS)? - 1).max(0));
            Ok(())
        }),
    ),
    (
        "rna_Mesh_uv_layer_active_index_get",
        Func::IntGet(|r, p| index_of(r, p, &mesh_name(r, p, offset_of!(Mesh, active_uv_map_attribute))?, UV_MAPS)),
    ),
    (
        "rna_Mesh_uv_layer_active_get",
        Func::PointerGet(|r, p| {
            let name = mesh_name(r, p, offset_of!(Mesh, active_uv_map_attribute))?;
            by_name(r, p, &name, UV_MAPS, Some("MeshUVLoopLayer"))
        }),
    ),
    (
        "rna_Mesh_uv_layer_stencil_get",
        Func::PointerGet(|r, p| {
            let name = mesh_name(r, p, offset_of!(Mesh, stencil_uv_map_attribute))?;
            by_name(r, p, &name, UV_MAPS, Some("MeshUVLoopLayer"))
        }),
    ),
    (
        "rna_Mesh_uv_layer_clone_get",
        Func::PointerGet(|r, p| {
            let name = mesh_name(r, p, offset_of!(Mesh, clone_uv_map_attribute))?;
            by_name(r, p, &name, UV_MAPS, Some("MeshUVLoopLayer"))
        }),
    ),
    (
        "rna_Mesh_uv_layer_stencil_index_get",
        Func::IntGet(|r, p| {
            Ok(index_of(r, p, &mesh_name(r, p, offset_of!(Mesh, stencil_uv_map_attribute))?, ALL_UV_MAPS)?.max(0))
        }),
    ),
    (
        "rna_Mesh_uv_layer_clone_index_get",
        Func::IntGet(|r, p| {
            Ok(index_of(r, p, &mesh_name(r, p, offset_of!(Mesh, clone_uv_map_attribute))?, ALL_UV_MAPS)?.max(0))
        }),
    ),
    (
        "rna_MeshUVLoopLayer_active_get",
        Func::BoolGet(|r, p| Ok(name_at(r, p.dna()?)? == mesh_name(r, p, offset_of!(Mesh, active_uv_map_attribute))?)),
    ),
    (
        "rna_MeshUVLoopLayer_active_render_get",
        Func::BoolGet(|r, p| Ok(name_at(r, p.dna()?)? == mesh_name(r, p, offset_of!(Mesh, default_uv_map_attribute))?)),
    ),
    (
        "rna_MeshUVLoopLayer_clone_get",
        Func::BoolGet(|r, p| {
            let name = mesh_name(r, p, offset_of!(Mesh, clone_uv_map_attribute))?;
            Ok(name_at(r, p.dna()?)? == name)
        }),
    ),
    (
        "rna_MeshUVLoopLayer_path",
        Func::StructPath(|r, p| {
            let name = String::from_utf8_lossy(&name_at(r, p.dna()?)?).into_owned();
            Ok(Some(format!("uv_layers[\"{}\"]", rna::str_escape(&name))))
        }),
    ),
    (
        "rna_Mesh_has_custom_normals_get",
        Func::BoolGet(|r, p| Ok(lookup(r, storage(r, p)?.1, b"custom_normal")?.is_some())),
    ),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
