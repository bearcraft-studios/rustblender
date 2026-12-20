// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/interface/interface_layout.cc (v5.3.1): the layouts
// themselves. What puts properties and operators into them is in `items.rs`.

//! Rows, columns, splits, boxes, flows and grids, and how they share out their room.
//!
//! Layouts are made from the outside in, then measured from the inside out (`estimate`) and
//! placed from the outside in (`resolve`). All numbers are whole, rounded as in the original, so
//! buttons land on the same pixels.
//!
//! Left out so far: pie menus, and heights that depend on the width (labels of several lines,
//! text boxes, pictures).

use super::button::{Block, Button, ButtonType, Emboss, draw, flag};
use super::style::Ui;
use blenfont::Icon;
use dna::{rctf, uiStyle};

/// `LayoutType`: what the whole layout is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LayoutType {
    Panel,
    Header,
    Menu,
    Toolbar,
    PieMenu,
    VerticalBar,
}

/// `LayoutAlign`: what to do with room that is left over.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LayoutAlign {
    #[default]
    Expand,
    Left,
    Center,
    Right,
}

/// A layout in a [`Builder`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LayoutId(usize);

/// `ItemType`, with what each kind of layout has of its own.
#[derive(Clone, PartialEq, Debug)]
enum Kind {
    RootRow,
    RootColumn,
    Row,
    Column,
    /// Columns that are filled one after the other: how many are wanted (0: as many as fit), and
    /// how many there are.
    ColumnFlow {
        number: i32,
        columns: i32,
    },
    GridFlow(Grid),
    /// With the button that draws the box.
    Box {
        button: usize,
    },
    Absolute,
    /// The first item's share of the width; 0 for equal shares.
    Split {
        factor: f32,
    },
    Overlap,
    /// The header of a panel inside a panel, with the property that says whether it is open.
    PanelHeader {
        name: String,
    },
    PanelBody,
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Grid {
    row_major: bool,
    even_columns: bool,
    even_rows: bool,
    /// Above 0 that many columns; below -1 a multiple of it; else as many as fit.
    wanted: i32,
    items: i32,
    columns: i32,
    rows: i32,
}

/// A layout's settings and place.
#[derive(Clone, Debug)]
struct Layout {
    kind: Kind,
    root: usize,
    parent: Option<usize>,
    items: Vec<usize>,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    space: i32,
    scale: [f32; 2],
    units: [f32; 2],
    alignment: LayoutAlign,
    align: bool,
    active: bool,
    enabled: bool,
    activate_init: bool,
    active_default: bool,
    redalert: bool,
    variable_size: bool,
    emboss: Emboss,
    prop_sep: bool,
    inside_prop_sep: bool,
    decorate: bool,
    decorate_no_pad: bool,
    heading: String,
    /// What is added goes in here instead.
    inner: Option<usize>,
}

#[derive(Clone, Debug)]
enum Node {
    Button(usize),
    Layout(Box<Layout>),
}

#[derive(Clone, Debug)]
struct Item {
    node: Node,
    fixed: bool,
    auto_fixed: bool,
    box_item: bool,
}

#[derive(Clone, Copy, Debug)]
struct Root {
    kind: LayoutType,
    /// Room for flows that choose their number of columns, in pixels.
    emw: i32,
    padding: i32,
    layout: usize,
}

/// A panel's header inside a panel, as it was placed (`LayoutPanelHeader`).
#[derive(Clone, PartialEq, Debug)]
pub struct PanelHeader {
    pub y: [f32; 2],
    pub name: String,
}

/// Makes a block from layouts (`Block` with its `layouts`).
pub struct Builder<'a> {
    pub ui: Ui<'a>,
    /// The style with spacing in pixels.
    pub style: uiStyle,
    pub block: Block,
    items: Vec<Item>,
    roots: Vec<Root>,
    align_groups: i32,
    aligning: bool,
    pub panel_headers: Vec<PanelHeader>,
    pub panel_bodies: Vec<[f32; 2]>,
}

/// Padding beside a button's text, with and without an icon, in widget units
/// (`TextIconPadFactor`).
#[derive(Clone, Copy, Debug)]
pub struct Pad {
    pub text: f32,
    pub icon: f32,
    pub icon_only: f32,
}

impl Pad {
    pub const DEFAULT: Pad = Pad { text: 1.5, icon: 0.25, icon_only: 0.0 };
    pub const COMPACT: Pad = Pad { text: 1.25, icon: 0.35, icon_only: 0.0 };
    /// As little as keeps text and icon whole.
    pub const NONE: Pad = Pad { text: 0.25, icon: 1.5, icon_only: 0.0 };
}

/// `item_fit`: an item's share of the room, with what rounding left of the last one's.
fn fit(item: i32, at: i32, all: i32, available: i32, last: bool, align: LayoutAlign, extra: &mut f32) -> i32 {
    // No room given means any.
    if available == 0 || all == 0 {
        return item;
    }
    if all > available || align == LayoutAlign::Expand {
        if last {
            return available - at;
        }
        let width = *extra + (item.wrapping_mul(available)) as f32 / all as f32;
        *extra = width - (width as i32) as f32;
        return width as i32;
    }
    item
}

