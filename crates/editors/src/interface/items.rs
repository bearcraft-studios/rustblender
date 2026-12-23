// SPDX-FileCopyrightText: 2009 Blender Authors. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! What scripts and editors put into layouts: properties, operators, menus, labels, separators.
//!
//! Ported from the items of editors/interface/interface_layout.cc (v5.3.1). Which menus, panels
//! and operators there are, and whether they apply now, is asked before: an item is given what it
//! needs to show.

use super::button::{ButtonType, Emboss, Extra, block_flag, direction, draw, flag};
use super::layout::{Builder, LayoutAlign, LayoutId, LayoutType, Pad};
use super::property::{PropertyUi, WHOLE, Want, array_letter, can_be_cleared, rect_at};
use super::style::Align;
use super::tree_view::ViewState;
use blenfont::Icon;
use dna::{UnitSettings, rctf};
use rna::{
    EnumPropertyItem, PROP_AXISANGLE, PROP_BOOLEAN, PROP_COLLECTION, PROP_COLOR, PROP_COLOR_GAMMA, PROP_DIRECTION,
    PROP_DIRPATH, PROP_ENUM, PROP_ENUM_FLAG, PROP_FILEPATH, PROP_FLOAT, PROP_ICONS_CONSECUTIVE, PROP_INT, PROP_LAYER,
    PROP_LAYER_MEMBER, PROP_MATRIX, PROP_PATH_SUPPORTS_BLEND_RELATIVE, PROP_POINTER, PROP_STRING, PROP_UNIT_ROTATION,
    PointerRna, PropId, PropRef, Res, Rna,
};
use std::cell::RefCell;
use std::rc::Rc;

/// `Layout::PROPERTY_SPLIT_FACTOR`: the share of a property's name before its value.
pub const PROPERTY_SPLIT: f32 = 0.4;
/// `RNA_ENUM_VALUE`: a property's button stands for one item of it.
pub const ENUM_VALUE: i32 = -2;

/// `eUI_Item_Flag`.
pub mod item {
    /// Text input from the right.
    pub const TEXT_RIGHT: u32 = 1 << 0;
    pub const EXPAND: u32 = 1 << 1;
    pub const SLIDER: u32 = 1 << 2;
    /// A button that stays down instead of a box to tick.
    pub const TOGGLE: u32 = 1 << 3;
    pub const ICON_NEVER: u32 = 1 << 4;
    pub const ICON_ONLY: u32 = 1 << 5;
    pub const EVENT: u32 = 1 << 6;
    pub const FULL_EVENT: u32 = 1 << 7;
    pub const NO_BG: u32 = 1 << 8;
    pub const IMMEDIATE: u32 = 1 << 9;
    /// An operator's button held down.
    pub const DEPRESS: u32 = 1 << 10;
    pub const COMPACT: u32 = 1 << 11;
    pub const CHECKBOX_INVERT: u32 = 1 << 12;
    pub const FORCE_BLANK_DECORATE: u32 = 1 << 13;
    /// The name's half of a split even without a name.
    pub const SPLIT_EMPTY_NAME: u32 = 1 << 14;
    pub const SEMI_MODAL_ACTIVE: u32 = 1 << 15;
    pub const LABEL_STYLE: u32 = 1 << 16;
    pub const PATH_NO_OPEN_BUTTON: u32 = 1 << 17;
}

/// Where a button's value is: the property of some data, and the place in it, or
/// [`WHOLE`].
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub ptr: PointerRna,
    pub prop: PropRef,
    pub index: i32,
}

/// What a button opens.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum MenuOf {
    #[default]
    None,
    /// The items of its property.
    Property,
    Menu(String),
    Panel(String),
    /// The items of an operator's property, each running the operator with it.
    Operator(String),
}

/// A value given to an operator.
#[derive(Clone, Debug, PartialEq)]
pub enum OperatorValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    /// Words of an enum that takes several.
    Words(Vec<String>),
    List(Vec<OperatorValue>),
    Data(PointerRna),
}

/// An operator a button runs, with what it was given.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Operation {
    /// As Python writes it: `object.mode_set`.
    pub name: String,
    /// `EXEC_DEFAULT`, `INVOKE_REGION_WIN` and so on.
    pub context: String,
    pub properties: Vec<(String, OperatorValue)>,
}

/// What an operator's button shows when nothing else is asked.
#[derive(Clone, Copy, Debug, Default)]
pub struct OperatorText<'s> {
    pub name: &'s str,
    pub description: &'s str,
    /// It can run now.
    pub applies: bool,
}

/// `LayoutSeparatorType`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Separator {
    #[default]
    Auto,
    Space,
    Line,
}

/// Puts items into the layouts of a block.
pub struct Items<'a, 'r> {
    pub b: Builder<'a>,
    pub rna: &'r Rna<'r>,
    /// The scene's units.
    pub unit: UnitSettings,
    /// The area it is for, if it is in one.
    pub area: Option<PointerRna>,
    /// The edge of the region its tabs open to, as a button's draw flag.
    pub tab_side: i32,
    /// The views as they were when the region was laid out last (`Block::oldblock`), or as files keep them.
    pub old_views: Rc<[ViewState]>,
    /// Where buttons go now (`Block::curlayout`).
    current: LayoutId,
    /// What could not be read, with how often: mostly callbacks that aren't ported yet.
    pub problems: RefCell<Vec<(String, usize)>>,
}

/// `item_name_add_colon`.
fn with_colon(name: &str) -> String {
    // `UI_MAX_NAME_STR`.
    if name.is_empty() || name.len() + 1 >= 128 { name.to_owned() } else { format!("{name}:") }
}

/// An enum's item without an identifier, which separates others.
fn separates(i: &EnumPropertyItem) -> bool {
    i.identifier.is_empty()
}

fn name_of(i: &EnumPropertyItem) -> &str {
    i.name.as_deref().unwrap_or_default()
}

impl<'a, 'r> Items<'a, 'r> {
    #[must_use]
    pub fn new(b: Builder<'a>, rna: &'r Rna<'r>, unit: UnitSettings, root: LayoutId) -> Items<'a, 'r> {
        Items {
            b,
            rna,
            unit,
            area: None,
            tab_side: 0,
            old_views: Rc::default(),
            current: root,
            problems: RefCell::new(Vec::new()),
        }
    }

    /// What was read, or nothing with a note of why.
    pub(crate) fn ok<T>(&self, r: Res<T>) -> Option<T> {
        r.map_err(|e| self.problem(e.to_string())).ok()
    }

    /// Notes something the original prints as a warning.
    pub fn problem(&self, text: String) {
        let mut all = self.problems.borrow_mut();
        match all.iter_mut().find(|p| p.0 == text) {
            Some(p) => p.1 += 1,
            None => all.push((text, 1)),
        }
    }

    fn unit_size(&self) -> i32 {
        self.b.ui.unit()
    }

    /// `def_but` in the current layout.
    pub(crate) fn add(&mut self, kind: ButtonType, text: &str, icon: Icon, place: rctf) -> usize {
        let i = self.b.button_at(self.current, kind, text, icon, place);
        if let Some(b) = self.b.block.buttons.get_mut(i) {
            b.drawstr = b.str.clone();
        }
        i
    }

    /// Makes a layout the current one (`block_layout_set_current`).
    pub fn set_current(&mut self, layout: LayoutId) {
        self.current = layout;
    }

