// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/interface/interface_widgets.cc and `icon_draw_size` in
// interface_icons.cc (v5.3.1).

//! How buttons look: every kind of widget in every state, its colours, text and icons.
//!
//! Left out so far: text being edited, text boxes, text turned by 90 degrees, colour pickers and
//! ramps, curves, scopes, pictures and previews, node sockets, pie menus' centres and, of
//! the icons that code draws, those of keys, handles, sockets and colour channels. [`draw_button`] draws nothing for those kinds.

use super::button::{Block, Button, ButtonType, Emboss, Extra, Scale, block_flag, direction, draw, flag};
use super::style::{Align, Ui, float_color, style_scaled};
use super::theme::{Rgba8, ThemeColor};
use blenfont::{Icon, IconKind};
use blenlib::math_base::unit_float_to_uchar_clamp;
use blenlib::math_color::{hsl_to_rgb, rgb_to_hsl};
use dna::{rcti, uiFontStyle, uiWidgetColors, uiWidgetStateColors};
use interface::list::{DrawList, TextShadow, Widget, corner, shadow, tria};
use std::mem::swap;
use windowmanager::rct::{cent_x, cent_y, resize, size_x, size_y, translate};
use windowmanager::screen::region_type as rgn;
use windowmanager::space::space_type;

const ELLIPSIS: &str = "\u{2026}";
/// `UI_VALUE_INDETERMINATE_CHAR`.
const INDETERMINATE: &str = "\u{2014}";
/// `UI_SEP_CHAR`: a shortcut follows.
const SEPARATOR: char = '|';
/// `NUM_BUT_PADDING_FACTOR`.
const NUMBER_PADDING: f32 = 0.425;
/// `UI_TEXT_MARGIN_X`.
const TEXT_MARGIN: f32 = 0.4;
/// `UI_INPUT_HINT_ALPHA`.
const HINT_ALPHA: f32 = 0.33;
/// `SWATCH_KEYED_BORDER`.
const SWATCH_KEYED_BORDER: i32 = 3;
/// `ICON_DEFAULT_HEIGHT`.
const ICON_SIZE: f32 = 16.0;
const ICON_SIZE_TOOLBAR: f32 = 32.0;

/// `WidgetStyle`: what a button looks like, apart from what it does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Look {
    Regular,
    Label,
    Toggle,
    Checkbox,
    Radio,
    Number,
    Slider,
    Exec,
    ToolbarItem,
    Tab,
    Name,
    MenuRadio,
    MenuIconRadio,
    Pulldown,
    MenuItem,
    MenuItemUnpadded,
    MenuItemPie,
    Icon,
    IconLabel,
    Swatch,
    Box,
    Scroll,
    ListItem,
    Progress,
}

/// Which function gives a look its colours.
#[derive(Clone, Copy, PartialEq, Eq)]
enum StateKind {
    Plain,
    Nothing,
    Label,
    Slider,
    MenuItem,
    PieMenuItem,
    /// Check boxes in pop-ups take the menu's text colours.
    OptionMenu,
}

/// `WidgetStateInfo`.
#[derive(Clone, Copy)]
struct State {
    flag: i64,
    drawflag: i32,
    emboss: Emboss,
    as_link: bool,
    hold_action: bool,
}

/// `WidgetType`.
#[derive(Clone, Copy)]
struct Kind {
    look: Look,
    state: StateKind,
    /// Has a body to draw (`draw` or `custom` is set).
    body: bool,
    wcol: uiWidgetColors,
}

/// `srgb_to_grayscale_byte`.
fn gray(c: Rgba8) -> i32 {
    (54 * i32::from(c[0]) + 182 * i32::from(c[1]) + 19 * i32::from(c[2])) / 255
}

fn set_rgb(to: &mut Rgba8, from: Rgba8) {
    *to = [from[0], from[1], from[2], to[3]];
}

/// `color_blend_v3_v3`.
fn blend(to: &mut Rgba8, with: Rgba8, fac: f32) {
    if fac != 0.0 {
        for (c, w) in to.iter_mut().zip(with).take(3) {
            *c = ((1.0 - fac) * f32::from(*c) + fac * f32::from(w)) as i32 as u8;
        }
    }
}

/// `color_blend_v4_v4v4`.
fn blend4(a: Rgba8, b: Rgba8, fac: f32) -> Rgba8 {
    let fac = i32::from(unit_float_to_uchar_clamp(fac));
    let mut out = a;
    for (o, b) in out.iter_mut().zip(b) {
        *o = ((fac * i32::from(*o) + (255 - fac) * i32::from(b)) / 256) as u8;
    }
    out
}

/// `color_ensure_contrast_v3`.
fn ensure_contrast(c: &mut Rgba8, other: Rgba8, contrast: i32) {
    let delta = gray(*c) - gray(other);
    let add = if delta >= 0 { (contrast - delta).max(0) } else { (-contrast - delta).min(0) };
    for v in c.iter_mut().take(3) {
        *v = (i32::from(*v) + add).clamp(0, 255) as u8;
    }
}

/// `color_mul_hsl_v3`.
fn multiply_hsl(c: &mut Rgba8, h: f32, s: f32, l: f32) {
    let [r, g, b, _] = float_color(*c);
    let hsl = rgb_to_hsl([r, g, b]);
    let rgb = hsl_to_rgb([hsl[0] * h, hsl[1] * s, hsl[2] * l]);
    for (v, f) in c.iter_mut().zip(rgb) {
        *v = unit_float_to_uchar_clamp(f);
    }
}

fn scale_alpha(c: &mut Rgba8, factor: f32) {
    c[3] = (f32::from(c[3]) * factor) as u8;
}

/// `widget_alpha_factor`.
fn alpha_factor(flags: i64) -> f32 {
    let hidden = flags & flag::SEARCH_FILTER_NO_MATCH != 0;
    match (flags & (flag::INACTIVE | flag::DISABLED) != 0, hidden) {
        (true, true) => 0.25,
        (true, false) | (false, true) => 0.5,
        _ => 1.0,
    }
}

/// `widget_color_disabled`.
fn make_disabled(w: &mut uiWidgetColors, flags: i64) {
    let factor = alpha_factor(flags);
    for c in
        [&mut w.outline, &mut w.outline_sel, &mut w.inner, &mut w.inner_sel, &mut w.item, &mut w.text, &mut w.text_sel]
    {
        scale_alpha(c, factor);
    }
}

/// `widget_active_color`: under the pointer.
fn make_active(w: &mut uiWidgetColors) {
    let dark = gray(w.text) > gray(w.inner);
    multiply_hsl(&mut w.inner, 1.0, 1.15, if dark { 1.2 } else { 1.1 });
    w.outline = blend4(w.outline, w.outline_sel, 0.5);
    multiply_hsl(&mut w.outline_sel, 1.0, 1.15, 1.15);
    multiply_hsl(&mut w.text, 1.0, 1.15, if dark { 1.25 } else { 0.8 });
}

/// `widget_color_blend_from_flags`: the colour for what is animated, driven or overridden.
fn status_color(w: &uiWidgetStateColors, s: &State, emboss: Emboss) -> Option<Rgba8> {
    // Nothing without a body, unless it asks for it.
    if emboss == Emboss::None {
        return None;
    }
    if s.drawflag & draw::ANIMATED_CHANGED != 0 {
        return Some(w.inner_changed_sel);
    }
    [
        (flag::ANIMATED_KEY, w.inner_key_sel),
        (flag::ANIMATED, w.inner_anim_sel),
        (flag::DRIVEN, w.inner_driven_sel),
        (flag::OVERRIDDEN, w.inner_overridden_sel),
    ]
    .into_iter()
    .find(|(f, _)| s.flag & f != 0)
    .map(|c| c.1)
}

impl Kind {
    /// `widget_type`.
    fn new(ui: &Ui<'_>, look: Look) -> Kind {
        let t = &ui.theme.tui;
        let wcol = match look {
            Look::Regular | Look::Label | Look::Icon | Look::IconLabel | Look::Swatch => t.wcol_regular,
            Look::Toggle => t.wcol_toggle,
            Look::Checkbox => t.wcol_option,
            Look::Radio => t.wcol_radio,
            Look::Number => t.wcol_num,
            Look::Slider => t.wcol_numslider,
            Look::Exec => t.wcol_tool,
            Look::ToolbarItem => t.wcol_toolbar_item,
            Look::Tab => t.wcol_tab,
            Look::Name => t.wcol_text,
            Look::MenuRadio | Look::MenuIconRadio => t.wcol_menu,
            Look::Pulldown => t.wcol_pulldown,
            Look::MenuItem | Look::MenuItemUnpadded => t.wcol_menu_item,
            Look::MenuItemPie => t.wcol_pie_menu,
            Look::Box => t.wcol_box,
            Look::Scroll => t.wcol_scroll,
            Look::ListItem => t.wcol_list_item,
            Look::Progress => t.wcol_progress,
        };
        let state = match look {
            Look::Label | Look::IconLabel => StateKind::Label,
            Look::Slider => StateKind::Slider,
            Look::Pulldown | Look::Scroll => StateKind::Nothing,
            Look::MenuItem | Look::MenuItemUnpadded => StateKind::MenuItem,
            Look::MenuItemPie => StateKind::PieMenuItem,
            _ => StateKind::Plain,
        };
        Kind { look, state, body: look != Look::Label, wcol }
    }

