// SPDX-FileCopyrightText: 2023-2025 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Tree views in a layout, and the shape keys of an object in one.
//!
//! Ported from editors/interface/views/tree_view.cc, abstract_view.cc, abstract_view_item.cc and
//! interface_view.cc, the parts of interface_ops.cc that work on views, and
//! editors/object/interface_template_shape_key_tree.cc (v5.3.1). Not ported: items within items, and what only
//! they have (indents, lines, opening and closing).

use super::button::{ButtonType, Emboss, Extra, block_flag, flag};
use super::items::{Items, Link, Separator, item};
use super::layout::{LayoutAlign, LayoutId};
use super::property::{WHOLE, rect_at};
use super::templates::list_item_padding;
use super::view2d::scroll_width;
use crate::context::list_items;
use blenfont::Icon;
use blenlib::fnmatch::fnmatch_casefold;
use blenlib::string_utils::strcasecmp_natural;
use dna::{uiViewState, uiViewStateLink};
use rna::{Data, DataPtr, PointerRna, Res, RnaData};
use std::mem::offset_of;

const MIN_ROWS: i32 = 4;
/// `uiViewState::flag`.
const SHOW_FILTER_OPTIONS: u16 = 1 << 0;
const SORT_ALPHA: u16 = 1 << 1;
const FILTER_INVERT: u16 = 1 << 2;
/// The name of the shape keys' view.
pub const SHAPE_KEYS: &str = "Shape Key Tree View";

/// What a button of a view shows or changes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ViewPart {
    /// The row of an item, by its place in [`ViewState::items`].
    Item(usize),
    /// The field an item's name is typed into.
    Rename,
    Scroll,
    Grip,
    /// The arrow that shows the search and what is beside it.
    Options,
    Search,
    Invert,
    SortAlpha,
    Order,
}

/// What an `AbstractTreeViewItem` keeps from one drawing to the next.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ItemState {
    pub label: String,
    /// What it stands for, and its number there. None for what only fills the view.
    pub data: Option<(DataPtr, usize)>,
    pub is_active: bool,
    pub is_selected: bool,
    pub is_renaming: bool,
    /// Return makes it active (`is_highlighted_search_`).
    pub is_highlighted: bool,
    pub is_visible: bool,
}

/// A name that is typed (`AbstractView::rename_buffer_`).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Rename {
    /// The field was there when the view was drawn last.
    pub is_shown: bool,
    /// The field was left without a new name: the next drawing ends the renaming.
    pub is_left: bool,
}

/// `AbstractTreeView`: what it keeps from one drawing to the next.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ViewState {
    pub idname: String,
    /// The data the view is of.
    pub of: Option<DataPtr>,
    /// Pixels; the rows follow from it.
    pub custom_height: i32,
    pub scroll: i32,
    pub show_options: bool,
    pub sort_alpha: bool,
    pub invert: bool,
    /// `TreeViewSortOrder`: as it is, reversed, reversed with all that is within.
    pub order: u8,
    pub search: String,
    pub rename: Option<Rename>,
    pub items: Vec<ItemState>,
    /// How many are shown, with those that only fill the view.
    pub tot_items: i32,
    prev_filter: String,
    /// Off for one that comes from a file.
    is_drawn: bool,
}

/// `ViewScrollDirection` and `PageScrollDirection`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Up,
    Down,
    Top,
    Bottom,
}

/// `BLI_strncpy_ensure_pad` with a star, for a buffer of 256.
fn padded(search: &str) -> String {
    if search.is_empty() {
        return String::new();
    }
    let before = if search.starts_with('*') { "" } else { "*" };
    let after = if search.ends_with('*') { "" } else { "*" };
    format!("{before}{search}{after}")
}

