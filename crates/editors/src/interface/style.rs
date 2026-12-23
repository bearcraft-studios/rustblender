// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/interface/interface_style.cc and the theme state of
// resources.cc (v5.3.1).

//! The interface's style: its fonts and spacing, and drawing text with them.

use super::theme::{self, Rgba8, ThemeColor};
use blenfont::text::Wrap;
use blenfont::{Fonts, flag};
use bytemuck::Zeroable;
use dna::{bTheme, rcti, uiFontStyle, uiStyle};
use interface::list::{DrawList, TextShadow};
use windowmanager::rct;
use windowmanager::userdef::{self, UserDef, unit};

/// `FontStyleAlign`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

/// What everything in the interface is drawn with: the preferences, the theme and style, the
/// fonts, and which region it is for, since colours depend on that (`g_theme_state`).
#[derive(Clone, Copy)]
pub struct Ui<'a> {
    pub user: &'a UserDef,
    pub theme: &'a bTheme,
    pub style: &'a uiStyle,
    pub fonts: &'a Fonts,
    pub spacetype: u8,
    pub regiontype: i16,
}

/// The style a new Blender has (`style_new`).
#[must_use]
pub fn style_default() -> uiStyle {
    let font = |shadow: i16| uiFontStyle {
        points: 11.0,
        character_weight: 400,
        shadow,
        shady: -1,
        shadowalpha: 0.5,
        ..uiFontStyle::zeroed()
    };
    uiStyle {
        panelzoom: 1.0,
        paneltitle: font(3),
        grouplabel: font(3),
        widget: font(1),
        tooltip: font(1),
        columnspace: 8,
        templatespace: 5,
        boxspace: 5,
        buttonspacex: 8,
        buttonspacey: 2,
        panelspace: 8,
        panelouter: 4,
        ..uiStyle::zeroed()
    }
}

/// The style with its spacing and shadows in pixels (`style_get_dpi`).
#[must_use]
pub fn style_scaled(style: &uiStyle, u: &UserDef) -> uiStyle {
    let mut s = *style;
    let scale = |v: &mut i16| *v = (u.scale_factor * f32::from(*v)) as i16;
    for f in [&mut s.paneltitle, &mut s.grouplabel, &mut s.widget, &mut s.tooltip] {
        scale(&mut f.shadx);
        scale(&mut f.shady);
    }
    for v in [
        &mut s.columnspace,
        &mut s.templatespace,
        &mut s.boxspace,
        &mut s.buttonspacex,
        &mut s.buttonspacey,
        &mut s.panelspace,
        &mut s.panelouter,
    ] {
        scale(v);
    }
    s
}

/// A colour as the GPU takes it.
#[must_use]
pub fn float_color(c: Rgba8) -> [f32; 4] {
    c.map(|v| f32::from(v) / 255.0)
}

/// Where a text ended up in its rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct TextPlace {
    pub x: i32,
    pub y: i32,
}

