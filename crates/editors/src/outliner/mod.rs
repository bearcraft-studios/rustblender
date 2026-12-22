// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! The Outliner: a tree of what is in the scene, with switches for each line.
//!
//! Ported from space_outliner/outliner_draw.cc (v5.3.1) for the View Layer display. The columns for
//! modes and warnings wait for what they tell; names are edited once text fields are.

pub mod restrict;
pub mod select;
pub mod space_outliner;
mod stable_sort;
pub mod tree;

use crate::context::{Context, Reader};
use crate::interface::button::{Block, ButtonType, Emboss, Extra, draw, flag};
use crate::interface::items::{Items, Link};
use crate::interface::layout::{Builder, LayoutType};
use crate::interface::property::rect_at;
use crate::interface::style::{Align, Ui, float_color, style_scaled};
use crate::interface::theme::{Rgba8, ThemeColor, theme_space};
use crate::interface::widgets::{draw_block, draw_icon, theme_color};
use crate::regions::Place;
use blenfont::Icon;
use dna::{View2D, rcti, uiFontStyle};
use interface::list::{DrawList, corner, shadow};
use restrict::{Callback, Func};
use rna::{Data, DataPtr, PointerRna};
use tree::{EXCLUDE, OBJECT, Store, Tree, VISIBLE_IN_LAYER, filter, kind, store_flag};

/// `OL_Y_OFFSET`.
const Y_OFFSET: i32 = 2;
/// `SO_VIEW_LAYER`.
const VIEW_LAYER: i16 = 15;
/// `SO_MODE_COLUMN`.
const MODE_COLUMN: i16 = 1 << 6;
/// `SO_USERS_COLUMN`.
const USERS_COLUMN: i16 = 1 << 9;

/// The columns of switches (`SO_RESTRICT_*`).
mod column {
    pub const ENABLE: u8 = 1 << 0;
    pub const SELECT: u8 = 1 << 1;
    pub const HIDE: u8 = 1 << 2;
    pub const VIEWPORT: u8 = 1 << 3;
    pub const RENDER: u8 = 1 << 4;
    pub const HOLDOUT: u8 = 1 << 5;
    pub const INDIRECT_ONLY: u8 = 1 << 6;
}

/// `eOLDrawState`: how active something is.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
enum Lit {
    #[default]
    None,
    Normal,
    Active,
}

/// An icon in a row of what a closed line has inside.
#[derive(Clone, Debug)]
struct Inside {
    /// The element whose icon it shows (`TreeElement::xs` is set for it as it is drawn).
    element: usize,
    x: i32,
    icon: Icon,
    tag: i8,
    lit: Lit,
    count: usize,
}

/// A line as it is drawn.
#[derive(Clone, Debug)]
struct Line {
    /// Its place in the tree.
    element: usize,
    x: i32,
    y: i32,
    name: String,
    name_x: i32,
    /// Where the name ends (`TreeElement::xend`).
    xend: i32,
    color: Rgba8,
    faded: bool,
    /// `None`: it has nothing inside.
    open: Option<bool>,
    lit: Lit,
    /// A collection's own icon with its colour, which isn't a button.
    collection: Option<i8>,
    /// Icons behind the name of what it comes from or is linked to.
    marks: Vec<(i32, Icon)>,
    inside: Vec<Inside>,
    selected: bool,
    active: bool,
}

/// A line down from a collection or an object to what is in it.
#[derive(Clone, Copy, Debug)]
struct Branch {
    x: i32,
    top: i32,
    bottom: i32,
    dashed: bool,
    faded: bool,
    tag: i8,
}

/// The Outliner as it was laid out last.
pub struct Outliner {
    pub tree: Tree,
    pub block: Block,
    /// How far it reaches, for scrolling.
    pub reach: [i32; 2],
    /// What could not be shown, with how often.
    pub problems: Vec<(String, usize)>,
    lines: Vec<Line>,
    branches: Vec<Branch>,
    /// The width of the columns at the right.
    right: f32,
    /// The line under the pointer.
    hover: Option<usize>,
    /// The right edge of the view (`View2D::cur.xmax`) when it was laid out.
    cur_xmax: f32,
    /// Whether the mode column shows (`outliner_shows_mode_column`).
    mode_column: bool,
}

/// What is at a place of the view, as `outliner_find_item_at_y` and
/// `outliner_find_item_at_x_in_row` find it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pick {
    /// The element of the line.
    pub row: usize,
    /// The element to act on: the row's, or one whose icon is in the row of a closed line.
    pub element: usize,
    /// The icon stands for several elements merged into one.
    pub merged: bool,
    pub over_icon: bool,
    /// `outliner_item_is_co_over_name_icons`.
    pub over_name_icons: bool,
    /// `outliner_item_is_co_within_close_toggle`.
    pub in_toggle: bool,
}

/// The collections' switches that still count for what is inside (`RestrictPropertiesActive`).
#[derive(Clone, Copy)]
struct Counts {
    object_hide_viewport: bool,
    object_hide_select: bool,
    object_hide_render: bool,
    base_hide_viewport: bool,
    collection_hide_viewport: bool,
    collection_hide_select: bool,
    collection_hide_render: bool,
    layer_exclude: bool,
    layer_holdout: bool,
    layer_indirect_only: bool,
    layer_hide_viewport: bool,
    object_holdout: bool,
    object_indirect_only: bool,
    modifier_viewport: bool,
    modifier_render: bool,
    constraint: bool,
}

impl Counts {
    const ALL: Counts = Counts {
        object_hide_viewport: true,
        object_hide_select: true,
        object_hide_render: true,
        base_hide_viewport: true,
        collection_hide_viewport: true,
        collection_hide_select: true,
        collection_hide_render: true,
        layer_exclude: true,
        layer_holdout: true,
        layer_indirect_only: true,
        layer_hide_viewport: true,
        object_holdout: true,
        object_indirect_only: true,
        modifier_viewport: true,
        modifier_render: true,
        constraint: true,
    };
}

/// `OB_TYPE_IS_GEOMETRY`.
fn is_geometry(object_type: i16) -> bool {
    matches!(object_type, 1..=5 | 27..=30)
}

