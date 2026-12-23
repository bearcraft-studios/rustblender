// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/interface/interface_intern.hh and
// source/blender/editors/include/UI_interface_c.hh (v5.3.1).

//! Buttons and the blocks that hold them.
//!
//! A button here has its text, value and range as plain values. In Blender it points at the
//! property it shows and reads it on every redraw (`button_update`); the layout will do that
//! through RNA when it makes the buttons, so nothing here reaches into DNA.

use super::items::{Link, MenuOf, Operation};
use super::style::Align;
use super::tree_view::{ViewPart, ViewState};
use blenfont::Icon;
use dna::{rctf, rcti};

/// `ButtonType`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ButtonType {
    But,
    Row,
    Text,
    TextBox,
    Menu,
    ButMenu,
    Num,
    NumSlider,
    Toggle,
    ToggleN,
    IconToggle,
    IconToggleN,
    ButToggle,
    Checkbox,
    CheckboxN,
    Color,
    Tab,
    Popover,
    Scroll,
    Block,
    Label,
    KeyEvent,
    HsvCube,
    Pulldown,
    Roundbox,
    ColorBand,
    Unitvec,
    Curve,
    CurveProfile,
    ListBox,
    ListRow,
    HsvCircle,
    TrackPreview,
    SearchMenu,
    Extra,
    PreviewTile,
    HotkeyEvent,
    Image,
    Histogram,
    Waveform,
    Vectorscope,
    Progress,
    NodeSocket,
    Sepr,
    SeprLine,
    SeprSpacer,
    Grip,
    Decorator,
    ViewItem,
}

/// `EmbossType`: how a button stands out.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Emboss {
    /// As its kind of widget.
    #[default]
    Emboss,
    /// Only its icon and text.
    None,
    /// An item of a menu.
    Pulldown,
    PieMenu,
    /// As `None`, unless it is animated, driven or in alert.
    NoneOrStatus,
    /// What the block has.
    Undefined,
}

/// `ButtonFlag` and `ButtonFlagInternal`.
pub mod flag {
    pub const SELECT: i64 = 1 << 0;
    /// Scrolled out of its list.
    pub const SCROLLED: i64 = 1 << 1;
    pub const HOVER: i64 = 1 << 2;
    pub const HAS_ICON: i64 = 1 << 3;
    pub const HIDDEN: i64 = 1 << 4;
    pub const SELECT_DRAW: i64 = 1 << 5;
    pub const SEARCH_FILTER_NO_MATCH: i64 = 1 << 6;
    pub const ICON_SUBMENU: i64 = 1 << 8;
    pub const ICON_PREVIEW: i64 = 1 << 9;
    pub const NODE_LINK: i64 = 1 << 10;
    pub const NODE_ACTIVE: i64 = 1 << 11;
    /// Dragging over others sets them alike.
    pub const DRAG_LOCK: i64 = 1 << 12;
    /// The same, but only in a column: for tabs that stand over each other.
    pub const DRAG_LOCK_X: i64 = DRAG_LOCK | 1 << 13;
    pub const DISABLED: i64 = 1 << 14;
    pub const ANIMATED: i64 = 1 << 15;
    pub const ANIMATED_KEY: i64 = 1 << 16;
    pub const DRIVEN: i64 = 1 << 17;
    pub const REDALERT: i64 = 1 << 18;
    pub const INACTIVE: i64 = 1 << 19;
    pub const LAST_ACTIVE: i64 = 1 << 20;
    pub const UNDO: i64 = 1 << 21;
    pub const ACTIVE_DEFAULT: i64 = 1 << 23;
    pub const LIST_ITEM: i64 = 1 << 24;
    pub const DRAG_MULTI: i64 = 1 << 25;
    /// Begins to be edited as soon as its region opens.
    pub const ACTIVATE_ON_INIT: i64 = 1 << 26;
    /// The text has a shortcut behind a `|`.
    pub const HAS_SEP_CHAR: i64 = 1 << 27;
    /// Every letter typed counts at once.
    pub const TEXTEDIT_UPDATE: i64 = 1 << 29;
    /// Has a button to empty it.
    pub const VALUE_CLEAR: i64 = 1 << 30;
    pub const OVERRIDDEN: i64 = 1 << 31;
    pub const FORCE_SEMI_MODAL_ACTIVE: i64 = 1 << 33;
}