    fn set_flag(&mut self, button: usize, flags: i64) {
        if let Some(b) = self.b.block.buttons.get_mut(button) {
            b.flag |= flags;
        }
    }

    fn set_drawflag(&mut self, button: usize, on: i32, off: i32) {
        if let Some(b) = self.b.block.buttons.get_mut(button) {
            b.drawflag = b.drawflag & !off | on;
        }
    }

    fn is_menu(&self, layout: LayoutId) -> bool {
        self.b.root_kind(layout) == LayoutType::Menu
    }

    /// Items of menus keep the place of an icon.
    fn menu_icon(&self, layout: LayoutId, icon: Icon) -> Icon {
        if icon == Icon::NONE && self.is_menu(layout) { Icon::BLANK1 } else { icon }
    }

    /// `text_icon_width`.
    fn width(&mut self, layout: LayoutId, text: &str, icon: Icon, compact: bool) -> i32 {
        self.b.text_icon_width(layout, text, icon, if compact { Pad::COMPACT } else { Pad::DEFAULT })
    }

    /// `item_disabled`: something that isn't there, by its name.
    pub fn disabled(&mut self, layout: LayoutId, name: &str) {
        self.set_current(layout);
        let w = self.width(layout, name, Icon::NONE, false);
        let i = self.add(ButtonType::Label, name, Icon::NONE, rect_at([0; 2], [w, self.unit_size()]));
        self.set_flag(i, flag::DISABLED);
    }
}

/// Labels, separators and buttons.
impl Items<'_, '_> {
    /// `uiItem_simple`.
    fn simple(&mut self, layout: LayoutId, text: &str, icon: Icon, kind: ButtonType) -> usize {
        self.set_current(layout);
        let icon = self.menu_icon(layout, icon);
        let embossed = kind != ButtonType::Label && self.b.emboss(layout) == Emboss::Emboss;
        let w = self.b.text_icon_width(layout, text, icon, if embossed { Pad::DEFAULT } else { Pad::NONE });
        let i = self.add(kind, text, icon, rect_at([0; 2], [w, self.unit_size()]));
        if self.b.alignment(layout) == LayoutAlign::Right {
            self.set_drawflag(i, draw::TEXT_RIGHT, draw::TEXT_LEFT);
        }
        if self.b.block.flag & block_flag::LIST_ITEM != 0 {
            self.set_flag(i, flag::LIST_ITEM);
        }
        if self.b.is_alert(layout) {
            self.set_flag(i, flag::REDALERT);
        }
        i
    }

    /// `Layout::label`.
    pub fn label(&mut self, layout: LayoutId, text: &str, icon: Icon) -> usize {
        self.simple(layout, text, icon, ButtonType::Label)
    }

    /// `uiItemL_ex`.
    pub fn label_ex(&mut self, layout: LayoutId, text: &str, icon: Icon, highlight: bool, alert: bool) {
        let i = self.label(layout, text, icon);
        let flags = if highlight { flag::SELECT_DRAW } else { 0 } | if alert { flag::REDALERT } else { 0 };
        self.set_flag(i, flags);
    }

    /// `Layout::label_multiline`, on one line: breaking lines by the width the layout gives waits
    /// for heights that follow it.
    pub fn label_multiline(&mut self, layout: LayoutId, text: &str, icon: Icon, align: Align) {
        self.set_current(layout);
        let w = self.b.text_icon_width(layout, "non-empty text", icon, Pad::NONE);
        let i = self.add(ButtonType::Label, text, icon, rect_at([0; 2], [w, self.unit_size()]));
        if let Some(b) = self.b.block.buttons.get_mut(i) {
            b.extra = Extra::Label { alpha_factor: 1.0, icon_border: false, align };
        }
        if self.b.is_alert(layout) {
            self.set_flag(i, flag::REDALERT);
        }
    }

    /// `uiItemL_respect_property_split`: a name before a property, in the name's half if the layout
    /// is split. Gives the column for what comes behind (the keyframe dots).
    pub fn name_label(&mut self, layout: LayoutId, text: &str, icon: Icon) -> Option<LayoutId> {
        if !self.b.use_property_split(layout) {
            self.simple(layout, &with_colon(text), icon, ButtonType::Label);
            return None;
        }
        // `uiItemPropertySplitWrapperCreate`.
        let row = self.b.row(layout, true);
        let split = self.b.split(row, PROPERTY_SPLIT, true);
        let names = self.b.column(split, true);
        self.b.set_alignment(names, LayoutAlign::Right);
        let rest = self.split_second_half(layout, split);
        let decorate = self.b.use_property_decorate(layout).then(|| self.b.column(row, true));
        self.simple(names, text, icon, ButtonType::Label);
        self.set_current(rest);
        decorate
    }

    /// `item_prop_split_layout_hack`: further items of a row go into the split's second half.
    fn split_second_half(&mut self, parent: LayoutId, split: LayoutId) -> LayoutId {
        self.b.set_inside_property_split(parent, true);
        if !self.b.is_row(parent) {
            return split;
        }
        self.b.set_use_property_split(parent, false);
        let inner = self.b.row(split, true);
        self.b.set_inner(parent, inner);
        inner
    }

    /// `Layout::separator`.
    pub fn separator(&mut self, layout: LayoutId, factor: f32, kind: Separator) {
        let (is_menu, is_pie) = (self.b.block.is_menu(), self.b.block.is_pie_menu());
        // `block_can_add_separator`: not first, nor twice.
        let last = self.b.block.buttons.last().map(|b| b.kind);
        if is_menu && !is_pie && last.is_none_or(|k| matches!(k, ButtonType::Sepr | ButtonType::SeprLine)) {
            return;
        }
        let scale = self.b.ui.scale();
        let space = (if is_menu { 7.0 } else { 6.0 } * scale * factor) as i32;
        let but = match kind {
            Separator::Line => ButtonType::SeprLine,
            Separator::Auto if is_menu && !is_pie => ButtonType::SeprLine,
            _ => ButtonType::Sepr,
        };
        // A line in a row stands upright.
        let vertical = but == ButtonType::SeprLine && self.b.width_of(layout) == 0;
        self.set_current(layout);
        let h = if vertical { self.unit_size() } else { space };
        let i = self.add(but, "", Icon::NONE, rect_at([0; 2], [space, h]));
        if but == ButtonType::SeprLine
            && let Some(b) = self.b.block.buttons.get_mut(i)
        {
            b.extra = Extra::Separator { vertical };
        }
    }

    /// `Layout::separator_spacer`: takes the room that is left in a header.
    pub fn spacer(&mut self, layout: LayoutId) {
        if self.b.block.direction & direction::RIGHT != 0 {
            return self.problem("separator_spacer() only supported in horizontal blocks".into());
        }
        self.set_current(layout);
        let u = self.unit_size();
        self.add(ButtonType::SeprSpacer, "", Icon::NONE, rect_at([0; 2], [(0.3 * u as f32) as i32, u]));
    }

    /// `Layout::progress_indicator`.
    pub fn progress(&mut self, layout: LayoutId, text: &str, factor: f32, ring: bool) {
        let u = self.unit_size();
        let w = match (ring, text.is_empty()) {
            (false, _) => u * 5,
            (true, false) => u * 8,
            (true, true) => u,
        };
        self.set_current(layout);
        let i = self.add(ButtonType::Progress, text, Icon::NONE, rect_at([0; 2], [w, u]));
        if let Some(b) = self.b.block.buttons.get_mut(i) {
            b.extra = Extra::Progress { factor, ring };
            if ring && !text.is_empty() {
                b.drawflag |= draw::TEXT_LEFT;
            }
        }
    }

