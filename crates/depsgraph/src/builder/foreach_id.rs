// SPDX-FileCopyrightText: 2014 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After `BKE_modifiers_foreach_ID_link` of source/blender/blenkernel/intern/modifier.cc with the
// `foreach_ID_link` callbacks of source/blender/modifiers/intern, `BKE_constraints_id_loop` of
// constraint.cc and `BKE_library_foreach_ID_link` of lib_query.cc (v5.3.1).

//! The IDs that data points to.
//!
//! The original has a callback for every type of modifier and constraint that names its pointers.
//! The SDNA has the same knowledge: a member whose type is a struct that starts with an `ID` is a
//! pointer to one. Only what modifiers keep outside of their own struct needs words of its own.

use crate::idprop::idprop_ids;
use blenkernel::bmain::IdData;
use blenkernel::dna_enums::*;
use dna::{ListBase, ModifierData, Object, Ptr, ShaderFxData, bConstraint};
use rustc_hash::FxHashSet;
use std::sync::OnceLock;

/// Where in each struct of the SDNA there are pointers to IDs, by struct index.
fn offsets(sdna_index: usize) -> &'static [usize] {
    static OFFSETS: OnceLock<Vec<Vec<usize>>> = OnceLock::new();
    let all = OFFSETS.get_or_init(|| {
        let Some(sdna) = dna::current() else { return Vec::new() };
        let is_id = |type_index: usize| {
            let st = sdna.struct_for_type(type_index);
            st.is_some_and(|st| {
                st.name == "ID"
                    || st
                        .members
                        .first()
                        .is_some_and(|m| m.name == "id" && !m.is_pointer && sdna.type_name(m.type_index) == "ID")
            })
        };
        fn collect(
            sdna: &makesdna::Sdna,
            st: &makesdna::Struct,
            base: usize,
            is_id: &dyn Fn(usize) -> bool,
            out: &mut Vec<usize>,
        ) {
            for m in &st.members {
                for i in 0..m.array_len {
                    let at = base + m.offset + i * m.elem_size;
                    if m.is_pointer {
                        // Not pointers to pointers.
                        if !m.full_name.starts_with("**") && !m.full_name.starts_with('(') && is_id(m.type_index) {
                            out.push(at);
                        }
                    } else if let Some(inner) = sdna.struct_for_type(m.type_index) {
                        // `ID`'s own pointers are links between IDs.
                        if inner.name != "ID" {
                            collect(sdna, inner, at, is_id, out);
                        }
                    }
                }
            }
        }
        sdna.structs
            .iter()
            .map(|st| {
                let mut out = Vec::new();
                collect(sdna, st, 0, &is_id, &mut out);
                out
            })
            .collect()
    });
    all.get(sdna_index).map_or(&[], Vec::as_slice)
}

/// The IDs that the struct at an address points to.
fn in_struct(data: &IdData, at: Ptr, f: &mut impl FnMut(Ptr)) {
    let Some(block) = data.block(at) else { return };
    let Some(bytes) = data.bytes_at(at) else { return };
    for offset in offsets(block.sdna_index as usize) {
        if let Some(p) = bytes.get(*offset..offset + 8) {
            let p = Ptr(bytemuck::pod_read_unaligned(p));
            if !p.is_null() {
                f(p);
            }
        }
    }
}

/// Whether any data of an ID points to one of some addresses, without going into embedded IDs.
pub(super) fn any_id_pointer(data: &IdData, among: &FxHashSet<Ptr>) -> bool {
    let sdna = dna::current();
    let size_of = |i: usize| sdna.and_then(|s| s.structs.get(i)).map_or(0, |s| s.size);
    data.blocks().iter().any(|b| {
        let bytes = b.bytes();
        let size = size_of(b.sdna_index as usize).max(1);
        let at = offsets(b.sdna_index as usize);
        // Arrays of pointers are written as raw data.
        if b.sdna_index == 0 && bytes.len() <= 4096 {
            return b.raw::<u64>().iter().any(|p| *p != 0 && among.contains(&Ptr(*p)));
        }
        !at.is_empty()
            && bytes.chunks_exact(size).any(|item| {
                at.iter()
                    .any(|o| item.get(*o..o + 8).is_some_and(|p| among.contains(&Ptr(bytemuck::pod_read_unaligned(p)))))
            })
    })
}