impl ViewState {
    /// `persistent_state_apply`: what a file has of a view. `height`: a row's.
    #[must_use]
    pub fn from_file(idname: &str, s: &uiViewState, scale: f32, height: i32) -> ViewState {
        let rows = ((s.custom_height as f32 * scale + 0.5).floor() as i32 / height.max(1)).max(MIN_ROWS);
        ViewState {
            idname: idname.to_owned(),
            custom_height: if s.custom_height == 0 { 0 } else { rows * height },
            scroll: s.scroll_offset,
            show_options: s.flag & SHOW_FILTER_OPTIONS != 0,
            sort_alpha: s.flag & SORT_ALPHA != 0,
            invert: s.flag & FILTER_INVERT != 0,
            order: s.invert_sort_type,
            search: dna::str_of(&s.search_string).into_owned(),
            ..ViewState::default()
        }
    }

    /// `persistent_state`.
    fn to_file(&self, scale: f32) -> uiViewState {
        let mut s: uiViewState = bytemuck::Zeroable::zeroed();
        s.custom_height = (self.custom_height as f32 * (1.0 / scale)) as i32;
        s.scroll_offset = self.scroll;
        s.flag = if self.show_options { SHOW_FILTER_OPTIONS } else { 0 }
            | if self.sort_alpha { SORT_ALPHA } else { 0 }
            | if self.invert { FILTER_INVERT } else { 0 };
        s.invert_sort_type = self.order;
        for (to, from) in s.search_string.iter_mut().zip(self.search.bytes().take(255)) {
            *to = from;
        }
        s
    }

    /// `tot_visible_row_count`.
    #[must_use]
    pub fn rows(&self, height: i32) -> i32 {
        ((self.custom_height as f32 / height as f32 + 0.5).floor() as i32).max(MIN_ROWS)
    }

    /// The items that are shown, from the first to the last.
    pub fn visible(&self) -> impl Iterator<Item = (usize, &ItemState)> {
        self.items.iter().enumerate().filter(|(_, i)| i.is_visible)
    }

    #[must_use]
    pub fn active(&self) -> Option<usize> {
        self.items.iter().rposition(|i| i.is_active)
    }

    /// `AbstractViewItem::set_state_active`: whether it wasn't active before.
    pub fn activate(&mut self, item: usize) -> bool {
        if self.items.get(item).is_none_or(|i| i.is_active) {
            return false;
        }
        for (n, i) in self.items.iter_mut().enumerate() {
            // Only the active one is deselected, others when something is pressed.
            i.is_selected &= !i.is_active;
            i.is_active = n == item;
        }
        true
    }

    /// `scroll_active_into_view`.
    pub fn scroll_to_active(&mut self, to_center: bool, height: i32) {
        let rows = self.rows(height);
        let Some(at) = self.visible().position(|(_, i)| i.is_active) else { return };
        let at = at as i32;
        if to_center {
            self.scroll = (at - (rows - 1) / 2).min(self.tot_items - rows).max(0);
        } else if at < self.scroll {
            self.scroll = at;
        } else if at > self.scroll + rows - 1 {
            self.scroll = (at - rows + 1).max(0);
        }
    }

    /// `page_scroll`.
    pub fn page(&mut self, page: Page, height: i32) {
        let rows = self.rows(height);
        if rows >= self.tot_items {
            return;
        }
        self.scroll = match page {
            Page::Up => (self.scroll - rows).max(0),
            Page::Down => (self.scroll + rows).min(self.tot_items),
            Page::Top => 0,
            Page::Bottom => self.tot_items,
        };
    }

    /// `navigate_up` and `navigate_down` from the active item, or the first that is shown.
    #[must_use]
    pub fn navigate(&self, up: bool) -> Option<usize> {
        let all: Vec<_> = self.visible().map(|(n, i)| (n, i.is_active)).collect();
        let at = all.iter().position(|i| i.1);
        let from = at.or(if all.is_empty() { None } else { Some(0) })?;
        let to = match at {
            None => from,
            // Above the first there is nothing.
            Some(at) if up => at.checked_sub(1)?,
            Some(at) => (at + 1).min(all.len() - 1),
        };
        all.get(to).map(|i| i.0)
    }