    /// `Layout::link_url`.
    pub fn link(&mut self, layout: LayoutId, text: &str, icon: Icon, operation: Operation) {
        let icon = self.menu_icon(layout, icon);
        self.set_current(layout);
        let w = self.b.text_icon_width(layout, text, icon, Pad::NONE);
        let i = self.add(ButtonType::But, text, icon, rect_at([0; 2], [w, self.unit_size()]));
        let (alignment, alert) = (self.b.alignment(layout), self.b.is_alert(layout));
        let Some(b) = self.b.block.buttons.get_mut(i) else { return };
        b.extra = Extra::Push { as_link: true, as_overlay: false };
        b.operation = Some(Box::new(operation));
        if icon != Icon::NONE {
            b.drawflag |= draw::ICON_LEFT;
        }
        if alert {
            b.flag |= flag::REDALERT;
        }
        match alignment {
            LayoutAlign::Right => b.drawflag = b.drawflag & !draw::TEXT_LEFT | draw::TEXT_RIGHT,
            LayoutAlign::Left => b.drawflag = b.drawflag & !draw::TEXT_RIGHT | draw::TEXT_LEFT,
            _ => {}
        }
    }
}

/// Operators and menus.
impl Items<'_, '_> {
    /// `uiItemFullO_ptr_ex`. Gives the button, so that its operator can get values.
    pub fn operator(
        &mut self,
        layout: LayoutId,
        operation: Operation,
        about: OperatorText<'_>,
        text: Option<&str>,
        icon: Icon,
        flags: u32,
    ) -> usize {
        let text = text.unwrap_or(if flags & item::ICON_ONLY == 0 { about.name } else { "" });
        let icon = self.menu_icon(layout, icon);
        self.set_current(layout);
        let w = self.width(layout, text, icon, false);
        let before = self.b.own_emboss(layout);
        if flags & item::NO_BG != 0 {
            self.b.set_emboss(layout, Emboss::NoneOrStatus);
        }
        let i = self.add(ButtonType::But, text, icon, rect_at([0; 2], [w, self.unit_size()]));
        self.b.set_emboss(layout, before);
        let (alert, default) = (self.b.is_alert(layout), self.b.active_default(layout));
        let Some(b) = self.b.block.buttons.get_mut(i) else { return i };
        b.is_tool = operation.name == "wm.tool_set_by_id";
        b.operation = Some(Box::new(operation));
        b.tip = (!about.description.is_empty()).then(|| about.description.to_owned());
        if icon != Icon::NONE && !text.is_empty() {
            b.drawflag |= draw::ICON_LEFT;
        }
        for (on, flag) in [
            (flags & item::DEPRESS != 0, flag::SELECT_DRAW),
            (alert, flag::REDALERT),
            (default, flag::ACTIVE_DEFAULT),
            // `button_context_poll_operator` in `block_end_ex`.
            (!about.applies, flag::DISABLED),
        ] {
            b.flag |= if on { flag } else { 0 };
        }
        if flags & item::ICON_ONLY != 0 {
            b.drawflag &= !draw::ICON_LEFT;
        }
        i
    }

    /// `layout_heading_find`.
    fn heading_layout(&self, layout: LayoutId) -> Option<LayoutId> {
        let mut at = Some(layout);
        while let Some(l) = at {
            if !self.b.heading(l).is_empty() {
                return Some(l);
            }
            at = self.b.parent(l);
        }
        None
    }

    /// `layout_heading_label_add`: shows a heading once.
    fn add_heading(&mut self, layout: LayoutId, from: LayoutId, right: bool, split: bool) {
        let before = self.b.alignment(layout);
        if right {
            self.b.set_alignment(layout, LayoutAlign::Right);
        }
        let heading = self.b.heading(from);
        if split {
            self.name_label(layout, &heading, Icon::NONE);
        } else {
            self.label(layout, &heading, Icon::NONE);
        }
        self.b.set_heading(from, String::new());
        self.b.set_alignment(layout, before);
    }

    /// `item_menu`: a button that opens something. `force` makes it look like one even in a header.
    pub fn menu(
        &mut self,
        layout: LayoutId,
        text: &str,
        icon: Icon,
        opens: MenuOf,
        tip: Option<&str>,
        force: bool,
    ) -> usize {
        let heading = self.heading_layout(layout);
        self.set_current(layout);
        let icon = self.menu_icon(layout, icon);
        let kind = self.b.root_kind(layout);
        let mut pad = Pad::COMPACT;
        if kind == LayoutType::Header {
            if icon == Icon::NONE && force {
            } else if force {
                (pad.text, pad.icon_only) = (1.85, 0.6);
            } else {
                pad.text = 0.75;
            }
        }
        let w = self.b.text_icon_width(layout, text, icon, pad);
        if let Some(h) = heading {
            self.add_heading(layout, h, true, true);
        }
        let i = self.add(ButtonType::Pulldown, text, icon, rect_at([0; 2], [w, self.unit_size()]));
        let with_icon = icon != Icon::NONE;
        if with_icon && !text.is_empty() {
            // `but_submenu_enable`.
            self.b.block.contains_submenu = true;
        }
        let turns = matches!(kind, LayoutType::Panel | LayoutType::Toolbar) || force && kind != LayoutType::Menu;
        let Some(b) = self.b.block.buttons.get_mut(i) else { return i };
        b.menu = opens;
        b.tip = tip.filter(|t| !t.is_empty()).map(str::to_owned);
        if with_icon {
            if text.is_empty() {
                b.drawflag &= !draw::ICON_LEFT;
            } else {
                b.drawflag |= draw::ICON_LEFT;
                b.flag |= flag::ICON_SUBMENU;
            }
        }
        if turns {
            // `button_type_set_menu_from_pulldown`.
            b.kind = ButtonType::Menu;
            b.drawflag = b.drawflag & !draw::TEXT_RIGHT | draw::TEXT_LEFT;
        }
        i
    }

    /// `Layout::popover`, whose header was drawn before it; `applies` is what the panel's poll says.
    pub fn popover(&mut self, layout: LayoutId, panel: &str, text: &str, icon: Icon, tip: Option<&str>, applies: bool) {
        let icon = self.menu_icon(layout, icon);
        let i = self.menu(layout, text, icon, MenuOf::Panel(panel.to_owned()), tip, true);
        let narrow = self.b.root_kind(layout) == LayoutType::VerticalBar && icon == Icon::NONE && text.is_empty();
        let unit = self.unit_size() as f32;
        let Some(b) = self.b.block.buttons.get_mut(i) else { return };
        b.kind = ButtonType::Popover;
        if narrow {
            b.rect.xmax = b.rect.xmin + unit;
        }
        if !applies {
            b.flag |= flag::DISABLED;
        }
    }

    /// `Layout::op_menu_enum`: a menu of an operator's choices.
    pub fn operator_menu(&mut self, layout: LayoutId, operation: Operation, property: &str, text: &str, icon: Icon) {
        let icon = self.menu_icon(layout, icon);
        let i = self.menu(layout, text, icon, MenuOf::Operator(property.to_owned()), None, true);
        if let Some(b) = self.b.block.buttons.get_mut(i) {
            b.menu_operation = Some(Box::new(operation));
        }
    }

