// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_object.cc (rna_object_vgroup_name_*,
// rna_object_uvlayer_name_set), rna_modifier.cc (RNA_MOD_VGROUP_NAME_SET, RNA_MOD_UVLAYER_NAME_SET) and
// source/blender/blenkernel/intern/deform.cc (BKE_id_defgroup_list_get, BKE_object_defgroup_*)
// (v5.3.1).

//! The vertex groups of the owner object's data, which settings name or number from 1.

use super::rna_modifier::set_name;
use super::{chars, rna_attribute::uv_map_names, rna_screen::links, strncpy};
use dna::*;
use rna::{DataPtr, Func, PointerRna, Registry, Res, Rna, RnaError};
use std::mem::offset_of;

/// `BKE_object_defgroup_list` of the owner; `None` when its data has none.
pub fn list(r: &Rna, p: &PointerRna) -> Res<Option<DataPtr>> {
    let main = r.main()?;
    let owner = p.owner_id.ok_or(RnaError::NoData)?;
    let Some(data) = main.follow(owner.offset(offset_of!(Object, data)))? else { return Ok(None) };
    let list = match main.dna::<dna::ID>(data)?.name {
        [b'M', b'E', ..] => offset_of!(Mesh, vertex_group_names),
        [b'L', b'T', ..] => offset_of!(Lattice, vertex_group_names),
        [b'G', b'D', ..] => offset_of!(bGPdata, vertex_group_names),
        [b'G', b'P', ..] => offset_of!(GreasePencil, vertex_group_names),
        _ => return Ok(None),
    };
    Ok(Some(data.offset(list)))
}

fn groups(r: &Rna, p: &PointerRna) -> Res<Option<Vec<DataPtr>>> {
    list(r, p)?.map(|l| links(r, l)).transpose()
}

/// `rna_VertexGroup_name_set` (`BKE_object_defgroup_set_name`).
fn vertex_group_name_set(r: &mut Rna, p: &PointerRna, value: &[u8]) -> Res<()> {
    let Some(all) = groups(r, p)? else { return Ok(()) };
    let data = r.main()?.follow(p.owner_id.ok_or(RnaError::NoData)?.offset(offset_of!(Object, data)))?;
    if r.main()?.dna::<dna::ID>(data.ok_or(RnaError::NoData)?)?.name.starts_with(b"GP") {
        return Err(RnaError::NotPorted("BKE_grease_pencil_vgroup_name_update".into()));
    }
    set_name(r, &all, p.dna()?, offset_of!(bDeformGroup, name), value, "Group").map(drop)
}

/// The names of an object's vertex groups.
pub fn names(r: &Rna, object: DataPtr) -> Res<Vec<Vec<u8>>> {
    let groups = groups(r, &r.id_pointer_create(object)?)?.unwrap_or_default();
    groups.into_iter().map(|g| Ok(chars(&r.main()?.dna::<bDeformGroup>(g)?.name))).collect()
}

/// `rna_object_vgroup_name_index_get`: the name of group number `index`.
pub fn name_of(r: &Rna, p: &PointerRna, index: i32) -> Res<Vec<u8>> {
    let groups = groups(r, p)?.unwrap_or_default();
    let group = usize::try_from(index - 1).ok().and_then(|i| groups.get(i));
    group.map_or(Ok(Vec::new()), |&g| Ok(chars(&r.main()?.dna::<bDeformGroup>(g)?.name)))
}

/// The number `rna_object_vgroup_name_index_set` stores: 0 for a name no group has.
pub fn index_of(r: &Rna, p: &PointerRna, name: &[u8]) -> Res<i32> {
    let Some(groups) = groups(r, p)? else { return Ok(-1) };
    for (number, &group) in (1..).zip(&groups) {
        if !name.is_empty() && chars(&r.main()?.dna::<bDeformGroup>(group)?.name) == name {
            return Ok(number);
        }
    }
    Ok(0)
}

/// What `rna_object_vgroup_name_set` stores: the name when a group has it.
pub fn checked<'a>(r: &Rna, p: &PointerRna, name: &'a [u8]) -> Res<&'a [u8]> {
    Ok(if index_of(r, p, name)? > 0 { name } else { &[] })
}

/// What `rna_object_uvlayer_name_set` stores: the name when the owner's mesh has such a UV map.
fn checked_uv<'a>(r: &Rna, p: &PointerRna, name: &'a [u8]) -> Res<&'a [u8]> {
    let main = r.main()?;
    let mesh = main.follow(p.owner_id.ok_or(RnaError::NoData)?.offset(offset_of!(Object, data)))?;
    let mesh = mesh.filter(|m| main.dna::<dna::ID>(*m).is_ok_and(|id| id.name.starts_with(b"ME")));
    let names = mesh.map_or(Ok(Vec::new()), |m| uv_map_names(r, m))?;
    Ok(if names.iter().any(|n| n == name) { name } else { &[] })
}