impl<'a> Builder<'a> {
    #[must_use]
    pub fn new(ui: Ui<'a>, name: &str, emboss: Emboss) -> Builder<'a> {
        let style = super::style::style_scaled(ui.style, ui.user);
        Builder {
            ui,
            style,
            block: Block::new(name, emboss),
            items: Vec::new(),
            roots: Vec::new(),
            align_groups: 0,
            aligning: false,
            panel_headers: Vec::new(),
            panel_bodies: Vec::new(),
        }
    }

    fn layout(&self, id: usize) -> Option<&Layout> {
        match self.items.get(id).map(|i| &i.node) {
            Some(Node::Layout(l)) => Some(l),
            _ => None,
        }
    }

    fn layout_mut(&mut self, id: usize) -> Option<&mut Layout> {
        match self.items.get_mut(id).map(|i| &mut i.node) {
            Some(Node::Layout(l)) => Some(l),
            _ => None,
        }
    }

    fn push(&mut self, node: Node) -> usize {
        self.items.push(Item { node, fixed: false, auto_fixed: false, box_item: false });
        self.items.len() - 1
    }

    /// Starts a layout in the block (`block_layout`): its upper left corner, its width if it is
    /// vertical or its height, and the width in widget units flows may count on.
    pub fn begin(
        &mut self,
        kind: LayoutType,
        horizontal: bool,
        x: i32,
        y: i32,
        size: i32,
        em: i32,
        padding: i32,
    ) -> LayoutId {
        let unit = self.ui.unit();
        let root = self.roots.len();
        let space = if matches!(kind, LayoutType::Menu | LayoutType::PieMenu) {
            0
        } else {
            i32::from(self.style.templatespace)
        };
        let layout = Layout {
            kind: match kind {
                LayoutType::Header => Kind::RootRow,
                LayoutType::VerticalBar => Kind::Column,
                _ => Kind::RootColumn,
            },
            root,
            parent: None,
            items: Vec::new(),
            x,
            y,
            w: if horizontal { 0 } else { size },
            h: if horizontal { size } else { 0 },
            space,
            scale: [0.0; 2],
            units: [0.0; 2],
            alignment: LayoutAlign::Expand,
            align: false,
            active: true,
            enabled: true,
            activate_init: false,
            active_default: false,
            redalert: false,
            variable_size: false,
            emboss: Emboss::Undefined,
            prop_sep: false,
            inside_prop_sep: false,
            decorate: true,
            decorate_no_pad: false,
            heading: String::new(),
            inner: None,
        };
        let id = self.push(Node::Layout(Box::new(layout)));
        self.roots.push(Root { kind, emw: if horizontal { 0 } else { em * unit }, padding, layout: id });
        self.add_padding(root);
        LayoutId(id)
    }

    /// `layout_add_padding_button`.
    fn add_padding(&mut self, root: usize) {
        if let Some(r) = self.roots.get(root).copied().filter(|r| r.padding != 0) {
            self.button(LayoutId(r.layout), ButtonType::Sepr, "", Icon::NONE, r.padding, r.padding);
        }
    }

    /// Adds a layout to another one (`init_from_parent`).
    fn child(&mut self, parent: LayoutId, kind: Kind, align: bool, space: i32) -> LayoutId {
        let Some(p) = self.layout(parent.0) else { return parent };
        let into = p.inner.unwrap_or(parent.0);
        let child = Layout {
            root: p.root,
            parent: Some(into),
            items: Vec::new(),
            align,
            // In a grid nothing may ask for its ideal width.
            variable_size: p.variable_size || matches!(p.kind, Kind::GridFlow(_)),
            x: 0,
            y: 0,
            w: p.w,
            h: 0,
            space,
            scale: [0.0; 2],
            units: [0.0; 2],
            alignment: LayoutAlign::Expand,
            active: true,
            enabled: true,
            activate_init: false,
            active_default: false,
            redalert: p.redalert,
            emboss: p.emboss,
            prop_sep: p.prop_sep,
            inside_prop_sep: p.inside_prop_sep,
            decorate: p.decorate,
            decorate_no_pad: false,
            heading: String::new(),
            inner: None,
            kind,
        };
        let id = self.push(Node::Layout(Box::new(child)));
        if let Some(p) = self.layout_mut(into) {
            p.items.push(id);
        }
        LayoutId(id)
    }

    pub fn row(&mut self, parent: LayoutId, align: bool) -> LayoutId {
        let space = if align { 0 } else { i32::from(self.style.buttonspacex) };
        self.child(parent, Kind::Row, align, space)
    }

    pub fn column(&mut self, parent: LayoutId, align: bool) -> LayoutId {
        let space = if align { 0 } else { i32::from(self.style.buttonspacey) };
        self.child(parent, Kind::Column, align, space)
    }

    /// A row or column whose heading is shown beside the first property in it.
    pub fn with_heading(&mut self, layout: LayoutId, heading: &str) -> LayoutId {
        if let Some(l) = self.layout_mut(layout.0) {
            heading.clone_into(&mut l.heading);
        }
        layout
    }

    pub fn column_flow(&mut self, parent: LayoutId, number: i32, align: bool) -> LayoutId {
        let space = if align { 0 } else { i32::from(self.style.columnspace) };
        self.child(parent, Kind::ColumnFlow { number, columns: 0 }, align, space)
    }

    pub fn grid_flow(
        &mut self,
        parent: LayoutId,
        row_major: bool,
        columns: i32,
        even_columns: bool,
        even_rows: bool,
        align: bool,
    ) -> LayoutId {
        let space = if align { 0 } else { i32::from(self.style.columnspace) };
        let grid = Grid { row_major, even_columns, even_rows, wanted: columns, items: 0, columns: 0, rows: 0 };
        self.child(parent, Kind::GridFlow(grid), align, space)
    }

    /// `layout_box`, with a `Roundbox` or a `ListBox` for its back.
    pub fn box_of(&mut self, parent: LayoutId, kind: ButtonType) -> LayoutId {
        let space = i32::from(self.style.columnspace);
        let zero = rctf { xmin: 0.0, xmax: 0.0, ymin: 0.0, ymax: 0.0 };
        let at = self.child(parent, Kind::Box { button: 0 }, false, space);
        // The button comes before all that is in the box, so it is drawn first. It is in the
        // layout too, as everything made while the layout is the current one.
        let index = self.block.buttons.len();
        self.block.define(kind, "", Icon::NONE, zero);
        self.add_to(at, index);
        if let Some(Kind::Box { button }) = self.layout_mut(at.0).map(|l| &mut l.kind) {
            *button = index;
        }
        at
    }

    pub fn boxed(&mut self, parent: LayoutId) -> LayoutId {
        self.box_of(parent, ButtonType::Roundbox)
    }

    pub fn absolute(&mut self, parent: LayoutId, align: bool) -> LayoutId {
        self.child(parent, Kind::Absolute, align, 0)
    }

    pub fn overlap(&mut self, parent: LayoutId) -> LayoutId {
        self.child(parent, Kind::Overlap, false, 0)
    }

    pub fn split(&mut self, parent: LayoutId, factor: f32, align: bool) -> LayoutId {
        let space = i32::from(self.style.columnspace);
        self.child(parent, Kind::Split { factor }, align, space)
    }

    /// A panel's header inside a panel; its row is for the caller to fill.
    pub fn panel_header(&mut self, parent: LayoutId, name: &str) -> LayoutId {
        self.child(parent, Kind::PanelHeader { name: name.to_owned() }, false, 0)
    }

    pub fn panel_body(&mut self, parent: LayoutId) -> LayoutId {
        let space = i32::from(self.style.buttonspacey);
        self.child(parent, Kind::PanelBody, false, space)
    }

    /// Adds a button of a size to a layout; the layout places it (`def_but`, `layout_add_but`).
    pub fn button(&mut self, layout: LayoutId, kind: ButtonType, text: &str, icon: Icon, w: i32, h: i32) -> usize {
        self.button_at(layout, kind, text, icon, rctf { xmin: 0.0, xmax: w as f32, ymin: 0.0, ymax: h as f32 })
    }

    /// A button at a place, which layouts keep that don't place their items themselves.
    pub fn button_at(&mut self, layout: LayoutId, kind: ButtonType, text: &str, icon: Icon, rect: rctf) -> usize {
        let index = self.block.buttons.len();
        let group = if self.aligning { self.align_groups } else { 0 };
        let but = self.block.define(kind, text, icon, rect);
        if group != 0 && super::align::can_align(but) {
            but.align_group = group;
        }
        self.add_to(layout, index);
        index
    }

    /// Buttons made until [`Builder::align_end`] are joined (`block_align_begin`).
    pub fn align_begin(&mut self) {
        self.align_groups += 1;
        self.aligning = true;
    }

    pub fn align_end(&mut self) {
        self.aligning = false;
    }

    fn add_to(&mut self, layout: LayoutId, index: usize) {
        let unit = self.ui.unit();
        let Some(l) = self.layout(layout.0) else { return };
        let (into, emboss) = (l.inner.unwrap_or(layout.0), l.emboss);
        let Some(but) = self.block.buttons.get_mut(index) else { return };
        if emboss != Emboss::Undefined {
            but.emboss = emboss;
        }
        // Small ones without a text don't grow.
        let fixed = (but.rect.xmax - but.rect.xmin) as i32 <= 2 * unit && but.str.is_empty();
        let item = self.push(Node::Button(index));
        if let Some(i) = self.items.get_mut(item) {
            i.fixed = fixed;
        }
        if let Some(l) = self.layout_mut(into) {
            l.items.push(item);
        }
    }

    /// Puts the buttons made since `first` in another order: `order` has their places now, from
    /// `first` on, in the order they are to have.
    pub fn reorder(&mut self, first: usize, order: &[usize]) {
        let mut from: Vec<Option<Button>> = self.block.buttons.drain(first..).map(Some).collect();
        if order.len() != from.len() {
            self.block.buttons.extend(from.into_iter().flatten());
            return;
        }
        let mut to = vec![0; from.len()];
        for (new, old) in order.iter().enumerate() {
            if let Some(t) = to.get_mut(*old) {
                *t = first + new;
            }
            self.block.buttons.extend(from.get_mut(*old).and_then(Option::take));
        }
        for i in &mut self.items {
            if let Node::Button(b) = &mut i.node
                && let Some(t) = b.checked_sub(first).and_then(|b| to.get(b))
            {
                *b = *t;
            }
        }
    }

    pub fn button_mut(&mut self, index: usize) -> Option<&mut Button> {
        self.block.buttons.get_mut(index)
    }

    /// Takes a text's width for a button in this layout (`text_icon_width_ex`).
    pub fn text_icon_width(&mut self, layout: LayoutId, text: &str, icon: Icon, pad: Pad) -> i32 {
        let Some(l) = self.layout(layout.0) else { return 0 };
        let (scale, alignment) = (l.scale[0], l.alignment);
        let varies = self.varies(layout);
        let unit = (self.ui.unit() as f32 * if scale != 0.0 { scale } else { 1.0 }) as i32;
        let has_icon = icon != Icon::NONE;
        if text.is_empty() && (has_icon || varies) {
            return (unit as f32 * (1.0 + pad.icon_only)) as i32;
        }
        if !varies {
            return unit * 10;
        }
        if alignment != LayoutAlign::Expand {
            self.set_fixed_size(layout, true);
        }
        let margin = pad.text + if has_icon { pad.icon } else { 0.0 };
        let fs = self.ui.style.widget;
        self.ui.string_width(&fs, text, self.block.aspect) + (unit as f32 * margin).ceil() as i32
    }

    /// `layout_variable_size`: buttons are as wide as their text.
    #[must_use]
    pub fn varies(&self, layout: LayoutId) -> bool {
        let Some(l) = self.layout(layout.0) else { return false };
        let header = matches!(self.root_kind(layout), LayoutType::Header | LayoutType::PieMenu);
        header || l.alignment != LayoutAlign::Expand || l.variable_size
    }

    #[must_use]
    pub fn root_kind(&self, layout: LayoutId) -> LayoutType {
        let root = self.layout(layout.0).and_then(|l| self.roots.get(l.root));
        root.map_or(LayoutType::Panel, |r| r.kind)
    }

    /// Runs across (`local_direction`).
    #[must_use]
    pub fn is_horizontal(&self, layout: LayoutId) -> bool {
        self.layout(layout.0).is_some_and(|l| {
            matches!(
                l.kind,
                Kind::RootRow
                    | Kind::RootColumn
                    | Kind::Row
                    | Kind::Overlap
                    | Kind::PanelHeader { .. }
                    | Kind::GridFlow(_)
            )
        })
    }

    /// A row, but not a root.
    #[must_use]
    pub fn is_row(&self, layout: LayoutId) -> bool {
        self.layout(layout.0).is_some_and(|l| l.kind == Kind::Row)
    }

    /// `uiLayoutEndsWithPanelHeader`.
    #[must_use]
    pub fn ends_with_panel_header(&self, layout: LayoutId) -> bool {
        let last = self.layout(layout.0).and_then(|l| l.items.last());
        last.and_then(|i| self.layout(*i)).is_some_and(|l| matches!(l.kind, Kind::PanelHeader { .. }))
    }

    #[must_use]
    pub fn is_panel_body(&self, layout: LayoutId) -> bool {
        self.layout(layout.0).is_some_and(|l| l.kind == Kind::PanelBody)
    }

    /// Places its items in columns itself.
    #[must_use]
    pub fn is_flow(&self, layout: LayoutId) -> bool {
        self.layout(layout.0).is_some_and(|l| matches!(l.kind, Kind::GridFlow(_) | Kind::ColumnFlow { .. }))
    }

    /// The width a layout was given so far.
    #[must_use]
    pub fn width_of(&self, layout: LayoutId) -> i32 {
        self.layout(layout.0).map_or(0, |l| l.w)
    }

    /// `item_local_sublayout`: a row or column in `into`, as `like` runs, without space.
    pub fn sub_like(&mut self, like: LayoutId, into: LayoutId, align: bool) -> LayoutId {
        let sub = if self.is_horizontal(like) { self.row(into, align) } else { self.column(into, align) };
        self.set_space(sub, 0);
        sub
    }

    #[must_use]
    pub fn is_fixed_size(&self, layout: LayoutId) -> bool {
        self.items.get(layout.0).is_some_and(|i| i.fixed)
    }

    pub fn set_fixed_size(&mut self, layout: LayoutId, fixed: bool) {
        if let Some(i) = self.items.get_mut(layout.0) {
            i.fixed = fixed;
        }
    }

    pub fn set_inner(&mut self, layout: LayoutId, inner: LayoutId) {
        if let Some(l) = self.layout_mut(layout.0) {
            l.inner = Some(inner.0);
        }
    }

    #[must_use]
    pub fn parent(&self, layout: LayoutId) -> Option<LayoutId> {
        self.layout(layout.0).and_then(|l| l.parent).map(LayoutId)
    }

    #[must_use]
    pub fn is_empty(&self, layout: LayoutId) -> bool {
        self.layout(layout.0).is_none_or(|l| l.items.is_empty())
    }

    /// The last thing added to a layout, if it is a button.
    #[must_use]
    pub fn last_button(&self, layout: LayoutId) -> Option<usize> {
        let last = self.layout(layout.0)?.items.last()?;
        match self.items.get(*last)?.node {
            Node::Button(b) => Some(b),
            Node::Layout(_) => None,
        }
    }

    /// What `block.emboss` and the layout say (`Layout::emboss`).
    #[must_use]
    pub fn emboss(&self, layout: LayoutId) -> Emboss {
        match self.layout(layout.0).map_or(Emboss::Undefined, |l| l.emboss) {
            Emboss::Undefined => self.block.emboss,
            e => e,
        }
    }
}

/// A layout's settings, as scripts read and set them.
macro_rules! settings {
    ($($get:ident $set:ident $field:ident $type:ty, $other:expr;)*) => {
        impl Builder<'_> {
            $(
                #[must_use]
                pub fn $get(&self, layout: LayoutId) -> $type {
                    self.layout(layout.0).map_or($other, |l| l.$field.clone())
                }

                pub fn $set(&mut self, layout: LayoutId, value: $type) {
                    if let Some(l) = self.layout_mut(layout.0) {
                        l.$field = value;
                    }
                }
            )*
        }
    };
}