/// The order types of data come in when those of a kind are counted together
/// (`tree_element_id_type_to_index`): of the IDs, then of the objects' types.
fn merge_order(code: [u8; 2], object_type: i16) -> (usize, i16) {
    const ORDER: [&[u8; 2]; 32] = [
        b"LI", b"AC", b"GD", b"NT", b"VF", b"TX", b"SO", b"MS", b"IM", b"MC", b"TE", b"MA", b"LS", b"WO", b"CF", b"PA",
        b"KE", b"AR", b"ME", b"CU", b"MB", b"CV", b"PT", b"VO", b"LT", b"LA", b"CA", b"SK", b"LP", b"GP", b"OB", b"GR",
    ];
    // What isn't an ID is counted with collections.
    (ORDER.iter().position(|c| **c == code).unwrap_or(31), object_type)
}

/// `BLI_str_format_integer_unit`.
fn short_number(n: usize) -> String {
    let (mut v, mut order) = (n as f32, 0);
    while v >= 1000.0 && order < 3 {
        v /= 1000.0;
        order += 1;
    }
    let dot = n > 99_999 && v > 99.0;
    if dot {
        v /= 100.0;
        order += 1;
    }
    let unit = ["", "K", "M", "B"].get(order).copied().unwrap_or("");
    format!("{}{}{unit}", if dot { "." } else { "" }, v.floor() as i32)
}

/// What a tree's lines are made with.
struct Making<'t, 'a, 'r> {
    p: &'t Place<'a, 'r>,
    store: &'t Store,
    tree: &'t Tree,
    fs: uiFontStyle,
    right: f32,
    cur: dna::rctf,
}