macro_rules! vgroup {
    ($name:literal, $data:ty, $($member:ident).+) => {
        (
            $name,
            Func::StringSet(|r, p, value| {
                let name = checked(r, p, value)?;
                strncpy(&mut r.dna_mut::<$data>(p)?.$($member).+, name);
                Ok(())
            }),
        )
    };
}

macro_rules! uv_map {
    ($name:literal, $data:ty, $member:ident) => {
        (
            $name,
            Func::StringSet(|r, p, value| {
                let name = checked_uv(r, p, value)?;
                strncpy(&mut r.dna_mut::<$data>(p)?.$member, name);
                Ok(())
            }),
        )
    };
}

static FUNCS: &[(&str, Func)] = &[
    vgroup!("rna_ArmatureModifier_defgrp_name_set", ArmatureModifierData, defgrp_name),
    vgroup!("rna_BevelModifier_defgrp_name_set", BevelModifierData, defgrp_name),
    vgroup!("rna_CastModifier_defgrp_name_set", CastModifierData, defgrp_name),
    vgroup!("rna_CurveModifier_name_set", CurveModifierData, name),
    vgroup!("rna_DataTransferModifier_defgrp_name_set", DataTransferModifierData, defgrp_name),
    vgroup!("rna_DecimateModifier_defgrp_name_set", DecimateModifierData, defgrp_name),
    vgroup!("rna_CorrectiveSmoothModifier_defgrp_name_set", CorrectiveSmoothModifierData, defgrp_name),
    vgroup!("rna_DisplaceModifier_defgrp_name_set", DisplaceModifierData, defgrp_name),
    vgroup!("rna_HookModifier_name_set", HookModifierData, name),
    vgroup!("rna_LaplacianDeformModifier_anchor_grp_name_set", LaplacianDeformModifierData, anchor_grp_name),
    vgroup!("rna_LaplacianSmoothModifier_defgrp_name_set", LaplacianSmoothModifierData, defgrp_name),
    vgroup!("rna_LatticeModifier_name_set", LatticeModifierData, name),
    vgroup!("rna_MaskModifier_vgroup_set", MaskModifierData, vgroup),
    vgroup!("rna_MeshCacheModifier_defgrp_name_set", MeshCacheModifierData, defgrp_name),
    vgroup!("rna_MeshDeformModifier_defgrp_name_set", MeshDeformModifierData, defgrp_name),
    vgroup!("rna_NormalEditModifier_defgrp_name_set", NormalEditModifierData, defgrp_name),
    vgroup!("rna_ShrinkwrapModifier_vgroup_name_set", ShrinkwrapModifierData, vgroup_name),
    vgroup!("rna_SimpleDeformModifier_vgroup_name_set", SimpleDeformModifierData, vgroup_name),
    vgroup!("rna_SmoothModifier_defgrp_name_set", SmoothModifierData, defgrp_name),
    vgroup!("rna_SolidifyModifier_defgrp_name_set", SolidifyModifierData, defgrp_name),
    vgroup!("rna_SolidifyModifier_shell_defgrp_name_set", SolidifyModifierData, shell_defgrp_name),
    vgroup!("rna_SolidifyModifier_rim_defgrp_name_set", SolidifyModifierData, rim_defgrp_name),
    vgroup!("rna_SurfaceDeformModifier_defgrp_name_set", SurfaceDeformModifierData, defgrp_name),
    vgroup!("rna_UVWarpModifier_vgroup_name_set", UVWarpModifierData, vgroup_name),
    vgroup!("rna_WarpModifier_defgrp_name_set", WarpModifierData, defgrp_name),
    vgroup!("rna_WaveModifier_defgrp_name_set", WaveModifierData, defgrp_name),
    vgroup!("rna_WeightVGEditModifier_defgrp_name_set", WeightVGEditModifierData, defgrp_name),
    vgroup!("rna_WeightVGEditModifier_mask_defgrp_name_set", WeightVGEditModifierData, mask_defgrp_name),
    vgroup!("rna_WeightVGMixModifier_defgrp_name_a_set", WeightVGMixModifierData, defgrp_name_a),
    vgroup!("rna_WeightVGMixModifier_defgrp_name_b_set", WeightVGMixModifierData, defgrp_name_b),
    vgroup!("rna_WeightVGMixModifier_mask_defgrp_name_set", WeightVGMixModifierData, mask_defgrp_name),
    vgroup!("rna_WeightVGProximityModifier_defgrp_name_set", WeightVGProximityModifierData, defgrp_name),
    vgroup!("rna_WeightVGProximityModifier_mask_defgrp_name_set", WeightVGProximityModifierData, mask_defgrp_name),
    vgroup!("rna_WeightedNormalModifier_defgrp_name_set", WeightedNormalModifierData, defgrp_name),
    vgroup!("rna_WeldModifier_defgrp_name_set", WeldModifierData, defgrp_name),
    vgroup!("rna_WireframeModifier_defgrp_name_set", WireframeModifierData, defgrp_name),
    vgroup!(
        "rna_GreasePencilWeightAngleModifier_target_vgname_set",
        GreasePencilWeightAngleModifierData,
        target_vgname
    ),
    vgroup!(
        "rna_GreasePencilWeightProximityModifier_target_vgname_set",
        GreasePencilWeightProximityModifierData,
        target_vgname
    ),
    vgroup!("rna_GreasePencilLineartModifier_vgname_set", GreasePencilLineartModifierData, vgname),
    vgroup!("rna_GreasePencilBuildModifier_target_vgname_set", GreasePencilBuildModifierData, target_vgname),
    vgroup!(
        "rna_GreasePencilArmatureModifier_vertex_group_name_set",
        GreasePencilArmatureModifierData,
        influence.vertex_group_name
    ),
    vgroup!(
        "rna_GreasePencilEnvelopeModifier_vertex_group_name_set",
        GreasePencilEnvelopeModifierData,
        influence.vertex_group_name
    ),
    vgroup!(
        "rna_GreasePencilHookModifier_vertex_group_name_set",
        GreasePencilHookModifierData,
        influence.vertex_group_name
    ),
    vgroup!(
        "rna_GreasePencilLatticeModifier_vertex_group_name_set",
        GreasePencilLatticeModifierData,
        influence.vertex_group_name
    ),
    vgroup!(
        "rna_GreasePencilNoiseModifier_vertex_group_name_set",
        GreasePencilNoiseModifierData,
        influence.vertex_group_name
    ),
    vgroup!(
        "rna_GreasePencilOffsetModifier_vertex_group_name_set",
        GreasePencilOffsetModifierData,
        influence.vertex_group_name
    ),
    vgroup!(
        "rna_GreasePencilOpacityModifier_vertex_group_name_set",
        GreasePencilOpacityModifierData,
        influence.vertex_group_name
    ),
    vgroup!(
        "rna_GreasePencilShrinkwrapModifier_vertex_group_name_set",
        GreasePencilShrinkwrapModifierData,
        influence.vertex_group_name
    ),
    vgroup!(
        "rna_GreasePencilSimplifyModifier_vertex_group_name_set",
        GreasePencilSimplifyModifierData,
        influence.vertex_group_name
    ),
    vgroup!(
        "rna_GreasePencilSmoothModifier_vertex_group_name_set",
        GreasePencilSmoothModifierData,
        influence.vertex_group_name
    ),
    vgroup!(
        "rna_GreasePencilThickModifier_vertex_group_name_set",
        GreasePencilThickModifierData,
        influence.vertex_group_name
    ),
    vgroup!(
        "rna_GreasePencilTintModifier_vertex_group_name_set",
        GreasePencilTintModifierData,
        influence.vertex_group_name
    ),
    vgroup!(
        "rna_GreasePencilWeightAngleModifier_vertex_group_name_set",
        GreasePencilWeightAngleModifierData,
        influence.vertex_group_name
    ),
    vgroup!(
        "rna_GreasePencilWeightProximityModifier_vertex_group_name_set",
        GreasePencilWeightProximityModifierData,
        influence.vertex_group_name
    ),
    uv_map!("rna_MappingInfoModifier_uvlayer_name_set", MappingInfoModifierData, uvlayer_name),
    uv_map!("rna_UVProjectModifier_uvlayer_name_set", UVProjectModifierData, uvlayer_name),
    uv_map!("rna_UVWarpModifier_uvlayer_name_set", UVWarpModifierData, uvlayer_name),
    uv_map!("rna_WeightVGEditModifier_mask_tex_uvlayer_name_set", WeightVGEditModifierData, mask_tex_uvlayer_name),
    uv_map!("rna_WeightVGMixModifier_mask_tex_uvlayer_name_set", WeightVGMixModifierData, mask_tex_uvlayer_name),
    uv_map!(
        "rna_WeightVGProximityModifier_mask_tex_uvlayer_name_set",
        WeightVGProximityModifierData,
        mask_tex_uvlayer_name
    ),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
    r.add(&[("rna_VertexGroup_name_set", Func::StringSet(vertex_group_name_set))]);
}