/// `ButtonDrawFlag`.
pub mod draw {
    pub const TEXT_LEFT: i32 = 1 << 1;
    pub const ICON_LEFT: i32 = 1 << 2;
    pub const TEXT_RIGHT: i32 = 1 << 3;
    pub const NO_TOOLTIP: i32 = 1 << 4;
    pub const HAS_QUICK_TOOLTIP: i32 = 1 << 5;
    pub const NO_TEXT_PADDING: i32 = 1 << 6;
    pub const NO_PREVIEW_PADDING: i32 = 1 << 7;
    pub const ALIGN_TOP: i32 = 1 << 14;
    pub const ALIGN_LEFT: i32 = 1 << 15;
    pub const ALIGN_RIGHT: i32 = 1 << 16;
    pub const ALIGN_DOWN: i32 = 1 << 17;
    pub const ALIGN: i32 = ALIGN_TOP | ALIGN_LEFT | ALIGN_RIGHT | ALIGN_DOWN;
    pub const ALIGN_STITCH_TOP: i32 = 1 << 18;
    pub const ALIGN_STITCH_LEFT: i32 = 1 << 19;
    pub const ALIGN_ALL: i32 = ALIGN | ALIGN_STITCH_TOP | ALIGN_STITCH_LEFT;
    /// Inside a box: text in the box's colours.
    pub const BOX_ITEM: i32 = 1 << 20;
    pub const HOVER_LEFT: i32 = 1 << 21;
    pub const HOVER_RIGHT: i32 = 1 << 22;
    pub const ICON_REVERSE: i32 = 1 << 23;
    pub const ANIMATED_CHANGED: i32 = 1 << 24;
    pub const CHECKBOX_INVERT: i32 = 1 << 25;
    /// Stands for several values that differ.
    pub const INDETERMINATE: i32 = 1 << 26;
    pub const ICON_INVERT: i32 = 1 << 27;
}

/// `BlockFlag`.
pub mod block_flag {
    pub const LOOP: i32 = 1 << 0;
    pub const NUMSELECT: i32 = 1 << 1;
    pub const NO_WIN_CLIP: i32 = 1 << 2;
    pub const CLIPBOTTOM: i32 = 1 << 3;
    pub const CLIPTOP: i32 = 1 << 4;
    pub const MOVEMOUSE_QUIT: i32 = 1 << 5;
    pub const KEEP_OPEN: i32 = 1 << 6;
    pub const POPUP: i32 = 1 << 7;
    pub const SEARCH_MENU: i32 = 1 << 9;
    pub const POPUP_MEMORY: i32 = 1 << 10;
    pub const CLIP_EVENTS: i32 = 1 << 11;
    pub const POPUP_HOLD: i32 = 1 << 18;
    pub const LIST_ITEM: i32 = 1 << 19;
    pub const PIE_MENU: i32 = 1 << 20;
    pub const POPOVER: i32 = 1 << 21;
    pub const POPOVER_ONCE: i32 = 1 << 22;
    pub const SHOW_SHORTCUT_ALWAYS: i32 = 1 << 23;
    pub const NO_DRAW_OVERRIDDEN_STATE: i32 = 1 << 24;
    pub const SEARCH_ONLY: i32 = 1 << 25;
    pub const QUICK_SETUP: i32 = 1 << 26;
    pub const NO_ACCELERATOR_KEYS: i32 = 1 << 27;
}