impl Making<'_, '_, '_> {
    fn element(&self, at: usize) -> Option<&tree::Element> {
        self.tree.elements.get(at)
    }

    fn is_open(&self, at: usize) -> bool {
        self.element(at).is_some_and(|e| self.store.flag(e.store) & store_flag::CLOSED == 0)
    }

    fn base_flag(&self, base: Option<DataPtr>) -> i16 {
        let main = self.p.rna.main().ok();
        main.zip(base).and_then(|(m, b)| m.dna::<dna::Base>(b).ok()).map_or(0, |b| b.flag)
    }

    /// `element_should_draw_faded`.
    fn is_faded(&self, at: usize) -> bool {
        const VISIBLE: i16 = 1 << 4;
        let mut at = Some(at);
        while let Some(e) = at.and_then(|i| self.element(i)) {
            match e.kind {
                kind::SOME_ID if e.code == OBJECT => return self.base_flag(e.direct) & VISIBLE == 0 || e.outside,
                kind::LAYER_COLLECTION => {
                    let main = self.p.rna.main().ok();
                    let lc = main.zip(e.direct).and_then(|(m, d)| m.dna::<dna::LayerCollection>(d).ok());
                    return lc.is_some_and(|c| c.runtime_flag & VISIBLE_IN_LAYER == 0 || c.flag & EXCLUDE != 0);
                }
                _ => at = e.parent,
            }
        }
        false
    }

    /// The colour tag of a collection, -1 for none.
    fn tag(&self, e: &tree::Element) -> i8 {
        let main = self.p.rna.main().ok().filter(|_| e.kind == kind::LAYER_COLLECTION);
        main.zip(e.id).and_then(|(m, c)| m.dna::<dna::Collection>(c).ok()).map_or(-1, |c| c.color_tag)
    }

    /// `tree_element_active_state_get` and `tree_element_type_active_state_get`.
    fn lit(&self, at: usize) -> Lit {
        let a = &self.tree.active;
        let Some(e) = self.element(at) else { return Lit::None };
        let Ok(main) = self.p.rna.main() else { return Lit::None };
        let is = match e.kind {
            kind::SOME_ID => match &e.code {
                b"SC" => e.id == a.scene,
                b"MA" => self.is_active_material(at, e).unwrap_or(false),
                b"WO" => e.parent.and_then(|p| self.element(p)).is_none_or(|p| p.id == a.scene),
                b"CA" => a.camera.is_some() && self.tree.object_above(at) == a.camera,
                _ => false,
            },
            kind::MODIFIER => {
                const ACTIVE: i16 = 1 << 2;
                let m = e.direct.and_then(|d| main.dna::<dna::ModifierData>(d).ok());
                m.is_some_and(|m| m.flag & ACTIVE != 0)
            }
            kind::R_LAYER => e.direct == a.view_layer,
            // `tree_element_object_state_get`.
            kind::LINKED_OB => e.id.is_some() && e.id == a.object,
            kind::VIEW_COLLECTION_BASE | kind::LAYER_COLLECTION => e.direct.is_some() && e.direct == a.collection,
            _ => false,
        };
        if is { Lit::Normal } else { Lit::None }
    }

    /// `tree_element_active_material_get`.
    fn is_active_material(&self, at: usize, e: &tree::Element) -> Option<bool> {
        let main = self.p.rna.main().ok()?;
        let ob = self.tree.object_above(at).filter(|o| Some(*o) == self.tree.active.object)?;
        let o = main.dna::<dna::Object>(ob).ok()?;
        let bits = main.find(ob, o.matbits).filter(|_| !o.matbits.is_null())?;
        let bit: u8 = main.read(bits.offset(usize::try_from(e.index).ok()?)).ok()?;
        let in_object = self.element(e.parent?)?.code == OBJECT;
        Some(o.actcol == i32::from(e.index) + 1 && (bit != 0) == in_object)
    }

    /// `outliner_draw_tree_element`, up to what depends on the place scrolled to.
    fn line(&self, at: usize, depth: i32, start: i32, y: i32) -> Option<(Line, i32)> {
        let ui = &self.p.ui;
        let (unit, ufac) = (ui.unit(), ui.unit() as f32 / 20.0);
        let e = self.element(at)?;
        let ts = theme_space(ui.theme, ui.spacetype);
        let x = start + depth * unit;
        let flags = self.store.flag(e.store);
        let mut color = ts.text;
        let opaque = |c: Rgba8| [c[0], c[1], c[2], 255];
        let mut lit = Lit::None;
        if e.kind == kind::SOME_ID && e.code == OBJECT {
            let active = e.id.is_some() && e.id == self.tree.active.object;
            if active {
                lit = Lit::Active;
            }
            if self.base_flag(e.direct) & 1 != 0 {
                color = opaque(if active { ts.active_object } else { ts.selected_object });
            }
        } else {
            lit = self.lit(at);
            if lit != Lit::None && (e.kind != kind::SOME_ID || &e.code == b"SC") {
                color = opaque(ts.text_hi);
            }
        }
        let has_children = !e.children.is_empty() && e.kind != kind::VIEW_COLLECTION_BASE;
        let mut off = unit;
        let is_collection = matches!(e.kind, kind::LAYER_COLLECTION | kind::VIEW_COLLECTION_BASE);
        off += if e.icon == Icon::NONE { (2.0 * ufac) as i32 } else { unit + (4.0 * ufac) as i32 };
        let mut marks = Vec::new();
        let id = e.id.filter(|_| matches!(e.kind, kind::SOME_ID | kind::LAYER_COLLECTION));
        if let Some(icon) = id.and_then(|i| self.library_icon(i)) {
            marks.push((x + off + (2.0 * ufac) as i32, icon));
            off += unit + (4.0 * ufac) as i32;
        }
        let name_x = x + off;
        off += unit + ui.string_width(&self.fs, &e.name, 1.0);
        let open = self.is_open(at);
        let xend = x + off;
        let mut end = xend;
        let mut inside = Vec::new();
        if !open && has_children && !(e.kind == kind::SOME_ID && &e.code == b"SC") && e.kind != kind::R_LAYER {
            inside = self.inside(at, end);
            end = inside.last().map_or(end, |i: &Inside| i.x + unit).max(end);
        }
        Some((
            Line {
                element: at,
                x,
                y,
                name: e.name.clone(),
                name_x,
                xend,
                color,
                faded: self.is_faded(at),
                open: has_children.then_some(open),
                lit,
                collection: is_collection.then(|| self.tag(e)),
                marks,
                inside,
                selected: flags & store_flag::SELECTED != 0,
                active: flags & store_flag::ACTIVE != 0,
            },
            end,
        ))
    }

    /// `icon_from_library`.
    fn library_icon(&self, id: DataPtr) -> Option<Icon> {
        const INDIRECT: i32 = 1 << 1;
        const MISSING: i32 = 1 << 3;
        let main = self.p.rna.main().ok()?;
        let d = main.dna::<dna::ID>(id).ok()?;
        if d.lib.is_null() {
            let asset = (!d.asset_data.is_null()).then_some(Icon::ASSET_MANAGER);
            return if d.override_library.is_null() { asset } else { Some(Icon::LIBRARY_DATA_OVERRIDE) };
        }
        Some(if d.tag & MISSING != 0 {
            Icon::LIBRARY_DATA_BROKEN
        } else if d.tag & INDIRECT != 0 {
            Icon::LIBRARY_DATA_INDIRECT
        } else {
            Icon::LIBRARY_DATA_DIRECT
        })
    }

    /// `outliner_draw_iconrow`: what is inside a closed line, those of a kind together.
    fn inside(&self, at: usize, x: i32) -> Vec<Inside> {
        struct Group {
            order: (usize, i16),
            element: usize,
            icon: Icon,
            tag: i8,
            lit: Lit,
            count: usize,
        }
        fn walk(m: &Making<'_, '_, '_>, list: &[usize], level: i32, plain: &mut Vec<Inside>, all: &mut Vec<Group>) {
            for i in list {
                let Some(e) = m.element(*i) else { continue };
                let object = e.kind == kind::SOME_ID && e.code == OBJECT;
                if level < 1 || object {
                    let lit = if object {
                        if e.id.is_some() && e.id == m.tree.active.object { Lit::Normal } else { Lit::None }
                    } else {
                        m.lit(*i)
                    };
                    if matches!(e.kind, kind::SOME_ID | kind::LAYER_COLLECTION | kind::R_LAYER) {
                        let order = merge_order(e.code, e.object_type);
                        match all.iter_mut().find(|g| g.order == order) {
                            Some(g) => {
                                g.count += 1;
                                if lit > g.lit {
                                    (g.element, g.icon, g.tag, g.lit) = (*i, e.icon, m.tag(e), lit);
                                }
                            }
                            None => all.push(Group { order, element: *i, icon: e.icon, tag: m.tag(e), lit, count: 1 }),
                        }
                    } else {
                        plain.push(Inside { element: *i, x: 0, icon: e.icon, tag: -1, lit, count: 1 });
                    }
                }
                if e.kind != kind::R_LAYER {
                    walk(m, &e.children, level + 1, plain, all);
                }
            }
        }
        let (mut out, mut groups) = (Vec::new(), Vec::new());
        let children = self.element(at).map(|e| e.children.as_slice()).unwrap_or_default();
        walk(self, children, 0, &mut out, &mut groups);
        groups.sort_by_key(|g| g.order);
        out.extend(groups.into_iter().map(|g| Inside {
            element: g.element,
            x: 0,
            icon: g.icon,
            tag: g.tag,
            lit: g.lit,
            count: g.count,
        }));
        for (i, e) in out.iter_mut().enumerate() {
            e.x = x + i as i32 * self.p.ui.unit();
        }
        out
    }

    /// `outliner_draw_hierarchy_lines_recursive`: `y` is the line above the first of `list`.
    fn branches(&self, list: &[usize], x: i32, y: &mut i32, out: &mut Vec<Branch>) {
        let unit = self.p.ui.unit();
        for i in list {
            let Some(e) = self.element(*i) else { continue };
            *y -= unit;
            if !self.is_open(*i) || e.children.is_empty() {
                continue;
            }
            let object = |i: &usize| self.element(*i).is_some_and(|e| e.kind == kind::SOME_ID && e.code == OBJECT);
            let dashed = match e.kind {
                kind::LAYER_COLLECTION => Some(false),
                kind::SOME_ID if e.code == OBJECT && e.children.iter().any(object) => Some(true),
                _ => None,
            };
            let top = *y;
            self.branches(&e.children, x + unit, y, out);
            if let Some(dashed) = dashed {
                out.push(Branch { x, top, bottom: *y, dashed, faded: self.is_faded(*i), tag: self.tag(e) });
            }
        }
    }
}