    /// Sets the colours for a state (the `state` functions).
    fn apply(&mut self, ui: &Ui<'_>, s: &State) {
        match self.state {
            StateKind::Nothing => {}
            StateKind::Plain => self.plain(ui, s),
            StateKind::OptionMenu => {
                set_rgb(&mut self.wcol.text, ui.theme.tui.wcol_menu_back.text);
                set_rgb(&mut self.wcol.text_sel, ui.theme.tui.wcol_menu_back.text_sel);
                self.plain(ui, s);
            }
            StateKind::Label => {
                self.plain(ui, s);
                if s.flag & flag::LIST_ITEM == 0 {
                    let text = if s.flag & flag::SELECT != 0 { ThemeColor::TextHi } else { ThemeColor::Text };
                    set_rgb(&mut self.wcol.text, ui.color(text));
                }
                if s.flag & flag::REDALERT != 0 {
                    let red = ui.color(ThemeColor::RedAlert);
                    blend(&mut self.wcol.text, red, f32::from(red[3]) / 255.0);
                }
            }
            StateKind::Slider => {
                self.plain(ui, s);
                let w = &mut self.wcol;
                if let Some(c) = status_color(&ui.theme.tui.wcol_state, s, s.emboss) {
                    // The filled part shows it too, apart from the rest.
                    let v = gray(w.item) as u8;
                    w.item = [v, v, v, w.item[3]];
                    blend(&mut w.item, c, ui.theme.tui.wcol_state.blend);
                    ensure_contrast(&mut w.item, w.inner, 30);
                }
                if s.flag & flag::SELECT != 0 {
                    swap(&mut w.shadetop, &mut w.shadedown);
                }
            }
            StateKind::MenuItem => self.menu_item(s),
            StateKind::PieMenuItem => self.pie_menu_item(s),
        }
    }

    /// `widget_state`.
    fn plain(&mut self, ui: &Ui<'_>, s: &State) {
        let t = &ui.theme.tui;
        let off = s.flag & (flag::DISABLED | flag::INACTIVE | flag::SEARCH_FILTER_NO_MATCH) != 0;
        if s.flag & flag::LIST_ITEM != 0 {
            self.wcol = t.wcol_list_item;
            if off {
                make_disabled(&mut self.wcol, s.flag);
            }
        }
        let w = &mut self.wcol;
        if s.as_link {
            (w.text, w.text_sel) = (t.link, t.link);
            if off {
                make_disabled(w, s.flag);
            }
        }
        let status = status_color(&t.wcol_state, s, s.emboss);
        let tint = |c: &mut Rgba8| {
            if let Some(status) = status {
                blend(c, status, t.wcol_state.blend);
            }
        };
        if s.flag & flag::SELECT != 0 {
            (w.inner, w.outline) = (w.inner_sel, w.outline_sel);
            tint(&mut w.inner);
            set_rgb(&mut w.text, w.text_sel);
            swap(&mut w.shadetop, &mut w.shadedown);
        } else {
            if s.flag & flag::ACTIVE_DEFAULT != 0 {
                (w.inner, w.outline, w.text) = (w.inner_sel, w.outline_sel, w.text_sel);
            }
            tint(&mut w.inner);
            if s.flag & flag::HOVER != 0 {
                make_active(w);
            }
        }
        if s.flag & flag::REDALERT != 0 {
            let red = ui.color(ThemeColor::RedAlert);
            let fac = f32::from(red[3]) / 255.0;
            if self.body && s.emboss != Emboss::None {
                blend(&mut w.outline, red, fac);
                blend(&mut w.inner, red, fac);
            } else {
                blend(&mut w.text, red, fac);
            }
        }
        if s.flag & flag::DRAG_MULTI != 0 {
            (w.inner, w.outline) = (w.inner_sel, w.outline_sel);
            swap(&mut w.shadetop, &mut w.shadedown);
            blend(&mut w.text, w.text_sel, 0.85);
        }
        if s.flag & flag::NODE_ACTIVE != 0 {
            blend(&mut w.inner, [86, 128, 194, 255], 0.3);
        }
    }

    /// `widget_state_menu_item`.
    fn menu_item(&mut self, s: &State) {
        let w = &mut self.wcol;
        let hover = s.flag & flag::HOVER != 0;
        let preview = flag::SELECT | flag::ICON_PREVIEW;
        if s.flag & flag::DISABLED != 0 {
            w.text[3] = 128;
            if hover {
                blend(&mut w.inner, w.text, 0.5);
                w.inner[3] = 64;
            }
        } else if s.flag & flag::INACTIVE != 0 {
            if hover {
                blend(&mut w.inner, w.text, 0.2);
                set_rgb(&mut w.text, w.text_sel);
                w.inner[3] = 255;
            }
            blend(&mut w.text, w.inner, 0.5);
        } else if s.flag & (flag::ACTIVE_DEFAULT | flag::SELECT_DRAW) != 0 || s.flag & preview == preview {
            (w.inner, w.outline, w.text) = (w.inner_sel, w.outline_sel, w.text_sel);
        } else if hover {
            blend(&mut w.inner, w.text, 0.2);
            blend(&mut w.outline, w.outline_sel, 0.5);
            set_rgb(&mut w.text, w.text_sel);
            (w.inner[3], w.text[3]) = (255, 255);
        } else if s.flag & flag::ICON_PREVIEW != 0 {
            set_rgb(&mut w.inner, w.text);
            w.inner[3] = 11;
        }
    }

    /// `widget_state_pie_menu_item`.
    fn pie_menu_item(&mut self, s: &State) {
        let w = &mut self.wcol;
        let (hover, select) = (s.flag & flag::HOVER != 0, s.flag & flag::SELECT != 0);
        if s.flag & flag::DISABLED != 0 && hover {
            blend(&mut w.text, w.text_sel, 0.5);
            blend(&mut w.outline, w.outline_sel, 0.5);
            w.inner = w.item;
            w.inner[3] = 64;
            return;
        }
        if select || hover {
            set_rgb(&mut w.text, w.text_sel);
            set_rgb(&mut w.outline, w.outline_sel);
        } else if s.flag & (flag::DISABLED | flag::INACTIVE) != 0 {
            blend(&mut w.text, w.inner, 0.5);
        }
        if select {
            (w.inner, w.outline) = (w.inner_sel, w.outline_sel);
        } else if hover {
            w.inner = w.item;
            blend(&mut w.outline, w.outline_sel, 0.5);
        }
    }
}

/// A widget's parts that are drawn (`WidgetBase`'s switches).
#[derive(Clone, Copy)]
struct Parts {
    inner: bool,
    outline: bool,
    emboss: bool,
}

const ALL_PARTS: Parts = Parts { inner: true, outline: true, emboss: true };

struct Painter<'a, 'b> {
    ui: &'b Ui<'a>,
    list: &'b mut DrawList,
    /// 1 / the block's aspect.
    zoom: f32,
}

fn array(r: &rcti) -> [i32; 4] {
    [r.xmin, r.xmax, r.ymin, r.ymax]
}

impl Painter<'_, '_> {
    fn pixel(&self) -> f32 {
        self.ui.pixel()
    }

    /// `widget_radius_from_zoom`.
    fn radius(&self, w: &uiWidgetColors) -> f32 {
        w.roundness * self.ui.unit() as f32 * self.zoom
    }

    fn round_box(&self, corners: u32, r: &rcti, rad: f32) -> Widget {
        Widget::round_box(corners, array(r), rad, self.pixel())
    }

    /// `widgetbase_draw`.
    fn widget(&mut self, mut w: Widget, c: &uiWidgetColors, parts: Parts) {
        let shade = |add: i16| {
            let mut out = c.inner;
            for v in out.iter_mut().take(3) {
                *v = (i32::from(*v) + i32::from(add)).clamp(0, 255) as u8;
            }
            out
        };
        let (mut inner1, mut inner2, mut outline, mut emboss, mut sign) =
            ([0u8; 4], [0u8; 4], [0u8; 4], [0u8; 4], [0u8; 4]);
        if parts.inner {
            (inner1, inner2) = if c.shaded == 0 { (c.inner, c.inner) } else { (shade(c.shadetop), shade(c.shadedown)) };
        }
        if parts.outline {
            outline = c.outline;
        }
        // Without an outline the emboss looks like a gap.
        if parts.emboss && c.outline[3] != 0 {
            emboss = self.ui.theme.tui.widget_emboss;
        }
        if w.tria_type != tria::NONE {
            sign = c.item;
        }
        if [inner1, inner2, outline, emboss, sign].iter().all(|c| c[3] == 0) {
            return;
        }
        w.inner1 = float_color(inner1);
        w.inner2 = float_color(inner2);
        w.outline = float_color(outline);
        w.emboss = float_color(emboss);
        w.tria = float_color(sign);
        self.list.widget(w);
    }

    /// `widget_but` and its likes.
    fn plain(&mut self, c: &uiWidgetColors, r: &rcti, corners: u32) {
        let w = self.round_box(corners, r, self.radius(c));
        self.widget(w, c, ALL_PARTS);
    }