    /// `AbstractView::filter`.
    fn filter(&mut self) {
        let filter = padded(&self.search);
        let changed = filter != self.prev_filter;
        let mut has_highlight = false;
        for i in &mut self.items {
            i.is_visible = filter.is_empty() || fnmatch_casefold(filter.as_bytes(), i.label.as_bytes()) != self.invert;
            if changed {
                i.is_highlighted = i.is_visible && !has_highlight;
                has_highlight |= i.is_highlighted;
            }
        }
        self.prev_filter = filter;
    }
}

/// `block_view_persistent_state_restore`: the views a region has in its file.
pub fn views_of_region(data: &dyn RnaData, region: DataPtr, scale: f32, height: i32) -> Vec<ViewState> {
    let Ok(list) = data.dna::<dna::ARegion>(region).map(|r| r.view_states) else { return Vec::new() };
    let all = list_items(data, region, &list);
    let all = all.into_iter().filter_map(|l| data.dna::<uiViewStateLink>(l).ok());
    all.map(|l| ViewState::from_file(&dna::str_of(&l.idname), &l.state, scale, height)).collect()
}

/// `block_views_end`: keeps a view with its region, as files have it.
pub fn view_to_region(data: &mut dyn RnaData, region: DataPtr, view: &ViewState, scale: f32) -> Res<()> {
    let state = view.to_file(scale);
    let list = data.dna::<dna::ARegion>(region)?.view_states;
    let all = list_items(data, region, &list);
    let named =
        |at: &&DataPtr| data.dna::<uiViewStateLink>(**at).is_ok_and(|l| *dna::str_of(&l.idname) == *view.idname);
    if let Some(at) = all.iter().find(named).copied() {
        data.dna_mut::<uiViewStateLink>(at)?.state = state;
        return Ok(());
    }
    // New ones come first.
    let mut new: uiViewStateLink = bytemuck::Zeroable::zeroed();
    for (to, from) in new.idname.iter_mut().zip(view.idname.bytes().take(63)) {
        *to = from;
    }
    new.state = state;
    new.next = list.first_;
    let at = data.alloc(region, <uiViewStateLink as dna::DnaStruct>::SDNA_INDEX, bytemuck::bytes_of(&new));
    if let Some(first) = all.first() {
        data.dna_mut::<uiViewStateLink>(*first)?.prev = at.addr;
    }
    let region: &mut dna::ARegion = data.dna_mut(region)?;
    region.view_states.first_ = at.addr;
    if all.is_empty() {
        region.view_states.last_ = at.addr;
    }
    Ok(())
}

/// `padded_item_height`.
#[must_use]
pub fn item_height(unit: i32, buttonspacey: i32) -> i32 {
    unit + buttonspacey
}

/// Puts what an item shows into its row.
type BuildRow<'a, 'b, 'r> = Box<dyn Fn(&mut Items<'b, 'r>, LayoutId) + 'a>;

/// `AbstractTreeViewItem`, as a view is built.
pub struct TreeItem<'a, 'b, 'r> {
    pub label: String,
    pub data: DataPtr,
    pub should_be_active: bool,
    pub should_be_selected: bool,
    pub build_row: BuildRow<'a, 'b, 'r>,
}