/// `draw_outliner` up to drawing. Nothing for a display that isn't there yet.
#[must_use]
pub fn lay_out(p: &Place<'_, '_>, c: &Context, store: &mut Store, v2d: &View2D) -> Option<Outliner> {
    let reader = Reader { c, rna: p.rna };
    let space = *p.rna.main().ok()?.dna::<dna::SpaceOutliner>(c.space?).ok()?;
    if space.outlinevis != VIEW_LAYER {
        return None;
    }
    let tree = Tree::build(&reader, c, store)?;
    let unit = p.ui.unit();
    let shown = |c: u8| space.show_restrict_flags & c != 0;
    let columns = [
        column::ENABLE,
        column::HOLDOUT,
        column::INDIRECT_ONLY,
        column::SELECT,
        column::HIDE,
        column::VIEWPORT,
        column::RENDER,
    ];
    let n = columns.iter().filter(|c| shown(**c)).count() + usize::from(space.flag & USERS_COLUMN != 0);
    // `outliner_right_columns_width`, with room for the scroll bar.
    let right = if n == 0 { 0.0 } else { (n as i32 * unit) as f32 + scroll_width(&p.ui) };
    let fs = style_scaled(p.ui.style, p.ui.user).widget;
    let m = Making { p, store, tree: &tree, fs, right, cur: v2d.cur };

    let mut start = if space.flag & MODE_COLUMN != 0 { unit } else { 0 };
    if space.filter & filter::NO_COLLECTION == 0 && space.filter & filter::NO_VIEW_LAYERS != 0 {
        start -= unit;
    }
    let (mut y, mut width) = (-unit - Y_OFFSET, 0);
    let mut lines = Vec::new();
    for (at, depth) in tree.lines(store) {
        if let Some((l, end)) = m.line(at, depth, start, y) {
            width = width.max(end);
            lines.push(l);
        }
        y -= unit;
    }
    let mut branches = Vec::new();
    let x = start + unit / 2 - ((p.ui.pixel() + 1.0) / 2.0) as i32;
    m.branches(&tree.roots, x, &mut -Y_OFFSET, &mut branches);

    let (block, problems) = buttons(&m, &lines, &space);
    let height = lines.len() as i32 * unit + scroll_width(&p.ui) as i32 + Y_OFFSET;
    let reach = [(width as f32 + right) as i32, height];
    let mode_column = space.flag & MODE_COLUMN != 0;
    Some(Outliner {
        tree,
        block,
        reach,
        problems,
        lines,
        branches,
        right,
        hover: None,
        cur_xmax: v2d.cur.xmax,
        mode_column,
    })
}

/// `V2D_SCROLL_WIDTH`.
fn scroll_width(ui: &Ui<'_>) -> f32 {
    crate::interface::view2d::scroll_width(ui.user)
}

/// The buttons over the tree: the icons, and the columns of switches.
fn buttons(m: &Making<'_, '_, '_>, lines: &[Line], space: &dna::SpaceOutliner) -> (Block, Vec<(String, usize)>) {
    let p = m.p;
    let unit = p.ui.unit();
    let mut b = Builder::new(p.ui, "draw_outliner", Emboss::Emboss);
    let root = b.begin(LayoutType::Panel, false, 0, 0, p.size[0], 0, 0);
    let mut i = Items::new(b, p.rna, p.unit, root);
    let visible = |l: &&Line| l.y as f32 + (2 * unit) as f32 >= m.cur.ymin && l.y as f32 <= m.cur.ymax;
    let edge = m.cur.xmax as i32 - if m.right > 0.0 { m.right as i32 + unit } else { 0 };
    for l in lines.iter().filter(visible) {
        let Some(e) = m.element(l.element) else { continue };
        let x = l.x + unit;
        if l.collection.is_some() || e.icon == Icon::NONE || x >= edge {
            continue;
        }
        let at = i.add(ButtonType::Label, "", e.icon, rect_at([x, l.y], [unit; 2]));
        if let Some(b) = i.b.block.buttons.get_mut(at) {
            let alpha_factor = if l.faded { 0.5 } else { 1.0 };
            b.extra = Extra::Label { alpha_factor, icon_border: false, align: Align::Left };
        }
    }
    i.b.block.emboss = Emboss::NoneOrStatus;
    if m.right > 0.0 {
        let mut s = Switches { i, m, places: Places::new(m, space), lines, next: 0 };
        s.list(&m.tree.roots, Counts::ALL);
        i = s.i;
        if space.flag & USERS_COLUMN != 0 {
            user_buttons(&mut i, m, lines);
        }
    }
    i.finish();
    i.b.block.calculate_bounds(0.0);
    (i.b.block, i.problems.into_inner())
}

/// `BLI_str_format_integer_unit`: a number in up to four letters.
fn format_integer_unit(number: i32) -> String {
    let (mut v, mut order) = (number as f32, 0);
    while v.abs() >= 1000.0 && order < 3 {
        v /= 1000.0;
        order += 1;
    }
    let dot = number.unsigned_abs() > 99_999 && v.abs() > 99.0;
    if dot {
        v /= 100.0;
        order += 1;
    }
    let unit = ["", "K", "M", "B"].get(order).copied().unwrap_or_default();
    format!("{}{}{}{unit}", if number < 0 { "-" } else { "" }, if dot { "." } else { "" }, v.abs().floor() as i32)
}

/// `outliner_draw_userbuts` for the View Layer and Scenes displays: how many use each ID, and the
/// shield that keeps it without any.
fn user_buttons(i: &mut Items<'_, '_>, m: &Making<'_, '_, '_>, lines: &[Line]) {
    const EXTRAUSER: i32 = 1 << 4;
    const FAKEUSER: i16 = 1 << 9;
    let unit = m.p.ui.unit();
    let x = (m.cur.xmax - (unit as f32 + scroll_width(&m.p.ui)).trunc()) as i32;
    for l in lines {
        // `outliner_is_element_in_view`.
        if ((l.y + 2 * unit) as f32) < m.cur.ymin || (l.y as f32) > m.cur.ymax {
            continue;
        }
        let Some(e) = m.element(l.element) else { continue };
        let Some(at) = e.id.filter(|_| matches!(e.kind, kind::SOME_ID | kind::LAYER_COLLECTION)) else { continue };
        let Some(id) = i.ok(m.p.rna.main().and_then(|d| d.dna::<dna::ID>(at).copied())) else { continue };
        if id.tag & EXTRAUSER != 0 {
            continue;
        }
        let (text, place) = (format_integer_unit(id.us), rect_at([x, l.y], [unit; 2]));
        if id.name.starts_with(b"OB") {
            let but = i.add(ButtonType::But, &text, Icon::NONE, place);
            if let Some(b) = i.b.block.buttons.get_mut(but) {
                b.tip = Some("Number of users".to_owned());
            }
            continue;
        }
        let Some(ptr) = i.ok(m.p.rna.id_pointer_create(at)) else { continue };
        let Some(prop) = i.ok(m.p.rna.struct_find_property(&ptr, "use_fake_user")).flatten() else { continue };
        let link = Link { ptr, prop, index: -1 };
        let Some(but) = i.define_property(ButtonType::IconToggle, Some(""), Icon::FAKE_USER_OFF, place, link, 0) else {
            continue;
        };
        let fake = id.flag & FAKEUSER != 0;
        let alone = id.us - i32::from(fake) == 0 && !fake;
        let color = if alone { m.p.ui.color(ThemeColor::RedAlert) } else { [0; 4] };
        let Some(b) = i.b.block.buttons.get_mut(but) else { continue };
        if id.lib.is_null() {
            b.flag |= flag::DRAG_LOCK;
        } else {
            b.flag |= flag::DISABLED;
            b.disabled_info = Some(
                "Cannot edit fake user on a linked datablock, consider referencing it through a Custom Property"
                    .to_owned(),
            );
        }
        b.icon_overlay = Some(Box::new((text, color)));
    }
}

