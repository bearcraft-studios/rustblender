// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Items made of several buttons: the editor's type in its header, data-blocks to choose, rename
//! and share, panels inside panels, the box of a list.
//!
//! Ported from editors/interface/templates/interface_template_id.cc, interface_template_list.cc,
//! interface_template_search.cc, `ED_area_header_switchbutton` of editors/screen/area.cc and
//! `Layout::panel_prop` of editors/interface/interface_layout.cc (v5.3.1).

use super::button::{ButtonType, Extra, block_flag, draw, flag};
use super::items::{Items, Link, Operation};
use super::layout::LayoutId;
use super::property::{PropertyUi, WHOLE, rect_at};
use blenfont::Icon;
use rna::{PROP_NEVER_NULL, PROP_NEVER_UNLINK, PointerRna, PropRef};

/// The operators of a data-block's buttons, as Python names them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdButtons {
    pub new: Option<String>,
    pub open: Option<String>,
    pub unlink: Option<String>,
    /// Its own icon instead of its type's.
    pub live: bool,
}

/// `template_header`: the menu of editor types. The area is in the block's builder already.
pub fn header(i: &mut Items<'_, '_>, layout: LayoutId) {
    let Some(area) = i.area.clone() else { return };
    let Ok(Some(prop)) = i.rna.struct_find_property(&area, "ui_type") else {
        return i.problem("Area.ui_type is not there".to_owned());
    };
    let at = i.b.absolute(layout, false);
    i.set_current(at);
    let unit = i.b.ui.unit() as f32;
    let place = rect_at([(0.4 * unit) as i32, 0], [(1.6 * unit) as i32, unit as i32]);
    i.define_property(ButtonType::Menu, Some(""), Icon::NONE, place, Link { ptr: area, prop, index: 0 }, 0);
}

/// `Layout::panel_prop`: a header with its arrow, and a body if it is open.
pub fn panel(i: &mut Items<'_, '_>, layout: LayoutId, name: &str, open: bool) -> Vec<LayoutId> {
    let unit = i.b.ui.unit();
    let header = i.b.panel_header(layout, name);
    let row = i.b.row(header, true);
    i.set_current(row);
    // In pop-overs only panels inside others are moved in.
    let popup = i.b.block.flag & block_flag::LOOP != 0;
    let mut up = Some(layout);
    let mut inside = false;
    while let Some(l) = up.filter(|_| popup && !inside) {
        inside = i.b.is_panel_body(l);
        up = i.b.parent(l);
    }
    if !popup || inside {
        let w = (0.85 * f64::from(unit) - f64::from(i.b.style.panelspace)).round() as i32;
        i.add(ButtonType::Sepr, "", Icon::NONE, rect_at([0; 2], [w, 0]));
    }
    let icon = if open { Icon::DOWNARROW_HLT } else { Icon::RIGHTARROW };
    let w = (f64::from(unit) * 0.9 + f64::from(1.1 * i.b.ui.scale())) as i32;
    let b = i.add(ButtonType::Label, "", icon, rect_at([0; 2], [w, unit]));
    if let Some(b) = i.b.block.buttons.get_mut(b) {
        b.drawflag |= draw::ICON_LEFT;
    }
    let mut out = vec![row];
    if open {
        out.push(i.b.panel_body(layout));
    }
    out
}

/// The users of a data-block that count (`ID_REAL_USERS`).
fn real_users(id: &dna::ID) -> i32 {
    const FAKE_USER: i16 = 1 << 9;
    id.us - i32::from(id.flag & FAKE_USER != 0)
}

