// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Key maps: which operator an event calls in an editor's region, and what an event means to a
//! running (modal) operator.
//!
//! Ported from windowmanager/intern/wm_keymap.cc (the data: `WM_keymap_add_item`,
//! `keymap_event_set`, `WM_keymap_list_find`) and the matching rules of
//! windowmanager/intern/wm_event_system.cc (`wm_eventmatch`,
//! `wm_eventmatch_modal_keymap_items`) (v5.3.1). The items themselves come from the default key
//! configuration's script, run by the crate `bpy`.

use crate::event::{Event, event_flag};
use crate::event_types::*;

/// `wmKeyMapItem.flag`: the item is switched off.
pub const KMI_INACTIVE: i16 = 1 << 0;
/// `wmKeyMapItem.flag`: key repeats don't trigger it.
pub const KMI_REPEAT_IGNORE: i16 = 1 << 4;
/// `wmKeyMap.flag`: a modal key map (items carry values for a running operator).
pub const KEYMAP_MODAL: i16 = 1 << 0;

/// A value of an operator property an item sets (`IDProperty` of `wmKeyMapItem.properties`).
#[derive(Clone, Debug, PartialEq)]
pub enum KmiValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    /// Strings and enum identifiers.
    Str(String),
    List(Vec<KmiValue>),
    /// A pointer property's own properties (`"properties": [("macro_op", [...])]`).
    Group(Vec<(String, KmiValue)>),
}

/// `wmKeyMapItem`.
#[derive(Clone, Debug, Default)]
pub struct KeyMapItem {
    /// The operator (`OBJECT_OT_select` spelled `object.select`); empty in modal key maps.
    pub idname: String,
    /// The properties set for the operator, in the order the key map gives them.
    pub properties: Vec<(String, KmiValue)>,
    /// Modal key maps: the value given to the operator, by name until the operator's own list
    /// gives it a number (`propvalue_str`).
    pub propvalue_str: String,
    pub propvalue: i32,
    /// The event type (`type`), or [`KM_TEXTINPUT`] / [`KM_ANY`].
    pub kind: EventType,
    pub val: i16,
    /// [`KM_ANY`], [`KM_NOTHING`] or [`KM_MOD_HELD`] each.
    pub shift: i16,
    pub ctrl: i16,
    pub alt: i16,
    pub oskey: i16,
    pub hyper: i16,
    /// A key that must be held as a modifier (0 for none).
    pub keymodifier: EventType,
    pub direction: i8,
    pub flag: i16,
    pub id: i16,
}

/// `KeyMapItem_Params`: an item's event as the key map script gives it.
#[derive(Clone, Copy, Debug, Default)]
pub struct KeyMapItemParams {
    pub kind: EventType,
    pub value: i16,
    /// `KM_SHIFT` etc. held, `KMI_PARAMS_MOD_TO_ANY` of them for "any", or `KM_ANY` for all.
    pub modifier: i16,
    pub keymodifier: EventType,
    pub direction: i8,
}

/// `KMI_PARAMS_MOD_TO_ANY`.
#[must_use]
pub fn kmi_params_mod_to_any(m: u8) -> i16 {
    i16::from(m) << 8
}

/// `keymap_item_modifier_flag_from_args` (makesrna/intern/rna_wm_api.cc): each modifier given
/// as [`KM_MOD_HELD`], [`KM_ANY`] or [`KM_NOTHING`].
#[must_use]
pub fn modifier_flag_from_args(any: bool, shift: i16, ctrl: i16, alt: i16, oskey: i16, hyper: i16) -> i16 {
    if any {
        return KM_ANY;
    }
    let mut modifier = 0;
    for (var, flag) in [(shift, KM_SHIFT), (ctrl, KM_CTRL), (alt, KM_ALT), (oskey, KM_OSKEY), (hyper, KM_HYPER)] {
        if var == KM_MOD_HELD {
            modifier |= i16::from(flag);
        } else if var == KM_ANY {
            modifier |= kmi_params_mod_to_any(flag);
        }
    }
    modifier
}