/// Where each column is; 0 is not at all.
struct Places {
    enable: i32,
    select: i32,
    hide: i32,
    viewport: i32,
    render: i32,
    indirect_only: i32,
    holdout: i32,
}

impl Places {
    fn new(m: &Making<'_, '_, '_>, space: &dna::SpaceOutliner) -> Places {
        let unit = m.p.ui.unit();
        let scroll = scroll_width(&m.p.ui);
        // From right to left, after the users.
        let mut n = i32::from(space.flag & USERS_COLUMN != 0);
        let mut next = |c: u8| {
            if space.show_restrict_flags & c == 0 {
                return 0;
            }
            n += 1;
            (n as f32 * unit as f32 + scroll) as i32
        };
        let (indirect_only, holdout) = (next(column::INDIRECT_ONLY), next(column::HOLDOUT));
        let (render, viewport) = (next(column::RENDER), next(column::VIEWPORT));
        let (hide, select) = (next(column::HIDE), next(column::SELECT));
        Places { enable: next(column::ENABLE), select, hide, viewport, render, indirect_only, holdout }
    }
}

/// `outliner_draw_restrictbuts`.
struct Switches<'s, 'a, 'r> {
    i: Items<'a, 'r>,
    m: &'s Making<'s, 'a, 'r>,
    places: Places,
    lines: &'s [Line],
    /// Lines come in the same order as the tree's open elements.
    next: usize,
}

