// SPDX-FileCopyrightText: 2009-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! The default key configuration: Blender's own `blender_default.py` run by our interpreter, its
//! items made into [`KeyMap`]s as Blender's script loader makes them.
//!
//! Ported from scripts/presets/keyconfig/Blender.py (`load`: the preferences given to
//! `Params`), scripts/modules/bl_keymap_utils/io.py (`keyconfig_init_from_data`,
//! `keymap_init_from_data`) and makesrna/intern/rna_wm_api.cc (`rna_KeyMap_item_new`,
//! `rna_KeyMap_item_new_modal`, `rna_keymap_new`) (v5.3.1).

use crate::{bundled, modules};
use python::{Interp, Value};
use rna::{BlenderRna, PropertyKind};
use std::rc::Rc;
use std::sync::Mutex;
use windowmanager::event_types::*;
use windowmanager::keymap::{
    KMI_INACTIVE, KMI_REPEAT_IGNORE, KeyConfig, KeyMap, KeyMapItem, KeyMapItemParams, KmiValue, ModalItem,
    modifier_flag_from_args,
};

/// The key configuration's preferences (`Prefs` of `Blender.py`), with their defaults.
#[derive(Clone, Debug)]
pub struct KeyConfigPrefs {
    pub select_mouse: &'static str,
    pub spacebar_action: &'static str,
    pub tool_key_mode: &'static str,
    pub rmb_action: &'static str,
    pub use_region_toggle_pie: bool,
    pub use_alt_click_leader: bool,
    pub use_alt_tool: bool,
    pub use_alt_cursor: bool,
    pub use_select_all_toggle: bool,
    pub gizmo_action: &'static str,
    pub use_v3d_tab_menu: bool,
    pub use_v3d_shade_ex_pie: bool,
    pub v3d_tilde_action: &'static str,
    pub v3d_mmb_action: &'static str,
    pub v3d_alt_mmb_drag_action: &'static str,
    pub use_pie_click_drag: bool,
    pub use_file_single_click: bool,
    pub use_alt_navigation: bool,
    /// From the preferences' input settings.
    pub use_mouse_emulate_3_button: bool,
}

impl Default for KeyConfigPrefs {
    fn default() -> Self {
        KeyConfigPrefs {
            select_mouse: "LEFT",
            spacebar_action: "PLAY",
            tool_key_mode: "IMMEDIATE",
            rmb_action: "CONTEXT_MENU",
            use_region_toggle_pie: false,
            use_alt_click_leader: false,
            use_alt_tool: false,
            use_alt_cursor: false,
            use_select_all_toggle: false,
            gizmo_action: "DRAG",
            use_v3d_tab_menu: false,
            use_v3d_shade_ex_pie: false,
            v3d_tilde_action: "VIEW",
            v3d_mmb_action: "ORBIT",
            v3d_alt_mmb_drag_action: "RELATIVE",
            use_pie_click_drag: false,
            use_file_single_click: false,
            use_alt_navigation: true,
            use_mouse_emulate_3_button: false,
        }
    }
}

/// `load()` of `Blender.py`: the arguments of `blender_default.Params`.
fn params_kwargs(p: &KeyConfigPrefs) -> Vec<(Text, Value)> {
    let is_select_left = p.select_mouse == "LEFT";
    let word = |s: &str| Value::Str(Text::from(s));
    let b = Value::Bool;
    let pairs = [
        ("select_mouse", word(p.select_mouse)),
        ("use_mouse_emulate_3_button", b(p.use_mouse_emulate_3_button)),
        ("spacebar_action", word(p.spacebar_action)),
        ("use_key_activate_tools", b(p.tool_key_mode == "TOOL")),
        ("use_region_toggle_pie", b(p.use_region_toggle_pie)),
        ("v3d_tilde_action", word(p.v3d_tilde_action)),
        ("use_v3d_mmb_pan", b(p.v3d_mmb_action == "PAN")),
        ("v3d_alt_mmb_drag_action", word(p.v3d_alt_mmb_drag_action)),
        ("use_select_all_toggle", b(p.use_select_all_toggle)),
        ("use_v3d_tab_menu", b(p.use_v3d_tab_menu)),
        ("use_v3d_shade_ex_pie", b(p.use_v3d_shade_ex_pie)),
        ("use_gizmo_drag", b(is_select_left && p.gizmo_action == "DRAG")),
        ("use_fallback_tool", b(true)),
        ("use_fallback_tool_select_handled", b(!is_select_left && p.rmb_action != "FALLBACK_TOOL")),
        (
            "use_alt_tool_or_cursor",
            b(!p.use_mouse_emulate_3_button && if is_select_left { p.use_alt_tool } else { p.use_alt_cursor }),
        ),
        ("use_alt_click_leader", b(p.use_alt_click_leader)),
        ("use_pie_click_drag", b(p.use_pie_click_drag)),
        ("use_file_single_click", b(p.use_file_single_click)),
        ("use_alt_navigation", b(p.use_alt_navigation)),
    ];
    pairs.into_iter().map(|(k, v)| (Text::from(k), v)).collect()
}