/// Which way a menu opens (`UI_DIR_*`).
pub mod direction {
    pub const UP: i32 = 1 << 0;
    pub const DOWN: i32 = 1 << 1;
    pub const LEFT: i32 = 1 << 2;
    pub const RIGHT: i32 = 1 << 3;
}

/// `PropertyScaleType`: how a slider's length follows its value.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Scale {
    #[default]
    Linear,
    Logarithmic,
    Cubic,
}

/// What only some kinds of button have (the structs derived from `Button`).
#[derive(Clone, PartialEq, Debug, Default)]
pub enum Extra {
    #[default]
    None,
    Label {
        alpha_factor: f32,
        icon_border: bool,
        align: Align,
    },
    Push {
        as_link: bool,
        as_overlay: bool,
    },
    Separator {
        vertical: bool,
    },
    Scroll {
        visual_height: f32,
    },
    Progress {
        factor: f32,
        ring: bool,
    },
    Slider {
        step_size: f32,
        precision: f32,
        scale: Scale,
    },
    /// A colour in display values.
    Color {
        rgba: [f32; 4],
    },
    Tab {
        menu: String,
    },
    ViewItem {
        active: bool,
        selected: bool,
        /// 0: as the button.
        draw_width: i32,
        draw_height: i32,
    },
}

/// A small icon at a button's right end that does something of its own (`ButtonExtraOpIcon`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ExtraIcon {
    pub icon: Icon,
    pub highlighted: bool,
    pub disabled: bool,
}

/// `Button`.
#[derive(Clone)]
pub struct Button {
    pub kind: ButtonType,
    pub flag: i64,
    pub drawflag: i32,
    /// In the block's own units, y up.
    pub rect: rctf,
    /// The text it was made with.
    pub str: String,
    /// The text it shows, with its value.
    pub drawstr: String,
    pub icon: Icon,
    /// Added to the icon when it is on.
    pub iconadd: i16,
    pub icon_scale: f32,
    pub emboss: Emboss,
    /// A colour of its own when its opacity isn't 0.
    pub col: [u8; 4],
    pub value: f64,
    pub softmin: f32,
    pub softmax: f32,
    pub hardmin: f32,
    pub hardmax: f32,
    /// Buttons with the same number other than 0 are joined.
    pub align_group: i32,
    /// Is a menu of its own, held down.
    pub has_hold_action: bool,
    /// Has the pointer or the keyboard.
    pub active: bool,
    /// Which way its menu is open.
    pub menu_direction: i32,
    /// The letter that chooses it in a menu, lower case.
    pub menu_key: u8,
    pub extra_icons: Vec<ExtraIcon>,
    pub placeholder: Option<String>,
    pub tip: Option<String>,
    /// Belongs to a tool bar (`but_is_tool`).
    pub is_tool: bool,
    /// The property it shows and changes.
    pub link: Option<Box<Link>>,
    /// A unit of its own (`PROP_UNIT_*`) instead of the property's.
    pub unit_type: i32,
    pub operation: Option<Box<Operation>>,
    /// What it opens, and the operator that menu is of.
    pub menu: MenuOf,
    pub menu_operation: Option<Box<Operation>>,
    /// The collection its value is looked for in, if not all data of the property's type.
    pub search_in: Option<Box<Link>>,
    /// What is found is a suggestion, others are taken too.
    pub suggestions: bool,
    /// Why it can't be used.
    pub disabled_info: Option<String>,
    /// The little number over its icon and that number's colour, the text's if its opacity is 0
    /// (`Button::icon_overlay_text`).
    pub icon_overlay: Option<Box<(String, [u8; 4])>>,
    /// What runs after its value was applied (`UI_but_func_set`).
    pub func: Option<Box<crate::outliner::restrict::Callback>>,
    /// The `uiList` it is part of: the box around it, its scroll bar, the grip.
    pub list: Option<rna::DataPtr>,
    /// What it is of which of the block's views.
    pub view: Option<(usize, ViewPart)>,
    pub extra: Extra,
}

