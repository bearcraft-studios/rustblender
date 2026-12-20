// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from `WM_window_dpi_set_userdef` of source/blender/windowmanager/intern/wm_window.cc,
// source/blender/makesdna/DNA_theme_types.h and DNA_userdef_types.h (v5.3.1).

//! The preferences (`U`) as the interface reads them: its scale and the settings that change the
//! layout. They are the DNA struct itself, so a file's preferences can be used as they are.

use bytemuck::Zeroable;
pub use dna::UserDef;

/// `eUserpref_UI_Flag`: the flags the interface's layout reads.
pub mod uiflag {
    pub const HEADER_BOTTOM: u32 = 1 << 7;
    pub const HEADER_FROM_PREF: u32 = 1 << 8;
    pub const AREA_CORNER_HANDLE: u32 = 1 << 19;
}

/// `eUserpref_UI_Flag2`.
pub mod uiflag2 {
    pub const ALWAYS_SHOW_NUMBER_ARROWS: u8 = 1 << 0;
    pub const REGION_OVERLAP: u8 = 1 << 1;
    pub const PANEL_TABS_COMPACT: u8 = 1 << 5;
}

/// `eText_Draw_Options`.
pub mod text_render {
    pub const DISABLE_AA: u8 = 1 << 0;
    pub const HINTING_NONE: u8 = 1 << 1;
    pub const HINTING_SLIGHT: u8 = 1 << 2;
    pub const HINTING_FULL: u8 = 1 << 3;
    pub const RENDER_SUBPIXELAA: u8 = 1 << 4;
}

/// `eUserpref_APP_Flag`.
pub mod app_flag {
    pub const LOCK_CORNER_SPLIT: u8 = 1 << 0;
    pub const HIDE_REGION_TOGGLE: u8 = 1 << 1;
    pub const LOCK_EDGE_RESIZE: u8 = 1 << 2;
}

/// The factory preferences, as far as the interface's layout reads them (the values Blender
/// 5.3.1 reports with `--factory-startup`), at scale 1 on a 96 DPI screen.
#[must_use]
pub fn factory() -> UserDef {
    let mut u = UserDef::zeroed();
    u.uiflag = 1_093_024_888;
    u.uiflag2 = uiflag2::REGION_OVERLAP;
    u.border_width = 2;
    u.ui_scale = 1.0;
    set_dpi(&mut u, 96.0, 1.0);
    u
}

/// `WM_window_dpi_set_userdef`: the sizes derived from the screen's DPI (96 is the normal one),
/// the size of a native pixel (2 on a doubled screen) and the scale the user chose.
pub fn set_dpi(u: &mut UserDef, dpi_hint: f32, native_pixel_size: f32) {
    // Below 96 the fonts and the interface do not draw well.
    let mut auto_dpi = dpi_hint.max(96.0);
    if u.ui_scale == 0.0 {
        let virtual_pixel = if u.virtual_pixel == 0 { 1.0 } else { 2.0 };
        u.ui_scale = if u.dpi == 0 {
            virtual_pixel
        } else {
            ((virtual_pixel * u.dpi as f32 * 96.0) / (auto_dpi * 72.0)).clamp(0.25, 4.0)
        };
    }
    // The interface counts 72 DPI as normal, as macOS does.
    auto_dpi *= native_pixel_size;
    u.dpi = (auto_dpi * u.ui_scale * (72.0 / 96.0)) as i32;
    let pixelsize = (u.dpi / 64).max(1);
    let pixelsize = (pixelsize + u.ui_line_width).max(1);
    u.pixelsize = pixelsize as f32;
    u.virtual_pixel = i32::from(pixelsize != 1);
    u.scale_factor = u.dpi as f32 / 72.0;
    u.inv_scale_factor = 1.0 / u.scale_factor;
    // 20 pixels at scale 1: 18 that scale and a line on each side.
    u.widget_unit = ((18.0 * u.scale_factor).round() as i32 + 2 * pixelsize) as i16;
}

/// `U.widget_unit` (`UI_UNIT_X`, `UI_UNIT_Y`).
#[must_use]
pub fn unit(u: &UserDef) -> i32 {
    i32::from(u.widget_unit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_sets_the_widget_unit() {
        let mut u = factory();
        assert_eq!((u.dpi, u.pixelsize, u.widget_unit), (72, 1.0, 20));
        u.ui_scale = 2.0;
        set_dpi(&mut u, 96.0, 1.0);
        assert_eq!((u.dpi, u.pixelsize, u.scale_factor, u.widget_unit), (144, 2.0, 2.0, 40));
        // A 150 % screen at the user's scale 1.
        u.ui_scale = 1.0;
        set_dpi(&mut u, 144.0, 1.0);
        assert_eq!((u.dpi, u.pixelsize, u.widget_unit), (108, 1.0, 29));
    }
}