    /// `Layout::prop_menu_enum`.
    pub fn property_menu(&mut self, layout: LayoutId, ptr: &PointerRna, prop: PropRef, text: Option<&str>, icon: Icon) {
        let icon = self.menu_icon(layout, icon);
        let name = text.map(str::to_owned).or_else(|| self.ok(self.rna.ui_name(ptr, prop))).unwrap_or_default();
        let tip = self.ok(self.rna.ui_description(ptr, prop));
        let i = self.menu(layout, &name, icon, MenuOf::Property, tip.as_deref(), false);
        if let Some(b) = self.b.block.buttons.get_mut(i) {
            b.link = Some(Box::new(Link { ptr: ptr.clone(), prop, index: 0 }));
        }
    }

    /// `Layout::prop_with_popover`, `Layout::prop_with_menu`: the property's button opens something
    /// else than its choices.
    pub fn property_with(
        &mut self,
        layout: LayoutId,
        link: &Link,
        flags: u32,
        text: Option<&str>,
        icon: Icon,
        opens: MenuOf,
    ) {
        let first = self.b.block.buttons.len();
        self.property(layout, link, 0, flags, text, icon, None);
        let panel = matches!(opens, MenuOf::Panel(_));
        let ours = |b: &super::button::Button| {
            b.link.as_ref().is_some_and(|l| l.prop == link.prop)
                && (b.kind == ButtonType::Menu || panel && b.kind == ButtonType::Color)
        };
        match self.b.block.buttons.iter_mut().skip(first).find(|b| ours(b)) {
            Some(b) => b.menu = opens,
            None => {
                let (MenuOf::Panel(name) | MenuOf::Menu(name)) = opens else { return };
                self.disabled(layout, &name);
                self.problem(format!("a property could not use {name}"));
            }
        }
    }
}

/// Properties.
impl Items<'_, '_> {
    /// `item_rna_size`.
    #[allow(clippy::too_many_arguments)]
    fn property_size(
        &mut self,
        layout: LayoutId,
        name: &str,
        icon: Icon,
        link: &Link,
        id: PropId,
        icon_only: bool,
        compact: bool,
    ) -> [i32; 2] {
        let p = self.rna.brna.prop(id);
        let unit = self.unit_size();
        let (mut name, mut icon, mut w, mut tick_only) = (name, icon, 0, false);
        if name.is_empty() && !icon_only {
            match p.type_ {
                PROP_STRING | PROP_POINTER => name = "non-empty text",
                PROP_BOOLEAN => {
                    tick_only = icon == Icon::NONE;
                    icon = Icon::DOT;
                }
                PROP_ENUM => {
                    let items = self.ok(self.rna.enum_items(&link.ptr, id)).unwrap_or_default();
                    for i in items.iter().filter(|i| !separates(i)) {
                        w = w.max(self.width(layout, name_of(i), Icon(i.icon as u16), compact));
                    }
                }
                _ => {}
            }
        }
        if w == 0 {
            if p.type_ == PROP_ENUM && icon_only {
                w = self.width(layout, "", Icon::BLANK1, compact);
                if link.index != ENUM_VALUE {
                    w = (w as f32 + 0.6 * unit as f32) as i32;
                }
            } else {
                let number = matches!(p.type_, PROP_FLOAT | PROP_INT);
                w = self.width(layout, name, icon, compact && !number);
            }
        }
        let mut h = unit;
        let len = self.array_length(link, id);
        if link.index == WHOLE && len > 0 {
            if name.is_empty() && icon == Icon::NONE || self.b.use_property_split(layout) {
                h = 0;
            }
            h += match p.subtype {
                PROP_LAYER | PROP_LAYER_MEMBER => 2 * unit,
                PROP_MATRIX => p.arraylength[0] as i32 * unit,
                _ => len as i32 * unit,
            };
        }
        if self.b.varies(layout) {
            w += match p.type_ {
                PROP_BOOLEAN if !name.is_empty() => unit / 5,
                _ if tick_only => -(unit / 4),
                PROP_ENUM if !icon_only => unit / 4,
                PROP_FLOAT | PROP_INT => unit * 3,
                _ => 0,
            };
        }
        [w, h]
    }

    /// The number of elements, 0 for what isn't an array.
    fn array_length(&self, link: &Link, id: PropId) -> usize {
        self.ok(self.rna.property_array_length(&link.ptr, id)).flatten().unwrap_or(0) as usize
    }

