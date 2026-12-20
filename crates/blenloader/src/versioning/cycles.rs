// SPDX-FileCopyrightText: 2011-2022 Blender Foundation
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later
//
// Ported from intern/cycles/blender/addon/version_update.py (v5.3.1), which is under the Apache
// License, Version 2.0.

//! The versioning of Cycles' settings, which the original's add-on does with a script when a file
//! is open. From 2.80 on.

use super::enums as e;
use super::idprop::{self, find};
use crate::bmain::{ListAt, Main};
use bytemuck::Zeroable;
use core::mem::offset_of;
use dna::{IDProperty, Ptr, ViewLayer};

/// `'TABULATED_SOBOL'` of `sampling_pattern`.
const TABULATED_SOBOL: i32 = 1;

/// The Cycles settings at a pointer to system properties, made when missing as RNA does when a
/// setting is changed.
fn settings(main: &mut Main<'_>, block: usize, system_properties: usize) -> usize {
    let owner = main.owner(block);
    let static_type = |main: &mut Main<'_>, p: usize| {
        main.modify::<IDProperty>(p, 0, |p| p.flag |= e::IDP_FLAG_STATIC_TYPE as i16);
    };
    let root = main.resolve(owner, main.pointer_at(block, system_properties)).unwrap_or_else(|| {
        let g = idprop::new_group(main, owner, "system_properties");
        static_type(main, g);
        let ptr = main.address(g);
        main.set_pointer(block, system_properties, ptr);
        g
    });
    idprop::find_type(main, root, "cycles", e::IDP_GROUP).unwrap_or_else(|| {
        let g = idprop::new_group(main, owner, "cycles");
        static_type(main, g);
        idprop::add(main, root, g);
        g
    })
}

/// `is_property_set`.
fn is_set(main: &Main<'_>, group: usize, name: &str) -> bool {
    find(main, group, name).is_some()
}

/// `cycles.name = value` for a number, a choice or a switch.
fn set(main: &mut Main<'_>, group: usize, name: &str, value: i32) {
    if let Some(p) = find(main, group, name) {
        main.modify::<IDProperty>(p, 0, |p| p.data.val = value);
        return;
    }
    let p = idprop::new_int(main, group, name, value);
    main.modify::<IDProperty>(p, 0, |p| p.flag |= e::IDP_FLAG_STATIC_TYPE as i16);
    idprop::add(main, group, p);
}

/// `cycles.get(name, default)`.
fn get(main: &Main<'_>, group: usize, name: &str, default: i32) -> i32 {
    find(main, group, name).and_then(|p| idprop::int(main, p)).unwrap_or(default)
}

