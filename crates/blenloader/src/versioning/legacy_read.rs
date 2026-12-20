// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from `direct_link_node_socket_default_value` of
// source/blender/blenkernel/intern/node.cc, `brush_blend_read_data` of brush.cc and
// `modifier_replace_with_fluid` of modifier.cc with what it uses of fluid.cc (v5.3.1).

//! What reading an old file changes before versioning.

use super::common::*;
use super::enums as e;
use crate::bmain::{ListAt, Main};
use bytemuck::Zeroable;
use core::mem::offset_of;
use dna::{DnaDefault, DnaStruct, Ptr};

/// What the reader does for files before 3.0 ahead of versioning
/// (`direct_link_node_socket_default_value`): sockets' default values, once written as raw
/// buffers, are read in their 4.4 layouts (the `_404` structs) into the current typed structs,
/// so the file, saved as a current one, holds them typed. Custom and unknown sockets lose
/// theirs. Files from 3.0 on are read typed and left alone.
pub fn read_legacy_data(main: &mut Main<'_>) {
    brush_curves(main);
    old_fluid_modifiers(main);
    if main.versionfile >= 300 {
        return;
    }
    for (owner, tree) in node_trees(main) {
        let Some(t) = main.get::<dna::bNodeTree>(tree, 0) else { continue };
        let mut sockets = Vec::new();
        for node in main.list(owner, t.nodes.first_) {
            if let Some(n) = main.get::<dna::bNode>(node, 0) {
                sockets.extend(main.list(owner, n.inputs.first_));
                sockets.extend(main.list(owner, n.outputs.first_));
            }
        }
        sockets.extend(main.list(owner, t.inputs_legacy.first_));
        sockets.extend(main.list(owner, t.outputs_legacy.first_));
        for sock in sockets {
            legacy_socket_value(main, owner, sock);
        }
    }
}

/// One socket of [`read_legacy_data`].
pub(super) fn legacy_socket_value(main: &mut Main<'_>, owner: usize, sock: usize) {
    let Some(s) = main.get::<dna::bNodeSocket>(sock, 0) else { return };
    let Some(block) = main.resolve(owner, s.default_value) else { return };
    // The buffer as the `_404` struct reads it (short buffers read as zeros past their end).
    let mut raw = main.data(block).to_vec();
    raw.resize(raw.len().max(1032), 0);
    let word = |o: usize| raw.get(o..o + 4).and_then(|b| <[u8; 4]>::try_from(b).ok()).unwrap_or([0; 4]);
    let int = |o: usize| i32::from_le_bytes(word(o));
    let float = |o: usize| f32::from_le_bytes(word(o));
    let ptr = |o: usize| Ptr(raw.get(o..o + 8).and_then(|b| b.try_into().ok()).map_or(0, u64::from_le_bytes));
    let typed: Option<(usize, Vec<u8>)> = match s.r#type {
        SOCK_FLOAT => {
            let v = dna::bNodeSocketValueFloat { subtype: int(0), value: float(4), min: float(8), max: float(12) };
            Some((<dna::bNodeSocketValueFloat as DnaStruct>::SDNA_INDEX, bytemuck::bytes_of(&v).to_vec()))
        }
        SOCK_VECTOR => {
            let mut v: dna::bNodeSocketValueVector = bytemuck::Zeroable::zeroed();
            v.subtype = int(0);
            v.value = [float(4), float(8), float(12), 0.0];
            v.min = float(16);
            v.max = float(20);
            Some((<dna::bNodeSocketValueVector as DnaStruct>::SDNA_INDEX, bytemuck::bytes_of(&v).to_vec()))
        }
        SOCK_RGBA => {
            let v = dna::bNodeSocketValueRGBA { value: [float(0), float(4), float(8), float(12)] };
            Some((<dna::bNodeSocketValueRGBA as DnaStruct>::SDNA_INDEX, bytemuck::bytes_of(&v).to_vec()))
        }
        SOCK_BOOLEAN => {
            let v = dna::bNodeSocketValueBoolean { value: raw.first().map_or(0, |&b| b as i8) };
            Some((<dna::bNodeSocketValueBoolean as DnaStruct>::SDNA_INDEX, bytemuck::bytes_of(&v).to_vec()))
        }
        SOCK_INT => {
            let v = dna::bNodeSocketValueInt { subtype: int(0), value: int(4), min: int(8), max: int(12) };
            Some((<dna::bNodeSocketValueInt as DnaStruct>::SDNA_INDEX, bytemuck::bytes_of(&v).to_vec()))
        }
        SOCK_STRING => {
            let mut v: dna::bNodeSocketValueString = bytemuck::Zeroable::zeroed();
            v.subtype = int(0);
            // `STRNCPY`: up to the first zero, always terminated.
            let text = raw.get(8..8 + 1023).unwrap_or(&[]);
            let n = text.iter().position(|&c| c == 0).unwrap_or(text.len());
            if let (Some(dst), Some(src)) = (v.value.get_mut(..n), text.get(..n)) {
                dst.copy_from_slice(src);
            }
            Some((<dna::bNodeSocketValueString as DnaStruct>::SDNA_INDEX, bytemuck::bytes_of(&v).to_vec()))
        }
        SOCK_OBJECT => Some((<dna::bNodeSocketValueObject as DnaStruct>::SDNA_INDEX, ptr(0).0.to_le_bytes().to_vec())),
        SOCK_IMAGE => Some((<dna::bNodeSocketValueImage as DnaStruct>::SDNA_INDEX, ptr(0).0.to_le_bytes().to_vec())),
        SOCK_COLLECTION => {
            Some((<dna::bNodeSocketValueCollection as DnaStruct>::SDNA_INDEX, ptr(0).0.to_le_bytes().to_vec()))
        }
        SOCK_TEXTURE => {
            Some((<dna::bNodeSocketValueTexture as DnaStruct>::SDNA_INDEX, ptr(0).0.to_le_bytes().to_vec()))
        }
        SOCK_MATERIAL => {
            Some((<dna::bNodeSocketValueMaterial as DnaStruct>::SDNA_INDEX, ptr(0).0.to_le_bytes().to_vec()))
        }
        SOCK_ROTATION => {
            let v = dna::bNodeSocketValueRotation { value_euler: [float(0), float(4), float(8)] };
            Some((<dna::bNodeSocketValueRotation as DnaStruct>::SDNA_INDEX, bytemuck::bytes_of(&v).to_vec()))
        }
        SOCK_MENU => {
            let v = dna::bNodeSocketValueMenu { value: int(0), runtime_flag: 0, enum_items: Ptr::NULL };
            Some((<dna::bNodeSocketValueMenu as DnaStruct>::SDNA_INDEX, bytemuck::bytes_of(&v).to_vec()))
        }
        // Custom sockets keep values in custom properties.
        SOCK_CUSTOM => None,
        // Kinds that had no value then, and unknown kinds.
        _ => None,
    };
    match typed {
        Some((sdna, bytes)) => main.set_raw(block, sdna, bytes),
        None => {
            main.modify::<dna::bNodeSocket>(sock, 0, |s| s.default_value = Ptr::NULL);
        }
    }
}

