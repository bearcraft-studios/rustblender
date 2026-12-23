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

use super::button::{ButtonType, Emboss, Extra, block_flag, draw, flag};
use super::items::{Items, Link, Operation, Separator, item};
use super::layout::LayoutId;
use super::property::{PropertyUi, WHOLE, rect_at};
use super::view2d::scroll_width;
use blenfont::Icon;
use rna::{Data, DataPtr, PROP_NEVER_NULL, PROP_NEVER_UNLINK, PointerRna, PropRef};

/// The operators of a data-block's buttons, as Python names them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdButtons {
    pub new: Option<String>,
    pub open: Option<String>,
    pub unlink: Option<String>,
    /// Which of the three can't run now (`button_context_poll_operator`).
    pub off: [bool; 3],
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
            // The scene of a window has a pin in its name's button.
            let pin = (id.name.starts_with(b"SC") && ptr.type_ == brna.struct_find("Window")).then(|| pin_icon(i, ptr));
            let w = w.clamp(unit * 4, unit * 16) + if pin.is_some() { unit } else { 0 };
            let place = rect_at([0; 2], [w, unit]);
            let link = Link { ptr: to.clone(), prop: PropRef::Rna(name), index: WHOLE };
            if let Some(b) = i.define_property(ButtonType::Text, Some(""), Icon::NONE, place, link, 0)
                && let Some(b) = i.b.block.buttons.get_mut(b)
            {
                b.flag = b.flag & !flag::UNDO | if alert { flag::REDALERT } else { 0 };
                b.tip = Some(brna.srna(type_).description.to_string());
                if let Some(icon) = pin {
                    b.extra_icons.push(super::button::ExtraIcon { icon, highlighted: false, disabled: false });
                }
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
        disable(i, b, locked || words.off[0]);
    }
    if words.open.is_some() {
        let text = if there { "" } else { "Open" };
        let w = wide(i, text, if words.new.is_some() { 3 } else { 6 });
        let b = i.add(ButtonType::But, text, Icon::FILEBROWSER, rect_at([0; 2], [w, unit]));
        run(i, b, words.open.as_ref());
        disable(i, b, locked || words.off[1]);
    }
    if there && (words.unlink.is_some() || flags & PROP_NEVER_UNLINK == 0) {
        let b = i.add(ButtonType::But, "", Icon::X, small);
        run(i, b, words.unlink.as_ref());
        disable(i, b, locked || words.off[2] || words.unlink.is_none() && flags & PROP_NEVER_NULL != 0);
    }
    i.b.align_end();
}

/// The pin of a window's scene: whether its workspace keeps it
/// (`template_id_workspace_pin_extra_icon`).
fn pin_icon(i: &Items<'_, '_>, window: &PointerRna) -> Icon {
    const USE_PIN_SCENE: i32 = 1 << 2;
    let find = || {
        let main = i.rna.main().ok()?;
        let Data::Dna(at) = window.data else { return None };
        let hook = main.find(at, main.dna::<dna::wmWindow>(at).ok()?.workspace_hook)?;
        let workspace = main.find(hook, main.dna::<dna::WorkSpaceInstanceHook>(hook).ok()?.active)?;
        Some(main.dna::<dna::WorkSpace>(workspace).ok()?.flags & USE_PIN_SCENE != 0)
    };
    if find().unwrap_or(false) { Icon::PINNED } else { Icon::UNPINNED }
}