    /// `widget_numbut_draw`. `bare`: only the arrows.
    fn number(
        &mut self,
        c: &mut uiWidgetColors,
        r: &mut rcti,
        s: &State,
        corners: u32,
        bare: bool,
        emboss: bool,
        always_arrows: bool,
    ) {
        let rad = self.radius(c);
        let handle = (size_x(r) / 3).min((size_y(r) as f32 * 0.7) as i32);
        let hover = s.flag & flag::HOVER != 0;
        if s.flag & flag::SELECT != 0 {
            swap(&mut c.shadetop, &mut c.shadedown);
        }
        let pixel = self.pixel();
        let body = if bare { Parts { inner: false, outline: false, emboss } } else { Parts { emboss, ..ALL_PARTS } };
        // Without a body there is no box either: nothing but an emboss that isn't seen.
        let w = if bare { None } else { Some(self.round_box(corners, r, rad)) };
        if hover || always_arrows {
            let zone = Parts { inner: true, outline: false, emboss: false };
            let mut base = *c;
            set_rgb(&mut base.item, c.text);
            if !hover {
                base.item[3] = 180;
            }
            let (left, right) = (s.drawflag & draw::HOVER_LEFT != 0, s.drawflag & draw::HOVER_RIGHT != 0);
            for side in [Side::Left, Side::Right] {
                let mut part = *r;
                let (lit, away) = match side {
                    Side::Left => {
                        part.xmax = (r.xmin as f32 + handle as f32 + pixel) as i32;
                        (left, corner::TOP_RIGHT | corner::BOTTOM_RIGHT)
                    }
                    _ => {
                        part.xmin = (r.xmax as f32 - handle as f32 - pixel) as i32;
                        (right, corner::TOP_LEFT | corner::BOTTOM_LEFT)
                    }
                };
                let mut colors = base;
                if lit {
                    make_active(&mut colors);
                }
                let mut w = self.round_box(corners & !away, &part, rad);
                w.tria_type = tria::ARROWS;
                let (size, center) = sign_place(&part, 0.6, side);
                match side {
                    Side::Left => (w.tria1_size, w.tria1_center) = (size, center),
                    _ => (w.tria2_size, w.tria2_center) = (size, center),
                }
                self.widget(w, &colors, zone);
            }
            let mut colors = *c;
            set_rgb(&mut colors.item, c.text);
            if hover && !left && !right {
                make_active(&mut colors);
            }
            let mut middle = *r;
            middle.xmin = (r.xmin as f32 + handle as f32 - pixel) as i32;
            middle.xmax = (r.xmax as f32 - handle as f32 + pixel) as i32;
            let m = self.round_box(corner::NONE, &middle, 0.0);
            self.widget(m, &colors, zone);
            if let Some(w) = w {
                self.widget(w, c, Parts { inner: false, ..body });
            }
        } else if let Some(w) = w {
            self.widget(w, c, body);
        }
        let padding = NUMBER_PADDING * size_y(r) as f32;
        r.xmin = (r.xmin as f32 + padding) as i32;
        r.xmax = (r.xmax as f32 - padding) as i32;
    }

    /// `widget_menubut` and `widget_menubut_embossn`: a button with an arrow down.
    fn menu(&mut self, c: &uiWidgetColors, r: &mut rcti, s: &State, corners: u32, bare: bool) {
        let mut w = self.round_box(corners, r, self.radius(c));
        let (width, height) = (size_x(r) as f32, size_y(r) as f32);
        // `shape_preset_trias_from_rect_menu`; nothing if it is too narrow.
        if width / height >= 0.5 {
            w.tria_type = tria::MENU;
            let x = if width > height * 1.1 { r.xmax as f32 - 0.32 * height } else { r.xmin as f32 + 0.52 * height };
            w.tria1_center = [x, r.ymin as f32 + 0.52 * height];
            w.tria1_size = 0.4 * height;
            (w.tria2_center, w.tria2_size) = (w.tria1_center, w.tria1_size);
        }
        let none = bare || matches!(s.emboss, Emboss::None | Emboss::NoneOrStatus);
        self.widget(w, c, if none { Parts { inner: false, outline: false, emboss: false } } else { ALL_PARTS });
        if !bare {
            r.xmax -= (6 * size_y(r)) / 10;
        }
    }

    /// `widget_numslider`.
    fn slider(&mut self, c: &mut uiWidgetColors, r: &mut rcti, s: &State, corners: u32, but: &Button) {
        let rad = self.radius(c);
        let back = self.round_box(corners, r, rad);
        self.widget(back, c, Parts { outline: false, ..ALL_PARTS });
        if !but.draws(draw::INDETERMINATE) {
            let selected = s.flag & flag::SELECT != 0;
            let mut fill = *c;
            set_rgb(&mut fill.outline, c.item);
            set_rgb(&mut fill.inner, c.item);
            if !selected {
                swap(&mut fill.shadetop, &mut fill.shadedown);
            }
            let scale = if let Extra::Slider { scale, .. } = but.extra { scale } else { Scale::Linear };
            let factor = slider_factor(but, scale);
            let width = size_x(r) as f32;
            let reach = factor * width;
            // A piece must be two radii wide to have its round corners; what is less is cut.
            let least = 2.0 * rad;
            let mut part = *r;
            let mut part_corners = corners;
            let mut keep = 1.0;
            if reach > width - rad {
                keep = factor;
            } else {
                part_corners &= !(corner::TOP_RIGHT | corner::BOTTOM_RIGHT);
                part.xmax = (part.xmin as f32 + reach.max(least)) as i32;
                if reach <= least {
                    keep = reach / least;
                }
            }
            let mut w = self.round_box(part_corners, &part, rad);
            w.alpha_discard = keep;
            self.widget(w, &fill, Parts { inner: true, outline: false, emboss: false });
            set_rgb(&mut c.inner, c.item);
        }
        self.widget(back, c, Parts { inner: false, outline: true, emboss: false });
        let padding = NUMBER_PADDING * size_y(r) as f32;
        r.xmax = (r.xmax as f32 - padding) as i32;
        r.xmin = (r.xmin as f32 + padding) as i32;
    }

    /// `widget_optionbut`: a check box and where its text goes.
    fn checkbox(&mut self, c: &mut uiWidgetColors, r: &mut rcti, s: &State) {
        let text_first = s.drawflag & draw::TEXT_RIGHT != 0;
        let mut b = *r;
        if text_first {
            b.xmin = b.xmax - size_y(&b);
        } else {
            b.xmax = b.xmin + size_y(&b);
        }
        let delta = ((size_y(&b) as f32 - 2.0 * self.pixel()) / 6.0) as i32;
        let (w, h) = (size_x(&b) - delta * 2, size_y(&b) - delta * 2);
        resize(&mut b, w, h);
        translate(&mut b, if text_first { delta } else { -delta }, 0);
        let mixed = s.drawflag & draw::INDETERMINATE != 0;
        if mixed {
            c.inner = blend4(c.inner, c.inner_sel, 0.75);
        }
        let mut w = self.round_box(corner::ALL, &b, c.roundness * size_y(&b) as f32);
        if mixed || s.flag & flag::SELECT != 0 {
            let half = 0.5 * size_y(&b) as f32;
            w.tria_type = if mixed { tria::DASH } else { tria::CHECK };
            w.tria1_center = [b.xmin as f32 + half, b.ymin as f32 + half];
            w.tria1_size = half;
        }
        self.widget(w, c, ALL_PARTS);
        let offset = (f64::from(delta) * 0.9) as f32;
        if text_first {
            r.xmax = (b.xmin as f32 - offset) as i32;
        } else {
            r.xmin = (b.xmax as f32 + offset) as i32;
        }
    }

    /// `draw_widget_scroll`.
    fn scroll_bar(&mut self, c: &mut uiWidgetColors, r: &rcti, slider: &rcti, pressed: bool, dots: bool) {
        let across = size_x(r) > size_y(r);
        let rad = c.roundness * if across { size_y(r) } else { size_x(r) } as f32;
        let shade_dir = if across { 1.0 } else { 0.0 };
        if across {
            swap(&mut c.shadetop, &mut c.shadedown);
        }
        let mut w = self.round_box(corner::ALL, r, rad);
        w.shade_dir = shade_dir;
        self.widget(w, c, ALL_PARTS);
        if size_x(slider) < 2 || size_y(slider) < 2 {
            return;
        }
        swap(&mut c.shadetop, &mut c.shadedown);
        c.inner = c.item;
        if c.shadetop > c.shadedown {
            c.shadetop += 20;
        } else {
            c.shadedown += 20;
        }
        if pressed {
            for v in c.inner.iter_mut().take(3) {
                *v = if *v >= 250 { 255 } else { *v + 5 };
            }
        }
        let mut w = self.round_box(corner::ALL, slider, rad);
        w.shade_dir = shade_dir;
        if dots {
            c.item = if gray(c.item) > 70 { [0, 0, 0, 128] } else { [255, 255, 255, 128] };
            w.tria_type = tria::SCROLL;
            let (sides, mut inset) =
                (if across { [Side::Left, Side::Right] } else { [Side::Bottom, Side::Top] }, *slider);
            if across {
                let by = 0.05 * self.ui.unit() as f32;
                inset.xmin = (inset.xmin as f32 + by) as i32;
                inset.xmax = (inset.xmax as f32 - by) as i32;
            }
            (w.tria1_size, w.tria1_center) = sign_place(&inset, 0.6, sides[0]);
            (w.tria2_size, w.tria2_center) = sign_place(&inset, 0.6, sides[1]);
        }
        self.widget(w, c, Parts { emboss: false, ..ALL_PARTS });
    }

    /// `widget_scroll`: a scroll bar from a button's value.
    fn scroll(&mut self, c: &mut uiWidgetColors, r: &rcti, s: &State, but: &Button) {
        let Extra::Scroll { visual_height: height } = but.extra else { return };
        let (value, low) = (but.value as f32, but.softmin);
        let size = (but.softmax + height - low).max(2.0);
        let mut slider = *r;
        if size_x(r) > size_y(r) {
            let fac = size_x(r) as f32 / size;
            slider.xmin = (slider.xmin as f32 + (fac * (value - low)).ceil()) as i32;
            slider.xmax = (slider.xmin as f32 + (fac * (height - low)).ceil()) as i32;
            let least = size_y(r);
            if size_x(&slider) < least {
                slider.xmax = slider.xmin + least;
                if slider.xmax > r.xmax {
                    slider.xmax = r.xmax;
                    slider.xmin = (slider.xmax - least).max(r.xmin);
                }
            }
        } else {
            let fac = size_y(r) as f32 / size;
            slider.ymax = (slider.ymax as f32 - (fac * (value - low)).ceil()) as i32;
            slider.ymin = (slider.ymax as f32 - (fac * (height - low)).ceil()) as i32;
            let least = size_x(r);
            if size_y(&slider) < least {
                slider.ymax = slider.ymin + least;
                if slider.ymax > r.ymax {
                    slider.ymax = r.ymax;
                    slider.ymin = (slider.ymax - least).max(r.ymin);
                }
            }
        }
        self.scroll_bar(c, r, &slider, s.flag & flag::SELECT != 0, false);
    }