/// `template_ID`: the buttons of a pointer to a data-block: to choose another, its name, its
/// users, a new one, one from a file, and none.
pub fn id(
    i: &mut Items<'_, '_>,
    layout: LayoutId,
    ptr: &PointerRna,
    prop: PropRef,
    words: &IdButtons,
    text: Option<&str>,
) {
    let Some(def) = i.ok(i.rna.definition(ptr, prop)) else { return };
    let brna = i.rna.brna;
    let flags = brna.prop(def).flag;
    let Some(to) = i.ok(i.rna.pointer_get(ptr, prop)) else { return };
    let asked = i.ok(i.rna.property_pointer_type(ptr, def)).flatten();
    let Some(type_) = to.type_.or(asked) else { return };
    let editable = i.ok(i.rna.is_editable(ptr, prop)).is_none_or(|e| e.0);
    let block = to.owner_id.and_then(|id| i.ok(i.rna.main().and_then(|m| m.dna::<dna::ID>(id).copied())));
    let from = ptr.owner_id.and_then(|id| i.ok(i.rna.main().and_then(|m| m.dna::<dna::ID>(id).copied())));
    let linked = |id: &Option<dna::ID>| id.as_ref().is_some_and(|id| !id.lib.is_null());
    let locked = linked(&from) || !editable;
    let unit = i.b.ui.unit();
    let small = rect_at([0; 2], [unit; 2]);

    let row = i.b.row(layout, true);
    i.set_current(row);
    i.b.align_begin();
    if let Some(t) = text.filter(|t| !t.is_empty()) {
        i.name_label(row, t, Icon::NONE);
    }
    let disable = |i: &mut Items<'_, '_>, b: usize, off: bool| {
        if let Some(b) = i.b.block.buttons.get_mut(b).filter(|_| off) {
            b.flag |= flag::DISABLED;
        }
    };
    let run = |i: &mut Items<'_, '_>, b: usize, name: Option<&String>| {
        if let (Some(b), Some(name)) = (i.b.block.buttons.get_mut(b), name) {
            b.operation = Some(Box::new(Operation {
                name: name.clone(),
                context: "INVOKE_DEFAULT".into(),
                properties: Vec::new(),
            }));
        }
    };

    // `template_add_button_search_menu`.
    let icon = Icon(brna.srna(type_).icon as u16);
    let b = i.add(ButtonType::Block, "", icon, rect_at([0; 2], [(unit as f32 * 1.6) as i32, unit]));
    if let Some(b) = i.b.block.buttons.get_mut(b) {
        b.link = Some(Box::new(Link { ptr: ptr.clone(), prop, index: 0 }));
    }
    disable(i, b, locked);

    if let Some(id) = &block {
        let alert = id.us <= 0;
        let name = to.type_.and_then(|t| brna.struct_find_property(t, "name"));
        if let Some(name) = name {
            let text = i.ok(i.rna.string_get(&to, name)).unwrap_or_default();
            let fs = i.b.ui.style.widget;
            let w = i.b.ui.string_width(&fs, &text, 1.0) + (unit as f32 * 0.75) as i32;
            let place = rect_at([0; 2], [w.clamp(unit * 4, unit * 16), unit]);
            let link = Link { ptr: to.clone(), prop: PropRef::Rna(name), index: WHOLE };
            if let Some(b) = i.define_property(ButtonType::Text, Some(""), Icon::NONE, place, link, 0)
                && let Some(b) = i.b.block.buttons.get_mut(b)
            {
                b.flag = b.flag & !flag::UNDO | if alert { flag::REDALERT } else { 0 };
                b.tip = Some(brna.srna(type_).description.to_string());
            }
        }
        if !linked(&from) && linked(&block) {
            let b = i.add(ButtonType::But, "", Icon::LIBRARY_DATA_DIRECT, small);
            disable(i, b, false);
        }
        let users = real_users(id);
        if users > 1 {
            let text = users.to_string();
            let w = (text.len() as f32 * 0.2 * unit as f32 + unit as f32) as i32;
            let b = i.add(ButtonType::But, &text, Icon::NONE, rect_at([0; 2], [w, unit]));
            if let Some(b) = i.b.block.buttons.get_mut(b) {
                b.flag |= flag::UNDO;
            }
            let editing = from.as_ref().is_some_and(|f| f.name.starts_with(b"OB"))
                && ptr
                    .owner_id
                    .is_some_and(|o| i.rna.main().and_then(|m| m.dna::<dna::Object>(o)).is_ok_and(|o| o.mode & 1 != 0));
            disable(i, b, locked || editing);
        }
        let code = [id.name[0], id.name[1]];
        if !linked(&block) && !matches!(&code, b"GR" | b"SC" | b"SR" | b"OB" | b"WS") {
            let fake = to.type_.and_then(|t| brna.struct_find_property(t, "use_fake_user"));
            if let Some(p) = fake {
                let link = Link { ptr: to.clone(), prop: PropRef::Rna(p), index: WHOLE };
                i.define_property(ButtonType::IconToggle, Some(""), Icon::FAKE_USER_OFF, small, link, 0);
            }
        }
    }

    let there = block.is_some();
    let wide = |i: &Items<'_, '_>, text: &str, units: i32| {
        if there {
            return unit;
        }
        let fs = i.b.ui.style.widget;
        (i.b.ui.string_width(&fs, text, 1.0) + (unit as f32 * 1.5) as i32).max(unit * units)
    };
    if words.new.is_some() {
        let text = if there { "" } else { "New" };
        let w = wide(i, text, if words.open.is_some() { 3 } else { 6 });
        let icon = if there { Icon::DUPLICATE } else { Icon::ADD };
        let b = i.add(ButtonType::But, text, icon, rect_at([0; 2], [w, unit]));
        run(i, b, words.new.as_ref());
        disable(i, b, locked);
    }
    if words.open.is_some() {
        let text = if there { "" } else { "Open" };
        let w = wide(i, text, if words.new.is_some() { 3 } else { 6 });
        let b = i.add(ButtonType::But, text, Icon::FILEBROWSER, rect_at([0; 2], [w, unit]));
        run(i, b, words.open.as_ref());
        disable(i, b, locked);
    }
    if there && (words.unlink.is_some() || flags & PROP_NEVER_UNLINK == 0) {
        let b = i.add(ButtonType::But, "", Icon::X, small);
        run(i, b, words.unlink.as_ref());
        disable(i, b, locked || words.unlink.is_none() && flags & PROP_NEVER_NULL != 0);
    }
    i.b.align_end();
}