impl Switches<'_, '_, '_> {
    fn list(&mut self, list: &[usize], counts: Counts) {
        let (unit, cur) = (self.m.p.ui.unit(), self.m.cur);
        for at in list {
            let Some(e) = self.m.element(*at) else { continue };
            let Some(y) = self.lines.get(self.next).map(|l| l.y) else { return };
            self.next += 1;
            let mut counts = counts;
            let visible = y as f32 + (2 * unit) as f32 >= cur.ymin && y as f32 <= cur.ymax;
            match e.kind {
                kind::SOME_ID if e.code == OBJECT && !e.outside && visible => self.object(e, y, &counts),
                kind::CONSTRAINT if visible => {
                    let ptr = self.pointer(e.id, "Constraint", e.direct);
                    self.switch(ptr.as_ref(), "enabled", self.places.hide, y, counts.constraint, None);
                }
                kind::MODIFIER if visible => {
                    let ptr = self.pointer(e.id, "Modifier", e.direct);
                    self.switch(ptr.as_ref(), "show_viewport", self.places.viewport, y, counts.modifier_viewport, None);
                    self.switch(ptr.as_ref(), "show_render", self.places.render, y, counts.modifier_render, None);
                }
                kind::R_LAYER if visible => {
                    let ptr = self.pointer(self.m.tree.active.scene, "ViewLayer", e.direct);
                    if let Some(b) = self.switch(ptr.as_ref(), "use", self.places.render, y, true, None)
                        && let Some(b) = self.i.b.block.buttons.get_mut(b)
                    {
                        b.kind = ButtonType::IconToggleN;
                        b.set_icon(Icon::RESTRICT_RENDER_OFF);
                        b.drawflag |= draw::ICON_REVERSE;
                    }
                }
                kind::LAYER_COLLECTION => self.collection(e, y, &mut counts, visible),
                _ => {}
            }
            if self.m.is_open(*at) {
                self.list(&e.children, counts);
            }
        }
    }

    fn pointer(&self, owner: Option<DataPtr>, name: &str, at: Option<DataPtr>) -> Option<PointerRna> {
        let rna = self.m.p.rna;
        self.i.ok(rna.pointer_create(owner, rna.brna.struct_find(name)?, Data::Dna(at?)))
    }

    fn id(&self, at: Option<DataPtr>) -> Option<PointerRna> {
        self.i.ok(self.m.p.rna.id_pointer_create(at?))
    }

    fn get(&self, ptr: Option<&PointerRna>, name: &str) -> bool {
        let Some(ptr) = ptr else { return false };
        let rna = self.m.p.rna;
        let prop = self.i.ok(rna.struct_find_property(ptr, name)).flatten();
        prop.and_then(|p| self.i.ok(rna.boolean_get(ptr, p))).unwrap_or(false)
    }

    /// One switch, `place` from the right edge; pale if what it is in decides already.
    fn switch(
        &mut self,
        ptr: Option<&PointerRna>,
        name: &str,
        place: i32,
        y: i32,
        counts: bool,
        func: Option<Callback>,
    ) -> Option<usize> {
        if place == 0 {
            return None;
        }
        let (ptr, unit) = (ptr?, self.m.p.ui.unit());
        let prop = self.i.ok(self.m.p.rna.struct_find_property(ptr, name)).flatten()?;
        let x = (self.m.cur.xmax - place as f32) as i32;
        let link = Link { ptr: ptr.clone(), prop, index: -1 };
        let kind = if name == "visible_camera" { ButtonType::IconToggleN } else { ButtonType::IconToggle };
        let at = self.i.define_property(kind, Some(""), Icon::NONE, rect_at([x, y], [unit; 2]), link, 0)?;
        let b = self.i.b.block.buttons.get_mut(at)?;
        b.flag |= flag::DRAG_LOCK | if counts { 0 } else { flag::INACTIVE };
        b.func = func.map(Box::new);
        Some(at)
    }

    fn object(&mut self, e: &tree::Element, y: i32, c: &Counts) {
        let base = self.pointer(self.m.tree.active.scene, "ObjectBase", e.direct);
        let ob = self.id(e.id);
        let ob = ob.as_ref();
        let of_base = |name| e.direct.map(|poin| Callback { func: Func::Base, poin, propname: name });
        let of_object = |name| e.id.map(|poin| Callback { func: Func::Object, poin, propname: name });
        self.switch(
            base.as_ref(),
            "hide_viewport",
            self.places.hide,
            y,
            c.base_hide_viewport,
            of_base("hide_viewport"),
        );
        self.switch(ob, "hide_select", self.places.select, y, c.object_hide_select, of_object("hide_select"));
        self.switch(ob, "hide_viewport", self.places.viewport, y, c.object_hide_viewport, of_object("hide_viewport"));
        self.switch(ob, "hide_render", self.places.render, y, c.object_hide_render, of_object("hide_render"));
        self.switch(ob, "is_holdout", self.places.holdout, y, c.object_holdout, of_object("is_holdout"));
        if is_geometry(e.object_type) && e.object_type != 30 {
            let counts = c.object_indirect_only && !self.get(ob, "is_holdout");
            self.switch(ob, "visible_camera", self.places.indirect_only, y, counts, of_object("visible_camera"));
        }
    }

    fn collection(&mut self, e: &tree::Element, y: i32, c: &mut Counts, visible: bool) {
        let layer = self.pointer(self.m.tree.active.scene, "LayerCollection", e.direct);
        let own = self.id(e.id);
        let (layer, own) = (layer.as_ref(), own.as_ref());
        self.inherit(layer, own, c);
        if !visible {
            return;
        }
        let of_layer =
            |name| e.direct.map(|poin| Callback { func: Func::ViewLayerLayerCollection, poin, propname: name });
        let of_collection =
            |name| e.direct.map(|poin| Callback { func: Func::ViewLayerCollection, poin, propname: name });
        self.switch(layer, "exclude", self.places.enable, y, true, of_layer("exclude"));
        self.switch(layer, "hide_viewport", self.places.hide, y, c.layer_hide_viewport, of_layer("hide_viewport"));
        self.switch(layer, "holdout", self.places.holdout, y, c.layer_holdout, of_layer("holdout"));
        self.switch(
            layer,
            "indirect_only",
            self.places.indirect_only,
            y,
            c.layer_indirect_only,
            of_layer("indirect_only"),
        );
        self.switch(
            own,
            "hide_viewport",
            self.places.viewport,
            y,
            c.collection_hide_viewport,
            of_collection("hide_viewport"),
        );
        self.switch(own, "hide_render", self.places.render, y, c.collection_hide_render, of_collection("hide_render"));
        self.switch(own, "hide_select", self.places.select, y, c.collection_hide_select, of_collection("hide_select"));
    }

    /// `outliner_restrict_properties_enable_layer_collection_set`: what a collection decides for
    /// everything in it.
    fn inherit(&self, layer: Option<&PointerRna>, own: Option<&PointerRna>, c: &mut Counts) {
        c.layer_holdout = c.object_holdout;
        c.layer_indirect_only = c.object_indirect_only;
        if c.collection_hide_render {
            c.collection_hide_render = !self.get(own, "hide_render");
            if !c.collection_hide_render {
                (c.layer_holdout, c.layer_indirect_only) = (false, false);
                (c.object_hide_render, c.modifier_render, c.constraint) = (false, false, false);
            }
        }
        if c.collection_hide_viewport {
            c.collection_hide_viewport = !self.get(own, "hide_viewport");
            if !c.collection_hide_viewport {
                (c.collection_hide_select, c.object_hide_select) = (false, false);
                (c.layer_hide_viewport, c.object_hide_viewport) = (false, false);
                (c.base_hide_viewport, c.modifier_viewport, c.constraint) = (false, false, false);
            }
        }
        if c.collection_hide_select {
            c.collection_hide_select = !self.get(own, "hide_select");
            if !c.collection_hide_select {
                c.object_hide_select = false;
            }
        }
        if c.layer_hide_viewport {
            c.layer_hide_viewport = !self.get(layer, "hide_viewport");
            if !c.layer_hide_viewport {
                (c.base_hide_viewport, c.collection_hide_select, c.object_hide_select) = (false, false, false);
            }
        }
        if c.layer_exclude {
            c.layer_exclude = !self.get(layer, "exclude");
            if !c.layer_exclude {
                (c.collection_hide_viewport, c.collection_hide_select) = (false, false);
                (c.collection_hide_render, c.layer_hide_viewport) = (false, false);
                (c.layer_holdout, c.layer_indirect_only) = (false, false);
            }
        }
        let (holdout, indirect_only) = (self.get(layer, "holdout"), self.get(layer, "indirect_only"));
        if holdout {
            c.layer_indirect_only = false;
        }
        c.object_holdout = c.layer_holdout && !holdout;
        c.object_indirect_only = c.layer_indirect_only && !indirect_only;
    }
}

/// `get_color_blend_3ubv`.
fn blend(a: Rgba8, b: Rgba8, f: f32) -> Rgba8 {
    let at = |a: u8, b: u8| ((1.0 - f) * f32::from(a) + f * f32::from(b)).floor() as u8;
    let ([r0, g0, b0, _], [r1, g1, b1, _]) = (a, b);
    [at(r0, r1), at(g0, g1), at(b0, b1), 255]
}

impl Outliner {
    /// The line at a height of the view.
    fn line_at(&self, y: f32, unit: f32) -> Option<&Line> {
        self.lines.iter().find(|l| y >= l.y as f32 && y < l.y as f32 + unit)
    }

    /// The pointer is at a place of the view, or nowhere; whether another line lights up.
    pub fn hover(&mut self, at: Option<[f32; 2]>, unit: i32) -> bool {
        let now = at.and_then(|a| self.line_at(a[1], unit as f32)).map(|l| l.element);
        std::mem::replace(&mut self.hover, now) != now
    }