/// `do_versions` of the add-on.
pub(super) fn do_versions_cycles(main: &mut Main<'_>) {
    let before = |main: &Main<'_>, ver: u32, sub: i32| !main.version_file_atleast(ver, sub + 1);
    if !before(main, 500, 77) {
        return;
    }
    for sc in main.ids(*b"SC") {
        let g = settings(main, sc, offset_of!(dna::ID, system_properties));
        if get(main, g, "use_auto_tile", 1) == 0 {
            set(main, g, "use_auto_tile", 1);
            set(main, g, "tile_size", 8192);
        }
        let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
        let layers = main.list(sc, scene.view_layers.first_);
        let renders = dna::str_of(&scene.r.engine) == "CYCLES";
        if before(main, 292, 4) && renders {
            for &l in &layers {
                let c = settings(main, l, offset_of!(ViewLayer, system_properties));
                let mut flag = 0;
                for (name, bit) in [
                    ("use_pass_crypto_object", e::VIEW_LAYER_CRYPTOMATTE_OBJECT),
                    ("use_pass_crypto_material", e::VIEW_LAYER_CRYPTOMATTE_MATERIAL),
                    ("use_pass_crypto_asset", e::VIEW_LAYER_CRYPTOMATTE_ASSET),
                ] {
                    if get(main, c, name, 0) != 0 {
                        flag |= bit as i16;
                    }
                }
                let depth = get(main, c, "pass_crypto_depth", 6).clamp(2, 16) as i16;
                main.modify::<ViewLayer>(l, 0, |l| {
                    l.cryptomatte_flag &= !(e::VIEW_LAYER_CRYPTOMATTE_ALL as i16);
                    l.cryptomatte_flag |= flag;
                    l.cryptomatte_levels = depth;
                });
            }
        }
        if before(main, 293, 7) && renders {
            for &l in &layers {
                add_aovs(main, sc, l);
            }
        }
        if before(main, 293, 16) {
            let (bounces, render) = (get(main, g, "ao_bounces", 0), get(main, g, "ao_bounces_render", 0));
            if scene.r.mode & e::R_SIMPLIFY != 0 && (bounces != 0 || render != 0) {
                set(main, g, "use_fast_gi", 1);
            } else {
                set(main, g, "ao_bounces", 1);
                set(main, g, "ao_bounces_render", 1);
            }
        }
        if before(main, 300, 25) {
            for (name, value) in [("samples", 128), ("preview_samples", 32)] {
                if !is_set(main, g, name) {
                    set(main, g, name, value);
                }
            }
            if !is_set(main, g, "use_adaptive_sampling") {
                set(main, g, "use_adaptive_sampling", 0);
                set(main, g, "use_preview_adaptive_sampling", 0);
            }
            for name in ["use_denoising", "use_preview_denoising"] {
                if !is_set(main, g, name) {
                    set(main, g, name, 0);
                }
            }
            if !is_set(main, g, "sampling_pattern") || get(main, g, "sampling_pattern", 0) >= 2 {
                set(main, g, "sampling_pattern", TABULATED_SOBOL);
            }
            if get(main, g, "use_square_samples", 0) != 0 {
                for (name, default) in [("samples", 4096), ("preview_samples", 1024)] {
                    let v = get(main, g, name, default);
                    set(main, g, name, v.saturating_mul(v));
                }
                for &l in &layers {
                    main.modify::<ViewLayer>(l, 0, |l| l.samples = l.samples.saturating_mul(l.samples));
                }
                // Set as a custom property: a switch.
                if let Some(p) = find(main, g, "use_square_samples") {
                    main.modify::<IDProperty>(p, 0, |p| {
                        p.r#type = e::IDP_BOOLEAN as i8;
                        p.flag &= !(e::IDP_FLAG_STATIC_TYPE as i16);
                        p.data.val = 0;
                        p.ui_data = Ptr::NULL;
                    });
                }
            }
        }
        if before(main, 305, 3) {
            // Scenes from before the light tree do without it.
            if !is_set(main, g, "use_light_tree") {
                set(main, g, "use_light_tree", 0);
            }
            set(main, g, "sampling_pattern", TABULATED_SOBOL);
        }
        if before(main, 402, 52) {
            set(main, g, "sampling_pattern", TABULATED_SOBOL);
        }
    }
    if before(main, 305, 3) {
        for ma in main.ids(*b"MA") {
            let g = settings(main, ma, offset_of!(dna::ID, system_properties));
            if get(main, g, "sample_as_light", 1) == 0 {
                // `'NONE'`.
                set(main, g, "emission_sampling", 0);
            }
        }
    }
}

/// 2.93.7: Cycles' own list of shader outputs becomes the view layer's.
fn add_aovs(main: &mut Main<'_>, sc: usize, layer: usize) {
    let at = ListAt { block: layer, offset: offset_of!(ViewLayer, aovs) };
    let c = settings(main, layer, offset_of!(ViewLayer, system_properties));
    let Some(list) = find(main, c, "aovs") else { return };
    let Some(p) = main.get::<IDProperty>(list, 0) else { return };
    // A collection is an array of groups.
    let Some(array) = main.resolve(sc, p.data.pointer) else { return };
    for k in 0..usize::try_from(p.len).unwrap_or(0) {
        let Some(item) = main.get::<IDProperty>(array, k) else { continue };
        let mut name = String::from("AOV");
        let mut kind = 1;
        for q in main.list(sc, item.data.group.first_) {
            let Some(v) = main.get::<IDProperty>(q, 0) else { continue };
            match &*dna::str_of(&v.name) {
                "name" => name = idprop::string(main, q).unwrap_or(name),
                "type" => kind = idprop::int(main, q).unwrap_or(1),
                _ => {}
            }
        }
        let old = main.list_at(at);
        if old.iter().any(|&a| main.get::<dna::ViewLayerAOV>(a, 0).is_some_and(|a| dna::str_of(&a.name) == name)) {
            continue;
        }
        let mut aov = dna::ViewLayerAOV::zeroed();
        dna::set_str(&mut aov.name, &name);
        aov.r#type = if kind == 1 { e::AOV_TYPE_COLOR } else { e::AOV_TYPE_VALUE };
        let b = main.add_struct(sc, &aov);
        main.addtail(at, b);
        let ptr: Ptr = main.address(b);
        main.modify::<ViewLayer>(layer, 0, |l| l.active_aov = ptr);
    }
}