    /// `Layout::prop`. `value` is the item of an enum when the index is [`ENUM_VALUE`].
    #[allow(clippy::too_many_arguments)]
    pub fn property(
        &mut self,
        layout: LayoutId,
        link: &Link,
        value: i32,
        flags: u32,
        text: Option<&str>,
        icon: Icon,
        placeholder: Option<&str>,
    ) {
        let parent = layout;
        let mut flags = flags;
        let mut icon = icon;
        let (ptr, prop) = (&link.ptr, link.prop);
        let Some(id) = self.ok(self.rna.definition(ptr, prop)) else { return };
        let p = self.rna.brna.prop(id);
        let split = self.b.use_property_split(layout);
        let inside_split = self.b.inside_property_split(layout);
        let mut heading = self.heading_layout(layout);
        // Boxes to tick have their name behind them, in the second half.
        let mut name_in_split = split;
        let mut split_without_name = flags & item::SPLIT_EMPTY_NAME != 0;
        let decorate = split && self.b.use_property_decorate(layout);
        self.set_current(layout);

        let is_array = p.is_array();
        let len = self.array_length(link, id);
        let icon_only = flags & item::ICON_ONLY != 0;
        let toggle = flags & item::TOGGLE != 0;
        let no_icon = !toggle && flags & item::ICON_NEVER != 0;
        let mut name = match text {
            Some(t) => t.to_owned(),
            None if icon_only => String::new(),
            None => self.ok(self.rna.ui_name(ptr, prop)).unwrap_or_default(),
        };
        if p.type_ != PROP_BOOLEAN {
            flags &= !item::CHECKBOX_INVERT;
        }
        if !icon_only {
            let colon = match p.type_ {
                PROP_INT | PROP_FLOAT | PROP_STRING | PROP_POINTER => true,
                PROP_BOOLEAN => is_array && link.index == WHOLE,
                PROP_ENUM if link.index != ENUM_VALUE => {
                    if flags & item::COMPACT != 0 {
                        name.clear();
                    }
                    true
                }
                _ => false,
            };
            if colon && !split {
                name = with_colon(&name);
            }
        }
        if !no_icon {
            if icon == Icon::NONE {
                icon = Icon(p.icon as u16);
            }
            let kind = self.b.root_kind(layout);
            if kind == LayoutType::Menu || kind == LayoutType::PieMenu && icon == Icon::NONE {
                icon = self.state_icon(link, id, value, icon);
            }
        }
        if split && p.type_ == PROP_BOOLEAN && icon == Icon::NONE && !icon_only {
            name_in_split = false;
            split_without_name = true;
        }
        if p.type_ == PROP_ENUM && p.flag & PROP_ENUM_FLAG != 0 {
            flags |= item::EXPAND;
        }
        let slider = flags & item::SLIDER != 0;
        let expand = flags & item::EXPAND != 0;
        let compact = flags & item::COMPACT != 0;

        let [w, h] = self.property_size(layout, &name, icon, link, id, icon_only, compact);

        let emboss_before = self.b.own_emboss(layout);
        if flags & item::NO_BG != 0 {
            self.b.set_emboss(layout, Emboss::NoneOrStatus);
        }

        // The name's half and the property's.
        let mut layout = layout;
        let mut decorators = None;
        let first = self.b.block.buttons.len();
        let mut first_value = first;
        if split {
            let mut row = layout;
            if decorate {
                row = self.b.row(layout, true);
                self.b.set_space(row, 0);
            }
            if name.is_empty() && !split_without_name {
                layout = self.b.column(row, true);
                self.b.set_space(layout, 0);
                if let Some(from) = heading.take() {
                    self.add_heading(layout, from, false, false);
                }
            } else {
                let halves = self.b.split(row, PROPERTY_SPLIT, true);
                let names = self.b.column(halves, true);
                self.b.set_space(names, 0);
                if !self.ok(self.rna.is_editable(ptr, prop)).is_none_or(|e| e.0) {
                    self.b.set_enabled(names, false);
                }
                self.set_current(names);
                let mut texts = Vec::new();
                if name_in_split {
                    if self.expands(p, link.index, flags) {
                        for a in 0..len {
                            let letter = array_letter(p.subtype, a).map_or(String::new(), String::from);
                            let first = a == 0 && !name.is_empty();
                            texts.push(if first { format!("{name} {letter}") } else { letter });
                        }
                    } else {
                        texts.push(name.clone());
                    }
                }
                let labeled = !texts.is_empty();
                for t in texts {
                    let i = self.add(ButtonType::Label, &t, Icon::NONE, rect_at([0; 2], [w, self.unit_size()]));
                    self.set_drawflag(i, draw::TEXT_RIGHT, draw::TEXT_LEFT);
                }
                if !labeled && let Some(from) = heading.take() {
                    self.add_heading(names, from, true, false);
                }
                let values = self.split_second_half(parent, halves);
                if p.type_ == PROP_ENUM && expand {
                    // Choices side by side have their own names.
                    layout = if self.b.is_horizontal(layout) {
                        self.b.row(values, true)
                    } else {
                        self.b.column(values, true)
                    };
                } else {
                    if name_in_split {
                        name.clear();
                    }
                    layout = self.b.column(values, true);
                }
                self.b.set_space(layout, 0);
            }
            if decorate {
                let column = self.b.column(row, true);
                self.b.set_space(column, 0);
                decorators = Some(column);
                self.b.set_decorate_no_pad(layout, true);
            }
            self.set_current(layout);
            first_value = self.b.block.buttons.len();
        } else if let Some(from) = heading {
            self.add_heading(from, from, false, false);
        }
        self.set_current(layout);

        let place = rect_at([0; 2], [w, h]);
        let mut button = None;
        if link.index == WHOLE && is_array {
            if inside_split {
                // So that it lines up with the arrays before it.
                layout = self.b.column(layout, true);
            }
            self.array(
                layout,
                &name,
                icon,
                link,
                id,
                [w, h],
                [slider, toggle, icon_only, compact, !name_in_split],
                expand,
            );
        } else if p.type_ == PROP_ENUM && link.index == ENUM_VALUE {
            let alone = icon != Icon::NONE && (name.is_empty() || icon_only);
            let shown = if alone { "" } else { name.as_str() };
            let of = Link { index: WHOLE, ..link.clone() };
            let i = self.define_property(ButtonType::Row, Some(shown), icon, place, of, value);
            if let (Some(i), false) = (i, alone || icon == Icon::NONE) {
                self.set_drawflag(i, draw::ICON_LEFT, 0);
            }
        } else if p.type_ == PROP_ENUM && expand {
            self.expand_enum(layout, link, id, &name, h, ButtonType::Row, icon_only);
        } else if matches!(p.type_, PROP_ENUM | PROP_STRING | PROP_POINTER) {
            button = self.with_label(layout, &name, icon, link, id, [w, h], flags, None);
        } else {
            let want = Want {
                text: Some(&name),
                icon,
                at: [0; 2],
                size: [w, h],
                kind: slider.then_some(ButtonType::NumSlider),
            };
            button = self.auto_button(link.clone(), want);
            if let Some(b) = button.and_then(|i| self.b.block.buttons.get_mut(i)) {
                use ButtonType as B;
                if flags & item::CHECKBOX_INVERT != 0
                    && matches!(b.kind, B::Checkbox | B::CheckboxN | B::IconToggle | B::IconToggleN)
                {
                    b.drawflag |= draw::CHECKBOX_INVERT;
                }
                if toggle && b.kind == B::Checkbox {
                    b.kind = B::Toggle;
                }
            }
            if let Some(i) = button {
                self.update(i);
            }
        }

        let alert = self.b.is_alert(layout);
        let in_list = self.b.block.flag & block_flag::LIST_ITEM != 0;
        if let Some(b) = button.and_then(|i| self.b.block.buttons.get_mut(i)) {
            if alert {
                b.flag |= flag::REDALERT;
            }
            if no_icon && icon == Icon::NONE && b.icon != Icon::NONE {
                // `def_but_icon_clear`.
                b.icon = Icon::NONE;
                b.flag &= !flag::HAS_ICON;
                b.drawflag &= !draw::ICON_LEFT;
            }
            if b.kind == ButtonType::Text {
                if in_list && matches!(b.emboss, Emboss::None | Emboss::NoneOrStatus) {
                    b.flag |= flag::LIST_ITEM;
                }
                if flags & item::SEMI_MODAL_ACTIVE != 0 {
                    b.flag |= flag::FORCE_SEMI_MODAL_ACTIVE;
                }
            }
            if let Some(t) = placeholder {
                b.placeholder = Some(t.to_owned());
            }
        }

        if let Some(column) = decorators {
            self.decorate(column, first_value, len.max(1), flags & item::FORCE_BLANK_DECORATE != 0);
            self.b.set_decorate_no_pad(layout, false);
        }
        self.b.set_emboss(parent, emboss_before);
        self.set_current(parent);
    }

    /// The boxes and dots that show a choice in a menu.
    fn state_icon(&self, link: &Link, id: PropId, value: i32, icon: Icon) -> Icon {
        let p = self.rna.brna.prop(id);
        let ticked = |on: bool| if on { Icon::CHECKBOX_HLT } else { Icon::CHECKBOX_DEHLT };
        let consecutive = p.flag & PROP_ICONS_CONSECUTIVE != 0;
        match p.type_ {
            PROP_BOOLEAN if !p.is_array() || link.index != WHOLE => {
                if consecutive {
                    Icon::CHECKBOX_DEHLT
                } else {
                    ticked(self.value(link) != 0.0)
                }
            }
            PROP_ENUM if link.index == ENUM_VALUE => {
                let now = self.ok(self.rna.enum_get(&link.ptr, link.prop)).unwrap_or(0);
                if consecutive {
                    Icon::CHECKBOX_DEHLT
                } else if p.flag & PROP_ENUM_FLAG != 0 {
                    ticked(now & value != 0)
                } else if now == value {
                    Icon::RADIOBUT_ON
                } else {
                    Icon::RADIOBUT_OFF
                }
            }
            _ => icon,
        }
    }

    /// `item_rna_is_expand`: every element has a button of its own.
    fn expands(&self, p: &rna::PropertyRna, index: i32, flags: u32) -> bool {
        p.is_array()
            && index == WHOLE
            && (flags & item::EXPAND != 0 || !matches!(p.subtype, PROP_COLOR | PROP_COLOR_GAMMA | PROP_DIRECTION))
    }