impl KeyMapItem {
    /// An item for an operator (`idname`), or a modal key map's item when `idname` is empty.
    #[must_use]
    pub fn new(idname: &str, params: &KeyMapItemParams) -> KeyMapItem {
        let mut kmi = KeyMapItem { idname: idname.to_owned(), ..KeyMapItem::default() };
        kmi.event_set(params);
        kmi
    }

    /// `keymap_event_set`.
    pub fn event_set(&mut self, params: &KeyMapItemParams) {
        self.kind = params.kind;
        self.val = params.value;
        self.keymodifier = params.keymodifier;
        self.direction = params.direction;
        if params.modifier == KM_ANY {
            [self.shift, self.ctrl, self.alt, self.oskey, self.hyper] = [KM_ANY; 5];
        } else {
            let held = params.modifier & 0xff;
            let any = (params.modifier >> 8) & 0xff;
            let one = |flag: u8| {
                let flag = i16::from(flag);
                if held & flag != 0 {
                    KM_MOD_HELD
                } else if any & flag != 0 {
                    KM_ANY
                } else {
                    KM_NOTHING
                }
            };
            [self.shift, self.ctrl, self.alt, self.oskey, self.hyper] =
                [one(KM_SHIFT), one(KM_CTRL), one(KM_ALT), one(KM_OSKEY), one(KM_HYPER)];
        }
    }

    /// Whether every modifier may be anything (`kmi.any`).
    #[must_use]
    pub fn any(&self) -> bool {
        [self.shift, self.ctrl, self.alt, self.oskey, self.hyper] == [KM_ANY; 5]
    }

    /// A property the item sets, by name.
    #[must_use]
    pub fn property(&self, name: &str) -> Option<&KmiValue> {
        self.properties.iter().find(|p| p.0 == name).map(|p| &p.1)
    }
}

/// An item of a modal key map's enum list: the parts of `EnumPropertyItem` a modal key map uses
/// (`value`, `identifier`, `name`); the icon and the description are not kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModalItem {
    pub value: i32,
    pub identifier: &'static str,
    pub name: &'static str,
}

/// `wmKeyMap`.
#[derive(Clone, Debug, Default)]
pub struct KeyMap {
    pub idname: String,
    /// `SPACE_*` (`SPACE_EMPTY` for every editor).
    pub spaceid: i16,
    /// `RGN_TYPE_*`.
    pub regionid: i16,
    pub flag: i16,
    pub items: Vec<KeyMapItem>,
    /// The last item's id (`kmi_id`).
    pub kmi_id: i16,
    /// Modal key maps: the values the operator gives its items (`modal_items`); `None` until
    /// `WM_modalkeymap_ensure` is given a list.
    pub modal_items: Option<&'static [ModalItem]>,
}

impl KeyMap {
    /// `WM_keymap_add_item` with the item made by [`KeyMapItem::new`]: it goes at the end, with
    /// the next id.
    pub fn add_item(&mut self, mut kmi: KeyMapItem) {
        self.kmi_id = self.kmi_id.saturating_add(1);
        kmi.id = self.kmi_id;
        self.items.push(kmi);
    }

    /// `RNA_enum_value_from_id` on the map's `modal_items`: the number of an identifier, `None`
    /// when the map has no list or the list doesn't have it.
    #[must_use]
    pub fn modal_value_from_id(&self, identifier: &str) -> Option<i32> {
        self.modal_items?.iter().find(|i| i.identifier == identifier).map(|i| i.value)
    }