/// `BKE_modifiers_foreach_ID_link`.
pub(super) fn modifiers(data: &IdData, ob: &Object, f: &mut impl FnMut(Ptr)) {
    for (at, md) in data.list::<ModifierData>(ob.modifiers) {
        idprop_ids(data, md.system_properties, f);
        match md.r#type {
            eModifierType_Cloth => {
                let Some(clmd) = data.one::<dna::ClothModifierData>(at) else { continue };
                in_struct(data, clmd.coll_parms, f);
                if let Some(sim) = data.one::<dna::ClothSimSettings>(clmd.sim_parms) {
                    in_struct(data, sim.effector_weights, f);
                }
            }
            eModifierType_DynamicPaint => {
                let Some(canvas) = data
                    .one::<dna::DynamicPaintModifierData>(at)
                    .and_then(|p| data.one::<dna::DynamicPaintCanvasSettings>(p.canvas))
                else {
                    continue;
                };
                for (_, surface) in data.list::<dna::DynamicPaintSurface>(canvas.surfaces) {
                    f(surface.brush_group);
                    f(surface.init_texture);
                    in_struct(data, surface.effector_weights, f);
                }
            }
            eModifierType_Fluid => {
                let Some(fmd) = data.one::<dna::FluidModifierData>(at) else { continue };
                if fmd.r#type == MOD_FLUID_TYPE_DOMAIN
                    && let Some(domain) = data.one::<dna::FluidDomainSettings>(fmd.domain)
                {
                    [domain.effector_group, domain.fluid_group, domain.force_group, domain.guide_parent]
                        .into_iter()
                        .for_each(&mut *f);
                    in_struct(data, domain.effector_weights, f);
                }
                if fmd.r#type == MOD_FLUID_TYPE_FLOW
                    && let Some(flow) = data.one::<dna::FluidFlowSettings>(fmd.flow)
                {
                    f(flow.noise_texture);
                }
            }
            eModifierType_Nodes => {
                let Some(nmd) = data.one::<dna::NodesModifierData>(at) else { continue };
                f(nmd.node_group);
                idprop_ids(data, nmd.settings_legacy.properties, f);
                for bake in data.structs::<dna::NodesModifierBake>(nmd.bakes, nmd.bakes_num) {
                    for block in data.structs::<dna::NodesModifierDataBlock>(bake.data_blocks, bake.data_blocks_num) {
                        f(block.id);
                    }
                }
            }
            // In another order than the struct has them.
            eModifierType_Boolean => {
                if let Some(bmd) = data.one::<dna::BooleanModifierData>(at) {
                    [bmd.collection, bmd.object].into_iter().for_each(&mut *f);
                }
            }
            eModifierType_Warp => {
                if let Some(w) = data.one::<dna::WarpModifierData>(at) {
                    [w.texture, w.object_from, w.object_to, w.map_object].into_iter().for_each(&mut *f);
                }
            }
            _ => in_struct(data, at, f),
        }
    }
}

/// `BKE_grease_pencil_modifiers_foreach_ID_link`: the modifiers of before 4.3, if any are left.
pub(super) fn gpencil_modifiers(data: &IdData, ob: &Object, f: &mut impl FnMut(Ptr)) {
    for (at, _) in data.list::<dna::GpencilModifierData>(ob.greasepencil_modifiers) {
        in_struct(data, at, f);
    }
}

/// `BKE_shaderfx_foreach_ID_link`.
pub(super) fn shader_fx(data: &IdData, ob: &Object, f: &mut impl FnMut(Ptr)) {
    for (at, _) in data.list::<ShaderFxData>(ob.shader_fx) {
        in_struct(data, at, f);
    }
}

/// `BKE_constraints_id_loop`.
pub(super) fn constraints(data: &IdData, list: ListBase, f: &mut impl FnMut(Ptr)) {
    for (_, con) in data.list::<bConstraint>(list) {
        if i32::from(con.r#type) == CONSTRAINT_TYPE_ARMATURE {
            if let Some(a) = data.one::<dna::bArmatureConstraint>(con.data) {
                data.list::<dna::bConstraintTarget>(a.targets).for_each(|(_, t)| f(t.tar));
            }
        } else {
            in_struct(data, con.data, f);
        }
        f(con.space_object);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dna::DnaStruct;

    #[test]
    fn pointers_to_ids_are_found_by_their_type() {
        let at = |m: usize| offsets(dna::ArrayModifierData::SDNA_INDEX).contains(&m);
        assert!(at(std::mem::offset_of!(dna::ArrayModifierData, start_cap)));
        assert!(at(std::mem::offset_of!(dna::ArrayModifierData, offset_ob)));
        assert!(!at(std::mem::offset_of!(dna::ArrayModifierData, modifier)));
        assert_eq!(offsets(dna::Mesh::SDNA_INDEX).first(), Some(&std::mem::offset_of!(dna::Mesh, key)));
    }
}