/// An enum identifier's value by the RNA property that lists it (`type` of `KeyMapItem` etc.).
#[must_use]
pub fn enum_value(brna: &BlenderRna, srna: &str, prop: &str, identifier: &str) -> Option<i32> {
    let prop = brna.struct_find_property(brna.struct_find(srna)?, prop)?;
    let PropertyKind::Enum(k) = &brna.prop(prop).kind else { return None };
    let items = k.items();
    items.get(rna::enum_from_identifier(items, identifier)?).map(|i| i.value)
}

/// An enum value's identifier, the other way round.
#[must_use]
pub fn enum_identifier(brna: &BlenderRna, srna: &str, prop: &str, value: i32) -> Option<String> {
    let prop = brna.struct_find_property(brna.struct_find(srna)?, prop)?;
    let PropertyKind::Enum(k) = &brna.prop(prop).kind else { return None };
    let items = k.items();
    items.get(rna::enum_from_value(items, value)?).map(|i| i.identifier.to_string())
}

type Text = Rc<str>;

fn err(text: String) -> String {
    format!("key configuration: {text}")
}

/// The items of a Python dict, with string keys.
fn dict_pairs(v: &Value) -> Vec<(String, Value)> {
    match v {
        Value::Dict(d) => d.borrow().iter().filter_map(|(k, v)| Some((k.as_str()?.to_owned(), v.clone()))).collect(),
        _ => Vec::new(),
    }
}

/// An item's property value (`_init_properties_from_data`: a list is a pointer property's own
/// properties; tuples and sets are values).
fn kmi_value(py: &mut Interp, v: &Value) -> Result<KmiValue, String> {
    Ok(match v {
        Value::Bool(b) => KmiValue::Bool(*b),
        Value::Int(i) => KmiValue::Int(*i),
        Value::Float(f) => KmiValue::Float(*f),
        Value::Str(s) => KmiValue::Str(s.to_string()),
        Value::List(_) => KmiValue::Group(properties(py, v)?),
        Value::Tuple(_) | Value::Set(_) => {
            let items = py.iterate(v).map_err(|e| err(e.to_string()))?;
            KmiValue::List(items.iter().map(|i| kmi_value(py, i)).collect::<Result<_, _>>()?)
        }
        other => return Err(err(format!("a property value of type {}", other.type_name()))),
    })
}

fn properties(py: &mut Interp, list: &Value) -> Result<Vec<(String, KmiValue)>, String> {
    let mut out = Vec::new();
    for pair in py.iterate(list).map_err(|e| err(e.to_string()))? {
        let two = py.iterate(&pair).map_err(|e| err(e.to_string()))?;
        let (Some(name), Some(value)) = (two.first().and_then(Value::as_str), two.get(1)) else {
            return Err(err("a property that isn't a pair of name and value".into()));
        };
        out.push((name.to_owned(), kmi_value(py, value)?));
    }
    Ok(out)
}

/// Modal key maps already reported as having no list of items here (each is said once).
static NO_MODAL_ITEMS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The `modal_items` the operator's own code gives `WM_modalkeymap_ensure` for this map, from the
/// table in `editors`. A map without a table is said so, once: its items keep their identifier
/// (`propvalue_str`) and get no number.
fn modal_items_of(name: &str) -> Option<&'static [ModalItem]> {
    let items = editors::modal_keymaps::modal_items(name);
    if items.is_none()
        && let Ok(mut said) = NO_MODAL_ITEMS.lock()
        && !said.iter().any(|n| n == name)
    {
        log::warn!("not ported: modal items of '{name}'");
        said.push(name.to_owned());
    }
    items
}

/// `rna_KeyMap_item_new` / `rna_KeyMap_item_new_modal` with the script's arguments, for an item
/// of `km` (modal when `km` is).
fn new_item(
    brna: &BlenderRna,
    head: &str,
    km: &KeyMap,
    args: &[(String, Value)],
) -> Result<(KeyMapItem, bool), String> {
    let modal = km.is_modal();
    let get = |name: &str| args.iter().find(|a| a.0 == name).map(|a| &a.1);
    let ident = |name: &str, prop: &str, default: i32| -> Result<i32, String> {
        match get(name).and_then(Value::as_str) {
            Some(w) => enum_value(brna, "KeyMapItem", prop, w).ok_or_else(|| err(format!("{name} '{w}' for {head}"))),
            None => Ok(default),
        }
    };
    let flag =
        |name: &str| get(name).is_some_and(|v| matches!(v, Value::Bool(true)) || v.as_int().is_some_and(|i| i != 0));
    let modifier = |name: &str| -> i16 {
        match get(name) {
            Some(Value::Bool(b)) => i16::from(*b),
            Some(v) => v.as_int().and_then(|i| i16::try_from(i).ok()).unwrap_or(0),
            None => KM_NOTHING,
        }
    };
    let to16 = |v: i32| i16::try_from(v).unwrap_or(0);
    let params = KeyMapItemParams {
        kind: to16(ident("type", "type", 0)?),
        value: to16(ident("value", "value", 0)?),
        modifier: modifier_flag_from_args(
            flag("any"),
            modifier("shift"),
            modifier("ctrl"),
            modifier("alt"),
            modifier("oskey"),
            modifier("hyper"),
        ),
        keymodifier: to16(ident("key_modifier", "key_modifier", 0)?),
        direction: i8::try_from(ident("direction", "direction", i32::from(KM_ANY))?).unwrap_or(-1),
    };
    let mut kmi = KeyMapItem::new(if modal { "" } else { head }, &params);
    if modal {
        if km.modal_items.is_none() {
            // Not initialized yet: `WM_modalkeymap_add_item_str` keeps the name for a later lookup.
            kmi.propvalue_str = head.to_owned();
        } else if let Some(value) = km.modal_value_from_id(head) {
            // `WM_modalkeymap_add_item`: the number, and no name.
            kmi.propvalue = value;
        } else {
            log::warn!("Property value not in enumeration: '{head}' of modal key map '{}'", km.idname);
        }
    }
    if !flag("repeat") {
        kmi.flag |= KMI_REPEAT_IGNORE;
    }
    Ok((kmi, flag("head")))
}

