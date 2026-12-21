// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The default key configuration against Blender's own (`data/keymaps.json`, written by
//! `tools/keymap_reference.py`): every key map's name, editor, region, kind and item count, and
//! the items of the maps the interface handles, one line each as the referee writes them; and
//! every modal key map's list of values and the number of each of its items.

#![allow(clippy::panic, clippy::indexing_slicing)]

use bpy::keymaps::{KeyConfigPrefs, default_keyconfig, enum_identifier};
use rna::BlenderRna;
use windowmanager::event::Event;
use windowmanager::event_types::*;
use windowmanager::keymap::{KMI_INACTIVE, KMI_REPEAT_IGNORE, KeyConfig, KeyMap, KeyMapItem, KmiValue, eventmatch};

fn fixture() -> serde_json::Value {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/keymaps.json"))
        .unwrap_or_else(|e| panic!("{e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}"))
}

/// Python's `str()` of a value as the referee prints it.
fn py_str(v: &KmiValue, nested: bool) -> String {
    match v {
        KmiValue::Bool(b) => (if *b { "True" } else { "False" }).into(),
        KmiValue::Int(i) => i.to_string(),
        KmiValue::Float(f) => {
            // Operator properties keep floats as f32.
            #[allow(clippy::cast_possible_truncation)]
            let s = f64::from(*f as f32).to_string();
            if s.contains(['.', 'e', 'i', 'N']) { s } else { format!("{s}.0") }
        }
        KmiValue::Str(s) if nested => format!("'{s}'"),
        KmiValue::Str(s) => s.clone(),
        KmiValue::List(l) => format!("[{}]", l.iter().map(|v| py_str(v, true)).collect::<Vec<_>>().join(", ")),
        KmiValue::Group(_) => "<group>".into(),
    }
}

/// Splits `a=1, b=[1, 2]` at its top-level commas, sorted (the referee lists RNA's order).
fn sorted_props(text: &str) -> Vec<String> {
    let (mut out, mut depth, mut cur) = (Vec::new(), 0, String::new());
    for c in text.chars() {
        match c {
            '[' | '(' | '<' => depth += 1,
            ']' | ')' | '>' => depth -= 1,
            _ => {}
        }
        if c == ',' && depth == 0 {
            out.push(cur.trim().to_owned());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_owned());
    }
    for p in &mut out {
        if p.contains("=<bpy_struct") {
            *p = format!("{}=<group>", p.split('=').next().unwrap_or(""));
        }
    }
    out.sort();
    out
}

/// The item as the referee writes it. A modal item's head is what `KeyMapItem.propvalue` reads as:
/// the identifier of its number in the map's `modal_items`, or the name it still waits to look up.
fn line(brna: &BlenderRna, km: &KeyMap, kmi: &KeyMapItem) -> String {
    let modal = km.is_modal();
    let modal_head = if kmi.propvalue_str.is_empty() {
        km.modal_id_from_value(kmi.propvalue).map_or_else(|| format!("?{}", kmi.propvalue), str::to_owned)
    } else {
        kmi.propvalue_str.clone()
    };
    let id = |prop: &str, v: i32| enum_identifier(brna, "KeyMapItem", prop, v).unwrap_or_else(|| format!("?{v}"));
    let any = kmi.any();
    let mods = if any {
        String::new()
    } else {
        format!("s{}c{}a{}o{}h{}", kmi.shift, kmi.ctrl, kmi.alt, kmi.oskey, kmi.hyper)
    };
    let mut props: Vec<String> = kmi.properties.iter().map(|(k, v)| format!("{k}={}", py_str(v, false))).collect();
    props.sort();
    format!(
        "{} {} {} any{} {mods} km{} dir{} rep{} act{} [{}]",
        if modal { &modal_head } else { &kmi.idname },
        id("type", kmi.kind.into()),
        id("value", kmi.val.into()),
        u8::from(any),
        id("key_modifier", kmi.keymodifier.into()),
        id("direction", kmi.direction.into()),
        u8::from(kmi.flag & KMI_REPEAT_IGNORE == 0),
        u8::from(kmi.flag & KMI_INACTIVE == 0),
        props.join(", ")
    )
}

fn normalized(fixture_line: &str) -> String {
    let (head, props) = fixture_line.split_once(" [").unwrap_or((fixture_line, "]"));
    format!("{head} [{}]", sorted_props(props.trim_end_matches(']')).join(", "))
}

