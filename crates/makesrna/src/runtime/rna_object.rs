// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_object.cc (v5.3.1), the RNA_RUNTIME half: what
// of an object is in its DNA. Matrices and dimensions wait for blenkernel's evaluated objects.

//! Objects.

use crate::consts::{
    ME_EDIT_MIRROR_VERTEX_GROUPS, ME_SYMMETRY_X, ME_SYMMETRY_Y, ME_SYMMETRY_Z, OB_ARMATURE, OB_CAMERA, OB_CURVES,
    OB_CURVES_LEGACY, OB_DUPLICOLLECTION, OB_DUPLIVERTS, OB_EMPTY, OB_FONT, OB_GPENCIL_LEGACY, OB_GREASE_PENCIL,
    OB_LAMP, OB_LATTICE, OB_LIGHTPROBE, OB_MBALL, OB_MESH, OB_MODE_WEIGHT_PAINT, OB_POINTCLOUD, OB_SPEAKER, OB_SURF,
    OB_VOLUME, PARBONE, PAROBJECT, PARVERT1, PARVERT3, ROT_MODE_AXISANGLE,
};
use blenlib::math_rotation::{axis_angle_to_mat3, eulo_to_mat3, normalize_qt, quat_to_mat3};
use blenlib::{Float3x3, add_v3, mul_v3_v3};
use dna::{Mesh, Object};
use rna::{
    CollectionPropertyIterator, Data, DataPtr, EnumPropertyItem, Func, PROP_EDITABLE, PointerRna, PropId, Registry,
    Res, Rna, RnaError, item,
};
use std::borrow::Cow;
use std::mem::offset_of;

/// The object itself seen as one of its groups of properties.
fn same_data(r: &Rna, p: &PointerRna, type_name: &str) -> Res<PointerRna> {
    r.pointer_create_with_parent(p, super::of_name(r, type_name)?, p.data.clone())
}

/// What a pointer member of the object points at.
fn pointed(r: &Rna, p: &PointerRna, offset: usize, type_name: &str) -> Res<PointerRna> {
    super::pointed(r, p, p.owner_id.ok_or(RnaError::NoData)?.offset(offset), type_name)
}

fn data_get(r: &Rna, p: &PointerRna) -> Res<PointerRna> {
    match r.main()?.follow(p.dna()?.offset(offset_of!(Object, data)))? {
        Some(id) => r.id_pointer_create(id),
        None => Ok(PointerRna::default()),
    }
}