/// `keyconfig_init_from_data` for the data `generate_keymaps` gave.
fn keyconfig_from_data(py: &mut Interp, brna: &BlenderRna, data: &Value) -> Result<KeyConfig, String> {
    let mut kc = KeyConfig { idname: "Blender".into(), keymaps: Vec::new() };
    for entry in py.iterate(data).map_err(|e| err(e.to_string()))? {
        let parts = py.iterate(&entry).map_err(|e| err(e.to_string()))?;
        let (Some(name), Some(args), Some(content)) =
            (parts.first().and_then(Value::as_str), parts.get(1), parts.get(2))
        else {
            return Err(err("a key map that isn't (name, arguments, content)".into()));
        };
        let args = dict_pairs(args);
        let word = |k: &str| args.iter().find(|a| a.0 == k).and_then(|a| a.1.as_str()).unwrap_or("");
        let space = enum_value(brna, "KeyMap", "space_type", word("space_type")).unwrap_or(0);
        let region = enum_value(brna, "KeyMap", "region_type", word("region_type")).unwrap_or(0);
        let modal = args.iter().any(|a| a.0 == "modal" && matches!(a.1, Value::Bool(true)));
        // `rna_keymap_new`: a modal key map is `WM_modalkeymap_ensure`d, in no editor in particular.
        let km = if modal {
            kc.modalkeymap_ensure(name, modal_items_of(name), None)
        } else {
            kc.keymaps.push(KeyMap {
                idname: name.to_owned(),
                spaceid: i16::try_from(space).unwrap_or(0),
                regionid: i16::try_from(region).unwrap_or(0),
                ..KeyMap::default()
            });
            kc.keymaps.last_mut()
        };
        let Some(km) = km else { return Err(err(format!("no key map '{name}'"))) };
        let items = dict_pairs(content).into_iter().find(|c| c.0 == "items").map(|c| c.1).unwrap_or(Value::None);
        for item in py.iterate(&items).map_err(|e| err(e.to_string()))? {
            let three = py.iterate(&item).map_err(|e| err(e.to_string()))?;
            let (Some(head), Some(kmi_args)) = (three.first().and_then(Value::as_str), three.get(1)) else {
                return Err(err(format!("an item of '{name}' that isn't (operator, arguments, data)")));
            };
            let (mut kmi, at_head) = new_item(brna, head, km, &dict_pairs(kmi_args))?;
            if let Some(kmi_data) = three.get(2).filter(|d| !matches!(d, Value::None)) {
                let data = dict_pairs(kmi_data);
                if data.iter().any(|d| d.0 == "active" && matches!(d.1, Value::Bool(false))) {
                    kmi.flag |= KMI_INACTIVE;
                }
                if let Some(props) = data.iter().find(|d| d.0 == "properties") {
                    kmi.properties = properties(py, &props.1)?;
                }
            }
            km.add_item(kmi);
            if at_head && let Some(last) = km.items.pop() {
                km.items.insert(0, last);
            }
        }
    }
    Ok(kc)
}

/// The default key configuration ("Blender") for these preferences: `blender_default.py`'s
/// `generate_keymaps` run and its items made into key maps.
pub fn default_keyconfig(brna: &BlenderRna, prefs: &KeyConfigPrefs) -> Result<KeyConfig, String> {
    let mut py = Interp::new(Box::new(bundled::find));
    modules::standard(&mut py);
    let module = py.import("blender_default").map_err(|e| err(e.to_string()))?;
    let params_class = py.attribute(&module, &Text::from("Params")).map_err(|e| err(e.to_string()))?;
    let params = py.call(&params_class, &[], &params_kwargs(prefs)).map_err(|e| err(e.to_string()))?;
    let generate = py.attribute(&module, &Text::from("generate_keymaps")).map_err(|e| err(e.to_string()))?;
    let data = py.call(&generate, &[params], &[]).map_err(|e| err(e.to_string()))?;
    keyconfig_from_data(&mut py, brna, &data)
}