    /// The keyframe dots beside the buttons made since `first` (the end of `Layout::prop`).
    fn decorate(&mut self, column: LayoutId, first: usize, len: usize, blank: bool) {
        let links: Vec<_> = self.b.block.buttons.iter().skip(first).map(|b| b.link.clone()).take(len).collect();
        let column = self.b.column(column, false);
        self.b.set_space(column, 0);
        self.b.set_emboss(column, Emboss::None);
        // Each comes right after its button.
        let n = self.b.block.buttons.len() - first;
        let mut order = Vec::new();
        for (i, link) in links.iter().enumerate() {
            let before = self.b.block.buttons.len() - first;
            self.decorator(column, link.as_deref().filter(|_| !blank));
            order.push(i);
            order.extend(before..self.b.block.buttons.len() - first);
        }
        order.extend(links.len()..n);
        self.b.reorder(first, &order);
    }

    /// `Layout::decorator`: the dots that show and set keyframes.
    pub fn decorator(&mut self, layout: LayoutId, link: Option<&Link>) {
        let column = self.b.column(layout, false);
        self.b.set_space(column, 0);
        self.b.set_emboss(column, Emboss::None);
        self.set_current(column);
        let place = rect_at([0; 2], [self.unit_size(); 2]);
        let animates = |l: &&Link| self.ok(self.rna.is_animatable(&l.ptr, l.prop)).unwrap_or(false);
        let Some(link) = link.filter(animates) else {
            let i = self.add(ButtonType::Decorator, "", Icon::BLANK1, place);
            return self.set_flag(i, flag::DISABLED);
        };
        let Some(id) = self.ok(self.rna.definition(&link.ptr, link.prop)) else { return };
        let p = self.rna.brna.prop(id);
        let expands = self.expands(p, link.index, 0);
        let n = if expands { self.array_length(link, id) } else { 1 };
        for a in 0..n {
            let i = self.add(ButtonType::Decorator, "", Icon::DOT, place);
            let index = if !p.is_array() || expands { a as i32 } else { link.index };
            if let Some(b) = self.b.block.buttons.get_mut(i) {
                b.flag |= flag::UNDO | flag::DRAG_LOCK;
                b.tip = Some("Animate property".to_owned());
                b.link = Some(Box::new(Link { index, ..link.clone() }));
            }
        }
    }

    /// `item_array`. `how` is: as sliders, as toggles, icons only, compact, with the name here.
    #[allow(clippy::too_many_arguments)]
    fn array(
        &mut self,
        layout: LayoutId,
        name: &str,
        icon: Icon,
        link: &Link,
        id: PropId,
        [w, _h]: [i32; 2],
        [slider, toggle, icon_only, compact, show_text]: [bool; 5],
        expand: bool,
    ) {
        let p = self.rna.brna.prop(id);
        let unit = self.unit_size();
        let len = self.array_length(link, id);
        let sub = self.b.sub_like(layout, layout, true);
        self.set_current(sub);
        if !name.is_empty() && show_text {
            self.add(ButtonType::Label, name, Icon::NONE, rect_at([0; 2], [w, unit]));
        }
        let at = |index: usize| Link { index: index as i32, ..link.clone() };
        let kind = slider.then_some(ButtonType::NumSlider);
        match p.subtype {
            PROP_LAYER | PROP_LAYER_MEMBER if p.type_ == PROP_BOOLEAN => {
                let columns = if len >= 20 { 2 } else { 1 };
                let each = len / (2 * columns);
                let free = self.b.absolute(layout, false);
                self.set_current(free);
                let size = (unit as f32 * 0.75) as i32;
                let mut x = 0;
                for c in 0..columns {
                    self.b.align_begin();
                    for (row, y) in [(0, size), (len / 2, 0)] {
                        for a in 0..each {
                            let want = Want {
                                text: Some(""),
                                icon: Icon::BLANK1,
                                at: [x + size * a as i32, y],
                                size: [size; 2],
                                kind: None,
                            };
                            self.auto_button(at(a + row + c * each), want);
                        }
                    }
                    self.b.align_end();
                    x += each as i32 * size + i32::from(self.b.style.buttonspacex);
                }
            }
            PROP_MATRIX => {
                let free = self.b.absolute(layout, true);
                self.set_current(free);
                if p.arraydimension != 2 {
                    return;
                }
                let (rows, columns) = (p.arraylength[0].max(1) as i32, p.arraylength[1].max(1) as i32);
                let w = w / columns;
                for a in 0..len {
                    let (column, row) = (a as i32 % columns, a as i32 / columns);
                    let want = Want {
                        text: Some(""),
                        icon: Icon::NONE,
                        at: [w * column, rows * unit - row * unit],
                        size: [w, unit],
                        kind,
                    };
                    self.auto_button(at(a), want);
                }
            }
            PROP_DIRECTION if !expand => {
                let place = rect_at([0; 2], [unit * 3; 2]);
                self.define_property(ButtonType::Unitvec, Some(name), Icon::NONE, place, link.clone(), 0);
            }
            PROP_COLOR | PROP_COLOR_GAMMA if !expand && matches!(len, 3 | 4) => {
                let want = Want { text: Some(""), icon: Icon::NONE, at: [0; 2], size: [w, unit], kind: None };
                self.auto_button(link.clone(), want);
            }
            _ => {
                // In menus the state is in the icon.
                let ticks = p.type_ == PROP_BOOLEAN && matches!(self.b.block.emboss, Emboss::None | Emboss::Pulldown);
                for a in 0..len {
                    let mut text = String::new();
                    if show_text && !icon_only {
                        text.extend(array_letter(p.subtype, a));
                        if p.type_ != PROP_BOOLEAN {
                            // Without a letter the text ends before the colon.
                            text.push_str(if text.is_empty() { "" } else { ":" });
                        }
                    }
                    let icon = match ticks {
                        true if self.value(&at(a)) != 0.0 => Icon::CHECKBOX_HLT,
                        true => Icon::CHECKBOX_DEHLT,
                        false => icon,
                    };
                    let w = if compact && p.type_ == PROP_BOOLEAN {
                        w.min(self.width(layout, &text, icon, false))
                    } else {
                        w
                    };
                    let want = Want { text: Some(&text), icon, at: [0; 2], size: [w, unit], kind };
                    let Some(i) = self.auto_button(at(a), want) else { continue };
                    if let Some(b) = self.b.block.buttons.get_mut(i) {
                        if toggle && b.kind == ButtonType::Checkbox {
                            b.kind = ButtonType::Toggle;
                        }
                        if a == 0 && p.subtype == PROP_AXISANGLE {
                            b.unit_type = PROP_UNIT_ROTATION;
                        }
                    }
                    self.update(i);
                }
            }
        }
        self.set_current(layout);
    }

