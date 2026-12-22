// SPDX-FileCopyrightText: 2023-2025 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Tree views in a layout, and the shape keys of an object in one.
//!
//! Ported from `TreeViewLayoutBuilder` of editors/interface/views/tree_view.cc and from
//! editors/object/interface_template_shape_key_tree.cc (v5.3.1). A view is as it is when it is shown for
//! the first time: what is kept of it from one drawing to the next (its height, where it is scrolled to,
//! its search) and what clicks do to it aren't there yet, nor are items within items.

use super::button::{ButtonType, Emboss, Extra, block_flag, flag};
use super::items::{Items, Link, item};
use super::layout::{LayoutAlign, LayoutId};
use super::property::{WHOLE, rect_at};
use super::view2d::scroll_width;
use crate::context::list_items;
use blenfont::Icon;
use rna::{Data, DataPtr, PointerRna, RnaData};

/// Puts what an item shows into its row.
type BuildRow<'a, 'b, 'r> = Box<dyn Fn(&mut Items<'b, 'r>, LayoutId) + 'a>;

/// `AbstractTreeViewItem`.
pub struct TreeItem<'a, 'b, 'r> {
    pub is_active: bool,
    pub is_selected: bool,
    /// Off for what only fills the view.
    pub is_interactive: bool,
    /// `build_row`.
    pub build_row: BuildRow<'a, 'b, 'r>,
}

/// `uiLayoutListItemAddPadding`.
fn add_padding(i: &mut Items<'_, '_>, row: LayoutId) {
    let width = (5.0 * i.b.ui.scale()) as i32;
    let sub = i.b.row(row, true);
    i.b.set_fixed_size(sub, true);
    i.set_current(sub);
    i.add(ButtonType::Sepr, "", Icon::NONE, rect_at([0; 2], [width, 0]));
    i.set_current(row);
}

/// `TreeViewLayoutBuilder::build_row`.
fn build_row<'b, 'r>(i: &mut Items<'b, 'r>, column: LayoutId, height: i32, one: &TreeItem<'_, 'b, 'r>) {
    let (unit, scale) = (i.b.ui.unit(), i.b.ui.scale());
    if i.b.width_of(column) < (40.0 * scale) as i32 {
        return;
    }
    let previous = i.b.block.emboss;
    let over = i.b.overlap(column);
    if !one.is_interactive {
        i.b.set_active(over, false);
    }
    let row = i.b.row(over, false);
    i.b.set_emboss(row, if one.is_interactive { Emboss::Emboss } else { Emboss::None });
    i.set_current(row);
    let b = i.add(ButtonType::ViewItem, "", Icon::NONE, rect_at([0; 2], [unit * 10, height]));
    if let Some(b) = i.b.block.buttons.get_mut(b) {
        b.flag |= if one.is_active { flag::SELECT } else { 0 };
        b.extra = Extra::ViewItem { active: one.is_active, selected: one.is_selected, draw_width: 0, draw_height: 0 };
    }
    i.b.block.emboss = Emboss::NoneOrStatus;

    let content = i.b.column(over, true);
    let margin = (height - unit) / 2;
    if margin > 0 {
        i.set_current(content);
        i.add(ButtonType::Label, "", Icon::NONE, rect_at([0; 2], [unit, margin]));
    }
    let row = i.b.row(content, true);
    add_padding(i, row);
    // `add_indent`, in a flat list.
    let indent = i.b.row(row, true);
    i.b.set_fixed_size(indent, true);
    i.set_current(indent);
    i.add(ButtonType::Sepr, "", Icon::NONE, rect_at([0; 2], [0, 0]));
    i.set_current(row);
    let first = i.b.block.buttons.len();
    (one.build_row)(i, row);
    if one.is_active {
        // `layout_list_set_labels_active`
        for b in i.b.block.buttons.iter_mut().skip(first).filter(|b| b.flag & flag::LIST_ITEM != 0) {
            b.flag |= flag::SELECT;
        }
    }
    add_padding(i, row);
    i.b.block.emboss = previous;
}

/// `TreeViewBuilder::build_tree_view` with `rows` for its height.
pub fn build_tree_view<'b, 'r>(i: &mut Items<'b, 'r>, layout: LayoutId, rows: usize, items: &[TreeItem<'_, 'b, 'r>]) {
    let unit = i.b.ui.unit();
    let height = unit + i32::from(i.b.style.buttonspacey);
    let in_list = i.b.block.flag & block_flag::LIST_ITEM;
    i.b.block.flag |= block_flag::LIST_ITEM;

    let around = i.b.boxed(layout);
    let col = i.b.column(around, true);
    let row = i.b.row(col, false);
    let column = i.b.column(row, true);
    for one in items.iter().take(rows) {
        build_row(i, column, height, one);
    }
    // `ensure_min_rows_items`
    let nothing = |i: &mut Items<'b, 'r>, row| {
        i.label(row, "", Icon::NONE);
    };
    for _ in items.len()..rows {
        let filler =
            TreeItem { is_active: false, is_selected: false, is_interactive: false, build_row: Box::new(nothing) };
        build_row(i, column, height, &filler);
    }
    let total = rows as i32 * height;
    if items.len() > rows {
        let at = i.b.column(row, false);
        i.set_current(at);
        let b = i.add(ButtonType::Scroll, "", Icon::NONE, rect_at([0; 2], [scroll_width(i.b.ui.user) as i32, total]));
        if let Some(b) = i.b.block.buttons.get_mut(b) {
            (b.hardmin, b.hardmax) = (0.0, (items.len() - rows) as f32);
            b.extra = Extra::Scroll { visual_height: rows as f32 };
        }
    }

    // What is under the rows: the arrow that shows the search, and the grip.
    let bottom = i.b.row(col, false);
    i.set_current(bottom);
    let emboss = std::mem::replace(&mut i.b.block.emboss, Emboss::None);
    let half = (unit as f32 * 0.5) as i32;
    let b = i.add(ButtonType::IconToggleN, "", Icon::DISCLOSURE_TRI_DOWN, rect_at([0; 2], [unit, half]));
    if let Some(b) = i.b.block.buttons.get_mut(b) {
        b.flag |= flag::SELECT;
    }
    i.b.block.emboss = Emboss::Emboss;
    let at = i.b.column(bottom, false);
    i.set_current(at);
    i.add(ButtonType::Grip, "", Icon::GRIP, rect_at([0; 2], [unit * 10, half]));
    i.b.block.emboss = emboss;
    i.set_current(layout);
    if in_list == 0 {
        i.b.block.flag &= !block_flag::LIST_ITEM;
    }
}

/// `BKE_key_from_object`.
fn key_of(main: &dyn RnaData, object: DataPtr) -> Option<DataPtr> {
    let data = main.follow(object.offset(std::mem::offset_of!(dna::Object, data))).ok()??;
    let member = match dna::str_of(&main.dna::<dna::ID>(data).ok()?.name).get(..2)? {
        "ME" => std::mem::offset_of!(dna::Mesh, key),
        "CU" => std::mem::offset_of!(dna::Curve, key),
        "LT" => std::mem::offset_of!(dna::Lattice, key),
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
            is_active: usize::try_from(ob.shapenr) == Ok(index + 1),
            is_selected: kb.flag & KEYBLOCK_SEL != 0,
            is_interactive: true,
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
    build_tree_view(i, layout, 4, &items);
}