    /// `widget_swatch`.
    fn swatch(&mut self, c: &uiWidgetColors, r: &mut rcti, s: &State, corners: u32, but: &Button) {
        let Extra::Color { rgba } = but.extra else { return };
        let rad = self.radius(c);
        let mut w = self.round_box(corners, r, rad);
        let mut col = if but.draws(draw::INDETERMINATE) { [0.5; 4] } else { rgba };
        let status = flag::ANIMATED | flag::ANIMATED_KEY | flag::DRIVEN | flag::OVERRIDDEN | flag::REDALERT;
        if s.flag & status != 0 || s.drawflag & draw::ANIMATED_CHANGED != 0 {
            self.widget(w, c, ALL_PARTS);
            r.xmin += SWATCH_KEYED_BORDER;
            r.xmax -= SWATCH_KEYED_BORDER;
            r.ymin += SWATCH_KEYED_BORDER;
            r.ymax -= SWATCH_KEYED_BORDER;
            w = self.round_box(corners, r, rad);
        }
        let checkers = col[3] < 1.0;
        col[3] *= alpha_factor(s.flag);
        // `widgetbase_draw_color`.
        w.outline = float_color(c.outline);
        if c.inner[3] != 0 || c.outline[3] != 0 {
            w.emboss = float_color(self.ui.theme.tui.widget_emboss);
        }
        w.alpha_discard = if checkers { -1.0 } else { 1.0 };
        (w.inner1, w.inner2) = (col, col);
        self.list.widget(w);
    }

    /// `widget_icon_has_anim`: hardly a body, but for what is animated.
    fn bare(
        &mut self,
        c: &mut uiWidgetColors,
        r: &mut rcti,
        s: &State,
        corners: u32,
        but: &Button,
        emboss: bool,
        arrows: bool,
    ) {
        let status = flag::ANIMATED | flag::ANIMATED_KEY | flag::DRIVEN | flag::OVERRIDDEN | flag::REDALERT;
        if s.flag & status != 0 && but.emboss != Emboss::None {
            let w = self.round_box(corner::ALL, r, self.radius(c));
            self.widget(w, c, Parts { outline: false, ..ALL_PARTS });
        } else if but.kind == ButtonType::Num {
            self.number(c, r, s, corners, true, emboss, arrows);
        } else if but.kind == ButtonType::Menu {
            self.menu(c, r, s, corners, true);
        }
    }

    /// `widget_roundbut_exec`.
    fn exec(&mut self, c: &mut uiWidgetColors, r: &rcti, s: &State, mut corners: u32, but: &Button, emboss: bool) {
        let mut rad = self.radius(c);
        let mut parts = Parts { emboss, ..ALL_PARTS };
        if matches!(but.extra, Extra::Push { as_overlay: true, .. }) {
            // White on a dark circle, to be seen over anything.
            rad = size_y(r) as f32 * 0.5;
            corners = corner::ALL;
            parts = Parts { outline: false, ..ALL_PARTS };
            let hover = but.has(flag::HOVER);
            c.inner = [0, 0, 0, if hover { 120 } else { 100 }];
            c.text = [255, 255, 255, if hover { 255 } else { 230 }];
            (c.inner_sel, c.text_sel) = (c.inner, c.text);
        }
        let mut w = self.round_box(corners, r, rad);
        if s.hold_action {
            w.tria_type = tria::HOLD_ACTION_ARROW;
            (w.tria1_size, w.tria1_center) = sign_place(r, 0.75, Side::Right);
        }
        self.widget(w, c, parts);
    }

    /// `widget_progress_type_bar`.
    fn progress(&mut self, c: &mut uiWidgetColors, r: &rcti, corners: u32, but: &Button) {
        let Extra::Progress { factor, ring: false } = but.extra else { return };
        let rad = self.radius(c);
        let w = self.round_box(corners, r, rad);
        self.widget(w, c, ALL_PARTS);
        let mut bar = *r;
        bar.xmax = (bar.xmin as f32 + (factor * size_x(r) as f32).max(rad)) as i32;
        set_rgb(&mut c.inner, c.item);
        let w = self.round_box(corners, &bar, rad);
        self.widget(w, c, ALL_PARTS);
    }

    /// `widget_list_itembut`.
    fn list_item(&mut self, c: &mut uiWidgetColors, r: &rcti, s: &State, but: &Button) {
        let mut at = *r;
        let mut selected = s.flag & flag::SELECT != 0;
        if let Extra::ViewItem { active, selected: chosen, draw_width, draw_height } = but.extra {
            if !active && chosen {
                c.inner = c.inner_sel;
                blend(&mut c.inner, c.outline, 0.5);
                selected = true;
            }
            let (w, h) = (size_x(&at), size_y(&at));
            resize(
                &mut at,
                if draw_width > 0 { (self.zoom * draw_width as f32) as i32 } else { w },
                if draw_height > 0 { (self.zoom * draw_height as f32) as i32 } else { h },
            );
        }
        if s.flag & flag::HOVER != 0 {
            blend(&mut c.inner, c.text, 0.2);
            c.inner[3] = if selected { 255 } else { 20 };
        }
        self.plain(c, &at, corner::ALL);
    }

    /// The body of a button; the rectangle shrinks to what is left for its text.
    fn body(&mut self, kind: &mut Kind, r: &mut rcti, s: &State, corners: u32, block: &Block, index: usize) {
        let Some(but) = block.buttons.get(index) else { return };
        let emboss = has_emboss(block, index);
        let arrows = self.ui.user.uiflag2 & windowmanager::userdef::uiflag2::ALWAYS_SHOW_NUMBER_ARROWS != 0;
        let c = &mut kind.wcol;
        match kind.look {
            Look::Label => {}
            Look::Regular | Look::Toggle | Look::Radio | Look::MenuIconRadio | Look::Tab => {
                let w = self.round_box(corners, r, self.radius(c));
                self.widget(w, c, Parts { emboss: emboss || kind.look != Look::Tab, ..ALL_PARTS });
            }
            Look::Name => {
                if s.flag & flag::SELECT != 0 {
                    swap(&mut c.shadetop, &mut c.shadedown);
                }
                self.plain(c, r, corners);
            }
            Look::Checkbox => self.checkbox(c, r, s),
            Look::Number => self.number(c, r, s, corners, false, emboss, arrows),
            Look::Slider => self.slider(c, r, s, corners, but),
            Look::Exec | Look::ToolbarItem => self.exec(c, r, s, corners, but, emboss),
            Look::MenuRadio => self.menu(c, r, s, corners, false),
            Look::Pulldown => {
                // Its region shows through.
                let back = f32::from(self.ui.color(ThemeColor::Back)[3]) / 255.0;
                let hover = s.flag & flag::HOVER != 0;
                if hover {
                    c.inner = c.inner_sel;
                    set_rgb(&mut c.text, c.text_sel);
                } else if back < 1.0 {
                    scale_alpha(&mut c.inner, 1.0 - back);
                    c.outline[3] = 0;
                }
                if hover || back < 1.0 {
                    self.plain(c, r, corners);
                }
            }
            Look::MenuItem => {
                let padding = self.zoom * 0.125 * self.ui.unit() as f32;
                r.xmin = (r.xmin as f32 + padding) as i32;
                r.xmax = (r.xmax as f32 - padding) as i32;
                self.plain(c, r, corner::ALL);
            }
            Look::MenuItemUnpadded => {
                let w = self.round_box(corner::ALL, r, self.radius(c));
                self.widget(w, c, Parts { outline: false, ..ALL_PARTS });
            }
            Look::MenuItemPie => {
                let w = self.round_box(corner::ALL, r, self.radius(c));
                self.widget(w, c, Parts { emboss: false, ..ALL_PARTS });
            }
            Look::Icon | Look::IconLabel => self.bare(c, r, s, corners, but, emboss, arrows),
            Look::Swatch => self.swatch(c, r, s, corners, but),
            Look::Box => {
                let old = c.inner;
                if but.col[3] != 0 {
                    c.inner = but.col;
                }
                let w = self.round_box(corners, r, self.radius(c));
                self.widget(w, c, Parts { emboss, ..ALL_PARTS });
                set_rgb(&mut c.inner, old);
            }
            Look::Scroll => self.scroll(c, r, s, but),
            Look::ListItem => self.list_item(c, r, s, but),
            Look::Progress => self.progress(c, r, corners, but),
        }
    }