/// `template_ID_tabs`: every data-block of a type as a tab (the workspaces of the top bar). `side`
/// is the edge tabs open to, 0 when they lie along a header.
pub fn id_tabs(
    i: &mut Items<'_, '_>,
    layout: LayoutId,
    ptr: &PointerRna,
    prop: PropRef,
    all: &[PointerRna],
    new: Option<&str>,
    menu: &str,
    side: i32,
) {
    let Some(active) = i.ok(i.rna.pointer_get(ptr, prop)) else { return };
    let row = i.b.row(layout, true);
    i.set_current(row);
    let unit = i.b.ui.unit();
    let h = (f64::from(unit) * 1.1) as i32;
    let fs = i.b.ui.style.widget;
    for one in all {
        let name = i.ok(i.rna.struct_name(one)).flatten().unwrap_or_default();
        let w = i.b.ui.string_width(&fs, &name, 1.0) + unit;
        let b = i.add(ButtonType::Tab, &name, Icon::NONE, rect_at([0; 2], [w, h]));
        let Some(b) = i.b.block.buttons.get_mut(b) else { continue };
        b.drawflag |= side;
        b.extra = Extra::Tab { menu: menu.to_owned() };
        b.drawstr.clone_from(&name);
        if one.data == active.data {
            b.flag |= flag::SELECT;
        }
    }
    if let Some(new) = new {
        let editable = i.ok(i.rna.is_editable(ptr, prop)).is_none_or(|e| e.0);
        let there = !active.is_null();
        let text = if there { "" } else { "New" };
        let w = if there { unit } else { (i.b.ui.string_width(&fs, text, 1.0) + unit * 3 / 2).max(unit * 6) };
        let b = i.add(ButtonType::Tab, text, Icon::ADD, rect_at([0; 2], [w, h]));
        if let Some(b) = i.b.block.buttons.get_mut(b) {
            b.drawflag |= side | draw::ICON_LEFT;
            b.operation = Some(Box::new(Operation {
                name: new.to_owned(),
                context: "INVOKE_DEFAULT".to_owned(),
                properties: Vec::new(),
            }));
            if !editable {
                b.flag |= flag::DISABLED;
            }
        }
    }
}

/// The box of a list and the column its rows go in (the start of `template_uilist_layout_draw`).
pub fn list_box(i: &mut Items<'_, '_>, layout: LayoutId) -> LayoutId {
    let list = i.b.box_of(layout, ButtonType::ListBox);
    let all = i.b.column(list, true);
    let row = i.b.row(all, false);
    i.b.column(row, true)
}

/// A row of a list: its back, and over it the layout for what is in it.
pub fn list_row(i: &mut Items<'_, '_>, column: LayoutId, active: bool) -> LayoutId {
    let unit = i.b.ui.unit();
    let over = i.b.overlap(column);
    let back = i.b.row(over, false);
    i.set_current(back);
    let b = i.add(ButtonType::ListRow, "", Icon::NONE, rect_at([0; 2], [unit * 10, unit]));
    if let Some(b) = i.b.block.buttons.get_mut(b) {
        b.flag |= if active { flag::SELECT } else { 0 };
    }
    i.b.row(over, true)
}