impl Button {
    #[must_use]
    pub fn new(kind: ButtonType, text: &str, rect: rctf) -> Button {
        Button {
            kind,
            flag: 0,
            drawflag: 0,
            rect,
            str: text.to_owned(),
            drawstr: text.to_owned(),
            icon: Icon::NONE,
            iconadd: 0,
            icon_scale: 1.0,
            emboss: Emboss::Emboss,
            col: [0; 4],
            value: 0.0,
            softmin: 0.0,
            softmax: 0.0,
            hardmin: 0.0,
            hardmax: 0.0,
            align_group: 0,
            has_hold_action: false,
            active: false,
            menu_direction: 0,
            menu_key: 0,
            extra_icons: Vec::new(),
            placeholder: None,
            tip: None,
            is_tool: false,
            link: None,
            unit_type: 0,
            operation: None,
            menu: MenuOf::None,
            menu_operation: None,
            search_in: None,
            suggestions: false,
            disabled_info: None,
            icon_overlay: None,
            func: None,
            list: None,
            view: None,
            extra: Extra::None,
        }
    }

    #[must_use]
    pub fn has(&self, flags: i64) -> bool {
        self.flag & flags != 0
    }

    #[must_use]
    pub fn draws(&self, flags: i32) -> bool {
        self.drawflag & flags != 0
    }

    /// `button_is_interactive`: the pointer can do something with it. `labeledit` is for fields that
    /// look like labels. Nothing can be dragged by its label yet (`button_drag_is_draggable`).
    #[must_use]
    pub fn is_interactive(&self, labeledit: bool) -> bool {
        use ButtonType as B;
        !matches!(self.kind, B::Label | B::PreviewTile | B::Roundbox | B::Sepr | B::SeprLine | B::ListBox)
            && !self.has(flag::HIDDEN | flag::SCROLLED)
            && !(self.kind == B::Text && matches!(self.emboss, Emboss::None | Emboss::NoneOrStatus) && !labeledit)
            && !(self.kind == B::ListRow && labeledit)
    }

    /// The icon to show now (`button_icon`).
    #[must_use]
    pub fn shown_icon(&self) -> Icon {
        if !self.has(flag::HAS_ICON) {
            return Icon::NONE;
        }
        let add = if self.draws(draw::ICON_REVERSE) { -self.iconadd } else { self.iconadd };
        Icon(self.icon.0.wrapping_add_signed(add))
    }

    /// `def_but_icon`.
    pub fn set_icon(&mut self, icon: Icon) {
        self.icon = icon;
        self.flag |= flag::HAS_ICON;
        if !self.str.is_empty() {
            self.drawflag |= draw::ICON_LEFT;
        }
    }

    /// `button_configure_search`: a field that looks for its value. `found` says whether there is
    /// anything to look in.
    pub fn make_search(&mut self, clears: bool, found: bool) {
        if !found {
            self.flag |= flag::DISABLED;
            return;
        }
        self.hardmax = self.hardmax.max(256.0);
        self.drawflag |= draw::ICON_LEFT | draw::TEXT_LEFT;
        self.flag = self.flag & !flag::DISABLED | if clears { flag::VALUE_CLEAR } else { 0 };
    }

    #[must_use]
    pub fn is_link(&self) -> bool {
        self.kind == ButtonType::But && matches!(self.extra, Extra::Push { as_link: true, .. })
    }
}

/// `Block`: buttons that are laid out and drawn together.
#[derive(Clone)]
pub struct Block {
    pub name: String,
    pub buttons: Vec<Button>,
    /// Around all buttons, in the block's own units.
    pub rect: rctf,
    /// How much smaller the view is drawn: units for one pixel.
    pub aspect: f32,
    pub flag: i32,
    pub direction: i32,
    pub emboss: Emboss,
    /// Colours as in menus and pop-overs.
    pub popup_theme: bool,
    /// Some button opens a menu to the side, so all leave room for the arrow.
    pub contains_submenu: bool,
    /// Its tree views.
    pub views: Vec<ViewState>,
}