    /// `widget_draw_text_icon`: icon, text and small icons of a button.
    fn text_icon(&mut self, fs: &uiFontStyle, c: &uiWidgetColors, but: &mut Button, block: &Block, r: &mut rcti) {
        let alpha = f32::from(c.text[3]) / 255.0;
        let icon_color = if but.col[3] != 0 { but.col } else { c.text };
        let submenu = but.has(flag::ICON_SUBMENU) && but.emboss == Emboss::Pulldown;
        let unit = self.ui.unit() as f32;
        if but.has(flag::HAS_ICON) || submenu {
            let tool = but.icon != Icon::NONE && but.is_tool;
            let size = if tool { ICON_SIZE_TOOLBAR } else { ICON_SIZE } * self.zoom * self.ui.scale();
            if tool {
                but.drawflag |= draw::TEXT_LEFT | draw::ICON_LEFT;
            } else if block.is_pie_menu() {
                if but.emboss == Emboss::PieMenu {
                    r.xmin = (r.xmin as f32 + 0.3 * unit) as i32;
                }
            } else if block.is_menu() && !but.drawstr.is_empty() {
                // Menus shouldn't feel cramped.
                r.xmin = (r.xmin as f32 + 0.2 * unit) as i32;
            }
            self.icon(but, block, but.shown_icon(), alpha, r, icon_color);
            if submenu {
                self.submenu_arrow(r, c);
            }
            r.xmin += (size + 2.0 * self.ui.scale()).round() as i32;
        }
        if block.is_menu() && block.contains_submenu {
            r.xmax = (r.xmax as f32 - 6.0 * self.ui.scale()) as i32;
        }
        self.extra_icons(c, but, block, r, alpha);

        let pixel = self.pixel();
        let padding = (TEXT_MARGIN * unit * self.zoom).round() as i32;
        let no_padding = but.draws(draw::NO_TEXT_PADDING);
        if but.draws(draw::TEXT_RIGHT) {
            r.xmax = if no_padding { (r.xmax as f32 - pixel) as i32 } else { r.xmax - padding };
            r.xmin = (r.xmin as f32 + pixel) as i32;
        } else if but.draws(draw::TEXT_LEFT) {
            // Without padding still a pixel, as boxes have one for their outline.
            r.xmin = if no_padding { (r.xmin as f32 + pixel) as i32 } else { r.xmin + padding };
        }
        let mut offset = 0;
        if but.drawstr.is_empty() {
            // Nothing to cut.
        } else if matches!(but.kind, ButtonType::Num | ButtonType::NumSlider) {
            offset = self.clip_number(fs, but, r);
        } else {
            let sep = but.has(flag::HAS_SEP_CHAR).then_some(SEPARATOR);
            self.clip_text(fs, but, r, sep);
        }
        self.text(fs, c, but, r, offset);
    }

    /// `UI_TEXT_CLIP_MARGIN`.
    fn clip_margin(&self) -> f32 {
        0.25 * self.ui.unit() as f32 * self.zoom
    }

    /// `text_clip_middle`, `text_clip_middle_protect_right`.
    fn clip_text(&self, fs: &uiFontStyle, but: &mut Button, r: &rcti, sep: Option<char>) {
        let no_border = matches!(but.kind, ButtonType::Label | ButtonType::Menu | ButtonType::Popover)
            || (but.is_link() && !but.has(flag::HAS_ICON));
        let border = if no_border { 0 } else { (self.clip_margin() + 0.5) as i32 };
        let width = (size_x(r) - border).max(0) as f32;
        let least = ICON_SIZE * self.ui.scale() * self.zoom * 2.0;
        but.drawstr = clip_middle(self.ui, fs, &but.drawstr, width, least, sep, true);
    }

    /// `text_clip_right_label`: cuts the name of a number first, then its colon, then digits. What
    /// is cut at the start comes back in bytes.
    fn clip_number(&self, fs: &uiFontStyle, but: &mut Button, r: &rcti) -> usize {
        let style = self.ui.text_style(fs, 1.0);
        let width_of = |s: &str| self.ui.fonts.width(&style, s) as f32;
        let okwidth = (size_x(r) - (self.clip_margin() + 1.0) as i32).max(0) as f32;
        let mut text = but.drawstr.clone();
        let mut width = width_of(&text);
        if width <= okwidth {
            return 0;
        }
        let sep_width = width_of(ELLIPSIS);
        width += sep_width;
        let mut offset = 0;
        if let Some(colon) = text.rfind(':').filter(|c| c + 2 < text.len()) {
            let mut end = colon;
            while width > okwidth && end > 0 {
                let start = text.get(..end).and_then(|t| t.char_indices().next_back()).map_or(0, |c| c.0);
                text.replace_range(start..end, "");
                end = start;
                width = width_of(&text) + sep_width;
                if width < sep_width {
                    break;
                }
            }
            while width > okwidth && offset < 2 {
                offset += text.get(offset..).and_then(|t| t.chars().next()).map_or(1, char::len_utf8);
                width = width_of(text.get(offset..).unwrap_or_default());
                if width < 10.0 {
                    break;
                }
            }
        }
        if width > okwidth {
            let fits = self.ui.fonts.fit(&style, text.get(offset..).unwrap_or_default(), okwidth as i32).0;
            text.truncate(offset + fits);
        }
        if let Some(colon) = text.rfind(':').filter(|c| *c > 0) {
            text.insert_str(colon, ELLIPSIS);
        }
        but.drawstr = text;
        offset
    }

    /// `widget_draw_text`.
    fn text(&mut self, fs: &uiFontStyle, c: &uiWidgetColors, but: &Button, r: &mut rcti, offset: usize) {
        let mut align = if but.draws(draw::TEXT_RIGHT) {
            Align::Right
        } else if but.draws(draw::TEXT_LEFT) {
            Align::Left
        } else {
            Align::Center
        };
        let numeric = matches!(but.kind, ButtonType::Num | ButtonType::NumSlider);
        let textual = matches!(but.kind, ButtonType::Text | ButtonType::SearchMenu);
        let mut text = but.drawstr.as_str();
        if but.draws(draw::INDETERMINATE) && (numeric || textual || but.kind == ButtonType::Menu) {
            (text, align) = (INDETERMINATE, Align::Center);
        }
        let shown = text.get(offset..).unwrap_or_default();
        let (mut left, mut right, mut hint) = (Some(shown), None, false);
        if but.has(flag::HAS_SEP_CHAR)
            && let Some((a, b)) = shown.rsplit_once(SEPARATOR)
        {
            (left, right, hint) = (Some(a), Some(b), true);
        }
        // Names to the left, numbers to the right.
        if right.is_none() && but.draws(draw::TEXT_LEFT) && numeric && text == but.drawstr {
            (left, right) = match shown.rsplit_once(':') {
                Some((a, b)) => (Some(a), Some(b.trim_start_matches(' '))),
                None => (None, Some(shown)),
            };
        }
        if but.is_link() && but.active {
            let width = self.ui.fonts.width(&self.ui.text_style(fs, 1.0), text);
            let x = match align {
                Align::Left => r.xmin,
                Align::Right => r.xmax - width,
                Align::Center => r.xmin + ((size_x(r) - width + 1) as f32 / 2.0).round() as i32,
            };
            self.underline(x, (r.ymin as f32 + 6.0 * self.pixel()) as i32, width, float_color(c.text));
        }
        if let Some(left) = left.filter(|t| !t.is_empty()) {
            let place = self.ui.draw_text(self.list, fs, r, left, c.text, align, true);
            if but.menu_key != 0 {
                self.accelerator(fs, left, but.menu_key, [r.xmin + place.x, r.ymin + place.y], c.text);
            }
        }
        if text.is_empty()
            && textual
            && let Some(p) = but.placeholder.as_deref().filter(|p| !p.is_empty())
        {
            let mut color = c.text;
            scale_alpha(&mut color, HINT_ALPHA);
            let plain = uiFontStyle { shadow: 0, ..*fs };
            self.ui.draw_text(self.list, &plain, r, p, color, align, true);
        }
        if let Some(right) = right {
            let mut color = c.text;
            if hint {
                scale_alpha(&mut color, 0.5);
            }
            r.xmax = (r.xmax as f32 - self.clip_margin()) as i32;
            self.ui.draw_text(self.list, fs, r, right, color, Align::Right, true);
        }
    }

    /// `draw_text_underline`.
    fn underline(&mut self, x: i32, y: i32, width: i32, color: [f32; 4]) {
        let y = y - (4.0 * self.pixel()) as i32;
        self.list.rect([x as f32, (x + width) as f32, y as f32, y as f32 + self.pixel()], color);
    }

    /// Underlines the letter that chooses an item.
    fn accelerator(&mut self, fs: &uiFontStyle, text: &str, key: u8, at: [i32; 2], color: Rgba8) {
        let found = [key.to_ascii_uppercase(), key].into_iter().find_map(|k| text.find(char::from(k)));
        let style = self.ui.text_style(fs, 1.0);
        let mut bounds = None;
        self.ui.fonts.for_each_glyph(&style, text, |i, b| {
            if Some(i) == found {
                bounds = Some(b);
            }
            bounds.is_none()
        });
        let Some(b) = bounds.filter(|b| b.width() > 0 && b.height() > 0) else { return };
        let width = self.ui.fonts.width(&style, "_");
        let x = at[0] + b.xmin + (b.width() - width) / 2;
        let y = (at[1] as f32 + b.ymin as f32 - self.pixel()) as i32;
        let run = self.ui.fonts.run(&style, "_");
        self.list.text(self.ui.fonts, &run, [x, y], float_color(color), None, None);
    }

    /// `widget_draw_extra_icons`.
    fn extra_icons(&mut self, c: &uiWidgetColors, but: &Button, block: &Block, r: &mut rcti, alpha: f32) {
        // 80 % of the height: 16 pixels inside 20.
        let size = 0.8 * size_y(r) as f32;
        if !but.extra_icons.is_empty() {
            r.xmax = (f64::from(r.xmax) - 0.2 * f64::from(size)) as i32;
        }
        let mut centred = but.clone();
        centred.drawflag &= !draw::ICON_LEFT;
        for op in but.extra_icons.iter().rev() {
            let mut at = *r;
            at.xmin = (at.xmax as f32 - size) as i32;
            let fade = if op.disabled {
                0.4
            } else if op.highlighted {
                1.0
            } else {
                0.75
            };
            self.icon(&centred, block, op.icon, alpha * fade, &at, c.text);
            r.xmax = (r.xmax as f32 - size) as i32;
        }
    }