settings! {
    scale set_scale scale [f32; 2], [0.0; 2];
    ui_units set_ui_units units [f32; 2], [0.0; 2];
    alignment set_alignment alignment LayoutAlign, LayoutAlign::Expand;
    is_aligned set_aligned align bool, false;
    is_active set_active active bool, true;
    is_enabled set_enabled enabled bool, true;
    activate_init set_activate_init activate_init bool, false;
    active_default set_active_default active_default bool, false;
    is_alert set_alert redalert bool, false;
    own_emboss set_emboss emboss Emboss, Emboss::Undefined;
    use_property_split set_use_property_split prop_sep bool, false;
    inside_property_split set_inside_property_split inside_prop_sep bool, false;
    use_property_decorate set_use_property_decorate decorate bool, false;
    decorate_no_pad set_decorate_no_pad decorate_no_pad bool, false;
    space set_space space i32, 0;
    heading set_heading heading String, String::new();
    is_variable_size set_variable_size variable_size bool, false;
}

/// Measuring and placing.
impl Builder<'_> {
    fn button_rect(&self, index: usize) -> rctf {
        self.block.buttons.get(index).map_or(rctf { xmin: 0.0, xmax: 0.0, ymin: 0.0, ymax: 0.0 }, |b| b.rect)
    }

    fn item_size(&self, item: usize) -> [i32; 2] {
        match self.items.get(item).map(|i| &i.node) {
            Some(Node::Button(b)) => {
                let r = self.button_rect(*b);
                [(r.xmax - r.xmin) as i32, (r.ymax - r.ymin) as i32]
            }
            Some(Node::Layout(l)) => [l.w, l.h],
            None => [0; 2],
        }
    }

    /// Only buttons have one at this stage.
    fn item_offset(&self, item: usize) -> [i32; 2] {
        match self.items.get(item).map(|i| &i.node) {
            Some(Node::Button(b)) => {
                let r = self.button_rect(*b);
                [r.xmin as i32, r.ymin as i32]
            }
            _ => [0; 2],
        }
    }

    /// `item_position`: `y` is the lower edge.
    fn place(&mut self, item: usize, x: i32, y: i32, w: i32, h: i32) {
        match self.items.get_mut(item).map(|i| &mut i.node) {
            Some(Node::Button(b)) => {
                if let Some(b) = self.block.buttons.get_mut(*b) {
                    b.rect = rctf { xmin: x as f32, xmax: (x + w) as f32, ymin: y as f32, ymax: (y + h) as f32 };
                }
            }
            Some(Node::Layout(l)) => (l.x, l.y, l.w, l.h) = (x, y + h, w, h),
            None => {}
        }
    }

    /// `item_move`.
    fn shift(&mut self, item: usize, xmin: i32, xmax: i32) {
        match self.items.get_mut(item).map(|i| &mut i.node) {
            Some(Node::Button(b)) => {
                if let Some(b) = self.block.buttons.get_mut(*b) {
                    b.rect.xmin += xmin as f32;
                    b.rect.xmax += xmax as f32;
                }
            }
            Some(Node::Layout(l)) if xmin > 0 => l.x += xmin,
            Some(Node::Layout(l)) => l.w += xmax,
            None => {}
        }
    }

    fn is_button(&self, item: usize) -> bool {
        matches!(self.items.get(item), Some(Item { node: Node::Button(_), .. }))
    }

    fn children(&self, layout: usize) -> Vec<usize> {
        self.layout(layout).map(|l| l.items.clone()).unwrap_or_default()
    }

    fn set_size(&mut self, layout: usize, w: i32, h: i32) {
        if let Some(l) = self.layout_mut(layout) {
            (l.w, l.h) = (w, h);
        }
    }

    /// `item_scale`.
    fn scale_items(&mut self, layout: usize, scale: [f32; 2]) {
        for item in self.children(layout) {
            if !self.is_button(item) {
                self.scale_items(item, scale);
            }
            let (mut size, mut at) = (self.item_size(item), self.item_offset(item));
            for ((s, a), by) in size.iter_mut().zip(&mut at).zip(scale).filter(|s| s.1 != 0.0) {
                *a = (*a as f32 * by) as i32;
                *s = (*s as f32 * by) as i32;
            }
            self.place(item, at[0], at[1], size[0], size[1]);
        }
    }

    /// `Layout::estimate`.
    fn estimate(&mut self, layout: usize) {
        let items = self.children(layout);
        if items.is_empty() {
            return self.set_size(layout, 0, 0);
        }
        for item in items.iter().filter(|i| !self.is_button(**i)).copied().collect::<Vec<_>>() {
            self.estimate(item);
        }
        let Some(l) = self.layout(layout) else { return };
        let (scale, units, kind) = (l.scale, l.units, l.kind.clone());
        if scale != [0.0; 2] {
            self.scale_items(layout, scale);
        }
        match kind {
            Kind::RootRow | Kind::RootColumn => {}
            Kind::Row => self.estimate_row(layout, &items),
            Kind::Split { .. } => {
                self.estimate_row(layout, &items);
                self.set_fixed_size(LayoutId(layout), false);
            }
            Kind::Column | Kind::PanelBody => self.estimate_column(layout, &items, false),
            Kind::Box { .. } => {
                self.estimate_column(layout, &items, true);
                let space = self.box_space(layout);
                if let Some(l) = self.layout_mut(layout) {
                    l.w += 2 * space;
                    l.h += 2 * space;
                }
            }
            Kind::ColumnFlow { number, .. } => self.estimate_flow(layout, &items, number),
            Kind::GridFlow(grid) => self.estimate_grid(layout, &items, grid),
            Kind::Absolute => {
                let (mut low, mut high) = ([1_000_000; 2], [0; 2]);
                for item in &items {
                    let (at, size) = (self.item_offset(*item), self.item_size(*item));
                    low = [low[0].min(at[0]), low[1].min(at[1])];
                    high = [high[0].max(at[0] + size[0]), high[1].max(at[1] + size[1])];
                }
                self.set_size(layout, high[0] - low[0], high[1] - low[1]);
            }
            Kind::Overlap => {
                let sizes: Vec<_> = items.iter().map(|i| self.item_size(*i)).collect();
                let most = |i: usize| sizes.iter().filter_map(|s| s.get(i)).copied().max().unwrap_or(0);
                self.set_size(layout, most(0), most(1).max(0));
            }
            Kind::PanelHeader { .. } => {
                let [w, h] = items.first().map_or([0; 2], |i| self.item_size(*i));
                self.set_size(layout, w, h);
            }
        }
        let unit = self.ui.unit() as f32;
        if let Some(l) = self.layout_mut(layout) {
            if units[0] > 0.0 {
                l.w = (unit * units[0]) as i32;
            }
            if units[1] > 0.0 {
                l.h = (unit * units[1]) as i32;
            }
        }
    }

    fn all_fixed(&self, items: &[usize]) -> bool {
        items.iter().all(|i| self.items.get(*i).is_some_and(|i| i.fixed))
    }

    fn estimate_row(&mut self, layout: usize, items: &[usize]) {
        let space = self.layout(layout).map_or(0, |l| l.space);
        let sizes = items.iter().map(|i| self.item_size(*i));
        let (w, h) = sizes.fold((0, 0), |(w, h), s| (w + s[0], h.max(s[1])));
        self.set_size(layout, w + space * (items.len() as i32 - 1), h);
        if self.all_fixed(items) {
            self.set_fixed_size(LayoutId(layout), true);
        }
    }

    fn kind_of(&self, item: Option<&usize>) -> Option<&Kind> {
        self.layout(*item?).map(|l| &l.kind)
    }

    /// `spaces_after_column_item`.
    fn spaces_after(&self, items: &[usize], at: usize, boxed: bool) -> i32 {
        let this = self.kind_of(items.get(at));
        let header = matches!(this, Some(Kind::PanelHeader { .. }));
        let Some(next) = items.get(at + 1) else { return i32::from(header) };
        let next = self.kind_of(Some(next));
        match (this, next) {
            (Some(Kind::PanelHeader { .. }), Some(Kind::PanelHeader { .. })) => 0,
            (Some(Kind::PanelHeader { .. }), Some(Kind::PanelBody))
            | (Some(Kind::PanelBody), Some(Kind::PanelHeader { .. })) => 2,
            // Nothing after the button that draws the box.
            _ => i32::from(!boxed || at != 0),
        }
    }

    fn estimate_column(&mut self, layout: usize, items: &[usize], boxed: bool) {
        let space = self.layout(layout).map_or(0, |l| l.space);
        let (mut w, mut h) = (0, 0);
        for (n, item) in items.iter().enumerate() {
            let size = self.item_size(*item);
            w = w.max(size[0]);
            h += size[1] + self.spaces_after(items, n, boxed) * space;
        }
        self.set_size(layout, w, h);
        if self.all_fixed(items) {
            self.set_fixed_size(LayoutId(layout), true);
        }
    }

    fn box_space(&self, layout: usize) -> i32 {
        if self.root_kind(LayoutId(layout)) == LayoutType::Header { 0 } else { i32::from(self.style.boxspace) }
    }

    fn estimate_flow(&mut self, layout: usize, items: &[usize], number: i32) {
        let sizes: Vec<_> = items.iter().map(|i| self.item_size(*i)).collect();
        let widest = sizes.iter().map(|s| s[0]).max().unwrap_or(0);
        let total: i32 = sizes.iter().map(|s| s[1]).sum();
        let Some(l) = self.layout(layout) else { return };
        let (space, y0) = (l.space, l.y);
        let emw = self.roots.get(l.root).map_or(0, |r| r.emw);
        let mut columns = number;
        if number <= 0 {
            columns = if widest == 0 { 1 } else { (emw / widest).max(1).min(items.len() as i32) };
        }
        if let Some(Kind::ColumnFlow { columns: c, .. }) = self.layout_mut(layout).map(|l| &mut l.kind) {
            *c = columns;
        }
        if number <= 0 && widest == 0 {
            return;
        }
        let share = total / columns;
        let (mut x, mut y, mut column_y, mut lowest, mut width, mut column) = (0, 0, 0, 0, 0, 0);
        for s in sizes {
            y -= s[1] + i32::from(self.style.buttonspacey);
            lowest = lowest.min(y);
            column_y -= s[1];
            width = s[0].max(width);
            if column < columns - 1 && column_y <= -share {
                x += width + space;
                (width, y, column_y) = (0, 0, 0);
                column += 1;
            }
        }
        self.set_size(layout, x, y0 - lowest);
    }

    /// Widths of columns and heights of rows (`litem_grid_flow_compute`).
    fn grid(&self, items: &[usize], g: &Grid, l: [i32; 3]) -> GridResult {
        let [x, y, w] = l;
        let sizes: Vec<_> = items.iter().map(|i| self.item_size(*i)).collect();
        let (columns, rows) = (g.columns.max(0) as usize, g.rows.max(0) as usize);
        let space = [i32::from(self.style.columnspace), i32::from(self.style.buttonspacey)];
        // Weighted by themselves, so that wide items count more.
        let (mut sum, mut weight) = (vec![0f32; columns], vec![0f32; columns]);
        let mut highest = vec![0i32; rows];
        let (mut all_sum, mut all_weight, mut all_highest) = (0f32, 0f32, 0);
        for (i, s) in sizes.iter().enumerate() {
            let square = s[0].wrapping_mul(s[0]) as f32;
            all_sum += square;
            all_weight += s[0] as f32;
            all_highest = all_highest.max(s[1]);
            if rows != 0 && columns != 0 {
                let (c, r) = if g.row_major { (i % columns, i / columns) } else { (i / rows, i % rows) };
                if let (Some(a), Some(b)) = (sum.get_mut(c), weight.get_mut(c)) {
                    *a += square;
                    *b += s[0] as f32;
                }
                if let Some(h) = highest.get_mut(r) {
                    *h = (*h).max(s[1]);
                }
            }
        }
        let average = all_sum / all_weight;
        let averages: Vec<f32> = sum.iter().zip(&weight).map(|(a, b)| a / b).collect();
        let mut total_w: f32 = averages.iter().sum();
        if g.even_columns {
            total_w = average.ceil() * columns as f32;
        }
        let mut total_h: f32 = highest.iter().map(|h| *h as f32).sum();
        if g.even_rows {
            total_h = (all_highest * columns as i32) as f32;
        }
        let fac = (w - (columns as i32 - 1) * space[0]) as f32 / total_w;
        let mut at_x: Vec<[i32; 2]> = Vec::new();
        for (c, average) in averages.iter().enumerate() {
            let left = at_x.last().map_or(x, |l| l[0] + l[1] + space[0]);
            let rest = columns as i32 - c as i32;
            let width = if g.even_columns {
                ((w - (left - x)) - (rest - 1) * space[0]) / rest
            } else if rest == 1 {
                w - (left - x)
            } else {
                (average * fac) as i32
            };
            at_x.push([left, width]);
        }
        let mut at_y: Vec<[i32; 2]> = Vec::new();
        for h in highest {
            let h = if g.even_rows { all_highest } else { h };
            at_y.push([at_y.last().map_or(y - h, |l| l[0] - space[1] - h), h]);
        }
        GridResult {
            average: if items.is_empty() { 0.0 } else { average },
            highest: all_highest,
            size: [
                total_w as i32 + space[0] * (columns as i32 - 1),
                (total_h + (space[1] * (rows as i32 - 1)) as f32) as i32,
            ],
            columns: at_x,
            rows: at_y,
        }
    }

    fn estimate_grid(&mut self, layout: usize, items: &[usize], mut g: Grid) {
        let Some(l) = self.layout(layout) else { return };
        let at = [l.x, l.y, l.w];
        let first = self.grid(items, &Grid { columns: 0, rows: 0, ..g }, at);
        g.items = items.len() as i32;
        g.columns = if g.wanted > 0 {
            g.wanted
        } else if first.average == 0.0 {
            1
        } else {
            ((at[2] as f32 / first.average) as i32).max(1).min(g.items)
        };
        let div = |a: i32, b: i32| (a as f32 / b as f32).ceil() as i32;
        g.rows = div(g.items, g.columns);
        // Fill the last row or column better, and keep to multiples if asked.
        let modulo = if g.wanted < -1 { -g.wanted } else { 0 };
        let step = modulo.max(1);
        if g.row_major {
            if modulo != 0 && g.columns % modulo != 0 && g.columns > modulo {
                g.columns -= g.columns % modulo;
            }
            g.rows = div(g.items, g.columns);
            while g.columns - step > 0 && div(g.items, g.columns - step) <= g.rows {
                g.columns -= step;
            }
        } else {
            if modulo != 0 && g.rows % modulo != 0 {
                g.rows = (g.rows + modulo - g.rows % modulo).min(g.items);
            }
            g.columns = div(g.items, g.rows);
            while g.rows - step > 0 && div(g.items, g.rows - step) <= g.columns {
                g.rows -= step;
            }
        }
        let size = if g.even_columns && g.even_rows {
            let space = [i32::from(self.style.columnspace), i32::from(self.style.buttonspacey)];
            [
                (g.columns as f32 * first.average) as i32 + space[0] * (g.columns - 1),
                g.rows * first.highest + space[1] * (g.rows - 1),
            ]
        } else {
            self.grid(items, &g, at).size
        };
        if let Some(l) = self.layout_mut(layout) {
            l.kind = Kind::GridFlow(g);
            [l.w, l.h] = size;
        }
    }

    /// `Layout::resolve`.
    fn resolve_layout(&mut self, layout: usize) {
        let items = self.children(layout);
        let Some(l) = self.layout(layout).filter(|_| !items.is_empty()) else { return };
        let (align, active, enabled, kind) = (l.align, l.active, l.enabled, l.kind.clone());
        if align {
            self.align_groups += 1;
            self.set_align_group(layout, self.align_groups);
        }
        if !active {
            self.set_flag(layout, flag::INACTIVE);
        }
        if !enabled {
            self.set_flag(layout, flag::DISABLED);
        }
        match kind {
            Kind::RootRow | Kind::Row => self.resolve_row(layout, &items),
            Kind::RootColumn => {
                let menu = self.root_kind(LayoutId(layout)) == LayoutType::Menu;
                self.resolve_column(layout, &items, false, menu);
            }
            Kind::Column => self.resolve_column(layout, &items, false, false),
            Kind::Box { button } => self.resolve_box(layout, &items, button),
            Kind::ColumnFlow { columns, .. } => self.resolve_flow(layout, &items, columns),
            Kind::GridFlow(g) => self.resolve_grid(layout, &items, &g),
            Kind::Absolute => self.resolve_absolute(layout, &items),
            Kind::Split { factor } => self.resolve_split(layout, &items, factor),
            Kind::Overlap => {
                let Some(l) = self.layout(layout) else { return };
                let (x, y, w, mut h) = (l.x, l.y, l.w, l.h);
                for item in &items {
                    let size = self.item_size(*item);
                    self.place(*item, x, y - size[1], w, size[1]);
                    h = h.max(size[1]);
                }
                if let Some(l) = self.layout_mut(layout) {
                    (l.y, l.h) = (y - h, h);
                }
            }
            Kind::PanelHeader { name } => {
                let Some(item) = items.first() else { return };
                let height = self.item_size(*item)[1];
                let Some(l) = self.layout_mut(layout) else { return };
                l.y -= height;
                let (x, y, w, h) = (l.x, l.y, l.w, l.h);
                self.place(*item, x, y, w, height);
                self.panel_headers.push(PanelHeader { y: [y as f32, (y + h) as f32], name });
            }
            Kind::PanelBody => {
                self.resolve_column(layout, &items, false, false);
                let Some(l) = self.layout(layout) else { return };
                let space = l.parent.and_then(|p| self.layout(p)).map_or(0, |p| p.space);
                self.panel_bodies.push([(l.y - space) as f32, (l.y + l.h + space) as f32]);
            }
        }
        let boxed = self.items.get(layout).is_some_and(|i| i.box_item);
        for item in items {
            let Some(i) = self.items.get_mut(item) else { continue };
            i.box_item |= boxed;
            if let Node::Button(b) = i.node {
                if boxed && let Some(b) = self.block.buttons.get_mut(b) {
                    b.drawflag |= draw::BOX_ITEM;
                }
            } else {
                self.resolve_layout(item);
            }
        }
    }

    /// `item_align`.
    fn set_align_group(&mut self, layout: usize, group: i32) {
        for item in self.children(layout) {
            let (button, deeper) = match self.items.get(item).map(|i| &i.node) {
                Some(Node::Button(b)) => (Some(*b), false),
                Some(Node::Layout(l)) => match l.kind {
                    Kind::Absolute | Kind::Overlap => (None, false),
                    Kind::Box { button } => (Some(button), false),
                    _ => (None, l.align),
                },
                None => (None, false),
            };
            if let Some(b) = button.and_then(|b| self.block.buttons.get_mut(b)).filter(|b| b.align_group == 0) {
                b.align_group = group;
            }
            if deeper {
                self.set_align_group(item, group);
            }
        }
    }

    fn set_flag(&mut self, layout: usize, flags: i64) {
        for item in self.children(layout) {
            match self.items.get(item).map(|i| &i.node) {
                Some(Node::Button(b)) => {
                    if let Some(b) = self.block.buttons.get_mut(*b) {
                        b.flag |= flags;
                    }
                }
                _ => self.set_flag(item, flags),
            }
        }
    }

    /// `LayoutRow::resolve_impl`.
    fn resolve_row(&mut self, layout: usize, items: &[usize]) {
        let Some(l) = self.layout(layout) else { return };
        let (x0, y, full, space, align) = (l.x, l.y, l.w, l.space, l.alignment);
        let own_fixed = self.items.get(layout).is_some_and(|i| i.fixed);
        let widths: Vec<i32> = items.iter().map(|i| self.item_size(*i)[0]).collect();
        let mut total: i32 = widths.iter().sum();
        if total == 0 {
            return;
        }
        let mut w = full;
        if w != 0 {
            w -= (items.len() as i32 - 1) * space;
        }
        let least_of = |v: i32| (2 * self.ui.unit()).min(v);
        let last = items.len() - 1;
        // An item keeps its least width if its share is smaller; then the others share again.
        struct Entry {
            item: usize,
            width: i32,
            least: i32,
            button: bool,
            fixed: bool,
            /// Is fixed though its own alignment would let it grow.
            eased: bool,
            auto: bool,
        }
        let mut entries: Vec<Entry> = items
            .iter()
            .zip(&widths)
            .map(|(item, width)| {
                let i = self.items.get(*item);
                let own = match i.map(|i| &i.node) {
                    Some(Node::Layout(l)) => Some(l.alignment),
                    _ => None,
                };
                Entry {
                    item: *item,
                    width: *width,
                    least: least_of(*width),
                    button: own.is_none(),
                    fixed: i.is_some_and(|i| i.fixed),
                    eased: matches!(own, Some(LayoutAlign::Right | LayoutAlign::Center))
                        && align == LayoutAlign::Expand
                        && own_fixed,
                    auto: i.is_some_and(|i| i.auto_fixed),
                }
            })
            .collect();
        let (mut fixed_w, mut last_w, mut free_w);
        (fixed_w, last_w) = (0, 0);
        loop {
            let (mut x, mut again, mut left, mut extra) = (0, false, total, 0f32);
            free_w = 0;
            for (n, e) in entries.iter_mut().enumerate().filter(|e| !e.1.auto) {
                let new =
                    if w - last_w > 0 { fit(e.width, x, total, w - last_w, n == last, align, &mut extra) } else { 0 };
                x += new;
                let min_flag = e.fixed && !e.eased;
                if (new < e.least || min_flag) && w != 0 {
                    e.auto = true;
                    fixed_w += if !e.button && e.fixed { e.width } else { e.least };
                    again = true;
                    left -= e.width;
                } else {
                    free_w += e.width;
                }
            }
            total = left;
            last_w = fixed_w;
            if !again {
                break;
            }
        }
        for e in &entries {
            if let Some(i) = self.items.get_mut(e.item) {
                i.auto_fixed = e.auto;
            }
        }
        let offset = match align {
            _ if free_w + fixed_w <= 0 || free_w + fixed_w >= w => 0,
            LayoutAlign::Right => w - (fixed_w + free_w),
            LayoutAlign::Center => (w - (fixed_w + free_w)) / 2,
            _ => 0,
        };
        let (mut free_x, mut fixed_x, mut extra, mut x, mut last_free) = (0, 0, 0f32, x0, None);
        for (n, e) in entries.iter().enumerate() {
            let height = self.item_size(e.item)[1];
            let width;
            if e.auto {
                let least = if !e.button && e.fixed { e.width } else { e.least };
                width = fit(least, fixed_x, fixed_w, w.min(fixed_w), n == last, align, &mut extra);
                fixed_x += width;
            } else {
                width = fit(e.width, free_x, free_w, w - fixed_w, n == last, align, &mut extra);
                free_x += width;
                last_free = Some(n);
            }
            self.place(e.item, x + offset, y - height, width, height);
            x += width + if n == last { 0 } else { space };
        }
        // What rounding left over goes to the last one that can take it.
        let over = full - (x - x0);
        if over > 0
            && align == LayoutAlign::Expand
            && let Some(free) = last_free
            && entries.last().is_some_and(|e| e.auto)
        {
            for (n, e) in entries.iter().enumerate().skip(free) {
                self.shift(e.item, if n == free { 0 } else { over }, over);
            }
        }
        if let Some(l) = self.layout_mut(layout) {
            (l.w, l.h, l.x, l.y) = (x - x0, 0, x, y);
        }
    }

    /// `LayoutColumn::resolve_impl`.
    fn resolve_column(&mut self, layout: usize, items: &[usize], boxed: bool, menu: bool) {
        let Some(l) = self.layout(layout) else { return };
        let (x, top, w, space) = (l.x, l.y, l.w, l.space);
        let mut y = top;
        for (n, item) in items.iter().enumerate() {
            let size = self.item_size(*item);
            y -= size[1];
            self.place(*item, x, y, if menu { size[0] } else { w }, size[1]);
            y -= self.spaces_after(items, n, boxed) * space;
            if boxed && let Some(i) = self.items.get_mut(*item) {
                i.box_item = true;
            }
        }
        if let Some(l) = self.layout_mut(layout) {
            (l.h, l.y) = (top - y, y);
        }
    }

    fn resolve_box(&mut self, layout: usize, items: &[usize], button: usize) {
        let space = self.box_space(layout);
        let Some(l) = self.layout_mut(layout) else { return };
        let (w, h) = (l.w, l.h);
        l.x += space;
        l.y -= space;
        if w != 0 {
            l.w -= 2 * space;
        }
        if h != 0 {
            l.h -= 2 * space;
        }
        self.resolve_column(layout, items, true, false);
        let Some(l) = self.layout_mut(layout) else { return };
        l.x -= space;
        l.y -= space;
        if w != 0 {
            l.w += 2 * space;
        }
        if h != 0 {
            l.h += 2 * space;
        }
        let rect = rctf { xmin: l.x as f32, xmax: (l.x + l.w) as f32, ymin: l.y as f32, ymax: (l.y + l.h) as f32 };
        if let Some(b) = self.block.buttons.get_mut(button) {
            b.rect = rect;
        }
    }

    fn resolve_flow(&mut self, layout: usize, items: &[usize], columns: i32) {
        let Some(l) = self.layout(layout) else { return };
        let (x0, y0, full, align) = (l.x, l.y, l.w, l.alignment);
        let (between, below) = (i32::from(self.style.columnspace), i32::from(self.style.buttonspacey));
        let columns = columns.max(1);
        let total: i32 = items.iter().map(|i| self.item_size(*i)[1]).sum();
        let share = total / columns;
        let mut w = (full - (columns - 1) * between) / columns;
        let (mut x, mut y, mut column_y, mut lowest, mut column) = (x0, y0, 0, 0, 0);
        for item in items {
            let size = self.item_size(*item);
            let width = if align == LayoutAlign::Expand { w } else { w.min(size[0]) };
            y -= size[1];
            column_y -= size[1];
            self.place(*item, x, y, width, size[1]);
            y -= below;
            lowest = lowest.min(y);
            if column < columns - 1 && column_y <= -share {
                x += w + between;
                y = y0;
                column_y = 0;
                column += 1;
                let rest = columns - column;
                w = (full - (x - x0) - (rest - 1) * between) / rest;
            }
        }
        if let Some(l) = self.layout_mut(layout) {
            (l.h, l.x, l.y) = (y0 - lowest, x, lowest);
        }
    }

    fn resolve_grid(&mut self, layout: usize, items: &[usize], g: &Grid) {
        let Some(l) = self.layout(layout) else { return };
        let (x, y, w, align) = (l.x, l.y, l.w, l.alignment);
        let at = self.grid(items, g, [x, y, w]);
        let (columns, rows) = (g.columns.max(1) as usize, g.rows.max(1) as usize);
        for (i, item) in items.iter().enumerate() {
            let (c, r) = if g.row_major { (i % columns, i / columns) } else { (i / rows, i % rows) };
            let (Some([x, w]), Some([y, h])) = (at.columns.get(c), at.rows.get(r)) else { continue };
            let size = self.item_size(*item);
            let size = if align == LayoutAlign::Expand { [*w, *h] } else { [size[0].min(*w), size[1].min(*h)] };
            self.place(*item, *x, *y, size[0], size[1]);
        }
        if let (Some(last_x), Some(last_y), Some(l)) = (at.columns.last(), at.rows.last(), self.layout_mut(layout)) {
            l.h = y - last_y[0];
            l.x = (last_x[0] - x) + last_x[1];
            l.y = y - l.h;
        }
    }

    fn resolve_absolute(&mut self, layout: usize, items: &[usize]) {
        let Some(l) = self.layout(layout) else { return };
        let (x0, y0, w, h) = (l.x, l.y, l.w, l.h);
        let places: Vec<_> = items.iter().map(|i| (*i, self.item_offset(*i), self.item_size(*i))).collect();
        let low = places.iter().fold([1_000_000; 2], |l, p| [l[0].min(p.1[0]), l[1].min(p.1[1])]);
        let high = places.iter().fold([0; 2], |h, p| [h[0].max(p.1[0] + p.2[0]), h[1].max(p.1[1] + p.2[1])]);
        let total = [high[0] - low[0], high[1] - low[1]];
        let scale = |room: i32, total: i32| if room != 0 && total > 0 { room as f32 / total as f32 } else { 1.0 };
        let (sx, sy) = (scale(w, total[0]), scale(h, total[1]));
        let y = (y0 as f32 - sy * total[1] as f32) as i32;
        let scaled = |at: i32, size: i32, low: i32, by: f32| {
            if by == 1.0 {
                return (at - low, size);
            }
            let new = ((at - low) as f32 * by) as i32;
            (new, ((at - low + size) as f32 * by - new as f32) as i32)
        };
        for (item, at, size) in places {
            let (dx, w) = scaled(at[0], size[0], low[0], sx);
            let (dy, h) = scaled(at[1], size[1], low[1], sy);
            self.place(item, x0 + dx, y + dy, w, h);
        }
        if let Some(l) = self.layout_mut(layout) {
            l.w = (sx * total[0] as f32) as i32;
            (l.h, l.x, l.y) = (y0 - y, x0 + l.w, y);
        }
    }

    fn resolve_split(&mut self, layout: usize, items: &[usize], factor: f32) {
        let Some(l) = self.layout(layout) else { return };
        let (x0, y, space) = (l.x, l.y, l.space);
        let n = items.len() as i32;
        let factor = if factor == 0.0 { 1.0 / n as f32 } else { factor };
        let w = l.w - (n - 1) * space;
        let first = (w as f32 * factor) as i32;
        let (mut x, mut width, mut extra) = (x0, first.max(0), 0f32);
        for (i, item) in items.iter().enumerate() {
            let height = self.item_size(*item)[1];
            self.place(*item, x, y - height, width, height);
            x += width;
            if i + 1 < items.len() {
                let next = extra + (w - first) as f32 / (n as f32 - 1.0);
                extra = next - (next as i32) as f32;
                width = (next as i32).max(0);
                x += space;
            }
        }
        if let Some(l) = self.layout_mut(layout) {
            (l.w, l.h, l.x) = (x - x0, 0, x);
        }
    }

    /// Places everything (`block_layout_resolve`): where the last layout ended. The layouts are
    /// gone after it, the buttons stay.
    pub fn resolve(&mut self) -> [i32; 2] {
        let mut end = [0; 2];
        for root in 0..self.roots.len() {
            self.add_padding(root);
            let Some(layout) = self.roots.get(root).map(|r| r.layout) else { continue };
            self.estimate(layout);
            self.resolve_layout(layout);
            end = self.layout(layout).map_or([0; 2], |l| [l.x, l.y]);
        }
        self.roots.clear();
        self.items.clear();
        end
    }
}

struct GridResult {
    average: f32,
    highest: i32,
    size: [i32; 2],
    /// Left edge and width.
    columns: Vec<[i32; 2]>,
    /// Lower edge and height.
    rows: Vec<[i32; 2]>,
}