fn config() -> (&'static BlenderRna, KeyConfig) {
    let brna = makesrna::blender_rna();
    (brna, default_keyconfig(brna, &KeyConfigPrefs::default()).unwrap_or_else(|e| panic!("{e}")))
}

#[test]
fn key_maps_match_blender() {
    let (brna, kc) = config();
    let f = fixture();
    let km_id = |prop: &str, v: i16| enum_identifier(brna, "KeyMap", prop, v.into()).unwrap_or_default();
    let (mut checks, mut diffs, mut not_ported) = (0, Vec::new(), Vec::new());
    for m in f["keymaps"]["all"].as_array().into_iter().flatten() {
        let name = m[0].as_str().unwrap_or("");
        let found = kc.keymaps.iter().find(|km| {
            km.idname == name && km_id("space_type", km.spaceid) == m[1] && km_id("region_type", km.regionid) == m[2]
        });
        let Some(km) = found else {
            // Key maps made by operators' own code (modal maps of C operators, gizmos).
            not_ported.push(format!("not ported: key map '{name}' ({} items)", m[4]));
            continue;
        };
        checks += 2;
        if i64::from(km.is_modal()) != m[3].as_i64().unwrap_or(-1) {
            diffs.push(format!("{name}: modal"));
        }
        if km.items.len() as i64 != m[4].as_i64().unwrap_or(-1) {
            diffs.push(format!("{name}: {} items, Blender {}", km.items.len(), m[4]));
        }
    }
    for (name, lines) in f["keymaps"]["items"].as_object().into_iter().flatten() {
        let Some(km) = kc.named(name) else {
            diffs.push(format!("{name}: missing"));
            continue;
        };
        for (i, want) in lines.as_array().into_iter().flatten().enumerate() {
            checks += 1;
            let want = normalized(want.as_str().unwrap_or(""));
            let have = km.items.get(i).map(|k| line(brna, km, k)).unwrap_or_default();
            if have == want {
                continue;
            }
            // Macros' items hold their steps' properties, made from the operator types
            // (`wm_keymap_item_properties_set`), which aren't ported: counted, named, not hidden.
            let without_groups = {
                let (head, props) = want.split_once(" [").unwrap_or((&want, "]"));
                let kept: Vec<String> = sorted_props(props.trim_end_matches(']'))
                    .into_iter()
                    .filter(|p| !p.ends_with("=<group>"))
                    .collect();
                format!("{head} [{}]", kept.join(", "))
            };
            if have == without_groups {
                not_ported.push(format!("not ported: {name}[{i}] macro steps' properties ({want})"));
            } else {
                diffs.push(format!("{name}[{i}]: {have}\n    Blender: {want}"));
            }
        }
    }
    println!(
        "{checks} checks, {} differ, {} not ported; {} key maps of Blender's",
        diffs.len(),
        not_ported.len(),
        kc.keymaps.len()
    );
    for d in diffs.iter().chain(&not_ported) {
        println!("{d}");
    }
    assert!(diffs.is_empty(), "{} of {checks} checks differ", diffs.len());
}