    /// `RNA_enum_identifier` on the map's `modal_items` (what `KeyMapItem.propvalue` reads back
    /// as: `rna_KeyMapItem_propvalue_itemf`'s list): the first identifier with that number.
    #[must_use]
    pub fn modal_id_from_value(&self, value: i32) -> Option<&'static str> {
        self.modal_items?.iter().find(|i| i.value == value).map(|i| i.identifier)
    }

    #[must_use]
    pub fn is_modal(&self) -> bool {
        self.flag & KEYMAP_MODAL != 0
    }

    /// `wm_eventmatch_modal_keymap_items` without the operator's own condition (`modalkeymap`'s
    /// `poll_modal_item` is not ported): the first item matching, by its modal value's name.
    #[must_use]
    pub fn modal_match(&self, e: &Event) -> Option<&KeyMapItem> {
        self.items.iter().find(|kmi| eventmatch(e, kmi))
    }
}

/// `wmKeyConfig`: the key maps of a configuration ("Blender" for the default one).
#[derive(Clone, Debug, Default)]
pub struct KeyConfig {
    pub idname: String,
    pub keymaps: Vec<KeyMap>,
}

impl KeyConfig {
    /// `WM_keymap_list_find`: a key map by name, editor and region.
    #[must_use]
    pub fn find(&self, idname: &str, spaceid: i16, regionid: i16) -> Option<&KeyMap> {
        self.keymaps.iter().find(|km| km.idname == idname && km.spaceid == spaceid && km.regionid == regionid)
    }

    /// `WM_modalkeymap_ensure`: the modal key map of this name, made (in the window region of
    /// every editor) when it isn't there. A list given is kept as its `modal_items`; without
    /// one, the map takes the list of the same map in `defaultconf` when that has one. `None`
    /// only if the list of key maps can't be reached, which it always can.
    pub fn modalkeymap_ensure(
        &mut self,
        idname: &str,
        items: Option<&'static [ModalItem]>,
        defaultconf: Option<&KeyConfig>,
    ) -> Option<&mut KeyMap> {
        let at = self.keymaps.iter().position(|km| km.idname == idname && km.spaceid == 0 && km.regionid == 0);
        if at.is_none() {
            self.keymaps.push(KeyMap { idname: idname.to_owned(), ..KeyMap::default() });
        }
        let from_default = defaultconf.and_then(|d| d.find_modal(idname)).and_then(|d| d.modal_items);
        // The map is there now: found, or the one just pushed (the last).
        let km = match at {
            Some(at) => self.keymaps.get_mut(at)?,
            None => self.keymaps.last_mut()?,
        };
        km.flag |= KEYMAP_MODAL;
        if from_default.is_some() {
            km.modal_items = from_default;
        }
        if items.is_some() {
            km.modal_items = items;
        }
        Some(km)
    }

    /// `WM_modalkeymap_find`: a modal key map by name.
    #[must_use]
    pub fn find_modal(&self, idname: &str) -> Option<&KeyMap> {
        self.keymaps.iter().find(|km| km.is_modal() && km.idname == idname)
    }

    /// A key map by name alone (key maps' names are unique in the default configuration).
    #[must_use]
    pub fn named(&self, idname: &str) -> Option<&KeyMap> {
        self.keymaps.iter().find(|km| km.idname == idname)
    }
}

/// `WM_userdef_event_map`: the keys the preferences can swap. Not ported: the preferences'
/// `USER_TRACKPAD_NATURAL` and emulate-numpad mappings (`WM_userdef_event_map` gives the type
/// unchanged for every key the default preferences don't remap).
#[must_use]
pub fn userdef_event_map(kmitype: EventType) -> EventType {
    kmitype
}