/// `TreeViewLayoutBuilder::build_row` for item `n` of the last view.
fn build_row<'b, 'r>(
    i: &mut Items<'b, 'r>,
    column: LayoutId,
    height: i32,
    view: usize,
    (n, state): (usize, &ItemState),
    is_renaming: Option<bool>,
    build: Option<&TreeItem<'_, 'b, 'r>>,
) {
    let unit = i.b.ui.unit();
    let previous = i.b.block.emboss;
    let over = i.b.overlap(column);
    if build.is_none() {
        i.b.set_active(over, false);
    }
    let row = i.b.row(over, false);
    i.b.set_emboss(row, if build.is_some() { Emboss::Emboss } else { Emboss::None });
    i.set_current(row);
    let b = i.add(ButtonType::ViewItem, "", Icon::NONE, rect_at([0; 2], [unit * 10, height]));
    if let Some(b) = i.b.block.buttons.get_mut(b) {
        b.flag |= if state.is_active { flag::SELECT } else { 0 };
        b.view = Some((view, ViewPart::Item(n)));
        b.extra =
            Extra::ViewItem { active: state.is_active, selected: state.is_selected, draw_width: 0, draw_height: 0 };
    }
    i.b.block.emboss = Emboss::NoneOrStatus;

    let content = i.b.column(over, true);
    let margin = (height - unit) / 2;
    if margin > 0 {
        i.set_current(content);
        i.add(ButtonType::Label, "", Icon::NONE, rect_at([0; 2], [unit, margin]));
    }
    let row = i.b.row(content, true);
    list_item_padding(i, row);
    // `add_indent`, in a flat list.
    let indent = i.b.row(row, true);
    i.b.set_fixed_size(indent, true);
    i.set_current(indent);
    i.add(ButtonType::Sepr, "", Icon::NONE, rect_at([0; 2], [0, 0]));
    i.set_current(row);
    match (is_renaming, build) {
        // `add_rename_button`; when its field was left, there is nothing in the row once.
        (Some(is_open), _) => {
            let emboss = std::mem::replace(&mut i.b.block.emboss, Emboss::Emboss);
            let inner = i.b.row(row, false);
            i.set_current(inner);
            if is_open {
                let b = i.add(ButtonType::Text, "", Icon::NONE, rect_at([0; 2], [unit * 10, unit]));
                if let Some(b) = i.b.block.buttons.get_mut(b) {
                    b.view = Some((view, ViewPart::Rename));
                    b.drawstr.clone_from(&state.label);
                }
            }
            i.b.block.emboss = emboss;
            i.set_current(row);
        }
        (None, Some(one)) => {
            let first = i.b.block.buttons.len();
            (one.build_row)(i, row);
            if state.is_active {
                // `layout_list_set_labels_active`
                for b in i.b.block.buttons.iter_mut().skip(first).filter(|b| b.flag & flag::LIST_ITEM != 0) {
                    b.flag |= flag::SELECT;
                }
            }
        }
        (None, None) => {
            i.label(row, "", Icon::NONE);
        }
    }
    list_item_padding(i, row);
    i.b.block.emboss = previous;
}

