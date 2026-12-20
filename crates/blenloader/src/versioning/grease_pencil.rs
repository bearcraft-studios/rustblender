// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/grease_pencil_convert_legacy.cc (v5.3.1):
// `material_stroke_fill_toggles_to_attributes`.

//! Grease pencil drawings.

use super::attributes::{add_attribute, attribute_name, attributes, unique_name_with};
use super::common::{local_ids, material_slots, pointer_array};
use super::enums as e;
use crate::bmain::Main;
use core::mem::offset_of;
use dna::{GreasePencil, GreasePencilDrawing};

/// The layers of a grease pencil, in the order of its tree (`GreasePencil::layers`).
pub(super) fn layers(main: &Main<'_>, gp: usize) -> Vec<usize> {
    fn walk(main: &Main<'_>, gp: usize, group: usize, out: &mut Vec<usize>) {
        let Some(g) = main.get::<dna::GreasePencilLayerTreeGroup>(group, 0) else { return };
        for node in main.list(gp, g.children.first_) {
            if main.get::<dna::GreasePencilLayer>(node, 0).is_some() {
                out.push(node);
            } else if out.len() < 1_000_000 {
                walk(main, gp, node, out);
            }
        }
    }
    let mut out = Vec::new();
    if let Some(root) = main.get::<GreasePencil>(gp, 0).and_then(|g| main.resolve(gp, g.root_group_ptr)) {
        walk(main, gp, root, &mut out);
    }
    out
}

/// The drawings the layers of a grease pencil show on some frame, each once.
fn drawings(main: &Main<'_>, gp: usize) -> Vec<usize> {
    let Some(g) = main.get::<GreasePencil>(gp, 0) else { return Vec::new() };
    let all = pointer_array(main, gp, g.drawing_array, g.drawing_array_num);
    let mut used = vec![false; all.len()];
    for layer in layers(main, gp) {
        let Some(l) = main.get::<dna::GreasePencilLayer>(layer, 0) else { continue };
        let Some(frames) = main.resolve(gp, l.frames_storage.values) else { continue };
        for f in main.get_all::<dna::GreasePencilFrame>(frames) {
            if let Some(u) = usize::try_from(f.drawing_index).ok().and_then(|i| used.get_mut(i)) {
                *u = true;
            }
        }
    }
    all.into_iter()
        .zip(used)
        .filter(|&(d, used)| used && main.get::<GreasePencilDrawing>(d, 0).is_some())
        .map(|(d, _)| d)
        .collect()
}

/// The flags of the grease pencil settings of an object's materials; `None` for an empty slot.
fn material_flags(main: &Main<'_>, ob: usize, o: &dna::Object) -> Vec<Option<i16>> {
    let style = |ma: usize| {
        let b = main.get::<dna::Material>(ma, 0).and_then(|m| main.resolve(ma, m.gp_style))?;
        main.get::<dna::MaterialGPencilStyle>(b, 0).map(|s| s.flag)
    };
    material_slots(main, ob, o).unwrap_or_default().into_iter().map(|m| m.and_then(style)).collect()
}

/// `material_stroke_fill_toggles_to_attributes` (5.1.24): whether a stroke is drawn and filled was
/// a setting of its material, now each stroke has its own (`hide_stroke`, `fill_id`). For the
/// grease pencils in `filter` only, when there is one, and of them those that objects use.
pub(super) fn stroke_fill_toggles_to_attributes(main: &mut Main<'_>, filter: Option<&[usize]>) {
    const CURVE: i8 = 4;
    let storage = offset_of!(GreasePencilDrawing, geometry) + offset_of!(dna::CurvesGeometry, attribute_storage);
    let mut done = Vec::new();
    for ob in local_ids(main, *b"OB") {
        let Some(o) = main.get::<dna::Object>(ob, 0) else { continue };
        if i32::from(o.r#type) != e::OB_GREASE_PENCIL {
            continue;
        }
        let Some(gp) = main.resolve(ob, o.data).filter(|g| !done.contains(g)) else { continue };
        if filter.is_some_and(|only| !only.contains(&gp)) {
            continue;
        }
        done.push(gp);
        let flags = material_flags(main, ob, &o);
        for d in drawings(main, gp) {
            let Some(drawing) = main.get::<GreasePencilDrawing>(d, 0) else { continue };
            let n = usize::try_from(drawing.geometry.curve_num).unwrap_or(0);
            if n == 0 {
                continue;
            }
            let attrs = attributes(main, d, storage);
            let index = attrs.iter().find(|a| attribute_name(main, d, a) == "material_index");
            let array = index.and_then(|a| main.resolve(d, a.data)).and_then(|b| main.get::<dna::AttributeArray>(b, 0));
            let values = array.and_then(|a| main.resolve(d, a.data)).map(|b| main.data(b).to_vec()).unwrap_or_default();
            let (values, _) = values.as_chunks::<4>();
            let flag = |k: usize| {
                let i = values.get(k).map_or(0, |v| i32::from_le_bytes(*v));
                usize::try_from(i).ok().and_then(|i| flags.get(i).copied().flatten())
            };
            let hides: Vec<u8> = (0..n)
                .map(|k| u8::from(flag(k).is_some_and(|f| i32::from(f) & e::GP_MATERIAL_STROKE_SHOW == 0)))
                .collect();
            let fills: Vec<bool> =
                (0..n).map(|k| flag(k).is_some_and(|f| i32::from(f) & e::GP_MATERIAL_FILL_SHOW != 0)).collect();
            if hides.contains(&1) {
                make_room(main, d, storage, "hide_stroke");
                let data = main.add_raw(d, hides);
                add_attribute(main, d, storage, "hide_stroke", CURVE, 0, data, n as i64);
            }
            if fills.contains(&true) {
                let mut id = 0;
                let ids: Vec<u8> = fills
                    .iter()
                    .flat_map(|&f| {
                        id += i32::from(f);
                        (if f { id } else { 0 }).to_le_bytes()
                    })
                    .collect();
                make_room(main, d, storage, "fill_id");
                let data = main.add_raw(d, ids);
                add_attribute(main, d, storage, "fill_id", CURVE, 3, data, n as i64);
            }
        }
    }
}

/// Renames an attribute that has the name a step needs.
fn make_room(main: &mut Main<'_>, at: usize, storage: usize, name: &str) {
    let attrs = attributes(main, at, storage);
    let names: Vec<String> = attrs.iter().map(|a| attribute_name(main, at, a)).collect();
    if let Some(a) = attrs.iter().zip(&names).find(|(_, n)| *n == name).map(|(a, _)| a)
        && let Some(b) = main.resolve(at, a.name)
    {
        let new = unique_name_with('.', name, |n| names.iter().any(|t| t == n));
        super::anim::set_string(main, b, &new);
    }
}