    /// `widget_draw_submenu_tria`.
    fn submenu_arrow(&mut self, r: &rcti, c: &uiWidgetColors) {
        let zoom = self.zoom * self.ui.scale();
        let height = (ICON_SIZE * zoom) as i32;
        let width = ((ICON_SIZE * zoom).trunc() - 2.0 * self.pixel()) as i32;
        let x = (r.xmax - width) as f32;
        let y = ((r.ymin + r.ymax - height) as f32 / 2.0) as i32 as f32;
        let mut color = float_color(c.text);
        color[3] *= 0.8;
        // 40 % of it, about the middle.
        let (cx, cy) = (x + width as f32 * 0.5, y + height as f32 * 0.5);
        let (w, h) = (width as f32 * 0.2, height as f32 * 0.2);
        let (x0, x1, y0, y1) = (cx - w, cx + w, cy - h, cy + h);
        self.list.smooth_triangle([[x0, y0], [x0, y1], [x1, y0 + 0.5 * (y1 - y0)]], color);
    }

    /// `widget_draw_icon`.
    fn icon(&mut self, but: &Button, block: &Block, icon: Icon, mut alpha: f32, r: &rcti, mono: Rgba8) {
        if icon == Icon::BLANK1 && !but.has(flag::ICON_SUBMENU) {
            return;
        }
        let aspect = (1.0 / but.icon_scale) * block.aspect * self.ui.user.inv_scale_factor;
        let height = ICON_SIZE / aspect;
        let mut force_outline = false;
        match but.kind {
            ButtonType::Toggle | ButtonType::Row | ButtonType::ToggleN | ButtonType::ListRow => {
                if !but.has(flag::SELECT | flag::HOVER) {
                    alpha = 0.75;
                }
            }
            ButtonType::Label => {
                if let Extra::Label { alpha_factor, icon_border, .. } = but.extra {
                    alpha *= alpha_factor;
                    force_outline = icon_border;
                }
            }
            ButtonType::But | ButtonType::Decorator => alpha *= alpha_factor(but.flag),
            _ => {}
        }
        // It fades as its room goes.
        let room = size_x(r) as f32;
        if height > room {
            alpha *= (room / height).max(0.0);
        }
        if icon == Icon::NONE || icon == Icon::BLANK1 {
            return;
        }
        let ofs = 1.0 / aspect;
        let (mut x, mut y);
        if but.draws(draw::ICON_LEFT) {
            let pie = block.is_pie_menu()
                && !matches!(but.kind, ButtonType::Menu | ButtonType::Popover)
                && but.str.is_empty();
            let near = pie || but.emboss == Emboss::None || but.kind == ButtonType::Label;
            x = r.xmin as f32 + if near { 2.0 } else { 4.0 } * ofs;
        } else {
            x = ((r.xmin + r.xmax) as f32 - height) / 2.0;
        }
        y = ((r.ymin + r.ymax) as f32 - height) / 2.0;
        // Crisp when not zoomed.
        if aspect > 0.95 && aspect < 1.05 {
            (x, y) = (x.round(), y.round());
        }
        let mut color = mono;
        let themed = if but.col[3] == 0 { theme_color(self.ui, icon) } else { None };
        if let Some(c) = themed {
            color = c;
        }
        let outline = force_outline || (self.ui.theme.tui.icon_border_intensity > 0.0 && themed.is_some());
        let tool = but.icon != Icon::NONE && but.is_tool;
        if !but.has(flag::HOVER | flag::SELECT | flag::SELECT_DRAW) && !tool && themed.is_some() {
            alpha *= 0.8;
        }
        draw_icon(self.ui, self.list, [x, y], icon, aspect, alpha, color, outline);
        if let Some(of) = but.icon_overlay.as_deref().filter(|o| !o.0.is_empty() && icon != Icon::NONE) {
            draw_icon_overlay(self.ui, self.list, [x, y], aspect, &of.0, of.1);
        }
    }
}

/// The end of `icon_draw_size` for `ICON_TYPE_SVG_MONO`: the little number over an icon.
fn draw_icon_overlay(ui: &Ui<'_>, list: &mut DrawList, [x, y]: [f32; 2], aspect: f32, text: &str, color: Rgba8) {
    let color = if color[3] != 0 { color } else { ui.color(ThemeColor::Text) };
    let zoom = 1.0 / aspect;
    let mut fs = style_scaled(ui.style, ui.user).widget;
    fs.points *= zoom * 0.8;
    fs.shadow = if gray(color) > 96 { shadow::OUTLINE as i16 } else { 0 };
    (fs.shadx, fs.shady) = (0, 0);
    let rect = rcti { xmin: x as i32, xmax: (x + ui.unit() as f32 * zoom) as i32, ymin: y as i32, ymax: y as i32 };
    ui.draw_text(list, &fs, &rect, text, color, Align::Right, false);
}

/// `icon_get_theme_color`: only in a few places icons have the colours of what they stand for.
#[must_use]
pub fn theme_color(ui: &Ui<'_>, icon: Icon) -> Option<Rgba8> {
    let t = &ui.theme.tui;
    let color = match icon.kind() {
        // Not part of the theme.
        IconKind::Fund => return Some([204, 48, 72, 255]),
        IconKind::Scene => t.icon_scene,
        IconKind::Collection => t.icon_collection,
        IconKind::Object => t.icon_object,
        IconKind::ObjectData => t.icon_object_data,
        IconKind::Modifier => t.icon_modifier,
        IconKind::Shading => t.icon_shading,
        IconKind::Folder => t.icon_folder,
        IconKind::Plain | IconKind::Blank | IconKind::Color | IconKind::Vector => return None,
    };
    matches!(
        (ui.spacetype, ui.regiontype),
        (space_type::OUTLINER, rgn::WINDOW) | (space_type::PROPERTIES, rgn::NAV_BAR) | (space_type::FILE, rgn::WINDOW)
    )
    .then_some(color)
}

/// Draws an icon from its lower left corner (`icon_draw_size`); `aspect` is pixels for a sixteenth
/// of it, the other way round.
pub fn draw_icon(
    ui: &Ui<'_>,
    list: &mut DrawList,
    [x, y]: [f32; 2],
    icon: Icon,
    aspect: f32,
    alpha: f32,
    color: Rgba8,
    outline: bool,
) {
    let colored = match icon.kind() {
        _ if icon == Icon::NONE => return,
        IconKind::Blank => return,
        IconKind::Vector => return vector_icon(ui, list, [x, y], icon, aspect, alpha * ui.theme.tui.icon_alpha),
        kind => kind == IconKind::Color,
    };
    let t = &ui.theme.tui;
    let alpha = alpha * t.icon_alpha;
    if icon.is_geometry() {
        // Twice as large as others, around the same middle.
        let h = (ICON_SIZE / aspect + 0.5) as i32;
        let y = y + (h / 2) as f32 - h as f32;
        let gray = |c: Rgba8| (54 * u32::from(c[0]) + 182 * u32::from(c[1]) + 19 * u32::from(c[2])) / 255;
        let Some(g) = ui.fonts.tool_icon(icon, h * 2, gray(t.wcol_toolbar_item.inner) > 128) else { return };
        list.glyph(&g, x as i32, y.round() as i32, [1.0, 1.0, 1.0, alpha], None);
        return;
    }
    let intensity = if t.icon_border_intensity > 0.0 { t.icon_border_intensity } else { 0.3 };
    let edge = if outline { (intensity * alpha).min(1.0) } else { 0.0 };
    let mut color = float_color(color);
    color[3] *= alpha;
    // Kept as bytes on the way.
    let color = color.map(|v| f32::from(unit_float_to_uchar_clamp(v)) / 255.0);
    let Some(g) = ui.fonts.icon(icon, ICON_SIZE / aspect, colored) else { return };
    let border = (edge > 0.0).then(|| TextShadow {
        kind: shadow::OUTLINE,
        offset: [0; 2],
        color: [0.0, 0.0, 0.0, (edge * 255.0).trunc() / 255.0],
    });
    // `BLF_draw_svg_icon` cuts the place to whole pixels; only text goes through `BLF_position`.
    list.glyph(&g, x as i32, y as i32, color, border);
}