/// `TreeViewBuilder::build_tree_view` with `rows` for its height at first.
pub fn build_tree_view<'b, 'r>(
    i: &mut Items<'b, 'r>,
    layout: LayoutId,
    idname: &str,
    of: Option<DataPtr>,
    rows: i32,
    items: Vec<TreeItem<'_, 'b, 'r>>,
) {
    let unit = i.b.ui.unit();
    let height = item_height(unit, i32::from(i.b.style.buttonspacey));
    let mut v = i.old_views.iter().find(|v| v.idname == idname).cloned().unwrap_or_default();
    (v.idname, v.of) = (idname.to_owned(), of);
    if v.custom_height == 0 {
        v.custom_height = rows * height;
    }

    // `update_from_old`: items are the same if their names are.
    let old = std::mem::take(&mut v.items);
    for (n, one) in items.iter().enumerate() {
        let same = old.iter().find(|o| v.is_drawn && o.label == one.label).cloned().unwrap_or_default();
        v.items.push(ItemState { label: one.label.clone(), data: Some((one.data, n)), is_visible: true, ..same });
    }
    v.is_drawn = true;
    // `change_state_delayed`
    let mut scroll_to_active = false;
    for (n, one) in items.iter().enumerate() {
        let before = v.items.get(n).is_some_and(|i| i.is_active);
        if one.should_be_active {
            v.activate(n);
        }
        if let Some(i) = v.items.get_mut(n) {
            i.is_active = one.should_be_active;
            i.is_selected = one.should_be_selected;
            scroll_to_active |= before != i.is_active;
        }
    }
    if v.sort_alpha {
        v.items.sort_by(|a, b| strcasecmp_natural(&a.label, &b.label));
    }
    if v.order != 0 {
        v.items.reverse();
    }
    v.filter();
    // `ensure_min_rows_items`
    let shown = v.rows(height);
    let count = v.visible().count() as i32;
    for _ in count..shown {
        v.items.push(ItemState { is_visible: true, ..ItemState::default() });
    }
    v.tot_items = count.max(shown);
    v.scroll = v.scroll.clamp(0, v.tot_items - shown);
    if scroll_to_active {
        v.scroll_to_active(false, height);
    }

    // `TreeViewLayoutBuilder::build_from_tree`
    let number = i.b.block.views.len();
    i.b.block.flag |= block_flag::LIST_ITEM;
    let around = i.b.boxed(layout);
    let col = i.b.column(around, true);
    let row = i.b.row(col, false);
    let column = i.b.column(row, true);
    let mut rename = v.rename.take();
    let mut has_field = false;
    if i.b.width_of(column) >= (40.0 * i.b.ui.scale()) as i32 {
        let first = usize::try_from(v.scroll).unwrap_or(0);
        for (n, state) in v.visible().skip(first).take(shown as usize) {
            let is_open = match &rename {
                Some(r) if state.is_renaming => Some(!(r.is_shown && r.is_left)),
                _ => None,
            };
            has_field |= is_open == Some(true);
            build_row(i, column, height, number, (n, state), is_open, state.data.and_then(|d| items.get(d.1)));
            if is_open == Some(false) {
                rename = None;
            }
        }
    }
    if rename.is_none() {
        for one in &mut v.items {
            one.is_renaming = false;
        }
    }
    v.rename = rename.map(|_| Rename { is_shown: has_field, is_left: false });

    v.custom_height = shown * height;
    let part = |i: &mut Items<'b, 'r>, kind, icon, size, part, on: bool, tip: &str| {
        let b = i.add(kind, "", icon, rect_at([0; 2], size));
        if let Some(b) = i.b.block.buttons.get_mut(b) {
            b.view = Some((number, part));
            b.flag |= if on { flag::SELECT } else { 0 };
            b.iconadd = i16::from(on && kind == ButtonType::IconToggleN);
            b.tip = (!tip.is_empty()).then(|| tip.to_owned());
        }
        b
    };
    if v.tot_items > shown {
        let at = i.b.column(row, false);
        i.set_current(at);
        let size = [scroll_width(i.b.ui.user) as i32, v.custom_height];
        let b = part(i, ButtonType::Scroll, Icon::NONE, size, ViewPart::Scroll, false, "");
        if let Some(b) = i.b.block.buttons.get_mut(b) {
            b.value = f64::from(v.scroll);
            (b.hardmin, b.hardmax) = (0.0, (v.tot_items - shown) as f32);
            (b.softmin, b.softmax) = (b.hardmin, b.hardmax);
            b.extra = Extra::Scroll { visual_height: shown as f32 };
        }
    }

    // What is under the rows: the arrow that shows the search, and the grip.
    let bottom = i.b.row(col, false);
    i.set_current(bottom);
    let emboss = std::mem::replace(&mut i.b.block.emboss, Emboss::None);
    let half = (unit as f32 * 0.5) as i32;
    let arrow = Icon::DISCLOSURE_TRI_DOWN;
    part(i, ButtonType::IconToggleN, arrow, [unit, half], ViewPart::Options, !v.show_options, "");
    i.b.block.emboss = Emboss::Emboss;
    let at = i.b.column(bottom, false);
    i.set_current(at);
    part(i, ButtonType::Grip, Icon::GRIP, [unit * 10, half], ViewPart::Grip, false, "");
    if v.show_options {
        let row = i.b.row(col, true);
        i.set_current(row);
        let b = part(i, ButtonType::Text, Icon::VIEWZOOM, [unit * 10, unit], ViewPart::Search, false, "");
        if let Some(b) = i.b.block.buttons.get_mut(b) {
            b.flag |= flag::TEXTEDIT_UPDATE | flag::VALUE_CLEAR;
            b.drawstr.clone_from(&v.search);
            b.placeholder = Some("Search".to_owned());
        }
        let tip = "Invert search results (Show items that don't match the search string)";
        let size = [unit; 2];
        part(i, ButtonType::Toggle, Icon::ARROW_LEFTRIGHT, size, ViewPart::Invert, v.invert, tip);
        i.separator(row, 1.0, Separator::Auto);
        let tip = "Sort items alphabetically";
        part(i, ButtonType::Toggle, Icon::SORTALPHA, size, ViewPart::SortAlpha, v.sort_alpha, tip);
        let icon = match v.order {
            1 => Icon::DOWNARROW_HLT,
            2 => Icon::SORT_ASC,
            _ => Icon::SORT_DESC,
        };
        part(i, ButtonType::Toggle, icon, size, ViewPart::Order, v.order != 0, "Reverse the order of items");
    }
    i.b.block.emboss = emboss;
    i.set_current(layout);
    i.b.block.flag &= !block_flag::LIST_ITEM;
    i.b.block.views.push(v);
}