    /// The line under the pointer lights up (`TSE_HIGHLIGHTED`, as `outliner.highlight_update`
    /// sets it); whether that changed.
    pub fn set_hover(&mut self, element: Option<usize>) -> bool {
        std::mem::replace(&mut self.hover, element) != element
    }

    /// `outliner_is_co_within_restrict_columns`.
    #[must_use]
    pub fn in_columns(&self, view_x: f32) -> bool {
        view_x > self.cur_xmax - self.right
    }

    /// `outliner_is_co_within_mode_column`.
    #[must_use]
    pub fn in_mode_column(&self, view_x: f32, unit: i32) -> bool {
        self.mode_column && view_x < unit as f32
    }

    /// What is at a place of the view; `None` below the last line.
    #[must_use]
    pub fn pick(&self, at: [f32; 2], unit: i32) -> Option<Pick> {
        let l = self.line_at(at[1], unit as f32)?;
        let (x, u) = (at[0], unit as f32);
        let row = self.tree.elements.get(l.element)?;
        // `outliner_find_item_at_x_in_row`: a closed line shows its children as icons in the row.
        let icon = l.inside.iter().find(|i| x > i.x as f32 && x < (i.x + unit) as f32);
        let (element, merged) = icon.map_or((l.element, false), |i| (i.element, i.count > 1));
        let over_icon = element != l.element || (x > l.x as f32 + u && x < l.x as f32 + 2.0 * u);
        let left = if row.kind == tree::kind::VIEW_COLLECTION_BASE { l.x as f32 + u } else { l.x as f32 };
        let (xs, xend) = match icon {
            Some(i) => (i.x as f32, (i.x + unit) as f32),
            None => (left, l.xend as f32),
        };
        Some(Pick {
            row: l.element,
            element,
            merged,
            over_icon,
            over_name_icons: x > xs && x < xend,
            in_toggle: x > l.x as f32 && x < l.x as f32 + u,
        })
    }

    /// The elements of the lines that show, from the top.
    pub fn shown(&self) -> impl Iterator<Item = usize> + '_ {
        self.lines.iter().map(|l| l.element)
    }

    /// Where an element's line begins (`TreeElement::xs`), if it shows.
    #[must_use]
    pub fn line_x(&self, element: usize) -> Option<i32> {
        self.lines.iter().find(|l| l.element == element).map(|l| l.x)
    }

    /// `draw_outliner`: `offset` is where the view's origin is in the region.
    pub fn draw(&self, ui: &Ui<'_>, list: &mut DrawList, offset: [f32; 2], size: [i32; 2]) {
        let at = [offset[0].round() as i32, offset[1].round() as i32];
        self.draw_back(ui, list, at, size);
        self.draw_highlights(ui, list, at, size);
        // Names don't reach into the columns at the right.
        let mask = (self.right > 0.0).then(|| [0, (size[0] - 1 - self.right as i32 + 1).max(0), 0, size[1]]);
        list.clip(mask);
        self.draw_branches(ui, list, at);
        let fs = style_scaled(ui.style, ui.user).widget;
        for l in &self.lines {
            let y = l.y + at[1];
            if y + 2 * ui.unit() >= 0 && y <= size[1] {
                draw_line(ui, list, &fs, l, at);
            }
        }
        list.clip(None);
        draw_block(ui, list, &self.block, offset, size);
    }

    /// `outliner_back`: every other line is darker.
    fn draw_back(&self, ui: &Ui<'_>, list: &mut DrawList, at: [i32; 2], size: [i32; 2]) {
        let ts = theme_space(ui.theme, ui.spacetype);
        let color = float_color(blend(ts.back, ts.row_alternate, f32::from(ts.row_alternate[3]) / 255.0));
        let unit = ui.unit();
        let mut y = at[1] - Y_OFFSET - 2 * unit;
        while y + unit > 0 {
            if y < size[1] {
                list.rect([0.0, (size[0] - 1) as f32, y as f32, (y + unit) as f32], color);
            }
            y -= 2 * unit;
        }
    }

    /// `outliner_draw_highlights`.
    fn draw_highlights(&self, ui: &Ui<'_>, list: &mut DrawList, at: [i32; 2], size: [i32; 2]) {
        let ts = theme_space(ui.theme, ui.spacetype);
        let (unit, pixel) = (ui.unit(), ui.pixel());
        let (ufac, radius) = (unit as f32 / 20.0, unit as f32 / 8.0);
        let pad = (3.0 * ui.scale()) as i32;
        let solid = |c: Rgba8| float_color([c[0], c[1], c[2], 255]);
        for l in &self.lines {
            let y = (l.y + at[1]) as f32;
            if y > size[1] as f32 || y + unit as f32 <= 0.0 {
                continue;
            }
            let r = [pad as f32, (size[0] - 1 - pad) as f32, y + ufac, y + unit as f32 - ufac];
            if l.active && l.selected {
                let edge = ts.active.map(|v| v.saturating_add(40));
                list.plain_round_box(corner::ALL, r, true, radius, solid(ts.active), pixel);
                let edge = float_color([edge[0], edge[1], edge[2], ts.active[3]]);
                list.plain_round_box(corner::ALL, r, false, radius, edge, pixel);
            } else if l.selected {
                list.plain_round_box(corner::ALL, r, true, radius, solid(ts.selected_highlight), pixel);
            }
            if self.hover == Some(l.element) {
                list.plain_round_box(corner::ALL, r, true, radius, [1.0, 1.0, 1.0, 0.13], pixel);
            }
        }
    }

    /// `outliner_draw_hierarchy_lines`.
    fn draw_branches(&self, ui: &Ui<'_>, list: &mut DrawList, at: [i32; 2]) {
        let ts = theme_space(ui.theme, ui.spacetype);
        let plain = blend(ts.back, ts.text, 0.4);
        let pad = ui.unit() / 4;
        for b in &self.branches {
            let tag = usize::try_from(b.tag).ok().and_then(|t| ui.theme.collection_color.get(t));
            let mut color = float_color(tag.map_or(plain, |t| t.color));
            color[3] = if b.faded { 127.0 / 255.0 } else { 1.0 };
            let (x, top, bottom) = (b.x + at[0], b.top + at[1] - pad, b.bottom + at[1] + pad);
            if !b.dashed {
                list.line_up(x, bottom, top, color);
                continue;
            }
            // Half of every 8 units, from the top.
            let dash = 8.0 * ui.scale();
            let mut from = top as f32;
            while from > bottom as f32 {
                let to = (from - dash / 2.0).max(bottom as f32);
                list.rect([x as f32, (x + 1) as f32, to.round(), from.round()], color);
                from -= dash;
            }
        }
    }
}

