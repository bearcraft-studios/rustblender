// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// The sizes are ported from source/blender/editors/include/UI_interface_c.hh, the preview tile
// sizes from source/blender/editors/interface/interface.cc and the category tabs' test from
// interface_panel.cc (v5.3.1).

//! The interface toolkit (`source/blender/editors/interface`): its sizes, 2D views, theme
//! colours, buttons and how they look.

pub mod align;
pub mod button;
pub mod drag_toggle;
pub mod items;
pub mod layout;
pub mod panel;
pub mod popup;
pub mod property;
pub mod style;
pub mod templates;
pub mod theme;
pub mod theme_default;
pub mod tree_view;
pub mod ui_list;
pub mod units;
mod units_table;
pub mod view2d;
pub mod view2d_ops;
pub mod widgets;

use windowmanager::context::round_fl_to_int;
use windowmanager::screen::ARegion;
use windowmanager::space::{RegionType, region_type_flag};
use windowmanager::userdef::{UserDef, uiflag, uiflag2, unit};

/// `UI_SIDEBAR_PANEL_WIDTH`.
pub const SIDEBAR_PANEL_WIDTH: i32 = 280;
/// `UI_COMPACT_PANEL_WIDTH`.
pub const COMPACT_PANEL_WIDTH: i32 = 160;
/// `UI_NAVIGATION_REGION_WIDTH`.
pub const NAVIGATION_REGION_WIDTH: i32 = COMPACT_PANEL_WIDTH;
/// `ICON_DEFAULT_HEIGHT_TOOLBAR`.
pub const ICON_HEIGHT_TOOLBAR: f32 = 32.0;
/// `UI_TOOLBAR_COLUMN`.
pub const TOOLBAR_COLUMN: f32 = 1.25 * ICON_HEIGHT_TOOLBAR;
/// `UI_TOOLBAR_MARGIN`.
pub const TOOLBAR_MARGIN: f32 = 0.5 * ICON_HEIGHT_TOOLBAR;
/// `UI_TOOLBAR_WIDTH`: the tool bar with one column.
pub const TOOLBAR_WIDTH: f32 = TOOLBAR_MARGIN + TOOLBAR_COLUMN;
/// `UI_PANEL_CATEGORY_MIN_SNAP_WIDTH`.
pub const PANEL_CATEGORY_MIN_SNAP_WIDTH: f32 = 90.0;
/// `PANEL_MIN_DRAW_WIDTH`.
pub const PANEL_MIN_DRAW_WIDTH: f32 = 20.0;
/// `ASSET_SHELF_PREVIEW_SIZE_DEFAULT`.
pub const ASSET_SHELF_PREVIEW_SIZE_DEFAULT: i32 = 48;

fn compact_tabs(u: &UserDef) -> bool {
    u.uiflag2 & uiflag2::PANEL_TABS_COMPACT != 0
}

/// `UI_PANEL_CATEGORY_MARGIN_WIDTH`: the category tabs' width in pixels.
#[must_use]
pub fn panel_category_margin_width(u: &UserDef) -> f32 {
    (if compact_tabs(u) { 1.4 } else { 1.0 }) * unit(u) as f32
}

/// `UI_PANEL_CATEGORY_MIN_WIDTH`: a side bar that shows only its tabs, unscaled.
#[must_use]
pub fn panel_category_min_width(u: &UserDef) -> f32 {
    if compact_tabs(u) { 32.0 } else { 26.0 }
}

/// `UI_REGION_OVERLAP_MARGIN`.
#[must_use]
pub fn region_overlap_margin(u: &UserDef) -> i32 {
    unit(u) / 3
}

/// `UI_AZONESPOTW_LEFT`: the width of the corners on the left.
#[must_use]
pub fn azone_spot_width_left(u: &UserDef) -> f32 {
    (if u.uiflag & uiflag::AREA_CORNER_HANDLE != 0 { 16.0 } else { 8.0 }) * u.scale_factor
}

/// `UI_AZONESPOTW_RIGHT`.
#[must_use]
pub fn azone_spot_width_right(u: &UserDef) -> f32 {
    8.0 * u.scale_factor
}

/// `UI_AZONESPOTH`.
#[must_use]
pub fn azone_spot_height(u: &UserDef) -> f32 {
    0.6 * unit(u) as f32
}

/// `preview_tile_size_x`.
#[must_use]
pub fn preview_tile_size_x(u: &UserDef, size: i32) -> i32 {
    preview_tile_size_y_no_label(u, size)
}

/// `preview_tile_size_y_no_label`.
#[must_use]
pub fn preview_tile_size_y_no_label(u: &UserDef, size: i32) -> i32 {
    let unit = unit(u) as f32;
    let pad = 0.225 * unit;
    round_fl_to_int((size as f32 / 20.0) * unit + 2.0 * pad)
}

/// `preview_tile_size_y`: with a line for the name.
#[must_use]
pub fn preview_tile_size_y(u: &UserDef, size: i32) -> i32 {
    let unit = unit(u) as f32;
    round_fl_to_int(preview_tile_size_y_no_label(u, size) as f32 + unit + 0.225 * unit)
}

/// `panel_category_is_visible`: the region has categories to choose from.
#[must_use]
pub fn panel_category_is_visible(art: &RegionType, region: &ARegion) -> bool {
    let n = region.runtime.panels_category.len();
    n > 1 || (n == 1 && art.flag & region_type_flag::HIDE_SINGLE_PANEL_CATEGORIES == 0)
}

/// `panel_category_tabs_is_visible`.
#[must_use]
pub fn panel_category_tabs_is_visible(art: &RegionType, region: &ARegion) -> bool {
    panel_category_is_visible(art, region) && art.uses_category_tabs()
}