/// `template_search`: a pointer to something that isn't a data-block: to choose another, its name,
/// a new one and none.
pub fn search(
    i: &mut Items<'_, '_>,
    layout: LayoutId,
    ptr: &PointerRna,
    prop: PropRef,
    [new, unlink]: [(Option<&str>, bool); 2],
    text: Option<&str>,
) {
    let Some(def) = i.ok(i.rna.definition(ptr, prop)) else { return };
    let brna = i.rna.brna;
    let Some(to) = i.ok(i.rna.pointer_get(ptr, prop)) else { return };
    let asked = i.ok(i.rna.property_pointer_type(ptr, def)).flatten();
    let there = !to.is_null();
    // Only what is there has its right type.
    let Some(type_) = to.type_.filter(|_| there).or(asked) else { return };
    let editable = i.ok(i.rna.is_editable(ptr, prop)).is_none_or(|e| e.0);
    let is_slot = *brna.srna(type_).identifier == *"ActionSlot";
    let unit = i.b.ui.unit();

    let row = i.b.row(layout, true);
    i.set_current(row);
    i.b.align_begin();
    let decorators = text.filter(|t| !t.is_empty()).and_then(|t| i.name_label(row, t, Icon::NONE));

    let icon = Icon(brna.srna(type_).icon as u16);
    let b = i.add(ButtonType::Block, "", icon, rect_at([0; 2], [(unit as f32 * 1.6) as i32, unit]));
    if let Some(b) = i.b.block.buttons.get_mut(b) {
        b.link = Some(Box::new(Link { ptr: ptr.clone(), prop, index: 0 }));
        if !editable {
            b.flag |= flag::DISABLED;
        }
    }
    if there {
        let name =
            if is_slot { brna.struct_find_property(type_, "name_display") } else { brna.srna(type_).nameproperty };
        if let Some(name) = name {
            let mut icon = Icon::NONE;
            if is_slot && let Some(p) = brna.struct_find_property(type_, "target_id_type_icon") {
                icon = Icon(i.ok(i.rna.int_get(&to, p)).unwrap_or(0) as u16);
            }
            let text = i.ok(i.rna.string_get(&to, name)).unwrap_or_default();
            let fs = i.b.ui.style.widget;
            let w = i.b.ui.string_width(&fs, &text, 1.0) + (unit as f32 * 0.75) as i32;
            let more = if icon == Icon::NONE { 0 } else { (18.0 * i.b.ui.scale()) as i32 };
            let place = rect_at([0; 2], [w.clamp(unit * 4, unit * 16) + more, unit]);
            let link = Link { ptr: to.clone(), prop: PropRef::Rna(name), index: 0 };
            i.define_property(ButtonType::Text, Some(""), icon, place, link, 0);
        }
    }
    // `template_search_add_button_operator`; one that can't be used is only drawn so.
    let mut run = |(name, off): (Option<&str>, bool), icon: Icon, text: &str, context: &str| {
        let Some(name) = name else { return };
        let w = if text.is_empty() {
            unit
        } else {
            let fs = i.b.ui.style.widget;
            (i.b.ui.string_width(&fs, text, 1.0) + (unit as f32 * 1.5) as i32).max(unit * 5)
        };
        let b = i.add(ButtonType::But, text, icon, rect_at([0; 2], [w, unit]));
        if let Some(b) = i.b.block.buttons.get_mut(b) {
            b.operation = Some(Box::new(Operation {
                name: name.to_owned(),
                context: context.to_owned(),
                properties: Vec::new(),
            }));
            b.flag |= if off { flag::DISABLED } else { 0 };
        }
    };
    if is_slot && !there {
        run(new, Icon::ADD, "New", "INVOKE_DEFAULT");
    } else {
        run(new, Icon::DUPLICATE, "", "INVOKE_DEFAULT");
        run(unlink, Icon::X, "", "INVOKE_REGION_WIN");
    }
    i.b.align_end();
    if let Some(d) = decorators {
        i.decorator(d, None);
    }
}

/// `eUserpref_StatusBar_Flag`.
mod statusbar {
    pub const SHOW_VERSION: u8 = 1 << 3;
    pub const SHOW_EXTENSIONS_UPDATES: u8 = 1 << 5;
}