impl Ui<'_> {
    /// `UI_SCALE_FAC`.
    #[must_use]
    pub fn scale(&self) -> f32 {
        self.user.scale_factor
    }

    /// `U.widget_unit`, also `UI_UNIT_X` and `UI_UNIT_Y`.
    #[must_use]
    pub fn unit(&self) -> i32 {
        unit(self.user)
    }

    /// `U.pixelsize`: a line's width.
    #[must_use]
    pub fn pixel(&self) -> f32 {
        self.user.pixelsize
    }

    #[must_use]
    pub fn color(&self, id: ThemeColor) -> Rgba8 {
        theme::color(self.user, self.theme, self.spacetype, self.regiontype, id)
    }

    /// The font of a style, `zoom` times as large (`fontstyle_set_ex`).
    #[must_use]
    pub fn text_style(&self, fs: &uiFontStyle, zoom: f32) -> blenfont::Style {
        // Fonts of the preferences' own come with their settings; there is only ours so far.
        let mut style = self.fonts.style(Fonts::UI, fs.points * self.scale() * zoom);
        style.weight = fs.character_weight;
        style.flags = style.flags & !flag::SUBPIXEL_AA | text_flags(self.user);
        if fs.bold != 0 {
            style.flags |= flag::BOLD;
        }
        if fs.italic != 0 {
            style.flags |= flag::ITALIC;
        }
        style
    }

    /// A text's width, rounded as for a view drawn at `aspect`
    /// (`fontstyle_string_width_with_block_aspect`).
    #[must_use]
    pub fn string_width(&self, fs: &uiFontStyle, text: &str, aspect: f32) -> i32 {
        let style = self.text_style(fs, 1.0 / aspect);
        (self.fonts.width(&style, text) as f32 * aspect) as i32
    }

    /// The place among a text's bytes that is `x` pixels from its start, drawn at `aspect`
    /// (`BLF_str_offset_from_cursor_position`).
    #[must_use]
    pub fn string_offset_at(&self, fs: &uiFontStyle, text: &str, aspect: f32, x: i32) -> usize {
        self.fonts.offset_at(&self.text_style(fs, 1.0 / aspect), text, x)
    }

    /// `fontstyle_height_max`.
    #[must_use]
    pub fn string_height_max(&self, fs: &uiFontStyle) -> i32 {
        self.fonts.height_max(&self.text_style(fs, 1.0))
    }

    /// Draws one line of text in a rectangle, centred from top to bottom, without the characters
    /// that don't fit if `clip` (`fontstyle_draw_ex`). `fs` is scaled already but for the
    /// interface's scale.
    pub fn draw_text(
        &self,
        list: &mut DrawList,
        fs: &uiFontStyle,
        rect: &rcti,
        text: &str,
        color: Rgba8,
        align: Align,
        clip: bool,
    ) -> TextPlace {
        let style = self.text_style(fs, 1.0);
        let height = self.fonts.ascender(&style) + self.fonts.descender(&style);
        let y = (0.5 * (rct::size_y(rect) - height) as f32).ceil() as i32;
        let x = match align {
            Align::Left => 0,
            Align::Center => (0.5 * (rct::size_x(rect) - self.fonts.width(&style, text)) as f32).floor() as i32,
            Align::Right => rct::size_x(rect) - self.fonts.width(&style, text),
        };
        let place = TextPlace { x: x.max(0), y: y.max(0) };
        let clip = clip.then_some([rect.xmin, rect.xmax, rect.ymin, rect.ymax]);
        let run = self.fonts.run(&style, text);
        list.text(
            self.fonts,
            &run,
            [rect.xmin + place.x, rect.ymin + place.y],
            float_color(color),
            text_shadow(fs),
            clip,
        );
        place
    }

    /// Draws lines of text from the top of a rectangle.
    pub fn draw_text_wrapped(&self, list: &mut DrawList, fs: &uiFontStyle, rect: &rcti, text: &str, color: Rgba8) {
        let style = self.text_style(fs, 1.0);
        let y = (rct::size_y(rect) - self.fonts.height_max(&style)).max(0);
        let run = self.fonts.run_wrapped(&style, text, rct::size_x(rect), Wrap::Typographical);
        list.text(self.fonts, &run, [rect.xmin, rect.ymin + y], float_color(color), text_shadow(fs), None);
    }
}

/// The shadow a style gives its text.
#[must_use]
pub fn text_shadow(fs: &uiFontStyle) -> Option<TextShadow> {
    let dark = fs.shadowcolor;
    (fs.shadow != 0).then(|| {
        // Stored as bytes before it is drawn.
        let color = [dark, dark, dark, fs.shadowalpha]
            .map(|v| f32::from(blenlib::math_base::unit_float_to_uchar_clamp(v)) / 255.0);
        TextShadow { kind: fs.shadow as u32, offset: [i32::from(fs.shadx), i32::from(fs.shady)], color }
    })
}

/// How the preferences want text drawn (the flags of `style_init`).
#[must_use]
pub fn text_flags(u: &UserDef) -> u32 {
    use userdef::text_render as t;
    let has = |v: u8| u.text_render & v != 0;
    let hinting = if has(t::HINTING_NONE) {
        flag::HINTING_NONE
    } else if has(t::HINTING_SLIGHT) {
        flag::HINTING_SLIGHT
    } else if has(t::HINTING_FULL) {
        flag::HINTING_FULL
    } else {
        0
    };
    let edges = if has(t::DISABLE_AA) {
        flag::MONOCHROME
    } else if has(t::RENDER_SUBPIXELAA) {
        flag::SUBPIXEL_AA
    } else {
        0
    };
    hinting | edges
}