/// The icons that code draws (`vicon_*_draw`). Waiting for their own shaders: key and handle types
/// (`GPU_SHADER_KEYFRAME_SHAPE`), node sockets, and the letters of `RGB_*`.
fn vector_icon(ui: &Ui<'_>, list: &mut DrawList, at: [f32; 2], icon: Icon, aspect: f32, alpha: f32) {
    let name = icon.name();
    let number = |start: &str, end: &str| -> Option<usize> {
        name.strip_prefix(start)?.strip_suffix(end)?.parse::<usize>().ok()?.checked_sub(1)
    };
    let border = ui.theme.tui.icon_border_intensity > 0.0;
    if let Some(set) = number("COLORSET_", "_VEC").and_then(|n| ui.theme.tarm.get(n)) {
        // Three bands: normal, selected, active; without the alpha.
        let [x, y] = at.map(|v| v as i32);
        let size = (ICON_SIZE / aspect) as i32;
        let (a, b) = (x + size / 3, x + size / 3 * 2);
        for (from, to, color) in [(x, a, set.solid), (a, b, set.select), (b, x + size, set.active)] {
            let mut color = float_color(color);
            color[3] = 1.0;
            list.rect([from as f32, to as f32, y as f32, (y + size) as f32], color);
        }
        return;
    }
    let tagged = number("STRIP_COLOR_", "")
        .and_then(|n| ui.theme.strip_color.get(n))
        .map(|c| ("SNAP_FACE", c.color))
        .or_else(|| {
            let c = number("LAYERGROUP_COLOR_", "").and_then(|n| ui.theme.collection_color.get(n))?;
            Some(("GREASEPENCIL_LAYER_GROUP", c.color))
        });
    if let Some((other, color)) = tagged {
        let Some(other) = Icon::named(other) else { return };
        return draw_icon(ui, list, at, other, aspect, 1.0, color, border);
    }
    // `ICON_INDIRECT_DATA_ALPHA`.
    let (other, fade) = match name {
        "LIBRARY_DATA_INDIRECT" => ("LIBRARY_DATA_DIRECT", 0.6),
        "PACKAGE_INDIRECT" => ("PACKAGE", 0.6),
        "LIBRARY_DATA_OVERRIDE_NONEDITABLE" => ("LIBRARY_DATA_OVERRIDE", 0.6 * 0.75),
        _ => return,
    };
    let Some(other) = Icon::named(other) else { return };
    draw_icon(ui, list, at, other, aspect, fade * alpha, ui.color(ThemeColor::Text), false);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

/// The size and centre of a sign in a widget (`shape_preset_init_trias_ex`).
fn sign_place(r: &rcti, size: f32, side: Side) -> (f32, [f32; 2]) {
    let least = if matches!(side, Side::Left | Side::Right) { size_y(r) } else { size_x(r) } as f32;
    let (x0, x1) = (r.xmin as f32, r.xmax as f32);
    let middle = r.ymin as f32 + 0.5 * least;
    let center = match side {
        Side::Left => [x0 + 0.4 * least, middle],
        Side::Right => [x1 - 0.4 * least, middle],
        Side::Top => [x0 + 0.5 * least, r.ymax as f32 - 0.5 * least],
        Side::Bottom => [x0 + 0.5 * least, middle],
    };
    (-0.5 * size * least, center)
}

/// How far a slider is filled, 0 to 1 and maybe beyond.
fn slider_factor(but: &Button, scale: Scale) -> f32 {
    let (value, low, high) = (but.value as f32, but.softmin, but.softmax);
    let range = high - low;
    match scale {
        Scale::Linear => (value - low) / range,
        Scale::Logarithmic => {
            let low = low.max(0.5e-8);
            (value / low).ln() / (high / low).ln()
        }
        Scale::Cubic => {
            let (a, b) = (low * low * low, high * high * high);
            let f = (value - low) * (b - a) / range + a;
            (f.cbrt() - low) / range
        }
    }
}

/// `draw_emboss`: only the lowest of joined buttons has the light edge.
fn has_emboss(block: &Block, index: usize) -> bool {
    let Some(but) = block.buttons.get(index) else { return true };
    if but.draws(draw::ALIGN_DOWN) {
        return false;
    }
    let upright = block.rect.ymax - block.rect.ymin > block.rect.xmax - block.rect.xmin;
    let next = block.buttons.get(index + 1);
    !(but.kind == ButtonType::Tab && upright && next.is_some_and(|n| n.kind != ButtonType::Sepr))
}

/// `widget_roundbox_set`: which corners are round; joined buttons overlap by a line.
fn round_corners(but: &Button, r: &mut rcti, pixel: f32) -> u32 {
    let mut corners = corner::ALL;
    if but.draws(draw::ALIGN) && but.kind != ButtonType::Pulldown {
        if but.draws(draw::ALIGN_TOP | draw::ALIGN_STITCH_TOP) {
            r.ymax = (r.ymax as f32 + pixel) as i32;
        }
        if but.draws(draw::ALIGN_LEFT | draw::ALIGN_STITCH_LEFT) {
            r.xmin = (r.xmin as f32 - pixel) as i32;
        }
        const TOP: i32 = draw::ALIGN_TOP;
        const DOWN: i32 = draw::ALIGN_DOWN;
        const LEFT: i32 = draw::ALIGN_LEFT;
        const RIGHT: i32 = draw::ALIGN_RIGHT;
        const DOWN_RIGHT: i32 = DOWN | RIGHT;
        const DOWN_LEFT: i32 = DOWN | LEFT;
        const TOP_RIGHT: i32 = TOP | RIGHT;
        const TOP_LEFT: i32 = TOP | LEFT;
        corners = match but.drawflag & draw::ALIGN {
            TOP => corner::BOTTOM,
            DOWN => corner::TOP,
            LEFT => corner::TOP_RIGHT | corner::BOTTOM_RIGHT,
            RIGHT => corner::TOP_LEFT | corner::BOTTOM_LEFT,
            DOWN_RIGHT => corner::TOP_LEFT,
            DOWN_LEFT => corner::TOP_RIGHT,
            TOP_RIGHT => corner::BOTTOM_LEFT,
            TOP_LEFT => corner::BOTTOM_RIGHT,
            _ => corner::NONE,
        };
    }
    // Straight where its open menu touches it.
    if but.active && but.kind != ButtonType::Popover {
        let d = but.menu_direction;
        if d & direction::UP != 0 {
            corners &= !corner::TOP;
        } else if d & direction::DOWN != 0 {
            corners &= !corner::BOTTOM;
        } else if d == direction::LEFT {
            corners &= !(corner::TOP_LEFT | corner::BOTTOM_LEFT);
        } else if d == direction::RIGHT {
            corners &= !(corner::TOP_RIGHT | corner::BOTTOM_RIGHT);
        }
    }
    corners
}

/// Cuts a text in the middle so that it fits, if it doesn't (`text_clip_middle_ex`). What follows
/// the last `sep` is kept whole.
#[must_use]
pub fn clip_middle(
    ui: &Ui<'_>,
    fs: &uiFontStyle,
    text: &str,
    mut okwidth: f32,
    least: f32,
    sep: Option<char>,
    right_if_tight: bool,
) -> String {
    let style = ui.text_style(fs, 1.0);
    let width_of = |s: &str| ui.fonts.width(&style, s) as f32;
    let fit = |s: &str, width: f32| ui.fonts.fit(&style, s, width as i32).0;
    let mut width = width_of(text);
    if okwidth <= 0.0 || width <= okwidth {
        return text.to_owned();
    }
    let dots = width_of(ELLIPSIS);
    let (mut left, mut kept) = (text, "");
    if let Some(at) = sep.and_then(|s| text.rfind(s)) {
        let (a, b) = text.split_at(at);
        let kept_width = width_of(b);
        okwidth -= kept_width;
        width -= kept_width;
        if okwidth < 0.0 {
            // No room but for that part.
            left = b;
            okwidth += kept_width;
            width = kept_width;
        } else {
            (left, kept) = (a, b);
        }
    }
    let clip_right = || {
        let end = fit(left, okwidth - dots);
        if end > 0 {
            left.get(..end).unwrap_or_default().trim_end().to_owned() + ELLIPSIS
        } else {
            left.get(..fit(left, okwidth)).unwrap_or_default().to_owned()
        }
    };
    let half = (okwidth - dots) / 2.0;
    let end = fit(left, half);
    let cut = if right_if_tight && (end < 10 || half.min(width - okwidth) < least) {
        clip_right()
    } else {
        let start = ui.fonts.fit_end(&style, left, half as i32).0;
        let (a, b) = (left.get(..end).unwrap_or_default(), left.get(start..).unwrap_or_default());
        format!("{}{ELLIPSIS}{}", a.trim_end(), b.trim_start())
    };
    cut + kept
}

/// Which look a button has (the first part of `draw_button`); none for what isn't drawn this way.
fn choose(ui: &Ui<'_>, but: &mut Button, block: &Block, r: &rcti) -> Option<Kind> {
    // With an arrow, unless it is only an icon.
    let popover = |but: &Button| {
        let small = but.str.is_empty() && but.icon != Icon::NONE && size_x(r) < size_y(r) + 2;
        if small || but.has(flag::ICON_PREVIEW) { Look::MenuIconRadio } else { Look::MenuRadio }
    };
    let mut state = None;
    let mut body = None;
    let mut wcol = None;
    let look = match but.emboss {
        Emboss::Pulldown => match but.kind {
            ButtonType::Color => Look::Swatch,
            ButtonType::Label | ButtonType::Sepr | ButtonType::SeprLine => return None,
            _ if but.has(flag::ICON_PREVIEW) || (but.has(flag::HAS_ICON) && but.drawstr.is_empty()) => {
                Look::MenuItemUnpadded
            }
            _ => Look::MenuItem,
        },
        Emboss::None | Emboss::NoneOrStatus => match but.kind {
            ButtonType::Label | ButtonType::Text => {
                if !but.has(flag::HAS_ICON) {
                    but.drawflag |= draw::NO_TEXT_PADDING;
                }
                Look::IconLabel
            }
            ButtonType::PreviewTile | ButtonType::NodeSocket => return None,
            ButtonType::Popover if but.icon == Icon::NONE => popover(but),
            _ => Look::Icon,
        },
        Emboss::PieMenu => Look::MenuItemPie,
        Emboss::Emboss | Emboss::Undefined => match but.kind {
            ButtonType::Label => {
                if but.draws(draw::BOX_ITEM) {
                    (wcol, state) = (Some(ui.theme.tui.wcol_box), Some(StateKind::Plain));
                } else if block.popup_theme {
                    (wcol, state) = (Some(ui.theme.tui.wcol_menu_back), Some(StateKind::Plain));
                }
                if !but.has(flag::HAS_ICON) {
                    but.drawflag |= draw::NO_TEXT_PADDING;
                }
                Look::Label
            }
            ButtonType::But | ButtonType::Decorator => {
                if but.is_link() {
                    body = Some(false);
                    if !but.has(flag::HAS_ICON) {
                        but.drawflag |= draw::NO_TEXT_PADDING;
                    }
                }
                if but.icon != Icon::NONE && but.is_tool { Look::ToolbarItem } else { Look::Exec }
            }
            ButtonType::Num => Look::Number,
            ButtonType::NumSlider => Look::Slider,
            ButtonType::Row => Look::Radio,
            ButtonType::ListRow | ButtonType::ViewItem => Look::ListItem,
            ButtonType::Text | ButtonType::SearchMenu => Look::Name,
            ButtonType::Tab => Look::Tab,
            ButtonType::ButToggle | ButtonType::Toggle | ButtonType::ToggleN => Look::Toggle,
            ButtonType::Checkbox | ButtonType::CheckboxN => {
                if block.popup_theme {
                    state = Some(StateKind::OptionMenu);
                }
                if but.has(flag::HAS_ICON) {
                    Look::Toggle
                } else {
                    if !but.draws(draw::TEXT_LEFT | draw::TEXT_RIGHT) {
                        but.drawflag |= draw::TEXT_LEFT;
                    }
                    // The box leaves just the right room itself.
                    but.drawflag |= draw::NO_TEXT_PADDING;
                    Look::Checkbox
                }
            }
            ButtonType::Menu | ButtonType::Block | ButtonType::Popover => {
                if but.has(flag::NODE_LINK) {
                    Look::MenuIconRadio
                } else {
                    popover(but)
                }
            }
            ButtonType::Pulldown => Look::Pulldown,
            ButtonType::ButMenu => Look::MenuItem,
            ButtonType::Color => Look::Swatch,
            ButtonType::Roundbox | ButtonType::ListBox => Look::Box,
            ButtonType::Progress => Look::Progress,
            ButtonType::Scroll => Look::Scroll,
            ButtonType::Grip => Look::Icon,
            ButtonType::KeyEvent | ButtonType::HotkeyEvent | ButtonType::IconToggle | ButtonType::IconToggleN => {
                Look::Regular
            }
            _ => return None,
        },
    };
    let mut kind = Kind::new(ui, look);
    kind.state = state.unwrap_or(kind.state);
    kind.body = body.unwrap_or(kind.body);
    kind.wcol = wcol.unwrap_or(kind.wcol);
    Some(kind)
}

/// `draw_separator`.
fn draw_separator(ui: &Ui<'_>, list: &mut DrawList, but: &Button, r: &rcti) {
    let mut color = ui.theme.tui.wcol_menu_item.text;
    color[3] = 30;
    let color = float_color(color);
    // `GPU_line_width` counts in the user's pixels.
    let width = (ui.pixel() as i32).max(1);
    if but.extra == (Extra::Separator { vertical: true }) {
        (0..width).for_each(|i| list.line_up(cent_x(r) - width / 2 + i, r.ymin, r.ymax, color));
    } else {
        (0..width).for_each(|i| list.line_across(r.xmin, r.xmax, cent_y(r) - width / 2 + i, color));
    }
}

/// Draws a button of a block into a rectangle of the region's pixels (`draw_button`). `fs` is the
/// style of its text, at the block's zoom.
pub fn draw_button(ui: &Ui<'_>, list: &mut DrawList, fs: &uiFontStyle, block: &Block, index: usize, rect: rcti) {
    let Some(mut but) = block.buttons.get(index).cloned() else { return };
    let mut r = rect;
    let mut p = Painter { ui, list, zoom: 1.0 / block.aspect };
    let separator = but.kind == ButtonType::SeprLine;
    if separator && !matches!(but.emboss, Emboss::None | Emboss::NoneOrStatus | Emboss::PieMenu) {
        if but.emboss == Emboss::Pulldown {
            let pad = (-7.0 * ui.scale()) as i32;
            (r.xmin, r.xmax) = (r.xmin - pad, r.xmax + pad);
        }
        return draw_separator(ui, p.list, &but, &r);
    }
    if but.emboss == Emboss::Pulldown && but.kind == ButtonType::Label {
        let wcol = ui.theme.tui.wcol_menu_back;
        return p.text_icon(fs, &wcol, &mut but, block, &mut r);
    }
    let Some(mut kind) = choose(ui, &mut but, block, &r) else { return };
    let corners = round_corners(&but, &mut r, ui.pixel());
    let mut state = State {
        flag: but.flag,
        drawflag: but.drawflag,
        emboss: but.emboss,
        as_link: but.is_link(),
        hold_action: but.has_hold_action,
    };
    if but.has(flag::SELECT_DRAW) {
        state.flag |= flag::SELECT;
    }
    if but.emboss != Emboss::Pulldown && but.has(flag::DISABLED | flag::INACTIVE | flag::SEARCH_FILTER_NO_MATCH) {
        make_disabled(&mut kind.wcol, state.flag);
    }
    if block.flag & block_flag::NO_DRAW_OVERRIDDEN_STATE != 0 {
        state.flag &= !flag::OVERRIDDEN;
    }
    if but.draws(draw::INDETERMINATE) {
        state.flag &= !flag::SELECT;
    }
    kind.apply(ui, &state);
    if kind.body {
        p.body(&mut kind, &mut r, &state, corners, block, index);
    }
    if but.kind == ButtonType::Label && !but.has(flag::HAS_ICON) && but.col[3] != 0 {
        kind.wcol.text = but.col;
    }
    p.text_icon(fs, &kind.wcol, &mut but, block, &mut r);
}

/// Draws every button of a block (the widgets in `block_draw`). `offset` is where the block's
/// origin is in its region, in its own units; `size` the region's.
pub fn draw_block(ui: &Ui<'_>, list: &mut DrawList, block: &Block, offset: [f32; 2], size: [i32; 2]) {
    let scaled = super::style::style_scaled(ui.style, ui.user);
    let fs = uiFontStyle { points: scaled.widget.points / block.aspect, ..scaled.widget };
    for (i, but) in block.buttons.iter().enumerate() {
        if but.has(flag::HIDDEN | flag::SCROLLED) {
            continue;
        }
        let r = block.pixel_rect(&but.rect, offset);
        let outside = r.xmax <= 0 || r.ymax <= 0 || r.xmin >= size[0] || r.ymin >= size[1];
        if outside || r.xmin >= r.xmax || r.ymin >= r.ymax {
            continue;
        }
        draw_button(ui, list, &fs, block, i, r);
    }
}

/// The back of a menu with its shadow (`widget_menu_back`).
pub fn draw_menu_back(ui: &Ui<'_>, list: &mut DrawList, r: &rcti, flags: i32, opens: i32, zoom: f32) {
    let wcol = ui.theme.tui.wcol_menu_back;
    let mut corners = corner::ALL;
    if flags & block_flag::POPUP == 0 && opens & (direction::DOWN | direction::UP) != 0 {
        corners = if opens & direction::DOWN != 0 { corner::BOTTOM } else { corner::TOP };
        if opens & direction::LEFT != 0 {
            corners |= corner::TOP_RIGHT | corner::BOTTOM_RIGHT;
        }
        if opens & direction::RIGHT != 0 {
            corners |= corner::TOP_LEFT | corner::BOTTOM_LEFT;
        }
    }
    let mut p = Painter { ui, list, zoom };
    let radius = p.radius(&wcol);
    let line = ui.pixel();
    // `widget_softshadow`.
    let inside = [r.xmin as f32 + line, r.xmax as f32 - line, r.ymin as f32 + line, r.ymax as f32 - line];
    let width = f32::from(ui.theme.tui.menu_shadow_width) * ui.scale();
    p.list.drop_shadow(corners, inside, radius, width.trunc(), 1.0, ui.theme.tui.menu_shadow_fac, line);
    let w = p.round_box(corners, r, radius);
    p.widget(w, &wcol, Parts { emboss: false, ..ALL_PARTS });
}

/// The back of a pop-over with its shadow, and an arrow to the button it belongs to
/// (`draw_popover_back_impl`).
pub fn draw_popover_back(ui: &Ui<'_>, list: &mut DrawList, r: &rcti, opens: i32, origin: f32) {
    draw_menu_back(ui, list, r, block_flag::POPUP, 0, 1.0);
    if !matches!(opens, direction::UP | direction::DOWN) {
        return;
    }
    let wcol = ui.theme.tui.wcol_menu_back;
    let unit = ui.unit() as f32;
    let half = unit / 2.0;
    let x = origin.max(r.xmin as f32 + unit).min(r.xmax as f32 - unit);
    let (sign, y) = if opens == direction::DOWN { (1.0, r.ymax as f32) } else { (-1.0, r.ymin as f32) };
    let arrow = |y: f32| [[x - half, y], [x + half, y], [x, y + sign * half]];
    list.triangle(arrow(y), float_color(wcol.outline));
    list.triangle(arrow(y - sign * (ui.pixel() * 1.41).round()), float_color(wcol.inner));
}

/// A scroll bar of a 2D view (`draw_widget_scroll`).
pub fn draw_scroll_bar(
    ui: &Ui<'_>,
    list: &mut DrawList,
    wcol: &uiWidgetColors,
    r: &rcti,
    slider: &rcti,
    pressed: bool,
    dots: bool,
) {
    let mut colors = *wcol;
    Painter { ui, list, zoom: 1.0 }.scroll_bar(&mut colors, r, slider, pressed, dots);
}