/// `BKE_modifier_blend_read_data`'s last word on the old Smoke and Fluid modifiers (2.81 and
/// before): each becomes a Fluid modifier of the same kind with the settings of a new one.
fn old_fluid_modifiers(main: &mut Main<'_>) {
    for ob in main.ids(*b"OB") {
        let at = ListAt { block: ob, offset: offset_of!(dna::Object, modifiers) };
        for old in modifiers(main, ob) {
            let smoke =
                main.get::<dna::SmokeModifierData>(old, 0).filter(|m| m.modifier.r#type == e::eModifierType_Smoke);
            let fluid = main
                .get::<dna::FluidsimModifierData>(old, 0)
                .filter(|m| m.modifier.r#type == e::eModifierType_Fluidsim)
                .map(|m| main.resolve(ob, m.fss).and_then(|b| main.get::<dna::FluidsimSettings>(b, 0)));
            let mut domain = dna::FluidDomainSettings::dna_default();
            let mut flow = dna::FluidFlowSettings::dna_default();
            let mut effector = dna::FluidEffectorSettings::dna_default();
            let kind = if let Some(s) = smoke {
                domain.r#type = e::FLUID_DOMAIN_TYPE_GAS as _;
                (flow.r#type, flow.behavior) = (e::FLUID_FLOW_TYPE_SMOKE as _, e::FLUID_FLOW_BEHAVIOR_INFLOW as _);
                effector.r#type = e::FLUID_EFFECTOR_TYPE_COLLISION as _;
                s.r#type
            } else if let Some(settings) = fluid {
                domain.r#type = e::FLUID_DOMAIN_TYPE_LIQUID as _;
                flow.r#type = e::FLUID_FLOW_TYPE_LIQUID as _;
                flow.behavior = e::FLUID_FLOW_BEHAVIOR_GEOMETRY as _;
                match settings.map_or(0, |s| i32::from(s.r#type)) {
                    e::OB_FLUIDSIM_DOMAIN => e::MOD_FLUID_TYPE_DOMAIN,
                    e::OB_FLUIDSIM_FLUID => {
                        // No need to emit liquid far away from the surface.
                        flow.surface_distance = 0.0;
                        e::MOD_FLUID_TYPE_FLOW
                    }
                    e::OB_FLUIDSIM_INFLOW => {
                        (flow.behavior, flow.surface_distance) = (e::FLUID_FLOW_BEHAVIOR_INFLOW as _, 0.0);
                        e::MOD_FLUID_TYPE_FLOW
                    }
                    e::OB_FLUIDSIM_OUTFLOW => {
                        flow.behavior = e::FLUID_FLOW_BEHAVIOR_OUTFLOW as _;
                        e::MOD_FLUID_TYPE_FLOW
                    }
                    e::OB_FLUIDSIM_OBSTACLE => {
                        effector.r#type = e::FLUID_EFFECTOR_TYPE_COLLISION as _;
                        e::MOD_FLUID_TYPE_EFFEC
                    }
                    e::OB_FLUIDSIM_CONTROL => {
                        effector.r#type = e::FLUID_EFFECTOR_TYPE_GUIDE as _;
                        e::MOD_FLUID_TYPE_EFFEC
                    }
                    // Particles come from the domain now.
                    _ => 0,
                }
            } else {
                continue;
            };
            let mut md = dna::FluidModifierData::zeroed();
            md.modifier.r#type = e::eModifierType_Fluid;
            md.modifier.mode = (e::eModifierMode_Realtime | e::eModifierMode_Render) as u32;
            md.modifier.flag = e::eModifierFlag_OverrideLibrary_Local as i16;
            md.modifier.ui_expand_flag = 1;
            dna::set_str(&mut md.modifier.name, "Fluid");
            md.time = -1.0;
            md.r#type = kind;
            let new = main.add_struct(ob, &md);
            let fmd = main.address(new);
            if kind & e::MOD_FLUID_TYPE_DOMAIN != 0 {
                domain_owned_data(main, ob, &mut domain);
                domain.fmd = fmd;
                md.domain = main.add_data(ob, &[domain]);
                // Smoke is open on all sides and drawn as wires, liquid closed and solid.
                let dt = if smoke.is_some() { e::OB_WIRE } else { e::OB_SOLID };
                main.modify::<dna::Object>(ob, 0, |o| o.dt = dt as _);
            } else if kind & e::MOD_FLUID_TYPE_FLOW != 0 {
                flow.fmd = fmd;
                md.flow = main.add_data(ob, &[flow]);
            } else if kind & e::MOD_FLUID_TYPE_EFFEC != 0 {
                effector.fmd = fmd;
                md.effector = main.add_data(ob, &[effector]);
            }
            main.modify::<dna::FluidModifierData>(new, 0, |m| *m = md);
            main.insert_after(at, Some(old), new);
            main.remlink(at, old);
            main.remove_deep(old, &[]);
        }
    }
}

/// What `BKE_fluid_modifier_create_type_data` allocates for a domain, and the sides
/// `BKE_fluid_domain_type_set` closes.
fn domain_owned_data(main: &mut Main<'_>, ob: usize, domain: &mut dna::FluidDomainSettings) {
    let sides = e::FLUID_DOMAIN_BORDER_FRONT
        | e::FLUID_DOMAIN_BORDER_BACK
        | e::FLUID_DOMAIN_BORDER_RIGHT
        | e::FLUID_DOMAIN_BORDER_LEFT
        | e::FLUID_DOMAIN_BORDER_TOP
        | e::FLUID_DOMAIN_BORDER_BOTTOM;
    let liquid = domain.r#type == e::FLUID_DOMAIN_TYPE_LIQUID as _;
    domain.border_collisions = if liquid { sides as _ } else { 0 };
    let mut weights = dna::EffectorWeights::dna_default();
    weights.weight = [1.0; 14];
    weights.global_gravity = 1.0;
    domain.effector_weights = main.add_data(ob, &[weights]);
    let mut cache = dna::PointCache::dna_default();
    (cache.startframe, cache.endframe, cache.step, cache.index) = (1, 250, 1, -1);
    cache.flag |= e::PTCACHE_DISK_CACHE;
    let cache = main.add_data(ob, &[cache]);
    domain.point_cache = [cache, Ptr::NULL];
    if let Some(list) = domain.ptcaches.first_mut() {
        (list.first_, list.last_) = (cache, cache);
    }
    // The original numbers the folders of a session; here the file's own.
    let folder = format!("//cache_fluid_{:x}", blenlib::hash::hash_int(cache.0 as u32));
    dna::set_str(&mut domain.cache_directory, &folder);
}

/// `brush_blend_read_data`: the curves a brush does not have yet are made when it is read, before any
/// step can ask for them.
fn brush_curves(main: &mut Main<'_>) {
    for br in main.ids(*b"BR") {
        macro_rules! ensure {
            ($($field:ident $rising:literal)*) => {
                $(if main.get::<dna::Brush>(br, 0).is_some_and(|b| b.$field.is_null()) {
                    let curve = line_curve(main, br, $rising, |_| {});
                    main.modify::<dna::Brush>(br, 0, |b| b.$field = curve);
                })*
            };
        }
        if main.get::<dna::Brush>(br, 0).is_some_and(|b| b.automasking_cavity_curve.is_null()) {
            let curve = sculpt_default_cavity_curve(main, br);
            main.modify::<dna::Brush>(br, 0, |b| b.automasking_cavity_curve = curve);
        }
        ensure!(curve_rand_hue true curve_rand_saturation true curve_rand_value true curve_size true
            curve_strength true curve_jitter true curve_hardness true curve_auto_smooth false curve_spacing true);
    }
}