/// `uiTemplateStatusInfo`. `online` says whether the program may use the internet. Statistics, the
/// scene's duration and the memory are off in the factory settings and wait for their texts.
pub fn status_info(i: &mut Items<'_, '_>, layout: LayoutId, version: &str, online: bool) {
    let row = i.b.row(layout, true);
    let flags = i.b.ui.user.statusbar_flag;
    let shown = |f: u8| flags & f != 0;
    let mut before = false;
    if flags & !(statusbar::SHOW_VERSION | statusbar::SHOW_EXTENSIONS_UPDATES) != 0 {
        i.problem("UILayout.template_status_info(): statistics are not ported yet".to_owned());
    }
    if shown(statusbar::SHOW_EXTENSIONS_UPDATES) && !online {
        let emboss = i.b.own_emboss(row);
        i.b.set_emboss(row, super::button::Emboss::None);
        let operation = Operation {
            name: "extensions.userpref_show_online".into(),
            context: "INVOKE_DEFAULT".into(),
            properties: Vec::new(),
        };
        let about = super::items::OperatorText { name: "", description: "", applies: true };
        i.operator(row, operation, about, Some(""), Icon::INTERNET_OFFLINE, 0);
        i.separator(row, 1.0, Separator::Auto);
        i.b.set_emboss(row, emboss);
        before = true;
    }
    if shown(statusbar::SHOW_VERSION) {
        if before {
            i.separator(row, -0.5, Separator::Auto);
            i.label(row, "|", Icon::NONE);
            i.separator(row, -0.5, Separator::Auto);
        }
        i.label(row, version, Icon::NONE);
    }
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

/// `Layout::list_box` with the layouts inside it (`template_uilist_layout_draw`): for the rows, for the rows
/// with the scroll bar beside them, and for all. `active`: the property the rows choose.
pub fn list_box(i: &mut Items<'_, '_>, layout: LayoutId, list: DataPtr, active: Link) -> Vec<LayoutId> {
    let first = i.b.block.buttons.len();
    let around = i.b.box_of(layout, ButtonType::ListBox);
    if let Some(b) = i.b.block.buttons.get_mut(first) {
        b.list = Some(list);
        b.link = Some(Box::new(active));
    }
    let all = i.b.column(around, true);
    let row = i.b.row(all, false);
    let rows = i.b.column(row, true);
    vec![rows, row, all]
}

/// `uiLayoutListItemAddPadding`.
pub fn list_item_padding(i: &mut Items<'_, '_>, row: LayoutId) {
    let width = (5.0 * i.b.ui.scale()) as i32;
    let sub = i.b.row(row, true);
    i.b.set_fixed_size(sub, true);
    i.set_current(sub);
    i.add(ButtonType::Sepr, "", Icon::NONE, rect_at([0; 2], [width, 0]));
    i.set_current(row);
}

/// A row of a list: its back, which makes the item `index` the active one, and over it the layout for what is
/// in it; that layout's own row for [`list_row_end`].
pub fn list_row(
    i: &mut Items<'_, '_>,
    column: LayoutId,
    is_active: bool,
    index: i32,
    active: Option<Link>,
) -> Vec<LayoutId> {
    let unit = i.b.ui.unit();
    i.b.block.flag |= block_flag::LIST_ITEM;
    let over = i.b.overlap(column);
    let back = i.b.row(over, false);
    i.set_current(back);
    let b = i.add(ButtonType::ListRow, "", Icon::NONE, rect_at([0; 2], [unit * 10, unit]));
    if let Some(b) = i.b.block.buttons.get_mut(b) {
        b.flag |= if is_active { flag::SELECT } else { 0 };
        b.hardmax = index as f32;
        b.link = active.map(Box::new);
    }
    let row = i.b.row(over, true);
    list_item_padding(i, row);
    vec![i.b.row(row, false), row]
}

/// What follows once an item was drawn.
pub fn list_row_end(i: &mut Items<'_, '_>, row: LayoutId, is_active: bool) {
    if is_active {
        // `layout_list_set_labels_active`
        let all = i.b.block.buttons.iter_mut().rev().take_while(|b| b.kind != ButtonType::ListRow);
        for b in all.filter(|b| b.flag & flag::LIST_ITEM != 0) {
            b.flag |= flag::SELECT;
        }
    }
    list_item_padding(i, row);
    i.b.block.flag &= !block_flag::LIST_ITEM;
}

/// The bar beside `rows` rows of `len` items.
pub fn list_scroll(i: &mut Items<'_, '_>, row: LayoutId, list: DataPtr, [at, rows, len]: [i32; 3]) {
    let size = [scroll_width(i.b.ui.user) as i32, i.b.ui.unit() * rows];
    let column = i.b.column(row, false);
    i.set_current(column);
    let b = i.add(ButtonType::Scroll, "", Icon::NONE, rect_at([0; 2], size));
    if let Some(b) = i.b.block.buttons.get_mut(b) {
        b.value = f64::from(at);
        (b.hardmin, b.hardmax) = (0.0, (len - rows) as f32);
        (b.softmin, b.softmax) = (b.hardmin, b.hardmax);
        b.list = Some(list);
        b.extra = Extra::Scroll { visual_height: rows as f32 };
    }
}

/// What is under the rows: the arrow that shows the filter's row, and the grip. The layout for the filter,
/// if it is shown.
pub fn list_bottom(i: &mut Items<'_, '_>, all: LayoutId, list: DataPtr, ptr: &PointerRna) -> Option<LayoutId> {
    let unit = i.b.ui.unit();
    let half = (unit as f32 * 0.5) as i32;
    let show = i.rna.struct_find_property(ptr, "use_filter_show").ok().flatten();
    let is_shown = show.is_some_and(|p| i.rna.boolean_get(ptr, p).unwrap_or(false));
    let row = i.b.row(all, true);
    i.set_current(row);
    let emboss = std::mem::replace(&mut i.b.block.emboss, Emboss::None);
    let icon = if is_shown { Icon::DISCLOSURE_TRI_DOWN } else { Icon::DISCLOSURE_TRI_RIGHT };
    let b = i.add(ButtonType::Toggle, "", icon, rect_at([0; 2], [unit, half]));
    if let Some(b) = i.b.block.buttons.get_mut(b) {
        b.flag |= if is_shown { flag::SELECT } else { 0 };
        b.link = show.map(|prop| Box::new(Link { ptr: ptr.clone(), prop, index: WHOLE }));
        b.tip = Some(if is_shown { "Hide filtering options" } else { "Show filtering options" }.to_owned());
    }
    let b = i.add(ButtonType::Grip, "", Icon::GRIP, rect_at([0; 2], [unit * 10, half]));
    if let Some(b) = i.b.block.buttons.get_mut(b) {
        b.list = Some(list);
    }
    i.b.block.emboss = Emboss::Emboss;
    let column = is_shown.then(|| {
        let column = i.b.column(all, false);
        i.set_current(column);
        i.add(ButtonType::Sepr, "", Icon::NONE, rect_at([0; 2], [unit, (unit as f32 * 0.05) as i32]));
        column
    });
    i.b.block.emboss = emboss;
    i.set_current(all);
    column
}

/// `uilist_draw_filter_default`.
pub fn list_filter(i: &mut Items<'_, '_>, layout: LayoutId, ptr: &PointerRna) {
    let sort = |name| {
        let p = i.rna.struct_find_property(ptr, name).ok().flatten();
        p.is_some_and(|p| i.rna.boolean_get(ptr, p).unwrap_or(false))
    };
    let (reverse, locked) = (sort("use_filter_sort_reverse"), sort("use_filter_sort_lock"));
    let row = i.b.row(layout, false);
    let switch = item::TOGGLE | item::ICON_ONLY;
    let property = |i: &mut Items<'_, '_>, at, name, flags, icon, placeholder| {
        if let Ok(Some(prop)) = i.rna.struct_find_property(ptr, name) {
            let link = Link { ptr: ptr.clone(), prop, index: WHOLE };
            i.property(at, &link, 0, flags, Some(""), icon, placeholder);
        }
    };
    let sub = i.b.row(row, true);
    property(i, sub, "filter_name", 0, Icon::VIEWZOOM, Some("Search"));
    property(i, sub, "use_filter_invert", switch, Icon::ARROW_LEFTRIGHT, None);
    if !locked {
        let sub = i.b.row(row, true);
        property(i, sub, "use_filter_sort_alpha", switch, Icon::NONE, None);
        let icon = if reverse { Icon::SORT_DESC } else { Icon::SORT_ASC };
        property(i, sub, "use_filter_sort_reverse", switch, icon, None);
    }
}

/// The number at the end of a list of one row (`UILST_LAYOUT_COMPACT`): the active item's.
pub fn list_number(i: &mut Items<'_, '_>, row: LayoutId, active: Option<Link>, items: i32) {
    let unit = i.b.ui.unit();
    i.set_current(row);
    let b = i.add(ButtonType::Num, &format!("{items} :"), Icon::NONE, rect_at([0; 2], [unit * 5, unit]));
    let value = active.as_ref().and_then(|l| super::property::button_value_get(i.rna, l).ok()).unwrap_or(0.0);
    if let Some(b) = i.b.block.buttons.get_mut(b) {
        b.value = value;
        b.drawstr = format!("{} {}", b.str.trim_end(), value as i32);
        b.link = active.map(Box::new);
        b.flag |= if items == 0 { flag::DISABLED } else { 0 };
    }
}