impl Block {
    #[must_use]
    pub fn new(name: &str, emboss: Emboss) -> Block {
        Block {
            name: name.to_owned(),
            buttons: Vec::new(),
            rect: rctf { xmin: 0.0, xmax: 0.0, ymin: 0.0, ymax: 0.0 },
            aspect: 1.0,
            flag: 0,
            direction: 0,
            emboss,
            popup_theme: false,
            contains_submenu: false,
            views: Vec::new(),
        }
    }

    /// Adds a button with the alignment its kind has (`def_but`), and an icon if it isn't `NONE`
    /// (`def_but_icon`).
    pub fn define(&mut self, kind: ButtonType, text: &str, icon: Icon, rect: rctf) -> &mut Button {
        use ButtonType as B;
        let mut but = Button::new(kind, text, rect);
        but.emboss = self.emboss;
        let number = matches!(kind, B::Num | B::NumSlider);
        if number && !text.is_empty() && !text.ends_with(' ') {
            // Its value comes behind.
            but.str.push(' ');
        }
        let popup =
            self.flag & block_flag::LOOP != 0 && self.flag & (block_flag::POPOVER | block_flag::QUICK_SETUP) == 0;
        let left = matches!(
            kind,
            B::Menu | B::Text | B::TextBox | B::Label | B::Block | B::ButMenu | B::SearchMenu | B::Popover
        );
        if self.is_pie_menu() {
            but.drawflag |= draw::TEXT_LEFT | if text.is_empty() { 0 } else { draw::ICON_LEFT };
        } else if popup || left {
            but.drawflag |= draw::TEXT_LEFT | draw::ICON_LEFT;
        } else if number && !text.is_empty() {
            but.drawflag |= draw::TEXT_LEFT;
        }
        if icon != Icon::NONE {
            but.set_icon(icon);
        }
        self.buttons.push_mut(but)
    }

    /// `block_is_menu`: what opens over the rest and isn't kept open.
    #[must_use]
    pub fn is_menu(&self) -> bool {
        self.flag & block_flag::LOOP != 0 && self.flag & block_flag::KEEP_OPEN == 0
    }

    #[must_use]
    pub fn is_pie_menu(&self) -> bool {
        self.flag & block_flag::PIE_MENU != 0
    }

    /// Around all buttons, `extra` wider (`block_bounds_calc`).
    pub fn calculate_bounds(&mut self, extra: f32) {
        let mut all: Option<rctf> = None;
        for r in self.buttons.iter().map(|b| b.rect) {
            let a = all.get_or_insert(r);
            (a.xmin, a.xmax) = (a.xmin.min(r.xmin), a.xmax.max(r.xmax));
            (a.ymin, a.ymax) = (a.ymin.min(r.ymin), a.ymax.max(r.ymax));
        }
        if let Some(a) = all {
            self.rect = rctf { xmin: a.xmin - extra, xmax: a.xmax + extra, ymin: a.ymin - extra, ymax: a.ymax + extra };
        }
    }

    /// A place in the region's pixels (`rect_to_pixelrect`), for a block whose origin is at `offset`
    /// in its own units.
    #[must_use]
    pub fn pixel_rect(&self, r: &rctf, offset: [f32; 2]) -> rcti {
        let pixel = |v: f32, o: f32| ((v + o) / self.aspect + 0.5).floor() as i32;
        rcti {
            xmin: pixel(r.xmin, offset[0]),
            xmax: pixel(r.xmax, offset[0]),
            ymin: pixel(r.ymin, offset[1]),
            ymax: pixel(r.ymax, offset[1]),
        }
    }
}