    /// `item_enum_expand_exec`: every choice of an enum. An empty name shows the icons only.
    #[allow(clippy::too_many_arguments)]
    pub fn expand_enum(
        &mut self,
        layout: LayoutId,
        link: &Link,
        id: PropId,
        name: &str,
        h: i32,
        kind: ButtonType,
        icon_only: bool,
    ) {
        let items = self.ok(self.rna.enum_items(&link.ptr, id)).unwrap_or_default().into_owned();
        let into =
            if self.b.is_flow(layout) || self.is_menu(layout) { layout } else { self.b.sub_like(layout, layout, true) };
        self.set_current(into);
        if items.is_empty() {
            self.disabled(layout, "Empty list");
        }
        let horizontal = self.b.is_horizontal(layout);
        let pixel = self.b.ui.pixel();
        for (n, i) in items.iter().enumerate() {
            let first = n == 0;
            if separates(i) {
                if n + 1 == items.len() {
                    continue;
                }
                let at = self.current;
                if i.name.is_some() {
                    if !first {
                        self.separator(at, 1.0, Separator::Auto);
                    }
                    self.label(at, name_of(i), Icon(i.icon as u16));
                } else {
                    self.separator(at, 1.0, Separator::Auto);
                }
                continue;
            }
            // `item_enum_expand_elem_exec`.
            let text = if name.is_empty() || icon_only { "" } else { name_of(i) };
            let icon = Icon(i.icon as u16);
            let mut w = self.width(self.current, text, icon, false);
            if icon != Icon::NONE && text.is_empty() && !first {
                w = (w as f32 - pixel).ceil() as i32;
            }
            let of = Link { index: WHOLE, ..link.clone() };
            let made = self.define_property(kind, Some(text), icon, rect_at([0; 2], [w, h]), of, i.value);
            let Some(b) = made.and_then(|i| self.b.block.buttons.get_mut(i)) else { continue };
            if icon != Icon::NONE && !text.is_empty() {
                b.drawflag |= draw::ICON_LEFT;
            }
            if b.tip.is_none() {
                b.tip = i.description.as_deref().filter(|d| !d.is_empty()).map(str::to_owned);
            }
            if !horizontal {
                b.drawflag |= draw::TEXT_LEFT;
            }
            if kind == ButtonType::Tab {
                b.flag |= flag::DRAG_LOCK;
            }
        }
        self.set_current(layout);
    }

    /// `Layout::prop_tabs_enum`. `lit` says which tabs have something in them.
    pub fn tabs(&mut self, layout: LayoutId, link: &Link, lit: Option<&[bool]>, icon_only: bool) {
        let Some(id) = self.ok(self.rna.definition(&link.ptr, link.prop)) else { return };
        let first = self.b.block.buttons.len();
        self.set_current(layout);
        self.expand_enum(layout, link, id, "tabs", self.unit_size(), ButtonType::Tab, icon_only);
        for (n, b) in self.b.block.buttons.iter_mut().skip(first).enumerate() {
            b.drawflag |= self.tab_side | if icon_only { draw::HAS_QUICK_TOOLTIP } else { 0 };
            if lit.and_then(|l| l.get(n)) == Some(&false) {
                b.flag |= flag::INACTIVE;
            }
        }
    }

    /// `Layout::prop_enum`: one choice of an enum, by its identifier.
    pub fn property_enum(
        &mut self,
        layout: LayoutId,
        ptr: &PointerRna,
        prop: PropRef,
        value: &str,
        text: Option<&str>,
        icon: Icon,
    ) {
        let Some(id) = self.ok(self.rna.definition(ptr, prop)) else { return };
        let items = if self.rna.brna.prop(id).type_ == PROP_ENUM {
            self.ok(self.rna.enum_items(ptr, id)).unwrap_or_default().into_owned()
        } else {
            Vec::new()
        };
        let Some(i) = rna::enum_from_identifier(&items, value).and_then(|i| items.get(i)) else {
            let name = self.rna.brna.prop(id).identifier.to_string();
            self.problem(format!("prop_enum(): {name} has no item {value}"));
            return self.disabled(layout, &name);
        };
        self.one_choice(layout, ptr, prop, i, text, icon);
    }

    fn one_choice(
        &mut self,
        layout: LayoutId,
        ptr: &PointerRna,
        prop: PropRef,
        i: &EnumPropertyItem,
        text: Option<&str>,
        icon: Icon,
    ) {
        let name = text.unwrap_or(name_of(i));
        let flags = if name.is_empty() { item::ICON_ONLY } else { 0 };
        let icon = if icon == Icon::NONE { Icon(i.icon as u16) } else { icon };
        let link = Link { ptr: ptr.clone(), prop, index: ENUM_VALUE };
        self.property(layout, &link, i.value, flags, Some(name), icon, None);
    }

    /// `Layout::props_enum`: all choices, in a column for each group.
    pub fn property_choices(&mut self, layout: LayoutId, ptr: &PointerRna, prop: PropRef) {
        let Some(id) = self.ok(self.rna.definition(ptr, prop)) else { return };
        let items = self.ok(self.rna.enum_items(ptr, id)).unwrap_or_default().into_owned();
        let split = self.b.split(layout, 0.0, false);
        let mut column = self.b.column(split, false);
        for (n, i) in items.iter().enumerate() {
            if !separates(i) {
                self.one_choice(column, ptr, prop, i, None, Icon::NONE);
                let tip = i.description.as_deref().filter(|d| !d.is_empty()).map(str::to_owned);
                if let Some(b) = self.b.block.buttons.last_mut() {
                    b.tip = b.tip.take().or(tip);
                }
            } else if i.name.is_some() {
                if n != 0 {
                    column = self.b.column(split, false);
                }
                let l = self.label(column, name_of(i), Icon::NONE);
                if let Some(b) = self.b.block.buttons.get_mut(l) {
                    b.drawflag = draw::TEXT_LEFT;
                }
            } else {
                self.separator(column, 1.0, Separator::Auto);
            }
        }
    }

    /// `item_with_label`: a property behind its name. `search` makes it a field to search in.
    #[allow(clippy::too_many_arguments)]
    fn with_label(
        &mut self,
        layout: LayoutId,
        name: &str,
        icon: Icon,
        link: &Link,
        id: PropId,
        [hint, h]: [i32; 2],
        flags: u32,
        kind: Option<ButtonType>,
    ) -> Option<usize> {
        let p = self.rna.brna.prop(id);
        let unit = self.unit_size();
        let split = self.b.use_property_split(layout);
        let decorate = split && self.b.use_property_decorate(layout) && !self.b.decorate_no_pad(layout);
        self.set_current(layout);
        let mut sub = layout;
        let mut behind = None;
        let mut w = hint;
        if !name.is_empty() || decorate {
            let align = self.b.is_aligned(layout);
            sub = self.b.row(layout, align);
            self.b.set_space(sub, 0);
            self.set_current(sub);
        }
        if !name.is_empty() {
            if split {
                behind = self.name_label(layout, name, Icon::NONE);
            } else {
                let label = if self.b.varies(layout) {
                    w = unit * 5;
                    self.b.text_icon_width(layout, name, Icon::NONE, Pad::NONE)
                } else {
                    hint / 3
                };
                self.add(ButtonType::Label, name, Icon::NONE, rect_at([0; 2], [label, h]));
            }
        }
        let button;
        if matches!(p.subtype, PROP_FILEPATH | PROP_DIRPATH) {
            let row = self.b.row(sub, true);
            self.set_current(row);
            let want = Want { text: Some(""), icon, at: [0; 2], size: [w - unit, h], kind };
            button = self.auto_button(link.clone(), want);
            let relative = p.flag & PROP_PATH_SUPPORTS_BLEND_RELATIVE != 0;
            if let Some(b) = button.and_then(|i| self.b.block.buttons.get_mut(i))
                && !relative
                && b.drawstr.starts_with("//")
            {
                b.flag |= flag::REDALERT;
            }
            if flags & item::PATH_NO_OPEN_BUTTON == 0 {
                let editable = self.ok(self.rna.is_editable(&link.ptr, link.prop)).is_none_or(|e| e.0);
                let icon = if editable { Icon::FILEBROWSER } else { Icon::FOLDER_REDIRECT };
                let i = self.add(ButtonType::But, "", icon, rect_at([0; 2], [unit, h]));
                if let Some(b) = self.b.block.buttons.get_mut(i) {
                    let what = if p.subtype == PROP_DIRPATH { "directory" } else { "file" };
                    b.operation = Some(Box::new(Operation {
                        name: format!("buttons.{what}_browse"),
                        context: "INVOKE_DEFAULT".to_owned(),
                        properties: Vec::new(),
                    }));
                }
            }
        } else if flags & (item::EVENT | item::FULL_EVENT) != 0 {
            // What a key is called waits for the keymaps.
            let kind = if flags & item::EVENT != 0 { ButtonType::KeyEvent } else { ButtonType::HotkeyEvent };
            button = self.define_property(kind, Some(name), Icon::NONE, rect_at([0; 2], [w, h]), link.clone(), 0);
        } else {
            let text = if p.type_ == PROP_ENUM && flags & item::ICON_ONLY == 0 { None } else { Some("") };
            button = self.auto_button(link.clone(), Want { text, icon, at: [0; 2], size: [w, h], kind });
            if flags & item::TEXT_RIGHT != 0
                && let Some(i) = button
            {
                self.set_drawflag(i, draw::TEXT_RIGHT, draw::TEXT_LEFT);
            }
        }
        if flags & item::IMMEDIATE != 0
            && let Some(i) = button
        {
            self.set_flag(i, flag::ACTIVATE_ON_INIT);
        }
        if decorate {
            // Lines up with the dots of others.
            self.label(behind.unwrap_or(sub), "", Icon::BLANK1);
        }
        self.set_current(layout);
        button
    }