/// `BKE_key_from_object`.
fn key_of(main: &dyn RnaData, object: DataPtr) -> Option<DataPtr> {
    let data = main.follow(object.offset(offset_of!(dna::Object, data))).ok()??;
    let member = match dna::str_of(&main.dna::<dna::ID>(data).ok()?.name).get(..2)? {
        "ME" => offset_of!(dna::Mesh, key),
        "CU" => offset_of!(dna::Curve, key),
        "LT" => offset_of!(dna::Lattice, key),
        _ => return None,
    };
    main.follow(data.offset(member)).ok()?
}

/// `template_tree`: `UILayout.template_shape_key_tree`, for the object in the context.
pub fn shape_keys(i: &mut Items<'_, '_>, layout: LayoutId, object: &PointerRna) {
    /// `Key.type`, `KeyBlock.flag`.
    const KEY_NORMAL: u8 = 0;
    const KEYBLOCK_MUTE: i16 = 1 << 0;
    const KEYBLOCK_SEL: i16 = 1 << 1;
    let rna = i.rna;
    let (&Data::Dna(at), Ok(main)) = (&object.data, rna.main()) else { return };
    let Ok(ob) = main.dna::<dna::Object>(at) else { return };
    let key = key_of(main, at).and_then(|k| Some((k, main.dna::<dna::Key>(k).ok()?)));
    let type_ = rna.brna.struct_find("ShapeKey");
    let blocks = key.map_or_else(Vec::new, |(at, key)| list_items(main, at, &key.block));
    let mut items = Vec::with_capacity(blocks.len());
    for (index, block) in blocks.into_iter().enumerate() {
        let (Ok(kb), Some((key_at, key)), Some(type_)) = (main.dna::<dna::KeyBlock>(block), key, type_) else {
            continue;
        };
        let ptr = PointerRna::new(Some(key_at), type_, Data::Dna(block));
        items.push(TreeItem {
            label: dna::str_of(&kb.name).into_owned(),
            data: block,
            should_be_active: usize::try_from(ob.shapenr) == Ok(index + 1),
            should_be_selected: kb.flag & KEYBLOCK_SEL != 0,
            build_row: Box::new(move |i, row| {
                i.label_ex(row, &dna::str_of(&kb.name), Icon::SHAPEKEY_DATA, false, false);
                let sub = i.b.row(row, true);
                i.b.set_alignment(sub, LayoutAlign::Right);
                i.b.set_use_property_decorate(sub, false);
                let mut property = |name: &str| {
                    if let Ok(Some(prop)) = i.rna.struct_find_property(&ptr, name) {
                        let link = Link { ptr: ptr.clone(), prop, index: WHOLE };
                        i.property(sub, &link, 0, item::ICON_ONLY, None, Icon::NONE, None);
                    }
                };
                if key.r#type == KEY_NORMAL {
                    property("frame");
                } else if index > 0 {
                    property("value");
                }
                property("mute");
                property("lock_shape");
                if kb.flag & KEYBLOCK_MUTE != 0 {
                    i.b.set_active(row, false);
                }
            }),
        });
    }
    build_tree_view(i, layout, SHAPE_KEYS, Some(at), 4, items);
}