/// `wm_eventmatch`: whether an event triggers a key map item.
#[must_use]
pub fn eventmatch(winevent: &Event, kmi: &KeyMapItem) -> bool {
    if kmi.flag & KMI_INACTIVE != 0 {
        return false;
    }
    if winevent.flag & event_flag::IS_REPEAT != 0 && kmi.flag & KMI_REPEAT_IGNORE != 0 {
        return false;
    }
    let kmitype = userdef_event_map(kmi.kind);
    // Text input: a key press that types a character (double clicks don't count).
    if kmitype == KM_TEXTINPUT && winevent.val == KM_PRESS && is_keyboard(winevent.kind) && !winevent.utf8.is_empty() {
        return true;
    }
    if kmitype != KM_ANY {
        if kmitype == TABLET_STYLUS || kmitype == TABLET_ERASER {
            // Not ported: which tablet tool is active (`wmTabletData.active`); a tablet event is
            // a left button press.
            if winevent.kind != LEFTMOUSE || !winevent.is_tablet {
                return false;
            }
        } else if winevent.kind != kmitype {
            return false;
        }
    }
    if kmi.val != KM_ANY && winevent.val != kmi.val {
        return false;
    }
    if kmi.val == KM_PRESS_DRAG && i16::from(kmi.direction) != KM_ANY && kmi.direction != winevent.direction {
        return false;
    }
    // These keys can be the item's type rather than a modifier: then they match either way.
    let held = |flag: u8| if winevent.modifier & flag != 0 { KM_MOD_HELD } else { KM_NOTHING };
    let modifiers = [
        (kmi.shift, KM_SHIFT, [EVT_LEFTSHIFTKEY, EVT_RIGHTSHIFTKEY]),
        (kmi.ctrl, KM_CTRL, [EVT_LEFTCTRLKEY, EVT_RIGHTCTRLKEY]),
        (kmi.alt, KM_ALT, [EVT_LEFTALTKEY, EVT_RIGHTALTKEY]),
        (kmi.oskey, KM_OSKEY, [EVT_OSKEY, EVT_OSKEY]),
        (kmi.hyper, KM_HYPER, [EVT_HYPER, EVT_HYPER]),
    ];
    for (want, flag, keys) in modifiers {
        if want != KM_ANY && held(flag) != want && !keys.contains(&winevent.kind) {
            return false;
        }
    }
    // Only items with a key modifier check it (needed for overlapping key presses).
    if kmi.keymodifier != 0 && winevent.keymodifier != kmi.keymodifier {
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    const ITEMS: &[ModalItem] = &[
        ModalItem { value: 1, identifier: "CANCEL", name: "Cancel" },
        ModalItem { value: 3, identifier: "CONFIRM", name: "Confirm" },
        ModalItem { value: 3, identifier: "ACCEPT", name: "Accept" },
    ];

    #[test]
    fn modal_keymap_ensure_keeps_the_list_it_is_given() {
        let mut kc = KeyConfig::default();
        let km = kc.modalkeymap_ensure("Test Modal", Some(ITEMS), None);
        assert!(km.is_some_and(|km| km.is_modal() && km.modal_items.is_some()));
        // A second call finds the map and keeps its list.
        let again = kc.modalkeymap_ensure("Test Modal", None, None);
        assert!(again.is_some_and(|km| km.modal_items == Some(ITEMS)));
        assert_eq!(kc.keymaps.len(), 1);
    }

    #[test]
    fn modal_keymap_ensure_takes_the_default_configurations_list() {
        let mut default = KeyConfig::default();
        default.modalkeymap_ensure("Test Modal", Some(ITEMS), None);
        let mut user = KeyConfig::default();
        let km = user.modalkeymap_ensure("Test Modal", None, Some(&default));
        assert!(km.is_some_and(|km| km.modal_items == Some(ITEMS)));
        let mut empty = KeyConfig::default();
        let km = empty.modalkeymap_ensure("Test Modal", None, None);
        assert!(km.is_some_and(|km| km.modal_items.is_none()));
    }

    #[test]
    fn modal_item_lookups_go_by_the_first_match() {
        let km = KeyMap { modal_items: Some(ITEMS), ..KeyMap::default() };
        assert_eq!(km.modal_value_from_id("CONFIRM"), Some(3));
        assert_eq!(km.modal_value_from_id("NOPE"), None);
        // Two identifiers with one number read back as the first, as Blender's enum lookup does.
        assert_eq!(km.modal_id_from_value(3), Some("CONFIRM"));
        assert_eq!(km.modal_id_from_value(9), None);
        assert_eq!(KeyMap::default().modal_value_from_id("CANCEL"), None);
    }
}