fn is_mesh(r: &Rna, p: &PointerRna) -> Res<bool> {
    Ok(i32::from(r.id::<Object>(p)?.r#type) == OB_MESH)
}

/// `mesh_symmetry_get_common`.
fn mesh_symmetry(r: &Rna, p: &PointerRna, flag: i32) -> Res<bool> {
    let data = r.main()?.follow(p.dna()?.offset(offset_of!(Object, data)))?;
    match data {
        Some(m) if is_mesh(r, p)? => Ok(i32::from(r.main()?.dna::<Mesh>(m)?.symmetry) & flag != 0),
        _ => Ok(false),
    }
}

/// Where the materials of an object's data are: the array's pointer and how many it has
/// (`BKE_id_material_array_p`, `BKE_id_material_len_p`).
fn data_materials(r: &Rna, data: DataPtr) -> Res<Option<(DataPtr, i32)>> {
    let main = r.main()?;
    macro_rules! array {
        ($ty:ident, $mat:ident, $len:ident) => {
            Some((data.offset(offset_of!(dna::$ty, $mat)), i32::from(main.dna::<dna::$ty>(data)?.$len)))
        };
    }
    let name = main.dna::<dna::ID>(data)?.name;
    Ok(match name.get(..2).unwrap_or(&[]) {
        b"ME" => array!(Mesh, mat, totcol),
        b"CU" => array!(Curve, mat, totcol),
        b"MB" => array!(MetaBall, mat, totcol),
        b"GD" => array!(bGPdata, mat, totcol),
        b"CV" => array!(Curves, mat, totcol),
        b"PT" => array!(PointCloud, mat, totcol),
        b"VO" => array!(Volume, mat, totcol),
        b"GP" => array!(GreasePencil, material_array, material_array_num),
        _ => None,
    })
}

/// Whether a slot's material is the object's own and not its data's.
fn is_slot_on_object(r: &Rna, ob: DataPtr, index: usize) -> Res<bool> {
    let main = r.main()?;
    match main.follow(ob.offset(offset_of!(Object, matbits)))? {
        Some(bits) => Ok(main.slice(bits, index + 1)?.last().is_some_and(|&b| b != 0)),
        None => Ok(false),
    }
}

/// A material slot is told by the address of its object plus its number.
fn slot_index(p: &PointerRna) -> Res<(DataPtr, usize)> {
    let (ob, at) = (p.owner_id.ok_or(RnaError::NoData)?, p.dna()?);
    Ok((ob, at.addr.0.wrapping_sub(ob.addr.0) as usize))
}

/// `BKE_object_material_get`, by a number from 0.
pub(super) fn object_material(r: &Rna, ob: DataPtr, index: usize) -> Res<Option<DataPtr>> {
    let main = r.main()?;
    let object: &Object = main.dna(ob)?;
    let Some(data) = main.follow(ob.offset(offset_of!(Object, data)))? else { return Ok(None) };
    let Some((array, len)) = data_materials(r, data)?.filter(|a| a.1 > 0) else { return Ok(None) };
    let index = index.min(len as usize - 1);
    let own = (index as i32) < object.totcol.min(len) && is_slot_on_object(r, ob, index)?;
    let array = if own { ob.offset(offset_of!(Object, mat)) } else { array };
    let Some(array) = main.follow(array)? else { return Ok(None) };
    let material = main.follow(array.offset(index * size_of::<u64>()))?;
    // Grease pencil needs the settings for it.
    let needs_gp = i32::from(object.r#type) == OB_GREASE_PENCIL;
    Ok(match material {
        Some(m) if needs_gp && main.dna::<dna::Material>(m)?.gp_style.is_null() => None,
        m => m,
    })
}

fn material_slots_begin(r: &Rna, iter: &mut CollectionPropertyIterator, p: &PointerRna) -> Res<()> {
    let ob = p.owner_id.ok_or(RnaError::NoData)?;
    let slot = super::of_name(r, "MaterialSlot")?;
    let n = r.id::<Object>(p)?.totcol.max(0) as usize;
    let items: Res<Vec<_>> = (0..n).map(|i| r.pointer_create_with_parent(p, slot, Data::Dna(ob.offset(i)))).collect();
    super::gathered(iter, items?);
    Ok(())
}

/// Whether the one who has the material of a slot, the object or its data, can be changed.
fn material_editable(r: &Rna, p: &PointerRna, index: i32) -> Res<(u32, Option<&'static str>)> {
    let ob = p.owner_id.ok_or(RnaError::NoData)?;
    let object: &Object = r.id(p)?;
    let on_object = match usize::try_from(index) {
        Ok(i) if !object.matbits.is_null() => is_slot_on_object(r, ob, i)?,
        _ => true,
    };
    let holder = if on_object { Some(ob) } else { r.main()?.follow(ob.offset(offset_of!(Object, data)))? };
    let editable = holder.is_some_and(|id| r.id_is_linked(id) == Ok(false));
    Ok((if editable { PROP_EDITABLE } else { 0 }, None))
}

/// The vertex groups of the object's data and where the number of the active one is, from 1
/// (`object_defgroup_active_index_get_p`).
fn active_group_at(r: &Rna, p: &PointerRna) -> Res<Option<(DataPtr, DataPtr)>> {
    let main = r.main()?;
    let Some(list) = super::vertex_groups::list(r, p)? else { return Ok(None) };
    let data = main.follow(p.owner_id.ok_or(RnaError::NoData)?.offset(offset_of!(Object, data)))?;
    let data = data.ok_or(RnaError::NoData)?;
    let member = match main.dna::<dna::ID>(data)?.name {
        [b'M', b'E', ..] => offset_of!(Mesh, vertex_group_active_index),
        [b'L', b'T', ..] => offset_of!(dna::Lattice, vertex_group_active_index),
        [b'G', b'D', ..] => offset_of!(dna::bGPdata, vertex_group_active_index),
        _ => offset_of!(dna::GreasePencil, vertex_group_active_index),
    };
    Ok(Some((list, data.offset(member))))
}

fn active_group(r: &Rna, p: &PointerRna) -> Res<Option<(DataPtr, i32)>> {
    let Some((list, at)) = active_group_at(r, p)? else { return Ok(None) };
    Ok(Some((list, r.main()?.read::<i32>(at)?)))
}

fn active_vertex_group_index_set(r: &mut Rna, p: &PointerRna, value: i32) -> Res<()> {
    if let Some((_, at)) = active_group_at(r, p)? {
        r.main_mut()?.write(at, value + 1)?;
    }
    Ok(())
}

/// `BKE_object_to_mat4`: location, rotation and scale with their deltas, without a parent.
fn matrix_basis(r: &Rna, p: &PointerRna, v: &mut [f32]) -> Res<()> {
    let ob: &Object = r.id(p)?;
    let mode = i32::from(ob.rotmode);
    let (rotation, delta) = match mode {
        1.. => (eulo_to_mat3(ob.rot, mode), eulo_to_mat3(ob.drot, mode)),
        ROT_MODE_AXISANGLE => {
            (axis_angle_to_mat3(ob.rotAxis, ob.rotAngle), axis_angle_to_mat3(ob.drotAxis, ob.drotAngle))
        }
        _ => (quat_to_mat3(normalize_qt(ob.quat)), quat_to_mat3(normalize_qt(ob.dquat))),
    };
    let scale = Float3x3::from_scale(mul_v3_v3(ob.scale, ob.dscale));
    super::set_matrix(v, delta.mul(&rotation).mul(&scale).to_4x4().0, add_v3(ob.loc, ob.dloc));
    Ok(())
}

/// The items of a list with one of these values, in the order of the values.
fn picked(items: &[EnumPropertyItem], values: &[i32]) -> Cow<'static, [EnumPropertyItem]> {
    Cow::Owned(values.iter().filter_map(|v| items.iter().find(|i| i.value == *v)).cloned().collect())
}

/// What an object of its parent's type can be a child of.
fn parent_type_items_of(r: &Rna, p: &PointerRna, _: PropId) -> Res<Cow<'static, [EnumPropertyItem]>> {
    let items = crate::define::rna_object::parent_type_items;
    let main = r.main()?;
    let Some(parent) = main.follow(p.dna()?.offset(offset_of!(Object, parent)))? else {
        return Ok(picked(items, &[PAROBJECT]));
    };
    let type_ = i32::from(main.dna::<Object>(parent)?.r#type);
    let mut out = picked(items, &[PAROBJECT]).into_owned();
    // "Armature" and "Lattice" have the same value.
    let skeleton = match type_ {
        OB_LATTICE => "LATTICE",
        OB_ARMATURE => "ARMATURE",
        _ => "",
    };
    out.extend(items.iter().filter(|i| i.identifier == skeleton).cloned());
    if type_ == OB_ARMATURE {
        out.extend(picked(items, &[PARBONE]).into_owned());
    }
    if [OB_MESH, OB_SURF, OB_CURVES_LEGACY, OB_LATTICE].contains(&type_) {
        out.extend(picked(items, &[PARVERT1, PARVERT3]).into_owned());
    }
    Ok(Cow::Owned(out))
}

fn instance_type_items(r: &Rna, p: &PointerRna, _: PropId) -> Res<Cow<'static, [EnumPropertyItem]>> {
    static FONT: &[EnumPropertyItem] =
        &[item(0, "NONE", 0, "None", ""), item(OB_DUPLIVERTS, "VERTS", 0, "Vertices", "Use Object Font on characters")];
    let items = crate::define::rna_object::instance_items;
    Ok(match i32::from(r.dna::<Object>(p)?.r#type) {
        OB_EMPTY => picked(items, &[0, OB_DUPLICOLLECTION]),
        OB_FONT => Cow::Borrowed(FONT),
        _ => Cow::Owned(items.iter().filter(|i| i.value != OB_DUPLICOLLECTION).cloned().collect()),
    })
}

/// `BKE_light_linking_collection_get`, with the member of `LightLinking` it is in.
fn linking_collection(r: &Rna, p: &PointerRna, member: usize) -> Res<PointerRna> {
    let at = p.owner_id.ok_or(RnaError::NoData)?.offset(offset_of!(Object, light_linking));
    match r.main()?.follow(at)? {
        Some(linking) => super::pointed_id(r, linking.offset(member)),
        None => Ok(PointerRna::default()),
    }
}

/// `rna_Object_active_shape_key_get`.
fn active_shape_key(r: &Rna, p: &PointerRna) -> Res<PointerRna> {
    let main = r.main()?;
    let owner = p.owner_id.ok_or(RnaError::NoData)?;
    let Some(data) = main.follow(owner.offset(offset_of!(Object, data)))? else { return Ok(PointerRna::default()) };
    // `BKE_key_from_id_p`.
    let key = match main.dna::<dna::ID>(data)?.name {
        [b'M', b'E', ..] => offset_of!(Mesh, key),
        [b'C', b'U', ..] if i32::from(main.dna::<dna::Curve>(data)?.ob_type) != OB_FONT => offset_of!(dna::Curve, key),
        [b'L', b'T', ..] => offset_of!(dna::Lattice, key),
        _ => return Ok(PointerRna::default()),
    };
    let Some(key) = main.follow(data.offset(key))? else { return Ok(PointerRna::default()) };
    let number = usize::try_from(i32::from(r.id::<Object>(p)?.shapenr) - 1).ok();
    let blocks = super::rna_screen::links(r, key.offset(offset_of!(dna::Key, block)))?;
    let block = number.and_then(|i| blocks.get(i)).map_or(Data::Null, |b| Data::Dna(*b));
    r.pointer_create(Some(key), super::of_name(r, "ShapeKey")?, block)
}

/// `rna_Object_active_material_get`.
fn active_material(r: &Rna, p: &PointerRna) -> Res<PointerRna> {
    let ob: &Object = r.id(p)?;
    if ob.totcol == 0 {
        return Ok(PointerRna::default());
    }
    // `BKE_object_material_get`: a number outside the slots is the nearest.
    let index = (ob.actcol.clamp(1, ob.totcol) - 1) as usize;
    let at = p.owner_id.ok_or(RnaError::NoData)?;
    object_material(r, at, index)?.map_or(Ok(PointerRna::default()), |m| r.id_pointer_create(m))
}

/// `rna_Object_hide_update`: all view layers are made again, as hiding changes what is in them.
fn object_hide_update(r: &mut Rna, p: &PointerRna, _: rna::PropRef) -> Res<()> {
    let ob = p.owner_id.ok_or(rna::RnaError::NoData)?;
    r.events.push(rna::UpdateEvent::MainCollectionSync { remap: true });
    r.id_tag_update(ob, crate::consts::ID_RECALC_SYNC_TO_EVAL);
    r.relations_tag_update();
    r.add_notifier(crate::consts::NC_OBJECT | crate::consts::ND_DRAW, Some(ob));
    Ok(())
}

/// `ND_PARENT`.
const ND_PARENT: i32 = 29 << 16;

/// `rna_Object_dependency_update`.
fn object_dependency_update(r: &mut Rna, p: &PointerRna, _: rna::PropRef) -> Res<()> {
    let ob = p.owner_id.ok_or(rna::RnaError::NoData)?;
    r.id_tag_update(ob, crate::consts::ID_RECALC_TRANSFORM);
    r.relations_tag_update();
    r.add_notifier(crate::consts::NC_OBJECT | ND_PARENT, Some(ob));
    collection_object_parented_sort_index_reset(r, ob)
}

/// `BKE_collection_object_parented_sort_index_reset`, in every collection but the scenes' own.
fn collection_object_parented_sort_index_reset(r: &mut Rna, ob: DataPtr) -> Res<()> {
    for collection in r.main()?.ids(*b"GR") {
        for cob in super::rna_screen::links(r, collection.offset(offset_of!(dna::Collection, gobject)))? {
            let main = r.main_mut()?;
            if main.dna::<dna::CollectionObject>(cob)?.ob == ob.addr {
                main.dna_mut::<dna::CollectionObject>(cob)?.parented_sort_index = -1;
            }
        }
    }
    Ok(())
}

/// `BKE_object_empty_draw_type_set`: only an empty that shows an image has an `ImageUser`.
fn empty_display_type_set(r: &mut Rna, p: &PointerRna, value: i32) -> Res<()> {
    const OB_EMPTY: i16 = 0;
    const OB_EMPTY_IMAGE: i32 = 8;
    const IMA_ANIM_ALWAYS: i16 = 1 << 0;
    let at = p.dna()?;
    let ob: &mut dna::Object = r.main_mut()?.dna_mut(at)?;
    ob.empty_drawtype = value as _;
    let shows_image = ob.r#type == OB_EMPTY && value == OB_EMPTY_IMAGE;
    let member = at.offset(offset_of!(dna::Object, iuser));
    let main = r.main_mut()?;
    match main.follow(member)? {
        None if shows_image => {
            let mut iuser: dna::ImageUser = bytemuck::Zeroable::zeroed();
            iuser.flag |= IMA_ANIM_ALWAYS;
            (iuser.frames, iuser.sfra) = (100, 1);
            let new = main.alloc(at, <dna::ImageUser as dna::DnaStruct>::SDNA_INDEX, bytemuck::bytes_of(&iuser));
            main.write(member, new.addr)
        }
        Some(old) if !shows_image => {
            main.free(old);
            main.write(member, dna::Ptr::NULL)
        }
        _ => Ok(()),
    }
}

/// `BKE_object_materials_sync_length`: as many material slots as the data has. **Not ported:** a missing
/// linked object data, which takes the object's number.
fn materials_sync_length(r: &mut Rna, ob: DataPtr, data: DataPtr) -> Res<()> {
    let main = r.main_mut()?;
    let count = match &main.dna::<dna::ID>(data)?.name {
        [b'M', b'E', ..] => main.dna::<Mesh>(data)?.totcol,
        [b'M', b'B', ..] => main.dna::<dna::MetaBall>(data)?.totcol,
        [b'C', b'U', ..] => main.dna::<dna::Curve>(data)?.totcol,
        [b'C', b'V', ..] => main.dna::<dna::Curves>(data)?.totcol,
        [b'P', b'T', ..] => main.dna::<dna::PointCloud>(data)?.totcol,
        [b'V', b'O', ..] => main.dna::<dna::Volume>(data)?.totcol,
        [b'G', b'P', ..] => {
            return Err(RnaError::NotPorted("BKE_object_materials_sync_length of Grease Pencil".into()));
        }
        _ => return Ok(()),
    };
    // `BKE_object_material_resize`.
    let there = main.dna::<Object>(ob)?.totcol;
    let count = i32::from(count);
    if count != there {
        let kept = there.clamp(0, count) as usize;
        for (member, size) in [(offset_of!(Object, mat), size_of::<dna::Ptr>()), (offset_of!(Object, matbits), 1)] {
            let member = ob.offset(member);
            let old = main.follow(member)?;
            if count != 0 && there > count {
                continue;
            }
            let mut new = vec![0u8; count as usize * size];
            if let Some(old) = old {
                let bytes = main.bytes(old).and_then(|b| b.get(..kept * size)).unwrap_or(&[]).to_vec();
                new.iter_mut().zip(bytes).for_each(|(to, from)| *to = from);
                main.free(old);
            }
            let new = if new.is_empty() { dna::Ptr::NULL } else { main.alloc(ob, 0, &new).addr };
            main.write(member, new)?;
        }
        main.dna_mut::<Object>(ob)?.totcol = count;
        r.id_tag_update(ob, crate::consts::ID_RECALC_SYNC_TO_EVAL | crate::consts::ID_RECALC_GEOMETRY);
        r.relations_tag_update();
    }
    // `BKE_object_material_active_index_sanitize`.
    let ob: &mut Object = r.main_mut()?.dna_mut(ob)?;
    ob.actcol = ob.actcol.clamp(ob.totcol.min(1), ob.totcol);
    Ok(())
}

/// `rna_Object_data_set`, with `BKE_mesh_assign_object`.
fn data_set(r: &mut Rna, p: &PointerRna, value: &PointerRna) -> Res<()> {
    const OB_MODE_EDIT: i32 = 1 << 0;
    /// `eModifierType_Multires`.
    const MULTIRES: i32 = 29;
    let at = p.dna()?;
    let id = value.dna().ok();
    let main = r.main()?;
    let ob: &Object = main.dna(at)?;
    let type_ = i32::from(ob.r#type);
    // Only empties can have none.
    if ob.mode & OB_MODE_EDIT != 0 || (id.is_none() && type_ != OB_EMPTY) {
        return Ok(());
    }
    if let Some(id) = id
        && (main.dna::<dna::ID>(id)?.tag ^ ob.id.tag) & crate::consts::ID_TAG_NO_MAIN != 0
    {
        let why = "Can only assign evaluated data to evaluated object, or original data to original object";
        r.report(rna::ReportType::Error, why);
        return Ok(());
    }
    let missing = match type_ {
        OB_ARMATURE => Some("BKE_pose_rebuild"),
        OB_CURVES_LEGACY | OB_SURF | OB_FONT => Some("BKE_curve_type_test"),
        OB_MESH => {
            let mut multires = false;
            for md in super::rna_screen::links(r, at.offset(offset_of!(Object, modifiers)))? {
                multires |= main.dna::<dna::ModifierData>(md)?.r#type == MULTIRES;
            }
            multires.then_some("multiresModifier_set_levels_from_disps")
        }
        _ => None,
    };
    if let Some(name) = missing {
        return Err(RnaError::NotPorted(name.into()));
    }
    let member = at.offset(offset_of!(Object, data));
    if let Some(old) = main.follow(member)? {
        r.id_us_min(old)?;
    }
    let takes = |id: &DataPtr| r.main()?.dna::<dna::ID>(*id).map(|i| type_ != OB_EMPTY || i.name.starts_with(b"IM"));
    let new = match id {
        Some(id) if takes(&id)? => Some(id),
        _ => None,
    };
    r.main_mut()?.write(member, new.map_or(dna::Ptr::NULL, |n| n.addr))?;
    let Some(new) = new else { return Ok(()) };
    r.id_us_plus(new)?;
    if type_ == OB_EMPTY { Ok(()) } else { materials_sync_length(r, at, new) }
}

/// `rna_Object_active_material_index_set`. **Not ported:** the number of a mesh being edited.
fn active_material_index_set(r: &mut Rna, p: &PointerRna, value: i32) -> Res<()> {
    let ob: &mut Object = r.id_mut(p)?;
    ob.actcol = value.min(ob.totcol - 1).max(0) + 1;
    Ok(())
}

/// `BKE_lightgroup_membership_set`.
fn lightgroup_set(r: &mut Rna, p: &PointerRna, value: &[u8]) -> Res<()> {
    let at = p.owner_id.ok_or(RnaError::NoData)?;
    let member = at.offset(offset_of!(Object, lightgroup));
    let main = r.main_mut()?;
    let there = main.follow(member)?;
    if value.is_empty() {
        if let Some(group) = there {
            main.free(group);
            main.write(member, dna::Ptr::NULL)?;
        }
        return Ok(());
    }
    let group = match there {
        Some(group) => group,
        None => {
            let new: dna::LightgroupMembership = bytemuck::Zeroable::zeroed();
            let index = <dna::LightgroupMembership as dna::DnaStruct>::SDNA_INDEX;
            let new = main.alloc(at, index, bytemuck::bytes_of(&new));
            main.write(member, new.addr)?;
            new
        }
    };
    super::strncpy(&mut main.dna_mut::<dna::LightgroupMembership>(group)?.name, value);
    Ok(())
}

/// `mesh_symmetry_set_common`.
fn mesh_symmetry_set(r: &mut Rna, p: &PointerRna, value: bool, symmetry: i32) -> Res<()> {
    let ob = p.owner_id.ok_or(RnaError::NoData)?;
    let main = r.main_mut()?;
    if i32::from(main.dna::<Object>(ob)?.r#type) != OB_MESH {
        return Ok(());
    }
    let mesh = main.follow(ob.offset(offset_of!(Object, data)))?.ok_or(RnaError::NoData)?;
    let mesh: &mut Mesh = main.dna_mut(mesh)?;
    let bit = symmetry as u8;
    mesh.symmetry = if value { mesh.symmetry | bit } else { mesh.symmetry & !bit };
    Ok(())
}

static FUNCS: &[(&str, Func)] = &[
    ("rna_Object_dependency_update", Func::Update(object_dependency_update)),
    ("rna_Object_hide_update", Func::Update(object_hide_update)),
    (
        "rna_LightLinking_receiver_collection_get",
        Func::PointerGet(|r, p| linking_collection(r, p, offset_of!(dna::LightLinking, receiver_collection))),
    ),
    (
        "rna_LightLinking_blocker_collection_get",
        Func::PointerGet(|r, p| linking_collection(r, p, offset_of!(dna::LightLinking, blocker_collection))),
    ),
    (
        // `ID_IS_EDITABLE`: nothing here is linked but what says so.
        "rna_Object_active_material_editable",
        Func::Editable(|r, p| material_editable(r, p, r.id::<Object>(p)?.actcol - 1)),
    ),
    ("rna_MaterialSlot_material_editable", Func::Editable(|r, p| material_editable(r, p, slot_index(p)?.1 as i32))),
    (
        "rna_Object_mesh_symmetry_yz_editable",
        Func::Editable(|r, p| {
            let data = r.main()?.follow(p.owner_id.ok_or(RnaError::NoData)?.offset(offset_of!(Object, data)))?;
            let (true, Some(mesh)) = (is_mesh(r, p)?, data) else { return Ok((0, None)) };
            let mirrors = i32::from(r.main()?.dna::<Mesh>(mesh)?.editflag) & ME_EDIT_MIRROR_VERTEX_GROUPS != 0;
            let locked = r.id::<Object>(p)?.mode == OB_MODE_WEIGHT_PAINT && mirrors;
            Ok((if locked { 0 } else { PROP_EDITABLE }, None))
        }),
    ),
    (
        "rna_Object_data_typef",
        Func::PointerType(|r, p| {
            let name = match i32::from(r.dna::<Object>(p)?.r#type) {
                OB_EMPTY => "Image",
                OB_MESH => "Mesh",
                OB_CURVES_LEGACY | OB_SURF | OB_FONT => "Curve",
                OB_MBALL => "MetaBall",
                OB_LAMP => "Light",
                OB_CAMERA => "Camera",
                OB_LATTICE => "Lattice",
                OB_ARMATURE => "Armature",
                OB_SPEAKER => "Speaker",
                OB_LIGHTPROBE => "LightProbe",
                OB_GPENCIL_LEGACY => "Annotation",
                OB_GREASE_PENCIL => "GreasePencil",
                OB_CURVES => "Curves",
                OB_POINTCLOUD => "PointCloud",
                OB_VOLUME => "Volume",
                _ => "ID",
            };
            super::of_name(r, name).map(Some)
        }),
    ),
    (
        "rna_Object_active_vertex_group_index_get",
        Func::IntGet(|r, p| Ok(active_group(r, p)?.map_or(-1, |(_, index)| index - 1))),
    ),
    (
        "rna_Object_active_vertex_group_get",
        Func::PointerGet(|r, p| match active_group(r, p)? {
            Some((list, index)) => super::nth(r, p, list, index - 1, "VertexGroup"),
            None => Ok(PointerRna::default()),
        }),
    ),
    (
        "rna_Object_active_vertex_group_index_range",
        Func::IntRange(|r, p, v| {
            let n = super::vertex_groups::list(r, p)?.map_or(Ok(0), |l| super::count(r, l))?;
            (v.min, v.max) = (0, (n - 1).max(0));
            Ok(())
        }),
    ),
    (
        "rna_Object_active_shape_key_index_range",
        Func::IntRange(|r, p, v| {
            let data = r.main()?.follow(p.owner_id.ok_or(RnaError::NoData)?.offset(offset_of!(Object, data)))?;
            let key = data.map(|d| super::rna_armature::key_of(r, d)).transpose()?.flatten();
            let n = key.map_or(Ok(0), |k| super::count(r, k.offset(offset_of!(dna::Key, block))))?;
            (v.min, v.max) = (0, (n - 1).max(0));
            Ok(())
        }),
    ),
    (
        "rna_Object_active_particle_system_get",
        Func::PointerGet(|r, p| {
            let found = super::rna_particle::active_particles(r, p.owner_id.ok_or(RnaError::NoData)?)?;
            let data = found.map_or(Data::Null, |f| Data::Dna(f.1));
            r.pointer_create_with_parent(p, super::of_name(r, "ParticleSystem")?, data)
        }),
    ),
    (
        "rna_Object_active_particle_system_index_get",
        Func::IntGet(|r, p| {
            let ob = p.owner_id.ok_or(RnaError::NoData)?;
            // `psys_get_current_num` counts to the end when none is the active one.
            Ok(match super::rna_particle::active_particles(r, ob)? {
                Some((i, _)) => i as i32,
                None => super::count(r, ob.offset(offset_of!(Object, particlesystem)))?,
            })
        }),
    ),
    ("rna_Object_active_shape_key_get", Func::PointerGet(active_shape_key)),
    ("rna_Object_matrix_basis_get", Func::FloatArrayGet(matrix_basis)),
    ("rna_Object_parent_type_itemf", Func::EnumItems(parent_type_items_of)),
    ("rna_Object_instance_type_itemf", Func::EnumItems(instance_type_items)),
    ("rna_Object_active_material_get", Func::PointerGet(active_material)),
    ("rna_Object_active_material_index_get", Func::IntGet(|r, p| Ok((r.id::<Object>(p)?.actcol - 1).max(0)))),
    (
        "rna_Object_active_shape_key_index_get",
        Func::IntGet(|r, p| Ok((i32::from(r.id::<Object>(p)?.shapenr) - 1).max(0))),
    ),
    (
        "rna_Object_lightgroup_get",
        Func::StringGet(|r, p| {
            super::rna_scene::lightgroup(r, p.owner_id.ok_or(RnaError::NoData)?.offset(offset_of!(Object, lightgroup)))
        }),
    ),
    (
        "rna_Object_vertex_groups_begin",
        Func::CollectionBegin(|r, iter, p| {
            let list = super::vertex_groups::list(r, p)?;
            r.iterator_listbase_begin(iter, list, None)
        }),
    ),
    (
        // `BKE_object_sculpt_use_dyntopo`: no sculpt session, none is read from a file.
        "rna_Object_use_dynamic_topology_sculpting_get",
        Func::BoolGet(|_, _| Ok(false)),
    ),
    ("rna_Object_data_get", Func::PointerGet(data_get)),
    (
        "rna_Object_rotation_axis_angle_get",
        Func::FloatArrayGet(|r, p, v| {
            let ob: &Object = r.dna(p)?;
            let [x, y, z] = ob.rotAxis;
            for (v, from) in v.iter_mut().zip([ob.rotAngle, x, y, z]) {
                *v = from;
            }
            Ok(())
        }),
    ),
    ("rna_Object_empty_display_type_set", Func::EnumSet(empty_display_type_set)),
    (
        "rna_Object_rotation_axis_angle_set",
        // As in the original, the rotation mode is taken to be axis and angle.
        Func::FloatArraySet(|r, p, v| {
            let &[angle, x, y, z] = v.first_chunk::<4>().ok_or(RnaError::NoData)?;
            let to: &mut Object = r.dna_mut(p)?;
            (to.rotAngle, to.rotAxis) = (angle, [x, y, z]);
            Ok(())
        }),
    ),
    ("rna_Object_material_slots_length", Func::CollectionLength(|r, p| Ok(r.id::<Object>(p)?.totcol))),
    ("rna_Object_material_slots_begin", Func::CollectionBegin(material_slots_begin)),
    ("rna_Object_material_slots_next", Func::CollectionNext(super::items_next)),
    ("rna_Object_material_slots_get", Func::CollectionGet(super::items_get)),
    (
        "rna_MaterialSlot_material_get",
        Func::PointerGet(|r, p| {
            let (ob, index) = slot_index(p)?;
            object_material(r, ob, index)?.map_or(Ok(PointerRna::default()), |m| r.id_pointer_create(m))
        }),
    ),
    (
        "rna_MaterialSlot_name_get",
        Func::StringGet(|r, p| {
            let (ob, index) = slot_index(p)?;
            let Some(m) = object_material(r, ob, index)? else { return Ok(Vec::new()) };
            let name = r.main()?.dna::<dna::ID>(m)?.name;
            Ok(dna::str_of(name.get(2..).unwrap_or(&[])).into_owned().into_bytes())
        }),
    ),
    (
        "rna_MaterialSlot_link_get",
        Func::EnumGet(|r, p| {
            let (ob, index) = slot_index(p)?;
            Ok(i32::from(is_slot_on_object(r, ob, index)?))
        }),
    ),
    ("rna_MaterialSlot_index_get", Func::IntGet(|_, p| Ok(slot_index(p)?.1 as i32))),
    ("rna_Object_active_material_index_set", Func::IntSet(active_material_index_set)),
    ("rna_Object_active_vertex_group_index_set", Func::IntSet(active_vertex_group_index_set)),
    ("rna_Object_data_set", Func::PointerSet(data_set)),
    ("rna_Object_lightgroup_set", Func::StringSet(lightgroup_set)),
    ("rna_Object_mesh_symmetry_x_set", Func::BoolSet(|r, p, v| mesh_symmetry_set(r, p, v, ME_SYMMETRY_X))),
    ("rna_Object_mesh_symmetry_y_set", Func::BoolSet(|r, p, v| mesh_symmetry_set(r, p, v, ME_SYMMETRY_Y))),
    ("rna_Object_mesh_symmetry_z_set", Func::BoolSet(|r, p, v| mesh_symmetry_set(r, p, v, ME_SYMMETRY_Z))),
    ("rna_Object_mesh_symmetry_x_get", Func::BoolGet(|r, p| mesh_symmetry(r, p, ME_SYMMETRY_X))),
    ("rna_Object_mesh_symmetry_y_get", Func::BoolGet(|r, p| mesh_symmetry(r, p, ME_SYMMETRY_Y))),
    ("rna_Object_mesh_symmetry_z_get", Func::BoolGet(|r, p| mesh_symmetry(r, p, ME_SYMMETRY_Z))),
    ("rna_Object_display_get", Func::PointerGet(|r, p| same_data(r, p, "ObjectDisplay"))),
    ("rna_Object_light_linking_get", Func::PointerGet(|r, p| same_data(r, p, "ObjectLightLinking"))),
    ("rna_Object_field_get", Func::PointerGet(|r, p| pointed(r, p, offset_of!(Object, pd), "FieldSettings"))),
    (
        "rna_Object_collision_get",
        Func::PointerGet(|r, p| {
            if is_mesh(r, p)? {
                pointed(r, p, offset_of!(Object, pd), "CollisionSettings")
            } else {
                Ok(PointerRna::default())
            }
        }),
    ),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