/// `outliner_draw_active_indicator`.
fn draw_indicator(ui: &Ui<'_>, list: &mut DrawList, [x, y]: [i32; 2], inner: [f32; 4], edge: [f32; 4]) {
    let unit = ui.unit() as f32;
    let ufac = unit / 20.0;
    let r = [x as f32, x as f32 + unit, y as f32 + ufac, y as f32 + unit - ufac];
    // `draw_roundbox_aa` takes filled ones paler.
    let inner = [inner[0], inner[1], inner[2], inner[3] * 0.65];
    list.plain_round_box(corner::ALL, r, true, unit / 4.0, inner, ui.pixel());
    list.plain_round_box(corner::ALL, r, false, unit / 4.0, edge, ui.pixel());
}

/// `outliner_draw_tree_element`.
fn draw_line(ui: &Ui<'_>, list: &mut DrawList, fs: &uiFontStyle, l: &Line, at: [i32; 2]) {
    let ts = theme_space(ui.theme, ui.spacetype);
    let unit = ui.unit();
    let ufac = unit as f32 / 20.0;
    let (x, y) = (l.x + at[0], l.y + at[1]);
    let alpha = if l.faded { 0.5 } else { 1.0 };
    let text = float_color(ts.text);
    let (inner, edge) = ([text[0], text[1], text[2], 0.4], [text[0], text[1], text[2], 0.2]);
    let aspect = 1.0 / ui.scale();
    let arrow = |dx: f32, dy: f32| [x as f32 + dx * ufac, y as f32 + dy * ufac];
    if l.lit != Lit::None {
        draw_indicator(ui, list, [x + unit, y], inner, edge);
    }
    if let Some(open) = l.open {
        let icon = if open { Icon::DOWNARROW_HLT } else { Icon::RIGHTARROW };
        draw_icon(ui, list, arrow(2.0, 1.0), icon, aspect, alpha, ts.text, false);
    }
    if let Some(tag) = l.collection {
        draw_tree_icon(ui, list, [x + unit, y], Icon::OUTLINER_COLLECTION, tag, alpha);
    }
    for (mx, icon) in &l.marks {
        let place = [(mx + at[0]) as f32, y as f32 + 2.0 * ufac];
        draw_icon(ui, list, place, *icon, aspect, alpha, ts.text, false);
    }
    let mut color = l.color;
    color[3] = (f32::from(color[3]) * alpha) as u8;
    let run = ui.fonts.run(&ui.text_style(fs, 1.0), &l.name);
    let clip = list.current_clip();
    list.text(ui.fonts, &run, [l.name_x + at[0], y + (5.0 * ufac) as i32], float_color(color), None, clip);
    for i in &l.inside {
        let place = [i.x + at[0], y];
        match i.lit {
            Lit::None => {}
            Lit::Normal => draw_indicator(ui, list, place, inner, edge),
            Lit::Active => {
                let edge = [edge[0], edge[1], edge[2], 0.3];
                draw_indicator(ui, list, place, float_color(ts.edited_object), edge);
            }
        }
        draw_tree_icon(ui, list, place, i.icon, i.tag, alpha);
        if i.count > 1 {
            draw_count(ui, list, fs, [place[0] + (2.0 * ufac) as i32, y + (2.0 * ufac) as i32], i.count);
        }
    }
}

/// `tselem_draw_icon` for icons that aren't buttons.
fn draw_tree_icon(ui: &Ui<'_>, list: &mut DrawList, [x, y]: [i32; 2], icon: Icon, tag: i8, alpha: f32) {
    let off = 2.0 * 0.8 * ui.unit() as f32 / 16.0;
    let (place, aspect) = ([x as f32 + off, y as f32 + off], 1.0 / ui.scale());
    let border = ui.theme.tui.icon_border_intensity > 0.0;
    if let Some(t) = usize::try_from(tag).ok().and_then(|t| ui.theme.collection_color.get(t)) {
        let icon = Icon(Icon::COLLECTION_COLOR_01.0 + tag as u16);
        draw_icon(ui, list, place, icon, aspect, alpha, t.color, border);
        return;
    }
    // As pale as the icons of buttons.
    let alpha = alpha * 0.8;
    match theme_color(ui, icon) {
        Some(c) => draw_icon(ui, list, place, icon, aspect, alpha, c, border),
        None => {
            let text = theme_space(ui.theme, ui.spacetype).text;
            draw_icon(ui, list, place, icon, aspect, alpha, text, false);
        }
    }
}

/// How many an icon stands for, small at its lower right corner (`IconTextOverlay`).
fn draw_count(ui: &Ui<'_>, list: &mut DrawList, fs: &uiFontStyle, [x, y]: [i32; 2], count: usize) {
    let color = theme_space(ui.theme, ui.spacetype).text;
    let gray = (77 * u32::from(color[0]) + 151 * u32::from(color[1]) + 28 * u32::from(color[2])) / 256;
    let small = uiFontStyle {
        points: fs.points * 0.8,
        shadow: if gray > 96 { shadow::OUTLINE as i16 } else { 0 },
        shadx: 0,
        shady: 0,
        ..*fs
    };
    let r = rcti { xmin: x, xmax: x + ui.unit(), ymin: y, ymax: y };
    ui.draw_text(list, &small, &r, &short_number(count), color, Align::Right, false);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_stay_short() {
        let all = [(2, "2"), (999, "999"), (1500, "1K"), (99_999, "99K"), (150_000, ".1M"), (2_000_000, "2M")];
        for (n, text) in all {
            assert_eq!(short_number(n), text);
        }
    }

    #[test]
    fn what_is_inside_comes_in_the_order_of_types() {
        let mesh = merge_order(*b"ME", 0);
        assert!(merge_order(*b"MA", 0) < mesh && mesh < merge_order(*b"CA", 0));
        assert!(merge_order(*b"OB", 1) < merge_order(*b"OB", 10));
        assert!(merge_order(*b"OB", 11) < merge_order(*b"\0\0", 0));
    }
}