    /// `Layout::prop_search`: a property whose value is looked for in a collection.
    #[allow(clippy::too_many_arguments)]
    pub fn property_search(
        &mut self,
        layout: LayoutId,
        ptr: &PointerRna,
        prop: PropRef,
        among: &Link,
        text: Option<&str>,
        icon: Icon,
        suggestions: bool,
    ) {
        let Some(id) = self.ok(self.rna.definition(ptr, prop)) else { return };
        let Some(all) = self.ok(self.rna.definition(&among.ptr, among.prop)) else { return };
        let p = self.rna.brna.prop(id);
        if !matches!(p.type_, PROP_POINTER | PROP_STRING | PROP_ENUM)
            || self.rna.brna.prop(all).type_ != PROP_COLLECTION
        {
            return self.problem(format!("prop_search(): {} can't be searched for", p.identifier));
        }
        let mut icon = icon;
        if icon == Icon::NONE {
            let of = if p.type_ == PROP_POINTER { (ptr, id) } else { (&among.ptr, all) };
            let t = self.ok(self.rna.property_pointer_type(of.0, of.1)).flatten();
            icon = Icon(t.map_or(0, |t| self.rna.brna.srna(t).icon) as u16);
        }
        let mut name = text.map(str::to_owned).or_else(|| self.ok(self.rna.ui_name(ptr, prop))).unwrap_or_default();
        if !self.b.use_property_split(layout) {
            name = with_colon(&name);
        }
        let link = Link { ptr: ptr.clone(), prop, index: 0 };
        let [w, h] = self.property_size(layout, &name, icon, &link, id, false, false);
        let size = [w + self.unit_size(), h];
        let made = self.with_label(layout, &name, icon, &link, id, size, 0, Some(ButtonType::SearchMenu));
        let clears = can_be_cleared(p);
        let is_enum = p.type_ == PROP_ENUM;
        let Some(i) = made else { return };
        if let Some(b) = self.b.block.buttons.get_mut(i) {
            b.make_search(clears, true);
            b.search_in = Some(Box::new(among.clone()));
            b.suggestions = suggestions;
            if is_enum {
                b.str.clear();
            }
        }
        self.update(i);
    }
}

/// Ending a block.
impl Items<'_, '_> {
    /// The first part of `block_end_ex`: the small buttons at the end of fields
    /// (`but_predefined_extra_operator_icons_add`). The states that come from keyframes wait for the
    /// animation data.
    pub fn finish(&mut self) {
        self.update_decorators();
        for i in 0..self.b.block.buttons.len() {
            let Some(b) = self.b.block.buttons.get(i) else { continue };
            let clears = b.has(flag::VALUE_CLEAR);
            let icon = match b.kind {
                ButtonType::Text if clears && !b.drawstr.is_empty() => Icon::PANEL_CLOSE,
                ButtonType::SearchMenu if clears && !b.drawstr.is_empty() => Icon::PANEL_CLOSE,
                ButtonType::SearchMenu if clears && self.picks_in_view(b) => Icon::EYEDROPPER,
                _ => continue,
            };
            if let Some(b) = self.b.block.buttons.get_mut(i) {
                b.extra_icons.push(super::button::ExtraIcon { icon, highlighted: false, disabled: false });
            }
        }
    }

    /// `button_anim_decorate_update_from_flag`: a decorator shows what its button's property has.
    fn update_decorators(&mut self) {
        let buttons = &mut self.b.block.buttons;
        for i in 0..buttons.len() {
            let Some(d) = buttons.get(i).filter(|b| b.kind == ButtonType::Decorator) else { continue };
            let Some(link) = d.link.as_deref() else { continue };
            // The nearest one before it, then from the end.
            let mut others = (0..i).rev().chain((i + 1..buttons.len()).rev()).filter_map(|n| buttons.get(n));
            let of = others.find(|b| {
                b.kind != ButtonType::Decorator
                    && b.link
                        .as_deref()
                        .is_some_and(|l| l.prop == link.prop && l.index == link.index && l.ptr.data == link.ptr.data)
            });
            let Some(state) = of.map(|b| b.flag) else { continue };
            let icon = if state & flag::DRIVEN != 0 {
                Icon::DECORATE_DRIVER
            } else if state & flag::ANIMATED_KEY != 0 {
                Icon::DECORATE_KEYFRAME
            } else if state & flag::ANIMATED != 0 {
                Icon::DECORATE_ANIMATE
            } else if state & flag::OVERRIDDEN != 0 {
                Icon::DECORATE_OVERRIDE
            } else {
                Icon::DECORATE
            };
            let copied = flag::DISABLED | flag::INACTIVE;
            if let Some(d) = buttons.get_mut(i) {
                d.icon = icon;
                d.flag = d.flag & !copied | state & copied;
            }
        }
    }

    /// `but_icon_extra_is_visible_search_eyedropper`: an object, or data of one.
    fn picks_in_view(&self, b: &super::button::Button) -> bool {
        const PICKED: [&str; 16] = [
            "Object",
            "Mesh",
            "Curve",
            "MetaBall",
            "Light",
            "Speaker",
            "LightProbe",
            "Camera",
            "Lattice",
            "Armature",
            "Curves",
            "PointCloud",
            "Volume",
            "GreasePencil",
            "Annotation",
            "SurfaceCurve",
        ];
        let Some(l) = &b.link else { return false };
        let id = self.ok(self.rna.definition(&l.ptr, l.prop));
        // A name that is searched for points at nothing (`RNA_UnknownType`).
        let to = id.and_then(|id| self.rna.property_pointer_type(&l.ptr, id).ok().flatten());
        to.is_some_and(|t| PICKED.contains(&&*self.rna.brna.srna(t).identifier))
    }
}