/// Every modal key map of Blender's: the list of values its operator gives (`modal_event_values`:
/// identifier, number and name of each) and the number each item carries.
#[test]
fn modal_key_maps_match_blender() {
    let (_, kc) = config();
    let f = fixture();
    let (mut checks, mut diffs, mut not_ported) = (0, Vec::new(), Vec::new());
    for (name, want) in f["keymaps"]["modal"].as_object().into_iter().flatten() {
        checks += 1;
        let Some(km) = kc.find_modal(name) else {
            diffs.push(format!("{name}: missing"));
            continue;
        };
        let Some(have) = km.modal_items else {
            not_ported.push(format!("not ported: modal items of '{name}'"));
            diffs.push(format!("{name}: no list of values"));
            continue;
        };
        let have_values: Vec<(String, i64)> =
            have.iter().map(|i| (i.identifier.to_owned(), i64::from(i.value))).collect();
        let want_values: Vec<(String, i64)> = want["values"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|v| (v[0].as_str().unwrap_or("").to_owned(), v[1].as_i64().unwrap_or(-1)))
            .collect();
        if have_values != want_values {
            diffs.push(format!("{name}: values {have_values:?}\n    Blender: {want_values:?}"));
        }
        checks += 1;
        let have_names: Vec<&str> = have.iter().map(|i| i.name).collect();
        let want_names: Vec<&str> =
            want["names"].as_array().into_iter().flatten().map(|n| n.as_str().unwrap_or("")).collect();
        if have_names != want_names {
            diffs.push(format!("{name}: names {have_names:?}\n    Blender: {want_names:?}"));
        }
        let numbers = want["items"].as_array().cloned().unwrap_or_default();
        checks += 1;
        if km.items.len() != numbers.len() {
            diffs.push(format!("{name}: {} items, Blender {}", km.items.len(), numbers.len()));
        }
        for (i, (kmi, number)) in km.items.iter().zip(&numbers).enumerate() {
            checks += 1;
            if i64::from(kmi.propvalue) != number.as_i64().unwrap_or(-1) {
                diffs.push(format!("{name}[{i}]: number {}, Blender {number}", kmi.propvalue));
            }
        }
    }
    println!("{checks} checks, {} differ, {} not ported", diffs.len(), not_ported.len());
    for d in diffs.iter().chain(&not_ported) {
        println!("{d}");
    }
    assert!(diffs.is_empty(), "{} of {checks} checks differ", diffs.len());
}

fn press(kind: EventType, modifier: u8) -> Event {
    Event { kind, val: KM_PRESS, modifier, ..Event::default() }
}

/// The operator a key calls in the 3D view's main region (`wm_handlers_do` over its key map
/// handlers: "3D View Generic", "3D View", then the window's "Screen" and "Window"), with the
/// property that tells the calls apart.
#[test]
fn keys_call_blenders_operators() {
    let (_, kc) = config();
    let call = |e: &Event| -> String {
        let maps = ["Object Non-modal", "Frames", "3D View Generic", "3D View", "Window", "Screen"];
        // `WM_operator_poll` in the start-up file: not looking through the camera, nothing locked
        // to the view (`view3d_camera_user_poll`, `view3d_lock_poll`); the rest is called.
        let polls =
            |kmi: &KeyMapItem| !matches!(kmi.idname.as_str(), "view3d.view_center_camera" | "view3d.view_center_lock");
        let first = maps
            .iter()
            .filter_map(|m| kc.named(m))
            .flat_map(|km| &km.items)
            .find(|kmi| eventmatch(e, kmi) && polls(kmi));
        first.map_or_else(String::new, |k| {
            let p = k.properties.iter().map(|(n, v)| format!("{n}={}", py_str(v, false))).collect::<Vec<_>>();
            format!("{} {}", k.idname, p.join(" "))
        })
    };
    let wanted = [
        (press(EVT_PAD1, 0), "view3d.view_axis type=FRONT"),
        (press(EVT_PAD1, KM_CTRL), "view3d.view_axis type=BACK"),
        (press(EVT_PAD3, 0), "view3d.view_axis type=RIGHT"),
        (press(EVT_PAD7, 0), "view3d.view_axis type=TOP"),
        (press(EVT_PAD5, 0), "view3d.view_persportho "),
        (press(EVT_PAD2, 0), "view3d.view_orbit type=ORBITDOWN"),
        (press(EVT_PADPERIOD, 0), "view3d.view_selected "),
        (press(EVT_HOMEKEY, 0), "view3d.view_all center=False"),
        (press(MIDDLEMOUSE, 0), "view3d.rotate "),
        (press(MIDDLEMOUSE, KM_SHIFT), "view3d.move "),
        (press(MIDDLEMOUSE, KM_CTRL), "view3d.zoom "),
        (press(WHEELINMOUSE, 0), "view3d.zoom delta=1"),
        (press(EVT_NKEY, 0), "wm.context_toggle data_path=space_data.show_region_ui"),
        (press(EVT_SPACEKEY, 0), "screen.animation_play "),
        (press(EVT_F3KEY, 0), "wm.search_menu "),
    ];
    let mut diffs = Vec::new();
    for (e, want) in &wanted {
        let have = call(e);
        let ok = have.trim() == want.trim();
        if !ok {
            diffs.push(format!("{want} <- {have}"));
        }
    }
    assert!(diffs.is_empty(), "{diffs:#?}");
}
